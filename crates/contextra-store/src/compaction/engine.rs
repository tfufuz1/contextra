//! # Kompaktierungs-Engine (Ring 1)
//!
//! Fuehrt das Zusammenfuehren ueberlappender SSTables durch und bereinigt alte Versionen.

use super::config::CompactionConfig;
use super::deadline::DeadlineClock;
use super::merge_operator::MergeOperator;
use super::selection::TombstoneAge;
use crate::lsm::catalog_state::ActiveGenerations;
use crate::manifest::v3::DurableFileWitness;
use crate::sstable::{BlockCache, SstableBuilder, SstableReader};
use crate::txn::SnapshotRegistry;
use crate::wal::KeyManager;
use contextra_ports::gate::ReadGate;
use contextra_ports::Vfs;
use contextra_types::{Result, TOMBSTONE_BIT};
use std::path::PathBuf;
use std::sync::Arc;
use tracing;

/// Erase-Filter der Compaction: G1-Gate plus aktuelle Collapse-Map (`D-34`).
type EraseFilter = (
    Arc<crate::erasure::gate::StoreGate>,
    Arc<parking_lot::RwLock<Arc<crate::erasure::filter::CollapseMap>>>,
);

/// Panikfreier Zugriff auf einen Merge-Eingabestrom (`source_idx` stammt aus dem Heap).
fn stream_at(
    streams: &mut [crate::sstable::SstableStream],
    idx: usize,
) -> Result<&mut crate::sstable::SstableStream> {
    streams.get_mut(idx).ok_or_else(|| {
        contextra_types::ContextraError::Internal(
            format!("compaction: invalid stream index {idx}").into(),
        )
    })
}

/// Löscht eine noch nicht ins Manifest übernommene Ausgabedatei beim `drop`.
pub(crate) struct OutputGuard {
    vfs: Arc<dyn Vfs>,
    path: PathBuf,
    armed: bool,
}

impl OutputGuard {
    pub(crate) fn new(vfs: Arc<dyn Vfs>, path: PathBuf) -> Self {
        Self {
            vfs,
            path,
            armed: true,
        }
    }

    pub(crate) fn commit(&mut self) {
        self.armed = false;
    }

    /// Trägt die Ausgabedatei mit `edit` ins `MANIFEST` ein.
    ///
    /// Gelöscht wird die Datei danach nur, wenn das `MANIFEST` sie sicher nicht nennt.
    /// Vergiftet der Aufruf das `MANIFEST`, kann es auf der Platte schon die neue Fassung sein,
    /// der die Eingaben fehlen. Die Datei bleibt dann liegen; nennt das `MANIFEST` sie beim
    /// nächsten Öffnen nicht, entfernt die Recovery sie.
    pub(crate) async fn commit_via(
        &mut self,
        manifest: &crate::manifest::Manifest,
        edit: crate::manifest::ManifestEdit,
    ) -> Result<()> {
        let was_poisoned = manifest.poison_cause().is_some();
        // Vor dem `await` entschärft: Auch ein verworfenes Future darf nicht löschen.
        self.armed = false;
        let published = manifest.publish(edit).await;
        if published.is_err() && (was_poisoned || manifest.poison_cause().is_none()) {
            self.armed = true;
        }
        published
    }
}

impl Drop for OutputGuard {
    fn drop(&mut self) {
        if self.armed && !matches!(self.vfs.exists(&self.path), Ok(false)) {
            if let Err(error) = self.vfs.remove_file(&self.path) {
                tracing::warn!(path = ?self.path, error = %error, "Failed to clean up uncommitted compaction output");
            }
        }
    }
}

/// Fertige Ausgabe eines Merges.
struct MergeOutput {
    /// Die Ausgabe trägt noch Grabsteine oder Altfassungen.
    stale: bool,
    /// Höchste verworfene Version (ST-00b).
    history_floor: u64,
    witness: DurableFileWitness,
}

/// Besitz aller Teile, die der Commit-Abschnitt einer Kompaktierung gemeinsam ändert.
struct CompactionCommit {
    catalog_guard: crate::lsm::lock_order::Ranked<tokio::sync::OwnedMutexGuard<()>>,
    /// Ohne Store gibt es kein `MANIFEST` (nur Tests und Messungen).
    manifest: Option<crate::manifest::Manifest>,
    witness: DurableFileWitness,
    output_guard: OutputGuard,
    sstables: Arc<crate::lsm::lock_order::OrderedRwLock<Vec<Arc<SstableReader>>>>,
    new_reader: Arc<SstableReader>,
    input_ssts: Vec<Arc<SstableReader>>,
    old_paths: Vec<PathBuf>,
    insertion_point: usize,
    block_cache: Arc<BlockCache>,
    pending_delete: Option<Arc<crate::erasure::pending::PendingDelete>>,
    vfs: Arc<dyn Vfs>,
    /// Hält bis nach dem Entfernen der Eingaben.
    permit: CompactionPermit,
}

/// Recht auf eine laufende Verdichtung. Es endet erst, wenn die Eingaben entfernt oder
/// vorgemerkt sind.
struct CompactionPermit {
    /// Bis dahin entscheidet kein Siegel (`B-595`).
    _rewrite: crate::lsm::lock_order::Ranked<tokio::sync::OwnedRwLockReadGuard<()>>,
    /// Bis dahin beginnt keine zweite Verdichtung und kein Fristlauf meldet Erfolg (`L-4`).
    _single: crate::lsm::lock_order::Ranked<tokio::sync::OwnedMutexGuard<()>>,
}

