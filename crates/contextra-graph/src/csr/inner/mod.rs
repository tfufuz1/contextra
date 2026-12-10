//! Kern-Datenstrukturen des inneren CSR-Graphzustands (`GraphInner`).
//!
//! # Zweck
//! Hält Knoten-, Offset- und Kanten-Arrays flach im RAM für optimale CPU-Cache-Ausnutzung.

pub mod compaction;
pub mod cow;
pub mod cow_map;
pub mod estimate;

use ahash::{AHashMap as HashMap, AHashSet as HashSet};
use arc_swap::ArcSwap;
use std::sync::Arc;

use contextra_types::{DocId, Entity, EntityId, TxId};

use super::types::{InternalIndex, StagedEdgePayload};

pub use cow::{CowIdMap, CowPendingEdges, CowVec};
pub use cow_map::{CowSetMap, CowShardMap};
pub use estimate::MemoryEstimate;

#[derive(Clone)]
// ANCHOR[contextra-graph:SRC-CSR-INNER-MOD-001]
pub struct GraphInner {
    pub(crate) id_map: CowIdMap,
    pub(crate) reverse_map: CowVec<EntityId>,
    pub(crate) entities: CowVec<Entity>,
    pub(crate) communities: Arc<HashMap<EntityId, u64>>,
    pub(crate) communities_loaded: bool,

    pub(crate) offsets: Arc<Vec<usize>>,
    pub(crate) targets: Arc<Vec<InternalIndex>>,
    pub(crate) weights: Arc<Vec<f32>>,
    pub(crate) tx_valid_froms: Arc<Vec<TxId>>,
    pub(crate) tx_valid_tos: Arc<Vec<TxId>>,
    pub(crate) business_valid_froms: Arc<Vec<i64>>,
    pub(crate) business_valid_tos: Arc<Vec<i64>>,
    pub(crate) source_doc_ids: Arc<Vec<DocId>>,
    pub(crate) out_weight_sums: CowVec<f32>,

    pub(crate) doc_to_edges: Arc<ahash::AHashMap<DocId, HashSet<(EntityId, EntityId)>>>,

    pub(crate) staged_entities: Arc<ahash::AHashMap<(TxId, EntityId), Entity>>,
    pub(crate) staged_edges: Arc<ahash::AHashMap<(TxId, EntityId), Vec<StagedEdgePayload>>>,
    pub(crate) staged_removals: Arc<ahash::AHashMap<TxId, Vec<(EntityId, EntityId)>>>,
    pub(crate) pending_edges: CowPendingEdges,
    pub(crate) tombstoned_edges: Arc<HashSet<(InternalIndex, InternalIndex)>>,
    pub(crate) pending_edge_count: usize,
    pub(crate) is_dirty: bool,

    pub(crate) hyperedges:
        CowShardMap<crate::hyperedge::HyperEdgeId, Arc<crate::hyperedge::HyperEdge>>,
    pub(crate) doc_to_hyperedges: CowSetMap<DocId, crate::hyperedge::HyperEdgeId>,
    pub(crate) hyperedge_index: CowSetMap<EntityId, crate::hyperedge::HyperEdgeId>,
    pub(crate) child_to_parents:
        CowSetMap<crate::hyperedge::HyperEdgeId, crate::hyperedge::HyperEdgeId>,
}

#[inline]
pub(crate) fn sentinel_entity() -> Entity {
    Entity::new(EntityId::new(0), "", "")
}

impl Default for GraphInner {
    fn default() -> Self {
        Self::new()
    }
}

impl GraphInner {
    // ANCHOR[contextra-graph:SRC-CSR-INNER-MOD-002]
    pub fn new() -> Self {
        Self {
            id_map: CowIdMap::new(),
            reverse_map: CowVec::new(),
            entities: CowVec::new(),
            communities: Arc::new(HashMap::new()),
            communities_loaded: false,
            offsets: Arc::new(vec![0]),
            targets: Arc::new(Vec::new()),
            weights: Arc::new(Vec::new()),
            tx_valid_froms: Arc::new(Vec::new()),
            tx_valid_tos: Arc::new(Vec::new()),
            business_valid_froms: Arc::new(Vec::new()),
            business_valid_tos: Arc::new(Vec::new()),
            source_doc_ids: Arc::new(Vec::new()),
            out_weight_sums: CowVec::new(),
            doc_to_edges: Arc::new(ahash::AHashMap::new()),
            staged_entities: Arc::new(ahash::AHashMap::default()),
            staged_edges: Arc::new(ahash::AHashMap::default()),
            staged_removals: Arc::new(ahash::AHashMap::default()),
            pending_edges: CowPendingEdges::new(),
            tombstoned_edges: Arc::new(HashSet::new()),
            pending_edge_count: 0,
            is_dirty: false,
            hyperedges: CowShardMap::new(),
            doc_to_hyperedges: CowSetMap::new(),
            hyperedge_index: CowSetMap::new(),
            child_to_parents: CowSetMap::new(),
        }
    }

