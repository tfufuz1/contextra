//! # Benchmark: MemTable-Operationen
//!
//! Misst Einfuege- und Suchzeiten in der In-Memory-MemTable.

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
use bytes::Bytes;
use contextra_store::memtable::MemTable;
use criterion::{criterion_group, criterion_main, Criterion};
use std::sync::Arc;
use std::thread;

fn bench_concurrent_puts(c: &mut Criterion) {
    let mut group = c.benchmark_group("MemTable Concurrent Puts");
    let num_threads = 8;
    let puts_per_thread = 1000;

    group.bench_function("new_full_key_xxh3_sharding", |b| {
        b.iter(|| {
            let mt = Arc::new(MemTable::new());
            let handles: Vec<_> = (0..num_threads)
                .map(|t| {
                    let mt = Arc::clone(&mt);
                    thread::spawn(move || {
                        for i in 0..puts_per_thread {
                            let mut key = b"__col:hr:\x00".to_vec();
                            key.push(0u8);
                            key.extend_from_slice(format!("doc-{t}-{i}").as_bytes());
                            let val = Bytes::from("val");
                            let seq = (t * puts_per_thread + i + 1) as u64;
                            mt.put(Bytes::from(key), val, seq, (t + 1) as u64);
                        }
                    })
                })
                .collect();
            for h in handles {
                h.join().unwrap();
            }
        });
    });

    group.finish();
}

criterion_group!(benches, bench_concurrent_puts);
criterion_main!(benches);
