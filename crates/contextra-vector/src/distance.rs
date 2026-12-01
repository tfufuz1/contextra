// FILE-CONTEXT
// ZWECK: Crate-lokale Distanz-Abstraktion und skalare Referenzimplementierung ohne contextra-simd (WP-VEC-3, VEC-4).
// INVARIANTEN: Zero unsafe code in distance.rs (#![forbid(unsafe_code)]); INV-SIMD-FINITE-1; INV-SIMD-ALIGN-1.
// HOTSPOTS: compute_distance, compute_distance_trusted, compute_distance_f32_bytes_trusted, ScalarKernel, ScalarDistance

//! # Distance Computation Module
//!
//! This module defines the crate-local [`DistanceKernel`] trait, the contract adapter [`DistanceFn`],
//! [`Metric`] support and the safe, allocation-free scalar reference implementation [`ScalarKernel`]
//! according to architecture principles §3.1 and §3.3.

use crate::contract::{DistanceFn, Error as ContractError, Metric as ContractMetric};
use crate::error::Result;
use crate::error::VectorError;
use crate::types::DistanceMetric;

/// Raw integer sum components for u8 cosine similarity calculation.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct CosineSimilarityPartsU8 {
    /// Accumulated dot product $\sum a_i b_i$.
    pub dot: u32,
    /// Accumulated squared L2 norm $\sum a_i^2$.
    pub norm_a_sq: u32,
    /// Accumulated squared L2 norm $\sum b_i^2$.
    pub norm_b_sq: u32,
}

/// Distance kernel interface defining vector metrics and quantized distance operations.
pub trait DistanceKernel: Send + Sync + 'static {
    /// Computes distance between two slices after validating finiteness.
    fn distance(&self, metric: DistanceMetric, a: &[f32], b: &[f32]) -> Result<f32>;

    /// Computes distance between an f32 query and little-endian f32 byte slice after validating finiteness and alignment.
    fn distance_f32_bytes(&self, metric: DistanceMetric, a: &[f32], b_bytes: &[u8]) -> Result<f32>;

    /// Computes distance between pre-validated f32 slices.
    fn distance_trusted(&self, metric: DistanceMetric, a: &[f32], b: &[f32]) -> Result<f32>;

    /// Computes distance between pre-validated f32 slice and LE f32 byte slice.
    fn distance_f32_bytes_trusted(
        &self,
        metric: DistanceMetric,
        a: &[f32],
        b_bytes: &[u8],
    ) -> Result<f32>;

    /// Computes cosine distance between two f32 slices.
    fn cosine_distance(&self, a: &[f32], b: &[f32]) -> Result<f32>;

    /// Computes dot product distance (negative dot product) between two f32 slices.
    fn dot_product_distance(&self, a: &[f32], b: &[f32]) -> Result<f32>;

    /// Computes Euclidean distance between two f32 slices.
    fn euclidean_distance(&self, a: &[f32], b: &[f32]) -> Result<f32>;

    /// Computes squared Euclidean distance between two u8 slices.
    fn euclidean_distance_sq_u8(&self, a: &[u8], b: &[u8]) -> u32;

    /// Computes mixed f32/u8 squared Euclidean distance with dequantization.
    fn euclidean_distance_sq_f32_u8(
        &self,
        a: &[f32],
        b: &[u8],
        alphas: &[f32],
        mins: &[f32],
    ) -> f32;

    /// Computes unsigned integer dot product between two u8 byte slices.
    fn dot_product_u8(&self, a: &[u8], b: &[u8]) -> u32;

    /// Computes mixed f32/u8 dot product.
    fn dot_product_f32_u8(&self, a: &[f32], b: &[u8]) -> f32;

    /// Computes raw component parts for u8 cosine similarity.
    fn cosine_similarity_parts_u8(&self, a: &[u8], b: &[u8]) -> CosineSimilarityPartsU8;

    /// Normalizes a vector in-place to unit length.
    fn normalize_inplace(&self, v: &mut [f32]);
}

/// Complete, safe, scalar reference implementation using safe iterators and chunking.
#[derive(Debug, Clone, Copy, Default)]
pub struct ScalarKernel;

