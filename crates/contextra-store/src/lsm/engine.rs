//! # LSM-Storage Engine (Ring 1)
//!
//! Implementiert [`LsmStorage`] als zentrale Fassade fuer alle Speicheroperationen.

use super::config::LsmConfig;
use super::group_commit::PendingCommitQueue;
use super::guard::LsmState;
use super::observer::{ObserverRegistry, WalObserver};
use super::ops::read;
use crate::compaction::{CompactionEngine, MergeOperator};
use crate::sstable::{BlockCache, SstableReader};
use crate::wal::KeyManager;
use crate::wal::Wal;
use bytes::Bytes;
use contextra_mvcc::{SnapshotRegistry, TxBuffer};
use contextra_ports::{ResourceTracker, StorageEngine};
use contextra_types::{ContextraError, Result, TxId};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

/// Health status of the storage engine.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum StorageHealth {
    Healthy,
    FlushFailing,
    JournalPoisoned,
}

/// Fehlertext für Schreibzugriffe nach `close()` (WP-L1; eigene Variante folgt mit
/// `contextra-types` `WP-03`).
pub const STORE_CLOSED_MSG: &str = "Store ist geschlossen (close()); Schreibzugriff abgewiesen";

/// LSM-Tree based storage engine.
// ANCHOR[contextra-store:LSM-ENG-001]
/// Primaere Schnittstelle fuer den LSM-Baum mit get, put, delete und scan.
pub struct LsmStorage {
    #[cfg(feature = "fault-injection")]
    pub(super) wal_faults: crate::wal::WalFaults,
    pub(super) config: LsmConfig,
    pub(super) key_manager: Option<Arc<KeyManager>>,
    pub(super) state: Arc<crate::lsm::lock_order::OrderedRwLock<LsmState>>,
    /// SSTables stored separately for shared access with compaction engine.
    pub(super) sstables: Arc<crate::lsm::lock_order::OrderedRwLock<Vec<Arc<SstableReader>>>>,
    pub(super) tx_buffer: TxBuffer<(Vec<u8>, Vec<u8>)>,
    pub(super) budget: Arc<ResourceTracker>,
    pub(super) block_cache: Arc<BlockCache>,
    pub(super) wal: Arc<crate::lsm::lock_order::OrderedRwLock<Arc<Wal>>>,
    pub snapshot_registry: Arc<SnapshotRegistry>,
    /// Durable Checkpoint-Pins hinter `pin_checkpoint`/`unpin_checkpoint`.
    pub(super) pins: Arc<super::pins::DurablePins>,
    /// Persistent CompactionEngine instance — retains counter across maybe_compact() calls.
    /// Prevents SSTable name collisions from fresh-counter ad-hoc instantiation (audit H-3).
    pub(super) compaction_engine: Arc<CompactionEngine>,
    pub(super) manifest: Arc<crate::manifest::Manifest>,
    pub(super) next_seq_no: Arc<AtomicU64>,
    pub(super) last_committed_tx: Arc<AtomicU64>,
    pub(super) last_applied_seq: Arc<AtomicU64>,
    pub(super) flush_notify: Arc<tokio::sync::Notify>,
    pub(super) health: Arc<parking_lot::RwLock<StorageHealth>>,
    /// Mutex to serialize commits and prevent snapshot inversion (parallel seq_no holes).
    pub(super) commit_mutex: Arc<crate::lsm::lock_order::OrderedMutex<()>>,
    /// Mutex to serialize flush executions and prevent duplicate SST / double-release races (H4c).
    pub(super) flush_mutex: Arc<crate::lsm::lock_order::OrderedMutex<()>>,
    /// Serializes durable manifest publication with the in-memory SSTable catalog swap.
    pub(super) catalog_mutex: Arc<crate::lsm::lock_order::OrderedMutex<()>>,
    /// Pending sealed WAL files awaiting SST flush and cleanup (H4a + H4b).
    pub(super) pending_sealed_wals:
        Arc<tokio::sync::Mutex<Vec<crate::erasure::purge_lsm::SealedWal>>>,
    /// Verzeichnissperre, Task-Tracker und Abbruch-Token (WP-L1); die Sperre fällt erst,
    /// wenn dieser Store und alle internen Tasks beendet sind.
    pub(super) lifetime: super::lifetime::StoreLifetime,
    /// Fail-closed-Flag (WP-L1): ab `close()` lehnen alle Schreib-APIs ab.
    pub(super) closed: std::sync::atomic::AtomicBool,
    /// Ein Rollback wurde nicht vollendet; nur ein Neustart holt ihn nach.
    pub(super) rollback_incomplete: std::sync::atomic::AtomicBool,
    /// Ergebnis des ersten `close()`; parallele/spätere Aufrufe warten darauf (idempotent).
    pub(super) close_outcome: tokio::sync::OnceCell<bool>,
    pub(super) flush_counter: Arc<AtomicU64>,
    pub(super) segment_counter: Arc<AtomicU64>,
    pub(super) budget_tracking_drift_bytes: std::sync::atomic::AtomicU64,
    /// Rang 250 (`R-5`): synchron (auch in `Drop`), nie über `.await`.
    pub(super) pending_commit_queue: parking_lot::Mutex<Option<PendingCommitQueue>>,
    /// Anzahl Commits zwischen Eintritt in `commit_internal` und Austritt (WP-S10, INV-W1).
    /// Ein Leader wartet nur dann auf Mitfahrer, wenn dieser Wert > 1 ist.
    pub(super) in_flight_commits: std::sync::atomic::AtomicUsize,
    /// Weckt wartende Leader, wenn ein Commit einreiht oder die Commit-Phase verlaesst.
    pub(super) commit_join_notify: tokio::sync::Notify,
    pub(super) wal_queue_depth: Arc<std::sync::atomic::AtomicUsize>,
    pub(super) pressure_rx: tokio::sync::watch::Receiver<crate::system_pressure::SystemPressure>,
    pub(super) intent_locks: parking_lot::Mutex<BTreeMap<Vec<u8>, TxId>>,
    pub(super) observer_registry: ObserverRegistry,
    pub(super) clock: Arc<parking_lot::RwLock<Arc<dyn contextra_ports::Clock>>>,
    pub ssi_validator: Arc<dyn contextra_mvcc::SsiValidator + Send + Sync>,
    pub(super) sequence_log_ssi_validator: Option<Arc<contextra_mvcc::SequenceLogSsiValidator>>,
    pub(super) metrics_sink: Arc<parking_lot::RwLock<Arc<dyn contextra_ports::MetricsSink>>>,
    pub(super) erasure: Arc<crate::erasure::StoreErasureKernel>,
    pub(super) erasure_boot_report: crate::erasure::BootReport,
}

