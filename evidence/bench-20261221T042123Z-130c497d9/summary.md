# Contextra Benchmark und Belastungstest

- Commit `130c497d9` (2026-12-21 05:16:14 +0100), Branch `main`, ungespeicherte Aenderungen: False, Cargo.lock `e63c9f06b0ab`, reproduzierbar: ja
- Start 2026-12-21T04:21:23+00:00, Dauer 300.4 min, Profil `laptop`, Wiederholungen je Bench 3 (adaptiv bis 5 bei CV > 30 %) — **nicht entscheidungsfaehig: Messung n=3 < 5**
- Host: Linux-7.3.3-1-liquorix-amd64-x86_64-with-glibc2.41 | 8 CPUs | 9 GiB RAM
- CPU: AMD Ryzen 5 3500U with Radeon Vega Mobile Gfx
- Toolchain: rustc 1.89.0 (29483883e 2025-08-04)
- Messverzeichnis: `<REPO>/evidence/bench-20261221T042123Z-130c497d9/tmp`, fsync wirksam: True
- native: False, Overflow-Checks aus: False, tune: False

## Gesamt

- **FAIL**: 46
- **PARTIAL**: 3
- **SKIPPED**: 61
- **INFO**: 1
- **PASS**: 155

## Messqualitaet (bench/harness)

- **CLEAN** (16): `bench__crypto__crypto_benchmarks`, `bench__infer-http__ollama_bench`, `bench__ingest__bm_ingest`, `bench__simd__simd_bench`, `bench__store__block_cache_bench`, `bench__store__lsm_commit_probe_bench`, `bench__store__lsm_concurrency_bench`, `bench__store__memtable_bench`, `bench__store__redb_comparative_bench`, `bench__store__sstable_bench`, `bench__store__txn_bench`, `bench__store__wal_bench`, `bench__sys__sys_bench`, `bench__testkit__testkit_bench`, `bench__text__text_bench`, `bench__types__types_bench`

**Warnungen zur Messumgebung:**
- RLIMIT_MEMLOCK hard=8192 KiB: mlock(FailClosed) in sys_bench/Compliance-Profil scheitert wahrscheinlich (limits.conf / `ulimit -Hl unlimited`)

## Rote Schritte, Abbrueche und Luecken

