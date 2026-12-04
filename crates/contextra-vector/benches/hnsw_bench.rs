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

/// Synthetische, gültige V4-Datei: `nodes` Knoten mit `dim`-dimensionalen f32-Vektoren und je einer
/// leeren Layer-0-Liste. Der Inhalt spielt für die Öffnungskosten keine Rolle, nur die Dateigröße.
fn write_synthetic_v4(path: &std::path::Path, nodes: u64, dim: u32) {
    use contextra_vector::persistence::{HnswHeader, NodeRecord};
    let header_len = HnswHeader::SIZE as u64;
    let rec = NodeRecord::SIZE as u64;
    let vec_bytes = u64::from(dim) * 4;
    let conn_bytes = 5u64;
    let vectors_offset = header_len + nodes * rec;
    let connections_offset = vectors_offset + nodes * vec_bytes;
    let header = HnswHeader::new_v4_with_bias(
        dim,
        16,
        0,
        0,
        0.0,
        0.0,
        nodes,
        0,
        header_len,
        connections_offset,
        1,
        0,
        0,
        0.0,
        0.0,
    );
    let total = connections_offset + nodes * conn_bytes;
    let mut bytes = Vec::with_capacity(usize::try_from(total).unwrap() + 48);
    bytes.extend_from_slice(&header.to_bytes());
    for i in 0..nodes {
        let record = NodeRecord {
            doc_id: i.into(),
            max_layer: 0,
            vector_offset: vectors_offset + i * vec_bytes,
            connections_offset: connections_offset + i * conn_bytes,
        };
        bytes.extend_from_slice(&record.to_bytes());
    }
    for i in 0..nodes * u64::from(dim) {
        bytes.extend_from_slice(&((i % 97) as f32).to_le_bytes());
    }
    for _ in 0..nodes {
        bytes.push(1);
        bytes.extend_from_slice(&0u32.to_le_bytes());
    }
    let len = bytes.len() as u64;
    let hash = blake3::hash(&bytes);
    bytes.extend_from_slice(&0x5633_6D48_534E_5357u64.to_le_bytes());
    bytes.extend_from_slice(&len.to_le_bytes());
    bytes.extend_from_slice(hash.as_bytes());
    std::fs::write(path, bytes).unwrap();
}

/// WP-V02 Messung `open_100k_fast`: `Fast` liest nur Header und Trailer (Ziel ≤ 5 ms),
/// `Full` hasht die ganze Datei (linear in der Dateigröße). 100k × 128 f32 ≈ 54 MB.
fn bench_mmap_open(c: &mut Criterion) {
    use contextra_vector::persistence::{MmapIndex, OpenMode};
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("open_100k.hnsw");
    write_synthetic_v4(&path, 100_000, 128);
    let file_len = std::fs::metadata(&path).unwrap().len();

    let mut group = c.benchmark_group("mmap_open");
    group.throughput(Throughput::Bytes(file_len));
    group.bench_function("open_100k_fast", |b| {
        b.iter(|| black_box(MmapIndex::open_with(&path, OpenMode::Fast).unwrap()));
    });
    group.bench_function("open_100k_full", |b| {
        b.iter(|| black_box(MmapIndex::open_with(&path, OpenMode::Full).unwrap()));
    });
    group.finish();
}

criterion_group!(
    benches,
    bench_hnsw_hot_paths,
    bench_hnsw_search_concurrent,
    bench_mmap_open
);
criterion_main!(benches);
