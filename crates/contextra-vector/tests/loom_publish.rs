//! Loom `L-VEC-1`: Leser sehen den alten oder den neuen Snapshot, nie eine Mischung (`I-VEC-6`).
//!
//! Lauf: `RUSTFLAGS="--cfg contextra_loom" cargo test -p contextra-vector --release --test loom_publish`
#![cfg(contextra_loom)]
#![allow(clippy::expect_used)]

use contextra_vector::publish::PublishCell;
use contextra_vector::{ChunkSlot, DistanceMetric, SearchRequest, VectorConfig, VectorWriter};
use roaring::RoaringBitmap;
use std::sync::atomic::AtomicBool;

/// Snapshot aus zwei Feldern, die nur gemeinsam gültig sind.
struct Pair {
    generation: u32,
    slots: Vec<u32>,
}

#[test]
fn reader_sees_old_or_new_never_mixed() {
    loom::model(|| {
        let cell = PublishCell::new(Pair {
            generation: 0,
            slots: vec![0],
        });
        let reader_cell = cell.clone();
        let reader = loom::thread::spawn(move || {
            let first = reader_cell.load();
            let second = reader_cell.load();
            for snap in [&first, &second] {
                let expected: Vec<u32> = (0..=snap.generation).collect();
                assert_eq!(snap.slots, expected, "gemischter Snapshot");
            }
            // Monoton: ein späterer Load sieht nie einen älteren Stand.
            assert!(second.generation >= first.generation);
        });
        cell.store(Pair {
            generation: 1,
            slots: vec![0, 1],
        });
        reader.join().expect("reader");
    });
}

/// Loom `L-VEC-2`: Leser gegen `retire` + `publish_build` + `publish`. Jede Suche sieht den
/// alten oder den neuen Stand; das Retire ändert bei gleichem `allowed` nichts.
#[test]
fn reader_races_retire_and_publish_build() {
    loom::model(|| {
        let mut w = VectorWriter::new(VectorConfig {
            flat_threshold: 1,
            tail_limit: 1_000,
            ..VectorConfig::new(DistanceMetric::Euclidean)
        });
        for (slot, x) in [(0u32, 1.0f32), (1, 2.0), (2, 3.0)] {
            assert!(w.insert(ChunkSlot(slot), &[x, 0.0]).is_ok());
        }
        w.publish();
        let job = w.build_job(3).expect("job");
        let reader = w.reader();
        let search = |r: &contextra_vector::VectorReader| -> Vec<u32> {
            let allowed: RoaringBitmap = (0..4).collect();
            let query = [0.0f32, 0.0];
            r.search(&SearchRequest::new(&query, 2, &allowed))
                .expect("search")
                .into_iter()
                .map(|(slot, _)| slot.0)
                .collect()
        };
        let thread = loom::thread::spawn(move || {
            for _ in 0..2 {
                let hits = search(&reader);
                assert!(
                    hits == [0, 1] || hits == [3, 0],
                    "gemischter Stand: {hits:?}"
                );
            }
        });
        assert!(w.retire(ChunkSlot(1)).is_ok());
        assert!(w.insert(ChunkSlot(3), &[0.5, 0.0]).is_ok());
        let built = job.run(&AtomicBool::new(false)).expect("build");
        assert!(w.publish_build(built).is_ok());
        thread.join().expect("reader");
    });
}
