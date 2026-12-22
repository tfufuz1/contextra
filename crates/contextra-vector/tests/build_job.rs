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

/// Der Aufrufer stellt die Threads: Der Aufbau läuft über seinen Executor, und die
/// Suchergebnisse hängen nicht von der Threadzahl ab.
#[test]
fn build_job_runs_on_callers_executor_deterministically() {
    use contextra_vector::{BuildExecutor, BuildTask, ScopedThreads};
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct Counting(ScopedThreads, AtomicUsize);
    impl BuildExecutor for Counting {
        fn threads(&self) -> usize {
            self.0.threads()
        }
        fn run_all<'a>(&self, tasks: Vec<BuildTask<'a>>) {
            self.1.fetch_add(tasks.len(), Ordering::Relaxed);
            self.0.run_all(tasks);
        }
    }

    let dim = 16usize;
    let vector = |i: u32| -> Vec<f32> {
        (0..dim)
            .map(|d| ((i as usize * 31 + d * 17) as f32 * 0.13).sin() + 0.01)
            .collect()
    };
    let run = |threads: usize| {
        let mut w = VectorWriter::new(VectorConfig {
            flat_threshold: 100,
            tail_limit: usize::MAX / 2,
            ..VectorConfig::new(DistanceMetric::Cosine)
        });
        for i in 0..700u32 {
            let _ = w.insert(ChunkSlot(i), &vector(i)).unwrap();
        }
        let executor = Counting(ScopedThreads(threads), AtomicUsize::new(0));
        let built = w
            .build_job(700)
            .unwrap()
            .run_on(&AtomicBool::new(false), &executor)
            .unwrap();
        assert_eq!(w.publish_build(built).unwrap(), PublishOutcome::Published);
        w.publish();
        let allowed: RoaringBitmap = (0..700u32).collect();
        let reader = w.reader();
        let hits: Vec<Vec<(u32, u32)>> = (0..20u32)
            .map(|q| {
                let query = vector(1000 + q);
                reader
                    .search(&SearchRequest::new(&query, 10, &allowed).with_ef(16))
                    .unwrap()
                    .iter()
                    .map(|(s, d)| (s.0, d.to_bits()))
                    .collect()
            })
            .collect();
        (hits, executor.1.load(Ordering::Relaxed))
    };
    let (one, _) = run(1);
    let (four, tasks) = run(4);
    assert_eq!(one, four, "Graph hängt von der Threadzahl ab");
    assert!(tasks > 0, "Executor des Aufrufers nicht benutzt");
}
