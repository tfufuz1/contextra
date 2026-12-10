//! Grundlegende Funktionsprüfungen für `CsrGraph`.
//!
//! # Zweck
//! Testet Kantenhinzufügung, Gewichtsberechnung und Kantenentfernung in Standardfällen.

use super::super::*;
use crate::csr::types::CsrGraphConfig;
use contextra_ports::GraphIndex;
use contextra_types::{ContextraError, DocId, Edge, Entity, EntityId};
use std::sync::Arc;

pub(super) async fn setup_test_graph() -> CsrGraph {
    let graph = CsrGraph::new();

    for id in 1..=5 {
        graph
            .add_entity(Entity::new(EntityId::new(id), format!("P{}", id), "Person"))
            .expect("valid setup"); // expect
    }

    graph
        .add_edge(Edge::new(EntityId::new(1), EntityId::new(2), "knows").with_weight(1.0))
        .expect("valid edge"); // expect
    graph
        .add_edge(Edge::new(EntityId::new(2), EntityId::new(3), "knows").with_weight(0.8))
        .expect("valid edge"); // expect
    graph
        .add_edge(Edge::new(EntityId::new(3), EntityId::new(4), "knows").with_weight(0.6))
        .expect("valid edge"); // expect
    graph
        .add_edge(Edge::new(EntityId::new(4), EntityId::new(5), "knows").with_weight(0.5))
        .expect("valid edge"); // expect
    graph
        .add_edge(Edge::new(EntityId::new(2), EntityId::new(5), "knows").with_weight(0.4))
        .expect("valid edge"); // expect

    graph.compact();
    graph
}

// ANCHOR[contextra-graph:SRC-CSR-TESTS-BASIC-TESTS-001]
#[test]
fn test_sentinel_representation_no_value_cases() {
    crate::test_doubles::block_on(test_sentinel_representation_no_value_cases_body())
}

async fn test_sentinel_representation_no_value_cases_body() {
    let graph = Arc::new(CsrGraph::new());
    let id1 = EntityId::new(10);
    let id2 = EntityId::new(20);

    graph
        .add_entity(Entity::new(id1, "Node10", "Type"))
        .expect("add entity");
    graph
        .add_entity(Entity::new(id2, "Node20", "Type"))
        .expect("add entity");

    // Edge with no optional validities or doc_ids inserted directly with None validities
    graph
        .insert_edge_direct_with_validity(id1, id2, 1.0, None, None, None)
        .expect("add edge");
    graph.compact();

    let inner = graph.inner_read();
    assert_eq!(inner.business_valid_froms[0], i64::MIN);
    assert_eq!(inner.business_valid_tos[0], i64::MIN);
    assert_eq!(inner.source_doc_ids[0], DocId::new(0));

    // Helper getters must return None for sentinel values
    assert_eq!(inner.business_valid_from_at(0), None);
    assert_eq!(inner.business_valid_to_at(0), None);
    assert_eq!(inner.source_doc_id_at(0), None);
}

// ANCHOR[contextra-graph:SRC-CSR-TESTS-BASIC-TESTS-002]
#[test]
fn test_invalid_edge_weights_rejected() {
    crate::test_doubles::block_on(test_invalid_edge_weights_rejected_body())
}

async fn test_invalid_edge_weights_rejected_body() {
    let graph = Arc::new(CsrGraph::new());
    let id1 = EntityId::new(1);
    let id2 = EntityId::new(2);

    // NaN weight
    let err_nan = graph.insert_edge_direct(id1, id2, f32::NAN).unwrap_err();
    assert!(matches!(err_nan, ContextraError::InvalidInput(_)));

    // Infinity weight
    let err_inf = graph
        .insert_edge_direct(id1, id2, f32::INFINITY)
        .unwrap_err();
    assert!(matches!(err_inf, ContextraError::InvalidInput(_)));

    // Neg Infinity weight
    let err_neginf = graph
        .insert_edge_direct(id1, id2, f32::NEG_INFINITY)
        .unwrap_err();
    assert!(matches!(err_neginf, ContextraError::InvalidInput(_)));

    // Negative weight
    let err_neg = graph.insert_edge_direct(id1, id2, -1.0).unwrap_err();
    assert!(matches!(err_neg, ContextraError::InvalidInput(_)));

    // add_edge with NaN
    let edge_nan = Edge::new(id1, id2, "rel").with_weight(f32::NAN);
    let err_add = graph.as_ref().add_edge(edge_nan).unwrap_err();
    assert!(matches!(err_add, ContextraError::InvalidInput(_)));
}

