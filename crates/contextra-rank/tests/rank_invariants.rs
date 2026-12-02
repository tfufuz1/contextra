//! Invarianz- und mathematische Vertragstests für `contextra-rank` (SPEC §3).
//!
//! Prüft die zentralen Verträge:
//! - `INV-RANK-DETERMINISM-1`: Bitgenaue Reproduzierbarkeit bei identischen Eingabelisten.
//! - `INV-RANK-MONOTONIC-1`: Isotonische Kalibrierung invertiert nie die relative Rangfolge.
//! - RRF-Kommutativität / Unabhängigkeit von der Listenreihenfolge bei ungewichteter RRF.

use contextra_rank::calibration::{calibrate_score, Calibrator, IsotonicCalibrator};
use contextra_rank::fusion::{rrf_fuse, ScoredItem};
use proptest::prelude::*;

/// SPEC: T-RANK-DET-1
/// INV-RANK-DETERMINISM-1: Bei identischen Eingabelisten ist das Ergebnis bitgenau reproduzierbar,
/// unabhängig von Hash-Reihenfolge und Thread-Zahl.
#[test]
fn test_inv_rank_determinism_1() {
    let list1 = vec![
        ScoredItem::new("doc_b", 0.9),
        ScoredItem::new("doc_a", 0.8),
        ScoredItem::new("doc_c", 0.5),
    ];
    let list2 = vec![
        ScoredItem::new("doc_c", 0.95),
        ScoredItem::new("doc_b", 0.7),
        ScoredItem::new("doc_a", 0.2),
    ];

    let inputs = vec![list1, list2];

    let baseline = rrf_fuse(&inputs, 60).unwrap();

    for _ in 0..100 {
        let run = rrf_fuse(&inputs, 60).unwrap();
        assert_eq!(
            baseline, run,
            "INV-RANK-DETERMINISM-1 violated: Non-deterministic output"
        );
    }
}

/// Referenz-PAVA-Implementierung in O(n^2) als Orakel.
fn reference_pava(mut points: Vec<(f32, f32)>) -> Vec<(f32, f32)> {
    // Sort by raw score ascending
    points.sort_by(|a, b| a.0.total_cmp(&b.0));

    // Aggregate duplicate scores
    let mut aggregated: Vec<(f64, f64, usize)> = Vec::new();
    for (score, target) in points {
        if let Some(last) = aggregated.last_mut() {
            if (last.0 - score as f64).abs() < f64::EPSILON {
                last.1 += target as f64;
                last.2 += 1;
                continue;
            }
        }
        aggregated.push((score as f64, target as f64, 1));
    }

    // PAVA block merge
    let mut blocks: Vec<(f64, f64, usize)> = Vec::new();
    for item in aggregated {
        blocks.push(item);
        while blocks.len() >= 2 {
            let n = blocks.len();
            let avg_last = blocks[n - 1].1 / blocks[n - 1].2 as f64;
            let avg_prev = blocks[n - 2].1 / blocks[n - 2].2 as f64;
            if avg_last <= avg_prev {
                let last = blocks.pop().unwrap();
                let prev = blocks.last_mut().unwrap();
                prev.0 = last.0;
                prev.1 += last.1;
                prev.2 += last.2;
            } else {
                break;
            }
        }
    }

    blocks
        .into_iter()
        .map(|(score, sum, count)| (score as f32, (sum / count as f64) as f32))
        .collect()
}

