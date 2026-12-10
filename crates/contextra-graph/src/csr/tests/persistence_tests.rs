//! Persistenz- und Wiederherstellungstests für den Graphen.
//!
//! # Zweck
//! Testet das Replay von Transaktionslogs und die Wiederherstellung persistierter Zustände.

use super::super::*;
use crate::csr::types::CsrGraphConfig;
use contextra_ports::{AllSources, GraphIndex, StorageEngine};
use contextra_types::{Edge, Entity, EntityId, TxId};
use std::sync::Arc;

// ANCHOR[contextra-graph:SRC-CSR-TESTS-PERSISTENCE-TESTS-001]
#[test]
fn test_remove_edge_uncompacted_and_compacted() {
    crate::test_doubles::block_on(test_remove_edge_uncompacted_and_compacted_body())
}

async fn test_remove_edge_uncompacted_and_compacted_body() {
    let graph = CsrGraph::new();
    let id_a = EntityId::new(1);
    let id_b = EntityId::new(2);

    graph.add_entity(Entity::new(id_a, "A", "T")).unwrap(); // unwrap
    graph.add_entity(Entity::new(id_b, "B", "T")).unwrap(); // unwrap
    graph.add_edge(Edge::new(id_a, id_b, "rel")).unwrap(); // unwrap

    assert!(graph.neighbors(id_a).contains(&id_b)); // unwrap

    // Remove edge in tx2
    graph.remove_edge(id_a, id_b).unwrap(); // unwrap

    assert!(
        !graph.neighbors(id_a).contains(&id_b), // unwrap
        "Edge A->B should not exist after remove_edge commit"
    );

    // Compact graph and verify edge remains removed
    graph.compact();
    assert!(
        !graph.neighbors(id_a).contains(&id_b), // unwrap
        "Edge A->B should remain removed after compact"
    );
}

// ANCHOR[contextra-graph:SRC-CSR-TESTS-PERSISTENCE-TESTS-002]
#[test]
fn test_add_bidirectional() {
    crate::test_doubles::block_on(test_add_bidirectional_body())
}

async fn test_add_bidirectional_body() {
    let graph = CsrGraph::new();
    let id_a = EntityId::new(1);
    let id_b = EntityId::new(2);

    graph.add_entity(Entity::new(id_a, "A", "T")).unwrap(); // unwrap
    graph.add_entity(Entity::new(id_b, "B", "T")).unwrap(); // unwrap
    graph.add_bidirectional(id_a, id_b, "knows").unwrap(); // unwrap

    let n_a = graph.neighbors(id_a); // unwrap
    let n_b = graph.neighbors(id_b); // unwrap

    assert!(n_a.contains(&id_b), "neighbors(A) must contain B");
    assert!(n_b.contains(&id_a), "neighbors(B) must contain A");
}

// ANCHOR[contextra-graph:SRC-CSR-TESTS-PERSISTENCE-TESTS-003]
#[test]
fn test_pagerank_linear_chain() {
    crate::test_doubles::block_on(test_pagerank_linear_chain_body())
}

async fn test_pagerank_linear_chain_body() {
    let graph = CsrGraph::new();

    for i in 1..=3 {
        graph
            .add_entity(Entity::new(EntityId::new(i), format!("N{i}"), "Type"))
            .unwrap(); // unwrap
    }

    // 1 -> 2 -> 3
    graph
        .add_edge(Edge::new(EntityId::new(1), EntityId::new(2), "edge"))
        .unwrap(); // unwrap
    graph
        .add_edge(Edge::new(EntityId::new(2), EntityId::new(3), "edge"))
        .unwrap(); // unwrap

    let ranks = graph.pagerank(0.85, 100, 1e-6);
    assert_eq!(ranks.len(), 3);

    let r1 = ranks[&EntityId::new(1)];
    let r2 = ranks[&EntityId::new(2)];
    let r3 = ranks[&EntityId::new(3)];

    // Downstream nodes in linear chain receive PageRank flow
    assert!(
        r2 > r1,
        "Node 2 rank ({r2}) should be higher than Node 1 ({r1})"
    );
    assert!(
        r3 > r2,
        "Node 3 rank ({r3}) should be higher than Node 2 ({r2})"
    );
}

