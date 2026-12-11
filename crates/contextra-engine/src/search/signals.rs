//! # Modul: search::signals
//!
//! **Zweck:** Synchrone Suchsignale (`VectorSignal`, `TextSignal`) über `&QueryScope`
//! mit paralleler Ausführung über `rayon::join` (`AP-5`, `AP-7`, `D-72`, `D-100`, `I-ENG-8`).

use std::collections::BTreeMap;

use contextra_types::{ChunkSlot, DistanceMetric};
use roaring::RoaringBitmap;

use crate::apply::views::tokenize_deterministic;
use crate::search::fusion::SignalHit;
use crate::search::scope::QueryScope;

/// Degradationspolitik bei fehlendem oder unvollständigem Signal (`SPEC §8.4`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum DegradePolicy {
    /// Standard: verfügbare Signale nutzen und `degraded = true` melden.
    #[default]
    BestEffortDegrade,
    /// Sofortiger Fehler bei jedem ausgefallenen Signal.
    FailFast,
    /// Primärsignal (Vektor) muss verfügbar sein; Sekundärsignale dürfen degradieren.
    RequirePrimarySignal,
}

/// Ergebnis eines einzelnen Signallaufs.
#[derive(Debug, Clone)]
pub struct SignalOutput {
    pub hits: Vec<SignalHit>,
    pub degraded: bool,
}

/// Führt Vektor- und Textsignal parallel über `rayon::join` auf demselben `&QueryScope`
/// aus (`I-ENG-2`, `P-17`).
pub fn run_signals_parallel(
    scope: &QueryScope,
    query_vector: Option<&[f32]>,
    query_text: Option<&str>,
    candidate_k: usize,
) -> (SignalOutput, SignalOutput) {
    rayon::join(
        || run_vector_signal(scope, query_vector, candidate_k),
        || run_text_signal(scope, query_text, candidate_k),
    )
}

/// Vektorsignal über `allowed ∩ has_vector` (`AP-5`).
///
/// Berechnet den exakten Score im Vektor-Tail (und prüft, ob `pending`-Chunks ohne
/// Vektor existieren → `degraded = true`).
pub fn run_vector_signal(
    scope: &QueryScope,
    query_vector: Option<&[f32]>,
    candidate_k: usize,
) -> SignalOutput {
    let Some(q) = query_vector else {
        return SignalOutput {
            hits: Vec::new(),
            degraded: false,
        };
    };
    if q.is_empty() || candidate_k == 0 || scope.allowed.is_empty() {
        return SignalOutput {
            hits: Vec::new(),
            degraded: false,
        };
    }

    let state = scope.view.state.read();
    let searchable: RoaringBitmap = &scope.allowed & &state.has_vector;
    let degraded = searchable.len() < scope.allowed.len();

    if searchable.is_empty() {
        return SignalOutput {
            hits: Vec::new(),
            degraded,
        };
    }

    let mut hits: Vec<SignalHit> = Vec::with_capacity(
        usize::try_from(searchable.len())
            .map_or(candidate_k, |n| n.min(candidate_k.saturating_mul(2))),
    );
    for slot_id in searchable.iter() {
        let slot = ChunkSlot(slot_id);
        if let Some((_dim, vec)) = state.vec_tail.get(&slot) {
            if vec.len() == q.len() {
                let score = similarity_score(q, vec, DistanceMetric::Cosine);
                hits.push(SignalHit { slot, score });
            }
        }
    }

    let cmp = |a: &SignalHit, b: &SignalHit| {
        b.score
            .total_cmp(&a.score)
            .then_with(|| a.slot.0.cmp(&b.slot.0))
    };
    if hits.len() > candidate_k {
        let nth = candidate_k.saturating_sub(1);
        hits.select_nth_unstable_by(nth, cmp);
        hits.truncate(candidate_k);
    }
    hits.sort_unstable_by(cmp);

    SignalOutput { hits, degraded }
}

