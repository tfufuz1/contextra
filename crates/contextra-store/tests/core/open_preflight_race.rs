//! SB-28 (`D-92`, `R-4`): Open-Vorprüfung und Neuanlage des MANIFEST.
//!
//! - Ein neues MANIFEST entsteht atomar samt `store_format = 8`; ein Abbruch mitten in der
//!   Neuanlage hinterlässt kein dauerhaft unöffenbares Verzeichnis.
//! - Die Vorprüfung vor der Verzeichnissperre (Format, `keys.hdr`) schützt nur das Verzeichnis
//!   bei Ablehnung (`D-92`). Maßgeblich ist die Prüfung unter der Sperre: ein Befund aus der
//!   Zeit davor darf nicht weiterverwendet werden.
#![allow(
    clippy::disallowed_methods,
    reason = "D-93 gilt für Produktionscode; Tests werten Ok/Err gezielt aus"
)]

use contextra_ports::{Vfs, VfsFile, VfsOpenOptions};
use contextra_store::io_seam::{RealFs, StoreIo};
use contextra_store::{LsmConfig, LsmStorage};
use contextra_types::{ContextraError, Result};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::mpsc;
use std::sync::{Arc, Mutex};
use tempfile::tempdir;

fn is_manifest(p: &Path) -> bool {
    p.file_name().and_then(|n| n.to_str()) == Some("MANIFEST")
}

fn is_keys_hdr(p: &Path) -> bool {
    p.file_name().and_then(|n| n.to_str()) == Some(contextra_crypto::keys_file::KEYS_FILE)
}

/// Delegiert an `RealFs`; Unterklassen überschreiben nur `open` bzw. `exists`.
macro_rules! delegate_vfs_rest {
    () => {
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
    };
}

// ---------------------------------------------------------------------------
// Abbruch während der Neuanlage
// ---------------------------------------------------------------------------

/// Lässt jeden Schreibzugriff auf ein MANIFEST-Handle nach dem ersten scheitern.
struct SecondManifestWriteFails {
    inner: Box<dyn VfsFile>,
    writes: Arc<AtomicU32>,
}

