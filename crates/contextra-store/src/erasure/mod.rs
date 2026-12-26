//! # Erasure-Kernel (`contextra-store`, Ring 1)
//!
//! Implementiert das nicht umgehbare Lösch-Subsystem im primären Speicher:
//! - Durables Auftragsjournal (`journal.log`) mit Pre-Allokation, CRC-32 (IEEE) und Vergiftungsschutz
//! - Synchrones, I/O-freies Read-Gate (`StoreGate`) mit copy-on-write Snapshot und Epoche
//! - Zustandsloser Löschfilter (`EraseFilter`) für MemTable, Flush, Compaction und Replay
//! - Physisches Entfernen in MemTable (`MemTable::retain`), SSTables (1:1-Rewrite) und WAL-Schnitt
//! - Atomare Pending-Delete-Liste (`pending-delete.list`) für crashsichere Datei-Entsorgung
//!
//! ## Invarianten
//! - Zustandswechsel gelten erst nach dauerhaftem Journal-Eintrag; ein Schreibfehler vergiftet
//!   das Journal. Ist es beim Öffnen korrupt, sperrt das Gate fail-closed.
//! - `Sealed` entsteht nur mit `purged`: je erwarteter Schicht ein Zeuge ohne Rest. Vorher sind
//!   ausstehende Dateilöschungen erledigt, Quarantäne-Dateien mit möglichem Rest entsorgt und
//!   das Dateiinventar geprüft.
//! - Ein beendeter Plan bleibt im Journal, bis der Aufrufer ihn verwirft (`forget_completed`),
//!   damit der Löschbeleg nach einem Absturz nachholbar ist. Offene und unbestätigte Pläne
//!   zählen zusammen gegen `max_open_jobs`; darüber weist `accept` mit `Busy` ab. Das Journal
//!   hält damit höchstens 64 Pläne zu je höchstens 1 MiB Schlüsselmustern.
//! - Sperrordnung: `rewrite_gate` (50), `flush_mutex` (100), Kernel-Zustand (150), …,
//!   Gate (960), siehe `lsm::lock_order`.
//!
//! ## Offene Lücken
//! Kein Produktweg setzt bisher `holds` (kein Legal Hold). Der Überblick über die ganze Kette
//! steht in `contextra-engine`, Modul `erasure`.
//!
//! ## Öffentliche Fläche
//! Ausschließlich [`StoreErasureKernel`], [`StoreErasureConfig`], [`BootReport`],
//! [`LegalHoldRecord`] und [`LegalHoldReleaseOutcome`] sind `pub`.

pub(crate) mod filter;
pub(crate) mod gate;
pub mod hold_coord;
pub mod holds;
pub(crate) mod inventory;
pub(crate) mod journal;
pub(crate) mod pending;
pub mod pending_signal;
pub(crate) mod purge_lsm;
pub(crate) mod purge_segments;
pub(crate) mod quarantine;

pub use holds::{LegalHoldRecord, LegalHoldReleaseOutcome};

use crate::erasure::filter::CollapseMap;
use crate::erasure::gate::{GatePhase, JobGate, StoreGate};
use crate::erasure::hold_coord::HoldCoordinator;
use crate::erasure::holds::{synthetic_hold_gate_id, HoldStore};
use crate::erasure::journal::{
    decode_resolved_scope, encode_resolved_scope, is_valid_key_revocation_kind, layer_sort_key,
    Journal, JournalRecord, MAX_KEY_REVOCATION_TARGETS,
};
use crate::erasure::pending::PendingDelete;
use crate::erasure::purge_lsm::{
    build_filter, collect_temp_file_paths, erase_compact_tick, erase_wal_cut, purge_memtables,
    KernelStoreScanner, StoreDeps, StorePrivilegedReader,
};
use contextra_ports::erasure::{
    AcceptReceipt, DocScope, EraseRequest, ErasureKernel, GateReceipt, JobView,
    KeyRevocationTarget, PrivilegedRead, PurgeCx, PurgeOutcome, ResolvedScope, SealReceipt,
};
use contextra_ports::gate::ReadGate;
use contextra_ports::scanner::{LayerScanner, LayerWitness, ScanTechnique, WitnessLayer};
use contextra_ports::BoxFuture;
use contextra_types::{
    Cursor, ErasureError, ErasureException, ErasureId, ErasureIoStage, ErasurePolicy, ErasureState,
    ErasureStatus, Guarantee, LayerErrorKind, LayerProgress, LayerState, LayerStatus, Seq,
    TargetKind,
};
use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, OnceLock};

/// Vorabfüllung des Erasure-Journals. Nicht die Neuschreib-Reserve `RESERVE` (`D-98`,
/// [`crate::segments::DEFAULT_ERASE_RESERVE_BYTES`]), die G3 Platz für Ersatzdateien hält.
const DEFAULT_JOURNAL_RESERVE_BYTES: u64 = 64 * 1024;
const DEFAULT_MAX_OPEN_JOBS: u32 = 64;
const DEFAULT_MAX_PLAN_BYTES: u32 = 16 * 1024 * 1024;
const DEFAULT_ERASE_IO_SHARE: f32 = 0.5;
const DEFAULT_PENDING_RETRY_LIMIT: u32 = 10;

/// Konfiguration für den [`StoreErasureKernel`] (§3.1).
///
/// Besitzt bewusst kein `Default`, da `dir` explizit vom Datenpfad abgeleitet muss.
#[derive(Clone, Debug)]
pub struct StoreErasureConfig {
    /// Ablageverzeichnis für Journal und Pending-Delete-Liste (`<data_dir>/erasure`).
    pub dir: PathBuf,
    /// Vorab reservierter Speicherplatz für das Journal (Default: 64 KiB, lazy bei erstem Job).
    pub reserve_bytes: u64,
    /// Maximale Anzahl Pläne im Journal: offene Aufträge und beendete, deren Folgeschritte der
    /// Aufrufer noch nicht bestätigt hat (Default: 64).
    pub max_open_jobs: u32,
    /// Maximale Bytegröße eines einzelnen Journal-Frames (Default: 16 MiB).
    pub max_plan_bytes: u32,
    /// Anteil der I/O-Bandbreite für physisches Löschen gegenüber Compaction (Default: 0.5).
    pub erase_io_share: f32,
    /// Schwellwert für Wiederholungsversuche bei Pending-Delete vor Alarmierung (Default: 10).
    pub pending_retry_limit: u32,
}

impl StoreErasureConfig {
    /// Erzeugt eine Standardkonfiguration für das angegebene Store-Datenverzeichnis.
    pub fn for_data_dir(data_dir: &Path) -> Self {
        Self {
            dir: data_dir.join("erasure"),
            reserve_bytes: DEFAULT_JOURNAL_RESERVE_BYTES,
            max_open_jobs: DEFAULT_MAX_OPEN_JOBS,
            max_plan_bytes: DEFAULT_MAX_PLAN_BYTES,
            erase_io_share: DEFAULT_ERASE_IO_SHARE,
            pending_retry_limit: DEFAULT_PENDING_RETRY_LIMIT,
        }
    }
}

/// Startbericht des Erasure-Kernels nach Recovery (§5.4).
#[derive(Clone, PartialEq, Eq, Debug, Default)]
pub struct BootReport {
    /// `true`, wenn das Journal korrupt war und der Store im Fail-Closed-Modus gestartet ist.
    pub fail_closed: bool,
    /// Anzahl offener (nicht-terminaler) Aufträge nach Recovery.
    pub jobs_open: u32,
    /// `true`, wenn beim Boot ein unvollständiges Tail-Frame abgeschnitten wurde (CP-13).
    pub torn_tail_truncated: bool,
    /// Anzahl der beim Boot über Pending-Delete entfernten Dateien.
    pub pending_deleted: u32,
    /// SSTable-Pfade, die beim Start als unmanifestiert erkannt wurden.
    pub orphans: Vec<PathBuf>,
}

#[inline]
fn layer_map_key(layer: &WitnessLayer) -> (u8, String) {
    let (tag, name) = layer_sort_key(layer);
    (tag, name.to_string())
}

fn encode_scan_technique(tech: &ScanTechnique) -> u8 {
    match tech {
        ScanTechnique::Structural => 1,
        ScanTechnique::DecryptedView => 2,
        ScanTechnique::IndexIntrospection => 3,
        ScanTechnique::NeedleScan => 4,
        ScanTechnique::NotMeasured(_) => 5,
        ScanTechnique::FeatureDisabled => 6,
    }
}

fn map_revocation_target(
    target: &KeyRevocationTarget,
) -> Result<(contextra_crypto::KeyKind, [u8; 16]), ErasureError> {
    let kind = match target.kind {
        KeyRevocationTarget::KIND_SUBJECT => contextra_crypto::KeyKind::Subject,
        KeyRevocationTarget::KIND_DOCUMENT => contextra_crypto::KeyKind::Document,
        KeyRevocationTarget::KIND_HOLD => contextra_crypto::KeyKind::Hold,
        _ => return Err(ErasureError::InvalidTarget("invalid key revocation kind")),
    };
    Ok((kind, target.id_hash))
}

#[derive(Clone)]
pub(crate) struct Job {
    pub id: ErasureId,
    pub state: ErasureState,
    pub plan: Arc<ResolvedScope>,
    pub policy: ErasurePolicy,
    pub expected_layers: Vec<WitnessLayer>,
    pub gated_seq: Option<Seq>,
    pub layer_cursor: BTreeMap<(u8, String), LayerProgress>,
    pub layer_attempts: BTreeMap<(u8, String), u32>,
    pub layer_remaining: BTreeMap<(u8, String), u64>,
    pub collapse: CollapseMap,
    pub attempt: u32,
    pub guarantee_reached: Guarantee,
    pub exceptions: Vec<ErasureException>,
    pub holds: u32,
    pub requested_at: u64,
    pub gated_at: Option<u64>,
    pub sealed_at: Option<u64>,
    pub purge_started: bool,
    pub keys_destroyed: bool,
    pub revoke_targets: Vec<KeyRevocationTarget>,
    pub keys_base_epoch: Option<u64>,
    pub key_epoch: Option<u64>,
    pub witness_root: Option<[u8; 32]>,
    pub completed_at_ns: Option<u64>,
    pub purged_seq: Option<u64>,
    pub sealed_flag: Arc<AtomicBool>,
    pub raw_records: Vec<JournalRecord>,
}

impl Job {
    fn transition_to(&mut self, next: ErasureState) -> Result<(), ErasureError> {
        if !self.state.can_transition_to(&next) {
            return Err(ErasureError::InvalidTransition);
        }
        self.state = next;
        Ok(())
    }

    fn to_job_gate(&self) -> JobGate {
        JobGate {
            id: self.id,
            scope: Arc::new(self.plan.keys.clone()),
            docs: self.plan.docs.clone(),
            up_to: self.gated_seq.unwrap_or(Seq(u64::MAX)),
            phase: if self.purge_started {
                GatePhase::Erased
            } else {
                GatePhase::Restricted
            },
            reinsert_after_sealed: matches!(
                self.policy.reinsert,
                contextra_types::ReinsertPolicy::AllowAfterSealed
            ),
            sealed: matches!(self.state, ErasureState::Sealed | ErasureState::Completed),
        }
    }

    fn to_status(&self) -> ErasureStatus {
        let mut layers = Vec::with_capacity(self.expected_layers.len());
        for layer in &self.expected_layers {
            let lkey = layer_map_key(layer);
            let progress = self.layer_cursor.get(&lkey);
            let remaining = self.layer_remaining.get(&lkey).copied();
            let attempt = self.layer_attempts.get(&lkey).copied().unwrap_or(0);
            let lstate = match &self.state {
                ErasureState::Requested | ErasureState::Planned | ErasureState::Gating => {
                    LayerState::Pending
                }
                ErasureState::Gated | ErasureState::KeysDestroying => LayerState::Gated,
                ErasureState::Purging => {
                    if let Some(p) = progress {
                        if p.cursor.is_none() {
                            LayerState::Purged
                        } else {
                            LayerState::Purging
                        }
                    } else {
                        LayerState::Gated
                    }
                }
                ErasureState::Verifying => LayerState::Purged,
                ErasureState::Sealed | ErasureState::Completed => LayerState::Verified,
                ErasureState::Failed {
                    layer: failed_layer,
                    ..
                } => {
                    if failed_layer.as_deref() == Some(layer.as_str()) {
                        LayerState::Failed
                    } else {
                        LayerState::Purging
                    }
                }
                ErasureState::Quarantined { layer: q_layer } => {
                    if q_layer == layer.as_str() {
                        LayerState::Quarantined
                    } else {
                        LayerState::Purging
                    }
                }
                _ => LayerState::Pending,
            };
            layers.push(LayerStatus {
                layer: layer.as_str().to_string(),
                state: lstate,
                attempt,
                remaining,
            });
        }

        ErasureStatus {
            id: self.id,
            state: self.state.clone(),
            reached: self.guarantee_reached,
            layers,
            exceptions: self.exceptions.clone(),
            requested_at: self.requested_at,
            gated_at: self.gated_at,
            sealed_at: self.sealed_at,
        }
    }

    fn to_job_view(&self) -> JobView {
        let mut layers_done = Vec::new();
        for layer in &self.expected_layers {
            if let Some(p) = self.layer_cursor.get(&layer_map_key(layer)) {
                if p.cursor.is_none() {
                    layers_done.push(layer.clone());
                }
            }
        }
        JobView {
            id: self.id,
            state: self.state.clone(),
            scope: Arc::clone(&self.plan),
            layers_done,
            attempt: self.attempt,
        }
    }
}

pub(crate) struct KernelState {
    pub jobs: BTreeMap<ErasureId, Job>,
    pub completed_summaries: BTreeMap<ErasureId, ErasureStatus>,
    pub journal: Journal,
}

impl KernelState {
    fn rebuild_collapse_map(&self) -> Arc<CollapseMap> {
        let mut merged = CollapseMap::new();
        for job in self.jobs.values() {
            for (k, seq) in &job.collapse {
                merged
                    .entry(k.clone())
                    .and_modify(|s| {
                        if *seq > *s {
                            *s = *seq;
                        }
                    })
                    .or_insert(*seq);
            }
        }
        Arc::new(merged)
    }
}

/// Zentraler Erasure-Kernel des `contextra-store` (Ring 1).
///
/// Implementiert [`ErasureKernel`].
pub struct StoreErasureKernel {
    cfg: StoreErasureConfig,
    health: Arc<crate::lsm::health::HealthState>,
    clock: Arc<parking_lot::RwLock<Arc<dyn contextra_ports::Clock>>>,
    deps: OnceLock<StoreDeps>,
    gate: Arc<StoreGate>,
    pending: Arc<PendingDelete>,
    holds: Arc<tokio::sync::Mutex<HoldStore>>,
    hold_coord: Arc<HoldCoordinator>,
    state: Arc<crate::lsm::lock_order::OrderedMutex<KernelState>>,
    /// Synchroner Snapshot für `open_jobs()` und `status()` ohne `.await` auf Rang 150.
    status_cache: Arc<parking_lot::RwLock<BTreeMap<ErasureId, ErasureStatus>>>,
    open_views_cache: Arc<parking_lot::RwLock<Vec<JobView>>>,
    sealed_flags_cache: Arc<parking_lot::RwLock<BTreeMap<ErasureId, Arc<AtomicBool>>>>,
    global_collapse: Arc<parking_lot::RwLock<Arc<CollapseMap>>>,
    /// Monotone Zeit der letzten Sichtung je Quarantäne-Datei; das Alter selbst liegt
    /// dauerhaft in [`quarantine::LEDGER_FILE`].
    quarantine_first_seen: parking_lot::Mutex<BTreeMap<PathBuf, u64>>,
}

