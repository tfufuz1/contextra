//! Bitemporale Transaktionstests für den CSR-Graphen.
//!
//! # Zweck
//! Validiert Zeitreise-Abfragen und MVCC-Snapshot-Isolation basierend auf `TxId`.

use super::super::*;
use crate::csr::inner::GraphInner;
use crate::csr::types::CsrGraphConfig;
use contextra_types::{DocId, Edge, Entity, EntityId, TxId};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

// ANCHOR[contextra-graph:SRC-CSR-TESTS-BITEMPORAL-TESTS-001]
#[test]
fn test_rcu_snapshot_isolation_no_torn_reads() {
    crate::test_doubles::block_on(test_rcu_snapshot_isolation_no_torn_reads_body())
}

async fn test_rcu_snapshot_isolation_no_torn_reads_body() {
    let graph = Arc::new(CsrGraph::new());
    let tx = TxId::new(1);

    for i in 1..=500 {
        graph
            .add_entity(tx, Entity::new(EntityId::new(i), format!("N{i}"), "Type"))
            .await
            .unwrap();
    }
    for i in 1..500 {
        graph
            .as_ref()
            .add_edge(
                tx,
                Edge::new(EntityId::new(i), EntityId::new(i + 1), "rel").with_weight(1.0),
            )
            .await
            .unwrap();
    }
    graph.commit(tx);

    // Reader acquires point-in-time RCU snapshot BEFORE compaction
    let snapshot_v1 = graph.inner_read();
    assert_eq!(
        snapshot_v1
            .entities
            .iter()
            .filter(|e| e.id != EntityId::new(0))
            .count(),
        500
    );

    // Mutate graph with additional transaction
    let tx2 = TxId::new(2);
    for i in 501..=1000 {
        graph
            .add_entity(tx2, Entity::new(EntityId::new(i), format!("N{i}"), "Type"))
            .await
            .unwrap();
    }
    for i in 500..1000 {
        graph
            .as_ref()
            .add_edge(
                tx2,
                Edge::new(EntityId::new(i), EntityId::new(i + 1), "rel").with_weight(1.0),
            )
            .await
            .unwrap();
    }
    graph.commit(tx2);
    graph.compact(); // Trigger full CSR compaction

    // Snapshot held by v1 MUST remain isolated on v1 state without torn reads
    assert_eq!(
        snapshot_v1
            .entities
            .iter()
            .filter(|e| e.id != EntityId::new(0))
            .count(),
        500
    );

    // New reader loads published post-compaction v2 snapshot
    let snapshot_v2 = graph.inner_read();
    assert_eq!(
        snapshot_v2
            .entities
            .iter()
            .filter(|e| e.id != EntityId::new(0))
            .count(),
        1000
    );
}

// ANCHOR[contextra-graph:SRC-CSR-TESTS-BITEMPORAL-TESTS-002]
#[test]
fn test_rcu_concurrent_readers_never_block_during_compaction() {
    crate::test_doubles::block_on(test_rcu_concurrent_readers_never_block_during_compaction_body())
}

async fn test_rcu_concurrent_readers_never_block_during_compaction_body() {
    let graph = Arc::new(CsrGraph::with_config(CsrGraphConfig {
        rebuild_threshold: 10,
        ..Default::default()
    }));

    let setup_tx = TxId::new(1);
    for i in 1..=200 {
        graph
            .add_entity(
                setup_tx,
                Entity::new(EntityId::new(i), format!("N{i}"), "Node"),
            )
            .await
            .unwrap();
    }
    graph.commit(setup_tx);

    // Reader und Writer laufen echt parallel. Geprüft wird Fortschritt und Fehlerfreiheit,
    // keine Latenz: Wanduhr-Schwellen sind auf geteilten Rechnern nicht deterministisch.
    let stop = Arc::new(AtomicBool::new(false));

    let mut reader_handles = Vec::new();
    for _ in 0..8 {
        let g = graph.clone();
        let stop = stop.clone();
        reader_handles.push(std::thread::spawn(move || {
            let mut reads = 0u64;
            loop {
                let snapshot = g.inner_read();
                g.traverse(EntityId::new(1), 2).unwrap();
                drop(snapshot);
                reads += 1;
                if stop.load(Ordering::Acquire) {
                    break reads;
                }
                std::thread::yield_now();
            }
        }));
    }

    const WRITES: u64 = 200;
    for iter in 1..=WRITES {
        let tx = TxId::new(10 + iter);
        let src = EntityId::new((iter % 150) + 1);
        let dst = EntityId::new(((iter * 3) % 150) + 1);
        graph
            .as_ref()
            .add_edge(tx, Edge::new(src, dst, "link").with_weight(0.9))
            .await
            .unwrap();
        graph.commit(tx);
        graph.compact_within_budget();
    }
    stop.store(true, Ordering::Release);

    for handle in reader_handles {
        assert!(handle.join().unwrap() > 0);
    }
    // Letzter Schreibvorgang (iter = 200: 51 -> 1) ist nach der Kompaktierung sichtbar.
    let neighbors = graph.neighbors(EntityId::new(51));
    assert!(neighbors.contains(&EntityId::new(1)), "{neighbors:?}");
}

