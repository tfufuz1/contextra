//! Distanzfunktionen des Vektorindex.
//!
//! Dünne, fail-closed Fassade über `contextra-simd`: Dimensionsfehler und
//! NaN/Inf werden als typisierte Fehler gemeldet.

use crate::error::Result;
use crate::error::VectorError;
use crate::types::DistanceMetric;
use contextra_simd::KernelMetric;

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

// ---------------------------------------------------------------------------
// Distanzfunktionen
// ---------------------------------------------------------------------------

/// Prüft an der Einfügegrenze, dass ein Vektor kein NaN und kein ±Inf enthält (INV-SIMD-FINITE-1).
///
/// Die Distanz-Kernels in `contextra-simd` setzen endliche Eingaben voraus und prüfen selbst nicht
/// (D-130); diese Funktion ist die einzige Stelle dafür.
#[inline]
pub fn validate_vector(vec: &[f32]) -> Result<()> {
    if vec.iter().all(|x| x.is_finite()) {
        Ok(())
    } else {
        Err(VectorError::InvalidInput(
            "NaN or Infinity detected in vector".into(),
        ))
    }
}

/// Größte zulässige Summe `n · max|xᵢ|²`, geteilt durch `f32::MAX`.
///
/// Der größte Zwischenwert der Suchpfade ist die euklidische SQ8-Grobdistanz
/// `‖q‖² − 2·q̂·x̂ + ‖x̂‖²` mit Betrag ≤ `20 · n · max|xᵢ|²`; 32 lässt Raum für Rundung (B-353).
const MAGNITUDE_HEADROOM: f64 = 32.0;

/// Prüft einen Vektor oder eine Anfrage an der Index-Grenze: endlich und so klein, dass keine
/// Norm, kein Skalarprodukt und kein SQ8-Term in `f32` überläuft (B-353).
///
/// Zulässig ist `|xᵢ| ≤ √(f32::MAX / (32·n))`, bei 1536 Dimensionen etwa `8e16`.
pub(crate) fn validate_index_vector(vec: &[f32]) -> Result<()> {
    validate_vector(vec)?;
    let max_abs = f64::from(vec.iter().fold(0.0f32, |m, x| m.max(x.abs())));
    #[expect(clippy::cast_precision_loss, reason = "Schranke, Rundung unerheblich")]
    let n = vec.len() as f64;
    if max_abs * max_abs * n * MAGNITUDE_HEADROOM > f64::from(f32::MAX) {
        return Err(VectorError::InvalidInput(
            "vector magnitude would overflow f32 distance computation".into(),
        ));
    }
    Ok(())
}

/// Wie [`validate_index_vector`], zusätzlich metrikabhängig: Der Nullvektor hat unter `Cosine`
/// keine Richtung (Distanz undefiniert) und wird abgelehnt, nie still als Distanz 1.0 gewertet.
pub(crate) fn validate_for_metric(metric: DistanceMetric, vec: &[f32]) -> Result<()> {
    validate_index_vector(vec)?;
    if metric == DistanceMetric::Cosine && vec.iter().all(|x| *x == 0.0) {
        return Err(VectorError::InvalidInput(
            "Nullvektor hat unter Cosine keine Richtung".into(),
        ));
    }
    Ok(())
}

/// Kernel-Selektor zur Metrik. `DistanceMetric` ist `#[non_exhaustive]`: eine unbekannte
/// Variante ist ein Fehler und wird nie still auf einen anderen Kernel abgebildet.
#[inline]
pub(crate) fn kernel_metric(metric: DistanceMetric) -> Result<KernelMetric> {
    match metric {
        DistanceMetric::Cosine => Ok(KernelMetric::Cosine),
        DistanceMetric::Euclidean => Ok(KernelMetric::Euclidean),
        DistanceMetric::DotProduct => Ok(KernelMetric::DotProduct),
        _ => Err(VectorError::InvalidInput(format!(
            "nicht unterstützte Distanzmetrik: {metric:?}"
        ))),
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
    contextra_simd::compute_distance_trusted(a, b, kernel_metric(metric)?).map_err(map_simd_err)
}

/// Berechnet die Distanz zwischen einem validierten `f32`-Vektor und rohen Little-Endian-`f32`-Bytes
/// über `contextra-simd`.
#[inline]
pub fn compute_distance_f32_bytes_trusted(
    a: &[f32],
    b_bytes: &[u8],
    metric: DistanceMetric,
) -> Result<f32> {
    contextra_simd::compute_distance_f32_bytes_trusted(a, b_bytes, kernel_metric(metric)?)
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
#[cfg(test)]
pub(crate) fn try_euclidean_distance_sq_u8(a: &[u8], b: &[u8]) -> Result<u32> {
    contextra_simd::euclidean_distance_sq_u8(a, b).map_err(map_simd_err)
}

/// Berechnet das ganzzahlige Skalarprodukt zwischen zwei `u8`-Vektoren (fail-closed).
#[inline]
pub(crate) fn try_dot_product_u8(a: &[u8], b: &[u8]) -> Result<u32> {
    contextra_simd::dot_product_u8(a, b).map_err(map_simd_err)
}

/// Berechnet die Kosinus-Komponenten (`dot`, `norm_a_sq`, `norm_b_sq`) für zwei `u8`-Vektoren (fail-closed).
#[inline]
#[cfg(test)]
pub(crate) fn try_cosine_similarity_parts_u8(
    a: &[u8],
    b: &[u8],
) -> Result<CosineSimilarityPartsU8> {
    contextra_simd::cosine_similarity_parts_u8(a, b)
        .map(|p| CosineSimilarityPartsU8 {
            dot: p.dot,
            norm_a_sq: p.norm_a_sq,
            norm_b_sq: p.norm_b_sq,
        })
        .map_err(map_simd_err)
}

/// Quadrierte euklidische Distanz zwischen einem `f32`-Vektor und SQ8-Codes,
/// dequantisiert je Dimension mit `alphas`/`mins` (`zip`-Semantik bei ungleichen Längen).
/// Delegiert an den vektorisierten Dispatch-Kernel in `contextra-simd` (B-252/B-350).
#[inline]
pub fn euclidean_distance_sq_f32_u8(a: &[f32], b: &[u8], alphas: &[f32], mins: &[f32]) -> f32 {
    contextra_simd::euclidean_distance_sq_f32_u8(a, b, alphas, mins)
}

/// Fused validierter Vektor mit vorberechnetem L2-Normquadrat (B-252/B-58b).
#[derive(Debug, Clone, Copy)]
#[allow(dead_code)]
pub(crate) struct ValidatedVec<'a> {
    pub(crate) slice: &'a [f32],
    pub(crate) norm_sq: f32,
}

/// Prüft Endlichkeit + Norm in einem Durchlauf (`contextra_simd::validate_and_norm_sq`)
/// sowie die Overflow-Schranke aus B-353.
#[inline]
#[allow(dead_code)]
pub(crate) fn validate_and_norm_sq_checked(vec: &[f32]) -> Result<ValidatedVec<'_>> {
    let norm_sq = contextra_simd::validate_and_norm_sq(vec)
        .ok_or_else(|| VectorError::InvalidInput("NaN or Infinity detected in vector".into()))?;
    let max_abs = f64::from(vec.iter().fold(0.0f32, |m, x| m.max(x.abs())));
    #[expect(clippy::cast_precision_loss, reason = "Schranke, Rundung unerheblich")]
    let n = vec.len() as f64;
    if max_abs * max_abs * n * MAGNITUDE_HEADROOM > f64::from(f32::MAX) {
        return Err(VectorError::InvalidInput(
            "vector magnitude would overflow f32 distance computation".into(),
        ));
    }
    Ok(ValidatedVec {
        slice: vec,
        norm_sq,
    })
}

