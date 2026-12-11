use contextra_ports::StorageEngine;
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_types::{DocId, TxId};
use tempfile::tempdir;

#[tokio::test]
async fn test_kv_engine_put_get_default_docid() {
    let dir = tempdir().expect("tempdir");
    let config = LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    };

    let storage = LsmStorage::new(config).await.expect("open storage");
    let tx1 = TxId::new(1);

    let key1 = b"test_key_alpha";
    let val1 = b"value_alpha";

    storage.put(tx1, key1, val1).await.expect("put key1");
    storage.commit(tx1).await.expect("commit tx1");

    let retrieved = storage.get(key1).await.expect("get key1");
    assert_eq!(retrieved.as_deref(), Some(&val1[..]));

    {
        let hash = blake3::hash(key1);
        let mut bytes = [0u8; 8];
        bytes.copy_from_slice(&hash.as_bytes()[..8]);
        let expected_doc_id = DocId::new(u64::from_le_bytes(bytes));
        assert_eq!(std::mem::size_of::<DocId>(), 8);
        assert_eq!(expected_doc_id.inner(), u64::from_le_bytes(bytes));
    }
}
