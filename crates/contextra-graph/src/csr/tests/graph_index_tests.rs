//! Tests für die `GraphIndex`-Port-Schnittstelle auf `CsrGraph`.
//!
//! # Zweck
//! Sichert die Einhaltung der Schnittstellenvereinbarungen gegen funktionale Regressionen ab.

use super::super::*;
use super::basic_tests::setup_test_graph;
use crate::csr::types::{CsrGraphConfig, PersistedEdgePayload, MAX_VISITED_NODES};
use contextra_ports::StorageEngine;
use contextra_types::{ContextraError, Edge, Entity, EntityId, TxId};
use std::sync::Arc;

// ANCHOR[contextra-graph:SRC-CSR-TESTS-GRAPH-INDEX-TESTS-001]
#[test]
#[allow(non_snake_case)]
fn test_with_config_and_storage_CASE_initialization() {
    crate::test_doubles::block_on(test_with_config_and_storage_CASE_initialization_body())
}

#[allow(non_snake_case)]
async fn test_with_config_and_storage_CASE_initialization_body() {
    use crate::test_doubles::InMemoryStorageEngine;

    let storage: Arc<dyn StorageEngine> = Arc::new(InMemoryStorageEngine::new());

    let config = CsrGraphConfig {
        rebuild_threshold: 50,
        ..Default::default()
    };
    let graph = CsrGraph::with_config_and_storage(config, storage.clone());
    assert!(graph.storage.is_some());
    assert_eq!(graph.config.rebuild_threshold, 50);
}

// ANCHOR[contextra-graph:SRC-CSR-TESTS-GRAPH-INDEX-TESTS-002]
#[test]
#[allow(non_snake_case)]
fn test_insert_entity_direct_and_edge_direct_CASE_and_boundaries() {
    crate::test_doubles::block_on(
        test_insert_entity_direct_and_edge_direct_CASE_and_boundaries_body(),
    )
}

#[allow(non_snake_case)]
async fn test_insert_entity_direct_and_edge_direct_CASE_and_boundaries_body() {
    let graph = Arc::new(CsrGraph::new());

    let id1 = EntityId::new(10);
    let id2 = EntityId::new(20);

    graph
        .insert_entity_direct(Entity::new(id1, "Direct1", "Type"))
        .unwrap(); // unwrap allowed
    graph
        .insert_entity_direct(Entity::new(id2, "Direct2", "Type"))
        .unwrap(); // unwrap allowed

    assert_eq!(graph.entity_count(), 2);
    assert!(graph.entity_exists(id1));
    assert!(graph.entity_exists(id2));
    assert!(!graph.entity_exists(EntityId::new(999)));

    graph
        .insert_edge_direct_with_validity(id1, id2, 1.5, Some(TxId::new(5)), Some(TxId::new(50)))
        .unwrap(); // unwrap allowed

    assert_eq!(graph.edge_count(), 1);
}

// ANCHOR[contextra-graph:SRC-CSR-TESTS-GRAPH-INDEX-TESTS-003]
#[test]
#[allow(non_snake_case)]
fn test_persist_entity_edge_delete_persistence_CASE_direct_calls() {
    crate::test_doubles::block_on(
        test_persist_entity_edge_delete_persistence_CASE_direct_calls_body(),
    )
}

