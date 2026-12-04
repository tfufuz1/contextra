#![cfg(feature = "types-compat")]
//! Integration and negative tests for `TextScanner` and `TextPurger` (§12.7.4, INV-WITNESS-MINT-1).
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use contextra_ports::clock::SystemClock;
use contextra_ports::erasure::{
    Cancel, DocScope, ErasureLayer, IoBudget, IoClass, KeyScope, PressureHint, PrivilegedRead,
    ProgressSink, PurgeCx, ResolvedScope,
};
use contextra_ports::gate::{DiscardRule, GateDecision, RangeGate, ReadGate};
use contextra_ports::scanner::{LayerScanner, ScanTechnique, WitnessLayer};
use contextra_ports::{BoxFuture, StorageEngine, TextIndex};
use contextra_text::{InvertedIndex, TextErasure, TextErasureConfig, TextScanner, TextTxSource};
use contextra_types::{
    DocId, EraseTarget, ErasureError, ErasureId, LayerProgress, RequestContext, Result, Seq,
    TargetKind, TenantId, TxId,
};
use parking_lot::RwLock;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

struct TestStorage {
    store: RwLock<BTreeMap<Vec<u8>, Vec<u8>>>,
}

impl TestStorage {
    fn new() -> Self {
        Self {
            store: RwLock::new(BTreeMap::new()),
        }
    }
}

impl StorageEngine for TestStorage {
    fn get<'a>(&'a self, key: &'a [u8]) -> BoxFuture<'a, Result<Option<bytes::Bytes>>> {
        Box::pin(async move { Ok(self.store.read().get(key).cloned().map(bytes::Bytes::from)) })
    }

    fn put<'a>(&'a self, _tx: TxId, key: &'a [u8], value: &'a [u8]) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move {
            self.store.write().insert(key.to_vec(), value.to_vec());
            Ok(())
        })
    }

    fn delete<'a>(&'a self, _tx: TxId, key: &'a [u8]) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move {
            self.store.write().remove(key);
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
        _seq: u64,
    ) -> BoxFuture<'a, Result<Option<bytes::Bytes>>> {
        Box::pin(async move { self.get(key).await })
    }

    fn last_seq_no<'a>(&'a self) -> BoxFuture<'a, Result<u64>> {
        Box::pin(async move { Ok(1) })
    }

    fn last_tx_id<'a>(&'a self) -> BoxFuture<'a, Result<TxId>> {
        Box::pin(async move { Ok(TxId::new(1)) })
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
        Box::pin(async move {
            let store = self.store.read();
            Ok(store
                .iter()
                .filter(|(k, _)| k.starts_with(prefix))
                .map(|(k, v)| {
                    (
                        bytes::Bytes::copy_from_slice(k),
                        bytes::Bytes::copy_from_slice(v),
                    )
                })
                .collect())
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

struct DummyTxSource(AtomicU64);
impl DummyTxSource {
    fn new() -> Self {
        Self(AtomicU64::new(100))
    }
}
impl TextTxSource for DummyTxSource {
    fn begin<'a>(&'a self) -> BoxFuture<'a, Result<TxId>> {
        Box::pin(async move { Ok(TxId::new(self.0.fetch_add(1, Ordering::SeqCst))) })
    }
    fn rollback<'a>(&'a self, _tx: TxId) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move { Ok(()) })
    }
    fn register_collapse<'a>(
        &'a self,
        _keys: Vec<Vec<u8>>,
        _seq: Seq,
    ) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move { Ok(()) })
    }
}

struct DummyGate;
impl ReadGate for DummyGate {
    fn is_active(&self) -> bool {
        false
    }
    fn epoch(&self) -> u64 {
        0
    }
    fn check(&self, _raw_key: &[u8]) -> GateDecision {
        GateDecision::Open
    }
    fn check_version(&self, _raw_key: &[u8], _seq: Seq) -> GateDecision {
        GateDecision::Open
    }
    fn check_prefix(&self, _prefix: &[u8]) -> RangeGate {
        RangeGate::EntirelyOpen
    }
    fn discard_rule(&self, _raw_key: &[u8], _seq: Seq) -> DiscardRule {
        DiscardRule::Keep
    }
    fn check_doc(&self, _tenant: TenantId, _collection: &str, _doc: DocId) -> GateDecision {
        GateDecision::Open
    }
    fn gated_seq(&self, _raw_key: &[u8]) -> Option<Seq> {
        None
    }
}

