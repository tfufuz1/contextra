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

#[path = "../support/bestand.rs"]
mod bestand;
#[path = "../support/delta_applier.rs"]
mod delta_applier;
#[path = "../support/manifest_v3.rs"]
mod manifest_v3;
#[path = "../support/mod.rs"]
pub mod support;

mod b583_segment_loss;
mod blocking_util_pool_measurement;
mod budget_drift;
mod campaign_fuzzregress_memtable_concurrent;
mod campaign_j11_h3;
mod campaign_j11_memory_deletion;
mod campaign_j41_store;
mod cleanup_failed_count;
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
mod compaction_model;
mod compaction_noncontiguous_shadowing;
mod compaction_overlap_scan_and_tombstone;
mod compaction_sst_name_restart;
mod crash_kill_durability;
mod crash_prefix_enumeration;
mod crash_recovery;
mod csg2_format;
mod data_dir_inventory;
mod decoder_zaehler_grenzen;
mod determinism_injection_test;
mod docid_kv_engine;
mod durability_mode_feature_gate;
mod durable_pins;
mod encryption_test;
mod enospc_recovery;
mod erasure_active_manifest;
mod erasure_canary_matrix;
mod erasure_crash_phases;
mod erasure_kernel_e2e;
mod executor_starvation_test;
mod fault_injection_recovery;
mod flush_crash_simulation;
mod flush_durability;
mod flush_mvcc_versions;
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
mod memory_only_crash_semantics;
mod memtable_shard_distribution;
mod memtable_shard_prefix_distribution;
mod metrics_sink_test;
mod model_based_mvcc_flush;
mod no_direct_fs_in_production;
mod no_encryption_feature;
mod no_test_hooks_in_release_api;
mod no_untracked_spawn;
mod open_preflight_race;
mod pa24_document_anomaly;
mod proptest_sstable_zero_copy_block_decode;
mod read_path_audit;
mod record_versiegelt;
mod recovery_pending_delete_ordering;
mod recovery_salt_dirlock;
mod rollback_fail_closed;
mod scan_limits_and_ranges;
mod scan_prefix_blocks;
mod scan_seek_and_lock_release;
mod schluesselregister;
mod sealed_read_path;
mod seq_high_water_reopen;
mod source_record;
mod sstable_audit;
mod sstable_block_bloom_fpr;
mod sstable_format_v2_compat;
mod sstable_format_v3_to_v4_compat;
mod sstable_format_v5_bloom_hash;
mod sstable_format_v7_trailer;
mod st_befunde;
mod tenant_codec_properties;
mod tenant_scoped_storage;
mod test_wp02_flush_mvcc_bug;
mod tmp_file_naming_determinism;
mod tmpfs_klasse;
mod toctou_put_if_absent;
mod tombstone_scan;
mod v0_red_store;
mod vector_kv;
mod vfs_sstable_recovery_lifecycle;
mod vfs_write_private;
mod wal_boundary_and_mutation_hardening;
mod wal_crash_tail;
mod wal_fuzzing;
mod wal_header_lost;
mod wal_mfw5_v0_red;
mod wal_repair;
mod wal_reserve;
mod wal_robustness;
mod wal_sync_wahl;
mod wal_systematic_crash;
mod wal_truncate_ordering;
mod wps_erase_segments;
mod wps_flush_delta;
mod wps_segment_lifecycle;
mod wps_wal_hot_path;

mod backpressure;
mod input_limits;
mod loeschfrist;