// ANCHOR[contextra-graph:SRC-CSR-TESTS-PERSISTENCE-TESTS-004]
#[test]
fn test_traverse_handles_cycles_without_infinite_loop() {
    crate::test_doubles::block_on(test_traverse_handles_cycles_without_infinite_loop_body())
}

async fn test_traverse_handles_cycles_without_infinite_loop_body() {
    let graph = CsrGraph::new();
    let id_a = EntityId::from_key("node_a").expect("test: non-empty key must succeed"); // expect
    let id_b = EntityId::from_key("node_b").expect("test: non-empty key must succeed"); // expect

    graph
        .add_entity(Entity::new(id_a, "Node A", "Type"))
        .unwrap(); // unwrap
    graph
        .add_entity(Entity::new(id_b, "Node B", "Type"))
        .unwrap(); // unwrap

    // A -> B and B -> A cycle
    graph.add_edge(Edge::new(id_a, id_b, "relates")).unwrap(); // unwrap
    graph.add_edge(Edge::new(id_b, id_a, "relates")).unwrap(); // unwrap

    // traverse with max_hops=10 (capped by MAX_TRAVERSAL_HOPS internal logic)
    let results = graph.traverse(id_a, 10).unwrap(); // unwrap

    // Must return finite results without duplicates
    let ids: Vec<_> = results.iter().map(|(id, _)| *id).collect();
    let unique_ids: ahash::AHashSet<_> = ids.iter().copied().collect();
    assert_eq!(
        ids.len(),
        unique_ids.len(),
        "Results must not contain duplicates"
    );
    assert!(ids.contains(&id_b), "Must contain node B");
    assert!(!ids.contains(&id_a), "Must not contain start node A");
}

// ANCHOR[contextra-graph:SRC-CSR-TESTS-PERSISTENCE-TESTS-005]
#[test]
fn test_node_budgeted_cyclic_traversal_termination() {
    crate::test_doubles::block_on(test_node_budgeted_cyclic_traversal_termination_body())
}

async fn test_node_budgeted_cyclic_traversal_termination_body() {
    let graph = CsrGraph::new();

    let nodes: Vec<EntityId> = (1..=5).map(EntityId::new).collect();
    for &node in &nodes {
        graph
            .add_entity(Entity::new(
                node,
                format!("Node_{}", node.inner()),
                "TestNode",
            ))
            .unwrap();
    }

    for i in 0..5 {
        let from = nodes[i];
        let to = nodes[(i + 1) % 5];
        graph
            .add_edge(Edge::new(from, to, "next").with_weight(0.9))
            .unwrap();
    }

    let results = graph.traverse(nodes[0], 100).unwrap();
    assert!(
        !results.is_empty(),
        "Traversal must discover reachable cyclic neighbors"
    );
    assert!(
        results.len() <= nodes.len(),
        "Traversal must not exceed the total number of nodes in cycle"
    );

    let mut seen = ahash::AHashSet::new();
    for (entity_id, score) in results {
        assert!(
            seen.insert(entity_id),
            "Duplicate node returned during cyclic traversal"
        );
        assert!(
            score > 0.0 && score <= 1.0,
            "Score must be bounded within (0.0, 1.0]"
        );
    }
}

// ANCHOR[contextra-graph:SRC-CSR-TESTS-PERSISTENCE-TESTS-006]
#[test]
fn test_multi_traverse_keeps_highest_score_per_entity() {
    crate::test_doubles::block_on(test_multi_traverse_keeps_highest_score_per_entity_body())
}

