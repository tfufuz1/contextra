//! Persistenter Legal-Hold-Speicher für den Erasure-Kernel (`AP4`, `D-222` Nr. 12, `L-8`).
//!
//! Persistiert aktive Legal Holds atomar in `<erasure_dir>/holds.bin` (Magic `CTXHLD01`,
//! handgeschriebenes Little-Endian-Binärformat ohne `serde_json`/`bincode`).
//!
//! ## Sicherheits- und Datenschutzinvarianten
//! - **PII-frei (`B-500`):** Speichert pro Dokument ausschließlich `doc_key_hash: [u8; 32]`
//!   (zusammen mit `tenant: u32` und `collection: u32`), niemals Klartext-`doc_key`s.
//! - **Verschlüsselung im Ruhezustand:** In verschlüsselten Stores wird die gesamte Payload mit
//!   dem domänengetrennten Dateischlüssel (`km.derive_file_key(b"erasure/holds.bin")`) und dem
//!   16-Byte-Dateikopf als AAD authentifiziert verschlüsselt, sodass `holds.bin` im Chiffrat
//!   keinerlei Metadaten preisgibt. Klartext-Dateien werden im verschlüsselten Store fail-closed
//!   abgewiesen.
//! - **Atomarität:** Jede Änderung wird über [`StoreIo::write_atomic`] (`temp -> sync_all ->
//!   rename -> sync_dir`) geschrieben; bei Schreibfehlern bleibt der In-Memory-Stand unverändert.

use crate::erasure::journal::ByteReader;
use crate::io_seam::StoreIo;
use contextra_crypto::KeyManager;
use contextra_ports::erasure::{DocScope, KeyPattern, KeyRevocationTarget, ResolvedScope, Verdict};
use contextra_types::{ErasureError, ErasureId, ErasureIoStage};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;
use std::sync::Arc;

/// Dateiname des persistenten Legal-Hold-Registers im Erasure-Verzeichnis.
pub(crate) const HOLDS_FILE_NAME: &str = "holds.bin";

const HOLDS_MAGIC: &[u8; 8] = b"CTXHLD01";
const HOLDS_VERSION: u16 = 1;
const HOLDS_FLAG_PLAIN: u8 = 0;
const HOLDS_FLAG_ENCRYPTED: u8 = 1;
const HOLDS_HEADER_LEN: usize = 16;
const HOLDS_CHECKSUM_LEN: usize = 32;
const HOLDS_NONCE_LEN: usize = 12;
const HOLDS_TAG_LEN: usize = 16;
const HOLDS_FILE_KEY_INFO: &[u8] = b"erasure/holds.bin";

/// Domäne für den 32-Byte-Dokument-Hash; die ersten 16 Bytes entsprechen exakt
/// `lsm::doc_keys::document_id` (`CTX-DOC-DEK-V1`).
const DOC_HASH_DOMAIN: &[u8] = b"CTX-DOC-DEK-V1";
/// Domäne für den deterministisch abgeleiteten 16-Byte-Bezeichner eines `KeyKind::Hold`-DEK.
const HOLD_DEK_ID_DOMAIN: &[u8] = b"CTX-HOLD-DEK-V1";
/// Domäne für synthetische Gate-IDs von `Restricted`-Holds ohne explizite `ErasureId`.
const HOLD_GATE_ID_DOMAIN: &[u8] = b"CTX-HOLD-GATE-V1";

const MAX_DOCS: usize = 1_000_000;
const MAX_HOLDS_PER_DOC: usize = 65_536;

/// Berechnet den deterministischen 32-Byte-Dokument-Hash ohne I/O.
///
/// Die ersten 16 Bytes sind bitgleich zu `lsm::doc_keys::document_id`, sodass
/// `KeyRevocationTarget::KIND_DOCUMENT` direkt gegen `doc_key_hash[..16]` geprüft werden kann.
pub(crate) fn document_id_32(
    store_id: &[u8; 16],
    tenant: u64,
    col: u32,
    doc_key: &[u8],
) -> [u8; 32] {
    let mut hasher = blake3::Hasher::new();
    hasher.update(DOC_HASH_DOMAIN);
    hasher.update(store_id);
    hasher.update(&tenant.to_le_bytes());
    hasher.update(&col.to_le_bytes());
    hasher.update(doc_key);
    *hasher.finalize().as_bytes()
}

/// Leitet die 16-Byte-Kennung des zugehörigen `KeyKind::Hold`-DEK stabil und PII-frei ab.
pub(crate) fn hold_dek_id(
    store_id: &[u8; 16],
    tenant: u32,
    col: u32,
    doc_key_hash: &[u8; 32],
) -> [u8; 16] {
    let mut hasher = blake3::Hasher::new();
    hasher.update(HOLD_DEK_ID_DOMAIN);
    hasher.update(store_id);
    hasher.update(&tenant.to_le_bytes());
    hasher.update(&col.to_le_bytes());
    hasher.update(doc_key_hash);
    let mut out = [0u8; 16];
    hasher.finalize_xof().fill(&mut out);
    out
}

/// Deterministische Gate-ID für einen `Restricted`-Hold ohne explizite `ErasureId`.
pub(crate) fn synthetic_hold_gate_id(doc_key_hash: &[u8; 32]) -> ErasureId {
    let mut hasher = blake3::Hasher::new();
    hasher.update(HOLD_GATE_ID_DOMAIN);
    hasher.update(doc_key_hash);
    let mut out = [0u8; 16];
    hasher.finalize_xof().fill(&mut out);
    ErasureId(out)
}

/// Öffentliche Darstellung eines aktiven Legal-Hold-Eintrags (`AP4`, `D-222` Nr. 12).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LegalHoldRecord {
    /// Mandant des gehaltenen Dokuments.
    pub tenant: u32,
    /// Collection-Kennung innerhalb des Mandanten.
    pub collection: u32,
    /// PII-freier 32-Byte-Hash des Dokumentschlüssels.
    pub doc_key_hash: [u8; 32],
    /// Eindeutige Hold-Kennung innerhalb des Dokuments.
    pub hold_id: String,
    /// Begründung für den Legal Hold.
    pub reason: String,
    /// Erstellungszeitpunkt in Unix-Millisekunden (aus der Store-Uhr).
    pub created_at_ms: u64,
    /// `KeyId` eines `KeyKind::Hold`-DEK in `SubjectKeyStore`, falls verschlüsselter v2-Store.
    pub hold_key_id: Option<u64>,
    /// `true`, wenn bereits ein Löschauftrag auf dieses Dokument traf (`GatePhase::Restricted`).
    pub restricted: bool,
}