#[allow(non_snake_case)]
async fn test_persist_entity_edge_delete_persistence_CASE_direct_calls_body() {
    use crate::test_doubles::InMemoryStorageEngine;

    let storage = InMemoryStorageEngine::new(); // unwrap allowed

    let graph = CsrGraph::new();
    let tx = TxId::new(10);
    let id1 = EntityId::new(1);
    let id2 = EntityId::new(2);
    let entity = Entity::new(id1, "P1", "Person");
    let payload = PersistedEdgePayload {
        weight: 0.9,
        business_valid_from: None,
        business_valid_to: None,
        source_doc_id: None,
    };

    // Persist entity & edge directly
    graph.persist_entity(&storage, tx, &entity).await.unwrap(); // unwrap allowed
    graph
        .persist_edge(&storage, tx, &id1, &id2, &payload)
        .await
        .unwrap(); // unwrap allowed
    storage.commit(tx).await.unwrap(); // unwrap allowed

    // Delete edge persistence
    let tx2 = TxId::new(11);
    graph
        .delete_edge_persistence(&storage, tx2, &id1, &id2)
        .await
        .unwrap(); // unwrap allowed
    storage.commit(tx2).await.unwrap(); // unwrap allowed
}

// ANCHOR[contextra-graph:SRC-CSR-TESTS-GRAPH-INDEX-TESTS-004]
#[test]
#[allow(non_snake_case)]
fn test_load_from_storage_CASE_legacy_f32_weight_is_incompatible() {
    crate::test_doubles::block_on(
        test_load_from_storage_CASE_legacy_f32_weight_is_incompatible_body(),
    )
}

#[allow(non_snake_case)]
async fn test_load_from_storage_CASE_legacy_f32_weight_is_incompatible_body() {
    use crate::test_doubles::InMemoryStorageEngine;

    // Altformat (bincode-`f32`, 4 Byte) wird nicht mehr gelesen (`D-33`, graph `G3`).
    let storage = InMemoryStorageEngine::new();
    let tx = TxId::new(1);
    storage
        .put(tx, b"__graph:edge:1:2", &0.75f32.to_le_bytes())
        .await
        .unwrap(); // unwrap allowed
    storage.commit(tx).await.unwrap(); // unwrap allowed

    let err = CsrGraph::load_from_storage(&storage).await.err();
    assert!(
        matches!(
            err,
            Some(contextra_types::ContextraError::UnsupportedStoreVersion { .. })
        ),
        "{err:?}"
    );
}

// ANCHOR[contextra-graph:SRC-CSR-TESTS-GRAPH-INDEX-TESTS-004b]
#[test]
#[allow(non_snake_case)]
fn test_load_from_storage_CASE_invalid_key_is_counted_not_skipped() {
    crate::test_doubles::block_on(
        test_load_from_storage_CASE_invalid_key_is_counted_not_skipped_body(),
    )
}

#[allow(non_snake_case)]
async fn test_load_from_storage_CASE_invalid_key_is_counted_not_skipped_body() {
    use crate::test_doubles::InMemoryStorageEngine;

    let storage = InMemoryStorageEngine::new();
    let tx = TxId::new(1);
    let payload = PersistedEdgePayload {
        weight: 1.0,
        business_valid_from: None,
        business_valid_to: None,
        source_doc_id: None,
    };
    let bytes = crate::codec::encode_edge_payload(&payload);
    storage.put(tx, b"__graph:edge:1:2", &bytes).await.unwrap(); // unwrap allowed
    storage
        .put(tx, b"__graph:edge:invalidkeywithoutcolon", &bytes)
        .await
        .unwrap(); // unwrap allowed
    storage.commit(tx).await.unwrap(); // unwrap allowed

    match CsrGraph::load_from_storage(&storage).await {
        Err(contextra_types::ContextraError::SegmentCorrupt(d)) => {
            assert!(d.reason.starts_with("1 defekte"), "{}", d.reason);
        }
        other => panic!("SegmentCorrupt erwartet, war {:?}", other.err()),
    }
}

// ANCHOR[contextra-graph:SRC-CSR-TESTS-GRAPH-INDEX-TESTS-005]
#[test]
fn test_traverse_max_hops_exceeded_emits_warning() {
    crate::test_doubles::block_on(test_traverse_max_hops_exceeded_emits_warning_body())
}

