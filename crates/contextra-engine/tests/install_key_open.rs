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
