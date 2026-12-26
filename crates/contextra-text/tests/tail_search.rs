//! `TextTail`, `PostingSource` und `search`: I-TXT-2, I-TXT-6, I-TXT-7, I-TXT-8.
#![allow(clippy::unwrap_used, clippy::expect_used)]

use contextra_text::{
    analyze, analyze_query, search, Analysis, AnalyzerConfig, Bm25Params, CorpusStats,
    InsertOutcome, PostingSource, SegmentPostings, SlotHit, TextError, TextTail, TextTailLimits,
};
use contextra_types::ChunkSlot;
use proptest::prelude::*;
use roaring::RoaringBitmap;
use std::collections::BTreeMap;

const WORDS: [&str; 7] = ["alpha", "beta", "gamma", "delta", "kappa", "sigma", "omega"];

fn analysis(text: &str) -> Analysis {
    let mut out = Analysis::default();
    analyze(text, &AnalyzerConfig::default(), &mut out).unwrap();
    out
}

fn tail_of(docs: &[(u32, String)]) -> TextTail {
    let mut tail = TextTail::new(TextTailLimits::default());
    for (slot, text) in docs {
        tail.insert(ChunkSlot(*slot), &analysis(text)).unwrap();
    }
    tail
}

fn run(
    sources: &[&dyn PostingSource],
    query: &str,
    allowed: &RoaringBitmap,
    k: usize,
) -> Vec<SlotHit> {
    let q = analyze_query(query, &AnalyzerConfig::default()).unwrap();
    let stats = CorpusStats::over(allowed, sources);
    search(sources, &q, allowed, &stats, &Bm25Params::default(), k).unwrap()
}

/// Orakel: flacher Scan ohne Index, gleiche Formel, Summanden in Byte-Reihenfolge der Terme.
fn flat(docs: &[(u32, String)], query: &str, allowed: &RoaringBitmap, k: usize) -> Vec<SlotHit> {
    let p = Bm25Params::default();
    let q = analyze_query(query, &AnalyzerConfig::default()).unwrap();
    let seen: Vec<(u32, Analysis)> = docs
        .iter()
        .filter(|(s, _)| allowed.contains(*s))
        .map(|(s, t)| (*s, analysis(t)))
        .collect();
    let n = seen.len() as f64;
    let avgdl = seen.iter().map(|(_, a)| f64::from(a.doc_len)).sum::<f64>() / n.max(1.0);
    let mut scores: BTreeMap<u32, f64> = BTreeMap::new();
    for term in &q {
        let count = |a: &Analysis| a.terms.iter().filter(|t| *t == term).count() as f64;
        let df = seen.iter().filter(|(_, a)| count(a) > 0.0).count() as f64;
        for (slot, a) in &seen {
            let tf = count(a);
            if tf == 0.0 {
                continue;
            }
            let idf = (1.0 + (n - df + 0.5) / (df + 0.5)).ln();
            let norm = 1.0 - p.b + p.b * f64::from(a.doc_len) / avgdl;
            *scores.entry(*slot).or_insert(0.0) += idf * (tf * (p.k1 + 1.0)) / (tf + p.k1 * norm);
        }
    }
    let mut hits: Vec<SlotHit> = scores
        .into_iter()
        .map(|(slot, score)| SlotHit {
            slot: ChunkSlot(slot),
            score,
        })
        .collect();
    hits.sort_by(|a, b| b.score.total_cmp(&a.score).then(a.slot.cmp(&b.slot)));
    hits.truncate(k);
    hits
}

fn corpus() -> impl Strategy<Value = Vec<(u32, String)>> {
    let doc = prop::collection::vec(prop::sample::select(WORDS.to_vec()), 1..12);
    prop::collection::vec(doc, 1..30).prop_map(|docs| {
        (0u32..)
            .zip(docs)
            .map(|(slot, words)| (slot, words.join(" ")))
            .collect()
    })
}

fn bits(hits: &[SlotHit]) -> Vec<(u32, u64)> {
    hits.iter().map(|h| (h.slot.0, h.score.to_bits())).collect()
}

