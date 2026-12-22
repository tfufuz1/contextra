#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss
)]
//! `VEC-WP-50` (`E-4`): Recall@10-Gates (≥ 0,95) auf deterministischer 5 000 × 384-Fixture
//! für Flat, HNSW und nach 20 % `retire`.

use std::sync::atomic::AtomicBool;

use contextra_vector::distance::compute_distance_trusted;
use contextra_vector::types::{ChunkSlot, DistanceMetric};
use contextra_vector::{RoaringBitmap, SearchRequest, VectorConfig, VectorWriter};

const N: usize = 5_000;
const DIM: usize = 384;
const CLUSTERS: usize = 40;
const K: usize = 10;

fn generate_fixture(seed: u64) -> Vec<Vec<f32>> {
    let mut state = seed;
    let mut next = || -> f32 {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((state >> 32) as u32) as f32 / (u32::MAX as f32) * 2.0 - 1.0
    };
    let normalize = |v: &mut Vec<f32>| {
        let norm = v.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-6);
        v.iter_mut().for_each(|x| *x /= norm);
    };
    let centers: Vec<Vec<f32>> = (0..CLUSTERS)
        .map(|_| {
            let mut c: Vec<f32> = (0..DIM).map(|_| next()).collect();
            normalize(&mut c);
            c
        })
        .collect();
    (0..N)
        .map(|i| {
            let mut v: Vec<f32> = centers[i % CLUSTERS]
                .iter()
                .map(|c| c + next() * 0.18)
                .collect();
            normalize(&mut v);
            v
        })
        .collect()
}

fn exact_topk(vectors: &[Vec<f32>], query: &[f32], allowed: &RoaringBitmap) -> Vec<ChunkSlot> {
    let mut scored: Vec<(ChunkSlot, f32)> = allowed
        .iter()
        .map(|s| {
            let d = compute_distance_trusted(query, &vectors[s as usize], DistanceMetric::Cosine)
                .unwrap();
            (ChunkSlot(s), d)
        })
        .collect();
    scored.sort_unstable_by(|a, b| a.1.total_cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
    scored.truncate(K);
    scored.into_iter().map(|(s, _)| s).collect()
}

fn measure_recall(
    vectors: &[Vec<f32>],
    reader: &contextra_vector::VectorReader,
    allowed: &RoaringBitmap,
    ef: Option<usize>,
) -> f64 {
    let mut found = 0usize;
    let mut total = 0usize;
    for q in vectors.iter().step_by(211).take(24) {
        let truth = exact_topk(vectors, q, allowed);
        let mut req = SearchRequest::new(q, K, allowed);
        if let Some(e) = ef {
            req = req.with_ef(e);
        }
        let got = reader.search(&req).unwrap();
        total += truth.len();
        found += truth
            .iter()
            .filter(|s| got.iter().any(|(gs, _)| gs == *s))
            .count();
    }
    found as f64 / total as f64
}

#[test]
fn recall_fixture_flat_ge_095() {
    let vectors = generate_fixture(0x5000_3840);
    let mut writer = VectorWriter::new(VectorConfig {
        metric: DistanceMetric::Cosine,
        flat_threshold: 10_000,
        tail_limit: 10_000,
        ..VectorConfig::new(DistanceMetric::Cosine)
    });
    for (i, v) in vectors.iter().enumerate() {
        let _ = writer.insert(ChunkSlot(i as u32), v).unwrap();
    }
    writer.publish();
    let allowed: RoaringBitmap = (0..N as u32).collect();
    let recall = measure_recall(&vectors, &writer.reader(), &allowed, None);
    assert!(recall >= 0.95, "Flat recall@10 = {recall:.4} < 0.95");
}

#[test]
fn recall_fixture_hnsw_and_after_20pct_delete_ge_095() {
    let vectors = generate_fixture(0x5000_3841);
    let mut writer = VectorWriter::new(VectorConfig {
        metric: DistanceMetric::Cosine,
        flat_threshold: 500,
        tail_limit: 10_000,
        ..VectorConfig::new(DistanceMetric::Cosine)
    });
    for (i, v) in vectors.iter().enumerate() {
        let _ = writer.insert(ChunkSlot(i as u32), v).unwrap();
    }
    let job = writer.build_job(N as u32).unwrap();
    let built = job.run(&AtomicBool::new(false)).unwrap();
    let _ = writer.publish_build(built).unwrap();

    let allowed_all: RoaringBitmap = (0..N as u32).collect();
    let recall_hnsw = measure_recall(&vectors, &writer.reader(), &allowed_all, Some(128));
    println!("HNSW recall@10 = {recall_hnsw:.4}");
    assert!(
        recall_hnsw >= 0.95,
        "HNSW recall@10 = {recall_hnsw:.4} < 0.95"
    );

    let mut allowed_after = RoaringBitmap::new();
    for s in 0..N as u32 {
        if s % 5 == 0 {
            writer.retire(ChunkSlot(s)).unwrap();
        } else {
            allowed_after.insert(s);
        }
    }
    let recall_del = measure_recall(&vectors, &writer.reader(), &allowed_after, Some(128));
    println!("HNSW recall@10 nach 20% retire = {recall_del:.4}");
    assert!(
        recall_del >= 0.95,
        "HNSW recall@10 nach 20% retire = {recall_del:.4} < 0.95"
    );
}
