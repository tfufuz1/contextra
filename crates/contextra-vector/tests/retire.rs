//! Retire ohne Inline-Neuaufbau und Recall nach 20 % Löschungen (`VEC-WP-30`, `D-122`, `I-VEC-4`).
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
use contextra_vector::{
    ChunkSlot, DistanceMetric, InsertOutcome, PublishOutcome, SearchRequest, VectorConfig,
    VectorIndex, VectorWriter,
};
use naive_reference::NaiveReferenceIndex;
use roaring::RoaringBitmap;
use std::sync::atomic::AtomicBool;

const DIM: usize = 32;
const N: usize = 1_500;
const CLUSTERS: usize = 15;
const FLAT_THRESHOLD: usize = 200;
const K: usize = 10;

/// Deterministische, geclusterte Fixture; Slot `i` gehört zu Cluster `i % CLUSTERS`.
fn clustered(mut state: u64) -> Vec<Vec<f32>> {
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
                .map(|c| c + next() * 0.2)
                .collect();
            normalize(&mut v);
            v
        })
        .collect()
}

fn writer(vectors: &[Vec<f32>]) -> VectorWriter {
    let mut w = VectorWriter::new(VectorConfig {
        flat_threshold: FLAT_THRESHOLD,
        tail_limit: usize::MAX,
        ..VectorConfig::new(DistanceMetric::Cosine)
    });
    for (i, v) in vectors.iter().enumerate() {
        assert_eq!(
            w.insert(ChunkSlot(i as u32), v).unwrap(),
            InsertOutcome::Inserted
        );
    }
    let built = w
        .build_job(N as u32)
        .unwrap()
        .run(&AtomicBool::new(false))
        .unwrap();
    assert_eq!(w.publish_build(built).unwrap(), PublishOutcome::Published);
    w
}

/// Zieht jeden `every`-ten Slot zurück und liefert die verbleibenden Slots.
fn retire_every(w: &mut VectorWriter, every: usize) -> RoaringBitmap {
    let mut alive = RoaringBitmap::new();
    alive.insert_range(0..N as u32);
    for slot in (0..N).step_by(every) {
        w.retire(ChunkSlot(slot as u32)).unwrap();
        alive.remove(slot as u32);
    }
    alive
}

/// `retire` startet keinen Neuaufbau: Auch bei 30 % Löschungen bleibt der Graph unverändert
/// (`covered` gleich, Neuaufbau nur geplant).
#[test]
fn retire_never_blocks_for_rebuild() {
    let vectors = clustered(0xA11_3001);
    let mut w = writer(&vectors);
    let alive = retire_every(&mut w, 3);
    assert_eq!(w.stats().covered as usize, N, "Graph wurde nicht ersetzt");
    assert!(w.plan_build().is_some(), "Neuaufbau ist nur geplant");
    let hits = w
        .search(&SearchRequest::new(&vectors[1], K, &alive))
        .unwrap();
    assert!(hits.iter().all(|(s, _)| alive.contains(s.0)));
}

/// Fassade: `delete` baut nie im Aufruf neu (kein Hintergrund-Ersatz, `covered` bleibt).
#[test]
fn facade_delete_does_not_rebuild_inline() {
    let vectors = clustered(0xA11_3002);
    let mut index = VectorIndex::new(DistanceMetric::Cosine, FLAT_THRESHOLD);
    for (i, v) in vectors.iter().enumerate() {
        index.insert(ChunkSlot(i as u32), v).unwrap();
    }
    index.build_hnsw_upto(N as u32).unwrap();
    let mut deleted = 0;
    for slot in (0..N as u32).step_by(3) {
        index.delete(ChunkSlot(slot)).unwrap();
        deleted += 1;
    }
    // Ein Neuaufbau im Aufruf würde die Markierungen verwerfen (`retired_in_graph` = 0).
    assert_eq!(index.stats().retired_in_graph, deleted);
    assert_eq!(index.hnsw_covered(), N);
}

