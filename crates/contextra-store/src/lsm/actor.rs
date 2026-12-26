//! Einzelschreiber-WAL-Writer-Aktor und Applier-Task (`SPEC §6.9`, `D-79`..`D-83`, `D-89`, `D-90`, `D-97`).
//!
//! Datenfluss:
//! ```text
//! Aufrufer ──CommitRequest──▶ [WAL-Writer-Aktor] ──Arc<DurableBatch>──▶ [Applier-Task] ──▶ visible_seq + watch<CommitSeq>
//!   (slotlos, lock-frei)       FCW · CommitSeq · ChunkSlot ·            MemTable/TimeIndex,   (Publikation)
//!                              Katalog/FP · Budget · MFW5 · 1 fsync     dann CommitApplier
//! ```

use crate::budget::{BudgetLedger, BudgetReservation};
use crate::erasure::gate::StoreGate;
use crate::lsm::catalog_kv::ChangedRow;
use crate::lsm::catalog_state::{
    catalog_put, fingerprint_key, generation_key, generation_value, is_system_key, manifest_delete,
    sync_active_generations, ActiveGenerations, CatalogState, CatalogTxn, ColMeta, DocState,
    GenerationSnapshot,
};
use crate::lsm::guard::LsmState;
use crate::lsm::lock_order::OrderedRwLock;
use crate::manifest::{ConfirmedWal, WalPosition};
use crate::memtable::MemTable;
use crate::time_index::TimeIndex;
use crate::txn::SnapshotRegistry;
use crate::wal::mfw5::{
    derive_wal_key, encode_frame, FrameSite, Mfw5Header, WalCheckpoint, MFW5_FLAG_DERIVED_WAL_KEY,
    MFW5_FLAG_ENCRYPTED, MFW5_FORMAT_VERSION,
};
use bytes::Bytes;
use contextra_crypto::KeyManager;
use contextra_ports::erasure::KeyScope;
use contextra_ports::gate::{RangeGate, ReadGate};
use contextra_ports::{
    Clock, CommitApplier, CommitOutcome, CommitRequest, DurableBatch, FrozenViews, StagedOp, WalOp,
};
use contextra_types::{
    CatalogColId, ChunkSlot, CommitSeq, ContextraError, DocKey, DurabilityMode, GenerationId,
    ModelMismatchDetail, PoisonCauseKind, Result, TenantId, TOMBSTONE_BIT,
};
use std::collections::BTreeMap;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, AtomicU8, Ordering};
use std::sync::Arc;
use tokio::sync::{mpsc, oneshot, watch};

/// Standardkapazität des gebundenen Eingangskanals vor Backpressure.
const WRITER_CHANNEL_CAP: usize = 1024;
/// Standardkapazität des gebundenen Applier-Kanals (`D-80`).
const APPLIER_CHANNEL_CAP: usize = 256;
/// Abstand zwischen zwei Budget-Versuchen eines wartenden Commits (`SB-32`).
const BUDGET_POLL: std::time::Duration = std::time::Duration::from_millis(5);
/// Empfohlene Wartezeit in `Overloaded`, nachdem `write_deadline` verstrichen ist.
const BUDGET_RETRY_AFTER_MS: u32 = 25;
/// Maximale Commits je Group-Commit-Batch (`D-04`).
const MAX_BATCH_COMMITS: usize = 128;
/// Bytegrenze je Group-Commit-Batch (geschätzte Anfragegröße, Rückstau `D-55`).
///
/// Begrenzt den Schreibpuffer, damit ein Batch aus vielen großen Anfragen den
/// RAM nicht unbegrenzt belegt; der Rest wartet im gebundenen Eingangskanal.
const MAX_BATCH_BYTES: u64 = 8 * 1024 * 1024;
/// Nach großen WAL-Batches wird `ctx.write_buf` auf höchstens 256 KiB geschrumpft (`B-548`).
const WAL_WRITE_BUF_SHRINK_CAP: usize = 256 * 1024;

/// Schrumpft den wiederverwendeten WAL-Schreibpuffer nach einem großen Batch (`B-548`).
fn shrink_write_buf(buf: &mut Vec<u8>) {
    if buf.capacity() > WAL_WRITE_BUF_SHRINK_CAP {
        buf.shrink_to(WAL_WRITE_BUF_SHRINK_CAP);
    }
}

/// Wo eine Vornullung im Hintergrund gescheitert ist.
#[derive(Debug)]
enum PrezeroError {
    /// Öffnen oder Schreiben: Nichts Zugesichertes betroffen, der Commit-Pfad füllt selbst vor
    /// und meldet den Fehler dort.
    Write(std::io::Error),
    /// `fsync`: Der Kernel meldet einen Write-back-Fehler nur einmal; der Store wird vergiftet
    /// (fsyncgate).
    Sync(std::io::Error),
}

/// Verdrängt synchronisierte Seiten in `[from, to)` per `fadvise(DONTNEED)` aus dem Page-Cache
/// (`B-548`). Angebrochene Seiten am Rand lässt der Kernel stehen.
fn advise_written(file: &dyn contextra_ports::VfsFile, from: u64, to: u64) {
    if from >= to {
        return;
    }
    if let Err(e) = file.advise_dontneed(from, to - from) {
        tracing::debug!("fadvise(dontneed) after prezero failed: {e}");
    }
}

/// Nullt `[from, target)` vor, synchronisiert und gibt die Seiten frei ([`advise_written`]).
fn prezero_sync_and_advise(
    file: &dyn contextra_ports::VfsFile,
    from: u64,
    target: u64,
) -> std::result::Result<(), PrezeroError> {
    prezero(file, from, target).map_err(PrezeroError::Write)?;
    crate::io_seam::sync_written(file, true).map_err(PrezeroError::Sync)?;
    advise_written(file, from, target);
    Ok(())
}

/// Ergebnis einer `FlushBarrier` durch die Pipeline (`D-80`, `V4`).
#[derive(Debug)]
pub struct FlushBarrierSnapshot {
    /// Bis einschließlich dieser Sequenz sind alle Commits eingefroren.
    pub cut_seq: CommitSeq,
    /// Eingefrorene MemTable (sofern Mutationen vorlagen).
    pub memtable: Option<Arc<MemTable>>,
    /// Eingefrorene Engine-Sichten über [`CommitApplier::freeze_at`].
    pub frozen_views: FrozenViews,
    /// Neuer WAL-Checkpoint auf das frisch rotierte Segment (`I-12`).
    pub wal_checkpoint: WalCheckpoint,
    /// Rotierte, versiegelte Vorgänger-WAL-Dateien `(seg_id, path)` zur späteren Bereinigung.
    pub sealed_wal_path: Option<PathBuf>,
}

/// Auslöser für den automatischen Flush (ST-18).
///
/// Der Applier signalisiert, sobald die aktive MemTable `limit_bytes` erreicht. `Notify`
/// speichert höchstens eine Erlaubnis: Mehrere Signale vor dem nächsten Flush fallen zu
/// einem zusammen, es entsteht keine Warteschlange.
#[derive(Clone)]
pub(crate) struct FlushTrigger {
    pub(crate) notify: Arc<tokio::sync::Notify>,
    pub(crate) limit_bytes: usize,
    pub(crate) max_wal_bytes: u64,
}

/// Konfigurations- und Initialparameter für den WAL-Writer-Aktor beim Store-Start.
pub struct ActorInit {
    /// Neuschreib-Reserve (`D-98`).
    pub(crate) reserve: Arc<crate::lsm::reserve::EraseReserve>,
    pub data_dir: PathBuf,
    pub durability_mode: DurabilityMode,
    pub max_segment_bytes: u64,
    pub key_manager: Option<Arc<KeyManager>>,
    pub clock: Arc<dyn Clock>,
    pub entropy: Arc<dyn crate::key_source::KeyMaterialSource>,
    pub applier: Arc<dyn CommitApplier>,
    pub state: Arc<OrderedRwLock<LsmState>>,
    pub snapshots: Arc<SnapshotRegistry>,
    pub budget: Arc<BudgetLedger>,
    pub initial_seq: CommitSeq,
    pub initial_time_index: TimeIndex,
    /// So viele Einträge von [`Self::initial_time_index`] stehen schon in Katalogzeilen.
    pub(crate) persisted_time_entries: usize,
    /// Fristuhr des Stores für das Alter der MemTables (`B-593`).
    pub(crate) deadline_clock: Arc<crate::compaction::deadline::DeadlineClock>,
    pub active_seg_id: u32,
    pub active_seg_path: PathBuf,
    pub active_seg_offset: u64,
    pub active_header_written: bool,
    pub initial_prev_tag: [u8; 16],
    /// Hier meldet der Writer jede mit `fsync` bestätigte Grenze.
    pub(crate) confirmed_wal: Arc<ConfirmedWal>,
    /// Katalogzustand aus Snapshot und Replay (ST-05).
    pub initial_catalog_state: CatalogState,
    /// Generationsstand der Compaction (`B-599`); der Applier schreibt ihn je Flush-Barriere fort.
    pub(crate) active_generations: ActiveGenerations,
    /// Wie lange [`Mfw5PipelineHandle::submit`] auf freies Schreibbudget wartet (SPEC §9.1).
    pub write_deadline: std::time::Duration,
    /// Einziger Weg für Hintergrund-Tasks (Writer, Applier, Reaper); hält die Verzeichnissperre.
    pub(crate) spawner: crate::lsm::lifetime::StoreSpawner,
    /// Erasure-Gate: jede Zulassung prüft die Zielschlüssel (ST-11).
    pub(crate) gate: Arc<StoreGate>,
    /// Dateisystem für WAL-Segmente (ST-15).
    pub(crate) io: crate::io_seam::StoreIo,
    /// Strict-Mode (`INCOMPAT_SEALED_SINCE_GENESIS`, `AP3-8`): weist unversiegelte
    /// Chunks, Records und Manifeste im Aktor mit `CryptoError::IntegrityViolation` ab.
    pub sealed_since_genesis: bool,
    /// Signal an die Flush-Schleife; `None` = kein automatischer Flush (Unit-Tests).
    pub(crate) flush_trigger: Option<FlushTrigger>,
    #[cfg(feature = "fault-injection")]
    pub faults: crate::wal::WalFaults,
}

/// Welche Sichten die `FlushBarrier` einfriert (WPS-04).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ViewFreeze {
    /// Vollstand über [`CommitApplier::freeze_at`] (erster Flush oder neue Kette).
    Full,
    /// Nur Änderungen in `(since, cut_seq]` über [`CommitApplier::freeze_delta`].
    DeltaSince(CommitSeq),
}

enum WriterCmd {
    Commit {
        req: CommitRequest,
        /// Vorab reserviertes Schreibbudget; Ablehnung oder Abbruch geben es per `Drop` frei.
        reservation: BudgetReservation,
        reply: oneshot::Sender<CommitOutcome>,
    },
    FlushBarrier {
        views: ViewFreeze,
        /// Gelöschte Schlüssel: Ausgeblendete Quellen darunter verlassen den Katalog, bevor
        /// er eingefroren wird (`D-222` Nr. 2).
        erased: Option<KeyScope>,
        reply: oneshot::Sender<Result<FlushBarrierSnapshot>>,
    },
    SetReadOnlyDegraded {
        degraded: bool,
    },
    /// Stand einer Collection für Phase A von `compact` (WPS-10).
    StageInfo {
        tenant: TenantId,
        col: CatalogColId,
        reply: oneshot::Sender<Result<StageInfo>>,
    },
    /// Quellendatensatz eines Dokuments (`B-20`).
    RetiredSeqs {
        tenant: TenantId,
        col: CatalogColId,
        slots: Vec<ChunkSlot>,
        reply: oneshot::Sender<Result<Vec<Option<CommitSeq>>>>,
    },
    SourceInfo {
        tenant: TenantId,
        col: CatalogColId,
        doc_key: DocKey,
        reply: oneshot::Sender<Result<Option<DocState>>>,
    },
    /// Markiert eine nicht aktive Quelle als physisch entfernt (`B-20`).
    MarkSourcePurged {
        tenant: TenantId,
        col: CatalogColId,
        doc_key: DocKey,
        reply: oneshot::Sender<Result<()>>,
    },
    Shutdown {
        reply: oneshot::Sender<Result<()>>,
    },
}

/// Stand einer Collection im Aktor zum Zeitpunkt der Anfrage (WPS-10).
#[derive(Debug, Clone)]
pub(crate) struct StageInfo {
    /// Letzte zugelassene Mutation der Collection; nach einem Neustart höchstens die
    /// Start-Seq des Aktors.
    pub last_mutation: CommitSeq,
    /// Aktive Generation.
    pub generation: GenerationId,
    /// Vorhandene Dokumente mit ihrer Version.
    pub docs: Vec<(DocKey, u64)>,
}

enum ApplierMsg {
    Batch {
        batch: Arc<DurableBatch>,
        reservation: BudgetReservation,
        reply: oneshot::Sender<CommitOutcome>,
    },
    FlushBarrier {
        cut_seq: CommitSeq,
        views: ViewFreeze,
        /// Geänderte Katalogzeilen (`B-585`).
        catalog_rows: Vec<ChangedRow>,
        /// Generationsstand zu `cut_seq` (`B-599`).
        generations: GenerationSnapshot,
        wal_checkpoint: WalCheckpoint,
        sealed_wal_path: Option<PathBuf>,
        reply: oneshot::Sender<Result<FlushBarrierSnapshot>>,
    },
    /// Antwort auf [`WriterCmd::StageInfo`] nach allen zuvor gesendeten Batches.
    StageBarrier {
        info: StageInfo,
        reply: oneshot::Sender<Result<StageInfo>>,
    },
    Shutdown {
        reply: oneshot::Sender<Result<()>>,
    },
}

/// Adaptive Gruppenbildung für WAL-Commits (`D-208 §4.5`, S-05).
///
/// Sammelt nur bei echter Nebenläufigkeit (`in_flight >= min_siblings`) und nie für P0
/// oder Einzelschreiber (`0 µs` Wartezeit). Die Wartezeit skaliert mit der EWMA der
/// gemessenen `fdatasync`-Dauer und ist profilabhängig nach oben begrenzt.
#[derive(Debug, Clone, Copy)]
pub(crate) struct AdaptiveBatchPolicy {
    ewma_sync_us: u64,
    max_delay_us: u64,
    min_siblings: usize,
}

impl AdaptiveBatchPolicy {
    pub(crate) fn for_profile(profile: contextra_types::DeploymentProfile) -> Self {
        let max_delay_us = match profile {
            contextra_types::DeploymentProfile::Micro => 1_500,
            contextra_types::DeploymentProfile::Edge
            | contextra_types::DeploymentProfile::Standard
            | contextra_types::DeploymentProfile::Regulated => 300,
        };
        Self {
            ewma_sync_us: 0,
            max_delay_us,
            min_siblings: 2,
        }
    }

    pub(crate) fn record_sync_us(&mut self, sample_us: u64) {
        if sample_us == 0 {
            return;
        }
        if self.ewma_sync_us == 0 {
            self.ewma_sync_us = sample_us;
        } else {
            self.ewma_sync_us = self
                .ewma_sync_us
                .saturating_mul(7)
                .saturating_add(sample_us)
                / 8;
        }
    }

    /// Wartezeit in Mikrosekunden: `0` für P0 und Einzelschreiber (`in_flight < min_siblings`).
    pub(crate) fn delay_us(&self, in_flight: usize, is_p0: bool) -> u64 {
        if is_p0 || in_flight < self.min_siblings || self.max_delay_us == 0 {
            return 0;
        }
        (self.ewma_sync_us / 4).min(self.max_delay_us)
    }
}

struct InFlightGuard(Arc<std::sync::atomic::AtomicUsize>);

impl Drop for InFlightGuard {
    fn drop(&mut self) {
        self.0.fetch_sub(1, Ordering::Release);
    }
}

/// Handle auf die laufende `V3`-Commit-Pipeline (`WAL-Writer-Aktor -> Applier-Task`).
#[derive(Clone)]
pub struct Mfw5PipelineHandle {
    reserve: Arc<crate::lsm::reserve::EraseReserve>,
    tx: mpsc::Sender<WriterCmd>,
    visible_seq: Arc<AtomicU64>,
    visible_watch_rx: watch::Receiver<CommitSeq>,
    snapshots: Arc<SnapshotRegistry>,
    budget: Arc<BudgetLedger>,
    clock: Arc<dyn Clock>,
    write_deadline: std::time::Duration,
    flush_notify: Option<Arc<tokio::sync::Notify>>,
    poisoned_code: Arc<AtomicU8>,
    read_only_degraded: Arc<AtomicBool>,
    time_index: Arc<parking_lot::RwLock<TimeIndex>>,
    applier: Arc<dyn CommitApplier>,
    in_flight_commits: Arc<std::sync::atomic::AtomicUsize>,
    #[cfg(feature = "fault-injection")]
    pub(crate) faults: crate::wal::WalFaults,
}

impl std::fmt::Debug for Mfw5PipelineHandle {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Mfw5PipelineHandle")
            .field("visible_seq", &self.visible_seq.load(Ordering::Relaxed))
            .field("poisoned", &self.is_poisoned())
            .field("read_only_degraded", &self.is_read_only_degraded())
            .finish()
    }
}

