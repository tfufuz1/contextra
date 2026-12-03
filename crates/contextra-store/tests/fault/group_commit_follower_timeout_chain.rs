// FILE-CONTEXT
// ZWECK: Testet, dass ein Follower, der per Timeout aus der Group-Commit-Queue ausscheidet, keine HMAC-Kette korrumpiert.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use contextra_ports::StorageEngine;
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_types::TxId;
use std::sync::Arc;
use tempfile::tempdir;

#[tokio::test]
async fn test_follower_timeout_chain_integrity() {
    let dir = tempdir().expect("tempdir");
    let path = dir.path().to_path_buf();

    let config = LsmConfig {
        path: path.clone(),
        group_commit_window_micros: 60_000_000, // nur der Hold beendet den Linger
        tx_timeout: std::time::Duration::from_millis(10), // Short 10ms follower timeout
        ..Default::default()
    };

    let storage = Arc::new(
        LsmStorage::new(config)
            .await
            .expect("LsmStorage creation failed"),
    );

    // Leader Tx 1 starts group commit
    let tx1 = TxId::new(1);
    storage.put(tx1, b"leader_k", b"leader_v").await.unwrap();

    // Follower Tx 2
    let tx2 = TxId::new(2);
    storage
        .put(tx2, b"follower_k", b"follower_v")
        .await
        .unwrap();

    // Der Hold hält den Leader deterministisch im Linger.
    let hold = storage.hold_group_commit_linger();
    let st1 = Arc::clone(&storage);
    let leader_handle = tokio::spawn(async move { st1.commit(tx1).await });
    // Current-Thread-Runtime: der Leader läuft bis zum Linger, bevor der Follower startet.
    tokio::task::yield_now().await;

    let res2 = storage.commit(tx2).await;
    assert!(
        matches!(
            res2,
            Err(contextra_types::ContextraError::CommitTimeout { .. })
        ),
        "Follower must time out while the leader lingers: {res2:?}"
    );
    assert_eq!(storage.queued_followers(), 0, "follower must be withdrawn");
    drop(hold);

    let res1 = leader_handle.await.unwrap();
    assert!(res1.is_ok(), "Leader commit must succeed: {res1:?}");

    // Subsequent Tx 3 commits
    let tx3 = TxId::new(3);
    storage.put(tx3, b"next_k", b"next_v").await.unwrap();
    storage.commit(tx3).await.unwrap();

    // Reopen store to verify WAL replay has NO HMAC chain breakage!
    storage.close().await.unwrap();
    drop(storage);

    let config_reopen = LsmConfig {
        path: path.clone(),
        group_commit_window_micros: 0,
        ..Default::default()
    };
    let storage_reopen = LsmStorage::new(config_reopen)
        .await
        .expect("Reopen storage failed; HMAC chain must be intact despite follower timeout");

    assert_eq!(
        storage_reopen.get(b"leader_k").await.unwrap(),
        Some(bytes::Bytes::from_static(b"leader_v"))
    );
    assert_eq!(
        storage_reopen.get(b"next_k").await.unwrap(),
        Some(bytes::Bytes::from_static(b"next_v"))
    );
}
