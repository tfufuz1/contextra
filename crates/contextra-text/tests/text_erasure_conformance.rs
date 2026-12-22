#![cfg(feature = "types-compat")]
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use contextra_ports::clock::SystemClock;
use contextra_ports::erasure::{
    Cancel, DocScope, ErasureLayer, IoBudget, IoClass, KeyScope, PressureHint, PrivilegedRead,
    ProgressSink, PurgeCx, ResolvedScope,
};
use contextra_ports::gate::{DiscardRule, GateDecision, RangeGate, ReadGate};
use contextra_ports::scanner::{ScanTechnique, WitnessLayer};
use contextra_ports::{BoxFuture, StorageEngine};
use contextra_text::{InvertedIndex, TextErasure, TextErasureConfig, TextTxSource};
use contextra_types::{
    DocId, EraseTarget, ErasureError, ErasureId, LayerErrorKind, LayerProgress, RequestContext,
    Result, Seq, TargetKind, TenantId, TxId,
};
use parking_lot::RwLock;
use std::collections::{BTreeMap, BTreeSet};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;

struct MemStore(RwLock<BTreeMap<Vec<u8>, Vec<u8>>>);
impl MemStore {
    fn new() -> Self {
        Self(RwLock::new(BTreeMap::new()))
    }
}
impl StorageEngine for MemStore {
    fn get<'a>(&'a self, key: &'a [u8]) -> BoxFuture<'a, Result<Option<bytes::Bytes>>> {
        Box::pin(async move { Ok(self.0.read().get(key).cloned().map(bytes::Bytes::from)) })
    }
    fn put<'a>(&'a self, _tx: TxId, key: &'a [u8], value: &'a [u8]) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move {
            self.0.write().insert(key.to_vec(), value.to_vec());
            Ok(())
        })
    }
    fn delete<'a>(&'a self, _tx: TxId, key: &'a [u8]) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move {
            self.0.write().remove(key);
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
            Ok(self
                .0
                .read()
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

struct MockTx(AtomicU64);
impl TextTxSource for MockTx {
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

struct MockGate;
impl ReadGate for MockGate {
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

struct StoreReader(Arc<MemStore>);
impl PrivilegedRead for StoreReader {
    fn get<'a>(
        &'a self,
        raw_key: &'a [u8],
    ) -> BoxFuture<'a, std::result::Result<Option<bytes::Bytes>, ErasureError>> {
        Box::pin(async move {
            Ok(self
                .0
                 .0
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
            let mut out: Vec<_> = self
                .0
                 .0
                .read()
                .iter()
                .filter(|(k, _)| k.starts_with(prefix) && after.is_none_or(|a| k.as_slice() > a))
                .map(|(k, v)| (bytes::Bytes::from(k.clone()), bytes::Bytes::from(v.clone())))
                .collect();
            out.truncate(limit);
            Ok(out)
        })
    }
}

struct FlagCancel(AtomicBool);
impl Cancel for FlagCancel {
    fn is_cancelled(&self) -> bool {
        self.0.load(Ordering::Acquire)
    }
    fn cancelled(&self) -> BoxFuture<'_, ()> {
        Box::pin(std::future::pending())
    }
}

struct MockBudget;
impl IoBudget for MockBudget {
    fn acquire<'a>(
        &'a self,
        _c: IoClass,
        _b: u64,
    ) -> BoxFuture<'a, std::result::Result<(), ErasureError>> {
        Box::pin(async { Ok(()) })
    }
    fn pressure(&self) -> PressureHint {
        PressureHint::Normal
    }
}

struct MockProgress(RwLock<Vec<LayerProgress>>);
impl ProgressSink for MockProgress {
    fn record<'a>(
        &'a self,
        _l: &'a WitnessLayer,
        p: &'a LayerProgress,
    ) -> BoxFuture<'a, std::result::Result<(), ErasureError>> {
        Box::pin(async move {
            self.0.write().push(p.clone());
            Ok(())
        })
    }
}

#[test]
fn defaults_bound_term_commits_and_enable_dictionary_fallback() {
    let config = TextErasureConfig::default();
    assert_eq!(config.terms_per_tx, 256);
    assert!(config.fallback_dictionary_scan);
}

#[test]
fn erasure_layer_has_no_blocking_executor_path() {
    let source = include_str!("../src/erasure.rs");
    assert!(!source.contains("block_on"));
}

