// FILE-CONTEXT
// ZWECK: 8-Bit Skalare Quantisierung (SQ8) mit pro-Dimension Min/Max Skalierung.
// INVARIANTEN: Dividieren durch 0 geschützt (EPSILON Padding); Keine Panics bei unpassenden Eingaben; INV-SQ8-ERROR-BOUND-1.
// NICHT-OFFENSICHTLICH: try_train prüft Vektor-Dimensionen vor Rekalibrierung der Min/Max-Grenzen.
// HOTSPOTS: quantize.rs (ScalarQuantizer::try_train, quantize, dequantize)
// STAND: TS:2026-08-30T21:55:29Z (SESSION: 10569099)

//! Scalar Quantization (SQ8) for HNSW Index.
//!
//! # Error Bounds Guarantee (INV-SQ8-ERROR-BOUND-1)
//! For each dimension $i \in [0, D-1]$, given quantization interval $[\text{min}_i, \text{max}_i]$ with
//! range $\Delta_i = \text{max}_i - \text{min}_i$:
//! Rounding into 256 discrete levels ($u8 \in [0, 255]$) guarantees that for any in-distribution value $v_i \in [\text{min}_i, \text{max}_i]$,
//! the reconstruction error $e_i = |v_i - \hat{v}_i|$ satisfies:
//! $$e_i \le \frac{\Delta_i}{2 \cdot 255} = \frac{\Delta_i}{510}$$
//! For normalized vectors ($\|v\|_2 = 1$), the reconstructed Euclidean distance error is strictly bounded.

use crate::distance::euclidean_distance_sq_f32_u8;
use crate::types::DistanceMetric;

use serde::{Deserialize, Serialize};
use std::sync::atomic::{AtomicU64, Ordering};

/// Default low percentile for quantization scaling (0.5%).
pub const DEFAULT_P_LOW: f32 = 0.005;
/// Default high percentile for quantization scaling (99.5%).
pub const DEFAULT_P_HIGH: f32 = 0.995;

/// Theoretical maximum quantization error bound factor per dimension: $1 / (2 \cdot 255) = 1 / 510$.
pub const SQ8_MAX_ERROR_FACTOR_PER_DIM: f32 = 1.0 / 510.0;

/// An 8-bit Scalar Quantizer (SQ8) with per-dimension scaling.
///
/// Quantization reduces the memory footprint of vector storage by 4x.
/// Per-dimension scaling improves recall by adapting to different value ranges.
#[derive(Debug, Serialize, Deserialize)]
pub struct ScalarQuantizer {
    pub(crate) mins: Vec<f32>,
    pub(crate) maxes: Vec<f32>,
    pub(crate) scales: Vec<f32>,
    pub(crate) inv_scales: Vec<f32>,
    pub(crate) dimension: usize,
    #[serde(skip, default)]
    pub(crate) total_queries: AtomicU64,
    #[serde(skip, default)]
    pub(crate) out_of_range_queries: AtomicU64,
}

impl Clone for ScalarQuantizer {
    fn clone(&self) -> Self {
        Self {
            mins: self.mins.clone(),
            maxes: self.maxes.clone(),
            scales: self.scales.clone(),
            inv_scales: self.inv_scales.clone(),
            dimension: self.dimension,
            total_queries: AtomicU64::new(self.total_queries.load(Ordering::Relaxed)),
            out_of_range_queries: AtomicU64::new(self.out_of_range_queries.load(Ordering::Relaxed)),
        }
    }
}

impl ScalarQuantizer {
    /// Creates a new ScalarQuantizer trained on a batch of vectors to find per-dimension min/max.
    ///
    /// For long-lived or growing collections, callers should periodically recalibrate the
    /// quantizer (e.g., during index rebuilds) using a representative sample of active vectors.
    /// Without recalibration, new vectors that fall outside the initial range will be clamped,
    /// leading to degraded quantization accuracy.
    /// Safely creates a new ScalarQuantizer trained on a batch of vectors using default percentile clipping (0.5% / 99.5%).
    /// Returns `VectorError::InvalidInput` if dimension is 0 or any vector dimension mismatches.
    pub fn try_train(batch: &[&[f32]], dimension: usize) -> crate::error::Result<Self> {
        Self::try_train_with_percentiles(batch, dimension, DEFAULT_P_LOW, DEFAULT_P_HIGH)
    }

