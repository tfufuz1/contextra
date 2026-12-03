// Testpflicht AK-13 (docs/specs/CONTEXTRA_SPEC_v2.md)

use contextra_store::wal::{Wal, WalConfig, WalFlusherConfig, WalOp};
use contextra_types::TxId;
#[cfg(feature = "fault-injection")]
use std::sync::Arc;
use tempfile::TempDir;
use tokio::fs;
#[cfg(feature = "fault-injection")]
use tokio::time::{timeout, Duration};

#[cfg(feature = "fault-injection")]
#[tokio::test]
async fn test_wal_try_append_backpressure_when_queue_full() {
    let tmp = TempDir::new().expect("temp dir");
    let mut config = WalConfig::default();
    config.flusher_config = WalFlusherConfig {
        batch_window_micros: 0,
        queue_capacity: 1,
    };
    let wal = Wal::open_with_config(tmp.path().join("wal_backpressure.log"), config)
        .await
        .expect("open wal");

    let mut batches = Vec::new();
    for seq in 1..=3u64 {
        let op = WalOp::Put {
            tx_id: TxId::new(seq),
            key: format!("k{seq}").into_bytes(),
            value: b"v".to_vec(),
        };
        let (batch, _) = wal.prepare_batch(vec![(op, seq)]).await.expect("prepare");
        batches.push(batch);
    }
    let mut batches = batches.into_iter();
    let (Some(b1), Some(b2), Some(b3)) = (batches.next(), batches.next(), batches.next()) else {
        panic!("three batches");
    };

    // Flusher mit batch1 vor dem `fsync` anhalten; batch2 füllt den Kanal (Kapazität 1).
    let latch = contextra_store::wal::Latch::new();
    let _hold = wal.faults().block_next_sync(latch.clone());
    let (ack1, ack2) = {
        let guard = wal.lock_truncate().await;
        let ack1 = wal
            .enqueue_append_batch_locked(b1, &guard)
            .await
            .expect("enqueue 1");
        latch.entered().await;
        let ack2 = wal
            .enqueue_append_batch_locked(b2, &guard)
            .await
            .expect("enqueue 2");
        (ack1, ack2)
    };

    let err = wal
        .try_append_batch(b3)
        .await
        .expect_err("full queue must reject")
        .to_string();
    assert!(
        err.contains("WAL queue full (backpressure)"),
        "Error message must indicate backpressure, got: {err}"
    );

    latch.release();
    ack1.await.expect("ack 1").expect("append 1");
    ack2.await.expect("ack 2").expect("append 2");
}

