// FILE-CONTEXT: Block-Max WAND (Weak-AND) BM25 Query Execution Engine (IP-10).
// ZWECK: Multi-Term Query-Traversierung mit Block-Maximalwert-Pruning und dynamic thresholding.
// INVARIANTEN: Zero-Panic Doctrine, Safe Optimization (Ergebnisse identisch zu Full-Scan), MVCC & Tombstone Isolation.

//! Block-Max WAND (Weak AND) Algorithmus für performante Multi-Term BM25-Suchen.
//!
//! # Ring-Zuordnung
//! Ring 0 (Kern).
//!
//! # Funktionsweise
//! WAND vermeidet das vollständige Berechnen von BM25-Scores für alle Dokumente,
//! indem anhand vorberechneter Obergrenzen (`term_max_score` und `block_max_scores`)
//! Terme und Dokumentblöcke dynamisch übersprungen werden, deren potentieller
//! Maximalscore den aktuellen Schwellenwert der Top-K-Treffer nicht übersteigen kann.

use crate::bm25::score_term;
use crate::posting_list::{
    DocIdRaw, Posting, PostingBlockInfo, PostingBlocks, PostingList, BLOCK_SIZE,
};
use contextra_ports::StorageEngine;
use contextra_types::{ContextraError, DocId, Result, DEADLINE_CHECK_STRIDE, MAX_SEARCH_K};
use std::collections::{BTreeMap, BinaryHeap};
use std::sync::Arc;

// ANCHOR[contextra-text:WAND-001]
/// Interner BM25-Kandidat für die Top-K-Min-Heap-Verwaltung.
struct Bm25Candidate {
    doc_id: DocId,
    score: f32,
}

impl PartialEq for Bm25Candidate {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == std::cmp::Ordering::Equal
    }
}

impl Eq for Bm25Candidate {}

impl Ord for Bm25Candidate {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        // Min-heap for Top-K: worst candidate (lowest score, highest DocId) at peak
        other
            .score
            .partial_cmp(&self.score)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| self.doc_id.cmp(&other.doc_id))
    }
}

impl PartialOrd for Bm25Candidate {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.cmp(other))
    }
}

/// Verlustfreie Verbreiterung auf den Schlüssel-Typ `u128`.
fn widen(raw: crate::posting_list::DocIdRaw) -> u128 {
    raw.into()
}

// ANCHOR[contextra-text:WAND-002]
/// Begrenzter Min-Heap zur effizienten Verwaltung der K besten Treffer.
pub struct BoundedTopK {
    heap: BinaryHeap<Bm25Candidate>,
    capacity: usize,
}

impl BoundedTopK {
    // ANCHOR[contextra-text:WAND-003]
    /// Erzeugt einen neuen `BoundedTopK`-Puffer mit maximaler Kapazität (`MAX_SEARCH_K`).
    pub fn new(capacity: usize) -> Self {
        let capacity = capacity.min(MAX_SEARCH_K);
        Self {
            heap: BinaryHeap::with_capacity(capacity.saturating_add(1)),
            capacity,
        }
    }

    // ANCHOR[contextra-text:WAND-004]
    /// Fügt einen neuen Kandidaten ein, wenn er besser als der schlechteste bisherige Treffer ist.
    pub fn push(&mut self, doc_id: DocId, score: f32) {
        if self.capacity == 0 {
            return;
        }
        let candidate = Bm25Candidate { doc_id, score };
        if self.heap.len() < self.capacity {
            self.heap.push(candidate);
        } else if let Some(worst) = self.heap.peek() {
            if candidate < *worst {
                self.heap.pop();
                self.heap.push(candidate);
            }
        }
    }

    // ANCHOR[contextra-text:WAND-005]
    /// Liefert den aktuellen Minimal-Score (Schwelle), den ein Kandidat übertreffen muss.
    pub fn min_threshold(&self) -> f32 {
        if self.heap.len() < self.capacity {
            0.0
        } else {
            self.heap.peek().map(|c| c.score).unwrap_or(0.0)
        }
    }

    // ANCHOR[contextra-text:WAND-006]
    /// Konvertiert den Heap in einen nach Relevanz absteigend sortierten Ergebnisvektor.
    pub fn into_sorted_vec(self) -> Vec<(DocId, f32)> {
        self.heap
            .into_sorted_vec()
            .into_iter()
            .map(|c| (c.doc_id, c.score))
            .collect()
    }
}

/// Represents an active query term cursor during WAND traversal.
struct TermCursor {
    term: String,
    posting_list: Arc<PostingList>,
    df: u32,
    cursor: usize,
    /// Precomputed global maximum term score upper bound.
    term_max_score: f32,
    /// Precomputed block maximum term score upper bounds.
    block_max_scores: Vec<f32>,
}

impl TermCursor {
    fn new(
        term: String,
        posting_list: Arc<PostingList>,
        df: u32,
        total_docs: u32,
        avg_doc_len: f32,
    ) -> Self {
        let blocks = posting_list.blocks();
        let mut block_max_scores = Vec::with_capacity(blocks.len());
        let mut term_max_score = 0.0f32;

        for block in blocks {
            let max_score =
                score_term(block.max_tf, block.min_doc_len, avg_doc_len, df, total_docs);
            if max_score > term_max_score {
                term_max_score = max_score;
            }
            block_max_scores.push(max_score);
        }

        Self {
            term,
            posting_list,
            df,
            cursor: 0,
            term_max_score,
            block_max_scores,
        }
    }