impl StoreErasureKernel {
    /// B-502 (`D-197`): Lehnt Löschaufträge ab, die den Manifestschlüssel einer aktiven Quelle
    /// entfernen würden, da das Dokument danach dauerhaft unbeschreibbar wäre.
    async fn ensure_no_active_manifest_in_scope(
        &self,
        plan: &ResolvedScope,
    ) -> Result<(), ErasureError> {
        let Some(deps) = self.deps.get() else {
            return Ok(());
        };
        for (pattern, verdict) in plan.keys.rules() {
            if *verdict != contextra_ports::erasure::Verdict::In {
                continue;
            }
            let contextra_ports::erasure::KeyPattern::Exact(raw) = pattern else {
                continue;
            };
            let Some((tenant, col, doc_key)) = crate::record::decode_manifest_key(raw) else {
                continue;
            };
            let info = deps
                .pipeline
                .source_info(tenant, col, doc_key)
                .await
                .map_err(|e| ErasureError::Io(e.to_string()))?;
            if matches!(
                info,
                Some(ref rec) if rec.state == crate::lsm::catalog_state::SourceState::Active
            ) {
                return Err(ErasureError::InvalidTarget(
                    "cannot erase manifest key of an active source",
                ));
            }
        }
        Ok(())
    }

    /// A-4: idempotenter Übergang nach `Purging`, extrahiert aus `purge_store`.
    /// Liefert Scope und Versuchszähler aus derselben Sperre zurück.
    pub(crate) async fn begin_purge_inner(
        &self,
        id: ErasureId,
    ) -> Result<(Arc<ResolvedScope>, u32), ErasureError> {
        // Vor `PurgeStart` steht alles bis zum Gate in den SSTables und hinter dem WAL-Schnitt
        // (`B-585`). Ab dann darf die Bereinigung Katalogzeilen entfernen und das Öffnen sie
        // verwerfen; stünde das Ausblenden nur im WAL, träfe der Replay auf eine unbekannte
        // Quelle. Ohne `state`-Sperre, der Schnitt nimmt eigene.
        let first_start = {
            let ks = self.state.lock().await;
            if ks.journal.is_poisoned() {
                return Err(ErasureError::JournalPoisoned);
            }
            let job = ks.jobs.get(&id).ok_or(ErasureError::NotFound)?;
            // Fail-Closed-Guard: Ein Auftrag mit Widerrufsplan darf niemals an `destroy_keys`
            // vorbei in `Purging` übergehen (`B-573`, `L-7`).
            if !job.revoke_targets.is_empty() && !job.keys_destroyed {
                return Err(ErasureError::InvalidTransition);
            }
            job.gated_seq.is_some() && !job.purge_started
        };
        if first_start {
            let filter = build_filter(&self.gate, &self.collapse_snapshot());
            erase_wal_cut(self.deps_ref()?, &self.gate, &filter, None, &self.pending).await?;
        }
        // `AP4`: Vor dem Umschalten auf `GatePhase::Erased` prüfen, welche ehemals als
        // `Restricted` gesperrten Dokumente inzwischen ohne aktiven Hold sind (`ReadyToPurge`),
        // damit `DiscardRule::MayDrop` sie nun physisch bereinigen darf. Aktive Holds bleiben
        // geschützt im Gate.
        let (clear_hashes, drop_hold_gates) = {
            let snap = self.gate.snapshot();
            if snap.restricted_doc_hashes.is_empty() {
                (Vec::new(), Vec::new())
            } else {
                let holds = self.holds.lock().await;
                let mut unheld = Vec::new();
                let mut drop_ids = Vec::new();
                for hash in &snap.restricted_doc_hashes {
                    if holds.get_doc(hash).is_none() {
                        unheld.push(*hash);
                        drop_ids.push(synthetic_hold_gate_id(hash));
                    }
                }
                (unheld, drop_ids)
            }
        };
        let mut ks = self.state.lock().await;
        if ks.journal.is_poisoned() {
            return Err(ErasureError::JournalPoisoned);
        }
        let job = ks.jobs.get(&id).ok_or(ErasureError::NotFound)?;
        if !job.revoke_targets.is_empty() && !job.keys_destroyed {
            return Err(ErasureError::InvalidTransition);
        }
        let valid_state = matches!(
            job.state,
            ErasureState::Gated
                | ErasureState::KeysDestroying
                | ErasureState::Purging
                | ErasureState::Verifying
                | ErasureState::Failed { .. }
                | ErasureState::Quarantined { .. }
        );
        if !valid_state || job.gated_seq.is_none() {
            return Err(ErasureError::InvalidTransition);
        }
        let resume_transition = !matches!(&job.state, ErasureState::Purging);
        let scope = Arc::clone(&job.plan);
        let attempt = job.attempt;

        if !job.purge_started || resume_transition {
            let previous = job.state.clone();
            if !previous.can_transition_to(&ErasureState::Purging) {
                return Err(ErasureError::InvalidTransition);
            }
            let now = self.clock.read().now_unix_nanos();
            let rec = JournalRecord::PurgeStart { id, ts: now };
            if let Err(e) = ks.journal.append_batch(std::slice::from_ref(&rec)).await {
                self.health.poison_journal();
                return Err(e);
            }
            if let Some(job_mut) = ks.jobs.get_mut(&id) {
                job_mut.purge_started = true;
                job_mut.transition_to(ErasureState::Purging)?;
                job_mut.raw_records.push(rec);
                let jg = job_mut.to_job_gate();
                if clear_hashes.is_empty() {
                    self.gate
                        .install_snapshot(|s, ep| s.with_upserted_job(ep, jg.clone()));
                } else {
                    self.gate.install_snapshot(|s, ep| {
                        s.with_upserted_job_clearing_unheld(
                            ep,
                            jg.clone(),
                            &clear_hashes,
                            &drop_hold_gates,
                        )
                    });
                }
            }
            self.refresh_caches(&ks);
        }
        Ok((scope, attempt))
    }
    /// Öffnet den Erasure-Kernel im Klartext-Journal-Modus (`v1`), validiert das Journal
    /// und rekonstruiert aktive Gates (§5.4).
    ///
    /// Delegiert an [`Self::open_early_with_key`] mit `key_manager = None`.
    #[cfg(test)]
    pub(crate) async fn open_early(
        cfg: StoreErasureConfig,
        data_dir: PathBuf,
        io: crate::io_seam::StoreIo,
        health: Arc<crate::lsm::health::HealthState>,
        clock: Arc<parking_lot::RwLock<Arc<dyn contextra_ports::Clock>>>,
    ) -> Result<(Self, BootReport, Vec<PathBuf>), ErasureError> {
        Self::open_early_with_key(cfg, data_dir, io, health, clock, None).await
    }

    /// Öffnet den Erasure-Kernel optional mit Store-DEK (`v2`-Journal, `AP3-6`), validiert das
    /// Journal und rekonstruiert aktive Gates (§5.4).
    ///
    /// # Fehler
    /// Liefert [`ErasureError::Io`] bei Basis-Verzeichnisfehlern.
    /// Bei korruptem Journal oder fehlendem/falschem Schlüssel startet der Kernel im
    /// Fail-Closed-Modus (`BootReport::fail_closed = true`).
    ///
    /// # Crash
    /// Schneidet unvollständige Tail-Frames ab (CP-13). Löscht keine Dateien: verwaiste Temp-Dateien
    /// gehen als Pfadliste zurück und werden mit [`Self::boot_cleanup`] abgeräumt.
    pub(crate) async fn open_early_with_key(
        cfg: StoreErasureConfig,
        data_dir: PathBuf,
        io: crate::io_seam::StoreIo,
        health: Arc<crate::lsm::health::HealthState>,
        clock: Arc<parking_lot::RwLock<Arc<dyn contextra_ports::Clock>>>,
        key_manager: Option<Arc<contextra_crypto::KeyManager>>,
    ) -> Result<(Self, BootReport, Vec<PathBuf>), ErasureError> {
        // Alt-Verzeichnis-Kompatibilität (SPEC §5.5): altes ledger.log protokollieren und ignorieren.
        let legacy_ledger = cfg.dir.join("ledger.log");
        if io.exists(&legacy_ledger).await.unwrap_or(false) {
            tracing::info!(
                path = %legacy_ledger.display(),
                "ignoring legacy erasure ledger.log (D-34 Rev. 6 / SPEC §5.5)"
            );
        }

        let pending = Arc::new(
            PendingDelete::open(
                io.clone(),
                &cfg.dir,
                data_dir.clone(),
                cfg.pending_retry_limit,
            )
            .await?,
        );

        let holds_open =
            HoldStore::open_with_key(io.clone(), cfg.dir.clone(), key_manager.clone()).await?;
        let hold_coord = Arc::new(HoldCoordinator::new());

        let j_open = Journal::open_with_key(
            io.clone(),
            cfg.dir.clone(),
            cfg.reserve_bytes,
            cfg.max_plan_bytes,
            key_manager,
        )
        .await?;

        let gate = Arc::new(StoreGate::new());

        // Zustandsautomat aus den gelesenen Journal-Records rekonstruieren (§5.4.3)
        let mut jobs: BTreeMap<ErasureId, Job> = BTreeMap::new();
        let mut invalid_state_history = false;
        for rec in &j_open.records {
            if Self::apply_record_to_jobs(&mut jobs, rec).is_err() {
                invalid_state_history = true;
                break;
            }
        }

        // Ohne Plan kennt der Auftrag keinen Schlüssel und `accept` hat ihn nie bestätigt: Er
        // könnte nie enden und belegte dauerhaft einen Platz von `max_open_jobs`.
        jobs.retain(|_, j| !matches!(j.state, ErasureState::Requested));

        if j_open.corrupt || invalid_state_history || holds_open.corrupt {
            // I-7: Unlesbare oder unzulässige Journal-Historie oder korrupte holds.bin fail-closed behandeln.
            j_open.journal.poison();
            gate.set_fail_closed();
            health.poison_journal();
            let ks = KernelState {
                jobs: BTreeMap::new(),
                completed_summaries: BTreeMap::new(),
                journal: j_open.journal,
            };
            let kernel = Self {
                cfg,
                health,
                clock,
                deps: OnceLock::new(),
                gate,
                pending,
                holds: Arc::new(tokio::sync::Mutex::new(holds_open.store)),
                hold_coord,
                state: Arc::new(crate::lsm::lock_order::OrderedMutex::new(
                    crate::lsm::lock_order::RANK_ERASURE_KERNEL,
                    ks,
                )),
                status_cache: Arc::new(parking_lot::RwLock::new(BTreeMap::new())),
                open_views_cache: Arc::new(parking_lot::RwLock::new(Vec::new())),
                sealed_flags_cache: Arc::new(parking_lot::RwLock::new(BTreeMap::new())),
                global_collapse: Arc::new(parking_lot::RwLock::new(Arc::new(CollapseMap::new()))),
                quarantine_first_seen: parking_lot::Mutex::new(BTreeMap::new()),
            };
            let report = BootReport {
                fail_closed: true,
                jobs_open: 0,
                torn_tail_truncated: false,
                pending_deleted: 0,
                orphans: Vec::new(),
            };
            return Ok((kernel, report, Vec::new()));
        }

        // Hier wird nichts gelöscht: Ohne angehängtes Manifest kennt `drain_pending` keine
        // referenzierten Dateien (B-511). Siehe `boot_cleanup`.
        let temp_paths = collect_temp_file_paths(&data_dir, &j_open.records);

        // Gate für jeden aktiven Auftrag ab GateIntent laden (§5.4.4)
        let mut gate_jobs = Vec::new();
        for job in jobs.values() {
            if job.state.gate_active() && !job.state.is_terminal() {
                gate_jobs.push(Arc::new(job.to_job_gate()));
            }
        }

        // `AP4`: Persistierte Legal Holds in `HoldCoordinator` und `StoreGate` hydrieren,
        // damit ein Neustart weder gehaltene Dokumente vergisst noch `Restricted` öffnet.
        let mut restricted_doc_hashes = std::collections::BTreeSet::new();
        let mut existing_gate_ids: std::collections::BTreeSet<ErasureId> =
            gate_jobs.iter().map(|j| j.id).collect();
        for doc in holds_open.store.docs().values() {
            let hold_ids: std::collections::BTreeSet<String> = doc.holds.keys().cloned().collect();
            hold_coord.restore_held_with_erasure(
                doc.doc_key_hash.to_vec(),
                hold_ids,
                doc.restricted,
                doc.erasure_id,
            );
            if doc.restricted {
                restricted_doc_hashes.insert(doc.doc_key_hash);
                let gate_id = doc
                    .erasure_id
                    .unwrap_or_else(|| synthetic_hold_gate_id(&doc.doc_key_hash));
                if existing_gate_ids.insert(gate_id) {
                    match contextra_ports::erasure::KeyScope::new(vec![(
                        contextra_ports::erasure::KeyPattern::Exact(doc.doc_key_hash.to_vec()),
                        contextra_ports::erasure::Verdict::In,
                    )]) {
                        Ok(scope) => {
                            gate_jobs.push(Arc::new(JobGate {
                                id: gate_id,
                                scope: Arc::new(scope),
                                docs: Vec::new(),
                                up_to: Seq(u64::MAX),
                                phase: GatePhase::Restricted,
                                reinsert_after_sealed: false,
                                sealed: false,
                            }));
                        }
                        Err(err) => {
                            tracing::warn!(error = %err, "Konnte Restricted-Gate-Scope beim Boot nicht bauen");
                        }
                    }
                }
            }
        }
        if !gate_jobs.is_empty() || !restricted_doc_hashes.is_empty() {
            gate.install_snapshot(|_old, ep| {
                GateSnapshot::from_jobs_and_restricted(
                    ep,
                    gate_jobs.clone(),
                    restricted_doc_hashes.clone(),
                )
            });
        }

        let jobs_open = u32::try_from(jobs.values().filter(|j| !j.state.is_terminal()).count())
            .unwrap_or(u32::MAX);
        let ks = KernelState {
            jobs,
            completed_summaries: BTreeMap::new(),
            journal: j_open.journal,
        };
        let collapse_arc = ks.rebuild_collapse_map();

        let status_map: BTreeMap<ErasureId, ErasureStatus> =
            ks.jobs.iter().map(|(id, j)| (*id, j.to_status())).collect();
        let open_views: Vec<JobView> = ks
            .jobs
            .values()
            .filter(|j| !j.state.is_terminal())
            .map(Job::to_job_view)
            .collect();
        let sealed_flags: BTreeMap<ErasureId, Arc<AtomicBool>> = ks
            .jobs
            .iter()
            .map(|(id, j)| (*id, Arc::clone(&j.sealed_flag)))
            .collect();

        let kernel = Self {
            cfg,
            health,
            clock,
            deps: OnceLock::new(),
            gate,
            pending,
            holds: Arc::new(tokio::sync::Mutex::new(holds_open.store)),
            hold_coord,
            state: Arc::new(crate::lsm::lock_order::OrderedMutex::new(
                crate::lsm::lock_order::RANK_ERASURE_KERNEL,
                ks,
            )),
            status_cache: Arc::new(parking_lot::RwLock::new(status_map)),
            open_views_cache: Arc::new(parking_lot::RwLock::new(open_views)),
            sealed_flags_cache: Arc::new(parking_lot::RwLock::new(sealed_flags)),
            global_collapse: Arc::new(parking_lot::RwLock::new(collapse_arc)),
            quarantine_first_seen: parking_lot::Mutex::new(BTreeMap::new()),
        };

        let report = BootReport {
            fail_closed: false,
            jobs_open,
            torn_tail_truncated: j_open.torn_tail_truncated,
            pending_deleted: 0,
            orphans: Vec::new(),
        };
        Ok((kernel, report, temp_paths))
    }