#[tokio::test]
async fn text_erasure_on_gate_accumulates_without_overwriting_scanner_scope() {
    let storage = Arc::new(MemStore::new());
    let index = Arc::new(InvertedIndex::new(storage, "col1"));
    let tx = TxId::new(1);
    let d1 = DocId::new(1);
    let d2 = DocId::new(2);
    index
        .insert(tx, d1, "alpha_only_term shared")
        .await
        .unwrap();
    index.insert(tx, d2, "beta_only_term shared").await.unwrap();
    index.commit(tx).await.unwrap();

    let layer = Arc::new(TextErasure::new(
        index,
        Arc::new(MockTx(AtomicU64::new(10))),
        TextErasureConfig::default(),
        Arc::new(MockGate),
    ));
    let tenant = TenantId::try_new(1).unwrap();
    let s1 = ResolvedScope::new(
        ErasureId([1; 16]),
        TargetKind::Document,
        &EraseTarget::Document {
            tenant,
            collection: "col1".into(),
            key: "d1".into(),
        },
        KeyScope::default(),
        vec![DocScope::Set {
            tenant,
            collection: "col1".into(),
            docs: BTreeSet::from([d1]),
        }],
        0,
    );
    let s2 = ResolvedScope::new(
        ErasureId([2; 16]),
        TargetKind::Document,
        &EraseTarget::Document {
            tenant,
            collection: "col1".into(),
            key: "d2".into(),
        },
        KeyScope::default(),
        vec![DocScope::Set {
            tenant,
            collection: "col1".into(),
            docs: BTreeSet::from([d2]),
        }],
        0,
    );
    layer.on_gate(&s1).await.unwrap();
    layer.on_gate(&s2).await.unwrap();

    // Scanner must still detect d1 residual (s2 did NOT overwrite s1 in scanner scope).
    let clock = SystemClock::new();
    let ctx = RequestContext::new(tenant, tx);
    let l_clone = Arc::clone(&layer);
    let s1_c = s1.clone();
    let w = tokio::task::spawn_blocking(move || {
        l_clone
            .scanner()
            .scan(&ctx, &s1_c, ScanTechnique::IndexIntrospection, &clock)
    })
    .await
    .unwrap()
    .unwrap();
    assert!(
        w.remaining() > 0,
        "accumulated scanner scope must keep d1 flagged"
    );
}

#[tokio::test]
async fn text_erasure_cursor_pagination_and_cancel() {
    let storage = Arc::new(MemStore::new());
    let index = Arc::new(InvertedIndex::new(storage.clone(), "col_page"));
    let tx = TxId::new(1);
    let d1 = DocId::new(11);
    index
        .insert(tx, d1, "term1 term2 term3 term4 term5")
        .await
        .unwrap();
    index.commit(tx).await.unwrap();

    let layer = TextErasure::new(
        index.clone(),
        Arc::new(MockTx(AtomicU64::new(10))),
        TextErasureConfig {
            terms_per_tx: 2,
            fallback_dictionary_scan: true,
        },
        Arc::new(MockGate),
    );
    let tenant = TenantId::try_new(1).unwrap();
    let scope = ResolvedScope::new(
        ErasureId([3; 16]),
        TargetKind::Document,
        &EraseTarget::Document {
            tenant,
            collection: "col_page".into(),
            key: "d11".into(),
        },
        KeyScope::default(),
        vec![DocScope::Set {
            tenant,
            collection: "col_page".into(),
            docs: BTreeSet::from([d1]),
        }],
        0,
    );
    layer.on_gate(&scope).await.unwrap();

    let clock = SystemClock::new();
    let cancel = FlagCancel(AtomicBool::new(true));
    let budget = MockBudget;
    let reader = StoreReader(storage.clone());
    let progress = MockProgress(RwLock::new(Vec::new()));
    let cx_cancel = PurgeCx {
        erasure_id: scope.id,
        clock: &clock,
        cancel: &cancel,
        budget: &budget,
        cursor: None,
        reader: &reader,
        progress: &progress,
        max_units: 2,
    };
    let err = layer.purge(&scope, &cx_cancel).await.unwrap_err();
    assert_eq!(err.kind, LayerErrorKind::Cancelled);

    cancel.0.store(false, Ordering::Release);
    let mut cursor = None;
    let mut ticks = 0;
    loop {
        ticks += 1;
        let cx = PurgeCx {
            erasure_id: scope.id,
            clock: &clock,
            cancel: &cancel,
            budget: &budget,
            cursor: cursor.take(),
            reader: &reader,
            progress: &progress,
            max_units: 2,
        };
        let out = layer.purge(&scope, &cx).await.unwrap();
        if out.progress.cursor.is_none() {
            break;
        }
        cursor = out.progress.cursor;
    }
    assert!(
        ticks >= 3,
        "5 terms with page=2 must paginate across multiple ticks"
    );
    assert!(index.search("term1", 10).await.unwrap().is_empty());
}

