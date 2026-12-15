// FILE-CONTEXT
// ZWECK: Persistenz-Schicht für HNSW-Dateiserialisierung (`.hnsw`) und Lesen über `pread` mit Block-Cache (mmap optional).
// INVARIANTEN: Zero-Panic bei Deserialisierung; Lesezugriffe überleben POSIX file replace (offener Deskriptor); Fail-closed atomic write.
// NICHT-OFFENSICHTLICH: MmapIndex hält read-only FD; Schreibvorgänge laufen atomar über .tmp und Rename.
// HOTSPOTS: persistence/header.rs (HnswHeader::try_from_bytes), persistence/mmap.rs (MmapIndex::open)

//! HNSW Persistence Layer — Serialisierung und Lesepfad für Vektor-Indizes.

pub use contextra_sys::durable;
pub(crate) mod cache;
mod header;
pub(crate) mod mmap;
mod node;
pub(crate) mod source;

#[cfg(test)]
mod tests;

pub use cache::{BlockCacheStats, BLOCK_SIZE, DEFAULT_BLOCK_CACHE_BYTES, ENTRY_OVERHEAD};
#[cfg(test)]
pub(crate) use header::append_v3_trailer;
pub(crate) use header::{verify_v3_trailer_tail, HNSW_V3_TRAILER_SIZE};
pub use header::{
    HnswHeader, HnswHeaderFields, HNSW_MAGIC, HNSW_VERSION, HNSW_VERSION_V1, HNSW_VERSION_V2,
    HNSW_VERSION_V3, HNSW_VERSION_V4,
};
pub use mmap::{MmapIndex, OpenMode};
pub use node::NodeRecord;
