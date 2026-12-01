// Consolidated integration test binary for contextra-rank (R0.1).
#![cfg(not(loom))]
#![allow(dead_code, unused_imports)]

#[path = "calibration_deep_tests.rs"]
mod calibration_deep_tests;
#[path = "calibration_drift_property_tests.rs"]
mod calibration_drift_property_tests;
#[path = "calibration_migration_snapshot_test.rs"]
mod calibration_migration_snapshot_test;
#[path = "calibration_stress_and_fault_tests.rs"]
mod calibration_stress_and_fault_tests;
#[path = "conformal_tests.rs"]
mod conformal_tests;
#[path = "dibud_equivalence.rs"]
mod dibud_equivalence;
#[path = "dibud_requires_streaming_channels.rs"]
mod dibud_requires_streaming_channels;
#[path = "fusion_deep_property_tests.rs"]
mod fusion_deep_property_tests;
#[path = "global_fusion_community_aware.rs"]
mod global_fusion_community_aware;
#[path = "global_shadow_mode_discrepancy.rs"]
mod global_shadow_mode_discrepancy;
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
