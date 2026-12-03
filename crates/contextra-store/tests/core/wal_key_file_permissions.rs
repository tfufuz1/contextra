//! WP-W1 (3): Ein für Gruppe/Welt lesbarer `.wal_integrity_key` wird abgelehnt.

#![cfg(unix)]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use contextra_store::wal::Wal;
use std::os::unix::fs::PermissionsExt;

#[tokio::test]
async fn test_integrity_key_with_loose_permissions_is_rejected() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let wal_path = tmp.path().join("wal.log");
    drop(Wal::open(&wal_path).await.expect("create wal and key"));

    let key = tmp.path().join(".wal_integrity_key");
    let mode = std::fs::metadata(&key).expect("meta").permissions().mode();
    assert_eq!(mode & 0o077, 0, "new key must be private: {mode:o}");

    std::fs::set_permissions(&key, std::fs::Permissions::from_mode(0o644)).expect("chmod");
    let err = match Wal::open(&wal_path).await {
        Ok(_) => panic!("loose key permissions must be rejected"),
        Err(e) => e.to_string(),
    };
    assert!(err.contains("permissions"), "unexpected error: {err}");

    std::fs::set_permissions(&key, std::fs::Permissions::from_mode(0o600)).expect("chmod");
    Wal::open(&wal_path).await.expect("reopen after chmod");
}
