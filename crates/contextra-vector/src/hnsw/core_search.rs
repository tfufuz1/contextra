use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::sync::atomic::Ordering;

use roaring::RoaringTreemap;

use super::acorn_filtered::EpochVisitedSet;
#[cfg(any(test, feature = "adaptive-ef"))]
use super::adaptive_ef::{AdaptiveEfPolicy, AdaptiveEfStateMachine, AdaptiveEfStats};
use super::arena::BacklinkTable;
use super::batch::{PreparedInsert, SearchContext};
use super::types::{Candidate, HnswIndex, HnswIndexCore};
use crate::build_pool::{BuildExecutor, BuildTask};
use crate::error::Result;
use crate::error::VectorError;
use crate::types::ChunkSlot;
#[cfg(any(test, feature = "adaptive-ef"))]
use crate::types::SlotHit;

/// Anfragevektor für [`HnswIndexCore::traverse`]: Rohwerte und optional die SQ8-Codes derselben Anfrage.
#[derive(Clone, Copy)]
pub(super) struct SearchQuery<'a> {
    pub(super) f32: &'a [f32],
    pub(super) sq8: Option<&'a [u8]>,
}

#[derive(Clone, Copy, Default)]
pub(super) struct LayerSearchBatch<'a> {
    pub(super) prior_prepared: &'a [PreparedInsert],
    pub(super) backlink_map: Option<&'a BacklinkTable>,
}

/// Wiederverwendbarer Arbeitsspeicher für [`HnswIndexCore::traverse_with_scratch`] (V-02).
///
/// Ersetzt die pro Layer neu allozierte `DetSet`-Hashtabelle durch ein epoch-basiertes
/// Besucht-Array (`EpochVisitedSet`) und hält Heaps sowie Nachbarpuffer warm.
#[derive(Debug, Default)]
pub(super) struct TraverseScratch {
    visited: EpochVisitedSet,
    candidates: BinaryHeap<Reverse<Candidate>>,
    results: BinaryHeap<Candidate>,
    connections: Vec<u32>,
}

impl HnswIndexCore {
    /// Insert-path entry point with reusable scratch: takes its own `ReadView`.
    pub(super) fn search_layer_with_scratch(
        &self,
        query: &[f32],
        query_quantized: Option<&[u8]>,
        entry_points: &[usize],
        (ef, layer): (usize, usize),
        batch: LayerSearchBatch<'_>,
        scratch: &mut TraverseScratch,
    ) -> Result<Vec<Candidate>> {
        let view = self.read_view()?;
        let mut ctx = view.ctx();
        ctx.prior_prepared = batch.prior_prepared;
        ctx.backlink_map = batch.backlink_map;
        self.traverse_with_scratch(
            &ctx,
            view.deleted(),
            SearchQuery {
                f32: query,
                sq8: query_quantized,
            },
            entry_points,
            (ef, layer),
            scratch,
        )
    }

    /// Best-first search on one layer using default scratch. Takes no graph lock itself (V-04).
    #[cfg(any(test, feature = "adaptive-ef"))]
    pub(super) fn traverse(
        &self,
        ctx: &SearchContext<'_>,
        deleted: &RoaringTreemap,
        query: SearchQuery<'_>,
        entry_points: &[usize],
        ef: usize,
        layer: usize,
    ) -> Result<Vec<Candidate>> {
        let mut scratch = TraverseScratch::default();
        self.traverse_with_scratch(ctx, deleted, query, entry_points, (ef, layer), &mut scratch)
    }

