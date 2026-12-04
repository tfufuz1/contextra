use roaring::RoaringTreemap;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};

use crate::error::Result;
use crate::error::VectorError;
use crate::types::DocId;
use parking_lot::{Mutex, RwLock};

use super::arena::HnswArena;
use super::config::HnswConfig;
use super::sq8_bias::Sq8Bias;
use crate::distance::{DistanceKernel, ScalarKernel};

/// Sentinel-Wert für ungültigen / nicht gesetzten Entry-Point in HNSW.
pub const SENTINEL_NO_ENTRY_POINT: u32 = u32::MAX;

/// Standard-Löschanteil (0.10 = 10 % gelöschte Knoten), ab dem ein Rebuild getriggert wird.
pub const HNSW_REBUILD_DELETION_RATIO: f64 = 0.10;

/// Default-Seed für die deterministische HNSW-Ebenenzuweisung (wie in hnswlib üblich).
pub const DEFAULT_LAYER_SEED: u64 = 100;

#[derive(Debug, Clone)]
pub enum VectorData {
    /// Standard 32-bit floating point vectors.
    F32(Vec<f32>),
    /// 8-bit quantized vectors (SQ8).
    U8(Vec<u8>),
}

/// A node in the HNSW graph.
#[derive(Debug)]
pub struct HnswNode {
    pub(crate) doc_id: DocId,
    pub(crate) vector: VectorData,
    pub(crate) max_layer: usize,
    pub(crate) committed_tx: u64,
}

/// Search candidate.
#[derive(Clone, Copy, Debug)]
pub struct Candidate {
    pub index: usize,
    pub distance: f32,
}

impl PartialEq for Candidate {
    fn eq(&self, other: &Self) -> bool {
        self.distance == other.distance
    }
}
impl Eq for Candidate {}

impl PartialOrd for Candidate {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for Candidate {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.distance.total_cmp(&other.distance)
    }
}

pub struct RebuildGuard<'a>(pub &'a AtomicBool, pub &'a parking_lot::Condvar);

impl<'a> Drop for RebuildGuard<'a> {
    fn drop(&mut self) {
        // NOTE: SeqCst guarantees all threads observing rebuilding flag observe completed rebuild state.
        self.0.store(false, Ordering::SeqCst);
        self.1.notify_all();
    }
}

pub struct SnapshotPinGuard<'a>(pub &'a HnswIndexCore, u64);

impl<'a> SnapshotPinGuard<'a> {
    pub(super) fn new(core: &'a HnswIndexCore, seq_no: u64) -> Self {
        core.cold.seq_log.write().pin_snapshot(seq_no);
        Self(core, seq_no)
    }
}

impl<'a> Drop for SnapshotPinGuard<'a> {
    fn drop(&mut self) {
        self.0.cold.seq_log.write().unpin_snapshot(self.1);
    }
}

/// Generic HNSW (Hierarchical Navigable Small World) vector index parameterized by distance kernel.
pub struct GenericHnswIndex<K: DistanceKernel = ScalarKernel> {
    pub(crate) inner: std::sync::Arc<HnswIndexCore>,
    pub(super) _kernel: std::marker::PhantomData<K>,
}

/// The default HNSW vector index using the scalar reference distance kernel.
pub type HnswIndex = GenericHnswIndex<ScalarKernel>;

/// Marks a multi-step graph mutation as requiring repair if dropped before `finish`.
pub struct MutationGuard<'a> {
    needs_repair: &'a AtomicBool,
    finished: bool,
}

impl<'a> MutationGuard<'a> {
    /// Starts a mutation guard.
    #[must_use]
    pub fn new(needs_repair: &'a AtomicBool) -> Self {
        Self {
            needs_repair,
            finished: false,
        }
    }

    /// Successfully finishes the mutation.
    pub fn finish(mut self) {
        self.finished = true;
    }
}

impl Drop for MutationGuard<'_> {
    fn drop(&mut self) {
        if !self.finished {
            self.needs_repair.store(true, Ordering::Release);
        }
    }
}

/// WP-V4 RCU-Entwurf & Stopp-Punkt (D-15 / INV-VEC-ZEROIZE-1):
/// - Ziel war `nodes: RwLock<Arc<CoreSnapshot>>` (RCU ohne `arc-swap`).
/// - Konfliktstelle: `HnswNode` trägt `vector: VectorData` (Klartext-Payload). Liegt die Payload
///   im geteilten `Arc<CoreSnapshot>`, hält ein Leser mit altem `Arc` die ungenullten Vektorbytes
///   über den Abschluss von `delete`/`erase` hinaus im RAM; ein In-Place-Zeroize bei
///   `strong_count > 1` ist unter `#![forbid(unsafe_code)]` ohne Lock nicht möglich.
///   Liegt die Payload stattdessen außerhalb in einem globalen `RwLock<Vec<VectorData>>`, bleibt
///   dieselbe Schreib-/Lese-Konkurrenz bestehen; ein `RwLock` pro Knoten erzeugt Millionen
///   Lock-Zugriffe im Such-Hot-Path.
/// - Ergebnis: WP-V4 am definierten Stopp-Punkt gestoppt („blockiert durch Invariante").
/// - Alternativvorschlag: Chunked-Payload-Arena (feste Chunks à N Slots mit je eigenem `RwLock`,
///   sodass `insert` nur den letzten Chunk und `delete` nur den Ziel-Chunk sofort nullt).
///
/// Lock-Akquisitionsordnung (strikt einhalten, um Deadlocks zu vermeiden):
///
/// `L1` `cold.save_mutex`
/// -> `L2` `hot.write_mutex`
/// -> `L2a` `hot.layout_lock`
/// -> `L3` `hot.nodes`
/// -> `L4` `hot.doc_to_node`
/// -> `L5` `cold.deleted_nodes`
/// -> `L6` `cold.mmap_index`
/// -> `L7` `cold.quantizer` / `cold.sq8_bias` / `cold.seq_log` / `cold.erased_docs` (Blatt-Locks)
/// -> `L8` `hot.arena` (`offsets` -> `capacities` -> `count_offsets` -> `counts` -> `arena`)
/// -> `L9` `cold.clock` / `cold.metrics_sink` / `cold.traversal_tracker` (Blatt-Locks; vor Callback-Aufruf klonen/droppen)
#[repr(align(64))]
pub struct HnswHotCore {
    pub nodes: RwLock<Vec<HnswNode>>,
    #[cfg(not(feature = "docid-128"))]
    pub doc_to_node: RwLock<BTreeMap<u64, usize>>,
    #[cfg(feature = "docid-128")]
    pub doc_to_node: RwLock<BTreeMap<u128, usize>>,
    pub entry_point: AtomicU32,
    pub ram_entry_point: AtomicU32,
    pub max_layer: AtomicU64,
    pub ml: f64,
    pub layer_seed: AtomicU64,
    pub deleted_count: AtomicU64,
    pub write_mutex: Mutex<()>,
    pub last_tx_id: AtomicU64,
    pub rebuilding: AtomicBool,
    pub rebuild_condvar: parking_lot::Condvar,
    pub rebuild_mutex: Mutex<()>,
    /// Wird bei einer abgebrochenen mehrstufigen Graphmutation gesetzt.
    pub needs_repair: AtomicBool,
    /// Guards the meaning of node indices (N9-VECTOR-2). Searches hold it shared from entry point
    /// selection to result assembly; whatever renumbers nodes (rebuild swap, mmap load or removal)
    /// holds it exclusively. Rank: after `write_mutex`, before `nodes`. Never acquired recursively.
    pub(crate) layout_lock: RwLock<()>,
    /// Test seam: runs once between graph traversal and result assembly of a filtered search.
    #[cfg(test)]
    pub(crate) after_traversal_hook: Mutex<Option<Box<dyn FnOnce() + Send>>>,
    /// Test seam: runs once while a search holds its read guards, before graph traversal.
    #[cfg(test)]
    pub(crate) before_traversal_hook: Mutex<Option<Box<dyn FnOnce() + Send>>>,
    pub arena: HnswArena,
}

