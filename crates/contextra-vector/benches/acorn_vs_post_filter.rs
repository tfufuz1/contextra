// FILE-CONTEXT
// ZWECK: Criterion Benchmark für ACORN Naive-Reference Search vs. Post-Filtering Baseline.
// INVARIANTEN: O(n) Reference Benchmark für Recall & Latency Baselines.
// Benchmark: expect/type_complexity/cast permitted
#![allow(
    clippy::expect_used,
    clippy::type_complexity,
    clippy::cast_possible_truncation
)]

use contextra_vector::acorn::FilteredIndex;
use contextra_vector::ChunkSlot;
use criterion::{black_box, criterion_group, criterion_main, Criterion};

#[path = "../tests/support/naive_reference.rs"]
mod naive_reference;
use naive_reference::NaiveReferenceIndex;

fn bench_acorn_vs_post_filter(c: &mut Criterion) {
    let n = 1_000;
    let dim = 16;
    let k = 10;

    let mut vectors = Vec::with_capacity(n);
    for i in 0..n {
        let v: Vec<f32> = (0..dim).map(|j| ((i + j) as f32 * 0.1).sin()).collect();
        vectors.push((ChunkSlot(i as u32 + 1), v));
    }

    let index = NaiveReferenceIndex::from_vectors(vectors);
    let query: Vec<f32> = (0..dim).map(|j| (j as f32 * 0.15).cos()).collect();

    let selectivities: [(&str, Box<dyn Fn(ChunkSlot) -> bool>); 3] = [
        (
            "selectivity_50_percent",
            Box::new(|id: ChunkSlot| id.as_u32() % 2 == 0),
        ),
        (
            "selectivity_10_percent",
            Box::new(|id: ChunkSlot| id.as_u32() % 10 == 0),
        ),
        (
            "selectivity_01_percent",
            Box::new(|id: ChunkSlot| id.as_u32() % 100 == 0),
        ),
    ];

    let mut group = c.benchmark_group("ACORN_Vs_PostFilter_Baseline");

    for (label, filter) in &selectivities {
        group.bench_function(*label, |b| {
            b.iter(|| {
                let res = index.search_knn_acorn(
                    black_box(&query),
                    black_box(k),
                    black_box(filter.as_ref()),
                    black_box(1),
                );
                black_box(res).expect("Naive search should succeed");
            });
        });
    }

    group.finish();
}

criterion_group!(benches, bench_acorn_vs_post_filter);
criterion_main!(benches);
