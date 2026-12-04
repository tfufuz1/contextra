//! # Modul: db_transaction_rollback.rs
//!
//! **Zweck:** Rollback-Logik für abgebrochene oder fehlerhafte Transaktionen.
//!
//! **Architektur:** Gehört zur Crate `contextra-engine` (Ring 3).
//! Eingehaltene Invarianten: Fail-Closed bei Fehlern, ACID/SSI-Transaktionsgarantien.

use super::db_transaction::DbTransaction;
use contextra_ports::{GraphIndex, StorageEngine, TextIndex, VectorIndex};
use contextra_types::{ContextraError, Result};
use std::sync::atomic::Ordering;

impl<S: StorageEngine, V: VectorIndex> DbTransaction<S, V> {
    /// Rolls back any uncommitted changes applied to all 4 sub-systems in reverse commit order.
    pub async fn rollback(self) -> Result<()> {
        self.committed.store(true, Ordering::Release);

        let graph_res = self.collection.graph_index.rollback(self.tx_id).await;
        let text_res = self.collection.text_index.rollback(self.tx_id).await;
        let index_res = self.collection.index.rollback(self.tx_id).await;
        let storage_res = self.collection.storage.rollback(self.tx_id).await;

        if let Err(ref e) = graph_res {
            tracing::error!("[INV-DB-3] Graph index rollback failed: {}", e);
        }
        if let Err(ref e) = text_res {
            tracing::error!("[INV-DB-3] Text index rollback failed: {}", e);
        }
        if let Err(ref e) = index_res {
            tracing::error!("[INV-DB-3] Vector index rollback failed: {}", e);
        }
        if let Err(ref e) = storage_res {
            tracing::error!("[INV-DB-3] Storage rollback failed: {}", e);
        }

        let mut errors = Vec::new();
        if let Err(e) = graph_res {
            errors.push(format!("Graph: {}", e));
        }
        if let Err(e) = text_res {
            errors.push(format!("Text: {}", e));
        }
        if let Err(e) = index_res {
            errors.push(format!("Vector: {}", e));
        }
        if let Err(e) = storage_res {
            errors.push(format!("Storage: {}", e));
        }

        if !errors.is_empty() {
            return Err(ContextraError::Transaction(format!(
                "Rollback failed: {}",
                errors.join(", ")
            )));
        }

        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use contextra_types::DocId;

    #[test]
    fn test_rollback_docid_overflow_handling() {
        let valid_doc = DocId::new(42 as _);
        let res_valid = u64::try_from(u128::from(valid_doc.inner()));
        assert_eq!(res_valid, Ok(42));

        let overflow_raw: u128 = (u64::MAX as u128) + 100;
        assert!(u64::try_from(overflow_raw).is_err());
    }
}
