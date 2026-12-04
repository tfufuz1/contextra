# PLAN.md — `contextra-db` (Rückbau- & Migrationsspezifikation)

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> Stand: 2026-12-02 · HEAD: `b792f7f32` (Detail-Analyse `7c4f50b80`) · Normative Basis: `docs/SPEC.md` (MSA v3.2, E-34: §3.2 #1, §9 `F3.1`), `docs/ENTSCHEIDUNGEN.md` (Rev. 6, `D-28`, `D-30`), `TASKS.md` · STATUS: DECOMMISSIONING / AUFLÖSUNG
> Zerlegte Befund- & Stabilisierungsquellen (Rang 5, bei Widerspruch gewinnt `docs/SPEC.md` MSA v3.2): `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` (`B-04`, `M-07`), `docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md` (`P-07`)
> Entscheidungen `DEC-xx` → `SPEC.md` §1 · Live-Status → `STATUS.md`.

---

### Quellen- & Befund-Traceability (`SPEC.md` · `Fehlerinventar` · `Audit-Plan`)
| Quelle & ID | Befund / Vorgabe für `contextra-db` | Ziel-WP | `TASKS.md` |
| --- | --- | --- | --- |
| Fehlerinventar `B-04`, `M-07` · `SPEC` §3.2 #1, `D-28`, `D-30` | 2 089 LOC Re-Export-Shim + tote Module (`volatile_vault`, `homeostat`, `pid_latency_controller`, `multistep`) auflösen; `diskann_collection_fallback` löschen (`B-04`); erhaltenswerte Integrationstests konsolidiert nach `crates/contextra/tests/` migrieren; `contextra` & `contextra-bench` direkt auf `contextra-engine` umstellen | `WP-DB-01`–`WP-DB-03` | `F3.1` |

---

## §1 Verifizierte Ist-Baseline (HEAD `b792f7f32`, Basis-Analyse `7c4f50b80`)

- **LOC-Inventar (gemessen via `wc -l`):**
  - `src/*.rs`: **2.089 LOC** über 5 Rust-Dateien (`docs/SPEC.md` §3.2 Nr. 1):
    - `src/lib.rs`: **863 LOC** — davon **123 LOC** (Z. 1–123) reiner Re-Export-Shim (`prelude`, `advanced`, `decay_controller`, `fusion`, `erasure`) und **740 LOC** (Z. 124–863) Inline-`#[cfg(test)] mod tests` mit **27 Tests**.
    - `src/volatile_vault.rs`: **592 LOC** (inkl. 11 Unit-Tests; nutzt `vault_sys.inc` 34 LOC & `vault_compat.inc` 2 LOC) — **tot / `D-30`**.
    - `src/multistep.rs`: **442 LOC** (nutzt `multistep_pid.inc` 31 LOC) — **tot / `D-28`** (Ausnahme: `QueryRewriter`-Trait).
    - `src/pid_latency_controller.rs`: **134 LOC** — **tot / `D-28`**.
    - `src/homeostat.rs`: **58 LOC** — **tot / `D-28`**.
  - `tests/*.rs`: **10.357 LOC** über **45 Integrationstest-Dateien** (plus `proptest_search_invariants.proptest-regressions`).
  - `examples/*.rs`: **359 LOC** über 4 Dateien (`collections.rs` 133, `hybrid_search.rs` 108, `quickstart.rs` 76, `db_standalone.rs` 42).
  - `fuzz/fuzz_targets/rrf_fusion.rs`: **86 LOC**.
  - **Rust-Dateien gesamt:** **12.891 LOC** (`12.958` inkl. 3 `.inc`-Dateien).
- **Build-Status:**
  - Aktiver Workspace-Member in Root-`Cargo.toml` (`members` Z. 10, `default-members` Z. 40, `[workspace.dependencies]` Z. 98), `capabilities.toml` (Z. 66–77, Ring 3 / Klasse C, 11 interne `may_depend_on`-Kanten) und `deny.toml` (`tokio`-Wrapper Z. 49).
  - `crates/contextra-db/Cargo.toml` führt noch `experimental-diskann = ["contextra-vector/experimental-diskann"]` (Z. 48) und `[[test]] diskann_collection_fallback` (Z. 61–63) sowie tote Features `edge-reinforcement-learning`, `coherence-bonus-fusion`, `volatile-vault`.
- **Workspace-Abhängige & Referenzen (verifiziert via `rg "contextra[-_]db"`):**
  1. **`crates/contextra/`:** `Cargo.toml:15`, `src/lib.rs:49,58`, `src/builder.rs:32,68,70,80,84,171`, `src/agent_memory.rs:31`, `src/query_rewriter.rs:27`, `src/performance_profile.rs:307-322` *(entfällt bereits in `F1.1`)*, `tests/llm_query_rewriter.rs:15`.
  2. **`benchmarks/contextra-bench/`:** `Cargo.toml:39`, `src/main.rs:6`, `src/beir_eval.rs:12`, `src/bin/scale_100k.rs:5`.
  3. **Root-Benchmarks:** `benchmarks/{competitive_bench,migration_benchmarks,relate_bench,rrf_scale_bench,scale_bench}.rs`.
  4. **Architektur-, Sicherheits- & Tooling-Dateien:** `tests/arch/src/lib.rs` (Z. 39, 241), `tests/unsafe_islands.rs` (Z. 20), `deny.toml` (Z. 49), `tools/generate_interface_spec.py` (Z. 64, 85), `tools/contextra_bench_all.py` (Z. 150 `"db"` in `DURABILITY_CRATES`).

---

## §2 Rückbau- & Migrationsmatrix

### 2.1 Quellmodule, Examples & Fuzz (`src/`, `examples/`, `fuzz/`)

| Datei / Modul (`crates/contextra-db/`) | LOC | Schicksal | Ziel / Begründung (`D-28`, `D-30`, `D-33`) |
|---|---|---|---|
| `src/lib.rs` (Z. 1–123: `prelude`, `advanced`, `decay_controller`, Root-Re-Exports) | 123 | **Entfällt als Zwischenschicht** | Konsumenten (`contextra`, `contextra-bench`) importieren direkt aus `contextra_engine`, `contextra_ports` und `contextra_types` (`D-28`). |
| `src/lib.rs` (Z. 124–863: `mod tests`, 27 Tests) | 740 | **Migriert nach `crates/contextra/tests/`** | Kern-Tests werden in die konsolidierte `contextra`-Integrationssuite (`R-9`) übernommen (`test_stats_live_data_and_weak_reference_lifecycle` an bereinigte `rank`/`engine`-APIs aus `F1.7`/`F3.1` anpassen). |
| `src/homeostat.rs` (`RerankDeadline`, `RerankPidController`) | 58 | **Ersatzlos gelöscht** | Totes Modul ohne Produktionspfad (`D-28`). |
| `src/pid_latency_controller.rs` (`PidLatencyController`, `LatencyBudgetGuard`) | 134 | **Ersatzlos gelöscht** | Totes Modul ohne Produktionspfad (`D-28`). |
| `src/multistep.rs` + `src/multistep_pid.inc` | 473 | **Ersatzlos gelöscht (Ausnahme: `QueryRewriter`)** | `MultiStepConfig`/`MultiStepEngine`/`MultiStepResult`/`PidController` entfallen (`D-28`); einzig der `QueryRewriter`-Trait wird vor Löschung nach `contextra-ports` oder `crates/contextra/src/query_rewriter.rs` migriert. |
| `src/volatile_vault.rs` + `src/vault_compat.inc` + `src/vault_sys.inc` | 628 | **Ersatzlos gelöscht** | Totes Vault-/mlock-Modul ohne Produktionsaufrufer (`D-28`, `D-30`). |
| `examples/{collections,hybrid_search,quickstart,db_standalone}.rs` | 359 | **Ersatzlos gelöscht** | Entfallen mit `contextra-db` (Fassaden-Beispiele liegen bei Bedarf in `crates/contextra`). |
| `fuzz/fuzz_targets/rrf_fusion.rs` + `fuzz/{Cargo.toml,README.md}` | 86 | **Gelöscht (optional nach `contextra-rank/fuzz/`)** | Testet `weighted_reciprocal_rank_fusion` (liegt in `contextra-rank`); im Zuge von `F3.1` hier gelöscht bzw. bei Bedarf nach `contextra-rank` verschoben. |

### 2.2 Vollständige Test-Migrationsliste (`crates/contextra-db/tests/`, 45 bestehende Dateien + 1 geplante Datei)

Verifiziert über `ls -1 crates/contextra-db/tests/` und `rg` am HEAD `7c4f50b80`:

1. **Ersatzlos gelöscht (5 bestehende Dateien, `857 LOC`):**
   - `tests/diskann_collection_fallback.rs` (110 LOC — `D-33`: `DiskAnnIndex` in `F1.7` entfernt)
   - `tests/multistep_retrieval_tests.rs` (343 LOC — `D-28`: `MultiStepEngine` entfernt)
   - `tests/multistep_query_rewriter_modalities.rs` (229 LOC — `D-28`: `MultiStepEngine` entfernt; `LlmQueryRewriter`-Tests bestehen bereits in `crates/contextra/tests/llm_query_rewriter.rs`)
   - `tests/pid_pool_production_caller.rs` (139 LOC — `D-28`: `PidController`/`MultiStepEngine` entfernt)
   - `tests/no_blanket_allow_deprecated.rs` (36 LOC — prüft ausschließlich `crates/contextra-db/src/lib.rs`)

2. **Migriert nach `crates/contextra/tests/` & gemäß `R-9` auf maximal 4–8 Test-Binaries konsolidiert (40 bestehende Dateien, `9.500 LOC` + 1 geplante Datei):**
   - **Ziel-Binary-Gruppe A — ACID, Collection-Lifecycle, Crash/2PC & Snapshots (17 Dateien):**
     `atomic_commit.rs`, `backpressure_test.rs`, `collection_contract.rs`, `concurrent_collection_stress.rs`, `cross_domain_chaos_matrix_test.rs`, `cross_signal_isolation_test.rs`, `dimension_validation.rs`, `embedding_dimension_switch.rs`, `fault_injection_2pc.rs`, `full_stack_e2e.rs`, `layer_bounds.rs`, `snapshot_api.rs`, `snapshot_recovery.rs`, `sprint2_acid_tests.rs`, `stabilization_sprint_tests.rs`, `stress.rs`, `transaction_isolation.rs`
   - **Ziel-Binary-Gruppe B — Hybrid-Search, Filter, Fusion & Recall (11 Dateien):**
     `compound_split_recall_impact.rs`, `compound_split_recall_impact_test.rs`, `filter_tests.rs`, `fusion_edge_cases_test.rs`, `graph_hybrid_search.rs`, `integration_temporal_filter.rs`, `proptest_search_invariants.rs` (+ `proptest_search_invariants.proptest-regressions`), `search_result_bound.rs`, `semantic_recall.rs` *(Hinweis: `"diskann"`-Metadaten-Tag in Z. 182 bereinigen)*, `signal_kind_no_new_variant.rs`, `truncation_filter_recall_test.rs`
   - **Ziel-Binary-Gruppe C — Graph, Text, HNSW-Delete/Orphans & Supersedes (9 Dateien):**
     `auto_community_detection_test.rs`, `cascade_invalidation_test.rs`, `graph_entity_delete_test.rs`, `hnsw_delete_and_backfill.rs`, `loom_relate_n_ary.rs`, `split_brain_vector_orphan_test.rs`, `supersedes_cascading_tombstone_test.rs`, `text_integration.rs`, `zettelkasten_links_test.rs`
   - **Ziel-Binary-Gruppe D — Checkpoint-Integration (3 bestehende + 1 geplante Datei):**
     `checkpoint_layer_bounds.rs`, `checkpoint_stress.rs`, `instance_orphan_registry_test.rs`, sowie das in `crates/contextra-checkpoint/PLAN.md` (`WP-10`) vorgesehene `checkpoint_lsm_restore.rs` *(am HEAD `7c4f50b80` noch nicht angelegt; falls in `F1.5` unter `crates/contextra-db/tests/checkpoint_lsm_restore.rs` erstellt, in `F3.1` zwingend mit nach `crates/contextra/tests/` migrieren bzw. dort konsolidieren)*.

---

## §3 Vorbedingungen & Cross-Crate-Abhängigkeiten

1. **Vorgelagerte Phasen (`TASKS.md`):** `F3.1` hängt von **`F3.2` (`ports`/`store`), `F3.5` (`text`), `F3.7` (`graph`), `F3.4` (`vector`/`simd`)** ab. Zusätzlich müssen vorab die `F1.1`/`F1.2`/`F1.7`-Rückbauten (`LicenseGate`, `ErasureConfig`/`profile`, `diskann_collection_fallback` in `Cargo.toml`) abgeschlossen sein.
2. **Engine-Konsolidierung (`crates/contextra-engine` `WP-06`..`WP-14`):** `contextra-engine` stellt den einheitlichen Keyspace `TenantId::DEFAULT = TenantId(1)` (`D-37`), `FilterIndex` (`RoaringBitmap`), `PinGuard`, `Vector ∥ Text`, gewichtetes RRF (`1.0 / 0.65 / 0.35`), 1× Hydration und atomares `relate_*` (`§7.2`) direkt bereit.
3. **Fassaden-Umstellung (`crates/contextra` `WP-02` & `WP-04`):**
   - `crates/contextra/Cargo.toml` ersetzt `contextra-db` durch `contextra-engine`.
   - `crates/contextra/src/{lib,builder,agent_memory,query_rewriter}.rs` stellen alle `contextra_db::`-Imports auf `contextra_engine::`, `contextra_ports::`, `contextra_types::` um; `QueryRewriter` wird in `contextra-ports` oder `crates/contextra/src/query_rewriter.rs` verankert.
   - `crates/contextra/tests/` übernimmt die konsolidierten Tests (inkl. `checkpoint_lsm_restore.rs` aus `contextra-checkpoint` `WP-10`) bei maximal 4–8 Test-Binaries (`R-9`, `autotests = false` falls erforderlich).
4. **Benchmark- & Governance-Umstellung:**
   - `benchmarks/contextra-bench/{Cargo.toml, src/main.rs, src/beir_eval.rs, src/bin/scale_100k.rs}` sowie die Root-Benchmarks `benchmarks/{competitive_bench,migration_benchmarks,relate_bench,rrf_scale_bench,scale_bench}.rs` werden direkt auf `contextra-engine` (bzw. `contextra` / `contextra-rank`) umgestellt.
   - `tests/arch/src/lib.rs`, `tests/unsafe_islands.rs`, `deny.toml`, `capabilities.toml`, Root-`Cargo.toml`, `tools/generate_interface_spec.py` und `tools/contextra_bench_all.py` verlieren alle `contextra-db`-Einträge.

---

## §4 Chirurgische Arbeitspakete (`WP-xx`)

### `WP-DB-01` — Test-Triage, Migration & `R-9`-Konsolidierung nach `crates/contextra/tests/` (`TASKS.md`: `F3.1`)
- **Depends on:** `F3.2`, `F3.5`, `F3.7`, `F3.4` · **Unblocks:** `WP-DB-02`, `WP-DB-03`
- **Scope:**
  - **Create / Modify:** Konsolidierte Test-Binaries in `crates/contextra/tests/` (max. 4–8 Binaries gemäß `R-9`, inkl. 27 `src/lib.rs`-Tests, der 40 erhaltenswerten Dateien aus `crates/contextra-db/tests/` sowie `checkpoint_lsm_restore.rs` aus `contextra-checkpoint` `WP-10`), `crates/contextra/Cargo.toml` (`autotests = false` + `dev-dependencies` wie `contextra-checkpoint`, `contextra-store`, `contextra-testkit`, `proptest` falls benötigt).
  - **Out-of-Scope:** Löschen von `crates/contextra-db/` (erst in `WP-DB-03`).
- **Schritte & Gate:**
  1. Alle 40 Dateien (Gruppen A–D) + `src/lib.rs`-Tests von `contextra_db::` auf `contextra_engine::` / `contextra::` umschreiben und in konsolidierten Modulen unter `crates/contextra/tests/` zusammenführen.
  2. `checkpoint_lsm_restore.rs` (falls in `crates/contextra-db/tests/` durch `contextra-checkpoint` `WP-10` erstellt) verlustfrei in die konsolidierte Checkpoint-Test-Suite von `crates/contextra/tests/` überführen.
  3. Gate: `cargo test -p contextra --all-features --locked`.

### `WP-DB-02` — Konsumenten, Benchmarks & `QueryRewriter` direkt auf `contextra-engine` umhängen (`TASKS.md`: `F3.1` / `D-28`)
- **Depends on:** `WP-DB-01` · **Unblocks:** `WP-DB-03`
- **Scope:**
  - **Modify:**
    - `crates/contextra/Cargo.toml` (`contextra-db` → `contextra-engine`)
    - `crates/contextra/src/{lib,builder,agent_memory,query_rewriter}.rs`, `crates/contextra/tests/llm_query_rewriter.rs`
    - `crates/contextra-ports/` (falls `QueryRewriter` als Port abgelegt wird)
    - `benchmarks/contextra-bench/Cargo.toml` (`contextra-db` → `contextra-engine` + ggf. `contextra`)
    - `benchmarks/contextra-bench/src/{main,beir_eval,bin/scale_100k}.rs`
    - Root-`benchmarks/{competitive_bench,migration_benchmarks,relate_bench,rrf_scale_bench,scale_bench}.rs`
- **Schritte & Gate:**
  1. `QueryRewriter` in `crates/contextra-ports` oder `crates/contextra/src/query_rewriter.rs` definieren.
  2. Alle `contextra_db::`-Imports in `crates/contextra/` und `benchmarks/` auf `contextra_engine::` / `contextra_ports::` / `contextra_types::` umstellen.
  3. Gate: `rg -n "contextra[-_]db" crates/contextra/ benchmarks/` liefert 0 Code-Treffer; `cargo check --workspace --all-targets --locked` grün.

### `WP-DB-03` — Entfernung von `crates/contextra-db/`, Bereinigung `Cargo.toml`, `capabilities.toml` & Gates (`TASKS.md`: `F3.1` / `D-28`)
- **Depends on:** `WP-DB-01`, `WP-DB-02` · **Unblocks:** `F0.2/F0.4`
- **Scope:**
  - **Delete:** `crates/contextra-db/` (komplettes Verzeichnis inkl. `src/{homeostat,pid_latency_controller,multistep,volatile_vault,lib}.rs`, `*.inc`, `tests/`, `examples/`, `fuzz/`)
  - **Modify:** `Cargo.toml` (Root), `capabilities.toml`, `deny.toml`, `Cargo.lock`, `tests/arch/src/lib.rs`, `tests/unsafe_islands.rs`, `tools/generate_interface_spec.py`, `tools/contextra_bench_all.py`
- **Exakte Ausführungsschritte:**
  1. Sicherstellen, dass keine aktiven Importe mehr auf `contextra_db` zeigen:
     ```bash
     rg -n "contextra[-_]db" Cargo.toml capabilities.toml deny.toml crates/ benchmarks/ tests/ tools/ .github/ -g '!crates/contextra-db/**' -g '!*.md'
     ```
  2. Crate entfernen:
     ```bash
     git rm -r crates/contextra-db/
     ```
  3. **Root-`Cargo.toml` bereinigen:** `"crates/contextra-db"` aus `members` (Z. 10) und `default-members` (Z. 40) sowie `contextra-db = { path = "crates/contextra-db" }` aus `[workspace.dependencies]` (Z. 98) entfernen.
  4. **`capabilities.toml` synchron zu `docs/SPEC.md` §3.1 aktualisieren:**
     - Gesamten Abschnitt `[crates.contextra-db]` (Z. 66–77) entfernen.
     - Bei `[crates.contextra]` (Z. 21): `may_depend_on = ['contextra-engine', 'contextra-ports', 'contextra-types']` setzen.
     - Bei `[crates.contextra-bench]` (Z. 270): `"contextra-db"` durch `"contextra", "contextra-engine"` ersetzen (`["contextra", "contextra-engine", "contextra-ports", "contextra-rank", "contextra-store", "contextra-text", "contextra-types", "contextra-vector"]`).
  5. **`deny.toml` & Governance/Tools bereinigen:** `"contextra-db",` aus `deny.toml` (Z. 49) entfernen; `("contextra-db", Ring::Ring3)` und Test-Case in `tests/arch/src/lib.rs` (Z. 39, 241), `"contextra-db"` in `tests/unsafe_islands.rs` (Z. 20), `tools/generate_interface_spec.py` (Z. 64, 85) und `"db"` in `tools/contextra_bench_all.py` (Z. 150) entfernen; `Cargo.lock` aktualisieren.
- **Post-Removal-Gate (`F3.1`):**
  ```bash
  rg -n "contextra[-_]db" Cargo.toml capabilities.toml deny.toml crates/ benchmarks/ tests/ tools/ .github/ -g '!*.md'   # erwartet: 0 Treffer
  ./scripts/verify.sh --workspace --nextest
  ```

---

## §5 Abnahmekriterien (DoD nach Entfernung)

1. `crates/contextra-db/` (inkl. `homeostat.rs`, `pid_latency_controller.rs`, `multistep.rs`, `volatile_vault.rs`) ist rückstandsfrei entfernt (`test ! -d crates/contextra-db`).
2. `contextra` und `contextra-bench` (sowie Root-`benchmarks/*.rs`) hängen direkt an `contextra-engine`; `QueryRewriter` ist sauber außerhalb von `contextra-db` verortet.
3. Alle erhaltenswerten Tests (27 Unit-Tests aus `src/lib.rs`, 40 Dateien aus `crates/contextra-db/tests/` sowie `checkpoint_lsm_restore.rs`) laufen konsolidiert (`<= 4–8` Binaries gemäß `R-9`) grün in `crates/contextra/tests/`.
4. `capabilities.toml`, Root-`Cargo.toml`, `deny.toml` und `tests/arch` sind synchron zu `docs/SPEC.md` §3.1.
5. `./scripts/verify.sh --workspace --nextest` (und `cargo deny check`) schließt mit Exit-Code `0` ab.

---

## Nachtrag Rev. 9 (2026-12-03) — Ist-Abgleich und neue Befunde

> Basis: HEAD 7cf9fa82f + uncommitteter Arbeitsbaum. Messwerte aus `evidence/bench-20261202T011303Z-b792f7f32` stammen vom älteren HEAD `b792f7f32` und sind vor einer Optimierung neu zu messen. Befunde unten sind **aus dem Code gelesen**, nicht per Test belegt; jeder beginnt mit dem roten Test. Bei Widerspruch zu den Abschnitten oben gilt für den Ist-Stand dieser Nachtrag, für Normen `docs/SPEC.md`.

### Messlage

- `stress__db`: `diskann_collection_fallback` nicht kompilierbar (Feature).
- Umfang: ≈864 Zeilen; Crate wird nach `D-28` aufgelöst.
- Clippy 1.89.0 (2026-12-03, `--all-targets -D warnings`): nicht geprüft (hängt am roten `contextra-engine`).
- Tests und Zeilenabdeckung am aktuellen Stand: **offen** (Messlauf bei Redaktionsschluss nicht beendet).

### Neue Befunde

- Stichprobe per Muster-Suche ergab keinen neuen Befund. Das ist kein Fehlerfreiheitsnachweis; es fand kein vollständiges Code-Review statt.

### Testabdeckung

- Vor Auflösung: 45 Testdateien triagieren (`WP-DB-01`).

### Struktur und Altlasten

- Keine Optimierung mehr in diesem Crate.

### Testergebnisse 2026-12-03 (Nachtrag)

- Lauf 2026-12-03 (`cargo llvm-cov nextest --workspace`, HEAD `7cf9fa82f` + Arbeitsbaum): 27 von 169+ Tests rot (`integration`: Multistep-Retrieval, Supersedes-Kaskade, Truncation-Recall, Split-Brain, `drop_collection`; Unit: `test_drop_removes_all_data`, `test_stats_live_data…`). Abdeckung Zeilen 73,8 %.
