#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]
//! `V0` Rot-Tests für die Architektur-Befunde `A-01`, `A-02`, `A-07`, `A-13`
//! (`T-1`, `T-3`, `T-7a`, `T-14`).

use bytes::Bytes;
use contextra_engine::{Collection, Contextra, ContextraConfig, Language};
use contextra_graph::CsrGraph;
use contextra_ports::{BoxFuture, KvPair, StorageEngine, StorageStats, VectorIndex};
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_types::{ContextraError, DocId, Result, TxId};
use contextra_vector::{HnswConfig, HnswIndex};
use serde_json::json;
use std::ops::Bound;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use tempfile::TempDir;

/// Storage-Proxy, der genau beim Text-Index-Stats-Write (`meta:stats` in `InvertedIndex::commit`,
/// Phase (c) nach `CompensateHnswAction`) einen Fehler injiziert, um `A-07` am `update`-Pfad
/// deterministisch auszulösen.
struct FailTextStatsStorage {
    inner: Arc<LsmStorage>,
    fail_meta_stats: AtomicBool,
}

impl FailTextStatsStorage {
    fn new(inner: Arc<LsmStorage>) -> Self {
        Self {
            inner,
            fail_meta_stats: AtomicBool::new(false),
        }
    }
}

impl StorageEngine for FailTextStatsStorage {
    fn get<'a>(&'a self, key: &'a [u8]) -> BoxFuture<'a, Result<Option<Bytes>>> {
        Box::pin(async move { self.inner.get(key).await })
    }

    fn get_at_seq<'a>(&'a self, key: &'a [u8], seq: u64) -> BoxFuture<'a, Result<Option<Bytes>>> {
        Box::pin(async move { self.inner.get_at_seq(key, seq).await })
    }

    fn multi_get_at<'a>(
        &'a self,
        keys: &'a [&'a [u8]],
        seq: u64,
    ) -> BoxFuture<'a, Result<Vec<Option<Bytes>>>> {
        Box::pin(async move { self.inner.multi_get_at(keys, seq).await })
    }

    fn get_tracked<'a>(
        &'a self,
        tx_id: TxId,
        key: &'a [u8],
    ) -> BoxFuture<'a, Result<Option<Bytes>>> {
        Box::pin(async move { self.inner.get_tracked(tx_id, key).await })
    }

    fn get_at_seq_tracked<'a>(
        &'a self,
        tx_id: TxId,
        key: &'a [u8],
        seq: u64,
    ) -> BoxFuture<'a, Result<Option<Bytes>>> {
        Box::pin(async move { self.inner.get_at_seq_tracked(tx_id, key, seq).await })
    }

    fn scan_prefix_tracked<'a>(
        &'a self,
        tx_id: TxId,
        prefix: &'a [u8],
    ) -> BoxFuture<'a, Result<Vec<KvPair>>> {
        Box::pin(async move { self.inner.scan_prefix_tracked(tx_id, prefix).await })
    }

    fn supports_ssi_tracking(&self) -> bool {
        self.inner.supports_ssi_tracking()
    }

    fn put<'a>(&'a self, tx_id: TxId, key: &'a [u8], value: &'a [u8]) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move {
            if self.fail_meta_stats.load(Ordering::Acquire) && key.ends_with(b"meta:stats") {
                return Err(ContextraError::Transaction(
                    "injected fault in text meta:stats commit".into(),
                ));
            }
            self.inner.put(tx_id, key, value).await
        })
    }

    fn put_if_absent<'a>(
        &'a self,
        tx_id: TxId,
        key: &'a [u8],
        value: &'a [u8],
    ) -> BoxFuture<'a, Result<bool>> {
        Box::pin(async move { self.inner.put_if_absent(tx_id, key, value).await })
    }

    fn put_batch<'a>(&'a self, tx_id: TxId, entries: &'a [KvPair]) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move { self.inner.put_batch(tx_id, entries).await })
    }

    fn delete<'a>(&'a self, tx_id: TxId, key: &'a [u8]) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move { self.inner.delete(tx_id, key).await })
    }

    fn delete_many<'a>(&'a self, tx_id: TxId, keys: Vec<Vec<u8>>) -> BoxFuture<'a, Result<u64>> {
        Box::pin(async move { self.inner.delete_many(tx_id, keys).await })
    }

    fn delete_prefix<'a>(&'a self, tx_id: TxId, prefix: &'a [u8]) -> BoxFuture<'a, Result<u64>> {
        Box::pin(async move { self.inner.delete_prefix(tx_id, prefix).await })
    }

    fn commit<'a>(&'a self, tx_id: TxId) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move { self.inner.commit(tx_id).await })
    }

    fn rollback<'a>(&'a self, tx_id: TxId) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move { self.inner.rollback(tx_id).await })
    }

    fn rollback_to_tx<'a>(&'a self, tx_id: TxId) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move { self.inner.rollback_to_tx(tx_id).await })
    }

    fn flush<'a>(&'a self) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move { self.inner.flush().await })
    }

    fn stats<'a>(&'a self) -> BoxFuture<'a, Result<StorageStats>> {
        Box::pin(async move { self.inner.stats().await })
    }

    fn last_seq_no<'a>(&'a self) -> BoxFuture<'a, Result<u64>> {
        Box::pin(async move { self.inner.last_seq_no().await })
    }

    fn last_tx_id<'a>(&'a self) -> BoxFuture<'a, Result<TxId>> {
        Box::pin(async move { self.inner.last_tx_id().await })
    }

    fn pin_checkpoint<'a>(&'a self, seq_no: u64) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move { self.inner.pin_checkpoint(seq_no).await })
    }

    fn unpin_checkpoint<'a>(&'a self, seq_no: u64) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move { self.inner.unpin_checkpoint(seq_no).await })
    }

    fn scan_prefix<'a>(&'a self, prefix: &'a [u8]) -> BoxFuture<'a, Result<Vec<KvPair>>> {
        Box::pin(async move { self.inner.scan_prefix(prefix).await })
    }

    fn scan_prefix_at<'a>(
        &'a self,
        prefix: &'a [u8],
        seq_no: u64,
    ) -> BoxFuture<'a, Result<Vec<KvPair>>> {
        Box::pin(async move { self.inner.scan_prefix_at(prefix, seq_no).await })
    }

    fn scan<'a>(
        &'a self,
        start: Bound<&'a [u8]>,
        end: Bound<&'a [u8]>,
        limit: Option<usize>,
    ) -> BoxFuture<'a, Result<Vec<KvPair>>> {
        Box::pin(async move { self.inner.scan(start, end, limit).await })
    }
}

