//! F-3: Ist `target_fd` gerade frei, liefert `open` genau diese Nummer. `reopen_and_dup2` darf
//! sie dann nicht wieder schließen. Eigene Test-Binary mit genau einem Test, weil er von der
//! Deskriptortabelle des Prozesses abhängt.
#![cfg(target_os = "linux")]
#![allow(clippy::unwrap_used)]

use std::os::fd::AsRawFd;
use std::path::PathBuf;

#[test]
fn freier_ziel_deskriptor_bleibt_offen() {
    let dir = tempfile::tempdir().unwrap();
    let path = dir.path().join("quelle");
    std::fs::write(&path, b"inhalt").unwrap();

    // Niedrigste freie Nummer ermitteln und wieder freigeben.
    let frei = std::fs::File::open(&path).unwrap().as_raw_fd();
    contextra_sys::reopen_and_dup2(&path, frei, 0).unwrap();

    let proc_link = PathBuf::from(format!("/proc/self/fd/{frei}"));
    assert_eq!(
        std::fs::read_link(proc_link).unwrap(),
        path.canonicalize().unwrap()
    );
}
