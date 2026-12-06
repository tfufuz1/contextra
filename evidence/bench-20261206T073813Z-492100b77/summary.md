# Contextra Benchmark und Belastungstest

> **UNVOLLSTAENDIG:** Zwischenstand (Lauf noch aktiv) (ABGEBROCHEN: 0, PENDING: 104)

- Commit `492100b77` (2026-12-05 19:58:53 +0100), Branch `main`, ungespeicherte Aenderungen: False, Cargo.lock `6b92645ca5b0`, reproduzierbar: ja
- Start 2026-12-06T07:38:13+00:00, Dauer 47.2 min, Profil `laptop`, Wiederholungen je Bench 3 (adaptiv bis 5 bei CV > 30 %)
- Host: Linux-7.3.3-1-liquorix-amd64-x86_64-with-glibc2.41 | 8 CPUs | 9 GiB RAM
- CPU: AMD Ryzen 5 3500U with Radeon Vega Mobile Gfx
- Toolchain: rustc 1.89.0 (29483883e 2025-08-04)
- Messverzeichnis: `<REPO>/evidence/bench-20261206T073813Z-492100b77/tmp`, fsync wirksam: True
- native: False, Overflow-Checks aus: False, tune: True

## Gesamt

- **FAIL**: 1
- **PENDING**: 104
- **INFO**: 1
- **PASS**: 43

**Warnungen zur Messumgebung:**
- RLIMIT_MEMLOCK hard=8192 KiB: mlock(FailClosed) in sys_bench/Compliance-Profil scheitert wahrscheinlich (limits.conf / `ulimit -Hl unlimited`)
- --tune ohne Wirkung (kein root/sudo ohne Passwort oder schon performance)

## Rote Schritte, Abbrueche und Luecken