    /// Safely creates a new ScalarQuantizer trained on a batch of vectors using custom percentile clipping bounds.
    /// Range `p_low` and `p_high` must satisfy `0.0 <= p_low < p_high <= 1.0`.
    pub(crate) fn try_train_with_percentiles(
        batch: &[&[f32]],
        dimension: usize,
        p_low: f32,
        p_high: f32,
    ) -> crate::error::Result<Self> {
        if dimension == 0 {
            return Err(crate::error::VectorError::InvalidInput(
                "Quantizer dimension must be greater than 0".into(),
            ));
        }

        if !p_low.is_finite()
            || !p_high.is_finite()
            || p_low < 0.0
            || p_high > 1.0
            || p_low >= p_high
        {
            return Err(crate::error::VectorError::InvalidInput(format!(
                "Invalid percentiles: p_low ({p_low}) and p_high ({p_high}) must satisfy 0.0 <= p_low < p_high <= 1.0"
            )));
        }

        for (idx, vec) in batch.iter().enumerate() {
            if vec.len() != dimension {
                return Err(crate::error::VectorError::InvalidInput(format!(
                    "Vector at index {idx} has dimension {}, expected {dimension}",
                    vec.len()
                )));
            }
            for &val in *vec {
                if !val.is_finite() {
                    return Err(crate::error::VectorError::InvalidInput(
                        "training data contains NaN or infinite values".into(),
                    ));
                }
            }
        }

        if batch.is_empty() {
            return Ok(Self {
                mins: vec![0.0; dimension],
                maxes: vec![1.0; dimension],
                scales: vec![255.0; dimension],
                inv_scales: vec![1.0 / 255.0; dimension],
                dimension,
                total_queries: AtomicU64::new(0),
                out_of_range_queries: AtomicU64::new(0),
            });
        }

        let mut mins = vec![f32::MAX; dimension];
        let mut maxes = vec![f32::MIN; dimension];

        if batch.len() >= 100 {
            // Apply p_low / p_high percentile clipping to eliminate extreme training outliers
            // and preserve 8-bit quantization resolution for in-distribution values.
            for i in 0..dimension {
                let mut dim_vals: Vec<f32> =
                    batch.iter().filter_map(|vec| vec.get(i).copied()).collect();
                dim_vals.sort_by(|a, b| a.total_cmp(b));
                let max_idx = dim_vals.len().saturating_sub(1);
                let low_idx =
                    crate::casting::f64_to_usize((max_idx as f64 * f64::from(p_low)).round())?
                        .min(max_idx);
                let high_idx =
                    crate::casting::f64_to_usize((max_idx as f64 * f64::from(p_high)).round())?
                        .min(max_idx);
                if let (Some(&lo), Some(&hi), Some(min_slot), Some(max_slot)) = (
                    dim_vals.get(low_idx),
                    dim_vals.get(high_idx),
                    mins.get_mut(i),
                    maxes.get_mut(i),
                ) {
                    *min_slot = lo;
                    *max_slot = hi;
                }
            }
        } else {
            for vec in batch {
                for ((&val, min_slot), max_slot) in
                    vec.iter().zip(mins.iter_mut()).zip(maxes.iter_mut())
                {
                    if val < *min_slot {
                        *min_slot = val;
                    }
                    if val > *max_slot {
                        *max_slot = val;
                    }
                }
            }
        }

        let mut scales = Vec::with_capacity(dimension);
        let mut inv_scales = Vec::with_capacity(dimension);

        for (min_v, max_v) in mins.iter().zip(maxes.iter_mut()) {
            // Prevent div by zero if max == min
            if (*max_v - *min_v).abs() < f32::EPSILON {
                *max_v = *min_v + 1e-6;
            }
            let range = *max_v - *min_v;
            scales.push(255.0 / range);
            inv_scales.push(range / 255.0);
        }

        Ok(Self {
            mins,
            maxes,
            scales,
            inv_scales,
            dimension,
            total_queries: AtomicU64::new(0),
            out_of_range_queries: AtomicU64::new(0),
        })
    }

