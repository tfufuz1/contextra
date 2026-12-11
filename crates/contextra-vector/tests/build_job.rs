//! Hintergrund-`BuildJob` und Veröffentlichung (`VEC-WP-14`, `PLAN` §5.3, T-18).
// Integrationstest: unwrap und Casts erlaubt
#![allow(clippy::unwrap_used, clippy::cast_possible_truncation)]

use std::sync::atomic::AtomicBool;

use contextra_vector::{
    ChunkSlot, DistanceMetric, InsertOutcome, PublishOutcome, SearchRequest, VectorConfig,
    VectorError, VectorWriter,
};
use roaring::RoaringBitmap;

const DIM: usize = 16;

fn vector_for(slot: u32) -> Vec<f32> {
    (0..DIM)
        .map(|d| ((slot as f32) * 0.71 + d as f32 * 0.9).sin())
        .collect()
}

fn writer(flat_threshold: usize, tail_limit: usize) -> VectorWriter {
    VectorWriter::new(VectorConfig {
        flat_threshold,
        tail_limit,
        ..VectorConfig::new(DistanceMetric::Cosine)
    })
}

fn fill(writer: &mut VectorWriter, slots: std::ops::Range<u32>) {
    for slot in slots {
        let outcome = writer.insert(ChunkSlot(slot), &vector_for(slot)).unwrap();
        assert_eq!(outcome, InsertOutcome::Inserted);
    }
}

fn all(n: u32) -> RoaringBitmap {
    let mut allowed = RoaringBitmap::new();
    allowed.insert_range(0..n);
    allowed
}

fn never() -> AtomicBool {
    AtomicBool::new(false)
}

#[test]
fn plan_build_triggers_on_half_tail() {
    let mut w = writer(8, 16);
    fill(&mut w, 0..8);
    assert!(
        w.plan_build().is_none(),
        "len 8 liegt nicht über flat_threshold 8"
    );
    fill(&mut w, 8..9);
    // len 9 > 8 und tail 9 ≥ 16/2
    assert!(w.plan_build().is_some());
    let built = w.plan_build().unwrap().run(&never()).unwrap();
    assert_eq!(w.publish_build(built).unwrap(), PublishOutcome::Published);
    assert!(w.plan_build().is_none(), "Tail leer nach Veröffentlichung");
}

#[test]
fn build_job_publishes_without_blocking_insert() {
    let mut w = writer(8, 64);
    fill(&mut w, 0..40);
    let job = w.plan_build().unwrap();
    let handle = std::thread::spawn(move || job.run(&never()));
    // Der Schreiber fügt weiter ein, während der Job läuft.
    fill(&mut w, 40..60);
    let built = handle.join().unwrap().unwrap();
    assert_eq!(w.publish_build(built).unwrap(), PublishOutcome::Published);

    let stats = w.reader().stats();
    assert_eq!(stats.covered, 40);
    assert_eq!(
        stats.tail_len, 20,
        "Inserts während des Aufbaus bleiben im Tail"
    );
    assert_eq!(stats.len, 60);

    let reader = w.reader();
    let allowed = all(60);
    for slot in [3u32, 39, 40, 59] {
        let query = vector_for(slot);
        let hits = reader
            .search(&SearchRequest::new(&query, 1, &allowed))
            .unwrap();
        assert_eq!(hits.first().map(|h| h.0), Some(ChunkSlot(slot)));
    }
}

#[test]
fn build_abort_keeps_old_graph() {
    let mut w = writer(8, 64);
    fill(&mut w, 0..40);
    let built = w.plan_build().unwrap().run(&never()).unwrap();
    assert_eq!(w.publish_build(built).unwrap(), PublishOutcome::Published);
    fill(&mut w, 40..80);
    let before = w.reader().stats();

    let job = w.plan_build().unwrap();
    let cancel = AtomicBool::new(true);
    assert!(matches!(job.run(&cancel), Err(VectorError::Cancelled)));
    assert_eq!(w.reader().stats(), before, "Abbruch ändert nichts");

    let query = vector_for(5);
    let allowed = all(80);
    let hits = w
        .reader()
        .search(&SearchRequest::new(&query, 1, &allowed))
        .unwrap();
    assert_eq!(hits.first().map(|h| h.0), Some(ChunkSlot(5)));
}

#[test]
fn build_job_deterministic_for_seed() {
    let search = || {
        let mut w = writer(8, 1_000);
        fill(&mut w, 0..200);
        let built = w.build_job(200).unwrap().run(&never()).unwrap();
        assert_eq!(w.publish_build(built).unwrap(), PublishOutcome::Published);
        let reader = w.reader();
        let allowed = all(200);
        (0..20u32)
            .map(|q| {
                let query = vector_for(q * 7 + 1);
                let req = SearchRequest::new(&query, 10, &allowed).with_ef(16);
                reader
                    .search(&req)
                    .unwrap()
                    .into_iter()
                    .map(|(slot, dist)| (slot, dist.to_bits()))
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>()
    };
    assert_eq!(search(), search());
}

#[test]
fn retire_during_build_is_applied_on_publish() {
    let mut w = writer(8, 64);
    fill(&mut w, 0..40);
    let job = w.plan_build().unwrap();
    w.retire(ChunkSlot(7)).unwrap();
    let built = job.run(&never()).unwrap();
    assert_eq!(w.publish_build(built).unwrap(), PublishOutcome::Published);
    assert_eq!(w.stats().retired_in_graph, 1);
}

#[test]
fn stale_build_is_rejected() {
    let mut w = writer(8, 64);
    fill(&mut w, 0..40);
    let first = w.plan_build().unwrap();
    let second = w.plan_build().unwrap();
    assert_eq!(
        w.publish_build(first.run(&never()).unwrap()).unwrap(),
        PublishOutcome::Published
    );
    let before = w.stats();
    assert_eq!(
        w.publish_build(second.run(&never()).unwrap()).unwrap(),
        PublishOutcome::Stale
    );
    assert_eq!(w.stats(), before);
}