impl ScalarKernel {
    #[inline]
    fn validate_slices(a: &[f32], b: &[f32]) -> Result<()> {
        if a.len() != b.len() {
            return Err(VectorError::InvalidInput(format!(
                "Vector dimensions must match: {} != {}",
                a.len(),
                b.len()
            )));
        }
        validate_vector(a)?;
        validate_vector(b)?;
        Ok(())
    }

    #[inline]
    fn validate_bytes(a: &[f32], b_bytes: &[u8]) -> Result<()> {
        if b_bytes.len() % 4 != 0 {
            return Err(VectorError::InvalidInput(format!(
                "Byte slice length {} is not aligned to 4 bytes",
                b_bytes.len()
            )));
        }
        if b_bytes.len() / 4 != a.len() {
            return Err(VectorError::InvalidInput(format!(
                "Dimension mismatch: f32 slice len {} != byte float count {}",
                a.len(),
                b_bytes.len() / 4
            )));
        }
        validate_vector(a)?;
        for chunk in b_bytes.chunks_exact(4) {
            let mut arr = [0u8; 4];
            arr.copy_from_slice(chunk);
            let val = f32::from_le_bytes(arr);
            if !val.is_finite() {
                return Err(VectorError::InvalidInput(
                    "NaN or Infinity detected in vector bytes".into(),
                ));
            }
        }
        Ok(())
    }
}

impl DistanceKernel for ScalarKernel {
    #[inline]
    fn distance(&self, metric: DistanceMetric, a: &[f32], b: &[f32]) -> Result<f32> {
        Self::validate_slices(a, b)?;
        self.distance_trusted(metric, a, b)
    }

    #[inline]
    fn distance_f32_bytes(&self, metric: DistanceMetric, a: &[f32], b_bytes: &[u8]) -> Result<f32> {
        Self::validate_bytes(a, b_bytes)?;
        self.distance_f32_bytes_trusted(metric, a, b_bytes)
    }

    #[inline]
    fn distance_trusted(&self, metric: DistanceMetric, a: &[f32], b: &[f32]) -> Result<f32> {
        if a.len() != b.len() {
            return Err(VectorError::InvalidInput(format!(
                "Vector dimensions must match: {} != {}",
                a.len(),
                b.len()
            )));
        }
        match metric {
            DistanceMetric::Cosine => self.cosine_distance(a, b),
            DistanceMetric::Euclidean => self.euclidean_distance(a, b),
            DistanceMetric::DotProduct => self.dot_product_distance(a, b),
        }
    }

    #[inline]
    fn distance_f32_bytes_trusted(
        &self,
        metric: DistanceMetric,
        a: &[f32],
        b_bytes: &[u8],
    ) -> Result<f32> {
        if b_bytes.len() % 4 != 0 || b_bytes.len() / 4 != a.len() {
            return Err(VectorError::InvalidInput(format!(
                "Byte alignment or length mismatch: b_bytes len {}, a len {}",
                b_bytes.len(),
                a.len()
            )));
        }
        match metric {
            DistanceMetric::Cosine => {
                let mut dot = 0.0f32;
                let mut norm_a = 0.0f32;
                let mut norm_b = 0.0f32;

                for (&x, chunk) in a.iter().zip(b_bytes.chunks_exact(4)) {
                    let mut arr = [0u8; 4];
                    arr.copy_from_slice(chunk);
                    let b_val = f32::from_le_bytes(arr);
                    dot += x * b_val;
                    norm_a += x * x;
                    norm_b += b_val * b_val;
                }

                if norm_a == 0.0 || norm_b == 0.0 {
                    Ok(1.0)
                } else {
                    let denom = norm_a.sqrt() * norm_b.sqrt();
                    let sim = (dot / denom).clamp(-1.0, 1.0);
                    Ok(1.0 - sim)
                }
            }
            DistanceMetric::Euclidean => {
                let mut sum = 0.0f32;
                for (&x, chunk) in a.iter().zip(b_bytes.chunks_exact(4)) {
                    let mut arr = [0u8; 4];
                    arr.copy_from_slice(chunk);
                    let b_val = f32::from_le_bytes(arr);
                    let diff = x - b_val;
                    sum += diff * diff;
                }
                Ok(sum.sqrt())
            }
            DistanceMetric::DotProduct => {
                let mut dot = 0.0f32;
                for (&x, chunk) in a.iter().zip(b_bytes.chunks_exact(4)) {
                    let mut arr = [0u8; 4];
                    arr.copy_from_slice(chunk);
                    let b_val = f32::from_le_bytes(arr);
                    dot += x * b_val;
                }
                Ok(-dot)
            }
        }
    }

