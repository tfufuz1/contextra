// FILE-CONTEXT: v3 format, HOTSPOTS: [benches/hnsw_bench.rs]
// Hot Path HNSW Insertion, Search, and Quantized Search Benchmarks for ADR-031 Regressions.
// Benchmark: unwrap/expect/rng/cast/conversion permitted
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::disallowed_methods,
    clippy::cast_sign_loss,
    clippy::useless_conversion,
    clippy::indexing_slicing
)]

use contextra_ports::VectorIndex;
use contextra_types::{DocId, TxId};
use contextra_vector::hnsw::{HnswConfig, HnswIndex};
use criterion::{black_box, criterion_group, criterion_main, Criterion, Throughput};
use rand::Rng;
use std::sync::Barrier;
use std::time::Instant;

fn bench_hnsw_hot_paths(c: &mut Criterion) {
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("Tokio runtime required for HNSW benchmarks");

    let dim = 128;
    let num_docs = 100;
    let mut rng = rand::thread_rng();

    // Generate test vectors
    let vectors: Vec<Vec<f32>> = (0..num_docs)
        .map(|_| (0..dim).map(|_| rng.gen_range(-1.0..1.0)).collect())
        .collect();

    // 1. Insertion Throughput Benchmark
    let mut group = c.benchmark_group("HNSW_Insertion");
    group.throughput(Throughput::Elements(num_docs as u64));

    group.bench_function("insert_100_docs", |b| {
        b.iter(|| {
            rt.block_on(async {
                let config = HnswConfig {
                    dimension: dim,
                    m: 16,
                    ef_construction: 64,
                    quantize: false,
                    rebuild_threshold: 1.0,
                    ..Default::default()
                };
                let index = HnswIndex::try_new(config).expect("Index creation failed");

                for (idx, vec) in vectors.iter().enumerate() {
                    let tx = TxId::new(1);
                    let doc_id = DocId::new(((idx + 1) as u64).into());
                    index.insert(tx, doc_id, vec).await.expect("Insert failed");
                    index.commit(tx).await.expect("Commit failed");
                }
            });
        });
    });
    group.finish();

    // Setup populated index for search benchmarks
    let populated_index = rt.block_on(async {
        let config = HnswConfig {
            dimension: dim,
            m: 16,
            ef_construction: 64,
            quantize: false,
            rebuild_threshold: 1.0,
            ..Default::default()
        };
        let index = HnswIndex::try_new(config).expect("Index creation failed");

        for (idx, vec) in vectors.iter().enumerate() {
            let tx = TxId::new(1);
            let doc_id = DocId::new(((idx + 1) as u64).into());
            index.insert(tx, doc_id, vec).await.expect("Insert failed");
            index.commit(tx).await.expect("Commit failed");
        }
        index
    });

    let query: Vec<f32> = (0..dim).map(|_| rng.gen_range(-1.0..1.0)).collect();

    // 2. Query Latency Benchmark
    let mut search_group = c.benchmark_group("HNSW_Search");
    search_group.bench_function("search_k10", |b| {
        b.iter(|| {
            rt.block_on(async {
                let res = populated_index
                    .search(black_box(&query), black_box(10))
                    .await;
                black_box(res).expect("Search failed");
            });
        });
    });

    search_group.bench_function("search_k50", |b| {
        b.iter(|| {
            rt.block_on(async {
                let res = populated_index
                    .search(black_box(&query), black_box(50))
                    .await;
                black_box(res).expect("Search failed");
            });
        });
    });

    search_group.finish();
}

/// Deterministischer, geclusterter Testvektor (64 Cluster, xorshift, ohne RNG-Zustand).
fn clustered_vector(seed: u64, dim: usize) -> Vec<f32> {
    let mut center = (seed % 64).wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    let mut noise = seed.wrapping_mul(0xD1B5_4A32_D192_ED03) | 1;
    let step = |x: &mut u64| {
        *x ^= *x << 13;
        *x ^= *x >> 7;
        *x ^= *x << 17;
        ((*x % 2001) as f32 / 1000.0) - 1.0
    };
    (0..dim)
        .map(|_| step(&mut center) + 0.1 * step(&mut noise))
        .collect()
}

/// Suchdurchsatz bei 1/2/4/8 parallelen Lesern auf demselben Index.
/// Eine Iteration = eine Suche je Thread; `Elements(threads)` ergibt Suchen/s gesamt.
fn bench_hnsw_search_concurrent(c: &mut Criterion) {
    const DIM: usize = 128;
    const DOCS: u64 = 10_000;

    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime");
    let index = HnswIndex::try_new(HnswConfig {
        dimension: DIM,
        m: 16,
        ef_construction: 64,
        ef_search: 64,
        quantize: false,
        rebuild_threshold: 1.0,
        ..Default::default()
    })
    .expect("Index creation failed");
    rt.block_on(async {
        let tx = TxId::new(1);
        for i in 1..=DOCS {
            index
                .insert(tx, DocId::new(i.into()), &clustered_vector(i, DIM))
                .await
                .expect("Insert failed");
        }
        index.commit(tx).await.expect("Commit failed");
    });
    let queries: Vec<Vec<f32>> = (0..64)
        .map(|i| clustered_vector(DOCS + 1 + i, DIM))
        .collect();

    let mut group = c.benchmark_group("hnsw_search_concurrent");
    for threads in [1usize, 2, 4, 8] {
        group.throughput(Throughput::Elements(threads as u64));
        group.bench_function(format!("threads_{threads}"), |b| {
            b.iter_custom(|iters| {
                let barrier = Barrier::new(threads + 1);
                let started = std::thread::scope(|scope| {
                    for t in 0..threads {
                        let (index, queries, barrier) = (&index, &queries, &barrier);
                        scope.spawn(move || {
                            let rt = tokio::runtime::Builder::new_current_thread()
                                .build()
                                .expect("runtime");
                            barrier.wait();
                            rt.block_on(async {
                                for q in queries
                                    .iter()
                                    .cycle()
                                    .skip(t)
                                    .take(usize::try_from(iters).unwrap_or(usize::MAX))
                                {
                                    let res = index.search(black_box(q), 10).await;
                                    black_box(res).expect("Search failed");
                                }
                            });
                        });
                    }
                    barrier.wait();
                    Instant::now()
                });
                started.elapsed()
            });
        });
    }
    group.finish();
}

criterion_group!(benches, bench_hnsw_hot_paths, bench_hnsw_search_concurrent);
criterion_main!(benches);
