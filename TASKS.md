# TASKS.md — Schrumpfendes Arbeitspaket-Backlog (Contextra)

> **Normative Quelle:** `docs/SPEC.md` §9 (MSA v3.2, Arbeitsplan `R0.1`–`R4.1`, Basis `7e17f1b58` inkl. Erratum `E-34`).
> **Pflegeregeln (Anti-Bloat):**
> 1. Immer **genau ein** Paket bearbeiten; Dateigrenzen des Pakets strikt einhalten.
> 2. Nach Grün-Lauf von `./scripts/verify.sh` das abgeschlossene Paket **aus dieser Datei entfernen** und als Einzeiler in `PROGRESS.log` protokollieren.
> 3. Neue Blocker oder entdeckte Bugs werden hier als eigenständiges Paket eingetragen, bevor Code geändert wird.

---

## Phase R0 — Workspace, CI & Rückbau

- **[ ] `R0.1` Workspace, CI, Profile**
  - **Scope:** `Cargo.toml`, `.cargo/config.toml`, `clippy.toml`, `.github/workflows/ci.yml`, `tests/arch/`, Crate-`Cargo.toml` (`autotests = false`)
  - **Depends on:** –
  - **Inhalt:** `cargo fmt --all`; `[profile.release]` auf `lto = "thin"` + `[profile.release-dist]` (`D-36`); `.cargo/config.toml` (`xtask`), `clippy.toml` (`governance/`), `Cargo.toml` (`contextra-index`, `flatbuffers`, `tokio` minimal) bereinigen; Test-Binaries konsolidieren; `.github/workflows/ci.yml` + repariertes `tests/arch` aktivieren.
  - **Gate:** `./scripts/verify.sh --workspace --nextest`

- **[ ] `R0.2` Rückbau Welle 1 (`crypto`, `durable-fs`, `sys`, `license`, `deny`)**
  - **Scope:** `crates/contextra-durable-fs/` (entfernen), `crates/contextra-crypto/`, `crates/contextra-sys/src/{vault,mlock}.rs`, `crates/contextra-ports/`, `crates/contextra-engine/`, `crates/contextra/`, `crates/contextra-store/`, `crates/contextra-graph/`, `crates/contextra-mcp/`, `benchmarks/contextra-bench/`, `Cargo.toml`, `deny.toml`
  - **Depends on:** `R0.1`
  - **Inhalt:** `crates/contextra-durable-fs/` löschen (`D-27`); tote `contextra-crypto`-Module (~4,35k LOC inkl. `deletion_proof/`/`ed25519_proof.rs` `RUSTSEC-2026-0620`, während `hkdf_expand`/`ledger_mac` ~30 LOC für `StoreErasureKernel` bleiben) löschen (`D-29`); `sys/{vault,mlock}` löschen (`D-30`); `ports/license.rs`, `ports/plugin.rs`, `PerformanceProfile`, `OpenFastGate` löschen (`D-31`); `sled` aus `bench`, `scc` aus `mcp`/`graph`, `LruCacheBackend` aus `store` entfernen; `tokio`/`rustix`/`cpufeatures` updaten; `deny.toml` mit exakt 1 befristeter Ausnahme `RUSTSEC-2025-0141` (`bincode`) bis `R1.3`.
  - **Gate:** `./scripts/verify.sh --workspace --deny`

- **[ ] `R0.3a` Erasure-Entschlackung & Fertigstellung Löschkern (`§5`, `D-34` Rev. 6)**
  - **Scope:** `crates/contextra-store/`, `crates/contextra-engine/`, `crates/contextra-ports/`, `crates/contextra-types/`, `crates/contextra-text/`, `crates/contextra-vector/`, `crates/contextra-graph/`, `crates/contextra-mcp/`, `crates/contextra/`, `crates/contextra-testkit/`, `tools/`, `.github/workflows/`
  - **Depends on:** `R0.2`
  - **Inhalt:** Compliance-/Altlasten-Mantel (`FlushPurgeFence`, `StoreLedger`/`ports/ledger.rs`, `store/src/scanner/`, `text/inverted/purge.rs`, `vector/compat/purge.rs`, `graph/purger.rs`, `ErasureProfile::Regulated`, `CheckpointTaintPolicy`, Scheintest `test_tdel_3`) entfernen; `KernelStoreScanner` (`K-51` auf `ResolvedScope`), `Journal::open` (lazy/≤ 64 KiB Reserve) und dynamische `expected_layers` fixen; `TextErasure`, `HnswErasure` (Leak-Fix + on-disk Persist/Unlink) und schlankes `GraphErasure` in `LayerRegistry` verdrahten; `deletion_e2e::test_tdel_1` (inkl. Zweitdokument im selben Tenant) und `test_tenant_drop_collection_invalidates_cache_and_clears_data` (`D-06`) grün.
  - **Gate:** `./scripts/verify.sh --workspace --nextest`

