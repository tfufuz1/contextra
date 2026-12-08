//! # Modul: db_transaction_commit.rs
//!
//! **Zweck:** Zweiphasiger Transaktionscommit mit SSI-Prüfung und WAL-Persistierung.
//!
//! **Architektur:** Gehört zur Crate `contextra-engine` (Ring 3).
//! Eingehaltene Invarianten: Fail-Closed bei Fehlern, ACID/SSI-Transaktionsgarantien.

use super::compensating_actions::{
    CommitLedger, CompensateGraphAction, CompensateHnswAction, CompensateLsmAction,
    CompensateTextAction, RollbackStagedAction,
};
use super::db_transaction::DbTransaction;
use crate::metrics_names::{record_histogram_safe, COMMIT_LATENCY};
use contextra_ports::{GraphIndex, StorageEngine, TextIndex, VectorIndex};
use contextra_types::{ContextraError, Result, TenantId};
use std::sync::atomic::Ordering;
use std::sync::Arc;

impl<S: StorageEngine, V: VectorIndex> DbTransaction<S, V> {
    // ANCHOR[contextra-engine:COM-021]
    /// Dokumentation für `commit_text_staged` im Rahmen der Transaktions- und Facade-Orchestrierung.
    pub(super) async fn commit_text_staged(&self) -> Result<()> {
        let text_deletes = {
            let mut guard = match self.staged_text_deletes.lock() {
                Ok(g) => g,
                Err(p) => p.into_inner(),
            };
            std::mem::take(&mut *guard)
        };
        let text_ops = {
            let mut guard = match self.staged_text_ops.lock() {
                Ok(g) => g,
                Err(p) => p.into_inner(),
            };
            std::mem::take(&mut *guard)
        };

        // Ein im selben Commit neu geschriebenes Dokument wird nicht vorab gelöscht: Der
        // Textindex sieht nur den committeten Stand, `upsert_document` ersetzt selbst.
        let rewritten: std::collections::BTreeSet<_> = text_ops.iter().map(|(id, _)| *id).collect();
        for doc_id in text_deletes {
            if rewritten.contains(&doc_id) {
                continue;
            }
            self.collection
                .text_index
                .delete_document(self.tx_id, doc_id)
                .await?;
        }

        for (doc_id, text) in text_ops {
            self.collection
                .text_index
                .upsert_document(self.tx_id, doc_id, &text)
                .await?;
        }

        Ok(())
    }

    // ANCHOR[contextra-engine:COM-054]
    /// Dokumentation für `commit_graph_staged` im Rahmen der Transaktions- und Facade-Orchestrierung.
    pub(super) async fn commit_graph_staged(&self) -> Result<()> {
        let entities = {
            let mut guard = match self.staged_graph_entities.lock() {
                Ok(g) => g,
                Err(p) => p.into_inner(),
            };
            std::mem::take(&mut *guard)
        };
        let edges = {
            let mut guard = match self.staged_graph_edges.lock() {
                Ok(g) => g,
                Err(p) => p.into_inner(),
            };
            std::mem::take(&mut *guard)
        };

        for entity in entities {
            self.collection
                .graph_index
                .add_entity(self.tx_id, entity)
                .await?;
        }

        for edge in edges {
            GraphIndex::add_edge(&*self.collection.graph_index, self.tx_id, edge).await?;
        }

        let hyperedges = {
            let mut guard = match self.staged_hyperedges.lock() {
                Ok(g) => g,
                Err(p) => p.into_inner(),
            };
            std::mem::take(&mut *guard)
        };

        for hyperedge in hyperedges {
            self.collection.graph_index.insert_hyperedge(hyperedge);
        }

        let edge_deletes = {
            let mut guard = match self.staged_graph_edge_deletes.lock() {
                Ok(g) => g,
                Err(p) => p.into_inner(),
            };
            std::mem::take(&mut *guard)
        };

        for (from, to) in edge_deletes {
            self.collection
                .graph_index
                .remove_edge(self.tx_id, from, to)
                .await?;
        }

        let entity_deletes = {
            let mut guard = match self.staged_graph_entity_deletes.lock() {
                Ok(g) => g,
                Err(p) => p.into_inner(),
            };
            std::mem::take(&mut *guard)
        };

        for entity_id in entity_deletes {
            self.collection
                .graph_index
                .remove_entity(self.tx_id, entity_id)
                .await?;
        }

        Ok(())
    }

