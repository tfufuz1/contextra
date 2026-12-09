//! Tests für den Flat-Scan-Grundpfad (`FlatIndex`, WP V1, Schritt 1).

use contextra_vector::flat::FlatIndex;
use contextra_vector::types::{ChunkSlot, DistanceMetric};
use roaring::RoaringBitmap;

/// Erzeugt eine deterministische, geclusterte 5 000 × 384-Fixture
/// (realistische Struktur statt reinem Zufallsrauschen) für CI-Recall-Tests.
fn build_clustered_5k_fixture(dim: usize) -> Vec<Vec<f32>> {
    let n = 5_000usize;
    let num_clusters = 50usize;
    let mut state: u64 = 0x5EED_CAFE_1234_5678;
    let mut next_f32 = || -> f32 {
        // Deterministischer LCG (kein std::rand-Zufall)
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
    index.build_hnsw_prefix(5).expect("build_hnsw_prefix");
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
