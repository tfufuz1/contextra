// FILE-CONTEXT
// ZWECK: ACORN-Pre-Filter-Traversierung (ACORN-1, Patel et al. 2024) für HnswIndex; einziger
//        gefilterter Graphpfad, genutzt von `search_allowed_sync` (Fassade, `D-122` (B)) und
//        vom `FilteredIndex`-Trait.
// INVARIANTEN: Zero Panic; rein lesend; Ergebnis enthält nur lebende, festgeschriebene Knoten,
//              die das Prädikat erfüllen; Gleichstände über (distance, slot).

use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::sync::atomic::Ordering;

use crate::distance::{validate_and_norm_sq_checked, ValidatedVec};
use crate::error::Result;
use crate::stop::{StopFn, StopGate};
use crate::types::ChunkSlot;

use super::batch::SearchContext;
use super::types::{Candidate, HnswIndex, HnswIndexCore};
use crate::acorn::{AcornError, FilteredIndex};

/// Epoch-basiertes `VisitedSet` für 0-Allokation-Traversierung im eingeschwungenen Zustand (`D-43`).
#[derive(Debug, Default)]
pub(crate) struct EpochVisitedSet {
    epochs: Vec<u32>,
    current_epoch: u32,
}

impl EpochVisitedSet {
    /// Bereitet eine neue Traversierung für bis zu `node_cap` Knoten vor (O(1) außer bei Überlauf).
    pub(super) fn reset(&mut self, node_cap: usize) {
        if self.epochs.len() < node_cap {
            self.epochs.resize(node_cap, 0);
        }
        self.current_epoch = self.current_epoch.wrapping_add(1);
        if self.current_epoch == 0 {
            self.epochs.fill(0);
            self.current_epoch = 1;
        }
    }

    #[inline]
    fn contains(&self, idx: usize) -> bool {
        self.epochs
            .get(idx)
            .is_some_and(|&epoch| epoch == self.current_epoch)
    }

    #[inline]
    pub(super) fn insert(&mut self, idx: usize) -> bool {
        if idx >= self.epochs.len() {
            self.epochs.resize(idx.saturating_add(1), 0);
        }
        let Some(slot) = self.epochs.get_mut(idx) else {
            return false;
        };
        if *slot == self.current_epoch {
            return false;
        }
        *slot = self.current_epoch;
        true
    }
}

/// Wiederverwendbarer Arbeitsspeicher für den HNSW-/ACORN-Suchpfad (`VEC-WP-23`).
#[derive(Debug, Default)]
pub(crate) struct HnswScratch {
    visited: EpochVisitedSet,
    candidates: BinaryHeap<Reverse<Candidate>>,
    results: BinaryHeap<Hit>,
    expansion: Vec<(usize, ChunkSlot)>,
    ep_buf: Vec<usize>,
    neighbors: Vec<u32>,
    hop2_neighbors: Vec<u32>,
    query_sq8: Vec<u8>,
    /// Letzte Suche endete kooperativ vorzeitig (`B-45d`).
    stopped: bool,
}

impl HnswScratch {
    /// `true`, wenn die letzte Suche wegen `should_stop` ein Teilergebnis lieferte.
    #[inline]
    pub(crate) fn reset_stopped(&mut self) {
        self.stopped = false;
    }

    #[inline]
    pub(crate) fn stopped(&self) -> bool {
        self.stopped
    }
}

/// Treffer der Ergebnismenge; Max-Heap über `(distance, slot)`.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Hit {
    index: usize,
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

impl HnswIndexCore {
    /// Gieriger Abstieg (`ef = 1`) auf einer oberen Schicht ohne Allokationen im Steady State.
    fn greedy_descent_layer(
        &self,
        ctx: &SearchContext<'_>,
        deleted: &roaring::RoaringTreemap,
        query: &[f32],
        use_sq8: bool,
        layer: usize,
        scratch: &mut HnswScratch,
    ) -> Result<()> {
        let HnswScratch {
            visited,
            candidates,
            ep_buf,
            neighbors,
            query_sq8,
            ..
        } = scratch;
        let query_q = use_sq8.then_some(query_sq8.as_slice());
        visited.reset(ctx.mmap_node_count.saturating_add(ctx.nodes.len()));
        candidates.clear();
        let mut best: Option<Candidate> = None;

        for &e in ep_buf.iter() {
            if visited.insert(e) {
                let distance = self.resolve_dist(e, query, query_q, ctx)?;
                let cand = Candidate { index: e, distance };
                if best.is_none_or(|b| cand.distance < b.distance) {
                    best = Some(cand);
                }
                candidates.push(Reverse(cand));
            }
        }

        while let Some(Reverse(current)) = candidates.pop() {
            if best.is_some_and(|b| current.distance > b.distance) {
                break;
            }
            self.resolve_connections_into(current.index, layer, ctx, neighbors)?;
            for &neighbor_u32 in neighbors.iter() {
                let neighbor = neighbor_u32 as usize;
                if deleted.contains(neighbor as u64) {
                    self.cold.visited_dead_nodes.fetch_add(1, Ordering::Relaxed);
                }
                if visited.insert(neighbor) {
                    let distance = self.resolve_dist(neighbor, query, query_q, ctx)?;
                    if best.is_none_or(|b| distance < b.distance) {
                        let cand = Candidate {
                            index: neighbor,
                            distance,
                        };
                        best = Some(cand);
                        candidates.push(Reverse(cand));
                    }
                }
            }
        }

        if let Some(b) = best {
            ep_buf.clear();
            ep_buf.push(b.index);
        }
        Ok(())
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
        query: ValidatedVec<'_>,
        k: usize,
        ef: usize,
        predicate: &dyn Fn(ChunkSlot) -> bool,
    ) -> Result<Vec<(ChunkSlot, f32)>> {
        let mut scratch = HnswScratch::default();
        let mut out = Vec::new();
        self.search_acorn_into(query, k, ef, predicate, None, (&mut scratch, &mut out))?;
        Ok(out)
    }