/// `A-01` (`T-1`): HNSW stempelt `insert_seq = TxId`, während `snapshot_seq()` die LSM-`last_seq_no()`
/// liefert. Ein Dokument, das nach `snap_seq` eingefügt wurde, leckt in `VectorIndex::search_at(..., snap_seq)`.
#[tokio::test]
#[ignore = "V1: S-0 Rot-Test — A-01 Zwei Uhren (TxId vs LSM-Seq) brechen HNSW search_at (T-1)"]
async fn v0_red_a01_two_clocks_leak_future_vector_into_snapshot() -> Result<()> {
    let tmp = TempDir::new().unwrap();
    let cfg = ContextraConfig {
        dimension: 4,
        consolidation_enabled: false,
        ..Default::default()
    };
    let db = Contextra::open_with_config(tmp.path(), cfg).await?;
    let col = db.collection("a01_col").await?;

    col.insert("doc-1", &[1.0, 0.0, 0.0, 0.0], Some(json!({"text": "one"})))
        .await?;
    let snap_seq = col.snapshot_seq().await?;

    // Nach snap_seq eingefügt: darf unter snap_seq nicht sichtbar sein.
    col.insert("doc-2", &[0.0, 1.0, 0.0, 0.0], Some(json!({"text": "two"})))
        .await?;
    let doc2_id = DocId::from_key("doc-2")?;

    let hits = col
        .vector_index()
        .search_at(&[0.0, 1.0, 0.0, 0.0], 10, snap_seq)
        .await?;
    assert!(
        !hits.iter().any(|h| h.doc_id == doc2_id),
        "A-01: doc-2 inserted after snap_seq={snap_seq} leaked into VectorIndex::search_at: {hits:?}"
    );

    db.close().await?;
    Ok(())
}