struct TestReader(Arc<TestStorage>);
impl PrivilegedRead for TestReader {
    fn get<'a>(
        &'a self,
        raw_key: &'a [u8],
    ) -> BoxFuture<'a, std::result::Result<Option<bytes::Bytes>, ErasureError>> {
        Box::pin(async move {
            Ok(self
                .0
                .store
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
    ) -> BoxFuture<'a, std::result::Result<Vec<(bytes::Bytes, bytes::Bytes)>, ErasureError>> {
        Box::pin(async move {
            let mut entries: Vec<(bytes::Bytes, bytes::Bytes)> = self
                .0
                .store
                .read()
                .iter()
                .filter(|(k, _)| k.starts_with(prefix) && after.is_none_or(|a| k.as_slice() > a))
                .map(|(k, v)| (bytes::Bytes::from(k.clone()), bytes::Bytes::from(v.clone())))
                .collect();
            entries.sort_by(|(a, _), (b, _)| a.cmp(b));
            entries.truncate(limit);
            Ok(entries)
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
        _class: IoClass,
        _bytes: u64,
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
        _layer: &'a WitnessLayer,
        _p: &'a LayerProgress,
    ) -> BoxFuture<'a, std::result::Result<(), ErasureError>> {
        Box::pin(async { Ok(()) })
    }
}

fn doc_scope(tenant: TenantId, ns: &str, docs: Vec<DocId>, id_byte: u8) -> ResolvedScope {
    let target = EraseTarget::Document {
        tenant,
        collection: ns.to_string(),
        key: format!("doc:{}", docs.first().map(|d| d.inner()).unwrap_or(0)),
    };
    ResolvedScope::new(
        ErasureId([id_byte; 16]),
        TargetKind::Document,
        &target,
        KeyScope::default(),
        vec![DocScope::Set {
            tenant,
            collection: ns.to_string(),
            docs: docs.into_iter().collect(),
        }],
        0,
    )
}

fn collection_scope(tenant: TenantId, ns: &str, id_byte: u8) -> ResolvedScope {
    let target = EraseTarget::Collection {
        tenant,
        collection: ns.to_string(),
    };
    ResolvedScope::new(
        ErasureId([id_byte; 16]),
        TargetKind::Collection,
        &target,
        KeyScope::default(),
        vec![DocScope::Collection {
            tenant,
            collection: ns.to_string(),
        }],
        0,
    )
}

async fn run_erasure_layer(
    storage: Arc<TestStorage>,
    index: Arc<InvertedIndex<TestStorage>>,
    scope: &ResolvedScope,
) -> std::result::Result<u64, Box<dyn std::error::Error>> {
    let layer = TextErasure::new(
        index,
        Arc::new(DummyTxSource::new()),
        TextErasureConfig::default(),
        Arc::new(DummyGate),
    );
    layer.on_gate(scope).await.map_err(|e| format!("{e:?}"))?;
    let clock = SystemClock::new();
    let cancel = NoCancel;
    let budget = NoBudget;
    let reader = TestReader(storage);
    let progress = NoProgress;
    let mut cursor = None;
    let mut total_units = 0u64;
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
        let out = layer
            .purge(scope, &cx)
            .await
            .map_err(|e| format!("{e:?}"))?;
        total_units += out.units_committed;
        if out.progress.cursor.is_none() {
            break;
        }
        cursor = out.progress.cursor;
    }
    Ok(total_units)
}

/// Test 1: Scanner reports residual when document is present or only logically tombstoned.
#[tokio::test]
async fn test_scanner_detects_unpurged_residual(
) -> std::result::Result<(), Box<dyn std::error::Error>> {
    let storage = Arc::new(TestStorage::new());
    let index = Arc::new(InvertedIndex::new(storage, "test_ns"));

    let doc_id = DocId::new(100);
    let tx1 = TxId::new(1);

    index
        .insert(tx1, doc_id, "searchable text document")
        .await?;
    index.commit(tx1).await?;

    let clock = SystemClock::new();
    let tenant = TenantId::try_new(1)?;
    let scope = doc_scope(tenant, "test_ns", vec![doc_id], 0xAA);
    let scanner = TextScanner::new(index.clone());
    let req_ctx = RequestContext::new(tenant, tx1);

    let witness = tokio::task::spawn_blocking(move || {
        scanner.scan(&req_ctx, &scope, ScanTechnique::IndexIntrospection, &clock)
    })
    .await??;

    assert_eq!(witness.witness_layer(), &WitnessLayer::from("TextIndex"));
    assert!(witness.scanned() > 0, "Scanned count must be > 0");
    assert!(
        witness.remaining() > 0,
        "Remaining residual count must be > 0 before purge"
    );

    Ok(())
}

