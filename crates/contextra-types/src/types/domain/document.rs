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
    #[expect(
        clippy::cast_possible_truncation,
        reason = "f64-Zwischenergebnis wird bewusst auf f32 verengt; Endlichkeit wird danach geprüft"
    )]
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

        let dist: f64 = match self {
            Self::Cosine => {
                // Akkumulation in f64: Quadrate von 1e-30 unterlaufen und von 1e20 überlaufen in f32 (S10).
                let mut dot = 0.0_f64;
                let mut norm_a = 0.0_f64;
                let mut norm_b = 0.0_f64;
                for (x, y) in a.iter().zip(b.iter()) {
                    let (x, y) = (f64::from(*x), f64::from(*y));
                    dot += x * y;
                    norm_a += x * x;
                    norm_b += y * y;
                }
                if norm_a == 0.0 || norm_b == 0.0 {
                    1.0_f64
                } else {
                    // Floating-point rounding errors on nearly parallel or identical vectors can cause dot / (norm_a.sqrt() * norm_b.sqrt())
                    // to slightly exceed 1.0, producing negative distances.
                    // Cosine distance is mathematically restricted to [0.0, 2.0] as cosine similarity ∈ [-1.0, 1.0].
                    let dist = 1.0 - (dot / (norm_a.sqrt() * norm_b.sqrt()));
                    dist.clamp(0.0, 2.0)
                }
            }
            Self::Euclidean => {
                let mut sum = 0.0_f64;
                for (x, y) in a.iter().zip(b.iter()) {
                    let diff = f64::from(*x) - f64::from(*y);
                    sum += diff * diff;
                }
                sum.max(0.0).sqrt()
            }
            Self::DotProduct => {
                let mut dot = 0.0_f64;
                for (x, y) in a.iter().zip(b.iter()) {
                    dot += f64::from(*x) * f64::from(*y);
                }
                -dot // Negative dot product for distance
            }
        };

        // Ergebnis muss in f32 darstellbar sein; sonst würde `as f32` stillschweigend zu Inf.
        let dist = dist as f32;
        if !dist.is_finite() {
            return Err(ContextraError::InvalidInput(
                "Distance computation resulted in a non-finite value (NaN or Inf)".into(),
            ));
        }

        Ok(dist)
    }
}

/// Vector embedding representation.
#[derive(Clone, Serialize, Deserialize)]
// ANCHOR[contextra-types:DOC-EMBEDDING]
pub struct Embedding {
    /// Raw vector data elements.
    pub data: Vec<f32>,
}

// Vektoren sind aus Inhalten abgeleitet und gehören nicht in Protokolle.
impl std::fmt::Debug for Embedding {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("Embedding")
            .field("dim", &self.data.len())
            .finish()
    }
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
    #[expect(
        clippy::cast_possible_truncation,
        reason = "f64-Zwischenergebnis wird bewusst auf f32 verengt; Endlichkeit wird danach geprüft"
    )]
    pub fn l2_norm(&self) -> f32 {
        self.l2_norm_f64() as f32
    }

    /// L2-Norm mit f64-Akkumulation (kein Unter-/Überlauf der Quadrate für Beträge um 1e-30 oder 1e20).
    fn l2_norm_f64(&self) -> f64 {
        self.data
            .iter()
            .map(|x| f64::from(*x) * f64::from(*x))
            .sum::<f64>()
            .sqrt()
    }

    /// Returns an L2-unit-normalized clone of this embedding.
    ///
    /// Die Norm wird in f64 berechnet, daher werden auch sehr kleine (1e-30) und sehr große
    /// (1e20) Beträge korrekt normalisiert. Nur der exakte Nullvektor (Norm 0) oder eine
    /// nicht endliche Norm bleibt unverändert, damit weder `Inf` noch `NaN` entstehen.
    #[expect(
        clippy::cast_possible_truncation,
        reason = "f64-Zwischenergebnis wird bewusst auf f32 verengt; Endlichkeit wird danach geprüft"
    )]
    pub fn normalize(&self) -> Self {
        let norm = self.l2_norm_f64();
        if norm == 0.0 || !norm.is_finite() {
            return self.clone();
        }
        Self::new(
            self.data
                .iter()
                .map(|x| (f64::from(*x) / norm) as f32)
                .collect(),
        )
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
