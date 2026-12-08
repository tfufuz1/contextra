//! # Integrationstest: engine recovery crash windows
//!
//! **Zweck:** Prüft spezifische Garantien, Transaktionskonsistenz und Fehlertoleranz der Engine.
//!
//! Gehört zur Testsuite von `contextra-engine`.

#![cfg(not(loom))]
// FILE-CONTEXT
// ZWECK: Integrationstests für Crash-Fenster-Recovery und commit-uncertain Transaktionen (F-20 / T-06).
// INVARIANTEN: Verifiziert Crash-Szenarien und stellt sicher, dass repair() unvollständige Transaktionen korrekt behandelt.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use contextra_engine::transaction::DbTransaction;
use contextra_engine::Collection;
use contextra_graph::CsrGraph;
use contextra_ports::{BoxFuture, GraphIndex, StorageEngine, StorageStats, VectorIndex};
use contextra_store::{LsmConfig, LsmStorage};
use contextra_types::{ContextraError, DocId, Entity, EntityId, Result, TxId};
use contextra_vector::HnswIndex;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use tempfile::{tempdir, TempDir};

struct FaultyStorage<S: StorageEngine> {
    inner: Arc<S>,
    fail_commit: AtomicBool,
    fail_after_commit: AtomicBool,
    fail_storage_commit: AtomicBool,
}

impl<S: StorageEngine> FaultyStorage<S> {
    fn new(inner: Arc<S>) -> Self {
        Self {
            inner,
            fail_commit: AtomicBool::new(false),
            fail_after_commit: AtomicBool::new(false),
            fail_storage_commit: AtomicBool::new(false),
        }
    }
}

impl<S: StorageEngine> StorageEngine for FaultyStorage<S> {
    fn get<'a>(&'a self, key: &'a [u8]) -> BoxFuture<'a, Result<Option<bytes::Bytes>>> {
        self.inner.get(key)
    }

    fn get_at_seq<'a>(
        &'a self,
        key: &'a [u8],
        seq: u64,
    ) -> BoxFuture<'a, Result<Option<bytes::Bytes>>> {
        self.inner.get_at_seq(key, seq)
    }

    fn get_tracked<'a>(
        &'a self,
        tx_id: TxId,
        key: &'a [u8],
    ) -> BoxFuture<'a, Result<Option<bytes::Bytes>>> {
        self.inner.get_tracked(tx_id, key)
    }

    fn scan_prefix_tracked<'a>(
        &'a self,
        tx_id: TxId,
        prefix: &'a [u8],
    ) -> BoxFuture<'a, Result<Vec<(bytes::Bytes, bytes::Bytes)>>> {
        self.inner.scan_prefix_tracked(tx_id, prefix)
    }

    fn scan_prefix_at<'a>(
        &'a self,
        prefix: &'a [u8],
        seq_no: u64,
    ) -> BoxFuture<'a, Result<Vec<(bytes::Bytes, bytes::Bytes)>>> {
        self.inner.scan_prefix_at(prefix, seq_no)
    }

    fn supports_ssi_tracking(&self) -> bool {
        self.inner.supports_ssi_tracking()
    }

    fn put<'a>(&'a self, tx_id: TxId, key: &'a [u8], value: &'a [u8]) -> BoxFuture<'a, Result<()>> {
        self.inner.put(tx_id, key, value)
    }

    fn put_if_absent<'a>(
        &'a self,
        tx_id: TxId,
        key: &'a [u8],
        value: &'a [u8],
    ) -> BoxFuture<'a, Result<bool>> {
        self.inner.put_if_absent(tx_id, key, value)
    }

    fn delete<'a>(&'a self, tx_id: TxId, key: &'a [u8]) -> BoxFuture<'a, Result<()>> {
        self.inner.delete(tx_id, key)
    }

    fn commit<'a>(&'a self, tx_id: TxId) -> BoxFuture<'a, Result<()>> {
        if self.fail_commit.load(Ordering::Relaxed) {
            return Box::pin(async move {
                Err(ContextraError::Storage("Injected commit failure".into()))
            });
        }
        if self.fail_after_commit.load(Ordering::Relaxed) {
            // Absturzfenster: der Commit ist dauerhaft, der Aufrufer sieht aber einen Fehler.
            let durable = self.inner.commit(tx_id);
            return Box::pin(async move {
                durable.await?;
                Err(ContextraError::Storage(
                    "Injected failure after durable commit".into(),
                ))
            });
        }
        if self.fail_storage_commit.load(Ordering::Relaxed) {
            return Box::pin(async move {
                Err(ContextraError::Storage(
                    "Injected storage commit failure".into(),
                ))
            });
        }
        self.inner.commit(tx_id)
    }

    fn rollback<'a>(&'a self, tx_id: TxId) -> BoxFuture<'a, Result<()>> {
        self.inner.rollback(tx_id)
    }

    fn rollback_to_tx<'a>(&'a self, tx_id: TxId) -> BoxFuture<'a, Result<()>> {
        self.inner.rollback_to_tx(tx_id)
    }

    fn flush<'a>(&'a self) -> BoxFuture<'a, Result<()>> {
        self.inner.flush()
    }

    fn stats<'a>(&'a self) -> BoxFuture<'a, Result<StorageStats>> {
        self.inner.stats()
    }

    fn last_seq_no<'a>(&'a self) -> BoxFuture<'a, Result<u64>> {
        self.inner.last_seq_no()
    }

    fn last_tx_id<'a>(&'a self) -> BoxFuture<'a, Result<TxId>> {
        self.inner.last_tx_id()
    }

    fn pin_checkpoint<'a>(&'a self, seq_no: u64) -> BoxFuture<'a, Result<()>> {
        self.inner.pin_checkpoint(seq_no)
    }

    fn unpin_checkpoint<'a>(&'a self, seq_no: u64) -> BoxFuture<'a, Result<()>> {
        self.inner.unpin_checkpoint(seq_no)
    }

    fn scan_prefix<'a>(
        &'a self,
        prefix: &'a [u8],
    ) -> BoxFuture<'a, Result<Vec<(bytes::Bytes, bytes::Bytes)>>> {
        self.inner.scan_prefix(prefix)
    }

    fn scan_prefix_bounded<'a>(
        &'a self,
        prefix: &'a [u8],
        limit: usize,
        cursor: Option<&'a [u8]>,
    ) -> BoxFuture<'a, Result<(Vec<(bytes::Bytes, bytes::Bytes)>, Option<bytes::Bytes>)>> {
        self.inner.scan_prefix_bounded(prefix, limit, cursor)
    }

    fn scan<'a>(
        &'a self,
        start: std::ops::Bound<&'a [u8]>,
        end: std::ops::Bound<&'a [u8]>,
        limit: Option<usize>,
    ) -> BoxFuture<'a, Result<Vec<(bytes::Bytes, bytes::Bytes)>>> {
        self.inner.scan(start, end, limit)
    }
}

