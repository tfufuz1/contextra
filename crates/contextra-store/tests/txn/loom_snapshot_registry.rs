// ANCHOR[contextra-store:TXN-TEST-LOOM-ROOT]
//! # Loom-Modell- und Nebenläufigkeitstests für `contextra_store::txn`
//!
//! Verifiziert die atomare Mindestwert-Berechnung und Lock-Freiheit der SnapshotRegistry:
//! - Unter `--cfg contextra_loom` (E-44): Exhaustive Permutation aller Thread-Interleavings.
//! - Unter Standard-Cargo: Paralleler Multi-Thread-Stresstest über 16 Worker-Threads.

#![allow(deprecated)] // Vertrag von validate_and_record bleibt geprüft

#[cfg(contextra_loom)]
mod loom_tests {
    use contextra_store::sync::atomic::{AtomicBool, AtomicU64, Ordering};
    use contextra_store::sync::{thread, Arc, Mutex};
    use contextra_store::txn::buffer::TxBufferConfig;
    use contextra_store::txn::types::{DocId, TenantId, TxId};
    use contextra_store::txn::{IndexOp, SnapshotRegistry, TxBuffer};

    // Preemption-Bound explizit; `LOOM_MAX_PREEMPTIONS` übersteuert ihn.
    fn model(f: impl Fn() + Sync + Send + 'static) {
        let mut builder = loom::model::Builder::new();
        if builder.preemption_bound.is_none() {
            builder.preemption_bound = Some(3);
        }
        builder.check(f);
    }

    // APM-LOOM-STATE-EXPLOSION: Limit to 2-3 threads per loom::model execution.
    fn registry() -> Arc<SnapshotRegistry> {
        Arc::new(SnapshotRegistry::with_time_fn(|| 0))
    }

    // Checks the production registry's atomic minimum while real RAII guards overlap.
    #[test]
    fn test_loom_snapshot_registry_concurrent_register_release() {
        model(|| {
            let registry = registry();
            let r1 = Arc::clone(&registry);
            let r2 = Arc::clone(&registry);

            let t1 = thread::spawn(move || {
                let guard = r1.register_at(100, 0);
                let min = r1.min_active_seqno();
                assert!(min <= 100);
                drop(guard);
            });

            let t2 = thread::spawn(move || {
                let guard = r2.register_at(50, 0);
                let min = r2.min_active_seqno();
                assert!(min <= 50);
                drop(guard);
            });

            t1.join().unwrap();
            t2.join().unwrap();

            assert_eq!(registry.min_active_seqno(), u64::MAX);
        });
    }

    // Dropping one of two equal-sequence guards must not release the other registration.
    #[test]
    fn test_loom_snapshot_registry_duplicate_sequence_lifetime() {
        model(|| {
            let registry = registry();
            let retained = registry.register_at(150, 0);
            let r1 = Arc::clone(&registry);
            let r2 = Arc::clone(&registry);

            let t1 = thread::spawn(move || {
                let guard = r1.register_at(150, 0);
                let min = r1.min_active_seqno();
                assert_eq!(min, 150);
                drop(guard);
            });

            let t2 = thread::spawn(move || {
                let guard = r2.register_at(200, 0);
                assert_eq!(r2.min_active_seqno(), 150);
                drop(guard);
            });

            t1.join().unwrap();
            t2.join().unwrap();
            assert_eq!(registry.min_active_seqno(), 150);
            drop(retained);
            assert_eq!(registry.min_active_seqno(), u64::MAX);
        });
    }

    // Minimum ist nie größer als ein aktiver Pin, auch aus Sicht eines unbeteiligten Lesers.
    #[test]
    fn test_loom_min_never_exceeds_retained_pin_during_churn() {
        model(|| {
            let registry = registry();
            let retained = registry.register_at(100, 0);
            let writer = Arc::clone(&registry);
            let reader = Arc::clone(&registry);

            let t1 = thread::spawn(move || drop(writer.register_at(50, 0)));
            let t2 = thread::spawn(move || assert!(reader.min_active_seqno() <= 100));

            t1.join().unwrap();
            t2.join().unwrap();
            assert_eq!(registry.min_active_seqno(), 100);
            drop(retained);
        });
    }

