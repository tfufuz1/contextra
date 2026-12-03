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
// Harness binary `legacy` — consolidated integration tests (WP-B1 / DEC-23).
#![cfg(not(contextra_loom))]
#![allow(dead_code, unused_imports)]

mod hmac_legacy_key_migration;
mod wal_legacy_key_forced_migration;
mod wal_legacy_key_retirement_marker;
mod wal_legacy_key_tests;
mod wal_legacy_migration_crash;
mod wal_truncation_and_legacy_isolation;
