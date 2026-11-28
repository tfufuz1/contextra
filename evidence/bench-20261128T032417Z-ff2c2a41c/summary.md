# Contextra Benchmark und Belastungstest

- Commit `ff2c2a41c` (2026-11-28 02:34:18 +0100), Branch `main`, ungespeicherte Aenderungen: True
- Start 2026-11-28T03:24:17+00:00, Dauer 791.9 min, Profil `standard`, Wiederholungen je Bench 3
- Host: Linux-7.3.3-1-liquorix-amd64-x86_64-with-glibc2.41 | 8 CPUs | 9 GiB RAM
- CPU: AMD Ryzen 5 3500U with Radeon Vega Mobile Gfx
- Toolchain: rustc 1.89.0 (29483883e 2025-08-04)
- native: False, Overflow-Checks aus: False, tune: False

## Gesamt

- **FAIL**: 8
- **TIMEOUT**: 1
- **INFO**: 3
- **PASS**: 66
- **PENDING**: 12

**Warnungen zur Messumgebung (Ergebnisse entsprechend vorsichtig lesen):**
- Systemlast 3.55 bei 8 CPUs: Messungen verrauscht
- Swap in Benutzung (12292 MiB)

## Rote und uebersprungene Schritte

| Schritt | Status | Sek | Detail | Log |
|---|---|---|---|---|
| `bench__sys__sys_bench` | FAIL | 12.5 | 2 Benchmarks x 3 Lauf/Laeufe error: bench failed, to rerun pass `-p contextra-sys --bench sys_bench` | `logs/038_bench__sys__sys_bench.log` |
| `bench__vector__acorn_vs_post_filter` | FAIL | 0.3 | error: Unrecognized option: 'warm-up-time' \| error: bench failed, to rerun pass `-p contextra-vector --bench acorn_vs_post_filter` | `logs/046_bench__vector__acorn_vs_post_filter.log` |
| `bench__vector__overfetch_selectivity` | FAIL | 0.3 | error: Unrecognized option: 'warm-up-time' \| error: bench failed, to rerun pass `-p contextra-vector --bench overfetch_selectivity` | `logs/062_bench__vector__overfetch_selectivity.log` |
| `harness_scale__100000` | FAIL | 5671.0 | rc=-9 keine Ausgabedatei | `logs/070_harness_scale__100000.log` |
| `stress__contextra` | FAIL | 766.1 | 51 Tests, 2 rot, 0 flaky, 0 Hang/Timeout | `logs/071_stress__contextra.log` |
| `stress__bench` | FAIL | 189.0 | 30 Tests, 0 rot, 1 flaky, 0 Hang/Timeout | `logs/072_stress__bench.log` |
| `stress__db` | FAIL | 0.3 | Build der Tests fehlgeschlagen: error: target `diskann_collection_fallback` in package `contextra-db` requires the features: `experimental-diskann` | `logs/075_stress__db.log` |
| `stress__engine` | FAIL | 2486.9 | 244 Tests, 1 rot, 0 flaky, 0 Hang/Timeout | `logs/077_stress__engine.log` |
| `bench__bench__competitive_kv` | TIMEOUT | 10800.2 | >10800s je Lauf. | `logs/006_bench__bench__competitive_kv.log` |

## Criterion: 202 Benchmarks, 92 mit CV > 10 % ueber die Laeufe

Die 30 langsamsten nach Median. Vollstaendig in `bench_results.csv`, jede Wiederholung in `bench_runs.csv`.

