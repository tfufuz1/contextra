//! Fassade über die Dokument-DEKs (`D-229` Teilschritt 3, `L-7`): anlegen, versiegeln, öffnen.
//! Die Leser der Engine öffnen darüber (`D-229` Teilschritt 4); **noch versiegelt kein
//! Schreibpfad.**
//!
//! Je `(tenant, col, doc_key)` gibt es einen DEK. Der Umschlag bindet dessen Kennung, die
//! Record-Art und `tenant ‖ col`, aber weder Generation noch Slot: Verdichtung und Cutover
//! kopieren das Chiffrat bytegleich. Nach dem Öffnen muss die Kennung des benutzten DEK die des
//! erwarteten Dokuments sein.
//!
//! Ohne Registratur (unverschlüsselt oder Bestand mit `keys.hdr` v1) scheitert jeder Aufruf mit
//! `CapabilityUnsupported`. Schlüssel-I/O läuft auf dem Blocking-Pool.

use super::keys::{anchor_pending, blocking, KeyRegistry};
use super::LsmStorage;
use crate::record::{self, ChunkRecord, ManifestSource};
use bytes::Bytes;
use contextra_crypto::{CryptoError, KeyKind, RecordContext, RecordHeader, SubjectKeyStore};
use contextra_ports::erasure::{ErasureKernel, KeyPattern};
use contextra_types::{CatalogColId, ContextraError, DocKey, Result, TenantId, TOMBSTONE_BIT};
use std::collections::{BTreeMap, BTreeSet};
use std::num::NonZeroU32;
use std::ops::Bound;
use std::path::Path;
use std::sync::Arc;

const DOC_ID_DOMAIN: &[u8] = b"CTX-DOC-DEK-V1";
const ERASE_INTENT_PREFIX: &[u8] = b"erase-intent:";
const ORPHAN_FAIL_SAFE_DIRS: [&str; 5] = [
    "quarantine",
    "wal.quarantine",
    "segment-loss",
    "staging",
    "orphan",
];
/// Record-Arten in der AAD des Umschlags; Teil des Formats.
const KIND_CHUNK: u8 = 1;
const KIND_VECTOR: u8 = 2;
const KIND_SOURCE: u8 = 3;
/// Wartehinweis, solange eine Rotation noch nicht verankert ist.
const ROTATION_RETRY_AFTER_MS: u32 = 50;

/// Kennung des Dokument-DEK: `BLAKE3(Domäne ‖ store_id ‖ tenant ‖ col ‖ doc_key)`, 16 Byte.
/// Nur `doc_key` ist variabel und steht am Ende.
pub(super) fn document_id(
    store_id: &[u8; 16],
    tenant: TenantId,
    col: CatalogColId,
    doc: &DocKey,
) -> [u8; 16] {
    let mut hasher = blake3::Hasher::new();
    hasher.update(DOC_ID_DOMAIN);
    hasher.update(store_id);
    hasher.update(&tenant.as_u64().to_le_bytes());
    hasher.update(&col.as_u32().to_le_bytes());
    hasher.update(doc.as_bytes());
    let mut out = [0u8; 16];
    hasher.finalize_xof().fill(&mut out);
    out
}

/// `tenant ‖ col` als logischer Schlüssel der AAD.
fn place(tenant: TenantId, col: CatalogColId) -> [u8; 12] {
    let mut out = [0u8; 12];
    let (t, c) = out.split_at_mut(8);
    t.copy_from_slice(&tenant.as_u64().to_le_bytes());
    c.copy_from_slice(&col.as_u32().to_le_bytes());
    out
}

fn integrity() -> ContextraError {
    CryptoError::IntegrityViolation.into()
}

/// Synchrone Sicht auf die Dokument-DEKs während [`LsmStorage::with_document_crypto`]. Jeder
/// Zugriff kann eine Schlüsseldatei lesen.
pub struct DocumentCrypto<'a> {
    registry: &'a SubjectKeyStore,
}

impl<'a> DocumentCrypto<'a> {
    pub(super) fn from_store(registry: &'a SubjectKeyStore) -> Self {
        Self { registry }
    }
}

/// Dekodierter Vektor `(Dimension, f32-Werte)` aus einem versiegelten oder Klartext-Eintrag.
pub type OpenedVector = (u32, Vec<f32>);