impl Drop for LsmStorage {
    fn drop(&mut self) {
        // Nur Signal: Tasks halten ihren Sperranteil bis zum Ende (kein Unlink, `R-4`).
        self.lifetime.cancel();
    }
}

impl LsmStorage {
    /// Opens or recovers an LSM storage instance with the given configuration.
    ///
    /// # Errors
    /// Gibt `ContextraError::Storage` zurück, falls I/O-Fehler, Verzeichnis-Lock-Konflikte
    /// oder Korruptionen während des Manifest- oder WAL-Replays auftreten.
    ///
    /// # Panics
    /// Panics: keine.
    ///
    /// # Crash
    /// Führt Open-Heal am WAL-Tail durch; stellt den konsistenten Zustand nach Abstürzen wieder her.
    ///
    /// # Concurrency & Performance
    /// Initialisierung blockiert bis zur Freigabe des Verzeichnis-Locks (`DirLock`). Komplexität: $O(N)$
    /// proportional zur Anzahl unkompaktierter WAL-Frames und Manifest-Einträge.
    pub async fn open(config: LsmConfig) -> Result<Self> {
        Self::new_with_merge_operator(config, None).await
    }

    /// Opens or recovers an LSM storage instance with the given configuration and a `MergeOperator`.
    ///
    /// # Errors
    /// Gibt `ContextraError::Storage` zurück bei Initialisierungs-, Format- oder I/O-Fehlern.
    ///
    /// # Panics
    /// Panics: keine.
    ///
    /// # Crash
    /// Validiert bestehende SSTables und stellt WAL-Kettenintegrität über HMAC sicher.
    pub async fn open_with_merge_operator(
        config: LsmConfig,
        merge_operator: Arc<dyn MergeOperator>,
    ) -> Result<Self> {
        Self::new_with_merge_operator(config, Some(merge_operator)).await
    }

