// Consolidated integration test binary for contextra (R0.1).
#![cfg(not(loom))]
#![allow(dead_code, unused_imports)]

#[path = "common/mod.rs"]
pub mod common;

#[path = "agent_memory_facade.rs"]
mod agent_memory_facade;
#[path = "agent_memory_hyperedges.rs"]
mod agent_memory_hyperedges;
#[path = "agent_memory_idgen_test.rs"]
mod agent_memory_idgen_test;
#[path = "deletion_e2e.rs"]
mod deletion_e2e;
#[path = "encryption_builder_test.rs"]
mod encryption_builder_test;
#[path = "llm_query_rewriter.rs"]
mod llm_query_rewriter;
#[path = "tenant_isolation_facade.rs"]
mod tenant_isolation_facade;
#[path = "type_identity_test.rs"]
mod type_identity_test;
#[path = "v0_defect_classes.rs"]
mod v0_defect_classes;
#[path = "vertical_path_ssi_under_write_load.rs"]
mod vertical_path_ssi_under_write_load;
#[path = "wiring_matrix.rs"]
mod wiring_matrix;
