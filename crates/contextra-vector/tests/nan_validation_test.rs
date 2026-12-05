#![cfg(feature = "ports-compat")]
// FILE-CONTEXT
// ZWECK: Strikte Validierung der NaN/Infinity-Abweisung an der Distanz-API-Grenze.

use contextra_vector::distance::compute_distance;
use contextra_vector::DistanceMetric as Metric;

#[test]
fn test_nan_infinity_strict_rejection() {
    let metrics = [Metric::Euclidean, Metric::Cosine, Metric::DotProduct];

    let valid = [1.0, 2.0, 3.0, 4.0];
    let nan_vec = [1.0, f32::NAN, 3.0, 4.0];
    let inf_vec = [1.0, 2.0, f32::INFINITY, 4.0];
    let neg_inf_vec = [f32::NEG_INFINITY, 2.0, 3.0, 4.0];

    for &metric in &metrics {
        assert!(compute_distance(&valid, &nan_vec, metric).is_err());
        assert!(compute_distance(&nan_vec, &valid, metric).is_err());
        assert!(compute_distance(&valid, &inf_vec, metric).is_err());
        assert!(compute_distance(&inf_vec, &valid, metric).is_err());
        assert!(compute_distance(&valid, &neg_inf_vec, metric).is_err());
        assert!(compute_distance(&neg_inf_vec, &valid, metric).is_err());
    }
}