| Schritt | Status | Sek | Detail | Log |
|---|---|---|---|---|
| `stress__store` | FAIL | 2577.5 | 698 Tests, 0 rot, 10 flaky, 0 Hang/Timeout/Crash, 6 Laeufe [nextest +fast-build], Features ['fault-injection', 'legacy-wal-key', 'test-hooks'] | `logs/044_stress__store.log` |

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
| setup | `messumgebung` | INFO | 2.6 | 0.0 | 0.0 | RLIMIT_MEMLOCK hard=8192 KiB: mlock(FailClosed) in sys_bench/Compliance-Profil scheitert wahrscheinlich (limits.conf / `ulimit -Hl unlimited |
| build | `build__bench__competitive_kv` | PASS | 0.7 | 0.4 | 79.7 |  |
| build | `build__checkpoint__checkpoint_bench` | PASS | 0.3 | 0.3 | 75.8 |  |
| build | `build__crypto__crypto_benchmarks` | PASS | 0.4 | 0.3 | 78.8 |  |
| build | `build__graph__binary_edge_regression` | PASS | 0.3 | 0.3 | 77.3 |  |
| build | `build__graph__csr_traversal_bench` | PASS | 0.3 | 0.3 | 77.0 |  |
| build | `build__infer-http__ollama_bench` | PASS | 0.4 | 0.3 | 85.9 |  |
| build | `build__mvcc__mvcc_bench` | PASS | 0.3 | 0.3 | 75.9 |  |
| build | `build__rank__rank_bench` | PASS | 0.3 | 0.3 | 75.4 |  |
| build | `build__simd__simd_bench` | PASS | 0.3 | 0.3 | 72.1 |  |
| build | `build__store__block_cache_bench` | PASS | 0.3 | 0.3 | 78.6 |  |
| build | `build__store__lsm_commit_probe_bench` | PASS | 0.3 | 0.3 | 78.6 |  |
| build | `build__store__lsm_concurrency_bench` | PASS | 0.3 | 0.3 | 78.7 |  |
| build | `build__store__memtable_bench` | PASS | 0.3 | 0.3 | 78.7 |  |
| build | `build__store__redb_comparative_bench` | PASS | 0.3 | 0.3 | 78.8 |  |
| build | `build__store__sstable_bench` | PASS | 0.3 | 0.3 | 78.4 |  |
| build | `build__store__wal_bench` | PASS | 0.3 | 0.3 | 78.6 |  |
| build | `build__sys__sys_bench` | PASS | 0.3 | 0.3 | 75.2 |  |
| build | `build__testkit__testkit_bench` | PASS | 0.3 | 0.3 | 76.2 |  |
| build | `build__text__text_bench` | PASS | 0.3 | 0.3 | 75.8 |  |
| build | `build__types__types_bench` | PASS | 0.3 | 0.3 | 74.4 |  |
| build | `build__vector__acorn_vs_post_filter` | PASS | 0.3 | 0.3 | 78.1 |  |
| build | `build__vector__audit_benchmarks` | PASS | 0.3 | 0.3 | 77.9 |  |
| build | `build__vector__contention_bench` | PASS | 0.3 | 0.3 | 78.0 |  |
| build | `build__vector__distance_bench` | PASS | 0.3 | 0.3 | 78.1 |  |
| build | `build__vector__distance_nan_impact_bench` | PASS | 0.3 | 0.3 | 77.9 |  |
| build | `build__vector__hnsw_bench` | PASS | 0.3 | 0.3 | 78.0 |  |
| build | `build__vector__hnsw_delete_search_bench` | PASS | 0.3 | 0.3 | 77.5 |  |
| build | `build__vector__overfetch_selectivity` | PASS | 0.3 | 0.3 | 77.7 |  |
| build | `build__vector__partial_rebuild_recall_bench` | PASS | 0.3 | 0.3 | 78.1 |  |
| build | `build__vector__sq8_bench` | PASS | 0.3 | 0.3 | 77.6 |  |
| check | `unsafe_inventar` | PASS | 0.2 | 0.0 | 0.0 | 369 unsafe in 4 Crates (Miri/ASan-Status siehe Abdeckungsmatrix): simd=335, sys=18, arch-tests=15, store=1 |
| check | `panic_flaeche` | PASS | 0.4 | 0.0 | 0.0 | 0 unwrap/expect/panic!/todo im Produktionscode (Slice-Indexierung: siehe clippy):  |
| check | `fmt` | PASS | 3.4 | 3.1 | 73.7 |  |
| check | `clippy` | PASS | 131.5 | 125.8 | 864.8 | alle 23 Crates ohne Clippy-Fehler (--no-deps) |
| check | `check_tooling` | PASS | 0.2 | 0.0 | 0.0 | cargo-deny, cargo-audit vorhanden |
| check | `deny` | PASS | 3.1 | 5.7 | 159.4 |  |
| check | `audit` | PASS | 1.8 | 1.0 | 114.5 |  |
| check | `fsync_syscall_check` | PASS | 76.5 | 0.0 | 0.0 | 11332 Sync-Syscalls, fsync/fdatasync-Median 4813.0 us (Wanduhrzeit, inklusive strace-Overhead) |
| stress | `stress__mvcc` | PASS | 22.7 | 38.3 | 106.4 | 141 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 6 Laeufe [nextest +fast-build] |
| stress | `stress__store` | FAIL | 2577.5 | 1557.0 | 1005.4 | 698 Tests, 0 rot, 10 flaky, 0 Hang/Timeout/Crash, 6 Laeufe [nextest +fast-build], Features ['fault-injection', 'legacy-wal-key', 'test-hooks |
| stress | `stress__vector` | PENDING | 0.0 | 0.0 | 0.0 |  |
| stress | `stress__simd` | PENDING | 0.0 | 0.0 | 0.0 |  |
| stress | `stress__graph` | PENDING | 0.0 | 0.0 | 0.0 |  |
| stress | `stress__sys` | PENDING | 0.0 | 0.0 | 0.0 |  |
| stress | `stress__engine` | PENDING | 0.0 | 0.0 | 0.0 |  |
| stress | `stress__arch-tests` | PENDING | 0.0 | 0.0 | 0.0 |  |
| stress | `stress__bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| stress | `stress__checkpoint` | PENDING | 0.0 | 0.0 | 0.0 |  |
| stress | `stress__cli` | PENDING | 0.0 | 0.0 | 0.0 |  |
| stress | `stress__contextra` | PENDING | 0.0 | 0.0 | 0.0 |  |
| stress | `stress__crypto` | PENDING | 0.0 | 0.0 | 0.0 |  |
| stress | `stress__e2e` | PENDING | 0.0 | 0.0 | 0.0 |  |
| stress | `stress__gui` | PENDING | 0.0 | 0.0 | 0.0 |  |
| stress | `stress__infer-http` | PENDING | 0.0 | 0.0 | 0.0 |  |
| stress | `stress__mcp` | PENDING | 0.0 | 0.0 | 0.0 |  |
| stress | `stress__ports` | PENDING | 0.0 | 0.0 | 0.0 |  |
| stress | `stress__rank` | PENDING | 0.0 | 0.0 | 0.0 |  |
| stress | `stress__sync` | PENDING | 0.0 | 0.0 | 0.0 |  |
| stress | `stress__testkit` | PENDING | 0.0 | 0.0 | 0.0 |  |
| stress | `stress__text` | PENDING | 0.0 | 0.0 | 0.0 |  |
| stress | `stress__types` | PENDING | 0.0 | 0.0 | 0.0 |  |
| bench | `bench__bench__competitive_kv` | PENDING | 0.0 | 0.0 | 0.0 |  |
| bench | `bench__checkpoint__checkpoint_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| bench | `bench__crypto__crypto_benchmarks` | PENDING | 0.0 | 0.0 | 0.0 |  |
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
