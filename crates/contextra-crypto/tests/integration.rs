// Consolidated integration test binary for contextra-crypto (R0.1 / R0.2).
#![cfg(not(loom))]
#![allow(dead_code, unused_imports)]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::cast_possible_truncation,
    clippy::bool_assert_comparison,
    clippy::disallowed_types
)]

#[path = "anti_tamper_matrix.rs"]
mod anti_tamper_matrix;
#[path = "key_separation_and_edge_cases.rs"]
mod key_separation_and_edge_cases;
#[path = "namespace_isolation.rs"]
mod namespace_isolation;
#[path = "nonce_reuse.rs"]
mod nonce_reuse;
#[path = "nonce_stress.rs"]
mod nonce_stress;
#[path = "proptest_wal_hmac_v2_collision.rs"]
mod proptest_wal_hmac_v2_collision;
#[path = "proptests.rs"]
mod proptests;
#[path = "rfc_vectors.rs"]
mod rfc_vectors;
#[path = "wal_completeness_tests.rs"]
mod wal_completeness_tests;
#[path = "wal_integrity_audit.rs"]
mod wal_integrity_audit;
