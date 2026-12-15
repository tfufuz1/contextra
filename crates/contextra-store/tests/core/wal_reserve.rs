//! `RESERVE` und `ReadOnlyDegraded` bei WAL-`ENOSPC` (`D-98`, `D-176`).

use crate::wal_crash_tail::{cfg, lies, neues_vfs, put};
use contextra_ports::vfs::{Vfs, VfsFile, VfsOpenOptions};
use contextra_ports::{CommitOutcome, CommitRequest, StagedOp, StorageEngine};
use contextra_store::io_seam::StoreIo;
use contextra_store::{LsmConfig, LsmStorage, StoreEnv};
use contextra_testkit::crash_vfs::{CrashPolicy, CrashVfs};
use contextra_types::{ContextraError, Result, TxId};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Arc;
use std::time::Duration;

const RESERVE_BYTES: u64 = 4096;

fn cfg_mit_reserve(dir: &Path, vfs: &CrashVfs) -> LsmConfig {
    LsmConfig {
        erase_reserve_bytes: RESERVE_BYTES,
        ..cfg(dir, vfs)
    }
}

/// Volle Platte: Solange `voll` gilt und `RESERVE` existiert, scheitert jedes Wachstum einer
/// WAL-Datei. Überschreiben belegter Blöcke gelingt, die Freigabe der Reserve schafft Platz.
struct VolleDisk {
    inner: CrashVfs,
    voll: Arc<AtomicBool>,
    reserve: PathBuf,
}

struct WalDatei {
    inner: Box<dyn VfsFile>,
    inner_vfs: CrashVfs,
    voll: Arc<AtomicBool>,
    reserve: PathBuf,
}

impl VfsFile for WalDatei {
    fn read_at(&self, buf: &mut [u8], offset: u64) -> std::io::Result<usize> {
        self.inner.read_at(buf, offset)
    }
    fn write_at(&self, buf: &[u8], offset: u64) -> std::io::Result<usize> {
        let waechst = offset + buf.len() as u64 > self.inner.len()?;
        if waechst
            && self.voll.load(Ordering::SeqCst)
            && self.inner_vfs.exists(&self.reserve).unwrap_or(true)
        {
            return Err(std::io::ErrorKind::StorageFull.into());
        }
        self.inner.write_at(buf, offset)
    }
    fn set_len(&self, len: u64) -> std::io::Result<()> {
        self.inner.set_len(len)
    }
    fn len(&self) -> std::io::Result<u64> {
        self.inner.len()
    }
    fn sync_data(&self) -> std::io::Result<()> {
        self.inner.sync_data()
    }
    fn sync_all(&self) -> std::io::Result<()> {
        self.inner.sync_all()
    }
}