    /// Nimmt `edge` in `hyperedges` und die drei Sekundärindizes auf (O(Delta)).
    pub(crate) fn index_hyperedge(&mut self, edge: Arc<crate::hyperedge::HyperEdge>) {
        let id = edge.id;
        if let Some(doc_id) = edge.source_doc_id {
            self.doc_to_hyperedges.insert_member(doc_id, id);
        }
        for participant in edge.participants.iter() {
            self.hyperedge_index.insert_member(participant.entity, id);
        }
        for &child_id in edge.child_edge_ids.iter() {
            self.child_to_parents.insert_member(child_id, id);
        }
        self.hyperedges.insert(id, edge);
    }

    /// Entfernt `edge` aus den drei Sekundärindizes; `hyperedges` bleibt unberührt.
    pub(crate) fn unindex_hyperedge(&mut self, edge: &crate::hyperedge::HyperEdge) {
        let id = edge.id;
        if let Some(doc_id) = edge.source_doc_id {
            self.doc_to_hyperedges.remove_member(&doc_id, &id);
        }
        for participant in edge.participants.iter() {
            self.hyperedge_index.remove_member(&participant.entity, &id);
        }
        for child_id in edge.child_edge_ids.iter() {
            self.child_to_parents.remove_member(child_id, &id);
        }
    }

    /// Kompaktierte CSR-Kanten eines Knotens als `(edge_idx, target, weight)`.
    ///
    /// Leer fuer Knoten ohne CSR-Zeile (noch nicht kompaktiert) und bei inkonsistenten Offsets.
    #[inline]
    pub(crate) fn csr_edges(
        &self,
        node_idx: usize,
    ) -> impl Iterator<Item = (usize, InternalIndex, f32)> + '_ {
        let range = match (self.offsets.get(node_idx), self.offsets.get(node_idx + 1)) {
            (Some(&start), Some(&end)) => start..end,
            _ => 0..0,
        };
        let targets = self.targets.get(range.clone()).unwrap_or_default();
        let weights = self.weights.get(range.clone()).unwrap_or_default();
        range
            .zip(targets.iter().zip(weights))
            .map(|(edge_idx, (&target, &weight))| (edge_idx, target, weight))
    }

    #[inline]
    pub(crate) fn entity_at(&self, idx: usize) -> Option<&Entity> {
        self.entities.get(idx).filter(|e| e.id != EntityId::new(0))
    }

    #[inline]
    pub(crate) fn tx_valid_from_at(&self, idx: usize) -> Option<TxId> {
        self.tx_valid_froms
            .get(idx)
            .copied()
            .filter(|&tx| tx != TxId::INVALID)
    }

    #[inline]
    pub(crate) fn tx_valid_to_at(&self, idx: usize) -> Option<TxId> {
        self.tx_valid_tos
            .get(idx)
            .copied()
            .filter(|&tx| tx != TxId::INVALID)
    }

    #[inline]
    pub(crate) fn business_valid_from_at(&self, idx: usize) -> Option<i64> {
        self.business_valid_froms
            .get(idx)
            .copied()
            .filter(|&ts| ts != i64::MIN)
    }

    #[inline]
    pub(crate) fn business_valid_to_at(&self, idx: usize) -> Option<i64> {
        self.business_valid_tos
            .get(idx)
            .copied()
            .filter(|&ts| ts != i64::MIN)
    }

    #[inline]
    pub(crate) fn source_doc_id_at(&self, idx: usize) -> Option<DocId> {
        self.source_doc_ids
            .get(idx)
            .copied()
            .filter(|d| d.inner() != 0)
    }
}

pub(crate) struct InnerWriteGuard<'a> {
    pub(crate) guard: parking_lot::MutexGuard<'a, GraphInner>,
    pub(crate) arc_swap: &'a ArcSwap<GraphInner>,
    pub(crate) changed: bool,
}

impl<'a> std::ops::Deref for InnerWriteGuard<'a> {
    type Target = GraphInner;
    fn deref(&self) -> &Self::Target {
        &self.guard
    }
}

impl<'a> std::ops::DerefMut for InnerWriteGuard<'a> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        self.changed = true;
        &mut self.guard
    }
}

impl<'a> Drop for InnerWriteGuard<'a> {
    fn drop(&mut self) {
        if self.changed {
            self.arc_swap.store(Arc::new((*self.guard).clone()));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::csr::graph_write::CsrGraph;

    #[test]
    fn read_only_write_guard_does_not_publish_a_snapshot() {
        let graph = CsrGraph::new();
        let before = graph.inner_read();

        drop(graph.inner_write());

        let after = graph.inner_read();
        assert!(Arc::ptr_eq(&before, &after));
    }

    #[test]
    fn mutable_write_guard_publishes_a_new_snapshot() {
        let graph = CsrGraph::new();
        let before = graph.inner_read();

        {
            let mut guard = graph.inner_write();
            guard.is_dirty = true;
        }

        let after = graph.inner_read();
        assert!(!Arc::ptr_eq(&before, &after));
        assert!(!before.is_dirty);
        assert!(after.is_dirty);
    }
}