    #[inline]
    fn current_posting(&self) -> Option<&Posting> {
        self.posting_list.as_slice().get(self.cursor)
    }

    #[inline]
    fn current_doc_id(&self) -> Option<DocIdRaw> {
        self.current_posting().map(|p| p.doc_id)
    }

    #[inline]
    fn block_max_score_at_doc_id(&self, doc_id: DocIdRaw) -> f32 {
        let postings = self.posting_list.as_slice();
        if self.cursor >= postings.len() {
            return 0.0;
        }
        // If current cursor doc_id matches target doc_id, return current block max score
        if let Some(p) = postings.get(self.cursor) {
            if p.doc_id == doc_id {
                let block_idx = self.cursor / BLOCK_SIZE;
                return self
                    .block_max_scores
                    .get(block_idx)
                    .copied()
                    .unwrap_or(self.term_max_score);
            }
        }
        // Binary search for doc_id block index
        let blocks = self.posting_list.blocks();
        match blocks.binary_search_by_key(&doc_id, |b| b.max_doc_id) {
            Ok(idx) => self
                .block_max_scores
                .get(idx)
                .copied()
                .unwrap_or(self.term_max_score),
            Err(idx) => {
                if idx < blocks.len() {
                    self.block_max_scores
                        .get(idx)
                        .copied()
                        .unwrap_or(self.term_max_score)
                } else {
                    0.0
                }
            }
        }
    }

    /// Advances cursor to the first posting with `doc_id >= target_doc_id`.
    fn advance_to(&mut self, target_doc_id: DocIdRaw) {
        let postings = self.posting_list.as_slice();
        if self.cursor >= postings.len() {
            return;
        }

        // Skip blocks whose max_doc_id is strictly less than target_doc_id
        let blocks = self.posting_list.blocks();
        let mut block_idx = self.cursor / BLOCK_SIZE;

        while block_idx < blocks.len()
            && blocks
                .get(block_idx)
                .is_some_and(|b| b.max_doc_id < target_doc_id)
        {
            block_idx += 1;
        }

        let new_cursor_start = block_idx * BLOCK_SIZE;
        if new_cursor_start >= postings.len() {
            self.cursor = postings.len();
            return;
        }

        self.cursor = new_cursor_start.max(self.cursor);

        // Binary search within current block / remaining postings
        if let Some(slice) = postings.get(self.cursor..) {
            match slice.binary_search_by_key(&target_doc_id, |p| p.doc_id) {
                Ok(offset) => self.cursor += offset,
                Err(offset) => self.cursor += offset,
            }
        }
    }
}

// ANCHOR[contextra-text:WAND-007]
/// Ergebnis einer Block-Max-WAND-Suche inklusive Top-K-Treffern und Metadaten über evaluierte Dokumente.
#[derive(Debug)]
pub struct WandSearchResult {
    /// Gefundene Trefferdokumente mit Relevanzwert.
    pub results: Vec<(DocId, f32)>,
    /// Anzahl tatsächlich voll berechneter Dokumente (Pruning-Effektivitätsmetrik).
    pub evaluated_docs_count: usize,
}