    /// Arbeitet `pending-delete.list` und die Temp-Dateien aus `TempFile`-Frames ab
    /// (§5.4.7, CP-15, CP-17, CP-18) und liefert die Zahl der entfernten Dateien.
    ///
    /// Erst nach `attach_manifest` aufrufen: Nur dann bleiben vom Manifest referenzierte
    /// Dateien auch bei einem veralteten Listeneintrag erhalten (B-511).
    pub(crate) async fn boot_cleanup(&self, temp_paths: &[PathBuf]) -> Result<u32, ErasureError> {
        let mut deleted = self.pending.drain_pending().await?;
        if !temp_paths.is_empty() {
            deleted = deleted.saturating_add(self.pending.remove_after_commit(temp_paths).await?);
        }
        Ok(deleted)
    }

    pub(crate) fn attach_deps(&self, deps: StoreDeps) {
        self.gate.set_store_id(deps.manifest.state().store_id());
        if self.deps.set(deps).is_err() {
            tracing::warn!("erasure kernel store deps already attached");
        }
    }

    pub(crate) fn holds_store(&self) -> &Arc<tokio::sync::Mutex<HoldStore>> {
        &self.holds
    }

    pub(crate) fn hold_coord(&self) -> &Arc<HoldCoordinator> {
        &self.hold_coord
    }

    pub(crate) async fn held_doc_dek_hashes(&self) -> Vec<[u8; 16]> {
        self.holds.lock().await.held_dek_hashes_16()
    }

    /// Prüft synchron über `open_views_cache`, ob für dieses Dokument bereits ein aktiver
    /// Löschauftrag im Gate oder im Purge läuft (verhindert späte Holds nach `publish_gate`).
    pub(crate) fn has_active_erasure_for_doc(&self, tenant: u32, col: u32, doc_key: &str) -> bool {
        let Ok(dk) = contextra_types::DocKey::try_new(doc_key.as_bytes().to_vec()) else {
            return false;
        };
        let mkey = crate::record::manifest_key(
            contextra_types::TenantId(u64::from(tenant)),
            contextra_types::CatalogColId(col),
            &dk,
        );
        let views = self.open_views_cache.read();
        views.iter().any(|v| {
            matches!(
                v.state,
                ErasureState::Gating
                    | ErasureState::Gated
                    | ErasureState::KeysDestroying
                    | ErasureState::Purging
                    | ErasureState::Verifying
            ) && crate::erasure::gate::scope_contains(&v.scope.keys, mkey.as_ref())
        })
    }

    async fn active_holds_blocking_key_targets(
        &self,
        targets: &[KeyRevocationTarget],
        plan: &ResolvedScope,
    ) -> Vec<String> {
        let store_id = self.deps.get().map(|d| d.manifest.state().store_id());
        let mut matched = std::collections::BTreeSet::new();
        {
            let holds = self.holds.lock().await;
            for h in holds.matching_holds_for_key_targets(store_id, targets) {
                matched.insert(h);
            }
            if targets
                .iter()
                .any(|t| t.kind == KeyRevocationTarget::KIND_SUBJECT)
            {
                for h in holds.matching_holds_for_scope(store_id, plan) {
                    matched.insert(h);
                }
            }
        }
        for t in targets {
            if t.kind == KeyRevocationTarget::KIND_DOCUMENT
                && self.hold_coord.has_active_or_rekeying_prefix16(&t.id_hash)
            {
                matched.insert("active-rekeying".to_string());
            }
        }
        matched.into_iter().collect()
    }

    async fn active_holds_blocking_job(
        &self,
        targets: &[KeyRevocationTarget],
        plan: &ResolvedScope,
    ) -> Vec<String> {
        let store_id = self.deps.get().map(|d| d.manifest.state().store_id());
        let mut matched = std::collections::BTreeSet::new();
        {
            let holds = self.holds.lock().await;
            for h in holds.matching_holds_for_key_targets(store_id, targets) {
                matched.insert(h);
            }
            for h in holds.matching_holds_for_scope(store_id, plan) {
                matched.insert(h);
            }
        }
        for t in targets {
            if t.kind == KeyRevocationTarget::KIND_DOCUMENT
                && self.hold_coord.has_active_or_rekeying_prefix16(&t.id_hash)
            {
                matched.insert("active-rekeying".to_string());
            }
        }
        matched.into_iter().collect()
    }

    fn deps_ref(&self) -> Result<&StoreDeps, ErasureError> {
        self.deps
            .get()
            .ok_or_else(|| ErasureError::Io("erasure kernel store deps not yet attached".into()))
    }

    fn apply_record_to_jobs(
        jobs: &mut BTreeMap<ErasureId, Job>,
        rec: &JournalRecord,
    ) -> Result<(), ErasureError> {
        match rec {
            JournalRecord::Requested {
                id,
                target_hash: _,
                reason: _,
                policy,
                ts,
            } => {
                // `Requested` ohne `Planned` ist ein abgerissener, nie bestätigter Auftrag; eine
                // Wiederholung mit derselben ID beginnt ihn neu.
                if jobs
                    .get(id)
                    .is_some_and(|j| !matches!(j.state, ErasureState::Requested))
                {
                    return Err(ErasureError::InvalidTransition);
                }
                let job = Job {
                    id: *id,
                    state: ErasureState::Requested,
                    plan: Arc::new(ResolvedScope {
                        id: *id,
                        target_kind: TargetKind::Subject,
                        keys: contextra_ports::erasure::KeyScope::default(),
                        docs: Vec::new(),
                        plan_hash: [0u8; 32],
                        unprovenanced: 0,
                        expected_layers: Vec::new(),
                    }),
                    policy: policy.clone(),
                    expected_layers: Vec::new(),
                    gated_seq: None,
                    layer_cursor: BTreeMap::new(),
                    layer_attempts: BTreeMap::new(),
                    layer_remaining: BTreeMap::new(),
                    collapse: CollapseMap::new(),
                    attempt: 0,
                    guarantee_reached: Guarantee::NONE,
                    exceptions: Vec::new(),
                    holds: 0,
                    requested_at: *ts,
                    gated_at: None,
                    sealed_at: None,
                    purge_started: false,
                    keys_destroyed: false,
                    revoke_targets: Vec::new(),
                    keys_base_epoch: None,
                    key_epoch: None,
                    witness_root: None,
                    completed_at_ns: None,
                    purged_seq: None,
                    sealed_flag: Arc::new(AtomicBool::new(false)),
                    raw_records: vec![rec.clone()],
                };
                jobs.insert(*id, job);
            }
            JournalRecord::Planned {
                id,
                expected_layers,
                plan_blob,
                ..
            } => {
                if let Some(job) = jobs.get_mut(id) {
                    let scope = decode_resolved_scope(plan_blob)?;
                    job.transition_to(ErasureState::Planned)?;
                    job.plan = Arc::new(scope);
                    job.expected_layers = expected_layers.clone();
                    job.raw_records.push(rec.clone());
                } else {
                    return Err(ErasureError::InvalidTransition);
                }
            }
            JournalRecord::KeyPlan { id, targets } => {
                if let Some(job) = jobs.get_mut(id) {
                    if !matches!(job.state, ErasureState::Planned) {
                        return Err(ErasureError::InvalidTransition);
                    }
                    job.revoke_targets = targets.clone();
                    job.raw_records.push(rec.clone());
                } else {
                    return Err(ErasureError::InvalidTransition);
                }
            }
            JournalRecord::GateIntent { id, .. } => {
                if let Some(job) = jobs.get_mut(id) {
                    job.transition_to(ErasureState::Gating)?;
                    job.raw_records.push(rec.clone());
                } else {
                    return Err(ErasureError::InvalidTransition);
                }
            }
            JournalRecord::Gated {
                id, gated_seq, ts, ..
            } => {
                if let Some(job) = jobs.get_mut(id) {
                    job.transition_to(ErasureState::Gated)?;
                    job.gated_seq = Some(Seq(*gated_seq));
                    job.gated_at = Some(*ts);
                    job.guarantee_reached = Guarantee {
                        gated: true,
                        purged: false,
                        crypto_erased: false,
                    };
                    job.raw_records.push(rec.clone());
                } else {
                    return Err(ErasureError::InvalidTransition);
                }
            }
            JournalRecord::KeysDestroying {
                id,
                vault_generation,
            } => {
                if let Some(job) = jobs.get_mut(id) {
                    job.transition_to(ErasureState::KeysDestroying)?;
                    job.keys_base_epoch = Some(*vault_generation);
                    // `D-222` Nr. 11: `keys_destroyed` bleibt `false`, bis `KeysDestroyed`
                    // nach `revoke_many` + `MANIFEST` + `overwrite_previous` im Journal steht.
                    job.raw_records.push(rec.clone());
                } else {
                    return Err(ErasureError::InvalidTransition);
                }
            }
            JournalRecord::KeysDestroyed { id, key_epoch } => {
                if let Some(job) = jobs.get_mut(id) {
                    if !matches!(job.state, ErasureState::KeysDestroying) {
                        return Err(ErasureError::InvalidTransition);
                    }
                    job.keys_destroyed = true;
                    job.key_epoch = Some(*key_epoch);
                    job.raw_records.push(rec.clone());
                } else {
                    return Err(ErasureError::InvalidTransition);
                }
            }
            JournalRecord::PurgeStart { id, .. } => {
                if let Some(job) = jobs.get_mut(id) {
                    job.transition_to(ErasureState::Purging)?;
                    job.purge_started = true;
                    job.raw_records.push(rec.clone());
                } else {
                    return Err(ErasureError::InvalidTransition);
                }
            }
            JournalRecord::LayerProgress {
                id,
                layer,
                cursor,
                units_done,
                bytes_freed,
                attempt,
            } => {
                if let Some(job) = jobs.get_mut(id) {
                    let c = if cursor.is_empty() {
                        None
                    } else {
                        Some(Cursor::new(cursor.clone())?)
                    };
                    job.layer_cursor.insert(
                        layer_map_key(layer),
                        LayerProgress {
                            cursor: c,
                            units_done: *units_done,
                            bytes_freed: *bytes_freed,
                        },
                    );
                    job.layer_attempts.insert(layer_map_key(layer), *attempt);
                    job.raw_records.push(rec.clone());
                }
            }
            JournalRecord::StoreProgress { id, .. } | JournalRecord::TempFile { id, .. } => {
                if let Some(job) = jobs.get_mut(id) {
                    job.raw_records.push(rec.clone());
                }
            }
            JournalRecord::CollapseKeys { id, entries } => {
                if let Some(job) = jobs.get_mut(id) {
                    for (k, keep_from) in entries {
                        job.collapse
                            .entry(k.clone())
                            .and_modify(|s| {
                                if Seq(*keep_from) > *s {
                                    *s = Seq(*keep_from);
                                }
                            })
                            .or_insert(Seq(*keep_from));
                    }
                    job.raw_records.push(rec.clone());
                }
            }
            JournalRecord::Verified {
                id, witness_root, ..
            } => {
                if let Some(job) = jobs.get_mut(id) {
                    if !matches!(job.state, ErasureState::Verifying) {
                        job.transition_to(ErasureState::Verifying)?;
                    }
                    job.witness_root = Some(*witness_root);
                    job.raw_records.push(rec.clone());
                } else {
                    return Err(ErasureError::InvalidTransition);
                }
            }
            JournalRecord::Sealed {
                id,
                guarantee,
                exceptions,
            } => {
                if let Some(job) = jobs.get_mut(id) {
                    // Ältere Fassungen versiegelten auch ohne `purged`; `complete` lehnte das für
                    // immer ab. Ohne Beleg bleibt der Auftrag in der Prüfung und läuft weiter.
                    if (guarantee & 2) == 0 {
                        if !matches!(job.state, ErasureState::Verifying) {
                            return Err(ErasureError::InvalidTransition);
                        }
                        job.exceptions = exceptions.clone();
                        job.raw_records.push(rec.clone());
                        return Ok(());
                    }
                    job.transition_to(ErasureState::Sealed)?;
                    job.sealed_flag.store(true, Ordering::Release);
                    job.guarantee_reached = Guarantee::new(
                        (guarantee & 1) != 0,
                        (guarantee & 2) != 0,
                        (guarantee & 4) != 0,
                    )
                    .unwrap_or(Guarantee::NONE);
                    // Live/Replay-Parität (WP-E0, Crash nach `Sealed`): `seal()` setzt `purged`
                    // nur, wenn für *jeden* erwarteten Layer ein Zeuge mit `remaining == 0`
                    // vorlag. Diese Belegung ist damit aus dem Record exakt ableitbar und wird
                    // rekonstruiert, sonst lehnt `complete()` nach Neustart dauerhaft ab.
                    // Ohne `purged` bleibt `layer_remaining` leer ⇒ `complete()` fail-closed.
                    if job.guarantee_reached.purged {
                        let keys: Vec<_> = job.expected_layers.iter().map(layer_map_key).collect();
                        for key in keys {
                            job.layer_remaining.insert(key, 0);
                        }
                    }
                    job.exceptions = exceptions.clone();
                    job.raw_records.push(rec.clone());
                } else {
                    return Err(ErasureError::InvalidTransition);
                }
            }
            JournalRecord::Completed { id, ts } => {
                if let Some(job) = jobs.get_mut(id) {
                    job.transition_to(ErasureState::Completed)?;
                    job.completed_at_ns = Some(*ts);
                    job.sealed_flag.store(true, Ordering::Release);
                    job.raw_records.push(rec.clone());
                } else {
                    return Err(ErasureError::InvalidTransition);
                }
            }
            JournalRecord::CompletedV2 { id, ts, purged_seq } => {
                if let Some(job) = jobs.get_mut(id) {
                    job.transition_to(ErasureState::Completed)?;
                    job.completed_at_ns = Some(*ts);
                    job.purged_seq = Some(*purged_seq);
                    job.sealed_flag.store(true, Ordering::Release);
                    job.raw_records.push(rec.clone());
                } else {
                    return Err(ErasureError::InvalidTransition);
                }
            }
            JournalRecord::Failed {
                id, layer, attempt, ..
            } => {
                if let Some(job) = jobs.get_mut(id) {
                    let gated = job.state.reached().gated;
                    job.transition_to(ErasureState::Failed {
                        layer: layer.as_ref().map(|l| l.as_str().to_string()),
                        attempt: *attempt,
                        gated,
                    })?;
                    job.attempt = *attempt;
                    job.raw_records.push(rec.clone());
                } else {
                    return Err(ErasureError::InvalidTransition);
                }
            }
            JournalRecord::Quarantined { id, layer } => {
                if let Some(job) = jobs.get_mut(id) {
                    job.transition_to(ErasureState::Quarantined {
                        layer: layer.as_str().to_string(),
                    })?;
                    job.raw_records.push(rec.clone());
                } else {
                    return Err(ErasureError::InvalidTransition);
                }
            }
            // Ältere Journale: ohne Auftragsbezug, die nächste Verdichtung verwirft den Satz.
            JournalRecord::Summary { .. } => {}
        }
        Ok(())
    }

