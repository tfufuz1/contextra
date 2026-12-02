#![cfg(feature = "ports-compat")]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::indexing_slicing)]
// FILE-CONTEXT
// ZWECK: Tests für fail-closed HNSW ErasureLayer und LayerScanner (`D-34` Rev. 6 / `WP-02`).
// INVARIANTEN: Tombstone-only meldet residual > 0; nach HnswErasure::purge residual == 0; on-disk Compact/Unlink & Leak-Fix.
// HOTSPOTS: tests/hnsw_scanner_purge_test.rs

use std::collections::BTreeSet;
use std::sync::Arc;
use tempfile::tempdir;

use contextra_ports::clock::SystemClock;
use contextra_ports::erasure::{
    Cancel, DocScope, ErasureLayer, IoBudget, IoClass, KeyScope, PressureHint, PrivilegedRead,
    ProgressSink, PurgeCx, ResolvedScope,
};
use contextra_ports::scanner::{ScanTechnique, WitnessLayer};
use contextra_ports::{BoxFuture, VectorIndex};
use contextra_types::{
    DocId, EraseTarget, ErasureError, ErasureId, LayerProgress, RequestContext, TargetKind,
    TenantId, TxId,
};
use contextra_vector::hnsw::{hnsw_scanner, HnswConfigBuilder, HnswIndex};
use contextra_vector::HnswErasure;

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

struct NoReader;
impl PrivilegedRead for NoReader {
    fn get<'a>(
        &'a self,
        _raw_key: &'a [u8],
    ) -> BoxFuture<'a, std::result::Result<Option<contextra_ports::erasure::Bytes>, ErasureError>>
    {
        Box::pin(async { Ok(None) })
    }
    fn scan_prefix<'a>(
        &'a self,
        _prefix: &'a [u8],
        _after: Option<&'a [u8]>,
        _limit: usize,
    ) -> BoxFuture<
        'a,
        std::result::Result<
            Vec<(
                contextra_ports::erasure::Bytes,
                contextra_ports::erasure::Bytes,
            )>,
            ErasureError,
        >,
    > {
        Box::pin(async { Ok(Vec::new()) })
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

fn doc_scope(doc: DocId, id_byte: u8) -> ResolvedScope {
    let tenant = TenantId::SYSTEM;
    let target = EraseTarget::Document {
        tenant,
        collection: "default".to_string(),
        key: doc.inner().to_string(),
    };
    ResolvedScope::new(
        ErasureId([id_byte; 16]),
        TargetKind::Document,
        &target,
        KeyScope::default(),
        vec![DocScope::Set {
            tenant,
            collection: "default".to_string(),
            docs: BTreeSet::from([doc]),
        }],
        0,
    )
}

fn collection_scope(id_byte: u8) -> ResolvedScope {
    let tenant = TenantId::SYSTEM;
    let target = EraseTarget::Collection {
        tenant,
        collection: "default".to_string(),
    };
    ResolvedScope::new(
        ErasureId([id_byte; 16]),
        TargetKind::Collection,
        &target,
        KeyScope::default(),
        vec![DocScope::Collection {
            tenant,
            collection: "default".to_string(),
        }],
        0,
    )
}

async fn run_hnsw_purge(layer: &HnswErasure, scope: &ResolvedScope) -> (u64, u64) {
    layer.on_gate(scope).await.expect("on_gate");
    let clock = SystemClock::new();
    let cancel = NoCancel;
    let budget = NoBudget;
    let reader = NoReader;
    let progress = NoProgress;
    let mut cursor = None;
    let mut total_units = 0u64;
    let mut total_freed = 0u64;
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
        let out = layer.purge(scope, &cx).await.expect("purge");
        total_units += out.units_committed;
        total_freed += out.bytes_freed;
        if out.progress.cursor.is_none() {
            break;
        }
        cursor = out.progress.cursor;
    }
    (total_units, total_freed)
}