    #[inline]
    fn cosine_distance(&self, a: &[f32], b: &[f32]) -> Result<f32> {
        if a.len() != b.len() {
            return Err(VectorError::InvalidInput(
                "Vector dimensions must match".into(),
            ));
        }
        let mut dot = 0.0f32;
        let mut norm_a = 0.0f32;
        let mut norm_b = 0.0f32;

        for (&x, &y) in a.iter().zip(b.iter()) {
            dot += x * y;
            norm_a += x * x;
            norm_b += y * y;
        }

        if norm_a == 0.0 || norm_b == 0.0 {
            return Ok(1.0);
        }

        let denom = norm_a.sqrt() * norm_b.sqrt();
        let sim = (dot / denom).clamp(-1.0, 1.0);
        Ok(1.0 - sim)
    }

    #[inline]
    fn dot_product_distance(&self, a: &[f32], b: &[f32]) -> Result<f32> {
        if a.len() != b.len() {
            return Err(VectorError::InvalidInput(
                "Vector dimensions must match".into(),
            ));
        }
        let mut dot = 0.0f32;
        for (&x, &y) in a.iter().zip(b.iter()) {
            dot += x * y;
        }
        Ok(-dot)
    }

    #[inline]
    fn euclidean_distance(&self, a: &[f32], b: &[f32]) -> Result<f32> {
        if a.len() != b.len() {
            return Err(VectorError::InvalidInput(
                "Vector dimensions must match".into(),
            ));
        }
        let mut sum = 0.0f32;
        for (&x, &y) in a.iter().zip(b.iter()) {
            let diff = x - y;
            sum += diff * diff;
        }
        Ok(sum.sqrt())
    }

    #[inline]
    fn euclidean_distance_sq_u8(&self, a: &[u8], b: &[u8]) -> u32 {
        let mut sum = 0u32;
        for (&x, &y) in a.iter().zip(b.iter()) {
            let diff = (x as i32) - (y as i32);
            let abs_diff = diff.unsigned_abs();
            sum += abs_diff * abs_diff;
        }
        sum
    }

    #[inline]
    fn euclidean_distance_sq_f32_u8(
        &self,
        a: &[f32],
        b: &[u8],
        alphas: &[f32],
        mins: &[f32],
    ) -> f32 {
        let mut sum = 0.0f32;
        for (((&x, &y_u8), &alpha), &min_val) in
            a.iter().zip(b.iter()).zip(alphas.iter()).zip(mins.iter())
        {
            let y_f32 = (y_u8 as f32) * alpha + min_val;
            let diff = x - y_f32;
            sum += diff * diff;
        }
        sum
    }

    #[inline]
    fn dot_product_u8(&self, a: &[u8], b: &[u8]) -> u32 {
        let mut dot = 0u32;
        for (&x, &y) in a.iter().zip(b.iter()) {
            dot += (x as u32) * (y as u32);
        }
        dot
    }

    #[inline]
    fn dot_product_f32_u8(&self, a: &[f32], b: &[u8]) -> f32 {
        let mut dot = 0.0f32;
        for (&x, &y) in a.iter().zip(b.iter()) {
            dot += x * (y as f32);
        }
        dot
    }