    /// Returns a watch receiver for monitoring system pressure levels.
    pub fn pressure_receiver(
        &self,
    ) -> tokio::sync::watch::Receiver<crate::system_pressure::SystemPressure> {
        self.pressure_rx.clone()
    }

    /// Liefert den primären Erasure-Kernel dieses Stores (K-24, §3).
    pub fn erasure_kernel(&self) -> Arc<dyn contextra_ports::ErasureKernel> {
        Arc::clone(&self.erasure) as Arc<dyn contextra_ports::ErasureKernel>
    }

    /// Registriert Version-Collapse-Einträge im Erasure-Kernel (§7.2).
    pub async fn register_erasure_collapse(
        &self,
        id: contextra_types::ErasureId,
        entries: Vec<(Vec<u8>, u64)>,
    ) -> std::result::Result<(), contextra_types::ErasureError> {
        self.erasure.register_collapse(id, entries).await
    }

    /// Notify handle fired while pending-delete paths remain (Löschkette §8).
    pub fn erasure_pending_delete_notify(&self) -> Arc<tokio::sync::Notify> {
        self.erasure.pending_delete_notify()
    }

    /// Liefert den Boot-Bericht des Erasure-Kernels (§5.4).
    pub fn erasure_boot_report(&self) -> crate::erasure::BootReport {
        self.erasure_boot_report.clone()
    }

    /// Signals the background compaction engine to stop.
    pub fn shutdown(&self) {
        self.lifetime.cancel();
    }

    /// Waits for all spawned tasks to shut down fully.
    pub async fn wait_shutdown(&self) {
        self.lifetime.shutdown().await;
    }

    /// `true`, sobald `close()` begonnen hat (WP-L1).
    pub fn is_closed(&self) -> bool {
        self.closed.load(Ordering::SeqCst)
    }

    /// Fail-closed-Prüfung für Schreib-APIs (WP-L1).
    ///
    /// # Errors
    /// `ContextraError::Storage`, wenn der Store geschlossen ist (bis `contextra-types`
    /// `WP-03` eine eigene Variante liefert).
    pub(super) fn ensure_open(&self) -> Result<()> {
        if self.closed.load(Ordering::SeqCst) {
            return Err(ContextraError::Storage(STORE_CLOSED_MSG.into()));
        }
        self.ensure_rollback_complete()
    }

    /// Nach einem nicht vollendeten Rollback darf nichts mehr geschrieben werden: der beim
    /// Neustart nachgeholte Rollback würde später Bestätigtes verwerfen.
    pub(super) fn ensure_rollback_complete(&self) -> Result<()> {
        if self.rollback_incomplete.load(Ordering::SeqCst) {
            return Err(ContextraError::Storage(
                "rollback incomplete: reopen the store to finish it".into(),
            ));
        }
        Ok(())
    }

    /// Zero-copy range scan returning `(Bytes, Bytes)` slices directly from MemTables and cached SSTable blocks (`WP-R1` / `DEC-35`).
    pub async fn scan_bytes(
        &self,
        start: std::ops::Bound<&[u8]>,
        end: std::ops::Bound<&[u8]>,
        limit: Option<usize>,
    ) -> Result<Vec<(bytes::Bytes, bytes::Bytes)>> {
        super::ops::read::scan_bytes(self, start, end, limit).await
    }