async fn create_faulty_collection() -> (
    Collection<FaultyStorage<LsmStorage>, HnswIndex>,
    Arc<FaultyStorage<LsmStorage>>,
    // Hält das Datenverzeichnis bis zum Testende am Leben.
    TempDir,
) {
    let dir = tempdir().unwrap();
    let lsm_config = LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    };
    let lsm = Arc::new(LsmStorage::new(lsm_config).await.unwrap());
    let storage = Arc::new(FaultyStorage::new(lsm));
    let index = Arc::new(
        HnswIndex::try_new(contextra_vector::HnswConfig {
            dimension: 4,
            ..Default::default()
        })
        .unwrap(),
    );
    let graph = Arc::new(CsrGraph::new());
    let next_tx = Arc::new(AtomicU64::new(1));

    let col = Collection::new(
        "default".to_string(),
        storage.clone(),
        index,
        graph,
        next_tx,
        4,
        contextra_text::Language::English,
    );
    (col, storage, dir)
}

// ANCHOR[contextra-engine:TST12-001]
/// Testblock zur Überprüfung von `test_crash_after_text_staging_before_storage_commit`.
/// (a) Crash nach Text-Staging, vor Intent-Write:
/// Text-Einträge werden gestagt, aber vor Commit bzw. Intent-Write stürzt der Prozess ab.
/// Nach Wiederanlauf / repair() dürfen keine phantomen Text-Index-Einträge existieren.
#[tokio::test]
async fn test_crash_after_text_staging_before_storage_commit() -> Result<()> {
    let (col, storage, _dir) = create_faulty_collection().await;
    let tx_id = col.allocate_tx()?;
    let tx = DbTransaction::new(col.clone(), tx_id);

    let doc_id = DocId::new(101);
    tx.stage_text_insert(doc_id, "Staged text before crash".to_string());

    // Injected failure on the single storage commit
    storage.fail_commit.store(true, Ordering::SeqCst);
    let commit_res = tx.commit().await;
    assert!(commit_res.is_err());

    // Run repair()
    col.repair().await?;

    // Text index query must return no hits
    let hits = col.query().text("Staged").execute().await?;
    assert!(
        hits.is_empty(),
        "Text query must not return entries from uncommitted tx after crash"
    );

    Ok(())
}

// ANCHOR[contextra-engine:TST12-003]
/// Testblock zur Überprüfung von `test_durable_commit_reported_as_failure_keeps_data`.
/// (c) Storage-Commit erfolgreich, `Committed`-Marker-Write scheitert dauerhaft (T-06):
/// Nach Recovery: Daten bleiben in Storage und Indizes, KEINE Kompensation, Intent wird bereinigt.
#[tokio::test]
async fn test_durable_commit_reported_as_failure_keeps_data() -> Result<()> {
    let (col, storage, _dir) = create_faulty_collection().await;

    // Commit wird dauerhaft, meldet aber einen Fehler (Absturz direkt nach dem WAL-Frame)
    storage.fail_after_commit.store(true, Ordering::SeqCst);

    // col.insert() performs a full insert transaction
    let res = col
        .insert(
            "303",
            &[0.1, 0.2, 0.3, 0.4],
            Some(serde_json::json!({"text": "T06 persistent marker failure text"})),
        )
        .await;
    assert!(
        res.is_err(),
        "Fehler nach dauerhaftem Commit muss gemeldet werden"
    );
    storage.fail_after_commit.store(false, Ordering::SeqCst);

    let doc_id = DocId::from_key("303")?;
    let doc_key = col.namespaced_key(&doc_id.inner().to_le_bytes(), 1);

    // Document is in storage
    let doc_val_before = storage.get(&doc_key).await?;
    assert!(
        doc_val_before.is_some(),
        "Document must be present in storage"
    );

    // Now run repair() (e.g. on DB restart)
    col.repair().await?;

    // Document must still be present in storage and text index (NO compensation)
    let doc_val_after = storage.get(&doc_key).await?;
    assert!(
        doc_val_after.is_some(),
        "Data must remain in storage after recovery when storage commit succeeded"
    );

    let hits_after = col.query().text("persistent").execute().await?;
    assert!(
        !hits_after.is_empty(),
        "Text query results must remain intact after recovery for committed storage transaction"
    );

    Ok(())
}
