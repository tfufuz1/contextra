#![cfg(feature = "types-compat")]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
// FILE-CONTEXT: WAND Differential Test Suite against Exhaustive BM25 Reference.
// ZWECK: Verifiziert Block-Max WAND Optimierung gegen naive, vollstaendige BM25-Berechnung ueber alle Dokumente.
// INVARIANTEN: Zero-Panic Doctrine, deterministische Seeds (Regel 3: keine Systemzeit/Systemzufall), identische Rangfolge.

use contextra_ports::{BoxFuture, StorageEngine};
use contextra_text::bm25::score_term;
use contextra_text::inverted::InvertedIndex;
use contextra_text::tokenizer::{DefaultTokenizer, Tokenizer};
use contextra_types::{DocId, Result, TxId};
use proptest::prelude::*;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

/// Rundet einen endlichen, nicht-negativen Testwert auf `u32` (Float->Int hat in `std` keine
/// geprüfte Konvertierung; Eingaben sind durch die Testkonstanten klein und positiv).
#[allow(clippy::cast_possible_truncation, clippy::cast_sign_loss)]
fn round_to_u32(value: f64) -> u32 {
    value.round().clamp(0.0, f64::from(u32::MAX)) as u32
}

/// Key -> Versionen `(Wert, SeqNo)`.
type VersionedStore = BTreeMap<Vec<u8>, Vec<(Vec<u8>, u64)>>;

#[derive(Default)]
struct TestRamStorage {
    store: parking_lot::RwLock<VersionedStore>,
    next_seq: AtomicU64,
}

impl StorageEngine for TestRamStorage {
    fn get<'a>(&'a self, key: &'a [u8]) -> BoxFuture<'a, Result<Option<bytes::Bytes>>> {
        Box::pin(async move { self.get_at_seq(key, u64::MAX).await })
    }

    fn put<'a>(&'a self, _tx: TxId, key: &'a [u8], val: &'a [u8]) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move {
            let seq = self.next_seq.fetch_add(1, Ordering::SeqCst);
            self.store
                .write()
                .entry(key.to_vec())
                .or_default()
                .push((val.to_vec(), seq));
            Ok(())
        })
    }

    fn delete<'a>(&'a self, _tx: TxId, key: &'a [u8]) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move {
            let seq = self.next_seq.fetch_add(1, Ordering::SeqCst);
            self.store
                .write()
                .entry(key.to_vec())
                .or_default()
                .push((Vec::new(), seq | contextra_types::TOMBSTONE_BIT));
            Ok(())
        })
    }

    fn commit<'a>(&'a self, _tx: TxId) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move { Ok(()) })
    }

    fn rollback<'a>(&'a self, _tx: TxId) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move { Ok(()) })
    }

    fn rollback_to_tx<'a>(&'a self, _tx: TxId) -> BoxFuture<'a, Result<()>> {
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
        Box::pin(async move { Ok(self.next_seq.load(Ordering::SeqCst)) })
    }

    fn last_tx_id<'a>(&'a self) -> BoxFuture<'a, Result<TxId>> {
        Box::pin(async move { Ok(TxId::new(0)) })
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
        _: std::ops::Bound<&'a [u8]>,
        _: std::ops::Bound<&'a [u8]>,
        _: Option<usize>,
    ) -> BoxFuture<'a, Result<Vec<(bytes::Bytes, bytes::Bytes)>>> {
        Box::pin(async move { Ok(Vec::new()) })
    }

    fn scan_prefix<'a>(
        &'a self,
        prefix: &'a [u8],
    ) -> BoxFuture<'a, Result<Vec<(bytes::Bytes, bytes::Bytes)>>> {
        self.scan_prefix_at(prefix, u64::MAX)
    }

    fn scan_prefix_at<'a>(
        &'a self,
        prefix: &'a [u8],
        seq: u64,
    ) -> BoxFuture<'a, Result<Vec<(bytes::Bytes, bytes::Bytes)>>> {
        Box::pin(async move {
            let store = self.store.read();
            let mut res = Vec::new();
            for (k, versions) in store.iter() {
                if k.starts_with(prefix) {
                    for (val, v_seq) in versions.iter().rev() {
                        let raw_seq = v_seq & !contextra_types::TOMBSTONE_BIT;
                        if raw_seq <= seq {
                            if (v_seq & contextra_types::TOMBSTONE_BIT) == 0 {
                                res.push((
                                    bytes::Bytes::copy_from_slice(k),
                                    bytes::Bytes::copy_from_slice(val),
                                ));
                            }
                            break;
                        }
                    }
                }
            }
            Ok(res)
        })
    }
}

