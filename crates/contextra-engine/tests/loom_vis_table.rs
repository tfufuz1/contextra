//! Loom-Nebenläufigkeitstests für `contextra_engine::VisTable` (`INV-COMMIT-2`).
//!
//! Prüft die produktive Sichtbarkeitstabelle unter allen Thread-Verschränkungen
//! (`RUSTFLAGS="--cfg contextra_engine_loom"`).

#![cfg(contextra_engine_loom)]
#![allow(clippy::unwrap_used, clippy::expect_used)]

use contextra_engine::VisTable;
use contextra_types::{ChunkSlot, CommitSeq};
use loom::sync::Arc;
use loom::thread;

fn run_model(f: impl Fn() + Sync + Send + 'static) {
    let mut b = loom::model::Builder::new();
    if b.preemption_bound.is_none() {
        b.preemption_bound = Some(2);
    }
    b.check(f);
}

/// Ein nebenläufiger Leser sieht entweder „noch nicht eingefügt“ oder „eingefügt ab seq=5“,
/// niemals einen halb geschriebenen Zustand und niemals Sichtbarkeit vor `ins_seq`.
#[test]
fn loom_vis_table_concurrent_insert_and_read() {
    run_model(|| {
        let tbl = Arc::new(VisTable::new());
        let w = Arc::clone(&tbl);
        let r = Arc::clone(&tbl);

        let writer = thread::spawn(move || {
            w.record_insert(ChunkSlot(1), CommitSeq::from_wire(5));
        });
        let reader = thread::spawn(move || {
            assert!(!r.visible(ChunkSlot(1), CommitSeq::from_wire(4)));
            let vis5 = r.visible(ChunkSlot(1), CommitSeq::from_wire(5));
            if vis5 {
                assert_eq!(r.ins(ChunkSlot(1)), Some(CommitSeq::from_wire(5)));
            }
        });

        writer.join().unwrap();
        reader.join().unwrap();
        assert!(tbl.visible(ChunkSlot(1), CommitSeq::from_wire(5)));
        assert!(!tbl.visible(ChunkSlot(1), CommitSeq::from_wire(4)));
    });
}

/// Snapshot-Isolation (`INV-COMMIT-2`): Ein nebenläufiges `record_retire` bei `seq=10`
/// darf den Slot am älteren Snapshot `seq=5` niemals unsichtbar machen.
#[test]
fn loom_vis_table_concurrent_retire_preserves_older_snapshot() {
    run_model(|| {
        let tbl = Arc::new(VisTable::new());
        tbl.record_insert(ChunkSlot(2), CommitSeq::from_wire(2));

        let w = Arc::clone(&tbl);
        let r = Arc::clone(&tbl);

        let writer = thread::spawn(move || {
            w.record_retire(ChunkSlot(2), CommitSeq::from_wire(10));
        });
        let reader = thread::spawn(move || {
            assert!(r.visible(ChunkSlot(2), CommitSeq::from_wire(5)));
            let vis_after = r.visible(ChunkSlot(2), CommitSeq::from_wire(10));
            let vis_way_after = r.visible(ChunkSlot(2), CommitSeq::from_wire(15));
            if !vis_after {
                assert!(!vis_way_after);
            }
        });

        writer.join().unwrap();
        reader.join().unwrap();
        assert!(tbl.visible(ChunkSlot(2), CommitSeq::from_wire(9)));
        assert!(!tbl.visible(ChunkSlot(2), CommitSeq::from_wire(10)));
        assert!(tbl.is_retired(ChunkSlot(2)));
    });
}

/// Overflow-Seitenpfad (`slot >= PAGE_SIZE * INLINE_PAGES`, unter Loom `slot = 9`)
/// bleibt unter parallelem Schreiben und Lesen konsistent.
#[test]
fn loom_vis_table_overflow_page_concurrent_access() {
    run_model(|| {
        let tbl = Arc::new(VisTable::new());
        let w = Arc::clone(&tbl);
        let r = Arc::clone(&tbl);

        let writer = thread::spawn(move || {
            w.record_insert(ChunkSlot(9), CommitSeq::from_wire(7));
        });
        let reader = thread::spawn(move || {
            assert!(!r.visible(ChunkSlot(9), CommitSeq::from_wire(6)));
            if r.visible(ChunkSlot(9), CommitSeq::from_wire(7)) {
                assert_eq!(r.ins(ChunkSlot(9)), Some(CommitSeq::from_wire(7)));
            }
        });

        writer.join().unwrap();
        reader.join().unwrap();
        assert!(tbl.visible(ChunkSlot(9), CommitSeq::from_wire(7)));
    });
}
