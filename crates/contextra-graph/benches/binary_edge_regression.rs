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
use contextra_types::{Entity, EntityId};
use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion, Throughput};
use std::sync::Arc;
use tokio::runtime::Runtime;

fn build_graph_with_binary_edges(rt: &Runtime, n_nodes: usize, n_edges: usize) -> Arc<CsrGraph> {
    let graph = Arc::new(CsrGraph::with_config(CsrGraphConfig {
        rebuild_threshold: 10_000_000,
        ..Default::default()
    }));

    rt.block_on(async {
        for i in 0..n_nodes {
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
            let src = (seed as usize) % n_nodes;
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            let dst = (seed as usize) % n_nodes;

            graph
                .insert_edge_direct(EntityId::new(src as u64), EntityId::new(dst as u64), 1.0)
                .await
                .unwrap();
        }
        graph.compact();
    });

    graph
}

fn bench_binary_edge_regression(c: &mut Criterion) {
    let rt = Runtime::new().unwrap();
    let mut group = c.benchmark_group("binary_edge_regression");
    group.sample_size(10);

    for (n_nodes, n_edges) in [
        (1_000, 3_000),
        (5_000, 15_000),
        (20_000, 60_000),
        (100_000, 300_000),
    ] {
        // 1. Insertion benchmarks
        group.throughput(Throughput::Elements(n_edges as u64));
        group.bench_with_input(
            BenchmarkId::new("binary_edge_insert", format!("n={n_nodes}_e={n_edges}")),
            &(n_nodes, n_edges),
            |b, &(n, e)| {
                b.iter_with_setup(
                    || {
                        let g = Arc::new(CsrGraph::with_config(CsrGraphConfig {
                            rebuild_threshold: 10_000_000,
                            ..Default::default()
                        }));
                        for i in 0..n {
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
                        rt.block_on(async {
                            let mut seed = 12345u64;
                            for _ in 0..e {
                                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                                let src = (seed as usize) % n;
                                seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
                                let dst = (seed as usize) % n;

                                black_box(
                                    g.insert_edge_direct(
                                        EntityId::new(src as u64),
                                        EntityId::new(dst as u64),
                                        1.0,
                                    )
                                    .await
                                    .unwrap(),
                                );
                            }
                        });
                    },
                );
            },
        );

        group.throughput(Throughput::Elements(1));
        // 2. Traversal/Lookup benchmarks
        let binary_graph = build_graph_with_binary_edges(&rt, n_nodes, n_edges);

        group.bench_with_input(
            BenchmarkId::new("binary_edge_lookup", format!("n={n_nodes}_e={n_edges}")),
            &n_nodes,
            |b, _| {
                b.to_async(&rt).iter(|| async {
                    black_box(
                        binary_graph
                            .neighbors(black_box(EntityId::new(0)))
                            .await
                            .expect("neighbors"),
                    )
                });
            },
        );
    }

    group.finish();
}

criterion_group!(benches, bench_binary_edge_regression);
criterion_main!(benches);
