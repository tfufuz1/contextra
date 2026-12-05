# Contextra Benchmark und Belastungstest

> **UNVOLLSTAENDIG:** Abbruch durch Benutzer (Strg-C) (ABGEBROCHEN: 93, PENDING: 0)

- Commit `dbfc0e6d8` (2026-12-05 07:24:52 +0100), Branch `main`, ungespeicherte Aenderungen: True, Cargo.lock `e0d18476e9f4`, reproduzierbar: NEIN
- Start 2026-12-05T07:12:36+00:00, Dauer 248.5 min, Profil `standard`, Wiederholungen je Bench 3 (adaptiv bis 5 bei CV > 30 %)
- Host: Linux-7.3.3-1-liquorix-amd64-x86_64-with-glibc2.41 | 8 CPUs | 9 GiB RAM
- CPU: AMD Ryzen 5 3500U with Radeon Vega Mobile Gfx
- Toolchain: rustc 1.89.0 (29483883e 2025-08-04)
- Messverzeichnis: `<REPO>/evidence/bench-20261205T071236Z-dbfc0e6d8/tmp`, fsync wirksam: True
- native: False, Overflow-Checks aus: False, tune: False

## Gesamt

- **FAIL**: 4
- **ABGEBROCHEN**: 93
- **UNGUELTIG**: 11
- **INFO**: 1
- **PASS**: 42

**Warnungen zur Messumgebung:**
- RLIMIT_MEMLOCK hard=8192 KiB: mlock(FailClosed) in sys_bench/Compliance-Profil scheitert wahrscheinlich (limits.conf / `ulimit -Hl unlimited`)
- Arbeitsbaum dirty: Lauf nicht exakt reproduzierbar (worktree.patch liegt bei)

## Rote Schritte, Abbrueche und Luecken

| Schritt | Status | Sek | Detail | Log |
|---|---|---|---|---|
| `stress__mvcc` | FAIL | 219.0 | 142 Tests, 1 rot, 0 flaky, 0 Hang/Timeout/Crash, 7 Laeufe [nextest] | `logs/043_stress__mvcc.log` |
| `stress__store` | FAIL | 4369.6 | 709 Tests, 1 rot, 9 flaky, 0 Hang/Timeout/Crash, 7 Laeufe [nextest], Features ['fault-injection', 'legacy-wal-key', 'test-hooks'] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) | `logs/044_stress__store.log` |
| `stress__db` | FAIL | 2575.8 | 158 Tests, 29 rot, 0 flaky, 0 Hang/Timeout/Crash, 7 Laeufe [nextest] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) | `logs/049_stress__db.log` |
| `stress__e2e` | FAIL | 42.9 | 5 Tests, 4 rot, 0 flaky, 0 Hang/Timeout/Crash, 4 Laeufe [nextest], Features ['acceptance'] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) | `logs/057_stress__e2e.log` |
| `stress__gui` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `logs/058_stress__gui.log` |
| `stress__infer-http` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__mcp` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__ports` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__rank` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__sync` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__testkit` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__text` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__types` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__bench__competitive_kv` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__checkpoint__checkpoint_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__crypto__crypto_benchmarks` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__graph__binary_edge_regression` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__graph__csr_traversal_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__infer-http__ollama_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__mvcc__mvcc_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__rank__rank_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__simd__simd_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__store__block_cache_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__store__lsm_commit_probe_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__store__lsm_concurrency_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__store__memtable_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__store__redb_comparative_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__store__sstable_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__store__wal_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__sys__sys_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__testkit__testkit_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__text__text_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__types__types_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__vector__acorn_vs_post_filter` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__vector__audit_benchmarks` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__vector__contention_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__vector__distance_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__vector__distance_nan_impact_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__vector__hnsw_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__vector__hnsw_delete_search_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__vector__overfetch_selectivity` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__vector__partial_rebuild_recall_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `bench__vector__sq8_bench` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `harness_build` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `harness_cli_probe` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `harness_synthetisch` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `harness_bm25_de_mini` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `harness_ann_synthetisch` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `harness_scale__10000` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `harness_scale__20000x768` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `harness_scale__100000` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `loom__crypto` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `loom__engine` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `loom__graph` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `loom__mvcc` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `loom__store` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `loom__sync` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `loom__testkit` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `loom__vector` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `nightly_tooling` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `miri__arch-tests__sb` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `miri__arch-tests__tb` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `san__asan__arch-tests` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `miri__simd__sb` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `miri__simd__tb` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `san__asan__simd` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `miri__store__sb` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `miri__store__tb` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `san__asan__store` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `miri__sys__sb` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `miri__sys__tb` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `san__asan__sys` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `san__tsan__engine` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `san__tsan__graph` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `san__tsan__mvcc` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `san__tsan__store` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `san__tsan__vector` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz_tooling` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__crypto__wal_hmac_chain_verify_fuzz` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__db__rrf_fusion` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__graph__fuzz_graph_persist` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__mcp__fuzz_jsonrpc_parsing` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__mcp__fuzz_prompt_injection_guard` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__store__fuzz_compaction_interleave` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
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
| `fuzz__vector__fuzz_hnsw_persistence` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `fuzz__vector__hnsw_insert_search` | ABGEBROCHEN | 0.0 | Abbruch durch Benutzer (Strg-C) | `` |
| `stress__vector` | UNGUELTIG | 725.7 | 256 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 7 Laeufe [nextest], Features ['docid-128', 'mmap', 'ports-compat'] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) | `logs/045_stress__vector.log` |
| `stress__simd` | UNGUELTIG | 240.2 | 101 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 7 Laeufe [nextest] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) | `logs/046_stress__simd.log` |
| `stress__graph` | UNGUELTIG | 264.5 | 236 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 7 Laeufe [nextest] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) | `logs/047_stress__graph.log` |
| `stress__sys` | UNGUELTIG | 99.9 | 31 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 7 Laeufe [nextest] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) | `logs/048_stress__sys.log` |
| `stress__engine` | UNGUELTIG | 1496.5 | 249 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 7 Laeufe [nextest] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) | `logs/050_stress__engine.log` |
| `stress__arch-tests` | UNGUELTIG | 54.8 | 8 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 4 Laeufe [nextest] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) | `logs/051_stress__arch-tests.log` |
| `stress__bench` | UNGUELTIG | 816.4 | 31 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 4 Laeufe [nextest] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) | `logs/052_stress__bench.log` |
| `stress__checkpoint` | UNGUELTIG | 138.9 | 124 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 4 Laeufe [nextest] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) | `logs/053_stress__checkpoint.log` |
| `stress__cli` | UNGUELTIG | 244.4 | 2 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 4 Laeufe [nextest] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) | `logs/054_stress__cli.log` |
| `stress__contextra` | UNGUELTIG | 370.8 | 40 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 4 Laeufe [nextest] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) | `logs/055_stress__contextra.log` |
| `stress__crypto` | UNGUELTIG | 119.4 | 93 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 4 Laeufe [nextest] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) | `logs/056_stress__crypto.log` |

