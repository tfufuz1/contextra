//! Loom-Nebenläufigkeitstests für `ViewSlot` und `acquire_consistent_snapshot_with` (`INV-CUTOVER-1`).
//!
//! Prüft die produktiven Snapshot- und Cutover-Typen unter allen Thread-Verschränkungen
//! (`RUSTFLAGS="--cfg contextra_engine_loom"`).

#![cfg(contextra_engine_loom)]
#![allow(clippy::unwrap_used, clippy::expect_used)]

use std::sync::Arc as StdArc;

use contextra_engine::loom_cutover::{
    acquire_consistent_snapshot_with, CollectionView, SnapshotPin, ViewSlotCell,
    MAX_CUTOVER_RETRIES,
};
use contextra_types::{CatalogColId, ChunkSlot, CommitSeq, GenerationId, TenantId};
use loom::sync::atomic::{AtomicU64, Ordering};
use loom::sync::Arc;
use loom::thread;

#[derive(Clone, Copy)]
struct LoomPin(CommitSeq);

impl SnapshotPin for LoomPin {
    fn commit_seq(&self) -> CommitSeq {
        self.0
    }
}

fn run_model(f: impl Fn() + Sync + Send + 'static) {
    let mut b = loom::model::Builder::new();
    if b.preemption_bound.is_none() {
        b.preemption_bound = Some(2);
    }
    b.check(f);
}

/// Ein einzelner Cutover zwischen Pin und Sicht erzeugt 0 Retries, 0 leere Scopes
/// und 0 Sequenzsprünge; `previous` bleibt bis zum Drop des `PrevPinGuard` erhalten.
#[test]
fn loom_single_cutover_zero_retries_and_no_empty_scope() {
    run_model(|| {
        let head_seq = Arc::new(AtomicU64::new(1));
        let v0 = StdArc::new(CollectionView::new(
            TenantId::SYSTEM,
            CatalogColId(1),
            GenerationId(0),
        ));
        v0.vis.record_insert(ChunkSlot(0), CommitSeq::from_wire(1));

        let slot = Arc::new(ViewSlotCell::new(StdArc::clone(&v0)));
        let w_slot = Arc::clone(&slot);
        let w_seq = Arc::clone(&head_seq);

        let writer = thread::spawn(move || {
            let v1 = StdArc::new(CollectionView::with_cutover_seq(
                TenantId::SYSTEM,
                CatalogColId(1),
                GenerationId(1),
                CommitSeq::from_wire(2),
            ));
            v1.vis.record_insert(ChunkSlot(0), CommitSeq::from_wire(2));
            w_slot.publish_cutover(v1);
            w_seq.store(2, Ordering::Release);
        });

        let r_slot = Arc::clone(&slot);
        let r_seq = Arc::clone(&head_seq);
        let reader = thread::spawn(move || {
            let (snap, retries) = acquire_consistent_snapshot_with(
                &r_slot,
                || Ok(LoomPin(CommitSeq::from_wire(r_seq.load(Ordering::Acquire)))),
                MAX_CUTOVER_RETRIES,
            )
            .unwrap();
            assert_eq!(retries, 0, "1 Cutover darf keinen Retry auslösen");
            assert!(snap.pin.commit_seq() >= snap.view.cutover_seq());
            assert!(snap.view.vis.visible(ChunkSlot(0), snap.pin.commit_seq()));
            let used_previous = snap.used_previous();
            if used_previous {
                assert!(r_slot.has_previous());
            }
            drop(snap);
            if used_previous {
                assert!(
                    !r_slot.has_previous(),
                    "previous muss nach Drop des letzten PrevPinGuard freigegeben sein"
                );
            }
        });

        writer.join().unwrap();
        reader.join().unwrap();
    });
}

/// Zwei überlappende Cutover zwischen Pin und Sicht: entweder deterministischer Retry
/// mit konsistentem Scope oder `previous`-Nutzung, niemals ein leerer Scope oder Sequenzsprung.
#[test]
fn loom_two_overlapping_cutovers_no_empty_scope() {
    run_model(|| {
        let head_seq = Arc::new(AtomicU64::new(1));
        let v0 = StdArc::new(CollectionView::new(
            TenantId::SYSTEM,
            CatalogColId(1),
            GenerationId(0),
        ));
        v0.vis.record_insert(ChunkSlot(0), CommitSeq::from_wire(1));

        let slot = Arc::new(ViewSlotCell::new(StdArc::clone(&v0)));
        let w_slot = Arc::clone(&slot);
        let w_seq = Arc::clone(&head_seq);

        let writer = thread::spawn(move || {
            let v1 = StdArc::new(CollectionView::with_cutover_seq(
                TenantId::SYSTEM,
                CatalogColId(1),
                GenerationId(1),
                CommitSeq::from_wire(2),
            ));
            v1.vis.record_insert(ChunkSlot(0), CommitSeq::from_wire(2));
            w_slot.publish_cutover(v1);
            w_seq.store(2, Ordering::Release);

            let v2 = StdArc::new(CollectionView::with_cutover_seq(
                TenantId::SYSTEM,
                CatalogColId(1),
                GenerationId(2),
                CommitSeq::from_wire(3),
            ));
            v2.vis.record_insert(ChunkSlot(0), CommitSeq::from_wire(3));
            w_slot.publish_cutover(v2);
            w_seq.store(3, Ordering::Release);
        });

        let r_slot = Arc::clone(&slot);
        let r_seq = Arc::clone(&head_seq);
        let reader = thread::spawn(move || {
            let (snap, _retries) = acquire_consistent_snapshot_with(
                &r_slot,
                || Ok(LoomPin(CommitSeq::from_wire(r_seq.load(Ordering::Acquire)))),
                MAX_CUTOVER_RETRIES,
            )
            .unwrap();
            assert!(snap.pin.commit_seq() >= snap.view.cutover_seq());
            assert!(snap.view.vis.visible(ChunkSlot(0), snap.pin.commit_seq()));
        });

        writer.join().unwrap();
        reader.join().unwrap();
    });
}

