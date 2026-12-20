# Contextra Benchmark und Belastungstest

> **UNVOLLSTAENDIG:** Abbruch wegen Swap-Thrashing (Swap-Thrashing (101025 Seiten, MemAvailable=1246.9 MiB)) (ABGEBROCHEN: 2, PENDING: 0)

- Commit `a147a08f2` (2026-12-20 04:11:30 +0100), Branch `main`, ungespeicherte Aenderungen: True, Cargo.lock `7184b8d4c69f`, reproduzierbar: NEIN
- Start 2026-12-20T07:49:56+00:00, Dauer 20.0 min, Profil `auto`, Wiederholungen je Bench 3 (adaptiv bis 5 bei CV > 30 %) — **nicht entscheidungsfaehig: Messung n=3 < 5**
- Host: Linux-7.3.3-1-liquorix-amd64-x86_64-with-glibc2.41 | 8 CPUs | 9 GiB RAM
- CPU: AMD Ryzen 5 3500U with Radeon Vega Mobile Gfx
- Toolchain: rustc 1.89.0 (29483883e 2025-08-04)
- Messverzeichnis: `<REPO>/evidence/bench-live-harness/tmp`, fsync wirksam: True
- native: False, Overflow-Checks aus: False, tune: False

## Gesamt

- **FAIL**: 4
- **ABGEBROCHEN**: 2
- **INFO**: 1
- **PASS**: 10

## Messqualitaet (bench/harness)

- **CLEAN** (4): `harness_synthetisch`, `harness_bm25_de_mini`, `harness_scale__2000`, `harness_scale__10000`
- **INVALID** (4): `harness_ann_synthetisch`, `harness_scale__30000`, `harness_r1_measure`, `harness_r1_measure_wal_rest`

**Warnungen zur Messumgebung:**
- Swap belegt (2406 MiB), aber ruhend (0 Seiten I/O -> kein Messabbruch)
- RLIMIT_MEMLOCK hard=8192 KiB: mlock(FailClosed) in sys_bench/Compliance-Profil scheitert wahrscheinlich (limits.conf / `ulimit -Hl unlimited`)
- Arbeitsbaum dirty: Lauf nicht exakt reproduzierbar (worktree.patch liegt bei)

## Rote Schritte, Abbrueche und Luecken

| Schritt | Status | Sek | Detail | Log |
|---|---|---|---|---|
| `harness_ann_synthetisch` | FAIL | 78.2 | last_je_cpu_vor=0.19 swap_mb_vor=2382 max_recall_at_10=0.9515 qps_at_recall_0_90=407.3 qps_at_recall_0_95=407.3 recall_at_10_ef_10=0.324 \| INVALID: Swap-I/O waehrend Messung (1 Seiten, erlaubt 0) | `logs/009_harness_ann_synthetisch.log` |
| `harness_scale__30000` | FAIL | 495.6 | 3 Intervalle, erreicht=30000 \| Recall@10 fehlt oder unter 0.9 bei [(30000, 0.755)] | `logs/012_harness_scale__30000.log` |
| `harness_r1_measure` | FAIL | 30.2 | r1 docs=10000 wal_rest=0B cold=0.328s (open=322.252ms) wa=6.013x pss_anon=56.645MiB p95=3.565ms recall=1.0 \| INVALID: Swap-I/O waehrend Messung (12 Seiten, erlaubt 0) | `logs/013_harness_r1_measure.log` |
| `harness_r1_measure_wal_rest` | FAIL | 34.7 | r1 docs=10000 wal_rest=22020096B cold=2.826s (open=2821.419ms) wa=4.449x pss_anon=58.129MiB p95=2.077ms recall=1.0 \| INVALID: Swap-I/O waehrend Messung (251 Seiten, erlaubt 0) | `logs/014_harness_r1_measure_wal_rest.log` |
| `storebench_build` | ABGEBROCHEN | 68.0 | Swap-Thrashing (101025 Seiten).  | `logs/015_storebench_build.log` |
| `harness_storebench` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (101025 Seiten, MemAvailable=1246.9 MiB)) | `` |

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

**`harness_synthetisch`** (PASS)

