# TASKS.md — Schrumpfendes Arbeitspaket-Backlog (Contextra)

> **Normative Quelle:** `docs/SPEC.md` §9 (Arbeitsplan `R0`–`R4`, Basis `a4dfa1e79`).
> **Pflegeregeln (Anti-Bloat):**
> 1. Immer **genau ein** Paket bearbeiten; Dateigrenzen des Pakets strikt einhalten.
> 2. Nach Grün-Lauf von `./scripts/verify.sh` das abgeschlossene Paket **aus dieser Datei entfernen** und als Einzeiler in `PROGRESS.log` protokollieren.
> 3. Neue Blocker oder entdeckte Bugs werden hier als eigenständiges Paket eingetragen, bevor Code geändert wird.

---

## Phase R0 — Blocker weg, CI grün, CVEs eliminiert

- **[ ] `R0.1` Build & CI entblocken**
  - **Scope:** `crates/contextra-vector/`, `crates/contextra-graph/`, `crates/contextra-crypto/`, `crates/contextra-testkit/`, `.github/workflows/ci.yml`, `Cargo.toml` (`[profile.release]`)
  - **Depends on:** –
  - **Inhalt:** `diskann/vector_index_impl.rs:184` (`E0308`), 2 Mmap-Tests + `mmap`-Feature-Kopplung; 3 Release-Tests in `graph`; `cargo fmt --all`; `clippy` in `crypto` & `testkit`; `testkit/invariant_coverage.rs`; `ci.yml` anlegen; `lto = "thin"`.
  - **Gate:** `./scripts/verify.sh --workspace --nextest`

- **[ ] `R0.2` Krypto-, Supply-Chain- & License-Rückbau (`D-27`..`D-33`)**
  - **Scope:** `crates/contextra-crypto/`, `crates/contextra-durable-fs/` (entfernen), `crates/contextra-sys/src/{vault,mlock}.rs`, `crates/contextra-ports/`, `crates/contextra-engine/`, `crates/contextra/`, `Cargo.toml`, `deny.toml`
  - **Depends on:** `R0.1`
  - **Inhalt:** Tote `crypto`-Module inkl. `ed25519-dalek` (`RUSTSEC-2026-0620`) & `lru` (`RUSTSEC-2026-0253`) entfernen; `durable-fs`, `sys/{vault,mlock}`, `LicenseGate`/`OpenFastGate` entfernen; `bincode`/`fxhash`/`flatbuffers`/`tokio=["full"]`/`deny.toml` bereinigen.
  - **Gate:** `./scripts/verify.sh --workspace --deny`

- **[ ] `R0.3` Store-Testsuite 100 % grün & Tooling-Fix**
  - **Scope:** `crates/contextra-store/`, `tools/contextra_bench_all.py`, `tests/arch/`
  - **Depends on:** `R0.1`
  - **Inhalt:** Alle 17+1 roten Store-Tests fixen (inkl. `S-01` `memtable::shard_for`); Falsch-Positiv-Scanner in `contextra_bench_all.py` beheben; `tests/arch` als Workspace-Mitglied verdrahten.
  - **Gate:** `./scripts/verify.sh -p contextra-store --fault --nextest`

---

## Phase R1 — Korrektheit & Wurzelbugs

- **[ ] `R1.1` Plattform & OS-Primitiven (`S-02`, `R-4`)**
  - **Scope:** `crates/contextra-sys/`, `crates/contextra-ports/`
  - **Depends on:** `R0.2`
  - **Inhalt:** Echter `DirLock` (`File::try_lock`), einheitliches `write_atomic`/`sync_dir` in `contextra-sys`, `DurabilityError::DirSyncUnavailable` (Windows Tier 2).
  - **Gate:** `./scripts/verify.sh -p contextra-sys -p contextra-ports`

- **[ ] `R1.2` Store Concurrency & Durability (`S-03`, `S-04`, `R-5`, `R-6`)**
  - **Scope:** `crates/contextra-store/`, `crates/contextra-types/`
  - **Depends on:** `R0.3`, `R1.1`
  - **Inhalt:** `LeaderCancelGuard`-Livelock (`S-03`), Lock-Ordnung (`lock_order.rs` ↔ `compaction.rs`/`write.rs`) + Debug-Checker, `wal/flusher.rs` Poison-Drain, `DurabilityMode` (CRC-32 Default), `ContextraError` ≤ 24 B, typsicheres `Poisoned`.
  - **Gate:** `./scripts/verify.sh -p contextra-types -p contextra-store --fault`

- **[ ] `R1.3` Text, Engine & MCP Korrektheit (`R-01c`, `R-01e`, `R-02a`, `M-01`, `M-02`)**
  - **Scope:** `crates/contextra-text/`, `crates/contextra-engine/`, `crates/contextra-mcp/`
  - **Depends on:** `R0.2`
  - **Inhalt:** `wand.rs:295` `'0'`-Prefix-Bug, `docid-128`-Truncation, `compound_splitter` `min_component_len`, `supersedes` Snapshot-Isolation (kein `u64::MAX`), Multi-Anchor-Drop, TOCTOU-Pin, `AUTO_EXTRACTION_REGISTRY` in `Collection`, `relate_bidirectional`/`relate_n_ary`, MCP Tenant-Mismatch + `contextra_upsert`.
  - **Gate:** `./scripts/verify.sh -p contextra-text -p contextra-engine -p contextra-mcp`

