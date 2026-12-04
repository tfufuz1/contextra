#![allow(clippy::expect_used)] // Testcode
//! High-concurrency stress tests for a single Contextra collection.
// ANCHOR[INTEGRATION:STRESS-001] STATUS:DONE (TS:2026-05-18T00:00:00Z)

use contextra_db::{Contextra, ContextraConfig, DistanceMetric};
use serde_json::json;
use std::sync::Arc;
use tempfile::TempDir;
use tokio::task::JoinHandle;

// ANCHOR[contextra-db:TEST-CONCURRENT_COLLECTION_STRESS-01-TEST_CONCURRENT_COLLECTION_OPS]
// Testet die Funktionalität von `test_concurrent_collection_ops`.
#[tokio::test(flavor = "multi_thread")]
async fn test_concurrent_collection_ops() {
    let tmp = TempDir::new().expect("temp dir");
    let config = ContextraConfig {
        dimension: 4,
        max_elements: 10000,
        distance_metric: DistanceMetric::Cosine,
        ..Default::default()
    };
    let db = Arc::new(
        Contextra::open_with_config(tmp.path(), config)
            .await
            .expect("open db"),
    );

    let col = Arc::new(db.collection("shared-stress").await.expect("collection"));

    let num_tasks = 5;
    let ops_per_task = 10;
    let mut handles: Vec<JoinHandle<()>> = Vec::new();

    for t in 0..num_tasks {
        let col = col.clone();
        handles.push(tokio::spawn(async move {
            for i in 0..ops_per_task {
                let id = format!("task-{}-doc-{}", t, i);
                let vec = vec![(t + 1) as f32, (i + 1) as f32, 0.0, 0.0];

                // Insert
                col.insert(&id, &vec, Some(json!({"t": t, "i": i})))
                    .await
                    .expect("insert");

                // Search
                let results = col
                    .query()
                    .embedding(&vec)
                    .k(1)
                    .execute()
                    .await
                    .expect("search");
                assert!(
                    !results.is_empty(),
                    "Search should find at least one result (itself)"
                );

                // Delete
                col.delete(&id).await.expect("delete");
            }
        }));
    }

    for h in handles {
        h.await.expect("task panicked");
    }

    // Final sanity check: collection should be empty
    let final_len = col.len().await;
    assert_eq!(
        final_len, 0,
        "Collection should be empty after all deletes, but has {} docs",
        final_len
    );
}
