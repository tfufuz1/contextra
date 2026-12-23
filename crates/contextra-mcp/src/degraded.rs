//! Degradierter Betrieb ohne Embedder (`D-48`): BM25-only, `embedding: pending`, Nachholen.

use std::collections::BTreeSet;
use std::sync::Arc;

use contextra::{
    CollectionHandle, DocKey, DocumentWrite, ExpectedVersion, IngestChunk, KeyVersion, Principal,
    ScopeOpts,
};
use contextra_ports::{BoxFuture, EmbeddingError, EmbeddingProvider};
use contextra_types::ContextraError;

use crate::server::McpServer;
use crate::store_access::unsupported;

const NO_EMBEDDER: &str = "none";
const BACKFILL_COOLDOWN_NS: u64 = 30_000_000_000;

#[derive(Default)]
pub(crate) struct BackfillState {
    breaker_open_until_ns: Option<u64>,
    permanently_failed: BTreeSet<(String, Vec<u8>)>,
}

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

    /// Bindet eine ohne Embedder angelegte Collection an den aktuellen Embedder.
    ///
    /// Bereits gebundene Collections und Server ohne Embedder bleiben unverändert.
    pub(crate) async fn bind_if_unbound(
        &self,
        col: CollectionHandle,
    ) -> Result<CollectionHandle, ContextraError> {
        if col.dimension() != 0 || !self.has_embedder() {
            return Ok(col);
        }
        let dim = u32::try_from(self.embedder.embedding_dim())
            .map_err(|_| ContextraError::InvalidInput("embedding dimension too large".into()))?;
        if dim == 0 {
            return Ok(col);
        }
        col.reembed_bind_fingerprint(dim, self.fingerprint_bytes())
            .await?;
        self.db.collection(col.name()).await
    }

    /// Holt fehlende Embeddings nach und liefert die Zahl der nachgeholten Chunks.
    ///
    /// Ohne Embedder gibt es nichts nachzuholen (`Ok(0)`). Ein Dokument, das während des
    /// Nachholens geändert oder gelöscht wird, bleibt dem neueren Schreibvorgang überlassen.
    /// Bei `EmbeddingError::Unavailable` greift eine 30-s-Abkühlung ohne Busy-Loop;
    /// `ComputationFailed` wird endgültig markiert und nicht wiederholt (`B-36`).
    ///
    /// # Errors
    /// [`ContextraError::EmbeddingUnavailable`], wenn der Embedder nicht erreichbar oder in
    /// Abkühlung ist; sonst Fehler aus Lesen und Schreiben.
    pub async fn backfill_pending(&self) -> Result<usize, ContextraError> {
        if !self.has_embedder() {
            return Ok(0);
        }
        {
            let now = self.clock.monotonic_nanos();
            let mut state = self.backfill_state.lock().await;
            if state.breaker_open_until_ns.is_some_and(|until| now < until) {
                return Err(ContextraError::EmbeddingUnavailable(
                    "embedder cooldown active".into(),
                ));
            }
            state.breaker_open_until_ns = None;
        }
        let principal = self.principal();
        let mut total = 0;
        for name in self.db.collections().await? {
            let col = self.db.collection(&name).await?;
            let pending = col.documents_without_vector(&principal)?;
            if pending.is_empty() {
                continue;
            }
            let col = self.bind_if_unbound(col).await?;
            for key in pending {
                let id_key = (col.name().as_str().to_owned(), key.as_bytes().to_vec());
                if self
                    .backfill_state
                    .lock()
                    .await
                    .permanently_failed
                    .contains(&id_key)
                {
                    continue;
                }
                match self.backfill_document(&col, &key, &principal).await {
                    Ok(n) => total += n,
                    Err(ContextraError::EmbeddingUnavailable(msg)) => {
                        let until = self
                            .clock
                            .monotonic_nanos()
                            .saturating_add(BACKFILL_COOLDOWN_NS);
                        self.backfill_state.lock().await.breaker_open_until_ns = Some(until);
                        return Err(ContextraError::EmbeddingUnavailable(msg));
                    }
                    Err(ContextraError::EmbeddingFailed(msg)) => {
                        tracing::warn!(
                            error = %msg,
                            "Embedding dauerhaft fehlgeschlagen, wird nicht erneut versucht"
                        );
                        self.backfill_state
                            .lock()
                            .await
                            .permanently_failed
                            .insert(id_key);
                    }
                    Err(e) => return Err(e),
                }
            }
        }
        Ok(total)
    }

    async fn backfill_document(
        &self,
        col: &CollectionHandle,
        key: &DocKey,
        principal: &Principal,
    ) -> Result<usize, ContextraError> {
        let doc = match col.get(key, principal, ScopeOpts::default()).await {
            Ok(doc) => doc,
            Err(ContextraError::NotFound(_)) => return Ok(0),
            Err(e) => return Err(e),
        };
        let texts: Vec<&str> = doc.chunks.iter().map(|c| c.text.as_str()).collect();
        let vectors = if texts.is_empty() {
            Vec::new()
        } else {
            match self.embedder.embed_batch(&texts).await {
                Ok(v) if v.len() == texts.len() => v,
                Ok(v) => {
                    return Err(ContextraError::EmbeddingFailed(
                        format!(
                            "embedding batch length mismatch: expected {}, got {}",
                            texts.len(),
                            v.len()
                        )
                        .into(),
                    ));
                }
                Err(EmbeddingError::Unavailable(msg)) => {
                    return Err(ContextraError::EmbeddingUnavailable(msg.into()));
                }
                Err(EmbeddingError::ComputationFailed(msg)) => {
                    return Err(ContextraError::EmbeddingFailed(msg.into()));
                }
                Err(EmbeddingError::InputTooLong { len, max }) => {
                    return Err(ContextraError::EmbeddingFailed(
                        format!("input too long: {len} tokens, max {max}").into(),
                    ));
                }
            }
        };
        let chunks: Vec<IngestChunk> = doc
            .chunks
            .into_iter()
            .zip(vectors)
            .map(|(c, vector)| IngestChunk {
                chunk_index: c.chunk_index,
                section_id: c.section_id,
                text: c.text,
                vector: Some(vector),
                metadata: c.metadata,
                flags: c.flags,
            })
            .collect();
        let count = chunks.len();
        let write = DocumentWrite {
            collection: col.name().clone(),
            doc_key: doc.doc_key,
            chunks,
            source: doc.manifest.source,
            acl_labels: doc
                .manifest
                .acl_labels
                .into_iter()
                .map(String::into_boxed_str)
                .collect(),
            expected_version: ExpectedVersion::Exactly(KeyVersion::try_from(doc.version)?),
            embedding_fingerprint: self.fingerprint_bytes(),
            ingested_at_ms: doc.manifest.ingested_at_ms,
        };
        match col.upsert(write).await {
            Ok(_) => Ok(count),
            Err(ContextraError::Conflict(_)) => Ok(0),
            Err(e) => Err(e),
        }
    }
}