## Abdeckungsmatrix (schlechtester Status je Crate; `-` = kein Schritt geplant = Evidenzluecke)

| Crate | stress | loom | miri | asan | tsan | fuzz |
|---|---|---|---|---|---|---|
| arch-tests | UNGUELTIG | - | ABGEBROCHEN | ABGEBROCHEN | - | - |
| bench | UNGUELTIG | - | - | - | - | - |
| checkpoint | UNGUELTIG | - | - | - | - | - |
| cli | UNGUELTIG | - | - | - | - | - |
| contextra | UNGUELTIG | - | - | - | - | - |
| crypto | UNGUELTIG | ABGEBROCHEN | - | - | - | ABGEBROCHEN |
| db | FAIL | - | - | - | - | ABGEBROCHEN |
| e2e | FAIL | - | - | - | - | - |
| engine | UNGUELTIG | ABGEBROCHEN | - | - | ABGEBROCHEN | - |
| graph | UNGUELTIG | ABGEBROCHEN | - | - | ABGEBROCHEN | ABGEBROCHEN |
| gui | ABGEBROCHEN | - | - | - | - | - |
| infer-http | ABGEBROCHEN | - | - | - | - | - |
| mcp | ABGEBROCHEN | - | - | - | - | ABGEBROCHEN |
| mvcc | FAIL | ABGEBROCHEN | - | - | ABGEBROCHEN | - |
| ports | ABGEBROCHEN | - | - | - | - | - |
| rank | ABGEBROCHEN | - | - | - | - | - |
| simd | UNGUELTIG | - | ABGEBROCHEN | ABGEBROCHEN | - | - |
| store | FAIL | ABGEBROCHEN | ABGEBROCHEN | ABGEBROCHEN | ABGEBROCHEN | ABGEBROCHEN |
| sync | ABGEBROCHEN | ABGEBROCHEN | - | - | - | - |
| sys | UNGUELTIG | - | ABGEBROCHEN | ABGEBROCHEN | - | - |
| testkit | ABGEBROCHEN | ABGEBROCHEN | - | - | - | - |
| text | ABGEBROCHEN | - | - | - | - | ABGEBROCHEN |
| types | ABGEBROCHEN | - | - | - | - | - |
| vector | UNGUELTIG | ABGEBROCHEN | - | - | ABGEBROCHEN | ABGEBROCHEN |

Crates mit `unsafe` (Anzahl) und Miri-Abdeckung: simd=335, sys=18, arch-tests=15, store=1

## Stress / Belastungstests (Release, mehrere Laeufe)

