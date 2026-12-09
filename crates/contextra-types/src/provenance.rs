//! # Provenienz-Typen (`provenance`)
//!
//! Auditierbare Herkunftsnachweise (`ProvenanceRecord`, `SignalContribution`)
//! und deterministische menschenlesbare Erklärungen für hybride Suchergebnisse
//! (`D-135`, SPEC §8.8).
//!
//! Verwendet `BTreeMap` statt `AHashMap`, damit die JSON-Serialisierung
//! deterministisch bleibt (SPEC R-3).

use crate::DocId;
use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

fn map_is_empty<K, V>(map: &BTreeMap<K, V>) -> bool {
    map.is_empty()
}

/// Auditierbarer Herkunftsnachweis (Provenance) über alle beteiligten Retrieval-Kanäle.
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq)]
pub struct ProvenanceRecord {
    /// Distanz-Score des Vektor-Suchsignals.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub vector_distance: Option<f32>,

    /// BM25-Score des Text-Suchsignals.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub bm25_score: Option<f32>,

    /// Score des Graph-Suchsignals.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub graph_score: Option<f32>,

    /// Optionaler Rerank-Score.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub rerank_score: Option<f32>,

    /// Rang je Signal (deterministisch sortiert über `BTreeMap`).
    #[serde(default, skip_serializing_if = "map_is_empty")]
    pub signal_ranks: BTreeMap<String, u32>,

    /// Name der Quell-Collection.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub source_collection: Option<String>,

    /// Name des zugrundeliegenden Indextyps.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub index_type: Option<String>,

    /// Detaillierte Signalbeiträge (deterministisch sortiert über `BTreeMap`).
    #[serde(default, skip_serializing_if = "map_is_empty")]
    pub signal_contributions: BTreeMap<String, SignalContribution>,

    /// Kohärenz-Bonus (Legacy-Feld für Serialisierungskompatibilität).
    #[serde(default)]
    pub coherence_bonus: f32,
}

/// Beitrag eines einzelnen Signals zum aggregierten Fusions-Score.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SignalContribution {
    /// Roh-Score vor Normalisierung/Fusion.
    pub raw_score: f32,
    /// 1-basierter Rang in der Ergebnisliste des Signals.
    pub rank: u32,
    /// Berechneter RRF- oder normalisierter Beitrag.
    pub rrf_contribution: f32,
}

impl ProvenanceRecord {
    /// Erstellt einen `ProvenanceRecord` aus einer Liste von Quell-Dokument-IDs.
    pub fn synthesized_from(source_doc_ids: &[DocId]) -> Self {
        let mut signal_ranks = BTreeMap::new();
        for (idx, id) in source_doc_ids.iter().enumerate() {
            let rank_u32 = u32::try_from(idx.saturating_add(1)).unwrap_or(u32::MAX);
            signal_ranks.insert(id.0.to_string(), rank_u32);
        }
        Self {
            index_type: Some("consolidated".to_string()),
            signal_ranks,
            ..Default::default()
        }
    }

    /// Erzeugt eine prägnante, deterministische menschenlesbare Erklärung auf Deutsch.
    pub fn explain_human_readable(&self) -> String {
        self.explain_human_readable_with_params(None, None)
    }

    /// Erzeugt eine deterministische menschenlesbare Erklärung mit optionalem
    /// Fusionsmodus und Schwellenwert.
    pub fn explain_human_readable_with_params(
        &self,
        fusion_mode: Option<&str>,
        calibrated_threshold: Option<f32>,
    ) -> String {
        let base_text = format_provenance_human_readable_de(self);

        let mut parts = Vec::new();
        if let Some(mode) = fusion_mode {
            parts.push(format!("Fusion via {mode}"));
        }
        if let Some(thresh) = calibrated_threshold {
            parts.push(format!("Schwellenwert {thresh:.2}"));
        }

        if parts.is_empty() {
            base_text
        } else {
            let extra = parts.join(", ");
            if base_text.ends_with('.') {
                format!("{base_text} {extra}.")
            } else {
                format!("{base_text}, {extra}.")
            }
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum ProvenanceSignalKind {
    Vector,
    Text,
    Graph,
    EdgeReinforcement,
}

impl ProvenanceSignalKind {
    fn as_str(self) -> &'static str {
        match self {
            Self::Vector => "vector",
            Self::Text => "text",
            Self::Graph => "graph",
            Self::EdgeReinforcement => "edge-reinforcement",
        }
    }

    fn name_de(self) -> &'static str {
        match self {
            Self::Vector => "Vektor-Ähnlichkeit",
            Self::Text => "BM25-Textsuche",
            Self::Graph => "Graph-Traversierung",
            Self::EdgeReinforcement => "Rerank-Bewertung",
        }
    }
}

#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn round_share_to_pct(share: f32) -> u32 {
    let scaled = (share * 100.0).round();
    if !scaled.is_finite() || scaled <= 0.0 {
        0
    } else if scaled >= 100.0 {
        100
    } else {
        scaled as u32
    }
}