impl DocumentCrypto<'_> {
    fn id(&self, tenant: TenantId, col: CatalogColId, doc: &DocKey) -> [u8; 16] {
        document_id(&self.registry.store_id(), tenant, col, doc)
    }

    fn seal(
        &self,
        id: [u8; 16],
        kind: u8,
        tenant: TenantId,
        col: CatalogColId,
        plain: &[u8],
    ) -> Result<Vec<u8>> {
        let dek_id = self.registry.find(KeyKind::Document, &id).ok_or_else(|| {
            ContextraError::Conflict("kein Dokument-DEK; zuerst ensure_document_keys".into())
        })?;
        let logical_key = place(tenant, col);
        let ctx = RecordContext {
            subject_id_hash: id,
            record_kind: kind,
            logical_key: &logical_key,
        };
        Ok(self
            .registry
            .with_cipher(dek_id, |cipher| cipher.seal(&ctx, plain))?)
    }

    /// Öffnet mit dem DEK aus dem Umschlagkopf; liefert dessen Kennung und den Klartext.
    fn open(
        &self,
        kind: u8,
        tenant: TenantId,
        col: CatalogColId,
        envelope: &[u8],
    ) -> Result<([u8; 16], Vec<u8>)> {
        let dek_id = RecordHeader::parse(envelope)?.dek_id;
        let id = self
            .registry
            .id_of(KeyKind::Document, dek_id)
            .ok_or_else(integrity)?;
        let logical_key = place(tenant, col);
        let ctx = RecordContext {
            subject_id_hash: id,
            record_kind: kind,
            logical_key: &logical_key,
        };
        let plain = self
            .registry
            .with_cipher(dek_id, |cipher| cipher.open(&ctx, envelope))?;
        Ok((id, plain))
    }

    /// [`Self::open`] und der Vergleich, dass der DEK der des Dokuments `doc` ist.
    fn open_for(
        &self,
        kind: u8,
        tenant: TenantId,
        col: CatalogColId,
        doc: &DocKey,
        envelope: &[u8],
    ) -> Result<Vec<u8>> {
        let (id, plain) = self.open(kind, tenant, col, envelope)?;
        if id != self.id(tenant, col, doc) {
            return Err(integrity());
        }
        Ok(plain)
    }

    /// Versiegelter Datensatz unter dem DEK von `record.doc_key`.
    ///
    /// # Errors
    /// `Conflict` ohne DEK; `InvalidInput` aus der Kodierung; `Crypto`/`Storage` der Registratur.
    pub fn seal_record(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        record: &ChunkRecord,
    ) -> Result<Bytes> {
        let id = self.id(tenant, col, &record.doc_key);
        let envelope = self.seal(id, KIND_CHUNK, tenant, col, &record.encode()?)?;
        Ok(record::encode_sealed_value(&envelope))
    }

    /// Öffnet einen versiegelten Datensatz; sein `doc_key` muss der seines DEK sein.
    ///
    /// # Errors
    /// `Serialization` ohne Versionsbyte; `Crypto` bei jeder Abweichung oder ohne DEK.
    pub fn open_record(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        sealed: &[u8],
    ) -> Result<ChunkRecord> {
        let envelope = record::decode_sealed_value(sealed)?;
        let (id, plain) = self.open(KIND_CHUNK, tenant, col, envelope)?;
        let record = ChunkRecord::decode(&plain)?;
        if id != self.id(tenant, col, &record.doc_key) {
            return Err(integrity());
        }
        Ok(record)
    }

    /// Dekodiert einen Stapel gespeicherter Datensätze: unversiegelte unmittelbar, versiegelte mit
    /// Sammelöffnen, sodass jede Schlüsseldatei höchstens einmal gelesen wird. Die Ergebnisse
    /// stehen in der Reihenfolge von `values`; der Fehler eines Datensatzes steht an seiner
    /// Stelle, damit der Leser entscheiden kann, ob dieser Datensatz gesperrt ist.
    ///
    /// # Errors
    /// `Storage`/`Crypto`, wenn eine Schlüsseldatei nicht lesbar ist.
    pub fn open_records(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        values: &[Bytes],
    ) -> Result<Vec<Result<ChunkRecord>>> {
        let mut done: Vec<(usize, Result<ChunkRecord>)> = Vec::with_capacity(values.len());
        let mut sealed: BTreeMap<_, Vec<(usize, &[u8])>> = BTreeMap::new();
        for (at, value) in values.iter().enumerate() {
            if value.first() != Some(&record::SEALED_VALUE_VERSION) {
                done.push((at, ChunkRecord::decode(value)));
                continue;
            }
            let header = record::decode_sealed_value(value).and_then(|envelope| {
                let dek_id = RecordHeader::parse(envelope)?.dek_id;
                Ok((dek_id, envelope))
            });
            match header {
                // Ein widerrufener DEK darf die übrigen Datensätze nicht mitreißen.
                Ok((dek_id, envelope))
                    if self.registry.id_of(KeyKind::Document, dek_id).is_some() =>
                {
                    sealed.entry(dek_id).or_default().push((at, envelope));
                }
                Ok(_) => done.push((at, Err(integrity()))),
                Err(e) => done.push((at, Err(e))),
            }
        }
        let dek_ids: Vec<_> = sealed.keys().copied().collect();
        let logical_key = place(tenant, col);
        self.registry.with_ciphers(&dek_ids, |dek_id, cipher| {
            let Some(id) = self.registry.id_of(KeyKind::Document, dek_id) else {
                return Err(CryptoError::IntegrityViolation);
            };
            let ctx = RecordContext {
                subject_id_hash: id,
                record_kind: KIND_CHUNK,
                logical_key: &logical_key,
            };
            for &(at, envelope) in sealed.get(&dek_id).into_iter().flatten() {
                let record = cipher
                    .open(&ctx, envelope)
                    .map_err(ContextraError::from)
                    .and_then(|plain| ChunkRecord::decode(&plain))
                    .and_then(|record| {
                        if id == self.id(tenant, col, &record.doc_key) {
                            Ok(record)
                        } else {
                            Err(integrity())
                        }
                    });
                done.push((at, record));
            }
            Ok(())
        })?;
        done.sort_by_key(|&(at, _)| at);
        Ok(done.into_iter().map(|(_, record)| record).collect())
    }

    /// Versiegelter Vektoreintrag unter dem DEK von `doc`.
    ///
    /// # Errors
    /// Wie [`Self::seal_record`].
    pub fn seal_vector(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        doc: &DocKey,
        values: &[f32],
    ) -> Result<Bytes> {
        let dim = u32::try_from(values.len())
            .map_err(|_| ContextraError::invalid_input("Vektordimension übersteigt u32"))?;
        let id = self.id(tenant, col, doc);
        let plain = record::encode_vector(dim, values);
        let envelope = self.seal(id, KIND_VECTOR, tenant, col, &plain)?;
        Ok(record::encode_sealed_value(&envelope))
    }

    /// Öffnet den Vektor des Dokuments `doc`, hängt ihn an `out` an und liefert die Dimension.
    ///
    /// # Errors
    /// Wie [`Self::open_record`]; `out` bleibt dann unverändert.
    pub fn open_vector(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        doc: &DocKey,
        sealed: &[u8],
        out: &mut Vec<f32>,
    ) -> Result<u32> {
        let envelope = record::decode_sealed_value(sealed)?;
        let plain = self.open_for(KIND_VECTOR, tenant, col, doc, envelope)?;
        record::decode_vector_into(&plain, out)
    }

    /// Umschlag um URI und MIME für [`record::SealedDocumentManifest::sealed_source`].
    ///
    /// # Errors
    /// Wie [`Self::seal_record`].
    pub fn seal_source(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        doc: &DocKey,
        source: &ManifestSource,
    ) -> Result<Vec<u8>> {
        let plain = record::encode_source_names(&source.uri, &source.mime)?;
        self.seal(self.id(tenant, col, doc), KIND_SOURCE, tenant, col, &plain)
    }

    /// Öffnet URI und MIME des Dokuments `doc`; `pages` steht unversiegelt im Manifest.
    ///
    /// # Errors
    /// Wie [`Self::open_record`].
    pub fn open_source(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        doc: &DocKey,
        sealed_source: &[u8],
        pages: u32,
    ) -> Result<ManifestSource> {
        let plain = self.open_for(KIND_SOURCE, tenant, col, doc, sealed_source)?;
        let (uri, mime) = record::decode_source_names(&plain)?;
        Ok(ManifestSource { uri, mime, pages })
    }

    /// Geschlüsselter Inhalts-Hash über kanonisch kodierte Chunks unter dem DEK von `doc`
    /// (`D-229`): unabhängig von `boot_epoch`, damit `UpsertPlan::NoOp` über Neustarts greift.
    ///
    /// # Errors
    /// `Conflict` ohne DEK; `Crypto`/`Storage` der Registratur.
    pub fn content_hash(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        doc: &DocKey,
        encoded_chunks: &[&[u8]],
    ) -> Result<[u8; 32]> {
        let id = self.id(tenant, col, doc);
        let dek_id = self.registry.find(KeyKind::Document, &id).ok_or_else(|| {
            ContextraError::Conflict("kein Dokument-DEK; zuerst ensure_document_keys".into())
        })?;
        Ok(self
            .registry
            .with_cipher(dek_id, |cipher| cipher.keyed_content_hash(encoded_chunks))?)
    }

    /// Dekodiert einen Stapel gespeicherter Vektoren: unversiegelte (`0x01`) unmittelbar,
    /// versiegelte (`0x81`) mit Sammelöffnen über `with_ciphers` (`KIND_VECTOR`) und
    /// Kennungsvergleich gegen `doc`.
    ///
    /// # Errors
    /// `Storage`/`Crypto`, wenn eine Schlüsseldatei nicht lesbar ist.
    pub fn open_vectors(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        items: &[(DocKey, Bytes)],
    ) -> Result<Vec<Result<OpenedVector>>> {
        let mut done: Vec<(usize, Result<OpenedVector>)> = Vec::with_capacity(items.len());
        let mut sealed: BTreeMap<_, Vec<(usize, &DocKey, &[u8])>> = BTreeMap::new();
        for (at, (doc, value)) in items.iter().enumerate() {
            if value.first() != Some(&record::SEALED_VALUE_VERSION) {
                let mut out = Vec::new();
                let res = record::decode_vector_into(value, &mut out).map(|dim| (dim, out));
                done.push((at, res));
                continue;
            }
            let header = record::decode_sealed_value(value).and_then(|envelope| {
                let dek_id = RecordHeader::parse(envelope)?.dek_id;
                Ok((dek_id, envelope))
            });
            match header {
                Ok((dek_id, envelope))
                    if self.registry.id_of(KeyKind::Document, dek_id).is_some() =>
                {
                    sealed.entry(dek_id).or_default().push((at, doc, envelope));
                }
                Ok(_) => done.push((at, Err(integrity()))),
                Err(e) => done.push((at, Err(e))),
            }
        }
        let dek_ids: Vec<_> = sealed.keys().copied().collect();
        let logical_key = place(tenant, col);
        self.registry.with_ciphers(&dek_ids, |dek_id, cipher| {
            let Some(id) = self.registry.id_of(KeyKind::Document, dek_id) else {
                return Err(CryptoError::IntegrityViolation);
            };
            let ctx = RecordContext {
                subject_id_hash: id,
                record_kind: KIND_VECTOR,
                logical_key: &logical_key,
            };
            for &(at, doc, envelope) in sealed.get(&dek_id).into_iter().flatten() {
                let vector = if id != self.id(tenant, col, doc) {
                    Err(integrity())
                } else {
                    cipher
                        .open(&ctx, envelope)
                        .map_err(ContextraError::from)
                        .and_then(|plain| {
                            let mut out = Vec::new();
                            let dim = record::decode_vector_into(&plain, &mut out)?;
                            Ok((dim, out))
                        })
                };
                done.push((at, vector));
            }
            Ok(())
        })?;
        done.sort_by_key(|&(at, _)| at);
        Ok(done.into_iter().map(|(_, v)| v).collect())
    }

    /// Dekodiert einen Stapel gespeicherter Manifeste: unversiegelte (`0x01`) unmittelbar,
    /// versiegelte (`0x82`) mit Sammelöffnen über `with_ciphers` (`KIND_SOURCE`) und
    /// Kennungsvergleich gegen `doc`.
    ///
    /// # Errors
    /// `Storage`/`Crypto`, wenn eine Schlüsseldatei nicht lesbar ist.
    pub fn open_manifests(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        items: &[(DocKey, Bytes)],
    ) -> Result<Vec<Result<record::DocumentManifest>>> {
        let mut done: Vec<(usize, Result<record::DocumentManifest>)> =
            Vec::with_capacity(items.len());
        let mut sealed: BTreeMap<_, Vec<(usize, &DocKey, record::SealedDocumentManifest)>> =
            BTreeMap::new();
        for (at, (doc, value)) in items.iter().enumerate() {
            if value.first() != Some(&record::SEALED_MANIFEST_VERSION) {
                done.push((at, record::DocumentManifest::decode(value)));
                continue;
            }
            let parsed = record::SealedDocumentManifest::decode(value).and_then(|manifest| {
                let dek_id = RecordHeader::parse(&manifest.sealed_source)?.dek_id;
                Ok((dek_id, manifest))
            });
            match parsed {
                Ok((dek_id, manifest))
                    if self.registry.id_of(KeyKind::Document, dek_id).is_some() =>
                {
                    sealed.entry(dek_id).or_default().push((at, doc, manifest));
                }
                Ok(_) => done.push((at, Err(integrity()))),
                Err(e) => done.push((at, Err(e))),
            }
        }
        let dek_ids: Vec<_> = sealed.keys().copied().collect();
        let logical_key = place(tenant, col);
        self.registry.with_ciphers(&dek_ids, |dek_id, cipher| {
            let Some(id) = self.registry.id_of(KeyKind::Document, dek_id) else {
                return Err(CryptoError::IntegrityViolation);
            };
            let ctx = RecordContext {
                subject_id_hash: id,
                record_kind: KIND_SOURCE,
                logical_key: &logical_key,
            };
            for (at, doc, manifest) in sealed.remove(&dek_id).into_iter().flatten() {
                let opened = if id != self.id(tenant, col, doc) {
                    Err(integrity())
                } else {
                    cipher
                        .open(&ctx, &manifest.sealed_source)
                        .map_err(ContextraError::from)
                        .and_then(|plain| record::decode_source_names(&plain))
                        .and_then(|(uri, mime)| {
                            let chunk_count =
                                u32::try_from(manifest.chunk_slots.len()).map_err(|_| {
                                    ContextraError::Serialization("chunk_slots exceed u32".into())
                                })?;
                            Ok(record::DocumentManifest {
                                content_hash: manifest.content_hash,
                                chunk_count,
                                chunk_slots: manifest.chunk_slots,
                                gen: manifest.gen,
                                source: ManifestSource {
                                    uri,
                                    mime,
                                    pages: manifest.pages,
                                },
                                acl_labels: manifest.acl_labels,
                                embedding_fingerprint: manifest.embedding_fingerprint,
                                ingested_at_ms: manifest.ingested_at_ms,
                                version: manifest.version,
                            })
                        })
                };
                done.push((at, opened));
            }
            Ok(())
        })?;
        done.sort_by_key(|&(at, _)| at);
        Ok(done.into_iter().map(|(_, m)| m).collect())
    }
}