    /// Best-first search on one layer with reusable scratch. Takes no graph lock itself (V-04).
    pub(super) fn traverse_with_scratch(
        &self,
        ctx: &SearchContext<'_>,
        deleted: &RoaringTreemap,
        query: SearchQuery<'_>,
        entry_points: &[usize],
        (ef, layer): (usize, usize),
        scratch: &mut TraverseScratch,
    ) -> Result<Vec<Candidate>> {
        let SearchQuery {
            f32: query,
            sq8: query_quantized,
        } = query;
        let node_cap = ctx
            .mmap_node_count
            .saturating_add(ctx.nodes.len())
            .saturating_add(ctx.prior_prepared.len());
        scratch.visited.reset(node_cap);
        scratch.candidates.clear();
        scratch.results.clear();

        let visited = &mut scratch.visited;
        let candidates = &mut scratch.candidates;
        let results = &mut scratch.results;
        let connections = &mut scratch.connections;

        for &ep in entry_points {
            if visited.insert(ep) {
                let dist = self.resolve_dist(ep, query, query_quantized, ctx)?;
                let cand = Candidate {
                    index: ep,
                    distance: dist,
                };
                candidates.push(Reverse(cand));
                results.push(cand);
            }
        }

        while let Some(Reverse(current)) = candidates.pop() {
            if let Some(worst_result) = results.peek() {
                if current.distance > worst_result.distance && results.len() >= ef {
                    break;
                }
            }

            self.resolve_connections_into(current.index, layer, ctx, connections)?;

            for &neighbor_u32 in connections.iter() {
                let neighbor = neighbor_u32 as usize;
                if deleted.contains(neighbor as u64) {
                    self.cold.visited_dead_nodes.fetch_add(1, Ordering::Relaxed);
                }
                if visited.insert(neighbor) {
                    let dist = self.resolve_dist(neighbor, query, query_quantized, ctx)?;
                    let is_better = match results.peek() {
                        Some(worst) => dist < worst.distance,
                        None => true,
                    };

                    if is_better || results.len() < ef {
                        let cand = Candidate {
                            index: neighbor,
                            distance: dist,
                        };
                        candidates.push(Reverse(cand));
                        results.push(cand);
                        if results.len() > ef {
                            results.pop();
                        }
                    }
                }
            }
            // Invariante VE-4 / AGENTS.md §3a: Suchpfad ist strikt lesend — kein
            // destruktives `try_relink_pruned_neighbors` während `traverse()`. Kantenreparatur
            // erfolgt ausschließlich in `rebuild_region` / `rebuild` mit Ersatzkanten.
        }

        let mut vec = Vec::with_capacity(results.len());
        vec.extend(results.drain());
        vec.sort_by(|a, b| a.distance.total_cmp(&b.distance));
        Ok(vec)
    }
}

#[cfg(any(test, feature = "adaptive-ef"))]
impl HnswIndex {
    /// Performs an adaptive search (Ada-ef) with custom document filter predicate.
    pub fn search_adaptive_filtered(
        &self,
        query: &[f32],
        k: usize,
        policy: &AdaptiveEfPolicy,
        filter: Option<&(dyn Fn(ChunkSlot) -> bool + Send + Sync)>,
    ) -> Result<Vec<SlotHit>> {
        let (docs, _stats) = self.search_adaptive_with_stats(query, k, policy, filter)?;
        Ok(docs)
    }

