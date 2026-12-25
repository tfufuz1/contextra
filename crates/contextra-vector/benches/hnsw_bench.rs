// Bench über die Fassade `VectorIndex` (SPEC §10.2, PLAN VEC-WP-51).
// Gruppen: Flat-Scan SQ8 + Rescoring (20k×384), exakter f32-Flat-Scan, HNSW-Präfix ef=64, gefiltert 1 %.
// Größe per Umgebung `CONTEXTRA_BENCH_N` (Standard 20 000). Daten: gleichverteilte,
// normierte Zufallsvektoren mit festem Seed — für Latenz geeignet, nicht für Recall
// (Recall-Gates laufen gegen die echte Fixture, VEC-WP-50).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::disallowed_methods,
    clippy::indexing_slicing,
    clippy::cast_possible_truncation
)]

use contextra_vector::distance::compute_distance_trusted;
use contextra_vector::flat::{FlatIndex, FlatScratch};
use contextra_vector::types::{ChunkSlot, DistanceMetric};
use contextra_vector::{SearchRequest, VectorIndex};
use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion};
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use roaring::RoaringBitmap;

const DIM: usize = 384;

fn unit_vectors(n: usize, seed: u64) -> Vec<Vec<f32>> {
    let mut rng = StdRng::seed_from_u64(seed);
    (0..n)
        .map(|_| {
            let mut v: Vec<f32> = (0..DIM).map(|_| rng.gen_range(-1.0f32..1.0)).collect();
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

fn build(n: usize, flat_threshold: usize, with_hnsw: bool) -> VectorIndex {
    let mut index = VectorIndex::new(DistanceMetric::Cosine, flat_threshold);
    for (i, v) in unit_vectors(n, 7).iter().enumerate() {
        index.insert(ChunkSlot(i as u32), v).expect("insert");
    }
    if with_hnsw {
        index.build_hnsw_upto(n as u32).expect("hnsw");
    }
    index
}

fn bench_vector_index(c: &mut Criterion) {
    let n: usize = std::env::var("CONTEXTRA_BENCH_N")
        .ok()
        .and_then(|s| s.parse().ok())
        .unwrap_or(20_000);
    let queries = unit_vectors(64, 99);
    let all: RoaringBitmap = (0..n as u32).collect();
    // 1 % Selektivität: jeder hundertste Slot.
    let one_pct: RoaringBitmap = (0..n as u32).step_by(100).collect();

    let mut group = c.benchmark_group("vector_index");
    group.sample_size(30);

    // Flat-Pfad: flat_threshold > n erzwingt den exakten SQ8-Scan mit Rescoring.
    let flat = build(n, usize::MAX, false);
    let mut qi = 0usize;
    group.bench_function(BenchmarkId::new("flat_sq8_k10", n), |b| {
        b.iter(|| {
            qi = (qi + 1) % queries.len();
            black_box(
                flat.search(&SearchRequest::new(&queries[qi], 10, &all))
                    .expect("s"),
            )
        })
    });

    // B-8: `FlatIndex` mit wiederverwendetem Scratch (0 Allokationen, `VEC-WP-21`).
    // B-360: `FlatIndex` quantisiert intern zu SQ8 (SQ8-Grobscan + f32-Nachbewertung); der Name
    // `flat_20k_384_scratch` bleibt als stabile Bench-Kennung erhalten, misst aber den SQ8-Pfad.
    // Der echte f32-Scan steht in `flat_f32_exact_k10`.
    let mut raw = FlatIndex::new(DIM, DistanceMetric::Cosine).expect("flat");
    for (i, v) in unit_vectors(n, 7).iter().enumerate() {
        raw.insert(ChunkSlot(i as u32), v).expect("insert");
    }
    let mut scratch = FlatScratch::default();
    let mut out = Vec::new();
    group.bench_function(BenchmarkId::new("flat_20k_384_scratch", n), |b| {
        b.iter(|| {
            qi = (qi + 1) % queries.len();
            raw.search_into(&queries[qi], 10, &all, &mut scratch, &mut out)
                .expect("s");
            black_box(&out);
        })
    });

    // V-04: reiner SQ8-Scan ohne f32-Rescoring über zusammenhängenden `n × DIM`-Puffer.
    let sq8_buf: Vec<u8> = (0..n.saturating_mul(DIM))
        .map(|i| (i % 251) as u8)
        .collect();
    let mut q_u8 = vec![0u8; DIM];
    group.bench_function(BenchmarkId::new("flat_sq8_scan_only", n), |b| {
        b.iter(|| {
            qi = (qi + 1) % queries.len();
            let q = &queries[qi];
            #[expect(clippy::cast_sign_loss, reason = "clamp hält den Wert in 0..=255")]
            for (dst, &x) in q_u8.iter_mut().zip(q.iter()) {
                *dst = ((x + 1.0) * 127.5).clamp(0.0, 255.0) as u8;
            }
            let mut sum = 0u32;
            let mut dots = [0u32; 4];
            let mut off = 0usize;
            let stride4 = DIM * 4;
            while off + stride4 <= sq8_buf.len() {
                let c0 = &sq8_buf[off..off + DIM];
                let c1 = &sq8_buf[off + DIM..off + DIM * 2];
                let c2 = &sq8_buf[off + DIM * 2..off + DIM * 3];
                let c3 = &sq8_buf[off + DIM * 3..off + stride4];
                contextra_simd::batch_dot_u8_u8_x4(&q_u8, [c0, c1, c2, c3], &mut dots)
                    .expect("batch_dot");
                sum = sum
                    .wrapping_add(dots[0])
                    .wrapping_add(dots[1])
                    .wrapping_add(dots[2])
                    .wrapping_add(dots[3]);
                off += stride4;
            }
            black_box(sum);
        })
    });

    // B-360: echter exakter f32-Flat-Scan über rohe Vektoren (kein SQ8), Top-10 per Selektion.
    let raw_f32 = unit_vectors(n, 7);
    let mut dists: Vec<(f32, u32)> = Vec::with_capacity(n);
    group.bench_function(BenchmarkId::new("flat_f32_exact_k10", n), |b| {
        b.iter(|| {
            qi = (qi + 1) % queries.len();
            dists.clear();
            for (slot, v) in raw_f32.iter().enumerate() {
                let slot = slot as u32;
                if all.contains(slot) {
                    let d = compute_distance_trusted(&queries[qi], v, DistanceMetric::Cosine)
                        .expect("d");
                    dists.push((d, slot));
                }
            }
            let k = 10.min(dists.len());
            dists.select_nth_unstable_by(k.saturating_sub(1), |a, b| a.0.total_cmp(&b.0));
            dists.truncate(k);
            dists.sort_unstable_by(|a, b| a.0.total_cmp(&b.0));
            black_box(&dists);
        })
    });

    if std::env::var("CONTEXTRA_BENCH_FLAT_ONLY").ok().as_deref() != Some("1") {
        let hnsw = build(n, 1_000, true);
        group.bench_function(BenchmarkId::new("hnsw_ef64_k10", n), |b| {
            b.iter(|| {
                qi = (qi + 1) % queries.len();
                black_box(
                    hnsw.search(&SearchRequest::new(&queries[qi], 10, &all).with_ef(64))
                        .expect("s"),
                )
            })
        });
        group.bench_function(BenchmarkId::new("filtered_1pct_k10", n), |b| {
            b.iter(|| {
                qi = (qi + 1) % queries.len();
                black_box(
                    hnsw.search(&SearchRequest::new(&queries[qi], 10, &one_pct).with_ef(64))
                        .expect("s"),
                )
            })
        });
    }
    group.finish();
}

criterion_group!(benches, bench_vector_index);
criterion_main!(benches);