| Kennzahl | Wert |
|---|---:|
| last_je_cpu_vor | 0.19 |
| swap_mb_vor | 2382 |
| corpus_size_docs | 50 |
| total_test_queries | 410 |
| scenario_a_context_prefix.baseline_metrics.total_queries | 205 |
| scenario_a_context_prefix.baseline_metrics.recall_at_1 | 1.0 |
| scenario_a_context_prefix.baseline_metrics.recall_at_3 | 1.0 |
| scenario_a_context_prefix.baseline_metrics.recall_at_5 | 1.0 |
| scenario_a_context_prefix.baseline_metrics.mrr | 1.0 |
| scenario_a_context_prefix.baseline_metrics.error_rate_at_1 | 0.0 |
| scenario_a_context_prefix.baseline_metrics.error_rate_at_5 | 0.0 |
| scenario_a_context_prefix.feature_metrics.total_queries | 205 |
| scenario_a_context_prefix.feature_metrics.recall_at_1 | 1.0 |
| scenario_a_context_prefix.feature_metrics.recall_at_3 | 1.0 |
| scenario_a_context_prefix.feature_metrics.recall_at_5 | 1.0 |
| scenario_a_context_prefix.feature_metrics.mrr | 1.0 |
| scenario_a_context_prefix.feature_metrics.error_rate_at_1 | 0.0 |
| scenario_a_context_prefix.feature_metrics.error_rate_at_5 | 0.0 |
| scenario_a_context_prefix.recall_at_1_delta_pct | 0.0 |
| scenario_a_context_prefix.recall_at_5_delta_pct | 0.0 |
| scenario_a_context_prefix.error_rate_reduction_pct | 0.0 |
| scenario_b_reranking.recall_at_1_delta_pct | 0.0 |
| scenario_b_reranking.recall_at_5_delta_pct | 0.0 |
| scenario_b_reranking.error_rate_reduction_pct | 0.0 |

**`harness_bm25_de_mini`** (PASS)

| Kennzahl | Wert |
|---|---:|
| last_je_cpu_vor | 0.19 |
| swap_mb_vor | 2382 |
| num_docs | 200 |
| num_queries | 50 |
| ndcg_at_10 | 1.0 |
| recall_at_10 | 1.0 |
| map_at_100 | 1.0 |
| latency_p50_ms | 0.128 |
| latency_p99_ms | 0.835 |

**`harness_ann_synthetisch`** (FAIL)

| Kennzahl | Wert |
|---|---:|
| last_je_cpu_vor | 0.19 |
| swap_mb_vor | 2382 |
| max_recall_at_10 | 0.9515 |
| qps_at_recall_0_90 | 407.3 |
| qps_at_recall_0_95 | 407.3 |
| recall_at_10_ef_10 | 0.324 |
| qps_ef_10 | 4684.4 |
| recall_at_10_ef_50 | 0.5395 |
| qps_ef_50 | 2307.1 |
| recall_at_10_ef_100 | 0.721 |
| qps_ef_100 | 1285.8 |
| recall_at_10_ef_200 | 0.8745 |
| qps_ef_200 | 711.9 |
| recall_at_10_ef_400 | 0.9515 |
| qps_ef_400 | 407.3 |
| p50_latency_ms | 0.769 |
| p99_latency_ms | 2.529 |

**`harness_scale__2000`** (PASS)

| Kennzahl | Wert |
|---|---:|
| last_je_cpu_vor | 0.16 |
| swap_mb_vor | 2382 |
| docs_reached | 2000 |
| insert_rate_last | 445.2181901264389 |
| search_p50_ns_last | 309100 |
| search_p99_ns_last | 375374 |
| rss_mb_last | 13.9 |
| recall_at_10_last | 1.0 |
| settle_secs_last | 0.000578754 |
| hybrid_p50_ns_last | 655098 |
| hybrid_p99_ns_last | 826599 |
| pss_anon_mb_last | 7.4 |
| write_amplification_last | 10.397 |
| reopen_open_ms | 57.493705 |
| reopen_first_query_ms | 0.732222 |
| reopen_hits | 10 |
| reopen_recall_at_10 | 0.995 |

**`harness_scale__10000`** (PASS)