    #[inline]
    fn cosine_similarity_parts_u8(&self, a: &[u8], b: &[u8]) -> CosineSimilarityPartsU8 {
        let mut dot = 0u32;
        let mut norm_a_sq = 0u32;
        let mut norm_b_sq = 0u32;

        for (&x_u8, &y_u8) in a.iter().zip(b.iter()) {
            let x = x_u8 as u32;
            let y = y_u8 as u32;
            dot += x * y;
            norm_a_sq += x * x;
            norm_b_sq += y * y;
        }

        CosineSimilarityPartsU8 {
            dot,
            norm_a_sq,
            norm_b_sq,
        }
    }

    #[inline]
    fn normalize_inplace(&self, v: &mut [f32]) {
        let norm = v.iter().map(|x| x * x).sum::<f32>().sqrt();
        if norm > 0.0 {
            let inv_norm = 1.0 / norm;
            for x in v.iter_mut() {
                *x *= inv_norm;
            }
        }
    }
}

// ---------------------------------------------------------------------------
// DistanceFn & Metric Crate-Local Adapter (Baukasten Contract Klasse A)
// ---------------------------------------------------------------------------

/// Crate-local scalar distance function implementing [`DistanceFn`].
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScalarDistance {
    pub metric: ContractMetric,
}

impl ScalarDistance {
    pub const fn new(metric: ContractMetric) -> Self {
        Self { metric }
    }

    /// Computes distance with strict validation of finiteness and dimension match.
    pub fn compute(&self, a: &[f32], b: &[f32]) -> core::result::Result<f32, ContractError> {
        if a.len() != b.len() {
            return Err(ContractError::InvalidInput(
                "Vektordimensionen stimmen nicht überein",
            ));
        }
        if a.iter().any(|v| !v.is_finite()) || b.iter().any(|v| !v.is_finite()) {
            return Err(ContractError::InvalidInput(
                "Vektor enthält NaN oder Unendlich",
            ));
        }
        match self.metric {
            ContractMetric::Cosine => {
                let mut dot = 0.0f32;
                let mut norm_a = 0.0f32;
                let mut norm_b = 0.0f32;
                for (&x, &y) in a.iter().zip(b.iter()) {
                    dot += x * y;
                    norm_a += x * x;
                    norm_b += y * y;
                }
                if norm_a == 0.0 || norm_b == 0.0 {
                    Ok(1.0)
                } else {
                    let denom = norm_a.sqrt() * norm_b.sqrt();
                    let sim = (dot / denom).clamp(-1.0, 1.0);
                    Ok(1.0 - sim)
                }
            }
            ContractMetric::Euclidean => {
                let mut sum = 0.0f32;
                for (&x, &y) in a.iter().zip(b.iter()) {
                    let diff = x - y;
                    sum += diff * diff;
                }
                Ok(sum.sqrt())
            }
            ContractMetric::DotProduct => {
                let mut dot = 0.0f32;
                for (&x, &y) in a.iter().zip(b.iter()) {
                    dot += x * y;
                }
                Ok(-dot)
            }
        }
    }
}

impl DistanceFn for ScalarDistance {
    #[inline]
    fn distance(&self, a: &[f32], b: &[f32]) -> f32 {
        self.compute(a, b).unwrap_or(f32::NAN)
    }
}

/// Dynamic adapter enabling any injected [`DistanceFn`] to be used as a [`DistanceKernel`].
#[derive(Clone)]
pub struct InjectedDistanceKernel<D: DistanceFn> {
    pub distance_fn: D,
}

impl<D: DistanceFn + 'static> InjectedDistanceKernel<D> {
    pub fn new(distance_fn: D) -> Self {
        Self { distance_fn }
    }
}

