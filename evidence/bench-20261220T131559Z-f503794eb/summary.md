# Contextra Benchmark und Belastungstest

> **UNVOLLSTAENDIG:** Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) (ABGEBROCHEN: 252, PENDING: 0)

- Commit `f503794eb` (2026-12-20 09:59:03 +0100), Branch `main`, ungespeicherte Aenderungen: False, Cargo.lock `7184b8d4c69f`, reproduzierbar: ja
- Start 2026-12-20T13:15:59+00:00, Dauer 0.6 min, Profil `laptop`, Wiederholungen je Bench 3 (adaptiv bis 5 bei CV > 30 %) — **nicht entscheidungsfaehig: Messung n=3 < 5**
- Host: Linux-7.3.3-1-liquorix-amd64-x86_64-with-glibc2.41 | 8 CPUs | 9 GiB RAM
- CPU: AMD Ryzen 5 3500U with Radeon Vega Mobile Gfx
- Toolchain: rustc 1.89.0 (29483883e 2025-08-04)
- Messverzeichnis: `<REPO>/evidence/bench-20261220T131559Z-f503794eb/tmp`, fsync wirksam: True
- native: False, Overflow-Checks aus: False, tune: False

## Gesamt

- **ABGEBROCHEN**: 252
- **INFO**: 1
- **PASS**: 32

**Warnungen zur Messumgebung:**
- Swap belegt (2208 MiB), aber ruhend (0 Seiten I/O -> kein Messabbruch)
- RLIMIT_MEMLOCK hard=8192 KiB: mlock(FailClosed) in sys_bench/Compliance-Profil scheitert wahrscheinlich (limits.conf / `ulimit -Hl unlimited`)

## Rote Schritte, Abbrueche und Luecken

