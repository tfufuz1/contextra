//! Test helpers and in-memory test doubles for `contextra-graph` (Klasse A, B2).
//!
//! Replaces internal dev-dependency on `contextra-testkit` with self-contained
//! implementations compatible with `contextra_ports::StorageEngine`.

use crate::{CsrGraph, GraphBatch, GraphKvOp};
use contextra_ports::{BoxFuture, StorageEngine, StorageStats};
use contextra_types::{Result, TxId};
use parking_lot::RwLock;
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;

/// In-memory storage engine double implementing `contextra_ports::StorageEngine`.
#[derive(Debug, Default, Clone)]
pub struct InMemoryStorageEngine {
    data: Arc<RwLock<BTreeMap<Vec<u8>, Vec<u8>>>>,
    last_tx: Arc<AtomicU64>,
}

impl InMemoryStorageEngine {
    /// Creates a new empty `InMemoryStorageEngine`.
    pub fn new() -> Self {
        Self::default()
    }

    /// Schreibweg des Aufrufers (§5.2): `encode` → Schlüssel schreiben → Commit → `apply`.
    /// Scheitert ein Schritt, bleibt der Graph unverändert.
    ///
    /// # Errors
    /// Fehler aus `encode`, dem Speicher oder `apply`.
    pub async fn commit_batch(&self, graph: &CsrGraph, tx: TxId, batch: GraphBatch) -> Result<()> {
        for op in batch.encode(graph)? {
            match op {
                GraphKvOp::Put { key, value } => self.put(tx, &key, &value).await?,
                GraphKvOp::Delete { key } => self.delete(tx, &key).await?,
            }
        }
        self.commit(tx).await?;
        graph.apply(batch)
    }
}

impl StorageEngine for InMemoryStorageEngine {
    fn get<'a>(&'a self, key: &'a [u8]) -> BoxFuture<'a, Result<Option<bytes::Bytes>>> {
        let key = key.to_vec();
        Box::pin(async move {
            let res = self.data.read().get(&key).cloned().map(bytes::Bytes::from);
            Ok(res)
        })
    }

    fn get_at_seq<'a>(
        &'a self,
        key: &'a [u8],
        _seq: u64,
    ) -> BoxFuture<'a, Result<Option<bytes::Bytes>>> {
        self.get(key)
    }

    fn put<'a>(&'a self, tx_id: TxId, key: &'a [u8], value: &'a [u8]) -> BoxFuture<'a, Result<()>> {
        let key = key.to_vec();
        let value = value.to_vec();
        self.last_tx.fetch_max(tx_id.inner(), Ordering::SeqCst);
        Box::pin(async move {
            self.data.write().insert(key, value);
            Ok(())
        })
    }

    fn delete<'a>(&'a self, tx_id: TxId, key: &'a [u8]) -> BoxFuture<'a, Result<()>> {
        let key = key.to_vec();
        self.last_tx.fetch_max(tx_id.inner(), Ordering::SeqCst);
        Box::pin(async move {
            self.data.write().remove(&key);
            Ok(())
        })
    }

    fn scan_prefix<'a>(
        &'a self,
        prefix: &'a [u8],
    ) -> BoxFuture<'a, Result<Vec<(bytes::Bytes, bytes::Bytes)>>> {
        let prefix = prefix.to_vec();
        Box::pin(async move {
            let guard = self.data.read();
            let matches = guard
                .range(prefix.clone()..)
                .take_while(|(k, _)| k.starts_with(&prefix))
                .map(|(k, v)| {
                    (
                        bytes::Bytes::copy_from_slice(k),
                        bytes::Bytes::copy_from_slice(v),
                    )
                })
                .collect();
            Ok(matches)
        })
    }

    fn scan<'a>(
        &'a self,
        _start: std::ops::Bound<&'a [u8]>,
        _end: std::ops::Bound<&'a [u8]>,
        _limit: Option<usize>,
    ) -> BoxFuture<'a, Result<Vec<(bytes::Bytes, bytes::Bytes)>>> {
        Box::pin(async move { Ok(Vec::new()) })
    }

    fn commit<'a>(&'a self, tx_id: TxId) -> BoxFuture<'a, Result<()>> {
        self.last_tx.fetch_max(tx_id.inner(), Ordering::SeqCst);
        Box::pin(async move { Ok(()) })
    }

    fn rollback<'a>(&'a self, _tx_id: TxId) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move { Ok(()) })
    }

    fn rollback_to_tx<'a>(&'a self, _tx_id: TxId) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move { Ok(()) })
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

    fn last_seq_no<'a>(&'a self) -> BoxFuture<'a, Result<u64>> {
        let val = self.last_tx.load(Ordering::SeqCst);
        Box::pin(async move { Ok(val) })
    }

    fn last_tx_id<'a>(&'a self) -> BoxFuture<'a, Result<TxId>> {
        let val = self.last_tx.load(Ordering::SeqCst);
        Box::pin(async move { Ok(TxId::new(val)) })
    }

    fn pin_checkpoint<'a>(&'a self, _seq_no: u64) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move { Ok(()) })
    }

    fn unpin_checkpoint<'a>(&'a self, _seq_no: u64) -> BoxFuture<'a, Result<()>> {
        Box::pin(async move { Ok(()) })
    }
}

/// Weckt den wartenden Thread von [`block_on`].
struct ThreadWaker(std::thread::Thread);

impl std::task::Wake for ThreadWaker {
    fn wake(self: Arc<Self>) {
        self.0.unpark();
    }

    fn wake_by_ref(self: &Arc<Self>) {
        self.0.unpark();
    }
}

/// Führt ein Future auf dem aufrufenden Thread bis zum Ende aus (graph `G4`).
///
/// Ersetzt die `tokio`-Laufzeit in Tests und Benches: der Graph ist Ring 0 und
/// darf `tokio` auch als Dev-Abhängigkeit nicht nutzen. Wartet per `park`,
/// bis der Waker das Future wieder anstößt.
pub fn block_on<F: std::future::Future>(future: F) -> F::Output {
    let waker = std::task::Waker::from(Arc::new(ThreadWaker(std::thread::current())));
    let mut cx = std::task::Context::from_waker(&waker);
    let mut future = std::pin::pin!(future);
    loop {
        if let std::task::Poll::Ready(out) = future.as_mut().poll(&mut cx) {
            return out;
        }
        std::thread::park();
    }
}