| Schritt | Status | Sek | Detail | Log |
|---|---|---|---|---|
| `build__bench__competitive_kv` | FAIL | 52.0 | error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope \| error[E0599]: no variant named `Corrupt` found for enum `FormatError` | `logs/005_build__bench__competitive_kv.log` |
| `build__bench__engine_core_bench` | FAIL | 19.3 | error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope \| error[E0599]: no variant named `Corrupt` found for enum `FormatError` | `logs/006_build__bench__engine_core_bench.log` |
| `build__vector__acorn_vs_post_filter` | FAIL | 4.4 | error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope \| error[E0599]: no variant named `Corrupt` found for enum `FormatError` | `logs/023_build__vector__acorn_vs_post_filter.log` |
| `build__vector__distance_bench` | FAIL | 2.1 | error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope \| error[E0599]: no variant named `Corrupt` found for enum `FormatError` | `logs/024_build__vector__distance_bench.log` |
| `build__vector__distance_nan_impact_bench` | FAIL | 2.1 | error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope \| error[E0599]: no variant named `Corrupt` found for enum `FormatError` | `logs/025_build__vector__distance_nan_impact_bench.log` |
| `build__vector__hnsw_bench` | FAIL | 2.1 | error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope \| error[E0599]: no variant named `Corrupt` found for enum `FormatError` | `logs/026_build__vector__hnsw_bench.log` |
| `build__vector__hnsw_insert_bench` | FAIL | 2.1 | error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope \| error[E0599]: no variant named `Corrupt` found for enum `FormatError` | `logs/027_build__vector__hnsw_insert_bench.log` |
| `build__vector__sq8_bench` | FAIL | 2.1 | error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope \| error[E0599]: no variant named `Corrupt` found for enum `FormatError` | `logs/028_build__vector__sq8_bench.log` |
| `fmt` | FAIL | 5.1 | rc=1 | `logs/031_fmt.log` |
| `clippy` | FAIL | 216.4 | 10/19 Crates gruen; rot: contextra(57), bench(57), cli(57), engine(57), mcp(57), ports(3), types(17), vector(58), storebench(57) | `logs/032_clippy.log` |
| `zero_panic_clippy` | FAIL | 120.5 | 12 Crates gruen; rot: contextra(error[E0599]: no variant named `Corrupt` found for enum `error::FormatError` \| error[E0599]: no variant or associated item named `Other` found for enum `error::CorruptKind` in the current scope \| error[E0599]: no variant named `Corrupt` found for enum `error::FormatEr | `logs/036_zero_panic_clippy.log` |
| `gate_docs_consistency` | FAIL | 4.0 | rc=1 | `logs/041_gate_docs_consistency.log` |
| `stress__store__par_1` | FAIL | 442.9 | 808 Tests (par#1), 6 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build], 4 Waermepause(n): Zeitgrenzen in Tests nicht wertbar | `logs/048_stress__store__par_1.log` |
| `stress__store__t1_2` | FAIL | 675.2 | 808 Tests (t1#2), 6 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] | `logs/049_stress__store__t1_2.log` |
| `stress__store__t2n_3` | FAIL | 426.6 | 808 Tests (t2n#3), 6 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] | `logs/050_stress__store__t2n_3.log` |
| `stress__store__par_4` | FAIL | 491.5 | 808 Tests (par#4), 7 rot, 1 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build], 11 Waermepause(n): Zeitgrenzen in Tests nicht wertbar | `logs/051_stress__store__par_4.log` |
| `stress__store__t1_5` | FAIL | 818.3 | 808 Tests (t1#5), 6 rot, 1 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build], 1 Waermepause(n): Zeitgrenzen in Tests nicht wertbar | `logs/052_stress__store__t1_5.log` |
| `stress__store__t2n_6` | FAIL | 423.2 | 808 Tests (t2n#6), 6 rot, 1 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] | `logs/053_stress__store__t2n_6.log` |
| `stress_build__engine` | FAIL | 29.7 | Build der Tests fehlgeschlagen: error: target `v3e_red` in package `contextra-engine` requires the features: `test-utils` \| FEATURE-DEFEKT: Ziel braucht Features `test-utils` | `logs/055_stress_build__engine.log` |
| `stress_build__vector` | FAIL | 8.9 | Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope \| error[E0599]: no variant named `Corrupt` found for enum `FormatError` | `logs/063_stress_build__vector.log` |
| `stress__text__par_1` | FAIL | 18.3 | 288 Tests (par#1), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build], 2 Waermepause(n): Zeitgrenzen in Tests nicht wertbar | `logs/088_stress__text__par_1.log` |
| `stress__text__t1_2` | FAIL | 12.7 | 288 Tests (t1#2), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] | `logs/089_stress__text__t1_2.log` |
| `stress__text__t2n_3` | FAIL | 4.8 | 288 Tests (t2n#3), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] | `logs/090_stress__text__t2n_3.log` |
| `stress__text__par_4` | FAIL | 19.4 | 288 Tests (par#4), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build], 2 Waermepause(n): Zeitgrenzen in Tests nicht wertbar | `logs/091_stress__text__par_4.log` |
| `stress__text__t1_5` | FAIL | 12.8 | 288 Tests (t1#5), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] | `logs/092_stress__text__t1_5.log` |
| `stress__text__t2n_6` | FAIL | 5.1 | 288 Tests (t2n#6), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] | `logs/093_stress__text__t2n_6.log` |
| `stress_build__mcp` | FAIL | 56.6 | Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope \| error[E0599]: no variant named `Corrupt` found for enum `FormatError` | `logs/127_stress_build__mcp.log` |
| `stress_build__cli` | FAIL | 43.9 | Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope \| error[E0599]: no variant named `Corrupt` found for enum `FormatError` | `logs/135_stress_build__cli.log` |
| `stress_build__contextra` | FAIL | 2.7 | Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope \| error[E0599]: no variant named `Corrupt` found for enum `FormatError` | `logs/150_stress_build__contextra.log` |
| `stress_build__bench` | FAIL | 47.9 | Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope \| error[E0599]: no variant named `Corrupt` found for enum `FormatError` | `logs/160_stress_build__bench.log` |
| `stress_build__e2e` | FAIL | 2.7 | Build des Binaries contextra fehlgeschlagen (rc=101); e2e nicht ausgefuehrt | `logs/165_stress_build__e2e.log` |
| `stress_build__storebench` | FAIL | 2.2 | Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope \| error[E0599]: no variant named `Corrupt` found for enum `FormatError` | `logs/170_stress_build__storebench.log` |
| `harness_build` | FAIL | 22.0 | error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope \| error[E0599]: no variant named `Corrupt` found for enum `FormatError` | `logs/199_harness_build.log` |
| `storebench_build` | FAIL | 55.1 | error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope \| error[E0599]: no variant named `Corrupt` found for enum `FormatError` | `logs/209_storebench_build.log` |
| `loom__engine` | FAIL | 96.2 | error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope \| error[E0599]: no variant named `Corrupt` found for enum `FormatError` (0 ok, loom_vis_table) | `logs/211_loom__engine.log` |
| `loom__vector` | FAIL | 65.6 | error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope \| error[E0599]: no variant named `Corrupt` found for enum `FormatError` (0 ok, lib) | `logs/214_loom__vector.log` |
| `san__asan__store` | FAIL | 1425.7 | test:core: error: test failed, to rerun pass `-p contextra-store --test core` \| error: 1 target failed: (413 ok)  | `logs/223_san__asan__store.log` |
| `san__asan__vector` | FAIL | 33.4 | error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope \| error[E0599]: no variant named `Corrupt` found for enum `FormatError`  | `logs/225_san__asan__vector.log` |
| `san__tsan__engine` | FAIL | 53.2 | error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope \| error[E0599]: no variant named `Corrupt` found for enum `FormatError`  | `logs/226_san__tsan__engine.log` |
| `san__tsan__vector` | FAIL | 45.2 | error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope \| error[E0599]: no variant named `Corrupt` found for enum `FormatError`  | `logs/228_san__tsan__vector.log` |
| `fuzz__ingest__fuzz_safe_xml` | FAIL | 0.4 | error[E0433]: cannot find module or crate `quick_xml` in this scope \| error: could not compile `contextra-ingest-fuzz` (bin "fuzz_safe_xml") due to 1 previous error | `logs/237_fuzz__ingest__fuzz_safe_xml.log` |
| `fuzz__mcp__fuzz_jsonrpc_parsing` | FAIL | 129.5 | error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope \| error[E0599]: no variant named `Corrupt` found for enum `FormatError` | `logs/239_fuzz__mcp__fuzz_jsonrpc_parsing.log` |
| `fuzz__mcp__fuzz_prompt_injection_guard` | FAIL | 2.0 | error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope \| error[E0599]: no variant named `Corrupt` found for enum `FormatError` | `logs/240_fuzz__mcp__fuzz_prompt_injection_guard.log` |
| `fuzz__vector__fuzz_hnsw_persistence` | FAIL | 9.2 | error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope \| error[E0599]: no variant named `Corrupt` found for enum `FormatError` | `logs/256_fuzz__vector__fuzz_hnsw_persistence.log` |
| `fuzz__vector__hnsw_insert_search` | FAIL | 1.8 | error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant, associated function, or constant named `Other` found for enum `CorruptKind` in the current scope \| error[E0599]: no variant named `Corrupt` found for enum `FormatError` | `logs/257_fuzz__vector__hnsw_insert_search.log` |
| `e2e_release_build` | FAIL | 46.0 | error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or associated item named `Other` found for enum `CorruptKind` in the current scope \| error[E0599]: no variant named `Corrupt` found for enum `FormatError` | `logs/264_e2e_release_build.log` |
| `miri__store__sb` | PARTIAL | 1199.2 | Zeitlimit 20 min, 107 Tests ok, 0 ausgelassen (Iterationen per cfg!(miri) kuerzen) | `logs/218_miri__store__sb.log` |
| `miri__store__tb` | PARTIAL | 1199.2 | Zeitlimit 20 min, 107 Tests ok, 0 ausgelassen (Iterationen per cfg!(miri) kuerzen) | `logs/219_miri__store__tb.log` |
| `san__tsan__store` | PARTIAL | 1832.3 | test:core: Zeitlimit 20 min | `logs/227_san__tsan__store.log` |
| `stress__engine__par_1` | SKIPPED | 0.0 | Voraussetzung `stress_build__engine` ist FAIL (Build der Tests fehlgeschlagen: error: target `v3e_red` in package `contextra-engine` requires the f) | `logs/056_stress__engine__par_1.log` |
| `stress__engine__t1_2` | SKIPPED | 0.0 | Voraussetzung `stress_build__engine` ist FAIL (Build der Tests fehlgeschlagen: error: target `v3e_red` in package `contextra-engine` requires the f) | `logs/057_stress__engine__t1_2.log` |
| `stress__engine__t2n_3` | SKIPPED | 0.0 | Voraussetzung `stress_build__engine` ist FAIL (Build der Tests fehlgeschlagen: error: target `v3e_red` in package `contextra-engine` requires the f) | `logs/058_stress__engine__t2n_3.log` |
| `stress__engine__par_4` | SKIPPED | 0.0 | Voraussetzung `stress_build__engine` ist FAIL (Build der Tests fehlgeschlagen: error: target `v3e_red` in package `contextra-engine` requires the f) | `logs/059_stress__engine__par_4.log` |
| `stress__engine__t1_5` | SKIPPED | 0.0 | Voraussetzung `stress_build__engine` ist FAIL (Build der Tests fehlgeschlagen: error: target `v3e_red` in package `contextra-engine` requires the f) | `logs/060_stress__engine__t1_5.log` |
| `stress__engine__t2n_6` | SKIPPED | 0.0 | Voraussetzung `stress_build__engine` ist FAIL (Build der Tests fehlgeschlagen: error: target `v3e_red` in package `contextra-engine` requires the f) | `logs/061_stress__engine__t2n_6.log` |
| `stress_doc__engine` | SKIPPED | 0.0 | Voraussetzung `stress_build__engine` ist FAIL (Build der Tests fehlgeschlagen: error: target `v3e_red` in package `contextra-engine` requires the f) | `logs/062_stress_doc__engine.log` |
| `stress__vector__par_1` | SKIPPED | 0.0 | Voraussetzung `stress_build__vector` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) | `logs/064_stress__vector__par_1.log` |
| `stress__vector__t1_2` | SKIPPED | 0.0 | Voraussetzung `stress_build__vector` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) | `logs/065_stress__vector__t1_2.log` |
| `stress__vector__t2n_3` | SKIPPED | 0.0 | Voraussetzung `stress_build__vector` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) | `logs/066_stress__vector__t2n_3.log` |
| `stress__vector__par_4` | SKIPPED | 0.0 | Voraussetzung `stress_build__vector` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) | `logs/067_stress__vector__par_4.log` |
| `stress__vector__t1_5` | SKIPPED | 0.0 | Voraussetzung `stress_build__vector` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) | `logs/068_stress__vector__t1_5.log` |
| `stress__vector__t2n_6` | SKIPPED | 0.0 | Voraussetzung `stress_build__vector` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) | `logs/069_stress__vector__t2n_6.log` |
| `stress_doc__vector` | SKIPPED | 0.0 | Voraussetzung `stress_build__vector` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) | `logs/070_stress_doc__vector.log` |
| `stress__mcp__par_1` | SKIPPED | 0.0 | Voraussetzung `stress_build__mcp` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) | `logs/128_stress__mcp__par_1.log` |
| `stress__mcp__t1_2` | SKIPPED | 0.0 | Voraussetzung `stress_build__mcp` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) | `logs/129_stress__mcp__t1_2.log` |
| `stress__mcp__t2n_3` | SKIPPED | 0.0 | Voraussetzung `stress_build__mcp` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) | `logs/130_stress__mcp__t2n_3.log` |
| `stress__mcp__par_4` | SKIPPED | 0.0 | Voraussetzung `stress_build__mcp` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) | `logs/131_stress__mcp__par_4.log` |
| `stress__mcp__t1_5` | SKIPPED | 0.0 | Voraussetzung `stress_build__mcp` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) | `logs/132_stress__mcp__t1_5.log` |
| `stress__mcp__t2n_6` | SKIPPED | 0.0 | Voraussetzung `stress_build__mcp` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) | `logs/133_stress__mcp__t2n_6.log` |
| `stress_doc__mcp` | SKIPPED | 0.0 | Voraussetzung `stress_build__mcp` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) | `logs/134_stress_doc__mcp.log` |
| `stress__cli__par_1` | SKIPPED | 0.0 | Voraussetzung `stress_build__cli` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) | `logs/136_stress__cli__par_1.log` |
| `stress__cli__t1_2` | SKIPPED | 0.0 | Voraussetzung `stress_build__cli` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) | `logs/137_stress__cli__t1_2.log` |
| `stress__cli__t2n_3` | SKIPPED | 0.0 | Voraussetzung `stress_build__cli` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) | `logs/138_stress__cli__t2n_3.log` |
| `stress_doc__cli` | SKIPPED | 0.0 | Voraussetzung `stress_build__cli` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) | `logs/139_stress_doc__cli.log` |
| `stress__contextra__par_1` | SKIPPED | 0.0 | Voraussetzung `stress_build__contextra` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) | `logs/151_stress__contextra__par_1.log` |
| `stress__contextra__t1_2` | SKIPPED | 0.0 | Voraussetzung `stress_build__contextra` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) | `logs/152_stress__contextra__t1_2.log` |
| `stress__contextra__t2n_3` | SKIPPED | 0.0 | Voraussetzung `stress_build__contextra` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) | `logs/153_stress__contextra__t2n_3.log` |
| `stress_doc__contextra` | SKIPPED | 0.0 | Voraussetzung `stress_build__contextra` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) | `logs/154_stress_doc__contextra.log` |
| `stress__bench__par_1` | SKIPPED | 0.0 | Voraussetzung `stress_build__bench` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) | `logs/161_stress__bench__par_1.log` |
| `stress__bench__t1_2` | SKIPPED | 0.0 | Voraussetzung `stress_build__bench` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) | `logs/162_stress__bench__t1_2.log` |
| `stress__bench__t2n_3` | SKIPPED | 0.0 | Voraussetzung `stress_build__bench` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) | `logs/163_stress__bench__t2n_3.log` |
| `stress_doc__bench` | SKIPPED | 0.0 | Voraussetzung `stress_build__bench` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) | `logs/164_stress_doc__bench.log` |
| `stress__e2e__par_1` | SKIPPED | 0.0 | Voraussetzung `stress_build__e2e` ist FAIL (Build des Binaries contextra fehlgeschlagen (rc=101); e2e nicht ausgefuehrt) | `logs/166_stress__e2e__par_1.log` |
| `stress__e2e__t1_2` | SKIPPED | 0.0 | Voraussetzung `stress_build__e2e` ist FAIL (Build des Binaries contextra fehlgeschlagen (rc=101); e2e nicht ausgefuehrt) | `logs/167_stress__e2e__t1_2.log` |
| `stress__e2e__t2n_3` | SKIPPED | 0.0 | Voraussetzung `stress_build__e2e` ist FAIL (Build des Binaries contextra fehlgeschlagen (rc=101); e2e nicht ausgefuehrt) | `logs/168_stress__e2e__t2n_3.log` |
| `stress_doc__e2e` | SKIPPED | 0.0 | Voraussetzung `stress_build__e2e` ist FAIL (Build des Binaries contextra fehlgeschlagen (rc=101); e2e nicht ausgefuehrt) | `logs/169_stress_doc__e2e.log` |
| `stress__storebench__par_1` | SKIPPED | 0.0 | Voraussetzung `stress_build__storebench` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) | `logs/171_stress__storebench__par_1.log` |
| `stress__storebench__t1_2` | SKIPPED | 0.0 | Voraussetzung `stress_build__storebench` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) | `logs/172_stress__storebench__t1_2.log` |
| `stress__storebench__t2n_3` | SKIPPED | 0.0 | Voraussetzung `stress_build__storebench` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) | `logs/173_stress__storebench__t2n_3.log` |
| `stress_doc__storebench` | SKIPPED | 0.0 | Voraussetzung `stress_build__storebench` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) | `logs/174_stress_doc__storebench.log` |
| `bench__bench__competitive_kv` | SKIPPED | 0.0 | Voraussetzung `build__bench__competitive_kv` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or ) | `logs/175_bench__bench__competitive_kv.log` |
| `bench__bench__engine_core_bench` | SKIPPED | 0.0 | Voraussetzung `build__bench__engine_core_bench` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or ) | `logs/176_bench__bench__engine_core_bench.log` |
| `bench__vector__acorn_vs_post_filter` | SKIPPED | 0.0 | Voraussetzung `build__vector__acorn_vs_post_filter` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or ) | `logs/193_bench__vector__acorn_vs_post_filter.log` |
| `bench__vector__distance_bench` | SKIPPED | 0.0 | Voraussetzung `build__vector__distance_bench` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or ) | `logs/194_bench__vector__distance_bench.log` |
| `bench__vector__distance_nan_impact_bench` | SKIPPED | 0.0 | Voraussetzung `build__vector__distance_nan_impact_bench` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or ) | `logs/195_bench__vector__distance_nan_impact_bench.log` |
| `bench__vector__hnsw_bench` | SKIPPED | 0.0 | Voraussetzung `build__vector__hnsw_bench` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or ) | `logs/196_bench__vector__hnsw_bench.log` |
| `bench__vector__hnsw_insert_bench` | SKIPPED | 0.0 | Voraussetzung `build__vector__hnsw_insert_bench` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or ) | `logs/197_bench__vector__hnsw_insert_bench.log` |
| `bench__vector__sq8_bench` | SKIPPED | 0.0 | Voraussetzung `build__vector__sq8_bench` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or ) | `logs/198_bench__vector__sq8_bench.log` |
| `harness_cli_probe` | SKIPPED | 0.0 | Voraussetzung `harness_build` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or ) | `logs/200_harness_cli_probe.log` |
| `harness_synthetisch` | SKIPPED | 0.0 | Voraussetzung `harness_cli_probe` ist SKIPPED (Voraussetzung `harness_build` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `For) | `logs/201_harness_synthetisch.log` |
| `harness_bm25_de_mini` | SKIPPED | 0.0 | Voraussetzung `harness_cli_probe` ist SKIPPED (Voraussetzung `harness_build` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `For) | `logs/202_harness_bm25_de_mini.log` |
| `harness_ann_synthetisch` | SKIPPED | 0.0 | Voraussetzung `harness_cli_probe` ist SKIPPED (Voraussetzung `harness_build` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `For) | `logs/203_harness_ann_synthetisch.log` |
| `harness_scale__2000` | SKIPPED | 0.0 | Voraussetzung `harness_cli_probe` ist SKIPPED (Voraussetzung `harness_build` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `For) | `logs/204_harness_scale__2000.log` |
| `harness_scale__10000` | SKIPPED | 0.0 | Voraussetzung `harness_cli_probe` ist SKIPPED (Voraussetzung `harness_build` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `For) | `logs/205_harness_scale__10000.log` |
| `harness_scale__30000` | SKIPPED | 0.0 | Voraussetzung `harness_cli_probe` ist SKIPPED (Voraussetzung `harness_build` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `For) | `logs/206_harness_scale__30000.log` |
| `harness_r1_measure` | SKIPPED | 0.0 | Voraussetzung `harness_cli_probe` ist SKIPPED (Voraussetzung `harness_build` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `For) | `logs/207_harness_r1_measure.log` |
| `harness_r1_measure_wal_rest` | SKIPPED | 0.0 | Voraussetzung `harness_cli_probe` ist SKIPPED (Voraussetzung `harness_build` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `For) | `logs/208_harness_r1_measure_wal_rest.log` |
| `harness_storebench` | SKIPPED | 0.0 | Voraussetzung `storebench_build` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or ) | `logs/210_harness_storebench.log` |
| `loom__testkit` | SKIPPED | 0.0 | LUECKE: keine Loom-Modelle (kein tests/loom_*.rs, kein `loom::model` in src); Concurrency nur per Stress/TSan | `logs/213_loom__testkit.log` |
| `e2e_acceptance` | SKIPPED | 0.0 | Voraussetzung `e2e_release_build` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or ) | `logs/265_e2e_acceptance.log` |

## Abdeckungsmatrix (schlechtester Status je Crate; `-` = kein Schritt geplant = Evidenzluecke)

| Crate | stress | loom | miri | asan | tsan | fuzz |
|---|---|---|---|---|---|---|
| arch-tests | PASS | - | - | - | - | - |
| bench | FAIL | - | - | - | - | - |
| cli | FAIL | - | - | - | - | - |
| contextra | FAIL | - | - | - | - | - |
| crypto | PASS | - | - | - | - | PASS |
| e2e | FAIL | - | - | - | - | - |
| engine | FAIL | FAIL | - | - | FAIL | - |
| infer-http | PASS | - | - | - | - | - |
| ingest | PASS | - | - | - | - | FAIL |
| mcp | FAIL | - | - | - | - | FAIL |
| ports | PASS | - | - | - | - | - |
| simd | PASS | - | PASS | PASS | - | - |
| store | FAIL | PASS | PARTIAL | FAIL | PARTIAL | PASS |
| storebench | FAIL | - | - | - | - | - |
| sys | PASS | - | PASS | PASS | - | - |
| testkit | PASS | SKIPPED | - | - | - | - |
| text | FAIL | - | - | - | - | PASS |
| types | PASS | - | - | - | - | PASS |
| vector | FAIL | FAIL | - | FAIL | FAIL | FAIL |

Crates mit `unsafe` (Anzahl) und Miri-Abdeckung: simd=441, sys=55

## Criterion: 146 Benchmarks, 4 mit CV > 10 %, 0 NICHT BELASTBAR (CV > 30 % bzw. Einzellauf)

Kennzahl ist der Median der Lauf-Mediane (robust gegen Ausreisser), dazu Min..Max und MAD. Die 30 langsamsten; vollstaendig in `bench_results.csv`, jede Wiederholung in `bench_runs.csv`.

| Crate | Benchmark | Median | min..max | MAD | CV % | Durchsatz | Hinweise |
|---|---|---:|---:|---:|---:|---:|---|
| store | lsm_commit_probe/single_writer_1put_per_commit | 2.4 s | 2.37 s..2.47 s | 24.7 ms | 2.1 | - |  |
| store | sequential_write/redb_sequential_write | 572 ms | 563 ms..578 ms | 5.93 ms | 1.3 | - |  |
| store | sequential_write/contextra_store_sequential_write | 399 ms | 391 ms..420 ms | 7.81 ms | 3.7 | - |  |
| crypto | argon2id_derive/default_64mib_t3_p1 | 310 ms | 309 ms..311 ms | 961 us | 0.4 | - |  |
| store | E_ST1_Flush_Latency/merge_paused | 64 ms | 61.9 ms..66.5 ms | 2.05 ms | 3.6 | - |  |
| store | E_ST1_Flush_Latency/with_merge_job | 62.2 ms | 60.9 ms..65.5 ms | 1.34 ms | 3.8 | - |  |
| store | mixed_workload/redb_mixed_workload | 42.6 ms | 41.7 ms..42.9 ms | 314 us | 1.5 | - |  |
| store | mixed_workload/contextra_store_mixed_workload | 39.1 ms | 38 ms..39.2 ms | 75.7 us | 1.7 | - |  |
| store | MemTable Concurrent Puts/old_first_byte_sharding | 28.5 ms | 27.7 ms..30 ms | 831 us | 4.1 | - |  |
| crypto | aes_256_gcm_siv_encrypt/16777216 | 26.1 ms | 25.9 ms..26.1 ms | 72.3 us | 0.4 | 614 MiB/s |  |
| crypto | aes_256_gcm_siv_decrypt/16777216 | 25.7 ms | 25.6 ms..25.7 ms | 14.8 us | 0.3 | 622 MiB/s |  |
| store | sstable_build/streaming_build/5000 | 19.4 ms | 18.5 ms..19.4 ms | 29.1 us | 2.7 | 24.6 MiB/s |  |
| store | lsm_open_close | 15.2 ms | 14.8 ms..16.3 ms | 476 us | 5.0 | - |  |
| store | LSM_Concurrent_Commits/commit_tps_writers/32 | 12.8 ms | 11.9 ms..13.4 ms | 587 us | 5.7 | 2.5e+03 Elem/s |  |
| store | LSM_Concurrent_Commits/commit_tps_writers/16 | 12.6 ms | 12.5 ms..12.7 ms | 29 us | 0.6 | 1.27e+03 Elem/s |  |
| store | LSM_Concurrent_Commits/commit_tps_writers/4 | 12.6 ms | 12.5 ms..13.3 ms | 64.9 us | 3.5 | 319 Elem/s |  |
| text | inverted_index_insert_commit_200_docs | 10.3 ms | 10.2 ms..10.3 ms | 28.2 us | 0.4 | - |  |
| text | segment_from_decoded_20k | 9.7 ms | 9.7 ms..9.71 ms | 2.3 us | 0.1 | - |  |
| store | LSM_Concurrent_Commits/commit_tps_writers/1 | 8.66 ms | 5.33 ms..8.72 ms | 63.5 us | 25.6 | 115 Elem/s |  |
| store | MFW5_Commit_Throughput/concurrent_commits/8 | 6.4 ms | 6.2 ms..6.41 ms | 16.8 us | 1.9 | 1.25e+03 Elem/s |  |
| store | MFW5_Commit_Throughput/concurrent_commits/32 | 6.31 ms | 6.22 ms..6.36 ms | 54.5 us | 1.2 | 5.07e+03 Elem/s |  |
| store | MFW5_VfsFile_Sync_Baseline/growing_write_at_sync_all | 5.13 ms | 5.09 ms..5.31 ms | 33.6 us | 2.2 | - |  |
| sys | durability/durable_flush_file_with_meta | 4.82 ms | 4.56 ms..4.85 ms | 35.9 us | 3.3 | - |  |
| sys | durability/durable_file_sync_data | 4.73 ms | 4.68 ms..4.97 ms | 50.8 us | 3.2 | - |  |
| sys | direct_io_m5/o_direct_rerank_30x4k | 3.68 ms | 3.67 ms..3.68 ms | 144 ns | 0.1 | - |  |
| store | MemTable Concurrent Puts/new_full_key_xxh3_sharding | 2.71 ms | 2.7 ms..2.85 ms | 10.8 us | 2.9 | - |  |
| store | MFW5_Commit_Throughput/concurrent_commits/1 | 2.51 ms | 2.5 ms..2.56 ms | 11.8 us | 1.2 | 398 Elem/s |  |
| sys | durability/durable_flush_file_no_meta | 2.23 ms | 1.99 ms..2.63 ms | 244 us | 14.1 | - |  |
| store | MFW5_VfsFile_Sync_Baseline/prezeroed_write_at_sync_data | 2.1 ms | 2.07 ms..2.12 ms | 23.3 us | 1.3 | - |  |
| crypto | aes_256_gcm_siv_decrypt/1048576 | 1.54 ms | 1.54 ms..1.54 ms | 1.48 us | 0.2 | 649 MiB/s |  |

## Stress / Belastungstests (Release, mehrere Laeufe)

| Crate | Status | Tests | Laeufe | rot | flaky | Hang/Crash | Detail |
|---|---|---|---|---|---|---|---|
| store | PASS | - | - | - | - | - | Test-Build ok [+fast-build], Features ['fault-injection', 'test-hooks'] |
| store__par_1 | FAIL | 808 | 1 | 6 | 0 | 0 | 808 Tests (par#1), 6 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build], 4 Waermepause(n): Zeitgrenzen in Tests nicht wertbar |
| store__t1_2 | FAIL | 808 | 1 | 6 | 0 | 0 | 808 Tests (t1#2), 6 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| store__t2n_3 | FAIL | 808 | 1 | 6 | 0 | 0 | 808 Tests (t2n#3), 6 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| store__par_4 | FAIL | 808 | 1 | 7 | 1 | 0 | 808 Tests (par#4), 7 rot, 1 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build], 11 Waermepause(n): Zeitgrenzen in Tests nicht wertbar |
| store__t1_5 | FAIL | 808 | 1 | 6 | 1 | 0 | 808 Tests (t1#5), 6 rot, 1 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build], 1 Waermepause(n): Zeitgrenzen in Tests nicht wertbar |
| store__t2n_6 | FAIL | 808 | 1 | 6 | 1 | 0 | 808 Tests (t2n#6), 6 rot, 1 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| store | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |
| engine | FAIL | - | - | - | - | - | Build der Tests fehlgeschlagen: error: target `v3e_red` in package `contextra-engine` requires the features: `test-utils` \| FEATURE-DEFEKT: Ziel braucht Feature |
| engine__par_1 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__engine` ist FAIL (Build der Tests fehlgeschlagen: error: target `v3e_red` in package `contextra-engine` requires the f) |
| engine__t1_2 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__engine` ist FAIL (Build der Tests fehlgeschlagen: error: target `v3e_red` in package `contextra-engine` requires the f) |
| engine__t2n_3 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__engine` ist FAIL (Build der Tests fehlgeschlagen: error: target `v3e_red` in package `contextra-engine` requires the f) |
| engine__par_4 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__engine` ist FAIL (Build der Tests fehlgeschlagen: error: target `v3e_red` in package `contextra-engine` requires the f) |
| engine__t1_5 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__engine` ist FAIL (Build der Tests fehlgeschlagen: error: target `v3e_red` in package `contextra-engine` requires the f) |
| engine__t2n_6 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__engine` ist FAIL (Build der Tests fehlgeschlagen: error: target `v3e_red` in package `contextra-engine` requires the f) |
| engine | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__engine` ist FAIL (Build der Tests fehlgeschlagen: error: target `v3e_red` in package `contextra-engine` requires the f) |
| vector | FAIL | - | - | - | - | - | Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or associated item named `Other |
| vector__par_1 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__vector` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) |
| vector__t1_2 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__vector` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) |
| vector__t2n_3 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__vector` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) |
| vector__par_4 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__vector` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) |
| vector__t1_5 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__vector` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) |
| vector__t2n_6 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__vector` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) |
| vector | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__vector` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) |
| simd | PASS | - | - | - | - | - | Test-Build ok [+fast-build] |
| simd__par_1 | PASS | 103 | 1 | 0 | 0 | 0 | 103 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| simd__t1_2 | PASS | 103 | 1 | 0 | 0 | 0 | 103 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| simd__t2n_3 | PASS | 103 | 1 | 0 | 0 | 0 | 103 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| simd__par_4 | PASS | 103 | 1 | 0 | 0 | 0 | 103 Tests (par#4), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build], 1 Waermepause(n): Zeitgrenzen in Tests nicht wertbar |
| simd__t1_5 | PASS | 103 | 1 | 0 | 0 | 0 | 103 Tests (t1#5), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| simd__t2n_6 | PASS | 103 | 1 | 0 | 0 | 0 | 103 Tests (t2n#6), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| simd | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |
| sys | PASS | - | - | - | - | - | Test-Build ok [+fast-build] |
| sys__par_1 | PASS | 68 | 1 | 0 | 0 | 0 | 68 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| sys__t1_2 | PASS | 68 | 1 | 0 | 0 | 0 | 68 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| sys__t2n_3 | PASS | 68 | 1 | 0 | 0 | 0 | 68 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| sys__par_4 | PASS | 68 | 1 | 0 | 0 | 0 | 68 Tests (par#4), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| sys__t1_5 | PASS | 68 | 1 | 0 | 0 | 0 | 68 Tests (t1#5), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| sys__t2n_6 | PASS | 68 | 1 | 0 | 0 | 0 | 68 Tests (t2n#6), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| sys | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |
| text | PASS | - | - | - | - | - | Test-Build ok [+fast-build], Features ['inspect'] |
| text__par_1 | FAIL | 288 | 1 | 1 | 0 | 0 | 288 Tests (par#1), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build], 2 Waermepause(n): Zeitgrenzen in Tests nicht wertbar |
| text__t1_2 | FAIL | 288 | 1 | 1 | 0 | 0 | 288 Tests (t1#2), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| text__t2n_3 | FAIL | 288 | 1 | 1 | 0 | 0 | 288 Tests (t2n#3), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| text__par_4 | FAIL | 288 | 1 | 1 | 0 | 0 | 288 Tests (par#4), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build], 2 Waermepause(n): Zeitgrenzen in Tests nicht wertbar |
| text__t1_5 | FAIL | 288 | 1 | 1 | 0 | 0 | 288 Tests (t1#5), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| text__t2n_6 | FAIL | 288 | 1 | 1 | 0 | 0 | 288 Tests (t2n#6), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| text | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |
| types | PASS | - | - | - | - | - | Test-Build ok [+fast-build] |
| types__par_1 | PASS | 236 | 1 | 0 | 0 | 0 | 236 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| types__t1_2 | PASS | 236 | 1 | 0 | 0 | 0 | 236 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| types__t2n_3 | PASS | 236 | 1 | 0 | 0 | 0 | 236 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| types__par_4 | PASS | 236 | 1 | 0 | 0 | 0 | 236 Tests (par#4), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| types__t1_5 | PASS | 236 | 1 | 0 | 0 | 0 | 236 Tests (t1#5), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| types__t2n_6 | PASS | 236 | 1 | 0 | 0 | 0 | 236 Tests (t2n#6), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| types | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |
| ports | PASS | - | - | - | - | - | Test-Build ok [+fast-build] |
| ports__par_1 | PASS | 58 | 1 | 0 | 0 | 0 | 58 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| ports__t1_2 | PASS | 58 | 1 | 0 | 0 | 0 | 58 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| ports__t2n_3 | PASS | 58 | 1 | 0 | 0 | 0 | 58 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| ports__par_4 | PASS | 58 | 1 | 0 | 0 | 0 | 58 Tests (par#4), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| ports__t1_5 | PASS | 58 | 1 | 0 | 0 | 0 | 58 Tests (t1#5), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| ports__t2n_6 | PASS | 58 | 1 | 0 | 0 | 0 | 58 Tests (t2n#6), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| ports | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |
| crypto | PASS | - | - | - | - | - | Test-Build ok [+fast-build] |
| crypto__par_1 | PASS | 88 | 1 | 0 | 0 | 0 | 88 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build], 1 Waermepause(n): Zeitgrenzen in Tests nicht wertbar |
| crypto__t1_2 | PASS | 88 | 1 | 0 | 0 | 0 | 88 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| crypto__t2n_3 | PASS | 88 | 1 | 0 | 0 | 0 | 88 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| crypto__par_4 | PASS | 88 | 1 | 0 | 0 | 0 | 88 Tests (par#4), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build], 1 Waermepause(n): Zeitgrenzen in Tests nicht wertbar |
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
| mcp | FAIL | - | - | - | - | - | Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or associated item named `Other |
| mcp__par_1 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__mcp` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) |
| mcp__t1_2 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__mcp` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) |
| mcp__t2n_3 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__mcp` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) |
| mcp__par_4 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__mcp` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) |
| mcp__t1_5 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__mcp` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) |
| mcp__t2n_6 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__mcp` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) |
| mcp | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__mcp` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) |
| cli | FAIL | - | - | - | - | - | Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or associated item named `Other |
| cli__par_1 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__cli` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) |
| cli__t1_2 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__cli` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) |
| cli__t2n_3 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__cli` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) |
| cli | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__cli` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) |
| testkit | PASS | - | - | - | - | - | Test-Build ok [+fast-build] |
| testkit__par_1 | PASS | 123 | 1 | 0 | 0 | 0 | 123 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| testkit__t1_2 | PASS | 123 | 1 | 0 | 0 | 0 | 123 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| testkit__t2n_3 | PASS | 123 | 1 | 0 | 0 | 0 | 123 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| testkit | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |
| infer-http | PASS | - | - | - | - | - | Test-Build ok [+fast-build] |
| infer-http__par_1 | PASS | 96 | 1 | 0 | 0 | 0 | 96 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| infer-http__t1_2 | PASS | 96 | 1 | 0 | 0 | 0 | 96 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| infer-http__t2n_3 | PASS | 96 | 1 | 0 | 0 | 0 | 96 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| infer-http | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |
| contextra | FAIL | - | - | - | - | - | Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or associated item named `Other |
| contextra__par_1 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__contextra` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) |
| contextra__t1_2 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__contextra` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) |
| contextra__t2n_3 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__contextra` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) |
| contextra | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__contextra` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) |
| arch-tests | PASS | - | - | - | - | - | Test-Build ok [+fast-build] |
| arch-tests__par_1 | PASS | 57 | 1 | 0 | 0 | 0 | 57 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| arch-tests__t1_2 | PASS | 57 | 1 | 0 | 0 | 0 | 57 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| arch-tests__t2n_3 | PASS | 57 | 1 | 0 | 0 | 0 | 57 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| arch-tests | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |
| bench | FAIL | - | - | - | - | - | Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or associated item named `Other |
| bench__par_1 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__bench` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) |
| bench__t1_2 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__bench` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) |
| bench__t2n_3 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__bench` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) |
| bench | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__bench` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) |
| e2e | FAIL | - | - | - | - | - | Build des Binaries contextra fehlgeschlagen (rc=101); e2e nicht ausgefuehrt |
| e2e__par_1 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__e2e` ist FAIL (Build des Binaries contextra fehlgeschlagen (rc=101); e2e nicht ausgefuehrt) |
| e2e__t1_2 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__e2e` ist FAIL (Build des Binaries contextra fehlgeschlagen (rc=101); e2e nicht ausgefuehrt) |
| e2e__t2n_3 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__e2e` ist FAIL (Build des Binaries contextra fehlgeschlagen (rc=101); e2e nicht ausgefuehrt) |
| e2e | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__e2e` ist FAIL (Build des Binaries contextra fehlgeschlagen (rc=101); e2e nicht ausgefuehrt) |
| storebench | FAIL | - | - | - | - | - | Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or associated item named `Other |
| storebench__par_1 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__storebench` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) |
| storebench__t1_2 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__storebench` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) |
| storebench__t2n_3 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__storebench` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) |
| storebench | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__storebench` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError) |

