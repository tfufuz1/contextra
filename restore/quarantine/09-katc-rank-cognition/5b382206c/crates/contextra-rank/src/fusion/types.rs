//! # Typdefinitionen der Signal-Fusion (`types`)
//!
//! **Ring:** Ring 0 (Ranking & Kalibrierung)
//!
//! Enthält grundlegende Datenstrukturen für Retrieval-Ergebnisse, aggregierte Fusionsergebnisse,
//! Herkunftsnachweise (Provenance) und Fehlerrichtlinien bei Signalausfällen.

use ahash::AHashMap;
use serde::{Deserialize, Serialize};

/// Maximale Anzahl an Suchergebnissen für Top-K-Buffer.
pub const MAX_SEARCH_K: usize = 10_000;

/// Opake Dokumentidentität für `contextra-rank`.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
pub struct DocId(pub u64);

impl DocId {
    /// Erzeugt eine `DocId` aus einer hexadezimalen oder numerischen Zeichenkette.
    pub fn from_key(key: &str) -> Result<Self, String> {
        if let Ok(val) = key.parse::<u64>() {
            return Ok(DocId(val));
        }
        if let Some(stripped) = key
            .strip_prefix("doc_")
            .or_else(|| key.strip_prefix("doc-"))
        {
            if let Ok(val) = stripped.parse::<u64>() {
                return Ok(DocId(val));
            }
        }
        let mut hasher = ahash::AHasher::default();
        std::hash::Hash::hash(key, &mut hasher);
        use std::hash::Hasher;
        Ok(DocId(hasher.finish()))
    }
}

impl std::fmt::Display for DocId {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl From<u64> for DocId {
    fn from(val: u64) -> Self {
        DocId(val)
    }
}

impl From<DocId> for u64 {
    fn from(id: DocId) -> Self {
        id.0
    }
}

#[cfg(feature = "types-compat")]
impl From<contextra_types::DocId> for DocId {
    #[allow(clippy::cast_possible_truncation)]
    fn from(id: contextra_types::DocId) -> Self {
        DocId(id.inner())
    }
}

#[cfg(feature = "types-compat")]
impl From<DocId> for contextra_types::DocId {
    fn from(id: DocId) -> Self {
        contextra_types::DocId::new(id.0)
    }
}

/// Konfigurations-Fingerprint zur Validierung und Cache-Invalidierung.
#[derive(Debug, Clone, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct ConfigFingerprint {
    /// Identifikator oder Hash der Modell-/Promptkonfiguration.
    pub hash: [u8; 32],
}

impl ConfigFingerprint {
    /// Null-Fingerprint.
    pub const ZERO: Self = ConfigFingerprint { hash: [0u8; 32] };

    /// Erzeugt einen Fingerprint aus Modell, Quantisierung, Template und Temperatur.
    pub fn new(
        model_id: impl Into<String>,
        quantization: impl Into<String>,
        prompt_template: &str,
        temperature: f32,
    ) -> Self {
        let mut hasher = ahash::AHasher::default();
        std::hash::Hash::hash(&model_id.into(), &mut hasher);
        std::hash::Hash::hash(&quantization.into(), &mut hasher);
        std::hash::Hash::hash(prompt_template, &mut hasher);
        std::hash::Hash::hash(&temperature.to_bits(), &mut hasher);
        use std::hash::Hasher;
        let h1 = hasher.finish();
        let mut hash = [0u8; 32];
        hash[..8].copy_from_slice(&h1.to_le_bytes());
        hash[8..16].copy_from_slice(&h1.rotate_left(13).to_le_bytes());
        hash[16..24].copy_from_slice(&h1.rotate_left(29).to_le_bytes());
        hash[24..32].copy_from_slice(&h1.rotate_left(47).to_le_bytes());
        ConfigFingerprint { hash }
    }

    /// Erzeugt einen Fingerprint aus einem 32-Byte-Array.
    pub const fn from_bytes(bytes: [u8; 32]) -> Self {
        ConfigFingerprint { hash: bytes }
    }

    /// Gibt die rohen Bytes des Fingerprints zurück.
    pub fn as_bytes(&self) -> &[u8; 32] {
        &self.hash
    }
}

#[cfg(feature = "types-compat")]
impl From<contextra_types::ConfigFingerprint> for ConfigFingerprint {
    fn from(fp: contextra_types::ConfigFingerprint) -> Self {
        ConfigFingerprint {
            hash: fp.prompt_template_hash,
        }
    }
}

