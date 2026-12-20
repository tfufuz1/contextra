# Contextra Benchmark und Belastungstest

- Commit `65e486de6` (2026-12-20 01:06:35 +0100), Branch `main`, ungespeicherte Aenderungen: True, Cargo.lock `7184b8d4c69f`, reproduzierbar: NEIN
- Start 2026-12-20T00:25:34+00:00, Dauer 165.2 min, Profil `auto`, Wiederholungen je Bench 3 (adaptiv bis 5 bei CV > 30 %) — **nicht entscheidungsfaehig: Messung n=3 < 5**
- Host: Linux-7.3.3-1-liquorix-amd64-x86_64-with-glibc2.41 | 8 CPUs | 9 GiB RAM
- CPU: AMD Ryzen 5 3500U with Radeon Vega Mobile Gfx
- Toolchain: rustc 1.89.0 (29483883e 2025-08-04)
- Messverzeichnis: `<REPO>/evidence/bench-live-bench/tmp`, fsync wirksam: True
- native: False, Overflow-Checks aus: False, tune: False

## Gesamt

- **FAIL**: 24
- **INFO**: 1
- **PASS**: 30

## Messqualitaet (bench/harness)

- **CLEAN** (1): `bench__vector__sq8_bench`
- **INVALID** (24): `bench__bench__competitive_kv`, `bench__bench__engine_core_bench`, `bench__crypto__crypto_benchmarks`, `bench__graph__binary_edge_regression`, `bench__graph__csr_traversal_bench`, `bench__infer-http__ollama_bench`, `bench__ingest__bm_ingest`, `bench__simd__simd_bench`, `bench__store__block_cache_bench`, `bench__store__lsm_commit_probe_bench`, `bench__store__lsm_concurrency_bench`, `bench__store__memtable_bench`, `bench__store__redb_comparative_bench`, `bench__store__sstable_bench`, `bench__store__txn_bench`, `bench__store__wal_bench`, `bench__sys__sys_bench`, `bench__testkit__testkit_bench`, `bench__text__text_bench`, `bench__types__types_bench`, `bench__vector__acorn_vs_post_filter`, `bench__vector__distance_bench`, `bench__vector__distance_nan_impact_bench`, `bench__vector__hnsw_bench`

**Warnungen zur Messumgebung:**
- Swap belegt (2417 MiB), aber ruhend (0 Seiten I/O -> kein Messabbruch)
- RLIMIT_MEMLOCK hard=8192 KiB: mlock(FailClosed) in sys_bench/Compliance-Profil scheitert wahrscheinlich (limits.conf / `ulimit -Hl unlimited`)
- Arbeitsbaum dirty: Lauf nicht exakt reproduzierbar (worktree.patch liegt bei)

## Rote Schritte, Abbrueche und Luecken

