//! `DirLock`: Exklusivität, Freigabe, Fortbestand der Sperrdatei.
#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]

use contextra_sys::{DirLock, Error, DIR_LOCK_FILE};

#[test]
#[cfg_attr(miri, ignore = "requires OS file locks")]
fn second_holder_is_rejected_until_first_drops() {
    let dir = tempfile::tempdir().unwrap();
    let first = DirLock::try_acquire(dir.path()).unwrap();
    let err = DirLock::try_acquire(dir.path()).unwrap_err();
    assert!(matches!(err, Error::AlreadyLocked { .. }), "{err:?}");
    drop(first);
    assert!(
        dir.path().join(DIR_LOCK_FILE).exists(),
        "lock file must survive release"
    );
    DirLock::try_acquire(dir.path()).unwrap();
}

#[test]
#[cfg_attr(miri, ignore = "requires OS file locks")]
fn acquiring_keeps_existing_content() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join(DIR_LOCK_FILE);
    std::fs::write(&path, b"keep").unwrap();
    // Windows sperrt verbindlich: Gelesen wird erst nach dem Freigeben.
    drop(DirLock::try_acquire(dir.path()).unwrap());
    assert_eq!(std::fs::read(&path).unwrap(), b"keep");
}
