//! Dokumente, Chunks, Vektor-Embeddings und Distanzmetriken.
//!
//! # Architektur-Rolle: Ring 0 (Vektormatrizen & Ähnlichkeitsberechnung)
//!
//! Dieses Modul implementiert:
//! - `DistanceMetric`: Mathematische Metriken zur Vektor-Distanzberechnung (Kosinus, Euklidisch, Skalarprodukt)
//!   für Gleitkomma (`f32`) und quantisierte Vektoren (`u8`).
//! - `Embedding`: Vektor-Container mit L2-Normierung und Schutz vor Division durch Subnormalwerte.
//! - `ScoredDocument`: Ergebnis einer Ähnlichkeitsabfrage mit Dokument-ID und Score.
//! - `RerankResult`: Kalibriertes Ergebnis nach einem Cross-Encoder-Reranking.

use crate::error::{ContextraError, Result};
use crate::types::domain::DocId;
use serde::{Deserialize, Serialize};

/// Distance metric for vector comparison.
#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash, Default)]
#[non_exhaustive]
// ANCHOR[contextra-types:DOC-METRIC]
pub enum DistanceMetric {
    /// Cosine distance (`1.0 - cos(angle)`).
    #[default]
    Cosine,
    /// Euclidean (L2) distance.
    Euclidean,
    /// Dot product distance (negated inner product for f32).
    DotProduct,
}

impl DistanceMetric {
    /// Computes the distance between two f32 vectors using this metric.
    pub fn compute(&self, a: &[f32], b: &[f32]) -> Result<f32> {
        if a.len() != b.len() {
            return Err(ContextraError::invalid_input(
                "Vector dimensions must match",
            ));
        }

        for val in a.iter().chain(b.iter()) {
            if !val.is_finite() {
                return Err(ContextraError::InvalidInput(
                    "Input vector contains non-finite values (NaN or Inf)".into(),
                ));
            }
        }

        let dist = match self {
            Self::Cosine => {
                let mut dot = 0.0;
                let mut norm_a = 0.0;
                let mut norm_b = 0.0;
                for (x, y) in a.iter().zip(b.iter()) {
                    dot += x * y;
                    norm_a += x * x;
                    norm_b += y * y;
                }
                if norm_a == 0.0 || norm_b == 0.0 {
                    1.0
                } else {
                    // Floating-point rounding errors on nearly parallel or identical vectors can cause dot / (norm_a.sqrt() * norm_b.sqrt())
                    // to slightly exceed 1.0, producing negative distances.
                    // Cosine distance is mathematically restricted to [0.0, 2.0] as cosine similarity ∈ [-1.0, 1.0].
                    let dist = 1.0 - (dot / (norm_a.sqrt() * norm_b.sqrt()));
                    dist.clamp(0.0, 2.0)
                }
            }
            Self::Euclidean => {
                let mut sum = 0.0;
                for (x, y) in a.iter().zip(b.iter()) {
                    let diff = x - y;
                    sum += diff * diff;
                }
                sum.max(0.0).sqrt()
            }
            Self::DotProduct => {
                let mut dot = 0.0;
                for (x, y) in a.iter().zip(b.iter()) {
                    dot += x * y;
                }
                -dot // Negative dot product for distance
            }
        };

        if !dist.is_finite() {
            return Err(ContextraError::InvalidInput(
                "Distance computation resulted in a non-finite value (NaN or Inf)".into(),
            ));
        }

        Ok(dist)
    }
}

/// Vector embedding representation.
#[derive(Debug, Clone, Serialize, Deserialize)]
// ANCHOR[contextra-types:DOC-EMBEDDING]
pub struct Embedding {
    /// Raw vector data elements.
    pub data: Vec<f32>,
}

impl Embedding {
    /// Creates a new vector embedding from `f32` slice or vector.
    pub fn new(data: Vec<f32>) -> Self {
        Self { data }
    }

    /// Returns the dimension (length) of the embedding vector.
    #[inline]
    pub fn dim(&self) -> usize {
        self.data.len()
    }

    /// Returns the vector data as an `f32` slice.
    #[inline]
    pub fn as_slice(&self) -> &[f32] {
        &self.data
    }

    /// Computes the Euclidean L2 norm of the vector.
    pub fn l2_norm(&self) -> f32 {
        self.data.iter().map(|x| x * x).sum::<f32>().sqrt()
    }

    /// Returns an L2-unit-normalized clone of this embedding.
    ///
    /// Guarded against zero and subnormal/near-zero vector norms (`norm < 1e-12`).
    /// Vectors with `norm < 1e-12` are returned unchanged to avoid division by subnormals
    /// resulting in `Inf` or `NaN`.
    pub fn normalize(&self) -> Self {
        let norm = self.l2_norm();
        // Threshold 1e-12 is chosen to safely catch subnormal or near-zero floats
        // across high-dimensional embeddings while preventing Inf/NaN after division.
        if norm < 1e-12 {
            return self.clone();
        }
        Self::new(self.data.iter().map(|x| x / norm).collect())
    }
}

/// A scored search result.
#[derive(Debug, Clone, Copy, PartialEq, Serialize, Deserialize)]
// ANCHOR[contextra-types:DOC-SCORED]
pub struct ScoredDocument {
    /// Identifier of the scored document.
    pub doc_id: DocId,
    /// Relevance or similarity score.
    pub score: f32,
}

impl ScoredDocument {
    /// Creates a new `ScoredDocument` with document ID and score.
    pub fn new(doc_id: DocId, score: f32) -> Self {
        Self { doc_id, score }
    }
}

/// Result of cross-encoder reranking operation for a candidate item.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
// ANCHOR[contextra-types:DOC-RERANK]
pub struct RerankResult {
    /// Rank position after reranking (0-based).
    pub index: usize,
    /// Original index in the input candidate array.
    pub original_index: usize,
    /// Raw model output score or logit.
    pub score: f32,
    /// Calibrated relevance score (e.g., via Platt scaling or isotonic regression) in [0.0, 1.0].
    pub calibrated_score: f32,
}
