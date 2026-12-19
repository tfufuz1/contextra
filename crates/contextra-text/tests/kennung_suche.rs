//! Ende-zu-Ende: Kennungen (`B-404`) werden über `TextTail` und `search` gefunden,
//! sowohl über das ganze Token als auch über ihre Teile.
#![cfg(feature = "types-compat")]
#![allow(clippy::unwrap_used, clippy::expect_used)]

use contextra_text::{
    analyze, analyze_query, search, Analysis, AnalyzerConfig, Bm25Params, CorpusStats,
    PostingSource, TextTail, TextTailLimits,
};
use contextra_types::ChunkSlot;
use roaring::RoaringBitmap;

const DOKUMENTE: [(u32, &str); 4] = [
    (1, "Fehler ERR-4021 beim Start des Dienstes"),
    (2, "Der Roboter meldet base_link und joint_3 als Referenz"),
    (3, "Pfad /arm/joint wurde gelesen"),
    (4, "Ein gewöhnlicher Text ohne Kennung über Haus und Hof"),
];

fn tail() -> TextTail {
    let cfg = AnalyzerConfig::default();
    let mut tail = TextTail::new(TextTailLimits::default());
    for (slot, text) in DOKUMENTE {
        let mut a = Analysis::default();
        analyze(text, &cfg, &mut a).unwrap();
        tail.insert(ChunkSlot(slot), &a).unwrap();
    }
    tail
}

fn treffer(tail: &TextTail, anfrage: &str) -> Vec<u32> {
    let allowed: RoaringBitmap = DOKUMENTE.iter().map(|(s, _)| *s).collect();
    let q = analyze_query(anfrage, &AnalyzerConfig::default()).unwrap();
    let quellen: [&dyn PostingSource; 1] = [tail];
    let stats = CorpusStats::over(&allowed, &quellen);
    search(&quellen, &q, &allowed, &stats, &Bm25Params::default(), 10)
        .unwrap()
        .into_iter()
        .map(|h| h.slot.0)
        .collect()
}

#[test]
fn ganze_kennung_findet_ihr_dokument() {
    let t = tail();
    // Die Teile (`joint`, `err`) sind ODER-Terme; entscheidend ist der beste Treffer.
    assert_eq!(treffer(&t, "ERR-4021").first(), Some(&1));
    assert_eq!(treffer(&t, "base_link").first(), Some(&2));
    assert_eq!(treffer(&t, "/arm/joint").first(), Some(&3));
}

#[test]
fn teil_einer_kennung_findet_ihr_dokument() {
    let t = tail();
    assert_eq!(treffer(&t, "4021"), vec![1]);
    assert_eq!(treffer(&t, "joint_3").first(), Some(&2));
    assert!(
        treffer(&t, "joint_3").contains(&3),
        "Teil `joint` trifft auch Pfad"
    );
}

#[test]
fn gewoehnlicher_text_trifft_keine_kennung() {
    let t = tail();
    assert_eq!(treffer(&t, "Haus"), vec![4]);
    // Unbekannte Kennung: Teile dürfen treffen, der Fremdtext (Slot 4) nie.
    assert!(!treffer(&t, "ERR-9999").contains(&4));
    assert!(treffer(&t, "9999").is_empty());
}