| Schritt | Status | Sek | Detail | Log |
|---|---|---|---|---|
| `bench__bench__competitive_kv` | FAIL | 2495.1 | 12 Benchmarks x 3 Lauf/Laeufe (12 Einheiten, benchmark) \| INVALID: Swap-I/O waehrend Messung (6676 Seiten, erlaubt 0) | `logs/030_bench__bench__competitive_kv.log` |
| `bench__bench__engine_core_bench` | FAIL | 243.8 | 9 Benchmarks x 3 Lauf/Laeufe (9 Einheiten, benchmark) \| INVALID: Swap-I/O waehrend Messung (13 Seiten, erlaubt 0) | `logs/031_bench__bench__engine_core_bench.log` |
| `bench__crypto__crypto_benchmarks` | FAIL | 92.6 | 11 Benchmarks x 3 Lauf/Laeufe (11 Einheiten, benchmark) \| INVALID: Swap-I/O waehrend Messung (8 Seiten, erlaubt 0) | `logs/032_bench__crypto__crypto_benchmarks.log` |
| `bench__graph__binary_edge_regression` | FAIL | 1201.7 | 12 Benchmarks x 3 Lauf/Laeufe (12 Einheiten, benchmark) \| INVALID: Swap-I/O waehrend Messung (323 Seiten, erlaubt 0) | `logs/033_bench__graph__binary_edge_regression.log` |
| `bench__graph__csr_traversal_bench` | FAIL | 1012.4 | 14 Benchmarks x 3 Lauf/Laeufe (1 Einheiten, benchmark) \| INVALID: Swap-I/O waehrend Messung (67 Seiten, erlaubt 0) | `logs/034_bench__graph__csr_traversal_bench.log` |
| `bench__infer-http__ollama_bench` | FAIL | 14.8 | 2 Benchmarks x 3 Lauf/Laeufe (2 Einheiten, benchmark) \| INVALID: Swap-I/O waehrend Messung (17 Seiten, erlaubt 0) | `logs/035_bench__infer-http__ollama_bench.log` |
| `bench__ingest__bm_ingest` | FAIL | 8.4 | 1 Benchmarks x 3 Lauf/Laeufe (1 Einheiten, benchmark) \| INVALID: Swap-I/O waehrend Messung (4 Seiten, erlaubt 0) | `logs/036_bench__ingest__bm_ingest.log` |
| `bench__simd__simd_bench` | FAIL | 419.3 | 56 Benchmarks x 3 Lauf/Laeufe (56 Einheiten, benchmark) \| INVALID: Swap-I/O waehrend Messung (36 Seiten, erlaubt 0) | `logs/037_bench__simd__simd_bench.log` |
| `bench__store__block_cache_bench` | FAIL | 22.4 | 3 Benchmarks x 3 Lauf/Laeufe (3 Einheiten, benchmark) \| INVALID: Swap-I/O waehrend Messung (7 Seiten, erlaubt 0) | `logs/038_bench__store__block_cache_bench.log` |
| `bench__store__lsm_commit_probe_bench` | FAIL | 86.8 | 1 Benchmarks x 3 Lauf/Laeufe (1 Einheiten, benchmark) \| INVALID: Swap-I/O waehrend Messung (3 Seiten, erlaubt 0) | `logs/039_bench__store__lsm_commit_probe_bench.log` |
| `bench__store__lsm_concurrency_bench` | FAIL | 43.3 | 5 Benchmarks x 5 Lauf/Laeufe (5 Einheiten, benchmark) \| INVALID: Swap-I/O waehrend Messung (8 Seiten, erlaubt 0) | `logs/040_bench__store__lsm_concurrency_bench.log` |
| `bench__store__memtable_bench` | FAIL | 15.3 | 2 Benchmarks x 3 Lauf/Laeufe (2 Einheiten, benchmark) \| INVALID: Swap-I/O waehrend Messung (159 Seiten, erlaubt 0) | `logs/041_bench__store__memtable_bench.log` |
| `bench__store__redb_comparative_bench` | FAIL | 300.7 | 9 Benchmarks x 3 Lauf/Laeufe (9 Einheiten, benchmark) \| INVALID: Swap-I/O waehrend Messung (20 Seiten, erlaubt 0) | `logs/042_bench__store__redb_comparative_bench.log` |
| `bench__store__sstable_bench` | FAIL | 96.6 | 8 Benchmarks x 3 Lauf/Laeufe (8 Einheiten, benchmark) \| INVALID: Swap-I/O waehrend Messung (7 Seiten, erlaubt 0) | `logs/043_bench__store__sstable_bench.log` |
| `bench__store__txn_bench` | FAIL | 54.2 | 7 Benchmarks x 3 Lauf/Laeufe (7 Einheiten, benchmark) \| INVALID: Swap-I/O waehrend Messung (4 Seiten, erlaubt 0) | `logs/044_bench__store__txn_bench.log` |
| `bench__store__wal_bench` | FAIL | 123.1 | 10 Benchmarks x 3 Lauf/Laeufe (10 Einheiten, benchmark) \| INVALID: Swap-I/O waehrend Messung (10 Seiten, erlaubt 0) | `logs/045_bench__store__wal_bench.log` |
| `bench__sys__sys_bench` | FAIL | 206.4 | 10 Benchmarks x 5 Lauf/Laeufe (10 Einheiten, benchmark) \| INVALID: Swap-I/O waehrend Messung (49 Seiten, erlaubt 0) | `logs/046_bench__sys__sys_bench.log` |
| `bench__testkit__testkit_bench` | FAIL | 15.4 | 2 Benchmarks x 3 Lauf/Laeufe (2 Einheiten, benchmark) \| INVALID: Swap-I/O waehrend Messung (4 Seiten, erlaubt 0) | `logs/047_bench__testkit__testkit_bench.log` |
| `bench__text__text_bench` | FAIL | 166.7 | 11 Benchmarks x 3 Lauf/Laeufe (11 Einheiten, benchmark) \| INVALID: Swap-I/O waehrend Messung (111 Seiten, erlaubt 0) | `logs/048_bench__text__text_bench.log` |
| `bench__types__types_bench` | FAIL | 52.9 | 8 Benchmarks x 3 Lauf/Laeufe (8 Einheiten, benchmark) \| INVALID: Swap-I/O waehrend Messung (3 Seiten, erlaubt 0) | `logs/049_bench__types__types_bench.log` |
| `bench__vector__acorn_vs_post_filter` | FAIL | 22.7 | 3 Benchmarks x 3 Lauf/Laeufe (3 Einheiten, benchmark) \| INVALID: Swap-I/O waehrend Messung (3 Seiten, erlaubt 0) | `logs/050_bench__vector__acorn_vs_post_filter.log` |
| `bench__vector__distance_bench` | FAIL | 353.7 | 48 Benchmarks x 3 Lauf/Laeufe (48 Einheiten, benchmark) \| INVALID: Swap-I/O waehrend Messung (16 Seiten, erlaubt 0) | `logs/051_bench__vector__distance_bench.log` |
| `bench__vector__distance_nan_impact_bench` | FAIL | 16.4 | 2 Benchmarks x 3 Lauf/Laeufe (2 Einheiten, benchmark) \| INVALID: Swap-I/O waehrend Messung (1 Seiten, erlaubt 0) | `logs/052_bench__vector__distance_nan_impact_bench.log` |
| `bench__vector__hnsw_bench` | FAIL | 635.9 | 5 Benchmarks x 3 Lauf/Laeufe (1 Einheiten, benchmark) \| INVALID: Swap-I/O waehrend Messung (18 Seiten, erlaubt 0) | `logs/053_bench__vector__hnsw_bench.log` |

