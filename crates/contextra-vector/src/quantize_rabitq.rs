// FILE-CONTEXT
// ZWECK: RaBitQ-Quantisierer (Binär-Quantisierung mit orthogonaler Rotation und Fehlerkorrektur).
// INVARIANTEN: Zero-Panic (keine .unwrap()/.expect() in Produktionscode), NaN-Scan beim Input.
// NICHT-OFFENSICHTLICH: Orthogonale Rotation R R^T = I per Gram-Schmidt erlaubt isometry-erhaltende Binarisierung.
// HOTSPOTS: quantize_rabitq.rs (RaBitQQuantizer::try_train, quantize, asymmetric_distance)

//! RaBitQ Quantizer behind feature flag `experimental-rabitq`.
//!
//! RaBitQ applies a random orthogonal rotation to high-dimensional vectors,
//! binarizes the rotated components into 1-bit codes, and stores scalar metadata
//! (norm and average absolute magnitude) for asymmetric distance estimation.
//!
//! # Mathematical Derivation
//! Given an input vector $x \in \mathbb{R}^D$ and a random orthogonal rotation matrix $R \in \mathbb{R}^{D \times D}$ ($R R^T = I$):
//! 1. Rotated vector: $x' = R x$, with norm $\|x'\| = \|x\|$.
//! 2. Sign binarization: $b_i = \mathbb{I}(x'_i \ge 0) \in \{0, 1\}$.
//! 3. Reconstructed rotated vector estimate: $\hat{x}'_i = c_s \cdot \bar{s} \cdot (2 b_i - 1)$, where $\bar{s} = \frac{1}{D} \sum_{i=0}^{D-1} |x'_i|$ and $c_s = \frac{\pi}{2} \approx 1.5707963$.
//!    The factor $c_s = \frac{\pi}{2}$ compensates for sign binarization attenuation under random orthogonal rotation (Gao & Long, 2024), where $\mathbb{E}\left[\bar{s} \sum q'_i \text{sgn}(x'_i)\right] = \frac{2}{\pi} \langle q, x \rangle$, ensuring $\mathbb{E}[\langle q', \hat{x}' \rangle] = \langle q, x \rangle$.
//! 4. Asymmetric inner product estimation for query $q$ (rotated $q' = R q$):
//!    $$\langle q, x \rangle = \langle q', x' \rangle \approx c_s \bar{s} \sum_{i=0}^{D-1} q'_i (2 b_i - 1)$$
//! 5. Asymmetric Euclidean distance estimation:
//!    $$d(q, x) = \sqrt{\max\left(0, \|q\|^2 + \|x\|^2 - 2 \langle q', \hat{x}' \rangle\right)}$$

use crate::error::Result;
use crate::error::VectorError;
use serde::{Deserialize, Serialize};

/// RaBitQ Quantizer with random orthogonal rotation and scalar metadata.
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(try_from = "RaBitQRepr")]
pub struct RaBitQQuantizer {
    dimension: usize,
    /// Row-major orthogonal rotation matrix R of size dimension x dimension.
    rotation_matrix: Vec<f32>,
}

/// Ungeprüfte Serialisierungsform; nur [`TryFrom`] macht daraus einen Quantisierer.
#[derive(Deserialize)]
struct RaBitQRepr {
    dimension: usize,
    rotation_matrix: Vec<f32>,
}

impl TryFrom<RaBitQRepr> for RaBitQQuantizer {
    type Error = VectorError;

    fn try_from(repr: RaBitQRepr) -> Result<Self> {
        let RaBitQRepr {
            dimension,
            rotation_matrix,
        } = repr;
        if dimension == 0 {
            return Err(VectorError::InvalidInput(
                "RaBitQQuantizer dimension must be greater than 0".into(),
            ));
        }
        if dimension.checked_mul(dimension) != Some(rotation_matrix.len()) {
            return Err(VectorError::InvalidInput(format!(
                "RaBitQ rotation matrix has {} entries, dimension {dimension} needs its square",
                rotation_matrix.len()
            )));
        }
        if !rotation_matrix.iter().all(|v| v.is_finite()) {
            return Err(VectorError::InvalidInput(
                "RaBitQ rotation matrix contains a non-finite value".into(),
            ));
        }
        Ok(Self {
            dimension,
            rotation_matrix,
        })
    }
}

