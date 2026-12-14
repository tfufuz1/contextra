#![allow(unsafe_code)]
#![allow(clippy::unwrap_used, clippy::cast_precision_loss)]
//! `VEC-WP-23`: Der HNSW-Suchpfad (inkl. ACORN und Tail-Union) allokiert im
//! eingeschwungenen Zustand nicht.
//!
//! Eigenes Test-Binary mit genau einem Test: der Zähler ist prozessweit.

use contextra_vector::types::{ChunkSlot, DistanceMetric};
use contextra_vector::{RoaringBitmap, SearchRequest, SearchScratch, VectorConfig, VectorWriter};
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
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOC_COUNT.fetch_add(1, Ordering::Relaxed);
        // SAFETY: `layout` is guaranteed valid by caller of `GlobalAlloc::alloc`.
        unsafe { System.alloc(layout) }
    }

    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: `ptr` and `layout` are guaranteed valid by caller of `GlobalAlloc::dealloc`.
        unsafe { System.dealloc(ptr, layout) };
    }
}

#[global_allocator]
static A: CountingAllocator = CountingAllocator;

fn alloc_count() -> u64 {
    ALLOC_COUNT.load(Ordering::Relaxed)
}

#[test]
fn hnsw_search_zero_alloc_steady_state() {
    let dim = 64;
    let mut writer = VectorWriter::new(VectorConfig {
        metric: DistanceMetric::Cosine,
        flat_threshold: 200,
        tail_limit: 8_192,
        ..VectorConfig::new(DistanceMetric::Cosine)
    });
    for s in 0..1_000u32 {
        let v: Vec<f32> = (0..dim)
            .map(|d| (s as f32 * 0.31 + d as f32 * 0.17).sin())
            .collect();
        let _ = writer.insert(ChunkSlot(s), &v).unwrap();
    }
    let job = writer.build_job(800).unwrap();
    let built = job.run(&std::sync::atomic::AtomicBool::new(false)).unwrap();
    let _ = writer.publish_build(built).unwrap();

    let reader = writer.reader();
    let all: RoaringBitmap = (0..1_000u32).collect();
    let filtered: RoaringBitmap = (0..1_000u32).step_by(3).collect();
    let query: Vec<f32> = (0..dim).map(|d| (d as f32 * 0.7).cos()).collect();

    let mut scratch = SearchScratch::default();
    let mut out = Vec::new();

    // Warmup: füllt interne Puffer von `SearchScratch` und `out`.
    let req_all = SearchRequest::new(&query, 10, &all).with_ef(64);
    let req_flt = SearchRequest::new(&query, 10, &filtered).with_ef(64);
    reader
        .search_into(&req_all, &mut scratch, &mut out)
        .unwrap();
    reader
        .search_into(&req_flt, &mut scratch, &mut out)
        .unwrap();

    let before = alloc_count();
    for _ in 0..20 {
        reader
            .search_into(&req_all, &mut scratch, &mut out)
            .unwrap();
        assert_eq!(out.len(), 10);
        reader
            .search_into(&req_flt, &mut scratch, &mut out)
            .unwrap();
        assert_eq!(out.len(), 10);
    }
    let allocs = alloc_count() - before;
    assert_eq!(
        allocs, 0,
        "HNSW+Tail Suche allokierte {allocs}x in 40 Suchen"
    );
}
