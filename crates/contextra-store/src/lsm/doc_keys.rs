//! Fassade über die Dokument-DEKs (`D-229` Teilschritt 3, `L-7`): anlegen, versiegeln, öffnen.
//! **Noch ruft kein Schreibpfad und kein Leser sie auf.**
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
use contextra_types::{CatalogColId, ContextraError, DocKey, Result, TenantId};

const DOC_ID_DOMAIN: &[u8] = b"CTX-DOC-DEK-V1";
/// Record-Arten in der AAD des Umschlags; Teil des Formats.
const KIND_CHUNK: u8 = 1;
const KIND_VECTOR: u8 = 2;
const KIND_SOURCE: u8 = 3;
/// Wartehinweis, solange eine Rotation noch nicht verankert ist.
const ROTATION_RETRY_AFTER_MS: u32 = 50;

/// Kennung des Dokument-DEK: `BLAKE3(Domäne ‖ store_id ‖ tenant ‖ col ‖ doc_key)`, 16 Byte.
/// Nur `doc_key` ist variabel und steht am Ende.
fn document_id(store_id: &[u8; 16], tenant: TenantId, col: CatalogColId, doc: &DocKey) -> [u8; 16] {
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
}

impl LsmStorage {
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
        let mut guard = std::sync::Arc::clone(registry).lock_owned().await;
        self.ensure_open()?;
        let docs = docs.to_vec();
        blocking(move || {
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
        let guard = std::sync::Arc::clone(registry).lock_owned().await;
        self.ensure_open()?;
        blocking(move || f(&DocumentCrypto { registry: &guard })).await
    }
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
}
