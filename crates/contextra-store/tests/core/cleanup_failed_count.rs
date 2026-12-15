//! B-41a (`D-182`): Ein fehlgeschlagenes Aufräumen beim Öffnen bricht das Öffnen nicht ab,
//! sondern zählt in `OpenReport::cleanup_failed_total`.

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

/// VFS-Hülle: `remove_file` auf `*.tmp`-Dateien schlägt fehl, solange `fail` gesetzt ist.
struct FailTmpRemoveVfs {
    inner: RealFs,
    fail: Arc<AtomicBool>,
}

impl Vfs for FailTmpRemoveVfs {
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
        let is_tmp = path.extension().is_some_and(|ext| ext == "tmp");
        if is_tmp && self.fail.load(Ordering::Acquire) {
            return Err(ContextraError::Io(std::io::Error::other(
                "simulated remove failure",
            )));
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

fn config_with(dir: &Path, fail: Arc<AtomicBool>) -> LsmConfig {
    let vfs = Arc::new(FailTmpRemoveVfs {
        inner: RealFs,
        fail,
    });
    LsmConfig {
        path: dir.to_path_buf(),
        env: contextra_store::StoreEnv::with_io(StoreIo::new(vfs)),
        ..Default::default()
    }
}

#[tokio::test]
async fn failed_cleanup_is_counted_and_open_succeeds() {
    let dir = TempDir::new().expect("create temp dir");
    let fail = Arc::new(AtomicBool::new(false));

    {
        let storage = LsmStorage::open(config_with(dir.path(), Arc::clone(&fail)))
            .await
            .expect("initial open");
        let tx = TxId::new(1);
        storage.put(tx, b"k1", b"v1").await.expect("put");
        storage.commit(tx).await.expect("commit");
        drop(storage);
    }

    // Müll aus einem abgebrochenen Lauf: wird beim Öffnen entfernt, das Entfernen schlägt fehl.
    let junk = dir.path().join("leftover-junk.tmp");
    std::fs::write(&junk, b"junk").expect("write junk");

    fail.store(true, Ordering::Release);
    let reopened = LsmStorage::open(config_with(dir.path(), Arc::clone(&fail)))
        .await
        .expect("open must not fail on a failed cleanup");
    assert_eq!(reopened.open_report().cleanup_failed_total, 1);
    assert!(junk.exists(), "die Datei bleibt liegen");
    drop(reopened);

    // Beim nächsten Öffnen ohne Fehler wird sie entfernt und nichts gezählt.
    fail.store(false, Ordering::Release);
    let again = LsmStorage::open(config_with(dir.path(), Arc::clone(&fail)))
        .await
        .expect("second open");
    assert_eq!(again.open_report().cleanup_failed_total, 0);
    assert!(!junk.exists(), "der nächste Öffnen räumt sie weg");
}
