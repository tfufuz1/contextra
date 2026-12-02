// Consolidated integration test binary for contextra-db (R0.1).
#![cfg(not(loom))]
#![allow(dead_code, unused_imports)]

#[allow(deprecated)]
#[path = "atomic_commit.rs"]
mod atomic_commit;
#[path = "auto_community_detection_test.rs"]
mod auto_community_detection_test;
#[path = "backpressure_test.rs"]
mod backpressure_test;
#[path = "cascade_invalidation_test.rs"]
mod cascade_invalidation_test;
#[path = "checkpoint_layer_bounds.rs"]
mod checkpoint_layer_bounds;
#[path = "checkpoint_stress.rs"]
mod checkpoint_stress;
#[path = "collection_contract.rs"]
mod collection_contract;
#[path = "compound_split_recall_impact.rs"]
mod compound_split_recall_impact;
#[allow(deprecated, clippy::needless_range_loop)]
#[path = "compound_split_recall_impact_test.rs"]
mod compound_split_recall_impact_test;
#[path = "concurrent_collection_stress.rs"]
mod concurrent_collection_stress;
#[path = "cross_domain_chaos_matrix_test.rs"]
mod cross_domain_chaos_matrix_test;
#[path = "cross_signal_isolation_test.rs"]
mod cross_signal_isolation_test;
#[path = "dimension_validation.rs"]
mod dimension_validation;
#[path = "embedding_dimension_switch.rs"]
mod embedding_dimension_switch;
#[path = "fault_injection_2pc.rs"]
mod fault_injection_2pc;
#[path = "filter_tests.rs"]
mod filter_tests;
#[allow(deprecated)]
#[path = "full_stack_e2e.rs"]
mod full_stack_e2e;
#[path = "fusion_edge_cases_test.rs"]
mod fusion_edge_cases_test;
#[path = "graph_entity_delete_test.rs"]
mod graph_entity_delete_test;
#[allow(deprecated)]
#[path = "graph_hybrid_search.rs"]
mod graph_hybrid_search;
#[path = "hnsw_delete_and_backfill.rs"]
mod hnsw_delete_and_backfill;
#[allow(deprecated)]
#[path = "instance_orphan_registry_test.rs"]
mod instance_orphan_registry_test;
#[path = "integration_temporal_filter.rs"]
mod integration_temporal_filter;
#[path = "layer_bounds.rs"]
mod layer_bounds;
#[path = "multistep_query_rewriter_modalities.rs"]
mod multistep_query_rewriter_modalities;
#[path = "multistep_retrieval_tests.rs"]
mod multistep_retrieval_tests;
#[path = "no_blanket_allow_deprecated.rs"]
mod no_blanket_allow_deprecated;
#[path = "pid_pool_production_caller.rs"]
mod pid_pool_production_caller;
#[path = "proptest_search_invariants.rs"]
mod proptest_search_invariants;
#[path = "search_result_bound.rs"]
mod search_result_bound;
#[path = "semantic_recall.rs"]
mod semantic_recall;
#[path = "signal_kind_no_new_variant.rs"]
mod signal_kind_no_new_variant;
#[allow(deprecated)]
#[path = "snapshot_api.rs"]
mod snapshot_api;
#[path = "snapshot_recovery.rs"]
mod snapshot_recovery;
#[path = "split_brain_vector_orphan_test.rs"]
mod split_brain_vector_orphan_test;
#[allow(deprecated)]
#[path = "sprint2_acid_tests.rs"]
mod sprint2_acid_tests;
#[path = "stabilization_sprint_tests.rs"]
mod stabilization_sprint_tests;
#[path = "stress.rs"]
mod stress;
#[allow(deprecated)]
#[path = "supersedes_cascading_tombstone_test.rs"]
mod supersedes_cascading_tombstone_test;
#[path = "text_integration.rs"]
mod text_integration;
#[path = "transaction_isolation.rs"]
mod transaction_isolation;
#[path = "truncation_filter_recall_test.rs"]
mod truncation_filter_recall_test;
#[allow(deprecated)]
#[path = "zettelkasten_links_test.rs"]
mod zettelkasten_links_test;
