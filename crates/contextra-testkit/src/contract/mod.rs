//! Vertragstests der Ports (`PLAN` `contextra-ports` Schritt 2, `D-127`).
//!
//! Verschoben aus `contextra-ports`, damit Ring 0 keinen Testcode mehr enthält. Die Suite der
//! Trait-Verträge (`contract_tests`) liegt als Testcode unter `tests/support/` und läuft in
//! `tests/contract_suite.rs` gegen die In-Memory-Doppel dieses Crates.

pub mod conformance;
pub mod seal;