    /// Creates a new ScalarQuantizer trained on a batch of vectors with custom percentile bounds.
    #[cfg(test)]
    pub(crate) fn train_with_percentiles(
        batch: &[&[f32]],
        dimension: usize,
        p_low: f32,
        p_high: f32,
    ) -> Self {
        Self::try_train_with_percentiles(batch, dimension, p_low, p_high).unwrap_or_else(|_| Self {
            mins: vec![0.0; dimension],
            maxes: vec![1.0; dimension],
            scales: vec![255.0; dimension],
            inv_scales: vec![1.0 / 255.0; dimension],
            dimension,
            total_queries: AtomicU64::new(0),
            out_of_range_queries: AtomicU64::new(0),
        })
    }

    /// Creates a new ScalarQuantizer trained on a batch of vectors to find per-dimension min/max.
    ///
    /// For long-lived or growing collections, callers should periodically recalibrate the
    /// quantizer (e.g., during index rebuilds) using a representative sample of active vectors.
    /// Without recalibration, new vectors that fall outside the initial range will be clamped,
    /// leading to degraded quantization accuracy.
    pub fn train(batch: &[&[f32]], dimension: usize) -> Self {
        Self::try_train(batch, dimension).unwrap_or_else(|_| Self {
            mins: vec![0.0; dimension],
            maxes: vec![1.0; dimension],
            scales: vec![255.0; dimension],
            inv_scales: vec![1.0 / 255.0; dimension],
            dimension,
            total_queries: AtomicU64::new(0),
            out_of_range_queries: AtomicU64::new(0),
        })
    }

    /// Returns a reference to per-dimension minimum values.
    pub fn mins(&self) -> &[f32] {
        &self.mins
    }

    /// Returns a reference to per-dimension maximum values.
    pub fn maxes(&self) -> &[f32] {
        &self.maxes
    }

    /// Returns the theoretical maximum quantization reconstruction error bound for dimension `dim`.
    ///
    /// According to INV-SQ8-ERROR-BOUND-1:
    /// $$e_i \le \frac{\text{max}_i - \text{min}_i}{2 \cdot 255} = \frac{\Delta_i}{510}$$
    pub fn max_reconstruction_error_per_dim(&self, dim: usize) -> Option<f32> {
        if dim < self.dimension {
            let range = self.maxes.get(dim)? - self.mins.get(dim)?;
            Some(range * SQ8_MAX_ERROR_FACTOR_PER_DIM)
        } else {
            None
        }
    }

    /// Calculates quantization drift for a single vector as the fraction of dimensions
    /// falling outside `[mins[i], maxes[i]]`.
    ///
    /// This is a **pure calculation** with no side-effects. It does NOT update
    /// cumulative query metrics (`total_queries`, `out_of_range_queries`).
    /// For stateful metric tracking across query history, see [`quantize`](Self::quantize)
    /// and [`drift_ratio`](Self::drift_ratio).
    #[cfg(test)]
    pub(crate) fn calculate_vector_drift(&self, vector: &[f32]) -> f32 {
        if self.dimension == 0 || vector.is_empty() {
            return 0.0;
        }
        let out_count = vector
            .iter()
            .zip(self.mins.iter().zip(self.maxes.iter()))
            .take(self.dimension)
            .filter(|(&v, (&min_v, &max_v))| v < min_v || v > max_v)
            .count();
        out_count as f32 / self.dimension as f32
    }

    /// Returns the fraction of quantized queries that contained values outside the trained min/max range.
    ///
    /// This is a **stateful metric** reflecting cumulative historical queries processed via
    /// [`quantize`](Self::quantize). Pure drift checks via [`calculate_vector_drift`](Self::calculate_vector_drift)
    /// do not update query counters or affect this ratio.
    #[cfg(test)]
    pub(crate) fn drift_ratio(&self) -> f32 {
        let total = self.total_queries.load(Ordering::Relaxed);
        if total == 0 {
            return 0.0;
        }
        let out = self.out_of_range_queries.load(Ordering::Relaxed);
        out as f32 / total as f32
    }

