//! BM25 über mehrere [`PostingSource`]s, Statistik aus `allowed` (D-100).
//!
//! Dokumentweise per k-Wege-Merge. Die Summanden eines Slots folgen der Byte-Reihenfolge der
//! Terme, unabhängig von der Aufteilung in Quellen (I-TXT-6). Ein Slot liegt in einer Quelle;
//! liegt er in mehreren (Replay), zählt je Term nur die erste.

use std::cmp::{Ordering, Reverse};
use std::collections::BinaryHeap;
use std::iter::Peekable;

use contextra_types::ChunkSlot;
use roaring::RoaringBitmap;

use crate::analyzer::Term;
use crate::error::{Result, TextError};
use crate::tail::{PostingCursor, PostingSource};

/// Obergrenze für `k` in [`search`]; bewusst größer als der API-Vertrag
/// `contextra_types::MAX_SEARCH_K` (1.000), weil der Aufrufer Fusionsfenster abfragt (B-409).
pub const LOCAL_MAX_SEARCH_K: usize = 10_000;

/// Obergrenze für `k1`: Weit darüber laufen Zähler und Nenner über, die Werte werden `NaN`.
const MAX_K1: f64 = 1e6;

/// BM25-Parameter.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Bm25Params {
    /// Sättigung der Termhäufigkeit.
    pub k1: f64,
    /// Gewicht der Längennormierung in `[0, 1]`.
    pub b: f64,
}

impl Default for Bm25Params {
    fn default() -> Self {
        Self { k1: 1.2, b: 0.75 }
    }
}

/// Korpusgröße und Gesamtlänge, auf die sich IDF und `avgdl` beziehen.
#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct CorpusStats {
    /// Zahl der Dokumente.
    pub n: u64,
    /// Summe der Dokumentlängen.
    pub total_len: u64,
}

impl CorpusStats {
    /// Exakte Statistik über `allowed`; O(`allowed`). Slots ohne Text zählen nicht.
    pub fn over(allowed: &RoaringBitmap, sources: &[&dyn PostingSource]) -> Self {
        let mut stats = Self::default();
        for slot in allowed {
            let len = sources.iter().find_map(|s| s.doc_len(ChunkSlot(slot)));
            if let Some(len) = len {
                stats.add(len);
            }
        }
        stats
    }

    pub(crate) fn add(&mut self, len: u32) {
        self.n = self.n.saturating_add(1);
        self.total_len = self.total_len.saturating_add(u64::from(len));
    }
}

/// Ein Treffer.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct SlotHit {
    /// Chunk-Slot.
    pub slot: ChunkSlot,
    /// BM25-Wert.
    pub score: f64,
}

/// Rangordnung: „größer“ heißt besser (höherer Wert, bei Gleichstand kleinerer Slot).
#[derive(Debug)]
struct Ranked(SlotHit);

impl Ord for Ranked {
    fn cmp(&self, other: &Self) -> Ordering {
        self.0
            .score
            .total_cmp(&other.0.score)
            .then_with(|| other.0.slot.cmp(&self.0.slot))
    }
}
impl PartialOrd for Ranked {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}
impl PartialEq for Ranked {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}
impl Eq for Ranked {}

/// Die Cursor eines Terms über alle Quellen, als ein sortierter, erlaubter Strom.
struct TermStream<'a> {
    cursors: Vec<(usize, Peekable<PostingCursor<'a>>)>,
}

