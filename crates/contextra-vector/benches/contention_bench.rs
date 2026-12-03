// Benchmark: Reader-/Writer-Konkurrenz am HNSW-Index (WP-14B, Schritt 0: Baseline).
//
// Misst die Suchlatenz (p50, p99) von `READERS` Lesern, während 1, 4 bzw. 8 Writer
// Einfügen+Commit und Löschen+Commit ausführen. Jede Konfiguration nutzt einen frischen
// Index mit identischer Vorbelegung, damit die Ergebnisse vergleichbar bleiben.
//
// Hinweis zur Messvalidität (D-03): Diese Zahlen sind auf geteilten VMs orientierend.
// Verhältnisse innerhalb derselben Sitzung sind belastbarer als Absolutwerte.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::disallowed_methods)]

use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::thread;
use std::time::{Duration, Instant};

use contextra_ports::VectorIndex;
use contextra_types::{DocId, TxId};
use contextra_vector::hnsw::{HnswConfig, HnswIndex};

const DIM: usize = 64;
const PRELOAD: u64 = 2_000;
const READERS: usize = 4;
const RUN: Duration = Duration::from_secs(3);
const WRITER_COUNTS: [usize; 3] = [1, 4, 8];

/// Deterministischer Testvektor (xorshift, endliche Werte in [-1, 1]).
fn vector_for(seed: u64) -> Vec<f32> {
    let mut x = seed.wrapping_mul(0x9E37_79B9_7F4A_7C15) | 1;
    (0..DIM)
        .map(|_| {
            x ^= x << 13;
            x ^= x >> 7;
            x ^= x << 17;
            ((x % 2001) as f32 / 1000.0) - 1.0
        })
        .collect()
}

fn build_index() -> Arc<HnswIndex> {
    let config = HnswConfig {
        dimension: DIM,
        m: 16,
        ef_construction: 64,
        ef_search: 64,
        rebuild_threshold: 0.0,
        ..Default::default()
    };
    let index = Arc::new(HnswIndex::try_new(config).expect("create hnsw index"));
    let rt = tokio::runtime::Builder::new_current_thread()
        .enable_all()
        .build()
        .expect("runtime");
    rt.block_on(async {
        let tx = TxId::new(1);
        for i in 1..=PRELOAD {
            index
                .insert(tx, DocId::from(i), &vector_for(i))
                .await
                .expect("preload insert");
        }
        index.commit(tx).await.expect("preload commit");
    });
    index
}

fn percentile(sorted: &[u64], pct: usize) -> u64 {
    if sorted.is_empty() {
        return 0;
    }
    let idx = (sorted.len() * pct / 100).min(sorted.len() - 1);
    sorted.get(idx).copied().unwrap_or(0)
}

fn run_case(writers: usize) {
    let index = build_index();
    let stop = Arc::new(AtomicBool::new(false));
    let next_tx = Arc::new(AtomicU64::new(10));
    let write_ops = Arc::new(AtomicU64::new(0));

    let mut writer_handles = Vec::new();
    for w in 0..writers {
        let idx = Arc::clone(&index);
        let stop = Arc::clone(&stop);
        let next_tx = Arc::clone(&next_tx);
        let write_ops = Arc::clone(&write_ops);
        writer_handles.push(thread::spawn(move || {
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("writer runtime");
            // Jeder Writer nutzt einen eigenen Dokumentbereich oberhalb der Vorbelegung.
            let base = 1_000_000u64 * (w as u64 + 1);
            rt.block_on(async move {
                let mut k = 0u64;
                while !stop.load(Ordering::Relaxed) {
                    let id = base + k;
                    let tx = TxId::new(next_tx.fetch_add(1, Ordering::Relaxed));
                    idx.insert(tx, DocId::from(id), &vector_for(id))
                        .await
                        .expect("writer insert");
                    idx.commit(tx).await.expect("writer commit");
                    write_ops.fetch_add(1, Ordering::Relaxed);
                    if k >= 1 {
                        let old = base + k - 1;
                        let tx2 = TxId::new(next_tx.fetch_add(1, Ordering::Relaxed));
                        idx.delete(tx2, DocId::from(old))
                            .await
                            .expect("writer delete");
                        idx.commit(tx2).await.expect("writer delete commit");
                        write_ops.fetch_add(1, Ordering::Relaxed);
                    }
                    k += 1;
                }
            });
        }));
    }

    let mut reader_handles = Vec::new();
    for r in 0..READERS {
        let idx = Arc::clone(&index);
        let stop = Arc::clone(&stop);
        reader_handles.push(thread::spawn(move || {
            let rt = tokio::runtime::Builder::new_current_thread()
                .enable_all()
                .build()
                .expect("reader runtime");
            let query = vector_for(9_000_000 + r as u64);
            let mut samples: Vec<u64> = Vec::new();
            rt.block_on(async {
                while !stop.load(Ordering::Relaxed) {
                    let t0 = Instant::now();
                    idx.search(&query, 10).await.expect("reader search");
                    samples.push(u64::try_from(t0.elapsed().as_nanos()).unwrap_or(u64::MAX));
                }
            });
            samples
        }));
    }

    thread::sleep(RUN);
    stop.store(true, Ordering::Relaxed);

    for h in writer_handles {
        h.join().expect("writer thread");
    }
    let mut all: Vec<u64> = Vec::new();
    for h in reader_handles {
        all.extend(h.join().expect("reader thread"));
    }
    all.sort_unstable();

    println!(
        "writers={writers} readers={READERS} searches={} p50_ns={} p99_ns={} write_ops={}",
        all.len(),
        percentile(&all, 50),
        percentile(&all, 99),
        write_ops.load(Ordering::Relaxed),
    );
}

fn main() {
    for writers in WRITER_COUNTS {
        run_case(writers);
    }
}