impl<D: DistanceFn + 'static> DistanceKernel for InjectedDistanceKernel<D> {
    #[inline]
    fn distance(&self, _metric: DistanceMetric, a: &[f32], b: &[f32]) -> Result<f32> {
        ScalarKernel::validate_slices(a, b)?;
        let d = self.distance_fn.distance(a, b);
        if d.is_nan() {
            Err(VectorError::InvalidInput(
                "Distance computation produced NaN".into(),
            ))
        } else {
            Ok(d)
        }
    }

    #[inline]
    fn distance_f32_bytes(&self, metric: DistanceMetric, a: &[f32], b_bytes: &[u8]) -> Result<f32> {
        ScalarKernel.distance_f32_bytes(metric, a, b_bytes)
    }

    #[inline]
    fn distance_trusted(&self, _metric: DistanceMetric, a: &[f32], b: &[f32]) -> Result<f32> {
        Ok(self.distance_fn.distance(a, b))
    }

    #[inline]
    fn distance_f32_bytes_trusted(
        &self,
        metric: DistanceMetric,
        a: &[f32],
        b_bytes: &[u8],
    ) -> Result<f32> {
        ScalarKernel.distance_f32_bytes_trusted(metric, a, b_bytes)
    }

    #[inline]
    fn cosine_distance(&self, a: &[f32], b: &[f32]) -> Result<f32> {
        ScalarKernel.cosine_distance(a, b)
    }

    #[inline]
    fn dot_product_distance(&self, a: &[f32], b: &[f32]) -> Result<f32> {
        ScalarKernel.dot_product_distance(a, b)
    }

    #[inline]
    fn euclidean_distance(&self, a: &[f32], b: &[f32]) -> Result<f32> {
        ScalarKernel.euclidean_distance(a, b)
    }

    #[inline]
    fn euclidean_distance_sq_u8(&self, a: &[u8], b: &[u8]) -> u32 {
        ScalarKernel.euclidean_distance_sq_u8(a, b)
    }

    #[inline]
    fn euclidean_distance_sq_f32_u8(
        &self,
        a: &[f32],
        b: &[u8],
        alphas: &[f32],
        mins: &[f32],
    ) -> f32 {
        ScalarKernel.euclidean_distance_sq_f32_u8(a, b, alphas, mins)
    }

    #[inline]
    fn dot_product_u8(&self, a: &[u8], b: &[u8]) -> u32 {
        ScalarKernel.dot_product_u8(a, b)
    }

    #[inline]
    fn dot_product_f32_u8(&self, a: &[f32], b: &[u8]) -> f32 {
        ScalarKernel.dot_product_f32_u8(a, b)
    }

    #[inline]
    fn cosine_similarity_parts_u8(&self, a: &[u8], b: &[u8]) -> CosineSimilarityPartsU8 {
        ScalarKernel.cosine_similarity_parts_u8(a, b)
    }

    #[inline]
    fn normalize_inplace(&self, v: &mut [f32]) {
        ScalarKernel.normalize_inplace(v);
    }
}

// ---------------------------------------------------------------------------
// Standalone Functions & Backward Compatibility Helper
// ---------------------------------------------------------------------------

/// Validates that a vector does not contain NaN or infinite values (INV-SIMD-FINITE-1).
#[inline]
pub fn validate_vector(vec: &[f32]) -> Result<()> {
    // Delegation an contextra-simd (verzweigungsfreie Bit-Prüfung). Der Fehlertext bleibt
    // exakt erhalten: `map_simd_err` würde das Präfix "invalid input: " ergänzen.
    contextra_simd::validate_vector(vec)
        .map_err(|_| VectorError::InvalidInput("NaN or Infinity detected in vector".into()))
}

#[inline]
fn map_simd_metric(metric: DistanceMetric) -> contextra_simd::DistanceMetric {
    match metric {
        DistanceMetric::Cosine => contextra_simd::DistanceMetric::Cosine,
        DistanceMetric::Euclidean => contextra_simd::DistanceMetric::Euclidean,
        DistanceMetric::DotProduct => contextra_simd::DistanceMetric::DotProduct,
    }
}

#[inline]
fn map_simd_err(err: contextra_simd::SimdError) -> VectorError {
    VectorError::InvalidInput(err.to_string())
}

/// Berechnet die Distanz zwischen zwei unvalidierten `f32`-Vektoren (inkl. NaN/Inf-Prüfung)
/// über die SIMD-beschleunigte `contextra-simd`-Schicht (0 % `unsafe` in `contextra-vector`).
#[inline]
pub fn compute_distance(a: &[f32], b: &[f32], metric: DistanceMetric) -> Result<f32> {
    validate_vector(a)?;
    validate_vector(b)?;
    compute_distance_trusted(a, b, metric)
}

