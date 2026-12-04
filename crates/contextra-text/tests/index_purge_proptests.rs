#![cfg(feature = "types-compat")]
//! Testsuite `index_purge_proptests.rs` für contextra-text.
//!
//! # Ring-Zuordnung
//! Ring LAB / Testbereich.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use contextra_ports::{BoxFuture, StorageEngine, StorageStats, TextIndex};
use contextra_text::morphology::{
    normalize_umlauts, GermanCompoundSplitter, MorphologicalTokenizer,
};
use contextra_text::tokenizer::{DefaultTokenizer, GermanMorphTokenizer, Tokenizer};
use contextra_text::{InvertedIndex, TextErasure, TextErasureConfig, TextTxSource};
use contextra_types::{
    ContextraError, DocId, EraseTarget, ErasureError, ErasureId, LayerProgress, Result, Seq,
    TargetKind, TenantId, TxId,
};
use parking_lot::RwLock;
use proptest::prelude::*;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

struct SimpleMockStore {
    data: RwLock<BTreeMap<Vec<u8>, Vec<u8>>>,
    next_seq: AtomicU64,
}

impl SimpleMockStore {
    fn new() -> Self {
        Self {
            data: RwLock::new(BTreeMap::new()),
            next_seq: AtomicU64::new(1),
        }
    }
}

impl StorageEngine for SimpleMockStore {
    fn get<'a>(&'a self, key: &'a [u8]) -> BoxFuture<'a, Result<Option<bytes::Bytes>>> {
        Box::pin(async move { Ok(self.data.read().get(key).cloned().map(bytes::Bytes::from)) })
    }

    fn put<'a>(
        &'a self,
        _tx_id: TxId,
        key: &'a [u8],
        value: &'a [u8],
    ) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move {
            self.data.write().insert(key.to_vec(), value.to_vec());
            Ok(())
        })
    }

    fn delete<'a>(&'a self, _tx_id: TxId, key: &'a [u8]) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move {
            self.data.write().remove(key);
            Ok(())
        })
    }

    fn commit<'a>(&'a self, _tx_id: TxId) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move { Ok(()) })
    }

    fn rollback<'a>(&'a self, _tx_id: TxId) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move { Ok(()) })
    }

    fn rollback_to_tx<'a>(&'a self, _tx_id: TxId) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move { Ok(()) })
    }

    fn get_at_seq<'a>(
        &'a self,
        key: &'a [u8],
        _seq: u64,
    ) -> BoxFuture<'a, Result<Option<bytes::Bytes>>> {
        Box::pin(async move { self.get(key).await })
    }

    fn last_seq_no<'a>(&'a self) -> BoxFuture<'a, Result<u64>> {
        Box::pin(async move { Ok(self.next_seq.load(Ordering::SeqCst)) })
    }

    fn last_tx_id<'a>(&'a self) -> BoxFuture<'a, Result<TxId>> {
        Box::pin(async move { Ok(TxId::new(1)) })
    }

    fn flush<'a>(&'a self) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move { Ok(()) })
    }

    fn stats<'a>(&'a self) -> BoxFuture<'a, Result<StorageStats>> {
        Box::pin(async move {
            Ok(StorageStats {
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
        Box::pin(async move {
            let data = self.data.read();
            let mut res = Vec::new();
            for (k, v) in data.iter() {
                if k.starts_with(prefix) {
                    res.push((
                        bytes::Bytes::copy_from_slice(k),
                        bytes::Bytes::copy_from_slice(v),
                    ));
                }
            }
            Ok(res)
        })
    }

    fn scan_prefix_at<'a>(
        &'a self,
        prefix: &'a [u8],
        _seq_no: u64,
    ) -> BoxFuture<'a, Result<Vec<(bytes::Bytes, bytes::Bytes)>>> {
        Box::pin(async move { self.scan_prefix(prefix).await })
    }
}

// Fixed seed configuration for deterministic proptests
fn deterministic_config() -> proptest::test_runner::Config {
    proptest::test_runner::Config {
        cases: 100,
        source_file: Some("tests/index_purge_proptests.rs"),
        ..Default::default()
    }
}

