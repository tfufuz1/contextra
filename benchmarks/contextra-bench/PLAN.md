# PLAN.md — `contextra-bench` (Implementierungs-, Benchmark- & Validierungsspezifikation)

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> **Stand:** 2026-12-02 · **Basis-HEAD:** `b792f7f32`
> **Ring / Klasse / Reife:** Tooling / Klasse T / `stable` (`capabilities.toml:262-273`, `Cargo.toml:14`) · **Unsafe-Politik:** Workspace-Lint `unsafe_code = deny` (`Cargo.toml:2`)
> **Normative Rangfolge (`docs/SPEC.md` §2):**
> 1. `docs/SPEC.md` (MSA v3.2 – Final, inkl. Erratum `E-34`: §3.1, §3.2 `D-28`/`D-33`, §4 `R-7`/`R-9`, §7.6, §8.1–§8.3, §9 `F1.1`/`F1.4`/`F3.3`/`F2.5`/`F4.1`)
> 2. `docs/ENTSCHEIDUNGEN.md` (Rev. 6, `D-01`…`D-37`)
> 3. `capabilities.toml` (SOLL nach `F3.3`: `contextra-db` → `contextra-engine` gemäß `docs/SPEC.md` §3.1)
> 4. Verifizierter Codebestand in `benchmarks/contextra-bench/` am `HEAD b792f7f32`
> 5. **Zerlegte Befund- & Stabilisierungsquellen (Rang 5, bei Widerspruch gewinnt `docs/SPEC.md` MSA v3.2):**
>    - `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` (`P-01`, `P-10`, `G-03`, `G-04`, `G-05`, `G-06`, `M-01`–`M-07`)
>    - `docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md` (`B-04`, `B-05`, `G-03`, `G-04`, `G-05`, `P-07`, `WP-P0-2`, `WP-P0-3`, `WP-11/12`, Phase 4)

---

## §1 Verifizierte Baseline, Evidenz & Quellen-Traceability (`HEAD b792f7f32`)

### 1.1 Verifizierter Ist-Stand (`benchmarks/contextra-bench/`)
- **Abhängigkeiten (`Cargo.toml:32-59`):**
  - `[dependencies]` enthält noch `contextra-db` (`:39`, Abbau in `F3.3` / `D-28` zugunsten `contextra-engine` und `contextra`).
  - `[dev-dependencies]` enthält `sled = "0.34"` (`:59`) — zieht transitiv `fxhash 0.2.1` (`RUSTSEC-2025-0057`), `instant 0.1.13` (`RUSTSEC-2024-0384`) und doppeltes `parking_lot 0.11` in den Lockfile (`R-7`, `G-03`).
- **Stub & Timeout (`P-10`):**
  - `src/main.rs:712-720`: `run_scenario_b` gibt unbedingt `Err(ContextraError::CapabilityUnsupported { capability: "onnx-reranker", ... })` zurück.
  - `benches/competitive_kv.rs` läuft bei `1_000_000` Keys in den `10_800 s`-Timeout (`evidence/bench-20261128T032417Z-ff2c2a41c/logs/006_bench__bench__competitive_kv.log`).
- **Statische Fixture & verwaiste Root-Bench-Dateien (`M-06`):**
  - `harness/synthetic/results.json` enthält statische Fixture-Daten (`2026-09-03`, 5 Queries, Szenario B = 0 Queries).
  - Außerhalb von `benchmarks/contextra-bench/Cargo.toml` liegen 5 uneingebundene Dateien unter `benchmarks/*.rs` (`competitive_bench.rs`, `migration_benchmarks.rs`, `relate_bench.rs`, `rrf_scale_bench.rs`, `scale_bench.rs`).
