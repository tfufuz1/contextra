// FILE-CONTEXT
// ZWECK: ACORN-Pre-Filter-Traversierung (ACORN-1, Patel et al. 2024) für HnswIndex; einziger
//        gefilterter Graphpfad, genutzt von `search_allowed_sync` (Fassade, `D-122` (B)) und
//        vom `FilteredIndex`-Trait.
// INVARIANTEN: Zero Panic; rein lesend; Ergebnis enthält nur lebende, festgeschriebene Knoten,
//              die das Prädikat erfüllen; Gleichstände über (distance, slot).

use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::sync::atomic::Ordering;

use crate::error::Result;
use crate::fixed_hasher::new_fixed_hashset;
use crate::types::ChunkSlot;

use super::batch::SearchContext;
use super::core_search::SearchQuery;
use super::types::{Candidate, HnswIndex, HnswIndexCore};
use crate::acorn::{AcornError, FilteredIndex};

/// Treffer der Ergebnismenge; Max-Heap über `(distance, slot)`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Hit {
    slot: ChunkSlot,
    distance: f32,
}

impl Eq for Hit {}

impl PartialOrd for Hit {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Hit {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.distance
            .total_cmp(&other.distance)
            .then_with(|| self.slot.cmp(&other.slot))
    }
}

impl HnswIndexCore {
    /// Slot von `idx`, wenn der Knoten lebt, festgeschrieben ist und `predicate` erfüllt.
    fn admit(
        &self,
        idx: usize,
        ctx: &SearchContext<'_>,
        deleted: &roaring::RoaringTreemap,
        predicate: &dyn Fn(ChunkSlot) -> bool,
    ) -> Result<Option<ChunkSlot>> {
        if deleted.contains(idx as u64) {
            return Ok(None);
        }
        let slot = match idx.checked_sub(ctx.mmap_node_count) {
            Some(ram_idx) => match ctx.nodes.get(ram_idx) {
                Some(node) if node.committed_tx == 0 => return Ok(None),
                Some(node) => node.doc_id,
                None => return Ok(None),
            },
            None => self.resolve_doc_id(idx, ctx)?,
        };
        Ok(predicate(slot).then_some(slot))
    }
}

