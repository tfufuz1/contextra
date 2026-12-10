//! Schreiber/Leser-Modell mit explizitem `publish()` (graph `G3`, PLAN §5.2, `I-GRA-3`).

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;

use contextra_types::EntityId;

use crate::csr::graph_write::CsrGraph;
use crate::csr::types::EdgePayload;

fn kante(target: usize) -> EdgePayload {
    EdgePayload {
        target,
        weight: 1.0,
        tx_valid_from: None,
        tx_valid_to: None,
        business_valid_from: None,
        business_valid_to: None,
        source_doc_id: None,
    }
}

/// Fügt `a→b` und `b→a` in einem Batch ein; `publish` steuert die Veröffentlichung.
fn paar_batch(graph: &CsrGraph, a: u64, b: u64, publish: bool) {
    let mut batch = graph.inner_write();
    let ia = batch.get_or_create_index(EntityId::new(a));
    let ib = batch.get_or_create_index(EntityId::new(b));
    batch.pending_edges.push_edge(ia, kante(ib));
    batch.pending_edges.push_edge(ib, kante(ia));
    batch.pending_edge_count += 2;
    batch.is_dirty = true;
    if publish {
        batch.publish();
    }
}

#[test]
fn g3_batch_ohne_publish_bleibt_unsichtbar_und_verworfen() {
    let graph = CsrGraph::new();
    paar_batch(&graph, 1, 2, false);
    assert_eq!(
        graph.inner_read().pending_edge_count,
        0,
        "Leser sieht nichts"
    );
    // Auch der nächste Batch baut nicht auf dem verworfenen Stand auf.
    paar_batch(&graph, 3, 4, true);
    let snap = graph.inner_read();
    assert_eq!(snap.pending_edge_count, 2);
    assert!(snap.id_map.get(&EntityId::new(1)).is_none());
}

#[test]
fn g3_publish_tauscht_den_snapshot() {
    let graph = CsrGraph::new();
    let vorher = graph.inner_read();
    paar_batch(&graph, 1, 2, true);
    let nachher = graph.inner_read();
    assert!(!Arc::ptr_eq(&vorher, &nachher));
    assert_eq!(
        vorher.pending_edge_count, 0,
        "alter Snapshot bleibt unverändert"
    );
    assert_eq!(nachher.pending_edge_count, 2);
}

/// Stresstest (`I-GRA-3`): Ein Leser sieht nie einen halben Batch, auch nicht während
/// `compact()`. Läuft in der nextest-Gruppe `heavy`.
#[test]
fn g3_stress_publish_1000() {
    let graph = Arc::new(CsrGraph::new());
    let stop = Arc::new(AtomicBool::new(false));
    let leser = {
        let graph = Arc::clone(&graph);
        let stop = Arc::clone(&stop);
        std::thread::spawn(move || {
            let mut gelesen = 0u64;
            while !stop.load(Ordering::Acquire) {
                let snap = graph.inner_read();
                // Gezählt werden die tatsächlich vorhandenen Kanten, nicht der Zähler.
                let pending: usize = snap.pending_edges.iter().map(|(_, e)| e.len()).sum();
                let kanten = snap.targets.len() + pending;
                assert_eq!(kanten % 2, 0, "halber Batch sichtbar");
                assert_eq!(pending, snap.pending_edge_count, "Zähler passt nicht");
                gelesen += 1;
            }
            gelesen
        })
    };
    for i in 0..1_000u64 {
        paar_batch(&graph, 2 * i + 1, 2 * i + 2, true);
        if i % 97 == 0 {
            paar_batch(&graph, 9_000_000 + i, 9_000_001 + i, false);
        }
        if i % 50 == 49 {
            graph.compact();
        }
    }
    stop.store(true, Ordering::Release);
    let gelesen = leser.join().expect("Leser ohne Panik");
    assert!(gelesen > 0);
    graph.compact();
    let snap = graph.inner_read();
    assert_eq!(snap.targets.len(), 2_000);
    assert!(snap.id_map.get(&EntityId::new(9_000_000)).is_none());
}
