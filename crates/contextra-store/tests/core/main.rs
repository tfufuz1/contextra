// Testcode: gleicher Lint-Satz wie `src/lib.rs` unter `cfg_attr(test, …)`;
// Produktionscode bleibt durch die Workspace-Lints (`R-1`) panikfrei.
#![allow(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::cast_possible_truncation,
    clippy::cast_sign_loss
)]
// Harness binary `core` — consolidated integration tests (WP-B1 / DEC-23).
#![cfg(not(contextra_loom))]
#![allow(dead_code, unused_imports)]

#[path = "../support/mod.rs"]
pub mod support;

mod adaptive_compaction_determinism;
mod adaptive_compaction_regression;
mod adaptive_compaction_tombstone;
mod blocking_util_pool_measurement;
mod budget_drift;
mod campaign_fuzzregress_memtable_concurrent;
mod campaign_j11_h3;
mod campaign_j11_memory_deletion;
mod campaign_j21_hypotheses;
mod campaign_j41_store;
mod commit_cancel_chain_consistency;
mod commit_cancellation_atomicity;
mod commit_core_cancel_safety;
mod commit_flusher_window_single_writer;
mod commit_linger_wp_s10;
mod commit_paths_equivalence;
mod commit_read_lock_concurrency;
#[cfg(feature = "test-hooks")]
mod compaction_contiguous_selection;
mod compaction_correctness_and_pinning;
mod compaction_io_rate_limit;
mod compaction_key_range_selection;
mod compaction_merge_operator;
mod compaction_noncontiguous_shadowing;
mod compaction_overlap_scan_and_tombstone;
mod compaction_sst_name_restart;
mod crash_kill_durability;
mod crash_prefix_enumeration;
mod crash_recovery;
mod determinism_injection_test;
mod docid_128_kv_engine;
mod durability_mode_feature_gate;
mod durable_pins;
mod encryption_test;
mod erasure_canary_matrix;
mod erasure_crash_phases;
mod erasure_kernel_e2e;
mod executor_starvation_test;
mod fault_injection_recovery;
mod filename_uniqueness_test;
mod flush_crash_simulation;
mod flush_durability;
mod flush_mvcc_versions;
#[cfg(feature = "test-hooks")]
mod flush_recovery_lifecycle;
mod flush_threshold_boundary;
mod format_golden_compat;
mod fsync_syscall_verification;
mod group_commit_leader_cancel_chain;
mod group_commit_stress;
mod io_seam_temp_names;
mod lazy_scan_merge;
mod lsm_lifecycle;
mod lsm_robustness_fixes;
mod lsm_storage_merge_operator;
mod manifest_compaction_audit;
mod manifest_corruption;
mod manifest_crash_no_resurrection;
mod manifest_replace_rank_compat;
mod memory_only_crash_semantics;
mod memtable_shard_distribution;
mod memtable_shard_prefix_distribution;
mod metrics_sink_test;
mod model_based_mvcc_flush;
mod no_direct_fs_in_production;
mod no_encryption_feature;
mod no_test_hooks_in_release_api;
mod no_untracked_spawn;
mod observer_blocking_failopen;
mod observer_deadline_no_runtime_block;
mod pa24_document_anomaly;
mod proptest_sstable_zero_copy_block_decode;
mod read_path_audit;
mod recovery_pending_delete_ordering;
mod recovery_salt_dirlock;
mod replay_accepts_seq_gaps;
mod rollback_fail_closed;
mod rollback_sstables;
mod scan_limits_and_ranges;
mod scan_seek_and_lock_release;
mod sealed_read_path;
mod seq_high_water_reopen;
#[cfg(feature = "test-hooks")]
mod spec_invariants_agents_sec4;
mod ssi_tracked_read_seq_clamp;
mod ssi_tracked_reads_via_trait;
mod ssi_unbounded_snapshot_seq;
mod ssi_write_skew_integration;
mod sstable_audit;
mod sstable_block_bloom_fpr;
mod sstable_format_v2_compat;
mod sstable_format_v3_to_v4_compat;
mod sstable_format_v5_bloom_hash;
mod tenant_codec_properties;
mod tenant_scoped_storage;
mod test_wp02_flush_mvcc_bug;
mod tmp_file_naming_determinism;
mod toctou_put_if_absent;
mod tombstone_scan;
mod vfs_sstable_recovery_lifecycle;
mod wal_backpressure;
mod wal_boundary_and_mutation_hardening;
mod wal_frame_limits;
mod wal_fuzzing;
mod wal_hmac_binding_attack_tests;
mod wal_hmac_chain_ordering;
mod wal_key_file_permissions;
#[cfg(feature = "test-hooks")]
mod wal_key_lifecycle;
#[cfg(all(feature = "test-hooks", feature = "legacy-wal-key"))]
mod wal_legacy_key_migration_store;
mod wal_mfw5_v0_red;
mod wal_no_hmac_replay;
mod wal_observer;
mod wal_observer_contract;
mod wal_observer_integration;
mod wal_observer_test;
mod wal_open_heal;
mod wal_replay_parity;
mod wal_robustness;
mod wal_spec_pending;
mod wal_systematic_crash;
mod wal_truncate_ordering;
mod wal_v4_format_and_modes;
