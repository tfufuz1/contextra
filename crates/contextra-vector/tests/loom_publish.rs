//! Loom `L-VEC-1`: Leser sehen den alten oder den neuen Snapshot, nie eine Mischung (`I-VEC-6`).
//!
//! Lauf: `RUSTFLAGS="--cfg contextra_loom" cargo test -p contextra-vector --release --test loom_publish`
#![cfg(contextra_loom)]
#![allow(clippy::expect_used)]

use contextra_vector::publish::PublishCell;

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