    /// Gracefully closes the storage engine, stopping background tasks and flushing active memtable to disk.
    ///
    /// Ablauf (WP-L1): `closed` setzen (neue Schreibzugriffe werden ab sofort abgewiesen) →
    /// laufende Commits abwarten → Hintergrund-Tasks abbrechen und abwarten → MemTable flushen.
    /// Ist das WAL vergiftet (`R-4`, fsyncgate), wird **nicht** geflusht und fail-closed ein
    /// Fehler gemeldet; die Wiederherstellung erfolgt per WAL-Replay beim nächsten `open()`.
    ///
    /// Idempotent: Weitere (auch parallele) Aufrufe warten auf den ersten und liefern `Ok(())`,
    /// wenn er erfolgreich war, sonst erneut einen Fehler.
    ///
    /// # Errors
    /// Gibt `ContextraError::Storage` zurück, falls das WAL vergiftet ist oder beim
    /// abschließenden Flush I/O- oder Fsync-Fehler auftreten.
    ///
    /// # Panics
    /// Panics: keine.
    ///
    /// # Crash
    /// Schreibt und synchronisiert verbleibende MemTable-Inhalte als SSTable auf Platte.
    pub async fn close(&self) -> Result<()> {
        let mut first_error = None;
        let succeeded = *self
            .close_outcome
            .get_or_init(|| async {
                match self.close_once().await {
                    Ok(()) => true,
                    Err(e) => {
                        first_error = Some(e);
                        false
                    }
                }
            })
            .await;
        if let Some(e) = first_error {
            return Err(e);
        }
        if succeeded {
            Ok(())
        } else {
            Err(ContextraError::Storage(
                "close() ist zuvor fehlgeschlagen; Store bleibt fail-closed".into(),
            ))
        }
    }

    async fn close_once(&self) -> Result<()> {
        crate::lsm::lock_order::operation(async move {
            self.closed.store(true, Ordering::SeqCst);
            self.wait_in_flight_commits().await;
            self.wait_shutdown().await;
            // Fail-closed wie bei vergiftetem WAL: kein Flush eines halben Zustands.
            self.ensure_rollback_complete()?;
            let poison = self.wal.read().await.poison_cause();
            if let Some(cause) = poison {
                // Fail-closed: die MemTable wird nicht geflusht; das nächste `open()` stellt
                // per WAL-Replay wieder her (`R-4`).
                tracing::error!(?cause, "close() fail-closed: WAL vergiftet");
                return Err(crate::wal::error::poisoned(cause));
            }
            {
                // Auch bei leerer MemTable (Flush kehrt dann früh zurück) keinen Rest hinterlassen.
                let _commit_lock = self.commit_mutex.lock().await;
                let wal = self.wal.read().await.clone();
                wal.repair_abandoned_append().await?;
            }
            self.flush().await
        })
        .await
    }

    /// Wartet, bis kein Commit mehr in `commit_internal` läuft.
    ///
    /// Gegenstück zu `ops::write::commit_internal`: dort wird `in_flight_commits` **vor** der
    /// `closed`-Prüfung erhöht, hier `closed` **vor** dem Lesen des Zählers gesetzt (beide
    /// `SeqCst`). Damit sieht entweder der Commit `closed == true` oder `close()` den Commit.
    async fn wait_in_flight_commits(&self) {
        loop {
            let notified = self.commit_join_notify.notified();
            tokio::pin!(notified);
            notified.as_mut().enable();
            if self.in_flight_commits.load(Ordering::SeqCst) == 0 {
                return;
            }
            notified.await;
        }
    }

    /// Spawns a background task tracked by this storage instance.
    pub fn spawn_tracked<F>(&self, future: F)
    where
        F: std::future::Future<Output = ()> + Send + 'static,
    {
        self.lifetime.spawn_untethered(future);
    }

    /// Fault-Regeln dieses Stores; sie gelten für jedes WAL-Segment, auch nach Rotation.
    #[cfg(feature = "fault-injection")]
    pub fn faults(&self) -> &crate::wal::WalFaults {
        &self.wal_faults
    }

