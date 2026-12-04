# TASKS.md — benchmarks/contextra-bench (+ Runner `tools/`)

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> **Stand:** 2026-12-02 · **Basis-HEAD:** `ffd75a6b0` · **Evidenz:** `evidence/bench-20261202T011303Z-b792f7f32/` · Quelle: `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` · Normen: `docs/SPEC.md` §3/§8/§9 · **Detail-Spezifikation:** [`PLAN.md`](PLAN.md) §3 · Leseweg: `AGENTS.md` → `TASKS.md` → `PLAN.md`.
>
> **Pflegeregeln:** ein Paket je Zyklus · nach grünem Gate Paket entfernen + `PROGRESS.log` · Rot-vor-Grün · neue Befunde zuerst hier eintragen. **Baselines (`baseline_*.json`) nur mit reproduzierbarem Messbeleg ändern (Regel 6).**

---

## §1 Verifizierter Ist-Stand
| Befund | Status | Beleg |
| --- | --- | --- |
| `B-02` `harness_build` `E0308` | **ERLEDIGT:** `cargo check --workspace --all-targets` grün am HEAD (`ann_benchmarks.rs:160` kompiliert); 6 Harness-Messungen jetzt erstmals lauffähig — **neu messen** | Compile-Check 2026-12-02 |
| `sled` dev-dep (`WP-B-01`) | **ERLEDIGT** (`rg sled benchmarks/contextra-bench/Cargo.toml` = 0) | – |
| `P-11` `run_scenario_b` | **OFFEN:** gibt unbedingt `CapabilityUnsupported{"onnx-reranker"}` zurück | `src/main.rs:712-720` |
| `P-11` `competitive_kv` | **PARTIAL** nach 1 800,2 s (1M seq write 11,72 s vs. `redb` 7,77 s = 1,51×; 100k rand read 178,3 ms vs. 119,1 ms = 1,50×) | `benches/competitive_kv.rs` |
| `M-01` Runner-Parser | **URSACHE VERIFIZIERT:** `parse_failures` kennt nur das cargo-test-Format (`RESULT = ^test result: \w+\. (\d+) passed; …`, `contextra_bench_all.py:827`); der Standardlauf nutzt `cargo nextest` (`:1395`, Ausgabe `Summary [..] N tests run: X passed, Y failed, Z skipped` / `FAIL [..]`/`TIMEOUT`) ⇒ Tabelle zeigt für alle 20 Crates `0 Tests, 0 rot` | `tools/contextra_bench_all.py:827,1341-1395` |
| `M-03` `bench_micro.py` | **URSACHE VERIFIZIERT:** `status = "PASS" if (step_rows or not crit) else "FAIL"` ignoriert `quality == "INVALID"` | `tools/bench_micro.py:556` |
| `M-04` Runner | `bench_overnight.py` verweist auf nicht existente Unterberichte; `bench_verify.py` scheitert an Read-Only-`advisory-dbs/db.lock` | `target/evidence/verify-overnight/REPORT.md` |
| `M-05` Messumgebung | 45/248 Benches `NICHT BELASTBAR` (CV > 10 %; > 120 % bei `vector_public_euclidean` 125,6 %, `rrf_fuse/8lists_1000docs` 131,8 %, `HNSW_Delete_Search/30pct` 129,4 %); Swap 1 238 MiB, `RLIMIT_MEMLOCK` hard 8 192 KiB, dirty Worktree | `bench_results.csv`, `bench_doctor.py:79` |
| `M-06` Altlasten | `harness/synthetic/results.json` statisch (`2026-09-03`, 5 Queries, Szenario B = 0); `differential/redb_operation_sequence.rs` `dead_code` | – |
| Clippy | 22 Fehler (`HashMap`/`HashSet` 6×, `indexing`, Casts) | `clippy_by_crate.csv` |

## §2 Offene Arbeitspakete

- [ ] **`WP-B-02a` (`F1.4`, `M-01`) — Runner-Parser (höchste Priorität: ohne ihn ist jede Stress-Aussage unsichtbar)**
  - **Scope:** `tools/contextra_bench_all.py`, `tools/tests/test_bench_runner.py`
  - **Spezifikation:** (1) `parse_failures`/`parse_tests` um nextest-Formate erweitern: `Summary [ x.xxxs] N tests run: P passed (Q slow), F failed, S skipped`, Zeilen `FAIL [ t] crate::bin test_name`, `TIMEOUT [ t] …`, `SIGKILL`/`SIGABRT`-Hinweise; Mapping auf `{tests, red, flaky, hang}`; (2) **Fail-closed:** Ist `rc != 0` und Parser findet 0 Tests ⇒ Status `PARSE_ERROR` (nie `0 rot`); (3) OOM-/`rc=-9`-Erkennung ⇒ `KILLED`; Log-Größe: Ausgabe mit `head/tail` kappen (verhindert den 17,69-Mio.-Zeilen-Dump aus `D-01`) — Hard-Cap (z. B. 50 MiB/Schritt) und `ulimit -v`/cgroup-RSS-Limit je Stress-Schritt; (4) **Unit-Tests** mit echten Fixture-Logs (`evidence/bench-20261202T011303Z-b792f7f32/logs/{044,047,049,050,054,056,060}_stress__*.log` als gekürzte Fixtures): erwartet `store` 19 FAIL + 6 TIMEOUT, `db` 14 + 1, `graph` 3 + 1, `mcp` 4, `engine` 1, `contextra` 1, `testkit` 1.
  - **Gate:** `python3 -m pytest tools/tests -q` grün; Re-Parse des Evidenzlaufs liefert obige Zahlen.