### Rote, flaky und haengende Tests

| Crate | Test | Art | Ergebnisse | Meldung |
|---|---|---|---|---|
| store | crash_recovery::crash_open_10k_frames_unter_500ms | rot | par#1:FAILED;par#4:FAILED;t1#2:FAILED;t1#5:FAILED;t2n#3:FAILED;t2n#6:FAILED | par#1: crates/contextra-store/tests/core/crash_recovery.rs:341:9: Crash-Open 10k dauerte 1.099039447s (> 500 ms) \| stack backtrace: |
| store | erasure_crash_phases::crash_after_purge_before_seal_resumes_erase | rot | par#1:FAILED;par#4:FAILED;t1#2:FAILED;t1#5:FAILED;t2n#3:FAILED;t2n#6:FAILED | par#1: crates/contextra-store/tests/core/erasure_crash_phases.rs:447:55: seal: Busy { active: 2 } \| stack backtrace: |
| store | open_preflight_race::veraltete_vorpruefung_ueberspringt_keine_open_inventur | rot | par#1:FAILED;par#4:FAILED;t1#2:FAILED;t1#5:FAILED;t2n#3:FAILED;t2n#6:FAILED | par#1: crates/contextra-store/tests/core/open_preflight_race.rs:277:5: Open-Inventur übersprungen (veraltetes Fresh): entfernt=0, Datei noch da=false \| stack ba |
| store | wps_erase_segments::seg_crash_between_rewrite_and_manifest_resumes | rot | par#1:FAILED;par#4:FAILED;t1#2:FAILED;t1#5:FAILED;t2n#3:FAILED;t2n#6:FAILED | par#1: crates/contextra-store/tests/core/wps_erase_segments.rs:578:50: called `Result::unwrap()` on an `Err` value: Busy { active: 2 } \| stack backtrace: |
| store | wps_segment_lifecycle::t_seg_3_corrupt_segment_is_typed_error | rot | par#1:FAILED;par#4:FAILED;t1#2:FAILED;t1#5:FAILED;t2n#3:FAILED;t2n#6:FAILED | par#1: crates/contextra-store/tests/core/wps_segment_lifecycle.rs:602:5: T-SEG-3: erwartet SegmentCorrupt, erhalten None \| stack backtrace: |
| store | redb_operation_sequence::differential_redb_under_memory_pressure_large_values | flaky | par#1:ok;par#4:FAILED;t1#2:ok;t1#5:ok;t2n#3:ok;t2n#6:ok | par#4: crates/contextra-store/tests/differential/redb_operation_sequence.rs:869:1: Test failed: Datenverzeichnis bereits in Benutzung: <HOME>/Projekte/con |
| store | t_replay_rss_1_streaming_replay_bounded | rot | par#1:FAILED;par#4:FAILED;t1#2:FAILED;t1#5:FAILED;t2n#3:FAILED;t2n#6:FAILED | par#1: crates/contextra-store/tests/proc_resource_leaks.rs:248:5: Replay-RSS-Delta 91 MiB ≥ 64 MiB bei 256 MiB WAL \| stack backtrace: |
| text | proptest_bm25_invariants::prop_3_bm25_score_monotone_decreasing_in_doc_len | rot | par#1:FAILED;par#4:FAILED;t1#2:FAILED;t1#5:FAILED;t2n#3:FAILED;t2n#6:FAILED | par#1: crates/contextra-text/tests/proptest_bm25_invariants.rs:210:1: Test failed: Expected score(doc_len1=13783) > score(doc_len2=13784), got score1=0.7189131, |