impl RaBitQQuantizer {
    /// Safely trains a `RaBitQQuantizer` for vectors of the specified `dimension` with a default seed.
    pub fn try_train(vectors: &[Vec<f32>], dimension: usize) -> Result<Self> {
        let default_seed =
            0x0A_B1_0C_u64.wrapping_add(u64::try_from(dimension).unwrap_or(u64::MAX));
        Self::try_train_with_seed(vectors, dimension, default_seed)
    }

    /// Safely trains a `RaBitQQuantizer` for vectors of the specified `dimension` with an explicit injected `seed`.
    ///
    /// Generates a deterministic orthogonal matrix $R \in \mathbb{R}^{D \times D}$ using
    /// Gram-Schmidt orthogonalization on a seeded Gaussian matrix.
    ///
    /// Returns `VectorError::InvalidInput` if `dimension` is 0 or if any vector in `vectors`
    /// contains NaN / infinite values or has a dimension mismatch.
    pub fn try_train_with_seed(vectors: &[Vec<f32>], dimension: usize, seed: u64) -> Result<Self> {
        if dimension == 0 {
            return Err(VectorError::InvalidInput(
                "RaBitQQuantizer dimension must be greater than 0".into(),
            ));
        }

        for (idx, vec) in vectors.iter().enumerate() {
            if vec.len() != dimension {
                return Err(VectorError::InvalidInput(format!(
                    "Vector at index {idx} has dimension {}, expected {dimension}",
                    vec.len()
                )));
            }
            for &val in vec {
                if !val.is_finite() {
                    return Err(VectorError::InvalidInput(format!(
                        "Vector at index {idx} contains non-finite value: {val}"
                    )));
                }
            }
        }

        let rotation_matrix = generate_orthogonal_matrix(dimension, seed)?;

        Ok(Self {
            dimension,
            rotation_matrix,
        })
    }

    /// Returns the vector dimension supported by this quantizer.
    pub fn dimension(&self) -> usize {
        self.dimension
    }

    /// Returns the expected byte length of quantized codes (`dimension.div_ceil(8) + 8` bytes).
    pub fn code_length(&self) -> usize {
        self.dimension.div_ceil(8) + 8
    }

    /// Quantizes a single $f32$ vector into a RaBitQ packed bitcode buffer.
    ///
    /// The returned code consists of:
    /// - $\lceil D / 8 \rceil$ bytes of packed sign bits.
    /// - 4 bytes: $\|x\|^2$ ($f32$ little-endian).
    /// - 4 bytes: $\bar{s}$ ($f32$ little-endian).
    pub fn quantize(&self, vector: &[f32]) -> Result<Vec<u8>> {
        if vector.len() != self.dimension {
            return Err(VectorError::InvalidInput(format!(
                "Vector dimension mismatch: expected {}, got {}",
                self.dimension,
                vector.len()
            )));
        }

        for &val in vector {
            if !val.is_finite() {
                return Err(VectorError::InvalidInput(format!(
                    "Cannot quantize vector containing non-finite value: {val}"
                )));
            }
        }

        let bit_bytes = self.dimension.div_ceil(8);
        let mut code = vec![0u8; bit_bytes];

        // 1. Compute squared norm of original vector
        let norm_sq: f32 = vector.iter().map(|&x| x * x).sum();

        // 2. Rotate vector x' = R * x
        let mut sum_abs = 0.0f32;

        for (i, row) in self
            .rotation_matrix
            .chunks_exact(self.dimension)
            .take(self.dimension)
            .enumerate()
        {
            let val: f32 = row.iter().zip(vector.iter()).map(|(&r, &v)| r * v).sum();
            sum_abs += val.abs();

            if val >= 0.0 {
                if let Some(b) = code.get_mut(i / 8) {
                    *b |= 1 << (i % 8);
                }
            }
        }

        let bar_s = sum_abs / (self.dimension as f32);

        // Append metadata (norm_sq and bar_s) as little-endian bytes
        code.extend_from_slice(&norm_sq.to_le_bytes());
        code.extend_from_slice(&bar_s.to_le_bytes());

        Ok(code)
    }

