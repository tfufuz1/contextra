//! # Benchmark: WAL Schreibdurchsatz
//!
//! Testet Append- und fsync-Performance des Write-Ahead-Logs unter Last.
//! D-08: Setup (`TempDir`, `KeyManager::try_new`, `Wal::open`) liegt außerhalb
//! des gemessenen `iter_custom`-Fensters. Nutzt `BENCH_DATA_DIR`, falls gesetzt.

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
use contextra_store::wal::{KeyManager, Wal, WalConfig, WalFlusherConfig, WalOp};
use contextra_types::TxId;
use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tempfile::TempDir;
use tokio::runtime::Runtime;

fn bench_temp_dir() -> TempDir {
    if let Ok(dir) = std::env::var("BENCH_DATA_DIR") {
        let p = std::path::PathBuf::from(dir);
        let _ = std::fs::create_dir_all(&p);
        TempDir::new_in(p).unwrap()
    } else {
        TempDir::new().unwrap()
    }
}

fn bench_wal_encryption(c: &mut Criterion) {
    let rt = Runtime::new().unwrap();

    let batch_sizes = [8, 32, 128];

    let mut group = c.benchmark_group("WAL_Encryption");

    // KeyManager (Argon2id-Ableitung) einmalig außerhalb der Messschleife erzeugen.
    let km = Arc::new(
        KeyManager::try_new("passphrase123", b"salt123456789012345678901234567890").unwrap(),
    );

    for size in batch_sizes {
        let km = Arc::clone(&km);
        group.bench_with_input(
            BenchmarkId::new("batch_preparation", size),
            &size,
            |b, &s| {
                let km = Arc::clone(&km);
                b.to_async(&rt).iter_custom(|iters| {
                    let km = Arc::clone(&km);
                    async move {
                        let tmp = bench_temp_dir();
                        let wal_path = tmp.path().join("batch_enc.wal");
                        let wal = Wal::open_with_key_manager(&wal_path, Some(km))
                            .await
                            .unwrap();

                        let mut total = Duration::ZERO;
                        let mut seq_base = 0u64;
                        for _ in 0..iters {
                            let ops: Vec<_> = (0..s)
                                .map(|i| {
                                    let seq = seq_base + i as u64;
                                    (
                                        WalOp::Put {
                                            tx_id: TxId::new(seq),
                                            key: format!("key_{:05}", i).into_bytes(),
                                            value: format!("value_{:05}", i).into_bytes(),
                                        },
                                        seq,
                                    )
                                })
                                .collect();
                            seq_base += s as u64;

                            let start = Instant::now();
                            let (_batch, _) = wal.prepare_batch(ops).await.unwrap();
                            total += start.elapsed();
                        }
                        total
                    }
                });
            },
        );
    }

    group.finish();
}

fn bench_wal_group_commit_throughput(c: &mut Criterion) {
    let rt = Runtime::new().unwrap();

    let concurrency_levels = [1, 8, 32, 128];
    let batch_windows = [0u64, 100u64, 500u64];

    let mut group = c.benchmark_group("WAL_GroupCommit_Throughput");

    for &batch_window in &batch_windows {
        for &concurrency in &concurrency_levels {
            let param_id = format!("window_{}us_producers_{}", batch_window, concurrency);

            group.throughput(Throughput::Elements(concurrency as u64));
            group.bench_function(
                BenchmarkId::new("append_batch_concurrency", param_id),
                |b| {
                    b.to_async(&rt).iter_custom(|iters| async move {
                        let tmp = bench_temp_dir();
                        let wal_path = tmp.path().join("group_commit_bench.wal");

                        let mut config = WalConfig::default();
                        config.flusher_config = WalFlusherConfig {
                            batch_window_micros: batch_window,
                            queue_capacity: 10_000,
                        };

                        let wal = Arc::new(Wal::open_with_config(&wal_path, config).await.unwrap());
                        let mut total = Duration::ZERO;
                        let mut seq_offset = 0u64;

                        for _ in 0..iters {
                            let base = seq_offset;
                            seq_offset += concurrency as u64;

                            let start = Instant::now();
                            let mut handles = Vec::with_capacity(concurrency);
                            for producer_id in 0..concurrency {
                                let wal_clone = Arc::clone(&wal);
                                handles.push(tokio::spawn(async move {
                                    let seq = base + (producer_id + 1) as u64;
                                    let op = WalOp::Put {
                                        tx_id: TxId::new(seq),
                                        key: format!("p_{producer_id}_k").into_bytes(),
                                        value: format!("p_{producer_id}_v").into_bytes(),
                                    };
                                    let (batch, _) =
                                        wal_clone.prepare_batch(vec![(op, seq)]).await.unwrap();
                                    wal_clone.append_batch(batch).await.unwrap();
                                }));
                            }

                            for handle in handles {
                                handle.await.unwrap();
                            }
                            total += start.elapsed();
                        }

                        total
                    });
                },
            );
        }
    }

    group.finish();
}

#[cfg(feature = "fault-injection")]
fn bench_wal_fault_injection_overhead(c: &mut Criterion) {
    let rt = Runtime::new().unwrap();

    let mut group = c.benchmark_group("WAL_GroupCommit_FaultInjection_Overhead");

    group.throughput(Throughput::Elements(16));
    group.bench_function("append_batch_instrumented_default", |b| {
        b.to_async(&rt).iter_custom(|iters| async move {
            let tmp = bench_temp_dir();
            let wal_path = tmp.path().join("fault_overhead.wal");

            let mut config = WalConfig::default();
            config.flusher_config = WalFlusherConfig {
                batch_window_micros: 100,
                queue_capacity: 1_024,
            };

            let wal = Arc::new(Wal::open_with_config(&wal_path, config).await.unwrap());
            let mut total = Duration::ZERO;
            let mut seq_offset = 0u64;

            for _ in 0..iters {
                let base = seq_offset;
                seq_offset += 16;

                let start = Instant::now();
                let mut handles = Vec::with_capacity(16);
                for i in 0..16 {
                    let wal_clone = Arc::clone(&wal);
                    handles.push(tokio::spawn(async move {
                        let seq = base + (i + 1) as u64;
                        let op = WalOp::Put {
                            tx_id: TxId::new(seq),
                            key: format!("fi_k_{i}").into_bytes(),
                            value: format!("fi_v_{i}").into_bytes(),
                        };
                        let (batch, _) = wal_clone.prepare_batch(vec![(op, seq)]).await.unwrap();
                        wal_clone.append_batch(batch).await.unwrap();
                    }));
                }

                for handle in handles {
                    handle.await.unwrap();
                }
                total += start.elapsed();
            }

            total
        });
    });

    group.finish();
}

#[cfg(feature = "fault-injection")]
criterion_group!(
    benches,
    bench_wal_encryption,
    bench_wal_group_commit_throughput,
    bench_wal_fault_injection_overhead
);

#[cfg(not(feature = "fault-injection"))]
criterion_group!(
    benches,
    bench_wal_encryption,
    bench_wal_group_commit_throughput
);

criterion_main!(benches);
