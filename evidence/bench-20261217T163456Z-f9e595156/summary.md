# Contextra Benchmark und Belastungstest

> **UNVOLLSTAENDIG:** Abbruch durch Benutzer (Strg-C) (ABGEBROCHEN: 281, PENDING: 0)

- Commit `f9e595156` (2026-12-17 17:01:24 +0100), Branch `main`, ungespeicherte Aenderungen: False, Cargo.lock `ed03967644cd`, reproduzierbar: ja
- Start 2026-12-17T16:34:56+00:00, Dauer 0.2 min, Profil `laptop`, Wiederholungen je Bench 3 (adaptiv bis 5 bei CV > 30 %)
- Host: Linux-7.3.3-1-liquorix-amd64-x86_64-with-glibc2.41 | 8 CPUs | 9 GiB RAM
- CPU: AMD Ryzen 5 3500U with Radeon Vega Mobile Gfx
- Toolchain: rustc 1.89.0 (29483883e 2025-08-04)
- Messverzeichnis: `<REPO>/evidence/bench-20261217T163456Z-f9e595156/tmp`, fsync wirksam: True
- native: False, Overflow-Checks aus: False, tune: False

## Gesamt

- **ABGEBROCHEN**: 281
- **INFO**: 1
- **PASS**: 4

**Warnungen zur Messumgebung:**
- Swap belegt (827 MiB), aber ruhend (0 Seiten I/O -> kein Messabbruch)
- nur 16.2 GiB frei: Release-Builds aller Benches brauchen leicht 15-25 GiB
- RLIMIT_MEMLOCK hard=8192 KiB: mlock(FailClosed) in sys_bench/Compliance-Profil scheitert wahrscheinlich (limits.conf / `ulimit -Hl unlimited`)

## Rote Schritte, Abbrueche und Luecken