async fn test_multi_traverse_keeps_highest_score_per_entity_body() {
    let graph = CsrGraph::new();
    let id_a = EntityId::from_key("node_a").expect("test: non-empty key must succeed"); // expect
    let id_b = EntityId::from_key("node_b").expect("test: non-empty key must succeed"); // expect
    let id_c = EntityId::from_key("node_c").expect("test: non-empty key must succeed"); // expect

    graph
        .add_entity(Entity::new(id_a, "Node A", "Type"))
        .unwrap(); // unwrap
    graph
        .add_entity(Entity::new(id_b, "Node B", "Type"))
        .unwrap(); // unwrap
    graph
        .add_entity(Entity::new(id_c, "Node C", "Type"))
        .unwrap(); // unwrap

    // A -> C (weight 1.0) => hop score = 1.0 * 0.7 = 0.7
    graph
        .add_edge(Edge::new(id_a, id_c, "relates").with_weight(1.0))
        .unwrap(); // unwrap
                   // B -> C (weight 0.7) => hop score = 1.0 * 0.7 * 0.7 = 0.49
    graph
        .add_edge(Edge::new(id_b, id_c, "relates").with_weight(0.7))
        .unwrap(); // unwrap

    let results =
        contextra_ports::GraphIndex::multi_traverse_at(&graph, &[id_a, id_b], 1, &AllSources)
            .unwrap(); // unwrap
    let c_score = results.iter().find(|(id, _)| *id == id_c).map(|(_, s)| *s);

    assert!(c_score.is_some(), "Node C must be in traversal results");
    let score = c_score.unwrap(); // unwrap
    assert!(
        (score - 0.7).abs() < 1e-4,
        "Multi-traverse must keep max score 0.7, got {score}"
    );
}

// ANCHOR[contextra-graph:SRC-CSR-TESTS-PERSISTENCE-TESTS-006]
#[test]
fn test_concurrent_add_edge() {
    crate::test_doubles::block_on(test_concurrent_add_edge_body())
}

async fn test_concurrent_add_edge_body() {
    let graph = Arc::new(CsrGraph::new());

    // Pre-create center entity
    let center_id = EntityId::new(999);
    graph
        .add_entity(Entity::new(center_id, "Center", "Type"))
        .unwrap(); // unwrap

    for i in 1..=20 {
        graph
            .add_entity(Entity::new(EntityId::new(i), format!("Node{i}"), "Type"))
            .unwrap(); // unwrap
    }

    let mut handles = Vec::new();

    for i in 1..=20 {
        let g = graph.clone();
        let handle = std::thread::spawn(move || {
            crate::test_doubles::block_on(async move {
                let target = EntityId::new(i);
                g.as_ref()
                    .add_edge(Edge::new(center_id, target, "connect"))
                    .unwrap(); // unwrap
            })
        });
        handles.push(handle);
    }

    for h in handles {
        h.join().unwrap(); // unwrap
    }

    let neighbors = graph.neighbors(center_id); // unwrap
    assert_eq!(
        neighbors.len(),
        20,
        "All 20 concurrent edges must be committed without lost updates"
    );
}

// ANCHOR[contextra-graph:SRC-CSR-TESTS-PERSISTENCE-TESTS-008]
#[test]
fn test_graph_edges_survive_storage_roundtrip() {
    crate::test_doubles::block_on(test_graph_edges_survive_storage_roundtrip_body())
}

