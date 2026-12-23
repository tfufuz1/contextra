#![allow(clippy::unwrap_used, clippy::expect_used, clippy::panic)]
// Ein Testbinary für alle Integrationstests von contextra-text.

#[path = "alloc_profiler.rs"]
mod alloc_profiler;
#[path = "analyse_deutsch.rs"]
mod analyse_deutsch;
#[path = "analyzer_golden.rs"]
mod analyzer_golden;
#[path = "bm25_referenz.rs"]
mod bm25_referenz;
#[path = "de_mini_qualitaet.rs"]
mod de_mini_qualitaet;
#[path = "domain_compound_integration.rs"]
mod domain_compound_integration;
#[path = "domain_vocab_quality.rs"]
mod domain_vocab_quality;
#[path = "kennung_suche.rs"]
mod kennung_suche;
#[path = "rca_investigation.rs"]
mod rca_investigation;
#[path = "tail_search.rs"]
mod tail_search;