    /// Nach dem WAL-Replay + Start-Flush: für Aufträge mit `GateIntent` ohne `Gated`
    /// das `Gated{gated_seq = last_applied_seq}` nachtragen (§5.4.6, CP-3/CP-4).
    pub(crate) async fn finalize_boot_gates(
        &self,
        last_applied_seq: u64,
    ) -> Result<(), ErasureError> {
        if self.gate.is_fail_closed() {
            return Ok(());
        }
        let mut ks = self.state.lock().await;
        let now = self.clock.read().now_unix_nanos();
        let mut to_append = Vec::new();
        let mut updated_ids = Vec::new();

        for (id, job) in ks.jobs.iter() {
            if matches!(job.state, ErasureState::Gating) && job.gated_seq.is_none() {
                let next_ep = self.gate.epoch().saturating_add(1);
                to_append.push(JournalRecord::Gated {
                    id: *id,
                    gated_seq: last_applied_seq,
                    epoch: next_ep,
                    ts: now,
                });
                updated_ids.push(*id);
            }
        }

        if !to_append.is_empty() {
            if let Err(e) = ks.journal.append_batch(&to_append).await {
                self.health.poison_journal();
                return Err(e);
            }
            for (idx, id) in updated_ids.iter().enumerate() {
                if let Some(rec) = to_append.get(idx) {
                    if let Some(job) = ks.jobs.get_mut(id) {
                        job.gated_seq = Some(Seq(last_applied_seq));
                        job.gated_at = Some(now);
                        job.transition_to(ErasureState::Gated)?;
                        job.guarantee_reached = Guarantee {
                            gated: true,
                            purged: false,
                            crypto_erased: false,
                        };
                        job.raw_records.push(rec.clone());
                        let jg = job.to_job_gate();
                        self.gate
                            .install_snapshot(|s, ep| s.with_upserted_job(ep, jg.clone()));
                    }
                }
            }
            self.refresh_caches(&ks);
        }
        Ok(())
    }

    pub(crate) fn gate_ref(&self) -> &Arc<StoreGate> {
        &self.gate
    }

    pub(crate) fn pending_ref(&self) -> &Arc<PendingDelete> {
        &self.pending
    }

    pub(crate) fn collapse_snapshot(&self) -> Arc<CollapseMap> {
        Arc::clone(&self.global_collapse.read())
    }

    pub(crate) fn global_collapse_handle(&self) -> Arc<parking_lot::RwLock<Arc<CollapseMap>>> {
        Arc::clone(&self.global_collapse)
    }

    /// Registriert Version-Collapse-Einträge (A-1) durabel im Journal und RAM (§7.2).
    ///
    /// # Fehler
    /// Liefert [`ErasureError::JournalPoisoned`], [`ErasureError::NotFound`] oder
    /// [`ErasureError::InvalidTransition`] bzw. [`ErasureError::Io`] bei Schreibfehlern.
    /// # Crash
    /// Write-Ahead-Protokollierung; unvollständige Batches bleiben ohne RAM-Übernahme.
    pub async fn register_collapse(
        &self,
        id: ErasureId,
        entries: Vec<(Vec<u8>, u64)>,
    ) -> Result<(), ErasureError> {
        if entries.is_empty() {
            return Ok(());
        }
        let mut ks = self.state.lock().await;
        if ks.journal.is_poisoned() {
            return Err(ErasureError::JournalPoisoned);
        }
        let job = ks.jobs.get(&id).ok_or(ErasureError::NotFound)?;
        if job.state.is_terminal() {
            return Err(ErasureError::InvalidTransition);
        }

        for chunk in entries.chunks(1024) {
            let rec = JournalRecord::CollapseKeys {
                id,
                entries: chunk.to_vec(),
            };
            if let Err(e) = ks.journal.append_batch(std::slice::from_ref(&rec)).await {
                self.health.poison_journal();
                return Err(e);
            }
            if let Some(job_mut) = ks.jobs.get_mut(&id) {
                for (k, keep_from) in chunk {
                    job_mut
                        .collapse
                        .entry(k.clone())
                        .and_modify(|s| {
                            if Seq(*keep_from) > *s {
                                *s = Seq(*keep_from);
                            }
                        })
                        .or_insert(Seq(*keep_from));
                }
                job_mut.raw_records.push(rec);
            }
        }
        let new_collapse = ks.rebuild_collapse_map();
        *self.global_collapse.write() = new_collapse;
        Ok(())
    }

    fn refresh_caches(&self, ks: &KernelState) {
        let mut status_map = self.status_cache.write();
        *status_map = ks.completed_summaries.clone();
        for (id, job) in &ks.jobs {
            status_map.insert(*id, job.to_status());
        }
        let views: Vec<JobView> = ks
            .jobs
            .values()
            .filter(|j| !j.state.is_terminal())
            .map(Job::to_job_view)
            .collect();
        *self.open_views_cache.write() = views;
        let flags: BTreeMap<ErasureId, Arc<AtomicBool>> = ks
            .jobs
            .iter()
            .map(|(id, j)| (*id, Arc::clone(&j.sealed_flag)))
            .collect();
        *self.sealed_flags_cache.write() = flags;
    }

    fn default_expected_layers() -> Vec<WitnessLayer> {
        vec![
            WitnessLayer::LsmMemtable,
            WitnessLayer::SsTableAllLevels,
            WitnessLayer::WalAllSegments,
            WitnessLayer::VectorSegments,
            WitnessLayer::TextSegments,
        ]
    }
}

use crate::erasure::gate::GateSnapshot;

