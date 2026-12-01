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
#[path = "collection_profile_matrix.rs"]
mod collection_profile_matrix;
#[path = "deletion_e2e.rs"]
mod deletion_e2e;
#[path = "deployment_tier_presets_valid.rs"]
mod deployment_tier_presets_valid;
#[path = "encryption_builder_test.rs"]
mod encryption_builder_test;
#[path = "llm_query_rewriter.rs"]
mod llm_query_rewriter;
#[path = "regulated_auto_extraction_default.rs"]
mod regulated_auto_extraction_default;
#[path = "tenant_isolation_facade.rs"]
mod tenant_isolation_facade;
#[path = "type_identity_test.rs"]
mod type_identity_test;
#[path = "vertical_path_ssi_under_write_load.rs"]
mod vertical_path_ssi_under_write_load;
#[path = "wiring_matrix.rs"]
mod wiring_matrix;
