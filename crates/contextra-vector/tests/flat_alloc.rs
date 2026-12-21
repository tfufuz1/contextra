#![allow(clippy::unwrap_used, clippy::cast_precision_loss)]
//! `VEC-WP-21`: Der Flat-Scan allokiert im eingeschwungenen Zustand nicht.
//!
//! Eigenes Test-Binary mit genau einem Test: der Zähler ist prozessweit.

use contextra_sys::counting_alloc::CountingAlloc;
use contextra_vector::flat::{FlatIndex, FlatScratch};
use contextra_vector::types::{ChunkSlot, DistanceMetric};
use roaring::RoaringBitmap;
use std::alloc::System;

#[global_allocator]
static A: CountingAlloc<System> = CountingAlloc::new(System);

fn alloc_count() -> u64 {
    A.snapshot().allocs
}

#[test]
fn flat_search_zero_alloc_steady_state() {
    let dim = 64;
    for metric in [
        DistanceMetric::Cosine,
        DistanceMetric::Euclidean,
        DistanceMetric::DotProduct,
    ] {
        let mut index = FlatIndex::new(dim, metric).unwrap();
        for s in 0..2_000u32 {
            let v: Vec<f32> = (0..dim)
                .map(|d| (s as f32 * 0.31 + d as f32).sin())
                .collect();
            index.insert(ChunkSlot(s), &v).unwrap();
        }
        let allowed: RoaringBitmap = (0..2_000u32).step_by(3).collect();
        let query: Vec<f32> = (0..dim).map(|d| (d as f32 * 0.7).cos()).collect();
        let mut scratch = FlatScratch::default();
        let mut out = Vec::new();
        index
            .search_into(&query, 10, &allowed, &mut scratch, &mut out)
            .unwrap();
        let before = alloc_count();
        for _ in 0..20 {
            index
                .search_into(&query, 10, &allowed, &mut scratch, &mut out)
                .unwrap();
        }
        let allocs = alloc_count() - before;
        assert_eq!(out.len(), 10);
        assert_eq!(allocs, 0, "{metric:?}: {allocs} Allokationen in 20 Suchen");
    }

    // V-04: `ScalarQuantizer::asymmetric_dist` und `symmetric_dist` allokieren für alle Metriken 0×.
    let dim_sq = 384;
    let train_a: Vec<f32> = (0..dim_sq).map(|d| (d as f32 * 0.13).sin()).collect();
    let train_b: Vec<f32> = (0..dim_sq).map(|d| (d as f32 * 0.29).cos()).collect();
    let sq = contextra_vector::quantize::ScalarQuantizer::try_train(
        &[train_a.as_slice(), train_b.as_slice()],
        dim_sq,
    )
    .unwrap();
    let q_u8 = sq.quantize(&train_a).unwrap();
    let b_u8 = sq.quantize(&train_b).unwrap();
    for metric in [
        DistanceMetric::Cosine,
        DistanceMetric::Euclidean,
        DistanceMetric::DotProduct,
    ] {
        let before = alloc_count();
        for _ in 0..20 {
            let d = sq.asymmetric_dist(&train_a, &b_u8, metric).unwrap();
            assert!(d.is_finite());
            let sd = sq.symmetric_dist(&q_u8, &b_u8, metric).unwrap();
            assert!(sd.is_finite());
        }
        let allocs = alloc_count() - before;
        assert_eq!(
            allocs, 0,
            "{metric:?}: {allocs} Allokationen in asymmetric_dist/symmetric_dist"
        );
    }
}