## Ressourcenverbrauch (Top 12 nach CPU-Zeit)

| Schritt | Wand s | CPU user s | CPU sys s | Spitzen-RSS MiB |
|---|---:|---:|---:|---:|
| `san__asan__store` | 1425.7 | 1749.4 | 210.5 | 2519.2 |
| `fuzz__ingest__fuzz_detect` | 527.4 | 691.6 | 24.2 | 2345.3 |
| `stress_build__store` | 431.6 | 689.0 | 17.9 | 1870.3 |
| `bench__simd__simd_bench` | 420.9 | 426.5 | 7.2 | 40.1 |
| `power_loss__p6_full_aead` | 500.8 | 335.1 | 87.9 | 132.2 |
| `loom__store` | 377.4 | 347.3 | 28.7 | 581.1 |
| `gate_release_ohne_fault` | 280.8 | 329.8 | 31.0 | 820.4 |
| `stress__store__par_1` | 442.9 | 209.3 | 115.3 | 1029.2 |
| `stress__store__par_4` | 491.5 | 201.8 | 121.3 | 1004.9 |
| `stress__store__t2n_3` | 426.6 | 194.6 | 110.7 | 1005.3 |
| `stress__store__t2n_6` | 423.2 | 192.4 | 109.4 | 1005.5 |
| `power_loss__p6_full_single_op` | 243.2 | 240.2 | 13.7 | 1222.4 |