impl HnswIndexCore {
    /// Sets the random seed used for HNSW layer selection during insertions.
    pub fn set_layer_seed(&self, seed: u64) {
        // NOTE: Relaxed ordering is sufficient for independent pseudo-random seed updates.
        self.hot.layer_seed.store(seed, Ordering::Relaxed);
    }

    /// Returns the metrics sink.
    pub fn metrics_sink(&self) -> std::sync::Arc<dyn crate::types::MetricsSink> {
        self.cold.metrics_sink.read().clone()
    }

    /// Sets the metrics sink.
    pub fn set_metrics_sink(&self, sink: std::sync::Arc<dyn crate::types::MetricsSink>) {
        *self.cold.metrics_sink.write() = sink;
    }

    /// Returns the clock instance used by this index.
    pub fn clock(&self) -> std::sync::Arc<dyn crate::types::Clock> {
        self.cold.clock.read().clone()
    }

    /// Sets the clock instance.
    pub fn set_clock(&self, clock: std::sync::Arc<dyn crate::types::Clock>) {
        *self.cold.clock.write() = clock;
    }
}

impl HnswHotCore {
    #[inline]
    pub fn get_entry_point(&self) -> Option<usize> {
        // NOTE: Acquire ensures visibility of nodes and layers created prior to publishing entry point.
        let ep = self.entry_point.load(Ordering::Acquire);
        if ep == SENTINEL_NO_ENTRY_POINT {
            None
        } else {
            Some(ep as usize)
        }
    }

    #[inline]
    pub fn set_entry_point(&self, ep: Option<usize>) {
        let val = ep
            .and_then(|idx| u32::try_from(idx).ok())
            .unwrap_or(SENTINEL_NO_ENTRY_POINT);
        // NOTE: Release ensures node connections and memory are fully visible before entry point is published.
        self.entry_point.store(val, Ordering::Release);
    }

    #[inline]
    pub fn get_ram_entry_point(&self) -> Option<usize> {
        // NOTE: Acquire ensures visibility of RAM nodes linked before entry point publication.
        let ep = self.ram_entry_point.load(Ordering::Acquire);
        if ep == SENTINEL_NO_ENTRY_POINT {
            None
        } else {
            Some(ep as usize)
        }
    }

    #[cfg(test)]
    pub(crate) fn run_before_traversal_hook(&self) {
        let hook = self.before_traversal_hook.lock().take();
        if let Some(hook) = hook {
            hook();
        }
    }

    #[inline]
    pub fn set_ram_entry_point(&self, ep: Option<usize>) {
        let val = ep
            .and_then(|idx| u32::try_from(idx).ok())
            .unwrap_or(SENTINEL_NO_ENTRY_POINT);
        // NOTE: Release synchronizes RAM node initialization with concurrent readers.
        self.ram_entry_point.store(val, Ordering::Release);
    }

    pub fn get_ram_node_connections(&self, ram_idx: usize, layer: usize, m: usize) -> Vec<u32> {
        self.arena.get_ram_node_connections(ram_idx, layer, m)
    }
}

pub struct HnswColdCore {
    pub config: HnswConfig,
    pub validation_error: Option<String>,
    pub tx_buffer: super::staging::VectorTxBuffer,
    pub quantizer: RwLock<Option<crate::quantize::ScalarQuantizer>>,
    pub sq8_bias: RwLock<Sq8Bias>,
    pub mmap_index: RwLock<Option<crate::persistence::MmapIndex>>,
    /// Durability-Zustand (INV-VEC-FSYNC-1): vergiftet nach fsync/rename-Fehler.
    pub durability: crate::persistence::durable::DurabilityState,
    /// Serialisiert parallele `save`-Aufrufe (Lock-Rang L1, vor `write_mutex`).
    pub save_mutex: Mutex<()>,
    pub seq_log: RwLock<crate::hnsw::seq_log::SequenceLog>,
    pub rebuild_count: AtomicU64,
    pub visited_dead_nodes: AtomicU64,
    pub deleted_nodes: RwLock<RoaringTreemap>,
    /// Document-level erase mask. Arc swapping keeps the search hot path read-only.
    pub erased_docs: RwLock<std::sync::Arc<std::collections::BTreeSet<DocId>>>,
    pub compute_pool: crate::compute_pool::ComputePool,
    pub rng: std::sync::Arc<dyn crate::types::Rng>,
    pub clock: RwLock<std::sync::Arc<dyn crate::types::Clock>>,
    pub metrics_sink: RwLock<std::sync::Arc<dyn crate::types::MetricsSink>>,
    pub last_rebuild_nanos: AtomicU64,
    pub consecutive_rapid_rebuilds: AtomicU32,
    #[cfg(feature = "partial-index-rebuild")]
    pub traversal_tracker: Option<RwLock<crate::partial_rebuild::TraversalTracker>>,
    #[cfg(test)]
    pub fault_injection_insert_target: AtomicU64,
    #[cfg(test)]
    pub fault_injection_insert_count: AtomicU64,
}