    /// Performs an adaptive search (Ada-ef) returning scored documents along with execution statistics.
    pub fn search_adaptive_with_stats(
        &self,
        query: &[f32],
        k: usize,
        policy: &AdaptiveEfPolicy,
        filter: Option<&(dyn Fn(ChunkSlot) -> bool + Send + Sync)>,
    ) -> Result<(Vec<SlotHit>, AdaptiveEfStats)> {
        policy.validate()?;

        if let Some(ref err) = self.inner.cold.validation_error {
            return Err(VectorError::InvalidInput(format!(
                "Invalid index configuration: {err}"
            )));
        }
        if query.len() != self.inner.cold.config.dimension {
            return Err(VectorError::InvalidInput(format!(
                "Expected dimension {}, got {}",
                self.inner.cold.config.dimension,
                query.len()
            )));
        }

        if k == 0 {
            return Ok((
                Vec::new(),
                AdaptiveEfStats {
                    final_ef: policy.min_ef,
                    rounds: 0,
                    converged: true,
                },
            ));
        }

        if k > crate::types::LOCAL_MAX_SEARCH_K {
            return Err(VectorError::InvalidInput(format!(
                "Requested k ({k}) exceeds maximum allowed search limit ({}).",
                crate::types::LOCAL_MAX_SEARCH_K
            )));
        }

        for (i, &val) in query.iter().enumerate() {
            if !val.is_finite() {
                return Err(VectorError::InvalidInput(format!(
                    "Query vector element at index {i} is not finite (value: {val})."
                )));
            }
        }

        let _layout = self.inner.hot.layout_lock.read();
        // Locks `nodes` and `deleted_nodes` itself, so it runs before the view.
        let score = self.inner.connectivity_score();
        let view = self.inner.read_view()?;
        let ctx = view.ctx();
        let query_quantized = view.quantizer().map(|q| q.quantize(query)).transpose()?;
        let mut ep = view.entry_points();
        let nodes = view.nodes();
        let deleted = view.deleted();
        let mmap_node_count = view.mmap_node_count();

        let mut filter_eps = Vec::new();
        if let Some(f) = filter {
            let factor = if self.inner.cold.config.quantize {
                4
            } else {
                2
            };
            let max_filter_eps = policy.max_ef.max(k) * factor;

            for i in (0..view.total_nodes()).rev() {
                if !ep.contains(&(i as _)) {
                    if deleted.contains(i as u64) {
                        continue;
                    }
                    if let Ok(doc_id) = self.inner.resolve_doc_id(i, &ctx) {
                        if f(doc_id) {
                            ep.push(i);
                            filter_eps.push(i);
                            if filter_eps.len() >= max_filter_eps {
                                break;
                            }
                        }
                    }
                }
            }
        }

        if ep.is_empty() {
            return Ok((
                Vec::new(),
                AdaptiveEfStats {
                    final_ef: policy.min_ef,
                    rounds: 0,
                    converged: true,
                },
            ));
        }

        let max_layer =
            crate::casting::u64_to_usize(self.inner.hot.max_layer.load(Ordering::SeqCst))?;

        for layer in (1..=max_layer).rev() {
            let best = self.inner.traverse(
                &ctx,
                deleted,
                SearchQuery {
                    f32: query,
                    sq8: query_quantized.as_deref(),
                },
                &ep,
                1,
                layer,
            )?;
            if let Some(closest) = best.first() {
                ep = vec![closest.index];
            }
        }

        if let Some(ram_ep) = self.inner.hot.get_ram_entry_point() {
            if !ep.contains(&ram_ep) {
                ep.push(ram_ep);
            }
        }

        for f_ep in filter_eps {
            if !ep.contains(&f_ep) {
                ep.push(f_ep);
            }
        }

        let mut state_machine = AdaptiveEfStateMachine::new(policy.clone(), k);

        let final_results = loop {
            let current_ef = state_machine.current_ef();
            let ef = if self.inner.cold.config.quantize {
                current_ef.max(k) * 4
            } else {
                current_ef.max(k)
            };

            let candidates = self.inner.traverse(
                &ctx,
                deleted,
                SearchQuery {
                    f32: query,
                    sq8: query_quantized.as_deref(),
                },
                &ep,
                ef,
                0,
            )?;

            let mut results = Vec::with_capacity(k);

            for c in candidates.iter() {
                if deleted.contains(c.index as u64) {
                    continue;
                }
                if c.index >= mmap_node_count {
                    if let Some(node) = nodes.get(c.index - mmap_node_count) {
                        if node.committed_tx == 0 {
                            continue;
                        }
                    }
                }
                let doc_id = self.inner.resolve_doc_id(c.index, &ctx)?;

                if let Some(f) = filter {
                    if !f(doc_id) {
                        continue;
                    }
                }

                let final_dist = if self.inner.cold.config.quantize {
                    self.inner.resolve_dist(c.index, query, None, &ctx)?
                } else {
                    c.distance
                };

                let score =
                    match crate::distance::kernel_metric(self.inner.cold.config.distance_metric)? {
                        contextra_simd::KernelMetric::Cosine => 1.0 - final_dist,
                        contextra_simd::KernelMetric::Euclidean => 1.0 / (1.0 + final_dist),
                        contextra_simd::KernelMetric::DotProduct => -final_dist,
                    };
                results.push(SlotHit::new(doc_id, score, final_dist));
            }

            if results.len() > k {
                results.select_nth_unstable_by(k - 1, |a, b| {
                    b.score
                        .total_cmp(&a.score)
                        .then_with(|| a.doc_id.cmp(&b.doc_id))
                });
                results.truncate(k);
            }
            results.sort_by(|a, b| {
                b.score
                    .total_cmp(&a.score)
                    .then_with(|| a.doc_id.cmp(&b.doc_id))
            });

            let top_k_ids: Vec<ChunkSlot> = results.iter().map(|sd| sd.doc_id).collect();

            if state_machine.step(&top_k_ids) {
                break results;
            }
        };

        if score < self.inner.cold.config.rebuild_threshold {
            let deleted_ratio = (1.0 - score) * 100.0;
            let err = crate::error::VectorError::ConnectivityDegraded { deleted_ratio };
            tracing::warn!(
                error = %err,
                connectivity_score = score,
                rebuild_threshold = self.inner.cold.config.rebuild_threshold,
                "HNSW index degraded — consider calling rebuild()"
            );
        }

        Ok((final_results, state_machine.stats()))
    }
}

