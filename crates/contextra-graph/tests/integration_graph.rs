//! End-to-End-Integrationstest für den vollständigen CSR-Graphlebenszyklus.
//!
//! # Zweck
//! Deckt den Ablauf aus Knotenregistrierung, Kantenmutation, PageRank und Persistenz ab.

use crate::support::at;
use contextra_graph::CsrGraph;
use contextra_ports::{AllSources, AllowedSources, GraphIndex};
use contextra_types::{DocId, Edge, Entity, EntityId, TxId};

// ANCHOR[contextra-graph:TESTS-INTEGRATION-GRAPH-001]
#[test]
fn test_graph_integration_pipeline() {
    contextra_graph::test_doubles::block_on(test_graph_integration_pipeline_body())
}

async fn test_graph_integration_pipeline_body() {
    let graph = CsrGraph::new();

    // 1. Establish node ontology
    let e1 = Entity::new(EntityId::new(10), "Root", "Directory");
    let e2 = Entity::new(EntityId::new(20), "ChildA", "File");
    let e3 = Entity::new(EntityId::new(30), "ChildB", "File");

    graph.add_entity(e1).expect("valid entity");
    graph.add_entity(e2).expect("valid entity");
    graph.add_entity(e3).expect("valid entity");

    // 2. Establish edge geometry
    let edge_a = Edge::new(EntityId::new(10), EntityId::new(20), "contains").with_weight(0.9);
    let edge_b = Edge::new(EntityId::new(10), EntityId::new(30), "contains").with_weight(0.5);

    graph.add_edge(edge_a).expect("valid edge");
    graph.add_edge(edge_b).expect("valid edge");

    // 3. Commit

    // 4. Validate Traversal
    let results = graph.traverse(EntityId::new(10), 1).expect("traverse");

    assert_eq!(results.len(), 2);
    // Highest weight should be first (ChildA / 20)
    assert_eq!(at(&results, 0).0, EntityId::new(20));
    assert_eq!(at(&results, 1).0, EntityId::new(30));

    // Decayed weight validation
    assert!(
        at(&results, 0).1 > at(&results, 1).1,
        "Scoring must be proportional to weight"
    );
}

// ANCHOR[contextra-graph:TESTS-INTEGRATION-GRAPH-002]
#[test]
fn test_temporal_graph_time_travel() {
    contextra_graph::test_doubles::block_on(test_temporal_graph_time_travel_body())
}

async fn test_temporal_graph_time_travel_body() {
    // D-150/E-53: Sichtbarkeit folgt dem Scope der erlaubten Quelldokumente.
    let graph = CsrGraph::new();
    let doc = DocId::new(7);

    graph
        .add_entity(Entity::new(EntityId::new(1), "A", "Person"))
        .unwrap();
    graph
        .add_entity(Entity::new(EntityId::new(2), "B", "Person"))
        .unwrap();

    let mut edge_ab = Edge::new(EntityId::new(1), EntityId::new(2), "knows");
    edge_ab.source_doc_id = Some(doc);
    graph.add_edge(edge_ab).unwrap();

    let erlaubt = AllowedSources([doc].into_iter().collect());
    let res1 = graph.traverse_at(EntityId::new(1), 1, &erlaubt).unwrap();
    assert!(
        !res1.is_empty(),
        "Kante muss bei erlaubter Quelle sichtbar sein"
    );

    let zurueckgezogen = AllowedSources(Default::default());
    let res2 = graph
        .traverse_at(EntityId::new(1), 1, &zurueckgezogen)
        .unwrap();
    assert!(
        res2.is_empty(),
        "Kante eines zurückgezogenen Dokuments muss unsichtbar sein"
    );
}

// ANCHOR[contextra-graph:TESTS-INTEGRATION-GRAPH-003]
#[test]
fn test_bitemporal_graph_time_travel_integration() {
    contextra_graph::test_doubles::block_on(test_bitemporal_graph_time_travel_integration_body())
}

async fn test_bitemporal_graph_time_travel_integration_body() {
    let graph = CsrGraph::new();
    let tx1 = TxId::new(1);
    let id_company = EntityId::new(100);
    let id_contractor = EntityId::new(200);

    graph
        .add_entity(Entity::new(id_company, "ACME Corp", "Company"))
        .unwrap();
    graph
        .add_entity(Entity::new(id_contractor, "Consultant", "Person"))
        .unwrap();

    // Contract recorded in System at tx1 (valid tx1..infinity),
    // but business contract validity is 2023-01-01 (1672531200000 ms) to 2025-12-31 (1767139200000 ms).
    let contract_edge = Edge::new(id_company, id_contractor, "employs")
        .with_tx_validity(Some(tx1), None)
        .with_business_validity(Some(1672531200000), Some(1767139200000));

    graph.add_edge(contract_edge).unwrap();

    // 1. System time tx1, Business time in 2022 (before contract) -> NOT visible
    let res_2022 = graph
        .traverse_scoped(id_company, 1, &AllSources, Some(1640995200000))
        .unwrap();
    assert!(res_2022.is_empty(), "Contract not yet effective in 2022");

    // 2. System time tx1, Business time in 2024 (during contract) -> VISIBLE
    let res_2024 = graph
        .traverse_scoped(id_company, 1, &AllSources, Some(1704067200000))
        .unwrap();
    assert_eq!(res_2024.len(), 1, "Contract active in 2024");
    assert_eq!(at(&res_2024, 0).0, id_contractor);

    // 3. System time tx1, Business time in 2026 (after contract) -> NOT visible
    let res_2026 = graph
        .traverse_scoped(id_company, 1, &AllSources, Some(1767225600000))
        .unwrap();
    assert!(res_2026.is_empty(), "Contract expired in 2026");
}
