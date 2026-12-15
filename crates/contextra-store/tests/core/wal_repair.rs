//! Tests für `repair_wal` mit Verzeichnissperre (`B-39a`, `D-171`).

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use contextra_ports::StorageEngine;
use contextra_store::lsm::DurabilityMode;
use contextra_store::{repair_wal, LsmConfig, LsmStorage, WalTailPolicy};
use contextra_types::{ContextraError, TxId};

#[tokio::test]
async fn repair_wal_lehnt_offene_instanz_mit_already_locked_ab() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = LsmConfig {
        path: dir.path().to_path_buf(),
        durability_mode: DurabilityMode::Synced,
        ..Default::default()
    };
    let store = LsmStorage::open(cfg).await.unwrap();

    let err = repair_wal(dir.path(), None, WalTailPolicy::Quarantine).unwrap_err();
    assert!(
        matches!(err, ContextraError::AlreadyLocked { .. }),
        "Offene Instanz muss AlreadyLocked liefern, nicht {err:?}"
    );

    store.close().await.unwrap();
}

#[tokio::test]
async fn repair_wal_kuerzt_abgerissenen_tail_nach_close_und_liefert_open_report() {
    let dir = tempfile::tempdir().unwrap();
    let cfg = LsmConfig {
        path: dir.path().to_path_buf(),
        durability_mode: DurabilityMode::Synced,
        ..Default::default()
    };
    let store = LsmStorage::open(cfg).await.unwrap();
    let tx = TxId::new(1);
    store.put(tx, b"k1", b"v1").await.unwrap();
    store.commit(tx).await.unwrap();
    drop(store);

    // Nach drop(store) geben Hintergrund-Tasks die Sperre asynchron frei; kurz abwarten.
    for _ in 0..50 {
        if matches!(
            repair_wal(dir.path(), None, WalTailPolicy::Quarantine),
            Err(ContextraError::AlreadyLocked { .. })
        ) {
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        } else {
            break;
        }
    }

    let wal_path = std::fs::read_dir(dir.path())
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| p.extension().and_then(|e| e.to_str()) == Some("wal"))
        .expect("WAL-Segment vorhanden");
    use std::io::Write;
    let mut file = std::fs::OpenOptions::new()
        .append(true)
        .open(&wal_path)
        .unwrap();
    file.write_all(&[0xDE, 0xAD, 0xBE, 0xEF, 0x01, 0x02])
        .unwrap();
    file.sync_all().unwrap();

    let report = repair_wal(dir.path(), None, WalTailPolicy::Quarantine).unwrap();
    assert!(report.frames_replayed >= 1, "{report:?}");
    assert!(report.wal_torn_tail_total >= 1, "{report:?}");
}
