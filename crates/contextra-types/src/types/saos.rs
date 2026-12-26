//! Signal-Fusionsgewichte sowie `ContextChunk` & `ContextWindow` für LLMs.
//!
//! # Architektur-Rolle: Ring 0 (Hybride Multi-Signal-Suche)
//!
//! Dieses Modul stellt bereit:
//! - `FusionWeights`: Auf 1.0 normalisierte Gewichte für Vektor-, Text- und Graph-Signale.
//! - `ContextChunk` & `ContextWindow`: Für LLMs aufbereitete Textsegmente inklusive Tokenzählung und Zettelkasten-Links.

use super::domain::DocId;
use crate::error::{ContextraError, Result};
use serde::{Deserialize, Serialize};

/// Normalized fusion weights for hybrid search.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(try_from = "FusionWeightsRoh", deny_unknown_fields)]
// ANCHOR[contextra-types:SAOS-WEIGHTS]
pub struct FusionWeights {
    vector: f32,
    text: f32,
    graph: f32,
    /// Reserved for future metadata-signal fusion; currently always 0.0. Do not expose a public constructor parameter for this until the fusion logic is implemented (see TRACKING-ISSUE #144).
    metadata: f32,
}

/// Default-RRF-Gewichte (Vektor, Text, Graph): `1.0 : 0.65 : 0.35` (`docs/SPEC.md` §8.2),
/// auf Summe 1 normiert. Die RRF-Reihenfolge hängt nur vom Verhältnis ab.
/// Zentrale RRF-Konstante `k` (SPEC §8.3, Invariante `I-RNK-2`).
pub const RRF_K: u32 = 60;

/// Kanonische Standard-RRF-Gewichte `(vector, text, graph)` nach SPEC §8.3.
pub const DEFAULT_RRF_WEIGHTS: (f32, f32, f32) = (0.5, 0.325, 0.175);

/// Ungeprüfte Wire-Form von [`FusionWeights`]; die Prüfung läuft über [`FusionWeights::new`].
#[derive(Deserialize)]
#[serde(deny_unknown_fields)]
struct FusionWeightsRoh {
    vector: f32,
    text: f32,
    graph: f32,
    #[serde(default)]
    metadata: f32,
}

impl TryFrom<FusionWeightsRoh> for FusionWeights {
    type Error = ContextraError;

    fn try_from(roh: FusionWeightsRoh) -> Result<Self> {
        if roh.metadata != 0.0 {
            return Err(ContextraError::InvalidInput(
                "Fusion weight 'metadata' is reserved and must be 0.0".into(),
            ));
        }
        Self::new(roh.vector, roh.text, roh.graph)
    }
}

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

impl FusionWeights {
    /// Creates 3-signal fusion weights (vector, text, graph) summing to 1.0.
    pub fn new(vector: f32, text: f32, graph: f32) -> Result<Self> {
        if vector.is_nan() || text.is_nan() || graph.is_nan() {
            return Err(ContextraError::InvalidInput(
                "Fusion weights must not be NaN".into(),
            ));
        }
        if !vector.is_finite() || !text.is_finite() || !graph.is_finite() {
            return Err(ContextraError::InvalidInput(
                "Fusion weights must be finite numbers".into(),
            ));
        }
        // FIND-COR-004: Guard against negative weights
        if vector < 0.0 || text < 0.0 || graph < 0.0 {
            return Err(ContextraError::InvalidInput(
                "Fusion weights must be non-negative".into(),
            ));
        }
        let sum = vector + text + graph;
        if (sum - 1.0).abs() > 1e-6 {
            return Err(ContextraError::InvalidInput(
                format!("Fusion weights must sum exactly to 1.0, got {sum}").into(),
            ));
        }
        Ok(Self {
            vector,
            text,
            graph,
            metadata: 0.0,
        })
    }

    /// Returns the vector signal weight component.
    pub fn vector(&self) -> f32 {
        self.vector
    }

    /// Returns the text signal weight component.
    pub fn text(&self) -> f32 {
        self.text
    }

    /// Returns the graph signal weight component.
    pub fn graph(&self) -> f32 {
        self.graph
    }
}

/// A chunk of context for LLM budget allocation.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
// ANCHOR[contextra-types:SAOS-CHUNK]
pub struct ContextChunk {
    /// Document identifier associated with this chunk.
    pub doc_id: DocId,
    /// Text content of the chunk.
    pub content: String,
    /// Computed relevance score.
    pub relevance: f32,
    /// Estimated token count for LLM context calculation.
    pub token_count: usize,
    /// Optional metadata associated with the chunk.
    pub metadata: Option<serde_json::Value>,
    /// LLM-generiertes Kontextpräfix (50–100 Tokens).
    /// None = kein Contextual Retrieval für diesen Chunk.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub contextual_prefix: Option<String>,
    /// Zettelkasten Memory Links associated with this chunk.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub links: Vec<crate::types::domain::MemoryLink>,
}

