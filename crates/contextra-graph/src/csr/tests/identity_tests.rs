//! Kantenidentität `(from, to, source)` und Persistenz-Roundtrip (`GX-12`, `I-GRA-8`).
//!
//! # Zweck
//! Graph `G5b`: Zwei Dokumente dürfen dieselbe Beziehung behaupten, beide Aussagen überleben
//! das Neuladen getrennt. Dieselbe Quelle ersetzt ihre eigene Kante.

use std::collections::BTreeSet;

use proptest::prelude::*;

use super::super::*;
use crate::test_doubles::{block_on, InMemoryStorageEngine};
use contextra_ports::StorageEngine;
use contextra_types::{ContextraError, DocId, Edge, Entity, EntityId, TxId};

/// Vergleichbare Darstellung einer Kante: `(from, to, source, Gewicht-Bits, Geschäftszeit)`.
type EdgeKey = (u64, u64, Option<DocId>, u32, Option<i64>, Option<i64>);

fn edge_set(graph: &CsrGraph) -> BTreeSet<EdgeKey> {
    let inner = graph.inner_read();
    let mut set = BTreeSet::new();
    for (idx, from) in inner.reverse_map.iter().enumerate() {
        for e in inner.node_edges(idx) {
            if let Some(to) = inner.reverse_map.get(e.target) {
                set.insert((
                    from.inner(),
                    to.inner(),
                    e.source_doc_id,
                    e.weight.to_bits(),
                    e.business_valid_from,
                    e.business_valid_to,
                ));
            }
        }
    }
    set
}

/// Schreibt `batch` über `apply_persisted` in eine eigene Transaktion und committet sie.
fn persist(graph: &CsrGraph, storage: &InMemoryStorageEngine, tx: u64, batch: GraphBatch) {
    block_on(async {
        let tx = TxId::new(tx);
        storage
            .commit_batch(graph, tx, batch)
            .await
            .expect("apply_persisted"); // expect
        storage.commit(tx).await.expect("commit"); // expect
    });
}

fn reload(storage: &InMemoryStorageEngine) -> CsrGraph {
    block_on(CsrGraph::load_from_storage(storage)).expect("reload") // expect
}

fn sourced(from: u64, to: u64, doc: Option<u64>, weight: f32) -> Edge {
    let mut edge = Edge::new(EntityId::new(from), EntityId::new(to), "r").with_weight(weight);
    edge.source_doc_id = doc.map(DocId::new);
    edge
}

#[test]
fn reload_keeps_parallel_edges_by_source() {
    let graph = CsrGraph::new();
    let storage = InMemoryStorageEngine::new();
    let mut batch = GraphBatch::new();
    batch
        .upsert_entity(Entity::new(EntityId::new(1), "a", "T"))
        .upsert_entity(Entity::new(EntityId::new(2), "b", "T"))
        .add_edge(sourced(1, 2, Some(10), 0.5))
        .add_edge(sourced(1, 2, Some(11), 0.7));
    persist(&graph, &storage, 1, batch);
    assert_eq!(graph.edge_count(), 2);

    let loaded = reload(&storage);
    assert_eq!(edge_set(&loaded), edge_set(&graph));

    // Löschen von Dokument 11 darf die Aussage von Dokument 10 nicht mitnehmen.
    let mut removal = GraphBatch::new();
    removal.remove_edge(EntityId::new(1), EntityId::new(2));
    persist(&graph, &storage, 2, removal);
    assert_eq!(edge_set(&reload(&storage)), edge_set(&graph));
}

#[test]
fn same_source_replaces_own_edge() {
    let graph = CsrGraph::new();
    graph.add_edge(sourced(1, 2, Some(10), 0.5)).expect("edge"); // expect
    graph.compact();
    graph.add_edge(sourced(1, 2, Some(10), 0.9)).expect("edge"); // expect
    graph.add_edge(sourced(1, 2, None, 0.3)).expect("edge"); // expect
    graph.add_edge(sourced(1, 2, None, 0.4)).expect("edge"); // expect
    let edges = edge_set(&graph);
    assert_eq!(edges.len(), 2, "{edges:?}");
    assert!(edges.contains(&(1, 2, Some(DocId::new(10)), 0.9f32.to_bits(), None, None)));
    assert!(edges.contains(&(1, 2, None, 0.4f32.to_bits(), None, None)));
}

#[test]
fn reserved_source_doc_id_is_rejected() {
    let graph = CsrGraph::new();
    let err = graph.add_edge(sourced(1, 2, Some(0), 1.0));
    assert!(
        matches!(err, Err(ContextraError::InvalidInput(_))),
        "{err:?}"
    );
}

#[test]
fn legacy_two_segment_key_is_corrupt() {
    let storage = InMemoryStorageEngine::new();
    let payload = crate::codec::encode_edge_payload(&PersistedEdgePayload {
        weight: 1.0,
        business_valid_from: None,
        business_valid_to: None,
        source_doc_id: None,
    });
    block_on(async {
        let tx = TxId::new(1);
        storage
            .put(tx, b"__graph:edge:1:2", &payload)
            .await
            .expect("put"); // expect
        storage.commit(tx).await.expect("commit"); // expect
    });
    let err = block_on(CsrGraph::load_from_storage(&storage)).err();
    assert!(
        matches!(err, Some(ContextraError::SegmentCorrupt(_))),
        "{err:?}"
    );
}