impl HnswIndex {
    /// Fehler, falls der Index mit ungültiger Konfiguration (veraltetes `HnswIndex::new`) erzeugt wurde.
    fn ensure_valid_config(&self) -> Result<()> {
        match self.inner.cold.validation_error {
            Some(ref err) => Err(VectorError::InvalidInput(format!(
                "Invalid index configuration: {err}"
            ))),
            None => Ok(()),
        }
    }

    /// Synchroner Insert-Pfad für `VectorIndex` (Ring 0, ohne `.await`).
    ///
    /// Lock-Trennung (`V-02`): `compute_insert` läuft außerhalb von `write_mutex` nur unter
    /// Shared-Locks; nur `apply_insert` hält `write_mutex`. Hat ein anderer Schreiber zwischen
    /// Prepare und Apply einen Knoten angehängt, wird unter `write_mutex` einmal neu berechnet.
    #[cfg(test)]
    pub(crate) fn insert_sync(&self, id: ChunkSlot, embedding: &[f32]) -> Result<()> {
        self.ensure_valid_config()?;
        crate::distance::validate_for_metric(self.inner.cold.config.distance_metric, embedding)?;
        let prepared = self.inner.compute_insert(id, embedding)?;
        let _guard = self.inner.hot.write_mutex.lock();
        let mmap_node_count = self
            .inner
            .cold
            .mmap_index
            .read()
            .as_ref()
            .map(|m| crate::casting::u64_to_usize(m.header().node_count()))
            .transpose()?
            .unwrap_or(0);
        let expected_idx = mmap_node_count.saturating_add(self.inner.hot.nodes.read().len());
        if prepared.new_idx == expected_idx {
            self.inner.apply_insert(prepared, 1)
        } else {
            self.inner.do_insert(id, embedding, 1)
        }
    }

