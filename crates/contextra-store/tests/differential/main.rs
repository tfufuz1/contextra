// Harness binary `differential` — consolidated integration tests (WP-B1 / DEC-23).
#![cfg(not(loom))]
#![allow(dead_code, unused_imports)]

mod campaign_prop_lsm_ops;
mod proptest_model_based;
mod redb_operation_sequence;