impl ContextChunk {
    /// Kombinierten Text für Text-Indizierung und Embedding.
    /// Entspricht dem etablierten Contextual-Schema: prefix + "\n\n" + content.
    ///
    /// Allokiert nur wenn `contextual_prefix` gesetzt. Akzeptabel für
    /// Ingestion-Pipeline (1× pro Chunk, kein Hot-Path).
    pub fn combined_text_owned(&self) -> String {
        match &self.contextual_prefix {
            Some(prefix) if !prefix.is_empty() => {
                let mut combined = String::with_capacity(prefix.len() + 2 + self.content.len());
                combined.push_str(prefix);
                combined.push_str("\n\n");
                combined.push_str(&self.content);
                combined
            }
            _ => self.content.clone(),
        }
    }

    /// Kombinierter Token-Count (Heuristik: chars/4 ≈ Tokens).
    /// Verwendet für Budget-Management in `contextra-engine/src/context.rs`.
    pub fn combined_token_count(&self) -> usize {
        match &self.contextual_prefix {
            Some(p) if !p.is_empty() => self.token_count.saturating_add(p.len() / 4),
            _ => self.token_count,
        }
    }

    /// Gibt true zurück wenn contextual_prefix gesetzt und nicht leer.
    pub fn has_context_prefix(&self) -> bool {
        self.contextual_prefix
            .as_deref()
            .is_some_and(|p| !p.is_empty())
    }
}

/// An aggregated context window constrained by a token budget.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
// ANCHOR[contextra-types:SAOS-WINDOW]
pub struct ContextWindow {
    /// List of included context chunks.
    pub chunks: Vec<ContextChunk>,
    /// Total aggregated token count.
    pub total_tokens: usize,
    /// Indicates whether context chunks were truncated to fit the budget.
    pub truncated: bool,
}

impl std::fmt::Display for ContextWindow {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        for (i, chunk) in self.chunks.iter().enumerate() {
            if i > 0 {
                writeln!(f)?;
            }
            write!(f, "{}", chunk.content)?;
        }
        Ok(())
    }
}

/// Individual retrieval signal (vector, text, graph) in multi-signal hybrid search.
///
/// # Abgrenzung
/// Dieser Typ `contextra_types::Signal` beschreibt das ungewichtete Domänen-Enum der drei
/// primären Suchkanäle (`Vector`, `Text`, `Graph`) für das Query-Interface systemweit.
/// Im Gegensatz dazu ist `contextra_rank::fusion::types::Signal` eine interne Signal-Repräsentation
/// der Rank-Engine zur Gewichtsmodulation und Z-Score/RRF-Kalibrierung.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
// ANCHOR[contextra-types:SAOS-SIGNAL]
pub enum Signal {
    /// Dense vector embedding search signal.
    Vector,
    /// Lexical full-text search signal.
    Text,
    /// Graph traversal / PageRank signal.
    Graph,
}

impl std::fmt::Display for Signal {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Vector => write!(f, "Vector"),
            Self::Text => write!(f, "Text"),
            Self::Graph => write!(f, "Graph"),
        }
    }
}

/// Strategy for handling actual signal failures during hybrid search orchestration (Spec Teil 6.5).
///
/// **Semantik**:
/// - `Fail` (Default): If an individual signal fails due to an underlying internal error
///   (e.g., vector index failure or timeout), the search aborts immediately and returns a
///   structured error (`ContextraError`) explicitly identifying the failing signal.
/// - `Degrade`: If an individual signal fails, the search logs a warning and proceeds with
///   fusion across the remaining successful signals. The returned results bear a non-empty
///   `degraded_signals` list detailing which signals failed.
///
/// *Note*: An empty but valid result from a signal (e.g. no documents matched lexical text or zero vector)
/// is NOT a signal failure and does not trigger this behavior.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, Serialize, Deserialize)]
// ANCHOR[contextra-types:SAOS-FAILPOLICY]
pub enum OnSignalFailure {
    /// Abort hybrid search and return an error on signal failure (Default per Spec Teil 6.5 P1).
    #[default]
    Fail,
    /// Degrade search gracefully using remaining active signals and report failed signals in `degraded_signals`.
    Degrade,
}

/// Output of a query rewriter containing text, semantic, and graph anchor reformulations.
#[derive(Clone, PartialEq, Default, Serialize, Deserialize)]
// ANCHOR[contextra-types:SAOS-REWRITE]
pub struct QueryRewriteOutput {
    /// Textual reformulation intended for lexical keyword search.
    pub text_query: Option<String>,
    /// Semantic reformulation intended for dense vector embedding search.
    pub semantic_query: Option<String>,
    /// Extracted anchor entity identifiers or names intended for graph traversal search.
    #[serde(default, skip_serializing_if = "Vec::is_empty")]
    pub anchor_entities: Vec<String>,
}

