//! F-4/F-5: bloße Dateinamen und fehlende relative Pfade. Eigene Test-Binary mit genau einem
//! Test, weil `set_current_dir` prozessweit wirkt.
#![allow(clippy::unwrap_used)]

use std::path::Path;

use contextra_sys::{available_space, classify_filesystem, SysFsClass};

#[test]
fn relative_pfade_ohne_elternverzeichnis() {
    let dir = tempfile::tempdir().unwrap();
    std::env::set_current_dir(dir.path()).unwrap();

    for pfad in ["fehlt", "fehlt/tief"] {
        assert!(available_space(Path::new(pfad)).unwrap() > 0, "{pfad}");
        assert_eq!(
            classify_filesystem(Path::new(pfad)),
            classify_filesystem(Path::new(".")),
            "{pfad}"
        );
    }
    assert_ne!(classify_filesystem(Path::new(".")), SysFsClass::Unknown);
}