    /// Checks if recalibration / index rebuild is required based on cumulative quantization drift ratio.
    ///
    /// Requires at least 20 queries to avoid false positives on small initial samples.
    #[cfg(test)]
    pub(crate) fn is_rebuild_required(&self, threshold: f32) -> bool {
        let total = self.total_queries.load(Ordering::Relaxed);
        if total < 20 {
            return false;
        }
        self.drift_ratio() >= threshold
    }

    /// Quantizes an `f32` vector to `u8`.
    pub fn quantize(&self, vector: &[f32]) -> crate::error::Result<Vec<u8>> {
        let mut quantized = Vec::with_capacity(self.dimension);
        self.quantize_into(vector, &mut quantized)?;
        Ok(quantized)
    }

    /// Quantisiert `vector` in den wiederverwendbaren Puffer `out` (`VEC-WP-62`).
    pub(crate) fn quantize_into(
        &self,
        vector: &[f32],
        out: &mut Vec<u8>,
    ) -> crate::error::Result<()> {
        out.clear();
        if self.mins.len() < self.dimension
            || self.maxes.len() < self.dimension
            || self.scales.len() < self.dimension
        {
            return Err(crate::error::VectorError::InvalidInput(
                "Quantizer internal state is corrupted or inconsistent with dimension".into(),
            ));
        }

        if vector.len() != self.dimension {
            return Err(crate::error::VectorError::InvalidInput(format!(
                "Vector dimension mismatch: expected {}, got {}",
                self.dimension,
                vector.len()
            )));
        }

        crate::distance::validate_vector(vector)?;

        let mut is_out = false;
        for (i, &v) in vector.iter().enumerate().take(self.dimension) {
            let min_v = self.mins.get(i).copied().ok_or_else(|| {
                crate::error::VectorError::InvalidInput("Quantizer mins index out of bounds".into())
            })?;
            let max_v = self.maxes.get(i).copied().ok_or_else(|| {
                crate::error::VectorError::InvalidInput(
                    "Quantizer maxes index out of bounds".into(),
                )
            })?;
            if v < min_v || v > max_v {
                is_out = true;
                break;
            }
        }

        let total = self.total_queries.fetch_add(1, Ordering::Relaxed) + 1;
        let out_cnt = if is_out {
            self.out_of_range_queries.fetch_add(1, Ordering::Relaxed) + 1
        } else {
            self.out_of_range_queries.load(Ordering::Relaxed)
        };

        if total >= 20 && (out_cnt as f64 / total as f64) > 0.05 {
            let ratio = (out_cnt as f64 / total as f64) * 100.0;
            tracing::warn!(
                out_of_range_ratio = %format!("{:.1}%", ratio),
                total_queries = total,
                "Over 5% of quantized queries are outside the trained range — ScalarQuantizer recalibration is recommended."
            );
        }

        out.reserve(self.dimension);
        for (i, &v) in vector.iter().enumerate().take(self.dimension) {
            let min_v = self.mins.get(i).copied().ok_or_else(|| {
                crate::error::VectorError::InvalidInput("Quantizer mins index out of bounds".into())
            })?;
            let max_v = self.maxes.get(i).copied().ok_or_else(|| {
                crate::error::VectorError::InvalidInput(
                    "Quantizer maxes index out of bounds".into(),
                )
            })?;
            let scale_v = self.scales.get(i).copied().ok_or_else(|| {
                crate::error::VectorError::InvalidInput(
                    "Quantizer scales index out of bounds".into(),
                )
            })?;
            let clamped = v.clamp(min_v, max_v);
            let scaled = ((clamped - min_v) * scale_v).round().clamp(0.0, 255.0);
            let byte_val = crate::casting::f32_to_usize(scaled)
                .and_then(crate::casting::to_u8)
                .unwrap_or(0);
            out.push(byte_val);
        }

        Ok(())
    }

