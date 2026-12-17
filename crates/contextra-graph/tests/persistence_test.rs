//! Persistenztest für den gesamten CSR-Graphzustand.
//!
//! # Zweck
//! Prüft Serialisierung, Deserialisierung und Integritätsvalidierung nach Wiederanlauf.

use crate::support::at;
use contextra_graph::test_doubles::InMemoryStorageEngine;
use contextra_graph::CsrGraph;
use contextra_ports::{GraphIndex, StorageEngine};
use contextra_types::{Edge, Entity, EntityId, TxId};
use std::sync::Arc;

// ANCHOR[contextra-graph:TESTS-PERSISTENCE-TEST-001]
#[test]
fn test_graph_survives_restart() {
    contextra_graph::test_doubles::block_on(test_graph_survives_restart_body())
}

async fn test_graph_survives_restart_body() {
    let storage = Arc::new(InMemoryStorageEngine::new());

    // Phase 1: Graph öffnen, Daten einfügen, committen
    {
        let storage = storage.clone();
        let graph = CsrGraph::new();
        let tx = TxId::new(1);
        storage
            .commit_batch(&graph, tx, {
                let mut b = contextra_graph::GraphBatch::new();
                b.upsert_entity(Entity::new(
                    EntityId::from_key("kunde_mueller").unwrap(),
                    "Kunde Mueller",
                    "Kunde",
                ));
                b
            })
            .await
            .unwrap();
        storage
            .commit_batch(&graph, tx, {
                let mut b = contextra_graph::GraphBatch::new();
                b.upsert_entity(Entity::new(
                    EntityId::from_key("produkt_123").unwrap(),
                    "Produkt 123",
                    "Produkt",
                ));
                b
            })
            .await
            .unwrap();
        storage
            .commit_batch(&graph, tx, {
                let mut b = contextra_graph::GraphBatch::new();
                b.add_edge(
                    Edge::new(
                        EntityId::from_key("kunde_mueller").unwrap(),
                        EntityId::from_key("produkt_123").unwrap(),
                        "kauft",
                    )
                    .with_weight(0.9),
                );
                b
            })
            .await
            .unwrap();
        storage.commit(tx).await.unwrap();
    }

    // Phase 2: Neuer Storage/Graph-Handle auf gleichem Pfad → muss Daten wiederfinden
    {
        let storage = storage.clone();
        let loaded_graph = CsrGraph::load_from_storage(storage.as_ref()).await.unwrap();
        assert_eq!(loaded_graph.entity_count(), 2);

        let results = loaded_graph
            .traverse(EntityId::from_key("kunde_mueller").unwrap(), 1)
            .unwrap();
        assert_eq!(results.len(), 1);
        assert_eq!(
            at(&results, 0).0,
            EntityId::from_key("produkt_123").unwrap()
        );
    }
}

// ANCHOR[contextra-graph:TESTS-PERSISTENCE-TEST-002]
#[test]
fn test_graph_survives_reload() {
    contextra_graph::test_doubles::block_on(test_graph_survives_reload_body())
}

async fn test_graph_survives_reload_body() {
    let storage = Arc::new(InMemoryStorageEngine::new());

    let storage = storage.clone();

    // Entitäten und Kanten einfügen
    let tx = TxId::new(1);
    let graph = CsrGraph::new();
    storage
        .commit_batch(&graph, tx, {
            let mut b = contextra_graph::GraphBatch::new();
            b.upsert_entity(Entity::new(
                EntityId::from_key("A").unwrap(),
                "Doc A",
                "Doc",
            ));
            b
        })
        .await
        .unwrap();
    storage
        .commit_batch(&graph, tx, {
            let mut b = contextra_graph::GraphBatch::new();
            b.upsert_entity(Entity::new(
                EntityId::from_key("B").unwrap(),
                "Doc B",
                "Doc",
            ));
            b
        })
        .await
        .unwrap();
    storage
        .commit_batch(&graph, tx, {
            let mut b = contextra_graph::GraphBatch::new();
            b.add_edge(
                Edge::new(
                    EntityId::from_key("A").unwrap(),
                    EntityId::from_key("B").unwrap(),
                    "related",
                )
                .with_weight(0.9),
            );
            b
        })
        .await
        .unwrap();
    storage.commit(tx).await.unwrap();

    // Graph neu laden (simuliert Neustart)
    let graph2 = CsrGraph::load_from_storage(storage.as_ref()).await.unwrap();

    // Entity-Count prüfen
    assert_eq!(
        graph2.entity_count(),
        2,
        "Geladener Graph muss 2 Entities haben"
    );

    // Edge-Count prüfen
    assert_eq!(graph2.edge_count(), 1, "Geladener Graph muss 1 Edge haben");

    // Traversal muss Ergebnis liefern
    let results = graph2
        .traverse(EntityId::from_key("A").unwrap(), 2)
        .unwrap();
    assert!(
        !results.is_empty(),
        "Graph muss nach Reload traversierbar sein"
    );
    assert!(
        results
            .iter()
            .any(|(id, _)| *id == EntityId::from_key("B").unwrap()),
        "Traversal muss Entity B finden, got: {:?}",
        results
    );
}

// ANCHOR[contextra-graph:TESTS-PERSISTENCE-TEST-003]
#[test]
fn edges_survive_restart() {
    contextra_graph::test_doubles::block_on(edges_survive_restart_body())
}

async fn edges_survive_restart_body() {
    let storage = Arc::new(InMemoryStorageEngine::new());
    let graph = CsrGraph::new();
    let tx = TxId::new(1);
    let id_a = EntityId::from_key("id_a").unwrap();
    let id_b = EntityId::from_key("id_b").unwrap();

    storage
        .commit_batch(&graph, tx, {
            let mut b = contextra_graph::GraphBatch::new();
            b.upsert_entity(Entity::new(id_a, "Node A", "Type"));
            b
        })
        .await
        .unwrap();
    storage
        .commit_batch(&graph, tx, {
            let mut b = contextra_graph::GraphBatch::new();
            b.upsert_entity(Entity::new(id_b, "Node B", "Type"));
            b
        })
        .await
        .unwrap();
    storage
        .commit_batch(&graph, tx, {
            let mut b = contextra_graph::GraphBatch::new();
            b.add_edge(Edge::new(id_a, id_b, "relates"));
            b
        })
        .await
        .unwrap();
    storage.commit(tx).await.unwrap();

    // Simuliere Neustart: neuer Graph aus derselben Storage
    let graph2 = CsrGraph::load_from_storage(storage.as_ref()).await.unwrap();
    let neighbors = graph2.neighbors(id_a);
    assert!(neighbors.contains(&id_b), "Kante nicht persistiert!");
}