#[tokio::test]
async fn test_tombstone_vs_hard_purge() {
    let clock = SystemClock::new();
    let config = HnswConfigBuilder::new(4)
        .m(8)
        .ef_construction(16)
        .ef_search(16)
        .rebuild_threshold(0.0)
        .build()
        .expect("Config build");

    let index = Arc::new(HnswIndex::try_new(config).expect("Index init"));
    let tx1 = TxId(100);
    let doc1 = DocId::new(42);
    let doc2 = DocId::new(43);

    index
        .insert(tx1, doc1, &[1.0, 0.0, 0.0, 0.0])
        .await
        .unwrap();
    index
        .insert(tx1, doc2, &[0.0, 1.0, 0.0, 0.0])
        .await
        .unwrap();
    index.commit(tx1).await.unwrap();
    // 1. Nur Tombstone setzen
    let tx2 = TxId(101);
    index.delete(tx2, doc1).await.unwrap();
    index.commit(tx2).await.unwrap();

    let ctx = RequestContext::new(TenantId::SYSTEM, TxId(200));
    let scope = doc_scope(doc1, 0x42);

    let layer = HnswErasure::new(index.clone());
    let witness_before = layer
        .scanner()
        .scan(&ctx, &scope, ScanTechnique::IndexIntrospection, &clock)
        .expect("Scan before purge");

    assert!(
        witness_before.remaining() > 0,
        "Tombstone alone must leave live residual > 0 (found {})",
        witness_before.remaining()
    );

    // 2. Hard-Purge über HnswErasure ausführen
    let (units, freed) = run_hnsw_purge(&layer, &scope).await;
    assert_eq!(units, 1);
    assert!(freed > 0);

    // 3. Zweiter Scan nach Hard-Purge + Leak-Fix-Prüfung (`erased_docs` wieder bereinigt)
    let witness_after = layer
        .scanner()
        .scan(&ctx, &scope, ScanTechnique::IndexIntrospection, &clock)
        .expect("Scan after purge");

    assert_eq!(
        witness_after.remaining(),
        0,
        "After hard-purge, remaining live residual must be 0"
    );
}

#[tokio::test]
async fn test_hard_purge_recall_and_search_safety() {
    let config = HnswConfigBuilder::new(4)
        .m(8)
        .ef_construction(16)
        .ef_search(16)
        .build()
        .expect("Config build");

    let index = Arc::new(HnswIndex::try_new(config).expect("Index init"));
    let tx = TxId(100);

    for i in 1..=10 {
        let doc = DocId::new(i);
        let val = i as f32;
        index
            .insert(tx, doc, &[val, val * 0.1, 0.0, 0.0])
            .await
            .unwrap();
    }
    index.commit(tx).await.unwrap();

    let layer = HnswErasure::new(index.clone());
    let scope = doc_scope(DocId::new(5), 0x05);
    run_hnsw_purge(&layer, &scope).await;

    // Search query around doc 5
    let results = index
        .search(&[5.0, 0.5, 0.0, 0.0], 5)
        .await
        .expect("Search");

    for doc in &results {
        assert_ne!(
            doc.doc_id,
            DocId::new(5),
            "Purged doc 5 must not be found in search"
        );
    }

    assert!(
        !results.is_empty(),
        "Remaining documents must still be returned by search"
    );
}