/// Ergebnis der Freigabe eines Legal Holds (`AP4`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum LegalHoldReleaseOutcome {
    /// Mindestens ein weiterer Hold bleibt auf dem Dokument aktiv.
    StillHeld {
        /// Anzahl der verbleibenden aktiven Holds.
        remaining_holds: usize,
        /// `true`, wenn das Dokument im Zustand `Restricted` auf Löschung wartet.
        restricted: bool,
    },
    /// Letzter Hold eines nicht gelöschten Dokuments fiel → regulär `Live`.
    ReleasedLive,
    /// Letzter Hold eines als `Restricted` markierten Dokuments fiel → bleibt für reguläre Leser
    /// gesperrt und darf nun physisch bereinigt werden.
    ReadyToPurge {
        /// Zugehörige Löschauftrags-ID, sofern bekannt.
        erasure_id: Option<ErasureId>,
    },
}

/// Interner Eintrag eines einzelnen Holds pro Dokument.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct HoldEntry {
    pub hold_id: String,
    pub reason: String,
    pub created_at_ms: u64,
    pub hold_key_id: Option<u64>,
}

/// Persistierter Legal-Hold-Zustand eines Dokuments (PII-frei).
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) struct DocHolds {
    pub tenant: u32,
    pub collection: u32,
    pub doc_key_hash: [u8; 32],
    pub holds: BTreeMap<String, HoldEntry>,
    pub restricted: bool,
    pub erasure_id: Option<ErasureId>,
}

impl DocHolds {
    fn to_records(&self) -> Vec<LegalHoldRecord> {
        self.holds
            .values()
            .map(|entry| LegalHoldRecord {
                tenant: self.tenant,
                collection: self.collection,
                doc_key_hash: self.doc_key_hash,
                hold_id: entry.hold_id.clone(),
                reason: entry.reason.clone(),
                created_at_ms: entry.created_at_ms,
                hold_key_id: entry.hold_key_id,
                restricted: self.restricted,
            })
            .collect()
    }
}

/// Ergebnis beim Öffnen des Legal-Hold-Registers.
pub(crate) struct HoldStoreOpenResult {
    pub store: HoldStore,
    /// `true`, wenn `holds.bin` auf Platte beschädigt oder nicht entschlüsselbar war
    /// (Kernel muss fail-closed starten).
    pub corrupt: bool,
}

/// Ergebnis beim Entfernen eines Holds aus [`HoldStore`].
pub(crate) struct HoldRemoveResult {
    /// `Some(key_id)` falls der letzte Hold des Dokuments fiel und ein `Hold-DEK` zugeordnet war.
    pub released_last_hold_key_id: Option<u64>,
}

/// Persistenter Speicher für Legal Holds (`<erasure_dir>/holds.bin`).
pub(crate) struct HoldStore {
    io: StoreIo,
    dir: PathBuf,
    path: PathBuf,
    file_key: Option<Arc<KeyManager>>,
    docs: BTreeMap<[u8; 32], DocHolds>,
}

impl HoldStore {
    /// Öffnet `<dir>/holds.bin` (sofern vorhanden) und prüft Integrität bzw. AEAD-Authentizität.
    pub(crate) async fn open_with_key(
        io: StoreIo,
        dir: PathBuf,
        key_manager: Option<Arc<KeyManager>>,
    ) -> Result<HoldStoreOpenResult, ErasureError> {
        let file_key = match key_manager {
            Some(km) => Some(Arc::new(km.derive_file_key(HOLDS_FILE_KEY_INFO).map_err(
                |e| ErasureError::Io(format!("holds key derivation failed: {e}")),
            )?)),
            None => None,
        };
        let path = dir.join(HOLDS_FILE_NAME);
        let exists = io
            .exists(&path)
            .await
            .map_err(|e| ErasureError::from((ErasureIoStage::Scan, &e)))?;
        if !exists {
            return Ok(HoldStoreOpenResult {
                store: Self {
                    io,
                    dir,
                    path,
                    file_key,
                    docs: BTreeMap::new(),
                },
                corrupt: false,
            });
        }
        let bytes = io
            .read(&path)
            .await
            .map_err(|e| ErasureError::from((ErasureIoStage::Scan, &e)))?;
        match Self::decode_docs(&bytes, file_key.as_deref()) {
            Ok(docs) => Ok(HoldStoreOpenResult {
                store: Self {
                    io,
                    dir,
                    path,
                    file_key,
                    docs,
                },
                corrupt: false,
            }),
            Err(err) => {
                tracing::error!(
                    path = %path.display(),
                    error = %err,
                    "erasure/holds.bin korrupt oder nicht entschlüsselbar — Fail-Closed"
                );
                Ok(HoldStoreOpenResult {
                    store: Self {
                        io,
                        dir,
                        path,
                        file_key,
                        docs: BTreeMap::new(),
                    },
                    corrupt: true,
                })
            }
        }
    }

    pub(crate) fn docs(&self) -> &BTreeMap<[u8; 32], DocHolds> {
        &self.docs
    }

    pub(crate) fn get_doc(&self, doc_key_hash: &[u8; 32]) -> Option<&DocHolds> {
        self.docs.get(doc_key_hash)
    }

    /// Fügt einen Legal Hold ein (oder aktualisiert ihn idempotent) und persistiert atomar.
    pub(crate) async fn upsert_hold_and_persist(
        &mut self,
        tenant: u32,
        collection: u32,
        doc_key_hash: [u8; 32],
        entry: HoldEntry,
    ) -> Result<LegalHoldRecord, ErasureError> {
        let backup = self.docs.get(&doc_key_hash).cloned();
        let restricted = {
            let doc = self.docs.entry(doc_key_hash).or_insert_with(|| DocHolds {
                tenant,
                collection,
                doc_key_hash,
                holds: BTreeMap::new(),
                restricted: false,
                erasure_id: None,
            });
            doc.tenant = tenant;
            doc.collection = collection;
            doc.holds.insert(entry.hold_id.clone(), entry.clone());
            doc.restricted
        };
        if let Err(err) = self.persist().await {
            match backup {
                Some(prev) => {
                    self.docs.insert(doc_key_hash, prev);
                }
                None => {
                    self.docs.remove(&doc_key_hash);
                }
            }
            return Err(err);
        }
        Ok(LegalHoldRecord {
            tenant,
            collection,
            doc_key_hash,
            hold_id: entry.hold_id,
            reason: entry.reason,
            created_at_ms: entry.created_at_ms,
            hold_key_id: entry.hold_key_id,
            restricted,
        })
    }