impl ErasureKernel for StoreErasureKernel {
    fn accept<'a>(
        &'a self,
        req: &'a EraseRequest,
        plan: &'a ResolvedScope,
    ) -> BoxFuture<'a, Result<AcceptReceipt, ErasureError>> {
        self.accept_with_keys(req, plan, &[])
    }

    fn accept_with_keys<'a>(
        &'a self,
        req: &'a EraseRequest,
        plan: &'a ResolvedScope,
        targets: &'a [KeyRevocationTarget],
    ) -> BoxFuture<'a, Result<AcceptReceipt, ErasureError>> {
        Box::pin(crate::lsm::lock_order::operation(async move {
            req.target.validate()?;
            if targets.len() > MAX_KEY_REVOCATION_TARGETS {
                return Err(ErasureError::InvalidTarget(
                    "key revocation plan exceeds maximum target count (4096)",
                ));
            }
            for target in targets {
                if !is_valid_key_revocation_kind(target.kind) {
                    return Err(ErasureError::InvalidTarget("invalid key revocation kind"));
                }
            }
            let mut norm_targets = targets.to_vec();
            norm_targets.sort_unstable();
            norm_targets.dedup();

            self.ensure_no_active_manifest_in_scope(plan).await?;

            // `AP4` (`D-222` Nr. 12): Fail-Closed-Guard — kein Schlüsselwiderrufsplan für
            // Ziele unter aktivem Legal Hold.
            if !norm_targets.is_empty()
                && !self
                    .active_holds_blocking_key_targets(&norm_targets, plan)
                    .await
                    .is_empty()
            {
                return Err(ErasureError::InvalidTransition);
            }

            let mut ks = self.state.lock().await;
            if ks.journal.is_poisoned() {
                return Err(ErasureError::JournalPoisoned);
            }

            // (1) Idempotenzprüfung
            if let Some(existing) = ks.jobs.get(&req.id) {
                if existing.plan.plan_hash == plan.plan_hash
                    && existing.revoke_targets == norm_targets
                {
                    return Ok(AcceptReceipt {
                        id: req.id,
                        existing: true,
                    });
                }
                return Err(ErasureError::IdempotencyConflict);
            }

            // (2) max_open_jobs: auch unbestätigte Pläne belegen einen Platz, sonst wächst das
            // Journal unbegrenzt, solange die Folgeschritte scheitern (`B-564`).
            if ks.jobs.len() >= self.cfg.max_open_jobs as usize {
                return Err(ErasureError::Busy {
                    active: u32::try_from(ks.jobs.len()).unwrap_or(u32::MAX),
                });
            }

            // (3) Plan-Größe <= max_plan_bytes
            let plan_blob = encode_resolved_scope(plan)?;
            if plan_blob.len() > self.cfg.max_plan_bytes as usize {
                return Err(ErasureError::InvalidTarget(
                    "resolved plan exceeds max_plan_bytes",
                ));
            }

            let mut expected_layers = Self::default_expected_layers();
            for layer in &plan.expected_layers {
                if !expected_layers.contains(layer) {
                    expected_layers.push(layer.clone());
                }
            }
            let now = self.clock.read().now_unix_nanos();
            let target_hash = *blake3::hash(&req.target.canonical_bytes()).as_bytes();

            let r_req = JournalRecord::Requested {
                id: req.id,
                target_hash,
                reason: req.reason,
                policy: req.policy.clone(),
                ts: now,
            };
            let r_plan = JournalRecord::Planned {
                id: req.id,
                plan_hash: plan.plan_hash,
                expected_layers: expected_layers.clone(),
                plan_blob,
                unprovenanced: plan.unprovenanced,
            };
            let mut batch = vec![r_req, r_plan];
            if !norm_targets.is_empty() {
                batch.push(JournalRecord::KeyPlan {
                    id: req.id,
                    targets: norm_targets.clone(),
                });
            }

            let mut est_bytes = 0u64;
            for rec in &batch {
                est_bytes = est_bytes.saturating_add(ks.journal.estimate_frame_len(rec)? as u64);
            }

            // (4) Platzbedarf prüfen
            if !ks
                .journal
                .has_space_for(est_bytes.saturating_add(self.cfg.reserve_bytes))
            {
                return Err(ErasureError::InsufficientSpace {
                    needed: est_bytes.saturating_add(self.cfg.reserve_bytes),
                    available: 0,
                });
            }

            // (5) Requested + Planned (+ optional KeyPlan) atomar in einem append_batch + sync_data
            if let Err(e) = ks.journal.append_batch(&batch).await {
                self.health.poison_journal();
                return Err(e);
            }

            let mut job = Job {
                id: req.id,
                state: ErasureState::Requested,
                plan: Arc::new(plan.clone()),
                policy: req.policy.clone(),
                expected_layers,
                gated_seq: None,
                layer_cursor: BTreeMap::new(),
                layer_attempts: BTreeMap::new(),
                layer_remaining: BTreeMap::new(),
                collapse: CollapseMap::new(),
                attempt: 0,
                guarantee_reached: Guarantee::NONE,
                exceptions: Vec::new(),
                holds: 0,
                requested_at: now,
                gated_at: None,
                sealed_at: None,
                purge_started: false,
                keys_destroyed: false,
                revoke_targets: norm_targets,
                keys_base_epoch: None,
                key_epoch: None,
                witness_root: None,
                completed_at_ns: None,
                purged_seq: None,
                sealed_flag: Arc::new(AtomicBool::new(false)),
                raw_records: batch,
            };
            job.transition_to(ErasureState::Planned)?;
            ks.jobs.insert(req.id, job);
            self.refresh_caches(&ks);

            Ok(AcceptReceipt {
                id: req.id,
                existing: false,
            })
        }))
    }

    fn destroy_keys<'a>(&'a self, id: ErasureId) -> BoxFuture<'a, Result<u64, ErasureError>> {
        Box::pin(crate::lsm::lock_order::operation(async move {
            let deps = self.deps_ref()?;

            // Phase 0 (`AP4`, `D-222` Nr. 12): Fail-Closed-Vorprüfung gegen persistente Legal
            // Holds und laufendes `HoldRekeying`, bevor `KeysDestroying` ins Journal geschrieben
            // oder irgendein Schlüssel widerrufen wird.
            let (peek_targets, peek_plan) = {
                let ks = self.state.lock().await;
                if ks.journal.is_poisoned() {
                    return Err(ErasureError::JournalPoisoned);
                }
                let job = ks.jobs.get(&id).ok_or(ErasureError::NotFound)?;
                (job.revoke_targets.clone(), Arc::clone(&job.plan))
            };
            if !self
                .active_holds_blocking_job(&peek_targets, &peek_plan)
                .await
                .is_empty()
            {
                return Err(ErasureError::InvalidTransition);
            }

            // Phase 1: Zustand prüfen, ggf. `KeysDestroying` durabel protokollieren, Sperre lösen.
            let (registry, base_epoch, mapped_targets) = {
                let mut ks = self.state.lock().await;
                if ks.journal.is_poisoned() {
                    return Err(ErasureError::JournalPoisoned);
                }
                let job = ks.jobs.get(&id).ok_or(ErasureError::NotFound)?;
                if !matches!(
                    job.state,
                    ErasureState::Gated | ErasureState::KeysDestroying
                ) || job.gated_seq.is_none()
                {
                    return Err(ErasureError::InvalidTransition);
                }
                if job.holds > 0 {
                    return Err(ErasureError::InvalidTransition);
                }
                if job.revoke_targets.iter().any(|t| {
                    t.kind == KeyRevocationTarget::KIND_DOCUMENT
                        && self.hold_coord.has_active_or_rekeying_prefix16(&t.id_hash)
                }) {
                    return Err(ErasureError::InvalidTransition);
                }
                if job.keys_destroyed {
                    return Ok(job.key_epoch.unwrap_or(0));
                }
                if job.revoke_targets.is_empty() {
                    return Ok(deps.manifest.state().epoch_kek_id());
                }
                let Some(registry) = deps.key_registry.clone() else {
                    return Err(ErasureError::InvalidTransition);
                };

                if matches!(job.state, ErasureState::Gated) {
                    let base = deps.manifest.state().epoch_kek_id();
                    let rec = JournalRecord::KeysDestroying {
                        id,
                        vault_generation: base,
                    };
                    if let Err(e) = ks.journal.append_batch(std::slice::from_ref(&rec)).await {
                        self.health.poison_journal();
                        return Err(e);
                    }
                    if let Some(job_mut) = ks.jobs.get_mut(&id) {
                        job_mut.transition_to(ErasureState::KeysDestroying)?;
                        job_mut.keys_base_epoch = Some(base);
                        job_mut.raw_records.push(rec);
                    }
                    self.refresh_caches(&ks);
                }

                let job = ks.jobs.get(&id).ok_or(ErasureError::NotFound)?;
                let base_epoch = job.keys_base_epoch.unwrap_or(0);
                let mapped_targets = job
                    .revoke_targets
                    .iter()
                    .map(map_revocation_target)
                    .collect::<Result<Vec<_>, _>>()?;
                (registry, base_epoch, mapped_targets)
            };

            // Phase 2: Widerruf (`revoke_many` -> `MANIFEST` -> `overwrite_previous`) ohne
            // Kernel-Sperre (`R-5`). Bei Fehler bleibt der Auftrag in `KeysDestroying` mit
            // `keys_destroyed == false` (`D-222` Nr. 11).
            let new_epoch = crate::lsm::engine::revoke_targets(
                &registry,
                &deps.manifest,
                base_epoch,
                &mapped_targets,
            )
            .await
            .map_err(|e| ErasureError::from((ErasureIoStage::Swap, &e)))?;

            // Phase 3: Erst nach abgeschlossenem `MANIFEST` + `overwrite_previous` durabel als
            // `KeysDestroyed` markieren.
            let mut ks = self.state.lock().await;
            if ks.journal.is_poisoned() {
                return Err(ErasureError::JournalPoisoned);
            }
            let job = ks.jobs.get(&id).ok_or(ErasureError::NotFound)?;
            if job.keys_destroyed {
                return Ok(job.key_epoch.unwrap_or(new_epoch));
            }
            if !matches!(job.state, ErasureState::KeysDestroying) {
                return Err(ErasureError::InvalidTransition);
            }
            let rec = JournalRecord::KeysDestroyed {
                id,
                key_epoch: new_epoch,
            };
            if let Err(e) = ks.journal.append_batch(std::slice::from_ref(&rec)).await {
                self.health.poison_journal();
                return Err(e);
            }
            if let Some(job_mut) = ks.jobs.get_mut(&id) {
                job_mut.keys_destroyed = true;
                job_mut.key_epoch = Some(new_epoch);
                job_mut.raw_records.push(rec);
            }
            self.refresh_caches(&ks);
            Ok(new_epoch)
        }))
    }

    fn publish_gate<'a>(
        &'a self,
        id: ErasureId,
    ) -> BoxFuture<'a, Result<GateReceipt, ErasureError>> {
        Box::pin(crate::lsm::lock_order::operation(async move {
            let mut ks = self.state.lock().await;
            if ks.journal.is_poisoned() {
                return Err(ErasureError::JournalPoisoned);
            }

            let job = ks.jobs.get(&id).ok_or(ErasureError::NotFound)?;
            // Ein vor dem Gate gescheiterter Auftrag hat keine Absicht im Journal oder eine
            // durch `Failed` überholte: Er braucht sie wie ein geplanter.
            let needs_intent = match job.state {
                ErasureState::Planned | ErasureState::Failed { gated: false, .. } => true,
                ErasureState::Gating => false,
                _ => return Err(ErasureError::InvalidTransition),
            };

            let deps = self.deps_ref()?;
            let now = self.clock.read().now_unix_nanos();
            if needs_intent {
                let intent_rec = JournalRecord::GateIntent { id, ts: now };
                if let Err(e) = ks
                    .journal
                    .append_batch(std::slice::from_ref(&intent_rec))
                    .await
                {
                    self.health.poison_journal();
                    return Err(e);
                }

                if let Some(job_mut) = ks.jobs.get_mut(&id) {
                    job_mut.transition_to(ErasureState::Gating)?;
                    job_mut.raw_records.push(intent_rec);
                }
            }

            // Protokoll §6.2 Schritt 4..10: aktueller visible_seq als Cut-Seq + Gate-Snapshot (Rang 960)
            let (gated_seq, epoch, target_kind, docs) = {
                let seq_val = deps.pipeline.visible_seq_u64();
                let job_ref = ks.jobs.get(&id).ok_or(ErasureError::NotFound)?;
                let mut jg = job_ref.to_job_gate();
                jg.up_to = Seq(seq_val);
                jg.phase = GatePhase::Restricted;
                let ep = self
                    .gate
                    .install_snapshot(|s, new_ep| s.with_upserted_job(new_ep, jg.clone()));
                (
                    seq_val,
                    ep,
                    job_ref.plan.target_kind,
                    job_ref.plan.docs.clone(),
                )
            };

            let gated_rec = JournalRecord::Gated {
                id,
                gated_seq,
                epoch,
                ts: now,
            };
            if let Err(e) = ks
                .journal
                .append_batch(std::slice::from_ref(&gated_rec))
                .await
            {
                self.health.poison_journal();
                return Err(e);
            }

            if let Some(job_mut) = ks.jobs.get_mut(&id) {
                job_mut.gated_seq = Some(Seq(gated_seq));
                job_mut.gated_at = Some(now);
                job_mut.transition_to(ErasureState::Gated)?;
                job_mut.guarantee_reached = Guarantee {
                    gated: true,
                    purged: false,
                    crypto_erased: false,
                };
                job_mut.raw_records.push(gated_rec);
            }

            // Schritt 12: Snapshot-Entzug nur für Tenant-Aufträge (§6.2, K-21)
            if target_kind == TargetKind::Tenant {
                for ds in docs {
                    if let DocScope::Tenant { tenant } = ds {
                        let revoked = deps.snapshot_registry.revoke_covering(
                            tenant,
                            0..gated_seq.saturating_add(1),
                            gated_seq,
                        );
                        tracing::debug!(%tenant, revoked, "revoked tenant snapshots on gate publish");
                    }
                }
            }

            self.refresh_caches(&ks);

            Ok(GateReceipt {
                id,
                gated_seq: Seq(gated_seq),
                epoch,
            })
        }))
    }

    fn begin_purge<'a>(&'a self, id: ErasureId) -> BoxFuture<'a, Result<(), ErasureError>> {
        Box::pin(crate::lsm::lock_order::operation(async move {
            self.begin_purge_inner(id).await.map(|_| ())
        }))
    }

    fn purge_store<'a>(
        &'a self,
        id: ErasureId,
        cx: &'a PurgeCx<'a>,
    ) -> BoxFuture<'a, Result<PurgeOutcome, ErasureError>> {
        Box::pin(crate::lsm::lock_order::operation(async move {
            if cx.cancel.is_cancelled() {
                return Err(ErasureError::Cancelled);
            }

            let (scope, attempt) = self.begin_purge_inner(id).await?;

            let deps = self.deps_ref()?;
            let collapse = self.collapse_snapshot();
            let filter = build_filter(&self.gate, &collapse);

            // Phase 1: MemTable-Retain (§7.1)
            let (mem_dropped, mem_freed) = purge_memtables(deps, &filter).await;

            // Phase 2: Erase-Compaction über SSTables (§7.3)
            let (next_cursor, sst_units, sst_freed) = erase_compact_tick(
                deps,
                purge_lsm::CompactTickJob {
                    id,
                    scope: &scope,
                    filter: &filter,
                    collapse: &collapse,
                    reserve_bytes: self.cfg.reserve_bytes,
                    attempt,
                },
                cx,
                &self.pending,
                &self.state,
            )
            .await?;

            // Phase 3: WAL-Schnitt nur, wenn alle SSTables durch sind (§7.4)
            let (wal_dropped, wal_freed) = if next_cursor.is_none() {
                erase_wal_cut(deps, &self.gate, &filter, Some(&scope.keys), &self.pending).await?
            } else {
                (0, 0)
            };

            // Phase 4: G3-Neuschreiben der Vektor- und Text-Segmente (WPS-06)
            let (seg_units, seg_freed) = if next_cursor.is_none() {
                self.erase_segment_layers(deps, &scope, cx).await?
            } else {
                (0, 0)
            };

            let total_units = mem_dropped
                .saturating_add(sst_units)
                .saturating_add(wal_dropped)
                .saturating_add(seg_units);
            let total_freed = mem_freed
                .saturating_add(sst_freed)
                .saturating_add(wal_freed)
                .saturating_add(seg_freed);

            Ok(PurgeOutcome {
                progress: LayerProgress {
                    cursor: next_cursor,
                    units_done: total_units,
                    bytes_freed: total_freed,
                },
                units_committed: total_units,
                bytes_freed: total_freed,
            })
        }))
    }

    fn record_layer<'a>(
        &'a self,
        id: ErasureId,
        layer: &'a WitnessLayer,
        p: &'a LayerProgress,
    ) -> BoxFuture<'a, Result<(), ErasureError>> {
        Box::pin(crate::lsm::lock_order::operation(async move {
            let mut ks = self.state.lock().await;
            if ks.journal.is_poisoned() {
                return Err(ErasureError::JournalPoisoned);
            }
            let job = ks.jobs.get(&id).ok_or(ErasureError::NotFound)?;
            if !matches!(&job.state, ErasureState::Purging) {
                return Err(ErasureError::InvalidTransition);
            }
            let attempt = job
                .layer_attempts
                .get(&layer_map_key(layer))
                .copied()
                .unwrap_or(0);
            let cursor_bytes = p
                .cursor
                .as_ref()
                .map_or_else(Vec::new, |c| c.as_bytes().to_vec());
            let rec = JournalRecord::LayerProgress {
                id,
                layer: layer.clone(),
                cursor: cursor_bytes,
                units_done: p.units_done,
                bytes_freed: p.bytes_freed,
                attempt,
            };
            if let Err(e) = ks.journal.append_batch(std::slice::from_ref(&rec)).await {
                self.health.poison_journal();
                return Err(e);
            }
            if let Some(job_mut) = ks.jobs.get_mut(&id) {
                job_mut.layer_cursor.insert(layer_map_key(layer), p.clone());
                job_mut.raw_records.push(rec);
            }
            self.refresh_caches(&ks);
            Ok(())
        }))
    }

    fn seal<'a>(
        &'a self,
        id: ErasureId,
        w: &'a [LayerWitness],
    ) -> BoxFuture<'a, Result<SealReceipt, ErasureError>> {
        Box::pin(crate::lsm::lock_order::operation(async move {
            let (
                expected_layers,
                unprovenanced,
                gated_seq,
                keys_destroyed,
                holds,
                attempt,
                current_state,
                plan,
                revoke_targets,
            ) = {
                let ks = self.state.lock().await;
                if ks.journal.is_poisoned() {
                    return Err(ErasureError::JournalPoisoned);
                }
                let job = ks.jobs.get(&id).ok_or(ErasureError::NotFound)?;
                if !matches!(job.state, ErasureState::Purging | ErasureState::Verifying) {
                    return Err(ErasureError::InvalidTransition);
                }
                (
                    job.expected_layers.clone(),
                    job.plan.unprovenanced,
                    job.gated_seq,
                    job.keys_destroyed,
                    job.holds,
                    job.attempt,
                    job.state.clone(),
                    Arc::clone(&job.plan),
                    job.revoke_targets.clone(),
                )
            };

            let active_hold_ids = self.active_holds_blocking_job(&revoke_targets, &plan).await;

            // Ausstehende Dateilöschungen können Nutzdaten außerhalb jeder Scanner-Sicht
            // tragen (alte Segmente/SSTables nach dem Manifest-Wechsel): nie `Sealed`, solange
            // die Liste nicht leer ist (WPS-06). Ein Versuch, sie abzuarbeiten, geht voraus.
            // `B-595`: Verdichtung und Merge zu Ende kommen lassen und bis zur Inventur keine neue
            // beginnen. Sonst wäre ihre Ausgabe oder eine noch nicht entfernte Eingabe
            // „unbekannt“.
            let deps = self.deps_ref()?;
            let _rewrites = deps.rewrite_gate.write().await;
            if self.pending.has_outstanding().await? {
                self.pending.drain_pending().await?;
                let outstanding_files = self.pending.snapshot_entries().await?.len();
                if outstanding_files > 0 {
                    return Err(ErasureError::PendingUnlink { outstanding_files });
                }
            }

            let mut witness_by_layer: BTreeMap<(u8, String), &LayerWitness> = BTreeMap::new();
            for wit in w {
                let (tag, name) = layer_sort_key(wit.witness_layer());
                witness_by_layer.insert((tag, name.to_string()), wit);
            }

            let mut exceptions = vec![ErasureException::OutOfScopeExternalCopies];
            if unprovenanced > 0 {
                exceptions.push(ErasureException::Unprovenanced {
                    objects: unprovenanced,
                });
            }
            for hold_id in &active_hold_ids {
                exceptions.push(ErasureException::LegalHold {
                    checkpoint: hold_id.clone(),
                });
            }
            if holds > 0 && active_hold_ids.is_empty() {
                exceptions.push(ErasureException::LegalHold {
                    checkpoint: "active".to_string(),
                });
            }

            let mut all_zero_remaining = true;
            let mut missing_or_disabled = false;
            let mut remaining_map: BTreeMap<(u8, String), u64> = BTreeMap::new();

            let mut sorted_expected = expected_layers.clone();
            sorted_expected.sort_by(|a, b| layer_sort_key(a).cmp(&layer_sort_key(b)));

            let mut witness_leaves: Vec<contextra_crypto::WitnessLeaf> =
                Vec::with_capacity(sorted_expected.len());

            for layer in &sorted_expected {
                let (tag, name) = layer_sort_key(layer);
                if let Some(wit) = witness_by_layer.get(&(tag, name.to_string())) {
                    witness_leaves.push(contextra_crypto::WitnessLeaf {
                        layer_tag: tag,
                        technique: encode_scan_technique(wit.technique()),
                        remaining: wit.remaining(),
                        digest: *wit.digest(),
                    });
                    remaining_map.insert(layer_map_key(layer), wit.remaining());
                    if wit.remaining() > 0 {
                        all_zero_remaining = false;
                    }
                    match wit.technique() {
                        ScanTechnique::NotMeasured(_) => {
                            missing_or_disabled = true;
                            exceptions.push(ErasureException::NotMeasured {
                                layer: layer.as_str().to_string(),
                            });
                        }
                        ScanTechnique::FeatureDisabled => {
                            missing_or_disabled = true;
                            exceptions.push(ErasureException::FeatureDisabled {
                                layer: layer.as_str().to_string(),
                            });
                        }
                        _ => {}
                    }
                } else {
                    missing_or_disabled = true;
                    all_zero_remaining = false;
                    witness_leaves.push(contextra_crypto::WitnessLeaf {
                        layer_tag: tag,
                        technique: encode_scan_technique(
                            &ScanTechnique::NotMeasured(String::new()),
                        ),
                        remaining: u64::MAX,
                        digest: [0u8; 32],
                    });
                    exceptions.push(ErasureException::NotMeasured {
                        layer: layer.as_str().to_string(),
                    });
                }
            }

            // D-91: Quarantäne-Dateien, die Daten des Scopes tragen können, entsorgt die
            // ausdrückliche Löschung selbst; sie wartet nicht auf den Fristablauf.
            // B-55c: Uhr-Guard vor dem blockierenden Verzeichnis-I/O sofort freigeben.
            let clk = Arc::clone(&*self.clock.read());
            let unexpired = scan_and_prune_quarantine(
                &deps.io,
                &deps.data_dir,
                deps.quarantine_retention,
                clk.as_ref(),
                &self.quarantine_first_seen,
                Some(&self.pending),
            )?;
            quarantine::dispose_for_purge(deps, &plan.keys, &unexpired, &self.pending).await?;
            // `B-571`: Keine unbekannte oder unreferenzierte Datei beim Siegel.
            if gated_seq.is_some() {
                inventory::verify(deps).await?;
            }
            // `D-222` Nr. 6: Weitere Namen entfernter Dateien liegen außerhalb unseres Zugriffs.
            let hardlinked = self.pending.hardlinked_removals();
            if hardlinked > 0 {
                exceptions.push(ErasureException::ExternalHardlink { files: hardlinked });
            }
            if let Some(gs) = gated_seq {
                if let Some(min_snap) = deps.snapshot_registry.min_read_snapshot() {
                    if min_snap <= gs.0 {
                        exceptions.push(ErasureException::OverlappingSnapshotPinned {
                            min_seq: min_snap,
                        });
                    }
                }
            }

            let layers_root = contextra_crypto::compute_witness_merkle_root(&witness_leaves);
            let gated = gated_seq.is_some();
            // `D-222` Nr. 12: Ein Auftrag mit aktivem Legal Hold (`holds > 0` oder HoldStore)
            // darf im Siegel niemals `purged = true` erhalten.
            let has_active_holds = holds > 0 || !active_hold_ids.is_empty();
            let purged = gated && all_zero_remaining && !missing_or_disabled && !has_active_holds;
            // Altstores ohne `INCOMPAT_SEALED_SINCE_GENESIS` melden niemals `crypto_erased = true`.
            let crypto_erased =
                gated && keys_destroyed && deps.manifest.state().sealed_since_genesis();
            let guarantee = Guarantee::new(gated, purged, crypto_erased)?;

            let now = self.clock.read().now_unix_nanos();

            let mut g_byte = 0u8;
            if guarantee.gated {
                g_byte |= 1;
            }
            if guarantee.purged {
                g_byte |= 2;
            }
            if guarantee.crypto_erased {
                g_byte |= 4;
            }

            let r_ver = JournalRecord::Verified {
                id,
                witness_root: layers_root,
                attempt,
            };
            let r_seal = JournalRecord::Sealed {
                id,
                guarantee: g_byte,
                exceptions: exceptions.clone(),
            };

            let mut ks = self.state.lock().await;
            if ks.journal.is_poisoned() {
                return Err(ErasureError::JournalPoisoned);
            }
            if ks.jobs.get(&id).map(|job| &job.state) != Some(&current_state) {
                return Err(ErasureError::InvalidTransition);
            }
            // Ohne `purged` kein Siegel: `Sealed` führt nur noch zu `Completed`, das ohne Beleg
            // je Schicht nie zulässig ist. Der Auftrag bleibt in `Verifying` und wiederholbar.
            // `Verified` wird auch bei Wiederholung aus `Verifying` geschrieben, damit die
            // aktuelle `witness_root` durabel im Journal steht.
            let mut records = vec![r_ver];
            if guarantee.purged {
                records.push(r_seal);
            }
            if let Err(e) = ks.journal.append_batch(&records).await {
                self.health.poison_journal();
                return Err(e);
            }

            if let Some(job_mut) = ks.jobs.get_mut(&id) {
                // Das Journal schreibt bei Purging `Verified` gefolgt von `Sealed`. Replay wendet
                // beide Übergänge an (Purging -> Verifying -> Sealed). Der Live-Pfad muss denselben
                // Zustandspfad gehen, sonst lehnt er die Versiegelung ab, die das Journal bereits
                // bestätigt hat (Live/Replay-Divergenz, siehe `erasure_kernel_e2e`).
                if matches!(current_state, ErasureState::Purging) {
                    job_mut.transition_to(ErasureState::Verifying)?;
                }
                job_mut.witness_root = Some(layers_root);
                if guarantee.purged {
                    job_mut.transition_to(ErasureState::Sealed)?;
                    job_mut.sealed_at = Some(now);
                    job_mut.sealed_flag.store(true, Ordering::Release);
                }
                job_mut.guarantee_reached = guarantee;
                job_mut.exceptions = exceptions.clone();
                job_mut.layer_remaining = remaining_map;
                job_mut.raw_records.extend(records);
                let jg = job_mut.to_job_gate();
                self.gate
                    .install_snapshot(|s, ep| s.with_upserted_job(ep, jg.clone()));
            }
            self.refresh_caches(&ks);

            Ok(SealReceipt {
                id,
                guarantee,
                exceptions,
            })
        }))
    }

    fn complete<'a>(&'a self, id: ErasureId) -> BoxFuture<'a, Result<(), ErasureError>> {
        Box::pin(crate::lsm::lock_order::operation(async move {
            let deps = self.deps_ref()?;
            let mut ks = self.state.lock().await;
            if ks.journal.is_poisoned() {
                return Err(ErasureError::JournalPoisoned);
            }
            let job = ks.jobs.get(&id).ok_or(ErasureError::NotFound)?;
            if !matches!(job.state, ErasureState::Sealed) {
                return Err(ErasureError::InvalidTransition);
            }

            // §6.5 Freigabebedingungen (I-9)
            // 1. Alle erwarteten Layer remaining == 0
            for layer in &job.expected_layers {
                match job.layer_remaining.get(&layer_map_key(layer)) {
                    Some(0) => {}
                    _ => return Err(ErasureError::InvalidTransition),
                }
            }
            // 2. Kein LegalHold
            if job.holds > 0
                || job
                    .exceptions
                    .iter()
                    .any(|e| matches!(e, ErasureException::LegalHold { .. }))
            {
                return Err(ErasureError::InvalidTransition);
            }
            // 3. Snapshot-Freigabe: min_read_snapshot > gated_seq oder OverlappingSnapshotPinned
            if let Some(gs) = job.gated_seq {
                if let Some(min_snap) = deps.snapshot_registry.min_read_snapshot() {
                    let has_pinned_exc = job
                        .exceptions
                        .iter()
                        .any(|e| matches!(e, ErasureException::OverlappingSnapshotPinned { .. }));
                    if min_snap <= gs.0 && !has_pinned_exc {
                        return Err(ErasureError::InvalidTransition);
                    }
                }
            }

            let now = self.clock.read().now_unix_nanos();
            let gated_seq = job.gated_seq.map_or(0, |s| s.0);
            let purged_seq = deps.pipeline.visible_seq_u64().max(gated_seq);
            let comp_rec = JournalRecord::CompletedV2 {
                id,
                ts: now,
                purged_seq,
            };
            if let Err(e) = ks
                .journal
                .append_batch(std::slice::from_ref(&comp_rec))
                .await
            {
                self.health.poison_journal();
                return Err(e);
            }

            if let Some(job_mut) = ks.jobs.get_mut(&id) {
                job_mut.completed_at_ns = Some(now);
                job_mut.purged_seq = Some(purged_seq);
                job_mut.transition_to(ErasureState::Completed)?;
                job_mut.raw_records.push(comp_rec);
            }

            // Gate-Eintrag entfernen und Epoche erhöhen (§4.2)
            self.gate.install_snapshot(|s, ep| s.without_job(ep, id));

            // Keine Verdichtung hier: Der Plan bleibt stehen, bis der Aufrufer die Folgeschritte
            // bestätigt hat ([`Self::forget_completed`], `B-564`).
            let new_collapse = ks.rebuild_collapse_map();
            *self.global_collapse.write() = new_collapse;
            self.refresh_caches(&ks);
            Ok(())
        }))
    }

    fn fail<'a>(
        &'a self,
        id: ErasureId,
        layer: Option<&'a WitnessLayer>,
        kind: LayerErrorKind,
    ) -> BoxFuture<'a, Result<ErasureState, ErasureError>> {
        Box::pin(crate::lsm::lock_order::operation(async move {
            let mut ks = self.state.lock().await;
            if ks.journal.is_poisoned() {
                return Err(ErasureError::JournalPoisoned);
            }
            let job = ks.jobs.get(&id).ok_or(ErasureError::NotFound)?;
            if job.state.is_terminal() {
                return Err(ErasureError::InvalidTransition);
            }

            let next_attempt = job.attempt.saturating_add(1);
            // Fail-closed: `gated` folgt dem Vorzustand, nie dem Aufrufer.
            let gated = job.state.reached().gated;
            let failed_state = ErasureState::Failed {
                layer: layer.map(|l| l.as_str().to_string()),
                attempt: next_attempt,
                gated,
            };
            if !job.state.can_transition_to(&failed_state) {
                return Err(ErasureError::InvalidTransition);
            }
            let new_state = if next_attempt >= 10 {
                if let Some(l) = layer {
                    ErasureState::Quarantined {
                        layer: l.as_str().to_string(),
                    }
                } else {
                    ErasureState::Failed {
                        layer: None,
                        attempt: next_attempt,
                        gated,
                    }
                }
            } else {
                ErasureState::Failed {
                    layer: layer.map(|l| l.as_str().to_string()),
                    attempt: next_attempt,
                    gated,
                }
            };

            let failed_rec = JournalRecord::Failed {
                id,
                layer: layer.cloned(),
                kind,
                attempt: next_attempt,
            };
            let mut records = vec![failed_rec.clone()];
            if let (true, Some(l)) = (next_attempt >= 10, layer) {
                let quarantined = ErasureState::Quarantined {
                    layer: l.as_str().to_string(),
                };
                if !failed_state.can_transition_to(&quarantined) {
                    return Err(ErasureError::InvalidTransition);
                }
                records.push(JournalRecord::Quarantined {
                    id,
                    layer: l.clone(),
                });
            }

            if let Err(e) = ks.journal.append_batch(&records).await {
                self.health.poison_journal();
                return Err(e);
            }

            if let Some(job_mut) = ks.jobs.get_mut(&id) {
                job_mut.attempt = next_attempt;
                job_mut.transition_to(failed_state)?;
                if matches!(&new_state, ErasureState::Quarantined { .. }) {
                    job_mut.transition_to(new_state.clone())?;
                }
                if let Some(l) = layer {
                    job_mut
                        .layer_attempts
                        .insert(layer_map_key(l), next_attempt);
                }
                job_mut.raw_records.extend(records);
            }
            self.refresh_caches(&ks);
            Ok(new_state)
        }))
    }

    fn open_jobs(&self) -> Vec<JobView> {
        self.open_views_cache.read().clone()
    }

    fn status(&self, id: ErasureId) -> Option<ErasureStatus> {
        self.status_cache.read().get(&id).cloned()
    }

    fn privileged_reader(&self, id: ErasureId) -> Result<Arc<dyn PrivilegedRead>, ErasureError> {
        let deps = self.deps_ref()?.clone();
        let views = self.open_views_cache.read();
        let view = views
            .iter()
            .find(|v| v.id == id)
            .ok_or(ErasureError::NotFound)?;
        if !matches!(
            view.state,
            ErasureState::Gated
                | ErasureState::KeysDestroying
                | ErasureState::Purging
                | ErasureState::Verifying
        ) {
            return Err(ErasureError::InvalidTransition);
        }
        let sealed_flag = self
            .sealed_flags_cache
            .read()
            .get(&id)
            .cloned()
            .unwrap_or_else(|| Arc::new(AtomicBool::new(false)));
        Ok(Arc::new(StorePrivilegedReader::new(
            deps,
            Arc::clone(&view.scope),
            sealed_flag,
        )))
    }

    fn gate(&self) -> Arc<dyn ReadGate> {
        Arc::clone(&self.gate) as Arc<dyn ReadGate>
    }

    fn store_scanners(&self) -> Vec<Arc<dyn LayerScanner>> {
        let Some(deps) = self.deps.get().cloned() else {
            return Vec::new();
        };
        vec![
            Arc::new(KernelStoreScanner::new(
                WitnessLayer::LsmMemtable,
                deps.clone(),
            )),
            Arc::new(KernelStoreScanner::new(
                WitnessLayer::SsTableAllLevels,
                deps.clone(),
            )),
            Arc::new(KernelStoreScanner::new(
                WitnessLayer::WalAllSegments,
                deps.clone(),
            )),
            Arc::new(KernelStoreScanner::new(
                WitnessLayer::VectorSegments,
                deps.clone(),
            )),
            Arc::new(KernelStoreScanner::new(WitnessLayer::TextSegments, deps)),
        ]
    }
}