    /// Deterministisches Batch-Insert auf den Threads des Aufrufers (`executor`, `V-01`/`V-02`).
    ///
    /// - Phase 1 (parallel, nur Shared-Locks): berechnet jedes Element gegen den unveränderten
    ///   Vor-Batch-Stand mit vorab in fester Reihenfolge gezogenen Ebenen (`layer_override`).
    /// - Phase 2 (sequenziell unter `write_mutex`): trägt Knoten und Backlinks in fester
    ///   Reihenfolge ein.
    ///
    /// Liefert für Threadzahl 1, 2 und 8 **bitgleiche** Graphen (gleiche Eingabe, gleicher Seed).
    pub(crate) fn insert_batch_sync(
        &self,
        entries: &[(ChunkSlot, Vec<f32>)],
        executor: &dyn BuildExecutor,
    ) -> Result<()> {
        self.ensure_valid_config()?;
        if entries.is_empty() {
            return Ok(());
        }
        let metric = self.inner.cold.config.distance_metric;
        for (_, vec) in entries {
            crate::distance::validate_for_metric(metric, vec)?;
        }

        // Warmup (ParlayANN-Prinzip): kleine Start-Batches bzw. Bootstrap bis 64 Knoten,
        // damit parallele Batches gegen eine echte Nachbarschaft suchen statt gegen einen
        // einzelnen Startknoten (Stern-Graph). Die Grenzen sind unabhängig von `threads`,
        // daher bleibt das Ergebnis für Threadzahl 1, 2 und 8 bitgleich.
        const BOOTSTRAP_NODES: usize = 64;
        let mut rest = entries;
        let current_nodes = self.inner.hot.nodes.read().len();
        if current_nodes < BOOTSTRAP_NODES {
            let need = BOOTSTRAP_NODES
                .saturating_sub(current_nodes)
                .min(rest.len());
            let _guard = self.inner.hot.write_mutex.lock();
            for (slot, vec) in rest.get(..need).unwrap_or(&[]) {
                self.inner.do_insert(*slot, vec, 1)?;
            }
            rest = rest.get(need..).unwrap_or(&[]);
        }
        if rest.is_empty() {
            return Ok(());
        }

        while !rest.is_empty() {
            let cur_len = self.inner.hot.nodes.read().len();
            // Batch höchstens so groß wie der bereits existierende Graph (ParlayANN-Wachstumsregel).
            let sub_len = rest.len().min(cur_len.max(1));
            let sub = rest.get(..sub_len).unwrap_or(rest);
            rest = rest.get(sub_len..).unwrap_or(&[]);

            // Ebenen deterministisch in fester Reihenfolge vorab ziehen.
            let layers: Vec<usize> = (0..sub.len()).map(|_| self.inner.random_layer()).collect();

            let worker_count = executor.threads().max(1).min(sub.len());
            let chunk_size = sub.len().div_ceil(worker_count);
            let mut slots: Vec<Option<Result<Vec<super::batch::PreparedInsert>>>> =
                sub.chunks(chunk_size).map(|_| None).collect();
            let tasks: Vec<BuildTask<'_>> = sub
                .chunks(chunk_size)
                .zip(layers.chunks(chunk_size))
                .zip(slots.iter_mut())
                .enumerate()
                .map(|(chunk_idx, ((entry_chunk, layer_chunk), out))| {
                    let base_offset = chunk_idx.saturating_mul(chunk_size);
                    let core = &self.inner;
                    Box::new(move || {
                        *out = Some(
                            entry_chunk
                                .iter()
                                .zip(layer_chunk)
                                .enumerate()
                                .map(|(local_idx, ((slot, vec), &layer))| {
                                    core.compute_insert_with_layer_override(
                                        *slot,
                                        vec,
                                        base_offset.saturating_add(local_idx),
                                        &mut [],
                                        &mut super::batch::BatchContext::new(core),
                                        Some(layer),
                                    )
                                })
                                .collect(),
                        );
                    }) as BuildTask<'_>
                })
                .collect();
            executor.run_all(tasks);

            let mut prepared_all = Vec::with_capacity(sub.len());
            for chunk in slots {
                let chunk = chunk
                    .ok_or_else(|| VectorError::Index("HNSW batch worker did not finish".into()))?;
                prepared_all.extend(chunk?);
            }

            let _guard = self.inner.hot.write_mutex.lock();
            self.inner
                .apply_prepared_batch_deterministic(prepared_all, 1)?;
        }
        Ok(())
    }

    /// Liefert einen deterministischen Snapshot der Adjazenzlisten (nur für Tests).
    #[cfg(test)]
    pub(crate) fn debug_adjacency_snapshot(&self, m: usize) -> Vec<Vec<Vec<u32>>> {
        let nodes_len = self.inner.hot.nodes.read().len();
        let mut out = Vec::with_capacity(nodes_len);
        for ram_idx in 0..nodes_len {
            let max_layer = self
                .inner
                .hot
                .nodes
                .read()
                .get(ram_idx)
                .map_or(0, |n| n.max_layer);
            let mut layers = Vec::with_capacity(max_layer + 1);
            for layer in 0..=max_layer {
                layers.push(
                    self.inner
                        .hot
                        .arena
                        .get_ram_node_connections(ram_idx, layer, m),
                );
            }
            out.push(layers);
        }
        out
    }