| Schritt | Status | Sek | Detail | Log |
|---|---|---|---|---|
| `clippy` | ABGEBROCHEN | 2.4 | Abbruch: Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB). | `logs/033_clippy.log` |
| `check_tooling` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `deny` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `audit` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `zero_panic_clippy` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `arch_gate` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `gate_erasure_gates` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `gate_no_global_faults` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `gate_bench_inventory` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `gate_docs_consistency` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `gate_workspace_map` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `gate_git_hygiene` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `gate_release_ohne_fault` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `store_fault_injection` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `fsync_syscall_check` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress_build__store` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__store__par_1` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__store__t1_2` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__store__t2n_3` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__store__par_4` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__store__t1_5` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__store__t2n_6` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress_doc__store` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress_build__engine` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__engine__par_1` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__engine__t1_2` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__engine__t2n_3` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__engine__par_4` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__engine__t1_5` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__engine__t2n_6` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress_doc__engine` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress_build__vector` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__vector__par_1` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__vector__t1_2` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__vector__t2n_3` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__vector__par_4` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__vector__t1_5` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__vector__t2n_6` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress_doc__vector` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress_build__simd` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__simd__par_1` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__simd__t1_2` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__simd__t2n_3` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__simd__par_4` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__simd__t1_5` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__simd__t2n_6` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress_doc__simd` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress_build__sys` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__sys__par_1` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__sys__t1_2` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__sys__t2n_3` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__sys__par_4` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__sys__t1_5` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__sys__t2n_6` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress_doc__sys` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress_build__text` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__text__par_1` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__text__t1_2` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__text__t2n_3` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__text__par_4` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__text__t1_5` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__text__t2n_6` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress_doc__text` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress_build__types` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__types__par_1` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__types__t1_2` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__types__t2n_3` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__types__par_4` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__types__t1_5` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__types__t2n_6` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress_doc__types` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress_build__ports` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__ports__par_1` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__ports__t1_2` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__ports__t2n_3` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__ports__par_4` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__ports__t1_5` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__ports__t2n_6` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress_doc__ports` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress_build__crypto` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__crypto__par_1` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__crypto__t1_2` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__crypto__t2n_3` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__crypto__par_4` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__crypto__t1_5` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__crypto__t2n_6` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress_doc__crypto` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress_build__ingest` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__ingest__par_1` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__ingest__t1_2` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__ingest__t2n_3` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__ingest__par_4` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__ingest__t1_5` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__ingest__t2n_6` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress_doc__ingest` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress_build__graph` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__graph__par_1` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__graph__t1_2` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__graph__t2n_3` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress_doc__graph` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress_build__mcp` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__mcp__par_1` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__mcp__t1_2` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__mcp__t2n_3` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__mcp__par_4` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__mcp__t1_5` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__mcp__t2n_6` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress_doc__mcp` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress_build__cli` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__cli__par_1` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__cli__t1_2` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__cli__t2n_3` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress_doc__cli` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress_build__testkit` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__testkit__par_1` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__testkit__t1_2` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__testkit__t2n_3` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress_doc__testkit` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress_build__infer-http` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__infer-http__par_1` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__infer-http__t1_2` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__infer-http__t2n_3` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress_doc__infer-http` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress_build__contextra` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__contextra__par_1` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__contextra__t1_2` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__contextra__t2n_3` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress_doc__contextra` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress_build__adapt` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__adapt__par_1` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__adapt__t1_2` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__adapt__t2n_3` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress_doc__adapt` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress_build__arch-tests` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__arch-tests__par_1` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__arch-tests__t1_2` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__arch-tests__t2n_3` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress_doc__arch-tests` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress_build__bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__bench__par_1` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__bench__t1_2` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__bench__t2n_3` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress_doc__bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress_build__checkpoint` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__checkpoint__par_1` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__checkpoint__t1_2` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__checkpoint__t2n_3` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress_doc__checkpoint` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress_build__e2e` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__e2e__par_1` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__e2e__t1_2` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__e2e__t2n_3` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress_doc__e2e` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress_build__storebench` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__storebench__par_1` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__storebench__t1_2` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress__storebench__t2n_3` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `stress_doc__storebench` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `bench__bench__competitive_kv` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `bench__bench__engine_core_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `bench__crypto__crypto_benchmarks` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `bench__graph__binary_edge_regression` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `bench__graph__csr_traversal_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `bench__infer-http__ollama_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `bench__ingest__bm_ingest` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `bench__simd__simd_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `bench__store__block_cache_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `bench__store__lsm_commit_probe_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `bench__store__lsm_concurrency_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `bench__store__memtable_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `bench__store__redb_comparative_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `bench__store__sstable_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `bench__store__txn_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `bench__store__wal_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `bench__sys__sys_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `bench__testkit__testkit_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `bench__text__text_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `bench__types__types_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `bench__vector__acorn_vs_post_filter` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `bench__vector__distance_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `bench__vector__distance_nan_impact_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `bench__vector__hnsw_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `bench__vector__sq8_bench` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `harness_build` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `harness_cli_probe` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `harness_synthetisch` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `harness_bm25_de_mini` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `harness_ann_synthetisch` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `harness_scale__2000` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `harness_scale__10000` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `harness_scale__30000` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `harness_r1_measure` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `harness_r1_measure_wal_rest` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `storebench_build` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `harness_storebench` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `loom__engine` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `loom__store` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `loom__testkit` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `loom__vector` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `nightly_tooling` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `miri__simd__sb` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `miri__simd__tb` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `miri__store__sb` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `miri__store__tb` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `miri__sys__sb` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `miri__sys__tb` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `san__asan__simd` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `san__asan__store` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `san__asan__sys` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `san__asan__vector` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `san__tsan__engine` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `san__tsan__graph` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `san__tsan__store` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `san__tsan__vector` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `fuzz_tooling` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `fuzz__crypto__decrypt_fuzz` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `fuzz__graph__fuzz_graph_persist` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `fuzz__ingest__fuzz_detect` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `fuzz__ingest__fuzz_docx` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `fuzz__ingest__fuzz_email` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `fuzz__ingest__fuzz_pdf` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `fuzz__ingest__fuzz_pipeline` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `fuzz__ingest__fuzz_safe_archive` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `fuzz__ingest__fuzz_safe_xml` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `fuzz__ingest__fuzz_text` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `fuzz__mcp__fuzz_jsonrpc_parsing` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `fuzz__mcp__fuzz_prompt_injection_guard` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `fuzz__store__fuzz_compaction_interleave` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `fuzz__store__fuzz_csg2_decode` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `fuzz__store__fuzz_inspect_frame_slice` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `fuzz__store__fuzz_manifest_load` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `fuzz__store__fuzz_memtable_concurrent` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `fuzz__store__fuzz_recovery_arbitrary_state` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `fuzz__store__fuzz_sstable_binary_search` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `fuzz__store__fuzz_sstable_block_footer` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `fuzz__store__fuzz_tenant_codec` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `fuzz__store__fuzz_wal_replay` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `fuzz__store__wal_mutation_chaos` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `fuzz__store__wal_roundtrip` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `fuzz__text__fuzz_bm25_tokenize` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `fuzz__text__fuzz_tokenizer_smoke` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `fuzz__types__fuzz_byte_reader` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `fuzz__vector__fuzz_hnsw_persistence` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `fuzz__vector__hnsw_insert_search` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `loom_gate` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `power_loss__p6_full_single_op` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `power_loss__p6_full_batch` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `power_loss__p6_full_segment_rollover` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `power_loss__p6_full_group_commit` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `power_loss__p6_full_aead` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `e2e_release_build` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |
| `e2e_acceptance` | ABGEBROCHEN | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) | `` |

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

Crates mit `unsafe` (Anzahl) und Miri-Abdeckung: simd=369, sys=55

## Stress / Belastungstests (Release, mehrere Laeufe)

| Crate | Status | Tests | Laeufe | rot | flaky | Hang/Crash | Detail |
|---|---|---|---|---|---|---|---|
| store | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| store__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| store__t1_2 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| store__t2n_3 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| store__par_4 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| store__t1_5 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| store__t2n_6 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| store | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| engine | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| engine__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| engine__t1_2 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| engine__t2n_3 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| engine__par_4 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| engine__t1_5 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| engine__t2n_6 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| engine | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| vector | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| vector__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| vector__t1_2 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| vector__t2n_3 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| vector__par_4 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| vector__t1_5 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| vector__t2n_6 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| vector | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| simd | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| simd__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| simd__t1_2 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| simd__t2n_3 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| simd__par_4 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| simd__t1_5 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| simd__t2n_6 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| simd | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| sys | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| sys__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| sys__t1_2 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| sys__t2n_3 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| sys__par_4 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| sys__t1_5 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| sys__t2n_6 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| sys | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| text | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| text__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| text__t1_2 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| text__t2n_3 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| text__par_4 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| text__t1_5 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| text__t2n_6 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| text | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| types | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| types__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| types__t1_2 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| types__t2n_3 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| types__par_4 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| types__t1_5 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| types__t2n_6 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| types | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| ports | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| ports__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| ports__t1_2 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| ports__t2n_3 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| ports__par_4 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| ports__t1_5 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| ports__t2n_6 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| ports | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| crypto | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| crypto__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| crypto__t1_2 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| crypto__t2n_3 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| crypto__par_4 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| crypto__t1_5 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| crypto__t2n_6 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| crypto | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| ingest | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| ingest__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| ingest__t1_2 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| ingest__t2n_3 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| ingest__par_4 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| ingest__t1_5 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| ingest__t2n_6 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| ingest | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| graph | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| graph__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| graph__t1_2 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| graph__t2n_3 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| graph | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| mcp | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| mcp__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| mcp__t1_2 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| mcp__t2n_3 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| mcp__par_4 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| mcp__t1_5 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| mcp__t2n_6 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| mcp | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| cli | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| cli__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| cli__t1_2 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| cli__t2n_3 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| cli | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| testkit | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| testkit__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| testkit__t1_2 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| testkit__t2n_3 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| testkit | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| infer-http | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| infer-http__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| infer-http__t1_2 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| infer-http__t2n_3 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| infer-http | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| contextra | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| contextra__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| contextra__t1_2 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| contextra__t2n_3 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| contextra | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| adapt | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| adapt__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| adapt__t1_2 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| adapt__t2n_3 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| adapt | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| arch-tests | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| arch-tests__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| arch-tests__t1_2 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| arch-tests__t2n_3 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| arch-tests | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| bench | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| bench__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| bench__t1_2 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| bench__t2n_3 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| bench | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| checkpoint | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| checkpoint__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| checkpoint__t1_2 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| checkpoint__t2n_3 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| checkpoint | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| e2e | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| e2e__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| e2e__t1_2 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| e2e__t2n_3 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| e2e | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| storebench | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| storebench__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| storebench__t1_2 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| storebench__t2n_3 | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| storebench | ABGEBROCHEN | - | - | - | - | - | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |

## Ressourcenverbrauch (Top 12 nach CPU-Zeit)

| Schritt | Wand s | CPU user s | CPU sys s | Spitzen-RSS MiB |
|---|---:|---:|---:|---:|
| `fmt` | 5.0 | 4.6 | 0.2 | 77.0 |
| `build__infer-http__ollama_bench` | 0.5 | 0.3 | 0.1 | 77.4 |
| `build__bench__competitive_kv` | 0.5 | 0.2 | 0.1 | 71.8 |
| `build__bench__engine_core_bench` | 0.5 | 0.2 | 0.1 | 71.9 |
| `build__crypto__crypto_benchmarks` | 0.5 | 0.2 | 0.1 | 69.5 |
| `build__graph__binary_edge_regression` | 0.4 | 0.2 | 0.1 | 68.2 |
| `build__graph__csr_traversal_bench` | 0.4 | 0.2 | 0.1 | 67.7 |
| `build__ingest__bm_ingest` | 0.5 | 0.2 | 0.1 | 71.5 |
| `build__simd__simd_bench` | 0.4 | 0.2 | 0.1 | 63.9 |
| `build__store__block_cache_bench` | 0.5 | 0.2 | 0.1 | 70.6 |
| `build__store__lsm_commit_probe_bench` | 0.5 | 0.2 | 0.1 | 70.3 |
| `build__store__lsm_concurrency_bench` | 0.5 | 0.2 | 0.1 | 70.0 |

## Evidenz-Vollstaendigkeit

| Gruppe | geplant | PASS/INFO | rot (FAIL/TIMEOUT/PARTIAL/UNGUELTIG/ABGEBROCHEN) | Luecke (SKIPPED) |
|---|---|---|---|---|
| setup | 5 | 5 | 0 | 0 |
| build | 25 | 25 | 0 | 0 |
| check | 18 | 3 | 15 | 0 |
| stress | 143 | 0 | 143 | 0 |
| bench | 25 | 0 | 25 | 0 |
| harness | 12 | 0 | 12 | 0 |
| deep | 57 | 0 | 57 | 0 |

## Nicht gemessen (aus diesem Lauf nicht ableitbar)

- Hybrid-Retrieval gegen bestes Einzelsignal (P1): kein Korpus mit echten Embeddings
- Hybrid-Recall gegen echte Embeddings (scale-100k nutzt synthetische Zufallsvektoren: Recall@10 der Vektorsuche, Hybrid-Latenz, Reopen)
- Reranking (keine ONNX-Inferenz)

## Alle Schritte

| Gruppe | Schritt | Status | Sek | CPU s | RSS MiB | Detail |
|---|---|---|---|---|---|---|
| setup | `system_deps` | PASS | 0.0 | 0.0 | 0.0 | cc, git, curl, make vorhanden |
| setup | `rust_toolchain` | PASS | 0.1 | 0.0 | 0.0 | cargo 1.89.0 (c24e10642 2025-06-23) \| Pin 1.89.0 |
| setup | `workspace_metadata` | PASS | 0.2 | 0.0 | 0.0 | 22 Workspace-Crates, 22 ausgewaehlt, target=<REPO>/target |
| setup | `cargo_fetch` | PASS | 0.9 | 0.0 | 0.0 | Abhaengigkeiten offline im Cache vorhanden |
| setup | `messumgebung` | INFO | 3.2 | 0.0 | 0.0 | Swap belegt (2208 MiB), aber ruhend (0 Seiten I/O -> kein Messabbruch); RLIMIT_MEMLOCK hard=8192 KiB: mlock(FailClosed) in sys_bench/Complia |
| build | `build__bench__competitive_kv` | PASS | 0.5 | 0.3 | 71.8 |  |
| build | `build__bench__engine_core_bench` | PASS | 0.5 | 0.3 | 71.9 |  |
| build | `build__crypto__crypto_benchmarks` | PASS | 0.5 | 0.3 | 69.5 |  |
| build | `build__graph__binary_edge_regression` | PASS | 0.4 | 0.3 | 68.2 |  |
| build | `build__graph__csr_traversal_bench` | PASS | 0.4 | 0.3 | 67.7 |  |
| build | `build__infer-http__ollama_bench` | PASS | 0.5 | 0.4 | 77.4 |  |
| build | `build__ingest__bm_ingest` | PASS | 0.5 | 0.3 | 71.5 |  |
| build | `build__simd__simd_bench` | PASS | 0.4 | 0.3 | 63.9 |  |
| build | `build__store__block_cache_bench` | PASS | 0.5 | 0.3 | 70.6 |  |
| build | `build__store__lsm_commit_probe_bench` | PASS | 0.5 | 0.3 | 70.3 |  |
| build | `build__store__lsm_concurrency_bench` | PASS | 0.5 | 0.3 | 70.0 |  |
| build | `build__store__memtable_bench` | PASS | 0.5 | 0.3 | 70.4 |  |
| build | `build__store__redb_comparative_bench` | PASS | 0.5 | 0.3 | 70.7 |  |
| build | `build__store__sstable_bench` | PASS | 0.5 | 0.3 | 70.5 |  |
| build | `build__store__txn_bench` | PASS | 0.5 | 0.3 | 70.5 |  |
| build | `build__store__wal_bench` | PASS | 0.5 | 0.3 | 70.2 |  |
| build | `build__sys__sys_bench` | PASS | 0.4 | 0.3 | 66.1 |  |
| build | `build__testkit__testkit_bench` | PASS | 0.4 | 0.3 | 67.1 |  |
| build | `build__text__text_bench` | PASS | 0.4 | 0.3 | 67.2 |  |
| build | `build__types__types_bench` | PASS | 0.4 | 0.3 | 66.1 |  |
| build | `build__vector__acorn_vs_post_filter` | PASS | 0.4 | 0.3 | 68.9 |  |
| build | `build__vector__distance_bench` | PASS | 0.4 | 0.3 | 69.1 |  |
| build | `build__vector__distance_nan_impact_bench` | PASS | 0.4 | 0.3 | 69.1 |  |
| build | `build__vector__hnsw_bench` | PASS | 0.4 | 0.3 | 69.2 |  |
| build | `build__vector__sq8_bench` | PASS | 0.4 | 0.3 | 68.8 |  |
| check | `unsafe_inventar` | PASS | 2.3 | 0.0 | 0.0 | 424 unsafe in 2 Crates (nur Inseln; Miri/ASan-Status siehe Abdeckungsmatrix): simd=369, sys=55 |
| check | `panic_flaeche` | PASS | 0.8 | 0.0 | 0.0 | 29 unwrap/expect/panic!/todo im Produktionscode (Slice-Indexierung: siehe clippy): infer-http=29 |
| check | `fmt` | PASS | 5.0 | 4.8 | 77.0 |  |
| check | `clippy` | ABGEBROCHEN | 2.4 | 0.1 | 266.91796875 | Abbruch: Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB). |
| check | `check_tooling` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| check | `deny` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| check | `audit` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| check | `zero_panic_clippy` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| check | `arch_gate` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| check | `gate_erasure_gates` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| check | `gate_no_global_faults` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| check | `gate_bench_inventory` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| check | `gate_docs_consistency` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| check | `gate_workspace_map` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| check | `gate_git_hygiene` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| check | `gate_release_ohne_fault` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| check | `store_fault_injection` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| check | `fsync_syscall_check` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress_build__store` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__store__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__store__t1_2` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__store__t2n_3` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__store__par_4` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__store__t1_5` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__store__t2n_6` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress_doc__store` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress_build__engine` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__engine__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__engine__t1_2` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__engine__t2n_3` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__engine__par_4` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__engine__t1_5` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__engine__t2n_6` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress_doc__engine` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress_build__vector` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__vector__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__vector__t1_2` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__vector__t2n_3` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__vector__par_4` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__vector__t1_5` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__vector__t2n_6` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress_doc__vector` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress_build__simd` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__simd__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__simd__t1_2` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__simd__t2n_3` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__simd__par_4` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__simd__t1_5` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__simd__t2n_6` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress_doc__simd` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress_build__sys` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__sys__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__sys__t1_2` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__sys__t2n_3` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__sys__par_4` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__sys__t1_5` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__sys__t2n_6` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress_doc__sys` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress_build__text` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__text__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__text__t1_2` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__text__t2n_3` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__text__par_4` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__text__t1_5` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__text__t2n_6` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress_doc__text` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress_build__types` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__types__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__types__t1_2` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__types__t2n_3` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__types__par_4` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__types__t1_5` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__types__t2n_6` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress_doc__types` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress_build__ports` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__ports__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__ports__t1_2` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__ports__t2n_3` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__ports__par_4` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__ports__t1_5` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__ports__t2n_6` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress_doc__ports` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress_build__crypto` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__crypto__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__crypto__t1_2` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__crypto__t2n_3` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__crypto__par_4` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__crypto__t1_5` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__crypto__t2n_6` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress_doc__crypto` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress_build__ingest` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__ingest__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__ingest__t1_2` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__ingest__t2n_3` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__ingest__par_4` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__ingest__t1_5` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__ingest__t2n_6` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress_doc__ingest` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress_build__graph` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__graph__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__graph__t1_2` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__graph__t2n_3` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress_doc__graph` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress_build__mcp` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__mcp__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__mcp__t1_2` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__mcp__t2n_3` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__mcp__par_4` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__mcp__t1_5` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__mcp__t2n_6` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress_doc__mcp` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress_build__cli` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__cli__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__cli__t1_2` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__cli__t2n_3` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress_doc__cli` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress_build__testkit` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__testkit__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__testkit__t1_2` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__testkit__t2n_3` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress_doc__testkit` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress_build__infer-http` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__infer-http__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__infer-http__t1_2` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__infer-http__t2n_3` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress_doc__infer-http` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress_build__contextra` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__contextra__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__contextra__t1_2` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__contextra__t2n_3` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress_doc__contextra` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress_build__adapt` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__adapt__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__adapt__t1_2` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__adapt__t2n_3` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress_doc__adapt` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress_build__arch-tests` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__arch-tests__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__arch-tests__t1_2` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__arch-tests__t2n_3` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress_doc__arch-tests` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress_build__bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__bench__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__bench__t1_2` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__bench__t2n_3` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress_doc__bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress_build__checkpoint` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__checkpoint__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__checkpoint__t1_2` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__checkpoint__t2n_3` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress_doc__checkpoint` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress_build__e2e` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__e2e__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__e2e__t1_2` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__e2e__t2n_3` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress_doc__e2e` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress_build__storebench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__storebench__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__storebench__t1_2` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress__storebench__t2n_3` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| stress | `stress_doc__storebench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| bench | `bench__bench__competitive_kv` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| bench | `bench__bench__engine_core_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| bench | `bench__crypto__crypto_benchmarks` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| bench | `bench__graph__binary_edge_regression` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| bench | `bench__graph__csr_traversal_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| bench | `bench__infer-http__ollama_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| bench | `bench__ingest__bm_ingest` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| bench | `bench__simd__simd_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| bench | `bench__store__block_cache_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| bench | `bench__store__lsm_commit_probe_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| bench | `bench__store__lsm_concurrency_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| bench | `bench__store__memtable_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| bench | `bench__store__redb_comparative_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| bench | `bench__store__sstable_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| bench | `bench__store__txn_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| bench | `bench__store__wal_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| bench | `bench__sys__sys_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| bench | `bench__testkit__testkit_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| bench | `bench__text__text_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| bench | `bench__types__types_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| bench | `bench__vector__acorn_vs_post_filter` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| bench | `bench__vector__distance_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| bench | `bench__vector__distance_nan_impact_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| bench | `bench__vector__hnsw_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| bench | `bench__vector__sq8_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| harness | `harness_build` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| harness | `harness_cli_probe` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| harness | `harness_synthetisch` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| harness | `harness_bm25_de_mini` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| harness | `harness_ann_synthetisch` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| harness | `harness_scale__2000` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| harness | `harness_scale__10000` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| harness | `harness_scale__30000` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| harness | `harness_r1_measure` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| harness | `harness_r1_measure_wal_rest` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| harness | `storebench_build` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| harness | `harness_storebench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `loom__engine` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `loom__store` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `loom__testkit` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `loom__vector` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `nightly_tooling` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `miri__simd__sb` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `miri__simd__tb` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `miri__store__sb` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `miri__store__tb` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `miri__sys__sb` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `miri__sys__tb` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `san__asan__simd` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `san__asan__store` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `san__asan__sys` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `san__asan__vector` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `san__tsan__engine` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `san__tsan__graph` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `san__tsan__store` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `san__tsan__vector` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `fuzz_tooling` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `fuzz__crypto__decrypt_fuzz` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `fuzz__graph__fuzz_graph_persist` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `fuzz__ingest__fuzz_detect` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `fuzz__ingest__fuzz_docx` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `fuzz__ingest__fuzz_email` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `fuzz__ingest__fuzz_pdf` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `fuzz__ingest__fuzz_pipeline` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `fuzz__ingest__fuzz_safe_archive` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `fuzz__ingest__fuzz_safe_xml` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `fuzz__ingest__fuzz_text` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `fuzz__mcp__fuzz_jsonrpc_parsing` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `fuzz__mcp__fuzz_prompt_injection_guard` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `fuzz__store__fuzz_compaction_interleave` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `fuzz__store__fuzz_csg2_decode` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `fuzz__store__fuzz_inspect_frame_slice` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `fuzz__store__fuzz_manifest_load` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `fuzz__store__fuzz_memtable_concurrent` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `fuzz__store__fuzz_recovery_arbitrary_state` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `fuzz__store__fuzz_sstable_binary_search` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `fuzz__store__fuzz_sstable_block_footer` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `fuzz__store__fuzz_tenant_codec` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `fuzz__store__fuzz_wal_replay` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `fuzz__store__wal_mutation_chaos` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `fuzz__store__wal_roundtrip` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `fuzz__text__fuzz_bm25_tokenize` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `fuzz__text__fuzz_tokenizer_smoke` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `fuzz__types__fuzz_byte_reader` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `fuzz__vector__fuzz_hnsw_persistence` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `fuzz__vector__hnsw_insert_search` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `loom_gate` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `power_loss__p6_full_single_op` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `power_loss__p6_full_batch` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `power_loss__p6_full_segment_rollover` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `power_loss__p6_full_group_commit` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `power_loss__p6_full_aead` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `e2e_release_build` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
| deep | `e2e_acceptance` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch wegen Swap-Thrashing (Swap-Thrashing (25359 Seiten, MemAvailable=1332.5 MiB)) |
