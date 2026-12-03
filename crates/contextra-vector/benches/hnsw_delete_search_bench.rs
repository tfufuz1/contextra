// Benchmark: unwrap/expect/indexing/hashset permitted
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::disallowed_types,
    clippy::disallowed_methods,
    clippy::cast_possible_truncation
)]

use contextra_ports::VectorIndex;
use contextra_types::{DocId, TxId};
use contextra_vector::hnsw::{HnswConfig, HnswIndex};
use contextra_vector::types::DistanceMetric;
use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion};
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use serde_json::{json, Value};
use std::collections::HashSet;
use std::fs;
use std::path::PathBuf;
use tokio::runtime::Runtime;

const NUM_DOCS: usize = 10_000;
const DIM: usize = 128;
const SEED: u64 = 42;

fn build_index(rt: &Runtime, vectors: &[Vec<f32>], deleted_pct: usize) -> HnswIndex {
    let config = HnswConfig {
        dimension: DIM,
        m: 16,
        ef_construction: 64,
        ef_search: 64,
        distance_metric: DistanceMetric::DotProduct,
        rebuild_threshold: 0.0,
        ..Default::default()
    };
    let index = HnswIndex::try_new(config).expect("index creation");
    rt.block_on(async {
        let insert_tx = TxId::new(1);
        for (idx, vector) in vectors.iter().enumerate() {
            index
                .insert(insert_tx, DocId::from((idx + 1) as u64), vector)
                .await
                .expect("insert");
        }
        index.commit(insert_tx).await.expect("commit inserts");

        let deleted_count = NUM_DOCS * deleted_pct / 100;
        if deleted_count > 0 {
            let delete_tx = TxId::new(2);
            for id in 1..=deleted_count {
                index
                    .delete(delete_tx, DocId::from(id as u64))
                    .await
                    .expect("delete");
            }
            index.commit(delete_tx).await.expect("commit deletes");
        }
    });
    index
}

fn exact_top_k(vectors: &[Vec<f32>], query: &[f32], deleted_pct: usize) -> HashSet<DocId> {
    let deleted_count = NUM_DOCS * deleted_pct / 100;
    let mut scores: Vec<_> = vectors
        .iter()
        .enumerate()
        .filter(|(idx, _)| *idx + 1 > deleted_count)
        .map(|(idx, vector)| {
            let dot = query.iter().zip(vector).map(|(a, b)| a * b).sum::<f32>();
            (DocId::from((idx + 1) as u64), 1.0 - dot)
        })
        .collect();
    scores.sort_by(|left, right| left.1.total_cmp(&right.1));
    scores
        .into_iter()
        .take(10)
        .map(|(doc_id, _)| doc_id)
        .collect()
}

fn write_recall_report(results: &[Value]) {
    let output_dir = std::env::var_os("CRITERION_HOME")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from("target/criterion"));
    fs::create_dir_all(&output_dir).expect("create Criterion output directory");
    for result in results {
        let deleted_pct = result
            .get("deleted_pct")
            .and_then(Value::as_u64)
            .expect("recall report must include deleted_pct");
        fs::write(
            output_dir.join(format!("recall_{deleted_pct}.json")),
            serde_json::to_vec_pretty(result).expect("serialize recall result"),
        )
        .expect("write recall result");
    }
}

fn bench_hnsw_delete_search(c: &mut Criterion) {
    let rt = Runtime::new().expect("Tokio runtime");
    let mut rng = StdRng::seed_from_u64(SEED);
    let vectors: Vec<Vec<f32>> = (0..NUM_DOCS)
        .map(|_| (0..DIM).map(|_| rng.gen_range(-1.0..1.0)).collect())
        .collect();
    let queries: Vec<Vec<f32>> = (0..50)
        .map(|_| (0..DIM).map(|_| rng.gen_range(-1.0..1.0)).collect())
        .collect();

    let mut group = c.benchmark_group("HNSW_Delete_Search");
    let mut recall_results = Vec::new();
    for deleted_pct in [0usize, 10, 30, 50] {
        let index = build_index(&rt, &vectors, deleted_pct);
        let mut total_hits = 0usize;
        for query in &queries {
            let ground_truth = exact_top_k(&vectors, query, deleted_pct);
            let results = rt
                .block_on(index.search(query, 10))
                .expect("search for recall");
            total_hits += results
                .iter()
                .filter(|result| ground_truth.contains(&result.doc_id))
                .count();
        }
        recall_results.push(json!({
            "recall_at_10": total_hits as f64 / (queries.len() * 10) as f64,
            "n": NUM_DOCS,
            "dim": DIM,
            "seed": SEED,
            "deleted_pct": deleted_pct,
            "queries": queries.len(),
        }));

        group.bench_with_input(
            BenchmarkId::new("search_k10", format!("{deleted_pct}pct_deleted")),
            &deleted_pct,
            |bencher, _| {
                bencher.iter(|| {
                    black_box(
                        rt.block_on(index.search(black_box(&queries[0]), 10))
                            .expect("search"),
                    );
                });
            },
        );
    }
    group.finish();
    write_recall_report(&recall_results);
}

criterion_group!(benches, bench_hnsw_delete_search);
criterion_main!(benches);