/// Naive reference evaluator:
/// Computes exact BM25 scores for all documents across query tokens,
/// applying the same tokenizer and BM25 formula as InvertedIndex.
/// Enforces documented tie-breaking: score descending, DocId ascending.
fn naive_bm25_reference(
    docs: &BTreeMap<DocId, Vec<String>>,
    query: &str,
    k: usize,
) -> Vec<(DocId, f32)> {
    if query.is_empty() || k == 0 || docs.is_empty() {
        return Vec::new();
    }

    let query_tokens = DefaultTokenizer.tokenize(query);
    if query_tokens.is_empty() {
        return Vec::new();
    }

    let total_docs = u32::try_from(docs.len()).expect("doc count fits u32");
    let total_doc_tokens: usize = docs.values().map(|toks| toks.len()).sum();
    // InvertedIndex stores avg_doc_len as fixed-point x1000 in AtomicU64 (FIND-TXT-004)
    let avg_doc_len = if total_docs > 0 {
        let avg_x1000 = round_to_u32((total_doc_tokens as f64 / f64::from(total_docs)) * 1000.0);
        avg_x1000 as f32 / 1000.0
    } else {
        0.0
    };

    // Precompute document frequencies (df) for unique query tokens across the corpus
    let mut df_map: BTreeMap<String, u32> = BTreeMap::new();
    for token in &query_tokens {
        if !df_map.contains_key(token) {
            let df = u32::try_from(
                docs.values()
                    .filter(|toks| toks.iter().any(|t| t == token))
                    .count(),
            )
            .expect("df fits u32");
            df_map.insert(token.clone(), df);
        }
    }

    let mut scored: Vec<(DocId, f32)> = Vec::new();

    for (&doc_id, toks) in docs {
        let doc_len = u32::try_from(toks.len()).expect("doc_len fits u32");
        let mut doc_score = 0.0f32;
        let mut matched = false;

        // Note: For each query token (including duplicates), evaluate score_term in sorted term order
        let mut sorted_tokens = query_tokens.clone();
        sorted_tokens.sort();
        for token in &sorted_tokens {
            let tf =
                u32::try_from(toks.iter().filter(|&t| t == token).count()).expect("tf fits u32");
            if tf > 0 {
                let df = df_map.get(token).copied().unwrap_or(0);
                if df > 0 {
                    let score = score_term(tf, doc_len, avg_doc_len, df, total_docs);
                    doc_score += score;
                    matched = true;
                }
            }
        }

        if matched && doc_score > 0.0 {
            scored.push((doc_id, doc_score));
        }
    }

    // Deterministic tie-breaking: score descending, DocId ascending
    scored.sort_by(|a, b| {
        b.1.partial_cmp(&a.1)
            .unwrap_or(std::cmp::Ordering::Equal)
            .then_with(|| a.0.cmp(&b.0))
    });

    scored.truncate(k);
    scored
}

