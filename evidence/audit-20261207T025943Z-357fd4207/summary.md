# Contextra Audit und Messung

- Commit: `357fd4207` (2026-12-07 03:59:09 +0100), Branch `main`, hinter origin: 0, ungespeicherte Aenderungen: False
- Start: 2026-12-07T02:59:43+00:00  Dauer: 594.3 min  Profil: `standard`
- Toolchain-Pin: `1.89.0`; Preflight: **PASS** (cargo 1.89.0 (c24e10642 2025-06-23) | Pin 1.89.0)
- Host: Linux-7.3.3-1-liquorix-amd64-x86_64-with-glibc2.41 | 8 CPUs | MemTotal:       10120436 kB
- Nutzer: freddy

## Gesamt

- **FAIL**: 14
- **TIMEOUT**: 1
- **SKIPPED**: 3
- **INFO**: 10
- **PASS**: 129
- **ABGEBROCHEN**: 1

Hinweis: Bei `befund_*`-Schritten bedeutet FAIL, dass der Befund **vorliegt**. `INFO` ist eine Messung oder ein Hinweis ohne Urteil.

## Rote und uebersprungene Schritte

| Schritt | Status | Sek | Detail | Log |
|---|---|---:|---|---|
| `befund_repo_huelle` | FAIL | 0.0 | 1 Befunde | `logs/004_befund_repo_huelle.log` |
| `befund_cfg_features_undefiniert` | FAIL | 0.1 | 1 Crates mit undefinierten Features | `logs/005_befund_cfg_features_undefiniert.log` |
| `doc` | FAIL | 15.8 |  | `logs/017_doc.log` |
| `test__contextra-e2e` | FAIL | 9.4 | passed=2 failed=2 planned=4 \| FAILED: contextra-e2e::e2e e2e_0_ingest_search_delete_restart, contextra-e2e::e2e e2e_3_kill_during_bulk_ingest | `logs/055_test__contextra-e2e.log` |
| `test__contextra-mcp` | FAIL | 109.9 | passed=160 failed=1 planned=161 \| FAILED: contextra-mcp prompt_injection::tests::test_detect_recursive_precomputed_patterns_performance | `logs/065_test__contextra-mcp.log` |
| `test__contextra-vector` | FAIL | 333.2 | passed=249 failed=8 planned=257 \| FAILED: contextra-vector::integration deleted_nodes_lock_contention::proof_search_throughput_not_degraded_by_deletes, contextra-vector::integration partial_rebuild_recall::test_partial_rebuild_improves_or_matches_recall_10_30_50_pct, contextra-vector::integration ram_reduction::test_ram_reduction_4x, contextra-vector::integration recall_vs_brute_force::recall_at_10_vs_brute_force_cosine, contextra-vector::integration recall_vs_brute_force::recall_at_10_vs_brute_force_dot_product, contextra-vector::integration recall_vs_brute_force::recall_at_10_vs_brute_force_euclidean, contextra-vector::integration recall_vs_brute_force::recall_at_1_vs_brute_force, contextra-vector::integration sq8_rerank_recall::test_sq8_rerank_recall_measurement | `logs/085_test__contextra-vector.log` |
| `bench__contextra-sys__sys_bench` | FAIL | 110.7 | 2 Benchmarks x 3 Lauf/Laeufe | `logs/106_bench__contextra-sys__sys_bench.log` |
| `bench__contextra-vector__hnsw_bench` | FAIL | 50.8 | 0 Benchmarks x 3 Lauf/Laeufe | `logs/112_bench__contextra-vector__hnsw_bench.log` |
| `harness_scale__100000` | FAIL | 159.0 | 0 Intervalle, erreicht=None von 100000 | `logs/126_harness_scale__100000.log` |
| `fuzz__graph__fuzz_graph_persist` | FAIL | 170.1 |  | `logs/128_fuzz__graph__fuzz_graph_persist.log` |
| `mutation` | FAIL | 13.4 |  | `logs/145_mutation.log` |
| `asan__simd` | FAIL | 182.7 |  | `logs/153_asan__simd.log` |
| `miri__sys` | FAIL | 53.1 |  | `logs/154_miri__sys.log` |
| `test_release_workspace` | FAIL | 3420.3 | passed=2905 failed=2 ignored=19 binaries=105 \| FAILED: deleted_nodes_lock_contention::proof_search_throughput_not_degraded_by_deletes, redb_operation_sequence::differential_redb_under_memory_pressure_large_values | `logs/156_test_release_workspace.log` |
| `bench__contextra-graph__csr_traversal_bench` | TIMEOUT | 3600.1 | >3600s je Lauf (zaehlt als rot)  9 Benchmarks x 3 Lauf/Laeufe | `logs/092_bench__contextra-graph__csr_traversal_bench.log` |
| `harness_ann__10000x128` | SKIPPED | 0.0 | /home/freddy/Projekte/contextra/target/release/contextra-measure fehlt (additiver Bin: benchmarks/contextra-bench/src/bin/measure.rs + [[bin]]-Eintrag, siehe Anleitung) | `logs/123_harness_ann__10000x128.log` |
| `harness_ann__100000x128` | SKIPPED | 0.0 | /home/freddy/Projekte/contextra/target/release/contextra-measure fehlt (additiver Bin: benchmarks/contextra-bench/src/bin/measure.rs + [[bin]]-Eintrag, siehe Anleitung) | `logs/124_harness_ann__100000x128.log` |
| `harness_dataset__de_mini` | SKIPPED | 0.0 | /home/freddy/Projekte/contextra/target/release/contextra-measure fehlt (additiver Bin: benchmarks/contextra-bench/src/bin/measure.rs + [[bin]]-Eintrag, siehe Anleitung) | `logs/125_harness_dataset__de_mini.log` |

## Messung

- Profil `standard`, Wiederholungen je Criterion-Bench: 3, Criterion-Argumente: `(Standard)`
- native CPU-Optimierung: False; Overflow-Checks aus: False; zusaetzliche Umgebung: -

**Warnungen zur Messumgebung:**
- Systemlast 3.77 bei 8 CPUs (>30 %): Messungen verrauscht
- Swap in Benutzung (651 MiB)

