//! HNSW-Vektorindex mit SQ8-Quantisierung und ACORN-Filtersuche.
//!
//! Der Index liegt ausschließlich im RAM und schreibt keine Dateien; Persistenz ist Sache des
//! Store (`IndexCache`, die Codecs liegen in `codec`). SIMD liegt in `contextra-simd`, der
//! Crate selbst enthält kein `unsafe`.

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
    expect(dead_code, reason = "wartet auf den IndexCache-Port (B-152)")
)]
pub(crate) mod codec;

pub mod error;
pub mod types;

pub mod distance;
pub mod flat;
pub mod hnsw;
pub mod index;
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
pub use quantize::ScalarQuantizer;
/// Von `SearchRequest::allowed` verlangter Bitmap-Typ; Aufrufer brauchen so keine eigene `roaring`-Kante.
pub use roaring::RoaringBitmap;
pub use stop::{StopFn, DEADLINE_CHECK_STRIDE};
pub use types::{ChunkSlot, Clock, DistanceMetric, MetricsSink, Rng, SeededRng, SlotHit};