/// Asserts that WAND search results match the naive reference.
/// Tolerates small float rounding differences (< 1e-4) in score summation,
/// but strictly enforces exact ranking order and DocId matching.
fn assert_wand_matches_reference(
    wand_results: &[(DocId, f32)],
    reference_results: &[(DocId, f32)],
    scenario: &str,
) {
    assert_eq!(
        wand_results.len(),
        reference_results.len(),
        "Result count mismatch in {}: WAND count {} != Ref count {}",
        scenario,
        wand_results.len(),
        reference_results.len()
    );

    for (rank, (wand_item, ref_item)) in wand_results
        .iter()
        .zip(reference_results.iter())
        .enumerate()
    {
        assert_eq!(
            wand_item.0, ref_item.0,
            "Rank {} DocId mismatch in {}: WAND {:?} vs Ref {:?}",
            rank, scenario, wand_item, ref_item
        );
        let score_diff = (wand_item.1 - ref_item.1).abs();
        assert!(
            score_diff < 1e-4,
            "Rank {} Score difference {:.6} exceeds tolerance in {}: WAND {} vs Ref {} for doc {:?}",
            rank, score_diff, scenario, wand_item.1, ref_item.1, wand_item.0
        );
    }
}

#[tokio::test]
async fn test_wand_edge_cases_deterministic() -> Result<()> {
    // 1. Empty Index Test
    {
        let storage = Arc::new(TestRamStorage::default());
        let index = InvertedIndex::new(storage, "empty_idx");
        let results = index.search_bm25("any query terms", 10, None).await?;
        assert!(results.is_empty(), "Empty index must return 0 results");
    }

    // 2. Query with no matches (terms without hits)
    {
        let storage = Arc::new(TestRamStorage::default());
        let index = InvertedIndex::new(storage, "no_hits_idx");
        let tx = TxId::new(1);
        index
            .insert(tx, DocId::new(1), "apple banana cherry")
            .await?;
        index.commit(tx).await?;

        let results = index
            .search_bm25("nonexistent unknown xyz", 10, None)
            .await?;
        assert!(results.is_empty(), "Unmatched query must return 0 results");
    }

    // 3. Query duplicates ("apple apple banana banana apple")
    {
        let storage = Arc::new(TestRamStorage::default());
        let index = InvertedIndex::new(storage, "dup_query_idx");
        let tx = TxId::new(1);
        let mut docs = BTreeMap::new();

        let doc1_text = "apple banana";
        let doc2_text = "apple apple apple";
        let doc3_text = "banana banana";

        docs.insert(DocId::new(1), DefaultTokenizer.tokenize(doc1_text));
        docs.insert(DocId::new(2), DefaultTokenizer.tokenize(doc2_text));
        docs.insert(DocId::new(3), DefaultTokenizer.tokenize(doc3_text));

        index.insert(tx, DocId::new(1), doc1_text).await?;
        index.insert(tx, DocId::new(2), doc2_text).await?;
        index.insert(tx, DocId::new(3), doc3_text).await?;
        index.commit(tx).await?;

        let query = "apple apple banana";
        for k in [1, 2, 3, 10] {
            let wand_res = index.search_bm25(query, k, None).await?;
            let ref_res = naive_bm25_reference(&docs, query, k);
            assert_wand_matches_reference(&wand_res, &ref_res, &format!("duplicate query k={}", k));
        }
    }

    // 4. Identical score tie-breaking across multiple documents
    {
        let storage = Arc::new(TestRamStorage::default());
        let index = InvertedIndex::new(storage, "tie_break_idx");
        let tx = TxId::new(1);
        let mut docs = BTreeMap::new();

        // 8 documents with identical contents
        let ids = [100u64, 42, 10, 88, 5, 23, 77, 12];
        for &id in &ids {
            let text = "common term across identical documents";
            docs.insert(DocId::new(id as _), DefaultTokenizer.tokenize(text));
            index.insert(tx, DocId::new(id as _), text).await?;
        }
        index.commit(tx).await?;

        let query = "common identical";
        for k in [1, 2, 4, 8, 20] {
            let wand_res = index.search_bm25(query, k, None).await?;
            let ref_res = naive_bm25_reference(&docs, query, k);
            assert_wand_matches_reference(&wand_res, &ref_res, &format!("tie-break k={}", k));

            // Verify strictly increasing DocId in tie-broken output
            for window in wand_res.windows(2) {
                if let [a, b] = window {
                    assert!(
                        a.0 < b.0,
                        "Tied documents must be sorted by DocId ascending: {:?} vs {:?}",
                        a.0,
                        b.0
                    );
                }
            }
        }
    }

    // 5. Skewed posting list lengths (1 frequent term, 7 rare terms)
    {
        let storage = Arc::new(TestRamStorage::default());
        let index = InvertedIndex::new(storage, "skewed_idx");
        let tx = TxId::new(1);
        let mut docs = BTreeMap::new();

        // 60 documents: "omnipresent" is in all 60.
        // "rare1" in doc 5, "rare2" in doc 15, "rare3" in doc 25, "rare4" in doc 35...
        for i in 1..=60 {
            let doc_id = DocId::new(i);
            let mut text = "omnipresent regular content ".to_string();
            if i == 5 {
                text.push_str("rare1 rare1 rare1 ");
            }
            if i == 15 {
                text.push_str("rare2 rare2 ");
            }
            if i == 25 {
                text.push_str("rare3 rare3 rare3 rare3 ");
            }
            if i == 35 {
                text.push_str("rare4 ");
            }
            if i == 45 {
                text.push_str("rare5 rare5 ");
            }
            if i == 55 {
                text.push_str("rare6 ");
            }

            docs.insert(doc_id, DefaultTokenizer.tokenize(&text));
            index.insert(tx, doc_id, &text).await?;
        }
        index.commit(tx).await?;

        // 8 query terms (omnipresent + rare1..rare6 + missing_rare7)
        let query = "omnipresent rare1 rare2 rare3 rare4 rare5 rare6 missing_rare7";
        for k in [1, 2, 5, 10, 100] {
            let wand_res = index.search_bm25(query, k, None).await?;
            let ref_res = naive_bm25_reference(&docs, query, k);
            assert_wand_matches_reference(&wand_res, &ref_res, &format!("skewed lengths k={}", k));
        }
    }

    Ok(())
}

