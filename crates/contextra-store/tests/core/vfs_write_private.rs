//! `Vfs::write_atomic_private` (`D-123`): Datei nur für den Eigentümer, atomar, ohne Rechte-Fenster.

use contextra_ports::Vfs;
use contextra_store::RealFs;
use tempfile::TempDir;

#[cfg(unix)]
#[test]
fn private_datei_hat_modus_0600_und_inhalt() {
    use std::os::unix::fs::PermissionsExt;
    let dir = TempDir::new().unwrap();
    let ziel = dir.path().join("install.key");
    RealFs.write_atomic_private(&ziel, &[7u8; 32]).unwrap();
    assert_eq!(std::fs::read(&ziel).unwrap(), vec![7u8; 32]);
    let mode = std::fs::metadata(&ziel).unwrap().permissions().mode();
    assert_eq!(mode & 0o777, 0o600, "Modus {mode:o}");
}

#[cfg(unix)]
#[test]
fn ersetzen_haelt_0600_und_hinterlaesst_keine_temp_datei() {
    use std::os::unix::fs::PermissionsExt;
    let dir = TempDir::new().unwrap();
    let ziel = dir.path().join("install.key");
    std::fs::write(&ziel, b"alt").unwrap();
    std::fs::set_permissions(&ziel, std::fs::Permissions::from_mode(0o644)).unwrap();
    RealFs.write_atomic_private(&ziel, b"neu").unwrap();
    assert_eq!(std::fs::read(&ziel).unwrap(), b"neu");
    assert_eq!(
        std::fs::metadata(&ziel).unwrap().permissions().mode() & 0o777,
        0o600
    );
    let reste: Vec<_> = std::fs::read_dir(dir.path()).unwrap().collect();
    assert_eq!(reste.len(), 1, "nur Zieldatei erwartet: {reste:?}");
}

#[cfg(windows)]
#[test]
fn private_datei_hat_eigentuemer_acl() {
    let dir = TempDir::new().unwrap();
    let ziel = dir.path().join("install.key");
    RealFs.write_atomic_private(&ziel, &[7u8; 32]).unwrap();
    contextra_sys::verify_file_acl_owner_only(&ziel).unwrap();
}
