// ANCHOR[contextra-graph:BENCHES-HYPEREDGE-INSERT-SCALING-001]
//! Skalierung der Hyperkanten-Einfügung (`N9-GRAPH-3`).
//!
//! # Zweck
//! Misst µs je Einfügung der **letzten 200** Kanten für (N, E) ∈ {(1k,1k), (1k,3k), (5k,3k),
//! (5k,15k)} bei einem gehaltenen veröffentlichten Snapshot. Binärkanten laufen im selben
//! Lauf mit derselben Methode, damit das 10-%-Gate auf demselben Host geprüft werden kann.
//!
//! Reine Messung ohne Criterion (`harness = false`): Median über `REPS` Wiederholungen,
//! Ausgabe als Tabelle plus Verhältnis `(5k,15k) / (1k,3k)` (Abnahme: ≤ 2,0).

// Benchmark: unwrap/cast erlaubt
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss,
    clippy::cast_precision_loss,
    clippy::print_stdout,
    // Messung braucht Wanduhr; kein Kernpfad (P28 gilt für Produktionscode).
    clippy::disallowed_methods
)]

use contextra_graph::csr::{CsrGraph, CsrGraphConfig, EdgeType};
use contextra_graph::hyperedge::{HyperEdge, HyperEdgeId, RoleBinding, RoleId};
use contextra_types::{Entity, EntityId};
use std::hint::black_box;
use std::time::Instant;

const TAIL: usize = 200;
const REPS: usize = 5;
const CASES: [(usize, usize); 4] = [
    (1_000, 1_000),
    (1_000, 3_000),
    (5_000, 3_000),
    (5_000, 15_000),
];

fn lcg(seed: &mut u64) -> u64 {
    *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
    *seed
}

fn new_graph(n: usize) -> CsrGraph {
    let graph = CsrGraph::with_config(CsrGraphConfig {
        rebuild_threshold: 10_000_000,
        ..Default::default()
    });
    for i in 0..n {
        graph
            .insert_entity_direct(Entity::new(
                EntityId::new(i as u64),
                format!("Node_{i}"),
                "TestEntity",
            ))
            .unwrap();
    }
    graph
}

fn hedge(hid: usize, n: usize, seed: &mut u64) -> HyperEdge {
    let e1 = (lcg(seed) as usize) % n;
    let e2 = (lcg(seed) as usize) % n;
    HyperEdge::new(
        HyperEdgeId::new(hid as u64 + 1),
        EdgeType::Default,
        vec![
            RoleBinding::new(RoleId::new(1), EntityId::new(e1 as u64)),
            RoleBinding::new(RoleId::new(2), EntityId::new(e2 as u64)),
        ],
        1.0,
    )
}

/// µs je Einfügung der letzten `TAIL` Hyperkanten, mit gehaltenem Snapshot.
fn hyperedge_tail_us(n: usize, e: usize) -> f64 {
    let graph = new_graph(n);
    let mut seed = 42u64;
    for hid in 0..e - TAIL {
        graph.insert_hyperedge_direct(hedge(hid, n, &mut seed));
    }
    let held = (*graph.inner_read()).clone();
    let start = Instant::now();
    for hid in e - TAIL..e {
        graph.insert_hyperedge_direct(black_box(hedge(hid, n, &mut seed)));
    }
    let us = start.elapsed().as_secs_f64() * 1e6 / TAIL as f64;
    black_box(&held);
    us
}

/// µs je Einfügung der letzten `TAIL` Binärkanten, mit gehaltenem Snapshot.
fn binary_tail_us(rt: &tokio::runtime::Runtime, n: usize, e: usize) -> f64 {
    let graph = std::sync::Arc::new(new_graph(n));
    let mut seed = 42u64;
    rt.block_on(async {
        for _ in 0..e - TAIL {
            let s = (lcg(&mut seed) as usize) % n;
            let d = (lcg(&mut seed) as usize) % n;
            graph
                .insert_edge_direct(EntityId::new(s as u64), EntityId::new(d as u64), 1.0)
                .await
                .unwrap();
        }
        let held = (*graph.inner_read()).clone();
        let start = Instant::now();
        for _ in 0..TAIL {
            let s = (lcg(&mut seed) as usize) % n;
            let d = (lcg(&mut seed) as usize) % n;
            graph
                .insert_edge_direct(EntityId::new(s as u64), EntityId::new(d as u64), 1.0)
                .await
                .unwrap();
        }
        let us = start.elapsed().as_secs_f64() * 1e6 / TAIL as f64;
        black_box(&held);
        us
    })
}

fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v.get(v.len() / 2).copied().unwrap_or(f64::NAN)
}

fn main() {
    let rt = tokio::runtime::Runtime::new().unwrap();
    println!("hyperedge_insert_scaling: µs je Einfügung (letzte {TAIL}), Median über {REPS}");
    println!("{:<14} {:>12} {:>12}", "(N,E)", "hyperedge", "binary");
    let mut hyper = Vec::new();
    let mut bin = Vec::new();
    for (n, e) in CASES {
        let h = median((0..REPS).map(|_| hyperedge_tail_us(n, e)).collect());
        let b = median((0..REPS).map(|_| binary_tail_us(&rt, n, e)).collect());
        println!("{:<14} {:>12.2} {:>12.2}", format!("({n},{e})"), h, b);
        hyper.push(h);
        bin.push(b);
    }
    let ratio =
        hyper.get(3).copied().unwrap_or(f64::NAN) / hyper.get(1).copied().unwrap_or(f64::NAN);
    println!("RATIO hyperedge (5k,15k)/(1k,3k) = {ratio:.2}  (Abnahme: <= 2.00)");
    let bratio = bin.get(3).copied().unwrap_or(f64::NAN) / bin.get(1).copied().unwrap_or(f64::NAN);
    println!("RATIO binary    (5k,15k)/(1k,3k) = {bratio:.2}");
}
