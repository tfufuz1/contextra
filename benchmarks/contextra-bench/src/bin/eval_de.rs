//! E6: deutsche Suchqualität: nur Text, nur Vektor und gewichtete RRF-Fusion (`D-206`).
//!
//! Eingabe sind `corpus.jsonl` und `questions.jsonl` mit fertigen Einbettungen aus
//! `tools/bench/eval_germanquad.py`; dieses Programm startet selbst kein Modell.

use contextra_bench::engine_harness::BenchStore;
use contextra_bench::retrieval::{
    paired_bootstrap, per_query, rank_metrics, Difference, RankMetrics,
};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};

type BoxErr = Box<dyn std::error::Error>;
const K: usize = 10;
const BATCH: usize = 100;

#[derive(Deserialize)]
struct Doc {
    id: String,
    text: String,
    #[serde(default)]
    vector: Vec<f32>,
}

#[derive(Deserialize)]
struct Question {
    text: String,
    expected: String,
    #[serde(default)]
    vector: Vec<f32>,
}

/// Fusionsgewichte (Vektor, Text), die einzeln berichtet werden.
const FIXED: [(f64, f64); 3] = [(1.0, 0.65), (0.35, 0.65), (1.0, 1.0)];
/// Heutiger Standard; Bezug aller gepaarten Differenzen.
const CURRENT: &str = "vektor1.00_text0.65";
/// Textgewichte bei Vektorgewicht 1, aus denen der Auswahlteil das beste bestimmt.
const GRID_TEXT: [f64; 9] = [0.1, 0.25, 0.5, 0.65, 1.0, 1.5, 1.86, 2.5, 4.0];
const RESAMPLES: usize = 10_000;
const SEED: u64 = 42;

#[derive(Serialize)]
struct Slice {
    metrics: RankMetrics,
    /// Differenz zu `CURRENT` für Recall, MRR und nDCG (95 %, gepaarter Bootstrap).
    delta_recall: Difference,
    delta_mrr: Difference,
    delta_ndcg: Difference,
}

#[derive(Serialize)]
struct Variant {
    name: String,
    alle: Slice,
    auswahl: Slice,
    pruef: Slice,
}

#[derive(Serialize)]
struct Report {
    documents: usize,
    questions: usize,
    dim: usize,
    k: usize,
    bootstrap_resamples: usize,
    seed: u64,
    varianten: Vec<Variant>,
    /// Im Auswahlteil bestes Gewichtspaar (nDCG); Bewertung in `varianten` unter `pruef`.
    gewaehlt: Option<String>,
}

fn name(weights: (f64, f64)) -> String {
    format!("vektor{:.2}_text{:.2}", weights.0, weights.1)
}

/// Die Fragen sind nach SHA-256 sortiert; gerade Positionen wählen aus, ungerade prüfen.
fn part(ranks: &[Option<usize>], parity: Option<usize>) -> Vec<Option<usize>> {
    ranks
        .iter()
        .enumerate()
        .filter(|(i, _)| parity.is_none_or(|p| i % 2 == p))
        .map(|(_, r)| *r)
        .collect()
}

fn slice(ranks: &[Option<usize>], base: &[Option<usize>], parity: Option<usize>) -> Slice {
    let (ranks, base) = (part(ranks, parity), part(base, parity));
    let (a, b) = (per_query(&ranks, K), per_query(&base, K));
    let delta = |m: usize| {
        let column =
            |v: &[[f64; 3]]| -> Vec<f64> { v.iter().filter_map(|x| x.get(m).copied()).collect() };
        paired_bootstrap(&column(&a), &column(&b), RESAMPLES, SEED)
    };
    Slice {
        metrics: rank_metrics(&ranks, K),
        delta_recall: delta(0),
        delta_mrr: delta(1),
        delta_ndcg: delta(2),
    }
}

fn read_jsonl<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<Vec<T>, BoxErr> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).map_err(|e| format!("{}: {e}", path.display()).into()))
        .collect()
}

#[derive(Clone, Copy)]
enum Signals {
    Text,
    Vector,
    Fused((f64, f64)),
}