/// The core implementation of the HNSW index.
pub struct HnswIndexCore {
    pub hot: HnswHotCore,
    pub cold: HnswColdCore,
}

#[derive(Debug, Clone, PartialEq)]
pub enum RebuildStatus {
    /// Kein Rebuild läuft oder geplant.
    Idle,
    /// Rebuild läuft gerade im Hintergrund.
    Running,
    /// Rebuild wurde getriggert, startet bald.
    Pending,
}

/// Result of a persistent document erasure operation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErasureReceipt {
    pub generation: u64,
    pub ram_zeroized: bool,
    pub on_disk_rewritten: bool,
}

impl HnswIndex {
    /// Creates a new HNSW index with explicit random number generator and clock injection for full determinism (B11).
    pub fn try_new_with_rng_and_clock(
        config: HnswConfig,
        rng: std::sync::Arc<dyn crate::types::Rng>,
        clock: std::sync::Arc<dyn crate::types::Clock>,
    ) -> Result<Self> {
        config.validate()?;
        let compute_pool = config.compute_pool.clone().unwrap_or_default();
        let ml = 1.0 / (config.m as f64).ln();
        #[cfg(feature = "partial-index-rebuild")]
        let partial_rebuild_config = config.partial_rebuild_config.clone();

        Ok(Self {
            _kernel: std::marker::PhantomData,
            inner: std::sync::Arc::new(HnswIndexCore {
                hot: HnswHotCore {
                    nodes: RwLock::new(Vec::new()),
                    doc_to_node: RwLock::new(BTreeMap::new()),
                    entry_point: AtomicU32::new(SENTINEL_NO_ENTRY_POINT),
                    ram_entry_point: AtomicU32::new(SENTINEL_NO_ENTRY_POINT),
                    max_layer: AtomicU64::new(0),
                    ml,
                    layer_seed: AtomicU64::new(DEFAULT_LAYER_SEED),
                    deleted_count: AtomicU64::new(0),
                    write_mutex: Mutex::new(()),
                    last_tx_id: AtomicU64::new(0),
                    rebuilding: AtomicBool::new(false),
                    rebuild_condvar: parking_lot::Condvar::new(),
                    rebuild_mutex: Mutex::new(()),
                    layout_lock: RwLock::new(()),
                    #[cfg(test)]
                    after_traversal_hook: Mutex::new(None),
                    #[cfg(test)]
                    before_traversal_hook: Mutex::new(None),
                    needs_repair: AtomicBool::new(false),
                    arena: HnswArena::new(),
                },
                cold: HnswColdCore {
                    config,
                    validation_error: None,
                    tx_buffer: super::staging::VectorTxBuffer::new(),
                    quantizer: RwLock::new(None),
                    sq8_bias: RwLock::new(Sq8Bias::default()),
                    mmap_index: RwLock::new(None),
                    durability: crate::persistence::durable::DurabilityState::new(),
                    save_mutex: Mutex::new(()),
                    seq_log: RwLock::new(crate::hnsw::seq_log::SequenceLog::new()),
                    rebuild_count: AtomicU64::new(0),
                    visited_dead_nodes: AtomicU64::new(0),
                    deleted_nodes: RwLock::new(RoaringTreemap::new()),
                    erased_docs: RwLock::new(
                        std::sync::Arc::new(std::collections::BTreeSet::new()),
                    ),
                    compute_pool,
                    rng,
                    clock: RwLock::new(clock),
                    metrics_sink: RwLock::new(std::sync::Arc::new(crate::types::NoopMetricsSink)),
                    last_rebuild_nanos: AtomicU64::new(0),
                    consecutive_rapid_rebuilds: AtomicU32::new(0),
                    #[cfg(feature = "partial-index-rebuild")]
                    traversal_tracker: if partial_rebuild_config.traversal_window > 0 {
                        Some(RwLock::new(crate::partial_rebuild::TraversalTracker::new(
                            partial_rebuild_config,
                        )))
                    } else {
                        None
                    },
                    #[cfg(test)]
                    fault_injection_insert_target: AtomicU64::new(0),
                    #[cfg(test)]
                    fault_injection_insert_count: AtomicU64::new(0),
                },
            }),
        })
    }

    /// Creates a new HNSW index with an explicit random number generator for deterministic testing or custom seeding.
    ///
    /// Uses [`MonotonicCounterClock`] by default (never `SystemTime`).
    pub fn try_new_with_rng(
        config: HnswConfig,
        rng: std::sync::Arc<dyn crate::types::Rng>,
    ) -> Result<Self> {
        let clock = std::sync::Arc::new(super::clock::MonotonicCounterClock::default());
        Self::try_new_with_rng_and_clock(config, rng, clock)
    }

    /// Creates a new HNSW index, validating configuration upfront.
    ///
    /// Uses an internal, non-cryptographic, reproducible default RNG seeded with `DEFAULT_LAYER_SEED`
    /// and a deterministic [`MonotonicCounterClock`].
    pub fn try_new(config: HnswConfig) -> Result<Self> {
        let rng = std::sync::Arc::new(crate::types::SeededRng::new(DEFAULT_LAYER_SEED));
        Self::try_new_with_rng(config, rng)
    }