| Crate | Status | Tests | Laeufe | rot | flaky | Hang/Crash | Detail |
|---|---|---|---|---|---|---|---|
| mvcc | FAIL | 142 | 7 | 1 | 0 | 0 | 142 Tests, 1 rot, 0 flaky, 0 Hang/Timeout/Crash, 7 Laeufe [nextest] |
| store | FAIL | 709 | 7 | 1 | 9 | 0 | 709 Tests, 1 rot, 9 flaky, 0 Hang/Timeout/Crash, 7 Laeufe [nextest], Features ['fault-injection', 'legacy-wal-key', 'test-hooks'] \| Quellstand seit Laufbeginn g |
| vector | UNGUELTIG | 256 | 7 | 0 | 0 | 0 | 256 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 7 Laeufe [nextest], Features ['docid-128', 'mmap', 'ports-compat'] \| Quellstand seit Laufbeginn geaendert (Erge |
| simd | UNGUELTIG | 101 | 7 | 0 | 0 | 0 | 101 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 7 Laeufe [nextest] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) |
| graph | UNGUELTIG | 236 | 7 | 0 | 0 | 0 | 236 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 7 Laeufe [nextest] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) |
| sys | UNGUELTIG | 31 | 7 | 0 | 0 | 0 | 31 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 7 Laeufe [nextest] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) |
| db | FAIL | 158 | 7 | 29 | 0 | 0 | 158 Tests, 29 rot, 0 flaky, 0 Hang/Timeout/Crash, 7 Laeufe [nextest] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar |
| engine | UNGUELTIG | 249 | 7 | 0 | 0 | 0 | 249 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 7 Laeufe [nextest] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) |
| arch-tests | UNGUELTIG | 8 | 4 | 0 | 0 | 0 | 8 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 4 Laeufe [nextest] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) |
| bench | UNGUELTIG | 31 | 4 | 0 | 0 | 0 | 31 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 4 Laeufe [nextest] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) |
| checkpoint | UNGUELTIG | 124 | 4 | 0 | 0 | 0 | 124 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 4 Laeufe [nextest] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) |
| cli | UNGUELTIG | 2 | 4 | 0 | 0 | 0 | 2 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 4 Laeufe [nextest] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) |
| contextra | UNGUELTIG | 40 | 4 | 0 | 0 | 0 | 40 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 4 Laeufe [nextest] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) |
| crypto | UNGUELTIG | 93 | 4 | 0 | 0 | 0 | 93 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 4 Laeufe [nextest] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) |
| e2e | FAIL | 5 | 4 | 4 | 0 | 0 | 5 Tests, 4 rot, 0 flaky, 0 Hang/Timeout/Crash, 4 Laeufe [nextest], Features ['acceptance'] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolli |
| gui | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| infer-http | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| mcp | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| ports | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| rank | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| sync | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| testkit | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| text | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |
| types | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Benutzer (Strg-C) |

### Rote, flaky und haengende Tests