impl Mfw5PipelineHandle {
    /// Startet WAL-Writer-Aktor und Applier-Task aus dem wiederhergestellten Startzustand.
    pub fn spawn(init: ActorInit) -> Result<Self> {
        let (tx, rx) = mpsc::channel::<WriterCmd>(WRITER_CHANNEL_CAP);
        let (apply_tx, apply_rx) = mpsc::channel::<ApplierMsg>(APPLIER_CHANNEL_CAP);

        let visible_seq = Arc::new(AtomicU64::new(init.initial_seq.as_u64()));
        let (visible_watch_tx, visible_watch_rx) = watch::channel(init.initial_seq);
        let poisoned_code = Arc::new(AtomicU8::new(0));
        let read_only_degraded = Arc::new(AtomicBool::new(false));
        let seed_unix_ms = init
            .initial_time_index
            .entries()
            .last()
            .map_or(0, |&(ts, _)| ts);
        let time_index = Arc::new(parking_lot::RwLock::new(init.initial_time_index));

        #[cfg(feature = "fault-injection")]
        let handle_faults = init.faults.clone();

        let clock = Arc::clone(&init.clock);
        let flush_notify = init.flush_trigger.as_ref().map(|t| Arc::clone(&t.notify));

        // Starte Applier-Task (einziger Schreiber für MemTable, TimeIndex, CommitApplier, visible_seq).
        let applier_task_ctx = ApplierTaskCtx {
            state: Arc::clone(&init.state),
            time_index: Arc::clone(&time_index),
            applier: Arc::clone(&init.applier),
            active_generations: init.active_generations,
            visible_seq: Arc::clone(&visible_seq),
            visible_watch_tx,
            poisoned_code: Arc::clone(&poisoned_code),
            flush_trigger: init.flush_trigger.clone(),
            budget: Arc::clone(&init.budget),
            persisted_time_entries: init.persisted_time_entries,
            deadline_clock: init.deadline_clock,
        };
        init.spawner
            .spawn(run_applier_task(apply_rx, applier_task_ctx));

        // D-103: Wartungstakt (alle 1 s) widerruft abgelaufene Snapshot-Registrierungen
        // (max_pin_age = 60 s). Das Alter misst die Registry mit ihrer injizierten Uhr.
        #[cfg(not(contextra_loom))]
        {
            let reaper_snapshots = Arc::clone(&init.snapshots);
            let reaper_shutdown = visible_watch_rx.clone();
            let cancel = init.spawner.cancel_token();
            init.spawner.spawn(async move {
                let mut ticker = tokio::time::interval(std::time::Duration::from_secs(1));
                ticker.set_missed_tick_behavior(tokio::time::MissedTickBehavior::Skip);
                loop {
                    tokio::select! {
                        () = cancel.cancelled() => break,
                        _ = ticker.tick() => {}
                    }
                    if reaper_shutdown.has_changed().is_err() {
                        break;
                    }
                    let reaped = reaper_snapshots.reap_expired_now();
                    if !reaped.is_empty() {
                        tracing::warn!(
                            count = reaped.len(),
                            "D-103: abgelaufene Snapshots widerrufen"
                        );
                    }
                }
            });
        }

        // Starte WAL-Writer-Aktor (einziger Schreiber für WAL, CommitSeq, ChunkSlot, FCW, Katalog, FP).
        let next_seq = init
            .initial_seq
            .next()
            .ok_or_else(|| ContextraError::InvalidSequenceNumber(init.initial_seq.as_u64()))?;
        let mut boot_random = [0u8; 8];
        init.entropy.fill_key_bytes(&mut boot_random)?;

        let wal_key = init
            .key_manager
            .as_deref()
            .map(derive_wal_key)
            .transpose()?;

        let in_flight_commits = Arc::new(std::sync::atomic::AtomicUsize::new(0));
        let writer_ctx = WalWriterActorCtx {
            rx,
            apply_tx,
            data_dir: init.data_dir,
            durability_mode: init.durability_mode,
            max_segment_bytes: init.max_segment_bytes.max(4096),
            wal_key,
            clock: init.clock,
            entropy: init.entropy,
            poisoned_code: Arc::clone(&poisoned_code),
            read_only_degraded: Arc::clone(&read_only_degraded),
            next_seq,
            last_unix_ms: seed_unix_ms,
            seg_id: init.active_seg_id,
            seg_path: init.active_seg_path,
            seg_offset: init.active_seg_offset,
            durable_to: init.active_seg_offset,
            confirmed_wal: init.confirmed_wal,
            preallocated_len: init.active_seg_offset,
            header_written: init.active_header_written,
            seg_file: None,
            write_buf: Vec::new(),
            prev_tag: init.initial_prev_tag,
            boot_random,
            frame_counter: 0,
            catalog: init.initial_catalog_state,
            col_mutation: BTreeMap::new(),
            mutation_floor: init.initial_seq,
            gate: init.gate,
            io: init.io,
            sealed_since_genesis: init.sealed_since_genesis,
            spawner: init.spawner.clone(),
            reserve: Arc::clone(&init.reserve),
            synced_prealloc: init.active_seg_offset,
            next_prewarmed: None,
            bg_prezero: None,
            in_flight_commits: Arc::clone(&in_flight_commits),
            batch_policy: AdaptiveBatchPolicy::for_profile(
                contextra_types::DeploymentProfile::default(),
            ),
            #[cfg(feature = "fault-injection")]
            faults: init.faults,
        };
        init.spawner.spawn(run_wal_writer_actor(writer_ctx));

        Ok(Self {
            reserve: init.reserve,
            tx,
            visible_seq,
            visible_watch_rx,
            snapshots: init.snapshots,
            budget: init.budget,
            clock,
            write_deadline: init.write_deadline,
            flush_notify,
            poisoned_code,
            read_only_degraded,
            time_index,
            applier: init.applier,
            in_flight_commits,
            #[cfg(feature = "fault-injection")]
            faults: handle_faults,
        })
    }

    /// Übergibt einen [`CommitRequest`] und liefert ein dreiwertiges [`CommitOutcome`] (`D-89`).
    ///
    /// Abbruch der zurückgegebenen Future nach Einreihen bricht Schreiben/Anwenden/Publikation nicht ab (`I-6`).
    pub async fn submit(&self, req: CommitRequest) -> CommitOutcome {
        self.in_flight_commits.fetch_add(1, Ordering::AcqRel);
        let _in_flight = InFlightGuard(Arc::clone(&self.in_flight_commits));
        let reservation = match self.reserve_budget(&req).await {
            Ok(reservation) => reservation,
            Err(err) => return CommitOutcome::Rejected(err),
        };
        let (reply_tx, reply_rx) = oneshot::channel();
        if self
            .tx
            .send(WriterCmd::Commit {
                req,
                reservation,
                reply: reply_tx,
            })
            .await
            .is_err()
        {
            return CommitOutcome::Rejected(ContextraError::Poisoned {
                cause: decode_poison_code(self.poisoned_code.load(Ordering::Acquire)),
            });
        }
        match reply_rx.await {
            Ok(outcome) => outcome,
            Err(_) => CommitOutcome::DurabilityOutcomeUnknown {
                reason: "WAL writer/applier response channel closed".into(),
            },
        }
    }

    /// Backpressure (`D-90`, SPEC §9.1, `SB-32`): reserviert das Schreibbudget **außerhalb**
    /// des Aktors, damit Löschungen und Barrieren nie hinter einem Wartenden stehen. Jede
    /// Ablehnung weckt den Flush; nach `write_deadline` kommt `Overloaded`. Ein Abbruch der
    /// Future hinterlässt nichts, die Reservierung ist RAII.
    async fn reserve_budget(&self, req: &CommitRequest) -> Result<BudgetReservation> {
        let bytes = estimate_request_bytes(req);
        let limit = self.budget.write_share_bytes();
        if bytes > limit {
            return Err(ContextraError::InvalidInput(format!(
                "commit needs about {bytes} bytes, the write budget is {limit} bytes; raise max_ram_mb or split the batch"
            ).into()));
        }
        let deadline_nanos = u64::try_from(self.write_deadline.as_nanos()).unwrap_or(u64::MAX);
        let deadline = self.clock.monotonic_nanos().saturating_add(deadline_nanos);
        loop {
            // Zustände, in denen Warten nichts ändert.
            if self.is_poisoned() {
                return Err(ContextraError::Poisoned {
                    cause: decode_poison_code(self.poisoned_code.load(Ordering::Acquire)),
                });
            }
            if self.is_read_only_degraded() && !is_delete_only(req) {
                return Err(ContextraError::ReadOnlyDegraded);
            }
            match self.budget.try_reserve_write(bytes, BUDGET_RETRY_AFTER_MS) {
                Ok(reservation) => return Ok(reservation),
                Err(err) => {
                    if let Some(notify) = &self.flush_notify {
                        notify.notify_one();
                    }
                    if self.clock.monotonic_nanos() >= deadline {
                        return Err(err);
                    }
                }
            }
            tokio::time::sleep(BUDGET_POLL).await;
        }
    }

    /// Synchronisiert eine `FlushBarrier` durch WAL-Writer -> Applier (`V4`, `D-80`).
    pub async fn flush_barrier(&self, views: ViewFreeze) -> Result<FlushBarrierSnapshot> {
        self.send_flush_barrier(views, None).await
    }

    /// [`Self::flush_barrier`] für den WAL-Schnitt eines Löschlaufs: Der eingefrorene Katalog
    /// enthält die ausgeblendeten Quellen aus `erased` nicht mehr. Snapshot und WAL-Checkpoint
    /// wechseln danach im selben `MANIFEST`-Satz.
    pub(crate) async fn flush_barrier_erasing(
        &self,
        views: ViewFreeze,
        erased: KeyScope,
    ) -> Result<FlushBarrierSnapshot> {
        self.send_flush_barrier(views, Some(erased)).await
    }

    async fn send_flush_barrier(
        &self,
        views: ViewFreeze,
        erased: Option<KeyScope>,
    ) -> Result<FlushBarrierSnapshot> {
        let (reply_tx, reply_rx) = oneshot::channel();
        self.tx
            .send(WriterCmd::FlushBarrier {
                views,
                erased,
                reply: reply_tx,
            })
            .await
            .map_err(|_| ContextraError::Poisoned {
                cause: decode_poison_code(self.poisoned_code.load(Ordering::Acquire)),
            })?;
        reply_rx.await.map_err(|_| ContextraError::Poisoned {
            cause: decode_poison_code(self.poisoned_code.load(Ordering::Acquire)),
        })?
    }

    /// Fragt den Stand einer Collection ab (Phase A von `compact`, WPS-10). Bei Erfolg ist
    /// `visible_seq >= last_mutation`.
    pub(crate) async fn stage_info(
        &self,
        tenant: TenantId,
        col: CatalogColId,
    ) -> Result<StageInfo> {
        let poisoned = || ContextraError::Poisoned {
            cause: decode_poison_code(self.poisoned_code.load(Ordering::Acquire)),
        };
        let (reply_tx, reply_rx) = oneshot::channel();
        self.tx
            .send(WriterCmd::StageInfo {
                tenant,
                col,
                reply: reply_tx,
            })
            .await
            .map_err(|_| poisoned())?;
        reply_rx.await.map_err(|_| poisoned())?
    }

    /// Quellendatensatz (`aktiv | retired | purged`, Slots) eines Dokuments (`B-20`).
    pub(crate) async fn source_info(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        doc_key: DocKey,
    ) -> Result<Option<DocState>> {
        let (reply_tx, reply_rx) = oneshot::channel();
        self.tx
            .send(WriterCmd::SourceInfo {
                tenant,
                col,
                doc_key,
                reply: reply_tx,
            })
            .await
            .map_err(|_| self.poisoned_error())?;
        reply_rx.await.map_err(|_| self.poisoned_error())?
    }

    /// Beginn der Löschfrist je Slot in Unix-Millisekunden (`INV-DELETE-5`).
    pub(crate) async fn retired_at_unix_ms(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        slots: Vec<ChunkSlot>,
    ) -> Result<Vec<Option<u64>>> {
        let (reply_tx, reply_rx) = oneshot::channel();
        self.tx
            .send(WriterCmd::RetiredSeqs {
                tenant,
                col,
                slots,
                reply: reply_tx,
            })
            .await
            .map_err(|_| self.poisoned_error())?;
        let seqs = reply_rx.await.map_err(|_| self.poisoned_error())??;
        let time_index = self.time_index.read();
        Ok(seqs
            .into_iter()
            .map(|seq| seq.and_then(|seq| time_index.unix_ms_at(seq)))
            .collect())
    }

    /// Markiert eine weich gelöschte Quelle als physisch entfernt (`B-20`).
    pub(crate) async fn mark_source_purged(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        doc_key: DocKey,
    ) -> Result<()> {
        let (reply_tx, reply_rx) = oneshot::channel();
        self.tx
            .send(WriterCmd::MarkSourcePurged {
                tenant,
                col,
                doc_key,
                reply: reply_tx,
            })
            .await
            .map_err(|_| self.poisoned_error())?;
        reply_rx.await.map_err(|_| self.poisoned_error())?
    }

    fn poisoned_error(&self) -> ContextraError {
        ContextraError::Poisoned {
            cause: decode_poison_code(self.poisoned_code.load(Ordering::Acquire)),
        }
    }

    /// Setzt/entfernt `ReadOnlyDegraded` (z. B. nach ENOSPC bei Flush/Compaction, `I-8`, `R-10`).
    pub async fn set_read_only_degraded(&self, degraded: bool) {
        self.read_only_degraded.store(degraded, Ordering::Release);
        if degraded {
            release_reserve(&self.reserve).await;
        }
        // Aktor beendet: das Flag ist oben bereits gesetzt, mehr ist nicht zu tun.
        if self
            .tx
            .send(WriterCmd::SetReadOnlyDegraded { degraded })
            .await
            .is_err()
        {}
    }

    /// Beendet WAL-Writer und Applier geordnet und wartet deren Drain ab.
    pub async fn shutdown(&self) -> Result<()> {
        let (reply_tx, reply_rx) = oneshot::channel();
        if self
            .tx
            .send(WriterCmd::Shutdown { reply: reply_tx })
            .await
            .is_err()
        {
            return Ok(());
        }
        match reply_rx.await {
            Ok(res) => res,
            Err(_) => Ok(()),
        }
    }

    /// Atomarer Snapshot-Pin unter `active.lock()` (`I-4`, Loom **L1**).
    pub fn pin_current(&self) -> crate::txn::SnapshotGuard {
        self.snapshots.pin_current(&self.visible_seq)
    }

    /// `gc_horizon(&visible_seq)` unter `active.lock()` (`I-4`).
    pub fn gc_horizon(&self) -> u64 {
        self.snapshots.gc_horizon(&self.visible_seq)
    }

    /// Rohreferenz auf `visible_seq` (nur für `SnapshotRegistry::pin_current`).
    pub fn visible_atomic(&self) -> &AtomicU64 {
        &self.visible_seq
    }

    /// Aktuell publizierte `CommitSeq` (`Ordering::Acquire`).
    pub fn visible_seq_u64(&self) -> u64 {
        self.visible_seq.load(Ordering::Acquire)
    }

    /// Watch-Empfänger auf publizierte [`CommitSeq`]s (`SPEC §6.9` Schritt 4).
    pub fn watch_visible(&self) -> watch::Receiver<CommitSeq> {
        self.visible_watch_rx.clone()
    }

    /// Übersetzt einen Unix-Zeitstempel deterministisch in `CommitSeq` (`T-15`).
    pub fn resolve_time_at(&self, unix_ms: u64) -> Option<CommitSeq> {
        self.time_index.read().resolve_at_or_before(unix_ms)
    }

    /// `Err(Poisoned)`, sobald vergiftet (ST-06).
    pub fn ensure_unpoisoned(&self) -> Result<()> {
        ensure_unpoisoned(&self.poisoned_code)
    }

    /// Prüft auf irreversibles Poison (`I-7`).
    pub fn is_poisoned(&self) -> bool {
        self.poisoned_code.load(Ordering::Acquire) != 0
    }

    /// Gespeicherte Poison-Ursache (erste gewinnt), `None` solange unvergiftet.
    pub fn poison_cause(&self) -> Option<PoisonCauseKind> {
        match self.poisoned_code.load(Ordering::Acquire) {
            0 => None,
            code => Some(decode_poison_code(code)),
        }
    }

    /// Prüft auf `ReadOnlyDegraded` (`I-8`).
    pub fn is_read_only_degraded(&self) -> bool {
        self.read_only_degraded.load(Ordering::Acquire)
    }

    /// Zugriff auf den lock-freien `BudgetLedger`.
    pub fn budget(&self) -> &Arc<BudgetLedger> {
        &self.budget
    }

    /// Zugriff auf den injizierten `CommitApplier`.
    pub fn applier(&self) -> &Arc<dyn CommitApplier> {
        &self.applier
    }
}

/// Beantwortet einen Oneshot; ein bereits verschwundener Empfänger ist kein Fehler (`I-6`).
fn send_reply<T>(tx: oneshot::Sender<T>, value: T) {
    #[expect(
        clippy::let_underscore_must_use,
        reason = "D-93/receiver-gone: Aufrufer hat die Future abgebrochen; Commit bleibt gültig (I-6)"
    )]
    let _ = tx.send(value);
}

/// Setzt Poison genau einmal; die erste Ursache bleibt erhalten (`I-7`).
fn poison_once(code: &AtomicU8, cause: PoisonCauseKind) {
    #[expect(
        clippy::let_underscore_must_use,
        reason = "D-93/none-is-meaning: Fehlschlag heißt bereits vergiftet, erste Ursache gewinnt"
    )]
    let _ = code.compare_exchange(
        0,
        encode_poison_code(cause),
        Ordering::AcqRel,
        Ordering::Acquire,
    );
}

#[allow(deprecated)] // `HmacChainDiverged` bleibt dekodierbar (SB-16).
fn encode_poison_code(cause: PoisonCauseKind) -> u8 {
    match cause {
        PoisonCauseKind::FsyncFailed => 1,
        PoisonCauseKind::WriteFailed => 2,
        PoisonCauseKind::TruncateFailed => 3,
        PoisonCauseKind::HmacChainDiverged => 4,
        PoisonCauseKind::TornWrite => 5,
        PoisonCauseKind::ApplyInvariantViolated => 6,
        _ => 1,
    }
}

/// `Err(Poisoned)`, sobald der Store vergiftet ist (ST-06): Flush, Rotation und Löschen
/// dürfen danach nichts mehr am Verzeichnis ändern, das WAL bleibt die Beweislage.
pub(crate) fn ensure_unpoisoned(code: &AtomicU8) -> Result<()> {
    match code.load(Ordering::Acquire) {
        0 => Ok(()),
        c => Err(ContextraError::Poisoned {
            cause: decode_poison_code(c),
        }),
    }
}

