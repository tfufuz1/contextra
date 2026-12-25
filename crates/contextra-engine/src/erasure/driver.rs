//! Gemeinsamer Zustand der Löschkette einer Engine-Instanz.
//!
//! Genau ein Weg führt einen Auftrag von jedem erreichten Journalzustand bis `Completed`
//! ([`super::kernel::drive_job`]). Ihn benutzen `erase`, der Neustart und der
//! Wiederaufnahme-Worker; [`ErasureDriver::run`] lässt immer nur einen davon arbeiten.
//!
//! Phasen, Absturzverhalten und Sperrordnung: [`super`].
//!
//! Dauerhafte Marken im Store, als freie KV-Schlüssel außerhalb von `t:…:c:…`:
//!
//! - **Absicht** (`erase-intent:`): entsteht im selben Commit wie das Retire einer Löschung bis
//!   `Purged` und schließt die Lücke bis zum Journal-Auftrag. Ihr Schlüssel nennt das Dokument
//!   im Klartext, gehört deshalb zum Auftrag und wird mit den Daten physisch entfernt.
//! - **Löschbeleg** (`erase-receipt:`): entsteht nach `Completed` und bleibt.
//! - **Hilfsmarken** bis zum Beleg: Slots (`erase-slots:`), Zahl behaltener Ableitungen
//!   (`erase-kept:`) und Ausnahmen geteilter Pläne (`erase-split:`).
//!
//! Alle außer der Absicht haben als Schlüssel einen MAC mit dem Installationsschlüssel und
//! nennen kein Dokument im Klartext.

use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::AtomicU64;
use std::sync::Arc;

use bytes::Bytes;
use contextra_crypto::InstallKey;
use contextra_types::{
    CatalogColId, ChunkSlot, CollectionName, ContextraError, DocKey, ErasureException, ErasureId,
    ErasurePolicy, ErasureReason, GenerationId, ReinsertPolicy, Result, TenantId,
};
use parking_lot::Mutex;
use tokio::sync::{watch, Notify};

use super::{DiskFinding, EraseOptions};

/// Präfix aller Absichten.
pub(crate) const INTENT_PREFIX: &[u8] = b"erase-intent:";
/// Präfix aller Löschbelege als Byte-Slice.
pub(crate) const RECEIPT_PREFIX_BYTES: &[u8] = b"erase-receipt:";
/// Präfix aller kryptografischen Löschnachweise als Byte-Slice.
pub(crate) const PROOF_PREFIX_BYTES: &[u8] = b"erase-proof:";
const RECEIPT_PREFIX: &str = "erase-receipt:";
const PROOF_PREFIX: &str = "erase-proof:";
const KEPT_PREFIX: &str = "erase-kept:";
const SLOTS_PREFIX: &str = "erase-slots:";
/// Ausnahmen eines geteilten Plans, bis alle Teilaufträge im Beleg stehen (`B-742`).
pub(crate) const SPLIT_PREFIX: &[u8] = b"erase-split:";
/// Höchstzahl gemerkter URIs weich gelöschter Dokumente.
const RETIRED_URIS_MAX: usize = 16_384;
const RECEIPT_VERSION: u8 = 3;
/// Fassung 2 führte statt des Befunds nur „Rest gefunden“.
const RECEIPT_VERSION_RESIDUE_FLAG: u8 = 2;
const MARK_VERSION: u8 = 1;