    /// Entfernt einen Legal Hold und persistiert atomar; bei Schreibfehler wird der Vorzustand
    /// vollständig wiederhergestellt.
    pub(crate) async fn remove_hold_and_persist(
        &mut self,
        doc_key_hash: &[u8; 32],
        hold_id: &str,
    ) -> Result<Option<HoldRemoveResult>, ErasureError> {
        let Some(backup) = self.docs.get(doc_key_hash).cloned() else {
            return Ok(None);
        };
        let Some(removed_entry) = self
            .docs
            .get_mut(doc_key_hash)
            .and_then(|doc| doc.holds.remove(hold_id))
        else {
            return Ok(None);
        };
        let is_empty = self
            .docs
            .get(doc_key_hash)
            .is_none_or(|doc| doc.holds.is_empty());
        let released_last_hold_key_id = if is_empty {
            self.docs.remove(doc_key_hash);
            removed_entry.hold_key_id
        } else {
            None
        };
        if let Err(err) = self.persist().await {
            self.docs.insert(*doc_key_hash, backup);
            return Err(err);
        }
        Ok(Some(HoldRemoveResult {
            released_last_hold_key_id,
        }))
    }

    /// Markiert ein gehaltenes Dokument dauerhaft als `restricted = true` und persistiert atomar.
    pub(crate) async fn mark_restricted_and_persist(
        &mut self,
        doc_key_hash: &[u8; 32],
        erasure_id: Option<ErasureId>,
    ) -> Result<bool, ErasureError> {
        let Some(backup) = self.docs.get(doc_key_hash).cloned() else {
            return Ok(false);
        };
        if let Some(doc) = self.docs.get_mut(doc_key_hash) {
            doc.restricted = true;
            if doc.erasure_id.is_none() {
                doc.erasure_id = erasure_id;
            }
        }
        if let Err(err) = self.persist().await {
            self.docs.insert(*doc_key_hash, backup);
            return Err(err);
        }
        Ok(true)
    }

    /// Liefert alle aktiven Legal Holds für einen Mandanten (optional gefiltert auf eine Collection).
    pub(crate) fn list(&self, tenant: u32, col: Option<u32>) -> Vec<LegalHoldRecord> {
        let mut out = Vec::new();
        for doc in self.docs.values() {
            if doc.tenant == tenant && col.is_none_or(|c| doc.collection == c) {
                out.extend(doc.to_records());
            }
        }
        out
    }

    /// Liefert alle aktiven Legal Holds für das adressierte Dokument.
    pub(crate) fn active_for_doc(&self, doc_key_hash: &[u8; 32]) -> Vec<LegalHoldRecord> {
        self.docs
            .get(doc_key_hash)
            .map_or_else(Vec::new, DocHolds::to_records)
    }

    /// Liefert die 16-Byte-DEK-Kennungen (`doc_key_hash[..16]`) aller aktuell gehaltenen Dokumente
    /// (Schutz gegen `collect_orphan_deks`).
    pub(crate) fn held_dek_hashes_16(&self) -> Vec<[u8; 16]> {
        self.docs
            .keys()
            .filter_map(|hash| hash.first_chunk::<16>().copied())
            .collect()
    }

    /// Liefert alle aktiven Hold-Kennungen, deren geschütztes Dokument oder Hold-DEK von
    /// `targets` widerrufen würde.
    pub(crate) fn matching_holds_for_key_targets(
        &self,
        store_id: Option<[u8; 16]>,
        targets: &[KeyRevocationTarget],
    ) -> Vec<String> {
        if self.docs.is_empty() || targets.is_empty() {
            return Vec::new();
        }
        let mut matched = BTreeSet::new();
        for target in targets {
            match target.kind {
                KeyRevocationTarget::KIND_DOCUMENT => {
                    for doc in self.docs.values() {
                        if doc.doc_key_hash.first_chunk::<16>() == Some(&target.id_hash) {
                            for hold_id in doc.holds.keys() {
                                matched.insert(hold_id.clone());
                            }
                        }
                    }
                }
                KeyRevocationTarget::KIND_HOLD => {
                    if let Some(sid) = store_id {
                        for doc in self.docs.values() {
                            if hold_dek_id(&sid, doc.tenant, doc.collection, &doc.doc_key_hash)
                                == target.id_hash
                            {
                                for hold_id in doc.holds.keys() {
                                    matched.insert(hold_id.clone());
                                }
                            }
                        }
                    }
                }
                _ => {}
            }
        }
        matched.into_iter().collect()
    }

    /// Liefert alle aktiven Hold-Kennungen, die mit dem Löschbereich `scope` überlappen.
    pub(crate) fn matching_holds_for_scope(
        &self,
        store_id: Option<[u8; 16]>,
        scope: &ResolvedScope,
    ) -> Vec<String> {
        if self.docs.is_empty() {
            return Vec::new();
        }
        let mut matched = BTreeSet::new();
        for (pattern, verdict) in scope.keys.rules() {
            if *verdict != Verdict::In {
                continue;
            }
            match pattern {
                KeyPattern::Exact(raw) => {
                    if let Some(sid) = store_id {
                        if let Some((tenant, col, doc_key)) =
                            crate::record::decode_manifest_key(raw)
                        {
                            let hash = document_id_32(
                                &sid,
                                tenant.as_u64(),
                                col.as_u32(),
                                doc_key.as_bytes(),
                            );
                            if let Some(doc) = self.docs.get(&hash) {
                                for hold_id in doc.holds.keys() {
                                    matched.insert(hold_id.clone());
                                }
                            }
                        }
                    }
                    if raw.len() == 32 {
                        if let Some(hash) = raw.first_chunk::<32>() {
                            if let Some(doc) = self.docs.get(hash) {
                                for hold_id in doc.holds.keys() {
                                    matched.insert(hold_id.clone());
                                }
                            }
                        }
                    }
                }
                KeyPattern::Prefix(prefix) => {
                    for doc in self.docs.values() {
                        if prefix_overlaps_doc(prefix, doc.tenant, doc.collection) {
                            for hold_id in doc.holds.keys() {
                                matched.insert(hold_id.clone());
                            }
                        }
                    }
                }
            }
        }
        for ds in &scope.docs {
            if let DocScope::Tenant { tenant } = ds {
                for doc in self.docs.values() {
                    if u64::from(doc.tenant) == tenant.as_u64() {
                        for hold_id in doc.holds.keys() {
                            matched.insert(hold_id.clone());
                        }
                    }
                }
            }
        }
        matched.into_iter().collect()
    }

