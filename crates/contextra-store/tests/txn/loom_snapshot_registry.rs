// ANCHOR[contextra-store:TXN-TEST-LOOM-ROOT]
//! # Loom-Modell- und Nebenläufigkeitstests für `contextra_store::txn`
//!
//! Verifiziert die atomare Mindestwert-Berechnung und Lock-Freiheit der SnapshotRegistry:
//! - Unter `--cfg contextra_loom` (E-44): Exhaustive Permutation aller Thread-Interleavings.
//! - Unter Standard-Cargo: Paralleler Multi-Thread-Stresstest über 16 Worker-Threads.

#![allow(deprecated)] // Vertrag von validate_and_record bleibt geprüft

#[cfg(contextra_loom)]
mod loom_tests {
    use contextra_store::txn::buffer::TxBufferConfig;
    use contextra_store::txn::types::{DocId, TenantId, TxId};
    use contextra_store::txn::{
        IndexOp, ReadSet, SequenceLog, SequenceLogSsiValidator, SnapshotRegistry, SsiValidator,
        TxBuffer,
    };
    use contextra_sync::atomic::{AtomicBool, AtomicU64, Ordering};
    use contextra_sync::{thread, Arc, RwLock};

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

    // Write-Skew: von zwei überkreuz lesenden/schreibenden Transaktionen committet genau eine.
    #[test]
    fn test_loom_ssi_write_skew_exactly_one_commits() {
        model(|| {
            let ssi = SequenceLogSsiValidator::new();
            let commit =
                |ssi: SequenceLogSsiValidator, read: &'static [u8], write: &'static [u8], seq| {
                    thread::spawn(move || {
                        let mut set = ReadSet::new();
                        set.record_read(read, 10);
                        ssi.validate_and_record(TxId::new(seq), &set, [write], seq)
                            .is_ok()
                    })
                };
            let t1 = commit(ssi.clone(), b"a", b"b", 11);
            let t2 = commit(ssi.clone(), b"b", b"a", 12);

            let ok1 = t1.join().unwrap();
            let ok2 = t2.join().unwrap();
            assert!(ok1 ^ ok2, "ok1={ok1} ok2={ok2}");
        });
    }

    // Wer die Veröffentlichung gesehen hat, darf den Konflikt nicht verpassen.
    #[test]
    fn test_loom_ssi_publish_vs_validate_no_missed_conflict() {
        model(|| {
            let ssi = SequenceLogSsiValidator::new();
            let published = Arc::new(AtomicBool::new(false));
            let writer = ssi.clone();
            let flag = Arc::clone(&published);

            let t1 = thread::spawn(move || {
                writer.record_commit_keys_with_seq([(b"k".as_slice(), 11)]);
                flag.store(true, Ordering::Release);
            });
            let mut set = ReadSet::new();
            set.record_read(b"k", 10);
            let seen = published.load(Ordering::Acquire);
            let result = ssi.validate(TxId::new(1), &set);
            if seen {
                assert!(result.is_err());
            }
            t1.join().unwrap();
            assert!(ssi.validate(TxId::new(1), &set).is_err());
        });
    }

    // SequenceLog vergibt selbst keine Sequenzen; geprüft wird, dass unter dem
    // Schreiblock vergebene Nummern vollständig und aufsteigend sichtbar sind.
    #[test]
    fn test_loom_sequence_log_concurrent_records_are_gapless_and_ordered() {
        model(|| {
            let log = Arc::new(RwLock::new((0u64, SequenceLog::new())));
            let handles: Vec<_> = (1..=2u64)
                .map(|doc| {
                    let log = Arc::clone(&log);
                    thread::spawn(move || {
                        let mut guard = log.write();
                        guard.0 += 1;
                        let seq = guard.0;
                        guard.1.record_insert(DocId::from(doc), seq);
                    })
                })
                .collect();
            for handle in handles {
                handle.join().unwrap();
            }
            let guard = log.read();
            let seqs: Vec<u64> = guard.1.changes_since(0).iter().map(|c| c.seq()).collect();
            assert_eq!(seqs, vec![1, 2]);
        });
    }