proptest! {
    #[test]
    fn suche_gleicht_dem_flachen_scan(docs in corpus(), mask in any::<u32>(), k in 1usize..8) {
        let allowed: RoaringBitmap = (0..30u32).filter(|i| mask & (1 << i) != 0).collect();
        let tail = tail_of(&docs);
        let hits = run(&[&tail], "alpha gamma omega", &allowed, k);
        prop_assert_eq!(bits(&hits), bits(&flat(&docs, "alpha gamma omega", &allowed, k)));
    }

    /// I-TXT-2: Dokumente außerhalb von `allowed` ändern keine Score-Bits.
    #[test]
    fn statistik_stammt_nur_aus_allowed(docs in corpus(), extra in corpus()) {
        let allowed: RoaringBitmap = docs.iter().map(|(s, _)| *s).collect();
        let mut both = docs.clone();
        both.extend(extra.into_iter().map(|(s, t)| (s + 100, t)));
        let small = tail_of(&docs);
        let large = tail_of(&both);
        prop_assert_eq!(
            bits(&run(&[&small], "alpha beta", &allowed, 10)),
            bits(&run(&[&large], "alpha beta", &allowed, 10))
        );
    }

    /// I-TXT-6 und Restore ≡ Tail: Aufteilung in Segment und Tail ändert nichts.
    #[test]
    fn segment_plus_tail_gleicht_einem_tail(docs in corpus(), cut in 0usize..30) {
        let allowed: RoaringBitmap = docs.iter().map(|(s, _)| *s).collect();
        let whole = tail_of(&docs);
        let (old, new) = docs.split_at(cut.min(docs.len()));
        let (postings, lengths) = tail_of(old).freeze(|_| true);
        let segment = SegmentPostings::from_decoded(&lengths, &postings).unwrap();
        let tail = tail_of(new);
        prop_assert_eq!(
            bits(&run(&[&segment, &tail], "alpha sigma", &allowed, 10)),
            bits(&run(&[&whole], "alpha sigma", &allowed, 10))
        );
    }
}

#[test]
fn gleicher_slot_ist_idempotent_und_konflikte_scheitern() {
    let mut tail = TextTail::new(TextTailLimits::default());
    let a = analysis("alpha beta");
    assert_eq!(
        tail.insert(ChunkSlot(3), &a).unwrap(),
        InsertOutcome::Inserted
    );
    let bytes = tail.approx_bytes();
    assert_eq!(
        tail.insert(ChunkSlot(3), &a).unwrap(),
        InsertOutcome::Unchanged
    );
    assert_eq!(tail.approx_bytes(), bytes);
    let err = tail
        .insert(ChunkSlot(3), &analysis("alpha gamma"))
        .unwrap_err();
    assert!(matches!(err, TextError::StateConflict(3)), "{err}");
    assert_eq!(tail.totals(), CorpusStats { n: 1, total_len: 2 });
}

#[test]
fn limits_greifen_ohne_teilzustand() {
    let mut tail = TextTail::new(TextTailLimits {
        max_slots: 4,
        max_bytes: 1 << 20,
    });
    let err = tail.insert(ChunkSlot(4), &analysis("alpha")).unwrap_err();
    assert!(matches!(err, TextError::CapacityExceeded { .. }));
    let mut tail = TextTail::new(TextTailLimits {
        max_slots: 4,
        max_bytes: 8,
    });
    let err = tail
        .insert(ChunkSlot(0), &analysis("alpha beta gamma"))
        .unwrap_err();
    assert!(matches!(err, TextError::CapacityExceeded { .. }));
    assert_eq!(tail.totals(), CorpusStats::default());
    assert_eq!(tail.freeze(|_| true), (Vec::new(), Vec::new()));
}

#[test]
fn freeze_filtert_nach_sicht() {
    let tail = tail_of(&[(0, "alpha".into()), (1, "beta".into())]);
    let (postings, lengths) = tail.freeze(|s| s.0 == 1);
    assert_eq!(
        postings,
        vec![("beta".to_string(), vec![(ChunkSlot(1), 1)])]
    );
    assert_eq!(lengths, vec![(ChunkSlot(1), 1)]);
}