/// Nach logischem Löschen und anschließendem Purge darf kein Schlüssel oder Wert des Index
/// mehr einen Begriff enthalten, der nur im gelöschten Dokument stand (auch nicht in den
/// Tombstone-Schlüsseln `tbs:{doc}:{term}`), und der Scanner darf vorher nicht „sauber“ melden.
#[tokio::test]
async fn purge_nach_delete_laesst_keine_begriffe_zurueck() {
    let storage = Arc::new(MemStore::new());
    let index = Arc::new(InvertedIndex::new(storage.clone(), "col1"));
    let tx = TxId::new(1);
    let d1 = DocId::new(1);
    let d11 = DocId::new(11);
    index.insert(tx, d1, "zzgeheim shared").await.unwrap();
    index.insert(tx, d11, "zzbleibt shared").await.unwrap();
    index.commit(tx).await.unwrap();
    // Zweites Dokument ebenfalls nur logisch gelöscht: seine Tombstones gehören nicht zum Umfang.
    index.delete(TxId::new(2), d1).await.unwrap();
    index.delete(TxId::new(2), d11).await.unwrap();
    index.commit(TxId::new(2)).await.unwrap();

    let layer = TextErasure::new(
        Arc::clone(&index),
        Arc::new(MockTx(AtomicU64::new(10))),
        TextErasureConfig::default(),
        Arc::new(MockGate),
    );
    let tenant = TenantId::try_new(1).unwrap();
    let scope = ResolvedScope::new(
        ErasureId([3; 16]),
        TargetKind::Document,
        &EraseTarget::Document {
            tenant,
            collection: "col1".into(),
            key: "d1".into(),
        },
        KeyScope::default(),
        vec![DocScope::Set {
            tenant,
            collection: "col1".into(),
            docs: BTreeSet::from([d1]),
        }],
        0,
    );
    let reste = |needle: &str| -> Vec<String> {
        storage
            .0
            .read()
            .iter()
            .filter(|(k, v)| {
                [k, v]
                    .iter()
                    .any(|b| b.windows(needle.len()).any(|w| w == needle.as_bytes()))
            })
            .map(|(k, _)| String::from_utf8_lossy(k).into_owned())
            .collect()
    };
    assert!(!reste("zzgeheim").is_empty(), "Vorbedingung: Tombstone da");

    let clock = SystemClock::new();
    let ctx = RequestContext::new(tenant, tx);
    layer.on_gate(&scope).await.unwrap();
    let vorher = layer
        .scanner()
        .scan(&ctx, &scope, ScanTechnique::IndexIntrospection, &clock)
        .unwrap();
    assert!(vorher.remaining() > 0, "Scanner übersieht den Tombstone");

    let reader = StoreReader(storage.clone());
    let budget = MockBudget;
    let progress = MockProgress(RwLock::new(Vec::new()));
    let cancel = FlagCancel(AtomicBool::new(false));
    let cx = PurgeCx {
        reader: &reader,
        cursor: None,
        budget: &budget,
        progress: &progress,
        cancel: &cancel,
        max_units: 1024,
        erasure_id: scope.id,
        clock: &clock,
    };
    layer.purge(&scope, &cx).await.unwrap();

    assert_eq!(reste("zzgeheim"), Vec::<String>::new());
    // Fremde Tombstones (Dokument 11) bleiben unberührt.
    assert!(!reste("zzbleibt").is_empty());
    let nachher = layer
        .scanner()
        .scan(&ctx, &scope, ScanTechnique::IndexIntrospection, &clock)
        .unwrap();
    assert_eq!(nachher.remaining(), 0);
}
