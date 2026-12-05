//! Dokumentweite Operationen über alle Chunks eines Quelldokuments (`D-49`, `P4`).
//!
//! Ein Quelldokument `source_id` belegt entweder den Schlüssel `source_id` oder die
//! Schlüssel `{source_id}:chunk:{i}` (mit `metadata.source_id == source_id`).
//! Ersetzen und Löschen laufen jeweils in **einer** Transaktion.

use crate::collection::{Collection, StoredDocument, StoredDocumentMeta};
use contextra_ports::{StorageEngine, VectorIndex};
use contextra_types::{ContextraError, DocId, Result};
use std::collections::BTreeSet;

/// Ein zu schreibender Chunk. `embedding: None` bedeutet `pending` (`D-48`).
#[derive(Debug, Clone)]
pub struct ChunkWrite {
    /// Dokument-Schlüssel des Chunks.
    pub id: String,
    /// Vektor, falls bereits berechnet.
    pub embedding: Option<Vec<f32>>,
    /// Metadaten; `source_id` wird beim Schreiben gesetzt.
    pub metadata: serde_json::Map<String, serde_json::Value>,
}

const SCAN_BATCH: usize = 1000;

impl<S: StorageEngine, V: VectorIndex> Collection<S, V> {
    /// Alle gespeicherten Schlüssel, die zum Quelldokument `source_id` gehören.
    pub async fn document_chunk_ids(&self, source_id: &str) -> Result<Vec<String>> {
        super::validate_doc_id(source_id)?;
        let mut ids = Vec::new();
        if self
            .storage
            .get(&self.namespaced_key(source_id.as_bytes(), 0))
            .await?
            .is_some()
        {
            ids.push(source_id.to_string());
        }

        let chunk_prefix = format!("{source_id}:chunk:");
        let prefix = self.namespaced_key(chunk_prefix.as_bytes(), 0);
        let mut cursor: Option<bytes::Bytes> = None;
        loop {
            let (batch, next) = self
                .storage
                .scan_prefix_bounded(&prefix, SCAN_BATCH, cursor.as_deref())
                .await?;
            for (key, value) in &batch {
                let ordinal = key.get(prefix.len()..).unwrap_or_default();
                if ordinal.is_empty() || !ordinal.iter().all(u8::is_ascii_digit) {
                    continue;
                }
                // Korruption ist nicht dasselbe wie "gehört nicht dazu".
                let doc: StoredDocument = serde_json::from_slice(value)?;
                let owner = doc
                    .metadata
                    .as_ref()
                    .and_then(|m| m.get("source_id"))
                    .and_then(|v| v.as_str());
                if owner == Some(source_id) {
                    ids.push(doc.id);
                }
            }
            match next {
                Some(n) if !batch.is_empty() => cursor = Some(n),
                _ => return Ok(ids),
            }
        }
    }

    /// Löscht ein Quelldokument samt aller Chunks in einer Transaktion.
    /// Liefert die Anzahl entfernter Schlüssel; `0` heißt: nichts vorhanden.
    #[tracing::instrument(level = "trace", skip(self, source_id))]
    pub async fn delete_document(&self, source_id: &str) -> Result<usize> {
        let candidates = self.document_chunk_ids(source_id).await?;
        let _guards = self
            .lock_keys_sorted(
                std::iter::once(source_id).chain(candidates.iter().map(String::as_str)),
            )
            .await;
        // Unter Sperre neu lesen: der Bestand kann sich inzwischen geändert haben.
        let ids = self.document_chunk_ids(source_id).await?;
        if ids.is_empty() {
            return Ok(0);
        }

        let mut db_tx = self.begin_transaction()?;
        for id in &ids {
            if let Err(e) = self.delete_op(&mut db_tx, id).await {
                if let Err(rollback_err) = db_tx.rollback().await {
                    tracing::error!("[INV-DB-3] rollback delete_document: {rollback_err}");
                }
                return Err(e);
            }
        }
        db_tx.commit().await?;
        self.check_and_trigger_community_detection(ids.len());
        Ok(ids.len())
    }