/// Prozesslokaler Zustand; wird von der `Engine` besessen und an jedes Handle geteilt.
#[derive(Default)]
pub(crate) struct ErasureDriver {
    /// Nur ein Bereinigungslauf zugleich. Rang: nach den Dokumentsperren.
    pub(crate) run: tokio::sync::Mutex<()>,
    /// Weckt den Wiederaufnahme-Worker.
    pub(crate) wake: Notify,
    /// Beendet Worker und laufende Bereinigungen an der nächsten Tick-Grenze.
    stop: watch::Sender<bool>,
    /// Gescheiterte Läufe des Workers seit dem Öffnen.
    pub(crate) failures: AtomicU64,
    /// Collections, deren Verdichtung ein Löschauftrag zurückgestellt hat.
    pub(crate) deferred: Mutex<BTreeSet<(TenantId, CatalogColId)>>,
    /// Nur Tests: Dokumente, deren Datensätze als nicht lesbar gelten. Rohes Beschädigen
    /// lehnt der Store für Datensatzschlüssel ab.
    #[cfg(test)]
    pub(crate) unreadable: Mutex<BTreeSet<DocKey>>,
    /// Nur Tests: eine Ausnahme, die kein Teilauftrag im Journal führt.
    #[cfg(test)]
    pub(crate) injected: Mutex<Option<ErasureException>>,
    /// URIs weich gelöschter Dokumente für die Marken eines späteren `Purged` (`B-742`). Nur
    /// im Speicher: Persistiert wäre die URI selbst der Löschrest.
    pub(crate) retired_uris: Mutex<BTreeMap<DocId, String>>,
    /// Marken der Wiederaufnahme fremder Löschungen, bis der Plattenscan lief (`B-762`). Nur
    /// im Speicher.
    pub(crate) resume_check: tokio::sync::Mutex<ResumeCheck>,
    /// Nur Tests: läuft nach dem ersten Teilauftrag, dessen Ergebnis dann verloren geht.
    #[cfg(test)]
    pub(crate) crash_after_part: Mutex<Option<Box<dyn FnOnce() + Send>>>,
    /// Dokumente, deren Löschung diese Instanz angenommen hat und deren Scanbefund noch
    /// fehlen kann. Nur ihr Aufrufer hält die Marken im Speicher; für jeden anderen offenen
    /// Beleg kommt nie mehr ein Scan (`D-226`).
    pub(crate) awaiting_scan: Mutex<BTreeSet<(TenantId, CatalogColId, DocKey)>>,
    /// Absichten, die der letzte Durchlauf nicht lesen konnte (`D-222` Nr. 10).
    pub(crate) stuck: Mutex<BTreeSet<Bytes>>,
    /// Fundstellen je Dokument in abgelösten Generationen.
    pub(crate) old_generations: Mutex<BTreeMap<(TenantId, CatalogColId), Arc<OldGenerations>>>,
    /// Ableitungskanten aller gespeicherten Datensätze je Collection.
    pub(crate) lineage: Mutex<BTreeMap<(TenantId, CatalogColId), Lineage>>,
}

/// Fundstelle einer Ableitung: abgeleitetes Dokument, Generation, Slot.
pub(crate) type Derivation = (DocKey, u64, u32);

/// Ableitungskanten, auch ausgeblendeter Datensätze. Ein Datensatz ändert sich nie und Slots
/// steigen je Generation, deshalb liest eine Auffrischung nur, was hinter `next` liegt.
/// Kanten gelöschter Dokumente fallen weg ([`Lineage::forget`], [`Lineage::remove`]), sonst
/// hielte der Index ihre Schlüssel bis zum Schließen im Speicher.
#[derive(Default)]
pub(crate) struct Lineage {
    /// Je Generation der erste noch ungelesene Slot.
    pub(crate) next: BTreeMap<u64, u32>,
    pub(crate) by_source: BTreeMap<DocKey, BTreeSet<Derivation>>,
}

impl Lineage {
    /// Entfernt eine Kante, deren Datensatz im Store fehlt.
    pub(crate) fn remove(&mut self, source: &DocKey, derivation: &Derivation) {
        if let Some(edges) = self.by_source.get_mut(source) {
            edges.remove(derivation);
            if edges.is_empty() {
                self.by_source.remove(source);
            }
        }
    }

    /// Entfernt alle Kanten eines gelöschten Dokuments, als Quelle wie als Ableitung.
    pub(crate) fn forget(&mut self, doc_key: &DocKey) {
        self.by_source.remove(doc_key);
        self.by_source.retain(|_, edges| {
            edges.retain(|(dependent, _, _)| dependent != doc_key);
            !edges.is_empty()
        });
    }
}

impl ErasureDriver {
    pub(crate) fn request_stop(&self) {
        self.stop.send_replace(true);
    }

    pub(crate) fn is_stopped(&self) -> bool {
        *self.stop.borrow()
    }

    /// Kehrt zurück, sobald der Stopp verlangt ist, auch wenn er vor dem Aufruf kam. Worker und
    /// laufende Bereinigungen warten unabhängig voneinander.
    pub(crate) async fn stopped(&self) {
        let mut rx = self.stop.subscribe();
        // Der Sender gehört `self` und lebt damit länger als dieses Warten.
        while !*rx.borrow_and_update() {
            if rx.changed().await.is_err() {
                return;
            }
        }
    }
}

/// Fundstellen `(Hash des Dokumentschlüssels, Generation, Slot)` aller Generationen vor `upto`,
/// sortiert. Abgelöste Generationen erhalten nie neue Datensätze, der Index veraltet daher nur
/// durch Löschungen; ein fehlender Datensatz wird beim Nachlesen übersprungen.
#[derive(Default)]
pub(crate) struct OldGenerations {
    pub(crate) upto: u64,
    pub(crate) entries: Vec<(u64, u64, u32)>,
}

impl OldGenerations {
    pub(crate) fn hash(doc_key: &DocKey) -> u64 {
        blake3::hash(doc_key.as_bytes())
            .as_bytes()
            .first_chunk::<8>()
            .map_or(0, |b| u64::from_be_bytes(*b))
    }

