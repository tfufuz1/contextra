use roaring::RoaringTreemap;
use std::borrow::Cow;
use std::collections::{BTreeMap, BTreeSet, VecDeque};
use std::sync::atomic::Ordering;

use crate::error::Result;
use crate::error::VectorError;
use crate::types::DocId;

use super::arena::HnswArena;
use super::batch::{PreparedInsert, SearchContext};
use super::sq8_bias::Sq8Bias;
use super::types::{Candidate, HnswIndex, HnswIndexCore, RebuildGuard, RebuildStatus, VectorData};

fn get_last_rebuild_nanos(core: &HnswIndexCore) -> Option<u64> {
    let val = core.cold.last_rebuild_nanos.load(Ordering::Acquire);
    if val == 0 {
        None
    } else {
        Some(val)
    }
}

fn set_last_rebuild_nanos(core: &HnswIndexCore, nanos: u64) {
    core.cold.last_rebuild_nanos.store(nanos, Ordering::Release);
}

impl HnswIndexCore {
    pub fn rebuild_status(&self) -> RebuildStatus {
        if self.hot.rebuilding.load(Ordering::SeqCst) {
            RebuildStatus::Running
        } else {
            RebuildStatus::Idle
        }
    }

    pub fn wait_for_rebuild_blocking(
        &self,
        timeout: std::time::Duration,
        _clock: &dyn crate::types::Clock,
    ) -> bool {
        if !self.hot.rebuilding.load(Ordering::Acquire) {
            return true;
        }
        let mut guard = self.hot.rebuild_mutex.lock();
        while self.hot.rebuilding.load(Ordering::Acquire) {
            let res = self.hot.rebuild_condvar.wait_for(&mut guard, timeout);
            if res.timed_out() {
                return !self.hot.rebuilding.load(Ordering::Acquire);
            }
        }
        true
    }

    pub fn wait_for_rebuild(&self) -> bool {
        let clock = self.cold.clock.read().clone();
        self.wait_for_rebuild_with_clock(clock.as_ref())
    }

    pub fn wait_for_rebuild_with_clock(&self, clock: &dyn crate::types::Clock) -> bool {
        self.wait_for_rebuild_blocking(std::time::Duration::from_secs(60), clock)
    }

    pub fn wait_for_rebuild_with_timeout(&self, timeout: std::time::Duration) -> bool {
        let clock = self.cold.clock.read().clone();
        self.wait_for_rebuild_blocking(timeout, clock.as_ref())
    }

    pub fn wait_for_rebuild_with_timeout_and_clock(
        &self,
        timeout: std::time::Duration,
        clock: &dyn crate::types::Clock,
    ) -> bool {
        self.wait_for_rebuild_blocking(timeout, clock)
    }

    /// Assigns a random layer for node insertion using geometric distribution.
    ///
    /// Governance Rule P28 Compliance:
    /// Uhrzeit und Zufall im Produktionscode muessen ausschliesslich über injizierte
    /// Ports (`Rng` aus `contextra-ports`) bezogen werden. Diese Methode bezieht den
    /// Pseudozufallswert direkt ueber `self.cold.rng.read()`.
    pub(super) fn random_layer(&self) -> usize {
        let r = self.cold.rng.next_f64();
        let r_clamped = r.max(f64::from(f32::EPSILON));
        let layer_f64 = (-r_clamped.ln() * self.hot.ml).max(0.0);
        let layer = crate::casting::f64_to_usize(layer_f64).unwrap_or(32);
        layer.min(32)
    }

    fn compute_distance_with_data(
        &self,
        query_exact: &[f32],
        query_quantized: Option<&[u8]>,
        data: &VectorData,
        quantizer_opt: Option<&crate::quantize::ScalarQuantizer>,
    ) -> Result<f32> {
        match data {
            VectorData::F32(v) => crate::distance::compute_distance_trusted(
                query_exact,
                v,
                self.cold.config.distance_metric,
            ),
            VectorData::U8(v) => {
                let guard;
                let q = if let Some(q_ref) = quantizer_opt {
                    q_ref
                } else {
                    guard = self.cold.quantizer.read();
                    guard.as_ref().ok_or_else(|| {
                        crate::error::VectorError::Index("Quantizer not trained".into())
                    })?
                };
                if let Some(qq) = query_quantized {
                    q.symmetric_dist(qq, v, self.cold.config.distance_metric)
                } else {
                    q.asymmetric_dist(query_exact, v, self.cold.config.distance_metric)
                }
            }
        }
    }

    fn compute_distance_with_mmap(
        &self,
        query_exact: &[f32],
        query_quantized: Option<&[u8]>,
        mmap: &crate::persistence::MmapIndex,
        record: &crate::persistence::NodeRecord,
        quantizer_opt: Option<&crate::quantize::ScalarQuantizer>,
    ) -> Result<f32> {
        let vector_bytes = mmap.get_vector(record)?;
        if mmap.header().is_quantized() {
            let guard;
            let q = if let Some(q_ref) = quantizer_opt {
                q_ref
            } else {
                guard = self.cold.quantizer.read();
                guard.as_ref().ok_or_else(|| {
                    crate::error::VectorError::Index("Quantizer not trained".into())
                })?
            };
            if let Some(qq) = query_quantized {
                q.symmetric_dist(qq, vector_bytes, self.cold.config.distance_metric)
            } else {
                q.asymmetric_dist(query_exact, vector_bytes, self.cold.config.distance_metric)
            }
        } else {
            crate::distance::compute_distance_f32_bytes_trusted(
                query_exact,
                vector_bytes,
                self.cold.config.distance_metric,
            )
        }
    }

    fn compute_symmetric_distance(&self, data_a: &VectorData, data_b: &VectorData) -> Result<f32> {
        match (data_a, data_b) {
            (VectorData::F32(a), VectorData::F32(b)) => {
                crate::distance::compute_distance_trusted(a, b, self.cold.config.distance_metric)
            }
            (VectorData::U8(a), VectorData::U8(b)) => {
                let guard = self.cold.quantizer.read();
                guard
                    .as_ref()
                    .ok_or_else(|| {
                        crate::error::VectorError::Index("Quantizer not trained".into())
                    })?
                    .symmetric_dist(a, b, self.cold.config.distance_metric)
            }
            _ => Err(VectorError::Index(
                "Mixed vector representations (F32/U8) are not supported".into(),
            )),
        }
    }

    pub(super) fn resolve_dist(
        &self,
        idx: usize,
        query: &[f32],
        query_q: Option<&[u8]>,
        ctx: &SearchContext,
    ) -> Result<f32> {
        let q_ref = ctx.quantizer.as_deref();
        let base_batch_idx = ctx.mmap_node_count + ctx.nodes.len();
        if idx >= base_batch_idx {
            let prepared_offset = idx - base_batch_idx;
            if let Some(prepared) = ctx.prior_prepared.get(prepared_offset) {
                return self.compute_distance_with_data(
                    query,
                    query_q,
                    &prepared.vector_data,
                    q_ref,
                );
            }
        }
        if let Some(mmap) = ctx.mmap {
            if idx < ctx.mmap_node_count {
                let record = mmap.get_node_record(idx)?;
                return self.compute_distance_with_mmap(query, query_q, mmap, &record, q_ref);
            }
        }
        let ram_idx = idx.saturating_sub(ctx.mmap_node_count);
        if let Some(node) = ctx.nodes.get(ram_idx) {
            return self.compute_distance_with_data(query, query_q, &node.vector, q_ref);
        }
        Ok(f32::MAX)
    }