/// Test 2: After `TextErasure::purge`, `remaining == 0`, doc is unsearchable,
/// and BM25 score of remaining doc matches a freshly built index without doc 100.
#[tokio::test]
async fn test_purge_and_bm25_score_equivalence(
) -> std::result::Result<(), Box<dyn std::error::Error>> {
    let storage1 = Arc::new(TestStorage::new());
    let index1 = Arc::new(InvertedIndex::new(storage1.clone(), "ns1"));

    let d100 = DocId::new(100);
    let d200 = DocId::new(200);
    let tx1 = TxId::new(1);

    index1.insert(tx1, d100, "apple banana orange").await?;
    index1.insert(tx1, d200, "apple cherry melon").await?;
    index1.commit(tx1).await?;

    let tenant = TenantId::try_new(1)?;
    let req_ctx = RequestContext::new(tenant, tx1);
    let scope = doc_scope(tenant, "ns1", vec![d100], 0xBB);

    let purged_units = run_erasure_layer(storage1, index1.clone(), &scope).await?;
    assert!(purged_units > 0);

    // Verify scanner reports 0 remaining
    let clock = SystemClock::new();
    let scanner = TextScanner::new(index1.clone());
    let scope_c = scope.clone();
    let witness = tokio::task::spawn_blocking(move || {
        scanner.scan(
            &req_ctx,
            &scope_c,
            ScanTechnique::IndexIntrospection,
            &clock,
        )
    })
    .await??;
    assert_eq!(
        witness.remaining(),
        0,
        "Remaining residuals must be 0 after purge"
    );

    // Search for doc 100 terms
    let banana_hits = index1.search("banana", 10).await?;
    assert_eq!(
        banana_hits.len(),
        0,
        "Purged document terms must yield 0 search hits"
    );

    // Get BM25 score for d200 on "apple" in purged index
    let hits_purged = index1.search("apple", 10).await?;
    assert_eq!(hits_purged.len(), 1);
    assert_eq!(hits_purged.first().expect("index in range").doc_id, d200);
    let score_purged = hits_purged.first().expect("index in range").score;

    // Build fresh index with only doc 200
    let storage2 = Arc::new(TestStorage::new());
    let index2 = InvertedIndex::new(storage2, "ns2");
    index2.insert(tx1, d200, "apple cherry melon").await?;
    index2.commit(tx1).await?;

    let hits_fresh = index2.search("apple", 10).await?;
    assert_eq!(hits_fresh.len(), 1);
    let score_fresh = hits_fresh.first().expect("index in range").score;

    assert!(
        (score_purged - score_fresh).abs() < 1e-5,
        "BM25 score after purge must equal fresh index score"
    );

    Ok(())
}

/// Test 3: Document with a unique term: term disappears from dictionary after purge.
#[tokio::test]
async fn test_unique_term_dictionary_purge() -> std::result::Result<(), Box<dyn std::error::Error>>
{
    let storage = Arc::new(TestStorage::new());
    let index = Arc::new(InvertedIndex::new(storage.clone(), "unique_ns"));

    let doc_id = DocId::new(300);
    let tx = TxId::new(1);

    index
        .insert(tx, doc_id, "unique_xyz_canary_term shared_term")
        .await?;
    index.commit(tx).await?;

    let hits_before = index.search("unique_xyz_canary_term", 10).await?;
    assert_eq!(hits_before.len(), 1);

    // Purge document 300 via TextErasure
    let tenant = TenantId::try_new(1)?;
    let scope = doc_scope(tenant, "unique_ns", vec![doc_id], 0x33);
    run_erasure_layer(storage, index.clone(), &scope).await?;

    let hits_after = index.search("unique_xyz_canary_term", 10).await?;
    assert_eq!(hits_after.len(), 0, "Unique term must yield 0 search hits");

    Ok(())
}