    /// Mögliche Fundstellen eines Dokuments; der Aufrufer prüft den Schlüssel im Datensatz.
    pub(crate) fn candidates(&self, doc_key: &DocKey) -> impl Iterator<Item = (u64, u32)> + '_ {
        let want = Self::hash(doc_key);
        let start = self.entries.partition_point(|(h, _, _)| *h < want);
        self.entries
            .iter()
            .skip(start)
            .take_while(move |(h, _, _)| *h == want)
            .map(|(_, gen, slot)| (*gen, *slot))
    }
}

/// Schlüssel der Absicht für ein Dokument.
pub(crate) fn intent_key(tenant: TenantId, col: CatalogColId, doc_key: &DocKey) -> Bytes {
    let mut key = INTENT_PREFIX.to_vec();
    key.extend_from_slice(format!("{}:{}:", tenant.as_u64(), col.as_u32()).as_bytes());
    key.extend_from_slice(doc_key.as_bytes());
    Bytes::from(key)
}

fn malformed(what: &str) -> ContextraError {
    ContextraError::Serialization(format!("{what} der Löschkette nicht lesbar").into())
}

/// Umkehrung von [`intent_key`].
pub(crate) fn decode_intent_key(key: &[u8]) -> Result<(TenantId, CatalogColId, DocKey)> {
    let rest = key
        .strip_prefix(INTENT_PREFIX)
        .ok_or_else(|| malformed("Absichtsschlüssel"))?;
    let mut parts = rest.splitn(3, |b| *b == b':');
    let mut number = || {
        let bad = || malformed("Absichtsschlüssel");
        let part = parts.next().ok_or_else(bad)?;
        let text = std::str::from_utf8(part).map_err(|_| bad())?;
        text.parse::<u64>().map_err(|_| bad())
    };
    let tenant = TenantId(number()?);
    let col = u32::try_from(number()?).map_err(|_| malformed("Absichtsschlüssel"))?;
    let doc = parts.next().ok_or_else(|| malformed("Absichtsschlüssel"))?;
    Ok((tenant, CatalogColId(col), DocKey::try_new(doc.to_vec())?))
}

/// Wert der Absicht: Grund, Richtlinie und Name der Collection, damit die Wiederaufnahme den
/// Auftrag so stellt, wie der Aufrufer ihn wollte.
pub(crate) fn encode_intent(options: &EraseOptions, name: &CollectionName) -> Result<Bytes> {
    let reason = match options.reason {
        ErasureReason::UserRequest => 1u8,
        ErasureReason::LegalRequest => 2,
        ErasureReason::RetentionExpiry => 3,
        ErasureReason::OperatorAction => 4,
        ErasureReason::TenantOffboarding => 5,
        other => {
            return Err(ContextraError::InvalidInput(
                format!("Löschgrund {other:?} wird nicht unterstützt").into(),
            ))
        }
    };
    let reinsert = match options.policy.reinsert {
        ReinsertPolicy::Deny => 0u8,
        ReinsertPolicy::AllowAfterSealed => 1,
    };
    let mut out = vec![
        MARK_VERSION,
        reason,
        reinsert,
        u8::from(options.policy.allow_g2_unavailable),
    ];
    out.extend_from_slice(&options.policy.sla_secs.to_le_bytes());
    out.extend_from_slice(name.as_str().as_bytes());
    Ok(Bytes::from(out))
}

/// Umkehrung von [`encode_intent`].
pub(crate) fn decode_intent(value: &[u8]) -> Result<(EraseOptions, CollectionName)> {
    let bad = || malformed("Absicht");
    let (head, rest) = value.split_first_chunk::<4>().ok_or_else(bad)?;
    let (sla, name) = rest.split_first_chunk::<8>().ok_or_else(bad)?;
    let [version, reason, reinsert, allow_g2] = *head;
    if version != MARK_VERSION {
        return Err(bad());
    }
    let options = EraseOptions {
        reason: match reason {
            1 => ErasureReason::UserRequest,
            2 => ErasureReason::LegalRequest,
            3 => ErasureReason::RetentionExpiry,
            4 => ErasureReason::OperatorAction,
            5 => ErasureReason::TenantOffboarding,
            _ => return Err(bad()),
        },
        policy: ErasurePolicy {
            reinsert: match reinsert {
                0 => ReinsertPolicy::Deny,
                1 => ReinsertPolicy::AllowAfterSealed,
                _ => return Err(bad()),
            },
            sla_secs: u64::from_le_bytes(*sla),
            allow_g2_unavailable: allow_g2 != 0,
        },
        // Über Ableitungen hat schon der Aufruf entschieden.
        derived: super::DerivedPolicy::Keep,
    };
    let name = std::str::from_utf8(name).map_err(|_| bad())?;
    Ok((options, CollectionName::try_new(name.to_string())?))
}

