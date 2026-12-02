# TASKS.md — Schrumpfendes Arbeitspaket-Backlog (Contextra)

> **Stand:** 2026-12-02 · **Basis-HEAD:** `ffd75a6b0` · **Normative Quelle:** `docs/SPEC.md` §9 (MSA v3.2, `R0.1`–`R4.1`, inkl. Erratum `E-34`) · **Befundquelle:** `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` (Evidenz `evidence/bench-20261202T011303Z-b792f7f32/`).
> **Pflegeregeln (Anti-Bloat):**
> 1. Immer **genau ein** Paket bearbeiten; Dateigrenzen des Pakets strikt einhalten (`AGENTS.md` Regel 10).
> 2. Nach Grün-Lauf von `./scripts/verify.sh` das abgeschlossene Paket **aus dieser Datei und der Crate-`TASKS.md` entfernen** und als Einzeiler in `PROGRESS.log` protokollieren.
> 3. Neue Blocker oder entdeckte Bugs zuerst hier bzw. in der Crate-`TASKS.md` als eigenes Paket eintragen, dann Code ändern.
> 4. **Detail-Spezifikation je Crate:** `crates/<crate>/TASKS.md` (Pakete, Spezifikation, Gates) → `crates/<crate>/PLAN.md` (Hintergrund). Diese Root-Datei hält nur Reihenfolge, Abhängigkeiten und Gates.
>
> **Norm-Hinweis (Rangfolge `docs/SPEC.md` §2):** Das Fehlerinventar (Rang 5) fordert in `R0.3a` den Rückbau des „kompletten Erasure-Apparats“ inkl. `store/src/erasure/`. `docs/SPEC.md` §5 + Erratum `E-34` (Rang 1) behalten den **schlanken G1/G3-Löschkern**; dieser Backlog folgt der SPEC. Ein Rückbau des Kerns bräuchte einen Beschluss + Erratum (Regel 1).

---

## §0 Verifizierter Ist-Stand (HEAD `ffd75a6b0`, vor/nach Benchmark `b792f7f32`)

| Bereich | Stand |
| --- | --- |
| Build | `cargo check --workspace --all-targets --locked` **grün**. `B-01`/`B-02`/`B-03` (DiskANN, `harness_build`) **erledigt**; DiskANN/RaBitQ, `contextra-ingest`, `durable-fs`, `sys/{vault,mlock}`, `ports/{license,plugin,ledger}` **entfernt** |
| Clippy (`--all-targets -D warnings`) | rot in `store` (lib 134 / test 101), `graph` (94 / 850), `text` (99 / 224), `mvcc` (1); weitere (`engine` 47, `mcp` 23, `bench` 22, `db` 6, `contextra` 4) werden erst nach Upstream-Fixes messbar |
| Offene Hauptdefekte | Runner-Parser `M-01` (nextest-Format), Fuzz-Manifeste `B-04` (4 Crates), Loom-Build `B-06`, Graph-Deep-Clone `P-03` (33×/35×), RRF-Defaults `P-01` (1/3 statt 1.0/0.65/0.35), `partial_rebuild`-Recall `P-02` (0,436), untrusted Distanz `P-06` (≤ 2,14×), `range_scan` `D-05` (3,83× `redb`), Stdio-Tests `P-09`, `test_tdel_1` `P-08`, `bincode` (`R-7`), Panic-Fläche `G-02` (2 532) |
| Am HEAD bereits behoben / überholt | `D-02` (Testname/Assertion `commit_tests`), `P-10` (`invariant_coverage` nicht mehr vorhanden), `HnswPurger`/`ledger`/`ScanTarget`, `sled` in `bench` |
| **Rev. 7 Performance-Blindstellen (`E-43`, `D-38`…`D-45`)** | `P-12` RRF-Kern (2×10k = 11,46 ms) · `P-13` SSI `O(Historie)` (97 µs @ 1000 Reads) · `P-14` BLAKE3 im Bloom-/Sharding-Hot-Path · `P-15` `spawn_blocking` je SST-Blockread (ungecacht 9,4 µs), Open 50,5 ms · `P-16` HNSW-Write-Lock/Allokation im Suchpfad, Recall nur auf Zufallsdaten (0,604) · `P-17` sequenzielle Hybrid-Signale ohne Latenz-Bench · `P-18` ungültiger Checkpoint-Bench (wachsender Zustand). Details: `docs/ENTSCHEIDUNGEN.md` §1c, Fehlerinventar §2.6 |

