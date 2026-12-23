//! HNSW-Vektorindex mit SQ8-Quantisierung, ACORN-Filtersuche und Snapshot-Persistenz.
//!
//! Der Graph liegt im RAM. Snapshots schreibt [`persistence::durable`] atomar
//! (tmp -> fsync -> rename -> fsync(dir)); gelesen werden sie per `pread` mit
//! budgetiertem S3-FIFO-Block-Cache ([`MmapIndex`], D-174).
//! Der Crate enthält kein `unsafe`: Datei-I/O-Helfer liegen in `contextra-sys`, SIMD in `contextra-simd`.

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
pub(crate) mod casting;
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "wartet auf den IndexCache-Port (B-152, B-356)")
)]
pub(crate) mod codec;

pub mod error;
pub mod types;

pub mod distance;
pub mod flat;
pub mod hnsw;
pub mod index;
pub mod persistence;
pub mod publish;
pub mod quantize;
#[cfg(feature = "rabitq")]
pub mod quantize_rabitq;
pub mod scan;
pub mod stop;

pub mod acorn;
/// Die Testreferenz liegt in `tests/support`, damit sie nicht zur Bibliothek gehört.
#[cfg(test)]
#[path = "../tests/support/naive_reference.rs"]
mod naive_reference;
#[cfg(test)]
extern crate self as contextra_vector;
pub mod build_pool;
pub mod segmented_hnsw;

pub use build_pool::{BuildExecutor, BuildTask, ScopedThreads};
pub use error::{CorruptKind, FormatError, Result as VectorResult, Section, VectorError};
pub use flat::{FlatIndex, FlatScratch, RescoreReader, DEFAULT_RESCORE_FACTOR};
pub use hnsw::{HnswConfig, HnswIndex, HNSW_REBUILD_DELETION_RATIO};
pub use index::{
    recommended_ef, recommended_ef_with_cert, BuildJob, BuiltGraph, EfCertificate, FrozenVectors,
    InsertOutcome, PublishOutcome, SearchRequest, SearchScratch, VectorConfig, VectorIndex,
    VectorReader, VectorStats, VectorWriter, DEFAULT_FLAT_BUDGET_BYTES, DEFAULT_FLAT_THRESHOLD,
    DEFAULT_TAIL_LIMIT, DEFAULT_TARGET_RECALL, FLAT_THRESHOLD_BY_BUDGET, RECALL_EF_FLOOR,
};
pub use persistence::{HnswHeader, HnswHeaderFields, MmapIndex};
pub use quantize::ScalarQuantizer;
/// Von `SearchRequest::allowed` verlangter Bitmap-Typ; Aufrufer brauchen so keine eigene `roaring`-Kante.
pub use roaring::RoaringBitmap;
pub use stop::{StopFn, DEADLINE_CHECK_STRIDE};
pub use types::{ChunkSlot, Clock, DistanceMetric, MetricsSink, Rng, SeededRng, SlotHit};
