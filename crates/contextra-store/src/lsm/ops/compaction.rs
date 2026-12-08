//! # Flush- und Compaction-Anbindung (Ring 1)
//!
//! Verschmolzener Flush (`V4`, `I-12`, `F1.4` ENOSPC) über [`FlushBarrier`].

use super::super::engine::LsmStorage;
use super::super::guard::LsmState;
use super::super::{MemTable, SstableBuilder, SstableReader};
use crate::compaction::{retain_key_versions, OutputGuard};
use crate::erasure::pending::PendingDelete;
use crate::wal::mfw5::WalCheckpoint;
use bytes::Bytes;
use contextra_ports::gate::ReadGate;
use contextra_ports::ResourceTracker;
use contextra_types::{CommitSeq, ContextraError, Result, TOMBSTONE_BIT};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::Ordering;
use std::sync::Arc;
use tokio::sync::{Mutex, OwnedMutexGuard};

/// Prüft, ob ein Fehler auf erschöpften Plattenspeicher (`ENOSPC` / `StorageFull`) hinweist (`I-8`).
pub(crate) fn is_enospc_error(err: &ContextraError) -> bool {
    match err {
        ContextraError::Io(io_err) => is_enospc_io(io_err),
        ContextraError::Storage(msg) => {
            let lower = msg.to_ascii_lowercase();
            lower.contains("enospc") || lower.contains("no space left on device")
        }
        _ => false,
    }
}

fn is_enospc_io(io_err: &std::io::Error) -> bool {
    if io_err.kind() == std::io::ErrorKind::StorageFull {
        return true;
    }
    matches!(io_err.raw_os_error(), Some(28) | Some(112))
}

/// Führt eine `FlushBarrier` durch WAL-Writer -> Applier aus und schreibt die eingefrorene
/// MemTable atomar als SSTable samt `WalCheckpointV5` und `FusedFlush` (`V4`, `I-12`).
pub(super) async fn flush(storage: &LsmStorage) -> Result<()> {
    crate::lsm::lock_order::operation(async move {
        let flush_lock = Arc::clone(&storage.flush_mutex).lock_owned().await;

        let is_empty = {
            let state = storage.state.read().await;
            let sealed = storage.sealed_wal_paths.lock().await;
            state.memtable.is_empty() && state.immutable_memtables.is_empty() && sealed.is_empty()
        };
        if is_empty {
            return Ok(());
        }

        let barrier = storage.pipeline.flush_barrier().await?;
        if let Some(ref sealed_path) = barrier.sealed_wal_path {
            storage
                .sealed_wal_paths
                .lock()
                .await
                .push(sealed_path.clone());
        }

        let to_flush = {
            let state = storage.state.read().await;
            state.immutable_memtables.clone()
        };

        let cut_seq = barrier.cut_seq;
        let wal_checkpoint = barrier.wal_checkpoint;
        let time_index_bytes = barrier.time_index_bytes;

        if to_flush.is_empty() {
            let _catalog_lock = storage.catalog_mutex.lock().await;
            let manifest_entries = vec![
                crate::manifest::ManifestEntry::WalCheckpointV5(wal_checkpoint),
                crate::manifest::ManifestEntry::FusedFlush {
                    applied_seq: cut_seq,
                    sst_files: Vec::new(),
                },
            ];
            storage.manifest.append_batch(&manifest_entries).await?;
            cleanup_sealed_wals(&storage.sealed_wal_paths, storage.erasure.pending_ref()).await;
            return Ok(());
        }

        let count = storage.segment_counter.fetch_add(1, Ordering::Relaxed);
        let sst_path = storage.config.path.join(format!(
            "sst-{:020}-{:06}.sst",
            cut_seq.as_u64(),
            count % 1_000_000
        ));

        let phase3_res: Result<()> = build_and_commit_flush_sstable(
            storage,
            flush_lock,
            to_flush,
            sst_path,
            cut_seq,
            wal_checkpoint,
            time_index_bytes,
        )
        .await;

        if let Err(ref err) = phase3_res {
            if is_enospc_error(err) {
                storage.pipeline.set_read_only_degraded(true).await;
                return Err(ContextraError::ReadOnlyDegraded);
            }
            tracing::warn!(
                "Flush failed; frozen memtables retained in memory and WAL intact: {err}"
            );
        }

        phase3_res
    })
    .await
}