/// Dokument samt Mandant und Collection.
pub(crate) type DocId = (TenantId, CatalogColId, DocKey);

/// Stand der Plattenprüfung nach einer Wiederaufnahme.
#[derive(Default)]
pub(crate) struct ResumeCheck {
    pub(crate) marks: crate::ErasureMarks,
    pub(crate) docs: BTreeSet<DocId>,
}

impl ErasureDriver {
    /// Merkt die URI eines ausgeblendeten Dokuments, begrenzt auf [`RETIRED_URIS_MAX`].
    pub(crate) fn remember_uri(&self, id: DocId, uri: &str) {
        let mut uris = self.retired_uris.lock();
        if uris.len() < RETIRED_URIS_MAX || uris.contains_key(&id) {
            uris.insert(id, uri.to_string());
        }
    }
}

/// Schlüssel einer Marke je Dokument: ein MAC mit dem Installationsschlüssel, je Zweck in
/// eigener Domäne, damit er kein Dokument im Klartext nennt.
fn marker_key(
    install_key: &InstallKey,
    prefix: &str,
    domain: &str,
    tenant: TenantId,
    col: CatalogColId,
    doc_hex: &str,
) -> Result<Bytes> {
    let mut key = prefix.to_string();
    for byte in keyed_id(
        install_key,
        &format!("{domain}/{}/{}/{doc_hex}", tenant.as_u64(), col.as_u32()),
    )? {
        key.push_str(&format!("{byte:02x}"));
    }
    Ok(Bytes::from(key))
}

/// 16 Byte MAC zu `text` mit dem Installationsschlüssel (`D-222` Nr. 8).
pub(crate) fn keyed_id(install_key: &InstallKey, text: &str) -> Result<[u8; 16]> {
    let mut id = [0u8; 16];
    for (part, half) in id.chunks_mut(8).enumerate() {
        let marker = install_key
            .marker(&format!("{part}/{text}"))
            .map_err(|e| ContextraError::Internal(format!("Löschkennung: {e}").into()))?;
        for (out, byte) in half.iter_mut().zip(marker) {
            *out = byte;
        }
    }
    Ok(id)
}

/// Verlustfreie kleingeschriebene Hex-Darstellung eines [`DocKey`] für `marker_key`.
fn doc_key_hex(doc_key: &DocKey) -> String {
    let mut out = String::with_capacity(doc_key.as_bytes().len() * 2);
    for b in doc_key.as_bytes() {
        for nibble in [b >> 4, b & 0x0f] {
            out.push(char::from_digit(u32::from(nibble), 16).unwrap_or('0'));
        }
    }
    out
}

/// Schlüssel des kryptografischen Löschnachweises [`contextra_crypto::DeletionProofV4`]
/// je Dokument: ein MAC mit dem Installationsschlüssel in eigener Domäne `erase-proof`
/// (0 Klartext).
pub(crate) fn proof_key(
    install_key: &InstallKey,
    tenant: TenantId,
    col: CatalogColId,
    doc_key: &DocKey,
) -> Result<Bytes> {
    let doc_hex = doc_key_hex(doc_key);
    marker_key(
        install_key,
        PROOF_PREFIX,
        "erase-proof",
        tenant,
        col,
        &doc_hex,
    )
}

/// Epochengetrennter `subject_hash` eines Dokuments für einen
/// [`contextra_crypto::DeletionProofV4`] (`#A9`: getrennt von `uri_doc_key`).
pub(crate) fn proof_subject_hash(
    install_key: &InstallKey,
    commit_epoch: u64,
    tenant: TenantId,
    col: CatalogColId,
    doc_key: &DocKey,
) -> Result<[u8; 32]> {
    install_key
        .proof_subject_hash(commit_epoch, tenant.0, col.0, doc_key.as_bytes())
        .map_err(ContextraError::from)
}

