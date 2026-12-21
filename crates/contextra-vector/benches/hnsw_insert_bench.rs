// Bench für HNSW-Bauzeit / Insert-Latenz (V-02).
// Misst den Aufbau von `n` Vektoren über `VectorIndex::build_hnsw_upto` (m = 16, ef_construction = 200)
// für dim = 128 und dim = 384 (ein Thread, gleichverteilte normierte Zufallsvektoren).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::disallowed_methods,
    clippy::indexing_slicing,
    clippy::cast_possible_truncation
)]

use contextra_vector::types::{ChunkSlot, DistanceMetric};
use contextra_vector::VectorIndex;
use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion};
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};

fn unit_vectors(n: usize, dim: usize, seed: u64) -> Vec<Vec<f32>> {
    let mut rng = StdRng::seed_from_u64(seed);
    (0..n)
        .map(|_| {
            let mut v: Vec<f32> = (0..dim).map(|_| rng.gen_range(-1.0f32..1.0)).collect();
            let norm = v
                .iter()
                .map(|x| x * x)
                .sum::<f32>()
                .sqrt()
                .max(f32::EPSILON);
            v.iter_mut().for_each(|x| *x /= norm);
            v
        })
        .collect()
}

fn bench_hnsw_insert(c: &mut Criterion) {
    let n: usize = std::env::var("CONTEXTRA_BENCH_N")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(1_000);

    let mut group = c.benchmark_group("hnsw_build_insert");
    group.sample_size(10);

    for &dim in &[128usize, 384usize] {
        let vecs = unit_vectors(n, dim, 42);
        group.bench_function(
            BenchmarkId::new("build_hnsw_upto", format!("{n}x{dim}")),
            |b| {
                b.iter_batched(
                    || {
                        let mut index = VectorIndex::new(DistanceMetric::Cosine, 0);
                        for (i, v) in vecs.iter().enumerate() {
                            index.insert(ChunkSlot(i as u32), v).expect("insert");
                        }
                        index
                    },
                    |mut index| {
                        index.build_hnsw_upto(n as u32).expect("build_hnsw_upto");
                    },
                    criterion::BatchSize::PerIteration,
                );
            },
        );
    }

    group.finish();
}

criterion_group!(benches, bench_hnsw_insert);
criterion_main!(benches);
