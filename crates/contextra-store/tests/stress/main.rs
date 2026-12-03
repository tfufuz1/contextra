// Testcode: gleicher Lint-Satz wie `src/lib.rs` unter `cfg_attr(test, …)`;
// Produktionscode bleibt durch die Workspace-Lints (`R-1`) panikfrei.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
// Harness binary `stress` — consolidated integration tests (WP-B1 / DEC-23).
#![cfg(not(contextra_loom))]
#![allow(dead_code, unused_imports)]

#[path = "../support/mod.rs"]
pub mod support;

mod amplification_benchmark;
mod campaign_stress_store;
mod chaos_bitflip_sstable;
mod chaos_dropped_write;
mod chaos_matrix;
mod chaos_memory_pressure;
mod chaos_power_cut;
mod chaos_task_massacre;
mod wal_recovery_runtime_stall;