#[allow(deprecated)] // `HmacChainDiverged` bleibt dekodierbar (SB-16).
fn decode_poison_code(code: u8) -> PoisonCauseKind {
    match code {
        2 => PoisonCauseKind::WriteFailed,
        3 => PoisonCauseKind::TruncateFailed,
        4 => PoisonCauseKind::HmacChainDiverged,
        5 => PoisonCauseKind::TornWrite,
        6 => PoisonCauseKind::ApplyInvariantViolated,
        _ => PoisonCauseKind::FsyncFailed,
    }
}

/// Ergebnis der Hintergrund-Vornullung.
type PrezeroHandle = tokio::task::JoinHandle<std::result::Result<(), PrezeroError>>;

type PrewarmHandle = tokio::task::JoinHandle<
    std::result::Result<(Arc<dyn contextra_ports::VfsFile>, u64), PrezeroError>,
>;

struct WalWriterActorCtx {
    reserve: Arc<crate::lsm::reserve::EraseReserve>,
    /// Bis hier ist die Vorabfüllung synchronisiert; liegt [`Self::preallocated_len`] darüber,
    /// braucht der nächste Commit `sync_all`.
    synced_prealloc: u64,
    rx: mpsc::Receiver<WriterCmd>,
    /// Startet Vornullung und Pre-Warming. Sein Abbruch-Token schließt den Eingang; bereits
    /// angenommene Befehle laufen zu Ende.
    spawner: crate::lsm::lifetime::StoreSpawner,
    apply_tx: mpsc::Sender<ApplierMsg>,
    data_dir: PathBuf,
    durability_mode: DurabilityMode,
    max_segment_bytes: u64,
    /// Einmal beim Spawn aus dem Store-DEK abgeleiteter WAL-Domänenschlüssel (`B-304`, `Domain::Wal`).
    wal_key: Option<KeyManager>,
    clock: Arc<dyn Clock>,
    entropy: Arc<dyn crate::key_source::KeyMaterialSource>,
    poisoned_code: Arc<AtomicU8>,
    read_only_degraded: Arc<AtomicBool>,
    next_seq: CommitSeq,
    last_unix_ms: u64,
    seg_id: u32,
    seg_path: PathBuf,
    seg_offset: u64,
    /// Bis hier ist das aktive Segment mit `fsync` bestätigt (`B-551`). Beim Fortsetzen das
    /// ganze Segment: Das Öffnen schreibt es dauerhaft neu.
    durable_to: u64,
    confirmed_wal: Arc<ConfirmedWal>,
    preallocated_len: u64,
    header_written: bool,
    /// Offenes Schreib-Handle des aktiven Segments (`I-STO-11`): einmal je Segment
    /// geöffnet, bei Rotation oder Schreibfehler verworfen.
    seg_file: Option<Arc<dyn contextra_ports::VfsFile>>,
    /// Wiederverwendeter Schreibpuffer für Header und Frames eines Batches.
    write_buf: Vec<u8>,
    prev_tag: [u8; 16],
    boot_random: [u8; 8],
    frame_counter: u32,
    catalog: CatalogState,
    /// Letzte zugelassene Mutation je Collection (WPS-10). Nicht persistiert: Nach einem
    /// Neustart gilt für jede Collection [`Self::mutation_floor`], Stages aus einem früheren
    /// Lauf sind damit ungültig.
    col_mutation: BTreeMap<(TenantId, CatalogColId), CommitSeq>,
    /// Start-Seq des Aktors; Untergrenze für [`Self::col_mutation`].
    mutation_floor: CommitSeq,
    gate: Arc<StoreGate>,
    io: crate::io_seam::StoreIo,
    /// Strict-Mode (`INCOMPAT_SEALED_SINCE_GENESIS`, `AP3-8`).
    sealed_since_genesis: bool,
    /// Hintergrund-Pre-Warming für das nächste WAL-Segment (`B-544`), eliminiert 1-MiB-Stalls
    /// im Commit-Hotpath beim Segmentwechsel.
    next_prewarmed: Option<(u32, PrewarmHandle)>,
    /// Hintergrund-Vornullung des nächsten 1-MiB-Blocks im aktiven WAL-Segment (S-05).
    bg_prezero: Option<(u32, u64, PrezeroHandle)>,
    in_flight_commits: Arc<std::sync::atomic::AtomicUsize>,
    batch_policy: AdaptiveBatchPolicy,
    #[cfg(feature = "fault-injection")]
    faults: crate::wal::WalFaults,
}

impl WalWriterActorCtx {
    fn poison(&self, cause: PoisonCauseKind) {
        poison_once(&self.poisoned_code, cause);
    }

    fn is_poisoned(&self) -> bool {
        self.poisoned_code.load(Ordering::Acquire) != 0
    }

    fn stage_info(&self, tenant: TenantId, col: CatalogColId) -> Result<StageInfo> {
        let meta = self
            .catalog
            .col(tenant, col)
            .ok_or_else(|| col_not_found(tenant, col))?;
        Ok(StageInfo {
            last_mutation: last_mutation(&self.col_mutation, self.mutation_floor, tenant, col),
            generation: meta.generation,
            docs: self.catalog.present_docs(tenant, col),
        })
    }

    /// Validiert & übersetzt einen `CommitRequest` VOR Eintritt in den Schreibpuffer (`D-89`, `D-90`, `D-97`).
    ///
    /// Bei Rückgabe von `Err(e)` darf garantiert nichts geschrieben worden sein (`Rejected(e)`).
    fn admit_request(&mut self, req: CommitRequest) -> Result<DurableBatch> {
        if self.is_poisoned() {
            return Err(ContextraError::Poisoned {
                cause: decode_poison_code(self.poisoned_code.load(Ordering::Acquire)),
            });
        }
        if self.read_only_degraded.load(Ordering::Acquire) && !is_delete_only(&req) {
            return Err(ContextraError::ReadOnlyDegraded);
        }

        let est_bytes = estimate_request_bytes(&req);
        // Übersetzen und sofort auf den Katalogzustand anwenden; jeder Fehler rollt die
        // ganze Anfrage zurück (`CatalogTxn`, ST-27). Schlägt danach das Schreiben fehl,
        // vergiftet der Aktor den Store, der RAM-Zustand wird nie wieder benutzt.
        let mut txn = self.catalog.begin();
        let mut ops = Vec::new();
        let mut push = |txn: &mut CatalogTxn<'_>, op: WalOp| -> Result<()> {
            txn.apply(&op)?;
            ops.push(op);
            Ok(())
        };
        match req {
            CommitRequest::CreateCollection {
                tenant,
                name,
                expected_dim,
                fingerprint_bytes,
            } => {
                // Beide Felder oder keins (`B-55`): sonst entstünde die Collection ohne
                // vollständige Bindung.
                let binding = match (expected_dim, fingerprint_bytes) {
                    (None, None) => None,
                    (Some(dim), Some(fp)) => Some((dim, Bytes::from(fp))),
                    _ => {
                        return Err(ContextraError::invalid_input(
                            "CreateCollection needs expected_dim and fingerprint_bytes together",
                        ));
                    }
                };
                let id = match txn.state().col_id(tenant, &name) {
                    Some(existing) => existing,
                    None => txn.state().next_col_id(tenant)?,
                };
                push(&mut txn, catalog_put(tenant, &name, id))?;
                if let Some((dim, fp)) = binding {
                    bind_fingerprint(&mut txn, &mut push, tenant, id, dim, fp)?;
                }
            }
            CommitRequest::BindFingerprint {
                tenant,
                col,
                dim,
                fingerprint_bytes,
            } => {
                bind_fingerprint(&mut txn, &mut push, tenant, col, dim, fingerprint_bytes)?;
            }
            CommitRequest::CompactCutover {
                tenant,
                col,
                new_gen,
                new_next_slot,
                rewritten_manifests,
                expected_mutation,
            } => {
                let cur_gen = txn
                    .state()
                    .col(tenant, col)
                    .ok_or_else(|| col_not_found(tenant, col))?
                    .generation;
                if cur_gen.as_u64().checked_add(1) != Some(new_gen.as_u64()) {
                    return Err(ContextraError::invalid_input(format!(
                        "CompactCutover new_gen ({new_gen}) must be current + 1 ({cur_gen} + 1)"
                    )));
                }
                // WPS-10: Phase A hat die Datensätze am Stand `expected_mutation` kopiert;
                // jede spätere Mutation (Chunk, Retire, Manifest) fehlte in `new_gen`.
                // Feldweise: `txn` leiht `self.catalog` exklusiv.
                let last = last_mutation(&self.col_mutation, self.mutation_floor, tenant, col);
                if last != expected_mutation {
                    return Err(ContextraError::Conflict(format!(
                        "CompactCutover t:{}:c:{} stale: collection changed at {last}, stage based on {expected_mutation}",
                        tenant.as_u64(),
                        col.as_u32()
                    ).into()));
                }
                // Ein laufender Erasure-Auftrag auf der Collection verwirft die Stage: Sie
                // kann Kopien der zu löschenden Datensätze unter neuen Schlüsseln enthalten.
                if !matches!(
                    self.gate.check_prefix(&col_prefix(tenant, col)),
                    RangeGate::EntirelyOpen
                ) {
                    return Err(ContextraError::Erased);
                }
                for (doc_key, expected_version, manifest_bytes) in rewritten_manifests {
                    if self.sealed_since_genesis
                        && manifest_bytes.first() != Some(&crate::record::SEALED_MANIFEST_VERSION)
                    {
                        return Err(contextra_crypto::CryptoError::IntegrityViolation.into());
                    }
                    push(
                        &mut txn,
                        WalOp::PutManifest {
                            tenant,
                            col,
                            expected_version,
                            doc_key,
                            manifest_bytes,
                        },
                    )?;
                }
                push(
                    &mut txn,
                    WalOp::KvPut {
                        key: generation_key(tenant, col),
                        value: generation_value(new_gen, new_next_slot),
                    },
                )?;
            }
            CommitRequest::DropCollection {
                tenant,
                name,
                intent_key,
                intent_value,
            } => {
                // `EraseTarget::Collection { collection: "default" }.validate()` schützt `"default"`
                // beim einzelnen `drop_collection`; der Aktor selbst lässt das Entfernen zu, damit
                // `erase_tenant` auch `"default"` eines Mandanten vollständig bereinigen kann (`AP6`).
                reject_system_key(&intent_key)?;
                let col = txn.state().col_id(tenant, &name).ok_or_else(|| {
                    ContextraError::NotFound(
                        format!("collection not found: {}", name.as_str()).into(),
                    )
                })?;
                push(&mut txn, WalOp::DropCollection { tenant, col })?;
                push(
                    &mut txn,
                    WalOp::KvDelete {
                        key: crate::record::catalog_key(tenant, name.as_str()),
                    },
                )?;
                push(
                    &mut txn,
                    WalOp::KvPut {
                        key: intent_key,
                        value: intent_value,
                    },
                )?;
            }
            CommitRequest::SubmitBatch { ops: staged } => {
                let mut assigned_chunks: Vec<(TenantId, CatalogColId, ChunkSlot)> = Vec::new();
                for op in staged {
                    match op {
                        StagedOp::PutChunk {
                            tenant,
                            col,
                            record_bytes,
                            vector,
                        } => {
                            if self.sealed_since_genesis {
                                return Err(
                                    contextra_crypto::CryptoError::IntegrityViolation.into()
                                );
                            }
                            let meta = txn
                                .state()
                                .col(tenant, col)
                                .ok_or_else(|| col_not_found(tenant, col))?;
                            if let Some((dim, ref vals)) = vector {
                                validate_vector(meta, dim, vals)?;
                            }
                            let slot = ChunkSlot(meta.next_slot);
                            let gen = meta.generation;
                            assigned_chunks.push((tenant, col, slot));
                            push(
                                &mut txn,
                                WalOp::PutRecord {
                                    tenant,
                                    col,
                                    gen,
                                    slot,
                                    record_bytes,
                                },
                            )?;
                            if let Some((dim, values)) = vector {
                                push(
                                    &mut txn,
                                    WalOp::PutVector {
                                        tenant,
                                        col,
                                        slot,
                                        dim,
                                        values,
                                    },
                                )?;
                            }
                        }
                        StagedOp::PutSealedChunk {
                            tenant,
                            col,
                            record_bytes,
                            vector,
                        } => {
                            if self.sealed_since_genesis
                                && record_bytes.first()
                                    != Some(&crate::record::SEALED_VALUE_VERSION)
                            {
                                return Err(
                                    contextra_crypto::CryptoError::IntegrityViolation.into()
                                );
                            }
                            let meta = txn
                                .state()
                                .col(tenant, col)
                                .ok_or_else(|| col_not_found(tenant, col))?;
                            crate::record::decode_sealed_value(&record_bytes)?;
                            if let Some((dim, ref sealed_bytes)) = vector {
                                if self.sealed_since_genesis
                                    && sealed_bytes.first()
                                        != Some(&crate::record::SEALED_VALUE_VERSION)
                                {
                                    return Err(
                                        contextra_crypto::CryptoError::IntegrityViolation.into()
                                    );
                                }
                                let Some((bound_dim, _)) = &meta.fingerprint else {
                                    return Err(ContextraError::invalid_input(
                                        "vector without bound embedding fingerprint",
                                    ));
                                };
                                if dim != *bound_dim {
                                    return Err(ContextraError::EmbeddingDimensionMismatch {
                                        expected: *bound_dim as usize,
                                        got: dim as usize,
                                    });
                                }
                                crate::record::decode_sealed_value(sealed_bytes)?;
                            }
                            let slot = ChunkSlot(meta.next_slot);
                            let gen = meta.generation;
                            assigned_chunks.push((tenant, col, slot));
                            push(
                                &mut txn,
                                WalOp::PutRecord {
                                    tenant,
                                    col,
                                    gen,
                                    slot,
                                    record_bytes,
                                },
                            )?;
                            if let Some((dim, sealed_bytes)) = vector {
                                push(
                                    &mut txn,
                                    WalOp::PutSealedVector {
                                        tenant,
                                        col,
                                        slot,
                                        dim,
                                        sealed_bytes,
                                    },
                                )?;
                            }
                        }
                        StagedOp::Retire {
                            tenant,
                            col,
                            gen,
                            slot,
                        } => {
                            push(
                                &mut txn,
                                WalOp::Retire {
                                    tenant,
                                    col,
                                    gen,
                                    slot,
                                },
                            )?;
                        }
                        StagedOp::PutManifest {
                            tenant,
                            col,
                            expected_version,
                            doc_key,
                            manifest_bytes,
                        } => {
                            if self.sealed_since_genesis
                                && !matches!(
                                    manifest_bytes.first().copied(),
                                    Some(
                                        crate::record::SEALED_MANIFEST_VERSION
                                            | crate::record::STAGED_SEALED_MANIFEST_VERSION
                                    )
                                )
                            {
                                return Err(
                                    contextra_crypto::CryptoError::IntegrityViolation.into()
                                );
                            }
                            let resolved_bytes = match manifest_bytes.first().copied() {
                                Some(crate::record::STAGED_MANIFEST_VERSION) => {
                                    let meta = txn
                                        .state()
                                        .col(tenant, col)
                                        .ok_or_else(|| col_not_found(tenant, col))?;
                                    let staged_manifest =
                                        crate::record::StagedDocumentManifest::decode(
                                            &manifest_bytes,
                                        )?;
                                    let mut resolved = staged_manifest.resolve(
                                        tenant,
                                        col,
                                        meta.generation,
                                        &assigned_chunks,
                                    )?;
                                    // Der Store zählt die Version, auch über `DeleteManifest`
                                    // hinweg; das Manifest muss sie tragen, sonst scheitert jede
                                    // spätere FCW-Bedingung (`EX-05`).
                                    resolved.version =
                                        txn.state().next_version(tenant, col, &doc_key);
                                    Bytes::from(resolved.encode()?)
                                }
                                Some(crate::record::STAGED_SEALED_MANIFEST_VERSION) => {
                                    let meta = txn
                                        .state()
                                        .col(tenant, col)
                                        .ok_or_else(|| col_not_found(tenant, col))?;
                                    let staged_manifest =
                                        crate::record::StagedSealedDocumentManifest::decode(
                                            &manifest_bytes,
                                        )?;
                                    let mut resolved = staged_manifest.resolve(
                                        tenant,
                                        col,
                                        meta.generation,
                                        &assigned_chunks,
                                    )?;
                                    resolved.version =
                                        txn.state().next_version(tenant, col, &doc_key);
                                    Bytes::from(resolved.encode()?)
                                }
                                _ => manifest_bytes,
                            };
                            push(
                                &mut txn,
                                WalOp::PutManifest {
                                    tenant,
                                    col,
                                    expected_version,
                                    doc_key,
                                    manifest_bytes: resolved_bytes,
                                },
                            )?;
                        }
                        StagedOp::DeleteManifest {
                            tenant,
                            col,
                            expected_version,
                            doc_key,
                        } => {
                            if txn.state().col(tenant, col).is_none() {
                                return Err(col_not_found(tenant, col));
                            }
                            let cur = txn.state().doc(tenant, col, &doc_key);
                            if !cur.present() || cur.version != expected_version {
                                return Err(ContextraError::Conflict(format!(
                                    "FCW delete manifest mismatch on t:{}:c:{}:dm: expected {}, current {:?}",
                                    tenant.as_u64(),
                                    col.as_u32(),
                                    expected_version,
                                    cur.present().then_some(cur.version)
                                ).into()));
                            }
                            push(&mut txn, manifest_delete(tenant, col, &doc_key))?;
                        }
                        StagedOp::KvPut { key, value } => {
                            reject_system_key(&key)?;
                            push(&mut txn, WalOp::KvPut { key, value })?;
                        }
                        StagedOp::KvDelete { key } => {
                            reject_system_key(&key)?;
                            push(&mut txn, WalOp::KvDelete { key })?;
                        }
                    }
                }
            }
        }
        if self.sealed_since_genesis {
            for op in &ops {
                let unsealed = match op {
                    WalOp::PutRecord { record_bytes, .. } => {
                        record_bytes.first() != Some(&crate::record::SEALED_VALUE_VERSION)
                    }
                    WalOp::PutVector { .. } => true,
                    WalOp::PutSealedVector { sealed_bytes, .. } => {
                        sealed_bytes.first() != Some(&crate::record::SEALED_VALUE_VERSION)
                    }
                    WalOp::PutManifest { manifest_bytes, .. } => {
                        manifest_bytes.first() != Some(&crate::record::SEALED_MANIFEST_VERSION)
                    }
                    _ => false,
                };
                if unsealed {
                    return Err(contextra_crypto::CryptoError::IntegrityViolation.into());
                }
            }
        }
        check_erasure_gate(&self.gate, &ops)?;
        // SB-31: Grenzen vor Budget, Katalog und `CommitSeq` prüfen; `txn` wird sonst verworfen.
        crate::limits::validate_ops(&ops)?;
        txn.commit(self.next_seq);
        let concrete_ops = ops;

