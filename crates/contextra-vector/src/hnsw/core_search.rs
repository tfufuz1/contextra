use crate::fixed_hasher::new_fixed_hashset;
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::sync::atomic::Ordering;

use roaring::RoaringTreemap;

use crate::error::Result;
use crate::error::VectorError;
use crate::types::ChunkSlot;
use crate::types::DistanceMetric;
use crate::types::ScoredDocument;

use super::adaptive_ef::{AdaptiveEfPolicy, AdaptiveEfStateMachine, AdaptiveEfStats};
use super::arena::BacklinkTable;
use super::batch::{PreparedInsert, SearchContext};
use super::types::{Candidate, HnswIndex, HnswIndexCore};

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

impl HnswIndexCore {
    /// Insert-path entry point: takes its own `ReadView`. Searches that already
    /// hold one call [`Self::traverse`] instead.
    pub(super) fn search_layer_with_context(
        &self,
        query: &[f32],
        query_quantized: Option<&[u8]>,
        entry_points: &[usize],
        ef: usize,
        layer: usize,
        batch: LayerSearchBatch<'_>,
    ) -> Result<Vec<Candidate>> {
        let view = self.read_view()?;
        let mut ctx = view.ctx();
        ctx.prior_prepared = batch.prior_prepared;
        ctx.backlink_map = batch.backlink_map;
        self.traverse(
            &ctx,
            view.deleted(),
            SearchQuery {
                f32: query,
                sq8: query_quantized,
            },
            entry_points,
            ef,
            layer,
        )
    }

    /// Best-first search on one layer. Takes no graph lock itself (V-04).
    pub(super) fn traverse(
        &self,
        ctx: &SearchContext<'_>,
        deleted: &RoaringTreemap,
        query: SearchQuery<'_>,
        entry_points: &[usize],
        ef: usize,
        layer: usize,
    ) -> Result<Vec<Candidate>> {
        let SearchQuery {
            f32: query,
            sq8: query_quantized,
        } = query;
        let mut visited = new_fixed_hashset(ef.saturating_mul(4));
        let mut candidates = BinaryHeap::new();
        let mut results = BinaryHeap::new();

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

            let connections = self.resolve_connections(current.index, layer, ctx)?;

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

        let mut vec = results.into_vec();
        vec.sort_by(|a, b| a.distance.total_cmp(&b.distance));
        Ok(vec)
    }
}

impl HnswIndex {
    /// Performs an adaptive search (Ada-ef) on the HNSW index, dynamically adjusting search depth `ef`.
    pub fn search_adaptive(
        &self,
        query: &[f32],
        k: usize,
        policy: &AdaptiveEfPolicy,
    ) -> Result<Vec<ScoredDocument>> {
        self.search_adaptive_filtered(query, k, policy, None)
    }

