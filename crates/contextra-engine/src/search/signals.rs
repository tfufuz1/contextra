//! # Modul: search::signals
//!
//! **Zweck:** Synchrone Suchsignale (`VectorSignal`, `TextSignal`) über `&QueryScope`
//! mit paralleler Ausführung über `rayon::join` (`AP-5`, `AP-7`, `D-72`, `D-100`, `I-ENG-8`).

use contextra_text::tail::PostingSource;
use contextra_text::{analyze_query, Bm25Params, LOCAL_MAX_SEARCH_K};
use contextra_vector::index::SearchRequest;

use crate::apply::views::analyzer_config;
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
    crate::compute_pool::join(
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
    // Geschrieben wird nur bei offenem Arbeitsstand, sonst laufen Suchen nebeneinander
    // (ein `upgradable_read` ließe immer nur eine zu).
    let dirty = scope.view.state.read().vectors.is_dirty();
    if dirty {
        scope.view.state.write().vectors.publish();
    }
    let (reader, searchable) = {
        let state = scope.view.state.read();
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
        Err(e) => {
            tracing::warn!(error = %e, "Vektorsignal übersprungen, Anfrage ungültig");
            return SignalOutput {
                hits: Vec::new(),
                degraded: true,
            };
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
    run_text_signal_stoppable(scope, query_text, candidate_k, &|| false)
}

/// Kooperativ abbrechbares Textsignal (`B-719`, `B-403`, `D-204`).
///
/// Übergibt `should_stop` an `contextra_text::search::search_stoppable`. Wurde die
/// Bewertung vorzeitig beendet, trägt der Rückgabewert `degraded = true`.
pub fn run_text_signal_stoppable(
    scope: &QueryScope,
    query_text: Option<&str>,
    candidate_k: usize,
    should_stop: &dyn Fn() -> bool,
) -> SignalOutput {
    run_text_signal_on_view(
        &scope.view,
        &scope.allowed,
        query_text,
        candidate_k,
        should_stop,
    )
}

fn run_text_signal_on_view(
    view: &crate::apply::views::CollectionView,
    allowed: &roaring::RoaringBitmap,
    query_text: Option<&str>,
    candidate_k: usize,
    should_stop: &dyn Fn() -> bool,
) -> SignalOutput {
    let Some(q_text) = query_text else {
        return SignalOutput {
            hits: Vec::new(),
            degraded: false,
        };
    };
    let empty = |degraded| SignalOutput {
        hits: Vec::new(),
        degraded,
    };
    if candidate_k == 0 || allowed.is_empty() {
        return empty(false);
    }
    let Ok(terms) = analyze_query(q_text, &analyzer_config()) else {
        return empty(true);
    };

    let state = view.state.read();
    let two_sources: [&dyn PostingSource; 2];
    let one_source: [&dyn PostingSource; 1];
    let sources: &[&dyn PostingSource] = if let Some(ref seg) = state.text.segments {
        two_sources = [seg, &state.text.tail];
        &two_sources
    } else {
        one_source = [&state.text.tail];
        &one_source
    };
    // Statistik strikt über `allowed` (I-ENG-8), mit O(1)-/Differenz-Schnellpfad (S4c).
    let stats = state.text.stats_over(allowed);
    if terms.is_empty() || stats.n == 0 {
        return empty(false);
    }
    // `PS §6.2`: k1 = 1,2 und b = 0,75.
    let params = Bm25Params { k1: 1.2, b: 0.75 };
    let k = candidate_k.min(LOCAL_MAX_SEARCH_K);
    match contextra_text::search::search_stoppable(
        sources,
        &terms,
        allowed,
        &stats,
        &params,
        k,
        should_stop,
    ) {
        Ok((hits, truncated)) => SignalOutput {
            hits: hits
                .into_iter()
                .map(|h| SignalHit {
                    slot: h.slot,
                    score: h.score,
                })
                .collect(),
            degraded: truncated,
        },
        Err(_) => empty(true),
    }
}

#[cfg(test)]
#[allow(clippy::unwrap_used)]
mod stoppable_tests {
    use super::*;
    use crate::apply::views::CollectionView;
    use contextra_types::{CatalogColId, ChunkSlot, GenerationId, TenantId};
    use roaring::RoaringBitmap;

    #[test]
    fn b719_text_signal_stoppable_bricht_kooperativ_ab() {
        let view = CollectionView::new(TenantId::SYSTEM, CatalogColId(1), GenerationId(0));
        let mut allowed = RoaringBitmap::new();
        {
            let mut st = view.state.write();
            for i in 0u32..80 {
                st.text
                    .insert(ChunkSlot(i), &format!("contextra retrieval test {i}"))
                    .unwrap();
                allowed.insert(i);
            }
        }

        let full =
            run_text_signal_on_view(&view, &allowed, Some("contextra retrieval"), 10, &|| false);
        assert!(!full.degraded);
        assert_eq!(full.hits.len(), 10);

        let stopped =
            run_text_signal_on_view(&view, &allowed, Some("contextra retrieval"), 10, &|| true);
        assert!(
            stopped.degraded,
            "sofortiges should_stop muss degraded = true melden"
        );
    }
}
