//! # LSM-Storage Engine (Ring 1)
//!
//! Implementiert [`LsmStorage`] über die zweistufige `MFW5`-Pipeline
//! (`WAL-Writer-Aktor -> Applier-Task`) gemäß `SPEC §6.9`.

use super::actor::Mfw5PipelineHandle;
use super::catalog_state::SourceRecord;
use super::config::LsmConfig;
use super::guard::LsmState;
use super::ops::read;
use crate::budget::BudgetLedger;
use crate::compaction::{CompactionEngine, MergeOperator};
use crate::lsm::ops::segment_restore::LostVectorSegment;
use crate::sstable::SstableReader;
use crate::txn::{SnapshotGuard, SnapshotRegistry, TxBuffer};
use crate::wal::mfw5::OpenReport;
use bytes::Bytes;
use contextra_ports::{
    CommitApplier, CommitOutcome, CommitRequest, KvPair, ResourceTracker, StorageEngine,
};
use contextra_types::{CatalogColId, CommitSeq, ContextraError, DocKey, Result, TenantId};

use std::sync::atomic::Ordering;
use std::sync::Arc;
use tokio::sync::watch;

/// Zustand des Stores. Bei mehreren Ursachen gewinnt die schwerste:
/// `JournalPoisoned` (nur Neustart) vor `DiskFull` vor `FlushFailing`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum StorageHealth {
    Healthy,
    /// Flush oder Segment-Merge scheitert; der Store versucht es erneut.
    FlushFailing,
    /// WAL oder Erasure-Journal vergiftet.
    JournalPoisoned,
    /// `ReadOnlyDegraded`: Platte voll, nur noch Löschungen.
    DiskFull,
}

/// Fehlertext für Schreibzugriffe nach `close()`.
pub const STORE_CLOSED_MSG: &str = "Store ist geschlossen (close()); Schreibzugriff abgewiesen";

/// LSM-Tree based storage engine (`MFW5` + `CommitApplier`).
// ANCHOR[contextra-store:LSM-ENG-001]
pub struct LsmStorage {
    pub(super) config: LsmConfig,
    pub(super) state: Arc<crate::lsm::lock_order::OrderedRwLock<LsmState>>,
    /// SSTables stored separately for shared access with compaction engine.
    pub(super) sstables: Arc<crate::lsm::lock_order::OrderedRwLock<Vec<Arc<SstableReader>>>>,
    pub(super) tx_buffer: TxBuffer<(Vec<u8>, Vec<u8>)>,
    pub(super) budget: Arc<ResourceTracker>,
    pub(super) pipeline: Mfw5PipelineHandle,
    pub(super) open_report: OpenReport,
    pub(super) lost_vector_segments: Vec<LostVectorSegment>,
    pub snapshot_registry: Arc<SnapshotRegistry>,
    /// Durable Checkpoint-Pins hinter `pin_checkpoint`/`unpin_checkpoint`.
    pub(super) pins: Arc<super::pins::DurablePins>,
    /// Persistent CompactionEngine instance.
    pub(super) compaction_engine: Arc<CompactionEngine>,
    pub(super) manifest: Arc<crate::manifest::Manifest>,
    pub(super) flush_notify: Arc<tokio::sync::Notify>,
    pub(super) health: Arc<super::health::HealthState>,
    /// Verzeichnissperre, Task-Tracker und Abbruch-Token.
    pub(super) lifetime: super::lifetime::StoreLifetime,
    /// Fail-closed-Flag: ab `close()` lehnen alle Schreib-APIs ab.
    pub(super) closed: std::sync::atomic::AtomicBool,
    /// Ergebnis des ersten `close()`.
    pub(super) close_outcome: tokio::sync::OnceCell<bool>,
    pub(super) pressure_rx: tokio::sync::watch::Receiver<crate::system_pressure::SystemPressure>,
    pub(super) clock: Arc<parking_lot::RwLock<Arc<dyn contextra_ports::Clock>>>,
    pub(super) metrics_sink: Arc<parking_lot::RwLock<Arc<dyn contextra_ports::MetricsSink>>>,
    pub(super) erasure: Arc<crate::erasure::StoreErasureKernel>,
    pub(super) erasure_boot_report: crate::erasure::BootReport,
    /// Geteilte Handles für Flush (manuell und Flush-Schleife, ST-18).
    pub(super) flush_ctx: super::ops::compaction::FlushCtx,
}