/// Bildet alle [`ErasureException`]-Varianten deterministisch und kollisionsfrei mit eigenen
/// BLAKE3-Domänen auf [`contextra_crypto::ProofException`] (`code` in `1..=4`) ab, sortiert
/// streng aufsteigend nach `(code, detail_hash)` und dedupliziert (`D-216` Regel 3).
pub(crate) fn map_proof_exceptions(
    exceptions: &[ErasureException],
) -> Vec<contextra_crypto::ProofException> {
    fn hash_with_str(domain: &[u8], detail: &str) -> [u8; 32] {
        let mut h = blake3::Hasher::new();
        h.update(domain);
        let len = u32::try_from(detail.len()).unwrap_or(u32::MAX);
        h.update(&len.to_le_bytes());
        h.update(detail.as_bytes());
        *h.finalize().as_bytes()
    }

    let mut out: Vec<contextra_crypto::ProofException> = exceptions
        .iter()
        .map(|exc| match exc {
            ErasureException::OutOfScopeExternalCopies => contextra_crypto::ProofException {
                code: 1,
                detail_hash: *blake3::hash(b"ctx-proof-exc/v1/out-of-scope-external-copies\0")
                    .as_bytes(),
            },
            ErasureException::ExternalHardlink { files } => {
                let mut h = blake3::Hasher::new();
                h.update(b"ctx-proof-exc/v1/external-hardlink\0");
                h.update(&files.to_le_bytes());
                contextra_crypto::ProofException {
                    code: 1,
                    detail_hash: *h.finalize().as_bytes(),
                }
            }
            ErasureException::LegalHold { checkpoint } => contextra_crypto::ProofException {
                code: 2,
                detail_hash: hash_with_str(b"ctx-proof-exc/v1/legal-hold\0", checkpoint),
            },
            ErasureException::Unprovenanced { objects } => {
                let mut h = blake3::Hasher::new();
                h.update(b"ctx-proof-exc/v1/unprovenanced\0");
                h.update(&objects.to_le_bytes());
                contextra_crypto::ProofException {
                    code: 3,
                    detail_hash: *h.finalize().as_bytes(),
                }
            }
            ErasureException::NotMeasured { layer } => contextra_crypto::ProofException {
                code: 4,
                detail_hash: hash_with_str(b"ctx-proof-exc/v1/not-measured\0", layer),
            },
            ErasureException::FeatureDisabled { layer } => contextra_crypto::ProofException {
                code: 4,
                detail_hash: hash_with_str(b"ctx-proof-exc/v1/feature-disabled\0", layer),
            },
            ErasureException::OverlappingSnapshotPinned { min_seq } => {
                let mut h = blake3::Hasher::new();
                h.update(b"ctx-proof-exc/v1/overlapping-snapshot-pinned\0");
                h.update(&min_seq.to_le_bytes());
                contextra_crypto::ProofException {
                    code: 4,
                    detail_hash: *h.finalize().as_bytes(),
                }
            }
            other => contextra_crypto::ProofException {
                code: 4,
                detail_hash: hash_with_str(b"ctx-proof-exc/v1/unknown\0", &format!("{other:?}")),
            },
        })
        .collect();
    out.sort_unstable();
    out.dedup();
    out
}

/// Liest `(erasure_id, timestamp_utc_ms)` aus kanonischen
/// [`contextra_crypto::DeletionProofV4`]-TLV-Bytes für die TTL-Bereinigung (`B-764`).
pub(crate) fn decode_proof_retention_meta(bytes: &[u8]) -> Result<(ErasureId, u64)> {
    let bad = || malformed("Löschnachweis");
    let mut rest = bytes;
    let mut erasure_id: Option<ErasureId> = None;
    let mut timestamp_utc_ms: Option<u64> = None;
    while !rest.is_empty() {
        let (&[tag, l0, l1], tail) = rest.split_first_chunk::<3>().ok_or_else(bad)?;
        let len = usize::from(u16::from_le_bytes([l0, l1]));
        let (value, next) = tail.split_at_checked(len).ok_or_else(bad)?;
        match tag {
            0x02 => {
                let raw: [u8; 16] = value.try_into().map_err(|_| bad())?;
                erasure_id = Some(ErasureId(raw));
            }
            0x09 => {
                let raw: [u8; 8] = value.try_into().map_err(|_| bad())?;
                timestamp_utc_ms = Some(u64::from_le_bytes(raw));
            }
            _ => {}
        }
        rest = next;
    }
    match (erasure_id, timestamp_utc_ms) {
        (Some(id), Some(ts)) => Ok((id, ts)),
        _ => Err(bad()),
    }
}

/// Zahl der behaltenen Ableitungen, dauerhaft vom Aufruf bis zum Beleg: Die Wiederaufnahme
/// kennt den Aufruf nicht.
pub(crate) fn kept_key(
    install_key: &InstallKey,
    tenant: TenantId,
    col: CatalogColId,
    doc_hex: &str,
) -> Result<Bytes> {
    marker_key(install_key, KEPT_PREFIX, "erase-kept", tenant, col, doc_hex)
}

/// Ausnahmen der Teilaufträge eines geteilten Plans (`B-742`): Ein Teilauftrag ohne
/// Manifestschlüssel wird vergessen, seine Ausnahmen müssen den Abbruch trotzdem überstehen.
pub(crate) fn split_key(
    install_key: &InstallKey,
    tenant: TenantId,
    col: CatalogColId,
    doc_hex: &str,
) -> Result<Bytes> {
    marker_key(
        install_key,
        "erase-split:",
        "erase-split",
        tenant,
        col,
        doc_hex,
    )
}