    pub(super) fn resolve_doc_id(&self, idx: usize, ctx: &SearchContext) -> Result<DocId> {
        let base_batch_idx = ctx.mmap_node_count + ctx.nodes.len();
        if idx >= base_batch_idx {
            let prepared_offset = idx - base_batch_idx;
            if let Some(prepared) = ctx.prior_prepared.get(prepared_offset) {
                return Ok(prepared.doc_id);
            }
        }
        if let Some(mmap) = ctx.mmap {
            if idx < ctx.mmap_node_count {
                let record = mmap.get_node_record(idx)?;
                return Ok(DocId::new(record.doc_id));
            }
        }
        let ram_idx = idx.saturating_sub(ctx.mmap_node_count);
        if let Some(node) = ctx.nodes.get(ram_idx) {
            return Ok(node.doc_id);
        }
        Err(VectorError::Index(format!(
            "Node doc_id not found for index {idx}"
        )))
    }

    fn resolve_vector_data_with_batch(
        &self,
        idx: usize,
        ctx: &SearchContext,
        pending_idx: usize,
        pending_vector: &VectorData,
        prior_prepared: &[PreparedInsert],
    ) -> Result<VectorData> {
        if idx == pending_idx {
            return Ok(pending_vector.clone());
        }

        let ram_nodes_count = ctx.nodes.len();
        let base_batch_idx = ctx.mmap_node_count + ram_nodes_count;

        if idx >= base_batch_idx {
            let prepared_offset = idx - base_batch_idx;
            if let Some(prepared) = prior_prepared.get(prepared_offset) {
                return Ok(prepared.vector_data.clone());
            }
        }

        if let Some(mmap) = ctx.mmap {
            if idx < ctx.mmap_node_count {
                let record = mmap.get_node_record(idx)?;
                let bytes = mmap.get_vector(&record)?;
                return if mmap.header().is_quantized() {
                    Ok(VectorData::U8(bytes.to_vec()))
                } else {
                    let expected_bytes = self
                        .cold
                        .config
                        .dimension
                        .checked_mul(4)
                        .ok_or_else(|| VectorError::Index("Dimension overflow".into()))?;
                    let slice = bytes
                        .get(..expected_bytes)
                        .ok_or_else(|| VectorError::Index("Corrupt f32 in mmap vector".into()))?;
                    let mut v = Vec::with_capacity(self.cold.config.dimension);
                    for chunk in slice.chunks_exact(4) {
                        let arr: [u8; 4] = chunk
                            .try_into()
                            .map_err(|_| VectorError::Index("Corrupt f32 in mmap vector".into()))?;
                        v.push(f32::from_le_bytes(arr));
                    }
                    Ok(VectorData::F32(v))
                };
            }
            let local_idx = idx
                .checked_sub(ctx.mmap_node_count)
                .ok_or_else(|| VectorError::Index("Invalid mmap node offset".into()))?;
            return ctx
                .nodes
                .get(local_idx)
                .map(|n| n.vector.clone())
                .ok_or_else(|| VectorError::Index("Invalid node index in batch".into()));
        }

        if let Some(node) = ctx.nodes.get(idx) {
            return Ok(node.vector.clone());
        }

        Err(VectorError::Index(format!(
            "Invalid node index {} in resolve_vector_data_with_batch",
            idx
        )))
    }

    pub(super) fn compute_symmetric_distance_hybrid_with_batch(
        &self,
        idx_a: usize,
        idx_b: usize,
        ctx: &SearchContext,
        pending_idx: usize,
        pending_vector: &VectorData,
        prior_prepared: &[PreparedInsert],
    ) -> Result<f32> {
        let data_a = self.resolve_vector_data_with_batch(
            idx_a,
            ctx,
            pending_idx,
            pending_vector,
            prior_prepared,
        )?;
        let data_b = self.resolve_vector_data_with_batch(
            idx_b,
            ctx,
            pending_idx,
            pending_vector,
            prior_prepared,
        )?;
        self.compute_symmetric_distance(&data_a, &data_b)
    }

    pub(super) fn select_neighbors_heuristic_with_batch(
        &self,
        ctx: &SearchContext,
        candidates: &[Candidate],
        m: usize,
        pending_idx: usize,
        pending_vector: &VectorData,
        prior_prepared: &[PreparedInsert],
    ) -> Result<Vec<u32>> {
        if candidates.is_empty() {
            return Ok(Vec::new());
        }
        if candidates.len() <= m {
            return candidates
                .iter()
                .map(|c| crate::casting::to_u32(c.index))
                .collect();
        }

        let distances: Vec<f32> = candidates.iter().map(|c| c.distance).collect();
        let mean = distances.iter().sum::<f32>() / distances.len() as f32;
        let variance =
            distances.iter().map(|d| (d - mean).powi(2)).sum::<f32>() / distances.len() as f32;
        let std_dev = variance.sqrt();

        let relaxation = if self.cold.config.quantize {
            (0.1 * (1.0 / (1.0 + std_dev))).clamp(0.02, 0.2)
        } else {
            0.0
        };

        let mut result: Vec<Candidate> = Vec::with_capacity(m);
        let mut sorted_cands = candidates.to_vec();
        sorted_cands.sort_by(|a, b| {
            a.distance
                .total_cmp(&b.distance)
                .then_with(|| a.index.cmp(&b.index))
        });

        for closest in sorted_cands {
            if result.len() >= m {
                break;
            }
            let mut keep = true;
            for selected in &result {
                let dist_between = self.compute_symmetric_distance_hybrid_with_batch(
                    closest.index,
                    selected.index,
                    ctx,
                    pending_idx,
                    pending_vector,
                    prior_prepared,
                )?;

                if closest.distance > dist_between * (1.0 + relaxation) {
                    keep = false;
                    break;
                }
            }
            if keep {
                result.push(closest);
            }
        }

        let min_neighbors = m / 2;
        if result.len() < min_neighbors && candidates.len() >= min_neighbors {
            let mut fallback = result;
            let mut sorted_fallback = candidates.to_vec();
            sorted_fallback.sort_by(|a, b| {
                a.distance
                    .total_cmp(&b.distance)
                    .then_with(|| a.index.cmp(&b.index))
            });

            for cand in sorted_fallback {
                if (fallback.len() >= m
                    || (fallback.len() >= min_neighbors && !fallback.is_empty()))
                    && fallback.len() >= min_neighbors
                {
                    break;
                }
                if !fallback.iter().any(|c| c.index == cand.index) {
                    fallback.push(cand);
                }
            }
            return fallback
                .iter()
                .map(|c| crate::casting::to_u32(c.index))
                .collect();
        }

        result
            .iter()
            .map(|c| crate::casting::to_u32(c.index))
            .collect()
    }