impl CompactionCommit {
    async fn run(mut self) -> Result<()> {
        if let Some(ref manifest) = self.manifest {
            // Den Grabsteinstempel liefert `DR1-13`; 0 heißt bis dahin nur „keine Frist“.
            let mut edit = crate::manifest::ManifestEdit::default()
                .add_sst(self.witness, self.new_reader.oldest_tombstone_ms());
            for path in &self.old_paths {
                edit = edit.remove_file(path)?;
            }
            self.output_guard.commit_via(manifest, edit).await?;
        } else {
            self.output_guard.commit();
        }

        let input_ssts = &self.input_ssts;
        let mut ssts = self.sstables.write().await;
        debug_assert!(
            input_ssts.iter().enumerate().all(|(idx, input)| {
                ssts.get(self.insertion_point + idx)
                    .is_some_and(|current| Arc::ptr_eq(input, current))
            }),
            "catalog changed without catalog_mutex"
        );
        ssts.retain(|sst| !input_ssts.iter().any(|input| Arc::ptr_eq(input, sst)));
        let insert_idx = self.insertion_point.min(ssts.len());
        ssts.insert(insert_idx, Arc::clone(&self.new_reader));
        ssts.sort_by_key(|sst| sst.metadata().max_seq & !TOMBSTONE_BIT);
        debug_assert!(
            ssts.windows(2).all(|w| match w {
                [a, b] =>
                    (a.metadata().max_seq & !TOMBSTONE_BIT)
                        <= (b.metadata().max_seq & !TOMBSTONE_BIT),
                _ => true,
            }),
            "SSTable list must be sorted by max_seq in ascending order after compaction swap"
        );
        drop(ssts);
        drop(self.catalog_guard);

        for old_sst in input_ssts {
            self.block_cache.evict_file(old_sst.file_id());
        }

        // Delete old SSTable files (WP-4.1 PendingDelete wenn konfiguriert)
        if let Some(ref pending) = self.pending_delete {
            if let Err(e) = pending.remove_after_commit(&self.old_paths).await {
                tracing::warn!("Pending-delete for compacted SSTables deferred: {}", e);
            }
        } else {
            let mut parents_to_sync = std::collections::BTreeSet::new();
            for path in &self.old_paths {
                match self.vfs.remove_file(path) {
                    Ok(()) => {
                        parents_to_sync.insert(crate::io_seam::parent_dir(path).to_path_buf());
                    }
                    Err(e) => {
                        tracing::warn!("Failed to delete compacted SSTable {:?}: {}", path, e);
                    }
                }
            }
            for parent in parents_to_sync {
                if let Err(e) = self.vfs.sync_dir(&parent) {
                    tracing::warn!(dir = ?parent, error = %e, "B-55c: sync_dir nach Compaction-Cleanup fehlgeschlagen");
                }
            }
        }
        drop(self.permit);
        Ok(())
    }
}

fn tombstone_ages(ssts: &[Arc<SstableReader>]) -> Vec<TombstoneAge> {
    ssts.iter()
        .map(|sst| TombstoneAge {
            max_seq: sst.metadata().max_seq & !TOMBSTONE_BIT,
            oldest_ms: sst.oldest_tombstone_ms(),
        })
        .collect()
}

/// Prüft, ob `key` ein Datensatz- oder Vektorschlüssel einer durch `CompactCutover`
/// abgelösten Generation ist (`B-599`). Liefert `Some(cutover_seq)`, wenn `g < active_gen`.
fn stale_generation_cutover(
    active_gens: &std::collections::BTreeMap<
        (contextra_types::TenantId, contextra_types::CatalogColId),
        (contextra_types::GenerationId, contextra_types::CommitSeq),
    >,
    key: &[u8],
) -> Option<contextra_types::CommitSeq> {
    if active_gens.is_empty() {
        return None;
    }
    let (tenant, col, gen, _) =
        crate::record::decode_record_key(key).or_else(|| crate::record::decode_vector_key(key))?;
    let &(active_gen, cutover_seq) = active_gens.get(&(tenant, col))?;
    (gen < active_gen).then_some(cutover_seq)
}

// ANCHOR[contextra-store:COMP-ENG-001]
/// Orchestriert die periodische Verdichtung und Bereinigung von SSTables.
pub struct CompactionEngine {
    config: CompactionConfig,
    pub(super) snapshot_registry: Arc<SnapshotRegistry>,
    block_cache: Arc<BlockCache>,
    key_manager: Option<Arc<KeyManager>>,
    budget: Arc<contextra_ports::ResourceTracker>,
    manifest: Option<crate::manifest::Manifest>,
    pressure_rx: Option<tokio::sync::watch::Receiver<crate::system_pressure::SystemPressure>>,
    merge_operator: Option<Arc<dyn MergeOperator>>,
    clock: Arc<dyn contextra_ports::Clock>,
    deadline_clock: Arc<DeadlineClock>,
    pub(crate) vfs: Arc<dyn Vfs>,
    erase_filter: Option<EraseFilter>,
    pending_delete: Option<Arc<crate::erasure::pending::PendingDelete>>,
    /// Gestagete SSTs eines laufenden Generationswechsels (WPS-10); nie Compaction-Eingabe.
    staged_ssts: Option<Arc<crate::lsm::ops::cutover::StagedSsts>>,
    /// Aktive Generation und letzte `cutover_seq` je Collection (`B-599`). Reine Blattsperre,
    /// wird vor dem Merge einmal geklont und nie über `.await` gehalten.
    active_generations: ActiveGenerations,
    catalog_mutex: Arc<crate::lsm::lock_order::OrderedMutex<()>>,
    /// Gesetzt für die Engine eines Stores: trägt den Commit-Abschnitt (WP-T2).
    spawner: Option<crate::lsm::lifetime::StoreSpawner>,
    rewrite_gate: Arc<crate::lsm::lock_order::OrderedRwLock<()>>,
    /// Höchstens eine Verdichtung je Engine: Zwei wählten dieselben Eingaben, und die
    /// Verliererin meldete „nichts zu tun“, bevor die Gewinnerin die Dateien entfernt hat.
    single_flight: Arc<crate::lsm::lock_order::OrderedMutex<()>>,
}

impl CompactionEngine {
    /// Creates a new compaction engine.
    pub fn new(
        config: CompactionConfig,
        snapshot_registry: Arc<SnapshotRegistry>,
        block_cache: Arc<BlockCache>,
        key_manager: Option<Arc<KeyManager>>,
        budget: Arc<contextra_ports::ResourceTracker>,
        manifest: Option<crate::manifest::Manifest>,
    ) -> Self {
        let clock = Arc::clone(snapshot_registry.clock());
        Self {
            config,
            snapshot_registry,
            block_cache,
            key_manager,
            budget,
            manifest,
            pressure_rx: None,
            merge_operator: None,
            deadline_clock: Arc::new(DeadlineClock::resume(Arc::clone(&clock), 0)),
            clock,
            vfs: Arc::clone(crate::io_seam::StoreEnv::system().io.vfs()),
            erase_filter: None,
            pending_delete: None,
            staged_ssts: None,
            active_generations: Arc::new(parking_lot::RwLock::new(
                std::collections::BTreeMap::new(),
            )),
            catalog_mutex: Arc::new(crate::lsm::lock_order::OrderedMutex::new(
                crate::lsm::lock_order::RANK_CATALOG_MUTEX,
                (),
            )),
            spawner: None,
            rewrite_gate: Arc::new(crate::lsm::lock_order::OrderedRwLock::new(
                crate::lsm::lock_order::RANK_REWRITE_GATE,
                (),
            )),
            single_flight: Arc::new(crate::lsm::lock_order::OrderedMutex::new(
                crate::lsm::lock_order::RANK_COMPACTION_GATE,
                (),
            )),
        }
    }

    async fn permit(&self) -> CompactionPermit {
        let single = Arc::clone(&self.single_flight).lock_owned().await;
        CompactionPermit {
            _single: single,
            _rewrite: self.rewrite_gate.read_owned().await,
        }
    }

