//! `SB-32`: Backpressure darf den Store nie dauerhaft blockieren (SPEC §9.1).

use bytes::Bytes;
use contextra_ports::{CommitOutcome, CommitRequest, StagedOp};
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_types::ContextraError;

async fn open(dir: &std::path::Path, max_ram_mb: u64) -> LsmStorage {
    LsmStorage::new(LsmConfig {
        path: dir.to_path_buf(),
        max_ram_mb,
        ..Default::default()
    })
    .await
    .expect("open")
}

async fn put(store: &LsmStorage, key: String, len: usize) -> CommitOutcome {
    store
        .submit_commit(CommitRequest::SubmitBatch {
            ops: vec![StagedOp::KvPut {
                key: Bytes::from(key),
                value: Bytes::from(vec![7u8; len]),
            }],
        })
        .await
}

/// Ohne manuellen `flush()`: 100 MiB bei 38 MiB Schreibanteil.
#[tokio::test]
async fn sb32_writes_beyond_the_budget_wait_for_auto_flush() {
    let dir = tempfile::tempdir().expect("dir");
    let store = open(dir.path(), 128).await;
    for i in 0..100 {
        let out = put(&store, format!("k{i:03}"), 1 << 20).await;
        assert!(matches!(out, CommitOutcome::Committed(_)), "{i}: {out:?}");
    }
    store.close().await.expect("close");
}

/// Passt eine Anfrage nie ins Budget, ist Wiederholen zwecklos.
#[tokio::test]
async fn sb32_request_larger_than_the_write_share_is_invalid_input() {
    let dir = tempfile::tempdir().expect("dir");
    let store = open(dir.path(), 1).await;
    let out = put(&store, "big".into(), 500 * 1024).await;
    assert!(
        matches!(
            out,
            CommitOutcome::Rejected(ContextraError::InvalidInput(_))
        ),
        "{out:?}"
    );
    store.close().await.expect("close");
}

/// Reservierte Schätzung und MemTable-Größe dürfen nicht auseinanderlaufen.
#[tokio::test]
async fn sb32_ledger_returns_to_zero_after_flush() {
    let dir = tempfile::tempdir().expect("dir");
    let store = open(dir.path(), 128).await;
    for i in 0..200 {
        let out = put(&store, format!("k{i:03}"), 10).await;
        assert!(matches!(out, CommitOutcome::Committed(_)), "{out:?}");
    }
    store.force_flush().await.expect("flush");
    assert_eq!(store.budget_ledger().memtable_used(), 0);
    assert_eq!(store.budget_ledger().in_flight_used(), 0);
    store.close().await.expect("close");
}
