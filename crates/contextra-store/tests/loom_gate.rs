//! Loom-Modelle gegen den **echten** Erasure-Gate des Stores (WP-S14, INV-V1).
//!
//! Treibt `contextra_store::loom_api::GateModel`, das den produktiven `StoreGate` kapselt.
//! Ausfuehren:
//!   RUSTFLAGS="--cfg contextra_loom" CARGO_TARGET_DIR=target/loom \
//!     cargo test -p contextra-store --release --test loom_gate

#![cfg(contextra_loom)]

use contextra_ports::gate::{DiscardRule, GateDecision};
use contextra_store::loom_api::{
    DocHoldState, EraseHoldDecision, GateModel, HoldCoordError, HoldRaceModel,
};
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

/// P1/P2 Loom-Modell: Merge (Staging -> Rename unter `flush_mutex`), Flush mit Sweep und
/// Pending-Drain laufen nebenläufig; nach Abschluss existiert jede Manifest-Datei in `data_dir`.
#[test]
fn loom_merge_flush_sweep_and_pending_drain_preserve_manifest_files() {
    use loom::sync::Mutex;
    use std::collections::BTreeSet;

    #[derive(Default)]
    struct FsModel {
        staging: BTreeSet<u8>,
        data_dir: BTreeSet<u8>,
        manifest: BTreeSet<u8>,
        pending_delete: BTreeSet<u8>,
    }

    builder().check(|| {
        let flush_mutex = Arc::new(Mutex::new(()));
        let fs = Arc::new(Mutex::new({
            let mut m = FsModel::default();
            // Ausgangssegmente 1 und 2 sind im Manifest und in `data_dir`.
            m.data_dir.insert(1);
            m.data_dir.insert(2);
            m.manifest.insert(1);
            m.manifest.insert(2);
            m
        }));

        // Akteur 1: Merge schreibt nach `staging` ohne Lock, publiziert dann unter `flush_mutex`.
        let m_lock = Arc::clone(&flush_mutex);
        let m_fs = Arc::clone(&fs);
        let merge_t = thread::spawn(move || {
            let staged_id = 3u8;
            {
                let mut g = m_fs.lock().unwrap();
                g.staging.insert(staged_id);
            }
            let _fl = m_lock.lock().unwrap();
            let mut g = m_fs.lock().unwrap();
            let intact = g.manifest.contains(&1) && g.manifest.contains(&2);
            if intact {
                g.staging.remove(&staged_id);
                // Eindeutige Namenswahl (P2): nicht in manifest, data_dir oder pending_delete.
                let mut final_id = staged_id;
                while g.manifest.contains(&final_id)
                    || g.data_dir.contains(&final_id)
                    || g.pending_delete.contains(&final_id)
                {
                    final_id += 1;
                }
                g.data_dir.insert(final_id);
                g.manifest.remove(&1);
                g.manifest.remove(&2);
                g.manifest.insert(final_id);
                g.pending_delete.insert(1);
                g.pending_delete.insert(2);
            } else {
                g.staging.remove(&staged_id);
            }
        });

        // Akteur 2: Flush mit Sweep unter `flush_mutex`.
        let f_lock = Arc::clone(&flush_mutex);
        let f_fs = Arc::clone(&fs);
        let flush_t = thread::spawn(move || {
            let _fl = f_lock.lock().unwrap();
            let mut g = f_fs.lock().unwrap();
            let mut flush_id = 10u8;
            while g.manifest.contains(&flush_id)
                || g.data_dir.contains(&flush_id)
                || g.pending_delete.contains(&flush_id)
            {
                flush_id += 1;
            }
            g.data_dir.insert(flush_id);
            g.manifest.insert(flush_id);
            let stale: Vec<u8> = g
                .data_dir
                .iter()
                .copied()
                .filter(|id| !g.manifest.contains(id))
                .collect();
            for id in stale {
                g.pending_delete.insert(id);
            }
        });

        // Akteur 3: Pending-Drain (überspringt nie referenzierte Dateien).
        let d_fs = Arc::clone(&fs);
        let drain_t = thread::spawn(move || {
            let mut g = d_fs.lock().unwrap();
            let pending: Vec<u8> = g.pending_delete.iter().copied().collect();
            for id in pending {
                g.pending_delete.remove(&id);
                if !g.manifest.contains(&id) {
                    g.data_dir.remove(&id);
                }
            }
        });

        merge_t.join().unwrap();
        flush_t.join().unwrap();
        drain_t.join().unwrap();

        let g = fs.lock().unwrap();
        for id in &g.manifest {
            assert!(
                g.data_dir.contains(id),
                "Manifest-Segment {id} fehlt in data_dir"
            );
        }
    });
}