### Criterion: 266 Benchmarks, 15 mit Streuung > 10 % ueber die Laeufe

Die 25 langsamsten (Median je Lauf, dann Median ueber Laeufe). Vollstaendig: `bench_results.csv`.

| Crate | Benchmark | Median | min..max | CV % | Durchsatz |
|---|---|---:|---:|---:|---:|
| graph | binary_edge_regression/hyperedge_2ary_insert/n=100000_e=300000 | 6.28 s | 6.23 s..6.29 s | 0.5 | 4.78e+04 Elem/s |
| store | lsm_commit_probe/single_writer_1put_per_commit | 5.22 s | 5.2 s..5.26 s | 0.6 | - |
| bench | a_sequential_write_1m/Contextra-LSM/1000000 | 3.97 s | 3.9 s..4.51 s | 8.1 | 2.52e+05 Elem/s |
| bench | a_sequential_write_1m/redb/1000000 | 2.76 s | 2.73 s..3.12 s | 7.6 | 3.63e+05 Elem/s |
| graph | binary_edge_regression/binary_edge_insert/n=100000_e=300000 | 1.83 s | 1.83 s..1.85 s | 0.5 | 1.64e+05 Elem/s |
| vector | Partial_Rebuild_Recall_Regression_Curve/rebuild_region_recall_k10/10pct_deleted | 764 ms | 762 ms..766 ms | 0.3 | - |
| vector | Partial_Rebuild_Recall_Regression_Curve/rebuild_region_recall_k10/30pct_deleted | 665 ms | 663 ms..667 ms | 0.3 | - |
| store | sequential_write/contextra_store_sequential_write | 568 ms | 567 ms..570 ms | 0.3 | - |
| store | sequential_write/redb_sequential_write | 554 ms | 548 ms..554 ms | 0.6 | - |
| graph | binary_edge_regression/hyperedge_2ary_insert/n=20000_e=60000 | 485 ms | 480 ms..491 ms | 1.2 | 1.24e+05 Elem/s |
| vector | Partial_Rebuild_Recall_Regression_Curve/rebuild_region_recall_k10/50pct_deleted | 431 ms | 431 ms..434 ms | 0.4 | - |
| graph | binary_edge_regression/binary_edge_insert/n=20000_e=60000 | 235 ms | 225 ms..236 ms | 2.6 | 2.55e+05 Elem/s |
| bench | b_random_read_100k/Contextra-LSM/100000 | 175 ms | 174 ms..189 ms | 4.7 | 5.71e+05 Elem/s |
| bench | b_random_read_100k/redb/100000 | 131 ms | 127 ms..148 ms | 8.1 | 7.65e+05 Elem/s |
| store | mixed_workload/contextra_store_mixed_workload | 88.1 ms | 87.3 ms..88.6 ms | 0.8 | - |
| graph | binary_edge_regression/hyperedge_2ary_insert/n=5000_e=15000 | 73.1 ms | 72.9 ms..75.5 ms | 2.0 | 2.05e+05 Elem/s |
| graph | binary_edge_regression/binary_edge_insert/n=5000_e=15000 | 47.8 ms | 47.8 ms..48.1 ms | 0.3 | 3.14e+05 Elem/s |
| store | mixed_workload/redb_mixed_workload | 44.1 ms | 42.8 ms..44.4 ms | 1.9 | - |
| bench | c_mixed_50_50_10k/redb/10000 | 32.1 ms | 31.7 ms..33.2 ms | 2.3 | 3.11e+05 Elem/s |
| bench | c_mixed_50_50_10k/Contextra-LSM/10000 | 27.4 ms | 26.2 ms..32.6 ms | 11.9 | 3.65e+05 Elem/s |
| vector | Partial_Rebuild_Recall_Regression_Curve/rebuild_region_recall_k10/0pct_deleted | 23.1 ms | 23.1 ms..23.1 ms | 0.0 | - |
| rank | rank_fusion/rrf_fuse/8lists_10000docs | 22 ms | 21.5 ms..22.1 ms | 1.5 | - |
| crypto | aes_256_gcm_siv_decrypt/16777216 | 18.2 ms | 18.2 ms..18.3 ms | 0.3 | 879 MiB/s |
| crypto | aes_256_gcm_siv_encrypt/16777216 | 17.8 ms | 17.6 ms..18.5 ms | 2.5 | 899 MiB/s |
| store | MemTable Concurrent Puts/old_first_byte_sharding | 14.6 ms | 13.9 ms..14.6 ms | 2.7 | - |

Unruhigste Benchmarks (CV ueber Laeufe): Ergebnisse unter ca. diesem Rauschen sind nicht belastbar.

| Crate | Benchmark | CV % | min..max |
|---|---|---:|---:|
| types | budget_consume_then_available | 124.2 | 10.2 ns..92.2 ns |
| bench | e_recovery_time_1m/redb/1000000 | 118.4 | 185 us..1.44 ms |
| vector | Distances_dim_128/simd_auto_euclidean | 118.0 | 29.8 ns..222 ns |
| simd | distance_comparison/dot_product_u8_own_simd/128 | 117.2 | 13.6 ns..99.6 ns |
| vector | Distances_dim_1536/vector_trusted_cosine | 114.2 | 240 ns..1.69 us |
| vector | Distances_dim_1536/simd_auto_euclidean | 113.8 | 167 ns..1.13 us |
| vector | Distances_dim_768/vector_trusted_euclidean | 108.7 | 86.9 ns..531 ns |
| types | tombstone_make | 38.8 | 11.4 ns..21.8 ns |
| types | ids_tenant_ref_try_new_64b | 25.6 | 7.37 ns..12.4 ns |
| simd | distance_comparison/dot_product_f32_simsimd/1024 | 18.2 | 190 ns..259 ns |
| store | BlockCache_MultiThreaded_HotSet/readers_32_threads | 14.3 | 95.8 us..126 us |
| store | BlockCache_MultiThreaded_HotSet/readers_8_threads | 12.1 | 40.7 us..50.9 us |
| bench | c_mixed_50_50_10k/Contextra-LSM/10000 | 11.9 | 26.2 ms..32.6 ms |
| store | WAL_GroupCommit_Throughput/append_batch_concurrency/window_100us_producers_32 | 11.9 | 141 us..179 us |
| bench | e_recovery_time_1m/Contextra-LSM/1000000 | 10.3 | 2.8 ms..3.34 ms |