proptest! {
    #![proptest_config(deterministic_config())]

// ANCHOR[contextra-text:TEST-168]
// Testfall `prop_compound_splitter_umlauts_and_sz_never_panic`: Prüft das Verhalten und Invarianten der Textverarbeitung.
    #[test]
    fn prop_compound_splitter_umlauts_and_sz_never_panic(s in "[a-zA-ZäöüÄÖÜß-]{1,50}") {
        let splitter = GermanCompoundSplitter::new();
        let norm = normalize_umlauts(&s.to_lowercase());
        let decomp = splitter.decompose(&norm);
        prop_assert!(!decomp.is_empty());
    }

// ANCHOR[contextra-text:TEST-169]
// Testfall `prop_compound_splitter_hyphenated_never_panic`: Prüft das Verhalten und Invarianten der Textverarbeitung.
    #[test]
    fn prop_compound_splitter_hyphenated_never_panic(s in "[a-z]{3,10}-[a-z]{3,10}") {
        let splitter = GermanCompoundSplitter::new();
        let decomp = splitter.decompose(&s);
        prop_assert!(!decomp.is_empty());
    }

// ANCHOR[contextra-text:TEST-170]
// Testfall `prop_tokenizer_case_and_normalization_determinism`: Prüft das Verhalten und Invarianten der Textverarbeitung.
    #[test]
    fn prop_tokenizer_case_and_normalization_determinism(s in "[a-zäöüßA-ZÄÖÜ]{1,30}") {
        let tok = GermanMorphTokenizer::default();
        let lower = s.to_lowercase();
        let norm = normalize_umlauts(&lower);

        let tokens_orig = tok.tokenize(&s);
        let tokens_lower = tok.tokenize(&lower);

        // Case insensitivity: tokenizing uppercase vs lowercase produces identical tokens
        prop_assert_eq!(tokens_orig.clone(), tokens_lower);

        // Decomposed normalized form is always included in German morph tokenizer output
        let norm_tokens = tok.tokenize(&norm);
        for nt in &norm_tokens {
            prop_assert!(tokens_orig.contains(nt));
        }
    }
}

// ANCHOR[contextra-text:TEST-171]
// Testfall `test_index_purge_search_never_returns_purged_doc`: Prüft das Verhalten und Invarianten der Textverarbeitung.
#[tokio::test]
async fn test_index_purge_search_never_returns_purged_doc() -> Result<()> {
    let storage = Arc::new(SimpleMockStore::new());
    let index = Arc::new(InvertedIndex::new(storage.clone(), "test_prop_purge"));

    let tx = TxId::new(1);
    let doc1 = DocId::from(1001u64);
    let doc2 = DocId::from(1002u64);
    let doc3 = DocId::from(1003u64);

    index
        .upsert_document(tx, doc1, "arbeitsvertrag fuer softwareentwicklung")
        .await?;
    index
        .upsert_document(tx, doc2, "qualitaetspruefung im krankenhaus")
        .await?;
    index
        .upsert_document(tx, doc3, "softwareentwicklung und qualitaetspruefung")
        .await?;
    index.commit(tx).await?;

    let hits_before = index.search("softwareentwicklung", 10).await?;
    assert_eq!(hits_before.len(), 2);

    let tenant = TenantId::try_new(1)?;
    let target = EraseTarget::Document {
        tenant,
        collection: "test_prop_purge".to_string(),
        key: doc1.inner().to_string(),
    };
    let scope = contextra_ports::erasure::ResolvedScope::new(
        ErasureId([0x70; 16]),
        TargetKind::Document,
        &target,
        contextra_ports::erasure::KeyScope::default(),
        vec![contextra_ports::erasure::DocScope::Set {
            tenant,
            collection: "test_prop_purge".to_string(),
            docs: std::collections::BTreeSet::from([doc1]),
        }],
        0,
    );
    prop_run_text_erasure(storage, index.clone(), &scope).await?;

    let hits_after = index.search("softwareentwicklung", 10).await?;
    assert_eq!(hits_after.len(), 1);
    assert_eq!(hits_after.first().expect("index in range").doc_id, doc3);

    Ok(())
}

