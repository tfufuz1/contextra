// ANCHOR[contextra-graph:SRC-CSR-GRAPH-INDEX-MOD-001]
//! Implementierung des lesenden, synchronen `GraphIndex`-Ports (`I-GRA-4`).
//!
//! Schreiben (`mutations`) und Traversierung (`traversal`) sind inhärente Methoden von `CsrGraph`.

pub mod mutations;
pub mod traversal;

use contextra_ports::{GraphIndex, GraphIndexStats};
use contextra_types::{ContextraError, Entity, EntityId, PprConfig, Result, TxId};

use super::graph_write::CsrGraph;
use super::inner::GraphInner;
use super::types::MAX_TRAVERSAL_HOPS;
use super::visibility::is_suspicious_tx_id;

pub(crate) fn collect_entity_incident_edges(
    inner: &GraphInner,
    idx: usize,
) -> (Vec<EntityId>, Vec<EntityId>) {
    let mut outgoing = Vec::new();
    let mut incoming = Vec::new();

    for (_, t_idx, _) in inner.csr_edges(idx) {
        if !inner.tombstoned_edges.contains(&(idx, t_idx)) {
            if let Some(&t_id) = inner.reverse_map.get(t_idx) {
                outgoing.push(t_id);
            }
        }
    }
    if let Some(pending) = inner.pending_edges.get(&idx) {
        for edge in pending {
            if !inner.tombstoned_edges.contains(&(idx, edge.target)) {
                if let Some(&t_id) = inner.reverse_map.get(edge.target) {
                    outgoing.push(t_id);
                }
            }
        }
    }

    let num_nodes = inner.reverse_map.len();
    for node_idx in 0..num_nodes {
        let source_id = match inner.reverse_map.get(node_idx) {
            Some(&id) => id,
            None => continue,
        };

        for (_, t_idx, _) in inner.csr_edges(node_idx) {
            if t_idx == idx && !inner.tombstoned_edges.contains(&(node_idx, idx)) {
                incoming.push(source_id);
            }
        }
        if let Some(pending) = inner.pending_edges.get(&node_idx) {
            for edge in pending {
                if edge.target == idx && !inner.tombstoned_edges.contains(&(node_idx, idx)) {
                    incoming.push(source_id);
                }
            }
        }
    }

    (outgoing, incoming)
}

pub(crate) fn validate_traversal_params(max_hops: usize) -> Result<()> {
    if max_hops > 100 {
        return Err(ContextraError::InvalidInput(
            format!("max_hops {max_hops} exceeds upper safety limit of 100").into(),
        ));
    }
    if max_hops > MAX_TRAVERSAL_HOPS as usize {
        tracing::warn!(
            requested_max_hops = max_hops,
            effective_max_hops = MAX_TRAVERSAL_HOPS,
            "traversal requested max_hops ({max_hops}) exceeds internal cap MAX_TRAVERSAL_HOPS ({MAX_TRAVERSAL_HOPS}); capping depth"
        );
    }
    Ok(())
}

impl Default for CsrGraph {
    fn default() -> Self {
        Self::new()
    }
}

impl GraphIndex for CsrGraph {
    fn traverse_at(
        &self,
        start_node: EntityId,
        max_hops: usize,
        seq_no: u64,
    ) -> Result<Vec<(EntityId, f32)>> {
        self.traverse_bitemporal(start_node, max_hops, TxId::new(seq_no), None)
    }

    fn personalized_page_rank_at(
        &self,
        seed_nodes: &[EntityId],
        config: &PprConfig,
        seq_no: u64,
    ) -> Result<Vec<(EntityId, f32)>> {
        let as_of_tx = TxId::new(seq_no);
        if is_suspicious_tx_id(as_of_tx) {
            tracing::warn!(
                tx_id = seq_no,
                hint = if as_of_tx == TxId::INVALID { "Sentinel TxId(0)" } else { "Wall-Clock-ns-Bereich" },
                "AGT-GRAPH-001: Verdächtiger oder unallozierter seq_no in personalized_page_rank_at"
            );
        }
        let deleted_view = self.deleted_view();
        self.compact_within_budget();
        let inner = self.inner_read();
        Ok(crate::ppr::snapshot::compute_ppr_at(
            &inner,
            seed_nodes,
            config,
            &deleted_view,
            as_of_tx,
        ))
    }

    fn stats(&self) -> Result<GraphIndexStats> {
        let inner = self.inner_read();
        let num_entities = inner
            .entities
            .iter()
            .filter(|e| e.id != EntityId::new(0))
            .count();
        let num_edges = inner.targets.len()
            + inner.pending_edge_count
            + inner.staged_edges.values().map(|v| v.len()).sum::<usize>();

        let mem = (inner.reverse_map.len() * std::mem::size_of::<EntityId>())
            + (inner.entities.len() * std::mem::size_of::<Entity>())
            + (inner.offsets.len() * std::mem::size_of::<usize>())
            + (inner.targets.len() * std::mem::size_of::<usize>())
            + (inner.weights.len() * std::mem::size_of::<f32>());

        Ok(GraphIndexStats {
            num_entities,
            num_edges,
            memory_usage_bytes: mem,
        })
    }
}
