//! Semantische Retrieval-Strategie (Spec §9.5). Additiv, kein Breaking Change.
//!
//! # Zweck & Architektur-Rolle: Ring 0
//!
//! Dieses Modul definiert, welches der vier Retrieval-Signale (Vektor, Text, Graph, Recency)
//! bzw. welche Suchkombination bei einer Wissensabfrage priorisiert oder ausgewählt wird.
//!
//! # Abgrenzung
//! ACHTUNG: NICHT zu verwechseln mit dem früheren SLM-Profil-Routing (entfernte Crate)
//! (Cascade/ContextualBandit/FlowCorrectedThompson) — dieser Typ hier
//! beschreibt, WELCHES der vier Fusionssignale (§8) ein Bandit-Arm repräsentiert oder
//! welche Aggregationsstufe (z. B. globale Communities) abgefragt wird.

use core::fmt;

// ANCHOR[contextra-types:RETRIEVAL-001]
/// Semantische Retrieval-Strategie für Signal-Fusion (§8/§9).
#[non_exhaustive]
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, serde::Serialize, serde::Deserialize)]
// ANCHOR[contextra-types:RET-001]
/// Semantische Retrieval-Strategie für Signal-Fusion (§8/§9).
pub enum RetrievalStrategy {
    /// Vektorbasiertes semantisches Signal.
    Vector,
    /// Textbasiertes lexikalisches/sparse Signal.
    Text,
    /// Graphbasiertes Beziehungs-Signal.
    Graph,
    /// Hybrides Verbund-Signal.
    Hybrid,
    /// Nutzt LeanRAG-aggregierte Hyperkanten-Cluster statt Rohdokumente —
    /// für Fragen wie "Was sind die Hauptthemen in meiner Wissensbasis?".
    Global {
        /// Obergrenze der einbezogenen Community-Knoten.
        max_community_nodes: Option<usize>,
        /// Filtert Communities unterhalb dieser Mitgliederzahl heraus.
        min_community_size: Option<usize>,
    },
}

impl fmt::Display for RetrievalStrategy {
    // ANCHOR[contextra-types:RETRIEVAL-002]
    /// Formatiert die Retrieval-Strategie für Logging und Diagnosen.
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Vector => write!(f, "Vector"),
            Self::Text => write!(f, "Text"),
            Self::Graph => write!(f, "Graph"),
            Self::Hybrid => write!(f, "Hybrid"),
            Self::Global { .. } => write!(f, "Global"),
        }
    }
}

#[cfg(test)]
#[allow(
    clippy::disallowed_methods,
    reason = "D-93 gilt für Produktionscode; Tests werten Ok/Err gezielt aus"
)]
mod tests {
    use super::*;

    // NOTE: Prüft Display-Formatierung aller RetrievalStrategy-Varianten.
    #[test]
    fn test_retrieval_strategy_display() {
        assert_eq!(RetrievalStrategy::Vector.to_string(), "Vector");
        assert_eq!(RetrievalStrategy::Text.to_string(), "Text");
        assert_eq!(RetrievalStrategy::Graph.to_string(), "Graph");
        assert_eq!(RetrievalStrategy::Hybrid.to_string(), "Hybrid");
        assert_eq!(
            RetrievalStrategy::Global {
                max_community_nodes: Some(10),
                min_community_size: Some(3),
            }
            .to_string(),
            "Global"
        );
    }

    // NOTE: Prüft JSON-Serialisierung und Deserialisierung für alle Varianten inklusive Global.
    #[test]
    fn test_retrieval_strategy_serde_roundtrip() {
        let strategies = [
            RetrievalStrategy::Vector,
            RetrievalStrategy::Text,
            RetrievalStrategy::Graph,
            RetrievalStrategy::Hybrid,
            RetrievalStrategy::Global {
                max_community_nodes: Some(20),
                min_community_size: Some(5),
            },
            RetrievalStrategy::Global {
                max_community_nodes: None,
                min_community_size: None,
            },
        ];

        for strategy in strategies {
            let json = serde_json::to_string(&strategy).unwrap_or_default();
            let deserialized: RetrievalStrategy =
                serde_json::from_str(&json).unwrap_or(RetrievalStrategy::Vector);
            assert_eq!(strategy, deserialized);
        }
    }
}