// ANCHOR[contextra-graph:SRC-CSR-TESTS-BASIC-TESTS-003]
#[test]
fn test_compact_entities_without_edges_syncs_offsets() {
    crate::test_doubles::block_on(test_compact_entities_without_edges_syncs_offsets_body())
}

async fn test_compact_entities_without_edges_syncs_offsets_body() {
    let graph = CsrGraph::new();

    // Add 5 entities without adding any edges
    for id in 1..=5 {
        graph
            .add_entity(Entity::new(EntityId::new(id), format!("E{id}"), "Entity"))
            .unwrap(); // unwrap
    }

    // Before compact(), reverse_map has 5 entities
    {
        let inner = graph.inner_read();
        assert_eq!(inner.reverse_map.len(), 5);
    }

    graph.compact();

    // After compact(), offsets length MUST equal reverse_map.len() + 1 = 6
    {
        let inner = graph.inner_read();
        assert_eq!(inner.reverse_map.len(), 5);
        assert_eq!(inner.offsets.len(), 6);
        assert_eq!(*inner.offsets, vec![0, 0, 0, 0, 0, 0]);
    }
}

// ANCHOR[contextra-graph:SRC-CSR-TESTS-BASIC-TESTS-004]
#[test]
fn test_csr_graph_compact_layout() {
    crate::test_doubles::block_on(test_csr_graph_compact_layout_body())
}

async fn test_csr_graph_compact_layout_body() {
    let graph = CsrGraph::new();

    graph
        .add_entity(Entity::new(EntityId::new(1), "A", "T"))
        .unwrap(); // unwrap
    graph
        .add_entity(Entity::new(EntityId::new(2), "B", "T"))
        .unwrap(); // unwrap
    graph
        .add_edge(Edge::new(EntityId::new(1), EntityId::new(2), "E"))
        .unwrap(); // unwrap

    {
        let inner = graph.inner_read();
        assert!(inner.is_dirty);
        assert_eq!(inner.targets.len(), 0);
    }

    graph.compact();

    {
        let inner = graph.inner_read();
        assert!(!inner.is_dirty);
        assert_eq!(inner.targets.len(), 1);
        assert_eq!(inner.offsets.len(), 3);
        assert_eq!(inner.offsets[0], 0);
        assert_eq!(inner.offsets[1] + (inner.offsets[2] - inner.offsets[1]), 1);
    }
}

// ANCHOR[contextra-graph:SRC-CSR-TESTS-BASIC-TESTS-005]
#[test]
fn test_csr_delta_buffer_uncompacted_traversal() {
    crate::test_doubles::block_on(test_csr_delta_buffer_uncompacted_traversal_body())
}

async fn test_csr_delta_buffer_uncompacted_traversal_body() {
    // Test that committed edges in the pending_edges delta buffer (uncompacted)
    // are correctly traversed without needing compact() call.
    let graph = CsrGraph::with_config(CsrGraphConfig {
        rebuild_threshold: 1000,
        ..Default::default()
    });

    graph
        .add_entity(Entity::new(EntityId::new(1), "A", "Node"))
        .unwrap(); // unwrap
    graph
        .add_entity(Entity::new(EntityId::new(2), "B", "Node"))
        .unwrap(); // unwrap
    graph
        .add_entity(Entity::new(EntityId::new(3), "C", "Node"))
        .unwrap(); // unwrap

    graph
        .add_edge(Edge::new(EntityId::new(1), EntityId::new(2), "knows").with_weight(1.0))
        .unwrap(); // unwrap

    // Edge 1->2 is committed in pending_edges (uncompacted)
    {
        let inner = graph.inner_read();
        assert!(inner.is_dirty);
        assert_eq!(inner.pending_edge_count, 1);
        assert_eq!(inner.targets.len(), 0); // Not in CSR targets yet
    }

    // Traversal MUST find Entity 2 directly from pending_edges delta buffer
    let results = graph.traverse(EntityId::new(1), 1).unwrap(); // unwrap
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].0, EntityId::new(2));

    // Add second edge 2->3 in next transaction
    graph
        .add_edge(Edge::new(EntityId::new(2), EntityId::new(3), "knows").with_weight(0.8))
        .unwrap(); // unwrap

    // Traversal from 1 (max 2 hops) MUST find both 2 and 3 through delta buffer
    let results_2hop = graph.traverse(EntityId::new(1), 2).unwrap(); // unwrap
    assert_eq!(results_2hop.len(), 2);
    let ids: Vec<_> = results_2hop.iter().map(|(id, _)| id.inner()).collect();
    assert!(ids.contains(&2));
    assert!(ids.contains(&3));
}