/// Beendeter Auftrag, dessen Plan noch im Journal steht ([`StoreErasureKernel::completed_plans`]).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CompletedErasure {
    /// Auftrags-ID.
    pub id: ErasureId,
    /// Plan mit den gelöschten Schlüsseln (Klartext, bis zum Verwerfen).
    pub scope: Arc<ResolvedScope>,
    /// Im Siegel festgehaltene Ausnahmen.
    pub exceptions: Vec<ErasureException>,
    /// Commit-Sequenz der Live-Sperre (`Gated`).
    pub gated_seq: u64,
    /// Commit-Sequenz des Abschlusses (`>= gated_seq`).
    pub purged_seq: u64,
    /// Schlüssel-Epoche nach abgeschlossenem Widerruf (`0` ohne Widerruf).
    pub key_epoch: u64,
    /// Kanonische Wurzel der Schicht-Zeugen (`compute_witness_merkle_root`).
    pub witness_root: [u8; 32],
    /// Im Siegel bestätigte Garantie (`G1+G3` bzw. `G1+G2+G3`).
    pub guarantee: Guarantee,
    /// Abschlusszeitpunkt in Unix-Nanosekunden.
    pub completed_at_ns: u64,
}

impl StoreErasureKernel {
    /// Schreibt das Journal ohne die beendeten Aufträge neu; nur nach bestätigten Folgeschritten
    /// aufrufen. Der Speicherstand ändert sich erst, wenn das neue Journal dauerhaft ist.
    async fn compact_journal(&self, ks: &mut KernelState) -> Result<(), ErasureError> {
        let mut compact_records = Vec::new();
        let mut done = Vec::new();
        for (jid, j) in &ks.jobs {
            if j.state.is_terminal() {
                done.push((*jid, j.to_status()));
            } else {
                compact_records.extend(j.raw_records.iter().cloned());
            }
        }
        ks.journal.compact(&compact_records).await?;
        for (jid, status) in done {
            ks.jobs.remove(&jid);
            ks.completed_summaries.insert(jid, status);
        }
        Ok(())
    }