async fn test_graph_edges_survive_storage_roundtrip_body() {
    use crate::test_doubles::InMemoryStorageEngine;

    let storage = Arc::new(InMemoryStorageEngine::new());
    let graph = CsrGraph::with_config_and_storage(CsrGraphConfig::default(), storage.clone());
    let tx = TxId::new(1);
    let id_a = EntityId::from_key("alice").unwrap(); // unwrap allowed
    let id_b = EntityId::from_key("bob").unwrap(); // unwrap allowed
    let mut batch = crate::GraphBatch::new();
    batch
        .upsert_entity(Entity::new(id_a, "alice", "Person"))
        .upsert_entity(Entity::new(id_b, "bob", "Person"))
        .add_edge(Edge::new(id_a, id_b, "knows"));
    graph
        .apply_persisted(storage.as_ref(), tx, batch)
        .await
        .unwrap(); // unwrap allowed
    storage.commit(tx).await.unwrap(); // unwrap allowed
    storage.flush().await.unwrap(); // unwrap allowed
    drop(graph);

    let graph2 = CsrGraph::load_from_storage(storage.as_ref()).await.unwrap(); // unwrap allowed
    let neighbors = graph2.traverse(id_a, 1).unwrap(); // unwrap allowed
    assert!(
        !neighbors.is_empty(),
        "Kante muss storage-roundtrip überleben"
    );
    assert!(neighbors.iter().any(|(id, _)| *id == id_b));
}

// ANCHOR[contextra-graph:SRC-CSR-TESTS-PERSISTENCE-TESTS-012]
#[test]
fn test_traverse_at_time_unbounded_validity() {
    crate::test_doubles::block_on(test_traverse_at_time_unbounded_validity_body())
}

async fn test_traverse_at_time_unbounded_validity_body() {
    let graph = CsrGraph::new();
    let id1 = EntityId::new(1);
    let id2 = EntityId::new(2);

    graph.add_entity(Entity::new(id1, "N1", "T")).unwrap(); // unwrap
    graph.add_entity(Entity::new(id2, "N2", "T")).unwrap(); // unwrap

    let edge = Edge::new(id1, id2, "always_valid");
    graph.add_edge(edge).unwrap(); // unwrap

    let res = graph.traverse_scoped(id1, 1, &AllSources, None).unwrap(); // unwrap
    assert_eq!(
        res.len(),
        1,
        "Unbounded edge must be valid at any point in time"
    );
}

proptest::proptest! {
// ANCHOR[contextra-graph:SRC-CSR-TESTS-PERSISTENCE-TESTS-014]
    #[test]
    fn test_prop_edge_visible_monotone(
        vf in 0u64..100,
        vt in 100u64..200,
        as_of in 0u64..200,
    ) {
        let visible = crate::csr::visibility::is_edge_visible_business(
            Some(vf as i64),
            Some(vt as i64),
            as_of as i64,
        );
        let expected = vf <= as_of && as_of < vt;
        proptest::prop_assert_eq!(visible, expected);
    }

// ANCHOR[contextra-graph:SRC-CSR-TESTS-PERSISTENCE-TESTS-015]
    #[test]
    fn test_prop_traverse_at_time_never_panics(
        node_count in 1..=15usize,
        edge_specs in proptest::collection::vec((0..15usize, 0..15usize, 0u64..50u64, 50u64..100u64), 0..30),
        start_idx in 0..15usize,
        hops in 0usize..5,
        as_of in 0u64..150u64,
    ) {
        let res: std::result::Result<(), proptest::test_runner::TestCaseError> = crate::test_doubles::block_on(async {
            let graph = CsrGraph::new();
            for i in 0..node_count {
                let _ = graph
                    .add_entity(Entity::new(EntityId::new(i as u64 + 1), format!("N{i}"), "Node"));
            }

            for (src, dst, vf, vt) in edge_specs {
                let src_id = EntityId::new((src % node_count) as u64 + 1);
                let dst_id = EntityId::new((dst % node_count) as u64 + 1);
                let mut edge = Edge::new(src_id, dst_id, "link");
                edge.business_valid_from = Some(vf as i64);
                edge.business_valid_to = Some(vt as i64);
                let _ = graph.add_edge(edge);
            }

            let start = EntityId::new((start_idx % node_count) as u64 + 1);
            let _res = graph.traverse_scoped(start, hops, &AllSources, Some(as_of as i64));
            Ok(())
        });
        res?;
    }
}

