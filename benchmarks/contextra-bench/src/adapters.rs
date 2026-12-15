//! Adapter-Schnittstellenskizzen für externe Retrieval-Engines (Tantivy, LanceDB)
//!
//! Gemäß Spezifikation WP-115 / E12 Vorbereitung:
//! Reine Schnittstellendefinitionen zur späteren Anbindung und vergleichenden
//! Evaluierung gegen Drittsysteme (Tantivy für BM25, LanceDB für Vektorsuche).
//!
//! Es gibt bewusst KEINE Platzhalter-Implementierungen (B-15): ein Adapter
//! für Drittsysteme entsteht erst zusammen mit der echten Anbindung.
//! Enthält KEINE externen Abhängigkeiten.

use serde::{Deserialize, Serialize};
use std::time::Duration;

/// Abstraktes Dokument für den Engine-Vergleich
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct BenchmarkDocument {
    pub id: String,
    pub title: String,
    pub body: String,
    pub vector: Option<Vec<f32>>,
}

/// Einheitliche Treffer-Struktur externer Engines
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct EngineHit {
    pub doc_id: String,
    pub score: f32,
}

/// Ausführungs-Statistik eines Query-Laufs
#[derive(Debug, Clone, Serialize, Deserialize, PartialEq, Default)]
pub struct QueryLatencyStats {
    pub elapsed: Duration,
    pub hits_returned: usize,
}

/// Generischer Trait für externe oder interne Volltext-Such-Engines (z. B. Tantivy)
pub trait FullTextEngineAdapter: Send + Sync {
    /// Fehler-Typ der Engine
    type Error: std::fmt::Display;

    /// Name der Engine (z. B. "tantivy", "contextra-text")
    fn name(&self) -> &'static str;

    /// Indiziert einen Batch von Textdokumenten
    fn index_batch(&mut self, docs: &[BenchmarkDocument]) -> Result<Duration, Self::Error>;

    /// Führt eine Volltext-/BM25-Suche aus
    fn search(&self, query: &str, top_k: usize) -> Result<Vec<EngineHit>, Self::Error>;

    /// Erzwingt einen Flush / Commit auf die Platte
    fn commit(&mut self) -> Result<(), Self::Error>;
}

/// Generischer Trait für externe oder interne Vektor-Engines (z. B. LanceDB)
pub trait VectorEngineAdapter: Send + Sync {
    /// Fehler-Typ der Engine
    type Error: std::fmt::Display;

    /// Name der Engine (z. B. "lancedb", "contextra-vector")
    fn name(&self) -> &'static str;

    /// Dimension der Vektoren
    fn dimension(&self) -> usize;

    /// Fügt Vektoren mit Dokument-IDs ein
    fn insert_vectors(&mut self, docs: &[BenchmarkDocument]) -> Result<Duration, Self::Error>;

    /// Führt k-NN Ähnlichkeitssuche aus
    fn search_knn(&self, query_vector: &[f32], top_k: usize)
        -> Result<Vec<EngineHit>, Self::Error>;
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Echte (nur testlokale) Referenzimplementierung: zählt Dokumente und
    /// findet sie über Teilstring-Treffer. Täuscht keinen Erfolg vor.
    #[derive(Default)]
    struct MemEngine {
        docs: Vec<BenchmarkDocument>,
    }

    impl FullTextEngineAdapter for MemEngine {
        type Error = String;

        fn name(&self) -> &'static str {
            "mem-test"
        }

        fn index_batch(&mut self, docs: &[BenchmarkDocument]) -> Result<Duration, String> {
            self.docs.extend_from_slice(docs);
            Ok(Duration::ZERO)
        }

        fn search(&self, query: &str, top_k: usize) -> Result<Vec<EngineHit>, String> {
            Ok(self
                .docs
                .iter()
                .filter(|d| d.body.contains(query))
                .take(top_k)
                .map(|d| EngineHit {
                    doc_id: d.id.clone(),
                    score: 1.0,
                })
                .collect())
        }

        fn commit(&mut self) -> Result<(), String> {
            Ok(())
        }
    }

    #[test]
    fn adapter_trait_liefert_nur_echte_treffer() -> Result<(), String> {
        let mut e = MemEngine::default();
        let doc = BenchmarkDocument {
            id: "d1".into(),
            title: "t".into(),
            body: "Straßenbahnhaltestelle".into(),
            vector: None,
        };
        e.index_batch(&[doc])?;
        e.commit()?;
        assert_eq!(e.search("Straßenbahn", 5)?.len(), 1);
        assert!(e.search("Fehlanzeige", 5)?.is_empty());
        Ok(())
    }
}