/// Wert zu [`split_key`].
pub(crate) fn encode_exceptions(exceptions: &[ErasureException]) -> Result<Bytes> {
    Ok(Bytes::from(serde_json::to_vec(exceptions)?))
}

/// Umkehrung von [`encode_exceptions`].
pub(crate) fn decode_exceptions(value: &[u8]) -> Result<Vec<ErasureException>> {
    serde_json::from_slice(value).map_err(|_| malformed("Ausnahmenmarke"))
}

/// Hängt fehlende Ausnahmen an.
pub(crate) fn union_exceptions(into: &mut Vec<ErasureException>, more: &[ErasureException]) {
    for exception in more {
        if !into.contains(exception) {
            into.push(exception.clone());
        }
    }
}

/// Slots der Quelle, dauerhaft von der Absicht bis zum Beleg (`B-578`): Der WAL-Schnitt des
/// Löschlaufs entfernt die Quelle aus dem Katalog, eine Nachprüfung danach fände sonst keine
/// Slots und meldete „kein Rest“.
pub(crate) fn slots_key(
    install_key: &InstallKey,
    tenant: TenantId,
    col: CatalogColId,
    doc_hex: &str,
) -> Result<Bytes> {
    marker_key(
        install_key,
        SLOTS_PREFIX,
        "erase-slots",
        tenant,
        col,
        doc_hex,
    )
}

/// Wert zu [`slots_key`]: Generation und Slots, keine Inhalte.
pub(crate) fn encode_slots(gen: GenerationId, slots: &[ChunkSlot]) -> Bytes {
    let mut out = gen.0.to_le_bytes().to_vec();
    for slot in slots {
        out.extend_from_slice(&slot.0.to_le_bytes());
    }
    Bytes::from(out)
}

/// Umkehrung von [`encode_slots`].
pub(crate) fn decode_slots(value: &[u8]) -> Result<(GenerationId, Vec<ChunkSlot>)> {
    let bad = || malformed("Slotmarke");
    let (gen, rest) = value.split_first_chunk::<8>().ok_or_else(bad)?;
    if rest.len() % 4 != 0 {
        return Err(bad());
    }
    let slots = rest
        .chunks_exact(4)
        .filter_map(|c| c.first_chunk::<4>())
        .map(|c| ChunkSlot(u32::from_le_bytes(*c)))
        .collect();
    Ok((GenerationId(u64::from_le_bytes(*gen)), slots))
}

fn encode_finding(finding: DiskFinding) -> u8 {
    match finding {
        DiskFinding::Open => 0,
        DiskFinding::Clean => 1,
        DiskFinding::Residue => 2,
        DiskFinding::NotCheckable => 3,
        DiskFinding::SealOnly => 4,
    }
}

fn decode_finding(code: u8) -> Option<DiskFinding> {
    match code {
        0 => Some(DiskFinding::Open),
        1 => Some(DiskFinding::Clean),
        2 => Some(DiskFinding::Residue),
        3 => Some(DiskFinding::NotCheckable),
        4 => Some(DiskFinding::SealOnly),
        _ => None,
    }
}

/// Löschbeleg eines Dokuments.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Receipt {
    pub(crate) id: ErasureId,
    pub(crate) completed_at_ms: u64,
    /// Die Wiederaufnahme hat den Auftrag beendet: Der Aufrufer von `erase` kennt nur den
    /// Fehler und darf beim Wiederholen Erfolg statt `NotFound` erhalten.
    pub(crate) resumed: bool,
    /// `None`: Beleg in der Fassung 1, die Ausnahmen sind unbekannt (`D-222` Nr. 7).
    pub(crate) exceptions: Option<Vec<ErasureException>>,
    /// Behaltene Ableitungen; `None` wie bei `exceptions`.
    pub(crate) derived_kept: Option<u64>,
    /// Befund des Plattenscans nach dem Löschlauf (`B-744`, `B-747`).
    pub(crate) disk_finding: DiskFinding,
    /// Beleg der Fassung 1 oder 2: Sein Siegel prüfte weniger, ein offener Befund bleibt
    /// offen (`D-226`).
    pub(crate) older_format: bool,
}

impl Receipt {
    pub(crate) fn key(
        install_key: &InstallKey,
        tenant: TenantId,
        col: CatalogColId,
        doc_hex: &str,
    ) -> Result<Bytes> {
        marker_key(
            install_key,
            RECEIPT_PREFIX,
            "erase-receipt",
            tenant,
            col,
            doc_hex,
        )
    }

    pub(crate) fn encode(&self) -> Result<Bytes> {
        let mut out = vec![RECEIPT_VERSION, u8::from(self.resumed)];
        out.extend_from_slice(&self.id.0);
        out.extend_from_slice(&self.completed_at_ms.to_le_bytes());
        out.extend(serde_json::to_vec(&(
            &self.exceptions,
            self.derived_kept,
            encode_finding(self.disk_finding),
        ))?);
        Ok(Bytes::from(out))
    }