/// Textsignal (BM25) ausschließlich über `scope.allowed` (`D-100`, `I-ENG-8`).
///
/// Sowohl `N` (Dokumentanzahl), `avgdl` (durchschnittliche Dokumentlänge) als auch
/// `df(t)` (Dokumentfrequenz je Query-Term) werden **ausschließlich** über die Slots
/// in `scope.allowed` berechnet. Dadurch liefern Korpora, die sich nur in für den
/// Principal unzugänglichen Dokumenten unterscheiden, bitgleiche Scores (`I-ENG-8`).
pub fn run_text_signal(
    scope: &QueryScope,
    query_text: Option<&str>,
    candidate_k: usize,
) -> SignalOutput {
    let Some(q_text) = query_text else {
        return SignalOutput {
            hits: Vec::new(),
            degraded: false,
        };
    };
    let q_tokens = tokenize_deterministic(q_text);
    if q_tokens.is_empty() || candidate_k == 0 || scope.allowed.is_empty() {
        return SignalOutput {
            hits: Vec::new(),
            degraded: false,
        };
    }

    // Deduplizierte Query-Terme in deterministischer Reihenfolge.
    let mut unique_q_terms: Vec<&str> = q_tokens.iter().map(|s| s.as_str()).collect();
    unique_q_terms.sort_unstable();
    unique_q_terms.dedup();

    let state = scope.view.state.read();

    // Statistik strikt über `scope.allowed` (I-ENG-8).
    let mut n_docs: u64 = 0;
    let mut total_len: u64 = 0;
    let mut df: BTreeMap<&str, u64> = BTreeMap::new();

    for slot_id in scope.allowed.iter() {
        let slot = ChunkSlot(slot_id);
        if let Some(tokens) = state.text_tail.get(&slot) {
            n_docs += 1;
            total_len += tokens.len() as u64;
            for &term in &unique_q_terms {
                if tokens.iter().any(|t| t == term) {
                    *df.entry(term).or_insert(0) += 1;
                }
            }
        }
    }

    if n_docs == 0 {
        return SignalOutput {
            hits: Vec::new(),
            degraded: false,
        };
    }

    let avgdl = (total_len as f64) / (n_docs as f64);
    let k1 = 1.2_f64;
    let b = 0.75_f64;

    let mut hits: Vec<SignalHit> = Vec::new();
    for slot_id in scope.allowed.iter() {
        let slot = ChunkSlot(slot_id);
        let Some(tokens) = state.text_tail.get(&slot) else {
            continue;
        };
        let dl = tokens.len() as f64;
        let mut score = 0.0_f64;
        for &term in &unique_q_terms {
            let tf = tokens.iter().filter(|t| t.as_str() == term).count() as f64;
            if tf == 0.0 {
                continue;
            }
            let df_t = df.get(term).copied().unwrap_or(0) as f64;
            let idf = (((n_docs as f64) - df_t + 0.5) / (df_t + 0.5) + 1.0).ln();
            let num = tf * (k1 + 1.0);
            let den = tf + k1 * (1.0 - b + b * (dl / avgdl.max(1e-9)));
            score += idf * (num / den);
        }
        if score > 0.0 {
            hits.push(SignalHit { slot, score });
        }
    }

    let cmp = |a: &SignalHit, b: &SignalHit| {
        b.score
            .total_cmp(&a.score)
            .then_with(|| a.slot.0.cmp(&b.slot.0))
    };
    if hits.len() > candidate_k {
        let nth = candidate_k.saturating_sub(1);
        hits.select_nth_unstable_by(nth, cmp);
        hits.truncate(candidate_k);
    }
    hits.sort_unstable_by(cmp);

    SignalOutput {
        hits,
        degraded: false,
    }
}

fn similarity_score(a: &[f32], b: &[f32], metric: DistanceMetric) -> f64 {
    match metric {
        DistanceMetric::Cosine => {
            let mut dot = 0.0_f64;
            let mut na = 0.0_f64;
            let mut nb = 0.0_f64;
            for (&x, &y) in a.iter().zip(b.iter()) {
                let xf = f64::from(x);
                let yf = f64::from(y);
                dot += xf * yf;
                na += xf * xf;
                nb += yf * yf;
            }
            let denom = (na.sqrt() * nb.sqrt()).max(1e-12);
            dot / denom
        }
        DistanceMetric::DotProduct => a
            .iter()
            .zip(b.iter())
            .map(|(&x, &y)| f64::from(x) * f64::from(y))
            .sum(),
        DistanceMetric::Euclidean => {
            let dist_sq: f64 = a
                .iter()
                .zip(b.iter())
                .map(|(&x, &y)| {
                    let d = f64::from(x) - f64::from(y);
                    d * d
                })
                .sum();
            -dist_sq.sqrt()
        }
        _ => 0.0,
    }
}
