//! Fuzzing-Target: `fuzz_safe_archive.rs`
//!
//! # Zweck & Invariante
//! Ueberprueft die Zero-Panic-Invariante und DoS-/Zip-Slip-Schutz von `contextra-ingest`
//! gegenueber beliebig manipulierten Bytefolgen via LibFuzzer.
//!
#![no_main]
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let limits = contextra_ingest::limits::IngestLimits::default();
    let budget = contextra_ingest::extractor::ResourceBudget::new(limits);
    if let Ok(mut archive) = contextra_ingest::safe::archive::SafeArchive::new(data, &budget) {
        let _ = archive.read_entry("test.xml", &budget);
    }
});

// ANCHOR[contextra-ingest:FUZZ-0459]
// Fuzzing-Target-Definition fuer fuzz_safe_archive.rs.
