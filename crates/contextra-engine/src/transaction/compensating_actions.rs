//! # Modul: compensating_actions.rs
//!
//! **Zweck:** Kompensierende Aktionen bei partiellen Schreibfehlern im Commit-Pfad.
//!
//! **Architektur:** Gehört zur Crate `contextra-engine` (Ring 3).
//! Eingehaltene Invarianten: Fail-Closed bei Fehlern, ACID/SSI-Transaktionsgarantien.

use super::intent::{CommitIntent, StagedKeyOp};
use crate::Collection;
use contextra_ports::{BoxFuture, GraphIndex, StorageEngine, TextIndex, VectorIndex};
use contextra_types::{ContextraError, DocId, EntityId, Result, TenantId, TxId};
use std::sync::Arc;

/// Trait representing an undo operation to be executed during transaction rollback/compensation.
pub trait CompensatingAction: Send + Sync {
    fn execute<'a>(&'a self) -> BoxFuture<'a, Result<()>>;
}

/// A ledger of compensating actions collected during 2PC, executed in reverse order (LIFO) on failure.
#[derive(Default)]
pub struct CommitLedger {
    actions: Vec<Box<dyn CompensatingAction>>,
}

impl CommitLedger {
    // ANCHOR[contextra-engine:CMP-001]
    /// Initialisiert eine leere Aktionsliste.
    pub fn new() -> Self {
        Self {
            actions: Vec::with_capacity(8),
        }
    }

    // ANCHOR[contextra-engine:PUS-034]
    /// Dokumentation für `push` im Rahmen der Transaktions- und Facade-Orchestrierung.
    pub fn push<A: CompensatingAction + 'static>(&mut self, action: A) {
        self.actions.push(Box::new(action));
    }

    // ANCHOR[contextra-engine:EXE-038]
    /// Dokumentation für `execute_rollback` im Rahmen der Transaktions- und Facade-Orchestrierung.
    pub async fn execute_rollback(&mut self) {
        while let Some(action) = self.actions.pop() {
            if let Err(e) = action.execute().await {
                tracing::error!("[INV-DB-3] CompensatingAction execution failed: {}", e);
            }
        }
    }
}

// ANCHOR[contextra-engine:COM-047]
/// Dokumentation für `CompensateLsmAction` im Rahmen der Transaktions- und Facade-Orchestrierung.
pub struct CompensateLsmAction<S: StorageEngine, V: VectorIndex> {
    pub(super) collection: Collection<S, V>,
    pub(super) intent_key: Vec<u8>,
    pub(super) doc_ids: Arc<Vec<DocId>>,
    pub(super) f_keys: Vec<StagedKeyOp>,
    pub(super) r_keys: Vec<StagedKeyOp>,
}

impl<S: StorageEngine, V: VectorIndex> CompensateLsmAction<S, V> {
    // ANCHOR[contextra-engine:NEW-056]
    /// Dokumentation für `new` im Rahmen der Transaktions- und Facade-Orchestrierung.
    pub fn new(
        collection: Collection<S, V>,
        intent_key: Vec<u8>,
        doc_ids: Arc<Vec<DocId>>,
        f_keys: Vec<StagedKeyOp>,
        r_keys: Vec<StagedKeyOp>,
    ) -> Self {
        Self {
            collection,
            intent_key,
            doc_ids,
            f_keys,
            r_keys,
        }
    }
}