/// AP4-Loom-Gate 1: `set_hold` vs. `erase` + Leser auf dem echten `HoldCoordinator` + `StoreGate`.
///
/// Invarianten:
/// - Niemals `hold_confirmed && erase_purged`.
/// - Bei `hold_confirmed && erase_finished` immer `DocHoldState::Restricted`,
///   `GateDecision::Restricted` und `DiscardRule::Keep`.
#[test]
fn loom_set_hold_vs_erase_never_purges_confirmed_hold() {
    builder().check(|| {
        let model = Arc::new(HoldRaceModel::new());
        let hold_confirmed = Arc::new(AtomicBool::new(false));
        let erase_purged = Arc::new(AtomicBool::new(false));
        let erase_restricted = Arc::new(AtomicBool::new(false));
        let erase_finished = Arc::new(AtomicBool::new(false));
        let doc_key = b"t:1:doc:42";

        // Thread 1: `set_hold` (begin_hold -> commit_hold).
        let h_model = Arc::clone(&model);
        let h_confirmed = Arc::clone(&hold_confirmed);
        let hold_t = thread::spawn(move || match h_model.begin_hold(doc_key, "hold-1") {
            Ok(token) => {
                h_model.commit_hold(doc_key, token).unwrap();
                h_confirmed.store(true, Ordering::Release);
            }
            Err(HoldCoordError::AlreadyErasing) => {}
            Err(other) => panic!("unerwarteter begin_hold-Fehler: {other:?}"),
        });

        // Thread 2: `erase` (gate_and_decide_erase mit Warten bei HoldRekeying).
        let e_model = Arc::clone(&model);
        let e_purged = Arc::clone(&erase_purged);
        let e_restricted = Arc::clone(&erase_restricted);
        let e_finished = Arc::clone(&erase_finished);
        let erase_t = thread::spawn(move || loop {
            match e_model.gate_and_decide_erase(doc_key, 1) {
                EraseHoldDecision::RetryAfterHold => {
                    e_model.wait_while_rekeying(doc_key);
                }
                EraseHoldDecision::ProceedToPurge => {
                    e_model.finish_purge(doc_key, 1).unwrap();
                    e_purged.store(true, Ordering::Release);
                    e_finished.store(true, Ordering::Release);
                    break;
                }
                EraseHoldDecision::Restricted { hold_ids } => {
                    assert!(hold_ids.contains("hold-1"));
                    e_restricted.store(true, Ordering::Release);
                    e_finished.store(true, Ordering::Release);
                    break;
                }
                EraseHoldDecision::AlreadyPurged => {
                    panic!("unerwartetes AlreadyPurged");
                }
            }
        });

        // Thread 3: Leser auf `StoreGate`.
        let r_model = Arc::clone(&model);
        let r_confirmed = Arc::clone(&hold_confirmed);
        let r_finished = Arc::clone(&erase_finished);
        let reader_t = thread::spawn(move || {
            if r_confirmed.load(Ordering::Acquire) && r_finished.load(Ordering::Acquire) {
                assert_eq!(r_model.gate_check(doc_key), GateDecision::Restricted);
                assert_eq!(r_model.gate_discard_rule(doc_key, 1), DiscardRule::Keep);
            } else {
                let dec = r_model.gate_check(doc_key);
                let rule = r_model.gate_discard_rule(doc_key, 1);
                if dec == GateDecision::Restricted {
                    assert_eq!(rule, DiscardRule::Keep);
                }
            }
        });

        hold_t.join().unwrap();
        erase_t.join().unwrap();
        reader_t.join().unwrap();

        let confirmed = hold_confirmed.load(Ordering::Acquire);
        let purged = erase_purged.load(Ordering::Acquire);
        let restricted = erase_restricted.load(Ordering::Acquire);
        let finished = erase_finished.load(Ordering::Acquire);
        assert!(finished, "erase muss immer abschliessen");
        assert!(
            !(confirmed && purged),
            "bestaetigter Legal Hold darf niemals physisch bereinigt werden"
        );
        if confirmed {
            assert!(restricted, "bestaetigter Hold muss Restricted erzwingen");
            assert!(matches!(
                model.doc_state(doc_key),
                DocHoldState::Restricted { .. }
            ));
            assert_eq!(model.gate_check(doc_key), GateDecision::Restricted);
            assert_eq!(model.gate_discard_rule(doc_key, 1), DiscardRule::Keep);
        } else {
            assert!(purged, "abgelehnter Hold muss Purge erlauben");
            assert_eq!(model.doc_state(doc_key), DocHoldState::Purged);
            assert_eq!(model.gate_check(doc_key), GateDecision::Erased);
            assert_eq!(model.gate_discard_rule(doc_key, 1), DiscardRule::MayDrop);
        }
    });
}