    /// Nummeriert alle `ChunkSlot`-Zuordnungen in-place um (O(n), keine Distanzberechnung, `V-01`).
    ///
    /// Wird beim Generationswechsel (`rekey_view`) genutzt, damit der Graph nicht verworfen
    /// werden muss. Slots ohne gültige Zuordnung (`u32::MAX`) werden aus `doc_to_node` entfernt
    /// und ihr Vektor genullt (DSGVO).
    pub(crate) fn remap_slots(&self, old_to_new: &[u32]) -> Result<()> {
        use zeroize::Zeroize;
        let _guard = self.inner.hot.write_mutex.lock();
        let _layout = self.inner.hot.layout_lock.write();
        let mut nodes = self.inner.hot.nodes.write();
        let mut doc_to_node = self.inner.hot.doc_to_node.write();
        let mut deleted_nodes = self.inner.cold.deleted_nodes.write();
        let mut new_table = super::slot_table::SlotTable::new();
        for (node_idx, node) in nodes.iter_mut().enumerate() {
            let old_idx = usize::try_from(node.doc_id.0).unwrap_or(usize::MAX);
            let mapped = old_to_new.get(old_idx).copied().unwrap_or(u32::MAX);
            if mapped == u32::MAX {
                match &mut node.vector {
                    super::types::VectorData::F32(v) => v.zeroize(),
                    super::types::VectorData::U8(v) => v.zeroize(),
                }
                node.doc_id = ChunkSlot(u32::MAX);
                if let Ok(idx_u64) = u64::try_from(node_idx) {
                    deleted_nodes.insert(idx_u64);
                }
            } else {
                node.doc_id = ChunkSlot(mapped);
                new_table.insert(ChunkSlot(mapped), node_idx)?;
            }
        }
        *doc_to_node = new_table;
        Ok(())
    }

    /// `(überlebende, alle)` RAM-Knoten unter `old_to_new`, ohne den Graphen zu kopieren.
    /// „Alle“ zählt auch bereits tote Knoten, damit sich der Totanteil über mehrere
    /// Umschlüsselungen nicht unbemerkt anhäuft.
    pub(crate) fn surviving_nodes(&self, old_to_new: &[u32]) -> (usize, usize) {
        let nodes = self.inner.hot.nodes.read();
        let survivors = nodes
            .iter()
            .filter(|node| {
                let idx = usize::try_from(node.doc_id.0).unwrap_or(usize::MAX);
                old_to_new.get(idx).is_some_and(|&new| new != u32::MAX)
            })
            .count();
        (survivors, nodes.len())
    }

    /// Liefert `(aktive_slots, min_slot, max_slot)` auf Basis von `doc_to_node` (O(n), `B-359`).
    pub(crate) fn active_slot_bounds(&self) -> (usize, u32, u32) {
        self.inner.hot.doc_to_node.read().active_bounds()
    }

    /// Markiert `id` im Graphen als gelöscht. Nur für Graph-Tests: der Produktionspfad
    /// verändert einen veröffentlichten Graphen nicht (`VectorWriter::retire`).
    #[cfg(test)]
    pub(crate) fn retire_sync(&self, id: ChunkSlot) -> Result<()> {
        self.ensure_valid_config()?;
        let _guard = self.inner.hot.write_mutex.lock();
        self.inner.do_delete(id)
    }

    /// Synchrone, rein lesende Suche mit `allowed: &RoaringBitmap` (Ring 0, `I-VEC-1`, `I-VEC-3`).
    ///
    /// Pre-Filter über die ACORN-Traversierung ([`HnswIndex::search_acorn`]); Strahlbreite
    /// `max(ef.unwrap_or(ef_search), 2·k)` (`D-43`). Weniger als `k` Treffer heißt Unterfüllung, den
    /// exakten Rückfall entscheidet die Fassade (`D-122`).
    #[cfg(test)]
    pub(crate) fn search_allowed_sync(
        &self,
        query: &[f32],
        k: usize,
        allowed: &roaring::RoaringBitmap,
        ef: Option<usize>,
    ) -> Result<Vec<(ChunkSlot, f32)>> {
        let mut scratch = super::HnswScratch::default();
        let mut out = Vec::new();
        let mut req = crate::index::SearchRequest::new(query, k, allowed);
        req.ef = ef;
        self.search_allowed_prefix_into(&req, u32::MAX, &mut scratch, &mut out)?;
        Ok(out)
    }

    /// Wie [`Self::search_allowed_into`], beschränkt auf Slots `< covered` ohne Bitmap-Kopie.
    pub(crate) fn search_allowed_prefix_into(
        &self,
        req: &crate::index::SearchRequest<'_>,
        covered: u32,
        scratch: &mut super::HnswScratch,
        out: &mut Vec<(ChunkSlot, f32)>,
    ) -> Result<()> {
        out.clear();
        let valid = crate::distance::validate_and_norm_sq_checked(
            self.inner.cold.config.distance_metric,
            req.query,
        )?;
        self.search_validated_prefix_into(valid, req, covered, scratch, out)
    }

