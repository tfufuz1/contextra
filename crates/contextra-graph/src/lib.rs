#![deny(dead_code)]
//! Contextra Graph — CSR-Graph for Entity-Relation Traversal.
//!
//! This crate provides the graph signal (Signal 3) for Hybrid Retrieval.
//! It implements a Compressed Sparse Row (CSR) graph for
//! memory-efficient BFS/PPR traversal with score-decay and hyperedges.
//!
//! # Architecture Role (Ring 0)
//!
//! Depends only on `contextra-types` and `contextra-ports`. Provides the `GraphIndex`
//! trait implementation via [`CsrGraph`].
//!
//! # Concurrency and Lock Discipline
//!
//! - [`CsrGraph`] hat einen Schreiber-Lock (`parking_lot::Mutex`) und einen Veröffentlichungs-
//!   Lock (`parking_lot::RwLock<Arc<GraphInner>>`). Reihenfolge strikt Schreiber → Veröffentlichung.
//!   Beide sind Blatt-Locks und werden nie über `.await` gehalten. Ein Batch wird nur durch
//!   ein explizites `publish()` sichtbar (PLAN §5.2, `I-GRA-3`).

// INVARIANT: CSR-Graph für Hybrid-Suche

#![forbid(unsafe_code)]
#![deny(clippy::await_holding_lock, clippy::await_holding_invalid_type)]
#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing,
        clippy::cast_possible_truncation,
        clippy::cast_sign_loss
    )
)]

pub mod codec;
#[cfg(feature = "edge-reinforcement")]
pub mod contradiction;
pub mod csr;
pub mod erasure;
pub mod error;
#[cfg(feature = "hyperedges")]
pub mod hyperedge;
#[cfg(feature = "percolation")]
pub mod percolation;
pub mod ppr;
#[cfg(feature = "edge-reinforcement")]
pub mod reinforcement;
#[cfg(feature = "session-dag")]
pub mod session_dag;
#[cfg(any(test, feature = "test-utils"))]
pub mod test_doubles;
#[cfg(test)]
mod test_log;

pub use contextra_types::EntityId;
pub use csr::{CsrGraph, GraphBatch, GraphKvOp};
pub use erasure::{GraphErasure, GraphScanner};
pub use error::GraphError as Error;
pub use error::{GraphError, Result};
pub use ppr::{DeletedView, PprContext};

/// Kompiliert und führt das README-Beispiel als Doctest aus.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