#[allow(clippy::too_many_arguments)]
async fn build_and_commit_flush_sstable(
    storage: &LsmStorage,
    flush_lock: crate::lsm::lock_order::Ranked<OwnedMutexGuard<()>>,
    to_flush: Vec<Arc<MemTable>>,
    sst_path: PathBuf,
    cut_seq: CommitSeq,
    wal_checkpoint: WalCheckpoint,
    time_index_bytes: Vec<u8>,
) -> Result<()> {
    let floor_seq = storage.snapshot_registry.min_active_seqno();
    let mut key_map: BTreeMap<Bytes, Vec<(Bytes, u64, u64)>> = BTreeMap::new();
    for mt in &to_flush {
        for (k, v, seq, tx) in mt.iter() {
            key_map.entry(k).or_default().push((v, seq, tx));
        }
    }

    let output_guard =
        OutputGuard::new(Arc::clone(&storage.compaction_engine.vfs), sst_path.clone());

    let mut builder = SstableBuilder::create_with_vfs(
        &sst_path,
        storage.key_manager.clone(),
        Arc::clone(&storage.compaction_engine.vfs),
    )
    .await?
    .with_max_seq_override(cut_seq.as_u64());

    let gate = storage.erasure.gate_ref();
    let filter_opt = if gate.is_active() {
        Some(crate::erasure::purge_lsm::build_filter(
            gate,
            &storage.erasure.collapse_snapshot(),
        ))
    } else {
        None
    };

    for (k, mut versions) in key_map {
        if let Some(ref filter) = filter_opt {
            versions.retain(|(_v, seq, _tx)| {
                filter.decide(
                    k.as_ref(),
                    *seq & !TOMBSTONE_BIT,
                    (*seq & TOMBSTONE_BIT) != 0,
                ) == crate::erasure::filter::Decision::Keep
            });
            if versions.is_empty() {
                continue;
            }
        }
        // Bei gleicher raw_seq (z. B. Put + Delete im selben Batch) zählt der spätere MemTable-Eintrag zuerst.
        versions.reverse();
        versions.sort_by(|a, b| (b.1 & !TOMBSTONE_BIT).cmp(&(a.1 & !TOMBSTONE_BIT)));
        let retained = retain_key_versions(versions, |(_, seq, _)| *seq, floor_seq);
        for (v, seq, tx) in retained {
            builder.add(&k, &v, seq, tx).await?;
        }
    }

    builder.finish().await?;

    let reader = SstableReader::open_with_vfs(
        &sst_path,
        Arc::clone(&storage.block_cache),
        storage.key_manager.clone(),
        Arc::clone(&storage.compaction_engine.vfs),
    )
    .await?;

    if !time_index_bytes.is_empty() {
        let ti_path = storage.config.path.join("time_index.bin");
        let io = storage.config.vfs.clone().unwrap_or_default();
        io.write_atomic(&ti_path, time_index_bytes).await?;
    }

    let manifest_entries = vec![
        crate::manifest::ManifestEntry::Add {
            path: sst_path.clone(),
            max_tx: cut_seq.as_u64(),
        },
        crate::manifest::ManifestEntry::WalCheckpointV5(wal_checkpoint),
        crate::manifest::ManifestEntry::FusedFlush {
            applied_seq: cut_seq,
            sst_files: vec![sst_path],
        },
    ];

    let commit = FlushCommit {
        _flush_lock: flush_lock,
        catalog_lock: Arc::clone(&storage.catalog_mutex).lock_owned().await,
        manifest: Arc::clone(&storage.manifest),
        manifest_entries,
        output_guard,
        state: Arc::clone(&storage.state),
        sstables: Arc::clone(&storage.sstables),
        reader: Arc::new(reader),
        sealed_wal_paths: Arc::clone(&storage.sealed_wal_paths),
        wal_anchor: Arc::clone(&storage.wal_anchor),
        wal_anchor_next: (wal_checkpoint.min_replay_seg_id, wal_checkpoint.anchor_tag),
        pending_delete: Arc::clone(storage.erasure.pending_ref()),
        budget: Arc::clone(&storage.budget),
        budget_ledger: Arc::clone(storage.pipeline.budget()),
        to_flush,
    };

    let bytes_freed = storage
        .lifetime
        .spawner()
        .run_to_completion(commit.run())
        .await
        .map_err(|e| ContextraError::Storage(format!("Flush commit task failed: {e}")))??;

    tracing::info!("Flushed memtable to SSTable: {} bytes", bytes_freed);
    Ok(())
}