| Kennzahl | Wert |
|---|---:|
| last_je_cpu_vor | 0.17 |
| swap_mb_vor | 2382 |
| docs_reached | 10000 |
| insert_rate_last | 359.35825399801075 |
| search_p50_ns_last | 947656 |
| search_p99_ns_last | 1035430 |
| rss_mb_last | 38.5 |
| recall_at_10_last | 1.0 |
| settle_secs_last | 0.001281501 |
| hybrid_p50_ns_last | 2369039 |
| hybrid_p99_ns_last | 2709106 |
| pss_anon_mb_last | 32.0 |
| write_amplification_last | 10.187 |
| reopen_open_ms | 161.26057999999998 |
| reopen_first_query_ms | 1.050268 |
| reopen_hits | 10 |
| reopen_recall_at_10 | 0.99 |

**`harness_scale__30000`** (FAIL)

| Kennzahl | Wert |
|---|---:|
| last_je_cpu_vor | 0.21 |
| swap_mb_vor | 2382 |
| docs_reached | 30000 |
| insert_rate_last | 449.54009761203815 |
| search_p50_ns_last | 2496518 |
| search_p99_ns_last | 2743131 |
| rss_mb_last | 130.4 |
| recall_at_10_last | 0.755 |
| settle_secs_last | 109.148549394 |
| hybrid_p50_ns_last | 5490588 |
| hybrid_p99_ns_last | 6259779 |
| pss_anon_mb_last | 124.0 |
| write_amplification_last | 10.031 |
| reopen_open_ms | 430.96079 |
| reopen_first_query_ms | 3.6605790000000002 |
| reopen_hits | 10 |
| reopen_recall_at_10 | 1.0 |

**`harness_r1_measure`** (FAIL)

| Kennzahl | Wert |
|---|---:|
| last_je_cpu_vor | 0.2 |
| swap_mb_vor | 2380 |
| rss_nach_oeffnen | 62.75 |
| rss_nach_ingest | 50.012 |
| rss_nach_abfragen | 64.23 |
| rss_spitze_vmhwm | 65.477 |
| kaltstart_bis_erste_suche | 0.328 |
| oeffnen_ms | 322.252 |
| oeffnen_engine_ms | 322.226 |
| erste_suche_ms | 4.114 |
| write_amplification | 6.013 |
| space_amplification | 1.562 |
| bm25_p50 | 0.422 |
| bm25_p95 | 3.565 |
| top1_nutzlast_median | 398.0 |
| top1_trefferquote | 1.0 |
| recall_at_10 | 1.0 |
| pss_anon_nach_oeffnen | 56.645 |

**`harness_r1_measure_wal_rest`** (FAIL)

| Kennzahl | Wert |
|---|---:|
| last_je_cpu_vor | 0.17 |
| swap_mb_vor | 2380 |
| rss_nach_oeffnen | 64.188 |
| rss_nach_ingest | 49.926 |
| rss_nach_abfragen | 64.84 |
| rss_spitze_vmhwm | 65.285 |
| kaltstart_bis_erste_suche | 2.826 |
| oeffnen_ms | 2821.419 |
| oeffnen_engine_ms | 2821.387 |
| erste_suche_ms | 1.321 |
| write_amplification | 4.449 |
| space_amplification | 1.177 |
| bm25_p50 | 0.425 |
| bm25_p95 | 2.077 |
| top1_nutzlast_median | 398.0 |
| top1_trefferquote | 1.0 |
| recall_at_10 | 1.0 |
| pss_anon_nach_oeffnen | 58.129 |


## Retrieval-Validierung (Wilson 95 %)

| Schritt | Szenario | n | Metrik | Wert | 95 %-Intervall | Notiz |
|---|---|---|---|---|---|---|
| harness_synthetisch | scenario_a_context_prefix.baseline_metrics | 205 | recall_at_1 | 1.0 | 0.9816..1.0 |  |
| harness_synthetisch | scenario_a_context_prefix.baseline_metrics | 205 | recall_at_3 | 1.0 | 0.9816..1.0 |  |
| harness_synthetisch | scenario_a_context_prefix.baseline_metrics | 205 | recall_at_5 | 1.0 | 0.9816..1.0 |  |
| harness_synthetisch | scenario_a_context_prefix.baseline_metrics | 205 | mrr | 1.0 | 0.9816..1.0 |  |
| harness_synthetisch | scenario_a_context_prefix.feature_metrics | 205 | recall_at_1 | 1.0 | 0.9816..1.0 |  |
| harness_synthetisch | scenario_a_context_prefix.feature_metrics | 205 | recall_at_3 | 1.0 | 0.9816..1.0 |  |
| harness_synthetisch | scenario_a_context_prefix.feature_metrics | 205 | recall_at_5 | 1.0 | 0.9816..1.0 |  |
| harness_synthetisch | scenario_a_context_prefix.feature_metrics | 205 | mrr | 1.0 | 0.9816..1.0 |  |
| harness_synthetisch | scenario_b_reranking.baseline_metrics | 0 | - | - | - | SZENARIO NIE AUSGEFUEHRT (kein Messwert, nicht 0 %) |
| harness_synthetisch | scenario_b_reranking.feature_metrics | 0 | - | - | - | SZENARIO NIE AUSGEFUEHRT (kein Messwert, nicht 0 %) |