- **Messumgebung & Runner (`M-01`–`M-04`):**
  - `verify-micro` meldete `PASS` trotz `INVALID` (21 873 Swap-Seiten, 103,2 °C Thermik, CV bis 122,5 %).
  - `local_llm_contextra_bench.md` zeigt Hybrid-RRF-Regression (`P-01`: `nomic-embed-text` 81,2 % vs. 87,5 % R@1; `qwen3-embedding` 87,5 % vs. 100,0 % R@1) — Behebung im Kern über `F3.3`, Nachweis hier über reale ≥ 60-Query-Eval-Suite in `F2.5` (`§8.3`).

### 1.2 Quellen- & Befund-Traceability
| Quelle & ID | Befund / Vorgabe für `contextra-bench` | Ziel-WP | `TASKS.md` |
| --- | --- | --- | --- |
| Fehlerinventar `G-03`, `M-07` · `SPEC` §3.2 `D-33`, §4 `R-7` | `sled = "0.34"` aus `[dev-dependencies]` entfernen (beseitigt `fxhash`/`instant`-Advisories & `parking_lot 0.11`) | `WP-B-01` | `F1.1` |
| Fehlerinventar `M-01`–`M-04`, `G-04`, `G-05` · Audit `B-04`, `WP-P0-3` · `SPEC` §8.2 | Koordination mit Runner-Härtung (`bench_micro.py`, `bench_overnight.py`, `bench_verify.py`, `contextra_bench_all.py`), Panic-Schutz (`sys_bench` `StorageFull`) & Bereinigung Root-`benchmarks/*.rs` | `WP-B-02` | `F1.4` |
| Fehlerinventar `M-07` · `SPEC` §3.1, §3.2 `D-28` | `contextra-db` durch `contextra-engine` / `contextra` ablösen; `capabilities.toml:270` synchronisieren | `WP-B-03` | `F3.3` |
| Fehlerinventar `P-01`, `P-10`, `M-06` · Audit `P-07`, `WP-11/12` · `SPEC` §7.6, §8.3 | `run_scenario_b` real verdrahten, `2026-09-03`-Fixture ablösen, ≥ 60-Query-Eval über 100 % Repo-Korpus, `competitive_kv` 1M-Timeout entschärfen | `WP-B-04` | `F2.5` |
| Fehlerinventar `G-06` · Audit `B-05`, Phase 4 · `SPEC` §8.1, §8.3 | Validierter Gesamtnachweis auf sauberem Zielhost (`Swap = 0`, `ext4`/`xfs`, `RLIMIT_MEMLOCK`, ≥ 8 Kerne, < 88 °C, CV < 15 %, alle §8.3-Schwellen + 48 Deep-Checks) | `WP-B-05` | `F4.1` |

---

## §2 Architektur, Invarianten & Cross-Crate-Schnittstellen

1. **Tooling-Grenzen (`docs/SPEC.md` §3.1, `AGENTS.md` Regel 6 & 9):**
   - Ring `Tooling / T`: darf von Produktcrates (ab `F3.3`: `contextra`, `contextra-engine`, `contextra-ports`, `contextra-rank`, `contextra-store`, `contextra-text`, `contextra-types`, `contextra-vector`, `[dev-dependencies]` `contextra-sys`) abhängen, aber kein Produktcrate darf von `contextra-bench` abhängen.
   - **Baseline-Schutz:** `baseline_metrics.json` und `baseline_recall.json` werden niemals still angepasst; jede Änderung erfordert reproduzierbare Läufe (`Swap = 0`, `CV < 15 %`, gültiges Blockgerät via `findmnt -T`, kein `tmpfs`).
2. **Abnahmeschwellen (`docs/SPEC.md` §10.2):**
   - Store vs. `redb`: `sequential_write ≤ 1,5×`, `mixed_workload ≤ 2,0×`, `random_read ≤ 1,0×`, `range_scan ≤ 1,5×`.
   - SIMD / Vector: `vector_trusted ≤ 1,2× simd_auto`, `compute_distance` (untrusted) ≤ `1,2× simd_auto`.
   - Text: `10k` vs. `1k` Insert ≤ `12×`, `0` LSM-Scans in `wand.rs`, RAM ≤ `max_bytes`.
   - Graph: `5k/15k` vs. `1k/3k` ≤ `6×`, `scale_100k` ≤ `4 GiB` RSS, `0` Graph-Kopien im Snapshot-PPR.
   - LLM-RAG: ≥ 60 Queries über 100 % Repo-Korpus; Hybrid-RRF (`1.0 / 0.65 / 0.35`) schlägt besten Einzel-Retriever bei `R@5` und `MRR`; p50-Query `< 10 ms` (exkl. Inferenz).
