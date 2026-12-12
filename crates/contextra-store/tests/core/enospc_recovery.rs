//! `SB-33`: Nach ENOSPC kehrt der Store selbst in den Normalbetrieb zurück (SPEC §9.1).

use bytes::Bytes;
use contextra_ports::{CommitOutcome, CommitRequest, StagedOp, Vfs, VfsFile, VfsOpenOptions};
use contextra_store::io_seam::{RealFs, StoreEnv, StoreIo};
use contextra_store::lsm::{LsmConfig, LsmStorage, StorageHealth};
use contextra_types::{ContextraError, Result};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::Arc;
use std::time::Duration;

/// `RealFs`, das bei `full` keine neue SSTable anlegen kann.
struct FullDiskVfs {
    inner: RealFs,
    full: Arc<AtomicBool>,
}

impl Vfs for FullDiskVfs {
    fn open(&self, path: &Path, opts: &VfsOpenOptions) -> Result<Box<dyn VfsFile>> {
        let creates_sst = (opts.create || opts.create_new)
            && path
                .file_name()
                .is_some_and(|n| n.to_string_lossy().contains(".sst"));
        if creates_sst && self.full.load(Ordering::SeqCst) {
            return Err(ContextraError::Io(std::io::ErrorKind::StorageFull.into()));
        }
        self.inner.open(path, opts)
    }
    fn read(&self, path: &Path) -> Result<Vec<u8>> {
        self.inner.read(path)
    }
    fn write_atomic(&self, path: &Path, data: &[u8]) -> Result<()> {
        self.inner.write_atomic(path, data)
    }
    fn create_dir_all(&self, path: &Path) -> Result<()> {
        self.inner.create_dir_all(path)
    }
    fn remove_file(&self, path: &Path) -> Result<()> {
        self.inner.remove_file(path)
    }
    fn rename(&self, from: &Path, to: &Path) -> Result<()> {
        self.inner.rename(from, to)
    }
    fn read_dir(&self, path: &Path) -> Result<Vec<PathBuf>> {
        self.inner.read_dir(path)
    }
    fn exists(&self, path: &Path) -> Result<bool> {
        self.inner.exists(path)
    }
    fn len(&self, path: &Path) -> Result<u64> {
        self.inner.len(path)
    }
    fn set_readonly(&self, path: &Path) -> Result<()> {
        self.inner.set_readonly(path)
    }
    fn list_dir(&self, path: &Path) -> Result<Vec<String>> {
        self.inner.list_dir(path)
    }
    fn sync_dir(&self, path: &Path) -> Result<()> {
        self.inner.sync_dir(path)
    }
}

async fn put(store: &LsmStorage, key: &str) -> CommitOutcome {
    store
        .submit_commit(CommitRequest::SubmitBatch {
            ops: vec![StagedOp::KvPut {
                key: Bytes::from(key.to_owned()),
                value: Bytes::from(vec![7u8; 8 * 1024]),
            }],
        })
        .await
}

async fn eventually(what: &str, mut cond: impl FnMut() -> bool) {
    for _ in 0..600 {
        if cond() {
            return;
        }
        tokio::time::sleep(Duration::from_millis(20)).await;
    }
    panic!("nicht erreicht: {what}");
}

fn sst_count(dir: &Path) -> usize {
    std::fs::read_dir(dir)
        .expect("dir")
        .map(|e| e.expect("entry"))
        .filter(|e| e.path().extension().is_some_and(|x| x == "sst"))
        .count()
}

#[tokio::test]
async fn sb33_store_recovers_after_disk_space_is_freed() {
    let dir = tempfile::tempdir().expect("dir");
    let full = Arc::new(AtomicBool::new(true));
    let free = Arc::new(AtomicU64::new(0));
    let probes = Arc::new(AtomicU64::new(0));
    let mut env = StoreEnv::with_io(StoreIo::new(Arc::new(FullDiskVfs {
        inner: RealFs,
        full: Arc::clone(&full),
    })));
    let (free_probe, probe_count) = (Arc::clone(&free), Arc::clone(&probes));
    env.free_space = Arc::new(move |_: &Path| {
        probe_count.fetch_add(1, Ordering::SeqCst);
        Ok(free_probe.load(Ordering::SeqCst))
    });
    let store = LsmStorage::new(LsmConfig {
        path: dir.path().to_path_buf(),
        memtable_size_limit: 64 * 1024,
        env,
        ..Default::default()
    })
    .await
    .expect("open");

    for i in 0..10 {
        let _ = put(&store, &format!("a{i}")).await;
    }
    eventually("degradiert", || store.is_read_only_degraded()).await;
    assert_eq!(store.health(), StorageHealth::DiskFull);
    assert!(matches!(
        put(&store, "b").await,
        CommitOutcome::Rejected(ContextraError::ReadOnlyDegraded)
    ));

    // Zu wenig Platz: Der Store bleibt read-only.
    eventually("Prüfung bei vollem Datenträger", || {
        probes.load(Ordering::SeqCst) >= 1
    })
    .await;
    assert!(store.is_read_only_degraded());

    full.store(false, Ordering::SeqCst);
    free.store(u64::MAX, Ordering::SeqCst);
    eventually("Normalbetrieb", || !store.is_read_only_degraded()).await;
    // Der Flush läuft wieder, ohne dass ihn jemand von Hand anstößt.
    eventually("nachgeholter Flush", || sst_count(dir.path()) >= 1).await;
    let before = sst_count(dir.path());
    for i in 0..10 {
        let out = put(&store, &format!("c{i}")).await;
        assert!(matches!(out, CommitOutcome::Committed(_)), "{out:?}");
    }
    eventually("Auto-Flush nach Erholung", || {
        sst_count(dir.path()) > before
    })
    .await;
    eventually("gesund", || store.health() == StorageHealth::Healthy).await;
    store.close().await.expect("close");
}