#[tokio::test]
async fn test_persisted_file_byte_needle_and_unlink_when_empty() {
    let dir = tempdir().expect("tempdir");
    let file_path = dir.path().join("test_index.hnsw");

    let config = HnswConfigBuilder::new(4)
        .m(8)
        .ef_construction(16)
        .ef_search(16)
        .build()
        .expect("Config build");

    let index = Arc::new(HnswIndex::try_new(config).expect("Index init"));
    let tx = TxId(100);
    let needle_doc = DocId::new(888_888);
    let keep_doc = DocId::new(999_999);

    // Vector with distinct byte signature + surviving doc
    let needle_vec = vec![123.456f32, 789.123, 456.789, 321.654];
    index.insert(tx, needle_doc, &needle_vec).await.unwrap();
    index
        .insert(tx, keep_doc, &[1.0, 2.0, 3.0, 4.0])
        .await
        .unwrap();
    index.commit(tx).await.unwrap();

    index.save(&file_path).expect("Save index");
    index.load_mmap(&file_path).expect("Load mmap");

    let file_bytes_before = std::fs::read(&file_path).expect("Read saved file");
    let target_bytes = 888_888u64.to_le_bytes();
    assert!(
        file_bytes_before
            .windows(target_bytes.len())
            .any(|w| w == target_bytes),
        "Saved file must contain needle doc_id bytes initially"
    );

    // Hard-purge needle doc via HnswErasure (performs compact-save + re-mmap automatically!)
    let layer = HnswErasure::new(index.clone()).with_disk_path(&file_path);
    let scope_doc = doc_scope(needle_doc, 0x88);
    run_hnsw_purge(&layer, &scope_doc).await;

    let file_bytes_after = std::fs::read(&file_path).expect("Read re-saved file");
    assert!(
        !file_bytes_after
            .windows(target_bytes.len())
            .any(|w| w == target_bytes),
        "Compacted file after HnswErasure purge must NOT contain needle doc_id bytes"
    );

    // Collection-wide purge removes last node -> unlinks .hnsw file from disk
    let scope_col = collection_scope(0x99);
    let (_u, freed) = run_hnsw_purge(&layer, &scope_col).await;
    assert!(freed > 0);
    assert!(
        !file_path.exists(),
        "HNSW disk file must be unlinked when 0 live nodes remain"
    );
}

#[tokio::test]
async fn test_hard_purge_entry_point_and_last_node() {
    let config = HnswConfigBuilder::new(4)
        .m(8)
        .ef_construction(16)
        .ef_search(16)
        .build()
        .expect("Config build");

    let index = Arc::new(HnswIndex::try_new(config).expect("Index init"));
    let tx = TxId(100);

    let doc1 = DocId::new(1);
    let doc2 = DocId::new(2);

    index.insert(tx, doc1, &[1.0, 0.0, 0.0, 0.0]).await.unwrap();
    index.insert(tx, doc2, &[0.0, 1.0, 0.0, 0.0]).await.unwrap();
    index.commit(tx).await.unwrap();

    let layer = HnswErasure::new(index.clone());

    // Hard purge doc1
    run_hnsw_purge(&layer, &doc_scope(doc1, 1)).await;

    // Search should find doc2
    let search1 = index
        .search(&[0.0, 1.0, 0.0, 0.0], 5)
        .await
        .expect("Search after purging ep");
    assert_eq!(search1.len(), 1);
    assert_eq!(search1[0].doc_id, doc2);

    // Hard purge doc2 (last node)
    run_hnsw_purge(&layer, &doc_scope(doc2, 2)).await;

    // Search on empty index
    let search2 = index
        .search(&[0.0, 1.0, 0.0, 0.0], 5)
        .await
        .expect("Search on empty index");
    assert!(
        search2.is_empty(),
        "Search on empty index must return 0 results safely"
    );
}

#[tokio::test]
async fn test_sabotaged_purge_detected_by_scanner() {
    let clock = SystemClock::new();
    let config = HnswConfigBuilder::new(4)
        .m(8)
        .ef_construction(16)
        .ef_search(16)
        .rebuild_threshold(0.0)
        .build()
        .expect("Config build");

    let index = Arc::new(HnswIndex::try_new(config).expect("Index init"));
    let tx1 = TxId(100);
    let doc1 = DocId::new(77);

    index
        .insert(tx1, doc1, &[1.0, 2.0, 3.0, 4.0])
        .await
        .unwrap();
    index.commit(tx1).await.unwrap();

    // Sabotaged "deletion": mark tombstone only without zeroizing vector memory or removing slot
    let tx2 = TxId(101);
    index.delete(tx2, doc1).await.unwrap();
    index.commit(tx2).await.unwrap();

    let ctx = RequestContext::new(TenantId::SYSTEM, TxId(200));
    let scope = doc_scope(doc1, 77);

    let scanner = hnsw_scanner(index.clone());
    let witness = scanner
        .scan(&ctx, &scope, ScanTechnique::IndexIntrospection, &clock)
        .expect("Scan sabotaged index");

    assert!(
        witness.remaining() > 0,
        "Scanner MUST detect live residual when purge is sabotaged (un-zeroized tombstoned node)"
    );
}