    /// Dequantizes a `u8` vector back to `f32`.
    pub fn dequantize(&self, vector: &[u8]) -> crate::error::Result<Vec<f32>> {
        if self.inv_scales.len() < self.dimension || self.mins.len() < self.dimension {
            return Err(crate::error::VectorError::InvalidInput(
                "Quantizer internal state is corrupted or inconsistent with dimension".into(),
            ));
        }

        if vector.len() != self.dimension {
            return Err(crate::error::VectorError::InvalidInput(format!(
                "Vector dimension mismatch: expected {}, got {}",
                self.dimension,
                vector.len()
            )));
        }

        let mut dequantized = Vec::with_capacity(self.dimension);
        for (i, &v) in vector.iter().enumerate().take(self.dimension) {
            let inv_scale_v = self.inv_scales.get(i).copied().ok_or_else(|| {
                crate::error::VectorError::InvalidInput(
                    "Quantizer inv_scales index out of bounds".into(),
                )
            })?;
            let min_v = self.mins.get(i).copied().ok_or_else(|| {
                crate::error::VectorError::InvalidInput("Quantizer mins index out of bounds".into())
            })?;
            dequantized.push(f32::from(v) * inv_scale_v + min_v);
        }

        Ok(dequantized)
    }

    /// Vorberechneter schneller Integer-Dot-Zustand für per-Dimension SQ8 (`B-350`):
    /// `q·x = K_q + w_scale · Σ (w_i · c_i)` mit `K_q = Σ q_i·m_i` in `f64`
    /// und `w_i = round((q_i·s_i) / w_scale) ∈ [-127, 127]`.
    pub(crate) fn prepare_i8_query(&self, query: &[f32]) -> (f64, f64, Vec<i8>) {
        let mut w_f64 = Vec::with_capacity(self.dimension.min(query.len()));
        let mut q_i8 = Vec::with_capacity(self.dimension.min(query.len()));
        let (k_q, w_scale) = self.prepare_i8_query_into(query, &mut w_f64, &mut q_i8);
        (k_q, w_scale, q_i8)
    }

