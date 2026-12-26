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

#[path = "../support/bestand.rs"]
mod bestand;
#[path = "../support/delta_applier.rs"]
mod delta_applier;
#[path = "../support/manifest_v3.rs"]
mod manifest_v3;

mod b514_manifest_poison;
mod b528_absturzzyklen;
mod b55c_hardening;
mod commit_core_batch_rollback;
mod create_collection_atomic;
mod disk_full_during_write;
mod drop_collection_replay;
mod durability_outcome_typed;
mod fault_kinds;
mod fsync_sites;
mod gen_cutover;
mod group_commit_actor;
mod loeschkette_reste;
mod replaced_sync_open;
mod schluessel_absturz;
mod st_befunde_fault;
mod t_apply_1_replay_over_budget;
mod t_out_1_flusher_drop;
mod v3_actor_faults;
mod wal_boundary;
mod wal_groups;
mod wal_write_failure_recovery;