/// Fusionsstrategie für hybride Suchen.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum FusionStrategy {
    /// Standard Reciprocal Rank Fusion mit k=60.
    #[default]
    Rrf,
    /// Score-normalisierte gewichtete lineare Kombination.
    ScoreNormalized,
}

#[cfg(feature = "types-compat")]
impl From<contextra_types::FusionStrategy> for FusionStrategy {
    fn from(s: contextra_types::FusionStrategy) -> Self {
        match s {
            contextra_types::FusionStrategy::Rrf => FusionStrategy::Rrf,
            contextra_types::FusionStrategy::ScoreNormalized => FusionStrategy::ScoreNormalized,
        }
    }
}

#[cfg(feature = "types-compat")]
impl From<FusionStrategy> for contextra_types::FusionStrategy {
    fn from(s: FusionStrategy) -> Self {
        match s {
            FusionStrategy::Rrf => contextra_types::FusionStrategy::Rrf,
            FusionStrategy::ScoreNormalized => contextra_types::FusionStrategy::ScoreNormalized,
        }
    }
}

/// Richtlinie bei Signal-Fehlern.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
#[serde(rename_all = "snake_case")]
pub enum SignalFailurePolicy {
    /// Bricht die Suche ab.
    #[default]
    Fail,
    /// Setzt die Suche mit reduzierten Signalen fort.
    Degrade,
}

#[cfg(feature = "types-compat")]
impl From<contextra_types::OnSignalFailure> for SignalFailurePolicy {
    fn from(p: contextra_types::OnSignalFailure) -> Self {
        match p {
            contextra_types::OnSignalFailure::Fail => SignalFailurePolicy::Fail,
            contextra_types::OnSignalFailure::Degrade => SignalFailurePolicy::Degrade,
        }
    }
}

#[cfg(feature = "types-compat")]
impl From<SignalFailurePolicy> for contextra_types::OnSignalFailure {
    fn from(p: SignalFailurePolicy) -> Self {
        match p {
            SignalFailurePolicy::Fail => contextra_types::OnSignalFailure::Fail,
            SignalFailurePolicy::Degrade => contextra_types::OnSignalFailure::Degrade,
        }
    }
}

/// Signal-Fusionsstrategien pro Kanal.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize, Default)]
pub struct SignalFusionStrategies {
    /// Strategie für Vektor.
    pub vector: FusionStrategy,
    /// Strategie für Text.
    pub text: FusionStrategy,
    /// Strategie für Graph.
    pub graph: FusionStrategy,
}

impl SignalFusionStrategies {
    /// Gibt die Fusionsstrategie für ein bestimmtes Signal ("vector", "text", "graph") zurück.
    pub fn strategy_for_signal(&self, signal_name: &str) -> FusionStrategy {
        match signal_name {
            "vector" => self.vector,
            "text" => self.text,
            "graph" => self.graph,
            _ => FusionStrategy::Rrf,
        }
    }
}

impl From<FusionStrategy> for SignalFusionStrategies {
    fn from(s: FusionStrategy) -> Self {
        Self {
            vector: s,
            text: s,
            graph: s,
        }
    }
}

#[cfg(feature = "types-compat")]
impl From<contextra_types::SignalFusionStrategies> for SignalFusionStrategies {
    fn from(s: contextra_types::SignalFusionStrategies) -> Self {
        SignalFusionStrategies {
            vector: s.vector.into(),
            text: s.text.into(),
            graph: s.graph.into(),
        }
    }
}

#[cfg(feature = "types-compat")]
impl From<SignalFusionStrategies> for contextra_types::SignalFusionStrategies {
    fn from(s: SignalFusionStrategies) -> Self {
        contextra_types::SignalFusionStrategies {
            vector: s.vector.into(),
            text: s.text.into(),
            graph: s.graph.into(),
        }
    }
}

/// Fusionsgewichte für die Normalisierung.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct FusionWeights {
    /// Vektor-Gewicht.
    pub vector: f32,
    /// Text-Gewicht.
    pub text: f32,
    /// Graph-Gewicht.
    pub graph: f32,
    /// Zusätzliche Gewichte.
    pub metadata: f32,
}

/// Default-RRF-Gewichte (Vektor, Text, Graph): `1.0 : 0.65 : 0.35` (`docs/SPEC.md` §8.2),
/// auf Summe 1 normiert. Muss `contextra_types::DEFAULT_RRF_WEIGHTS` entsprechen.
pub(crate) const DEFAULT_RRF_WEIGHTS: (f32, f32, f32) = (0.5, 0.325, 0.175);