| Crate | Test | Art | Ergebnisse | Meldung |
|---|---|---|---|---|
| db | tests::test_drop_removes_all_data | rot | par#1:FAILED;t1#2:FAILED;t2n#3:FAILED;par#4:FAILED;t1#5:FAILED;t2n#6:FAILED;ign:FAILED | par#1: crates/contextra-db/src/lib.rs:631:14: re-create: Erased \| stack backtrace: |
| db | tests::test_stats_live_data_and_weak_reference_lifecycle | rot | par#1:FAILED;t1#2:FAILED;t2n#3:FAILED;par#4:FAILED;t1#5:FAILED;t2n#6:FAILED;ign:FAILED | par#1: crates/contextra-db/src/lib.rs:403:9: assertion failed: stats_attached.last_calibration_at.is_some() \| stack backtrace: |
| db | dimension_validation::test_open_dimension_mismatch_fails | rot | par#1:FAILED;t1#2:FAILED;t2n#3:FAILED;par#4:FAILED;t1#5:FAILED;t2n#6:FAILED;ign:FAILED | par#1: crates/contextra-db/tests/dimension_validation.rs:29:5: assertion failed: err.to_string().contains("Dimension mismatch") \| stack backtrace: |
| db | graph_hybrid_search::test_hybrid_search_with_pathrag_strategy | rot | par#1:FAILED;t1#2:FAILED;t2n#3:FAILED;par#4:FAILED;t1#5:FAILED;t2n#6:FAILED;ign:FAILED | par#1: crates/contextra-db/tests/graph_hybrid_search.rs:298:5: PathRag under snapshot isolation must fail-closed with error \| stack backtrace: |
| db | multistep_query_rewriter_modalities::test_all_three_modalities_handled | rot | par#1:FAILED;t1#2:FAILED;t2n#3:FAILED;par#4:FAILED;t1#5:FAILED;t2n#6:FAILED;ign:FAILED | par#1: crates/contextra-db/tests/multistep_query_rewriter_modalities.rs:143:10: search: Io(Os { code: 2, kind: NotFound, message: "No such file or directory" }) |
| db | multistep_query_rewriter_modalities::test_determinism_same_inputs | rot | par#1:FAILED;t1#2:FAILED;t2n#3:FAILED;par#4:FAILED;t1#5:FAILED;t2n#6:FAILED;ign:FAILED | par#1: crates/contextra-db/tests/multistep_query_rewriter_modalities.rs:218:10: search 1: Io(Os { code: 2, kind: NotFound, message: "No such file or directory"  |
| db | multistep_query_rewriter_modalities::test_fallback_on_rewriter_error | rot | par#1:FAILED;t1#2:FAILED;t2n#3:FAILED;par#4:FAILED;t1#5:FAILED;t2n#6:FAILED;ign:FAILED | par#1: crates/contextra-db/tests/multistep_query_rewriter_modalities.rs:178:10: search should fallback on rewriter error: Io(Os { code: 2, kind: NotFound, messa |
| db | multistep_retrieval_tests::test_multistep_failing_rewriter_gracefully_stops | rot | par#1:FAILED;t1#2:FAILED;t2n#3:FAILED;par#4:FAILED;t1#5:FAILED;t2n#6:FAILED;ign:FAILED | par#1: crates/contextra-db/tests/multistep_retrieval_tests.rs:271:10: search should succeed gracefully even if rewriter fails: Io(Os { code: 2, kind: NotFound,  |
| db | multistep_retrieval_tests::test_multistep_latency_budget_exceeded_returns_partial_result | rot | par#1:FAILED;t1#2:FAILED;t2n#3:FAILED;par#4:FAILED;t1#5:FAILED;t2n#6:FAILED;ign:FAILED | par#1: crates/contextra-db/tests/multistep_retrieval_tests.rs:239:10: search should succeed gracefully with partial results: Io(Os { code: 2, kind: NotFound, me |
| db | multistep_retrieval_tests::test_multistep_latency_budget_exhaustion_on_empty_db | rot | par#1:FAILED;t1#2:FAILED;t2n#3:FAILED;par#4:FAILED;t1#5:FAILED;t2n#6:FAILED;ign:FAILED | par#1: crates/contextra-db/tests/multistep_retrieval_tests.rs:341:10: search on empty DB over budget must return empty result without panic: Io(Os { code: 2, ki |
| db | multistep_retrieval_tests::test_multistep_latency_budget_guard_exceeded | rot | par#1:FAILED;t1#2:FAILED;t2n#3:FAILED;par#4:FAILED;t1#5:FAILED;t2n#6:FAILED;ign:FAILED | par#1: crates/contextra-db/tests/multistep_retrieval_tests.rs:318:10: search should succeed with partial results under budget exhaustion: Io(Os { code: 2, kind: |
| db | multistep_retrieval_tests::test_multistep_no_rewriter_provided | rot | par#1:FAILED;t1#2:FAILED;t2n#3:FAILED;par#4:FAILED;t1#5:FAILED;t2n#6:FAILED;ign:FAILED | par#1: crates/contextra-db/tests/multistep_retrieval_tests.rs:151:10: search: Io(Os { code: 2, kind: NotFound, message: "No such file or directory" }) \| stack b |
| db | multistep_retrieval_tests::test_multistep_query_rewriting_triggers | rot | par#1:FAILED;t1#2:FAILED;t2n#3:FAILED;par#4:FAILED;t1#5:FAILED;t2n#6:FAILED;ign:FAILED | par#1: crates/contextra-db/tests/multistep_retrieval_tests.rs:134:10: search: Io(Os { code: 2, kind: NotFound, message: "No such file or directory" }) \| stack b |
| db | multistep_retrieval_tests::test_multistep_single_round_sufficient | rot | par#1:FAILED;t1#2:FAILED;t2n#3:FAILED;par#4:FAILED;t1#5:FAILED;t2n#6:FAILED;ign:FAILED | par#1: crates/contextra-db/tests/multistep_retrieval_tests.rs:99:10: search: Io(Os { code: 2, kind: NotFound, message: "No such file or directory" }) \| stack ba |
| db | multistep_retrieval_tests::test_multistep_subquery_uses_bm25_only | rot | par#1:FAILED;t1#2:FAILED;t2n#3:FAILED;par#4:FAILED;t1#5:FAILED;t2n#6:FAILED;ign:FAILED | par#1: crates/contextra-db/tests/multistep_retrieval_tests.rs:185:10: search: Io(Os { code: 2, kind: NotFound, message: "No such file or directory" }) \| stack b |
| db | pid_pool_production_caller::test_multistep_engine_uses_pid_candidate_pool | rot | par#1:FAILED;t1#2:FAILED;t2n#3:FAILED;par#4:FAILED;t1#5:FAILED;t2n#6:FAILED;ign:FAILED | par#1: crates/contextra-db/tests/pid_pool_production_caller.rs:136:10: search: Io(Os { code: 2, kind: NotFound, message: "No such file or directory" }) \| stack  |
| db | proptest_search_invariants::prop_e2e_search_bounded_by_k | rot | par#1:FAILED;t1#2:FAILED;t2n#3:FAILED;par#4:FAILED;t1#5:FAILED;t2n#6:FAILED;ign:FAILED | par#1: TIMEOUT |
| db | search_result_bound::proof_usize_max_removed_from_search_path | rot | par#1:FAILED;t1#2:FAILED;t2n#3:FAILED;par#4:FAILED;t1#5:FAILED;t2n#6:FAILED;ign:FAILED | par#1: crates/contextra-db/tests/search_result_bound.rs:245:9: Unbounded MAX found without '// UNBOUNDED-OK:' in db sources: \| [ |
| db | split_brain_vector_orphan_test::prop_no_dangling_search_result_under_random_insert_delete_sequence | rot | par#1:FAILED;t1#2:FAILED;t2n#3:FAILED;par#4:FAILED;t1#5:FAILED;t2n#6:FAILED;ign:FAILED | par#1: crates/contextra-db/tests/split_brain_vector_orphan_test.rs:430:29: Search returned document 'doc_14' which is marked inactive in GroundTruth! \| stack ba |
| db | split_brain_vector_orphan_test::test_vector_deleted_process_killed_before_document_tombstone | rot | par#1:FAILED;t1#2:FAILED;t2n#3:FAILED;par#4:FAILED;t1#5:FAILED;t2n#6:FAILED;ign:FAILED | par#1: crates/contextra-db/tests/split_brain_vector_orphan_test.rs:182:10: reopen db: AlreadyLocked { path: "<REPO>/evidence/bench-2026 |
| db | sprint2_acid_tests::test_drop_collection_frees_storage | rot | par#1:FAILED;t1#2:FAILED;t2n#3:FAILED;par#4:FAILED;t1#5:FAILED;t2n#6:FAILED;ign:FAILED | par#1: crates/contextra-db/tests/sprint2_acid_tests.rs:62:5: assertion `left == right` failed: Re-opened collection must be empty after drop \| left: 2 |
| db | sprint2_acid_tests::test_drop_collection_removes_all_data | rot | par#1:FAILED;t1#2:FAILED;t2n#3:FAILED;par#4:FAILED;t1#5:FAILED;t2n#6:FAILED;ign:FAILED | par#1: crates/contextra-db/tests/sprint2_acid_tests.rs:127:5: storage.scan_prefix for collection prefix must be empty after drop \| stack backtrace: |
| db | supersedes_cascading_tombstone_test::test_pathrag_ignores_superseded_edges | rot | par#1:FAILED;t1#2:FAILED;t2n#3:FAILED;par#4:FAILED;t1#5:FAILED;t2n#6:FAILED;ign:FAILED | par#1: crates/contextra-db/tests/supersedes_cascading_tombstone_test.rs:138:5: PathRAG must ignore edge whose source document was superseded \| stack backtrace: |
| db | supersedes_cascading_tombstone_test::test_supersedes_tombstone_retained_after_db_reopen | rot | par#1:FAILED;t1#2:FAILED;t2n#3:FAILED;par#4:FAILED;t1#5:FAILED;t2n#6:FAILED;ign:FAILED | par#1: crates/contextra-db/tests/supersedes_cascading_tombstone_test.rs:186:9: Path must be invalidated before closing database \| stack backtrace: |
| db | supersedes_cascading_tombstone_test::test_supersedes_triggers_edge_tombstone | rot | par#1:FAILED;t1#2:FAILED;t2n#3:FAILED;par#4:FAILED;t1#5:FAILED;t2n#6:FAILED;ign:FAILED | par#1: crates/contextra-db/tests/supersedes_cascading_tombstone_test.rs:50:5: Automatic edge registration in doc_to_edges failed \| stack backtrace: |
| db | truncation_filter_recall_test::test_hybrid_search_with_query_recall_10k_selective | rot | par#1:FAILED;t1#2:FAILED;t2n#3:FAILED;par#4:FAILED;t1#5:FAILED;t2n#6:FAILED;ign:FAILED | par#1: crates/contextra-db/tests/truncation_filter_recall_test.rs:93:14: insert_many chunk failed: Transaction("Text index commit failed: Transaction error: Tra |
| db | truncation_filter_recall_test::test_search_with_filter_expr_recall_10k_selective | rot | par#1:FAILED;t1#2:FAILED;t2n#3:FAILED;par#4:FAILED;t1#5:FAILED;t2n#6:FAILED;ign:FAILED | par#1: crates/contextra-db/tests/truncation_filter_recall_test.rs:93:14: insert_many chunk failed: Transaction("Text index commit failed: Transaction error: Tra |
| db | truncation_filter_recall_test::test_unselective_filter_performance_regression | rot | par#1:FAILED;t1#2:FAILED;t2n#3:FAILED;par#4:FAILED;t1#5:FAILED;t2n#6:FAILED;ign:FAILED | par#1: crates/contextra-db/tests/truncation_filter_recall_test.rs:93:14: insert_many chunk failed: Transaction("Text index commit failed: Transaction error: Tra |
| db | zettelkasten_links_test::test_txid_boundary_hardening | rot | par#1:FAILED;t1#2:FAILED;t2n#3:FAILED;par#4:FAILED;t1#5:FAILED;t2n#6:FAILED;ign:FAILED | par#1: crates/contextra-db/tests/zettelkasten_links_test.rs:175:59: called `Result::unwrap()` on an `Err` value: AlreadyLocked { path: "<HOME>/Projekte/co |
| e2e | e2e_0_ingest_search_delete_restart | rot | par#1:FAILED;t1#2:FAILED;t2n#3:FAILED;ign:FAILED | par#1: Error: "Binary fehlt: <REPO>/tests/e2e/../../target/release/contextra (cargo build --release -p contextra-cli)" |
| e2e | e2e_1_mcp_delete_removes_all_chunks | rot | par#1:FAILED;t1#2:FAILED;t2n#3:FAILED;ign:FAILED | par#1: Error: "Binary fehlt: <REPO>/tests/e2e/../../target/release/contextra (cargo build --release -p contextra-cli)" |
| e2e | e2e_2_degraded_then_backfill | rot | par#1:FAILED;t1#2:FAILED;t2n#3:FAILED;ign:FAILED | par#1: Error: "Binary fehlt: <REPO>/tests/e2e/../../target/release/contextra (cargo build --release -p contextra-cli)" |
| e2e | e2e_3_kill_during_bulk_ingest | rot | par#1:FAILED;t1#2:FAILED;t2n#3:FAILED;ign:FAILED | par#1: Error: "Binary fehlt: <REPO>/tests/e2e/../../target/release/contextra (cargo build --release -p contextra-cli)" |
| mvcc | ssi::tests::m7_full_register_does_not_reject_disjoint_transactions | rot | ign:FAILED | ign: crates/contextra-mvcc/src/ssi.rs:1068:9: assertion failed: validator.tracked_commit_keys() <= 8 \| stack backtrace: |
| store | compaction::tests::advanced::test_compaction_stress_and_gc | flaky | par#1:FAILED;t1#2:ok;t2n#3:FAILED;par#4:FAILED;t1#5:ok;t2n#6:FAILED;ign:ok | par#1: TIMEOUT |
| store | group_commit_stress::test_group_commit_latency_benchmark_zero_wait | flaky | par#1:FAILED;t1#2:ok;t2n#3:FAILED;par#4:FAILED;t1#5:ok;t2n#6:FAILED;ign:ok | par#1: crates/contextra-store/tests/core/group_commit_stress.rs:149:5: Single writer P50 latency (20.512241ms) should be reasonable (<10ms) without mandatory gr |
| store | model_based_mvcc_flush::prop_model_based_mvcc_flush_simulation | flaky | par#1:ok;t1#2:ok;t2n#3:ok;par#4:ok;t1#5:ok;t2n#6:FAILED;ign:ok | t2n#6: TIMEOUT |
| store | sstable_audit::test_sstable_truncation_all_byte_positions | flaky | par#1:FAILED;t1#2:FAILED;t2n#3:FAILED;par#4:ok;t1#5:ok;t2n#6:FAILED;ign:ok | par#1: TIMEOUT |
| store | wal_observer::test_observer_fail_open_timeout_deregistration | flaky | par#1:ok;t1#2:ok;t2n#3:FAILED;par#4:ok;t1#5:ok;t2n#6:ok;ign:ok | t2n#3: crates/contextra-store/tests/core/wal_observer.rs:162:5: assertion failed: commit2_duration < Duration::from_millis(50) \| stack backtrace: |
| store | wal_truncate_ordering::proof_concurrent_flush_and_truncate_no_panic | flaky | par#1:FAILED;t1#2:ok;t2n#3:FAILED;par#4:FAILED;t1#5:ok;t2n#6:FAILED;ign:ok | par#1: crates/contextra-store/tests/core/wal_truncate_ordering.rs:179:5: Concurrent flush and truncate timed out or failed \| stack backtrace: |
| store | proptest_model_based::prop_model_based_lsm_simulation | flaky | par#1:FAILED;t1#2:ok;t2n#3:FAILED;par#4:ok;t1#5:ok;t2n#6:FAILED;ign:ok | par#1: TIMEOUT |
| store | campaign_stress_store::test_campaign_observer_blocking_fail_open_stress | flaky | par#1:FAILED;t1#2:ok;t2n#3:FAILED;par#4:ok;t1#5:ok;t2n#6:FAILED;ign:ok | par#1: crates/contextra-store/tests/stress/campaign_stress_store.rs:329:9: Commit throughput collapsed due to blocking observer! Elapsed: 3.679965378s \| stack b |
| store | chaos_power_cut::test_chaos_power_cut_sigkill_recovery | rot | par#1:FAILED;t1#2:FAILED;t2n#3:FAILED;par#4:FAILED;t1#5:FAILED;t2n#6:FAILED;ign:FAILED | par#1: crates/contextra-store/tests/stress/chaos_power_cut.rs:60:5: Could not locate chaos_writer binary \| stack backtrace: |
| store | wal_recovery_runtime_stall::test_wal_recovery_linear_throughput_no_runtime_stall | flaky | par#1:FAILED;t1#2:ok;t2n#3:ok;par#4:ok;t1#5:ok;t2n#6:ok;ign:ok | par#1: crates/contextra-store/tests/stress/wal_recovery_runtime_stall.rs:132:5: WAL replay runtime stall: median throughput 290106 entries/s dropped below 50% o |

