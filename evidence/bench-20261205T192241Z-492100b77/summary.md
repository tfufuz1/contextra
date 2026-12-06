# Contextra Benchmark und Belastungstest

> **UNVOLLSTAENDIG:** Zwischenstand (Lauf noch aktiv) (ABGEBROCHEN: 0, PENDING: 80)

- Commit `492100b77` (2026-12-05 19:58:53 +0100), Branch `main`, ungespeicherte Aenderungen: False, Cargo.lock `6b92645ca5b0`, reproduzierbar: ja
- Start 2026-12-05T19:22:41+00:00, Dauer 286.3 min, Profil `laptop`, Wiederholungen je Bench 3 (adaptiv bis 5 bei CV > 30 %)
- Host: Linux-7.3.3-1-liquorix-amd64-x86_64-with-glibc2.41 | 8 CPUs | 9 GiB RAM
- CPU: AMD Ryzen 5 3500U with Radeon Vega Mobile Gfx
- Toolchain: rustc 1.89.0 (29483883e 2025-08-04)
- Messverzeichnis: `<REPO>/evidence/bench-20261205T192241Z-492100b77/tmp`, fsync wirksam: True
- native: False, Overflow-Checks aus: False, tune: True

## Gesamt

- **FAIL**: 2
- **PARTIAL**: 1
- **PENDING**: 80
- **INFO**: 1
- **PASS**: 65

## Messqualitaet (bench/harness)

- **DEGRADED** (2): `bench__checkpoint__checkpoint_bench`, `bench__crypto__crypto_benchmarks`
- **INVALID** (1): `bench__bench__competitive_kv`

**Warnungen zur Messumgebung:**
- RLIMIT_MEMLOCK hard=8192 KiB: mlock(FailClosed) in sys_bench/Compliance-Profil scheitert wahrscheinlich (limits.conf / `ulimit -Hl unlimited`)
- --tune ohne Wirkung (kein root/sudo ohne Passwort oder schon performance)

## Rote Schritte, Abbrueche und Luecken

| Schritt | Status | Sek | Detail | Log |
|---|---|---|---|---|
| `stress__store` | FAIL | 3238.0 | 698 Tests, 0 rot, 9 flaky, 0 Hang/Timeout/Crash, 6 Laeufe [nextest +fast-build], Features ['fault-injection', 'legacy-wal-key', 'test-hooks'] | `logs/044_stress__store.log` |
| `stress__e2e` | FAIL | 103.9 | 4 Tests, 2 rot, 0 flaky, 0 Hang/Timeout/Crash, 3 Laeufe [nextest +fast-build], Features ['acceptance'] | `logs/056_stress__e2e.log` |
| `bench__bench__competitive_kv` | PARTIAL | 5400.3 | 5 Benchmarks x 1 Lauf/Laeufe >5400s je Lauf (Teilergebnisse gesichert). | `logs/066_bench__bench__competitive_kv.log` |

## Nicht gemessen (aus diesem Lauf nicht ableitbar)

- Hybrid-Retrieval gegen bestes Einzelsignal (P1): kein Korpus mit echten Embeddings
- Recall in der Skalierungsleiter (scale-100k misst nur Vektorsuche: Latenz, Einfuegerate, RSS)
- Reranking (keine ONNX-Inferenz)

## Alle Schritte

