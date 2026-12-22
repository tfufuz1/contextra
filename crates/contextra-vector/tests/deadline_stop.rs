//! Kooperativer Abbruch der Suche (`B-45d`, `D-186`, `D-204`, `INV-SEARCH-3`).
#![allow(
    clippy::unwrap_used,
    clippy::cast_possible_truncation,
    clippy::indexing_slicing
)]

use std::cell::Cell;
use std::sync::atomic::AtomicBool;

use contextra_vector::{
    ChunkSlot, DistanceMetric, PublishOutcome, SearchRequest, SearchScratch, VectorConfig,
    VectorWriter, DEADLINE_CHECK_STRIDE,
};
use roaring::RoaringBitmap;

const DIM: usize = 8;

fn vec_for(slot: u32) -> Vec<f32> {
    (0..DIM)
        .map(|d| ((slot as f32) * 0.37 + d as f32 * 1.3).sin())
        .collect()
}

fn gebaut(n: u32, flat_threshold: usize, graph: bool) -> (VectorWriter, RoaringBitmap) {
    let mut w = VectorWriter::new(VectorConfig {
        flat_threshold,
        ..VectorConfig::new(DistanceMetric::Cosine)
    });
    let mut allowed = RoaringBitmap::new();
    for s in 0..n {
        let _ = w.insert(ChunkSlot(s), &vec_for(s)).unwrap();
        allowed.insert(s);
    }
    if graph {
        let built = w
            .build_job(n)
            .unwrap()
            .run(&AtomicBool::new(false))
            .unwrap();
        assert_eq!(w.publish_build(built).unwrap(), PublishOutcome::Published);
    }
    (w, allowed)
}

#[test]
fn hnsw_bricht_bei_frist_ab_und_liefert_teilergebnis() {
    let (w, allowed) = gebaut(4_000, 50, true);
    let reader = w.reader();
    let q = vec_for(7);
    let calls = Cell::new(0usize);
    let stop = || {
        calls.set(calls.get() + 1);
        calls.get() >= 3
    };
    // Die Breite bestimmt, wie viele Kandidaten bewertet werden: Mit dem Standard 64 endet die
    // Suche hier schon nach zwei Prüfungen von selbst, mit 200 wären es sieben.
    let req = SearchRequest::new(&q, 10, &allowed)
        .with_ef(200)
        .with_should_stop(&stop);
    let mut scratch = SearchScratch::default();
    let mut out = Vec::new();
    reader.search_into(&req, &mut scratch, &mut out).unwrap();
    assert!(scratch.stopped(), "Abbruch muss gekennzeichnet sein");
    assert!(!out.is_empty(), "Teilergebnis darf nicht leer wirken");
    assert_eq!(calls.get(), 3, "nach dem Abbruch keine weitere Prüfung");
    // INV-SEARCH-3: nur sichtbare Slots, sortiert.
    assert!(out.iter().all(|(s, _)| allowed.contains(s.0)));
    assert!(out
        .windows(2)
        .all(|w| w.first().map(|x| x.1) <= w.get(1).map(|x| x.1)));
}

#[test]
fn flat_bricht_ab_und_prueft_nach_fester_kandidatenzahl() {
    let (w, allowed) = gebaut(1_000, 100_000, true);
    let reader = w.reader();
    let q = vec_for(3);
    let calls = Cell::new(0usize);
    let stop = || {
        calls.set(calls.get() + 1);
        true
    };
    let req = SearchRequest::new(&q, 5, &allowed).with_should_stop(&stop);
    let mut scratch = SearchScratch::default();
    let mut out = Vec::new();
    reader.search_into(&req, &mut scratch, &mut out).unwrap();
    assert!(scratch.stopped());
    assert_eq!(calls.get(), 1);
    // Genau DEADLINE_CHECK_STRIDE Kandidaten wurden bewertet, daraus die besten k.
    assert_eq!(out.len(), 5);
    assert!(out
        .iter()
        .all(|(s, _)| (s.0 as usize) < DEADLINE_CHECK_STRIDE));
}

#[test]
fn ohne_abbruch_vollstaendig_und_deterministisch() {
    let (w, allowed) = gebaut(600, 50, true);
    let reader = w.reader();
    let q = vec_for(11);
    let nie = || false;
    let a = reader
        .search(&SearchRequest::new(&q, 10, &allowed).with_should_stop(&nie))
        .unwrap();
    let b = reader
        .search(&SearchRequest::new(&q, 10, &allowed))
        .unwrap();
    assert_eq!(a, b);
    assert_eq!(a.len(), 10);
    let mut scratch = SearchScratch::default();
    let mut out = Vec::new();
    reader
        .search_into(
            &SearchRequest::new(&q, 10, &allowed),
            &mut scratch,
            &mut out,
        )
        .unwrap();
    assert!(!scratch.stopped());
}
