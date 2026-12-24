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
const RECEIPT_PREFIX: &str = "erase-receipt:";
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
}
