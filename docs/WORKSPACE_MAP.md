# Workspace-Karte (`docs/WORKSPACE_MAP.md`)

> **Automatisch generiert** durch `python3 tools/generate_workspace_map.py` aus `cargo metadata --no-deps` und `capabilities.toml`. Nicht manuell bearbeiten.

## Übersicht (Verifiziert)

- **Toolchain (`rust-toolchain.toml`):** Rust `1.89.0`
- **Workspace-Mitglieder:** 21 Crates (16 `default-members`, 5 nur mit `--workspace` oder `-p`)

## Crates, Ringe, Abhängigkeiten und Features

| Crate | Ring | Reife | Default-Member | Pfad | Interne `[dependencies]` | Cargo-Features |
| --- | --- | --- | --- | --- | --- | --- |
| `contextra-crypto` | Ring 0 | beta | ja | `crates/contextra-crypto` | `contextra-ports`, `contextra-types` | `test-utils` |
| `contextra-graph` | Ring 0 | deferred | nein | `crates/contextra-graph` | `contextra-ports`, `contextra-types` | `ports-compat`, `test-utils`, `types-compat` |
| `contextra-ports` | Ring 0 | stable | ja | `crates/contextra-ports` | `contextra-types` | – |
| `contextra-simd` | Ring 0 | beta | ja | `crates/contextra-simd` | – | `simd-avx512`, `std` (Default: `std`) |
| `contextra-sys` | Ring 0 | beta | ja | `crates/contextra-sys` | – | – |
| `contextra-text` | Ring 0 | beta | ja | `crates/contextra-text` | `contextra-ports` (opt), `contextra-types` (opt) | `bm25f`, `inspect`, `std`, `types-compat` (Default: `std`, `types-compat`) |
| `contextra-types` | Ring 0 | beta | ja | `crates/contextra-types` | – | – |
| `contextra-vector` | Ring 0 | beta | ja | `crates/contextra-vector` | `contextra-ports`, `contextra-simd`, `contextra-sys`, `contextra-types` | `mmap` (Default: `mmap`) |
| `contextra-checkpoint` | Ring 1 | alpha | ja | `crates/contextra-checkpoint` | `contextra-ports`, `contextra-types` | `fault-injection` |
| `contextra-store` | Ring 1 | beta | ja | `crates/contextra-store` | `contextra-crypto`, `contextra-ports`, `contextra-sys`, `contextra-types` | `fault-injection`, `memory-only-storage`, `test-hooks` |
| `contextra-infer-http` | Ring 2 | alpha | nein | `crates/contextra-infer-http` | `contextra-ports` (opt), `contextra-types` (opt) | `client`, `http`, `ports-compat`, `types-compat` (Default: `client`, `ports-compat`) |
| `contextra-ingest` | Ring 2 | alpha | ja | `crates/contextra-ingest` | – | `all-formats`, `fmt-docx`, `fmt-email`, `fmt-pdf`, `fmt-text`, `xml`, `zip-container` (Default: `fmt-text`) |
| `contextra-engine` | Ring 3 | beta | ja | `crates/contextra-engine` | `contextra-crypto`, `contextra-ports`, `contextra-store`, `contextra-text`, `contextra-types`, `contextra-vector` | `test-utils` |
| `contextra` | Ring 4 | beta | ja | `crates/contextra` | `contextra-engine`, `contextra-infer-http` (opt), `contextra-ingest`, `contextra-ports`, `contextra-types` | `http-embeddings` (Default: `http-embeddings`) |
| `contextra-cli` | Ring 4 | alpha | ja | `crates/contextra-cli` | `contextra-mcp`, `contextra` | – |
| `contextra-mcp` | Ring 4 | beta | ja | `crates/contextra-mcp` | `contextra-ports`, `contextra-types`, `contextra` | `test-utils` |
| `contextra-arch-tests` | Tooling | – | ja | `tests/arch` | – | – |
| `contextra-bench` | Tooling | alpha | nein | `benchmarks/contextra-bench` | `contextra-engine`, `contextra-store`, `contextra-types`, `contextra-vector` | `external-benchmarks` |
| `contextra-e2e` | Tooling | alpha | nein | `tests/e2e` | – | `acceptance` |
| `contextra-testkit` | Tooling | beta | ja | `crates/contextra-testkit` | `contextra-ports`, `contextra-types` | `erasure-conformance`, `testkit` (Default: `testkit`, `erasure-conformance`) |
| `storebench` | Tooling | – | nein | `tools/storebench` | `contextra-text`, `contextra-types`, `contextra` | – |

## Test-Erreichbarkeit (`autotests = false`)

Folgende Crates setzen `autotests = false` und enthalten Top-Level-Dateien unter `tests/*.rs`, die über kein deklariertes `[[test]]`-Ziel eingebunden werden:

| Crate | Deklarierte `[[test]]`-Ziele | Unkompilierte `tests/*.rs` | Dateien |
| --- | --- | --- | --- |
| `contextra-engine` | 11 | 28 | `auto_extraction_default_enabled.rs`, `auto_extraction_runtime_mode.rs`, `auto_extraction_wiring.rs`, `auto_triple_extraction.rs`, `chunker_golden_tests.rs`, `chunker_hardening_tests.rs`, `chunker_robustness.rs`, `crud_error_robustness.rs`, `decay_and_expiry.rs`, `export_import_roundtrip.rs`, `hybrid_adaptive_overfetch.rs`, `hybrid_pathrag_snapshot.rs`, `hybrid_query_fusion.rs`, `hybrid_signal_failure_semantics.rs`, `invariant_determinism.rs`, `invariant_durability.rs`, `invariant_tenant_isolation.rs`, `kv_lock_send_and_ordering.rs`, `metrics_instrumentation.rs`, `openie_determinism_and_provenance.rs`, `pending_embeddings.rs`, `query_builder_scope_acorn.rs`, `query_builder_time_travel.rs`, `rule_based_extraction_determinism.rs`, `tenant_collection_handle_sharing.rs`, `tenant_index_persistence_reload.rs`, `tenant_policy_required.rs`, `tenant_wrapper_coverage.rs` |
