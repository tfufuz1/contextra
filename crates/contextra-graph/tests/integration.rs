// Consolidated integration test binary for contextra-graph (R0.1).
#![cfg(not(loom))]
#![allow(dead_code, unused_imports)]

#[path = "algorithm_test_doubles.rs"]
mod algorithm_test_doubles;
#[path = "apprh_determinism_permutation.rs"]
mod apprh_determinism_permutation;
#[path = "apprh_gate_monitor.rs"]
mod apprh_gate_monitor;
#[path = "apprh_selector_shadow_to_production.rs"]
mod apprh_selector_shadow_to_production;
#[path = "apprh_tests.rs"]
mod apprh_tests;
#[path = "budgeted_k_path_hub_entity.rs"]
mod budgeted_k_path_hub_entity;
#[path = "community_hyperedges_included_flag.rs"]
mod community_hyperedges_included_flag;
#[path = "csr_benchmark.rs"]
mod csr_benchmark;
#[path = "csr_complexity_bench.rs"]
mod csr_complexity_bench;
#[path = "dangling_nodes_audit_test.rs"]
mod dangling_nodes_audit_test;
#[path = "diffusion_shadow_gate_thresholds.rs"]
mod diffusion_shadow_gate_thresholds;
#[path = "docid_128_path_rag.rs"]
mod docid_128_path_rag;
#[path = "entity_extraction_benchmark.rs"]
mod entity_extraction_benchmark;
#[path = "entity_extraction_edge_cases.rs"]
mod entity_extraction_edge_cases;
#[path = "entity_extraction_tests.rs"]
mod entity_extraction_tests;
#[path = "golden_ports_type_compatibility.rs"]
mod golden_ports_type_compatibility;
#[path = "graph_collection_mutation_trait_test.rs"]
mod graph_collection_mutation_trait_test;
#[path = "graph_persist_robustness.rs"]
mod graph_persist_robustness;
#[path = "hub_node_benchmark.rs"]
mod hub_node_benchmark;
#[path = "hyperedge_cascade_crash_recovery.rs"]
mod hyperedge_cascade_crash_recovery;
#[path = "hyperedge_cascade_fanout.rs"]
mod hyperedge_cascade_fanout;
#[path = "hyperedge_cascade_queue_persistence.rs"]
mod hyperedge_cascade_queue_persistence;
#[path = "hyperedge_compact_race.rs"]
mod hyperedge_compact_race;
#[path = "hyperedge_memory_budget.rs"]
mod hyperedge_memory_budget;
#[path = "hyperedge_payload_sharing.rs"]
mod hyperedge_payload_sharing;
#[path = "hyperedge_persistence_survives_restart.rs"]
mod hyperedge_persistence_survives_restart;
#[path = "hyperedge_suggest.rs"]
mod hyperedge_suggest;
#[path = "hyperedge_suggest_llm_test.rs"]
mod hyperedge_suggest_llm_test;
#[path = "hyperedge_suggest_tests.rs"]
mod hyperedge_suggest_tests;
#[path = "integration_graph.rs"]
mod integration_graph;
#[path = "ip08_resource_tracker_test.rs"]
mod ip08_resource_tracker_test;
#[path = "leanrag_cascade_through_superedge.rs"]
mod leanrag_cascade_through_superedge;
#[path = "leanrag_graph_sink_batch_commit.rs"]
mod leanrag_graph_sink_batch_commit;
#[path = "leiden_reference_validation.rs"]
mod leiden_reference_validation;
#[path = "path_rag_at_snapshot.rs"]
mod path_rag_at_snapshot;
#[path = "persistence_test.rs"]
mod persistence_test;
#[path = "ppr_alloc_test.rs"]
mod ppr_alloc_test;
#[path = "ppr_candidate_stream.rs"]
mod ppr_candidate_stream;
#[path = "ppr_cost_model_selection.rs"]
mod ppr_cost_model_selection;
#[path = "ppr_reference_validation.rs"]
mod ppr_reference_validation;
#[path = "ppr_snapshot_isolation.rs"]
mod ppr_snapshot_isolation;
#[path = "ppr_strategy_equivalence.rs"]
mod ppr_strategy_equivalence;
#[path = "proptest_csr_invariants.rs"]
mod proptest_csr_invariants;
#[path = "proptest_tl_hfd_diffusion.rs"]
mod proptest_tl_hfd_diffusion;
#[path = "proptest_tl_hfd_lovasz.rs"]
mod proptest_tl_hfd_lovasz;
#[path = "provider_tests.rs"]
mod provider_tests;
#[path = "source_doc_ids_populated.rs"]
mod source_doc_ids_populated;
#[path = "star_expansion_equals_clique.rs"]
mod star_expansion_equals_clique;
#[path = "stress_dag.rs"]
mod stress_dag;
#[path = "supersession_characterization_tests.rs"]
mod supersession_characterization_tests;
#[path = "tl_hfd_default_flip_gate.rs"]
mod tl_hfd_default_flip_gate;
#[path = "tlhfd_shadow_mode_parity.rs"]
mod tlhfd_shadow_mode_parity;