    /// Shares the store's serialized catalog-publication lock.
    pub(crate) fn with_catalog_mutex(
        mut self,
        mutex: Arc<crate::lsm::lock_order::OrderedMutex<()>>,
    ) -> Self {
        self.catalog_mutex = mutex;
        self
    }

    /// Teilt die Sperre, über die das Siegel laufende Umschreibungen abwartet (`B-595`).
    pub(crate) fn with_rewrite_gate(
        mut self,
        gate: Arc<crate::lsm::lock_order::OrderedRwLock<()>>,
    ) -> Self {
        self.rewrite_gate = gate;
        self
    }

    /// Binds the commit section of a compaction to the store's task tracker.
    pub(crate) fn with_spawner(mut self, spawner: crate::lsm::lifetime::StoreSpawner) -> Self {
        self.spawner = Some(spawner);
        self
    }

    /// Configures a custom VFS implementation for compaction file operations.
    pub fn with_vfs(mut self, vfs: Arc<dyn Vfs>) -> Self {
        self.vfs = vfs;
        self
    }

    /// Verknüpft das Erasure-Gate und die Collapse-Map für H-7-Filterung beim Merge.
    pub(crate) fn with_erase_filter(
        mut self,
        gate: Arc<crate::erasure::gate::StoreGate>,
        collapse: Arc<parking_lot::RwLock<Arc<crate::erasure::filter::CollapseMap>>>,
    ) -> Self {
        self.erase_filter = Some((gate, collapse));
        self
    }

    /// Verknüpft die Pending-Delete-Liste für sichere Datei-Entsorgung (WP-4.1).
    pub(crate) fn with_pending_delete(
        mut self,
        pending: Arc<crate::erasure::pending::PendingDelete>,
    ) -> Self {
        self.pending_delete = Some(pending);
        self
    }

    /// Gestagete SSTs eines Generationswechsels von der Compaction ausnehmen (WPS-10).
    pub(crate) fn with_staged_ssts(
        mut self,
        staged: Arc<crate::lsm::ops::cutover::StagedSsts>,
    ) -> Self {
        self.staged_ssts = Some(staged);
        self
    }

    /// Geteilter Stand der aktiven Generationen je Collection für die Bereinigung
    /// abgelöster Generationen nach `CompactCutover` (`B-599`).
    pub(crate) fn active_generations(&self) -> &ActiveGenerations {
        &self.active_generations
    }

    /// Attaches a custom merge operator for compaction value merging (§4.12).
    pub fn with_merge_operator(mut self, merge_operator: Arc<dyn MergeOperator>) -> Self {
        self.merge_operator = Some(merge_operator);
        self
    }

    /// Attaches a custom clock port for deterministic execution timing (P28).
    pub fn with_clock(mut self, clock: Arc<dyn contextra_ports::Clock>) -> Self {
        self.deadline_clock = Arc::new(DeadlineClock::resume(Arc::clone(&clock), 0));
        self.clock = clock;
        self
    }

    /// Setzt die Fristuhr des Stores, die den Stand vor dem Neustart kennt. Nach
    /// [`Self::with_clock`] aufrufen.
    pub(crate) fn with_deadline_clock(mut self, clock: Arc<DeadlineClock>) -> Self {
        self.deadline_clock = clock;
        self
    }

    /// Attaches a system pressure watch receiver to enable pressure-aware compaction backpressure.
    pub fn with_pressure_rx(
        mut self,
        rx: tokio::sync::watch::Receiver<crate::system_pressure::SystemPressure>,
    ) -> Self {
        self.pressure_rx = Some(rx);
        self
    }

    /// Evaluates whether compaction should run and performs it if needed.
    ///
    /// Takes a write-lock on the SSTable list to atomically swap old SSTables
    /// for the compacted result.
    // AI-TAG[SMELL][RESOLVED] audit-H-3: LsmStorage hält eine persistente CompactionEngine-Instanz (LsmStorage.compaction_engine), wodurch Compaction-State & Zähler erhalten bleiben.
    pub async fn maybe_compact(
        &self,
        sstables: &Arc<crate::lsm::lock_order::OrderedRwLock<Vec<Arc<SstableReader>>>>,
        data_path: &std::path::Path,
    ) -> Result<bool> {
        self.maybe_compact_with_cancel(sstables, data_path, None)
            .await
    }

    /// Evaluates whether compaction should run and performs it with an optional cancellation token.
    pub async fn maybe_compact_with_cancel(
        &self,
        sstables: &Arc<crate::lsm::lock_order::OrderedRwLock<Vec<Arc<SstableReader>>>>,
        data_path: &std::path::Path,
        cancel_token: Option<&tokio_util::sync::CancellationToken>,
    ) -> Result<bool> {
        let permit = self.permit().await;
        self.compact_selected(sstables, data_path, cancel_token, permit)
            .await
    }

    /// Verdichtet, wenn die Löschfrist es verlangt. `Ok(false)` heißt: Nichts ist überfällig
    /// oder wählbar, und keine frühere Verdichtung hat noch Dateien zu entfernen.
    pub(crate) async fn compact_expired(
        &self,
        sstables: &Arc<crate::lsm::lock_order::OrderedRwLock<Vec<Arc<SstableReader>>>>,
        data_path: &std::path::Path,
    ) -> Result<bool> {
        let permit = self.permit().await;
        let expired = self.has_expired(&sstables.read().await);
        if !expired {
            return Ok(false);
        }
        self.compact_selected(sstables, data_path, None, permit)
            .await
    }

    async fn compact_selected(
        &self,
        sstables: &Arc<crate::lsm::lock_order::OrderedRwLock<Vec<Arc<SstableReader>>>>,
        data_path: &std::path::Path,
        cancel_token: Option<&tokio_util::sync::CancellationToken>,
        permit: CompactionPermit,
    ) -> Result<bool> {
        // 1. Select candidates under a single read-lock window.
        // Both candidate decision, Arc cloning, and full-compaction determination
        // happen atomically under one lock acquisition to prevent TOCTOU race conditions.
        let (mut input_ssts, is_full_compaction) = {
            let ssts = sstables.read().await;
            let Some(candidates) = self.select_compaction_candidates(&ssts) else {
                return Ok(false);
            };
            // Grabsteine dürfen weg, sobald die älteste Tabelle dabei ist: Darunter liegt
            // nichts mehr, jüngere Tabellen überdecken ohnehin.
            let has_oldest = candidates
                .first()
                .zip(ssts.first())
                .is_some_and(|(a, b)| Arc::ptr_eq(a, b));
            (candidates, has_oldest)
        };

        input_ssts.sort_by_key(|sst| sst.metadata().max_seq & !TOMBSTONE_BIT);

        tracing::info!(
            "Compaction triggered: merging {} SSTables",
            input_ssts.len()
        );

        self.execute_compaction_for_candidates(
            input_ssts,
            is_full_compaction,
            sstables,
            data_path,
            cancel_token,
            permit,
        )
        .await
    }

