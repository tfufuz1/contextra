//! `B-411`: BM25 auf dem deutschen Mini-Korpus mit abgestuften Relevanzurteilen
//! (`benchmarks/data/de_mini`, 200 Dokumente, 50 Fragen). Vergleicht `k1`.

use std::collections::BTreeMap;
use std::path::Path;

use contextra_text::{
    analyze, analyze_query, search, Analysis, AnalyzerConfig, Bm25Params, CorpusStats,
    PostingSource, TextTail, TextTailLimits,
};
use contextra_types::ChunkSlot;
use roaring::RoaringBitmap;

const K: usize = 10;

fn zeilen(datei: &str) -> Vec<String> {
    let pfad = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("../../benchmarks/data/de_mini")
        .join(datei);
    std::fs::read_to_string(&pfad)
        .unwrap()
        .lines()
        .filter(|l| !l.trim().is_empty())
        .map(str::to_string)
        .collect()
}

fn json(zeile: &str, feld: &str) -> String {
    let v: serde_json::Value = serde_json::from_str(zeile).unwrap();
    v.get(feld).and_then(|f| f.as_str()).unwrap().to_string()
}

fn dcg(noten: impl Iterator<Item = u32>) -> f64 {
    noten
        .zip(1u32..)
        .map(|(note, rang)| (2f64.powi(note.cast_signed()) - 1.0) / f64::from(rang + 1).log2())
        .sum()
}

/// Mittleres nDCG@10 und Recall@10 je Frage.
fn guete(k1: f64) -> (Vec<f64>, f64) {
    let cfg = AnalyzerConfig::default();
    let mut tail = TextTail::new(TextTailLimits::default());
    let mut ids = Vec::new();
    let mut analyse = Analysis::default();
    for (slot, zeile) in (0u32..).zip(zeilen("corpus.jsonl")) {
        let text = format!("{}\n{}", json(&zeile, "title"), json(&zeile, "text"));
        analyze(&text, &cfg, &mut analyse).unwrap();
        tail.insert(ChunkSlot(slot), &analyse).unwrap();
        ids.push(json(&zeile, "id"));
    }
    let mut urteile: BTreeMap<String, BTreeMap<String, u32>> = BTreeMap::new();
    for zeile in zeilen("qrels.tsv") {
        let mut f = zeile.split('\t');
        let (frage, dok, note) = (f.next().unwrap(), f.next().unwrap(), f.next().unwrap());
        // Kopfzeile ohne Zahl.
        if let Ok(note) = note.trim().parse() {
            urteile
                .entry(frage.to_string())
                .or_default()
                .insert(dok.to_string(), note);
        }
    }
    let allowed: RoaringBitmap = (0..u32::try_from(ids.len()).unwrap()).collect();
    let quellen: [&dyn PostingSource; 1] = [&tail];
    let stats = CorpusStats::over(&allowed, &quellen);
    let params = Bm25Params { k1, b: 0.75 };
    let (mut ndcg, mut recall) = (Vec::new(), 0.0);
    for zeile in zeilen("queries.jsonl") {
        let relevant = urteile.get(&json(&zeile, "id")).unwrap();
        let terme = analyze_query(&json(&zeile, "text"), &cfg).unwrap();
        let treffer = search(&quellen, &terme, &allowed, &stats, &params, K).unwrap();
        let noten: Vec<u32> = treffer
            .iter()
            .map(|h| {
                ids.get(h.slot.0 as usize)
                    .and_then(|id| relevant.get(id))
                    .copied()
                    .unwrap_or(0)
            })
            .collect();
        let mut ideal: Vec<u32> = relevant.values().copied().collect();
        ideal.sort_unstable_by(|a, b| b.cmp(a));
        ndcg.push(dcg(noten.iter().copied()) / dcg(ideal.into_iter().take(K)));
        recall += noten.iter().filter(|&&n| n > 0).count() as f64 / relevant.len().min(K) as f64;
    }
    let n = ndcg.len() as f64;
    (ndcg, recall / n)
}

#[test]
fn bm25_auf_de_mini() {
    let (alt, recall_alt) = guete(1.2);
    let (neu, recall_neu) = guete(1.5);
    assert_eq!(alt.len(), 50);
    let mittel = |v: &[f64]| v.iter().sum::<f64>() / v.len() as f64;
    let besser = neu.iter().zip(&alt).filter(|(n, a)| *n - *a > 1e-9).count();
    let schlechter = neu.iter().zip(&alt).filter(|(n, a)| *a - *n > 1e-9).count();
    println!(
        "k1=1.2: nDCG@10={:.4} Recall@10={recall_alt:.4}; k1=1.5: nDCG@10={:.4} Recall@10={recall_neu:.4}; 1.5 besser/schlechter: {besser}/{schlechter}",
        mittel(&alt),
        mittel(&neu)
    );
    // Untergrenze gegen Rückschritte der Analyse oder Bewertung.
    assert!(mittel(&alt) > 0.5, "nDCG@10 = {}", mittel(&alt));
}
