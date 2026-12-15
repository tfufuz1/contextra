# Contextra Benchmark und Belastungstest

> **UNVOLLSTAENDIG:** Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) (ABGEBROCHEN: 136, PENDING: 0)

- Commit `d702f223d` (2026-12-15 10:45:58 +0100), Branch `main`, ungespeicherte Aenderungen: True, Cargo.lock `7977c6514fcb`, reproduzierbar: NEIN
- Start 2026-12-15T09:47:19+00:00, Dauer 31.0 min, Profil `smoke`, Wiederholungen je Bench 1 (adaptiv bis 5 bei CV > 30 %)
- Host: Linux-7.3.3-1-liquorix-amd64-x86_64-with-glibc2.41 | 8 CPUs | 9 GiB RAM
- CPU: AMD Ryzen 5 3500U with Radeon Vega Mobile Gfx
- Toolchain: rustc 1.89.0 (29483883e 2025-08-04)
- Messverzeichnis: `<REPO>/evidence/bench-20261215T094719Z-d702f223d/tmp`, fsync wirksam: True
- native: False, Overflow-Checks aus: False, tune: False

## Gesamt

- **ABGEBROCHEN**: 136
- **INFO**: 1
- **PASS**: 4

**Profil smoke: Funktionstest der Pipeline, keine Messaussage.**

**Warnungen zur Messumgebung:**
- Swap in Benutzung (12047 MiB, I/O=4 Seiten; --tune versucht swapoff, sonst `sudo swapoff -a`)
- Last 2.00 je CPU (Grenze 0.25; Messungen werden ggf. DEGRADED markiert)
- RLIMIT_MEMLOCK hard=8192 KiB: mlock(FailClosed) in sys_bench/Compliance-Profil scheitert wahrscheinlich (limits.conf / `ulimit -Hl unlimited`)
- Arbeitsbaum dirty: Lauf nicht exakt reproduzierbar (worktree.patch liegt bei)

## Rote Schritte, Abbrueche und Luecken

| Schritt | Status | Sek | Detail | Log |
|---|---|---|---|---|
| `build__bench__competitive_kv` | ABGEBROCHEN | 1846.4 | Thermik-Notabbruch: CPU 99.5 C >= 99.5 C.  | `logs/005_build__bench__competitive_kv.log` |
| `build__crypto__crypto_benchmarks` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `build__graph__binary_edge_regression` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `build__graph__csr_traversal_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `build__infer-http__ollama_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `build__ingest__bm_ingest` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `build__simd__simd_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `build__store__block_cache_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `build__store__lsm_commit_probe_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `build__store__lsm_concurrency_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `build__store__memtable_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `build__store__redb_comparative_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `build__store__sstable_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `build__store__txn_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `build__store__wal_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `build__sys__sys_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `build__testkit__testkit_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `build__text__text_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `build__types__types_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `build__vector__acorn_vs_post_filter` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `build__vector__distance_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `build__vector__distance_nan_impact_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `build__vector__hnsw_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `build__vector__sq8_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `unsafe_inventar` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `panic_flaeche` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `fmt` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `clippy` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `check_tooling` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `deny` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `audit` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `zero_panic_clippy` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `arch_gate` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `gate_erasure_gates` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `gate_no_global_faults` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `gate_bench_inventory` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `gate_docs_consistency` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `gate_workspace_map` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `gate_git_hygiene` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `gate_release_ohne_fault` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `store_fault_injection` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `fsync_syscall_check` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress_build__store` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress__store__par_1` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress_doc__store` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress_build__engine` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress__engine__par_1` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress_doc__engine` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress_build__vector` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress__vector__par_1` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress_doc__vector` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress_build__simd` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress__simd__par_1` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress_doc__simd` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress_build__sys` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress__sys__par_1` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress_doc__sys` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress_build__text` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress__text__par_1` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress_doc__text` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress_build__types` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress__types__par_1` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress_doc__types` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress_build__ports` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress__ports__par_1` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress_doc__ports` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress_build__crypto` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress__crypto__par_1` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress_doc__crypto` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress_build__ingest` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress__ingest__par_1` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress_doc__ingest` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress_build__graph` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress__graph__par_1` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress_doc__graph` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress_build__mcp` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress__mcp__par_1` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress_doc__mcp` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress_build__cli` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress__cli__par_1` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress_doc__cli` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress_build__testkit` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress__testkit__par_1` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress_doc__testkit` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress_build__infer-http` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress__infer-http__par_1` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress_doc__infer-http` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress_build__contextra` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress__contextra__par_1` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress_doc__contextra` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress_build__arch-tests` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress__arch-tests__par_1` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress_doc__arch-tests` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress_build__bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress__bench__par_1` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress_doc__bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress_build__checkpoint` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress__checkpoint__par_1` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress_doc__checkpoint` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress_build__e2e` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress__e2e__par_1` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress_doc__e2e` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress_build__storebench` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress__storebench__par_1` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `stress_doc__storebench` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `bench__bench__competitive_kv` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `bench__crypto__crypto_benchmarks` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `bench__graph__binary_edge_regression` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `bench__graph__csr_traversal_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `bench__infer-http__ollama_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `bench__ingest__bm_ingest` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `bench__simd__simd_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `bench__store__block_cache_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `bench__store__lsm_commit_probe_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `bench__store__lsm_concurrency_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `bench__store__memtable_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `bench__store__redb_comparative_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `bench__store__sstable_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `bench__store__txn_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `bench__store__wal_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `bench__sys__sys_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `bench__testkit__testkit_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `bench__text__text_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `bench__types__types_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `bench__vector__acorn_vs_post_filter` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `bench__vector__distance_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `bench__vector__distance_nan_impact_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `bench__vector__hnsw_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `bench__vector__sq8_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `harness_build` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `harness_cli_probe` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `harness_synthetisch` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `harness_bm25_de_mini` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `harness_ann_synthetisch` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `harness_scale__2000` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |
| `harness_scale__30000` | ABGEBROCHEN | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) | `` |