    /// Beendete Aufträge, deren Folgeschritte (Quellenzustand, Löschbeleg) noch nicht bestätigt
    /// sind. Nach einem Absturz zwischen `Completed` und [`Self::forget_completed`] findet der
    /// Aufrufer sie hier wieder.
    pub(crate) async fn completed_plans(&self) -> Vec<CompletedErasure> {
        let ks = self.state.lock().await;
        ks.jobs
            .values()
            .filter(|j| j.state.is_terminal())
            .map(|j| {
                let gated_seq = j.gated_seq.map_or(0, |s| s.0);
                let purged_seq = j.purged_seq.unwrap_or(gated_seq).max(gated_seq);
                CompletedErasure {
                    id: j.id,
                    scope: Arc::clone(&j.plan),
                    exceptions: j.exceptions.clone(),
                    gated_seq,
                    purged_seq,
                    key_epoch: j.key_epoch.unwrap_or(0),
                    witness_root: j.witness_root.unwrap_or([0u8; 32]),
                    guarantee: j.guarantee_reached,
                    completed_at_ns: j.completed_at_ns.unwrap_or(0),
                }
            })
            .collect()
    }

    /// Entfernt die Pläne aller beendeten Aufträge aus dem Journal. Danach stehen deren
    /// Dokumentschlüssel dort nicht mehr.
    ///
    /// # Fehler
    /// Journal- und I/O-Fehler; die Pläne bleiben dann bis zum nächsten Aufruf stehen.
    pub(crate) async fn forget_completed(&self) -> Result<(), ErasureError> {
        crate::lsm::lock_order::operation(async move {
            let mut ks = self.state.lock().await;
            if ks.journal.is_poisoned() {
                return Err(ErasureError::JournalPoisoned);
            }
            if !ks.jobs.values().any(|j| j.state.is_terminal()) {
                return Ok(());
            }
            self.compact_journal(&mut ks).await?;
            self.refresh_caches(&ks);
            Ok(())
        })
        .await
    }

    /// Phase 4 des Purge (WPS-06): I/O-Budget, dann G3-Neuschreiben (Platz-Preflight je Datei).
    async fn erase_segment_layers(
        &self,
        deps: &StoreDeps,
        scope: &Arc<ResolvedScope>,
        cx: &PurgeCx<'_>,
    ) -> Result<(u64, u64), ErasureError> {
        let keys = Arc::new(scope.keys.clone());
        // Gate-Stand einmal für Kosten und Neuschreiben (Bündelung `D-99` Nr. 2).
        let gate = self.gate.snapshot();
        let cost = purge_segments::erase_segments_cost(deps, &keys, &gate).await;
        if cost == 0 {
            return Ok((0, 0));
        }
        cx.budget
            .acquire(contextra_ports::erasure::IoClass::Erase, cost)
            .await?;
        if cx.cancel.is_cancelled() {
            return Err(ErasureError::Cancelled);
        }
        purge_segments::erase_segments(deps, keys, gate, &self.pending, self.cfg.reserve_bytes)
            .await
    }

    /// Prüft, ob in `quarantine/` oder `wal.quarantine/` noch nicht abgelaufene Dateien liegen (`D-91`).
    pub fn quarantine_has_blockers(&self) -> Result<bool, ErasureError> {
        let deps = self.deps_ref()?;
        // B-55c: Uhr-Guard nicht über das blockierende Verzeichnis-I/O halten.
        let clk = Arc::clone(&*self.clock.read());
        let blockers = scan_and_prune_quarantine(
            &deps.io,
            &deps.data_dir,
            deps.quarantine_retention,
            clk.as_ref(),
            &self.quarantine_first_seen,
            Some(&self.pending),
        )?;
        Ok(!blockers.is_empty())
    }

    /// Verwirft alle Dateien in `quarantine/` und `wal.quarantine/` explizit (`D-91`).
    pub fn discard_quarantine(&self) -> Result<usize, ErasureError> {
        let deps = self.deps_ref()?;
        discard_quarantine_in_io(
            &deps.io,
            &deps.data_dir,
            &self.quarantine_first_seen,
            Some(&self.pending),
        )
    }
}

fn discard_quarantine_in_io(
    io: &crate::io_seam::StoreIo,
    data_dir: &Path,
    seen_map: &parking_lot::Mutex<BTreeMap<PathBuf, u64>>,
    pending: Option<&PendingDelete>,
) -> Result<usize, ErasureError> {
    let mut removed = 0usize;
    let mut removed_paths = Vec::new();
    let vfs = io.vfs();
    for sub in quarantine::QUARANTINE_DIRS {
        let dir = data_dir.join(sub);
        let names = match vfs.list_dir(&dir) {
            Ok(n) => n,
            Err(contextra_types::ContextraError::NotFound(_)) => continue,
            Err(contextra_types::ContextraError::Io(e))
                if e.kind() == std::io::ErrorKind::NotFound =>
            {
                continue
            }
            Err(e) => return Err(ErasureError::Io(e.to_string())),
        };
        for name in names {
            if sub == "orphan" && name == ".open_gen" {
                continue;
            }
            let path = dir.join(&name);
            if let Some(pdl) = pending {
                match vfs.link_count(&path) {
                    Ok(Some(links)) if links > 1 => {
                        pdl.record_external_hardlink_blocking(1)?;
                    }
                    Ok(_) => {}
                    Err(e) => {
                        tracing::debug!(path = %path.display(), error = %e, "Quarantäne-Namenszahl nicht lesbar");
                    }
                }
            }
            match vfs.remove_file(&path) {
                Ok(()) => {
                    removed_paths.push(path);
                    removed += 1;
                }
                Err(contextra_types::ContextraError::NotFound(_)) => {}
                Err(contextra_types::ContextraError::Io(e))
                    if e.kind() == std::io::ErrorKind::NotFound => {}
                Err(e) => return Err(ErasureError::Io(e.to_string())),
            }
        }
        // F-01: Ohne bestätigtes `sync_dir` kann ein Stromausfall die entfernte
        // Quarantäne-Datei samt personenbezogenen Daten zurückbringen. Fehler also
        // melden statt Erfolg vorzutäuschen; der Aufrufer wiederholt.
        vfs.sync_dir(&dir)
            .map_err(|e| ErasureError::from((ErasureIoStage::QuarantineSyncDir, &e)))?;
    }
    if !removed_paths.is_empty() {
        let mut seen = seen_map.lock();
        for path in removed_paths {
            seen.remove(&path);
        }
    }
    Ok(removed)
}

/// Entfernt abgelaufene Quarantäne-Dateien und liefert die übrigen (`D-91`).
///
/// Fällig ist eine Datei, sobald ihr dauerhaft fortgeschriebenes Alter die Frist erreicht,
/// gemessen an monotoner Laufzeit oder Wanduhr-Differenz, was größer ist.
fn scan_and_prune_quarantine(
    io: &crate::io_seam::StoreIo,
    data_dir: &Path,
    retention: std::time::Duration,
    clock: &dyn contextra_ports::Clock,
    seen_map: &parking_lot::Mutex<BTreeMap<PathBuf, u64>>,
    pending: Option<&PendingDelete>,
) -> Result<Vec<PathBuf>, ErasureError> {
    let mono_now = clock.monotonic_nanos();
    let wall_now = clock.now_unix_nanos();
    let retention_ns = u64::try_from(retention.as_nanos()).unwrap_or(u64::MAX);
    let mut blockers = Vec::new();
    let mut expired = Vec::new();
    let vfs = io.vfs();
    {
        let mut seen = seen_map.lock();
        let previous = quarantine::load_ledger(vfs.as_ref(), data_dir)?;
        let mut ledger = quarantine::Ledger::new();

        for sub in quarantine::QUARANTINE_DIRS {
            let dir = data_dir.join(sub);
            let names = match vfs.list_dir(&dir) {
                Ok(n) => n,
                Err(contextra_types::ContextraError::NotFound(_)) => continue,
                Err(contextra_types::ContextraError::Io(e))
                    if e.kind() == std::io::ErrorKind::NotFound =>
                {
                    continue
                }
                Err(e) => return Err(ErasureError::Io(e.to_string())),
            };
            for name in names {
                if sub == "orphan" && name == ".open_gen" {
                    continue;
                }
                let path = dir.join(&name);
                let len = vfs
                    .len(&path)
                    .map_err(|e| ErasureError::Io(e.to_string()))?;
                let key = format!("{sub}/{name}");
                let mono_delta = seen
                    .insert(path.clone(), mono_now)
                    .map_or(0, |last| mono_now.saturating_sub(last));
                let mut sighting = previous
                    .as_ref()
                    .and_then(|l| l.get(&key))
                    .filter(|s| s.len == len)
                    .copied()
                    .unwrap_or(quarantine::Sighting {
                        age_ns: 0,
                        last_wall_ns: wall_now,
                        len,
                    });
                let by_wall_only = wall_now.saturating_sub(sighting.last_wall_ns) > mono_delta;
                sighting.advance(wall_now, mono_delta);
                ledger.insert(key, sighting);
                if sighting.age_ns >= retention_ns {
                    expired.push((path, by_wall_only));
                } else {
                    blockers.push(path);
                }
            }
        }

        // Erst das Alter dauerhaft festhalten, dann löschen: Ein Absturz dazwischen verliert nichts.
        if (previous.is_some() || !ledger.is_empty()) && previous.as_ref() != Some(&ledger) {
            quarantine::store_ledger(vfs.as_ref(), data_dir, &ledger)?;
        }
    }

    let mut touched = std::collections::BTreeSet::new();
    let mut removed_paths = Vec::new();
    for (path, by_wall_only) in expired {
        if by_wall_only {
            tracing::warn!(
                path = %path.display(),
                "Quarantäne-Frist nach Wanduhr abgelaufen; ein Uhrensprung nach vorn \
                 löscht die Analysekopie früher"
            );
        }
        if let Some(pdl) = pending {
            match vfs.link_count(&path) {
                Ok(Some(links)) if links > 1 => {
                    pdl.record_external_hardlink_blocking(1)?;
                }
                Ok(_) => {}
                Err(e) => {
                    tracing::debug!(path = %path.display(), error = %e, "Quarantäne-Namenszahl nicht lesbar");
                }
            }
        }
        match vfs.remove_file(&path) {
            Ok(()) | Err(contextra_types::ContextraError::NotFound(_)) => {}
            Err(contextra_types::ContextraError::Io(e))
                if e.kind() == std::io::ErrorKind::NotFound => {}
            Err(e) => return Err(ErasureError::Io(e.to_string())),
        }
        removed_paths.push(path.clone());
        if let Some(dir) = path.parent() {
            touched.insert(dir.to_path_buf());
        }
    }
    if !removed_paths.is_empty() {
        let mut seen = seen_map.lock();
        for path in removed_paths {
            seen.remove(&path);
        }
    }
    // F-01: Entfernungen erst nach bestätigtem `sync_dir` als dauerhaft behandeln.
    for dir in touched {
        vfs.sync_dir(&dir)
            .map_err(|e| ErasureError::from((ErasureIoStage::QuarantineSyncDir, &e)))?;
    }
    Ok(blockers)
}

#[cfg(test)]
mod quarantine_restart_tests {
    use super::*;
    use contextra_testkit::ManualClock;

    /// Die Frist überlebt den Neustart (Zeitdatei): 90 s vorher plus 20 s nachher reichen.
    /// Früher begann sie neu, womit häufige Neustarts die Löschung beliebig verschoben.
    #[cfg_attr(miri, ignore = "requires OS fsync")]
    #[test]
    fn neustart_erhaelt_quarantaene_frist() {
        let (dir, f, io) = quarantine_fixture();
        let retention = std::time::Duration::from_secs(100);
        let clock = ManualClock::new(1_000_000_000_000);

        let seen = parking_lot::Mutex::new(BTreeMap::new());
        scan_and_prune_quarantine(&io, dir.path(), retention, &clock, &seen, None).unwrap();
        clock.advance(std::time::Duration::from_secs(90));
        let seen = parking_lot::Mutex::new(BTreeMap::new());
        scan_and_prune_quarantine(&io, dir.path(), retention, &clock, &seen, None).unwrap();
        assert!(f.exists(), "vor Fristende darf nichts fallen");
        clock.advance(std::time::Duration::from_secs(20));
        let seen = parking_lot::Mutex::new(BTreeMap::new());
        scan_and_prune_quarantine(&io, dir.path(), retention, &clock, &seen, None).unwrap();
        assert!(!f.exists(), "Neustart darf die Frist nicht verlängern");
    }

    fn quarantine_fixture() -> (tempfile::TempDir, PathBuf, crate::io_seam::StoreIo) {
        let dir = tempfile::tempdir().unwrap();
        let q = dir.path().join("quarantine");
        std::fs::create_dir_all(&q).unwrap();
        let f = q.join("seg-1.quar");
        std::fs::write(&f, b"x").unwrap();
        (dir, f, crate::io_seam::StoreEnv::system().io)
    }

    /// Ein Lauf eines frischen Prozesses (leere Map, monotone Uhr ab 0).
    fn run_process(io: &crate::io_seam::StoreIo, dir: &Path, wall: u64) -> usize {
        let clock = SprungUhr {
            wall: wall.into(),
            mono: 0.into(),
        };
        let seen = parking_lot::Mutex::new(BTreeMap::new());
        scan_and_prune_quarantine(
            io,
            dir,
            std::time::Duration::from_nanos(100),
            &clock,
            &seen,
            None,
        )
        .unwrap()
        .len()
    }

    #[cfg_attr(miri, ignore = "requires OS fsync")]
    #[test]
    fn zehn_neustarts_verlaengern_die_frist_nicht() {
        let (dir, f, io) = quarantine_fixture();
        for n in 0..10u64 {
            assert_eq!(run_process(&io, dir.path(), 1_000 + n * 11), 1, "Lauf {n}");
        }
        assert_eq!(run_process(&io, dir.path(), 1_000 + 10 * 11), 0);
        assert!(!f.exists());
    }

    /// Rückwärts gestellte Wanduhr: das aufgelaufene Alter bleibt, weiter zählt es sofort.
    #[cfg_attr(miri, ignore = "requires OS fsync")]
    #[test]
    fn wanduhr_ruecksprung_verlaengert_die_frist_nicht() {
        let (dir, f, io) = quarantine_fixture();
        run_process(&io, dir.path(), 1_000_000);
        run_process(&io, dir.path(), 1_000_060);
        assert_eq!(run_process(&io, dir.path(), 500), 1);
        assert_eq!(run_process(&io, dir.path(), 540), 0, "60 + 40 = Frist");
        assert!(!f.exists());
    }

    #[cfg_attr(miri, ignore = "requires OS fsync")]
    #[test]
    fn fehlende_oder_defekte_zeitdatei_startet_neu() {
        let (dir, f, io) = quarantine_fixture();
        let ledger = dir.path().join(quarantine::LEDGER_FILE);
        run_process(&io, dir.path(), 1_000);
        std::fs::remove_file(&ledger).unwrap();
        assert_eq!(run_process(&io, dir.path(), 2_000), 1);
        let valid = std::fs::read(&ledger).unwrap();
        // Defekt: abgeschnitten (Absturz eines nicht atomaren Schreibers) und Müll.
        for broken in [valid[..valid.len() / 2].to_vec(), b"muell".to_vec()] {
            std::fs::write(&ledger, broken).unwrap();
            assert_eq!(run_process(&io, dir.path(), 3_000), 1);
            assert!(f.exists(), "defekte Zeitdatei darf nicht früher löschen");
        }
        assert_eq!(run_process(&io, dir.path(), 3_100), 0);
    }

