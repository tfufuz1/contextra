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
// Harness binary `fault` — consolidated integration tests (WP-B1 / DEC-23).
#![cfg(not(contextra_loom))]
#![allow(dead_code, unused_imports)]

mod append_failure_no_deadlock;
#[cfg(feature = "test-hooks")]
mod commit_cancel_after_handoff;
mod commit_core_batch_rollback;
mod commit_rollback_batch_scoped;
mod disk_full_during_write;
mod durability_outcome_typed;
mod failed_commit_seq_gap_restart;
mod fault_instance_isolation;
mod flusher_poison_drain;
mod fsync_timeout_rollback;
#[cfg(feature = "test-hooks")]
mod group_commit_fault_injection;
mod group_commit_flush_race;
#[cfg(feature = "test-hooks")]
mod group_commit_follower_cancel;
#[cfg(feature = "test-hooks")]
mod group_commit_follower_timeout_chain;
mod group_commit_overlapping_batch_rollback;
mod group_commit_test;
mod group_commit_timeout;
mod t_apply_1_replay_over_budget;
mod t_out_1_flusher_drop;
mod wal_flusher_rollback;
mod wal_hmac_rollback_race;
mod wal_lifecycle_crash_point_matrix;
mod wal_poison_causes;
mod wal_torn_write_fault_injection;
