//! Gefilterte Suche über den HNSW-Pfad (`VEC-WP-22`, `D-122` (B)).
//!
//! Prüft, dass `|allowed| > flat_threshold` über die ACORN-Pre-Filter-Traversierung läuft
//! (kein Flat-Rückfall), Recall gegen die exakte Referenz hält und bei Unterfüllung exakt
//! auf den Flat-Scan zurückfällt.
// Integrationstest: expect/Indexierung/Casts erlaubt
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::indexing_slicing,
    clippy::cast_possible_truncation,
    clippy::cast_precision_loss
)]

use contextra_vector::acorn::FilteredIndex;
#[path = "support/naive_reference.rs"]
mod naive_reference;
use contextra_vector::index::{SearchRequest, VectorIndex};
use contextra_vector::types::{ChunkSlot, DistanceMetric};
use naive_reference::NaiveReferenceIndex;
use roaring::RoaringBitmap;

const DIM: usize = 64;
const N: usize = 6_000;
const CLUSTERS: usize = 20;
const FLAT_THRESHOLD: usize = 200;
const K: usize = 10;

/// Deterministische, geclusterte Fixture; Slot `i` gehört zu Cluster `i % CLUSTERS`.
fn clustered(noise: f32, mut state: u64) -> Vec<Vec<f32>> {
    let mut next = || -> f32 {
        state = state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        ((state >> 32) as u32) as f32 / (u32::MAX as f32) * 2.0 - 1.0
    };
    let normalize = |v: &mut Vec<f32>| {
        let n = v.iter().map(|x| x * x).sum::<f32>().sqrt().max(1e-6);
        v.iter_mut().for_each(|x| *x /= n);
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
                .map(|c| c + next() * noise)
                .collect();
            normalize(&mut v);
            v
        })
        .collect()
}

fn built_index(vectors: &[Vec<f32>]) -> VectorIndex {
    let mut index = VectorIndex::new(DistanceMetric::Cosine, FLAT_THRESHOLD);
    for (i, v) in vectors.iter().enumerate() {
        index.insert(ChunkSlot(i as u32), v).expect("insert");
    }
    index.build_hnsw_upto(N as u32).expect("build");
    assert_eq!(index.hnsw_covered(), N);
    index
}

fn reference(vectors: &[Vec<f32>]) -> NaiveReferenceIndex {
    let mut naive = NaiveReferenceIndex::new(DistanceMetric::Cosine);
    for (i, v) in vectors.iter().enumerate() {
        naive.insert(ChunkSlot(i as u32), v.clone());
    }
    naive
}

/// Gestreute Auswahl von etwa `1/every` aller Slots über alle Cluster.
fn scattered(every: u32) -> RoaringBitmap {
    (0..N as u32)
        .filter(|s| (s.wrapping_mul(2_654_435_761) >> 7) % every == 0)
        .collect()
}

fn exact(naive: &NaiveReferenceIndex, q: &[f32], allowed: &RoaringBitmap) -> Vec<(ChunkSlot, f32)> {
    // `Predicate` ist `dyn Fn + 'static`; die Menge wird deshalb in den Abschluss bewegt.
    let allowed = allowed.clone();
    naive
        .search_knn_acorn(q, K, &move |s: ChunkSlot| allowed.contains(s.0), 1)
        .expect("reference")
}

/// Bei `|allowed| > flat_threshold` beantwortet der Graph die Anfrage selbst.
#[test]
fn acorn_path_used_above_threshold() {
    let vectors = clustered(0.15, 0xAC0_2201);
    let index = built_index(&vectors);
    let allowed = scattered(20);
    assert!(allowed.len() as usize > FLAT_THRESHOLD);

    for q in vectors.iter().step_by(97).take(40) {
        let hits = index
            .search(&SearchRequest::new(q, K, &allowed))
            .expect("search");
        assert_eq!(hits.len(), K);
        assert!(hits.iter().all(|(s, _)| allowed.contains(s.0)));
    }
    assert_eq!(index.stats().acorn_fallback_total, 0);
}

/// Recall@10 bei 5 % Selektivität über den Graphpfad, gemessen gegen die exakte Referenz.
#[test]
fn filtered_5pct_recall_ge_095() {
    let vectors = clustered(0.15, 0xAC0_2202);
    let index = built_index(&vectors);
    let naive = reference(&vectors);
    let allowed = scattered(20);

    let mut found = 0usize;
    let mut total = 0usize;
    for q in vectors.iter().step_by(61).take(60) {
        let hits = index
            .search(&SearchRequest::new(q, K, &allowed))
            .expect("search");
        let truth = exact(&naive, q, &allowed);
        total += truth.len();
        found += truth
            .iter()
            .filter(|(s, _)| hits.iter().any(|(h, _)| h == s))
            .count();
    }
    let recall = found as f64 / total as f64;
    assert!(recall >= 0.95, "recall@10 = {recall:.3}");
    assert_eq!(
        index.stats().acorn_fallback_total,
        0,
        "Recall nur über Rückfall"
    );
}

/// Erreicht die Traversierung zu wenige erlaubte Knoten, liefert der Rückfall das exakte Ergebnis.
#[test]
fn filtered_fallback_on_underfill_is_exact() {
    let vectors = clustered(0.02, 0xAC0_2203);
    let index = built_index(&vectors);
    let naive = reference(&vectors);
    // Nur Cluster 0 ist erlaubt (300 Slots); angefragt wird nahe anderer Cluster.
    let allowed: RoaringBitmap = (0..N as u32)
        .filter(|s| *s as usize % CLUSTERS == 0)
        .collect();
    assert!(allowed.len() as usize > FLAT_THRESHOLD);

    for q in vectors.iter().skip(1).step_by(CLUSTERS + 1).take(20) {
        let hits = index
            .search(&SearchRequest::new(q, K, &allowed))
            .expect("search");
        let truth = exact(&naive, q, &allowed);
        let hit_slots: Vec<ChunkSlot> = hits.iter().map(|(s, _)| *s).collect();
        let truth_slots: Vec<ChunkSlot> = truth.iter().map(|(s, _)| *s).collect();
        assert_eq!(hit_slots, truth_slots);
    }
    assert!(index.stats().acorn_fallback_total > 0);
}