fn format_provenance_human_readable_de(record: &ProvenanceRecord) -> String {
    let signal_configs: &[(ProvenanceSignalKind, Option<f32>, &[&str])] = &[
        (
            ProvenanceSignalKind::Vector,
            record.vector_distance,
            &["vector", "vec"],
        ),
        (
            ProvenanceSignalKind::Text,
            record.bm25_score,
            &["text", "bm25", "keyword"],
        ),
        (ProvenanceSignalKind::Graph, record.graph_score, &["graph"]),
        (
            ProvenanceSignalKind::EdgeReinforcement,
            record.rerank_score,
            &["rerank", "edge-reinforcement"],
        ),
    ];

    let mut entries: Vec<(ProvenanceSignalKind, Option<u32>, f32)> = Vec::new();
    for &(kind, raw_score_opt, keys) in signal_configs {
        let contrib_opt = keys
            .iter()
            .find_map(|k| record.signal_contributions.get(*k));
        let rank_opt = contrib_opt.map(|c| c.rank).or_else(|| {
            keys.iter()
                .find_map(|k| record.signal_ranks.get(*k).copied())
        });
        if raw_score_opt.is_some() || contrib_opt.is_some() || rank_opt.is_some() {
            let weight = contrib_opt
                .map(|c| c.rrf_contribution)
                .filter(|v| v.is_finite() && *v >= 0.0)
                .or_else(|| raw_score_opt.filter(|v| v.is_finite() && *v > 0.0))
                .unwrap_or(0.0);
            entries.push((kind, rank_opt, weight));
        }
    }

    if entries.is_empty() {
        return "Keine Treffersignale für dieses Dokument vorhanden.".to_string();
    }

    let sum: f32 = entries.iter().map(|(_, _, w)| *w).sum();
    let len = entries.len();
    let mut normalized: Vec<(ProvenanceSignalKind, Option<u32>, f32)> = entries
        .into_iter()
        .map(|(k, r, w)| {
            let share = if len == 1 {
                1.0
            } else if sum > 0.0 && sum.is_finite() {
                w / sum
            } else {
                1.0 / len as f32
            };
            (k, r, share)
        })
        .collect();

    normalized.sort_by(|a, b| {
        b.2.total_cmp(&a.2)
            .then_with(|| a.0.as_str().cmp(b.0.as_str()))
    });

    let mut signal_texts = Vec::with_capacity(normalized.len());
    for (idx, (kind, rank_opt, share)) in normalized.iter().enumerate() {
        let pct = round_share_to_pct(*share);
        let rank_str = rank_opt
            .map(|r| format!("Rang {r}"))
            .unwrap_or_else(|| "kein Rang".to_string());
        if idx == 0 {
            signal_texts.push(format!(
                "Dokument primär über {} gefunden ({rank_str}, Beitrag {pct} %)",
                kind.name_de()
            ));
        } else {
            signal_texts.push(format!(
                "zusätzlich bestätigt durch {} ({rank_str}, Beitrag {pct} %)",
                kind.name_de()
            ));
        }
    }

    let mut result = signal_texts.join(", ");
    result.push('.');

    if record.coherence_bonus != 0.0 {
        if record.coherence_bonus > 0.0 {
            result.push_str(&format!(" Kohärenz-Bonus: +{:.2}.", record.coherence_bonus));
        } else {
            result.push_str(&format!(" Kohärenz-Bonus: {:.2}.", record.coherence_bonus));
        }
    }

    if let Some(ref col) = record.source_collection {
        result.push_str(&format!(" [Kollektion: {col}]"));
    }

    result
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn provenance_roundtrip_and_explain() {
        let mut rec = ProvenanceRecord {
            vector_distance: Some(0.12),
            bm25_score: Some(4.5),
            source_collection: Some("docs".to_string()),
            ..Default::default()
        };
        rec.signal_ranks.insert("vector".to_string(), 1);
        rec.signal_ranks.insert("text".to_string(), 2);
        rec.signal_contributions.insert(
            "vector".to_string(),
            SignalContribution {
                raw_score: 0.12,
                rank: 1,
                rrf_contribution: 0.016,
            },
        );
        rec.signal_contributions.insert(
            "text".to_string(),
            SignalContribution {
                raw_score: 4.5,
                rank: 2,
                rrf_contribution: 0.008,
            },
        );

        let json = serde_json::to_string(&rec).expect("serialize provenance");
        let parsed: ProvenanceRecord = serde_json::from_str(&json).expect("deserialize provenance");
        assert_eq!(rec, parsed);

        let explanation = parsed.explain_human_readable();
        assert!(explanation.contains("Vektor-Ähnlichkeit"));
        assert!(explanation.contains("BM25-Textsuche"));
        assert!(explanation.contains("[Kollektion: docs]"));
    }
}