/// Recall@10 gegen die exakte Referenz nach 20 % Löschungen, ohne Flat-Rückfall.
#[test]
fn recall_after_20pct_delete_ge_095() {
    let vectors = clustered(0xA11_3003);
    let mut w = writer(&vectors);
    let alive = retire_every(&mut w, 5);

    let mut naive = NaiveReferenceIndex::new(DistanceMetric::Cosine);
    for slot in &alive {
        naive.insert(ChunkSlot(slot), vectors[slot as usize].clone());
    }
    let allowed = alive.clone();
    let (mut found, mut total) = (0usize, 0usize);
    for q in vectors.iter().step_by(37).take(80) {
        let hits = w.search(&SearchRequest::new(q, K, &alive)).unwrap();
        assert!(hits.iter().all(|(s, _)| alive.contains(s.0)));
        let allowed = allowed.clone();
        let truth = naive
            .search_knn_acorn(q, K, &move |s: ChunkSlot| allowed.contains(s.0), 1)
            .unwrap();
        total += truth.len();
        found += truth
            .iter()
            .filter(|(s, _)| hits.iter().any(|(h, _)| h == s))
            .count();
    }
    let recall = found as f64 / total as f64;
    assert!(recall >= 0.95, "recall@10 = {recall:.3}");
    assert_eq!(
        w.stats().acorn_fallback_total,
        0,
        "Recall nur über Rückfall"
    );
}

/// Gleiche Eingaben und gleiche Retire-Folge (inklusive Einstiegspunkt) liefern gleiche Treffer.
#[test]
fn retire_deterministic_across_runs() {
    let vectors = clustered(0xA11_3004);
    let run = || {
        let mut w = writer(&vectors);
        let alive = retire_every(&mut w, 2);
        w.search(&SearchRequest::new(&vectors[7], K, &alive))
            .unwrap()
    };
    assert_eq!(run(), run());
}

/// `I-VEC-6`: Ein nicht veröffentlichtes `retire` ändert für Leser nichts, auch nicht im
/// HNSW-Anteil. Sichtbarkeit regelt allein `allowed` (`D-122`).
#[test]
fn unpublished_retire_does_not_change_reader_results() {
    const N: u32 = 600;
    let mut w = VectorWriter::new(VectorConfig {
        flat_threshold: 100,
        tail_limit: usize::MAX / 2,
        ..VectorConfig::new(DistanceMetric::Euclidean)
    });
    for i in 0..N {
        let angle = i as f32 * 0.01;
        let _ = w
            .insert(ChunkSlot(i), &[angle.cos(), angle.sin(), i as f32 * 0.001])
            .unwrap();
    }
    let built = w
        .build_job(N)
        .unwrap()
        .run(&AtomicBool::new(false))
        .unwrap();
    assert_eq!(w.publish_build(built).unwrap(), PublishOutcome::Published);
    let reader = w.reader();
    let allowed: RoaringBitmap = (0..N).collect();
    let angle = 3.0_f32;
    let query = [angle.cos(), angle.sin(), 0.3];
    let req = SearchRequest::new(&query, 5, &allowed);
    let before = reader.search(&req).unwrap();

    w.retire(before[0].0).unwrap();

    assert_eq!(reader.search(&req).unwrap(), before);
}

proptest::proptest! {
    #![proptest_config(proptest::prelude::ProptestConfig::with_cases(16))]

    /// `deletion_ghost_pointer_proptest`: Nach einem Neuaufbau zeigt kein Pfad des Graphen
    /// mehr auf einen zurückgezogenen Slot, auch wenn `allowed` ihn noch enthält.
    #[test]
    fn deletion_ghost_pointer_proptest(
        retired in proptest::collection::btree_set(0u32..300, 1..120),
        q in 0u32..300,
    ) {
        let mut w = VectorWriter::new(VectorConfig {
            flat_threshold: 50,
            tail_limit: usize::MAX / 2,
            ..VectorConfig::new(DistanceMetric::Euclidean)
        });
        let vector = |i: u32| {
            let a = i as f32 * 0.02;
            [a.cos(), a.sin()]
        };
        for i in 0..300 {
            let _ = w.insert(ChunkSlot(i), &vector(i)).unwrap();
        }
        for &slot in &retired {
            w.retire(ChunkSlot(slot)).unwrap();
        }
        let built = w.build_job(300).unwrap().run(&AtomicBool::new(false)).unwrap();
        assert_eq!(w.publish_build(built).unwrap(), PublishOutcome::Published);
        let allowed: RoaringBitmap = (0..300).collect();
        let hits = w.search(&SearchRequest::new(&vector(q), 10, &allowed)).unwrap();
        proptest::prop_assert_eq!(hits.len(), 10);
        proptest::prop_assert!(hits.iter().all(|(s, _)| !retired.contains(&s.0)));
    }
}
