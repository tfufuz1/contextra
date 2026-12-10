// ANCHOR[contextra-graph:SRC-PPR-SNAPSHOT-001]
//! PPR auf der im Abfrageumfang sichtbaren Teilmenge des Graphen.
//!
//! # Zweck
//! Filtert Kanten nach Herkunft (`SourceScope`, `D-150`), bevor PageRank läuft. So zählt
//! eine Kante aus einem nicht erlaubten Dokument (z. B. einer abgelösten Version, `E-53`)
//! auch nicht im Graph-Signal.

use crate::csr::visibility::is_edge_visible;
use crate::csr::GraphInner;
use crate::ppr::{compute_ppr_with_context, DeletedView, PprContext};
use contextra_ports::SourceScope;
use contextra_types::{EntityId, PprConfig};

pub(crate) fn compute_ppr_at(
    inner: &GraphInner,
    seed_nodes: &[EntityId],
    config: &PprConfig,
    deleted_nodes: &DeletedView,
    scope: &dyn SourceScope,
) -> Vec<(EntityId, f32)> {
    let num_nodes = inner.reverse_map.len();
    if num_nodes == 0 || seed_nodes.is_empty() {
        return Vec::new();
    }

    let mut snapshot = GraphInner::new();
    snapshot.id_map = inner.id_map.clone();
    snapshot.reverse_map = inner.reverse_map.clone();
    snapshot.entities = inner.entities.clone();

    let mut pending_count = 0;

    for i in 0..num_nodes {
        for edge in inner.node_edges(i) {
            if is_edge_visible(&edge, scope, None) {
                pending_count += 1;
                snapshot.pending_edges.push_edge(i, edge);
            }
        }
    }

    snapshot.pending_edge_count = pending_count;

    snapshot.compact();

    let mut ctx = PprContext::new();
    compute_ppr_with_context(&snapshot, seed_nodes, config, deleted_nodes, &mut ctx)
}