async fn test_traverse_max_hops_exceeded_emits_warning_body() {
    crate::test_log::start();

    let graph = setup_test_graph().await;

    let _ = graph.traverse(EntityId::new(1), 5).unwrap(); // unwrap

    let captured = crate::test_log::take();
    let warning_found = captured.iter().any(|msg| {
        msg.contains("exceeds internal cap MAX_TRAVERSAL_HOPS")
            && msg.contains("requested_max_hops=5")
    });

    assert!(
        warning_found,
        "Expected warning log when max_hops > MAX_TRAVERSAL_HOPS, got: {:?}",
        captured
    );
}

// ANCHOR[contextra-graph:SRC-CSR-TESTS-GRAPH-INDEX-TESTS-006]
#[test]
#[allow(non_snake_case)]
fn test_traverse_at_time_CASE_saturating_max_hops() {
    crate::test_doubles::block_on(test_traverse_at_time_CASE_saturating_max_hops_body())
}

#[allow(non_snake_case)]
async fn test_traverse_at_time_CASE_saturating_max_hops_body() {
    let graph = setup_test_graph().await;

    // Traverse with max_hops 100 (should saturate safely to MAX_TRAVERSAL_HOPS=3 without panic/OOM)
    let results = graph
        .traverse_bitemporal(EntityId::new(1), 100, TxId::new(100), None)
        .unwrap(); // unwrap allowed

    assert!(!results.is_empty());
    assert!(results.len() <= 4);
}

// ANCHOR[contextra-graph:SRC-CSR-TESTS-GRAPH-INDEX-TESTS-007]
#[test]
#[allow(non_snake_case)]
fn test_traverse_CASE_exceeds_max_hops_returns_invalid_input() {
    crate::test_doubles::block_on(test_traverse_CASE_exceeds_max_hops_returns_invalid_input_body())
}

#[allow(non_snake_case)]
async fn test_traverse_CASE_exceeds_max_hops_returns_invalid_input_body() {
    let graph = setup_test_graph().await;

    let err = graph.traverse(EntityId::new(1), 101).unwrap_err();
    assert!(matches!(err, ContextraError::InvalidInput(_)));

    let err_time = graph
        .traverse_bitemporal(EntityId::new(1), 101, TxId::new(100), None)
        .unwrap_err();
    assert!(matches!(err_time, ContextraError::InvalidInput(_)));
}

// ANCHOR[contextra-graph:SRC-CSR-TESTS-GRAPH-INDEX-TESTS-008]
#[test]
#[allow(non_snake_case)]
fn test_pagerank_CASE_empty_graph_and_isolated_node() {
    crate::test_doubles::block_on(test_pagerank_CASE_empty_graph_and_isolated_node_body())
}

#[allow(non_snake_case)]
async fn test_pagerank_CASE_empty_graph_and_isolated_node_body() {
    let empty_graph = CsrGraph::new();
    let ranks_empty = empty_graph.pagerank(0.85, 100, 1e-6);
    assert!(ranks_empty.is_empty());

    let iso_graph = CsrGraph::new();
    iso_graph
        .insert_entity_direct(Entity::new(EntityId::new(1), "Iso", "Type"))
        .unwrap(); // unwrap allowed

    let ranks_iso = iso_graph.pagerank(0.85, 100, 1e-6);
    assert_eq!(ranks_iso.len(), 1);
    let rank = ranks_iso[&EntityId::new(1)];
    assert!((rank - 1.0).abs() < 1e-4);
}

// ANCHOR[contextra-graph:SRC-CSR-TESTS-GRAPH-INDEX-TESTS-009]
#[test]
#[allow(non_snake_case)]
fn test_serialization_roundtrip_CASE_persisted_edge_payload() {
    let payload = PersistedEdgePayload {
        weight: 0.825,
        business_valid_from: Some(1000),
        business_valid_to: Some(2000),
        source_doc_id: None,
    };

    let serialized = crate::codec::encode_edge_payload(&payload);
    let deserialized = crate::codec::decode_edge_payload(&serialized).unwrap(); // unwrap allowed

    assert_eq!(payload, deserialized);
}