    /// Forces a full compaction over all existing SSTables.
    ///
    /// This maintenance API merges all currently registered SSTables into a single
    /// consolidated SSTable, evaluating tombstones against the active snapshot watermark.
    pub async fn compact_all(
        &self,
        sstables: &Arc<crate::lsm::lock_order::OrderedRwLock<Vec<Arc<SstableReader>>>>,
        data_path: &std::path::Path,
    ) -> Result<bool> {
        let permit = self.permit().await;
        let (mut input_ssts, is_full) = {
            let ssts = sstables.read().await;
            if ssts.len() < 2 {
                return Ok(false);
            }
            (ssts.clone(), true)
        };

        input_ssts.sort_by_key(|sst| sst.metadata().max_seq & !TOMBSTONE_BIT);

        self.execute_compaction_for_candidates(
            input_ssts, is_full, sstables, data_path, None, permit,
        )
        .await
    }

    /// Compacts all SSTables that overlap with the specified key range `[start, end]`.
    ///
    /// Neutral maintenance API without domain-specific erasure/shredding semantics.
    pub async fn compact_range(
        &self,
        range: std::ops::RangeInclusive<&[u8]>,
        sstables: &Arc<crate::lsm::lock_order::OrderedRwLock<Vec<Arc<SstableReader>>>>,
        data_path: &std::path::Path,
    ) -> Result<bool> {
        let permit = self.permit().await;
        let (start_key, end_key) = range.into_inner();
        let (mut input_ssts, is_full) = {
            let ssts = sstables.read().await;
            if ssts.len() < 2 {
                return Ok(false);
            }

            let mut overlapping = Vec::new();
            for sst in ssts.iter() {
                // If SSTable has key bounds, check overlap.
                // An SSTable overlaps if its range intersects [start_key, end_key].
                let meta = sst.metadata();
                let first = meta.first_key.as_ref();
                let last = meta.last_key.as_ref();
                if !(last < start_key || first > end_key) {
                    overlapping.push(Arc::clone(sst));
                }
            }

            if overlapping.len() < 2 {
                return Ok(false);
            }

            let is_full = overlapping.len() == ssts.len();
            (overlapping, is_full)
        };

        input_ssts.sort_by_key(|sst| sst.metadata().max_seq & !TOMBSTONE_BIT);

        self.execute_compaction_for_candidates(
            input_ssts, is_full, sstables, data_path, None, permit,
        )
        .await
    }

    /// Helper executing candidate merge, swap and manifest recording for a determined set of SSTables.
    async fn execute_compaction_for_candidates(
        &self,
        input_ssts: Vec<Arc<SstableReader>>,
        is_full_compaction: bool,
        sstables: &Arc<crate::lsm::lock_order::OrderedRwLock<Vec<Arc<SstableReader>>>>,
        data_path: &std::path::Path,
        cancel_token: Option<&tokio_util::sync::CancellationToken>,
        permit: CompactionPermit,
    ) -> Result<bool> {
        crate::lsm::lock_order::operation(async move {
        // WPS-10: Eine gestagete SST bleibt bis zur Entscheidung über den Cutover eigenständig,
        // damit eine Abweisung sie als Ganzes austragen kann. Die Runde fällt dann aus.
        if let Some(staged) = &self.staged_ssts {
            let staged = staged.lock();
            if input_ssts.iter().any(|sst| staged.contains(sst.file_path())) {
                return Ok(false);
            }
        }
        // Peak Memory Estimation Check
        if let Some(limit_bytes) = self.config.max_peak_memory_bytes {
            let estimated_peak = self.estimate_compaction_peak_bytes(&input_ssts);
            if estimated_peak > limit_bytes {
                let used_mb = estimated_peak.div_ceil(1024 * 1024);
                let limit_mb = limit_bytes.div_ceil(1024 * 1024);
                tracing::warn!(
                    "Compaction aborted: estimated peak memory {} bytes ({}MB) exceeds max_peak_memory_bytes limit {} bytes ({}MB)",
                    estimated_peak,
                    used_mb,
                    limit_bytes,
                    limit_mb
                );
                return Err(contextra_types::ContextraError::MemoryBudgetExceeded {
                    used_mb,
                    limit_mb,
                });
            }
        }

        // Perform the merge
        let min_snapshot_seq = self.snapshot_registry.min_active_seqno();
        let output_path = match &self.manifest {
            Some(manifest) => manifest.allocate_sst().await?,
            None => self.next_free_sst_path(data_path)?,
        };
        // Vor dem Merge: auch ein verworfener Merge lässt keine Teildatei zurück.
        let output_guard = OutputGuard::new(Arc::clone(&self.vfs), output_path.clone());
        let merged = self
            .merge_to_witness(
                &input_ssts,
                &output_path,
                min_snapshot_seq,
                is_full_compaction,
                cancel_token,
            )
            .await?;

        // Open the new SSTable reader
        let new_reader = Arc::new(
            SstableReader::open_with_vfs(
                &output_path,
                Arc::clone(&self.block_cache),
                self.key_manager.clone(),
                Arc::clone(&self.vfs))
            .await?,
        );
        // ST-00b: Die Ausgabe erbt die Horizonte der Eingaben und trägt den eigenen.
        new_reader.raise_history_floor(
            input_ssts
                .iter()
                .map(|sst| sst.history_floor())
                .fold(merged.history_floor, u64::max),
        );
        // Ab der ältesten Tabelle liegt nichts mehr darunter: Ohne Grabstein und Altfassung in der
        // Ausgabe ist die Frist erfüllt. Sonst gilt der älteste Stempel der Eingaben weiter.
        let inherited = input_ssts
            .iter()
            .map(|sst| sst.oldest_tombstone_ms())
            .filter(|ms| *ms != 0)
            .min();
        let stamp = match (merged.stale, is_full_compaction) {
            (true, _) => inherited.unwrap_or_else(|| self.deadline_clock.now_unix_ms().max(1)),
            (false, false) => inherited.unwrap_or(0),
            (false, true) => 0,
        };
        new_reader.set_oldest_tombstone_ms(stamp);

        // Catalog mutations serialize publication, while the SSTables write lock covers only RAM work.
        let catalog_guard = Arc::clone(&self.catalog_mutex).lock_owned().await;
        let start_opt = match input_ssts.first() {
            Some(first_input) => {
                let ssts = sstables.read().await;
                ssts.iter().position(|s| Arc::ptr_eq(s, first_input))
            }
            None => None,
        };
        let is_contiguous = if let Some(start) = start_opt {
            let ssts = sstables.read().await;
            start + input_ssts.len() <= ssts.len()
                && input_ssts.iter().enumerate().all(|(idx, input)| {
                    ssts.get(start + idx)
                        .is_some_and(|current| Arc::ptr_eq(input, current))
                })
        } else {
            false
        };
        if !is_contiguous {
            tracing::warn!("Compaction aborted: input SSTables are no longer contiguous");
            return Ok(false);
        }
        let insertion_point = start_opt.unwrap_or(0);
        let old_paths: Vec<PathBuf> = input_ssts
            .iter()
            .map(|sst| sst.file_path().to_path_buf())
            .collect();

        let input_count = input_ssts.len();
        let commit = CompactionCommit {
            catalog_guard,
            manifest: self.manifest.clone(),
            witness: merged.witness,
            output_guard,
            sstables: Arc::clone(sstables),
            new_reader,
            input_ssts,
            old_paths,
            insertion_point,
            block_cache: Arc::clone(&self.block_cache),
            pending_delete: self.pending_delete.clone(),
            vfs: Arc::clone(&self.vfs),
            permit,
        };
        // WP-T2: Manifest und Reader-Liste wechseln gemeinsam, auch wenn der Aufrufer
        // verworfen wird. Ohne Store (kein Spawner) läuft der Abschnitt inline.
        match &self.spawner {
            Some(spawner) => spawner
                .run_to_completion(commit.run())
                .await
                .map_err(|e| {
                    contextra_types::ContextraError::Storage(format!(
                        "Compaction commit task failed: {e}"
                    ).into())
                })??,
            None => commit.run().await?,
        }

        tracing::info!(
            "Compaction complete: merged {} SSTables into {:?}",
            input_count,
            output_path
        );

        Ok(true)
    })
    .await
    }

