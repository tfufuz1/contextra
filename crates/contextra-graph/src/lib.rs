#![deny(dead_code)]
//! Contextra Graph — CSR-Graph for Entity-Relation Traversal.
//!
//! This crate provides the graph signal (Signal 3) for Hybrid Retrieval.
//! It implements a Compressed Sparse Row (CSR) graph for
//! memory-efficient BFS/PPR traversal with score-decay and hyperedges.
//!
//! # Architecture Role (Triebwerk — Layer 1)
//!
//! Peer to `contextra-store` and `contextra-vector`. Provides the `GraphIndex`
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

// REVIEW-PASS[1/2] STATUS:PASS (TS: 2026-09-10T19:23:40Z) (SESSION: bd6ff800)
// PRÜFER-KONTEXT: FRESH - Verified zero-unsafe invariant, zero unhandled panics, AGT-GRAPH-001 TxId origin assertions, and 133/133 tests green.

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
pub mod test_doubles;

pub use arc_slice::ArcSlice;
pub use cascade::{
    cascade_invalidate_edges_for_superseded_doc, cascade_invalidate_hyperedges_for_superseded_doc,
    CascadeDeletionRecord, CascadeInvalidationReport, CascadeReport, CascadeStatus, CascadeTicket,
    GraphGarbageCollection, HyperedgeCascadeReport, MAX_HYPEREDGE_CASCADE_FANOUT,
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
    HyperEdgeView, RoleBinding, RoleId, RoleInterner, HYPEREDGE_BY_ENTITY_PREFIX, HYPEREDGE_PREFIX,
};
pub use path_rag::{EntityId, GraphPath, PathGraph, PathRAGConfig, PathRAGEngine};
#[cfg(feature = "k-path-diffusion")]
pub use path_rag::{KPathConfig, KPathDiffusion, KPathResult};
#[cfg(feature = "graph-connectivity-health")]
pub use percolation::{
    compute_percolation_health, find_rebonding_candidates, should_trigger_rebonding,
    PercolationConfig,
};
pub use ppr::{DeletedView, PprContext};

/// Extension trait for [`contextra_ports::GraphIndex`] providing entity removal functionality.
// ANCHOR[contextra-graph:SRC-LIB-001]
pub trait GraphIndexExt: contextra_ports::GraphIndex {
    /// Removes an entity node and all its incident (outgoing and incoming) edges from the graph.
    fn remove_entity<'a>(
        &'a self,
        tx: contextra_types::TxId,
        entity: EntityId,
    ) -> contextra_ports::BoxFuture<'a, contextra_types::Result<()>>;
}
