//! Checkpoint-Pins überleben Neustarts (`PINS`), damit der Start-Flush keine gepinnte
//! Historie verwirft.

use contextra_ports::StorageEngine;
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_types::TxId;
use tempfile::{tempdir, TempDir};

async fn open(dir: &TempDir) -> LsmStorage {
    LsmStorage::new(LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    })
    .await
    .expect("open")
}

async fn put(storage: &LsmStorage, tx: u64, value: &[u8]) {
    storage.put(TxId::new(tx), b"k", value).await.expect("put");
    storage.commit(TxId::new(tx)).await.expect("commit");
}

/// Schreibt `old`, pinnt dessen Stand `pins`-mal und liefert die gepinnte Sequenz.
async fn write_and_pin(storage: &LsmStorage, pins: usize) -> u64 {
    put(storage, 1, b"old").await;
    let seq = storage.last_seq_no().await.expect("seq");
    for _ in 0..pins {
        storage.pin_checkpoint(seq).await.expect("pin");
    }
    seq
}

async fn value_at(storage: &LsmStorage, seq: u64) -> Option<Vec<u8>> {
    storage
        .get_at_seq(b"k", seq)
        .await
        .expect("get_at_seq")
        .map(|v| v.to_vec())
}

#[tokio::test]
async fn pinned_history_survives_restart_and_startup_flush() {
    let dir = tempdir().unwrap();
    let storage = open(&dir).await;
    let seq = write_and_pin(&storage, 1).await;
    put(&storage, 2, b"new").await;
    // Ohne `close`: Das WAL bleibt liegen, der Start-Flush verarbeitet beide Versionen.
    drop(storage);

    for _ in 0..2 {
        let storage = open(&dir).await;
        storage.flush().await.expect("flush");
        assert_eq!(value_at(&storage, seq).await.as_deref(), Some(&b"old"[..]));
        storage.close().await.expect("close");
    }
}

#[tokio::test]
async fn pin_count_and_unpin_are_durable() {
    let dir = tempdir().unwrap();
    let storage = open(&dir).await;
    let seq = write_and_pin(&storage, 2).await;
    storage.unpin_checkpoint(seq).await.expect("unpin");
    put(&storage, 2, b"new").await;
    drop(storage);

    let storage = open(&dir).await;
    assert_eq!(value_at(&storage, seq).await.as_deref(), Some(&b"old"[..]));
    storage.unpin_checkpoint(seq).await.expect("unpin");
    storage.close().await.expect("close");
    drop(storage);

    // Ohne Pin darf ein weiterer Flush die alte Version verwerfen.
    let storage = open(&dir).await;
    put(&storage, 3, b"newest").await;
    storage.flush().await.expect("flush");
    storage.maybe_compact().await.expect("compact");
    let pins = std::fs::read(dir.path().join("PINS")).expect("PINS");
    assert_eq!(
        pins.get(5..9),
        Some(&0u32.to_le_bytes()[..]),
        "Pin-Anzahl 0"
    );
}

#[tokio::test]
async fn corrupt_pin_file_fails_open() {
    let dir = tempdir().unwrap();
    let storage = open(&dir).await;
    write_and_pin(&storage, 1).await;
    storage.close().await.expect("close");
    drop(storage);

    let path = dir.path().join("PINS");
    let mut bytes = std::fs::read(&path).expect("PINS");
    *bytes.get_mut(9).expect("Eintrag") ^= 0xff;
    std::fs::write(&path, bytes).unwrap();
    let result = LsmStorage::new(LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    })
    .await;
    let error = result.err().expect("Open trotz beschädigter PINS");
    assert!(error.to_string().contains("PINS"), "{error}");
}

#[tokio::test]
async fn pin_after_close_is_rejected() {
    let dir = tempdir().unwrap();
    let storage = open(&dir).await;
    storage.close().await.expect("close");
    assert!(storage.pin_checkpoint(1).await.is_err());
}