    /// Schreibt alle Chunks eines Quelldokuments und entfernt nicht mehr vorhandene
    /// in einer Transaktion: entweder der neue Stand vollständig oder der alte.
    #[tracing::instrument(level = "trace", skip(self, source_id, chunks))]
    pub async fn replace_document(&self, source_id: &str, chunks: &[ChunkWrite]) -> Result<()> {
        super::validate_doc_id(source_id)?;
        if chunks.is_empty() || chunks.len() > 10_000 {
            return Err(ContextraError::invalid_input(
                "replace_document requires 1..=10000 chunks",
            ));
        }
        let mut new_ids = BTreeSet::new();
        for chunk in chunks {
            if chunk.id.len() > 1024 || !new_ids.insert(chunk.id.as_str()) {
                return Err(ContextraError::invalid_input(
                    "chunk IDs must be unique and at most 1024 bytes",
                ));
            }
            if let Some(embedding) = &chunk.embedding {
                if embedding.len() != self.dimension {
                    return Err(ContextraError::invalid_input(format!(
                        "Dimension mismatch: expected {}, got {}",
                        self.dimension,
                        embedding.len()
                    )));
                }
                super::internal::validate_embedding(embedding)?;
            }
        }

        self.apply_insert_backpressure().await;
        let candidates = self.document_chunk_ids(source_id).await?;
        let _guards = self
            .lock_keys_sorted(
                std::iter::once(source_id)
                    .chain(candidates.iter().map(String::as_str))
                    .chain(new_ids.iter().copied()),
            )
            .await;
        let existing = self.document_chunk_ids(source_id).await?;

        let mut db_tx = self.begin_transaction()?;
        let result = async {
            for stale in existing.iter().filter(|id| !new_ids.contains(id.as_str())) {
                self.delete_op(&mut db_tx, stale).await?;
            }
            for chunk in chunks {
                self.write_chunk_op(&db_tx, source_id, chunk).await?;
            }
            Ok::<(), ContextraError>(())
        }
        .await;

        match result {
            Ok(()) => {
                db_tx.commit().await?;
                self.check_and_trigger_community_detection(chunks.len());
                Ok(())
            }
            Err(e) => {
                if let Err(rollback_err) = db_tx.rollback().await {
                    tracing::error!("[INV-DB-3] rollback replace_document: {rollback_err}");
                }
                Err(e)
            }
        }
    }

    async fn write_chunk_op(
        &self,
        db_tx: &crate::transaction::DbTransaction<S, V>,
        source_id: &str,
        chunk: &ChunkWrite,
    ) -> Result<()> {
        let mut metadata = chunk.metadata.clone();
        metadata.insert("source_id".to_string(), serde_json::json!(source_id));

        if let Some(embedding) = &chunk.embedding {
            metadata.remove("embedding");
            let metadata = Some(serde_json::Value::Object(metadata));
            return self.update_op(db_tx, &chunk.id, embedding, metadata).await;
        }

        metadata.insert("embedding".to_string(), serde_json::json!("pending"));
        let doc_id = DocId::from_key(&chunk.id)?;
        let user_key = self.namespaced_key(chunk.id.as_bytes(), 0);
        let previous = self.storage.get_tracked(db_tx.tx_id, &user_key).await?;
        let had_vector = match &previous {
            Some(bytes) => !serde_json::from_slice::<StoredDocument>(bytes)?
                .embedding
                .is_empty(),
            None => false,
        };
        db_tx.stage_text_delete(doc_id);
        if had_vector {
            self.index.delete(db_tx.tx_id, doc_id).await?;
        }
        self.insert_doc_op(
            db_tx,
            &chunk.id,
            &[],
            Some(serde_json::Value::Object(metadata.clone())),
        )
        .await?;
        // `insert_doc_op` legt die Metadaten nur an, falls sie fehlen; hier ersetzen.
        let meta = StoredDocumentMeta::from(&StoredDocument {
            id: chunk.id.clone(),
            embedding: Vec::new(),
            metadata: Some(serde_json::Value::Object(metadata)),
        });
        let doc_key = self.namespaced_key(&doc_id.inner().to_le_bytes(), 1);
        self.storage
            .put(db_tx.tx_id, &doc_key, &serde_json::to_vec(&meta)?)
            .await
    }
}