proptest::proptest! {
// ANCHOR[contextra-graph:SRC-CSR-TESTS-GRAPH-INDEX-TESTS-010]
    #[test]
    fn test_prop_csr_offset_array_structural_consistency(
        node_count in 1..=30usize,
        edge_pairs in proptest::collection::vec((0..30usize, 0..30usize, 0.1f32..2.0f32), 1..100)
    ) {
        let res: std::result::Result<(), proptest::test_runner::TestCaseError> = crate::test_doubles::block_on(async {
            let graph = Arc::new(CsrGraph::new());
            for i in 0..node_count {
                graph.insert_entity_direct(Entity::new(EntityId::new(i as u64 + 1), format!("N{i}"), "Type")).unwrap(); // unwrap
            }

            for (src, dst, w) in edge_pairs {
                let src_id = EntityId::new((src % node_count) as u64 + 1);
                let dst_id = EntityId::new((dst % node_count) as u64 + 1);
                graph.insert_edge_direct(src_id, dst_id, w).unwrap(); // unwrap
            }

            graph.compact();

            let inner = graph.inner_read();

            // Invariant 1: offsets length must equal reverse_map length + 1 after compaction
            proptest::prop_assert_eq!(inner.offsets.len(), inner.reverse_map.len() + 1);

            // Invariant 2: offsets must be monotonically non-decreasing
            for window in inner.offsets.windows(2) {
                proptest::prop_assert!(window[0] <= window[1]);
            }

            // Invariant 3: final offset must match targets length
            proptest::prop_assert_eq!(*inner.offsets.last().unwrap(), inner.targets.len()); // unwrap

            // Invariant 4: parallel arrays (targets, weights, tx_valid_froms, tx_valid_tos, business_valid_froms, business_valid_tos, source_doc_ids) must have equal lengths
            proptest::prop_assert_eq!(inner.targets.len(), inner.weights.len());
            proptest::prop_assert_eq!(inner.targets.len(), inner.tx_valid_froms.len());
            proptest::prop_assert_eq!(inner.targets.len(), inner.tx_valid_tos.len());
            proptest::prop_assert_eq!(inner.targets.len(), inner.business_valid_froms.len());
            proptest::prop_assert_eq!(inner.targets.len(), inner.business_valid_tos.len());
            proptest::prop_assert_eq!(inner.targets.len(), inner.source_doc_ids.len());
            Ok(())
        });
        res?;
    }
}

// ANCHOR[contextra-graph:SRC-CSR-TESTS-GRAPH-INDEX-TESTS-011]
#[test]
fn test_bitemporal_independent_axis_evaluation() {
    crate::test_doubles::block_on(test_bitemporal_independent_axis_evaluation_body())
}