impl LsmStorage {
    /// Berechnet die 16-Byte-Kennung des Dokument-DEK ohne I/O (`B-573`, `L-7`).
    ///
    /// # Errors
    /// `CapabilityUnsupported`, wenn der Store keine Dokument-DEKs verwendet.
    pub fn document_key_hash(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        doc_key: &DocKey,
    ) -> Result<[u8; 16]> {
        if !self.uses_document_keys() {
            return Err(ContextraError::capability_unsupported(
                "document_dek",
                "Store ohne Dokument-DEKs (unverschlüsselt oder keys.hdr v1)",
            ));
        }
        let store_id = self.store_id();
        Ok(document_id(&store_id, tenant, col, doc_key))
    }

    fn document_registry(&self) -> Result<&KeyRegistry> {
        self.ensure_open()?;
        self.key_registry.as_ref().ok_or_else(|| {
            ContextraError::capability_unsupported(
                "document_dek",
                "Store ohne Schlüsselregistratur (unverschlüsselt oder keys.hdr v1)",
            )
        })
    }

    /// Legt die fehlenden Dokument-DEKs an und kehrt erst zurück, wenn sie dauerhaft sind.
    /// Vorhandene bleiben (Upsert, Retire und Wiedereinfügen behalten den DEK).
    ///
    /// # Errors
    /// `CapabilityUnsupported` ohne Registratur; `Overloaded` während einer noch nicht
    /// verankerten Rotation; `LimitExceeded`, wenn der Schlüsselraum erschöpft ist (dann ist
    /// nichts angelegt); `Storage`/`Crypto` bei Fehlern der Schlüsseldateien.
    pub async fn ensure_document_keys(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        docs: &[DocKey],
    ) -> Result<()> {
        let registry = self.document_registry()?;
        if docs.is_empty() {
            return Ok(());
        }
        // Rest einer früheren Rotation zuerst beenden.
        anchor_pending(registry, &self.manifest).await?;
        let _rotation = registry.lock_rotation().await;
        self.ensure_open()?;
        let store = registry.store();
        let docs = docs.to_vec();
        blocking(move || {
            let mut guard = store.lock();
            if guard.pending_rotation().is_some() {
                return Err(ContextraError::Overloaded {
                    retry_after_ms: ROTATION_RETRY_AFTER_MS,
                });
            }
            let store_id = guard.store_id();
            let ids: Vec<[u8; 16]> = docs
                .iter()
                .map(|d| document_id(&store_id, tenant, col, d))
                .collect();
            guard.ensure_keys(KeyKind::Document, &ids)?;
            Ok(())
        })
        .await
    }

