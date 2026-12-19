//! # Recovery-Tests (Ring 1)
//!
//! Validiert Neustarts nach simulierten Systemabstuerzen.

use super::*;
use tempfile::TempDir;

#[cfg_attr(miri, ignore = "requires OS fsync")]
#[tokio::test]
async fn recovery_policy_fails_or_quarantines_unmanifested_sstables() {
    let tmp = TempDir::new().expect("temp dir");
    let config = LsmConfig {
        path: tmp.path().to_path_buf(),
        ..Default::default()
    };
    drop(
        LsmStorage::new(config.clone())
            .await
            .expect("create storage"),
    );

    let orphan = tmp.path().join("orphan.sst");
    tokio::fs::write(&orphan, b"unmanifested fixture")
        .await
        .expect("write orphan fixture");
    let failed =
        LsmStorage::open_with_recovery_policy(config.clone(), crate::lsm::RecoveryPolicy::Fail)
            .await;
    assert!(failed.is_err());
    assert!(tokio::fs::try_exists(&orphan).await.unwrap_or(false));

    let storage =
        LsmStorage::open_with_recovery_policy(config, crate::lsm::RecoveryPolicy::Quarantine)
            .await
            .expect("quarantine orphan");
    assert!(!tokio::fs::try_exists(&orphan).await.unwrap_or(false));
    let quarantined = tokio::fs::read_dir(tmp.path().join("quarantine"))
        .await
        .expect("read quarantine directory")
        .next_entry()
        .await
        .expect("read quarantine entry")
        .expect("quarantined file exists");
    assert!(quarantined
        .file_name()
        .to_string_lossy()
        .starts_with("orphan.sst."));
    assert_eq!(storage.erasure_boot_report().orphans.len(), 1);
}

#[tokio::test]
#[cfg_attr(miri, ignore = "requires OS fsync (D-09)")]
async fn test_rollback_to_tx_rejects_past_commit_seq_on_append_only_mfw5() {
    let (storage, _tmp) = test_storage().await;

    // Vor Commits ist >= 0 erlaubt (No-op)
    assert!(storage.rollback_to_tx(TxId::new(999)).await.is_ok());

    let tx1 = TxId::new(1);
    storage.put(tx1, b"key1", b"val1").await.expect("put");
    storage.commit(tx1).await.expect("commit");

    // Ziel-TxId < visible CommitSeq muss abgelehnt werden (kein truncate_epoch auf MFW5)
    let past_res = storage.rollback_to_tx(TxId::new(0)).await;
    assert!(
        matches!(past_res, Err(ContextraError::Transaction(_))),
        "append-only MFW5 WAL must reject rollback_to_tx below visible_seq: {past_res:?}"
    );
    assert_eq!(
        storage.get(b"key1").await.expect("get"),
        Some(bytes::Bytes::from_static(b"val1"))
    );

    // Ziel-TxId >= visible CommitSeq ist ein No-op
    storage
        .rollback_to_tx(TxId::new(1))
        .await
        .expect("current seq rollback is no-op");

    // Uncommittete Transaktion lässt sich weiterhin per rollback(tx) verwerfen
    let tx_uncommitted = TxId::new(2);
    storage.put(tx_uncommitted, b"key2", b"val2").await.unwrap();
    storage.rollback(tx_uncommitted).await.unwrap();
    assert_eq!(storage.get(b"key2").await.expect("get"), None);
}

#[cfg_attr(miri, ignore = "requires OS fsync")]
#[tokio::test]
async fn test_wal_survives_process_restart() {
    let tmp = TempDir::new().expect("temp dir");
    let config = LsmConfig {
        path: tmp.path().to_path_buf(),
        memtable_size_limit: 1024 * 1024,
        max_ram_mb: 64,
        tx_timeout: Duration::from_secs(60),
        compaction: CompactionConfig::default(),
        encryption_passphrase: None,
        ..Default::default()
    };

    {
        let storage = LsmStorage::new(config.clone())
            .await
            .expect("create storage");
        let tx = TxId::new(1);
        storage
            .put(tx, b"persistent_key", b"persistent_val")
            .await
            .expect("put");
        storage.commit(tx).await.expect("commit");
    }

    {
        let storage = LsmStorage::new(config).await.expect("reopen storage");
        let val = storage.get(b"persistent_key").await.expect("get");
        assert_eq!(val, Some(bytes::Bytes::from_static(b"persistent_val")));
    }
}