    pub(super) fn do_delete(&self, id: DocId) -> Result<()> {
        let node_idx = self.hot.doc_to_node.write().remove(&id.inner());
        if let Some(idx) = node_idx {
            self.cold.deleted_nodes.write().insert(idx as u64);
            self.hot.deleted_count.fetch_add(1, Ordering::SeqCst);

            let ep_val = self.hot.get_entry_point();
            let ram_ep_val = self.hot.get_ram_entry_point();

            if ep_val == Some(idx) || ram_ep_val == Some(idx) {
                let nodes = self.hot.nodes.read();
                let deleted = self.cold.deleted_nodes.read();
                let mmap_guard = self.cold.mmap_index.read();
                let mmap_node_count = mmap_guard
                    .as_ref()
                    .and_then(|m| usize::try_from(m.header().node_count()).ok())
                    .unwrap_or(0);

                let mut best_node = None;
                let mut best_ram_node = None;
                let mut max_layer = 0;
                let mut max_ram_layer = 0;

                if let Some(mmap) = mmap_guard.as_ref() {
                    for i in 0..mmap_node_count {
                        if i != idx && !deleted.contains(i as u64) {
                            let record = match mmap.get_node_record(i) {
                                Ok(r) => r,
                                Err(_) => continue,
                            };
                            let rec_layer = record.max_layer as usize;
                            if rec_layer > max_layer
                                || (rec_layer == max_layer && best_node.is_none_or(|b| i < b))
                            {
                                max_layer = rec_layer;
                                best_node = Some(i);
                            }
                        }
                    }
                }

                for (i, node) in nodes.iter().enumerate() {
                    let global_idx = mmap_node_count + i;
                    if global_idx != idx && !deleted.contains(global_idx as u64) {
                        if node.max_layer > max_layer
                            || (node.max_layer == max_layer
                                && best_node.is_none_or(|b| global_idx < b))
                        {
                            max_layer = node.max_layer;
                            best_node = Some(global_idx);
                        }
                        if node.max_layer > max_ram_layer
                            || (node.max_layer == max_ram_layer
                                && best_ram_node.is_none_or(|b| global_idx < b))
                        {
                            max_ram_layer = node.max_layer;
                            best_ram_node = Some(global_idx);
                        }
                    }
                }

                if ep_val == Some(idx) {
                    self.hot.set_entry_point(best_node);
                    if let Some(new_idx) = best_node {
                        let node_max_layer = if let Some(mmap) = mmap_guard.as_ref() {
                            if new_idx < mmap_node_count {
                                mmap.get_node_record(new_idx)
                                    .map(|r| r.max_layer as usize)
                                    .unwrap_or(0)
                            } else {
                                nodes
                                    .get(new_idx - mmap_node_count)
                                    .map(|n| n.max_layer)
                                    .unwrap_or(0)
                            }
                        } else {
                            nodes.get(new_idx).map(|n| n.max_layer).unwrap_or(0)
                        };
                        self.hot
                            .max_layer
                            .store(node_max_layer as u64, Ordering::SeqCst);
                    } else {
                        self.hot.max_layer.store(0, Ordering::SeqCst);
                    }
                }

                if ram_ep_val == Some(idx) {
                    self.hot.set_ram_entry_point(best_ram_node);
                }
            }
        }
        Ok(())
    }

    pub fn deleted_ratio(&self) -> f64 {
        1.0 - self.connectivity_score()
    }

    pub fn rebuild_count(&self) -> u64 {
        self.cold.rebuild_count.load(Ordering::SeqCst)
    }

    pub fn visited_dead_nodes(&self) -> u64 {
        self.cold.visited_dead_nodes.load(Ordering::SeqCst)
    }

    pub fn is_rebuild_required(&self) -> bool {
        if self.connectivity_score() < self.cold.config.rebuild_threshold {
            return true;
        }
        if self.cold.config.quantize {
            if let Some(q) = self.cold.quantizer.read().as_ref() {
                if q.is_rebuild_required(self.cold.config.quantizer_drift_threshold) {
                    return true;
                }
            }
        }
        false
    }

    pub fn rebuild(&self) -> Result<()> {
        self.rebuild_sync()
    }

    pub fn rebuild_with_clock(&self, clock: &dyn crate::types::Clock) -> Result<()> {
        self.rebuild_sync_with_clock(clock)
    }

    pub fn rebuild_sync(&self) -> Result<()> {
        let clock = self.cold.clock.read().clone();
        self.rebuild_sync_with_clock(clock.as_ref())
    }

    pub fn rebuild_sync_with_clock(&self, clock: &dyn crate::types::Clock) -> Result<()> {
        let now_nanos = clock.monotonic_nanos();
        {
            if let Some(last_nanos) = get_last_rebuild_nanos(self) {
                let elapsed_nanos = now_nanos.saturating_sub(last_nanos);
                let elapsed = std::time::Duration::from_nanos(elapsed_nanos);
                let consecutive = self.cold.consecutive_rapid_rebuilds.load(Ordering::SeqCst);

                let cooldown = if consecutive == 0 {
                    self.cold.config.backoff_base_delay
                } else {
                    let shift = consecutive.saturating_sub(1).min(30);
                    let multiplier = 1u64.checked_shl(shift).unwrap_or(u64::MAX);
                    let multiplier_u32 = u32::try_from(multiplier).unwrap_or(u32::MAX);
                    let calc = self
                        .cold
                        .config
                        .backoff_base_delay
                        .saturating_mul(multiplier_u32);
                    calc.min(self.cold.config.backoff_max_delay)
                };

                if elapsed < cooldown {
                    let new_consecutive = self
                        .cold
                        .consecutive_rapid_rebuilds
                        .fetch_add(1, Ordering::SeqCst)
                        + 1;
                    let sink = self.cold.metrics_sink.read().clone();
                    sink.record_counter(
                        "vector_rebuild_backoff_suppressed_total",
                        1,
                        &[("reason", "rapid_rebuild")],
                    );

                    if new_consecutive >= self.cold.config.backoff_alert_threshold {
                        sink.record_counter(
                            "vector_rebuild_alarm_total",
                            1,
                            &[("reason", "excessive_rapid_rebuilds")],
                        );
                        tracing::warn!(
                            consecutive_rebuilds = new_consecutive,
                            cooldown_seconds = cooldown.as_secs_f64(),
                            "Excessive HNSW rebuilds triggered in rapid succession; suppressing rebuild due to backoff"
                        );
                    } else {
                        tracing::warn!(
                            cooldown_seconds = cooldown.as_secs_f64(),
                            "HNSW rebuild suppressed by backoff cooldown"
                        );
                    }

                    return Err(VectorError::Index(format!(
                        "Rebuild rate limited by backoff cooldown ({:?})",
                        cooldown
                    )));
                } else if elapsed >= self.cold.config.backoff_max_delay.saturating_mul(2) {
                    self.cold
                        .consecutive_rapid_rebuilds
                        .store(0, Ordering::SeqCst);
                }
            }
        }

        // Set rebuilding guard flag atomically.
        // Invariant (v17 K-02 / SSI-Determinism): Setting this flag exposes RebuildStatus::Running.
        // Concurrent `search_at` readers continue executing against the active index structure
        // with SnapshotPinGuard snapshot filtering intact until Phase 2 swap completes.
        // Verified by `crates/contextra-vector/tests/k02_snapshot_rebuild_determinism.rs` and
        // `crates/contextra-vector/tests/hnsw_rebuild_search_consistency.rs`.
        if self.hot.rebuilding.swap(true, Ordering::SeqCst) {
            tracing::debug!("HNSW rebuild already in progress, skipping");
            return Ok(());
        }
        let _guard = RebuildGuard(&self.hot.rebuilding, &self.hot.rebuild_condvar);

        tracing::info!("Starting HNSW index rebuild (Phase 1)");
        let start_nanos = clock.monotonic_nanos();

        let rebuild_res =
            self.rebuild_phase1_snapshot_and_build()
                .and_then(|(new_index, snapshot_tx)| {
                    tracing::info!(
                        "HNSW index rebuild Phase 1 completed, starting Phase 2 merge & swap"
                    );
                    self.rebuild_phase2_merge_and_swap(new_index, snapshot_tx)
                });

        let elapsed_secs =
            (clock.monotonic_nanos().saturating_sub(start_nanos) as f64) / 1_000_000_000.0;
        let sink = self.cold.metrics_sink.read().clone();

        if rebuild_res.is_ok() {
            self.cold.rebuild_count.fetch_add(1, Ordering::SeqCst);
            set_last_rebuild_nanos(self, clock.monotonic_nanos());
            self.cold
                .consecutive_rapid_rebuilds
                .store(0, Ordering::SeqCst);
            sink.record_histogram("vector_rebuild_duration_seconds", elapsed_secs, &[]);
            sink.record_counter("vector_rebuild_total", 1, &[("status", "success")]);
            tracing::info!("HNSW rebuild completed in {:.6}s", elapsed_secs);
        } else {
            sink.record_counter("vector_rebuild_total", 1, &[("status", "error")]);
        }

        rebuild_res
    }

