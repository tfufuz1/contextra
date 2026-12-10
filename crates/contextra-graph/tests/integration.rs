// Consolidated integration test binary for contextra-graph.
#![cfg(not(loom))]
#![allow(dead_code, unused_imports)]
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]

#[path = "codec_g3.rs"]
mod codec_g3;
#[path = "dangling_nodes_audit_test.rs"]
mod dangling_nodes_audit_test;
#[path = "delta_equivalence.rs"]
mod delta_equivalence;
#[path = "graph_persist_robustness.rs"]
mod graph_persist_robustness;
#[path = "integration_graph.rs"]
mod integration_graph;
#[path = "ip08_resource_tracker_test.rs"]
mod ip08_resource_tracker_test;
#[path = "module_reachability.rs"]
mod module_reachability;
#[path = "persistence_test.rs"]
mod persistence_test;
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
#[path = "source_doc_ids_populated.rs"]
mod source_doc_ids_populated;
mod support;
