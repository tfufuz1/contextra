use roaring::RoaringTreemap;
#[cfg(test)]
use std::sync::atomic::AtomicBool;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

use crate::error::Result;
#[cfg(test)]
use crate::error::VectorError;
use crate::types::ChunkSlot;
use parking_lot::{Mutex, RwLock};

use super::arena::HnswArena;
use super::config::HnswConfig;
#[cfg(test)]
use super::sq8_bias::Sq8Bias;

/// Sentinel-Wert für ungültigen / nicht gesetzten Entry-Point in HNSW.
pub const SENTINEL_NO_ENTRY_POINT: u32 = u32::MAX;

/// Standard-Löschanteil (0.20 = 20 % gelöschte Knoten), ab dem ein Rebuild getriggert wird (SPEC §8.3).
pub const HNSW_REBUILD_DELETION_RATIO: f64 = 0.20;

/// Default-Seed für die deterministische HNSW-Ebenenzuweisung (wie in hnswlib üblich).
pub const DEFAULT_LAYER_SEED: u64 = 100;

#[derive(Debug, Clone)]
pub enum VectorData {
    /// Standard 32-bit floating point vectors.
    F32(Vec<f32>),
    /// 8-bit quantized vectors (SQ8).
    U8(Vec<u8>),
}

impl Drop for VectorData {
    fn drop(&mut self) {
        use zeroize::Zeroize;
        match self {
            Self::F32(v) => v.zeroize(),
            Self::U8(v) => v.zeroize(),
        }
    }
}

/// A node in the HNSW graph.
// TODO(DR2-06, DR2 §1.3, F-07, F-08, B-350): `vector: VectorData` entfernen (Zero-Duplication
// Shared-SQ8 über `FlatIndex`), `max_layer` auf `u32` verkleinern (`size_of::<HnswNode>() <= 16`).
// Reihenfolge beachten: erst nach `DR2-05`, `B-545` und `DR2-07`.
#[derive(Debug)]
pub struct HnswNode {
    pub(crate) doc_id: ChunkSlot,
    pub(crate) vector: VectorData,
    #[cfg(test)]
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

#[cfg(test)]
pub struct RebuildGuard<'a>(pub &'a AtomicBool, pub &'a parking_lot::Condvar);

#[cfg(test)]
impl<'a> Drop for RebuildGuard<'a> {
    fn drop(&mut self) {
        // NOTE: SeqCst guarantees all threads observing rebuilding flag observe completed rebuild state.
        self.0.store(false, Ordering::SeqCst);
        self.1.notify_all();
    }
}

/// HNSW (Hierarchical Navigable Small World) vector index.
pub struct HnswIndex {
    pub(crate) inner: std::sync::Arc<HnswIndexCore>,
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
/// -> `L7` `cold.quantizer` / `cold.sq8_bias` / `cold.erased_docs` (Blatt-Locks)
/// -> `L8` `hot.arena` (`offsets` -> `capacities` -> `count_offsets` -> `counts` -> `arena`)
/// -> `L9` `cold.clock` / `cold.metrics_sink` / `cold.traversal_tracker` (Blatt-Locks; vor Callback-Aufruf klonen/droppen)
#[repr(align(64))]
pub struct HnswHotCore {
    pub nodes: RwLock<Vec<HnswNode>>,
    pub doc_to_node: RwLock<super::slot_table::SlotTable>,
    pub entry_point: AtomicU32,
    pub ram_entry_point: AtomicU32,
    pub max_layer: AtomicU64,
    pub ml: f64,
    #[cfg(any(test, feature = "adaptive-ef"))]
    pub deleted_count: AtomicU64,
    pub write_mutex: Mutex<()>,
    #[cfg(test)]
    pub last_tx_id: AtomicU64,
    #[cfg(test)]
    pub rebuilding: AtomicBool,
    #[cfg(test)]
    pub rebuild_condvar: parking_lot::Condvar,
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

#[cfg(test)]
impl HnswIndexCore {}

impl HnswHotCore {
    #[inline]
    pub(crate) fn get_entry_point(&self) -> Option<usize> {
        // NOTE: Acquire ensures visibility of nodes and layers created prior to publishing entry point.
        let ep = self.entry_point.load(Ordering::Acquire);
        if ep == SENTINEL_NO_ENTRY_POINT {
            None
        } else {
            Some(ep as usize)
        }
    }

