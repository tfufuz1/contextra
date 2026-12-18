//! WPS-07 (`SB-09`, `I-STO-11`): WAL-Writer Hot Path.
//!
//! `T-WAL-1`: Der Aktor öffnet ein WAL-Segment genau einmal zum Schreiben und
//! führt je Batch genau ein `fsync` aus, statt das Segment je Gruppe neu zu öffnen.
#![allow(
    clippy::disallowed_methods,
    reason = "D-93 gilt für Produktionscode; Tests werten Ok/Err gezielt aus"
)]

use contextra_ports::{CommitOutcome, CommitRequest, Vfs, VfsFile, VfsOpenOptions};
use contextra_store::io_seam::{RealFs, StoreIo};
use contextra_store::{LsmConfig, LsmStorage};
use contextra_types::{CollectionName, Result, TenantId};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::Arc;
use tempfile::tempdir;

#[derive(Default)]
struct Counts {
    wal_write_opens: AtomicU64,
    wal_syncs: AtomicU64,
}

fn is_wal(p: &Path) -> bool {
    p.extension().is_some_and(|e| e == "wal")
}

struct CountingFile {
    inner: Box<dyn VfsFile>,
    counts: Arc<Counts>,
}

impl VfsFile for CountingFile {
    fn read_at(&self, buf: &mut [u8], offset: u64) -> std::io::Result<usize> {
        self.inner.read_at(buf, offset)
    }
    fn write_at(&self, buf: &[u8], offset: u64) -> std::io::Result<usize> {
        self.inner.write_at(buf, offset)
    }
    fn set_len(&self, len: u64) -> std::io::Result<()> {
        self.inner.set_len(len)
    }
    fn len(&self) -> std::io::Result<u64> {
        self.inner.len()
    }
    fn sync_data(&self) -> std::io::Result<()> {
        self.counts.wal_syncs.fetch_add(1, Ordering::SeqCst);
        self.inner.sync_data()
    }
    fn sync_all(&self) -> std::io::Result<()> {
        self.counts.wal_syncs.fetch_add(1, Ordering::SeqCst);
        self.inner.sync_all()
    }
}

struct CountingVfs {
    counts: Arc<Counts>,
}

impl Vfs for CountingVfs {
    fn open(&self, p: &Path, o: &VfsOpenOptions) -> Result<Box<dyn VfsFile>> {
        let inner = RealFs.open(p, o)?;
        if is_wal(p) && o.write {
            self.counts.wal_write_opens.fetch_add(1, Ordering::SeqCst);
            return Ok(Box::new(CountingFile {
                inner,
                counts: Arc::clone(&self.counts),
            }));
        }
        Ok(inner)
    }
    fn read(&self, p: &Path) -> Result<Vec<u8>> {
        RealFs.read(p)
    }
    fn write_atomic(&self, p: &Path, d: &[u8]) -> Result<()> {
        RealFs.write_atomic(p, d)
    }
    fn create_dir_all(&self, p: &Path) -> Result<()> {
        RealFs.create_dir_all(p)
    }
    fn remove_file(&self, p: &Path) -> Result<()> {
        RealFs.remove_file(p)
    }
    fn rename(&self, f: &Path, t: &Path) -> Result<()> {
        RealFs.rename(f, t)
    }
    fn read_dir(&self, p: &Path) -> Result<Vec<PathBuf>> {
        RealFs.read_dir(p)
    }
    fn exists(&self, p: &Path) -> Result<bool> {
        RealFs.exists(p)
    }
    fn len(&self, p: &Path) -> Result<u64> {
        RealFs.len(p)
    }
    fn set_readonly(&self, p: &Path) -> Result<()> {
        RealFs.set_readonly(p)
    }
    fn list_dir(&self, p: &Path) -> Result<Vec<String>> {
        RealFs.list_dir(p)
    }
    fn sync_dir(&self, p: &Path) -> Result<()> {
        RealFs.sync_dir(p)
    }
}

/// `T-WAL-1`: Sequenzielle Commits (je einer pro Batch) in einem Segment:
/// genau ein schreibendes `open`, genau ein `fsync` je Batch.
#[tokio::test]
async fn t_wal_1_one_fsync_per_batch_one_open_per_segment() {
    let dir = tempdir().unwrap();
    let counts = Arc::new(Counts::default());
    let vfs = Arc::new(CountingVfs {
        counts: Arc::clone(&counts),
    });
    let cfg = LsmConfig {
        path: dir.path().to_path_buf(),
        env: contextra_store::StoreEnv::with_io(StoreIo::new(vfs)),
        ..Default::default()
    };
    let store = LsmStorage::new(cfg).await.unwrap();
    // Öffnen (Recovery/Inventur) zählt nicht; gemessen wird nur der Commit-Pfad.
    counts.wal_write_opens.store(0, Ordering::SeqCst);
    counts.wal_syncs.store(0, Ordering::SeqCst);

    const N: u64 = 20;
    for i in 0..N {
        let out = store
            .submit_commit(CommitRequest::CreateCollection {
                tenant: TenantId::SYSTEM,
                name: CollectionName::try_new(format!("c{i}")).unwrap(),
                expected_dim: None,
                fingerprint_bytes: None,
            })
            .await;
        assert!(matches!(out, CommitOutcome::Committed(_)), "{out:?}");
    }

    let opens = counts.wal_write_opens.load(Ordering::SeqCst);
    let syncs = counts.wal_syncs.load(Ordering::SeqCst);
    assert!(opens <= 1, "WAL-Segment {opens}× geöffnet, erwartet ≤ 1");
    assert_eq!(syncs, N, "genau ein fsync je Batch");
    store.close().await.unwrap();
}
