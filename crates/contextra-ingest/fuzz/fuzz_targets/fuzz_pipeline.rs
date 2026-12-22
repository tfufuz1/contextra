//! Fuzzing-Target: `fuzz_pipeline.rs`
//!
//! # Zweck & Invariante
//! Ueberprueft die Zero-Panic-Invariante von `contextra-ingest` gegenueber
//! beliebig manipulierten, bösartigen oder unerwarteten Bytefolgen via LibFuzzer.
//!
#![no_main]
use libfuzzer_sys::fuzz_target;

fuzz_target!(|data: &[u8]| {
    let hints = contextra_ingest::detect::DetectHints {
        filename: Some("fuzz_pipeline_input.bin"),
        mime: None,
    };
    if let Ok(detection) = contextra_ingest::detect::detect(data, &hints) {
        contextra_ingest::fuzz_support::run(detection.format, data);
    }
});

// ANCHOR[contextra-ingest:FUZZ-0457]
// Fuzzing-Target-Definition fuer fuzz_pipeline.rs.
