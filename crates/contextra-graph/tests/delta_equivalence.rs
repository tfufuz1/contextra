//! Delta-Puffer und Kompaktierung ändern keine Abfrageergebnisse.
//! Laufzeiten misst `benches/csr_traversal_bench.rs`.

use contextra_graph::csr::{CsrGraph, CsrGraphConfig};
use contextra_ports::GraphIndex;
use contextra_types::{Edge, Entity, EntityId, TxId};

const NODES: u64 = 200;

async fn chain_with_commits(rebuild_threshold: usize) -> CsrGraph {
    let graph = CsrGraph::with_config(CsrGraphConfig {
        rebuild_threshold,
        ..Default::default()
    });
    let setup = TxId::new(1);
    for i in 1..=NODES {
        graph
            .add_entity(setup, Entity::new(EntityId::new(i), "N", "Entity"))
            .await
            .unwrap();
    }
    for i in 1..NODES {
        let edge = Edge::new(EntityId::new(i), EntityId::new(i + 1), "link").with_weight(0.9);
        graph.add_edge(setup, edge).await.unwrap();
    }
    graph.commit(setup);
    graph.compact();

    for i in 1..=50 {
        let tx = TxId::new(100 + i);
        let edge = Edge::new(EntityId::new(i), EntityId::new(i + 100), "new").with_weight(0.8);
        graph.add_edge(tx, edge).await.unwrap();
        graph.commit(tx);
    }
    graph
}

async fn snapshot(graph: &CsrGraph) -> (usize, Vec<Vec<EntityId>>) {
    let mut adjacency = Vec::new();
    for i in 1..=NODES {
        let mut neighbors = graph.neighbors(EntityId::new(i));
        neighbors.sort_unstable();
        adjacency.push(neighbors);
    }
    (graph.stats().unwrap().num_edges, adjacency)
}

#[test]
fn delta_buffer_matches_full_rebuild_and_survives_compaction() {
    contextra_graph::test_doubles::block_on(
        delta_buffer_matches_full_rebuild_and_survives_compaction_body(),
    )
}

async fn delta_buffer_matches_full_rebuild_and_survives_compaction_body() {
    let delta = chain_with_commits(1_000_000).await;
    let rebuilt = chain_with_commits(0).await;

    let expected = snapshot(&rebuilt).await;
    assert_eq!(expected.0, (NODES - 1) as usize + 50);
    assert_eq!(snapshot(&delta).await, expected);

    delta.compact();
    assert_eq!(snapshot(&delta).await, expected);
}
