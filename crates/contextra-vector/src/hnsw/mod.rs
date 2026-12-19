// FILE-CONTEXT
// ZWECK: HNSW Vector Index mit Layer Descent und Soft-Deletes (synchroner Ring-0-Kern).
// INVARIANTEN: Lock-Hierarchie: write_mutex (exklusive Mutation/Rebuild) -> entry_point -> nodes / doc_to_node / deleted_nodes (HotState/ColdState).
// NICHT-OFFENSICHTLICH: Multi-threaded Reads sperren nie write_mutex; background rebuild tauscht Core atomar via Swap.
// HOTSPOTS: mod.rs (HnswIndex::insert, search, delete, rebuild, save)

//! HNSW (Hierarchical Navigable Small World) vector index module.
//!
//! ### Lock-Hierarchie (§3.5, INV-LOCK-ORDER-1)
//! Um Deadlocks mathematisch auszuschließen, gilt eine strikte, globale Akquisitionsreihenfolge:
//! 1. `write_mutex`: Exklusiver Schreib- & Rebuild-Mutex (HotState). Schützt koordinierte Graph-Mutationen.
//! 2. `entry_point` / `ram_entry_point`: Atomare Entry-Point Pointer (`AtomicU32` mit Acquire/Release Ordering).
//! 3. `nodes` / `doc_to_node` / `deleted_nodes`: Read/Write Locks auf Knotenlisten, Dokument-Mappings und Soft-Deletes.
//! 4. `arena`: Interne Arena-Puffer-Locks (offsets, capacities, count_offsets, counts, arena).
//!
//! Invariante: Kein Lock-Guard darf über I/O oder `.await`-Grenzen gehalten werden.

#[cfg(any(test, feature = "adaptive-ef"))]
pub mod adaptive_ef;
pub(crate) mod arena;
pub(crate) mod clock;
pub mod sq8_bias;

mod acorn_filtered;
pub(crate) use acorn_filtered::HnswScratch;
pub(crate) mod batch;
pub(crate) mod config;
mod core_insert;
mod core_rebuild;
mod core_search;
pub(crate) mod slot_table;
#[cfg(test)]
mod test_support;
pub(crate) mod types;
mod view;

#[cfg(test)]
mod tests;

pub use config::HnswConfig;
pub use sq8_bias::Sq8Bias;
#[cfg(test)]
pub(crate) use types::RebuildStatus;
pub use types::{HnswIndex, HNSW_REBUILD_DELETION_RATIO};
