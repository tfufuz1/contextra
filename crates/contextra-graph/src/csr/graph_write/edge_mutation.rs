//! Kantenmutationen, Re-Inserts und Kantengewicht-Modifikationen im CSR-Graphen.
//!
//! # Zweck
//! Führt Kantenaktualisierungen durch und pflegt Adjazenzvektoren sowie Inverted Lists.

use super::super::types::EdgePayload;
use super::CsrGraph;
use contextra_types::{ContextraError, DocId, EntityId, Result, TxId};
use std::sync::Arc;

impl CsrGraph {
    /// Fügt eine Kante direkt (ohne Transaktion, ohne Persistenz) ein und veröffentlicht sofort.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn insert_edge_full(
        &self,
        from: EntityId,
        to: EntityId,
        weight: f32,
        tx_valid_from: Option<TxId>,
        tx_valid_to: Option<TxId>,
        business_valid_from: Option<i64>,
        business_valid_to: Option<i64>,
        source_doc_id: Option<DocId>,
    ) -> Result<()> {
        if !weight.is_finite() || weight < 0.0 {
            return Err(ContextraError::InvalidInput(
                format!("Invalid edge weight {weight}: weight must be finite and non-negative")
                    .into(),
            ));
        }

        let needs_compact = {
            let mut inner = self.inner_write();
            let from_idx = inner.get_or_create_index(from);
            let to_idx = inner.get_or_create_index(to);
            if let Some(doc_id) = source_doc_id {
                Arc::make_mut(&mut inner.doc_to_edges)
                    .entry(doc_id)
                    .or_default()
                    .insert((from, to));
            }
            inner.pending_edges.push_edge(
                from_idx,
                EdgePayload {
                    target: to_idx,
                    weight,
                    tx_valid_from,
                    tx_valid_to,
                    business_valid_from,
                    business_valid_to,
                    source_doc_id,
                },
            );
            inner.pending_edge_count += 1;
            inner.is_dirty = true;
            inner.add_to_out_weight_sum(from_idx, weight);
            let needs_compact = inner.pending_edge_count >= self.config.rebuild_threshold;
            inner.publish();
            needs_compact
        };

        if needs_compact {
            self.compact_within_budget();
        }

        Ok(())
    }

    pub fn insert_edge_direct(&self, from: EntityId, to: EntityId, weight: f32) -> Result<()> {
        self.insert_edge_full(from, to, weight, None, None, None, None, None)
    }

    pub fn insert_edge_direct_with_validity(
        &self,
        from: EntityId,
        to: EntityId,
        weight: f32,
        tx_valid_from: Option<TxId>,
        tx_valid_to: Option<TxId>,
    ) -> Result<()> {
        self.insert_edge_full(
            from,
            to,
            weight,
            tx_valid_from,
            tx_valid_to,
            None,
            None,
            None,
        )
    }

    #[allow(clippy::too_many_arguments)]
    pub fn insert_edge_direct_with_bitemporal_validity(
        &self,
        from: EntityId,
        to: EntityId,
        weight: f32,
        tx_valid_from: Option<TxId>,
        tx_valid_to: Option<TxId>,
        business_valid_from: Option<i64>,
        business_valid_to: Option<i64>,
        source_doc_id: Option<DocId>,
    ) -> Result<()> {
        self.insert_edge_full(
            from,
            to,
            weight,
            tx_valid_from,
            tx_valid_to,
            business_valid_from,
            business_valid_to,
            source_doc_id,
        )
    }

    #[allow(clippy::too_many_arguments)]
    // ANCHOR[contextra-graph:SRC-CSR-GRAPH-WRITE-EDGE-MUTATION-001]
    pub fn load_edge_direct(
        &self,
        from: EntityId,
        to: EntityId,
        weight: f32,
        tx_valid_from: Option<TxId>,
        tx_valid_to: Option<TxId>,
        business_valid_from: Option<i64>,
        business_valid_to: Option<i64>,
        source_doc_id: Option<DocId>,
    ) -> Result<()> {
        if !weight.is_finite() || weight < 0.0 {
            return Err(ContextraError::InvalidInput(
                format!("Invalid edge weight {weight}: weight must be finite and non-negative")
                    .into(),
            ));
        }
        let mut inner = self.inner_write();
        let from_idx = inner.get_or_create_index(from);
        let to_idx = inner.get_or_create_index(to);
        if let Some(doc_id) = source_doc_id {
            Arc::make_mut(&mut inner.doc_to_edges)
                .entry(doc_id)
                .or_default()
                .insert((from, to));
        }
        inner.pending_edges.push_edge(
            from_idx,
            EdgePayload {
                target: to_idx,
                weight,
                tx_valid_from,
                tx_valid_to,
                business_valid_from,
                business_valid_to,
                source_doc_id,
            },
        );
        inner.pending_edge_count += 1;
        inner.is_dirty = true;
        inner.add_to_out_weight_sum(from_idx, weight);
        inner.publish();
        Ok(())
    }
}
