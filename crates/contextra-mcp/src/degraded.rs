//! Degradierter Betrieb ohne Embedder (`D-48`): BM25-only, `embedding: pending`, Nachholen.

use std::sync::Arc;

use contextra_ports::{BoxFuture, EmbeddingError, EmbeddingProvider};
use contextra_types::ContextraError;

use crate::server::McpServer;
use crate::store_access::unsupported;

const NO_EMBEDDER: &str = "none";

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
    /// Fingerprint des Embedders; wird beim Anlegen einer Collection gebunden.
    #[must_use]
    pub fn with_embedding_fingerprint(mut self, fingerprint: Vec<u8>) -> Self {
        self.fingerprint = Some(fingerprint);
        self
    }

    /// Prüft die gebundenen Fingerprints aller Collections.
    ///
    /// # Errors
    /// [`ContextraError::CapabilityUnsupported`], sobald ein Fingerprint konfiguriert ist:
    /// die V3E-Engine legt den gebundenen Fingerprint nicht offen (`FA-01`).
    pub async fn check_fingerprints(&self) -> Result<(), ContextraError> {
        if self.fingerprint.is_none() {
            return Ok(());
        }
        Err(unsupported(
            "mcp.check_fingerprints",
            "die Engine bietet keinen Lesezugriff auf den gebundenen Fingerprint (FA-01)",
        ))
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

    /// Bettet mehrere Abschnitte gemeinsam ein; `None` bedeutet degradiert.
    pub(crate) async fn try_embed_batch(&self, texts: &[&str]) -> Option<Vec<Vec<f32>>> {
        if texts.is_empty() {
            return Some(Vec::new());
        }
        match self.embedder.embed_batch(texts).await {
            Ok(vectors) if vectors.len() == texts.len() => Some(vectors),
            Ok(vectors) => {
                if self.has_embedder() {
                    tracing::warn!(
                        expected = texts.len(),
                        got = vectors.len(),
                        "Embedding-Batch-Länge weicht ab, degradierter Betrieb"
                    );
                }
                None
            }
            Err(e) => {
                if self.has_embedder() {
                    tracing::warn!(error = %e, "Embedding-Batch fehlgeschlagen, degradierter Betrieb");
                }
                None
            }
        }
    }

    /// Holt fehlende Embeddings nach.
    ///
    /// Ohne Embedder gibt es nichts nachzuholen (`Ok(0)`).
    ///
    /// # Errors
    /// [`ContextraError::CapabilityUnsupported`] mit Embedder: die V3E-Engine führt keine
    /// Liste von Dokumenten ohne Vektor (`FA-01`).
    pub async fn backfill_pending(&self) -> Result<usize, ContextraError> {
        if !self.has_embedder() {
            return Ok(0);
        }
        Err(unsupported(
            "mcp.backfill_pending",
            "die Engine führt keine Liste von Dokumenten ohne Vektor (FA-01)",
        ))
    }
}