    #[inline]
    pub(crate) fn set_entry_point(&self, ep: Option<usize>) {
        let val = ep
            .and_then(contextra_types::try_narrow::<_, u32>)
            .unwrap_or(SENTINEL_NO_ENTRY_POINT);
        // NOTE: Release ensures node connections and memory are fully visible before entry point is published.
        self.entry_point.store(val, Ordering::Release);
    }

    #[inline]
    pub(crate) fn get_ram_entry_point(&self) -> Option<usize> {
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
    pub(crate) fn set_ram_entry_point(&self, ep: Option<usize>) {
        let val = ep
            .and_then(contextra_types::try_narrow::<_, u32>)
            .unwrap_or(SENTINEL_NO_ENTRY_POINT);
        // NOTE: Release synchronizes RAM node initialization with concurrent readers.
        self.ram_entry_point.store(val, Ordering::Release);
    }

    #[cfg(test)]
    pub(crate) fn get_ram_node_connections(
        &self,
        ram_idx: usize,
        layer: usize,
        m: usize,
    ) -> Vec<u32> {
        self.arena.get_ram_node_connections(ram_idx, layer, m)
    }
}

pub struct HnswColdCore {
    pub config: HnswConfig,
    pub validation_error: Option<String>,
    pub quantizer: RwLock<Option<crate::quantize::ScalarQuantizer>>,
    #[cfg(test)]
    pub sq8_bias: RwLock<Sq8Bias>,
    pub mmap_index: RwLock<Option<crate::persistence::MmapIndex>>,
    /// Durability-Zustand (INV-VEC-FSYNC-1): vergiftet nach fsync/rename-Fehler.
    #[cfg(test)]
    pub durability: crate::persistence::durable::DurabilityState,
    /// Serialisiert parallele `save`-Aufrufe (Lock-Rang L1, vor `write_mutex`).
    #[cfg(test)]
    pub save_mutex: Mutex<()>,
    #[cfg(test)]
    pub rebuild_count: AtomicU64,
    pub visited_dead_nodes: AtomicU64,
    pub deleted_nodes: RwLock<RoaringTreemap>,
    /// Document-level erase mask. Arc swapping keeps the search hot path read-only.
    #[cfg(test)]
    pub erased_docs: RwLock<std::sync::Arc<std::collections::BTreeSet<ChunkSlot>>>,
    pub rng: std::sync::Arc<dyn crate::types::Rng>,
    #[cfg(test)]
    pub clock: RwLock<std::sync::Arc<dyn crate::types::Clock>>,
    #[cfg(test)]
    pub metrics_sink: RwLock<std::sync::Arc<dyn crate::types::MetricsSink>>,
    #[cfg(test)]
    pub last_rebuild_nanos: AtomicU64,
    #[cfg(test)]
    pub consecutive_rapid_rebuilds: AtomicU32,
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

#[cfg(test)]
#[derive(Debug, Clone, PartialEq)]
pub enum RebuildStatus {
    /// Kein Rebuild läuft oder geplant.
    Idle,
    /// Rebuild läuft gerade im Hintergrund.
    Running,
}

impl HnswIndex {
    /// Erzeugt eine unabhängige Tiefenkopie dieses Index für nicht-mutierendes Remapping (`B-359`).
    ///
    /// Leser auf der Quellinstanz sehen keine Änderungen an der Kopie.
    pub(crate) fn deep_clone(&self) -> Result<Self> {
        let _layout = self.inner.hot.layout_lock.read();
        let src_nodes = self.inner.hot.nodes.read();
        let src_doc_to_node = self.inner.hot.doc_to_node.read();
        let src_deleted = self.inner.cold.deleted_nodes.read();
        let src_quantizer = self.inner.cold.quantizer.read();
        let src_offsets = self.inner.hot.arena.offsets.read();
        let src_capacities = self.inner.hot.arena.capacities.read();
        let src_count_offsets = self.inner.hot.arena.count_offsets.read();
        let src_counts = self.inner.hot.arena.counts.read();
        let src_arena = self.inner.hot.arena.arena.read();

        let cloned_nodes: Vec<HnswNode> = src_nodes
            .iter()
            .map(|n| HnswNode {
                doc_id: n.doc_id,
                vector: n.vector.clone(),
                #[cfg(test)]
                max_layer: n.max_layer,
                committed_tx: n.committed_tx,
            })
            .collect();

        let entry_point = self.inner.hot.entry_point.load(Ordering::Acquire);
        let ram_entry_point = self.inner.hot.ram_entry_point.load(Ordering::Acquire);
        let max_layer = self.inner.hot.max_layer.load(Ordering::Acquire);
        let visited_dead_nodes = self.inner.cold.visited_dead_nodes.load(Ordering::Relaxed);

        Ok(Self {
            inner: std::sync::Arc::new(HnswIndexCore {
                hot: HnswHotCore {
                    nodes: RwLock::new(cloned_nodes),
                    doc_to_node: RwLock::new(src_doc_to_node.clone()),
                    entry_point: AtomicU32::new(entry_point),
                    ram_entry_point: AtomicU32::new(ram_entry_point),
                    max_layer: AtomicU64::new(max_layer),
                    ml: self.inner.hot.ml,
                    #[cfg(any(test, feature = "adaptive-ef"))]
                    deleted_count: AtomicU64::new(
                        self.inner.hot.deleted_count.load(Ordering::Relaxed),
                    ),
                    write_mutex: Mutex::new(()),
                    #[cfg(test)]
                    last_tx_id: AtomicU64::new(self.inner.hot.last_tx_id.load(Ordering::Relaxed)),
                    #[cfg(test)]
                    rebuilding: AtomicBool::new(false),
                    #[cfg(test)]
                    rebuild_condvar: parking_lot::Condvar::new(),
                    layout_lock: RwLock::new(()),
                    #[cfg(test)]
                    after_traversal_hook: Mutex::new(None),
                    #[cfg(test)]
                    before_traversal_hook: Mutex::new(None),
                    arena: HnswArena {
                        arena: RwLock::new(src_arena.clone()),
                        offsets: RwLock::new(src_offsets.clone()),
                        capacities: RwLock::new(src_capacities.clone()),
                        count_offsets: RwLock::new(src_count_offsets.clone()),
                        counts: RwLock::new(src_counts.clone()),
                    },
                },
                cold: HnswColdCore {
                    config: self.inner.cold.config.clone(),
                    validation_error: self.inner.cold.validation_error.clone(),
                    quantizer: RwLock::new(src_quantizer.clone()),
                    #[cfg(test)]
                    sq8_bias: RwLock::new(*self.inner.cold.sq8_bias.read()),
                    mmap_index: RwLock::new(None),
                    #[cfg(test)]
                    durability: crate::persistence::durable::DurabilityState::new(),
                    #[cfg(test)]
                    save_mutex: Mutex::new(()),
                    #[cfg(test)]
                    rebuild_count: AtomicU64::new(
                        self.inner.cold.rebuild_count.load(Ordering::Relaxed),
                    ),
                    visited_dead_nodes: AtomicU64::new(visited_dead_nodes),
                    deleted_nodes: RwLock::new(src_deleted.clone()),
                    #[cfg(test)]
                    erased_docs: RwLock::new(std::sync::Arc::clone(
                        &self.inner.cold.erased_docs.read(),
                    )),
                    rng: std::sync::Arc::clone(&self.inner.cold.rng),
                    #[cfg(test)]
                    clock: RwLock::new(std::sync::Arc::clone(&self.inner.cold.clock.read())),
                    #[cfg(test)]
                    metrics_sink: RwLock::new(std::sync::Arc::clone(
                        &self.inner.cold.metrics_sink.read(),
                    )),
                    #[cfg(test)]
                    last_rebuild_nanos: AtomicU64::new(0),
                    #[cfg(test)]
                    consecutive_rapid_rebuilds: AtomicU32::new(0),
                    #[cfg(test)]
                    fault_injection_insert_target: AtomicU64::new(0),
                    #[cfg(test)]
                    fault_injection_insert_count: AtomicU64::new(0),
                },
            }),
        })
    }