impl Drop for LsmStorage {
    fn drop(&mut self) {
        self.lifetime.cancel();
    }
}

impl LsmStorage {
    /// Opens or recovers an LSM storage instance with the given configuration.
    pub async fn open(config: LsmConfig) -> Result<Self> {
        Self::new_with_merge_operator(config, None).await
    }

    /// Opens or recovers an LSM storage instance with an injected [`CommitApplier`] (`SPEC §6.9`).
    pub async fn open_with_applier(
        config: LsmConfig,
        applier: Arc<dyn CommitApplier>,
    ) -> Result<Self> {
        Self::open_full(
            config,
            None,
            super::config::RecoveryPolicy::Quarantine,
            applier,
        )
        .await
    }

    /// Opens or recovers an LSM storage instance with a `MergeOperator`.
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

    /// Liefert den Öffnungs- und WAL-Recovery-Bericht (`D-81`, `D-96`).
    pub fn open_report(&self) -> &OpenReport {
        &self.open_report
    }

    /// Vektorsegmente bestehender Collections, deren Inhalt verloren ist (`F-01`).
    ///
    /// Vektoren sind aus den KV-Records nicht herleitbar; die betroffenen Dokumente müssen neu
    /// eingebettet werden. Die Meldung bleibt über Neustarts bestehen.
    #[must_use]
    pub fn lost_vector_segments(&self) -> &[LostVectorSegment] {
        &self.lost_vector_segments
    }

    /// Liefert die zuletzt im Manifest festgeschriebenen V4-Flush-Artefakte (`D-69`).
    pub async fn latest_fused_artifacts(&self) -> crate::manifest::FusedFlushArtifacts {
        self.manifest
            .state_snapshot()
            .await
            .latest_artifacts()
            .clone()
    }

    /// Übergibt einen slot-losen [`CommitRequest`] direkt an den WAL-Writer-Aktor (`SPEC §6.9`, `D-89`).
    pub async fn submit_commit(&self, req: CommitRequest) -> CommitOutcome {
        if let Err(err) = self.ensure_open() {
            return CommitOutcome::Rejected(err);
        }
        self.pipeline.submit(req).await
    }

    /// Quellendatensatz eines Dokuments: Zustand (`aktiv | retired | purged`), Version, Generation
    /// und alle belegten Slots (`D-158`, `B-20`). `None`, wenn die Quelle nie existierte.
    ///
    /// Auch nach `delete` (Retire) liefert der Aufruf die Slots, damit `erase` alle Reste findet.
    pub async fn source_record(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        doc_key: &DocKey,
    ) -> Result<Option<SourceRecord>> {
        self.ensure_open()?;
        Ok(self
            .pipeline
            .source_info(tenant, col, doc_key.clone())
            .await?
            .map(SourceRecord::from))
    }

    /// Entfernt eine weich gelöschte Quelle aus dem Katalog; `source_record` liefert danach
    /// `None`. Eine aktive Quelle wird abgelehnt (`InvalidInput`), eine unbekannte ist schon
    /// entfernt (der WAL-Schnitt des Löschlaufs erledigt das selbst, `D-222` Nr. 2).
    pub async fn mark_source_purged(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        doc_key: &DocKey,
    ) -> Result<()> {
        self.ensure_open()?;
        self.pipeline
            .mark_source_purged(tenant, col, doc_key.clone())
            .await
    }

    /// Watch-Empfänger auf publizierte [`CommitSeq`]s (`SPEC §6.9` Schritt 4).
    pub fn watch_visible_seq(&self) -> watch::Receiver<CommitSeq> {
        self.pipeline.watch_visible()
    }

