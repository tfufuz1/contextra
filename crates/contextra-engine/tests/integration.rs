// Consolidated integration test binary for contextra-engine (R0.1).
#![cfg(not(loom))]
#![allow(dead_code, unused_imports)]

// Nur kompilierende Module. Nicht portierte Dateien stehen in der Ratsche
// `ENGINE_TEST_PORTIERUNG` (`tests/arch/tests/engine_test_portierung.rs`, Wurzel-PLAN P0.2).

#[path = "collection_differential_oracle.rs"]
mod collection_differential_oracle;
#[path = "collection_tenant_isolation_veto_f10.rs"]
mod collection_tenant_isolation_veto_f10;
#[path = "portierte_invarianten.rs"]
mod portierte_invarianten;