// Helper to run TextErasure in index_purge_proptests without duplicating mock boilerplate.
async fn prop_run_text_erasure(
    storage: Arc<SimpleMockStore>,
    index: Arc<InvertedIndex<SimpleMockStore>>,
    scope: &contextra_ports::erasure::ResolvedScope,
) -> Result<()> {
    use contextra_ports::clock::SystemClock;
    use contextra_ports::erasure::{
        Cancel, ErasureLayer, IoBudget, IoClass, PressureHint, PrivilegedRead, ProgressSink,
        PurgeCx,
    };
    use contextra_ports::gate::{DiscardRule, GateDecision, RangeGate, ReadGate};
    use contextra_ports::scanner::WitnessLayer;

    struct PropTx(AtomicU64);
    impl TextTxSource for PropTx {
        fn begin<'a>(&'a self) -> BoxFuture<'a, Result<TxId>> {
            Box::pin(async move { Ok(TxId::new(self.0.fetch_add(1, Ordering::SeqCst))) })
        }
        fn rollback<'a>(&'a self, _tx: TxId) -> BoxFuture<'a, Result<()>> {
            Box::pin(async move { Ok(()) })
        }
        fn register_collapse<'a>(&'a self, _: Vec<Vec<u8>>, _: Seq) -> BoxFuture<'a, Result<()>> {
            Box::pin(async move { Ok(()) })
        }
    }
    struct PropGate;
    impl ReadGate for PropGate {
        fn is_active(&self) -> bool {
            false
        }
        fn epoch(&self) -> u64 {
            0
        }
        fn check(&self, _: &[u8]) -> GateDecision {
            GateDecision::Open
        }
        fn check_version(&self, _: &[u8], _: Seq) -> GateDecision {
            GateDecision::Open
        }
        fn check_prefix(&self, _: &[u8]) -> RangeGate {
            RangeGate::EntirelyOpen
        }
        fn discard_rule(&self, _: &[u8], _: Seq) -> DiscardRule {
            DiscardRule::Keep
        }
        fn check_doc(&self, _: TenantId, _: &str, _: DocId) -> GateDecision {
            GateDecision::Open
        }
        fn gated_seq(&self, _: &[u8]) -> Option<Seq> {
            None
        }
    }
    struct PropReader(Arc<SimpleMockStore>);
    impl PrivilegedRead for PropReader {
        fn get<'a>(
            &'a self,
            raw_key: &'a [u8],
        ) -> BoxFuture<'a, std::result::Result<Option<bytes::Bytes>, ErasureError>> {
            Box::pin(async move {
                Ok(self
                    .0
                    .data
                    .read()
                    .get(raw_key)
                    .cloned()
                    .map(bytes::Bytes::from))
            })
        }
        fn scan_prefix<'a>(
            &'a self,
            prefix: &'a [u8],
            after: Option<&'a [u8]>,
            limit: usize,
        ) -> BoxFuture<'a, std::result::Result<Vec<(bytes::Bytes, bytes::Bytes)>, ErasureError>>
        {
            Box::pin(async move {
                let mut rows: Vec<_> = self
                    .0
                    .data
                    .read()
                    .iter()
                    .filter(|(k, _)| {
                        k.starts_with(prefix) && after.is_none_or(|a| k.as_slice() > a)
                    })
                    .map(|(k, v)| (bytes::Bytes::from(k.clone()), bytes::Bytes::from(v.clone())))
                    .collect();
                rows.sort_by(|(a, _), (b, _)| a.cmp(b));
                rows.truncate(limit);
                Ok(rows)
            })
        }
    }
    struct NoCancel;
    impl Cancel for NoCancel {
        fn is_cancelled(&self) -> bool {
            false
        }
        fn cancelled(&self) -> BoxFuture<'_, ()> {
            Box::pin(std::future::pending())
        }
    }
    struct NoBudget;
    impl IoBudget for NoBudget {
        fn acquire<'a>(
            &'a self,
            _: IoClass,
            _: u64,
        ) -> BoxFuture<'a, std::result::Result<(), ErasureError>> {
            Box::pin(async { Ok(()) })
        }
        fn pressure(&self) -> PressureHint {
            PressureHint::Normal
        }
    }
    struct NoProgress;
    impl ProgressSink for NoProgress {
        fn record<'a>(
            &'a self,
            _: &'a WitnessLayer,
            _: &'a LayerProgress,
        ) -> BoxFuture<'a, std::result::Result<(), ErasureError>> {
            Box::pin(async { Ok(()) })
        }
    }

    let layer = TextErasure::new(
        index,
        Arc::new(PropTx(AtomicU64::new(10))),
        TextErasureConfig::default(),
        Arc::new(PropGate),
    );
    layer
        .on_gate(scope)
        .await
        .map_err(|e| ContextraError::Internal(format!("{e:?}")))?;
    let clock = SystemClock::new();
    let cancel = NoCancel;
    let budget = NoBudget;
    let reader = PropReader(storage);
    let progress = NoProgress;
    let mut cursor = None;
    loop {
        let cx = PurgeCx {
            erasure_id: scope.id,
            clock: &clock,
            cancel: &cancel,
            budget: &budget,
            cursor: cursor.take(),
            reader: &reader,
            progress: &progress,
            max_units: 1024,
        };
        let outcome = layer
            .purge(scope, &cx)
            .await
            .map_err(|e| ContextraError::Internal(format!("{e:?}")))?;
        if outcome.progress.cursor.is_none() {
            break;
        }
        cursor = outcome.progress.cursor;
    }
    Ok(())
}