## Skalierung (scale-100k)

| Schritt | Dokumente | Einfuegen Docs/s | p50 | p95 | p99 | RSS MiB | Recall@10 | Hybrid p50 | Hybrid p99 |
|---|---:|---:|---:|---:|---:|---:|---:|---:|---:|
| harness_scale__10000 | 2000 | 366.2 | 311 us | 376 us | 398 us | 13.7 | 1.0 | 657 us | 839 us |
| harness_scale__10000 | 4000 | 351.1 | 543 us | 608 us | 655 us | 20.0 | 1.0 | 1.27 ms | 1.63 ms |
| harness_scale__10000 | 6000 | 367.8 | 680 us | 738 us | 776 us | 26.2 | 1.0 | 1.35 ms | 1.6 ms |
| harness_scale__10000 | 8000 | 434.7 | 813 us | 882 us | 977 us | 32.3 | 1.0 | 1.7 ms | 1.93 ms |
| harness_scale__10000 | 10000 | 359.4 | 948 us | 1 ms | 1.04 ms | 38.5 | 1.0 | 2.37 ms | 2.71 ms |
| harness_scale__2000 | 1000 | 464.0 | 195 us | 232 us | 245 us | 10.7 | 1.0 | 366 us | 467 us |
| harness_scale__2000 | 2000 | 445.2 | 309 us | 350 us | 375 us | 13.9 | 1.0 | 655 us | 827 us |
| harness_scale__30000 | 10000 | 351.0 | 944 us | 996 us | 1.1 ms | 37.4 | 1.0 | 2.04 ms | 2.48 ms |
| harness_scale__30000 | 20000 | 436.8 | 1.7 ms | 1.78 ms | 1.83 ms | 83.6 | 1.0 | 4.24 ms | 4.76 ms |
| harness_scale__30000 | 30000 | 449.5 | 2.5 ms | 2.61 ms | 2.74 ms | 130.4 | 0.755 | 5.49 ms | 6.26 ms |

Reopen (Store schliessen, neu oeffnen, erste Anfrage):

| Schritt | open ms | erste Anfrage ms | Treffer | Recall@10 |
|---|---|---|---|---|
| harness_scale__10000 | 161.26057999999998 | 1.050268 | 10 | 0.99 |
| harness_scale__2000 | 57.493705 | 0.732222 | 10 | 0.995 |
| harness_scale__30000 | 430.96079 | 3.6605790000000002 | 10 | 1.0 |

## Ressourcenverbrauch (Top 12 nach CPU-Zeit)

| Schritt | Wand s | CPU user s | CPU sys s | Spitzen-RSS MiB |
|---|---:|---:|---:|---:|
| `harness_build` | 387.5 | 374.9 | 9.8 | 973.1 |
| `harness_scale__30000` | 495.6 | 343.9 | 20.1 | 424.9 |
| `harness_ann_synthetisch` | 78.2 | 77.7 | 0.1 | 42.5 |
| `harness_scale__10000` | 86.1 | 20.8 | 6.8 | 121.6 |
| `harness_r1_measure_wal_rest` | 34.7 | 10.6 | 1.3 | 134.6 |
| `harness_r1_measure` | 30.2 | 3.9 | 1.2 | 127.3 |
| `harness_scale__2000` | 11.2 | 1.3 | 0.6 | 35.7 |
| `harness_synthetisch` | 0.8 | 0.1 | 0.1 | 35.8 |
| `harness_bm25_de_mini` | 0.6 | 0.1 | 0.0 | 35.8 |

## Evidenz-Vollstaendigkeit