    /// Übersetzt einen Unix-Millisekunden-Zeitstempel deterministisch in `CommitSeq` (`D-87`).
    pub fn resolve_time_at(&self, unix_ms: u64) -> Option<CommitSeq> {
        self.pipeline.resolve_time_at(unix_ms)
    }

    /// Atomarer Snapshot-Pin unter `active.lock()` (`I-4`, Loom **L1**).
    pub fn pin_current(&self) -> SnapshotGuard {
        self.pipeline.pin_current()
    }

    /// Prüft auf irreversibles WAL/Applier-Poison (`I-7`).
    pub fn is_poisoned(&self) -> bool {
        self.pipeline.is_poisoned()
    }

    /// Prüft auf `ReadOnlyDegraded` nach ENOSPC (`I-8`).
    pub fn is_read_only_degraded(&self) -> bool {
        self.pipeline.is_read_only_degraded()
    }

    /// Lock-freies BudgetLedger (`SPEC §9.1`, `D-90`).
    pub fn budget_ledger(&self) -> &Arc<BudgetLedger> {
        self.pipeline.budget()
    }

    /// Liefert den primären Erasure-Kernel dieses Stores.
    pub fn erasure_kernel(&self) -> Arc<dyn contextra_ports::ErasureKernel> {
        Arc::clone(&self.erasure) as Arc<dyn contextra_ports::ErasureKernel>
    }

    /// Registriert Version-Collapse-Einträge im Erasure-Kernel.
    pub async fn register_erasure_collapse(
        &self,
        id: contextra_types::ErasureId,
        entries: Vec<(Vec<u8>, u64)>,
    ) -> std::result::Result<(), contextra_types::ErasureError> {
        self.erasure.register_collapse(id, entries).await
    }

    /// Register der Sicherungs-Leases (`W-90`). Eine Sicherung hält je gelesener Datei einen
    /// [`crate::file_lease::FileLeaseGuard`]; Löschungen dieser Pfade bleiben bis zum Drop aus.
    pub fn file_leases(&self) -> Arc<crate::file_lease::FileLeaseRegistry> {
        Arc::clone(self.erasure.pending_ref().leases())
    }

    /// Notify handle fired while pending-delete paths remain.
    pub fn erasure_pending_delete_notify(&self) -> Arc<tokio::sync::Notify> {
        self.erasure.pending_delete_notify()
    }

    /// Wartezeit bis zum nächsten Pending-Delete-Versuch (exponentiell, gedeckelt, `B-55c`).
    pub async fn erasure_pending_retry_backoff(&self) -> std::time::Duration {
        self.erasure.pending_retry_backoff().await
    }

    /// Verbraucher des Pending-Delete-Backoffs (`B-55c`): wartet auf
    /// [`Self::erasure_pending_delete_notify`] und arbeitet die Liste mit Backoff ab, bis
    /// `stop` ausgelöst wird. Der Aufrufer (Engine) startet es als Hintergrundaufgabe.
    ///
    /// # Fehler
    /// Fehler beim Schreiben der Pending-Liste beenden die Schleife.
    // TODO(DR1-10, B-55c, F-04): auf `Condvar` + `stop: bool` umstellen (0-tokio), sobald
    // `RankedMutex` (DR1-15) vorliegt.
    pub async fn run_pending_delete_worker(
        &self,
        stop: Arc<tokio::sync::Notify>,
    ) -> std::result::Result<(), contextra_types::ErasureError> {
        let wake = self.erasure.pending_delete_notify();
        let stop_flag = std::sync::atomic::AtomicBool::new(false);
        // Einmal für die ganze Laufzeit anmelden: Zwischen zwei Wartepunkten angemeldet ginge
        // ein `notify_waiters` genau dazwischen verloren.
        let mut stopped = std::pin::pin!(stop.notified());
        stopped.as_mut().enable();
        let drain_stop = tokio::sync::Notify::new();
        loop {
            {
                let mut drain = std::pin::pin!(self
                    .erasure
                    .pending_retry_until_drained_with_flag(&stop_flag, &drain_stop));
                tokio::select! {
                    biased;
                    () = stopped.as_mut() => {
                        // Den laufenden Durchgang geordnet beenden, nicht mittendrin verwerfen.
                        stop_flag.store(true, Ordering::Release);
                        drain_stop.notify_one();
                        drain.await?;
                        return Ok(());
                    }
                    drained = drain.as_mut() => drained?,
                };
            }
            tokio::select! {
                () = stopped.as_mut() => return Ok(()),
                () = wake.notified() => {}
            }
        }
    }