## Evidenz-Vollstaendigkeit

| Gruppe | geplant | PASS/INFO | rot (FAIL/TIMEOUT/PARTIAL/UNGUELTIG/ABGEBROCHEN) | Luecke (SKIPPED) |
|---|---|---|---|---|
| setup | 5 | 5 | 0 | 0 |
| build | 24 | 16 | 8 | 0 |
| check | 18 | 14 | 4 | 0 |
| stress | 128 | 67 | 20 | 41 |
| bench | 24 | 16 | 0 | 8 |
| harness | 12 | 0 | 2 | 10 |
| deep | 55 | 38 | 15 | 2 |

## Nicht gemessen (aus diesem Lauf nicht ableitbar)

- Hybrid-Retrieval gegen bestes Einzelsignal (P1): kein Korpus mit echten Embeddings
- Hybrid-Recall gegen echte Embeddings (scale-100k nutzt synthetische Zufallsvektoren: Recall@10 der Vektorsuche, Hybrid-Latenz, Reopen)
- Reranking (keine ONNX-Inferenz)

## Alle Schritte

| Gruppe | Schritt | Status | Sek | CPU s | RSS MiB | Detail |
|---|---|---|---|---|---|---|
| setup | `system_deps` | PASS | 0.0 | 0.0 | 0.0 | cc, git, curl, make vorhanden |
| setup | `rust_toolchain` | PASS | 0.1 | 0.0 | 0.0 | cargo 1.89.0 (c24e10642 2025-06-23) \| Pin 1.89.0 |
| setup | `workspace_metadata` | PASS | 0.2 | 0.0 | 0.0 | 19 Workspace-Crates, 19 ausgewaehlt, target=<REPO>/target |
| setup | `cargo_fetch` | PASS | 0.9 | 0.0 | 0.0 | Abhaengigkeiten offline im Cache vorhanden |
| setup | `messumgebung` | INFO | 2.0 | 0.0 | 0.0 | RLIMIT_MEMLOCK hard=8192 KiB: mlock(FailClosed) in sys_bench/Compliance-Profil scheitert wahrscheinlich (limits.conf / `ulimit -Hl unlimited |
| build | `build__bench__competitive_kv` | FAIL | 52.0 | 67.1 | 1026.7 | error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or associated item named `Other` found for  |
| build | `build__bench__engine_core_bench` | FAIL | 19.3 | 20.6 | 445.5 | error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or associated item named `Other` found for  |
| build | `build__crypto__crypto_benchmarks` | PASS | 51.1 | 76.8 | 589.8 |  |
| build | `build__infer-http__ollama_bench` | PASS | 56.6 | 77.4 | 606.2 |  |
| build | `build__ingest__bm_ingest` | PASS | 58.7 | 65.6 | 499.2 |  |
| build | `build__simd__simd_bench` | PASS | 39.9 | 50.6 | 371.8 |  |
| build | `build__store__block_cache_bench` | PASS | 96.2 | 121.6 | 1426.7 |  |
| build | `build__store__lsm_commit_probe_bench` | PASS | 84.1 | 107.9 | 580.4 |  |
| build | `build__store__lsm_concurrency_bench` | PASS | 82.7 | 107.3 | 577.3 |  |
| build | `build__store__memtable_bench` | PASS | 39.8 | 50.0 | 437.0 |  |
| build | `build__store__redb_comparative_bench` | PASS | 101.2 | 126.1 | 639.1 |  |
| build | `build__store__sstable_bench` | PASS | 93.7 | 115.8 | 633.1 |  |
| build | `build__store__txn_bench` | PASS | 36.0 | 52.7 | 419.9 |  |
| build | `build__store__wal_bench` | PASS | 84.8 | 112.5 | 622.5 |  |
| build | `build__sys__sys_bench` | PASS | 52.7 | 68.7 | 440.6 |  |
| build | `build__testkit__testkit_bench` | PASS | 37.9 | 46.8 | 377.3 |  |
| build | `build__text__text_bench` | PASS | 64.8 | 83.9 | 510.8 |  |
| build | `build__types__types_bench` | PASS | 37.4 | 52.9 | 381.3 |  |
| build | `build__vector__acorn_vs_post_filter` | FAIL | 4.4 | 5.9 | 523.7 | error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or associated item named `Other` found for  |
| build | `build__vector__distance_bench` | FAIL | 2.1 | 1.9 | 260.8 | error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or associated item named `Other` found for  |
| build | `build__vector__distance_nan_impact_bench` | FAIL | 2.1 | 1.9 | 261.8 | error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or associated item named `Other` found for  |
| build | `build__vector__hnsw_bench` | FAIL | 2.1 | 2.0 | 260.8 | error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or associated item named `Other` found for  |
| build | `build__vector__hnsw_insert_bench` | FAIL | 2.1 | 1.9 | 260.7 | error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or associated item named `Other` found for  |
| build | `build__vector__sq8_bench` | FAIL | 2.1 | 1.9 | 260.7 | error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or associated item named `Other` found for  |
| check | `unsafe_inventar` | PASS | 2.3 | 0.0 | 0.0 | 496 unsafe in 2 Crates (nur Inseln; Miri/ASan-Status siehe Abdeckungsmatrix): simd=441, sys=55 |
| check | `panic_flaeche` | PASS | 0.8 | 0.0 | 0.0 | 29 unwrap/expect/panic!/todo im Produktionscode (Slice-Indexierung: siehe clippy): infer-http=29 |
| check | `fmt` | FAIL | 5.1 | 4.8 | 82.0 | rc=1 |
| check | `clippy` | FAIL | 216.4 | 232.4 | 893.4 | 10/19 Crates gruen; rot: contextra(57), bench(57), cli(57), engine(57), mcp(57), ports(3), types(17), vector(58), storebench(57) |
| check | `check_tooling` | PASS | 0.2 | 0.0 | 0.0 | cargo-deny, cargo-audit vorhanden |
| check | `deny` | PASS | 1.9 | 2.8 | 144.6 |  |
| check | `audit` | PASS | 2.2 | 1.4 | 100.9 |  |
| check | `zero_panic_clippy` | FAIL | 120.5 | 127.9 | 732.0 | 12 Crates gruen; rot: contextra(error[E0599]: no variant named `Corrupt` found for enum `error::FormatError` \| error[E0599]: no variant or a |
| check | `arch_gate` | PASS | 5.5 | 10.6 | 342.3 |  |
| check | `gate_erasure_gates` | PASS | 1.8 | 1.7 | 36.8 |  |
| check | `gate_no_global_faults` | PASS | 1.4 | 1.2 | 36.9 |  |
| check | `gate_bench_inventory` | PASS | 0.2 | 0.1 | 36.9 |  |
| check | `gate_docs_consistency` | FAIL | 4.0 | 3.8 | 36.9 | rc=1 |
| check | `gate_workspace_map` | PASS | 0.4 | 0.3 | 36.9 |  |
| check | `gate_git_hygiene` | PASS | 0.3 | 0.3 | 36.9 |  |
| check | `gate_release_ohne_fault` | PASS | 280.8 | 360.8 | 820.4 |  |
| check | `store_fault_injection` | PASS | 40.7 | 62.2 | 868.1 |  |
| check | `fsync_syscall_check` | PASS | 38.4 | 0.0 | 0.0 | 11244 Sync-Syscalls, fsync/fdatasync-Median 2035.0 us (Wanduhrzeit, inklusive strace-Overhead) |
| stress | `stress_build__store` | PASS | 431.6 | 706.9 | 1870.3 | Test-Build ok [+fast-build], Features ['fault-injection', 'test-hooks'] |
| stress | `stress__store__par_1` | FAIL | 442.9 | 324.6 | 1029.2 | 808 Tests (par#1), 6 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build], 4 Waermepause(n): Zeitgrenzen in Tests nicht wertbar |
| stress | `stress__store__t1_2` | FAIL | 675.2 | 243.5 | 1005.1 | 808 Tests (t1#2), 6 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__store__t2n_3` | FAIL | 426.6 | 305.3 | 1005.3 | 808 Tests (t2n#3), 6 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__store__par_4` | FAIL | 491.5 | 323.1 | 1004.9 | 808 Tests (par#4), 7 rot, 1 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build], 11 Waermepause(n): Zeitgrenzen in Tests nicht wertbar |
| stress | `stress__store__t1_5` | FAIL | 818.3 | 247.6 | 1005.1 | 808 Tests (t1#5), 6 rot, 1 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build], 1 Waermepause(n): Zeitgrenzen in Tests nicht wertbar |
| stress | `stress__store__t2n_6` | FAIL | 423.2 | 301.8 | 1005.5 | 808 Tests (t2n#6), 6 rot, 1 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__store` | PASS | 1.4 | 1.2 | 249.4 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__engine` | FAIL | 29.7 | 29.1 | 384.8 | Build der Tests fehlgeschlagen: error: target `v3e_red` in package `contextra-engine` requires the features: `test-utils` \| FEATURE-DEFEKT:  |
| stress | `stress__engine__par_1` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__engine` ist FAIL (Build der Tests fehlgeschlagen: error: target `v3e_red` in package `contextra-engine` require |
| stress | `stress__engine__t1_2` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__engine` ist FAIL (Build der Tests fehlgeschlagen: error: target `v3e_red` in package `contextra-engine` require |
| stress | `stress__engine__t2n_3` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__engine` ist FAIL (Build der Tests fehlgeschlagen: error: target `v3e_red` in package `contextra-engine` require |
| stress | `stress__engine__par_4` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__engine` ist FAIL (Build der Tests fehlgeschlagen: error: target `v3e_red` in package `contextra-engine` require |
| stress | `stress__engine__t1_5` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__engine` ist FAIL (Build der Tests fehlgeschlagen: error: target `v3e_red` in package `contextra-engine` require |
| stress | `stress__engine__t2n_6` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__engine` ist FAIL (Build der Tests fehlgeschlagen: error: target `v3e_red` in package `contextra-engine` require |
| stress | `stress_doc__engine` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__engine` ist FAIL (Build der Tests fehlgeschlagen: error: target `v3e_red` in package `contextra-engine` require |
| stress | `stress_build__vector` | FAIL | 8.9 | 12.7 | 545.6 | Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or associat |
| stress | `stress__vector__par_1` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__vector` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `Form |
| stress | `stress__vector__t1_2` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__vector` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `Form |
| stress | `stress__vector__t2n_3` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__vector` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `Form |
| stress | `stress__vector__par_4` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__vector` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `Form |
| stress | `stress__vector__t1_5` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__vector` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `Form |
| stress | `stress__vector__t2n_6` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__vector` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `Form |
| stress | `stress_doc__vector` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__vector` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `Form |
| stress | `stress_build__simd` | PASS | 25.9 | 25.5 | 255.1 | Test-Build ok [+fast-build] |
| stress | `stress__simd__par_1` | PASS | 1.5 | 3.1 | 90.0 | 103 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__simd__t1_2` | PASS | 2.6 | 2.7 | 89.6 | 103 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__simd__t2n_3` | PASS | 1.5 | 2.8 | 89.9 | 103 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__simd__par_4` | PASS | 8.8 | 3.1 | 89.6 | 103 Tests (par#4), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build], 1 Waermepause(n): Zeitgrenzen in Tests nicht wertbar |
| stress | `stress__simd__t1_5` | PASS | 2.6 | 2.7 | 89.5 | 103 Tests (t1#5), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__simd__t2n_6` | PASS | 1.5 | 2.8 | 89.7 | 103 Tests (t2n#6), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__simd` | PASS | 0.5 | 0.4 | 88.3 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__sys` | PASS | 34.1 | 33.8 | 434.8 | Test-Build ok [+fast-build] |
| stress | `stress__sys__par_1` | PASS | 1.6 | 1.8 | 89.9 | 68 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__sys__t1_2` | PASS | 2.2 | 1.7 | 89.8 | 68 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__sys__t2n_3` | PASS | 1.5 | 1.7 | 89.5 | 68 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__sys__par_4` | PASS | 1.5 | 1.9 | 89.9 | 68 Tests (par#4), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__sys__t1_5` | PASS | 2.2 | 1.7 | 89.5 | 68 Tests (t1#5), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__sys__t2n_6` | PASS | 1.5 | 1.7 | 89.7 | 68 Tests (t2n#6), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__sys` | PASS | 0.6 | 0.5 | 93.4 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__text` | PASS | 121.7 | 120.8 | 599.6 | Test-Build ok [+fast-build], Features ['inspect'] |
| stress | `stress__text__par_1` | FAIL | 18.3 | 18.2 | 329.3 | 288 Tests (par#1), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build], 2 Waermepause(n): Zeitgrenzen in Tests nicht wertbar |
| stress | `stress__text__t1_2` | FAIL | 12.7 | 12.9 | 329.1 | 288 Tests (t1#2), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__text__t2n_3` | FAIL | 4.8 | 14.6 | 329.1 | 288 Tests (t2n#3), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__text__par_4` | FAIL | 19.4 | 18.2 | 329.2 | 288 Tests (par#4), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build], 2 Waermepause(n): Zeitgrenzen in Tests nicht wertbar |
| stress | `stress__text__t1_5` | FAIL | 12.8 | 12.9 | 329.4 | 288 Tests (t1#5), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__text__t2n_6` | FAIL | 5.1 | 15.7 | 329.2 | 288 Tests (t2n#6), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__text` | PASS | 1.1 | 0.9 | 128.9 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__types` | PASS | 40.8 | 40.4 | 429.2 | Test-Build ok [+fast-build] |
| stress | `stress__types__par_1` | PASS | 1.5 | 4.2 | 89.9 | 236 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__types__t1_2` | PASS | 3.5 | 3.4 | 89.8 | 236 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__types__t2n_3` | PASS | 1.7 | 3.6 | 89.6 | 236 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__types__par_4` | PASS | 1.5 | 4.3 | 89.7 | 236 Tests (par#4), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__types__t1_5` | PASS | 3.5 | 3.4 | 89.8 | 236 Tests (t1#5), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__types__t2n_6` | PASS | 1.7 | 3.6 | 89.7 | 236 Tests (t2n#6), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__types` | PASS | 1.3 | 1.1 | 138.5 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__ports` | PASS | 26.4 | 25.9 | 342.4 | Test-Build ok [+fast-build] |
| stress | `stress__ports__par_1` | PASS | 1.2 | 1.7 | 89.9 | 58 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__ports__t1_2` | PASS | 1.6 | 1.6 | 89.5 | 58 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__ports__t2n_3` | PASS | 1.2 | 1.6 | 89.9 | 58 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__ports__par_4` | PASS | 1.2 | 1.7 | 89.9 | 58 Tests (par#4), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__ports__t1_5` | PASS | 1.6 | 1.6 | 89.7 | 58 Tests (t1#5), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__ports__t2n_6` | PASS | 1.2 | 1.6 | 89.6 | 58 Tests (t2n#6), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__ports` | PASS | 1.0 | 1.3 | 128.8 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__crypto` | PASS | 37.9 | 37.6 | 443.3 | Test-Build ok [+fast-build] |
| stress | `stress__crypto__par_1` | PASS | 7.9 | 7.5 | 302.6 | 88 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build], 1 Waermepause(n): Zeitgrenzen in Tests nicht wertbar |
| stress | `stress__crypto__t1_2` | PASS | 6.3 | 6.2 | 303.2 | 88 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__crypto__t2n_3` | PASS | 2.7 | 6.7 | 303.1 | 88 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__crypto__par_4` | PASS | 9.0 | 7.4 | 303.0 | 88 Tests (par#4), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build], 1 Waermepause(n): Zeitgrenzen in Tests nicht wertbar |
| stress | `stress__crypto__t1_5` | PASS | 6.2 | 6.1 | 303.2 | 88 Tests (t1#5), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__crypto__t2n_6` | PASS | 2.7 | 6.7 | 303.0 | 88 Tests (t2n#6), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__crypto` | PASS | 0.7 | 0.5 | 141.6 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__ingest` | PASS | 49.9 | 49.5 | 347.8 | Test-Build ok [+fast-build] |
| stress | `stress__ingest__par_1` | PASS | 2.4 | 4.5 | 89.3 | 95 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__ingest__t1_2` | PASS | 4.0 | 4.2 | 89.8 | 95 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__ingest__t2n_3` | PASS | 2.4 | 4.2 | 89.5 | 95 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__ingest__par_4` | PASS | 2.4 | 4.5 | 89.5 | 95 Tests (par#4), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__ingest__t1_5` | PASS | 3.9 | 4.1 | 89.8 | 95 Tests (t1#5), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__ingest__t2n_6` | PASS | 2.4 | 4.2 | 89.6 | 95 Tests (t2n#6), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__ingest` | PASS | 0.8 | 0.7 | 121.5 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__mcp` | FAIL | 56.6 | 95.4 | 1081.5 | Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or associat |
| stress | `stress__mcp__par_1` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__mcp` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatE |
| stress | `stress__mcp__t1_2` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__mcp` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatE |
| stress | `stress__mcp__t2n_3` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__mcp` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatE |
| stress | `stress__mcp__par_4` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__mcp` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatE |
| stress | `stress__mcp__t1_5` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__mcp` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatE |
| stress | `stress__mcp__t2n_6` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__mcp` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatE |
| stress | `stress_doc__mcp` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__mcp` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatE |
| stress | `stress_build__cli` | FAIL | 43.9 | 66.5 | 889.0 | Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or associat |
| stress | `stress__cli__par_1` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__cli` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatE |
| stress | `stress__cli__t1_2` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__cli` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatE |
| stress | `stress__cli__t2n_3` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__cli` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatE |
| stress | `stress_doc__cli` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__cli` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatE |
| stress | `stress_build__testkit` | PASS | 21.2 | 39.2 | 563.5 | Test-Build ok [+fast-build] |
| stress | `stress__testkit__par_1` | PASS | 1.5 | 3.2 | 90.0 | 123 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__testkit__t1_2` | PASS | 2.6 | 2.6 | 90.0 | 123 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__testkit__t2n_3` | PASS | 1.6 | 2.8 | 89.7 | 123 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__testkit` | PASS | 0.6 | 0.5 | 112.9 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__infer-http` | PASS | 48.6 | 78.0 | 786.6 | Test-Build ok [+fast-build] |
| stress | `stress__infer-http__par_1` | PASS | 2.1 | 2.5 | 89.8 | 96 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__infer-http__t1_2` | PASS | 5.2 | 2.3 | 89.8 | 96 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__infer-http__t2n_3` | PASS | 2.5 | 2.3 | 89.4 | 96 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__infer-http` | PASS | 0.7 | 0.6 | 128.1 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__contextra` | FAIL | 2.7 | 4.2 | 453.6 | Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or associat |
| stress | `stress__contextra__par_1` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__contextra` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `F |
| stress | `stress__contextra__t1_2` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__contextra` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `F |
| stress | `stress__contextra__t2n_3` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__contextra` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `F |
| stress | `stress_doc__contextra` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__contextra` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `F |
| stress | `stress_build__arch-tests` | PASS | 14.4 | 14.2 | 232.2 | Test-Build ok [+fast-build] |
| stress | `stress__arch-tests__par_1` | PASS | 1.6 | 2.7 | 89.6 | 57 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__arch-tests__t1_2` | PASS | 2.5 | 2.5 | 89.6 | 57 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__arch-tests__t2n_3` | PASS | 1.7 | 2.5 | 89.8 | 57 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__arch-tests` | PASS | 0.4 | 0.3 | 80.5 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__bench` | FAIL | 47.9 | 83.6 | 987.5 | Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or associat |
| stress | `stress__bench__par_1` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__bench` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `Forma |
| stress | `stress__bench__t1_2` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__bench` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `Forma |
| stress | `stress__bench__t2n_3` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__bench` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `Forma |
| stress | `stress_doc__bench` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__bench` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `Forma |
| stress | `stress_build__e2e` | FAIL | 2.7 | 4.2 | 455.4 | Build des Binaries contextra fehlgeschlagen (rc=101); e2e nicht ausgefuehrt |
| stress | `stress__e2e__par_1` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__e2e` ist FAIL (Build des Binaries contextra fehlgeschlagen (rc=101); e2e nicht ausgefuehrt) |
| stress | `stress__e2e__t1_2` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__e2e` ist FAIL (Build des Binaries contextra fehlgeschlagen (rc=101); e2e nicht ausgefuehrt) |
| stress | `stress__e2e__t2n_3` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__e2e` ist FAIL (Build des Binaries contextra fehlgeschlagen (rc=101); e2e nicht ausgefuehrt) |
| stress | `stress_doc__e2e` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__e2e` ist FAIL (Build des Binaries contextra fehlgeschlagen (rc=101); e2e nicht ausgefuehrt) |
| stress | `stress_build__storebench` | FAIL | 2.2 | 2.0 | 271.9 | Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or associat |
| stress | `stress__storebench__par_1` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__storebench` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum ` |
| stress | `stress__storebench__t1_2` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__storebench` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum ` |
| stress | `stress__storebench__t2n_3` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__storebench` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum ` |
| stress | `stress_doc__storebench` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__storebench` ist FAIL (Build der Tests fehlgeschlagen: error[E0599]: no variant named `Corrupt` found for enum ` |
| bench | `bench__bench__competitive_kv` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `build__bench__competitive_kv` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: |
| bench | `bench__bench__engine_core_bench` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `build__bench__engine_core_bench` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E059 |
| bench | `bench__crypto__crypto_benchmarks` | PASS | 91.7 | 94.0 | 68.4 | 11 Benchmarks x 3 Lauf/Laeufe (11 Einheiten, benchmark) |
| bench | `bench__infer-http__ollama_bench` | PASS | 14.7 | 14.6 | 40.1 | 2 Benchmarks x 3 Lauf/Laeufe (2 Einheiten, benchmark) |
| bench | `bench__ingest__bm_ingest` | PASS | 8.5 | 8.4 | 40.1 | 1 Benchmarks x 3 Lauf/Laeufe (1 Einheiten, benchmark) |
| bench | `bench__simd__simd_bench` | PASS | 420.9 | 433.7 | 40.1 | 56 Benchmarks x 3 Lauf/Laeufe (56 Einheiten, benchmark) |
| bench | `bench__store__block_cache_bench` | PASS | 22.7 | 71.2 | 40.1 | 3 Benchmarks x 3 Lauf/Laeufe (3 Einheiten, benchmark) |
| bench | `bench__store__lsm_commit_probe_bench` | PASS | 84.8 | 7.0 | 40.1 | 1 Benchmarks x 3 Lauf/Laeufe (1 Einheiten, benchmark) |
| bench | `bench__store__lsm_concurrency_bench` | PASS | 24.1 | 3.8 | 40.1 | 5 Benchmarks x 3 Lauf/Laeufe (5 Einheiten, benchmark) |
| bench | `bench__store__memtable_bench` | PASS | 17.0 | 60.7 | 40.1 | 2 Benchmarks x 3 Lauf/Laeufe (2 Einheiten, benchmark) |
| bench | `bench__store__redb_comparative_bench` | PASS | 265.7 | 75.1 | 43.8 | 9 Benchmarks x 3 Lauf/Laeufe (9 Einheiten, benchmark) |
| bench | `bench__store__sstable_bench` | PASS | 92.2 | 56.6 | 40.1 | 8 Benchmarks x 3 Lauf/Laeufe (8 Einheiten, benchmark) |
| bench | `bench__store__txn_bench` | PASS | 61.8 | 63.7 | 52.3 | 7 Benchmarks x 3 Lauf/Laeufe (7 Einheiten, benchmark) |
| bench | `bench__store__wal_bench` | PASS | 120.9 | 34.6 | 40.2 | 10 Benchmarks x 3 Lauf/Laeufe (10 Einheiten, benchmark) |
| bench | `bench__sys__sys_bench` | PASS | 110.3 | 41.3 | 40.1 | 10 Benchmarks x 3 Lauf/Laeufe (10 Einheiten, benchmark) |
| bench | `bench__testkit__testkit_bench` | PASS | 15.7 | 16.0 | 40.1 | 2 Benchmarks x 3 Lauf/Laeufe (2 Einheiten, benchmark) |
| bench | `bench__text__text_bench` | PASS | 183.0 | 182.9 | 40.1 | 11 Benchmarks x 3 Lauf/Laeufe (11 Einheiten, benchmark) |
| bench | `bench__types__types_bench` | PASS | 53.3 | 55.4 | 78.2 | 8 Benchmarks x 3 Lauf/Laeufe (8 Einheiten, benchmark) |
| bench | `bench__vector__acorn_vs_post_filter` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `build__vector__acorn_vs_post_filter` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[ |
| bench | `bench__vector__distance_bench` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `build__vector__distance_bench` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599] |
| bench | `bench__vector__distance_nan_impact_bench` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `build__vector__distance_nan_impact_bench` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| e |
| bench | `bench__vector__hnsw_bench` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `build__vector__hnsw_bench` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no |
| bench | `bench__vector__hnsw_insert_bench` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `build__vector__hnsw_insert_bench` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E05 |
| bench | `bench__vector__sq8_bench` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `build__vector__sq8_bench` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no  |
| harness | `harness_build` | FAIL | 22.0 | 21.7 | 442.6 | error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or associated item named `Other` found for  |
| harness | `harness_cli_probe` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `harness_build` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or  |
| harness | `harness_synthetisch` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `harness_cli_probe` ist SKIPPED (Voraussetzung `harness_build` ist FAIL (error[E0599]: no variant named `Corrupt` found for en |
| harness | `harness_bm25_de_mini` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `harness_cli_probe` ist SKIPPED (Voraussetzung `harness_build` ist FAIL (error[E0599]: no variant named `Corrupt` found for en |
| harness | `harness_ann_synthetisch` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `harness_cli_probe` ist SKIPPED (Voraussetzung `harness_build` ist FAIL (error[E0599]: no variant named `Corrupt` found for en |
| harness | `harness_scale__2000` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `harness_cli_probe` ist SKIPPED (Voraussetzung `harness_build` ist FAIL (error[E0599]: no variant named `Corrupt` found for en |
| harness | `harness_scale__10000` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `harness_cli_probe` ist SKIPPED (Voraussetzung `harness_build` ist FAIL (error[E0599]: no variant named `Corrupt` found for en |
| harness | `harness_scale__30000` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `harness_cli_probe` ist SKIPPED (Voraussetzung `harness_build` ist FAIL (error[E0599]: no variant named `Corrupt` found for en |
| harness | `harness_r1_measure` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `harness_cli_probe` ist SKIPPED (Voraussetzung `harness_build` ist FAIL (error[E0599]: no variant named `Corrupt` found for en |
| harness | `harness_r1_measure_wal_rest` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `harness_cli_probe` ist SKIPPED (Voraussetzung `harness_build` ist FAIL (error[E0599]: no variant named `Corrupt` found for en |
| harness | `storebench_build` | FAIL | 55.1 | 83.9 | 1368.6 | error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or associated item named `Other` found for  |
| harness | `harness_storebench` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `storebench_build` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant  |
| deep | `loom__engine` | FAIL | 96.2 | 189.7 | 823.0 | error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or associated item named `Other` found for  |
| deep | `loom__store` | PASS | 377.4 | 376.0 | 581.1 | 15 Loom-Tests ok |
| deep | `loom__testkit` | SKIPPED | 0.0 | 0.0 | 0.0 | LUECKE: keine Loom-Modelle (kein tests/loom_*.rs, kein `loom::model` in src); Concurrency nur per Stress/TSan |
| deep | `loom__vector` | FAIL | 65.6 | 127.3 | 998.4 | error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or associated item named `Other` found for  |
| deep | `nightly_tooling` | PASS | 0.7 | 0.0 | 0.0 | nightly mit miri + rust-src bereit (Sysroot vorhanden) |
| deep | `miri__simd__sb` | PASS | 96.0 | 94.4 | 415.8 | 15 Tests ok unter Miri (sb) |
| deep | `miri__simd__tb` | PASS | 74.8 | 74.6 | 287.8 | 15 Tests ok unter Miri (tb) |
| deep | `miri__store__sb` | PARTIAL | 1199.2 | 87.2 | 1068.7 | Zeitlimit 20 min, 107 Tests ok, 0 ausgelassen (Iterationen per cfg!(miri) kuerzen) |
| deep | `miri__store__tb` | PARTIAL | 1199.2 | 0.4 | 1112.4 | Zeitlimit 20 min, 107 Tests ok, 0 ausgelassen (Iterationen per cfg!(miri) kuerzen) |
| deep | `miri__sys__sb` | PASS | 39.7 | 60.5 | 684.4 | 24 Tests ok unter Miri (sb) |
| deep | `miri__sys__tb` | PASS | 24.6 | 24.3 | 273.4 | 24 Tests ok unter Miri (tb) |
| deep | `san__asan__simd` | PASS | 110.1 | 205.2 | 1287.4 | 103 Tests ohne AddressSanitizer-Fund (13 Ziele) |
| deep | `san__asan__store` | FAIL | 1425.7 | 1959.9 | 2519.2 | test:core: error: test failed, to rerun pass `-p contextra-store --test core` \| error: 1 target failed: (413 ok)  |
| deep | `san__asan__sys` | PASS | 38.0 | 72.6 | 1245.8 | 68 Tests ohne AddressSanitizer-Fund (4 Ziele) |
| deep | `san__asan__vector` | FAIL | 33.4 | 65.3 | 756.9 | error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant, associated function, or constant named `Ot |
| deep | `san__tsan__engine` | FAIL | 53.2 | 52.2 | 404.4 | error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant, associated function, or constant named `Ot |
| deep | `san__tsan__store` | PARTIAL | 1832.3 | 763.1 | 1332.0 | test:core: Zeitlimit 20 min |
| deep | `san__tsan__vector` | FAIL | 45.2 | 88.7 | 749.2 | error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant, associated function, or constant named `Ot |
| deep | `fuzz_tooling` | PASS | 0.2 | 0.0 | 0.0 | nightly + cargo-fuzz bereit |
| deep | `fuzz__crypto__decrypt_fuzz` | PASS | 116.4 | 115.7 | 877.5 | execs=315311 cov=382 exec/s=6854 |
| deep | `fuzz__ingest__fuzz_detect` | PASS | 527.4 | 715.8 | 2345.3 | execs=581778 cov=1367 exec/s=12647 |
| deep | `fuzz__ingest__fuzz_docx` | PASS | 47.4 | 47.4 | 442.4 | execs=143898 cov=3938 exec/s=3128 |
| deep | `fuzz__ingest__fuzz_email` | PASS | 47.5 | 47.5 | 460.7 | execs=92340 cov=2166 exec/s=2007 |
| deep | `fuzz__ingest__fuzz_pdf` | PASS | 47.6 | 47.8 | 440.2 | execs=454848 cov=211 exec/s=9888 |
| deep | `fuzz__ingest__fuzz_pipeline` | PASS | 48.2 | 48.1 | 522.3 | execs=194253 cov=5460 exec/s=4222 |
| deep | `fuzz__ingest__fuzz_safe_archive` | PASS | 50.6 | 50.6 | 872.9 | execs=421021 cov=657 exec/s=9152 |
| deep | `fuzz__ingest__fuzz_safe_xml` | FAIL | 0.4 | 0.3 | 123.8 | error[E0433]: cannot find module or crate `quick_xml` in this scope \| error: could not compile `contextra-ingest-fuzz` (bin "fuzz_safe_xml") |
| deep | `fuzz__ingest__fuzz_text` | PASS | 47.5 | 47.6 | 490.3 | execs=94132 cov=3784 exec/s=2046 |
| deep | `fuzz__mcp__fuzz_jsonrpc_parsing` | FAIL | 129.5 | 143.1 | 1300.1 | error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant, associated function, or constant named `Ot |
| deep | `fuzz__mcp__fuzz_prompt_injection_guard` | FAIL | 2.0 | 1.9 | 277.7 | error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant, associated function, or constant named `Ot |
| deep | `fuzz__store__fuzz_compaction_interleave` | PASS | 242.3 | 207.0 | 1909.3 | execs=895 cov=10855 exec/s=19 |
| deep | `fuzz__store__fuzz_csg2_decode` | PASS | 48.3 | 48.3 | 557.4 | execs=897031 cov=182 exec/s=19500 |
| deep | `fuzz__store__fuzz_inspect_frame_slice` | PASS | 47.7 | 47.7 | 404.0 | execs=1775762 cov=443 exec/s=38603 |
| deep | `fuzz__store__fuzz_manifest_load` | PASS | 49.7 | 45.6 | 257.4 | execs=36163 cov=1765 exec/s=786 |
| deep | `fuzz__store__fuzz_memtable_concurrent` | PASS | 49.6 | 77.0 | 405.3 | execs=42902 cov=1292 exec/s=932 |
| deep | `fuzz__store__fuzz_recovery_arbitrary_state` | PASS | 102.1 | 99.6 | 1137.3 | execs=23827 cov=2159 exec/s=517 |
| deep | `fuzz__store__fuzz_sstable_binary_search` | PASS | 48.0 | 48.0 | 493.6 | execs=1180677 cov=140 exec/s=25666 |
| deep | `fuzz__store__fuzz_sstable_block_footer` | PASS | 47.7 | 47.9 | 480.7 | execs=1905718 cov=104 exec/s=41428 |
| deep | `fuzz__store__fuzz_tenant_codec` | PASS | 47.6 | 47.6 | 359.2 | execs=3176823 cov=80 exec/s=69061 |
| deep | `fuzz__store__fuzz_wal_replay` | PASS | 47.6 | 47.3 | 363.2 | execs=116004 cov=591 exec/s=2521 |
| deep | `fuzz__store__wal_mutation_chaos` | PASS | 47.8 | 17.4 | 331.1 | execs=11539 cov=744 exec/s=250 |
| deep | `fuzz__store__wal_roundtrip` | PASS | 47.5 | 47.3 | 245.2 | execs=153493 cov=227 exec/s=3336 |
| deep | `fuzz__text__fuzz_bm25_tokenize` | PASS | 83.7 | 92.3 | 707.5 | execs=58341 cov=2549 exec/s=1268 |
| deep | `fuzz__text__fuzz_tokenizer_smoke` | PASS | 47.9 | 47.4 | 445.2 | execs=20046 cov=9293 exec/s=435 |
| deep | `fuzz__types__fuzz_byte_reader` | PASS | 54.9 | 54.8 | 349.0 | execs=1174919 cov=174 exec/s=25541 |
| deep | `fuzz__vector__fuzz_hnsw_persistence` | FAIL | 9.2 | 14.3 | 582.2 | error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant, associated function, or constant named `Ot |
| deep | `fuzz__vector__hnsw_insert_search` | FAIL | 1.8 | 1.8 | 247.9 | error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant, associated function, or constant named `Ot |
| deep | `loom_gate` | PASS | 40.9 | 60.8 | 852.0 |  |
| deep | `power_loss__p6_full_single_op` | PASS | 243.2 | 253.9 | 1222.4 |  |
| deep | `power_loss__p6_full_batch` | PASS | 124.9 | 19.4 | 70.3 |  |
| deep | `power_loss__p6_full_segment_rollover` | PASS | 46.2 | 8.0 | 70.8 |  |
| deep | `power_loss__p6_full_group_commit` | PASS | 83.0 | 13.7 | 70.4 |  |
| deep | `power_loss__p6_full_aead` | PASS | 500.8 | 423.0 | 132.2 |  |
| deep | `e2e_release_build` | FAIL | 46.0 | 47.3 | 805.4 | error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant or associated item named `Other` found for  |
| deep | `e2e_acceptance` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `e2e_release_build` ist FAIL (error[E0599]: no variant named `Corrupt` found for enum `FormatError` \| error[E0599]: no variant |
