// FILE-CONTEXT: Integration test verifying clean rollback and absence of phantom entries on WAL write failure (disk full simulation). (TS: 2026-09-11)

use contextra_ports::StorageEngine;
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_store::wal::{Action, TxMatch};
use contextra_types::TxId;
use tempfile::tempdir;

#[tokio::test]
async fn test_disk_full_during_embedding_write_leaves_no_phantom_state() {
    let dir = tempdir().expect("tempdir creation failed");
    let config = LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    };

    let storage = LsmStorage::new(config.clone())
        .await
        .expect("LsmStorage creation failed");

    // 1. Commit baseline transaction tx1
    let tx1 = TxId::new(1);
    storage
        .put(tx1, b"key_baseline", b"val_baseline")
        .await
        .expect("put tx1 failed");
    storage.commit(tx1).await.expect("commit tx1 failed");

    // Verify baseline key is readable
    assert_eq!(
        storage.get(b"key_baseline").await.expect("get baseline"),
        Some(bytes::Bytes::from_static(b"val_baseline"))
    );

    // 2. Prepare transaction tx2 and activate fault injection simulating disk full / I/O error during WAL append
    let tx2 = TxId::new(2);
    storage
        .put(tx2, b"key_failed_tx", b"val_failed_tx")
        .await
        .expect("put tx2 failed");

    let _append_fault = storage
        .faults()
        .arm(TxMatch::Any, Action::Fail(std::io::ErrorKind::StorageFull));

    // Commit tx2 must fail and poison the handle (I-7 / I-8).
    let commit_res = storage.commit(tx2).await;
    assert!(
        commit_res.is_err(),
        "commit() must fail when WAL append fails due to disk full simulation"
    );
    assert!(
        storage.is_poisoned(),
        "I-7: WAL write failure must irreversibly poison the live handle"
    );

    // (b) Verify MemTable / Storage contains NO phantom entry for the failed transaction
    let val_failed = storage.get(b"key_failed_tx").await.expect("get failed key");
    assert_eq!(
        val_failed, None,
        "MemTable must NOT contain phantom state for failed transaction tx2"
    );

    // (c) Poisoned handle rejects subsequent writes; fresh reopen recovers baseline cleanly.
    let tx3 = TxId::new(3);
    let poisoned_res = match storage.put(tx3, b"key_after_poison", b"v").await {
        Err(e) => Err(e),
        Ok(()) => storage.commit(tx3).await,
    };
    assert!(
        matches!(
            poisoned_res,
            Err(contextra_types::ContextraError::Poisoned { .. })
        ),
        "Poisoned store must reject further writes: {poisoned_res:?}"
    );
    drop(_append_fault);
    drop(storage);

    let reopened = LsmStorage::new(config).await.expect("reopen recovers");
    assert_eq!(
        reopened.get(b"key_baseline").await.expect("get baseline"),
        Some(bytes::Bytes::from_static(b"val_baseline"))
    );
    assert_eq!(
        reopened.get(b"key_failed_tx").await.expect("get failed"),
        None
    );
    assert_eq!(
        reopened.get(b"key_after_poison").await.expect("get after"),
        None
    );
}