// ANCHOR[contextra-text:WAND-008]
/// Führt den Block-Max WAND-Algorithmus über speicherresidenten Posting-Listen aus.
///
/// # Ablauf
/// 1. Snapshot-Sequenznummer auflösen und aktive Tombstones vorladen.
/// 2. Cursors für alle Abfrageterme initialisieren und obere Schranken vorberechnen.
/// 3. In einer Schleife:
///    a) Cursors nach aktueller DocId sortieren.
///    b) Pivot-Term auswählen, dessen kumulierter Max-Score die aktuelle Top-K-Schwelle übersteigt.
///    c) Falls Min-DocId == Pivot-DocId: Block-Max-Schranke prüfen, exakten BM25-Score berechnen und in Top-K aufnehmen.
///    d) Andernfalls Cursors zur Pivot-DocId vorspringen lassen (Skip).
// ADR-0015: Block-Max WAND query search signature requires storage, index, and query parameters.
#[allow(clippy::too_many_arguments)]
pub async fn block_max_wand_search<S: StorageEngine>(
    storage: &S,
    terms: &[String],
    resident_index: &crate::posting_list::ResidentPostingIndex,
    prefix_helper: impl Fn(&str) -> Vec<u8>,
    tombstone_key_helper: impl Fn(DocId, &str) -> Vec<u8>,
    doc_len_key_helper: impl Fn(u128) -> Vec<u8>,
    candidate_blocked: impl Fn(DocId) -> bool,
    k: usize,
    max_seq: Option<u64>,
    total_docs: u64,
    avg_doc_len: f32,
) -> Result<WandSearchResult> {
    if terms.is_empty() || k == 0 {
        return Ok(WandSearchResult {
            results: Vec::new(),
            evaluated_docs_count: 0,
        });
    }

    let seq = if let Some(s) = max_seq {
        s
    } else {
        storage.last_seq_no().await?
    };

    // Nur Listen eines aktuellen Snapshots dürfen in den gemeinsamen Cache.
    let cacheable = seq >= storage.last_seq_no().await?;

    let is_latest = max_seq.is_none() || max_seq == Some(u64::MAX);
    let total_docs_u32 = u32::try_from(total_docs).unwrap_or(u32::MAX).max(1);

    let mut doc_len_cache: BTreeMap<DocId, Option<u32>> = BTreeMap::new();
    let mut tbs_cache: BTreeMap<Vec<u8>, bool> = BTreeMap::new();

    // Prefetch active tombstones globally at snapshot `seq` in a single prefix scan
    // Der Schlüssel für Doc 0 mit leerem Term endet auf "tbs:0:"; nur dieses Suffix wird
    // abgeschnitten, Ziffern im Namespace bleiben erhalten (K-003).
    let mut tbs_global_prefix = tombstone_key_helper(DocId::new(0), "");
    if !tbs_global_prefix.ends_with(b"0:") {
        return Err(ContextraError::Storage(
            "Unerwartetes Tombstone-Schlüsselformat".into(),
        ));
    }
    tbs_global_prefix.truncate(tbs_global_prefix.len().saturating_sub(2));
    let active_tbs_entries = storage.scan_prefix_at(&tbs_global_prefix, seq).await?;
    for (tbs_key, _) in &active_tbs_entries {
        tbs_cache.insert(tbs_key.to_vec(), true);
    }

    // Retrieve posting lists for all query terms
    let mut cursors: Vec<TermCursor> = Vec::with_capacity(terms.len());
    for term in terms {
        // Der residente Index zeigt den neuesten Stand; ein älterer Snapshot liest aus dem Store.
        let resident = cacheable.then(|| resident_index.get(term)).flatten();
        let list = match resident {
            Some(l) => l,
            None => {
                let prefix = prefix_helper(term);

                // Construct batch posting list key by replacing "pl:" with "plb:" and stripping trailing ":"
                let mut batch_key = Vec::with_capacity(prefix.len() + 1);
                if let Some(pos) = prefix.windows(3).position(|w| w == b"pl:") {
                    if let Some(prefix_sub) = prefix.get(..pos) {
                        batch_key.extend_from_slice(prefix_sub);
                    }
                    batch_key.extend_from_slice(b"plb:");
                    let remaining = prefix.get(pos.saturating_add(3)..).unwrap_or(&[]);
                    if remaining.ends_with(b":") {
                        if let Some(rem_sub) = remaining.get(..remaining.len().saturating_sub(1)) {
                            batch_key.extend_from_slice(rem_sub);
                        }
                    } else {
                        batch_key.extend_from_slice(remaining);
                    }
                } else {
                    batch_key = prefix.clone();
                }

                let loaded_list = if let Some(bytes) = storage.get_at_seq(&batch_key, seq).await? {
                    Some(PostingList::decode_compact(&bytes)?)
                } else {
                    None
                };

                let plist = match loaded_list {
                    Some(l) => l,
                    None => {
                        let raw_entries = storage.scan_prefix_at(&prefix, seq).await?;
                        let mut postings = Vec::with_capacity(raw_entries.len());
                        for (key, val_bytes) in raw_entries {
                            let suffix_bytes = key.get(prefix.len()..).unwrap_or(&[]);
                            if let Ok(suffix) = std::str::from_utf8(suffix_bytes) {
                                #[expect(
                                    clippy::disallowed_methods,
                                    reason = "D-93/none-is-meaning: kein Dezimal-Suffix heißt fremder Schlüssel, der übersprungen wird"
                                )]
                                let parsed_doc_id = suffix.parse::<u64>().ok();
                                if let Some(doc_id_raw) = parsed_doc_id {
                                    if val_bytes.len() == 4 {
                                        let doc_id = DocId::new(doc_id_raw as _);
                                        let tf_bytes = val_bytes.get(..4).ok_or_else(|| {
                                            ContextraError::Storage(
                                                "Invalid val_bytes length".into(),
                                            )
                                        })?;
                                        let tf = u32::from_le_bytes(tf_bytes.try_into().map_err(
                                            |_| {
                                                ContextraError::Storage(
                                                    "Invalid posting tf length".into(),
                                                )
                                            },
                                        )?);
                                        let dl_key = doc_len_key_helper(widen(doc_id.inner()));
                                        let doc_len = match storage.get_at_seq(&dl_key, seq).await?
                                        {
                                            Some(dl_bytes) if dl_bytes.len() == 4 => {
                                                u32::from_le_bytes(
                                                    (&dl_bytes[..]).try_into().map_err(|_| {
                                                        ContextraError::Storage(
                                                            "Invalid doc_len length".into(),
                                                        )
                                                    })?,
                                                )
                                            }
                                            _ => 0,
                                        };
                                        postings.push(Posting::new(doc_id, tf, doc_len));
                                    }
                                }
                            }
                        }
                        PostingList::new(postings)
                    }
                };

                if cacheable {
                    resident_index.insert_list(term.clone(), plist);
                    match resident_index.get(term) {
                        Some(l) => l,
                        None => Arc::new(PostingList::empty()),
                    }
                } else {
                    Arc::new(plist)
                }
            }
        };

        if !list.is_empty() {
            // Count active tombstones for `term` at snapshot `seq` from pre-cached global tombstones
            let mut term_tbs_count = 0u32;
            for (tbs_key, _) in &active_tbs_entries {
                // {prefix}tbs:{doc_id}:{term}
                let suffix = tbs_key.get(tbs_global_prefix.len()..).unwrap_or(&[]);
                let Some(colon_pos) = suffix.iter().position(|&b| b == b':') else {
                    continue;
                };
                if suffix.get(colon_pos.saturating_add(1)..) != Some(term.as_bytes()) {
                    continue;
                }
                let Some(Ok(doc_id_str)) = suffix.get(..colon_pos).map(std::str::from_utf8) else {
                    continue;
                };
                #[expect(
                    clippy::disallowed_methods,
                    reason = "D-93/none-is-meaning: kein Dezimal-Suffix heißt fremder Schlüssel, der übersprungen wird"
                )]
                let parsed_doc_id = doc_id_str.parse::<u64>().ok();
                if parsed_doc_id.is_some_and(|id| {
                    list.as_slice()
                        .binary_search_by_key(&id, |p| p.doc_id)
                        .is_ok()
                }) {
                    term_tbs_count = term_tbs_count.saturating_add(1);
                }
            }

            let effective_df = u32::try_from(list.len())
                .unwrap_or(u32::MAX)
                .saturating_sub(term_tbs_count);

            if effective_df > 0 {
                cursors.push(TermCursor::new(
                    term.clone(),
                    list,
                    effective_df,
                    total_docs_u32,
                    avg_doc_len,
                ));
            }
        }
    }

    if cursors.is_empty() {
        return Ok(WandSearchResult {
            results: Vec::new(),
            evaluated_docs_count: 0,
        });
    }

    let mut top_k = BoundedTopK::new(k);
    let mut evaluated_docs_count = 0usize;

    loop {
        // Remove exhausted cursors
        cursors.retain(|c| c.current_doc_id().is_some());
        if cursors.is_empty() {
            break;
        }

        // Sort active cursors by current_doc_id ascending
        cursors.sort_by(|a, b| {
            a.current_doc_id()
                .unwrap_or(DocIdRaw::MAX)
                .cmp(&b.current_doc_id().unwrap_or(DocIdRaw::MAX))
                .then_with(|| a.term.cmp(&b.term))
        });

        let threshold = top_k.min_threshold();

        // 1. Pivot selection using conservative global term_max_score
        let mut accum_max_score = 0.0f32;
        let mut pivot_idx = None;

        for (idx, c) in cursors.iter().enumerate() {
            accum_max_score += c.term_max_score;
            if accum_max_score > threshold {
                pivot_idx = Some(idx);
                break;
            }
        }

        let pivot_idx = match pivot_idx {
            Some(idx) => idx,
            None => {
                // Total upper bound of all terms cannot reach threshold -> done!
                break;
            }
        };

        let pivot_doc_id = match cursors.get(pivot_idx).and_then(|c| c.current_doc_id()) {
            Some(id) => id,
            None => break,
        };

        let min_doc_id = match cursors.first().and_then(|c| c.current_doc_id()) {
            Some(id) => id,
            None => break,
        };

        if min_doc_id == pivot_doc_id {
            let doc_id = DocId::new(pivot_doc_id as _);

            if candidate_blocked(doc_id) {
                for c in cursors.iter_mut() {
                    if c.current_doc_id() == Some(pivot_doc_id) {
                        c.advance_to(pivot_doc_id + 1);
                    }
                }
                continue;
            }

            // Check if block max scores at pivot_doc_id still exceed threshold
            let block_max_sum: f32 = cursors
                .iter()
                .filter(|c| c.current_doc_id() == Some(pivot_doc_id))
                .map(|c| c.block_max_score_at_doc_id(pivot_doc_id))
                .sum();

            if top_k.capacity > 0
                && top_k.heap.len() >= top_k.capacity
                && block_max_sum <= threshold
            {
                // Block upper bound cannot beat top_k min_threshold -> advance leading cursors
                for c in cursors.iter_mut() {
                    if c.current_doc_id() == Some(pivot_doc_id) {
                        c.advance_to(pivot_doc_id + 1);
                    }
                }
                continue;
            }

            // MVCC snapshot check for historical queries
            if !is_latest {
                let dl_key = doc_len_key_helper(widen(doc_id.inner()));
                let is_active = match doc_len_cache.get(&doc_id) {
                    Some(opt_len) => opt_len.is_some(),
                    None => match storage.get_at_seq(&dl_key, seq).await? {
                        Some(_) => {
                            let len = cursors
                                .first()
                                .and_then(|c| c.current_posting())
                                .map(|p| p.doc_len);
                            doc_len_cache.insert(doc_id, len);
                            true
                        }
                        None => {
                            doc_len_cache.insert(doc_id, None);
                            false
                        }
                    },
                };
                if !is_active {
                    for c in cursors.iter_mut() {
                        if c.current_doc_id() == Some(pivot_doc_id) {
                            c.advance_to(pivot_doc_id + 1);
                        }
                    }
                    continue;
                }
            }

            // Calculate exact BM25 score across all terms matching pivot_doc_id
            let mut total_score = 0.0f32;
            let mut has_valid_term = false;

            for c in cursors.iter_mut() {
                if c.current_doc_id() == Some(pivot_doc_id) {
                    if let Some(posting) = c.current_posting() {
                        let tbs_key = tombstone_key_helper(doc_id, &c.term);
                        let is_tombstone = match tbs_cache.get(&tbs_key) {
                            Some(&ex) => ex,
                            None => {
                                let ex = storage.get_at_seq(&tbs_key, seq).await?.is_some();
                                tbs_cache.insert(tbs_key.clone(), ex);
                                ex
                            }
                        };

                        let is_posting_valid = if !is_latest {
                            let prefix = prefix_helper(&c.term);
                            let mut key = Vec::with_capacity(prefix.len() + 20);
                            key.extend_from_slice(&prefix);
                            let mut itoa_buf = itoa::Buffer::new();
                            key.extend_from_slice(itoa_buf.format(doc_id.inner()).as_bytes());
                            storage.get_at_seq(&key, seq).await?.is_some()
                        } else {
                            true
                        };

                        if !is_tombstone && is_posting_valid {
                            let score = score_term(
                                posting.tf,
                                posting.doc_len,
                                avg_doc_len,
                                c.df,
                                total_docs_u32,
                            );
                            total_score += score;
                            has_valid_term = true;
                        }
                    }

                    c.advance_to(pivot_doc_id + 1);
                }
            }

            if has_valid_term {
                evaluated_docs_count += 1;
                top_k.push(doc_id, total_score);
            }
        } else {
            // min_doc_id < pivot_doc_id: Advance leading terms towards pivot_doc_id
            for c in cursors.iter_mut() {
                if let Some(cur_id) = c.current_doc_id() {
                    if cur_id < pivot_doc_id {
                        c.advance_to(pivot_doc_id);
                    } else {
                        break;
                    }
                }
            }
        }
    }

    // `into_sorted_vec` liefert absteigende Score-, aufsteigende DocId-Ordnung.
    Ok(WandSearchResult {
        results: top_k.into_sorted_vec(),
        evaluated_docs_count,
    })
}