// Fixed seed deterministic proptest suite.
// Rule 3: No system time or system RNG. Use fixed deterministic runner configuration.
proptest! {
    #![proptest_config(proptest::test_runner::Config {
        cases: 80,
        rng_algorithm: proptest::test_runner::RngAlgorithm::ChaCha,
        failure_persistence: None,
        .. proptest::test_runner::Config::default()
    })]

    #[test]
    fn prop_wand_differential_randomized_corpus(
        num_docs in 5..35usize,
        k_val in prop_oneof![Just(1usize), Just(2usize), Just(10usize), 15..50usize],
        query_word_count in 1..=8usize,
        seed in 1u64..10_000u64,
    ) {
        let vocab = [
            "alpha", "beta", "gamma", "delta", "epsilon", "zeta",
            "eta", "theta", "iota", "kappa", "lambda", "mu",
        ];

        // Seeded deterministic pseudo-random corpus generation (LCG generator)
        let mut rng_state = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let mut next_u32 = || {
            rng_state = rng_state.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407);
            (rng_state >> 32) as u32
        };

        let mut docs: BTreeMap<DocId, Vec<String>> = BTreeMap::new();
        let mut doc_texts: Vec<(DocId, String)> = Vec::with_capacity(num_docs);

        for i in 1..=num_docs {
            let doc_id = DocId::new(i as _);
            let doc_words_count = (next_u32() % 25) as usize + 2;
            let mut words = Vec::with_capacity(doc_words_count);
            for _ in 0..doc_words_count {
                let word_idx = (next_u32() as usize) % vocab.len();
                words.push(*vocab.get(word_idx).expect("index in range"));
            }
            let text = words.join(" ");
            docs.insert(doc_id, DefaultTokenizer.tokenize(&text));
            doc_texts.push((doc_id, text));
        }

        // Build query of 1 to 8 terms (which may include vocabulary terms, duplicates, and unknown terms)
        let mut query_words = Vec::with_capacity(query_word_count);
        for _ in 0..query_word_count {
            let vocab_len = u32::try_from(vocab.len()).expect("vocab fits u32");
            let choice = next_u32() % (vocab_len + 2);
            if choice < vocab_len {
                query_words.push(
                    *vocab
                        .get(usize::try_from(choice).expect("fits usize"))
                        .expect("index in range"),
                );
            } else {
                query_words.push("unseen_extra_term");
            }
        }
        let query = query_words.join(" ");

        // Execute asynchronous test using single-threaded futures executor block_on
        futures::executor::block_on(async {
            let storage = Arc::new(TestRamStorage::default());
            let index = InvertedIndex::new(storage, "prop_wand_test");
            let tx = TxId::new(1);

            for (doc_id, text) in &doc_texts {
                index.insert(tx, *doc_id, text).await.expect("insert doc");
            }
            index.commit(tx).await.expect("commit tx");

            let wand_results = index.search_bm25(&query, k_val, None).await.expect("wand search");
            let ref_results = naive_bm25_reference(&docs, &query, k_val);

            assert_wand_matches_reference(
                &wand_results,
                &ref_results,
                &format!("proptest num_docs={} k={} query={}", num_docs, k_val, query)
            );
        });
    }
}

