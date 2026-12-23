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

#[path = "deletion_proof.rs"]
mod deletion_proof;
#[path = "fehlertypen.rs"]
mod fehlertypen;
#[path = "install_key.rs"]
mod install_key;
#[path = "key_separation_and_edge_cases.rs"]
mod key_separation_and_edge_cases;
#[path = "keys_file.rs"]
mod keys_file;
#[path = "namespace_isolation.rs"]
mod namespace_isolation;
#[path = "nonce_reuse.rs"]
mod nonce_reuse;
#[path = "nonce_stress.rs"]
mod nonce_stress;
#[path = "rfc_vectors.rs"]
mod rfc_vectors;
#[path = "secret_passphrase.rs"]
mod secret_passphrase;
#[path = "subject_keys.rs"]
mod subject_keys;
