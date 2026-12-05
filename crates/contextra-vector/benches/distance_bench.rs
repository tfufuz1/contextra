// Benchmark: unwrap/expect and env::var for CRITERION_HOME/RUSTFLAGS permitted
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::disallowed_methods)]

use contextra_simd::DistanceMetric as SimdDistanceMetric;
use contextra_simd::{Dispatcher, SimdTarget};
use contextra_vector::types::DistanceMetric as VectorDistanceMetric;
use criterion::{black_box, criterion_group, criterion_main, Criterion, Throughput};
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use serde_json::json;
use std::fs;
use std::path::PathBuf;

fn write_backend_report(target: SimdTarget) {
    let output_dir = std::env::var_os("CRITERION_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("target/criterion"));
    fs::create_dir_all(&output_dir).expect("create Criterion output directory");
    let report = json!({
        "vector_public_backend": "contextra-simd",
        "simd_auto_backend": format!("{target:?}"),
        "rustflags": std::env::var("RUSTFLAGS").unwrap_or_default(),
        "dimensions": [128, 384, 768, 1536],
    });
    fs::write(
        output_dir.join("backend.json"),
        serde_json::to_vec_pretty(&report).expect("serialize backend report"),
    )
    .expect("write backend report");
}

fn bench_distances(c: &mut Criterion) {
    let dispatcher = Dispatcher::auto();
    let target = dispatcher.target();
    write_backend_report(target);
    eprintln!("distance benchmark SIMD auto-dispatch target: {target:?}");

    let mut rng = StdRng::seed_from_u64(42);
    for dim in [128usize, 384, 768, 1536] {
        let a: Vec<f32> = (0..dim).map(|_| rng.gen_range(-1.0..1.0)).collect();
        let b: Vec<f32> = (0..dim).map(|_| rng.gen_range(-1.0..1.0)).collect();
        let mut group = c.benchmark_group(format!("Distances/dim_{dim}"));
        group.throughput(Throughput::Elements(dim as u64));

        for (name, vector_metric, simd_metric) in [
            (
                "cosine",
                VectorDistanceMetric::Cosine,
                SimdDistanceMetric::Cosine,
            ),
            (
                "euclidean",
                VectorDistanceMetric::Euclidean,
                SimdDistanceMetric::Euclidean,
            ),
            (
                "dot_product",
                VectorDistanceMetric::DotProduct,
                SimdDistanceMetric::DotProduct,
            ),
        ] {
            group.bench_function(format!("vector_public/{name}"), |bencher| {
                bencher.iter(|| {
                    contextra_vector::distance::compute_distance(
                        black_box(&a),
                        black_box(&b),
                        vector_metric,
                    )
                    .unwrap()
                })
            });
            // Vergleichs-ID: gleicher Pfad ohne NaN/Inf-Prüfung (Trusted). Die Lücke zu
            // `vector_public` ist die reine Kosten der Finitheitsprüfung (WP-14 Rest, Aufgabe A).
            group.bench_function(format!("vector_trusted/{name}"), |bencher| {
                bencher.iter(|| {
                    contextra_vector::distance::compute_distance_trusted(
                        black_box(&a),
                        black_box(&b),
                        vector_metric,
                    )
                    .unwrap()
                })
            });
            group.bench_function(format!("simd_auto/{name}"), |bencher| {
                bencher.iter(|| match simd_metric {
                    SimdDistanceMetric::Cosine => dispatcher
                        .cosine_distance(black_box(&a), black_box(&b))
                        .unwrap(),
                    SimdDistanceMetric::Euclidean => dispatcher
                        .euclidean_distance(black_box(&a), black_box(&b))
                        .unwrap(),
                    SimdDistanceMetric::DotProduct => dispatcher
                        .dot_product_distance(black_box(&a), black_box(&b))
                        .unwrap(),
                })
            });
            group.bench_function(format!("simd_scalar/{name}"), |bencher| {
                let scalar = Dispatcher::new(SimdTarget::Scalar);
                bencher.iter(|| match simd_metric {
                    SimdDistanceMetric::Cosine => scalar
                        .cosine_distance(black_box(&a), black_box(&b))
                        .unwrap(),
                    SimdDistanceMetric::Euclidean => scalar
                        .euclidean_distance(black_box(&a), black_box(&b))
                        .unwrap(),
                    SimdDistanceMetric::DotProduct => scalar
                        .dot_product_distance(black_box(&a), black_box(&b))
                        .unwrap(),
                })
            });
        }
        group.finish();
    }
}

criterion_group!(benches, bench_distances);
criterion_main!(benches);
