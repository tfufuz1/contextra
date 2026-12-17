//! # Contextra Rank (`contextra-rank`)
//!
//! **Ring:** Ring 0 (Ranking & Kalibrierung / Kernlogik)
//! **Klasse:** A
//! **Reifegrad:** stable
//!
//! ## Zweck des Crates
//! Dieses Crate implementiert Methoden zur Fusion und Kalibrierung
//! von Retrieval-Ergebnissen im Contextra-System. Dazu gehören:
//! - **Multi-Signal-Fusion:** Verknüpfung von Vektor-, Text- (BM25), Graph- und
//!   Rerank-Scores mittels reziproker Rangfusion (RRF = Reciprocal Rank Fusion)
//!   und score-basierter Normalisierung.
//! - **Kalibrierung:** Umwandlung von Roh-Scores in Wahrscheinlichkeiten via
//!   Isotonische Regression (PAVA = Pool-Adjacent Violators Algorithm).
//!
//! ## Einbindung und Abhängigkeiten
//! - **Konsumiert (Ring 0):** `contextra-types` (Domain-Typen), `contextra-ports` (Hardware-Abstraktionen).
//! - **Wird eingebunden von:** `contextra`, `contextra-engine`, `contextra-mcp`.

#![forbid(unsafe_code)]
#![warn(missing_docs)]
pub mod calibration;
pub mod error;
pub mod fusion;

pub use calibration::{calibrate_score, Calibrator, Clock, IsotonicCalibrator};
pub use error::{RankError, Result};
pub use fusion::{
    apply_resonance_bonus, fuse_search_results_with_strategy, g, modulate_and_renormalize_weights,
    reciprocal_rank_fusion, rrf_fuse, score_normalized_fusion_with_options,
    weighted_reciprocal_rank_fusion, weighted_reciprocal_rank_fusion_mrrf,
    weighted_reciprocal_rank_fusion_with_options, weighted_reciprocal_rank_fusion_with_priority,
    weights_to_signal_factors, BoundedTopK, ConfigFingerprint, DocId, FusionStrategy,
    FusionWeights, MetadataMergePriority, ProvenanceBuilder, ProvenanceRecord, ResonanceConfig,
    ScoredItem, SearchResult, SignalCalibrationContext, SignalContribution, SignalFailurePolicy,
    SignalFusionStrategies, SignalKind, MAX_SEARCH_K,
};