    pub(crate) fn decode(value: &[u8]) -> Result<Self> {
        let bad = || malformed("Löschbeleg");
        let (head, rest) = value.split_first_chunk::<2>().ok_or_else(bad)?;
        let (id, rest) = rest.split_first_chunk::<16>().ok_or_else(bad)?;
        let (at, tail) = rest.split_first_chunk::<8>().ok_or_else(bad)?;
        let [version, resumed] = *head;
        // Altbelege kennen keinen Scan: `false` in Fassung 2 entstand auch ohne ihn, sie
        // werden deshalb nie zu `Clean`.
        let (exceptions, derived_kept, disk_finding) = match version {
            MARK_VERSION if tail.is_empty() => (None, None, DiskFinding::Open),
            RECEIPT_VERSION_RESIDUE_FLAG => {
                let (exceptions, derived_kept, residue): (_, _, bool) =
                    serde_json::from_slice(tail).map_err(|_| bad())?;
                let finding = if residue {
                    DiskFinding::Residue
                } else {
                    DiskFinding::Open
                };
                (exceptions, derived_kept, finding)
            }
            RECEIPT_VERSION => {
                let (exceptions, derived_kept, code): (_, _, u8) =
                    serde_json::from_slice(tail).map_err(|_| bad())?;
                let finding = decode_finding(code).ok_or_else(bad)?;
                (exceptions, derived_kept, finding)
            }
            _ => return Err(bad()),
        };
        Ok(Self {
            id: ErasureId(*id),
            completed_at_ms: u64::from_le_bytes(*at),
            resumed: resumed != 0,
            exceptions,
            derived_kept,
            disk_finding,
            older_format: version != RECEIPT_VERSION,
        })
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod tests {
    use super::*;

    #[test]
    fn absicht_und_beleg_sind_verlustfrei() {
        let doc = DocKey::try_new(b"a:b:\xff".to_vec()).unwrap();
        let key = intent_key(TenantId(7), CatalogColId(3), &doc);
        assert_eq!(
            decode_intent_key(&key).unwrap(),
            (TenantId(7), CatalogColId(3), doc)
        );
        let options = EraseOptions {
            reason: ErasureReason::LegalRequest,
            policy: ErasurePolicy {
                reinsert: ReinsertPolicy::AllowAfterSealed,
                sla_secs: 9,
                allow_g2_unavailable: true,
            },
            derived: crate::erasure::DerivedPolicy::Keep,
        };
        let name = CollectionName::try_new("default".to_string()).unwrap();
        let (got, got_name) = decode_intent(&encode_intent(&options, &name).unwrap()).unwrap();
        assert_eq!((got.reason, got.policy), (options.reason, options.policy));
        assert_eq!(got_name, name);
        let receipt = Receipt {
            id: ErasureId([5; 16]),
            completed_at_ms: 42,
            resumed: true,
            exceptions: Some(vec![ErasureException::ExternalHardlink { files: 2 }]),
            derived_kept: Some(3),
            disk_finding: DiskFinding::Residue,
            older_format: false,
        };
        for disk_finding in [
            DiskFinding::Open,
            DiskFinding::Clean,
            DiskFinding::Residue,
            DiskFinding::NotCheckable,
            DiskFinding::SealOnly,
        ] {
            let receipt = Receipt {
                disk_finding,
                ..receipt.clone()
            };
            assert_eq!(
                Receipt::decode(&receipt.encode().unwrap()).unwrap(),
                receipt
            );
        }
        // Fassung 2: nur ein gefundener Rest bleibt ein Befund, `false` belegt keinen Scan.
        for (flag, want) in [("true", DiskFinding::Residue), ("false", DiskFinding::Open)] {
            let mut v2 = vec![RECEIPT_VERSION_RESIDUE_FLAG, 0];
            v2.extend_from_slice(&[5; 16]);
            v2.extend_from_slice(&42u64.to_le_bytes());
            v2.extend_from_slice(format!("[[],0,{flag}]").as_bytes());
            assert_eq!(Receipt::decode(&v2).unwrap().disk_finding, want);
        }
        // Fassung 1 endet nach dem Zeitstempel: Ausnahmen unbekannt, nicht leer.
        let mut old = vec![MARK_VERSION, 0];
        old.extend_from_slice(&[5; 16]);
        old.extend_from_slice(&42u64.to_le_bytes());
        let old = Receipt::decode(&old).unwrap();
        assert!(old.older_format);
        assert_eq!((old.exceptions, old.derived_kept), (None, None));
        assert_eq!(old.disk_finding, DiskFinding::Open);
        assert!(Receipt::decode(b"x").is_err());
        assert!(decode_intent(b"\x02").is_err());
    }

    #[test]
    fn proof_key_und_subject_hash_sind_getrennt_und_ohne_klartext() {
        let dir_a = tempfile::tempdir().unwrap();
        let dir_b = tempfile::tempdir().unwrap();
        let fs = contextra_store::io_seam::RealFs;
        let key_a = InstallKey::load_or_create(&fs, dir_a.path()).unwrap();
        let key_b = InstallKey::load_or_create(&fs, dir_b.path()).unwrap();
        let doc = DocKey::try_new(b"geheim-dokument-42".to_vec()).unwrap();
        let doc_hex = doc_key_hex(&doc);

        let pk = proof_key(&key_a, TenantId(1), CatalogColId(2), &doc).unwrap();
        let rk = Receipt::key(&key_a, TenantId(1), CatalogColId(2), &doc_hex).unwrap();
        assert!(pk.starts_with(PROOF_PREFIX_BYTES));
        assert_ne!(pk, rk);
        assert!(
            !std::str::from_utf8(&pk)
                .unwrap()
                .contains("geheim-dokument-42"),
            "proof_key darf keinen Klartext enthalten"
        );
        assert_eq!(
            pk,
            proof_key(&key_a, TenantId(1), CatalogColId(2), &doc).unwrap()
        );
        assert_ne!(
            pk,
            proof_key(&key_b, TenantId(1), CatalogColId(2), &doc).unwrap()
        );

        let h1 = proof_subject_hash(&key_a, 1, TenantId(1), CatalogColId(2), &doc).unwrap();
        let h2 = proof_subject_hash(&key_a, 2, TenantId(1), CatalogColId(2), &doc).unwrap();
        let uri_key = key_a.uri_doc_key("geheim-dokument-42").unwrap();
        assert_eq!(
            h1,
            proof_subject_hash(&key_a, 1, TenantId(1), CatalogColId(2), &doc).unwrap()
        );
        assert_ne!(h1, h2, "subject_hash muss epochengetrennt sein (#A9)");
        assert_ne!(
            h1, uri_key,
            "subject_hash muss von uri_doc_key getrennt sein (#A9)"
        );
    }

    #[test]
    fn map_proof_exceptions_bildet_alle_varianten_kollisionsfrei_und_streng_sortiert_ab() {
        let input = vec![
            ErasureException::OverlappingSnapshotPinned { min_seq: 99 },
            ErasureException::NotMeasured {
                layer: "wal".to_string(),
            },
            ErasureException::FeatureDisabled {
                layer: "wal".to_string(),
            },
            ErasureException::Unprovenanced { objects: 7 },
            ErasureException::LegalHold {
                checkpoint: "cp-1".to_string(),
            },
            ErasureException::ExternalHardlink { files: 3 },
            ErasureException::OutOfScopeExternalCopies,
            // Duplikate müssen entfernt werden (`D-216` Regel 3).
            ErasureException::OutOfScopeExternalCopies,
            ErasureException::LegalHold {
                checkpoint: "cp-1".to_string(),
            },
        ];
        let mapped = map_proof_exceptions(&input);
        assert_eq!(mapped.len(), 7, "alle 7 Varianten ohne Kollision/Duplikat");
        assert!(mapped.iter().all(|e| (1..=4).contains(&e.code)));
        assert_eq!(
            mapped.iter().filter(|e| e.code == 2).count(),
            1,
            "genau LegalHold darf Code 2 tragen"
        );
        assert!(
            mapped.windows(2).all(|w| w[0] < w[1]),
            "Ausnahmen müssen streng aufsteigend sortiert sein"
        );
    }

    #[test]
    fn decode_proof_retention_meta_liest_id_und_zeitstempel() {
        let proof = contextra_crypto::DeletionProofV4::sign(
            &[0x11; 32],
            contextra_crypto::DeletionProofInput {
                erasure_id: [0x22; 16],
                store_id: [0x33; 16],
                subject_hash: [0x44; 32],
                gated_seq: 10,
                purged_seq: 12,
                key_epoch: 2,
                guarantee_flags: contextra_crypto::GUARANTEE_GATED
                    | contextra_crypto::GUARANTEE_PURGED
                    | contextra_crypto::GUARANTEE_CRYPTO_ERASED,
                timestamp_utc_ms: 1_700_000_000_123,
                witness_merkle_root: [0x55; 32],
                exceptions: Vec::new(),
            },
        )
        .unwrap();
        let (id, ts) = decode_proof_retention_meta(proof.as_bytes()).unwrap();
        assert_eq!(id, ErasureId([0x22; 16]));
        assert_eq!(ts, 1_700_000_000_123);
        assert!(decode_proof_retention_meta(b"kaputt").is_err());
    }
}