### Harness-Kennzahlen

**`harness_synthetic_genauigkeit`** (PASS)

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
| scenario_b_reranking.baseline_metrics.total_queries | 0 |
| scenario_b_reranking.baseline_metrics.recall_at_1 | 0.0 |
| scenario_b_reranking.baseline_metrics.recall_at_3 | 0.0 |
| scenario_b_reranking.baseline_metrics.recall_at_5 | 0.0 |
| scenario_b_reranking.baseline_metrics.mrr | 0.0 |

**`harness_scale__100000`** (FAIL)

| Kennzahl | Wert |
|---|---:|
| docs_requested | 100000 |
| aborted_at_docs | 0 |
| error | Error during insertion: Storage error: Memory budget exceeded (95%) |


### Ressourcenverbrauch je Schritt (Top 12 nach CPU-Zeit)

| Schritt | Wand s | CPU user s | CPU sys s | Spitzen-RSS MiB | Last vorher/nachher |
|---|---:|---:|---:|---:|---:|
| `bench__contextra-simd__simd_bench` | 2032.5 | 4923.8 | 10.3 | 495.1 | 2.96/3.32 |
| `bench__contextra-vector__distance_bench` | 1795.3 | 4199.0 | 7.8 | 496.3 | 3.56/2.66 |
| `test_release_workspace` | 3420.3 | 3423.1 | 133.0 | 1435.7 | 1.43/4.9 |
| `bench_build` | 3080.1 | 2974.8 | 78.6 | 1547.3 | 3.77/1.24 |
| `bench__contextra-store__wal_bench` | 582.1 | 1756.0 | 313.6 | 378.1 | 4.52/4.81 |
| `bench__contextra-graph__binary_edge_regression` | 925.5 | 1707.6 | 7.3 | 311.0 | 1.22/2.19 |
| `test__contextra-vector` | 333.2 | 1689.1 | 20.9 | 413.1 | 2.16/3.77 |
| `bench__contextra-bench__competitive_kv` | 1140.0 | 1634.1 | 48.0 | 1358.1 | 1.24/3.2 |
| `bench__contextra-rank__rank_bench` | 526.1 | 1132.9 | 29.3 | 499.3 | 3.2/2.96 |
| `bench__contextra-vector__partial_rebuild_recall_bench` | 961.5 | 1136.1 | 4.6 | 394.3 | 1.5/1.02 |
| `bench__contextra-checkpoint__checkpoint_bench` | 433.8 | 993.2 | 51.3 | 1637.5 | 3.2/3.63 |
| `bench__contextra-store__txn_bench` | 399.7 | 938.9 | 4.1 | 322.8 | 2.34/2.51 |

## Tests

5914 Einzeltests erfasst (`tests.csv`). Langsamste Test-Binaries:

| Crate | Binary | ok | rot | ignoriert | Sek |
|---|---|---:|---:|---:|---:|
| vector | contextra-vector::integration | 157 | 8 | 0 | 1738.625 |
| store | contextra-store::core | 359 | 0 | 0 | 215.999 |
| store | contextra-store::differential | 10 | 0 | 0 | 169.506 |
| text | contextra-text | 109 | 0 | 0 | 117.384 |
| store | contextra-store | 318 | 0 | 0 | 115.939 |
| text | contextra-text::integration | 120 | 0 | 0 | 88.709 |
| engine | contextra-engine | 152 | 0 | 0 | 65.323 |
| graph | contextra-graph | 169 | 0 | 0 | 55.482 |
| store | contextra-store::proc_resource_leaks | 2 | 0 | 0 | 55.224 |
| store | contextra-store::stress | 13 | 0 | 0 | 47.938 |
| test_release_workspace | tests/stress/main.rs | 13 | 0 | 4 | 47.26 |
| simd | contextra-simd::simd_cross_validation | 16 | 0 | 0 | 37.661 |
| store | contextra-store::txn | 74 | 0 | 0 | 35.589 |
| graph | contextra-graph::ppr_alloc | 1 | 0 | 0 | 28.23 |
| test_release_workspace | tests/integration.rs | 164 | 1 | 0 | 27.81 |

Ignorierte Tests insgesamt: 24.

## unsafe-Inventar gegen capabilities.toml

- `contextra-arch-tests`: 0 Zeilen, island=False, nicht in capabilities.toml
- `contextra-simd`: 335 Zeilen, island=True, ok
- `contextra-sys`: 18 Zeilen, island=True, ok

## Reife-Behauptung vs. Beleg (capabilities.toml gegen diesen Lauf)

| Crate | behauptet | Tests | Clippy | Urteil |
|---|---|---|---|---|
| `contextra` | stable | PASS | PASS | ok |
| `contextra-bench` | stable | PASS | PASS | ok |
| `contextra-checkpoint` | stable | PASS | PASS | ok |
| `contextra-cli` | alpha | PASS | PASS | ok |
| `contextra-crypto` | beta | PASS | PASS | ok |
| `contextra-e2e` | alpha | FAIL | PASS | - |
| `contextra-engine` | beta | PASS | PASS | ok |
| `contextra-graph` | stable | PASS | PASS | ok |
| `contextra-gui` | alpha | PASS | PASS | ok |
| `contextra-infer-http` | alpha | PASS | PASS | ok |
| `contextra-mcp` | beta | FAIL | PASS | **Behauptung ohne Beleg** |
| `contextra-ports` | stable | PASS | PASS | ok |
| `contextra-rank` | stable | PASS | PASS | ok |
| `contextra-simd` | beta | PASS | PASS | ok |
| `contextra-store` | beta | PASS | PASS | ok |
| `contextra-sync` | beta | PASS | PASS | ok |
| `contextra-sys` | stable | PASS | PASS | ok |
| `contextra-testkit` | stable | PASS | PASS | ok |
| `contextra-text` | beta | PASS | PASS | ok |
| `contextra-types` | stable | PASS | PASS | ok |
| `contextra-vector` | beta | FAIL | PASS | **Behauptung ohne Beleg** |

## Gemessener Recall (schlechteste zuerst)