    /// Dateien mit gelöschten Daten, die noch auf ihr Entfernen warten (Leases, I/O-Fehler).
    pub async fn erasure_outstanding_files(&self) -> usize {
        self.erasure.pending_ref().snapshot_entries().await.len()
    }

    /// Beendete Löschaufträge, deren Folgeschritte noch nicht bestätigt sind.
    pub async fn completed_erasures(&self) -> Vec<crate::erasure::CompletedErasure> {
        self.erasure.completed_plans().await
    }

    /// Verwirft die Pläne beendeter Löschaufträge; danach stehen ihre Dokumentschlüssel nicht
    /// mehr im Löschjournal.
    ///
    /// # Fehler
    /// Journal- und I/O-Fehler.
    pub async fn forget_completed_erasures(
        &self,
    ) -> std::result::Result<(), contextra_types::ErasureError> {
        self.erasure.forget_completed().await
    }

    /// Liefert den Boot-Bericht des Erasure-Kernels.
    pub fn erasure_boot_report(&self) -> crate::erasure::BootReport {
        self.erasure_boot_report.clone()
    }

    /// Prüft, ob in `quarantine/` oder `wal.quarantine/` noch Blocker-Dateien liegen (`D-91`).
    pub fn quarantine_has_blockers(&self) -> Result<bool> {
        self.erasure
            .quarantine_has_blockers()
            .map_err(|e| ContextraError::Storage(e.to_string().into()))
    }

    /// Verwirft alle Quarantäne-Dateien explizit (`contextra wal repair --discard-quarantine`, `D-91`).
    pub fn discard_quarantine(&self) -> Result<usize> {
        self.erasure
            .discard_quarantine()
            .map_err(|e| ContextraError::Storage(e.to_string().into()))
    }

    /// Signals background compaction to stop.
    pub fn shutdown(&self) {
        self.lifetime.cancel();
    }

    /// Waits for background tasks to finish.
    pub async fn wait_shutdown(&self) {
        self.lifetime.shutdown().await;
    }

    /// `true`, sobald `close()` begonnen hat.
    pub fn is_closed(&self) -> bool {
        self.closed.load(Ordering::SeqCst)
    }

    /// Fail-closed-Prüfung für Schreib-APIs.
    pub(super) fn ensure_open(&self) -> Result<()> {
        if self.closed.load(Ordering::SeqCst) {
            return Err(ContextraError::Storage(STORE_CLOSED_MSG.into()));
        }
        if let Some(cause) = self.pipeline.poison_cause() {
            return Err(ContextraError::Poisoned { cause });
        }
        if self.manifest.is_poisoned() {
            return Err(ContextraError::Poisoned {
                cause: contextra_types::PoisonCauseKind::WriteFailed,
            });
        }
        Ok(())
    }

    /// Zero-copy range scan returning `(Bytes, Bytes)` slices.
    pub async fn scan_bytes(
        &self,
        start: std::ops::Bound<&[u8]>,
        end: std::ops::Bound<&[u8]>,
        limit: Option<usize>,
    ) -> Result<Vec<(bytes::Bytes, bytes::Bytes)>> {
        super::ops::read::scan_bytes(self, start, end, limit).await
    }

