#![cfg(feature = "test-hooks")]
//! Testverifikation für Follower-Timeout während blockiertem Group-Commit Leader.
//! Nacharbeit zu Commit 694fa8c2 (Catch-Up Verification): Stellt sicher, dass
//! Follower nach `tx_timeout` verlässlichen `ContextraError::CommitTimeout` erhalten,
//! die Pending Queue bereinigt wird und Folgetransaktionen erfolgreich durchlaufen.
//!
//! Ausführung: cargo test -p contextra-store --test group_commit_timeout --features fault-injection

use contextra_ports::StorageEngine;
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_store::wal::TxMatch;
use contextra_types::{ContextraError, TxId};
use std::sync::Arc;
use std::time::Duration;
use tempfile::TempDir;

static TEST_LOCK: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());

/// Startet Leader und `followers` unter dem Linger-Hold und wartet auf das Einreihen.
async fn spawn_batch(
    storage: &Arc<LsmStorage>,
    txs: &[TxId],
) -> Vec<tokio::task::JoinHandle<contextra_types::Result<()>>> {
    let mut handles = Vec::new();
    for (idx, tx) in txs.iter().copied().enumerate() {
        let st = Arc::clone(storage);
        handles.push(tokio::spawn(async move { st.commit(tx).await }));
        if idx == 0 {
            tokio::task::yield_now().await;
        }
    }
    handles
}

async fn open_with_keys(tmp: &TempDir, txs: &[(TxId, &[u8])]) -> Arc<LsmStorage> {
    let config = LsmConfig {
        path: tmp.path().to_path_buf(),
        tx_timeout: Duration::from_millis(100),
        group_commit_window_micros: 60_000_000,
        ..Default::default()
    };
    let storage = Arc::new(LsmStorage::new(config).await.expect("new storage"));
    for (tx, key) in txs {
        storage.put(*tx, key, b"v").await.expect("put");
    }
    storage
}

#[tokio::test]
async fn test_group_commit_follower_timeout_and_queue_recovery() {
    let tmp = TempDir::new().expect("temp dir");
    let (leader, follower) = (TxId::new(1), TxId::new(2));
    let storage = open_with_keys(&tmp, &[(leader, b"k_l"), (follower, b"k_f")]).await;

    let hold = storage.hold_group_commit_linger();
    let mut handles = spawn_batch(&storage, &[leader, follower]).await;
    let res_f = handles.remove(1).await.expect("join follower");
    assert!(
        matches!(res_f, Err(ContextraError::CommitTimeout { .. })),
        "Expected CommitTimeout, got {res_f:?}"
    );
    assert_eq!(storage.queued_followers(), 0);
    drop(hold);
    handles
        .remove(0)
        .await
        .expect("join leader")
        .expect("leader commit");

    let next = TxId::new(3);
    storage.put(next, b"k_next", b"v").await.expect("put next");
    storage.commit(next).await.expect("queue must be reusable");
    assert!(storage.get(b"k_l").await.expect("get").is_some());
    assert!(storage.get(b"k_f").await.expect("get").is_none());
}

/// Ein zurückgezogener Follower lässt die übrigen Follower desselben Batches unberührt.
#[tokio::test(start_paused = true)]
async fn test_group_commit_follower_timeout_preserves_other_followers() {
    let tmp = TempDir::new().expect("temp dir");
    let (leader, early, late) = (TxId::new(10), TxId::new(11), TxId::new(12));
    let storage = open_with_keys(
        &tmp,
        &[(leader, b"k_l"), (early, b"k_early"), (late, b"k_late")],
    )
    .await;

    let hold = storage.hold_group_commit_linger();
    let mut handles = spawn_batch(&storage, &[leader, early]).await;
    while storage.queued_followers() < 1 {
        tokio::task::yield_now().await;
    }
    // `early` ist 60 ms älter als `late` und läuft als einziger ab.
    tokio::time::advance(Duration::from_millis(60)).await;
    handles.extend(spawn_batch(&storage, &[late]).await);
    while storage.queued_followers() < 2 {
        tokio::task::yield_now().await;
    }
    tokio::time::advance(Duration::from_millis(50)).await;

    let res_early = handles.remove(1).await.expect("join early");
    assert!(
        matches!(res_early, Err(ContextraError::CommitTimeout { .. })),
        "Expected CommitTimeout, got {res_early:?}"
    );
    assert_eq!(storage.queued_followers(), 1);
    drop(hold);
    for h in handles {
        h.await.expect("join").expect("remaining commits succeed");
    }
    assert!(storage.get(b"k_late").await.expect("get").is_some());
    assert!(storage.get(b"k_early").await.expect("get").is_none());
}