| Schritt | Status | Sek | Detail | Log |
|---|---|---|---|---|
| `build__bench__competitive_kv` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `logs/005_build__bench__competitive_kv.log` |
| `build__bench__engine_core_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `build__crypto__crypto_benchmarks` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `build__graph__binary_edge_regression` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `build__graph__csr_traversal_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `build__infer-http__ollama_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `build__ingest__bm_ingest` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `build__simd__simd_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `build__store__block_cache_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `build__store__lsm_commit_probe_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `build__store__lsm_concurrency_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `build__store__memtable_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `build__store__redb_comparative_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `build__store__sstable_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `build__store__txn_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `build__store__wal_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `build__sys__sys_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `build__testkit__testkit_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `build__text__text_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `build__types__types_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `build__vector__acorn_vs_post_filter` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `build__vector__distance_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `build__vector__distance_nan_impact_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `build__vector__hnsw_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `build__vector__sq8_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `unsafe_inventar` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `panic_flaeche` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fmt` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `clippy` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `check_tooling` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `deny` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `audit` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `zero_panic_clippy` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `arch_gate` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `gate_erasure_gates` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `gate_no_global_faults` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `gate_bench_inventory` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `gate_docs_consistency` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `gate_workspace_map` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `gate_git_hygiene` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `gate_release_ohne_fault` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `store_fault_injection` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fsync_syscall_check` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress_build__store` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__store__par_1` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__store__t1_2` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__store__t2n_3` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__store__par_4` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__store__t1_5` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__store__t2n_6` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress_doc__store` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress_build__engine` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__engine__par_1` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__engine__t1_2` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__engine__t2n_3` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__engine__par_4` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__engine__t1_5` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__engine__t2n_6` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress_doc__engine` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress_build__vector` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__vector__par_1` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__vector__t1_2` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__vector__t2n_3` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__vector__par_4` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__vector__t1_5` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__vector__t2n_6` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress_doc__vector` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress_build__simd` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__simd__par_1` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__simd__t1_2` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__simd__t2n_3` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__simd__par_4` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__simd__t1_5` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__simd__t2n_6` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress_doc__simd` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress_build__sys` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__sys__par_1` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__sys__t1_2` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__sys__t2n_3` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__sys__par_4` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__sys__t1_5` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__sys__t2n_6` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress_doc__sys` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress_build__text` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__text__par_1` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__text__t1_2` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__text__t2n_3` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__text__par_4` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__text__t1_5` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__text__t2n_6` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress_doc__text` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress_build__types` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__types__par_1` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__types__t1_2` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__types__t2n_3` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__types__par_4` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__types__t1_5` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__types__t2n_6` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress_doc__types` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress_build__ports` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__ports__par_1` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__ports__t1_2` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__ports__t2n_3` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__ports__par_4` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__ports__t1_5` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__ports__t2n_6` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress_doc__ports` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress_build__crypto` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__crypto__par_1` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__crypto__t1_2` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__crypto__t2n_3` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__crypto__par_4` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__crypto__t1_5` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__crypto__t2n_6` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress_doc__crypto` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress_build__ingest` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__ingest__par_1` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__ingest__t1_2` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__ingest__t2n_3` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__ingest__par_4` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__ingest__t1_5` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__ingest__t2n_6` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress_doc__ingest` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress_build__graph` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__graph__par_1` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__graph__t1_2` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__graph__t2n_3` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress_doc__graph` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress_build__mcp` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__mcp__par_1` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__mcp__t1_2` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__mcp__t2n_3` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__mcp__par_4` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__mcp__t1_5` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__mcp__t2n_6` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress_doc__mcp` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress_build__cli` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__cli__par_1` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__cli__t1_2` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__cli__t2n_3` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress_doc__cli` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress_build__testkit` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__testkit__par_1` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__testkit__t1_2` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__testkit__t2n_3` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress_doc__testkit` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress_build__infer-http` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__infer-http__par_1` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__infer-http__t1_2` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__infer-http__t2n_3` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress_doc__infer-http` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress_build__contextra` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__contextra__par_1` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__contextra__t1_2` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__contextra__t2n_3` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress_doc__contextra` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress_build__adapt` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__adapt__par_1` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__adapt__t1_2` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__adapt__t2n_3` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress_doc__adapt` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress_build__arch-tests` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__arch-tests__par_1` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__arch-tests__t1_2` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__arch-tests__t2n_3` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress_doc__arch-tests` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress_build__bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__bench__par_1` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__bench__t1_2` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__bench__t2n_3` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress_doc__bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress_build__checkpoint` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__checkpoint__par_1` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__checkpoint__t1_2` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__checkpoint__t2n_3` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress_doc__checkpoint` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress_build__e2e` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__e2e__par_1` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__e2e__t1_2` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__e2e__t2n_3` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress_doc__e2e` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress_build__storebench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__storebench__par_1` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__storebench__t1_2` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__storebench__t2n_3` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress_doc__storebench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__bench__competitive_kv` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__bench__engine_core_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__crypto__crypto_benchmarks` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__graph__binary_edge_regression` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__graph__csr_traversal_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__infer-http__ollama_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__ingest__bm_ingest` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__simd__simd_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__store__block_cache_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__store__lsm_commit_probe_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__store__lsm_concurrency_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__store__memtable_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__store__redb_comparative_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__store__sstable_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__store__txn_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__store__wal_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__sys__sys_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__testkit__testkit_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__text__text_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__types__types_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__vector__acorn_vs_post_filter` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__vector__distance_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__vector__distance_nan_impact_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__vector__hnsw_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__vector__sq8_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `harness_build` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `harness_cli_probe` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `harness_synthetisch` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `harness_bm25_de_mini` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `harness_ann_synthetisch` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `harness_scale__2000` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `harness_scale__10000` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `harness_scale__30000` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `harness_r1_measure` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `harness_r1_measure_wal_rest` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `storebench_build` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `harness_storebench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `loom__engine` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `loom__store` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `loom__testkit` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `loom__vector` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `nightly_tooling` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `miri__simd__sb` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `miri__simd__tb` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `miri__store__sb` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `miri__store__tb` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `miri__sys__sb` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `miri__sys__tb` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `san__asan__simd` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `san__asan__store` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `san__asan__sys` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `san__asan__vector` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `san__tsan__engine` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `san__tsan__graph` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `san__tsan__store` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `san__tsan__vector` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz_tooling` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__crypto__decrypt_fuzz` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__graph__fuzz_graph_persist` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__ingest__fuzz_detect` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__ingest__fuzz_docx` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__ingest__fuzz_email` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__ingest__fuzz_pdf` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__ingest__fuzz_pipeline` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__ingest__fuzz_safe_archive` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__ingest__fuzz_safe_xml` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__ingest__fuzz_text` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__mcp__fuzz_jsonrpc_parsing` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__mcp__fuzz_prompt_injection_guard` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__store__fuzz_compaction_interleave` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__store__fuzz_csg2_decode` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__store__fuzz_inspect_frame_slice` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__store__fuzz_manifest_load` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__store__fuzz_memtable_concurrent` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__store__fuzz_recovery_arbitrary_state` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__store__fuzz_sstable_binary_search` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__store__fuzz_sstable_block_footer` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__store__fuzz_tenant_codec` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__store__fuzz_wal_replay` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__store__wal_mutation_chaos` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__store__wal_roundtrip` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__text__fuzz_bm25_tokenize` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__text__fuzz_tokenizer_smoke` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__types__fuzz_byte_reader` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__vector__fuzz_hnsw_persistence` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__vector__hnsw_insert_search` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `loom_erasure` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `loom_gate` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `power_loss__p6_full_single_op` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `power_loss__p6_full_batch` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `power_loss__p6_full_segment_rollover` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `power_loss__p6_full_group_commit` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `power_loss__p6_full_aead` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `e2e_release_build` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `e2e_acceptance` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |

## Abdeckungsmatrix (schlechtester Status je Crate; `-` = kein Schritt geplant = Evidenzluecke)

| Crate | stress | loom | miri | asan | tsan | fuzz |
|---|---|---|---|---|---|---|
| adapt | ABGEBROCHEN | - | - | - | - | - |
| arch-tests | ABGEBROCHEN | - | - | - | - | - |
| bench | ABGEBROCHEN | - | - | - | - | - |
| checkpoint | ABGEBROCHEN | - | - | - | - | - |
| cli | ABGEBROCHEN | - | - | - | - | - |
| contextra | ABGEBROCHEN | - | - | - | - | - |
| crypto | ABGEBROCHEN | - | - | - | - | ABGEBROCHEN |
| e2e | ABGEBROCHEN | - | - | - | - | - |
| engine | ABGEBROCHEN | ABGEBROCHEN | - | - | ABGEBROCHEN | - |
| graph | ABGEBROCHEN | - | - | - | ABGEBROCHEN | ABGEBROCHEN |
| infer-http | ABGEBROCHEN | - | - | - | - | - |
| ingest | ABGEBROCHEN | - | - | - | - | ABGEBROCHEN |
| mcp | ABGEBROCHEN | - | - | - | - | ABGEBROCHEN |
| ports | ABGEBROCHEN | - | - | - | - | - |
| simd | ABGEBROCHEN | - | ABGEBROCHEN | ABGEBROCHEN | - | - |
| store | ABGEBROCHEN | ABGEBROCHEN | ABGEBROCHEN | ABGEBROCHEN | ABGEBROCHEN | ABGEBROCHEN |
| storebench | ABGEBROCHEN | - | - | - | - | - |
| sys | ABGEBROCHEN | - | ABGEBROCHEN | ABGEBROCHEN | - | - |
| testkit | ABGEBROCHEN | ABGEBROCHEN | - | - | - | - |
| text | ABGEBROCHEN | - | - | - | - | ABGEBROCHEN |
| types | ABGEBROCHEN | - | - | - | - | ABGEBROCHEN |
| vector | ABGEBROCHEN | ABGEBROCHEN | - | ABGEBROCHEN | ABGEBROCHEN | ABGEBROCHEN |

## Stress / Belastungstests (Release, mehrere Laeufe)

| Crate | Status | Tests | Laeufe | rot | flaky | Hang/Crash | Detail |
|---|---|---|---|---|---|---|---|
| store | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| store__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| store__t1_2 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| store__t2n_3 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| store__par_4 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| store__t1_5 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| store__t2n_6 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| store | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| engine | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| engine__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| engine__t1_2 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| engine__t2n_3 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| engine__par_4 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| engine__t1_5 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| engine__t2n_6 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| engine | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| vector | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| vector__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| vector__t1_2 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| vector__t2n_3 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| vector__par_4 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| vector__t1_5 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| vector__t2n_6 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| vector | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| simd | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| simd__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| simd__t1_2 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| simd__t2n_3 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| simd__par_4 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| simd__t1_5 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| simd__t2n_6 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| simd | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| sys | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| sys__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| sys__t1_2 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| sys__t2n_3 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| sys__par_4 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| sys__t1_5 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| sys__t2n_6 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| sys | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| text | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| text__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| text__t1_2 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| text__t2n_3 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| text__par_4 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| text__t1_5 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| text__t2n_6 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| text | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| types | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| types__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| types__t1_2 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| types__t2n_3 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| types__par_4 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| types__t1_5 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| types__t2n_6 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| types | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| ports | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| ports__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| ports__t1_2 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| ports__t2n_3 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| ports__par_4 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| ports__t1_5 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| ports__t2n_6 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| ports | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| crypto | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| crypto__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| crypto__t1_2 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| crypto__t2n_3 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| crypto__par_4 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| crypto__t1_5 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| crypto__t2n_6 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| crypto | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| ingest | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| ingest__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| ingest__t1_2 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| ingest__t2n_3 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| ingest__par_4 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| ingest__t1_5 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| ingest__t2n_6 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| ingest | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| graph | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| graph__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| graph__t1_2 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| graph__t2n_3 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| graph | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| mcp | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| mcp__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| mcp__t1_2 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| mcp__t2n_3 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| mcp__par_4 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| mcp__t1_5 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| mcp__t2n_6 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| mcp | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| cli | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| cli__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| cli__t1_2 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| cli__t2n_3 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| cli | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| testkit | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| testkit__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| testkit__t1_2 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| testkit__t2n_3 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| testkit | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| infer-http | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| infer-http__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| infer-http__t1_2 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| infer-http__t2n_3 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| infer-http | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| contextra | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| contextra__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| contextra__t1_2 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| contextra__t2n_3 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| contextra | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| adapt | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| adapt__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| adapt__t1_2 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| adapt__t2n_3 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| adapt | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| arch-tests | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| arch-tests__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| arch-tests__t1_2 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| arch-tests__t2n_3 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| arch-tests | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| bench | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| bench__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| bench__t1_2 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| bench__t2n_3 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| bench | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| checkpoint | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| checkpoint__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| checkpoint__t1_2 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| checkpoint__t2n_3 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| checkpoint | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| e2e | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| e2e__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| e2e__t1_2 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| e2e__t2n_3 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| e2e | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| storebench | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| storebench__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| storebench__t1_2 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| storebench__t2n_3 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| storebench | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |

## Evidenz-Vollstaendigkeit

| Gruppe | geplant | PASS/INFO | rot (FAIL/TIMEOUT/PARTIAL/UNGUELTIG/ABGEBROCHEN) | Luecke (SKIPPED) |
|---|---|---|---|---|
| setup | 5 | 5 | 0 | 0 |
| build | 25 | 0 | 25 | 0 |
| check | 18 | 0 | 18 | 0 |
| stress | 143 | 0 | 143 | 0 |
| bench | 25 | 0 | 25 | 0 |
| harness | 12 | 0 | 12 | 0 |
| deep | 58 | 0 | 58 | 0 |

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
| setup | `cargo_fetch` | PASS | 0.9 | 0.0 | 0.0 | Abhaengigkeiten offline im Cache vorhanden |
| setup | `messumgebung` | INFO | 2.7 | 0.0 | 0.0 | Swap belegt (827 MiB), aber ruhend (0 Seiten I/O -> kein Messabbruch); nur 16.2 GiB frei: Release-Builds aller Benches brauchen leicht 15-25 |
| build | `build__bench__competitive_kv` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| build | `build__bench__engine_core_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| build | `build__crypto__crypto_benchmarks` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| build | `build__graph__binary_edge_regression` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| build | `build__graph__csr_traversal_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| build | `build__infer-http__ollama_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| build | `build__ingest__bm_ingest` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| build | `build__simd__simd_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| build | `build__store__block_cache_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| build | `build__store__lsm_commit_probe_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| build | `build__store__lsm_concurrency_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| build | `build__store__memtable_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| build | `build__store__redb_comparative_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| build | `build__store__sstable_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| build | `build__store__txn_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| build | `build__store__wal_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| build | `build__sys__sys_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| build | `build__testkit__testkit_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| build | `build__text__text_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| build | `build__types__types_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| build | `build__vector__acorn_vs_post_filter` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| build | `build__vector__distance_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| build | `build__vector__distance_nan_impact_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| build | `build__vector__hnsw_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| build | `build__vector__sq8_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| check | `unsafe_inventar` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| check | `panic_flaeche` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| check | `fmt` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| check | `clippy` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| check | `check_tooling` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| check | `deny` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| check | `audit` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| check | `zero_panic_clippy` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| check | `arch_gate` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| check | `gate_erasure_gates` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| check | `gate_no_global_faults` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| check | `gate_bench_inventory` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| check | `gate_docs_consistency` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| check | `gate_workspace_map` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| check | `gate_git_hygiene` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| check | `gate_release_ohne_fault` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| check | `store_fault_injection` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| check | `fsync_syscall_check` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress_build__store` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__store__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__store__t1_2` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__store__t2n_3` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__store__par_4` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__store__t1_5` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__store__t2n_6` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress_doc__store` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress_build__engine` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__engine__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__engine__t1_2` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__engine__t2n_3` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__engine__par_4` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__engine__t1_5` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__engine__t2n_6` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress_doc__engine` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress_build__vector` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__vector__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__vector__t1_2` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__vector__t2n_3` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__vector__par_4` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__vector__t1_5` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__vector__t2n_6` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress_doc__vector` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress_build__simd` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__simd__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__simd__t1_2` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__simd__t2n_3` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__simd__par_4` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__simd__t1_5` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__simd__t2n_6` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress_doc__simd` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress_build__sys` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__sys__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__sys__t1_2` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__sys__t2n_3` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__sys__par_4` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__sys__t1_5` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__sys__t2n_6` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress_doc__sys` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress_build__text` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__text__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__text__t1_2` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__text__t2n_3` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__text__par_4` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__text__t1_5` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__text__t2n_6` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress_doc__text` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress_build__types` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__types__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__types__t1_2` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__types__t2n_3` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__types__par_4` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__types__t1_5` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__types__t2n_6` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress_doc__types` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress_build__ports` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__ports__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__ports__t1_2` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__ports__t2n_3` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__ports__par_4` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__ports__t1_5` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__ports__t2n_6` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress_doc__ports` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress_build__crypto` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__crypto__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__crypto__t1_2` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__crypto__t2n_3` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__crypto__par_4` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__crypto__t1_5` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__crypto__t2n_6` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress_doc__crypto` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress_build__ingest` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__ingest__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__ingest__t1_2` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__ingest__t2n_3` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__ingest__par_4` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__ingest__t1_5` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__ingest__t2n_6` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress_doc__ingest` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress_build__graph` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__graph__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__graph__t1_2` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__graph__t2n_3` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress_doc__graph` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress_build__mcp` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__mcp__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__mcp__t1_2` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__mcp__t2n_3` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__mcp__par_4` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__mcp__t1_5` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__mcp__t2n_6` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress_doc__mcp` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress_build__cli` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__cli__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__cli__t1_2` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__cli__t2n_3` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress_doc__cli` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress_build__testkit` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__testkit__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__testkit__t1_2` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__testkit__t2n_3` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress_doc__testkit` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress_build__infer-http` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__infer-http__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__infer-http__t1_2` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__infer-http__t2n_3` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress_doc__infer-http` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress_build__contextra` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__contextra__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__contextra__t1_2` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__contextra__t2n_3` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress_doc__contextra` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress_build__adapt` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__adapt__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__adapt__t1_2` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__adapt__t2n_3` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress_doc__adapt` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress_build__arch-tests` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__arch-tests__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__arch-tests__t1_2` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__arch-tests__t2n_3` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress_doc__arch-tests` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress_build__bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__bench__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__bench__t1_2` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__bench__t2n_3` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress_doc__bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress_build__checkpoint` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__checkpoint__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__checkpoint__t1_2` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__checkpoint__t2n_3` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress_doc__checkpoint` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress_build__e2e` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__e2e__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__e2e__t1_2` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__e2e__t2n_3` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress_doc__e2e` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress_build__storebench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__storebench__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__storebench__t1_2` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__storebench__t2n_3` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress_doc__storebench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__bench__competitive_kv` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__bench__engine_core_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__crypto__crypto_benchmarks` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__graph__binary_edge_regression` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__graph__csr_traversal_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__infer-http__ollama_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__ingest__bm_ingest` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__simd__simd_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__store__block_cache_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__store__lsm_commit_probe_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__store__lsm_concurrency_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__store__memtable_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__store__redb_comparative_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__store__sstable_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__store__txn_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__store__wal_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__sys__sys_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__testkit__testkit_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__text__text_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__types__types_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__vector__acorn_vs_post_filter` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__vector__distance_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__vector__distance_nan_impact_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__vector__hnsw_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__vector__sq8_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| harness | `harness_build` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| harness | `harness_cli_probe` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| harness | `harness_synthetisch` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| harness | `harness_bm25_de_mini` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| harness | `harness_ann_synthetisch` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| harness | `harness_scale__2000` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| harness | `harness_scale__10000` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| harness | `harness_scale__30000` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| harness | `harness_r1_measure` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| harness | `harness_r1_measure_wal_rest` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| harness | `storebench_build` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| harness | `harness_storebench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `loom__engine` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `loom__store` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `loom__testkit` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `loom__vector` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `nightly_tooling` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `miri__simd__sb` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `miri__simd__tb` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `miri__store__sb` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `miri__store__tb` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `miri__sys__sb` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `miri__sys__tb` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `san__asan__simd` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `san__asan__store` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `san__asan__sys` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `san__asan__vector` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `san__tsan__engine` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `san__tsan__graph` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `san__tsan__store` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `san__tsan__vector` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz_tooling` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__crypto__decrypt_fuzz` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__graph__fuzz_graph_persist` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__ingest__fuzz_detect` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__ingest__fuzz_docx` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__ingest__fuzz_email` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__ingest__fuzz_pdf` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__ingest__fuzz_pipeline` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__ingest__fuzz_safe_archive` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__ingest__fuzz_safe_xml` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__ingest__fuzz_text` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__mcp__fuzz_jsonrpc_parsing` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__mcp__fuzz_prompt_injection_guard` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__store__fuzz_compaction_interleave` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__store__fuzz_csg2_decode` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__store__fuzz_inspect_frame_slice` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__store__fuzz_manifest_load` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__store__fuzz_memtable_concurrent` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__store__fuzz_recovery_arbitrary_state` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__store__fuzz_sstable_binary_search` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__store__fuzz_sstable_block_footer` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__store__fuzz_tenant_codec` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__store__fuzz_wal_replay` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__store__wal_mutation_chaos` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__store__wal_roundtrip` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__text__fuzz_bm25_tokenize` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__text__fuzz_tokenizer_smoke` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__types__fuzz_byte_reader` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__vector__fuzz_hnsw_persistence` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__vector__hnsw_insert_search` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `loom_erasure` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `loom_gate` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `power_loss__p6_full_single_op` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `power_loss__p6_full_batch` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `power_loss__p6_full_segment_rollover` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `power_loss__p6_full_group_commit` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `power_loss__p6_full_aead` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `e2e_release_build` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `e2e_acceptance` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