    /// Computes the asymmetric Euclidean distance between an unquantized query vector and a quantized bitcode.
    ///
    /// # Mathematical Derivation & Bias Correction
    /// Following RaBitQ (Gao & Long, 2024), sign binarization $(2b_i - 1) = \text{sgn}(x'_i)$ replaces component magnitudes.
    /// Under random orthogonal rotation, rotated vector components follow joint Gaussian distributions.
    /// By Bussgang's theorem / price's theorem, $\mathbb{E}[q'_i \text{sgn}(x'_i)] = \sqrt{\frac{2}{\pi}} \frac{\langle q, x \rangle}{D \sigma_x}$,
    /// and $\mathbb{E}[\bar{s}] = \sqrt{\frac{2}{\pi}} \sigma_x$, yielding:
    /// $$\mathbb{E}\left[\bar{s} \sum_{i=0}^{D-1} q'_i \text{sgn}(x'_i)\right] = \frac{2}{\pi} \langle q, x \rangle$$
    /// To ensure unbiased inner product estimation $\mathbb{E}[\hat{\langle q, x \rangle}] = \langle q, x \rangle$,
    /// the raw sign dot product estimate $\bar{s} \sum q'_i \text{sgn}(x'_i)$ must be scaled by the expectation correction factor:
    /// $$c_s = \frac{\pi}{2} \approx 1.5707963268$$
    /// Without $c_s$, raw sign dot products underestimate inner products by $\frac{2}{\pi} \approx 0.6366$,
    /// causing a systematic positive bias in Euclidean distance estimations.
    pub fn asymmetric_distance(&self, query: &[f32], code: &[u8]) -> Result<f32> {
        if query.len() != self.dimension {
            return Err(VectorError::InvalidInput(format!(
                "Query dimension mismatch: expected {}, got {}",
                self.dimension,
                query.len()
            )));
        }

        for &val in query {
            if !val.is_finite() {
                return Err(VectorError::InvalidInput(format!(
                    "Query vector contains non-finite value: {val}"
                )));
            }
        }

        let expected_code_len = self.code_length();
        if code.len() != expected_code_len {
            return Err(VectorError::InvalidInput(format!(
                "Quantized code length mismatch: expected {expected_code_len} bytes, got {}",
                code.len()
            )));
        }

        let bit_bytes = self.dimension.div_ceil(8);

        let norm_bytes: [u8; 4] = code
            .get(bit_bytes..bit_bytes + 4)
            .and_then(first4)
            .ok_or_else(|| VectorError::InvalidInput("Missing RaBitQ norm_x_sq metadata".into()))?;
        let norm_x_sq = f32::from_le_bytes(norm_bytes);

        let bar_s_bytes: [u8; 4] = code
            .get(bit_bytes + 4..bit_bytes + 8)
            .and_then(first4)
            .ok_or_else(|| VectorError::InvalidInput("Missing RaBitQ bar_s metadata".into()))?;
        let bar_s = f32::from_le_bytes(bar_s_bytes);

        let norm_q_sq: f32 = query.iter().map(|&q| q * q).sum();

        // Rotate query q' = R * q and estimate inner product <q', x'>
        let mut sum_q_rot_sign = 0.0f32;

        for (i, row) in self
            .rotation_matrix
            .chunks_exact(self.dimension)
            .take(self.dimension)
            .enumerate()
        {
            let q_rot_i: f32 = row.iter().zip(query.iter()).map(|(&r, &q)| r * q).sum();
            let bit = code.get(i / 8).map(|&b| (b >> (i % 8)) & 1).unwrap_or(0);
            let sign = if bit == 1 { 1.0f32 } else { -1.0f32 };

            sum_q_rot_sign += q_rot_i * sign;
        }

        // RaBitQ expectation correction factor c_s = pi / 2 for random orthogonal rotation
        let c_s = std::f32::consts::PI / 2.0;
        let estimated_dot = c_s * bar_s * sum_q_rot_sign;

        let dist_sq = norm_q_sq + norm_x_sq - 2.0 * estimated_dot;
        Ok(dist_sq.max(0.0).sqrt())
    }
}

/// Liest die ersten vier Bytes eines Slices.
fn first4(s: &[u8]) -> Option<[u8; 4]> {
    s.first_chunk::<4>().copied()
}

