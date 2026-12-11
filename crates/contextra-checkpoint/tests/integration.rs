// Consolidated integration test binary for contextra-checkpoint (R0.1).
#![cfg(not(loom))]
#![allow(dead_code, unused_imports)]

#[path = "hardlink_cloner_tests.rs"]
mod hardlink_cloner_tests;
#[path = "manifest_fault_injection.rs"]
mod manifest_fault_injection;