| Crate | Benchmark | Median | min..max | CV % | Durchsatz |
|---|---|---:|---:|---:|---:|
| store | LSM_Compaction_Extreme_Load/50k_puts_large_values_under_compaction | 73.9 s | 73.7 s..75.4 s | 1.2 | 676 Elem/s |
| graph | binary_edge_regression/hyperedge_2ary_insert/n=5000_e=15000 | 26.9 s | 26.7 s..27.1 s | 0.8 | - |
| graph | binary_edge_regression/binary_edge_insert/n=5000_e=15000 | 17.5 s | 17.4 s..17.6 s | 0.6 | - |
| crypto | deletion_proof_full_issuance_latency/1000000 | 1.03 s | 983 ms..1.11 s | 6.0 | - |
| store | sequential_write/contextra_store_sequential_write | 999 ms | 978 ms..999 ms | 1.2 | - |
| crypto | deletion_proof_creation_latency/1000000 | 936 ms | 932 ms..989 ms | 3.3 | - |
| graph | binary_edge_regression/hyperedge_2ary_insert/n=1000_e=3000 | 523 ms | 518 ms..544 ms | 2.6 | - |
| store | LSM_Concurrent_Commits/tps_writers/32 | 307 ms | 303 ms..309 ms | 1.0 | 1.04e+04 Elem/s |
| graph | binary_edge_regression/binary_edge_insert/n=1000_e=3000 | 302 ms | 297 ms..333 ms | 6.2 | - |
| store | LSM_Concurrent_Commits/tps_writers/16 | 297 ms | 296 ms..298 ms | 0.2 | 5.38e+03 Elem/s |
| store | LSM_Concurrent_Commits/tps_writers/4 | 289 ms | 288 ms..291 ms | 0.5 | 1.38e+03 Elem/s |
| store | LSM_Concurrent_Commits/tps_writers/1 | 286 ms | 285 ms..287 ms | 0.3 | 349 Elem/s |
| store | mixed_workload/contextra_store_mixed_workload | 51.2 ms | 50.9 ms..51.6 ms | 0.6 | - |
| store | sequential_write/redb_sequential_write | 44 ms | 36.6 ms..47.2 ms | 12.7 | - |
| store | MemTable Concurrent Puts/old_first_byte_sharding | 31.4 ms | 30.4 ms..33.6 ms | 5.1 | - |
| rank | rank_fusion/rrf_fuse/8lists_10000docs | 28.9 ms | 28.6 ms..28.9 ms | 0.6 | - |
| crypto | aes_256_gcm_siv_decrypt/16777216 | 27.9 ms | 25.3 ms..45.5 ms | 33.4 | 574 MiB/s |
| crypto | aes_256_gcm_siv_encrypt/16777216 | 25.2 ms | 24 ms..25.5 ms | 3.1 | 635 MiB/s |
| rank | rank_fusion/rrf_fuse/4lists_10000docs | 18.3 ms | 18 ms..19 ms | 2.9 | - |
| rank | rank_fusion/rrf_fuse/2lists_10000docs | 15.9 ms | 14.9 ms..15.9 ms | 3.7 | - |
| vector | Partial_Rebuild_Recall_Regression_Curve/rebuild_region_recall_k10/10pct_deleted | 10.5 ms | 9.92 ms..10.9 ms | 4.6 | - |
| vector | Partial_Rebuild_Recall_Regression_Curve/rebuild_region_recall_k10/20pct_deleted | 9.3 ms | 9.2 ms..9.53 ms | 1.8 | - |
| vector | Partial_Rebuild_Recall_Regression_Curve/rebuild_region_recall_k10/30pct_deleted | 8.8 ms | 8.46 ms..8.92 ms | 2.7 | - |
| vector | Partial_Rebuild_Recall_Regression_Curve/rebuild_region_recall_k10/40pct_deleted | 6.88 ms | 6.86 ms..7.02 ms | 1.3 | - |
| vector | HNSW_Insertion/insert_100_docs | 6.85 ms | 6.8 ms..7.03 ms | 1.8 | 1.46e+04 Elem/s |
| text | analyzer_pipeline_long_de | 6.53 ms | 6 ms..6.89 ms | 7.0 | - |
| vector | FilteredSearch_Selectivity/selectivity_05_percent | 6.25 ms | 978 us..6.74 ms | 68.6 | - |
| vector | FilteredSearch_Selectivity/selectivity_20_percent | 5.78 ms | 859 us..6.06 ms | 69.1 | - |
| store | sstable_build/streaming_build/5000 | 4.88 ms | 4.75 ms..5 ms | 2.5 | 97.8 MiB/s |
| store | WAL_GroupCommit_Throughput/append_batch_concurrency/window_100us_producers_1 | 4.82 ms | 1.79 ms..5.16 ms | 47.4 | 207 Elem/s |

Unruhigste Benchmarks (Unterschiede unterhalb dieses Rauschens sind nicht belastbar):

