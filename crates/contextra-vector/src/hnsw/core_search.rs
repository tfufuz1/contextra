use crate::fixed_hasher::new_fixed_hashset;
use std::borrow::Cow;
use std::cmp::Reverse;
use std::collections::BinaryHeap;
use std::sync::atomic::Ordering;

use crate::error::Result;
use crate::error::VectorError;
use crate::types::DistanceMetric;
use crate::types::DocId;
use crate::types::ScoredDocument;

use super::adaptive_ef::{AdaptiveEfPolicy, AdaptiveEfStateMachine, AdaptiveEfStats};
use super::arena::BacklinkTable;
use super::batch::{PreparedInsert, SearchContext};
use super::types::{Candidate, HnswIndex, HnswIndexCore, VectorData};

#[derive(Clone, Copy, Default)]
pub(super) struct LayerSearchBatch<'a> {
    pub(super) prior_prepared: &'a [PreparedInsert],
    pub(super) backlink_map: Option<&'a BacklinkTable>,
}

impl HnswIndexCore {
    pub(super) fn search_layer(
        &self,
        query: &[f32],
        query_quantized: Option<&[u8]>,
        entry_points: &[usize],
        ef: usize,
        layer: usize,
    ) -> Result<Vec<Candidate>> {
        self.search_layer_with_context(
            query,
            query_quantized,
            entry_points,
            ef,
            layer,
            LayerSearchBatch::default(),
        )
    }

