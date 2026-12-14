// FILE-CONTEXT
// ZWECK: Persistenz-Schicht für HNSW-Dateiserialisierung (`.hnsw`) und mmap-basiertes Lesen.
// INVARIANTEN: Zero-Panic bei Deserialisierung; mmap-Reads überleben POSIX file replace; Fail-closed atomic write.
// NICHT-OFFENSICHTLICH: MmapIndex hält read-only FD; Schreibvorgänge laufen atomar über .tmp und Rename.
// HOTSPOTS: persistence/header.rs (HnswHeader::try_from_bytes), persistence/mmap.rs (MmapIndex::open)

//! HNSW Persistence Layer — Serialisierung und mmap-Mapping für Vektor-Indizes.

pub use contextra_sys::durable;
mod header;
pub(crate) mod mmap;
mod node;

#[cfg(test)]
mod tests;

#[cfg(test)]
pub(crate) use header::append_v3_trailer;
pub(crate) use header::{verify_v3_trailer, verify_v3_trailer_frame, HNSW_V3_TRAILER_SIZE};
pub use header::{
    HnswHeader, HnswHeaderFields, HNSW_MAGIC, HNSW_VERSION, HNSW_VERSION_V1, HNSW_VERSION_V2,
    HNSW_VERSION_V3, HNSW_VERSION_V4,
};
pub use mmap::{MmapIndex, OpenMode};
pub use node::NodeRecord;