- **[ ] `R1.4` Erasure-Entschlackung (`D-34`)**
  - **Scope:** `crates/contextra-store/`, `crates/contextra-text/`, `crates/contextra-engine/`
  - **Depends on:** `R1.2`, `R1.3`
  - **Inhalt:** Hot-Path-Steuer (`index_struct.rs:700`, 8-MiB-Boot-Journal) entfernen und auf pragmatisches Löschmodell (`delete` Tombstone + synchrones `drop_collection` + `compact()`) umbauen.
  - **Gate:** `./scripts/verify.sh -p contextra-store -p contextra-text -p contextra-engine`

---

## Phase R2 — Performance- & Ressourcen-Hebel

- **[ ] `R2.1` `contextra-engine` Hybrid-Hot-Path (`R-01a/b/d`)**
  - **Scope:** `crates/contextra-engine/`
  - **Depends on:** `R1.3`, `R1.4`
  - **Inhalt:** Vector ∥ Text parallel (`tokio::join!`), exakt 1× Hydration nach RRF, `RoaringBitmap`-Metadatenfilter.
  - **Gate:** `./scripts/verify.sh -p contextra-engine`

- **[ ] `R2.2` `contextra-ports` & `contextra-store` Zero-Copy (`S-05`)**
  - **Scope:** `crates/contextra-ports/`, `crates/contextra-store/`, `crates/contextra-mvcc/`
  - **Depends on:** `R1.2`
  - **Inhalt:** `(Bytes, Bytes)`-Scan mit Pushdown-Limit + Accumulator-Guard + SSI-Prefix-Tracking (Ziel `range_scan` ≤ 1,5× `redb`), Commit-Clones reduzieren.
  - **Gate:** `./scripts/verify.sh -p contextra-ports -p contextra-store -p contextra-mvcc`

- **[ ] `R2.3` `contextra-text` Skalierung (`R-02b/c`)**
  - **Scope:** `crates/contextra-text/`
  - **Depends on:** `R1.4`
  - **Inhalt:** Delta-/Segment-Posting-Updates statt $O(N^2)$, LRU-Byte-Budget für `ResidentPostingIndex`, Commit-Sichtbarkeit & selektives Rollback.
  - **Gate:** `./scripts/verify.sh -p contextra-text`

- **[ ] `R2.4` `contextra-graph` Skalierung (`R-03a/b/c`, `D-33`, `R-1`)**
  - **Scope:** `crates/contextra-graph/`
  - **Depends on:** `R0.1`
  - **Inhalt:** Zero-Copy-Snapshot-PPR, Base+Delta für 15 `Arc`-Collections, 3 letzte `.expect()` (`cow.rs:176,183,283`) entfernen, ~4,9k LOC Ballast entfernen.
  - **Gate:** `./scripts/verify.sh -p contextra-graph`

- **[ ] `R2.5` `contextra-vector` & `contextra-simd` (`D-35`)**
  - **Scope:** `crates/contextra-vector/`, `crates/contextra-simd/`
  - **Depends on:** `R0.1`
  - **Inhalt:** HNSW-Read-Path lock-/allokationsarm, integrierte SIMD-NaN/Inf-Prüfung (untrusted ≤ 1,2×), totes `RaBitQ` entfernen, 8-Kern-Contention-Messung.
  - **Gate:** `./scripts/verify.sh -p contextra-vector -p contextra-simd`

---

## Phase R3 & R4 — Architektur-Konsolidierung, RAG-Reife & Gesamtnachweis

- **[ ] `R3.1` Crate-Bereinigung (`D-28`, `D-32`, `S-07`)**
  - **Scope:** `crates/contextra-db/` (auflösen), `crates/contextra/`, `crates/contextra-rank/`, `crates/contextra-checkpoint/`, `crates/contextra-ingest/` (auslagern), `Cargo.toml`
  - **Depends on:** `R2.1`, `R2.2`, `R2.3`, `R2.4`, `R2.5`
  - **Gate:** `./scripts/verify.sh --workspace --nextest`

- **[ ] `R3.2` Echte lokale LLM-Pipeline & Dogfooding (`M-03`, `M-04`, `docs/SPEC.md` §7.5)**
  - **Scope:** `crates/contextra-infer-ollama/`, `crates/contextra-infer-onnx/`, `crates/contextra-mcp/`, `tools/local-llm/contextra-dev/`
  - **Depends on:** `R3.1`
  - **Gate:** `./scripts/verify.sh -p contextra-mcp -p contextra-infer-ollama` + ≥ 50-Query-Retrieval-Eval über 100 % Korpus

- **[ ] `R4.1` Validierter Gesamtnachweis (`docs/SPEC.md` §8.1, §8.3)**
  - **Scope:** Gesamter Workspace auf Zielhost (`Swap = 0`, `ext4`/`xfs`, ≥ 8 Kerne)
  - **Depends on:** `R3.2`
  - **Gate:** `./scripts/verify.sh --workspace --nextest --deny` + Loom/Miri/Fuzz-Smoke + Benchmark-Abnahme
