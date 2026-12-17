# Contextra Benchmark und Belastungstest

- Commit `be2c546e5` (2026-12-17 13:39:21 +0100), Branch `main`, ungespeicherte Aenderungen: False, Cargo.lock `396b48d247c0`, reproduzierbar: ja
- Start 2026-12-17T12:39:27+00:00, Dauer 9.5 min, Profil `laptop`, Wiederholungen je Bench 3 (adaptiv bis 5 bei CV > 30 %)
- Host: Linux-7.3.3-1-liquorix-amd64-x86_64-with-glibc2.41 | 8 CPUs | 9 GiB RAM
- CPU: AMD Ryzen 5 3500U with Radeon Vega Mobile Gfx
- Toolchain: rustc 1.89.0 (29483883e 2025-08-04)
- Messverzeichnis: `<REPO>/evidence/bench-20261217T123927Z-be2c546e5/tmp`, fsync wirksam: True
- native: False, Overflow-Checks aus: False, tune: False

## Gesamt

- **UNGUELTIG**: 1
- **INFO**: 1
- **PASS**: 5

## Messqualitaet (bench/harness)

- **DEGRADED** (1): `harness_storebench`

**Warnungen zur Messumgebung:**
- Prozess-Prioritaet abgesenkt (nice=10): Messwerte werden DEGRADED markiert
- Cgroup MemoryMax=3072 MiB: grosse Builds/scale-Laeufe koennen OOM abbrechen
- RLIMIT_MEMLOCK hard=8192 KiB: mlock(FailClosed) in sys_bench/Compliance-Profil scheitert wahrscheinlich (limits.conf / `ulimit -Hl unlimited`)

## Rote Schritte, Abbrueche und Luecken

| Schritt | Status | Sek | Detail | Log |
|---|---|---|---|---|
| `harness_storebench` | UNGUELTIG | 566.8 | storebench n=10000 cold=452.193ms p50=3.23ms load_p99.9=6.706ms bei 25.0 Schreibungen/s SIGKILL: 307 bestaetigt, 0 verloren \| 1 Wiederholung(en): nicht entscheidungsfaehig \| UNGUELTIG: Absturznachweis nur 307 Bestaetigungen (< 3500) | `logs/006_harness_storebench.log` |

## Abdeckungsmatrix (schlechtester Status je Crate; `-` = kein Schritt geplant = Evidenzluecke)

| Crate | stress | loom | miri | asan | tsan | fuzz |
|---|---|---|---|---|---|---|
| adapt | - | - | - | - | - | - |
| arch-tests | - | - | - | - | - | - |
| bench | - | - | - | - | - | - |
| checkpoint | - | - | - | - | - | - |
| cli | - | - | - | - | - | - |
| contextra | - | - | - | - | - | - |
| crypto | - | - | - | - | - | - |
| e2e | - | - | - | - | - | - |
| engine | - | - | - | - | - | - |
| graph | - | - | - | - | - | - |
| infer-http | - | - | - | - | - | - |
| ingest | - | - | - | - | - | - |
| mcp | - | - | - | - | - | - |
| ports | - | - | - | - | - | - |
| simd | - | - | - | - | - | - |
| store | - | - | - | - | - | - |
| storebench | - | - | - | - | - | - |
| sys | - | - | - | - | - | - |
| testkit | - | - | - | - | - | - |
| text | - | - | - | - | - | - |
| types | - | - | - | - | - | - |
| vector | - | - | - | - | - | - |

## Harness-Kennzahlen

**`harness_storebench`** (UNGUELTIG)

| Kennzahl | Wert |
|---|---:|
| last_je_cpu_vor | 0.12 |
| swap_mb_vor | 0 |
| build_commits_per_sec | 344.5 |
| cold_start_total_ms | 452.193 |
| search_1t_p50_ms | 3.23 |
| write_docs_per_sec | 388.824 |
| erasure_hits | 0.0 |
| load_overloaded | 0 |
| load_p99_9_ms | 6.706 |
| load_over_30ms | 0 |
| load_write_docs_per_sec | 25.0 |
| crash_acked | 307 |
| crash_lost | 0 |
| crash_partial | 0 |
| crash_open_failures | 0 |
| repeats | 1 |


## Ressourcenverbrauch (Top 12 nach CPU-Zeit)

| Schritt | Wand s | CPU user s | CPU sys s | Spitzen-RSS MiB |
|---|---:|---:|---:|---:|
| `storebench_build` | 0.5 | 0.3 | 0.1 | 80.8 |

## Evidenz-Vollstaendigkeit

| Gruppe | geplant | PASS/INFO | rot (FAIL/TIMEOUT/PARTIAL/UNGUELTIG/ABGEBROCHEN) | Luecke (SKIPPED) |
|---|---|---|---|---|
| setup | 5 | 5 | 0 | 0 |
| harness | 2 | 1 | 1 | 0 |

## Nicht gemessen (aus diesem Lauf nicht ableitbar)

- Hybrid-Retrieval gegen bestes Einzelsignal (P1): kein Korpus mit echten Embeddings
- Hybrid-Recall gegen echte Embeddings (scale-100k nutzt synthetische Zufallsvektoren: Recall@10 der Vektorsuche, Hybrid-Latenz, Reopen)
- Reranking (keine ONNX-Inferenz)

## Alle Schritte

| Gruppe | Schritt | Status | Sek | CPU s | RSS MiB | Detail |
|---|---|---|---|---|---|---|
| setup | `system_deps` | PASS | 0.0 | 0.0 | 0.0 | cc, git, curl, make vorhanden |
| setup | `rust_toolchain` | PASS | 0.1 | 0.0 | 0.0 | cargo 1.89.0 (c24e10642 2025-06-23) \| Pin 1.89.0 |
| setup | `workspace_metadata` | PASS | 0.1 | 0.0 | 0.0 | 22 Workspace-Crates, 1 ausgewaehlt, target=<REPO>/target |
| setup | `cargo_fetch` | PASS | 0.5 | 0.0 | 0.0 | Abhaengigkeiten offline im Cache vorhanden |
| setup | `messumgebung` | INFO | 2.6 | 0.0 | 0.0 | Prozess-Prioritaet abgesenkt (nice=10): Messwerte werden DEGRADED markiert; Cgroup MemoryMax=3072 MiB: grosse Builds/scale-Laeufe koennen OO |
| harness | `storebench_build` | PASS | 0.5 | 0.4 | 80.8 |  |
| harness | `harness_storebench` | UNGUELTIG | 566.8 | 307.5 | 155.9 | storebench n=10000 cold=452.193ms p50=3.23ms load_p99.9=6.706ms bei 25.0 Schreibungen/s SIGKILL: 307 bestaetigt, 0 verloren \| 1 Wiederholung |
