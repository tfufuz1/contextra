// FILE-CONTEXT: Integration test verifying fsync timeout handling, clean rollback, and intent file recovery. (TS: 2026-09-11)

#![cfg(feature = "fault-injection")]

use contextra_ports::StorageEngine;
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_store::wal::{Action, Latch, TxMatch};
use contextra_types::TxId;
use std::time::Duration;
use tempfile::tempdir;
use tokio::time::timeout;

#[tokio::test]
async fn test_fsync_timeout_triggers_clean_rollback() {
    let dir = tempdir().expect("tempdir creation failed");
    let path = dir.path().to_path_buf();

    let config = LsmConfig {
        path: path.clone(),
        ..Default::default()
    };

    let storage = LsmStorage::new(config)
        .await
        .expect("LsmStorage creation failed");

    // 1. Commit baseline transaction tx1
    let tx1 = TxId::new(1);
    storage
        .put(tx1, b"key_base", b"val_base")
        .await
        .expect("put tx1 failed");
    storage.commit(tx1).await.expect("commit tx1 failed");

    // 2. Stage transaction tx2 and block WAL append via Latch so commit deterministically times out
    let tx2 = TxId::new(2);
    storage
        .put(tx2, b"key_timeout", b"val_timeout")
        .await
        .expect("put tx2 failed");

    let latch = Latch::new();
    let _fault_guard = storage
        .faults()
        .arm(TxMatch::Tx(tx2.inner()), Action::Block(latch.clone()));
    let commit_res = timeout(Duration::from_millis(50), storage.commit(tx2)).await;
    latch.release();

    // (a) Verify timeout occurred
    assert!(
        commit_res.is_err(),
        "commit() wrapped in artificial timeout must time out"
    );

    // Drop current storage handle to simulate restart/recovery
    drop(storage);

    // (b) Reopen storage and verify state consistency and recovery
    let config_reopen = LsmConfig {
        path: path.clone(),
        ..Default::default()
    };
    let storage_reopen = LsmStorage::new(config_reopen)
        .await
        .expect("Reopening LsmStorage must succeed after fsync timeout recovery");

    // Verify baseline key is intact and uncommitted tx2 is absent
    let val_base = storage_reopen
        .get(b"key_base")
        .await
        .expect("get baseline key failed");
    assert_eq!(
        val_base,
        Some(bytes::Bytes::from_static(b"val_base")),
        "Baseline key must remain intact"
    );

    let val_timeout = storage_reopen
        .get(b"key_timeout")
        .await
        .expect("get timeout key failed");
    assert_eq!(
        val_timeout, None,
        "Pre-write blocked and timed-out transaction key must NOT exist after recovery"
    );
}

#[tokio::test]
async fn test_fsync_failure_poisons_handle_and_reopen_reads_verified_prefix() {
    let dir = tempdir().expect("tempdir creation failed");
    let path = dir.path().to_path_buf();

    let storage = LsmStorage::new(LsmConfig {
        path: path.clone(),
        ..Default::default()
    })
    .await
    .expect("LsmStorage creation failed");

    let tx1 = TxId::new(1);
    storage
        .put(tx1, b"key_base", b"val_base")
        .await
        .expect("put tx1 failed");
    storage.commit(tx1).await.expect("commit tx1 failed");

    let _sync_fault = storage.faults().fail_next_syncs(1, libc::EIO);

    let tx2 = TxId::new(2);
    storage
        .put(tx2, b"key_failed", b"val_failed")
        .await
        .expect("put tx2 failed");
    let res2 = storage.commit(tx2).await;
    let err2 = res2.expect_err("commit must fail when WAL fsync fails");
    let err2_msg = err2.to_string();
    assert!(
        err2_msg.contains("fsync") || err2_msg.contains("FsyncFailed"),
        "commit error must report fsync failure, got: {err2_msg}"
    );

    let tx3 = TxId::new(3);
    storage
        .put(tx3, b"key_after", b"val_after")
        .await
        .expect("put tx3 failed");
    let err3 = storage
        .commit(tx3)
        .await
        .expect_err("subsequent commit on poisoned WAL handle must fail");
    let err3_msg = err3.to_string();
    assert!(
        err3_msg.contains("FsyncFailed"),
        "subsequent commit must report irreversible FsyncFailed poison, got: {err3_msg}"
    );

    drop(storage);

    let storage_reopen = LsmStorage::new(LsmConfig {
        path,
        ..Default::default()
    })
    .await
    .expect("reopening LsmStorage after fsync poison must succeed");

    assert_eq!(
        storage_reopen.get(b"key_base").await.expect("get key_base"),
        Some(bytes::Bytes::from_static(b"val_base"))
    );
    // tx2 was written to the WAL before fsync failed (outcome unknown on disk: either
    // persisted with valid HMAC + TxEnd or absent if lost before hitting media).
    let val_failed = storage_reopen
        .get(b"key_failed")
        .await
        .expect("get key_failed");
    assert!(
        val_failed.is_none() || val_failed == Some(bytes::Bytes::from_static(b"val_failed")),
        "key_failed must be either absent or the intact committed value, got: {val_failed:?}"
    );
    assert_eq!(
        storage_reopen
            .get(b"key_after")
            .await
            .expect("get key_after"),
        None
    );
}
