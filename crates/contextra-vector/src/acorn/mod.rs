// FILE-CONTEXT
// ZWECK: Prädikatsagnostischer Suchpfad (ACORN-Muster, Patel et al. 2024).
// INVARIANTEN: FilteredIndex Trait; Zero Panic; Ring-0 Algorithmen.

use crate::types::ChunkSlot;

/// Schwellwert für den kostenbasierten exakten SQ8-Bitmap-Scan (`B-351`):
/// Für `|allowed| <= EXACT_SQ8_SCAN_THRESHOLD` liefert der exakte Scan 100 % Recall
/// ohne Graph-Fragmentierung.
pub const EXACT_SQ8_SCAN_THRESHOLD: usize = 5_000;

/// Kostenbasierter exakter SQ8-Bitmap-Scan für Pre-Scope-Filter (`B-351`).
///
/// Führt bei `allowed.len() <= EXACT_SQ8_SCAN_THRESHOLD` direkt den exakten
/// SQ8-Scan über `allowed` mit optionalem [`crate::flat::RescoreReader`] aus.
#[cfg_attr(
    not(test),
    expect(dead_code, reason = "wird von B-709 in contextra-engine verdrahtet")
)]
pub(crate) fn exact_sq8_bitmap_scan(
    flat: &crate::flat::FlatIndex,
    query: &[f32],
    k: usize,
    allowed: &roaring::RoaringBitmap,
    rescore: Option<&dyn crate::flat::RescoreReader>,
) -> crate::error::Result<Vec<(ChunkSlot, f32)>> {
    let mut out = Vec::new();
    let mut scratch = crate::flat::FlatScratch::default();
    flat.search_with_rescore(query, k, allowed, rescore, &mut scratch, &mut out)?;
    Ok(out)
}

/// Prädikatsagnostischer Suchpfad (ACORN-Muster, Patel et al. 2024).
/// Im Gegensatz zu Post-Filtering wird das Prädikat WÄHREND der Graph-Traversal ausgewertet,
/// mit 2-Hop-Expansion (ACORN-1) zur Konnektivitätssicherung bei hoher Selektivität.
pub trait FilteredIndex {
    type Predicate: ?Sized;

    fn search_knn_acorn(
        &self,
        query: &[f32],
        k: usize,
        predicate: &Self::Predicate,
        gamma: u32,
    ) -> Result<Vec<(ChunkSlot, f32)>, AcornError>;
}

/// Errors occurring during ACORN search or graph traversal operations.
#[derive(Debug)]
pub enum AcornError {
    /// Dimension mismatch between query and vector database points.
    DimensionMismatch {
        /// Expected dimension.
        expected: usize,
        /// Provided query dimension.
        got: usize,
    },

    /// Invalid search parameter k (e.g. k = 0).
    InvalidK {
        /// Requested k value.
        k: usize,
    },

    /// Invalid gamma augmentation factor.
    InvalidGamma(u32),

    /// Internal calculation or traversal error.
    Internal(String),
}

impl std::fmt::Display for AcornError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            AcornError::DimensionMismatch { expected, got } => {
                write!(f, "Invalid query dimension: expected {expected}, got {got}")
            }
            AcornError::InvalidK { k } => {
                write!(f, "Requested k ({k}) is invalid or zero")
            }
            AcornError::InvalidGamma(gamma) => {
                write!(f, "Invalid gamma factor: {gamma}")
            }
            AcornError::Internal(msg) => {
                write!(f, "Internal ACORN error: {msg}")
            }
        }
    }
}

impl std::error::Error for AcornError {}
