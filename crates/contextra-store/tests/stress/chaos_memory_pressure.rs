use crate::support;

use contextra_ports::StorageEngine;
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_types::{ContextraError, TxId};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;
use tempfile::TempDir;
use tracing::Subscriber;

/// Custom subscriber to capture `tracing::warn!` events during testing.
struct WarnCaptureSubscriber {
    warn_detected: Arc<AtomicBool>,
}

impl Subscriber for WarnCaptureSubscriber {
    fn enabled(&self, _metadata: &tracing::Metadata<'_>) -> bool {
        true
    }
    fn new_span(&self, _span: &tracing::span::Attributes<'_>) -> tracing::span::Id {
        tracing::span::Id::from_u64(1)
    }
    fn record(&self, _span: &tracing::span::Id, _values: &tracing::span::Record<'_>) {}
    fn record_follows_from(&self, _span: &tracing::span::Id, _follows: &tracing::span::Id) {}
    fn event(&self, event: &tracing::Event<'_>) {
        if *event.metadata().level() == tracing::Level::WARN {
            self.warn_detected.store(true, Ordering::SeqCst);
        }
    }
    fn enter(&self, _span: &tracing::span::Id) {}
    fn exit(&self, _span: &tracing::span::Id) {}
}

#[tokio::test]
async fn test_chaos_memory_pressure_sequential_and_concurrent() {
    // Enable tracing warning capture
    let warn_detected = Arc::new(AtomicBool::new(false));
    let subscriber = WarnCaptureSubscriber {
        warn_detected: Arc::clone(&warn_detected),
    };
    let _ = tracing::subscriber::set_global_default(subscriber);

    // =========================================================================
    // Teil A — Sequential Memory Pressure Test
    // =========================================================================
    {
        let tmp = TempDir::new().expect("temp dir");
        let config = LsmConfig {
            path: tmp.path().to_path_buf(),
            // Set memory limit artificially small: 1 MB
            max_ram_mb: 1,
            // Large memtable limit so automatic flushes don't clear memory during loop
            memtable_size_limit: 10 * 1024 * 1024,
            ..Default::default()
        };

        let storage = LsmStorage::new(config)
            .await
            .expect("storage creation must succeed");

        let initial_rss = support::get_rss_bytes();
        let payload = vec![b'x'; 200 * 1024]; // 200 KB payload per item

        let mut hit_overloaded_error = false;
        let mut committed_count = 0usize;

        // Schreibe solange 200 KB-Batches, bis das BudgetLedger (write_share_bytes) mit Overloaded ablehnt (`F3.6`).
        for i in 1..=8 {
            let tx = TxId::new(i);
            let key = format!("seq_key_{:03}", i).into_bytes();
            let res = match storage.put(tx, &key, &payload).await {
                Ok(()) => storage.commit(tx).await,
                Err(e) => Err(e),
            };
            match res {
                Ok(()) => committed_count += 1,
                Err(ContextraError::Overloaded { .. }) => {
                    hit_overloaded_error = true;
                    break;
                }
                Err(other) => {
                    panic!("Expected Ok or Overloaded under memory pressure, got: {other:?}");
                }
            }
        }

        // Assertions for Teil A
        assert!(
            hit_overloaded_error,
            "Memory pressure Overloaded error path MUST be triggered when budget capacity is exceeded!"
        );
        assert!(
            committed_count > 0,
            "At least one commit should succeed before memory budget is exhausted"
        );
        assert!(
            storage.budget_ledger().memtable_used() <= 1024 * 1024,
            "BudgetLedger memtable_used must never exceed 1 MB limit"
        );

        // RSS sanity check: process RSS must remain within reasonable bounds
        let current_rss = support::get_rss_bytes();
        if initial_rss > 0 {
            let rss_diff_mb = (current_rss.saturating_sub(initial_rss)) / (1024 * 1024);
            assert!(
                rss_diff_mb < 200,
                "Process RSS grew unexpectedly large under memory pressure: {rss_diff_mb} MB"
            );
        }
    }

    // =========================================================================
    // Teil B — ConcurrentWriteFlood (Replacement for RogueAgentFlood)
    // =========================================================================
    let flood_result = tokio::time::timeout(Duration::from_secs(30), async {
        let tmp = TempDir::new().expect("temp dir");
        let db_path = tmp.path().to_path_buf();
        let config = LsmConfig {
            path: db_path.clone(),
            // Constrain budget to 1 MB so concurrent writes contend on capacity
            max_ram_mb: 1,
            memtable_size_limit: 10 * 1024 * 1024,
            ..Default::default()
        };

        let storage = Arc::new(
            LsmStorage::new(config.clone())
                .await
                .expect("storage creation"),
        );

        // Thread-safe ground-truth list of successfully committed keys
        let ground_truth = Arc::new(tokio::sync::Mutex::new(Vec::<(Vec<u8>, Vec<u8>)>::new()));

        let num_tasks = 20;
        let mut handles = Vec::new();

        for task_idx in 1..=num_tasks {
            let storage = Arc::clone(&storage);
            let ground_truth = Arc::clone(&ground_truth);

            handles.push(tokio::spawn(async move {
                let tx = TxId::new(task_idx);
                let key = format!("flood_key_{:02}", task_idx).into_bytes();
                let val = format!("flood_val_{:02}_payload_data", task_idx).into_bytes();

                // Stage put
                if storage.put(tx, &key, &val).await.is_err() {
                    return;
                }

                // Commit
                if storage.commit(tx).await.is_ok() {
                    let mut gt = ground_truth.lock().await;
                    gt.push((key, val));
                }
            }));
        }

        for handle in handles {
            handle.await.expect("task join");
        }

        let gt_keys = ground_truth.lock().await.clone();

        // Assertion B.b: Successful commits must be fully readable, failed commits must not corrupt state
        for (key, expected_val) in &gt_keys {
            let retrieved = storage.get(key).await.expect("get operation");
            assert_eq!(
                retrieved,
                Some(bytes::Bytes::from(expected_val.clone())),
                "Ground-truth key {:?} must be correctly stored and retrieved",
                String::from_utf8_lossy(key)
            );
        }

        // Close storage cleanly to flush memtables / WAL to disk
        storage.close().await.expect("close storage");
        drop(storage);

        // Assertion B.c: Reopening storage must deliver EXACTLY the ground-truth committed keys
        let reopened_config = LsmConfig {
            path: db_path,
            ..Default::default()
        };
        let reopened_storage = LsmStorage::new(reopened_config)
            .await
            .expect("reopen storage");

        let scanned_entries = reopened_storage
            .scan_prefix(b"flood_key_")
            .await
            .expect("scan_prefix on reopened storage");

        assert_eq!(
            scanned_entries.len(),
            gt_keys.len(),
            "Reopened storage key count ({}) must match ground-truth count ({}) exactly!",
            scanned_entries.len(),
            gt_keys.len()
        );

        let mut expected_sorted = gt_keys.clone();
        expected_sorted.sort_by(|a, b| a.0.cmp(&b.0));

        let mut actual_sorted: Vec<(Vec<u8>, Vec<u8>)> = scanned_entries
            .into_iter()
            .map(|(k, v)| (k.to_vec(), v.to_vec()))
            .collect();
        actual_sorted.sort_by(|a, b| a.0.cmp(&b.0));

        assert_eq!(
            actual_sorted, expected_sorted,
            "Reopened storage state must match ground-truth committed data exactly!"
        );
    })
    .await;

    assert!(
        flood_result.is_ok(),
        "ConcurrentWriteFlood test timed out! Possible deadlock detected."
    );
}