#[cfg_attr(miri, ignore = "requires OS fsync")]
#[tokio::test]
async fn test_recovery_scan_ignores_and_removes_tmp_files() {
    let tmp = tempfile::TempDir::new().unwrap();
    let corrupt_tmp_path = tmp.path().join("sst-compact-corrupt.sst.tmp");
    tokio::fs::write(&corrupt_tmp_path, b"invalid sst data from crash")
        .await
        .unwrap();

    let config = LsmConfig {
        path: tmp.path().to_path_buf(),
        memtable_size_limit: 1024 * 1024,
        max_ram_mb: 64,
        tx_timeout: std::time::Duration::from_secs(60),
        compaction: CompactionConfig::default(),
        encryption_passphrase: None,
        ..Default::default()
    };

    let storage = LsmStorage::new(config)
        .await
        .expect("LsmStorage startup must succeed");
    assert_eq!(storage.sstables.read().await.len(), 0);

    assert!(
        !corrupt_tmp_path.exists(),
        "Leftover .tmp file must be removed during startup recovery scan"
    );
}

#[cfg_attr(miri, ignore = "requires OS fsync")]
#[tokio::test]
async fn test_startup_flush_before_wal_cleanup() {
    let tmp = TempDir::new().expect("temp dir");
    let config = LsmConfig {
        path: tmp.path().to_path_buf(),
        memtable_size_limit: 1024 * 1024,
        max_ram_mb: 64,
        tx_timeout: Duration::from_secs(60),
        compaction: CompactionConfig::default(),
        encryption_passphrase: None,
        ..Default::default()
    };

    {
        let storage = LsmStorage::new(config.clone())
            .await
            .expect("create initial storage");
        let tx1 = TxId::new(1);
        storage.put(tx1, b"key1", b"val1").await.unwrap();
        storage.commit(tx1).await.unwrap();

        let tx2 = TxId::new(2);
        storage.put(tx2, b"key2", b"val2").await.unwrap();
        storage.commit(tx2).await.unwrap();
    }

    {
        let storage = LsmStorage::new(config.clone())
            .await
            .expect("reopen storage after crash/restart");

        assert_eq!(
            storage.get(b"key1").await.unwrap(),
            Some(bytes::Bytes::from_static(b"val1"))
        );
        assert_eq!(
            storage.get(b"key2").await.unwrap(),
            Some(bytes::Bytes::from_static(b"val2"))
        );

        storage.flush().await.expect("flush replayed WAL entries");
        let stats = storage.stats().await.unwrap();
        assert!(
            stats.num_segments >= 1,
            "Flush after replay must persist replayed WAL entries into SSTable"
        );
    }

    {
        let storage = LsmStorage::new(config)
            .await
            .expect("reopen storage after second crash");
        assert_eq!(
            storage.get(b"key1").await.unwrap(),
            Some(bytes::Bytes::from_static(b"val1"))
        );
        assert_eq!(
            storage.get(b"key2").await.unwrap(),
            Some(bytes::Bytes::from_static(b"val2"))
        );
    }
}

#[cfg_attr(miri, ignore = "requires OS fsync")]
#[tokio::test]
async fn test_wal_uuid_sidecar_cleaned_up_on_startup() {
    let tmp = TempDir::new().expect("temp dir");
    let config = LsmConfig {
        path: tmp.path().to_path_buf(),
        memtable_size_limit: 1024 * 1024,
        max_ram_mb: 64,
        tx_timeout: Duration::from_secs(60),
        compaction: CompactionConfig::default(),
        encryption_passphrase: None,
        ..Default::default()
    };

    {
        let storage = LsmStorage::new(config.clone())
            .await
            .expect("create storage");
        let tx1 = TxId::new(1);
        storage.put(tx1, b"key1", b"val1").await.unwrap();
        storage.commit(tx1).await.unwrap();
        storage.force_flush().await.unwrap();

        let tx2 = TxId::new(2);
        storage.put(tx2, b"key2", b"val2").await.unwrap();
        storage.commit(tx2).await.unwrap();
    }

    let uuid_path = tmp.path().join("wal-00000000000000000000.log.uuid");
    tokio::fs::write(&uuid_path, b"test-uuid-content")
        .await
        .unwrap();
    assert!(
        uuid_path.exists(),
        "Dummy .uuid file must exist before startup cleanup"
    );

    {
        let _storage = LsmStorage::new(config).await.expect("reopen storage");

        assert!(
            !uuid_path.exists(),
            "WAL .uuid sidecar file must be cleaned up during startup recovery"
        );
    }
}

/// `SB-19` (PLAN Schritt 2): Der Block-Cache bekommt seinen Anteil aus `max_ram_mb`
/// (SPEC §11: 25 %), ohne feste Untergrenze darüber.
#[cfg_attr(miri, ignore = "requires OS fsync")]
#[tokio::test]
async fn block_cache_respects_budget() {
    let tmp = TempDir::new().expect("temp dir");
    let config = LsmConfig {
        path: tmp.path().to_path_buf(),
        max_ram_mb: 64,
        ..Default::default()
    };
    let storage = LsmStorage::new(config).await.expect("open");
    let capacity = storage.block_cache_for_test().capacity_bytes();
    assert_eq!(capacity, 16 * 1024 * 1024, "Block-Cache = 25 % von 64 MiB");
}