    fn compute_node_distance(
        &self,
        idx_a: usize,
        idx_b: usize,
        ctx: &SearchContext<'_>,
    ) -> Result<f32> {
        if idx_a >= ctx.mmap_node_count && idx_b >= ctx.mmap_node_count {
            let ram_a = idx_a - ctx.mmap_node_count;
            let ram_b = idx_b - ctx.mmap_node_count;
            if let (Some(node_a), Some(node_b)) = (ctx.nodes.get(ram_a), ctx.nodes.get(ram_b)) {
                return match (&node_a.vector, &node_b.vector) {
                    (VectorData::F32(a), VectorData::F32(b)) => {
                        crate::distance::compute_distance_trusted(
                            a,
                            b,
                            self.cold.config.distance_metric,
                        )
                    }
                    (VectorData::U8(a), VectorData::U8(b)) => {
                        if let Some(q) = ctx.quantizer.as_deref() {
                            q.symmetric_dist(a, b, self.cold.config.distance_metric)
                        } else {
                            let guard = self.cold.quantizer.read();
                            guard
                                .as_ref()
                                .ok_or_else(|| VectorError::Index("Quantizer not trained".into()))?
                                .symmetric_dist(a, b, self.cold.config.distance_metric)
                        }
                    }
                    _ => Err(VectorError::Index(
                        "Mixed vector representations (F32/U8) are not supported".into(),
                    )),
                };
            }
        }
        let dummy = VectorData::F32(Vec::new());
        self.compute_symmetric_distance_hybrid_with_batch(
            idx_a,
            idx_b,
            ctx,
            usize::MAX,
            &dummy,
            &[],
        )
    }

    fn select_repaired_neighbors(
        &self,
        candidates: &mut Vec<Candidate>,
        max_m: usize,
        ctx: &SearchContext<'_>,
    ) -> Result<Vec<u32>> {
        if candidates.is_empty() || max_m == 0 {
            return Ok(Vec::new());
        }
        candidates.sort_by(|a, b| {
            a.distance
                .total_cmp(&b.distance)
                .then_with(|| a.index.cmp(&b.index))
        });
        if candidates.len() <= max_m {
            return candidates
                .iter()
                .map(|c| crate::casting::to_u32(c.index))
                .collect();
        }

        // Begrenzung des Diversitäts-Pools auf die engsten Kandidaten für vorhersagbare Laufzeit.
        let pool_cap = max_m.saturating_mul(2).max(64);
        if candidates.len() > pool_cap {
            candidates.truncate(pool_cap);
        }

        let relaxation = if self.cold.config.quantize {
            let distances_sum: f32 = candidates.iter().map(|c| c.distance).sum();
            let mean = distances_sum / candidates.len() as f32;
            let variance = candidates
                .iter()
                .map(|c| (c.distance - mean).powi(2))
                .sum::<f32>()
                / candidates.len() as f32;
            (0.1 * (1.0 / (1.0 + variance.sqrt()))).clamp(0.02, 0.2)
        } else {
            0.0
        };

        let mut selected: Vec<Candidate> = Vec::with_capacity(max_m);
        let mut pruned: Vec<Candidate> = Vec::new();

        for &cand in candidates.iter() {
            if selected.len() >= max_m {
                break;
            }
            let mut keep = true;
            for prev in &selected {
                let dist_between = self.compute_node_distance(cand.index, prev.index, ctx)?;
                if cand.distance > dist_between * (1.0 + relaxation) {
                    keep = false;
                    break;
                }
            }
            if keep {
                selected.push(cand);
            } else {
                pruned.push(cand);
            }
        }

        // HNSW Alg. 4 (`keepPrunedConnections = true`): füllt verbleibende Plätze bis `max_m`
        // mit den nächstgelegenen verworfenen Kandidaten auf, damit nach Löschungen kein
        // Gradverlust und keine Graph-Isolation entsteht.
        for cand in pruned {
            if selected.len() >= max_m {
                break;
            }
            selected.push(cand);
        }

        selected
            .iter()
            .map(|c| crate::casting::to_u32(c.index))
            .collect()
    }

    fn read_node_connections_in_view(
        &self,
        global_idx: usize,
        layer: usize,
        mmap: Option<&crate::persistence::MmapIndex>,
        mmap_count: usize,
        m: usize,
    ) -> Vec<u32> {
        if global_idx < mmap_count {
            if let Some(m_idx) = mmap {
                if let Ok(rec) = m_idx.get_node_record(global_idx) {
                    return m_idx.get_connections(&rec, layer).unwrap_or_default();
                }
            }
            return Vec::new();
        }
        let ram_idx = global_idx - mmap_count;
        self.hot.arena.get_ram_node_connections(ram_idx, layer, m)
    }

    pub fn rebuild_region(&self, region_node_ids: Vec<u64>) -> Result<()> {
        self.rebuild_region_sync(region_node_ids)
    }

