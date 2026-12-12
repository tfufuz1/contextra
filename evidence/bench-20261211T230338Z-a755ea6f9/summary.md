# Contextra Benchmark und Belastungstest

- Commit `a755ea6f9` (2026-12-12 00:03:37 +0100), Branch `main`, ungespeicherte Aenderungen: True, Cargo.lock `0bf8a06cde83`, reproduzierbar: NEIN
- Start 2026-12-11T23:03:38+00:00, Dauer 0.8 min, Profil `smoke`, Wiederholungen je Bench 1 (adaptiv bis 5 bei CV > 30 %)
- Host: Linux-7.3.3-1-liquorix-amd64-x86_64-with-glibc2.41 | 8 CPUs | 9 GiB RAM
- CPU: AMD Ryzen 5 3500U with Radeon Vega Mobile Gfx
- Toolchain: rustc 1.89.0 (29483883e 2025-08-04)
- Messverzeichnis: `<REPO>/evidence/bench-20261211T230338Z-a755ea6f9/tmp`, fsync wirksam: True
- native: False, Overflow-Checks aus: False, tune: False

## Gesamt

- **INFO**: 1
- **PASS**: 10

**Profil smoke: Funktionstest der Pipeline, keine Messaussage.**

## Messqualitaet (bench/harness)

- **DEGRADED** (4): `harness_build`, `harness_cli_probe`, `harness_synthetisch`, `harness_bm25_de_mini`
- **INVALID** (2): `harness_ann_synthetisch`, `harness_scale__2000`

**Warnungen zur Messumgebung:**
- Last 0.51 je CPU (Grenze 0.25; Messungen werden ggf. DEGRADED markiert)
- Swap belegt (14954 MiB), aber ruhend (0 Seiten I/O -> kein Messabbruch)
- RLIMIT_MEMLOCK hard=8192 KiB: mlock(FailClosed) in sys_bench/Compliance-Profil scheitert wahrscheinlich (limits.conf / `ulimit -Hl unlimited`)
- Arbeitsbaum dirty: Lauf nicht exakt reproduzierbar (worktree.patch liegt bei)

## Rote Schritte, Abbrueche und Luecken

Keine.

## Abdeckungsmatrix (schlechtester Status je Crate; `-` = kein Schritt geplant = Evidenzluecke)

| Crate | stress | loom | miri | asan | tsan | fuzz |
|---|---|---|---|---|---|---|
| arch-tests | - | - | - | - | - | - |
| bench | - | - | - | - | - | - |
| checkpoint | - | - | - | - | - | - |
| cli | - | - | - | - | - | - |
| contextra | - | - | - | - | - | - |
| crypto | - | - | - | - | - | - |
| db | - | - | - | - | - | - |
| e2e | - | - | - | - | - | - |
| engine | - | - | - | - | - | - |
| graph | - | - | - | - | - | - |
| infer-http | - | - | - | - | - | - |
| ingest | - | - | - | - | - | - |
| mcp | - | - | - | - | - | - |
| mvcc | - | - | - | - | - | - |
| ports | - | - | - | - | - | - |
| simd | - | - | - | - | - | - |
| store | - | - | - | - | - | - |
| sys | - | - | - | - | - | - |
| testkit | - | - | - | - | - | - |
| text | - | - | - | - | - | - |
| types | - | - | - | - | - | - |
| vector | - | - | - | - | - | - |

## Harness-Kennzahlen

**`harness_synthetisch`** (PASS)

