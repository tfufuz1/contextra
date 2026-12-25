//! # Benchmark: `MFW5` WAL-Frame-Kodierung & Gruppencommit-Durchsatz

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
use contextra_ports::{CommitRequest, DurableBatch, StagedOp, WalOp};
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_store::wal::mfw5::{encode_frame, FrameSite};
use contextra_store::wal::KeyManager;
use contextra_types::{CommitSeq, TxId};
use criterion::{criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use std::sync::Arc;
use std::time::{Duration, Instant};
use tempfile::TempDir;
use tokio::runtime::Runtime;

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

fn bench_wal_encryption(c: &mut Criterion) {
    let batch_sizes = [8usize, 32, 128];
    let mut group = c.benchmark_group("MFW5_Encryption");
    let km = KeyManager::try_new("passphrase123", b"salt123456789012345678901234567890").unwrap();
    let boot = [0x11u8; 8];

    for size in batch_sizes {
        let ops: Vec<WalOp> = (0..size)
            .map(|i| WalOp::KvPut {
                key: Bytes::from(format!("key_{i:05}")),
                value: Bytes::from(format!("value_{i:05}")),
            })
            .collect();
        let batch = DurableBatch {
            commit_seq: CommitSeq::from_wire(1),
            commit_unix_ms: 1_700_000_000_000,
            ops,
            applied_bytes: 0,
        };
        group.throughput(Throughput::Elements(size as u64));
        group.bench_with_input(
            BenchmarkId::new("encode_frame_aead", size),
            &batch,
            |b, batch| {
                let mut counter = 1u32;
                let mut prev_tag = [0u8; 16];
                b.iter(|| {
                    let (_bytes, next_tag) = encode_frame(
                        batch,
                        FrameSite::after_confirmed(1, 16, &prev_tag),
                        &boot,
                        counter,
                        Some(&km),
                    )
                    .unwrap();
                    prev_tag = next_tag;
                    counter = counter.wrapping_add(1);
                });
            },
        );
    }

    group.finish();
}

fn bench_wal_group_commit_throughput(c: &mut Criterion) {
    let rt = Runtime::new().unwrap();
    let mut group = c.benchmark_group("MFW5_Commit_Throughput");
    group.sample_size(20);

    for concurrency in [1usize, 8, 32] {
        group.throughput(Throughput::Elements(concurrency as u64));
        group.bench_with_input(
            BenchmarkId::new("concurrent_commits", concurrency),
            &concurrency,
            |b, &tasks| {
                // B-548: stationärer Store. Anlage einmal je Messreihe außerhalb von
                // `iter_custom`; jeder Sample-Aufruf misst nur Commits auf dem laufenden Store.
                let tmp = bench_temp_dir();
                let storage = rt.block_on(async {
                    Arc::new(
                        LsmStorage::new(LsmConfig {
                            path: tmp.path().to_path_buf(),
                            ..Default::default()
                        })
                        .await
                        .unwrap(),
                    )
                });
                let next_idx = Arc::new(std::sync::atomic::AtomicU64::new(0));
                b.to_async(&rt).iter_custom(|iters| {
                    let storage = Arc::clone(&storage);
                    let next_idx = Arc::clone(&next_idx);
                    async move {
                        let mut total = Duration::ZERO;
                        for _ in 0..iters {
                            let start = Instant::now();
                            let mut handles = Vec::with_capacity(tasks);
                            for _ in 0..tasks {
                                let s = Arc::clone(&storage);
                                let idx =
                                    next_idx.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
                                handles.push(tokio::spawn(async move {
                                    let out = s
                                        .submit_commit(CommitRequest::SubmitBatch {
                                            ops: vec![StagedOp::KvPut {
                                                key: Bytes::from(format!("bench_k_{idx}")),
                                                value: Bytes::from_static(b"bench_val_payload"),
                                            }],
                                        })
                                        .await;
                                    assert!(
                                        matches!(out, contextra_ports::CommitOutcome::Committed(_)),
                                        "Commit im Bench nicht durable: {out:?}"
                                    );
                                }));
                            }
                            for h in handles {
                                h.await.unwrap();
                            }
                            total += start.elapsed();
                        }
                        total
                    }
                });
                rt.block_on(storage.close()).unwrap();
                let _ = TxId::new(1);
            },
        );
    }

    group.finish();
}

/// `SPEC-HO` Schritt 17 (`B4/0`): Reale `VfsFile`-Messung (`StoreIo::vfs().open`) —
/// wachsende Datei + `sync_all` gegen vorab genullte Datei + `sync_data`.
fn bench_wal_vfs_sync_baseline(c: &mut Criterion) {
    use contextra_ports::VfsOpenOptions;
    use contextra_store::StoreEnv;

    let mut group = c.benchmark_group("MFW5_VfsFile_Sync_Baseline");
    group.sample_size(20);
    let payload = vec![0xA5u8; 4096];
    let env = StoreEnv::system();

    group.bench_function("growing_write_at_sync_all", |b| {
        let tmp = bench_temp_dir();
        let path = tmp.path().join("wal_growing.wal");
        let file = env
            .io
            .vfs()
            .open(&path, &VfsOpenOptions::write_create())
            .unwrap();
        let mut offset = 0u64;
        b.iter(|| {
            file.write_at(&payload, offset).unwrap();
            file.sync_all().unwrap();
            offset = offset.saturating_add(payload.len() as u64);
        });
    });

    group.bench_function("prezeroed_write_at_sync_data", |b| {
        let tmp = bench_temp_dir();
        let path = tmp.path().join("wal_prezeroed.wal");
        let file = env
            .io
            .vfs()
            .open(&path, &VfsOpenOptions::write_create())
            .unwrap();
        let zeros = vec![0u8; 4 * 1024 * 1024];
        file.write_at(&zeros, 0).unwrap();
        file.sync_all().unwrap();
        let mut offset = 0u64;
        b.iter(|| {
            if offset + (payload.len() as u64) > zeros.len() as u64 {
                offset = 0;
            }
            file.write_at(&payload, offset).unwrap();
            file.sync_data().unwrap();
            offset = offset.saturating_add(payload.len() as u64);
        });
    });

    group.finish();
}

/// `Q8` (`E-ST1`): Flush-Latenz mit pausiertem vs. aktivem Hintergrund-Segment-Merge.
fn bench_flush_e_st1(c: &mut Criterion) {
    let rt = Runtime::new().unwrap();
    let mut group = c.benchmark_group("E_ST1_Flush_Latency");
    group.sample_size(10);

    for merge_active in [false, true] {
        let label = if merge_active {
            "with_merge_job"
        } else {
            "merge_paused"
        };
        group.bench_function(label, |b| {
            b.to_async(&rt).iter_custom(|iters| async move {
                let tmp = bench_temp_dir();
                let storage = LsmStorage::open(LsmConfig {
                    path: tmp.path().to_path_buf(),
                    ..Default::default()
                })
                .await
                .unwrap();
                storage.set_segment_merge_paused(!merge_active);
                let mut total = Duration::ZERO;
                for i in 0..iters {
                    let outcome = storage
                        .submit_commit(CommitRequest::SubmitBatch {
                            ops: vec![StagedOp::KvPut {
                                key: Bytes::from(format!("e_st1_{i}")),
                                value: Bytes::from(vec![0x5Au8; 1024]),
                            }],
                        })
                        .await;
                    assert!(matches!(
                        outcome,
                        contextra_ports::CommitOutcome::Committed { .. }
                    ));
                    let start = Instant::now();
                    storage.force_flush().await.unwrap();
                    total += start.elapsed();
                }
                storage.close().await.unwrap();
                total
            });
        });
    }

    group.finish();
}

criterion_group!(
    benches,
    bench_wal_encryption,
    bench_wal_group_commit_throughput,
    bench_wal_vfs_sync_baseline,
    bench_flush_e_st1
);
criterion_main!(benches);
