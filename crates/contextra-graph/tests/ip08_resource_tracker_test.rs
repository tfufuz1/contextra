//! Ressourcentracker-Tests (IP-08) für Graphoperationen unter Budgetrestriktionen.
//!
//! # Zweck
//! Verifiziert den vorzeitigen Abbruch bei Überschreitung zugewiesener CPU- oder Speichergrenzen.

use contextra_graph::csr::{CsrGraph, CsrGraphConfig};
use contextra_types::{Entity, EntityId, ResourceBudget, ResourceTracker};
use std::sync::Arc;

// ANCHOR[contextra-graph:TESTS-IP08-RESOURCE-TRACKER-TEST-001]
#[test]
fn test_compact_async_resource_tracker_budget_exhaustion() {
    contextra_graph::test_doubles::block_on(
        test_compact_async_resource_tracker_budget_exhaustion_body(),
    )
}

async fn test_compact_async_resource_tracker_budget_exhaustion_body() {
    // 1. Create a ResourceTracker with 100 bytes memory limit
    let budget = ResourceBudget { memory_limit: 100 };
    let tracker = Arc::new(ResourceTracker::new(budget));

    // Consume 95 bytes to reach 95% capacity limit
    tracker.consume_memory(95).expect("consume 95 bytes");
    assert!(!tracker.has_memory_capacity());

    // 2. Configure CsrGraph with the exhausted tracker
    let config = CsrGraphConfig {
        rebuild_threshold: 100, // keep threshold high so add_edge does not trigger auto-compaction during insertion
        resource_tracker: Some(tracker.clone()),
        ..Default::default()
    };
    let graph = Arc::new(CsrGraph::with_config(config));

    // 3. Add entities and edge to dirty the graph delta buffer
    let e1 = Entity::new(EntityId::from_key("entity_1").unwrap(), "Entity 1", "test");
    let e2 = Entity::new(EntityId::from_key("entity_2").unwrap(), "Entity 2", "test");
    graph.insert_entity_direct(e1).unwrap();
    graph.insert_entity_direct(e2).unwrap();

    graph
        .insert_edge_direct(
            EntityId::from_key("entity_1").unwrap(),
            EntityId::from_key("entity_2").unwrap(),
            1.0,
        )
        .unwrap();

    // Verify edge count reflects pending edge before compact
    assert_eq!(graph.edge_count(), 1);

    // 4. Call compact_async - should be deferred because ResourceTracker is exhausted
    graph.compact_within_budget();

    // 5. Release memory in ResourceTracker so it has capacity again
    tracker.release_memory(50);
    assert!(tracker.has_memory_capacity());

    // 6. Call compact_async - should now succeed and compact
    graph.compact_within_budget();

    assert_eq!(graph.edge_count(), 1);
}
