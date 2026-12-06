#![cfg(feature = "ports-compat")]
// Integration test: unwrap/indexing/hashset/cast permitted
#![allow(
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::disallowed_types,
    clippy::useless_conversion,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
use contextra_ports::VectorIndex;
use contextra_types::{DocId, TxId};
use contextra_vector::hnsw::{HnswConfig, HnswIndex};
use contextra_vector::DistanceMetric;
use rand::rngs::StdRng;
use rand::{Rng, SeedableRng};
use std::collections::HashSet;

fn generate_random_vectors(count: usize, dim: usize, seed: u64) -> Vec<Vec<f32>> {
    let mut rng = StdRng::seed_from_u64(seed);
    let mut vectors = Vec::with_capacity(count);
    for _ in 0..count {
        let mut v: Vec<f32> = (0..dim).map(|_| rng.gen_range(-1.0..1.0)).collect();
        let norm: f32 = v.iter().map(|x| x * x).sum::<f32>().sqrt();
        if norm > 0.0 {
            for x in v.iter_mut() {
                *x /= norm;
            }
        }
        vectors.push(v);
    }
    vectors
}

fn dot_product(a: &[f32], b: &[f32]) -> f32 {
    a.iter().zip(b.iter()).map(|(x, y)| x * y).sum()
}

fn brute_force_top_k(vectors: &[Vec<f32>], queries: &[Vec<f32>], k: usize) -> Vec<Vec<DocId>> {
    let mut all_top_k = Vec::with_capacity(queries.len());
    for query in queries {
        let mut scored: Vec<(DocId, f32)> = vectors
            .iter()
            .enumerate()
            .map(|(idx, v)| {
                // For unit vectors, Cosine distance = 1 - dot_product
                let dist = 1.0 - dot_product(query, v);
                (DocId::new((idx as u64).into()), dist)
            })
            .collect();

        scored.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
        let top_k: Vec<DocId> = scored.into_iter().take(k).map(|(id, _)| id).collect();
        all_top_k.push(top_k);
    }
    all_top_k
}

async fn build_hnsw_index(vectors: &[Vec<f32>]) -> HnswIndex {
    let dim = vectors[0].len();
    let config = HnswConfig {
        dimension: dim,
        max_elements: vectors.len() + 500,
        m: 16,
        ef_construction: 200,
        ef_search: 64,
        distance_metric: DistanceMetric::Cosine,
        rebuild_threshold: 0.0, // Disable automatic global rebuilds
        quantize: false,
        ..Default::default()
    };

    let index = HnswIndex::try_new(config).unwrap();
    let tx = TxId::new(1);
    for (i, v) in vectors.iter().enumerate() {
        index
            .insert(tx, DocId::new((i as u64).into()), v)
            .await
            .unwrap();
    }
    index.commit(tx).await.unwrap();
    index
}

async fn measure_recall_at_k(
    index: &HnswIndex,
    queries: &[Vec<f32>],
    ground_truth: &[Vec<DocId>],
    k: usize,
) -> f64 {
    let mut total_recall = 0.0;
    for (i, query) in queries.iter().enumerate() {
        let results = index.search(query, k).await.unwrap();
        let gt_set: HashSet<DocId> = ground_truth[i].iter().copied().collect();
        let hits = results
            .iter()
            .filter(|res| gt_set.contains(&res.doc_id))
            .count();
        total_recall += hits as f64 / k as f64;
    }
    total_recall / queries.len() as f64
}

fn select_local_cluster_region(vectors: &[Vec<f32>], fraction: f64) -> Vec<u64> {
    let count = (vectors.len() as f64 * fraction) as usize;
    let seed_vector = &vectors[0];
    let mut distances: Vec<(u64, f32)> = vectors
        .iter()
        .enumerate()
        .map(|(idx, v)| {
            let dist = 1.0 - dot_product(seed_vector, v);
            (idx as u64, dist)
        })
        .collect();

    distances.sort_by(|a, b| a.1.partial_cmp(&b.1).unwrap_or(std::cmp::Ordering::Equal));
    distances
        .into_iter()
        .take(count)
        .map(|(id, _)| id)
        .collect()
}

#[tokio::test]
async fn test_partial_rebuild_recall_regression() {
    // 1. Baue Index mit 2000 zufälligen 128-dim Vektoren
    let vectors = generate_random_vectors(2000, 128, 42);
    let index = build_hnsw_index(&vectors).await;

    // 2. Ground truth via Brute-Force für 50 Queries
    let queries = generate_random_vectors(50, 128, 99);
    let ground_truth = brute_force_top_k(&vectors, &queries, 10);

    // 3. Baseline-Recall messen (voller Index)
    let recall_before = measure_recall_at_k(&index, &queries, &ground_truth, 10).await;

    // 4. Lokal konzentrierte Löschung: 15% in einer Nachbarschaftsregion
    let region_ids = select_local_cluster_region(&vectors, 0.15);
    let tx_del = TxId::new(2);
    for id in &region_ids {
        index
            .delete(tx_del, DocId::new((*id).into()))
            .await
            .unwrap();
    }
    index.commit(tx_del).await.unwrap();

    // 5a. Recall OHNE rebuild_region() (nur Tombstones markiert)
    let recall_tombstoned_only = measure_recall_at_k(&index, &queries, &ground_truth, 10).await;

    // 5b. rebuild_region() aufrufen
    index.rebuild_region(region_ids.clone()).unwrap();
    let recall_after_rebuild = measure_recall_at_k(&index, &queries, &ground_truth, 10).await;

    println!("Recall vor Löschung: {recall_before:.4}");
    println!("Recall nach Tombstone (kein Rebuild): {recall_tombstoned_only:.4}");
    println!("Recall nach rebuild_region(): {recall_after_rebuild:.4}");

    // KRITISCHE ASSERTION: rebuild_region() darf Recall nicht signifikant
    // schlechter machen als reines Tombstoning
    assert!(
        recall_after_rebuild >= recall_tombstoned_only - 0.05,
        "rebuild_region() verschlechtert Recall@10 um mehr als 5pp: {} -> {}",
        recall_tombstoned_only,
        recall_after_rebuild
    );

    // Und: Absoluter Recall-Verlust gegenüber Baseline darf nicht dramatisch sein
    assert!(
        recall_after_rebuild >= recall_before - 0.15,
        "rebuild_region() Gesamt-Recall-Verlust > 15pp gegenüber Baseline: {} -> {}",
        recall_before,
        recall_after_rebuild
    );
}