    /// Wählt benachbarte, ähnlich große SSTables aus `ssts` (älteste zuerst).
    pub fn select_compaction_candidates(
        &self,
        ssts: &[Arc<SstableReader>],
    ) -> Option<Vec<Arc<SstableReader>>> {
        let sizes: Vec<u64> = ssts.iter().map(|s| s.metadata().file_size).collect();
        let select = |fits: &dyn Fn(usize, usize) -> bool| {
            super::selection::select_window(
                &sizes,
                self.config.min_sstables_per_tier,
                self.config.size_ratio,
                fits,
            )
        };
        let ages = tombstone_ages(ssts);
        let expired = |fits: &dyn Fn(usize, usize) -> bool| {
            super::selection::select_expired(
                &ages,
                self.due_before_ms(),
                self.snapshot_registry.min_active_seqno(),
                |end| fits(0, end),
            )
            .map(|end| (0, end))
        };
        let within_peak = |start: usize, end: usize| {
            self.config.max_peak_memory_bytes.is_none_or(|limit| {
                ssts.get(start..end)
                    .is_some_and(|w| self.estimate_compaction_peak_bytes(w) <= limit)
            })
        };
        // Passt nichts in die Speichergrenze, bleibt die Auswahl stehen: Der Merge meldet dann
        // `MemoryBudgetExceeded`, statt still nichts zu tun.
        let (start, end) = expired(&within_peak)
            .or_else(|| select(&within_peak))
            .or_else(|| expired(&|_, _| true))
            .or_else(|| select(&|_, _| true))?;
        ssts.get(start..end).map(<[_]>::to_vec)
    }

    fn due_before_ms(&self) -> u64 {
        let deadline_ms =
            u64::try_from(self.config.tombstone_deadline.as_millis()).unwrap_or(u64::MAX);
        self.deadline_clock
            .now_unix_ms()
            .saturating_sub(deadline_ms)
    }

    /// Ob die Frist eine Verdichtung verlangt und kein Snapshot sie aufschiebt.
    pub(crate) fn has_expired(&self, ssts: &[Arc<SstableReader>]) -> bool {
        super::selection::select_expired(
            &tombstone_ages(ssts),
            self.due_before_ms(),
            self.snapshot_registry.min_active_seqno(),
            |_| true,
        )
        .is_some()
    }

    /// Zahl der Tabellen mit überfälligen Löschungen, auch der von einem Snapshot festgehaltenen.
    pub(crate) fn overdue_tables(&self, ssts: &[Arc<SstableReader>]) -> usize {
        let due_before = self.due_before_ms();
        tombstone_ages(ssts)
            .iter()
            .filter(|t| t.oldest_ms != 0 && t.oldest_ms <= due_before)
            .count()
    }

    /// Schätzt den Spitzenbedarf eines Merges. Er liest blockweise und schreibt blockweise;
    /// mit der Datenmenge wachsen nur Index und Bloom-Paare der Ausgabe (`B-586`).
    pub(super) fn estimate_compaction_peak_bytes(&self, candidates: &[Arc<SstableReader>]) -> u64 {
        /// Block, entschlüsselte Kopie und Heap-Eintrag je Strom, auch für die Ausgabe.
        const STREAM_BYTES: u64 = 64 * 1024;
        let (mut file_bytes, mut keys) = (0u64, 0u64);
        for candidate in candidates {
            file_bytes = file_bytes.saturating_add(candidate.metadata().file_size);
            keys = keys.saturating_add(candidate.key_count_bound());
        }
        let streams = (candidates.len() as u64 + 1) * STREAM_BYTES;
        // Index: ein Eintrag von höchstens 128 Byte je Block ab 4 KiB.
        let index = file_bytes / 32;
        // 16 Byte Hash-Paar und knapp 2 Byte Filter je Schlüssel.
        streams
            .saturating_add(index)
            .saturating_add(keys.saturating_mul(18))
    }

    /// Performs a multi-way merge of input SSTables into a single output SSTable.
    ///
    /// During merge:
    /// - Duplicate keys: newest sequence number wins
    /// - Tombstones: removed if `seq_no <= min_snapshot_seq` (no snapshot sees an older version)
    pub async fn merge_sstables(
        &self,
        inputs: &[Arc<SstableReader>],
        output_path: &std::path::Path,
        min_snapshot_seq: u64,
        is_full_compaction: bool,
    ) -> Result<u64> {
        self.merge_sstables_with_cancel(
            inputs,
            output_path,
            min_snapshot_seq,
            is_full_compaction,
            None,
        )
        .await
    }

    /// Performs a multi-way merge with an optional cancellation token.
    pub async fn merge_sstables_with_cancel(
        &self,
        inputs: &[Arc<SstableReader>],
        output_path: &std::path::Path,
        min_snapshot_seq: u64,
        is_full_compaction: bool,
        cancel_token: Option<&tokio_util::sync::CancellationToken>,
    ) -> Result<u64> {
        self.merge_to_witness(
            inputs,
            output_path,
            min_snapshot_seq,
            is_full_compaction,
            cancel_token,
        )
        .await
        .map(|merged| merged.history_floor)
    }

