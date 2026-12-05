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
//! - Lock Hierarchy in [`CsrGraph`]: Locks are managed internally via `parking_lot::Mutex` /
//!   `ArcSwap`. Lock scopes are minimal and strictly contained within single methods without
//!   holding locks across `.await` points.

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

pub mod arc_slice;
pub mod cascade;
pub mod community;
pub mod csr;
pub mod erasure;
pub mod error;
pub mod hyperedge;
pub mod path_rag;
#[cfg(feature = "graph-connectivity-health")]
pub mod percolation;
pub mod ppr;
#[cfg(any(test, feature = "test-utils"))]
pub mod test_doubles;

pub use arc_slice::ArcSlice;
pub use cascade::{
    cascade_invalidate_edges_for_superseded_doc, cascade_invalidate_hyperedges_for_superseded_doc,
    CascadeInvalidationReport, HyperedgeCascadeReport, MAX_HYPEREDGE_CASCADE_FANOUT,
};
pub use community::{
    detect_communities, CommunityAssignment, CommunityDetectionConfig, StarExpansionIterator,
    VirtualHyperedgeNode,
};
pub use csr::CsrGraph;
pub use erasure::{GraphErasure, GraphScanner};
pub use error::GraphError as Error;
pub use error::{GraphError, GraphMutationError, Result};
pub use hyperedge::{
    sort_dedup_entities, star_weight, ConsolidationNodesGuard, HyperEdge, HyperEdgeId,
    HyperEdgeView, RoleBinding, RoleId, HYPEREDGE_BY_ENTITY_PREFIX, HYPEREDGE_PREFIX,
};
pub use path_rag::{EntityId, GraphPath, PathGraph, PathRAGConfig, PathRAGEngine};
#[cfg(feature = "graph-connectivity-health")]
pub use percolation::{
    compute_percolation_health, find_rebonding_candidates, should_trigger_rebonding,
    PercolationConfig,
};
pub use ppr::{DeletedView, PprContext};

/// Kompiliert und führt das README-Beispiel als Doctest aus.
#[cfg(doctest)]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;
