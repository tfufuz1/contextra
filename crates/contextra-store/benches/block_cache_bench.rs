//! # Benchmark: Block-Cache Durchsatz
//!
//! Misst Trefferquote und Latenz des LRU-Block-Caches unter nebenlaeufigem Zugriff.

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
use contextra_store::sstable::BlockCache;
use criterion::{black_box, criterion_group, criterion_main, Criterion};
use std::sync::Arc;
use tokio::runtime::Runtime;

fn bench_block_cache_multi_threaded(c: &mut Criterion) {
    let Ok(rt) = Runtime::new() else { return };

    let num_shards = 64;
    // Kapazität je Shard in Byte. Die heiße Menge muss ganz hineinpassen, sonst misst die
    // Gruppe Fehlschläge.
    let cache = Arc::new(BlockCache::new_with_shards(64 * 1024, num_shards));

    // Populate a hot set of 1024 cached blocks across shards
    let file_id = 42u64;
    let num_blocks = 1024u64;
    for i in 0..num_blocks {
        let offset = i * 4096;
        let payload = Bytes::from(format!("block_data_payload_for_bench_{}", i));
        cache.insert(file_id, offset, payload);
    }
    assert!(
        (0..num_blocks).all(|i| cache.get(file_id, i * 4096).is_some()),
        "heiße Menge liegt nicht vollständig im Cache"
    );

    let mut group = c.benchmark_group("BlockCache_MultiThreaded_HotSet");

    for &num_threads in &[8usize, 16usize, 32usize] {
        group.bench_function(format!("readers_{}_threads", num_threads), |b| {
            b.to_async(&rt).iter(|| async {
                let mut handles = Vec::with_capacity(num_threads);
                for t in 0..num_threads {
                    let cache_ref = Arc::clone(&cache);
                    handles.push(tokio::spawn(async move {
                        let mut hits = 0usize;
                        // Each thread performs 100 reads on the hot set
                        for i in 0..100u64 {
                            let block_idx = (t as u64 * 31 + i) % num_blocks;
                            let offset = block_idx * 4096;
                            if let Some(val) = cache_ref.get(file_id, offset) {
                                hits += val.len();
                            }
                        }
                        hits
                    }));
                }

                let mut total_bytes = 0usize;
                for h in handles {
                    total_bytes += h.await.expect("Leser-Task");
                }
                black_box(total_bytes)
            });
        });
    }

    group.finish();
}

criterion_group!(benches, bench_block_cache_multi_threaded);
criterion_main!(benches);
