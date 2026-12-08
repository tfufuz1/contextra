//! `V0` Rev. 11 `T-OUT-1` (`D-89`): Flusher-Abbruch nach erfolgreichem `fsync`, vor `ack.send`
//! muss `DurabilityOutcomeUnknown` liefern (nicht `Storage("WAL flusher dropped")`).

use contextra_ports::StorageEngine;
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_types::{ContextraError, DurabilityMode, TxId};

#[tokio::test]
#[ignore = "V3: S-0 Rev.11 T-OUT-1 — wal/io.rs bildet abgerissenen Flusher-Kanal auf Storage statt DurabilityOutcomeUnknown ab (D-89)"]
async fn v0_red_t_out_1_flusher_drop_after_sync_reports_outcome_unknown() {
    let dir = tempfile::tempdir().expect("tempdir");
    let path = dir.path().join("db");

    {
        let storage = LsmStorage::new(LsmConfig {
            path: path.clone(),
            durability_mode: DurabilityMode::Synced,
            ..Default::default()
        })
        .await
        .expect("open");

        let _fault = storage.faults().drop_flusher_after_next_sync();

        storage.put(TxId::new(1), b"k_out_1", b"val_out_1").await.expect("put");
        let err = storage
            .commit(TxId::new(1))
            .await
            .expect_err("flusher drop after fsync must fail commit");

        assert!(
            matches!(err, ContextraError::DurabilityOutcomeUnknown { .. }),
            "T-OUT-1 (D-89): expected DurabilityOutcomeUnknown when flusher drops after fsync, got {err:?}"
        );
    }

    // Nach Neustart muss der vor dem Abbruch gesyncte Schlüssel vorhanden sein:
    let reopened = LsmStorage::new(LsmConfig {
        path,
        durability_mode: DurabilityMode::Synced,
        ..Default::default()
    })
    .await
    .expect("reopen");
    assert_eq!(
        reopened.get(b"k_out_1").await.expect("get").as_deref(),
        Some(b"val_out_1".as_slice()),
        "fsynced key must be durable after reopen"
    );
    reopened.close().await.expect("close");
}