#[test]
fn k_und_parameter_werden_geprueft() {
    let tail = tail_of(&[(0, "alpha".into())]);
    let q = analyze_query("alpha", &AnalyzerConfig::default()).unwrap();
    let allowed: RoaringBitmap = [0u32].into_iter().collect();
    let stats = tail.totals();
    let p = Bm25Params::default();
    for k in [0, contextra_text::LOCAL_MAX_SEARCH_K + 1] {
        let res = search(&[&tail], &q, &allowed, &stats, &p, k);
        assert!(matches!(res, Err(TextError::InvalidInput(_))), "k={k}");
    }
    for p in [
        Bm25Params { k1: -1.0, b: 0.5 },
        Bm25Params {
            k1: f64::MAX,
            b: 0.5,
        },
        Bm25Params {
            k1: f64::INFINITY,
            b: 0.5,
        },
        Bm25Params {
            k1: f64::NAN,
            b: 0.5,
        },
        Bm25Params { k1: 1.0, b: 1.5 },
    ] {
        let res = search(&[&tail], &q, &allowed, &stats, &p, 1);
        assert!(matches!(res, Err(TextError::InvalidInput(_))), "{p:?}");
    }
}

#[test]
fn beschaedigte_listen_sind_corrupt() {
    let lengths = vec![(ChunkSlot(0), 1), (ChunkSlot(1), 1)];
    let term = |list: Vec<(u32, u32)>| {
        vec![(
            "a".to_string(),
            list.into_iter().map(|(s, f)| (ChunkSlot(s), f)).collect(),
        )]
    };
    for postings in [
        term(vec![(1, 1), (0, 1)]),
        term(vec![(0, 1), (0, 1)]),
        term(vec![(2, 1)]),
        term(vec![(0, 0)]),
    ] {
        let res = SegmentPostings::from_decoded(&lengths, &postings);
        assert!(matches!(res, Err(TextError::Corrupt(_))), "{postings:?}");
    }
    let doubled = vec![(ChunkSlot(0), 1), (ChunkSlot(0), 1)];
    assert!(SegmentPostings::from_decoded(&doubled, &[]).is_err());
}

/// I-TXT-8: gleiche Trefferlisten, zehnfacher Korpus, gleicher Speicher je Anfrage.
#[test]
fn anfragespeicher_haengt_nicht_an_der_indexgroesse() {
    let measure = |docs: u32| {
        let mut tail = TextTail::new(TextTailLimits::default());
        let hit = analysis("alpha");
        let miss = analysis("beta");
        for slot in 0..docs {
            let a = if slot < 100 { &hit } else { &miss };
            tail.insert(ChunkSlot(slot), a).unwrap();
        }
        let q = analyze_query("alpha", &AnalyzerConfig::default()).unwrap();
        let mut allowed = RoaringBitmap::new();
        allowed.insert_range(0..docs);
        let stats = tail.totals();
        let before = crate::alloc_profiler::allocated_bytes();
        let hits = search(&[&tail], &q, &allowed, &stats, &Bm25Params::default(), 10).unwrap();
        assert_eq!(hits.len(), 10);
        crate::alloc_profiler::allocated_bytes() - before
    };
    assert_eq!(measure(10_000), measure(100_000));
}

#[test]
fn tail_ist_send_und_sync() {
    fn check<T: Send + Sync>() {}
    check::<TextTail>();
    check::<SegmentPostings>();
    check::<Analysis>();
}

/// D-156: Standardwerte für BM25 sind k1 = 1,2 und b = 0,75.
#[test]
fn bm25_params_default_entspricht_d156() {
    assert_eq!(Bm25Params::default(), Bm25Params { k1: 1.2, b: 0.75 });
}

/// `TextTail::remap` lehnt kollidierende Ziel-Slots und Überschreitungen von `max_slots` ab.
#[test]
fn remap_lehnt_doppelte_ziele_und_max_slots_ab() {
    let mut tail = TextTail::new(TextTailLimits {
        max_slots: 10,
        max_bytes: 1 << 20,
    });
    tail.insert(ChunkSlot(0), &analysis("alpha")).unwrap();
    tail.insert(ChunkSlot(1), &analysis("beta")).unwrap();

    let duplicate = tail.remap(&[(0, 5), (1, 5)].into_iter().collect());
    assert!(matches!(duplicate, Err(TextError::InvalidInput(_))));

    let overflow = tail.remap(&[(0, 10)].into_iter().collect());
    assert!(matches!(
        overflow,
        Err(TextError::CapacityExceeded {
            requested: 11,
            maximum: 10
        })
    ));
}