    pub fn rebuild_region_sync(&self, region_node_ids: Vec<u64>) -> Result<()> {
        if region_node_ids.is_empty() {
            return Ok(());
        }

        let _write_lock = self.hot.write_mutex.lock();

        let region_set: BTreeSet<u64> = region_node_ids.into_iter().collect();
        let m = self.cold.config.m;

        // Phase 1: Nachbarschafts-Reparatur unter strikter Lock-Rangfolge (L3 -> L5 -> L6 -> L7)
        // auf dem unveränderten Pre-Prune-Graphen berechnen (Brücken über Tombstones + 2-Hop +
        // Fallback-Suche + symmetrische Backlinks).
        let (
            tombstoned_in_region,
            repaired_lists,
            mmap_count,
            best_live_ep,
            best_live_ram_ep,
            best_live_max_layer,
        ) = {
            let nodes = self.hot.nodes.read();
            let deleted_nodes = self.cold.deleted_nodes.read();
            let mmap_guard = self.cold.mmap_index.read();
            let quantizer_guard = self
                .cold
                .config
                .quantize
                .then(|| self.cold.quantizer.read());

            let mmap_count = mmap_guard
                .as_ref()
                .map(|mi| crate::casting::u64_to_usize(mi.header().node_count()))
                .transpose()?
                .unwrap_or(0);

            let mut tombstoned_in_region = Vec::new();
            for &node_id in &region_set {
                if deleted_nodes.contains(node_id) {
                    tombstoned_in_region.push(node_id);
                }
            }
            if tombstoned_in_region.is_empty() {
                return Ok(());
            }

            let tombstoned_set: BTreeSet<u32> = tombstoned_in_region
                .iter()
                .filter_map(|&id| u32::try_from(id).ok())
                .collect();

            let ctx = SearchContext {
                nodes: &nodes,
                mmap: mmap_guard.as_ref(),
                mmap_node_count: mmap_count,
                prior_prepared: &[],
                backlink_map: None,
                quantizer: quantizer_guard
                    .as_ref()
                    .and_then(|g| g.as_ref())
                    .map(Cow::Borrowed),
                arena: &self.hot.arena,
            };

            // Deterministischen lebenden Einstiegspunkt bestimmen (für Fallback-Suche und
            // Entry-Point-Nachfolge, falls der bisherige Entry-Point gelöscht wurde).
            let mut best_live_ep: Option<usize> = None;
            let mut best_live_max_layer: usize = 0;
            let mut best_live_ram_ep: Option<usize> = None;
            let mut best_live_ram_layer: usize = 0;

            if let Some(mmap) = mmap_guard.as_ref() {
                for idx in 0..mmap_count {
                    if !deleted_nodes.contains(idx as u64) {
                        let rec_layer = mmap
                            .get_node_record(idx)
                            .map(|r| r.max_layer as usize)
                            .unwrap_or(0);
                        if best_live_ep.is_none()
                            || rec_layer > best_live_max_layer
                            || (rec_layer == best_live_max_layer
                                && best_live_ep.is_some_and(|b| idx < b))
                        {
                            best_live_max_layer = rec_layer;
                            best_live_ep = Some(idx);
                        }
                    }
                }
            }

            let mut graph_max_layer: usize = 0;
            let mut live_nodes_by_upper_layer: BTreeMap<usize, Vec<u32>> = BTreeMap::new();
            for (ram_idx, node) in nodes.iter().enumerate() {
                let global_idx = mmap_count + ram_idx;
                if deleted_nodes.contains(global_idx as u64) {
                    continue;
                }
                if node.max_layer > graph_max_layer {
                    graph_max_layer = node.max_layer;
                }
                if best_live_ep.is_none()
                    || node.max_layer > best_live_max_layer
                    || (node.max_layer == best_live_max_layer
                        && best_live_ep.is_some_and(|b| global_idx < b))
                {
                    best_live_max_layer = node.max_layer;
                    best_live_ep = Some(global_idx);
                }
                if best_live_ram_ep.is_none()
                    || node.max_layer > best_live_ram_layer
                    || (node.max_layer == best_live_ram_layer
                        && best_live_ram_ep.is_some_and(|b| global_idx < b))
                {
                    best_live_ram_layer = node.max_layer;
                    best_live_ram_ep = Some(global_idx);
                }
                if let Ok(g_u32) = u32::try_from(global_idx) {
                    for l in 1..=node.max_layer {
                        live_nodes_by_upper_layer.entry(l).or_default().push(g_u32);
                    }
                }
            }

            let search_ep = self
                .hot
                .get_entry_point()
                .filter(|&ep| !deleted_nodes.contains(ep as u64))
                .or(best_live_ep);

            let mut repaired_lists: BTreeMap<(usize, usize), Vec<u32>> = BTreeMap::new();
            let mut pending_backlinks: BTreeMap<(usize, usize), BTreeSet<u32>> = BTreeMap::new();

            const MAX_BRIDGE_HOPS: usize = 4;
            const MAX_BRIDGE_VISITS: usize = 48;

            for (ram_idx, node) in nodes.iter().enumerate() {
                let global_idx = mmap_count + ram_idx;
                if deleted_nodes.contains(global_idx as u64) {
                    continue;
                }
                let Ok(self_u32) = u32::try_from(global_idx) else {
                    continue;
                };

                for layer in 0..=node.max_layer {
                    let pre_conns = self.hot.arena.get_ram_node_connections(ram_idx, layer, m);
                    let mut kept_live = Vec::with_capacity(pre_conns.len());
                    let mut dead_neighbors = Vec::new();
                    let mut touched_region = false;

                    for &nbr_u32 in &pre_conns {
                        if nbr_u32 == self_u32 {
                            continue;
                        }
                        if tombstoned_set.contains(&nbr_u32) {
                            touched_region = true;
                            dead_neighbors.push(nbr_u32);
                        } else if deleted_nodes.contains(u64::from(nbr_u32)) {
                            dead_neighbors.push(nbr_u32);
                        } else {
                            kept_live.push(nbr_u32);
                        }
                    }

                    // Repariere jeden lebenden Knoten, der mindestens eine Kante zu einem
                    // Tombstone verloren hat oder auf dieser Ebene isoliert (Grad 0) wäre.
                    let is_isolated_on_layer = kept_live.is_empty()
                        && (layer == 0
                            || live_nodes_by_upper_layer
                                .get(&layer)
                                .is_some_and(|v| v.len() > 1));
                    if !touched_region && dead_neighbors.is_empty() && !is_isolated_on_layer {
                        continue;
                    }

                    let layer_max_m = if layer == 0 { m.saturating_mul(2) } else { m };
                    let target_pool = layer_max_m.saturating_mul(3).max(64);

                    let mut candidate_ids: BTreeSet<u32> = kept_live.iter().copied().collect();

                    // 1) Begrenzte BFS durch gelöschte Nachbarn, um gelöschte Cluster auf
                    //    derselben Ebene zu überbrücken.
                    let mut visited_dead: BTreeSet<u32> = BTreeSet::new();
                    let mut queue: VecDeque<(u32, usize)> = VecDeque::new();
                    for &d in &dead_neighbors {
                        if visited_dead.insert(d) {
                            queue.push_back((d, 1));
                        }
                    }
                    let mut bridged_live: Vec<u32> = Vec::new();
                    while let Some((dead_u32, depth)) = queue.pop_front() {
                        if candidate_ids.len() >= target_pool {
                            break;
                        }
                        let dead_conns = self.read_node_connections_in_view(
                            dead_u32 as usize,
                            layer,
                            mmap_guard.as_ref(),
                            mmap_count,
                            m,
                        );
                        for &nbr in &dead_conns {
                            if nbr == self_u32 {
                                continue;
                            }
                            if deleted_nodes.contains(u64::from(nbr)) {
                                if depth < MAX_BRIDGE_HOPS
                                    && visited_dead.len() < MAX_BRIDGE_VISITS
                                    && visited_dead.insert(nbr)
                                {
                                    queue.push_back((nbr, depth + 1));
                                }
                            } else if candidate_ids.insert(nbr) {
                                bridged_live.push(nbr);
                                if candidate_ids.len() >= target_pool {
                                    break;
                                }
                            }
                        }
                    }

                    // 2) 2-Hop-Nachbarn über erhaltene und überbrückte lebende Knoten sammeln.
                    if candidate_ids.len() < target_pool {
                        'hop2: for &live_nbr in kept_live.iter().chain(bridged_live.iter()) {
                            let hop2_conns = self.read_node_connections_in_view(
                                live_nbr as usize,
                                layer,
                                mmap_guard.as_ref(),
                                mmap_count,
                                m,
                            );
                            for &nbr2 in &hop2_conns {
                                if nbr2 != self_u32 && !deleted_nodes.contains(u64::from(nbr2)) {
                                    candidate_ids.insert(nbr2);
                                    if candidate_ids.len() >= target_pool {
                                        break 'hop2;
                                    }
                                }
                            }
                        }
                    }

                    // 3) Fallback bei stark ausgedünnten oder abgetrennten Knoten:
                    //    - Ebene > 0: alle lebenden Knoten auf dieser oberen Ebene prüfen.
                    //    - Ebene 0: globale HNSW-Suche vom lebenden Entry-Point ausführen.
                    if candidate_ids.len() < layer_max_m {
                        if layer > 0 {
                            if let Some(upper_live) = live_nodes_by_upper_layer.get(&layer) {
                                for &cand_u32 in upper_live {
                                    if cand_u32 != self_u32 {
                                        candidate_ids.insert(cand_u32);
                                        if candidate_ids.len() >= target_pool {
                                            break;
                                        }
                                    }
                                }
                            }
                        } else if let Some(ep) = search_ep {
                            let ef_fallback = layer_max_m.saturating_mul(2).max(64);
                            let search_res = match &node.vector {
                                VectorData::F32(v) => self.traverse(
                                    &ctx,
                                    &deleted_nodes,
                                    v,
                                    None,
                                    &[ep],
                                    ef_fallback,
                                    0,
                                ),
                                VectorData::U8(v_q) => {
                                    let dummy_f32 = vec![0.0f32; self.cold.config.dimension];
                                    self.traverse(
                                        &ctx,
                                        &deleted_nodes,
                                        &dummy_f32,
                                        Some(v_q.as_slice()),
                                        &[ep],
                                        ef_fallback,
                                        0,
                                    )
                                }
                            };
                            if let Ok(found) = search_res {
                                for c in found {
                                    if c.index != global_idx
                                        && !deleted_nodes.contains(c.index as u64)
                                    {
                                        if let Ok(c_u32) = u32::try_from(c.index) {
                                            candidate_ids.insert(c_u32);
                                        }
                                    }
                                }
                            }
                            if candidate_ids.is_empty() && ep != global_idx {
                                if let Ok(ep_u32) = u32::try_from(ep) {
                                    candidate_ids.insert(ep_u32);
                                }
                            }
                        }
                    }

                    // 4) Distanzen zu allen Kandidaten bestimmen und diversitätsbewusste
                    //    Nachbarauswahl (HNSW Alg. 4 mit keepPrunedConnections) ausführen.
                    let mut cand_objs = Vec::with_capacity(candidate_ids.len());
                    for &cand_u32 in &candidate_ids {
                        let dist =
                            self.compute_node_distance(global_idx, cand_u32 as usize, &ctx)?;
                        cand_objs.push(Candidate {
                            index: cand_u32 as usize,
                            distance: dist,
                        });
                    }

                    let new_conns =
                        self.select_repaired_neighbors(&mut cand_objs, layer_max_m, &ctx)?;

                    // Symmetrische Rückkanten für neu hinzugefügte lebende Nachbarn vormerken.
                    for &nbr_u32 in &new_conns {
                        if !kept_live.contains(&nbr_u32) {
                            let nbr_global = nbr_u32 as usize;
                            if nbr_global >= mmap_count {
                                let nbr_ram = nbr_global - mmap_count;
                                if nodes.get(nbr_ram).is_some_and(|n| n.max_layer >= layer) {
                                    pending_backlinks
                                        .entry((nbr_ram, layer))
                                        .or_default()
                                        .insert(self_u32);
                                }
                            }
                        }
                    }

                    repaired_lists.insert((ram_idx, layer), new_conns);
                }
            }

            // Phase 2: Symmetrische Rückkanten einpflegen, damit reparierte Knoten nicht nur
            // ausgehend, sondern auch vom Entry-Point aus erreichbar bleiben.
            for ((target_ram, layer), incoming_sources) in pending_backlinks {
                let target_global = mmap_count + target_ram;
                if deleted_nodes.contains(target_global as u64) {
                    continue;
                }
                let Ok(target_u32) = u32::try_from(target_global) else {
                    continue;
                };
                let layer_max_m = if layer == 0 { m.saturating_mul(2) } else { m };

                let base_list: Vec<u32> = if let Some(existing) =
                    repaired_lists.get(&(target_ram, layer))
                {
                    existing.clone()
                } else {
                    self.hot
                        .arena
                        .get_ram_node_connections(target_ram, layer, m)
                        .into_iter()
                        .filter(|&nbr| nbr != target_u32 && !deleted_nodes.contains(u64::from(nbr)))
                        .collect()
                };

                let mut merged: BTreeSet<u32> = base_list.into_iter().collect();
                let before_len = merged.len();
                for src_u32 in incoming_sources {
                    if src_u32 != target_u32 && !deleted_nodes.contains(u64::from(src_u32)) {
                        merged.insert(src_u32);
                    }
                }
                if merged.len() == before_len && repaired_lists.contains_key(&(target_ram, layer)) {
                    continue;
                }

                let final_list = if merged.len() <= layer_max_m {
                    merged.into_iter().collect()
                } else {
                    let mut cand_objs = Vec::with_capacity(merged.len());
                    for cand_u32 in merged {
                        let dist =
                            self.compute_node_distance(target_global, cand_u32 as usize, &ctx)?;
                        cand_objs.push(Candidate {
                            index: cand_u32 as usize,
                            distance: dist,
                        });
                    }
                    self.select_repaired_neighbors(&mut cand_objs, layer_max_m, &ctx)?
                };
                repaired_lists.insert((target_ram, layer), final_list);
            }

            let _ = graph_max_layer;
            (
                tombstoned_in_region,
                repaired_lists,
                mmap_count,
                best_live_ep,
                best_live_ram_ep,
                best_live_max_layer,
            )
        };

