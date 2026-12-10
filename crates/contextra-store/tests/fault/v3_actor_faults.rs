//! Umfassende `V3`/`V4`/`F1.4`/`F3.2`/`F3.6` Integrationstests für Aktor-Pipeline,
//! `I-6`, `I-7`, `I-8`, `I-12`, `D-88`, `D-89`, `D-90`, `D-92` und `ENOSPC -> ReadOnlyDegraded`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use bytes::Bytes;
use contextra_ports::{
    ApplyInvariantViolation, CommitApplier, CommitOutcome, CommitRequest, DurableBatch,
    FrozenViews, StagedOp, StorageEngine, Vfs, VfsFile, VfsOpenOptions,
};
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_store::manifest::{Manifest, ManifestEntry};
use contextra_store::wal::mfw5::WalCheckpoint;
use contextra_store::{RealFs, StoreIo};
use contextra_types::{CommitSeq, ContextraError, Result as CtxResult, TxId};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tempfile::tempdir;

struct RejectOnSeqApplier(CommitSeq);

impl CommitApplier for RejectOnSeqApplier {
    fn apply_batch(
        &self,
        batch: &DurableBatch,
    ) -> std::result::Result<(), ApplyInvariantViolation> {
        if batch.commit_seq == self.0 {
            return Err(ApplyInvariantViolation {
                seq: batch.commit_seq,
                op_index: 0,
                reason: "injected T-APPLY-2 invariant violation".into(),
            });
        }
        Ok(())
    }

    fn restore(&self, _views: &contextra_ports::FrozenViews) -> contextra_types::Result<()> {
        // Testapplier ohne Segmentstand: Restore bewusst ohne Wirkung.
        Ok(())
    }

    fn freeze_at(&self, seq: CommitSeq) -> CtxResult<FrozenViews> {
        Ok(FrozenViews {
            seq,
            collections: Vec::new(),
        })
    }
}

#[tokio::test]
async fn t_apply_2_invariant_violation_fails_open_with_wal_apply_failed() {
    let dir = tempdir().unwrap();
    let cfg = LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    };

    {
        let s = LsmStorage::open(cfg.clone()).await.unwrap();
        s.put(TxId::new(1), b"k1", b"v1").await.unwrap();
        s.commit(TxId::new(1)).await.unwrap();
        // Absturz ohne close(), damit WAL-Frame 1 im Replay wiederabgespielt wird.
        drop(s);
    }

    // Beim Replay führt `RejectOnSeqApplier(CommitSeq(1))` zu `WalApplyFailed { seq: 1 }`.
    let err =
        LsmStorage::open_with_applier(cfg, Arc::new(RejectOnSeqApplier(CommitSeq::from_wire(1))))
            .await
            .err()
            .expect("T-APPLY-2: must fail");
    assert!(
        matches!(err, ContextraError::WalApplyFailed { seq: 1 }),
        "T-APPLY-2: expected WalApplyFailed {{ seq: 1 }}, got {err:?}"
    );
}

#[tokio::test]
async fn i12_wal_checkpoint_truncation_detected_fail_stop() {
    let dir = tempdir().unwrap();
    let cfg = LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    };
    let s = LsmStorage::open(cfg.clone()).await.unwrap();
    s.put(TxId::new(1), b"k1", b"v1").await.unwrap();
    s.commit(TxId::new(1)).await.unwrap();
    s.flush().await.unwrap();
    drop(s);

    // Füge künstlichen WalCheckpointV5 mit retired_hwm_seq = 999 an -> Replay erreicht nur 1 (< 999).
    let manifest = Manifest::open(&dir.path().join("MANIFEST")).await.unwrap();
    manifest
        .append(&ManifestEntry::WalCheckpointV5(WalCheckpoint {
            min_replay_seg_id: 2,
            min_replay_offset: 24,
            anchor_tag: [0u8; 16],
            retired_hwm_seq: CommitSeq::from_wire(999),
        }))
        .await
        .unwrap();
    drop(manifest);

    let err = LsmStorage::open(cfg)
        .await
        .err()
        .expect("I-12: truncation below retired_hwm_seq must fail-stop");
    assert!(
        matches!(err, ContextraError::WalTruncationDetected { .. }),
        "expected WalTruncationDetected, got {err:?}"
    );
}

#[tokio::test]
async fn d92_rejects_legacy_store_without_touching_directory() {
    let dir = tempdir().unwrap();
    std::fs::write(dir.path().join("SALT"), [0x11u8; 32]).unwrap();
    // Legacy MANIFEST ohne StoreFormat(5)
    std::fs::write(dir.path().join("MANIFEST"), b"MFMN\x01\x00\x00").unwrap();
    std::fs::write(dir.path().join("wal.log"), b"MFW4\x00\x00").unwrap();

    let snapshot_before: BTreeMap<String, Vec<u8>> = std::fs::read_dir(dir.path())
        .unwrap()
        .map(|e| {
            let e = e.unwrap();
            (
                e.file_name().to_string_lossy().into_owned(),
                std::fs::read(e.path()).unwrap(),
            )
        })
        .collect();

    let err = LsmStorage::open(LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    })
    .await
    .err()
    .expect("D-92: must fail");
    assert!(
        matches!(err, ContextraError::UnsupportedStoreVersion { .. }),
        "D-92: expected UnsupportedStoreVersion, got {err:?}"
    );

    let snapshot_after: BTreeMap<String, Vec<u8>> = std::fs::read_dir(dir.path())
        .unwrap()
        .map(|e| {
            let e = e.unwrap();
            (
                e.file_name().to_string_lossy().into_owned(),
                std::fs::read(e.path()).unwrap(),
            )
        })
        .collect();
    assert_eq!(
        snapshot_before, snapshot_after,
        "D-92: rejected legacy directory must remain byte-for-byte untouched"
    );
}