| Kennzahl | Wert |
|---|---:|
| corpus_size_docs | 50 |
| total_test_queries | 410 |
| scenario_a_context_prefix.baseline_metrics.total_queries | 205 |
| scenario_a_context_prefix.baseline_metrics.recall_at_1 | 0.9951219512195122 |
| scenario_a_context_prefix.baseline_metrics.recall_at_3 | 0.9951219512195122 |
| scenario_a_context_prefix.baseline_metrics.recall_at_5 | 0.9951219512195122 |
| scenario_a_context_prefix.baseline_metrics.mrr | 0.9951219512195122 |
| scenario_a_context_prefix.baseline_metrics.error_rate_at_1 | 0.004878048780487809 |
| scenario_a_context_prefix.baseline_metrics.error_rate_at_5 | 0.004878048780487809 |
| scenario_a_context_prefix.feature_metrics.total_queries | 205 |
| scenario_a_context_prefix.feature_metrics.recall_at_1 | 0.9951219512195122 |
| scenario_a_context_prefix.feature_metrics.recall_at_3 | 0.9951219512195122 |
| scenario_a_context_prefix.feature_metrics.recall_at_5 | 0.9951219512195122 |
| scenario_a_context_prefix.feature_metrics.mrr | 0.9951219512195122 |
| scenario_a_context_prefix.feature_metrics.error_rate_at_1 | 0.004878048780487809 |
| scenario_a_context_prefix.feature_metrics.error_rate_at_5 | 0.004878048780487809 |
| scenario_a_context_prefix.recall_at_1_delta_pct | 0.0 |
| scenario_a_context_prefix.recall_at_5_delta_pct | 0.0 |
| scenario_a_context_prefix.error_rate_reduction_pct | 0.0 |
| scenario_b_reranking.recall_at_1_delta_pct | 0.0 |
| scenario_b_reranking.recall_at_5_delta_pct | 0.0 |
| scenario_b_reranking.error_rate_reduction_pct | 0.0 |

**`harness_bm25_de_mini`** (PASS)

| Kennzahl | Wert |
|---|---:|
| num_docs | 200 |
| num_queries | 50 |
| ndcg_at_10 | 1.0 |
| recall_at_10 | 1.0 |
| map_at_100 | 1.0 |
| latency_p50_ms | 0.417 |
| latency_p99_ms | 1.335 |

**`harness_ann_synthetisch`** (PASS)

| Kennzahl | Wert |
|---|---:|
| max_recall_at_10 | 0.9515 |
| qps_at_recall_0_90 | 451.0 |
| qps_at_recall_0_95 | 451.0 |
| recall_at_10_ef_10 | 0.1995 |
| qps_ef_10 | 8690.9 |
| recall_at_10_ef_50 | 0.5395 |
| qps_ef_50 | 2448.4 |
| recall_at_10_ef_100 | 0.721 |
| qps_ef_100 | 1380.6 |
| recall_at_10_ef_200 | 0.8745 |
| qps_ef_200 | 797.1 |
| recall_at_10_ef_400 | 0.9515 |
| qps_ef_400 | 451.0 |
| p50_latency_ms | 0.7 |
| p99_latency_ms | 2.685 |

**`harness_scale__2000`** (PASS)

| Kennzahl | Wert |
|---|---:|
| docs_reached | 2000 |
| insert_rate_last | 156.67921030919197 |
| search_p50_ns_last | 575409 |
| search_p99_ns_last | 940263 |
| rss_mb_last | 11.3 |


## Retrieval-Validierung (Wilson 95 %)

| Schritt | Szenario | n | Metrik | Wert | 95 %-Intervall | Notiz |
|---|---|---|---|---|---|---|
| harness_synthetisch | scenario_a_context_prefix.baseline_metrics | 205 | recall_at_1 | 0.9951 | 0.9729..0.9991 |  |
| harness_synthetisch | scenario_a_context_prefix.baseline_metrics | 205 | recall_at_3 | 0.9951 | 0.9729..0.9991 |  |
| harness_synthetisch | scenario_a_context_prefix.baseline_metrics | 205 | recall_at_5 | 0.9951 | 0.9729..0.9991 |  |
| harness_synthetisch | scenario_a_context_prefix.baseline_metrics | 205 | mrr | 0.9951 | 0.9729..0.9991 |  |
| harness_synthetisch | scenario_a_context_prefix.feature_metrics | 205 | recall_at_1 | 0.9951 | 0.9729..0.9991 |  |
| harness_synthetisch | scenario_a_context_prefix.feature_metrics | 205 | recall_at_3 | 0.9951 | 0.9729..0.9991 |  |
| harness_synthetisch | scenario_a_context_prefix.feature_metrics | 205 | recall_at_5 | 0.9951 | 0.9729..0.9991 |  |
| harness_synthetisch | scenario_a_context_prefix.feature_metrics | 205 | mrr | 0.9951 | 0.9729..0.9991 |  |
| harness_synthetisch | scenario_b_reranking.baseline_metrics | 0 | - | - | - | SZENARIO NIE AUSGEFUEHRT (kein Messwert, nicht 0 %) |
| harness_synthetisch | scenario_b_reranking.feature_metrics | 0 | - | - | - | SZENARIO NIE AUSGEFUEHRT (kein Messwert, nicht 0 %) |