/// `A-02` (`T-3`): `load_index()` vergibt beim Neustart eine einzige `tx` (`TxId(1)`) für alle
/// geladenen Dokumente; historische Snapshot-Isolation geht über Neustarts hinweg verloren.
#[tokio::test]
#[ignore = "V1: S-0 Rot-Test — A-02 load_index überschreibt alle insert_seq mit TxId(1) nach Neustart (T-3)"]
async fn v0_red_a02_reopen_collapses_vector_snapshot_history() -> Result<()> {
    let tmp = TempDir::new().unwrap();
    let cfg = ContextraConfig {
        dimension: 4,
        consolidation_enabled: false,
        ..Default::default()
    };

    let snap_between = {
        let db = Contextra::open_with_config(tmp.path(), cfg.clone()).await?;
        let col = db.collection("a02_col").await?;
        col.insert("doc-1", &[1.0, 0.0, 0.0, 0.0], None).await?;
        let snap = col.snapshot_seq().await?;
        col.insert("doc-2", &[0.0, 1.0, 0.0, 0.0], None).await?;
        db.close().await?;
        snap
    };

    let db = Contextra::open_with_config(tmp.path(), cfg).await?;
    let col = db.collection("a02_col").await?;
    let doc2_id = DocId::from_key("doc-2")?;

    let hits = col
        .vector_index()
        .search_at(&[0.0, 1.0, 0.0, 0.0], 10, snap_between)
        .await?;
    assert!(
        !hits.iter().any(|h| h.doc_id == doc2_id),
        "A-02: after reopen, doc-2 leaked into pre-doc-2 snapshot seq={snap_between}: {hits:?}"
    );

    db.close().await?;
    Ok(())
}

/// `A-07` (`T-7a`): Bei einem gescheiterten Update eines bestehenden Dokuments stellt `CompensateLsmAction`
/// den alten KV-Wert wieder her, während `CompensateHnswAction` den Vektor aus dem Index **löscht**.
#[tokio::test]
#[ignore = "V3: S-0 Rot-Test — A-07 Kompensation löscht bestehenden Vektor bei fehlgeschlagenem Update (T-7a)"]
async fn v0_red_a07_failed_update_compensation_deletes_existing_vector() -> Result<()> {
    let tmp = TempDir::new().unwrap();
    let lsm = Arc::new(
        LsmStorage::new(LsmConfig {
            path: tmp.path().to_path_buf(),
            ..Default::default()
        })
        .await?,
    );
    let proxy = Arc::new(FailTextStatsStorage::new(Arc::clone(&lsm)));
    let hnsw = Arc::new(HnswIndex::try_new(HnswConfig {
        dimension: 4,
        ..Default::default()
    })?);
    let graph = Arc::new(CsrGraph::new());
    let next_tx = Arc::new(AtomicU64::new(1));
    let col = Collection::new(
        "a07_col".to_string(),
        Arc::clone(&proxy),
        hnsw,
        graph,
        next_tx,
        4,
        Language::English,
    );

    col.insert(
        "doc-1",
        &[1.0, 0.0, 0.0, 0.0],
        Some(json!({"text": "alpha baseline"})),
    )
    .await?;

    // Fehlerinjektion erst beim zweiten Schritt (Text-Stats-Commit nach HNSW-Commit)
    proxy.fail_meta_stats.store(true, Ordering::Release);
    let upd_res = col
        .update(
            "doc-1",
            &[0.0, 1.0, 0.0, 0.0],
            Some(json!({"text": "alpha updated"})),
        )
        .await;
    assert!(
        upd_res.is_err(),
        "injected text commit fault must fail update"
    );
    proxy.fail_meta_stats.store(false, Ordering::Release);

    // KV hat den alten Wert wiederhergestellt:
    assert!(
        col.get("doc-1").await?.is_some(),
        "KV must still contain doc-1 after failed update"
    );

    // Vektorsuche muss das bestehende Dokument weiterhin finden (T-7a):
    let hits = col
        .query()
        .embedding([1.0, 0.0, 0.0, 0.0])
        .k(5)
        .execute()
        .await?;
    assert!(
        hits.iter().any(|h| h.id == "doc-1"),
        "A-07: failed update deleted existing doc-1 from HNSW instead of restoring it"
    );

    lsm.close().await?;
    Ok(())
}