    async fn merge_to_witness(
        &self,
        inputs: &[Arc<SstableReader>],
        output_path: &std::path::Path,
        min_snapshot_seq: u64,
        is_full_compaction: bool,
        cancel_token: Option<&tokio_util::sync::CancellationToken>,
    ) -> Result<MergeOutput> {
        let merge_res = self
            .merge_sstables_inner(
                inputs,
                output_path,
                min_snapshot_seq,
                is_full_compaction,
                cancel_token,
            )
            .await;

        if merge_res.is_err() {
            if let Err(e) = self.vfs.remove_file(output_path) {
                if !matches!(e, contextra_ports::ContextraError::NotFound(_)) {
                    tracing::warn!(
                        "Failed to clean up partial compaction output file {:?}: {}",
                        output_path,
                        e
                    );
                }
            }
        }

        merge_res
    }

    async fn merge_sstables_inner(
        &self,
        inputs: &[Arc<SstableReader>],
        output_path: &std::path::Path,
        min_snapshot_seq: u64,
        is_full_compaction: bool,
        cancel_token: Option<&tokio_util::sync::CancellationToken>,
    ) -> Result<MergeOutput> {
        struct HeapItem {
            key: bytes::Bytes,
            value: bytes::Bytes,
            seq: u64,
            tx: u64,
            source_idx: usize,
        }

        impl PartialEq for HeapItem {
            fn eq(&self, other: &Self) -> bool {
                self.key == other.key
                    && (self.seq & !TOMBSTONE_BIT) == (other.seq & !TOMBSTONE_BIT)
                    && self.source_idx == other.source_idx
            }
        }

        impl Eq for HeapItem {}

        impl PartialOrd for HeapItem {
            fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
                Some(self.cmp(other))
            }
        }

        impl Ord for HeapItem {
            fn cmp(&self, other: &Self) -> std::cmp::Ordering {
                // Reverse key comparison for min-heap (smallest key first)
                match other.key.cmp(&self.key) {
                    std::cmp::Ordering::Equal => {
                        // Max-heap for raw_seq (largest logical seq first)
                        let self_raw = self.seq & !TOMBSTONE_BIT;
                        let other_raw = other.seq & !TOMBSTONE_BIT;
                        self_raw
                            .cmp(&other_raw)
                            .then_with(|| self.source_idx.cmp(&other.source_idx))
                    }
                    ord => ord,
                }
            }
        }

        let mut streams = Vec::new();
        for sst in inputs {
            streams.push(sst.stream().await?);
        }

        let mut heap = std::collections::BinaryHeap::new();
        for (i, stream) in streams.iter_mut().enumerate() {
            if let Some((key, value, seq, tx)) = stream.next_entry().await? {
                heap.push(HeapItem {
                    key,
                    value,
                    seq,
                    tx,
                    source_idx: i,
                });
            }
        }

        let mut builder = SstableBuilder::create_with_vfs(
            output_path,
            self.key_manager.clone(),
            Arc::clone(&self.vfs),
        )
        .await?
        // Seq-Obergrenze der Eingaben erhalten, auch wenn deren Einträge wegfallen.
        .with_max_seq_override(
            inputs
                .iter()
                .map(|sst| sst.metadata().max_seq & !TOMBSTONE_BIT)
                .max()
                .unwrap_or(0),
        );
        let mut last_key: Option<bytes::Bytes> = None;
        let mut floor_emitted = false;
        // ST-00b: Seq der behaltenen Boden-Version des aktuellen Schlüssels und der
        // Verwerf-Horizont. Leser unter dem Horizont könnten eine verworfene Version brauchen.
        let mut floor_version_seq = 0u64;
        let mut history_floor = 0u64;
        // Die Ausgabe trägt noch einen Grabstein oder mehrere Fassungen eines Schlüssels.
        let mut stale = false;
        let mut written_key: Option<bytes::Bytes> = None;
        let mut processed_count = 0;

        // Token-Bucket-State für I/O-Rate-Limiting (WP-4.0 Extraktion)
        let mut io_bucket = crate::io_budget::TokenBucket::new(
            self.config.max_io_bytes_per_second.unwrap_or(0),
            Arc::clone(&self.clock),
        );
        let erase_filter_opt = self.erase_filter.as_ref().and_then(|(gate, collapse)| {
            if gate.is_active() {
                Some(crate::erasure::purge_lsm::build_filter(
                    gate,
                    &Arc::clone(&collapse.read()),
                ))
            } else {
                None
            }
        });
        // Schnappschuss der aktiven Generationen vor der Schleife (`B-599`): Blattsperre fällt
        // sofort vor jedem `.await`.
        let active_gens = self.active_generations.read().clone();