    /// Commits the transaction atomically across all 4 indices (LSM, HNSW, BM25, CSR).
    pub async fn commit(self) -> Result<()> {
        let start_nanos = self.collection.clock().monotonic_nanos();
        let res = self.commit_internal().await;
        let end_nanos = self.collection.clock().monotonic_nanos();
        let elapsed_secs = (end_nanos.saturating_sub(start_nanos)) as f64 / 1_000_000_000.0;
        let sink = self.collection.metrics_sink();

        let status_label = if res.is_ok() { "success" } else { "error" };
        record_histogram_safe(
            sink.as_ref(),
            COMMIT_LATENCY,
            elapsed_secs,
            &[("status", status_label)],
        );

        res
    }

    async fn commit_internal(&self) -> Result<()> {
        let doc_ids = {
            let guard = match self.staged_doc_ids.lock() {
                Ok(g) => g,
                Err(p) => p.into_inner(),
            };
            Arc::clone(&guard)
        };

        let mut ledger = CommitLedger::new();
        ledger.push(RollbackStagedAction::new(
            self.collection.clone(),
            self.tx_id,
        ));

        // Register CompensateLsmAction so storage keys are compensated if any subsequent commit step fails
        let f_keys = {
            let mut guard = match self.staged_forward_keys.lock() {
                Ok(g) => g,
                Err(p) => p.into_inner(),
            };
            std::mem::take(&mut *guard)
        };
        let r_keys = {
            let mut guard = match self.staged_reverse_keys.lock() {
                Ok(g) => g,
                Err(p) => p.into_inner(),
            };
            std::mem::take(&mut *guard)
        };

        // Ein Commit = ein WAL-Frame (SPEC §6.9): Dokumente, Text-Postings und
        // Text-Statistik liegen im selben Transaktionspuffer und werden mit genau einem
        // Store-Commit dauerhaft. Die Indizes im Speicher folgen danach; nach einem Absturz
        // baut `open` sie aus dem Store neu auf (`load_index`, `load_stats`, `load_from_storage`).
        if let Err(e) = self.commit_text_staged().await {
            ledger.execute_rollback().await;
            return Err(e);
        }
        if let Err(e) = self.commit_graph_staged().await {
            ledger.execute_rollback().await;
            return Err(e);
        }
        // `text_index.commit` schreibt die Statistik in den Puffer und committet den Store.
        if let Err(storage_err) = self.collection.text_index.commit(self.tx_id).await {
            ledger.execute_rollback().await;
            return Err(ContextraError::Transaction(
                format!("Storage commit failed: {}", storage_err).into(),
            ));
        }
        ledger.push(CompensateLsmAction::new(
            self.collection.clone(),
            Arc::clone(&doc_ids),
            f_keys,
            r_keys,
        ));
        ledger.push(CompensateTextAction::new(
            self.collection.clone(),
            Arc::clone(&doc_ids),
        ));

        if let Err(index_err) = self.collection.index.commit(self.tx_id).await {
            ledger.execute_rollback().await;
            return Err(ContextraError::Transaction(
                format!("HNSW index commit failed: {}", index_err).into(),
            ));
        }
        let tenant_id = TenantId::try_new(1)?;
        ledger.push(CompensateHnswAction::new(
            self.collection.clone(),
            tenant_id,
            Arc::clone(&doc_ids),
        ));

        if let Err(graph_err) = self.collection.graph_index.commit(self.tx_id).await {
            ledger.execute_rollback().await;
            return Err(ContextraError::Transaction(
                format!("Graph index commit failed: {}", graph_err).into(),
            ));
        }
        ledger.push(CompensateGraphAction {
            collection: self.collection.clone(),
            doc_ids: Arc::clone(&doc_ids),
        });

        // Phase (e): Finalize
        self.committed.store(true, Ordering::Release);
        Ok(())
    }
}