---

## Phase R0 — Workspace, CI & Rückbau

- **[ ] `R0.1` Runner-Ehrlichkeit & Fuzz-Manifeste (`M-01`, `M-03`, `M-04`, `B-04`)** — *zuerst, sonst sind alle Folge-Gates blind*
  - **Scope:** `tools/{contextra_bench_all,bench_micro,bench_overnight,bench_verify}.py`, `tools/tests/`, `crates/{crypto,mcp,text,vector}/fuzz/Cargo.toml`
  - **Depends on:** –
  - **Inhalt:** nextest-Parser fail-closed (`PARSE_ERROR` statt `0 rot`), Log-/RSS-Cap je Schritt; `INVALID ⇒ FAIL`; Fuzz-Manifeste ohne `[lints] workspace = true`-Bruch (alle 19 Targets bauen). **Details:** `benchmarks/contextra-bench/TASKS.md` `WP-B-02a/b`, `crypto` `WP-03`, `text` `WP-01`, `vector` `WP-01`, `mcp` `WP-01`.
  - **Rev. 7 (`D-38`):** zusätzlich `bench` `WP-B-06` — `SETUP_DOMINIERT`/Einzellauf/`INVALID` ⇒ FAIL, `E-43`-Zielwert-Tabelle, Pflicht-Benches (`hybrid_query_bench`, `ssi_validation_by_history_len`, `bloom_probe`, `hnsw_search_concurrent`, `bm25_query_*`).
  - **Gate:** `python3 -m pytest tools/tests -q`; `cargo fuzz build` für alle 19 Targets; Re-Parse von `bench-20261202…` zeigt `store` 19+6, `db` 14+1, `graph` 3+1, `mcp` 4, `engine` 1, `contextra` 1, `testkit` 1.

- **[ ] `R0.2` Clippy-Nullstand (`G-01`)**
  - **Scope:** `crates/contextra-{store,graph,text,mvcc,engine,mcp,db}/`, `crates/contextra/`, `benchmarks/contextra-bench/` (mechanische Lint-Fixes, je Crate ein PR)
  - **Depends on:** –
  - **Inhalt:** Reihenfolge `mvcc` → `text` → `graph` → `store` → `engine` → `mcp` → `contextra`/`db`/`bench`; `indexing_slicing`, Truncation-Casts, `HashMap`→`BTreeMap`, `std::env`/`Instant`/`thread_rng` → Ports; `TenantId::new` → `try_new`; keine pauschalen `allow`. **Details:** `crates/<crate>/TASKS.md` `WP-G1`/`R0.2`/`WP-01`.
  - **Gate:** `cargo clippy --workspace --all-targets --locked -- -D warnings` = 0.

- **[ ] `R0.3a` Löschkern fertigstellen (`§5`, `D-34` Rev. 6, `P-08`)**
  - **Scope:** `store`, `engine`, `ports`, `types`, `text`, `vector`, `graph`, `contextra`, `testkit`, `mcp/tools_erase.rs`, `docs/SPEC.md`
  - **Depends on:** `R0.2`
  - **Inhalt:** `KernelStoreScanner` (`K-51`/`ResolvedScope`), lazy `Journal::open` (≤ 64 KiB), dynamische `expected_layers`; `TextErasure`/`HnswErasure` (Leak-Fix + on-disk Compact-Save/Unlink)/`GraphErasure` in `LayerRegistry`; `drop_collection` crash-resumierbar; Ursache von `test_tdel_1` (60-s-Hang) und `test_tenant_drop_collection_…` per Repro beheben; `INV-FSYNC-1` + `docs/erasure/13-contextra-testkit.md` (oder Verweise entfernen). **Details:** `store` `WP-E0`, `vector` `WP-02`, `text` `WP-02`, `engine` `WP-00b`, `contextra` `WP-03`, `testkit` `WP-TK-02`.
  - **Gate:** `./scripts/verify.sh --workspace --nextest`; `deletion_e2e` 3× stabil.

