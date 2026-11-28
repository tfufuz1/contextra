# Baseline (WP 0.1)

**Commit der Messung:** `14d1fe82b857c12bea0cf4c5b2261e3d00b6cd7b` (unveränderter Klon, `main`) · **Datum:** 2026-11-28

**Ergebnis: rot.** `build` grün; `clippy`, `deny` und `test` rot. Alle Blöcke unten sind wörtliche Zeilen aus den Läufen (Auswahl per Filter, nicht umformuliert).

## Umgebung

| Punkt | Wert |
| --- | --- |
| Toolchain | `rustc 1.89.0 (29483883e 2025-08-04)`, `cargo 1.89.0`, `clippy 0.1.89`, aus conda-forge (micromamba 2.3.0) |
| cargo-deny / ripgrep | `0.22.2` / aus conda-forge |
| Host | Linux 6.18.44-fc-v880, 2 CPUs, 7 GB RAM, Swap 0, Cloud-VM |
| Dateisystem | ext4 auf `/dev/vda` (virtuell) |
| Nutzer | root (uid 0), außer PA-01 |
| Abweichung | `CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_PROFILE_TEST_DEBUG=0`, `CARGO_INCREMENTAL=0` (Plattenplatz) |

Das ist **kein** validiertes Messmedium im Sinn von D-03. Aus diesem Lauf wird keine Durability- oder Latenzzahl zitiert; zeitabhängige Fehlschläge sind entsprechend vorsichtig zu lesen.

## Übersicht

| Kommando | Exit |
| --- | --- |
| `cargo build --workspace --locked` | 0 |
| `cargo clippy --workspace --all-targets --locked` | 101 |
| `cargo deny check` | 1 |
| `cargo test --workspace --locked --no-fail-fast` | 101 |

## build

```text
   Compiling contextra-testkit v0.1.0 (/home/claude/contextra/crates/contextra-testkit)
    Finished `dev` profile [unoptimized] target(s) in 1m 07s
EXIT=0 SECONDS=67
```

## clippy

Ohne `--keep-going` bricht der Lauf bei `contextra-crypto` ab:

```text
error: could not compile `contextra-crypto` (lib) due to 12 previous errors; 22 warnings emitted
EXIT=101 SECONDS=26
```

Zusätzlicher Lauf mit `--keep-going` (Crates oberhalb eines Fehlers werden nicht geprüft, die Liste ist also eine Untergrenze):

```text
error: could not compile `contextra-crypto` (lib) due to 12 previous errors; 22 warnings emitted
error: could not compile `contextra-vector` (lib) due to 271 previous errors; 25 warnings emitted
error: could not compile `contextra-graph` (lib) due to 95 previous errors; 5 warnings emitted
error: could not compile `contextra-text` (lib) due to 28 previous errors; 48 warnings emitted
error: could not compile `contextra-durable-fs` (bench "fs_bench") due to 6 previous errors
error: could not compile `contextra-durable-fs` (test "inv_crash_matrix") due to 14 previous errors
error: could not compile `contextra-durable-fs` (test "vfs_conformance") due to 9 previous errors
error: could not compile `contextra-durable-fs` (test "journal_crash_resume") due to 1 previous error
error: could not compile `contextra-durable-fs` (test "journal_property_tests") due to 29 previous errors
error: could not compile `contextra-rank` (test "rank_invariants") due to 21 previous errors; 2 warnings emitted
error: could not compile `contextra-text` (lib test) due to 125 previous errors; 76 warnings emitted
error: could not compile `contextra-graph` (lib test) due to 949 previous errors; 7 warnings emitted
error: could not compile `contextra-mvcc` (test "isolation_tests") due to 1 previous error
error: could not compile `contextra-crypto` (lib test) due to 20 previous errors; 30 warnings emitted
EXIT=101
```

## cargo deny

```text
error[unmaintained]: Bincode is unmaintained
   ├ ID: RUSTSEC-2025-0141
error[unsound]: Potential use-after-free due to lack of panic safety in `LruCache::pop()`
    ├ ID: RUSTSEC-2026-0253
error[unsound]: `AsyncFd::new` and related constructors violate I/O safety
    ├ ID: RUSTSEC-2026-0386
advisories FAILED, bans ok, licenses ok, sources ok
EXIT=1 SECONDS=2
```

## cargo test

Über alle `test result:`-Zeilen summiert (Rechnung per Skript, 539 Zeilen): **3045 passed, 71 failed, 19 ignored**.

**Abgebrochene Test-Binaries.** Vier Binaries wurden wegen Laufzeit per SIGTERM beendet (Debug-Build, 2 CPUs); ihre restlichen Tests haben **kein** Ergebnis. `csr_complexity_bench` manuell nach ca. 16 min, die anderen durch einen Wächter nach > 600 s:

```text
20:58:26 KILL nach 603s: target/debug/deps/hub_node_benchmark-4504e4ff6b4f0fa5
21:08:47 KILL nach 618s: target/debug/deps/ppr_alloc_test-08129094f95b1f49
21:22:08 KILL nach 608s: target/debug/deps/chaos_dropped_write-08f035afb2048f8f
```

### Fehlgeschlagene Tests (Zeilen `... FAILED`)

```text
test test_tdel_1_canary_bytes_erased_after_compaction ... FAILED
test open_compliance_profile_succeeds_without_license ... FAILED
test tests::test_drop_removes_all_data ... FAILED
test test_open_dimension_mismatch_fails ... FAILED
test test_hybrid_search_with_pathrag_strategy ... FAILED
test test_vector_deleted_process_killed_before_document_tombstone ... FAILED
test test_drop_collection_frees_storage ... FAILED
test test_drop_collection_removes_all_data ... FAILED
test test_supersedes_tombstone_retained_after_db_reopen ... FAILED
test test_pathrag_ignores_superseded_edges ... FAILED
test test_supersedes_triggers_edge_tombstone ... FAILED
test test_hybrid_search_with_query_recall_10k_selective ... FAILED
test test_search_with_filter_expr_recall_10k_selective ... FAILED
test test_unselective_filter_performance_regression ... FAILED
test test_txid_boundary_hardening ... FAILED
test test_tenant_drop_collection_invalidates_cache_and_clears_data ... FAILED
test test_add_edge_median_latency_10k_nodes_100k_edges ... FAILED
test tests::test_tools_list_returns_all_tools ... FAILED
test test_mcp_tool_registry_active_count_and_classification ... FAILED
test test_dispatch_tools_list ... FAILED
test test_e2e_stdio_demo_flow ... FAILED
test test_max_rpc_bytes_overflow_and_line_draining_stdio ... FAILED
test test_stdio_transport_stability ... FAILED
test test_slowloris_stdio_attack_simulation ... FAILED
test test_multiple_prng_seeds_u8_metrics ... FAILED
test test_sequential_dimensions_cosine_similarity_parts_u8 ... FAILED
test test_sequential_dimensions_dot_product_u8 ... FAILED
test test_unaligned_slice_windows_u8 ... FAILED
test test_u8_max_accumulation_without_overflow ... FAILED
test test_proptest_fixed_seed_u8 ... FAILED
test test_avx512_vnni_dpbusd_signed_unsigned_wrapping_semantics ... FAILED
test test_cosine_similarity_parts_u8_varying_vector_magnitudes ... FAILED
test test_u8_dot_product_large_range_values ... FAILED
test simd_vs_scalar_cosine_similarity_parts_u8 ... FAILED
test simd_vs_scalar_dot_product_u8 ... FAILED
test test_simd_remainder_boundary_lengths_u8 ... FAILED
test lsm::tests::commit_tests::test_system_pressure_wal_queue_backpressure_transition ... FAILED
test scanner::tests::test_open_snapshot_blocks_purge ... FAILED
test wal::tests::io_tests::test_wal_rotate_and_seal_readonly_guarantee ... FAILED
test test_crash_kill_durability ... FAILED
test differential_lsm_vs_redb ... FAILED
test differential_redb_under_memory_pressure_large_values ... FAILED
test test_e2e_erasure_lifecycle_and_canary_t_del_1 ... FAILED
test test_flush_durability_on_failure ... FAILED
test test_v1_sst_compatibility_fixture ... FAILED
test test_fsync_timeout_triggers_clean_rollback ... FAILED
test test_follower_timeout_chain_integrity ... FAILED
test scenario3_prevent_sstable_resurrection ... FAILED
test test_manifest_crash_scenario_b_unmanifested_sstable_skipped_and_preserved ... FAILED
test test_memtable_shard_for_monotonicity_and_prefix_distribution ... FAILED
test prop_model_based_mvcc_flush_simulation ... FAILED
test test_no_encryption_or_legacy_features ... FAILED
test test_no_test_hooks_in_release_api ... FAILED
test prop_model_based_lsm_simulation ... FAILED
test test_recovery_fd_exhaustion_regression ... FAILED
test test_file_descriptor_leak_on_repeated_open_close ... FAILED
test test_group_commit_hmac_chain_no_bifurcation ... FAILED
test test_observer_fail_open_timeout_and_latency_unaffected ... FAILED
test test_wal_recovery_linear_throughput_no_runtime_stall ... FAILED
test every_invariant_test_id_exists_or_is_pending ... FAILED
test diskann::tests::tests::test_diskann_corrupt_offset_out_of_bounds_no_panic ... FAILED
test diskann::tests::tests::test_diskann_exact_file_sizes_no_panic ... FAILED
test diskann::tests::tests::test_load_rejects_bad_magic ... FAILED
test diskann::tests::tests::test_load_rejects_sector_size_mismatch ... FAILED
test diskann::tests::tests::test_load_rejects_version_mismatch ... FAILED
test test_h7_diskann_corruption_and_fallback_policy ... FAILED
test test_corrupted_diskann_fail_fast_policy_returns_typed_error ... FAILED
test test_corrupted_diskann_use_hnsw_fallback_policy ... FAILED
test test_corrupted_mmap_file_handling ... FAILED
test test_concurrency_stress_inserts_and_searches ... FAILED
test test_edge_cases_and_tombstones ... FAILED
```

