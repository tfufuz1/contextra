# Contextra Benchmark und Belastungstest

- Commit `f9e595156` (2026-12-17 17:01:24 +0100), Branch `main`, ungespeicherte Aenderungen: False, Cargo.lock `ed03967644cd`, reproduzierbar: ja
- Start 2026-12-17T16:43:44+00:00, Dauer 515.7 min, Profil `laptop`, Wiederholungen je Bench 3 (adaptiv bis 5 bei CV > 30 %)
- Host: Linux-7.3.3-1-liquorix-amd64-x86_64-with-glibc2.41 | 8 CPUs | 9 GiB RAM
- CPU: AMD Ryzen 5 3500U with Radeon Vega Mobile Gfx
- Toolchain: rustc 1.89.0 (29483883e 2025-08-04)
- Messverzeichnis: `<REPO>/evidence/bench-20261217T164344Z-f9e595156/tmp`, fsync wirksam: True
- native: False, Overflow-Checks aus: False, tune: False

## Gesamt

- **FAIL**: 50
- **TIMEOUT**: 1
- **PARTIAL**: 1
- **INFO**: 1
- **PASS**: 233

## Messqualitaet (bench/harness)

- **CLEAN** (25): `bench__bench__engine_core_bench`, `bench__crypto__crypto_benchmarks`, `bench__graph__csr_traversal_bench`, `bench__infer-http__ollama_bench`, `bench__ingest__bm_ingest`, `bench__store__lsm_commit_probe_bench`, `bench__store__memtable_bench`, `bench__store__sstable_bench`, `bench__store__txn_bench`, `bench__store__wal_bench`, `bench__sys__sys_bench`, `bench__testkit__testkit_bench`, `bench__text__text_bench`, `bench__types__types_bench`, `bench__vector__acorn_vs_post_filter`, `bench__vector__distance_nan_impact_bench`, `bench__vector__hnsw_bench`, `bench__vector__sq8_bench`, `harness_synthetisch`, `harness_bm25_de_mini`, `harness_ann_synthetisch`, `harness_scale__2000`, `harness_scale__30000`, `harness_r1_measure`, `harness_r1_measure_wal_rest`
- **DEGRADED** (8): `bench__graph__binary_edge_regression`, `bench__simd__simd_bench`, `bench__store__block_cache_bench`, `bench__store__lsm_concurrency_bench`, `bench__store__redb_comparative_bench`, `bench__vector__distance_bench`, `harness_scale__10000`, `harness_storebench`
- **INVALID** (1): `bench__bench__competitive_kv`

**Warnungen zur Messumgebung:**
- Swap belegt (750 MiB), aber ruhend (0 Seiten I/O -> kein Messabbruch)
- RLIMIT_MEMLOCK hard=8192 KiB: mlock(FailClosed) in sys_bench/Compliance-Profil scheitert wahrscheinlich (limits.conf / `ulimit -Hl unlimited`)

## Rote Schritte, Abbrueche und Luecken

