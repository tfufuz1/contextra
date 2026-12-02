// Consolidated integration test binary for contextra-rank (R0.1).
#![cfg(not(loom))]
#![allow(dead_code, unused_imports)]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::cast_possible_truncation
)]

#[path = "calibration_deep_tests.rs"]
mod calibration_deep_tests;
#[path = "calibration_migration_snapshot_test.rs"]
mod calibration_migration_snapshot_test;
#[path = "calibration_stress_and_fault_tests.rs"]
mod calibration_stress_and_fault_tests;
#[path = "fusion_deep_property_tests.rs"]
mod fusion_deep_property_tests;
#[path = "isotonic_mutation_hardening_test.rs"]
mod isotonic_mutation_hardening_test;
#[path = "nan_inf_safety_tests.rs"]
mod nan_inf_safety_tests;
#[path = "rank_invariants.rs"]
mod rank_invariants;
#[path = "rank_tests.rs"]
mod rank_tests;
#[path = "rrf_property_tests.rs"]
mod rrf_property_tests;
#[path = "rrf_reference.rs"]
mod rrf_reference;
#[path = "score_normalized_fallback.rs"]
mod score_normalized_fallback;