impl QueryRewriteOutput {
    /// Creates a new `QueryRewriteOutput` with text, semantic, and anchor entity reformulations.
    pub fn new(
        text_query: Option<String>,
        semantic_query: Option<String>,
        anchor_entities: Vec<String>,
    ) -> Self {
        Self {
            text_query,
            semantic_query,
            anchor_entities,
        }
    }

    /// Returns `true` if all reformulation components are empty or None.
    pub fn is_empty(&self) -> bool {
        self.text_query.as_ref().is_none_or(|s| s.trim().is_empty())
            && self
                .semantic_query
                .as_ref()
                .is_none_or(|s| s.trim().is_empty())
            && self.anchor_entities.is_empty()
    }
}

/// Evaluated result for hybrid/4-signal search.
#[derive(Clone, PartialEq, Serialize, Deserialize)]
// ANCHOR[contextra-types:SAOS-SCOREDENTRY]
pub struct ScoredEntry {
    /// Unique result identifier.
    pub id: String,
    /// Combined final score after signal fusion.
    pub final_score: f32,
    /// Associated entry metadata.
    pub metadata: Option<serde_json::Value>,
}

// `Debug` landet in Protokollen und Panikmeldungen: Inhalte, Metadaten und Anfragetexte
// erscheinen dort nur als Länge bzw. Vorhandensein.
impl std::fmt::Debug for ContextChunk {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ContextChunk")
            .field("doc_id", &self.doc_id)
            .field("content_bytes", &self.content.len())
            .field("relevance", &self.relevance)
            .field("token_count", &self.token_count)
            .field("has_metadata", &self.metadata.is_some())
            .field("has_context_prefix", &self.has_context_prefix())
            .field("links", &self.links.len())
            .finish()
    }
}

impl std::fmt::Debug for QueryRewriteOutput {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("QueryRewriteOutput")
            .field(
                "text_query_bytes",
                &self.text_query.as_ref().map(String::len),
            )
            .field(
                "semantic_query_bytes",
                &self.semantic_query.as_ref().map(String::len),
            )
            .field("anchor_entities", &self.anchor_entities.len())
            .finish()
    }
}

impl std::fmt::Debug for ScoredEntry {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("ScoredEntry")
            .field("id_bytes", &self.id.len())
            .field("final_score", &self.final_score)
            .field("has_metadata", &self.metadata.is_some())
            .finish()
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
mod tests {
    use super::*;
    use crate::TokenBudget;

    #[test]
    fn test_fusion_weights_valid() {
        let w = FusionWeights::new(0.5, 0.5, 0.0).expect("valid"); // expect
        assert_eq!(w.vector(), 0.5);
        assert_eq!(w.text(), 0.5);
    }

    #[test]
    fn test_fusion_weights_invalid_sum() {
        let result = FusionWeights::new(0.5, 0.6, 0.0);
        assert!(result.is_err());
        if let Err(ContextraError::InvalidInput(msg)) = result {
            assert!(msg.contains("must sum exactly to 1.0"));
        } else {
            panic!("Expected InvalidInput error");
        }
    }

    #[test]
    fn test_fusion_weights_default_matches_spec_ratio() {
        let w = FusionWeights::default();
        let eps = 1e-6f32;
        assert!((w.text() / w.vector() - 0.65).abs() < eps);
        assert!((w.graph() / w.vector() - 0.35).abs() < eps);
        assert!((w.vector() + w.text() + w.graph() - 1.0).abs() < eps);
    }

    #[test]
    fn test_token_budget_edge_cases() {
        let budget = TokenBudget::new(100, 20);
        assert_eq!(budget.available(), 80);

        budget.consume(50);
        assert_eq!(budget.available(), 30);

        budget.consume(40); // Over consumption
        assert_eq!(budget.available(), 0);
        assert_eq!(budget.consumed(), 90);
    }

    #[test]
    fn test_fusion_weights_negative_or_infinite() {
        let res_neg = FusionWeights::new(-0.1, 0.6, 0.5);
        assert!(res_neg.is_err());
        if let Err(ContextraError::InvalidInput(msg)) = res_neg {
            assert_eq!(&*msg, "Fusion weights must be non-negative");
        }

        let res_inf = FusionWeights::new(f32::INFINITY, 0.5, 0.5);
        assert!(res_inf.is_err());
        if let Err(ContextraError::InvalidInput(msg)) = res_inf {
            assert_eq!(&*msg, "Fusion weights must be finite numbers");
        }
    }

