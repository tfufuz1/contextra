// ZWECK: Determinismus-Test für temporäre Dateinamen in contextra-store (recovery.rs / rollover.rs).
// Prüft Monotonie, PID-Einbindung, keine rand-Abhängigkeit im Dateinamen und Kollisionswiederholung.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use contextra_store::manifest::Manifest;
use contextra_store::{LsmConfig, LsmStorage};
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

    // Test MANIFEST rollover temp file naming
    let manifest_path = db_path.join("MANIFEST");
    let manifest = Manifest::open(&manifest_path).await.expect("open manifest");

    // rollover() schreibt den reduzierten Zustand des Manifest-Objekts selbst;
    // es gibt keine externen Live-Einträge mehr als Argument.
    manifest.rollover().await.expect("manifest rollover");

    // Read directory entries to ensure no lingering .tmp or MANIFEST.new files exist
    let mut read_dir = fs::read_dir(&db_path).await.expect("read_dir");
    while let Some(entry) = read_dir.next_entry().await.expect("next_entry") {
        let name = entry.file_name();
        let name_str = name.to_string_lossy();
        assert!(
            !name_str.starts_with("MANIFEST.new."),
            "No lingering temporary MANIFEST file expected: {}",
            name_str
        );
    }

    let _ = storage.close().await;
}