impl HnswIndex {
    /// ACORN-1-Suche: oberhalb von Schicht 0 gierig wie HNSW, auf Schicht 0 betreten nur
    /// zugelassene Knoten Kandidaten- und Ergebnismenge.
    ///
    /// Erfüllt ein Nachbar das Prädikat nicht, werden stattdessen dessen Nachbarn geprüft
    /// (2-Hop). Die Expansionsliste je Knoten ist auf den Grad von Schicht 0 (`2·m`)
    /// begrenzt. So bleibt der Prädikat-Teilgraph navigierbar, ohne den Graphen mit
    /// γ-Kanten neu zu bauen (Plattenformat unverändert). Liefert höchstens `k` Treffer,
    /// sortiert nach `(distance, slot)`; weniger als `k` bedeutet Unterfüllung, den exakten
    /// Rückfall entscheidet der Aufrufer (`D-122`).
    pub(crate) fn search_acorn(
        &self,
        query: &[f32],
        k: usize,
        ef: usize,
        predicate: &dyn Fn(ChunkSlot) -> bool,
    ) -> Result<Vec<(ChunkSlot, f32)>> {
        let core = &self.inner;
        let view = core.read_view()?;
        let mut ep = view.entry_points();
        if ep.is_empty() || k == 0 {
            return Ok(Vec::new());
        }
        let ctx = view.ctx();
        let deleted = view.deleted();
        let max_layer = crate::casting::u64_to_usize(core.hot.max_layer.load(Ordering::SeqCst))?;
        let sq = SearchQuery {
            f32: query,
            sq8: None,
        };

        #[cfg(test)]
        core.hot.run_before_traversal_hook();

        for layer in (1..=max_layer).rev() {
            if let Some(best) = core.traverse(&ctx, deleted, sq, &ep, 1, layer)?.first() {
                ep = vec![best.index];
            }
        }
        if let Some(ram_ep) = core.hot.get_ram_entry_point() {
            if !ep.contains(&ram_ep) {
                ep.push(ram_ep);
            }
        }

        let ef = ef.max(k);
        let expand_cap = core.cold.config.m.saturating_mul(2).max(1);
        let mut visited = new_fixed_hashset(ef.saturating_mul(8));
        let mut candidates = BinaryHeap::<Reverse<Candidate>>::new();
        let mut results = BinaryHeap::<Hit>::new();
        let mut expansion: Vec<(usize, ChunkSlot)> = Vec::with_capacity(expand_cap);

        // Einstiegspunkte dürfen das Prädikat verfehlen: sie öffnen nur die Traversierung.
        for &e in &ep {
            if visited.insert(e) {
                let distance = core.resolve_dist(e, query, None, &ctx)?;
                candidates.push(Reverse(Candidate { index: e, distance }));
                if let Some(slot) = core.admit(e, &ctx, deleted, predicate)? {
                    results.push(Hit { slot, distance });
                }
            }
        }

        while let Some(Reverse(current)) = candidates.pop() {
            if results.len() >= ef
                && results
                    .peek()
                    .is_some_and(|w| current.distance > w.distance)
            {
                break;
            }

            expansion.clear();
            let neighbors = core.resolve_connections(current.index, 0, &ctx)?;
            // Jeder Knoten wird je Anfrage höchstens einmal betrachtet: zugelassene beim
            // Sammeln, nicht zugelassene beim Aufklappen ihrer Nachbarn (2-Hop).
            'collect: for &n in neighbors.iter() {
                let n = n as usize;
                if !visited.insert(n) {
                    continue;
                }
                if let Some(slot) = core.admit(n, &ctx, deleted, predicate)? {
                    expansion.push((n, slot));
                } else {
                    for &nn in core.resolve_connections(n, 0, &ctx)?.iter() {
                        let nn = nn as usize;
                        if visited.contains(&nn) {
                            continue;
                        }
                        if let Some(slot) = core.admit(nn, &ctx, deleted, predicate)? {
                            visited.insert(nn);
                            expansion.push((nn, slot));
                            if expansion.len() >= expand_cap {
                                break 'collect;
                            }
                        }
                    }
                }
                if expansion.len() >= expand_cap {
                    break;
                }
            }

            for &(idx, slot) in &expansion {
                let distance = core.resolve_dist(idx, query, None, &ctx)?;
                let better =
                    results.len() < ef || results.peek().is_some_and(|w| distance < w.distance);
                if better {
                    candidates.push(Reverse(Candidate {
                        index: idx,
                        distance,
                    }));
                    results.push(Hit { slot, distance });
                    if results.len() > ef {
                        results.pop();
                    }
                }
            }
        }

        let mut hits = results.into_sorted_vec();
        hits.truncate(k);
        Ok(hits.into_iter().map(|h| (h.slot, h.distance)).collect())
    }
}

impl FilteredIndex for HnswIndex {
    type Predicate = dyn Fn(ChunkSlot) -> bool;

    /// ACORN-Suche mit Strahlbreite `max(ef_search, k)·gamma` über [`HnswIndex::search_acorn`].
    fn search_knn_acorn(
        &self,
        query: &[f32],
        k: usize,
        predicate: &Self::Predicate,
        gamma: u32,
    ) -> std::result::Result<Vec<(ChunkSlot, f32)>, AcornError> {
        if k == 0 {
            return Err(AcornError::InvalidK { k });
        }
        if gamma == 0 {
            return Err(AcornError::InvalidGamma(gamma));
        }
        let expected = self.inner.cold.config.dimension;
        if query.len() != expected {
            return Err(AcornError::DimensionMismatch {
                expected,
                got: query.len(),
            });
        }
        crate::distance::validate_vector(query).map_err(|e| AcornError::Internal(e.to_string()))?;

        let _layout = self.inner.hot.layout_lock.read();
        let gamma = usize::try_from(gamma).unwrap_or(usize::MAX);
        let ef = self
            .inner
            .cold
            .config
            .ef_search
            .max(k)
            .saturating_mul(gamma);
        self.search_acorn(query, k, ef, predicate)
            .map_err(|e| AcornError::Internal(e.to_string()))
    }
}