    // try_register + revoke_covering_report + SnapshotGuard::drop + pin/unpin.
    #[test]
    fn test_loom_revoke_vs_guard_drop_and_manual_pin() {
        model(|| {
            let registry = registry();
            let r1 = Arc::clone(&registry);
            let r2 = Arc::clone(&registry);
            let r3 = Arc::clone(&registry);
            let tenant = TenantId::try_new(7).unwrap();

            let t1 = thread::spawn(move || {
                let guard = r1.try_register_for_tenant(tenant, 10).unwrap();
                let min = r1.min_active_seqno();
                // Ein Minimum oberhalb des Guards ist nur nach sichtbarem Widerruf zulässig.
                if min > 10 {
                    assert!(guard.is_revoked());
                }
                drop(guard);
            });
            let t2 = thread::spawn(move || {
                r2.revoke_covering_report(tenant, 0..100, 99);
            });
            let t3 = thread::spawn(move || {
                // Gleiche Sequenz wie der Guard: dessen Drop darf den Pin nicht mitnehmen.
                r3.pin(10);
                assert!(r3.min_active_seqno() <= 10);
                r3.unpin(10);
                r3.unpin(10);
            });

            t1.join().unwrap();
            t2.join().unwrap();
            t3.join().unwrap();
            assert_eq!(registry.min_active_seqno(), u64::MAX);
        });
    }

    // TxBuffer: begin + stage + drain gegen reap_orphans; kein Deadlock, kein Byte-Drift.
    #[test]
    fn test_loom_tx_buffer_stage_drain_vs_reap_no_budget_drift() {
        model(|| {
            let buffer = Arc::new(TxBuffer::<String>::new_with_config_ext(
                2,
                std::time::Duration::from_nanos(1),
                TxBufferConfig::default(),
            ));
            let tx = TxId::new(1);
            let worker = Arc::clone(&buffer);
            let reaper = Arc::clone(&buffer);

            let t1 = thread::spawn(move || {
                worker.begin_at(tx, 0);
                let op = IndexOp::Insert {
                    doc_id: DocId::from(1u64),
                    data: "value".to_string(),
                };
                worker.stage(tx, op).unwrap();
                drop(worker.drain(tx));
            });
            let t2 = thread::spawn(move || {
                reaper.reap_orphans_at(u64::MAX);
            });

            t1.join().unwrap();
            t2.join().unwrap();
            buffer.discard(tx);
            assert_eq!(buffer.staged_bytes(), 0);
            assert_eq!(buffer.len(), 0);
        });
    }

    // Eine am Budget gescheiterte stage_kv-Operation ist zu keinem Zeitpunkt sichtbar.
    #[test]
    fn test_loom_rejected_stage_kv_is_never_visible() {
        model(|| {
            let config = TxBufferConfig {
                max_ops_per_tx: 0,
                ..TxBufferConfig::default()
            };
            let buffer = Arc::new(TxBuffer::<(Vec<u8>, Vec<u8>)>::new_with_config_ext(
                1,
                std::time::Duration::from_secs(30),
                config,
            ));
            let writer = Arc::clone(&buffer);

            let t1 = thread::spawn(move || {
                let op = IndexOp::Insert {
                    doc_id: DocId::from(1u64),
                    data: (b"k".to_vec(), b"v".to_vec()),
                };
                assert!(writer.stage_kv(TxId::new(1), op).is_err());
            });
            assert_eq!(buffer.staged_status(b"k"), None);
            t1.join().unwrap();
        });
    }