/// Test 4: Collection-wide purge clears all documents in namespace.
#[tokio::test]
async fn test_collection_wide_fast_purge() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let storage = Arc::new(TestStorage::new());
    let ns = "collection_fast_purge";
    let index = Arc::new(InvertedIndex::new(storage.clone(), ns));

    let tx = TxId::new(1);
    for i in 1..=10 {
        index
            .insert(tx, DocId::new(i), &format!("document content number {}", i))
            .await?;
    }
    index.commit(tx).await?;

    assert_eq!(index.len().await, 10);

    let tenant = TenantId::try_new(1)?;
    let scope = collection_scope(tenant, ns, 0x44);
    let purged = run_erasure_layer(storage.clone(), index.clone(), &scope).await?;
    assert!(purged >= 10);

    let scanner = TextScanner::new(index.clone());
    let clock = SystemClock::new();
    let req_ctx = RequestContext::new(tenant, tx);
    let scope_c = scope.clone();
    let witness = tokio::task::spawn_blocking(move || {
        scanner.scan(
            &req_ctx,
            &scope_c,
            ScanTechnique::IndexIntrospection,
            &clock,
        )
    })
    .await??;
    assert_eq!(witness.remaining(), 0);
    assert!(index.search("document", 10).await?.is_empty());

    Ok(())
}

/// Test 5: Concurrency test — reader task during purge sees consistent state.
#[tokio::test]
async fn test_concurrency_purge_and_read() -> std::result::Result<(), Box<dyn std::error::Error>> {
    let storage = Arc::new(TestStorage::new());
    let index = Arc::new(InvertedIndex::new(storage.clone(), "concurrent_ns"));

    let tx1 = TxId::new(1);
    index
        .insert(tx1, DocId::new(1), "parallel reader test content")
        .await?;
    index.commit(tx1).await?;

    let index_clone = index.clone();
    let reader_handle = tokio::spawn(async move {
        let mut saw_valid = true;
        for _ in 0..50 {
            if let Ok(results) = index_clone.search("parallel test", 10).await {
                if results.len() > 1 {
                    saw_valid = false;
                }
            }
            tokio::task::yield_now().await;
        }
        saw_valid
    });

    let tenant = TenantId::try_new(1)?;
    let scope = doc_scope(tenant, "concurrent_ns", vec![DocId::new(1)], 0x55);
    run_erasure_layer(storage, index, &scope).await?;

    let saw_valid = reader_handle.await?;
    assert!(saw_valid, "Concurrent reader must never see invalid state");

    Ok(())
}

/// Test 6: Sabotage test A — claiming 0 remaining without purging fails scanner check.
#[tokio::test]
async fn test_sabotage_unpurged_residual_detected(
) -> std::result::Result<(), Box<dyn std::error::Error>> {
    let storage = Arc::new(TestStorage::new());
    let index = Arc::new(InvertedIndex::new(storage, "sabotage_ns"));

    let d1 = DocId::new(500);
    let tx = TxId::new(1);
    index.insert(tx, d1, "sabotage test payload").await?;
    index.commit(tx).await?;

    // DO NOT PURGE - instead run scanner
    let clock = SystemClock::new();
    let tenant = TenantId::try_new(1)?;
    let scope = doc_scope(tenant, "sabotage_ns", vec![d1], 0xCC);
    let scanner = TextScanner::new(index);
    let req_ctx = RequestContext::new(tenant, tx);

    let witness = tokio::task::spawn_blocking(move || {
        scanner.scan(&req_ctx, &scope, ScanTechnique::IndexIntrospection, &clock)
    })
    .await??;

    assert!(
        witness.remaining() > 0,
        "Scanner must catch unpurged residual"
    );

    Ok(())
}

/// Test 7: Sabotage test B — scanner positive control verifies canary presence.
#[tokio::test]
async fn test_scanner_positive_control_execution(
) -> std::result::Result<(), Box<dyn std::error::Error>> {
    let storage = Arc::new(TestStorage::new());
    let index = Arc::new(InvertedIndex::new(storage, "pctl_test_ns"));

    let tenant = TenantId::try_new(1)?;
    let scope = doc_scope(tenant, "pctl_test_ns", vec![DocId::new(9999)], 0xEE);
    let scanner = TextScanner::new(index);
    let clock = SystemClock::new();
    let req_ctx = RequestContext::new(tenant, TxId::new(1));

    let witness = tokio::task::spawn_blocking(move || {
        scanner.scan(&req_ctx, &scope, ScanTechnique::IndexIntrospection, &clock)
    })
    .await??;

    assert_eq!(witness.witness_layer(), &WitnessLayer::from("TextIndex"));
    assert!(witness.scanned() > 0);

    Ok(())
}
