// FILE-CONTEXT
// ZWECK: Persistenz-Schicht für HNSW-Dateiserialisierung (`.hnsw`) und mmap-basiertes Lesen.
// INVARIANTEN: Zero-Panic bei Deserialisierung; mmap-Reads überleben POSIX file replace; Fail-closed atomic write.
// NICHT-OFFENSICHTLICH: MmapIndex hält read-only FD; Schreibvorgänge laufen atomar über .tmp und Rename.
// HOTSPOTS: persistence/header.rs (HnswHeader::try_from_bytes), persistence/mmap.rs (MmapIndex::open), persistence/atomic.rs (write_atomic)

//! HNSW Persistence Layer — Serialisierung und mmap-Mapping für Vektor-Indizes.

pub mod atomic;
pub mod durable;
mod header;
pub(crate) mod mmap;
mod node;

#[cfg(test)]
mod tests;

#[allow(deprecated)]
pub use atomic::write_atomic;
pub(crate) use header::{
    append_v3_trailer, verify_v3_trailer, verify_v3_trailer_frame, HNSW_V3_TRAILER_SIZE,
};
pub use header::{
    HnswHeader, HNSW_MAGIC, HNSW_VERSION, HNSW_VERSION_V1, HNSW_VERSION_V2, HNSW_VERSION_V3,
    HNSW_VERSION_V4,
};
pub use mmap::{MmapIndex, OpenMode};
pub use node::NodeRecord;
