// ANCHOR[contextra-graph:SRC-CSR-GRAPH-INDEX-TRAVERSAL-001]
//! Traversierungsmethoden von `CsrGraph`.
//!
//! # Zweck
//! k-Hop-Breitensuche, gefiltert nach Kanten-Herkunft (`SourceScope`, `D-150`) und
//! optional nach Geschäftszeit.

use ahash::AHashMap as HashMap;
use std::collections::VecDeque;

use contextra_ports::{AllSources, SourceScope};
use contextra_types::{EntityId, Result};

use super::super::graph_write::CsrGraph;
use super::super::inner::GraphInner;
use super::super::types::{
    EdgePayload, InternalIndex, MAX_TRAVERSAL_HOPS, MAX_VISITED_NODES, SCORE_DECAY,
};
use super::super::visibility::is_edge_visible;

impl CsrGraph {
    /// Breitensuche über Kanten, deren Herkunft `scope` erlaubt; optional zusätzlich zur
    /// Geschäftszeit `as_of_business` gefiltert. Absteigend nach Score.
    ///
    /// # Errors
    /// `InvalidInput`, wenn `max_hops` über 100 liegt.
    pub fn traverse_scoped(
        &self,
        start: EntityId,
        max_hops: usize,
        scope: &dyn SourceScope,
        as_of_business: Option<i64>,
    ) -> Result<Vec<(EntityId, f32)>> {
        super::validate_traversal_params(max_hops)?;
        let inner = self.inner_read();
        let Some(&start_idx) = inner.id_map.get(&start) else {
            return Ok(Vec::new());
        };
        if inner.entity_at(start_idx).is_none() {
            return Ok(Vec::new());
        }
        let effective_max = u8::try_from(max_hops)
            .unwrap_or(u8::MAX)
            .min(MAX_TRAVERSAL_HOPS);
        let filter = EdgeFilter {
            scope,
            as_of_business,
        };
        let visited = execute_bfs(&inner, start_idx, effective_max, &filter);
        Ok(collect_and_sort_traversal_results(
            &inner, start_idx, visited,
        ))
    }

    /// Breitensuche über alle Kanten (`AllSources`, ohne Geschäftszeit).
    ///
    /// # Errors
    /// `InvalidInput`, wenn `max_hops` über 100 liegt.
    pub fn traverse(&self, start: EntityId, max_hops: usize) -> Result<Vec<(EntityId, f32)>> {
        self.traverse_scoped(start, max_hops, &AllSources, None)
    }
}

fn collect_and_sort_traversal_results(
    inner: &GraphInner,
    start_idx: InternalIndex,
    mut visited: HashMap<InternalIndex, f32>,
) -> Vec<(EntityId, f32)> {
    visited.remove(&start_idx);
    let mut results: Vec<(EntityId, f32)> = visited
        .into_iter()
        .filter_map(|(idx, score)| inner.reverse_map.get(idx).map(|&id| (id, score)))
        .collect();
    // Totale Ordnung (`I-GRA-2`): Score absteigend, bei Gleichstand `EntityId` aufsteigend.
    results.sort_by(|a, b| b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0)));
    results
}

struct EdgeFilter<'a> {
    scope: &'a dyn SourceScope,
    as_of_business: Option<i64>,
}

fn process_node_edges(
    inner: &GraphInner,
    filter: &EdgeFilter<'_>,
    node_idx: InternalIndex,
    current_score: f32,
    hop: u8,
    visited: &mut HashMap<InternalIndex, f32>,
    queue: &mut VecDeque<(InternalIndex, u8, f32)>,
) {
    for edge in inner.node_edges(node_idx) {
        if !is_edge_visible(&edge, filter.scope, filter.as_of_business) {
            continue;
        }
        let EdgePayload {
            target: neighbor_idx,
            weight,
            ..
        } = edge;
        let next_score = current_score * SCORE_DECAY * weight;
        if visited.get(&neighbor_idx).is_none_or(|&s| s < next_score)
            && inner.entity_at(neighbor_idx).is_some()
        {
            if !visited.contains_key(&neighbor_idx)
                && visited.len() + queue.len() >= MAX_VISITED_NODES
            {
                break;
            }
            queue.push_back((neighbor_idx, hop + 1, next_score));
        }
    }
}

fn execute_bfs(
    inner: &GraphInner,
    start_idx: InternalIndex,
    effective_max: u8,
    filter: &EdgeFilter<'_>,
) -> HashMap<InternalIndex, f32> {
    let mut visited: HashMap<InternalIndex, f32> = HashMap::new();
    let mut queue: VecDeque<(InternalIndex, u8, f32)> = VecDeque::new();
    queue.push_back((start_idx, 0, 1.0));

    while let Some((node_idx, hop, current_score)) = queue.pop_front() {
        if hop > effective_max {
            continue;
        }
        let existing = visited.entry(node_idx).or_insert(0.0);
        if current_score > *existing {
            *existing = current_score;
        }
        if hop < effective_max {
            if visited.len() >= MAX_VISITED_NODES {
                break;
            }
            process_node_edges(
                inner,
                filter,
                node_idx,
                current_score,
                hop,
                &mut visited,
                &mut queue,
            );
        }
    }
    visited
}