| Schritt | Status | Sek | Detail | Log |
|---|---|---|---|---|
| `clippy` | FAIL | 511.2 | 21/22 Crates gruen; rot: text(3) | `logs/033_clippy.log` |
| `stress__engine__par_1` | FAIL | 54.2 | 146 Tests (par#1), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] | `logs/057_stress__engine__par_1.log` |
| `stress__engine__t1_2` | FAIL | 90.7 | 146 Tests (t1#2), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] | `logs/058_stress__engine__t1_2.log` |
| `stress__engine__t2n_3` | FAIL | 54.3 | 146 Tests (t2n#3), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] | `logs/059_stress__engine__t2n_3.log` |
| `stress__engine__par_4` | FAIL | 50.3 | 146 Tests (par#4), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] | `logs/060_stress__engine__par_4.log` |
| `stress__engine__t1_5` | FAIL | 92.6 | 146 Tests (t1#5), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] | `logs/061_stress__engine__t1_5.log` |
| `stress__engine__t2n_6` | FAIL | 55.5 | 146 Tests (t2n#6), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] | `logs/062_stress__engine__t2n_6.log` |
| `stress__vector__par_1` | FAIL | 138.9 | 188 Tests (par#1), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build], 1 Waermepause(n): Zeitgrenzen in Tests nicht wertbar | `logs/065_stress__vector__par_1.log` |
| `stress__vector__t1_2` | FAIL | 180.9 | 188 Tests (t1#2), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] | `logs/066_stress__vector__t1_2.log` |
| `stress__vector__t2n_3` | FAIL | 133.4 | 188 Tests (t2n#3), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] | `logs/067_stress__vector__t2n_3.log` |
| `stress__vector__par_4` | FAIL | 131.9 | 188 Tests (par#4), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] | `logs/068_stress__vector__par_4.log` |
| `stress__vector__t1_5` | FAIL | 178.3 | 188 Tests (t1#5), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] | `logs/069_stress__vector__t1_5.log` |
| `stress__vector__t2n_6` | FAIL | 133.3 | 188 Tests (t2n#6), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] | `logs/070_stress__vector__t2n_6.log` |
| `stress__simd__t1_2` | FAIL | 2.4 | 94 Tests (t1#2), 1 rot, 1 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] | `logs/074_stress__simd__t1_2.log` |
| `stress__simd__t2n_3` | FAIL | 1.5 | 94 Tests (t2n#3), 1 rot, 1 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] | `logs/075_stress__simd__t2n_3.log` |
| `stress__simd__par_4` | FAIL | 1.4 | 94 Tests (par#4), 1 rot, 1 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] | `logs/076_stress__simd__par_4.log` |
| `stress__simd__t1_5` | FAIL | 2.4 | 94 Tests (t1#5), 1 rot, 1 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] | `logs/077_stress__simd__t1_5.log` |
| `stress__simd__t2n_6` | FAIL | 1.5 | 94 Tests (t2n#6), 1 rot, 1 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] | `logs/078_stress__simd__t2n_6.log` |
| `stress__contextra__par_1` | FAIL | 35.2 | 45 Tests (par#1), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] | `logs/157_stress__contextra__par_1.log` |
| `stress__adapt__par_1` | FAIL | 0.8 | 0 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] | `logs/162_stress__adapt__par_1.log` |
| `stress__adapt__t1_2` | FAIL | 0.8 | 0 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] | `logs/163_stress__adapt__t1_2.log` |
| `stress__adapt__t2n_3` | FAIL | 0.8 | 0 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] | `logs/164_stress__adapt__t2n_3.log` |
| `stress__bench__par_1` | FAIL | 5.3 | 41 Tests (par#1), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] | `logs/172_stress__bench__par_1.log` |
| `stress__bench__t1_2` | FAIL | 9.2 | 41 Tests (t1#2), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] | `logs/173_stress__bench__t1_2.log` |
| `stress__bench__t2n_3` | FAIL | 5.6 | 41 Tests (t2n#3), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] | `logs/174_stress__bench__t2n_3.log` |
| `stress__e2e__par_1` | FAIL | 19.9 | 7 Tests (par#1), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] | `logs/182_stress__e2e__par_1.log` |
| `stress__e2e__t1_2` | FAIL | 29.5 | 7 Tests (t1#2), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] | `logs/183_stress__e2e__t1_2.log` |
| `stress__e2e__t2n_3` | FAIL | 19.5 | 7 Tests (t2n#3), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] | `logs/184_stress__e2e__t2n_3.log` |
| `bench__bench__competitive_kv` | FAIL | 2380.9 | 12 Benchmarks x 3 Lauf/Laeufe (12 Einheiten, benchmark) \| INVALID: aktives Swap-Thrashing waehrend Messung (8589 Seiten) | `logs/191_bench__bench__competitive_kv.log` |
| `bench__graph__csr_traversal_bench` | FAIL | 0.6 | rc=101 (0 Benchmarks gesichert) | `logs/195_bench__graph__csr_traversal_bench.log` |
| `harness_scale__2000` | FAIL | 8.7 | rc=1 2 Intervalle, erreicht=2000 \| Reopen-Messung fehlt | `logs/221_harness_scale__2000.log` |
| `harness_scale__10000` | FAIL | 37.0 | rc=1 5 Intervalle, erreicht=10000 \| Reopen-Messung fehlt | `logs/222_harness_scale__10000.log` |
| `harness_scale__30000` | FAIL | 259.4 | rc=1 3 Intervalle, erreicht=30000 \| Reopen-Messung fehlt | `logs/223_harness_scale__30000.log` |
| `loom__store` | FAIL | 203.3 | ATTRAPPE: 15 Loom-Tests gruen, pruefen aber nicht den Produktionscode: loom_gate: definiert Mock-/Model-Struktur statt echter Typen | `logs/229_loom__store.log` |
| `loom__testkit` | FAIL | 130.5 | ATTRAPPE: 8 Loom-Tests gruen, pruefen aber nicht den Produktionscode: loom_erasure: importiert keinen Produktionscode (contextra_testkit) | `logs/230_loom__testkit.log` |
| `san__asan__simd` | FAIL | 91.0 | test:kernel_ulp_randlaengen: error: test failed, to rerun pass `-p contextra-simd --test kernel_ulp_randlaengen` \| error: 1 target failed: (0 ok)  | `logs/239_san__asan__simd.log` |
| `san__asan__store` | FAIL | 1045.5 | test:differential: error: test failed, to rerun pass `-p contextra-store --test differential` \| error: 1 target failed: (9 ok)  | `logs/240_san__asan__store.log` |
| `san__asan__vector` | FAIL | 241.3 | test:integration: error: test failed, to rerun pass `-p contextra-vector --test integration` \| error: 1 target failed: (61 ok)  | `logs/242_san__asan__vector.log` |
| `san__tsan__engine` | FAIL | 286.2 | lib: error: test failed, to rerun pass `-p contextra-engine --lib` \| error: 1 target failed: (47 ok)  | `logs/243_san__tsan__engine.log` |
| `san__tsan__store` | FAIL | 1940.4 | test:stress: error: profile `b01ac59838ebdade` is not defined \| error: test failed, to rerun pass `-p contextra-store --test stress` \| error: 1 target failed: (10 ok)  | `logs/245_san__tsan__store.log` |
| `san__tsan__vector` | FAIL | 509.3 | test:integration: error: test failed, to rerun pass `-p contextra-vector --test integration` \| error: 1 target failed: (61 ok)  | `logs/246_san__tsan__vector.log` |
| `fuzz__ingest__fuzz_detect` | FAIL | 0.2 | rc=1 | `logs/250_fuzz__ingest__fuzz_detect.log` |
| `fuzz__ingest__fuzz_docx` | FAIL | 0.2 | rc=1 | `logs/251_fuzz__ingest__fuzz_docx.log` |
| `fuzz__ingest__fuzz_email` | FAIL | 0.2 | rc=1 | `logs/252_fuzz__ingest__fuzz_email.log` |
| `fuzz__ingest__fuzz_pdf` | FAIL | 0.2 | rc=1 | `logs/253_fuzz__ingest__fuzz_pdf.log` |
| `fuzz__ingest__fuzz_pipeline` | FAIL | 0.2 | rc=1 | `logs/254_fuzz__ingest__fuzz_pipeline.log` |
| `fuzz__ingest__fuzz_safe_archive` | FAIL | 0.2 | rc=1 | `logs/255_fuzz__ingest__fuzz_safe_archive.log` |
| `fuzz__ingest__fuzz_safe_xml` | FAIL | 0.2 | rc=1 | `logs/256_fuzz__ingest__fuzz_safe_xml.log` |
| `fuzz__ingest__fuzz_text` | FAIL | 0.2 | rc=1 | `logs/257_fuzz__ingest__fuzz_text.log` |
| `e2e_acceptance` | FAIL | 28.8 | error: test failed, to rerun pass `-p contextra-e2e --test e2e` | `logs/285_e2e_acceptance.log` |
| `miri__store__sb` | TIMEOUT | 1199.3 | Zeitlimit 20 min, 0 Tests ok, 19 ausgelassen (Iterationen per cfg!(miri) kuerzen) | `logs/235_miri__store__sb.log` |
| `miri__store__tb` | PARTIAL | 1199.7 | Zeitlimit 20 min, 5 Tests ok, 2 ausgelassen (Iterationen per cfg!(miri) kuerzen) | `logs/236_miri__store__tb.log` |

## Abdeckungsmatrix (schlechtester Status je Crate; `-` = kein Schritt geplant = Evidenzluecke)

| Crate | stress | loom | miri | asan | tsan | fuzz |
|---|---|---|---|---|---|---|
| adapt | FAIL | - | - | - | - | - |
| arch-tests | PASS | - | - | - | - | - |
| bench | FAIL | - | - | - | - | - |
| checkpoint | PASS | - | - | - | - | - |
| cli | PASS | - | - | - | - | - |
| contextra | FAIL | - | - | - | - | - |
| crypto | PASS | - | - | - | - | PASS |
| e2e | FAIL | - | - | - | - | - |
| engine | FAIL | PASS | - | - | FAIL | - |
| graph | PASS | - | - | - | PASS | PASS |
| infer-http | PASS | - | - | - | - | - |
| ingest | PASS | - | - | - | - | FAIL |
| mcp | PASS | - | - | - | - | PASS |
| ports | PASS | - | - | - | - | - |
| simd | FAIL | - | PASS | FAIL | - | - |
| store | PASS | FAIL | TIMEOUT | FAIL | FAIL | PASS |
| storebench | PASS | - | - | - | - | - |
| sys | PASS | - | PASS | PASS | - | - |
| testkit | PASS | FAIL | - | - | - | - |
| text | PASS | - | - | - | - | PASS |
| types | PASS | - | - | - | - | PASS |
| vector | FAIL | PASS | - | FAIL | FAIL | PASS |

Crates mit `unsafe` (Anzahl) und Miri-Abdeckung: simd=320, sys=44

## Criterion: 240 Benchmarks, 9 mit CV > 10 %, 1 NICHT BELASTBAR (CV > 30 % bzw. Einzellauf)

Kennzahl ist der Median der Lauf-Mediane (robust gegen Ausreisser), dazu Min..Max und MAD. Die 30 langsamsten; vollstaendig in `bench_results.csv`, jede Wiederholung in `bench_runs.csv`.

| Crate | Benchmark | Median | min..max | MAD | CV % | Durchsatz | Hinweise |
|---|---|---:|---:|---:|---:|---:|---|
| bench | a_sequential_write_1m/Contextra-LSM/1000000 | 7.42 s | 7.39 s..7.51 s | 25.2 ms | 0.9 | 1.35e+05 Elem/s | UNGUELTIG: Messbedingungen |
| bench | a_sequential_write_1m/redb/1000000 | 6.8 s | 6.74 s..6.85 s | 46.3 ms | 0.8 | 1.47e+05 Elem/s | UNGUELTIG: Messbedingungen |
| graph | binary_edge_regression/binary_edge_insert/n=100000_e=300000 | 3.35 s | 3.35 s..3.36 s | 594 us | 0.2 | 8.94e+04 Elem/s | DEGRADED: Drosselung/Swap/Last waehrend der Messung |
| store | lsm_commit_probe/single_writer_1put_per_commit | 2.43 s | 2.28 s..2.51 s | 81.5 ms | 5.0 | - |  |
| graph | binary_edge_regression/binary_edge_insert_batch1000/n=100000_e=300000 | 1.45 s | 1.45 s..1.46 s | 1.23 ms | 0.2 | 2.07e+05 Elem/s | DEGRADED: Drosselung/Swap/Last waehrend der Messung |
| bench | c_mixed_50_50_10k/redb/10000 | 798 ms | 754 ms..919 ms | 44 ms | 10.3 | 1.25e+04 Elem/s | UNGUELTIG: Messbedingungen |
| store | sequential_write/redb_sequential_write | 587 ms | 586 ms..598 ms | 348 us | 1.2 | - | DEGRADED: Drosselung/Swap/Last waehrend der Messung |
| graph | binary_edge_regression/binary_edge_insert/n=20000_e=60000 | 457 ms | 456 ms..458 ms | 672 us | 0.2 | 1.31e+05 Elem/s | DEGRADED: Drosselung/Swap/Last waehrend der Messung |
| store | sequential_write/contextra_store_sequential_write | 437 ms | 415 ms..441 ms | 3.83 ms | 3.3 | - | DEGRADED: Drosselung/Swap/Last waehrend der Messung |
| bench | c_mixed_50_50_10k/Contextra-LSM/10000 | 314 ms | 305 ms..322 ms | 8.51 ms | 2.8 | 3.19e+04 Elem/s | UNGUELTIG: Messbedingungen |
| crypto | argon2id_derive/default_64mib_t3_p1 | 297 ms | 296 ms..297 ms | 165 us | 0.1 | - |  |
| bench | b_random_read_100k/Contextra-LSM/100000 | 295 ms | 291 ms..300 ms | 4.43 ms | 1.5 | 3.39e+05 Elem/s | UNGUELTIG: Messbedingungen |
| bench | b_random_read_100k/redb/100000 | 180 ms | 180 ms..181 ms | 201 us | 0.3 | 5.55e+05 Elem/s | UNGUELTIG: Messbedingungen |
| graph | binary_edge_regression/binary_edge_insert_batch1000/n=20000_e=60000 | 149 ms | 148 ms..150 ms | 836 us | 0.7 | 4.04e+05 Elem/s | DEGRADED: Drosselung/Swap/Last waehrend der Messung |
| graph | binary_edge_regression/binary_edge_insert/n=5000_e=15000 | 89.1 ms | 89.1 ms..89.4 ms | 23.3 us | 0.1 | 1.68e+05 Elem/s | DEGRADED: Drosselung/Swap/Last waehrend der Messung |
| store | E_ST1_Flush_Latency/merge_paused | 73.9 ms | 65.4 ms..79.1 ms | 5.21 ms | 9.5 | - |  |
| store | E_ST1_Flush_Latency/with_merge_job | 67.8 ms | 65.7 ms..69.5 ms | 1.7 ms | 2.8 | - |  |
| bench | e_recovery_time_1m/Contextra-LSM_unclean_wal_rest/1000000 | 43.7 ms | 42.9 ms..44.3 ms | 659 us | 1.6 | 2.29e+07 Elem/s | UNGUELTIG: Messbedingungen |
| store | mixed_workload/redb_mixed_workload | 41.8 ms | 40.9 ms..43.5 ms | 957 us | 3.1 | - | DEGRADED: Drosselung/Swap/Last waehrend der Messung |
| store | mixed_workload/contextra_store_mixed_workload | 41.3 ms | 37.8 ms..43.7 ms | 2.43 ms | 7.3 | - | DEGRADED: Drosselung/Swap/Last waehrend der Messung |
| crypto | aes_256_gcm_siv_encrypt/16777216 | 25.1 ms | 25.1 ms..25.2 ms | 6.07 us | 0.1 | 637 MiB/s |  |
| crypto | aes_256_gcm_siv_decrypt/16777216 | 24.9 ms | 24.9 ms..25 ms | 25.1 us | 0.1 | 641 MiB/s |  |
| store | sstable_build/streaming_build/5000 | 17.9 ms | 16.6 ms..18 ms | 119 us | 4.5 | 26.7 MiB/s |  |
| graph | binary_edge_regression/binary_edge_insert_batch1000/n=5000_e=15000 | 16.9 ms | 16.8 ms..17 ms | 79 us | 0.6 | 8.87e+05 Elem/s | DEGRADED: Drosselung/Swap/Last waehrend der Messung |
| store | MemTable Concurrent Puts/old_first_byte_sharding | 15.8 ms | 15.7 ms..15.8 ms | 11.7 us | 0.3 | - |  |
| bench | engine_open/reopen_2k_chunks | 15.5 ms | 15.5 ms..15.9 ms | 22.6 us | 1.3 | - |  |
| store | lsm_open_close | 15 ms | 14.9 ms..16.1 ms | 163 us | 4.2 | - | DEGRADED: Drosselung/Swap/Last waehrend der Messung |
| graph | binary_edge_regression/binary_edge_insert/n=1000_e=3000 | 12.5 ms | 12.5 ms..12.6 ms | 15.2 us | 0.2 | 2.39e+05 Elem/s | DEGRADED: Drosselung/Swap/Last waehrend der Messung |
| store | MFW5_Commit_Throughput/concurrent_commits/32 | 11.3 ms | 11.1 ms..11.4 ms | 92.4 us | 1.3 | 2.84e+03 Elem/s |  |
| text | inverted_index_insert_commit_200_docs | 10.2 ms | 10.2 ms..10.3 ms | 7.51 us | 0.1 | - |  |

## Harness-Kennzahlen

**`harness_synthetisch`** (PASS)

| Kennzahl | Wert |
|---|---:|
| last_je_cpu_vor | 0.24 |
| swap_mb_vor | 801 |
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
| last_je_cpu_vor | 0.24 |
| swap_mb_vor | 801 |
| num_docs | 200 |
| num_queries | 50 |
| ndcg_at_10 | 1.0 |
| recall_at_10 | 1.0 |
| map_at_100 | 1.0 |
| latency_p50_ms | 0.13 |
| latency_p99_ms | 1.2 |

**`harness_ann_synthetisch`** (PASS)

| Kennzahl | Wert |
|---|---:|
| last_je_cpu_vor | 0.24 |
| swap_mb_vor | 801 |
| max_recall_at_10 | 0.9515 |
| qps_at_recall_0_90 | 416.7 |
| qps_at_recall_0_95 | 416.7 |
| recall_at_10_ef_10 | 0.324 |
| qps_ef_10 | 4795.3 |
| recall_at_10_ef_50 | 0.5395 |
| qps_ef_50 | 2325.9 |
| recall_at_10_ef_100 | 0.721 |
| qps_ef_100 | 1315.0 |
| recall_at_10_ef_200 | 0.8745 |
| qps_ef_200 | 722.6 |
| recall_at_10_ef_400 | 0.9515 |
| qps_ef_400 | 416.7 |
| p50_latency_ms | 0.754 |
| p99_latency_ms | 2.445 |

**`harness_scale__2000`** (FAIL)

| Kennzahl | Wert |
|---|---:|
| last_je_cpu_vor | 0.17 |
| swap_mb_vor | 801 |
| docs_reached | 2000 |
| insert_rate_last | 428.626071843733 |
| search_p50_ns_last | 301736 |
| search_p99_ns_last | 336080 |
| rss_mb_last | 13.9 |
| recall_at_10_last | 1.0 |
| settle_secs_last | 0.0004691 |
| hybrid_p50_ns_last | 647935 |
| hybrid_p99_ns_last | 830977 |
| pss_anon_mb_last | 7.5 |
| write_amplification_last | 116.962 |

**`harness_scale__10000`** (FAIL)

| Kennzahl | Wert |
|---|---:|
| last_je_cpu_vor | 0.17 |
| swap_mb_vor | 801 |
| docs_reached | 10000 |
| insert_rate_last | 437.30657119972096 |
| search_p50_ns_last | 934783 |
| search_p99_ns_last | 1010744 |
| rss_mb_last | 38.7 |
| recall_at_10_last | 1.0 |
| settle_secs_last | 0.001188959 |
| hybrid_p50_ns_last | 2323075 |
| hybrid_p99_ns_last | 2418133 |
| pss_anon_mb_last | 32.2 |
| write_amplification_last | 110.361 |

**`harness_scale__30000`** (FAIL)

| Kennzahl | Wert |
|---|---:|
| last_je_cpu_vor | 0.15 |
| swap_mb_vor | 801 |
| docs_reached | 30000 |
| insert_rate_last | 434.2874911409711 |
| search_p50_ns_last | 6148546 |
| search_p99_ns_last | 6883063 |
| rss_mb_last | 131.4 |
| recall_at_10_last | 1.0 |
| settle_secs_last | 105.855055819 |
| hybrid_p50_ns_last | 6012621 |
| hybrid_p99_ns_last | 6406941 |
| pss_anon_mb_last | 125.0 |
| write_amplification_last | 115.901 |

**`harness_r1_measure`** (PASS)

| Kennzahl | Wert |
|---|---:|
| last_je_cpu_vor | 0.13 |
| swap_mb_vor | 801 |
| rss_nach_oeffnen | 62.754 |
| rss_nach_ingest | 50.086 |
| rss_nach_abfragen | 63.902 |
| rss_spitze_vmhwm | 65.602 |
| kaltstart_bis_erste_suche | 0.307 |
| oeffnen_ms | 301.197 |
| oeffnen_engine_ms | 301.172 |
| erste_suche_ms | 3.906 |
| write_amplification | 38.781 |
| space_amplification | 1.562 |
| bm25_p50 | 0.416 |
| bm25_p95 | 3.587 |
| top1_nutzlast_median | 398.0 |
| top1_trefferquote | 1.0 |
| recall_at_10 | 1.0 |
| pss_anon_nach_oeffnen | 56.633 |

**`harness_r1_measure_wal_rest`** (PASS)

| Kennzahl | Wert |
|---|---:|
| last_je_cpu_vor | 0.13 |
| swap_mb_vor | 801 |
| rss_nach_oeffnen | 64.496 |
| rss_nach_ingest | 49.789 |
| rss_nach_abfragen | 65.078 |
| rss_spitze_vmhwm | 66.172 |
| kaltstart_bis_erste_suche | 2.763 |
| oeffnen_ms | 2758.121 |
| oeffnen_engine_ms | 2758.105 |
| erste_suche_ms | 2.489 |
| write_amplification | 37.217 |
| space_amplification | 1.177 |
| bm25_p50 | 0.411 |
| bm25_p95 | 2.071 |
| top1_nutzlast_median | 398.0 |
| top1_trefferquote | 1.0 |
| recall_at_10 | 1.0 |
| pss_anon_nach_oeffnen | 58.406 |

**`harness_storebench`** (PASS)

| Kennzahl | Wert |
|---|---:|
| last_je_cpu_vor | 0.21 |
| swap_mb_vor | 804 |
| build_commits_per_sec | 315.3 |
| cold_start_total_ms | 490.637 |
| search_1t_p50_ms | 3.221 |
| write_docs_per_sec | 352.492 |
| erasure_hits | 0.0 |
| load_overloaded | 0 |
| load_p99_9_ms | 7.022 |
| load_over_30ms | 0 |
| load_write_docs_per_sec | 25.0 |
| crash_acked | 4788 |
| crash_lost | 0 |
| crash_partial | 0 |
| crash_open_failures | 0 |
| repeats | 3 |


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
| harness_scale__10000 | 2000 | 331.3 | 303 us | 341 us | 371 us | 13.7 | 1.0 | 643 us | 830 us |
| harness_scale__10000 | 4000 | 317.5 | 537 us | 575 us | 606 us | 20.0 | 1.0 | 1.23 ms | 1.57 ms |
| harness_scale__10000 | 6000 | 421.4 | 672 us | 759 us | 787 us | 26.3 | 1.0 | 1.32 ms | 1.61 ms |
| harness_scale__10000 | 8000 | 330.6 | 800 us | 873 us | 911 us | 32.5 | 1.0 | 1.66 ms | 2.01 ms |
| harness_scale__10000 | 10000 | 437.3 | 935 us | 1 ms | 1.01 ms | 38.7 | 1.0 | 2.32 ms | 2.42 ms |
| harness_scale__2000 | 1000 | 450.7 | 188 us | 209 us | 322 us | 10.7 | 1.0 | 353 us | 445 us |
| harness_scale__2000 | 2000 | 428.6 | 302 us | 324 us | 336 us | 13.9 | 1.0 | 648 us | 831 us |
| harness_scale__30000 | 10000 | 373.5 | 948 us | 989 us | 1.03 ms | 37.5 | 1.0 | 2.02 ms | 2.46 ms |
| harness_scale__30000 | 20000 | 416.0 | 1.7 ms | 1.81 ms | 1.87 ms | 83.8 | 1.0 | 4.2 ms | 4.67 ms |
| harness_scale__30000 | 30000 | 434.3 | 6.15 ms | 6.43 ms | 6.88 ms | 131.4 | 1.0 | 6.01 ms | 6.41 ms |

## Stress / Belastungstests (Release, mehrere Laeufe)

| Crate | Status | Tests | Laeufe | rot | flaky | Hang/Crash | Detail |
|---|---|---|---|---|---|---|---|
| store | PASS | - | - | - | - | - | Test-Build ok [+fast-build], Features ['fault-injection', 'test-hooks'] |
| store__par_1 | PASS | 753 | 1 | 0 | 0 | 0 | 753 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| store__t1_2 | PASS | 753 | 1 | 0 | 0 | 0 | 753 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| store__t2n_3 | PASS | 753 | 1 | 0 | 0 | 0 | 753 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| store__par_4 | PASS | 753 | 1 | 0 | 0 | 0 | 753 Tests (par#4), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| store__t1_5 | PASS | 753 | 1 | 0 | 0 | 0 | 753 Tests (t1#5), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| store__t2n_6 | PASS | 753 | 1 | 0 | 0 | 0 | 753 Tests (t2n#6), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| store | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |
| engine | PASS | - | - | - | - | - | Test-Build ok [+fast-build], Features ['test-utils'] |
| engine__par_1 | FAIL | 146 | 1 | 1 | 0 | 0 | 146 Tests (par#1), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| engine__t1_2 | FAIL | 146 | 1 | 1 | 0 | 0 | 146 Tests (t1#2), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| engine__t2n_3 | FAIL | 146 | 1 | 1 | 0 | 0 | 146 Tests (t2n#3), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| engine__par_4 | FAIL | 146 | 1 | 1 | 0 | 0 | 146 Tests (par#4), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| engine__t1_5 | FAIL | 146 | 1 | 1 | 0 | 0 | 146 Tests (t1#5), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| engine__t2n_6 | FAIL | 146 | 1 | 1 | 0 | 0 | 146 Tests (t2n#6), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| engine | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |
| vector | PASS | - | - | - | - | - | Test-Build ok [+fast-build] |
| vector__par_1 | FAIL | 188 | 1 | 1 | 0 | 0 | 188 Tests (par#1), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build], 1 Waermepause(n): Zeitgrenzen in Tests nicht wertbar |
| vector__t1_2 | FAIL | 188 | 1 | 1 | 0 | 0 | 188 Tests (t1#2), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| vector__t2n_3 | FAIL | 188 | 1 | 1 | 0 | 0 | 188 Tests (t2n#3), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| vector__par_4 | FAIL | 188 | 1 | 1 | 0 | 0 | 188 Tests (par#4), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| vector__t1_5 | FAIL | 188 | 1 | 1 | 0 | 0 | 188 Tests (t1#5), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| vector__t2n_6 | FAIL | 188 | 1 | 1 | 0 | 0 | 188 Tests (t2n#6), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| vector | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |
| simd | PASS | - | - | - | - | - | Test-Build ok [+fast-build] |
| simd__par_1 | PASS | 94 | 1 | 0 | 0 | 0 | 94 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| simd__t1_2 | FAIL | 94 | 1 | 1 | 1 | 0 | 94 Tests (t1#2), 1 rot, 1 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| simd__t2n_3 | FAIL | 94 | 1 | 1 | 1 | 0 | 94 Tests (t2n#3), 1 rot, 1 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| simd__par_4 | FAIL | 94 | 1 | 1 | 1 | 0 | 94 Tests (par#4), 1 rot, 1 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| simd__t1_5 | FAIL | 94 | 1 | 1 | 1 | 0 | 94 Tests (t1#5), 1 rot, 1 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| simd__t2n_6 | FAIL | 94 | 1 | 1 | 1 | 0 | 94 Tests (t2n#6), 1 rot, 1 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| simd | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |
| sys | PASS | - | - | - | - | - | Test-Build ok [+fast-build] |
| sys__par_1 | PASS | 66 | 1 | 0 | 0 | 0 | 66 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| sys__t1_2 | PASS | 66 | 1 | 0 | 0 | 0 | 66 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| sys__t2n_3 | PASS | 66 | 1 | 0 | 0 | 0 | 66 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| sys__par_4 | PASS | 66 | 1 | 0 | 0 | 0 | 66 Tests (par#4), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| sys__t1_5 | PASS | 66 | 1 | 0 | 0 | 0 | 66 Tests (t1#5), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| sys__t2n_6 | PASS | 66 | 1 | 0 | 0 | 0 | 66 Tests (t2n#6), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| sys | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |
| text | PASS | - | - | - | - | - | Test-Build ok [+fast-build], Features ['inspect'] |
| text__par_1 | PASS | 277 | 1 | 0 | 0 | 0 | 277 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| text__t1_2 | PASS | 277 | 1 | 0 | 0 | 0 | 277 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| text__t2n_3 | PASS | 277 | 1 | 0 | 0 | 0 | 277 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| text__par_4 | PASS | 277 | 1 | 0 | 0 | 0 | 277 Tests (par#4), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| text__t1_5 | PASS | 277 | 1 | 0 | 0 | 0 | 277 Tests (t1#5), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| text__t2n_6 | PASS | 277 | 1 | 0 | 0 | 0 | 277 Tests (t2n#6), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| text | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |
| types | PASS | - | - | - | - | - | Test-Build ok [+fast-build] |
| types__par_1 | PASS | 234 | 1 | 0 | 0 | 0 | 234 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| types__t1_2 | PASS | 234 | 1 | 0 | 0 | 0 | 234 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| types__t2n_3 | PASS | 234 | 1 | 0 | 0 | 0 | 234 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| types__par_4 | PASS | 234 | 1 | 0 | 0 | 0 | 234 Tests (par#4), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| types__t1_5 | PASS | 234 | 1 | 0 | 0 | 0 | 234 Tests (t1#5), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| types__t2n_6 | PASS | 234 | 1 | 0 | 0 | 0 | 234 Tests (t2n#6), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| types | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |
| ports | PASS | - | - | - | - | - | Test-Build ok [+fast-build] |
| ports__par_1 | PASS | 51 | 1 | 0 | 0 | 0 | 51 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| ports__t1_2 | PASS | 51 | 1 | 0 | 0 | 0 | 51 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| ports__t2n_3 | PASS | 51 | 1 | 0 | 0 | 0 | 51 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| ports__par_4 | PASS | 51 | 1 | 0 | 0 | 0 | 51 Tests (par#4), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| ports__t1_5 | PASS | 51 | 1 | 0 | 0 | 0 | 51 Tests (t1#5), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| ports__t2n_6 | PASS | 51 | 1 | 0 | 0 | 0 | 51 Tests (t2n#6), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| ports | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |
| crypto | PASS | - | - | - | - | - | Test-Build ok [+fast-build] |
| crypto__par_1 | PASS | 88 | 1 | 0 | 0 | 0 | 88 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| crypto__t1_2 | PASS | 88 | 1 | 0 | 0 | 0 | 88 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| crypto__t2n_3 | PASS | 88 | 1 | 0 | 0 | 0 | 88 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| crypto__par_4 | PASS | 88 | 1 | 0 | 0 | 0 | 88 Tests (par#4), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| crypto__t1_5 | PASS | 88 | 1 | 0 | 0 | 0 | 88 Tests (t1#5), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| crypto__t2n_6 | PASS | 88 | 1 | 0 | 0 | 0 | 88 Tests (t2n#6), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| crypto | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |
| ingest | PASS | - | - | - | - | - | Test-Build ok [+fast-build] |
| ingest__par_1 | PASS | 95 | 1 | 0 | 0 | 0 | 95 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| ingest__t1_2 | PASS | 95 | 1 | 0 | 0 | 0 | 95 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| ingest__t2n_3 | PASS | 95 | 1 | 0 | 0 | 0 | 95 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| ingest__par_4 | PASS | 95 | 1 | 0 | 0 | 0 | 95 Tests (par#4), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| ingest__t1_5 | PASS | 95 | 1 | 0 | 0 | 0 | 95 Tests (t1#5), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| ingest__t2n_6 | PASS | 95 | 1 | 0 | 0 | 0 | 95 Tests (t2n#6), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| ingest | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |
| graph | PASS | - | - | - | - | - | Test-Build ok [+fast-build] |
| graph__par_1 | PASS | 153 | 1 | 0 | 0 | 0 | 153 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| graph__t1_2 | PASS | 153 | 1 | 0 | 0 | 0 | 153 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| graph__t2n_3 | PASS | 153 | 1 | 0 | 0 | 0 | 153 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| graph | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |
| mcp | PASS | - | - | - | - | - | Test-Build ok [+fast-build] |
| mcp__par_1 | PASS | 174 | 1 | 0 | 0 | 0 | 174 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| mcp__t1_2 | PASS | 174 | 1 | 0 | 0 | 0 | 174 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| mcp__t2n_3 | PASS | 174 | 1 | 0 | 0 | 0 | 174 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| mcp__par_4 | PASS | 174 | 1 | 0 | 0 | 0 | 174 Tests (par#4), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| mcp__t1_5 | PASS | 174 | 1 | 0 | 0 | 0 | 174 Tests (t1#5), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| mcp__t2n_6 | PASS | 174 | 1 | 0 | 0 | 0 | 174 Tests (t2n#6), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| mcp | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |
| cli | PASS | - | - | - | - | - | Test-Build ok [+fast-build] |
| cli__par_1 | PASS | 28 | 1 | 0 | 0 | 0 | 28 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| cli__t1_2 | PASS | 28 | 1 | 0 | 0 | 0 | 28 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| cli__t2n_3 | PASS | 28 | 1 | 0 | 0 | 0 | 28 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| cli | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |
| testkit | PASS | - | - | - | - | - | Test-Build ok [+fast-build] |
| testkit__par_1 | PASS | 116 | 1 | 0 | 0 | 0 | 116 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| testkit__t1_2 | PASS | 116 | 1 | 0 | 0 | 0 | 116 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| testkit__t2n_3 | PASS | 116 | 1 | 0 | 0 | 0 | 116 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| testkit | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |
| infer-http | PASS | - | - | - | - | - | Test-Build ok [+fast-build] |
| infer-http__par_1 | PASS | 96 | 1 | 0 | 0 | 0 | 96 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| infer-http__t1_2 | PASS | 96 | 1 | 0 | 0 | 0 | 96 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| infer-http__t2n_3 | PASS | 96 | 1 | 0 | 0 | 0 | 96 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| infer-http | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |
| contextra | PASS | - | - | - | - | - | Test-Build ok [+fast-build] |
| contextra__par_1 | FAIL | 45 | 1 | 1 | 0 | 0 | 45 Tests (par#1), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| contextra__t1_2 | PASS | 45 | 1 | 0 | 1 | 0 | 45 Tests (t1#2), 0 rot, 1 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| contextra__t2n_3 | PASS | 45 | 1 | 0 | 1 | 0 | 45 Tests (t2n#3), 0 rot, 1 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| contextra | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |
| adapt | PASS | - | - | - | - | - | Test-Build ok [+fast-build] |
| adapt__par_1 | FAIL | 0 | 1 | 0 | 0 | 0 | 0 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| adapt__t1_2 | FAIL | 0 | 1 | 0 | 0 | 0 | 0 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| adapt__t2n_3 | FAIL | 0 | 1 | 0 | 0 | 0 | 0 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| adapt | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |
| arch-tests | PASS | - | - | - | - | - | Test-Build ok [+fast-build] |
| arch-tests__par_1 | PASS | 61 | 1 | 0 | 0 | 0 | 61 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| arch-tests__t1_2 | PASS | 61 | 1 | 0 | 0 | 0 | 61 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| arch-tests__t2n_3 | PASS | 61 | 1 | 0 | 0 | 0 | 61 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| arch-tests | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |
| bench | PASS | - | - | - | - | - | Test-Build ok [+fast-build] |
| bench__par_1 | FAIL | 41 | 1 | 1 | 0 | 0 | 41 Tests (par#1), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| bench__t1_2 | FAIL | 41 | 1 | 1 | 0 | 0 | 41 Tests (t1#2), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| bench__t2n_3 | FAIL | 41 | 1 | 1 | 0 | 0 | 41 Tests (t2n#3), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| bench | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |
| checkpoint | PASS | - | - | - | - | - | Test-Build ok [+fast-build], Features ['fault-injection'] |
| checkpoint__par_1 | PASS | 24 | 1 | 0 | 0 | 0 | 24 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| checkpoint__t1_2 | PASS | 24 | 1 | 0 | 0 | 0 | 24 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| checkpoint__t2n_3 | PASS | 24 | 1 | 0 | 0 | 0 | 24 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| checkpoint | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |
| e2e | PASS | - | - | - | - | - | Test-Build ok [+fast-build], Features ['acceptance'] |
| e2e__par_1 | FAIL | 7 | 1 | 1 | 0 | 0 | 7 Tests (par#1), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| e2e__t1_2 | FAIL | 7 | 1 | 1 | 0 | 0 | 7 Tests (t1#2), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| e2e__t2n_3 | FAIL | 7 | 1 | 1 | 0 | 0 | 7 Tests (t2n#3), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| e2e | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |
| storebench | PASS | - | - | - | - | - | Test-Build ok [+fast-build] |
| storebench__par_1 | PASS | 21 | 1 | 0 | 0 | 0 | 21 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| storebench__t1_2 | PASS | 21 | 1 | 0 | 0 | 0 | 21 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| storebench__t2n_3 | PASS | 21 | 1 | 0 | 0 | 0 | 21 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| storebench | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |

### Rote, flaky und haengende Tests

| Crate | Test | Art | Ergebnisse | Meldung |
|---|---|---|---|---|
| bench | bericht_vollstaendig_und_ohne_r1_ungeprueft | rot | par#1:FAILED;t1#2:FAILED;t2n#3:FAILED | par#1: benchmarks/contextra-bench/tests/r1_measure_smoke.rs:28:5: assertion `left == right` failed \| left: 16 |
| contextra | f01_updates_lassen_den_speicher_nicht_wachsen | flaky | par#1:FAILED;t1#2:ok;t2n#3:ok | par#1: crates/contextra/tests/ps_speicher.rs:81:5: Zunahme 46336 KiB \| stack backtrace: |
| e2e | e2e_3_kill_during_bulk_ingest | rot | par#1:FAILED;t1#2:FAILED;t2n#3:FAILED | par#1: Error: "contextra [\"search\", \"kopfaaaa\", \"--json\"]: exit status: 3\nstderr: contextra: Not found: collection not found: default\nHinweis: Ziel prüf |
| engine | collection::search_slots_tests::cutover_zwischen_pin_und_sicht_leert_scope_nicht | rot | par#1:FAILED;par#4:FAILED;t1#2:FAILED;t1#5:FAILED;t2n#3:FAILED;t2n#6:FAILED | par#1: crates/contextra-engine/src/collection/search_slots_tests.rs:231:5: assertion `left == right` failed \| left: GenerationId(0) |
| simd | kernels_stimmen_mit_skalar_auf_randlaengen | flaky | par#1:ok;par#4:FAILED;t1#2:FAILED;t1#5:FAILED;t2n#3:FAILED;t2n#6:FAILED | par#4: crates/contextra-simd/tests/kernel_ulp_randlaengen.rs:21:1: Test failed: dot n=385 at crates/contextra-simd/tests/kernel_ulp_randlaengen.rs:37. \| minimal |
| vector | registration_gate::pub_fn_and_file_budget | rot | par#1:FAILED;par#4:FAILED;t1#2:FAILED;t1#5:FAILED;t2n#3:FAILED;t2n#6:FAILED | par#1: crates/contextra-vector/tests/registration_gate.rs:99:5: src/ hat 126 pub fn (> 120) \| stack backtrace: |

## Ressourcenverbrauch (Top 12 nach CPU-Zeit)

| Schritt | Wand s | CPU user s | CPU sys s | Spitzen-RSS MiB |
|---|---:|---:|---:|---:|
| `san__tsan__store` | 1940.4 | 2797.9 | 243.7 | 3141.7 |
| `bench__bench__competitive_kv` | 2380.9 | 1608.0 | 201.7 | 1388.5 |
| `san__asan__store` | 1045.5 | 1381.8 | 154.2 | 2383.6 |
| `fuzz__mcp__fuzz_jsonrpc_parsing` | 746.9 | 1257.3 | 47.4 | 3454.8 |
| `bench__graph__binary_edge_regression` | 1188.5 | 1110.3 | 48.6 | 76.8 |
| `stress_build__engine` | 419.1 | 798.9 | 25.2 | 1139.8 |
| `stress_build__store` | 416.0 | 783.3 | 36.1 | 1851.6 |
| `clippy` | 511.2 | 693.6 | 106.9 | 1104.1 |
| `build__bench__competitive_kv` | 384.8 | 727.3 | 33.2 | 1397.1 |
| `stress_build__mcp` | 370.9 | 694.0 | 27.6 | 1472.4 |
| `san__tsan__vector` | 509.3 | 672.8 | 9.7 | 816.5 |
| `harness_storebench` | 739.3 | 482.3 | 101.3 | 179.7 |

## Evidenz-Vollstaendigkeit

| Gruppe | geplant | PASS/INFO | rot (FAIL/TIMEOUT/PARTIAL/UNGUELTIG/ABGEBROCHEN) | Luecke (SKIPPED) |
|---|---|---|---|---|
| setup | 5 | 5 | 0 | 0 |
| build | 25 | 25 | 0 | 0 |
| check | 18 | 17 | 1 | 0 |
| stress | 143 | 116 | 27 | 0 |
| bench | 25 | 23 | 2 | 0 |
| harness | 12 | 9 | 3 | 0 |
| deep | 58 | 39 | 19 | 0 |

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
| setup | `messumgebung` | INFO | 2.9 | 0.0 | 0.0 | Swap belegt (750 MiB), aber ruhend (0 Seiten I/O -> kein Messabbruch); RLIMIT_MEMLOCK hard=8192 KiB: mlock(FailClosed) in sys_bench/Complian |
| build | `build__bench__competitive_kv` | PASS | 384.8 | 760.5 | 1397.1 |  |
| build | `build__bench__engine_core_bench` | PASS | 83.0 | 137.8 | 648.1 |  |
| build | `build__crypto__crypto_benchmarks` | PASS | 88.0 | 158.0 | 1023.4 |  |
| build | `build__graph__binary_edge_regression` | PASS | 74.3 | 138.4 | 916.7 |  |
| build | `build__graph__csr_traversal_bench` | PASS | 29.3 | 52.2 | 400.8 |  |
| build | `build__infer-http__ollama_bench` | PASS | 126.5 | 232.0 | 860.8 |  |
| build | `build__ingest__bm_ingest` | PASS | 129.6 | 215.8 | 954.5 |  |
| build | `build__simd__simd_bench` | PASS | 66.3 | 112.2 | 898.3 |  |
| build | `build__store__block_cache_bench` | PASS | 88.3 | 168.7 | 1413.1 |  |
| build | `build__store__lsm_commit_probe_bench` | PASS | 61.8 | 100.8 | 559.9 |  |
| build | `build__store__lsm_concurrency_bench` | PASS | 61.6 | 100.0 | 576.0 |  |
| build | `build__store__memtable_bench` | PASS | 26.7 | 47.3 | 438.9 |  |
| build | `build__store__redb_comparative_bench` | PASS | 71.8 | 117.7 | 633.6 |  |
| build | `build__store__sstable_bench` | PASS | 66.6 | 107.9 | 618.8 |  |
| build | `build__store__txn_bench` | PASS | 28.2 | 50.0 | 433.1 |  |
| build | `build__store__wal_bench` | PASS | 63.9 | 104.4 | 607.8 |  |
| build | `build__sys__sys_bench` | PASS | 62.5 | 103.0 | 949.3 |  |
| build | `build__testkit__testkit_bench` | PASS | 53.0 | 77.4 | 849.4 |  |
| build | `build__text__text_bench` | PASS | 76.4 | 130.1 | 896.7 |  |
| build | `build__types__types_bench` | PASS | 50.5 | 75.8 | 673.4 |  |
| build | `build__vector__acorn_vs_post_filter` | PASS | 63.3 | 110.1 | 913.8 |  |
| build | `build__vector__distance_bench` | PASS | 27.1 | 48.2 | 408.4 |  |
| build | `build__vector__distance_nan_impact_bench` | PASS | 26.0 | 46.7 | 404.5 |  |
| build | `build__vector__hnsw_bench` | PASS | 28.7 | 51.5 | 411.6 |  |
| build | `build__vector__sq8_bench` | PASS | 26.7 | 47.7 | 400.1 |  |
| check | `unsafe_inventar` | PASS | 2.2 | 0.0 | 0.0 | 364 unsafe in 2 Crates (nur Inseln; Miri/ASan-Status siehe Abdeckungsmatrix): simd=320, sys=44 |
| check | `panic_flaeche` | PASS | 0.8 | 0.0 | 0.0 | 29 unwrap/expect/panic!/todo im Produktionscode (Slice-Indexierung: siehe clippy): infer-http=29 |
| check | `fmt` | PASS | 4.8 | 4.6 | 79.9 |  |
| check | `clippy` | FAIL | 511.2 | 800.5 | 1104.1 | 21/22 Crates gruen; rot: text(3) |
| check | `check_tooling` | PASS | 0.2 | 0.0 | 0.0 | cargo-deny, cargo-audit vorhanden |
| check | `deny` | PASS | 1.8 | 2.6 | 150.9 |  |
| check | `audit` | PASS | 1.7 | 1.2 | 102.7 |  |
| check | `zero_panic_clippy` | PASS | 161.8 | 201.9 | 822.5 | Zero-Panic-Gate fuer alle 22 Crates gruen |
| check | `arch_gate` | PASS | 14.0 | 25.8 | 448.6 |  |
| check | `gate_erasure_gates` | PASS | 1.8 | 1.6 | 36.0 |  |
| check | `gate_no_global_faults` | PASS | 1.3 | 1.1 | 36.0 |  |
| check | `gate_bench_inventory` | PASS | 0.2 | 0.0 | 36.0 |  |
| check | `gate_docs_consistency` | PASS | 2.4 | 2.2 | 36.0 |  |
| check | `gate_workspace_map` | PASS | 0.4 | 0.3 | 36.0 |  |
| check | `gate_git_hygiene` | PASS | 0.3 | 0.3 | 36.0 |  |
| check | `gate_release_ohne_fault` | PASS | 229.1 | 337.8 | 817.8 |  |
| check | `store_fault_injection` | PASS | 76.3 | 142.9 | 998.3 |  |
| check | `fsync_syscall_check` | PASS | 34.3 | 0.0 | 0.0 | 11244 Sync-Syscalls, fsync/fdatasync-Median 1998.0 us (Wanduhrzeit, inklusive strace-Overhead) |
| stress | `stress_build__store` | PASS | 416.0 | 819.4 | 1851.6 | Test-Build ok [+fast-build], Features ['fault-injection', 'test-hooks'] |
| stress | `stress__store__par_1` | PASS | 481.3 | 357.3 | 1005.0 | 753 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__store__t1_2` | PASS | 716.7 | 190.9 | 1005.5 | 753 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__store__t2n_3` | PASS | 483.6 | 257.2 | 1004.9 | 753 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__store__par_4` | PASS | 434.6 | 258.7 | 1004.9 | 753 Tests (par#4), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__store__t1_5` | PASS | 681.3 | 185.1 | 1005.1 | 753 Tests (t1#5), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__store__t2n_6` | PASS | 497.9 | 252.6 | 1004.7 | 753 Tests (t2n#6), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__store` | PASS | 1.3 | 1.1 | 191.2 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__engine` | PASS | 419.1 | 824.1 | 1139.8 | Test-Build ok [+fast-build], Features ['test-utils'] |
| stress | `stress__engine__par_1` | FAIL | 54.2 | 23.2 | 160.9 | 146 Tests (par#1), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__engine__t1_2` | FAIL | 90.7 | 19.4 | 94.1 | 146 Tests (t1#2), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__engine__t2n_3` | FAIL | 54.3 | 20.4 | 132.0 | 146 Tests (t2n#3), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__engine__par_4` | FAIL | 50.3 | 21.5 | 163.0 | 146 Tests (par#4), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__engine__t1_5` | FAIL | 92.6 | 19.3 | 94.5 | 146 Tests (t1#5), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__engine__t2n_6` | FAIL | 55.5 | 20.6 | 132.0 | 146 Tests (t2n#6), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__engine` | PASS | 0.8 | 0.7 | 143.1 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__vector` | PASS | 102.9 | 199.4 | 784.7 | Test-Build ok [+fast-build] |
| stress | `stress__vector__par_1` | FAIL | 138.9 | 197.5 | 140.0 | 188 Tests (par#1), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build], 1 Waermepause(n): Zeitgrenzen in Tests nicht wertbar |
| stress | `stress__vector__t1_2` | FAIL | 180.9 | 178.8 | 89.8 | 188 Tests (t1#2), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__vector__t2n_3` | FAIL | 133.4 | 181.7 | 119.0 | 188 Tests (t2n#3), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__vector__par_4` | FAIL | 131.9 | 197.3 | 161.8 | 188 Tests (par#4), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__vector__t1_5` | FAIL | 178.3 | 175.9 | 89.6 | 188 Tests (t1#5), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__vector__t2n_6` | FAIL | 133.3 | 181.6 | 119.5 | 188 Tests (t2n#6), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__vector` | PASS | 0.7 | 0.6 | 117.1 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__simd` | PASS | 52.0 | 100.5 | 793.1 | Test-Build ok [+fast-build] |
| stress | `stress__simd__par_1` | PASS | 1.4 | 2.9 | 89.4 | 94 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__simd__t1_2` | FAIL | 2.4 | 2.5 | 89.9 | 94 Tests (t1#2), 1 rot, 1 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__simd__t2n_3` | FAIL | 1.5 | 2.5 | 89.4 | 94 Tests (t2n#3), 1 rot, 1 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__simd__par_4` | FAIL | 1.4 | 2.8 | 89.7 | 94 Tests (par#4), 1 rot, 1 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__simd__t1_5` | FAIL | 2.4 | 2.4 | 89.6 | 94 Tests (t1#5), 1 rot, 1 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__simd__t2n_6` | FAIL | 1.5 | 2.5 | 89.9 | 94 Tests (t2n#6), 1 rot, 1 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__simd` | PASS | 0.5 | 0.3 | 83.8 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__sys` | PASS | 45.7 | 84.2 | 798.3 | Test-Build ok [+fast-build] |
| stress | `stress__sys__par_1` | PASS | 1.4 | 1.7 | 89.4 | 66 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__sys__t1_2` | PASS | 2.2 | 1.5 | 89.7 | 66 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__sys__t2n_3` | PASS | 1.5 | 1.6 | 89.8 | 66 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__sys__par_4` | PASS | 1.7 | 1.7 | 89.4 | 66 Tests (par#4), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__sys__t1_5` | PASS | 2.2 | 1.6 | 89.9 | 66 Tests (t1#5), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__sys__t2n_6` | PASS | 1.7 | 1.6 | 89.7 | 66 Tests (t2n#6), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__sys` | PASS | 0.6 | 0.5 | 93.4 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__text` | PASS | 86.6 | 161.4 | 1095.6 | Test-Build ok [+fast-build], Features ['inspect'] |
| stress | `stress__text__par_1` | PASS | 4.2 | 16.4 | 329.3 | 277 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__text__t1_2` | PASS | 11.8 | 11.9 | 329.4 | 277 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__text__t2n_3` | PASS | 4.5 | 13.1 | 329.2 | 277 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__text__par_4` | PASS | 4.2 | 16.5 | 329.4 | 277 Tests (par#4), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__text__t1_5` | PASS | 11.9 | 11.9 | 329.0 | 277 Tests (t1#5), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__text__t2n_6` | PASS | 4.5 | 13.0 | 329.3 | 277 Tests (t2n#6), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__text` | PASS | 1.0 | 0.9 | 137.7 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__types` | PASS | 40.9 | 74.9 | 720.2 | Test-Build ok [+fast-build] |
| stress | `stress__types__par_1` | PASS | 1.4 | 4.1 | 89.7 | 234 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__types__t1_2` | PASS | 3.5 | 3.3 | 89.7 | 234 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__types__t2n_3` | PASS | 1.6 | 3.4 | 89.6 | 234 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__types__par_4` | PASS | 1.4 | 4.1 | 89.7 | 234 Tests (par#4), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__types__t1_5` | PASS | 3.4 | 3.3 | 90.0 | 234 Tests (t1#5), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__types__t2n_6` | PASS | 1.6 | 3.4 | 89.6 | 234 Tests (t2n#6), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__types` | PASS | 1.1 | 1.1 | 136.7 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__ports` | PASS | 27.9 | 53.8 | 778.3 | Test-Build ok [+fast-build] |
| stress | `stress__ports__par_1` | PASS | 1.1 | 1.6 | 89.6 | 51 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__ports__t1_2` | PASS | 1.5 | 1.4 | 89.7 | 51 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__ports__t2n_3` | PASS | 1.1 | 1.4 | 89.8 | 51 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__ports__par_4` | PASS | 1.1 | 1.6 | 89.5 | 51 Tests (par#4), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__ports__t1_5` | PASS | 1.5 | 1.4 | 89.5 | 51 Tests (t1#5), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__ports__t2n_6` | PASS | 1.2 | 1.4 | 89.8 | 51 Tests (t2n#6), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__ports` | PASS | 1.0 | 1.2 | 132.2 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__crypto` | PASS | 32.2 | 62.4 | 834.5 | Test-Build ok [+fast-build] |
| stress | `stress__crypto__par_1` | PASS | 2.5 | 7.0 | 303.1 | 88 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__crypto__t1_2` | PASS | 6.1 | 6.0 | 303.1 | 88 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__crypto__t2n_3` | PASS | 2.6 | 6.3 | 303.0 | 88 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__crypto__par_4` | PASS | 2.5 | 7.0 | 303.2 | 88 Tests (par#4), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__crypto__t1_5` | PASS | 6.1 | 6.0 | 303.1 | 88 Tests (t1#5), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__crypto__t2n_6` | PASS | 2.6 | 6.2 | 303.1 | 88 Tests (t2n#6), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__crypto` | PASS | 0.7 | 0.5 | 149.7 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__ingest` | PASS | 225.9 | 340.8 | 1038.7 | Test-Build ok [+fast-build] |
| stress | `stress__ingest__par_1` | PASS | 2.5 | 4.3 | 89.6 | 95 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__ingest__t1_2` | PASS | 3.7 | 4.0 | 89.8 | 95 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__ingest__t2n_3` | PASS | 2.4 | 4.1 | 89.9 | 95 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__ingest__par_4` | PASS | 2.4 | 4.3 | 89.5 | 95 Tests (par#4), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__ingest__t1_5` | PASS | 3.8 | 4.0 | 89.8 | 95 Tests (t1#5), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__ingest__t2n_6` | PASS | 2.4 | 4.1 | 89.7 | 95 Tests (t2n#6), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__ingest` | PASS | 0.8 | 0.7 | 121.6 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__graph` | PASS | 47.3 | 85.5 | 813.6 | Test-Build ok [+fast-build] |
| stress | `stress__graph__par_1` | PASS | 3.9 | 7.0 | 89.7 | 153 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__graph__t1_2` | PASS | 6.2 | 6.1 | 89.5 | 153 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__graph__t2n_3` | PASS | 4.0 | 6.4 | 89.4 | 153 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__graph` | PASS | 1.0 | 0.8 | 140.8 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__mcp` | PASS | 370.9 | 721.6 | 1472.4 | Test-Build ok [+fast-build] |
| stress | `stress__mcp__par_1` | PASS | 3.9 | 3.9 | 89.8 | 174 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__mcp__t1_2` | PASS | 8.5 | 3.5 | 89.4 | 174 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__mcp__t2n_3` | PASS | 5.0 | 3.5 | 89.6 | 174 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__mcp__par_4` | PASS | 3.6 | 3.8 | 89.7 | 174 Tests (par#4), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__mcp__t1_5` | PASS | 7.5 | 3.5 | 89.7 | 174 Tests (t1#5), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__mcp__t2n_6` | PASS | 5.3 | 3.5 | 89.5 | 174 Tests (t2n#6), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__mcp` | PASS | 0.8 | 0.6 | 148.8 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__cli` | PASS | 124.1 | 222.8 | 1144.7 | Test-Build ok [+fast-build] |
| stress | `stress__cli__par_1` | PASS | 12.1 | 9.0 | 89.6 | 28 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__cli__t1_2` | PASS | 12.1 | 8.7 | 89.6 | 28 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__cli__t2n_3` | PASS | 10.3 | 8.8 | 89.6 | 28 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__cli` | PASS | 0.7 | 0.5 | 132.3 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__testkit` | PASS | 34.6 | 60.1 | 522.5 | Test-Build ok [+fast-build] |
| stress | `stress__testkit__par_1` | PASS | 1.4 | 2.9 | 89.7 | 116 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__testkit__t1_2` | PASS | 2.4 | 2.4 | 89.9 | 116 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__testkit__t2n_3` | PASS | 1.5 | 2.5 | 89.4 | 116 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__testkit` | PASS | 0.6 | 0.5 | 111.9 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__infer-http` | PASS | 94.4 | 182.4 | 775.9 | Test-Build ok [+fast-build] |
| stress | `stress__infer-http__par_1` | PASS | 2.1 | 2.3 | 90.0 | 96 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__infer-http__t1_2` | PASS | 5.1 | 2.2 | 90.0 | 96 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__infer-http__t2n_3` | PASS | 2.5 | 2.2 | 90.0 | 96 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__infer-http` | PASS | 0.7 | 0.6 | 129.4 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__contextra` | PASS | 287.9 | 564.8 | 1469.0 | Test-Build ok [+fast-build] |
| stress | `stress__contextra__par_1` | FAIL | 35.2 | 18.1 | 156.6 | 45 Tests (par#1), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__contextra__t1_2` | PASS | 48.1 | 24.0 | 98.1 | 45 Tests (t1#2), 0 rot, 1 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__contextra__t2n_3` | PASS | 45.6 | 24.0 | 186.8 | 45 Tests (t2n#3), 0 rot, 1 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__contextra` | PASS | 0.8 | 0.7 | 166.1 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__adapt` | PASS | 0.6 | 0.5 | 93.6 | Test-Build ok [+fast-build] |
| stress | `stress__adapt__par_1` | FAIL | 0.8 | 0.8 | 89.9 | 0 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__adapt__t1_2` | FAIL | 0.8 | 0.8 | 89.6 | 0 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__adapt__t2n_3` | FAIL | 0.8 | 0.8 | 89.8 | 0 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__adapt` | PASS | 0.4 | 0.4 | 63.9 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__arch-tests` | PASS | 20.8 | 36.4 | 495.0 | Test-Build ok [+fast-build] |
| stress | `stress__arch-tests__par_1` | PASS | 1.7 | 2.8 | 89.9 | 61 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__arch-tests__t1_2` | PASS | 2.4 | 2.3 | 89.7 | 61 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__arch-tests__t2n_3` | PASS | 1.5 | 2.3 | 89.7 | 61 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__arch-tests` | PASS | 0.4 | 0.3 | 80.6 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__bench` | PASS | 192.2 | 379.2 | 1156.9 | Test-Build ok [+fast-build] |
| stress | `stress__bench__par_1` | FAIL | 5.3 | 3.7 | 90.3 | 41 Tests (par#1), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__bench__t1_2` | FAIL | 9.2 | 3.5 | 90.1 | 41 Tests (t1#2), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__bench__t2n_3` | FAIL | 5.6 | 3.5 | 90.1 | 41 Tests (t2n#3), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__bench` | PASS | 0.7 | 0.6 | 121.6 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__checkpoint` | PASS | 27.5 | 52.1 | 727.7 | Test-Build ok [+fast-build], Features ['fault-injection'] |
| stress | `stress__checkpoint__par_1` | PASS | 1.0 | 1.1 | 90.3 | 24 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__checkpoint__t1_2` | PASS | 1.3 | 1.1 | 89.6 | 24 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__checkpoint__t2n_3` | PASS | 1.1 | 1.1 | 89.8 | 24 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__checkpoint` | PASS | 0.5 | 0.4 | 99.7 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__e2e` | PASS | 109.2 | 184.8 | 1140.8 | Test-Build ok [+fast-build], Features ['acceptance'] |
| stress | `stress__e2e__par_1` | FAIL | 19.9 | 13.3 | 111.3 | 7 Tests (par#1), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__e2e__t1_2` | FAIL | 29.5 | 12.6 | 89.8 | 7 Tests (t1#2), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__e2e__t2n_3` | FAIL | 19.5 | 12.8 | 89.8 | 7 Tests (t2n#3), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__e2e` | PASS | 0.4 | 0.3 | 78.7 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__storebench` | PASS | 225.9 | 434.9 | 1407.2 | Test-Build ok [+fast-build] |
| stress | `stress__storebench__par_1` | PASS | 6.1 | 6.7 | 90.2 | 21 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__storebench__t1_2` | PASS | 11.7 | 6.6 | 90.1 | 21 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__storebench__t2n_3` | PASS | 6.1 | 6.6 | 89.7 | 21 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__storebench` | PASS | 0.8 | 0.7 | 151.7 | 0 Doctests, 0 rot (rc=0) |
| bench | `bench__bench__competitive_kv` | FAIL | 2380.9 | 1809.7 | 1388.5 | 12 Benchmarks x 3 Lauf/Laeufe (12 Einheiten, benchmark) \| INVALID: aktives Swap-Thrashing waehrend Messung (8589 Seiten) |
| bench | `bench__bench__engine_core_bench` | PASS | 248.1 | 100.7 | 38.7 | 9 Benchmarks x 3 Lauf/Laeufe (9 Einheiten, benchmark) |
| bench | `bench__crypto__crypto_benchmarks` | PASS | 92.0 | 94.7 | 68.4 | 11 Benchmarks x 3 Lauf/Laeufe (11 Einheiten, benchmark) |
| bench | `bench__graph__binary_edge_regression` | PASS | 1188.5 | 1158.9 | 76.8 | 12 Benchmarks x 3 Lauf/Laeufe (12 Einheiten, benchmark) |
| bench | `bench__graph__csr_traversal_bench` | FAIL | 0.6 | 0.0 | 38.8 | rc=101 (0 Benchmarks gesichert) |
| bench | `bench__infer-http__ollama_bench` | PASS | 14.1 | 14.5 | 38.7 | 2 Benchmarks x 3 Lauf/Laeufe (2 Einheiten, benchmark) |
| bench | `bench__ingest__bm_ingest` | PASS | 8.3 | 8.4 | 38.7 | 1 Benchmarks x 3 Lauf/Laeufe (1 Einheiten, benchmark) |
| bench | `bench__simd__simd_bench` | PASS | 416.9 | 431.5 | 38.8 | 56 Benchmarks x 3 Lauf/Laeufe (56 Einheiten, benchmark) |
| bench | `bench__store__block_cache_bench` | PASS | 22.6 | 106.4 | 38.7 | 3 Benchmarks x 3 Lauf/Laeufe (3 Einheiten, benchmark) |
| bench | `bench__store__lsm_commit_probe_bench` | PASS | 88.3 | 5.0 | 38.7 | 1 Benchmarks x 3 Lauf/Laeufe (1 Einheiten, benchmark) |
| bench | `bench__store__lsm_concurrency_bench` | PASS | 25.6 | 3.5 | 38.7 | 5 Benchmarks x 3 Lauf/Laeufe (5 Einheiten, benchmark) |
| bench | `bench__store__memtable_bench` | PASS | 16.9 | 62.7 | 38.7 | 2 Benchmarks x 3 Lauf/Laeufe (2 Einheiten, benchmark) |
| bench | `bench__store__redb_comparative_bench` | PASS | 287.3 | 69.3 | 44.3 | 9 Benchmarks x 3 Lauf/Laeufe (9 Einheiten, benchmark) |
| bench | `bench__store__sstable_bench` | PASS | 94.5 | 60.8 | 38.7 | 8 Benchmarks x 3 Lauf/Laeufe (8 Einheiten, benchmark) |
| bench | `bench__store__txn_bench` | PASS | 53.8 | 55.7 | 52.2 | 7 Benchmarks x 3 Lauf/Laeufe (7 Einheiten, benchmark) |
| bench | `bench__store__wal_bench` | PASS | 94.3 | 30.1 | 38.8 | 10 Benchmarks x 3 Lauf/Laeufe (10 Einheiten, benchmark) |
| bench | `bench__sys__sys_bench` | PASS | 200.4 | 67.5 | 38.7 | 10 Benchmarks x 5 Lauf/Laeufe (10 Einheiten, benchmark) |
| bench | `bench__testkit__testkit_bench` | PASS | 15.4 | 15.8 | 38.7 | 2 Benchmarks x 3 Lauf/Laeufe (2 Einheiten, benchmark) |
| bench | `bench__text__text_bench` | PASS | 164.4 | 164.6 | 38.7 | 11 Benchmarks x 3 Lauf/Laeufe (11 Einheiten, benchmark) |
| bench | `bench__types__types_bench` | PASS | 52.7 | 54.6 | 78.2 | 8 Benchmarks x 3 Lauf/Laeufe (8 Einheiten, benchmark) |
| bench | `bench__vector__acorn_vs_post_filter` | PASS | 22.6 | 23.1 | 38.7 | 3 Benchmarks x 3 Lauf/Laeufe (3 Einheiten, benchmark) |
| bench | `bench__vector__distance_bench` | PASS | 352.5 | 366.1 | 38.7 | 48 Benchmarks x 3 Lauf/Laeufe (48 Einheiten, benchmark) |
| bench | `bench__vector__distance_nan_impact_bench` | PASS | 15.7 | 15.9 | 38.7 | 2 Benchmarks x 3 Lauf/Laeufe (2 Einheiten, benchmark) |
| bench | `bench__vector__hnsw_bench` | PASS | 617.1 | 557.7 | 166.6 | 4 Benchmarks x 3 Lauf/Laeufe (1 Einheiten, benchmark) |
| bench | `bench__vector__sq8_bench` | PASS | 29.3 | 30.0 | 38.9 | 4 Benchmarks x 3 Lauf/Laeufe (4 Einheiten, benchmark) |
| harness | `harness_build` | PASS | 213.9 | 409.5 | 1385.6 |  |
| harness | `harness_cli_probe` | PASS | 0.0 | 0.0 | 0.0 | CLI-Flags laut --help vorhanden |
| harness | `harness_synthetisch` | PASS | 0.6 | 0.2 | 38.7 | DIAGNOSE, keine Qualitaetsaussage (Abfragen aus Zieldokumenten abgeleitet); 2 Ergebnisdateien |
| harness | `harness_bm25_de_mini` | PASS | 0.6 | 0.1 | 38.7 | GESAETTIGT (Korpus trennt nicht, keine Qualitaetsaussage): nur BM25 (keine Embeddings), synthetischer Korpus: NDCG@10=1.000 Recall@10=1.000  |
| harness | `harness_ann_synthetisch` | PASS | 77.6 | 77.2 | 42.7 | last_je_cpu_vor=0.24 swap_mb_vor=801 max_recall_at_10=0.9515 qps_at_recall_0_90=416.7 qps_at_recall_0_95=416.7 recall_at_10_ef_10=0.324 |
| harness | `harness_scale__2000` | FAIL | 8.7 | 1.6 | 38.7 | rc=1 2 Intervalle, erreicht=2000 \| Reopen-Messung fehlt |
| harness | `harness_scale__10000` | FAIL | 37.0 | 8.2 | 116.3 | rc=1 5 Intervalle, erreicht=10000 \| Reopen-Messung fehlt |
| harness | `harness_scale__30000` | FAIL | 259.4 | 188.0 | 424.5 | rc=1 3 Intervalle, erreicht=30000 \| Reopen-Messung fehlt |
| harness | `harness_r1_measure` | PASS | 33.3 | 5.3 | 128.0 | r1 docs=10000 wal_rest=0B cold=0.307s (open=301.197ms) wa=38.781x pss_anon=56.633MiB p95=3.587ms recall=1.0 |
| harness | `harness_r1_measure_wal_rest` | PASS | 34.9 | 11.9 | 136.3 | r1 docs=10000 wal_rest=22020096B cold=2.763s (open=2758.121ms) wa=37.217x pss_anon=58.406MiB p95=2.071ms recall=1.0 |
| harness | `storebench_build` | PASS | 268.5 | 469.5 | 1695.8 |  |
| harness | `harness_storebench` | PASS | 739.3 | 583.6 | 179.7 | storebench n=10000 cold=490.637ms p50=3.221ms load_p99.9=7.022ms bei 25.0 Schreibungen/s SIGKILL: 4788 bestaetigt, 0 verloren \| 3 Wiederholu |
| deep | `loom__engine` | PASS | 155.8 | 301.9 | 1403.3 | 3 Loom-Tests ok |
| deep | `loom__store` | FAIL | 203.3 | 381.4 | 964.2 | ATTRAPPE: 15 Loom-Tests gruen, pruefen aber nicht den Produktionscode: loom_gate: definiert Mock-/Model-Struktur statt echter Typen |
| deep | `loom__testkit` | FAIL | 130.5 | 237.9 | 921.5 | ATTRAPPE: 8 Loom-Tests gruen, pruefen aber nicht den Produktionscode: loom_erasure: importiert keinen Produktionscode (contextra_testkit) |
| deep | `loom__vector` | PASS | 130.3 | 228.5 | 952.4 | 3 Loom-Tests ok |
| deep | `nightly_tooling` | PASS | 0.7 | 0.0 | 0.0 | nightly mit miri + rust-src bereit (Sysroot vorhanden) |
| deep | `miri__simd__sb` | PASS | 59.0 | 95.6 | 671.9 | 15 Tests ok unter Miri (sb) |
| deep | `miri__simd__tb` | PASS | 72.7 | 72.2 | 233.1 | 15 Tests ok unter Miri (tb) |
| deep | `miri__store__sb` | TIMEOUT | 1199.3 | 1225.5 | 1034.7 | Zeitlimit 20 min, 0 Tests ok, 19 ausgelassen (Iterationen per cfg!(miri) kuerzen) |
| deep | `miri__store__tb` | PARTIAL | 1199.7 | 950.2 | 903.1 | Zeitlimit 20 min, 5 Tests ok, 2 ausgelassen (Iterationen per cfg!(miri) kuerzen) |
| deep | `miri__sys__sb` | PASS | 38.2 | 58.1 | 709.2 | 23 Tests ok unter Miri (sb) |
| deep | `miri__sys__tb` | PASS | 22.9 | 22.6 | 303.8 | 23 Tests ok unter Miri (tb) |
| deep | `san__asan__simd` | FAIL | 91.0 | 176.8 | 1309.3 | test:kernel_ulp_randlaengen: error: test failed, to rerun pass `-p contextra-simd --test kernel_ulp_randlaengen` \| error: 1 target failed: ( |
| deep | `san__asan__store` | FAIL | 1045.5 | 1536.0 | 2383.6 | test:differential: error: test failed, to rerun pass `-p contextra-store --test differential` \| error: 1 target failed: (9 ok)  |
| deep | `san__asan__sys` | PASS | 36.9 | 70.0 | 1255.8 | 66 Tests ohne AddressSanitizer-Fund (4 Ziele) |
| deep | `san__asan__vector` | FAIL | 241.3 | 342.4 | 839.9 | test:integration: error: test failed, to rerun pass `-p contextra-vector --test integration` \| error: 1 target failed: (61 ok)  |
| deep | `san__tsan__engine` | FAIL | 286.2 | 533.4 | 1364.2 | lib: error: test failed, to rerun pass `-p contextra-engine --lib` \| error: 1 target failed: (47 ok)  |
| deep | `san__tsan__graph` | PASS | 344.0 | 452.3 | 753.0 | 153 Tests ohne ThreadSanitizer-Fund (3 Ziele) |
| deep | `san__tsan__store` | FAIL | 1940.4 | 3041.6 | 3141.7 | test:stress: error: profile `b01ac59838ebdade` is not defined \| error: test failed, to rerun pass `-p contextra-store --test stress` \| error |
| deep | `san__tsan__vector` | FAIL | 509.3 | 682.5 | 816.5 | test:integration: error: test failed, to rerun pass `-p contextra-vector --test integration` \| error: 1 target failed: (61 ok)  |
| deep | `fuzz_tooling` | PASS | 0.2 | 0.0 | 0.0 | nightly + cargo-fuzz bereit |
| deep | `fuzz__crypto__decrypt_fuzz` | PASS | 182.1 | 307.1 | 1190.6 | execs=417740 cov=382 exec/s=9081 |
| deep | `fuzz__graph__fuzz_graph_persist` | PASS | 130.7 | 200.9 | 797.8 | execs=290382 cov=417 exec/s=6312 |
| deep | `fuzz__ingest__fuzz_detect` | FAIL | 0.2 | 0.0 | 24.2 | rc=1 |
| deep | `fuzz__ingest__fuzz_docx` | FAIL | 0.2 | 0.0 | 24.2 | rc=1 |
| deep | `fuzz__ingest__fuzz_email` | FAIL | 0.2 | 0.0 | 24.2 | rc=1 |
| deep | `fuzz__ingest__fuzz_pdf` | FAIL | 0.2 | 0.0 | 24.2 | rc=1 |
| deep | `fuzz__ingest__fuzz_pipeline` | FAIL | 0.2 | 0.0 | 24.2 | rc=1 |
| deep | `fuzz__ingest__fuzz_safe_archive` | FAIL | 0.2 | 0.0 | 24.2 | rc=1 |
| deep | `fuzz__ingest__fuzz_safe_xml` | FAIL | 0.2 | 0.0 | 24.2 | rc=1 |
| deep | `fuzz__ingest__fuzz_text` | FAIL | 0.2 | 0.0 | 24.2 | rc=1 |
| deep | `fuzz__mcp__fuzz_jsonrpc_parsing` | PASS | 746.9 | 1304.7 | 3454.8 | execs=653525 cov=1818 exec/s=14207 |
| deep | `fuzz__mcp__fuzz_prompt_injection_guard` | PASS | 49.1 | 49.1 | 523.4 | execs=6690 cov=921 exec/s=145 |
| deep | `fuzz__store__fuzz_compaction_interleave` | PASS | 240.1 | 237.5 | 1265.9 | execs=885 cov=10469 exec/s=19 |
| deep | `fuzz__store__fuzz_csg2_decode` | PASS | 48.1 | 48.0 | 562.5 | execs=1061275 cov=182 exec/s=23071 |
| deep | `fuzz__store__fuzz_inspect_frame_slice` | PASS | 47.8 | 47.5 | 410.7 | execs=2202325 cov=443 exec/s=47876 |
| deep | `fuzz__store__fuzz_manifest_load` | PASS | 49.4 | 46.1 | 256.2 | execs=42038 cov=1765 exec/s=913 |
| deep | `fuzz__store__fuzz_memtable_concurrent` | PASS | 49.5 | 80.0 | 415.5 | execs=50088 cov=1265 exec/s=1088 |
| deep | `fuzz__store__fuzz_recovery_arbitrary_state` | PASS | 98.3 | 96.2 | 1020.8 | execs=27981 cov=2144 exec/s=608 |
| deep | `fuzz__store__fuzz_sstable_binary_search` | PASS | 47.9 | 47.7 | 494.4 | execs=1433975 cov=140 exec/s=31173 |
| deep | `fuzz__store__fuzz_sstable_block_footer` | PASS | 47.7 | 47.6 | 481.2 | execs=2501583 cov=104 exec/s=54382 |
| deep | `fuzz__store__fuzz_tenant_codec` | PASS | 47.6 | 47.6 | 534.0 | execs=5974752 cov=80 exec/s=129885 |
| deep | `fuzz__store__fuzz_wal_replay` | PASS | 47.8 | 47.1 | 336.1 | execs=130313 cov=581 exec/s=2832 |
| deep | `fuzz__store__wal_mutation_chaos` | PASS | 47.9 | 16.3 | 338.1 | execs=11150 cov=722 exec/s=242 |
| deep | `fuzz__store__wal_roundtrip` | PASS | 47.6 | 47.1 | 387.2 | execs=175203 cov=220 exec/s=3808 |
| deep | `fuzz__text__fuzz_bm25_tokenize` | PASS | 119.6 | 167.6 | 965.1 | execs=63938 cov=2490 exec/s=1389 |
| deep | `fuzz__text__fuzz_tokenizer_smoke` | PASS | 47.7 | 47.1 | 437.6 | execs=22813 cov=9230 exec/s=495 |
| deep | `fuzz__types__fuzz_byte_reader` | PASS | 114.8 | 169.8 | 745.6 | execs=1394591 cov=174 exec/s=30317 |
| deep | `fuzz__vector__fuzz_hnsw_persistence` | PASS | 84.6 | 61.3 | 1073.8 | execs=13773 cov=1328 exec/s=299 |
| deep | `fuzz__vector__hnsw_insert_search` | PASS | 47.9 | 47.6 | 881.0 | execs=423554 cov=818 exec/s=9207 |
| deep | `loom_erasure` | PASS | 130.3 | 237.4 | 921.5 |  |
| deep | `loom_gate` | PASS | 147.6 | 283.8 | 971.4 |  |
| deep | `power_loss__p6_full_single_op` | PASS | 239.8 | 242.7 | 1218.4 |  |
| deep | `power_loss__p6_full_batch` | PASS | 134.3 | 18.1 | 70.2 |  |
| deep | `power_loss__p6_full_segment_rollover` | PASS | 48.1 | 7.3 | 70.7 |  |
| deep | `power_loss__p6_full_group_commit` | PASS | 88.5 | 12.8 | 70.2 |  |
| deep | `power_loss__p6_full_aead` | PASS | 489.8 | 413.2 | 132.1 |  |
| deep | `e2e_release_build` | PASS | 304.7 | 511.1 | 1640.9 |  |
| deep | `e2e_acceptance` | FAIL | 28.8 | 22.2 | 461.4 | error: test failed, to rerun pass `-p contextra-e2e --test e2e` |