        while let Some(item) = heap.pop() {
            if let Some(ct) = cancel_token {
                if ct.is_cancelled() {
                    return Err(contextra_types::ContextraError::Internal(
                        "Compaction cancelled during merge stream processing".into(),
                    ));
                }
            }

            processed_count += 1;
            if processed_count % self.config.yield_threshold == 0 {
                // PERF-3: System Pressure-Awareness
                // Check pressure_rx at batch boundaries between merge iterations.
                // Critical pressure level triggers a 50ms backpressure sleep delay to reduce NVMe / CPU contention.
                if let Some(ref pressure_rx) = self.pressure_rx {
                    let level = pressure_rx.borrow().pressure_level;
                    if level == crate::system_pressure::PressureLevel::Critical {
                        tracing::warn!("Compaction merge delayed due to Critical system pressure.");
                        tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;
                    } else if level == crate::system_pressure::PressureLevel::Elevated {
                        tracing::debug!("Compaction merge active under Elevated system pressure.");
                    }
                }

                // FIND-STO-002: Budgeted Compaction
                // Apply memory backpressure to prevent Compaction from OOMing the system
                if !self.budget.has_memory_capacity() {
                    let wait_start_nanos = self.clock.monotonic_nanos();
                    let max_wait_nanos =
                        u64::try_from(self.config.max_backpressure_wait.as_nanos())
                            .unwrap_or(u64::MAX);
                    while !self.budget.has_memory_capacity() {
                        let wait_elapsed_nanos = self
                            .clock
                            .monotonic_nanos()
                            .saturating_sub(wait_start_nanos);
                        if wait_elapsed_nanos >= max_wait_nanos {
                            let limit_bytes =
                                self.config.max_memory_bytes.unwrap_or(128 * 1024 * 1024);
                            let used_mb = limit_bytes.div_ceil(1024 * 1024);
                            let limit_mb = limit_bytes.div_ceil(1024 * 1024);
                            tracing::error!(
                                "Compaction aborted: backpressure wait timeout exceeded ({:?}) while memory budget exhausted",
                                self.config.max_backpressure_wait
                            );
                            return Err(contextra_types::ContextraError::MemoryBudgetExceeded {
                                used_mb,
                                limit_mb,
                            });
                        }
                        if let Some(ct) = cancel_token {
                            if ct.is_cancelled() {
                                return Err(contextra_types::ContextraError::Internal(
                                    "Compaction cancelled during memory budget wait".into(),
                                ));
                            }
                        }
                        tracing::warn!("Compaction engine paused due to memory budget exhaustion.");
                        tokio::time::sleep(tokio::time::Duration::from_millis(50)).await;
                    }
                    // Yield after blocking to give other tasks a fair chance
                    tokio::task::yield_now().await;
                }
                // When budget is fine: no yield, just continue — the budget check above
                // already provided cooperative scheduling opportunities via the sleep loop.
            }

            let is_tombstone = (item.seq & TOMBSTONE_BIT) != 0;
            let raw_seq = item.seq & !TOMBSTONE_BIT;

            if last_key.as_ref() != Some(&item.key) {
                floor_emitted = false;
            }

            let mut merged = false;
            let mut failed_merge_keep = false;

            // MergeOperator logic:
            // 1. key_manager MUST be None (encrypted values cannot be merged as raw bytes).
            //    Note: If encryption is enabled (key_manager.is_some()), values are encrypted
            //    ciphertexts and cannot be merged by a raw MergeOperator. Merging is skipped,
            //    preserving existing versions according to standard retention rules.
            // 2. Both current item and next item must be Put entries (not tombstones).
            // 3. Both sequence numbers must be strictly below min_snapshot_seq (no active snapshot
            //    can view the older version independently).
            // 4. No tombstone exists for this key in inputs (tombstone keys are never merged to avoid resurrecting deleted data).
            if let Some(ref merge_op) = self.merge_operator {
                if self.key_manager.is_none() && !is_tombstone && raw_seq < min_snapshot_seq {
                    if let Some(next_item) = heap.peek() {
                        let next_is_same_key = next_item.key == item.key;
                        let next_is_tombstone = (next_item.seq & TOMBSTONE_BIT) != 0;
                        let next_raw_seq = next_item.seq & !TOMBSTONE_BIT;

                        if next_is_same_key
                            && !next_is_tombstone
                            && next_raw_seq < min_snapshot_seq
                            && !heap
                                .iter()
                                .any(|h| h.key == item.key && (h.seq & TOMBSTONE_BIT) != 0)
                        {
                            let start_nanos = self.clock.monotonic_nanos();
                            let merge_res = merge_op.merge(&next_item.value, &item.value);
                            let elapsed_nanos =
                                self.clock.monotonic_nanos().saturating_sub(start_nanos);
                            let timeout_nanos =
                                u64::try_from(self.config.merge_wall_clock_timeout.as_nanos())
                                    .unwrap_or(u64::MAX);

                            let merge_res = if timeout_nanos > 0 && elapsed_nanos > timeout_nanos {
                                Err(contextra_types::ContextraError::Sandbox(
                                    "Merge operator wall-clock timeout exceeded".into(),
                                ))
                            } else {
                                merge_res
                            };

                            // existing_val is older version (next_item), new_val is newer version (item)
                            match merge_res {
                                Ok(merged_val) => {
                                    // Consume next_item from heap and advance its stream
                                    if let Some(popped_next) = heap.pop() {
                                        if let Some((key, value, seq, tx)) =
                                            stream_at(&mut streams, popped_next.source_idx)?
                                                .next_entry()
                                                .await?
                                        {
                                            heap.push(HeapItem {
                                                key,
                                                value,
                                                seq,
                                                tx,
                                                source_idx: popped_next.source_idx,
                                            });
                                        }
                                    }

                                    let merged_bytes = bytes::Bytes::from(merged_val);
                                    let entry_bytes =
                                        (item.key.len() + merged_bytes.len() + 16) as u64;
                                    let skip_erased = erase_filter_opt.as_ref().is_some_and(|f| {
                                        f.decide(item.key.as_ref(), raw_seq, is_tombstone)
                                            == crate::erasure::filter::Decision::Drop
                                    });
                                    let stale_gen =
                                        stale_generation_cutover(&active_gens, &item.key);
                                    let should_gc_old_gen = stale_gen.is_some_and(|cutover_seq| {
                                        is_full_compaction
                                            && cutover_seq.as_u64() <= min_snapshot_seq
                                    });
                                    if should_gc_old_gen {
                                        if let Some(cutover_seq) = stale_gen {
                                            history_floor = history_floor.max(cutover_seq.as_u64());
                                        }
                                    }
                                    if !skip_erased && !should_gc_old_gen {
                                        builder
                                            .add(&item.key, &merged_bytes, item.seq, item.tx)
                                            .await?;
                                        stale |= stale_gen.is_some();
                                        io_bucket.charge(entry_bytes).await;
                                    }

                                    last_key = Some(item.key.clone());
                                    floor_emitted = true;
                                    floor_version_seq = raw_seq;
                                    // Die ältere Version ist im Merge-Ergebnis aufgegangen.
                                    history_floor = history_floor.max(raw_seq);
                                    merged = true;
                                }
                                Err(err) => {
                                    tracing::warn!(
                                        "Merge operator error for key {:?}: {}, retaining both versions (fail-safe)",
                                        item.key,
                                        err
                                    );
                                    failed_merge_keep = true;
                                }
                            }
                        }
                    }
                }
            }

            if !merged {
                // LSM Retention Rule:
                // Keep all versions with raw_seq > min_snapshot_seq (visible to active or future snapshots)
                // PLUS the newest version with raw_seq <= min_snapshot_seq (the "floor" version).
                // All further, older versions for the key below min_snapshot_seq are discarded.
                let keep = if raw_seq > min_snapshot_seq {
                    true
                } else if !floor_emitted {
                    if !failed_merge_keep {
                        floor_emitted = true;
                        floor_version_seq = raw_seq;
                    }
                    true
                } else {
                    history_floor = history_floor.max(floor_version_seq);
                    false
                };

                if keep {
                    // O(1): Bytes::clone is an Arc refcount increment
                    last_key = Some(item.key.clone());

                    // FIND-STO-001: Tombstone-Retention
                    // Only GC tombstones during FULL compaction when no snapshot references them
                    // and no older SSTables outside this compaction round can contain older values.
                    // NOTE: If raw_seq <= min_snapshot_seq and is_full_compaction is true, this tombstone
                    // is the floor version. Every active snapshot sees it, so none sees anything older,
                    // and no older SSTables exist: GC'ing it is safe.
                    let should_gc_tombstone =
                        is_tombstone && is_full_compaction && raw_seq <= min_snapshot_seq;
                    let stale_gen = stale_generation_cutover(&active_gens, &item.key);
                    let should_gc_old_gen = stale_gen.is_some_and(|cutover_seq| {
                        is_full_compaction && cutover_seq.as_u64() <= min_snapshot_seq
                    });
                    let keep_stale_gen = stale_gen.is_some() && !should_gc_old_gen;
                    if should_gc_old_gen {
                        if let Some(cutover_seq) = stale_gen {
                            history_floor = history_floor.max(cutover_seq.as_u64());
                        }
                    }
                    let skip_erased = erase_filter_opt.as_ref().is_some_and(|f| {
                        f.decide(item.key.as_ref(), raw_seq, is_tombstone)
                            == crate::erasure::filter::Decision::Drop
                    });
                    if !should_gc_tombstone && !should_gc_old_gen && !skip_erased {
                        let entry_bytes = (item.key.len() + item.value.len() + 16) as u64; // +16 für Overhead
                        builder
                            .add(&item.key, &item.value, item.seq, item.tx)
                            .await?;
                        stale |= is_tombstone
                            || keep_stale_gen
                            || written_key.as_ref() == Some(&item.key);
                        written_key = Some(item.key.clone());

                        io_bucket.charge(entry_bytes).await;
                    }
                }
            }

            // Immediately fetch the next item from the source stream
            if let Some((key, value, seq, tx)) = stream_at(&mut streams, item.source_idx)?
                .next_entry()
                .await?
            {
                heap.push(HeapItem {
                    key,
                    value,
                    seq,
                    tx,
                    source_idx: item.source_idx,
                });
            }
        }
        let (_metadata, witness) = builder.finish_durable()?;
        Ok(MergeOutput {
            history_floor,
            stale,
            witness,
        })
    }

    /// Freier Name für eine Engine ohne Store, also ohne Vergabe durch das `MANIFEST`.
    fn next_free_sst_path(&self, data_path: &std::path::Path) -> Result<PathBuf> {
        use crate::manifest::v3::{parse_sst_file_name, sst_file_name};
        let names = self.vfs.list_dir(data_path)?;
        let highest = names
            .iter()
            .filter_map(|name| parse_sst_file_name(name))
            .max();
        let next = highest.unwrap_or(0).checked_add(1).ok_or_else(|| {
            contextra_types::ContextraError::Internal("SSTable-Kennungen erschöpft".into())
        })?;
        Ok(data_path.join(sst_file_name(next)))
    }

    /// Runs the background compaction loop.
    ///
    /// Periodically checks if compaction is needed and performs it.
    /// Designed to be spawned via `tokio::spawn`.
    pub async fn run_loop(
        self: Arc<Self>,
        sstables: Arc<crate::lsm::lock_order::OrderedRwLock<Vec<Arc<SstableReader>>>>,
        data_path: PathBuf,
        shutdown: tokio_util::sync::CancellationToken,
    ) {
        // Kurzlebige Prozesse erreichen den ersten Takt nicht: Überfälliges sofort räumen.
        let overdue = self.has_expired(&sstables.read().await);
        if overdue {
            if let Err(error) = self
                .maybe_compact_with_cancel(&sstables, &data_path, Some(&shutdown))
                .await
            {
                tracing::error!(%error, "Fristverdichtung beim Start fehlgeschlagen");
            }
        }
        loop {
            // Check for shutdown signal
            if shutdown.is_cancelled() {
                tracing::info!("Compaction engine received shutdown signal");
                break;
            }

            // Wait for interval OR shutdown signal
            tokio::select! {
                _ = tokio::time::sleep(self.config.check_interval) => {
                    match self.maybe_compact_with_cancel(&sstables, &data_path, Some(&shutdown)).await {
                        Ok(true) => {
                            tracing::debug!("Background compaction cycle completed successfully");
                        }
                        Ok(false) => {
                            tracing::trace!("No compaction needed");
                        }
                        Err(e) => {
                            tracing::error!("Background compaction failed: {}", e);
                        }
                    }
                }
                _ = shutdown.cancelled() => {
                    tracing::info!("Compaction engine shutting down via signal");
                    break;
                }
            }
        }
    }
}

