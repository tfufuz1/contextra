//! # LSM-Storage Engine (Ring 1)
//!
//! Implementiert [`LsmStorage`] über die zweistufige `MFW5`-Pipeline
//! (`WAL-Writer-Aktor -> Applier-Task`) gemäß `SPEC §6.9`.

use super::actor::Mfw5PipelineHandle;
use super::catalog_state::SourceRecord;
use super::config::LsmConfig;
use super::guard::LsmState;
pub(crate) use super::keys::{revoke_targets, KeyRegistry};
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
use contextra_types::{
    CatalogColId, ChunkSlot, CommitSeq, ContextraError, DocKey, Result, TenantId,
};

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
    /// Schlüsselregistratur eines verschlüsselten Stores mit `keys.hdr` v2 (`lsm::keys`).
    pub(super) key_registry: Option<super::keys::KeyRegistry>,
    /// Persistent CompactionEngine instance.
    pub(super) compaction_engine: Arc<CompactionEngine>,
    pub(super) manifest: crate::manifest::Manifest,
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
        self.manifest.state().latest_artifacts().clone()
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

    /// Beginn der Löschfrist (`INV-DELETE-5`) je Slot: Wanduhrzeit des Retire-Commits aus der
    /// Uhr des Stores, in Unix-Millisekunden, auch nach einem Neustart. `None`: Der Slot ist in
    /// der aktiven Generation nicht zurückgezogen oder die Zeit ist unbekannt.
    pub async fn retired_at_unix_ms(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        slots: Vec<ChunkSlot>,
    ) -> Result<Vec<Option<u64>>> {
        self.ensure_open()?;
        self.pipeline.retired_at_unix_ms(tenant, col, slots).await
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

    /// Setzt einen persistenten Legal Hold für ein Dokument (`AP4`, `D-222` Nr. 12, `L-8`).
    ///
    /// Persistiert ausschließlich PII-freie Hashes in `erasure/holds.bin` (im verschlüsselten
    /// Store authentifiziert verschlüsselt) und legt bei `supports_crypto_erased()` einen
    /// `KeyKind::Hold`-DEK in `keys/subjects.kdb` an.
    ///
    /// # Errors
    /// `InvalidInput` bei leerem `doc_key`/`hold_id` oder Feldüberlauf; `Conflict`, wenn das
    /// Dokument sich bereits in Löschung oder im laufenden `HoldRekeying` befindet;
    /// `Storage`/`Crypto` bei Persistenz- oder Schlüsselfehlern (mit sauberem `abort_hold`).
    pub async fn set_legal_hold(
        &self,
        tenant: u32,
        col: u32,
        doc_key: &str,
        hold_id: &str,
        reason: &str,
    ) -> Result<crate::erasure::LegalHoldRecord> {
        use crate::erasure::hold_coord::HoldCoordError;

        self.ensure_open()?;
        if doc_key.is_empty() {
            return Err(ContextraError::invalid_input(
                "doc_key darf nicht leer sein",
            ));
        }
        if hold_id.is_empty() {
            return Err(ContextraError::invalid_input(
                "hold_id darf nicht leer sein",
            ));
        }
        if hold_id.len() > usize::from(u16::MAX) {
            return Err(ContextraError::invalid_input(
                "hold_id überschreitet 65535 Bytes",
            ));
        }
        if reason.len() > usize::from(u16::MAX) {
            return Err(ContextraError::invalid_input(
                "reason überschreitet 65535 Bytes",
            ));
        }

        let store_id = self.store_id();
        let doc_key_hash = crate::erasure::holds::document_id_32(
            &store_id,
            u64::from(tenant),
            col,
            doc_key.as_bytes(),
        );
        if self
            .erasure
            .has_active_erasure_for_doc(tenant, col, doc_key)
        {
            return Err(ContextraError::Conflict(
                "Dokument befindet sich bereits in Löschung".into(),
            ));
        }

        let token = self
            .erasure
            .hold_coord()
            .begin_hold(doc_key_hash.to_vec(), hold_id)
            .map_err(|e| match e {
                HoldCoordError::InvalidHoldId => ContextraError::invalid_input(e.to_string()),
                HoldCoordError::AlreadyErasing | HoldCoordError::RekeyInProgress => {
                    ContextraError::Conflict(e.to_string().into())
                }
                other => ContextraError::Internal(other.to_string().into()),
            })?;

        let result: Result<crate::erasure::LegalHoldRecord> = async {
            let hold_key_id = if self.supports_crypto_erased() {
                if let Some(registry) = &self.key_registry {
                    let hid =
                        crate::erasure::holds::hold_dek_id(&store_id, tenant, col, &doc_key_hash);
                    Some(super::keys::ensure_hold_key(registry, &self.manifest, hid).await?)
                } else {
                    None
                }
            } else {
                None
            };
            let created_at_ms = self.clock.read().now_unix_nanos() / 1_000_000;
            let entry = crate::erasure::holds::HoldEntry {
                hold_id: hold_id.to_string(),
                reason: reason.to_string(),
                created_at_ms,
                hold_key_id,
            };
            let mut holds = self.erasure.holds_store().lock().await;
            holds
                .upsert_hold_and_persist(tenant, col, doc_key_hash, entry)
                .await
                .map_err(ContextraError::from)
        }
        .await;

        match result {
            Ok(record) => {
                self.erasure
                    .hold_coord()
                    .commit_hold(&doc_key_hash, token)
                    .map_err(|e| ContextraError::Internal(e.to_string().into()))?;
                Ok(record)
            }
            Err(err) => {
                if let Err(abort_err) = self.erasure.hold_coord().abort_hold(&doc_key_hash, token) {
                    tracing::error!(
                        error = %abort_err,
                        "abort_hold nach fehlgeschlagenem set_legal_hold gescheitert"
                    );
                }
                Err(err)
            }
        }
    }

    /// Gibt eine aktive Legal-Hold-Kennung für ein Dokument frei (`AP4`).
    ///
    /// Fällt der letzte Hold auf dem Dokument, wird ein zugeordneter `Hold-DEK` sauber
    /// widerrufen; war das Dokument bereits `Restricted`, bleibt es im `StoreGate` für reguläre
    /// Leser gesperrt und liefert [`crate::erasure::LegalHoldReleaseOutcome::ReadyToPurge`].
    ///
    /// # Errors
    /// `NotFound`, wenn der Hold für das Dokument nicht existiert; `Conflict` während laufendem
    /// `HoldRekeying`; `Storage`/`Crypto` bei Persistenz- oder Schlüsselfehlern.
    pub async fn release_legal_hold(
        &self,
        tenant: u32,
        col: u32,
        doc_key: &str,
        hold_id: &str,
    ) -> Result<crate::erasure::LegalHoldReleaseOutcome> {
        use crate::erasure::hold_coord::{HoldCoordError, ReleaseOutcome};
        use crate::erasure::LegalHoldReleaseOutcome;

        self.ensure_open()?;
        if hold_id.is_empty() {
            return Err(ContextraError::invalid_input(
                "hold_id darf nicht leer sein",
            ));
        }

        let store_id = self.store_id();
        let doc_key_hash = crate::erasure::holds::document_id_32(
            &store_id,
            u64::from(tenant),
            col,
            doc_key.as_bytes(),
        );

        let mut holds = self.erasure.holds_store().lock().await;
        let backup = holds.get_doc(&doc_key_hash).cloned();
        let coord_outcome = self
            .erasure
            .hold_coord()
            .release_hold(&doc_key_hash, hold_id)
            .map_err(|e| match e {
                HoldCoordError::HoldNotFound => ContextraError::NotFound(
                    format!("Legal Hold '{hold_id}' nicht gefunden").into(),
                ),
                HoldCoordError::RekeyInProgress => ContextraError::Conflict(e.to_string().into()),
                other => ContextraError::Internal(other.to_string().into()),
            })?;

        let removed = match holds.remove_hold_and_persist(&doc_key_hash, hold_id).await {
            Ok(res) => res,
            Err(err) => {
                if let Some(prev) = backup {
                    let ids: std::collections::BTreeSet<String> =
                        prev.holds.keys().cloned().collect();
                    self.erasure.hold_coord().restore_held_with_erasure(
                        doc_key_hash.to_vec(),
                        ids,
                        prev.restricted,
                        prev.erasure_id,
                    );
                }
                return Err(ContextraError::from(err));
            }
        };
        drop(holds);

        let outcome = match coord_outcome {
            ReleaseOutcome::StillHeld {
                remaining_holds,
                restricted,
            } => LegalHoldReleaseOutcome::StillHeld {
                remaining_holds: remaining_holds.len(),
                restricted,
            },
            ReleaseOutcome::Live => LegalHoldReleaseOutcome::ReleasedLive,
            ReleaseOutcome::ProceedToPurge { erasure_id } => {
                LegalHoldReleaseOutcome::ReadyToPurge { erasure_id }
            }
        };

        if matches!(
            outcome,
            LegalHoldReleaseOutcome::ReleasedLive | LegalHoldReleaseOutcome::ReadyToPurge { .. }
        ) && removed.and_then(|r| r.released_last_hold_key_id).is_some()
        {
            if let Some(registry) = &self.key_registry {
                let hid = crate::erasure::holds::hold_dek_id(&store_id, tenant, col, &doc_key_hash);
                super::keys::revoke_hold_key_if_present(registry, &self.manifest, hid).await?;
            }
        }

        Ok(outcome)
    }

    /// Listet alle aktiven Legal Holds eines Mandanten (optional gefiltert nach Collection).
    pub async fn list_legal_holds(
        &self,
        tenant: u32,
        col: Option<u32>,
    ) -> Result<Vec<crate::erasure::LegalHoldRecord>> {
        self.ensure_open()?;
        let holds = self.erasure.holds_store().lock().await;
        Ok(holds.list(tenant, col))
    }

    /// Liefert alle aktiven Legal Holds für ein einzelnes Dokument.
    pub async fn active_holds_for_doc(
        &self,
        tenant: u32,
        col: u32,
        doc_key: &str,
    ) -> Result<Vec<crate::erasure::LegalHoldRecord>> {
        self.ensure_open()?;
        let doc_key_hash = crate::erasure::holds::document_id_32(
            &self.store_id(),
            u64::from(tenant),
            col,
            doc_key.as_bytes(),
        );
        let holds = self.erasure.holds_store().lock().await;
        Ok(holds.active_for_doc(&doc_key_hash))
    }

    /// Liefert alle aktiven Legal Holds einer Collection.
    pub async fn active_holds_in_collection(
        &self,
        tenant: u32,
        col: u32,
    ) -> Result<Vec<crate::erasure::LegalHoldRecord>> {
        self.list_legal_holds(tenant, Some(col)).await
    }

    /// Markiert ein unter Legal Hold stehendes Dokument bei eintreffendem Löschauftrag atomar
    /// als `Restricted` (`GatePhase::Restricted`, `DiscardRule::Keep`), persistiert dies in
    /// `erasure/holds.bin` und liefert die blockierenden `hold_id`s zurück (`AP4`).
    ///
    /// Wartet über den Blocking-Pool auf ein ggf. laufendes `HoldRekeying`, damit kein TOCTOU
    /// zwischen `set_legal_hold` und `erase` entsteht. Ohne aktiven Hold liefert die Methode
    /// eine leere Liste und verändert das Gate nicht.
    pub async fn mark_held_doc_restricted(
        &self,
        tenant: u32,
        col: u32,
        doc_key: &str,
        scope: contextra_ports::erasure::KeyScope,
        erasure_id: Option<contextra_types::ErasureId>,
    ) -> Result<Vec<String>> {
        use crate::erasure::hold_coord::{DocHoldState, EraseHoldDecision};

        self.ensure_open()?;
        let doc_key_hash = crate::erasure::holds::document_id_32(
            &self.store_id(),
            u64::from(tenant),
            col,
            doc_key.as_bytes(),
        );
        let gate_id = erasure_id
            .unwrap_or_else(|| crate::erasure::holds::synthetic_hold_gate_id(&doc_key_hash));

        let active_hold_ids = loop {
            if matches!(
                self.erasure.hold_coord().state(&doc_key_hash),
                DocHoldState::HoldRekeying { .. }
            ) {
                let coord = Arc::clone(self.erasure.hold_coord());
                let key_owned = doc_key_hash.to_vec();
                tokio::task::spawn_blocking(move || coord.wait_while_rekeying(&key_owned))
                    .await
                    .map_err(|e| ContextraError::Internal(format!("hold wait task: {e}").into()))?;
            }
            match self.erasure.hold_coord().mark_restricted_if_held(
                doc_key_hash.to_vec(),
                gate_id,
                erasure_id,
                self.erasure.gate_ref(),
                scope.clone(),
            ) {
                EraseHoldDecision::RetryAfterHold => continue,
                EraseHoldDecision::Restricted { hold_ids } => {
                    break hold_ids.into_iter().collect::<Vec<String>>();
                }
                EraseHoldDecision::ProceedToPurge | EraseHoldDecision::AlreadyPurged => {
                    return Ok(Vec::new());
                }
            }
        };

        self.erasure
            .gate_ref()
            .install_snapshot(|s, ep| s.with_restricted_doc_hash(ep, doc_key_hash));
        {
            let mut holds = self.erasure.holds_store().lock().await;
            holds
                .mark_restricted_and_persist(&doc_key_hash, erasure_id)
                .await
                .map_err(ContextraError::from)?;
        }
        Ok(active_hold_ids)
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

    /// Weck- und Stoppsignal des Aufräum-Arbeiters.
    pub fn pending_delete_signal(&self) -> Arc<crate::erasure::pending_signal::PendingSignal> {
        Arc::clone(self.erasure.pending_ref().signal())
    }

    /// Verbraucher des Pending-Delete-Backoffs (`B-55c`, `B-556`): wartet auf das
    /// Wecksignal und arbeitet die Liste mit Backoff ab, bis
    /// [`PendingSignal::stop`](crate::erasure::pending_signal::PendingSignal::stop) kommt.
    /// Blockiert; der Aufrufer (Engine) gibt ihm einen eigenen Thread.
    ///
    /// # Fehler
    /// Fehler beim Schreiben der Pending-Liste beenden die Schleife.
    pub fn run_pending_delete_worker(
        &self,
    ) -> std::result::Result<(), contextra_types::ErasureError> {
        self.erasure.pending_ref().run_worker()
    }

    /// Dateien mit gelöschten Daten, die noch auf ihr Entfernen warten (Leases, I/O-Fehler).
    pub async fn erasure_outstanding_files(
        &self,
    ) -> std::result::Result<usize, contextra_types::ErasureError> {
        Ok(self.erasure.pending_ref().snapshot_entries().await?.len())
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

    /// Eindeutige 16-Byte-Kennung dieses Stores aus dem `MANIFEST`.
    #[must_use]
    pub fn store_id(&self) -> [u8; 16] {
        self.manifest.state().store_id()
    }

    /// `true`, wenn der Store `G2` (`crypto_erased`) belegen kann: aktive Schlüsselregistratur
    /// (`keys.hdr` v2) und ab Generation 1 versiegelt (`INCOMPAT_SEALED_SINCE_GENESIS`).
    #[must_use]
    pub fn supports_crypto_erased(&self) -> bool {
        self.key_registry.is_some() && self.manifest.state().sealed_since_genesis()
    }

    /// `true`, wenn der Store Dokument-DEKs verwendet (`INCOMPAT_DOC_DEK` oder internes Flag, `D-229`).
    #[must_use]
    pub fn uses_document_keys(&self) -> bool {
        self.key_registry.is_some()
            && (self.manifest.state().doc_dek() || self.config.seal_documents_internal)
    }

    /// `true`, wenn der Store ab Generation 1 strikt mit Dokument-DEKs versiegelt angelegt wurde
    /// (`INCOMPAT_SEALED_SINCE_GENESIS`, `D-229`).
    #[must_use]
    pub fn is_sealed_since_genesis(&self) -> bool {
        self.key_registry.is_some() && self.manifest.state().sealed_since_genesis()
    }

    /// `true`, wenn Schreibpfade Dokumente mit Dokument-DEKs versiegeln (`D-229`).
    #[must_use]
    pub fn seals_documents(&self) -> bool {
        self.uses_document_keys()
    }

    /// Leitet den Installationsschlüssel deterministisch aus dem Store-Schlüssel ab (`#A3`),
    /// ohne eine Klartextdatei anzulegen; `None` im unverschlüsselten Store.
    pub fn derive_install_key(&self) -> Result<Option<contextra_crypto::InstallKey>> {
        match self.flush_ctx.deps.key_manager.as_deref() {
            Some(km) => Ok(Some(contextra_crypto::InstallKey::from_store_key(km)?)),
            None => Ok(None),
        }
    }

    /// Fail-closed-Prüfung für Schreib-APIs.
    pub(super) fn ensure_open(&self) -> Result<()> {
        if self.closed.load(Ordering::SeqCst) {
            return Err(ContextraError::Storage(STORE_CLOSED_MSG.into()));
        }
        if let Some(cause) = self.pipeline.poison_cause() {
            return Err(ContextraError::Poisoned { cause });
        }
        if let Some(cause) = self.manifest.poison_cause() {
            return Err(ContextraError::Poisoned { cause });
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
    ///
    /// Sperre und Hintergrundaufgaben werden auch bei `Err` freigegeben.
    ///
    /// # Errors
    /// Flush- und Shutdown-Fehler. [`ContextraError::Conflict`], wenn alles Geschriebene
    /// dauerhaft ist, aber gelöschte Daten noch auf der Platte liegen (wie
    /// [`LsmStorage::run_deadline_maintenance`]); das nächste Öffnen holt das Entfernen nach.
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
            // Laufende Schlüssel-I/O abwarten, bevor die Verzeichnissperre fällt (`D-229`).
            // Spätere Zugriffe sehen `closed`, sobald sie die Sperre halten.
            if let Some(registry) = &self.key_registry {
                let _rotation = registry.lock_rotation().await;
                let store = registry.store();
                if let Err(err) = tokio::task::spawn_blocking(move || {
                    drop(store.lock());
                })
                .await
                {
                    tracing::warn!(%err, "Warten auf Schlüsselregistratur beim Schließen abgebrochen");
                }
            }
            if let Some(cause) = self.pipeline.poison_cause() {
                #[expect(clippy::let_underscore_must_use, reason = "D-93/none-is-meaning: Store ist vergiftet; Poisoned wird unten gemeldet und überlagert jeden Shutdown-Fehler")]
                let _ = self.pipeline.shutdown().await;
                self.wait_shutdown().await;
                self.lifetime.release_lock();
                return Err(ContextraError::Poisoned { cause });
            }
            if let Some(cause) = self.manifest.poison_cause() {
                #[expect(clippy::let_underscore_must_use, reason = "D-93/none-is-meaning: Manifest ist vergiftet; Poisoned wird unten gemeldet und überlagert jeden Shutdown-Fehler")]
                let _ = self.pipeline.shutdown().await;
                self.wait_shutdown().await;
                self.lifetime.release_lock();
                return Err(ContextraError::Poisoned { cause });
            }
            let flush_res = self.flush().await;
            // `L-4`: Der Abbruch unten träfe auch eine überfällige Verdichtung. Ein kurzlebiger
            // Prozess entfernte den Rest dann bei keinem Aufruf.
            let overdue = flush_res.is_ok()
                && self
                    .compaction_engine
                    .has_expired(&self.sstables.read().await);
            let deadline_res = if overdue {
                self.compact_overdue().await
            } else {
                Ok(())
            };
            let shut_res = self.pipeline.shutdown().await;
            self.wait_shutdown().await;
            // Erst jetzt ändert niemand mehr Liste oder Tabellen.
            let remnant_res = self.ensure_no_remnants().await;
            self.lifetime.release_lock();
            flush_res?;
            deadline_res?;
            shut_res?;
            remnant_res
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
            || self.manifest.poison_cause().is_some()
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
    pub fn manifest_for_test(&self) -> crate::manifest::Manifest {
        self.manifest.clone()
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
