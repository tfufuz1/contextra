// Consolidated integration test binary for contextra-mcp (R0.1).
#![forbid(unsafe_code)]
#![cfg(not(loom))]
#![allow(
    dead_code,
    unused_imports,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing
)]

#[path = "campaign_j27_mcp_test.rs"]
mod campaign_j27_mcp_test;
#[path = "campaign_j42_mcp.rs"]
mod campaign_j42_mcp;
#[path = "confirm_required_semantics.rs"]
mod confirm_required_semantics;
#[path = "degraded_mode.rs"]
mod degraded_mode;
#[path = "dispatch_direct_tests.rs"]
mod dispatch_direct_tests;
#[path = "eingabepruefung.rs"]
mod eingabepruefung;
#[path = "mcp_test.rs"]
mod mcp_test;
#[path = "server_lifecycle_tests.rs"]
mod server_lifecycle_tests;
#[path = "tool_registry_classification.rs"]
mod tool_registry_classification;
#[path = "tools_crud_direct_tests.rs"]
mod tools_crud_direct_tests;