    /// Führt `f` auf dem Blocking-Pool mit den Dokument-DEKs aus. `f` hält dabei die
    /// Registratur; ein Aufruf sollte deshalb einen Stapel abarbeiten, nicht den ganzen Bestand.
    ///
    /// # Errors
    /// `CapabilityUnsupported` ohne Registratur, sonst der Fehler von `f`.
    pub async fn with_document_crypto<T, F>(&self, f: F) -> Result<T>
    where
        T: Send + 'static,
        F: FnOnce(&DocumentCrypto<'_>) -> Result<T> + Send + 'static,
    {
        let registry = self.document_registry()?;
        self.ensure_open()?;
        let store = registry.store();
        blocking(move || {
            let guard = store.lock();
            f(&DocumentCrypto { registry: &guard })
        })
        .await
    }
}

/// Eingaben für [`collect_orphan_deks`] beim Öffnen nach WAL-Replay (`D-229` §3).
pub(super) struct OrphanDekScan<'a> {
    pub(super) registry: &'a KeyRegistry,
    pub(super) manifest: &'a crate::manifest::Manifest,
    pub(super) io: &'a crate::io_seam::StoreIo,
    pub(super) data_dir: &'a Path,
    pub(super) erasure: &'a crate::erasure::StoreErasureKernel,
    pub(super) erasure_boot_report: &'a crate::erasure::BootReport,
    pub(super) health: &'a super::health::HealthState,
    pub(super) derived_rebuild_needed: bool,
    pub(super) open_report: &'a crate::wal::mfw5::OpenReport,
    pub(super) catalog: &'a super::catalog_state::CatalogState,
    pub(super) sstables: &'a [Arc<crate::sstable::SstableReader>],
    pub(super) replay_memtable: &'a crate::memtable::MemTable,
}

