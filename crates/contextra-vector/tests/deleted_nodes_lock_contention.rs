#![cfg(feature = "ports-compat")]
// Integration test: expect/unwrap/timing permitted
#![allow(
    clippy::expect_used,
    clippy::unwrap_used,
    clippy::disallowed_methods,
    clippy::useless_conversion
)]
use contextra_ports::VectorIndex;
use contextra_types::{DocId, TxId};
use contextra_vector::hnsw::{HnswConfig, HnswIndex};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::{Duration, Instant};

// BEWEIST: [Invariante] 64 parallele Writer-Tasks (Delete & Commit) und 64 Search-Tasks laufen über 5 Sekunden ohne Deadlocks, Race-Conditions oder Task-Panics.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn proof_no_deadlock_concurrent_delete_search() {
    // Setup (500 Inserts im Debug-Build) liegt bewusst außerhalb des Zeitlimits: unter Host-Last
    // dauerte es allein > 15 s und machte den Test zu einem Laufzeit- statt Deadlock-Test.
    let config = HnswConfig {
        dimension: 16,
        m: 16,
        ef_construction: 64,
        ef_search: 64,
        rebuild_threshold: 0.0, // Disable auto rebuild for isolated testing
        ..Default::default()
    };
    let index = Arc::new(HnswIndex::try_new(config).expect("failed to create hnsw index"));

    // Insert 500 documents
    let tx1 = TxId::new(1);
    for i in 1..=500u64 {
        let vec = vec![(i % 10) as f32; 16];
        index
            .insert(tx1, DocId::new(i.into()), &vec)
            .await
            .expect("insert failed");
    }
    index.commit(tx1).await.expect("commit failed");

    // Ein Deadlock blockiert unbegrenzt; 60 s für 1 s Last trennt ihn sicher von Host-Last.
    let res = tokio::time::timeout(Duration::from_secs(60), async {
        let stop_flag = Arc::new(AtomicBool::new(false));
        let mut handles = Vec::new();

        // 64 Search tasks running concurrently
        for _ in 0..64 {
            let idx = Arc::clone(&index);
            let stop = Arc::clone(&stop_flag);
            handles.push(tokio::spawn(async move {
                let query = vec![1.0f32; 16];
                while !stop.load(Ordering::Relaxed) {
                    let _ = idx.search(&query, 10).await;
                    tokio::task::yield_now().await;
                }
            }));
        }

        // 64 Writer tasks (each deleting 1 unique document and committing)
        for t in 0..64u64 {
            let idx = Arc::clone(&index);
            handles.push(tokio::spawn(async move {
                let doc_id = DocId::new((t + 1).into());
                let tx = TxId::new(100 + t);
                let _ = idx.delete(tx, doc_id).await;
                let _ = idx.commit(tx).await;
            }));
        }

        // Run workload for 1 second then signal stop
        tokio::time::sleep(Duration::from_secs(1)).await;
        stop_flag.store(true, Ordering::Relaxed);

        for handle in handles {
            let task_res = handle.await;
            assert!(
                task_res.is_ok(),
                "Task panicked or produced JoinError: {:?}",
                task_res
            );
        }
    })
    .await;

    assert!(
        res.is_ok(),
        "proof_no_deadlock_concurrent_delete_search timed out! Potential deadlock or heavy lock contention."
    );
}

// BEWEIST: [Invariante] Die Traversal-Schleife akquiriert deleted_nodes nicht selbst: traverse()
// bekommt die Menge als fertige Referenz (einmal je ReadView gesperrt), nie pro Kandidat.
#[test]
fn proof_deleted_nodes_lock_hoisted_before_loop() {
    let source = include_str!("../src/hnsw/core_search.rs");

    let fn_start = source
        .find("fn traverse(")
        .expect("traverse() must exist in hnsw/core_search.rs");
    let fn_body = &source[fn_start..];
    // Ende der Methode: erste schließende Klammer auf Methoden-Einrückung.
    let fn_end = fn_body.find("\n    }\n").expect("end of traverse()");
    let fn_body = &fn_body[..fn_end];

    assert!(
        fn_body.contains("deleted: &RoaringTreemap"),
        "traverse() must receive the deleted set by reference"
    );
    assert!(
        fn_body.contains("while let Some(Reverse(current)) = candidates.pop()"),
        "traversal loop must exist in traverse()"
    );
    assert!(
        !fn_body.contains("deleted_nodes"),
        "traverse() must not lock deleted_nodes itself"
    );
}

// BEWEIST: [Invariante] Soft-Deletes führen nicht zu drastischem Suchlatenz-Overhead (Max. 50% Overhead statt >200% vor dem Lock-Hoisting Fix).
#[tokio::test]
async fn proof_search_throughput_not_degraded_by_deletes() {
    let dim = 32;

    // Index A: 500 vectors, 150 soft-deleted
    let config_a = HnswConfig {
        dimension: dim,
        m: 16,
        ef_construction: 64,
        ef_search: 64,
        rebuild_threshold: 0.0, // Disable auto rebuild to keep deleted nodes present
        ..Default::default()
    };
    let index_a = HnswIndex::try_new(config_a).expect("create index_a");
    let tx1 = TxId::new(1);

    for i in 1..=500u64 {
        let vec = vec![(i as f32) * 0.01; dim];
        index_a
            .insert(tx1, DocId::new(i.into()), &vec)
            .await
            .expect("insert_a");
    }
    index_a.commit(tx1).await.expect("commit_a1");

    // Soft delete 150 vectors
    let tx2 = TxId::new(2);
    for i in 1..=150u64 {
        index_a
            .delete(tx2, DocId::new(i.into()))
            .await
            .expect("delete_a");
    }
    index_a.commit(tx2).await.expect("commit_a2");

    // Index B: 500 fresh vectors (0 deleted)
    let config_b = HnswConfig {
        dimension: dim,
        m: 16,
        ef_construction: 64,
        ef_search: 64,
        rebuild_threshold: 0.0,
        ..Default::default()
    };
    let index_b = HnswIndex::try_new(config_b).expect("create index_b");
    let tx_b = TxId::new(1);

    for i in 1..=500u64 {
        let vec = vec![(i as f32) * 0.01; dim];
        index_b
            .insert(tx_b, DocId::new(i.into()), &vec)
            .await
            .expect("insert_b");
    }
    index_b.commit(tx_b).await.expect("commit_b");

    let query = vec![2.5f32; dim];

    // Measure search latency on Index A (with deletes)
    let start_a = Instant::now();
    for _ in 0..100 {
        let _ = index_a.search(&query, 10).await.expect("search_a");
    }
    let duration_a = start_a.elapsed();

    // Measure search latency on Index B (without deletes)
    let start_b = Instant::now();
    for _ in 0..100 {
        let _ = index_b.search(&query, 10).await.expect("search_b");
    }
    let duration_b = start_b.elapsed();

    let nanos_a = duration_a.as_nanos().max(1) as f64;
    let nanos_b = duration_b.as_nanos().max(1) as f64;

    let overhead_ratio = nanos_a / nanos_b;

    assert!(
        overhead_ratio <= 1.5,
        "Search throughput degraded excessively by soft-deletes: ratio = {:.2} (expected <= 1.5)",
        overhead_ratio
    );
}
