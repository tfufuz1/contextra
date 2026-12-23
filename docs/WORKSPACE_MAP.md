# Workspace-Karte (`docs/WORKSPACE_MAP.md`)

> **Automatisch generiert** durch `python3 tools/extract/generate_workspace_map.py` aus `cargo metadata --no-deps` und `capabilities.toml`. Nicht manuell bearbeiten.

## Übersicht (Verifiziert)

- **Toolchain (`rust-toolchain.toml`):** Rust `1.89.0`
- **Workspace-Mitglieder:** 19 Crates (15 `default-members`, 4 nur mit `--workspace` oder `-p`)

## Crates, Ringe, Abhängigkeiten und Features

| Crate | Ring | Reife | Default-Member | Pfad | Interne `[dependencies]` | Cargo-Features |
| --- | --- | --- | --- | --- | --- | --- |
| `contextra-crypto` | Ring 0 | beta | ja | `crates/contextra-crypto` | `contextra-ports`, `contextra-sys`, `contextra-types` | `test-utils` |
| `contextra-ports` | Ring 0 | stable | ja | `crates/contextra-ports` | `contextra-types` | – |
| `contextra-simd` | Ring 0 | beta | ja | `crates/contextra-simd` | – | `simd-avx512`, `std` (Default: `std`) |
| `contextra-sys` | Ring 0 | beta | ja | `crates/contextra-sys` | – | – |
| `contextra-text` | Ring 0 | beta | ja | `crates/contextra-text` | `contextra-types` | `domain-vocabs` (Default: `domain-vocabs`) |
| `contextra-types` | Ring 0 | beta | ja | `crates/contextra-types` | – | – |
| `contextra-vector` | Ring 0 | beta | ja | `crates/contextra-vector` | `contextra-ports`, `contextra-simd`, `contextra-types` | `adaptive-ef`, `rabitq` |
| `contextra-store` | Ring 1 | beta | ja | `crates/contextra-store` | `contextra-crypto`, `contextra-ports`, `contextra-sys`, `contextra-types` | `exp1-sst-only-probe`, `fault-injection`, `memory-only-storage`, `test-hooks` |
| `contextra-infer-http` | Ring 2 | alpha | nein | `crates/contextra-infer-http` | `contextra-ports`, `contextra-types` (opt) | `client`, `ports-compat` (Default: `client`, `ports-compat`) |
| `contextra-ingest` | Ring 2 | alpha | ja | `crates/contextra-ingest` | `contextra-types` | `all-formats`, `fmt-docx`, `fmt-email`, `fmt-pdf`, `ingest-office`, `xml`, `zip-container` (Default: `ingest-office`) |
| `contextra-engine` | Ring 3 | beta | ja | `crates/contextra-engine` | `contextra-crypto`, `contextra-ports`, `contextra-store`, `contextra-text`, `contextra-types`, `contextra-vector` | `calibration`, `decay-controller`, `dibud`, `test-utils` |
| `contextra` | Ring 4 | beta | ja | `crates/contextra` | `contextra-engine`, `contextra-infer-http` (opt), `contextra-ingest`, `contextra-ports`, `contextra-store`, `contextra-types` | `http-embeddings`, `ingest-office` (Default: `http-embeddings`, `ingest-office`) |
| `contextra-cli` | Ring 4 | alpha | ja | `crates/contextra-cli` | `contextra-mcp`, `contextra` | `ingest-office` (Default: `ingest-office`) |
| `contextra-mcp` | Ring 4 | beta | ja | `crates/contextra-mcp` | `contextra-ports`, `contextra-types`, `contextra` | `ingest-office`, `test-utils` (Default: `ingest-office`) |
| `contextra-arch-tests` | Tooling | – | ja | `tests/arch` | – | – |
| `contextra-bench` | Tooling | alpha | nein | `benchmarks/contextra-bench` | `contextra-engine`, `contextra-ports`, `contextra-store`, `contextra-sys`, `contextra-types`, `contextra-vector` | `external-benchmarks` |
| `contextra-e2e` | Tooling | alpha | nein | `tests/e2e` | – | `acceptance` |
| `contextra-testkit` | Tooling | beta | ja | `crates/contextra-testkit` | `contextra-ports`, `contextra-types` | `erasure-conformance`, `testkit` (Default: `testkit`, `erasure-conformance`) |
| `storebench` | Tooling | – | nein | `tools/storebench` | `contextra-sys`, `contextra-text`, `contextra-types`, `contextra` | – |

## Test-Erreichbarkeit (`autotests = false`)

Folgende Crates setzen `autotests = false` und enthalten Top-Level-Dateien unter `tests/*.rs`, die über kein deklariertes `[[test]]`-Ziel eingebunden werden:

| Crate | Deklarierte `[[test]]`-Ziele | Unkompilierte `tests/*.rs` | Dateien |
| --- | --- | --- | --- |
| `contextra-store` | 13 | 1 | `loom_pending_signal.rs` |