3. **Disjunkter Datei-Scope:** `benchmarks/contextra-bench/` besitzt ausschließlich seine eigenen Manifest-, Source-, Bench- und Fixture-Dateien (`Cargo.toml`, `src/**`, `benches/**`, `harness/**`) sowie die Entscheidung über die uneingebundenen `benchmarks/*.rs`. Runner-Skripte unter `tools/` gehören koordinierend zu `F1.4` / `F4.1`.

---

## §3 Arbeitspakete (`WP-B-01` … `WP-B-05`)

### `WP-B-01` — Supply-Chain-Rückbau `sled` (`TASKS.md`: `F1.1`)
- **Scope:** `benchmarks/contextra-bench/Cargo.toml:59`, `benches/competitive_kv.rs` (falls `sled`-Zweig vorhanden).
- **Maßnahmen:** `sled = "0.34"` aus `[dev-dependencies]` entfernen und zugehörige `sled`-Vergleichspfade entfernen/auf `redb`-Vergleich fokussieren (`D-33`, `R-7`).
- **Gate:** `cargo check -p contextra-bench --all-targets --locked` und `cargo deny check` (ohne `fxhash`/`instant`-Advisories durch `sled`).

### `WP-B-02` — Runner-Abstimmung, `sys_bench`-Panic-Schutz & Root-Files-Bereinigung (`TASKS.md`: `F1.4`)
- **Scope:** `benchmarks/*.rs` (5 nicht eingebundene Root-Dateien), `benches/`, Abstimmung mit `tools/{bench_micro.py, bench_overnight.py, bench_verify.py, contextra_bench_all.py}`.
- **Maßnahmen:**
  1. Ungenutzte Root-Quelldateien (`benchmarks/{competitive_bench,migration_benchmarks,relate_bench,rrf_scale_bench,scale_bench}.rs`) entweder sauber in `Cargo.toml` einbinden oder per dokumentiertem PR entfernen (`AGENTS.md` Befund).
  2. In Benchmarks harte Panics (wie `StorageFull` in `sys_bench.rs:67`) durch saubere Fehlerbehandlung ersetzen; gültiges Setup außerhalb `iter()` halten (`M-05`).
  3. Gegen gehärtete Runner (`bench_micro.py` `INVALID → FAIL`, `bench_verify.py --offline`, `contextra_bench_all.py` Build/Run-Trennung + `CARGO_BUILD_JOBS`) verifizieren.
- **Gate:** `cargo clippy -p contextra-bench --all-targets -- -D warnings`, `cargo test -p contextra-bench --locked`.

### `WP-B-03` — Ablösung `contextra-db` → `contextra-engine` / `contextra` (`TASKS.md`: `F3.3`)
- **Scope:** `benchmarks/contextra-bench/Cargo.toml:39`, `src/**`, `capabilities.toml:270`.
- **Maßnahmen:** `contextra-db` entfernen (`D-28`), Importe direkt auf `contextra-engine` / `contextra` umstellen; `capabilities.toml` synchronisieren.
- **Gate:** `cargo test -p contextra-bench --locked` + `cargo test -p contextra-arch-tests --locked`.