## Ressourcenverbrauch (Top 12 nach CPU-Zeit)

| Schritt | Wand s | CPU user s | CPU sys s | Spitzen-RSS MiB |
|---|---:|---:|---:|---:|
| `stress__store` | 4369.6 | 2666.4 | 745.6 | 2184.4 |
| `stress__db` | 2575.8 | 905.2 | 149.2 | 1312.3 |
| `clippy` | 560.3 | 906.7 | 128.4 | 1140.5 |
| `build__bench__competitive_kv` | 508.6 | 954.9 | 42.0 | 1338.9 |
| `stress__mvcc` | 219.0 | 340.9 | 89.6 | 977.1 |
| `build__infer-http__ollama_bench` | 147.2 | 257.4 | 20.4 | 899.0 |
| `build__store__block_cache_bench` | 113.5 | 210.5 | 8.0 | 1371.6 |
| `build__checkpoint__checkpoint_bench` | 109.2 | 191.2 | 12.1 | 970.0 |
| `build__crypto__crypto_benchmarks` | 102.0 | 189.0 | 8.5 | 982.3 |
| `build__text__text_bench` | 87.3 | 141.6 | 4.4 | 796.4 |
| `build__store__redb_comparative_bench` | 77.5 | 134.5 | 2.3 | 630.6 |
| `build__vector__acorn_vs_post_filter` | 70.5 | 128.5 | 4.2 | 897.7 |