#[cfg(test)]
mod b599_tests {
    use super::*;
    use contextra_types::{CatalogColId, ChunkSlot, CommitSeq, DocKey, GenerationId, TenantId};

    #[test]
    fn stale_generation_cutover_erkennt_nur_alte_datensaetze_und_vektoren() {
        let tenant = TenantId(1);
        let col = CatalogColId(2);
        let cutover = CommitSeq::from_wire(42);
        let mut active = std::collections::BTreeMap::new();
        active.insert((tenant, col), (GenerationId(1), cutover));

        let old_rec = crate::record::record_key(tenant, col, GenerationId(0), ChunkSlot(0));
        let old_vec = crate::record::vector_key(tenant, col, GenerationId(0), ChunkSlot(0));
        let cur_rec = crate::record::record_key(tenant, col, GenerationId(1), ChunkSlot(0));
        let cur_vec = crate::record::vector_key(tenant, col, GenerationId(1), ChunkSlot(0));
        let other_col =
            crate::record::record_key(tenant, CatalogColId(3), GenerationId(0), ChunkSlot(0));
        let manifest =
            crate::record::manifest_key(tenant, col, &DocKey::try_new(b"doc".to_vec()).unwrap());

        assert_eq!(stale_generation_cutover(&active, &old_rec), Some(cutover));
        assert_eq!(stale_generation_cutover(&active, &old_vec), Some(cutover));
        assert_eq!(stale_generation_cutover(&active, &cur_rec), None);
        assert_eq!(stale_generation_cutover(&active, &cur_vec), None);
        assert_eq!(stale_generation_cutover(&active, &other_col), None);
        assert_eq!(stale_generation_cutover(&active, &manifest), None);
    }

    #[test]
    fn active_generations_accessor_shares_state() {
        let engine = CompactionEngine::new(
            CompactionConfig::default(),
            Arc::new(SnapshotRegistry::new()),
            crate::sstable::create_block_cache(1),
            None,
            Arc::new(contextra_ports::ResourceTracker::new(
                contextra_ports::ResourceBudget {
                    memory_limit: 1024 * 1024,
                },
            )),
            None,
        );
        assert!(engine.active_generations().read().is_empty());
        let cutover = CommitSeq::from_wire(9);
        engine
            .active_generations()
            .write()
            .insert((TenantId(1), CatalogColId(1)), (GenerationId(1), cutover));
        assert_eq!(
            engine
                .active_generations()
                .read()
                .get(&(TenantId(1), CatalogColId(1))),
            Some(&(GenerationId(1), cutover))
        );
    }
}
