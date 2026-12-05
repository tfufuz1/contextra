//! # Kompaktierungsoperationen (Ring 1)
//!
//! Integriert die CompactionEngine in den Lebenszyklus des LSM-Speichers.

use super::super::commit::advance_visibility;
use super::super::engine::LsmStorage;
use super::super::guard::LsmState;
use super::super::{MemTable, SstableBuilder, SstableReader, Wal};
use crate::compaction::{retain_key_versions, OutputGuard};
use crate::erasure::pending::PendingDelete;
use crate::erasure::purge_lsm::SealedWal;
use bytes::Bytes;
use contextra_ports::gate::ReadGate;
use contextra_ports::ResourceTracker;
use contextra_types::{ContextraError, Result, TxId, TOMBSTONE_BIT};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use tokio::sync::{Mutex, OwnedMutexGuard};

/// Flushes the active MemTable to an SSTable.
///
/// MUST NOT be called while holding `commit_mutex` (will deadlock).
/// Rotation (WAL swap and MemTable swap) is performed under `commit_mutex` to prevent
/// concurrent sequence allocation races during rotation.
pub(super) async fn flush(storage: &LsmStorage) -> Result<()> {
    crate::lsm::lock_order::operation(async move {
    // Owned, weil der Commit-Abschnitt (WP-T2) die Sperre in seinen Task mitnimmt.
    let flush_lock = Arc::clone(&storage.flush_mutex).lock_owned().await;
    storage.ensure_rollback_complete()?;

    // ── Phase 0: Schnellcheck (Read-Lock, kein I/O) ──────────────────────
    let has_active_memtable = {
        let state = storage.state.read().await;
        if state.memtable.is_empty() && state.immutable_memtables.is_empty() {
            return Ok(());
        }
        !state.memtable.is_empty()
    }; // read lock freigegeben

    // ── Phase 1: Pre-Allokierung der neuen WAL VOR dem Write-Lock ────────
    let new_wal_opt = if has_active_memtable {
        let flush_id = storage.flush_counter.fetch_add(1, Ordering::SeqCst);
        let wal_path = storage
            .config
            .path
            .join(format!("wal-{:020}.log", flush_id));
        let new_wal = open_store_wal(storage, wal_path).await?;
        Some(new_wal)
    } else {
        None
    };

    // ── Phase 2: Atomarer Swap unter commit_mutex und state.write() ──────
    let (to_flush, old_wal_opt, high_water_seq) = {
        let _commit_lock = storage.commit_mutex.lock().await;
        let active_wal = storage.wal.read().await.clone();
        active_wal.repair_abandoned_append().await?;

        let mut state = storage.state.write().await;
        if state.memtable.is_empty() && state.immutable_memtables.is_empty() {
            return Ok(());
        }

        let old_wal_opt = if !state.memtable.is_empty() {
            let new_wal = match new_wal_opt {
                Some(w) => w,
                None => {
                    let flush_id = storage.flush_counter.fetch_add(1, Ordering::SeqCst);
                    let wal_path = storage
                        .config
                        .path
                        .join(format!("wal-{:020}.log", flush_id));
                    open_store_wal(storage, wal_path).await?
                }
            };

            // WP-T2: erst alle Sperren, dann ohne `.await` tauschen. Ein verworfenes
            // `flush` darf die alte MemTable nie ausgehängt zurücklassen.
            let mut sealed = storage.pending_sealed_wals.lock().await;
            let mut wal_guard = storage.wal.write().await;
            let hmac = *wal_guard.last_hmac.lock();

            let old_memtable = std::mem::replace(&mut state.memtable, Arc::new(MemTable::new()));
            let old_wal = std::mem::replace(&mut *wal_guard, Arc::new(new_wal));
            old_wal.sealed.store(true, Ordering::SeqCst);
            sealed.push((old_wal.path().to_path_buf(), hmac));
            state.immutable_memtables.push(old_memtable);
            Some(old_wal)
        } else {
            None
        };

        let to_flush = state.immutable_memtables.clone();
        // Unter `commit_mutex`: alle bisher vergebenen Seqs (auch `TxEnd`-Records, die
        // keinen SSTable-Eintrag erzeugen) liegen in den rotierten WAL-Segmenten.
        let high_water_seq = storage.next_seq_no.load(Ordering::SeqCst).saturating_sub(1);
        (to_flush, old_wal_opt, high_water_seq)
    }; // commit_mutex, state.write, and storage.wal released!

    let count = storage.segment_counter.fetch_add(1, Ordering::Relaxed);
    let seq = storage.next_seq_no.load(Ordering::Relaxed);
    let sst_path =
        storage
            .config
            .path
            .join(format!("sst-{:020}-{:06}.sst", seq, count % 1_000_000));

    // ── Phase 3: Expensive I/O & Atomic Transition ──────────────────────────
    let phase3_res: Result<()> = async {
        let floor_seq = storage.snapshot_registry.min_active_seqno();

        let mut key_map: BTreeMap<Bytes, Vec<(Bytes, u64, u64)>> = BTreeMap::new();

        for mt in &to_flush {
            for (k, v, seq, tx) in mt.iter() {
                key_map.entry(k).or_default().push((v, seq, tx));
            }
        }

        // Räumt die Datei bei Fehler oder Abbruch vor dem Manifest-Commit weg.
        let output_guard =
            OutputGuard::new(Arc::clone(&storage.compaction_engine.vfs), sst_path.clone());

        let mut builder = SstableBuilder::create_with_vfs(
            &sst_path,
            storage.key_manager.clone(),
            Arc::clone(&storage.compaction_engine.vfs),
        )
        .await?
        // Sonst vergäbe ein Neustart nach dem Verwerfen der WAL Seqs erneut (P3).
        .with_max_seq_override(high_water_seq);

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
            versions.sort_by(|a, b| (b.1 & !TOMBSTONE_BIT).cmp(&(a.1 & !TOMBSTONE_BIT)));
            let retained = retain_key_versions(versions, |(_, seq, _)| *seq, floor_seq);
            for (v, seq, tx) in retained {
                builder.add(&k, &v, seq, tx).await?;
            }
        }

        builder
            .finish()
            .await
            .map_err(|e| ContextraError::Storage(format!("SSTable finish failed: {}", e)))?;

        let reader = SstableReader::open_with_vfs(
            &sst_path,
            Arc::clone(&storage.block_cache),
            storage.key_manager.clone(),
            Arc::clone(&storage.compaction_engine.vfs),
        )
        .await
        .map_err(|e| ContextraError::Storage(format!("SSTable open after flush failed: {}", e)))?;

        // === SSTABLE MANIFEST INTEGRATION START ===
        let latest_hmac_opt = {
            let pending = storage.pending_sealed_wals.lock().await;
            // Leere Segmente tragen Null und dürfen keinen echten Anker verdrängen. Ohne
            // Schlüssel (MFW4) wird Null festgehalten: sonst bliebe ein alter MFW3-Anker
            // stehen, dessen Segment es nicht mehr gibt.
            pending
                .iter()
                .rev()
                .map(|(_, hmac)| *hmac)
                .find(|hmac| *hmac != [0u8; 32])
                .or_else(|| {
                    pending
                        .last()
                        .filter(|_| storage.key_manager.is_none())
                        .map(|(_, hmac)| *hmac)
                })
        };

        let mut manifest_entries = vec![crate::manifest::ManifestEntry::Add {
            path: sst_path.clone(),
            max_tx: reader.metadata().max_tx_id,
        }];

        if let Some(hmac) = latest_hmac_opt {
            manifest_entries.push(crate::manifest::ManifestEntry::WalCheckpoint { hmac });
        }

        let commit = FlushCommit {
            _flush_lock: flush_lock,
            catalog_lock: Arc::clone(&storage.catalog_mutex).lock_owned().await,
            manifest: Arc::clone(&storage.manifest),
            manifest_entries,
            output_guard,
            state: Arc::clone(&storage.state),
            sstables: Arc::clone(&storage.sstables),
            reader: Arc::new(reader),
            last_committed_tx: Arc::clone(&storage.last_committed_tx),
            pending_sealed_wals: Arc::clone(&storage.pending_sealed_wals),
            wal: Arc::clone(&storage.wal),
            old_wal: old_wal_opt,
            pending_delete: Arc::clone(storage.erasure.pending_ref()),
            budget: Arc::clone(&storage.budget),
            to_flush,
        };
        // WP-T2: Manifest, Reader-Liste und alte WALs wechseln gemeinsam, auch wenn der
        // Aufrufer verworfen wird; `close()` wartet auf den Task.
        let bytes_freed = storage
            .lifetime
            .spawner()
            .run_to_completion(commit.run())
            .await
            .map_err(|e| ContextraError::Storage(format!("Flush commit task failed: {e}")))??;

        storage
            .budget_tracking_drift_bytes
            .store(0, std::sync::atomic::Ordering::Relaxed);

        // Ohne offene Leser begrenzt der Stand, den neue Leser registrieren; der Sentinel
        // `u64::MAX` würde nichts bereinigen (F4). `high_water_seq` kann durch TxEnd-Records
        // vor `last_applied_seq` liegen und frische Leser fälschlich als veraltet abweisen.
        let readable_seq = storage
            .last_applied_seq
            .load(std::sync::atomic::Ordering::Acquire)
            .min(high_water_seq);
        let prune_bound = storage
            .tx_buffer
            .min_read_snapshot()
            .unwrap_or(readable_seq)
            .min(storage.snapshot_registry.min_active_seqno())
            .min(readable_seq);
        if let Some(ref seq_val) = storage.sequence_log_ssi_validator {
            seq_val.prune_through(prune_bound);
        }

        tracing::info!("Flushed memtable to SSTable: {} bytes", bytes_freed);
        Ok(())
    }
    .await;

    if let Err(ref e) = phase3_res {
        tracing::warn!(
            "Flush Phase 3 failed; old memtable retained in immutable list for continued read availability. WAL on disk is intact. Error: {e}"
        );
    }

    phase3_res
})
    .await
}