    /// Hält Group-Commit-Leader im Linger, bis der Guard fällt (oder das Fenster abläuft).
    ///
    /// Der Guard zählt als zusätzlicher laufender Commit; so bilden Tests Batches ohne
    /// Zeitannahmen. `close()` wartet, solange er lebt.
    #[cfg(any(test, feature = "fault-injection", feature = "test-hooks"))]
    pub fn hold_group_commit_linger(&self) -> LingerHold<'_> {
        self.in_flight_commits
            .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
        LingerHold(self)
    }

    /// Anzahl der Follower in der aktuell offenen Group-Commit-Queue.
    #[cfg(any(test, feature = "fault-injection", feature = "test-hooks"))]
    pub fn queued_followers(&self) -> usize {
        crate::lsm::lock_order::ranked(crate::lsm::lock_order::RANK_PENDING_COMMIT_QUEUE, || {
            self.pending_commit_queue.lock()
        })
        .as_ref()
        .map_or(0, |q| q.requests.len())
    }

    /// Returns the accumulated total memory budget tracking drift in bytes caused by
    /// unbudgeted memtable puts during commit when memory limit was exceeded.
    pub fn budget_tracking_drift_bytes(&self) -> u64 {
        self.budget_tracking_drift_bytes
            .load(std::sync::atomic::Ordering::Relaxed)
    }

    /// Maximum threshold for surviving entries during rollback below which entries are retained in memtable
    /// instead of creating a new SSTable (M-4 optimization).
    pub const ROLLBACK_INLINE_THRESHOLD_ENTRIES: usize = 1;

    /// Registers a new WAL observer.
    pub fn register_observer(&self, observer: Arc<dyn WalObserver>) {
        self.observer_registry.register_observer(observer);
    }

    /// Deregisters an observer matching the provided `Arc` reference via pointer equality.
    pub fn deregister_observer(&self, observer: &Arc<dyn WalObserver>) {
        self.observer_registry.deregister_observer(observer);
    }

    /// Sets the maximum latency threshold for observer callbacks.
    pub fn set_max_observer_latency(&self, latency: std::time::Duration) {
        self.observer_registry.set_max_observer_latency(latency);
    }

    /// Returns the current maximum latency threshold for observer callbacks.
    pub fn max_observer_latency(&self) -> std::time::Duration {
        self.observer_registry.max_observer_latency()
    }

    /// Stufen-Telemetrie fuer neu geoeffnete WAL-Segmente (WP-S9). Teilt die Clock- und
    /// Sink-Zellen, sodass `set_clock`/`set_metrics_sink` auch laufende Flusher erreichen.
    pub(super) fn wal_telemetry(&self) -> crate::wal::telemetry::WalTelemetry {
        crate::wal::telemetry::WalTelemetry::new(
            Arc::clone(&self.clock),
            Arc::clone(&self.metrics_sink),
        )
    }

    /// Returns the currently configured [`contextra_ports::MetricsSink`].
    pub fn metrics_sink(&self) -> Arc<dyn contextra_ports::MetricsSink> {
        self.metrics_sink.read().clone()
    }

    /// Sets the [`contextra_ports::MetricsSink`] for recording operational metrics.
    pub fn set_metrics_sink(&self, sink: Arc<dyn contextra_ports::MetricsSink>) {
        *self.metrics_sink.write() = sink;
    }

    /// Configures the [`contextra_ports::MetricsSink`] fluently on `self` and returns `self`.
    pub fn with_metrics_sink(self, sink: Arc<dyn contextra_ports::MetricsSink>) -> Self {
        *self.metrics_sink.write() = sink;
        self
    }

    /// Returns the currently configured clock port.
    pub fn clock(&self) -> Arc<dyn contextra_ports::Clock> {
        self.clock.read().clone()
    }

    /// Sets the injected clock port for deterministic execution timing (P28).
    pub fn set_clock(&self, clock: Arc<dyn contextra_ports::Clock>) {
        *self.clock.write() = Arc::clone(&clock);
        self.observer_registry.set_clock(clock);
    }

    /// Configures the clock port fluently on `self` and returns `self`.
    pub fn with_clock(self, clock: Arc<dyn contextra_ports::Clock>) -> Self {
        self.set_clock(clock);
        self
    }

    /// Sets or replaces the [`contextra_mvcc::SsiValidator`] port for transaction conflict detection.
    pub fn set_ssi_validator(
        &mut self,
        validator: Arc<dyn contextra_mvcc::SsiValidator + Send + Sync>,
    ) {
        self.ssi_validator = validator;
        self.sequence_log_ssi_validator = None;
    }

    /// Configures the [`contextra_mvcc::SsiValidator`] fluently on `self` and returns `self`.
    pub fn with_ssi_validator(
        mut self,
        validator: Arc<dyn contextra_mvcc::SsiValidator + Send + Sync>,
    ) -> Self {
        self.set_ssi_validator(validator);
        self
    }

    /// Performs a tracked read for transaction `tx_id`.
    ///
    /// Evaluates `snapshot_seq = next_seq_no - 1` ONCE (K2), registers the read key in `TxBuffer`,
    /// and reads the key at `snapshot_seq`.
    ///
    /// # SSI Protection Scope
    /// ONLY keys read via `get_tracked` or `get_at_seq_tracked` within transaction `tx_id` are registered
    /// in the transaction's `ReadSet` and receive Serializable Snapshot Isolation (SSI) conflict validation
    /// during commit. Untracked reads via `StorageEngine::get()` or `LsmStorage::get()` perform point-in-time
    /// snapshot reads without transaction tracking and do NOT receive SSI write-skew protection.
    pub async fn get_tracked(&self, tx_id: TxId, key: &[u8]) -> Result<Option<Bytes>> {
        read::get_tracked(self, tx_id, key).await
    }

    /// Performs a tracked read for transaction `tx_id` at an explicit `snapshot_seq`.
    ///
    /// Registers the read key in `TxBuffer` at `snapshot_seq` and reads the key at `snapshot_seq`.
    ///
    /// # SSI Protection Scope
    /// ONLY keys read via `get_tracked` or `get_at_seq_tracked` within transaction `tx_id` are registered
    /// in the transaction's `ReadSet` and receive Serializable Snapshot Isolation (SSI) conflict validation
    /// during commit. Untracked reads via `StorageEngine::get()` or `LsmStorage::get()` perform point-in-time
    /// snapshot reads without transaction tracking and do NOT receive SSI write-skew protection.
    pub async fn get_at_seq_tracked(
        &self,
        tx_id: TxId,
        key: &[u8],
        snapshot_seq: u64,
    ) -> Result<Option<Bytes>> {
        read::get_at_seq_tracked(self, tx_id, key, snapshot_seq).await
    }

    /// Performs a tracked prefix scan for transaction `tx_id`.
    ///
    /// Evaluates `snapshot_seq = last_applied_seq` ONCE, scans all matching entries, and registers
    /// each scanned key in transaction `tx_id`'s `ReadSet`.
    pub async fn scan_prefix_tracked(
        &self,
        tx_id: TxId,
        prefix: &[u8],
    ) -> Result<Vec<(Vec<u8>, Vec<u8>)>> {
        read::scan_prefix_tracked(self, tx_id, prefix).await
    }

    /// Returns the highest sequence number applied to the MemTable and published.
    pub fn last_applied_seq(&self) -> u64 {
        self.last_applied_seq
            .load(std::sync::atomic::Ordering::Acquire)
    }

    /// Returns the current storage health status.
    pub fn health(&self) -> StorageHealth {
        *self.health.read()
    }

    /// Requests an asynchronous background flush without blocking the caller or holding commit locks.
    pub fn request_flush(&self) {
        self.flush_notify.notify_one();
    }

    /// Returns true if at least one observer is registered.
    pub fn has_observers(&self) -> bool {
        !self.observer_registry.is_empty()
    }

    /// Returns the current `next_seq_no` value for testing verification.
    #[doc(hidden)]
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn next_seq_no_for_test(&self) -> u64 {
        self.next_seq_no.load(std::sync::atomic::Ordering::Acquire)
    }

    #[doc(hidden)]
    #[cfg(any(test, feature = "test-utils", feature = "test-hooks"))]
    pub fn sstables_for_test(
        &self,
    ) -> Arc<crate::lsm::lock_order::OrderedRwLock<Vec<Arc<SstableReader>>>> {
        Arc::clone(&self.sstables)
    }

    #[doc(hidden)]
    #[cfg(any(test, feature = "test-utils", feature = "test-hooks"))]
    pub fn block_cache_for_test(&self) -> Arc<BlockCache> {
        Arc::clone(&self.block_cache)
    }

    #[doc(hidden)]
    #[cfg(any(test, feature = "test-utils", feature = "test-hooks"))]
    pub fn budget_for_test(&self) -> Arc<ResourceTracker> {
        Arc::clone(&self.budget)
    }

    #[doc(hidden)]
    #[cfg(any(test, feature = "test-utils", feature = "test-hooks"))]
    pub fn manifest_for_test(&self) -> Arc<crate::manifest::Manifest> {
        Arc::clone(&self.manifest)
    }

    #[doc(hidden)]
    #[cfg(any(test, feature = "test-utils", feature = "test-hooks"))]
    pub async fn maybe_compact_for_test(&self) -> Result<bool> {
        self.compaction_engine
            .maybe_compact(&self.sstables, &self.config.path)
            .await
    }

    /// Checks if a database directory contains any legacy WAL files requiring explicit migration.
    ///
    /// Dies ist der Migrationsmechanismus vor der endgültigen Entfernung des Legacy-Fallbacks
    /// (v17 Teil 4.1, Ziel P1). Die Entfernung selbst erfolgt in einem separaten PR, erst
    /// nachdem bestätigt ist, dass keine produktiven Alt-WAL-Dateien mehr existieren.
    pub async fn has_pending_legacy_wal_migration_path(path: &std::path::Path) -> Result<bool> {
        // Legacy-WAL-Migration arbeitet bewusst auf dem echten Dateisystem (wie `Wal::open*`).
        let io = crate::io_seam::StoreIo::default();
        let Some(wal_files) = list_wal_files(&io, path, "legacy WAL check").await? else {
            return Ok(false);
        };

        for file_path in wal_files {
            if !Wal::has_migration_marker(&file_path).await {
                let test_wal = Wal::open_read_only_with_config(
                    &file_path,
                    crate::wal::WalConfig {
                        allow_legacy_integrity_key_fallback: true,
                        min_wal_version: crate::wal::WalVersion::V1,
                        ..Default::default()
                    },
                )
                .await?;

                let _ = test_wal.replay().await?;
                if test_wal.legacy_key_used() {
                    return Ok(true);
                }
            }
        }

        Ok(false)
    }

    /// Checks if the current storage instance's data directory contains any pending legacy WAL files.
    ///
    /// Dies ist der Migrationsmechanismus vor der endgültigen Entfernung des Legacy-Fallbacks
    /// (v17 Teil 4.1, Ziel P1). Die Entfernung selbst erfolgt in einem separaten PR, erst
    /// nachdem bestätigt ist, dass keine produktiven Alt-WAL-Dateien mehr existieren.
    pub async fn has_pending_legacy_wal_migration(&self) -> Result<bool> {
        Self::has_pending_legacy_wal_migration_path(&self.config.path).await
    }

    /// Explicitly migrates all legacy WAL files in the specified directory using the provided clock port.
    ///
    /// Returns the number of migrated WAL files.
    ///
    /// Dies ist der Migrationsmechanismus vor der endgültigen Entfernung des Legacy-Fallbacks
    /// (v17 Teil 4.1, Ziel P1). Die Entfernung selbst erfolgt in einem separaten PR, erst
    /// nachdem bestätigt ist, dass keine produktiven Alt-WAL-Dateien mehr existieren.
    pub async fn migrate_legacy_wal_keys(
        config: &LsmConfig,
        clock: Arc<dyn contextra_ports::Clock>,
    ) -> Result<usize> {
        // Legacy-WAL-Migration arbeitet bewusst auf dem echten Dateisystem (wie `Wal::open*`).
        let io = crate::io_seam::StoreIo::default();
        let Some(wal_files) = list_wal_files(&io, &config.path, "legacy WAL migration").await?
        else {
            return Ok(0);
        };

        let salt_path = config.path.join("SALT");
        if !io.exists(&salt_path).await? {
            let buf = crate::lsm::recovery::generate_crypto_salt()?;
            crate::lsm::recovery::write_salt_atomically_with_io(&io, &salt_path, &buf).await?;
        }

        let salt = io.read(&salt_path).await.map_err(|e| {
            contextra_types::ContextraError::Storage(format!(
                "SALT file read failed during migration: {e}"
            ))
        })?;

        let key_manager = if let Some(passphrase) = &config.encryption_passphrase {
            Some(Arc::new(crate::wal::KeyManager::try_new(
                passphrase, &salt,
            )?))
        } else {
            None
        };

        let mut migrated_count = 0usize;

        for file_path in wal_files {
            if !Wal::has_migration_marker(&file_path).await {
                let wal = Wal::open_for_legacy_migration(&file_path, key_manager.clone()).await?;

                if wal.was_legacy_rekeyed() {
                    let timestamp_nanos = clock.now_unix_nanos();
                    tracing::info!(
                        wal_path = %file_path.display(),
                        timestamp_nanos = timestamp_nanos,
                        "Legacy WAL key migration executed for segment"
                    );
                    migrated_count += 1;
                }
            }
        }

        Ok(migrated_count)
    }

    /// Returns the data directory path.
    pub fn data_path(&self) -> &std::path::Path {
        &self.config.path
    }

    pub fn vfs(&self) -> &std::sync::Arc<dyn contextra_ports::Vfs> {
        &self.compaction_engine.vfs
    }
}

