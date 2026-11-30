//! WP-2-Befund: Ein fehlgeschlagener Commit verbraucht Seqs. Der nächste
//! erfolgreiche Commit erzeugt im selben WAL-Segment eine Lücke, die das
//! dichtebasierte Replay beim Neustart ablehnt.

#![cfg(feature = "fault-injection")]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use contextra_ports::StorageEngine;
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_store::wal::FAIL_APPEND_FOR_TX;
use contextra_types::TxId;
use std::sync::atomic::Ordering;
use tempfile::TempDir;

/// Die Fault-Statics sind prozessweit; die Fälle laufen deshalb sequenziell in einem Test.
#[tokio::test]
#[ignore = "offener Befund INV-SEQ-1: Replay verlangt dichte Seqs (docs/ENTSCHEIDUNGEN.md D-26)"]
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
        FAIL_APPEND_FOR_TX.store(u64::MAX, Ordering::SeqCst);
        let failed = storage.commit(TxId::new(2)).await;
        FAIL_APPEND_FOR_TX.store(0, Ordering::SeqCst);
        assert!(failed.is_err(), "injected append failure must surface");

        storage.put(TxId::new(3), b"c", b"3").await.unwrap();
        storage
            .commit(TxId::new(3))
            .await
            .expect("commit c is acknowledged");
        // Crash-Abbild: Stand auf Platte, bevor `close()` die Memtable flusht.
        let image = TempDir::new().unwrap();
        for entry in std::fs::read_dir(dir.path()).unwrap() {
            let entry = entry.unwrap();
            let name = entry.file_name();
            if entry.file_type().unwrap().is_file() && !name.to_string_lossy().ends_with("LOCK") {
                std::fs::copy(entry.path(), image.path().join(name)).unwrap();
            }
        }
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
                reopened.close().await.expect("close");
            }
        }
    }
    assert!(failures.is_empty(), "{failures:#?}");
}