        let commit_seq = self.next_seq;
        self.next_seq = commit_seq
            .next()
            .ok_or_else(|| ContextraError::InvalidSequenceNumber(commit_seq.as_u64()))?;
        for op in &concrete_ops {
            if let Some(key) = op_collection(op) {
                self.col_mutation.insert(key, commit_seq);
            }
        }
        let now_ms = self.clock.now_unix_nanos() / 1_000_000;
        let commit_unix_ms = now_ms.max(self.last_unix_ms);
        self.last_unix_ms = commit_unix_ms;

        Ok(DurableBatch {
            commit_seq,
            commit_unix_ms,
            ops: concrete_ops,
            applied_bytes: est_bytes,
        })
    }

    /// Startet im Hintergrund das Pre-Warming (Öffnen, 4-KiB-Prezero, `sync_all` + `sync_dir`)
    /// für das nächste WAL-Segment, sobald das aktive Segment zur Hälfte gefüllt ist (`B-544`).
    fn maybe_spawn_prewarm(&mut self) {
        if self.durability_mode == DurabilityMode::MemoryOnly
            || !self.header_written
            || self.next_prewarmed.is_some()
            || self.seg_offset < self.max_segment_bytes / 2
            || self.is_poisoned()
        {
            return;
        }
        let Some(next_id) = self.seg_id.checked_add(1) else {
            return;
        };
        let next_path = self.data_dir.join(format!("wal_{:06}.wal", next_id));
        let target = WAL_PREZERO_CHUNK_BYTES.min(self.max_segment_bytes);
        let io = self.io.clone();
        let data_dir = self.data_dir.clone();
        let handle = self.spawner.spawn_blocking(move || {
            let file =
                open_segment(&io, &next_path).map_err(|e| PrezeroError::Write(into_io(e)))?;
            prezero_sync_and_advise(file.as_ref(), 0, target)?;
            io.vfs()
                .sync_dir(&data_dir)
                .map_err(|e| PrezeroError::Sync(into_io(e)))?;
            io.write_stats()
                .record_write(crate::io_seam::IoWriteCategory::Wal, target);
            io.write_stats().record_sync_written(true);
            io.write_stats().record_sync_dir();
            Ok((file, target))
        });
        self.next_prewarmed = Some((next_id, handle));
    }

    /// S-05: Startet im Hintergrund die Vornullung des nächsten 1-MiB-Blocks im aktiven
    /// Segment, sobald der vorbereitete Bereich zu mindestens 50 % gefüllt ist.
    fn maybe_spawn_bg_prezero(&mut self) {
        if self.durability_mode == DurabilityMode::MemoryOnly
            || self.is_poisoned()
            || self.bg_prezero.is_some()
            || self.preallocated_len == 0
            || self.preallocated_len >= self.max_segment_bytes
        {
            return;
        }
        let threshold = self
            .preallocated_len
            .saturating_sub(WAL_PREZERO_CHUNK_BYTES / 2);
        if self.seg_offset < threshold {
            return;
        }
        if self.seg_file.is_none() {
            return;
        }
        let from = self.preallocated_len;
        let target = from
            .saturating_add(WAL_PREZERO_CHUNK_BYTES)
            .min(self.max_segment_bytes);
        if target <= from {
            return;
        }
        let seg_id = self.seg_id;
        let io = self.io.clone();
        let path = self.seg_path.clone();
        let handle = self.spawner.spawn_blocking(move || {
            // Eigenes Handle: Linux meldet einen Write-back-Fehler je geöffneter Datei nur
            // einmal. Über ein geteiltes Handle nähme dieser `fsync` dem Commit den Fehler weg.
            let file = open_segment(&io, &path).map_err(|e| PrezeroError::Write(into_io(e)))?;
            prezero_sync_and_advise(file.as_ref(), from, target)?;
            io.write_stats().record_write(
                crate::io_seam::IoWriteCategory::Wal,
                target.saturating_sub(from),
            );
            io.write_stats().record_sync_written(true);
            Ok(())
        });
        self.bg_prezero = Some((seg_id, target, handle));
    }

    /// Übernimmt eine fertige (oder bei `wait == true` laufende) Hintergrund-Vornullung.
    async fn poll_bg_prezero(&mut self, wait: bool) {
        let should_take = match self.bg_prezero.as_ref() {
            Some((_, _, h)) => wait || h.is_finished(),
            None => false,
        };
        if !should_take {
            return;
        }
        if let Some((seg_id, target, handle)) = self.bg_prezero.take() {
            if self.settle_prezero(handle.await).is_some() && seg_id == self.seg_id {
                self.preallocated_len = self.preallocated_len.max(target);
                self.synced_prealloc = self.synced_prealloc.max(target);
            }
        }
    }

    /// Wertet eine Hintergrund-Vornullung aus. Ein gescheiterter `fsync` (oder eine
    /// abgebrochene Task mit ungewissem Ausgang) vergiftet den Store.
    fn settle_prezero<T>(
        &self,
        joined: std::result::Result<std::result::Result<T, PrezeroError>, tokio::task::JoinError>,
    ) -> Option<T> {
        match joined {
            Ok(Ok(value)) => Some(value),
            Ok(Err(PrezeroError::Write(error))) => {
                tracing::warn!(%error, "WAL-Vornullung gescheitert, Commit-Pfad füllt selbst vor");
                None
            }
            Ok(Err(PrezeroError::Sync(error))) => {
                tracing::error!(%error, "fsync der WAL-Vornullung gescheitert");
                self.poison(PoisonCauseKind::FsyncFailed);
                None
            }
            Err(error) => {
                tracing::error!(%error, "WAL-Vornullung abgebrochen");
                self.poison(PoisonCauseKind::FsyncFailed);
                None
            }
        }
    }

    /// Rotiert bei Segment-Größenlimit oder `frame_counter == u32::MAX` (`I-13`).
    async fn prepare_segment_rotation(&mut self) -> Option<PathBuf> {
        // Vorabgefüllt, aber ohne Header: weiterverwenden. Sonst bliebe hinter dem neuen
        // Segment ein unbeschriebenes zurück, das die Recovery als Korruption wertet.
        if !self.header_written && self.preallocated_len > 0 {
            return None;
        }
        // Vornullung des alten und Pre-Warming des neuen Segments beenden. Meldet eine davon
        // einen gescheiterten `fsync`, ist der Store vergiftet: Ein weiterer `fsync` könnte
        // Erfolg für Seiten melden, die der Kernel schon verworfen hat.
        self.poll_bg_prezero(true).await;
        let prewarmed = match self.next_prewarmed.take() {
            Some((id, handle)) => self.settle_prezero(handle.await).map(|ready| (id, ready)),
            None => None,
        };
        if self.is_poisoned() {
            return None;
        }
        // Vor jeder Änderung: Mit dem alten Präfix und Zähler 0 wiederholten sich Nonces.
        let mut boot_random = [0u8; 8];
        if let Err(error) = self.entropy.fill_key_bytes(&mut boot_random) {
            tracing::error!(%error, "kein Zufall für das neue WAL-Segment");
            self.poison(PoisonCauseKind::WriteFailed);
            return None;
        }
        let old = if self.header_written {
            Some(self.seg_path.clone())
        } else {
            None
        };
        self.seg_id = self.seg_id.saturating_add(1);
        self.seg_path = self.data_dir.join(format!("wal_{:06}.wal", self.seg_id));
        self.seg_offset = 0;
        self.durable_to = 0;
        self.preallocated_len = 0;
        self.synced_prealloc = 0;
        self.header_written = false;
        // Das alte Handle wird hier geschlossen. Im Modus `Synced` ist jeder Batch bereits per
        // `fsync` dauerhaft, ein weiteres `fsync` entfällt (`R-4`). In `Buffered` bliebe das
        // abgelöste Segment sonst ungesynct: Nach Stromausfall fehlte es ganz oder teilweise,
        // der Nachfolger aber hätte Frames (`B-526`). Darum einmal `fsync` samt Verzeichnis.
        if self.durability_mode == DurabilityMode::Buffered {
            if let Some(file) = self.seg_file.as_ref() {
                let failed = match crate::io_seam::sync_written(file.as_ref(), true) {
                    Ok(()) => self
                        .io
                        .vfs()
                        .sync_dir(&self.data_dir)
                        .err()
                        .map(|e| e.to_string()),
                    Err(e) => Some(e.to_string()),
                };
                if let Some(err) = failed {
                    tracing::error!(error = %err, "abgelöstes WAL-Segment nicht dauerhaft (Buffered)");
                    self.poison(PoisonCauseKind::FsyncFailed);
                }
            }
        }
        self.seg_file = None;
        if let Some((id, (file, prealloc_len))) = prewarmed {
            if id == self.seg_id {
                self.seg_file = Some(file);
                self.preallocated_len = prealloc_len;
                self.synced_prealloc = prealloc_len;
            }
        }
        self.frame_counter = 0;
        self.boot_random = boot_random;
        old
    }

    /// Füllt das aktive Segment so weit vor, dass `bound` Byte hineinpassen, bevor eine
    /// Anfrage den Zustand verändert (`D-176`). `ENOSPC` ist so ein eindeutiges Nein.
    async fn prefill_wal(&mut self, bound: u64) -> std::io::Result<()> {
        let start = if self.header_written {
            self.seg_offset
        } else {
            crate::wal::mfw5::MFW5_HEADER_LEN as u64
        };
        let need = start.saturating_add(bound);
        if need <= self.preallocated_len {
            return Ok(());
        }
        // Eine laufende Vornullung schreibt Nullen ab `preallocated_len`. Liefe sie neben dieser
        // Vorabfüllung weiter, überschriebe sie womöglich Frames, die danach dort landen.
        self.poll_bg_prezero(true).await;
        if need <= self.preallocated_len || self.is_poisoned() {
            return Ok(());
        }
        let target = prefill_target(self.preallocated_len, need, self.max_segment_bytes);
        let (io, path) = (self.io.clone(), self.seg_path.clone());
        let (cached, from) = (self.seg_file.take(), self.preallocated_len);
        let file = tokio::task::spawn_blocking(move || {
            let file = match cached {
                Some(file) => file,
                None => open_segment(&io, &path).map_err(into_io)?,
            };
            prezero(file.as_ref(), from, target)?;
            io.write_stats().record_wal_inline_prezero();
            io.write_stats().record_write(
                crate::io_seam::IoWriteCategory::Wal,
                target.saturating_sub(from),
            );
            Ok::<_, std::io::Error>(file)
        })
        .await
        .map_err(std::io::Error::other)??;
        self.seg_file = Some(file);
        self.preallocated_len = target;
        Ok(())
    }

    /// Entfernt ein Segment, dessen Vorabfüllung vor dem Header gescheitert ist.
    fn discard_unwritten_segment(&mut self) -> Result<()> {
        if self.header_written {
            return Ok(());
        }
        self.seg_file = None;
        self.preallocated_len = 0;
        self.synced_prealloc = 0;
        if self.io.vfs().exists(&self.seg_path)? {
            self.io.vfs().remove_file(&self.seg_path)?;
            self.io.vfs().sync_dir(&self.data_dir)?;
        }
        Ok(())
    }

    /// Schafft Platz für die Gruppe oder liefert die Absage an alle. Ohne Reserve bleibt es
    /// beim bisherigen Verhalten (`ENOSPC` beim Schreiben vergiftet).
    async fn ensure_wal_space(&mut self, bound: u64) -> Result<()> {
        if !self.reserve.enabled()
            || self.durability_mode == DurabilityMode::MemoryOnly
            || self.is_poisoned()
        {
            return Ok(());
        }
        let mut result = self.prefill_wal(bound).await;
        if matches!(&result, Err(e) if crate::lsm::ops::compaction::is_enospc_io(e)) {
            self.read_only_degraded.store(true, Ordering::Release);
            tracing::warn!("WAL-ENOSPC: Store wechselt auf ReadOnlyDegraded (D-176)");
            release_reserve(&self.reserve).await;
            // Mit dem freigegebenen Platz laufen reine Löschungen weiter.
            result = self.prefill_wal(bound).await;
        }
        let Err(error) = result else {
            return Ok(());
        };
        let discarded = self.discard_unwritten_segment();
        if crate::lsm::ops::compaction::is_enospc_io(&error) && discarded.is_ok() {
            return Err(ContextraError::ReadOnlyDegraded);
        }
        tracing::error!(%error, ?discarded, "WAL-Vorabfüllung gescheitert");
        self.poison(PoisonCauseKind::WriteFailed);
        Err(ContextraError::Poisoned {
            cause: PoisonCauseKind::WriteFailed,
        })
    }
}

async fn release_reserve(reserve: &Arc<crate::lsm::reserve::EraseReserve>) {
    let reserve = Arc::clone(reserve);
    match tokio::task::spawn_blocking(move || reserve.release()).await {
        Ok(Ok(())) => {}
        Ok(Err(error)) => tracing::warn!(%error, "RESERVE nicht freigebbar"),
        Err(error) => tracing::warn!(%error, "Freigabe der RESERVE abgebrochen"),
    }
}

fn into_io(error: ContextraError) -> std::io::Error {
    match error {
        ContextraError::Io(error) => error,
        other => std::io::Error::other(other.to_string()),
    }
}

fn open_segment(
    io: &crate::io_seam::StoreIo,
    path: &std::path::Path,
) -> Result<Arc<dyn contextra_ports::VfsFile>> {
    if let Some(parent) = path.parent() {
        io.vfs().create_dir_all(parent)?;
    }
    let opts = contextra_ports::VfsOpenOptions::write_create();
    Ok(Arc::from(io.vfs().open(path, &opts)?))
}

/// Ziel der Vorabfüllung: mindestens ein Block mehr, höchstens bis zur Segmentgrenze.
fn prefill_target(preallocated: u64, need: u64, max_segment: u64) -> u64 {
    need.max(preallocated.saturating_add(WAL_PREZERO_CHUNK_BYTES))
        .min(max_segment.max(need))
}

/// Schreibt explizite Nullen in `[from, to)`.
fn prezero(file: &dyn contextra_ports::VfsFile, from: u64, to: u64) -> std::io::Result<()> {
    let zeros = [0u8; WAL_ZERO_BUF_BYTES];
    let mut pos = from;
    while pos < to {
        let want = usize::try_from((to - pos).min(WAL_ZERO_BUF_BYTES as u64))
            .unwrap_or(WAL_ZERO_BUF_BYTES);
        let n = file.write_at(zeros.get(..want).unwrap_or(&zeros), pos)?;
        if n == 0 {
            return Err(std::io::ErrorKind::WriteZero.into());
        }
        pos = pos.saturating_add(n as u64);
    }
    Ok(())
}

/// Weist jede Operation auf einen vom Erasure-Gate gesperrten Schlüssel ab (ST-11);
/// bei unlesbarem Journal (Fail-Closed) jede schreibende Anfrage.
fn check_erasure_gate(gate: &StoreGate, ops: &[WalOp]) -> Result<()> {
    if !gate.is_active() {
        return Ok(());
    }
    if gate.is_fail_closed() {
        return Err(ContextraError::Storage(
            "erasure journal unreadable".to_string().into(),
        ));
    }
    for op in ops {
        if let Some(key) = crate::record::wal_op_key(op) {
            if gate.check(&key).is_blocked() {
                return Err(ContextraError::Erased);
            }
        }
    }
    Ok(())
}

/// Vektor nur bei gebundenem Fingerprint, mit dessen Dimension und nur endlichen Werten
/// (ST-08, Zielentwurf F).
fn validate_vector(meta: &ColMeta, dim: u32, vals: &[f32]) -> Result<()> {
    let Some((bound_dim, _)) = &meta.fingerprint else {
        return Err(ContextraError::invalid_input(
            "vector without bound embedding fingerprint",
        ));
    };
    if dim != *bound_dim || vals.len() != *bound_dim as usize {
        return Err(ContextraError::EmbeddingDimensionMismatch {
            expected: *bound_dim as usize,
            got: vals.len(),
        });
    }
    if !vals.iter().all(|v| v.is_finite()) {
        return Err(ContextraError::invalid_input(
            "vector contains NaN or infinite values",
        ));
    }
    Ok(())
}

/// Rohe KV-Operationen auf Systemschlüssel umgehen FCW und Katalog (ST-04).
fn reject_system_key(key: &[u8]) -> Result<()> {
    if is_system_key(key) || crate::record::decode_vector_key(key).is_some() {
        return Err(ContextraError::invalid_input(
            "raw KvPut/KvDelete on store system keys is not allowed",
        ));
    }
    Ok(())
}

/// Präfix aller Schlüssel einer Collection: `t:{tenant}:c:{col}:`.
pub(crate) fn col_prefix(tenant: TenantId, col: CatalogColId) -> Vec<u8> {
    format!("t:{}:c:{}:", tenant.as_u64(), col.as_u32()).into_bytes()
}

/// Letzte zugelassene Mutation einer Collection, mindestens `floor` (WPS-10).
fn last_mutation(
    col_mutation: &BTreeMap<(TenantId, CatalogColId), CommitSeq>,
    floor: CommitSeq,
    tenant: TenantId,
    col: CatalogColId,
) -> CommitSeq {
    col_mutation.get(&(tenant, col)).copied().unwrap_or(floor)
}