/// Berechnet die Distanz zwischen zwei bereits validierten `f32`-Vektoren (ohne NaN-Scan)
/// über `contextra-simd`.
#[inline]
pub fn compute_distance_trusted(a: &[f32], b: &[f32], metric: DistanceMetric) -> Result<f32> {
    contextra_simd::compute_distance_trusted(a, b, map_simd_metric(metric)).map_err(map_simd_err)
}

/// Berechnet die Distanz zwischen einem validierten `f32`-Vektor und rohen Little-Endian-`f32`-Bytes
/// über `contextra-simd`.
#[inline]
pub fn compute_distance_f32_bytes_trusted(
    a: &[f32],
    b_bytes: &[u8],
    metric: DistanceMetric,
) -> Result<f32> {
    contextra_simd::compute_distance_f32_bytes_trusted(a, b_bytes, map_simd_metric(metric))
        .map_err(map_simd_err)
}

#[inline]
pub fn cosine_distance(a: &[f32], b: &[f32]) -> Result<f32> {
    contextra_simd::cosine_distance(a, b).map_err(map_simd_err)
}

#[inline]
pub fn dot_product_distance(a: &[f32], b: &[f32]) -> Result<f32> {
    contextra_simd::dot_product_distance(a, b).map_err(map_simd_err)
}

#[inline]
pub fn euclidean_distance(a: &[f32], b: &[f32]) -> Result<f32> {
    contextra_simd::euclidean_distance(a, b).map_err(map_simd_err)
}

/// Berechnet die quadrierte euklidische Distanz zwischen zwei `u8`-Vektoren (fail-closed).
#[inline]
pub fn try_euclidean_distance_sq_u8(a: &[u8], b: &[u8]) -> Result<u32> {
    contextra_simd::euclidean_distance_sq_u8(a, b).map_err(map_simd_err)
}

/// Berechnet das ganzzahlige Skalarprodukt zwischen zwei `u8`-Vektoren (fail-closed).
#[inline]
pub fn try_dot_product_u8(a: &[u8], b: &[u8]) -> Result<u32> {
    contextra_simd::dot_product_u8(a, b).map_err(map_simd_err)
}

/// Berechnet die Kosinus-Komponenten (`dot`, `norm_a_sq`, `norm_b_sq`) für zwei `u8`-Vektoren (fail-closed).
#[inline]
pub fn try_cosine_similarity_parts_u8(a: &[u8], b: &[u8]) -> Result<CosineSimilarityPartsU8> {
    contextra_simd::cosine_similarity_parts_u8(a, b)
        .map(|p| CosineSimilarityPartsU8 {
            dot: p.dot,
            norm_a_sq: p.norm_a_sq,
            norm_b_sq: p.norm_b_sq,
        })
        .map_err(map_simd_err)
}

/// Unfehlbare Kompatibilitäts-Fassade zu [`DistanceKernel::euclidean_distance_sq_u8`]
/// (`zip`-Semantik bei ungleichen Längen). Für fail-closed Aufrufer siehe [`try_euclidean_distance_sq_u8`].
#[inline]
pub fn euclidean_distance_sq_u8(a: &[u8], b: &[u8]) -> u32 {
    if a.len() == b.len() {
        match contextra_simd::euclidean_distance_sq_u8(a, b) {
            Ok(v) => v,
            Err(err) => {
                tracing::warn!(error = %err, "contextra-simd euclidean_distance_sq_u8 failed unexpectedly; falling back to ScalarKernel");
                ScalarKernel.euclidean_distance_sq_u8(a, b)
            }
        }
    } else {
        ScalarKernel.euclidean_distance_sq_u8(a, b)
    }
}

#[inline]
pub fn euclidean_distance_sq_f32_u8(a: &[f32], b: &[u8], alphas: &[f32], mins: &[f32]) -> f32 {
    ScalarKernel.euclidean_distance_sq_f32_u8(a, b, alphas, mins)
}

