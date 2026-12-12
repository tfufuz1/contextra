//! HNSW-Vektorindex mit SQ8-Quantisierung, ACORN-Filtersuche und Snapshot-Persistenz.
//!
//! Der Graph liegt im RAM. Snapshots schreibt [`persistence::durable`] atomar
//! (tmp -> fsync -> rename -> fsync(dir)); gelesen werden sie per mmap ([`MmapIndex`]).
//! Der Crate enthält kein `unsafe`: mmap liegt in `contextra-sys`, SIMD in `contextra-simd`.

#![forbid(unsafe_code)]
// WP-VEC-7: Zero-Panic & Checked Casts
#![deny(
    clippy::indexing_slicing,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
#![cfg_attr(
    test,
    allow(
        clippy::indexing_slicing,
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss
    )
)]
pub mod casting;

pub mod error;
pub mod types;

pub mod distance;
pub mod flat;
pub mod hnsw;
pub mod index;
pub mod persistence;
pub mod publish;
pub mod quantize;

pub mod acorn;
pub mod fixed_hasher;

pub use error::{CorruptKind, FormatError, Result as VectorResult, Section, VectorError};
pub use flat::{FlatIndex, FlatScratch};
pub use hnsw::{ErasureReceipt, HnswConfig, HnswIndex, RebuildStatus, HNSW_REBUILD_DELETION_RATIO};
pub use index::{
    recommended_ef, BuildJob, BuiltGraph, InsertOutcome, PublishOutcome, SearchRequest,
    VectorConfig, VectorIndex, VectorReader, VectorStats, VectorWriter, DEFAULT_FLAT_THRESHOLD,
    DEFAULT_TAIL_LIMIT, RECALL_EF_FLOOR,
};
pub use persistence::{HnswHeader, HnswHeaderFields, MmapIndex};
pub use quantize::ScalarQuantizer;
/// Von `SearchRequest::allowed` verlangter Bitmap-Typ; Aufrufer brauchen so keine eigene `roaring`-Kante.
pub use roaring::RoaringBitmap;
pub use types::{
    layer_rng, ChunkSlot, Clock, DistanceMetric, MetricsSink, Rng, ScoredDocument, SeededRng,
};