impl Default for FusionWeights {
    fn default() -> Self {
        let (vector, text, graph) = DEFAULT_RRF_WEIGHTS;
        Self {
            vector,
            text,
            graph,
            metadata: 0.0,
        }
    }
}

#[cfg(feature = "types-compat")]
impl From<contextra_types::FusionWeights> for FusionWeights {
    fn from(w: contextra_types::FusionWeights) -> Self {
        FusionWeights {
            vector: w.vector(),
            text: w.text(),
            graph: w.graph(),
            metadata: 0.0,
        }
    }
}

pub fn map_is_empty<K, V, S>(m: &ahash::AHashMap<K, V, S>) -> bool {
    m.is_empty()
}

// ADR-098 (Token-Schätzung für ContextChunk: f64 -> usize Konvertierung)
#[cfg(feature = "types-compat")]
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
pub(super) fn estimate_tokens(text: &str) -> usize {
    if text.is_empty() {
        return 0;
    }
    let words = text.split_whitespace().count();
    let chars = text.chars().count();
    let est = (words as f64 * 1.3).max(chars as f64 / 4.0).ceil();
    if est.is_finite() && est >= 0.0 {
        usize::try_from(est.clamp(0.0, usize::MAX as f64) as u64).unwrap_or(0)
    } else {
        0
    }
}
#[cfg(feature = "types-compat")]
impl TryFrom<SearchResult> for contextra_types::ContextChunk {
    type Error = contextra_types::ContextraError;

    fn try_from(r: SearchResult) -> std::result::Result<Self, Self::Error> {
        let doc_id = contextra_types::DocId::from_key(&r.id).map_err(|e| {
            contextra_types::ContextraError::InvalidInput(
                format!("SearchResult-ID '{}' ungültig: {e}", r.id).into(),
            )
        })?;
        let content = r
            .metadata
            .as_ref()
            .and_then(|m| m.get("text").or_else(|| m.get("content")))
            .and_then(|t| t.as_str())
            .unwrap_or("")
            .to_string();
        let token_count = estimate_tokens(&content);
        let links: Vec<contextra_types::MemoryLink> =
            match r.metadata.as_ref().and_then(|m| m.get("links")) {
                Some(v) => serde_json::from_value(v.clone()).map_err(|e| {
                    contextra_types::ContextraError::Serialization(
                        format!("invalid metadata.links: {e}").into(),
                    )
                })?,
                None => Vec::new(),
            };
        Ok(contextra_types::ContextChunk {
            doc_id,
            content,
            relevance: r.score,
            token_count,
            metadata: r.metadata,
            contextual_prefix: None,
            links,
        })
    }
}

/// Provenance record for fused search result.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
/// Auditierbarer Herkunftsnachweis (Provenance) über alle beteiligten Retrieval-Kanäle.
pub struct ProvenanceRecord {
    /// Distance score from vector search signal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vector_distance: Option<f32>,

    /// BM25 score from text search signal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bm25_score: Option<f32>,

    /// Score from graph search signal.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub graph_score: Option<f32>,

    /// Rerank score.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rerank_score: Option<f32>,

    /// Per-signal rank map.
    #[serde(default, skip_serializing_if = "map_is_empty")]
    pub signal_ranks: AHashMap<String, u32>,

    /// Source collection name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_collection: Option<String>,

    /// Underlying index type name.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub index_type: Option<String>,

    /// Per-signal contribution details.
    #[serde(default, skip_serializing_if = "map_is_empty")]
    pub signal_contributions: AHashMap<String, SignalContribution>,

    /// Resonance coherence bonus value.
    #[serde(default)]
    pub coherence_bonus: f32,
}

impl ProvenanceRecord {
    /// Constructs a `ProvenanceRecord` synthesized from source document IDs.
    pub fn synthesized_from(source_doc_ids: &[DocId]) -> Self {
        let mut signal_ranks = AHashMap::new();
        for (idx, id) in source_doc_ids.iter().enumerate() {
            let rank_u32 = u32::try_from(idx.saturating_add(1)).unwrap_or(u32::MAX);
            signal_ranks.insert(id.0.to_string(), rank_u32);
        }
        ProvenanceRecord {
            index_type: Some("consolidated".to_string()),
            signal_ranks,
            ..Default::default()
        }
    }

