// Consolidated integration test binary for contextra-checkpoint (R0.1).
#![cfg(not(loom))]
#![allow(dead_code, unused_imports)]

#[path = "cache_concurrency_pinning.rs"]
mod cache_concurrency_pinning;
#[path = "checkpoint_clock_determinism.rs"]
mod checkpoint_clock_determinism;
#[path = "checkpoint_systematic_crash.rs"]
mod checkpoint_systematic_crash;
#[path = "clock_determinism.rs"]
mod clock_determinism;
#[path = "concurrency.rs"]
mod concurrency;
#[path = "crash_recovery_and_tenant_isolation.rs"]
mod crash_recovery_and_tenant_isolation;
#[path = "error_paths_and_boundaries.rs"]
mod error_paths_and_boundaries;
#[path = "guard_exit_paths.rs"]
mod guard_exit_paths;
#[path = "guard_proptest.rs"]
mod guard_proptest;
#[path = "hardlink_cloner_tests.rs"]
mod hardlink_cloner_tests;
#[path = "id_gen_determinism_test.rs"]
mod id_gen_determinism_test;
#[path = "manifest_fault_injection.rs"]
mod manifest_fault_injection;
#[path = "time_travel_correctness.rs"]
mod time_travel_correctness;
#[path = "txid_monotonicity_and_recovery.rs"]
mod txid_monotonicity_and_recovery;