    // TxBuffer: begin + stage + drain gegen reap_orphans; kein Deadlock, kein Byte-Drift.
    #[test]
    fn test_loom_tx_buffer_stage_drain_vs_reap_no_budget_drift() {
        model(|| {
            let buffer = Arc::new(TxBuffer::<String>::new_with_config(
                2,
                std::time::Duration::from_nanos(1),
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
            let buffer = Arc::new(TxBuffer::<(Vec<u8>, Vec<u8>)>::new_with_config(
                1,
                std::time::Duration::ZERO,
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

    fn read_of(key: &[u8], snapshot: u64) -> ReadSet {
        let mut set = ReadSet::new();
        set.record_read(key, snapshot);
        set
    }

    // Rücknahme einer Registrierung lässt den älteren Commit desselben Schlüssels nie verschwinden.
    #[test]
    fn test_loom_registration_drop_vs_validate_keeps_older_conflict() {
        model(|| {
            let ssi = SequenceLogSsiValidator::new();
            ssi.record_commit_keys_with_seq([(b"k".as_slice(), 7)]);
            let registration = ssi
                .validate_and_register(
                    TxId::new(1),
                    &ReadSet::new(),
                    [(bytes::Bytes::from_static(b"k"), 12)],
                )
                .unwrap();
            let reader = ssi.clone();
            let t1 = thread::spawn(move || drop(registration));
            let t2 = thread::spawn(move || {
                assert!(reader.validate(TxId::new(2), &read_of(b"k", 6)).is_err());
            });
            t1.join().unwrap();
            t2.join().unwrap();
            assert!(ssi.validate(TxId::new(3), &read_of(b"k", 6)).is_err());
            assert!(ssi.validate(TxId::new(3), &read_of(b"k", 7)).is_ok());
        });
    }

    // Ein Prune parallel zu validate_and_register darf keinen veralteten Snapshot durchlassen.
    #[test]
    fn test_loom_validate_and_register_vs_prune_is_fail_closed() {
        model(|| {
            let ssi = SequenceLogSsiValidator::new();
            ssi.record_commit_keys_with_seq([(b"k".as_slice(), 11)]);
            let committer = ssi.clone();
            let pruner = ssi.clone();
            let t1 = thread::spawn(move || {
                let result = committer.validate_and_register(
                    TxId::new(1),
                    &read_of(b"k", 10),
                    [(bytes::Bytes::from_static(b"w"), 13)],
                );
                assert!(result.is_err());
            });
            let t2 = thread::spawn(move || {
                pruner.prune_through(12);
            });
            t1.join().unwrap();
            t2.join().unwrap();
        });
    }

    // WP-1 (U-02): Nebenläufiges Coarsening bei kleinem Limit darf keinen Write-Skew durchlassen
    // und muss das Register streng unter max_tracked_keys halten.
    #[test]
    fn test_loom_coarsening_validate_and_register_no_write_skew() {
        model(|| {
            let ssi = SequenceLogSsiValidator::new_with_bounds(4);
            ssi.record_commit_keys_with_seq([(b"old_1".as_slice(), 1), (b"old_2".as_slice(), 2)]);

            let ssi_a = ssi.clone();
            let ssi_b = ssi.clone();

            let t1 = thread::spawn(move || {
                let reg = ssi_a.validate_and_register(
                    TxId::new(11),
                    &read_of(b"acc_a", 10),
                    [(bytes::Bytes::from_static(b"acc_b"), 11)],
                );
                match reg {
                    Ok(r) => {
                        r.confirm();
                        true
                    }
                    Err(_) => false,
                }
            });
            let t2 = thread::spawn(move || {
                let reg = ssi_b.validate_and_register(
                    TxId::new(12),
                    &read_of(b"acc_b", 10),
                    [(bytes::Bytes::from_static(b"acc_a"), 12)],
                );
                match reg {
                    Ok(r) => {
                        r.confirm();
                        true
                    }
                    Err(_) => false,
                }
            });

            let ok1 = t1.join().unwrap();
            let ok2 = t2.join().unwrap();
            assert!(
                ok1 ^ ok2,
                "Write-Skew oder Doppelabbruch: ok1={ok1} ok2={ok2}"
            );
            assert!(
                ssi.tracked_commit_keys() < 4,
                "Register über Grenze: {}",
                ssi.tracked_commit_keys()
            );
        });
    }

    // WP-1 (U-02): Coarsening älterer Einträge während validate_and_register + Abbruch ohne confirm()
    // darf ältere Konflikte nicht verlieren und vergisst die abgebrochene Registrierung.
    #[test]
    fn test_loom_coarsening_unconfirmed_drop_keeps_older_conflict() {
        model(|| {
            let ssi = SequenceLogSsiValidator::new_with_bounds(4);
            ssi.record_commit_keys_with_seq([(b"k_old".as_slice(), 2), (b"k_mid".as_slice(), 3)]);
            let reg = ssi
                .validate_and_register(
                    TxId::new(10),
                    &ReadSet::new(),
                    [(bytes::Bytes::from_static(b"k_new"), 10)],
                )
                .unwrap();

            let reader = ssi.clone();
            let t1 = thread::spawn(move || drop(reg));
            let t2 = thread::spawn(move || {
                assert!(reader
                    .validate(TxId::new(20), &read_of(b"k_old", 1))
                    .is_err());
            });

            t1.join().unwrap();
            t2.join().unwrap();
            assert!(ssi.validate(TxId::new(21), &read_of(b"k_old", 1)).is_err());
            assert!(ssi.validate(TxId::new(22), &read_of(b"k_new", 9)).is_ok());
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