    #[cfg(feature = "types-compat")]
    /// Synthesized from contextra_types::DocId.
    pub fn synthesized_from_types(source_doc_ids: &[contextra_types::DocId]) -> Self {
        let local_ids: Vec<DocId> = source_doc_ids.iter().copied().map(DocId::from).collect();
        Self::synthesized_from(&local_ids)
    }
}

/// Signal contribution details.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
/// Beitrag eines einzelnen Signals zum aggregierten RRF-Score.
pub struct SignalContribution {
    /// Raw score before normalization/fusion.
    pub raw_score: f32,
    /// 1-based rank in the signal's result list.
    pub rank: u32,
    /// Calculated RRF or normalized contribution.
    pub rrf_contribution: f32,
}

/// Crate-lokaler Typ für gerankte/fusionierte Elemente.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct ScoredItem {
    /// Eindeutiger Dokument- oder Elementbezeichner.
    pub id: String,
    /// Punktwert / Ähnlichkeitswert / Fusionswert.
    pub score: f32,
    /// Optionaler strukturierter Herkunftsnachweis.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provenance: Option<ProvenanceRecord>,
}

impl ScoredItem {
    /// Erzeugt ein neues `ScoredItem` ohne Provenienz.
    pub fn new(id: impl Into<String>, score: f32) -> Self {
        Self {
            id: id.into(),
            score,
            provenance: None,
        }
    }

    /// Fügt dem Element Provenienzinformationen hinzu.
    pub fn with_provenance(mut self, provenance: ProvenanceRecord) -> Self {
        self.provenance = Some(provenance);
        self
    }
}

impl From<SearchResult> for ScoredItem {
    fn from(r: SearchResult) -> Self {
        Self {
            id: r.id,
            score: r.score,
            provenance: r.provenance,
        }
    }
}

impl From<ScoredItem> for SearchResult {
    fn from(item: ScoredItem) -> Self {
        Self {
            id: item.id,
            score: item.score,
            metadata: None,
            matched_signals: Vec::new(),
            provenance: item.provenance,
        }
    }
}

/// Individual search result candidate for fusion.
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
/// Standard-Suchergebnis eines einzelnen Retrieval-Signals oder einer Fusionsstufe.
pub struct SearchResult {
    /// Document or memory entry identifier.
    pub id: String,
    /// Fused score value.
    pub score: f32,
    /// Document metadata payload.
    pub metadata: Option<serde_json::Value>,
    /// List of matched signal names.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub matched_signals: Vec<String>,
    /// Optional provenance record.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub provenance: Option<ProvenanceRecord>,
}

/// Type alias for fused score output item.
/// Aggregierter Fusionswert eines Dokuments (Typ-Alias auf SearchResult).
pub type FusedScore = SearchResult;

/// Query retrieval signal identifier.
///
/// # Abgrenzung
/// Dieser Typ (`contextra_rank::fusion::Signal`) bezeichnet die spezifische Suchsignal-Art
/// (z. B. `Vector`, `Text`, `Graph`) innerhalb von Suchberichten (`SearchReport`) der Fusion.
/// Er unterscheidet sich von `contextra_types::Signal`, welches temporale bzw. System-Signale
/// repräsentiert.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
/// Kennzeichnung der Signalherkunft.
pub enum Signal {
    /// Dense vector similarity signal.
    Vector,
    /// Full-text BM25 keyword signal.
    Text,
    /// Graph entity relationship signal.
    Graph,
}

impl std::fmt::Display for Signal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Signal::Vector => write!(f, "vector"),
            Signal::Text => write!(f, "text"),
            Signal::Graph => write!(f, "graph"),
        }
    }
}

/// Execution report for search query execution.
#[derive(Debug, Clone, PartialEq, Default, Serialize, Deserialize)]
/// Detaillierter Audit-Report über den Fusions- und Suchablauf.
pub struct SearchReport {
    /// List of signals that failed during query execution when using Degrade policy.
    pub degraded_signals: Vec<Signal>,
    /// Warnings captured during query processing (e.g. anchor entity mismatch).
    pub warnings: Vec<String>,
    /// Number of adaptive candidate overfetch stages executed (1, 2, or 3).
    pub overfetch_stages: u8,
}

#[cfg(all(test, feature = "types-compat"))]
mod default_weight_tests {
    #[test]
    fn rank_and_types_defaults_agree() {
        assert_eq!(
            super::DEFAULT_RRF_WEIGHTS,
            contextra_types::DEFAULT_RRF_WEIGHTS
        );
    }
}
