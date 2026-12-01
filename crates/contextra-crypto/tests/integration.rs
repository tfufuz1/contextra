// Consolidated integration test binary for contextra-crypto (R0.1).
#![cfg(not(loom))]
#![allow(dead_code, unused_imports)]

#[path = "anti_tamper_matrix.rs"]
mod anti_tamper_matrix;
#[path = "audit_chain_tests.rs"]
mod audit_chain_tests;
#[path = "campaign_cov_deletion_proof.rs"]
mod campaign_cov_deletion_proof;
#[path = "campaign_cov_revocation_log.rs"]
mod campaign_cov_revocation_log;
#[path = "campaign_j26_hypotheses.rs"]
mod campaign_j26_hypotheses;
#[path = "campaign_mut_j17.rs"]
mod campaign_mut_j17;
#[path = "crypto_crossimpl_python.rs"]
mod crypto_crossimpl_python;
#[path = "crypto_property_and_invariants.rs"]
mod crypto_property_and_invariants;
#[path = "crypto_vectors_extended.rs"]
mod crypto_vectors_extended;
#[path = "deletion_proof_external_verify_rejects_tamper.rs"]
mod deletion_proof_external_verify_rejects_tamper;
#[path = "deletion_proof_hash_collision.rs"]
mod deletion_proof_hash_collision;
#[path = "deletion_proof_negative_and_golden.rs"]
mod deletion_proof_negative_and_golden;
#[path = "deletion_proof_prefix_collision_proptest.rs"]
mod deletion_proof_prefix_collision_proptest;
#[path = "deletion_proof_signature_version_serde.rs"]
mod deletion_proof_signature_version_serde;
#[path = "deletion_proof_v3_validation.rs"]
mod deletion_proof_v3_validation;
#[path = "ed25519_proof_external_verify.rs"]
mod ed25519_proof_external_verify;
#[path = "guarantee_audit_chain_tamper.rs"]
mod guarantee_audit_chain_tamper;
#[path = "guarantee_deletion_irrecoverable.rs"]
mod guarantee_deletion_irrecoverable;
#[path = "kdf_argon2id.rs"]
mod kdf_argon2id;
#[path = "key_separation_and_edge_cases.rs"]
mod key_separation_and_edge_cases;
#[path = "kv_crypto_shred_instant_unrecoverable.rs"]
mod kv_crypto_shred_instant_unrecoverable;
#[path = "legacy_hmac_collision_property.rs"]
mod legacy_hmac_collision_property;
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
#[path = "revocation_log_vfs.rs"]
mod revocation_log_vfs;
#[path = "rfc_vectors.rs"]
mod rfc_vectors;
#[path = "wal_completeness_tests.rs"]
mod wal_completeness_tests;
#[path = "wal_integrity_audit.rs"]
mod wal_integrity_audit;
