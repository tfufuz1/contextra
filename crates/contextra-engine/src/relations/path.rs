//! PathRAG: begrenzte, flussbasierte Pfadsuche über sichtbare Relationen.
//!
//! Der Fluss startet mit 1 an jeder Startentität und wird je Schritt mit `decay` gedämpft
//! und anteilig nach Gewicht auf die ausgehenden Relationen verteilt. Pfade unter
//! `min_flow` werden abgeschnitten; `max_expansions` begrenzt die Arbeit hart.

use std::collections::BTreeSet;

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

pub(crate) fn find_paths(
    index: &RelationIndex,
    starts: &BTreeSet<String>,
    query: &PathQuery,
    allowed: &RoaringBitmap,
    time: &TimeScope,
) -> Vec<RelationPath> {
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
    // Breitensuche in Ebenen: bei erschöpftem Budget fehlen die langen, nicht die kurzen Pfade.
    for _ in 0..query.max_hops {
        let mut next = Vec::new();
        for path in stack {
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
    found
}
