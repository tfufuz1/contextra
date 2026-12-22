//! # Benchmark: Nebenlaeufige LSM-Schreib- und Leseoperationen
//!
//! Benchmark fuer parallele Lese- und Schreibdurchsaetze im LsmStorage.

// Testcode: gleicher Lint-Satz wie `src/lib.rs` unter `cfg_attr(test, …)`;
// Produktionscode bleibt durch die Workspace-Lints (`R-1`) panikfrei.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
#![allow(
    clippy::disallowed_methods,
    reason = "Benchmark: Wanduhr-Messung und Bench-Konfiguration über Umgebungsvariablen"
)]
use bytes::Bytes;
use contextra_ports::{CommitOutcome, CommitRequest, StagedOp};
use contextra_store::{LsmConfig, LsmStorage};
use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tempfile::TempDir;

/// Messmedium (B-1066): `BENCH_DATA_DIR` bzw. `target/bench-fsync-probe`, nie das tmpfs `/tmp`.
/// Bricht mit `INVALID` ab, wenn `fsync` dort nicht echt ist.
fn bench_temp_dir() -> TempDir {
    static BASE: std::sync::OnceLock<std::path::PathBuf> = std::sync::OnceLock::new();
    let base = BASE.get_or_init(|| {
        let base = contextra_testkit::bench_support::bench_data_dir().expect("bench_data_dir");
        std::fs::create_dir_all(&base).expect("Messverzeichnis anlegen");
        contextra_testkit::bench_support::require_real_fsync_in(&base)
            .expect("INVALID: Messmedium ohne echtes fsync");
        eprintln!("Messmedium gültig: {}", base.display());
        base
    });
    TempDir::new_in(base).expect("TempDir im Messmedium")
}
use tokio::runtime::Runtime;

fn get_rss_bytes() -> usize {
    if let Ok(statm) = std::fs::read_to_string("/proc/self/statm") {
        let parts: Vec<&str> = statm.split_whitespace().collect();
        if parts.len() >= 2 {
            if let Ok(pages) = parts[1].parse::<usize>() {
                return pages * 4096;
            }
        }
    }
    0
}

fn bench_lsm_concurrent_commits(c: &mut Criterion) {
    let rt = Runtime::new().unwrap();
    let mut group = c.benchmark_group("LSM_Concurrent_Commits");
    group.sample_size(10);
    group.measurement_time(Duration::from_secs(10));

    for n_writers in [1usize, 4, 16, 32] {
        group.throughput(Throughput::Elements(n_writers as u64));
        // F-03: Öffnen (Prezero, `fsync`, `sync_dir`) gehört ins Setup, nicht in die Messung.
        let tmp = bench_temp_dir();
        let config = LsmConfig {
            path: tmp.path().to_path_buf(),
            ..Default::default()
        };
        let engine = Arc::new(rt.block_on(LsmStorage::new(config)).unwrap());
        // Fortlaufend über alle Messrunden, damit jeder Schlüssel neu ist.
        let next_round = std::sync::atomic::AtomicU64::new(0);
        group.bench_with_input(
            BenchmarkId::new("commit_tps_writers", n_writers),
            &n_writers,
            |b, &nw| {
                b.to_async(&rt).iter_custom(|iters| {
                    let engine = Arc::clone(&engine);
                    let first = next_round.fetch_add(iters, std::sync::atomic::Ordering::Relaxed);
                    async move {
                        let start = Instant::now();
                        let handles: Vec<_> = (0..nw)
                            .map(|writer| {
                                let engine = Arc::clone(&engine);
                                tokio::spawn(async move {
                                    for iteration in first..first + iters {
                                        let mut key = [0u8; 16];
                                        key[..8].copy_from_slice(&(writer as u64).to_le_bytes());
                                        key[8..].copy_from_slice(&iteration.to_le_bytes());
                                        let request = CommitRequest::SubmitBatch {
                                            ops: vec![StagedOp::KvPut {
                                                key: Bytes::copy_from_slice(&key),
                                                value: Bytes::from_static(b"v"),
                                            }],
                                        };
                                        let outcome = engine.submit_commit(request).await;
                                        assert!(
                                            matches!(outcome, CommitOutcome::Committed(_)),
                                            "{outcome:?}"
                                        );
                                    }
                                })
                            })
                            .collect();
                        for handle in handles {
                            handle.await.unwrap();
                        }
                        start.elapsed()
                    }
                });
            },
        );
        rt.block_on(engine.close()).unwrap();
        drop(tmp);
    }
    group.finish();
}