impl Vfs for VolleDisk {
    fn open(&self, path: &Path, opts: &VfsOpenOptions) -> Result<Box<dyn VfsFile>> {
        let file = self.inner.open(path, opts)?;
        if path.extension().is_some_and(|e| e == "wal") {
            return Ok(Box::new(WalDatei {
                inner: file,
                inner_vfs: self.inner.clone(),
                voll: Arc::clone(&self.voll),
                reserve: self.reserve.clone(),
            }));
        }
        Ok(file)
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

struct Aufbau {
    _tmp: tempfile::TempDir,
    dir: PathBuf,
    vfs: CrashVfs,
    voll: Arc<AtomicBool>,
}

impl Aufbau {
    fn neu() -> Self {
        let tmp = tempfile::tempdir().expect("tempdir");
        let dir = tmp.path().to_path_buf();
        let vfs = neues_vfs(&dir);
        Self {
            _tmp: tmp,
            dir,
            vfs,
            voll: Arc::new(AtomicBool::new(false)),
        }
    }

    /// Der Platzprüfer meldet freien Platz genau dann, wenn die Platte nicht voll ist.
    fn config(&self) -> LsmConfig {
        let mut env = StoreEnv::with_io(StoreIo::new(Arc::new(VolleDisk {
            inner: self.vfs.clone(),
            voll: Arc::clone(&self.voll),
            reserve: self.reserve(),
        })));
        let voll = Arc::clone(&self.voll);
        env.free_space = Arc::new(move |_: &Path| {
            Ok(if voll.load(Ordering::SeqCst) {
                0
            } else {
                u64::MAX
            })
        });
        LsmConfig {
            env,
            ..cfg_mit_reserve(&self.dir, &self.vfs)
        }
    }

    fn reserve(&self) -> PathBuf {
        self.dir.join("RESERVE")
    }

    fn reserve_da(&self) -> bool {
        self.vfs.exists(&self.reserve()).expect("exists")
    }
}

async fn schreibe_put(s: &LsmStorage, value: Vec<u8>) -> CommitOutcome {
    s.submit_commit(CommitRequest::SubmitBatch {
        ops: vec![StagedOp::KvPut {
            key: b"voll".to_vec().into(),
            value: value.into(),
        }],
    })
    .await
}

async fn loesche(s: &LsmStorage, tx: u64, key: &[u8]) -> Result<()> {
    let tx = TxId::new(tx);
    s.delete(tx, key).await?;
    s.commit(tx).await.map(drop)
}

/// Wachstum knapp und weit über die Vorabfüllung hinaus.
#[tokio::test]
async fn wal_enospc_mit_reserve_wird_read_only_statt_poisoned() {
    for value in [vec![0x5A; 1 << 20], vec![0x5A; 3 << 20]] {
        let a = Aufbau::neu();
        let s = LsmStorage::open(a.config()).await.expect("open");
        assert!(a.reserve_da(), "RESERVE beim Öffnen angelegt");
        assert_eq!(a.vfs.len(&a.reserve()).expect("len"), RESERVE_BYTES);
        put(&s, 1, b"k", b"v").await.expect("commit");
        put(&s, 2, b"weg", b"v").await.expect("commit");
        // Das Segment ist auf 1 MiB vorgefüllt; der nächste Wert braucht mehr.
        a.voll.store(true, Ordering::SeqCst);

        let outcome = schreibe_put(&s, value).await;
        assert!(
            matches!(
                outcome,
                CommitOutcome::Rejected(ContextraError::ReadOnlyDegraded)
            ),
            "{outcome:?}"
        );
        assert!(!s.is_poisoned());
        assert!(!a.reserve_da(), "RESERVE freigegeben");
        assert_eq!(lies(&s, b"k").await.as_deref(), Some(b"v".as_slice()));
        assert_eq!(lies(&s, b"voll").await, None);

        loesche(&s, 3, b"weg")
            .await
            .expect("Löschen bleibt möglich");
        assert_eq!(lies(&s, b"weg").await, None);
        assert!(matches!(
            put(&s, 4, b"x", b"y").await,
            Err(ContextraError::ReadOnlyDegraded)
        ));
        drop(s);

        let neu = a.vfs.restart(CrashPolicy::DropUnsynced);
        let s = LsmStorage::open(cfg_mit_reserve(&a.dir, &neu))
            .await
            .expect("reopen");
        assert_eq!(lies(&s, b"k").await.as_deref(), Some(b"v".as_slice()));
        assert_eq!(lies(&s, b"weg").await, None);
        assert_eq!(lies(&s, b"voll").await, None);
        put(&s, 5, b"neu", b"w").await.expect("commit nach reopen");
    }
}

/// Kehrt der Platz zurück, entsteht die Reserve neu und Writes laufen ohne Neustart.
#[tokio::test(start_paused = true)]
async fn reserve_entsteht_neu_und_writes_laufen_weiter() {
    let a = Aufbau::neu();
    let s = LsmStorage::open(a.config()).await.expect("open");
    a.voll.store(true, Ordering::SeqCst);
    let outcome = schreibe_put(&s, vec![1; 3 << 20]).await;
    assert!(matches!(outcome, CommitOutcome::Rejected(_)), "{outcome:?}");

    a.voll.store(false, Ordering::SeqCst);
    for _ in 0..100 {
        if a.reserve_da() && !s.is_read_only_degraded() {
            break;
        }
        tokio::time::sleep(Duration::from_secs(1)).await;
    }
    assert!(a.reserve_da());
    put(&s, 2, b"neu", b"w")
        .await
        .expect("commit ohne Neustart");
}

/// Scheitert schon die Reserve beim Öffnen am Platz, öffnet der Store lesend.
#[tokio::test]
async fn ohne_platz_fuer_reserve_oeffnet_der_store_read_only() {
    let a = Aufbau::neu();
    let s = LsmStorage::open(a.config()).await.expect("open");
    put(&s, 1, b"k", b"v").await.expect("commit");
    s.close().await.expect("close");
    a.vfs.remove_file(&a.reserve()).expect("remove");
    a.vfs.fail_write(
        &a.reserve(),
        0,
        contextra_testkit::crash_vfs::ErrKind::NoSpace,
    );

    let s = LsmStorage::open(a.config()).await.expect("open ohne Platz");
    assert!(!a.reserve_da());
    assert_eq!(lies(&s, b"k").await.as_deref(), Some(b"v".as_slice()));
    assert!(matches!(
        put(&s, 2, b"x", b"y").await,
        Err(ContextraError::ReadOnlyDegraded)
    ));
}