/// Taktung der Abbruchprüfung: `should_stop` wird alle `DEADLINE_CHECK_STRIDE` (64, `D-204`)
/// bearbeiteten Kandidaten gefragt.
const STOP_TAKT: u64 = DEADLINE_CHECK_STRIDE as u64;

fn stop_nach_kandidat(geprueft: &mut u64, should_stop: &dyn Fn() -> bool) -> bool {
    *geprueft = geprueft.saturating_add(1);
    *geprueft % STOP_TAKT == 0 && should_stop()
}

/// Stack-gepufferter Block-Cursor über geliehene `PL\x02\x00`-Bytes (keine Heap-Allokation
/// für Postings oder Block-Metadaten).
struct BytesTermCursor<'a> {
    term: &'a str,
    reader: PostingBlocks<'a>,
    buf: [Posting; BLOCK_SIZE],
    filled: usize,
    pos: usize,
    exhausted: bool,
    df: u32,
    term_max_score: f32,
    block_max_score: f32,
    block_info: PostingBlockInfo,
}

impl<'a> BytesTermCursor<'a> {
    fn new(
        term: &'a str,
        bytes: &'a [u8],
        total_docs: u32,
        avg_doc_len: f32,
    ) -> Result<Option<Self>> {
        let reader = PostingBlocks::new(bytes)?;
        let df = u32::try_from(reader.total_count()).unwrap_or(u32::MAX);
        if df == 0 {
            return Ok(None);
        }
        // Konservative globale Obergrenze ohne Vorab-Dekodierung aller Blöcke:
        // Für tf -> ∞ und doc_len -> 0 nähert sich score_term seinem Supremum idf * (k1 + 1).
        let term_max_score = score_term(u32::MAX, 0, avg_doc_len, df, total_docs);
        let mut cursor = Self {
            term,
            reader,
            buf: [Posting {
                doc_id: 0,
                tf: 0,
                doc_len: 0,
            }; BLOCK_SIZE],
            filled: 0,
            pos: 0,
            exhausted: false,
            df,
            term_max_score,
            block_max_score: 0.0,
            block_info: PostingBlockInfo::default(),
        };
        if !cursor.load_next_block(total_docs, avg_doc_len)? {
            return Ok(None);
        }
        Ok(Some(cursor))
    }

