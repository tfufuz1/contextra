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
use contextra_ports::{CommitRequest, DurableBatch, StagedOp, StorageEngine, WalOp};
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_store::wal::mfw5::encode_frame;
use contextra_store::wal::KeyManager;
use contextra_types::{CommitSeq, TxId};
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
        };
        group.throughput(Throughput::Elements(size as u64));
        group.bench_with_input(
            BenchmarkId::new("encode_frame_aead", size),
            &batch,
            |b, batch| {
                let mut counter = 1u32;
                let mut prev_tag = [0u8; 16];
                b.iter(|| {
                    let (_bytes, next_tag) =
                        encode_frame(batch, 1, 16, &prev_tag, &boot, counter, Some(&km)).unwrap();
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
                b.to_async(&rt).iter_custom(|iters| async move {
                    let tmp = bench_temp_dir();
                    let storage = Arc::new(
                        LsmStorage::new(LsmConfig {
                            path: tmp.path().to_path_buf(),
                            ..Default::default()
                        })
                        .await
                        .unwrap(),
                    );
                    let mut total = Duration::ZERO;
                    for iter in 0..iters {
                        let start = Instant::now();
                        let mut handles = Vec::with_capacity(tasks);
                        for t in 0..tasks {
                            let s = Arc::clone(&storage);
                            let idx = iter * tasks as u64 + t as u64;
                            handles.push(tokio::spawn(async move {
                                let _ = s
                                    .submit_commit(CommitRequest::SubmitBatch {
                                        ops: vec![StagedOp::KvPut {
                                            key: Bytes::from(format!("bench_k_{idx}")),
                                            value: Bytes::from_static(b"bench_val_payload"),
                                        }],
                                    })
                                    .await;
                            }));
                        }
                        for h in handles {
                            h.await.unwrap();
                        }
                        total += start.elapsed();
                    }
                    let _ = StorageEngine::close(&*storage).await;
                    let _ = TxId::new(1);
                    total
                });
            },
        );
    }

    group.finish();
}

criterion_group!(
    benches,
    bench_wal_encryption,
    bench_wal_group_commit_throughput
);
criterion_main!(benches);
