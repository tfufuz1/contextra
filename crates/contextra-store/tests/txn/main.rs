// Consolidated integration test binary for `contextra_store::txn` (ehemals contextra-mvcc, R0.1).
#![cfg(not(contextra_loom))]
#![allow(dead_code, unused_imports)]

#[path = "campaign_cov_tx_buffer_reap.rs"]
mod campaign_cov_tx_buffer_reap;
#[path = "tx_buffer_byte_budget.rs"]
mod tx_buffer_byte_budget;
#[path = "tx_buffer_kv.rs"]
mod tx_buffer_kv;
