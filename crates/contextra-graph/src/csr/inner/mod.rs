//! Kern-Datenstrukturen des inneren CSR-Graphzustands (`GraphInner`).
//!
//! # Zweck
//! Hält Knoten-, Offset- und Kanten-Arrays flach im RAM für optimale CPU-Cache-Ausnutzung.
//! Der Snapshot enthält nur übernommene Änderungen: kein Staging, keine Tombstones, keine
//! Transaktionsfenster (`D-150`, `GX-2`, `GX-3`).

pub mod compaction;
pub mod cow;
pub mod estimate;

use ahash::AHashSet as HashSet;
use std::sync::Arc;

use contextra_types::{DocId, Entity, EntityId};

use super::types::InternalIndex;

pub use cow::{CowIdMap, CowPendingEdges, CowVec};
pub use estimate::MemoryEstimate;

#[derive(Clone)]
// ANCHOR[contextra-graph:SRC-CSR-INNER-MOD-001]
pub struct GraphInner {
    pub(crate) id_map: CowIdMap,
    pub(crate) reverse_map: CowVec<EntityId>,
    pub(crate) entities: CowVec<Entity>,

    pub(crate) offsets: Arc<Vec<usize>>,
    pub(crate) targets: Arc<Vec<InternalIndex>>,
    pub(crate) weights: Arc<Vec<f32>>,
    pub(crate) business_valid_froms: Arc<Vec<i64>>,
    pub(crate) business_valid_tos: Arc<Vec<i64>>,
    pub(crate) source_doc_ids: Arc<Vec<DocId>>,
    pub(crate) out_weight_sums: CowVec<f32>,

    pub(crate) doc_to_edges: Arc<ahash::AHashMap<DocId, HashSet<(EntityId, EntityId)>>>,

    pub(crate) pending_edges: CowPendingEdges,
    pub(crate) pending_edge_count: usize,
    pub(crate) is_dirty: bool,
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
            offsets: Arc::new(vec![0]),
            targets: Arc::new(Vec::new()),
            weights: Arc::new(Vec::new()),
            business_valid_froms: Arc::new(Vec::new()),
            business_valid_tos: Arc::new(Vec::new()),
            source_doc_ids: Arc::new(Vec::new()),
            out_weight_sums: CowVec::new(),
            doc_to_edges: Arc::new(ahash::AHashMap::new()),
            pending_edges: CowPendingEdges::new(),
            pending_edge_count: 0,
            is_dirty: false,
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

    /// Vergisst die Entität: Ohne `id_map`-Eintrag gilt sie als entfernt
    /// (`is_entity_deleted`); ein späteres Wiederanlegen erhält einen neuen Index. Die Kanten
    /// des Index entfernt der Aufrufer. Liefert den alten Index, falls die Entität bekannt war.
    pub(crate) fn forget_entity(&mut self, entity: EntityId) -> Option<InternalIndex> {
        let idx = self.id_map.remove(&entity)?;
        if let Some(slot) = self.entities.get_mut(idx) {
            *slot = sentinel_entity();
        }
        self.is_dirty = true;
        Some(idx)
    }

    /// Gibt es schon eine Kante mit der Identität `(from, to, source)` (§5.3, `GX-12`)?
    pub(crate) fn has_edge_identity(
        &self,
        from: InternalIndex,
        to: InternalIndex,
        source: Option<DocId>,
    ) -> bool {
        self.csr_edges(from)
            .any(|(j, target, _)| target == to && self.source_doc_id_at(j) == source)
            || self.pending_edges.get(&from).is_some_and(|p| {
                p.iter()
                    .any(|e| e.target == to && e.source_doc_id == source)
            })
    }

    #[inline]
    pub(crate) fn entity_at(&self, idx: usize) -> Option<&Entity> {
        self.entities.get(idx).filter(|e| e.id != EntityId::new(0))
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

/// Schreib-Batch: hält den Schreiber-Lock und arbeitet auf einer Copy-on-Write-Kopie.
pub(crate) struct InnerWriteGuard<'a> {
    pub(crate) writer: parking_lot::MutexGuard<'a, Arc<GraphInner>>,
    pub(crate) work: GraphInner,
    pub(crate) published: &'a parking_lot::RwLock<Arc<GraphInner>>,
}

impl InnerWriteGuard<'_> {
    /// Veröffentlicht den Batch: erst Schreiberzustand, dann Snapshot (Reihenfolge
    /// `writer` → `published`). Der Schreib-Lock auf `published` hält nur den Zeigertausch.
    pub(crate) fn publish(mut self) {
        let snapshot = Arc::new(std::mem::take(&mut self.work));
        *self.writer = Arc::clone(&snapshot);
        *self.published.write() = snapshot;
    }
}

impl std::ops::Deref for InnerWriteGuard<'_> {
    type Target = GraphInner;
    fn deref(&self) -> &Self::Target {
        &self.work
    }
}

impl std::ops::DerefMut for InnerWriteGuard<'_> {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.work
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::csr::graph_write::CsrGraph;

    #[test]
    fn verworfener_batch_veroeffentlicht_nichts() {
        let graph = CsrGraph::new();
        let before = graph.inner_read();

        {
            let mut guard = graph.inner_write();
            guard.is_dirty = true;
        }

        assert!(Arc::ptr_eq(&before, &graph.inner_read()));
    }

    #[test]
    fn publish_veroeffentlicht_einen_neuen_snapshot() {
        let graph = CsrGraph::new();
        let before = graph.inner_read();

        let mut guard = graph.inner_write();
        guard.is_dirty = true;
        guard.publish();

        let after = graph.inner_read();
        assert!(!Arc::ptr_eq(&before, &after));
        assert!(!before.is_dirty);
        assert!(after.is_dirty);
    }
}