| Crate | Benchmark | CV % |
|---|---|---:|
| text | analyzer_pipeline_long_en | 125.2 |
| mvcc | snapshot_registry_min_active/min_active_seqno/100000 | 122.3 |
| simd | distance_comparison/euclidean_f32_scalar_autovec/128 | 121.9 |
| simd | distance_comparison/cosine_f32_scalar_autovec/1024 | 120.5 |
| rank | rank_fusion/weighted_reciprocal_rank_fusion_2x100 | 120.4 |
| simd | distance_comparison/euclidean_f32_scalar_autovec/1024 | 120.2 |
| mvcc | ssi_validation_by_read_set_size/validate_disjoint/1000 | 119.1 |
| checkpoint | checkpoint_cache_latency/cache_miss_read | 118.9 |
| vector | FilteredSearch_Selectivity/selectivity_01_percent | 118.6 |
| simd | distance_comparison/euclidean_f32_simsimd/128 | 118.3 |
| graph | CSR_Traversal/bfs_2hop_with_pending/n=1000_e=3000_p=100 | 118.1 |
| simd | distance_comparison/cosine_f32_simsimd/1024 | 118.0 |
| mvcc | snapshot_registry_min_active/min_active_seqno/1000 | 117.6 |
| crypto | deletion_proof_creation_latency/100 | 117.4 |
| vector | Distances/dot_product_distance | 117.3 |

## Harness-Kennzahlen

**`harness_synthetisch`** (PASS)

| Kennzahl | Wert |
|---|---:|
| corpus_size_docs | 50 |
| total_test_queries | 10 |
| scenario_a_context_prefix.baseline_metrics.total_queries | 5 |
| scenario_a_context_prefix.baseline_metrics.recall_at_1 | 0.8 |
| scenario_a_context_prefix.baseline_metrics.recall_at_3 | 0.8 |
| scenario_a_context_prefix.baseline_metrics.recall_at_5 | 0.8 |
| scenario_a_context_prefix.baseline_metrics.mrr | 0.8 |
| scenario_a_context_prefix.baseline_metrics.error_rate_at_1 | 0.19999999999999996 |
| scenario_a_context_prefix.baseline_metrics.error_rate_at_5 | 0.19999999999999996 |
| scenario_a_context_prefix.feature_metrics.total_queries | 5 |
| scenario_a_context_prefix.feature_metrics.recall_at_1 | 0.8 |
| scenario_a_context_prefix.feature_metrics.recall_at_3 | 0.8 |
| scenario_a_context_prefix.feature_metrics.recall_at_5 | 0.8 |
| scenario_a_context_prefix.feature_metrics.mrr | 0.8 |
| scenario_a_context_prefix.feature_metrics.error_rate_at_1 | 0.19999999999999996 |
| scenario_a_context_prefix.feature_metrics.error_rate_at_5 | 0.19999999999999996 |
| scenario_a_context_prefix.recall_at_1_delta_pct | 0.0 |
| scenario_a_context_prefix.recall_at_5_delta_pct | 0.0 |
| scenario_a_context_prefix.error_rate_reduction_pct | 0.0 |
| scenario_b_reranking.baseline_metrics.total_queries | 0 |
| scenario_b_reranking.baseline_metrics.recall_at_1 | 0.0 |
| scenario_b_reranking.baseline_metrics.recall_at_3 | 0.0 |
| scenario_b_reranking.baseline_metrics.recall_at_5 | 0.0 |
| scenario_b_reranking.baseline_metrics.mrr | 0.0 |
| scenario_b_reranking.baseline_metrics.error_rate_at_1 | 0.0 |
| scenario_b_reranking.baseline_metrics.error_rate_at_5 | 0.0 |
| scenario_b_reranking.feature_metrics.total_queries | 0 |
| scenario_b_reranking.feature_metrics.recall_at_1 | 0.0 |
| scenario_b_reranking.feature_metrics.recall_at_3 | 0.0 |
| scenario_b_reranking.feature_metrics.recall_at_5 | 0.0 |

**`harness_ann_synthetisch`** (PASS)

| Kennzahl | Wert |
|---|---:|
| max_recall_at_10 | 1.0 |
| qps_at_recall_0_90 | 3937.1 |
| qps_at_recall_0_95 | 3937.1 |
| qps_at_recall_0_99 | 3937.1 |
| p50_latency_ms | 0.269 |
| p99_latency_ms | 1.415 |


