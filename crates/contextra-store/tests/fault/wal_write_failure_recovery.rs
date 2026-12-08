//! Ersetzt `tests/stress/chaos_dropped_write.rs` (Dateirechte + `/proc/self/fd`, wirkungslos als
//! root, `Audit F-26`). Invariante unverändert (`R-4`, SPEC R-10): Ein WAL-Schreibfehler wird
//! gemeldet, verändert den sichtbaren Zustand nicht, vergiftet das Handle dauerhaft; erst ein
//! Reopen schreibt weiter, bereits bestätigte Daten bleiben unversehrt.

use contextra_ports::StorageEngine;
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_store::wal::{Action, TxMatch};
use contextra_types::{ContextraError, PoisonCauseKind, TxId};

#[tokio::test]
async fn wal_write_failure_poisons_and_reopen_recovers() {
    let dir = tempfile::tempdir().unwrap();
    let config = LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    };
    let storage = LsmStorage::new(config.clone()).await.unwrap();

    storage.put(TxId::new(1), b"key1", b"val1").await.unwrap();
    storage.commit(TxId::new(1)).await.unwrap();
    assert_eq!(storage.last_tx_id().await.unwrap(), TxId::new(1));

    let _fault = storage
        .faults()
        .arm(TxMatch::Any, Action::Fail(std::io::ErrorKind::Other));
    storage.put(TxId::new(2), b"key2", b"val2").await.unwrap();
    let err = storage.commit(TxId::new(2)).await.unwrap_err();
    assert!(
        matches!(
            err,
            ContextraError::DurabilityOutcomeUnknown { .. } | ContextraError::Poisoned { .. }
        ),
        "{err:?}"
    );
    assert_eq!(storage.last_tx_id().await.unwrap(), TxId::new(1));
    assert_eq!(storage.get(b"key2").await.unwrap(), None);

    // R-4: das vergiftete Handle erholt sich nie.
    let again = match storage.put(TxId::new(2), b"key2", b"val2").await {
        Err(e) => e,
        Ok(()) => storage.commit(TxId::new(2)).await.unwrap_err(),
    };
    assert!(
        matches!(
            again,
            ContextraError::Poisoned {
                cause: PoisonCauseKind::WriteFailed
            }
        ),
        "{again:?}"
    );
    assert!(
        storage.close().await.is_err(),
        "close muss fail-closed sein"
    );
    drop(storage);

    let storage = LsmStorage::new(config).await.unwrap();
    assert_eq!(
        storage.get(b"key1").await.unwrap().as_deref(),
        Some(b"val1".as_slice())
    );
    storage.put(TxId::new(2), b"key2", b"val2").await.unwrap();
    storage.commit(TxId::new(2)).await.unwrap();
    assert_eq!(storage.last_tx_id().await.unwrap(), TxId::new(2));
    assert_eq!(
        storage.get(b"key2").await.unwrap().as_deref(),
        Some(b"val2".as_slice())
    );
    storage.close().await.unwrap();
}
