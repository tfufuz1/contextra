//! Storage-transactional adapter implementing `contextra_text::TextTxSource` for engine layers.

use contextra_ports::{erasure::DocScope, BoxFuture, StorageEngine};
use contextra_store::LsmStorage;
use contextra_text::TextTxSource;
use contextra_types::{ContextraError, ErasureState, Result, Seq, TenantId, TxId};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

/// Engine adapter bridging `TextErasure` transactions and LSM version-collapse registration.
pub struct EngineTextTxSource {
    storage: Arc<LsmStorage>,
    next_tx: Arc<AtomicU64>,
    tenant: TenantId,
    collection: String,
    key_prefix: Option<Vec<u8>>,
}

impl EngineTextTxSource {
    /// Creates a new transaction source for one collection's `TextErasure` layer.
    pub fn new(
        storage: Arc<LsmStorage>,
        next_tx: Arc<AtomicU64>,
        tenant: TenantId,
        collection: impl Into<String>,
        tenanted: bool,
    ) -> Self {
        let key_prefix = if tenanted {
            Some(format!("t:{}:", tenant.inner()).into_bytes())
        } else {
            None
        };
        Self {
            storage,
            next_tx,
            tenant,
            collection: collection.into(),
            key_prefix,
        }
    }

    fn matches_scope(&self, docs: &[DocScope]) -> bool {
        docs.iter().any(|scope| match scope {
            DocScope::Tenant { tenant } => *tenant == self.tenant,
            DocScope::Collection { tenant, collection }
            | DocScope::Set {
                tenant, collection, ..
            } => *tenant == self.tenant && collection == &self.collection,
        })
    }
}

impl TextTxSource for EngineTextTxSource {
    fn begin<'a>(&'a self) -> BoxFuture<'a, Result<TxId>> {
        Box::pin(async move {
            let id = self.next_tx.fetch_add(1, Ordering::SeqCst);
            if id > TxId::MAX_COLLECTION_SEQUENCE {
                return Err(ContextraError::Transaction(
                    "TxId counter exhausted during text erasure".into(),
                ));
            }
            Ok(TxId::new(id))
        })
    }

    fn rollback<'a>(&'a self, tx: TxId) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move { <LsmStorage as StorageEngine>::rollback(&*self.storage, tx).await })
    }

    fn register_collapse<'a>(&'a self, keys: Vec<Vec<u8>>, seq: Seq) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move {
            if keys.is_empty() {
                return Ok(());
            }
            let seq_raw = seq.0;
            let entries: Vec<(Vec<u8>, u64)> = keys
                .into_iter()
                .map(|key| {
                    let physical = match &self.key_prefix {
                        Some(prefix) => {
                            let mut out = Vec::with_capacity(prefix.len() + key.len());
                            out.extend_from_slice(prefix);
                            out.extend_from_slice(&key);
                            out
                        }
                        None => key,
                    };
                    (physical, seq_raw)
                })
                .collect();

            let jobs = self.storage.erasure_kernel().open_jobs();
            for job in jobs {
                if matches!(job.state, ErasureState::Sealed | ErasureState::Completed)
                    || job.state.is_terminal()
                {
                    continue;
                }
                if self.matches_scope(&job.scope.docs) {
                    self.storage
                        .register_erasure_collapse(job.id, entries.clone())
                        .await
                        .map_err(|err| ContextraError::Storage(err.to_string().into()))?;
                }
            }
            Ok(())
        })
    }
}