## Stress / Belastungstests (Release, mehrere Laeufe)

| Crate | Status | Tests | rot | flaky | Hang | Detail |
|---|---|---|---|---|---|---|
| contextra | FAIL | 51 | 2 | 0 | 0 | 51 Tests, 2 rot, 0 flaky, 0 Hang/Timeout |
| bench | FAIL | 30 | 0 | 1 | 0 | 30 Tests, 0 rot, 1 flaky, 0 Hang/Timeout |
| checkpoint | PASS | 124 | 0 | 0 | 0 | 124 Tests, 0 rot, 0 flaky, 0 Hang/Timeout |
| crypto | PASS | 253 | 0 | 0 | 0 | 253 Tests, 0 rot, 0 flaky, 0 Hang/Timeout |
| db | FAIL | - | - | - | - | Build der Tests fehlgeschlagen: error: target `diskann_collection_fallback` in package `contextra-db` requires the features: `experimental-diskann` |
| durable-fs | PASS | 40 | 0 | 0 | 0 | 40 Tests, 0 rot, 0 flaky, 0 Hang/Timeout, Features ['inspect'] |
| engine | FAIL | 244 | 1 | 0 | 0 | 244 Tests, 1 rot, 0 flaky, 0 Hang/Timeout |
| graph | PENDING | - | - | - | - |  |
| mcp | PENDING | - | - | - | - |  |
| mvcc | PENDING | - | - | - | - |  |
| ports | PENDING | - | - | - | - |  |
| rank | PENDING | - | - | - | - |  |
| simd | PENDING | - | - | - | - |  |
| store | PENDING | - | - | - | - |  |
| sys | PENDING | - | - | - | - |  |
| testkit | PENDING | - | - | - | - |  |
| text | PENDING | - | - | - | - |  |
| types | PENDING | - | - | - | - |  |
| vector | PENDING | - | - | - | - |  |

### Rote, flaky und haengende Tests

| Crate | Test | Art | Ergebnisse |
|---|---|---|---|
| bench | test_scale_100k_smoke | flaky | par#1:ok;t2n#3:ok |
| contextra | test_tdel_1_canary_bytes_erased_after_compaction | rot | par#1:FAILED;t1#2:FAILED;t2n#3:FAILED;ign:FAILED |
| contextra | open_compliance_profile_succeeds_without_license | rot | par#1:FAILED;t1#2:FAILED;t2n#3:FAILED;ign:FAILED |
| engine | test_tenant_drop_collection_invalidates_cache_and_clears_data | rot | par#1:FAILED;t1#2:FAILED;t2n#3:FAILED;ign:FAILED |

## Ressourcenverbrauch (Top 12 nach CPU-Zeit)

| Schritt | Wand s | CPU user s | CPU sys s | Spitzen-RSS MiB |
|---|---:|---:|---:|---:|
| `stress__engine` | 2486.9 | 14578.4 | 395.9 | 1492.9 |
| `bench__graph__binary_edge_regression` | 7563.5 | 7503.6 | 13.5 | 60.7 |
| `harness_scale__100000` | 5671.0 | 5985.8 | 50.1 | 1354.3 |
| `stress__contextra` | 766.1 | 3257.7 | 302.8 | 1186.3 |
| `bench__store__lsm_concurrency_bench` | 2700.1 | 2411.6 | 70.6 | 469.6 |
| `stress__crypto` | 358.0 | 1912.8 | 72.6 | 469.7 |
| `build__bench__competitive_kv` | 470.8 | 1616.8 | 90.1 | 1077.9 |
| `bench__simd__simd_bench` | 969.6 | 1062.0 | 10.1 | 55.7 |
| `stress__checkpoint` | 177.9 | 1017.9 | 32.7 | 560.5 |
| `bench__graph__csr_traversal_bench` | 707.3 | 705.2 | 6.7 | 61.1 |
| `harness_build` | 261.6 | 631.7 | 24.1 | 1040.1 |
| `stress__durable-fs` | 76.0 | 426.8 | 16.9 | 318.3 |

## Alle Schritte

