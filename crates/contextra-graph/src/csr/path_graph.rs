// ANCHOR[contextra-graph:SRC-CSR-PATH-GRAPH-001]
//! Implementierung des `PathGraph`-Traits für den CSR-Graphen.
//!
//! # Zweck
//! Stellt standardisierte Nachbarschafts-Iteratoren für die Path-RAG-Engine bereit.

use std::sync::Arc;

use contextra_types::EntityId;

use super::graph_write::CsrGraph;

impl crate::path_rag::PathGraph for CsrGraph {
    fn neighbors_with_weights(&self, node: EntityId) -> Vec<(EntityId, f32)> {
        let inner = self.inner_read();
        let node_idx = match inner.id_map.get(&node) {
            Some(&idx) => idx,
            None => return Vec::new(),
        };
        if inner.entity_at(node_idx).is_none() {
            return Vec::new();
        }

        let mut result = Vec::new();
        let mut seen = std::collections::HashSet::new();

        for (_, neighbor_idx, weight) in inner.csr_edges(node_idx) {
            if !inner.tombstoned_edges.contains(&(node_idx, neighbor_idx))
                && inner.entity_at(neighbor_idx).is_some()
            {
                if let Some(&id) = inner.reverse_map.get(neighbor_idx) {
                    if seen.insert(id) {
                        result.push((id, weight));
                    }
                }
            }
        }

        if let Some(pending) = inner.pending_edges.get(&node_idx) {
            for edge in pending {
                let neighbor_idx = edge.target;
                if !inner.tombstoned_edges.contains(&(node_idx, neighbor_idx))
                    && inner.entity_at(neighbor_idx).is_some()
                {
                    if let Some(&id) = inner.reverse_map.get(neighbor_idx) {
                        if seen.insert(id) {
                            result.push((id, edge.weight));
                        }
                    }
                }
            }
        }

        result
    }

    fn predecessors_with_weights(&self, node: EntityId) -> Vec<(EntityId, f32)> {
        let inner = self.inner_read();
        let target_idx = match inner.id_map.get(&node) {
            Some(&idx) => idx,
            None => return Vec::new(),
        };
        if inner.entity_at(target_idx).is_none() {
            return Vec::new();
        }

        let mut result = Vec::new();
        let mut seen = std::collections::HashSet::new();
        let num_nodes = inner.reverse_map.len();

        for u_idx in 0..num_nodes {
            if inner.entity_at(u_idx).is_none() {
                continue;
            }
            let u_id = match inner.reverse_map.get(u_idx) {
                Some(&id) => id,
                None => continue,
            };

            for (_, neighbor_idx, weight) in inner.csr_edges(u_idx) {
                if neighbor_idx == target_idx
                    && !inner.tombstoned_edges.contains(&(u_idx, target_idx))
                    && seen.insert(u_id)
                {
                    result.push((u_id, weight));
                }
            }

            if let Some(pending) = inner.pending_edges.get(&u_idx) {
                for edge in pending {
                    if edge.target == target_idx
                        && !inner.tombstoned_edges.contains(&(u_idx, target_idx))
                        && seen.insert(u_id)
                    {
                        result.push((u_id, edge.weight));
                    }
                }
            }
        }

        result
    }

    fn hyperedges_for_entity(&self, node: EntityId) -> Vec<crate::hyperedge::HyperEdgeId> {
        self.hyperedges_for_entity(node)
    }

    fn get_hyperedge(
        &self,
        id: crate::hyperedge::HyperEdgeId,
    ) -> Option<Arc<crate::hyperedge::HyperEdge>> {
        self.get_hyperedge(id)
    }
}

impl crate::path_rag::PathGraph for &CsrGraph {
    fn neighbors_with_weights(&self, node: EntityId) -> Vec<(EntityId, f32)> {
        (*self).neighbors_with_weights(node)
    }
    fn predecessors_with_weights(&self, node: EntityId) -> Vec<(EntityId, f32)> {
        (*self).predecessors_with_weights(node)
    }
    fn hyperedges_for_entity(&self, node: EntityId) -> Vec<crate::hyperedge::HyperEdgeId> {
        (*self).hyperedges_for_entity(node)
    }
    fn get_hyperedge(
        &self,
        id: crate::hyperedge::HyperEdgeId,
    ) -> Option<Arc<crate::hyperedge::HyperEdge>> {
        (*self).get_hyperedge(id)
    }
}

impl crate::path_rag::PathGraph for Arc<CsrGraph> {
    fn neighbors_with_weights(&self, node: EntityId) -> Vec<(EntityId, f32)> {
        self.as_ref().neighbors_with_weights(node)
    }
    fn predecessors_with_weights(&self, node: EntityId) -> Vec<(EntityId, f32)> {
        self.as_ref().predecessors_with_weights(node)
    }
    fn hyperedges_for_entity(&self, node: EntityId) -> Vec<crate::hyperedge::HyperEdgeId> {
        self.as_ref().hyperedges_for_entity(node)
    }
    fn get_hyperedge(
        &self,
        id: crate::hyperedge::HyperEdgeId,
    ) -> Option<Arc<crate::hyperedge::HyperEdge>> {
        self.as_ref().get_hyperedge(id)
    }
}
