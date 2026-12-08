//! # Benchmarks für `contextra_store::txn` (`SnapshotRegistry` & `TxBuffer`, ohne SSI)

#![allow(clippy::expect_used, clippy::unwrap_used)]

use contextra_store::txn::{IndexOp, SnapshotRegistry, TxBuffer};
use contextra_types::{DocId, TxId};
use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion};
use std::sync::atomic::AtomicU64;
use std::sync::Arc;

fn bench_snapshot_registry_min_active(c: &mut Criterion) {
    let mut group = c.benchmark_group("snapshot_registry_min_active");

    for density in [10, 1000, 100_000] {
        let registry = Arc::new(SnapshotRegistry::new());
        let _guards: Vec<_> = (1..=density)
            .map(|i| registry.register(u64::try_from(i).unwrap_or(0) * 10))
            .collect();

        group.bench_with_input(
            BenchmarkId::new("min_active_seqno", density),
            &registry,
            |b, reg| {
                b.iter(|| black_box(reg.min_active_seqno()));
            },
        );
    }

    group.finish();
}

fn bench_snapshot_registry_pin_current(c: &mut Criterion) {
    let mut group = c.benchmark_group("snapshot_registry_pin_current");

    for density in [10, 1000, 100_000] {
        let registry = Arc::new(SnapshotRegistry::new());
        let visible = Arc::new(AtomicU64::new(55));
        let _active_guards: Vec<_> = (1..=density)
            .map(|i| registry.register(u64::try_from(i).unwrap_or(0) * 10))
            .collect();

        group.bench_with_input(
            BenchmarkId::new("pin_current_and_drop", density),
            &(&registry, &visible),
            |b, &(reg, vis)| {
                b.iter(|| {
                    let guard = reg.pin_current(vis);
                    black_box(&guard);
                    drop(guard);
                });
            },
        );
    }

    group.finish();
}

fn bench_tx_buffer_stage_drain(c: &mut Criterion) {
    let buffer = TxBuffer::<(Vec<u8>, Vec<u8>)>::new();
    let doc_id = DocId::from_key("bench_doc").expect("valid doc id");
    let mut seq = 1u64;

    c.bench_function("tx_buffer_stage_drain_kv", |b| {
        b.iter(|| {
            let tx = TxId::new(seq);
            seq += 1;
            buffer
                .stage_kv(
                    tx,
                    IndexOp::Insert {
                        doc_id,
                        data: (b"k".to_vec(), b"v".to_vec()),
                    },
                )
                .unwrap();
            black_box(buffer.drain_kv(tx));
        });
    });
}

criterion_group!(
    benches,
    bench_snapshot_registry_min_active,
    bench_snapshot_registry_pin_current,
    bench_tx_buffer_stage_drain,
);
criterion_main!(benches);