impl<'a> TermStream<'a> {
    fn new(sources: &[&'a dyn PostingSource], term: &Term) -> Self {
        let cursors = sources
            .iter()
            .enumerate()
            .filter_map(|(i, s)| s.postings(term).map(|c| (i, c.peekable())))
            .collect();
        Self { cursors }
    }

    fn head(&mut self, allowed: &RoaringBitmap) -> Option<ChunkSlot> {
        self.cursors
            .iter_mut()
            .filter_map(|(_, c)| {
                while c.next_if(|(slot, _)| !allowed.contains(slot.0)).is_some() {}
                c.peek().map(|&(slot, _)| slot)
            })
            .min()
    }

    /// Verbraucht `slot` in allen Cursorn; liefert Quelle und `tf` der ersten.
    fn take(&mut self, slot: ChunkSlot) -> Option<(usize, u32)> {
        let mut found = None;
        for (source, cursor) in &mut self.cursors {
            if let Some((_, tf)) = cursor.next_if(|&(s, _)| s == slot) {
                found = found.or(Some((*source, tf)));
            }
        }
        found
    }
}

/// Die `k` besten erlaubten Slots, Wert absteigend, Slot aufsteigend.
///
/// `stats` muss zu `allowed` passen ([`CorpusStats::over`] oder, wenn `allowed` alle
/// sichtbaren Slots enthält, die Zähler des Aufrufers).
///
/// # Errors
/// [`TextError::InvalidInput`] bei `k` außerhalb `1..=LOCAL_MAX_SEARCH_K` oder ungültigen
/// Parametern; [`TextError::Corrupt`], wenn eine Quelle zu einem Posting keine Länge kennt.
pub fn search(
    sources: &[&dyn PostingSource],
    query: &[Term],
    allowed: &RoaringBitmap,
    stats: &CorpusStats,
    params: &Bm25Params,
    k: usize,
) -> Result<Vec<SlotHit>> {
    let (hits, _gekuerzt) = search_stoppable(sources, query, allowed, stats, params, k, &|| false)?;
    Ok(hits)
}

/// Taktung der Abbruchprüfung: `should_stop` wird nach je `DEADLINE_CHECK_STRIDE` (64, `D-204`)
/// bearbeiteten Kandidaten gefragt.
const STOP_TAKT: u64 = contextra_types::DEADLINE_CHECK_STRIDE as u64;

/// Wie [`search`], prüft aber `should_stop` alle [`STOP_TAKT`] Kandidaten und bricht dann ab.
///
/// Liefert `(Treffer, gekürzt)`. `gekürzt` ist wahr, wenn `should_stop` die Suche beendet hat;
/// die Treffer sind dann die bis dahin besten. Bricht der Aufruf schon in der Sammelphase ab,
/// sind die Treffer leer, weil noch nicht bewertet wurde.
///
/// # Errors
/// Wie [`search`].
pub fn search_stoppable(
    sources: &[&dyn PostingSource],
    query: &[Term],
    allowed: &RoaringBitmap,
    stats: &CorpusStats,
    params: &Bm25Params,
    k: usize,
    should_stop: &dyn Fn() -> bool,
) -> Result<(Vec<SlotHit>, bool)> {
    if k == 0 || k > LOCAL_MAX_SEARCH_K {
        return Err(TextError::InvalidInput(format!(
            "k muss zwischen 1 und {LOCAL_MAX_SEARCH_K} liegen, ist {k}"
        )));
    }
    let Bm25Params { k1, b } = *params;
    // `contains` ist für NaN falsch, ein eigener Endlichkeitstest entfällt.
    if !((0.0..=MAX_K1).contains(&k1) && (0.0..=1.0).contains(&b)) {
        return Err(TextError::InvalidInput(format!(
            "ungültige BM25-Parameter k1={k1}, b={b}"
        )));
    }
    let mut terms: Vec<&Term> = query.iter().collect();
    terms.sort_unstable();
    terms.dedup();

    let avgdl = if stats.n == 0 || stats.total_len == 0 {
        1.0
    } else {
        stats.total_len as f64 / stats.n as f64
    };
    struct TermPosting {
        slot: u32,
        source: usize,
        tf: u32,
    }
    let mut term_hits: Vec<(f64, Vec<TermPosting>)> = Vec::with_capacity(terms.len());
    let mut geprueft: u64 = 0;
    for term in terms {
        let mut stream = TermStream::new(sources, term);
        let mut entries = Vec::new();
        while let Some(slot) = stream.head(allowed) {
            if stop_nach_kandidat(&mut geprueft, should_stop) {
                return Ok((Vec::new(), true));
            }
            if let Some((source, tf)) = stream.take(slot) {
                entries.push(TermPosting {
                    slot: slot.0,
                    source,
                    tf,
                });
            }
        }
        if entries.is_empty() {
            continue;
        }
        let df = entries.len() as u64;
        let n = stats.n.max(df) as f64;
        let df = df as f64;
        let idf = (1.0 + (n - df + 0.5) / (df + 0.5)).ln();
        term_hits.push((idf, entries));
    }

    let mut cursors: Vec<usize> = vec![0; term_hits.len()];
    let mut top: BinaryHeap<Reverse<Ranked>> = BinaryHeap::with_capacity(k.saturating_add(1));
    let mut gekuerzt = false;
    while let Some(min_slot) = term_hits
        .iter()
        .zip(&cursors)
        .filter_map(|((_, entries), &pos)| entries.get(pos).map(|e| e.slot))
        .min()
    {
        if stop_nach_kandidat(&mut geprueft, should_stop) {
            gekuerzt = true;
            break;
        }
        let slot = ChunkSlot(min_slot);
        let mut score = 0.0;
        for ((idf, entries), pos) in term_hits.iter().zip(&mut cursors) {
            let Some(entry) = entries.get(*pos) else {
                continue;
            };
            if entry.slot != min_slot {
                continue;
            }
            *pos += 1;
            let len = sources
                .get(entry.source)
                .and_then(|s| s.doc_len(slot))
                .ok_or(TextError::Corrupt("Posting ohne Dokumentlänge"))?;
            let tf = f64::from(entry.tf);
            let norm = 1.0 - b + b * f64::from(len) / avgdl;
            score += *idf * (tf * (k1 + 1.0)) / (tf + k1 * norm);
        }
        top.push(Reverse(Ranked(SlotHit { slot, score })));
        if top.len() > k {
            top.pop();
        }
    }
    // `into_sorted_vec` sortiert aufsteigend nach `Reverse`, also beste zuerst.
    let hits: Vec<SlotHit> = top
        .into_sorted_vec()
        .into_iter()
        .map(|Reverse(Ranked(hit))| hit)
        .collect();
    Ok((hits, gekuerzt))
}

/// Zählt einen bearbeiteten Kandidaten. Wahr, wenn die Suche jetzt abbrechen soll.
fn stop_nach_kandidat(geprueft: &mut u64, should_stop: &dyn Fn() -> bool) -> bool {
    *geprueft = geprueft.saturating_add(1);
    *geprueft % STOP_TAKT == 0 && should_stop()
}

#[cfg(test)]
#[allow(clippy::unwrap_used)] // Testmodul: gezielte Assertions über Proptest-Eingaben
mod tests {
    use super::*;
    use crate::analyzer::{analyze, Analysis, AnalyzerConfig};
    use crate::tail::{TextTail, TextTailLimits};
    use proptest::prelude::*;