## Evidenz-Vollstaendigkeit

| Gruppe | geplant | PASS/INFO | rot (FAIL/TIMEOUT/PARTIAL/UNGUELTIG/ABGEBROCHEN) | Luecke (SKIPPED) |
|---|---|---|---|---|
| setup | 5 | 5 | 0 | 0 |
| build | 30 | 30 | 0 | 0 |
| check | 8 | 8 | 0 | 0 |
| stress | 24 | 0 | 24 | 0 |
| bench | 30 | 0 | 30 | 0 |
| harness | 8 | 0 | 8 | 0 |
| deep | 46 | 0 | 46 | 0 |

## Nicht gemessen (aus diesem Lauf nicht ableitbar)

- Hybrid-Retrieval gegen bestes Einzelsignal (P1): kein Korpus mit echten Embeddings
- Recall in der Skalierungsleiter (scale-100k misst nur Vektorsuche: Latenz, Einfuegerate, RSS)
- Reranking (keine ONNX-Inferenz)

## Alle Schritte

| Gruppe | Schritt | Status | Sek | CPU s | RSS MiB | Detail |
|---|---|---|---|---|---|---|
| setup | `system_deps` | PASS | 0.0 | 0.0 | 0.0 | cc, git, curl, make vorhanden |
| setup | `rust_toolchain` | PASS | 0.0 | 0.0 | 0.0 | cargo 1.89.0 (c24e10642 2025-06-23) \| Pin 1.89.0 |
| setup | `workspace_metadata` | PASS | 0.1 | 0.0 | 0.0 | 24 Workspace-Crates, 24 ausgewaehlt, target=<REPO>/target |
| setup | `cargo_fetch` | PASS | 0.1 | 0.0 | 0.0 | Abhaengigkeiten offline im Cache vorhanden |
| setup | `messumgebung` | INFO | 5.8 | 0.0 | 0.0 | RLIMIT_MEMLOCK hard=8192 KiB: mlock(FailClosed) in sys_bench/Compliance-Profil scheitert wahrscheinlich (limits.conf / `ulimit -Hl unlimited |
| build | `build__bench__competitive_kv` | PASS | 508.6 | 996.9 | 1338.9 |  |
| build | `build__checkpoint__checkpoint_bench` | PASS | 109.2 | 203.3 | 970.0 |  |
| build | `build__crypto__crypto_benchmarks` | PASS | 102.0 | 197.5 | 982.3 |  |
| build | `build__graph__binary_edge_regression` | PASS | 69.2 | 132.2 | 916.1 |  |
| build | `build__graph__csr_traversal_bench` | PASS | 39.9 | 71.9 | 406.1 |  |
| build | `build__infer-http__ollama_bench` | PASS | 147.2 | 277.8 | 899.0 |  |
| build | `build__mvcc__mvcc_bench` | PASS | 60.7 | 97.5 | 550.5 |  |
| build | `build__rank__rank_bench` | PASS | 53.5 | 83.7 | 565.6 |  |
| build | `build__simd__simd_bench` | PASS | 70.8 | 121.9 | 851.3 |  |
| build | `build__store__block_cache_bench` | PASS | 113.5 | 218.5 | 1371.6 |  |
| build | `build__store__lsm_commit_probe_bench` | PASS | 69.0 | 120.3 | 589.0 |  |
| build | `build__store__lsm_concurrency_bench` | PASS | 70.8 | 122.8 | 596.7 |  |
| build | `build__store__memtable_bench` | PASS | 40.3 | 72.1 | 410.2 |  |
| build | `build__store__redb_comparative_bench` | PASS | 77.5 | 136.8 | 630.6 |  |
| build | `build__store__sstable_bench` | PASS | 65.4 | 112.9 | 621.3 |  |
| build | `build__store__wal_bench` | PASS | 41.3 | 74.5 | 455.6 |  |
| build | `build__sys__sys_bench` | PASS | 67.2 | 126.1 | 946.1 |  |
| build | `build__testkit__testkit_bench` | PASS | 30.1 | 56.7 | 383.3 |  |
| build | `build__text__text_bench` | PASS | 87.3 | 146.0 | 796.4 |  |
| build | `build__types__types_bench` | PASS | 57.0 | 94.7 | 639.6 |  |
| build | `build__vector__acorn_vs_post_filter` | PASS | 70.5 | 132.7 | 897.7 |  |
| build | `build__vector__audit_benchmarks` | PASS | 17.0 | 28.9 | 364.0 |  |
| build | `build__vector__contention_bench` | PASS | 12.0 | 20.8 | 325.2 |  |
| build | `build__vector__distance_bench` | PASS | 34.9 | 65.2 | 391.2 |  |
| build | `build__vector__distance_nan_impact_bench` | PASS | 39.2 | 72.1 | 380.2 |  |
| build | `build__vector__hnsw_bench` | PASS | 37.1 | 65.9 | 394.4 |  |
| build | `build__vector__hnsw_delete_search_bench` | PASS | 38.8 | 72.5 | 418.0 |  |
| build | `build__vector__overfetch_selectivity` | PASS | 42.8 | 78.0 | 409.3 |  |
| build | `build__vector__partial_rebuild_recall_bench` | PASS | 48.6 | 83.8 | 409.0 |  |
| build | `build__vector__sq8_bench` | PASS | 28.2 | 52.8 | 394.1 |  |
| check | `unsafe_inventar` | PASS | 0.2 | 0.0 | 0.0 | 369 unsafe in 4 Crates (Miri/ASan-Status siehe Abdeckungsmatrix): simd=335, sys=18, arch-tests=15, store=1 |
| check | `panic_flaeche` | PASS | 2.6 | 0.0 | 0.0 | 13 unwrap/expect/panic!/todo im Produktionscode (Slice-Indexierung: siehe clippy): db=13 |
| check | `fmt` | PASS | 3.9 | 3.7 | 77.9 |  |
| check | `clippy` | PASS | 560.3 | 1035.1 | 1140.5 | alle 24 Crates ohne Clippy-Fehler (--no-deps) |
| check | `check_tooling` | PASS | 0.2 | 0.0 | 0.0 | cargo-deny, cargo-audit vorhanden |
| check | `deny` | PASS | 1.5 | 2.2 | 144.7 |  |
| check | `audit` | PASS | 3.1 | 3.7 | 115.2 |  |
| check | `fsync_syscall_check` | PASS | 84.3 | 0.0 | 0.0 | 11332 Sync-Syscalls, fsync/fdatasync-Median 4702.0 us (Wanduhrzeit, inklusive strace-Overhead) |
| stress | `stress__mvcc` | FAIL | 219.0 | 430.5 | 977.1 | 142 Tests, 1 rot, 0 flaky, 0 Hang/Timeout/Crash, 7 Laeufe [nextest] |
| stress | `stress__store` | FAIL | 4369.6 | 3412.0 | 2184.4 | 709 Tests, 1 rot, 9 flaky, 0 Hang/Timeout/Crash, 7 Laeufe [nextest], Features ['fault-injection', 'legacy-wal-key', 'test-hooks'] \| Quellsta |
| stress | `stress__vector` | UNGUELTIG | 725.7 | 1119.0 | 661.7 | 256 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 7 Laeufe [nextest], Features ['docid-128', 'mmap', 'ports-compat'] \| Quellstand seit Laufbe |
| stress | `stress__simd` | UNGUELTIG | 240.2 | 245.4 | 555.0 | 101 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 7 Laeufe [nextest] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert |
| stress | `stress__graph` | UNGUELTIG | 264.5 | 307.9 | 799.7 | 236 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 7 Laeufe [nextest] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert |
| stress | `stress__sys` | UNGUELTIG | 99.9 | 100.1 | 564.2 | 31 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 7 Laeufe [nextest] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierte |
| stress | `stress__db` | FAIL | 2575.8 | 1054.4 | 1312.3 | 158 Tests, 29 rot, 0 flaky, 0 Hang/Timeout/Crash, 7 Laeufe [nextest] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollier |
| stress | `stress__engine` | UNGUELTIG | 1496.5 | 604.5 | 1452.8 | 249 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 7 Laeufe [nextest] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert |
| stress | `stress__arch-tests` | UNGUELTIG | 54.8 | 54.2 | 372.2 | 8 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 4 Laeufe [nextest] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten |
| stress | `stress__bench` | UNGUELTIG | 816.4 | 591.6 | 905.2 | 31 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 4 Laeufe [nextest] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierte |
| stress | `stress__checkpoint` | UNGUELTIG | 138.9 | 141.1 | 596.0 | 124 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 4 Laeufe [nextest] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert |
| stress | `stress__cli` | UNGUELTIG | 244.4 | 242.1 | 901.1 | 2 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 4 Laeufe [nextest] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten |
| stress | `stress__contextra` | UNGUELTIG | 370.8 | 355.2 | 976.5 | 40 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 4 Laeufe [nextest] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierte |
| stress | `stress__crypto` | UNGUELTIG | 119.4 | 128.9 | 566.9 | 93 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 4 Laeufe [nextest] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierte |
| stress | `stress__e2e` | FAIL | 42.9 | 42.1 | 320.3 | 5 Tests, 4 rot, 0 flaky, 0 Hang/Timeout/Crash, 4 Laeufe [nextest], Features ['acceptance'] \| Quellstand seit Laufbeginn geaendert (Ergebnis  |
| stress | `stress__gui` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__infer-http` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__mcp` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__ports` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__rank` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__sync` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__testkit` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__text` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| stress | `stress__types` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__bench__competitive_kv` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__checkpoint__checkpoint_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__crypto__crypto_benchmarks` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__graph__binary_edge_regression` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__graph__csr_traversal_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__infer-http__ollama_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__mvcc__mvcc_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__rank__rank_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__simd__simd_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__store__block_cache_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__store__lsm_commit_probe_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__store__lsm_concurrency_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__store__memtable_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__store__redb_comparative_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__store__sstable_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__store__wal_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__sys__sys_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__testkit__testkit_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__text__text_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__types__types_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__vector__acorn_vs_post_filter` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__vector__audit_benchmarks` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__vector__contention_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__vector__distance_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__vector__distance_nan_impact_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__vector__hnsw_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__vector__hnsw_delete_search_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__vector__overfetch_selectivity` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__vector__partial_rebuild_recall_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| bench | `bench__vector__sq8_bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| harness | `harness_build` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| harness | `harness_cli_probe` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| harness | `harness_synthetisch` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| harness | `harness_bm25_de_mini` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| harness | `harness_ann_synthetisch` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| harness | `harness_scale__10000` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| harness | `harness_scale__20000x768` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| harness | `harness_scale__100000` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `loom__crypto` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `loom__engine` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `loom__graph` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `loom__mvcc` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `loom__store` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `loom__sync` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `loom__testkit` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `loom__vector` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `nightly_tooling` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `miri__arch-tests__sb` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `miri__arch-tests__tb` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `san__asan__arch-tests` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `miri__simd__sb` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `miri__simd__tb` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `san__asan__simd` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `miri__store__sb` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `miri__store__tb` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `san__asan__store` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `miri__sys__sb` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `miri__sys__tb` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `san__asan__sys` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `san__tsan__engine` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `san__tsan__graph` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `san__tsan__mvcc` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `san__tsan__store` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `san__tsan__vector` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz_tooling` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__crypto__wal_hmac_chain_verify_fuzz` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__db__rrf_fusion` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__graph__fuzz_graph_persist` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__mcp__fuzz_jsonrpc_parsing` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__mcp__fuzz_prompt_injection_guard` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__store__fuzz_compaction_interleave` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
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
| deep | `fuzz__vector__fuzz_hnsw_persistence` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
| deep | `fuzz__vector__hnsw_insert_search` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Benutzer (Strg-C) |
