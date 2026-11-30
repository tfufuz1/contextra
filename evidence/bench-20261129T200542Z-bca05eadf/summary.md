# Contextra Benchmark und Belastungstest

- Commit `bca05eadf` (2026-11-29 20:24:48 +0100), Branch `main`, ungespeicherte Aenderungen: False, Cargo.lock `cc2d9110e1c7`, reproduzierbar: ja
- Start 2026-11-29T20:05:42+00:00, Dauer 39.6 min, Profil `standard`, Wiederholungen je Bench 3 (adaptiv bis 5 bei CV > 30 %)
- Host: Linux-7.3.3-1-liquorix-amd64-x86_64-with-glibc2.41 | 8 CPUs | 9 GiB RAM
- CPU: AMD Ryzen 5 3500U with Radeon Vega Mobile Gfx
- Toolchain: rustc 1.89.0 (29483883e 2025-08-04)
- Messverzeichnis: `/home/freddy/Projekte/contextra/evidence/bench-20261129T200542Z-bca05eadf/tmp`, fsync wirksam: True
- native: False, Overflow-Checks aus: False, tune: False

## Gesamt

- **FAIL**: 7
- **PENDING**: 106
- **PASS**: 39

**MESSUNG UNGUELTIG ODER EINGESCHRAENKT:**
- Umgebung: Swap in Benutzung (525 MiB; --tune versucht swapoff, sonst `sudo swapoff -a`)
- Gate blockiert: bench/harness wurden uebersprungen

**Warnungen zur Messumgebung:**
- Swap in Benutzung (525 MiB; --tune versucht swapoff, sonst `sudo swapoff -a`)
- RLIMIT_MEMLOCK hard=8192 KiB: mlock(FailClosed) in sys_bench/Compliance-Profil scheitert wahrscheinlich (limits.conf / `ulimit -Hl unlimited`)

## Rote Schritte, Abbrueche und Luecken

| Schritt | Status | Sek | Detail | Log |
|---|---|---|---|---|
| `messumgebung` | FAIL | 2.1 | Messumgebung ungueltig, bench/harness werden uebersprungen: Swap in Benutzung (525 MiB; --tune versucht swapoff, sonst `sudo swapoff -a`) \| Abhilfe: --tune (root/sudo), Host beruhigen, oder --allow-dirty-env (Ergebnisse UNGUELTIG) | `logs/004_messumgebung.log` |
| `build__vector__filtered_search_selectivity_bench` | FAIL | 13.8 | error[E0277]: the trait bound `contextra_ports::DocId: From<contextra_vector::DocId>` is not satisfied \| error[E0277]: the trait bound `contextra_ports::DocId: From<contextra_vector::DocId>` is not satisfied \| error: could not compile `contextra-vector` (bench "filtered_search_selectivity_bench") du | `logs/030_build__vector__filtered_search_selectivity_bench.log` |
| `fmt` | FAIL | 6.7 | rc=1 | `logs/039_fmt.log` |
| `clippy` | FAIL | 82.5 | error: use of deprecated tuple variant `contextra_types::ContextraError::GraphRepairFailed`: Indexspezifische Fehler gehören in das Crate contextra-vector \| error: duplicated attribute \| error: empty line after doc comment | `logs/040_clippy.log` |
| `deny` | FAIL | 1.9 | error[unmaintained]: Bincode is unmaintained \| error[vulnerability]: Scalar Multiplication Arithmetic Bug in AVX-512 Backend \| error[unmaintained]: fxhash - no longer maintained | `logs/042_deny.log` |
| `audit` | FAIL | 2.4 | error: 1 vulnerability found! | `logs/043_audit.log` |
| `fsync_syscall_check` | FAIL | 3.7 | KEIN fsync/fdatasync-Syscall im Always-Sync-Pfad: echter Durability-Defekt (P0), nicht nur Medium | `logs/044_fsync_syscall_check.log` |

## Alle Schritte