    /// Wie [`Self::search_acorn`], schreibt nach `out` und nutzt `scratch` wieder (`VEC-WP-23`).
    pub(crate) fn search_acorn_into(
        &self,
        valid: ValidatedVec<'_>,
        k: usize,
        ef: usize,
        predicate: &dyn Fn(ChunkSlot) -> bool,
        stop: Option<StopFn<'_>>,
        (scratch, out): (&mut HnswScratch, &mut Vec<(ChunkSlot, f32)>),
    ) -> Result<()> {
        let query = valid.slice;
        out.clear();
        scratch.stopped = false;
        if k == 0 {
            return Ok(());
        }
        let core = &self.inner;
        let view = core.read_view()?;
        view.entry_points_into(&mut scratch.ep_buf);
        if scratch.ep_buf.is_empty() {
            return Ok(());
        }
        let total_nodes = view.total_nodes();
        let use_sq8 = if let Some(q) = view.quantizer() {
            q.quantize_into(query, &mut scratch.query_sq8)?;
            true
        } else {
            false
        };
        let ctx = view.ctx();
        let deleted = view.deleted();
        let max_layer = crate::casting::u64_to_usize(core.hot.max_layer.load(Ordering::SeqCst))?;

        #[cfg(test)]
        core.hot.run_before_traversal_hook();

        for layer in (1..=max_layer).rev() {
            core.greedy_descent_layer(&ctx, deleted, query, use_sq8, layer, scratch)?;
        }
        if let Some(ram_ep) = core.hot.get_ram_entry_point() {
            if !scratch.ep_buf.contains(&ram_ep) {
                scratch.ep_buf.push(ram_ep);
            }
        }

        let ef = ef.max(k);
        let expand_cap = core.cold.config.m.saturating_mul(2).max(1);
        let HnswScratch {
            visited,
            candidates,
            results,
            expansion,
            ep_buf,
            neighbors,
            hop2_neighbors,
            query_sq8,
            stopped,
        } = scratch;
        let mut gate = StopGate::new(stop);
        let query_q = use_sq8.then_some(query_sq8.as_slice());
        visited.reset(total_nodes);
        candidates.clear();
        results.clear();
        expansion.clear();
        expansion.reserve(expand_cap);
        results.reserve(ef.saturating_add(1));

        // Einstiegspunkte dürfen das Prädikat verfehlen: sie öffnen nur die Traversierung.
        for &e in ep_buf.iter() {
            if visited.insert(e) {
                let distance = core.resolve_dist(e, query, query_q, &ctx)?;
                candidates.push(Reverse(Candidate { index: e, distance }));
                if let Some(slot) = core.admit(e, &ctx, deleted, predicate)? {
                    results.push(Hit {
                        index: e,
                        slot,
                        distance,
                    });
                }
            }
        }

        'search: while let Some(Reverse(current)) = candidates.pop() {
            if results.len() >= ef
                && results
                    .peek()
                    .is_some_and(|w| current.distance > w.distance)
            {
                break;
            }

            expansion.clear();
            core.resolve_connections_into(current.index, 0, &ctx, neighbors)?;
            // Jeder Knoten wird je Anfrage höchstens einmal betrachtet: zugelassene beim
            // Sammeln, nicht zugelassene beim Aufklappen ihrer Nachbarn (2-Hop).
            'collect: for &n in neighbors.iter() {
                let n = n as usize;
                if !visited.insert(n) {
                    continue;
                }
                // Feste Kandidatenzahl statt Uhr (`INV-SEARCH-3`): jeder besuchte Knoten zählt.
                if gate.tick() {
                    break;
                }
                if let Some(slot) = core.admit(n, &ctx, deleted, predicate)? {
                    expansion.push((n, slot));
                } else {
                    core.resolve_connections_into(n, 0, &ctx, hop2_neighbors)?;
                    for &nn in hop2_neighbors.iter() {
                        let nn = nn as usize;
                        if visited.contains(nn) {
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

            for &(idx, slot) in expansion.iter() {
                if gate.tick() {
                    break;
                }
                let distance = core.resolve_dist(idx, query, query_q, &ctx)?;
                let better =
                    results.len() < ef || results.peek().is_some_and(|w| distance < w.distance);
                if better {
                    candidates.push(Reverse(Candidate {
                        index: idx,
                        distance,
                    }));
                    results.push(Hit {
                        index: idx,
                        slot,
                        distance,
                    });
                    if results.len() > ef {
                        results.pop();
                    }
                }
            }
            if gate.stopped() {
                break 'search;
            }
        }
        *stopped = gate.stopped();

        out.reserve(results.len());
        for h in results.drain() {
            let distance = if use_sq8 {
                core.resolve_dist(h.index, query, None, &ctx)?
            } else {
                h.distance
            };
            out.push((h.slot, distance));
        }
        out.sort_unstable_by(|a, b| a.1.total_cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
        out.truncate(k);
        Ok(())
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
        let valid = validate_and_norm_sq_checked(self.inner.cold.config.distance_metric, query)
            .map_err(|e| AcornError::Internal(e.to_string()))?;

        let _layout = self.inner.hot.layout_lock.read();
        let gamma = usize::try_from(gamma).unwrap_or(usize::MAX);
        let ef = self
            .inner
            .cold
            .config
            .ef_search
            .max(k)
            .saturating_mul(gamma);
        self.search_acorn(valid, k, ef, predicate)
            .map_err(|e| AcornError::Internal(e.to_string()))
    }
}