async fn ranks(
    store: &BenchStore,
    questions: &[Question],
    signals: Signals,
) -> Result<Vec<Option<usize>>, BoxErr> {
    let mut ranks = Vec::with_capacity(questions.len());
    for q in questions {
        let hits = match signals {
            Signals::Text => store.search(Some(&q.text), None, K).await?,
            Signals::Vector => store.search(None, Some(&q.vector), K).await?,
            Signals::Fused(w) => store.search_weighted(&q.text, &q.vector, K, w).await?,
        };
        ranks.push(hits.iter().position(|h| *h == q.expected).map(|p| p + 1));
    }
    Ok(ranks)
}

async fn run() -> Result<(), BoxErr> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let (data, out) = match args.as_slice() {
        [data, out] => (PathBuf::from(data), PathBuf::from(out)),
        _ => return Err("Aufruf: eval-de <datenverzeichnis> <bericht.json>".into()),
    };
    let docs: Vec<Doc> = read_jsonl(&data.join("corpus.jsonl"))?;
    let questions: Vec<Question> = read_jsonl(&data.join("questions.jsonl"))?;
    let dim = docs.first().map_or(0, |d| d.vector.len());
    if questions.is_empty() || docs.is_empty() {
        return Err("leerer Korpus oder keine Fragen".into());
    }
    let tmp = tempfile::TempDir::new_in(&data)?;
    let store = BenchStore::open(tmp.path(), "eval_de", u32::try_from(dim.max(1))?).await?;
    // Ohne Einbettungen erhält jedes Dokument denselben Platzhalter; die Vektorsuche entfällt dann.
    let entries: Vec<(String, Vec<f32>, String)> = docs
        .iter()
        .map(|d| {
            let vector = if dim == 0 {
                vec![1.0]
            } else {
                d.vector.clone()
            };
            (d.id.clone(), vector, d.text.clone())
        })
        .collect();
    for batch in entries.chunks(BATCH) {
        store.insert_batch(batch).await?;
    }
    for _ in 0..600 {
        if dim > 0 {
            if let Some(q) = questions.first() {
                store.search(None, Some(&q.vector), K).await?;
            }
        }
        if store.vector_index_idle() {
            break;
        }
        tokio::time::sleep(std::time::Duration::from_secs(1)).await;
    }
    let mut runs: Vec<(String, Vec<Option<usize>>)> = vec![(
        "nur_text".to_string(),
        ranks(&store, &questions, Signals::Text).await?,
    )];
    let mut grid = Vec::new();
    if dim > 0 {
        runs.push((
            "nur_vektor".to_string(),
            ranks(&store, &questions, Signals::Vector).await?,
        ));
        for w in FIXED {
            runs.push((name(w), ranks(&store, &questions, Signals::Fused(w)).await?));
        }
        for text in GRID_TEXT {
            let w = (1.0, text);
            grid.push((name(w), ranks(&store, &questions, Signals::Fused(w)).await?));
        }
    }
    store.close().await?;
    let select = |r: &[Option<usize>]| rank_metrics(&part(r, Some(0)), K).ndcg;
    let chosen = grid
        .into_iter()
        .max_by(|a, b| select(&a.1).total_cmp(&select(&b.1)));
    let gewaehlt = chosen.as_ref().map(|(n, _)| n.clone());
    if let Some((n, r)) = chosen {
        if runs.iter().all(|(have, _)| *have != n) {
            runs.push((n, r));
        }
    }
    let base = runs
        .iter()
        .find(|(n, _)| n == CURRENT)
        .or_else(|| runs.first())
        .map(|(_, r)| r.clone())
        .unwrap_or_default();
    let varianten = runs
        .into_iter()
        .map(|(name, r)| Variant {
            name,
            alle: slice(&r, &base, None),
            auswahl: slice(&r, &base, Some(0)),
            pruef: slice(&r, &base, Some(1)),
        })
        .collect();
    let report = Report {
        documents: docs.len(),
        questions: questions.len(),
        dim,
        k: K,
        bootstrap_resamples: RESAMPLES,
        seed: SEED,
        varianten,
        gewaehlt,
    };
    let json = serde_json::to_string_pretty(&report)?;
    std::fs::write(&out, &json)?;
    println!("{json}");
    Ok(())
}

// Runtime explizit statt `#[tokio::main]` (Zero-Panic-Gate, vgl. scale_100k).
fn main() -> Result<(), BoxErr> {
    tokio::runtime::Builder::new_multi_thread()
        .enable_all()
        .build()?
        .block_on(run())
}