- **[ ] `R0.3b` Restlicher Dead-Code-Rückbau (`M-07`, `D-33`)**
  - **Scope:** `crates/contextra-graph/` (~4,9k LOC), `crates/contextra-rank/` (~2,3k LOC), `benchmarks/`
  - **Depends on:** `R0.2`
  - **Inhalt:** Nur Module mit **0 externen Nutzern** (`rg`-Nachweis im PR; Hilfen `tools/dead_code_pruner.py`) löschen; `SystemClock` → `Clock`-Port. **Details:** `graph` (`R0.3b` in `PLAN.md`), `rank` `WP-RK-03`.
  - **Gate:** `cargo check --workspace --all-targets`; `tests/arch` grün.

---

## Phase R1 — Fundament, Store-Korrektheit, WAL v4 & Supply-Chain-Abschluss

- **[ ] `R1.1` `sys`, `types`, `ports` Fundament (`R-4`, `R-6`, `D-04`, `D-07`, `D-09`)**
  - **Scope:** `crates/contextra-{sys,types,ports}/`
  - **Depends on:** `R0.2`
  - **Inhalt:** `ContextraError ≤ 24 B` + `Poisoned`/`DurabilityOutcomeUnknown`/`DirSyncUnavailable`/`AlreadyLocked`; kanonisches `DurabilityMode`; `DirLock` (`File::try_lock`, kein Unlink-on-Drop), `write_atomic`, `sync_dir`, `PlatformCaps`; Miri-Isolation `fsync`. **Details:** `types` `WP-03/04`, `sys` `WP-02`, `ports` `WP-04`.
  - **Gate:** `./scripts/verify.sh --workspace`; `miri__sys__{sb,tb}` grün.

- **[ ] `R1.2` `store`, `mvcc`, `sync`, `testkit` Korrektheit, WAL v4, Loom (`B-05`, `B-06`, `D-01`–`D-06`)**
  - **Scope:** `crates/contextra-{store,mvcc,sync,testkit}/`, `crates/contextra-checkpoint/` (nur Folgeanpassungen)
  - **Depends on:** `R1.1`, `R0.1`
  - **Inhalt:** Loom-Cfg `contextra_loom` + `SnapshotRegistry`-Handle statt `self: &Arc<Self>`; `MemTable`-Sharding; `MFW4` + Golden-Fixtures + Crash-Tests; Flusher-Drain/Poison typisiert; `LeaderCancelGuard` ohne `try_lock`; 19 FAIL + 6 TIMEOUT triagieren und beheben (Ursachen in `KNOWLEDGE.md`); `B-05`-Gating; OOM-Schutz des Proptests; Miri-taugliche VFS; Bench-Validität `M-02`. **Details:** `mvcc` `WP-02a/b`, `sync` `WP-01a`, `store` `WP-L1/W1/M2/T2/X1/B1`, `testkit` `WP-TK-02`/`NEU-TK-1`.
  - **Rev. 7 (`D-41`):** `store` `WP-P1` gemeinsam mit `WP-M2` — XXH3-Sharding + SSTable **V5** (`bloom_hash_id`, Golden-Fixtures V4/V5, Crash-Test); Gate `bloom_probe` ≤ 15 ns, `MemTable Concurrent Puts` ≤ 1,8 ms.
  - **Gate:** `./scripts/verify.sh -p contextra-store -p contextra-mvcc -p contextra-sync --fault --nextest` (Store 3×); `loom__{engine,mvcc,store}`, `san__{asan,tsan}__store`, `miri__store__{sb,tb}` 0 failed.

