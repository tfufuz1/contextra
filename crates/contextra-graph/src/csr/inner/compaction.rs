//! Kompaktierung und physisches Entfernen von Kanten in `GraphInner`.
//!
//! # Zweck
//! Führt CSR-Arrays und Pending-Kanten zu neuen CSR-Arrays zusammen. Entfernen ist immer
//! physisch (`D-150`): Es gibt keine Tombstones, die Leser filtern müssten.

use contextra_types::{DocId, EntityId};

use super::super::types::{EdgePayload, InternalIndex};
use super::GraphInner;

impl GraphInner {
    // ANCHOR[contextra-graph:SRC-CSR-INNER-COMPACTION-001]
    pub(crate) fn get_or_create_index(&mut self, id: EntityId) -> InternalIndex {
        if let Some(&idx) = self.id_map.get(&id) {
            idx
        } else {
            let idx = self.reverse_map.len();
            self.id_map.insert(id, idx);
            self.reverse_map.push(id);
            self.out_weight_sums.push(0.0);
            idx
        }
    }

    #[inline]
    pub(crate) fn add_to_out_weight_sum(&mut self, node_idx: usize, weight: f32) {
        if weight > 0.0 {
            let num_nodes = self.reverse_map.len();
            if self.out_weight_sums.len() < num_nodes {
                self.out_weight_sums.resize(num_nodes, 0.0);
            }
            if let Some(sum) = self.out_weight_sums.get_mut(node_idx) {
                *sum += weight;
            }
        }
    }

    /// Alle Kanten eines Knotens (CSR und Pending) als `EdgePayload`.
    pub(crate) fn node_edges(&self, i: usize) -> Vec<EdgePayload> {
        let mut node_edges: Vec<EdgePayload> = self
            .csr_edges(i)
            .map(|(j, target, weight)| EdgePayload {
                target,
                weight,
                business_valid_from: self.business_valid_from_at(j),
                business_valid_to: self.business_valid_to_at(j),
                source_doc_id: self.source_doc_id_at(j),
            })
            .collect();
        if let Some(pending) = self.pending_edges.get(&i) {
            node_edges.extend(pending.iter().cloned());
        }
        node_edges
    }

    /// Baut die CSR-Arrays neu und behält nur Kanten, für die `keep(von, kante)` gilt.
    ///
    /// Liefert die Zahl der physisch entfernten Kanten. Danach gibt es keine Pending-Kanten
    /// mehr, und die Ausgangsgewichtssummen sind neu berechnet.
    pub(crate) fn retain_edges(&mut self, keep: impl Fn(usize, &EdgePayload) -> bool) -> usize {
        self.rebuild_edges(|i, edges| edges.retain(|edge| keep(i, edge)))
    }

    /// Baut die CSR-Arrays neu; `filter(von, kanten)` darf die Kanten eines Knotens kürzen.
    /// Die Kanten kommen in Einfügereihenfolge an (CSR, dann Pending), die neueste zuletzt.
    pub(crate) fn rebuild_edges(
        &mut self,
        mut filter: impl FnMut(usize, &mut Vec<EdgePayload>),
    ) -> usize {
        let num_nodes = self.reverse_map.len();
        let capacity = self.targets.len() + self.pending_edge_count;
        let mut offsets = Vec::with_capacity(num_nodes + 1);
        let mut targets = Vec::with_capacity(capacity);
        let mut weights = Vec::with_capacity(capacity);
        let mut business_froms = Vec::with_capacity(capacity);
        let mut business_tos = Vec::with_capacity(capacity);
        let mut sources = Vec::with_capacity(capacity);
        let mut removed = 0usize;
        offsets.push(0);

        for i in 0..num_nodes {
            let mut node_edges = self.node_edges(i);
            let before = node_edges.len();
            filter(i, &mut node_edges);
            removed += before - node_edges.len();
            node_edges.sort_by_key(|e| e.target);
            for edge in node_edges {
                targets.push(edge.target);
                weights.push(edge.weight);
                business_froms.push(edge.business_valid_from.unwrap_or(i64::MIN));
                business_tos.push(edge.business_valid_to.unwrap_or(i64::MIN));
                sources.push(edge.source_doc_id.unwrap_or(DocId::new(0)));
            }
            offsets.push(targets.len());
        }

        self.offsets = std::sync::Arc::new(offsets);
        self.targets = std::sync::Arc::new(targets);
        self.weights = std::sync::Arc::new(weights);
        self.business_valid_froms = std::sync::Arc::new(business_froms);
        self.business_valid_tos = std::sync::Arc::new(business_tos);
        self.source_doc_ids = std::sync::Arc::new(sources);
        self.pending_edges.clear();
        self.pending_edge_count = 0;
        self.is_dirty = false;
        self.recompute_out_weight_sums();
        if removed > 0 {
            self.rebuild_doc_to_edges();
        }
        removed
    }

    // ANCHOR[contextra-graph:SRC-CSR-INNER-COMPACTION-002]
    pub(crate) fn compact(&mut self) {
        let num_nodes = self.reverse_map.len();
        if self.pending_edges.is_empty() && self.offsets.len() == num_nodes + 1 {
            self.pending_edge_count = 0;
            self.is_dirty = false;
            return;
        }
        self.retain_edges(|_, _| true);
    }

    pub(crate) fn recompute_out_weight_sums(&mut self) {
        let num_nodes = self.reverse_map.len();
        self.out_weight_sums.resize(num_nodes, 0.0);
        for i in 0..num_nodes {
            let sum = if self.entity_at(i).is_none() {
                0.0
            } else {
                self.node_edges(i)
                    .iter()
                    .filter(|e| self.entity_at(e.target).is_some() && e.weight > 0.0)
                    .map(|e| e.weight)
                    .sum()
            };
            if let Some(slot) = self.out_weight_sums.get_mut(i) {
                *slot = sum;
            }
        }
    }

    /// Leitet `doc_to_edges` neu aus den CSR-Arrays ab (nach physischem Entfernen).
    fn rebuild_doc_to_edges(&mut self) {
        let mut map: ahash::AHashMap<DocId, ahash::AHashSet<(EntityId, EntityId)>> =
            ahash::AHashMap::new();
        for i in 0..self.reverse_map.len() {
            let Some(&from) = self.reverse_map.get(i) else {
                continue;
            };
            for (j, target, _) in self.csr_edges(i) {
                if let (Some(doc), Some(&to)) =
                    (self.source_doc_id_at(j), self.reverse_map.get(target))
                {
                    map.entry(doc).or_default().insert((from, to));
                }
            }
        }
        self.doc_to_edges = std::sync::Arc::new(map);
    }
}