| Gruppe | Schritt | Status | Sek | CPU s | RSS MiB | Detail |
|---|---|---|---|---|---|---|
| setup | `system_deps` | PASS | 0.0 | 0.0 | 0.0 | cc, git, curl, make vorhanden |
| setup | `rust_toolchain` | PASS | 10.0 | 0.0 | 0.0 | cargo 1.89.0 (c24e10642 2025-06-23) \| Pin 1.89.0 |
| setup | `workspace_metadata` | PASS | 1.8 | 0.0 | 0.0 | 19 Workspace-Crates, 19 ausgewaehlt, target=/home/freddy/Projekte/contextra/target |
| setup | `cargo_fetch` | PASS | 2.8 | 0.0 | 0.0 | Abhaengigkeiten geladen |
| setup | `messhygiene` | INFO | 0.1 | 0.0 | 0.0 | Systemlast 3.55 bei 8 CPUs: Messungen verrauscht; Swap in Benutzung (12292 MiB) |
| build | `build__bench__competitive_kv` | PASS | 470.8 | 1706.9 | 1077.9 |  |
| bench | `bench__bench__competitive_kv` | TIMEOUT | 10800.2 | 0.0 | 0.0 | >10800s je Lauf. |
| build | `build__checkpoint__checkpoint_bench` | PASS | 144.2 | 360.9 | 577.7 |  |
| bench | `bench__checkpoint__checkpoint_bench` | PASS | 136.0 | 185.3 | 427.1 | 9 Benchmarks x 3 Lauf/Laeufe |
| build | `build__crypto__crypto_benchmarks` | PASS | 132.3 | 384.1 | 572.6 |  |
| bench | `bench__crypto__crypto_benchmarks` | PASS | 188.9 | 203.8 | 70.6 | 10 Benchmarks x 3 Lauf/Laeufe |
| build | `build__crypto__deletion_proof_latency_bench` | PASS | 52.3 | 51.7 | 576.0 |  |
| bench | `bench__crypto__deletion_proof_latency_bench` | PASS | 241.3 | 250.2 | 171.3 | 12 Benchmarks x 3 Lauf/Laeufe |
| build | `build__durable-fs__fs_bench` | PASS | 110.9 | 199.0 | 460.2 |  |
| bench | `bench__durable-fs__fs_bench` | PASS | 31.5 | 33.7 | 57.2 | 2 Benchmarks x 3 Lauf/Laeufe |
| build | `build__graph__binary_edge_regression` | PASS | 103.4 | 201.2 | 564.7 |  |
| bench | `bench__graph__binary_edge_regression` | PASS | 7563.5 | 7517.1 | 60.7 | 8 Benchmarks x 3 Lauf/Laeufe |
| build | `build__graph__csr_traversal_bench` | PASS | 52.2 | 51.4 | 563.7 |  |
| bench | `bench__graph__csr_traversal_bench` | PASS | 707.3 | 711.9 | 61.1 | 6 Benchmarks x 3 Lauf/Laeufe |
| build | `build__mvcc__mvcc_bench` | PASS | 90.1 | 154.6 | 518.0 |  |
| bench | `bench__mvcc__mvcc_bench` | PASS | 165.2 | 179.5 | 309.7 | 11 Benchmarks x 3 Lauf/Laeufe |
| build | `build__rank__rank_bench` | PASS | 85.2 | 108.9 | 490.0 |  |
| bench | `bench__rank__rank_bench` | PASS | 268.9 | 292.7 | 59.2 | 15 Benchmarks x 3 Lauf/Laeufe |
| build | `build__simd__simd_bench` | PASS | 76.1 | 86.9 | 472.3 |  |
| bench | `bench__simd__simd_bench` | PASS | 969.6 | 1072.1 | 55.7 | 56 Benchmarks x 3 Lauf/Laeufe |
| build | `build__store__block_cache_bench` | PASS | 160.6 | 386.6 | 684.2 |  |
| bench | `bench__store__block_cache_bench` | PASS | 42.5 | 140.7 | 65.5 | 3 Benchmarks x 3 Lauf/Laeufe |
| build | `build__store__lsm_concurrency_bench` | PASS | 103.1 | 102.0 | 911.5 |  |
| bench | `bench__store__lsm_concurrency_bench` | PASS | 2700.1 | 2482.2 | 469.6 | 5 Benchmarks x 3 Lauf/Laeufe |
| build | `build__store__memtable_bench` | PASS | 54.9 | 53.1 | 593.4 |  |
| bench | `bench__store__memtable_bench` | PASS | 45.9 | 148.5 | 65.5 | 2 Benchmarks x 3 Lauf/Laeufe |
| build | `build__store__redb_comparative_bench` | PASS | 131.5 | 129.4 | 1010.1 |  |
| bench | `bench__store__redb_comparative_bench` | PASS | 357.4 | 296.1 | 65.3 | 8 Benchmarks x 3 Lauf/Laeufe |
| build | `build__store__sstable_bench` | PASS | 57.6 | 56.8 | 674.3 |  |
| bench | `bench__store__sstable_bench` | PASS | 66.5 | 74.7 | 65.2 | 4 Benchmarks x 3 Lauf/Laeufe |
| build | `build__store__wal_bench` | PASS | 65.1 | 64.2 | 715.3 |  |
| bench | `bench__store__wal_bench` | PASS | 264.0 | 251.2 | 65.0 | 15 Benchmarks x 3 Lauf/Laeufe |
| build | `build__sys__sys_bench` | PASS | 72.7 | 91.6 | 457.8 |  |
| bench | `bench__sys__sys_bench` | FAIL | 12.5 | 13.2 | 56.2 | 2 Benchmarks x 3 Lauf/Laeufe error: bench failed, to rerun pass `-p contextra-sys --bench sys_bench` |
| build | `build__testkit__testkit_bench` | PASS | 43.9 | 42.2 | 488.5 |  |
| bench | `bench__testkit__testkit_bench` | PASS | 26.0 | 28.6 | 60.8 | 2 Benchmarks x 3 Lauf/Laeufe |
| build | `build__text__text_bench` | PASS | 82.5 | 101.9 | 557.0 |  |
| bench | `bench__text__text_bench` | PASS | 126.9 | 136.8 | 61.0 | 7 Benchmarks x 3 Lauf/Laeufe |
| build | `build__types__types_bench` | PASS | 55.3 | 62.9 | 413.9 |  |
| bench | `bench__types__types_bench` | PASS | 1.0 | 0.9 | 59.4 |  |
| build | `build__vector__acorn_vs_post_filter` | PASS | 57.7 | 140.3 | 392.8 |  |
| bench | `bench__vector__acorn_vs_post_filter` | FAIL | 0.3 | 0.3 | 62.7 | error: Unrecognized option: 'warm-up-time' \| error: bench failed, to rerun pass `-p contextra-vector --bench acorn_vs_post_filter` |
| build | `build__vector__audit_benchmarks` | PASS | 20.3 | 20.0 | 342.2 |  |
| bench | `bench__vector__audit_benchmarks` | INFO | 228.6 | 288.1 | 146.9 | ohne Criterion; Rohausgabe im Log |
| build | `build__vector__distance_bench` | PASS | 44.3 | 43.7 | 516.6 |  |
| bench | `bench__vector__distance_bench` | PASS | 102.1 | 111.3 | 62.6 | 6 Benchmarks x 3 Lauf/Laeufe |
| build | `build__vector__distance_nan_impact_bench` | PASS | 40.2 | 39.8 | 498.2 |  |
| bench | `bench__vector__distance_nan_impact_bench` | PASS | 35.6 | 44.6 | 62.4 | 2 Benchmarks x 3 Lauf/Laeufe |
| build | `build__vector__filtered_search_selectivity_bench` | PASS | 64.6 | 63.9 | 584.5 |  |
| bench | `bench__vector__filtered_search_selectivity_bench` | PASS | 210.7 | 215.0 | 259.3 | 4 Benchmarks x 3 Lauf/Laeufe |
| build | `build__vector__flush_threshold_amplification` | PASS | 12.3 | 12.1 | 250.1 |  |
| bench | `bench__vector__flush_threshold_amplification` | INFO | 0.3 | 0.3 | 62.2 | ohne Criterion; Rohausgabe im Log |
| build | `build__vector__hnsw_bench` | PASS | 48.9 | 48.5 | 584.2 |  |
| bench | `bench__vector__hnsw_bench` | PASS | 55.5 | 60.7 | 75.9 | 3 Benchmarks x 3 Lauf/Laeufe |
| build | `build__vector__hnsw_delete_search_bench` | PASS | 44.9 | 44.6 | 578.6 |  |
| bench | `bench__vector__hnsw_delete_search_bench` | PASS | 35.7 | 40.7 | 62.7 | 2 Benchmarks x 3 Lauf/Laeufe |
| build | `build__vector__overfetch_selectivity` | PASS | 11.5 | 11.4 | 411.6 |  |
| bench | `bench__vector__overfetch_selectivity` | FAIL | 0.3 | 0.3 | 62.4 | error: Unrecognized option: 'warm-up-time' \| error: bench failed, to rerun pass `-p contextra-vector --bench overfetch_selectivity` |
| build | `build__vector__partial_rebuild_recall_bench` | PASS | 54.1 | 53.8 | 583.2 |  |
| bench | `bench__vector__partial_rebuild_recall_bench` | PASS | 292.0 | 295.0 | 62.4 | 4 Benchmarks x 3 Lauf/Laeufe |
| build | `build__vector__sq8_bench` | PASS | 36.9 | 36.5 | 512.4 |  |
| bench | `bench__vector__sq8_bench` | PASS | 74.9 | 84.5 | 62.6 | 4 Benchmarks x 3 Lauf/Laeufe |
| harness | `harness_build` | PASS | 261.6 | 655.8 | 1040.1 |  |
| harness | `harness_synthetisch` | PASS | 1.6 | 0.2 | 28.4 | 2 Ergebnisdateien, 36 Kennzahlen |
| harness | `harness_ann_synthetisch` | PASS | 2.9 | 2.8 | 28.4 | max_recall_at_10=1.0 qps_at_recall_0_90=3937.1 qps_at_recall_0_95=3937.1 qps_at_recall_0_99=3937.1 p50_latency_ms=0.269 p99_latency_ms=1.415 |
| harness | `harness_scale__100000` | FAIL | 5671.0 | 6035.9 | 1354.3 | rc=-9 keine Ausgabedatei |
| stress | `stress__contextra` | FAIL | 766.1 | 3560.5 | 1186.3 | 51 Tests, 2 rot, 0 flaky, 0 Hang/Timeout |
| stress | `stress__bench` | FAIL | 189.0 | 341.7 | 1182.5 | 30 Tests, 0 rot, 1 flaky, 0 Hang/Timeout |
| stress | `stress__checkpoint` | PASS | 177.9 | 1050.6 | 560.5 | 124 Tests, 0 rot, 0 flaky, 0 Hang/Timeout |
| stress | `stress__crypto` | PASS | 358.0 | 1985.4 | 469.7 | 253 Tests, 0 rot, 0 flaky, 0 Hang/Timeout |
| stress | `stress__db` | FAIL | 0.3 | 0.2 | 65.9 | Build der Tests fehlgeschlagen: error: target `diskann_collection_fallback` in package `contextra-db` requires the features: `experimental-d |
| stress | `stress__durable-fs` | PASS | 76.0 | 443.7 | 318.3 | 40 Tests, 0 rot, 0 flaky, 0 Hang/Timeout, Features ['inspect'] |
| stress | `stress__engine` | FAIL | 2486.9 | 14974.3 | 1492.9 | 244 Tests, 1 rot, 0 flaky, 0 Hang/Timeout |
| stress | `stress__graph` | PENDING | 0.0 | 3124.0 | 932.99609375 |  |
| stress | `stress__mcp` | PENDING | 0.0 | 0.0 | 0.0 |  |
| stress | `stress__mvcc` | PENDING | 0.0 | 0.0 | 0.0 |  |
| stress | `stress__ports` | PENDING | 0.0 | 0.0 | 0.0 |  |
| stress | `stress__rank` | PENDING | 0.0 | 0.0 | 0.0 |  |
| stress | `stress__simd` | PENDING | 0.0 | 0.0 | 0.0 |  |
| stress | `stress__store` | PENDING | 0.0 | 0.0 | 0.0 |  |
| stress | `stress__sys` | PENDING | 0.0 | 0.0 | 0.0 |  |
| stress | `stress__testkit` | PENDING | 0.0 | 0.0 | 0.0 |  |
| stress | `stress__text` | PENDING | 0.0 | 0.0 | 0.0 |  |
| stress | `stress__types` | PENDING | 0.0 | 0.0 | 0.0 |  |
| stress | `stress__vector` | PENDING | 0.0 | 0.0 | 0.0 |  |