    async fn persist(&self) -> Result<(), ErasureError> {
        self.io
            .create_dir_all(&self.dir)
            .await
            .map_err(|e| ErasureError::from((ErasureIoStage::Rewrite, &e)))?;
        let encoded = Self::encode_docs(&self.docs, self.file_key.as_deref())?;
        self.io
            .write_atomic(&self.path, encoded)
            .await
            .map_err(|e| ErasureError::from((ErasureIoStage::Rewrite, &e)))?;
        Ok(())
    }

    pub(crate) fn encode_docs(
        docs: &BTreeMap<[u8; 32], DocHolds>,
        file_key: Option<&KeyManager>,
    ) -> Result<Vec<u8>, ErasureError> {
        let payload = Self::encode_payload(docs)?;
        let payload_len = u32::try_from(payload.len())
            .map_err(|_| ErasureError::InvalidTarget("holds payload exceeds u32"))?;

        match file_key {
            Some(fk) => {
                let header = encode_header(HOLDS_FLAG_ENCRYPTED, payload_len);
                let (ct, nonce, tag) = fk
                    .encrypt_auto_nonce_with_aad(&header, &payload)
                    .map_err(|e| ErasureError::Io(format!("holds encryption failed: {e}")))?;
                if ct.len() != payload.len() {
                    return Err(ErasureError::Io(
                        "unexpected holds ciphertext length".into(),
                    ));
                }
                let mut out = Vec::with_capacity(
                    HOLDS_HEADER_LEN + HOLDS_NONCE_LEN + HOLDS_TAG_LEN + ct.len(),
                );
                out.extend_from_slice(&header);
                out.extend_from_slice(&nonce);
                out.extend_from_slice(&tag);
                out.extend_from_slice(&ct);
                Ok(out)
            }
            None => {
                let header = encode_header(HOLDS_FLAG_PLAIN, payload_len);
                let mut out =
                    Vec::with_capacity(HOLDS_HEADER_LEN + payload.len() + HOLDS_CHECKSUM_LEN);
                out.extend_from_slice(&header);
                out.extend_from_slice(&payload);
                let digest = blake3::hash(&out);
                out.extend_from_slice(digest.as_bytes());
                Ok(out)
            }
        }
    }

    pub(crate) fn decode_docs(
        bytes: &[u8],
        file_key: Option<&KeyManager>,
    ) -> Result<BTreeMap<[u8; 32], DocHolds>, ErasureError> {
        let Some((header, rest)) = bytes.split_at_checked(HOLDS_HEADER_LEN) else {
            return Err(ErasureError::Io("holds.bin abgeschnitten (Header)".into()));
        };
        if header.get(..8) != Some(HOLDS_MAGIC.as_slice()) {
            return Err(ErasureError::Io("holds.bin ungültiges Magic".into()));
        }
        let version = header
            .get(8..10)
            .and_then(|s| s.first_chunk::<2>().copied())
            .map(u16::from_le_bytes);
        if version != Some(HOLDS_VERSION) {
            return Err(ErasureError::Io(
                "holds.bin nicht unterstützte Version".into(),
            ));
        }
        let Some(&flags) = header.get(10) else {
            return Err(ErasureError::Io("holds.bin Header-Flags fehlen".into()));
        };
        if header.get(11) != Some(&0u8) {
            return Err(ErasureError::Io(
                "holds.bin reserviertes Header-Byte gesetzt".into(),
            ));
        }
        let payload_len = header
            .get(12..16)
            .and_then(|s| s.first_chunk::<4>().copied())
            .map(u32::from_le_bytes)
            .ok_or_else(|| ErasureError::Io("holds.bin Payload-Länge fehlt".into()))?;
        let payload_len_usize = usize::try_from(payload_len)
            .map_err(|_| ErasureError::Io("holds.bin Payload-Länge überläuft usize".into()))?;

        match (flags, file_key) {
            (HOLDS_FLAG_PLAIN, None) => {
                let Some((payload, checksum)) = rest.split_at_checked(payload_len_usize) else {
                    return Err(ErasureError::Io("holds.bin abgeschnitten (Payload)".into()));
                };
                if checksum.len() != HOLDS_CHECKSUM_LEN {
                    return Err(ErasureError::Io(
                        "holds.bin ungültige Prüfsummenlänge oder Nachlauf".into(),
                    ));
                }
                let signed_len = HOLDS_HEADER_LEN
                    .checked_add(payload_len_usize)
                    .ok_or_else(|| ErasureError::Io("holds.bin Längenüberlauf".into()))?;
                let signed_slice = bytes
                    .get(..signed_len)
                    .ok_or_else(|| ErasureError::Io("holds.bin Bereichsfehler".into()))?;
                let expected = blake3::hash(signed_slice);
                if expected.as_bytes().as_slice() != checksum {
                    return Err(ErasureError::Io(
                        "holds.bin BLAKE3-Prüfsumme fehlerhaft".into(),
                    ));
                }
                Self::decode_payload(payload)
            }
            (HOLDS_FLAG_ENCRYPTED, Some(fk)) => {
                let Some((nonce_slice, after_nonce)) = rest.split_at_checked(HOLDS_NONCE_LEN)
                else {
                    return Err(ErasureError::Io("holds.bin abgeschnitten (Nonce)".into()));
                };
                let Some((tag_slice, ct)) = after_nonce.split_at_checked(HOLDS_TAG_LEN) else {
                    return Err(ErasureError::Io("holds.bin abgeschnitten (Tag)".into()));
                };
                if ct.len() != payload_len_usize {
                    return Err(ErasureError::Io(
                        "holds.bin Chiffrat-Länge passt nicht zum Header".into(),
                    ));
                }
                let nonce: [u8; HOLDS_NONCE_LEN] = nonce_slice
                    .try_into()
                    .map_err(|_| ErasureError::Io("holds.bin Nonce-Länge".into()))?;
                let tag: [u8; HOLDS_TAG_LEN] = tag_slice
                    .try_into()
                    .map_err(|_| ErasureError::Io("holds.bin Tag-Länge".into()))?;
                let plain = fk
                    .decrypt_with_nonce_and_aad(&nonce, header, ct, &tag)
                    .map_err(|_| {
                        ErasureError::Io("holds.bin AEAD-Prüfung fehlgeschlagen".into())
                    })?;
                Self::decode_payload(&plain)
            }
            (HOLDS_FLAG_PLAIN, Some(_)) => Err(ErasureError::Io(
                "holds.bin im Klartext in verschlüsseltem Store abgelehnt".into(),
            )),
            (HOLDS_FLAG_ENCRYPTED, None) => Err(ErasureError::Io(
                "holds.bin verschlüsselt, aber kein Store-Schlüssel vorhanden".into(),
            )),
            _ => Err(ErasureError::Io("holds.bin unbekannte Header-Flags".into())),
        }
    }

