//! Sequenzielle Mutationstests für komplexe Einfüge- und Löschfolgen.
//!
//! # Zweck
//! Überprüft die Konsistenz nach wechselnden `add_edge`, `remove_edge` und Re-Insert-Aufrufen.

use crate::csr::CsrGraph;
use contextra_types::{Entity, EntityId};
use std::sync::Arc;

fn create_entity(id: u64) -> Entity {
    Entity::new(EntityId::new(id), "label", "type")
}

// ANCHOR[contextra-graph:SRC-CSR-TESTS-MUTATION-SEQUENCE-TESTS-001]
#[test]
fn test_csr_mutation_sequence_equivalence() {
    crate::test_doubles::block_on(test_csr_mutation_sequence_equivalence_body())
}

async fn test_csr_mutation_sequence_equivalence_body() {
    let g = Arc::new(CsrGraph::new());

    for i in 1..=10 {
        g.insert_entity_direct(create_entity(i)).unwrap();
    }
    for i in 1..10 {
        g.insert_edge_direct_with_validity(
            EntityId::new(i),
            EntityId::new(i + 1),
            1.0,
            None,
            None,
            None,
        )
        .unwrap();
    }

    let mem1 = g.estimate_memory_bytes();
    assert!(mem1 > 0);

    g.compact_within_budget();

    let inner1 = g.inner_read();
    assert_eq!(inner1.targets.len(), 9);

    g.remove_edge(EntityId::new(5), EntityId::new(6)).unwrap();
    g.insert_edge_direct_with_validity(EntityId::new(5), EntityId::new(10), 1.0, None, None, None)
        .unwrap();

    g.compact_within_budget();

    let inner2 = g.inner_read();
    assert_eq!(inner2.targets.len(), 9);

    let res = g.as_ref().traverse(EntityId::new(5), 1).unwrap();
    let neighbors: Vec<EntityId> = res.into_iter().map(|(id, _)| id).collect();
    assert!(!neighbors.contains(&EntityId::new(6)));
    assert!(neighbors.contains(&EntityId::new(10)));

    g.insert_edge_direct_with_validity(EntityId::new(6), EntityId::new(1), 1.0, None, None, None)
        .unwrap();
    g.remove_edge(EntityId::new(1), EntityId::new(2)).unwrap();
    g.compact_within_budget();

    let res1 = g.as_ref().traverse(EntityId::new(1), 1).unwrap();
    assert!(
        res1.is_empty(),
        "1 -> 2 was removed, so traverse from 1 should be empty"
    );

    let res6 = g.as_ref().traverse(EntityId::new(6), 1).unwrap();
    let n6: Vec<EntityId> = res6.into_iter().map(|(id, _)| id).collect();
    assert!(n6.contains(&EntityId::new(1)));
}
