// ANCHOR[contextra-graph:BENCHES-BINARY-EDGE-REGRESSION-001]
//! Benchmark zur Performancemessung binärer Kanten (Einfügen, Nachbar-Lookup).
//!
//! # Zweck
//! Misst Latenzen und Durchsatz bei Graph-Mutationen mit binären Adjazenzkanten.
//! und Standard-Adjazenzkanten. Reine Messung: es gibt keine Baseline und kein Gate,
//! Regressionen müssen über den Criterion-Vergleich (`--baseline`) bewertet werden.

// Benchmark: unwrap/cast erlaubt
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::unit_arg
)]

use contextra_graph::csr::{CsrGraph, CsrGraphConfig};
use contextra_graph::test_doubles::block_on;
use contextra_graph::GraphBatch;
use contextra_types::{Edge, Entity, EntityId};
use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use std::sync::Arc;

fn build_graph_with_binary_edges(n_nodes: usize, n_edges: usize) -> Arc<CsrGraph> {
    let graph = Arc::new(CsrGraph::with_config(CsrGraphConfig {
        rebuild_threshold: 10_000_000,
        ..Default::default()
    }));

    block_on(async {
        for i in 1..=n_nodes {
            graph
                .insert_entity_direct(Entity::new(
                    EntityId::new(i as u64),
                    format!("Node_{i}"),
                    "TestEntity",
                ))
                .unwrap();
        }

        let mut seed = 42u64;
        for _ in 0..n_edges {
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let src = (seed as usize) % n_nodes + 1;
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let dst = (seed as usize) % n_nodes + 1;

            graph
                .insert_edge_direct(EntityId::new(src as u64), EntityId::new(dst as u64), 1.0)
                .unwrap();
        }
        graph.compact();
    });

    graph
}

fn bench_binary_edge_regression(c: &mut Criterion) {
    let mut group = c.benchmark_group("binary_edge_regression");
    group.sample_size(10);

    for (n_nodes, n_edges) in [
        (1_000, 3_000),
        (5_000, 15_000),
        (20_000, 60_000),
        (100_000, 300_000),
    ] {
        // 1. Einfügen mit Default-Schwelle und gehaltenem Leser (`G6`, `D-45`): einzeln
        //    (ein `apply` je Kante) und gebündelt (ein `apply` je 1 000 Kanten).
        group.throughput(Throughput::Elements(n_edges as u64));
        for (name, chunk) in [
            ("binary_edge_insert", 1),
            ("binary_edge_insert_batch1000", 1_000),
        ] {
            group.bench_with_input(
                BenchmarkId::new(name, format!("n={n_nodes}_e={n_edges}")),
                &(n_nodes, n_edges),
                |b, &(n, e)| {
                    b.iter_with_setup(
                        || {
                            let g = CsrGraph::new();
                            for i in 1..=n {
                                g.insert_entity_direct(Entity::new(
                                    EntityId::new(i as u64),
                                    format!("Node_{i}"),
                                    "TestEntity",
                                ))
                                .unwrap();
                            }
                            g
                        },
                        |g| {
                            let _reader = g.inner_read();
                            let mut seed = 12345u64;
                            let mut batch = GraphBatch::new();
                            for k in 0..e {
                                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                                let src = (seed >> 33) as usize % n + 1;
                                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                                let dst = (seed >> 33) as usize % n + 1;
                                batch.add_edge(
                                    Edge::new(
                                        EntityId::new(src as u64),
                                        EntityId::new(dst as u64),
                                        "",
                                    )
                                    .with_weight(1.0),
                                );
                                if (k + 1) % chunk == 0 {
                                    g.apply(std::mem::take(&mut batch)).unwrap();
                                }
                            }
                            g.apply(batch).unwrap();
                            black_box(g)
                        },
                    );
                },
            );
        }

        group.throughput(Throughput::Elements(1));
        // 2. Traversal/Lookup benchmarks
        let binary_graph = build_graph_with_binary_edges(n_nodes, n_edges);

        group.bench_with_input(
            BenchmarkId::new("binary_edge_lookup", format!("n={n_nodes}_e={n_edges}")),
            &n_nodes,
            |b, _| {
                b.iter(|| black_box(binary_graph.neighbors(black_box(EntityId::new(1)))));
            },
        );
    }

    group.finish();
}

criterion_group!(benches, bench_binary_edge_regression);
criterion_main!(benches);