## Abdeckungsmatrix (schlechtester Status je Crate; `-` = kein Schritt geplant = Evidenzluecke)

| Crate | stress | loom | miri | asan | tsan | fuzz |
|---|---|---|---|---|---|---|
| bench | - | - | - | - | - | - |
| crypto | - | - | - | - | - | - |
| graph | - | - | - | - | - | - |
| infer-http | - | - | - | - | - | - |
| ingest | - | - | - | - | - | - |
| simd | - | - | - | - | - | - |
| store | - | - | - | - | - | - |
| sys | - | - | - | - | - | - |
| testkit | - | - | - | - | - | - |
| text | - | - | - | - | - | - |
| types | - | - | - | - | - | - |
| vector | - | - | - | - | - | - |

## Criterion: 255 Benchmarks, 12 mit CV > 10 %, 2 NICHT BELASTBAR (CV > 30 % bzw. Einzellauf)

Kennzahl ist der Median der Lauf-Mediane (robust gegen Ausreisser), dazu Min..Max und MAD. Die 30 langsamsten; vollstaendig in `bench_results.csv`, jede Wiederholung in `bench_runs.csv`.

| Crate | Benchmark | Median | min..max | MAD | CV % | Durchsatz | Hinweise |
|---|---|---:|---:|---:|---:|---:|---|
| bench | a_sequential_write_1m/Contextra-LSM/1000000 | 8.86 s | 8.76 s..9.15 s | 104 ms | 2.3 | 1.13e+05 Elem/s | UNGUELTIG: Messbedingungen |
| bench | a_sequential_write_1m/redb/1000000 | 7.01 s | 6.99 s..7.23 s | 25.9 ms | 1.9 | 1.43e+05 Elem/s | UNGUELTIG: Messbedingungen |
| graph | binary_edge_regression/binary_edge_insert/n=100000_e=300000 | 3.4 s | 3.4 s..3.41 s | 6.76 ms | 0.2 | 8.81e+04 Elem/s | UNGUELTIG: Messbedingungen |
| store | lsm_commit_probe/single_writer_1put_per_commit | 2.3 s | 2.08 s..2.63 s | 218 ms | 11.8 | - | UNGUELTIG: Messbedingungen |
| graph | binary_edge_regression/binary_edge_insert_batch1000/n=100000_e=300000 | 1.48 s | 1.48 s..1.48 s | 2.07 ms | 0.2 | 2.02e+05 Elem/s | UNGUELTIG: Messbedingungen |
| bench | c_mixed_50_50_10k/redb/10000 | 898 ms | 808 ms..941 ms | 42.6 ms | 7.7 | 1.11e+04 Elem/s | UNGUELTIG: Messbedingungen |
| store | sequential_write/redb_sequential_write | 601 ms | 581 ms..628 ms | 19.7 ms | 4.0 | - | UNGUELTIG: Messbedingungen |
| bench | b_random_read_100k/Contextra-LSM/100000 | 523 ms | 522 ms..525 ms | 1.6 ms | 0.3 | 1.91e+05 Elem/s | UNGUELTIG: Messbedingungen |
| graph | binary_edge_regression/binary_edge_insert/n=20000_e=60000 | 466 ms | 465 ms..469 ms | 732 us | 0.5 | 1.29e+05 Elem/s | UNGUELTIG: Messbedingungen |
| store | sequential_write/contextra_store_sequential_write | 464 ms | 349 ms..500 ms | 35.9 ms | 18.0 | - | UNGUELTIG: Messbedingungen |
| bench | c_mixed_50_50_10k/Contextra-LSM/10000 | 346 ms | 340 ms..355 ms | 5.35 ms | 2.2 | 2.89e+04 Elem/s | UNGUELTIG: Messbedingungen |
| crypto | argon2id_derive/default_64mib_t3_p1 | 299 ms | 299 ms..300 ms | 395 us | 0.1 | - | UNGUELTIG: Messbedingungen |
| bench | e_recovery_time_1m/Contextra-LSM_unclean_wal_rest/1000000 | 266 ms | 253 ms..273 ms | 7.27 ms | 3.9 | 3.76e+06 Elem/s | UNGUELTIG: Messbedingungen |
| bench | b_random_read_100k/redb/100000 | 187 ms | 187 ms..188 ms | 176 us | 0.3 | 5.34e+05 Elem/s | UNGUELTIG: Messbedingungen |
| graph | binary_edge_regression/binary_edge_insert_batch1000/n=20000_e=60000 | 154 ms | 153 ms..154 ms | 211 us | 0.2 | 3.91e+05 Elem/s | UNGUELTIG: Messbedingungen |
| graph | binary_edge_regression/binary_edge_insert/n=5000_e=15000 | 91.2 ms | 91 ms..91.5 ms | 221 us | 0.2 | 1.64e+05 Elem/s | UNGUELTIG: Messbedingungen |
| store | E_ST1_Flush_Latency/with_merge_job | 71.8 ms | 70.7 ms..74.7 ms | 1.09 ms | 2.9 | - | UNGUELTIG: Messbedingungen |
| store | E_ST1_Flush_Latency/merge_paused | 65.8 ms | 64.7 ms..74.1 ms | 1.08 ms | 7.5 | - | UNGUELTIG: Messbedingungen |
| store | mixed_workload/redb_mixed_workload | 44.1 ms | 42.7 ms..47.8 ms | 1.39 ms | 5.8 | - | UNGUELTIG: Messbedingungen |
| store | mixed_workload/contextra_store_mixed_workload | 38.6 ms | 35.6 ms..42.7 ms | 3.06 ms | 9.1 | - | UNGUELTIG: Messbedingungen |
| crypto | aes_256_gcm_siv_encrypt/16777216 | 25.2 ms | 25.2 ms..25.2 ms | 1.43 us | 0.0 | 635 MiB/s | UNGUELTIG: Messbedingungen |
| crypto | aes_256_gcm_siv_decrypt/16777216 | 25 ms | 25 ms..25 ms | 21.8 us | 0.1 | 640 MiB/s | UNGUELTIG: Messbedingungen |
| store | sstable_build/streaming_build/5000 | 22.3 ms | 17.6 ms..22.5 ms | 234 us | 13.2 | 21.4 MiB/s | UNGUELTIG: Messbedingungen |
| graph | CSR_Mutation/compact_1000_pending/100000 | 21.8 ms | 21.7 ms..22 ms | 74.2 us | 0.6 | - | UNGUELTIG: Messbedingungen |
| graph | binary_edge_regression/binary_edge_insert_batch1000/n=5000_e=15000 | 17.6 ms | 17.5 ms..17.7 ms | 73.3 us | 0.6 | 8.52e+05 Elem/s | UNGUELTIG: Messbedingungen |
| store | lsm_open_close | 16.9 ms | 15.8 ms..19.6 ms | 603 us | 8.7 | - | UNGUELTIG: Messbedingungen |
| store | MemTable Concurrent Puts/old_first_byte_sharding | 16.4 ms | 16.3 ms..16.5 ms | 40.3 us | 0.3 | - | UNGUELTIG: Messbedingungen |
| bench | engine_open/reopen_2k_chunks | 15.8 ms | 15.8 ms..16.1 ms | 38.1 us | 1.0 | - | UNGUELTIG: Messbedingungen |
| store | LSM_Concurrent_Commits/commit_tps_writers/32 | 12.8 ms | 10.9 ms..14 ms | 1.21 ms | 11.4 | 2.51e+03 Elem/s | UNGUELTIG: Messbedingungen; SETUP_DOMINIERT: Arbeit x32, Zeit x1.25, Fixanteil ~79%: Bench |
| graph | binary_edge_regression/binary_edge_insert/n=1000_e=3000 | 12.5 ms | 12.5 ms..12.6 ms | 2.11 us | 0.3 | 2.4e+05 Elem/s | UNGUELTIG: Messbedingungen |