| Gruppe | geplant | PASS/INFO | rot (FAIL/TIMEOUT/PARTIAL/UNGUELTIG/ABGEBROCHEN) | Luecke (SKIPPED) |
|---|---|---|---|---|
| setup | 5 | 5 | 0 | 0 |
| harness | 12 | 6 | 6 | 0 |

## Nicht gemessen (aus diesem Lauf nicht ableitbar)

- Hybrid-Retrieval gegen bestes Einzelsignal (P1): kein Korpus mit echten Embeddings
- Hybrid-Recall gegen echte Embeddings (scale-100k nutzt synthetische Zufallsvektoren: Recall@10 der Vektorsuche, Hybrid-Latenz, Reopen)
- Reranking (keine ONNX-Inferenz)

## Alle Schritte

| Gruppe | Schritt | Status | Sek | CPU s | RSS MiB | Detail |
|---|---|---|---|---|---|---|
| setup | `system_deps` | PASS | 0.0 | 0.0 | 0.0 | cc, git, curl, make vorhanden |
| setup | `rust_toolchain` | PASS | 0.1 | 0.0 | 0.0 | cargo 1.89.0 (c24e10642 2025-06-23) \| Pin 1.89.0 |
| setup | `workspace_metadata` | PASS | 0.1 | 0.0 | 0.0 | 22 Workspace-Crates, 22 ausgewaehlt, target=<REPO>/target |
| setup | `cargo_fetch` | PASS | 0.5 | 0.0 | 0.0 | Abhaengigkeiten offline im Cache vorhanden |
| setup | `messumgebung` | INFO | 2.7 | 0.0 | 0.0 | Swap belegt (2406 MiB), aber ruhend (0 Seiten I/O -> kein Messabbruch); RLIMIT_MEMLOCK hard=8192 KiB: mlock(FailClosed) in sys_bench/Complia |
| harness | `harness_build` | PASS | 387.5 | 384.7 | 973.1 |  |
| harness | `harness_cli_probe` | PASS | 0.0 | 0.0 | 0.0 | CLI-Flags laut --help vorhanden |
| harness | `harness_synthetisch` | PASS | 0.8 | 0.2 | 35.8 | DIAGNOSE, keine Qualitaetsaussage (Abfragen aus Zieldokumenten abgeleitet); 2 Ergebnisdateien |
| harness | `harness_bm25_de_mini` | PASS | 0.6 | 0.1 | 35.8 | GESAETTIGT (Korpus trennt nicht, keine Qualitaetsaussage): nur BM25 (keine Embeddings), synthetischer Korpus: NDCG@10=1.000 Recall@10=1.000  |
| harness | `harness_ann_synthetisch` | FAIL | 78.2 | 77.8 | 42.5 | last_je_cpu_vor=0.19 swap_mb_vor=2382 max_recall_at_10=0.9515 qps_at_recall_0_90=407.3 qps_at_recall_0_95=407.3 recall_at_10_ef_10=0.324 \| I |
| harness | `harness_scale__2000` | PASS | 11.2 | 1.9 | 35.7 | 2 Intervalle, erreicht=2000 |
| harness | `harness_scale__10000` | PASS | 86.1 | 27.6 | 121.6 | 5 Intervalle, erreicht=10000 |
| harness | `harness_scale__30000` | FAIL | 495.6 | 364.0 | 424.9 | 3 Intervalle, erreicht=30000 \| Recall@10 fehlt oder unter 0.9 bei [(30000, 0.755)] |
| harness | `harness_r1_measure` | FAIL | 30.2 | 5.1 | 127.3 | r1 docs=10000 wal_rest=0B cold=0.328s (open=322.252ms) wa=6.013x pss_anon=56.645MiB p95=3.565ms recall=1.0 \| INVALID: Swap-I/O waehrend Mess |
| harness | `harness_r1_measure_wal_rest` | FAIL | 34.7 | 11.9 | 134.6 | r1 docs=10000 wal_rest=22020096B cold=2.826s (open=2821.419ms) wa=4.449x pss_anon=58.129MiB p95=2.077ms recall=1.0 \| INVALID: Swap-I/O waehr |
| harness | `storebench_build` | ABGEBROCHEN | 68.0 | 9.0 | 971.6 | Swap-Thrashing (101025 Seiten).  |
| harness | `harness_storebench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (101025 Seiten, MemAvailable=1246.9 MiB)) |