#[test]
fn key_source_must_match_payload() {
    let storage = InMemoryStorageEngine::new();
    let payload = crate::codec::encode_edge_payload(&PersistedEdgePayload {
        weight: 1.0,
        business_valid_from: None,
        business_valid_to: None,
        source_doc_id: Some(DocId::new(7)),
    });
    block_on(async {
        let tx = TxId::new(1);
        storage
            .put(tx, b"__graph:edge:1:2:8", &payload)
            .await
            .expect("put"); // expect
        storage.commit(tx).await.expect("commit"); // expect
    });
    let err = block_on(CsrGraph::load_from_storage(&storage)).err();
    assert!(
        matches!(err, Some(ContextraError::SegmentCorrupt(_))),
        "{err:?}"
    );
}

#[derive(Debug, Clone)]
enum Op {
    Add(u64, u64, Option<u64>, u8),
    RemoveEdge(u64, u64),
    RemoveEntity(u64),
}

fn op_strategy() -> impl Strategy<Value = Op> {
    let id = 1u64..6;
    prop_oneof![
        6 => (id.clone(), id.clone(), proptest::option::of(1u64..4), 0u8..4)
            .prop_map(|(f, t, d, w)| Op::Add(f, t, d, w)),
        2 => (id.clone(), id.clone()).prop_map(|(f, t)| Op::RemoveEdge(f, t)),
        1 => id.prop_map(Op::RemoveEntity),
    ]
}

proptest! {
    #![proptest_config(ProptestConfig::with_cases(64))]

    /// `I-GRA-8`: `load(persist(batches))` ist kantengleich mit dem RAM-Stand.
    #[test]
    fn reload_matches_ram(batches in proptest::collection::vec(
        proptest::collection::vec(op_strategy(), 1..8), 1..6))
    {
        let graph = CsrGraph::new();
        let storage = InMemoryStorageEngine::new();
        for (n, ops) in batches.into_iter().enumerate() {
            let mut batch = GraphBatch::new();
            for op in ops {
                match op {
                    Op::Add(f, t, d, w) => {
                        for id in [f, t] {
                            batch.upsert_entity(Entity::new(EntityId::new(id), "e", "T"));
                        }
                        batch.add_edge(sourced(f, t, d, f32::from(w) * 0.25));
                    }
                    Op::RemoveEdge(f, t) => {
                        batch.remove_edge(EntityId::new(f), EntityId::new(t));
                    }
                    Op::RemoveEntity(e) => {
                        batch.remove_entity(EntityId::new(e));
                    }
                }
            }
            persist(&graph, &storage, n as u64 + 1, batch);
            prop_assert_eq!(edge_set(&reload(&storage)), edge_set(&graph));
        }
    }
}

/// `GX-11`: `encode` ändert den Graphen nicht; sichtbar wird der Batch erst mit `apply` nach
/// dem Commit. Ein Commit ohne `apply` ist beim Neuladen trotzdem vollständig da.
#[test]
fn apply_after_commit_only() {
    let graph = CsrGraph::new();
    let storage = InMemoryStorageEngine::new();
    let mut batch = GraphBatch::new();
    batch
        .upsert_entity(Entity::new(EntityId::new(1), "a", "T"))
        .upsert_entity(Entity::new(EntityId::new(2), "b", "T"))
        .add_edge(sourced(1, 2, Some(7), 0.5));

    let ops = batch.encode(&graph).expect("encode"); // expect
    assert_eq!(ops.len(), 3);
    assert_eq!(graph.entity_count(), 0, "encode darf nichts anwenden");
    assert_eq!(graph.edge_count(), 0);

    block_on(async {
        let tx = TxId::new(1);
        for op in ops {
            match op {
                GraphKvOp::Put { key, value } => storage.put(tx, &key, &value).await,
                GraphKvOp::Delete { key } => storage.delete(tx, &key).await,
            }
            .expect("write"); // expect
        }
        storage.commit(tx).await.expect("commit"); // expect
    });
    assert_eq!(graph.edge_count(), 0, "Commit allein ändert den RAM nicht");
    assert_eq!(reload(&storage).edge_count(), 1);

    graph.apply(batch).expect("apply"); // expect
    assert_eq!(edge_set(&graph), edge_set(&reload(&storage)));
}

/// Ein ungültiger Batch liefert keine Schreiboperationen.
#[test]
fn encode_rejects_invalid_batch() {
    let graph = CsrGraph::new();
    let mut batch = GraphBatch::new();
    batch.add_edge(sourced(0, 1, None, 1.0));
    assert!(batch.encode(&graph).is_err());
}

/// `RemoveEntity` löscht die Entität und alle Kanten-Identitäten, auch frühere im Batch.
#[test]
fn encode_remove_entity_deletes_all_identities() {
    let graph = CsrGraph::new();
    let storage = InMemoryStorageEngine::new();
    let mut batch = GraphBatch::new();
    batch
        .upsert_entity(Entity::new(EntityId::new(1), "a", "T"))
        .upsert_entity(Entity::new(EntityId::new(2), "b", "T"))
        .upsert_entity(Entity::new(EntityId::new(3), "c", "T"))
        .add_edge(sourced(1, 2, Some(10), 0.5))
        .add_edge(sourced(3, 1, None, 0.5));
    persist(&graph, &storage, 1, batch);

    let mut removal = GraphBatch::new();
    removal
        .add_edge(sourced(2, 1, Some(11), 0.5))
        .remove_entity(EntityId::new(1));
    persist(&graph, &storage, 2, removal);

    let loaded = reload(&storage);
    assert_eq!(loaded.edge_count(), 0);
    assert!(!loaded.entity_exists(EntityId::new(1)));
    assert_eq!(edge_set(&loaded), edge_set(&graph));
}