// ANCHOR[contextra-graph:SRC-CSR-TESTS-BASIC-TESTS-008]
#[test]
fn test_csr_graph_bfs_score_decay() {
    crate::test_doubles::block_on(test_csr_graph_bfs_score_decay_body())
}

async fn test_csr_graph_bfs_score_decay_body() {
    let graph = setup_test_graph().await;
    let results = graph.traverse(EntityId::new(1), 3).expect("traverse"); // expect

    assert_eq!(results.len(), 4);

    let score_map: ahash::AHashMap<_, _> = results.into_iter().collect();

    let s2 = *score_map.get(&EntityId::new(2)).expect("node 2 missing"); // expect
    let s3 = *score_map.get(&EntityId::new(3)).expect("node 3 missing"); // expect
    let s4 = *score_map.get(&EntityId::new(4)).expect("node 4 missing"); // expect
    let s5 = *score_map.get(&EntityId::new(5)).expect("node 5 missing"); // expect

    assert!((s2 - 0.7).abs() < f32::EPSILON);
    assert!((s3 - 0.392).abs() < f32::EPSILON);
    assert!((s5 - 0.196).abs() < f32::EPSILON);
    assert!((s4 - 0.16464).abs() < f32::EPSILON);
}

// ANCHOR[contextra-graph:SRC-CSR-TESTS-BASIC-TESTS-009]
#[test]
fn test_csr_graph_cycle_handling() {
    crate::test_doubles::block_on(test_csr_graph_cycle_handling_body())
}

async fn test_csr_graph_cycle_handling_body() {
    let graph = CsrGraph::new();
    graph
        .add_entity(Entity::new(EntityId::new(1), "A", "N"))
        .unwrap(); // unwrap
    graph
        .add_entity(Entity::new(EntityId::new(2), "B", "N"))
        .unwrap(); // unwrap
    graph
        .add_edge(Edge::new(EntityId::new(1), EntityId::new(2), "E"))
        .unwrap(); // unwrap
    graph
        .add_edge(Edge::new(EntityId::new(2), EntityId::new(1), "E"))
        .unwrap(); // unwrap

    let results = graph.traverse(EntityId::new(1), 5).expect("traverse"); // expect
    assert_eq!(results.len(), 1);
    assert_eq!(results[0].0, EntityId::new(2));
}

// ANCHOR[contextra-graph:SRC-CSR-TESTS-BASIC-TESTS-010]
#[test]
fn test_csr_graph_max_hop_enforcement() {
    crate::test_doubles::block_on(test_csr_graph_max_hop_enforcement_body())
}

async fn test_csr_graph_max_hop_enforcement_body() {
    let graph = setup_test_graph().await;

    // Traverse from 1, max hops 1 -> Should only find Node 2
    let results_hop1 = graph.traverse(EntityId::new(1), 1).expect("traverse 1 hop"); // expect
    assert_eq!(results_hop1.len(), 1);
    assert_eq!(results_hop1[0].0, EntityId::new(2));

    // Traverse from 3, max hops 1 -> Should only find Node 4
    let results_hop1_n3 = graph.traverse(EntityId::new(3), 1).expect("traverse 1 hop"); // expect
    assert_eq!(results_hop1_n3.len(), 1);
    assert_eq!(results_hop1_n3[0].0, EntityId::new(4));
}

// ANCHOR[contextra-graph:SRC-CSR-TESTS-BASIC-TESTS-011]
#[test]
fn test_csr_graph_stats_accuracy() {
    crate::test_doubles::block_on(test_csr_graph_stats_accuracy_body())
}