        // Phase 3: Reparierte Nachbarlisten atomar in die Arena schreiben, doc_to_node/deleted_nodes
        // bereinigen und Entry-Points nachführen.
        {
            let nodes = self.hot.nodes.read();
            let mut doc_map = self.hot.doc_to_node.write();
            let mut deleted_nodes = self.cold.deleted_nodes.write();

            {
                let offsets = self.hot.arena.offsets.read();
                let count_offsets = self.hot.arena.count_offsets.read();
                let mut counts = self.hot.arena.counts.write();
                let mut arena = self.hot.arena.arena.write();

                for ((ram_idx, layer), updated) in &repaired_lists {
                    if let (Some(&node_offset), Some(&count_start)) =
                        (offsets.get(*ram_idx), count_offsets.get(*ram_idx))
                    {
                        let count_end = count_offsets
                            .get(*ram_idx + 1)
                            .copied()
                            .unwrap_or(counts.len());
                        if count_start + *layer < count_end {
                            let l_offset = HnswArena::layer_offset(node_offset, *layer, m);
                            let layer_cap = if *layer == 0 { m.saturating_mul(2) } else { m };
                            let write_len = updated.len().min(layer_cap);
                            let len_u8 = crate::casting::to_u8(write_len)?;
                            if let (Some(slot), Some(dst), Some(src)) = (
                                counts.get_mut(count_start + *layer),
                                arena.get_mut(l_offset..l_offset + write_len),
                                updated.get(..write_len),
                            ) {
                                dst.copy_from_slice(src);
                                *slot = len_u8;
                            }
                        }
                    }
                }
            }

            for &ts_id in &tombstoned_in_region {
                let ts_usize = crate::casting::u64_to_usize(ts_id)?;
                if ts_usize >= mmap_count {
                    let ram_idx = ts_usize - mmap_count;
                    if let Some(node) = nodes.get(ram_idx) {
                        doc_map.remove(&node.doc_id.inner());
                    }
                }
                deleted_nodes.insert(ts_id);
            }

            self.hot
                .deleted_count
                .store(deleted_nodes.len(), Ordering::SeqCst);

            let current_ep = self.hot.get_entry_point();
            if current_ep.is_none_or(|ep| deleted_nodes.contains(ep as u64)) {
                self.hot.set_entry_point(best_live_ep);
                self.hot.max_layer.store(
                    if best_live_ep.is_some() {
                        best_live_max_layer as u64
                    } else {
                        0
                    },
                    Ordering::SeqCst,
                );
            }
            let current_ram_ep = self.hot.get_ram_entry_point();
            if current_ram_ep.is_none_or(|ep| deleted_nodes.contains(ep as u64)) {
                self.hot.set_ram_entry_point(best_live_ram_ep);
            }
        }

        tracing::info!(
            rebuilt_region_nodes = region_set.len(),
            pruned_tombstones = tombstoned_in_region.len(),
            repaired_neighbor_lists = repaired_lists.len(),
            "HNSW local partial rebuild completed successfully"
        );

