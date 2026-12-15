//! Indexing subsystem port contracts (SyncTextIndex, GraphIndex).

pub use crate::graph_index::{GraphIndex, GraphIndexStats};
pub use crate::text_index::{SegmentSynthesizer, SyncTextIndex, TextIndexStats};
pub use crate::vector_index::{HybridSearchProvider, VectorIndexStats};

/// Prelude for indexing ports.
pub mod prelude {
    pub use super::{GraphIndex, SyncTextIndex};
}
