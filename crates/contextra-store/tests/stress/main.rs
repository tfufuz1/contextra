// Harness binary `stress` — consolidated integration tests (WP-B1 / DEC-23).
#![cfg(not(loom))]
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