### `WP-B-04` — Reales Szenario B, Ablösung `2026-09-03`-Fixture & ≥ 60-Query-Eval (`TASKS.md`: `F2.5`)
- **Scope:** `benchmarks/contextra-bench/src/main.rs:712-720`, `harness/synthetic/results.json`, `benches/competitive_kv.rs`.
- **Maßnahmen:**
  1. `run_scenario_b` (`src/main.rs:712-720`) real an Cross-Encoder / Reranking-Pfad (`contextra-infer-onnx` / `contextra-infer-ollama`) anbinden (kein `CapabilityUnsupported`-Stub).
  2. Statische Fixture `harness/synthetic/results.json` (`2026-09-03`, 5 Queries) durch reproduzierbare ≥ 60-Query-Eval-Suite über 100 % des Repo-Korpus ablösen (`P-01` Nachweis: gewichtetes RRF `1.0/0.65/0.35` ≥ bester Einzel-Retriever, p50 `< 10 ms`).
  3. `competitive_kv` 1M-Profil so strukturieren (Sample-Size / Iteration-Budget), dass der Benchmark reproduzierbar unterhalb des Timeout-Limits (`10 800 s`) abschließt (`P-10`).
- **Gate:** `cargo run -p contextra-bench --locked` (Szenario A + B grün, ≥ 60 Queries, `R@5` & `MRR` ≥ bestes Einzelsignal).

### `WP-B-05` — Validierter Gesamtnachweis auf sauberem Zielhost (`TASKS.md`: `F4.1`)
- **Scope:** Gesamter Benchmark- & Harness-Lauf auf dediziertem Zielhost (`ext4`/`xfs`, `Swap = 0`, `RLIMIT_MEMLOCK` erhöht, ≥ 8 Kerne, Thermik `< 88 °C`, `CV < 15 %`).
- **Maßnahmen:** Vollständige Ausführung von `contextra_bench_all.py` inkl. `redb_comparative_bench`, `distance_bench`, `contention_bench` (`≥ 8` Kerne), `scale-100k`, `text_bench` sowie Nightly Deep-Checks (Loom, Miri, ASan, TSan, Fuzz).
- **Gate:** `0 FAIL`, `0 ABGEBROCHEN`, `0 INVALID`; alle Schwellen aus `docs/SPEC.md` §10.2 protokolliert erfüllt.

### `WP-B-06` — Messvalidität & `E-43`-Zielwerte im Runner (`D-38`, Erratum `E-43`) (`TASKS.md`: `F0.5` → `F4.1`)
- **Regeln (verbindlich für alle Criterion-Benches im Workspace):** (1) Gemessen wird nur die benannte Operation — Setup/Teardown per `iter_batched`; (2) Zustand bleibt über Iterationen konstant (keine wachsenden Namen/Indizes); (3) `throughput` gesetzt, wo Elemente/Bytes verarbeitet werden; (4) Recall-/Qualitätsgates nur auf repräsentativen Daten (geclustert + normiert bzw. Repo-Korpus); (5) ≥ 3 Läufe, CV < 15 %, sonst `INVALID`.
- **Runner (`tools/contextra_bench_all.py`):** `SETUP_DOMINIERT`, Einzelläufe und `INVALID` ⇒ Status **FAIL** (nicht `PASS`/`PARTIAL`); neue Tabelle „`E-43`-Zielwerte“ mit Ist/Soll je Gate aus `docs/ENTSCHEIDUNGEN.md` `D-39`…`D-45`; Referenzhost **R1** (CPU, Kernel, Dateisystem, `fsync`-Wirksamkeit) im Kopf von `summary.md`; absolute Gates nur auf R1, Verhältnisgates überall.
- **Pflicht-Benches (existieren heute nicht):** `engine/hybrid_query_bench`, `mvcc` `ssi_validation_by_history_len`, `store` `bloom_probe` + `lsm_open_existing`/`lsm_create_new`, `vector` `hnsw_search_concurrent` + geclusterte Recall-Datensätze, `text` `bm25_query_*`, `mcp_search_roundtrip`; `types_bench` real (`types` `P-11`).
- **`competitive_kv`:** 1M-Write und 100k-Read als eigene Bench-Gruppen mit `sample_size(10)` und `measurement_time` so, dass ≥ 3 Läufe < 1800 s passen (heute `PARTIAL`).
- **Gate:** Re-Parse von `bench-20261202…` markiert die heute als `PASS` geführten `SETUP_DOMINIERT`-/Einzellauf-Messungen als `FAIL`; `python3 -m pytest tools/tests -q` grün.