proptest::proptest! {
    /// S5: `SegmentPostings::from_decoded` akzeptiert genau dann, wenn alle Invarianten gelten,
    /// und scheitert sonst geschlossen mit `TextError::Corrupt`.
    #[test]
    fn prop_from_decoded_fail_closed_und_rundlauf(
        raw_lengths in proptest::collection::vec((0u32..20, 0u32..100), 0..15),
        raw_postings in proptest::collection::vec(
            (
                proptest::sample::select(vec!["alpha", "beta", "gamma", "delta"]),
                proptest::collection::vec((0u32..20, 0u32..10), 0..10),
            ),
            0..8,
        ),
    ) {
        let doc_lengths: Vec<(ChunkSlot, u32)> = raw_lengths
            .iter()
            .map(|&(s, l)| (ChunkSlot(s), l))
            .collect();
        let postings: Vec<(String, Vec<(ChunkSlot, u32)>)> = raw_postings
            .iter()
            .map(|(t, list)| {
                (
                    (*t).to_string(),
                    list.iter().map(|&(s, tf)| (ChunkSlot(s), tf)).collect(),
                )
            })
            .collect();

        let lengths_ok = doc_lengths
            .windows(2)
            .all(|w| matches!(w, [a, b] if a.0 < b.0));
        let mut seen_terms = std::collections::BTreeSet::new();
        let terms_ok = postings.iter().all(|(t, _)| seen_terms.insert(t.as_str()));
        let lists_ok = postings.iter().all(|(_, list)| {
            list.windows(2).all(|w| matches!(w, [a, b] if a.0 < b.0))
                && list.iter().all(|&(slot, tf)| {
                    tf > 0 && doc_lengths.iter().any(|&(s, _)| s == slot)
                })
        });
        let valid = lengths_ok && terms_ok && lists_ok;

        let res = SegmentPostings::from_decoded(&doc_lengths, &postings);
        if valid {
            let seg = res.expect("gültige Segmenteingabe muss akzeptiert werden");
            for &(slot, len) in &doc_lengths {
                proptest::prop_assert_eq!(seg.doc_len(slot), Some(len));
            }
        } else {
            proptest::prop_assert!(matches!(res, Err(TextError::Corrupt(_))));
        }
    }
}

/// Der kooperative Abbruch (`D-204`) wird alle `DEADLINE_CHECK_STRIDE` Kandidaten geprüft und
/// meldet die Kürzung; ohne Abbruch liefert er dasselbe wie `search`.
#[test]
fn search_stoppable_meldet_die_kuerzung() {
    let docs: Vec<(u32, String)> = (0..200).map(|i| (i, "alpha beta".to_string())).collect();
    let tail = tail_of(&docs);
    let sources: [&dyn PostingSource; 1] = [&tail];
    let allowed: RoaringBitmap = (0..200).collect();
    let query = analyze_query("alpha", &AnalyzerConfig::default()).unwrap();
    let stats = CorpusStats::over(&allowed, &sources);
    let params = Bm25Params::default();
    let suche = |stopp: bool| {
        contextra_text::search_stoppable(&sources, &query, &allowed, &stats, &params, 10, &|| stopp)
            .unwrap()
    };

    assert_eq!(suche(true), (Vec::new(), true));
    let (treffer, gekuerzt) = suche(false);
    assert!(!gekuerzt);
    assert_eq!(treffer, run(&sources, "alpha", &allowed, 10));
}

/// B-416: Ein Term ohne Posting bleibt nicht im Segment.
#[test]
fn term_ohne_posting_wird_nicht_behalten() {
    let segment = SegmentPostings::from_decoded(&[], &[("geheim".into(), Vec::new())]).unwrap();
    let q = analyze_query("geheim", &AnalyzerConfig::default()).unwrap();
    let term = q.iter().find(|t| t.as_str() == "geheim").unwrap();
    assert!(segment.postings(term).is_none());
}