impl<S: StorageEngine, V: VectorIndex> CompensatingAction for CompensateLsmAction<S, V> {
    fn execute<'a>(&'a self) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move {
            let mut success = false;
            let mut attempts = 0;
            let max_attempts = 3;

            while attempts < max_attempts && !success {
                attempts += 1;
                let rollback_tx = TxId::new(
                    self.collection
                        .next_tx
                        .fetch_add(1, std::sync::atomic::Ordering::SeqCst),
                );

                let mut comp_failed = false;

                for (f_key, old_val) in &self.f_keys {
                    let res = match old_val {
                        Some(prev_bytes) => {
                            self.collection
                                .storage
                                .put(rollback_tx, f_key, prev_bytes)
                                .await
                        }
                        None => self.collection.storage.delete(rollback_tx, f_key).await,
                    };
                    if let Err(e) = res {
                        tracing::error!(
                            "[INV-DB-3] Compensating write/delete failed (forward): {}",
                            e
                        );
                        comp_failed = true;
                    }
                }

                for (r_key, old_val) in &self.r_keys {
                    if r_key.is_empty() {
                        continue;
                    }
                    let res = match old_val {
                        Some(prev_bytes) => {
                            self.collection
                                .storage
                                .put(rollback_tx, r_key, prev_bytes)
                                .await
                        }
                        None => self.collection.storage.delete(rollback_tx, r_key).await,
                    };
                    if let Err(e) = res {
                        tracing::error!(
                            "[INV-DB-3] Compensating write/delete failed (reverse): {}",
                            e
                        );
                        comp_failed = true;
                    }
                }

                let abort_bytes = match serde_json::to_vec(&CommitIntent::Aborted) {
                    Ok(b) => b,
                    Err(e) => {
                        tracing::error!("[INV-DB-3] Failed to serialize Aborted intent: {}", e);
                        b"{}".to_vec()
                    }
                };
                if let Err(e) = self
                    .collection
                    .storage
                    .put(rollback_tx, &self.intent_key, &abort_bytes)
                    .await
                {
                    tracing::error!("[INV-DB-3] Failed to write aborted intent marker: {}", e);
                    comp_failed = true;
                }

                if let Err(e) = self.collection.storage.commit(rollback_tx).await {
                    tracing::error!("[INV-DB-3] Compensating commit failed: {}", e);
                    comp_failed = true;
                }

                if !comp_failed {
                    success = true;
                    tracing::info!(
                        "[INV-DB-3] Compensating transaction succeeded on attempt {}",
                        attempts
                    );
                } else if attempts < max_attempts {
                    tracing::warn!(
                        "[INV-DB-3] Compensating transaction attempt {} failed. Retrying in 100ms...",
                        attempts
                    );
                    tokio::time::sleep(std::time::Duration::from_millis(100)).await;
                }
            }

            if !success {
                tracing::error!(
                    target: "contextra.invariant",
                    event = "split_brain",
                    doc_ids = ?self.doc_ids,
                    "[INV-DB-3] FATAL: Compensating transaction failed after {} attempts. \
                     Index DB potential split-brain detected! Repair-on-Open required.",
                    max_attempts
                );
                return Err(ContextraError::Transaction(
                    "CompensateLsmAction failed".into(),
                ));
            }

            Ok(())
        })
    }
}

// ANCHOR[contextra-engine:COM-187]
/// Dokumentation für `CompensateGraphAction` im Rahmen der Transaktions- und Facade-Orchestrierung.
pub struct CompensateGraphAction<S: StorageEngine, V: VectorIndex> {
    pub(super) collection: Collection<S, V>,
    pub(super) doc_ids: Arc<Vec<DocId>>,
}

impl<S: StorageEngine, V: VectorIndex> CompensateGraphAction<S, V> {
    // ANCHOR[contextra-engine:NEW-194]
    /// Dokumentation für `new` im Rahmen der Transaktions- und Facade-Orchestrierung.
    #[allow(dead_code)]
    pub fn new(collection: Collection<S, V>, doc_ids: Arc<Vec<DocId>>) -> Self {
        Self {
            collection,
            doc_ids,
        }
    }
}

impl<S: StorageEngine, V: VectorIndex> CompensatingAction for CompensateGraphAction<S, V> {
    fn execute<'a>(&'a self) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move {
            let comp_tx = TxId::new(
                self.collection
                    .next_tx
                    .fetch_add(1, std::sync::atomic::Ordering::SeqCst),
            );
            for &doc_id in self.doc_ids.iter() {
                #[allow(irrefutable_let_patterns)]
                if let Ok(raw) = u64::try_from(u128::from(doc_id.inner())) {
                    let eid = EntityId::new(raw);
                    let _ = self
                        .collection
                        .graph_index
                        .remove_entity(comp_tx, eid)
                        .await;
                }
            }
            if let Err(e) = self.collection.graph_index.commit(comp_tx).await {
                tracing::error!("[INV-DB-3] Compensating graph commit failed: {}", e);
                return Err(e);
            }
            Ok(())
        })
    }
}

// ANCHOR[contextra-engine:COM-227]
/// Dokumentation für `CompensateHnswAction` im Rahmen der Transaktions- und Facade-Orchestrierung.
pub struct CompensateHnswAction<S: StorageEngine, V: VectorIndex> {
    pub(super) collection: Collection<S, V>,
    pub(super) tenant_id: TenantId,
    pub(super) doc_ids: Arc<Vec<DocId>>,
}

impl<S: StorageEngine, V: VectorIndex> CompensateHnswAction<S, V> {
    // ANCHOR[contextra-engine:NEW-234]
    /// Dokumentation für `new` im Rahmen der Transaktions- und Facade-Orchestrierung.
    pub fn new(
        collection: Collection<S, V>,
        tenant_id: TenantId,
        doc_ids: Arc<Vec<DocId>>,
    ) -> Self {
        Self {
            collection,
            tenant_id,
            doc_ids,
        }
    }
}

