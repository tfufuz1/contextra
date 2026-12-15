//! Grundtypen für autarke Volltextsuche (Klasse A / SPEC §4.3).

use serde::{Deserialize, Serialize};

pub use contextra_types::DocId;

/// Ergebnisdokument mit Relevanz-Score für BM25-Suchen.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct TextHit {
    /// Eindeutige ID des Dokuments.
    pub doc_id: DocId,
    /// Berechneter BM25-Relevanz-Score.
    pub score: f32,
}

#[cfg(feature = "types-compat")]
impl From<TextHit> for contextra_types::ScoredDocument {
    fn from(hit: TextHit) -> Self {
        Self {
            doc_id: hit.doc_id,
            score: hit.score,
        }
    }
}

#[cfg(feature = "types-compat")]
impl From<contextra_types::ScoredDocument> for TextHit {
    fn from(doc: contextra_types::ScoredDocument) -> Self {
        Self {
            doc_id: doc.doc_id,
            score: doc.score,
        }
    }
}

/// Interne Kandidaten-Obergrenze für lokale Textsuche; bewusst größer als der API-Vertrag
/// `contextra_types::MAX_SEARCH_K` (1.000), z. B. für interne Nachlade- und Fusionsfenster.
pub const LOCAL_MAX_SEARCH_K: usize = 10_000;