    /// Creates a new HNSW index.
    #[deprecated(
        note = "Nutze try_new() für sofortige Fehlererkennung — new() versteckt Konfigurationsfehler bis zum ersten insert()/search()"
    )]
    pub fn new(config: HnswConfig) -> Self {
        let validation_error = config.validate().err().map(|e| e.to_string());
        let compute_pool = config.compute_pool.clone().unwrap_or_default();
        let ml = 1.0 / (config.m as f64).ln();
        let rng: std::sync::Arc<dyn crate::types::Rng> =
            std::sync::Arc::new(crate::types::SeededRng::new(DEFAULT_LAYER_SEED));
        let clock: std::sync::Arc<dyn crate::types::Clock> =
            std::sync::Arc::new(super::clock::MonotonicCounterClock::default());
        #[cfg(feature = "partial-index-rebuild")]
        let partial_rebuild_config = config.partial_rebuild_config.clone();

        Self {
            _kernel: std::marker::PhantomData,
            inner: std::sync::Arc::new(HnswIndexCore {
                hot: HnswHotCore {
                    nodes: RwLock::new(Vec::new()),
                    doc_to_node: RwLock::new(BTreeMap::new()),
                    entry_point: AtomicU32::new(SENTINEL_NO_ENTRY_POINT),
                    ram_entry_point: AtomicU32::new(SENTINEL_NO_ENTRY_POINT),
                    max_layer: AtomicU64::new(0),
                    ml,
                    layer_seed: AtomicU64::new(DEFAULT_LAYER_SEED),
                    deleted_count: AtomicU64::new(0),
                    write_mutex: Mutex::new(()),
                    last_tx_id: AtomicU64::new(0),
                    rebuilding: AtomicBool::new(false),
                    rebuild_condvar: parking_lot::Condvar::new(),
                    rebuild_mutex: Mutex::new(()),
                    layout_lock: RwLock::new(()),
                    #[cfg(test)]
                    after_traversal_hook: Mutex::new(None),
                    #[cfg(test)]
                    before_traversal_hook: Mutex::new(None),
                    needs_repair: AtomicBool::new(false),
                    arena: HnswArena::new(),
                },
                cold: HnswColdCore {
                    config,
                    validation_error,
                    tx_buffer: super::staging::VectorTxBuffer::new(),
                    quantizer: RwLock::new(None),
                    sq8_bias: RwLock::new(Sq8Bias::default()),
                    mmap_index: RwLock::new(None),
                    durability: crate::persistence::durable::DurabilityState::new(),
                    save_mutex: Mutex::new(()),
                    seq_log: RwLock::new(crate::hnsw::seq_log::SequenceLog::new()),
                    rebuild_count: AtomicU64::new(0),
                    visited_dead_nodes: AtomicU64::new(0),
                    deleted_nodes: RwLock::new(RoaringTreemap::new()),
                    erased_docs: RwLock::new(
                        std::sync::Arc::new(std::collections::BTreeSet::new()),
                    ),
                    compute_pool,
                    rng,
                    clock: RwLock::new(clock),
                    metrics_sink: RwLock::new(std::sync::Arc::new(crate::types::NoopMetricsSink)),
                    last_rebuild_nanos: AtomicU64::new(0),
                    consecutive_rapid_rebuilds: AtomicU32::new(0),
                    #[cfg(feature = "partial-index-rebuild")]
                    traversal_tracker: if partial_rebuild_config.traversal_window > 0 {
                        Some(RwLock::new(crate::partial_rebuild::TraversalTracker::new(
                            partial_rebuild_config,
                        )))
                    } else {
                        None
                    },
                    #[cfg(test)]
                    fault_injection_insert_target: AtomicU64::new(0),
                    #[cfg(test)]
                    fault_injection_insert_count: AtomicU64::new(0),
                },
            }),
        }
    }

    /// Sets the target insertion count for simulating compute_insert fault injection in tests.
    #[cfg(test)]
    pub fn set_fault_injection_insert_target(&self, target: u64) {
        self.inner
            .cold
            .fault_injection_insert_target
            .store(target, Ordering::SeqCst);
        self.inner
            .cold
            .fault_injection_insert_count
            .store(0, Ordering::SeqCst);
    }

    /// Returns a snapshot clone of the current quantizer if trained.
    pub fn quantizer(&self) -> Option<crate::quantize::ScalarQuantizer> {
        self.inner.cold.quantizer.read().clone()
    }

    /// Returns the calibrated SQ8 quantization bias statistics.
    pub fn sq8_bias(&self) -> Sq8Bias {
        *self.inner.cold.sq8_bias.read()
    }

    /// Returns the metrics sink.
    pub fn metrics_sink(&self) -> std::sync::Arc<dyn crate::types::MetricsSink> {
        self.inner.metrics_sink()
    }

    /// Sets the metrics sink.
    pub fn set_metrics_sink(&self, sink: std::sync::Arc<dyn crate::types::MetricsSink>) {
        self.inner.set_metrics_sink(sink);
    }

    /// Builder method to set the metrics sink.
    pub fn with_metrics_sink(self, sink: std::sync::Arc<dyn crate::types::MetricsSink>) -> Self {
        self.set_metrics_sink(sink);
        self
    }

    /// Sets the clock instance.
    pub fn set_clock(&self, clock: std::sync::Arc<dyn crate::types::Clock>) {
        self.inner.set_clock(clock);
    }

    /// Builder method to set the clock port.
    pub fn with_clock(self, clock: std::sync::Arc<dyn crate::types::Clock>) -> Self {
        self.set_clock(clock);
        self
    }

    /// Sets the random seed used for HNSW layer selection during insertions.
    pub fn set_layer_seed(&self, seed: u64) {
        self.inner.set_layer_seed(seed);
    }

    pub fn deleted_ratio(&self) -> f64 {
        self.inner.deleted_ratio()
    }

    pub fn rebuild_count(&self) -> u64 {
        self.inner.rebuild_count()
    }

    pub fn visited_dead_nodes(&self) -> u64 {
        self.inner.visited_dead_nodes()
    }

    pub fn connectivity_score(&self) -> f64 {
        self.inner.connectivity_score()
    }

    pub fn check_connectivity(&self) -> crate::error::Result<()> {
        self.inner.check_connectivity()
    }

    pub fn is_rebuild_required(&self) -> bool {
        self.inner.is_rebuild_required()
    }

    pub fn rebuild(&self) -> Result<()> {
        self.inner.rebuild()
    }

    pub fn rebuild_sync(&self) -> Result<()> {
        self.inner.rebuild_sync()
    }

    /// `true`, wenn eine vorherige mehrstufige Mutation abgebrochen wurde.
    pub fn needs_repair(&self) -> bool {
        self.inner.hot.needs_repair.load(Ordering::Acquire)
    }

    /// Marks the index as needing repair.
    pub fn mark_needs_repair(&self) {
        self.inner.hot.needs_repair.store(true, Ordering::Release);
    }

    /// Marks a document erased in RAM.
    pub fn erase(&self, doc_id: DocId) -> Result<bool> {
        self.remove(doc_id)
    }

    /// Erases a document and rewrites the persistent snapshot without erased entries.
    pub fn erase_and_persist(
        &self,
        doc_id: DocId,
        path: impl AsRef<std::path::Path>,
    ) -> Result<ErasureReceipt> {
        let ram_zeroized = self.remove(doc_id)?;
        self.save(path.as_ref())?;
        Ok(ErasureReceipt {
            generation: self.inner.hot.last_tx_id.load(Ordering::Acquire),
            ram_zeroized,
            on_disk_rewritten: true,
        })
    }

    /// Rebuilds and clears the structural repair marker on success.
    pub fn repair(&self) -> Result<()> {
        self.inner.rebuild_sync()?;
        self.inner.hot.needs_repair.store(false, Ordering::Release);
        Ok(())
    }

    pub fn rebuild_region(&self, region_node_ids: Vec<u64>) -> Result<()> {
        self.inner.rebuild_region(region_node_ids)
    }

    pub fn rebuild_region_sync(&self, region_node_ids: Vec<u64>) -> Result<()> {
        self.inner.rebuild_region_sync(region_node_ids)
    }

    #[cfg(feature = "partial-index-rebuild")]
    pub fn check_and_trigger_partial_rebuild(&self) {
        let Some(ref tracker_lock) = self.inner.cold.traversal_tracker else {
            return;
        };
        #[allow(clippy::cast_possible_truncation)] // Verhältnis in [0,1]; f32-Präzision genügt
        let global_tombstone_ratio = self.deleted_ratio() as f32;
        let tracker = tracker_lock.read();

        let mut tombstone_map = BTreeMap::new();
        let total_nodes = self.inner.hot.nodes.read().len();
        let deleted_guard = self.inner.cold.deleted_nodes.read();

        for i in 0..total_nodes {
            let id = i as u64;
            tombstone_map.insert(id, deleted_guard.contains(id));
        }

        let regions = crate::partial_rebuild::should_trigger_partial_rebuild(
            &tracker,
            &tombstone_map,
            global_tombstone_ratio,
            &self.inner.cold.config.partial_rebuild_config,
        );

        if let Some(region_node_ids) = regions {
            let inner = std::sync::Arc::clone(&self.inner);
            self.inner.cold.compute_pool.execute(move || {
                let res = inner.rebuild_region_sync(region_node_ids);
                if let Err(ref e) = res {
                    tracing::error!("Failed local partial rebuild: {}", e);
                }
            });
        }
    }

    pub fn compact_seq_log(&self, min_active_seqno: u64) {
        self.inner.cold.seq_log.write().compact(min_active_seqno);
    }

    pub fn pin_snapshot(&self, seq_no: u64) {
        self.inner.cold.seq_log.write().pin_snapshot(seq_no);
    }

    pub fn unpin_snapshot(&self, seq_no: u64) {
        self.inner.cold.seq_log.write().unpin_snapshot(seq_no);
    }

    /// Gibt den aktuellen globalen Entry-Point-Knotenindex zurück (falls vorhanden).
    pub fn entry_point(&self) -> Option<usize> {
        self.inner.hot.get_entry_point()
    }

    /// Gibt den internen Knotenindex für eine `DocId` zurück (falls vorhanden und nicht gelöscht).
    pub fn node_idx_for_doc(&self, doc_id: DocId) -> Option<usize> {
        let map = self.inner.hot.doc_to_node.read();
        let deleted = self.inner.cold.deleted_nodes.read();
        map.get(&doc_id.inner())
            .copied()
            .filter(|&idx| !deleted.contains(idx as u64))
    }

    /// Gibt die Layer-0-Verbindungen für einen Knotenindex zurück.
    pub fn layer0_connections(&self, node_idx: usize) -> Vec<u32> {
        let mmap_count = self
            .inner
            .cold
            .mmap_index
            .read()
            .as_ref()
            .and_then(|m| usize::try_from(m.header().node_count()).ok())
            .unwrap_or(0);
        let m = self.inner.cold.config.m;
        if node_idx < mmap_count {
            let mmap_guard = self.inner.cold.mmap_index.read();
            if let Some(mmap) = mmap_guard.as_ref() {
                if let Ok(rec) = mmap.get_node_record(node_idx) {
                    mmap.get_connections(&rec, 0).unwrap_or_default()
                } else {
                    Vec::new()
                }
            } else {
                Vec::new()
            }
        } else {
            let ram_idx = node_idx - mmap_count;
            self.inner.hot.arena.get_ram_node_connections(ram_idx, 0, m)
        }
    }

    pub fn all_doc_ids_from_map(&self) -> Vec<DocId> {
        let map = self.inner.hot.doc_to_node.read();
        let deleted = self.inner.cold.deleted_nodes.read();
        map.iter()
            .filter(|(&_doc_id_raw, &node_idx)| !deleted.contains(node_idx as u64))
            .map(|(&doc_id_raw, _)| DocId::new(doc_id_raw))
            .collect()
    }

    /// Returns all non-deleted document IDs and their assigned HNSW max layers.
    pub fn all_doc_ids_and_layers(&self) -> Vec<(DocId, usize)> {
        let nodes = self.inner.hot.nodes.read();
        let map = self.inner.hot.doc_to_node.read();
        let deleted = self.inner.cold.deleted_nodes.read();
        let mut list: Vec<(DocId, usize)> = map
            .iter()
            .filter_map(|(&doc_id_raw, &node_idx)| {
                if deleted.contains(node_idx as u64) {
                    None
                } else {
                    nodes
                        .get(node_idx)
                        .map(|n| (DocId::new(doc_id_raw), n.max_layer))
                }
            })
            .collect();
        list.sort_by_key(|(id, _)| id.inner());
        list
    }

    pub fn trigger_rebuild_async(&self) {
        if self.is_rebuild_required() {
            let inner = std::sync::Arc::clone(&self.inner);
            self.inner.cold.compute_pool.execute(move || {
                let res = inner.rebuild_sync();
                if let Err(ref e) = res {
                    tracing::error!("Failed to rebuild HNSW index: {}", e);
                }
            });
        }
    }

    /// Returns the clock instance used by this index.
    pub fn clock(&self) -> std::sync::Arc<dyn crate::types::Clock> {
        self.inner.clock()
    }

    pub fn rebuild_status(&self) -> RebuildStatus {
        self.inner.rebuild_status()
    }

    pub fn wait_for_rebuild_blocking(
        &self,
        timeout: std::time::Duration,
        clock: &dyn crate::types::Clock,
    ) -> bool {
        self.inner.wait_for_rebuild_blocking(timeout, clock)
    }

    pub fn wait_for_rebuild(&self) -> bool {
        self.inner.wait_for_rebuild()
    }

    pub fn wait_for_rebuild_with_timeout(&self, timeout: std::time::Duration) -> bool {
        self.inner.wait_for_rebuild_with_timeout(timeout)
    }

    pub fn load_mmap_sync(&self, path: impl AsRef<std::path::Path>) -> Result<()> {
        let path = path.as_ref();
        // Verwaiste Temp-Dateien eines abgestürzten Saves aufräumen. Best Effort: ein Fehler
        // beim Aufräumen darf das Laden einer intakten Datei nicht verhindern.
        if let (Some(dir), Some(name)) = (
            path.parent().filter(|p| !p.as_os_str().is_empty()),
            path.file_name().and_then(|n| n.to_str()),
        ) {
            if let Err(e) = crate::persistence::durable::sweep_stale_tmp(dir, name) {
                tracing::warn!(error = %e, "sweep of stale HNSW tmp files failed");
            }
        }
        let mmap_index = crate::persistence::MmapIndex::open(path)?;
        self.load_mmap_from_instance(mmap_index)
    }

    pub fn load_mmap(&self, path: impl AsRef<std::path::Path>) -> Result<()> {
        self.load_mmap_sync(path)
    }

    pub(crate) fn load_mmap_from_instance(
        &self,
        mmap_index: crate::persistence::MmapIndex,
    ) -> Result<()> {
        let ep = usize::try_from(mmap_index.header().entry_point()).ok();

        let max_layer = if let Some(e) = ep {
            let record = mmap_index.get_node_record(e)?;
            record.max_layer as u64
        } else {
            0
        };

        let _layout = self.inner.hot.layout_lock.write();
        {
            self.inner.hot.set_entry_point(ep);
            self.inner.hot.set_ram_entry_point(None);
            self.inner.hot.max_layer.store(max_layer, Ordering::SeqCst);
        }

        *self.inner.cold.sq8_bias.write() = mmap_index.header().sq8_bias();

        if mmap_index.header().is_quantized() {
            let dim = self.inner.cold.config.dimension;
            let header = &mmap_index.header();

            let mut mins = Vec::new();
            let mut maxes = Vec::new();

            if header.version() >= crate::persistence::HNSW_VERSION_V2
                && header.quant_calibration_offset() > 0
                && header.quant_calibration_len() as usize >= dim * 4 * 2
            {
                let offset = crate::casting::u64_to_usize(header.quant_calibration_offset())?;
                let half_bytes = dim
                    .checked_mul(4)
                    .ok_or_else(|| VectorError::Io("Calibration size overflow".into()))?;
                let total_bytes = half_bytes
                    .checked_mul(2)
                    .ok_or_else(|| VectorError::Io("Calibration size overflow".into()))?;
                let cal_bytes = mmap_index
                    .bytes()
                    .get(offset..offset.saturating_add(total_bytes))
                    .ok_or_else(|| VectorError::Io("Calibration segment out of bounds".into()))?;
                let (mins_bytes, maxes_bytes) =
                    cal_bytes.split_at_checked(half_bytes).ok_or_else(|| {
                        VectorError::Io("Calibration segment split out of bounds".into())
                    })?;

                for chunk in mins_bytes.chunks_exact(4) {
                    let arr: [u8; 4] = chunk
                        .try_into()
                        .map_err(|_| VectorError::Io("Invalid calibration min float".into()))?;
                    mins.push(f32::from_le_bytes(arr));
                }
                for chunk in maxes_bytes.chunks_exact(4) {
                    let arr: [u8; 4] = chunk
                        .try_into()
                        .map_err(|_| VectorError::Io("Invalid calibration max float".into()))?;
                    maxes.push(f32::from_le_bytes(arr));
                }
            } else {
                let q_min = header.q_min();
                let q_max = header.q_max();
                mins = vec![q_min; dim];
                maxes = vec![q_max; dim];
            }

            let mut scales = Vec::with_capacity(dim);
            let mut inv_scales = Vec::with_capacity(dim);

            for (&min_v, &max_v) in mins.iter().zip(maxes.iter()) {
                let mut range = max_v - min_v;
                if range.abs() < f32::EPSILON {
                    range = 1e-6;
                }
                scales.push(255.0 / range);
                inv_scales.push(range / 255.0);
            }

            let mut q_guard = self.inner.cold.quantizer.write();
            *q_guard = Some(crate::quantize::ScalarQuantizer {
                mins,
                maxes,
                scales,
                inv_scales,
                dimension: dim,
                total_queries: AtomicU64::new(0),
                out_of_range_queries: AtomicU64::new(0),
            });
        }

        self.inner.cold.durability.clear();
        let mut guard = self.inner.cold.mmap_index.write();
        self.inner
            .hot
            .last_tx_id
            .store(mmap_index.header().last_tx_id(), Ordering::SeqCst);
        *guard = Some(mmap_index);
        Ok(())
    }

    /// Serialisiert einen konsistenten Snapshot in den Speicher.
    ///
    /// Aufrufer hält `write_mutex`. Es findet **keine** Datei-I/O statt, damit der Schreib-Mutex
    /// nie über `fsync`/`rename` gehalten wird (WP-5.2). Kosten: transient ein zusätzlicher
    /// Puffer in Indexgröße.
    pub(super) fn serialize_snapshot(&self) -> Result<Vec<u8>> {
        let inner = &self.inner;

        use std::io::{Seek, Write};

        let nodes = inner.hot.nodes.read();
        let deleted = inner.cold.deleted_nodes.read();
        let erased = inner.cold.erased_docs.read();
        let mmap_count = inner
            .cold
            .mmap_index
            .read()
            .as_ref()
            .map(|m| crate::casting::u64_to_usize(m.header().node_count()))
            .transpose()?
            .unwrap_or(0);
        let alive_ram_indices: Vec<usize> = nodes
            .iter()
            .enumerate()
            .filter_map(|(ram_idx, node)| {
                let global_idx = mmap_count + ram_idx;
                if deleted.contains(global_idx as u64)
                    || erased.iter().any(|doc| *doc == node.doc_id)
                {
                    None
                } else {
                    Some(ram_idx)
                }
            })
            .collect();
        let compact_index: std::collections::BTreeMap<usize, usize> = alive_ram_indices
            .iter()
            .enumerate()
            .map(|(new_idx, old_ram_idx)| (mmap_count + *old_ram_idx, new_idx))
            .collect();
        let old_entry_point = inner.hot.get_entry_point();
        let entry_point = old_entry_point.and_then(|old| {
            if old < mmap_count {
                if deleted.contains(old as u64) {
                    None
                } else {
                    Some(old)
                }
            } else {
                compact_index.get(&old).copied()
            }
        });
        let q_guard = inner.cold.quantizer.read();

        let file = std::io::Cursor::new(Vec::new());
        let mut writer = std::io::BufWriter::new(file);

        let node_count = alive_ram_indices.len();
        let nodes_offset = crate::persistence::HnswHeader::SIZE as u64;
        let vectors_offset =
            nodes_offset + (node_count * crate::persistence::NodeRecord::SIZE) as u64;

        let (q_min, q_max) = if let Some(q) = q_guard.as_ref() {
            (
                q.mins.first().copied().unwrap_or(0.0),
                q.maxes.first().copied().unwrap_or(0.0),
            )
        } else {
            (0.0, 0.0)
        };

        let bias = *inner.cold.sq8_bias.read();

        let dim_u32 = crate::casting::to_u32(inner.cold.config.dimension)?;
        let m_u32 = crate::casting::to_u32(inner.cold.config.m)?;

        let mut header = crate::persistence::HnswHeader::new_v4_with_bias(
            dim_u32,
            m_u32,
            inner.cold.config.distance_metric as u8,
            if inner.cold.config.quantize { 1 } else { 0 },
            q_min,
            q_max,
            node_count as u64,
            entry_point.map(|i| i as i64).unwrap_or(-1),
            nodes_offset,
            0,
            inner.hot.last_tx_id.load(Ordering::SeqCst),
            0,
            0,
            bias.mean_bias,
            bias.variance_bias,
        );

        writer
            .write_all(&header.to_bytes())
            .map_err(|e| VectorError::Io(e.to_string()))?;

        let mut node_records = Vec::with_capacity(node_count);
        for _ in 0..node_count {
            node_records.push(crate::persistence::NodeRecord {
                doc_id: 0,
                max_layer: 0,
                vector_offset: 0,
                connections_offset: 0,
            });
        }
        for record in &node_records {
            writer
                .write_all(&record.to_bytes())
                .map_err(|e| VectorError::Io(e.to_string()))?;
        }

        let mut current_pos = vectors_offset;
        for (i, ram_idx) in alive_ram_indices.iter().copied().enumerate() {
            let node = nodes
                .get(ram_idx)
                .ok_or_else(|| VectorError::Index("Node index out of bounds in snapshot".into()))?;
            let rec = node_records
                .get_mut(i)
                .ok_or_else(|| VectorError::Index("Node record index out of bounds".into()))?;
            rec.doc_id = node.doc_id.inner();
            rec.max_layer = crate::casting::to_u8(node.max_layer)?;
            rec.vector_offset = current_pos;

            match &node.vector {
                VectorData::F32(v) => {
                    for &val in v.iter() {
                        writer
                            .write_all(&val.to_le_bytes())
                            .map_err(|e| VectorError::Io(e.to_string()))?;
                    }
                    current_pos += (v.len() * 4) as u64;
                }
                VectorData::U8(v) => {
                    writer
                        .write_all(v.as_slice())
                        .map_err(|e| VectorError::Io(e.to_string()))?;
                    current_pos += v.len() as u64;
                }
            }
        }

        let connections_offset = (current_pos + 3) & !3;
        header.set_connections_offset(connections_offset);

        if connections_offset > current_pos {
            let padding = [0u8; 4];
            let pad_len = crate::casting::u64_to_usize(connections_offset - current_pos)?;
            let pad_slice = padding
                .get(..pad_len)
                .ok_or_else(|| VectorError::Io("Alignment padding out of bounds".into()))?;
            writer
                .write_all(pad_slice)
                .map_err(|e| VectorError::Io(e.to_string()))?;
        }

        let mut conn_pos = connections_offset;
        for (i, ram_idx) in alive_ram_indices.iter().copied().enumerate() {
            let node = nodes
                .get(ram_idx)
                .ok_or_else(|| VectorError::Index("Node index out of bounds in snapshot".into()))?;
            let rec = node_records
                .get_mut(i)
                .ok_or_else(|| VectorError::Index("Node record index out of bounds".into()))?;
            rec.connections_offset = conn_pos;
            let num_layers = crate::casting::to_u8(node.max_layer + 1)?;
            writer
                .write_all(&[num_layers])
                .map_err(|e| VectorError::Io(e.to_string()))?;
            conn_pos += 1;

            for layer in 0..num_layers as usize {
                let layer_conns =
                    inner
                        .hot
                        .get_ram_node_connections(ram_idx, layer, inner.cold.config.m);
                let mut remapped = Vec::with_capacity(layer_conns.len());
                for &conn in &layer_conns {
                    if (conn as usize) < mmap_count {
                        remapped.push(conn);
                    } else if let Some(&new_idx) = compact_index.get(&(conn as usize)) {
                        remapped.push(crate::casting::to_u32(mmap_count + new_idx)?);
                    }
                }
                let len = crate::casting::to_u32(remapped.len())?;
                writer
                    .write_all(&len.to_le_bytes())
                    .map_err(|e| VectorError::Io(e.to_string()))?;
                for &conn in &remapped {
                    writer
                        .write_all(&conn.to_le_bytes())
                        .map_err(|e| VectorError::Io(e.to_string()))?;
                }
                conn_pos += 4 + (len as u64) * 4;
            }
        }

        let cal_offset = conn_pos;
        let mut cal_len = 0u32;

        if let Some(ref q) = *q_guard {
            let dim = q.mins.len();
            cal_len = crate::casting::to_u32(dim * 4 * 2)?;
            for &m in &q.mins {
                writer
                    .write_all(&m.to_le_bytes())
                    .map_err(|e| VectorError::Io(e.to_string()))?;
            }
            for &m in &q.maxes {
                writer
                    .write_all(&m.to_le_bytes())
                    .map_err(|e| VectorError::Io(e.to_string()))?;
            }
        }

        header = crate::persistence::HnswHeader::new_v4_with_bias(
            dim_u32,
            m_u32,
            inner.cold.config.distance_metric as u8,
            if inner.cold.config.quantize { 1 } else { 0 },
            q_min,
            q_max,
            node_count as u64,
            entry_point.map(|i| i as i64).unwrap_or(-1),
            nodes_offset,
            connections_offset,
            inner.hot.last_tx_id.load(Ordering::SeqCst),
            cal_offset,
            cal_len,
            bias.mean_bias,
            bias.variance_bias,
        );

        writer.flush().map_err(|e| VectorError::Io(e.to_string()))?;
        let mut file = writer
            .into_inner()
            .map_err(|_| VectorError::Io("Failed to retrieve file from BufWriter".into()))?;

        file.seek(std::io::SeekFrom::Start(0))
            .map_err(|e| VectorError::Io(e.to_string()))?;
        file.write_all(&header.to_bytes())
            .map_err(|e| VectorError::Io(e.to_string()))?;
        file.seek(std::io::SeekFrom::Start(nodes_offset))
            .map_err(|e| VectorError::Io(e.to_string()))?;
        for record in &node_records {
            file.write_all(&record.to_bytes())
                .map_err(|e| VectorError::Io(e.to_string()))?;
        }
        let bytes = file.into_inner();
        Ok(crate::persistence::append_v3_trailer(bytes))
    }

    /// Schreibt einen serialisierten Snapshot atomar und durable (ohne `write_mutex`).
    ///
    /// Nach einem fsync-/rename-/Dir-Sync-Fehler wird der Index vergiftet; weitere Saves werden
    /// bis zum Neuladen verweigert (INV-VEC-FSYNC-1).
    pub(super) fn persist_snapshot(&self, path: &std::path::Path, bytes: &[u8]) -> Result<()> {
        use std::io::Write;
        let cold = &self.inner.cold;
        if cold.durability.is_poisoned() {
            return Err(VectorError::DurabilityPoisoned);
        }
        let mut w = crate::persistence::durable::AtomicFileWriter::create(path)
            .map_err(|e| VectorError::Io(format!("Failed to create temporary HNSW file: {e}")))?;
        w.write_all(bytes)
            .map_err(|e| VectorError::Io(format!("Failed to write HNSW snapshot: {e}")))?;
        w.commit().map_err(|e| {
            cold.durability.observe(&e);
            match VectorError::from(e) {
                VectorError::Io(msg) => {
                    VectorError::Io(format!("durable HNSW commit failed: {msg}"))
                }
                other => other,
            }
        })?;
        Ok(())
    }

    pub fn save_sync(&self, path: impl AsRef<std::path::Path>) -> Result<()> {
        // Lock-Rang: save_mutex (L1) vor write_mutex (L2). Der Schreib-Mutex wird nur für die
        // In-Memory-Serialisierung gehalten, nicht über fsync/rename (WP-5.2).
        let _save = self.inner.cold.save_mutex.lock();
        let bytes = {
            let _write = self.inner.hot.write_mutex.lock();
            self.serialize_snapshot()?
        };
        self.persist_snapshot(path.as_ref(), &bytes)
    }

    pub fn save(&self, path: impl AsRef<std::path::Path>) -> Result<()> {
        self.save_sync(path)
    }

    /// Rewrites the on-disk HNSW file without erased/deleted nodes, or unlinks it when no live
    /// nodes remain. Returns net disk bytes freed.
    pub(crate) fn compact_or_unlink_disk_sync(&self, path: &std::path::Path) -> Result<u64> {
        if !path.exists() {
            return Ok(0);
        }
        let before_bytes = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
        let has_mmap = self.inner.cold.mmap_index.read().is_some();
        let has_live_nodes = !self.inner.hot.doc_to_node.read().is_empty();
        if has_live_nodes {
            self.save_sync(path)?;
            if has_mmap {
                self.load_mmap_sync(path)?;
            }
            let after_bytes = std::fs::metadata(path).map(|m| m.len()).unwrap_or(0);
            Ok(before_bytes.saturating_sub(after_bytes))
        } else {
            let cold = &self.inner.cold;
            if cold.durability.is_poisoned() {
                return Err(VectorError::DurabilityPoisoned);
            }
            {
                let _layout = self.inner.hot.layout_lock.write();
                *cold.mmap_index.write() = None;
            }
            crate::persistence::durable::unlink_durable(path).map_err(|e| {
                cold.durability.observe(&e);
                VectorError::from(e)
            })?;
            Ok(before_bytes)
        }
    }
}
