#![cfg(not(loom))]
#![allow(unsafe_code)]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
//! Allokationstest der Hyperkanten-Einfügung (`N9-GRAPH-3`).
//!
//! Bytes je Einfügung bei E=15k dürfen höchstens das Doppelte der Bytes bei E=3k und höchstens
//! 64 KiB betragen, mit gehaltenem veröffentlichtem Snapshot. Vor der Änderung kopierte jede
//! Einfügung die vollständigen Maps (E=15k: ≈ 1,9 MB).
//!
//! Läuft als eigenes Test-Binary und muss der einzige Test bleiben: die Zähler sind prozessweit.

use contextra_graph::csr::{CsrGraph, EdgeType};
use contextra_graph::hyperedge::{HyperEdge, HyperEdgeId, RoleBinding, RoleId};
use contextra_types::{DocId, EntityId};
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicU64, Ordering};

struct CountingAllocator;

static ALLOC_BYTES: AtomicU64 = AtomicU64::new(0);

// SAFETY: `CountingAllocator` delegiert unverändert an `std::alloc::System`.
// 1. Thread-Sicherheit: nur relaxierte Atomics als Zähler.
// 2. Speichersicherheit: Zeiger und Layouts werden unverändert weitergereicht.
// 3. Vertrag: `alloc`/`dealloc` erfüllen die `GlobalAlloc`-Layout-Invarianten des Aufrufers.
unsafe impl GlobalAlloc for CountingAllocator {
    // SAFETY: Layout-Invarianten garantiert der Aufrufer von `GlobalAlloc::alloc`.
    unsafe fn alloc(&self, layout: Layout) -> *mut u8 {
        ALLOC_BYTES.fetch_add(layout.size() as u64, Ordering::Relaxed);
        // SAFETY: `layout` ist vom Aufrufer gültig, direkte Weiterleitung an `System`.
        unsafe { System.alloc(layout) }
    }

    // SAFETY: `ptr` stammt aus `alloc` mit demselben `layout` (Vertrag des Aufrufers).
    unsafe fn dealloc(&self, ptr: *mut u8, layout: Layout) {
        // SAFETY: Direkte Weiterleitung von `ptr` und `layout` an `System`.
        unsafe { System.dealloc(ptr, layout) };
    }
}

#[global_allocator]
static A: CountingAllocator = CountingAllocator;

const TAIL: usize = 200;

fn hedge(id: usize) -> HyperEdge {
    let a = (id * 7 + 1) % 5_000;
    let b = (id * 13 + 2) % 5_000;
    HyperEdge::new(
        HyperEdgeId::new(id as u64 + 1),
        EdgeType::Default,
        vec![
            RoleBinding::new(RoleId::new(1), EntityId::new(a as u64)),
            RoleBinding::new(RoleId::new(2), EntityId::new(b as u64)),
        ],
        1.0,
    )
    .with_source_doc_id(Some(DocId::new((id % 1_000) as u64 + 1)))
}

/// Bytes je Einfügung der letzten `TAIL` Kanten bei `e` Kanten, mit gehaltenem Snapshot.
fn bytes_per_insert(e: usize) -> f64 {
    let graph = CsrGraph::new();
    for id in 0..e - TAIL {
        graph.insert_hyperedge_direct(hedge(id));
    }
    let held = (*graph.inner_read()).clone();
    let edges: Vec<HyperEdge> = (e - TAIL..e).map(hedge).collect();
    let before = ALLOC_BYTES.load(Ordering::Relaxed);
    for edge in edges {
        graph.insert_hyperedge_direct(edge);
    }
    let after = ALLOC_BYTES.load(Ordering::Relaxed);
    drop(held);
    (after - before) as f64 / TAIL as f64
}

// ANCHOR[contextra-graph:TESTS-HYPEREDGE-COW-ALLOC-001]
#[test]
fn hyperedge_insert_bytes_do_not_scale_with_edge_count() {
    let small = bytes_per_insert(3_000);
    let large = bytes_per_insert(15_000);
    println!("bytes/insert: E=3k {small:.0}, E=15k {large:.0}");
    // Absolutes Budget zusätzlich zum Verhältnis: das Verhältnis allein ist wegen der
    // Zweierpotenz-Kapazitäten von Hash-Tabellen unscharf (alter Stand: Faktor 2,03).
    assert!(
        large <= 65_536.0,
        "Bytes je Einfügung bei E=15k: {large:.0} (Budget 65536, O(Delta) statt O(E))"
    );
    assert!(
        large <= 2.0 * small,
        "Bytes je Einfügung: E=3k {small:.0}, E=15k {large:.0} (Faktor {:.2}, erlaubt 2.0)",
        large / small
    );
}
