//! Messsonde: Recall@10 des HNSW gegen exakten Scan (ef-Sweep, zufällig/geclustert).
//! `cargo test -p contextra-vector --release --locked --test hnsw_recall_probe -- --ignored --nocapture`
// Integrationstest: unwrap, Indexierung und Casts erlaubt
#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss
)]
use std::sync::atomic::AtomicBool;

use contextra_vector::{
    ChunkSlot, DistanceMetric, PublishOutcome, SearchRequest, VectorConfig, VectorWriter,
};
use roaring::RoaringBitmap;

const DIM: usize = 128;

struct Lcg(u64);
impl Lcg {
    fn next(&mut self) -> f32 {
        self.0 = self
            .0
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((self.0 >> 40) as f32 / (1u64 << 24) as f32) * 2.0 - 1.0
    }
}

fn data(n: usize, clustered: bool) -> Vec<Vec<f32>> {
    let mut r = Lcg(42);
    let centers: Vec<Vec<f32>> = (0..50)
        .map(|_| (0..DIM).map(|_| r.next()).collect())
        .collect();
    (0..n)
        .map(|i| {
            if clustered {
                let c = &centers[i % 50];
                c.iter().map(|x| x + 0.25 * r.next()).collect()
            } else {
                (0..DIM).map(|_| r.next()).collect()
            }
        })
        .collect()
}

fn cos(a: &[f32], b: &[f32]) -> f32 {
    let (mut d, mut x, mut y) = (0f32, 0f32, 0f32);
    for i in 0..a.len() {
        d += a[i] * b[i];
        x += a[i] * a[i];
        y += b[i] * b[i];
    }
    1.0 - d / (x.sqrt() * y.sqrt())
}

fn run(n: usize, clustered: bool, filter_half: bool) -> f32 {
    let mut at_default = 0.0;
    let vs = data(n, clustered);
    let mut w = VectorWriter::new(VectorConfig {
        flat_threshold: 1000,
        tail_limit: usize::MAX / 2,
        ..VectorConfig::new(DistanceMetric::Cosine)
    });
    for (i, v) in vs.iter().enumerate() {
        let _ = w.insert(ChunkSlot(i as u32), v).unwrap();
    }
    let built = w
        .build_job(n as u32)
        .unwrap()
        .run(&AtomicBool::new(false))
        .unwrap();
    assert_eq!(w.publish_build(built).unwrap(), PublishOutcome::Published);
    w.publish();
    let rd = w.reader();
    let mut allowed = RoaringBitmap::new();
    for i in 0..n as u32 {
        if !filter_half || i % 2 == 0 {
            allowed.insert(i);
        }
    }
    let mut qr = Lcg(7);
    let queries: Vec<Vec<f32>> = (0..100)
        .map(|i| {
            if clustered {
                vs[(i * 97 + 13) % n]
                    .iter()
                    .map(|x| x + 0.25 * qr.next())
                    .collect()
            } else {
                (0..DIM).map(|_| qr.next()).collect()
            }
        })
        .collect();
    let truth: Vec<Vec<u32>> = queries
        .iter()
        .map(|q| {
            let mut all: Vec<(f32, u32)> = (0..n as u32)
                .filter(|i| allowed.contains(*i))
                .map(|i| (cos(q, &vs[i as usize]), i))
                .collect();
            all.sort_by(|a, b| a.0.total_cmp(&b.0));
            all.iter().take(10).map(|x| x.1).collect()
        })
        .collect();
    for ef in [10usize, 200, 400, 800, 1600] {
        let mut hit = 0;
        for (q, t) in queries.iter().zip(&truth) {
            let res = rd
                .search(&SearchRequest::new(q, 10, &allowed).with_ef(ef))
                .unwrap();
            hit += res.iter().filter(|(s, _)| t.contains(&s.0)).count();
        }
        if ef == contextra_vector::recommended_ef(10) {
            at_default = hit as f32 / 1000.0;
        }
        println!(
            "n={n} clustered={clustered} filter={filter_half} ef={ef} recall@10={:.3}",
            hit as f32 / 1000.0
        );
    }
    at_default
}

#[test]
#[ignore = "Messsonde"]
fn probe() {
    for &n in &[22_000usize, 30_000] {
        for &(c, f) in &[(false, false), (true, false), (false, true)] {
            let _ = run(n, c, f);
        }
    }
}

/// Zielwert: Recall@10 >= 0,90 bei 30k Zufallsvektoren mit dem Standard-`ef` der Engine.
/// Aufbau dauert Minuten, daher nur im Release-Lauf.
#[test]
#[cfg_attr(debug_assertions, ignore = "nur im Release-Lauf")]
fn recall_30k_random_at_recommended_ef() {
    let recall = run(30_000, false, false);
    assert!(recall >= 0.90, "Recall@10 {recall} < 0,90");
}