| Schritt | Fall | k | Recall |
|---|---|---|---|
| bench__contextra-vector__audit_benchmarks | ef_search=8 | 10 | 1.0 |
| bench__contextra-vector__audit_benchmarks | ef_search=16 | 10 | 1.0 |
| bench__contextra-vector__audit_benchmarks | ef_search=32 | 10 | 1.0 |
| bench__contextra-vector__audit_benchmarks | ef_search=64 | 10 | 1.0 |
| bench__contextra-vector__audit_benchmarks | ef_search=128 | 10 | 1.0 |
| bench__contextra-vector__audit_benchmarks | ef_search=256 | 10 | 1.0 |

## Rote Tests (13)

| Schritt | Binary | Test | Meldung |
|---|---|---|---|
| test__contextra-e2e | contextra-e2e::e2e | e2e_0_ingest_search_delete_restart | Error: "contextra [\"ingest\", \"/home/freddy/Projekte/contextra/tests/e2e/../fixtures/e2e/text\"]: exit status: 2\nstderr: Nutzung: contextra gui [--data-dir <PFAD>] [--demo]\n        contextra mcp [ |
| test__contextra-e2e | contextra-e2e::e2e | e2e_3_kill_during_bulk_ingest | Error: "ingest scheitert vor dem Kill: exit status: 2" |
| test__contextra-mcp | contextra-mcp | prompt_injection::tests::test_detect_recursive_precomputed_patterns_performance | crates/contextra-mcp/src/prompt_injection/tests.rs:254:5: 1000 iterations of detection took excessively long (1.474913653s) / stack backtrace: |
| test__contextra-vector | contextra-vector::integration | deleted_nodes_lock_contention::proof_search_throughput_not_degraded_by_deletes | crates/contextra-vector/tests/deleted_nodes_lock_contention.rs:198:5: Search throughput degraded excessively by soft-deletes: ratio = 1.68 (expected <= 1.5) / stack backtrace: |
| test__contextra-vector | contextra-vector::integration | partial_rebuild_recall::test_partial_rebuild_improves_or_matches_recall_10_30_50_pct | TIMEOUT |
| test__contextra-vector | contextra-vector::integration | ram_reduction::test_ram_reduction_4x | TIMEOUT |
| test__contextra-vector | contextra-vector::integration | recall_vs_brute_force::recall_at_10_vs_brute_force_cosine | TIMEOUT |
| test__contextra-vector | contextra-vector::integration | recall_vs_brute_force::recall_at_10_vs_brute_force_dot_product | TIMEOUT |
| test__contextra-vector | contextra-vector::integration | recall_vs_brute_force::recall_at_10_vs_brute_force_euclidean | TIMEOUT |
| test__contextra-vector | contextra-vector::integration | recall_vs_brute_force::recall_at_1_vs_brute_force | TIMEOUT |
| test__contextra-vector | contextra-vector::integration | sq8_rerank_recall::test_sq8_rerank_recall_measurement | TIMEOUT |
| test_release_workspace | tests/differential/main.rs | redb_operation_sequence::differential_redb_under_memory_pressure_large_values |  |
| test_release_workspace | tests/integration.rs | deleted_nodes_lock_contention::proof_search_throughput_not_degraded_by_deletes |  |

## Alle Schritte

