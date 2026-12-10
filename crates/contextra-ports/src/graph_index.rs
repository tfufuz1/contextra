//! Lesender Graph-Port (`GraphIndex`) und Kennzahlen.

// FILE-CONTEXT
// ZWECK: synchroner, I/O-freier Lese-Vertrag des optionalen Graph-Signals (`D-72`, `I-GRA-4`).
// INVARIANTEN: keine Methode führt I/O aus oder ist asynchron; Schreiben, Commit und
// Persistenz gehören der Implementierung bzw. dem Store (SPEC §6.9), nicht dem Port.

use crate::types::{EntityId, PprConfig};
use crate::Result;
use std::collections::BTreeMap;

/// Lesender Graph-Port: Traversierung und Personalized PageRank auf einem Snapshot.
///
/// Synchron und ohne I/O (`I-GRA-4`, graph `G4`): Aufrufer dürfen die Methoden
/// aus jedem Kontext aufrufen, auch unter einer Sperre. `seq_no` benennt den
/// Sichtbarkeitsstand; bis graph `G5` ist das die Transaktionsnummer des Graphen,
/// danach eine `CommitSeq`.
pub trait GraphIndex: Send + Sync + 'static {
    /// Breitensuche ab `start_node` bis `max_hops`; Ergebnis absteigend nach Score.
    fn traverse_at(
        &self,
        start_node: EntityId,
        max_hops: usize,
        seq_no: u64,
    ) -> Result<Vec<(EntityId, f32)>>;

    /// Breitensuche ab mehreren Ankern; je Entität zählt der höchste Score.
    ///
    /// Ergebnis absteigend nach Score, bei Gleichstand aufsteigend nach `EntityId`.
    fn multi_traverse_at(
        &self,
        start_nodes: &[EntityId],
        max_hops: usize,
        seq_no: u64,
    ) -> Result<Vec<(EntityId, f32)>> {
        let mut combined: BTreeMap<EntityId, f32> = BTreeMap::new();
        for &start in start_nodes {
            for (entity_id, score) in self.traverse_at(start, max_hops, seq_no)? {
                combined
                    .entry(entity_id)
                    .and_modify(|s| *s = s.max(score))
                    .or_insert(score);
            }
        }
        let mut results: Vec<(EntityId, f32)> = combined.into_iter().collect();
        results.sort_by(|a, b| b.1.total_cmp(&a.1));
        Ok(results)
    }

    /// Personalized PageRank ab `seed_nodes` auf dem Stand `seq_no`.
    ///
    /// Erreicht die Potenziteration `config.max_iterations` ohne Konvergenz,
    /// liefert die Methode das letzte Zwischenergebnis (kein Fehler).
    fn personalized_page_rank_at(
        &self,
        seed_nodes: &[EntityId],
        config: &PprConfig,
        seq_no: u64,
    ) -> Result<Vec<(EntityId, f32)>>;

    /// Kennzahlen des Graphen.
    fn stats(&self) -> Result<GraphIndexStats>;
}

/// Statistics for the GraphIndex layer.
#[derive(Debug, Clone)]
pub struct GraphIndexStats {
    /// Number of active nodes (Entities).
    pub num_entities: usize,
    /// Number of active edges.
    pub num_edges: usize,
    /// Total bytes allocated by CSR representation.
    pub memory_usage_bytes: usize,
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Kette 1 → 2 → 3 mit festen Scores; prüft die Standard-Implementierung.
    struct Kette;

    impl GraphIndex for Kette {
        fn traverse_at(&self, start: EntityId, _: usize, _: u64) -> Result<Vec<(EntityId, f32)>> {
            Ok(match start.0 {
                1 => vec![(EntityId::new(2), 0.8), (EntityId::new(3), 0.4)],
                3 => vec![(EntityId::new(2), 0.8)],
                _ => Vec::new(),
            })
        }

        fn personalized_page_rank_at(
            &self,
            _: &[EntityId],
            _: &PprConfig,
            _: u64,
        ) -> Result<Vec<(EntityId, f32)>> {
            Ok(Vec::new())
        }

        fn stats(&self) -> Result<GraphIndexStats> {
            Ok(GraphIndexStats {
                num_entities: 3,
                num_edges: 2,
                memory_usage_bytes: 0,
            })
        }
    }

    #[test]
    fn multi_traverse_at_nimmt_das_maximum_und_sortiert_stabil() -> Result<()> {
        let ergebnis = Kette.multi_traverse_at(&[EntityId::new(1), EntityId::new(3)], 2, 0)?;
        assert_eq!(
            ergebnis,
            vec![(EntityId::new(2), 0.8), (EntityId::new(3), 0.4)]
        );
        Ok(())
    }

    #[test]
    fn multi_traverse_at_ohne_anker_ist_leer() -> Result<()> {
        assert!(Kette.multi_traverse_at(&[], 2, 0)?.is_empty());
        Ok(())
    }
}
