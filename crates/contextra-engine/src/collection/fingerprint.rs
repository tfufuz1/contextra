//! Embedding-Fingerprint je Collection (`D-48`, `docs/SPEC.md` §7.1).

use contextra_ports::{StorageEngine, VectorIndex};
use contextra_types::{ContextraError, ModelMismatchDetail, Result};
use serde::{Deserialize, Serialize};

use super::Collection;

const FINGERPRINT_KEY: &[u8] = b"__meta:fingerprint";

/// Herkunft der Vektoren einer Collection.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EmbeddingFingerprint {
    /// Provider bzw. Dialekt, z. B. `ollama` oder `openai`.
    pub provider: String,
    /// Modellname.
    pub model: String,
    /// Vektordimension.
    pub dim: usize,
    /// Ob Vektoren vor dem Speichern normiert werden.
    pub normalize: bool,
    /// Digest der Modelldatei, sofern der Provider ihn liefert.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub model_digest: Option<String>,
}

impl<S: StorageEngine, V: VectorIndex> Collection<S, V> {
    /// Festgeschriebener Fingerprint; `None` vor der ersten Einfügung mit Vektor.
    pub async fn fingerprint(&self) -> Result<Option<EmbeddingFingerprint>> {
        let key = self.namespaced_key(FINGERPRINT_KEY, 4);
        match self.storage.get(&key).await? {
            Some(bytes) => Ok(Some(serde_json::from_slice(&bytes)?)),
            None => Ok(None),
        }
    }

    /// Prüft `offered` gegen Dimension und gespeicherten Fingerprint, ohne zu schreiben.
    ///
    /// # Errors
    /// [`ContextraError::ModelMismatch`] bei jeder Abweichung.
    pub async fn check_fingerprint(&self, offered: &EmbeddingFingerprint) -> Result<()> {
        let stored = self.fingerprint().await?;
        if offered.dim == self.dimension && stored.as_ref().is_none_or(|s| s == offered) {
            return Ok(());
        }
        let stored = match stored {
            Some(s) => serde_json::to_string(&s)?,
            None => format!("dim={}", self.dimension),
        };
        Err(ContextraError::ModelMismatch(Box::new(
            ModelMismatchDetail {
                collection: self.name.clone(),
                stored,
                offered: serde_json::to_string(offered)?,
            },
        )))
    }

    /// Wie [`Self::check_fingerprint`], schreibt `offered` aber beim ersten Mal fest.
    pub async fn bind_fingerprint(&self, offered: &EmbeddingFingerprint) -> Result<()> {
        self.check_fingerprint(offered).await?;
        let _guard = self.kv_locks.lock_for("__meta:fingerprint").await;
        // Erneut unter der Sperre: ein paralleler Aufruf kann inzwischen geschrieben haben.
        self.check_fingerprint(offered).await?;
        if self.fingerprint().await?.is_some() {
            return Ok(());
        }
        let key = self.namespaced_key(FINGERPRINT_KEY, 4);
        let data = serde_json::to_vec(offered)?;
        let db_tx = self.begin_transaction()?;
        match self.storage.put(db_tx.tx_id, &key, &data).await {
            Ok(()) => db_tx.commit().await,
            Err(e) => {
                if let Err(rollback_err) = db_tx.rollback().await {
                    tracing::error!("[INV-DB-3] Failed to rollback fingerprint: {rollback_err}");
                }
                Err(e)
            }
        }
    }
}
