# Contextra Benchmark und Belastungstest

- Commit `b20975d42` (2026-12-12 10:26:42 +0100), Branch `main`, ungespeicherte Aenderungen: False, Cargo.lock `ff444ae8518f`, reproduzierbar: ja
- Start 2026-12-12T09:26:49+00:00, Dauer 7.7 min, Profil `smoke`, Wiederholungen je Bench 1 (adaptiv bis 5 bei CV > 30 %)
- Host: Linux-7.3.3-1-liquorix-amd64-x86_64-with-glibc2.41 | 8 CPUs | 9 GiB RAM
- CPU: AMD Ryzen 5 3500U with Radeon Vega Mobile Gfx
- Toolchain: rustc 1.89.0 (29483883e 2025-08-04)
- Messverzeichnis: `<REPO>/evidence/bench-20261212T092649Z-b20975d42/tmp`, fsync wirksam: True
- native: False, Overflow-Checks aus: False, tune: False

## Gesamt

- **INFO**: 1
- **PASS**: 11

**Profil smoke: Funktionstest der Pipeline, keine Messaussage.**

## Messqualitaet (bench/harness)

- **DEGRADED** (4): `harness_cli_probe`, `harness_synthetisch`, `harness_bm25_de_mini`, `harness_scale__2000`
- **INVALID** (3): `harness_build`, `harness_ann_synthetisch`, `harness_scale__30000`

**Warnungen zur Messumgebung:**
- Swap in Benutzung (14212 MiB, I/O=6 Seiten; --tune versucht swapoff, sonst `sudo swapoff -a`)
- RLIMIT_MEMLOCK hard=8192 KiB: mlock(FailClosed) in sys_bench/Compliance-Profil scheitert wahrscheinlich (limits.conf / `ulimit -Hl unlimited`)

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
| e2e | - | - | - | - | - | - |
| engine | - | - | - | - | - | - |
| graph | - | - | - | - | - | - |
| infer-http | - | - | - | - | - | - |
| ingest | - | - | - | - | - | - |
| mcp | - | - | - | - | - | - |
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
| latency_p50_ms | 0.176 |
| latency_p99_ms | 0.689 |

**`harness_ann_synthetisch`** (PASS)

| Kennzahl | Wert |
|---|---:|
| max_recall_at_10 | 0.9515 |
| qps_at_recall_0_90 | 454.3 |
| qps_at_recall_0_95 | 454.3 |
| recall_at_10_ef_10 | 0.1995 |
| qps_ef_10 | 8996.1 |
| recall_at_10_ef_50 | 0.5395 |
| qps_ef_50 | 2568.4 |
| recall_at_10_ef_100 | 0.721 |
| qps_ef_100 | 1400.1 |
| recall_at_10_ef_200 | 0.8745 |
| qps_ef_200 | 762.5 |
| recall_at_10_ef_400 | 0.9515 |
| qps_ef_400 | 454.3 |
| p50_latency_ms | 0.673 |
| p99_latency_ms | 2.567 |

**`harness_scale__2000`** (PASS)

| Kennzahl | Wert |
|---|---:|
| docs_reached | 2000 |
| insert_rate_last | 135.04016882985505 |
| search_p50_ns_last | 242264 |
| search_p99_ns_last | 352952 |
| rss_mb_last | 13.8 |
| recall_at_10_last | 1.0 |
| settle_secs_last | 0.000425558 |
| hybrid_p50_ns_last | 576821 |
| hybrid_p99_ns_last | 866955 |
| reopen_open_ms | 23.616276 |
| reopen_first_query_ms | 0.415078 |
| reopen_hits | 10 |
| reopen_recall_at_10 | 1.0 |

**`harness_scale__30000`** (PASS)

| Kennzahl | Wert |
|---|---:|
| docs_reached | 30000 |
| insert_rate_last | 186.34160916849567 |
| search_p50_ns_last | 5762962 |
| search_p99_ns_last | 7312977 |
| rss_mb_last | 147.8 |
| recall_at_10_last | 1.0 |
| settle_secs_last | 47.44615911 |
| hybrid_p50_ns_last | 7570089 |
| hybrid_p99_ns_last | 9049131 |
| reopen_open_ms | 474.509815 |
| reopen_first_query_ms | 2.708086 |
| reopen_hits | 10 |
| reopen_recall_at_10 | 1.0 |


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