    /// Performs an adaptive search (Ada-ef) with custom document filter predicate.
    pub fn search_adaptive_filtered(
        &self,
        query: &[f32],
        k: usize,
        policy: &AdaptiveEfPolicy,
        filter: Option<&(dyn Fn(ChunkSlot) -> bool + Send + Sync)>,
    ) -> Result<Vec<ScoredDocument>> {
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
    ) -> Result<(Vec<ScoredDocument>, AdaptiveEfStats)> {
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

        if k > crate::types::MAX_SEARCH_K {
            return Err(VectorError::InvalidInput(format!(
                "Requested k ({k}) exceeds maximum allowed search limit ({}).",
                crate::types::MAX_SEARCH_K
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

                let score = match self.inner.cold.config.distance_metric {
                    DistanceMetric::Cosine => 1.0 - final_dist,
                    DistanceMetric::Euclidean => 1.0 / (1.0 + final_dist),
                    DistanceMetric::DotProduct => -final_dist,
                };
                results.push(ScoredDocument::new(doc_id, score, final_dist));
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
    pub(crate) fn insert_sync(&self, id: ChunkSlot, embedding: &[f32]) -> Result<()> {
        self.ensure_valid_config()?;
        crate::distance::validate_vector(embedding)?;
        let _guard = self.inner.hot.write_mutex.lock();
        self.inner.do_insert(id, embedding, 1)
    }

    /// Synchroner Delete-Pfad für `VectorIndex` mit automatischem Neuaufbau ab
    /// `HNSW_REBUILD_DELETION_RATIO` (20 %, SPEC §8.3, `I-VEC-4`).
    pub(crate) fn delete_sync(&self, id: ChunkSlot) -> Result<()> {
        self.ensure_valid_config()?;
        {
            let _guard = self.inner.hot.write_mutex.lock();
            self.inner.do_delete(id)?;
        }
        if self.inner.is_rebuild_required() {
            self.inner.rebuild_sync()?;
        }
        Ok(())
    }

    /// Synchrone, rein lesende Suche mit `allowed: &RoaringBitmap` (Ring 0, `I-VEC-1`, `I-VEC-3`).
    pub(crate) fn search_allowed_sync(
        &self,
        query: &[f32],
        k: usize,
        allowed: &roaring::RoaringBitmap,
        ef: Option<usize>,
    ) -> Result<Vec<(crate::types::ChunkSlot, f32)>> {
        self.ensure_valid_config()?;
        if query.len() != self.inner.cold.config.dimension {
            return Err(VectorError::DimensionMismatch {
                expected: self.inner.cold.config.dimension,
                actual: query.len(),
            });
        }
        crate::distance::validate_vector(query)?;

        if k == 0 || allowed.is_empty() {
            return Ok(Vec::new());
        }

        let view = self.inner.read_view()?;
        let mut ep = view.entry_points();
        if ep.is_empty() {
            return Ok(Vec::new());
        }
        let max_layer =
            crate::casting::u64_to_usize(self.inner.hot.max_layer.load(Ordering::SeqCst))?;
        let ctx = view.ctx();
        let deleted = view.deleted();

        #[cfg(test)]
        self.inner.hot.run_before_traversal_hook();

        for layer in (1..=max_layer).rev() {
            let res = self.inner.traverse(
                &ctx,
                deleted,
                SearchQuery {
                    f32: query,
                    sq8: None,
                },
                &ep,
                1,
                layer,
            )?;
            if let Some(best) = res.first() {
                ep = vec![best.index];
            }
        }

        if let Some(ram_ep) = self.inner.hot.get_ram_entry_point() {
            if !ep.contains(&ram_ep) {
                ep.push(ram_ep);
            }
        }

        let ef_search = ef.unwrap_or(self.inner.cold.config.ef_search).max(k);
        let candidates = self.inner.traverse(
            &ctx,
            deleted,
            SearchQuery {
                f32: query,
                sq8: None,
            },
            &ep,
            ef_search,
            0,
        )?;

        let nodes = view.nodes();
        let mmap_node_count = view.mmap_node_count();
        let mut results = Vec::with_capacity(k);

        for c in candidates {
            let ram_node = match c.index.checked_sub(mmap_node_count) {
                Some(ram_idx) => Some(nodes.get(ram_idx).ok_or_else(|| {
                    VectorError::Index(format!("HNSW candidate node missing at index {}", c.index))
                })?),
                None => None,
            };
            if ram_node.is_some_and(|node| node.committed_tx == 0) {
                continue;
            }
            if deleted.contains(c.index as u64) {
                continue;
            }
            let doc_id = match ram_node {
                Some(node) => node.doc_id,
                None => self.inner.resolve_doc_id(c.index, &ctx)?,
            };
            let slot_u32 = doc_id.as_u32();
            if !allowed.contains(slot_u32) {
                continue;
            }
            results.push((crate::types::ChunkSlot(slot_u32), c.distance));
            if results.len() >= k {
                break;
            }
        }

        results.sort_by(|a, b| a.1.total_cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
        results.truncate(k);
        Ok(results)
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
    ) -> Result<Vec<ScoredDocument>> {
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
        if k > crate::types::MAX_SEARCH_K {
            return Err(VectorError::InvalidInput(format!(
                "Requested k ({k}) exceeds maximum allowed search limit ({}). \
                 Use Collection::query() with appropriate k bounds.",
                crate::types::MAX_SEARCH_K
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

            let score = match self.inner.cold.config.distance_metric {
                DistanceMetric::Cosine => 1.0 - final_dist,
                DistanceMetric::Euclidean => 1.0 / (1.0 + final_dist),
                DistanceMetric::DotProduct => -final_dist,
            };
            results.push(ScoredDocument::new(doc_id, score, final_dist));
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
