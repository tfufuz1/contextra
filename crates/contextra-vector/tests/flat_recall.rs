//! Tests für den Flat-Scan-Grundpfad (`FlatIndex`, WP V1, Schritt 1).
// Integrationstest: expect/Indexierung/Casts erlaubt
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::cast_possible_truncation
)]

use contextra_vector::flat::FlatIndex;
use contextra_vector::types::{ChunkSlot, DistanceMetric};
use roaring::RoaringBitmap;

/// Erzeugt eine deterministische, geclusterte Fixture (realistische Struktur statt Rauschen).
fn generate_clustered_fixture(
    n: usize,
    dim: usize,
    num_clusters: usize,
    mut state: u64,
) -> Vec<Vec<f32>> {
    let mut next_f32 = || -> f32 {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        let bits = ((state >> 32) as u32) as f32 / (u32::MAX as f32);
        bits * 2.0 - 1.0
    };

    let mut centers = Vec::with_capacity(num_clusters);
    for _ in 0..num_clusters {
        let mut c = Vec::with_capacity(dim);
        let mut norm_sq = 0.0f32;
        for _ in 0..dim {
            let v = next_f32();
            norm_sq += v * v;
            c.push(v);
        }
        let inv = 1.0 / norm_sq.sqrt().max(1e-6);
        for v in &mut c {
            *v *= inv;
        }
        centers.push(c);
    }

    let mut vectors = Vec::with_capacity(n);
    for i in 0..n {
        let center = &centers[i % num_clusters];
        let mut vec = Vec::with_capacity(dim);
        let mut norm_sq = 0.0f32;
        for &c in center {
            let v = c + next_f32() * 0.15;
            norm_sq += v * v;
            vec.push(v);
        }
        let inv = 1.0 / norm_sq.sqrt().max(1e-6);
        for v in &mut vec {
            *v *= inv;
        }
        vectors.push(vec);
    }
    vectors
}

fn cosine_distance_f32(a: &[f32], b: &[f32]) -> f32 {
    let dot: f32 = a.iter().zip(b.iter()).map(|(x, y)| x * y).sum();
    let na: f32 = a.iter().map(|x| x * x).sum::<f32>().sqrt();
    let nb: f32 = b.iter().map(|x| x * x).sum::<f32>().sqrt();
    1.0 - (dot / (na * nb).max(1e-12))
}

/// Erzeugt eine deterministische, geclusterte 5 000 × 384-Fixture
/// (realistische Struktur statt reinem Zufallsrauschen) für CI-Recall-Tests.
fn build_clustered_5k_fixture(dim: usize) -> Vec<Vec<f32>> {
    generate_clustered_fixture(5_000, dim, 50, 0x5EED_CAFE_1234_5678)
}