| Schritt | Dokumente | Einfuegen Docs/s | p50 | p95 | p99 | RSS MiB | Recall@10 | Hybrid p50 | Hybrid p99 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| harness_scale__2000 | 1000 | 152.5 | 147 us | 232 us | 345 us | 10.0 | 1.0 | 280 us | 490 us |
| harness_scale__2000 | 2000 | 135.0 | 242 us | 311 us | 353 us | 13.8 | 1.0 | 577 us | 867 us |
| harness_scale__30000 | 15000 | 187.1 | 979 us | 1.21 ms | 1.51 ms | 59.5 | 1.0 | 3.02 ms | 5.38 ms |
| harness_scale__30000 | 30000 | 186.3 | 5.76 ms | 6.82 ms | 7.31 ms | 147.8 | 1.0 | 7.57 ms | 9.05 ms |

Reopen (Store schliessen, neu oeffnen, erste Anfrage):

| Schritt | open ms | erste Anfrage ms | Treffer | Recall@10 |
|---|---|---|---|---|
| harness_scale__2000 | 23.616276 | 0.415078 | 10 | 1.0 |
| harness_scale__30000 | 474.509815 | 2.708086 | 10 | 1.0 |

## Ressourcenverbrauch (Top 12 nach CPU-Zeit)

| Schritt | Wand s | CPU user s | CPU sys s | Spitzen-RSS MiB |
|---|---:|---:|---:|---:|
| `harness_build` | 151.4 | 143.5 | 4.7 | 580.1 |
| `harness_scale__30000` | 264.1 | 132.7 | 3.8 | 268.6 |
| `harness_ann_synthetisch` | 27.9 | 27.5 | 0.1 | 42.6 |
| `harness_scale__2000` | 14.6 | 0.7 | 0.3 | 33.6 |
| `harness_synthetisch` | 0.9 | 0.1 | 0.1 | 32.6 |

## Evidenz-Vollstaendigkeit

| Gruppe | geplant | PASS/INFO | rot (FAIL/TIMEOUT/PARTIAL/UNGUELTIG/ABGEBROCHEN) | Luecke (SKIPPED) |
|---|---|---|---|---|
| setup | 5 | 5 | 0 | 0 |
| harness | 7 | 7 | 0 | 0 |

## Nicht gemessen (aus diesem Lauf nicht ableitbar)

- Hybrid-Retrieval gegen bestes Einzelsignal (P1): kein Korpus mit echten Embeddings
- Hybrid-Recall gegen echte Embeddings (scale-100k nutzt synthetische Zufallsvektoren: Recall@10 der Vektorsuche, Hybrid-Latenz, Reopen)
- Reranking (keine ONNX-Inferenz)

## Alle Schritte

| Gruppe | Schritt | Status | Sek | CPU s | RSS MiB | Detail |
|---|---|---|---|---|---|---|
| setup | `system_deps` | PASS | 0.0 | 0.0 | 0.0 | cc, git, curl, make vorhanden |
| setup | `rust_toolchain` | PASS | 0.1 | 0.0 | 0.0 | cargo 1.89.0 (c24e10642 2025-06-23) \| Pin 1.89.0 |
| setup | `workspace_metadata` | PASS | 0.1 | 0.0 | 0.0 | 20 Workspace-Crates, 20 ausgewaehlt, target=<REPO>/target |
| setup | `cargo_fetch` | PASS | 0.1 | 0.0 | 0.0 | Abhaengigkeiten offline im Cache vorhanden |
| setup | `messumgebung` | INFO | 2.0 | 0.0 | 0.0 | Swap in Benutzung (14212 MiB, I/O=6 Seiten; --tune versucht swapoff, sonst `sudo swapoff -a`); RLIMIT_MEMLOCK hard=8192 KiB: mlock(FailClose |
| harness | `harness_build` | PASS | 151.4 | 148.2 | 580.1 |  |
| harness | `harness_cli_probe` | PASS | 0.0 | 0.0 | 0.0 | CLI-Flags laut --help vorhanden |
| harness | `harness_synthetisch` | PASS | 0.9 | 0.2 | 32.6 | DIAGNOSE, keine Qualitaetsaussage (Abfragen aus Zieldokumenten abgeleitet); 2 Ergebnisdateien |
| harness | `harness_bm25_de_mini` | PASS | 1.1 | 0.0 | 32.6 | GESAETTIGT (Korpus trennt nicht, keine Qualitaetsaussage): nur BM25 (keine Embeddings), synthetischer Korpus: NDCG@10=1.000 Recall@10=1.000  |
| harness | `harness_ann_synthetisch` | PASS | 27.9 | 27.6 | 42.6 | max_recall_at_10=0.9515 qps_at_recall_0_90=454.3 qps_at_recall_0_95=454.3 recall_at_10_ef_10=0.1995 qps_ef_10=8996.1 recall_at_10_ef_50=0.53 |
| harness | `harness_scale__2000` | PASS | 14.6 | 1.0 | 33.6 | 2 Intervalle, erreicht=2000 |
| harness | `harness_scale__30000` | PASS | 264.1 | 136.5 | 268.6 | 2 Intervalle, erreicht=30000 |