- **[ ] `R1.3` `text`, `graph`, `checkpoint`, `vector`, `engine` Persistenz (`R-7`, `D-08`)**
  - **Scope:** `crates/contextra-{text,graph,checkpoint,vector,engine}/`, `Cargo.toml`, `deny.toml`
  - **Depends on:** `R1.1`, `R2.3a` (Graph-Datenmodell vor Codec)
  - **Inhalt:** LE-Codecs `CTM2`/`CTF2`, `CGE3`/`CGP3`/`CGH3` + Golden-/Korruptionsfixtures; `bincode` workspace-weit entfernt ⇒ `deny.toml` `advisories.ignore = []`; Hardlink-Cloner (`.sst`+`MANIFEST`, `sync_dir`, `wal_tail_offset`, Rebuild-Restore). **Details:** `text` `WP-03`, `graph` `R1.3`, `checkpoint` `WP-04`, `vector` `WP-04`, `engine` `WP-01`.
  - **Rev. 7 (`D-38`, `D-45`):** `checkpoint` `WP-11` — Bench mit konstantem Zustand + Phasen-Spans; Gate `create_checkpoint` 1 KB ≤ 100 µs, 100 KB ≤ 1,5 ms, Restore ≥ 50k Docs/s.
  - **Gate:** `./scripts/verify.sh --workspace --deny --nextest`; Checkpoint-Restore-Crash-Test grün.

---

## Phase R2 — Skalierung & Hot-Path-Performance

- **[ ] `R2.1` `ports`, `store`, `mvcc` Zero-Copy-Scans (`D-05`, `P-11`)**
  - **Scope:** `crates/contextra-{ports,store,mvcc,testkit}/`
  - **Depends on:** `R1.2`
  - **Inhalt:** `KvPair = (Bytes, Bytes)`, lazy k-Way-Merge mit `limit`-Pushdown, `record_prefix`, `observer`-Klon nur bei `has_observers()`. **Details:** `ports` `WP-05`, `store` `WP-R2`, `mvcc` `WP-04`, `testkit` `WP-TK-03`.
  - **Rev. 7 (`D-40`, `D-42`):** `mvcc` `WP-06` (SSI `O(R·log K)`, `with_sequence_log` entfernen), `sys` `WP-04` (`SealedMap::advise`), `ports` `WP-06` (`multi_get_at`), `store` `WP-P2` (Zero-Copy-SST-Lesepfad) + `WP-P3` (Open-/Build-Latenz). Zusatz-Gates (R1): ungecachter Punktzugriff ≤ 2 µs · `random_read` ≤ 0,8× · Random-Read 100k ≤ 1,0× · `range_scan` ≤ 1,2× · `mixed_workload` ≤ 1,3× `redb` · `lsm_open_existing` ≤ 5 ms · `validate_disjoint/1000` ≤ 30 µs · SSI-Historie 1M/1k ≤ 2,0×.
  - **Gate (Criterion, CV < 15 %):** `range_scan` ≤ 1,5× `redb` (Ist 3,83×), `sequential_write` ≤ 1,5×, `mixed_workload` ≤ 2,0× (Ist 1,83×), `random_read` ≤ 1,0×.

- **[ ] `R2.2` `text` Skalierung & Korrektheit (`P-07`)**
  - **Scope:** `crates/contextra-text/` · **Depends on:** `R1.3`
  - **Inhalt:** `'0'`-Prefix-Bug (Repro zuerst), In-RAM-`TombstoneSet`, `DeltaPostingBuffer`, SIEVE-Cache, `docid-128`, Compound-Splitter je Komponente + ≥ 500-Golden. **Details:** `text` `WP-06/07/08/04`.
  - **Rev. 7 (`D-45`):** `text` `WP-09` — Gate `bm25_query_3terms` p50 ≤ 1 ms @ 100k, 100k/10k ≤ 4×, Analyzer DE kurz ≤ 2,5 µs.
  - **Gate:** Insert 10k vs. 1k ≤ 12×; 0 LSM-Scans in `wand.rs`; Golden 500/500.

- **[ ] `R2.3a` `graph` Skalierung & Zero-Panic (`P-03`, `P-04`)**
  - **Scope:** `crates/contextra-graph/` · **Depends on:** `R0.2`
  - **Inhalt:** `CsrBase`+`GraphDelta`+`GraphWriterState`, Zero-Copy-`SnapshotGraphView`, 0 `.expect()` in `cow.rs`, 3 Release-FAILs + 1 TIMEOUT, TSan-Races/Laufzeit. **Details:** `graph` `R2.3a-1/2/3`.
  - **Rev. 7 (`D-45`):** `graph` `R2.3a-4` — binär ≤ 1,5 µs/Kante, Hyperedge ≤ 5 µs/Kante, Hyperedge-Lookup ≤ 100 ns.
  - **Gate:** `5k/15k` vs. `1k/3k` ≤ 6× (Hyperedge), `scale_100k` ≤ 4 GiB RSS; `stress__graph`, `san__tsan__graph` 0 rot.

