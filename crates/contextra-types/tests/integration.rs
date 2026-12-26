// Consolidated integration test binary for contextra-types (R0.1).
#![cfg(not(loom))]
#![allow(dead_code, unused_imports)]

#[path = "abdeckung_suite.rs"]
mod abdeckung_suite;
#[path = "campaign_r4_r10_oracle.rs"]
mod campaign_r4_r10_oracle;
#[path = "codec_suite.rs"]
mod codec_suite;
#[path = "contracts_v1_v3_suite.rs"]
mod contracts_v1_v3_suite;
#[path = "distance_metrics_and_embeddings_suite.rs"]
mod distance_metrics_and_embeddings_suite;
#[path = "erasure_types.rs"]
mod erasure_types;
#[path = "error_and_witness_suite.rs"]
mod error_and_witness_suite;
#[path = "error_dto_and_schema_suite.rs"]
mod error_dto_and_schema_suite;
#[path = "filter_expressions_suite.rs"]
mod filter_expressions_suite;
#[path = "golden_bytes_suite.rs"]
mod golden_bytes_suite;
#[path = "grenzen_und_redaktion_suite.rs"]
mod grenzen_und_redaktion_suite;
#[path = "importance_decay_suite.rs"]
mod importance_decay_suite;
#[path = "invariants_b17_b19_suite.rs"]
mod invariants_b17_b19_suite;
#[path = "model_fingerprint_and_schema_suite.rs"]
mod model_fingerprint_and_schema_suite;
#[path = "newtype_invariants_suite.rs"]
mod newtype_invariants_suite;
#[path = "observation_suite.rs"]
mod observation_suite;
#[path = "pub_fn_budget_suite.rs"]
mod pub_fn_budget_suite;
#[path = "serde_roundtrips_suite.rs"]
mod serde_roundtrips_suite;
#[path = "tenant_scope_isolation.rs"]
mod tenant_scope_isolation;
#[path = "wire_contract_suite.rs"]
mod wire_contract_suite;
#[path = "ws8_anchors_suite.rs"]
mod ws8_anchors_suite;
