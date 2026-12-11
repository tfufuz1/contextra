//! Totale Ordnung (`I-GRA-2`), Budget-Überlauf (`GX-18`) und reservierte ID 0 (`GX-19`).
//!
//! # Zweck
//! Graph `G5a`: Ergebnisse sind bei Score-Gleichstand nach `EntityId` aufsteigend geordnet,
//! extreme Konfigurationswerte führen nicht zu einem Überlauf, ID 0 wird abgewiesen.

use super::super::*;
use crate::csr::types::CsrGraphConfig;
use contextra_ports::{AllSources, GraphIndex};
use contextra_types::{ContextraError, Edge, Entity, EntityId, PprConfig};

/// Stern mit gleichen Gewichten: alle Blätter haben denselben Score.
fn star_with_ties(leaves: u64) -> CsrGraph {
    let graph = CsrGraph::new();
    let hub = EntityId::new(1);
    // Absteigend einfügen, damit die Einfügereihenfolge nicht zufällig die Sollordnung ergibt.
    graph.add_entity(Entity::new(hub, "hub", "T")).expect("hub"); // expect
    for id in (2..2 + leaves).rev() {
        let leaf = EntityId::new(id);
        graph
            .add_entity(Entity::new(leaf, format!("n{id}"), "T"))
            .expect("leaf"); // expect
        graph
            .add_edge(Edge::new(hub, leaf, "r").with_weight(1.0))
            .expect("edge"); // expect
    }
    graph.compact();
    graph
}

fn assert_total_order(results: &[(EntityId, f32)]) {
    for pair in results.windows(2) {
        let (Some(a), Some(b)) = (pair.first(), pair.get(1)) else {
            continue;
        };
        let ordered = b.1.total_cmp(&a.1).then_with(|| a.0.cmp(&b.0));
        assert_eq!(
            ordered,
            std::cmp::Ordering::Less,
            "Ordnung verletzt: {a:?} vor {b:?}"
        );
    }
}

#[test]
fn traverse_ties_are_stable() {
    let graph = star_with_ties(32);
    let first = graph.traverse(EntityId::new(1), 1).expect("traverse"); // expect
    assert_eq!(first.len(), 32);
    assert_total_order(&first);
    for _ in 0..20 {
        assert_eq!(
            graph.traverse(EntityId::new(1), 1).expect("traverse"),
            first
        ); // expect
    }
}

#[test]
fn ppr_ties_are_ordered_by_entity_id() {
    let graph = star_with_ties(16);
    let ranks = graph
        .personalized_page_rank_at(&[EntityId::new(1)], &PprConfig::default(), &AllSources)
        .expect("ppr"); // expect
    assert_total_order(&ranks);
}

#[test]
fn huge_budget_config_no_panic() {
    let graph = CsrGraph::with_config(CsrGraphConfig {
        max_compaction_peak_memory_mb: Some(usize::MAX),
        ..CsrGraphConfig::default()
    });
    graph
        .add_edge(Edge::new(EntityId::new(1), EntityId::new(2), "r"))
        .expect("edge"); // expect
    graph.compact_within_budget();
    assert_eq!(graph.edge_count(), 1);
}

#[test]
fn reserved_entity_id_is_rejected() {
    let graph = CsrGraph::new();
    let zero = EntityId::new(0);
    let err = graph.add_entity(Entity::new(zero, "null", "T"));
    assert!(
        matches!(err, Err(ContextraError::InvalidInput(_))),
        "{err:?}"
    );
    for edge in [
        Edge::new(zero, EntityId::new(1), "r"),
        Edge::new(EntityId::new(1), zero, "r"),
    ] {
        let err = graph.add_edge(edge);
        assert!(
            matches!(err, Err(ContextraError::InvalidInput(_))),
            "{err:?}"
        );
    }
    assert_eq!(graph.entity_count(), 0);
    assert_eq!(graph.edge_count(), 0);
}
