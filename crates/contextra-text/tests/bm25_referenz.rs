//! BM25 gegen eine unabhängige, naive Referenz (eigene Zählung aus den Dokumenttexten).
//! Geprüft wird der Produktpfad: `search` über `TextTail` + `SegmentPostings` (`f64`).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::cast_possible_truncation
)]

use std::collections::{BTreeMap, BTreeSet};

use contextra_text::{
    analyze, analyze_query, search, Analysis, AnalyzerConfig, Bm25Params, CorpusStats,
    PostingSource, SegmentPostings, TextTail, TextTailLimits,
};
use contextra_types::ChunkSlot;
use proptest::prelude::*;
use proptest::test_runner::{Config, RngAlgorithm};
use roaring::RoaringBitmap;

const WORTE: [&str; 6] = ["alpha", "beta", "gamma", "delta", "kappa", "lambda"];

fn konfiguration(faelle: u32) -> Config {
    Config {
        cases: faelle,
        rng_algorithm: RngAlgorithm::ChaCha,
        failure_persistence: None,
        ..Config::default()
    }
}

fn analysiert(text: &str) -> Analysis {
    let mut out = Analysis::default();
    analyze(text, &AnalyzerConfig::default(), &mut out).expect("analyze");
    out
}

/// Wenige Wörter und kurze Texte erzeugen absichtlich viele Gleichstände.
fn text(worte: &[usize]) -> String {
    worte
        .iter()
        .map(|&i| WORTE[i % WORTE.len()])
        .collect::<Vec<_>>()
        .join(" ")
}

/// Naive Referenz über die erlaubten, lebenden Dokumente.
fn referenz(
    docs: &BTreeMap<u32, Analysis>,
    frage: &str,
    erlaubt: &BTreeSet<u32>,
    params: &Bm25Params,
    k: usize,
) -> Vec<(u32, f64)> {
    let sichtbar: Vec<(&u32, &Analysis)> =
        docs.iter().filter(|(s, _)| erlaubt.contains(s)).collect();
    let n = sichtbar.len() as f64;
    let summe: u64 = sichtbar.iter().map(|(_, a)| u64::from(a.doc_len)).sum();
    let avgdl = if summe == 0 { 1.0 } else { summe as f64 / n };
    let terme = analyze_query(frage, &AnalyzerConfig::default()).expect("frage");
    let mut werte: BTreeMap<u32, f64> = BTreeMap::new();
    for term in &terme {
        let tfs: Vec<(u32, u32, u32)> = sichtbar
            .iter()
            .filter_map(|(&slot, a)| {
                let tf = a.terms.iter().filter(|t| *t == term).count();
                (tf > 0).then_some((slot, tf as u32, a.doc_len))
            })
            .collect();
        let df = tfs.len() as f64;
        let idf = (1.0 + (n - df + 0.5) / (df + 0.5)).ln();
        for (slot, tf, len) in tfs {
            let tf = f64::from(tf);
            let norm = 1.0 - params.b + params.b * f64::from(len) / avgdl;
            *werte.entry(slot).or_insert(0.0) +=
                idf * (tf * (params.k1 + 1.0)) / (tf + params.k1 * norm);
        }
    }
    let mut treffer: Vec<(u32, f64)> = werte.into_iter().collect();
    treffer.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
    treffer.truncate(k);
    treffer
}

proptest! {
    #![proptest_config(konfiguration(300))]

    #[test]
    fn produktpfad_gleicht_referenz(
        texte in prop::collection::vec(prop::collection::vec(0usize..6, 0..12), 1..40),
        im_segment in prop::collection::vec(any::<bool>(), 40),
        tot in prop::collection::btree_set(0u32..40, 0..10),
        verboten in prop::collection::btree_set(0u32..40, 0..10),
        frage in prop::collection::vec(0usize..6, 1..5),
        k in prop_oneof![Just(1usize), Just(3), Just(1000)],
    ) {
        let mut docs = BTreeMap::new();
        let mut segment = TextTail::new(TextTailLimits::default());
        let mut tail = TextTail::new(TextTailLimits::default());
        for (slot, worte) in texte.iter().enumerate() {
            let analyse = analysiert(&text(worte));
            let ziel = if im_segment[slot] { &mut segment } else { &mut tail };
            ziel.insert(ChunkSlot(slot as u32), &analyse).unwrap();
            docs.insert(slot as u32, analyse);
        }
        let (postings, laengen) = segment.freeze(|_| true);
        let mut segment = SegmentPostings::from_decoded(&laengen, &postings).unwrap();
        // Löschen: aus Segment, Tail und Referenz.
        let weg: RoaringBitmap = tot.iter().copied().collect();
        segment.remove(&weg);
        tail.remove(&weg);
        docs.retain(|s, _| !tot.contains(s));

        let erlaubt: BTreeSet<u32> = docs.keys().copied().filter(|s| !verboten.contains(s)).collect();
        let bitmap: RoaringBitmap = erlaubt.iter().copied().collect();
        let quellen: [&dyn PostingSource; 2] = [&segment, &tail];
        let stats = CorpusStats::over(&bitmap, &quellen);
        let frage = text(&frage);
        let params = Bm25Params::default();
        let terme = analyze_query(&frage, &AnalyzerConfig::default()).unwrap();
        let ist: Vec<(u32, f64)> = search(&quellen, &terme, &bitmap, &stats, &params, k)
            .unwrap()
            .into_iter()
            .map(|h| (h.slot.0, h.score))
            .collect();
        prop_assert_eq!(ist, referenz(&docs, &frage, &erlaubt, &params, k));
    }

    /// Längenstrafe im Produktpfad (`f64`): ein längerer Text mit gleicher Termhäufigkeit hat
    /// bei `b > 0` immer einen strikt kleineren Wert, schon ab einem Wort Unterschied.
    #[test]
    fn laengerer_text_wird_strikt_schlechter_bewertet(basis in 0usize..300, mehr in 1usize..300) {
        let mut tail = TextTail::new(TextTailLimits::default());
        for (slot, fuell) in [(0u32, basis), (1, basis + mehr)] {
            let t = format!("alpha{}", " gamma".repeat(fuell));
            tail.insert(ChunkSlot(slot), &analysiert(&t)).unwrap();
        }
        let bitmap: RoaringBitmap = [0u32, 1].into_iter().collect();
        let quellen: [&dyn PostingSource; 1] = [&tail];
        let stats = CorpusStats::over(&bitmap, &quellen);
        let terme = analyze_query("alpha", &AnalyzerConfig::default()).unwrap();
        let treffer =
            search(&quellen, &terme, &bitmap, &stats, &Bm25Params::default(), 2).unwrap();
        prop_assert_eq!(treffer[0].slot, ChunkSlot(0));
        prop_assert!(treffer[0].score > treffer[1].score, "{treffer:?}");
    }
}

