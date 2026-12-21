#![allow(unsafe_code)]
#![allow(clippy::unwrap_used, clippy::cast_precision_loss)]
//! `VEC-WP-21`: Der Flat-Scan allokiert im eingeschwungenen Zustand nicht.
//!
//! Eigenes Test-Binary mit genau einem Test: der Zähler ist prozessweit.

use contextra_vector::flat::{FlatIndex, FlatScratch};
use contextra_vector::types::{ChunkSlot, DistanceMetric};
use roaring::RoaringBitmap;
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicU64, Ordering};

struct CountingAllocator;

static ALLOC_COUNT: AtomicU64 = AtomicU64::new(0);

// SAFETY: `CountingAllocator` implements `GlobalAlloc` by delegating directly to `std::alloc::System`.
// Invariants & Safety Proof:
// 1. Thread Safety: Atomic counter increments (`ALLOC_COUNT`) use relaxed atomic operations, preserving `Sync` safety.
// 2. Memory Safety: All heap allocations and deallocations are forwarded unchanged to `std::alloc::System`.
// 3. Trait Contract: `alloc` and `dealloc` obey all layout and pointer invariants required by the `GlobalAlloc` contract.
unsafe impl GlobalAlloc for CountingAllocator {
    // SAFETY: Thread-safe delegation to System allocator.
    // SAFETY: Layout invariants (size, alignment) are guaranteed by the `GlobalAlloc` contract caller.
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        // SAFETY: Layout verified by GlobalAlloc caller.
        ALLOC_COUNT.fetch_add(1, Ordering::Relaxed);
        // SAFETY: `layout` is guaranteed valid by caller of `GlobalAlloc::alloc`, forwarded directly to `System.alloc`.
        unsafe { System.alloc(layout) }
    }

    // SAFETY: Pointer and layout invariants are guaranteed by the `GlobalAlloc` contract caller (`ptr` was allocated by `alloc` with matching `layout`).
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: Pointer and layout verified by GlobalAlloc caller.
        // SAFETY: `ptr` and `layout` are guaranteed valid by caller of `GlobalAlloc::dealloc`, forwarded directly to `System.dealloc`.
        unsafe { System.dealloc(ptr, layout) }; // SAFETY: Forward ptr and layout to System allocator.
    }
}

#[global_allocator]
static A: CountingAllocator = CountingAllocator;

fn alloc_count() -> u64 {
    ALLOC_COUNT.load(Ordering::Relaxed)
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
