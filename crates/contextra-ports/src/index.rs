//! Indexing subsystem port contracts (VectorIndex, TextIndex, GraphIndex).

pub use crate::graph_index::{GraphIndex, GraphIndexStats};
pub use crate::text_index::{SegmentSynthesizer, SyncTextIndex, TextIndex, TextIndexStats};
pub use crate::vector_index::{HybridSearchProvider, VectorIndex, VectorIndexStats};

/// Prelude for indexing ports.
pub mod prelude {
    pub use super::{GraphIndex, SyncTextIndex, TextIndex, VectorIndex};
}
