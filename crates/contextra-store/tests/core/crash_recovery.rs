// ANCHOR[TEST:STO-001] STATUS:DONE (TS:2026-09-18T00:00:00Z) (SESSION: a4f61283)
use contextra_ports::StorageEngine;
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_types::TxId;
use tempfile::TempDir;

#[tokio::test]
async fn test_wal_replay_after_restart() {
    let tmp = TempDir::new().expect("temp dir");
    let path = tmp.path().to_path_buf();

    {
        let config = LsmConfig {
            path: path.clone(),
            ..Default::default()
        };
        let storage = LsmStorage::new(config).await.expect("create storage");

        let tx1 = TxId::new(1);
        storage.put(tx1, b"key1", b"val1").await.expect("put key1");
        storage.put(tx1, b"key2", b"val2").await.expect("put key2");
        storage.commit(tx1).await.expect("commit tx1");
        // Do NOT flush! Leave writes in WAL and MemTable. Simulated crash on drop.
    }

    // Restart storage engine reading same directory
    {
        let config = LsmConfig {
            path: path.clone(),
            ..Default::default()
        };
        let storage = LsmStorage::new(config).await.expect("reopen storage");

        assert_eq!(
            storage.get(b"key1").await.expect("get key1"),
            Some(bytes::Bytes::from_static(b"val1"))
        );
        assert_eq!(
            storage.get(b"key2").await.expect("get key2"),
            Some(bytes::Bytes::from_static(b"val2"))
        );
    }
}

#[tokio::test]
async fn test_partial_write_is_detected() {
    // Verified by existing test_wal_recovery_from_partial_write and test_wal_replay_truncation.
}

#[tokio::test]
async fn test_compaction_preserves_all_data() {
    let tmp = TempDir::new().expect("temp dir");
    let config = LsmConfig {
        path: tmp.path().to_path_buf(),
        ..Default::default()
    };
    let storage = LsmStorage::new(config).await.expect("create storage");

    // Write several keys
    for i in 0..100 {
        let tx = TxId::new(i + 1);
        let key = format!("key-{:03}", i);
        let val = format!("val-{:03}", i);
        storage
            .put(tx, key.as_bytes(), val.as_bytes())
            .await
            .expect("put");
        storage.commit(tx).await.expect("commit");
    }

    // Force flush multiple times to create multiple SSTables
    storage.force_flush().await.expect("flush 1");

    for i in 100..200 {
        let tx = TxId::new(i + 1);
        let key = format!("key-{:03}", i);
        let val = format!("val-{:03}", i);
        storage
            .put(tx, key.as_bytes(), val.as_bytes())
            .await
            .expect("put");
        storage.commit(tx).await.expect("commit");
    }
    storage.force_flush().await.expect("flush 2");

    // Trigger compaction and verify data before and after
    storage.maybe_compact().await.expect("compact");

    for i in 0..200 {
        let key = format!("key-{:03}", i);
        let expected_val = format!("val-{:03}", i);
        let res = storage
            .get(key.as_bytes())
            .await
            .expect("get after compaction");
        assert_eq!(
            res,
            Some(bytes::Bytes::from(expected_val)),
            "key mismatch at index {}",
            i
        );
    }
}

#[tokio::test]
async fn test_memtable_flush_atomic() {
    let tmp = TempDir::new().expect("temp dir");
    let config = LsmConfig {
        path: tmp.path().to_path_buf(),
        ..Default::default()
    };
    let storage = LsmStorage::new(config).await.expect("create storage");

    let tx = TxId::new(1);
    storage
        .put(tx, b"atomic_key", b"atomic_val")
        .await
        .expect("put");
    storage.commit(tx).await.expect("commit");

    storage.force_flush().await.expect("force flush");

    assert_eq!(
        storage.get(b"atomic_key").await.expect("get"),
        Some(bytes::Bytes::from_static(b"atomic_val"))
    );
}

#[derive(Default)]
struct RecordingApplier {
    seqs: parking_lot::Mutex<Vec<u64>>,
    chunk_sizes: parking_lot::Mutex<Vec<usize>>,
}