- **[ ] `R2.3b` `vector`, `simd` (`P-02`, `P-05`, `P-06`)**
  - **Scope:** `crates/contextra-{vector,simd}/` · **Depends on:** `R1.1`
  - **Inhalt:** fusioniertes `all_finite` (Scalar/AVX2/AVX-512/NEON); 2 Mmap-Tests (Ursache Test vs. Produkt klären); 2-Hop-Rewiring in `rebuild_region_sync` + read-only Suche; `KernelTable` `pub(crate)`; 8-Kern-Contention. **Details:** `simd` `WP-03/02/04`, `vector` `WP-05a/b/c/d`.
  - **Rev. 7 (`D-43`):** `vector` `WP-06` (Telemetrie gesampelt/`try_write`, Epoch-`VisitedSet`, SQ8-Rescoring, Flat-Filter-Fallback, geclusterte Recall-Datensätze, `hnsw_search_concurrent`) + `simd` `INV-SIMD-FUSED-2`.
  - **Gate:** `compute_distance` ≤ 1,2× `simd_auto` (Ist 1,68×–2,14×); `partial_rebuild` 50 % ≥ 0,522 (Ist 0,436, Diagnose auf Zufallsdaten); **Rev. 7 (`D-43`):** Recall@10 ≥ 0,95 geclustert (`ef=64`), ≥ 0,93 nach 50 % Löschung + Rebuild, `search_k10` p50 ≤ 150 µs, 8 Threads ≥ 5,5×; `contextra-vector` 0 rot.

- **[ ] `R2.4` `engine`, `rank`, `contextra`, `db`, `types` Hot-Path & Konsolidierung (`P-01`, `P-08`, `D-28`, `D-37`, `G-02`)**
  - **Scope:** `crates/contextra-{engine,rank,db,types}/`, `crates/contextra/`, `Cargo.toml`, `capabilities.toml`, `docs/SPEC.md` §3.1/Anhang A
  - **Depends on:** `R2.1`, `R2.2`, `R2.3a`, `R2.3b`
  - **Inhalt:** `contextra-db` auflösen (45 Tests triagieren, 13–14 rote beheben); `TenantId::DEFAULT = TenantId(1)` + crash-sichere Keyspace-Migration `t:0:`→`t:1:`; `PinGuard`, `tokio::join!(vector, text)`, RAM-`FilterIndex` (`RoaringBitmap`), **gewichtetes RRF `60 / 1.0 / 0.65 / 0.35`** (eine Konstante), genau 1× Hydration, snapshot-treues `supersedes`, alle Anchors; `AutoExtractionState` je Collection; atomares `relate_*`; `types_bench` real; `.panic-baseline.json`-Ratchet. **Details:** `rank` `WP-RK-04`, `engine` `WP-06/13/08/14/11/12`, `types` `WP-05`/`P-11`, `db` `WP-DB-01..03`, `contextra` `WP-05`.
  - **Rev. 7 (`D-39`, `D-44`):** `rank` `WP-RK-05` (`fuse_weighted` über `DocId`; 2×10k ≤ 600 µs) + `engine` `WP-15` (Kandidatenpool `max(4·k, 50)`, `AtomicU64`-Zähler, `multi_get_at`-Hydration, `hybrid_query_bench`: p50 ≤ 2 ms, p99 ≤ 8 ms, ≤ 256 KiB/Query @ 100k × 384, R1).
  - **Gate:** `./scripts/verify.sh --workspace --nextest`; Eval: Hybrid R@1/R@5/MRR ≥ bester Einzel-Retriever; `stress__{contextra,engine,db}`, `san__tsan__engine` 0 rot.

---

## Phase R3 & R4 — Lokale LLM-Pipeline, Dogfooding & Validierter Gesamtnachweis