    fn encode_payload(docs: &BTreeMap<[u8; 32], DocHolds>) -> Result<Vec<u8>, ErasureError> {
        let non_empty_count = docs.values().filter(|d| !d.holds.is_empty()).count();
        let doc_count = u32::try_from(non_empty_count)
            .map_err(|_| ErasureError::InvalidTarget("too many held documents"))?;
        let mut out = Vec::with_capacity(4 + non_empty_count.saturating_mul(96));
        out.extend_from_slice(&doc_count.to_le_bytes());

        for doc in docs.values() {
            if doc.holds.is_empty() {
                continue;
            }
            out.extend_from_slice(&doc.tenant.to_le_bytes());
            out.extend_from_slice(&doc.collection.to_le_bytes());
            out.extend_from_slice(&doc.doc_key_hash);
            out.push(u8::from(doc.restricted));
            match doc.erasure_id {
                Some(eid) => {
                    out.push(1);
                    out.extend_from_slice(&eid.0);
                }
                None => out.push(0),
            }
            let hold_count = u32::try_from(doc.holds.len())
                .map_err(|_| ErasureError::InvalidTarget("too many holds on document"))?;
            out.extend_from_slice(&hold_count.to_le_bytes());
            for entry in doc.holds.values() {
                let id_bytes = entry.hold_id.as_bytes();
                let id_len = u16::try_from(id_bytes.len())
                    .map_err(|_| ErasureError::InvalidTarget("hold_id exceeds u16"))?;
                let reason_bytes = entry.reason.as_bytes();
                let reason_len = u16::try_from(reason_bytes.len())
                    .map_err(|_| ErasureError::InvalidTarget("hold reason exceeds u16"))?;
                out.extend_from_slice(&id_len.to_le_bytes());
                out.extend_from_slice(id_bytes);
                out.extend_from_slice(&reason_len.to_le_bytes());
                out.extend_from_slice(reason_bytes);
                out.extend_from_slice(&entry.created_at_ms.to_le_bytes());
                match entry.hold_key_id {
                    Some(kid) => {
                        out.push(1);
                        out.extend_from_slice(&kid.to_le_bytes());
                    }
                    None => out.push(0),
                }
            }
        }
        Ok(out)
    }

    fn decode_payload(payload: &[u8]) -> Result<BTreeMap<[u8; 32], DocHolds>, ErasureError> {
        let mut r = ByteReader::new(payload);
        let doc_count = usize::try_from(r.read_u32()?)
            .map_err(|_| ErasureError::Io("holds doc_count überläuft usize".into()))?;
        if doc_count > MAX_DOCS {
            return Err(ErasureError::Io(
                "holds.bin Dokumentanzahl übersteigt Limit".into(),
            ));
        }
        let mut docs = BTreeMap::new();
        for _ in 0..doc_count {
            let tenant = r.read_u32()?;
            let collection = r.read_u32()?;
            let doc_key_hash = r.read_arr32()?;
            let restricted = match r.read_u8()? {
                0 => false,
                1 => true,
                _ => {
                    return Err(ErasureError::Io(
                        "holds.bin ungültiges restricted-Flag".into(),
                    ))
                }
            };
            let erasure_id = match r.read_u8()? {
                0 => None,
                1 => Some(ErasureId(r.read_arr32_or_16()?)),
                _ => {
                    return Err(ErasureError::Io(
                        "holds.bin ungültiges erasure_id-Flag".into(),
                    ))
                }
            };
            let hold_count = usize::try_from(r.read_u32()?)
                .map_err(|_| ErasureError::Io("holds hold_count überläuft usize".into()))?;
            if hold_count == 0 || hold_count > MAX_HOLDS_PER_DOC {
                return Err(ErasureError::Io(
                    "holds.bin ungültige Hold-Anzahl je Dokument".into(),
                ));
            }
            let mut holds = BTreeMap::new();
            for _ in 0..hold_count {
                let id_len = usize::from(r.read_u16()?);
                let id_bytes = r.read_bytes(id_len)?;
                let hold_id = std::str::from_utf8(id_bytes)
                    .map_err(|_| ErasureError::Io("holds.bin ungültiges UTF-8 in hold_id".into()))?
                    .to_string();
                if hold_id.is_empty() {
                    return Err(ErasureError::Io("holds.bin leere hold_id".into()));
                }
                let reason_len = usize::from(r.read_u16()?);
                let reason_bytes = r.read_bytes(reason_len)?;
                let reason = std::str::from_utf8(reason_bytes)
                    .map_err(|_| ErasureError::Io("holds.bin ungültiges UTF-8 in reason".into()))?
                    .to_string();
                let created_at_ms = r.read_u64()?;
                let hold_key_id = match r.read_u8()? {
                    0 => None,
                    1 => Some(r.read_u64()?),
                    _ => {
                        return Err(ErasureError::Io(
                            "holds.bin ungültiges hold_key_id-Flag".into(),
                        ))
                    }
                };
                holds.insert(
                    hold_id.clone(),
                    HoldEntry {
                        hold_id,
                        reason,
                        created_at_ms,
                        hold_key_id,
                    },
                );
            }
            docs.insert(
                doc_key_hash,
                DocHolds {
                    tenant,
                    collection,
                    doc_key_hash,
                    holds,
                    restricted,
                    erasure_id,
                },
            );
        }
        if !r.is_empty() {
            return Err(ErasureError::Io(
                "holds.bin enthält unerwartete Nachlauf-Bytes".into(),
            ));
        }
        Ok(docs)
    }
}