### Messfehler-Verdacht (Zahl misst nicht, was der Name verspricht)

| Crate | Benchmark | Median | Hinweis |
|---|---|---|---|
| store | LSM_Concurrent_Commits/commit_tps_writers/1 | 10.2 ms | SETUP_DOMINIERT: Arbeit x32, Zeit x1.25, Fixanteil ~79%: Bench misst Oeffnen/Schliessen, nicht die Last |
| store | LSM_Concurrent_Commits/commit_tps_writers/16 | 11.4 ms | SETUP_DOMINIERT: Arbeit x32, Zeit x1.25, Fixanteil ~79%: Bench misst Oeffnen/Schliessen, nicht die Last |
| store | LSM_Concurrent_Commits/commit_tps_writers/32 | 12.8 ms | SETUP_DOMINIERT: Arbeit x32, Zeit x1.25, Fixanteil ~79%: Bench misst Oeffnen/Schliessen, nicht die Last |
| store | LSM_Concurrent_Commits/commit_tps_writers/4 | 11 ms | SETUP_DOMINIERT: Arbeit x32, Zeit x1.25, Fixanteil ~79%: Bench misst Oeffnen/Schliessen, nicht die Last |

## Ressourcenverbrauch (Top 12 nach CPU-Zeit)

| Schritt | Wand s | CPU user s | CPU sys s | Spitzen-RSS MiB |
|---|---:|---:|---:|---:|
| `bench__bench__competitive_kv` | 2495.1 | 1618.8 | 250.7 | 1322.0 |
| `bench__graph__binary_edge_regression` | 1201.7 | 1120.6 | 50.2 | 79.3 |
| `bench__graph__csr_traversal_bench` | 1012.4 | 493.2 | 458.9 | 74.3 |
| `bench__vector__hnsw_bench` | 635.9 | 576.1 | 0.8 | 198.2 |
| `build__bench__competitive_kv` | 519.3 | 504.1 | 11.4 | 996.3 |
| `bench__simd__simd_bench` | 419.3 | 425.6 | 5.6 | 35.9 |
| `bench__vector__distance_bench` | 353.7 | 361.1 | 4.8 | 36.8 |
| `bench__text__text_bench` | 166.7 | 164.2 | 2.0 | 36.6 |
| `build__bench__engine_core_bench` | 135.6 | 132.3 | 2.3 | 676.3 |
| `build__store__redb_comparative_bench` | 115.4 | 112.5 | 2.2 | 632.6 |
| `build__store__sstable_bench` | 106.1 | 103.2 | 2.2 | 614.8 |
| `build__store__wal_bench` | 102.8 | 100.2 | 1.9 | 604.7 |

