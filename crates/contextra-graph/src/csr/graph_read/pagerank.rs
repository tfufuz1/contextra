// ANCHOR[contextra-graph:SRC-CSR-GRAPH-READ-PAGERANK-001]
//! PageRank-Berechnungsroutinen auf dem inneren CSR-Graphzustand.
//!
//! # Zweck
//! Führt personalisierte PageRank-Analysen für Graph-Traversal-Signale durch.

use super::super::graph_write::CsrGraph;
use ahash::{AHashMap as HashMap, AHashSet as HashSet};
use contextra_types::EntityId;

impl CsrGraph {
    pub fn pagerank(
        &self,
        damping_factor: f32,
        max_iterations: usize,
        tolerance: f32,
    ) -> HashMap<EntityId, f32> {
        self.compact_within_budget();
        let inner = self.inner_read();
        let n = inner.reverse_map.len();
        if n == 0 {
            return HashMap::new();
        }

        let mut ranks = vec![1.0 / (n as f32); n];
        let d = damping_factor;

        let mut out_degree = vec![0usize; n];
        for (i, deg) in out_degree.iter_mut().enumerate().take(n) {
            if i < inner.offsets.len() - 1 {
                let s = inner.offsets.get(i).copied().unwrap_or(0);
                let e = inner.offsets.get(i + 1).copied().unwrap_or(0);
                *deg = e.saturating_sub(s);
            }
        }

        for _iter in 0..max_iterations {
            let mut next_ranks = vec![(1.0 - d) / (n as f32); n];

            let dangling_sum: f32 = (0..n)
                .filter(|&i| out_degree.get(i).copied() == Some(0))
                .filter_map(|i| ranks.get(i).copied())
                .sum();
            let dangling_contrib = d * dangling_sum / (n as f32);
            for r in &mut next_ranks {
                *r += dangling_contrib;
            }

            for i in 0..n {
                let deg = out_degree.get(i).copied().unwrap_or(0);
                if deg > 0 {
                    let r_i = ranks.get(i).copied().unwrap_or(0.0);
                    let share = d * r_i / (deg as f32);
                    let start = inner.offsets.get(i).copied().unwrap_or(0);
                    let end = inner.offsets.get(i + 1).copied().unwrap_or(0);
                    for edge_idx in start..end {
                        if let Some(&target) = inner.targets.get(edge_idx) {
                            if let Some(slot) = next_ranks.get_mut(target) {
                                *slot += share;
                            }
                        }
                    }
                }
            }

            let diff: f32 = ranks
                .iter()
                .zip(next_ranks.iter())
                .map(|(a, b)| (a - b).abs())
                .sum();

            ranks = next_ranks;

            if diff < tolerance {
                break;
            }
        }

        let mut result = HashMap::new();
        for (idx, &rank) in ranks.iter().enumerate() {
            if inner.entity_at(idx).is_some() {
                if let Some(&id) = inner.reverse_map.get(idx) {
                    result.insert(id, rank);
                }
            }
        }
        result
    }

    /// Indizes gelöschter Knoten: `id_map` zeigt für ihre Kennung nicht mehr auf sie.
    ///
    /// Reine RAM-Sicht (`I-GRA-4`); Platzhalter-Knoten aus Kanten ohne Entität gelten
    /// nicht als gelöscht.
    pub(crate) fn deleted_view(&self) -> crate::DeletedView {
        let inner = self.inner_read();
        let geloescht: HashSet<usize> = inner
            .reverse_map
            .iter()
            .enumerate()
            .filter(|(idx, id)| inner.id_map.get(id) != Some(idx))
            .map(|(idx, _)| idx)
            .collect();
        crate::DeletedView::from_nodes(geloescht)
    }

    /// Personalized PageRank auf dem aktuellen Snapshot mit wiederverwendbarem Arbeitsspeicher.
    pub fn personalized_page_rank_with_context(
        &self,
        seed_nodes: &[EntityId],
        config: &contextra_types::PprConfig,
        ctx: &mut crate::PprContext,
    ) -> Vec<(EntityId, f32)> {
        let deleted_view = self.deleted_view();
        self.compact_within_budget();
        let inner = self.inner_read();
        crate::ppr::compute_ppr_with_context(&inner, seed_nodes, config, &deleted_view, ctx)
    }

    /// Personalized PageRank auf dem aktuellen Snapshot.
    pub fn personalized_page_rank(
        &self,
        seed_nodes: &[EntityId],
        config: &contextra_types::PprConfig,
    ) -> Vec<(EntityId, f32)> {
        let deleted_view = self.deleted_view();
        self.compact_within_budget();
        let inner = self.inner_read();
        crate::ppr::compute_ppr(&inner, seed_nodes, config, &deleted_view)
    }
}
