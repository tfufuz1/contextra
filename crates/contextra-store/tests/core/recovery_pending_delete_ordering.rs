#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
#![allow(
    clippy::disallowed_methods,
    reason = "D-93 gilt für Produktionscode; Tests werten Ok/Err gezielt aus"
)]

use contextra_ports::{ContextraError, Result, StorageEngine, Vfs, VfsFile, VfsOpenOptions};
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_store::{RealFs, StoreIo};
use contextra_types::TxId;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tempfile::TempDir;

/// VFS wrapper that simulates a crash between `write_atomic(pending-delete.list)`
/// and `remove_file(wal-*.log[.uuid])` by failing `remove_file` on WAL files.
struct BlockWalUnlinkVfs {
    inner: RealFs,
    block_wal_unlink: Arc<AtomicBool>,
}

impl Vfs for BlockWalUnlinkVfs {
    fn open(&self, path: &Path, opts: &VfsOpenOptions) -> Result<Box<dyn VfsFile>> {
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
        if self.block_wal_unlink.load(Ordering::Acquire) {
            let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
            let is_wal = name == "wal.log"
                || name == "wal.log.uuid"
                || (name.starts_with("wal")
                    && (name.ends_with(".wal")
                        || name.ends_with(".wal.uuid")
                        || name.ends_with(".log")
                        || name.ends_with(".log.uuid")));
            if is_wal {
                return Err(ContextraError::Io(std::io::Error::other(
                    "simulated kill before WAL unlink",
                )));
            }
        }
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

#[tokio::test]
async fn open_succeeds_when_old_wal_is_in_pending_delete_list() {
    let dir = TempDir::new().expect("create temp dir");
    let block_wal_unlink = Arc::new(AtomicBool::new(true));
    let vfs = Arc::new(BlockWalUnlinkVfs {
        inner: RealFs,
        block_wal_unlink: Arc::clone(&block_wal_unlink),
    });

    {
        let cfg = LsmConfig {
            path: dir.path().to_path_buf(),
            env: contextra_store::StoreEnv::with_io(StoreIo::new(vfs)),
            ..Default::default()
        };
        let storage = LsmStorage::open(cfg).await.expect("initial open");

        let tx1 = TxId::new(1);
        storage.put(tx1, b"k1", b"v1").await.expect("put k1");
        storage.put(tx1, b"k2", b"v2").await.expect("put k2");
        storage.commit(tx1).await.expect("commit tx1");

        // Flush rotates WAL (wal.log -> wal-000...000.log), commits SSTable + MANIFEST,
        // writes old WAL + .uuid to pending-delete.list, and fails remove_file.
        storage.force_flush().await.expect("force_flush 1");

        let tx2 = TxId::new(2);
        storage.put(tx2, b"k3", b"v3").await.expect("put k3");
        storage.commit(tx2).await.expect("commit tx2");

        // Second flush creates wal-000...001.log so we have >= 2 wal-*.log generations too.
        storage.force_flush().await.expect("force_flush 2");

        let tx3 = TxId::new(3);
        storage.put(tx3, b"k4", b"v4").await.expect("put k4");
        storage.commit(tx3).await.expect("commit tx3");

        drop(storage);
    }

    // Verify precondition: >= 2 WAL files exist on disk alongside pending-delete.list.
    let wal_count = std::fs::read_dir(dir.path())
        .expect("read data dir")
        .filter_map(|e| e.ok())
        .filter(|e| {
            let name = e.file_name();
            let s = name.to_string_lossy();
            s.starts_with("wal") && (s.ends_with(".wal") || s.ends_with(".log"))
        })
        .count();
    assert!(
        wal_count >= 2,
        "expected at least 2 WAL files on disk, found {wal_count}"
    );

    let pdl_path = dir.path().join("erasure").join("pending-delete.list");
    assert!(
        pdl_path.exists(),
        "expected pending-delete.list to exist at {}",
        pdl_path.display()
    );

    // Reopen with normal RealFs: drain_pending will delete the old WAL.
    // This must NOT fail WAL replay with NotFound.
    let reopen_cfg = LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    };
    let reopened = LsmStorage::open(reopen_cfg)
        .await
        .expect("LsmStorage::open must succeed when old WAL is in pending-delete.list");

    assert_eq!(
        reopened.get(b"k1").await.expect("get k1").as_deref(),
        Some(b"v1".as_slice())
    );
    assert_eq!(
        reopened.get(b"k2").await.expect("get k2").as_deref(),
        Some(b"v2".as_slice())
    );
    assert_eq!(
        reopened.get(b"k3").await.expect("get k3").as_deref(),
        Some(b"v3".as_slice())
    );
    assert_eq!(
        reopened.get(b"k4").await.expect("get k4").as_deref(),
        Some(b"v4".as_slice())
    );
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum StartupCleanupFault {
    PendingListWrite,
    WalRemoveFile,
    DirSyncAfterRemove,
}

struct StartupCleanupFaultVfs {
    inner: RealFs,
    fault: Arc<std::sync::Mutex<StartupCleanupFault>>,
    wal_removed_observed: Arc<AtomicBool>,
}

impl StartupCleanupFaultVfs {
    fn is_wal_file(path: &Path) -> bool {
        let name = path.file_name().and_then(|n| n.to_str()).unwrap_or("");
        name == "wal.log"
            || name == "wal.log.uuid"
            || (name.starts_with("wal")
                && (name.ends_with(".wal")
                    || name.ends_with(".wal.uuid")
                    || name.ends_with(".log")
                    || name.ends_with(".log.uuid")))
    }
}

impl Vfs for StartupCleanupFaultVfs {
    fn open(&self, path: &Path, opts: &VfsOpenOptions) -> Result<Box<dyn VfsFile>> {
        self.inner.open(path, opts)
    }

    fn read(&self, path: &Path) -> Result<Vec<u8>> {
        self.inner.read(path)
    }

    fn write_atomic(&self, path: &Path, data: &[u8]) -> Result<()> {
        let fault = *self.fault.lock().unwrap();
        if fault == StartupCleanupFault::PendingListWrite
            && path.file_name().and_then(|n| n.to_str()) == Some("pending-delete.list")
        {
            return Err(ContextraError::Io(std::io::Error::other(
                "injected fault before pending-delete.list write_atomic",
            )));
        }
        self.inner.write_atomic(path, data)
    }

    fn create_dir_all(&self, path: &Path) -> Result<()> {
        self.inner.create_dir_all(path)
    }

    fn remove_file(&self, path: &Path) -> Result<()> {
        let fault = *self.fault.lock().unwrap();
        if fault == StartupCleanupFault::WalRemoveFile && Self::is_wal_file(path) {
            return Err(ContextraError::Io(std::io::Error::other(
                "injected fault before WAL remove_file",
            )));
        }
        let res = self.inner.remove_file(path);
        if res.is_ok() && Self::is_wal_file(path) {
            self.wal_removed_observed.store(true, Ordering::Release);
        }
        res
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
        let fault = *self.fault.lock().unwrap();
        // Genau einmal: gemeint ist der `sync_dir` des Aufräumens. Ein dauerhaft scheiternder
        // `sync_dir` muss das Öffnen abbrechen, weil auch das Neuschreiben des letzten
        // WAL-Segments ihn braucht (`oeffnen_ohne_verzeichnis_sync_scheitert` im Fault-Ziel).
        if fault == StartupCleanupFault::DirSyncAfterRemove
            && self.wal_removed_observed.swap(false, Ordering::AcqRel)
        {
            return Err(ContextraError::Io(std::io::Error::other(
                "injected fault after remove_file before sync_dir",
            )));
        }
        self.inner.sync_dir(path)
    }
}

async fn run_startup_cleanup_crash_scenario(fault_kind: StartupCleanupFault) {
    let dir = TempDir::new().expect("create temp dir");
    let fault = Arc::new(std::sync::Mutex::new(StartupCleanupFault::PendingListWrite));
    let wal_removed_observed = Arc::new(AtomicBool::new(false));
    let vfs = Arc::new(StartupCleanupFaultVfs {
        inner: RealFs,
        fault: Arc::clone(&fault),
        wal_removed_observed: Arc::clone(&wal_removed_observed),
    });

    // Step 1: Create two WAL generations without deleting the first one,
    // and leave uncommitted-to-SSTable data in the second WAL so the next
    // LsmStorage::open performs a startup flush + old WAL cleanup.
    {
        let cfg = LsmConfig {
            path: dir.path().to_path_buf(),
            env: contextra_store::StoreEnv::with_io(StoreIo::new(Arc::clone(&vfs) as Arc<dyn Vfs>)),
            ..Default::default()
        };
        let storage = LsmStorage::open(cfg).await.expect("initial open");

        let tx1 = TxId::new(1);
        storage.put(tx1, b"k1", b"v1").await.expect("put k1");
        storage.commit(tx1).await.expect("commit tx1");
        storage.force_flush().await.expect("force_flush");

        let tx2 = TxId::new(2);
        storage.put(tx2, b"k2", b"v2").await.expect("put k2");
        storage.commit(tx2).await.expect("commit tx2");

        drop(storage);
    }

    // Step 2: Reopen with the target startup-cleanup fault active.
    *fault.lock().unwrap() = fault_kind;
    wal_removed_observed.store(false, Ordering::Release);
    {
        let cfg = LsmConfig {
            path: dir.path().to_path_buf(),
            env: contextra_store::StoreEnv::with_io(StoreIo::new(Arc::clone(&vfs) as Arc<dyn Vfs>)),
            ..Default::default()
        };
        let storage = LsmStorage::open(cfg)
            .await
            .expect("open with injected cleanup fault");
        drop(storage);
    }

    // Step 3: Reopen cleanly with RealFs and verify all committed data is intact.
    let clean_cfg = LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    };
    let recovered = LsmStorage::open(clean_cfg)
        .await
        .expect("reopen after startup cleanup crash must succeed");

    assert_eq!(
        recovered.get(b"k1").await.expect("get k1").as_deref(),
        Some(b"v1".as_slice())
    );
    assert_eq!(
        recovered.get(b"k2").await.expect("get k2").as_deref(),
        Some(b"v2".as_slice())
    );
}

#[tokio::test]
async fn crash_after_startup_flush_before_pending_entry() {
    run_startup_cleanup_crash_scenario(StartupCleanupFault::PendingListWrite).await;
}

#[tokio::test]
async fn crash_after_pending_entry_before_remove_file() {
    run_startup_cleanup_crash_scenario(StartupCleanupFault::WalRemoveFile).await;
}

#[tokio::test]
async fn crash_after_remove_file_before_dir_sync() {
    run_startup_cleanup_crash_scenario(StartupCleanupFault::DirSyncAfterRemove).await;
}
