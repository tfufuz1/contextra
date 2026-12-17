//! Unittests für Vektormetriken (Cosine, Euclidean, DotProduct) und Embeddings.
//! Verifiziert Normalisierungs-Invarianten und Äquivalenz.

#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]

use crate::error::ContextraError;

use crate::types::domain::*;

#[test]
/// Prüft, dass bei ungleichen Vektordimensionen ein Fehler zurückgegeben wird.
fn test_core_distance_dimension_mismatch() {
    let a = [1.0f32; 128];
    let b = [1.0f32; 256];
    let res = DistanceMetric::Cosine.compute(&a, &b);
    assert!(res.is_err());
}

#[test]
/// Prüft Dimension, L2-Norm und Einheitsnormierung inklusive Nullvektor-Sonderfall.
fn test_embedding_norm_and_normalize() {
    let emb = Embedding::new(vec![3.0, 4.0]);
    assert_eq!(emb.dim(), 2);
    assert_eq!(emb.l2_norm(), 5.0);

    let normalized = emb.normalize();
    assert_eq!(normalized.l2_norm(), 1.0);
    assert_eq!(normalized.as_slice(), &[0.6, 0.8]);

    // Zero norm handling
    let zero_emb = Embedding::new(vec![0.0, 0.0]);
    let normalized_zero = zero_emb.normalize();
    assert_eq!(normalized_zero.l2_norm(), 0.0);
}

#[test]
/// Prüft mathematische Korrektheit aller f32-Distanzmetriken an orthogonalen Einheitsvektoren.
fn test_distance_metrics_f32() {
    let a = [1.0, 0.0];
    let b = [0.0, 1.0];
    // Cosine: 1 - (0 / 1) = 1.0
    assert_eq!(DistanceMetric::Cosine.compute(&a, &b).unwrap(), 1.0); // unwrap
                                                                      // Euclidean: sqrt(1^2 + 1^2) = sqrt(2)
    assert_eq!(
        DistanceMetric::Euclidean.compute(&a, &b).unwrap(), // unwrap
        2.0f32.sqrt()
    );
    // DotProduct: -(0) = 0.0
    assert_eq!(DistanceMetric::DotProduct.compute(&a, &b).unwrap(), 0.0); // unwrap
}

#[test]
/// Prüft Randfälle bei leeren (0-dimensionalen) und 1-dimensionalen Vektoren.
fn test_distance_metrics_empty_and_single_element() {
    let empty_a: [f32; 0] = [];
    let empty_b: [f32; 0] = [];

    // 0-dim vectors
    assert_eq!(
        DistanceMetric::Cosine.compute(&empty_a, &empty_b).unwrap(), // unwrap
        1.0
    ); // unwrap
    assert_eq!(
        DistanceMetric::Euclidean
            .compute(&empty_a, &empty_b)
            .unwrap(), // unwrap
        0.0
    ); // unwrap
    assert_eq!(
        DistanceMetric::DotProduct
            .compute(&empty_a, &empty_b)
            .unwrap(), // unwrap
        0.0
    ); // unwrap

    // 1-dim vectors
    let a1 = [3.0f32];
    let b1 = [4.0f32];
    // Cosine: angle is 0 between positive 1D values -> distance 0.0
    assert!((DistanceMetric::Cosine.compute(&a1, &b1).unwrap() - 0.0).abs() < 1e-6); // unwrap
                                                                                     // Euclidean: |3 - 4| = 1.0
    assert_eq!(DistanceMetric::Euclidean.compute(&a1, &b1).unwrap(), 1.0); // unwrap
                                                                           // DotProduct: -(3 * 4) = -12.0
    assert_eq!(DistanceMetric::DotProduct.compute(&a1, &b1).unwrap(), -12.0);
    // unwrap
    // unwrap
}

#[test]
/// Stellt sicher, dass bei ungleicher Dimension für alle drei Metriken ein Fehler zurückgeliefert wird.
fn test_distance_metric_dimension_mismatch() {
    let a = vec![1.0, 2.0, 3.0];
    let b = vec![1.0, 2.0];

    let res_cos = DistanceMetric::Cosine.compute(&a, &b);
    assert!(matches!(
        res_cos,
        Err(ContextraError::InvalidInput(msg)) if msg.contains("Vector dimensions must match")
    ));

    let res_euc = DistanceMetric::Euclidean.compute(&a, &b);
    assert!(matches!(
        res_euc,
        Err(ContextraError::InvalidInput(msg)) if msg.contains("Vector dimensions must match")
    ));

    let res_dot = DistanceMetric::DotProduct.compute(&a, &b);
    assert!(matches!(
        res_dot,
        Err(ContextraError::InvalidInput(msg)) if msg.contains("Vector dimensions must match")
    ));
}

#[test]
/// Prüft Randfälle bei der Vektornormierung (Nullvektoren, 1D-Vektoren und subnormale Zahlen).
fn test_embedding_normalize_edge_cases() {
    let zero_emb = Embedding::new(vec![0.0, 0.0, 0.0]);
    let norm_zero = zero_emb.normalize();
    assert_eq!(norm_zero.as_slice(), &[0.0, 0.0, 0.0]);

    let single_emb = Embedding::new(vec![5.0]);
    let norm_single = single_emb.normalize();
    assert_eq!(norm_single.as_slice(), &[1.0]);

    // Subnormal / near-zero norm protection
    let subnormal_emb = Embedding::new(vec![1e-38, 1e-38, 1e-38]);
    let norm_sub = subnormal_emb.normalize();
    for &val in norm_sub.as_slice() {
        assert!(
            val.is_finite(),
            "Normalized value must be finite, got {val}"
        );
        assert!(!val.is_nan(), "Normalized value must not be NaN");
        assert!(!val.is_infinite(), "Normalized value must not be Inf");
    }
    // S10: f64-Norm, daher wird auch ein Subnormal-naher Vektor korrekt zur Einheitslänge skaliert.
    for &val in norm_sub.as_slice() {
        assert!((val - 1.0 / 3.0_f32.sqrt()).abs() < 1e-6, "{val}");
    }
}