#[test]
fn flat_exact_recall_is_one() {
    let dim = 384usize;
    let vectors = build_clustered_5k_fixture(dim);

    let mut index = FlatIndex::new(dim, DistanceMetric::Cosine).expect("FlatIndex::new");
    let mut allowed = RoaringBitmap::new();
    for (i, v) in vectors.iter().enumerate() {
        let slot = ChunkSlot(i as u32);
        index.insert(slot, v).expect("insert");
        allowed.insert(slot.0);
    }

    let k = 10usize;
    let num_queries = 20usize;
    let mut total_hits = 0usize;

    for q_idx in 0..num_queries {
        let query = &vectors[q_idx * 250];

        // Exakte Ground-Truth in f32
        let mut exact: Vec<(u32, f32)> = vectors
            .iter()
            .enumerate()
            .map(|(i, v)| {
                let d = contextra_vector::distance::compute_distance_trusted(
                    query,
                    v,
                    DistanceMetric::Cosine,
                )
                .expect("dist");
                (i as u32, d)
            })
            .collect();
        exact.sort_by(|a, b| a.1.total_cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
        let truth: std::collections::BTreeSet<u32> =
            exact.iter().take(k).map(|(id, _)| *id).collect();

        let results = index.search(query, k, &allowed).expect("search");
        assert_eq!(results.len(), k);
        // I-VEC-1: Jeder Treffer liegt in `allowed`
        for (slot, _) in &results {
            assert!(allowed.contains(slot.0), "Treffer nicht in allowed");
            if truth.contains(&slot.0) {
                total_hits += 1;
            }
        }
    }

    let recall = total_hits as f64 / (num_queries * k) as f64;
    assert!(
        (recall - 1.0).abs() < f64::EPSILON,
        "Erwartet Recall@10 = 1.0 auf 5k-Fixture, erhalten: {recall:.4}"
    );
}

#[test]
fn tail_is_searched_before_hnsw_covers() {
    use contextra_vector::{SearchRequest, VectorIndex};

    let dim = 16;
    let mut index = VectorIndex::new(DistanceMetric::Cosine, 8);
    let mut allowed = RoaringBitmap::new();

    for i in 0..20u32 {
        let mut v = vec![0.0f32; dim];
        v[(i as usize) % dim] = 1.0;
        v[((i as usize) + 1) % dim] = (i as f32) * 0.05;
        index.insert(ChunkSlot(i), &v).expect("insert");
        allowed.insert(i);
    }

    // Insert wartet nie auf HNSW: covered ist noch 0, alle Vektoren liegen im Tail.
    assert_eq!(index.hnsw_covered(), 0);

    let mut target = vec![0.0f32; dim];
    target[19 % dim] = 1.0;
    target[20 % dim] = 19.0 * 0.05;

    let req = SearchRequest::new(&target, 3, &allowed);
    let results = index.search(&req).expect("search");
    assert_eq!(results.len(), 3);
    assert_eq!(
        results[0].0,
        ChunkSlot(19),
        "Vektor im Tail muss gefunden werden, bevor HNSW ihn abdeckt"
    );
}

#[test]
fn search_does_not_copy_seq_log() {
    use contextra_vector::{SearchRequest, VectorIndex};

    let dim = 8;
    let mut index = VectorIndex::new(DistanceMetric::Cosine, 4);
    let mut allowed = RoaringBitmap::new();

    for i in 0..10u32 {
        let mut v = vec![0.0f32; dim];
        v[(i as usize) % dim] = 1.0;
        index.insert(ChunkSlot(i), &v).expect("insert");
        if i % 2 == 0 {
            allowed.insert(i);
        }
    }

    // HNSW deckt [0, 5) ab, Tail enthält [5, 10)
    index.build_hnsw_upto(5).expect("build_hnsw_upto");
    assert_eq!(index.hnsw_covered(), 5);

    let mut q = vec![0.0f32; dim];
    q[6 % dim] = 1.0;
    let req = SearchRequest::new(&q, 5, &allowed);
    let results = index.search(&req).expect("search");
    assert!(!results.is_empty());
    for (slot, _) in &results {
        assert!(
            allowed.contains(slot.0),
            "Sichtbarkeit kommt ausschließlich aus allowed (kein seq_log)"
        );
    }
    assert!(
        results.iter().any(|(slot, _)| slot.0 == 6),
        "Tail-Vektor 6 muss trotz aktivem HNSW-Präfix gefunden werden"
    );
}

#[test]
fn recall_after_20pct_delete_ge_095() {
    use contextra_vector::{SearchRequest, VectorIndex, HNSW_REBUILD_DELETION_RATIO};

    assert!(
        (HNSW_REBUILD_DELETION_RATIO - 0.20).abs() < f64::EPSILON,
        "Rebuild-Schwelle muss 20 % (0.20) sein, ist: {HNSW_REBUILD_DELETION_RATIO}"
    );

    let n = 1_000usize;
    let dim = 64usize;
    let vectors = generate_clustered_fixture(n, dim, 20, 0xD31E_7E20);

    let mut index = VectorIndex::new(DistanceMetric::Cosine, 100);
    let mut allowed = RoaringBitmap::new();
    for (i, v) in vectors.iter().enumerate() {
        let slot = i as u32;
        index.insert(ChunkSlot(slot), v).expect("insert");
        allowed.insert(slot);
    }
    index.build_hnsw_upto(n as u32).expect("build_hnsw_upto");

    // 20 % der Vektoren löschen (jeden 5. Slot)
    for i in (0..n).step_by(5) {
        let slot = i as u32;
        index.delete(ChunkSlot(slot)).expect("delete");
        allowed.remove(slot);
    }

    let queries = generate_clustered_fixture(50, dim, 20, 0x9999_2026);
    let k = 10usize;
    let mut total_hits = 0usize;

    for q in &queries {
        let mut exact: Vec<(u32, f32)> = allowed
            .iter()
            .map(|id| (id, cosine_distance_f32(q, &vectors[id as usize])))
            .collect();
        exact.sort_by(|a, b| a.1.total_cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
        let truth: std::collections::BTreeSet<u32> =
            exact.iter().take(k).map(|(id, _)| *id).collect();

        let req = SearchRequest::new(q, k, &allowed).with_ef(64);
        let results = index.search(&req).expect("search");
        assert_eq!(results.len(), k);
        for (slot, _) in &results {
            // I-VEC-4: Gelöschte Knoten erscheinen nie als Treffer
            assert!(
                allowed.contains(slot.0),
                "Gelöschter Slot {} erschien!",
                slot.0
            );
            if truth.contains(&slot.0) {
                total_hits += 1;
            }
        }
    }

    let recall = total_hits as f64 / (queries.len() * k) as f64;
    assert!(
        recall >= 0.95,
        "Erwartet Recall@10 >= 0.95 nach 20 % Löschungen, erhalten: {recall:.4}"
    );
}

#[test]
fn filtered_1pct_recall() {
    use contextra_vector::{SearchRequest, VectorIndex};

    let n = 2_000usize;
    let dim = 64usize;
    let vectors = generate_clustered_fixture(n, dim, 25, 0xAC0B_0001);

    let mut index = VectorIndex::new(DistanceMetric::Cosine, 200);
    for (i, v) in vectors.iter().enumerate() {
        index.insert(ChunkSlot(i as u32), v).expect("insert");
    }
    index.build_hnsw_upto(n as u32).expect("build_hnsw_upto");

    // 1 %-Filter: nur 20 von 2 000 Slots sind erlaubt (|allowed| = 20 <= flat_threshold = 200)
    let mut allowed = RoaringBitmap::new();
    for i in (0..n).step_by(100) {
        allowed.insert(i as u32);
    }
    assert_eq!(allowed.len(), 20);

    let queries = generate_clustered_fixture(30, dim, 25, 0xAC0B_0002);
    let k = 10usize;
    let mut total_hits = 0usize;

    for q in &queries {
        let mut exact: Vec<(u32, f32)> = allowed
            .iter()
            .map(|id| (id, cosine_distance_f32(q, &vectors[id as usize])))
            .collect();
        exact.sort_by(|a, b| a.1.total_cmp(&b.1).then_with(|| a.0.cmp(&b.0)));
        let truth: std::collections::BTreeSet<u32> =
            exact.iter().take(k).map(|(id, _)| *id).collect();

        let req = SearchRequest::new(q, k, &allowed).with_ef(32);
        let results = index.search(&req).expect("search");
        assert_eq!(
            results.len(),
            k,
            "Bei 1 %-Filter müssen alle k={k} Treffer gefunden werden"
        );
        for (slot, _) in &results {
            assert!(
                allowed.contains(slot.0),
                "I-VEC-1 verletzt: Slot nicht in allowed"
            );
            if truth.contains(&slot.0) {
                total_hits += 1;
            }
        }
    }

    let recall = total_hits as f64 / (queries.len() * k) as f64;
    assert!(
        recall >= 0.95,
        "Erwartet Recall@10 >= 0.95 bei 1 %-Filter, erhalten: {recall:.4}"
    );
}

#[test]
fn restart_without_rebuild() {
    use contextra_vector::{SearchRequest, VectorIndex};

    let dir = tempfile::tempdir().expect("tempdir");
    let n = 200usize;
    let dim = 32usize;
    let vectors = generate_clustered_fixture(n, dim, 10, 0x5E60_0007);

    let mut index = VectorIndex::new(DistanceMetric::Cosine, 50);
    let mut allowed = RoaringBitmap::new();
    for (i, v) in vectors.iter().enumerate() {
        index.insert(ChunkSlot(i as u32), v).expect("insert");
        allowed.insert(i as u32);
    }
    index.build_hnsw_upto(150).expect("build_hnsw_upto");

    let q = &vectors[42];
    let req = SearchRequest::new(q, 5, &allowed);
    let before = index.search(&req).expect("search before flush");

    // Atomarer Segment-Flush über contextra-sys
    index.flush_segment(dir.path(), 1).expect("flush_segment");

    // Neustart: Segment laden ohne Neuaufbau
    let reopened = VectorIndex::open_segment(dir.path(), 1, 50).expect("open_segment");
    assert_eq!(reopened.len(), n);
    assert_eq!(
        reopened.hnsw_covered(),
        0,
        "Kaltstart darf keinen HNSW-Neuaufbau auslösen"
    );

    let after = reopened.search(&req).expect("search after reopen");
    assert_eq!(before.len(), after.len());
    assert_eq!(
        before[0].0, after[0].0,
        "Top-1-Treffer muss nach Kaltstart identisch sein"
    );
}

/// Exakte Distanz in `f32` als Referenz (gleiche Semantik wie der Crate: kleiner = besser).
#[allow(clippy::panic)]
fn reference_distance(metric: DistanceMetric, a: &[f32], b: &[f32]) -> f32 {
    match metric {
        DistanceMetric::Cosine => cosine_distance_f32(a, b),
        DistanceMetric::Euclidean => a.iter().zip(b).map(|(x, y)| (x - y) * (x - y)).sum(),
        DistanceMetric::DotProduct => -a.iter().zip(b).map(|(x, y)| x * y).sum::<f32>(),
        other => panic!("Referenz kennt die Metrik {other:?} nicht"),
    }
}

/// F08: Daten mit Mittelwert ≠ 0 und Normen 0,1…50 (nicht normalisiert). Unter einer festen
/// Kalibrierung `[-1, 1]` würden die Codes geclippt und der Grobscan verzerrt.
#[test]
fn flat_recall_offset_unnormalized() {
    let dim = 64usize;
    let n = 4_000usize;
    let base = generate_clustered_fixture(n + 50, dim, 40, 0x0F08_0F08_0F08_0F08);
    let scale = |i: usize| 0.1 + (i % 500) as f32 * 0.1; // 0,1 … 50
    let shifted: Vec<Vec<f32>> = base
        .iter()
        .enumerate()
        .map(|(i, v)| {
            let s = scale(i.wrapping_mul(7919));
            v.iter().map(|x| (x + 0.4) * s).collect()
        })
        .collect();
    let (data, queries) = shifted.split_at(n);
    let k = 10usize;
    for metric in [
        DistanceMetric::Cosine,
        DistanceMetric::Euclidean,
        DistanceMetric::DotProduct,
    ] {
        let mut index = FlatIndex::new(dim, metric).expect("FlatIndex::new");
        for (i, v) in data.iter().enumerate() {
            index.insert(ChunkSlot(i as u32), v).expect("insert");
        }
        let allowed: RoaringBitmap = (0..n as u32).collect();
        let mut hits = 0usize;
        for q in queries {
            let mut truth: Vec<(u32, f32)> = data
                .iter()
                .enumerate()
                .map(|(i, v)| (i as u32, reference_distance(metric, q, v)))
                .collect();
            truth.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
            let got = index.search(q, k, &allowed).expect("search");
            hits += got
                .iter()
                .filter(|(s, _)| truth[..k].iter().any(|(t, _)| *t == s.0))
                .count();
        }
        let recall = hits as f64 / (queries.len() * k) as f64;
        assert!(recall >= 0.99, "{metric:?}: Recall@10 = {recall}");
    }
}