// ANCHOR[contextra-text:TEST-172]
// Testfall `test_purge_search_non_retrieval_after_reload`: Prüft das Verhalten und Invarianten der Textverarbeitung.
#[tokio::test]
async fn test_purge_search_non_retrieval_after_reload() -> Result<()> {
    let storage = Arc::new(SimpleMockStore::new());
    let index = Arc::new(InvertedIndex::new(storage.clone(), "test_reload_purge"));

    let tx = TxId::new(1);
    let doc1 = DocId::from(2001u64);
    index
        .upsert_document(tx, doc1, "datenschutzrichtlinie im unternehmen")
        .await?;
    index.commit(tx).await?;

    let tenant = TenantId::try_new(1)?;
    let target = EraseTarget::Document {
        tenant,
        collection: "test_reload_purge".to_string(),
        key: doc1.inner().to_string(),
    };
    let scope = contextra_ports::erasure::ResolvedScope::new(
        ErasureId([0x72; 16]),
        TargetKind::Document,
        &target,
        contextra_ports::erasure::KeyScope::default(),
        vec![contextra_ports::erasure::DocScope::Set {
            tenant,
            collection: "test_reload_purge".to_string(),
            docs: std::collections::BTreeSet::from([doc1]),
        }],
        0,
    );
    prop_run_text_erasure(storage.clone(), index, &scope).await?;

    // Reload: construct new InvertedIndex instance pointing to same storage
    let reloaded_index = Arc::new(InvertedIndex::new(storage.clone(), "test_reload_purge"));
    let hits_reloaded = reloaded_index.search("datenschutzrichtlinie", 10).await?;
    assert!(
        hits_reloaded.is_empty(),
        "Purged document must remain unretrievable after cold reload"
    );

    Ok(())
}

// ANCHOR[contextra-text:TEST-173]
// Testfall `test_compound_splitter_edge_case_exact_128_bytes`: Prüft das Verhalten und Invarianten der Textverarbeitung.
#[test]
fn test_compound_splitter_edge_case_exact_128_bytes() {
    let splitter = GermanCompoundSplitter::new();
    let exact_128 = "a".repeat(128);
    let parts = splitter.decompose(&exact_128);
    assert_eq!(parts.len(), 1);

    let over_128 = "a".repeat(129);
    let parts_over = splitter.decompose(&over_128);
    assert_eq!(parts_over.len(), 1);
}

// ANCHOR[contextra-text:TEST-174]
// Testfall `test_compound_splitter_edge_case_empty_and_short`: Prüft das Verhalten und Invarianten der Textverarbeitung.
#[test]
fn test_compound_splitter_edge_case_empty_and_short() {
    let splitter = GermanCompoundSplitter::new();
    assert_eq!(splitter.decompose(""), vec![""]);
    assert_eq!(splitter.decompose("a"), vec!["a"]);
    assert_eq!(splitter.decompose("ab"), vec!["ab"]);
}

// ANCHOR[contextra-text:TEST-175]
// Testfall `test_compound_splitter_edge_case_hyphenated_words`: Prüft das Verhalten und Invarianten der Textverarbeitung.
#[test]
fn test_compound_splitter_edge_case_hyphenated_words() {
    let splitter = GermanCompoundSplitter::new();
    let parts = splitter.decompose("kmu-software");
    assert!(!parts.is_empty());
}

// ANCHOR[contextra-text:TEST-176]
// Testfall `test_compound_splitter_edge_case_german_umlauts_and_sz`: Prüft das Verhalten und Invarianten der Textverarbeitung.
#[test]
fn test_compound_splitter_edge_case_german_umlauts_and_sz() {
    let splitter = GermanCompoundSplitter::new();
    assert_eq!(normalize_umlauts("GROSSSTADTLEBEN"), "grossstadtleben");
    let parts = splitter.decompose("grossstadtleben");
    assert!(!parts.is_empty());
}

