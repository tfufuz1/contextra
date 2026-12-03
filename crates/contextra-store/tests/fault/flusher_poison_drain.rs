//! WP-W1 (4c): Im Poison-Zustand darf der Flusher keinen wartenden Befehl unbeantwortet verwerfen.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use contextra_store::wal::{Latch, PreparedBatch, Wal, WalOp};
use contextra_types::TxId;
use std::sync::Arc;

async fn batch(wal: &Wal, seq: u64) -> PreparedBatch {
    let op = WalOp::Put {
        tx_id: TxId::new(seq),
        key: format!("k{seq}").into_bytes(),
        value: b"v".to_vec(),
    };
    wal.prepare_batch(vec![(op, seq)]).await.expect("prepare").0
}

#[tokio::test]
async fn test_scan_queued_behind_rejected_append_is_answered() {
    let tmp = tempfile::tempdir().expect("tempdir");
    let wal = Arc::new(Wal::open(tmp.path().join("wal.log")).await.expect("open"));
    wal.append_batch(batch(&wal, 1).await).await.expect("base");

    let latch = Latch::new();
    let _block = wal.faults().block_next_sync(latch.clone());
    let _fail = wal.faults().fail_next_syncs(1, 5);

    let first = batch(&wal, 2).await;
    let second = batch(&wal, 3).await;
    let guard = wal.lock_truncate().await;
    let ack1 = wal
        .enqueue_append_batch_locked(first, &guard)
        .await
        .expect("enqueue 1");
    latch.entered().await;
    // Beide Befehle warten hinter dem Append, dessen `fsync` gleich fehlschlägt.
    let ack2 = wal
        .enqueue_append_batch_locked(second, &guard)
        .await
        .expect("enqueue 2");
    let scanning = Arc::clone(&wal);
    let scan = tokio::spawn(async move {
        scanning
            .scan_entries_with_callback(u64::MAX, |_, _, _| true)
            .await
    });
    tokio::task::yield_now().await;
    latch.release();

    assert!(ack1.await.expect("ack 1 answered").is_err());
    assert!(ack2.await.expect("ack 2 answered").is_err());
    let scanned = scan.await.expect("join");
    assert!(scanned.is_ok(), "read-only scan was dropped: {scanned:?}");
}