| Gruppe | Schritt | Status | Sek | CPU s | RSS MiB | Detail |
|---|---|---|---:|---:|---:|---|
| 0-basis | `toolchain_preflight` | PASS | 0.1 | 0.0 | 0.0 | cargo 1.89.0 (c24e10642 2025-06-23) \| Pin 1.89.0 |
| 0-basis | `toolchain_versionen` | INFO | 0.4 | 0.4 | 31.8 |  |
| 0-basis | `cargo_fetch` | PASS | 0.4 | 0.3 | 113.6 |  |
| 0-basis | `cargo_tree_duplicates` | INFO | 0.3 | 0.3 | 90.5 |  |
| 1-befunde | `befund_repo_huelle` | FAIL | 0.0 | 0.0 | 0.0 | 1 Befunde |
| 1-befunde | `befund_cfg_features_undefiniert` | FAIL | 0.1 | 0.0 | 0.0 | 1 Crates mit undefinierten Features |
| 1-befunde | `befund_default_members` | INFO | 0.0 | 0.0 | 0.0 | members=22 default-members=19; nicht in default-members: ['contextra-bench', 'contextra-e2e', 'contextra-infer-http'] |
| 1-befunde | `befund_maturity_claims` | INFO | 0.0 | 0.0 | 0.0 | stable=9 beta=8 Eintraege ohne Crate=0 |
| 1-befunde | `befund_zufall_zeit` | INFO | 0.6 | 0.0 | 0.0 | 8 Crates mit Zufalls-/Zeitquellen (inkl. Test-Module) |
| 1-befunde | `befund_bench_inventar` | INFO | 0.0 | 0.0 | 0.0 | 31 Bench-Ziele, 18 Fuzz-Ziele, 0 fehlende Dateien, 0 fehlende Criterion-Harnesses |
| 1-befunde | `befund_daten_verdrahtung` | PASS | 6.2 | 0.0 | 0.0 | alle Datensaetze referenziert |
| 1-befunde | `befund_profil` | INFO | 0.0 | 0.0 | 0.0 | overflow-checks=true im Release/Bench: Benchmarks messen mit Ueberlaufpruefung (Option --no-overflow-checks vergleicht) |
| 1-befunde | `inventar_loc` | INFO | 0.2 | 0.0 | 0.0 | src=134269 Zeilen in 530 Dateien; test/bench/fuzz=76363 Zeilen in 503 Dateien; 2 Crates mit Datei > 1500 Zeilen |
| 1-befunde | `unsafe_inventar` | PASS | 0.1 | 0.0 | 0.0 | keine Verstoesse |
| 2-statisch | `fmt_check` | PASS | 3.0 | 3.0 | 77.4 |  |
| 2-statisch | `check_alle_targets` | PASS | 66.5 | 65.0 | 621.6 | errors=0 |
| 2-statisch | `check_no_default_features` | PASS | 50.9 | 50.1 | 457.9 | errors=0 |
| 2-statisch | `doc` | FAIL | 15.8 | 15.4 | 421.7 |  |
| 2-statisch | `clippy__contextra` | PASS | 31.6 | 31.0 | 460.4 | errors=0 warnings=0 |
| 2-statisch | `clippy__contextra-arch-tests` | PASS | 5.1 | 4.9 | 219.7 | errors=0 warnings=0 |
| 2-statisch | `clippy__contextra-bench` | PASS | 32.7 | 32.3 | 461.6 | errors=0 warnings=0 |
| 2-statisch | `clippy__contextra-checkpoint` | PASS | 12.7 | 12.3 | 294.7 | errors=0 warnings=0 |
| 2-statisch | `clippy__contextra-cli` | PASS | 31.6 | 31.3 | 462.6 | errors=0 warnings=0 |
| 2-statisch | `clippy__contextra-crypto` | PASS | 10.6 | 10.3 | 234.3 | errors=0 warnings=0 |
| 2-statisch | `clippy__contextra-e2e` | PASS | 5.7 | 5.5 | 219.2 | errors=0 warnings=0 |
| 2-statisch | `clippy__contextra-engine` | PASS | 38.2 | 37.4 | 582.9 | errors=0 warnings=0 |
| 2-statisch | `clippy__contextra-graph` | PASS | 12.7 | 12.5 | 364.5 | errors=0 warnings=0 |
| 2-statisch | `clippy__contextra-gui` | PASS | 29.0 | 28.4 | 460.0 | errors=0 warnings=0 |
| 2-statisch | `clippy__contextra-infer-http` | PASS | 25.7 | 25.2 | 359.5 | errors=0 warnings=0 |
| 2-statisch | `clippy__contextra-mcp` | PASS | 31.0 | 30.6 | 462.6 | errors=0 warnings=0 |
| 2-statisch | `clippy__contextra-ports` | PASS | 9.8 | 9.4 | 250.3 | errors=0 warnings=0 |
| 2-statisch | `clippy__contextra-rank` | PASS | 8.0 | 7.8 | 221.6 | errors=0 warnings=0 |
| 2-statisch | `clippy__contextra-simd` | PASS | 28.6 | 28.2 | 366.9 | errors=0 warnings=0 |
| 2-statisch | `clippy__contextra-store` | PASS | 56.0 | 55.1 | 673.7 | errors=0 warnings=0 |
| 2-statisch | `clippy__contextra-sync` | PASS | 0.6 | 0.6 | 110.1 | errors=0 warnings=0 |
| 2-statisch | `clippy__contextra-sys` | PASS | 10.0 | 9.8 | 235.0 | errors=0 warnings=0 |
| 2-statisch | `clippy__contextra-testkit` | PASS | 7.9 | 7.7 | 257.0 | errors=0 warnings=0 |
| 2-statisch | `clippy__contextra-text` | PASS | 19.7 | 19.5 | 316.3 | errors=0 warnings=0 |
| 2-statisch | `clippy__contextra-types` | PASS | 13.4 | 13.2 | 298.3 | errors=0 warnings=0 |
| 2-statisch | `clippy__contextra-vector` | PASS | 16.3 | 16.0 | 308.4 | errors=0 warnings=0 |
| 2-statisch | `deny` | PASS | 1.5 | 2.3 | 149.8 |  |
| 2-statisch | `audit` | PASS | 3.0 | 3.9 | 114.6 |  |
| 2-statisch | `panic_flaeche_lib` | INFO | 42.4 | 41.9 | 494.5 | errors=0 warnings=0 |
| 3-tests | `test__contextra` | PASS | 127.8 | 122.0 | 765.0 | passed=40 failed=0 planned=40 |
| 3-tests | `test_doc__contextra` | PASS | 0.5 | 0.4 | 110.5 | passed=0 failed=0 ignored=2 binaries=1 \| KEINE TESTS AUSGEFUEHRT |
| 3-tests | `test__contextra-arch-tests` | PASS | 1.9 | 2.0 | 105.7 | passed=15 failed=0 planned=15 |
| 3-tests | `test_doc__contextra-arch-tests` | PASS | 0.4 | 0.3 | 80.3 | passed=0 failed=0 ignored=0 binaries=1 \| KEINE TESTS AUSGEFUEHRT |
| 3-tests | `test__contextra-bench` | PASS | 159.6 | 158.9 | 765.2 | passed=31 failed=0 planned=31 |
| 3-tests | `test_doc__contextra-bench` | PASS | 0.6 | 0.5 | 99.0 | passed=0 failed=0 ignored=0 binaries=1 \| KEINE TESTS AUSGEFUEHRT |
| 3-tests | `test__contextra-checkpoint` | PASS | 30.2 | 32.1 | 373.8 | passed=131 failed=0 planned=131 |
| 3-tests | `test_doc__contextra-checkpoint` | PASS | 0.5 | 0.4 | 113.6 | passed=0 failed=0 ignored=0 binaries=1 \| KEINE TESTS AUSGEFUEHRT |
| 3-tests | `test__contextra-cli` | PASS | 143.5 | 139.6 | 768.2 | passed=2 failed=0 planned=2 |
| 3-tests | `test_doc__contextra-cli` | PASS | 0.6 | 0.5 | 115.4 | passed=0 failed=0 ignored=0 binaries=1 \| KEINE TESTS AUSGEFUEHRT |
| 3-tests | `test__contextra-crypto` | PASS | 60.4 | 68.7 | 516.2 | passed=93 failed=0 planned=93 |
| 3-tests | `test_doc__contextra-crypto` | PASS | 2.1 | 2.1 | 92.5 | passed=0 failed=0 ignored=0 binaries=1 \| KEINE TESTS AUSGEFUEHRT |
| 3-tests | `test__contextra-e2e` | FAIL | 9.4 | 8.9 | 252.4 | passed=2 failed=2 planned=4 \| FAILED: contextra-e2e::e2e e2e_0_ingest_search_delete_restart, contextra-e2e::e2e e2e_3_kill_during_bulk_ingest |
| 3-tests | `test_doc__contextra-e2e` | PASS | 0.3 | 0.3 | 80.0 | passed=0 failed=0 ignored=0 binaries=1 \| KEINE TESTS AUSGEFUEHRT |
| 3-tests | `test__contextra-engine` | PASS | 206.6 | 269.0 | 895.6 | passed=265 failed=0 planned=265 |
| 3-tests | `test_doc__contextra-engine` | PASS | 3.1 | 2.9 | 184.8 | passed=0 failed=0 ignored=0 binaries=1 \| KEINE TESTS AUSGEFUEHRT |
| 3-tests | `test__contextra-graph` | PASS | 50.2 | 105.9 | 333.8 | passed=243 failed=0 planned=243 |
| 3-tests | `test_doc__contextra-graph` | PASS | 1.8 | 1.6 | 157.6 | passed=1 failed=0 ignored=0 binaries=1 |
| 3-tests | `test__contextra-gui` | PASS | 63.9 | 58.7 | 635.9 | passed=18 failed=0 planned=18 |
| 3-tests | `test_doc__contextra-gui` | PASS | 0.4 | 0.3 | 106.9 | passed=0 failed=0 ignored=0 binaries=1 \| KEINE TESTS AUSGEFUEHRT |
| 3-tests | `test__contextra-infer-http` | PASS | 89.1 | 88.5 | 514.1 | passed=124 failed=0 planned=124 |
| 3-tests | `test_doc__contextra-infer-http` | PASS | 0.6 | 0.6 | 135.5 | passed=0 failed=0 ignored=1 binaries=1 \| KEINE TESTS AUSGEFUEHRT |
| 3-tests | `test__contextra-mcp` | FAIL | 109.9 | 110.9 | 649.0 | passed=160 failed=1 planned=161 \| FAILED: contextra-mcp prompt_injection::tests::test_detect_recursive_precomputed_patterns_performance |
| 3-tests | `test_doc__contextra-mcp` | PASS | 0.6 | 0.5 | 126.5 | passed=0 failed=0 ignored=0 binaries=1 \| KEINE TESTS AUSGEFUEHRT |
| 3-tests | `test__contextra-ports` | PASS | 25.9 | 26.0 | 328.5 | passed=49 failed=0 planned=49 |
| 3-tests | `test_doc__contextra-ports` | PASS | 0.7 | 0.9 | 123.4 | passed=4 failed=0 ignored=0 binaries=1 |
| 3-tests | `test__contextra-rank` | PASS | 23.9 | 24.8 | 342.4 | passed=54 failed=0 planned=54 |
| 3-tests | `test_doc__contextra-rank` | PASS | 0.6 | 0.5 | 109.8 | passed=0 failed=0 ignored=0 binaries=1 \| KEINE TESTS AUSGEFUEHRT |
| 3-tests | `test__contextra-simd` | PASS | 46.5 | 91.8 | 378.0 | passed=101 failed=0 planned=101 |
| 3-tests | `test_doc__contextra-simd` | PASS | 0.7 | 0.9 | 104.9 | passed=2 failed=0 ignored=0 binaries=1 |
| 3-tests | `test__contextra-store` | PASS | 460.3 | 864.0 | 1088.6 | passed=849 failed=0 planned=849 |
| 3-tests | `test_doc__contextra-store` | PASS | 2.7 | 2.7 | 222.8 | passed=1 failed=0 ignored=0 binaries=1 |
| 3-tests | `test__contextra-sync` | PASS | 4.3 | 4.3 | 128.4 | passed=3 failed=0 planned=3 |
| 3-tests | `test_doc__contextra-sync` | PASS | 0.3 | 0.3 | 70.7 | passed=0 failed=0 ignored=0 binaries=1 \| KEINE TESTS AUSGEFUEHRT |
| 3-tests | `test__contextra-sys` | PASS | 33.3 | 32.8 | 516.4 | passed=31 failed=0 planned=31 |
| 3-tests | `test_doc__contextra-sys` | PASS | 2.3 | 2.2 | 86.7 | passed=1 failed=0 ignored=0 binaries=1 |
| 3-tests | `test__contextra-testkit` | PASS | 28.3 | 30.2 | 311.9 | passed=111 failed=0 planned=111 |
| 3-tests | `test_doc__contextra-testkit` | PASS | 0.5 | 0.4 | 113.5 | passed=0 failed=0 ignored=2 binaries=1 \| KEINE TESTS AUSGEFUEHRT |
| 3-tests | `test__contextra-text` | PASS | 105.1 | 251.4 | 498.8 | passed=229 failed=0 planned=229 |
| 3-tests | `test_doc__contextra-text` | PASS | 1.3 | 1.3 | 134.2 | passed=1 failed=0 ignored=0 binaries=1 |
| 3-tests | `test__contextra-types` | PASS | 32.7 | 36.1 | 341.4 | passed=198 failed=0 planned=198 |
| 3-tests | `test_doc__contextra-types` | PASS | 0.8 | 0.8 | 136.3 | passed=0 failed=0 ignored=0 binaries=1 \| KEINE TESTS AUSGEFUEHRT |
| 3-tests | `test__contextra-vector` | FAIL | 333.2 | 1710.0 | 413.1 | passed=249 failed=8 planned=257 \| FAILED: contextra-vector::integration deleted_nodes_lock_contention::proof_search_throughput_not_degraded_by_deletes, contextra-vector::integration partial_rebuild_recall::test_partial_rebuild_improves_or_matches_recall_10_30_50_pct, contextra-vector::integration ram_reduction::test_ram_reduction_4x, contextra-vector::integration recall_vs_brute_force::recall_at_10_vs_brute_force_cosine, contextra-vector::integration recall_vs_brute_force::recall_at_10_vs_brute_force_dot_product, contextra-vector::integration recall_vs_brute_force::recall_at_10_vs_brute_force_euclidean, contextra-vector::integration recall_vs_brute_force::recall_at_1_vs_brute_force, contextra-vector::integration sq8_rerank_recall::test_sq8_rerank_recall_measurement |
| 3-tests | `test_doc__contextra-vector` | PASS | 1.0 | 0.9 | 128.8 | passed=0 failed=0 ignored=0 binaries=1 \| KEINE TESTS AUSGEFUEHRT |
| 4-messung | `messhygiene` | INFO | 0.0 | 0.0 | 0.0 | Systemlast 3.77 bei 8 CPUs (>30 %): Messungen verrauscht; Swap in Benutzung (651 MiB) |
| 4-messung | `bench_build` | PASS | 3080.1 | 3053.4 | 1547.3 |  |
| 4-messung | `bench__contextra-bench__competitive_kv` | PASS | 1140.0 | 1682.1 | 1358.1 | 10 Benchmarks x 3 Lauf/Laeufe |
| 4-messung | `bench__contextra-checkpoint__checkpoint_bench` | PASS | 433.8 | 1044.5 | 1637.5 | 9 Benchmarks x 3 Lauf/Laeufe |
| 4-messung | `bench__contextra-crypto__crypto_benchmarks` | PASS | 440.2 | 879.4 | 508.9 | 10 Benchmarks x 3 Lauf/Laeufe |
| 4-messung | `bench__contextra-graph__csr_traversal_bench` | TIMEOUT | 3600.1 | 0.0 | 0.0 | >3600s je Lauf (zaehlt als rot)  9 Benchmarks x 3 Lauf/Laeufe |
| 4-messung | `bench__contextra-graph__binary_edge_regression` | PASS | 925.5 | 1714.9 | 311.0 | 16 Benchmarks x 3 Lauf/Laeufe |
| 4-messung | `bench__contextra-graph__hyperedge_insert_scaling` | PASS | 13.1 | 13.0 | 228.7 | 0 Benchmarks x 1 Lauf/Laeufe |
| 4-messung | `bench__contextra-infer-http__ollama_bench` | PASS | 224.3 | 391.9 | 508.7 | 3 Benchmarks x 3 Lauf/Laeufe |
| 4-messung | `bench__contextra-rank__rank_bench` | PASS | 526.1 | 1162.2 | 499.3 | 13 Benchmarks x 3 Lauf/Laeufe |
| 4-messung | `bench__contextra-simd__simd_bench` | PASS | 2032.5 | 4934.1 | 495.1 | 56 Benchmarks x 3 Lauf/Laeufe |
| 4-messung | `bench__contextra-store__sstable_bench` | PASS | 389.7 | 810.0 | 901.8 | 8 Benchmarks x 3 Lauf/Laeufe |
| 4-messung | `bench__contextra-store__memtable_bench` | PASS | 99.6 | 341.3 | 322.3 | 2 Benchmarks x 3 Lauf/Laeufe |
| 4-messung | `bench__contextra-store__wal_bench` | PASS | 582.1 | 2069.6 | 378.1 | 15 Benchmarks x 3 Lauf/Laeufe |
| 4-messung | `bench__contextra-store__lsm_concurrency_bench` | PASS | 299.8 | 803.1 | 538.2 | 5 Benchmarks x 3 Lauf/Laeufe |
| 4-messung | `bench__contextra-store__lsm_commit_probe_bench` | PASS | 255.2 | 109.1 | 537.6 | 1 Benchmarks x 3 Lauf/Laeufe |
| 4-messung | `bench__contextra-store__block_cache_bench` | PASS | 161.6 | 742.0 | 327.4 | 3 Benchmarks x 3 Lauf/Laeufe |
| 4-messung | `bench__contextra-store__redb_comparative_bench` | PASS | 904.8 | 614.5 | 571.0 | 8 Benchmarks x 3 Lauf/Laeufe |
| 4-messung | `bench__contextra-store__txn_bench` | PASS | 399.7 | 943.0 | 322.8 | 11 Benchmarks x 3 Lauf/Laeufe |
| 4-messung | `bench__contextra-sys__sys_bench` | FAIL | 110.7 | 134.8 | 504.3 | 2 Benchmarks x 3 Lauf/Laeufe |
| 4-messung | `bench__contextra-testkit__testkit_bench` | PASS | 104.1 | 255.8 | 285.3 | 2 Benchmarks x 3 Lauf/Laeufe |
| 4-messung | `bench__contextra-text__text_bench` | PASS | 394.8 | 805.6 | 508.3 | 9 Benchmarks x 3 Lauf/Laeufe |
| 4-messung | `bench__contextra-types__types_bench` | PASS | 246.8 | 665.5 | 500.6 | 6 Benchmarks x 3 Lauf/Laeufe |
| 4-messung | `bench__contextra-vector__distance_bench` | PASS | 1795.3 | 4206.8 | 496.3 | 48 Benchmarks x 3 Lauf/Laeufe |
| 4-messung | `bench__contextra-vector__sq8_bench` | PASS | 174.9 | 345.0 | 291.1 | 4 Benchmarks x 3 Lauf/Laeufe |
| 4-messung | `bench__contextra-vector__hnsw_bench` | FAIL | 50.8 | 51.0 | 335.2 | 0 Benchmarks x 3 Lauf/Laeufe |
| 4-messung | `bench__contextra-vector__hnsw_delete_search_bench` | PASS | 253.9 | 454.1 | 322.1 | 4 Benchmarks x 3 Lauf/Laeufe |
| 4-messung | `bench__contextra-vector__audit_benchmarks` | PASS | 129.4 | 173.5 | 272.9 | 0 Benchmarks x 1 Lauf/Laeufe |
| 4-messung | `bench__contextra-vector__partial_rebuild_recall_bench` | PASS | 961.5 | 1140.7 | 394.3 | 4 Benchmarks x 3 Lauf/Laeufe |
| 4-messung | `bench__contextra-vector__distance_nan_impact_bench` | PASS | 109.8 | 190.9 | 287.5 | 2 Benchmarks x 3 Lauf/Laeufe |
| 4-messung | `bench__contextra-vector__acorn_vs_post_filter` | PASS | 128.1 | 261.3 | 288.1 | 3 Benchmarks x 3 Lauf/Laeufe |
| 4-messung | `bench__contextra-vector__overfetch_selectivity` | PASS | 140.9 | 280.9 | 312.4 | 3 Benchmarks x 3 Lauf/Laeufe |
| 4-messung | `bench__contextra-vector__contention_bench` | PASS | 29.8 | 55.1 | 237.5 | 0 Benchmarks x 1 Lauf/Laeufe |
| 4-messung | `harness_build` | PASS | 323.4 | 321.9 | 900.1 | contextra-bench=8.19 MB, scale-100k=7.94 MB |
| 4-messung | `harness_synthetic_genauigkeit` | PASS | 0.3 | 0.2 | 64.1 | 2 Ergebnisdateien, 36 Kennzahlen; Szenario B uebersprungen |
| 4-messung | `harness_ann_ci_gate` | PASS | 87.2 | 86.8 | 64.1 |  |
| 4-messung | `harness_ann__10000x128` | SKIPPED | 0.0 | 0.0 | 0.0 | /home/freddy/Projekte/contextra/target/release/contextra-measure fehlt (additiver Bin: benchmarks/contextra-bench/src/bin/measure.rs + [[bin]]-Eintrag, siehe Anleitung) |
| 4-messung | `harness_ann__100000x128` | SKIPPED | 0.0 | 0.0 | 0.0 | /home/freddy/Projekte/contextra/target/release/contextra-measure fehlt (additiver Bin: benchmarks/contextra-bench/src/bin/measure.rs + [[bin]]-Eintrag, siehe Anleitung) |
| 4-messung | `harness_dataset__de_mini` | SKIPPED | 0.0 | 0.0 | 0.0 | /home/freddy/Projekte/contextra/target/release/contextra-measure fehlt (additiver Bin: benchmarks/contextra-bench/src/bin/measure.rs + [[bin]]-Eintrag, siehe Anleitung) |
| 4-messung | `harness_scale__100000` | FAIL | 159.0 | 39.8 | 3317.3 | 0 Intervalle, erreicht=None von 100000 |
| 5-tief | `fuzz__crypto__wal_hmac_chain_verify_fuzz` | PASS | 291.5 | 287.3 | 768.3 | execs=931673 cov=761 exec/s=7699 |
| 5-tief | `fuzz__graph__fuzz_graph_persist` | FAIL | 170.1 | 169.3 | 738.1 |  |
| 5-tief | `fuzz__mcp__fuzz_jsonrpc_parsing` | PASS | 551.0 | 546.7 | 1828.5 | execs=2562503 cov=1790 exec/s=21177 |
| 5-tief | `fuzz__mcp__fuzz_prompt_injection_guard` | PASS | 123.0 | 122.8 | 524.5 | execs=28275 cov=904 exec/s=233 |
| 5-tief | `fuzz__store__fuzz_compaction_interleave` | PASS | 411.1 | 414.3 | 1841.1 | execs=25175 cov=11591 exec/s=208 |
| 5-tief | `fuzz__store__fuzz_manifest_load` | PASS | 123.7 | 113.1 | 270.0 | execs=156596 cov=1715 exec/s=1294 |
| 5-tief | `fuzz__store__fuzz_memtable_concurrent` | PASS | 123.7 | 204.2 | 460.5 | execs=149388 cov=1266 exec/s=1234 |
| 5-tief | `fuzz__store__fuzz_recovery_arbitrary_state` | PASS | 159.5 | 150.9 | 1302.5 | execs=108921 cov=1692 exec/s=900 |
| 5-tief | `fuzz__store__fuzz_sstable_binary_search` | PASS | 122.7 | 122.2 | 493.0 | execs=5287310 cov=143 exec/s=43696 |
| 5-tief | `fuzz__store__fuzz_sstable_block_footer` | PASS | 122.4 | 122.0 | 489.3 | execs=9357790 cov=100 exec/s=77337 |
| 5-tief | `fuzz__store__fuzz_tenant_codec` | PASS | 122.3 | 121.9 | 519.3 | execs=20473081 cov=72 exec/s=169199 |
| 5-tief | `fuzz__store__fuzz_wal_replay` | PASS | 131.4 | 132.5 | 485.8 | execs=54865 cov=4581 exec/s=453 |
| 5-tief | `fuzz__store__wal_mutation_chaos` | PASS | 133.2 | 139.7 | 549.8 | execs=28650 cov=6122 exec/s=236 |
| 5-tief | `fuzz__store__wal_roundtrip` | PASS | 131.2 | 132.3 | 477.1 | execs=57214 cov=4450 exec/s=472 |
| 5-tief | `fuzz__text__fuzz_bm25_tokenize` | PASS | 309.6 | 307.9 | 635.8 | execs=482493 cov=1729 exec/s=3987 |
| 5-tief | `fuzz__text__fuzz_tokenizer_smoke` | PASS | 122.4 | 121.9 | 444.9 | execs=139610 cov=9152 exec/s=1153 |
| 5-tief | `fuzz__vector__fuzz_hnsw_persistence` | PASS | 315.7 | 317.1 | 820.5 | execs=8402 cov=2090 exec/s=68 |
| 5-tief | `fuzz__vector__hnsw_insert_search` | PASS | 127.3 | 130.5 | 550.8 | execs=729 cov=1005 exec/s=5 |
| 5-tief | `mutation` | FAIL | 13.4 | 11.0 | 81.6 |  |
| 5-tief | `loom__crypto` | PASS | 177.1 | 173.9 | 503.0 |  |
| 5-tief | `loom__engine` | PASS | 359.6 | 357.3 | 1486.1 |  |
| 5-tief | `loom__store` | PASS | 232.1 | 230.9 | 504.9 |  |
| 5-tief | `loom__sync` | PASS | 45.7 | 45.5 | 330.8 |  |
| 5-tief | `loom__testkit` | PASS | 95.5 | 95.2 | 504.6 |  |
| 5-tief | `loom__vector` | PASS | 79.2 | 79.1 | 493.2 |  |
| 5-tief | `miri__simd` | PASS | 83.5 | 82.2 | 415.7 |  |
| 5-tief | `asan__simd` | FAIL | 182.7 | 246.2 | 1092.2 |  |
| 5-tief | `miri__sys` | FAIL | 53.1 | 53.1 | 419.3 |  |
| 5-tief | `asan__sys` | PASS | 87.7 | 88.4 | 816.7 |  |
| 5-tief | `test_release_workspace` | FAIL | 3420.3 | 3556.1 | 1435.7 | passed=2905 failed=2 ignored=19 binaries=105 \| FAILED: deleted_nodes_lock_contention::proof_search_throughput_not_degraded_by_deletes, redb_operation_sequence::differential_redb_under_memory_pressure_large_values |
| 5-tief | `coverage` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | nicht ausgefuehrt (Ctrl-C) |