/// Collection, die eine Operation verändert (WPS-10); `None` für Schlüssel außerhalb
/// von `t:{tenant}:c:{col}:` (Katalog, freie Nutzerschlüssel).
#[expect(
    clippy::disallowed_methods,
    reason = "D-93/none-is-meaning: None heißt \"Schlüssel ohne Collection-Präfix\", der Parsefehler trägt keine weitere Information"
)]
fn op_collection(op: &WalOp) -> Option<(TenantId, CatalogColId)> {
    if let WalOp::PutVector { tenant, col, .. }
    | WalOp::PutSealedVector { tenant, col, .. }
    | WalOp::DropCollection { tenant, col } = op
    {
        return Some((*tenant, *col));
    }
    let key = crate::record::wal_op_key(op)?;
    let (tenant, rest) = split_decimal(key.strip_prefix(b"t:")?)?;
    let (col, _) = split_decimal(rest.strip_prefix(b"c:")?)?;
    Some((TenantId(tenant), CatalogColId(u32::try_from(col).ok()?)))
}

/// Liest eine Dezimalzahl bis zum nächsten `:` und liefert den Rest danach.
#[expect(
    clippy::disallowed_methods,
    reason = "D-93/none-is-meaning: None heißt \"Schlüssel ohne Collection-Präfix\", der Parsefehler trägt keine weitere Information"
)]
fn split_decimal(bytes: &[u8]) -> Option<(u64, &[u8])> {
    let end = bytes.iter().position(|b| *b == b':')?;
    let num = std::str::from_utf8(bytes.get(..end)?).ok()?.parse().ok()?;
    Some((num, bytes.get(end + 1..)?))
}

