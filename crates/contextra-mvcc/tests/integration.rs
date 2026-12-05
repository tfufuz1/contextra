// Consolidated integration test binary for contextra-mvcc (R0.1).
#![cfg(not(contextra_loom))]
#![allow(dead_code, unused_imports)]

#[path = "audit_regression_tests.rs"]
mod audit_regression_tests;
#[path = "b16_reproduction.rs"]
mod b16_reproduction;
#[path = "campaign_cov_ssi_coarsening.rs"]
mod campaign_cov_ssi_coarsening;
#[path = "campaign_cov_tx_buffer_reap.rs"]
mod campaign_cov_tx_buffer_reap;
#[path = "campaign_j42_ssi.rs"]
mod campaign_j42_ssi;
#[path = "history_anomaly_checker.rs"]
mod history_anomaly_checker;
#[path = "isolation_tests.rs"]
mod isolation_tests;
#[path = "ssi_capacity_proptest.rs"]
mod ssi_capacity_proptest;
#[path = "ssi_coarsening_proptest.rs"]
mod ssi_coarsening_proptest;
#[path = "ssi_determinism_proptest.rs"]
mod ssi_determinism_proptest;
#[path = "ssi_forget_and_bounds.rs"]
mod ssi_forget_and_bounds;
#[path = "ssi_forget_oracle.rs"]
mod ssi_forget_oracle;
#[path = "ssi_hardening.rs"]
mod ssi_hardening;
#[path = "ssi_metrics_observability.rs"]
mod ssi_metrics_observability;
#[path = "ssi_sentinel_guard_tests.rs"]
mod ssi_sentinel_guard_tests;
#[path = "ssi_write_skew.rs"]
mod ssi_write_skew;
#[path = "tx_buffer_byte_budget.rs"]
mod tx_buffer_byte_budget;
#[path = "tx_buffer_kv.rs"]
mod tx_buffer_kv;
#[path = "visibility_proptest.rs"]
mod visibility_proptest;