    fn load_next_block(&mut self, total_docs: u32, avg_doc_len: f32) -> Result<bool> {
        match self.reader.next_block(&mut self.buf)? {
            Some((filled, info)) => {
                self.filled = filled;
                self.pos = 0;
                self.block_info = info;
                self.block_max_score = score_term(
                    info.max_tf,
                    info.min_doc_len,
                    avg_doc_len,
                    self.df,
                    total_docs,
                );
                Ok(true)
            }
            None => {
                self.filled = 0;
                self.pos = 0;
                self.exhausted = true;
                self.block_max_score = 0.0;
                Ok(false)
            }
        }
    }

    #[inline]
    fn current_posting(&self) -> Option<&Posting> {
        if self.exhausted || self.pos >= self.filled {
            return None;
        }
        self.buf.get(self.pos)
    }

    #[inline]
    fn current_doc_id(&self) -> Option<DocIdRaw> {
        self.current_posting().map(|p| p.doc_id)
    }

    #[inline]
    fn block_max_score_at_doc_id(&self, doc_id: DocIdRaw) -> f32 {
        if let Some(p) = self.current_posting() {
            if p.doc_id == doc_id {
                return self.block_max_score;
            }
        }
        0.0
    }

    /// Positioniert den Cursor auf das erste Posting mit `doc_id >= target`.
    fn advance_to(&mut self, target: DocIdRaw, total_docs: u32, avg_doc_len: f32) -> Result<()> {
        if self.exhausted {
            return Ok(());
        }
        if self.block_info.max_doc_id >= target {
            if let Some(slice) = self.buf.get(self.pos..self.filled) {
                let offset = slice.partition_point(|p| p.doc_id < target);
                self.pos = self.pos.saturating_add(offset);
                if self.pos < self.filled {
                    return Ok(());
                }
            }
        }
        match self.reader.seek(target, &mut self.buf)? {
            Some((filled, pos, info)) => {
                self.filled = filled;
                self.pos = pos;
                self.block_info = info;
                self.block_max_score = score_term(
                    info.max_tf,
                    info.min_doc_len,
                    avg_doc_len,
                    self.df,
                    total_docs,
                );
            }
            None => {
                self.filled = 0;
                self.pos = 0;
                self.exhausted = true;
                self.block_max_score = 0.0;
            }
        }
        Ok(())
    }

