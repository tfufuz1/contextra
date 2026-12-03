//! # Group-Commit Pipeline (Ring 1)
//!
//! Buendelt parallele Schreibanfragen deterministisch zur Reduktion von fsync-Aufrufen.

use crate::lsm::config::DurabilityMode;
use crate::wal::io::TruncateGuard;
use crate::wal::{PreparedBatch, Wal};
use contextra_types::{Result, TxId};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

#[derive(Clone)]
pub(super) enum StagedCommitOp {
    Put { key: Vec<u8>, value: Vec<u8> },
    Delete { key: Vec<u8> },
}

pub(super) async fn execute_group_commit_append(
    wal: &Wal,
    durability_mode: DurabilityMode,
    all_wal_entries: PreparedBatch,
    prev_hmac: [u8; 32],
    truncate_guard: TruncateGuard<'_>,
    committed_flag: &AtomicBool,
) -> Result<()> {
    match durability_mode {
        DurabilityMode::MemoryOnly => {
            committed_flag.store(true, Ordering::Release);
            drop(truncate_guard);
            Ok(())
        }
        // `Synced`, `Buffered` und unbekannte künftige Modi schreiben das WAL.
        _ => {
            let start_offset = wal.size();
            let append_res = wal
                .append_batch_locked(all_wal_entries, &truncate_guard)
                .await;
            if append_res.is_err() {
                if let Err(rb_err) = wal
                    .rollback_failed_append_locked(&truncate_guard, start_offset, prev_hmac)
                    .await
                {
                    tracing::error!(
                        "Failed to roll back WAL after failed group append_batch: {rb_err}"
                    );
                }
                drop(truncate_guard);
            } else {
                committed_flag.store(true, Ordering::Release);
                drop(truncate_guard);
            }
            append_res
        }
    }
}

pub(super) struct GroupCommitRequest {
    pub(super) tx_id: TxId,
    pub(super) staged_ops: Vec<StagedCommitOp>,
    pub(super) read_set: Option<contextra_mvcc::ReadSet>,
    pub(super) sender: tokio::sync::oneshot::Sender<Result<()>>,
}

pub(super) struct WalQueueGuard(pub(super) Arc<std::sync::atomic::AtomicUsize>);

impl WalQueueGuard {
    pub(super) fn new(counter: Arc<std::sync::atomic::AtomicUsize>) -> Self {
        counter.fetch_add(1, Ordering::Relaxed);
        Self(counter)
    }
}

impl Drop for WalQueueGuard {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::Relaxed);
    }
}

pub(super) struct PendingCommitQueue {
    pub(super) requests: Vec<GroupCommitRequest>,
    pub(super) notify_full: Arc<tokio::sync::Notify>,
    pub(super) committed_flag: Arc<AtomicBool>,
}