/// Besitz aller Teile, die der Commit-Abschnitt eines Flushs gemeinsam ändert (WP-T2).
struct FlushCommit {
    _flush_lock: crate::lsm::lock_order::Ranked<OwnedMutexGuard<()>>,
    catalog_lock: crate::lsm::lock_order::Ranked<OwnedMutexGuard<()>>,
    manifest: Arc<crate::manifest::Manifest>,
    manifest_entries: Vec<crate::manifest::ManifestEntry>,
    output_guard: OutputGuard,
    state: Arc<crate::lsm::lock_order::OrderedRwLock<LsmState>>,
    sstables: Arc<crate::lsm::lock_order::OrderedRwLock<Vec<Arc<SstableReader>>>>,
    reader: Arc<SstableReader>,
    last_committed_tx: Arc<AtomicU64>,
    pending_sealed_wals: Arc<Mutex<Vec<SealedWal>>>,
    wal: Arc<crate::lsm::lock_order::OrderedRwLock<Arc<Wal>>>,
    old_wal: Option<Arc<Wal>>,
    pending_delete: Arc<PendingDelete>,
    budget: Arc<ResourceTracker>,
    to_flush: Vec<Arc<MemTable>>,
}

impl FlushCommit {
    /// Liefert die freigegebenen MemTable-Bytes.
    async fn run(mut self) -> Result<u64> {
        self.output_guard
            .commit_via(&self.manifest, &self.manifest_entries)
            .await?;

        // Atomic transition: remove successfully flushed memtables from immutable memtables and add to SSTables
        let mut state = self.state.write().await;
        let mut sstables = self.sstables.write().await;

        state
            .immutable_memtables
            .retain(|mt| !self.to_flush.iter().any(|tf| Arc::ptr_eq(mt, tf)));

        // last_committed_tx MUSS vor sstables.push() aktualisiert werden — sonst Race-Fenster für parallele Reader, siehe DECISIONS.md ADR-043.
        let sst_max_tx = self.reader.metadata().max_tx_id;
        advance_visibility(&self.last_committed_tx, TxId::new(sst_max_tx));

        sstables.push(Arc::clone(&self.reader));
        sstables.sort_by_key(|sst| sst.metadata().max_seq & !TOMBSTONE_BIT);

        debug_assert!(
            sstables.windows(2).all(|w| match w {
                [a, b] =>
                    (a.metadata().max_seq & !TOMBSTONE_BIT)
                        <= (b.metadata().max_seq & !TOMBSTONE_BIT),
                _ => true,
            }),
            "SSTable list must be sorted by max_seq in ascending order after flush"
        );

        drop(sstables);
        drop(state);
        drop(self.catalog_lock);

        // Delete ALL sealed WAL files whose data was flushed into SSTable (H4b, WP-4.1 PendingDelete)
        {
            let mut pending_guard = self.pending_sealed_wals.lock().await;
            let active_wal_path = {
                let wal_read = self.wal.read().await;
                wal_read.path().to_path_buf()
            };

            let mut to_remove = Vec::new();
            let mut trunc_guards = Vec::new();
            for (wal_path, _) in pending_guard.drain(..) {
                if wal_path != active_wal_path {
                    if let Some(ref old_wal) = self.old_wal {
                        if old_wal.path() == wal_path.as_path() {
                            trunc_guards.push(old_wal.truncate_lock.lock().await);
                        }
                    }
                    let uuid_sidecar =
                        std::path::PathBuf::from(format!("{}.uuid", wal_path.display()));
                    to_remove.push(wal_path);
                    to_remove.push(uuid_sidecar);
                }
            }
            if !to_remove.is_empty() {
                if let Err(e) = self.pending_delete.remove_after_commit(&to_remove).await {
                    tracing::warn!("Pending-delete for sealed WALs deferred: {}", e);
                }
            }
            drop(trunc_guards);
        }

        let bytes_freed: u64 = self.to_flush.iter().map(|mt| mt.size() as u64).sum();
        self.budget.release_memory(bytes_freed);
        Ok(bytes_freed)
    }
}

/// Öffnet ein neues Segment mit den Einstellungen (und Fault-Regeln) dieses Stores.
async fn open_store_wal(storage: &LsmStorage, wal_path: std::path::PathBuf) -> Result<Wal> {
    let wal_config = crate::wal::WalConfig::for_lsm(
        storage.key_manager.clone(),
        storage.config.wal_flusher_window_micros,
    )
    .with_keep_alive(storage.lifetime.keep_alive())
    .with_durability(storage.config.durability_mode);
    #[cfg(feature = "fault-injection")]
    let wal_config = wal_config.with_faults(storage.wal_faults.clone());
    Wal::open_for_lsm_with_config(wal_path, wal_config, Some(storage.wal_telemetry())).await
}
