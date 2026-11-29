// FILE-CONTEXT
// ZWECK: Layer-1 Vektor-Such- & Index-Engine mit HNSW, DiskANN und Quantisierung.
// INVARIANTEN: Einhaltung der DAG Layer-1 Grenzen (keine Aufwärts-Imports); Zero-Panic Invariante.
// NICHT-OFFENSICHTLICH: Distanzen laufen über den `DistanceKernel`-Trait; mitgeliefert ist ein skalarer Kernel (Autovektorisierung des Compilers). Hardware-SIMD wird von außen per Adapter (z.B. contextra-simd) eingesteckt, es gibt hier keinen Runtime-Dispatch.
// HOTSPOTS: lib.rs (Modul-Deklarationen)
// STAND: TS:2026-09-04T11:41:54Z (SESSION: 9c384478)

//! Contextra Index — HNSW vector index with pluggable distance kernels.
// INVARIANT: Vector Engine (Triebwerk — Layer 1).
// IMPLEMENTS: VectorIndex Trait (contextra-ports/src/vector.rs)
// KERNKOMPONENTEN: HNSW (Graph-basierte ANN), DiskANN (Out-of-Core, experimental), Quantisierung.
// INVARIANTE: Der HNSW-Graph wird im RAM betrieben. Snapshots schreibt `persistence::durable` atomar
// (tmp -> fsync -> rename -> fsync(dir)); gelesen werden sie per mmap (`persistence::MmapIndex`).
// DiskANN hält seine Datei ebenfalls gemappt. Der Store (LsmStorage) ist nicht beteiligt.

// ANCHOR[REFACTOR:WP-0.0-STABLESIMD] STATUS:DONE (TS:2026-06-01T00:00:00Z) — Remove nightly portable_simd
// TEST: cargo +stable check -p contextra-index
// DONE: #![feature(portable_simd)] ist entfernt und distance.rs nutzt stabiles Rust.
// INVARIANTE: Zero unsafe code in contextra-vector. mmap ist an contextra-sys ausgelagert; SIMD-Kernel
// kommen von außen über den `DistanceKernel`-Adapter.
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

pub mod contract;
pub mod error;
pub mod types;

#[cfg(feature = "experimental-diskann")]
pub mod diskann;
pub mod distance;
pub mod hnsw;
pub mod persistence;
pub mod quantize;

pub mod acorn;
pub mod compute_pool;
pub mod fixed_hasher;
pub mod partial_rebuild;

#[cfg(feature = "experimental-rabitq")]
pub mod quantize_rabitq;

/// Workspace-Anbindung (Feature `ports-compat`): Ports, Workspace-Typen, Erasure-Adapter.
#[cfg(feature = "ports-compat")]
pub mod compat;

#[cfg(feature = "ports-compat")]
pub use compat::candidate_stream::{VectorCandidateStream, DEFAULT_VECTOR_STREAM_BATCH_SIZE};
#[cfg(feature = "ports-compat")]
pub use compat::candidate_stream;
#[cfg(feature = "ports-compat")]
pub use compat::erasure::HnswErasure;
pub use compute_pool::ComputePool;
pub use contract::{
    BlockTransform, Clock as ContractClock, DistanceFn, Error as ContractError, ExternalId,
    Index as ContractIndex, Maintain as ContractMaintain, Metric as ContractMetric,
    Result as ContractResult, Rng as ContractRng, ScoredPoint,
};
pub use error::{
    CorruptKind, FormatError, Result as VectorResult, Section, VecError, VectorError,
};
#[cfg(feature = "experimental-diskann")]
pub use diskann::{DiskAnnConfig, DiskAnnFallbackPolicy, DiskAnnIndex};
#[cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::await_holding_lock
    )
)]
#[allow(deprecated)]
pub use hnsw::{ErasureReceipt, HnswConfig, HnswIndex, RebuildStatus};
#[cfg(feature = "ports-compat")]
pub use hnsw::{hnsw_purger, hnsw_scanner, HnswPurger, HnswScanner};
pub use persistence::{HnswHeader, MmapIndex};
pub use quantize::ScalarQuantizer;
#[cfg(feature = "experimental-rabitq")]
pub use quantize_rabitq::RaBitQQuantizer;
pub use types::{
    Clock, DistanceMetric, DocId, Maintain, MetricsSink, Rng, ScoredDocument, SeededRng, TxId,
};
