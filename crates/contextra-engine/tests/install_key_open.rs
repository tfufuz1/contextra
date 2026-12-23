//! CG-08: `Engine::open` darf `install.key` erst nach dem Öffnen des Stores anlegen.

#![allow(clippy::unwrap_used, clippy::panic)]

mod support;

use contextra_engine::Engine;

#[tokio::test]
async fn open_auf_neuem_pfad_gelingt() {
    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("neu");
    let cfg = support::disk_cfg(&dir);
    let res = Engine::open(cfg).await;
    assert!(
        res.is_ok(),
        "Öffnen auf neuem Pfad schlug fehl: {:?}",
        res.err()
    );
    assert!(
        dir.join("install.key").exists(),
        "install.key fehlt nach Öffnen"
    );
}

/// `B-746`: `install.key` wird über das `Vfs` des Stores geschrieben.
#[tokio::test]
async fn schreibfehler_beim_install_key_laesst_das_oeffnen_scheitern() {
    use contextra_testkit::crash_vfs::{CrashSeed, CrashVfs, ErrKind};

    let root = tempfile::tempdir().unwrap();
    let dir = root.path().join("neu");
    let vfs = CrashVfs::new(CrashSeed(0x746));
    vfs.fail_write(&dir.join("install.key"), 0, ErrKind::NoSpace);
    let error = Engine::open(support::crash_cfg(&vfs, &dir))
        .await
        .err()
        .expect("Öffnen trotz Schreibfehler");
    assert!(
        !matches!(error, contextra_types::ContextraError::Internal(_)),
        "{error:?}"
    );
}