    /// Rückt um genau ein Posting vor (und bei Blockende in den nächsten Block).
    fn step(&mut self, total_docs: u32, avg_doc_len: f32) -> Result<()> {
        if self.exhausted {
            return Ok(());
        }
        self.pos = self.pos.saturating_add(1);
        if self.pos >= self.filled {
            let _ = self.load_next_block(total_docs, avg_doc_len)?;
        }
        Ok(())
    }
}

/// Synchroner, I/O-freier Block-Max-WAND über geliehenen `PL\x02\x00`-Postinglisten (`&[u8]`).
///
/// Dekodiert jeweils nur einen Block von [`BLOCK_SIZE`] (64) Postings auf dem Stack, ohne die
/// gesamte Postingliste im RAM zu halten (Vorarbeit für `B-405` / `KvRead::get_many_sorted`).
/// Prüft `should_stop` kooperativ alle [`DEADLINE_CHECK_STRIDE`] (64) Kandidaten (`D-204`).
///
/// Liefert `(WandSearchResult, gekürzt)`. `gekürzt` ist `true`, wenn `should_stop` die Suche
/// beendet hat.
///
/// # Fehler
/// Liefert [`ContextraError::Storage`] bei beschädigten Postinglisten-Bytes.
pub fn block_max_wand_search_bytes(
    term_bytes: &[(&str, &[u8])],
    allowed: &dyn Fn(DocId) -> bool,
    k: usize,
    total_docs: u64,
    avg_doc_len: f32,
    should_stop: &dyn Fn() -> bool,
) -> Result<(WandSearchResult, bool)> {
    if term_bytes.is_empty() || k == 0 {
        return Ok((
            WandSearchResult {
                results: Vec::new(),
                evaluated_docs_count: 0,
            },
            false,
        ));
    }

    let total_docs_u32 = u32::try_from(total_docs).unwrap_or(u32::MAX).max(1);
    let mut cursors: Vec<BytesTermCursor<'_>> = Vec::with_capacity(term_bytes.len());
    for &(term, bytes) in term_bytes {
        if let Some(cursor) = BytesTermCursor::new(term, bytes, total_docs_u32, avg_doc_len)? {
            cursors.push(cursor);
        }
    }

    if cursors.is_empty() {
        return Ok((
            WandSearchResult {
                results: Vec::new(),
                evaluated_docs_count: 0,
            },
            false,
        ));
    }

    let mut top_k = BoundedTopK::new(k);
    let mut evaluated_docs_count = 0usize;
    let mut geprueft: u64 = 0;
    let mut gekuerzt = false;

    loop {
        cursors.retain(|c| c.current_doc_id().is_some());
        if cursors.is_empty() {
            break;
        }

        cursors.sort_by(|a, b| {
            a.current_doc_id()
                .unwrap_or(DocIdRaw::MAX)
                .cmp(&b.current_doc_id().unwrap_or(DocIdRaw::MAX))
                .then_with(|| a.term.cmp(b.term))
        });

        let threshold = top_k.min_threshold();
        let mut accum_max_score = 0.0f32;
        let mut pivot_idx = None;
        for (idx, c) in cursors.iter().enumerate() {
            accum_max_score += c.term_max_score;
            if accum_max_score > threshold {
                pivot_idx = Some(idx);
                break;
            }
        }

        let Some(pivot_idx) = pivot_idx else {
            break;
        };
        let Some(pivot_doc_id) = cursors
            .get(pivot_idx)
            .and_then(BytesTermCursor::current_doc_id)
        else {
            break;
        };
        let Some(min_doc_id) = cursors.first().and_then(BytesTermCursor::current_doc_id) else {
            break;
        };

        if min_doc_id == pivot_doc_id {
            if stop_nach_kandidat(&mut geprueft, should_stop) {
                gekuerzt = true;
                break;
            }

            let doc_id = DocId::new(pivot_doc_id as _);

            if !allowed(doc_id) {
                for c in &mut cursors {
                    if c.current_doc_id() == Some(pivot_doc_id) {
                        c.step(total_docs_u32, avg_doc_len)?;
                    }
                }
                continue;
            }

            let block_max_sum: f32 = cursors
                .iter()
                .filter(|c| c.current_doc_id() == Some(pivot_doc_id))
                .map(|c| c.block_max_score_at_doc_id(pivot_doc_id))
                .sum();

            if top_k.capacity > 0
                && top_k.heap.len() >= top_k.capacity
                && block_max_sum <= threshold
            {
                for c in &mut cursors {
                    if c.current_doc_id() == Some(pivot_doc_id) {
                        c.step(total_docs_u32, avg_doc_len)?;
                    }
                }
                continue;
            }

            let mut total_score = 0.0f32;
            let mut has_valid_term = false;
            for c in &mut cursors {
                if c.current_doc_id() == Some(pivot_doc_id) {
                    if let Some(posting) = c.current_posting() {
                        let score = score_term(
                            posting.tf,
                            posting.doc_len,
                            avg_doc_len,
                            c.df,
                            total_docs_u32,
                        );
                        total_score += score;
                        has_valid_term = true;
                    }
                    c.step(total_docs_u32, avg_doc_len)?;
                }
            }

            if has_valid_term {
                evaluated_docs_count = evaluated_docs_count.saturating_add(1);
                top_k.push(doc_id, total_score);
            }
        } else {
            for c in &mut cursors {
                if let Some(cur_id) = c.current_doc_id() {
                    if cur_id < pivot_doc_id {
                        c.advance_to(pivot_doc_id, total_docs_u32, avg_doc_len)?;
                    } else {
                        break;
                    }
                }
            }
        }
    }

    Ok((
        WandSearchResult {
            results: top_k.into_sorted_vec(),
            evaluated_docs_count,
        },
        gekuerzt,
    ))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::inverted::InvertedIndex;
    use contextra_ports::BoxFuture;
    use parking_lot::RwLock;

    type MockStoreMap = RwLock<BTreeMap<Vec<u8>, Vec<(Vec<u8>, u64)>>>;

    struct MockStorage {
        store: MockStoreMap,
        staged: RwLock<BTreeMap<contextra_types::TxId, Vec<Vec<u8>>>>,
        next_seq: std::sync::atomic::AtomicU64,
    }

    impl MockStorage {
        fn new() -> Self {
            Self {
                store: MockStoreMap::new(BTreeMap::new()),
                staged: RwLock::new(BTreeMap::new()),
                next_seq: std::sync::atomic::AtomicU64::new(1),
            }
        }
    }

    impl StorageEngine for MockStorage {
        fn get<'a>(&'a self, key: &'a [u8]) -> BoxFuture<'a, Result<Option<bytes::Bytes>>> {
            Box::pin(async move { self.get_at_seq(key, u64::MAX).await })
        }
        fn put<'a>(
            &'a self,
            tx_id: contextra_types::TxId,
            key: &'a [u8],
            value: &'a [u8],
        ) -> BoxFuture<'a, Result<()>> {
            Box::pin(async move {
                let seq = self
                    .next_seq
                    .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                self.store
                    .write()
                    .entry(key.to_vec())
                    .or_default()
                    .push((value.to_vec(), seq));
                self.staged
                    .write()
                    .entry(tx_id)
                    .or_default()
                    .push(key.to_vec());
                Ok(())
            })
        }
        fn delete<'a>(
            &'a self,
            tx_id: contextra_types::TxId,
            key: &'a [u8],
        ) -> BoxFuture<'a, Result<()>> {
            Box::pin(async move {
                let seq = self
                    .next_seq
                    .fetch_add(1, std::sync::atomic::Ordering::SeqCst);
                let mut w = self.store.write();
                if let Some(versions) = w.get_mut(key) {
                    versions.push((Vec::new(), seq | contextra_types::TOMBSTONE_BIT));
                } else {
                    w.insert(
                        key.to_vec(),
                        vec![(Vec::new(), seq | contextra_types::TOMBSTONE_BIT)],
                    );
                }
                self.staged
                    .write()
                    .entry(tx_id)
                    .or_default()
                    .push(key.to_vec());
                Ok(())
            })
        }
        fn commit<'a>(&'a self, tx_id: contextra_types::TxId) -> BoxFuture<'a, Result<()>> {
            Box::pin(async move {
                self.staged.write().remove(&tx_id);
                Ok(())
            })
        }
        fn rollback<'a>(&'a self, tx_id: contextra_types::TxId) -> BoxFuture<'a, Result<()>> {
            Box::pin(async move {
                let keys = self.staged.write().remove(&tx_id).unwrap_or_default();
                let mut store = self.store.write();
                for k in keys {
                    if let Some(versions) = store.get_mut(&k) {
                        versions.pop();
                        if versions.is_empty() {
                            store.remove(&k);
                        }
                    }
                }
                Ok(())
            })
        }
        fn rollback_to_tx<'a>(
            &'a self,
            _tx_id: contextra_types::TxId,
        ) -> BoxFuture<'a, Result<()>> {
            Box::pin(async move { Ok(()) })
        }
        fn get_at_seq<'a>(
            &'a self,
            key: &'a [u8],
            seq: u64,
        ) -> BoxFuture<'a, Result<Option<bytes::Bytes>>> {
            Box::pin(async move {
                let store = self.store.read();
                if let Some(versions) = store.get(key) {
                    for (val, v_seq) in versions.iter().rev() {
                        let raw_seq = v_seq & !contextra_types::TOMBSTONE_BIT;
                        if raw_seq <= seq {
                            if (v_seq & contextra_types::TOMBSTONE_BIT) != 0 {
                                return Ok(None);
                            }
                            return Ok(Some(bytes::Bytes::from(val.clone())));
                        }
                    }
                }
                Ok(None)
            })
        }
        fn last_seq_no<'a>(&'a self) -> BoxFuture<'a, Result<u64>> {
            Box::pin(async move {
                Ok(self
                    .next_seq
                    .load(std::sync::atomic::Ordering::SeqCst)
                    .saturating_sub(1))
            })
        }
        fn last_tx_id<'a>(&'a self) -> BoxFuture<'a, Result<contextra_types::TxId>> {
            Box::pin(async move { Ok(contextra_types::TxId::new(0)) })
        }
        fn flush<'a>(&'a self) -> BoxFuture<'a, Result<()>> {
            Box::pin(async move { Ok(()) })
        }
        fn stats<'a>(&'a self) -> BoxFuture<'a, Result<contextra_ports::StorageStats>> {
            Box::pin(async move {
                Ok(contextra_ports::StorageStats {
                    num_segments: 0,
                    total_size_bytes: 0,
                    memtable_size_bytes: 0,
                })
            })
        }
        fn pin_checkpoint<'a>(&'a self, _id: u64) -> BoxFuture<'a, Result<()>> {
            Box::pin(async move { Ok(()) })
        }
        fn unpin_checkpoint<'a>(&'a self, _id: u64) -> BoxFuture<'a, Result<()>> {
            Box::pin(async move { Ok(()) })
        }
        fn scan<'a>(
            &'a self,
            _start: std::ops::Bound<&'a [u8]>,
            _end: std::ops::Bound<&'a [u8]>,
            _: Option<usize>,
        ) -> BoxFuture<'a, Result<Vec<(bytes::Bytes, bytes::Bytes)>>> {
            Box::pin(async move { Ok(Vec::new()) })
        }
        fn scan_prefix<'a>(
            &'a self,
            prefix: &'a [u8],
        ) -> BoxFuture<'a, Result<Vec<(bytes::Bytes, bytes::Bytes)>>> {
            Box::pin(async move { self.scan_prefix_at(prefix, u64::MAX).await })
        }
        fn scan_prefix_at<'a>(
            &'a self,
            prefix: &'a [u8],
            seq_no: u64,
        ) -> BoxFuture<'a, Result<Vec<(bytes::Bytes, bytes::Bytes)>>> {
            Box::pin(async move {
                let store = self.store.read();
                let mut results = Vec::new();
                for (k, versions) in store.iter() {
                    if k.starts_with(prefix) {
                        for (val, v_seq) in versions.iter().rev() {
                            let raw_seq = v_seq & !contextra_types::TOMBSTONE_BIT;
                            if raw_seq <= seq_no {
                                if (v_seq & contextra_types::TOMBSTONE_BIT) == 0 {
                                    results.push((
                                        bytes::Bytes::copy_from_slice(k),
                                        bytes::Bytes::copy_from_slice(val),
                                    ));
                                }
                                break;
                            }
                        }
                    }
                }
                Ok(results)
            })
        }
    }

    // ANCHOR[contextra-text:TEST-WAND-001]
    // Prüft Ergebnis-Äquivalenz und Auswertungs-Pruning von Block-Max WAND im Vergleich zum Vollscan.
    #[tokio::test]
    async fn test_block_max_wand_equivalence_and_pruning_performance() -> Result<()> {
        let storage = Arc::new(MockStorage::new());
        let index = InvertedIndex::new(storage.clone(), "wand_test");
        let tx = contextra_types::TxId::new(1);

        // Index 500 documents:
        // "common" occurs in all 500 documents.
        // "rare" occurs in only 5 documents (DocId 100, 200, 300, 400, 500) with high frequency.
        for i in 1u64..=500u64 {
            let doc_id = DocId::new(i as _);
            let text = if i % 100 == 0 {
                format!("common rare rare rare rare rare doc {i}")
            } else {
                format!("common doc {i}")
            };
            index.upsert_document(tx, doc_id, &text).await?;
        }
        index.commit_stats(tx).await?;
        storage.commit(tx).await?;

        // 1. Equivalence Test: WAND search results vs full scan expectations
        let k = 5;
        let query_results = index.search_bm25("common rare", k, None).await?;
        assert_eq!(query_results.len(), k);

        // The top 5 documents should be doc_ids 100, 200, 300, 400, 500 because they match "rare" 5x
        let top_doc_ids: Vec<_> = query_results.iter().map(|(id, _)| id.inner()).collect();
        assert!(top_doc_ids.contains(&100));
        assert!(top_doc_ids.contains(&200));
        assert!(top_doc_ids.contains(&300));
        assert!(top_doc_ids.contains(&400));
        assert!(top_doc_ids.contains(&500));

        // 2. Pruning Performance Test: Verify evaluated_docs_count is significantly less than 500
        let n = index.total_docs.load(std::sync::atomic::Ordering::Acquire);
        let avg_len_x1000 = index
            .avg_doc_len_x1000
            .load(std::sync::atomic::Ordering::Acquire);
        let avg_doc_len = avg_len_x1000 as f32 / 1000.0;
        let terms = vec!["common".to_string(), "rare".to_string()];

        let wand_metrics = block_max_wand_search(
            storage.as_ref(),
            &terms,
            &index.resident_index,
            |term| index.key_term_prefix(term),
            |doc_id, term| index.key_tombstone(doc_id, term),
            |doc_id_inner| index.key_with_id("dl:", doc_id_inner),
            |_| false,
            k,
            None,
            n,
            avg_doc_len,
        )
        .await?;

        assert_eq!(wand_metrics.results, query_results);

        // Without WAND, full scan evaluates all 500 documents.
        // With Block-Max WAND, dynamic thresholding skips low-scoring blocks of "common".
        assert!(
            wand_metrics.evaluated_docs_count < 500,
            "Block-Max WAND evaluated {} docs, which should be significantly less than total 500",
            wand_metrics.evaluated_docs_count
        );

        Ok(())
    }
}
