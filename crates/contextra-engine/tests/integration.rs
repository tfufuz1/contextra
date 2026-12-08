// Consolidated integration test binary for contextra-engine (R0.1).
#![cfg(not(loom))]
#![allow(dead_code, unused_imports)]

#[path = "auto_extraction_default_enabled.rs"]
mod auto_extraction_default_enabled;
#[path = "auto_extraction_runtime_mode.rs"]
mod auto_extraction_runtime_mode;
#[path = "auto_extraction_wiring.rs"]
mod auto_extraction_wiring;
#[path = "auto_triple_extraction.rs"]
mod auto_triple_extraction;
#[path = "chunker_golden_tests.rs"]
mod chunker_golden_tests;
#[path = "chunker_hardening_tests.rs"]
mod chunker_hardening_tests;
#[path = "chunker_robustness.rs"]
mod chunker_robustness;
#[path = "collection_differential_oracle.rs"]
mod collection_differential_oracle;
#[path = "collection_tenant_isolation_veto_f10.rs"]
mod collection_tenant_isolation_veto_f10;
#[path = "commit_crash_consistency.rs"]
mod commit_crash_consistency;
#[path = "crud_error_robustness.rs"]
mod crud_error_robustness;
#[path = "decay_and_expiry.rs"]
mod decay_and_expiry;
#[path = "engine_commit_crash_points.rs"]
mod engine_commit_crash_points;
#[path = "engine_recovery_crash_windows.rs"]
mod engine_recovery_crash_windows;
#[path = "export_import_roundtrip.rs"]
mod export_import_roundtrip;
#[path = "filter_metadata_eval.rs"]
mod filter_metadata_eval;
#[path = "hybrid_adaptive_overfetch.rs"]
mod hybrid_adaptive_overfetch;
#[path = "hybrid_pathrag_snapshot.rs"]
mod hybrid_pathrag_snapshot;
#[path = "hybrid_query_fusion.rs"]
mod hybrid_query_fusion;
#[path = "hybrid_signal_failure_semantics.rs"]
mod hybrid_signal_failure_semantics;
#[path = "invariant_determinism.rs"]
mod invariant_determinism;
#[path = "invariant_durability.rs"]
mod invariant_durability;
#[path = "invariant_isolation.rs"]
mod invariant_isolation;
#[path = "invariant_tenant_isolation.rs"]
mod invariant_tenant_isolation;
#[path = "kv_lock_send_and_ordering.rs"]
mod kv_lock_send_and_ordering;
#[path = "metrics_instrumentation.rs"]
mod metrics_instrumentation;
#[path = "multi_index_transaction.rs"]
mod multi_index_transaction;
#[path = "openie_determinism_and_provenance.rs"]
mod openie_determinism_and_provenance;
#[path = "pending_embeddings.rs"]
mod pending_embeddings;
#[path = "query_builder_scope_acorn.rs"]
mod query_builder_scope_acorn;
#[path = "query_builder_time_travel.rs"]
mod query_builder_time_travel;
#[path = "rule_based_extraction_determinism.rs"]
mod rule_based_extraction_determinism;
#[path = "ssi_read_path_coverage.rs"]
mod ssi_read_path_coverage;
#[path = "tenant_collection_handle_sharing.rs"]
mod tenant_collection_handle_sharing;
#[path = "tenant_index_persistence_reload.rs"]
mod tenant_index_persistence_reload;
#[path = "tenant_policy_required.rs"]
mod tenant_policy_required;
#[path = "tenant_wrapper_coverage.rs"]
mod tenant_wrapper_coverage;
#[path = "tx_fault_injection.rs"]
mod tx_fault_injection;
#[path = "tx_recovery_and_erasure.rs"]
mod tx_recovery_and_erasure;
#[path = "v0_red_hypotheses.rs"]
mod v0_red_hypotheses;
#[path = "write_skew_via_engine_api.rs"]
mod write_skew_via_engine_api;
