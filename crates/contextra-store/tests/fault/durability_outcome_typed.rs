//! WP-L1 / `R-4`: Persistenzfehler sind per `matches!` unterscheidbar.
//! `DurabilityOutcomeUnknown` = Ergebnis offen; `Poisoned` = Handle weist ab, nichts geschrieben.

use contextra_ports::StorageEngine;
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_types::{ContextraError, PoisonCauseKind, TxId};

async fn open(path: std::path::PathBuf) -> LsmStorage {
    LsmStorage::new(LsmConfig {
        path,
        ..Default::default()
    })
    .await
    .expect("open")
}

#[tokio::test]
async fn failed_fsync_reports_unknown_then_poisoned_and_close_fails_closed() {
    let dir = tempfile::tempdir().expect("tempdir");
    let storage = open(dir.path().join("db")).await;
    let _fault = storage.faults().fail_next_syncs(1, libc::EIO);

    storage.put(TxId::new(1), b"a", b"1").await.expect("put");
    let first = storage.commit(TxId::new(1)).await.expect_err("fsync fails");
    assert!(
        matches!(
            first,
            // SPEC R-6: `DurabilityOutcomeUnknown { reason }`; die typisierte
            // Ursache trägt erst das folgende `Poisoned`.
            ContextraError::DurabilityOutcomeUnknown { .. }
        ),
        "{first:?}"
    );

    let second = match storage.put(TxId::new(2), b"b", b"2").await {
        Err(err) => err,
        Ok(()) => storage.commit(TxId::new(2)).await.expect_err("poisoned"),
    };
    assert!(
        matches!(
            second,
            ContextraError::Poisoned {
                cause: PoisonCauseKind::FsyncFailed
            }
        ),
        "{second:?}"
    );

    let closed = storage.close().await.expect_err("close must fail closed");
    assert!(
        matches!(
            closed,
            ContextraError::Poisoned {
                cause: PoisonCauseKind::FsyncFailed
            }
        ),
        "{closed:?}"
    );
}

#[tokio::test]
async fn second_open_is_a_typed_lock_error() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("db");
    let _first = open(path.clone()).await;
    let err = LsmStorage::new(LsmConfig {
        path: path.clone(),
        dir_lock_wait: std::time::Duration::ZERO,
        ..Default::default()
    })
    .await
    .err()
    .expect("second open must fail");
    assert!(
        matches!(err, ContextraError::AlreadyLocked { .. }),
        "{err:?}"
    );
    assert!(path.join(".dirlock").exists());
}