    /// Absturz beim Schreiben der Zeitdatei: fail-closed, danach gilt ein vollständiger Stand.
    #[cfg(feature = "fault-injection")]
    #[test]
    fn absturz_beim_schreiben_der_zeitdatei() {
        use contextra_ports::Vfs;
        use contextra_testkit::crash_vfs::{CrashPolicy, CrashSeed, CrashVfs, ErrKind};

        let vfs = CrashVfs::new(CrashSeed(91));
        let data_dir = Path::new("/store");
        vfs.create_dir_all(&data_dir.join("quarantine")).unwrap();
        vfs.sync_dir(Path::new("/")).unwrap();
        vfs.write_atomic(&data_dir.join("quarantine/seg-1.quar"), b"pii")
            .unwrap();
        let io = crate::io_seam::StoreIo::new(Arc::new(vfs.clone()));
        assert_eq!(run_process(&io, data_dir, 1_000), 1);
        vfs.fail_sync(data_dir, 0, ErrKind::Io);
        let clock = SprungUhr {
            wall: 1_050.into(),
            mono: 0.into(),
        };
        let seen = parking_lot::Mutex::new(BTreeMap::new());
        let retention = std::time::Duration::from_nanos(100);
        let res = scan_and_prune_quarantine(&io, data_dir, retention, &clock, &seen, None);
        assert!(matches!(res, Err(ErasureError::Io(_))), "{res:?}");
        // Neustart nach dem Absturz: `fail_sync` gilt für dieses Dateisystem dauerhaft.
        let vfs = vfs.restart(CrashPolicy::DropUnsynced);
        let io = crate::io_seam::StoreIo::new(Arc::new(vfs));
        assert_eq!(run_process(&io, data_dir, 1_060), 1);
        assert_eq!(run_process(&io, data_dir, 1_200), 0);
    }

    /// Uhr mit frei stellbarer Wanduhr und eigener monotoner Zeit.
    struct SprungUhr {
        wall: std::sync::atomic::AtomicU64,
        mono: std::sync::atomic::AtomicU64,
    }

    impl contextra_ports::Clock for SprungUhr {
        fn now_unix_nanos(&self) -> u64 {
            self.wall.load(Ordering::SeqCst)
        }
        fn monotonic_nanos(&self) -> u64 {
            self.mono.load(Ordering::SeqCst)
        }
    }

    /// Ohne Wanduhr-Fortschritt genügt die monotone Laufzeit; ein Sprung nach vorn lässt
    /// die Frist ablaufen (gemeldet per Log).
    #[cfg_attr(miri, ignore = "requires OS fsync")]
    #[test]
    fn quarantaene_frist_monoton_oder_wanduhr() {
        for (wall, mono) in [(1_000_000, 1_101), (u64::MAX / 2, 1_000)] {
            let (dir, f, io) = quarantine_fixture();
            let retention = std::time::Duration::from_nanos(100);
            let clock = SprungUhr {
                wall: 1_000_000.into(),
                mono: 1_000.into(),
            };
            let seen = parking_lot::Mutex::new(BTreeMap::new());
            scan_and_prune_quarantine(&io, dir.path(), retention, &clock, &seen, None).unwrap();
            assert!(f.exists());
            clock.wall.store(wall, Ordering::SeqCst);
            clock.mono.store(mono, Ordering::SeqCst);
            scan_and_prune_quarantine(&io, dir.path(), retention, &clock, &seen, None).unwrap();
            assert!(!f.exists(), "wall={wall} mono={mono}");
        }
    }

    /// Die Stufe ist auswertbar, und kein Pfad gelangt in den Fehler.
    #[cfg(feature = "fault-injection")]
    fn assert_quarantine_sync_dir(err: &ErasureError) {
        assert!(
            matches!(
                err,
                ErasureError::IoStage {
                    stage: contextra_types::ErasureIoStage::QuarantineSyncDir,
                    ..
                }
            ),
            "unerwartet: {err:?}"
        );
        assert!(!format!("{err} {err:?}").contains("store"), "Pfad: {err:?}");
    }

    /// `B-55c`: Schlägt `sync_dir` nach dem Entfernen abgelaufener Quarantäne-Dateien fehl,
    /// muss `scan_and_prune_quarantine` fail-closed die Stufe `QuarantineSyncDir` melden.
    #[cfg(feature = "fault-injection")]
    #[test]
    fn scan_and_prune_quarantine_sync_dir_fehler_ist_fail_closed() {
        use contextra_ports::Vfs;
        use contextra_testkit::crash_vfs::{CrashSeed, CrashVfs, ErrKind};

        let vfs = CrashVfs::new(CrashSeed(55));
        let data_dir = Path::new("/store");
        let q_dir = data_dir.join("quarantine");
        vfs.create_dir_all(&q_dir).unwrap();
        vfs.sync_dir(Path::new("/")).unwrap();
        vfs.write_atomic(&q_dir.join("seg-1.quar"), b"pii").unwrap();
        vfs.fail_sync(&q_dir, 0, ErrKind::Io);

        let io = crate::io_seam::StoreIo::new(Arc::new(vfs));
        let clock = ManualClock::new(1_000_000_000_000);
        let seen = parking_lot::Mutex::new(BTreeMap::new());
        let err = scan_and_prune_quarantine(
            &io,
            data_dir,
            std::time::Duration::ZERO,
            &clock,
            &seen,
            None,
        )
        .expect_err("sync_dir-Fehler muss fail-closed gemeldet werden");
        assert_quarantine_sync_dir(&err);
    }

    /// `B-55c`: Schlägt `sync_dir` in `discard_quarantine` fehl, meldet der Aufruf dieselbe Stufe.
    #[cfg(feature = "fault-injection")]
    #[tokio::test]
    async fn discard_quarantine_sync_dir_fehler_ist_fail_closed() {
        use contextra_ports::Vfs;
        use contextra_testkit::crash_vfs::{CrashSeed, CrashVfs, ErrKind};

        let vfs = CrashVfs::new(CrashSeed(55));
        let data_dir = Path::new("/store");
        let q_dir = data_dir.join("quarantine");
        vfs.create_dir_all(&q_dir).unwrap();
        vfs.sync_dir(Path::new("/")).unwrap();
        vfs.write_atomic(&q_dir.join("seg-2.quar"), b"pii").unwrap();
        vfs.fail_sync(&q_dir, 0, ErrKind::Io);

        let io = crate::io_seam::StoreIo::new(Arc::new(vfs));
        let err = discard_quarantine_in_io(
            &io,
            data_dir,
            &parking_lot::Mutex::new(BTreeMap::new()),
            None,
        )
        .expect_err("sync_dir-Fehler muss fail-closed gemeldet werden");
        assert_quarantine_sync_dir(&err);
    }
}

/// Löschaufträge ohne Nachweis dürfen nie in einem Zustand landen, aus dem sie nicht mehr
/// weiterlaufen (Befunde L-01, L-02), auch nicht nach einem Neustart.
#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod unfinished_tests {
    use crate::erasure::journal::{Journal, JournalRecord};
    use contextra_ports::erasure::{
        EraseRequest, EraseTarget, KeyPattern, KeyScope, ResolvedScope, Verdict,
    };
    use contextra_types::{
        ErasureId, ErasurePolicy, ErasureReason, ErasureState, TargetKind, TenantId,
    };
    use std::sync::Arc;
    use std::time::Duration;

    use crate::{LsmConfig, LsmStorage};

    fn auftrag() -> (EraseRequest, ResolvedScope) {
        let id = ErasureId([7; 16]);
        let target = EraseTarget::Tenant {
            tenant: TenantId(9),
        };
        let keys =
            KeyScope::new(vec![(KeyPattern::Prefix(b"t:9:".to_vec()), Verdict::In)]).unwrap();
        let plan = ResolvedScope::new(id, TargetKind::Tenant, &target, keys, vec![], 0);
        let req = EraseRequest {
            id,
            target,
            reason: ErasureReason::LegalRequest,
            policy: ErasurePolicy::default(),
        };
        (req, plan)
    }

    /// Früher schrieb `seal` ohne Belege trotzdem `Sealed`; `complete` lehnte danach für immer ab.
    #[tokio::test]
    async fn siegel_ohne_beleg_laesst_den_auftrag_wiederholbar() {
        let dir = tempfile::tempdir().unwrap();
        let cfg = LsmConfig {
            path: dir.path().to_path_buf(),
            ..LsmConfig::default()
        };
        let (req, plan) = auftrag();
        let id = req.id;
        {
            let storage = LsmStorage::open(cfg.clone()).await.unwrap();
            let kernel = storage.erasure_kernel();
            kernel.accept(&req, &plan).await.unwrap();
            kernel.publish_gate(id).await.unwrap();
            kernel.begin_purge(id).await.unwrap();
            let siegel = kernel.seal(id, &[]).await.unwrap();
            assert!(!siegel.guarantee.purged);
            assert_eq!(kernel.status(id).unwrap().state, ErasureState::Verifying);
            assert!(kernel.complete(id).await.is_err());
            storage.close().await.unwrap();
        }
        let storage = LsmStorage::open(cfg).await.unwrap();
        let kernel = storage.erasure_kernel();
        assert_eq!(kernel.status(id).unwrap().state, ErasureState::Verifying);
        kernel.begin_purge(id).await.unwrap();
        storage.close().await.unwrap();
    }

    /// Ältere Journale tragen je beendetem Auftrag einen `Summary`-Satz. Sie müssen weiter
    /// öffnen, ohne den Kern fail-closed zu schalten.
    #[tokio::test]
    async fn altes_journal_mit_summary_saetzen_oeffnet() {
        let dir = tempfile::tempdir().unwrap();
        let cfg = LsmConfig {
            path: dir.path().to_path_buf(),
            ..LsmConfig::default()
        };
        LsmStorage::open(cfg.clone())
            .await
            .unwrap()
            .close()
            .await
            .unwrap();
        let mut journal = Journal::open(
            cfg.env.io.clone(),
            dir.path().join("erasure"),
            64 * 1024,
            16 * 1024 * 1024,
        )
        .await
        .unwrap()
        .journal;
        journal
            .compact(&[JournalRecord::Summary {
                id_hmac: [1; 32],
                plan_hmac: [2; 32],
                guarantee: 3,
                completed_at: 4,
            }])
            .await
            .unwrap();
        drop(journal);

        let storage = LsmStorage::open(cfg).await.unwrap();
        let (req, plan) = auftrag();
        storage.erasure_kernel().accept(&req, &plan).await.unwrap();
        storage.close().await.unwrap();
    }

    /// Ein Stoppsignal beendet den Aufräum-Worker auch dann, wenn es vor seinem ersten Warten kommt.
    #[tokio::test]
    async fn aufraeum_worker_verliert_kein_stoppsignal() {
        let dir = tempfile::tempdir().unwrap();
        let storage = LsmStorage::open(LsmConfig {
            path: dir.path().to_path_buf(),
            ..LsmConfig::default()
        })
        .await
        .unwrap();
        let storage = Arc::new(storage);
        storage.pending_delete_signal().stop().unwrap();
        let worker = Arc::clone(&storage);
        let run = tokio::task::spawn_blocking(move || worker.run_pending_delete_worker());
        tokio::time::timeout(Duration::from_secs(5), run)
            .await
            .expect("Stoppsignal verloren")
            .unwrap()
            .unwrap();
        Arc::into_inner(storage).unwrap().close().await.unwrap();
    }

    /// `D-222` Nr. 12: Ein Auftrag mit `holds > 0` darf im Siegel niemals `purged = true`
    /// erhalten, selbst wenn alle erwarteten Schichten `remaining == 0` melden.
    #[tokio::test]
    async fn seal_verweigert_purged_bei_aktivem_hold() {
        use super::{StoreErasureConfig, StoreErasureKernel};
        use contextra_ports::erasure::ErasureKernel;
        use contextra_ports::scanner::ScanTechnique;
        use contextra_types::{ErasureException, RequestContext, TxId};

        let dir_store = tempfile::tempdir().unwrap();
        let dir_kernel = tempfile::tempdir().unwrap();
        let storage = LsmStorage::open(LsmConfig {
            path: dir_store.path().to_path_buf(),
            ..LsmConfig::default()
        })
        .await
        .unwrap();
        let deps = storage.store_deps_for_test();
        let clock: Arc<dyn contextra_ports::Clock> =
            Arc::new(contextra_ports::clock::SystemClock::new());
        let clock_lock = Arc::new(parking_lot::RwLock::new(Arc::clone(&clock)));
        let health = Arc::new(crate::lsm::health::HealthState::default());

        let (kernel, report, _) = StoreErasureKernel::open_early(
            StoreErasureConfig::for_data_dir(dir_kernel.path()),
            dir_store.path().to_path_buf(),
            deps.io.clone(),
            health,
            clock_lock,
        )
        .await
        .unwrap();
        assert!(!report.fail_closed);
        kernel.attach_deps(deps);

        let (req, plan) = auftrag();
        let id = req.id;
        kernel.accept(&req, &plan).await.unwrap();
        kernel.publish_gate(id).await.unwrap();
        kernel.begin_purge(id).await.unwrap();

        {
            let mut ks = kernel.state.lock().await;
            ks.jobs.get_mut(&id).unwrap().holds = 1;
        }

        let ctx = RequestContext::new(TenantId::SYSTEM, TxId(1));
        let mut witnesses = Vec::new();
        for scanner in kernel.store_scanners() {
            witnesses.push(
                scanner
                    .scan(&ctx, &plan, ScanTechnique::Structural, clock.as_ref())
                    .unwrap(),
            );
        }
        assert!(!witnesses.is_empty());
        assert!(witnesses.iter().all(|w| w.remaining() == 0));

        let receipt = kernel.seal(id, &witnesses).await.unwrap();
        assert!(receipt.guarantee.gated);
        assert!(
            !receipt.guarantee.purged,
            "mit aktivem Hold darf seal niemals purged=true vergeben"
        );
        assert!(
            receipt
                .exceptions
                .iter()
                .any(|e| matches!(e, ErasureException::LegalHold { .. })),
            "LegalHold-Ausnahme fehlt: {:?}",
            receipt.exceptions
        );
        assert_eq!(kernel.status(id).unwrap().state, ErasureState::Verifying);
        assert!(kernel.complete(id).await.is_err());

        // Gegenprobe: Sobald kein Hold mehr aktiv ist, siegelt derselbe Zeugenstand mit purged=true.
        {
            let mut ks = kernel.state.lock().await;
            ks.jobs.get_mut(&id).unwrap().holds = 0;
        }
        let receipt_unheld = kernel.seal(id, &witnesses).await.unwrap();
        assert!(receipt_unheld.guarantee.purged);
        assert_eq!(kernel.status(id).unwrap().state, ErasureState::Sealed);

        drop(kernel);
        storage.close().await.unwrap();
    }
}
