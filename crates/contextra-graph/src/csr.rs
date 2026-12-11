// ANCHOR[contextra-graph:SRC-CSR-001]
//! CSR-Graph-Implementierung für Entity-Relation-Traversal.

pub(crate) mod graph_index;
pub(crate) mod graph_persist;
pub(crate) mod graph_read;
pub(crate) mod graph_write;
pub(crate) mod inner;
pub(crate) mod types;
pub(crate) mod visibility;

#[cfg(test)]
mod tests;

pub use graph_index::mutations::GraphBatch;
pub use graph_persist::GraphKvOp;
pub use graph_write::CsrGraph;
pub use inner::{GraphInner, MemoryEstimate};
pub use types::{
    CsrEdge, CsrGraphConfig, EdgeType, PersistedEdgePayload, MAX_TRAVERSAL_HOPS, MAX_VISITED_NODES,
    SCORE_DECAY,
};