    /// Creates a new HNSW index with explicit random number generator and clock injection for full determinism (B11).
    pub(crate) fn try_new_with_rng_and_clock(
        config: HnswConfig,
        rng: std::sync::Arc<dyn crate::types::Rng>,
        clock: std::sync::Arc<dyn crate::types::Clock>,
    ) -> Result<Self> {
        let _ = &clock;
        config.validate()?;
        let ml = 1.0 / (config.m as f64).ln();

        Ok(Self {
            inner: std::sync::Arc::new(HnswIndexCore {
                hot: HnswHotCore {
                    nodes: RwLock::new(Vec::new()),
                    doc_to_node: RwLock::new(super::slot_table::SlotTable::new()),
                    entry_point: AtomicU32::new(SENTINEL_NO_ENTRY_POINT),
                    ram_entry_point: AtomicU32::new(SENTINEL_NO_ENTRY_POINT),
                    max_layer: AtomicU64::new(0),
                    ml,
                    #[cfg(any(test, feature = "adaptive-ef"))]
                    deleted_count: AtomicU64::new(0),
                    write_mutex: Mutex::new(()),
                    #[cfg(test)]
                    last_tx_id: AtomicU64::new(0),
                    #[cfg(test)]
                    rebuilding: AtomicBool::new(false),
                    #[cfg(test)]
                    rebuild_condvar: parking_lot::Condvar::new(),
                    layout_lock: RwLock::new(()),
                    #[cfg(test)]
                    after_traversal_hook: Mutex::new(None),
                    #[cfg(test)]
                    before_traversal_hook: Mutex::new(None),
                    arena: HnswArena::new(),
                },
                cold: HnswColdCore {
                    config,
                    validation_error: None,
                    quantizer: RwLock::new(None),
                    #[cfg(test)]
                    sq8_bias: RwLock::new(Sq8Bias::default()),
                    mmap_index: RwLock::new(None),
                    #[cfg(test)]
                    durability: crate::persistence::durable::DurabilityState::new(),
                    #[cfg(test)]
                    save_mutex: Mutex::new(()),
                    #[cfg(test)]
                    rebuild_count: AtomicU64::new(0),
                    visited_dead_nodes: AtomicU64::new(0),
                    deleted_nodes: RwLock::new(RoaringTreemap::new()),
                    #[cfg(test)]
                    erased_docs: RwLock::new(
                        std::sync::Arc::new(std::collections::BTreeSet::new()),
                    ),
                    rng,
                    #[cfg(test)]
                    clock: RwLock::new(clock),
                    #[cfg(test)]
                    metrics_sink: RwLock::new(std::sync::Arc::new(crate::types::NoopMetricsSink)),
                    #[cfg(test)]
                    last_rebuild_nanos: AtomicU64::new(0),
                    #[cfg(test)]
                    consecutive_rapid_rebuilds: AtomicU32::new(0),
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
    pub(crate) fn try_new_with_rng(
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
        let rng = std::sync::Arc::new(crate::types::layer_rng(DEFAULT_LAYER_SEED));
        Self::try_new_with_rng(config, rng)
    }

    /// Creates a new HNSW index.
    #[cfg(test)]
    #[deprecated(
        note = "Nutze try_new() für sofortige Fehlererkennung — new() versteckt Konfigurationsfehler bis zum ersten insert()/search()"
    )]
    pub(crate) fn new(config: HnswConfig) -> Self {
        let validation_error = config.validate().err().map(|e| e.to_string());
        let ml = 1.0 / (config.m as f64).ln();
        let rng: std::sync::Arc<dyn crate::types::Rng> =
            std::sync::Arc::new(crate::types::layer_rng(DEFAULT_LAYER_SEED));
        #[cfg(test)]
        let clock: std::sync::Arc<dyn crate::types::Clock> =
            std::sync::Arc::new(super::clock::MonotonicCounterClock::default());

        Self {
            inner: std::sync::Arc::new(HnswIndexCore {
                hot: HnswHotCore {
                    nodes: RwLock::new(Vec::new()),
                    doc_to_node: RwLock::new(super::slot_table::SlotTable::new()),
                    entry_point: AtomicU32::new(SENTINEL_NO_ENTRY_POINT),
                    ram_entry_point: AtomicU32::new(SENTINEL_NO_ENTRY_POINT),
                    max_layer: AtomicU64::new(0),
                    ml,
                    #[cfg(any(test, feature = "adaptive-ef"))]
                    deleted_count: AtomicU64::new(0),
                    write_mutex: Mutex::new(()),
                    #[cfg(test)]
                    last_tx_id: AtomicU64::new(0),
                    #[cfg(test)]
                    rebuilding: AtomicBool::new(false),
                    #[cfg(test)]
                    rebuild_condvar: parking_lot::Condvar::new(),
                    layout_lock: RwLock::new(()),
                    #[cfg(test)]
                    after_traversal_hook: Mutex::new(None),
                    #[cfg(test)]
                    before_traversal_hook: Mutex::new(None),
                    arena: HnswArena::new(),
                },
                cold: HnswColdCore {
                    config,
                    validation_error,
                    quantizer: RwLock::new(None),
                    #[cfg(test)]
                    sq8_bias: RwLock::new(Sq8Bias::default()),
                    mmap_index: RwLock::new(None),
                    #[cfg(test)]
                    durability: crate::persistence::durable::DurabilityState::new(),
                    #[cfg(test)]
                    save_mutex: Mutex::new(()),
                    #[cfg(test)]
                    rebuild_count: AtomicU64::new(0),
                    visited_dead_nodes: AtomicU64::new(0),
                    deleted_nodes: RwLock::new(RoaringTreemap::new()),
                    #[cfg(test)]
                    erased_docs: RwLock::new(
                        std::sync::Arc::new(std::collections::BTreeSet::new()),
                    ),
                    rng,
                    #[cfg(test)]
                    clock: RwLock::new(clock),
                    #[cfg(test)]
                    metrics_sink: RwLock::new(std::sync::Arc::new(crate::types::NoopMetricsSink)),
                    #[cfg(test)]
                    last_rebuild_nanos: AtomicU64::new(0),
                    #[cfg(test)]
                    consecutive_rapid_rebuilds: AtomicU32::new(0),
                    #[cfg(test)]
                    fault_injection_insert_target: AtomicU64::new(0),
                    #[cfg(test)]
                    fault_injection_insert_count: AtomicU64::new(0),
                },
            }),
        }
    }
}

#[cfg(test)]
impl HnswIndex {
    /// Returns a snapshot clone of the current quantizer if trained.
    pub(crate) fn quantizer(&self) -> Option<crate::quantize::ScalarQuantizer> {
        self.inner.cold.quantizer.read().clone()
    }

    pub(crate) fn with_metrics_sink(
        self,
        sink: std::sync::Arc<dyn crate::types::MetricsSink>,
    ) -> Self {
        *self.inner.cold.metrics_sink.write() = sink;
        self
    }

    pub(crate) fn with_clock(self, clock: std::sync::Arc<dyn crate::types::Clock>) -> Self {
        *self.inner.cold.clock.write() = clock;
        self
    }

    pub(crate) fn rebuild_count(&self) -> u64 {
        self.inner.rebuild_count()
    }

    pub(crate) fn is_rebuild_required(&self) -> bool {
        self.inner.is_rebuild_required()
    }

    pub(crate) fn rebuild(&self) -> Result<()> {
        self.inner.rebuild()
    }

    /// Returns all non-deleted document IDs and their assigned HNSW max layers.
    pub(crate) fn all_doc_ids_and_layers(&self) -> Vec<(ChunkSlot, usize)> {
        let nodes = self.inner.hot.nodes.read();
        let map = self.inner.hot.doc_to_node.read();
        let deleted = self.inner.cold.deleted_nodes.read();
        let mut list: Vec<(ChunkSlot, usize)> = map
            .iter()
            .filter_map(|(slot, node_idx)| {
                if deleted.contains(node_idx as u64) {
                    None
                } else {
                    nodes.get(node_idx).map(|n| (slot, n.max_layer))
                }
            })
            .collect();
        list.sort_by_key(|(id, _)| u64::from(id.as_u32()));
        list
    }

    pub(crate) fn rebuild_status(&self) -> RebuildStatus {
        self.inner.rebuild_status()
    }

    pub(crate) fn load_mmap_sync(&self, path: impl AsRef<std::path::Path>) -> Result<()> {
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
        #[cfg(feature = "mmap")]
        let mmap_index = crate::persistence::MmapIndex::open(path)?;
        #[cfg(not(feature = "mmap"))]
        let mmap_index = crate::persistence::MmapIndex::open_paged(
            path,
            crate::persistence::OpenMode::Full,
            self.inner.cold.config.block_cache_bytes,
        )?;
        self.load_mmap_from_instance(mmap_index)
    }

    pub(crate) fn load_mmap(&self, path: impl AsRef<std::path::Path>) -> Result<()> {
        self.load_mmap_sync(path)
    }

    pub(crate) fn load_mmap_from_instance(
        &self,
        mmap_index: crate::persistence::MmapIndex,
    ) -> Result<()> {
        let ep = contextra_types::try_narrow::<_, usize>(mmap_index.header().entry_point());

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
                let cal_bytes = mmap_index.read_range(
                    offset,
                    total_bytes,
                    "Calibration segment out of bounds",
                )?;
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

        let mut header = crate::persistence::HnswHeader::v4(crate::persistence::HnswHeaderFields {
            dimension: dim_u32,
            m: m_u32,
            metric: inner.cold.config.distance_metric as u8,
            quantized: if inner.cold.config.quantize { 1 } else { 0 },
            q_min,
            q_max,
            node_count: node_count as u64,
            entry_point: entry_point.map(|i| i as i64).unwrap_or(-1),
            nodes_offset,
            connections_offset: 0,
            last_tx_id: inner.hot.last_tx_id.load(Ordering::SeqCst),
            quant_calibration_offset: 0,
            quant_calibration_len: 0,
            sq8_bias_mean: bias.mean_bias,
            sq8_bias_variance: bias.variance_bias,
        });

        writer
            .write_all(&header.to_bytes())
            .map_err(|e| VectorError::Io(e.to_string()))?;

        let mut node_records = Vec::with_capacity(node_count);
        for _ in 0..node_count {
            node_records.push(crate::persistence::NodeRecord {
                doc_id: 0,
                #[cfg(test)]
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
            rec.doc_id = u64::from(node.doc_id.as_u32());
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

        header = crate::persistence::HnswHeader::v4(crate::persistence::HnswHeaderFields {
            dimension: dim_u32,
            m: m_u32,
            metric: inner.cold.config.distance_metric as u8,
            quantized: if inner.cold.config.quantize { 1 } else { 0 },
            q_min,
            q_max,
            node_count: node_count as u64,
            entry_point: entry_point.map(|i| i as i64).unwrap_or(-1),
            nodes_offset,
            connections_offset,
            last_tx_id: inner.hot.last_tx_id.load(Ordering::SeqCst),
            quant_calibration_offset: cal_offset,
            quant_calibration_len: cal_len,
            sq8_bias_mean: bias.mean_bias,
            sq8_bias_variance: bias.variance_bias,
        });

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

    pub(crate) fn save_sync(&self, path: impl AsRef<std::path::Path>) -> Result<()> {
        // Lock-Rang: save_mutex (L1) vor write_mutex (L2). Der Schreib-Mutex wird nur für die
        // In-Memory-Serialisierung gehalten, nicht über fsync/rename (WP-5.2).
        let _save = self.inner.cold.save_mutex.lock();
        let bytes = {
            let _write = self.inner.hot.write_mutex.lock();
            self.serialize_snapshot()?
        };
        self.persist_snapshot(path.as_ref(), &bytes)
    }

    pub(crate) fn save(&self, path: impl AsRef<std::path::Path>) -> Result<()> {
        self.save_sync(path)
    }
}