/// Unfehlbare Kompatibilitäts-Fassade zu [`DistanceKernel::dot_product_u8`]
/// (`zip`-Semantik bei ungleichen Längen). Für fail-closed Aufrufer siehe [`try_dot_product_u8`].
#[inline]
pub fn dot_product_u8(a: &[u8], b: &[u8]) -> u32 {
    if a.len() == b.len() {
        match contextra_simd::dot_product_u8(a, b) {
            Ok(v) => v,
            Err(err) => {
                tracing::warn!(error = %err, "contextra-simd dot_product_u8 failed unexpectedly; falling back to ScalarKernel");
                ScalarKernel.dot_product_u8(a, b)
            }
        }
    } else {
        ScalarKernel.dot_product_u8(a, b)
    }
}

#[inline]
pub fn dot_product_f32_u8(a: &[f32], b: &[u8]) -> f32 {
    ScalarKernel.dot_product_f32_u8(a, b)
}

/// Unfehlbare Kompatibilitäts-Fassade zu [`DistanceKernel::cosine_similarity_parts_u8`]
/// (`zip`-Semantik bei ungleichen Längen). Für fail-closed Aufrufer siehe [`try_cosine_similarity_parts_u8`].
#[inline]
pub fn cosine_similarity_parts_u8(a: &[u8], b: &[u8]) -> CosineSimilarityPartsU8 {
    if a.len() == b.len() {
        match contextra_simd::cosine_similarity_parts_u8(a, b) {
            Ok(p) => CosineSimilarityPartsU8 {
                dot: p.dot,
                norm_a_sq: p.norm_a_sq,
                norm_b_sq: p.norm_b_sq,
            },
            Err(err) => {
                tracing::warn!(error = %err, "contextra-simd cosine_similarity_parts_u8 failed unexpectedly; falling back to ScalarKernel");
                ScalarKernel.cosine_similarity_parts_u8(a, b)
            }
        }
    } else {
        ScalarKernel.cosine_similarity_parts_u8(a, b)
    }
}

#[inline]
pub fn normalize_inplace(v: &mut [f32]) {
    ScalarKernel.normalize_inplace(v);
}

#[inline]
pub fn cosine_distance_scalar(a: &[f32], b: &[f32]) -> f32 {
    ScalarKernel.cosine_distance(a, b).unwrap_or(1.0)
}

#[inline]
pub fn dot_product_scalar(a: &[f32], b: &[f32]) -> f32 {
    ScalarKernel.dot_product_distance(a, b).unwrap_or(0.0)
}