fn brute_force_top_k_active(
    vectors: &[Vec<f32>],
    deleted: &HashSet<u64>,
    queries: &[Vec<f32>],
    k: usize,
) -> Vec<Vec<DocId>> {
    let mut all_top_k = Vec::with_capacity(queries.len());
    for query in queries {
        let mut scored: Vec<(DocId, f32)> = vectors
            .iter()
            .enumerate()
            .filter(|(idx, _)| !deleted.contains(&(*idx as u64)))
            .map(|(idx, v)| {
                let dist = 1.0 - dot_product(query, v);
                (DocId::new((idx as u64).into()), dist)
            })
            .collect();

        scored.sort_by(|a, b| a.1.total_cmp(&b.1));
        let top_k: Vec<DocId> = scored.into_iter().take(k).map(|(id, _)| id).collect();
        all_top_k.push(top_k);
    }
    all_top_k
}

async fn build_seeded_hnsw(vectors: &[Vec<f32>], seed: u64) -> HnswIndex {
    use contextra_vector::SeededRng;
    use std::sync::Arc;

    let dim = vectors[0].len();
    let config = HnswConfig {
        dimension: dim,
        max_elements: vectors.len() + 100,
        m: 16,
        ef_construction: 100,
        ef_search: 64,
        distance_metric: DistanceMetric::Cosine,
        rebuild_threshold: 0.0,
        quantize: false,
        ..Default::default()
    };

    let index = HnswIndex::try_new_with_rng(config, Arc::new(SeededRng::new(seed))).unwrap();
    let tx = TxId::new(1);
    for (i, v) in vectors.iter().enumerate() {
        index
            .insert(tx, DocId::new((i as u64).into()), v)
            .await
            .unwrap();
    }
    index.commit(tx).await.unwrap();
    index
}

/// Reproduzierbare Messsonde (Spez. P-02): vergleicht Recall@10 OHNE vs. MIT `rebuild_region`
/// bei 10 %, 30 % und 50 % Löschung auf zwei identisch geseedeten Indizes im selben Lauf.
#[tokio::test]
async fn test_partial_rebuild_improves_or_matches_recall_10_30_50_pct() {
    let num_vectors = 2_000;
    let dim = 128;
    let num_queries = 50;
    let k = 10;

    let vectors = generate_random_vectors(num_vectors, dim, 42);
    let queries = generate_random_vectors(num_queries, dim, 1337);

    for &pct in &[10usize, 30, 50] {
        let tombstone_count = (num_vectors * pct) / 100;
        let tombstone_ids: Vec<u64> = (1..=tombstone_count as u64).collect();
        let tombstone_set: HashSet<u64> = tombstone_ids.iter().copied().collect();
        let ground_truth = brute_force_top_k_active(&vectors, &tombstone_set, &queries, k);

        // Zwei identisch aufgebaute Indizes (Gegenprobe im selben Lauf, keine Seiteneffekte)
        let idx_without = build_seeded_hnsw(&vectors, 777).await;
        let idx_with = build_seeded_hnsw(&vectors, 777).await;

        let tx_del = TxId::new(2);
        for &id in &tombstone_ids {
            idx_without
                .delete(tx_del, DocId::new(id.into()))
                .await
                .unwrap();
            idx_with
                .delete(tx_del, DocId::new(id.into()))
                .await
                .unwrap();
        }
        idx_without.commit(tx_del).await.unwrap();
        idx_with.commit(tx_del).await.unwrap();

        let recall_without = measure_recall_at_k(&idx_without, &queries, &ground_truth, k).await;

        idx_with.rebuild_region(tombstone_ids).unwrap();
        let recall_with = measure_recall_at_k(&idx_with, &queries, &ground_truth, k).await;

        println!(
            "P-02 Sonde (n={num_vectors}, dim={dim}, {pct}% geloescht): ohne Rebuild={recall_without:.4}, mit Rebuild={recall_with:.4}, delta={:+.4}",
            recall_with - recall_without
        );

        assert!(
            recall_with >= recall_without,
            "P-02 Regression bei {pct}% Loeschung: Recall@10 mit rebuild_region ({recall_with:.4}) < ohne Rebuild ({recall_without:.4})"
        );
        assert!(
            idx_with.verify_full_connectivity(),
            "INV-VEC-CONNECTIVITY-1 verletzt nach rebuild_region bei {pct}% Loeschung"
        );
    }
}