// ANCHOR[contextra-text:TEST-177]
// Testfall `test_tokenizer_try_new_fallible_and_deprecated_new`: Prüft das Verhalten und Invarianten der Textverarbeitung.
#[test]
fn test_tokenizer_try_new_fallible_and_deprecated_new() {
    let default_tok_res = DefaultTokenizer::try_new();
    assert!(default_tok_res.is_ok());

    #[allow(deprecated)]
    let default_tok = DefaultTokenizer::new();
    assert!(!default_tok.tokenize("hello world").is_empty());

    let german_tok_res = GermanMorphTokenizer::try_new();
    assert!(german_tok_res.is_ok());

    #[allow(deprecated)]
    let german_tok = GermanMorphTokenizer::try_new().expect("try_new succeeds");
    assert!(!german_tok.tokenize("datenschutzrichtlinie").is_empty());
}

// ANCHOR[contextra-text:TEST-180]
// Testfall `test_compile_protected_regex_valid_pattern`: Prüft das Verhalten und Invarianten der Textverarbeitung.
#[test]
fn test_compile_protected_regex_valid_pattern() {
    use contextra_text::tokenizer::compile_protected_regex;
    let re_res = compile_protected_regex(r"[a-z]+@[a-z]+\.com");
    assert!(re_res.is_ok());
    let re = re_res.unwrap();
    assert!(re.is_match("user@test.com"));
}

// ANCHOR[contextra-text:TEST-181]
// Testfall `test_german_compound_splitter_with_min_length_boundaries`: Prüft das Verhalten und Invarianten der Textverarbeitung.
#[test]
fn test_german_compound_splitter_with_min_length_boundaries() {
    let splitter = GermanCompoundSplitter::with_min_length(2);
    assert_eq!(splitter.min_component_len(), 2);

    let splitter_4 = GermanCompoundSplitter::with_min_length(4);
    assert_eq!(splitter_4.min_component_len(), 4);
}

// ANCHOR[contextra-text:TEST-182]
// Testfall `test_german_compound_splitter_extend_vocabulary`: Prüft das Verhalten und Invarianten der Textverarbeitung.
#[test]
fn test_german_compound_splitter_extend_vocabulary() {
    let mut splitter = GermanCompoundSplitter::with_min_length(3);
    splitter.extend_vocabulary(["customstem", "customroot"]);
    let decomp = splitter.decompose("customstemcustomroot");
    assert_eq!(decomp, vec!["customstem", "customroot"]);
}

// ANCHOR[contextra-text:TEST-183]
// Testfall `test_german_compound_splitter_language_code`: Prüft das Verhalten und Invarianten der Textverarbeitung.
#[test]
fn test_german_compound_splitter_language_code() {
    let splitter = GermanCompoundSplitter::new();
    assert_eq!(splitter.language(), "de");
}

// ANCHOR[contextra-text:TEST-184]
// Testfall `test_collection_purge_report_and_reloaded_search`: Prüft das Verhalten und Invarianten der Textverarbeitung.
#[tokio::test]
async fn test_collection_purge_report_and_reloaded_search() -> Result<()> {
    let storage = Arc::new(SimpleMockStore::new());
    let index = Arc::new(InvertedIndex::new(storage.clone(), "col_purge_test"));

    let tx = TxId::new(1);
    index
        .upsert_document(tx, DocId::from(1u64), "collection purge document one")
        .await?;
    index
        .upsert_document(tx, DocId::from(2u64), "collection purge document two")
        .await?;
    index.commit(tx).await?;

    let tenant = TenantId::try_new(1)?;
    let target = EraseTarget::Collection {
        tenant,
        collection: "col_purge_test".to_string(),
    };
    let scope = contextra_ports::erasure::ResolvedScope::new(
        ErasureId([0x77; 16]),
        TargetKind::Collection,
        &target,
        contextra_ports::erasure::KeyScope::default(),
        vec![contextra_ports::erasure::DocScope::Collection {
            tenant,
            collection: "col_purge_test".to_string(),
        }],
        0,
    );
    prop_run_text_erasure(storage.clone(), index, &scope).await?;

    let reloaded = Arc::new(InvertedIndex::new(storage, "col_purge_test"));
    assert!(reloaded.search("collection", 10).await?.is_empty());

    Ok(())
}
