#![allow(
    clippy::disallowed_methods,
    reason = "D-93 gilt für Produktionscode; Tests werten Ok/Err gezielt aus"
)]
use contextra_ports::{StorageEngine, Vfs, VfsFile, VfsOpenOptions};
use contextra_store::io_seam::{RealFs, StoreIo};
use contextra_store::lsm::{LsmConfig, LsmStorage};
use contextra_types::{ContextraError, Result, TxId};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use tempfile::tempdir;

/// VFS wrapper that delegates to `RealFs` but fails `.sst` file creation when armed.
/// Works deterministically under both root and non-root environments (DEC-29).
struct FailSstCreateVfs {
    inner: RealFs,
    fail_sst: Arc<AtomicBool>,
}

impl Vfs for FailSstCreateVfs {
    fn open(&self, path: &Path, opts: &VfsOpenOptions) -> Result<Box<dyn VfsFile>> {
        if self.fail_sst.load(Ordering::Acquire)
            && path.extension().and_then(|e| e.to_str()) == Some("sst")
        {
            return Err(ContextraError::Io(std::io::Error::new(
                std::io::ErrorKind::PermissionDenied,
                "injected SSTable creation failure",
            )));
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

    fn list_dir(&self, path: &Path) -> Result<Vec<String>> {
        self.inner.list_dir(path)
    }

    fn sync_dir(&self, path: &Path) -> Result<()> {
        self.inner.sync_dir(path)
    }

    fn set_readonly(&self, path: &Path) -> Result<()> {
        self.inner.set_readonly(path)
    }
}

#[tokio::test]
async fn test_flush_durability_on_failure() -> Result<()> {
    let dir = tempdir().unwrap();
    let fail_sst = Arc::new(AtomicBool::new(false));
    let vfs = Arc::new(FailSstCreateVfs {
        inner: RealFs,
        fail_sst: Arc::clone(&fail_sst),
    });
    let config = LsmConfig {
        path: dir.path().to_path_buf(),
        env: contextra_store::StoreEnv::with_io(StoreIo::new(vfs)),
        ..Default::default()
    };
    let storage = LsmStorage::new(config).await.unwrap();

    // 1. Put data to ensure WAL has content
    let tx = TxId::new(1);
    storage.put(tx, b"key1", b"val1").await.unwrap();
    storage.commit(tx).await.unwrap();

    // 2. Find the WAL file
    let entries: Vec<_> = std::fs::read_dir(dir.path())
        .unwrap()
        .filter_map(|e| e.ok())
        .collect();

    let wal_path = entries
        .iter()
        .find(|e| {
            let name = e.file_name();
            let name_str = name.to_string_lossy();
            name_str.starts_with("wal")
                && (name_str.ends_with(".wal") || name_str.ends_with(".log"))
        })
        .expect("WAL file should exist")
        .path();

    assert!(wal_path.exists(), "WAL file must exist before flush");

    // 3. Inject SSTable creation failure via Fault VFS (root-safe)
    fail_sst.store(true, Ordering::Release);

    // 4. Trigger flush.
    let flush_result = storage.force_flush().await;
    assert!(
        flush_result.is_err(),
        "Flush must fail when SSTable creation fails"
    );

    // 5. CRITICAL CHECK: Does the WAL file still exist?
    assert!(
        wal_path.exists(),
        "WAL file MUST still exist if flush failed to persist SSTable"
    );

    Ok(())
}