/// Generates a $D \times D$ orthogonal rotation matrix using a Gram-Schmidt process.
fn generate_orthogonal_matrix(dim: usize, initial_seed: u64) -> Result<Vec<f32>> {
    let mut mat = vec![0.0f32; dim * dim];

    // Deterministic pseudo-random Gaussian initialization (Box-Muller transform) using injected seed
    let mut seed = initial_seed;
    let mut next_u32 = || {
        seed = seed
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        u32::try_from(seed >> 32).unwrap_or(u32::MAX)
    };

    let mut next_f32 = || -> f32 {
        let u = next_u32();
        ((u >> 8) as f32 + 1.0) / 16777216.0
    };

    for i in 0..dim {
        for j in (0..dim).step_by(2) {
            let u1: f32 = next_f32().clamp(1e-7, 1.0);
            let u2: f32 = next_f32();
            let log_u1: f32 = u1.ln();
            let r: f32 = (-2.0 * log_u1).sqrt();
            let z0 = r * (2.0 * std::f32::consts::PI * u2).cos();
            let z1 = r * (2.0 * std::f32::consts::PI * u2).sin();

            if let Some(slot) = mat.get_mut(i * dim + j) {
                *slot = z0;
            }
            if j + 1 < dim {
                if let Some(slot) = mat.get_mut(i * dim + j + 1) {
                    *slot = z1;
                }
            }
        }
    }

    // Gram-Schmidt orthogonalization
    let mut ortho = vec![0.0f32; dim * dim];

    for (i, mat_row) in mat.chunks_exact(dim).enumerate() {
        let mut v: Vec<f32> = mat_row.to_vec();

        for u_j in ortho.chunks_exact(dim).take(i) {
            let dot: f32 = v.iter().zip(u_j.iter()).map(|(&a, &b)| a * b).sum();
            for (vk, &uk) in v.iter_mut().zip(u_j.iter()) {
                *vk -= dot * uk;
            }
        }

        let mut norm: f32 = v.iter().map(|&x| x * x).sum::<f32>().sqrt();

        if norm < 1e-12 {
            // Fallback: use canonical basis vector if degenerate
            v.fill(0.0);
            if let Some(vi) = v.get_mut(i) {
                *vi = 1.0;
            }
            for u_j in ortho.chunks_exact(dim).take(i) {
                let dot: f32 = v.iter().zip(u_j.iter()).map(|(&a, &b)| a * b).sum();
                for (vk, &uk) in v.iter_mut().zip(u_j.iter()) {
                    *vk -= dot * uk;
                }
            }
            norm = v.iter().map(|&x| x * x).sum::<f32>().sqrt();
            if norm < 1e-12 {
                return Err(VectorError::Index(
                    "Gram-Schmidt matrix orthogonalization failed to normalize row".to_string(),
                ));
            }
        }

        if let Some(dst_row) = ortho.get_mut(i * dim..(i + 1) * dim) {
            for (dst, &vk) in dst_row.iter_mut().zip(v.iter()) {
                *dst = vk / norm;
            }
        }
    }

    Ok(ortho)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_rabitq_seed_determinism() -> Result<()> {
        let dim = 16;
        let v = vec![1.0; dim];
        let q1 = RaBitQQuantizer::try_train_with_seed(std::slice::from_ref(&v), dim, 42)?;
        let q2 = RaBitQQuantizer::try_train_with_seed(std::slice::from_ref(&v), dim, 42)?;
        let q3 = RaBitQQuantizer::try_train_with_seed(std::slice::from_ref(&v), dim, 99)?;

        assert_eq!(q1.rotation_matrix, q2.rotation_matrix);
        assert_ne!(q1.rotation_matrix, q3.rotation_matrix);
        Ok(())
    }

    #[test]
    fn test_rabitq_recall_synthetic() -> Result<()> {
        let dim = 128;
        let num_vecs = 1000;
        let top_k = 10;

        let mut seed = 12345u64;
        let mut next_f32 = || -> f32 {
            seed = seed
                .wrapping_mul(6364136223846793005)
                .wrapping_add(1442695040888963407);
            ((seed >> 32) as f32 / 4294967296.0) * 2.0 - 1.0
        };

        // Generate 100 clusters of 10 vectors each (total N=1000)
        let num_clusters = 100;
        let cluster_size = 10;
        let mut cluster_centers = Vec::with_capacity(num_clusters);
        for _ in 0..num_clusters {
            let center: Vec<f32> = (0..dim).map(|_| next_f32() * 10.0).collect();
            cluster_centers.push(center);
        }

        let mut vectors = Vec::with_capacity(num_vecs);
        for i in 0..num_vecs {
            let center = &cluster_centers[i / cluster_size];
            let vec: Vec<f32> = center.iter().map(|&c| c + next_f32() * 0.05).collect();
            vectors.push(vec);
        }

        let quantizer = RaBitQQuantizer::try_train(&vectors, dim)?;
        let codes: Vec<Vec<u8>> = vectors
            .iter()
            .map(|v| quantizer.quantize(v))
            .collect::<Result<Vec<_>>>()?;

        let num_queries = 20;
        let mut total_hits = 0;

        for q_idx in 0..num_queries {
            let center = &cluster_centers[q_idx % num_clusters];
            let query: Vec<f32> = center.iter().map(|&c| c + next_f32() * 0.05).collect();

            // Ground truth brute-force Euclidean distance
            let mut gt_distances: Vec<(usize, f32)> = vectors
                .iter()
                .enumerate()
                .map(|(idx, v)| {
                    let dist = query
                        .iter()
                        .zip(v.iter())
                        .map(|(&a, &b)| (a - b) * (a - b))
                        .sum::<f32>()
                        .sqrt();
                    (idx, dist)
                })
                .collect();

            gt_distances.select_nth_unstable_by(top_k - 1, |a, b| {
                a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal)
            });
            let gt_top_k: contextra_types::det::DetSet<usize> =
                gt_distances[..top_k].iter().map(|&(idx, _)| idx).collect();

            // RaBitQ asymmetric distance estimation
            let mut rabitq_distances: Vec<(usize, f32)> = codes
                .iter()
                .enumerate()
                .map(|(idx, code)| {
                    let dist = quantizer.asymmetric_distance(&query, code)?;
                    Ok((idx, dist))
                })
                .collect::<Result<Vec<_>>>()?;

            rabitq_distances.select_nth_unstable_by(top_k - 1, |a, b| {
                a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal)
            });
            let rabitq_top_k: contextra_types::det::DetSet<usize> = rabitq_distances[..top_k]
                .iter()
                .map(|&(idx, _)| idx)
                .collect();

            let hits = gt_top_k.intersection(&rabitq_top_k).count();
            total_hits += hits;
        }

        let recall = (total_hits as f32) / ((num_queries * top_k) as f32);
        assert!(
            recall >= 0.85,
            "RaBitQ Recall@10 must be >= 0.85, got: {recall:.4}"
        );

        Ok(())
    }

    /// `B-354`: Ein deserialisierter Quantisierer mit `dimension = 0` brach in
    /// `chunks_exact(0)` mit Panik ab; die Deserialisierung muss ihn abweisen.
    #[test]
    fn deserialisierung_weist_dimension_null_ab() {
        let json = r#"{"dimension":0,"rotation_matrix":[]}"#;
        if let Ok(quantizer) = serde_json::from_str::<RaBitQQuantizer>(json) {
            let code = quantizer.quantize(&[]);
            let distance = quantizer.asymmetric_distance(&[], &[0u8; 8]);
            panic!("dimension 0 angenommen: {code:?} / {distance:?}");
        }
    }

    #[test]
    fn deserialisierung_prueft_die_matrixlaenge() {
        for json in [
            r#"{"dimension":2,"rotation_matrix":[1.0,0.0,0.0]}"#,
            r#"{"dimension":2,"rotation_matrix":[1.0,0.0,0.0,1.0,0.0]}"#,
            r#"{"dimension":2,"rotation_matrix":[1e39,0.0,0.0,1.0]}"#,
            r#"{"dimension":18446744073709551615,"rotation_matrix":[]}"#,
        ] {
            assert!(
                serde_json::from_str::<RaBitQQuantizer>(json).is_err(),
                "angenommen: {json}"
            );
        }
    }

    #[test]
    fn deserialisierung_nimmt_den_eigenen_roundtrip_an() -> Result<()> {
        let quantizer = RaBitQQuantizer::try_train(&[vec![1.0; 8]], 8)?;
        let json = serde_json::to_string(&quantizer)
            .map_err(|e| VectorError::InvalidInput(e.to_string()))?;
        let back: RaBitQQuantizer =
            serde_json::from_str(&json).map_err(|e| VectorError::InvalidInput(e.to_string()))?;
        assert_eq!(back.rotation_matrix, quantizer.rotation_matrix);
        Ok(())
    }

    #[test]
    fn test_nan_safety_guard() {
        let dim = 4;
        let nan_vec = vec![1.0, f32::NAN, 0.0, 0.5];
        let valid_vec = vec![1.0, 0.0, 0.0, 0.5];

        // NaN during training
        let res_train = RaBitQQuantizer::try_train(std::slice::from_ref(&nan_vec), dim);
        assert!(matches!(res_train, Err(VectorError::InvalidInput(_))));

        let quantizer =
            RaBitQQuantizer::try_train(std::slice::from_ref(&valid_vec), dim).expect("valid train");

        // NaN during quantization
        let res_quant = quantizer.quantize(&nan_vec);
        assert!(matches!(res_quant, Err(VectorError::InvalidInput(_))));

        let valid_code = quantizer.quantize(&valid_vec).expect("valid code");

        // NaN during asymmetric distance computation
        let res_asym = quantizer.asymmetric_distance(&nan_vec, &valid_code);
        assert!(matches!(res_asym, Err(VectorError::InvalidInput(_))));
    }

    #[test]
    fn test_asymmetric_distance_mean_error_bias() -> Result<()> {
        use rand::rngs::StdRng;
        use rand::{Rng, SeedableRng};

        let dim = 128;
        let num_pairs = 10_000;
        let mut rng = StdRng::seed_from_u64(0x42_CA_FE_BA_BE);

        // Train quantizer on 100 sample vectors to establish rotation matrix
        let train_vecs: Vec<Vec<f32>> = (0..100)
            .map(|_| (0..dim).map(|_| rng.gen_range(-1.0..1.0)).collect())
            .collect();
        let quantizer = RaBitQQuantizer::try_train(&train_vecs, dim)?;

        let mut total_error = 0.0f64;

        for i in 0..num_pairs {
            let q: Vec<f32> = (0..dim).map(|_| rng.gen_range(-1.0..1.0)).collect();
            let x: Vec<f32> = if i % 2 == 0 {
                // Independent random vector
                (0..dim).map(|_| rng.gen_range(-1.0..1.0)).collect()
            } else {
                // Correlated / near vector
                let noise_scale = rng.gen_range(0.01..0.5);
                q.iter()
                    .map(|&val| val + rng.gen_range(-noise_scale..noise_scale))
                    .collect()
            };

            let exact_dist: f32 = q
                .iter()
                .zip(x.iter())
                .map(|(&a, &b)| (a - b) * (a - b))
                .sum::<f32>()
                .sqrt();

            let code = quantizer.quantize(&x)?;
            let estimated_dist = quantizer.asymmetric_distance(&q, &code)?;

            let error = (estimated_dist - exact_dist) as f64;
            total_error += error;
        }

        let mean_error = total_error / (num_pairs as f64);
        assert!(
            mean_error.abs() < 0.05,
            "Mean error bias across 10,000 vector pairs must be < 0.05, got: {mean_error:.6}"
        );

        Ok(())
    }

    #[test]
    fn test_dimension_mismatch_and_code_length_guard() -> Result<()> {
        let dim = 8;
        let vec8 = vec![1.0; 8];
        let vec4 = vec![1.0; 4];

        let quantizer = RaBitQQuantizer::try_train(std::slice::from_ref(&vec8), dim)?;

        // Training mismatch
        assert!(RaBitQQuantizer::try_train(std::slice::from_ref(&vec4), dim).is_err());

        // Quantize mismatch
        assert!(quantizer.quantize(&vec4).is_err());

        let code = quantizer.quantize(&vec8)?;

        // Query dimension mismatch
        assert!(quantizer.asymmetric_distance(&vec4, &code).is_err());

        // Corrupted code length
        let mut short_code = code.clone();
        short_code.pop();
        assert!(quantizer.asymmetric_distance(&vec8, &short_code).is_err());

        Ok(())
    }
}