/// Listet die WAL-Segmente in `dir` deterministisch sortiert über den I/O-Seam.
///
/// `Ok(None)`, wenn das Verzeichnis nicht existiert.
async fn list_wal_files(
    io: &crate::io_seam::StoreIo,
    dir: &std::path::Path,
    context: &str,
) -> Result<Option<Vec<std::path::PathBuf>>> {
    let entries = match io.read_dir(dir).await {
        Ok(entries) => entries,
        Err(contextra_types::ContextraError::NotFound(_)) => return Ok(None),
        Err(contextra_types::ContextraError::Io(e)) if e.kind() == std::io::ErrorKind::NotFound => {
            return Ok(None)
        }
        Err(e) => {
            return Err(contextra_types::ContextraError::Storage(format!(
                "Failed to read directory for {context}: {e}"
            )))
        }
    };
    let mut wal_files: Vec<std::path::PathBuf> = entries
        .into_iter()
        .filter(|p| {
            let name = p
                .file_name()
                .map(|n| n.to_string_lossy())
                .unwrap_or_default();
            (name.starts_with("wal-") && name.ends_with(".log"))
                || name == "wal.log"
                || name.ends_with(".wal")
        })
        .collect();
    wal_files.sort();
    Ok(Some(wal_files))
}

/// Guard aus [`LsmStorage::hold_group_commit_linger`].
#[cfg(any(test, feature = "fault-injection", feature = "test-hooks"))]
#[must_use = "der Linger wird beim Drop sofort wieder freigegeben"]
pub struct LingerHold<'a>(&'a LsmStorage);

#[cfg(any(test, feature = "fault-injection", feature = "test-hooks"))]
impl Drop for LingerHold<'_> {
    fn drop(&mut self) {
        self.0
            .in_flight_commits
            .fetch_sub(1, std::sync::atomic::Ordering::SeqCst);
        self.0.commit_join_notify.notify_waiters();
    }
}