## Skalierung (scale-100k)

| Schritt | Dokumente | Einfuegen Docs/s | p50 | p95 | p99 | RSS MiB |
|---|---:|---:|---:|---:|---:|---:|
| harness_scale__2000 | 1000 | 132.0 | 310 us | 429 us | 504 us | 8.5 |
| harness_scale__2000 | 2000 | 156.7 | 575 us | 859 us | 940 us | 11.3 |

## Ressourcenverbrauch (Top 12 nach CPU-Zeit)

| Schritt | Wand s | CPU user s | CPU sys s | Spitzen-RSS MiB |
|---|---:|---:|---:|---:|
| `harness_ann_synthetisch` | 29.8 | 29.4 | 0.1 | 42.5 |
| `harness_scale__2000` | 14.3 | 0.4 | 0.2 | 32.2 |
| `harness_build` | 0.4 | 0.2 | 0.1 | 67.5 |
| `harness_synthetisch` | 0.9 | 0.1 | 0.1 | 31.4 |

## Evidenz-Vollstaendigkeit

| Gruppe | geplant | PASS/INFO | rot (FAIL/TIMEOUT/PARTIAL/UNGUELTIG/ABGEBROCHEN) | Luecke (SKIPPED) |
|---|---|---|---|---|
| setup | 5 | 5 | 0 | 0 |
| harness | 6 | 6 | 0 | 0 |

## Nicht gemessen (aus diesem Lauf nicht ableitbar)

- Hybrid-Retrieval gegen bestes Einzelsignal (P1): kein Korpus mit echten Embeddings
- Recall in der Skalierungsleiter (scale-100k misst nur Vektorsuche: Latenz, Einfuegerate, RSS)
- Reranking (keine ONNX-Inferenz)

## Alle Schritte

| Gruppe | Schritt | Status | Sek | CPU s | RSS MiB | Detail |
|---|---|---|---|---|---|---|
| setup | `system_deps` | PASS | 0.0 | 0.0 | 0.0 | cc, git, curl, make vorhanden |
| setup | `rust_toolchain` | PASS | 0.1 | 0.0 | 0.0 | cargo 1.89.0 (c24e10642 2025-06-23) \| Pin 1.89.0 |
| setup | `workspace_metadata` | PASS | 0.1 | 0.0 | 0.0 | 20 Workspace-Crates, 1 ausgewaehlt, target=<REPO>/target |
| setup | `cargo_fetch` | PASS | 0.1 | 0.0 | 0.0 | Abhaengigkeiten offline im Cache vorhanden |
| setup | `messumgebung` | INFO | 1.9 | 0.0 | 0.0 | Last 0.51 je CPU (Grenze 0.25; Messungen werden ggf. DEGRADED markiert); Swap belegt (14954 MiB), aber ruhend (0 Seiten I/O -> kein Messabbr |
| harness | `harness_build` | PASS | 0.4 | 0.3 | 67.5 |  |
| harness | `harness_cli_probe` | PASS | 0.0 | 0.0 | 0.0 | CLI-Flags laut --help vorhanden |
| harness | `harness_synthetisch` | PASS | 0.9 | 0.2 | 31.4 | DIAGNOSE, keine Qualitaetsaussage (Abfragen aus Zieldokumenten abgeleitet); 2 Ergebnisdateien |
| harness | `harness_bm25_de_mini` | PASS | 1.1 | 0.0 | 31.3 | GESAETTIGT (Korpus trennt nicht, keine Qualitaetsaussage): nur BM25 (keine Embeddings), synthetischer Korpus: NDCG@10=1.000 Recall@10=1.000  |
| harness | `harness_ann_synthetisch` | PASS | 29.8 | 29.5 | 42.5 | max_recall_at_10=0.9515 qps_at_recall_0_90=451.0 qps_at_recall_0_95=451.0 recall_at_10_ef_10=0.1995 qps_ef_10=8690.9 recall_at_10_ef_50=0.53 |
| harness | `harness_scale__2000` | PASS | 14.3 | 0.6 | 32.2 | 2 Intervalle, erreicht=2000 |
