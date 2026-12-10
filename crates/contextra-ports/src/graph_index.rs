//! Lesender Graph-Port (`GraphIndex`), Sichtbarkeitsumfang (`SourceScope`) und Kennzahlen.

// FILE-CONTEXT
// ZWECK: synchroner, I/O-freier Lese-Vertrag des optionalen Graph-Signals (`D-72`, `I-GRA-4`).
// INVARIANTEN: keine Methode führt I/O aus oder ist asynchron; Schreiben, Commit und
// Persistenz gehören der Implementierung bzw. dem Store (SPEC §6.9), nicht dem Port.
// Sichtbarkeit entscheidet allein die Herkunft einer Kante (`D-150`, `I-GRA-5`).

use crate::types::{DocId, EntityId, PprConfig};
use crate::Result;
use std::collections::{BTreeMap, BTreeSet};

/// Sichtbarkeitsumfang einer Graph-Abfrage (`D-150`).
///
/// Eine Kante ist sichtbar, wenn ihr Quelldokument erlaubt ist. Die Engine bildet den
/// Umfang aus `QueryScope.allowed`; damit gelten `CommitSeq`, Ersetzung (`E-53`),
/// Zugriffsfilter (`D-54`) und Mandantengrenze wie für Vektor und Text. Der Graph führt
/// keine eigenen Tombstones und keine Transaktionsfenster.
pub trait SourceScope: Send + Sync {
    /// `true`, wenn eine Kante mit Quelle `source` sichtbar ist. `None` heißt: Kante ohne
    /// Herkunft.
    fn allows(&self, source: Option<DocId>) -> bool;
}

/// Umfang ohne Einschränkung: jede Kante ist sichtbar (Werkzeuge, Tests, Verwaltung).
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct AllSources;

impl SourceScope for AllSources {
    fn allows(&self, _source: Option<DocId>) -> bool {
        true
    }
}

/// Umfang über eine feste Menge erlaubter Dokumente; Kanten ohne Herkunft sind unsichtbar.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct AllowedSources(pub BTreeSet<DocId>);

impl SourceScope for AllowedSources {
    fn allows(&self, source: Option<DocId>) -> bool {
        source.is_some_and(|doc| self.0.contains(&doc))
    }
}

/// Lesender Graph-Port: Traversierung und Personalized PageRank auf einem Snapshot.
///
/// Synchron und ohne I/O (`I-GRA-4`, graph `G4`): Aufrufer dürfen die Methoden
/// aus jedem Kontext aufrufen, auch unter einer Sperre. `scope` legt fest, welche
/// Kanten sichtbar sind (`D-150`).
pub trait GraphIndex: Send + Sync + 'static {
    /// Breitensuche ab `start_node` bis `max_hops` über sichtbare Kanten; Ergebnis
    /// absteigend nach Score.
    fn traverse_at(
        &self,
        start_node: EntityId,
        max_hops: usize,
        scope: &dyn SourceScope,
    ) -> Result<Vec<(EntityId, f32)>>;

    /// Breitensuche ab mehreren Ankern; je Entität zählt der höchste Score.
    ///
    /// Ergebnis absteigend nach Score, bei Gleichstand aufsteigend nach `EntityId`.
    fn multi_traverse_at(
        &self,
        start_nodes: &[EntityId],
        max_hops: usize,
        scope: &dyn SourceScope,
    ) -> Result<Vec<(EntityId, f32)>> {
        let mut combined: BTreeMap<EntityId, f32> = BTreeMap::new();
        for &start in start_nodes {
            for (entity_id, score) in self.traverse_at(start, max_hops, scope)? {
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

    /// Personalized PageRank ab `seed_nodes` über sichtbare Kanten.
    ///
    /// Erreicht die Potenziteration `config.max_iterations` ohne Konvergenz,
    /// liefert die Methode das letzte Zwischenergebnis (kein Fehler).
    fn personalized_page_rank_at(
        &self,
        seed_nodes: &[EntityId],
        config: &PprConfig,
        scope: &dyn SourceScope,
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
        fn traverse_at(
            &self,
            start: EntityId,
            _: usize,
            _: &dyn SourceScope,
        ) -> Result<Vec<(EntityId, f32)>> {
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
            _: &dyn SourceScope,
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
        let ergebnis =
            Kette.multi_traverse_at(&[EntityId::new(1), EntityId::new(3)], 2, &AllSources)?;
        assert_eq!(
            ergebnis,
            vec![(EntityId::new(2), 0.8), (EntityId::new(3), 0.4)]
        );
        Ok(())
    }

    #[test]
    fn allowed_sources_laesst_nur_erlaubte_herkunft_durch() {
        let scope = AllowedSources([DocId::new(7)].into_iter().collect());
        assert!(scope.allows(Some(DocId::new(7))));
        assert!(!scope.allows(Some(DocId::new(8))));
        assert!(!scope.allows(None));
        assert!(AllSources.allows(None));
    }

    #[test]
    fn multi_traverse_at_ohne_anker_ist_leer() -> Result<()> {
        assert!(Kette.multi_traverse_at(&[], 2, &AllSources)?.is_empty());
        Ok(())
    }
}