/// Baut kodierte `PL\x02\x00`-Postinglisten aus einem Dokumentkorpus für den direkten
/// Byte-Differenztest (ohne Storage, ohne async).
fn encode_corpus_postings(
    docs: &BTreeMap<DocId, Vec<String>>,
) -> (BTreeMap<String, Vec<u8>>, u64, f32) {
    use contextra_text::posting_list::{Posting, PostingList};

    let mut per_term: BTreeMap<String, Vec<Posting>> = BTreeMap::new();
    let mut total_tokens = 0usize;
    for (&doc_id, toks) in docs {
        let doc_len = u32::try_from(toks.len()).expect("doc_len fits u32");
        total_tokens = total_tokens.saturating_add(toks.len());
        let mut counts: BTreeMap<&str, u32> = BTreeMap::new();
        for tok in toks {
            let entry = counts.entry(tok.as_str()).or_insert(0);
            *entry = entry.saturating_add(1);
        }
        for (term, tf) in counts {
            per_term
                .entry(term.to_string())
                .or_default()
                .push(Posting::new(doc_id, tf, doc_len));
        }
    }

    let encoded = per_term
        .into_iter()
        .map(|(term, postings)| {
            let bytes = PostingList::new(postings)
                .encode_compact()
                .expect("encode posting list");
            (term, bytes)
        })
        .collect();

    let total_docs = u64::try_from(docs.len()).expect("total_docs fits u64");
    let avg_doc_len = if total_docs > 0 {
        let avg_x1000 = round_to_u32((total_tokens as f64 / total_docs as f64) * 1000.0);
        avg_x1000 as f32 / 1000.0
    } else {
        0.0
    };
    (encoded, total_docs, avg_doc_len)
}

