use contextra_ports::StorageEngine;
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_types::TxId;
use tempfile::tempdir;

#[tokio::test]
async fn test_rollback_after_flush() {
    let dir = tempdir().unwrap();
    let config = LsmConfig {
        path: dir.path().to_path_buf(),
        memtable_size_limit: 1024, // Small limit to trigger flush easily
        ..Default::default()
    };

    let storage = LsmStorage::new(config)
        .await
        .expect("Failed to create storage");

    // 1. Insert data in TX 1
    let tx1 = TxId::new(1);
    storage.put(tx1, b"key1", b"val1").await.unwrap();
    storage.commit(tx1).await.unwrap();

    // 2. Insert data in TX 2
    let tx2 = TxId::new(2);
    storage.put(tx2, b"key2", b"val2").await.unwrap();
    storage.commit(tx2).await.unwrap();

    // 3. Force flush to create an SSTable with TX 1 and 2
    storage.force_flush().await.unwrap();

    // 4. Insert data in TX 3
    let tx3 = TxId::new(3);
    storage.put(tx3, b"key3", b"val3").await.unwrap();
    storage.commit(tx3).await.unwrap();

    // 5. Force flush to create another SSTable with TX 3
    storage.force_flush().await.unwrap();

    // Verify all data is there
    assert_eq!(
        storage.get(b"key1").await.unwrap(),
        Some(bytes::Bytes::from_static(b"val1"))
    );
    assert_eq!(
        storage.get(b"key2").await.unwrap(),
        Some(bytes::Bytes::from_static(b"val2"))
    );
    assert_eq!(
        storage.get(b"key3").await.unwrap(),
        Some(bytes::Bytes::from_static(b"val3"))
    );

    // 6. Rollback to TX 2
    storage.rollback_to_tx(tx2).await.unwrap();

    // 7. Verify TX 1 and 2 are still there, but TX 3 is GONE
    assert_eq!(
        storage.get(b"key1").await.unwrap(),
        Some(bytes::Bytes::from_static(b"val1"))
    );
    assert_eq!(
        storage.get(b"key2").await.unwrap(),
        Some(bytes::Bytes::from_static(b"val2"))
    );

    // THIS IS EXPECTED TO FAIL BEFORE THE FIX
    assert_eq!(
        storage.get(b"key3").await.unwrap(),
        None,
        "Data from TX 3 should be gone after rollback to TX 2"
    );
}

/// Überlebende Einträge einer geschnittenen SSTable müssen durabel bleiben: Ihr WAL ist
/// seit dem Flush entsorgt, die MemTable allein überlebt keinen Neustart.
#[tokio::test]
async fn rollback_across_sstable_keeps_survivors_after_reopen() {
    let dir = tempdir().unwrap();
    let config = LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    };
    let storage = LsmStorage::new(config.clone()).await.unwrap();
    for (tx, key) in [(1, b"key1"), (2, b"key2"), (3, b"key3")] {
        storage.put(TxId::new(tx), key, b"val").await.unwrap();
        storage.commit(TxId::new(tx)).await.unwrap();
    }
    storage.force_flush().await.unwrap();

    storage.rollback_to_tx(TxId::new(2)).await.unwrap();
    drop(storage);

    let storage = LsmStorage::new(config).await.unwrap();
    for key in [b"key1", b"key2"] {
        assert_eq!(
            storage.get(key).await.unwrap().as_deref(),
            Some(b"val".as_slice()),
            "bestätigter Schlüssel {key:?} nach Rollback + Neustart verloren"
        );
    }
    assert_eq!(storage.get(b"key3").await.unwrap(), None);
}

/// Bleibt keine SSTable übrig, darf der alte WAL-Stand im Manifest das Öffnen nicht sperren.
#[tokio::test]
async fn rollback_below_all_sstables_keeps_store_openable() {
    let dir = tempdir().unwrap();
    let config = LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    };
    let storage = LsmStorage::new(config.clone()).await.unwrap();
    storage.put(TxId::new(2), b"key2", b"val").await.unwrap();
    storage.commit(TxId::new(2)).await.unwrap();
    storage.force_flush().await.unwrap();

    storage.rollback_to_tx(TxId::new(1)).await.unwrap();
    drop(storage);

    let storage = LsmStorage::new(config).await.unwrap();
    assert_eq!(storage.get(b"key2").await.unwrap(), None);
}
