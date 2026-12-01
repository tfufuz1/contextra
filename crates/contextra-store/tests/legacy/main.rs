// Harness binary `legacy` — consolidated integration tests (WP-B1 / DEC-23).
#![cfg(not(loom))]
#![allow(dead_code, unused_imports)]

mod hmac_legacy_key_migration;
mod wal_legacy_key_forced_migration;
mod wal_legacy_key_retirement_marker;
mod wal_legacy_key_tests;
mod wal_legacy_migration_crash;
mod wal_truncation_and_legacy_isolation;
