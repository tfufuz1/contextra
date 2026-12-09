//! Führt die Vertragsfunktionen aus `contextra_testkit::contract` gegen die In-Memory-Doppel aus.
//!
//! Die Vertragstests lagen bis PLAN-Schritt 2 hinter einem Feature in `contextra-ports` und liefen
//! nie. Dieser Test ist ihr Lauf: Jede Funktion muss mit den Referenzimplementierungen grün sein.
#![allow(clippy::expect_used)] // Testcode: ein fehlgeschlagenes Tempverzeichnis ist ein Testfehler.

#[path = "support/contract_tests.rs"]
mod contract_tests;

use contextra_testkit::{
    FaultVfs, InMemoryStorageEngine, InMemoryTextIndex, InMemoryVectorIndex, ManualClock,
};
use contract_tests::{
    verify_clock_contract, verify_metrics_sink_contract, verify_rng_contract,
    verify_storage_engine_contract, verify_text_index_contract, verify_vector_index_contract,
    verify_vfs_contract,
};

#[test]
fn clock_vertrag_gilt_fuer_manual_clock() {
    verify_clock_contract(&ManualClock::new(1_000));
}

#[test]
fn rng_vertrag_gilt_fuer_seeded_rng() {
    let mut rng = contextra_ports::rng::SeededRng::new(42);
    verify_rng_contract(&mut rng);
}

#[test]
fn vfs_vertrag_gilt_fuer_fault_vfs() {
    let dir = tempfile::tempdir().expect("tempdir");
    verify_vfs_contract(&FaultVfs::new(), dir.path());
}

#[test]
fn metrics_vertrag_gilt_fuer_in_memory_sink() {
    verify_metrics_sink_contract(&contextra_ports::InMemoryMetricsSink::new());
}

#[tokio::test]
async fn storage_vertrag_gilt_fuer_in_memory_engine() {
    verify_storage_engine_contract(&InMemoryStorageEngine::default()).await;
}

#[tokio::test]
async fn vector_vertrag_gilt_fuer_in_memory_index() {
    verify_vector_index_contract(&InMemoryVectorIndex::new(4)).await;
}

#[tokio::test]
async fn text_vertrag_gilt_fuer_in_memory_index() {
    verify_text_index_contract(&InMemoryTextIndex::new()).await;
}
