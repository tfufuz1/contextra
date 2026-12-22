//! E6: deutsche Suchqualität in drei Varianten (nur Wörter, nur Bedeutung, kombiniert).
//!
//! Eingabe sind `corpus.jsonl` und `questions.jsonl` mit fertigen Einbettungen aus
//! `tools/bench/eval_germanquad.py`; dieses Programm startet selbst kein Modell.

use contextra_bench::engine_harness::BenchStore;
use contextra_bench::retrieval::{rank_metrics, RankMetrics};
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

#[derive(Serialize)]
struct Report {
    documents: usize,
    questions: usize,
    dim: usize,
    k: usize,
    woerter: RankMetrics,
    bedeutung: Option<RankMetrics>,
    kombiniert: Option<RankMetrics>,
}

fn read_jsonl<T: for<'de> Deserialize<'de>>(path: &Path) -> Result<Vec<T>, BoxErr> {
    let text = std::fs::read_to_string(path).map_err(|e| format!("{}: {e}", path.display()))?;
    text.lines()
        .filter(|l| !l.trim().is_empty())
        .map(|l| serde_json::from_str(l).map_err(|e| format!("{}: {e}", path.display()).into()))
        .collect()
}

async fn evaluate(
    store: &BenchStore,
    questions: &[Question],
    text: bool,
    vector: bool,
) -> Result<RankMetrics, BoxErr> {
    let mut ranks = Vec::with_capacity(questions.len());
    for q in questions {
        let hits = store
            .search(
                text.then_some(q.text.as_str()),
                vector.then_some(q.vector.as_slice()),
                K,
            )
            .await?;
        ranks.push(hits.iter().position(|h| *h == q.expected).map(|p| p + 1));
    }
    Ok(rank_metrics(&ranks, K))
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
    let woerter = evaluate(&store, &questions, true, false).await?;
    let (bedeutung, kombiniert) = if dim > 0 {
        (
            Some(evaluate(&store, &questions, false, true).await?),
            Some(evaluate(&store, &questions, true, true).await?),
        )
    } else {
        (None, None)
    };
    store.close().await?;
    let report = Report {
        documents: docs.len(),
        questions: questions.len(),
        dim,
        k: K,
        woerter,
        bedeutung,
        kombiniert,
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