- [ ] **`WP-B-02b` (`F1.4`, `M-03`/`M-04`) — Runner-Ehrlichkeit**
  - **Spezifikation:** `bench_micro.py:556`: `quality == "INVALID"` (Swap-Pages > 0, Thermik ≥ 88 °C, CV > 30 %) ⇒ Status `FAIL` (bzw. `INVALID`), nie `PASS`; `bench_overnight.py`: `REPORT.md` listet nur real existierende Teilberichte, Abbruch (Preflight) ⇒ Exit ≠ 0 und Hinweis; `bench_verify.py`: `--offline` + beschreibbares `CARGO_HOME`-Overlay/Kopie der `advisory-dbs` (kein Schreiben in Read-Only-HOME). Unit-Tests je Fall.
  - **Gate:** `tools/tests` grün.

- [ ] **`WP-B-03` (`F3.3`/`F2.5`) — `contextra-db`-Ablösung & Harness neu messen** · **Spezifikation:** Konsumenten auf `contextra-engine`/`contextra`; `capabilities.toml`-Eintrag synchron; **6 Harness-Läufe** (`harness_cli_probe`, `harness_synthetisch`, `harness_ann_synthetisch`, `harness_scale__{2000,10000,25000}`) einmal vollständig ausführen und Evidenz ablegen (bisher `SKIPPED`). `harness_scale__100000` (früher `SIGKILL`, `rc=-9`) mit RSS-Limit ≤ 4 GiB fahren; Ergebnis dokumentieren. **Gate:** alle 6 Harnesses PASS.

- [ ] **`WP-B-04` (`F2.5`) — Szenario B & Fixture** · **Depends on:** `infer-onnx` `WP-01` · **Spezifikation:** `run_scenario_b` real verdrahten (Cross-Encoder-Rerank über `Reranker`-Port); bei fehlendem ONNX-Runtime `Err(CapabilityUnsupported)` **mit** `SKIPPED`-Status (nie stilles Grün); `harness/synthetic/results.json` durch generierte Läufe ersetzen (Datei nicht mehr eingecheckt, Pfad in `.gitignore`); ≥ 60-Query-Eval über 100 %-Repo-Korpus (Hybrid ≥ bester Einzel-Retriever bei R@1/R@5/MRR, p50 < 10 ms; Gewichte `1.0/0.65/0.35`). **Gate:** Eval-Bericht in `evidence/`.

- [ ] **`WP-B-06` (`F3.2`/`M-02`/`P-11`) — Bench-Validität**
  - **Spezifikation:** `competitive_kv`: Iterationen/Messzeit so konfigurieren, dass mind. 3 Samples innerhalb ≤ 600 s je Gruppe laufen (`sample_size`, `measurement_time`, kleinere `N` + Skalierungsachse statt 1M-Einzellauf); `LSM_Concurrent_Commits` & `wal_bench` Setup außerhalb der Messung (siehe `store` `WP-B1`); `types_bench` echte Messungen (siehe `types` `P-11`); Benches mit CV > 15 % werden als `NICHT BELASTBAR` markiert und blockieren Baseline-Updates.
  - **Gate:** `cargo bench --no-run --workspace`; 3 Läufe CV < 15 % auf validiertem Host.

- [ ] **`WP-B-05` (`F4.1`) — Validierter Gesamtnachweis** · **Depends on:** alle anderen Crates · **Spezifikation:** sauberer Git-Worktree, `ext4`/`xfs`, **Swap = 0**, `ulimit -l` ≥ 64 MiB (`RLIMIT_MEMLOCK` gesetzt), ≥ 8 dedizierte Kerne, Thermik < 88 °C, CV < 15 %; vollständige Deep-Checks (Loom, Miri `sb`+`tb`, ASan, TSan, 19/19 Fuzz-Targets). **Abnahme:** 0 FAIL, 0 TIMEOUT, 0 PARTIAL, 0 SKIPPED, 0 INVALID; Schwellen `docs/SPEC.md` §10.2.

- [ ] **`WP-B-06` (`D-38`, `E-43`) — Messvalidität & `E-43`-Zielwert-Tabelle im Runner**
  - **Befund:** `SETUP_DOMINIERT` (`LSM_Concurrent_Commits`), wachsender Zustand (`checkpoint_bench`), Einzelläufe (`competitive_kv`, `binary_edge_regression`), kein P1-Latenz-Bench, Recall nur auf Zufallsdaten.
  - **Spezifikation:** [`PLAN.md`](PLAN.md) `WP-B-06`.
  - **Gate:** Runner wertet diese Fälle als FAIL; Pflicht-Benches vorhanden; `pytest tools/tests` grün.

## §3 Handoffs
- **Liefert an:** alle Crates (ehrliche Statusauswertung `WP-B-02a`). **Wartet auf:** `store`, `graph`, `text`, `vector`, `engine`, `mcp`, `infer-*`.

## Nachtrag 2026-12-03: neue Befunde (Details: `PLAN.md`, Nachtrag Rev. 9)
- [ ] **`N9-BENCH-1`** (P0) Thermische Ausreißer entwerten Messungen, Streumaß ist nicht robust
