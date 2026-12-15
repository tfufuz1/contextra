//! Vector index statistics and hybrid search port contracts.

use super::BoxFuture;
use crate::types::ContextChunk;
use crate::Result;
use serde::{Deserialize, Serialize};

/// Vector deletion mode for vector index maintenance (§15).
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum VectorDeleteMode {
    /// Synchronous graph repair during vector deletion.
    SynchronousRepair,
    /// Asynchronous background graph repair during vector deletion.
    BackgroundRepair,
}

impl Default for VectorDeleteMode {
    fn default() -> Self {
        Self::BackgroundRepair
    }
}

/// Statistics for a vector index.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize, Default)]
pub struct VectorIndexStats {
    /// Number of active (non-deleted) vectors.
    pub num_vectors: usize,
    /// Estimated memory usage in bytes.
    pub memory_usage_bytes: usize,
    /// Number of HNSW layers.
    pub num_layers: usize,
    /// Fraction of deleted vectors (0.0 to 1.0).
    #[serde(default)]
    pub deleted_ratio: f64,
    /// Number of full index rebuilds completed.
    #[serde(default)]
    pub rebuild_count: u64,
}

// AI-TAG[ARCH][MINOR][RESOLVED] (virtuell verschoben von einer entfernten Crate per TODO(welle-3))
/// Contract for executing hybrid (vector + text) queries for profile routing.
pub trait HybridSearchProvider: Send + Sync {
    /// Executes a hybrid query returning matched context chunks with relevance scores.
    fn search_hybrid<'a>(
        &'a self,
        query_text: &'a str,
        query_embedding: &'a [f32],
        top_k: usize,
    ) -> BoxFuture<'a, Result<Vec<ContextChunk>>>;
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_vector_index_stats_serialization() {
        let v_stats = VectorIndexStats {
            num_vectors: 100,
            memory_usage_bytes: 1024,
            num_layers: 5,
            deleted_ratio: 0.1,
            rebuild_count: 1,
        };
        let ser = serde_json::to_string(&v_stats).unwrap();
        let deser: VectorIndexStats = serde_json::from_str(&ser).unwrap();
        assert_eq!(v_stats.num_vectors, deser.num_vectors);
    }
}