    pub(super) fn search_layer_with_context(
        &self,
        query: &[f32],
        query_quantized: Option<&[u8]>,
        entry_points: &[usize],
        ef: usize,
        layer: usize,
        batch: LayerSearchBatch<'_>,
    ) -> Result<Vec<Candidate>> {
        let prior_prepared = batch.prior_prepared;
        let backlink_map = batch.backlink_map;
        let nodes_guard = self.hot.nodes.read();
        let mmap_guard = self.cold.mmap_index.read();
        let mmap_node_count = mmap_guard
            .as_ref()
            .map(|m| crate::casting::u64_to_usize(m.header().node_count()))
            .transpose()?
            .unwrap_or(0);

        let q_guard = if self.cold.config.quantize {
            Some(self.cold.quantizer.read())
        } else {
            None
        };
        let q_ref = q_guard.as_ref().and_then(|g| g.as_ref());

        let ctx = SearchContext {
            nodes: &nodes_guard,
            mmap: mmap_guard.as_ref(),
            mmap_node_count,
            prior_prepared,
            backlink_map,
            quantizer: q_ref.map(Cow::Borrowed),
            arena: &self.hot.arena,
        };

        let mut visited = new_fixed_hashset(ef.saturating_mul(4));
        let mut candidates = BinaryHeap::new();
        let mut results = BinaryHeap::new();

        #[cfg(feature = "partial-index-rebuild")]
        let mut visited_node_ids = Vec::new();

        for &ep in entry_points {
            if visited.insert(ep) {
                #[cfg(feature = "partial-index-rebuild")]
                visited_node_ids.push(ep as u64);

                let dist = self.resolve_dist(ep, query, query_quantized, &ctx)?;
                let cand = Candidate {
                    index: ep,
                    distance: dist,
                };
                candidates.push(Reverse(cand));
                results.push(cand);
            }
        }

        let deleted_snapshot = self.cold.deleted_nodes.read();

        while let Some(Reverse(current)) = candidates.pop() {
            if let Some(worst_result) = results.peek() {
                if current.distance > worst_result.distance && results.len() >= ef {
                    break;
                }
            }

            let connections = self.resolve_connections(current.index, layer, &ctx)?;
            let mut has_dead_neighbors = false;

            for &neighbor_u32 in connections.iter() {
                let neighbor = neighbor_u32 as usize;
                if deleted_snapshot.contains(neighbor as u64) {
                    self.cold.visited_dead_nodes.fetch_add(1, Ordering::Relaxed);
                    has_dead_neighbors = true;
                }
                if visited.insert(neighbor) {
                    #[cfg(feature = "partial-index-rebuild")]
                    visited_node_ids.push(neighbor as u64);

                    let dist = self.resolve_dist(neighbor, query, query_quantized, &ctx)?;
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

            if has_dead_neighbors && current.index >= mmap_node_count {
                let ram_idx = current.index - mmap_node_count;
                let seq_log = self.cold.seq_log.read();
                let min_retention_seq = seq_log.min_retention_seq();
                let m = self.cold.config.m;
                let layer_slice = self.hot.arena.get_ram_node_connections(ram_idx, layer, m);
                let mut kept = Vec::with_capacity(layer_slice.len());
                for &neighbor_u32 in &layer_slice {
                    if !deleted_snapshot.contains(neighbor_u32 as u64) {
                        kept.push(neighbor_u32);
                    } else if let Some(min_ret_seq) = min_retention_seq {
                        let neighbor_idx = neighbor_u32 as usize;
                        if neighbor_idx >= mmap_node_count {
                            let neighbor_ram_idx = neighbor_idx - mmap_node_count;
                            if let Some(neighbor_node) = nodes_guard.get(neighbor_ram_idx) {
                                if let Some(del_seq) = seq_log.deletion_seq(neighbor_node.doc_id) {
                                    if del_seq >= min_ret_seq {
                                        kept.push(neighbor_u32);
                                    }
                                }
                            }
                        }
                    }
                }
                self.hot
                    .arena
                    .try_relink_pruned_neighbors(ram_idx, layer, m, &kept);
            }
        }
        #[cfg(feature = "partial-index-rebuild")]
        if layer == 0 && !visited_node_ids.is_empty() {
            if let Some(ref tracker) = self.cold.traversal_tracker {
                tracker.write().record_traversal(visited_node_ids);
            }
        }

        let mut vec = results.into_vec();
        vec.sort_by(|a, b| a.distance.total_cmp(&b.distance));
        Ok(vec)
    }
}

impl HnswIndex {
    pub(super) async fn search_filtered_internal(
        &self,
        query: &[f32],
        k: usize,
        filter: Option<&(dyn Fn(DocId) -> bool + Send + Sync)>,
        snapshot_seq: Option<u64>,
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
        let query_quantized = if self.inner.cold.config.quantize {
            self.inner
                .cold
                .quantizer
                .read()
                .as_ref()
                .map(|q| q.quantize(query))
                .transpose()?
        } else {
            None
        };

        let mut ep = Vec::new();
        if let Some(global_ep) = self.inner.hot.get_entry_point() {
            ep.push(global_ep);
        }
        if let Some(ram_ep) = self.inner.hot.get_ram_entry_point() {
            if !ep.contains(&ram_ep) {
                ep.push(ram_ep);
            }
        }

        if ep.is_empty() {
            let nodes = self.inner.hot.nodes.read();
            let deleted = self.inner.cold.deleted_nodes.read();
            let mmap_guard = self.inner.cold.mmap_index.read();
            let mmap_node_count = mmap_guard
                .as_ref()
                .map(|m| crate::casting::u64_to_usize(m.header().node_count()))
                .transpose()?
                .unwrap_or(0);
            let total = mmap_node_count + nodes.len();
            for i in 0..total {
                if !deleted.contains(i as u64) {
                    ep.push(i);
                    self.inner.hot.set_entry_point(Some(i));
                    break;
                }
            }
        }

        let mut filter_eps = Vec::new();
        if let Some(f) = filter {
            let nodes = self.inner.hot.nodes.read();
            let deleted = self.inner.cold.deleted_nodes.read();
            let mmap_guard = self.inner.cold.mmap_index.read();
            let mmap_node_count = mmap_guard
                .as_ref()
                .map(|m| crate::casting::u64_to_usize(m.header().node_count()))
                .transpose()?
                .unwrap_or(0);
            let q_guard = if self.inner.cold.config.quantize {
                Some(self.inner.cold.quantizer.read())
            } else {
                None
            };
            let q_ref = q_guard.as_ref().and_then(|g| g.as_ref());
            let ctx = SearchContext {
                nodes: &nodes,
                mmap: mmap_guard.as_ref(),
                mmap_node_count,
                prior_prepared: &[],
                backlink_map: None,
                quantizer: q_ref.map(Cow::Borrowed),
                arena: &self.inner.hot.arena,
            };

            let factor = if self.inner.cold.config.quantize {
                4
            } else {
                2
            };
            let max_filter_eps = self.inner.cold.config.ef_search.max(k) * factor;

            let total_nodes = mmap_node_count + nodes.len();
            for i in (0..total_nodes).rev() {
                if !ep.contains(&(i as _)) {
                    if snapshot_seq.is_none() && deleted.contains(i as u64) {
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
            let best = self
                .inner
                .search_layer(query, query_quantized.as_deref(), &ep, 1, layer)?;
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
        let candidates = self
            .inner
            .search_layer(query, query_quantized.as_deref(), &ep, ef, 0)?;

        #[cfg(test)]
        {
            let hook = self.inner.hot.after_traversal_hook.lock().take();
            if let Some(hook) = hook {
                hook();
            }
        }

        let score = self.inner.connectivity_score();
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

        let nodes = self.inner.hot.nodes.read();
        let deleted = self.inner.cold.deleted_nodes.read();
        // Candidate indices are global: `[0, mmap_node_count)` lives in the mmap
        // tier, everything above is `nodes[index - mmap_node_count]` (N9-VECTOR-3).
        let mmap_guard = self.inner.cold.mmap_index.read();
        let mmap_node_count = mmap_guard
            .as_ref()
            .map(|m| crate::casting::u64_to_usize(m.header().node_count()))
            .transpose()?
            .unwrap_or(0);
        let q_guard = if self.inner.cold.config.quantize {
            Some(self.inner.cold.quantizer.read())
        } else {
            None
        };
        let ctx = SearchContext {
            nodes: &nodes,
            mmap: mmap_guard.as_ref(),
            mmap_node_count,
            prior_prepared: &[],
            backlink_map: None,
            quantizer: q_guard.as_ref().and_then(|g| g.as_ref()).map(Cow::Borrowed),
            arena: &self.inner.hot.arena,
        };

        let seq_log_guard = if snapshot_seq.is_some() {
            Some(self.inner.cold.seq_log.read())
        } else {
            None
        };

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

            if let Some(snap_seq) = snapshot_seq {
                if let Some(ref seq_log) = seq_log_guard {
                    if !seq_log.is_visible(doc_id, snap_seq) {
                        continue;
                    }
                }
            } else if deleted.contains(c.index as u64) {
                continue;
            }

            if let Some(f) = filter {
                if !f(doc_id) {
                    continue;
                }
            }

            let final_dist = if self.inner.cold.config.quantize {
                match ram_node.map(|node| &node.vector) {
                    Some(VectorData::U8(v)) => {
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

    /// Performs an adaptive search (Ada-ef) on the HNSW index, dynamically adjusting search depth `ef`.
    pub async fn search_adaptive(
        &self,
        query: &[f32],
        k: usize,
        policy: &AdaptiveEfPolicy,
    ) -> Result<Vec<ScoredDocument>> {
        self.search_adaptive_filtered(query, k, policy, None).await
    }

    /// Performs an adaptive search (Ada-ef) with custom document filter predicate.
    pub async fn search_adaptive_filtered(
        &self,
        query: &[f32],
        k: usize,
        policy: &AdaptiveEfPolicy,
        filter: Option<&(dyn Fn(DocId) -> bool + Send + Sync)>,
    ) -> Result<Vec<ScoredDocument>> {
        let (docs, _stats) = self
            .search_adaptive_with_stats(query, k, policy, filter)
            .await?;
        Ok(docs)
    }

    /// Performs an adaptive search (Ada-ef) returning scored documents along with execution statistics.
    pub async fn search_adaptive_with_stats(
        &self,
        query: &[f32],
        k: usize,
        policy: &AdaptiveEfPolicy,
        filter: Option<&(dyn Fn(DocId) -> bool + Send + Sync)>,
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
        let query_quantized = if self.inner.cold.config.quantize {
            self.inner
                .cold
                .quantizer
                .read()
                .as_ref()
                .map(|q| q.quantize(query))
                .transpose()?
        } else {
            None
        };

        let mut ep = Vec::new();
        if let Some(global_ep) = self.inner.hot.get_entry_point() {
            ep.push(global_ep);
        }
        if let Some(ram_ep) = self.inner.hot.get_ram_entry_point() {
            if !ep.contains(&ram_ep) {
                ep.push(ram_ep);
            }
        }

        if ep.is_empty() {
            let nodes = self.inner.hot.nodes.read();
            let deleted = self.inner.cold.deleted_nodes.read();
            let mmap_guard = self.inner.cold.mmap_index.read();
            let mmap_node_count = mmap_guard
                .as_ref()
                .map(|m| crate::casting::u64_to_usize(m.header().node_count()))
                .transpose()?
                .unwrap_or(0);
            let total = mmap_node_count + nodes.len();
            for i in 0..total {
                if !deleted.contains(i as u64) {
                    ep.push(i);
                    self.inner.hot.set_entry_point(Some(i));
                    break;
                }
            }
        }

        let nodes = self.inner.hot.nodes.read();
        let deleted = self.inner.cold.deleted_nodes.read();

        let mut filter_eps = Vec::new();
        if let Some(f) = filter {
            let mmap_guard = self.inner.cold.mmap_index.read();
            let mmap_node_count = mmap_guard
                .as_ref()
                .map(|m| crate::casting::u64_to_usize(m.header().node_count()))
                .transpose()?
                .unwrap_or(0);
            let q_guard = if self.inner.cold.config.quantize {
                Some(self.inner.cold.quantizer.read())
            } else {
                None
            };
            let q_ref = q_guard.as_ref().and_then(|g| g.as_ref());
            let ctx = SearchContext {
                nodes: &nodes,
                mmap: mmap_guard.as_ref(),
                mmap_node_count,
                prior_prepared: &[],
                backlink_map: None,
                quantizer: q_ref.map(Cow::Borrowed),
                arena: &self.inner.hot.arena,
            };

            let factor = if self.inner.cold.config.quantize {
                4
            } else {
                2
            };
            let max_filter_eps = policy.max_ef.max(k) * factor;

            let total_nodes = mmap_node_count + nodes.len();
            for i in (0..total_nodes).rev() {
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
            let best = self
                .inner
                .search_layer(query, query_quantized.as_deref(), &ep, 1, layer)?;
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

            let candidates =
                self.inner
                    .search_layer(query, query_quantized.as_deref(), &ep, ef, 0)?;

            let mmap_guard = self.inner.cold.mmap_index.read();
            let mmap_node_count = mmap_guard
                .as_ref()
                .map(|m| crate::casting::u64_to_usize(m.header().node_count()))
                .transpose()?
                .unwrap_or(0);
            let q_guard = if self.inner.cold.config.quantize {
                Some(self.inner.cold.quantizer.read())
            } else {
                None
            };
            let q_ref = q_guard.as_ref().and_then(|g| g.as_ref());
            let ctx = SearchContext {
                nodes: &nodes,
                mmap: mmap_guard.as_ref(),
                mmap_node_count,
                prior_prepared: &[],
                backlink_map: None,
                quantizer: q_ref.map(Cow::Borrowed),
                arena: &self.inner.hot.arena,
            };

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

            let top_k_ids: Vec<DocId> = results.iter().map(|sd| sd.doc_id).collect();

            if state_machine.step(&top_k_ids) {
                break results;
            }
        };

        let score = self.inner.connectivity_score();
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
