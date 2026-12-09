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
pub mod quantize;

pub mod acorn;
pub mod compute_pool;
pub mod fixed_hasher;

/// Workspace-Anbindung (Feature `ports-compat`): Ports, Workspace-Typen, Erasure-Adapter.
#[cfg(feature = "ports-compat")]
pub mod compat;

#[cfg(feature = "ports-compat")]
pub use compat::candidate_stream;
#[cfg(feature = "ports-compat")]
pub use compat::candidate_stream::{VectorCandidateStream, DEFAULT_VECTOR_STREAM_BATCH_SIZE};
#[cfg(feature = "ports-compat")]
pub use compat::erasure::HnswErasure;
pub use compute_pool::ComputePool;
pub use error::{CorruptKind, FormatError, Result as VectorResult, Section, VectorError};
pub use flat::{FlatIndex, MmapF32, Sq8Codes};
#[cfg(feature = "ports-compat")]
pub use hnsw::{hnsw_scanner, HnswScanner};
#[allow(deprecated)]
pub use hnsw::{ErasureReceipt, HnswConfig, HnswIndex, RebuildStatus, HNSW_REBUILD_DELETION_RATIO};
pub use index::{SearchRequest, VectorIndex, DEFAULT_FLAT_THRESHOLD};
pub use persistence::{HnswHeader, MmapIndex};
pub use quantize::ScalarQuantizer;
pub use types::{
    Clock, DistanceMetric, DocId, Maintain, MetricsSink, Rng, ScoredDocument, SeededRng, TxId,
};
