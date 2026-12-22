//! BM25 gegen eine unabhängige, naive Referenz (eigene Zählung aus den Dokumenttexten).
//! Produktpfad (`search` über `TextTail` + `SegmentPostings`, `f64`) und Block-Max-WAND (`f32`).
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::indexing_slicing,
    clippy::cast_possible_truncation
)]

use std::collections::{BTreeMap, BTreeSet};

use contextra_text::bm25::score_term;
use contextra_text::posting_list::{Posting, PostingList};
use contextra_text::wand::block_max_wand_search_bytes;
use contextra_text::{
    analyze, analyze_query, search, Analysis, AnalyzerConfig, Bm25Params, CorpusStats,
    PostingSource, SegmentPostings, TextTail, TextTailLimits,
};
use contextra_types::{ChunkSlot, DocId};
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

proptest! {
    #![proptest_config(konfiguration(60))]

    /// Block-Max-WAND gegen vollständige Auswertung über mehrere Blöcke (Blockgröße 64),
    /// mit Filter, großen `k` und Gleichständen: kein Top-k-Treffer darf fehlen.
    #[test]
    fn wand_gleicht_vollstaendiger_auswertung(
        docs in prop::collection::vec((prop::collection::vec(0u32..6, 4), 0u32..30, 0u8..10), 1..500),
        haeufig in 0usize..4,
        k in prop_oneof![Just(1usize), Just(2), Just(7), Just(64), Just(1000)],
        sperre in 1u64..6,
    ) {
        // Term `haeufig` steht in fast jedem Dokument, die übrigen sind selten.
        let tfs: Vec<Vec<u32>> = docs
            .iter()
            .map(|(roh, _, wuerfel)| {
                roh.iter()
                    .enumerate()
                    .map(|(t, &tf)| {
                        if t == haeufig {
                            tf.max(1)
                        } else if usize::from(*wuerfel) == t {
                            tf
                        } else {
                            0
                        }
                    })
                    .collect()
            })
            .collect();
        let laengen: Vec<u32> = docs
            .iter()
            .zip(&tfs)
            .map(|((_, fuell, _), tf)| fuell + tf.iter().sum::<u32>())
            .collect();
        let n = docs.len() as u64;
        let summe: u64 = laengen.iter().map(|&l| u64::from(l)).sum();
        let avgdl = summe as f32 / n as f32;

        let namen = ["a", "b", "c", "d"];
        let listen: Vec<(&str, Vec<Posting>)> = namen
            .iter()
            .enumerate()
            .map(|(t, &name)| {
                let liste: Vec<Posting> = tfs
                    .iter()
                    .enumerate()
                    .filter(|(_, tf)| tf[t] > 0)
                    .map(|(i, tf)| Posting::new(DocId::new(i as u64 + 1), tf[t], laengen[i]))
                    .collect();
                (name, liste)
            })
            .filter(|(_, l)| !l.is_empty())
            .collect();
        let bytes: Vec<(&str, Vec<u8>)> = listen
            .iter()
            .map(|(name, l)| (*name, PostingList::new(l.clone()).encode_compact().unwrap()))
            .collect();
        let eingabe: Vec<(&str, &[u8])> =
            bytes.iter().map(|(n, b)| (*n, b.as_slice())).collect();
        let erlaubt = |d: DocId| !d.inner().is_multiple_of(sperre + 1);

        let mut voll: BTreeMap<u64, f32> = BTreeMap::new();
        for (_, liste) in &listen {
            let df = liste.len() as u32;
            for p in liste {
                if erlaubt(p.doc_id()) {
                    *voll.entry(p.doc_id().inner()).or_insert(0.0) +=
                        score_term(p.tf, p.doc_len, avgdl, df, n as u32);
                }
            }
        }
        let mut soll: Vec<(u64, f32)> = voll.into_iter().collect();
        soll.sort_by(|a, b| b.1.total_cmp(&a.1).then(a.0.cmp(&b.0)));
        soll.truncate(k);

        let (ist, gekuerzt) =
            block_max_wand_search_bytes(&eingabe, &erlaubt, k, n, avgdl, &|| false).unwrap();
        prop_assert!(!gekuerzt);
        let ist: Vec<(u64, f32)> = ist.results.iter().map(|(d, s)| (d.inner(), *s)).collect();
        prop_assert_eq!(ist, soll);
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
