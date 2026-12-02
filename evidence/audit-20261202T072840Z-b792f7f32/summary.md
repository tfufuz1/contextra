# Contextra Audit und Messung

- Commit: `b792f7f32` (2026-12-02 00:35:33 +0100), Branch `main`, hinter origin: 0, ungespeicherte Aenderungen: True
- Start: 2026-12-02T07:28:40+00:00  Dauer: 0.0 min  Profil: `standard`
- Toolchain-Pin: `1.89.0`; Preflight: **PASS** (cargo 1.89.0 (c24e10642 2025-06-23) | Pin 1.89.0)
- Host: Linux-7.3.3-1-liquorix-amd64-x86_64-with-glibc2.41 | 8 CPUs | MemTotal:       10120436 kB
- Nutzer: freddy

## Gesamt

- **PASS**: 1
- **PENDING**: 154

Hinweis: Bei `befund_*`-Schritten bedeutet FAIL, dass der Befund **vorliegt**. `INFO` ist eine Messung oder ein Hinweis ohne Urteil.

## Rote und uebersprungene Schritte

| Schritt | Status | Sek | Detail | Log |
|---|---|---:|---|---|

## Alle Schritte

| Gruppe | Schritt | Status | Sek | CPU s | RSS MiB | Detail |
|---|---|---|---:|---:|---:|---|
| 0-basis | `toolchain_preflight` | PASS | 0.0 | 0.0 | 0.0 | cargo 1.89.0 (c24e10642 2025-06-23) \| Pin 1.89.0 |
| 0-basis | `toolchain_versionen` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 0-basis | `cargo_fetch` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 0-basis | `cargo_tree_duplicates` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 1-befunde | `befund_repo_huelle` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 1-befunde | `befund_cfg_features_undefiniert` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 1-befunde | `befund_default_members` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 1-befunde | `befund_maturity_claims` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 1-befunde | `befund_zufall_zeit` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 1-befunde | `befund_bench_inventar` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 1-befunde | `befund_daten_verdrahtung` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 1-befunde | `befund_profil` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 1-befunde | `inventar_loc` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 1-befunde | `unsafe_inventar` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 2-statisch | `fmt_check` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 2-statisch | `check_alle_targets` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 2-statisch | `check_no_default_features` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 2-statisch | `doc` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 2-statisch | `clippy__contextra` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 2-statisch | `clippy__contextra-arch-tests` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 2-statisch | `clippy__contextra-bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 2-statisch | `clippy__contextra-checkpoint` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 2-statisch | `clippy__contextra-crypto` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 2-statisch | `clippy__contextra-db` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 2-statisch | `clippy__contextra-engine` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 2-statisch | `clippy__contextra-graph` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 2-statisch | `clippy__contextra-mcp` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 2-statisch | `clippy__contextra-mvcc` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 2-statisch | `clippy__contextra-ports` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 2-statisch | `clippy__contextra-rank` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 2-statisch | `clippy__contextra-simd` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 2-statisch | `clippy__contextra-store` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 2-statisch | `clippy__contextra-sync` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 2-statisch | `clippy__contextra-sys` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 2-statisch | `clippy__contextra-testkit` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 2-statisch | `clippy__contextra-text` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 2-statisch | `clippy__contextra-types` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 2-statisch | `clippy__contextra-vector` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 2-statisch | `deny` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 2-statisch | `audit` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 2-statisch | `panic_flaeche_lib` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 3-tests | `test__contextra` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 3-tests | `test_doc__contextra` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 3-tests | `test__contextra-arch-tests` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 3-tests | `test_doc__contextra-arch-tests` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 3-tests | `test__contextra-bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 3-tests | `test_doc__contextra-bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 3-tests | `test__contextra-checkpoint` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 3-tests | `test_doc__contextra-checkpoint` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 3-tests | `test__contextra-crypto` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 3-tests | `test_doc__contextra-crypto` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 3-tests | `test__contextra-db` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 3-tests | `test_doc__contextra-db` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 3-tests | `test__contextra-engine` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 3-tests | `test_doc__contextra-engine` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 3-tests | `test__contextra-graph` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 3-tests | `test_doc__contextra-graph` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 3-tests | `test__contextra-mcp` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 3-tests | `test_doc__contextra-mcp` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 3-tests | `test__contextra-mvcc` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 3-tests | `test_doc__contextra-mvcc` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 3-tests | `test__contextra-ports` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 3-tests | `test_doc__contextra-ports` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 3-tests | `test__contextra-rank` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 3-tests | `test_doc__contextra-rank` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 3-tests | `test__contextra-simd` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 3-tests | `test_doc__contextra-simd` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 3-tests | `test__contextra-store` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 3-tests | `test_doc__contextra-store` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 3-tests | `test__contextra-sync` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 3-tests | `test_doc__contextra-sync` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 3-tests | `test__contextra-sys` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 3-tests | `test_doc__contextra-sys` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 3-tests | `test__contextra-testkit` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 3-tests | `test_doc__contextra-testkit` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 3-tests | `test__contextra-text` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 3-tests | `test_doc__contextra-text` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 3-tests | `test__contextra-types` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 3-tests | `test_doc__contextra-types` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 3-tests | `test__contextra-vector` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 3-tests | `test_doc__contextra-vector` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 4-messung | `messhygiene` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 4-messung | `bench_build` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 4-messung | `bench__contextra-bench__competitive_kv` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 4-messung | `bench__contextra-checkpoint__checkpoint_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 4-messung | `bench__contextra-crypto__crypto_benchmarks` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 4-messung | `bench__contextra-graph__csr_traversal_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 4-messung | `bench__contextra-graph__binary_edge_regression` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 4-messung | `bench__contextra-mvcc__mvcc_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 4-messung | `bench__contextra-rank__rank_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 4-messung | `bench__contextra-simd__simd_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 4-messung | `bench__contextra-store__sstable_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 4-messung | `bench__contextra-store__memtable_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 4-messung | `bench__contextra-store__wal_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 4-messung | `bench__contextra-store__lsm_concurrency_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 4-messung | `bench__contextra-store__lsm_commit_probe_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 4-messung | `bench__contextra-store__block_cache_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 4-messung | `bench__contextra-store__redb_comparative_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 4-messung | `bench__contextra-sys__sys_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 4-messung | `bench__contextra-testkit__testkit_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 4-messung | `bench__contextra-text__text_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 4-messung | `bench__contextra-types__types_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 4-messung | `bench__contextra-vector__distance_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 4-messung | `bench__contextra-vector__sq8_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 4-messung | `bench__contextra-vector__hnsw_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 4-messung | `bench__contextra-vector__hnsw_delete_search_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 4-messung | `bench__contextra-vector__audit_benchmarks` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 4-messung | `bench__contextra-vector__flush_threshold_amplification` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 4-messung | `bench__contextra-vector__partial_rebuild_recall_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 4-messung | `bench__contextra-vector__distance_nan_impact_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 4-messung | `bench__contextra-vector__acorn_vs_post_filter` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 4-messung | `bench__contextra-vector__overfetch_selectivity` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 4-messung | `bench__contextra-vector__filtered_search_selectivity_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 4-messung | `bench__contextra-vector__contention_bench` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 4-messung | `harness_build` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 4-messung | `harness_synthetic_genauigkeit` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 4-messung | `harness_ann_ci_gate` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 4-messung | `harness_ann__10000x128` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 4-messung | `harness_ann__100000x128` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 4-messung | `harness_dataset__de_mini` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 4-messung | `harness_scale__100000` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 5-tief | `fuzz__crypto__wal_hmac_chain_verify_fuzz` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 5-tief | `fuzz__db__rrf_fusion` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 5-tief | `fuzz__graph__fuzz_graph_persist` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 5-tief | `fuzz__mcp__fuzz_jsonrpc_parsing` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 5-tief | `fuzz__mcp__fuzz_prompt_injection_guard` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 5-tief | `fuzz__store__fuzz_compaction_interleave` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 5-tief | `fuzz__store__fuzz_manifest_load` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 5-tief | `fuzz__store__fuzz_memtable_concurrent` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 5-tief | `fuzz__store__fuzz_recovery_arbitrary_state` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 5-tief | `fuzz__store__fuzz_sstable_binary_search` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 5-tief | `fuzz__store__fuzz_sstable_block_footer` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 5-tief | `fuzz__store__fuzz_tenant_codec` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 5-tief | `fuzz__store__fuzz_wal_replay` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 5-tief | `fuzz__store__wal_mutation_chaos` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 5-tief | `fuzz__store__wal_roundtrip` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 5-tief | `fuzz__text__fuzz_bm25_tokenize` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 5-tief | `fuzz__text__fuzz_tokenizer_smoke` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 5-tief | `fuzz__vector__fuzz_hnsw_persistence` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 5-tief | `fuzz__vector__hnsw_insert_search` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 5-tief | `mutation` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 5-tief | `loom__crypto` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 5-tief | `loom__db` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 5-tief | `loom__engine` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 5-tief | `loom__mvcc` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 5-tief | `loom__store` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 5-tief | `loom__sync` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 5-tief | `loom__testkit` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 5-tief | `loom__vector` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 5-tief | `miri__simd` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 5-tief | `asan__simd` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 5-tief | `miri__sys` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 5-tief | `asan__sys` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 5-tief | `test_release_workspace` | PENDING | 0.0 | 0.0 | 0.0 |  |
| 5-tief | `coverage` | PENDING | 0.0 | 0.0 | 0.0 |  |
