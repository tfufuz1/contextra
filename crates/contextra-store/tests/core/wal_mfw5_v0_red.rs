#![allow(
    clippy::disallowed_methods,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
//! `V0` Rot-Tests für `MFW5` und die 3-Wege-Tail-Klassifikation (`D-81`, I-10, I-14).
//!
//! Diese Tests nageln die Defekte des aktuellen `MFW4`-Stands fest und müssen
//! mit der Umsetzung von `V3a`/`V3b` grün werden.

use contextra_ports::StorageEngine;
use contextra_store::lsm::{LsmConfig, LsmStorage, RecoveryPolicy};
use contextra_types::TxId;
use std::path::{Path, PathBuf};
use tempfile::tempdir;

fn wal_files(dir: &Path) -> Vec<(PathBuf, Vec<u8>)> {
    let mut files: Vec<_> = std::fs::read_dir(dir)
        .unwrap()
        .map(|e| e.unwrap().path())
        .filter(|p| p.extension().is_some_and(|e| e == "wal" || e == "log"))
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .is_some_and(|n| n.starts_with("wal"))
        })
        .map(|p| {
            let bytes = std::fs::read(&p).unwrap();
            (p, bytes)
        })
        .filter(|(_, b)| !b.is_empty())
        .collect();
    files.sort();
    files
}

/// Ende der geschriebenen Daten: Das Segment ist auf 1 MiB mit Nullen vorbefüllt, der letzte
/// Frame endet mit `!len` und damit nie auf einem Nullbyte.
fn data_end(bytes: &[u8]) -> usize {
    bytes.iter().rposition(|&b| b != 0).map_or(0, |i| i + 1)
}

async fn write_two_commits(dir: &Path) -> (PathBuf, Vec<u8>, usize) {
    let config = LsmConfig {
        path: dir.to_path_buf(),
        ..Default::default()
    };
    let storage = LsmStorage::new(config).await.unwrap();
    storage.put(TxId::new(1), b"k1", b"val1").await.unwrap();
    storage.commit(TxId::new(1)).await.unwrap();
    let prefix_len = data_end(&wal_files(dir)[0].1);
    storage.put(TxId::new(2), b"k2", b"val2").await.unwrap();
    storage.commit(TxId::new(2)).await.unwrap();
    drop(storage);

    let (path, bytes) = wal_files(dir).remove(0);
    (path, bytes, prefix_len)
}

#[tokio::test]
async fn v0_red_mfw5_new_store_writes_mfw5_header() {
    let dir = tempdir().unwrap();
    let storage = LsmStorage::new(LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    })
    .await
    .unwrap();
    storage.put(TxId::new(1), b"k1", b"v1").await.unwrap();
    storage.commit(TxId::new(1)).await.unwrap();
    drop(storage);

    let files = wal_files(dir.path());
    assert!(!files.is_empty(), "expected at least one WAL segment");
    let (_, bytes) = &files[0];
    assert!(
        bytes.starts_with(b"MFW5"),
        "expected MFW5 magic header, got {:?}",
        &bytes[..bytes.len().min(4)]
    );
}

#[tokio::test]
async fn v0_red_mfw5_ambiguous_tail_quarantines_instead_of_silent_drop() {
    let dir = tempdir().unwrap();
    let (wal_path, mut bytes, prefix_len) = write_two_commits(dir.path()).await;
    assert!(data_end(&bytes) > prefix_len + 8);

    // Beschädige die Payload des letzten (voll gerahmten) Frames — im MFW5-Format ein `Ambiguous`-Tail.
    let last_idx = data_end(&bytes) - 5;
    bytes[last_idx] ^= 0x5A;
    std::fs::write(&wal_path, &bytes).unwrap();

    let storage = LsmStorage::open_with_recovery_policy(
        LsmConfig {
            path: dir.path().to_path_buf(),
            ..Default::default()
        },
        RecoveryPolicy::Quarantine,
    )
    .await
    .unwrap();
    assert_eq!(
        storage.get(b"k1").await.unwrap().as_deref(),
        Some(&b"val1"[..])
    );
    assert!(
        storage.open_report().wal_tail_loss.is_some(),
        "I-10: ambiguous tail recovery must record OpenReport.wal_tail_loss"
    );
    storage.close().await.unwrap();

    let quarantine_dir = dir.path().join("wal.quarantine");
    let entries: Vec<_> = std::fs::read_dir(&quarantine_dir)
        .map(|rd| rd.filter_map(|e| e.ok()).collect())
        .unwrap_or_default();
    assert!(
        !entries.is_empty(),
        "expected ambiguous WAL tail bytes to be quarantined in {}, but directory is missing or empty",
        quarantine_dir.display()
    );
}

#[tokio::test]
async fn v0_red_mfw5_ambiguous_tail_under_fail_policy_errors() {
    let dir = tempdir().unwrap();
    let (wal_path, mut bytes, prefix_len) = write_two_commits(dir.path()).await;
    assert!(data_end(&bytes) > prefix_len + 8);

    let last_idx = data_end(&bytes) - 5;
    bytes[last_idx] ^= 0x5A;
    std::fs::write(&wal_path, &bytes).unwrap();

    let res = LsmStorage::open_with_recovery_policy(
        LsmConfig {
            path: dir.path().to_path_buf(),
            ..Default::default()
        },
        RecoveryPolicy::Fail,
    )
    .await;
    assert!(
        res.is_err(),
        "expected fail-stop error for ambiguous WAL tail under Fail policy, got Ok"
    );
}
