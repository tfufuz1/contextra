//! Schritt 3 (`D-123`): `install.key` und deterministische Packer-Marker (`I-CRY-2`).

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};
use std::sync::Mutex;

use contextra_crypto::InstallKey;
use contextra_ports::Vfs;
use contextra_types::{ContextraError, Result};

#[derive(Default)]
struct MemVfs {
    dateien: Mutex<BTreeMap<PathBuf, Vec<u8>>>,
    schreibfehler: Mutex<bool>,
    lesezugriffe: Mutex<usize>,
}

fn io(kind: std::io::ErrorKind) -> ContextraError {
    ContextraError::Io(std::io::Error::new(kind, "test"))
}

impl Vfs for MemVfs {
    fn read(&self, path: &Path) -> Result<Vec<u8>> {
        *self.lesezugriffe.lock().expect("lock") += 1;
        let d = self.dateien.lock().expect("lock");
        d.get(path)
            .cloned()
            .ok_or_else(|| io(std::io::ErrorKind::NotFound))
    }
    fn write_atomic(&self, _path: &Path, _data: &[u8]) -> Result<()> {
        Err(io(std::io::ErrorKind::Unsupported))
    }
    fn write_atomic_private(&self, path: &Path, data: &[u8]) -> Result<()> {
        if *self.schreibfehler.lock().expect("lock") {
            return Err(io(std::io::ErrorKind::Other));
        }
        self.dateien
            .lock()
            .expect("lock")
            .insert(path.to_path_buf(), data.to_vec());
        Ok(())
    }
    fn create_dir_all(&self, _path: &Path) -> Result<()> {
        Ok(())
    }
    fn remove_file(&self, path: &Path) -> Result<()> {
        self.dateien.lock().expect("lock").remove(path);
        Ok(())
    }
    fn exists(&self, path: &Path) -> Result<bool> {
        Ok(self.dateien.lock().expect("lock").contains_key(path))
    }
    fn len(&self, path: &Path) -> Result<u64> {
        let d = self.dateien.lock().expect("lock");
        d.get(path)
            .map(|b| b.len() as u64)
            .ok_or_else(|| io(std::io::ErrorKind::NotFound))
    }
    fn list_dir(&self, _path: &Path) -> Result<Vec<String>> {
        Ok(Vec::new())
    }
    fn sync_dir(&self, _path: &Path) -> Result<()> {
        Ok(())
    }
}

#[test]
fn gleicher_text_gleicher_marker_und_erneutes_laden_stabil() {
    let vfs = MemVfs::default();
    let dir = Path::new("/store");
    let a = InstallKey::load_or_create(&vfs, dir).expect("anlegen");
    let b = InstallKey::load_or_create(&vfs, dir).expect("laden");
    assert_eq!(
        a.marker("Blocktext").expect("marker"),
        a.marker("Blocktext").expect("marker")
    );
    assert_eq!(
        a.marker("Blocktext").expect("marker"),
        b.marker("Blocktext").expect("marker")
    );
    assert_ne!(
        a.marker("Blocktext").expect("marker"),
        a.marker("anderer Text").expect("marker")
    );
    let gespeichert = vfs.read(&dir.join("install.key")).expect("Datei");
    assert_eq!(gespeichert.len(), 32);
}

#[test]
fn anderer_install_key_anderer_marker() {
    let a = InstallKey::load_or_create(&MemVfs::default(), Path::new("/a")).expect("a");
    let b = InstallKey::load_or_create(&MemVfs::default(), Path::new("/b")).expect("b");
    assert_ne!(
        a.marker("Text").expect("marker"),
        b.marker("Text").expect("marker")
    );
}

#[test]
fn beschaedigte_datei_wird_nicht_still_ersetzt() {
    let vfs = MemVfs::default();
    let dir = Path::new("/store");
    vfs.write_atomic_private(&dir.join("install.key"), b"zu kurz")
        .expect("setup");
    assert!(InstallKey::load_or_create(&vfs, dir).is_err());
    assert_eq!(
        vfs.read(&dir.join("install.key")).expect("Datei"),
        b"zu kurz"
    );
}

#[test]
fn zu_grosse_datei_wird_vor_dem_lesen_abgelehnt() {
    let vfs = MemVfs::default();
    let dir = Path::new("/store");
    vfs.write_atomic_private(&dir.join("install.key"), &[7; 4096])
        .expect("setup");
    assert!(InstallKey::load_or_create(&vfs, dir).is_err());
    assert_eq!(*vfs.lesezugriffe.lock().expect("lock"), 0);
}

#[test]
fn schreibfehler_ist_err_und_hinterlaesst_keine_datei() {
    let vfs = MemVfs::default();
    *vfs.schreibfehler.lock().expect("lock") = true;
    assert!(InstallKey::load_or_create(&vfs, Path::new("/store")).is_err());
    assert!(vfs.dateien.lock().expect("lock").is_empty());
}

#[test]
fn debug_zeigt_kein_schluesselmaterial() {
    let k = InstallKey::load_or_create(&MemVfs::default(), Path::new("/x")).expect("k");
    assert!(format!("{k:?}").contains("REDACTED"));
}