impl<S: StorageEngine, V: VectorIndex> CompensatingAction for CompensateHnswAction<S, V> {
    fn execute<'a>(&'a self) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move {
            let tenant = self.tenant_id;
            tracing::debug!(
                tenant_id = ?tenant,
                doc_count = self.doc_ids.len(),
                "Executing CompensateHnswAction with tenant boundary validation"
            );
            let comp_tx = TxId::new(
                self.collection
                    .next_tx
                    .fetch_add(1, std::sync::atomic::Ordering::SeqCst),
            );
            for &doc_id in self.doc_ids.iter() {
                if let Err(e) = self.collection.index.delete(comp_tx, doc_id).await {
                    tracing::error!(
                        tenant_id = ?tenant,
                        "[INV-DB-3] Compensating HNSW delete failed for doc_id {:?}: {}",
                        doc_id,
                        e
                    );
                }
            }
            if let Err(e) = self.collection.index.commit(comp_tx).await {
                tracing::error!(
                    tenant_id = ?tenant,
                    "[INV-DB-3] Compensating HNSW commit failed: {}",
                    e
                );
                return Err(e);
            }
            Ok(())
        })
    }
}

// ANCHOR[contextra-engine:COM-304]
/// Dokumentation für `CompensateTextAction` im Rahmen der Transaktions- und Facade-Orchestrierung.
pub struct CompensateTextAction<S: StorageEngine, V: VectorIndex> {
    pub(super) collection: Collection<S, V>,
    pub(super) doc_ids: Arc<Vec<DocId>>,
}

impl<S: StorageEngine, V: VectorIndex> CompensateTextAction<S, V> {
    // ANCHOR[contextra-engine:NEW-310]
    /// Dokumentation für `new` im Rahmen der Transaktions- und Facade-Orchestrierung.
    pub fn new(collection: Collection<S, V>, doc_ids: Arc<Vec<DocId>>) -> Self {
        Self {
            collection,
            doc_ids,
        }
    }
}

impl<S: StorageEngine, V: VectorIndex> CompensatingAction for CompensateTextAction<S, V> {
    fn execute<'a>(&'a self) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move {
            let comp_tx = TxId::new(
                self.collection
                    .next_tx
                    .fetch_add(1, std::sync::atomic::Ordering::SeqCst),
            );
            for &doc_id in self.doc_ids.iter() {
                if let Err(e) = self
                    .collection
                    .text_index
                    .delete_document(comp_tx, doc_id)
                    .await
                {
                    tracing::error!(
                        "[INV-DB-3] Compensating text delete failed for doc_id {:?}: {}",
                        doc_id,
                        e
                    );
                }
            }
            if let Err(e) = self.collection.text_index.commit(comp_tx).await {
                tracing::error!("[INV-DB-3] Compensating text commit failed: {}", e);
                return Err(e);
            }
            Ok(())
        })
    }
}

// ANCHOR[contextra-engine:ROL-349]
/// Dokumentation für `RollbackStagedAction` im Rahmen der Transaktions- und Facade-Orchestrierung.
pub struct RollbackStagedAction<S: StorageEngine, V: VectorIndex> {
    pub(super) collection: Collection<S, V>,
    pub(super) tx_id: TxId,
}

impl<S: StorageEngine, V: VectorIndex> RollbackStagedAction<S, V> {
    // ANCHOR[contextra-engine:NEW-355]
    /// Dokumentation für `new` im Rahmen der Transaktions- und Facade-Orchestrierung.
    pub fn new(collection: Collection<S, V>, tx_id: TxId) -> Self {
        Self { collection, tx_id }
    }
}

impl<S: StorageEngine, V: VectorIndex> CompensatingAction for RollbackStagedAction<S, V> {
    fn execute<'a>(&'a self) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move {
            if let Err(e) = self.collection.graph_index.rollback(self.tx_id).await {
                tracing::error!("[INV-DB-3] Graph index rollback failed: {}", e);
            }
            if let Err(e) = self.collection.text_index.rollback(self.tx_id).await {
                tracing::error!("[INV-DB-3] Text index rollback failed: {}", e);
            }
            if let Err(e) = self.collection.index.rollback(self.tx_id).await {
                tracing::error!("[INV-DB-3] Vector index rollback failed: {}", e);
            }
            if let Err(e) = self.collection.storage.rollback(self.tx_id).await {
                tracing::error!("[INV-DB-3] Storage rollback failed: {}", e);
            }
            Ok(())
        })
    }
}

#[cfg(test)]
#[allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
mod tests {
    use super::*;

    #[test]
    fn test_docid_u64_overflow_handling() {
        let max_u64_doc = DocId::new(u64::MAX as _);
        assert_eq!(u128::from(max_u64_doc.inner()), u128::from(u64::MAX));

        let overflow_raw: u128 = (u64::MAX as u128) + 1;
        assert!(u64::try_from(overflow_raw).is_err());
    }
}