- **[ ] `R3.1` `infer-ollama`, `infer-onnx`, `mcp`, Dogfooding (`B-07`, `P-09`, `P-11`, `M-06`)**
  - **Scope:** `crates/contextra-{infer-ollama,infer-onnx,mcp}/`, `tools/local-llm/contextra-dev/`, `benchmarks/contextra-bench/`, `Cargo.toml`, `capabilities.toml`, `docs/SPEC.md` §3.1/Anhang A
  - **Depends on:** `R2.4`
  - **Inhalt:** `futures-util`-Fix; `ort` `load-dynamic` statt `download-binaries`; Aufnahme in Workspace/`capabilities.toml`/SPEC (Regel 2); Stdio-Server drain-/flush-korrekt (4 rote Tests, Ursache je Test); `contextra_upsert` → `col.upsert()`; echter `ProvenanceRecord`; ein Tenant; Szenario B real; Fixture `results.json` ersetzt. **Details:** `infer-ollama` `WP-01..04`, `infer-onnx` `WP-01..03`, `mcp` `WP-02a/03/04`, `bench` `WP-B-03/04`, `tests/arch` `WP-ARCH-02`.
  - **Rev. 7 (`D-44`):** `mcp` `WP-05` — Stdio-Overhead `contextra_search` p50 ≤ 0,5 ms, p99 ≤ 2 ms.
  - **Gate:** `./scripts/verify.sh -p contextra-mcp -p contextra-infer-ollama -p contextra-infer-onnx` + ≥ 60-Query-Eval (p50 < 10 ms); 6 Harnesses PASS.

- **[ ] `R4.1` Validierter Gesamtnachweis (`G-04`, `M-05`, `docs/SPEC.md` §8.1, §8.3)**
  - **Scope:** gesamter Workspace auf sauberem Zielhost (`Swap = 0`, `ext4`/`xfs`, `RLIMIT_MEMLOCK` gesetzt, ≥ 8 Kerne, < 88 °C, sauberer Worktree)
  - **Depends on:** `R3.1`
  - **Inhalt:** Vollständiger `contextra_bench_all.py`-Lauf + Deep-Checks (Loom ohne Attrappen, Miri `sb`+`tb`, ASan, TSan, 19/19 Fuzz); Contention-Baseline ≥ 8 Kerne. **Details:** `bench` `WP-B-05`.
  - **Gate:** `./scripts/verify.sh --workspace --nextest --deny` + Benchmark-Abnahme: **0 FAIL, 0 TIMEOUT, 0 PARTIAL, 0 SKIPPED, 0 INVALID**, Schwellen `docs/SPEC.md` §8.3.

---

## Rückverfolgbarkeit (Befund → Paket)

`B-04` → R0.1 · `B-05`/`B-06` → R1.2 · `B-07` → R3.1 · `D-01..D-04`/`D-06` → R1.2 · `D-04`/`D-07`/`D-09` → R1.1 · `D-05` → R2.1 · `D-08` → R1.3 · `P-01` → R2.4 · `P-02`/`P-05`/`P-06` → R2.3b · `P-03`/`P-04` → R2.3a · `P-07` → R2.2 · `P-08` → R0.3a/R2.4 · `P-09` → R3.1 · `P-11` → R2.1/R2.4/R3.1 · `G-01` → R0.2 · `G-02` → je Crate `WP-P0`/R2.4 · `G-03` → R1.2/R2.3b · `G-04` → R4.1 · `M-01`/`M-03`/`M-04` → R0.1 · `M-02` → R1.2 · `M-05` → R4.1 · `M-06` → R3.1 · `M-07` → R0.3b/R2.4 · `M-08` → R0.3a · **Rev. 7:** `P-12` → R2.4 (`rank` `WP-RK-05`) · `P-13` → R2.1 (`mvcc` `WP-06`) · `P-14` → R1.2 (`store` `WP-P1`) · `P-15` → R2.1 (`store` `WP-P2/P3`, `sys` `WP-04`, `ports` `WP-06`) · `P-16` → R2.3b (`vector` `WP-06`) · `P-17` → R2.4 (`engine` `WP-15`), R3.1 (`mcp` `WP-05`) · `P-18` → R1.3 (`checkpoint` `WP-11`) · `D-38` → R0.1 (`bench` `WP-B-06`) · *erledigt:* `B-01`, `B-02`, `B-03`, `D-02`, `P-10`.