/// Parst `erase-intent:{tenant}:{col}:{doc_key}` ohne Allokations-Panik.
fn decode_erase_intent_key(key: &[u8]) -> Option<(TenantId, CatalogColId, DocKey)> {
    let rest = key.strip_prefix(ERASE_INTENT_PREFIX)?;
    let mut parts = rest.splitn(3, |b| *b == b':');
    let tenant_bytes = parts.next()?;
    let col_bytes = parts.next()?;
    let doc_bytes = parts.next()?;
    let Ok(tenant_str) = std::str::from_utf8(tenant_bytes) else {
        return None;
    };
    let Ok(col_str) = std::str::from_utf8(col_bytes) else {
        return None;
    };
    let Ok(tenant_raw) = tenant_str.parse::<u64>() else {
        return None;
    };
    let Ok(col_raw) = col_str.parse::<u32>() else {
        return None;
    };
    let Ok(doc_key) = DocKey::try_new(doc_bytes.to_vec()) else {
        return None;
    };
    Some((TenantId(tenant_raw), CatalogColId(col_raw), doc_key))
}

/// Nimmt alle noch referenzierten Dokument-DEK-Kennungen eines KV-Eintrags (auch historischer
/// Versionen) in `live` auf. Liefert `false` bei jedem Decode- oder Formatfehler (Fail-Safe).
fn observe_live_entry(
    key: &[u8],
    value: &[u8],
    seq: u64,
    store_id: &[u8; 16],
    dek_to_id: &BTreeMap<NonZeroU32, [u8; 16]>,
    live: &mut BTreeSet<[u8; 16]>,
) -> bool {
    if (seq & TOMBSTONE_BIT) != 0 {
        return true;
    }
    if let Some((tenant, col, doc_key)) = record::decode_manifest_key(key) {
        live.insert(document_id(store_id, tenant, col, &doc_key));
        return true;
    }
    if key.starts_with(ERASE_INTENT_PREFIX) {
        let Some((tenant, col, doc_key)) = decode_erase_intent_key(key) else {
            return false;
        };
        live.insert(document_id(store_id, tenant, col, &doc_key));
        return true;
    }
    if let Some((tenant, col, _, _)) = record::decode_record_key(key) {
        return match value.first().copied() {
            Some(record::SEALED_VALUE_VERSION) => {
                let Ok(envelope) = record::decode_sealed_value(value) else {
                    return false;
                };
                let Ok(header) = RecordHeader::parse(envelope) else {
                    return false;
                };
                if let Some(&id_hash) = dek_to_id.get(&header.dek_id) {
                    live.insert(id_hash);
                }
                true
            }
            Some(record::CHUNK_RECORD_VERSION) => {
                let Ok(rec) = ChunkRecord::decode(value) else {
                    return false;
                };
                live.insert(document_id(store_id, tenant, col, &rec.doc_key));
                true
            }
            _ => false,
        };
    }
    if record::decode_vector_key(key).is_some() {
        return match value.first().copied() {
            Some(record::SEALED_VALUE_VERSION) => {
                let Ok(envelope) = record::decode_sealed_value(value) else {
                    return false;
                };
                let Ok(header) = RecordHeader::parse(envelope) else {
                    return false;
                };
                if let Some(&id_hash) = dek_to_id.get(&header.dek_id) {
                    live.insert(id_hash);
                }
                true
            }
            Some(record::VECTOR_RECORD_VERSION) => true,
            _ => false,
        };
    }
    true
}

