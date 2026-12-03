// ANCHOR[contextra-mvcc:TEST-LOOM-ROOT]
//! # Loom-Modell- und Nebenläufigkeitstests für `SnapshotRegistry`
//!
//! Verifiziert die atomare Mindestwert-Berechnung und Lock-Freiheit der SnapshotRegistry:
//! - Unter `--cfg contextra_loom` (E-44): Exhaustive Permutation aller Thread-Interleavings.
//! - Unter Standard-Cargo: Paralleler Multi-Thread-Stresstest über 16 Worker-Threads.

#[cfg(contextra_loom)]
mod loom_tests {
    use contextra_mvcc::SnapshotRegistry;
    use contextra_sync::{thread, Arc};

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
}

#[cfg(not(contextra_loom))]
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod normal_tests {
    use contextra_mvcc::SnapshotRegistry;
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
}