// ANCHOR[contextra-graph:SRC-CSR-TESTS-PERSISTENCE-TESTS-016]
#[test]
fn test_prop_csr_graph_traverse_at_consistency() {
    use proptest::prelude::*;

    #[derive(Debug, Clone)]
    enum Op {
        AddEntity(u64),
        AddEdge(u64, u64),
        RemoveEdge(u64, u64),
    }

    let op_strategy = proptest::collection::vec(
        prop_oneof![
            (1u64..20).prop_map(Op::AddEntity),
            (1u64..20, 1u64..20).prop_map(|(f, t)| Op::AddEdge(f, t)),
            (1u64..20, 1u64..20).prop_map(|(f, t)| Op::RemoveEdge(f, t)),
        ],
        10..80,
    );

    proptest!(ProptestConfig::with_cases(20), |(ops in op_strategy)| {

        // Referenzmodell: Entitäten und Kantenmenge nach direktem Nachspielen der Operationen.
        let graph = CsrGraph::new();
        let mut entities = std::collections::BTreeSet::new();
        let mut edges = std::collections::BTreeSet::new();
        for op in ops {
            match op {
                Op::AddEntity(id) => {
                    graph.add_entity(Entity::new(EntityId::new(id), "N", "T")).unwrap(); // unwrap
                    entities.insert(id);
                }
                Op::AddEdge(from, to) if from != to => {
                    graph
                        .add_edge(Edge::new(EntityId::new(from), EntityId::new(to), "E"))
                        .unwrap(); // unwrap
                    edges.insert((from, to));
                }
                Op::AddEdge(..) => {}
                Op::RemoveEdge(from, to) => {
                    graph.remove_edge(EntityId::new(from), EntityId::new(to)).unwrap(); // unwrap
                    edges.remove(&(from, to));
                }
            }
        }
        for &start in &entities {
            let res = graph.traverse_at(EntityId::new(start), 1, &AllSources).unwrap(); // unwrap
            let actual: std::collections::BTreeSet<u64> =
                res.into_iter().map(|(id, _)| id.inner()).collect();
            let expected: std::collections::BTreeSet<u64> = edges
                .iter()
                .filter(|(f, t)| *f == start && entities.contains(t))
                .map(|(_, t)| *t)
                .collect();
            prop_assert_eq!(actual, expected, "Nachbarn von {} müssen dem Referenzmodell entsprechen", start);
        }
    });
}

// ANCHOR[contextra-graph:SRC-CSR-TESTS-PERSISTENCE-TESTS-017]
#[test]
#[allow(non_snake_case)]
fn test_compact_async_CASE_dirty_and_clean_states() {
    crate::test_doubles::block_on(test_compact_async_CASE_dirty_and_clean_states_body())
}

#[allow(non_snake_case)]
async fn test_compact_async_CASE_dirty_and_clean_states_body() {
    let graph = Arc::new(CsrGraph::new());

    // Stage and commit an edge to mark graph dirty
    graph
        .add_entity(Entity::new(EntityId::new(1), "A", "T"))
        .unwrap(); // unwrap allowed
    graph
        .add_entity(Entity::new(EntityId::new(2), "B", "T"))
        .unwrap(); // unwrap allowed
    graph
        .as_ref()
        .add_edge(Edge::new(EntityId::new(1), EntityId::new(2), "rel"))
        .unwrap(); // unwrap allowed

    assert!(graph.inner_read().is_dirty);

    // compact_async on dirty graph
    graph.compact_within_budget(); // unwrap allowed

    assert!(!graph.inner_read().is_dirty);
    assert_eq!(graph.inner_read().targets.len(), 1);

    // compact_async no-op on clean graph
    graph.compact_within_budget(); // unwrap allowed
    assert!(!graph.inner_read().is_dirty);
}