#[cfg(feature = "fault-injection")]
#[tokio::test(flavor = "multi_thread", worker_threads = 2)]
async fn test_wal_append_blocks_until_flusher_frees_capacity() {
    let tmp = TempDir::new().expect("temp dir");
    let wal_path = tmp.path().join("wal_blocking.log");

    let mut config = WalConfig::default();
    config.flusher_config = WalFlusherConfig {
        batch_window_micros: 0,
        queue_capacity: 1,
    };

    let wal = Arc::new(
        Wal::open_with_config(&wal_path, config)
            .await
            .expect("open wal"),
    );

    let (batch1, _) = wal
        .prepare_batch(vec![(
            WalOp::Put {
                tx_id: TxId::new(1),
                key: b"k1".to_vec(),
                value: b"v1".to_vec(),
            },
            1,
        )])
        .await
        .expect("prepare batch 1");

    let (batch2, _) = wal
        .prepare_batch(vec![(
            WalOp::Put {
                tx_id: TxId::new(2),
                key: b"k2".to_vec(),
                value: b"v2".to_vec(),
            },
            2,
        )])
        .await
        .expect("prepare batch 2");

    let (batch3, _) = wal
        .prepare_batch(vec![(
            WalOp::Put {
                tx_id: TxId::new(3),
                key: b"k3".to_vec(),
                value: b"v3".to_vec(),
            },
            3,
        )])
        .await
        .expect("prepare batch 3");

    let (batch4, _) = wal
        .prepare_batch(vec![(
            WalOp::Put {
                tx_id: TxId::new(4),
                key: b"k4".to_vec(),
                value: b"v4".to_vec(),
            },
            4,
        )])
        .await
        .expect("prepare batch 4");

    // Flusher nach dem Schreiben von batch1 und vor dem `fsync` anhalten.
    let latch = contextra_store::wal::Latch::new();
    let _hold = wal.faults().block_next_sync(latch.clone());
    let wal_c1 = Arc::clone(&wal);
    let t1 = tokio::spawn(async move { wal_c1.append_batch(batch1).await });
    latch.entered().await;

    // batch2 füllt den Kanal (Kapazität 1), batch3/4 müssen warten.
    let wal_c2 = Arc::clone(&wal);
    let t2 = tokio::spawn(async move { wal_c2.append_batch(batch2).await });
    let wal_c3 = Arc::clone(&wal);
    let t3 = tokio::spawn(async move { wal_c3.append_batch(batch3).await });
    let wal_c4 = Arc::clone(&wal);
    let mut t4 = tokio::spawn(async move { wal_c4.append_batch(batch4).await });

    let is_still_pending = timeout(Duration::from_millis(100), &mut t4).await.is_err();
    assert!(
        is_still_pending,
        "append_batch on full queue must block until flusher drains capacity"
    );
    latch.release();

    // Await all tasks to complete successfully after flusher processes batches
    let r1 = t1.await.expect("task 1 join");
    let r2 = t2.await.expect("task 2 join");
    let r3 = t3.await.expect("task 3 join");
    let r4 = t4.await.expect("task 4 join");

    assert!(r1.is_ok(), "batch 1 append succeeded");
    assert!(r2.is_ok(), "batch 2 append succeeded");
    assert!(r3.is_ok(), "batch 3 append succeeded");
    assert!(
        r4.is_ok(),
        "batch 4 append succeeded after queue capacity freed"
    );
}

#[tokio::test]
async fn test_wal_confirmed_and_unconfirmed_entries_after_crash_recovery() {
    let tmp = TempDir::new().expect("temp dir");
    let wal_path = tmp.path().join("wal_crash_recovery.log");

    // 1. Confirmed append
    {
        let wal = Wal::open(&wal_path).await.expect("open wal");

        let (confirmed_batch, _) = wal
            .prepare_batch(vec![(
                WalOp::Put {
                    tx_id: TxId::new(100),
                    key: b"confirmed_key".to_vec(),
                    value: b"confirmed_val".to_vec(),
                },
                1,
            )])
            .await
            .expect("prepare confirmed batch");

        // append_batch awaits ack confirmation from flusher
        wal.append_batch(confirmed_batch)
            .await
            .expect("confirmed append must succeed");
    }

    // 2. Simulate crash with unconfirmed trailing write on disk
    let mut file_bytes = fs::read(&wal_path).await.expect("read wal file");
    assert!(
        !file_bytes.is_empty(),
        "WAL file should contain header + confirmed entry"
    );

    // Append corrupted/incomplete trailing bytes simulating an unconfirmed in-flight crash
    file_bytes.extend_from_slice(&[0xFF, 0x00, 0xCA, 0xFE, 0xBA, 0xBE]);
    fs::write(&wal_path, &file_bytes)
        .await
        .expect("write wal with trailing garbage");

    // 3. Re-open WAL and recover
    let wal_recovered = Wal::open(&wal_path).await.expect("reopen wal after crash");

    let mut recovered_entries = Vec::new();
    let file_size = fs::metadata(&wal_path).await.expect("metadata").len();

    wal_recovered
        .scan_entries_with_callback(file_size, |_seq, entry, _pos| {
            recovered_entries.push(entry);
            true
        })
        .await
        .expect("scan entries after crash recovery");

    // 4. Verify confirmed entry is present and unconfirmed trailing noise was safely ignored
    assert_eq!(
        recovered_entries.len(),
        1,
        "Exactly 1 confirmed entry must be recovered"
    );

    if let WalOp::Put { tx_id, key, value } = &recovered_entries[0].op {
        assert_eq!(*tx_id, TxId::new(100));
        assert_eq!(key, b"confirmed_key");
        assert_eq!(value, b"confirmed_val");
    } else {
        panic!("Unexpected op type recovered");
    }
}