struct EnospcOnSstVfs {
    inner: RealFs,
    armed: AtomicBool,
}

impl Vfs for EnospcOnSstVfs {
    fn open(&self, path: &Path, opts: &VfsOpenOptions) -> CtxResult<Box<dyn VfsFile>> {
        if self.armed.load(Ordering::Acquire)
            && opts.write
            && path.to_string_lossy().contains(".sst")
        {
            return Err(ContextraError::Io(std::io::Error::from_raw_os_error(28)));
        }
        self.inner.open(path, opts)
    }
    fn read(&self, path: &Path) -> CtxResult<Vec<u8>> {
        self.inner.read(path)
    }
    fn write_atomic(&self, path: &Path, data: &[u8]) -> CtxResult<()> {
        self.inner.write_atomic(path, data)
    }
    fn create_dir_all(&self, path: &Path) -> CtxResult<()> {
        self.inner.create_dir_all(path)
    }
    fn remove_file(&self, path: &Path) -> CtxResult<()> {
        self.inner.remove_file(path)
    }
    fn rename(&self, from: &Path, to: &Path) -> CtxResult<()> {
        self.inner.rename(from, to)
    }
    fn exists(&self, path: &Path) -> CtxResult<bool> {
        self.inner.exists(path)
    }
    fn list_dir(&self, path: &Path) -> CtxResult<Vec<String>> {
        self.inner.list_dir(path)
    }
    fn sync_dir(&self, path: &Path) -> CtxResult<()> {
        self.inner.sync_dir(path)
    }
    fn len(&self, path: &Path) -> CtxResult<u64> {
        self.inner.len(path)
    }
}

#[tokio::test]
async fn f14_enospc_on_flush_enters_read_only_degraded_while_reads_and_erase_work() {
    let dir = tempdir().unwrap();
    let vfs = Arc::new(EnospcOnSstVfs {
        inner: RealFs,
        armed: AtomicBool::new(false),
    });
    let storage = LsmStorage::open(LsmConfig {
        path: dir.path().to_path_buf(),
        env: contextra_store::StoreEnv::with_io(StoreIo::new(Arc::clone(&vfs) as Arc<dyn Vfs>)),
        ..Default::default()
    })
    .await
    .unwrap();

    storage
        .put(TxId::new(1), b"k_read", b"v_read")
        .await
        .unwrap();
    storage.commit(TxId::new(1)).await.unwrap();

    // Flush scheitert an ENOSPC (errno 28) -> ReadOnlyDegraded (`I-8`).
    vfs.armed.store(true, Ordering::Release);
    let flush_err = storage.flush().await.expect_err("flush hits ENOSPC");
    assert!(
        matches!(flush_err, ContextraError::ReadOnlyDegraded),
        "expected ReadOnlyDegraded, got {flush_err:?}"
    );
    assert!(storage.is_read_only_degraded());

    // Normale Schreibcommits werden abgewiesen (`Rejected(ReadOnlyDegraded)`),
    // Reads laufen ungestört weiter (`I-8`).
    let write_outcome = storage
        .submit_commit(CommitRequest::SubmitBatch {
            ops: vec![StagedOp::KvPut {
                key: Bytes::from_static(b"k_blocked"),
                value: Bytes::from_static(b"v"),
            }],
        })
        .await;
    assert!(
        matches!(
            write_outcome,
            CommitOutcome::Rejected(ContextraError::ReadOnlyDegraded)
        ),
        "normal write must be rejected in ReadOnlyDegraded: {write_outcome:?}"
    );
    assert_eq!(
        storage.get(b"k_read").await.unwrap().as_deref(),
        Some(b"v_read".as_slice())
    );

    // Auch `delete_only` / `Retire` bleibt in `ReadOnlyDegraded` zulässig (`I-8`, `erase` läuft)!
    let del_outcome = storage
        .submit_commit(CommitRequest::SubmitBatch {
            ops: vec![StagedOp::KvDelete {
                key: Bytes::from_static(b"k_read"),
            }],
        })
        .await;
    assert!(
        matches!(del_outcome, CommitOutcome::Committed(_)),
        "I-8: erase/delete-only commit must still succeed in ReadOnlyDegraded: {del_outcome:?}"
    );
    assert_eq!(storage.get(b"k_read").await.unwrap(), None);
}

#[tokio::test]
async fn v4_fused_flush_persists_time_index_for_restart_without_wal_replay() {
    let dir = tempdir().unwrap();
    let cfg = LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    };
    let s = LsmStorage::open(cfg.clone()).await.unwrap();
    let o1 = s
        .submit_commit(CommitRequest::SubmitBatch {
            ops: vec![StagedOp::KvPut {
                key: Bytes::from_static(b"tv1"),
                value: Bytes::from_static(b"1"),
            }],
        })
        .await;
    assert!(matches!(o1, CommitOutcome::Committed(_)));
    s.flush().await.unwrap();
    let persisted = std::fs::read_dir(dir.path())
        .unwrap()
        .map(Result::unwrap)
        .any(|e| {
            let n = e.file_name();
            let n = n.to_string_lossy();
            n.starts_with("time_index-") && n.ends_with(".bin")
        });
    assert!(
        persisted,
        "Flush muss den TimeIndex als Artefakt persistieren"
    );
    drop(s);

    // Nach Neustart ohne neue WAL-Einträge steht TimeIndex aus `time_index.bin` wieder bereit.
    let reopened = LsmStorage::open(cfg).await.unwrap();
    assert_eq!(reopened.open_report().frames_replayed, 0);
    let future_ts = u64::MAX / 2;
    assert_eq!(
        reopened.resolve_time_at(future_ts),
        Some(CommitSeq::from_wire(1))
    );
}