- **[ ] `R0.3b` Rückbau Welle 2b (Tote RAG-Module & `ingest`)**
  - **Scope:** `crates/contextra-vector/`, `crates/contextra-graph/`, `crates/contextra-rank/`, `crates/contextra-ingest/` (entfernen), `crates/contextra/`
  - **Depends on:** `R0.2`
  - **Inhalt:** `vector/{diskann,quantize_rabitq}`, tote `graph`- (~4,9k LOC) und `rank`-Module (~2,3k LOC) sowie `crates/contextra-ingest/` entfernen (`D-32`, `D-33`).
  - **Gate:** `./scripts/verify.sh --workspace --nextest`

---

## Phase R1 — Fundament, Store-Korrektheit, WAL v4 & Supply-Chain-Abschluss

- **[ ] `R1.1` `sys`, `types`, `store` Fundament (`R-4`, `R-6`, `R-7`)**
  - **Scope:** `crates/contextra-sys/`, `crates/contextra-types/`, `crates/contextra-vector/`, `crates/contextra-engine/`
  - **Depends on:** `R0.3a`, `R0.3b`
  - **Inhalt:** `size_of::<ContextraError>() <= 24` + `bincode` aus `types`/`vector`/`engine` entfernen (`R-6`, `R-7`); echter `DirLock` (`File::try_lock`), `write_atomic`, `sync_dir`, `DirSyncUnavailable` in `contextra-sys` (`R-4`, `D-27`).
  - **Gate:** `./scripts/verify.sh -p contextra-sys -p contextra-types`

- **[ ] `R1.2` `store`, `mvcc`, `ports` Korrektheit & WAL v4 (`S-01`, `S-03`, `S-04`, `R-5`)**
  - **Scope:** `crates/contextra-store/`, `crates/contextra-mvcc/`, `crates/contextra-ports/`, `crates/contextra-sync/`, `tools/contextra_bench_all.py`
  - **Depends on:** `R1.1`
  - **Inhalt:** `MemTable` Hash-Sharding + 16-Way-Merge (`S-01`); `WAL_V4_HEADER` (`MFW4` CRC-32 Default) + `DurabilityMode::{Synced,Buffered,MemoryOnly}` (`S-04`); `LeaderCancelGuard` auf `parking_lot::Mutex`, Lock-Ordnung (`R-5`) + Debug-Checker, `flusher.rs` Poison-Drain (`S-03`); alle 17+1 roten Store-Tests grün; `contextra_bench_all.py` Scanner-Fixes (`§8.2`).
  - **Gate:** `./scripts/verify.sh -p contextra-store -p contextra-mvcc -p contextra-ports --fault --nextest`

- **[ ] `R1.3` `text`, `graph` Persistenz & `checkpoint` (`R-7`, `S-07`)**
  - **Scope:** `crates/contextra-text/`, `crates/contextra-graph/`, `crates/contextra-checkpoint/`, `Cargo.toml`, `deny.toml`
  - **Depends on:** `R1.1`
  - **Inhalt:** Binär-Codecs (`CTM2`/`CTF2`, `CGE3`/`CGP3`/`CGH3`) + Rebuild bei fehlendem Magic-Header implementieren → `bincode` workspace-weit entfernt, `deny.toml` auf `advisories.ignore = []` (`R-7`); `checkpoint` `.tmp`-Fix + Index-Rebuild-Restore-Vertrag (`S-07`).
  - **Gate:** `./scripts/verify.sh --workspace --deny --nextest`

---

## Phase R2 — Skalierung & Hot-Path-Performance

- **[ ] `R2.1` `ports`, `store` Zero-Copy-Scans (`S-05`)**
  - **Scope:** `crates/contextra-ports/`, `crates/contextra-store/`, `crates/contextra-mvcc/`
  - **Depends on:** `R1.2`
  - **Inhalt:** `StorageEngine` auf `KvPair = (Bytes, Bytes)` umstellen, lazy k-Way-Merge (MemTable-Batches `256` ohne Guard über `.await`) mit `limit`-Pushdown, `check_accumulator = true` und `ReadSet::record_prefix` (`S-05`); `Bytes`-Zero-Copy im Write-Pfad; `range_scan` ≤ 1,5× `redb`.
  - **Gate:** `./scripts/verify.sh -p contextra-ports -p contextra-store -p contextra-mvcc`