## Evidenz-Vollstaendigkeit

| Gruppe | geplant | PASS/INFO | rot (FAIL/TIMEOUT/PARTIAL/UNGUELTIG/ABGEBROCHEN) | Luecke (SKIPPED) |
|---|---|---|---|---|
| setup | 5 | 5 | 0 | 0 |
| build | 25 | 25 | 0 | 0 |
| bench | 25 | 1 | 24 | 0 |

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
| setup | `cargo_fetch` | PASS | 0.4 | 0.0 | 0.0 | Abhaengigkeiten offline im Cache vorhanden |
| setup | `messumgebung` | INFO | 3.7 | 0.0 | 0.0 | Swap belegt (2417 MiB), aber ruhend (0 Seiten I/O -> kein Messabbruch); RLIMIT_MEMLOCK hard=8192 KiB: mlock(FailClosed) in sys_bench/Complia |
| build | `build__bench__competitive_kv` | PASS | 519.3 | 515.5 | 996.3 |  |
| build | `build__bench__engine_core_bench` | PASS | 135.6 | 134.6 | 676.3 |  |
| build | `build__crypto__crypto_benchmarks` | PASS | 66.0 | 65.4 | 524.1 |  |
| build | `build__graph__binary_edge_regression` | PASS | 48.7 | 48.2 | 355.5 |  |
| build | `build__graph__csr_traversal_bench` | PASS | 0.4 | 0.3 | 66.8 |  |
| build | `build__infer-http__ollama_bench` | PASS | 71.6 | 70.7 | 392.1 |  |
| build | `build__ingest__bm_ingest` | PASS | 61.0 | 60.4 | 359.3 |  |
| build | `build__simd__simd_bench` | PASS | 46.5 | 46.0 | 342.2 |  |
| build | `build__store__block_cache_bench` | PASS | 90.6 | 89.8 | 968.8 |  |
| build | `build__store__lsm_commit_probe_bench` | PASS | 99.0 | 98.2 | 589.2 |  |
| build | `build__store__lsm_concurrency_bench` | PASS | 98.0 | 97.5 | 594.0 |  |
| build | `build__store__memtable_bench` | PASS | 46.3 | 45.9 | 378.9 |  |
| build | `build__store__redb_comparative_bench` | PASS | 115.4 | 114.7 | 632.6 |  |
| build | `build__store__sstable_bench` | PASS | 106.1 | 105.4 | 614.8 |  |
| build | `build__store__txn_bench` | PASS | 48.7 | 48.4 | 393.4 |  |
| build | `build__store__wal_bench` | PASS | 102.8 | 102.1 | 604.7 |  |
| build | `build__sys__sys_bench` | PASS | 64.9 | 64.3 | 520.0 |  |
| build | `build__testkit__testkit_bench` | PASS | 43.2 | 42.8 | 344.0 |  |
| build | `build__text__text_bench` | PASS | 77.5 | 76.6 | 434.4 |  |
| build | `build__types__types_bench` | PASS | 49.2 | 48.6 | 349.5 |  |
| build | `build__vector__acorn_vs_post_filter` | PASS | 45.6 | 45.2 | 341.7 |  |
| build | `build__vector__distance_bench` | PASS | 46.9 | 46.5 | 354.4 |  |
| build | `build__vector__distance_nan_impact_bench` | PASS | 45.5 | 45.1 | 342.5 |  |
| build | `build__vector__hnsw_bench` | PASS | 50.9 | 50.5 | 354.5 |  |
| build | `build__vector__sq8_bench` | PASS | 46.5 | 46.0 | 335.8 |  |
| bench | `bench__bench__competitive_kv` | FAIL | 2495.1 | 1869.5 | 1322.0 | 12 Benchmarks x 3 Lauf/Laeufe (12 Einheiten, benchmark) \| INVALID: Swap-I/O waehrend Messung (6676 Seiten, erlaubt 0) |
| bench | `bench__bench__engine_core_bench` | FAIL | 243.8 | 102.0 | 35.7 | 9 Benchmarks x 3 Lauf/Laeufe (9 Einheiten, benchmark) \| INVALID: Swap-I/O waehrend Messung (13 Seiten, erlaubt 0) |
| bench | `bench__crypto__crypto_benchmarks` | FAIL | 92.6 | 94.9 | 68.4 | 11 Benchmarks x 3 Lauf/Laeufe (11 Einheiten, benchmark) \| INVALID: Swap-I/O waehrend Messung (8 Seiten, erlaubt 0) |
| bench | `bench__graph__binary_edge_regression` | FAIL | 1201.7 | 1170.8 | 79.3 | 12 Benchmarks x 3 Lauf/Laeufe (12 Einheiten, benchmark) \| INVALID: Swap-I/O waehrend Messung (323 Seiten, erlaubt 0) |
| bench | `bench__graph__csr_traversal_bench` | FAIL | 1012.4 | 952.1 | 74.3 | 14 Benchmarks x 3 Lauf/Laeufe (1 Einheiten, benchmark) \| INVALID: Swap-I/O waehrend Messung (67 Seiten, erlaubt 0) |
| bench | `bench__infer-http__ollama_bench` | FAIL | 14.8 | 14.9 | 35.8 | 2 Benchmarks x 3 Lauf/Laeufe (2 Einheiten, benchmark) \| INVALID: Swap-I/O waehrend Messung (17 Seiten, erlaubt 0) |
| bench | `bench__ingest__bm_ingest` | FAIL | 8.4 | 8.4 | 35.8 | 1 Benchmarks x 3 Lauf/Laeufe (1 Einheiten, benchmark) \| INVALID: Swap-I/O waehrend Messung (4 Seiten, erlaubt 0) |
| bench | `bench__simd__simd_bench` | FAIL | 419.3 | 431.2 | 35.9 | 56 Benchmarks x 3 Lauf/Laeufe (56 Einheiten, benchmark) \| INVALID: Swap-I/O waehrend Messung (36 Seiten, erlaubt 0) |
| bench | `bench__store__block_cache_bench` | FAIL | 22.4 | 97.8 | 36.2 | 3 Benchmarks x 3 Lauf/Laeufe (3 Einheiten, benchmark) \| INVALID: Swap-I/O waehrend Messung (7 Seiten, erlaubt 0) |
| bench | `bench__store__lsm_commit_probe_bench` | FAIL | 86.8 | 4.4 | 36.1 | 1 Benchmarks x 3 Lauf/Laeufe (1 Einheiten, benchmark) \| INVALID: Swap-I/O waehrend Messung (3 Seiten, erlaubt 0) |
| bench | `bench__store__lsm_concurrency_bench` | FAIL | 43.3 | 6.2 | 36.2 | 5 Benchmarks x 5 Lauf/Laeufe (5 Einheiten, benchmark) \| INVALID: Swap-I/O waehrend Messung (8 Seiten, erlaubt 0) |
| bench | `bench__store__memtable_bench` | FAIL | 15.3 | 54.1 | 36.2 | 2 Benchmarks x 3 Lauf/Laeufe (2 Einheiten, benchmark) \| INVALID: Swap-I/O waehrend Messung (159 Seiten, erlaubt 0) |
| bench | `bench__store__redb_comparative_bench` | FAIL | 300.7 | 70.2 | 45.2 | 9 Benchmarks x 3 Lauf/Laeufe (9 Einheiten, benchmark) \| INVALID: Swap-I/O waehrend Messung (20 Seiten, erlaubt 0) |
| bench | `bench__store__sstable_bench` | FAIL | 96.6 | 61.0 | 36.3 | 8 Benchmarks x 3 Lauf/Laeufe (8 Einheiten, benchmark) \| INVALID: Swap-I/O waehrend Messung (7 Seiten, erlaubt 0) |
| bench | `bench__store__txn_bench` | FAIL | 54.2 | 55.7 | 52.3 | 7 Benchmarks x 3 Lauf/Laeufe (7 Einheiten, benchmark) \| INVALID: Swap-I/O waehrend Messung (4 Seiten, erlaubt 0) |
| bench | `bench__store__wal_bench` | FAIL | 123.1 | 32.8 | 36.4 | 10 Benchmarks x 3 Lauf/Laeufe (10 Einheiten, benchmark) \| INVALID: Swap-I/O waehrend Messung (10 Seiten, erlaubt 0) |
| bench | `bench__sys__sys_bench` | FAIL | 206.4 | 69.6 | 36.5 | 10 Benchmarks x 5 Lauf/Laeufe (10 Einheiten, benchmark) \| INVALID: Swap-I/O waehrend Messung (49 Seiten, erlaubt 0) |
| bench | `bench__testkit__testkit_bench` | FAIL | 15.4 | 15.8 | 36.5 | 2 Benchmarks x 3 Lauf/Laeufe (2 Einheiten, benchmark) \| INVALID: Swap-I/O waehrend Messung (4 Seiten, erlaubt 0) |
| bench | `bench__text__text_bench` | FAIL | 166.7 | 166.2 | 36.6 | 11 Benchmarks x 3 Lauf/Laeufe (11 Einheiten, benchmark) \| INVALID: Swap-I/O waehrend Messung (111 Seiten, erlaubt 0) |
| bench | `bench__types__types_bench` | FAIL | 52.9 | 54.5 | 78.0 | 8 Benchmarks x 3 Lauf/Laeufe (8 Einheiten, benchmark) \| INVALID: Swap-I/O waehrend Messung (3 Seiten, erlaubt 0) |
| bench | `bench__vector__acorn_vs_post_filter` | FAIL | 22.7 | 23.1 | 36.7 | 3 Benchmarks x 3 Lauf/Laeufe (3 Einheiten, benchmark) \| INVALID: Swap-I/O waehrend Messung (3 Seiten, erlaubt 0) |
| bench | `bench__vector__distance_bench` | FAIL | 353.7 | 365.9 | 36.8 | 48 Benchmarks x 3 Lauf/Laeufe (48 Einheiten, benchmark) \| INVALID: Swap-I/O waehrend Messung (16 Seiten, erlaubt 0) |
| bench | `bench__vector__distance_nan_impact_bench` | FAIL | 16.4 | 16.5 | 37.0 | 2 Benchmarks x 3 Lauf/Laeufe (2 Einheiten, benchmark) \| INVALID: Swap-I/O waehrend Messung (1 Seiten, erlaubt 0) |
| bench | `bench__vector__hnsw_bench` | FAIL | 635.9 | 576.9 | 198.2 | 5 Benchmarks x 3 Lauf/Laeufe (1 Einheiten, benchmark) \| INVALID: Swap-I/O waehrend Messung (18 Seiten, erlaubt 0) |
| bench | `bench__vector__sq8_bench` | PASS | 29.4 | 30.1 | 37.0 | 4 Benchmarks x 3 Lauf/Laeufe (4 Einheiten, benchmark) |