    /// Wie [`Self::search_allowed_prefix_into`] mit bereits geprüfter Anfrage `valid`;
    /// `req.query` wird nicht gelesen.
    pub(crate) fn search_validated_prefix_into(
        &self,
        valid: crate::distance::ValidatedVec<'_>,
        req: &crate::index::SearchRequest<'_>,
        covered: u32,
        scratch: &mut super::HnswScratch,
        out: &mut Vec<(ChunkSlot, f32)>,
    ) -> Result<()> {
        out.clear();
        self.ensure_valid_config()?;
        if valid.slice.len() != self.inner.cold.config.dimension {
            return Err(VectorError::DimensionMismatch {
                expected: self.inner.cold.config.dimension,
                actual: valid.slice.len(),
            });
        }

        if req.k == 0 || req.allowed.is_empty() {
            return Ok(());
        }
        let ef = req
            .ef
            .unwrap_or(self.inner.cold.config.ef_search)
            .max(req.k.saturating_mul(2));
        let allowed = req.allowed;
        self.search_acorn_into(
            valid,
            req.k,
            ef,
            &|slot: ChunkSlot| slot.0 < covered && allowed.contains(slot.0),
            req.should_stop,
            (scratch, out),
        )
    }
}

// Nur noch von `tests.rs` genutzt; Entfernen mit dem Altpfad in VEC-WP-11.
#[cfg(test)]
impl HnswIndex {
    pub(super) fn search_filtered_internal(
        &self,
        query: &[f32],
        k: usize,
        filter: Option<&(dyn Fn(ChunkSlot) -> bool + Send + Sync)>,
        _snapshot_seq: Option<u64>,
    ) -> Result<Vec<SlotHit>> {
        if let Some(ref err) = self.inner.cold.validation_error {
            return Err(VectorError::InvalidInput(format!(
                "Invalid index configuration: {}",
                err
            )));
        }
        if query.len() != self.inner.cold.config.dimension {
            return Err(VectorError::InvalidInput(format!(
                "Expected dimension {}, got {}",
                self.inner.cold.config.dimension,
                query.len()
            )));
        }

        if k == 0 {
            return Ok(Vec::new());
        }
        if k > crate::types::LOCAL_MAX_SEARCH_K {
            return Err(VectorError::InvalidInput(format!(
                "Requested k ({k}) exceeds maximum allowed search limit ({}). \
                 Use Collection::query() with appropriate k bounds.",
                crate::types::LOCAL_MAX_SEARCH_K
            )));
        }
        for (i, &val) in query.iter().enumerate() {
            if !val.is_finite() {
                return Err(VectorError::InvalidInput(format!(
                    "Query vector element at index {i} is not finite (value: {val}). \
                     NaN/Inf values corrupt HNSW distance computation and heap ordering. \
                     Validate embedding outputs before search."
                )));
            }
        }

        let _layout = self.inner.hot.layout_lock.read();
        // Locks `nodes` and `deleted_nodes` itself, so it runs before the view.
        let score = self.inner.connectivity_score();
        let view = self.inner.read_view()?;
        let ctx = view.ctx();
        let query_quantized = view.quantizer().map(|q| q.quantize(query)).transpose()?;
        let mut ep = view.entry_points();

        let mut filter_eps = Vec::new();
        if let Some(f) = filter {
            let factor = if self.inner.cold.config.quantize {
                4
            } else {
                2
            };
            let max_filter_eps = self.inner.cold.config.ef_search.max(k) * factor;

            for i in (0..view.total_nodes()).rev() {
                if !ep.contains(&(i as _)) {
                    if view.deleted().contains(i as u64) {
                        continue;
                    }
                    if let Ok(doc_id) = self.inner.resolve_doc_id(i, &ctx) {
                        if f(doc_id) {
                            ep.push(i);
                            filter_eps.push(i);
                            if filter_eps.len() >= max_filter_eps {
                                break;
                            }
                        }
                    }
                }
            }
        }

        if ep.is_empty() {
            return Ok(Vec::new());
        }

        let max_layer =
            crate::casting::u64_to_usize(self.inner.hot.max_layer.load(Ordering::SeqCst))?;

        for layer in (1..=max_layer).rev() {
            let best = self.inner.traverse(
                &ctx,
                view.deleted(),
                SearchQuery {
                    f32: query,
                    sq8: query_quantized.as_deref(),
                },
                &ep,
                1,
                layer,
            )?;
            if let Some(closest) = best.first() {
                ep = vec![closest.index];
            }
        }

        if let Some(ram_ep) = self.inner.hot.get_ram_entry_point() {
            if !ep.contains(&ram_ep) {
                ep.push(ram_ep);
            }
        }

        for f_ep in filter_eps {
            if !ep.contains(&f_ep) {
                ep.push(f_ep);
            }
        }

        let factor = if self.inner.cold.config.quantize {
            4
        } else {
            2
        };
        let ef = self.inner.cold.config.ef_search.max(k) * factor;
        let candidates = self.inner.traverse(
            &ctx,
            view.deleted(),
            SearchQuery {
                f32: query,
                sq8: query_quantized.as_deref(),
            },
            &ep,
            ef,
            0,
        )?;

        #[cfg(test)]
        {
            let hook = self.inner.hot.after_traversal_hook.lock().take();
            if let Some(hook) = hook {
                hook();
            }
        }

        if score < self.inner.cold.config.rebuild_threshold {
            let deleted_ratio = (1.0 - score) * 100.0;
            let err = crate::error::VectorError::ConnectivityDegraded { deleted_ratio };
            tracing::warn!(
                error = %err,
                connectivity_score = score,
                rebuild_threshold = self.inner.cold.config.rebuild_threshold,
                "HNSW index degraded — consider calling rebuild()"
            );
        }

        let mut results = Vec::with_capacity(k);

        // Candidate indices are global: `[0, mmap_node_count)` lives in the mmap
        // tier, everything above is `nodes[index - mmap_node_count]` (N9-VECTOR-3).
        let nodes = view.nodes();
        let deleted = view.deleted();
        let mmap_node_count = view.mmap_node_count();

        for c in candidates.iter() {
            let ram_node = match c.index.checked_sub(mmap_node_count) {
                Some(ram_idx) => Some(nodes.get(ram_idx).ok_or_else(|| {
                    VectorError::Index(format!("HNSW candidate node missing at index {}", c.index))
                })?),
                None => None,
            };
            if ram_node.is_some_and(|node| node.committed_tx == 0) {
                continue;
            }
            let doc_id = match ram_node {
                Some(node) => node.doc_id,
                None => self.inner.resolve_doc_id(c.index, &ctx)?,
            };

            if deleted.contains(c.index as u64) {
                continue;
            }

            if let Some(f) = filter {
                if !f(doc_id) {
                    continue;
                }
            }

            let final_dist = if self.inner.cold.config.quantize {
                match ram_node.map(|node| &node.vector) {
                    Some(super::types::VectorData::U8(v)) => {
                        let q = ctx.quantizer.as_deref().ok_or_else(|| {
                            crate::error::VectorError::Index("Quantizer not trained".into())
                        })?;
                        q.asymmetric_dist(query, v, self.inner.cold.config.distance_metric)?
                    }
                    Some(_) => c.distance,
                    None => self.inner.resolve_dist(c.index, query, None, &ctx)?,
                }
            } else {
                c.distance
            };

            let score =
                match crate::distance::kernel_metric(self.inner.cold.config.distance_metric)? {
                    contextra_simd::KernelMetric::Cosine => 1.0 - final_dist,
                    contextra_simd::KernelMetric::Euclidean => 1.0 / (1.0 + final_dist),
                    contextra_simd::KernelMetric::DotProduct => -final_dist,
                };
            results.push(SlotHit::new(doc_id, score, final_dist));
        }

        if results.len() > k {
            results.select_nth_unstable_by(k - 1, |a, b| {
                b.score
                    .total_cmp(&a.score)
                    .then_with(|| a.doc_id.cmp(&b.doc_id))
            });
            results.truncate(k);
        }
        results.sort_by(|a, b| {
            b.score
                .total_cmp(&a.score)
                .then_with(|| a.doc_id.cmp(&b.doc_id))
        });

        Ok(results)
    }
}