    #[test]
    fn test_fusion_weights_nan() {
        let res = FusionWeights::new(f32::NAN, 0.5, 0.5);
        assert!(res.is_err());
        if let Err(ContextraError::InvalidInput(msg)) = res {
            assert_eq!(&*msg, "Fusion weights must not be NaN");
        } else {
            panic!("Expected InvalidInput error");
        }
    }

    proptest::proptest! {
        #[test]
        fn prop_fusion_weights_never_panics(
            v in proptest::num::f32::ANY,
            t in proptest::num::f32::ANY,
            g in proptest::num::f32::ANY,
        ) {
            let res = FusionWeights::new(v, t, g);
            if v.is_nan() || t.is_nan() || g.is_nan() {
                let err = res.expect_err("NaN inputs must return an error"); // expect allowed
                if let ContextraError::InvalidInput(msg) = err {
                    proptest::prop_assert_eq!(&*msg, "Fusion weights must not be NaN");
                } else {
                    proptest::prop_assert!(false, "Expected InvalidInput for NaN");
                }
            } else if !v.is_finite() || !t.is_finite() || !g.is_finite() {
                proptest::prop_assert!(res.is_err());
            }
        }
    }

    #[test]
    fn test_context_window_serialization() {
        let chunk = ContextChunk {
            doc_id: DocId::new(1),
            content: "hello".to_string(),
            relevance: 1.0,
            token_count: 1,
            metadata: None,
            contextual_prefix: None,
            links: Vec::new(),
        };
        let window = ContextWindow {
            chunks: vec![chunk],
            total_tokens: 1,
            truncated: false,
        };
        let ser = serde_json::to_string(&window).unwrap(); // unwrap
        let deser: ContextWindow = serde_json::from_str(&ser).unwrap(); // unwrap
        assert_eq!(deser.total_tokens, 1);
        assert_eq!(deser.chunks.len(), 1);
        assert!(deser
            .chunks
            .first()
            .expect("chunk")
            .contextual_prefix
            .is_none());
    }

    #[test]
    fn test_combined_text_with_prefix() {
        let chunk = ContextChunk {
            doc_id: DocId::new(1),
            content: "Raw content".to_string(),
            relevance: 1.0,
            token_count: 2,
            metadata: None,
            contextual_prefix: Some("Dokument Kontext".to_string()),
            links: Vec::new(),
        };
        assert_eq!(
            chunk.combined_text_owned(),
            "Dokument Kontext\n\nRaw content"
        );
        assert!(chunk.has_context_prefix());
    }

    #[test]
    fn test_combined_text_without_prefix_returns_content() {
        let chunk = ContextChunk {
            doc_id: DocId::new(1),
            content: "Raw content".to_string(),
            relevance: 1.0,
            token_count: 2,
            metadata: None,
            contextual_prefix: None,
            links: Vec::new(),
        };
        assert_eq!(chunk.combined_text_owned(), "Raw content");
        assert!(!chunk.has_context_prefix());
    }

    #[test]
    fn test_combined_text_empty_prefix_returns_content() {
        let chunk = ContextChunk {
            doc_id: DocId::new(1),
            content: "Raw content".to_string(),
            relevance: 1.0,
            token_count: 2,
            metadata: None,
            contextual_prefix: Some("".to_string()),
            links: Vec::new(),
        };
        assert_eq!(chunk.combined_text_owned(), "Raw content");
        assert!(!chunk.has_context_prefix());
    }

    #[test]
    fn test_serde_backward_compat_no_prefix_field() {
        let json = r#"{"doc_id":1,"content":"X","relevance":0.5,"token_count":1}"#;
        let chunk: ContextChunk = serde_json::from_str(json).expect("deserialize"); // expect
        assert!(chunk.contextual_prefix.is_none());
    }

    #[test]
    fn test_combined_token_count_with_prefix() {
        let chunk_no_prefix = ContextChunk {
            doc_id: DocId::new(1),
            content: "Raw content".to_string(),
            relevance: 1.0,
            token_count: 10,
            metadata: None,
            contextual_prefix: None,
            links: Vec::new(),
        };
        assert_eq!(chunk_no_prefix.combined_token_count(), 10);

        let chunk_with_prefix = ContextChunk {
            doc_id: DocId::new(1),
            content: "Raw content".to_string(),
            relevance: 1.0,
            token_count: 10,
            metadata: None,
            contextual_prefix: Some("1234567812345678".to_string()), // 16 chars -> +4 tokens
            links: Vec::new(),
        };
        assert_eq!(chunk_with_prefix.combined_token_count(), 14);
        assert!(chunk_with_prefix.combined_token_count() > chunk_with_prefix.token_count);
    }
}