async fn test_bitemporal_independent_axis_evaluation_body() {
    let graph = CsrGraph::new();
    let tx1 = TxId::new(1);
    let id1 = EntityId::new(1);
    let id2 = EntityId::new(2);

    graph
        .add_entity(tx1, Entity::new(id1, "ContractNode1", "Company"))
        .await
        .unwrap(); // unwrap
    graph
        .add_entity(tx1, Entity::new(id2, "ContractNode2", "Vendor"))
        .await
        .unwrap(); // unwrap

    let bitemporal_edge = Edge::new(id1, id2, "contract_valid")
        .with_tx_validity(Some(TxId::new(10)), Some(TxId::new(100)))
        .with_business_validity(Some(1000), Some(2000));

    graph.add_edge(tx1, bitemporal_edge).await.unwrap(); // unwrap
    graph.commit(tx1); // unwrap

    async fn verify_bitemporal_assertions(g: &CsrGraph, id1: EntityId, id2: EntityId, label: &str) {
        // Case 1: System valid (tx=50), Business invalid (500 < 1000) -> NOT visible
        let res1 = g
            .traverse_bitemporal(id1, 1, TxId::new(50), Some(500))
            .unwrap(); // unwrap
        assert!(
            res1.is_empty(),
            "[{label}] Edge must NOT be visible before business validity start (500 < 1000)"
        );

        // Case 2: System valid (tx=50), Business valid (1000 <= 1500 < 2000) -> VISIBLE
        let res2 = g
            .traverse_bitemporal(id1, 1, TxId::new(50), Some(1500))
            .unwrap(); // unwrap
        assert_eq!(
            res2.len(),
            1,
            "[{label}] Edge MUST be visible when both system and business axes match"
        );
        assert_eq!(res2[0].0, id2);

        // Case 3: System valid (tx=50), Business expired (2500 >= 2000) -> NOT visible
        let res3 = g
            .traverse_bitemporal(id1, 1, TxId::new(50), Some(2500))
            .unwrap(); // unwrap
        assert!(
            res3.is_empty(),
            "[{label}] Edge must NOT be visible after business validity end (2500 >= 2000)"
        );

        // Case 4: Business valid (1500), System before valid (5 < 10) -> NOT visible
        let res4 = g
            .traverse_bitemporal(id1, 1, TxId::new(5), Some(1500))
            .unwrap(); // unwrap
        assert!(
            res4.is_empty(),
            "[{label}] Edge must NOT be visible before system validity start (5 < 10)"
        );

        // Case 5: Business valid (1500), System expired (150 >= 100) -> NOT visible
        let res5 = g
            .traverse_bitemporal(id1, 1, TxId::new(150), Some(1500))
            .unwrap(); // unwrap
        assert!(
            res5.is_empty(),
            "[{label}] Edge must NOT be visible after system validity end (150 >= 100)"
        );

        // Case 6: System valid (tx=50), Business filter omitted (None) -> VISIBLE
        let res6 = g.traverse_bitemporal(id1, 1, TxId::new(50), None).unwrap(); // unwrap
        assert_eq!(
            res6.len(),
            1,
            "[{label}] Edge MUST be visible when business filter is None"
        );
    }

    // 1. Verify uncompacted delta buffer path
    verify_bitemporal_assertions(&graph, id1, id2, "delta_buffer").await;

    // 2. Compact graph and verify CSR array path
    graph.compact();
    verify_bitemporal_assertions(&graph, id1, id2, "compacted_csr").await;
}

// ANCHOR[contextra-graph:SRC-CSR-TESTS-GRAPH-INDEX-TESTS-012]
#[test]
fn test_bitemporal_regression_pure_tx_time_unchanged() {
    crate::test_doubles::block_on(test_bitemporal_regression_pure_tx_time_unchanged_body())
}

async fn test_bitemporal_regression_pure_tx_time_unchanged_body() {
    let graph = CsrGraph::new();
    let tx = TxId::new(1);
    let id1 = EntityId::new(1);
    let id2 = EntityId::new(2);

    graph
        .add_entity(tx, Entity::new(id1, "N1", "T"))
        .await
        .unwrap(); // unwrap
    graph
        .add_entity(tx, Entity::new(id2, "N2", "T"))
        .await
        .unwrap(); // unwrap

    // Pure transaction-time edge (no business time set)
    let pure_tx_edge = Edge::new(id1, id2, "pure_tx_rel")
        .with_tx_validity(Some(TxId::new(10)), Some(TxId::new(100)));

    graph.add_edge(tx, pure_tx_edge).await.unwrap(); // unwrap
    graph.commit(tx); // unwrap

    // Before tx_valid_from (9 < 10) -> NOT visible regardless of business_as_of
    assert!(graph
        .traverse_bitemporal(id1, 1, TxId::new(9), Some(999999))
        .unwrap()
        .is_empty());

    // At tx_valid_from (10) -> VISIBLE regardless of business_as_of
    let res_tx = graph
        .traverse_bitemporal(id1, 1, TxId::new(10), Some(999999))
        .unwrap();
    assert_eq!(res_tx.len(), 1);

    // Standard traverse_at_time call
    let res_time = graph
        .traverse_bitemporal(id1, 1, TxId::new(50), None)
        .unwrap();
    assert_eq!(res_time.len(), 1);

    // Compact and re-verify
    graph.compact();
    assert_eq!(
        graph
            .traverse_bitemporal(id1, 1, TxId::new(50), Some(12345))
            .unwrap()
            .len(),
        1
    );
}

