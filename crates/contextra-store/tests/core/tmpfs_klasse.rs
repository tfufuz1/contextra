//! B-55c: `tmpfs` wird nicht mehr still als `Local` akzeptiert (SPEC §9.3).

use contextra_store::{LsmConfig, LsmStorage};
use contextra_types::{ContextraError, FsClass};

fn shm_dir() -> Option<tempfile::TempDir> {
    let p = std::path::Path::new("/dev/shm");
    if !p.is_dir() {
        return None;
    }
    tempfile::Builder::new()
        .prefix("ctx-b55c-")
        .tempdir_in(p)
        .ok()
}

#[tokio::test]
async fn tmpfs_wird_ohne_optin_abgelehnt() {
    let Some(dir) = shm_dir() else { return };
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
}

#[tokio::test]
async fn tmpfs_mit_optin_laesst_sich_oeffnen() {
    let Some(dir) = shm_dir() else { return };
    let cfg = LsmConfig {
        path: dir.path().to_path_buf(),
        allow_volatile_fs: true,
        ..Default::default()
    };
    assert!(LsmStorage::open(cfg).await.is_ok());
}