/// Prüft, ob eines der Quarantäne-/Staging-/Orphan-Verzeichnisse Dateien enthält, die einen
/// noch benötigten DEK verbergen könnten (in `orphan/` bleibt `.open_gen` erlaubt).
/// Jeder unerwartete Lesefehler gilt konservativ als unsicher (`true`).
async fn has_fail_safe_dir_files(io: &crate::io_seam::StoreIo, data_dir: &Path) -> bool {
    for sub in ORPHAN_FAIL_SAFE_DIRS {
        let dir = data_dir.join(sub);
        match io.read_dir(&dir).await {
            Ok(entries) => {
                let has_files = entries.iter().any(|path| {
                    if sub == "orphan" {
                        path.file_name().and_then(|n| n.to_str()) != Some(".open_gen")
                    } else {
                        true
                    }
                });
                if has_files {
                    return true;
                }
            }
            Err(ContextraError::NotFound(_)) => {}
            Err(ContextraError::Io(e)) if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(_) => return true,
        }
    }
    false
}

/// Sammelt verwaiste Dokument-DEKs beim Öffnen nach vollständigem WAL-Replay ein (`D-229` §3).
///
/// Ein Dokument-DEK gilt nur dann als verwaist, wenn kein einziger Nachweis im Katalog, in
/// offenen/abgeschlossenen Erasure-Jobs, in den SSTables oder in der Replay-MemTable auf ihn
/// verweist. Bei jedem Degradierungs-, Verlust-, Quarantäne- oder Decode-Hinweis bricht der Lauf
/// fail-safe mit `Ok(0)` ab und entfernt keinen einzigen Schlüssel.
pub(super) async fn collect_orphan_deks(ctx: OrphanDekScan<'_>) -> Result<u64> {
    // 1. Schnellausstieg ohne I/O, wenn gar keine Dokument-DEKs registriert sind.
    let (store_id, known, dek_to_id, has_pending_rotation) = {
        let store = ctx.registry.store();
        let mut guard = store.lock();
        let has_pending = guard.pending_rotation().is_some();
        let store_id = guard.store_id();
        let mut known = BTreeSet::new();
        let mut dek_to_id = BTreeMap::new();
        for (id_hash, dek_id) in guard.ids(KeyKind::Document) {
            known.insert(id_hash);
            dek_to_id.insert(dek_id, id_hash);
        }
        (store_id, known, dek_to_id, has_pending)
    };
    if known.is_empty() {
        return Ok(0);
    }

    // 2. Fail-Safe-Vorprüfung: bei irgendeinem Treffer sofort `Ok(0)`, niemals widerrufen.
    if ctx.erasure_boot_report.fail_closed
        || ctx.health.is_journal_poisoned()
        || ctx.derived_rebuild_needed
        || ctx.open_report.wal_tail_loss.is_some()
        || ctx.open_report.recovered_with_loss
        || ctx.open_report.wal_torn_tail_total > 0
        || ctx.open_report.cleanup_failed_total > 0
        || has_pending_rotation
    {
        return Ok(0);
    }
    if has_fail_safe_dir_files(ctx.io, ctx.data_dir).await {
        return Ok(0);
    }
    let open_jobs = ctx.erasure.open_jobs();
    if open_jobs.iter().any(|job| {
        job.scope
            .keys
            .rules()
            .iter()
            .any(|(pattern, _)| matches!(pattern, KeyPattern::Prefix(_)))
    }) {
        return Ok(0);
    }

    // 3. Lebendige DEK-IDs aus allen 5 Quellen sammeln.
    let mut live: BTreeSet<[u8; 16]> = BTreeSet::new();

    // 3a. Katalog (Active + Retired).
    for (tenant, col, doc_key) in ctx.catalog.all_source_keys() {
        live.insert(document_id(&store_id, tenant, col, doc_key));
    }

    // 3a-bis. Aktive Legal Holds (`AP4`): Dokument-DEK eines gehaltenen Dokuments niemals als
    // verwaist abräumen.
    live.extend(ctx.erasure.held_doc_dek_hashes().await);

    // 3b. Offene und abgeschlossene Erasure-Jobs (`Exact`-Regeln).
    let completed_plans = ctx.erasure.completed_plans().await;
    for scope in open_jobs
        .iter()
        .map(|job| &job.scope)
        .chain(completed_plans.iter().map(|plan| &plan.scope))
    {
        for (pattern, _) in scope.keys.rules() {
            if let KeyPattern::Exact(raw) = pattern {
                if let Some((tenant, col, doc_key)) = record::decode_manifest_key(raw) {
                    live.insert(document_id(&store_id, tenant, col, &doc_key));
                } else if raw.starts_with(ERASE_INTENT_PREFIX) {
                    let Some((tenant, col, doc_key)) = decode_erase_intent_key(raw) else {
                        return Ok(0);
                    };
                    live.insert(document_id(&store_id, tenant, col, &doc_key));
                }
            }
        }
    }

    // 3c. Alle SSTables (alle nicht-Tombstone-Einträge inklusive historischer Versionen).
    for sst in ctx.sstables {
        let Ok(mut stream) = sst.stream().await else {
            return Ok(0);
        };
        loop {
            match stream.next().await {
                Ok(Some((key, value, seq, _tx))) => {
                    if !observe_live_entry(&key, &value, seq, &store_id, &dek_to_id, &mut live) {
                        return Ok(0);
                    }
                }
                Ok(None) => break,
                Err(_) => return Ok(0),
            }
        }
    }

    // 3d. Replay-MemTable (alle nicht-Tombstone-Einträge inklusive historischer Versionen).
    let mut cursor: Option<Bytes> = None;
    loop {
        let batch = ctx.replay_memtable.next_batch(
            (Bound::Unbounded, Bound::Unbounded),
            &mut cursor,
            crate::memtable::MEMTABLE_SCAN_BATCH,
        );
        if batch.is_empty() {
            break;
        }
        for (key, versions) in batch {
            for (seq, value, _tx) in versions {
                if !observe_live_entry(&key, &value, seq, &store_id, &dek_to_id, &mut live) {
                    return Ok(0);
                }
            }
        }
    }

    // 4. Differenz widerrufen und im `MANIFEST` verankern.
    let orphans: Vec<[u8; 16]> = known.difference(&live).copied().collect();
    if orphans.is_empty() {
        return Ok(0);
    }
    let collected = u64::try_from(orphans.len()).unwrap_or(u64::MAX);
    let revoked = {
        let _rotation = ctx.registry.lock_rotation().await;
        let store = ctx.registry.store();
        blocking(move || {
            let mut guard = store.lock();
            if guard.pending_rotation().is_some() {
                return Ok(false);
            }
            match guard.revoke_many_if_present(KeyKind::Document, &orphans)? {
                Some(_pending) => Ok(true),
                None => Ok(false),
            }
        })
        .await?
    };
    if !revoked {
        return Ok(0);
    }
    anchor_pending(ctx.registry, ctx.manifest).await?;
    Ok(collected)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use super::*;
    use crate::lsm::LsmConfig;
    use crate::record::RecordFlags;

    /// Ein Datensatz von `a`, unter dem DEK von `b` versiegelt: Der Umschlag selbst ist gültig,
    /// nur der Kennungsvergleich nach dem Öffnen lehnt ihn ab.
    #[tokio::test]
    async fn record_unter_fremdem_dokument_dek_wird_abgelehnt() {
        let (tenant, col) = (TenantId(1), CatalogColId(1));
        let a = DocKey::try_new(b"a".to_vec()).unwrap();
        let b = DocKey::try_new(b"b".to_vec()).unwrap();
        let tmp = tempfile::tempdir().unwrap();
        let store = LsmStorage::open(LsmConfig {
            path: tmp.path().to_path_buf(),
            encryption_passphrase: Some(std::sync::Arc::new(contextra_crypto::SecretString::new(
                "p".to_string(),
            ))),
            ..Default::default()
        })
        .await
        .unwrap();
        store
            .ensure_document_keys(tenant, col, &[a.clone(), b.clone()])
            .await
            .unwrap();
        let record = ChunkRecord {
            doc_key: a,
            chunk_index: 0,
            section_id: String::new(),
            flags: RecordFlags::new(false, 1),
            metadata: Default::default(),
            text: "t".into(),
        };
        let result = store
            .with_document_crypto(move |c| {
                let other = c.id(tenant, col, &b);
                let envelope = c.seal(other, KIND_CHUNK, tenant, col, &record.encode()?)?;
                c.open_record(tenant, col, &record::encode_sealed_value(&envelope))
            })
            .await;
        assert!(
            matches!(result, Err(ContextraError::Crypto(_))),
            "{result:?}"
        );
        store.close().await.unwrap();
    }

    /// Im Sammelöffnen reißt ein unter fremdem Dokument-DEK gültig versiegelter Datensatz
    /// (falscher `doc_key` im Klartext) die gültigen Nachbarn nicht mit.
    #[tokio::test]
    async fn open_records_lehnt_fremden_doc_key_unter_gueltigem_dek_isoliert_ab() {
        let (tenant, col) = (TenantId(1), CatalogColId(1));
        let a = DocKey::try_new(b"a".to_vec()).unwrap();
        let b = DocKey::try_new(b"b".to_vec()).unwrap();
        let tmp = tempfile::tempdir().unwrap();
        let store = LsmStorage::open(LsmConfig {
            path: tmp.path().to_path_buf(),
            encryption_passphrase: Some(std::sync::Arc::new(contextra_crypto::SecretString::new(
                "p".to_string(),
            ))),
            ..Default::default()
        })
        .await
        .unwrap();
        store
            .ensure_document_keys(tenant, col, &[a.clone(), b.clone()])
            .await
            .unwrap();
        let rec_a = ChunkRecord {
            doc_key: a,
            chunk_index: 0,
            section_id: String::new(),
            flags: RecordFlags::new(false, 1),
            metadata: Default::default(),
            text: "text-a".into(),
        };
        let rec_b = ChunkRecord {
            doc_key: b.clone(),
            chunk_index: 0,
            section_id: String::new(),
            flags: RecordFlags::new(false, 1),
            metadata: Default::default(),
            text: "text-b".into(),
        };
        let want_a = rec_a.clone();
        let want_b = rec_b.clone();
        let out = store
            .with_document_crypto(move |c| {
                let good_a = c.seal_record(tenant, col, &rec_a)?;
                let good_b = c.seal_record(tenant, col, &rec_b)?;
                let other_id = c.id(tenant, col, &b);
                let mismatched_env = c.seal(other_id, KIND_CHUNK, tenant, col, &rec_a.encode()?)?;
                let mismatched = record::encode_sealed_value(&mismatched_env);
                c.open_records(tenant, col, &[good_a, mismatched, good_b])
            })
            .await
            .unwrap();

        assert_eq!(out.len(), 3);
        let mut results = out.into_iter();
        assert_eq!(results.next().unwrap().unwrap(), want_a);
        let err = results.next().unwrap();
        assert!(matches!(err, Err(ContextraError::Crypto(_))), "{err:?}");
        assert_eq!(results.next().unwrap().unwrap(), want_b);
        assert!(results.next().is_none());
        store.close().await.unwrap();
    }
}
