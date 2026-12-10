//! `contextra_types::DurabilityMode` im Store: `Buffered` und Konfigurationsschutz.

use contextra_ports::StorageEngine;
use contextra_store::lsm::{DurabilityMode, LsmConfig, LsmStorage};
use contextra_types::TxId;
use tempfile::tempdir;

#[test]
fn passphrase_is_never_serialized() {
    let config = LsmConfig {
        encryption_passphrase: Some(std::sync::Arc::new(contextra_crypto::SecretString::new(
            "top-secret".to_string(),
        ))),
        ..Default::default()
    };
    let json = serde_json::to_string(&config).unwrap();
    assert!(!json.contains("top-secret") && !json.contains("encryption_passphrase"));
}

/// `Buffered` übersteht einen Prozessabbruch (OS-Cache) und liest nach Neustart alles.
#[tokio::test]
async fn buffered_commits_survive_drop_without_close() {
    let dir = tempdir().unwrap();
    let config = LsmConfig {
        path: dir.path().to_path_buf(),
        durability_mode: DurabilityMode::Buffered,
        ..Default::default()
    };
    let storage = LsmStorage::new(config.clone()).await.unwrap();
    storage.put(TxId::new(1), b"k", b"v").await.unwrap();
    storage.commit(TxId::new(1)).await.unwrap();
    drop(storage);

    let storage = LsmStorage::new(config).await.unwrap();
    assert!(storage.get(b"k").await.unwrap().is_some());
}

/// Ein `fsync`-Fehler beim Append kann nur dort auftreten, wo je Commit gesynct wird.
#[cfg(feature = "fault-injection")]
#[tokio::test]
async fn only_synced_commits_issue_an_append_fsync() {
    for (mode, expect_ok) in [
        (DurabilityMode::Synced, false),
        (DurabilityMode::Buffered, true),
        (DurabilityMode::MemoryOnly, true),
    ] {
        let dir = tempdir().unwrap();
        let storage = LsmStorage::new(LsmConfig {
            path: dir.path().to_path_buf(),
            durability_mode: mode,
            ..Default::default()
        })
        .await
        .unwrap();
        let _fault = storage.faults().fail_next_syncs(1, 5);
        storage.put(TxId::new(1), b"k", b"v").await.unwrap();
        assert_eq!(
            storage.commit(TxId::new(1)).await.is_ok(),
            expect_ok,
            "{mode}"
        );
    }
}
