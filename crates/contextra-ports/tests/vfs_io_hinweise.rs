//! Vertragstest `B-150`: `open_direct`, `advise_dontneed`, `advise_random` auf `Vfs`.

#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use std::path::Path;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;

use contextra_ports::{ContextraError, Result, Vfs, VfsFile};

/// Minimales `Vfs` ohne Überschreibung der neuen Methoden.
struct Minimal;

fn unbenutzt<T>() -> Result<T> {
    Err(ContextraError::Internal("im Test unbenutzt".into()))
}

impl Vfs for Minimal {
    fn read(&self, _: &Path) -> Result<Vec<u8>> {
        unbenutzt()
    }
    fn write_atomic(&self, _: &Path, _: &[u8]) -> Result<()> {
        unbenutzt()
    }
    fn create_dir_all(&self, _: &Path) -> Result<()> {
        unbenutzt()
    }
    fn remove_file(&self, _: &Path) -> Result<()> {
        unbenutzt()
    }
    fn exists(&self, _: &Path) -> Result<bool> {
        unbenutzt()
    }
    fn len(&self, _: &Path) -> Result<u64> {
        unbenutzt()
    }
    fn list_dir(&self, _: &Path) -> Result<Vec<String>> {
        unbenutzt()
    }
    fn sync_dir(&self, _: &Path) -> Result<()> {
        unbenutzt()
    }
}

/// `Vfs`, das die neuen Hinweise zählt (prüft die Weiterleitung über `Arc`).
#[derive(Default)]
struct Zaehler {
    dontneed: AtomicUsize,
    random: AtomicUsize,
}

impl Vfs for Zaehler {
    fn read(&self, p: &Path) -> Result<Vec<u8>> {
        Minimal.read(p)
    }
    fn write_atomic(&self, p: &Path, d: &[u8]) -> Result<()> {
        Minimal.write_atomic(p, d)
    }
    fn create_dir_all(&self, p: &Path) -> Result<()> {
        Minimal.create_dir_all(p)
    }
    fn remove_file(&self, p: &Path) -> Result<()> {
        Minimal.remove_file(p)
    }
    fn exists(&self, p: &Path) -> Result<bool> {
        Minimal.exists(p)
    }
    fn len(&self, p: &Path) -> Result<u64> {
        Minimal.len(p)
    }
    fn list_dir(&self, p: &Path) -> Result<Vec<String>> {
        Minimal.list_dir(p)
    }
    fn sync_dir(&self, p: &Path) -> Result<()> {
        Minimal.sync_dir(p)
    }
    fn advise_dontneed(&self, _: &dyn VfsFile, _: u64, _: u64) {
        self.dontneed.fetch_add(1, Ordering::SeqCst);
    }
    fn advise_random(&self, _: &dyn VfsFile) {
        self.random.fetch_add(1, Ordering::SeqCst);
    }
}

struct Datei;

impl VfsFile for Datei {
    fn read_at(&self, _: &mut [u8], _: u64) -> std::io::Result<usize> {
        Ok(0)
    }
    fn write_at(&self, b: &[u8], _: u64) -> std::io::Result<usize> {
        Ok(b.len())
    }
    fn set_len(&self, _: u64) -> std::io::Result<()> {
        Ok(())
    }
    fn len(&self) -> std::io::Result<u64> {
        Ok(0)
    }
    fn sync_data(&self) -> std::io::Result<()> {
        Ok(())
    }
    fn sync_all(&self) -> std::io::Result<()> {
        Ok(())
    }
}

#[test]
fn open_direct_default_ist_unsupported() {
    let Err(ContextraError::Io(e)) = Minimal.open_direct(Path::new("x")) else {
        panic!("open_direct muss Io(Unsupported) liefern");
    };
    assert_eq!(e.kind(), std::io::ErrorKind::Unsupported);
}

#[test]
fn advise_defaults_sind_noop() {
    Minimal.advise_dontneed(&Datei, 0, 4096);
    Minimal.advise_random(&Datei);
}

#[test]
fn arc_leitet_hinweise_an_ueberschreibung_weiter() {
    let z = Arc::new(Zaehler::default());
    z.advise_dontneed(&Datei, 0, 1);
    z.advise_random(&Datei);
    assert_eq!(z.dontneed.load(Ordering::SeqCst), 1);
    assert_eq!(z.random.load(Ordering::SeqCst), 1);
    assert!(matches!(
        z.open_direct(Path::new("x")),
        Err(ContextraError::Io(_))
    ));
}