| Gruppe | Schritt | Status | Sek | CPU s | RSS MiB | Detail |
|---|---|---|---|---|---|---|
| setup | `system_deps` | PASS | 0.0 | 0.0 | 0.0 | cc, git, curl, make vorhanden |
| setup | `rust_toolchain` | PASS | 0.8 | 0.0 | 0.0 | cargo 1.89.0 (c24e10642 2025-06-23) \| Pin 1.89.0 |
| setup | `workspace_metadata` | PASS | 0.1 | 0.0 | 0.0 | 20 Workspace-Crates, 20 ausgewaehlt, target=/home/freddy/Projekte/contextra/target |
| setup | `cargo_fetch` | PASS | 0.7 | 0.0 | 0.0 | Abhaengigkeiten geladen |
| setup | `messumgebung` | FAIL | 2.1 | 0.0 | 0.0 | Messumgebung ungueltig, bench/harness werden uebersprungen: Swap in Benutzung (525 MiB; --tune versucht swapoff, sonst `sudo swapoff -a`) \|  |
| build | `build__bench__competitive_kv` | PASS | 305.4 | 912.3 | 3029.0 |  |
| build | `build__checkpoint__checkpoint_bench` | PASS | 86.9 | 102.1 | 692.8 |  |
| build | `build__crypto__crypto_benchmarks` | PASS | 76.3 | 92.6 | 785.3 |  |
| build | `build__crypto__deletion_proof_latency_bench` | PASS | 54.1 | 52.7 | 579.1 |  |
| build | `build__durable-fs__fs_bench` | PASS | 61.6 | 59.8 | 537.2 |  |
| build | `build__graph__binary_edge_regression` | PASS | 69.6 | 72.8 | 579.1 |  |
| build | `build__graph__csr_traversal_bench` | PASS | 47.3 | 45.7 | 619.0 |  |
| build | `build__mvcc__mvcc_bench` | PASS | 66.9 | 70.0 | 571.5 |  |
| build | `build__rank__rank_bench` | PASS | 49.1 | 51.9 | 511.9 |  |
| build | `build__simd__simd_bench` | PASS | 0.3 | 0.3 | 57.7 |  |
| build | `build__store__block_cache_bench` | PASS | 117.1 | 215.5 | 1368.8 |  |
| build | `build__store__lsm_commit_probe_bench` | PASS | 94.2 | 91.2 | 942.8 |  |
| build | `build__store__lsm_concurrency_bench` | PASS | 96.7 | 93.8 | 903.9 |  |
| build | `build__store__memtable_bench` | PASS | 50.5 | 48.4 | 616.5 |  |
| build | `build__store__redb_comparative_bench` | PASS | 111.2 | 107.9 | 1054.0 |  |
| build | `build__store__sstable_bench` | PASS | 59.0 | 56.8 | 679.3 |  |
| build | `build__store__wal_bench` | PASS | 59.2 | 57.4 | 728.9 |  |
| build | `build__sys__sys_bench` | PASS | 77.0 | 115.0 | 857.8 |  |
| build | `build__testkit__testkit_bench` | PASS | 35.1 | 33.9 | 512.1 |  |
| build | `build__text__text_bench` | PASS | 52.9 | 50.0 | 600.7 |  |
| build | `build__types__types_bench` | PASS | 34.2 | 32.1 | 433.5 |  |
| build | `build__vector__acorn_vs_post_filter` | PASS | 60.2 | 60.9 | 521.0 |  |
| build | `build__vector__audit_benchmarks` | PASS | 18.7 | 18.2 | 408.0 |  |
| build | `build__vector__distance_bench` | PASS | 42.6 | 40.8 | 559.6 |  |
| build | `build__vector__distance_nan_impact_bench` | PASS | 49.1 | 48.8 | 493.9 |  |
| build | `build__vector__filtered_search_selectivity_bench` | FAIL | 13.8 | 13.7 | 416.2 | error[E0277]: the trait bound `contextra_ports::DocId: From<contextra_vector::DocId>` is not satisfied \| error[E0277]: the trait bound `cont |
| build | `build__vector__flush_threshold_amplification` | PASS | 10.1 | 10.0 | 288.8 |  |
| build | `build__vector__hnsw_bench` | PASS | 52.1 | 52.0 | 578.1 |  |
| build | `build__vector__hnsw_delete_search_bench` | PASS | 53.3 | 53.0 | 577.6 |  |
| build | `build__vector__overfetch_selectivity` | PASS | 51.3 | 51.0 | 573.5 |  |
| build | `build__vector__partial_rebuild_recall_bench` | PASS | 67.6 | 67.4 | 618.7 |  |
| build | `build__vector__sq8_bench` | PASS | 47.7 | 47.5 | 542.4 |  |
| check | `unsafe_inventar` | PASS | 0.5 | 0.0 | 0.0 | 294 unsafe in 3 Crates (alle erhalten Miri/ASan): simd=269, sys=24, store=1 |
| check | `panic_flaeche` | PASS | 0.7 | 0.0 | 0.0 | 2529 unwrap/expect/panic!/todo in Nicht-Test-Code: store=1255, graph=584, engine=445, checkpoint=79, vector=79, types=68, mcp=10, text=7 |
| check | `fmt` | FAIL | 6.7 | 6.5 | 79.5 | rc=1 |
| check | `clippy` | FAIL | 82.5 | 529.3 | 2043.6 | error: use of deprecated tuple variant `contextra_types::ContextraError::GraphRepairFailed`: Indexspezifische Fehler gehören in das Crate co |
| check | `check_tooling` | PASS | 0.2 | 0.0 | 0.0 | cargo-deny, cargo-audit vorhanden |
| check | `deny` | FAIL | 1.9 | 2.7 | 143.1 | error[unmaintained]: Bincode is unmaintained \| error[vulnerability]: Scalar Multiplication Arithmetic Bug in AVX-512 Backend \| error[unmaint |
| check | `audit` | FAIL | 2.4 | 1.1 | 91.1 | error: 1 vulnerability found! |
| check | `fsync_syscall_check` | FAIL | 3.7 | 0.0 | 0.0 | KEIN fsync/fdatasync-Syscall im Always-Sync-Pfad: echter Durability-Defekt (P0), nicht nur Medium |
| stress | `stress__mvcc` | PASS | 202.8 | 1047.6 | 2358.4 | 129 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 7 Laeufe |
| stress | `stress__store` | PENDING | 0.0 | 0.0 | 0.0 |  |
| stress | `stress__vector` | PENDING | 0.0 | 0.0 | 0.0 |  |
| stress | `stress__simd` | PENDING | 0.0 | 0.0 | 0.0 |  |
| stress | `stress__graph` | PENDING | 0.0 | 0.0 | 0.0 |  |
| stress | `stress__sys` | PENDING | 0.0 | 0.0 | 0.0 |  |
| stress | `stress__db` | PENDING | 0.0 | 0.0 | 0.0 |  |
| stress | `stress__engine` | PENDING | 0.0 | 0.0 | 0.0 |  |
| stress | `stress__bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| stress | `stress__checkpoint` | PENDING | 0.0 | 0.0 | 0.0 |  |
| stress | `stress__contextra` | PENDING | 0.0 | 0.0 | 0.0 |  |
| stress | `stress__crypto` | PENDING | 0.0 | 0.0 | 0.0 |  |
| stress | `stress__durable-fs` | PENDING | 0.0 | 0.0 | 0.0 |  |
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
| bench | `bench__crypto__deletion_proof_latency_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| bench | `bench__durable-fs__fs_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| bench | `bench__graph__binary_edge_regression` | PENDING | 0.0 | 0.0 | 0.0 |  |
| bench | `bench__graph__csr_traversal_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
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
| bench | `bench__vector__distance_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| bench | `bench__vector__distance_nan_impact_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| bench | `bench__vector__filtered_search_selectivity_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| bench | `bench__vector__flush_threshold_amplification` | PENDING | 0.0 | 0.0 | 0.0 |  |
| bench | `bench__vector__hnsw_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| bench | `bench__vector__hnsw_delete_search_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| bench | `bench__vector__overfetch_selectivity` | PENDING | 0.0 | 0.0 | 0.0 |  |
| bench | `bench__vector__partial_rebuild_recall_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| bench | `bench__vector__sq8_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| harness | `harness_build` | PENDING | 0.0 | 0.0 | 0.0 |  |
| harness | `harness_cli_probe` | PENDING | 0.0 | 0.0 | 0.0 |  |
| harness | `harness_synthetisch` | PENDING | 0.0 | 0.0 | 0.0 |  |
| harness | `harness_ann_synthetisch` | PENDING | 0.0 | 0.0 | 0.0 |  |
| harness | `harness_scale__10000` | PENDING | 0.0 | 0.0 | 0.0 |  |
| harness | `harness_scale__20000x768` | PENDING | 0.0 | 0.0 | 0.0 |  |
| harness | `harness_scale__100000` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `loom__crypto` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `loom__engine` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `loom__graph` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `loom__mvcc` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `loom__store` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `loom__sync` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `loom__testkit` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `loom__vector` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `nightly_tooling` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `miri__simd__sb` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `miri__simd__tb` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `san__asan__simd` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `miri__store__sb` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `miri__store__tb` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `miri__store__seeds__campaign_fuzzregress_memtable_concurrent` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `miri__store__seeds__group_commit_flush_race` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `miri__store__seeds__wal_hmac_rollback_race` | PENDING | 0.0 | 0.0 | 0.0 |  |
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
| deep | `fuzz__crypto__deletion_proof_tamper` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `fuzz__crypto__deletion_proof_verify_external_fuzz` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `fuzz__crypto__wal_hmac_chain_verify_fuzz` | PENDING | 0.0 | 0.0 | 0.0 |  |
| deep | `fuzz__db__rrf_fusion` | PENDING | 0.0 | 0.0 | 0.0 |  |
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
