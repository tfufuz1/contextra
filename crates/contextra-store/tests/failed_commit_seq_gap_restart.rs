//! WP-2-Befund: Ein fehlgeschlagener Commit verbraucht Seqs. Der nächste
//! erfolgreiche Commit erzeugt im selben WAL-Segment eine Lücke, die das
//! dichtebasierte Replay beim Neustart ablehnt.

#![cfg(feature = "fault-injection")]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use contextra_ports::StorageEngine;
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_store::wal::{Action, TxMatch};
use contextra_types::{ContextraError, TxId};
use std::sync::Arc;
use tempfile::TempDir;

fn copy_crash_image(src: &std::path::Path) -> TempDir {
    let image = TempDir::new().unwrap();
    for entry in std::fs::read_dir(src).unwrap() {
        let entry = entry.unwrap();
        let name = entry.file_name();
        if entry.file_type().unwrap().is_file() && !name.to_string_lossy().ends_with("LOCK") {
            std::fs::copy(entry.path(), image.path().join(name)).unwrap();
        }
    }
    image
}

/// Nutzt instanzgebundene Fault-Injection (`WalFaults`, DEC-09).
#[tokio::test]
async fn restart_after_failed_commit_keeps_acknowledged_commits() {
    let mut failures = Vec::new();
    for window in [0u64, 500] {
        let dir = TempDir::new().unwrap();
        let config = LsmConfig {
            path: dir.path().to_path_buf(),
            group_commit_window_micros: window,
            ..Default::default()
        };
        let storage = LsmStorage::new(config.clone()).await.expect("create");

        storage.put(TxId::new(1), b"a", b"1").await.unwrap();
        storage.commit(TxId::new(1)).await.expect("commit a");

        storage.put(TxId::new(2), b"b", b"2").await.unwrap();
        let _fault = storage
            .faults()
            .arm(TxMatch::Tx(2), Action::Fail(std::io::ErrorKind::Other));
        let failed = storage.commit(TxId::new(2)).await;
        drop(_fault);
        assert!(failed.is_err(), "injected append failure must surface");

        storage.put(TxId::new(3), b"c", b"3").await.unwrap();
        storage
            .commit(TxId::new(3))
            .await
            .expect("commit c is acknowledged");
        // Crash-Abbild: Stand auf Platte, bevor `close()` die Memtable flusht.
        let image = copy_crash_image(dir.path());
        storage.close().await.expect("close");
        drop(storage);

        let config = LsmConfig {
            path: image.path().to_path_buf(),
            ..config
        };
        match LsmStorage::new(config).await {
            Err(e) => failures.push(format!("window={window}: reopen failed: {e}")),
            Ok(reopened) => {
                for key in [b"a".as_slice(), b"c".as_slice()] {
                    if reopened.get(key).await.expect("get").is_none() {
                        failures.push(format!("window={window}: acknowledged key {key:?} lost"));
                    }
                }
                if reopened.get(b"b").await.expect("get").is_some() {
                    failures.push(format!("window={window}: failed tx key b\"b\" resurrected"));
                }
                reopened.close().await.expect("close");
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[tokio::test]
async fn restart_after_torn_write_rollback_keeps_dense_wal_and_acknowledged_commits() {
    let mut failures = Vec::new();
    for window in [0u64, 500] {
        let dir = TempDir::new().unwrap();
        let config = LsmConfig {
            path: dir.path().to_path_buf(),
            group_commit_window_micros: window,
            ..Default::default()
        };
        let storage = LsmStorage::new(config.clone()).await.expect("create");

        storage.put(TxId::new(1), b"a", b"1").await.unwrap();
        storage.commit(TxId::new(1)).await.expect("commit a");

        storage.put(TxId::new(2), b"b", b"2").await.unwrap();
        let _fault = storage
            .faults()
            .arm(TxMatch::Tx(2), Action::PartialWrite { bytes: 20 });
        let failed = storage.commit(TxId::new(2)).await;
        drop(_fault);
        assert!(failed.is_err(), "torn write must fail commit");

        storage.put(TxId::new(3), b"c", b"3").await.unwrap();
        storage
            .commit(TxId::new(3))
            .await
            .expect("commit c after torn-write recovery must succeed");

        let image = copy_crash_image(dir.path());
        storage.close().await.expect("close");
        drop(storage);

        let reopen_cfg = LsmConfig {
            path: image.path().to_path_buf(),
            ..config
        };
        match LsmStorage::new(reopen_cfg).await {
            Err(e) => failures.push(format!("window={window}: reopen failed: {e}")),
            Ok(reopened) => {
                for key in [b"a".as_slice(), b"c".as_slice()] {
                    if reopened.get(key).await.expect("get").is_none() {
                        failures.push(format!("window={window}: acknowledged key {key:?} lost"));
                    }
                }
                if reopened.get(b"b").await.expect("get").is_some() {
                    failures.push(format!("window={window}: torn tx key b\"b\" resurrected"));
                }
                reopened.close().await.expect("close");
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}

#[tokio::test]
async fn group_commit_ssi_conflict_rejects_follower_without_creating_seq_gap() {
    let dir = TempDir::new().unwrap();
    let config = LsmConfig {
        path: dir.path().to_path_buf(),
        group_commit_window_micros: 50_000,
        ..Default::default()
    };
    let storage = Arc::new(LsmStorage::new(config.clone()).await.expect("create"));

    // Basis-Commit, damit k_a existiert und get_tracked einen Snapshot vor dem Batch registriert.
    storage.put(TxId::new(1), b"k_a", b"init").await.unwrap();
    storage.commit(TxId::new(1)).await.expect("commit init");

    let tx_leader = TxId::new(2);
    let tx_conflict = TxId::new(3);
    let tx_ok = TxId::new(4);

    // Follower tx_conflict liest k_a VOR der Batch-Ausführung.
    let _ = storage.get_tracked(tx_conflict, b"k_a").await.unwrap();
    storage.put(tx_conflict, b"k_b", b"bad").await.unwrap();

    // Leader überschreibt k_a im selben Group-Commit-Batch.
    storage.put(tx_leader, b"k_a", b"new").await.unwrap();
    // Zweiter Follower schreibt unabhängigen Schlüssel k_c.
    storage.put(tx_ok, b"k_c", b"good").await.unwrap();

    let s1 = Arc::clone(&storage);
    let h_leader = tokio::spawn(async move { s1.commit(tx_leader).await });
    tokio::time::sleep(std::time::Duration::from_millis(2)).await;
    let s2 = Arc::clone(&storage);
    let h_conflict = tokio::spawn(async move { s2.commit(tx_conflict).await });
    let s3 = Arc::clone(&storage);
    let h_ok = tokio::spawn(async move { s3.commit(tx_ok).await });

    h_leader.await.unwrap().expect("leader commit");
    let conflict_res = h_conflict.await.unwrap();
    assert!(
        matches!(conflict_res, Err(ContextraError::Conflict(_))),
        "conflicting follower in same group batch must fail with Conflict, got: {conflict_res:?}"
    );
    h_ok.await.unwrap().expect("independent follower commit");

    let image = copy_crash_image(dir.path());
    storage.close().await.expect("close");
    drop(storage);

    let reopened = LsmStorage::new(LsmConfig {
        path: image.path().to_path_buf(),
        ..config
    })
    .await
    .expect("reopen after SSI-rejected follower must succeed without seq gap");

    assert_eq!(
        reopened.get(b"k_a").await.unwrap().as_deref(),
        Some(b"new".as_slice())
    );
    assert_eq!(reopened.get(b"k_b").await.unwrap(), None);
    assert_eq!(
        reopened.get(b"k_c").await.unwrap().as_deref(),
        Some(b"good".as_slice())
    );
    reopened.close().await.expect("close");
}

#[tokio::test]
async fn rollback_to_tx_then_commit_and_restart_has_dense_wal() {
    let dir = TempDir::new().unwrap();
    let config = LsmConfig {
        path: dir.path().to_path_buf(),
        group_commit_window_micros: 0,
        ..Default::default()
    };
    let storage = LsmStorage::new(config.clone()).await.expect("create");

    storage.put(TxId::new(1), b"a", b"1").await.unwrap();
    storage.commit(TxId::new(1)).await.expect("commit 1");

    storage.put(TxId::new(2), b"b", b"2").await.unwrap();
    storage.commit(TxId::new(2)).await.expect("commit 2");

    storage
        .rollback_to_tx(TxId::new(1))
        .await
        .expect("rollback to tx 1");

    storage.put(TxId::new(3), b"c", b"3").await.unwrap();
    storage.commit(TxId::new(3)).await.expect("commit 3");

    let image = copy_crash_image(dir.path());
    storage.close().await.expect("close");
    drop(storage);

    let reopened = LsmStorage::new(LsmConfig {
        path: image.path().to_path_buf(),
        ..config
    })
    .await
    .expect("reopen after rollback_to_tx + commit must succeed without seq gap");

    assert_eq!(
        reopened.get(b"a").await.unwrap().as_deref(),
        Some(b"1".as_slice())
    );
    assert_eq!(reopened.get(b"b").await.unwrap(), None);
    assert_eq!(
        reopened.get(b"c").await.unwrap().as_deref(),
        Some(b"3".as_slice())
    );
    reopened.close().await.expect("close");
}
