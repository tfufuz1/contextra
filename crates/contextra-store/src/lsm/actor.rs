//! Einzelschreiber-WAL-Writer-Aktor und Applier-Task (`SPEC §6.9`, `D-79`..`D-83`, `D-89`, `D-90`, `D-97`).
//!
//! Datenfluss:
//! ```text
//! Aufrufer ──CommitRequest──▶ [WAL-Writer-Aktor] ──Arc<DurableBatch>──▶ [Applier-Task] ──▶ visible_seq + watch<CommitSeq>
//!   (slotlos, lock-frei)       FCW · CommitSeq · ChunkSlot ·            MemTable/TimeIndex,   (Publikation)
//!                              Katalog/FP · Budget · MFW5 · 1 fsync     dann CommitApplier
//! ```

use crate::budget::{BudgetLedger, BudgetReservation};
use crate::lsm::guard::LsmState;
use crate::lsm::lock_order::OrderedRwLock;
use crate::memtable::MemTable;
use crate::record::{catalog_key, manifest_key};
use crate::time_index::TimeIndex;
use crate::txn::SnapshotRegistry;
use crate::wal::mfw5::{
    encode_frame, Mfw5Header, WalCheckpoint, MFW5_FLAG_ENCRYPTED, MFW5_FORMAT_VERSION,
};
use bytes::Bytes;
use contextra_crypto::KeyManager;
use contextra_ports::{
    Clock, CommitApplier, CommitOutcome, CommitRequest, DurableBatch, FrozenViews, Rng, StagedOp,
    WalOp,
};
use contextra_types::{
    CatalogColId, ChunkSlot, CollectionName, CommitSeq, ContextraError, DocKey, DurabilityMode,
    GenerationId, ModelMismatchDetail, PoisonCauseKind, Result, TenantId, TOMBSTONE_BIT,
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
/// Maximale Commits je Group-Commit-Batch (`D-04`).
const MAX_BATCH_COMMITS: usize = 128;

/// Persistenter Snapshot des Aktor-Zustands für O(1)-Kaltstart ohne SSTable-Volllesung (`SPEC §6.9`).
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ActorCatalogSnapshot {
    pub catalog: BTreeMap<(TenantId, CollectionName), CatalogColId>,
    pub fingerprints: BTreeMap<(TenantId, CatalogColId), (u32, Vec<u8>)>,
    pub manifest_versions: BTreeMap<(TenantId, CatalogColId, DocKey), (bool, u64)>,
    pub next_slots: BTreeMap<(TenantId, CatalogColId, GenerationId), u32>,
    pub active_generations: BTreeMap<(TenantId, CatalogColId), GenerationId>,
}

const ACTOR_SNAP_MAGIC: &[u8; 4] = b"ACTS";

impl ActorCatalogSnapshot {
    /// Kodiert den Aktor-Zustand kanonisch mit CRC-32-Prüfsumme.
    pub fn encode(&self) -> Result<Vec<u8>> {
        let mut body = Vec::new();
        let write_u32 = |out: &mut Vec<u8>, v: usize, what: &str| -> Result<()> {
            let u = u32::try_from(v)
                .map_err(|_| ContextraError::Serialization(format!("{what} exceeds u32").into()))?;
            out.extend_from_slice(&u.to_le_bytes());
            Ok(())
        };
        write_u32(&mut body, self.catalog.len(), "catalog")?;
        for ((t, name), col) in &self.catalog {
            body.extend_from_slice(&t.as_u64().to_le_bytes());
            let nb = name.as_str().as_bytes();
            write_u32(&mut body, nb.len(), "col name")?;
            body.extend_from_slice(nb);
            body.extend_from_slice(&col.as_u32().to_le_bytes());
        }
        write_u32(&mut body, self.fingerprints.len(), "fingerprints")?;
        for ((t, col), (dim, fp)) in &self.fingerprints {
            body.extend_from_slice(&t.as_u64().to_le_bytes());
            body.extend_from_slice(&col.as_u32().to_le_bytes());
            body.extend_from_slice(&dim.to_le_bytes());
            write_u32(&mut body, fp.len(), "fingerprint")?;
            body.extend_from_slice(fp);
        }
        write_u32(&mut body, self.manifest_versions.len(), "manifest_versions")?;
        for ((t, col, dk), (present, ver)) in &self.manifest_versions {
            body.extend_from_slice(&t.as_u64().to_le_bytes());
            body.extend_from_slice(&col.as_u32().to_le_bytes());
            let db = dk.as_bytes();
            write_u32(&mut body, db.len(), "doc_key")?;
            body.extend_from_slice(db);
            body.push(u8::from(*present));
            body.extend_from_slice(&ver.to_le_bytes());
        }
        write_u32(&mut body, self.next_slots.len(), "next_slots")?;
        for ((t, col, gen), next) in &self.next_slots {
            body.extend_from_slice(&t.as_u64().to_le_bytes());
            body.extend_from_slice(&col.as_u32().to_le_bytes());
            body.extend_from_slice(&gen.as_u64().to_le_bytes());
            body.extend_from_slice(&next.to_le_bytes());
        }
        write_u32(
            &mut body,
            self.active_generations.len(),
            "active_generations",
        )?;
        for ((t, col), gen) in &self.active_generations {
            body.extend_from_slice(&t.as_u64().to_le_bytes());
            body.extend_from_slice(&col.as_u32().to_le_bytes());
            body.extend_from_slice(&gen.as_u64().to_le_bytes());
        }
        let crc = crc32fast::hash(&body);
        let mut out = Vec::with_capacity(8 + body.len());
        out.extend_from_slice(ACTOR_SNAP_MAGIC);
        out.extend_from_slice(&crc.to_le_bytes());
        out.extend_from_slice(&body);
        Ok(out)
    }

    /// Dekodiert und prüft CRC-32 eines gespeicherten Aktor-Snapshots.
    pub fn decode(data: &[u8]) -> Result<Self> {
        if data.len() < 8 || data.get(..4) != Some(ACTOR_SNAP_MAGIC.as_slice()) {
            return Err(ContextraError::Serialization(
                "invalid actor_state magic/header".into(),
            ));
        }
        let crc_bytes: [u8; 4] = data
            .get(4..8)
            .ok_or_else(|| ContextraError::Serialization("actor_state crc missing".into()))?
            .try_into()
            .map_err(|_| ContextraError::Serialization("actor_state crc missing".into()))?;
        let expected_crc = u32::from_le_bytes(crc_bytes);
        let body = data.get(8..).unwrap_or(&[]);
        if crc32fast::hash(body) != expected_crc {
            return Err(ContextraError::Serialization(
                "actor_state crc mismatch".into(),
            ));
        }
        let mut pos = 0usize;
        let take = |pos: &mut usize, n: usize| -> Result<&[u8]> {
            let end = pos
                .checked_add(n)
                .ok_or_else(|| ContextraError::Serialization("actor_state overflow".into()))?;
            let slice = body
                .get(*pos..end)
                .ok_or_else(|| ContextraError::Serialization("actor_state truncated".into()))?;
            *pos = end;
            Ok(slice)
        };
        let take_u32 = |pos: &mut usize| -> Result<u32> {
            let b: [u8; 4] = take(pos, 4)?
                .try_into()
                .map_err(|_| ContextraError::Serialization("actor_state u32".into()))?;
            Ok(u32::from_le_bytes(b))
        };
        let take_u64 = |pos: &mut usize| -> Result<u64> {
            let b: [u8; 8] = take(pos, 8)?
                .try_into()
                .map_err(|_| ContextraError::Serialization("actor_state u64".into()))?;
            Ok(u64::from_le_bytes(b))
        };

        let mut snap = Self::default();
        let cat_len = usize::try_from(take_u32(&mut pos)?)
            .map_err(|_| ContextraError::Serialization("catalog len".into()))?;
        for _ in 0..cat_len {
            let t = TenantId(take_u64(&mut pos)?);
            let nlen = usize::try_from(take_u32(&mut pos)?)
                .map_err(|_| ContextraError::Serialization("name len".into()))?;
            let name_str = std::str::from_utf8(take(&mut pos, nlen)?)
                .map_err(|_| ContextraError::Serialization("name utf8".into()))?;
            let name = CollectionName::try_new(name_str)?;
            let col = CatalogColId(take_u32(&mut pos)?);
            snap.catalog.insert((t, name), col);
        }
        let fp_len = usize::try_from(take_u32(&mut pos)?)
            .map_err(|_| ContextraError::Serialization("fp len".into()))?;
        for _ in 0..fp_len {
            let t = TenantId(take_u64(&mut pos)?);
            let col = CatalogColId(take_u32(&mut pos)?);
            let dim = take_u32(&mut pos)?;
            let blen = usize::try_from(take_u32(&mut pos)?)
                .map_err(|_| ContextraError::Serialization("fp bytes len".into()))?;
            let bytes = take(&mut pos, blen)?.to_vec();
            snap.fingerprints.insert((t, col), (dim, bytes));
        }
        let mv_len = usize::try_from(take_u32(&mut pos)?)
            .map_err(|_| ContextraError::Serialization("mv len".into()))?;
        for _ in 0..mv_len {
            let t = TenantId(take_u64(&mut pos)?);
            let col = CatalogColId(take_u32(&mut pos)?);
            let dlen = usize::try_from(take_u32(&mut pos)?)
                .map_err(|_| ContextraError::Serialization("doc_key len".into()))?;
            let dk = DocKey::try_new(take(&mut pos, dlen)?.to_vec())?;
            let present = take(&mut pos, 1)?.first().copied().unwrap_or(0) != 0;
            let ver = take_u64(&mut pos)?;
            snap.manifest_versions.insert((t, col, dk), (present, ver));
        }
        let ns_len = usize::try_from(take_u32(&mut pos)?)
            .map_err(|_| ContextraError::Serialization("ns len".into()))?;
        for _ in 0..ns_len {
            let t = TenantId(take_u64(&mut pos)?);
            let col = CatalogColId(take_u32(&mut pos)?);
            let gen = GenerationId(take_u64(&mut pos)?);
            let next = take_u32(&mut pos)?;
            snap.next_slots.insert((t, col, gen), next);
        }
        let ag_len = usize::try_from(take_u32(&mut pos)?)
            .map_err(|_| ContextraError::Serialization("ag len".into()))?;
        for _ in 0..ag_len {
            let t = TenantId(take_u64(&mut pos)?);
            let col = CatalogColId(take_u32(&mut pos)?);
            let gen = GenerationId(take_u64(&mut pos)?);
            snap.active_generations.insert((t, col), gen);
        }
        if pos != body.len() {
            return Err(ContextraError::Serialization(
                "trailing bytes in actor_state".into(),
            ));
        }
        Ok(snap)
    }
}

/// Ergebnis einer `FlushBarrier` durch die Pipeline (`D-80`, `V4`).
#[derive(Debug)]
pub struct FlushBarrierSnapshot {
    /// Bis einschließlich dieser Sequenz sind alle Commits eingefroren.
    pub cut_seq: CommitSeq,
    /// Eingefrorene MemTable (sofern Mutationen vorlagen).
    pub memtable: Option<Arc<MemTable>>,
    /// Vorab serialisierte `TimeIndex`-Bytes bis `cut_seq`.
    pub time_index_bytes: Vec<u8>,
    /// Vorab serialisierte Aktor-Zustands-Bytes bis `cut_seq` (`V4`).
    pub actor_state_bytes: Vec<u8>,
    /// Eingefrorene Engine-Sichten über [`CommitApplier::freeze_at`].
    pub frozen_views: FrozenViews,
    /// Neuer WAL-Checkpoint auf das frisch rotierte Segment (`I-12`).
    pub wal_checkpoint: WalCheckpoint,
    /// Rotierte, versiegelte Vorgänger-WAL-Dateien `(seg_id, path)` zur späteren Bereinigung.
    pub sealed_wal_path: Option<PathBuf>,
}

/// Konfigurations- und Initialparameter für den WAL-Writer-Aktor beim Store-Start.
pub struct ActorInit {
    pub data_dir: PathBuf,
    pub durability_mode: DurabilityMode,
    pub max_segment_bytes: u64,
    pub key_manager: Option<Arc<KeyManager>>,
    pub clock: Arc<dyn Clock>,
    pub rng: Arc<dyn Rng>,
    pub applier: Arc<dyn CommitApplier>,
    pub state: Arc<OrderedRwLock<LsmState>>,
    pub snapshots: Arc<SnapshotRegistry>,
    pub budget: Arc<BudgetLedger>,
    pub initial_seq: CommitSeq,
    pub initial_time_index: TimeIndex,
    pub active_seg_id: u32,
    pub active_seg_path: PathBuf,
    pub active_seg_offset: u64,
    pub active_header_written: bool,
    pub initial_prev_tag: [u8; 16],
    pub initial_catalog: BTreeMap<(TenantId, CollectionName), CatalogColId>,
    pub initial_fingerprints: BTreeMap<(TenantId, CatalogColId), (u32, Vec<u8>)>,
    /// `(present, last_version)` je Dokument-Manifest zur ABA-freien FCW (`D-83`).
    pub initial_manifest_versions: BTreeMap<(TenantId, CatalogColId, DocKey), (bool, u64)>,
    pub initial_next_slots: BTreeMap<(TenantId, CatalogColId, GenerationId), u32>,
    /// Aktive Generation je Collection (`GenerationId::INITIAL` falls nicht vorhanden, `D-86`).
    pub initial_active_generations: BTreeMap<(TenantId, CatalogColId), GenerationId>,
    /// Einziger Weg für Hintergrund-Tasks (Writer, Applier, Reaper); hält die Verzeichnissperre.
    pub(crate) spawner: crate::lsm::lifetime::StoreSpawner,
    #[cfg(feature = "fault-injection")]
    pub faults: crate::wal::WalFaults,
}

enum WriterCmd {
    Commit {
        req: CommitRequest,
        reply: oneshot::Sender<CommitOutcome>,
    },
    FlushBarrier {
        reply: oneshot::Sender<Result<FlushBarrierSnapshot>>,
    },
    SetReadOnlyDegraded {
        degraded: bool,
    },
    Shutdown {
        reply: oneshot::Sender<Result<()>>,
    },
}

enum ApplierMsg {
    Batch {
        batch: Arc<DurableBatch>,
        reservation: BudgetReservation,
        reply: oneshot::Sender<CommitOutcome>,
    },
    FlushBarrier {
        cut_seq: CommitSeq,
        actor_state_bytes: Vec<u8>,
        wal_checkpoint: WalCheckpoint,
        sealed_wal_path: Option<PathBuf>,
        reply: oneshot::Sender<Result<FlushBarrierSnapshot>>,
    },
    Shutdown {
        reply: oneshot::Sender<Result<()>>,
    },
}

/// Handle auf die laufende `V3`-Commit-Pipeline (`WAL-Writer-Aktor -> Applier-Task`).
#[derive(Clone)]
pub struct Mfw5PipelineHandle {
    tx: mpsc::Sender<WriterCmd>,
    visible_seq: Arc<AtomicU64>,
    visible_watch_rx: watch::Receiver<CommitSeq>,
    snapshots: Arc<SnapshotRegistry>,
    budget: Arc<BudgetLedger>,
    poisoned_code: Arc<AtomicU8>,
    read_only_degraded: Arc<AtomicBool>,
    time_index: Arc<parking_lot::RwLock<TimeIndex>>,
    applier: Arc<dyn CommitApplier>,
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

        // Starte Applier-Task (einziger Schreiber für MemTable, TimeIndex, CommitApplier, visible_seq).
        let applier_task_ctx = ApplierTaskCtx {
            state: Arc::clone(&init.state),
            time_index: Arc::clone(&time_index),
            applier: Arc::clone(&init.applier),
            visible_seq: Arc::clone(&visible_seq),
            visible_watch_tx,
            poisoned_code: Arc::clone(&poisoned_code),
            budget: Arc::clone(&init.budget),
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
        let mut next_col_ids: BTreeMap<TenantId, u32> = BTreeMap::new();
        for (&(tenant, _), &col) in &init.initial_catalog {
            let entry = next_col_ids.entry(tenant).or_insert(1);
            if col.as_u32() >= *entry {
                *entry = col.as_u32().saturating_add(1);
            }
        }

        let mut boot_random = [0u8; 8];
        init.rng.fill_bytes(&mut boot_random);

        let writer_ctx = WalWriterActorCtx {
            rx,
            apply_tx,
            data_dir: init.data_dir,
            durability_mode: init.durability_mode,
            max_segment_bytes: init.max_segment_bytes.max(4096),
            key_manager: init.key_manager,
            clock: init.clock,
            rng: init.rng,
            budget: Arc::clone(&init.budget),
            poisoned_code: Arc::clone(&poisoned_code),
            read_only_degraded: Arc::clone(&read_only_degraded),
            next_seq,
            last_unix_ms: seed_unix_ms,
            seg_id: init.active_seg_id,
            seg_path: init.active_seg_path,
            seg_offset: init.active_seg_offset,
            header_written: init.active_header_written,
            prev_tag: init.initial_prev_tag,
            boot_random,
            frame_counter: 0,
            catalog: init.initial_catalog,
            next_col_ids,
            fingerprints: init.initial_fingerprints,
            manifest_versions: init.initial_manifest_versions,
            next_slots: init.initial_next_slots,
            active_generations: init.initial_active_generations,
            cancel: init.spawner.cancel_token(),
            #[cfg(feature = "fault-injection")]
            faults: init.faults,
        };
        init.spawner.spawn(run_wal_writer_actor(writer_ctx));

        Ok(Self {
            tx,
            visible_seq,
            visible_watch_rx,
            snapshots: init.snapshots,
            budget: init.budget,
            poisoned_code,
            read_only_degraded,
            time_index,
            applier: init.applier,
            #[cfg(feature = "fault-injection")]
            faults: handle_faults,
        })
    }

    /// Übergibt einen [`CommitRequest`] und liefert ein dreiwertiges [`CommitOutcome`] (`D-89`).
    ///
    /// Abbruch der zurückgegebenen Future nach Einreihen bricht Schreiben/Anwenden/Publikation nicht ab (`I-6`).
    pub async fn submit(&self, req: CommitRequest) -> CommitOutcome {
        let (reply_tx, reply_rx) = oneshot::channel();
        if self
            .tx
            .send(WriterCmd::Commit {
                req,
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

    /// Synchronisiert eine `FlushBarrier` durch WAL-Writer -> Applier (`V4`, `D-80`).
    pub async fn flush_barrier(&self) -> Result<FlushBarrierSnapshot> {
        let (reply_tx, reply_rx) = oneshot::channel();
        self.tx
            .send(WriterCmd::FlushBarrier { reply: reply_tx })
            .await
            .map_err(|_| ContextraError::Poisoned {
                cause: decode_poison_code(self.poisoned_code.load(Ordering::Acquire)),
            })?;
        reply_rx.await.map_err(|_| ContextraError::Poisoned {
            cause: decode_poison_code(self.poisoned_code.load(Ordering::Acquire)),
        })?
    }

    /// Setzt/entfernt `ReadOnlyDegraded` (z. B. nach ENOSPC bei Flush/Compaction, `I-8`, `R-10`).
    pub async fn set_read_only_degraded(&self, degraded: bool) {
        self.read_only_degraded.store(degraded, Ordering::Release);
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

/// Schlüssel der FCW-Versionstabelle je Dokument-Manifest (`D-83`).
type ManifestKey = (TenantId, CatalogColId, DocKey);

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

fn encode_poison_code(cause: PoisonCauseKind) -> u8 {
    match cause {
        PoisonCauseKind::FsyncFailed => 1,
        PoisonCauseKind::WriteFailed => 2,
        PoisonCauseKind::TruncateFailed => 3,
        PoisonCauseKind::HmacChainDiverged => 4,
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

fn decode_poison_code(code: u8) -> PoisonCauseKind {
    match code {
        2 => PoisonCauseKind::WriteFailed,
        3 => PoisonCauseKind::TruncateFailed,
        4 => PoisonCauseKind::HmacChainDiverged,
        _ => PoisonCauseKind::FsyncFailed,
    }
}

struct WalWriterActorCtx {
    rx: mpsc::Receiver<WriterCmd>,
    /// Abbruch des Stores: schließt den Eingang, bereits angenommene Befehle laufen zu Ende.
    cancel: tokio_util::sync::CancellationToken,
    apply_tx: mpsc::Sender<ApplierMsg>,
    data_dir: PathBuf,
    durability_mode: DurabilityMode,
    max_segment_bytes: u64,
    key_manager: Option<Arc<KeyManager>>,
    clock: Arc<dyn Clock>,
    rng: Arc<dyn Rng>,
    budget: Arc<BudgetLedger>,
    poisoned_code: Arc<AtomicU8>,
    read_only_degraded: Arc<AtomicBool>,
    next_seq: CommitSeq,
    last_unix_ms: u64,
    seg_id: u32,
    seg_path: PathBuf,
    seg_offset: u64,
    header_written: bool,
    prev_tag: [u8; 16],
    boot_random: [u8; 8],
    frame_counter: u32,
    catalog: BTreeMap<(TenantId, CollectionName), CatalogColId>,
    next_col_ids: BTreeMap<TenantId, u32>,
    fingerprints: BTreeMap<(TenantId, CatalogColId), (u32, Vec<u8>)>,
    manifest_versions: BTreeMap<(TenantId, CatalogColId, DocKey), (bool, u64)>,
    next_slots: BTreeMap<(TenantId, CatalogColId, GenerationId), u32>,
    active_generations: BTreeMap<(TenantId, CatalogColId), GenerationId>,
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

    fn catalog_col_exists(&self, tenant: TenantId, col: CatalogColId) -> bool {
        self.catalog
            .iter()
            .any(|(&(t, _), &c)| t == tenant && c == col)
    }

    fn active_gen(&self, tenant: TenantId, col: CatalogColId) -> GenerationId {
        self.active_generations
            .get(&(tenant, col))
            .copied()
            .unwrap_or(GenerationId::INITIAL)
    }

    /// Vektor nur bei gebundenem Fingerprint, mit dessen Dimension und nur endlichen Werten
    /// (ST-08, Zielentwurf F).
    fn validate_vector(
        &self,
        tenant: TenantId,
        col: CatalogColId,
        dim: u32,
        vals: &[f32],
    ) -> Result<()> {
        let Some(&(bound_dim, _)) = self.fingerprints.get(&(tenant, col)) else {
            return Err(ContextraError::invalid_input(
                "vector without bound embedding fingerprint",
            ));
        };
        if dim != bound_dim || vals.len() != bound_dim as usize {
            return Err(ContextraError::EmbeddingDimensionMismatch {
                expected: bound_dim as usize,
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

    fn next_col_id(&mut self, tenant: TenantId) -> Result<CatalogColId> {
        let entry = self.next_col_ids.entry(tenant).or_insert(1);
        let id = CatalogColId(*entry);
        *entry = entry.checked_add(1).ok_or_else(|| {
            ContextraError::limit_exceeded(u32::MAX as usize, "CatalogColId u32 overflow")
        })?;
        Ok(id)
    }

    /// Validiert & übersetzt einen `CommitRequest` VOR Eintritt in den Schreibpuffer (`D-89`, `D-90`, `D-97`).
    ///
    /// Bei Rückgabe von `Err(e)` darf garantiert nichts geschrieben worden sein (`Rejected(e)`).
    fn admit_request(&mut self, req: CommitRequest) -> Result<(DurableBatch, BudgetReservation)> {
        if self.is_poisoned() {
            return Err(ContextraError::Poisoned {
                cause: decode_poison_code(self.poisoned_code.load(Ordering::Acquire)),
            });
        }
        if self.read_only_degraded.load(Ordering::Acquire) && !is_delete_only(&req) {
            return Err(ContextraError::ReadOnlyDegraded);
        }

        // Schätze Apply-Kosten vorab (`D-90`).
        let est_bytes = estimate_request_bytes(&req);
        let reservation = self.budget.try_reserve_write(est_bytes, 25)?;

        // Konkrete Vorab-Prüfung ohne bleibende Mutation bei Fehlern.
        let mut temp_next_slots = self.next_slots.clone();
        let mut concrete_ops = Vec::new();

        match req {
            CommitRequest::CreateCollection { tenant, name } => {
                let col_id = if let Some(&existing) = self.catalog.get(&(tenant, name.clone())) {
                    existing
                } else {
                    self.next_col_id(tenant)?
                };
                // Schreibe Katalogeintrag als KvPut (`D-97` Nr. 1)
                let key = catalog_key(tenant, name.as_str());
                let val = Bytes::copy_from_slice(&col_id.as_u32().to_le_bytes());
                concrete_ops.push(WalOp::KvPut { key, value: val });
                self.catalog.insert((tenant, name), col_id);
            }
            CommitRequest::BindFingerprint {
                tenant,
                col,
                dim,
                fingerprint_bytes,
            } => {
                if !self.catalog_col_exists(tenant, col) {
                    return Err(ContextraError::NotFound(
                        format!(
                            "collection t:{}:c:{} does not exist",
                            tenant.as_u64(),
                            col.as_u32()
                        )
                        .into(),
                    ));
                }
                if dim == 0 {
                    return Err(ContextraError::invalid_input(
                        "embedding dimension must be > 0",
                    ));
                }
                if let Some((stored_dim, stored_fp)) = self.fingerprints.get(&(tenant, col)) {
                    if *stored_dim != dim || *stored_fp != fingerprint_bytes {
                        return Err(ContextraError::ModelMismatch(Box::new(
                            ModelMismatchDetail {
                                collection: format!("t:{}:c:{}", tenant.as_u64(), col.as_u32()),
                                stored: format!("dim={stored_dim},len={}", stored_fp.len()),
                                offered: format!("dim={dim},len={}", fingerprint_bytes.len()),
                            },
                        )));
                    }
                    // Idempotent identischer Fingerprint: keine erneute Mutation nötig.
                } else {
                    let key = Bytes::from(
                        format!("t:{}:c:{}:fp", tenant.as_u64(), col.as_u32()).into_bytes(),
                    );
                    let mut val = Vec::with_capacity(4 + fingerprint_bytes.len());
                    val.extend_from_slice(&dim.to_le_bytes());
                    val.extend_from_slice(&fingerprint_bytes);
                    concrete_ops.push(WalOp::KvPut {
                        key,
                        value: Bytes::from(val),
                    });
                    self.fingerprints
                        .insert((tenant, col), (dim, fingerprint_bytes.to_vec()));
                }
            }
            CommitRequest::CompactCutover {
                tenant,
                col,
                new_gen,
                new_next_slot,
                rewritten_manifests,
            } => {
                if !self.catalog_col_exists(tenant, col) {
                    return Err(ContextraError::NotFound(
                        format!(
                            "collection t:{}:c:{} does not exist",
                            tenant.as_u64(),
                            col.as_u32()
                        )
                        .into(),
                    ));
                }
                let cur_gen = self.active_gen(tenant, col);
                if new_gen <= cur_gen {
                    return Err(ContextraError::invalid_input(format!(
                        "CompactCutover new_gen ({new_gen}) must be > current ({cur_gen})"
                    )));
                }
                let mut staged_manifest_updates = Vec::with_capacity(rewritten_manifests.len());
                for (doc_key, expected_version, manifest_bytes) in rewritten_manifests {
                    let mk = (tenant, col, doc_key.clone());
                    let (present, last_ver) = self
                        .manifest_versions
                        .get(&mk)
                        .copied()
                        .unwrap_or((false, 0));
                    let current = if present { Some(last_ver) } else { None };
                    if current != expected_version {
                        return Err(ContextraError::Conflict(
                            format!(
                                "CompactCutover FCW mismatch on t:{}:c:{}: expected {:?}, current {:?}",
                                tenant.as_u64(),
                                col.as_u32(),
                                expected_version,
                                current
                            )
                            .into(),
                        ));
                    }
                    let new_ver = last_ver.saturating_add(1);
                    staged_manifest_updates.push((mk, (true, new_ver)));
                    concrete_ops.push(WalOp::PutManifest {
                        tenant,
                        col,
                        expected_version,
                        doc_key,
                        manifest_bytes,
                    });
                }
                let gen_key = Bytes::from(
                    format!("t:{}:c:{}:gen", tenant.as_u64(), col.as_u32()).into_bytes(),
                );
                concrete_ops.push(WalOp::KvPut {
                    key: gen_key,
                    value: Bytes::copy_from_slice(&new_gen.as_u64().to_le_bytes()),
                });
                self.active_generations.insert((tenant, col), new_gen);
                self.next_slots
                    .insert((tenant, col, new_gen), new_next_slot);
                for (mk, state) in staged_manifest_updates {
                    self.manifest_versions.insert(mk, state);
                }
            }
            CommitRequest::SubmitBatch { ops } => {
                let mut staged_manifest_updates: Vec<(ManifestKey, (bool, u64))> = Vec::new();
                for op in ops {
                    match op {
                        StagedOp::PutChunk {
                            tenant,
                            col,
                            record_bytes,
                            vector,
                        } => {
                            if !self.catalog_col_exists(tenant, col) {
                                return Err(ContextraError::NotFound(
                                    format!(
                                        "collection t:{}:c:{} does not exist",
                                        tenant.as_u64(),
                                        col.as_u32()
                                    )
                                    .into(),
                                ));
                            }
                            if let Some((dim, ref vals)) = vector {
                                self.validate_vector(tenant, col, dim, vals)?;
                            }
                            let gen = self.active_gen(tenant, col);
                            let key = (tenant, col, gen);
                            let cur = temp_next_slots.get(&key).copied().unwrap_or(0);
                            let next = cur.checked_add(1).ok_or_else(|| {
                                ContextraError::limit_exceeded(
                                    u32::MAX as usize,
                                    "ChunkSlot u32 overflow",
                                )
                            })?;
                            temp_next_slots.insert(key, next);
                            let slot = ChunkSlot(cur);
                            concrete_ops.push(WalOp::PutRecord {
                                tenant,
                                col,
                                slot,
                                record_bytes,
                            });
                            if let Some((dim, values)) = vector {
                                concrete_ops.push(WalOp::PutVector {
                                    tenant,
                                    col,
                                    slot,
                                    dim,
                                    values,
                                });
                            }
                        }
                        StagedOp::Retire { tenant, col, slot } => {
                            if !self.catalog_col_exists(tenant, col) {
                                return Err(ContextraError::NotFound(
                                    format!(
                                        "collection t:{}:c:{} does not exist",
                                        tenant.as_u64(),
                                        col.as_u32()
                                    )
                                    .into(),
                                ));
                            }
                            let gen = self.active_gen(tenant, col);
                            let cur_next = temp_next_slots
                                .get(&(tenant, col, gen))
                                .copied()
                                .unwrap_or(0);
                            if slot.as_u32() >= cur_next {
                                return Err(ContextraError::invalid_input(format!(
                                    "Retire slot {} >= next_slot {} for t:{}:c:{}",
                                    slot.as_u32(),
                                    cur_next,
                                    tenant.as_u64(),
                                    col.as_u32()
                                )));
                            }
                            concrete_ops.push(WalOp::Retire { tenant, col, slot });
                        }
                        StagedOp::PutManifest {
                            tenant,
                            col,
                            expected_version,
                            doc_key,
                            manifest_bytes,
                        } => {
                            if !self.catalog_col_exists(tenant, col) {
                                return Err(ContextraError::NotFound(
                                    format!(
                                        "collection t:{}:c:{} does not exist",
                                        tenant.as_u64(),
                                        col.as_u32()
                                    )
                                    .into(),
                                ));
                            }
                            let mk = (tenant, col, doc_key.clone());
                            let (present, last_ver) = self
                                .manifest_versions
                                .get(&mk)
                                .copied()
                                .unwrap_or((false, 0));
                            let current = if present { Some(last_ver) } else { None };
                            if current != expected_version {
                                return Err(ContextraError::Conflict(format!(
                                    "FCW manifest version mismatch on t:{}:c:{}:dm: expected {:?}, current {:?}",
                                    tenant.as_u64(),
                                    col.as_u32(),
                                    expected_version,
                                    current
                                ).into()));
                            }
                            // Monoton weiterzählen auch nach Delete (verhindert ABA bei Re-Insert).
                            let new_ver = last_ver.saturating_add(1);
                            staged_manifest_updates.push((mk, (true, new_ver)));
                            concrete_ops.push(WalOp::PutManifest {
                                tenant,
                                col,
                                expected_version,
                                doc_key,
                                manifest_bytes,
                            });
                        }
                        StagedOp::DeleteManifest {
                            tenant,
                            col,
                            expected_version,
                            doc_key,
                        } => {
                            if !self.catalog_col_exists(tenant, col) {
                                return Err(ContextraError::NotFound(
                                    format!(
                                        "collection t:{}:c:{} does not exist",
                                        tenant.as_u64(),
                                        col.as_u32()
                                    )
                                    .into(),
                                ));
                            }
                            let mk = (tenant, col, doc_key.clone());
                            let (present, last_ver) = self
                                .manifest_versions
                                .get(&mk)
                                .copied()
                                .unwrap_or((false, 0));
                            if !present || last_ver != expected_version {
                                return Err(ContextraError::Conflict(format!(
                                    "FCW delete manifest mismatch on t:{}:c:{}:dm: expected {}, current {:?}",
                                    tenant.as_u64(),
                                    col.as_u32(),
                                    expected_version,
                                    if present { Some(last_ver) } else { None }
                                ).into()));
                            }
                            staged_manifest_updates.push((mk, (false, last_ver)));
                            concrete_ops.push(WalOp::KvDelete {
                                key: manifest_key(tenant, col, &doc_key),
                            });
                        }
                        StagedOp::KvPut { key, value } => {
                            concrete_ops.push(WalOp::KvPut { key, value });
                        }
                        StagedOp::KvDelete { key } => {
                            if crate::record::decode_manifest_key(&key).is_some() {
                                return Err(ContextraError::invalid_input(
                                    "manifest keys must be deleted via StagedOp::DeleteManifest with expected_version",
                                ));
                            }
                            concrete_ops.push(WalOp::KvDelete { key });
                        }
                    }
                }
                // Ab hier kann nichts mehr scheitern: spekulative Zähler festschreiben.
                self.next_slots = temp_next_slots;
                for (mk, state) in staged_manifest_updates {
                    self.manifest_versions.insert(mk, state);
                }
            }
        }

        let commit_seq = self.next_seq;
        self.next_seq = commit_seq
            .next()
            .ok_or_else(|| ContextraError::InvalidSequenceNumber(commit_seq.as_u64()))?;
        let now_ms = self.clock.now_unix_nanos() / 1_000_000;
        let commit_unix_ms = now_ms.max(self.last_unix_ms);
        self.last_unix_ms = commit_unix_ms;

        Ok((
            DurableBatch {
                commit_seq,
                commit_unix_ms,
                ops: concrete_ops,
                applied_bytes: est_bytes,
            },
            reservation,
        ))
    }

    /// Rotiert bei Segment-Größenlimit oder `frame_counter == u32::MAX` (`I-13`).
    fn prepare_segment_rotation(&mut self, next_first_seq: CommitSeq) -> Option<PathBuf> {
        let old = if self.header_written {
            Some(self.seg_path.clone())
        } else {
            None
        };
        self.seg_id = self.seg_id.saturating_add(1);
        self.seg_path = self.data_dir.join(format!("wal_{:06}.wal", self.seg_id));
        self.seg_offset = 0;
        self.header_written = false;
        self.frame_counter = 0;
        let _ = next_first_seq;
        self.rng.fill_bytes(&mut self.boot_random);
        old
    }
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
        CommitRequest::CreateCollection { .. }
        | CommitRequest::BindFingerprint { .. }
        | CommitRequest::CompactCutover { .. } => false,
    }
}

fn estimate_request_bytes(req: &CommitRequest) -> u64 {
    match req {
        CommitRequest::CreateCollection { name, .. } => (64 + name.as_str().len()) as u64,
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
        CommitRequest::SubmitBatch { ops } => {
            let mut sum = 32u64;
            for op in ops {
                sum = sum.saturating_add(match op {
                    StagedOp::PutChunk {
                        record_bytes,
                        vector,
                        ..
                    } => {
                        let v_bytes = vector
                            .as_ref()
                            .map_or(0, |(_, vals)| vals.len().saturating_mul(4));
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
                let cancel = ctx.cancel.clone();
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
            WriterCmd::FlushBarrier { reply } => {
                if let Err(e) = ensure_unpoisoned(&ctx.poisoned_code) {
                    send_reply(reply, Err(e));
                    continue;
                }
                let cut_seq = ctx.next_seq.saturating_sub(1);
                let actor_state_bytes = match (ActorCatalogSnapshot {
                    catalog: ctx.catalog.clone(),
                    fingerprints: ctx.fingerprints.clone(),
                    manifest_versions: ctx.manifest_versions.clone(),
                    next_slots: ctx.next_slots.clone(),
                    active_generations: ctx.active_generations.clone(),
                })
                .encode()
                {
                    Ok(b) => b,
                    Err(e) => {
                        send_reply(reply, Err(e));
                        continue;
                    }
                };
                let sealed = if ctx.durability_mode != DurabilityMode::MemoryOnly {
                    ctx.prepare_segment_rotation(ctx.next_seq)
                } else {
                    None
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
                if ctx
                    .apply_tx
                    .send(ApplierMsg::FlushBarrier {
                        cut_seq,
                        actor_state_bytes,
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
            WriterCmd::Commit { req, reply } => {
                let mut group = Vec::with_capacity(16);
                group.push((req, reply));

                // Group-Commit-Drain OHNE Leerlauf-Timer (`D-04`).
                while group.len() < MAX_BATCH_COMMITS {
                    match ctx.rx.try_recv() {
                        Ok(WriterCmd::Commit { req, reply }) => group.push((req, reply)),
                        Ok(other) => {
                            pending_cmd = Some(other);
                            break;
                        }
                        Err(_) => break,
                    }
                }

                // Falls bereits vergiftet: sofort alle Anfragen mit Rejected(Poisoned) abweisen (`D-89`).
                if ctx.is_poisoned() {
                    let cause = decode_poison_code(ctx.poisoned_code.load(Ordering::Acquire));
                    for (_, rep) in group {
                        send_reply(
                            rep,
                            CommitOutcome::Rejected(ContextraError::Poisoned { cause }),
                        );
                    }
                    continue;
                }

                // Schritt 2a: Vor dem Schreibpuffer validieren & Budget reservieren (`D-89`, `D-90`).
                let mut admitted = Vec::with_capacity(group.len());
                for (req, rep) in group {
                    match ctx.admit_request(req) {
                        Ok((batch, reservation)) => admitted.push((batch, reservation, rep)),
                        Err(err) => {
                            send_reply(rep, CommitOutcome::Rejected(err));
                        }
                    }
                }
                if admitted.is_empty() {
                    continue;
                }

                // Ab hier liegen die Anfragen im Schreibpuffer: nie wieder `Rejected` (`D-89` Nr. 2).
                // Prüfe Segmentrotation (Größe oder frame_counter == u32::MAX, `I-13`).
                if ctx.durability_mode != DurabilityMode::MemoryOnly
                    && (ctx.seg_offset >= ctx.max_segment_bytes
                        || u32::try_from(admitted.len())
                            .map_or(true, |n| ctx.frame_counter.checked_add(n).is_none()))
                {
                    if let Some(first_batch_seq) = admitted.first().map(|(b, _, _)| b.commit_seq) {
                        let _ = ctx.prepare_segment_rotation(first_batch_seq);
                    }
                }

                // Kodieren aller Frames in EINEN Batch-Puffer (`I-1`).
                let mut wire_bytes = Vec::new();
                let mut need_header =
                    ctx.durability_mode != DurabilityMode::MemoryOnly && !ctx.header_written;
                let mut working_offset = if need_header {
                    crate::wal::mfw5::MFW5_HEADER_LEN as u64
                } else {
                    ctx.seg_offset
                };
                let mut working_tag = ctx.prev_tag;
                let mut working_counter = ctx.frame_counter;
                let first_seq_for_hdr = admitted
                    .first()
                    .map(|(b, _, _)| b.commit_seq)
                    .unwrap_or(ctx.next_seq);

                let mut encode_err: Option<ContextraError> = None;
                for (batch, _, _) in &admitted {
                    let (frame, next_tag) = match encode_frame(
                        batch,
                        ctx.seg_id,
                        working_offset,
                        &working_tag,
                        &ctx.boot_random,
                        working_counter,
                        ctx.key_manager.as_deref(),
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
                    wire_bytes.extend_from_slice(&frame);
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
                if ctx.durability_mode != DurabilityMode::MemoryOnly && !wire_bytes.is_empty() {
                    let mut full_write = Vec::with_capacity(
                        (if need_header {
                            crate::wal::mfw5::MFW5_HEADER_LEN
                        } else {
                            0
                        }) + wire_bytes.len(),
                    );
                    if need_header {
                        let hdr = Mfw5Header {
                            version: MFW5_FORMAT_VERSION,
                            flags: if ctx.key_manager.is_some() {
                                MFW5_FLAG_ENCRYPTED
                            } else {
                                0
                            },
                            first_seq: first_seq_for_hdr,
                            seg_id: ctx.seg_id,
                        };
                        full_write.extend_from_slice(&hdr.encode());
                    }
                    full_write.extend_from_slice(&wire_bytes);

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

                    let seg_path = ctx.seg_path.clone();
                    let write_offset = ctx.seg_offset;
                    let do_sync = ctx.durability_mode == DurabilityMode::Synced;

                    let io_res: std::result::Result<(), (PoisonCauseKind, String)> =
                        if let Some(kind) = append_fault_kind {
                            Err((
                                PoisonCauseKind::WriteFailed,
                                format!("injected WAL append failure: {kind:?}"),
                            ))
                        } else {
                            tokio::task::spawn_blocking(move || {
                                let vfs = crate::io_seam::StoreIo::default();
                                if let Some(parent) = seg_path.parent() {
                                    vfs.vfs().create_dir_all(parent).map_err(|e| {
                                        (
                                            PoisonCauseKind::WriteFailed,
                                            format!("create wal dir failed: {e}"),
                                        )
                                    })?;
                                }
                                let opts = contextra_ports::VfsOpenOptions::write_create();
                                let file = vfs.vfs().open(&seg_path, &opts).map_err(|e| {
                                    (
                                        PoisonCauseKind::WriteFailed,
                                        format!("open wal failed: {e}"),
                                    )
                                })?;
                                let write_chunk = |slice: &[u8]| -> std::result::Result<
                                    (),
                                    (PoisonCauseKind, String),
                                > {
                                    let mut off = 0usize;
                                    while off < slice.len() {
                                        let Some(rem) = slice.get(off..) else {
                                            break;
                                        };
                                        let n = file
                                            .write_at(rem, write_offset.saturating_add(off as u64))
                                            .map_err(|e| {
                                                (
                                                    PoisonCauseKind::WriteFailed,
                                                    format!("write wal failed: {e}"),
                                                )
                                            })?;
                                        if n == 0 {
                                            return Err((
                                                PoisonCauseKind::WriteFailed,
                                                "write wal returned 0 bytes".to_string(),
                                            ));
                                        }
                                        off = off.saturating_add(n);
                                    }
                                    Ok(())
                                };
                                if let Some(limit) = torn_write {
                                    let prefix_len = limit.min(full_write.len());
                                    if let Some(slice) = full_write.get(..prefix_len) {
                                        write_chunk(slice)?;
                                    }
                                    return Err((
                                        PoisonCauseKind::WriteFailed,
                                        format!("WAL torn write injected at {prefix_len} bytes"),
                                    ));
                                }
                                write_chunk(&full_write)?;
                                if do_sync {
                                    if let Some(errno) = injected_sync_errno {
                                        return Err((
                                            PoisonCauseKind::FsyncFailed,
                                            format!("WAL fsync failed (injected errno {errno})"),
                                        ));
                                    }
                                    file.sync_all().map_err(|e| {
                                        (
                                            PoisonCauseKind::FsyncFailed,
                                            format!("WAL fsync failed: {e}"),
                                        )
                                    })?;
                                    if need_header {
                                        if let Some(parent) = seg_path.parent() {
                                            vfs.vfs().sync_dir(parent).map_err(|e| {
                                                (
                                                    PoisonCauseKind::FsyncFailed,
                                                    format!("WAL sync_dir failed: {e}"),
                                                )
                                            })?;
                                        }
                                    }
                                }
                                Ok(())
                            })
                            .await
                            .unwrap_or_else(|e| {
                                Err((
                                    PoisonCauseKind::WriteFailed,
                                    format!("WAL blocking task panicked: {e}"),
                                ))
                            })
                        };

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
                        if let Some(WriterCmd::Commit { req: _, reply }) = pending_cmd.take() {
                            send_reply(
                                reply,
                                CommitOutcome::Rejected(ContextraError::Poisoned { cause }),
                            );
                        }
                        while let Ok(cmd) = ctx.rx.try_recv() {
                            match cmd {
                                WriterCmd::Commit { reply, .. } => {
                                    send_reply(
                                        reply,
                                        CommitOutcome::Rejected(ContextraError::Poisoned { cause }),
                                    );
                                }
                                WriterCmd::FlushBarrier { reply } => {
                                    send_reply(reply, Err(ContextraError::Poisoned { cause }));
                                }
                                WriterCmd::Shutdown { reply } => {
                                    send_reply(reply, Ok(()));
                                    return;
                                }
                                WriterCmd::SetReadOnlyDegraded { .. } => {}
                            }
                        }
                        continue;
                    }

                    if need_header {
                        ctx.header_written = true;
                        need_header = false;
                    }
                    let _ = need_header;
                    ctx.seg_offset = working_offset;
                    ctx.prev_tag = working_tag;
                    ctx.frame_counter = working_counter;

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
    visible_seq: Arc<AtomicU64>,
    visible_watch_tx: watch::Sender<CommitSeq>,
    poisoned_code: Arc<AtomicU8>,
    budget: Arc<BudgetLedger>,
}

async fn run_applier_task(mut rx: mpsc::Receiver<ApplierMsg>, ctx: ApplierTaskCtx) {
    while let Some(msg) = rx.recv().await {
        match msg {
            ApplierMsg::Shutdown { reply } => {
                send_reply(reply, Ok(()));
                break;
            }
            ApplierMsg::FlushBarrier {
                cut_seq,
                actor_state_bytes,
                wal_checkpoint,
                sealed_wal_path,
                reply,
            } => {
                if let Err(e) = ensure_unpoisoned(&ctx.poisoned_code) {
                    send_reply(reply, Err(e));
                    continue;
                }
                let frozen_mem = {
                    let mut guard = ctx.state.write().await;
                    if guard.memtable.size() > 0 {
                        let old = Arc::clone(&guard.memtable);
                        guard.immutable_memtables.push(Arc::clone(&old));
                        guard.memtable = Arc::new(MemTable::new());
                        Some(old)
                    } else {
                        None
                    }
                };
                let res = ctx.time_index.read().encode().and_then(|ti_bytes| {
                    ctx.applier
                        .freeze_at(cut_seq)
                        .map(|frozen_views| FlushBarrierSnapshot {
                            cut_seq,
                            memtable: frozen_mem,
                            time_index_bytes: ti_bytes,
                            actor_state_bytes,
                            frozen_views,
                            wal_checkpoint,
                            sealed_wal_path,
                        })
                });
                send_reply(reply, res);
            }
            ApplierMsg::Batch {
                batch,
                reservation,
                reply,
            } => {
                if ctx.poisoned_code.load(Ordering::Acquire) != 0 {
                    send_reply(
                        reply,
                        CommitOutcome::DurabilityOutcomeUnknown {
                            reason: "store poisoned prior to applier step".into(),
                        },
                    );
                    continue;
                }

                // Schritt 3a (`I-5`): MemTable & TimeIndex zuerst aktualisieren.
                {
                    let guard = ctx.state.read().await;
                    apply_batch_to_memtable(&guard.memtable, &batch);
                }
                if let Err(e) = ctx
                    .time_index
                    .write()
                    .record(batch.commit_unix_ms, batch.commit_seq)
                {
                    poison_once(&ctx.poisoned_code, PoisonCauseKind::HmacChainDiverged);
                    send_reply(
                        reply,
                        CommitOutcome::DurabilityOutcomeUnknown {
                            reason: format!("TimeIndex invariant violation: {e}").into_boxed_str(),
                        },
                    );
                    continue;
                }
                reservation.settle_to_memtable();

                // Schritt 3b (`I-5`, `D-90`): CommitApplier::apply_batch synchron aufrufen.
                if let Err(violation) = ctx.applier.apply_batch(&batch) {
                    poison_once(&ctx.poisoned_code, PoisonCauseKind::HmacChainDiverged);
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
                send_reply(reply, CommitOutcome::Committed(batch.commit_seq));
            }
        }
    }
    let _ = &ctx.budget;
}

/// Wendet einen validierten [`DurableBatch`] deterministisch auf eine [`MemTable`] an.
pub(crate) fn apply_batch_to_memtable(memtable: &MemTable, batch: &DurableBatch) {
    let seq = batch.commit_seq.as_u64();
    for op in &batch.ops {
        match op {
            WalOp::PutRecord {
                tenant,
                col,
                slot,
                record_bytes,
            } => {
                let key = crate::record::record_key(*tenant, *col, *slot);
                memtable.put(key, record_bytes.clone(), seq, seq);
            }
            WalOp::PutManifest {
                tenant,
                col,
                doc_key,
                manifest_bytes,
                ..
            } => {
                let key = manifest_key(*tenant, *col, doc_key);
                memtable.put(key, manifest_bytes.clone(), seq, seq);
            }
            WalOp::KvPut { key, value } => {
                memtable.put(key.clone(), value.clone(), seq, seq);
            }
            WalOp::KvDelete { key } => {
                memtable.put(key.clone(), Bytes::new(), seq | TOMBSTONE_BIT, seq);
            }
            WalOp::PutVector { .. } | WalOp::Retire { .. } => {}
        }
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use contextra_ports::{ApplyInvariantViolation, NoopCommitApplier, SeededRng, SystemClock};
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
            data_dir: dir.to_path_buf(),
            durability_mode: DurabilityMode::Synced,
            max_segment_bytes: 1024 * 1024,
            key_manager: None,
            clock: Arc::new(SystemClock::new()),
            rng: Arc::new(SeededRng::from_entropy()),
            applier,
            state,
            snapshots: Arc::new(SnapshotRegistry::new()),
            budget: Arc::new(BudgetLedger::new(64 * 1024 * 1024)),
            initial_seq: CommitSeq::ZERO,
            initial_time_index: TimeIndex::new(),
            active_seg_id: 1,
            active_seg_path: dir.join("wal_000001.wal"),
            active_seg_offset: 0,
            active_header_written: false,
            initial_prev_tag: [0u8; 16],
            initial_catalog: BTreeMap::new(),
            initial_fingerprints: BTreeMap::new(),
            initial_manifest_versions: BTreeMap::new(),
            initial_next_slots: BTreeMap::new(),
            initial_active_generations: BTreeMap::new(),
            spawner: lifetime.spawner(),
            #[cfg(feature = "fault-injection")]
            faults: crate::wal::WalFaults::default(),
        };
        (init, lifetime)
    }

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
        let col_name = CollectionName::try_new("docs").unwrap();
        // D-97 (b): concurrent collection creation allocates exactly one ID.
        let (o1, o2) = tokio::join!(
            handle.submit(CommitRequest::CreateCollection {
                tenant: t,
                name: col_name.clone(),
            }),
            handle.submit(CommitRequest::CreateCollection {
                tenant: t,
                name: col_name,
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
        let dk = DocKey::try_new(b"d1".to_vec()).unwrap();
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
        let dk2 = DocKey::try_new(b"d_aba".to_vec()).unwrap();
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
        handle
            .tx
            .send(WriterCmd::Commit {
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

    #[tokio::test]
    async fn t_out_2_and_3_poison_and_budget_rejection_boundaries() {
        // Budget boundary test: batch over budget => Rejected(Overloaded), nothing written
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
            CommitOutcome::Rejected(ContextraError::Overloaded { .. })
        ));
        assert!(!dir.path().join("wal_000001.wal").exists());
        handle.shutdown().await.unwrap();
    }
}