#[test]
fn test_wand_bytes_differential_multiblock_and_allowed() {
    use contextra_text::wand::block_max_wand_search_bytes;

    let vocab = [
        "alpha", "beta", "gamma", "delta", "epsilon", "zeta", "eta", "theta",
    ];
    let mut rng_state = 0x9E37_79B9_7F4A_7C15u64;
    let mut next_u32 = || {
        rng_state = rng_state
            .wrapping_mul(6364136223846793005)
            .wrapping_add(1442695040888963407);
        (rng_state >> 32) as u32
    };

    // > 2 full blocks (BLOCK_SIZE = 64) so block skipping is exercised.
    let num_docs = 175usize;
    let mut docs: BTreeMap<DocId, Vec<String>> = BTreeMap::new();
    for i in 1..=num_docs {
        let doc_id = DocId::new(i as _);
        let len = (next_u32() % 20) as usize + 3;
        let mut words = Vec::with_capacity(len);
        // "alpha" appears in every doc to force multi-block lists.
        words.push("alpha");
        for _ in 1..len {
            let idx = (next_u32() as usize) % vocab.len();
            words.push(*vocab.get(idx).expect("vocab idx"));
        }
        let text = words.join(" ");
        docs.insert(doc_id, DefaultTokenizer.tokenize(&text));
    }

    let (encoded, total_docs, avg_doc_len) = encode_corpus_postings(&docs);
    let query_terms = ["alpha", "beta", "gamma", "delta"];
    let forward: Vec<(&str, &[u8])> = query_terms
        .iter()
        .filter_map(|&t| encoded.get(t).map(|b| (t, b.as_slice())))
        .collect();
    let mut reversed = forward.clone();
    reversed.reverse();

    let query_str = query_terms.join(" ");
    for k in [1usize, 5, 10, 50, 200] {
        // Without filtering (all docs allowed)
        let ref_all = naive_bm25_reference(&docs, &query_str, k);
        let (res_fwd, cut_fwd) =
            block_max_wand_search_bytes(&forward, &|_| true, k, total_docs, avg_doc_len, &|| false)
                .expect("wand bytes forward");
        let (res_rev, cut_rev) =
            block_max_wand_search_bytes(&reversed, &|_| true, k, total_docs, avg_doc_len, &|| {
                false
            })
            .expect("wand bytes reversed");
        assert!(!cut_fwd && !cut_rev);
        assert_wand_matches_reference(&res_fwd.results, &ref_all, &format!("bytes fwd k={k}"));
        assert_wand_matches_reference(&res_rev.results, &ref_all, &format!("bytes rev k={k}"));

        // With `allowed` filter (only every 3rd doc allowed); df stays corpus-wide like
        // `block_max_wand_search(..., candidate_blocked, ...)`.
        let allowed_fn = |id: DocId| id.inner() % 3 == 0;
        let (res_filt_fwd, cut_ff) =
            block_max_wand_search_bytes(&forward, &allowed_fn, k, total_docs, avg_doc_len, &|| {
                false
            })
            .expect("wand bytes filtered forward");
        let (res_filt_rev, cut_fr) = block_max_wand_search_bytes(
            &reversed,
            &allowed_fn,
            k,
            total_docs,
            avg_doc_len,
            &|| false,
        )
        .expect("wand bytes filtered reversed");
        assert!(!cut_ff && !cut_fr);
        assert_eq!(res_filt_fwd.results.len(), res_filt_rev.results.len());
        for ((d1, s1), (d2, s2)) in res_filt_fwd.results.iter().zip(&res_filt_rev.results) {
            assert!(allowed_fn(*d1), "filtered doc {d1:?} must satisfy allowed");
            assert_eq!(d1, d2, "ordering must not depend on term order");
            assert!((s1 - s2).abs() < 1e-6);
        }
    }
}

#[test]
fn test_wand_bytes_deadline_stride_64_and_corrupt_err() {
    use contextra_text::wand::block_max_wand_search_bytes;

    let mut docs: BTreeMap<DocId, Vec<String>> = BTreeMap::new();
    for i in 1..=250u64 {
        docs.insert(DocId::new(i as _), vec!["alpha".to_string()]);
    }
    let (encoded, total_docs, avg_doc_len) = encode_corpus_postings(&docs);
    let term_bytes = [("alpha", encoded.get("alpha").expect("alpha").as_slice())];

    let checks = std::cell::Cell::new(0u32);
    let stop_now = || {
        checks.set(checks.get().saturating_add(1));
        true
    };
    let (partial, gekuerzt) = block_max_wand_search_bytes(
        &term_bytes,
        &|_| true,
        10,
        total_docs,
        avg_doc_len,
        &stop_now,
    )
    .expect("wand bytes stoppable");
    assert!(gekuerzt);
    assert_eq!(checks.get(), 1);
    assert!(partial.results.len() <= 10);

    // Beschädigte Bytes liefern Err ohne Panic.
    let bad = [("alpha", b"BAD!".as_slice())];
    assert!(
        block_max_wand_search_bytes(&bad, &|_| true, 5, 1, 1.0, &|| false).is_err(),
        "corrupt posting bytes must return Err"
    );
}