#[inline]
pub fn euclidean_distance_scalar(a: &[f32], b: &[f32]) -> f32 {
    ScalarKernel.euclidean_distance(a, b).unwrap_or(0.0)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::DistanceMetric;

    #[test]
    fn test_scalar_distance_contract() {
        let sd = ScalarDistance::new(ContractMetric::Euclidean);
        let a = [0.0, 3.0];
        let b = [4.0, 0.0];
        assert_eq!(sd.distance(&a, &b), 5.0);
        assert_eq!(sd.compute(&a, &b).unwrap(), 5.0);

        let sd_cos = ScalarDistance::new(ContractMetric::Cosine);
        let c1 = [1.0, 0.0];
        let c2 = [0.0, 1.0];
        assert_eq!(sd_cos.distance(&c1, &c2), 1.0);

        let sd_dot = ScalarDistance::new(ContractMetric::DotProduct);
        assert_eq!(sd_dot.distance(&c1, &c2), 0.0);
    }

    #[test]
    fn test_scalar_distance_nan_rejection() {
        let sd = ScalarDistance::new(ContractMetric::Euclidean);
        let a = [0.0, f32::NAN];
        let b = [4.0, 0.0];
        assert!(sd.compute(&a, &b).is_err());
        assert!(sd.distance(&a, &b).is_nan());
    }

    #[test]
    fn test_compute_distance_f32_bytes_equivalence() {
        let dims = [1, 7, 16, 32, 64, 128, 768];
        let metrics = [
            DistanceMetric::Cosine,
            DistanceMetric::Euclidean,
            DistanceMetric::DotProduct,
        ];

        for &dim in &dims {
            let query: Vec<f32> = (0..dim).map(|i| (i as f32 * 0.17).sin()).collect();
            let target: Vec<f32> = (0..dim).map(|i| ((i + 3) as f32 * 0.23).cos()).collect();

            let mut target_bytes = Vec::with_capacity(dim * 4);
            for &val in &target {
                target_bytes.extend_from_slice(&val.to_le_bytes());
            }

            for &metric in &metrics {
                let dist_trusted = compute_distance_trusted(&query, &target, metric).unwrap();
                let dist_bytes =
                    compute_distance_f32_bytes_trusted(&query, &target_bytes, metric).unwrap();

                let diff = (dist_trusted - dist_bytes).abs();
                assert!(
                    diff < 1e-5,
                    "Unaligned byte kernel mismatch for {:?} at dim {dim}: trusted={dist_trusted}, bytes={dist_bytes}, diff={diff}",
                    metric
                );
            }
        }
    }

    #[test]
    fn test_public_compute_distance_api_sanity() {
        let v1 = vec![1.0, 0.0, 0.0];
        let v2 = vec![0.0, 1.0, 0.0];

        let cos = compute_distance(&v1, &v2, DistanceMetric::Cosine).expect("cosine");
        assert!((cos - 1.0).abs() < 1e-5);

        let euc = compute_distance(&v1, &v2, DistanceMetric::Euclidean).expect("euclidean");
        assert!((euc - 2.0_f32.sqrt()).abs() < 1e-5);

        let dot = compute_distance(&v1, &v2, DistanceMetric::DotProduct).expect("dot");
        assert_eq!(dot, 0.0);
    }

    #[test]
    fn test_distances_match_scalar() {
        let a = vec![1.0, 2.0, 3.0, 4.0, 5.0, 6.0, 7.0, 8.0, 9.0];
        let b = vec![9.0, 8.0, 7.0, 6.0, 5.0, 4.0, 3.0, 2.0, 1.0];

        let dot_scalar = dot_product_scalar(&a, &b);
        let d = compute_distance(&a, &b, DistanceMetric::DotProduct).expect("test");
        assert!((dot_scalar - d).abs() < 1e-6);

        let euc_scalar = euclidean_distance_scalar(&a, &b);
        let euc_simd = compute_distance(&a, &b, DistanceMetric::Euclidean).expect("test");
        assert!((euc_scalar - euc_simd).abs() < 1e-6);

        let cos_scalar = cosine_distance_scalar(&a, &b);
        let cos_simd = compute_distance(&a, &b, DistanceMetric::Cosine).expect("test");
        assert!((cos_scalar - cos_simd).abs() < 1e-6);
    }

    #[test]
    fn test_try_u8_distances_match_scalar_and_fail_closed_on_mismatch() {
        for dim in [64usize, 128, 257] {
            let a: Vec<u8> = (0..dim).map(|i| ((i * 17 + 128) % 256) as u8).collect();
            let b: Vec<u8> = (0..dim).map(|i| ((i * 23 + 193) % 256) as u8).collect();

            assert_eq!(
                try_dot_product_u8(&a, &b).expect("matching len"),
                ScalarKernel.dot_product_u8(&a, &b)
            );
            assert_eq!(
                try_euclidean_distance_sq_u8(&a, &b).expect("matching len"),
                ScalarKernel.euclidean_distance_sq_u8(&a, &b)
            );
            assert_eq!(
                try_cosine_similarity_parts_u8(&a, &b).expect("matching len"),
                ScalarKernel.cosine_similarity_parts_u8(&a, &b)
            );
        }

        let short = [1u8, 2, 3];
        let long = [1u8, 2, 3, 4];
        assert!(matches!(
            try_dot_product_u8(&short, &long),
            Err(VectorError::InvalidInput(_))
        ));
        assert!(matches!(
            try_euclidean_distance_sq_u8(&short, &long),
            Err(VectorError::InvalidInput(_))
        ));
        assert!(matches!(
            try_cosine_similarity_parts_u8(&short, &long),
            Err(VectorError::InvalidInput(_))
        ));
    }
}
