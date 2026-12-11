//! Verifikationstest für die lückenlose Erfassung von Quell-Dokument-IDs bei Kanten.
//!
//! Entitäts-IDs beginnen bei 1, weil `EntityId(0)` reserviert ist (`GX-19`).
//!
//! # Zweck
//! Verhindert den Verlust von Provenienz-Informationen bei Kantenmodifikationen.

use contextra_graph::CsrGraph;
use contextra_ports::GraphIndex;
use contextra_types::{DocId, Edge, Entity, EntityId, TxId};
use std::sync::Arc;

// ANCHOR[contextra-graph:TESTS-SOURCE-DOC-IDS-POPULATED-001]
#[test]
fn proof_source_doc_ids_set_after_compact() {
    contextra_graph::test_doubles::block_on(proof_source_doc_ids_set_after_compact_body())
}

async fn proof_source_doc_ids_set_after_compact_body() {
    let graph = Arc::new(CsrGraph::new());

    // Add 11 entities for 10 sequential edges
    for i in 0..=10 {
        graph
            .add_entity(Entity::new(
                EntityId::new(i + 1),
                format!("Node{i}"),
                "Type",
            ))
            .unwrap();
    }

    // Add 10 edges with distinct non-zero source_doc_ids
    for i in 0..10u64 {
        let id_a = EntityId::new(i + 1);
        let id_b = EntityId::new(i + 2);
        let doc_id = DocId::from(i + 100);
        let edge = Edge::new(id_a, id_b, "relates").with_source_doc_id(doc_id);
        graph.as_ref().add_edge(edge).unwrap();
    }

    // Compact to populate CSR array source_doc_ids
    graph.compact();

    // For each edge index 0..10: get_source_doc_id(idx) must be Some(DocId::from(i + 100))
    for i in 0..10u64 {
        let idx = i as usize;
        let expected_doc = DocId::from(i + 100);
        assert_eq!(
            graph.get_source_doc_id(idx),
            Some(expected_doc),
            "source_doc_ids at index {idx} must be Some({expected_doc:?}) after compact"
        );
        let id_a = EntityId::new(i + 1);
        let id_b = EntityId::new(i + 2);
        assert_eq!(
            graph.source_doc_id_at(id_a, id_b),
            Some(expected_doc),
            "source_doc_id_at({id_a:?}, {id_b:?}) must be Some({expected_doc:?})"
        );
    }
}

// ANCHOR[contextra-graph:TESTS-SOURCE-DOC-IDS-POPULATED-002]
#[test]
fn proof_source_doc_ids_empty_before_first_compact() {
    contextra_graph::test_doubles::block_on(proof_source_doc_ids_empty_before_first_compact_body())
}

async fn proof_source_doc_ids_empty_before_first_compact_body() {
    let graph = Arc::new(CsrGraph::new());
    let id_a = EntityId::new(1);
    let id_b = EntityId::new(2);
    let doc_id = DocId::new(42);

    graph
        .add_entity(Entity::new(id_a, "NodeA", "Type"))
        .unwrap();
    graph
        .add_entity(Entity::new(id_b, "NodeB", "Type"))
        .unwrap();

    let edge = Edge::new(id_a, id_b, "relates").with_source_doc_id(doc_id);
    graph.as_ref().add_edge(edge).unwrap();

    // KNOWN: source_doc_ids erst nach compact() befüllt
    // Before compact(), the uncompacted pending_edges buffer contains the payload,
    // but CSR source_doc_ids array is still empty/unpopulated for raw index lookup.
    assert_eq!(
        graph.get_source_doc_id(0),
        None,
        "get_source_doc_id(0) must return None before compact without panic"
    );

    // source_doc_id_at checks pending_edges, so it can resolve before compact
    assert_eq!(graph.source_doc_id_at(id_a, id_b), Some(doc_id));
}

// ANCHOR[contextra-graph:TESTS-SOURCE-DOC-IDS-POPULATED-003]
#[test]
fn proof_source_doc_ids_consistent_after_multiple_compacts() {
    contextra_graph::test_doubles::block_on(
        proof_source_doc_ids_consistent_after_multiple_compacts_body(),
    )
}

async fn proof_source_doc_ids_consistent_after_multiple_compacts_body() {
    let graph = Arc::new(CsrGraph::new());

    // Phase 1: 50 edges, then compact
    for i in 0..=50 {
        graph
            .add_entity(Entity::new(
                EntityId::new(i + 1),
                format!("P1_Node{i}"),
                "Type",
            ))
            .unwrap();
    }
    for i in 0..50u64 {
        let edge = Edge::new(EntityId::new(i + 1), EntityId::new(i + 2), "rel1")
            .with_source_doc_id(DocId::from(i + 1000));
        graph.as_ref().add_edge(edge).unwrap();
    }
    graph.compact();

    // Verify first 50 edges
    for i in 0..50u64 {
        assert_eq!(
            graph.source_doc_id_at(EntityId::new(i + 1), EntityId::new(i + 2)),
            Some(DocId::from(i + 1000))
        );
    }

    // Phase 2: 50 additional edges, then compact
    for i in 50..=100u64 {
        graph
            .add_entity(Entity::new(
                EntityId::new(i + 1),
                format!("P2_Node{i}"),
                "Type",
            ))
            .unwrap();
    }
    for i in 50..100u64 {
        let edge = Edge::new(EntityId::new(i + 1), EntityId::new(i + 2), "rel2")
            .with_source_doc_id(DocId::from(i + 1000));
        graph.as_ref().add_edge(edge).unwrap();
    }
    graph.compact();

    // Verify all 100 edges after second compact
    for i in 0..100u64 {
        let id_a = EntityId::new(i + 1);
        let id_b = EntityId::new(i + 2);
        let expected_doc = DocId::from(i + 1000);
        assert_eq!(
            graph.source_doc_id_at(id_a, id_b),
            Some(expected_doc),
            "source_doc_id_at for edge {i} ({id_a:?} -> {id_b:?}) must be Some({expected_doc:?})"
        );
        assert_eq!(
            graph.get_source_doc_id(i as usize),
            Some(expected_doc),
            "CSR array index {i} must be Some({expected_doc:?})"
        );
    }
}
