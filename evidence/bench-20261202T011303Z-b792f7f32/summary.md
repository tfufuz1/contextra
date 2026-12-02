# Contextra Benchmark und Belastungstest

- Commit `b792f7f32` (2026-12-02 00:35:33 +0100), Branch `main`, ungespeicherte Aenderungen: True, Cargo.lock `26884de71333`, reproduzierbar: NEIN
- Start 2026-12-02T01:13:03+00:00, Dauer 372.3 min, Profil `laptop`, Wiederholungen je Bench 3 (adaptiv bis 5 bei CV > 30 %)
- Host: Linux-7.3.3-1-liquorix-amd64-x86_64-with-glibc2.41 | 8 CPUs | 9 GiB RAM
- CPU: AMD Ryzen 5 3500U with Radeon Vega Mobile Gfx
- Toolchain: rustc 1.89.0 (29483883e 2025-08-04)
- Messverzeichnis: `<REPO>/evidence/bench-20261202T011303Z-b792f7f32/tmp`, fsync wirksam: True
- native: False, Overflow-Checks aus: False, tune: False

## Gesamt

- **FAIL**: 31
- **TIMEOUT**: 1
- **PARTIAL**: 2
- **SKIPPED**: 8
- **INFO**: 4
- **PASS**: 101

**Warnungen zur Messumgebung:**
- Swap belegt (1238 MiB), aber ruhend (0 Seiten I/O -> kein Messabbruch)
- RLIMIT_MEMLOCK hard=8192 KiB: mlock(FailClosed) in sys_bench/Compliance-Profil scheitert wahrscheinlich (limits.conf / `ulimit -Hl unlimited`)
- Arbeitsbaum dirty: Lauf nicht exakt reproduzierbar (worktree.patch liegt bei)

## Rote Schritte, Abbrueche und Luecken