### Fehlgeschlagene Targets

```text
error: 51 targets failed:
    `-p contextra --test deletion_e2e`
    `-p contextra --test wiring_matrix`
    `-p contextra-db --lib`
    `-p contextra-db --test dimension_validation`
    `-p contextra-db --test graph_hybrid_search`
    `-p contextra-db --test split_brain_vector_orphan_test`
    `-p contextra-db --test sprint2_acid_tests`
    `-p contextra-db --test supersedes_cascading_tombstone_test`
    `-p contextra-db --test truncation_filter_recall_test`
    `-p contextra-db --test zettelkasten_links_test`
    `-p contextra-engine --test tenant_index_persistence_reload`
    `-p contextra-graph --test csr_benchmark`
    `-p contextra-graph --test csr_complexity_bench`
    `-p contextra-graph --test hub_node_benchmark`
    `-p contextra-graph --test ppr_alloc_test`
    `-p contextra-mcp --lib`
    `-p contextra-mcp --test campaign_j42_mcp_audit`
    `-p contextra-mcp --test dispatch_direct_tests`
    `-p contextra-mcp --test mcp_test`
    `-p contextra-simd --test differential_tests`
    `-p contextra-simd --test edge_cases_tests`
    `-p contextra-simd --test kernel_reference_tests`
    `-p contextra-simd --test quantized_and_mixed_precision_tests`
    `-p contextra-simd --test simd_cross_validation`
    `-p contextra-store --lib`
    `-p contextra-store --test chaos_dropped_write`
    `-p contextra-store --test crash_kill_durability`
    `-p contextra-store --test differential_redb`
    `-p contextra-store --test erasure_kernel_e2e`
    `-p contextra-store --test flush_durability`
    `-p contextra-store --test flush_mvcc_versions`
    `-p contextra-store --test fsync_timeout_rollback`
    `-p contextra-store --test group_commit_follower_timeout_chain`
    `-p contextra-store --test manifest_corruption`
    `-p contextra-store --test manifest_crash_no_resurrection`
    `-p contextra-store --test memtable_shard_prefix_distribution`
    `-p contextra-store --test model_based_mvcc_flush`
    `-p contextra-store --test no_encryption_feature`
    `-p contextra-store --test no_test_hooks_in_release_api`
    `-p contextra-store --test proptest_model_based`
    `-p contextra-store --test recovery_fd_exhaustion_regression`
    `-p contextra-store --test resource_leaks`
    `-p contextra-store --test wal_hmac_chain_ordering`
    `-p contextra-store --test wal_observer_integration`
    `-p contextra-store --test wal_recovery_runtime_stall`
    `-p contextra-testkit --test invariant_coverage`
    `-p contextra-vector --lib`
    `-p contextra-vector --test campaign_j24_test`
    `-p contextra-vector --test diskann_corruption_fallback_test`
    `-p contextra-vector --test quantize_persistence_audit`
    `-p contextra-vector --test recall_audit`
EXIT=101 SECONDS=6305
```

## `#[ignore]`-Tests (PA-19)

SPEC und Register sprechen von „den drei `#[ignore]`-Tests“, ohne sie zu benennen. Am Klon gibt es mehr Attribute:

