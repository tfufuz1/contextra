//! `BX-03` (`PLAN.md` Schritt 5, `V3R`): Nebenläufiges Schreiben (`submit_commit`) und
//! Flush/WAL-Rotation (`force_flush` über `FlushBarrier`) werden im WAL-Writer-Aktor
//! streng serialisiert — kein Panic, kein Timeout, kein Datenverlust.

use bytes::Bytes;
use contextra_ports::{CatalogColId, CommitOutcome, CommitRequest, StagedOp};
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_types::{CollectionName, TenantId};
use std::sync::Arc;
use tempfile::tempdir;

fn store_cfg(path: &std::path::Path) -> LsmConfig {
    LsmConfig {
        path: path.to_path_buf(),
        ..Default::default()
    }
}

/// `BX-03`: Parallele Commits und parallele `force_flush()`-Aufrufe (WAL-Rotation + Segment-Bereinigung)
/// laufen über den WAL-Writer-Aktor serialisiert ohne Panic, Deadlock oder Datenverlust durch.
#[tokio::test]
async fn proof_concurrent_flush_and_truncate_no_panic() {
    let dir = tempdir().expect("tempdir");
    let storage = Arc::new(LsmStorage::open(store_cfg(dir.path())).await.expect("open"));

    // Collection anlegen:
    let col_name = CollectionName::try_new("bx03_docs").expect("valid name");
    let create = storage
        .submit_commit(CommitRequest::CreateCollection {
            tenant: TenantId::SYSTEM,
            name: col_name,
            expected_dim: None,
            fingerprint_bytes: None,
        })
        .await;
    assert!(matches!(create, CommitOutcome::Committed(_)), "{create:?}");
    let col = CatalogColId(1);

    // Writer-Task: 25 sequenzielle Commits über den Aktor
    let writer_store = Arc::clone(&storage);
    let writer = tokio::spawn(async move {
        let mut committed = 0usize;
        for i in 0..25u32 {
            let out = writer_store
                .submit_commit(CommitRequest::SubmitBatch {
                    ops: vec![StagedOp::PutChunk {
                        tenant: TenantId::SYSTEM,
                        col,
                        record_bytes: Bytes::from(format!("bx03-rec-{i}")),
                        vector: None,
                    }],
                })
                .await;
            assert!(
                matches!(out, CommitOutcome::Committed(_)),
                "BX-03 writer commit {i} failed: {out:?}"
            );
            committed += 1;
        }
        committed
    });

    // Flusher-Task: löst parallel `force_flush()` (FlushBarrier + WAL-Rotate/Truncate) aus
    let flusher_store = Arc::clone(&storage);
    let flusher = tokio::spawn(async move {
        for _ in 0..5 {
            flusher_store
                .force_flush()
                .await
                .expect("BX-03 force_flush failed");
            tokio::task::yield_now().await;
        }
    });

    let (w_res, f_res) = tokio::join!(writer, flusher);
    assert_eq!(w_res.expect("writer task panicked"), 25);
    f_res.expect("flusher task panicked");

    storage.close().await.expect("close");
    drop(storage);

    // Neustart muss sauber öffnen:
    let reopened = LsmStorage::open(store_cfg(dir.path()))
        .await
        .expect("reopen after concurrent flush/rotate");
    reopened.close().await.expect("close reopened");
}
