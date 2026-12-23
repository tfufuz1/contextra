use roaring::RoaringTreemap;
#[cfg(test)]
use std::sync::atomic::AtomicBool;
use std::sync::atomic::{AtomicU32, AtomicU64, Ordering};

use crate::error::Result;
use crate::types::ChunkSlot;
use parking_lot::{Mutex, RwLock};

use super::arena::HnswArena;
use super::config::HnswConfig;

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
    /// Kein eigener Vektor: die SQ8-Codes dieses Slots in [`HnswColdCore::source`] (`B-350`).
    Shared(ChunkSlot),
}

impl Drop for VectorData {
    fn drop(&mut self) {
        use zeroize::Zeroize;
        match self {
            Self::F32(v) => v.zeroize(),
            Self::U8(v) => v.zeroize(),
            Self::Shared(_) => {}
        }
    }
}

/// A node in the HNSW graph.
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
/// `L2` `hot.write_mutex`
/// -> `L2a` `hot.layout_lock`
/// -> `L3` `hot.nodes`
/// -> `L4` `hot.doc_to_node`
/// -> `L5` `cold.deleted_nodes`
/// -> `L7` `cold.quantizer` (Blatt-Lock)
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
    /// selection to result assembly; whatever renumbers nodes (rebuild swap)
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
    /// SQ8-only: geteilte Seiten des Flat-Index, aus denen alle Distanzen kommen.
    pub(crate) source: Option<crate::flat::FlatIndex>,
    #[cfg(test)]
    pub rebuild_count: AtomicU64,
    pub visited_dead_nodes: AtomicU64,
    pub deleted_nodes: RwLock<RoaringTreemap>,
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
                    source: self.inner.cold.source.clone(),
                    #[cfg(test)]
                    rebuild_count: AtomicU64::new(
                        self.inner.cold.rebuild_count.load(Ordering::Relaxed),
                    ),
                    visited_dead_nodes: AtomicU64::new(visited_dead_nodes),
                    deleted_nodes: RwLock::new(src_deleted.clone()),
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

    /// Setzt die Vektorquelle; die Knoten tragen dann nur noch ihren Slot. Nur, solange der
    /// Index nicht geteilt ist.
    pub(crate) fn set_source(&mut self, source: crate::flat::FlatIndex) -> Result<()> {
        let core = std::sync::Arc::get_mut(&mut self.inner).ok_or_else(|| {
            crate::error::VectorError::Index("HNSW vector source set on shared index".into())
        })?;
        core.cold.source = Some(source);
        Ok(())
    }

    /// Die Vektorquelle eines SQ8-only-Index.
    pub(crate) fn source(&self) -> Option<&crate::flat::FlatIndex> {
        self.inner.cold.source.as_ref()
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
                    source: None,
                    #[cfg(test)]
                    rebuild_count: AtomicU64::new(0),
                    visited_dead_nodes: AtomicU64::new(0),
                    deleted_nodes: RwLock::new(RoaringTreemap::new()),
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
                    source: None,
                    #[cfg(test)]
                    rebuild_count: AtomicU64::new(0),
                    visited_dead_nodes: AtomicU64::new(0),
                    deleted_nodes: RwLock::new(RoaringTreemap::new()),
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
}