/// Nach dem Entfernen eines Slots tragen weder Tail noch Segment seine Begriffe oder seine
/// Länge weiter.
#[test]
fn entfernte_slots_hinterlassen_weder_begriffe_noch_statistik() {
    let mut tail = TextTail::new(TextTailLimits::default());
    tail.insert(ChunkSlot(0), &analysiert("alpha zzgeheim"))
        .unwrap();
    tail.insert(ChunkSlot(1), &analysiert("alpha beta"))
        .unwrap();
    let (postings, laengen) = tail.freeze(|_| true);
    let mut segment = SegmentPostings::from_decoded(&laengen, &postings).unwrap();

    let weg: RoaringBitmap = [0u32].into_iter().collect();
    tail.remove(&weg);
    segment.remove(&weg);
    for (terme, laengen) in [tail.freeze(|_| true), segment.freeze(|_| true)] {
        let namen: Vec<&str> = terme.iter().map(|(t, _)| t.as_str()).collect();
        assert_eq!(namen, ["alpha", "beta"]);
        assert_eq!(laengen, [(ChunkSlot(1), 2)]);
    }
    for stats in [tail.totals(), segment.totals()] {
        assert_eq!((stats.n, stats.total_len), (1, 2));
    }
}

fn suche(texte: &[&str], frage: &str, erlaubt: &[u32]) -> Vec<(u32, f64)> {
    let mut tail = TextTail::new(TextTailLimits::default());
    for (slot, t) in (0u32..).zip(texte) {
        tail.insert(ChunkSlot(slot), &analysiert(t)).unwrap();
    }
    let bitmap: RoaringBitmap = erlaubt.iter().copied().collect();
    let quellen: [&dyn PostingSource; 1] = [&tail];
    let stats = CorpusStats::over(&bitmap, &quellen);
    let terme = analyze_query(frage, &AnalyzerConfig::default()).unwrap();
    search(
        &quellen,
        &terme,
        &bitmap,
        &stats,
        &Bm25Params::default(),
        10,
    )
    .unwrap()
    .into_iter()
    .map(|h| (h.slot.0, h.score))
    .collect()
}

/// Von Hand nachgerechnet: N = 2, df = 1, tf = 2, Länge 2, avgdl 3, k1 = 1,2, b = 0,75.
#[test]
fn bekannter_wert_der_bm25_formel() {
    let treffer = suche(&["alpha alpha", "beta gamma delta kappa"], "alpha", &[0, 1]);
    let idf = (1.0_f64 + 1.5 / 1.5).ln();
    let norm = 1.0 - 0.75 + 0.75 * 2.0 / 3.0;
    let soll = idf * (2.0 * 2.2) / (2.0 + 1.2 * norm);
    assert_eq!(treffer.len(), 1);
    assert_eq!(treffer[0].0, 0);
    assert!((treffer[0].1 - soll).abs() < 1e-12, "{treffer:?} != {soll}");
}

#[test]
fn haeufigkeit_und_seltenheit_heben_den_rang() {
    // Gleiche Länge: mehr Vorkommen gewinnt.
    let t = suche(&["alpha beta beta", "alpha alpha beta"], "alpha", &[0, 1]);
    assert_eq!(t[0].0, 1);
    // Der seltene Term zählt mehr als der häufige.
    let t = suche(
        &["alpha gamma", "alpha gamma", "alpha gamma", "beta gamma"],
        "alpha beta",
        &[0, 1, 2, 3],
    );
    assert_eq!(t[0].0, 3);
}

#[test]
fn leere_sicht_und_unbekannter_term_ergeben_nichts() {
    assert!(suche(&["alpha"], "alpha", &[]).is_empty());
    assert!(suche(&["alpha"], "lambda", &[0]).is_empty());
}
