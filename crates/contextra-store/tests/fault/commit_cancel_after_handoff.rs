//! Abbruch eines Commits **nach** der Übergabe des Batches an den Flusher.
//!
//! Der abgebrochene Batch darf weder die Datenbank unlesbar machen (doppelte Sequenzen,
//! gebrochene HMAC-Kette) noch nach Reopen als halber Zustand erscheinen.

use contextra_ports::StorageEngine;
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_store::wal::Latch;
use contextra_types::TxId;
use std::path::Path;
use std::time::Duration;
use tempfile::tempdir;
use tokio::time::timeout;

#[derive(Clone, Copy)]
enum Next {
    Commit,
    Flush,
    Close,
    /// `rollback_to_tx` auf die abgebrochene Tx selbst, danach ein weiterer Commit.
    Rollback,
    /// `close()` bei leerer MemTable: der Abschluss-Flush hat nichts zu tun.
    CloseEmptyMemtable,
}

fn config(path: &Path, window_micros: u64) -> LsmConfig {
    LsmConfig {
        path: path.to_path_buf(),
        group_commit_window_micros: window_micros,
        ..Default::default()
    }
}

async fn run(window_micros: u64, next: Next) {
    let dir = tempdir().expect("tempdir");
    let storage = LsmStorage::new(config(dir.path(), window_micros))
        .await
        .expect("open");

    let base = TxId::new(1);
    storage.put(base, b"base", b"v1").await.expect("put base");
    storage.commit(base).await.expect("commit base");

    if matches!(next, Next::CloseEmptyMemtable) {
        storage.force_flush().await.expect("flush base");
    }

    let cancelled = TxId::new(2);
    storage
        .put(cancelled, b"cancelled", b"v2")
        .await
        .expect("put cancelled");
    let latch = Latch::new();
    let fault = storage.faults().block_next_sync(latch.clone());
    let res = timeout(Duration::from_millis(100), storage.commit(cancelled)).await;
    assert!(
        res.is_err(),
        "commit must be cancelled while the flusher is blocked"
    );
    latch.release();
    drop(fault);

    match next {
        Next::Commit | Next::Rollback => {
            if matches!(next, Next::Rollback) {
                storage.rollback_to_tx(cancelled).await.expect("rollback");
            }
            let after = TxId::new(3);
            storage
                .put(after, b"after", b"v3")
                .await
                .expect("put after");
            storage.commit(after).await.expect("commit after");
        }
        Next::Flush => storage.force_flush().await.expect("flush"),
        Next::Close | Next::CloseEmptyMemtable => storage.close().await.expect("close"),
    }
    // Ohne `close()` (außer im Close-Fall): sonst entsorgt der Abschluss-Flush das WAL,
    // bevor das Replay es prüfen kann.
    drop(storage);

    let reopened = LsmStorage::new(config(dir.path(), window_micros))
        .await
        .expect("reopen after cancelled commit");
    assert_eq!(
        reopened.get(b"base").await.expect("get").as_deref(),
        Some(b"v1".as_slice())
    );
    if matches!(next, Next::Commit | Next::Rollback) {
        assert_eq!(
            reopened.get(b"after").await.expect("get").as_deref(),
            Some(b"v3".as_slice())
        );
    }
    assert_eq!(reopened.get(b"cancelled").await.expect("get"), None);
}

#[tokio::test]
async fn single_commit_cancel_then_commit_keeps_wal_replayable() {
    run(0, Next::Commit).await;
}

#[tokio::test]
async fn group_commit_cancel_then_commit_keeps_wal_replayable() {
    run(100, Next::Commit).await;
}

#[tokio::test]
async fn single_commit_cancel_then_flush_does_not_resurrect() {
    run(0, Next::Flush).await;
}

#[tokio::test]
async fn single_commit_cancel_then_close_reopens() {
    run(0, Next::Close).await;
}

#[tokio::test]
async fn single_commit_cancel_then_rollback_keeps_wal_replayable() {
    run(0, Next::Rollback).await;
}

#[tokio::test]
async fn single_commit_cancel_then_close_without_pending_data_does_not_resurrect() {
    run(0, Next::CloseEmptyMemtable).await;
}
