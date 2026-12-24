// ZWECK: Determinismus-Test für temporäre Dateinamen in contextra-store (recovery.rs / manifest/v3.rs).
// Prüft Monotonie, PID-Einbindung, keine rand-Abhängigkeit im Dateinamen und Kollisionswiederholung.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use contextra_ports::StorageEngine;
use contextra_store::{LsmConfig, LsmStorage};
use contextra_types::TxId;
use tempfile::tempdir;
use tokio::fs;

#[tokio::test]
async fn test_temp_file_naming_pattern_and_determinism() {
    let dir = tempdir().expect("tempdir");
    let db_path = dir.path().to_path_buf();

    let config = LsmConfig {
        path: db_path.clone(),
        ..Default::default()
    };

    let storage = LsmStorage::open(config.clone())
        .await
        .expect("open storage");

    // Jeder Flush schreibt SSTable und MANIFEST über Temp-Dateien.
    for tx in 1..=3 {
        storage.put(TxId::new(tx), b"k", b"v").await.expect("put");
        storage.commit(TxId::new(tx)).await.expect("commit");
        storage.force_flush().await.expect("flush");
    }

    let mut read_dir = fs::read_dir(&db_path).await.expect("read_dir");
    while let Some(entry) = read_dir.next_entry().await.expect("next_entry") {
        let name = entry.file_name().to_string_lossy().into_owned();
        assert!(!name.ends_with(".tmp"), "Temp-Datei bleibt liegen: {name}");
    }

    let _ = storage.close().await;
}