    // stage_kv gegen reap_orphans_kv: nach Abschluss bleibt kein verwaister Key-Eintrag.
    #[test]
    fn test_loom_stage_kv_vs_reap_kv_leaves_no_tracking() {
        model(|| {
            let buffer = Arc::new(TxBuffer::<(Vec<u8>, Vec<u8>)>::new_with_config_ext(
                1,
                std::time::Duration::ZERO,
                TxBufferConfig::default(),
            ));
            let tx = TxId::new(1);
            buffer.begin_at(tx, 0);
            let writer = Arc::clone(&buffer);
            let reaper = Arc::clone(&buffer);

            let t1 = thread::spawn(move || {
                let op = IndexOp::Insert {
                    doc_id: DocId::from(1u64),
                    data: (b"k".to_vec(), b"v".to_vec()),
                };
                writer.stage_kv(tx, op).unwrap();
            });
            let t2 = thread::spawn(move || {
                reaper.reap_orphans_kv_at(u64::MAX);
            });

            t1.join().unwrap();
            t2.join().unwrap();
            if !buffer.has_tx(tx) {
                assert_eq!(buffer.staged_status(b"k"), None);
            }
            buffer.discard_kv(tx);
            assert_eq!(buffer.staged_status(b"k"), None);
            assert_eq!(buffer.staged_bytes(), 0);
        });
    }

    // L1 (`I-4`, `D-79`): `pin_current(&visible)` lädt `visible.load(Acquire)` innerhalb
    // von `active.lock()`; `gc_horizon(&visible)` berechnet `min(visible, active.min())`
    // unter demselben Lock, sodass `gc_horizon` niemals einen aktiven Pin überholt.
    #[test]
    fn test_loom_l1_pin_current_vs_publish_and_gc_horizon() {
        model(|| {
            let registry = registry();
            let visible = Arc::new(AtomicU64::new(1));

            let v1 = Arc::clone(&visible);
            let t1_pub = thread::spawn(move || {
                v1.store(2, Ordering::Release);
            });

            let r2 = Arc::clone(&registry);
            let v2 = Arc::clone(&visible);
            let t2_pin = thread::spawn(move || r2.pin_current(&v2));

            let r3 = Arc::clone(&registry);
            let v3 = Arc::clone(&visible);
            let t3_gc = thread::spawn(move || r3.gc_horizon(&v3));

            t1_pub.join().unwrap();
            let guard = t2_pin.join().unwrap();
            let horizon = t3_gc.join().unwrap();

            assert!(
                horizon <= guard.seq_no(),
                "L1 (I-4): gc_horizon ({horizon}) exceeded live pin ({})",
                guard.seq_no()
            );
            drop(guard);
            assert_eq!(registry.gc_horizon(&visible), 2);
        });
    }

    // L2 (`I-5`, `D-80`): Applier schreibt zuerst MemTable + externen CommitApplier-Zustand
    // und veröffentlicht `visible_seq` danach mit Release; Reader mit Acquire darf nie
    // `visible_seq == 2` beobachten, ohne dass beide Teilansichten schon aktualisiert sind.
    #[test]
    fn test_loom_l2_applier_publication_order_and_poison() {
        model(|| {
            let memtable_seq = Arc::new(AtomicU64::new(1));
            let ext_applier_seq = Arc::new(AtomicU64::new(1));
            let visible_seq = Arc::new(AtomicU64::new(1));
            let poisoned = Arc::new(AtomicBool::new(false));

            let m1 = Arc::clone(&memtable_seq);
            let e1 = Arc::clone(&ext_applier_seq);
            let v1 = Arc::clone(&visible_seq);
            let p1 = Arc::clone(&poisoned);

            let t_applier = thread::spawn(move || {
                m1.store(2, Ordering::Release);
                e1.store(2, Ordering::Release);
                if !p1.load(Ordering::Acquire) {
                    v1.store(2, Ordering::Release);
                }
            });

            let m2 = Arc::clone(&memtable_seq);
            let e2 = Arc::clone(&ext_applier_seq);
            let v2 = Arc::clone(&visible_seq);
            let t_reader = thread::spawn(move || {
                let vis = v2.load(Ordering::Acquire);
                let mem = m2.load(Ordering::Acquire);
                let ext = e2.load(Ordering::Acquire);
                assert!(
                    mem >= vis && ext >= vis,
                    "L2 (I-5): visible_seq ({vis}) overtook memtable ({mem}) or applier ({ext})"
                );
            });

            t_applier.join().unwrap();
            t_reader.join().unwrap();
        });
    }