| Gruppe | Schritt | Status | Sek | CPU s | RSS MiB | Detail |
|---|---|---|---|---|---|---|
| setup | `system_deps` | PASS | 0.0 | 0.0 | 0.0 | cc, git, curl, make vorhanden |
| setup | `rust_toolchain` | PASS | 0.1 | 0.0 | 0.0 | cargo 1.89.0 (c24e10642 2025-06-23) \| Pin 1.89.0 |
| setup | `workspace_metadata` | PASS | 0.1 | 0.0 | 0.0 | 23 Workspace-Crates, 23 ausgewaehlt, target=<REPO>/target |
| setup | `cargo_fetch` | PASS | 0.1 | 0.0 | 0.0 | Abhaengigkeiten offline im Cache vorhanden |
| setup | `messumgebung` | INFO | 3.6 | 0.0 | 0.0 | RLIMIT_MEMLOCK hard=8192 KiB: mlock(FailClosed) in sys_bench/Compliance-Profil scheitert wahrscheinlich (limits.conf / `ulimit -Hl unlimited |
| build | `build__bench__competitive_kv` | PASS | 525.1 | 1018.5 | 1363.7 |  |
| build | `build__checkpoint__checkpoint_bench` | PASS | 139.5 | 262.9 | 984.8 |  |
| build | `build__crypto__crypto_benchmarks` | PASS | 117.5 | 214.0 | 956.1 |  |
| build | `build__graph__binary_edge_regression` | PASS | 81.9 | 153.0 | 921.8 |  |
| build | `build__graph__csr_traversal_bench` | PASS | 50.1 | 89.4 | 394.1 |  |
| build | `build__infer-http__ollama_bench` | PASS | 164.7 | 314.7 | 913.5 |  |
| build | `build__mvcc__mvcc_bench` | PASS | 78.3 | 124.6 | 552.7 |  |
| build | `build__rank__rank_bench` | PASS | 69.5 | 106.2 | 565.1 |  |
| build | `build__simd__simd_bench` | PASS | 111.2 | 191.6 | 909.6 |  |
| build | `build__store__block_cache_bench` | PASS | 132.6 | 235.5 | 1381.0 |  |
| build | `build__store__lsm_commit_probe_bench` | PASS | 65.9 | 114.0 | 596.5 |  |
| build | `build__store__lsm_concurrency_bench` | PASS | 86.8 | 150.2 | 593.2 |  |
| build | `build__store__memtable_bench` | PASS | 46.7 | 82.7 | 400.4 |  |
| build | `build__store__redb_comparative_bench` | PASS | 103.6 | 176.1 | 630.1 |  |
| build | `build__store__sstable_bench` | PASS | 97.0 | 160.0 | 611.9 |  |
| build | `build__store__wal_bench` | PASS | 55.6 | 95.9 | 448.9 |  |
| build | `build__sys__sys_bench` | PASS | 89.1 | 161.3 | 939.8 |  |
| build | `build__testkit__testkit_bench` | PASS | 40.1 | 72.0 | 385.0 |  |
| build | `build__text__text_bench` | PASS | 122.3 | 194.4 | 801.8 |  |
| build | `build__types__types_bench` | PASS | 81.2 | 122.9 | 753.6 |  |
| build | `build__vector__acorn_vs_post_filter` | PASS | 103.5 | 186.5 | 846.7 |  |
| build | `build__vector__audit_benchmarks` | PASS | 23.6 | 39.8 | 339.4 |  |
| build | `build__vector__contention_bench` | PASS | 19.6 | 33.9 | 333.7 |  |
| build | `build__vector__distance_bench` | PASS | 41.8 | 73.7 | 398.8 |  |
| build | `build__vector__distance_nan_impact_bench` | PASS | 40.1 | 72.4 | 391.0 |  |
| build | `build__vector__hnsw_bench` | PASS | 56.3 | 97.9 | 390.8 |  |
| build | `build__vector__hnsw_delete_search_bench` | PASS | 54.2 | 96.0 | 391.9 |  |
| build | `build__vector__overfetch_selectivity` | PASS | 54.1 | 95.4 | 380.0 |  |
| build | `build__vector__partial_rebuild_recall_bench` | PASS | 58.6 | 94.0 | 401.6 |  |
| build | `build__vector__sq8_bench` | PASS | 39.8 | 72.6 | 387.6 |  |
| check | `unsafe_inventar` | PASS | 0.3 | 0.0 | 0.0 | 369 unsafe in 4 Crates (Miri/ASan-Status siehe Abdeckungsmatrix): simd=335, sys=18, arch-tests=15, store=1 |
| check | `panic_flaeche` | PASS | 0.6 | 0.0 | 0.0 | 0 unwrap/expect/panic!/todo im Produktionscode (Slice-Indexierung: siehe clippy):  |
| check | `fmt` | PASS | 4.5 | 4.3 | 77.3 |  |
| check | `clippy` | PASS | 722.2 | 1285.0 | 1128.9 | alle 23 Crates ohne Clippy-Fehler (--no-deps) |
| check | `check_tooling` | PASS | 0.3 | 0.0 | 0.0 | cargo-deny, cargo-audit vorhanden |
| check | `deny` | PASS | 3.2 | 4.4 | 195.1 |  |
| check | `audit` | PASS | 3.4 | 2.3 | 113.9 |  |
| check | `fsync_syscall_check` | PASS | 99.8 | 0.0 | 0.0 | 11332 Sync-Syscalls, fsync/fdatasync-Median 4884.0 us (Wanduhrzeit, inklusive strace-Overhead) |
| stress | `stress__mvcc` | PASS | 261.8 | 314.0 | 473.3 | 141 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 6 Laeufe [nextest +fast-build] |
| stress | `stress__store` | FAIL | 3238.0 | 2328.1 | 1108.0 | 698 Tests, 0 rot, 9 flaky, 0 Hang/Timeout/Crash, 6 Laeufe [nextest +fast-build], Features ['fault-injection', 'legacy-wal-key', 'test-hooks' |
| stress | `stress__vector` | PASS | 447.3 | 979.2 | 534.9 | 256 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 6 Laeufe [nextest +fast-build], Features ['docid-128', 'mmap', 'ports-compat'] |
| stress | `stress__simd` | PASS | 85.0 | 92.0 | 444.8 | 101 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 6 Laeufe [nextest +fast-build] |
| stress | `stress__graph` | PASS | 125.6 | 172.3 | 626.3 | 236 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 6 Laeufe [nextest +fast-build] |
| stress | `stress__sys` | PASS | 58.4 | 58.6 | 455.3 | 31 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 6 Laeufe [nextest +fast-build] |
| stress | `stress__engine` | PASS | 1353.8 | 613.6 | 1159.7 | 265 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 6 Laeufe [nextest +fast-build] |
| stress | `stress__arch-tests` | PASS | 24.7 | 24.2 | 331.4 | 8 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 3 Laeufe [nextest +fast-build] |
| stress | `stress__bench` | PASS | 641.6 | 359.6 | 746.4 | 31 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 3 Laeufe [nextest +fast-build] |
| stress | `stress__checkpoint` | PASS | 69.3 | 72.1 | 478.4 | 124 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 3 Laeufe [nextest +fast-build] |
| stress | `stress__cli` | PASS | 223.4 | 221.8 | 753.2 | 2 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 3 Laeufe [nextest +fast-build] |
| stress | `stress__contextra` | PASS | 258.5 | 249.9 | 767.8 | 40 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 3 Laeufe [nextest +fast-build] |
| stress | `stress__crypto` | PASS | 71.8 | 87.4 | 469.0 | 93 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 3 Laeufe [nextest +fast-build] |
| stress | `stress__e2e` | FAIL | 103.9 | 16.9 | 281.1 | 4 Tests, 2 rot, 0 flaky, 0 Hang/Timeout/Crash, 3 Laeufe [nextest +fast-build], Features ['acceptance'] |
| stress | `stress__gui` | PASS | 176.6 | 169.6 | 740.4 | 11 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 3 Laeufe [nextest +fast-build] |
| stress | `stress__infer-http` | PASS | 146.5 | 141.4 | 599.0 | 124 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 3 Laeufe [nextest +fast-build] |
| stress | `stress__mcp` | PASS | 341.7 | 339.6 | 814.7 | 167 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 3 Laeufe [nextest +fast-build] |
| stress | `stress__ports` | PASS | 30.2 | 30.3 | 424.0 | 49 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 3 Laeufe [nextest +fast-build] |
| stress | `stress__rank` | PASS | 40.4 | 38.6 | 460.8 | 54 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 3 Laeufe [nextest +fast-build] |
| stress | `stress__sync` | PASS | 3.6 | 3.3 | 132.1 | 3 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 3 Laeufe [nextest +fast-build] |
| stress | `stress__testkit` | PASS | 33.5 | 36.6 | 373.9 | 111 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 3 Laeufe [nextest +fast-build] |
| stress | `stress__text` | PASS | 134.7 | 173.3 | 634.5 | 229 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 3 Laeufe [nextest +fast-build], Features ['inspect'] |
| stress | `stress__types` | PASS | 54.3 | 58.7 | 473.8 | 198 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 3 Laeufe [nextest +fast-build] |
| bench | `bench__bench__competitive_kv` | PARTIAL | 5400.3 | 0.3 | 1108.9 | 5 Benchmarks x 1 Lauf/Laeufe >5400s je Lauf (Teilergebnisse gesichert). |
| bench | `bench__checkpoint__checkpoint_bench` | PASS | 110.4 | 159.5 | 427.1 | 9 Benchmarks x 5 Lauf/Laeufe |
| bench | `bench__crypto__crypto_benchmarks` | PASS | 118.3 | 129.1 | 133.0 | 10 Benchmarks x 5 Lauf/Laeufe |
| bench | `bench__graph__binary_edge_regression` | PENDING | 0.0 | 0.0 | 0.0 |  |
| bench | `bench__graph__csr_traversal_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| bench | `bench__infer-http__ollama_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| bench | `bench__mvcc__mvcc_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| bench | `bench__rank__rank_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| bench | `bench__simd__simd_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| bench | `bench__store__block_cache_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| bench | `bench__store__lsm_commit_probe_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| bench | `bench__store__lsm_concurrency_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| bench | `bench__store__memtable_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| bench | `bench__store__redb_comparative_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| bench | `bench__store__sstable_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| bench | `bench__store__wal_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| bench | `bench__sys__sys_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| bench | `bench__testkit__testkit_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| bench | `bench__text__text_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| bench | `bench__types__types_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| bench | `bench__vector__acorn_vs_post_filter` | PENDING | 0.0 | 0.0 | 0.0 |  |
| bench | `bench__vector__audit_benchmarks` | PENDING | 0.0 | 0.0 | 0.0 |  |
| bench | `bench__vector__contention_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| bench | `bench__vector__distance_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| bench | `bench__vector__distance_nan_impact_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| bench | `bench__vector__hnsw_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| bench | `bench__vector__hnsw_delete_search_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| bench | `bench__vector__overfetch_selectivity` | PENDING | 0.0 | 0.0 | 0.0 |  |
| bench | `bench__vector__partial_rebuild_recall_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| bench | `bench__vector__sq8_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| harness | `harness_build` | PENDING | 0.0 | 0.0 | 0.0 |  |
| harness | `harness_cli_probe` | PENDING | 0.0 | 0.0 | 0.0 |  |
| harness | `harness_synthetisch` | PENDING | 0.0 | 0.0 | 0.0 |  |
| harness | `harness_bm25_de_mini` | PENDING | 0.0 | 0.0 | 0.0 |  |
| harness | `harness_ann_synthetisch` | PENDING | 0.0 | 0.0 | 0.0 |  |
| harness | `harness_scale__2000` | PENDING | 0.0 | 0.0 | 0.0 |  |
| harness | `harness_scale__10000` | PENDING | 0.0 | 0.0 | 0.0 |  |
| harness | `harness_scale__25000` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `loom__crypto` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `loom__engine` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `loom__graph` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `loom__mvcc` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `loom__store` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `loom__sync` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `loom__testkit` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `loom__vector` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `nightly_tooling` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `miri__arch-tests__sb` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `miri__arch-tests__tb` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `san__asan__arch-tests` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `miri__simd__sb` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `miri__simd__tb` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `san__asan__simd` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `miri__store__sb` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `miri__store__tb` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `san__asan__store` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `miri__sys__sb` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `miri__sys__tb` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `san__asan__sys` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `san__tsan__engine` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `san__tsan__graph` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `san__tsan__mvcc` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `san__tsan__store` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `san__tsan__vector` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `fuzz_tooling` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `fuzz__crypto__wal_hmac_chain_verify_fuzz` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `fuzz__graph__fuzz_graph_persist` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `fuzz__mcp__fuzz_jsonrpc_parsing` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `fuzz__mcp__fuzz_prompt_injection_guard` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `fuzz__store__fuzz_compaction_interleave` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `fuzz__store__fuzz_manifest_load` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `fuzz__store__fuzz_memtable_concurrent` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `fuzz__store__fuzz_recovery_arbitrary_state` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `fuzz__store__fuzz_sstable_binary_search` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `fuzz__store__fuzz_sstable_block_footer` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `fuzz__store__fuzz_tenant_codec` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `fuzz__store__fuzz_wal_replay` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `fuzz__store__wal_mutation_chaos` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `fuzz__store__wal_roundtrip` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `fuzz__text__fuzz_bm25_tokenize` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `fuzz__text__fuzz_tokenizer_smoke` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `fuzz__vector__fuzz_hnsw_persistence` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `fuzz__vector__hnsw_insert_search` | PENDING | 0.0 | 0.0 | 0.0 |  |
