//! Fuzz-Target für die Textanalyse mit beliebigen UTF-8-Zeichenketten.
//!
//! # Invariante
//! Panik- und Endlosschleifen-Freiheit für beliebige Eingaben.

#![no_main]
use libfuzzer_sys::fuzz_target;

// ANCHOR[contextra-text:FUZZ-001]
fuzz_target!(|data: &str| {
    let cfg = contextra_text::AnalyzerConfig::default();
    let _ = contextra_text::analyze_query(data, &cfg);
});
