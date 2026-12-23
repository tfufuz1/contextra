// Konsolidiertes Integrations-Testbinary für contextra-vector (R0.1).
// Jede Datei in tests/ ist hier als Modul oder in Cargo.toml als [[test]] eingetragen;
// `registration_gate` prüft das (VEC-WP-00).
#![cfg(not(loom))]
#![allow(dead_code, unused_imports)]

#[path = "acorn_naive_recall.rs"]
mod acorn_naive_recall;
#[path = "campaign_j41_vector.rs"]
mod campaign_j41_vector;
#[path = "distance_determinism.rs"]
mod distance_determinism;
#[path = "distance_determinism_test.rs"]
mod distance_determinism_test;
#[path = "durable_gate.rs"]
mod durable_gate;
#[path = "finite_validation_edge_cases.rs"]
mod finite_validation_edge_cases;
#[path = "golden_distance_oracle.rs"]
mod golden_distance_oracle;
#[path = "mmap_malformed_data_test.rs"]
mod mmap_malformed_data_test;
#[path = "mmap_open_mode_test.rs"]
mod mmap_open_mode_test;
#[path = "support/naive_reference.rs"]
mod naive_reference;
#[path = "nan_validation_test.rs"]
mod nan_validation_test;
#[path = "overflow_guard.rs"]
mod overflow_guard;
#[path = "pread_path_test.rs"]
mod pread_path_test;
#[path = "proptest_distance_quantize.rs"]
mod proptest_distance_quantize;
#[path = "registration_gate.rs"]
mod registration_gate;
#[path = "simd_numerical_audit.rs"]
mod simd_numerical_audit;
#[path = "sq8_bias_calibration.rs"]
mod sq8_bias_calibration;
#[path = "sq8_error_bound_proptest.rs"]
mod sq8_error_bound_proptest;
#[path = "sq8_only.rs"]
mod sq8_only;