/// `A-13` (`T-14`): `load_index()` schluckt nicht parsbare Dokumente still (`Err(_) => continue`),
/// statt beim Öffnen mit einem typisierten Fehler fail-stop abzubrechen.
#[tokio::test]
#[ignore = "V3: S-0 Rot-Test — A-13 load_index überspringt korrupten Datensatz still statt fail-stop (T-14)"]
async fn v0_red_a13_corrupt_stored_document_is_silently_skipped_on_open() -> Result<()> {
    let tmp = TempDir::new().unwrap();
    let cfg = ContextraConfig {
        dimension: 4,
        consolidation_enabled: false,
        ..Default::default()
    };

    {
        let db = Contextra::open_with_config(tmp.path(), cfg.clone()).await?;
        let col = db.collection("a13_col").await?;
        col.insert("doc-1", &[1.0, 0.0, 0.0, 0.0], None).await?;
        col.insert("doc-2", &[0.0, 1.0, 0.0, 0.0], None).await?;

        // Überschreibe den Datensatz von doc-2 direkt mit ungültigem JSON.
        let key = col.namespaced_key(b"doc-2", 0);
        let tx = TxId::new(99_001);
        db.inner_storage()
            .put(tx, &key, b"{corrupt-json-payload")
            .await?;
        db.inner_storage().commit(tx).await?;
        db.close().await?;
    }

    let db = Contextra::open_with_config(tmp.path(), cfg).await?;
    let reopen_res = db.collection("a13_col").await;
    assert!(
        reopen_res.is_err(),
        "A-13 / T-14: opening collection with corrupt record must fail-stop, not silently skip doc-2"
    );

    db.close().await?;
    Ok(())
}

/// `T-REUSE-1` (`D-88`, Rev. 11 `V0`): Dokument `d` mit Metadaten `m1` einfügen,
/// gleichen Text mit `m2` erneut einfügen; `get(d)` und Filter-Suche müssen `m2` liefern.
/// Falls am HEAD grün, bleibt dieser Test als Regressionsschutz für `V2`/`V3`-Slot-Reuse aktiv.
#[tokio::test]
async fn v0_t_reuse_1_same_text_upsert_updates_metadata_and_filter() -> Result<()> {
    let tmp = TempDir::new().unwrap();
    let cfg = ContextraConfig {
        dimension: 4,
        consolidation_enabled: false,
        ..Default::default()
    };
    let db = Contextra::open_with_config(tmp.path(), cfg).await?;
    let col = db.collection("t_reuse_1").await?;

    let vec = [1.0, 0.0, 0.0, 0.0];
    col.upsert(
        "doc-reuse",
        &vec,
        Some(json!({ "text": "identical chunk payload", "label": "m1" })),
    )
    .await?;

    col.upsert(
        "doc-reuse",
        &vec,
        Some(json!({ "text": "identical chunk payload", "label": "m2" })),
    )
    .await?;

    let doc = col.get("doc-reuse").await?.expect("doc-reuse must exist");
    let label = doc
        .metadata
        .as_ref()
        .and_then(|m| m.get("label"))
        .and_then(|v| v.as_str());
    assert_eq!(label, Some("m2"), "T-REUSE-1: expected updated metadata m2");

    #[allow(deprecated)]
    let hits_m2 = col
        .search_with_filter_expr(
            &vec,
            5,
            Some(contextra_types::FilterExpr::Eq {
                field: "label".to_string(),
                value: json!("m2"),
            }),
        )
        .await?;
    assert!(
        hits_m2.iter().any(|h| h.id == "doc-reuse"),
        "T-REUSE-1: filter m2 must match doc-reuse"
    );

    #[allow(deprecated)]
    let hits_m1 = col
        .search_with_filter_expr(
            &vec,
            5,
            Some(contextra_types::FilterExpr::Eq {
                field: "label".to_string(),
                value: json!("m1"),
            }),
        )
        .await?;
    assert!(
        hits_m1.is_empty(),
        "T-REUSE-1: filter m1 must not match stale metadata after update: {hits_m1:?}"
    );

    db.close().await?;
    Ok(())
}