---

## Nachtrag Rev. 9 (2026-12-03) — Ist-Abgleich und neue Befunde

> Basis: HEAD 7cf9fa82f + uncommitteter Arbeitsbaum. Messwerte aus `evidence/bench-20261202T011303Z-b792f7f32` stammen vom älteren HEAD `b792f7f32` und sind vor einer Optimierung neu zu messen. Befunde unten sind **aus dem Code gelesen**, nicht per Test belegt; jeder beginnt mit dem roten Test. Bei Widerspruch zu den Abschnitten oben gilt für den Ist-Stand dieser Nachtrag, für Normen `docs/SPEC.md`.

### Messlage

- Lauf evidence/bench-20261202T011303Z-b792f7f32: 101 PASS, 31 FAIL, 1 TIMEOUT, 2 PARTIAL, 8 SKIPPED, nicht reproduzierbar (dirty).
- `harness_build` FAIL (E0308) → alle Harness-Schritte SKIPPED, damit **keine** Recall-/Skalenmessung.
- `bench__types__types_bench` ohne Criterion-Daten; `competitive_kv` nur Einzelläufe; `LSM_Concurrent_Commits` SETUP_DOMINIERT.
- Messhygiene: von den Bench-Schritten sind fast alle `DEGRADED` oder `INVALID` (CPU bis 104 °C, Swap).
- Umfang: ≈2 776 Zeilen; `main.rs` 977 Zeilen.
- Clippy 1.89.0 (2026-12-03, `--all-targets -D warnings`): nicht geprüft (hängt am roten `contextra-engine`).
- Tests und Zeilenabdeckung am aktuellen Stand: **offen** (Messlauf bei Redaktionsschluss nicht beendet).

### Neue Befunde und Pakete

#### `N9-BENCH-1` (P0) Thermische Ausreißer entwerten Messungen, Streumaß ist nicht robust

- **Ort:** `tools/contextra_bench_all.py:2291-2296,154` (`NOISY_CV = 30`)
- **Defekt:** Von 1032 Einzelläufen (248 Benchmarks) liegen 35 über dem 3-Fachen des Medians (Median-Faktor 7,4), 31 Benchmarks betroffen. 30 der 32 Benchmarks mit CV > 30 % hätten MAD/Median < 5 %. Ursache Drosselung ist eine Hypothese (Temperaturen > 100 °C), je Lauf wird keine Taktfrequenz erfasst.
- **Korrektur:** Je Lauf effektive Frequenz und Temperatur protokollieren (`bench_lib/hardware.py`); Läufe mit Drosselung verwerfen und wiederholen (begrenzt, Zahl der verworfenen Läufe ausweisen); Belastbarkeit über MAD/Median; CV nur informativ. Ausreißer nie still entfernen.
- **Roter Test zuerst:** Pytest mit den Rohwerten von `isotonic_lookup` (3,69/3,65/3,72/3,76/28,08 ns): Ergebnis `belastbar`, `verworfen=1` sichtbar.
- **Gate:** `python3 -m pytest tools/tests -q`

### Messwerkzeuge

- `INVALID`/`DEGRADED` dürfen kein Gate bestehen; Release-Abnahme nur auf R1 (`F4.1`).
- Zeilenabdeckung als Pflichtschritt: `cargo +nightly llvm-cov nextest --workspace` plus `report --json`; je Crate Untergrenze als Ratchet.
- Stress-Parser fail-closed (`0 Tests` ⇒ `PARSE_ERROR`), bereits `WP-B-02`.
- `types_bench` liefert keine Daten: Target reparieren oder aus dem Inventar entfernen (`F3.1`).

### Testergebnisse 2026-12-03 (Nachtrag)

- Lauf 2026-12-03: ohne Befund. Abdeckung Zeilen 84,1 %.