/// L2-normalisiert einen Vektor für `DistanceMetric::Cosine` (B-58b).
/// Nullvektoren werden gemäß Nullvektor-Policy (V2) mit `InvalidInput` abgelehnt.
pub(crate) fn l2_normalize_cosine(vec: &[f32]) -> Result<Vec<f32>> {
    let v = validate_and_norm_sq_checked(vec)?;
    let norm = f64::from(v.norm_sq).sqrt();
    if norm == 0.0 || !norm.is_finite() {
        return Err(VectorError::InvalidInput(
            "Nullvektor hat unter Cosine keine Richtung".into(),
        ));
    }
    let inv = 1.0 / norm;
    #[expect(
        clippy::cast_possible_truncation,
        reason = "Einheitsvektor liegt in [-1.0, 1.0]"
    )]
    let out = v
        .slice
        .iter()
        .map(|&x| (f64::from(x) * inv) as f32)
        .collect();
    Ok(out)
}

/// Kanonische, FMA-freie `f64`-Distanz für bitgleiches Top-`3·k`-Rescoring (B-58b).
#[inline]
pub(crate) fn canonical_rescore_distance(
    a: &[f32],
    b: &[f32],
    metric: DistanceMetric,
) -> Result<f64> {
    Ok(contextra_simd::canonical_distance_f64(
        a,
        b,
        kernel_metric(metric)?,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::DistanceMetric;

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
    fn test_try_u8_distances_match_scalar_and_fail_closed_on_mismatch() {
        for dim in [64usize, 128, 257] {
            let a: Vec<u8> = (0..dim).map(|i| ((i * 17 + 128) % 256) as u8).collect();
            let b: Vec<u8> = (0..dim).map(|i| ((i * 23 + 193) % 256) as u8).collect();

            assert_eq!(
                try_dot_product_u8(&a, &b).expect("matching len"),
                a.iter()
                    .zip(&b)
                    .map(|(&x, &y)| u32::from(x) * u32::from(y))
                    .sum::<u32>()
            );
            assert_eq!(
                try_euclidean_distance_sq_u8(&a, &b).expect("matching len"),
                a.iter()
                    .zip(&b)
                    .map(|(&x, &y)| u32::from(x.abs_diff(y)).pow(2))
                    .sum::<u32>()
            );
            assert_eq!(
                try_cosine_similarity_parts_u8(&a, &b).expect("matching len"),
                CosineSimilarityPartsU8 {
                    dot: a
                        .iter()
                        .zip(&b)
                        .map(|(&x, &y)| u32::from(x) * u32::from(y))
                        .sum(),
                    norm_a_sq: a.iter().map(|&x| u32::from(x).pow(2)).sum(),
                    norm_b_sq: b.iter().map(|&y| u32::from(y).pow(2)).sum(),
                }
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

    #[test]
    fn test_euclidean_distance_sq_f32_u8_dequantizes_per_dimension() {
        // dequantisiert: [10*0.5+1, 4*2.0-1] = [6, 7]; Abstand^2 zu [5, 9] = 1 + 4
        let d = euclidean_distance_sq_f32_u8(&[5.0, 9.0], &[10, 4], &[0.5, 2.0], &[1.0, -1.0]);
        assert_eq!(d, 5.0);
    }
}