/// P09-Nachlauf (Erase-Pfad): `manifest_ops_for_erase` bezieht Pin und Generation aus
/// demselben `ConsistentSnapshot`. Auch bei gleichzeitigem Cutover von `gen=0` auf `gen=1`
/// muss die sichtbare Slot-Menge für `snap.pin.commit_seq()` zur `snap.view.gen` passen
/// — niemals alte Sequenz mit neuer Generation (Löschlücke).
#[test]
fn loom_erase_snapshot_matches_generation_and_slots() {
    run_model(|| {
        let head_seq = Arc::new(AtomicU64::new(1));
        let v0 = StdArc::new(CollectionView::new(
            TenantId::SYSTEM,
            CatalogColId(1),
            GenerationId(0),
        ));
        v0.vis.record_insert(ChunkSlot(0), CommitSeq::from_wire(1));

        let slot = Arc::new(ViewSlotCell::new(StdArc::clone(&v0)));
        let w_slot = Arc::clone(&slot);
        let w_seq = Arc::clone(&head_seq);

        let writer = thread::spawn(move || {
            let v1 = StdArc::new(CollectionView::with_cutover_seq(
                TenantId::SYSTEM,
                CatalogColId(1),
                GenerationId(1),
                CommitSeq::from_wire(2),
            ));
            // In Generation 1 ist das umgeschlüsselte Dokument ab seq=2 sichtbar.
            v1.vis.record_insert(ChunkSlot(0), CommitSeq::from_wire(2));
            w_slot.publish_cutover(v1);
            w_seq.store(2, Ordering::Release);
        });

        let r_slot = Arc::clone(&slot);
        let r_seq = Arc::clone(&head_seq);
        let eraser = thread::spawn(move || {
            let (snap, retries) = acquire_consistent_snapshot_with(
                &r_slot,
                || Ok(LoomPin(CommitSeq::from_wire(r_seq.load(Ordering::Acquire)))),
                MAX_CUTOVER_RETRIES,
            )
            .unwrap();
            assert_eq!(retries, 0, "1 Cutover darf keinen Retry auslösen");
            let pin_seq = snap.pin.commit_seq();
            let gen = snap.view.generation();
            if gen == GenerationId(0) {
                assert!(
                    snap.view.vis.visible(ChunkSlot(0), pin_seq),
                    "Erase-Snapshot auf gen=0 muss Slot 0 bei {pin_seq:?} sehen"
                );
            } else {
                assert_eq!(gen, GenerationId(1));
                assert!(
                    pin_seq >= CommitSeq::from_wire(2),
                    "Erase-Snapshot darf gen=1 nie mit alter seq={pin_seq:?} paaren"
                );
                assert!(
                    snap.view.vis.visible(ChunkSlot(0), pin_seq),
                    "Erase-Snapshot auf gen=1 muss Slot 0 bei {pin_seq:?} sehen"
                );
            }
        });

        writer.join().unwrap();
        eraser.join().unwrap();
    });
}

/// Ein gehaltener Vorgänger bleibt über einen zweiten Cutover nutzbar, auch wenn sein letzter
/// Guard gleichzeitig fällt: nie ein leerer Scope, nie eine Sicht außerhalb ihres Bereichs.
#[test]
fn loom_pinned_generation_drop_races_second_cutover() {
    run_model(|| {
        let make = |gen: u64, seq: u64| {
            let view = StdArc::new(CollectionView::with_cutover_seq(
                TenantId::SYSTEM,
                CatalogColId(1),
                GenerationId(gen),
                CommitSeq::from_wire(seq),
            ));
            view.vis
                .record_insert(ChunkSlot(0), CommitSeq::from_wire(seq));
            view
        };
        let slot = Arc::new(ViewSlotCell::new(make(0, 1)));
        slot.publish_cutover(make(1, 2));
        let held = ViewSlotCell::try_acquire(&slot, LoomPin(CommitSeq::from_wire(1)))
            .ok()
            .unwrap();

        let w_slot = Arc::clone(&slot);
        let v2 = make(2, 3);
        let writer = thread::spawn(move || w_slot.publish_cutover(v2));
        let dropper = thread::spawn(move || drop(held));
        match ViewSlotCell::try_acquire(&slot, LoomPin(CommitSeq::from_wire(1))) {
            Ok(snap) => assert!(snap.view.vis.visible(ChunkSlot(0), snap.pin.commit_seq())),
            Err(pin) => assert_eq!(pin.commit_seq(), CommitSeq::from_wire(1)),
        }
        writer.join().unwrap();
        dropper.join().unwrap();
    });
}
