//! Minimaler In-RAM-`StorageEngine` ohne MVCC für Allokations-Gate und Benchmarks.
//!
//! Misst ausschließlich die CPU-/Allokationskosten des Textindex, keine Persistenz.

use contextra_ports::{BoxFuture, StorageEngine};
use contextra_types::TxId;
use std::collections::BTreeMap;

pub struct FastRamStorage {
    store: parking_lot::RwLock<BTreeMap<Vec<u8>, Vec<u8>>>,
}

impl FastRamStorage {
    pub fn new() -> Self {
        Self {
            store: parking_lot::RwLock::new(BTreeMap::new()),
        }
    }
}

impl StorageEngine for FastRamStorage {
    fn get<'a>(
        &'a self,
        key: &'a [u8],
    ) -> BoxFuture<'a, contextra_types::Result<Option<bytes::Bytes>>> {
        Box::pin(async move { Ok(self.store.read().get(key).cloned().map(bytes::Bytes::from)) })
    }
    fn put<'a>(
        &'a self,
        _tx_id: TxId,
        key: &'a [u8],
        value: &'a [u8],
    ) -> BoxFuture<'a, contextra_types::Result<()>> {
        Box::pin(async move {
            self.store.write().insert(key.to_vec(), value.to_vec());
            Ok(())
        })
    }
    fn delete<'a>(
        &'a self,
        _tx_id: TxId,
        key: &'a [u8],
    ) -> BoxFuture<'a, contextra_types::Result<()>> {
        Box::pin(async move {
            self.store.write().remove(key);
            Ok(())
        })
    }
    fn commit<'a>(&'a self, _tx_id: TxId) -> BoxFuture<'a, contextra_types::Result<()>> {
        Box::pin(async move { Ok(()) })
    }
    fn rollback<'a>(&'a self, _tx_id: TxId) -> BoxFuture<'a, contextra_types::Result<()>> {
        Box::pin(async move { Ok(()) })
    }
    fn rollback_to_tx<'a>(&'a self, _tx_id: TxId) -> BoxFuture<'a, contextra_types::Result<()>> {
        Box::pin(async move { Ok(()) })
    }
    fn get_at_seq<'a>(
        &'a self,
        key: &'a [u8],
        _seq: u64,
    ) -> BoxFuture<'a, contextra_types::Result<Option<bytes::Bytes>>> {
        Box::pin(async move { Ok(self.store.read().get(key).cloned().map(bytes::Bytes::from)) })
    }
    fn last_seq_no<'a>(&'a self) -> BoxFuture<'a, contextra_types::Result<u64>> {
        Box::pin(async move { Ok(1) })
    }
    fn last_tx_id<'a>(&'a self) -> BoxFuture<'a, contextra_types::Result<TxId>> {
        Box::pin(async move { Ok(TxId::new(1)) })
    }
    fn flush<'a>(&'a self) -> BoxFuture<'a, contextra_types::Result<()>> {
        Box::pin(async move { Ok(()) })
    }
    fn stats<'a>(
        &'a self,
    ) -> BoxFuture<'a, contextra_types::Result<contextra_ports::StorageStats>> {
        Box::pin(async move {
            Ok(contextra_ports::StorageStats {
                num_segments: 1,
                total_size_bytes: 0,
                memtable_size_bytes: 0,
            })
        })
    }
    fn pin_checkpoint<'a>(&'a self, _id: u64) -> BoxFuture<'a, contextra_types::Result<()>> {
        Box::pin(async move { Ok(()) })
    }
    fn unpin_checkpoint<'a>(&'a self, _id: u64) -> BoxFuture<'a, contextra_types::Result<()>> {
        Box::pin(async move { Ok(()) })
    }
    fn scan<'a>(
        &'a self,
        _start: std::ops::Bound<&'a [u8]>,
        _end: std::ops::Bound<&'a [u8]>,
        _: Option<usize>,
    ) -> BoxFuture<'a, contextra_types::Result<Vec<(bytes::Bytes, bytes::Bytes)>>> {
        Box::pin(async move { Ok(Vec::new()) })
    }
    fn scan_prefix<'a>(
        &'a self,
        prefix: &'a [u8],
    ) -> BoxFuture<'a, contextra_types::Result<Vec<(bytes::Bytes, bytes::Bytes)>>> {
        Box::pin(async move {
            let guard = self.store.read();
            let res = guard
                .range(prefix.to_vec()..)
                .take_while(|(k, _)| k.starts_with(prefix))
                .map(|(k, v)| {
                    (
                        bytes::Bytes::copy_from_slice(k),
                        bytes::Bytes::copy_from_slice(v),
                    )
                })
                .collect();
            Ok(res)
        })
    }
    fn scan_prefix_at<'a>(
        &'a self,
        prefix: &'a [u8],
        _seq_no: u64,
    ) -> BoxFuture<'a, contextra_types::Result<Vec<(bytes::Bytes, bytes::Bytes)>>> {
        Box::pin(async move { self.scan_prefix(prefix).await })
    }
}
