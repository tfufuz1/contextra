// Consolidated integration test binary for contextra-vector (R0.1).
#![cfg(not(loom))]
#![allow(dead_code, unused_imports)]

#[path = "acorn_hnsw_differential.rs"]
mod acorn_hnsw_differential;
#[path = "acorn_naive_recall.rs"]
mod acorn_naive_recall;
#[path = "acorn_selectivity_edge_cases_test.rs"]
mod acorn_selectivity_edge_cases_test;
#[path = "adaptive_ef_recall.rs"]
mod adaptive_ef_recall;
#[path = "campaign_hnsw_backoff.rs"]
mod campaign_hnsw_backoff;
#[path = "campaign_j23_vector_index.rs"]
mod campaign_j23_vector_index;
#[path = "campaign_j24_test.rs"]
mod campaign_j24_test;
#[path = "campaign_j41_vector.rs"]
mod campaign_j41_vector;
#[path = "connectivity_regression.rs"]
mod connectivity_regression;
#[path = "deleted_nodes_lock_contention.rs"]
mod deleted_nodes_lock_contention;
#[path = "deletion_ghost_pointer_proptest.rs"]
mod deletion_ghost_pointer_proptest;
#[path = "deletion_zeroize_test.rs"]
mod deletion_zeroize_test;
#[path = "determinism_test.rs"]
mod determinism_test;
#[path = "differential_testing.rs"]
mod differential_testing;
#[path = "diskann_docid128_tombstones.rs"]
mod diskann_docid128_tombstones;
#[path = "diskann_search_filtered.rs"]
mod diskann_search_filtered;
#[path = "distance_determinism.rs"]
mod distance_determinism;
#[path = "distance_determinism_test.rs"]
mod distance_determinism_test;
#[path = "durable_gate.rs"]
mod durable_gate;
#[path = "durable_save.rs"]
mod durable_save;
#[path = "filtered_selectivity_recall.rs"]
mod filtered_selectivity_recall;
#[path = "finite_validation_edge_cases.rs"]
mod finite_validation_edge_cases;
#[path = "golden_distance_oracle.rs"]
mod golden_distance_oracle;
#[path = "header_v4_migration_test.rs"]
mod header_v4_migration_test;
#[path = "hnsw_edge_cases.rs"]
mod hnsw_edge_cases;
#[path = "hnsw_layer_determinism.rs"]
mod hnsw_layer_determinism;
#[path = "hnsw_rebuild_connectivity_test.rs"]
mod hnsw_rebuild_connectivity_test;
#[path = "hnsw_rebuild_search_consistency.rs"]
mod hnsw_rebuild_search_consistency;
#[path = "hnsw_scanner_purge_test.rs"]
mod hnsw_scanner_purge_test;
#[path = "hnsw_seed_determinism.rs"]
mod hnsw_seed_determinism;
#[path = "hnsw_snapshot_delete_test.rs"]
mod hnsw_snapshot_delete_test;
#[path = "k02_snapshot_rebuild_determinism.rs"]
mod k02_snapshot_rebuild_determinism;
#[path = "mmap_malformed_data_test.rs"]
mod mmap_malformed_data_test;
#[path = "mmap_neighbor_validation.rs"]
mod mmap_neighbor_validation;
#[path = "nan_validation_policy.rs"]
mod nan_validation_policy;
#[path = "nan_validation_test.rs"]
mod nan_validation_test;
#[path = "partial_rebuild_recall.rs"]
mod partial_rebuild_recall;
#[path = "partial_rebuild_recall_regression.rs"]
mod partial_rebuild_recall_regression;
#[path = "partial_rebuild_veto_f02_guard.rs"]
mod partial_rebuild_veto_f02_guard;
#[path = "persistence_mutation_matrix_test.rs"]
mod persistence_mutation_matrix_test;
#[path = "poisoning.rs"]
mod poisoning;
#[path = "proptest_distance_quantize.rs"]
mod proptest_distance_quantize;
#[path = "quantizer_encapsulation_regression.rs"]
mod quantizer_encapsulation_regression;
#[path = "rabitq_calibration_recall.rs"]
mod rabitq_calibration_recall;
#[path = "rabitq_recall_calibration.rs"]
mod rabitq_recall_calibration;
#[path = "rabitq_recall_calibration_test.rs"]
mod rabitq_recall_calibration_test;
#[path = "ram_reduction.rs"]
mod ram_reduction;
#[path = "recalibration.rs"]
mod recalibration;
#[path = "recall.rs"]
mod recall;
#[path = "recall_vs_brute_force.rs"]
mod recall_vs_brute_force;
#[path = "reconstruction_attack_test.rs"]
mod reconstruction_attack_test;
#[path = "rollback.rs"]
mod rollback;
#[path = "simd_numerical_audit.rs"]
mod simd_numerical_audit;
#[path = "sq8_bias_calibration.rs"]
mod sq8_bias_calibration;
#[path = "sq8_error_bound_proptest.rs"]
mod sq8_error_bound_proptest;
#[path = "sq8_rerank_recall.rs"]
mod sq8_rerank_recall;
#[path = "vector_candidate_stream.rs"]
mod vector_candidate_stream;