async fn cleanup_sealed_wals(
    sealed_wal_paths: &Arc<Mutex<Vec<PathBuf>>>,
    pending_delete: &Arc<PendingDelete>,
) {
    let mut guard = sealed_wal_paths.lock().await;
    if guard.is_empty() {
        return;
    }
    let to_remove: Vec<PathBuf> = guard.drain(..).collect();
    if let Err(e) = pending_delete.remove_after_commit(&to_remove).await {
        tracing::warn!("Pending-delete for sealed MFW5 WALs deferred: {e}");
    }
}

struct FlushCommit {
    _flush_lock: crate::lsm::lock_order::Ranked<OwnedMutexGuard<()>>,
    catalog_lock: crate::lsm::lock_order::Ranked<OwnedMutexGuard<()>>,
    manifest: Arc<crate::manifest::Manifest>,
    manifest_entries: Vec<crate::manifest::ManifestEntry>,
    output_guard: OutputGuard,
    state: Arc<crate::lsm::lock_order::OrderedRwLock<LsmState>>,
    sstables: Arc<crate::lsm::lock_order::OrderedRwLock<Vec<Arc<SstableReader>>>>,
    reader: Arc<SstableReader>,
    sealed_wal_paths: Arc<Mutex<Vec<PathBuf>>>,
    wal_anchor: Arc<parking_lot::Mutex<(u32, [u8; 16])>>,
    wal_anchor_next: (u32, [u8; 16]),
    pending_delete: Arc<PendingDelete>,
    budget: Arc<ResourceTracker>,
    budget_ledger: Arc<crate::budget::BudgetLedger>,
    to_flush: Vec<Arc<MemTable>>,
}

impl FlushCommit {
    async fn run(mut self) -> Result<u64> {
        self.output_guard
            .commit_via(&self.manifest, &self.manifest_entries)
            .await?;

        *self.wal_anchor.lock() = self.wal_anchor_next;

        let mut state = self.state.write().await;
        let mut sstables = self.sstables.write().await;

        state
            .immutable_memtables
            .retain(|mt| !self.to_flush.iter().any(|tf| Arc::ptr_eq(mt, tf)));

        sstables.push(Arc::clone(&self.reader));
        sstables.sort_by_key(|sst| sst.metadata().max_seq & !TOMBSTONE_BIT);

        drop(sstables);
        drop(state);
        drop(self.catalog_lock);

        cleanup_sealed_wals(&self.sealed_wal_paths, &self.pending_delete).await;

        let bytes_freed: u64 = self.to_flush.iter().map(|mt| mt.size() as u64).sum();
        self.budget.release_memory(bytes_freed);
        self.budget_ledger.release_memtable_bytes(bytes_freed);
        Ok(bytes_freed)
    }
}
