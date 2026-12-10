// ANCHOR[contextra-graph:SRC-PPR-SNAPSHOT-001]
//! Snapshot-Isolation und historische Abfragen für PPR-Berechnungen.
//!
//! # Zweck
//! Ermöglicht reproduzierbare PageRank-Berechnungen auf historischen Transaktionsständen.

use crate::csr::types::EdgePayload;
use crate::csr::visibility::is_edge_visible_bitemporal;
use crate::csr::GraphInner;
use crate::ppr::{compute_ppr_with_context, DeletedView, PprContext};
use contextra_types::{EntityId, PprConfig, TxId};

fn filter_node_visible_edges(inner: &GraphInner, i: usize, as_of_tx: TxId) -> Vec<EdgePayload> {
    let mut visible_edges = Vec::new();

    if i < inner.offsets.len() - 1 {
        let start = inner.offsets.get(i).copied().unwrap_or(0);
        let end = inner.offsets.get(i + 1).copied().unwrap_or(0);
        for edge_idx in start..end {
            if let Some(&target) = inner.targets.get(edge_idx) {
                if inner.tombstoned_edges.contains(&(i, target)) {
                    continue;
                }
                let tx_vf = inner.tx_valid_from_at(edge_idx);
                let tx_vt = inner.tx_valid_to_at(edge_idx);
                let biz_vf = inner.business_valid_from_at(edge_idx);
                let biz_vt = inner.business_valid_to_at(edge_idx);

                if is_edge_visible_bitemporal(tx_vf, tx_vt, as_of_tx, biz_vf, biz_vt, None) {
                    if let Some(&weight) = inner.weights.get(edge_idx) {
                        visible_edges.push(EdgePayload {
                            target,
                            weight,
                            tx_valid_from: tx_vf,
                            tx_valid_to: tx_vt,
                            business_valid_from: biz_vf,
                            business_valid_to: biz_vt,
                            source_doc_id: inner.source_doc_id_at(edge_idx),
                        });
                    }
                }
            }
        }
    }

    if let Some(pending) = inner.pending_edges.get(&i) {
        for edge in pending {
            let target = edge.target;
            if inner.tombstoned_edges.contains(&(i, target)) {
                continue;
            }
            if is_edge_visible_bitemporal(
                edge.tx_valid_from,
                edge.tx_valid_to,
                as_of_tx,
                edge.business_valid_from,
                edge.business_valid_to,
                None,
            ) {
                visible_edges.push(edge.clone());
            }
        }
    }

    visible_edges
}

pub(crate) fn compute_ppr_at(
    inner: &GraphInner,
    seed_nodes: &[EntityId],
    config: &PprConfig,
    deleted_nodes: &DeletedView,
    as_of_tx: TxId,
) -> Vec<(EntityId, f32)> {
    let num_nodes = inner.reverse_map.len();
    if num_nodes == 0 || seed_nodes.is_empty() {
        return Vec::new();
    }

    let mut snapshot = GraphInner::new();
    snapshot.id_map = inner.id_map.clone();
    snapshot.reverse_map = inner.reverse_map.clone();
    snapshot.entities = inner.entities.clone();
    snapshot.communities = inner.communities.clone();
    snapshot.communities_loaded = inner.communities_loaded;

    let mut pending_count = 0;

    for i in 0..num_nodes {
        let visible_edges = filter_node_visible_edges(inner, i, as_of_tx);
        if !visible_edges.is_empty() {
            pending_count += visible_edges.len();
            for edge in visible_edges {
                snapshot.pending_edges.push_edge(i, edge);
            }
        }
    }

    snapshot.pending_edge_count = pending_count;

    snapshot.compact();

    let mut ctx = PprContext::new();
    compute_ppr_with_context(&snapshot, seed_nodes, config, deleted_nodes, &mut ctx)
}
