//! PathRAG: begrenzte, flussbasierte Pfadsuche über sichtbare Relationen.
//!
//! Der Fluss startet mit 1 an jeder Startentität und wird je Schritt mit `decay` gedämpft
//! und anteilig nach Gewicht auf die ausgehenden Relationen verteilt. Pfade unter
//! `min_flow` werden abgeschnitten; `max_expansions` begrenzt die Arbeit hart.

use std::collections::BTreeSet;

use contextra_types::DEADLINE_CHECK_STRIDE;
use roaring::RoaringBitmap;

use super::index::RelationIndex;
use super::{RelationHit, TimeScope};

/// Grenzen und Parameter einer Pfadsuche.
#[derive(Debug, Clone)]
pub struct PathQuery {
    pub max_hops: usize,
    pub top_k: usize,
    pub decay: f64,
    pub min_flow: f64,
    pub max_expansions: usize,
    /// Nur Pfade, die bei einer dieser Entitäten enden. Leer: jedes Ende zählt.
    pub targets: BTreeSet<String>,
}

impl Default for PathQuery {
    fn default() -> Self {
        Self {
            max_hops: 3,
            top_k: 10,
            decay: 0.8,
            min_flow: 0.001,
            max_expansions: 10_000,
            targets: BTreeSet::new(),
        }
    }
}

/// Ein gefundener Pfad. `steps[i]` belegt den Übergang `entities[i] -> entities[i + 1]`.
#[derive(Debug, Clone, PartialEq)]
pub struct RelationPath {
    pub entities: Vec<String>,
    pub steps: Vec<RelationHit>,
    pub flow: f64,
}

pub fn find_paths(
    index: &RelationIndex,
    starts: &BTreeSet<String>,
    query: &PathQuery,
    allowed: &RoaringBitmap,
    time: &TimeScope,
) -> Vec<RelationPath> {
    find_paths_stoppable(index, starts, query, allowed, time, &|| false).0
}

/// Kooperativ abbrechbare PathRAG-Pfadsuche (`SPEC §2.2`, `§8.1`, `B-708`).
///
/// Prüft `should_stop()` zu Beginn, vor jeder Hop-Ebene sowie alle [`DEADLINE_CHECK_STRIDE`]
/// Expansionsschritte. Bei Fristablauf liefert sie das bis dahin gefundene, deterministisch
/// sortierte Anytime-Teilergebnis zusammen mit `deadline_hit = true`.
pub fn find_paths_stoppable(
    index: &RelationIndex,
    starts: &BTreeSet<String>,
    query: &PathQuery,
    allowed: &RoaringBitmap,
    time: &TimeScope,
    should_stop: &dyn Fn() -> bool,
) -> (Vec<RelationPath>, bool) {
    if should_stop() {
        return (Vec::new(), true);
    }
    let mut stack: Vec<RelationPath> = starts
        .iter()
        .rev()
        .map(|s| RelationPath {
            entities: vec![s.clone()],
            steps: Vec::new(),
            flow: 1.0,
        })
        .collect();
    let mut found = Vec::new();
    let mut budget = query.max_expansions;
    let mut deadline_hit = false;
    let mut stride_counter: usize = 0;

    // Breitensuche in Ebenen: bei erschöpftem Budget fehlen die langen, nicht die kurzen Pfade.
    'hops: for _ in 0..query.max_hops {
        if should_stop() {
            deadline_hit = true;
            break 'hops;
        }
        let mut next = Vec::new();
        for path in stack {
            stride_counter = stride_counter.wrapping_add(1);
            if stride_counter.is_multiple_of(DEADLINE_CHECK_STRIDE) && should_stop() {
                deadline_hit = true;
                break 'hops;
            }
            let Some(at) = path.entities.last() else {
                continue;
            };
            let outgoing: Vec<_> = index
                .touching(at, allowed, time)
                .filter(|(r, _, _)| !r.directed || r.members.first() == Some(at))
                .take(budget)
                .collect();
            budget = budget.saturating_sub(outgoing.len());
            let total: f64 = outgoing
                .iter()
                .map(|(r, _, _)| f64::from(r.weight_permille))
                .sum();
            for (relation, doc_key, chunk_index) in outgoing {
                let flow = path.flow * query.decay * f64::from(relation.weight_permille) / total;
                if !flow.is_finite() || flow < query.min_flow {
                    continue;
                }
                for member in &relation.members {
                    stride_counter = stride_counter.wrapping_add(1);
                    if stride_counter.is_multiple_of(DEADLINE_CHECK_STRIDE) && should_stop() {
                        deadline_hit = true;
                        break 'hops;
                    }
                    if path.entities.contains(member) {
                        continue;
                    }
                    if budget == 0 {
                        break;
                    }
                    budget -= 1;
                    let mut extended = path.clone();
                    extended.entities.push(member.clone());
                    extended.steps.push(RelationHit {
                        relation: relation.clone(),
                        doc_key: doc_key.clone(),
                        chunk_index,
                    });
                    extended.flow = flow;
                    if query.targets.is_empty() || query.targets.contains(member) {
                        found.push(extended.clone());
                    }
                    next.push(extended);
                }
            }
        }
        stack = next;
    }
    found.sort_by(|a, b| {
        b.flow
            .total_cmp(&a.flow)
            .then_with(|| a.entities.cmp(&b.entities))
    });
    found.truncate(query.top_k);
    (found, deadline_hit)
}