        Ok(())
    }

    fn rebuild_phase1_snapshot_and_build(&self) -> Result<(HnswIndex, u64)> {
        let (all_nodes, config, snapshot_tx) = {
            let nodes = self.hot.nodes.read();
            let mmap_count = self
                .cold
                .mmap_index
                .read()
                .as_ref()
                .map(|m| crate::casting::u64_to_usize(m.header().node_count()))
                .transpose()?
                .unwrap_or(0);
            let deleted_nodes = self.cold.deleted_nodes.read();
            let seq_log = self.cold.seq_log.read();
            let min_retention_seq = seq_log.min_retention_seq();
            let snapshot_tx = self.hot.last_tx_id.load(Ordering::SeqCst);
            let mut all = Vec::with_capacity(nodes.len());
            for (i, node) in nodes.iter().enumerate() {
                let global_idx = mmap_count + i;
                if node.committed_tx <= snapshot_tx {
                    let is_deleted = deleted_nodes.contains(global_idx as u64)
                        && seq_log
                            .deletion_seq(node.doc_id)
                            .is_none_or(|del_seq| del_seq <= snapshot_tx);
                    if !is_deleted {
                        all.push((node.doc_id, node.vector.clone(), node.committed_tx, false));
                    } else if let Some(min_ret_seq) = min_retention_seq {
                        if let Some(del_seq) = seq_log.deletion_seq(node.doc_id) {
                            if del_seq >= min_ret_seq {
                                all.push((
                                    node.doc_id,
                                    node.vector.clone(),
                                    node.committed_tx,
                                    true,
                                ));
                            }
                        }
                    }
                }
            }
            (all, self.cold.config.clone(), snapshot_tx)
        };

        let rng = self.cold.rng.clone();
        let clock = self.cold.clock.read().clone();
        let new_index = HnswIndex::try_new_with_rng_and_clock(config, rng, clock)?;
        *new_index.inner.cold.seq_log.write() = self.cold.seq_log.read().clone();

        {
            let mmap_guard = self.cold.mmap_index.read();
            if let Some(mmap) = mmap_guard.as_ref() {
                new_index.load_mmap_from_instance(mmap.clone())?;
            }
        }

        let quantizer_guard = self.cold.quantizer.read();
        if let Some(old_q) = quantizer_guard.as_ref() {
            let sample_size = self
                .cold
                .config
                .quantizer_recalibration_sample_size
                .min(all_nodes.len());
            let mut train_data = Vec::with_capacity(sample_size);

            for (_, vector, _, is_deleted) in all_nodes.iter() {
                if !is_deleted {
                    match vector {
                        VectorData::F32(v) => train_data.push(v.clone()),
                        VectorData::U8(v) => train_data.push(old_q.dequantize(v)?),
                    }
                    if train_data.len() >= sample_size {
                        break;
                    }
                }
            }

            if !train_data.is_empty() {
                let training_refs: Vec<&[f32]> = train_data.iter().map(|v| v.as_slice()).collect();
                let new_q = crate::quantize::ScalarQuantizer::train(
                    &training_refs,
                    self.cold.config.dimension,
                );
                let bias =
                    Sq8Bias::calibrate(&training_refs, &new_q, self.cold.config.distance_metric);
                *new_index.inner.cold.quantizer.write() = Some(new_q);
                *new_index.inner.cold.sq8_bias.write() = bias;
            } else {
                *new_index.inner.cold.quantizer.write() = Some(old_q.clone());
            }
        }

        for (doc_id, vector, committed_tx, is_deleted) in all_nodes {
            match vector {
                VectorData::F32(v) => {
                    new_index.inner.do_insert(doc_id, &v, committed_tx)?;
                }
                VectorData::U8(v) => {
                    let dequantized = {
                        let q = quantizer_guard.as_ref().ok_or_else(|| {
                            VectorError::Index("Quantizer missing during rebuild".into())
                        })?;
                        q.dequantize(&v)?
                    };
                    new_index
                        .inner
                        .do_insert(doc_id, &dequantized, committed_tx)?;
                }
            }
            if is_deleted {
                new_index.inner.do_delete(doc_id)?;
            }
        }

        Ok((new_index, snapshot_tx))
    }

    /// Executes Phase 2 of HNSW rebuild: replays post-snapshot delta changes and atomically swaps
    /// in memory buffers under `write_mutex` lock.
    ///
    /// ## Invariant (v17 K-02 / SSI-Determinism & Pin-first):
    /// The swap occurs atomically while holding `write_mutex`. Pinned snapshot readers (`search_at`)
    /// retain visibility into pre-rebuild or post-rebuild nodes and evaluate document visibility
    /// against `seq_log.is_visible(doc_id, seq_no)`, ensuring bit-identical results before, during,
    /// and after rebuild.
    ///
    /// Verified by integration tests `crates/contextra-vector/tests/k02_snapshot_rebuild_determinism.rs` and
    /// `crates/contextra-vector/tests/hnsw_rebuild_search_consistency.rs`.
    fn rebuild_phase2_merge_and_swap(&self, new_index: HnswIndex, snapshot_tx: u64) -> Result<()> {
        let _write_lock = self.hot.write_mutex.lock();

        let delta_changes = self.cold.seq_log.read().changes_since(snapshot_tx);

        for change in delta_changes {
            match change {
                crate::hnsw::seq_log::SeqLogChange::Insert { doc_id, seq } => {
                    let vector_opt = {
                        let nodes = self.hot.nodes.read();
                        let doc_map = self.hot.doc_to_node.read();
                        let mmap_count = self
                            .cold
                            .mmap_index
                            .read()
                            .as_ref()
                            .and_then(|m| usize::try_from(m.header().node_count()).ok())
                            .unwrap_or(0);
                        if let Some(&global_idx) = doc_map.get(&doc_id.inner()) {
                            if global_idx >= mmap_count {
                                let ram_idx = global_idx - mmap_count;
                                nodes.get(ram_idx).map(|n| n.vector.clone())
                            } else {
                                None
                            }
                        } else {
                            None
                        }
                    };

                    if let Some(vector) = vector_opt {
                        let f32_vec = match vector {
                            VectorData::F32(v) => v,
                            VectorData::U8(v) => {
                                let q_guard = self.cold.quantizer.read();
                                let q = q_guard.as_ref().ok_or_else(|| {
                                    VectorError::Index(
                                        "Quantizer missing during rebuild phase 2 delta replay"
                                            .into(),
                                    )
                                })?;
                                q.dequantize(&v)?
                            }
                        };

                        new_index.inner.do_insert(doc_id, &f32_vec, seq)?;
                    }
                }
                crate::hnsw::seq_log::SeqLogChange::Delete { doc_id, .. } => {
                    new_index.inner.do_delete(doc_id)?;
                }
            }
        }

        {
            // Waits for running searches: the swap renumbers every RAM node.
            let _layout = self.hot.layout_lock.write();
            let mut nodes = self.hot.nodes.write();
            let mut doc_to_node = self.hot.doc_to_node.write();
            let mut deleted_nodes = self.cold.deleted_nodes.write();
            let mut offsets = self.hot.arena.offsets.write();
            let mut capacities = self.hot.arena.capacities.write();
            let mut count_offsets = self.hot.arena.count_offsets.write();
            let mut counts = self.hot.arena.counts.write();
            let mut arena = self.hot.arena.arena.write();

            let new_nodes = std::mem::take(&mut *new_index.inner.hot.nodes.write());
            let new_doc_to_node = std::mem::take(&mut *new_index.inner.hot.doc_to_node.write());
            let new_entry_point = new_index.inner.hot.get_entry_point();
            let new_ram_entry_point = new_index.inner.hot.get_ram_entry_point();

            let new_offsets = std::mem::take(&mut *new_index.inner.hot.arena.offsets.write());
            let new_capacities = std::mem::take(&mut *new_index.inner.hot.arena.capacities.write());
            let new_count_offsets =
                std::mem::take(&mut *new_index.inner.hot.arena.count_offsets.write());
            let new_counts = std::mem::take(&mut *new_index.inner.hot.arena.counts.write());
            let new_arena = std::mem::take(&mut *new_index.inner.hot.arena.arena.write());

            let new_quantizer = new_index.inner.cold.quantizer.write().take();
            if new_quantizer.is_some() {
                *self.cold.quantizer.write() = new_quantizer;
            }

            *nodes = new_nodes;
            *doc_to_node = new_doc_to_node;
            self.hot.set_entry_point(new_entry_point);
            self.hot.set_ram_entry_point(new_ram_entry_point);
            *offsets = new_offsets;
            *capacities = new_capacities;
            *count_offsets = new_count_offsets;
            *counts = new_counts;
            *arena = new_arena;

            self.hot.max_layer.store(
                new_index.inner.hot.max_layer.load(Ordering::SeqCst),
                Ordering::SeqCst,
            );

            let mmap_count = self
                .cold
                .mmap_index
                .read()
                .as_ref()
                .map(|m| crate::casting::u64_to_usize(m.header().node_count()))
                .transpose()?
                .unwrap_or(0);
            let mut new_deleted = RoaringTreemap::new();
            for del_idx in deleted_nodes.iter() {
                if usize::try_from(del_idx).is_ok_and(|d| d < mmap_count) {
                    new_deleted.insert(del_idx);
                }
            }
            for del_idx in new_index.inner.cold.deleted_nodes.read().iter() {
                new_deleted.insert(del_idx);
            }

            *deleted_nodes = new_deleted;
            self.hot
                .deleted_count
                .store(deleted_nodes.len(), Ordering::SeqCst);
        }

        Ok(())
    }
}