/// Löschpfad: Nach `remove` kennt weder Tail noch Segment den nur dort vorkommenden Term.
#[test]
fn entfernen_laesst_keinen_term_zurueck() {
    let docs = [
        (0, "alpha kappa".to_string()),
        (1, "alpha sigma".to_string()),
    ];
    let mut tail = tail_of(&docs);
    let (postings, lengths) = tail.freeze(|_| true);
    let mut segment = SegmentPostings::from_decoded(&lengths, &postings).unwrap();

    let dead: RoaringBitmap = [1u32].into_iter().collect();
    tail.remove(&dead);
    segment.remove(&dead);

    for (postings, lengths) in [tail.freeze(|_| true), segment.freeze(|_| true)] {
        assert!(!postings.iter().any(|(t, _)| t == "sigma"), "{postings:?}");
        assert_eq!(lengths, vec![(ChunkSlot(0), 2)]);
    }
    assert_eq!(segment.totals(), tail.totals());
}

#[test]
fn posting_ohne_laenge_ist_corrupt_statt_bewertet() {
    struct OhneLaenge(TextTail);
    impl PostingSource for OhneLaenge {
        fn postings(
            &self,
            term: &contextra_text::Term,
        ) -> Option<contextra_text::PostingCursor<'_>> {
            self.0.postings(term)
        }
        fn doc_len(&self, _: ChunkSlot) -> Option<u32> {
            None
        }
    }
    let source = OhneLaenge(tail_of(&[(0, "alpha".into())]));
    let q = analyze_query("alpha", &AnalyzerConfig::default()).unwrap();
    let allowed: RoaringBitmap = [0u32].into_iter().collect();
    let stats = CorpusStats { n: 1, total_len: 1 };
    let res = search(&[&source], &q, &allowed, &stats, &Bm25Params::default(), 1);
    assert!(matches!(res, Err(TextError::Corrupt(_))), "{res:?}");
}

#[test]
fn fehler_werden_in_die_passende_contextra_variante_uebersetzt() {
    use contextra_types::ContextraError as E;
    assert!(matches!(
        E::from(TextError::InvalidInput("x".into())),
        E::InvalidInput(_)
    ));
    assert!(matches!(
        E::from(TextError::CapacityExceeded {
            requested: 2,
            maximum: 1
        }),
        E::InvalidInput(_)
    ));
    assert!(matches!(
        E::from(TextError::StateConflict(1)),
        E::Internal(_)
    ));
    assert!(matches!(E::from(TextError::Corrupt("x")), E::Storage(_)));
}

/// `D-204`: Ein Abbruch erst beim Bewerten liefert die bis dahin besten Treffer und meldet das.
#[test]
fn abbruch_beim_bewerten_liefert_teiltreffer() {
    let docs: Vec<(u32, String)> = (0..200).map(|i| (i, "alpha".to_string())).collect();
    let tail = tail_of(&docs);
    let allowed: RoaringBitmap = (0..200).collect();
    let query = analyze_query("alpha", &AnalyzerConfig::default()).unwrap();
    // Drei Prüfungen fallen in die Sammelphase, die vierte in die Bewertung.
    let aufrufe = std::cell::Cell::new(0u32);
    let ab_der_vierten = || {
        aufrufe.set(aufrufe.get() + 1);
        aufrufe.get() > 3
    };
    let (treffer, gekuerzt) = contextra_text::search_stoppable(
        &[&tail],
        &query,
        &allowed,
        &tail.totals(),
        &Bm25Params::default(),
        500,
        &ab_der_vierten,
    )
    .unwrap();
    assert!(gekuerzt);
    assert!(
        !treffer.is_empty() && treffer.len() < 200,
        "{}",
        treffer.len()
    );
}

/// `remap` lässt Terme und Längen entfallen, deren Slot keine Zuordnung hat oder unbekannt ist.
#[test]
fn remap_ohne_zuordnung_behaelt_keinen_term() {
    let tail = tail_of(&[(0, "alpha".into()), (1, "sigma".into())]);
    let moved = tail.remap(&[(0, 4), (9, 2)].into_iter().collect()).unwrap();
    assert_eq!(
        moved.freeze(|_| true),
        (
            vec![("alpha".to_string(), vec![(ChunkSlot(4), 1)])],
            vec![(ChunkSlot(4), 1)]
        )
    );
    assert_eq!(moved.totals(), CorpusStats { n: 1, total_len: 1 });
}
