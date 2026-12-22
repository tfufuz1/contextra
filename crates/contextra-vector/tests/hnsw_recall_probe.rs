//! Messsonde: Recall@10 des HNSW gegen exakten Scan (ef-Sweep, zufällig/geclustert).
//! `cargo test -p contextra-vector --release --locked --test hnsw_recall_probe -- --ignored --nocapture`
// Integrationstest: unwrap, Indexierung und Casts erlaubt, `Instant::now` nur zur Messung
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss,
    clippy::cast_sign_loss,
    clippy::disallowed_methods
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

fn run(n: usize, clustered: bool, filter_half: bool) -> Vec<(usize, f32)> {
    let mut gemessen = Vec::new();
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
    for ef in [
        10usize,
        contextra_vector::recommended_ef(10),
        200,
        400,
        800,
        1600,
    ] {
        let mut hit = 0;
        for (q, t) in queries.iter().zip(&truth) {
            let res = rd
                .search(&SearchRequest::new(q, 10, &allowed).with_ef(ef))
                .unwrap();
            hit += res.iter().filter(|(s, _)| t.contains(&s.0)).count();
        }
        gemessen.push((ef, hit as f32 / 1000.0));
        println!(
            "n={n} clustered={clustered} filter={filter_half} ef={ef} recall@10={:.3}",
            hit as f32 / 1000.0
        );
    }
    gemessen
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

/// Gate: Recall@10 bei 30k gleichverteilten Zufallsvektoren (128d) gegen die unabhängige
/// hnswlib-Referenz (`evidence/…/2026-12-12-hnsw-recall/reference-hnswlib.txt`, gleiche Daten,
/// `M = 16`, `ef_construction = 200`): bei `ef = 128` 0,625, bei `ef = 400` 0,901.
/// Gleichverteilte Zufallsvektoren sind für Graphindizes der Worst Case (hohe intrinsische
/// Dimension); ein absolutes Ziel von 0,90 beim Standard-`ef` ist dort auch für die Referenz
/// unerreichbar. Geprüft wird daher Parität (Toleranz 0,05) und das Ziel 0,90 bei `ef = 400`.
/// Aufbau dauert Minuten, daher nur im Release-Lauf.
#[test]
#[cfg_attr(debug_assertions, ignore = "nur im Release-Lauf")]
fn recall_30k_random_at_recommended_ef() {
    let gemessen = run(30_000, false, false);
    let bei = |ef: usize| gemessen.iter().find(|(e, _)| *e == ef).map(|(_, r)| *r);
    let standard = contextra_vector::recommended_ef(10);
    let r_std = bei(standard).expect("Standard-ef nicht gemessen");
    assert!(
        r_std >= 0.625 - 0.05,
        "Recall@10 {r_std} bei ef={standard} unter hnswlib-Referenz 0,625 (Toleranz 0,05)"
    );
    let r400 = bei(400).expect("ef=400 nicht gemessen");
    assert!(r400 >= 0.90, "Recall@10 {r400} bei ef=400 < 0,90");
}

fn built_reader(vs: &[Vec<f32>]) -> contextra_vector::VectorReader {
    let mut w = VectorWriter::new(VectorConfig {
        flat_threshold: 1000,
        tail_limit: usize::MAX / 2,
        ..VectorConfig::new(DistanceMetric::Cosine)
    });
    for (i, v) in vs.iter().enumerate() {
        let _ = w.insert(ChunkSlot(i as u32), v).unwrap();
    }
    let built = w
        .build_job(vs.len() as u32)
        .unwrap()
        .run(&AtomicBool::new(false))
        .unwrap();
    assert_eq!(w.publish_build(built).unwrap(), PublishOutcome::Published);
    w.publish();
    w.reader()
}

/// `D-43` (5): effektiv gilt `max(ef, 2·k)`, auch wenn der Aufrufer weniger verlangt.
#[test]
fn ef_below_two_k_is_raised_to_two_k() {
    let reader = built_reader(&data(3_000, false));
    let allowed: RoaringBitmap = (0..3_000).collect();
    let mut r = Lcg(11);
    for _ in 0..50 {
        let q: Vec<f32> = (0..DIM).map(|_| r.next()).collect();
        let search = |ef| {
            reader
                .search(&SearchRequest::new(&q, 10, &allowed).with_ef(ef))
                .unwrap()
        };
        assert_eq!(search(1), search(20));
    }
}

/// L2-normierte Gauß-Mischung mit 64 Clustern (`D-43`, Fixture (a)).
fn gaussian_mixture(count: usize, centers: &[Vec<f32>], rng: &mut Lcg) -> Vec<Vec<f32>> {
    let normal = |rng: &mut Lcg| {
        // Box-Muller; `next` liefert [-1, 1), daher auf (0, 1] abbilden.
        let u = ((1.0 - rng.next()) / 2.0).max(f32::MIN_POSITIVE);
        let v = (rng.next() + 1.0) / 2.0;
        (-2.0 * u.ln()).sqrt() * (std::f32::consts::TAU * v).cos()
    };
    (0..count)
        .map(|i| {
            let c = &centers[i % centers.len()];
            normalized(c.iter().map(|x| x + 0.05 * normal(rng)).collect())
        })
        .collect()
}

fn normalized(v: Vec<f32>) -> Vec<f32> {
    let norm = v.iter().map(|x| x * x).sum::<f32>().sqrt();
    v.into_iter().map(|x| x / norm).collect()
}

/// Gate `D-43` (R1): geclustert-normiert 10k×128, `ef=64`: Recall@10 ≥ 0,95.
#[test]
#[cfg_attr(debug_assertions, ignore = "nur im Release-Lauf")]
fn d43_recall_clustered_10k_ef64() {
    let mut r = Lcg(3);
    let centers: Vec<Vec<f32>> = (0..64)
        .map(|_| normalized((0..DIM).map(|_| r.next()).collect()))
        .collect();
    let vs = gaussian_mixture(10_000, &centers, &mut r);
    let queries = gaussian_mixture(200, &centers, &mut r);
    let reader = built_reader(&vs);
    let allowed: RoaringBitmap = (0..10_000).collect();
    let mut hit = 0;
    for q in &queries {
        let mut truth: Vec<(f32, u32)> = vs
            .iter()
            .enumerate()
            .map(|(i, v)| (cos(q, v), i as u32))
            .collect();
        truth.sort_by(|a, b| a.0.total_cmp(&b.0));
        let res = reader
            .search(&SearchRequest::new(q, 10, &allowed).with_ef(64))
            .unwrap();
        hit += res
            .iter()
            .filter(|(s, _)| truth.iter().take(10).any(|t| t.1 == s.0))
            .count();
    }
    let recall = hit as f32 / 2_000.0;
    println!("D-43 clustered 10k×128 ef=64 recall@10={recall:.4}");
    assert!(recall >= 0.95, "Recall@10 {recall} < 0,95");
}

/// Gauß-Mischung: 100 Zentren je Koordinate N(0,1), Streuung `sigma` (näher an Embeddings).
fn mixture(n: usize, sigma: f32, seed: u64) -> Vec<Vec<f32>> {
    mixture_dim(DIM, n, sigma, seed)
}

fn mixture_dim(dim: usize, n: usize, sigma: f32, seed: u64) -> Vec<Vec<f32>> {
    let normal = |r: &mut Lcg| {
        let u = ((1.0 - r.next()) / 2.0).max(f32::MIN_POSITIVE);
        let v = (r.next() + 1.0) / 2.0;
        (-2.0 * u.ln()).sqrt() * (std::f32::consts::TAU * v).cos()
    };
    let mut c = Lcg(1234);
    let centers: Vec<Vec<f32>> = (0..100)
        .map(|_| (0..dim).map(|_| normal(&mut c)).collect())
        .collect();
    let mut r = Lcg(seed);
    (0..n)
        .map(|_| {
            let k = (((r.next() + 1.0) * 50.0) as usize).min(99);
            centers[k]
                .iter()
                .map(|x| x + sigma * normal(&mut r))
                .collect()
        })
        .collect()
}

/// Aufbau wie in der Engine: nach je `step` Vektoren ein `BuildJob` (0 = einmalig am Ende).
fn build_stepwise(vs: &[Vec<f32>], step: usize) -> (VectorWriter, std::time::Duration) {
    let mut w = VectorWriter::new(VectorConfig {
        flat_threshold: 1000,
        tail_limit: usize::MAX / 2,
        ..VectorConfig::new(DistanceMetric::Cosine)
    });
    let step = if step == 0 { vs.len() } else { step };
    let mut time = std::time::Duration::ZERO;
    for (i, v) in vs.iter().enumerate() {
        let _ = w.insert(ChunkSlot(i as u32), v).unwrap();
        if (i + 1) % step == 0 || i + 1 == vs.len() {
            let job = w.build_job(i as u32 + 1).unwrap();
            let start = std::time::Instant::now();
            let built = job.run(&AtomicBool::new(false)).unwrap();
            time += start.elapsed();
            assert_eq!(w.publish_build(built).unwrap(), PublishOutcome::Published);
        }
    }
    w.publish();
    (w, time)
}

fn sweep(label: &str, vs: &[Vec<f32>], queries: &[Vec<f32>], step: usize) {
    let n = vs.len();
    let (w, time) = build_stepwise(vs, step);
    let reader = w.reader();
    let allowed: RoaringBitmap = (0..n as u32).collect();
    let truth: Vec<Vec<u32>> = queries
        .iter()
        .map(|q| {
            let mut all: Vec<(f32, u32)> = (0..n).map(|i| (cos(q, &vs[i]), i as u32)).collect();
            all.sort_by(|a, b| a.0.total_cmp(&b.0));
            all.iter().take(10).map(|x| x.1).collect()
        })
        .collect();
    let mut line = format!(
        "{label} n={n} step={step} aufbau={:.1}s",
        time.as_secs_f64()
    );
    for ef in [64usize, 128, 256, 400, 800] {
        let start = std::time::Instant::now();
        let mut hit = 0;
        for (q, t) in queries.iter().zip(&truth) {
            let res = reader
                .search(&SearchRequest::new(q, 10, &allowed).with_ef(ef))
                .unwrap();
            hit += res.iter().filter(|(s, _)| t.contains(&s.0)).count();
        }
        line += &format!(
            " | ef={ef} r={:.3} {:.0}us",
            hit as f32 / (10 * queries.len()) as f32,
            start.elapsed().as_secs_f64() * 1e6 / queries.len() as f64
        );
    }
    println!("{line}");
}

#[test]
#[ignore = "Messprogramm F-08"]
fn f08_matrix() {
    let mut qr = Lcg(7);
    let mut uniform = |dim: usize, n: usize| -> Vec<Vec<f32>> {
        (0..n)
            .map(|_| (0..dim).map(|_| qr.next()).collect())
            .collect()
    };
    for dim in [128usize, 384] {
        let base = uniform(dim, 30_000);
        let queries = uniform(dim, 200);
        sweep(&format!("uniform d={dim}"), &base, &queries, 0);
        for sigma in [0.3f32, 1.0] {
            sweep(
                &format!("gauss{sigma} d={dim}"),
                &mixture_dim(dim, 30_000, sigma, 5),
                &mixture_dim(dim, 200, sigma, 99),
                0,
            );
        }
    }
}

/// Aufbauzeit allein (mit `ISO_ALLEIN=1` messen).
#[test]
#[ignore = "Messprogramm F-08"]
fn f08_aufbau() {
    for (label, vs) in [
        ("uniform", data(30_000, false)),
        ("gauss1", mixture(30_000, 1.0, 5)),
    ] {
        let (_, time) = build_stepwise(&vs, 0);
        println!("{label} n=30000 d={DIM} aufbau={:.1}s", time.as_secs_f64());
    }
}

/// Flat-SQ8-Scan gegen die reine Kernelzeit desselben Datenvolumens: Ihr Verhältnis ist die
/// Obergrenze dessen, was Änderungen um den Kernel herum gewinnen könnten.
#[test]
#[ignore = "Messprogramm Flat-Scan"]
fn flat_scan_messung() {
    const N: usize = 100_000;
    const D: usize = 384;
    let mut flat = contextra_vector::FlatIndex::new(D, DistanceMetric::Cosine).unwrap();
    let mut r = Lcg(5);
    for i in 0..N as u32 {
        let v: Vec<f32> = (0..D).map(|_| r.next()).collect();
        flat.insert(ChunkSlot(i), &v).unwrap();
    }
    let allowed: RoaringBitmap = (0..N as u32).collect();
    let q: Vec<f32> = (0..D).map(|_| r.next()).collect();
    let codes: Vec<u8> = (0..N * D).map(|i| (i * 31) as u8).collect();
    let query = vec![7u8; D];
    for _ in 0..3 {
        let start = std::time::Instant::now();
        for _ in 0..50 {
            std::hint::black_box(flat.search(&q, 10, &allowed).unwrap());
        }
        let scan = start.elapsed().as_secs_f64() / 50.0;
        let start = std::time::Instant::now();
        for _ in 0..50 {
            let mut out = [0u32; 4];
            for c in codes.chunks_exact(4 * D) {
                let (a, rest) = c.split_at(D);
                let (b, rest) = rest.split_at(D);
                let (e, f) = rest.split_at(D);
                contextra_simd::batch_dot_u8_u8_x4(&query, [a, b, e, f], &mut out).unwrap();
                std::hint::black_box(&out);
            }
        }
        let kernel = start.elapsed().as_secs_f64() / 50.0;
        println!(
            "flat n={N} d={D} scan={:.2}ms kernel={:.2}ms verhaeltnis={:.2} durchsatz={:.1}GB/s",
            scan * 1e3,
            kernel * 1e3,
            scan / kernel,
            (N * D) as f64 / scan / 1e9
        );
    }
}

/// Regressionsgate F-08: 30k gruppierte Vektoren, Standard-`ef`.
#[test]
#[cfg_attr(debug_assertions, ignore = "nur im Release-Lauf")]
fn recall_30k_clustered_at_recommended_ef() {
    let vs = mixture(30_000, 1.0, 5);
    let queries = mixture(200, 1.0, 99);
    let (w, _) = build_stepwise(&vs, 0);
    let reader = w.reader();
    let allowed: RoaringBitmap = (0..30_000u32).collect();
    let mut hit = 0;
    for q in &queries {
        let mut truth: Vec<(f32, u32)> = vs
            .iter()
            .enumerate()
            .map(|(i, v)| (cos(q, v), i as u32))
            .collect();
        truth.sort_by(|a, b| a.0.total_cmp(&b.0));
        let ef = contextra_vector::recommended_ef(10);
        let res = reader
            .search(&SearchRequest::new(q, 10, &allowed).with_ef(ef))
            .unwrap();
        hit += res
            .iter()
            .filter(|(s, _)| truth.iter().take(10).any(|t| t.1 == s.0))
            .count();
    }
    let recall = hit as f32 / 2_000.0;
    println!("clustered 30k×128 recall@10={recall:.4}");
    assert!(recall >= 0.95, "Recall@10 {recall} < 0,95");
}