#[cfg(test)]
#[allow(clippy::unwrap_used, clippy::expect_used)]
mod tests {
    use std::sync::atomic::{AtomicUsize, Ordering};

    use contextra_types::{ChunkSlot, DocKey};

    use super::*;
    use crate::relations::{ChunkRelations, Relation};

    fn insert_rel(index: &mut RelationIndex, slot: u32, doc: &str, rels: ChunkRelations) {
        let key = DocKey::try_new(doc.as_bytes().to_vec()).unwrap();
        index.insert_relations(ChunkSlot(slot), key, 0, rels);
    }

    #[test]
    fn find_paths_stoppable_immediate_cancel_returns_empty_with_flag() {
        let mut index = RelationIndex::default();
        insert_rel(
            &mut index,
            0,
            "d1",
            ChunkRelations::default().with_relation(Relation::new("links", ["A", "B"])),
        );
        let allowed = RoaringBitmap::from_iter([0u32]);
        let starts = BTreeSet::from(["A".to_string()]);
        let (paths, hit) = find_paths_stoppable(
            &index,
            &starts,
            &PathQuery::default(),
            &allowed,
            &TimeScope::default(),
            &|| true,
        );
        assert!(hit);
        assert!(paths.is_empty());
    }

    #[test]
    fn find_paths_stoppable_respects_stride_and_returns_anytime_results() {
        let mut index = RelationIndex::default();
        let mut allowed = RoaringBitmap::new();
        // Stern-Graph mit 120 Kanten ab "root" → überschreitet DEADLINE_CHECK_STRIDE (64)
        for i in 0..120u32 {
            insert_rel(
                &mut index,
                i,
                &format!("doc_{i:03}"),
                ChunkRelations::default().with_relation(Relation::new(
                    "links",
                    ["root".to_string(), format!("n_{i:03}")],
                )),
            );
            allowed.insert(i);
        }
        let calls = AtomicUsize::new(0);
        let starts = BTreeSet::from(["root".to_string()]);
        let query = PathQuery {
            max_hops: 2,
            top_k: 50,
            ..PathQuery::default()
        };
        let (paths, hit) = find_paths_stoppable(
            &index,
            &starts,
            &query,
            &allowed,
            &TimeScope::default(),
            &|| {
                // Aufruf 1: vor Schleife, Aufruf 2: Hop 0, Aufruf 3: nach 64 Expansionen → Abbruch
                calls.fetch_add(1, Ordering::Relaxed) >= 2
            },
        );
        assert!(hit, "Abbruch nach Stride erwartet");
        assert!(!paths.is_empty(), "Anytime-Teilergebnis erwartet");
        assert!(paths.len() < 120, "soll vor voller Expansion abbrechen");
    }
}