```text
crates/contextra-db/tests/cross_domain_chaos_matrix_test.rs:199:#[ignore]
crates/contextra-db/tests/layer_bounds.rs:67:#[ignore]
crates/contextra-store/tests/amplification_benchmark.rs:101:#[ignore = "long-running benchmark"]
crates/contextra-store/tests/chaos_matrix.rs:140:#[ignore = "Ressourcenintensiver Chaos-Stresstest (Bitflip Infiltration + Crash Recovery). Ausfuehren mit: cargo test -p contextra-store --test chaos_m
crates/contextra-store/tests/chaos_matrix.rs:222:#[ignore = "Ressourcenintensiver voller Kombinatorik-Stresstest (alle Chaos-Achsen). Ausfuehren mit: cargo test -p contextra-store --test chaos_matrix 
crates/contextra-store/tests/chaos_matrix.rs:63:#[ignore = "Ressourcenintensiver Chaos-Stresstest (Task Massacre + Memory Pressure). Ausfuehren mit: cargo test -p contextra-store --test chaos_matrix t
crates/contextra-store/tests/crash_kill_durability.rs:101:#[ignore = "Invoked as subprocess by test_crash_kill_durability"]
crates/contextra-store/tests/wal_spec_pending.rs:111:#[ignore = "Pending production implementation of ADR-N12 (Cross-segment HMAC). Execute with: cargo test -p contextra-store --test wal_spec_pending 
crates/contextra-store/tests/wal_spec_pending.rs:159:#[ignore = "Pending production implementation of ADR-N12 (Periodic HWM checkpoint). Execute with: cargo test -p contextra-store --test wal_spec_pen
crates/contextra-store/tests/wal_spec_pending.rs:195:#[ignore = "Pending production implementation of ADR-N13 (Frame V4 header integrity). Execute with: cargo test -p contextra-store --test wal_spec_p
crates/contextra-store/tests/wal_spec_pending.rs:245:#[ignore = "Pending production implementation of ADR-N13 (Frame V4 clean torn tail policy). Execute with: cargo test -p contextra-store --test wal_
crates/contextra-store/tests/wal_spec_pending.rs:27:#[ignore = "Pending production implementation of ADR-N12 (HWM anchoring). Execute with: cargo test -p contextra-store --test wal_spec_pending -- --i
crates/contextra-store/tests/wal_spec_pending.rs:292:#[ignore = "Pending production implementation of ADR-N13 (Frame V4 backward compat rewrite). Execute with: cargo test -p contextra-store --test wal
crates/contextra-text/tests/alloc_profiler.rs:241:#[ignore = "manuelles Profiling-Harness, 10k Dokumente, nicht Teil des Gates"]
```

Ausgeführt wurden die beiden Store-Dateien (die drei Tests in `chaos_matrix.rs` sind vermutlich die gemeinten; das ist eine Annahme). Die übrigen wurden **nicht** ausgeführt.

```text
$ cargo test -p contextra-store --locked --test chaos_matrix -- --ignored --test-threads=1  (Timeout 240 s)
EXIT=0
test test_chaos_matrix_bitflip_and_crash_recovery ... ok
test test_chaos_matrix_full_combos ... ok
test test_chaos_matrix_task_massacre_and_memory_pressure ... ok
test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.24s
$ cargo test -p contextra-store --locked --test wal_spec_pending -- --ignored --test-threads=1  (Timeout 240 s)
EXIT=101
test spec_n12_cross_segment_hmac_chain_continuity ... FAILED
test spec_n12_manifest_periodic_hwm_checkpoint_verification ... ok
test spec_n12_wal_tail_truncation_detection_after_sstable_flush ... ok
test spec_n13_v2_v3_to_v4_transparent_migration_and_compatibility ... ok
test spec_n13_v4_clean_torn_tail_distinguished_from_middle_corrupted_header ... ok
test spec_n13_v4_frame_header_crc_bitflip_fails_hard_middle_entry ... FAILED
test result: FAILED. 4 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.12s
```

## PA-01 (Seal-Test als Nicht-Root)

Test-Binary aus dem Baseline-Lauf (Default-Features), ausgeführt mit `setpriv --reuid=65534 --regid=65534 --clear-groups`:

```text
thread 'wal::tests::io_tests::test_wal_rotate_and_seal_readonly_guarantee' panicked at crates/contextra-store/src/wal/tests/io_tests.rs:508:5:
Versiegeltes WAL-Segment MUSS read-only sein

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 233 filtered out; finished in 0.09s

EXIT=101
```

**Folge nach Anhang C:** rot auch als Nicht-Root ⇒ kein Root-Effekt, das Seal erzwingt keine Schreibsperre. Fix gehört in WP S1. Einschränkung: SPEC §6.5 nennt den Lauf mit `--features encryption-at-rest,legacy-wal-key`; ausgeführt wurde der Default-Feature-Stand.

## Erasure-Gates (Stand Baseline)

```text
crates/contextra-crypto/src/dek.rs:1: G-2: Baseline veraltet (1 erlaubt, 0 gefunden)
erasure gates: 487 Dateien, 1 Verstöße, 29 Altlasten in der Baseline
EXIT=1
```