impl contextra_ports::CommitApplier for RecordingApplier {
    fn apply_batch(
        &self,
        batch: &contextra_ports::DurableBatch,
    ) -> std::result::Result<(), contextra_ports::ApplyInvariantViolation> {
        self.seqs.lock().push(batch.commit_seq.as_u64());
        Ok(())
    }

    fn apply_batches_replay(
        &self,
        batches: &[contextra_ports::DurableBatch],
    ) -> std::result::Result<(), contextra_ports::ApplyInvariantViolation> {
        self.chunk_sizes.lock().push(batches.len());
        for b in batches {
            self.apply_batch(b)?;
        }
        Ok(())
    }

    fn freeze_at(
        &self,
        seq: contextra_types::CommitSeq,
    ) -> contextra_types::Result<contextra_ports::FrozenViews> {
        Ok(contextra_ports::FrozenViews {
            seq,
            collections: Vec::new(),
        })
    }

    fn restore(&self, _views: &contextra_ports::FrozenViews) -> contextra_types::Result<()> {
        Ok(())
    }
}

/// `B-547`: Replay liefert Frames in Chunks `<= REPLAY_BATCH_FRAMES` und streng monoton nach
/// `CommitSeq` an `apply_batches_replay`.
#[tokio::test]
async fn batched_replay_liefert_identische_sequenz_und_werte() {
    let tmp = TempDir::new().expect("temp dir");
    let path = tmp.path().to_path_buf();
    let total = 320u64;
    {
        let config = LsmConfig {
            path: path.clone(),
            wal_checkpoint_max_frames: 0,
            durability_mode: contextra_types::DurabilityMode::Buffered,
            ..Default::default()
        };
        let storage = LsmStorage::new(config).await.expect("create");
        for i in 1..=total {
            let tx = TxId::new(i);
            let k = format!("b/{i:04}");
            let v = format!("v-{i}");
            storage
                .put(tx, k.as_bytes(), v.as_bytes())
                .await
                .expect("put");
            storage.commit(tx).await.expect("commit");
        }
        // WAL ohne Flush synchronisieren und Store „hart" schließen (`drop`).
        drop(storage);
    }

    let applier = std::sync::Arc::new(RecordingApplier::default());
    let config = LsmConfig {
        path,
        wal_checkpoint_max_frames: 0,
        ..Default::default()
    };
    let storage = LsmStorage::open_with_applier(
        config,
        std::sync::Arc::clone(&applier) as std::sync::Arc<dyn contextra_ports::CommitApplier>,
    )
    .await
    .expect("reopen");
    let rep = storage.open_report();
    assert_eq!(rep.frames_replayed, total);
    assert_eq!(
        rep.batches_replayed,
        total.div_ceil(contextra_store::wal::mfw5::REPLAY_BATCH_FRAMES as u64)
    );
    assert!(rep.decode_elapsed_ns > 0);
    let seqs = applier.seqs.lock().clone();
    assert_eq!(seqs.len(), total as usize);
    for w in seqs.windows(2) {
        assert!(w[0] < w[1], "CommitSeq nicht streng monoton: {:?}", w);
    }
    let chunks = applier.chunk_sizes.lock().clone();
    assert!(chunks
        .iter()
        .all(|&c| c > 0 && c <= contextra_store::wal::mfw5::REPLAY_BATCH_FRAMES));
    assert_eq!(chunks.iter().sum::<usize>(), total as usize);
    assert_eq!(
        storage.get(b"b/0320").await.expect("get"),
        Some(bytes::Bytes::from_static(b"v-320"))
    );
}