/// Gemeinsame Bindungslogik von `BindFingerprint` und `CreateCollection` (`B-55`).
///
/// Erste Bindung: `KvPut(fingerprint_key)` in dieselbe `txn`/`ops`-Folge, damit der
/// Aufrufer sie zusammen mit weiteren Operationen in einem `MFW5`-Frame schreibt.
/// Identische Bindung: idempotent ohne Mutation. Abweichende Bindung: `ModelMismatch`;
/// der Aufrufer verwirft die `txn` (Rollback), es entsteht keine Mutation.
fn bind_fingerprint<F>(
    txn: &mut CatalogTxn<'_>,
    push: &mut F,
    tenant: TenantId,
    col: CatalogColId,
    dim: u32,
    fingerprint_bytes: Bytes,
) -> Result<()>
where
    F: FnMut(&mut CatalogTxn<'_>, WalOp) -> Result<()>,
{
    let meta = txn
        .state()
        .col(tenant, col)
        .ok_or_else(|| col_not_found(tenant, col))?;
    if dim == 0 {
        return Err(ContextraError::invalid_input(
            "embedding dimension must be > 0",
        ));
    }
    match &meta.fingerprint {
        Some((stored_dim, stored_fp)) if *stored_dim != dim || *stored_fp != fingerprint_bytes => {
            Err(ContextraError::ModelMismatch(Box::new(
                ModelMismatchDetail {
                    collection: format!("t:{}:c:{}", tenant.as_u64(), col.as_u32()),
                    stored: format!("dim={stored_dim},len={}", stored_fp.len()),
                    offered: format!("dim={dim},len={}", fingerprint_bytes.len()),
                },
            )))
        }
        // Idempotent identischer Fingerprint: keine erneute Mutation nötig.
        Some(_) => Ok(()),
        None => {
            let mut val = Vec::with_capacity(4 + fingerprint_bytes.len());
            val.extend_from_slice(&dim.to_le_bytes());
            val.extend_from_slice(&fingerprint_bytes);
            push(
                txn,
                WalOp::KvPut {
                    key: fingerprint_key(tenant, col),
                    value: Bytes::from(val),
                },
            )
        }
    }
}

fn col_not_found(tenant: TenantId, col: CatalogColId) -> ContextraError {
    ContextraError::NotFound(
        format!(
            "collection t:{}:c:{} does not exist",
            tenant.as_u64(),
            col.as_u32()
        )
        .into(),
    )
}

fn is_delete_only(req: &CommitRequest) -> bool {
    match req {
        CommitRequest::SubmitBatch { ops } => ops.iter().all(|op| {
            matches!(
                op,
                StagedOp::Retire { .. }
                    | StagedOp::KvDelete { .. }
                    | StagedOp::DeleteManifest { .. }
            )
        }),
        CommitRequest::DropCollection { .. } => true,
        CommitRequest::CreateCollection { .. }
        | CommitRequest::BindFingerprint { .. }
        | CommitRequest::CompactCutover { .. } => false,
    }
}
const WAL_PREZERO_CHUNK_BYTES: u64 = 1024 * 1024;
/// 4 KiB statt 64 KiB, damit unter Linux >= 6.16 (`ext4` Large Folios) kein 64-KiB-Folio
/// je Commit als schmutzig abgerechnet wird (`B-544`, `D-208`).
const WAL_ZERO_BUF_BYTES: usize = 4 * 1024;

/// Steuerdaten für [`write_wal_batch`] (Fehlerinjektion und `fsync`-Bedarf).
struct WalBatchWrite {
    do_sync: bool,
    need_header: bool,
    preallocated_len: u64,
    synced_prealloc: u64,
    max_segment_bytes: u64,
    torn_write: Option<usize>,
    injected_sync_errno: Option<i32>,
}

/// Schreibt einen kodierten Batch ab `offset` in das aktive Segment (`I-1`, `I-STO-11`, `SPEC-HO B4`).
///
/// Öffnet das Segment nur, wenn `cached` leer ist (erster Batch im Segment oder nach
/// einem Fehler), und liefert das Handle samt neuer Vorabfüll-Länge zurück. Neue
/// Segmente werden schrittweise mit expliziten Nullbytes (ohne `fallocate`) vorab befüllt;
/// innerhalb des vorab gefüllten Bereichs genügt `sync_data`, bei Dateiwachstum `sync_all`.
fn write_wal_batch(
    io: &crate::io_seam::StoreIo,
    seg_path: &std::path::Path,
    cached: Option<Arc<dyn contextra_ports::VfsFile>>,
    bytes: &[u8],
    offset: u64,
    ctl: WalBatchWrite,
) -> std::result::Result<(Arc<dyn contextra_ports::VfsFile>, u64), (PoisonCauseKind, String)> {
    let write_failed = |what: &str, e: &dyn std::fmt::Display| {
        (PoisonCauseKind::WriteFailed, format!("{what}: {e}"))
    };
    let file: Arc<dyn contextra_ports::VfsFile> = match cached {
        Some(file) => file,
        None => {
            if let Some(parent) = seg_path.parent() {
                io.vfs()
                    .create_dir_all(parent)
                    .map_err(|e| write_failed("create wal dir failed", &e))?;
            }
            let opts = contextra_ports::VfsOpenOptions::write_create();
            Arc::from(
                io.vfs()
                    .open(seg_path, &opts)
                    .map_err(|e| write_failed("open wal failed", &e))?,
            )
        }
    };
    let write_all_at = |slice: &[u8], base: u64| {
        crate::io_seam::write_all_at(file.as_ref(), slice, base)
            .map_err(|e| write_failed("write wal failed", &e))
    };
    if let Some(limit) = ctl.torn_write {
        let prefix_len = limit.min(bytes.len());
        if let Some(slice) = bytes.get(..prefix_len) {
            write_all_at(slice, offset)?;
        }
        return Err((
            PoisonCauseKind::WriteFailed,
            format!("WAL torn write injected at {prefix_len} bytes"),
        ));
    }
    let write_end = offset.saturating_add(bytes.len() as u64);
    let new_prealloc = if write_end > ctl.preallocated_len {
        let target = prefill_target(ctl.preallocated_len, write_end, ctl.max_segment_bytes);
        // S-05: Zähle jeden synchronen Inline-Prezero-Rückfall auf dem Commit-Pfad.
        io.write_stats().record_wal_inline_prezero();
        prezero(file.as_ref(), ctl.preallocated_len, target)
            .map_err(|e| write_failed("write wal failed", &e))?;
        io.write_stats().record_write(
            crate::io_seam::IoWriteCategory::Wal,
            target.saturating_sub(ctl.preallocated_len),
        );
        target
    } else {
        ctl.preallocated_len
    };
    let grew = new_prealloc > ctl.synced_prealloc;
    write_all_at(bytes, offset)?;
    io.write_stats().record_write(
        crate::io_seam::IoWriteCategory::Wal,
        u64::try_from(bytes.len()).unwrap_or(u64::MAX),
    );
    if ctl.do_sync {
        if let Some(errno) = ctl.injected_sync_errno {
            return Err((
                PoisonCauseKind::FsyncFailed,
                format!("WAL fsync failed (injected errno {errno})"),
            ));
        }
        crate::io_seam::sync_written(file.as_ref(), grew).map_err(|e| {
            (
                PoisonCauseKind::FsyncFailed,
                format!("WAL fsync failed: {e}"),
            )
        })?;
        io.write_stats().record_sync_written(grew);
        advise_written(
            file.as_ref(),
            write_end.max(ctl.synced_prealloc),
            new_prealloc,
        );
        if ctl.need_header {
            if let Some(parent) = seg_path.parent() {
                io.vfs().sync_dir(parent).map_err(|e| {
                    (
                        PoisonCauseKind::FsyncFailed,
                        format!("WAL sync_dir failed: {e}"),
                    )
                })?;
            }
        }
    }
    Ok((file, new_prealloc))
}

fn estimate_request_bytes(req: &CommitRequest) -> u64 {
    match req {
        CommitRequest::CreateCollection {
            name,
            fingerprint_bytes,
            ..
        } => (64 + name.as_str().len() + fingerprint_bytes.as_ref().map_or(0, Vec::len)) as u64,
        CommitRequest::BindFingerprint {
            fingerprint_bytes, ..
        } => (64 + fingerprint_bytes.len()) as u64,
        CommitRequest::CompactCutover {
            rewritten_manifests,
            ..
        } => {
            let mut sum = 128u64;
            for (dk, _, mb) in rewritten_manifests {
                sum = sum.saturating_add(64 + dk.as_bytes().len() as u64 + mb.len() as u64);
            }
            sum
        }
        CommitRequest::DropCollection {
            name,
            intent_key,
            intent_value,
            ..
        } => (64 + name.as_str().len() + intent_key.len() + intent_value.len()) as u64,
        CommitRequest::SubmitBatch { ops } => {
            let mut sum = 32u64;
            for op in ops {
                sum = sum.saturating_add(match op {
                    StagedOp::PutChunk {
                        record_bytes,
                        vector,
                        ..
                    } => {
                        let v_bytes = vector.as_ref().map_or(0, |(_, vals)| {
                            vals.len().saturating_mul(4).saturating_add(64)
                        });
                        64 + record_bytes.len() as u64 + v_bytes as u64
                    }
                    StagedOp::PutSealedChunk {
                        record_bytes,
                        vector,
                        ..
                    } => {
                        let v_bytes = vector
                            .as_ref()
                            .map_or(0, |(_, bytes)| bytes.len().saturating_add(64));
                        64 + record_bytes.len() as u64 + v_bytes as u64
                    }
                    StagedOp::Retire { .. } => 32,
                    StagedOp::PutManifest {
                        doc_key,
                        manifest_bytes,
                        ..
                    } => 64 + doc_key.as_bytes().len() as u64 + manifest_bytes.len() as u64,
                    StagedOp::KvPut { key, value } => 48 + key.len() as u64 + value.len() as u64,
                    StagedOp::KvDelete { key } => 48 + key.len() as u64,
                    StagedOp::DeleteManifest { doc_key, .. } => {
                        48 + doc_key.as_bytes().len() as u64
                    }
                });
            }
            sum
        }
    }
}

async fn run_wal_writer_actor(mut ctx: WalWriterActorCtx) {
    let mut pending_cmd: Option<WriterCmd> = None;
    let mut draining = false;

    loop {
        let first = match pending_cmd.take() {
            Some(c) => c,
            None => {
                let cancel = ctx.spawner.cancel_token();
                let next = tokio::select! {
                    biased;
                    c = ctx.rx.recv() => c,
                    () = cancel.cancelled(), if !draining => {
                        // Keine neuen Befehle mehr; was im Kanal liegt, wird noch beantwortet.
                        draining = true;
                        ctx.rx.close();
                        continue;
                    }
                };
                match next {
                    Some(c) => c,
                    None => break,
                }
            }
        };

        match first {
            WriterCmd::Shutdown { reply } => {
                ctx.poll_bg_prezero(true).await;
                if let Some((prewarm_id, handle)) = ctx.next_prewarmed.take() {
                    if let Ok(Ok((file, _))) = handle.await {
                        drop(file);
                        if prewarm_id != ctx.seg_id || !ctx.header_written {
                            let prewarm_path =
                                ctx.data_dir.join(format!("wal_{:06}.wal", prewarm_id));
                            if let Err(e) = ctx.io.vfs().remove_file(&prewarm_path) {
                                tracing::warn!(
                                    error = %e,
                                    "ungenutztes Pre-Warm-Segment beim Shutdown nicht entfernbar"
                                );
                            }
                        }
                    }
                }
                let (a_tx, a_rx) = oneshot::channel();
                // Ist der Applier schon beendet, liefert `a_rx` sofort `Err` und damit `Ok(())`.
                let res = match ctx
                    .apply_tx
                    .send(ApplierMsg::Shutdown { reply: a_tx })
                    .await
                {
                    Ok(()) => a_rx.await.unwrap_or(Ok(())),
                    Err(_) => Ok(()),
                };
                send_reply(reply, res);
                break;
            }
            WriterCmd::SetReadOnlyDegraded { degraded } => {
                ctx.read_only_degraded.store(degraded, Ordering::Release);
            }
            WriterCmd::SourceInfo {
                tenant,
                col,
                doc_key,
                reply,
            } => {
                let res = ensure_unpoisoned(&ctx.poisoned_code)
                    .map(|()| ctx.catalog.source(tenant, col, &doc_key));
                send_reply(reply, res);
            }
            WriterCmd::RetiredSeqs {
                tenant,
                col,
                slots,
                reply,
            } => {
                let res = ensure_unpoisoned(&ctx.poisoned_code).map(|()| {
                    slots
                        .iter()
                        .map(|&slot| ctx.catalog.retired_seq(tenant, col, slot))
                        .collect()
                });
                send_reply(reply, res);
            }
            WriterCmd::MarkSourcePurged {
                tenant,
                col,
                doc_key,
                reply,
            } => {
                let res = ensure_unpoisoned(&ctx.poisoned_code)
                    .and_then(|()| ctx.catalog.mark_purged(tenant, col, &doc_key));
                send_reply(reply, res);
            }
            WriterCmd::StageInfo { tenant, col, reply } => {
                match ensure_unpoisoned(&ctx.poisoned_code)
                    .and_then(|()| ctx.stage_info(tenant, col))
                {
                    // Über den Applier beantworten: Er arbeitet der Reihe nach, bei der Antwort
                    // ist jeder zuvor zugelassene Batch sichtbar (`visible >= last_mutation`).
                    // Ist der Applier beendet, sieht der Aufrufer den geschlossenen Kanal.
                    Ok(info) => {
                        if ctx
                            .apply_tx
                            .send(ApplierMsg::StageBarrier { info, reply })
                            .await
                            .is_err()
                        {}
                    }
                    Err(e) => send_reply(reply, Err(e)),
                }
            }
            WriterCmd::FlushBarrier {
                views,
                erased,
                reply,
            } => {
                if let Err(e) = ensure_unpoisoned(&ctx.poisoned_code) {
                    send_reply(reply, Err(e));
                    continue;
                }
                let cut_seq = ctx.next_seq.saturating_sub(1);
                if let Some(erased) = erased {
                    ctx.catalog.forget_hidden_sources(|key| {
                        crate::erasure::gate::scope_contains(&erased, key)
                    });
                }
                let sealed = if ctx.durability_mode != DurabilityMode::MemoryOnly {
                    ctx.prepare_segment_rotation().await
                } else {
                    None
                };
                // Scheiterte beim Wechsel ein `fsync`, meldet der Flush keinen Erfolg.
                if let Err(e) = ensure_unpoisoned(&ctx.poisoned_code) {
                    send_reply(reply, Err(e));
                    continue;
                }
                let catalog_rows = match ctx.catalog.take_changed_rows() {
                    Ok(rows) => rows,
                    Err(e) => {
                        send_reply(reply, Err(e));
                        continue;
                    }
                };
                let wal_checkpoint = WalCheckpoint {
                    min_replay_seg_id: ctx.seg_id,
                    min_replay_offset: if ctx.header_written {
                        ctx.seg_offset
                    } else {
                        crate::wal::mfw5::MFW5_HEADER_LEN as u64
                    },
                    anchor_tag: ctx.prev_tag,
                    retired_hwm_seq: cut_seq,
                };
                // Erst hier ist jeder Cutover bis `cut_seq` in jedem Dauerhaftigkeitsmodus
                // gesichert (die Rotation hat in `Buffered` gesynct).
                let generations = ctx.catalog.active_generations();
                if ctx
                    .apply_tx
                    .send(ApplierMsg::FlushBarrier {
                        cut_seq,
                        views,
                        catalog_rows,
                        generations,
                        wal_checkpoint,
                        sealed_wal_path: sealed,
                        reply,
                    })
                    .await
                    .is_err()
                {
                    ctx.poison(PoisonCauseKind::WriteFailed);
                }
            }
            WriterCmd::Commit {
                req,
                reservation,
                reply,
            } => {
                let mut group = Vec::with_capacity(16);
                let mut group_bytes = estimate_request_bytes(&req);
                group.push((req, reservation, reply));

                // Group-Commit-Drain (`D-04`, `D-55`) + adaptive Gruppenbildung (S-05, `D-208 §4.5`).
                while group.len() < MAX_BATCH_COMMITS && group_bytes < MAX_BATCH_BYTES {
                    match ctx.rx.try_recv() {
                        Ok(WriterCmd::Commit {
                            req,
                            reservation,
                            reply,
                        }) => {
                            group_bytes = group_bytes.saturating_add(estimate_request_bytes(&req));
                            group.push((req, reservation, reply));
                        }
                        Ok(other) => {
                            pending_cmd = Some(other);
                            break;
                        }
                        Err(_) => break,
                    }
                }
                if pending_cmd.is_none()
                    && group.len() < MAX_BATCH_COMMITS
                    && group_bytes < MAX_BATCH_BYTES
                {
                    let in_flight = ctx.in_flight_commits.load(Ordering::Acquire);
                    let delay_us = ctx.batch_policy.delay_us(in_flight, false);
                    if delay_us > 0 {
                        if let Ok(Some(cmd)) = tokio::time::timeout(
                            std::time::Duration::from_micros(delay_us),
                            ctx.rx.recv(),
                        )
                        .await
                        {
                            match cmd {
                                WriterCmd::Commit {
                                    req,
                                    reservation,
                                    reply,
                                } => {
                                    group_bytes =
                                        group_bytes.saturating_add(estimate_request_bytes(&req));
                                    group.push((req, reservation, reply));
                                    while group.len() < MAX_BATCH_COMMITS
                                        && group_bytes < MAX_BATCH_BYTES
                                    {
                                        match ctx.rx.try_recv() {
                                            Ok(WriterCmd::Commit {
                                                req,
                                                reservation,
                                                reply,
                                            }) => {
                                                group_bytes = group_bytes
                                                    .saturating_add(estimate_request_bytes(&req));
                                                group.push((req, reservation, reply));
                                            }
                                            Ok(other) => {
                                                pending_cmd = Some(other);
                                                break;
                                            }
                                            Err(_) => break,
                                        }
                                    }
                                }
                                other => pending_cmd = Some(other),
                            }
                        }
                    }
                }

                // Eine inzwischen gescheiterte Vornullung vergiftet vor dem nächsten Commit.
                ctx.poll_bg_prezero(false).await;

                // Falls bereits vergiftet: sofort alle Anfragen mit Rejected(Poisoned) abweisen (`D-89`).
                if ctx.is_poisoned() {
                    let cause = decode_poison_code(ctx.poisoned_code.load(Ordering::Acquire));
                    for (_, _, rep) in group {
                        send_reply(
                            rep,
                            CommitOutcome::Rejected(ContextraError::Poisoned { cause }),
                        );
                    }
                    continue;
                }

                // Prüfe Segmentrotation (Größe oder frame_counter == u32::MAX, `I-13`).
                if ctx.durability_mode != DurabilityMode::MemoryOnly
                    && (ctx.seg_offset >= ctx.max_segment_bytes
                        || u32::try_from(group.len())
                            .map_or(true, |n| ctx.frame_counter.checked_add(n).is_none()))
                {
                    drop(ctx.prepare_segment_rotation().await);
                }

                // Platz vor jeder Zustandsänderung sichern (`D-176`); die Schranke liegt
                // großzügig über der kodierten Frame-Größe.
                let bound = group_bytes
                    .saturating_mul(2)
                    .saturating_add(1024 * group.len() as u64)
                    .saturating_add(crate::wal::mfw5::MFW5_WRITE_ALIGN);
                if let Err(err) = ctx.ensure_wal_space(bound).await {
                    let cause = decode_poison_code(ctx.poisoned_code.load(Ordering::Acquire));
                    for (_, _res, rep) in group {
                        let err = match err {
                            ContextraError::ReadOnlyDegraded => ContextraError::ReadOnlyDegraded,
                            _ => ContextraError::Poisoned { cause },
                        };
                        send_reply(rep, CommitOutcome::Rejected(err));
                    }
                    continue;
                }

                // Schritt 2a: Vor dem Schreibpuffer validieren & Budget reservieren (`D-89`, `D-90`).
                let mut admitted = Vec::with_capacity(group.len());
                for (req, reservation, rep) in group {
                    match ctx.admit_request(req) {
                        Ok(batch) => admitted.push((batch, reservation, rep)),
                        Err(err) => {
                            send_reply(rep, CommitOutcome::Rejected(err));
                        }
                    }
                }
                if admitted.is_empty() {
                    continue;
                }

                // Ab hier liegen die Anfragen im Schreibpuffer: nie wieder `Rejected` (`D-89` Nr. 2).
                // Kodieren von Header und allen Frames in EINEN wiederverwendeten Puffer (`I-1`).
                let need_header =
                    ctx.durability_mode != DurabilityMode::MemoryOnly && !ctx.header_written;
                // Jeder dauerhafte Schreibvorgang beginnt auf einer neuen Seite; die Lücke ist
                // vorab genullt und wird nicht geschrieben (`B-584`).
                let write_offset = match ctx.durability_mode {
                    _ if need_header => 0,
                    DurabilityMode::Synced => ctx
                        .seg_offset
                        .next_multiple_of(crate::wal::mfw5::MFW5_WRITE_ALIGN),
                    _ => ctx.seg_offset,
                };
                let mut working_offset = if need_header {
                    crate::wal::mfw5::MFW5_HEADER_LEN as u64
                } else {
                    write_offset
                };
                let mut working_tag = ctx.prev_tag;
                let mut working_counter = ctx.frame_counter;
                let first_seq_for_hdr = admitted
                    .first()
                    .map(|(b, _, _)| b.commit_seq)
                    .unwrap_or(ctx.next_seq);

                let mut full_write = std::mem::take(&mut ctx.write_buf);
                full_write.clear();
                if need_header {
                    let hdr = Mfw5Header {
                        version: MFW5_FORMAT_VERSION,
                        flags: if ctx.wal_key.is_some() {
                            MFW5_FLAG_ENCRYPTED | MFW5_FLAG_DERIVED_WAL_KEY
                        } else {
                            0
                        },
                        first_seq: first_seq_for_hdr,
                        seg_id: ctx.seg_id,
                    };
                    full_write.extend_from_slice(&hdr.encode());
                }
                let frames_start = full_write.len();

                let mut encode_err: Option<ContextraError> = None;
                for (batch, _, _) in &admitted {
                    let (frame, next_tag) = match encode_frame(
                        batch,
                        FrameSite {
                            seg_id: ctx.seg_id,
                            offset: working_offset,
                            durable_to: ctx.durable_to,
                            prev_tag: &working_tag,
                        },
                        &ctx.boot_random,
                        working_counter,
                        ctx.wal_key.as_ref(),
                    ) {
                        Ok(res) => res,
                        Err(e) => {
                            encode_err = Some(e);
                            break;
                        }
                    };
                    working_offset = working_offset.saturating_add(frame.len() as u64);
                    working_tag = next_tag;
                    working_counter = working_counter.saturating_add(1);
                    full_write.extend_from_slice(&frame);
                }

                if let Some(err) = encode_err {
                    ctx.poison(PoisonCauseKind::WriteFailed);
                    for (_, _res, rep) in admitted {
                        send_reply(
                            rep,
                            CommitOutcome::DurabilityOutcomeUnknown {
                                reason: err.to_string().into_boxed_str(),
                            },
                        );
                    }
                    continue;
                }

                // Schritt 2b: genau ein `write` + `fsync` im `spawn_blocking` (`I-1`).
                if ctx.durability_mode != DurabilityMode::MemoryOnly
                    && full_write.len() > frames_start
                {
                    #[cfg(feature = "fault-injection")]
                    let append_fault_kind = ctx
                        .faults
                        .on_append(admitted.iter().map(|(b, _, _)| b.commit_seq.as_u64()))
                        .await;
                    #[cfg(not(feature = "fault-injection"))]
                    let append_fault_kind: Option<std::io::ErrorKind> = None;

                    #[cfg(feature = "fault-injection")]
                    let torn_write = ctx.faults.take_torn_write();
                    #[cfg(not(feature = "fault-injection"))]
                    let torn_write: Option<usize> = None;

                    #[cfg(feature = "fault-injection")]
                    ctx.faults.on_append_sync().await;

                    #[cfg(feature = "fault-injection")]
                    let injected_sync_errno = ctx.faults.take_sync_failure();
                    #[cfg(not(feature = "fault-injection"))]
                    let injected_sync_errno: Option<i32> = None;

                    // S-05: Fertige Hintergrund-Vornullung übernehmen (oder bei Bedarf abwarten),
                    // bevor `write_wal_batch` auf einen Inline-Prezero zurückfällt.
                    let write_end = write_offset
                        .saturating_add(u64::try_from(full_write.len()).unwrap_or(u64::MAX));
                    ctx.poll_bg_prezero(write_end > ctx.preallocated_len).await;

                    let seg_path = ctx.seg_path.clone();
                    let vfs = ctx.io.clone();
                    let cached_file = ctx.seg_file.take();
                    let do_sync = ctx.durability_mode == DurabilityMode::Synced;
                    let sync_start_ns = ctx.clock.monotonic_nanos();

                    type WalIo = std::result::Result<
                        (Arc<dyn contextra_ports::VfsFile>, u64),
                        (PoisonCauseKind, String),
                    >;
                    let (io_res, returned_buf): (WalIo, Option<Vec<u8>>) = if ctx.is_poisoned() {
                        (
                            Err((
                                decode_poison_code(ctx.poisoned_code.load(Ordering::Acquire)),
                                "store poisoned before WAL append".to_string(),
                            )),
                            Some(full_write),
                        )
                    } else if let Some(kind) = append_fault_kind {
                        (
                            Err((
                                PoisonCauseKind::WriteFailed,
                                format!("injected WAL append failure: {kind:?}"),
                            )),
                            Some(full_write),
                        )
                    } else {
                        let preallocated_len = ctx.preallocated_len;
                        let max_segment_bytes = ctx.max_segment_bytes;
                        let synced_prealloc = ctx.synced_prealloc;
                        tokio::task::spawn_blocking(move || {
                            let res = write_wal_batch(
                                &vfs,
                                &seg_path,
                                cached_file,
                                &full_write,
                                write_offset,
                                WalBatchWrite {
                                    do_sync,
                                    need_header,
                                    preallocated_len,
                                    synced_prealloc,
                                    max_segment_bytes,
                                    torn_write,
                                    injected_sync_errno,
                                },
                            );
                            (res, Some(full_write))
                        })
                        .await
                        .unwrap_or_else(|e| {
                            (
                                Err((
                                    PoisonCauseKind::WriteFailed,
                                    format!("WAL blocking task panicked: {e}"),
                                )),
                                None,
                            )
                        })
                    };
                    if let Some(mut buf) = returned_buf {
                        shrink_write_buf(&mut buf);
                        ctx.write_buf = buf;
                    }
                    let io_res = io_res.map(|(file, new_prealloc)| {
                        ctx.seg_file = Some(file);
                        ctx.preallocated_len = new_prealloc;
                        if do_sync {
                            ctx.synced_prealloc = new_prealloc;
                        }
                    });

                    if let Err((cause, reason)) = io_res {
                        ctx.poison(cause);
                        // Alle Anfragen im betroffenen Schreibpuffer erhalten DurabilityOutcomeUnknown (`D-89`).
                        for (_, _res, rep) in admitted {
                            send_reply(
                                rep,
                                CommitOutcome::DurabilityOutcomeUnknown {
                                    reason: reason.clone().into_boxed_str(),
                                },
                            );
                        }
                        // Alle noch im Eingangskanal liegenden Commits sofort mit Rejected(Poisoned) beantworten.
                        // Nur ein Commit wird hier abgewiesen. Jedes andere vorgemerkte Kommando
                        // bleibt stehen und läuft durch die Hauptschleife.
                        match pending_cmd.take() {
                            Some(WriterCmd::Commit { reply, .. }) => send_reply(
                                reply,
                                CommitOutcome::Rejected(ContextraError::Poisoned { cause }),
                            ),
                            other => pending_cmd = other,
                        }
                        // Ein `Shutdown` beendet den Drain und geht über die Hauptschleife,
                        // die vor der Antwort auf den Applier wartet (`B-514`).
                        while !matches!(pending_cmd, Some(WriterCmd::Shutdown { .. })) {
                            let Ok(cmd) = ctx.rx.try_recv() else {
                                break;
                            };
                            match cmd {
                                WriterCmd::Commit { reply, .. } => {
                                    send_reply(
                                        reply,
                                        CommitOutcome::Rejected(ContextraError::Poisoned { cause }),
                                    );
                                }
                                WriterCmd::FlushBarrier { reply, .. } => {
                                    send_reply(reply, Err(ContextraError::Poisoned { cause }));
                                }
                                WriterCmd::Shutdown { reply } => {
                                    pending_cmd = Some(WriterCmd::Shutdown { reply });
                                }
                                WriterCmd::SetReadOnlyDegraded { .. } => {}
                                WriterCmd::StageInfo { reply, .. } => {
                                    send_reply(reply, Err(ContextraError::Poisoned { cause }));
                                }
                                WriterCmd::RetiredSeqs { reply, .. } => {
                                    send_reply(reply, Err(ContextraError::Poisoned { cause }));
                                }
                                WriterCmd::SourceInfo { reply, .. } => {
                                    send_reply(reply, Err(ContextraError::Poisoned { cause }));
                                }
                                WriterCmd::MarkSourcePurged { reply, .. } => {
                                    send_reply(reply, Err(ContextraError::Poisoned { cause }));
                                }
                            }
                        }
                        continue;
                    }

                    if need_header {
                        ctx.header_written = true;
                    }
                    if do_sync {
                        let elapsed_us =
                            ctx.clock.monotonic_nanos().saturating_sub(sync_start_ns) / 1_000;
                        ctx.batch_policy.record_sync_us(elapsed_us);
                    }
                    ctx.io.write_stats().record_commit_payload(group_bytes);
                    ctx.seg_offset = working_offset;
                    if do_sync {
                        ctx.durable_to = working_offset;
                        ctx.confirmed_wal.advance(WalPosition {
                            seg_id: ctx.seg_id,
                            offset: working_offset,
                        });
                    }
                    ctx.prev_tag = working_tag;
                    ctx.frame_counter = working_counter;
                    ctx.maybe_spawn_bg_prezero();
                    ctx.maybe_spawn_prewarm();

                    #[cfg(feature = "fault-injection")]
                    if ctx.faults.take_drop_after_sync() {
                        // T-OUT-1: Task endet nach fsync ohne ack; receiver liefert DurabilityOutcomeUnknown.
                        drop(admitted);
                        return;
                    }
                }

                // Schritt 2c: an Applier-Task in strenger CommitSeq-Reihenfolge übergeben (`I-5`).
                for (batch, reservation, reply) in admitted {
                    let batch = Arc::new(batch);
                    if ctx
                        .apply_tx
                        .send(ApplierMsg::Batch {
                            batch,
                            reservation,
                            reply,
                        })
                        .await
                        .is_err()
                    {
                        ctx.poison(PoisonCauseKind::WriteFailed);
                    }
                }
            }
        }
    }
}

struct ApplierTaskCtx {
    state: Arc<OrderedRwLock<LsmState>>,
    time_index: Arc<parking_lot::RwLock<TimeIndex>>,
    applier: Arc<dyn CommitApplier>,
    active_generations: ActiveGenerations,
    visible_seq: Arc<AtomicU64>,
    visible_watch_tx: watch::Sender<CommitSeq>,
    poisoned_code: Arc<AtomicU8>,
    flush_trigger: Option<FlushTrigger>,
    budget: Arc<BudgetLedger>,
    persisted_time_entries: usize,
    deadline_clock: Arc<crate::compaction::deadline::DeadlineClock>,
}

async fn run_applier_task(mut rx: mpsc::Receiver<ApplierMsg>, mut ctx: ApplierTaskCtx) {
    // `SB-23`: Nur ein eigener Anwendungsfehler macht weitere Batches unanwendbar. Ein
    // späterer WAL-Fehler des Writers vergiftet zwar den Store, ändert aber nichts daran,
    // dass bereits übergebene Batches dauerhaft sind; sie werden angewendet und quittiert.
    let mut apply_broken = false;
    let mut bytes_since_flush: u64 = 0;
    while let Some(msg) = rx.recv().await {
        match msg {
            ApplierMsg::Shutdown { reply } => {
                send_reply(reply, Ok(()));
                break;
            }
            ApplierMsg::StageBarrier { info, reply } => {
                send_reply(reply, ensure_unpoisoned(&ctx.poisoned_code).map(|()| info));
            }
            ApplierMsg::FlushBarrier {
                cut_seq,
                views,
                mut catalog_rows,
                generations,
                wal_checkpoint,
                sealed_wal_path,
                reply,
            } => {
                if let Err(e) = ensure_unpoisoned(&ctx.poisoned_code) {
                    send_reply(reply, Err(e));
                    continue;
                }
                {
                    let time_index = ctx.time_index.read();
                    let entries = time_index.entries();
                    let added = entries
                        .get(ctx.persisted_time_entries..)
                        .unwrap_or_default();
                    catalog_rows.extend(crate::lsm::catalog_kv::time_index_rows(added));
                    ctx.persisted_time_entries = entries.len();
                }
                let frozen_mem = {
                    let mut guard = ctx.state.write().await;
                    if guard.memtable.size() > 0 || !catalog_rows.is_empty() {
                        let old = Arc::clone(&guard.memtable);
                        guard.immutable_memtables.push(Arc::clone(&old));
                        guard.memtable = Arc::new(MemTable::new());
                        Some(old)
                    } else {
                        None
                    }
                };
                // Die Zeilen liegen damit bis zum geglückten Flush in der eingefrorenen MemTable;
                // ein gescheiterter Flush nimmt sie beim nächsten Versuch wieder mit.
                if let Some(frozen) = &frozen_mem {
                    let before = frozen.size();
                    for row in catalog_rows {
                        let seq = row.seq.as_u64();
                        let (value, tag) = match row.value {
                            Some(value) => (Bytes::from(value), 0),
                            None => (Bytes::new(), TOMBSTONE_BIT),
                        };
                        frozen.put(Bytes::from(row.key), value, seq | tag, seq);
                    }
                    let added = frozen.size().saturating_sub(before);
                    ctx.budget
                        .add_memtable_bytes(u64::try_from(added).unwrap_or(u64::MAX));
                }
                let frozen = match views {
                    ViewFreeze::Full => ctx.applier.freeze_at(cut_seq),
                    ViewFreeze::DeltaSince(since) => ctx.applier.freeze_delta(since, cut_seq),
                };
                // `B-599`: Alle Batches bis `cut_seq` sind sichtbar; ab jetzt darf die Compaction
                // abgelöste Generationen verwerfen.
                sync_active_generations(&ctx.active_generations, generations);
                let res = frozen.map(|frozen_views| FlushBarrierSnapshot {
                    cut_seq,
                    memtable: frozen_mem,
                    frozen_views,
                    wal_checkpoint,
                    sealed_wal_path,
                });
                if res.is_ok() {
                    bytes_since_flush = 0;
                }
                send_reply(reply, res);
            }
            ApplierMsg::Batch {
                batch,
                reservation,
                reply,
            } => {
                if apply_broken {
                    send_reply(
                        reply,
                        CommitOutcome::DurabilityOutcomeUnknown {
                            reason: "applier state broken by an earlier batch".into(),
                        },
                    );
                    continue;
                }

                // Schritt 3a (`I-5`): MemTable & TimeIndex zuerst aktualisieren.
                // Verbucht wird unter dem Lese-Lock: Rotation (und damit die Freigabe durch den
                // Flush) kann erst danach folgen.
                let memtable_size = {
                    let guard = ctx.state.read().await;
                    let before = guard.memtable.size();
                    apply_batch_to_memtable(&guard.memtable, &batch);
                    guard.memtable.mark_born(ctx.deadline_clock.now_unix_ms());
                    let after = guard.memtable.size();
                    reservation.settle_to_memtable(after.saturating_sub(before) as u64);
                    after
                };
                // ST-18 / B-547: MemTable-Limit oder WAL-Bytegrenze erreicht -> Flush-Schleife wecken
                // (Signale fallen zusammen).
                bytes_since_flush = bytes_since_flush.saturating_add(batch.applied_bytes);
                if let Some(trigger) = &ctx.flush_trigger {
                    if memtable_size >= trigger.limit_bytes
                        || (trigger.max_wal_bytes > 0 && bytes_since_flush >= trigger.max_wal_bytes)
                    {
                        trigger.notify.notify_one();
                    }
                }
                if let Err(e) = ctx
                    .time_index
                    .write()
                    .record(batch.commit_unix_ms, batch.commit_seq)
                {
                    poison_once(&ctx.poisoned_code, PoisonCauseKind::ApplyInvariantViolated);
                    apply_broken = true;
                    send_reply(
                        reply,
                        CommitOutcome::DurabilityOutcomeUnknown {
                            reason: format!("TimeIndex invariant violation: {e}").into_boxed_str(),
                        },
                    );
                    continue;
                }
                // Schritt 3b (`I-5`, `D-90`): CommitApplier::apply_batch synchron aufrufen.
                if let Err(violation) = ctx.applier.apply_batch(&batch) {
                    poison_once(&ctx.poisoned_code, PoisonCauseKind::ApplyInvariantViolated);
                    apply_broken = true;
                    send_reply(
                        reply,
                        CommitOutcome::DurabilityOutcomeUnknown {
                            reason: format!(
                                "apply_batch invariant violation at seq {} op {}: {}",
                                violation.seq, violation.op_index, violation.reason
                            )
                            .into_boxed_str(),
                        },
                    );
                    continue;
                }

                // Schritt 4 (`I-5`): erst NACH vollständiger Anwendung publizieren!
                ctx.visible_seq
                    .store(batch.commit_seq.as_u64(), Ordering::Release);
                // `send_replace` publiziert auch ohne aktive Empfänger (`SPEC §6.9` Schritt 4).
                ctx.visible_watch_tx.send_replace(batch.commit_seq);
                // ST-03: `PutRecord` entsteht genau einmal je `PutChunk`, in Batch-Reihenfolge.
                let slots = batch
                    .ops
                    .iter()
                    .filter_map(|op| match op {
                        WalOp::PutRecord { slot, .. } => Some(*slot),
                        _ => None,
                    })
                    .collect();
                send_reply(
                    reply,
                    CommitOutcome::Committed(contextra_ports::CommitReceipt {
                        seq: batch.commit_seq,
                        slots,
                    }),
                );
            }
        }
    }
}

/// Wendet einen validierten [`DurableBatch`] deterministisch auf eine [`MemTable`] an.
pub(crate) fn apply_batch_to_memtable(memtable: &MemTable, batch: &DurableBatch) {
    let seq = batch.commit_seq.as_u64();
    for (op, key) in crate::record::frame_keys(&batch.ops) {
        if let Some(key) = key {
            apply_op_to_memtable(memtable, op, key, seq);
        }
    }
}

/// Wendet eine einzelne WAL-Operation bei `seq` auf die MemTable an (ohne Batch-Klon, WPS-08).
/// `key` kommt aus [`crate::record::frame_keys`].
pub(crate) fn apply_op_to_memtable(memtable: &MemTable, op: &WalOp, key: Bytes, seq: u64) {
    match op {
        WalOp::PutRecord { record_bytes, .. } => memtable.put(key, record_bytes.clone(), seq, seq),
        WalOp::PutVector { dim, values, .. } => {
            memtable.put(key, crate::record::encode_vector(*dim, values), seq, seq);
        }
        WalOp::PutSealedVector { sealed_bytes, .. } => {
            memtable.put(key, sealed_bytes.clone(), seq, seq);
        }
        WalOp::PutManifest { manifest_bytes, .. } => {
            memtable.put(key, manifest_bytes.clone(), seq, seq);
        }
        WalOp::KvPut { value, .. } => memtable.put(key, value.clone(), seq, seq),
        WalOp::KvDelete { .. } => memtable.put(key, Bytes::new(), seq | TOMBSTONE_BIT, seq),
        // `DropCollection` ändert nur den Katalog. Die Zeile `0x02` erhält ihren Grabstein mit
        // den Katalogzeilen der Flush-Barriere, zusammen mit dem Checkpoint. Ein Grabstein in
        // der MemTable käme schon mit einem Zwischen-Flush des Replays in eine SSTable, und das
        // nächste Öffnen wendete die Frames auf eine fehlende Collection an.
        WalOp::Retire { .. } | WalOp::DropCollection { .. } => {}
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use contextra_ports::{ApplyInvariantViolation, NoopCommitApplier, SystemClock};
    use std::sync::atomic::AtomicUsize;

    fn test_init(
        dir: &std::path::Path,
        applier: Arc<dyn CommitApplier>,
    ) -> (ActorInit, crate::lsm::lifetime::StoreLifetime) {
        let lock = crate::util::StoreDirLock::try_acquire(dir, DurabilityMode::Synced)
            .unwrap()
            .unwrap();
        let lifetime = crate::lsm::lifetime::StoreLifetime::new(lock);
        let state = Arc::new(OrderedRwLock::new(
            crate::lsm::lock_order::RANK_STATE_RWLOCK,
            LsmState {
                memtable: Arc::new(MemTable::new()),
                immutable_memtables: Vec::new(),
            },
        ));
        let init = ActorInit {
            reserve: Arc::new(crate::lsm::reserve::EraseReserve::new(
                crate::io_seam::StoreEnv::system().io,
                dir.to_path_buf(),
                0,
            )),
            data_dir: dir.to_path_buf(),
            durability_mode: DurabilityMode::Synced,
            max_segment_bytes: 1024 * 1024,
            key_manager: None,
            clock: Arc::new(SystemClock::new()),
            entropy: Arc::new(crate::key_source::OsKeyMaterialSource),
            applier,
            state,
            snapshots: Arc::new(SnapshotRegistry::new()),
            budget: Arc::new(BudgetLedger::new(64 * 1024 * 1024)),
            initial_seq: CommitSeq::ZERO,
            initial_time_index: TimeIndex::new(),
            persisted_time_entries: 0,
            deadline_clock: Arc::new(crate::compaction::deadline::DeadlineClock::resume(
                Arc::new(contextra_testkit::ManualClock::default()),
                0,
            )),
            confirmed_wal: Arc::default(),
            active_seg_id: 1,
            active_seg_path: dir.join("wal_000001.wal"),
            active_seg_offset: 0,
            active_header_written: false,
            initial_prev_tag: [0u8; 16],
            initial_catalog_state: CatalogState::default(),
            active_generations: ActiveGenerations::default(),
            write_deadline: std::time::Duration::from_millis(50),
            spawner: lifetime.spawner(),
            gate: Arc::new(StoreGate::new()),
            io: crate::io_seam::StoreEnv::system().io,
            sealed_since_genesis: false,
            flush_trigger: None,
            #[cfg(feature = "fault-injection")]
            faults: crate::wal::WalFaults::default(),
        };
        (init, lifetime)
    }

    #[cfg_attr(miri, ignore = "requires OS fsync")]
    #[tokio::test]
    async fn actor_pipeline_assigns_seq_and_slots_and_fcw_and_catalog() {
        let dir = tempfile::tempdir().unwrap();
        let applied_count = Arc::new(AtomicUsize::new(0));
        struct CountingApplier(Arc<AtomicUsize>);
        impl CommitApplier for CountingApplier {
            fn apply_batch(
                &self,
                _batch: &DurableBatch,
            ) -> std::result::Result<(), ApplyInvariantViolation> {
                self.0.fetch_add(1, Ordering::AcqRel);
                Ok(())
            }
            fn restore(
                &self,
                _views: &contextra_ports::FrozenViews,
            ) -> contextra_types::Result<()> {
                // Testapplier ohne Segmentstand: Restore bewusst ohne Wirkung.
                Ok(())
            }

            fn freeze_at(&self, seq: CommitSeq) -> Result<FrozenViews> {
                Ok(FrozenViews {
                    seq,
                    collections: Vec::new(),
                })
            }
        }

        let (init, _lifetime) = test_init(
            dir.path(),
            Arc::new(CountingApplier(Arc::clone(&applied_count))),
        );
        let handle = Mfw5PipelineHandle::spawn(init).unwrap();

        let t = TenantId::try_new(1).unwrap();
        let col_name = contextra_types::CollectionName::try_new("docs").unwrap();
        // D-97 (b): concurrent collection creation allocates exactly one ID.
        let (o1, o2) = tokio::join!(
            handle.submit(CommitRequest::CreateCollection {
                tenant: t,
                name: col_name.clone(),
                expected_dim: None,
                fingerprint_bytes: None,
            }),
            handle.submit(CommitRequest::CreateCollection {
                tenant: t,
                name: col_name,
                expected_dim: None,
                fingerprint_bytes: None,
            }),
        );
        assert!(matches!(o1, CommitOutcome::Committed(_)));
        assert!(matches!(o2, CommitOutcome::Committed(_)));

        // D-97 (a): first BindFingerprint wins, mismatch gets ModelMismatch!
        let c = CatalogColId(1);
        assert!(matches!(
            handle
                .submit(CommitRequest::BindFingerprint {
                    tenant: t,
                    col: c,
                    dim: 4,
                    fingerprint_bytes: Bytes::from_static(b"fp-a"),
                })
                .await,
            CommitOutcome::Committed(_)
        ));
        let conflict = handle
            .submit(CommitRequest::BindFingerprint {
                tenant: t,
                col: c,
                dim: 4,
                fingerprint_bytes: Bytes::from_static(b"fp-b"),
            })
            .await;
        assert!(
            matches!(
                conflict,
                CommitOutcome::Rejected(ContextraError::ModelMismatch(_))
            ),
            "{conflict:?}"
        );

        // PutChunk + PutManifest FCW (`I-2`, `D-83`)
        let dk = contextra_types::DocKey::try_new(b"d1".to_vec()).unwrap();
        let ok1 = handle
            .submit(CommitRequest::SubmitBatch {
                ops: vec![
                    StagedOp::PutChunk {
                        tenant: t,
                        col: c,
                        record_bytes: Bytes::from_static(b"r0"),
                        vector: Some((4, vec![1.0, 0.0, 0.0, 0.0])),
                    },
                    StagedOp::PutManifest {
                        tenant: t,
                        col: c,
                        expected_version: None,
                        doc_key: dk.clone(),
                        manifest_bytes: Bytes::from_static(b"m1"),
                    },
                ],
            })
            .await;
        assert!(matches!(ok1, CommitOutcome::Committed(_)));

        // Zweiter Writer mit veralteter `expected_version: None` -> Rejected(Conflict)
        let fcw_err = handle
            .submit(CommitRequest::SubmitBatch {
                ops: vec![StagedOp::PutManifest {
                    tenant: t,
                    col: c,
                    expected_version: None,
                    doc_key: dk,
                    manifest_bytes: Bytes::from_static(b"m2"),
                }],
            })
            .await;
        assert!(
            matches!(
                fcw_err,
                CommitOutcome::Rejected(ContextraError::Conflict(_))
            ),
            "{fcw_err:?}"
        );

        // Retire out-of-range slot -> Rejected(InvalidInput)
        let bad_retire = handle
            .submit(CommitRequest::SubmitBatch {
                ops: vec![StagedOp::Retire {
                    tenant: t,
                    col: c,
                    gen: GenerationId(0),
                    slot: ChunkSlot(999),
                }],
            })
            .await;
        assert!(
            matches!(
                bad_retire,
                CommitOutcome::Rejected(ContextraError::InvalidInput(_))
            ),
            "{bad_retire:?}"
        );

        // PutChunk wrong vector dimension against bound fingerprint (dim=4) -> Rejected(EmbeddingDimensionMismatch)
        let bad_dim = handle
            .submit(CommitRequest::SubmitBatch {
                ops: vec![StagedOp::PutChunk {
                    tenant: t,
                    col: c,
                    record_bytes: Bytes::from_static(b"r_bad"),
                    vector: Some((2, vec![1.0, 2.0])),
                }],
            })
            .await;
        assert!(
            matches!(
                bad_dim,
                CommitOutcome::Rejected(ContextraError::EmbeddingDimensionMismatch {
                    expected: 4,
                    got: 2
                })
            ),
            "{bad_dim:?}"
        );

        // DeleteManifest + re-insert must NOT reset version to 1 (ABA prevention)
        let dk2 = contextra_types::DocKey::try_new(b"d_aba".to_vec()).unwrap();
        assert!(matches!(
            handle
                .submit(CommitRequest::SubmitBatch {
                    ops: vec![StagedOp::PutManifest {
                        tenant: t,
                        col: c,
                        expected_version: None,
                        doc_key: dk2.clone(),
                        manifest_bytes: Bytes::from_static(b"v1"),
                    }],
                })
                .await,
            CommitOutcome::Committed(_)
        ));
        assert!(matches!(
            handle
                .submit(CommitRequest::SubmitBatch {
                    ops: vec![StagedOp::DeleteManifest {
                        tenant: t,
                        col: c,
                        expected_version: 1,
                        doc_key: dk2.clone(),
                    }],
                })
                .await,
            CommitOutcome::Committed(_)
        ));
        assert!(matches!(
            handle
                .submit(CommitRequest::SubmitBatch {
                    ops: vec![StagedOp::PutManifest {
                        tenant: t,
                        col: c,
                        expected_version: None,
                        doc_key: dk2.clone(),
                        manifest_bytes: Bytes::from_static(b"v2"),
                    }],
                })
                .await,
            CommitOutcome::Committed(_)
        ));
        // Now version is 2, so expected_version: Some(1) MUST fail with Conflict!
        let aba_check = handle
            .submit(CommitRequest::SubmitBatch {
                ops: vec![StagedOp::PutManifest {
                    tenant: t,
                    col: c,
                    expected_version: Some(1),
                    doc_key: dk2,
                    manifest_bytes: Bytes::from_static(b"stale"),
                }],
            })
            .await;
        assert!(
            matches!(
                aba_check,
                CommitOutcome::Rejected(ContextraError::Conflict(_))
            ),
            "{aba_check:?}"
        );

        // I-6 / T-OUT-4: Abbruch der Aufrufer-Future nach Einreihen bricht Commit nicht ab!
        let mut watch = handle.watch_visible();
        let target_before = *watch.borrow();
        let (reply_tx, reply_rx) = tokio::sync::oneshot::channel();
        let reservation = handle.budget.try_reserve_write(64, 25).unwrap();
        handle
            .tx
            .send(WriterCmd::Commit {
                reservation,
                req: CommitRequest::SubmitBatch {
                    ops: vec![StagedOp::KvPut {
                        key: Bytes::from_static(b"k_cancel"),
                        value: Bytes::from_static(b"v_cancel"),
                    }],
                },
                reply: reply_tx,
            })
            .await
            .expect("enqueue commit before caller drops handle");
        drop(reply_rx);

        tokio::time::timeout(
            std::time::Duration::from_secs(5),
            watch.wait_for(|seq| *seq > target_before),
        )
        .await
        .expect("watch must observe I-6 commit")
        .expect("watch channel open");
        assert!(
            *watch.borrow() > target_before,
            "I-6: cancelled caller future must still publish commit via watch"
        );
        assert!(applied_count.load(Ordering::Acquire) >= 4);

        handle.shutdown().await.unwrap();
    }

    #[cfg_attr(miri, ignore = "requires OS fsync")]
    #[tokio::test]
    async fn t_out_2_and_3_poison_and_budget_rejection_boundaries() {
        // Budget boundary test: batch over budget => Rejected, nothing written
        let dir = tempfile::tempdir().unwrap();
        let (mut init, _lifetime) = test_init(dir.path(), Arc::new(NoopCommitApplier));
        init.budget = Arc::new(BudgetLedger::with_write_limit(1000, 128));
        let handle = Mfw5PipelineHandle::spawn(init).unwrap();

        let over = handle
            .submit(CommitRequest::SubmitBatch {
                ops: vec![StagedOp::KvPut {
                    key: Bytes::from_static(b"big_key"),
                    value: Bytes::from(vec![b'x'; 512]),
                }],
            })
            .await;
        assert!(matches!(
            over,
            CommitOutcome::Rejected(ContextraError::InvalidInput(_))
        ));
        assert!(!dir.path().join("wal_000001.wal").exists());
        handle.shutdown().await.unwrap();
    }

    /// `B-514`: Auch der Fehlerpfad des Writers meldet `shutdown` erst nach dem Drain des Appliers.
    #[cfg(feature = "fault-injection")]
    #[cfg_attr(miri, ignore = "requires OS fsync")]
    #[tokio::test(flavor = "multi_thread", worker_threads = 4)]
    async fn shutdown_queued_during_failing_sync_waits_for_applier() {
        use std::time::Duration;
        struct GatedApplier {
            entered: parking_lot::Mutex<std::sync::mpsc::Sender<()>>,
            release: parking_lot::Mutex<std::sync::mpsc::Receiver<()>>,
        }
        impl CommitApplier for GatedApplier {
            fn apply_batch(
                &self,
                _batch: &DurableBatch,
            ) -> std::result::Result<(), ApplyInvariantViolation> {
                let _ = self.entered.lock().send(());
                let _ = self.release.lock().recv_timeout(Duration::from_secs(20));
                Ok(())
            }
            fn restore(&self, _views: &FrozenViews) -> contextra_types::Result<()> {
                Ok(())
            }
            fn freeze_at(&self, seq: CommitSeq) -> Result<FrozenViews> {
                Ok(FrozenViews {
                    seq,
                    collections: Vec::new(),
                })
            }
        }
        let put = |key: &'static [u8]| CommitRequest::SubmitBatch {
            ops: vec![StagedOp::KvPut {
                key: Bytes::from_static(key),
                value: Bytes::from_static(b"v"),
            }],
        };

        let dir = tempfile::tempdir().unwrap();
        let (entered_tx, entered_rx) = std::sync::mpsc::channel();
        let (release_tx, release_rx) = std::sync::mpsc::channel();
        let (mut init, _lifetime) = test_init(
            dir.path(),
            Arc::new(GatedApplier {
                entered: parking_lot::Mutex::new(entered_tx),
                release: parking_lot::Mutex::new(release_rx),
            }),
        );
        init.write_deadline = Duration::from_secs(30);
        let faults = init.faults.clone();
        let handle = Arc::new(Mfw5PipelineHandle::spawn(init).unwrap());

        let h = Arc::clone(&handle);
        let first = tokio::spawn(async move { h.submit(put(b"a")).await });
        tokio::task::spawn_blocking(move || entered_rx.recv_timeout(Duration::from_secs(10)))
            .await
            .unwrap()
            .unwrap();

        let latch = crate::wal::fault::Latch::new();
        let _block = faults.block_next_sync(latch.clone());
        let _fail = faults.fail_next_syncs(1, 5);
        let h = Arc::clone(&handle);
        let second = tokio::spawn(async move { h.submit(put(b"b")).await });
        latch.entered().await;

        let h = Arc::clone(&handle);
        let mut shutdown = tokio::spawn(async move { h.shutdown().await });
        tokio::time::sleep(Duration::from_millis(300)).await;
        latch.release();

        let early = tokio::time::timeout(Duration::from_millis(700), &mut shutdown).await;
        release_tx.send(()).unwrap();
        assert!(
            early.is_err(),
            "shutdown vor dem Drain des Appliers beendet"
        );
        shutdown.await.unwrap().unwrap();
        assert!(matches!(first.await.unwrap(), CommitOutcome::Committed(_)));
        assert!(matches!(
            second.await.unwrap(),
            CommitOutcome::DurabilityOutcomeUnknown { .. }
        ));
    }

    #[cfg_attr(miri, ignore = "requires OS fsync")]
    #[tokio::test]
    async fn manifest_slots_match_receipt() {
        use crate::record::{
            ChunkSlotRef, DocumentManifest, ManifestSource, StagedDocumentManifest,
        };
        use contextra_types::DocKey;
        use std::collections::BTreeSet;

        let dir = tempfile::tempdir().unwrap();
        let captured_manifests = Arc::new(parking_lot::Mutex::new(Vec::<Bytes>::new()));
        struct CaptureApplier {
            manifests: Arc<parking_lot::Mutex<Vec<Bytes>>>,
        }
        impl CommitApplier for CaptureApplier {
            fn apply_batch(
                &self,
                batch: &contextra_ports::DurableBatch,
            ) -> std::result::Result<(), contextra_ports::ApplyInvariantViolation> {
                for op in &batch.ops {
                    if let WalOp::PutManifest { manifest_bytes, .. } = op {
                        self.manifests.lock().push(manifest_bytes.clone());
                    }
                }
                Ok(())
            }
            fn restore(
                &self,
                _views: &contextra_ports::FrozenViews,
            ) -> contextra_types::Result<()> {
                // Testapplier ohne Segmentstand: Restore bewusst ohne Wirkung.
                Ok(())
            }

            fn freeze_at(&self, seq: CommitSeq) -> Result<contextra_ports::FrozenViews> {
                Ok(contextra_ports::FrozenViews {
                    seq,
                    collections: Vec::new(),
                })
            }
        }

        let (init, _lifetime) = test_init(
            dir.path(),
            Arc::new(CaptureApplier {
                manifests: Arc::clone(&captured_manifests),
            }),
        );
        let handle = Mfw5PipelineHandle::spawn(init).unwrap();

        let tenant = TenantId::SYSTEM;
        let create = handle
            .submit(CommitRequest::CreateCollection {
                tenant,
                name: contextra_types::CollectionName::try_new("docs").unwrap(),
                expected_dim: None,
                fingerprint_bytes: None,
            })
            .await;
        assert!(matches!(create, CommitOutcome::Committed(_)));
        let col = CatalogColId(1);
        let bind = handle
            .submit(CommitRequest::BindFingerprint {
                tenant,
                col,
                dim: 4,
                fingerprint_bytes: Bytes::from_static(b"fp-v1"),
            })
            .await;
        assert!(matches!(bind, CommitOutcome::Committed(_)));

        let staged = StagedDocumentManifest {
            content_hash: [0xAB; 32],
            chunk_slots: vec![ChunkSlotRef::New(0), ChunkSlotRef::New(1)],
            source: ManifestSource {
                uri: "file:///doc.md".into(),
                mime: "text/markdown".into(),
                pages: 1,
            },
            acl_labels: BTreeSet::from(["team:a".to_string()]),
            embedding_fingerprint: vec![1, 2, 3],
            ingested_at_ms: 42,
            version: 1,
        };
        let doc_key = DocKey::try_new(b"doc-1".to_vec()).unwrap();
        let outcome = handle
            .submit(CommitRequest::SubmitBatch {
                ops: vec![
                    StagedOp::PutChunk {
                        tenant,
                        col,
                        record_bytes: Bytes::from_static(b"chunk0"),
                        vector: Some((4, vec![1.0, 0.0, 0.0, 0.0])),
                    },
                    StagedOp::PutChunk {
                        tenant,
                        col,
                        record_bytes: Bytes::from_static(b"chunk1"),
                        vector: None,
                    },
                    StagedOp::PutManifest {
                        tenant,
                        col,
                        expected_version: None,
                        doc_key: doc_key.clone(),
                        manifest_bytes: Bytes::from(staged.encode().unwrap()),
                    },
                ],
            })
            .await;
        let receipt = match outcome {
            CommitOutcome::Committed(r) => r,
            other => panic!("expected Committed, got {other:?}"),
        };
        assert_eq!(receipt.slots.len(), 2);

        {
            let captured = captured_manifests.lock();
            assert_eq!(captured.len(), 1);
            let decoded = DocumentManifest::decode(&captured[0]).unwrap();
            assert_eq!(decoded.chunk_slots, receipt.slots);
            assert_eq!(decoded.chunk_count, 2);
        }

        // Negativfall: ChunkSlotRef::New(99) außerhalb des Batches => Rejected(InvalidInput)
        let bad = StagedDocumentManifest {
            content_hash: [0xCD; 32],
            chunk_slots: vec![ChunkSlotRef::New(99)],
            source: ManifestSource {
                uri: "file:///bad.md".into(),
                mime: "text/markdown".into(),
                pages: 1,
            },
            acl_labels: BTreeSet::new(),
            embedding_fingerprint: Vec::new(),
            ingested_at_ms: 43,
            version: 1,
        };
        let bad_outcome = handle
            .submit(CommitRequest::SubmitBatch {
                ops: vec![StagedOp::PutManifest {
                    tenant,
                    col,
                    expected_version: None,
                    doc_key: DocKey::try_new(b"doc-bad".to_vec()).unwrap(),
                    manifest_bytes: Bytes::from(bad.encode().unwrap()),
                }],
            })
            .await;
        assert!(matches!(
            bad_outcome,
            CommitOutcome::Rejected(ContextraError::InvalidInput(_))
        ));

        handle.shutdown().await.unwrap();
    }

    /// `SB-32`: Die Frist läuft über den `Clock`-Port; freiwerdendes Budget beendet das Warten.
    #[cfg_attr(miri, ignore = "requires OS fsync")]
    #[tokio::test]
    async fn sb32_submit_waits_for_budget_until_write_deadline() {
        let dir = tempfile::tempdir().unwrap();
        let (mut init, _lifetime) = test_init(dir.path(), Arc::new(NoopCommitApplier));
        let clock = Arc::new(contextra_testkit::ManualClock::new(1));
        let budget = Arc::new(BudgetLedger::with_write_limit(1000, 300));
        budget.add_memtable_bytes(250);
        init.clock = clock.clone();
        init.budget = Arc::clone(&budget);
        init.write_deadline = std::time::Duration::from_secs(2);
        let handle = Mfw5PipelineHandle::spawn(init).unwrap();
        let submit = |h: Mfw5PipelineHandle| {
            tokio::spawn(async move {
                h.submit(CommitRequest::SubmitBatch {
                    ops: vec![StagedOp::KvPut {
                        key: Bytes::from_static(b"k"),
                        value: Bytes::from_static(b"v"),
                    }],
                })
                .await
            })
        };
        let pause = || tokio::time::sleep(std::time::Duration::from_millis(50));

        let waiting = submit(handle.clone());
        pause().await;
        assert!(!waiting.is_finished(), "Commit muss warten");
        clock.advance(std::time::Duration::from_secs(3));
        let out = waiting.await.unwrap();
        assert!(
            matches!(
                out,
                CommitOutcome::Rejected(ContextraError::Overloaded { .. })
            ),
            "{out:?}"
        );

        let waiting = submit(handle.clone());
        pause().await;
        budget.release_memtable_bytes(250);
        let out = waiting.await.unwrap();
        assert!(matches!(out, CommitOutcome::Committed(_)), "{out:?}");
        handle.shutdown().await.unwrap();
    }

    #[cfg_attr(miri, ignore = "requires OS fsync")]
    #[tokio::test]
    async fn retire_with_stale_generation_is_rejected() {
        let dir = tempfile::tempdir().unwrap();
        let (init, _lifetime) = test_init(dir.path(), Arc::new(contextra_ports::NoopCommitApplier));
        let handle = Mfw5PipelineHandle::spawn(init).unwrap();
        let t = TenantId::SYSTEM;

        // 1. Collection anlegen und Chunk in Generation 0 schreiben.
        let r_col = handle
            .submit(CommitRequest::CreateCollection {
                tenant: t,
                name: contextra_types::CollectionName::try_new("gen_test").unwrap(),
                expected_dim: None,
                fingerprint_bytes: None,
            })
            .await;
        assert!(matches!(r_col, CommitOutcome::Committed(_)), "{r_col:?}");
        let c = CatalogColId(1);

        let r_put = handle
            .submit(CommitRequest::SubmitBatch {
                ops: vec![StagedOp::PutChunk {
                    tenant: t,
                    col: c,
                    record_bytes: Bytes::from_static(b"rec_g0"),
                    vector: None,
                }],
            })
            .await;
        let put_seq = match r_put {
            CommitOutcome::Committed(rec) => rec.seq,
            other => panic!("unexpected put outcome: {other:?}"),
        };

        // 2. Cutover in Generation 1 (mit 1 übernommenem Slot).
        let r_cut = handle
            .submit(CommitRequest::CompactCutover {
                tenant: t,
                col: c,
                new_gen: GenerationId(1),
                new_next_slot: 1,
                rewritten_manifests: Vec::new(),
                expected_mutation: put_seq,
            })
            .await;
        assert!(matches!(r_cut, CommitOutcome::Committed(_)), "{r_cut:?}");

        // 3. Retire mit veralteter Generation 0 muss abgewiesen werden.
        let stale = handle
            .submit(CommitRequest::SubmitBatch {
                ops: vec![StagedOp::Retire {
                    tenant: t,
                    col: c,
                    gen: GenerationId(0),
                    slot: ChunkSlot(0),
                }],
            })
            .await;
        assert!(
            matches!(
                stale,
                CommitOutcome::Rejected(ContextraError::InvalidInput(_))
            ),
            "stale generation retire must be rejected, got {stale:?}"
        );

        // 4. Retire mit aktueller Generation 1 auf gültigen Slot gelingt.
        let fresh = handle
            .submit(CommitRequest::SubmitBatch {
                ops: vec![StagedOp::Retire {
                    tenant: t,
                    col: c,
                    gen: GenerationId(1),
                    slot: ChunkSlot(0),
                }],
            })
            .await;
        assert!(matches!(fresh, CommitOutcome::Committed(_)), "{fresh:?}");

        handle.shutdown().await.unwrap();
    }

    #[test]
    fn s05_adaptive_batch_policy_zero_for_p0_and_single_writer() {
        let mut policy =
            AdaptiveBatchPolicy::for_profile(contextra_types::DeploymentProfile::Standard);
        policy.record_sync_us(2_000);
        // Einzelschreiber und P0 bekommen strikt 0 µs Wartezeit (D-208 §4.5).
        assert_eq!(policy.delay_us(1, false), 0);
        assert_eq!(policy.delay_us(4, true), 0);
        // Ab min_siblings = 2 greift die EWMA-gedeckelte Wartezeit (<= 300 µs).
        let delay = policy.delay_us(2, false);
        assert!(delay > 0 && delay <= 300, "unexpected delay: {delay}");

        let mut micro = AdaptiveBatchPolicy::for_profile(contextra_types::DeploymentProfile::Micro);
        micro.record_sync_us(8_000);
        assert_eq!(micro.delay_us(1, false), 0);
        assert_eq!(micro.delay_us(8, true), 0);
        let micro_delay = micro.delay_us(3, false);
        assert!(
            micro_delay > 300 && micro_delay <= 1_500,
            "unexpected micro delay: {micro_delay}"
        );
    }

    #[cfg_attr(miri, ignore = "requires OS fsync")]
    #[tokio::test]
    async fn s05_bg_prezero_and_wa_stats_steady_state() {
        let dir = tempfile::TempDir::new().unwrap();
        let cfg = crate::lsm::LsmConfig {
            path: dir.path().to_path_buf(),
            ..crate::lsm::LsmConfig::default()
        };
        let store = crate::lsm::LsmStorage::open(cfg).await.unwrap();

        // Schreibe > 2,2 MiB Nutzlast in 64-KiB-Commits (überschreitet zweimal die 1-MiB-Grenze).
        let payload = bytes::Bytes::from(vec![0x5Au8; 64 * 1024]);
        let mut steady_inline_before = 0u64;
        for i in 0..38u32 {
            let outcome = store
                .submit_commit(CommitRequest::SubmitBatch {
                    ops: vec![StagedOp::KvPut {
                        key: bytes::Bytes::from(format!("wa-k-{i:04}")),
                        value: payload.clone(),
                    }],
                })
                .await;
            assert!(
                matches!(outcome, CommitOutcome::Committed(_)),
                "{outcome:?}"
            );
            if i == 1 {
                // Nach der initialen 1-MiB-Segmentanlage muss der Dauerbetrieb ohne Inline-Prezero laufen.
                steady_inline_before = store.io_write_stats().wal_inline_prezero_total;
            }
            // Kurzer Yield, damit der Hintergrund-Prezero-Task bei 50 % Füllung fertig wird.
            tokio::time::sleep(std::time::Duration::from_millis(2)).await;
        }

        let stats = store.io_write_stats();
        assert_eq!(
            stats.wal_inline_prezero_total, steady_inline_before,
            "S-05: Dauerbetrieb darf keinen Inline-Prezero auf dem Commit-Pfad auslösen (vorher={steady_inline_before}, nachher={})",
            stats.wal_inline_prezero_total
        );
        assert!(stats.wal_bytes > 2 * 1024 * 1024);
        assert!(stats.commit_payload_bytes > 2 * 1024 * 1024);
        assert!(stats.sync_data_total > 0);
        assert!(stats.write_amplification() > 0.0);

        store.close().await.unwrap();
    }

    #[test]
    fn b548_write_buf_shrinks_after_large_commit() {
        let mut buf = Vec::with_capacity(2 * 1024 * 1024);
        buf.extend_from_slice(&[0xABu8; 1024]);
        buf.clear();
        shrink_write_buf(&mut buf);
        assert!(
            buf.capacity() <= WAL_WRITE_BUF_SHRINK_CAP,
            "write_buf capacity {} überschreitet {WAL_WRITE_BUF_SHRINK_CAP}",
            buf.capacity()
        );
    }

    #[test]
    fn b548_bg_prezero_calls_advise_dontneed() {
        struct CountingFile {
            sync_all_calls: AtomicU64,
            sync_data_calls: AtomicU64,
            advise_ranges: parking_lot::Mutex<Vec<(u64, u64)>>,
        }
        impl contextra_ports::VfsFile for CountingFile {
            fn read_at(&self, _buf: &mut [u8], _offset: u64) -> std::io::Result<usize> {
                Ok(0)
            }
            fn write_at(&self, buf: &[u8], _offset: u64) -> std::io::Result<usize> {
                Ok(buf.len())
            }
            fn set_len(&self, _len: u64) -> std::io::Result<()> {
                Ok(())
            }
            fn len(&self) -> std::io::Result<u64> {
                Ok(0)
            }
            fn sync_data(&self) -> std::io::Result<()> {
                self.sync_data_calls.fetch_add(1, Ordering::Relaxed);
                Ok(())
            }
            fn sync_all(&self) -> std::io::Result<()> {
                self.sync_all_calls.fetch_add(1, Ordering::Relaxed);
                Ok(())
            }
            fn advise_dontneed(&self, offset: u64, len: u64) -> std::io::Result<()> {
                self.advise_ranges.lock().push((offset, len));
                Ok(())
            }
        }

        let f = CountingFile {
            sync_all_calls: AtomicU64::new(0),
            sync_data_calls: AtomicU64::new(0),
            advise_ranges: parking_lot::Mutex::new(Vec::new()),
        };
        prezero_sync_and_advise(&f, 4096, 8192).unwrap();
        assert_eq!(f.sync_all_calls.load(Ordering::Relaxed), 1);
        assert_eq!(f.sync_data_calls.load(Ordering::Relaxed), 0);
        assert_eq!(*f.advise_ranges.lock(), vec![(4096, 4096)]);
    }
}