    /// Eingefrorene Referenzimplementierung (Zweifachdurchlauf) für Bitgleichheitsprüfungen (SPEC-HO B1).
    fn search_reference(
        sources: &[&dyn PostingSource],
        query: &[Term],
        allowed: &RoaringBitmap,
        stats: &CorpusStats,
        params: &Bm25Params,
        k: usize,
    ) -> Result<Vec<SlotHit>> {
        if k == 0 || k > LOCAL_MAX_SEARCH_K {
            return Err(TextError::InvalidInput(format!(
                "k muss zwischen 1 und {LOCAL_MAX_SEARCH_K} liegen, ist {k}"
            )));
        }
        let Bm25Params { k1, b } = *params;
        if !(k1.is_finite() && k1 >= 0.0 && (0.0..=1.0).contains(&b)) {
            return Err(TextError::InvalidInput(format!(
                "ungültige BM25-Parameter k1={k1}, b={b}"
            )));
        }
        let mut terms: Vec<&Term> = query.iter().collect();
        terms.sort_unstable();
        terms.dedup();

        let avgdl = if stats.n == 0 || stats.total_len == 0 {
            1.0
        } else {
            stats.total_len as f64 / stats.n as f64
        };
        let mut streams: Vec<(f64, TermStream<'_>)> = Vec::with_capacity(terms.len());
        for term in terms {
            let mut counting = TermStream::new(sources, term);
            let mut df = 0u64;
            while let Some(slot) = counting.head(allowed) {
                counting.take(slot);
                df += 1;
            }
            if df == 0 {
                continue;
            }
            let n = stats.n.max(df) as f64;
            let df = df as f64;
            let idf = (1.0 + (n - df + 0.5) / (df + 0.5)).ln();
            streams.push((idf, TermStream::new(sources, term)));
        }

        let mut top: BinaryHeap<Reverse<Ranked>> = BinaryHeap::with_capacity(k.saturating_add(1));
        while let Some(slot) = streams
            .iter_mut()
            .filter_map(|(_, s)| s.head(allowed))
            .min()
        {
            let mut score = 0.0;
            for (idf, stream) in &mut streams {
                let Some((source, tf)) = stream.take(slot) else {
                    continue;
                };
                let len = sources
                    .get(source)
                    .and_then(|s| s.doc_len(slot))
                    .ok_or(TextError::Corrupt("Posting ohne Dokumentlänge"))?;
                let tf = f64::from(tf);
                let norm = 1.0 - b + b * f64::from(len) / avgdl;
                score += *idf * (tf * (k1 + 1.0)) / (tf + k1 * norm);
            }
            top.push(Reverse(Ranked(SlotHit { slot, score })));
            if top.len() > k {
                top.pop();
            }
        }
        Ok(top
            .into_sorted_vec()
            .into_iter()
            .map(|Reverse(Ranked(hit))| hit)
            .collect())
    }

    proptest! {
        /// S4b / SPEC-HO B1: Einzeldurchlauf liefert bitgleiche Scores zu `search_reference`.
        #[test]
        fn search_gleicht_referenz_bitgenau(
            docs in prop::collection::vec((0u32..40, prop::collection::vec(0usize..6, 1..8)), 1..30),
            allowed_mask in prop::collection::vec(0u32..40, 0..30),
            query_idx in prop::collection::vec(0usize..6, 1..5),
            k in 1usize..15,
        ) {
            let vocab = ["alpha", "beta", "gamma", "delta", "epsilon", "zeta"];
            let cfg = AnalyzerConfig::default();
            let mut tail_a = TextTail::new(TextTailLimits::default());
            let mut tail_b = TextTail::new(TextTailLimits::default());
            let mut analysis = Analysis::default();

            for (i, (slot, words)) in docs.into_iter().enumerate() {
                let text: String = words
                    .into_iter()
                    .map(|idx| vocab.get(idx).copied().unwrap_or("alpha"))
                    .collect::<Vec<_>>()
                    .join(" ");
                analyze(&text, &cfg, &mut analysis).unwrap();
                let target = if i % 2 == 0 { &mut tail_a } else { &mut tail_b };
                let _ = target.insert(ChunkSlot(slot), &analysis);
            }
            let allowed: RoaringBitmap = allowed_mask.into_iter().collect();
            let sources: [&dyn PostingSource; 2] = [&tail_a, &tail_b];
            let stats = CorpusStats::over(&allowed, &sources);
            let q_text: String = query_idx
                .into_iter()
                .map(|idx| vocab.get(idx).copied().unwrap_or("alpha"))
                .collect::<Vec<_>>()
                .join(" ");
            let q = crate::analyzer::analyze_query(&q_text, &cfg).unwrap();
            let params = Bm25Params::default();

            let got = search(&sources, &q, &allowed, &stats, &params, k).unwrap();
            let expected = search_reference(&sources, &q, &allowed, &stats, &params, k).unwrap();
            prop_assert_eq!(got.len(), expected.len());
            for (g, e) in got.iter().zip(&expected) {
                prop_assert_eq!(g.slot, e.slot);
                prop_assert_eq!(g.score.to_bits(), e.score.to_bits());
            }
        }
    }

    /// B-403 / D-204: `should_stop` wird alle 64 Kandidaten geprüft und bricht ab.
    #[test]
    fn abbruch_prueft_alle_64_kandidaten() {
        let cfg = AnalyzerConfig::default();
        let mut tail = TextTail::new(TextTailLimits::default());
        let mut analysis = Analysis::default();
        for slot in 0..600u32 {
            analyze("alpha beta", &cfg, &mut analysis).unwrap();
            tail.insert(ChunkSlot(slot), &analysis).unwrap();
        }
        let allowed: RoaringBitmap = (0..600u32).collect();
        let sources: [&dyn PostingSource; 1] = [&tail];
        let stats = CorpusStats::over(&allowed, &sources);
        let q = crate::analyzer::analyze_query("alpha", &cfg).unwrap();
        let params = Bm25Params::default();

        // Ohne Abbruch: gleiches Ergebnis wie `search`, mindestens neun Prüfungen (bei 64, 128, …).
        let aufrufe = std::cell::Cell::new(0u32);
        let nie = || {
            aufrufe.set(aufrufe.get() + 1);
            false
        };
        let (voll, gekuerzt) =
            search_stoppable(&sources, &q, &allowed, &stats, &params, 5, &nie).unwrap();
        assert!(!gekuerzt);
        assert!(aufrufe.get() >= 9, "Prüfungen: {}", aufrufe.get());
        let referenz = search(&sources, &q, &allowed, &stats, &params, 5).unwrap();
        assert_eq!(voll, referenz);

        // Sofortiger Abbruch: erste Prüfung bei Kandidat 64, danach kein weiterer Aufruf.
        let aufrufe = std::cell::Cell::new(0u32);
        let immer = || {
            aufrufe.set(aufrufe.get() + 1);
            true
        };
        let (teil, gekuerzt) =
            search_stoppable(&sources, &q, &allowed, &stats, &params, 5, &immer).unwrap();
        assert!(gekuerzt);
        assert_eq!(aufrufe.get(), 1);
        assert!(teil.len() <= 5);
    }

    /// B-409: Die Engine fragt ein Vielfaches von `k` ab (Fusionsfenster). Das darf über der
    /// API-Grenze `MAX_SEARCH_K` liegen, sonst fällt das Textsignal weg.
    #[test]
    fn kandidatenfenster_ueber_der_api_grenze_liefert_treffer() {
        let cfg = AnalyzerConfig::default();
        let mut tail = TextTail::new(TextTailLimits::default());
        let mut analysis = Analysis::default();
        analyze("alpha", &cfg, &mut analysis).unwrap();
        tail.insert(ChunkSlot(0), &analysis).unwrap();
        let allowed: RoaringBitmap = [0u32].into_iter().collect();
        let sources: [&dyn PostingSource; 1] = [&tail];
        let stats = CorpusStats::over(&allowed, &sources);
        let q = crate::analyzer::analyze_query("alpha", &cfg).unwrap();
        let params = Bm25Params::default();
        let hits = search(&sources, &q, &allowed, &stats, &params, 4_000).unwrap();
        assert_eq!(hits.len(), 1);
        for k in [0, LOCAL_MAX_SEARCH_K + 1] {
            assert!(
                search(&sources, &q, &allowed, &stats, &params, k).is_err(),
                "k={k}"
            );
        }
    }
}
