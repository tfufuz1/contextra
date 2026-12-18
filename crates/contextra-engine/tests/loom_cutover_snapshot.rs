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