    /// Gracefully closes the storage engine.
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
            if let Some(cause) = self.pipeline.poison_cause() {
                #[expect(clippy::let_underscore_must_use, reason = "D-93/none-is-meaning: Store ist vergiftet; Poisoned wird unten gemeldet und überlagert jeden Shutdown-Fehler")]
                let _ = self.pipeline.shutdown().await;
                self.wait_shutdown().await;
                self.lifetime.release_lock();
                return Err(ContextraError::Poisoned { cause });
            }
            if self.manifest.is_poisoned() {
                #[expect(clippy::let_underscore_must_use, reason = "D-93/none-is-meaning: Manifest ist vergiftet; Poisoned wird unten gemeldet und überlagert jeden Shutdown-Fehler")]
                let _ = self.pipeline.shutdown().await;
                self.wait_shutdown().await;
                self.lifetime.release_lock();
                return Err(ContextraError::Poisoned {
                    cause: contextra_types::PoisonCauseKind::WriteFailed,
                });
            }
            let flush_res = self.flush().await;
            let shut_res = self.pipeline.shutdown().await;
            self.wait_shutdown().await;
            self.lifetime.release_lock();
            flush_res?;
            shut_res
        })
        .await
    }

    /// Fault-Regeln dieses Stores (an das MFW5-Writer-Handle gebunden).
    /// Hält `flush_mutex`, solange der Rückgabewert lebt: Kein Flush läuft, der Writer
    /// rotiert trotzdem. Nur für Tests, die die Syncs der Rotation einzeln prüfen.
    #[cfg(feature = "fault-injection")]
    pub async fn hold_flush(&self) -> Box<dyn std::any::Any> {
        Box::new(
            Arc::clone(&self.flush_ctx.deps.flush_mutex)
                .lock_owned()
                .await,
        )
    }

    #[cfg(feature = "fault-injection")]
    pub fn faults(&self) -> &crate::wal::WalFaults {
        &self.pipeline.faults
    }

    /// Returns the currently configured [`contextra_ports::MetricsSink`].
    pub fn metrics_sink(&self) -> Arc<dyn contextra_ports::MetricsSink> {
        self.metrics_sink.read().clone()
    }

    /// Sets the [`contextra_ports::MetricsSink`].
    pub fn set_metrics_sink(&self, sink: Arc<dyn contextra_ports::MetricsSink>) {
        *self.metrics_sink.write() = sink;
    }

    /// Configures the [`contextra_ports::MetricsSink`] fluently.
    pub fn with_metrics_sink(self, sink: Arc<dyn contextra_ports::MetricsSink>) -> Self {
        *self.metrics_sink.write() = sink;
        self
    }

    /// Returns the currently configured clock port.
    pub fn clock(&self) -> Arc<dyn contextra_ports::Clock> {
        self.clock.read().clone()
    }

    /// Sets the injected clock port.
    pub fn set_clock(&self, clock: Arc<dyn contextra_ports::Clock>) {
        *self.clock.write() = clock;
    }

    /// Configures the clock port fluently.
    pub fn with_clock(self, clock: Arc<dyn contextra_ports::Clock>) -> Self {
        self.set_clock(clock);
        self
    }

    /// Performs a read for `tx_id` at current visible snapshot.
    pub async fn get_tracked(
        &self,
        tx_id: contextra_types::TxId,
        key: &[u8],
    ) -> Result<Option<Bytes>> {
        read::get_tracked(self, tx_id, key).await
    }

    /// Performs a read at explicit `snapshot_seq`.
    pub async fn get_at_seq_tracked(
        &self,
        tx_id: contextra_types::TxId,
        key: &[u8],
        snapshot_seq: u64,
    ) -> Result<Option<Bytes>> {
        read::get_at_seq_tracked(self, tx_id, key, snapshot_seq).await
    }

    /// Performs a prefix scan at current visible snapshot.
    pub async fn scan_prefix_tracked(
        &self,
        tx_id: contextra_types::TxId,
        prefix: &[u8],
    ) -> Result<Vec<KvPair>> {
        read::scan_prefix_tracked(self, tx_id, prefix).await
    }

    /// Scannt alle Paare eines Präfixes blockweise (max. 2.048 Paare je Aufruf) über einen
    /// einzigen Lesestand, ohne alle Paare im Speicher zu sammeln (`B-43b`).
    pub async fn scan_prefix_blocks<F>(&self, prefix: &[u8], on_block: F) -> Result<()>
    where
        F: FnMut(&[KvPair]) -> Result<()>,
    {
        read::scan_prefix_blocks(self, prefix, on_block).await
    }

    /// Returns the highest CommitSeq applied to MemTable and published.
    pub fn last_applied_seq(&self) -> u64 {
        self.pipeline.visible_seq_u64()
    }

    /// Returns the current storage health status.
    pub fn health(&self) -> StorageHealth {
        if self.pipeline.is_poisoned()
            || self.health.is_journal_poisoned()
            || self.manifest.is_poisoned()
            || self.replaced_sync_open_total() > 0
        {
            StorageHealth::JournalPoisoned
        } else if self.pipeline.is_read_only_degraded() {
            StorageHealth::DiskFull
        } else if self.health.is_background_failing() {
            StorageHealth::FlushFailing
        } else {
            StorageHealth::Healthy
        }
    }

    /// Anzahl der beobachteten `ReplacedSyncOpen`-Fehler (`rename` erfolgt, `sync_dir`
    /// fehlgeschlagen; `B-55c`). Ein Wert `> 0` kippt [`Self::health`] auf
    /// [`StorageHealth::JournalPoisoned`].
    #[must_use]
    pub fn replaced_sync_open_total(&self) -> u64 {
        self.flush_ctx
            .deps
            .io
            .write_stats()
            .replaced_sync_open_total()
    }

    /// `true`, wenn Text- oder Sichtbarkeitssegmente fehlen bzw. defekt waren und aus dem
    /// KV-Bestand neu aufgebaut werden müssen (S-01 Fail-soft, `IndexCatchingUp`). Für
    /// Vektoren siehe [`Self::lost_vector_segments`].
    #[must_use]
    pub fn derived_rebuild_needed(&self) -> bool {
        self.health.is_derived_rebuild_needed()
    }

    /// Liefert eine Momentaufnahme der prozessinternen Schreib- und Sync-Zähler (S-04, S-05).
    #[must_use]
    pub fn io_write_stats(&self) -> crate::io_seam::IoWriteStatsSnapshot {
        self.flush_ctx.deps.io.write_stats().snapshot()
    }

    /// Requests an asynchronous background flush.
    pub fn request_flush(&self) {
        self.flush_notify.notify_one();
    }

    #[doc(hidden)]
    #[cfg(any(test, feature = "test-hooks"))]
    pub fn next_seq_no_for_test(&self) -> u64 {
        self.pipeline.visible_seq_u64().saturating_add(1)
    }

    #[doc(hidden)]
    #[cfg(any(test, feature = "test-utils", feature = "test-hooks"))]
    pub fn sstables_for_test(
        &self,
    ) -> Arc<crate::lsm::lock_order::OrderedRwLock<Vec<Arc<SstableReader>>>> {
        Arc::clone(&self.sstables)
    }

    /// Testhilfe (KA-01): Abhängigkeiten der Store-Scanner.
    #[cfg(test)]
    pub(crate) fn store_deps_for_test(&self) -> crate::erasure::purge_lsm::StoreDeps {
        self.flush_ctx.deps.clone()
    }

    #[doc(hidden)]
    #[cfg(any(test, feature = "test-utils", feature = "test-hooks"))]
    pub fn block_cache_for_test(&self) -> Arc<crate::sstable::BlockCache> {
        Arc::clone(&self.flush_ctx.deps.block_cache)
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

    /// Returns the data directory path.
    pub fn data_path(&self) -> &std::path::Path {
        &self.config.path
    }

    /// Returns the VFS used by the compaction engine.
    pub fn vfs(&self) -> &std::sync::Arc<dyn contextra_ports::Vfs> {
        &self.compaction_engine.vfs
    }
}
