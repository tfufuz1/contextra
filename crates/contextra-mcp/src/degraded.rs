//! Degradierter Betrieb ohne Embedder (`D-48`): BM25-only, `embedding: pending`, Nachholen.

use std::sync::Arc;

use contextra::EmbeddingFingerprint;
use contextra_ports::{BoxFuture, EmbeddingError, EmbeddingProvider};
use contextra_types::ContextraError;
use serde_json::Value;

use crate::server::McpServer;

const NO_EMBEDDER: &str = "none";
/// Chunks je Nachhol-Aufruf (`D-48`).
const EMBED_BATCH: usize = 32;

/// Platzhalter ohne Embedding-Fähigkeit.
pub struct NoEmbedder;

impl NoEmbedder {
    /// Als Port-Objekt für [`McpServer`].
    pub fn shared() -> Arc<dyn EmbeddingProvider> {
        Arc::new(Self)
    }
}

impl EmbeddingProvider for NoEmbedder {
    fn provider_name(&self) -> &str {
        NO_EMBEDDER
    }

    fn embed<'a>(&'a self, _text: &'a str) -> BoxFuture<'a, Result<Vec<f32>, EmbeddingError>> {
        Box::pin(async { Err(EmbeddingError::Unavailable("kein Embedder".into())) })
    }

    fn embedding_dim(&self) -> usize {
        0
    }
}

impl McpServer {
    /// Fingerprint des Embedders; wird je Collection bei der ersten Einfügung festgeschrieben.
    #[must_use]
    pub fn with_embedding_fingerprint(mut self, fingerprint: EmbeddingFingerprint) -> Self {
        self.fingerprint = Some(fingerprint);
        self
    }

    /// Prüft alle vorhandenen Collections, ohne zu schreiben.
    ///
    /// # Errors
    /// [`ContextraError::ModelMismatch`] bei Abweichung.
    pub async fn check_fingerprints(&self) -> Result<(), ContextraError> {
        let Some(fingerprint) = &self.fingerprint else {
            return Ok(());
        };
        for name in self.db.list_collections().await? {
            let col = self.db.collection(&name).await?;
            col.check_fingerprint(fingerprint).await?;
        }
        Ok(())
    }

    pub(crate) fn has_embedder(&self) -> bool {
        self.embedder.provider_name() != NO_EMBEDDER
    }

    /// `None` bedeutet degradiert; der Ausfall wird protokolliert (ohne Inhalte).
    pub(crate) async fn try_embed(&self, text: &str) -> Option<Vec<f32>> {
        match self.embedder.embed(text).await {
            Ok(vector) => Some(vector),
            Err(e) => {
                if self.has_embedder() {
                    tracing::warn!(error = %e, "Embedding fehlgeschlagen, degradierter Betrieb");
                }
                None
            }
        }
    }

    /// Holt `pending`-Embeddings aller Collections in Batches nach; liefert deren Anzahl.
    /// Bricht beim ersten Embedding-Fehler ab; der Rest bleibt `pending`.
    pub async fn backfill_pending(&self) -> Result<usize, ContextraError> {
        let mut done = 0usize;
        if !self.has_embedder() {
            return Ok(done);
        }
        for name in self.db.list_collections().await? {
            let col = self.db.collection(&name).await?;
            if let Some(fingerprint) = &self.fingerprint {
                col.check_fingerprint(fingerprint).await?;
            }
            loop {
                let pending = col.pending_documents(EMBED_BATCH).await?;
                if pending.is_empty() {
                    break;
                }
                let texts: Vec<&str> = pending
                    .iter()
                    .map(|(_, meta)| meta.get("text").and_then(Value::as_str).unwrap_or(""))
                    .collect();
                let vectors = self
                    .embedder
                    .embed_batch(&texts)
                    .await
                    .map_err(|e| ContextraError::Internal(format!("Nachholen: {e}").into()))?;
                if vectors.len() != pending.len() {
                    return Err(ContextraError::Internal(
                        "Nachholen: falsche Anzahl Embeddings".into(),
                    ));
                }
                if let Some(fingerprint) = &self.fingerprint {
                    col.bind_fingerprint(fingerprint).await?;
                }
                for ((id, meta), vector) in pending.iter().zip(vectors) {
                    // Zwischenzeitlich gelöschte oder geänderte Dokumente bleiben unberührt.
                    if col.complete_pending(id, meta, &vector).await? {
                        done += 1;
                    }
                }
            }
        }
        Ok(done)
    }
}