| Schritt | Status | Sek | Detail | Log |
|---|---|---|---|---|
| `clippy` | FAIL | 320.4 | 11/20 Crates gruen; rot: contextra(4), bench(22), db(6), engine(47), graph(121), mcp(23), mvcc(2), store(143), text(120) | `logs/039_clippy.log` |
| `stress__store` | FAIL | 1758.6 | 0 Tests, 0 rot, 0 flaky, 1 Hang/Timeout/Crash, 2 Laeufe [nextest +fast-build], Features ['fault-injection', 'inspect', 'legacy-wal-key', 'test-hooks'] | `logs/044_stress__store.log` |
| `stress__vector` | FAIL | 58.2 | Build der Tests fehlgeschlagen: error: target `diskann_corruption_fallback_test` in package `contextra-vector` requires the features: `experimental-diskann` \| FEATURE-DEFEKT: Ziel braucht Features `experimental-diskann` | `logs/045_stress__vector.log` |
| `stress__graph` | FAIL | 608.1 | 0 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 2 Laeufe [nextest +fast-build] | `logs/047_stress__graph.log` |
| `stress__db` | FAIL | 846.2 | 0 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 2 Laeufe [nextest +fast-build], nicht kompilierbare Ziele: ['diskann_collection_fallback'], Features ['experimental-diskann'] | `logs/049_stress__db.log` |
| `stress__engine` | FAIL | 776.7 | 0 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 2 Laeufe [nextest +fast-build] | `logs/050_stress__engine.log` |
| `stress__contextra` | FAIL | 370.8 | 0 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 2 Laeufe [nextest +fast-build] | `logs/054_stress__contextra.log` |
| `stress__mcp` | FAIL | 306.9 | 0 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 2 Laeufe [nextest +fast-build] | `logs/056_stress__mcp.log` |
| `stress__testkit` | FAIL | 32.3 | 0 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 2 Laeufe [nextest +fast-build] | `logs/060_stress__testkit.log` |
| `bench__types__types_bench` | FAIL | 0.8 | Criterion lieferte keine Daten (Ziel lief, aber keine estimates.json) | `logs/081_bench__types__types_bench.log` |
| `harness_build` | FAIL | 182.8 | error[E0308]: mismatched types \| error: could not compile `contextra-bench` (lib) due to 1 previous error | `logs/094_harness_build.log` |
| `loom__engine` | FAIL | 136.0 | error[E0658]: `&contextra_sync::Arc<SnapshotRegistry>` cannot be used as the type of `self` without the `arbitrary_self_types` feature \| error[E0658]: `&contextra_sync::Arc<SnapshotRegistry>` cannot be used as the type of `self` without the `arbitrary_self_types` feature \| error[E0658]: `&contextra_ | `logs/102_loom__engine.log` |
| `loom__mvcc` | FAIL | 74.3 | error[E0432]: unresolved import `crate::sync::AtomicWaker` \| error: could not compile `tokio` (lib) due to 1 previous error (0 ok, tests) | `logs/104_loom__mvcc.log` |
| `loom__store` | FAIL | 69.9 | error[E0658]: `&contextra_sync::Arc<SnapshotRegistry>` cannot be used as the type of `self` without the `arbitrary_self_types` feature \| error[E0658]: `&contextra_sync::Arc<SnapshotRegistry>` cannot be used as the type of `self` without the `arbitrary_self_types` feature \| error[E0658]: `&contextra_ | `logs/105_loom__store.log` |
| `loom__testkit` | FAIL | 65.3 | ATTRAPPE: 8 Loom-Tests gruen, pruefen aber nicht den Produktionscode: loom_erasure: importiert keinen Produktionscode (contextra_testkit) | `logs/107_loom__testkit.log` |
| `loom__vector` | FAIL | 9.2 | error[E0308]: mismatched types \| error: could not compile `contextra-vector` (lib) due to 1 previous error (0 ok, tests) | `logs/108_loom__vector.log` |
| `miri__store__sb` | FAIL | 100.5 | error: aborting due to 1 previous error; 11 warnings emitted \| error: test failed, to rerun pass `-p contextra-store --lib` \| error: 1 target failed: (0 ok) | `logs/116_miri__store__sb.log` |
| `miri__store__tb` | FAIL | 391.0 | error: aborting due to 1 previous error; 11 warnings emitted \| error: test failed, to rerun pass `-p contextra-store --lib` \| error: 1 target failed: (0 ok) | `logs/117_miri__store__tb.log` |
| `san__asan__store` | FAIL | 144.4 | error[E0599]: no associated function or constant named `legacy_integrity_key_for_test` found for struct `Wal` in the current scope \| error[E0599]: no associated function or constant named `legacy_integrity_key_for_test` found for struct `Wal` in the current scope \| error[E0599]: no associated functi | `logs/118_san__asan__store.log` |
| `miri__sys__sb` | FAIL | 33.5 | error: aborting due to 1 previous error \| error: test failed, to rerun pass `-p contextra-sys --lib` \| error: 1 target failed: (0 ok) | `logs/119_miri__sys__sb.log` |
| `miri__sys__tb` | FAIL | 3.2 | error: aborting due to 1 previous error \| error: test failed, to rerun pass `-p contextra-sys --lib` \| error: 1 target failed: (0 ok) | `logs/120_miri__sys__tb.log` |
| `san__tsan__engine` | FAIL | 957.1 | error: test failed, to rerun pass `-p contextra-engine --test integration` \| error: 1 target failed: (244 ok)  | `logs/122_san__tsan__engine.log` |
| `san__tsan__store` | FAIL | 73.3 | error[E0599]: no associated function or constant named `legacy_integrity_key_for_test` found for struct `Wal` in the current scope \| error[E0599]: no associated function or constant named `legacy_integrity_key_for_test` found for struct `Wal` in the current scope \| error[E0599]: no associated functi | `logs/125_san__tsan__store.log` |
| `san__tsan__vector` | FAIL | 26.4 | error[E0308]: mismatched types \| error: could not compile `contextra-vector` (lib) due to 1 previous error (0 ok)  | `logs/126_san__tsan__vector.log` |
| `fuzz__crypto__wal_hmac_chain_verify_fuzz` | FAIL | 0.1 | error: failed to parse manifest at `<REPO>/crates/contextra-crypto/fuzz/Cargo.toml` | `logs/128_fuzz__crypto__wal_hmac_chain_verify_fuzz.log` |
| `fuzz__mcp__fuzz_jsonrpc_parsing` | FAIL | 0.1 | error: failed to parse manifest at `<REPO>/crates/contextra-mcp/fuzz/Cargo.toml` | `logs/131_fuzz__mcp__fuzz_jsonrpc_parsing.log` |
| `fuzz__mcp__fuzz_prompt_injection_guard` | FAIL | 0.1 | error: failed to parse manifest at `<REPO>/crates/contextra-mcp/fuzz/Cargo.toml` | `logs/132_fuzz__mcp__fuzz_prompt_injection_guard.log` |
| `fuzz__text__fuzz_bm25_tokenize` | FAIL | 0.1 | error: failed to parse manifest at `<REPO>/crates/contextra-text/fuzz/Cargo.toml` | `logs/143_fuzz__text__fuzz_bm25_tokenize.log` |
| `fuzz__text__fuzz_tokenizer_smoke` | FAIL | 0.1 | error: failed to parse manifest at `<REPO>/crates/contextra-text/fuzz/Cargo.toml` | `logs/144_fuzz__text__fuzz_tokenizer_smoke.log` |
| `fuzz__vector__fuzz_hnsw_persistence` | FAIL | 0.1 | error: failed to parse manifest at `<REPO>/crates/contextra-vector/fuzz/Cargo.toml` | `logs/145_fuzz__vector__fuzz_hnsw_persistence.log` |
| `fuzz__vector__hnsw_insert_search` | FAIL | 0.1 | error: failed to parse manifest at `<REPO>/crates/contextra-vector/fuzz/Cargo.toml` | `logs/146_fuzz__vector__hnsw_insert_search.log` |
| `san__tsan__graph` | TIMEOUT | 1200.2 | Zeitlimit 20 min | `logs/123_san__tsan__graph.log` |
| `bench__bench__competitive_kv` | PARTIAL | 1800.2 | 4 Benchmarks x 1 Lauf/Laeufe >1800s je Lauf (Teilergebnisse gesichert). | `logs/063_bench__bench__competitive_kv.log` |
| `bench__graph__binary_edge_regression` | PARTIAL | 1800.2 | 9 Benchmarks x 1 Lauf/Laeufe >1800s je Lauf (Teilergebnisse gesichert). | `logs/066_bench__graph__binary_edge_regression.log` |
| `harness_cli_probe` | SKIPPED | 0.0 | Voraussetzung `harness_build` ist FAIL (error[E0308]: mismatched types \| error: could not compile `contextra-bench` (lib) due to 1 previous ) | `logs/095_harness_cli_probe.log` |
| `harness_synthetisch` | SKIPPED | 0.0 | Voraussetzung `harness_cli_probe` ist SKIPPED (Voraussetzung `harness_build` ist FAIL (error[E0308]: mismatched types \| error: could not compile `c) | `logs/096_harness_synthetisch.log` |
| `harness_ann_synthetisch` | SKIPPED | 0.0 | Voraussetzung `harness_cli_probe` ist SKIPPED (Voraussetzung `harness_build` ist FAIL (error[E0308]: mismatched types \| error: could not compile `c) | `logs/097_harness_ann_synthetisch.log` |
| `harness_scale__2000` | SKIPPED | 0.0 | Voraussetzung `harness_cli_probe` ist SKIPPED (Voraussetzung `harness_build` ist FAIL (error[E0308]: mismatched types \| error: could not compile `c) | `logs/098_harness_scale__2000.log` |
| `harness_scale__10000` | SKIPPED | 0.0 | Voraussetzung `harness_cli_probe` ist SKIPPED (Voraussetzung `harness_build` ist FAIL (error[E0308]: mismatched types \| error: could not compile `c) | `logs/099_harness_scale__10000.log` |
| `harness_scale__25000` | SKIPPED | 0.0 | Voraussetzung `harness_cli_probe` ist SKIPPED (Voraussetzung `harness_build` ist FAIL (error[E0308]: mismatched types \| error: could not compile `c) | `logs/100_harness_scale__25000.log` |
| `loom__crypto` | SKIPPED | 0.0 | LUECKE: keine Loom-Modelle (kein tests/loom_*.rs, kein `loom` in src); Concurrency nur per Stress/TSan | `logs/101_loom__crypto.log` |
| `loom__graph` | SKIPPED | 0.0 | LUECKE: keine Loom-Modelle (kein tests/loom_*.rs, kein `loom` in src); Concurrency nur per Stress/TSan | `logs/103_loom__graph.log` |

## Abdeckungsmatrix (schlechtester Status je Crate; `-` = kein Schritt geplant = Evidenzluecke)

| Crate | stress | loom | miri | asan | tsan | fuzz |
|---|---|---|---|---|---|---|
| arch-tests | PASS | - | PASS | PASS | - | - |
| bench | PASS | - | - | - | - | - |
| checkpoint | PASS | - | - | - | - | - |
| contextra | FAIL | - | - | - | - | - |
| crypto | PASS | SKIPPED | - | - | - | FAIL |
| db | FAIL | - | - | - | - | PASS |
| engine | FAIL | FAIL | - | - | FAIL | - |
| graph | FAIL | SKIPPED | - | - | TIMEOUT | PASS |
| mcp | FAIL | - | - | - | - | FAIL |
| mvcc | PASS | FAIL | - | - | PASS | - |
| ports | PASS | - | - | - | - | - |
| rank | PASS | - | - | - | - | - |
| simd | PASS | - | PASS | PASS | - | - |
| store | FAIL | FAIL | FAIL | FAIL | FAIL | PASS |
| sync | PASS | PASS | - | - | - | - |
| sys | PASS | - | FAIL | PASS | - | - |
| testkit | FAIL | FAIL | - | - | - | - |
| text | PASS | - | - | - | - | FAIL |
| types | PASS | - | - | - | - | - |
| vector | FAIL | FAIL | - | - | FAIL | FAIL |

Crates mit `unsafe` (Anzahl) und Miri-Abdeckung: simd=335, sys=18, arch-tests=15, store=1

## Criterion: 248 Benchmarks, 42 mit CV > 10 %, 45 NICHT BELASTBAR (CV > 30 % bzw. Einzellauf)

Kennzahl ist der Median der Lauf-Mediane (robust gegen Ausreisser), dazu Min..Max und MAD. Die 30 langsamsten; vollstaendig in `bench_results.csv`, jede Wiederholung in `bench_runs.csv`.

| Crate | Benchmark | Median | min..max | MAD | CV % | Durchsatz | Hinweise |
|---|---|---:|---:|---:|---:|---:|---|
| bench | a_sequential_write_1m/Contextra-LSM/1000000 | 11.7 s | - | - | - | 8.53e+04 Elem/s | EINZELLAUF |
| bench | a_sequential_write_1m/redb/1000000 | 7.77 s | - | - | - | 1.29e+05 Elem/s | EINZELLAUF |
| graph | binary_edge_regression/hyperedge_2ary_insert/n=5000_e=15000 | 7.73 s | - | - | - | 1.94e+03 Elem/s | EINZELLAUF |
| store | lsm_commit_probe/single_writer_1put_per_commit | 5.47 s | 5.36 s..5.94 s | 112 ms | 5.6 | - |  |
| store | sequential_write/redb_sequential_write | 639 ms | 620 ms..657 ms | 17.7 ms | 2.9 | - |  |
| store | sequential_write/contextra_store_sequential_write | 621 ms | 610 ms..625 ms | 4.13 ms | 1.2 | - |  |
| graph | binary_edge_regression/binary_edge_insert/n=20000_e=60000 | 236 ms | - | - | - | 2.54e+05 Elem/s | EINZELLAUF |
| graph | binary_edge_regression/hyperedge_2ary_insert/n=1000_e=3000 | 234 ms | - | - | - | 1.28e+04 Elem/s | EINZELLAUF |
| bench | b_random_read_100k/Contextra-LSM/100000 | 178 ms | - | - | - | 5.61e+05 Elem/s | EINZELLAUF |
| bench | b_random_read_100k/redb/100000 | 119 ms | - | - | - | 8.4e+05 Elem/s | EINZELLAUF |
| store | mixed_workload/contextra_store_mixed_workload | 88.1 ms | 82.7 ms..90.6 ms | 2.55 ms | 4.7 | - |  |
| store | lsm_open_close | 50.5 ms | 49.6 ms..58.5 ms | 809 us | 9.3 | - |  |
| graph | binary_edge_regression/binary_edge_insert/n=5000_e=15000 | 48.9 ms | - | - | - | 3.07e+05 Elem/s | EINZELLAUF |
| store | mixed_workload/redb_mixed_workload | 48.2 ms | 47.7 ms..51.8 ms | 495 us | 4.6 | - |  |
| vector | Partial_Rebuild_Recall_Regression_Curve/rebuild_region_recall_k10/10pct_deleted | 27.5 ms | 27.4 ms..27.9 ms | 64.6 us | 0.9 | - |  |
| vector | Partial_Rebuild_Recall_Regression_Curve/rebuild_region_recall_k10/0pct_deleted | 23.2 ms | 23.2 ms..24.1 ms | 79.4 us | 2.1 | - |  |
| rank | rank_fusion/rrf_fuse/8lists_10000docs | 22.6 ms | 21.6 ms..22.6 ms | 35.5 us | 2.0 | - |  |
| vector | Partial_Rebuild_Recall_Regression_Curve/rebuild_region_recall_k10/30pct_deleted | 22.1 ms | 21.9 ms..22.2 ms | 56.1 us | 0.5 | - |  |
| store | sstable_build/streaming_build/5000 | 19.6 ms | 15.8 ms..20.2 ms | 597 us | 12.8 | 24.4 MiB/s |  |
| crypto | aes_256_gcm_siv_decrypt/16777216 | 18.1 ms | 18 ms..18.2 ms | 65 us | 0.6 | 885 MiB/s |  |
| crypto | aes_256_gcm_siv_encrypt/16777216 | 18.1 ms | 18 ms..18.2 ms | 73.3 us | 0.5 | 886 MiB/s |  |
| rank | rank_fusion/rrf_fuse/4lists_10000docs | 15.5 ms | 14.9 ms..15.7 ms | 173 us | 2.4 | - |  |
| vector | Partial_Rebuild_Recall_Regression_Curve/rebuild_region_recall_k10/50pct_deleted | 15 ms | 14.9 ms..15.7 ms | 48.8 us | 3.0 | - |  |
| store | WAL_GroupCommit_Throughput/append_batch_concurrency/window_0us_producers_128 | 12 ms | 9.92 ms..13.5 ms | 1.49 ms | 13.1 | 1.07e+04 Elem/s |  |
| store | MemTable Concurrent Puts/old_first_byte_sharding | 12 ms | 11.8 ms..12.5 ms | 168 us | 3.0 | - |  |
| rank | rank_fusion/rrf_fuse/2lists_10000docs | 11.5 ms | 11.4 ms..12 ms | 78.9 us | 2.4 | - |  |
| store | WAL_GroupCommit_Throughput/append_batch_concurrency/window_0us_producers_32 | 11.4 ms | 10.2 ms..14.6 ms | 855 us | 15.0 | 2.81e+03 Elem/s |  |
| store | WAL_GroupCommit_Throughput/append_batch_concurrency/window_500us_producers_128 | 10.5 ms | 10.1 ms..10.9 ms | 291 us | 3.0 | 1.22e+04 Elem/s |  |
| store | WAL_GroupCommit_Throughput/append_batch_concurrency/window_100us_producers_128 | 10.4 ms | 10.1 ms..11.4 ms | 246 us | 4.7 | 1.24e+04 Elem/s |  |
| store | WAL_GroupCommit_Throughput/append_batch_concurrency/window_500us_producers_32 | 10.3 ms | 9.76 ms..12.7 ms | 315 us | 11.2 | 3.09e+03 Elem/s |  |

### Messfehler-Verdacht (Zahl misst nicht, was der Name verspricht)

| Crate | Benchmark | Median | Hinweis |
|---|---|---|---|
| store | LSM_Concurrent_Commits/commit_tps_writers/1 | 5.51 ms | SETUP_DOMINIERT: Arbeit x32, Zeit x1.13, Fixanteil ~88%: Bench misst Oeffnen/Schliessen, nicht die Last |
| store | LSM_Concurrent_Commits/commit_tps_writers/16 | 5.65 ms | SETUP_DOMINIERT: Arbeit x32, Zeit x1.13, Fixanteil ~88%: Bench misst Oeffnen/Schliessen, nicht die Last |
| store | LSM_Concurrent_Commits/commit_tps_writers/32 | 6.23 ms | SETUP_DOMINIERT: Arbeit x32, Zeit x1.13, Fixanteil ~88%: Bench misst Oeffnen/Schliessen, nicht die Last |
| store | LSM_Concurrent_Commits/commit_tps_writers/4 | 6.29 ms | SETUP_DOMINIERT: Arbeit x32, Zeit x1.13, Fixanteil ~88%: Bench misst Oeffnen/Schliessen, nicht die Last |

## Stress / Belastungstests (Release, mehrere Laeufe)

| Crate | Status | Tests | Laeufe | rot | flaky | Hang/Crash | Detail |
|---|---|---|---|---|---|---|---|
| mvcc | PASS | 0 | 2 | 0 | 0 | 0 | 0 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 2 Laeufe [nextest +fast-build] |
| store | FAIL | 0 | 2 | 0 | 0 | 1 | 0 Tests, 0 rot, 0 flaky, 1 Hang/Timeout/Crash, 2 Laeufe [nextest +fast-build], Features ['fault-injection', 'inspect', 'legacy-wal-key', 'test-hooks'] |
| vector | FAIL | - | - | - | - | - | Build der Tests fehlgeschlagen: error: target `diskann_corruption_fallback_test` in package `contextra-vector` requires the features: `experimental-diskann` \| F |
| simd | PASS | 0 | 2 | 0 | 0 | 0 | 0 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 2 Laeufe [nextest +fast-build] |
| graph | FAIL | 0 | 2 | 0 | 0 | 0 | 0 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 2 Laeufe [nextest +fast-build] |
| sys | PASS | 0 | 2 | 0 | 0 | 0 | 0 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 2 Laeufe [nextest +fast-build] |
| db | FAIL | 0 | 2 | 0 | 0 | 0 | 0 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 2 Laeufe [nextest +fast-build], nicht kompilierbare Ziele: ['diskann_collection_fallback'], Features ['experiment |
| engine | FAIL | 0 | 2 | 0 | 0 | 0 | 0 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 2 Laeufe [nextest +fast-build] |
| arch-tests | PASS | 0 | 2 | 0 | 0 | 0 | 0 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 2 Laeufe [nextest +fast-build] |
| bench | PASS | 0 | 2 | 0 | 0 | 0 | 0 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 2 Laeufe [nextest +fast-build] |
| checkpoint | PASS | 0 | 2 | 0 | 0 | 0 | 0 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 2 Laeufe [nextest +fast-build] |
| contextra | FAIL | 0 | 2 | 0 | 0 | 0 | 0 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 2 Laeufe [nextest +fast-build] |
| crypto | PASS | 0 | 2 | 0 | 0 | 0 | 0 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 2 Laeufe [nextest +fast-build] |
| mcp | FAIL | 0 | 2 | 0 | 0 | 0 | 0 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 2 Laeufe [nextest +fast-build] |
| ports | PASS | 0 | 2 | 0 | 0 | 0 | 0 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 2 Laeufe [nextest +fast-build] |
| rank | PASS | 0 | 2 | 0 | 0 | 0 | 0 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 2 Laeufe [nextest +fast-build] |
| sync | PASS | 0 | 2 | 0 | 0 | 0 | 0 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 2 Laeufe [nextest +fast-build] |
| testkit | FAIL | 0 | 2 | 0 | 0 | 0 | 0 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 2 Laeufe [nextest +fast-build] |
| text | PASS | 0 | 2 | 0 | 0 | 0 | 0 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 2 Laeufe [nextest +fast-build], Features ['inspect'] |
| types | PASS | 0 | 2 | 0 | 0 | 0 | 0 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 2 Laeufe [nextest +fast-build] |

### Rote, flaky und haengende Tests

| Crate | Test | Art | Ergebnisse | Meldung |
|---|---|---|---|---|
| store | - | hang | t1#2: Speicherlimit 4.5 GiB ueberschritten (Peak 4.5 GiB) |  |

## Ressourcenverbrauch (Top 12 nach CPU-Zeit)

| Schritt | Wand s | CPU user s | CPU sys s | Spitzen-RSS MiB |
|---|---:|---:|---:|---:|
| `san__tsan__engine` | 957.1 | 1664.3 | 50.0 | 1290.7 |
| `stress__store` | 1758.6 | 1124.0 | 222.3 | 4610.3 |
| `stress__graph` | 608.1 | 834.1 | 88.1 | 886.6 |
| `bench__vector__partial_rebuild_recall_bench` | 817.5 | 810.0 | 3.0 | 134.3 |
| `bench__simd__simd_bench` | 677.7 | 746.1 | 4.1 | 65.2 |
| `bench__vector__distance_bench` | 610.7 | 663.3 | 3.5 | 70.8 |
| `build__bench__competitive_kv` | 617.7 | 581.5 | 28.1 | 858.9 |
| `stress__engine` | 776.7 | 503.8 | 24.8 | 1125.3 |
| `fuzz__db__rrf_fusion` | 481.7 | 439.8 | 36.3 | 1924.2 |
| `stress__db` | 846.2 | 419.0 | 27.0 | 968.4 |
| `miri__store__tb` | 391.0 | 388.1 | 1.0 | 848.1 |
| `san__tsan__mvcc` | 290.3 | 340.3 | 14.2 | 475.6 |

## Evidenz-Vollstaendigkeit

| Gruppe | geplant | PASS/INFO | rot (FAIL/TIMEOUT/PARTIAL/UNGUELTIG/ABGEBROCHEN) | Luecke (SKIPPED) |
|---|---|---|---|---|
| setup | 5 | 5 | 0 | 0 |
| build | 31 | 31 | 0 | 0 |
| check | 7 | 6 | 1 | 0 |
| stress | 20 | 12 | 8 | 0 |
| bench | 31 | 28 | 3 | 0 |
| harness | 7 | 0 | 1 | 6 |
| deep | 46 | 23 | 21 | 2 |

## Alle Schritte

| Gruppe | Schritt | Status | Sek | CPU s | RSS MiB | Detail |
|---|---|---|---|---|---|---|
| setup | `system_deps` | PASS | 0.0 | 0.0 | 0.0 | cc, git, curl, make vorhanden |
| setup | `rust_toolchain` | PASS | 0.1 | 0.0 | 0.0 | cargo 1.89.0 (c24e10642 2025-06-23) \| Pin 1.89.0 |
| setup | `workspace_metadata` | PASS | 0.1 | 0.0 | 0.0 | 20 Workspace-Crates, 20 ausgewaehlt, target=<REPO>/target |
| setup | `cargo_fetch` | PASS | 0.1 | 0.0 | 0.0 | Abhaengigkeiten offline im Cache vorhanden |
| setup | `messumgebung` | INFO | 2.4 | 0.0 | 0.0 | Swap belegt (1238 MiB), aber ruhend (0 Seiten I/O -> kein Messabbruch); RLIMIT_MEMLOCK hard=8192 KiB: mlock(FailClosed) in sys_bench/Complia |
| build | `build__bench__competitive_kv` | PASS | 617.7 | 609.6 | 858.9 |  |
| build | `build__checkpoint__checkpoint_bench` | PASS | 131.4 | 129.7 | 550.3 |  |
| build | `build__crypto__crypto_benchmarks` | PASS | 119.5 | 118.4 | 558.2 |  |
| build | `build__graph__binary_edge_regression` | PASS | 88.9 | 88.3 | 556.7 |  |
| build | `build__graph__csr_traversal_bench` | PASS | 43.1 | 42.8 | 370.3 |  |
| build | `build__mvcc__mvcc_bench` | PASS | 82.2 | 81.7 | 538.6 |  |
| build | `build__rank__rank_bench` | PASS | 63.2 | 62.8 | 536.5 |  |
| build | `build__simd__simd_bench` | PASS | 90.0 | 88.7 | 535.8 |  |
| build | `build__store__block_cache_bench` | PASS | 127.4 | 126.4 | 885.1 |  |
| build | `build__store__lsm_commit_probe_bench` | PASS | 77.1 | 76.6 | 577.1 |  |
| build | `build__store__lsm_concurrency_bench` | PASS | 77.8 | 77.2 | 582.1 |  |
| build | `build__store__memtable_bench` | PASS | 41.5 | 41.2 | 367.9 |  |
| build | `build__store__redb_comparative_bench` | PASS | 82.9 | 82.6 | 622.8 |  |
| build | `build__store__sstable_bench` | PASS | 47.7 | 47.4 | 414.0 |  |
| build | `build__store__wal_bench` | PASS | 48.7 | 48.3 | 437.2 |  |
| build | `build__sys__sys_bench` | PASS | 77.2 | 76.8 | 546.7 |  |
| build | `build__testkit__testkit_bench` | PASS | 32.6 | 32.4 | 333.2 |  |
| build | `build__text__text_bench` | PASS | 79.3 | 78.5 | 556.9 |  |
| build | `build__types__types_bench` | PASS | 48.8 | 48.5 | 552.0 |  |
| build | `build__vector__acorn_vs_post_filter` | PASS | 75.4 | 74.7 | 539.5 |  |
| build | `build__vector__audit_benchmarks` | PASS | 18.2 | 18.1 | 332.4 |  |
| build | `build__vector__contention_bench` | PASS | 14.7 | 14.7 | 292.3 |  |
| build | `build__vector__distance_bench` | PASS | 35.3 | 35.0 | 350.9 |  |
| build | `build__vector__distance_nan_impact_bench` | PASS | 34.4 | 34.2 | 337.8 |  |
| build | `build__vector__filtered_search_selectivity_bench` | PASS | 51.8 | 51.5 | 487.9 |  |
| build | `build__vector__flush_threshold_amplification` | PASS | 8.4 | 8.3 | 248.9 |  |
| build | `build__vector__hnsw_bench` | PASS | 41.8 | 41.6 | 377.8 |  |
| build | `build__vector__hnsw_delete_search_bench` | PASS | 42.0 | 41.8 | 382.5 |  |
| build | `build__vector__overfetch_selectivity` | PASS | 44.1 | 43.7 | 376.1 |  |
| build | `build__vector__partial_rebuild_recall_bench` | PASS | 50.1 | 49.7 | 448.0 |  |
| build | `build__vector__sq8_bench` | PASS | 34.5 | 34.2 | 340.6 |  |
| check | `unsafe_inventar` | PASS | 0.2 | 0.0 | 0.0 | 369 unsafe in 4 Crates (Miri/ASan-Status siehe Abdeckungsmatrix): simd=335, sys=18, arch-tests=15, store=1 |
| check | `panic_flaeche` | PASS | 0.5 | 0.0 | 0.0 | 2532 unwrap/expect/panic!/todo in Nicht-Test-Code: store=1256, graph=587, engine=445, checkpoint=79, vector=79, types=68, mcp=10, text=7 |
| check | `fmt` | PASS | 3.5 | 3.3 | 77.2 |  |
| check | `clippy` | FAIL | 320.4 | 313.1 | 572.6 | 11/20 Crates gruen; rot: contextra(4), bench(22), db(6), engine(47), graph(121), mcp(23), mvcc(2), store(143), text(120) |
| check | `check_tooling` | PASS | 0.1 | 0.0 | 0.0 | cargo-deny, cargo-audit vorhanden |
| check | `deny` | PASS | 1.5 | 1.7 | 145.2 |  |
| check | `audit` | PASS | 1.8 | 0.8 | 88.5 |  |
| stress | `stress__mvcc` | PASS | 191.6 | 194.5 | 441.6 | 0 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 2 Laeufe [nextest +fast-build] |
| stress | `stress__store` | FAIL | 1758.6 | 1346.3 | 4610.3 | 0 Tests, 0 rot, 0 flaky, 1 Hang/Timeout/Crash, 2 Laeufe [nextest +fast-build], Features ['fault-injection', 'inspect', 'legacy-wal-key', 'te |
| stress | `stress__vector` | FAIL | 58.2 | 57.2 | 518.0 | Build der Tests fehlgeschlagen: error: target `diskann_corruption_fallback_test` in package `contextra-vector` requires the features: `exper |
| stress | `stress__simd` | PASS | 83.6 | 83.4 | 447.9 | 0 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 2 Laeufe [nextest +fast-build] |
| stress | `stress__graph` | FAIL | 608.1 | 922.2 | 886.6 | 0 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 2 Laeufe [nextest +fast-build] |
| stress | `stress__sys` | PASS | 54.4 | 54.2 | 436.8 | 0 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 2 Laeufe [nextest +fast-build] |
| stress | `stress__db` | FAIL | 846.2 | 446.0 | 968.4 | 0 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 2 Laeufe [nextest +fast-build], nicht kompilierbare Ziele: ['diskann_collection_fallback'], F |
| stress | `stress__engine` | FAIL | 776.7 | 528.6 | 1125.3 | 0 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 2 Laeufe [nextest +fast-build] |
| stress | `stress__arch-tests` | PASS | 24.6 | 24.3 | 308.9 | 0 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 2 Laeufe [nextest +fast-build] |
| stress | `stress__bench` | PASS | 389.7 | 351.6 | 709.8 | 0 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 2 Laeufe [nextest +fast-build] |
| stress | `stress__checkpoint` | PASS | 86.7 | 87.9 | 460.5 | 0 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 2 Laeufe [nextest +fast-build] |
| stress | `stress__contextra` | FAIL | 370.8 | 250.7 | 720.8 | 0 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 2 Laeufe [nextest +fast-build] |
| stress | `stress__crypto` | PASS | 66.3 | 68.8 | 471.3 | 0 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 2 Laeufe [nextest +fast-build] |
| stress | `stress__mcp` | FAIL | 306.9 | 297.4 | 765.9 | 0 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 2 Laeufe [nextest +fast-build] |
| stress | `stress__ports` | PASS | 30.1 | 30.4 | 407.6 | 0 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 2 Laeufe [nextest +fast-build] |
| stress | `stress__rank` | PASS | 49.0 | 49.3 | 438.4 | 0 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 2 Laeufe [nextest +fast-build] |
| stress | `stress__sync` | PASS | 4.2 | 4.0 | 179.9 | 0 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 2 Laeufe [nextest +fast-build] |
| stress | `stress__testkit` | FAIL | 32.3 | 33.4 | 351.9 | 0 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 2 Laeufe [nextest +fast-build] |
| stress | `stress__text` | PASS | 143.7 | 163.3 | 572.5 | 0 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 2 Laeufe [nextest +fast-build], Features ['inspect'] |
| stress | `stress__types` | PASS | 54.6 | 56.1 | 442.7 | 0 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 2 Laeufe [nextest +fast-build] |
| bench | `bench__bench__competitive_kv` | PARTIAL | 1800.2 | 0.2 | 956.8 | 4 Benchmarks x 1 Lauf/Laeufe >1800s je Lauf (Teilergebnisse gesichert). |
| bench | `bench__checkpoint__checkpoint_bench` | PASS | 64.7 | 80.3 | 473.7 | 9 Benchmarks x 3 Lauf/Laeufe |
| bench | `bench__crypto__crypto_benchmarks` | PASS | 70.7 | 76.8 | 121.8 | 10 Benchmarks x 3 Lauf/Laeufe |
| bench | `bench__graph__binary_edge_regression` | PARTIAL | 1800.2 | 0.2 | 101.4 | 9 Benchmarks x 1 Lauf/Laeufe >1800s je Lauf (Teilergebnisse gesichert). |
| bench | `bench__graph__csr_traversal_bench` | PASS | 173.1 | 175.8 | 83.7 | 6 Benchmarks x 3 Lauf/Laeufe |
| bench | `bench__mvcc__mvcc_bench` | PASS | 140.4 | 153.4 | 217.7 | 11 Benchmarks x 5 Lauf/Laeufe |
| bench | `bench__rank__rank_bench` | PASS | 203.6 | 226.3 | 95.2 | 15 Benchmarks x 5 Lauf/Laeufe |
| bench | `bench__simd__simd_bench` | PASS | 677.7 | 750.2 | 65.2 | 56 Benchmarks x 5 Lauf/Laeufe |
| bench | `bench__store__block_cache_bench` | PASS | 21.2 | 103.8 | 64.0 | 3 Benchmarks x 3 Lauf/Laeufe |
| bench | `bench__store__lsm_commit_probe_bench` | PASS | 193.6 | 8.5 | 61.8 | 1 Benchmarks x 3 Lauf/Laeufe |
| bench | `bench__store__lsm_concurrency_bench` | PASS | 91.4 | 10.7 | 72.8 | 5 Benchmarks x 3 Lauf/Laeufe |
| bench | `bench__store__memtable_bench` | PASS | 17.1 | 64.5 | 62.1 | 2 Benchmarks x 3 Lauf/Laeufe |
| bench | `bench__store__redb_comparative_bench` | PASS | 222.5 | 53.1 | 87.9 | 8 Benchmarks x 3 Lauf/Laeufe |
| bench | `bench__store__sstable_bench` | PASS | 30.3 | 28.2 | 70.0 | 4 Benchmarks x 3 Lauf/Laeufe |
| bench | `bench__store__wal_bench` | PASS | 199.3 | 46.5 | 70.5 | 15 Benchmarks x 5 Lauf/Laeufe |
| bench | `bench__sys__sys_bench` | PASS | 51.2 | 20.2 | 63.4 | 6 Benchmarks x 3 Lauf/Laeufe |
| bench | `bench__testkit__testkit_bench` | PASS | 17.0 | 18.9 | 59.6 | 2 Benchmarks x 3 Lauf/Laeufe |
| bench | `bench__text__text_bench` | PASS | 54.4 | 58.6 | 65.2 | 7 Benchmarks x 3 Lauf/Laeufe |
| bench | `bench__types__types_bench` | FAIL | 0.8 | 0.6 | 58.5 | Criterion lieferte keine Daten (Ziel lief, aber keine estimates.json) |
| bench | `bench__vector__acorn_vs_post_filter` | PASS | 28.3 | 30.0 | 64.2 | 3 Benchmarks x 3 Lauf/Laeufe |
| bench | `bench__vector__audit_benchmarks` | INFO | 114.7 | 159.5 | 196.9 | ohne Criterion; Rohausgabe im Log |
| bench | `bench__vector__contention_bench` | INFO | 10.0 | 33.3 | 66.6 | ohne Criterion; Rohausgabe im Log |
| bench | `bench__vector__distance_bench` | PASS | 610.7 | 666.8 | 70.8 | 48 Benchmarks x 5 Lauf/Laeufe |
| bench | `bench__vector__distance_nan_impact_bench` | PASS | 18.2 | 19.4 | 61.5 | 2 Benchmarks x 3 Lauf/Laeufe |
| bench | `bench__vector__filtered_search_selectivity_bench` | PASS | 230.5 | 227.9 | 306.4 | 4 Benchmarks x 5 Lauf/Laeufe |
| bench | `bench__vector__flush_threshold_amplification` | INFO | 0.3 | 0.2 | 61.4 | ohne Criterion; Rohausgabe im Log |
| bench | `bench__vector__hnsw_bench` | PASS | 24.7 | 27.0 | 137.5 | 3 Benchmarks x 3 Lauf/Laeufe |
| bench | `bench__vector__hnsw_delete_search_bench` | PASS | 135.6 | 139.8 | 91.6 | 4 Benchmarks x 5 Lauf/Laeufe |
| bench | `bench__vector__overfetch_selectivity` | PASS | 21.7 | 23.3 | 68.1 | 3 Benchmarks x 3 Lauf/Laeufe |
| bench | `bench__vector__partial_rebuild_recall_bench` | PASS | 817.5 | 813.0 | 134.3 | 4 Benchmarks x 3 Lauf/Laeufe |
| bench | `bench__vector__sq8_bench` | PASS | 55.9 | 61.2 | 68.1 | 4 Benchmarks x 5 Lauf/Laeufe |
| harness | `harness_build` | FAIL | 182.8 | 181.0 | 856.8 | error[E0308]: mismatched types \| error: could not compile `contextra-bench` (lib) due to 1 previous error |
| harness | `harness_cli_probe` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `harness_build` ist FAIL (error[E0308]: mismatched types \| error: could not compile `contextra-bench` (lib) due to 1 previous  |
| harness | `harness_synthetisch` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `harness_cli_probe` ist SKIPPED (Voraussetzung `harness_build` ist FAIL (error[E0308]: mismatched types \| error: could not com |
| harness | `harness_ann_synthetisch` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `harness_cli_probe` ist SKIPPED (Voraussetzung `harness_build` ist FAIL (error[E0308]: mismatched types \| error: could not com |
| harness | `harness_scale__2000` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `harness_cli_probe` ist SKIPPED (Voraussetzung `harness_build` ist FAIL (error[E0308]: mismatched types \| error: could not com |
| harness | `harness_scale__10000` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `harness_cli_probe` ist SKIPPED (Voraussetzung `harness_build` ist FAIL (error[E0308]: mismatched types \| error: could not com |
| harness | `harness_scale__25000` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `harness_cli_probe` ist SKIPPED (Voraussetzung `harness_build` ist FAIL (error[E0308]: mismatched types \| error: could not com |
| deep | `loom__crypto` | SKIPPED | 0.0 | 0.0 | 0.0 | LUECKE: keine Loom-Modelle (kein tests/loom_*.rs, kein `loom` in src); Concurrency nur per Stress/TSan |
| deep | `loom__engine` | FAIL | 136.0 | 134.2 | 660.1 | error[E0658]: `&contextra_sync::Arc<SnapshotRegistry>` cannot be used as the type of `self` without the `arbitrary_self_types` feature \| err |
| deep | `loom__graph` | SKIPPED | 0.0 | 0.0 | 0.0 | LUECKE: keine Loom-Modelle (kein tests/loom_*.rs, kein `loom` in src); Concurrency nur per Stress/TSan |
| deep | `loom__mvcc` | FAIL | 74.3 | 72.5 | 429.0 | error[E0432]: unresolved import `crate::sync::AtomicWaker` \| error: could not compile `tokio` (lib) due to 1 previous error (0 ok, tests) |
| deep | `loom__store` | FAIL | 69.9 | 69.3 | 560.2 | error[E0658]: `&contextra_sync::Arc<SnapshotRegistry>` cannot be used as the type of `self` without the `arbitrary_self_types` feature \| err |
| deep | `loom__sync` | PASS | 56.4 | 56.1 | 377.8 | 1 Loom-Tests ok |
| deep | `loom__testkit` | FAIL | 65.3 | 64.9 | 546.1 | ATTRAPPE: 8 Loom-Tests gruen, pruefen aber nicht den Produktionscode: loom_erasure: importiert keinen Produktionscode (contextra_testkit) |
| deep | `loom__vector` | FAIL | 9.2 | 9.1 | 308.5 | error[E0308]: mismatched types \| error: could not compile `contextra-vector` (lib) due to 1 previous error (0 ok, tests) |
| deep | `nightly_tooling` | PASS | 0.5 | 0.0 | 0.0 | nightly mit miri + rust-src bereit |
| deep | `miri__arch-tests__sb` | PASS | 12.8 | 12.0 | 279.3 | 5 Tests ok unter Miri (sb) |
| deep | `miri__arch-tests__tb` | PASS | 4.2 | 3.9 | 236.3 | 5 Tests ok unter Miri (tb) |
| deep | `san__asan__arch-tests` | PASS | 65.5 | 64.8 | 1096.2 | 8 Tests ohne AddressSanitizer-Fund |
| deep | `miri__simd__sb` | PASS | 69.8 | 69.0 | 418.9 | 18 Tests ok unter Miri (sb) |
| deep | `miri__simd__tb` | PASS | 57.6 | 57.3 | 254.6 | 18 Tests ok unter Miri (tb) |
| deep | `san__asan__simd` | PASS | 106.0 | 135.3 | 459.6 | 101 Tests ohne AddressSanitizer-Fund |
| deep | `miri__store__sb` | FAIL | 100.5 | 99.6 | 937.2 | error: aborting due to 1 previous error; 11 warnings emitted \| error: test failed, to rerun pass `-p contextra-store --lib` \| error: 1 targe |
| deep | `miri__store__tb` | FAIL | 391.0 | 389.1 | 848.1 | error: aborting due to 1 previous error; 11 warnings emitted \| error: test failed, to rerun pass `-p contextra-store --lib` \| error: 1 targe |
| deep | `san__asan__store` | FAIL | 144.4 | 142.0 | 1149.4 | error[E0599]: no associated function or constant named `legacy_integrity_key_for_test` found for struct `Wal` in the current scope \| error[E |
| deep | `miri__sys__sb` | FAIL | 33.5 | 32.9 | 446.0 | error: aborting due to 1 previous error \| error: test failed, to rerun pass `-p contextra-sys --lib` \| error: 1 target failed: (0 ok) |
| deep | `miri__sys__tb` | FAIL | 3.2 | 3.1 | 235.1 | error: aborting due to 1 previous error \| error: test failed, to rerun pass `-p contextra-sys --lib` \| error: 1 target failed: (0 ok) |
| deep | `san__asan__sys` | PASS | 52.7 | 51.5 | 776.9 | 29 Tests ohne AddressSanitizer-Fund |
| deep | `san__tsan__engine` | FAIL | 957.1 | 1714.3 | 1290.7 | error: test failed, to rerun pass `-p contextra-engine --test integration` \| error: 1 target failed: (244 ok)  |
| deep | `san__tsan__graph` | TIMEOUT | 1200.2 | 979.0 | 770.0 | Zeitlimit 20 min |
| deep | `san__tsan__mvcc` | PASS | 290.3 | 354.5 | 475.6 | 129 Tests ohne ThreadSanitizer-Fund |
| deep | `san__tsan__store` | FAIL | 73.3 | 72.3 | 787.4 | error[E0599]: no associated function or constant named `legacy_integrity_key_for_test` found for struct `Wal` in the current scope \| error[E |
| deep | `san__tsan__vector` | FAIL | 26.4 | 25.5 | 427.6 | error[E0308]: mismatched types \| error: could not compile `contextra-vector` (lib) due to 1 previous error (0 ok)  |
| deep | `fuzz_tooling` | PASS | 0.1 | 0.0 | 0.0 | nightly + cargo-fuzz bereit |
| deep | `fuzz__crypto__wal_hmac_chain_verify_fuzz` | FAIL | 0.1 | 0.0 | 30.9 | error: failed to parse manifest at `<REPO>/crates/contextra-crypto/fuzz/Cargo.toml` |
| deep | `fuzz__db__rrf_fusion` | PASS | 481.7 | 476.1 | 1924.2 | execs=332469 cov=957 exec/s=7227 |
| deep | `fuzz__graph__fuzz_graph_persist` | PASS | 116.2 | 115.2 | 913.5 | execs=213870 cov=1659 exec/s=4649 |
| deep | `fuzz__mcp__fuzz_jsonrpc_parsing` | FAIL | 0.1 | 0.0 | 30.9 | error: failed to parse manifest at `<REPO>/crates/contextra-mcp/fuzz/Cargo.toml` |
| deep | `fuzz__mcp__fuzz_prompt_injection_guard` | FAIL | 0.1 | 0.0 | 30.9 | error: failed to parse manifest at `<REPO>/crates/contextra-mcp/fuzz/Cargo.toml` |
| deep | `fuzz__store__fuzz_compaction_interleave` | PASS | 217.5 | 176.0 | 1934.4 | execs=1043 cov=7836 exec/s=22 |
| deep | `fuzz__store__fuzz_manifest_load` | PASS | 51.5 | 48.0 | 259.5 | execs=49859 cov=1664 exec/s=1083 |
| deep | `fuzz__store__fuzz_memtable_concurrent` | PASS | 48.4 | 81.0 | 417.3 | execs=84431 cov=1054 exec/s=1835 |
| deep | `fuzz__store__fuzz_recovery_arbitrary_state` | PASS | 85.4 | 48.5 | 1353.5 | execs=7007 cov=1545 exec/s=152 |
| deep | `fuzz__store__fuzz_sstable_binary_search` | PASS | 47.8 | 47.3 | 526.1 | execs=2642184 cov=143 exec/s=57438 |
| deep | `fuzz__store__fuzz_sstable_block_footer` | PASS | 47.3 | 47.2 | 487.6 | execs=3303698 cov=93 exec/s=71819 |
| deep | `fuzz__store__fuzz_tenant_codec` | PASS | 47.2 | 47.2 | 529.2 | execs=7867573 cov=71 exec/s=171034 |
| deep | `fuzz__store__fuzz_wal_replay` | PASS | 58.1 | 17.6 | 534.4 | execs=1577 cov=4001 exec/s=34 |
| deep | `fuzz__store__wal_mutation_chaos` | PASS | 57.4 | 17.1 | 563.7 | execs=1097 cov=5207 exec/s=23 |
| deep | `fuzz__store__wal_roundtrip` | PASS | 55.8 | 15.5 | 531.7 | execs=1631 cov=4400 exec/s=35 |
| deep | `fuzz__text__fuzz_bm25_tokenize` | FAIL | 0.1 | 0.0 | 30.9 | error: failed to parse manifest at `<REPO>/crates/contextra-text/fuzz/Cargo.toml` |
| deep | `fuzz__text__fuzz_tokenizer_smoke` | FAIL | 0.1 | 0.0 | 30.9 | error: failed to parse manifest at `<REPO>/crates/contextra-text/fuzz/Cargo.toml` |
| deep | `fuzz__vector__fuzz_hnsw_persistence` | FAIL | 0.1 | 0.0 | 30.9 | error: failed to parse manifest at `<REPO>/crates/contextra-vector/fuzz/Cargo.toml` |
| deep | `fuzz__vector__hnsw_insert_search` | FAIL | 0.1 | 0.0 | 30.9 | error: failed to parse manifest at `<REPO>/crates/contextra-vector/fuzz/Cargo.toml` |