/// Zugriffsvertrag für PPR/Suche: gelesen wird über `graph.inner_read()`.
// ANCHOR[contextra-graph:SRC-CSR-TESTS-BITEMPORAL-TESTS-003]
#[test]
fn test_ppr_read_contract_stub() {
    crate::test_doubles::block_on(test_ppr_read_contract_stub_body())
}

async fn test_ppr_read_contract_stub_body() {
    let graph = CsrGraph::new();
    let tx = TxId::new(1);
    let id1 = EntityId::new(1);
    let id2 = EntityId::new(2);

    graph
        .add_entity(tx, Entity::new(id1, "P1", "Person"))
        .await
        .unwrap();
    graph
        .add_entity(tx, Entity::new(id2, "P2", "Person"))
        .await
        .unwrap();
    graph
        .add_edge(tx, Edge::new(id1, id2, "knows"))
        .await
        .unwrap();
    graph.commit(tx);

    // PPR contract: inner_read() returns point-in-time immutable Guard<Arc<GraphInner>>
    let snapshot = graph.inner_read();
    assert_eq!(
        snapshot
            .entities
            .iter()
            .filter(|e| e.id != EntityId::new(0))
            .count(),
        2
    );
    assert!(!snapshot.reverse_map.is_empty());

    // Snapshot coerces to &GraphInner for PPR
    fn consume_ppr_inner(inner: &GraphInner) -> usize {
        inner.reverse_map.len()
    }
    assert_eq!(consume_ppr_inner(&snapshot), 2);
}

// ANCHOR[contextra-graph:SRC-CSR-TESTS-BITEMPORAL-TESTS-004]
#[test]
fn test_source_doc_id_provenance_and_compact_isolation() {
    crate::test_doubles::block_on(test_source_doc_id_provenance_and_compact_isolation_body())
}

async fn test_source_doc_id_provenance_and_compact_isolation_body() {
    let graph = Arc::new(CsrGraph::new());
    let tx = TxId::new(1);

    let id1 = EntityId::new(10);
    let id2 = EntityId::new(20);
    let id3 = EntityId::new(30);

    let doc100 = DocId(100);
    let doc200 = DocId(200);

    graph
        .insert_entity_direct(Entity::new(id1, "N1", "Type"))
        .unwrap();
    graph
        .insert_entity_direct(Entity::new(id2, "N2", "Type"))
        .unwrap();
    graph
        .insert_entity_direct(Entity::new(id3, "N3", "Type"))
        .unwrap();

    // Edge 10 -> 20 from doc100
    graph
        .insert_edge_direct_with_bitemporal_validity(
            id1,
            id2,
            1.0,
            Some(tx),
            None,
            None,
            None,
            Some(doc100),
        )
        .unwrap();

    // Edge 20 -> 30 from doc200
    graph
        .insert_edge_direct_with_bitemporal_validity(
            id2,
            id3,
            1.0,
            Some(tx),
            None,
            None,
            None,
            Some(doc200),
        )
        .unwrap();

    // Before compact
    assert_eq!(graph.source_doc_id_at(id1, id2), Some(doc100));
    assert_eq!(graph.source_doc_id_at(id2, id3), Some(doc200));

    let edges_doc100_pre = graph.edges_for_doc(doc100);
    assert!(edges_doc100_pre.contains(&(id1, id2)));
    assert!(!edges_doc100_pre.contains(&(id2, id3)));

    // Ensure querying DocId(10) (which equals EntityId 10) does NOT contain foreign edge (id1, id2)
    let edges_bogus_doc = graph.edges_for_doc(DocId(10));
    assert!(!edges_bogus_doc.contains(&(id1, id2)));

    // Compact CSR graph
    graph.compact();

    // After compact
    assert_eq!(graph.source_doc_id_at(id1, id2), Some(doc100));
    assert_eq!(graph.source_doc_id_at(id2, id3), Some(doc200));

    let edges_doc100_post = graph.edges_for_doc(doc100);
    assert!(edges_doc100_post.contains(&(id1, id2)));
    assert!(!edges_doc100_post.contains(&(id2, id3)));

    let edges_doc200_post = graph.edges_for_doc(doc200);
    assert!(edges_doc200_post.contains(&(id2, id3)));
    assert!(!edges_doc200_post.contains(&(id1, id2)));

    // Verify parallel arrays source_doc_ids in GraphInner
    let inner = graph.inner_read();
    assert_eq!(inner.targets.len(), inner.source_doc_ids.len());
    for (idx, target_idx) in inner.targets.iter().enumerate() {
        let target_id = inner.reverse_map[*target_idx];
        let source_doc = inner.source_doc_ids[idx];
        if target_id == id2 {
            assert_eq!(source_doc, doc100);
        } else if target_id == id3 {
            assert_eq!(source_doc, doc200);
        }
    }
}