/// AP4-Loom-Gate 2: Abbruch/Crash während `begin_hold` (`abort_hold`) gegen paralleles `erase`.
///
/// Invarianten:
/// - Kein Deadlock (wartendes `erase` wird geweckt).
/// - Kein falsches `Restricted`: `erase` schliesst konsistent mit `Purged` ab.
#[test]
fn loom_abort_hold_crash_lets_erase_stay_consistent() {
    builder().check(|| {
        let model = Arc::new(HoldRaceModel::new());
        let erase_purged = Arc::new(AtomicBool::new(false));
        let doc_key = b"t:1:doc:abort";

        // Thread 1: `begin_hold` -> `abort_hold` (simuliert Rekey-Fehler/Rollback).
        let h_model = Arc::clone(&model);
        let hold_t = thread::spawn(move || match h_model.begin_hold(doc_key, "hold-abort") {
            Ok(token) => {
                h_model.abort_hold(doc_key, token).unwrap();
            }
            Err(HoldCoordError::AlreadyErasing) => {}
            Err(other) => panic!("unerwarteter begin_hold-Fehler: {other:?}"),
        });

        // Thread 2: `erase` wartet bei HoldRekeying und bereinigt konsistent nach dem Abort.
        let e_model = Arc::clone(&model);
        let e_purged = Arc::clone(&erase_purged);
        let erase_t = thread::spawn(move || loop {
            match e_model.gate_and_decide_erase(doc_key, 2) {
                EraseHoldDecision::RetryAfterHold => {
                    e_model.wait_while_rekeying(doc_key);
                }
                EraseHoldDecision::ProceedToPurge => {
                    e_model.finish_purge(doc_key, 2).unwrap();
                    e_purged.store(true, Ordering::Release);
                    break;
                }
                EraseHoldDecision::Restricted { hold_ids } => {
                    panic!("abgebrochener Hold darf kein Restricted erzeugen: {hold_ids:?}");
                }
                EraseHoldDecision::AlreadyPurged => {
                    panic!("unerwartetes AlreadyPurged");
                }
            }
        });

        hold_t.join().unwrap();
        erase_t.join().unwrap();

        assert!(erase_purged.load(Ordering::Acquire));
        assert_eq!(model.doc_state(doc_key), DocHoldState::Purged);
        assert_eq!(model.gate_check(doc_key), GateDecision::Erased);
        assert_eq!(model.gate_discard_rule(doc_key, 2), DiscardRule::MayDrop);
    });
}