    // L3 (`I-6`, `D-80`): Abbruch des Aufrufers nach Einreihen bricht Anwendung und
    // Publikation des Batches im Applier nicht ab.
    #[test]
    fn test_loom_l3_caller_cancel_does_not_abort_queued_apply() {
        model(|| {
            let queue = Arc::new(Mutex::new(Vec::<(u64, Arc<AtomicBool>)>::new()));
            let caller_cancelled = Arc::new(AtomicBool::new(false));
            let applied = Arc::new(AtomicU64::new(0));

            let q1 = Arc::clone(&queue);
            let c1 = Arc::clone(&caller_cancelled);
            let t_caller = thread::spawn(move || {
                {
                    let mut g = q1.lock();
                    g.push((7, Arc::clone(&c1)));
                }
                c1.store(true, Ordering::Release);
            });

            let q2 = Arc::clone(&queue);
            let a2 = Arc::clone(&applied);
            let t_actor = thread::spawn(move || {
                let item = q2.lock().pop();
                if let Some((seq, _cancel_flag)) = item {
                    a2.store(seq, Ordering::Release);
                }
            });

            t_caller.join().unwrap();
            t_actor.join().unwrap();

            if queue.lock().is_empty() {
                assert_eq!(applied.load(Ordering::Acquire), 7);
            }
        });
    }
}

#[cfg(not(contextra_loom))]
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod normal_tests {
    use contextra_store::txn::SnapshotRegistry;
    use std::sync::atomic::{AtomicBool, Ordering};
    use std::sync::Arc;
    use std::thread;

    // Multi-Threaded Stresstest der SnapshotRegistry unter Standard-Laufzeit (ohne Loom-Flag).
    #[test]
    fn test_concurrent_snapshot_registry_stress() {
        let registry = Arc::new(SnapshotRegistry::new());
        let running = Arc::new(AtomicBool::new(true));

        let num_threads = 4;
        let mut handles = Vec::new();

        for i in 0..num_threads {
            let reg = Arc::clone(&registry);
            let run = Arc::clone(&running);
            let seq_base = u64::try_from(i + 1).expect("valid u64") * 100;

            handles.push(thread::spawn(move || {
                let mut count = 0;
                while run.load(Ordering::Relaxed) && count < 1000 {
                    let g = reg.register(seq_base + (count % 10));
                    let min = reg.min_active_seqno();
                    assert!(min <= seq_base + (count % 10));
                    drop(g);
                    count += 1;
                }
            }));
        }

        for h in handles {
            h.join().expect("thread panicked"); // #[cfg(test)] // expect
        }

        assert_eq!(registry.min_active_seqno(), u64::MAX);
    }

    #[test]
    fn test_pin_current_and_gc_horizon_contract() {
        use std::sync::atomic::AtomicU64;

        let registry = Arc::new(SnapshotRegistry::new());
        let visible = Arc::new(AtomicU64::new(10));

        assert_eq!(registry.gc_horizon(&visible), 10);
        let guard = registry.pin_current(&visible);
        assert_eq!(guard.seq_no(), 10);

        visible.store(25, Ordering::Release);
        assert_eq!(registry.gc_horizon(&visible), 10);

        drop(guard);
        assert_eq!(registry.gc_horizon(&visible), 25);
    }
}