## Abdeckungsmatrix (schlechtester Status je Crate; `-` = kein Schritt geplant = Evidenzluecke)

| Crate | stress | loom | miri | asan | tsan | fuzz |
|---|---|---|---|---|---|---|
| arch-tests | ABGEBROCHEN | - | - | - | - | - |
| bench | ABGEBROCHEN | - | - | - | - | - |
| checkpoint | ABGEBROCHEN | - | - | - | - | - |
| cli | ABGEBROCHEN | - | - | - | - | - |
| contextra | ABGEBROCHEN | - | - | - | - | - |
| crypto | ABGEBROCHEN | - | - | - | - | - |
| e2e | ABGEBROCHEN | - | - | - | - | - |
| engine | ABGEBROCHEN | - | - | - | - | - |
| graph | ABGEBROCHEN | - | - | - | - | - |
| infer-http | ABGEBROCHEN | - | - | - | - | - |
| ingest | ABGEBROCHEN | - | - | - | - | - |
| mcp | ABGEBROCHEN | - | - | - | - | - |
| ports | ABGEBROCHEN | - | - | - | - | - |
| simd | ABGEBROCHEN | - | - | - | - | - |
| store | ABGEBROCHEN | - | - | - | - | - |
| storebench | ABGEBROCHEN | - | - | - | - | - |
| sys | ABGEBROCHEN | - | - | - | - | - |
| testkit | ABGEBROCHEN | - | - | - | - | - |
| text | ABGEBROCHEN | - | - | - | - | - |
| types | ABGEBROCHEN | - | - | - | - | - |
| vector | ABGEBROCHEN | - | - | - | - | - |

## Stress / Belastungstests (Release, mehrere Laeufe)

| Crate | Status | Tests | Laeufe | rot | flaky | Hang/Crash | Detail |
|---|---|---|---|---|---|---|---|
| store | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| store__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| store | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| engine | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| engine__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| engine | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| vector | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| vector__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| vector | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| simd | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| simd__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| simd | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| sys | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| sys__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| sys | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| text | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| text__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| text | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| types | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| types__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| types | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| ports | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| ports__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| ports | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| crypto | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| crypto__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| crypto | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| ingest | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| ingest__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| ingest | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| graph | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| graph__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| graph | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| mcp | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| mcp__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| mcp | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| cli | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| cli__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| cli | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| testkit | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| testkit__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| testkit | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| infer-http | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| infer-http__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| infer-http | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| contextra | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| contextra__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| contextra | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| arch-tests | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| arch-tests__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| arch-tests | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| bench | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| bench__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| bench | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| checkpoint | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| checkpoint__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| checkpoint | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| e2e | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| e2e__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| e2e | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| storebench | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| storebench__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| storebench | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |

## Evidenz-Vollstaendigkeit

| Gruppe | geplant | PASS/INFO | rot (FAIL/TIMEOUT/PARTIAL/UNGUELTIG/ABGEBROCHEN) | Luecke (SKIPPED) |
|---|---|---|---|---|
| setup | 5 | 5 | 0 | 0 |
| build | 24 | 0 | 24 | 0 |
| check | 18 | 0 | 18 | 0 |
| stress | 63 | 0 | 63 | 0 |
| bench | 24 | 0 | 24 | 0 |
| harness | 7 | 0 | 7 | 0 |

## Nicht gemessen (aus diesem Lauf nicht ableitbar)

- Hybrid-Retrieval gegen bestes Einzelsignal (P1): kein Korpus mit echten Embeddings
- Hybrid-Recall gegen echte Embeddings (scale-100k nutzt synthetische Zufallsvektoren: Recall@10 der Vektorsuche, Hybrid-Latenz, Reopen)
- Reranking (keine ONNX-Inferenz)

## Alle Schritte