    /// Wiederverwendbare Variante von [`Self::prepare_i8_query`] ohne Allokation im Steady-State.
    pub(crate) fn prepare_i8_query_into(
        &self,
        query: &[f32],
        w_f64: &mut Vec<f64>,
        q_i8: &mut Vec<i8>,
    ) -> (f64, f64) {
        w_f64.clear();
        q_i8.clear();
        let mut k_q = 0.0f64;
        let mut max_w = 0.0f64;
        for ((&qi, &inv_s), &min_v) in query
            .iter()
            .zip(self.inv_scales.iter())
            .zip(self.mins.iter())
            .take(self.dimension)
        {
            let qd = f64::from(qi);
            k_q += qd * f64::from(min_v);
            let w = qd * f64::from(inv_s);
            let aw = w.abs();
            if aw > max_w {
                max_w = aw;
            }
            w_f64.push(w);
        }
        let w_scale = if max_w > 0.0 { max_w / 127.0 } else { 0.0 };
        let inv_w = if w_scale > 0.0 { 1.0 / w_scale } else { 0.0 };
        for &w in w_f64.iter() {
            let scaled = (w * inv_w).round().clamp(-127.0, 127.0);
            #[expect(
                clippy::cast_possible_truncation,
                reason = "auf -127..=127 geklemmt und gerundet"
            )]
            let v = scaled as i8;
            q_i8.push(v);
        }
        (k_q, w_scale)
    }

    /// 4-Vektor-Batch-Skalarprodukt `q · x_j` über den exakten `u8 × i8 -> i32`-Kernel (`B-350`).
    #[expect(dead_code, reason = "Batch-Scan-Pfad für B-350/B-717")]
    pub(crate) fn asymmetric_dot_batch_x4(
        &self,
        query: &[f32],
        codes: [&[u8]; 4],
    ) -> crate::error::Result<[f64; 4]> {
        for c in codes {
            if c.len() != query.len() {
                return Err(crate::error::VectorError::InvalidInput(
                    "Vector dimensions must match".into(),
                ));
            }
        }
        let (k_q, w_scale, q_i8) = self.prepare_i8_query(query);
        let mut raw = [0i32; 4];
        contextra_simd::batch_dot_u8_i8_x4(&q_i8, codes, &mut raw)
            .map_err(|e| crate::error::VectorError::InvalidInput(e.to_string()))?;
        Ok([
            k_q + w_scale * f64::from(raw[0]),
            k_q + w_scale * f64::from(raw[1]),
            k_q + w_scale * f64::from(raw[2]),
            k_q + w_scale * f64::from(raw[3]),
        ])
    }

    /// Computes the asymmetric distance between an exact query and a quantized vector.
    /// Uses the fast integer `u8 × i8 -> i32` dot path for `DotProduct` (`B-350`)
    /// and the vectorized `euclidean_distance_sq_f32_u8` kernel for `Euclidean`.
    pub fn asymmetric_dist(
        &self,
        query: &[f32],
        quantized: &[u8],
        metric: DistanceMetric,
    ) -> crate::error::Result<f32> {
        if query.len() != quantized.len() {
            return Err(crate::error::VectorError::InvalidInput(
                "Vector dimensions must match".into(),
            ));
        }

        let acc = match crate::distance::kernel_metric(metric)? {
            contextra_simd::KernelMetric::Cosine => {
                // Feste 8-Lane-Akkumulatoren über geslicete Puffer: bricht die
                // Loop-Carried-Dependency auf `dot`/Normen und erlaubt LLVM-Auto-Vektorisierung
                // ohne `unsafe` und ohne Indexierung (V-04).
                let n = self
                    .dimension
                    .min(query.len())
                    .min(quantized.len())
                    .min(self.inv_scales.len())
                    .min(self.mins.len());
                let (Some(qs), Some(cs), Some(is), Some(ms)) = (
                    query.get(..n),
                    quantized.get(..n),
                    self.inv_scales.get(..n),
                    self.mins.get(..n),
                ) else {
                    return Ok(1.0);
                };
                let mut dot_acc = [0.0f32; 8];
                let mut nq_acc = [0.0f32; 8];
                let mut nd_acc = [0.0f32; 8];
                let q_ch = qs.chunks_exact(8);
                let c_ch = cs.chunks_exact(8);
                let i_ch = is.chunks_exact(8);
                let m_ch = ms.chunks_exact(8);
                let q_rem = q_ch.remainder();
                let c_rem = c_ch.remainder();
                let i_rem = i_ch.remainder();
                let m_rem = m_ch.remainder();
                for (((qc, cc), ic), mc) in q_ch.zip(c_ch).zip(i_ch).zip(m_ch) {
                    for ((((&qi, &qu8), &inv_s), &min_v), ((da, nqa), nda)) in
                        qc.iter().zip(cc.iter()).zip(ic.iter()).zip(mc.iter()).zip(
                            dot_acc
                                .iter_mut()
                                .zip(nq_acc.iter_mut())
                                .zip(nd_acc.iter_mut()),
                        )
                    {
                        let di = f32::from(qu8) * inv_s + min_v;
                        *da += qi * di;
                        *nqa += qi * qi;
                        *nda += di * di;
                    }
                }
                let mut dot = dot_acc.iter().map(|&v| f64::from(v)).sum::<f64>();
                let mut norm_q_sq = nq_acc.iter().map(|&v| f64::from(v)).sum::<f64>();
                let mut norm_d_sq = nd_acc.iter().map(|&v| f64::from(v)).sum::<f64>();
                for (((&qi, &qu8), &inv_s), &min_v) in q_rem
                    .iter()
                    .zip(c_rem.iter())
                    .zip(i_rem.iter())
                    .zip(m_rem.iter())
                {
                    let qd = f64::from(qi);
                    let di = f64::from(qu8) * f64::from(inv_s) + f64::from(min_v);
                    dot += qd * di;
                    norm_q_sq += qd * qd;
                    norm_d_sq += di * di;
                }

                if norm_q_sq <= 0.0 || norm_d_sq <= 0.0 {
                    1.0
                } else {
                    let sim = dot / (norm_q_sq.sqrt() * norm_d_sq.sqrt());
                    #[expect(
                        clippy::cast_possible_truncation,
                        reason = "Cosine-Distanz liegt in [0.0, 2.0]"
                    )]
                    let d = (1.0 - sim).max(0.0) as f32;
                    d
                }
            }
            contextra_simd::KernelMetric::Euclidean => {
                let dist_sq =
                    euclidean_distance_sq_f32_u8(query, quantized, &self.inv_scales, &self.mins);
                dist_sq.sqrt()
            }
            contextra_simd::KernelMetric::DotProduct => {
                let (k_q, w_scale, q_i8) = self.prepare_i8_query(query);
                let dot_i32 = contextra_simd::canonical_dot_u8_i8_i32(&q_i8, quantized);
                #[expect(
                    clippy::cast_possible_truncation,
                    reason = "Rueckgabewert der bestehenden API ist f32"
                )]
                let d = -(k_q + w_scale * f64::from(dot_i32)) as f32;
                d
            }
        };
        Ok(acc)
    }

    /// Computes symmetric (approximate) distance purely in u8.
    /// Optimized for zero allocations via inline dequantization, computing only the requested metric.
    pub fn symmetric_dist(
        &self,
        q1: &[u8],
        q2: &[u8],
        metric: DistanceMetric,
    ) -> crate::error::Result<f32> {
        if q1.len() != q2.len() {
            return Err(crate::error::VectorError::InvalidInput(
                "Vector dimensions must match".into(),
            ));
        }

        let acc = match crate::distance::kernel_metric(metric)? {
            contextra_simd::KernelMetric::Cosine => {
                let n = self
                    .dimension
                    .min(q1.len())
                    .min(q2.len())
                    .min(self.inv_scales.len())
                    .min(self.mins.len());
                let (Some(a_s), Some(b_s), Some(i_s), Some(m_s)) = (
                    q1.get(..n),
                    q2.get(..n),
                    self.inv_scales.get(..n),
                    self.mins.get(..n),
                ) else {
                    return Ok(1.0);
                };
                let mut dot_acc = [0.0f32; 8];
                let mut na_acc = [0.0f32; 8];
                let mut nb_acc = [0.0f32; 8];
                let a_ch = a_s.chunks_exact(8);
                let b_ch = b_s.chunks_exact(8);
                let i_ch = i_s.chunks_exact(8);
                let m_ch = m_s.chunks_exact(8);
                let a_rem = a_ch.remainder();
                let b_rem = b_ch.remainder();
                let i_rem = i_ch.remainder();
                let m_rem = m_ch.remainder();
                for (((ac, bc), ic), mc) in a_ch.zip(b_ch).zip(i_ch).zip(m_ch) {
                    for ((((&a, &b), &inv_s), &min_v), ((da, naa), nba)) in
                        ac.iter().zip(bc.iter()).zip(ic.iter()).zip(mc.iter()).zip(
                            dot_acc
                                .iter_mut()
                                .zip(na_acc.iter_mut())
                                .zip(nb_acc.iter_mut()),
                        )
                    {
                        let v1 = f32::from(a) * inv_s + min_v;
                        let v2 = f32::from(b) * inv_s + min_v;
                        *da += v1 * v2;
                        *naa += v1 * v1;
                        *nba += v2 * v2;
                    }
                }
                let mut dot: f32 = dot_acc.iter().sum();
                let mut norm_a_sq: f32 = na_acc.iter().sum();
                let mut norm_b_sq: f32 = nb_acc.iter().sum();
                for (((&a, &b), &inv_s), &min_v) in a_rem
                    .iter()
                    .zip(b_rem.iter())
                    .zip(i_rem.iter())
                    .zip(m_rem.iter())
                {
                    let v1 = f32::from(a) * inv_s + min_v;
                    let v2 = f32::from(b) * inv_s + min_v;
                    dot += v1 * v2;
                    norm_a_sq += v1 * v1;
                    norm_b_sq += v2 * v2;
                }
                if norm_a_sq <= 0.0 || norm_b_sq <= 0.0 {
                    1.0
                } else {
                    let sim = dot / (norm_a_sq.sqrt() * norm_b_sq.sqrt());
                    (1.0 - sim).max(0.0)
                }
            }
            contextra_simd::KernelMetric::Euclidean => {
                let mut dist_sq = 0.0_f32;
                for ((&a, &b), &inv_s) in q1
                    .iter()
                    .zip(q2.iter())
                    .zip(self.inv_scales.iter())
                    .take(self.dimension)
                {
                    let diff = (f32::from(a) - f32::from(b)) * inv_s;
                    dist_sq += diff * diff;
                }
                dist_sq.sqrt()
            }
            contextra_simd::KernelMetric::DotProduct => {
                let mut dot = 0.0_f32;
                for (((&a, &b), &inv_s), &min_v) in q1
                    .iter()
                    .zip(q2.iter())
                    .zip(self.inv_scales.iter())
                    .zip(self.mins.iter())
                    .take(self.dimension)
                {
                    let v1 = f32::from(a) * inv_s + min_v;
                    let v2 = f32::from(b) * inv_s + min_v;
                    dot += v1 * v2;
                }
                -dot
            }
        };
        Ok(acc)
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests;

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod quantize_validation_tests {
    use super::*;

    #[test]
    fn test_try_train_with_nan_returns_invalid_input() {
        let vec1 = vec![1.0, 2.0, 3.0];
        let vec2 = vec![1.0, f32::NAN, 3.0];
        let batch = vec![vec1.as_slice(), vec2.as_slice()];
        let res = ScalarQuantizer::try_train(&batch, 3);
        assert!(res.is_err());
        let err = res.unwrap_err();
        assert!(
            err.to_string().contains("NaN or infinite values"),
            "Expected error to mention NaN or infinite values, got: {err}"
        );
    }

    #[test]
    fn test_try_train_with_infinity_returns_invalid_input() {
        let vec1 = vec![1.0, 2.0, 3.0];
        let vec2 = vec![1.0, f32::INFINITY, 3.0];
        let batch = vec![vec1.as_slice(), vec2.as_slice()];
        let res = ScalarQuantizer::try_train(&batch, 3);
        assert!(res.is_err());
        let err = res.unwrap_err();
        assert!(
            err.to_string().contains("NaN or infinite values"),
            "Expected error to mention NaN or infinite values, got: {err}"
        );
    }

    #[test]
    fn test_drift_ratio_accumulation_and_pure_calculate_vector_drift() -> crate::error::Result<()> {
        let vec1 = vec![0.0, 5.0, 10.0];
        let vec2 = vec![10.0, 5.0, 0.0];
        let batch = vec![vec1.as_slice(), vec2.as_slice()];
        let sq = ScalarQuantizer::try_train(&batch, 3)?;

        assert_eq!(sq.drift_ratio(), 0.0);

        // Pure drift calculation does NOT modify drift ratio
        let out_of_bounds = vec![-5.0, 5.0, 15.0]; // 2 dimensions out of range
        let calc_drift = sq.calculate_vector_drift(&out_of_bounds);
        assert!((calc_drift - (2.0 / 3.0)).abs() < f32::EPSILON);
        assert_eq!(
            sq.drift_ratio(),
            0.0,
            "Pure drift calculation must not update drift ratio"
        );

        // Quantizing in-range vector -> 1 query, 0 out-of-range -> ratio = 0.0
        let _ = sq.quantize(&[5.0, 5.0, 5.0])?;
        assert_eq!(sq.drift_ratio(), 0.0);

        // Quantizing out-of-range vector -> 2 queries total, 1 out-of-range -> ratio = 0.5
        let _ = sq.quantize(&out_of_bounds)?;
        assert!((sq.drift_ratio() - 0.5).abs() < f32::EPSILON);

        Ok(())
    }

    #[test]
    fn test_sq8_theoretical_error_bound_property() -> crate::error::Result<()> {
        let dim = 4;
        let batch = [
            [-10.0, 0.0, 50.0, 100.0].as_slice(),
            [10.0, 100.0, 150.0, 200.0].as_slice(),
        ];
        let sq = ScalarQuantizer::try_train(&batch, dim)?;

        let test_vec = [0.0, 50.0, 100.0, 150.0];
        let q = sq.quantize(&test_vec)?;
        let deq = sq.dequantize(&q)?;

        for i in 0..dim {
            let max_bound = sq.max_reconstruction_error_per_dim(i).unwrap();
            let actual_err = (test_vec[i] - deq[i]).abs();
            assert!(
                actual_err <= max_bound + 1e-5,
                "Dim {i}: error {actual_err} exceeds bound {max_bound}"
            );
        }
        Ok(())
    }
}
