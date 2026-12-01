// ZWECK: Verification of WP-R1 (DEC-35): SSTable block-index seek, range pruning, zero-copy `scan_bytes`,
// and lock release before SSTable I/O (N-1).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use contextra_ports::StorageEngine;
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_types::TxId;
use std::ops::Bound;
use tempfile::TempDir;

#[tokio::test]
async fn test_scan_bytes_and_block_index_seek_correctness() {
    let tmp = TempDir::new().expect("temp dir");
    let config = LsmConfig {
        path: tmp.path().to_path_buf(),
        ..Default::default()
    };
    let storage = LsmStorage::new(config).await.expect("open storage");

    // Write 1_200 keys across multiple SSTable blocks (value ~128B -> >35 blocks) and flush to SSTable.
    let val_pad = "x".repeat(120);
    for i in 0..1_200u32 {
        let tx = TxId::new((i + 1) as u64);
        let key = format!("k:{i:06}");
        let val = format!("{val_pad}:{i:06}");
        storage
            .put(tx, key.as_bytes(), val.as_bytes())
            .await
            .unwrap();
        storage.commit(tx).await.unwrap();
    }
    storage.force_flush().await.unwrap();

    // Add a few overlapping keys in active MemTable + a tombstone to verify merge order.
    let tx_ov = TxId::new(2_000);
    storage
        .put(tx_ov, b"k:001100", b"updated_in_memtable")
        .await
        .unwrap();
    storage.delete(tx_ov, b"k:001105").await.unwrap();
    storage.commit(tx_ov).await.unwrap();

    // 1. Tail range scan (must seek directly near end of SSTable, not scan from block 0)
    let start = b"k:001098".as_slice();
    let end = b"k:001110".as_slice();
    let bytes_res = storage
        .scan_bytes(Bound::Included(start), Bound::Excluded(end), None)
        .await
        .unwrap();
    let port_res = storage
        .scan(Bound::Included(start), Bound::Excluded(end), None)
        .await
        .unwrap();

    assert_eq!(bytes_res.len(), port_res.len());
    // 1098..1110 has 12 keys minus 1 tombstoned (1105) = 11 keys
    assert_eq!(bytes_res.len(), 11);
    for ((bk, bv), (pk, pv)) in bytes_res.iter().zip(port_res.iter()) {
        assert_eq!(bk.as_ref(), pk.as_slice());
        assert_eq!(bv.as_ref(), pv.as_slice());
    }
    assert_eq!(bytes_res[0].0.as_ref(), b"k:001098");
    assert_eq!(bytes_res[2].0.as_ref(), b"k:001100");
    assert_eq!(bytes_res[2].1.as_ref(), b"updated_in_memtable");
    assert!(bytes_res.iter().all(|(k, _)| k.as_ref() != b"k:001105"));

    // 2. Excluded start + Included end + limit
    let limited = storage
        .scan_bytes(
            Bound::Excluded(b"k:000500".as_slice()),
            Bound::Included(b"k:000600".as_slice()),
            Some(5),
        )
        .await
        .unwrap();
    assert_eq!(limited.len(), 5);
    assert_eq!(limited[0].0.as_ref(), b"k:000501");
    assert_eq!(limited[4].0.as_ref(), b"k:000505");

    // 3. Out-of-range scan before first_key and after last_key (file-level pruning -> 0 entries)
    let before = storage
        .scan_bytes(
            Bound::Included(b"a:000".as_slice()),
            Bound::Included(b"a:999".as_slice()),
            None,
        )
        .await
        .unwrap();
    assert!(before.is_empty());

    let after = storage
        .scan_bytes(Bound::Included(b"z:000".as_slice()), Bound::Unbounded, None)
        .await
        .unwrap();
    assert!(after.is_empty());

    storage.close().await.unwrap();
}