fn bench_lsm_open_close(c: &mut Criterion) {
    let rt = Runtime::new().unwrap();
    c.bench_function("lsm_open_close", |b| {
        b.to_async(&rt).iter_custom(|iters| async move {
            let mut measured = Duration::ZERO;
            for _ in 0..iters {
                // Anlegen und Entfernen des Verzeichnisses liegen außerhalb der Messung.
                let tmp = bench_temp_dir();
                let config = LsmConfig {
                    path: tmp.path().to_path_buf(),
                    ..Default::default()
                };
                let start = Instant::now();
                let engine = LsmStorage::new(config).await.unwrap();
                black_box(&engine);
                drop(engine);
                measured += start.elapsed();
                drop(tmp);
            }
            measured
        });
    });
}

fn bench_lsm_compaction_extreme_load(c: &mut Criterion) {
    // WP-16: ca. 75 s je Iteration. Nur in der Nightly-Gruppe ausführen (CONTEXTRA_BENCH_NIGHTLY=1),
    // damit Standard-Bench-Läufe schlank bleiben.
    if std::env::var("CONTEXTRA_BENCH_NIGHTLY").as_deref() != Ok("1") {
        eprintln!("[LSM_Compaction_Extreme_Load] übersprungen (setze CONTEXTRA_BENCH_NIGHTLY=1 für die Nightly-Gruppe)");
        return;
    }
    let rt = Runtime::new().unwrap();
    let mut group = c.benchmark_group("LSM_Compaction_Extreme_Load");
    group.sample_size(10);
    group.throughput(Throughput::Elements(50_000));

    group.bench_function("50k_puts_large_values_under_compaction", |b| {
        b.to_async(&rt).iter_custom(|iters| async move {
            let mut measured = Duration::ZERO;
            for _ in 0..iters {
                let tmp = bench_temp_dir();
                let config = LsmConfig {
                    path: tmp.path().to_path_buf(),
                    memtable_size_limit: 256 * 1024, // Low limit (256 KiB) forces frequent flushes & compactions
                    ..Default::default()
                };
                // Öffnen gehört ins Setup, nicht in die Messung.
                let engine = LsmStorage::new(config).await.unwrap();
                let start = Instant::now();

                let mut peak_rss = 0usize;
                let value_buf = vec![0xABu8; 16 * 1024];

                let batch_size = 100;
                let total_puts = 50_000usize;
                let mut global_op_idx = 0u64;

                for batch_idx in 0..(total_puts / batch_size) {
                    let ops = (0..batch_size)
                        .map(|_| {
                            let key = format!("extreme_load_key_{:08}", global_op_idx);
                            let val_len = 1024 + ((global_op_idx as usize * 37) % (15 * 1024));
                            global_op_idx += 1;
                            StagedOp::KvPut {
                                key: Bytes::from(key),
                                value: Bytes::copy_from_slice(&value_buf[..val_len]),
                            }
                        })
                        .collect();
                    let outcome = engine
                        .submit_commit(CommitRequest::SubmitBatch { ops })
                        .await;
                    assert!(
                        matches!(outcome, CommitOutcome::Committed(_)),
                        "{outcome:?}"
                    );

                    if batch_idx % 10 == 0 {
                        let cur_rss = get_rss_bytes();
                        if cur_rss > peak_rss {
                            peak_rss = cur_rss;
                        }
                    }
                }

                let final_rss = get_rss_bytes();
                if final_rss > peak_rss {
                    peak_rss = final_rss;
                }

                eprintln!(
                "[LSM_Compaction_Extreme_Load] 50,000 puts completed. Peak RSS: {} MB ({} bytes)",
                peak_rss / (1024 * 1024),
                peak_rss
            );

                black_box(&engine);
                measured += start.elapsed();
                // Abbau nach dem Stoppen der Uhr.
                engine.close().await.unwrap();
                drop(tmp);
            }
            measured
        });
    });

    group.finish();
}

// REGRESSIONS-GATE: TPS@16-Writer >= 0.6 * 16 * TPS@1-Writer (Group-Commit-Effizienz)
// Baseline: aufgezeichnet in benchmarks/results/lsm_concurrency_baseline.json

/*
Expected Baseline JSON (benchmarks/results/lsm_concurrency_baseline.json):
{
  "tps_writers_1": 12000,
  "tps_writers_4": 42000,
  "tps_writers_16": 115000,
  "tps_writers_32": 180000
}
*/

criterion_group!(
    benches,
    bench_lsm_concurrent_commits,
    bench_lsm_open_close,
    bench_lsm_compaction_extreme_load
);
criterion_main!(benches);
