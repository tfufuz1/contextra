//! Loom-Modelle gegen den **echten** Erasure-Gate des Stores (WP-S14, INV-V1).
//!
//! Treibt `contextra_store::loom_api::GateModel`, das den produktiven `StoreGate` kapselt.
//! Ausfuehren:
//!   RUSTFLAGS="--cfg contextra_loom" CARGO_TARGET_DIR=target/loom \
//!     cargo test -p contextra-store --release --test loom_gate

#![cfg(contextra_loom)]

use contextra_ports::gate::GateDecision;
use contextra_store::loom_api::GateModel;
use loom::sync::atomic::{AtomicBool, Ordering};
use loom::sync::Arc;
use loom::thread;

fn builder() -> loom::model::Builder {
    let mut b = loom::model::Builder::new();
    b.preemption_bound = Some(2);
    b
}

/// M4 (Sichtbarkeit): Ein Restricted-Auftrag, der vor dem Publish-Flag installiert wurde,
/// muss jedem Leser sichtbar sein, der das Flag per Acquire sieht.
#[test]
fn loom_gate_published_restriction_is_visible_to_later_readers() {
    builder().check(|| {
        let gate = Arc::new(GateModel::new());
        let published = Arc::new(AtomicBool::new(false));

        let writer_gate = Arc::clone(&gate);
        let writer_flag = Arc::clone(&published);
        let writer = thread::spawn(move || {
            writer_gate.install_restricted(1, b"t:1:");
            writer_flag.store(true, Ordering::Release);
        });

        let reader_gate = Arc::clone(&gate);
        let reader_flag = Arc::clone(&published);
        let reader = thread::spawn(move || {
            if reader_flag.load(Ordering::Acquire) {
                assert_eq!(
                    reader_gate.check(b"t:1:a"),
                    GateDecision::Restricted,
                    "published restriction must be visible to every later reader"
                );
                assert!(reader_gate.is_active());
            }
        });

        writer.join().unwrap();
        reader.join().unwrap();
    });
}

/// Fail-Closed darf nie durch eine nebenlaeufige Snapshot-Installation verloren gehen.
/// Leser nutzen `is_active()` als Schnellpfad; liefert es `false`, ueberspringen sie die
/// Gate-Filterung (read, scan, write, commit, compaction, recovery).
#[test]
fn loom_gate_fail_closed_stays_active_under_concurrent_install() {
    builder().check(|| {
        let gate = Arc::new(GateModel::new());

        let fc_gate = Arc::clone(&gate);
        let fail_closed = thread::spawn(move || fc_gate.set_fail_closed());

        let install_gate = Arc::clone(&gate);
        let installer = thread::spawn(move || {
            install_gate.install_empty();
        });

        fail_closed.join().unwrap();
        installer.join().unwrap();

        assert!(gate.is_fail_closed());
        assert!(
            gate.is_active(),
            "fail-closed gate reported inactive: readers would skip gating"
        );
        assert_eq!(gate.check(b"t:1:a"), GateDecision::Restricted);
    });
}