async fn test_csr_graph_stats_accuracy_body() {
    let graph = setup_test_graph().await;
    let stats = graph.stats().expect("valid stats"); // expect

    assert_eq!(stats.num_entities, 5);
    assert_eq!(stats.num_edges, 5);

    // Calculate expected memory based on implementation
    let inner = graph.inner_read();
    let expected_mem = (inner.reverse_map.len() * std::mem::size_of::<EntityId>())
        + (inner.entities.len() * std::mem::size_of::<Option<Entity>>())
        + (inner.offsets.len() * std::mem::size_of::<usize>())
        + (inner.targets.len() * std::mem::size_of::<usize>())
        + (inner.weights.len() * std::mem::size_of::<f32>());

    assert_eq!(stats.memory_usage_bytes, expected_mem);
}

// ANCHOR[contextra-graph:SRC-CSR-TESTS-BASIC-TESTS-014]
#[test]
fn test_upsert_entity_last_write_wins() {
    crate::test_doubles::block_on(test_upsert_entity_last_write_wins_body())
}

async fn test_upsert_entity_last_write_wins_body() {
    let graph = CsrGraph::new();

    // Simulated Quelle A: Kanonische TxId (z.B. 42)
    // Simulated Quelle B: Kollidierende TxId mit demselben Wert 42 aus anderer Herkunft

    graph
        .add_entity(Entity::new(EntityId::new(10), "EntityFromA", "TypeA"))
        .unwrap(); // unwrap

    // Staging unter gleicher TxId ueberschreibt staged entity fuer EntityId(10) in der staged HashMap
    graph
        .add_entity(Entity::new(EntityId::new(10), "EntityFromB", "TypeB"))
        .unwrap(); // unwrap

    // Nach Commit ist der Zustand deterministisch (letzte staged Entity gewinnt)
    let inner = graph.inner_read();
    let idx = inner.id_map.get(&EntityId::new(10)).unwrap(); // unwrap
    let entity = inner.entity_at(*idx).unwrap(); // unwrap
    assert_eq!(&*entity.name, "EntityFromB");
}

// ANCHOR[contextra-graph:SRC-CSR-TESTS-BASIC-TESTS-019]
#[test]
fn test_neighbors_api() {
    crate::test_doubles::block_on(test_neighbors_api_body())
}

async fn test_neighbors_api_body() {
    let graph = CsrGraph::new();
    let id_a = EntityId::new(1);
    let id_b = EntityId::new(2);
    let id_c = EntityId::new(3);

    graph.add_entity(Entity::new(id_a, "A", "T")).unwrap(); // unwrap
    graph.add_entity(Entity::new(id_b, "B", "T")).unwrap(); // unwrap
    graph.add_entity(Entity::new(id_c, "C", "T")).unwrap(); // unwrap
    graph.add_edge(Edge::new(id_a, id_b, "rel")).unwrap(); // unwrap
    graph.add_edge(Edge::new(id_a, id_c, "rel")).unwrap(); // unwrap

    let n = graph.neighbors(id_a); // unwrap
    assert_eq!(n.len(), 2);
    assert!(n.contains(&id_b));
    assert!(n.contains(&id_c));
}

// ANCHOR[contextra-graph:SRC-CSR-TESTS-BASIC-TESTS-020]
#[test]
fn test_neighbors_hub_node_dedup() {
    crate::test_doubles::block_on(test_neighbors_hub_node_dedup_body())
}

async fn test_neighbors_hub_node_dedup_body() {
    let graph = CsrGraph::new();
    let hub_id = EntityId::new(1);

    graph
        .add_entity(Entity::new(hub_id, "Hub", "Type"))
        .unwrap();

    // Create 100 leaf nodes and 100 outgoing edges, including duplicate edges
    for i in 2..=101 {
        let leaf_id = EntityId::new(i);
        graph
            .add_entity(Entity::new(leaf_id, format!("Leaf_{i}"), "Type"))
            .unwrap();
        graph.add_edge(Edge::new(hub_id, leaf_id, "rel")).unwrap();
        // Duplicate edge to same target
        graph
            .add_edge(Edge::new(hub_id, leaf_id, "rel_dup"))
            .unwrap();
    }

    let neighbors = graph.neighbors(hub_id);
    assert!(
        neighbors.len() <= 100,
        "Hub node neighbors count must be <= 100 unique entities, got {}",
        neighbors.len()
    );
    assert_eq!(
        neighbors.len(),
        100,
        "Hub node with 100 leaves must return exactly 100 unique neighbors"
    );

    let unique_neighbors: ahash::AHashSet<_> = neighbors.iter().copied().collect();
    assert_eq!(
        unique_neighbors.len(),
        neighbors.len(),
        "Neighbors returned must not contain duplicate EntityIds"
    );
}