// ANCHOR[contextra-graph:SRC-CSR-TESTS-GRAPH-INDEX-TESTS-013]
#[test]
fn test_hub_node_bfs_capped_at_max_visited_nodes() -> contextra_types::Result<()> {
    crate::test_doubles::block_on(test_hub_node_bfs_capped_at_max_visited_nodes_body())
}

async fn test_hub_node_bfs_capped_at_max_visited_nodes_body() -> contextra_types::Result<()> {
    // Hohe rebuild_threshold: genau eine Kompaktierung nach dem Aufbau.
    let graph = CsrGraph::with_config(CsrGraphConfig {
        rebuild_threshold: 2_000_000,
        ..Default::default()
    });
    let start = EntityId::new(1);
    let hub = EntityId::new(2);
    let tx = TxId::new(1);

    graph.insert_entity_direct(Entity::new(start, "StartNode", "Type"))?;
    graph.insert_entity_direct(Entity::new(hub, "HubNode", "Supernode"))?;
    graph.add_edge(tx, Edge::new(start, hub, "to_hub")).await?;

    // Mehr Blätter als der Besuchsdeckel zulässt. Ein Commit für alle Kanten, weil
    // Einzelpublikation am Hub je Kante die gesamte Adjazenzliste kopiert (O(deg²)).
    for i in 0..(MAX_VISITED_NODES + 500) {
        let leaf = EntityId::new(3 + i as u64);
        graph.insert_entity_direct(Entity::new(leaf, "Leaf", "Type"))?;
        graph
            .add_edge(tx, Edge::new(hub, leaf, "to_leaf").with_weight(0.9))
            .await?;
    }
    graph.commit(tx);
    graph.compact();

    let results = graph.traverse(start, 2)?;

    // Besuchsdeckel schließt den Startknoten ein, die Ergebnisliste nicht.
    assert_eq!(results.len(), MAX_VISITED_NODES - 1);
    Ok(())
}

// ANCHOR[contextra-graph:SRC-CSR-TESTS-GRAPH-INDEX-TESTS-016]
#[test]
fn test_csr_is_entity_deleted_returns_false_for_live_entity() {
    crate::test_doubles::block_on(test_csr_is_entity_deleted_returns_false_for_live_entity_body())
}

async fn test_csr_is_entity_deleted_returns_false_for_live_entity_body() {
    use crate::test_doubles::InMemoryStorageEngine;

    let storage = Arc::new(InMemoryStorageEngine::new());
    let graph = CsrGraph::with_storage(storage.clone());
    let entity_live = EntityId::new(10);
    let entity_deleted = EntityId::new(20);

    // Nie angelegt -> nicht gelöscht
    assert!(!graph.is_entity_deleted(entity_live));

    // entity_live und entity_deleted anlegen, entity_deleted wieder entfernen
    let tx = TxId::new(1);
    for id in [entity_live, entity_deleted] {
        graph
            .add_entity(tx, Entity::new(id, "E", "Type"))
            .await
            .unwrap();
    }
    graph.commit(tx);
    graph
        .remove_entity(TxId::new(2), entity_deleted)
        .await
        .unwrap();

    // Angelegt und entfernt -> gelöscht
    assert!(graph.is_entity_deleted(entity_deleted));
    // Live entity still returns false
    assert!(!graph.is_entity_deleted(entity_live));
}
