#![no_main]

use contextra_store::manifest::fuzz_load;
use libfuzzer_sys::fuzz_target;
use tempfile::tempdir;

fuzz_target!(|data: &[u8]| {
    let Ok(dir) = tempdir() else { return };
    if std::fs::write(dir.path().join("MANIFEST"), data).is_err() {
        return;
    }
    // Beliebige Bytes: Fehler ja, Panik oder übergroße Reservierung nie.
    drop(fuzz_load(dir.path()));
});