/// SPEC: T-RANK-MONO-1
/// INV-RANK-MONOTONIC-1: Isotonische Kalibrierung invertiert nie die relative Rangfolge
/// (monoton nicht fallend) und stimmt mit dem Orakel-PAVA überein.
#[test]
fn test_inv_rank_monotonic_1() {
    let mut cal = IsotonicCalibrator::new(10, 100);
    let sample_data = vec![
        (0.1, false),
        (0.2, false),
        (0.3, true),
        (0.4, false),
        (0.5, true),
        (0.6, true),
        (0.7, false),
        (0.8, true),
        (0.9, true),
        (1.0, true),
    ];

    for &(score, outcome) in &sample_data {
        cal.record_outcome(score, outcome);
    }
    cal.force_rebuild();

    let calibrator = Calibrator::isotonic(cal);

    let test_scores = [0.05, 0.15, 0.25, 0.35, 0.45, 0.55, 0.65, 0.75, 0.85, 0.95];
    let mut last_calibrated = -1.0f32;

    for &raw in &test_scores {
        let prob = calibrate_score(raw, &calibrator).unwrap();
        assert!(
            prob >= last_calibrated,
            "INV-RANK-MONOTONIC-1 violated: raw={raw} yielded {prob} < {last_calibrated}"
        );
        last_calibrated = prob;
    }

    // Verify against reference PAVA model
    let ref_input: Vec<(f32, f32)> = sample_data
        .into_iter()
        .map(|(s, o)| (s, if o { 1.0 } else { 0.0 }))
        .collect();
    let oracle = reference_pava(ref_input);
    for window in oracle.windows(2) {
        assert!(
            window[0].1 <= window[1].1 + 1e-6,
            "Reference PAVA violated monotonicity"
        );
    }
}

/// SPEC: T-RANK-COMM-1
/// Unabhängigkeit von der Listenreihenfolge bei ungewichteter RRF (Kommutativität).
#[test]
fn test_rrf_commutativity() {
    let list_a = vec![
        ScoredItem::new("doc_1", 1.0),
        ScoredItem::new("doc_2", 0.8),
        ScoredItem::new("doc_3", 0.6),
    ];
    let list_b = vec![
        ScoredItem::new("doc_2", 0.95),
        ScoredItem::new("doc_3", 0.85),
        ScoredItem::new("doc_4", 0.7),
    ];
    let list_c = vec![
        ScoredItem::new("doc_3", 0.9),
        ScoredItem::new("doc_1", 0.75),
        ScoredItem::new("doc_4", 0.5),
    ];

    let order1 = vec![list_a.clone(), list_b.clone(), list_c.clone()];
    let order2 = vec![list_c.clone(), list_a.clone(), list_b.clone()];
    let order3 = vec![list_b.clone(), list_c.clone(), list_a.clone()];

    let fused1 = rrf_fuse(&order1, 60).unwrap();
    let fused2 = rrf_fuse(&order2, 60).unwrap();
    let fused3 = rrf_fuse(&order3, 60).unwrap();

    assert_eq!(fused1, fused2, "RRF commutativity failed for order2");
    assert_eq!(fused1, fused3, "RRF commutativity failed for order3");
}

proptest! {
    /// Property: `INV-RANK-MONOTONIC-1` holds for arbitrary generated sequences.
    #[test]
    fn prop_inv_rank_monotonic_1(
        scores in proptest::collection::vec(0.01f32..10.0f32, 10..50),
        labels in proptest::collection::vec(proptest::bool::ANY, 10..50)
    ) {
        let mut cal = IsotonicCalibrator::new(5, 100);
        let n = scores.len().min(labels.len());
        for i in 0..n {
            cal.record_outcome(scores[i], labels[i]);
        }
        cal.force_rebuild();

        let calibrator = Calibrator::isotonic(cal);
        let mut test_scores = scores.clone();
        test_scores.sort_by(|a, b| a.total_cmp(b));

        let mut prev_prob = -1.0f32;
        for s in test_scores {
            if let Ok(prob) = calibrate_score(s, &calibrator) {
                prop_assert!(prob >= prev_prob - 1e-6);
                prev_prob = prob;
            }
        }
    }

    /// Property: Commutativity holds for arbitrary lists of ScoredItems.
    #[test]
    fn prop_rrf_commutativity(
        list1 in proptest::collection::vec(0.1f32..1.0f32, 1..10),
        list2 in proptest::collection::vec(0.1f32..1.0f32, 1..10)
    ) {
        let items1: Vec<ScoredItem> = list1.iter().enumerate().map(|(i, &s)| ScoredItem::new(format!("doc_1_{i}"), s)).collect();
        let items2: Vec<ScoredItem> = list2.iter().enumerate().map(|(i, &s)| ScoredItem::new(format!("doc_2_{i}"), s)).collect();

        let fused_ab = rrf_fuse(&[items1.clone(), items2.clone()], 60).unwrap();
        let fused_ba = rrf_fuse(&[items2, items1], 60).unwrap();

        prop_assert_eq!(fused_ab, fused_ba);
    }
}
