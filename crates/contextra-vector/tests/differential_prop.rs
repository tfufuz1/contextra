#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss
)]
//! `VEC-WP-52`: Property- und Differenztests über alle Suchpfade (`I-VEC-1`, `I-VEC-2`, `I-VEC-6`).

use std::collections::BTreeSet;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use contextra_vector::acorn::FilteredIndex;
#[path = "support/naive_reference.rs"]
mod naive_reference;
use contextra_vector::types::{ChunkSlot, DistanceMetric};
use contextra_vector::{RoaringBitmap, SearchRequest, SearchScratch, VectorConfig, VectorWriter};
use naive_reference::NaiveReferenceIndex;
use proptest::prelude::*;

fn make_vec(seed: u32, dim: usize) -> Vec<f32> {
    let mut v: Vec<f32> = (0..dim)
        .map(|d| ((seed as f32 * 0.731 + d as f32 * 1.19).sin() + 0.1) * 1.3)
        .collect();
    let norm = v.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-6);
    v.iter_mut().for_each(|x| *x /= norm);
    v
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(24))]

    /// `I-VEC-1` über Flat, HNSW+Tail, ACORN und Rückfall: jeder Treffer liegt in `allowed`,
    /// ist eindeutig und nach `(distance, slot)` sortiert.
    #[test]
    fn prop_hits_subset_of_allowed_all_paths(
        mask_seed in any::<u64>(),
        k in 1usize..=12,
        threshold in prop_oneof![Just(500usize), Just(60usize)],
        query_seed in 0u32..500,
    ) {
        let dim = 16;
        let n = 150u32;
        let mut writer = VectorWriter::new(VectorConfig {
            metric: DistanceMetric::Cosine,
            flat_threshold: threshold,
            tail_limit: 500,
            ..VectorConfig::new(DistanceMetric::Cosine)
        });
        for s in 0..n {
            let _ = writer.insert(ChunkSlot(s), &make_vec(s, dim)).unwrap();
        }
        if threshold < n as usize {
            let job = writer.build_job(100).unwrap();
            let built = job.run(&AtomicBool::new(false)).unwrap();
            let _ = writer.publish_build(built).unwrap();
        } else {
            writer.publish();
        }

        let mut allowed = RoaringBitmap::new();
        for s in 0..n {
            let mix = mask_seed.wrapping_add(u64::from(s)).wrapping_mul(0x9E37_79B9_7F4A_7C15);
            if (mix >> 62) != 0 {
                allowed.insert(s);
            }
        }

        let reader = writer.reader();
        let query = make_vec(query_seed + 1_000, dim);
        let mut scratch = SearchScratch::default();
        let mut hits = Vec::new();
        reader
            .search_into(&SearchRequest::new(&query, k, &allowed), &mut scratch, &mut hits)
            .unwrap();

        prop_assert!(hits.len() <= k);
        let mut seen = BTreeSet::new();
        for &(slot, _) in &hits {
            prop_assert!(allowed.contains(slot.0), "Slot {} nicht in allowed", slot.0);
            prop_assert!(seen.insert(slot), "Doppelter Slot {}", slot.0);
        }
        for w in hits.windows(2) {
            let ord = w[0].1.total_cmp(&w[1].1).then_with(|| w[0].0.cmp(&w[1].0));
            prop_assert!(ord != std::cmp::Ordering::Greater);
        }
    }
}

/// Differenztest: `VectorReader` unter `flat_threshold` stimmt auf normierten Daten mit
/// `NaiveReferenceIndex` überein (`I-VEC-2`).
#[test]
fn diff_reader_vs_naive_reference() {
    let dim = 32;
    let n = 200u32;
    for metric in [
        DistanceMetric::Cosine,
        DistanceMetric::Euclidean,
        DistanceMetric::DotProduct,
    ] {
        let mut writer = VectorWriter::new(VectorConfig {
            metric,
            flat_threshold: 1_000,
            tail_limit: 1_000,
            ..VectorConfig::new(metric)
        });
        let mut naive = NaiveReferenceIndex::new(metric);
        for s in 0..n {
            let v = make_vec(s, dim);
            let _ = writer.insert(ChunkSlot(s), &v).unwrap();
            naive.insert(ChunkSlot(s), v);
        }
        writer.publish();
        let reader = writer.reader();
        let allowed: RoaringBitmap = (0..n).step_by(2).collect();

        for q_seed in 0..10u32 {
            let q = make_vec(q_seed + 900, dim);
            let got = reader
                .search(&SearchRequest::new(&q, 10, &allowed))
                .unwrap();
            let a_ref = allowed.clone();
            let truth = naive
                .search_knn_acorn(&q, 10, &move |s| a_ref.contains(s.0), 1)
                .unwrap();
            let got_slots: Vec<ChunkSlot> = got.iter().map(|(s, _)| *s).collect();
            let truth_slots: Vec<ChunkSlot> = truth.iter().map(|(s, _)| *s).collect();
            assert_eq!(got_slots, truth_slots, "Differenz bei {metric:?}");
        }
    }
}

/// `T-18`: Übergang Flat → HNSW+Tail unter nebenläufigen Lesern liefert weder verlorene noch
/// doppelte Treffer (`I-VEC-6`).
#[test]
fn t18_flat_to_hnsw_transition_under_load() {
    let dim = 32;
    let mut writer = VectorWriter::new(VectorConfig {
        metric: DistanceMetric::Cosine,
        flat_threshold: 100,
        tail_limit: 200,
        ..VectorConfig::new(DistanceMetric::Cosine)
    });
    for s in 0..80u32 {
        let _ = writer.insert(ChunkSlot(s), &make_vec(s, dim)).unwrap();
    }
    writer.publish();

    let reader = writer.reader();
    let stop = Arc::new(AtomicBool::new(false));
    let stop_r = Arc::clone(&stop);
    let q = make_vec(7, dim);
    let reader_handle = std::thread::spawn(move || {
        let mut scratch = SearchScratch::default();
        let mut out = Vec::new();
        while !stop_r.load(Ordering::Relaxed) {
            let stats = reader.stats();
            let allowed: RoaringBitmap = (0..stats.len as u32).collect();
            if allowed.is_empty() {
                continue;
            }
            reader
                .search_into(
                    &SearchRequest::new(&q, 10, &allowed),
                    &mut scratch,
                    &mut out,
                )
                .unwrap();
            let unique: BTreeSet<ChunkSlot> = out.iter().map(|(s, _)| *s).collect();
            assert_eq!(unique.len(), out.len(), "Doppelte Treffer beim Übergang");
            assert_eq!(out.len(), 10.min(allowed.len() as usize));
        }
    });

    for s in 80..260u32 {
        let _ = writer.insert(ChunkSlot(s), &make_vec(s, dim)).unwrap();
        if s % 40 == 0 {
            writer.publish();
            if let Some(job) = writer.plan_build() {
                let built = job.run(&AtomicBool::new(false)).unwrap();
                let _ = writer.publish_build(built).unwrap();
            }
        }
    }
    writer.publish();
    stop.store(true, Ordering::Relaxed);
    reader_handle.join().unwrap();
}