fn encode_header(flags: u8, payload_len: u32) -> [u8; HOLDS_HEADER_LEN] {
    let mut header = [0u8; HOLDS_HEADER_LEN];
    let bytes = HOLDS_MAGIC
        .iter()
        .copied()
        .chain(HOLDS_VERSION.to_le_bytes())
        .chain([flags, 0u8])
        .chain(payload_len.to_le_bytes());
    for (dst, src) in header.iter_mut().zip(bytes) {
        *dst = src;
    }
    header
}

/// Prüft konservativ, ob ein Schlüsselpräfix (z. B. `t:1:` oder `t:1:c:2:`) ein Dokument in
/// `(tenant, collection)` treffen kann. Verhindert Falsch-Positive wie `t:7:` vs `t:70:`.
pub(crate) fn prefix_overlaps_doc(prefix: &[u8], tenant: u32, collection: u32) -> bool {
    if prefix.is_empty() {
        return true;
    }
    let Ok(s) = std::str::from_utf8(prefix) else {
        return false;
    };
    let Some(rest) = s.strip_prefix("t:") else {
        return false;
    };
    let Some((t_str, after_t)) = rest.split_once(':') else {
        return tenant.to_string().starts_with(rest);
    };
    let Ok(parsed_tenant) = t_str.parse::<u64>() else {
        return false;
    };
    if parsed_tenant != u64::from(tenant) {
        return false;
    }
    if after_t.is_empty() {
        return true;
    }
    let Some(after_c) = after_t.strip_prefix("c:") else {
        return false;
    };
    let Some((c_str, _)) = after_c.split_once(':') else {
        return collection.to_string().starts_with(after_c);
    };
    let Ok(parsed_col) = c_str.parse::<u32>() else {
        return false;
    };
    parsed_col == collection
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::lsm::{LsmConfig, LsmStorage};
    use crate::record::manifest_key;
    use contextra_ports::erasure::{
        EraseRequest, EraseTarget, KeyPattern, KeyRevocationTarget, KeyScope, ResolvedScope,
        Verdict,
    };
    use contextra_ports::gate::{DiscardRule, GateDecision};
    use contextra_ports::scanner::ScanTechnique;
    use contextra_types::{
        CatalogColId, ContextraError, DocKey, ErasureException, ErasurePolicy, ErasureReason,
        RequestContext, Seq, TargetKind, TenantId, TxId,
    };

    fn sample_docs() -> BTreeMap<[u8; 32], DocHolds> {
        let mut docs = BTreeMap::new();
        let hash = document_id_32(&[0x11; 16], 1, 2, b"geheim-doc@example.com");
        let mut holds = BTreeMap::new();
        holds.insert(
            "hold-2026-a".to_string(),
            HoldEntry {
                hold_id: "hold-2026-a".to_string(),
                reason: "Behördliche Anordnung §42".to_string(),
                created_at_ms: 1_700_000_000_000,
                hold_key_id: Some(7),
            },
        );
        docs.insert(
            hash,
            DocHolds {
                tenant: 1,
                collection: 2,
                doc_key_hash: hash,
                holds,
                restricted: true,
                erasure_id: Some(ErasureId([0xAB; 16])),
            },
        );
        docs
    }

    #[test]
    fn roundtrip_klartext_und_verschluesselt_ohne_pii_leak() {
        let docs = sample_docs();

        // 1. Klartext-Roundtrip
        let plain_bytes = HoldStore::encode_docs(&docs, None).unwrap();
        assert!(plain_bytes.starts_with(HOLDS_MAGIC));
        assert!(
            !plain_bytes
                .windows(b"geheim-doc@example.com".len())
                .any(|w| w == b"geheim-doc@example.com"),
            "Klartext-doc_key darf niemals in holds.bin auftauchen"
        );
        let decoded_plain = HoldStore::decode_docs(&plain_bytes, None).unwrap();
        assert_eq!(decoded_plain, docs);

        // 2. Verschlüsselter Roundtrip (weder hold_id noch reason im Chiffrat sichtbar)
        let km = KeyManager::try_new("holds-test-pass", &[0x55; 32]).unwrap();
        let fk = km.derive_file_key(HOLDS_FILE_KEY_INFO).unwrap();
        let enc_bytes = HoldStore::encode_docs(&docs, Some(&fk)).unwrap();
        assert!(enc_bytes.starts_with(HOLDS_MAGIC));
        for secret in [
            b"hold-2026-a".as_slice(),
            "Behördliche Anordnung".as_bytes(),
            b"geheim-doc@example.com".as_slice(),
        ] {
            assert!(
                !enc_bytes.windows(secret.len()).any(|w| w == secret),
                "Verschlüsselte holds.bin darf keine Metadaten im Klartext enthalten"
            );
        }
        let decoded_enc = HoldStore::decode_docs(&enc_bytes, Some(&fk)).unwrap();
        assert_eq!(decoded_enc, docs);
    }

    #[test]
    fn korruption_und_schluesselverwechslung_werden_fail_closed_abgelehnt() {
        let docs = sample_docs();
        let plain_bytes = HoldStore::encode_docs(&docs, None).unwrap();

        // Bitflip in Klartext-Payload -> BLAKE3-Fehler
        let mut flipped_plain = plain_bytes.clone();
        flipped_plain[HOLDS_HEADER_LEN] ^= 0x01;
        assert!(HoldStore::decode_docs(&flipped_plain, None).is_err());

        // Falsches Magic
        let mut bad_magic = plain_bytes.clone();
        bad_magic[0] = b'X';
        assert!(HoldStore::decode_docs(&bad_magic, None).is_err());

        // Nachlauf-Bytes
        let mut trailing = plain_bytes.clone();
        trailing.push(0x99);
        assert!(HoldStore::decode_docs(&trailing, None).is_err());

        // Klartext-Datei im verschlüsselten Store -> abgelehnt
        let km = KeyManager::try_new("holds-pass-1", &[0x33; 32]).unwrap();
        let fk = km.derive_file_key(HOLDS_FILE_KEY_INFO).unwrap();
        assert!(HoldStore::decode_docs(&plain_bytes, Some(&fk)).is_err());

        // Verschlüsselte Datei ohne Schlüssel oder mit falschem Schlüssel -> abgelehnt
        let enc_bytes = HoldStore::encode_docs(&docs, Some(&fk)).unwrap();
        assert!(HoldStore::decode_docs(&enc_bytes, None).is_err());

        let other_km = KeyManager::try_new("holds-pass-2", &[0x33; 32]).unwrap();
        let other_fk = other_km.derive_file_key(HOLDS_FILE_KEY_INFO).unwrap();
        assert!(HoldStore::decode_docs(&enc_bytes, Some(&other_fk)).is_err());

        // Bitflip im Chiffrat -> AEAD-Fehler
        let mut flipped_enc = enc_bytes.clone();
        if let Some(last) = flipped_enc.last_mut() {
            *last ^= 0x80;
        }
        assert!(HoldStore::decode_docs(&flipped_enc, Some(&fk)).is_err());
    }

    fn encrypted_cfg(path: &std::path::Path) -> LsmConfig {
        LsmConfig {
            path: path.to_path_buf(),
            encryption_passphrase: Some(Arc::new(contextra_crypto::SecretString::new(
                "legal-hold-secret".to_string(),
            ))),
            ..LsmConfig::default()
        }
    }

    fn doc_erase_plan(
        id: ErasureId,
        tenant: u32,
        col: u32,
        doc_key: &str,
    ) -> (EraseRequest, ResolvedScope) {
        let dk = DocKey::try_new(doc_key.as_bytes().to_vec()).unwrap();
        let mkey = manifest_key(TenantId(u64::from(tenant)), CatalogColId(col), &dk);
        let scope = KeyScope::new(vec![(KeyPattern::Exact(mkey.to_vec()), Verdict::In)]).unwrap();
        let target = EraseTarget::Document {
            tenant: TenantId(u64::from(tenant)),
            collection: "col".to_string(),
            key: doc_key.to_string(),
        };
        let plan = ResolvedScope::new(id, TargetKind::Document, &target, scope, Vec::new(), 0);
        let req = EraseRequest {
            id,
            target,
            reason: ErasureReason::UserRequest,
            policy: ErasurePolicy::default(),
        };
        (req, plan)
    }

    #[tokio::test]
    async fn set_legal_hold_blockiert_accept_with_keys_und_destroy_keys_fail_closed() {
        let dir = tempfile::tempdir().unwrap();
        let store = LsmStorage::open(encrypted_cfg(dir.path())).await.unwrap();
        let tenant = TenantId(1);
        let col = CatalogColId(1);
        let dk = DocKey::try_new(b"vertrag-4711".to_vec()).unwrap();
        store
            .ensure_document_keys(tenant, col, std::slice::from_ref(&dk))
            .await
            .unwrap();
        let dek_hash = store.document_key_hash(tenant, col, &dk).unwrap();

        let rec = store
            .set_legal_hold(1, 1, "vertrag-4711", "hold-audit-1", "Steuerprüfung")
            .await
            .unwrap();
        assert_eq!(rec.tenant, 1);
        assert_eq!(rec.collection, 1);
        assert_eq!(rec.hold_id, "hold-audit-1");
        assert!(
            rec.hold_key_id.is_some(),
            "Verschlüsselter v2-Store muss Hold-DEK anlegen"
        );
        assert_eq!(rec.doc_key_hash.first_chunk::<16>(), Some(&dek_hash));

        // 1. `accept_with_keys` mit dem Dokument-DEK muss fail-closed ablehnen.
        let id1 = ErasureId([0x11; 16]);
        let (req1, plan1) = doc_erase_plan(id1, 1, 1, "vertrag-4711");
        let rev_targets = vec![KeyRevocationTarget {
            kind: KeyRevocationTarget::KIND_DOCUMENT,
            id_hash: dek_hash,
        }];
        let kernel = store.erasure_kernel();
        assert!(matches!(
            kernel.accept_with_keys(&req1, &plan1, &rev_targets).await,
            Err(ErasureError::InvalidTransition)
        ));

        // 2. Auch wenn ein Auftrag vor dem Hold akzeptiert wurde (`Planned`), lehnt
        //    `destroy_keys` nach anschließendem `set_legal_hold` + `publish_gate` fail-closed ab
        //    und widerruft niemals den Schlüssel.
        let dk2 = DocKey::try_new(b"vertrag-4712".to_vec()).unwrap();
        store
            .ensure_document_keys(tenant, col, std::slice::from_ref(&dk2))
            .await
            .unwrap();
        let dek_hash_2 = store.document_key_hash(tenant, col, &dk2).unwrap();
        let id2 = ErasureId([0x22; 16]);
        let (req2, plan2) = doc_erase_plan(id2, 1, 1, "vertrag-4712");
        let rev_targets_2 = vec![KeyRevocationTarget {
            kind: KeyRevocationTarget::KIND_DOCUMENT,
            id_hash: dek_hash_2,
        }];
        kernel
            .accept_with_keys(&req2, &plan2, &rev_targets_2)
            .await
            .unwrap();
        store
            .set_legal_hold(1, 1, "vertrag-4712", "late-hold", "nachträglicher Hold")
            .await
            .unwrap();
        kernel.publish_gate(id2).await.unwrap();
        assert!(matches!(
            kernel.destroy_keys(id2).await,
            Err(ErasureError::InvalidTransition)
        ));

        store.close().await.unwrap();
    }

    #[tokio::test]
    async fn unverschluesselter_store_holds_roundtrip_und_neustart() {
        let dir = tempfile::tempdir().unwrap();
        let cfg = LsmConfig {
            path: dir.path().to_path_buf(),
            ..LsmConfig::default()
        };
        {
            let store = LsmStorage::open(cfg.clone()).await.unwrap();
            let rec = store
                .set_legal_hold(2, 5, "plain-doc", "h-plain", "Aufbewahrungspflicht")
                .await
                .unwrap();
            assert_eq!(rec.hold_key_id, None);
            assert!(!rec.restricted);
            store.close().await.unwrap();
        }
        {
            let store = LsmStorage::open(cfg).await.unwrap();
            let holds = store.active_holds_for_doc(2, 5, "plain-doc").await.unwrap();
            assert_eq!(holds.len(), 1);
            assert_eq!(holds[0].hold_id, "h-plain");
            assert_eq!(
                store
                    .release_legal_hold(2, 5, "plain-doc", "h-plain")
                    .await
                    .unwrap(),
                LegalHoldReleaseOutcome::ReleasedLive
            );
            store.close().await.unwrap();
        }
    }

    #[tokio::test]
    async fn neustart_erhaelt_holds_und_gate_restricted_und_release_pfade() {
        let dir = tempfile::tempdir().unwrap();
        let cfg = encrypted_cfg(dir.path());
        let eid = ErasureId([0x77; 16]);
        let mkey = manifest_key(
            TenantId(1),
            CatalogColId(3),
            &DocKey::try_new(b"doc-restricted".to_vec()).unwrap(),
        );
        let scope = KeyScope::new(vec![(KeyPattern::Exact(mkey.to_vec()), Verdict::In)]).unwrap();

        // Phase 1: Zwei Dokumente unter Hold setzen; eines davon als Restricted markieren.
        let doc_hash_restricted;
        {
            let store = LsmStorage::open(cfg.clone()).await.unwrap();
            let rec_live = store
                .set_legal_hold(1, 3, "doc-live", "h-live", "Aufbewahrung")
                .await
                .unwrap();
            assert!(!rec_live.restricted);

            let rec_rest = store
                .set_legal_hold(1, 3, "doc-restricted", "h-r1", "Verfahren 1")
                .await
                .unwrap();
            doc_hash_restricted = rec_rest.doc_key_hash;
            store
                .set_legal_hold(1, 3, "doc-restricted", "h-r2", "Verfahren 2")
                .await
                .unwrap();

            let active = store
                .mark_held_doc_restricted(1, 3, "doc-restricted", scope.clone(), Some(eid))
                .await
                .unwrap();
            assert_eq!(active, vec!["h-r1".to_string(), "h-r2".to_string()]);

            let gate = store.erasure_kernel().gate();
            assert_eq!(gate.check(mkey.as_ref()), GateDecision::Restricted);
            assert_eq!(gate.discard_rule(mkey.as_ref(), Seq(1)), DiscardRule::Keep);

            assert_eq!(store.list_legal_holds(1, None).await.unwrap().len(), 3);
            assert_eq!(
                store.active_holds_in_collection(1, 3).await.unwrap().len(),
                3
            );
            assert_eq!(
                store
                    .active_holds_for_doc(1, 3, "doc-restricted")
                    .await
                    .unwrap()
                    .len(),
                2
            );

            // holds.bin existiert auf Platte und enthält keinen Klartext.
            let raw = std::fs::read(dir.path().join("erasure").join(HOLDS_FILE_NAME)).unwrap();
            assert!(!raw
                .windows(b"doc-restricted".len())
                .any(|w| w == b"doc-restricted"));
            assert!(!raw
                .windows(b"Verfahren 1".len())
                .any(|w| w == b"Verfahren 1"));

            store.close().await.unwrap();
        }

        // Phase 2: Neustart — Holds, GatePhase::Restricted und DiscardRule::Keep müssen erhalten bleiben!
        {
            let store = LsmStorage::open(cfg).await.unwrap();
            let gate = store.erasure_kernel().gate();
            assert!(gate.is_active());
            assert_eq!(gate.check(mkey.as_ref()), GateDecision::Restricted);
            assert_eq!(gate.discard_rule(mkey.as_ref(), Seq(1)), DiscardRule::Keep);
            assert_eq!(gate.check(&doc_hash_restricted), GateDecision::Restricted);
            assert_eq!(
                gate.discard_rule(&doc_hash_restricted, Seq(1)),
                DiscardRule::Keep
            );

            // `seal()` muss bei aktivem Hold LegalHold melden und `purged = false` erzwingen.
            let id_seal = ErasureId([0x88; 16]);
            let (req_s, plan_s) = doc_erase_plan(id_seal, 1, 3, "doc-live");
            let kernel = store.erasure_kernel();
            kernel.accept(&req_s, &plan_s).await.unwrap();
            kernel.publish_gate(id_seal).await.unwrap();
            kernel.begin_purge(id_seal).await.unwrap();
            let ctx = RequestContext::new(TenantId::SYSTEM, TxId(1));
            let clock = store.clock();
            let witnesses: Vec<_> = kernel
                .store_scanners()
                .iter()
                .map(|s| {
                    s.scan(&ctx, &plan_s, ScanTechnique::Structural, clock.as_ref())
                        .unwrap()
                })
                .collect();
            let seal_receipt = kernel.seal(id_seal, &witnesses).await.unwrap();
            assert!(!seal_receipt.guarantee.purged);
            assert!(seal_receipt.exceptions.iter().any(|e| matches!(
                e,
                ErasureException::LegalHold { checkpoint } if checkpoint == "h-live"
            )));

            // Release eines nicht-restricted Dokuments -> ReleasedLive
            assert_eq!(
                store
                    .release_legal_hold(1, 3, "doc-live", "h-live")
                    .await
                    .unwrap(),
                LegalHoldReleaseOutcome::ReleasedLive
            );
            assert!(matches!(
                store.release_legal_hold(1, 3, "doc-live", "h-live").await,
                Err(ContextraError::NotFound(_))
            ));

            // Release von erstem Hold auf Restricted-Dokument -> StillHeld
            assert_eq!(
                store
                    .release_legal_hold(1, 3, "doc-restricted", "h-r1")
                    .await
                    .unwrap(),
                LegalHoldReleaseOutcome::StillHeld {
                    remaining_holds: 1,
                    restricted: true,
                }
            );
            // Release von letztem Hold auf Restricted-Dokument -> ReadyToPurge { erasure_id: Some(eid) }
            assert_eq!(
                store
                    .release_legal_hold(1, 3, "doc-restricted", "h-r2")
                    .await
                    .unwrap(),
                LegalHoldReleaseOutcome::ReadyToPurge {
                    erasure_id: Some(eid),
                }
            );
            // Reguläre Leser bleiben auch nach Release bis zum Purge im Gate gesperrt.
            assert_eq!(gate.check(mkey.as_ref()), GateDecision::Restricted);
            assert!(store.list_legal_holds(1, None).await.unwrap().is_empty());

            store.close().await.unwrap();
        }
    }
}
