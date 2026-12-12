//! # Modul: search::signals
//!
//! **Zweck:** Synchrone Suchsignale (`VectorSignal`, `TextSignal`) über `&QueryScope`
//! mit paralleler Ausführung über `rayon::join` (`AP-5`, `AP-7`, `D-72`, `D-100`, `I-ENG-8`).

use std::collections::BTreeMap;

use contextra_types::ChunkSlot;
use contextra_vector::index::SearchRequest;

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

    // Leser und Sichtbarkeitsmenge unter kurzem Lock holen; die Suche selbst läuft ohne Lock.
    let (reader, searchable) = {
        let mut state = scope.view.state.upgradable_read();
        if state.vectors.is_dirty() {
            state.with_upgraded(|st| st.vectors.publish());
        }
        (state.vectors.reader(), &scope.allowed & &state.has_vector)
    };
    let degraded = searchable.len() < scope.allowed.len();

    if searchable.is_empty() {
        return SignalOutput {
            hits: Vec::new(),
            degraded,
        };
    }

    // ef_search großzügig: die Kandidaten werden danach fusioniert, Recall geht vor Latenz.
    let request = SearchRequest::new(q, candidate_k, &searchable)
        .with_ef(contextra_vector::recommended_ef(candidate_k));
    let hits = match reader.search(&request) {
        Ok(found) => found
            .into_iter()
            .map(|(slot, distance)| SignalHit {
                slot,
                // Kosinusdistanz → Ähnlichkeit; größer ist besser (wie das Textsignal).
                score: 1.0 - f64::from(distance),
            })
            .collect(),
        // Falsche Dimension oder ungültiger Vektor: kein Treffer, Signal als degradiert melden.
        Err(_) => {
            return SignalOutput {
                hits: Vec::new(),
                degraded: true,
            }
        }
    };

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
    let text = &state.text_tail;

    // Statistik strikt über `scope.allowed` (I-ENG-8): Dokumentzahl und Länge aus dem dichten
    // Längenfeld, Dokumentfrequenz aus den Postings der Query-Terme (nicht aus allen Dokumenten).
    let mut n_docs: u64 = 0;
    let mut total_len: u64 = 0;
    for slot_id in scope.allowed.iter() {
        if let Some(len) = text.len_of(slot_id) {
            n_docs += 1;
            total_len += u64::from(len);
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

    // Je Term: erlaubte Postings; Punktzahl je Slot in Term-Reihenfolge addiert (deterministisch).
    let mut acc: BTreeMap<u32, f64> = BTreeMap::new();
    for &term in &unique_q_terms {
        let allowed_postings: Vec<(u32, u32)> = text
            .postings(term)
            .iter()
            .copied()
            .filter(|&(slot, _)| scope.allowed.contains(slot))
            .collect();
        if allowed_postings.is_empty() {
            continue;
        }
        let df_t = allowed_postings.len() as f64;
        let idf = (((n_docs as f64) - df_t + 0.5) / (df_t + 0.5) + 1.0).ln();
        for (slot, tf) in allowed_postings {
            let Some(len) = text.len_of(slot) else {
                continue;
            };
            let tf = f64::from(tf);
            let dl = f64::from(len);
            let num = tf * (k1 + 1.0);
            let den = tf + k1 * (1.0 - b + b * (dl / avgdl.max(1e-9)));
            *acc.entry(slot).or_insert(0.0) += idf * (num / den);
        }
    }
    let mut hits: Vec<SignalHit> = acc
        .into_iter()
        .filter(|&(_, score)| score > 0.0)
        .map(|(slot, score)| SignalHit {
            slot: ChunkSlot(slot),
            score,
        })
        .collect();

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