impl VfsFile for SecondManifestWriteFails {
    fn read_at(&self, buf: &mut [u8], offset: u64) -> std::io::Result<usize> {
        self.inner.read_at(buf, offset)
    }
    fn write_at(&self, buf: &[u8], offset: u64) -> std::io::Result<usize> {
        if self.writes.fetch_add(1, Ordering::SeqCst) >= 1 {
            return Err(std::io::Error::other("injizierter MANIFEST-Schreibfehler"));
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

struct ManifestWriteFaultVfs {
    writes: Arc<AtomicU32>,
}

impl Vfs for ManifestWriteFaultVfs {
    fn open(&self, p: &Path, o: &VfsOpenOptions) -> Result<Box<dyn VfsFile>> {
        let inner = RealFs.open(p, o)?;
        if is_manifest(p) && o.write {
            return Ok(Box::new(SecondManifestWriteFails {
                inner,
                writes: Arc::clone(&self.writes),
            }));
        }
        Ok(inner)
    }
    fn exists(&self, p: &Path) -> Result<bool> {
        RealFs.exists(p)
    }
    delegate_vfs_rest!();
}

/// Abbruch zwischen Header/Snapshot und `StoreFormat`: Das Verzeichnis muss danach öffenbar
/// bleiben. Vor SB-28 blieb ein MANIFEST ohne `store_format` zurück und jeder weitere Open
/// lehnte mit `UnsupportedStoreVersion` ab.
#[tokio::test]
async fn neuanlage_manifest_ohne_halbzustand() {
    let dir = tempdir().unwrap();
    let faulty = LsmConfig {
        path: dir.path().to_path_buf(),
        env: contextra_store::StoreEnv::with_io(StoreIo::new(Arc::new(ManifestWriteFaultVfs {
            writes: Arc::new(AtomicU32::new(0)),
        }))),
        ..Default::default()
    };
    if let Ok(store) = LsmStorage::new(faulty).await {
        store.close().await.unwrap();
    }

    let plain = LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    };
    let store = LsmStorage::new(plain)
        .await
        .expect("Verzeichnis nach Abbruch der Neuanlage muss öffenbar bleiben");
    store.close().await.unwrap();
}

// ---------------------------------------------------------------------------
// Veralteter Vorprüfungsbefund
// ---------------------------------------------------------------------------

/// Hält den Öffner nach der Vorprüfung an: `exists(keys.hdr)` liefert den Stand von vorher,
/// blockiert dann, bis der Test den Weg freigibt. So entsteht deterministisch das Fenster
/// zwischen Vorprüfung und Sperre, in dem ein anderer Öffner den Store anlegt.
struct PauseAfterPreflightVfs {
    armed: AtomicBool,
    paused: Mutex<Option<mpsc::Sender<()>>>,
    resume: Mutex<Option<mpsc::Receiver<()>>>,
}

impl Vfs for PauseAfterPreflightVfs {
    fn open(&self, p: &Path, o: &VfsOpenOptions) -> Result<Box<dyn VfsFile>> {
        RealFs.open(p, o)
    }
    fn exists(&self, p: &Path) -> Result<bool> {
        let answer = RealFs.exists(p)?;
        if is_keys_hdr(p) && self.armed.swap(false, Ordering::SeqCst) {
            if let Some(tx) = self.paused.lock().unwrap().take() {
                tx.send(()).unwrap();
            }
            if let Some(rx) = self.resume.lock().unwrap().take() {
                rx.recv().unwrap();
            }
        }
        Ok(answer)
    }
    delegate_vfs_rest!();
}

/// Startet Öffner B mit angehaltener Vorprüfung, führt `between` aus und lässt B weiterlaufen.
async fn open_with_stale_preflight<F, Fut>(b_config: LsmConfig, between: F) -> Result<LsmStorage>
where
    F: FnOnce() -> Fut,
    Fut: std::future::Future<Output = ()>,
{
    let (paused_tx, paused_rx) = mpsc::channel();
    let (resume_tx, resume_rx) = mpsc::channel();
    let vfs = Arc::new(PauseAfterPreflightVfs {
        armed: AtomicBool::new(true),
        paused: Mutex::new(Some(paused_tx)),
        resume: Mutex::new(Some(resume_rx)),
    });
    let cfg = LsmConfig {
        env: contextra_store::StoreEnv::with_io(StoreIo::new(vfs)),
        ..b_config
    };
    let b = tokio::spawn(async move { LsmStorage::new(cfg).await });
    tokio::task::spawn_blocking(move || paused_rx.recv().unwrap())
        .await
        .unwrap();
    between().await;
    resume_tx.send(()).unwrap();
    b.await.unwrap()
}

fn passphrase() -> Option<Arc<contextra_crypto::SecretString>> {
    Some(Arc::new(contextra_crypto::SecretString::new(
        "geheim-sb28".to_string(),
    )))
}

/// Ohne Passphrase darf kein verschlüsselter Store geöffnet werden, auch wenn `keys.hdr`
/// erst nach der Vorprüfung, aber vor der Sperre entstanden ist.
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn veraltete_vorpruefung_oeffnet_keinen_verschluesselten_store_ohne_passphrase() {
    let dir = tempdir().unwrap();
    let path = dir.path().to_path_buf();
    let a_path = path.clone();
    let res = open_with_stale_preflight(
        LsmConfig {
            path: path.clone(),
            ..Default::default()
        },
        || async move {
            let a = LsmStorage::new(LsmConfig {
                path: a_path,
                encryption_passphrase: passphrase(),
                ..Default::default()
            })
            .await
            .unwrap();
            a.close().await.unwrap();
        },
    )
    .await;
    match res {
        Err(ContextraError::InvalidInput(msg)) => {
            assert!(msg.contains("keys.hdr"), "unerwartete Meldung: {msg}");
        }
        Err(other) => panic!("falscher Ablehnungsgrund: {other:?}"),
        Ok(store) => {
            store.close().await.unwrap();
            panic!("verschlüsselter Store ohne Passphrase geöffnet");
        }
    }
}

/// Ein nach der Vorprüfung angelegter Store gilt unter der Sperre als bestehend: Die
/// Open-Inventur verschiebt verwaiste abgeleitete Dateien im ersten Schritt nach `orphan/` (WPS-05, `B-522`).
#[tokio::test(flavor = "multi_thread", worker_threads = 4)]
async fn veraltete_vorpruefung_ueberspringt_keine_open_inventur() {
    let dir = tempdir().unwrap();
    let path = dir.path().to_path_buf();
    let a_path = path.clone();
    let store = open_with_stale_preflight(
        LsmConfig {
            path: path.clone(),
            ..Default::default()
        },
        || async move {
            let a = LsmStorage::new(LsmConfig {
                path: a_path.clone(),
                ..Default::default()
            })
            .await
            .unwrap();
            a.close().await.unwrap();
            std::fs::write(a_path.join("time_index-99.bin"), b"verwaist").unwrap();
        },
    )
    .await
    .expect("Open nach fremder Neuanlage");
    let quarantined = store.open_report().orphan_derived_quarantined;
    let deleted = store.open_report().orphan_derived_deleted;
    let still_there = path.join("time_index-99.bin").exists();
    store.close().await.unwrap();
    assert!(
        !still_there && quarantined == 1 && deleted == 0,
        "Open-Inventur übersprungen oder falsch gestuft (veraltetes Fresh): quarantaene={quarantined}, entfernt={deleted}, Datei noch da={still_there}"
    );
}
