//! Vergleichsmatrix für Hybrid-Retrieval-Strategien
//!
//! Evaluierungsmodi gemäß Spezifikation WP-113:
//! 1. Vektor allein
//! 2. BM25 allein
//! 3. RRF (Vektor + Text)
//! 4. RRF (Vektor + Text + Graph)
//! 5. Gewichtetes RRF
//! 6. Normalisierte Linearkombination (Score Normalized)
//!
//! Die Fusion nutzt die produktive API `contextra_engine::search::fusion::fuse_weighted`
//! (`D-135`).

use contextra_engine::search::fusion::{fuse_weighted, FusedHit, WeightedSignal};
use serde::{Deserialize, Serialize};

use crate::metrics::AggregateMetrics;

/// Getestete Retrieval-Strategie in der Vergleichsmatrix
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EvaluatedStrategy {
    VectorOnly,
    Bm25Only,
    RrfVectorText,
    RrfVectorTextGraph,
    WeightedRrf,
    ScoreNormalizedLinear,
}

impl EvaluatedStrategy {
    pub fn name(&self) -> &'static str {
        match self {
            Self::VectorOnly => "Vektor allein",
            Self::Bm25Only => "BM25 allein",
            Self::RrfVectorText => "RRF (Vektor + Text)",
            Self::RrfVectorTextGraph => "RRF (Vektor + Text + Graph)",
            Self::WeightedRrf => "Gewichtetes RRF",
            Self::ScoreNormalizedLinear => "Normalisierte Linearkombination",
        }
    }
}

/// Ergebnis für eine einzelne Strategie in der Matrix
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct StrategyMatrixRow {
    pub strategy: EvaluatedStrategy,
    pub name: String,
    pub metrics: Option<AggregateMetrics>,
    pub status: String,
}

/// Gesamte Vergleichsmatrix über alle Evaluierungsmodi
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ComparisonMatrixReport {
    pub date: String,
    pub dataset_name: String,
    pub total_queries: usize,
    pub total_documents: usize,
    pub rows: Vec<StrategyMatrixRow>,
}

/// Führt gewichtete RRF-Fusion über `contextra_engine::search::fusion::fuse_weighted` aus.
pub fn fuse_via_engine_weighted_rrf(signals: &[WeightedSignal<'_>], k: usize) -> Vec<FusedHit> {
    fuse_weighted(signals, k)
}

#[cfg(test)]
#[allow(clippy::expect_used, clippy::indexing_slicing)]
mod tests {
    use super::*;
    use contextra_engine::search::fusion::SignalHit;
    use contextra_types::ChunkSlot;

    #[test]
    fn test_matrix_weighted_rrf_uses_engine_fusion() {
        let s1 = [
            SignalHit {
                slot: ChunkSlot(1),
                score: 0.9,
            },
            SignalHit {
                slot: ChunkSlot(2),
                score: 0.5,
            },
        ];
        let s2 = [
            SignalHit {
                slot: ChunkSlot(2),
                score: 0.8,
            },
            SignalHit {
                slot: ChunkSlot(3),
                score: 0.4,
            },
        ];

        let fused = fuse_via_engine_weighted_rrf(
            &[
                WeightedSignal {
                    weight: 0.7,
                    hits: &s1,
                },
                WeightedSignal {
                    weight: 0.3,
                    hits: &s2,
                },
            ],
            10,
        );
        assert_eq!(fused.len(), 3);
        assert_eq!(fused[0].slot, ChunkSlot(2));
    }
}
