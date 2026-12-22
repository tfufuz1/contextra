#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
// Consolidated integration test binary for contextra-text (R0.1).
#![cfg(not(loom))]
#![allow(dead_code, unused_imports)]

#[path = "alloc_profiler.rs"]
mod alloc_profiler;
#[cfg(feature = "types-compat")]
#[path = "analyse_deutsch.rs"]
mod analyse_deutsch;
#[cfg(feature = "types-compat")]
#[path = "analyzer_golden.rs"]
mod analyzer_golden;
#[path = "audit_inspection.rs"]
mod audit_inspection;
#[path = "bm25_candidate_stream.rs"]
mod bm25_candidate_stream;
#[path = "bm25_edge_cases.rs"]
mod bm25_edge_cases;
#[path = "bm25_reference_values.rs"]
mod bm25_reference_values;
#[cfg(feature = "types-compat")]
#[path = "bm25_referenz.rs"]
mod bm25_referenz;
#[path = "bm25f_field_weighting.rs"]
mod bm25f_field_weighting;
#[path = "concurrent_metadata.rs"]
mod concurrent_metadata;
#[cfg(feature = "types-compat")]
#[path = "corrupt_blobs.rs"]
mod corrupt_blobs;
#[path = "domain_compound_integration.rs"]
mod domain_compound_integration;
#[path = "domain_vocab_quality.rs"]
mod domain_vocab_quality;
#[path = "fault_injection_limits_test.rs"]
mod fault_injection_limits_test;
#[path = "index_purge_proptests.rs"]
mod index_purge_proptests;
#[path = "kennung_suche.rs"]
mod kennung_suche;
#[path = "pipeline_analyzer_tests.rs"]
mod pipeline_analyzer_tests;
#[path = "pipeline_identity_regression.rs"]
mod pipeline_identity_regression;
#[path = "posting_roundtrip_tests.rs"]
mod posting_roundtrip_tests;
#[path = "proptest_bm25_invariants.rs"]
mod proptest_bm25_invariants;
#[path = "rca_investigation.rs"]
mod rca_investigation;
#[path = "snapshot_concurrency_test.rs"]
mod snapshot_concurrency_test;
#[path = "snapshot_oracle_proptest.rs"]
mod snapshot_oracle_proptest;
#[path = "tail_search.rs"]
mod tail_search;
#[path = "text_erasure_conformance.rs"]
mod text_erasure_conformance;
#[path = "text_scanner_purger_tests.rs"]
mod text_scanner_purger_tests;
#[path = "text_search_at_wrappers.rs"]
mod text_search_at_wrappers;
#[path = "tombstone_read_your_writes.rs"]
mod tombstone_read_your_writes;
#[path = "tombstone_update.rs"]
mod tombstone_update;
#[path = "wand_differential.rs"]
mod wand_differential;
#[path = "wand_tie_break_threshold.rs"]
mod wand_tie_break_threshold;
#[path = "write_amplification.rs"]
mod write_amplification;