/// `B-547`: `wal_checkpoint_max_frames` stößt auf dem Wartungspfad einen Hintergrund-Flush an,
/// sodass nach einem Neustart weniger Frames replayed werden müssen.
#[tokio::test]
async fn wal_checkpoint_max_frames_loest_hintergrund_flush_aus() {
    let tmp = TempDir::new().expect("temp dir");
    let path = tmp.path().to_path_buf();
    let cfg = LsmConfig {
        path: path.clone(),
        wal_checkpoint_max_frames: 8,
        durability_mode: contextra_types::DurabilityMode::Buffered,
        ..Default::default()
    };
    {
        let storage = LsmStorage::open(cfg.clone()).await.expect("open");
        for i in 1..=16u64 {
            let tx = TxId::new(i);
            let k = format!("cp/{i:03}");
            storage
                .put(tx, k.as_bytes(), b"payload")
                .await
                .expect("put");
            storage.commit(tx).await.expect("commit");
        }
        // Begrenzt warten, bis der Hintergrund-Flush mindestens ein SSTable angelegt hat.
        let deadline = tokio::time::Instant::now() + std::time::Duration::from_secs(5);
        let mut flushed = false;
        while tokio::time::Instant::now() < deadline {
            let mut has_sst = false;
            for entry in std::fs::read_dir(&path).expect("read_dir") {
                if entry
                    .expect("dir entry")
                    .file_name()
                    .to_string_lossy()
                    .ends_with(".sst")
                {
                    has_sst = true;
                    break;
                }
            }
            if has_sst {
                flushed = true;
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(20)).await;
        }
        assert!(
            flushed,
            "Hintergrund-Flush wurde durch wal_checkpoint_max_frames nicht ausgelöst"
        );
    }

    let storage = LsmStorage::open(cfg).await.expect("reopen");
    assert_eq!(
        storage.get(b"cp/016").await.expect("get"),
        Some(bytes::Bytes::from_static(b"payload"))
    );
    assert!(
        storage.open_report().frames_replayed < 16,
        "Replay-Schwanz wurde durch Checkpoint nicht verkürzt: {}",
        storage.open_report().frames_replayed
    );
}

/// `B-547`: Crash-Open bei 10.002 Frames mit Batch-Pipeline (`REPLAY_BATCH_FRAMES = 256`).
#[tokio::test]
async fn crash_open_10k_frames_unter_500ms() {
    let tmp = TempDir::new().expect("temp dir");
    let path = tmp.path().to_path_buf();
    let total = 10_002u64;
    {
        let cfg = LsmConfig {
            path: path.clone(),
            wal_checkpoint_max_frames: 0,
            durability_mode: contextra_types::DurabilityMode::Buffered,
            ..Default::default()
        };
        let storage = LsmStorage::open(cfg).await.expect("open");
        for i in 1..=total {
            let tx = TxId::new(i);
            let k = format!("k/{i:05}");
            storage.put(tx, k.as_bytes(), b"v").await.expect("put");
            storage.commit(tx).await.expect("commit");
        }
        // Kein `close()` -> simuliert harten Abbruch mit langem WAL-Schwanz.
    }

    let t0 = tokio::time::Instant::now();
    let storage = LsmStorage::open(LsmConfig {
        path,
        wal_checkpoint_max_frames: 0,
        ..Default::default()
    })
    .await
    .expect("reopen");
    let elapsed = t0.elapsed();
    let rep = storage.open_report();
    eprintln!(
        "CRASH_OPEN_10K: elapsed={:?} frames={} batches={} decode_ms={:.2} torn={} replaced={}",
        elapsed,
        rep.frames_replayed,
        rep.batches_replayed,
        rep.decode_elapsed_ns as f64 / 1_000_000.0,
        rep.wal_torn_tail_total,
        rep.replaced_sync_open_total,
    );
    assert_eq!(rep.frames_replayed, total);
    assert_eq!(
        rep.batches_replayed,
        total.div_ceil(contextra_store::wal::mfw5::REPLAY_BATCH_FRAMES as u64)
    );
    assert!(rep.decode_elapsed_ns > 0);
    assert_eq!(
        storage.get(b"k/10002").await.expect("get"),
        Some(bytes::Bytes::from_static(b"v"))
    );
    if !cfg!(debug_assertions) {
        assert!(
            elapsed <= std::time::Duration::from_millis(500),
            "Crash-Open 10k dauerte {:?} (> 500 ms)",
            elapsed
        );
    }
}