- **[ ] `R2.2` `text` Skalierung & Korrektheit (`R-02a/b/c/d`)**
  - **Scope:** `crates/contextra-text/`
  - **Depends on:** `R1.3`
  - **Inhalt:** In-RAM Tombstone-Set (`0` LSM-Scans in `wand.rs`, Fix `'0'`-Bug `R-02a`); `DeltaPostingBuffer` ($O(1)$ Insert `R-02b`); 64-MiB-SIEVE-Cache + Staging-Buffer (`R-02c`); `docid-128` + `compound_splitter` Teilwort-Fix + Golden-Tests (`R-02d`).
  - **Gate:** `./scripts/verify.sh -p contextra-text`

- **[ ] `R2.3a` `graph` Skalierung & Zero-Panic (`R-03a/b/c`, `R-1`)**
  - **Scope:** `crates/contextra-graph/`
  - **Depends on:** `R1.3`
  - **Inhalt:** `CsrBase` + `GraphDelta` + `GraphWriterState` (`R-03b`), Zero-Copy-`SnapshotGraphView` für PPR (`R-03a`), 0 `.expect()` in `cow.rs` + 3 Release-Tests grün (`R-03c`).
  - **Gate:** `./scripts/verify.sh -p contextra-graph`

- **[ ] `R2.3b` `vector`, `simd` Skalierung & Distanz (`§7.3`, `D-35`)**
  - **Scope:** `crates/contextra-vector/`, `crates/contextra-simd/`
  - **Depends on:** `R0.3b`, `R1.1`
  - **Inhalt:** HNSW read-only Search mit Scratch-Buffer + 2 Mmap-Tests grün; fusionierte SIMD-`all_finite`-Distanz ≤ 1,2× (`§7.3`).
  - **Gate:** `./scripts/verify.sh -p contextra-vector -p contextra-simd`

- **[ ] `R2.4` `engine`, `rank`, `contextra` Hot-Path & Konsolidierung (`D-28`, `D-37`, `§7.2`)**
  - **Scope:** `crates/contextra-db/` (auflösen), `crates/contextra-engine/`, `crates/contextra-rank/`, `crates/contextra/`, `Cargo.toml`, `capabilities.toml`
  - **Depends on:** `R2.1`, `R2.2`, `R2.3a`, `R2.3b`
  - **Inhalt:** `contextra-db` auflösen (`D-28`); kanonischer Keyspace `TenantId::DEFAULT = TenantId(1)` + Legacy-Migration nach `t:1:` (`D-37`); `FilterIndex` (`RoaringBitmap`), `PinGuard`, `Vector ∥ Text`, gewichtetes RRF (`1.0 / 0.65 / 0.35`), 1× Hydration nach RRF, Snapshot-treues `supersedes`, `AutoExtractionState` auf `Collection`, atomares `relate_*` (`§7.2`).
  - **Gate:** `./scripts/verify.sh --workspace --nextest`

---

## Phase R3 & R4 — Lokale LLM-Pipeline, Dogfooding & Validierter Gesamtnachweis

- **[ ] `R3.1` `infer-ollama`, `infer-onnx`, `mcp`, Dogfooding (`§7.6`, `§8.3`)**
  - **Scope:** `crates/contextra-infer-ollama/`, `crates/contextra-infer-onnx/`, `crates/contextra-mcp/`, `tools/local-llm/contextra-dev/`, `Cargo.toml`, `capabilities.toml`
  - **Depends on:** `R2.4`
  - **Inhalt:** `infer-ollama` (`futures-util`-Fix) und `infer-onnx` (`default = []`, `load-dynamic` ohne CI-Download) in Workspace & `capabilities.toml` aufnehmen (`D-32`); `contextra-mcp` (`contextra_upsert`-Fix, echte Provenance, `ollama`/`onnx`-Features, einheitlicher Tenant); `contextra-dev` auf `contextra`-Fassade + atomare Datei-Tx + ≥ 60-Query-Eval-Suite über 100 % Repo (`§7.6`, `§8.3`).
  - **Gate:** `./scripts/verify.sh -p contextra-mcp -p contextra-infer-ollama -p contextra-infer-onnx` + ≥ 60-Query-Retrieval-Eval über 100 % Korpus

- **[ ] `R4.1` Validierter Gesamtnachweis (`docs/SPEC.md` §8.1, §8.3)**
  - **Scope:** Gesamter Workspace auf sauberem Zielhost (`Swap = 0`, `ext4`/`xfs`, ≥ 8 Kerne)
  - **Depends on:** `R3.1`
  - **Inhalt:** Vollständiger Lauf von `contextra_bench_all.py` + Nightly Deep-Checks (Loom, Miri, Fuzz): **0 FAIL, 0 ABGEBROCHEN**, alle Schwellen aus §8.3 erfüllt.
  - **Gate:** `./scripts/verify.sh --workspace --nextest --deny` + Loom/Miri/Fuzz-Smoke + Benchmark-Abnahme