impl HnswIndex {
    /// Führt Graphtraversierung durch zur Überprüfung von `INV-VEC-CONNECTIVITY-1`.
    ///
    /// Verifiziert, dass jeder lebende Knoten im Index vom Einstiegspunkt über
    /// Graphkanten erreichbar ist.
    pub fn verify_full_connectivity(&self) -> bool {
        let nodes = self.inner.hot.nodes.read();
        let deleted = self.inner.cold.deleted_nodes.read();
        let mmap_guard = self.inner.cold.mmap_index.read();
        let mmap_node_count = mmap_guard
            .as_ref()
            .and_then(|m| usize::try_from(m.header().node_count()).ok())
            .unwrap_or(0);
        let total = mmap_node_count + nodes.len();

        let mut alive_nodes = ahash::AHashSet::new();
        for i in 0..total {
            if !deleted.contains(i as u64) {
                if let Ok(idx_u32) = u32::try_from(i) {
                    alive_nodes.insert(idx_u32);
                }
            }
        }

        if alive_nodes.is_empty() {
            return true;
        }

        let ep = match self
            .inner
            .hot
            .get_entry_point()
            .and_then(|e| u32::try_from(e).ok())
        {
            Some(e) => e,
            None => return false,
        };

        if !alive_nodes.contains(&ep) {
            return false;
        }

        let m = self.inner.cold.config.m;
        let mut visited = ahash::AHashSet::new();
        let mut queue = std::collections::VecDeque::new();

        visited.insert(ep);
        queue.push_back(ep);

        while let Some(curr) = queue.pop_front() {
            let curr_idx = curr as usize;
            let max_layer = if curr_idx < mmap_node_count {
                if let Some(mmap) = mmap_guard.as_ref() {
                    mmap.get_node_record(curr_idx)
                        .map(|r| r.max_layer as usize)
                        .unwrap_or(0)
                } else {
                    0
                }
            } else {
                let ram_idx = curr_idx - mmap_node_count;
                nodes.get(ram_idx).map(|n| n.max_layer).unwrap_or(0)
            };

            for layer in 0..=max_layer {
                let conns = if curr_idx < mmap_node_count {
                    if let Some(mmap) = mmap_guard.as_ref() {
                        if let Ok(rec) = mmap.get_node_record(curr_idx) {
                            mmap.get_connections(&rec, layer).unwrap_or_default()
                        } else {
                            Vec::new()
                        }
                    } else {
                        Vec::new()
                    }
                } else {
                    let ram_idx = curr_idx - mmap_node_count;
                    self.inner
                        .hot
                        .arena
                        .get_ram_node_connections(ram_idx, layer, m)
                };

                for &neighbor in &conns {
                    if alive_nodes.contains(&neighbor) && visited.insert(neighbor) {
                        queue.push_back(neighbor);
                    }
                }
            }
        }

        alive_nodes.is_subset(&visited)
    }
}

impl crate::types::Maintain for HnswIndex {
    fn compact(&self) -> crate::error::Result<()> {
        self.inner
            .rebuild_sync()
            .map_err(|e| crate::error::VectorError::Index(e.to_string()))?;
        if !self.verify_full_connectivity() {
            return Err(crate::error::VectorError::ConnectivityDegraded {
                deleted_ratio: self.deleted_ratio(),
            });
        }
        Ok(())
    }

    fn is_rebuild_required(&self) -> bool {
        self.is_rebuild_required()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::hnsw::config::HnswConfig;
    use crate::types::Clock;
    use crate::types::SeededRng;
    use std::sync::atomic::{AtomicU64, Ordering};
    use std::sync::Arc;

    struct TestClock {
        nanos: AtomicU64,
    }

    impl TestClock {
        fn new(start_nanos: u64) -> Self {
            Self {
                nanos: AtomicU64::new(start_nanos),
            }
        }

        fn advance_nanos(&self, delta: u64) {
            self.nanos.fetch_add(delta, Ordering::SeqCst);
        }
    }

    impl Clock for TestClock {
        fn now_unix_nanos(&self) -> u64 {
            self.nanos.load(Ordering::SeqCst)
        }

        fn monotonic_nanos(&self) -> u64 {
            self.nanos.load(Ordering::SeqCst)
        }
    }

    #[test]
    fn test_core_rebuild_no_direct_time_and_deterministic_with_same_seed() {
        let clock = TestClock::new(1_000_000_000);

        let build_and_rebuild_index = |seed: u64| -> Result<(f32, Vec<u32>, usize)> {
            let config = HnswConfig {
                dimension: 4,
                m: 8,
                ef_construction: 16,
                ..Default::default()
            };
            let rng: Arc<dyn crate::types::Rng> = Arc::new(SeededRng::new(seed));
            let index = HnswIndex::try_new_with_rng(config, rng)?;

            for i in 1..=20 {
                let doc_id = DocId::from(i as u64);
                let vec = vec![i as f32, (i * 2) as f32, (i * 3) as f32, (i * 4) as f32];
                index.inner.do_insert(doc_id, &vec, i as u64)?;
            }

            for i in 1..=5 {
                index.inner.do_delete(DocId::from(i as u64))?;
            }

            clock.advance_nanos(10_000_000_000);
            assert!(clock.now_unix_nanos() > 0);
            index.inner.rebuild_sync_with_clock(&clock)?;

            let ep = index.inner.hot.get_entry_point().unwrap_or(0);
            let conns = index.inner.hot.get_ram_node_connections(0, 0, 8);

            let query = vec![10.0, 20.0, 30.0, 40.0];
            let nodes_guard = index.inner.hot.nodes.read();
            let search_ctx = SearchContext {
                mmap: None,
                nodes: nodes_guard.as_slice(),
                mmap_node_count: 0,
                prior_prepared: &[],
                quantizer: None,
                arena: &index.inner.hot.arena,
                backlink_map: None,
            };
            let dist = index.inner.resolve_dist(0, &query, None, &search_ctx)?;

            Ok((dist, conns, ep))
        };

        let run1 = build_and_rebuild_index(42).expect("run 1 succeeds");
        let run2 = build_and_rebuild_index(42).expect("run 2 succeeds");

        assert_eq!(run1.2, run2.2, "Entry points must be bit-identical");
        assert_eq!(run1.1, run2.1, "RAM connections must be bit-identical");
        assert_eq!(run1.0, run2.0, "Distances must be bit-identical");
    }

    #[test]
    fn test_core_rebuild_last_rebuild_nanos_field_backoff() {
        let clock = Arc::new(TestClock::new(10_000_000_000));
        let config = HnswConfig {
            dimension: 4,
            backoff_base_delay: std::time::Duration::from_millis(500),
            ..Default::default()
        };
        let rng: Arc<dyn crate::types::Rng> = Arc::new(SeededRng::new(42));
        let index = HnswIndex::try_new_with_rng_and_clock(config, rng, clock.clone())
            .expect("index creation succeeds");

        // Initial rebuild sets last_rebuild_nanos
        assert_eq!(
            index.inner.cold.last_rebuild_nanos.load(Ordering::Acquire),
            0
        );
        index.inner.rebuild_sync().expect("rebuild succeeds");
        let first_rebuild_nanos = index.inner.cold.last_rebuild_nanos.load(Ordering::Acquire);
        assert_eq!(first_rebuild_nanos, 10_000_000_000);

        // Immediate rebuild suppressed by backoff
        let err = index.inner.rebuild_sync().unwrap_err();
        assert!(format!("{err:?}").contains("Rebuild rate limited by backoff"));

        // Advance clock past cooldown
        clock.advance_nanos(600_000_000); // 600ms > 500ms
        index
            .inner
            .rebuild_sync()
            .expect("second rebuild succeeds after clock advance");
        let second_rebuild_nanos = index.inner.cold.last_rebuild_nanos.load(Ordering::Acquire);
        assert_eq!(second_rebuild_nanos, 10_600_000_000);
    }
}