| Gruppe | Schritt | Status | Sek | CPU s | RSS MiB | Detail |
|---|---|---|---|---|---|---|
| setup | `system_deps` | PASS | 0.0 | 0.0 | 0.0 | cc, git, curl, make vorhanden |
| setup | `rust_toolchain` | PASS | 0.5 | 0.0 | 0.0 | cargo 1.89.0 (c24e10642 2025-06-23) \| Pin 1.89.0 |
| setup | `workspace_metadata` | PASS | 1.0 | 0.0 | 0.0 | 21 Workspace-Crates, 21 ausgewaehlt, target=<REPO>/target |
| setup | `cargo_fetch` | PASS | 0.5 | 0.0 | 0.0 | Abhaengigkeiten offline im Cache vorhanden |
| setup | `messumgebung` | INFO | 5.8 | 0.0 | 0.0 | Swap in Benutzung (12047 MiB, I/O=4 Seiten; --tune versucht swapoff, sonst `sudo swapoff -a`); Last 2.00 je CPU (Grenze 0.25; Messungen werd |
| build | `build__bench__competitive_kv` | ABGEBROCHEN | 1846.4 | 0.2 | 7.3 | Thermik-Notabbruch: CPU 99.5 C >= 99.5 C.  |
| build | `build__crypto__crypto_benchmarks` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| build | `build__graph__binary_edge_regression` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| build | `build__graph__csr_traversal_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| build | `build__infer-http__ollama_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| build | `build__ingest__bm_ingest` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| build | `build__simd__simd_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| build | `build__store__block_cache_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| build | `build__store__lsm_commit_probe_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| build | `build__store__lsm_concurrency_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| build | `build__store__memtable_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| build | `build__store__redb_comparative_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| build | `build__store__sstable_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| build | `build__store__txn_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| build | `build__store__wal_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| build | `build__sys__sys_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| build | `build__testkit__testkit_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| build | `build__text__text_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| build | `build__types__types_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| build | `build__vector__acorn_vs_post_filter` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| build | `build__vector__distance_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| build | `build__vector__distance_nan_impact_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| build | `build__vector__hnsw_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| build | `build__vector__sq8_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| check | `unsafe_inventar` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| check | `panic_flaeche` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| check | `fmt` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| check | `clippy` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| check | `check_tooling` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| check | `deny` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| check | `audit` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| check | `zero_panic_clippy` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| check | `arch_gate` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| check | `gate_erasure_gates` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| check | `gate_no_global_faults` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| check | `gate_bench_inventory` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| check | `gate_docs_consistency` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| check | `gate_workspace_map` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| check | `gate_git_hygiene` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| check | `gate_release_ohne_fault` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| check | `store_fault_injection` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| check | `fsync_syscall_check` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress_build__store` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress__store__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress_doc__store` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress_build__engine` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress__engine__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress_doc__engine` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress_build__vector` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress__vector__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress_doc__vector` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress_build__simd` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress__simd__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress_doc__simd` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress_build__sys` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress__sys__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress_doc__sys` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress_build__text` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress__text__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress_doc__text` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress_build__types` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress__types__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress_doc__types` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress_build__ports` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress__ports__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress_doc__ports` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress_build__crypto` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress__crypto__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress_doc__crypto` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress_build__ingest` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress__ingest__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress_doc__ingest` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress_build__graph` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress__graph__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress_doc__graph` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress_build__mcp` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress__mcp__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress_doc__mcp` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress_build__cli` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress__cli__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress_doc__cli` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress_build__testkit` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress__testkit__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress_doc__testkit` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress_build__infer-http` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress__infer-http__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress_doc__infer-http` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress_build__contextra` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress__contextra__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress_doc__contextra` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress_build__arch-tests` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress__arch-tests__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress_doc__arch-tests` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress_build__bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress__bench__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress_doc__bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress_build__checkpoint` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress__checkpoint__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress_doc__checkpoint` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress_build__e2e` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress__e2e__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress_doc__e2e` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress_build__storebench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress__storebench__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| stress | `stress_doc__storebench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| bench | `bench__bench__competitive_kv` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| bench | `bench__crypto__crypto_benchmarks` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| bench | `bench__graph__binary_edge_regression` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| bench | `bench__graph__csr_traversal_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| bench | `bench__infer-http__ollama_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| bench | `bench__ingest__bm_ingest` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| bench | `bench__simd__simd_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| bench | `bench__store__block_cache_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| bench | `bench__store__lsm_commit_probe_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| bench | `bench__store__lsm_concurrency_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| bench | `bench__store__memtable_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| bench | `bench__store__redb_comparative_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| bench | `bench__store__sstable_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| bench | `bench__store__txn_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| bench | `bench__store__wal_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| bench | `bench__sys__sys_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| bench | `bench__testkit__testkit_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| bench | `bench__text__text_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| bench | `bench__types__types_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| bench | `bench__vector__acorn_vs_post_filter` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| bench | `bench__vector__distance_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| bench | `bench__vector__distance_nan_impact_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| bench | `bench__vector__hnsw_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| bench | `bench__vector__sq8_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| harness | `harness_build` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| harness | `harness_cli_probe` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| harness | `harness_synthetisch` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| harness | `harness_bm25_de_mini` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| harness | `harness_ann_synthetisch` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| harness | `harness_scale__2000` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
| harness | `harness_scale__30000` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Thermik-Notgrenze (CPU-Temperatur 99.5 C >= 99.5 C) |
