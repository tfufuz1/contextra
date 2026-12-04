//! Sequenznummern dürfen nach Flush/Compaction und Neustart nicht erneut vergeben werden
//! (P3): `TxEnd`-Seqs erzeugen keinen SSTable-Eintrag, und die WAL ist nach dem Flush weg.

use contextra_ports::StorageEngine;
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_types::TxId;
use tempfile::TempDir;

async fn open(dir: &TempDir) -> LsmStorage {
    LsmStorage::new(LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    })
    .await
    .expect("open")
}

#[tokio::test]
async fn reopen_after_flush_and_compaction_never_reuses_sequences() {
    let dir = TempDir::new().expect("tmp");
    let store = open(&dir).await;
    store.pin_checkpoint(0).await.expect("pin");
    for tx in 1..=4u64 {
        store
            .put(TxId::new(tx), b"k", format!("v{tx}").as_bytes())
            .await
            .expect("put");
        store.commit(TxId::new(tx)).await.expect("commit");
        store.force_flush().await.expect("flush");
    }
    let mut store = store;
    for round in 0..2 {
        let before = store.last_seq_no().await.expect("seq");
        let seen = store.get_at_seq(b"k", before).await.expect("get");
        store.wait_shutdown().await;
        drop(store);
        store = open(&dir).await;
        assert_eq!(
            store.last_seq_no().await.expect("seq"),
            before,
            "round {round}"
        );

        let tx = TxId::new(10 + round);
        store.delete(tx, b"k").await.expect("delete");
        store.commit(tx).await.expect("commit");
        assert_eq!(
            store.get_at_seq(b"k", before).await.expect("get"),
            seen,
            "snapshot {before} changed after reopen"
        );
        store.force_flush().await.expect("flush");
        while store.maybe_compact().await.expect("compact") {}
    }
}
