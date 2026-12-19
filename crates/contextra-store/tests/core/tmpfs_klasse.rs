//! B-55c: `tmpfs` wird nicht mehr still als `Local` akzeptiert (SPEC §9.3).

use contextra_store::{LsmConfig, LsmStorage};
use contextra_types::{ContextraError, FsClass};

/// `Ok(None)`: kein `/dev/shm` (Test entfällt); I/O-Fehler beim Anlegen werden gemeldet.
fn shm_dir() -> std::io::Result<Option<tempfile::TempDir>> {
    let p = std::path::Path::new("/dev/shm");
    if !p.is_dir() {
        return Ok(None);
    }
    tempfile::Builder::new()
        .prefix("ctx-b55c-")
        .tempdir_in(p)
        .map(Some)
}

#[tokio::test]
async fn tmpfs_wird_ohne_optin_abgelehnt() -> std::io::Result<()> {
    let Some(dir) = shm_dir()? else {
        return Ok(());
    };
    let cfg = LsmConfig {
        path: dir.path().to_path_buf(),
        ..Default::default()
    };
    let res = LsmStorage::open(cfg).await;
    assert!(
        matches!(
            res,
            Err(ContextraError::UnsupportedFilesystem {
                class: FsClass::Tmpfs
            })
        ),
        "tmpfs muss abgelehnt werden"
    );
    Ok(())
}

#[tokio::test]
async fn tmpfs_mit_optin_laesst_sich_oeffnen() -> std::io::Result<()> {
    let Some(dir) = shm_dir()? else {
        return Ok(());
    };
    let cfg = LsmConfig {
        path: dir.path().to_path_buf(),
        allow_volatile_fs: true,
        ..Default::default()
    };
    assert!(LsmStorage::open(cfg).await.is_ok());
    Ok(())
}
