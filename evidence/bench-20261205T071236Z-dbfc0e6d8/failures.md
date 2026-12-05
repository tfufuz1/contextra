# Fehlerauszuege (letzte 200 Zeilen je nicht gruenem Schritt)

## `stress__mvcc` - FAIL

142 Tests, 1 rot, 0 flaky, 0 Hang/Timeout/Crash, 7 Laeufe [nextest]

```
        PASS [   0.020s] (125/141) contextra-mvcc::integration tx_buffer_kv::reap_removes_key_tracking
        PASS [   0.086s] (126/141) contextra-mvcc::integration ssi_metrics_observability::test_ssi_metrics_observability_hot_swap_consistency
        PASS [   0.099s] (127/141) contextra-mvcc::integration ssi_hardening::test_prune_through_mechanics
        PASS [   0.053s] (128/141) contextra-mvcc::integration tx_buffer_kv::no_budget_or_key_drift
        PASS [   0.081s] (129/141) contextra-mvcc::integration ssi_metrics_observability::test_ssi_metrics_observability_threshold_and_coarsening
        PASS [   0.038s] (130/141) contextra-mvcc::loom_snapshot_registry normal_tests::test_concurrent_snapshot_registry_stress
        PASS [   0.092s] (131/141) contextra-mvcc::integration ssi_sentinel_guard_tests::test_ssi_prune_through_rejects_sentinel_and_tombstone
        PASS [   0.054s] (132/141) contextra-mvcc::integration visibility_proptest::prop_mvcc_visibility_explicit_boundary_cases
        PASS [   0.092s] (133/141) contextra-mvcc::integration ssi_write_skew::test_storage_independent_anti_dependency_cycle_detection
        PASS [   0.094s] (134/141) contextra-mvcc::integration ssi_write_skew::test_disjoint_read_write_sets_succeed
        PASS [   0.084s] (135/141) contextra-mvcc::integration tx_buffer_kv::budget_rejection_leaves_no_key_tracking
        PASS [   0.086s] (136/141) contextra-mvcc::integration visibility_proptest::prop_mvcc_visibility_matches_reference_10k
        PASS [   0.183s] (137/141) contextra-mvcc::integration ssi_coarsening_proptest::prop_ssi_coarsening_zero_false_negatives
        PASS [   0.220s] (138/141) contextra-mvcc::integration ssi_forget_oracle::no_false_negative_after_overwrite_and_forget
        PASS [   0.215s] (139/141) contextra-mvcc::integration ssi_hardening::test_validate_and_record_atomicity
        PASS [   1.222s] (140/141) contextra-mvcc snapshot::tests::test_tst_mvcc_08_registration_id_monotonic_and_unique_1m
        PASS [   4.873s] (141/141) contextra-mvcc::integration ssi_forget_and_bounds::committed_writes_bounded
────────────
     Summary [   5.072s] 141 tests run: 141 passed, 1 skipped

##### ign: cargo nextest run --release -p contextra-mvcc --locked --no-fail-fast --retries 0 --color never --status-level pass --no-tests pass --lib --test loom_snapshot_registry --test integration --run-ignored all --test-threads 1
    Finished `release` profile [optimized] target(s) in 0.21s
────────────
 Nextest run ID 84d0a5d3-e59e-4d2f-9944-fbf905db694b with nextest profile: default
    Starting 142 tests across 3 binaries
        PASS [   0.008s] (  1/142) contextra-mvcc seq_log::tests::test_seq_log_entry_is_visible_o1
        PASS [   0.008s] (  2/142) contextra-mvcc seq_log::tests::test_sequence_log_changes_since
        PASS [   0.007s] (  3/142) contextra-mvcc seq_log::tests::test_sequence_log_compact
        PASS [   0.007s] (  4/142) contextra-mvcc seq_log::tests::test_sequence_log_edge_cases
        PASS [   0.009s] (  5/142) contextra-mvcc seq_log::tests::test_sequence_log_insert_delete_visibility
        PASS [   0.007s] (  6/142) contextra-mvcc seq_log::tests::test_sequence_log_pin_ttl_and_expiration
        PASS [   0.008s] (  7/142) contextra-mvcc seq_log::tests::test_sequence_log_pin_ttl_custom_duration
        PASS [   0.010s] (  8/142) contextra-mvcc seq_log::tests::test_sequence_log_pinning_and_retention
        PASS [   0.009s] (  9/142) contextra-mvcc seq_log::tests::test_sequence_log_reinsert_after_delete
        PASS [   0.009s] ( 10/142) contextra-mvcc seq_log::tests::test_sequence_log_tombstones_and_updates_follow_same_law
        PASS [   0.009s] ( 11/142) contextra-mvcc seq_log::tests::test_sequence_log_zero_panic_time_arithmetic
        PASS [   0.009s] ( 12/142) contextra-mvcc snapshot::tests::test_double_registration_and_sequential_drop
        PASS [   0.008s] ( 13/142) contextra-mvcc snapshot::tests::test_min_read_snapshot_and_min_for_compaction_and_tenant_revoke
        PASS [   0.007s] ( 14/142) contextra-mvcc snapshot::tests::test_multiple_snapshots_min_calc
        PASS [   0.009s] ( 15/142) contextra-mvcc snapshot::tests::test_pin_unpin
        PASS [   0.021s] ( 16/142) contextra-mvcc snapshot::tests::test_prop_snapshot_pin_unpin_interleaving
        PASS [   0.031s] ( 17/142) contextra-mvcc snapshot::tests::test_prop_snapshot_register_unregister_stress
        PASS [   0.022s] ( 18/142) contextra-mvcc snapshot::tests::test_prop_snapshot_registry_min_active
        PASS [   0.014s] ( 19/142) contextra-mvcc snapshot::tests::test_prop_tst_mvcc_02_double_release_and_state_machine
        PASS [   0.007s] ( 20/142) contextra-mvcc snapshot::tests::test_ref_counting
        PASS [   0.009s] ( 21/142) contextra-mvcc snapshot::tests::test_seq_no_tombstone_masking
        PASS [   0.008s] ( 22/142) contextra-mvcc snapshot::tests::test_snapshot_panic_free_safety
        PASS [   0.008s] ( 23/142) contextra-mvcc snapshot::tests::test_snapshot_registry_basic
        PASS [   0.008s] ( 24/142) contextra-mvcc snapshot::tests::test_snapshot_registry_reap_expired_pins
        PASS [   0.008s] ( 25/142) contextra-mvcc snapshot::tests::test_snapshot_registry_try_register_capacity_limit
        PASS [   0.009s] ( 26/142) contextra-mvcc snapshot::tests::test_tenant_isolation_revocation_guarantee
        PASS [   0.008s] ( 27/142) contextra-mvcc snapshot::tests::test_tst_mvcc_01_b_m1_revoke_then_drop_preserves_other_tenant
        PASS [   0.010s] ( 28/142) contextra-mvcc snapshot::tests::test_tst_mvcc_03_unpin_only_removes_pins_oldest_first
        PASS [   0.007s] ( 29/142) contextra-mvcc snapshot::tests::test_tst_mvcc_04_revoke_covering_report_pins_guards_and_tenantless
        PASS [   0.009s] ( 30/142) contextra-mvcc snapshot::tests::test_tst_mvcc_05_guard_is_revoked_on_revoke_and_reap
        PASS [   0.008s] ( 31/142) contextra-mvcc snapshot::tests::test_tst_mvcc_06_reap_expired_policy_and_sorting
        PASS [   0.007s] ( 32/142) contextra-mvcc snapshot::tests::test_tst_mvcc_07_blockers_up_to_limit_and_order
        PASS [   1.206s] ( 33/142) contextra-mvcc snapshot::tests::test_tst_mvcc_08_registration_id_monotonic_and_unique_1m
        PASS [   0.010s] ( 34/142) contextra-mvcc snapshot::tests::test_tst_mvcc_09_concurrent_register_drop_revoke_reap
        PASS [   0.007s] ( 35/142) contextra-mvcc snapshot::tests::test_unpin_unknown_seq_no_does_not_panic
        PASS [   0.008s] ( 36/142) contextra-mvcc ssi::tests::forget_range_keeps_older_commit_of_same_key
        PASS [   0.008s] ( 37/142) contextra-mvcc ssi::tests::m1_prune_bound_must_come_from_min_for_compaction
        PASS [   0.008s] ( 38/142) contextra-mvcc ssi::tests::m2_forget_after_merge_keeps_older_conflict
        PASS [   0.008s] ( 39/142) contextra-mvcc ssi::tests::m3_insert_into_coarsened_bucket_is_pruned_with_it
        PASS [   0.011s] ( 40/142) contextra-mvcc ssi::tests::m4_forget_does_not_scan_history
        PASS [   0.009s] ( 41/142) contextra-mvcc ssi::tests::m5_point_validation_does_not_scan_history
        FAIL [   0.007s] ( 42/142) contextra-mvcc ssi::tests::m7_full_register_does_not_reject_disjoint_transactions
  stdout ───

    running 1 test
    test ssi::tests::m7_full_register_does_not_reject_disjoint_transactions ... FAILED

    failures:

    failures:
        ssi::tests::m7_full_register_does_not_reject_disjoint_transactions

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 68 filtered out; finished in 0.00s

  stderr ───

    thread 'ssi::tests::m7_full_register_does_not_reject_disjoint_transactions' panicked at crates/contextra-mvcc/src/ssi.rs:1068:9:
    assertion failed: validator.tracked_commit_keys() <= 8
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.007s] ( 43/142) contextra-mvcc ssi::tests::out_of_order_record_keeps_newest_commit_seq
        PASS [   0.008s] ( 44/142) contextra-mvcc ssi::tests::registration_rolls_back_on_panic_and_persists_on_confirm
        PASS [   0.008s] ( 45/142) contextra-mvcc ssi::tests::test_read_set_basic
        PASS [   0.007s] ( 46/142) contextra-mvcc ssi::tests::test_validator_batch_commit_keys
        PASS [   0.009s] ( 47/142) contextra-mvcc ssi::tests::test_validator_conflict_detected
        PASS [   0.008s] ( 48/142) contextra-mvcc ssi::tests::test_validator_no_conflict
        PASS [   0.009s] ( 49/142) contextra-mvcc ssi::tests::test_validator_with_sequence_log
        PASS [   0.017s] ( 50/142) contextra-mvcc tx_buffer::tests::test_concurrent_stage_no_data_loss
        PASS [   0.007s] ( 51/142) contextra-mvcc tx_buffer::tests::test_has_tx_concurrent
        PASS [   0.008s] ( 52/142) contextra-mvcc tx_buffer::tests::test_index_op_helpers
        PASS [   0.007s] ( 53/142) contextra-mvcc tx_buffer::tests::test_is_key_staged_for_tx_semantics
        PASS [   0.023s] ( 54/142) contextra-mvcc tx_buffer::tests::test_prop_tx_buffer_isolation
        PASS [   0.020s] ( 55/142) contextra-mvcc tx_buffer::tests::test_prop_tx_buffer_partial_discard_isolation
        PASS [   0.019s] ( 56/142) contextra-mvcc tx_buffer::tests::test_prop_tx_buffer_reap_is_complete
        PASS [   0.020s] ( 57/142) contextra-mvcc tx_buffer::tests::test_prop_tx_buffer_stage_drain_stage_lifecycle
        PASS [   0.007s] ( 58/142) contextra-mvcc tx_buffer::tests::test_tx_buffer_config
        PASS [   0.007s] ( 59/142) contextra-mvcc tx_buffer::tests::test_tx_buffer_discard
        PASS [   0.007s] ( 60/142) contextra-mvcc tx_buffer::tests::test_tx_buffer_read_set_tracking
        PASS [   0.007s] ( 61/142) contextra-mvcc tx_buffer::tests::test_tx_buffer_reap_orphans
        PASS [   0.008s] ( 62/142) contextra-mvcc tx_buffer::tests::test_tx_buffer_reap_orphans_bounded_capping
        PASS [   0.008s] ( 63/142) contextra-mvcc tx_buffer::tests::test_tx_buffer_reap_orphans_deterministic_time_injection
        PASS [   0.007s] ( 64/142) contextra-mvcc tx_buffer::tests::test_tx_buffer_stage_many_and_max_ops_constant
        PASS [   0.008s] ( 65/142) contextra-mvcc tx_buffer::tests::test_tx_buffer_stage_many_exceeds_capacity
        PASS [   0.007s] ( 66/142) contextra-mvcc tx_buffer::tests::test_tx_buffer_validate_pending_ops
        PASS [   0.007s] ( 67/142) contextra-mvcc tx_buffer::tests::test_tx_buffer_zero_shards_defaults_to_one
        PASS [   0.009s] ( 68/142) contextra-mvcc tx_buffer::tests::test_txbuffer_default_config_allows_normal_workload
        PASS [   0.007s] ( 69/142) contextra-mvcc tx_buffer::tests::test_txbuffer_respects_max_ops_limit
        PASS [   0.007s] ( 70/142) contextra-mvcc::integration audit_regression_tests::test_forget_from_restores_earlier_commit_history
        PASS [   0.007s] ( 71/142) contextra-mvcc::integration audit_regression_tests::test_tombstone_bit_masking_in_read_set_and_validator
        PASS [   0.007s] ( 72/142) contextra-mvcc::integration audit_regression_tests::test_tombstone_bit_masking_in_seq_log
        PASS [   0.008s] ( 73/142) contextra-mvcc::integration audit_regression_tests::test_tombstone_bit_masking_in_tx_buffer
        PASS [   0.009s] ( 74/142) contextra-mvcc::integration b16_reproduction::test_b16_coarsening_prevents_false_negatives
        PASS [   0.008s] ( 75/142) contextra-mvcc::integration b16_reproduction::test_b16_reproduction_capacity_total_outage_resolved
        PASS [   0.009s] ( 76/142) contextra-mvcc::integration b16_reproduction::test_fail_closed_snapshot_pruned_still_enforced_after_coarsening
        PASS [   0.007s] ( 77/142) contextra-mvcc::integration b16_reproduction::test_long_lived_snapshot_pin_blocker_alarm
        PASS [   0.007s] ( 78/142) contextra-mvcc::integration campaign_cov_ssi_coarsening::test_ssi_coarsening_trigger_and_diagnose_pruning_blocker
        PASS [   0.007s] ( 79/142) contextra-mvcc::integration campaign_cov_tx_buffer_reap::test_tx_buffer_reap_orphans_bounded_exact_capping_and_time_injection
        PASS [   0.007s] ( 80/142) contextra-mvcc::integration campaign_j42_ssi::test_campaign_j42_ssi_counter_factual_mutation_check
        PASS [   0.007s] ( 81/142) contextra-mvcc::integration campaign_j42_ssi::test_campaign_j42_ssi_write_skew_oracle_verification
        PASS [   0.007s] ( 82/142) contextra-mvcc::integration history_anomaly_checker::test_brute_force_serializability_of_ssi_admitted_histories
        PASS [   0.007s] ( 83/142) contextra-mvcc::integration history_anomaly_checker::test_elle_checker_detects_write_skew_cycle
        PASS [   0.007s] ( 84/142) contextra-mvcc::integration history_anomaly_checker::test_sentinel_boundary_values_and_tombstone_bit
        PASS [   0.009s] ( 85/142) contextra-mvcc::integration history_anomaly_checker::test_ssi_fekete_read_only_anomaly_detection
        PASS [   0.008s] ( 86/142) contextra-mvcc::integration history_anomaly_checker::test_ssi_prevents_on_call_doctor_write_skew
        PASS [   0.008s] ( 87/142) contextra-mvcc::integration isolation_tests::test_isolation_handcrafted_read_your_own_writes_lifecycle
        PASS [   0.008s] ( 88/142) contextra-mvcc::integration isolation_tests::test_isolation_handcrafted_snapshot_never_sees_future_commits
        PASS [   0.009s] ( 89/142) contextra-mvcc::integration isolation_tests::test_isolation_handcrafted_write_conflict_detection_and_disjoint_reads
        PASS [   0.008s] ( 90/142) contextra-mvcc::integration isolation_tests::test_isolation_longest_active_pin_diagnostics_manual_clock
        PASS [   0.008s] ( 91/142) contextra-mvcc::integration isolation_tests::test_isolation_lost_update_atomic_validate_and_record
        PASS [   0.009s] ( 92/142) contextra-mvcc::integration isolation_tests::test_isolation_lost_update_concurrent_counter_increment
        PASS [   0.008s] ( 93/142) contextra-mvcc::integration isolation_tests::test_isolation_multithreaded_snapshot_registry_concurrency
        PASS [   0.009s] ( 94/142) contextra-mvcc::integration isolation_tests::test_isolation_multithreaded_ssi_validator_concurrent_commits
        PASS [   0.009s] ( 95/142) contextra-mvcc::integration isolation_tests::test_isolation_multithreaded_tx_buffer_sharded_concurrency
        PASS [   0.008s] ( 96/142) contextra-mvcc::integration isolation_tests::test_isolation_phantom_read_multiple_range_prefixes
        PASS [   0.007s] ( 97/142) contextra-mvcc::integration isolation_tests::test_isolation_phantom_read_prefix_match_conflicts
        PASS [   0.008s] ( 98/142) contextra-mvcc::integration isolation_tests::test_isolation_phantom_read_unrelated_prefix_succeeds
        PASS [   0.008s] ( 99/142) contextra-mvcc::integration isolation_tests::test_isolation_pin_expiration_sequence_log_manual_clock
        PASS [   0.009s] (100/142) contextra-mvcc::integration isolation_tests::test_isolation_pin_expiration_snapshot_registry_manual_clock
        PASS [   0.008s] (101/142) contextra-mvcc::integration isolation_tests::test_isolation_read_only_snapshot_empty_read_set_always_valid
        PASS [   0.008s] (102/142) contextra-mvcc::integration isolation_tests::test_isolation_read_only_snapshot_never_aborted_by_writes
        PASS [   0.007s] (103/142) contextra-mvcc::integration isolation_tests::test_isolation_read_set_min_snapshot_seq_tracking
        PASS [   0.008s] (104/142) contextra-mvcc::integration isolation_tests::test_isolation_seq_log_boundary_seq_numbers
        PASS [   0.007s] (105/142) contextra-mvcc::integration isolation_tests::test_isolation_seq_log_compaction_retains_active_versions
        PASS [   0.007s] (106/142) contextra-mvcc::integration isolation_tests::test_isolation_seq_log_tombstone_bit_masking
        PASS [   0.008s] (107/142) contextra-mvcc::integration isolation_tests::test_isolation_snapshot_registry_out_of_order_guard_drop
        PASS [   0.008s] (108/142) contextra-mvcc::integration isolation_tests::test_isolation_snapshot_registry_ref_counting_same_seq
        PASS [   0.008s] (109/142) contextra-mvcc::integration isolation_tests::test_isolation_ssi_validator_with_sequence_log_conflict
        PASS [   0.009s] (110/142) contextra-mvcc::integration isolation_tests::test_isolation_tx_buffer_bounded_ops_limit
        PASS [   0.008s] (111/142) contextra-mvcc::integration isolation_tests::test_isolation_tx_buffer_orphan_reaping_manual_clock
        PASS [   0.007s] (112/142) contextra-mvcc::integration isolation_tests::test_isolation_tx_buffer_tx_staged_bytes_budget
        PASS [   0.008s] (113/142) contextra-mvcc::integration isolation_tests::test_isolation_write_skew_classic_bank_account
        PASS [   0.008s] (114/142) contextra-mvcc::integration isolation_tests::test_isolation_write_skew_non_overlapping_read_sets_succeed
        PASS [   0.009s] (115/142) contextra-mvcc::integration isolation_tests::test_isolation_write_skew_overlapping_reads_disjoint_writes
        PASS [   0.045s] (116/142) contextra-mvcc::integration ssi_coarsening_proptest::prop_ssi_coarsening_zero_false_negatives
        PASS [   0.023s] (117/142) contextra-mvcc::integration ssi_determinism_proptest::prop_ssi_validation_is_100_percent_deterministic
        PASS [   2.955s] (118/142) contextra-mvcc::integration ssi_forget_and_bounds::committed_writes_bounded
        PASS [   0.008s] (119/142) contextra-mvcc::integration ssi_forget_and_bounds::forget_from_removes_keys_of_failed_batch
        PASS [   0.007s] (120/142) contextra-mvcc::integration ssi_forget_and_bounds::phantom_prefix_conflict
        PASS [   0.142s] (121/142) contextra-mvcc::integration ssi_forget_oracle::no_false_negative_after_overwrite_and_forget
        PASS [   0.027s] (122/142) contextra-mvcc::integration ssi_hardening::prop_prune_equivalence_above_watermark
        PASS [   0.009s] (123/142) contextra-mvcc::integration ssi_hardening::test_fail_closed_validation
        PASS [   0.008s] (124/142) contextra-mvcc::integration ssi_hardening::test_min_read_snapshot_across_shards
        PASS [   0.007s] (125/142) contextra-mvcc::integration ssi_hardening::test_prune_through_mechanics
        PASS [   0.009s] (126/142) contextra-mvcc::integration ssi_hardening::test_try_register_read_limit_and_updates
        PASS [   0.058s] (127/142) contextra-mvcc::integration ssi_hardening::test_validate_and_record_atomicity
        PASS [   0.010s] (128/142) contextra-mvcc::integration ssi_metrics_observability::test_ssi_metrics_observability_hot_swap_consistency
        PASS [   0.010s] (129/142) contextra-mvcc::integration ssi_metrics_observability::test_ssi_metrics_observability_long_pin_duration
        PASS [   0.009s] (130/142) contextra-mvcc::integration ssi_metrics_observability::test_ssi_metrics_observability_threshold_and_coarsening
        PASS [   0.009s] (131/142) contextra-mvcc::integration ssi_sentinel_guard_tests::test_ssi_prune_through_rejects_sentinel_and_tombstone
        PASS [   0.007s] (132/142) contextra-mvcc::integration ssi_write_skew::test_classic_write_skew_conflict_detected
        PASS [   0.010s] (133/142) contextra-mvcc::integration ssi_write_skew::test_disjoint_read_write_sets_succeed
        PASS [   0.009s] (134/142) contextra-mvcc::integration ssi_write_skew::test_storage_independent_anti_dependency_cycle_detection
        PASS [   0.009s] (135/142) contextra-mvcc::integration tx_buffer_byte_budget::tx_buffer_byte_budget_exceeded
        PASS [   0.010s] (136/142) contextra-mvcc::integration tx_buffer_byte_budget::tx_buffer_byte_budget_freed_on_drain_discard_reap
        PASS [   0.008s] (137/142) contextra-mvcc::integration tx_buffer_kv::budget_rejection_leaves_no_key_tracking
        PASS [   0.034s] (138/142) contextra-mvcc::integration tx_buffer_kv::no_budget_or_key_drift
        PASS [   0.009s] (139/142) contextra-mvcc::integration tx_buffer_kv::reap_removes_key_tracking
        PASS [   0.028s] (140/142) contextra-mvcc::integration visibility_proptest::prop_mvcc_visibility_explicit_boundary_cases
        PASS [   0.051s] (141/142) contextra-mvcc::integration visibility_proptest::prop_mvcc_visibility_matches_reference_10k
        PASS [   0.012s] (142/142) contextra-mvcc::loom_snapshot_registry normal_tests::test_concurrent_snapshot_registry_stress
────────────
     Summary [   5.784s] 142 tests run: 141 passed, 1 failed, 0 skipped
        FAIL [   0.007s] ( 42/142) contextra-mvcc ssi::tests::m7_full_register_does_not_reject_disjoint_transactions
error: test run failed

##### doc: cargo test --release -p contextra-mvcc --locked --no-fail-fast --doc
    Finished `release` profile [optimized] target(s) in 0.20s
   Doc-tests contextra_mvcc

running 1 test
test crates/contextra-mvcc/src/lib.rs - (line 55) ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.79s

```

## `stress__store` - FAIL

709 Tests, 1 rot, 9 flaky, 0 Hang/Timeout/Crash, 7 Laeufe [nextest], Features ['fault-injection', 'legacy-wal-key', 'test-hooks'] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar)

```
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.020s] (591/709) contextra-store::core wal_spec_pending::spec_n12_manifest_periodic_hwm_checkpoint_verification
        PASS [   0.058s] (592/709) contextra-store::core wal_spec_pending::spec_n12_wal_tail_truncation_detection_after_sstable_flush
        PASS [   0.032s] (593/709) contextra-store::core wal_spec_pending::spec_n13_v2_v3_to_v4_transparent_migration_and_compatibility
        PASS [   0.046s] (594/709) contextra-store::core wal_spec_pending::spec_n13_v4_clean_torn_tail_distinguished_from_middle_corrupted_header
        FAIL [   0.050s] (595/709) contextra-store::core wal_spec_pending::spec_n13_v4_frame_header_crc_bitflip_fails_hard_middle_entry
  stdout ───

    running 1 test
    test wal_spec_pending::spec_n13_v4_frame_header_crc_bitflip_fails_hard_middle_entry ... FAILED

    failures:

    failures:
        wal_spec_pending::spec_n13_v4_frame_header_crc_bitflip_fails_hard_middle_entry

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 364 filtered out; finished in 0.04s

  stderr ───

    thread 'wal_spec_pending::spec_n13_v4_frame_header_crc_bitflip_fails_hard_middle_entry' panicked at crates/contextra-store/tests/core/wal_spec_pending.rs:226:42:
    open corrupted wal: WalCorruption { offset: 4, reason: "CRC validation failed: stored=0x5f5badaa, computed=0x52cbddf8" }
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.069s] (596/709) contextra-store::core wal_systematic_crash::crash_exactly_at_fsync_after_commit_marker
        PASS [   2.012s] (597/709) contextra-store::core wal_systematic_crash::systematic_crash_at_every_wal_io_point
        PASS [   0.605s] (598/709) contextra-store::core wal_truncate_ordering::proof_concurrent_flush_and_truncate_no_panic
        PASS [   0.009s] (599/709) contextra-store::core wal_truncate_ordering::proof_flusher_actor_exclusive_after_single_consumer_refactor
        PASS [   0.437s] (600/709) contextra-store::core wal_truncate_ordering::proof_hmac_chain_valid_after_truncate_and_rewrite
        PASS [   0.062s] (601/709) contextra-store::core wal_truncate_ordering::proof_size_counter_consistent_after_truncate
        PASS [   0.044s] (602/709) contextra-store::core wal_truncate_ordering::proof_wal_size_counter_consistent_after_failed_truncate
        PASS [   0.687s] (603/709) contextra-store::core wal_truncate_ordering::proof_wal_truncate_ordering_under_concurrent_flush
        PASS [   0.138s] (604/709) contextra-store::core wal_v4_format_and_modes::bit_flip_mid_segment_fails_open_and_torn_end_is_cut
        PASS [   0.201s] (605/709) contextra-store::core wal_v4_format_and_modes::existing_mfw3_store_upgrades_to_mfw4
        PASS [   0.137s] (606/709) contextra-store::core wal_v4_format_and_modes::new_store_writes_mfw4_and_replays_it
        PASS [   0.277s] (607/709) contextra-store::core wal_v4_format_and_modes::rollback_to_empty_after_upgrade_keeps_store_openable
        PASS [   0.085s] (608/709) contextra-store::core wal_v4_format_and_modes::segment_keeps_its_format_across_configs
        PASS [  28.447s] (609/709) contextra-store::differential campaign_prop_lsm_ops::prop_campaign_lsm_differential_simulation
        PASS [   0.056s] (610/709) contextra-store::differential campaign_prop_lsm_ops::prop_counter_probe_prefix_bound_overflow
        PASS [   0.062s] (611/709) contextra-store::differential campaign_prop_lsm_ops::prop_counter_probe_scan_ordering_inversion
        PASS [   0.054s] (612/709) contextra-store::differential campaign_prop_lsm_ops::prop_counter_probe_uncommitted_rollback_leakage
        PASS [  46.118s] (613/709) contextra-store::differential proptest_model_based::prop_model_based_lsm_simulation
        PASS [   0.202s] (614/709) contextra-store::differential proptest_model_based::test_failing_proptest_sequence
        PASS [  19.335s] (615/709) contextra-store::differential redb_operation_sequence::differential_lsm_vs_redb
        PASS [   1.701s] (616/709) contextra-store::differential redb_operation_sequence::differential_redb_concurrent_compaction_under_load
        PASS [   5.106s] (617/709) contextra-store::differential redb_operation_sequence::differential_redb_under_memory_pressure_large_values
        PASS [   3.850s] (618/709) contextra-store::differential redb_operation_sequence::ops_debug_output_is_bounded
        PASS [   1.702s] (619/709) contextra-store::fault append_failure_no_deadlock::append_failure_never_deadlocks_across_matrix
        PASS [   0.039s] (620/709) contextra-store::fault append_failure_no_deadlock::recover_from_poison_keeps_poison_until_truncate_succeeds
        PASS [   0.039s] (621/709) contextra-store::fault append_failure_no_deadlock::truncate_locked_rejects_foreign_guard
        PASS [   0.232s] (622/709) contextra-store::fault commit_cancel_after_handoff::group_commit_cancel_then_commit_keeps_wal_replayable
        PASS [   0.229s] (623/709) contextra-store::fault commit_cancel_after_handoff::single_commit_cancel_then_close_reopens
        PASS [   0.239s] (624/709) contextra-store::fault commit_cancel_after_handoff::single_commit_cancel_then_close_without_pending_data_does_not_resurrect
        PASS [   0.240s] (625/709) contextra-store::fault commit_cancel_after_handoff::single_commit_cancel_then_commit_keeps_wal_replayable
        PASS [   0.232s] (626/709) contextra-store::fault commit_cancel_after_handoff::single_commit_cancel_then_flush_does_not_resurrect
        PASS [   0.276s] (627/709) contextra-store::fault commit_cancel_after_handoff::single_commit_cancel_then_rollback_keeps_wal_replayable
        PASS [   0.069s] (628/709) contextra-store::fault commit_core_batch_rollback::test_batch_rollback_does_not_truncate_valid_history
        PASS [   0.134s] (629/709) contextra-store::fault commit_rollback_batch_scoped::test_batch_scoped_rollback_preserves_prior_batch
        PASS [   0.122s] (630/709) contextra-store::fault commit_rollback_batch_scoped::test_rollback_preserves_immutable_memtables
        PASS [   0.071s] (631/709) contextra-store::fault disk_full_during_write::test_disk_full_during_embedding_write_leaves_no_phantom_state
        PASS [   0.070s] (632/709) contextra-store::fault durability_outcome_typed::failed_fsync_reports_unknown_then_poisoned_and_close_fails_closed
        PASS [   0.068s] (633/709) contextra-store::fault durability_outcome_typed::second_open_is_a_typed_lock_error
        PASS [   0.187s] (634/709) contextra-store::fault failed_commit_seq_gap_restart::group_commit_ssi_conflict_rejects_follower_without_creating_seq_gap
        PASS [   0.387s] (635/709) contextra-store::fault failed_commit_seq_gap_restart::restart_after_failed_commit_keeps_acknowledged_commits
        PASS [   0.453s] (636/709) contextra-store::fault failed_commit_seq_gap_restart::restart_after_torn_write_rollback_keeps_dense_wal_and_acknowledged_commits
        PASS [   0.260s] (637/709) contextra-store::fault failed_commit_seq_gap_restart::rollback_to_tx_then_commit_and_restart_has_dense_wal
        PASS [   0.972s] (638/709) contextra-store::fault fault_instance_isolation::any_match_does_not_leak_across_stores
        PASS [   0.038s] (639/709) contextra-store::fault fault_instance_isolation::fault_guard_removes_rule_on_panic
        PASS [   0.043s] (640/709) contextra-store::fault fault_instance_isolation::faults_are_instance_local
        PASS [   0.314s] (641/709) contextra-store::fault fault_instance_isolation::faults_survive_wal_rotation
        PASS [   0.036s] (642/709) contextra-store::fault flusher_poison_drain::test_scan_queued_behind_rejected_append_is_answered
        PASS [   0.159s] (643/709) contextra-store::fault fsync_timeout_rollback::test_fsync_failure_poisons_handle_and_reopen_reads_verified_prefix
        PASS [   0.185s] (644/709) contextra-store::fault fsync_timeout_rollback::test_fsync_timeout_triggers_clean_rollback
        PASS [   0.080s] (645/709) contextra-store::fault group_commit_fault_injection::test_group_commit_fault_injection_all_participants_fail
        PASS [   0.266s] (646/709) contextra-store::fault group_commit_flush_race::test_batch_append_error_recovery
        PASS [   0.234s] (647/709) contextra-store::fault group_commit_flush_race::test_h5_follower_timeout_after_leader_acquisition
        PASS [   0.347s] (648/709) contextra-store::fault group_commit_flush_race::test_k2_flush_swap_race_crash_recovery
        PASS [   0.187s] (649/709) contextra-store::fault group_commit_flush_race::test_k2_k3_64_parallel_writers_with_repeated_flushes
        PASS [   0.142s] (650/709) contextra-store::fault group_commit_follower_cancel::cancelled_follower_is_committed_atomically_and_releases_locks
        PASS [   0.062s] (651/709) contextra-store::fault group_commit_follower_cancel::cancelled_follower_of_failed_batch_leaves_no_trace
        PASS [   0.183s] (652/709) contextra-store::fault group_commit_follower_timeout_chain::test_follower_timeout_chain_integrity
        PASS [   0.184s] (653/709) contextra-store::fault group_commit_overlapping_batch_rollback::test_overlapping_batch_rollback_does_not_truncate_durable_batch
        PASS [   0.199s] (654/709) contextra-store::fault group_commit_test::test_group_commit_200_parallel_tasks_durability_and_replay_parity
        PASS [   2.895s] (655/709) contextra-store::fault group_commit_test::test_group_commit_micro_benchmark_throughput_comparison
        PASS [   0.072s] (656/709) contextra-store::fault group_commit_test::test_group_commit_mid_batch_fsync_failure_atomicity
        PASS [   0.174s] (657/709) contextra-store::fault group_commit_timeout::test_group_commit_follower_timeout_and_queue_recovery
        PASS [   0.068s] (658/709) contextra-store::fault group_commit_timeout::test_group_commit_follower_timeout_preserves_other_followers
        PASS [   0.046s] (659/709) contextra-store::fault wal_flusher_rollback::test_flusher_rollback_after_partial_append_failure
        PASS [   0.034s] (660/709) contextra-store::fault wal_flusher_rollback::test_flusher_truncate_failure_preserves_state
        PASS [   0.078s] (661/709) contextra-store::fault wal_hmac_rollback_race::test_concurrent_commit_during_wal_rollback_preserves_hmac_chain
        PASS [   2.934s] (662/709) contextra-store::fault wal_lifecycle_crash_point_matrix::wal_crash_matrix_full_command_coverage
        PASS [   0.064s] (663/709) contextra-store::fault wal_poison_causes::fsync_fail_poisons_irreversibly
        PASS [   0.039s] (664/709) contextra-store::fault wal_poison_causes::recover_from_poison_accepts_torn_write
        PASS [   0.058s] (665/709) contextra-store::fault wal_poison_causes::recover_from_poison_rejects_fsync_cause
        PASS [   0.025s] (666/709) contextra-store::fault wal_poison_causes::rollback_contention_poisons_handle
        PASS [   0.031s] (667/709) contextra-store::fault wal_poison_causes::set_len_fail_poisons
        PASS [   0.039s] (668/709) contextra-store::fault wal_torn_write_fault_injection::test_wal_recover_from_poison_restores_handle_and_preserves_valid_entries
        PASS [   0.029s] (669/709) contextra-store::fault wal_torn_write_fault_injection::test_wal_torn_write_causes_poisoning_and_blocks_further_appends
        PASS [   0.010s] (670/709) contextra-store::legacy hmac_legacy_key_migration::test_legacy_key_status_methods_and_debug_format
        PASS [   0.008s] (671/709) contextra-store::legacy hmac_legacy_key_migration::test_log_and_debug_output_excludes_key_material
        PASS [   0.009s] (672/709) contextra-store::legacy hmac_legacy_key_migration::test_migrate_legacy_key_success_and_validations
        PASS [   0.048s] (673/709) contextra-store::legacy hmac_legacy_key_migration::test_wal_legacy_key_roundtrip_migration_and_tamper_detection
        PASS [   0.026s] (674/709) contextra-store::legacy wal_legacy_key_forced_migration::test_crash_recovery_step1_interrupted_before_rewrite
        PASS [   0.021s] (675/709) contextra-store::legacy wal_legacy_key_forced_migration::test_crash_recovery_step2_interrupted_after_rewrite_before_marker
        PASS [   0.048s] (676/709) contextra-store::legacy wal_legacy_key_forced_migration::test_forced_legacy_key_migration_creates_secure_key_and_marker
        PASS [   0.036s] (677/709) contextra-store::legacy wal_legacy_key_forced_migration::test_re_migration_open_does_not_use_legacy_key
        PASS [   0.040s] (678/709) contextra-store::legacy wal_legacy_key_forced_migration::test_standard_wal_open_succeeds_post_migration
        PASS [   0.033s] (679/709) contextra-store::legacy wal_legacy_key_retirement_marker::test_crash_window_before_and_after_marker
        PASS [   0.040s] (680/709) contextra-store::legacy wal_legacy_key_retirement_marker::test_post_migration_legacy_fallback_hard_rejected_when_marker_present
        PASS [   0.037s] (681/709) contextra-store::legacy wal_legacy_key_retirement_marker::test_retirement_marker_created_and_contains_blake3_binding
        PASS [   0.038s] (682/709) contextra-store::legacy wal_legacy_key_tests::test_explicit_migrate_legacy_wal_produces_structured_audit_log_and_v3_segment
        PASS [   0.019s] (683/709) contextra-store::legacy wal_legacy_key_tests::test_fallback_remains_inactive_without_explicit_migration_call
        PASS [   0.038s] (684/709) contextra-store::legacy wal_legacy_key_tests::test_open_for_legacy_migration_accepts_and_logs_warning
        PASS [   0.021s] (685/709) contextra-store::legacy wal_legacy_key_tests::test_regular_open_rejects_legacy_integrity_key
        PASS [   0.040s] (686/709) contextra-store::legacy wal_legacy_migration_crash::test_legacy_migration_crash_recovery_step_by_step
        PASS [   0.072s] (687/709) contextra-store::legacy wal_truncation_and_legacy_isolation::test_crash_incomplete_tail_write_recovered_without_truncation_error
        PASS [   0.053s] (688/709) contextra-store::legacy wal_truncation_and_legacy_isolation::test_external_wal_truncation_attack_detected
        PASS [   0.025s] (689/709) contextra-store::legacy wal_truncation_and_legacy_isolation::test_legacy_key_migration_isolation
        PASS [   4.170s] (690/709) contextra-store::proc_fd_exhaustion test_recovery_fd_exhaustion_regression
        PASS [   5.940s] (691/709) contextra-store::proc_resource_leaks test_file_descriptor_leak_on_repeated_open_close
        PASS [  52.718s] (692/709) contextra-store::proc_resource_leaks test_memory_rss_footprint_under_continuous_load
        SLOW [> 60.000s] (───────) contextra-store::stress amplification_benchmark::run_amplification_benchmark
        SLOW [>120.000s] (───────) contextra-store::stress amplification_benchmark::run_amplification_benchmark
 TERMINATING [>180.000s] (───────) contextra-store::stress amplification_benchmark::run_amplification_benchmark
     TIMEOUT [ 180.013s] (693/709) contextra-store::stress amplification_benchmark::run_amplification_benchmark
  stdout ───

    running 1 test
    ============================================================
    CONTEXTRA-STORE WRITE & READ AMPLIFICATION BENCHMARK SUITE
    ============================================================

    [1] BLOOM FILTER FALSE POSITIVE RATE (FPR) MEASUREMENT
    - Target expected elements: 100000
    - Configured target FPR: 0.0100 (1.00%)
    - True Positives count: 100000 / 100000 (100% accuracy required)
    - False Positives count: 1007 / 100000
    - Empirical FPR: 0.010070 (1.0070%)

    [2] REALISTIC LSM WORKLOAD SIMULATOR & WRITE AMPLIFICATION
    Starting Workload Execution across 5 Batches...
    test amplification_benchmark::run_amplification_benchmark has been running for over 60 seconds
      - Batch 1 completed (20k Inserts, 4k Updates, 2k Deletes | Compactions in batch: 0)

    (test timed out)

        PASS [   0.049s] (694/709) contextra-store::stress campaign_stress_store::test_campaign_cancel_safety_intent_locks
        PASS [   0.675s] (695/709) contextra-store::stress campaign_stress_store::test_campaign_commit_rollback_flush_interleaving_32_tasks
        PASS [   0.266s] (696/709) contextra-store::stress campaign_stress_store::test_campaign_group_commit_stress_200_tasks
        PASS [   0.577s] (697/709) contextra-store::stress campaign_stress_store::test_campaign_observer_blocking_fail_open_stress
        PASS [   5.080s] (698/709) contextra-store::stress chaos_bitflip_sstable::prop_chaos_sstable_bloomfilter_bitflip
        PASS [   6.016s] (699/709) contextra-store::stress chaos_bitflip_sstable::prop_chaos_sstable_datablock_bitflip
        PASS [   5.507s] (700/709) contextra-store::stress chaos_bitflip_sstable::prop_chaos_sstable_index_bitflip
        PASS [   5.541s] (701/709) contextra-store::stress chaos_bitflip_sstable::prop_chaos_sstable_trailer_bitflip
        PASS [   0.116s] (702/709) contextra-store::stress chaos_dropped_write::test_chaos_dropped_write_error_propagation_and_recovery
        PASS [   0.187s] (703/709) contextra-store::stress chaos_matrix::test_chaos_matrix_bitflip_and_crash_recovery
        PASS [   0.457s] (704/709) contextra-store::stress chaos_matrix::test_chaos_matrix_full_combos
        PASS [   0.265s] (705/709) contextra-store::stress chaos_matrix::test_chaos_matrix_task_massacre_and_memory_pressure
        PASS [   0.201s] (706/709) contextra-store::stress chaos_memory_pressure::test_chaos_memory_pressure_sequential_and_concurrent
        FAIL [   0.572s] (707/709) contextra-store::stress chaos_power_cut::test_chaos_power_cut_sigkill_recovery
  stdout ───

    running 1 test
    test chaos_power_cut::test_chaos_power_cut_sigkill_recovery ... FAILED

    failures:

    failures:
        chaos_power_cut::test_chaos_power_cut_sigkill_recovery

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 16 filtered out; finished in 0.56s

  stderr ───

    thread 'chaos_power_cut::test_chaos_power_cut_sigkill_recovery' panicked at crates/contextra-store/tests/stress/chaos_power_cut.rs:60:5:
    Could not locate chaos_writer binary
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.341s] (708/709) contextra-store::stress chaos_task_massacre::test_chaos_task_massacre
        PASS [   2.096s] (709/709) contextra-store::stress wal_recovery_runtime_stall::test_wal_recovery_linear_throughput_no_runtime_stall
────────────
     Summary [ 909.330s] 709 tests run: 704 passed (2 slow), 4 failed, 1 timed out, 0 skipped
        FAIL [   0.036s] (469/709) contextra-store::core replay_accepts_seq_gaps::replay_accepts_seq_gaps
        FAIL [   0.047s] (590/709) contextra-store::core wal_spec_pending::spec_n12_cross_segment_hmac_chain_continuity
        FAIL [   0.050s] (595/709) contextra-store::core wal_spec_pending::spec_n13_v4_frame_header_crc_bitflip_fails_hard_middle_entry
     TIMEOUT [ 180.013s] (693/709) contextra-store::stress amplification_benchmark::run_amplification_benchmark
        FAIL [   0.572s] (707/709) contextra-store::stress chaos_power_cut::test_chaos_power_cut_sigkill_recovery
error: test run failed

##### doc: cargo test --release -p contextra-store --locked --no-fail-fast --doc --features fault-injection,legacy-wal-key,test-hooks
    Finished `release` profile [optimized] target(s) in 0.36s
   Doc-tests contextra_store

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

```

## `stress__db` - FAIL

158 Tests, 29 rot, 0 flaky, 0 Hang/Timeout/Crash, 7 Laeufe [nextest] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar)

```
    thread 'sprint2_acid_tests::test_drop_collection_removes_all_data' panicked at crates/contextra-db/tests/sprint2_acid_tests.rs:127:5:
    storage.scan_prefix for collection prefix must be empty after drop
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.057s] (138/158) contextra-db::integration sprint2_acid_tests::test_drop_default_collection_is_rejected
        PASS [   0.303s] (139/158) contextra-db::integration sprint2_acid_tests::test_partial_compaction_preserves_tombstones
        PASS [   0.094s] (140/158) contextra-db::integration sprint2_acid_tests::test_repair_idempotent
        PASS [   0.069s] (141/158) contextra-db::integration stabilization_sprint_tests::test_allocate_tx_concurrent_monotonicity
        PASS [   0.099s] (142/158) contextra-db::integration stabilization_sprint_tests::test_concurrent_inserts_toctou_safety
        PASS [   0.192s] (143/158) contextra-db::integration stabilization_sprint_tests::test_hybrid_search_uses_all_signals_and_weights
        PASS [  20.118s] (144/158) contextra-db::integration stress::test_orchestrator_stress_concurrency
        FAIL [   0.250s] (145/158) contextra-db::integration supersedes_cascading_tombstone_test::test_pathrag_ignores_superseded_edges
  stdout ───

    running 1 test
    test supersedes_cascading_tombstone_test::test_pathrag_ignores_superseded_edges ... FAILED

    failures:

    failures:
        supersedes_cascading_tombstone_test::test_pathrag_ignores_superseded_edges

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 130 filtered out; finished in 0.24s

  stderr ───

    thread 'supersedes_cascading_tombstone_test::test_pathrag_ignores_superseded_edges' panicked at crates/contextra-db/tests/supersedes_cascading_tombstone_test.rs:138:5:
    PathRAG must ignore edge whose source document was superseded
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        FAIL [   0.166s] (146/158) contextra-db::integration supersedes_cascading_tombstone_test::test_supersedes_tombstone_retained_after_db_reopen
  stdout ───

    running 1 test
    test supersedes_cascading_tombstone_test::test_supersedes_tombstone_retained_after_db_reopen ... FAILED

    failures:

    failures:
        supersedes_cascading_tombstone_test::test_supersedes_tombstone_retained_after_db_reopen

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 130 filtered out; finished in 0.16s

  stderr ───

    thread 'supersedes_cascading_tombstone_test::test_supersedes_tombstone_retained_after_db_reopen' panicked at crates/contextra-db/tests/supersedes_cascading_tombstone_test.rs:186:9:
    Path must be invalidated before closing database
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        FAIL [   0.143s] (147/158) contextra-db::integration supersedes_cascading_tombstone_test::test_supersedes_triggers_edge_tombstone
  stdout ───

    running 1 test
    test supersedes_cascading_tombstone_test::test_supersedes_triggers_edge_tombstone ... FAILED

    failures:

    failures:
        supersedes_cascading_tombstone_test::test_supersedes_triggers_edge_tombstone

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 130 filtered out; finished in 0.13s

  stderr ───

    thread 'supersedes_cascading_tombstone_test::test_supersedes_triggers_edge_tombstone' panicked at crates/contextra-db/tests/supersedes_cascading_tombstone_test.rs:50:5:
    Automatic edge registration in doc_to_edges failed
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.135s] (148/158) contextra-db::integration text_integration::test_inverted_index_persistence
        PASS [   1.055s] (149/158) contextra-db::integration transaction_isolation::test_transaction_atomicity_under_load
        FAIL [   0.944s] (150/158) contextra-db::integration truncation_filter_recall_test::test_hybrid_search_with_query_recall_10k_selective
  stdout ───

    running 1 test
    test truncation_filter_recall_test::test_hybrid_search_with_query_recall_10k_selective ... FAILED

    failures:

    failures:
        truncation_filter_recall_test::test_hybrid_search_with_query_recall_10k_selective

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 130 filtered out; finished in 0.93s

  stderr ───

    thread 'truncation_filter_recall_test::test_hybrid_search_with_query_recall_10k_selective' panicked at crates/contextra-db/tests/truncation_filter_recall_test.rs:93:14:
    insert_many chunk failed: Transaction("Text index commit failed: Transaction error: Transaction TxId(1) exceeded max staging capacity (10000 ops)")
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.177s] (151/158) contextra-db::integration truncation_filter_recall_test::test_memory_type_filter_recall
        FAIL [   0.898s] (152/158) contextra-db::integration truncation_filter_recall_test::test_search_with_filter_expr_recall_10k_selective
  stdout ───

    running 1 test
    test truncation_filter_recall_test::test_search_with_filter_expr_recall_10k_selective ... FAILED

    failures:

    failures:
        truncation_filter_recall_test::test_search_with_filter_expr_recall_10k_selective

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 130 filtered out; finished in 0.89s

  stderr ───

    thread 'truncation_filter_recall_test::test_search_with_filter_expr_recall_10k_selective' panicked at crates/contextra-db/tests/truncation_filter_recall_test.rs:93:14:
    insert_many chunk failed: Transaction("Text index commit failed: Transaction error: Transaction TxId(1) exceeded max staging capacity (10000 ops)")
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        FAIL [   0.887s] (153/158) contextra-db::integration truncation_filter_recall_test::test_unselective_filter_performance_regression
  stdout ───

    running 1 test
    test truncation_filter_recall_test::test_unselective_filter_performance_regression ... FAILED

    failures:

    failures:
        truncation_filter_recall_test::test_unselective_filter_performance_regression

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 130 filtered out; finished in 0.87s

  stderr ───

    thread 'truncation_filter_recall_test::test_unselective_filter_performance_regression' panicked at crates/contextra-db/tests/truncation_filter_recall_test.rs:93:14:
    insert_many chunk failed: Transaction("Text index commit failed: Transaction error: Transaction TxId(1) exceeded max staging capacity (10000 ops)")
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.133s] (154/158) contextra-db::integration zettelkasten_links_test::test_relation_cycle_does_not_hang
        PASS [   0.106s] (155/158) contextra-db::integration zettelkasten_links_test::test_supersedes_cycle_prevention
        PASS [   0.146s] (156/158) contextra-db::integration zettelkasten_links_test::test_supersedes_displacement_logic
        FAIL [   2.057s] (157/158) contextra-db::integration zettelkasten_links_test::test_txid_boundary_hardening
  stdout ───

    running 1 test
    test zettelkasten_links_test::test_txid_boundary_hardening ... FAILED

    failures:

    failures:
        zettelkasten_links_test::test_txid_boundary_hardening

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 130 filtered out; finished in 2.05s

  stderr ───

    thread 'zettelkasten_links_test::test_txid_boundary_hardening' panicked at crates/contextra-db/tests/zettelkasten_links_test.rs:175:59:
    called `Result::unwrap()` on an `Err` value: AlreadyLocked { path: "<REPO>/evidence/bench-20261205T071236Z-dbfc0e6d8/tmp/.tmpzNQuhw (Sperre nach 2000 ms nicht frei)" }
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.151s] (158/158) contextra-db::integration zettelkasten_links_test::test_zettelkasten_memory_links_and_traversal
────────────
     Summary [ 342.249s] 158 tests run: 129 passed, 28 failed, 1 timed out, 0 skipped
        FAIL [   0.203s] (  9/158) contextra-db tests::test_drop_removes_all_data
        FAIL [   0.067s] ( 25/158) contextra-db tests::test_stats_live_data_and_weak_reference_lifecycle
        FAIL [   2.074s] ( 49/158) contextra-db::integration dimension_validation::test_open_dimension_mismatch_fails
        FAIL [   0.370s] ( 81/158) contextra-db::integration graph_hybrid_search::test_hybrid_search_with_pathrag_strategy
        FAIL [   0.078s] ( 95/158) contextra-db::integration multistep_query_rewriter_modalities::test_all_three_modalities_handled
        FAIL [   0.079s] ( 96/158) contextra-db::integration multistep_query_rewriter_modalities::test_determinism_same_inputs
        FAIL [   0.078s] ( 97/158) contextra-db::integration multistep_query_rewriter_modalities::test_fallback_on_rewriter_error
        FAIL [   0.076s] ( 98/158) contextra-db::integration multistep_retrieval_tests::test_multistep_failing_rewriter_gracefully_stops
        FAIL [   0.092s] ( 99/158) contextra-db::integration multistep_retrieval_tests::test_multistep_latency_budget_exceeded_returns_partial_result
        FAIL [   0.054s] (100/158) contextra-db::integration multistep_retrieval_tests::test_multistep_latency_budget_exhaustion_on_empty_db
        FAIL [   0.082s] (101/158) contextra-db::integration multistep_retrieval_tests::test_multistep_latency_budget_guard_exceeded
        FAIL [   0.052s] (102/158) contextra-db::integration multistep_retrieval_tests::test_multistep_no_rewriter_provided
        FAIL [   0.081s] (103/158) contextra-db::integration multistep_retrieval_tests::test_multistep_query_rewriting_triggers
        FAIL [   0.102s] (104/158) contextra-db::integration multistep_retrieval_tests::test_multistep_single_round_sufficient
        FAIL [   0.077s] (105/158) contextra-db::integration multistep_retrieval_tests::test_multistep_subquery_uses_bm25_only
        FAIL [   0.078s] (107/158) contextra-db::integration pid_pool_production_caller::test_multistep_engine_uses_pid_candidate_pool
     TIMEOUT [ 180.033s] (110/158) contextra-db::integration proptest_search_invariants::prop_e2e_search_bounded_by_k
        FAIL [   0.014s] (117/158) contextra-db::integration search_result_bound::proof_usize_max_removed_from_search_path
        FAIL [  31.365s] (130/158) contextra-db::integration split_brain_vector_orphan_test::prop_no_dangling_search_result_under_random_insert_delete_sequence
        FAIL [   2.382s] (133/158) contextra-db::integration split_brain_vector_orphan_test::test_vector_deleted_process_killed_before_document_tombstone
        FAIL [   0.133s] (136/158) contextra-db::integration sprint2_acid_tests::test_drop_collection_frees_storage
        FAIL [   0.136s] (137/158) contextra-db::integration sprint2_acid_tests::test_drop_collection_removes_all_data
        FAIL [   0.250s] (145/158) contextra-db::integration supersedes_cascading_tombstone_test::test_pathrag_ignores_superseded_edges
        FAIL [   0.166s] (146/158) contextra-db::integration supersedes_cascading_tombstone_test::test_supersedes_tombstone_retained_after_db_reopen
        FAIL [   0.143s] (147/158) contextra-db::integration supersedes_cascading_tombstone_test::test_supersedes_triggers_edge_tombstone
        FAIL [   0.944s] (150/158) contextra-db::integration truncation_filter_recall_test::test_hybrid_search_with_query_recall_10k_selective
        FAIL [   0.898s] (152/158) contextra-db::integration truncation_filter_recall_test::test_search_with_filter_expr_recall_10k_selective
        FAIL [   0.887s] (153/158) contextra-db::integration truncation_filter_recall_test::test_unselective_filter_performance_regression
        FAIL [   2.057s] (157/158) contextra-db::integration zettelkasten_links_test::test_txid_boundary_hardening
error: test run failed

##### doc: cargo test --release -p contextra-db --locked --no-fail-fast --doc
    Finished `release` profile [optimized] target(s) in 0.27s
   Doc-tests contextra_db

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

```

## `stress__e2e` - FAIL

5 Tests, 4 rot, 0 flaky, 0 Hang/Timeout/Crash, 4 Laeufe [nextest], Features ['acceptance'] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar)

```
    running 1 test
    test e2e_3_kill_during_bulk_ingest ... FAILED

    failures:

    failures:
        e2e_3_kill_during_bulk_ingest

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 4 filtered out; finished in 0.15s

  stderr ───
    Error: "Binary fehlt: <REPO>/tests/e2e/../../target/release/contextra (cargo build --release -p contextra-cli)"

────────────
     Summary [   0.181s] 4 tests run: 0 passed, 4 failed, 1 skipped
        FAIL [   0.008s] (1/4) contextra-e2e::e2e e2e_0_ingest_search_delete_restart
        FAIL [   0.010s] (2/4) contextra-e2e::e2e e2e_1_mcp_delete_removes_all_chunks
        FAIL [   0.008s] (3/4) contextra-e2e::e2e e2e_2_degraded_then_backfill
        FAIL [   0.153s] (4/4) contextra-e2e::e2e e2e_3_kill_during_bulk_ingest
error: test run failed

##### t2n#3: cargo nextest run --release -p contextra-e2e --locked --no-fail-fast --retries 0 --color never --status-level pass --no-tests pass --features acceptance --lib --test e2e --test-threads 16
    Finished `release` profile [optimized] target(s) in 0.16s
────────────
 Nextest run ID ca0c247a-9e7a-4f6d-9f35-f3e0af64389b with nextest profile: default
    Starting 4 tests across 2 binaries (1 test skipped)
        FAIL [   0.008s] (1/4) contextra-e2e::e2e e2e_1_mcp_delete_removes_all_chunks
  stdout ───

    running 1 test
    test e2e_1_mcp_delete_removes_all_chunks ... FAILED

    failures:

    failures:
        e2e_1_mcp_delete_removes_all_chunks

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 4 filtered out; finished in 0.00s

  stderr ───
    Error: "Binary fehlt: <REPO>/tests/e2e/../../target/release/contextra (cargo build --release -p contextra-cli)"

        FAIL [   0.008s] (2/4) contextra-e2e::e2e e2e_2_degraded_then_backfill
  stdout ───

    running 1 test
    test e2e_2_degraded_then_backfill ... FAILED

    failures:

    failures:
        e2e_2_degraded_then_backfill

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 4 filtered out; finished in 0.00s

  stderr ───
    Error: "Binary fehlt: <REPO>/tests/e2e/../../target/release/contextra (cargo build --release -p contextra-cli)"

        FAIL [   0.008s] (3/4) contextra-e2e::e2e e2e_0_ingest_search_delete_restart
  stdout ───

    running 1 test
    test e2e_0_ingest_search_delete_restart ... FAILED

    failures:

    failures:
        e2e_0_ingest_search_delete_restart

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 4 filtered out; finished in 0.00s

  stderr ───
    Error: "Binary fehlt: <REPO>/tests/e2e/../../target/release/contextra (cargo build --release -p contextra-cli)"

        FAIL [   0.170s] (4/4) contextra-e2e::e2e e2e_3_kill_during_bulk_ingest
  stdout ───

    running 1 test
    test e2e_3_kill_during_bulk_ingest ... FAILED

    failures:

    failures:
        e2e_3_kill_during_bulk_ingest

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 4 filtered out; finished in 0.16s

  stderr ───
    Error: "Binary fehlt: <REPO>/tests/e2e/../../target/release/contextra (cargo build --release -p contextra-cli)"

────────────
     Summary [   0.170s] 4 tests run: 0 passed, 4 failed, 1 skipped
        FAIL [   0.008s] (1/4) contextra-e2e::e2e e2e_1_mcp_delete_removes_all_chunks
        FAIL [   0.008s] (2/4) contextra-e2e::e2e e2e_2_degraded_then_backfill
        FAIL [   0.008s] (3/4) contextra-e2e::e2e e2e_0_ingest_search_delete_restart
        FAIL [   0.170s] (4/4) contextra-e2e::e2e e2e_3_kill_during_bulk_ingest
error: test run failed

##### ign: cargo nextest run --release -p contextra-e2e --locked --no-fail-fast --retries 0 --color never --status-level pass --no-tests pass --features acceptance --lib --test e2e --run-ignored all --test-threads 1
    Finished `release` profile [optimized] target(s) in 0.16s
────────────
 Nextest run ID 1f7c478f-0441-47e7-aa25-c3b5b23e6f4a with nextest profile: default
    Starting 5 tests across 2 binaries
        FAIL [   0.008s] (1/5) contextra-e2e::e2e e2e_0_ingest_search_delete_restart
  stdout ───

    running 1 test
    test e2e_0_ingest_search_delete_restart ... FAILED

    failures:

    failures:
        e2e_0_ingest_search_delete_restart

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 4 filtered out; finished in 0.00s

  stderr ───
    Error: "Binary fehlt: <REPO>/tests/e2e/../../target/release/contextra (cargo build --release -p contextra-cli)"

        FAIL [   0.009s] (2/5) contextra-e2e::e2e e2e_0_pdf_docx
  stdout ───

    running 1 test
    test e2e_0_pdf_docx ... FAILED

    failures:

    failures:
        e2e_0_pdf_docx

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 4 filtered out; finished in 0.00s

  stderr ───
    Error: "Binary fehlt: <REPO>/tests/e2e/../../target/release/contextra (cargo build --release -p contextra-cli)"

        FAIL [   0.008s] (3/5) contextra-e2e::e2e e2e_1_mcp_delete_removes_all_chunks
  stdout ───

    running 1 test
    test e2e_1_mcp_delete_removes_all_chunks ... FAILED

    failures:

    failures:
        e2e_1_mcp_delete_removes_all_chunks

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 4 filtered out; finished in 0.00s

  stderr ───
    Error: "Binary fehlt: <REPO>/tests/e2e/../../target/release/contextra (cargo build --release -p contextra-cli)"

        FAIL [   0.009s] (4/5) contextra-e2e::e2e e2e_2_degraded_then_backfill
  stdout ───

    running 1 test
    test e2e_2_degraded_then_backfill ... FAILED

    failures:

    failures:
        e2e_2_degraded_then_backfill

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 4 filtered out; finished in 0.00s

  stderr ───
    Error: "Binary fehlt: <REPO>/tests/e2e/../../target/release/contextra (cargo build --release -p contextra-cli)"

        FAIL [   0.173s] (5/5) contextra-e2e::e2e e2e_3_kill_during_bulk_ingest
  stdout ───

    running 1 test
    test e2e_3_kill_during_bulk_ingest ... FAILED

    failures:

    failures:
        e2e_3_kill_during_bulk_ingest

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 4 filtered out; finished in 0.17s

  stderr ───
    Error: "Binary fehlt: <REPO>/tests/e2e/../../target/release/contextra (cargo build --release -p contextra-cli)"

────────────
     Summary [   0.209s] 5 tests run: 0 passed, 5 failed, 0 skipped
        FAIL [   0.008s] (1/5) contextra-e2e::e2e e2e_0_ingest_search_delete_restart
        FAIL [   0.009s] (2/5) contextra-e2e::e2e e2e_0_pdf_docx
        FAIL [   0.008s] (3/5) contextra-e2e::e2e e2e_1_mcp_delete_removes_all_chunks
        FAIL [   0.009s] (4/5) contextra-e2e::e2e e2e_2_degraded_then_backfill
        FAIL [   0.173s] (5/5) contextra-e2e::e2e e2e_3_kill_during_bulk_ingest
error: test run failed

##### doc: cargo test --release -p contextra-e2e --locked --no-fail-fast --doc --features acceptance
    Finished `release` profile [optimized] target(s) in 0.16s
   Doc-tests contextra_e2e

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

```

## `stress__gui` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

```

$ cargo test --release -p contextra-gui --locked --no-fail-fast --no-run --lib --test facade
   Compiling contextra-mvcc v0.1.0 (<REPO>/crates/contextra-mvcc)
   Compiling contextra-text v0.1.0 (<REPO>/crates/contextra-text)
   Compiling contextra-store v0.1.0 (<REPO>/crates/contextra-store)
   Compiling contextra-vector v0.1.0 (<REPO>/crates/contextra-vector)
   Compiling contextra-graph v0.1.0 (<REPO>/crates/contextra-graph)
   Compiling contextra-checkpoint v0.1.0 (<REPO>/crates/contextra-checkpoint)
   Compiling contextra-rank v0.1.0 (<REPO>/crates/contextra-rank)
   Compiling contextra-engine v0.1.0 (<REPO>/crates/contextra-engine)
   Compiling contextra-db v0.1.0 (<REPO>/crates/contextra-db)
   Compiling contextra v0.1.0 (<REPO>/crates/contextra)
   Compiling contextra-gui v0.1.0 (<REPO>/crates/contextra-gui)
```

## `stress__infer-http` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `stress__mcp` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `stress__ports` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `stress__rank` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `stress__sync` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `stress__testkit` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `stress__text` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `stress__types` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__bench__competitive_kv` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__checkpoint__checkpoint_bench` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__crypto__crypto_benchmarks` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__graph__binary_edge_regression` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__graph__csr_traversal_bench` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__infer-http__ollama_bench` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__mvcc__mvcc_bench` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__rank__rank_bench` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__simd__simd_bench` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__store__block_cache_bench` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__store__lsm_commit_probe_bench` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__store__lsm_concurrency_bench` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__store__memtable_bench` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__store__redb_comparative_bench` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__store__sstable_bench` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__store__wal_bench` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__sys__sys_bench` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__testkit__testkit_bench` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__text__text_bench` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__types__types_bench` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__vector__acorn_vs_post_filter` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__vector__audit_benchmarks` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__vector__contention_bench` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__vector__distance_bench` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__vector__distance_nan_impact_bench` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__vector__hnsw_bench` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__vector__hnsw_delete_search_bench` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__vector__overfetch_selectivity` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__vector__partial_rebuild_recall_bench` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `bench__vector__sq8_bench` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `harness_build` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `harness_cli_probe` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `harness_synthetisch` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `harness_bm25_de_mini` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `harness_ann_synthetisch` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `harness_scale__10000` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `harness_scale__20000x768` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `harness_scale__100000` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `loom__crypto` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `loom__engine` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `loom__graph` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `loom__mvcc` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `loom__store` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `loom__sync` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `loom__testkit` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `loom__vector` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `nightly_tooling` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `miri__arch-tests__sb` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `miri__arch-tests__tb` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `san__asan__arch-tests` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `miri__simd__sb` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `miri__simd__tb` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `san__asan__simd` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `miri__store__sb` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `miri__store__tb` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `san__asan__store` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `miri__sys__sb` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `miri__sys__tb` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `san__asan__sys` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `san__tsan__engine` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `san__tsan__graph` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `san__tsan__mvcc` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `san__tsan__store` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `san__tsan__vector` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `fuzz_tooling` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `fuzz__crypto__wal_hmac_chain_verify_fuzz` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `fuzz__db__rrf_fusion` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `fuzz__graph__fuzz_graph_persist` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `fuzz__mcp__fuzz_jsonrpc_parsing` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `fuzz__mcp__fuzz_prompt_injection_guard` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `fuzz__store__fuzz_compaction_interleave` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `fuzz__store__fuzz_manifest_load` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `fuzz__store__fuzz_memtable_concurrent` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `fuzz__store__fuzz_recovery_arbitrary_state` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `fuzz__store__fuzz_sstable_binary_search` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `fuzz__store__fuzz_sstable_block_footer` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `fuzz__store__fuzz_tenant_codec` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `fuzz__store__fuzz_wal_replay` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `fuzz__store__wal_mutation_chaos` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `fuzz__store__wal_roundtrip` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `fuzz__text__fuzz_bm25_tokenize` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `fuzz__text__fuzz_tokenizer_smoke` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `fuzz__vector__fuzz_hnsw_persistence` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `fuzz__vector__hnsw_insert_search` - ABGEBROCHEN

Abbruch durch Benutzer (Strg-C)

## `stress__vector` - UNGUELTIG

256 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 7 Laeufe [nextest], Features ['docid-128', 'mmap', 'ports-compat'] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar)

```
        PASS [   0.009s] ( 68/256) contextra-vector quantize::quantize_validation_tests::test_try_train_with_nan_returns_invalid_input
        PASS [   0.011s] ( 69/256) contextra-vector quantize::tests::test_asymmetric_symmetric_distance_metrics
        PASS [   0.009s] ( 70/256) contextra-vector quantize::tests::test_check_drift
        PASS [   0.011s] ( 71/256) contextra-vector quantize::tests::test_corrupted_quantizer_returns_err_no_panic
        PASS [   0.009s] ( 72/256) contextra-vector quantize::tests::test_dist_dimension_mismatch_returns_error
        PASS [   0.008s] ( 73/256) contextra-vector quantize::tests::test_per_dim_better_recall_than_global
        PASS [   0.008s] ( 74/256) contextra-vector quantize::tests::test_percentile_clipping_in_try_train
        PASS [   0.008s] ( 75/256) contextra-vector quantize::tests::test_percentile_clipping_outlier_recall_improvement
        PASS [   0.027s] ( 76/256) contextra-vector quantize::tests::test_prop_per_dim_mse_le_global_mse
        PASS [   0.008s] ( 77/256) contextra-vector quantize::tests::test_quantize_clamping_and_drift_counting
        PASS [   0.009s] ( 78/256) contextra-vector quantize::tests::test_quantize_dequantize_roundtrip
        PASS [   0.013s] ( 79/256) contextra-vector quantize::tests::test_quantized_search_no_panic
        PASS [   0.009s] ( 80/256) contextra-vector quantize::tests::test_quantizer_try_train_guards
        PASS [   0.011s] ( 81/256) contextra-vector quantize::tests::test_serde_roundtrip
        PASS [   0.010s] ( 82/256) contextra-vector quantize::tests::test_train_empty_batch
        PASS [   0.010s] ( 83/256) contextra-vector::concurrency_quantizer_test test_quantizer_concurrent_sharing
        PASS [   0.030s] ( 84/256) contextra-vector::docid_128_hnsw test_docid_128_hnsw_basic_roundtrip
        PASS [   0.032s] ( 85/256) contextra-vector::docid_128_hnsw test_docid_format_mismatch_detection
        PASS [   0.009s] ( 86/256) contextra-vector::integration acorn_hnsw_differential::test_candidate_storage_vec_structure_assertion
        PASS [   0.220s] ( 87/256) contextra-vector::integration acorn_hnsw_differential::test_differential_acorn_hnsw_vs_naive_reference
        PASS [   0.177s] ( 88/256) contextra-vector::integration acorn_hnsw_differential::test_high_selectivity_beam_starvation_regression
        PASS [   0.041s] ( 89/256) contextra-vector::integration acorn_hnsw_differential::test_zero_cross_contamination_invariant
        PASS [   0.011s] ( 90/256) contextra-vector::integration acorn_naive_recall::test_gamma_edge_budget_edge_cases
        PASS [   0.008s] ( 91/256) contextra-vector::integration acorn_naive_recall::test_gamma_edge_budget_monotonicity
        PASS [   0.009s] ( 92/256) contextra-vector::integration acorn_naive_recall::test_naive_reference_top_k_with_equality_predicate
        PASS [   0.010s] ( 93/256) contextra-vector::integration acorn_selectivity_edge_cases_test::test_acorn_selectivity_zero_and_one_and_oracle
        PASS [   0.016s] ( 94/256) contextra-vector::integration adaptive_ef_recall::test_adaptive_ef_deleted_nodes_never_returned
        PASS [   0.023s] ( 95/256) contextra-vector::integration adaptive_ef_recall::test_adaptive_ef_determinism
        PASS [   0.036s] ( 96/256) contextra-vector::integration adaptive_ef_recall::test_adaptive_ef_difficult_queries_grows_to_max_ef
        PASS [   0.070s] ( 97/256) contextra-vector::integration adaptive_ef_recall::test_adaptive_ef_easy_queries_early_exit_and_recall
        PASS [   0.008s] ( 98/256) contextra-vector::integration adaptive_ef_recall::test_adaptive_ef_invalid_policy_errors
        PASS [   0.011s] ( 99/256) contextra-vector::integration campaign_hnsw_backoff::test_campaign_hnsw_backoff_cooldown_exact_bounds
        PASS [   0.009s] (100/256) contextra-vector::integration campaign_j23_vector_index::test_h10_mvcc_commit_rollback_visibility
        PASS [   0.009s] (101/256) contextra-vector::integration campaign_j23_vector_index::test_h1_docid_u128_hnsw_collision_safety
        PASS [   0.011s] (102/256) contextra-vector::integration campaign_j23_vector_index::test_h3_adaptive_ef_duplicate_vector_stability
        PASS [   0.009s] (103/256) contextra-vector::integration campaign_j23_vector_index::test_h3_adaptive_ef_max_ef_termination
        PASS [   0.014s] (104/256) contextra-vector::integration campaign_j23_vector_index::test_h4_twophase_rebuild_concurrency_and_determinism
        PASS [   0.016s] (105/256) contextra-vector::integration campaign_j23_vector_index::test_h5_arena_node_reuse_churn_no_ghost_pointers
        PASS [   0.010s] (106/256) contextra-vector::integration campaign_j23_vector_index::test_h6_partial_rebuild_tombstone_only_pruning
        PASS [   0.016s] (107/256) contextra-vector::integration campaign_j23_vector_index::test_h7_recall_suite_gaussian_clustered_adversarial
        PASS [   0.011s] (108/256) contextra-vector::integration campaign_j23_vector_index::test_h8_acorn_filtered_selectivity_sweeps
        PASS [   0.010s] (109/256) contextra-vector::integration campaign_j23_vector_index::test_h9_limits_dimension_mismatch_and_nan
        PASS [   0.012s] (110/256) contextra-vector::integration campaign_j24_test::test_h10_vector_candidate_stream_top_k_streaming
        PASS [   0.010s] (111/256) contextra-vector::integration campaign_j24_test::test_h1_counter_test_dequantize_failure
        PASS [   0.012s] (112/256) contextra-vector::integration campaign_j24_test::test_h1_sq8_degenerate_data_and_error_bounds
        PASS [   0.009s] (113/256) contextra-vector::integration campaign_j24_test::test_h2_quantization_drift_and_sq8_bias
        PASS [   0.009s] (114/256) contextra-vector::integration campaign_j24_test::test_h3_counter_test_orthogonal_matrix_failure
        PASS [   0.010s] (115/256) contextra-vector::integration campaign_j24_test::test_h4_simd_dispatch_and_numerical_audit
        PASS [   0.040s] (116/256) contextra-vector::integration campaign_j24_test::test_h5_ram_vs_mmap_mixed_precision_top_k
        PASS [   0.009s] (117/256) contextra-vector::integration campaign_j24_test::test_h6_counter_test_header_magic_failure
        PASS [   0.029s] (118/256) contextra-vector::integration campaign_j24_test::test_h6_hnsw_persistence_corruption_and_bounds
        PASS [   0.009s] (119/256) contextra-vector::integration campaign_j24_test::test_h9_compute_pool_saturation_and_panic_safety
        PASS [   0.009s] (120/256) contextra-vector::integration campaign_j41_vector::test_j41_docid_u128_truncation_oracle
        PASS [   0.009s] (121/256) contextra-vector::integration campaign_j41_vector::test_j41_neighbor_count_u8_truncation_oracle
        PASS [   0.020s] (122/256) contextra-vector::integration connectivity_regression::test_50_percent_deletion_recall_regression
        PASS [   0.014s] (123/256) contextra-vector::integration connectivity_regression::test_bfs_layer0_reachability_property
        PASS [   0.011s] (124/256) contextra-vector::integration connectivity_regression::test_edge_cases_entry_point_and_hub_deletion
        PASS [   0.013s] (125/256) contextra-vector::integration connectivity_regression::test_inv_hnsw_slot_1_no_slot_reuse_before_rebuild
        PASS [   0.009s] (126/256) contextra-vector::integration deleted_nodes_lock_contention::proof_deleted_nodes_lock_hoisted_before_loop
        PASS [   1.321s] (127/256) contextra-vector::integration deleted_nodes_lock_contention::proof_no_deadlock_concurrent_delete_search
        PASS [   4.133s] (128/256) contextra-vector::integration deleted_nodes_lock_contention::proof_search_throughput_not_degraded_by_deletes
        PASS [   0.036s] (129/256) contextra-vector::integration deletion_ghost_pointer_proptest::prop_ghost_free_deletion_removes_all_pointers
        PASS [   0.010s] (130/256) contextra-vector::integration deletion_zeroize_test::test_inv_vec_zeroize_1_slot_nulling_on_deletion
        PASS [   0.010s] (131/256) contextra-vector::integration determinism_test::test_hnsw_determinism_default_try_new_reproducible
        PASS [   0.018s] (132/256) contextra-vector::integration determinism_test::test_hnsw_determinism_different_seeds_produce_different_layers
        PASS [   0.019s] (133/256) contextra-vector::integration determinism_test::test_hnsw_determinism_explicit_rng_same_topology
        PASS [   1.171s] (134/256) contextra-vector::integration differential_testing::test_differential_quantization_sq8_10000_queries
        PASS [   0.045s] (135/256) contextra-vector::integration distance_determinism::test_cosine_determinism
        PASS [   0.046s] (136/256) contextra-vector::integration distance_determinism::test_dot_product_determinism
        PASS [   0.050s] (137/256) contextra-vector::integration distance_determinism::test_euclidean_determinism
        PASS [   0.012s] (138/256) contextra-vector::integration distance_determinism_test::test_distance_bit_determinism_repetitions
        PASS [   0.013s] (139/256) contextra-vector::integration durable_gate::raw_durability_calls_only_in_durable_rs
        PASS [   0.027s] (140/256) contextra-vector::integration durable_save::erase_and_persist_removes_erased_vector_bytes
        PASS [   0.019s] (141/256) contextra-vector::integration durable_save::load_sweeps_stale_tmp_of_same_target_only
        PASS [   0.914s] (142/256) contextra-vector::integration durable_save::parallel_saves_to_same_target_do_not_collide
        PASS [   0.092s] (143/256) contextra-vector::integration durable_save::rename_failure_poisons_until_reload
        PASS [   0.090s] (144/256) contextra-vector::integration durable_save::save_leaves_no_tmp_and_is_loadable
        PASS [   3.345s] (145/256) contextra-vector::integration filtered_selectivity_recall::test_filtered_search_selectivity_recall
        PASS [   0.035s] (146/256) contextra-vector::integration finite_validation_edge_cases::bad_value_at_every_position_is_rejected
        PASS [   0.011s] (147/256) contextra-vector::integration finite_validation_edge_cases::clean_vectors_pass_for_all_lengths_and_alignments
        PASS [   0.010s] (148/256) contextra-vector::integration finite_validation_edge_cases::compute_distance_rejects_bad_input_in_either_argument
        PASS [   0.010s] (149/256) contextra-vector::integration finite_validation_edge_cases::empty_slice_is_valid
        PASS [   0.010s] (150/256) contextra-vector::integration finite_validation_edge_cases::error_text_is_unchanged
        PASS [   0.008s] (151/256) contextra-vector::integration golden_distance_oracle::test_bytes_kernel_equivalence_golden_table
        PASS [   0.008s] (152/256) contextra-vector::integration golden_distance_oracle::test_fault_and_edge_cases
        PASS [   0.010s] (153/256) contextra-vector::integration golden_distance_oracle::test_golden_table_values
        PASS [   0.010s] (154/256) contextra-vector::integration header_v4_migration_test::test_v2_empty_and_v1_roundtrip_compat
        PASS [   0.010s] (155/256) contextra-vector::integration header_v4_migration_test::test_v3_fixtures_128bit_build
        PASS [   0.028s] (156/256) contextra-vector::integration header_v4_migration_test::test_v4_bitflip_in_header_detected_by_trailer_crc
        PASS [   0.009s] (157/256) contextra-vector::integration header_v4_migration_test::test_v4_header_docid_width_mismatch_rejected
        PASS [   0.008s] (158/256) contextra-vector::integration header_v4_migration_test::test_v4_header_truncated_and_unknown_version
        PASS [   0.026s] (159/256) contextra-vector::integration header_v4_migration_test::test_v4_roundtrip_and_header_fields
        PASS [   0.525s] (160/256) contextra-vector::integration hnsw_edge_cases::test_concurrent_insert_during_search
        PASS [   0.011s] (161/256) contextra-vector::integration hnsw_edge_cases::test_deleted_node_not_returned_in_results
        PASS [   0.011s] (162/256) contextra-vector::integration hnsw_edge_cases::test_duplicate_vectors_tie_breaking
        PASS [   0.012s] (163/256) contextra-vector::integration hnsw_edge_cases::test_ef_construction_boundary
        PASS [   0.010s] (164/256) contextra-vector::integration hnsw_edge_cases::test_empty_index_search_returns_empty
        PASS [   0.066s] (165/256) contextra-vector::integration hnsw_edge_cases::test_max_elements_boundary
        PASS [   0.009s] (166/256) contextra-vector::integration hnsw_edge_cases::test_nan_in_embeddings_rejected
        PASS [   0.008s] (167/256) contextra-vector::integration hnsw_edge_cases::test_search_with_k_greater_than_index_size
        PASS [   0.011s] (168/256) contextra-vector::integration hnsw_edge_cases::test_single_element_index_returns_that_element
        PASS [   0.011s] (169/256) contextra-vector::integration hnsw_edge_cases::test_zero_vector_cosine
        PASS [   0.013s] (170/256) contextra-vector::integration hnsw_layer_determinism::test_hnsw_layer_determinism_different_seeds_different_layer_sequences
        PASS [   0.029s] (171/256) contextra-vector::integration hnsw_layer_determinism::test_hnsw_layer_determinism_same_seed_same_results
        PASS [   0.051s] (172/256) contextra-vector::integration hnsw_layer_determinism::test_hnsw_layer_distribution_m16
        PASS [   0.012s] (173/256) contextra-vector::integration hnsw_rebuild_connectivity_test::test_inv_vec_connectivity_1_reachable_after_compact
        PASS [   0.053s] (174/256) contextra-vector::integration hnsw_rebuild_search_consistency::test_hnsw_rebuild_snapshot_consistency_during_concurrent_search
        PASS [   0.010s] (175/256) contextra-vector::integration hnsw_scanner_purge_test::test_hard_purge_entry_point_and_last_node
        PASS [   0.009s] (176/256) contextra-vector::integration hnsw_scanner_purge_test::test_hard_purge_recall_and_search_safety
        PASS [   0.047s] (177/256) contextra-vector::integration hnsw_scanner_purge_test::test_persisted_file_byte_needle_and_unlink_when_empty
        PASS [   0.009s] (178/256) contextra-vector::integration hnsw_scanner_purge_test::test_sabotaged_purge_detected_by_scanner
        PASS [   0.010s] (179/256) contextra-vector::integration hnsw_scanner_purge_test::test_tombstone_vs_hard_purge
        PASS [   0.052s] (180/256) contextra-vector::integration hnsw_seed_determinism::test_hnsw_seed_determinism_different_seeds_different_layouts
        PASS [   0.054s] (181/256) contextra-vector::integration hnsw_seed_determinism::test_hnsw_seed_determinism_identical_indices
        PASS [   0.089s] (182/256) contextra-vector::integration hnsw_seed_determinism::test_hnsw_seed_determinism_rebuild_reproducibility
        PASS [   0.011s] (183/256) contextra-vector::integration hnsw_snapshot_delete_test::test_search_at_includes_node_deleted_after_snapshot
        PASS [   0.010s] (184/256) contextra-vector::integration hnsw_snapshot_delete_test::test_search_at_self_reference_not_deleted_before_snapshot
        PASS [   0.143s] (185/256) contextra-vector::integration k02_snapshot_rebuild_determinism::test_k02_snapshot_rebuild_determinism
        PASS [   0.010s] (186/256) contextra-vector::integration mmap_malformed_data_test::test_mmap_connection_len_overflow_returns_err
        PASS [   0.009s] (187/256) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_empty_file_returns_error
        PASS [   0.011s] (188/256) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_exact_file_sizes_no_panic
        PASS [   0.008s] (189/256) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_huge_node_count_no_panic
        PASS [   0.011s] (190/256) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_truncated_file_returns_error
        PASS [   0.009s] (191/256) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_wrong_magic_returns_error
        PASS [   0.009s] (192/256) contextra-vector::integration mmap_malformed_data_test::test_try_from_bytes_empty_slice_returns_error
        PASS [   0.010s] (193/256) contextra-vector::integration mmap_malformed_data_test::test_try_from_bytes_truncated_header_returns_error
        PASS [   0.008s] (194/256) contextra-vector::integration mmap_malformed_data_test::test_try_from_bytes_wrong_magic_returns_error
        PASS [   0.011s] (195/256) contextra-vector::integration mmap_malformed_data_test::test_try_from_bytes_wrong_version_returns_error
        PASS [   0.028s] (196/256) contextra-vector::integration mmap_neighbor_validation::corrupt_neighbor_id_is_skipped
        PASS [   0.008s] (197/256) contextra-vector::integration mmap_open_mode_test::calibration_beyond_payload_is_section_bounds
        PASS [   0.009s] (198/256) contextra-vector::integration mmap_open_mode_test::connections_before_node_region_end_is_offset_order
        PASS [   0.009s] (199/256) contextra-vector::integration mmap_open_mode_test::fast_skips_full_checksum_full_and_verify_integrity_detect_it
        PASS [   0.011s] (200/256) contextra-vector::integration mmap_open_mode_test::fast_still_detects_missing_trailer
        PASS [   0.009s] (201/256) contextra-vector::integration mmap_open_mode_test::node_region_beyond_payload_is_section_bounds
        PASS [   0.010s] (202/256) contextra-vector::integration mmap_open_mode_test::nodes_offset_inside_header_is_header_size
        PASS [   0.010s] (203/256) contextra-vector::integration mmap_open_mode_test::v2_pre_bias_layout_does_not_read_node_bytes_as_bias
        PASS [   0.009s] (204/256) contextra-vector::integration mmap_open_mode_test::v3_file_shorter_than_its_header_is_truncated_header
        PASS [   0.011s] (205/256) contextra-vector::integration mmap_open_mode_test::valid_v4_opens_in_both_modes
        PASS [   0.009s] (206/256) contextra-vector::integration nan_validation_policy::proof_compute_distance_trusted_never_scans_nan
        PASS [   0.011s] (207/256) contextra-vector::integration nan_validation_policy::proof_nan_in_query_rejected_at_search
        PASS [   0.009s] (208/256) contextra-vector::integration nan_validation_policy::proof_nan_rejected_at_insert
        PASS [   0.010s] (209/256) contextra-vector::integration nan_validation_policy::proof_valid_insert_after_nan_rejection
        PASS [   0.011s] (210/256) contextra-vector::integration nan_validation_policy::proof_validate_vector_covers_all_positions
        PASS [   0.008s] (211/256) contextra-vector::integration nan_validation_test::test_nan_infinity_strict_rejection
        PASS [   0.533s] (212/256) contextra-vector::integration partial_rebuild_recall::test_partial_rebuild_recall_regression
        PASS [   0.011s] (213/256) contextra-vector::integration partial_rebuild_veto_f02_guard::test_partial_rebuild_feature_gate_guard
        PASS [   0.015s] (214/256) contextra-vector::integration partial_rebuild_veto_f02_guard::test_veto_f02_guard_partial_rebuild_tombstone_pruning
        PASS [   0.019s] (215/256) contextra-vector::integration persistence_mutation_matrix_test::test_persistence_header_mutation_matrix
        PASS [   0.021s] (216/256) contextra-vector::integration persistence_mutation_matrix_test::test_persistence_section_mutation_matrix
        PASS [   0.009s] (217/256) contextra-vector::integration poisoning::test_inf_poisoning_prevention
        PASS [   0.009s] (218/256) contextra-vector::integration poisoning::test_nan_poisoning_prevention
        PASS [   0.009s] (219/256) contextra-vector::integration poisoning::test_neg_inf_poisoning_prevention
        PASS [   0.012s] (220/256) contextra-vector::integration poisoning::test_search_rejects_infinite_query_vector
        PASS [   0.009s] (221/256) contextra-vector::integration poisoning::test_search_rejects_nan_query_vector
        PASS [   0.011s] (222/256) contextra-vector::integration proptest_distance_quantize::prop_cosine_self_distance_is_zero
        PASS [   0.011s] (223/256) contextra-vector::integration proptest_distance_quantize::prop_dimension_mismatch_returns_err
        PASS [   0.016s] (224/256) contextra-vector::integration proptest_distance_quantize::prop_euclidean_non_negative
        PASS [   0.012s] (225/256) contextra-vector::integration proptest_distance_quantize::prop_sq8_quantize_dequantize_roundtrip
        PASS [   0.011s] (226/256) contextra-vector::integration proptest_distance_quantize::test_compute_distance_with_extreme_values_no_panic
        PASS [   0.011s] (227/256) contextra-vector::integration proptest_distance_quantize::test_cosine_zero_vector_is_handled
        PASS [   0.033s] (228/256) contextra-vector::integration quantizer_encapsulation_regression::test_quantizer_encapsulation_prevents_field_mutation
        PASS [   7.745s] (229/256) contextra-vector::integration ram_reduction::test_ram_reduction_4x
        PASS [   0.437s] (230/256) contextra-vector::integration recalibration::test_quantizer_recalibration
        PASS [   5.363s] (231/256) contextra-vector::integration recall::test_recall_at_10_above_95
        PASS [   6.525s] (232/256) contextra-vector::integration recall_vs_brute_force::recall_at_10_vs_brute_force_cosine
        PASS [   6.076s] (233/256) contextra-vector::integration recall_vs_brute_force::recall_at_10_vs_brute_force_dot_product
        PASS [   3.744s] (234/256) contextra-vector::integration recall_vs_brute_force::recall_at_10_vs_brute_force_euclidean
        PASS [   6.244s] (235/256) contextra-vector::integration recall_vs_brute_force::recall_at_1_vs_brute_force
        PASS [   0.009s] (236/256) contextra-vector::integration reconstruction_attack_test::test_reconstruction_attack_search_quality_baseline
        PASS [   0.008s] (237/256) contextra-vector::integration rollback::test_hnsw_rollback_to_tx_removes_nodes
        PASS [   0.026s] (238/256) contextra-vector::integration simd_numerical_audit::prop_simd_vs_f64_parity_random_vectors
        PASS [   0.010s] (239/256) contextra-vector::integration simd_numerical_audit::test_extreme_and_special_values
        PASS [   0.009s] (240/256) contextra-vector::integration simd_numerical_audit::test_simd_vs_scalar_vs_f64_all_metrics
        PASS [   0.008s] (241/256) contextra-vector::integration sq8_bias_calibration::test_sq8_bias_calibration_and_persistence
        PASS [   0.010s] (242/256) contextra-vector::integration sq8_error_bound_proptest::test_sq8_reconstruction_error_bound_proptest
        PASS [  14.754s] (243/256) contextra-vector::integration sq8_rerank_recall::test_sq8_rerank_recall_measurement
        PASS [   0.011s] (244/256) contextra-vector::integration vector_candidate_stream::test_determinism_identical_streams
        PASS [   0.011s] (245/256) contextra-vector::integration vector_candidate_stream::test_empty_index
        PASS [   0.012s] (246/256) contextra-vector::integration vector_candidate_stream::test_first_batch_lazy
        PASS [   0.029s] (247/256) contextra-vector::integration vector_candidate_stream::test_full_exhaustion_200_vectors
        PASS [   0.011s] (248/256) contextra-vector::integration vector_candidate_stream::test_seq_no_snapshot
        PASS [   0.012s] (249/256) contextra-vector::integration vector_candidate_stream::test_with_batch_size_zero
        PASS [   0.009s] (250/256) contextra-vector::loom_quantizer_race_test normal_tests::test_sq8_parallel_insert_no_corruption
        PASS [   0.009s] (251/256) contextra-vector::loom_quantizer_race_test normal_tests::test_sync_insert_search_rebuild_swap_model
        PASS [   0.008s] (252/256) contextra-vector::loom_quantizer_race_test normal_tests::test_sync_remove_search_visibility_model
        PASS [   0.010s] (253/256) contextra-vector::loom_quantizer_race_test normal_tests::test_sync_snapshot_pin_compact_seq_log_model
        PASS [   0.009s] (254/256) contextra-vector::mmap_toctou_test run_subcommand_target
        PASS [   0.039s] (255/256) contextra-vector::mmap_toctou_test test_mmap_toctou_deletion_succeeds_safely
        PASS [   0.066s] (256/256) contextra-vector::mmap_toctou_test test_mmap_toctou_truncation_causes_sigbus
────────────
     Summary [  69.542s] 256 tests run: 256 passed, 0 skipped

##### doc: cargo test --release -p contextra-vector --locked --no-fail-fast --doc --features docid-128,mmap,ports-compat
    Finished `release` profile [optimized] target(s) in 1.95s
   Doc-tests contextra_vector

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

```

## `stress__simd` - UNGUELTIG

101 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 7 Laeufe [nextest] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar)

```
        PASS [   0.031s] ( 24/101) contextra-simd::building_block_conformance test_building_block_injectable_dispatcher_contract
        PASS [   0.028s] ( 25/101) contextra-simd::differential_tests test_sequential_dimensions_cosine_similarity_parts_u8
        PASS [   0.029s] ( 26/101) contextra-simd::differential_tests test_sequential_dimensions_cosine_f32
        PASS [   0.036s] ( 27/101) contextra-simd::building_block_conformance test_building_block_safe_api_and_validation
        PASS [   0.020s] ( 28/101) contextra-simd::differential_tests test_sequential_dimensions_dot_product_f32_bytes
        PASS [   0.025s] ( 29/101) contextra-simd::differential_tests test_sequential_dimensions_dot_product_f32
        PASS [   0.045s] ( 30/101) contextra-simd::all_finite_differential every_forced_target_matches_reference
        PASS [   0.044s] ( 31/101) contextra-simd::all_finite_differential validate_vector_matches_reference_on_random_bits
        PASS [   0.037s] ( 32/101) contextra-simd::differential_tests test_sequential_dimensions_cosine_similarity_parts_f32_u8
        PASS [   0.052s] ( 33/101) contextra-simd::all_finite_differential bad_value_at_every_position_for_all_targets
        PASS [   0.027s] ( 34/101) contextra-simd::differential_tests test_sequential_dimensions_dot_product_f32_u8
        PASS [   0.022s] ( 35/101) contextra-simd::differential_tests test_sequential_dimensions_euclidean_f32_bytes
        PASS [   0.024s] ( 36/101) contextra-simd::differential_tests test_sequential_dimensions_euclidean_f32
        PASS [   0.011s] ( 37/101) contextra-simd::edge_cases_tests test_denormal_float_handling
        PASS [   0.036s] ( 38/101) contextra-simd::differential_tests test_sequential_dimensions_dot_product_u8
        PASS [   0.032s] ( 39/101) contextra-simd::differential_tests test_sequential_dimensions_euclidean_sq_f32_u8
        PASS [   0.031s] ( 40/101) contextra-simd::differential_tests test_sequential_dimensions_euclidean_sq_u8
        PASS [   0.025s] ( 41/101) contextra-simd::differential_tests test_unaligned_slice_windows_f32
        PASS [   0.028s] ( 42/101) contextra-simd::differential_tests test_unaligned_f32_bytes_slice_windows
        PASS [   0.029s] ( 43/101) contextra-simd::differential_tests test_sequential_dimensions_normalize_inplace
        PASS [   0.025s] ( 44/101) contextra-simd::edge_cases_tests test_compute_distance_rejects_nan_and_inf
        PASS [   0.026s] ( 45/101) contextra-simd::edge_cases_tests test_compute_distance_trusted_all_supported_metrics
        PASS [   0.018s] ( 46/101) contextra-simd::edge_cases_tests test_empty_vectors_handling
        PASS [   0.029s] ( 47/101) contextra-simd::edge_cases_tests test_compute_distance_f32_bytes_trusted_all_supported_metrics
        PASS [   0.020s] ( 48/101) contextra-simd::edge_cases_tests test_identical_vectors_cosine_and_euclidean
        PASS [   0.032s] ( 49/101) contextra-simd::differential_tests test_unaligned_slice_windows_u8
        PASS [   0.013s] ( 50/101) contextra-simd::edge_cases_tests test_inv_simd_determinism_1
        PASS [   0.075s] ( 51/101) contextra-simd::all_finite_differential validate_vector_matches_is_finite_reference
        PASS [   0.034s] ( 52/101) contextra-simd::edge_cases_tests test_dimension_mismatch_error
        PASS [   0.025s] ( 53/101) contextra-simd::edge_cases_tests test_inv_simd_align_1
        PASS [   0.017s] ( 54/101) contextra-simd::edge_cases_tests test_nan_detection_in_vector
        PASS [   0.018s] ( 55/101) contextra-simd::edge_cases_tests test_large_magnitudes_handling
        PASS [   0.035s] ( 56/101) contextra-simd::edge_cases_tests test_infinity_detection_in_vector
        PASS [   0.026s] ( 57/101) contextra-simd::edge_cases_tests test_inv_simd_finite_1
        PASS [   0.016s] ( 58/101) contextra-simd::edge_cases_tests test_validate_vector_empty_and_large_valid_slices
        PASS [   0.019s] ( 59/101) contextra-simd::edge_cases_tests test_u8_max_accumulation_without_overflow
        PASS [   0.024s] ( 60/101) contextra-simd::edge_cases_tests test_scalar_reference_functions_directly
        PASS [   0.029s] ( 61/101) contextra-simd::edge_cases_tests test_orthogonal_vectors_cosine
        PASS [   0.032s] ( 62/101) contextra-simd::edge_cases_tests test_opposite_vectors_cosine
        PASS [   0.019s] ( 63/101) contextra-simd::edge_cases_tests test_zero_vector_cosine_distance
        PASS [   0.025s] ( 64/101) contextra-simd::edge_cases_tests test_validate_vector_nan_and_inf_at_boundary_indices
        PASS [   0.017s] ( 65/101) contextra-simd::kernel_reference_tests test_explicit_lengths_f32_bytes_all_kernels
        PASS [   0.027s] ( 66/101) contextra-simd::edge_cases_tests test_struct_debug_and_copy_traits
        PASS [   0.032s] ( 67/101) contextra-simd::edge_cases_tests test_scalar_functions_zero_length_and_single_element_slices
        PASS [   0.033s] ( 68/101) contextra-simd::edge_cases_tests test_single_element_vectors
        PASS [   0.038s] ( 69/101) contextra-simd::edge_cases_tests test_normalize_inplace_edge_cases
        PASS [   0.018s] ( 70/101) contextra-simd::kernel_reference_tests test_unaligned_slices_all_lengths
        PASS [   0.029s] ( 71/101) contextra-simd::kernel_reference_tests test_explicit_lengths_f32_all_kernels
        PASS [   0.025s] ( 72/101) contextra-simd::kernel_reference_tests test_proptest_fixed_seed_u8
        PASS [   0.022s] ( 73/101) contextra-simd::quantized_and_mixed_precision_tests test_cosine_similarity_parts_u8_varying_vector_magnitudes
        PASS [   0.033s] ( 74/101) contextra-simd::kernel_reference_tests test_explicit_lengths_u8_all_kernels
        PASS [   0.024s] ( 75/101) contextra-simd::quantized_and_mixed_precision_tests test_avx512_vnni_dpbusd_signed_unsigned_wrapping_semantics
        PASS [   0.022s] ( 76/101) contextra-simd::quantized_and_mixed_precision_tests test_u8_dot_product_large_range_values
        PASS [   0.029s] ( 77/101) contextra-simd::quantized_and_mixed_precision_tests test_dequantized_euclidean_distance_f32_u8
        PASS [   0.023s] ( 78/101) contextra-simd::quantized_and_mixed_precision_tests test_u8_metrics_all_ones_inputs
        PASS [   0.029s] ( 79/101) contextra-simd::quantized_and_mixed_precision_tests test_euclidean_distance_sq_f32_u8_per_dimension_alphas_and_mins
        PASS [   0.028s] ( 80/101) contextra-simd::quantized_and_mixed_precision_tests test_normalized_vector_self_cosine_distance_is_zero
        PASS [   0.028s] ( 81/101) contextra-simd::quantized_and_mixed_precision_tests test_mixed_precision_dot_product_f32_u8_differential
        PASS [   0.041s] ( 82/101) contextra-simd::kernel_reference_tests test_proptest_fixed_seed_f32
        PASS [   0.040s] ( 83/101) contextra-simd::quantized_and_mixed_precision_tests test_sq8_quantization_reconstruction_accuracy
        PASS [   0.040s] ( 84/101) contextra-simd::quantized_and_mixed_precision_tests test_u8_metrics_all_zero_inputs
        PASS [   0.014s] ( 85/101) contextra-simd::simd_cross_validation test_s3_overflow_behavior
        PASS [   0.044s] ( 86/101) contextra-simd::quantized_and_mixed_precision_tests test_mixed_precision_cosine_similarity_parts_f32_u8
        PASS [   0.032s] ( 87/101) contextra-simd::simd_cross_validation simd_vs_scalar_cosine_similarity_parts_u8
        PASS [   0.027s] ( 88/101) contextra-simd::simd_cross_validation test_s2_l2_distance_correctness
        PASS [   0.029s] ( 89/101) contextra-simd::simd_cross_validation test_s1_zero_vector_and_l2_norm
        PASS [   0.042s] ( 90/101) contextra-simd::simd_cross_validation simd_vs_scalar_dot_product_u8
        PASS [   0.036s] ( 91/101) contextra-simd::simd_cross_validation simd_vs_scalar_euclidean_sq_u8
        PASS [   0.022s] ( 92/101) contextra-simd::simd_cross_validation test_simd_remainder_boundary_lengths_u8
        PASS [   0.022s] ( 93/101) contextra-simd::simd_cross_validation test_simd_remainder_boundary_lengths_f32
        PASS [   0.066s] ( 94/101) contextra-simd::simd_cross_validation simd_vs_scalar_euclidean_f32_bytes
        PASS [   0.084s] ( 95/101) contextra-simd::simd_cross_validation simd_vs_scalar_cosine_f32
        PASS [   0.068s] ( 96/101) contextra-simd::simd_cross_validation simd_vs_scalar_u8_1_to_4097_unaligned
        PASS [   0.101s] ( 97/101) contextra-simd::simd_cross_validation simd_vs_scalar_dot_product_f32
        PASS [   0.106s] ( 98/101) contextra-simd::simd_cross_validation simd_vs_scalar_euclidean_f32
        PASS [   0.121s] ( 99/101) contextra-simd::simd_cross_validation simd_vs_scalar_cosine_f32_bytes
        PASS [   0.133s] (100/101) contextra-simd::simd_cross_validation simd_vs_scalar_dot_product_f32_bytes
        PASS [   0.151s] (101/101) contextra-simd::simd_cross_validation test_s4_1000_pairs_equivalence_threshold
────────────
     Summary [   0.314s] 101 tests run: 101 passed, 0 skipped

##### ign: cargo nextest run --release -p contextra-simd --locked --no-fail-fast --retries 0 --color never --status-level pass --no-tests pass --lib --test all_finite_differential --test building_block_conformance --test differential_tests --test edge_cases_tests --test kernel_reference_tests --test quantized_and_mixed_precision_tests --test simd_cross_validation --run-ignored all --test-threads 1
    Finished `release` profile [optimized] target(s) in 1.74s
────────────
 Nextest run ID 0a600d12-2e3c-4597-901d-f412fc46b42c with nextest profile: default
    Starting 101 tests across 8 binaries
        PASS [   0.052s] (  1/101) contextra-simd dispatch::tests::test_bitwise_reproducibility_fixed_path
        PASS [   0.051s] (  2/101) contextra-simd dispatch::tests::test_direct_avx2_u8_kernels_vs_scalar
        PASS [   0.048s] (  3/101) contextra-simd dispatch::tests::test_direct_avx512bw_u8_kernels_vs_scalar
        PASS [   0.047s] (  4/101) contextra-simd dispatch::tests::test_direct_avx512vnni_u8_kernels_vs_scalar
        PASS [   0.048s] (  5/101) contextra-simd dispatch::tests::test_dispatch_override_setter_and_getter
        PASS [   0.047s] (  6/101) contextra-simd dispatch::tests::test_dispatch_override_toggle_cycle
        PASS [   0.048s] (  7/101) contextra-simd dispatch::tests::test_forced_avx2_if_available
        PASS [   0.047s] (  8/101) contextra-simd dispatch::tests::test_forced_avx512_if_available
        PASS [   0.048s] (  9/101) contextra-simd dispatch::tests::test_forced_neon_if_available
        PASS [   0.051s] ( 10/101) contextra-simd dispatch::tests::test_forced_scalar_path_cosine
        PASS [   0.051s] ( 11/101) contextra-simd dispatch::tests::test_forced_scalar_path_dot_product
        PASS [   0.049s] ( 12/101) contextra-simd dispatch::tests::test_forced_scalar_path_euclidean
        PASS [   0.047s] ( 13/101) contextra-simd dispatch::tests::test_forced_scalar_path_f32_bytes
        PASS [   0.053s] ( 14/101) contextra-simd dispatch::tests::test_forced_scalar_path_high_level_facades
        PASS [   0.050s] ( 15/101) contextra-simd dispatch::tests::test_forced_scalar_path_u8_metrics
        PASS [   0.050s] ( 16/101) contextra-simd dispatch::tests::test_kernel_table_and_dispatcher_select_identical_kernels
        PASS [   0.050s] ( 17/101) contextra-simd dispatch::tests::test_unsupported_forced_path_rejection
        PASS [   0.055s] ( 18/101) contextra-simd dispatch::tests::test_vnni_dpbusd_bias_correction_algebraic_model
        PASS [   0.180s] ( 19/101) contextra-simd::all_finite_differential bad_value_at_every_position_for_all_targets
        PASS [   0.103s] ( 20/101) contextra-simd::all_finite_differential every_forced_target_matches_reference
        PASS [   0.054s] ( 21/101) contextra-simd::all_finite_differential reference_and_bit_predicate_agree_on_all_exponent_classes
        PASS [   0.168s] ( 22/101) contextra-simd::all_finite_differential validate_vector_matches_is_finite_reference
        PASS [   0.160s] ( 23/101) contextra-simd::all_finite_differential validate_vector_matches_reference_on_random_bits
        PASS [   0.050s] ( 24/101) contextra-simd::building_block_conformance test_building_block_byte_slice_and_trusted_fast_path
        PASS [   0.051s] ( 25/101) contextra-simd::building_block_conformance test_building_block_injectable_dispatcher_contract
        PASS [   0.049s] ( 26/101) contextra-simd::building_block_conformance test_building_block_safe_api_and_validation
        PASS [   0.049s] ( 27/101) contextra-simd::differential_tests test_multiple_prng_seeds_f32_metrics
        PASS [   0.052s] ( 28/101) contextra-simd::differential_tests test_multiple_prng_seeds_u8_metrics
        PASS [   0.051s] ( 29/101) contextra-simd::differential_tests test_sequential_dimensions_cosine_f32
        PASS [   0.053s] ( 30/101) contextra-simd::differential_tests test_sequential_dimensions_cosine_f32_bytes
        PASS [   0.055s] ( 31/101) contextra-simd::differential_tests test_sequential_dimensions_cosine_similarity_parts_f32_u8
        PASS [   0.061s] ( 32/101) contextra-simd::differential_tests test_sequential_dimensions_cosine_similarity_parts_u8
        PASS [   0.052s] ( 33/101) contextra-simd::differential_tests test_sequential_dimensions_dot_product_f32
        PASS [   0.056s] ( 34/101) contextra-simd::differential_tests test_sequential_dimensions_dot_product_f32_bytes
        PASS [   0.051s] ( 35/101) contextra-simd::differential_tests test_sequential_dimensions_dot_product_f32_u8
        PASS [   0.051s] ( 36/101) contextra-simd::differential_tests test_sequential_dimensions_dot_product_u8
        PASS [   0.052s] ( 37/101) contextra-simd::differential_tests test_sequential_dimensions_euclidean_f32
        PASS [   0.051s] ( 38/101) contextra-simd::differential_tests test_sequential_dimensions_euclidean_f32_bytes
        PASS [   0.052s] ( 39/101) contextra-simd::differential_tests test_sequential_dimensions_euclidean_sq_f32_u8
        PASS [   0.049s] ( 40/101) contextra-simd::differential_tests test_sequential_dimensions_euclidean_sq_u8
        PASS [   0.050s] ( 41/101) contextra-simd::differential_tests test_sequential_dimensions_normalize_inplace
        PASS [   0.048s] ( 42/101) contextra-simd::differential_tests test_unaligned_f32_bytes_slice_windows
        PASS [   0.049s] ( 43/101) contextra-simd::differential_tests test_unaligned_slice_windows_f32
        PASS [   0.048s] ( 44/101) contextra-simd::differential_tests test_unaligned_slice_windows_u8
        PASS [   0.051s] ( 45/101) contextra-simd::edge_cases_tests test_compute_distance_f32_bytes_trusted_all_supported_metrics
        PASS [   0.052s] ( 46/101) contextra-simd::edge_cases_tests test_compute_distance_rejects_nan_and_inf
        PASS [   0.052s] ( 47/101) contextra-simd::edge_cases_tests test_compute_distance_trusted_all_supported_metrics
        PASS [   0.051s] ( 48/101) contextra-simd::edge_cases_tests test_denormal_float_handling
        PASS [   0.048s] ( 49/101) contextra-simd::edge_cases_tests test_dimension_mismatch_error
        PASS [   0.050s] ( 50/101) contextra-simd::edge_cases_tests test_empty_vectors_handling
        PASS [   0.048s] ( 51/101) contextra-simd::edge_cases_tests test_identical_vectors_cosine_and_euclidean
        PASS [   0.050s] ( 52/101) contextra-simd::edge_cases_tests test_infinity_detection_in_vector
        PASS [   0.054s] ( 53/101) contextra-simd::edge_cases_tests test_inv_simd_align_1
        PASS [   0.053s] ( 54/101) contextra-simd::edge_cases_tests test_inv_simd_determinism_1
        PASS [   0.049s] ( 55/101) contextra-simd::edge_cases_tests test_inv_simd_finite_1
        PASS [   0.053s] ( 56/101) contextra-simd::edge_cases_tests test_large_magnitudes_handling
        PASS [   0.050s] ( 57/101) contextra-simd::edge_cases_tests test_nan_detection_in_vector
        PASS [   0.049s] ( 58/101) contextra-simd::edge_cases_tests test_normalize_inplace_edge_cases
        PASS [   0.054s] ( 59/101) contextra-simd::edge_cases_tests test_opposite_vectors_cosine
        PASS [   0.050s] ( 60/101) contextra-simd::edge_cases_tests test_orthogonal_vectors_cosine
        PASS [   0.052s] ( 61/101) contextra-simd::edge_cases_tests test_scalar_functions_zero_length_and_single_element_slices
        PASS [   0.049s] ( 62/101) contextra-simd::edge_cases_tests test_scalar_reference_functions_directly
        PASS [   0.048s] ( 63/101) contextra-simd::edge_cases_tests test_single_element_vectors
        PASS [   0.048s] ( 64/101) contextra-simd::edge_cases_tests test_struct_debug_and_copy_traits
        PASS [   0.048s] ( 65/101) contextra-simd::edge_cases_tests test_u8_max_accumulation_without_overflow
        PASS [   0.048s] ( 66/101) contextra-simd::edge_cases_tests test_validate_vector_empty_and_large_valid_slices
        PASS [   0.050s] ( 67/101) contextra-simd::edge_cases_tests test_validate_vector_nan_and_inf_at_boundary_indices
        PASS [   0.048s] ( 68/101) contextra-simd::edge_cases_tests test_zero_vector_cosine_distance
        PASS [   0.048s] ( 69/101) contextra-simd::kernel_reference_tests test_explicit_lengths_f32_all_kernels
        PASS [   0.049s] ( 70/101) contextra-simd::kernel_reference_tests test_explicit_lengths_f32_bytes_all_kernels
        PASS [   0.048s] ( 71/101) contextra-simd::kernel_reference_tests test_explicit_lengths_u8_all_kernels
        PASS [   0.074s] ( 72/101) contextra-simd::kernel_reference_tests test_proptest_fixed_seed_f32
        PASS [   0.056s] ( 73/101) contextra-simd::kernel_reference_tests test_proptest_fixed_seed_u8
        PASS [   0.051s] ( 74/101) contextra-simd::kernel_reference_tests test_unaligned_slices_all_lengths
        PASS [   0.049s] ( 75/101) contextra-simd::quantized_and_mixed_precision_tests test_avx512_vnni_dpbusd_signed_unsigned_wrapping_semantics
        PASS [   0.048s] ( 76/101) contextra-simd::quantized_and_mixed_precision_tests test_cosine_similarity_parts_u8_varying_vector_magnitudes
        PASS [   0.052s] ( 77/101) contextra-simd::quantized_and_mixed_precision_tests test_dequantized_euclidean_distance_f32_u8
        PASS [   0.048s] ( 78/101) contextra-simd::quantized_and_mixed_precision_tests test_euclidean_distance_sq_f32_u8_per_dimension_alphas_and_mins
        PASS [   0.051s] ( 79/101) contextra-simd::quantized_and_mixed_precision_tests test_mixed_precision_cosine_similarity_parts_f32_u8
        PASS [   0.051s] ( 80/101) contextra-simd::quantized_and_mixed_precision_tests test_mixed_precision_dot_product_f32_u8_differential
        PASS [   0.048s] ( 81/101) contextra-simd::quantized_and_mixed_precision_tests test_normalized_vector_self_cosine_distance_is_zero
        PASS [   0.041s] ( 82/101) contextra-simd::quantized_and_mixed_precision_tests test_sq8_quantization_reconstruction_accuracy
        PASS [   0.011s] ( 83/101) contextra-simd::quantized_and_mixed_precision_tests test_u8_dot_product_large_range_values
        PASS [   0.007s] ( 84/101) contextra-simd::quantized_and_mixed_precision_tests test_u8_metrics_all_ones_inputs
        PASS [   0.007s] ( 85/101) contextra-simd::quantized_and_mixed_precision_tests test_u8_metrics_all_zero_inputs
        PASS [   0.039s] ( 86/101) contextra-simd::simd_cross_validation simd_vs_scalar_cosine_f32
        PASS [   0.040s] ( 87/101) contextra-simd::simd_cross_validation simd_vs_scalar_cosine_f32_bytes
        PASS [   0.011s] ( 88/101) contextra-simd::simd_cross_validation simd_vs_scalar_cosine_similarity_parts_u8
        PASS [   0.042s] ( 89/101) contextra-simd::simd_cross_validation simd_vs_scalar_dot_product_f32
        PASS [   0.040s] ( 90/101) contextra-simd::simd_cross_validation simd_vs_scalar_dot_product_f32_bytes
        PASS [   0.014s] ( 91/101) contextra-simd::simd_cross_validation simd_vs_scalar_dot_product_u8
        PASS [   0.043s] ( 92/101) contextra-simd::simd_cross_validation simd_vs_scalar_euclidean_f32
        PASS [   0.038s] ( 93/101) contextra-simd::simd_cross_validation simd_vs_scalar_euclidean_f32_bytes
        PASS [   0.013s] ( 94/101) contextra-simd::simd_cross_validation simd_vs_scalar_euclidean_sq_u8
        PASS [   0.016s] ( 95/101) contextra-simd::simd_cross_validation simd_vs_scalar_u8_1_to_4097_unaligned
        PASS [   0.007s] ( 96/101) contextra-simd::simd_cross_validation test_s1_zero_vector_and_l2_norm
        PASS [   0.008s] ( 97/101) contextra-simd::simd_cross_validation test_s2_l2_distance_correctness
        PASS [   0.010s] ( 98/101) contextra-simd::simd_cross_validation test_s3_overflow_behavior
        PASS [   0.064s] ( 99/101) contextra-simd::simd_cross_validation test_s4_1000_pairs_equivalence_threshold
        PASS [   0.008s] (100/101) contextra-simd::simd_cross_validation test_simd_remainder_boundary_lengths_f32
        PASS [   0.008s] (101/101) contextra-simd::simd_cross_validation test_simd_remainder_boundary_lengths_u8
────────────
     Summary [   5.041s] 101 tests run: 101 passed, 0 skipped

##### doc: cargo test --release -p contextra-simd --locked --no-fail-fast --doc
    Finished `release` profile [optimized] target(s) in 0.20s
   Doc-tests contextra_simd

running 2 tests
test crates/contextra-simd/src/lib.rs - compute_distance (line 116) ... ok
test crates/contextra-simd/src/lib.rs - validate_vector (line 77) ... ok

test result: ok. 2 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.35s

```

## `stress__graph` - UNGUELTIG

236 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 7 Laeufe [nextest] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar)

```
        PASS [   0.009s] ( 49/236) contextra-graph csr::tests::basic_tests::test_sentinel_representation_no_value_cases
        PASS [   0.008s] ( 50/236) contextra-graph csr::tests::basic_tests::test_suspicious_txid_does_not_silently_overwrite
        PASS [   0.008s] ( 51/236) contextra-graph csr::tests::basic_tests::test_suspicious_txid_is_accepted_in_release
        PASS [   0.007s] ( 52/236) contextra-graph csr::tests::bitemporal_tests::test_entity_multiple_hyperedges
        PASS [   0.008s] ( 53/236) contextra-graph csr::tests::bitemporal_tests::test_hyperedge_doc_and_entity_rcu_atomicity
        PASS [   0.008s] ( 54/236) contextra-graph csr::tests::bitemporal_tests::test_hyperedge_insertion_and_lookup
        PASS [   0.008s] ( 55/236) contextra-graph csr::tests::bitemporal_tests::test_hyperedge_memory_estimation
        PASS [   0.008s] ( 56/236) contextra-graph csr::tests::bitemporal_tests::test_hyperedge_multiple_participants
        PASS [   0.007s] ( 57/236) contextra-graph csr::tests::bitemporal_tests::test_hyperedge_nonexistent_entity
        PASS [   0.008s] ( 58/236) contextra-graph csr::tests::bitemporal_tests::test_hyperedge_rcu_concurrent_compaction_consistency
        PASS [   0.007s] ( 59/236) contextra-graph csr::tests::bitemporal_tests::test_ppr_read_contract_stub
        PASS [   0.017s] ( 60/236) contextra-graph csr::tests::bitemporal_tests::test_rcu_concurrent_readers_never_block_during_compaction
        PASS [   0.041s] ( 61/236) contextra-graph csr::tests::bitemporal_tests::test_rcu_snapshot_isolation_no_torn_reads
        PASS [   0.008s] ( 62/236) contextra-graph csr::tests::bitemporal_tests::test_source_doc_id_provenance_and_compact_isolation
        PASS [   0.009s] ( 63/236) contextra-graph csr::tests::graph_index_tests::test_bitemporal_independent_axis_evaluation
        PASS [   0.008s] ( 64/236) contextra-graph csr::tests::graph_index_tests::test_bitemporal_regression_pure_tx_time_unchanged
        PASS [   0.009s] ( 65/236) contextra-graph csr::tests::graph_index_tests::test_csr_is_entity_deleted_returns_false_for_live_entity
        PASS [   1.467s] ( 66/236) contextra-graph csr::tests::graph_index_tests::test_hub_node_bfs_capped_at_max_visited_nodes
        PASS [   0.008s] ( 67/236) contextra-graph csr::tests::graph_index_tests::test_insert_entity_direct_and_edge_direct_CASE_and_boundaries
        PASS [   0.010s] ( 68/236) contextra-graph csr::tests::graph_index_tests::test_load_from_storage_CASE_legacy_f32_weight_and_invalid_key
        PASS [   0.009s] ( 69/236) contextra-graph csr::tests::graph_index_tests::test_pagerank_CASE_empty_graph_and_isolated_node
        PASS [   0.010s] ( 70/236) contextra-graph csr::tests::graph_index_tests::test_persist_entity_edge_delete_persistence_CASE_direct_calls
        PASS [   0.053s] ( 71/236) contextra-graph csr::tests::graph_index_tests::test_prop_csr_offset_array_structural_consistency
        PASS [   0.009s] ( 72/236) contextra-graph csr::tests::graph_index_tests::test_serialization_roundtrip_CASE_persisted_edge_payload
        PASS [   0.009s] ( 73/236) contextra-graph csr::tests::graph_index_tests::test_set_storage_and_with_config_and_storage_CASE_initialization
        PASS [   0.009s] ( 74/236) contextra-graph csr::tests::graph_index_tests::test_traverse_CASE_exceeds_max_hops_returns_invalid_input
        PASS [   0.009s] ( 75/236) contextra-graph csr::tests::graph_index_tests::test_traverse_at_time_CASE_saturating_max_hops
        PASS [   0.008s] ( 76/236) contextra-graph csr::tests::graph_index_tests::test_traverse_max_hops_exceeded_emits_warning
        PASS [   0.008s] ( 77/236) contextra-graph csr::tests::mutation_sequence_tests::test_csr_mutation_sequence_equivalence
        PASS [   0.007s] ( 78/236) contextra-graph csr::tests::persistence_tests::test_add_bidirectional
        PASS [   0.008s] ( 79/236) contextra-graph csr::tests::persistence_tests::test_compact_async_CASE_dirty_and_clean_states
        PASS [   0.010s] ( 80/236) contextra-graph csr::tests::persistence_tests::test_concurrent_add_edge
        PASS [   0.008s] ( 81/236) contextra-graph csr::tests::persistence_tests::test_csr_graph_traverse_at_filtering
        PASS [   0.010s] ( 82/236) contextra-graph csr::tests::persistence_tests::test_graph_edges_survive_storage_roundtrip
        PASS [   0.008s] ( 83/236) contextra-graph csr::tests::persistence_tests::test_last_tx_id_tracking
        PASS [   0.008s] ( 84/236) contextra-graph csr::tests::persistence_tests::test_multi_traverse_keeps_highest_score_per_entity
        PASS [   0.008s] ( 85/236) contextra-graph csr::tests::persistence_tests::test_node_budgeted_cyclic_traversal_termination
        PASS [   0.010s] ( 86/236) contextra-graph csr::tests::persistence_tests::test_pagerank_linear_chain
        PASS [   0.030s] ( 87/236) contextra-graph csr::tests::persistence_tests::test_prop_add_edge_rollback_no_index_growth
        PASS [   0.022s] ( 88/236) contextra-graph csr::tests::persistence_tests::test_prop_csr_graph_traverse_at_consistency
        PASS [   0.010s] ( 89/236) contextra-graph csr::tests::persistence_tests::test_prop_edge_visible_monotone
        PASS [   0.024s] ( 90/236) contextra-graph csr::tests::persistence_tests::test_prop_traverse_at_time_never_panics
        PASS [   0.010s] ( 91/236) contextra-graph csr::tests::persistence_tests::test_remove_edge_uncompacted_and_compacted
        PASS [   0.009s] ( 92/236) contextra-graph csr::tests::persistence_tests::test_staged_edges_invisible_to_concurrent_readers
        PASS [   0.008s] ( 93/236) contextra-graph csr::tests::persistence_tests::test_traverse_at_time_exact_boundary_off_by_one
        PASS [   0.010s] ( 94/236) contextra-graph csr::tests::persistence_tests::test_traverse_at_time_unbounded_validity
        PASS [   0.008s] ( 95/236) contextra-graph csr::tests::persistence_tests::test_traverse_handles_cycles_without_infinite_loop
        PASS [   0.008s] ( 96/236) contextra-graph erasure::tests::graph_erasure_removes_edges_hyperedges_and_passes_scanner
        PASS [   0.010s] ( 97/236) contextra-graph hyperedge::tests::test_concurrent_consolidation_nodes_guard_deadlock_freedom
        PASS [   0.007s] ( 98/236) contextra-graph hyperedge::tests::test_consolidation_nodes_guard_try_acquire
        PASS [   0.007s] ( 99/236) contextra-graph hyperedge::tests::test_hyperedge_bincode_serialization_roundtrip
        PASS [   0.009s] (100/236) contextra-graph hyperedge::tests::test_hyperedge_id_methods_and_traits
        PASS [   0.008s] (101/236) contextra-graph hyperedge::tests::test_hyperedge_legacy_deserialization_fallback
        PASS [   0.008s] (102/236) contextra-graph hyperedge::tests::test_hyperedge_prefix_constants
        PASS [   0.008s] (103/236) contextra-graph hyperedge::tests::test_role_id_methods_and_traits
        PASS [   0.011s] (104/236) contextra-graph hyperedge::tests::test_sort_dedup_entities_canonical_order
        PASS [   0.008s] (105/236) contextra-graph hyperedge::tests::test_validation_insufficient_participants
        PASS [   0.007s] (106/236) contextra-graph hyperedge::tests::test_validation_invalid_weights
        PASS [   0.009s] (107/236) contextra-graph hyperedge::tests::test_validation_valid_participants
        PASS [   0.010s] (108/236) contextra-graph hyperedge::tests::test_with_child_edge_ids_sorting_dedup_and_self_removal
        PASS [   0.007s] (109/236) contextra-graph path_rag::tests::test_default_sufficiency_threshold_meets_minimum_bound
        PASS [   0.008s] (110/236) contextra-graph path_rag::tests::test_find_all_paths_multi_hop
        PASS [   0.010s] (111/236) contextra-graph path_rag::tests::test_find_path_direct_edge
        PASS [   0.008s] (112/236) contextra-graph path_rag::tests::test_find_path_multi_hop
        PASS [   0.007s] (113/236) contextra-graph path_rag::tests::test_find_path_same_node
        PASS [   0.008s] (114/236) contextra-graph path_rag::tests::test_find_path_unreachable_returns_none
        PASS [   0.009s] (115/236) contextra-graph path_rag::tests::test_find_path_zero_max_hops
        PASS [   0.008s] (116/236) contextra-graph path_rag::tests::test_forward_push_ppr_binary_graph
        PASS [   0.008s] (117/236) contextra-graph path_rag::tests::test_forward_push_ppr_empty_seeds
        PASS [   0.009s] (118/236) contextra-graph path_rag::tests::test_forward_push_ppr_hyperedge_expansion_and_decay
        PASS [   0.008s] (119/236) contextra-graph path_rag::tests::test_forward_push_ppr_self_participant_filtered
        PASS [   0.011s] (120/236) contextra-graph path_rag::tests::test_fusion_and_signalkind_non_modification_contract
        PASS [   0.009s] (121/236) contextra-graph path_rag::tests::test_hyperedge_expansion_disabled_by_default
        PASS [   0.010s] (122/236) contextra-graph path_rag::tests::test_hyperedge_expansion_enabled_finds_path_via_hyperedge_only
        PASS [   0.008s] (123/236) contextra-graph path_rag::tests::test_hyperedge_weight_discount_applied_correctly
        PASS [   0.010s] (124/236) contextra-graph path_rag::tests::test_path_rag_engine_with_real_csr_graph_hyperedges
        PASS [   0.009s] (125/236) contextra-graph path_rag::tests::test_ppr_params_defaults
        PASS [   0.008s] (126/236) contextra-graph path_rag::tests::test_rrf_signal_filters_by_sufficiency
        PASS [   0.009s] (127/236) contextra-graph path_rag::tests::test_self_referencing_hyperedge_no_infinite_loop
        PASS [   0.010s] (128/236) contextra-graph path_rag::tests::test_sufficiency_gate_filters_low_confidence
        PASS [   0.008s] (129/236) contextra-graph path_rag::tests::test_sufficiency_gate_filters_low_confidence_virtual_neighbors
        PASS [   0.011s] (130/236) contextra-graph path_rag::tests::test_to_rrf_signal_empty_paths
        PASS [   0.009s] (131/236) contextra-graph ppr::cost::tests::test_cost_estimation_sparse_vs_dense
        PASS [   0.010s] (132/236) contextra-graph ppr::cost::tests::test_estimate_ppr_cost_tie_break_prefers_forward_push
        PASS [   0.010s] (133/236) contextra-graph ppr::cost::tests::test_fallback_when_stats_none
        PASS [   0.027s] (134/236) contextra-graph ppr::tests::algo_tests::test_auto_ppr_cost_model_crossover_boundary
        PASS [   0.009s] (135/236) contextra-graph ppr::tests::algo_tests::test_auto_ppr_cost_model_dense_graph_selects_power_iteration
        PASS [   0.069s] (136/236) contextra-graph ppr::tests::algo_tests::test_auto_ppr_cost_model_few_seeds_large_graph_selects_forward_push
        PASS [   0.008s] (137/236) contextra-graph ppr::tests::algo_tests::test_auto_ppr_cost_model_few_seeds_small_graph_selects_forward_push
        PASS [   0.009s] (138/236) contextra-graph ppr::tests::algo_tests::test_ppr_analytical_5_node_ring
        PASS [   0.008s] (139/236) contextra-graph ppr::tests::algo_tests::test_ppr_bit_identical_determinism
        PASS [   0.009s] (140/236) contextra-graph ppr::tests::algo_tests::test_ppr_context_reuse_when_graph_grows
        PASS [   0.008s] (141/236) contextra-graph ppr::tests::algo_tests::test_ppr_dangling_node_mass_conservation
        PASS [   0.008s] (142/236) contextra-graph ppr::tests::algo_tests::test_ppr_duplicate_multi_edges_deterministic
        PASS [   0.008s] (143/236) contextra-graph ppr::tests::algo_tests::test_ppr_exact_score_tie_breaking_by_entity_id
        PASS [   0.010s] (144/236) contextra-graph ppr::tests::algo_tests::test_ppr_handles_sink_node_correctly
        PASS [   0.008s] (145/236) contextra-graph ppr::tests::algo_tests::test_ppr_hyperedge_expansion_dense_and_forward_push
        PASS [   0.009s] (146/236) contextra-graph ppr::tests::algo_tests::test_ppr_isolated_nodes_handling
        PASS [   0.010s] (147/236) contextra-graph ppr::tests::algo_tests::test_ppr_per_iteration_mass_conservation_dangling_and_isolated
        PASS [   0.008s] (148/236) contextra-graph ppr::tests::algo_tests::test_ppr_self_loop_handling
        PASS [   0.010s] (149/236) contextra-graph ppr::tests::algo_tests::test_ppr_single_node_no_edges
        PASS [   0.032s] (150/236) contextra-graph ppr::tests::algo_tests::test_prop_ppr_rank_mass_conservation
        PASS [   0.010s] (151/236) contextra-graph ppr::tests::context_tests::test_compact_async_numerical_equivalence
        PASS [   0.007s] (152/236) contextra-graph ppr::tests::context_tests::test_deleted_view_methods
        PASS [   0.010s] (153/236) contextra-graph ppr::tests::context_tests::test_deleted_view_tombstone_filtering_all_entry_points
        PASS [   0.014s] (154/236) contextra-graph ppr::tests::context_tests::test_forward_push_100_runs_bit_identical_determinism
        PASS [   0.009s] (155/236) contextra-graph ppr::tests::context_tests::test_forward_push_vs_dense_numerical_equivalence_and_shadow_mode
        PASS [   0.010s] (156/236) contextra-graph ppr::tests::context_tests::test_out_weight_sums_incremental_equivalence
        PASS [   0.008s] (157/236) contextra-graph ppr::tests::context_tests::test_ppr_ignores_deleted_entities
        PASS [   0.010s] (158/236) contextra-graph ppr::tests::context_tests::test_ppr_non_convergence_logs_warning_and_returns_best_effort
        PASS [   0.008s] (159/236) contextra-graph ppr::tests::context_tests::test_ppr_pathological_max_iterations_ceiling
        PASS [   0.010s] (160/236) contextra-graph ppr::tests::context_tests::test_ppr_phantom_node_no_rank_mass
        PASS [   0.008s] (161/236) contextra-graph ppr::tests::context_tests::test_ppr_warn_on_non_convergence_suppressible
        PASS [   0.010s] (162/236) contextra-graph ppr::tests::golden_tests::test_golden_ppr_chain_star_clusters_sinks
        PASS [   0.010s] (163/236) contextra-graph ppr::tests::golden_tests::test_ppr_edge_cases_handling
        PASS [   0.008s] (164/236) contextra-graph::integration algorithm_test_doubles::test_path_rag_engine_with_mock_double
        PASS [   0.009s] (165/236) contextra-graph::integration community_hyperedges_included_flag::test_community_hyperedges_included_flag_effect
        PASS [   0.010s] (166/236) contextra-graph::integration dangling_nodes_audit_test::test_ppr_graph_1_single_dangling_node
        PASS [   0.009s] (167/236) contextra-graph::integration dangling_nodes_audit_test::test_ppr_graph_2_extreme_90_percent_dangling_nodes
        PASS [   0.008s] (168/236) contextra-graph::integration dangling_nodes_audit_test::test_ppr_graph_3_group_of_dangling_nodes
        PASS [   0.019s] (169/236) contextra-graph::integration delta_equivalence::delta_buffer_matches_full_rebuild_and_survives_compaction
        PASS [   0.008s] (170/236) contextra-graph::integration docid_128_path_rag::test_path_rag_to_rrf_signal_docid_conversion_and_sorting
        PASS [   0.008s] (171/236) contextra-graph::integration golden_ports_type_compatibility::test_golden_hyperedge_id_serde_bincode_compatibility
        PASS [   0.009s] (172/236) contextra-graph::integration golden_ports_type_compatibility::test_golden_role_binding_serde_bincode_compatibility
        PASS [   0.052s] (173/236) contextra-graph::integration golden_ports_type_compatibility::test_golden_role_id_serde_bincode_compatibility
        PASS [   0.051s] (174/236) contextra-graph::integration graph_collection_mutation_trait_test::test_csr_graph_collection_mutation_via_dyn_trait
        PASS [   0.053s] (175/236) contextra-graph::integration graph_persist_robustness::test_bit_flip_fuzz_simulation_on_serialized_payloads
        PASS [   0.052s] (176/236) contextra-graph::integration graph_persist_robustness::test_load_from_storage_handles_corrupt_edge_key
        PASS [   0.052s] (177/236) contextra-graph::integration graph_persist_robustness::test_load_from_storage_handles_corrupt_entity_bincode
        PASS [   0.053s] (178/236) contextra-graph::integration graph_persist_robustness::test_load_from_storage_handles_truncated_and_legacy_edge_payloads
        PASS [   1.490s] (179/236) contextra-graph::integration hyperedge_cascade_crash_recovery::test_hyperedge_cascade_crash_recovery
        PASS [   2.253s] (180/236) contextra-graph::integration hyperedge_cascade_fanout::test_hyperedge_cascade_fanout_limit_and_termination
        PASS [   0.174s] (181/236) contextra-graph::integration hyperedge_cascade_queue_persistence::test_hyperedge_cascade_queue_persistence_and_drain
        PASS [   0.029s] (182/236) contextra-graph::integration hyperedge_compact_race::test_hyperedge_compact_race
        PASS [   0.009s] (183/236) contextra-graph::integration hyperedge_memory_budget::test_capacity_based_memory_budgeting
        PASS [   0.007s] (184/236) contextra-graph::integration hyperedge_memory_budget::test_hyperedge_role_bindings_payload_sharing
        PASS [   0.008s] (185/236) contextra-graph::integration hyperedge_payload_sharing::test_hyperedge_payload_sharing_arc_ptr_eq
        PASS [   0.010s] (186/236) contextra-graph::integration hyperedge_persistence_survives_restart::test_hyperedge_persistence_survives_restart
        PASS [   0.010s] (187/236) contextra-graph::integration integration_graph::test_bitemporal_graph_time_travel_integration
        PASS [   0.008s] (188/236) contextra-graph::integration integration_graph::test_graph_integration_pipeline
        PASS [   0.009s] (189/236) contextra-graph::integration integration_graph::test_temporal_graph_time_travel
        PASS [   0.008s] (190/236) contextra-graph::integration ip08_resource_tracker_test::test_compact_async_resource_tracker_budget_exhaustion
        PASS [   0.009s] (191/236) contextra-graph::integration leanrag_cascade_through_superedge::test_leanrag_cascade_conservative_multidoc_superedge
        PASS [   0.008s] (192/236) contextra-graph::integration leanrag_cascade_through_superedge::test_leanrag_cascade_cycle_termination
        PASS [   0.037s] (193/236) contextra-graph::integration leanrag_cascade_through_superedge::test_leanrag_cascade_fanout_limit_and_background_queue
        PASS [   0.008s] (194/236) contextra-graph::integration leanrag_cascade_through_superedge::test_leanrag_cascade_recursive_through_superedges
        PASS [   0.009s] (195/236) contextra-graph::integration leanrag_cascade_through_superedge::test_leanrag_cascade_topological_ancestor_before_child_order
        PASS [   0.007s] (196/236) contextra-graph::integration leanrag_cascade_through_superedge::test_leanrag_legacy_bincode_deserialization
        PASS [   0.010s] (197/236) contextra-graph::integration leanrag_graph_sink_batch_commit::test_batch_commit_single_rcu_publish_and_atomic_rollback
        PASS [   0.010s] (198/236) contextra-graph::integration leiden_reference_validation::leiden_is_deterministic_with_fixed_seed
        PASS [   0.011s] (199/236) contextra-graph::integration leiden_reference_validation::leiden_on_karate_club_matches_reference
        PASS [   0.012s] (200/236) contextra-graph::integration module_reachability::every_source_file_is_reachable_from_lib
        PASS [   0.010s] (201/236) contextra-graph::integration path_rag_at_snapshot::test_path_rag_at_concurrent_mutations_isolation
        PASS [   0.008s] (202/236) contextra-graph::integration path_rag_at_snapshot::test_path_rag_at_deleted_edge_visibility
        PASS [   0.010s] (203/236) contextra-graph::integration path_rag_at_snapshot::test_path_rag_at_deterministic_ordering
        PASS [   0.007s] (204/236) contextra-graph::integration path_rag_at_snapshot::test_path_rag_at_edge_visibility_by_seq
        PASS [   0.021s] (205/236) contextra-graph::integration path_rag_at_snapshot::test_path_rag_at_hub_entity_budget
        PASS [   0.011s] (206/236) contextra-graph::integration path_rag_at_snapshot::test_path_rag_at_latest_seq_matches_latest_state
        PASS [   0.010s] (207/236) contextra-graph::integration path_rag_at_snapshot::test_path_rag_at_unknown_anchor_returns_empty
        PASS [   0.009s] (208/236) contextra-graph::integration path_rag_at_snapshot::test_path_rag_at_via_graph_index_trait_snapshot_isolation
        PASS [   0.010s] (209/236) contextra-graph::integration persistence_test::edges_survive_restart
        PASS [   0.009s] (210/236) contextra-graph::integration persistence_test::test_graph_survives_reload
        PASS [   0.008s] (211/236) contextra-graph::integration persistence_test::test_graph_survives_restart
        PASS [   0.009s] (212/236) contextra-graph::integration ppr_cost_model_selection::test_ppr_cost_model_fallback_when_stats_missing
        PASS [   0.009s] (213/236) contextra-graph::integration ppr_cost_model_selection::test_ppr_cost_model_forward_push_cost_monotonicity
        PASS [   0.008s] (214/236) contextra-graph::integration ppr_cost_model_selection::test_ppr_cost_model_selection_sparse_vs_dense
        PASS [   0.009s] (215/236) contextra-graph::integration ppr_cost_model_selection::test_ppr_cost_model_tie_break
        PASS [   0.011s] (216/236) contextra-graph::integration ppr_reference_validation::test_ppr_differential_against_power_iteration_fixed_seeds
        PASS [   0.009s] (217/236) contextra-graph::integration ppr_reference_validation::test_ppr_hand_calculated_diamond_4_nodes
        PASS [   0.009s] (218/236) contextra-graph::integration ppr_snapshot_isolation::test_ppr_snapshot_isolation_algorithms_parity
        PASS [   0.010s] (219/236) contextra-graph::integration ppr_snapshot_isolation::test_ppr_snapshot_isolation_empty_seeds_and_determinism
        PASS [   0.008s] (220/236) contextra-graph::integration ppr_snapshot_isolation::test_ppr_snapshot_isolation_hyperedge_visibility
        PASS [   0.009s] (221/236) contextra-graph::integration ppr_snapshot_isolation::test_ppr_snapshot_isolation_matches_live_at_latest_seq
        PASS [   0.009s] (222/236) contextra-graph::integration ppr_snapshot_isolation::test_ppr_snapshot_isolation_temporal_visibility
        PASS [   0.008s] (223/236) contextra-graph::integration ppr_snapshot_isolation::test_ppr_snapshot_isolation_tombstone_and_validity_range
        PASS [   0.008s] (224/236) contextra-graph::integration ppr_strategy_equivalence::test_ppr_strategy_top_k_equivalence_and_tie_breaking
        PASS [   0.015s] (225/236) contextra-graph::integration proptest_csr_invariants::prop_1_adjacency_after_compact_has_no_tombstones
        PASS [   0.011s] (226/236) contextra-graph::integration proptest_csr_invariants::prop_2_edge_weights_non_negative
        PASS [   0.014s] (227/236) contextra-graph::integration proptest_csr_invariants::prop_3_source_doc_ids_not_none_after_compact
        PASS [   0.012s] (228/236) contextra-graph::integration proptest_csr_invariants::prop_4_compact_is_idempotent
        PASS [   0.011s] (229/236) contextra-graph::integration proptest_csr_invariants::prop_5_node_count_monotonically_non_decreasing
        PASS [   0.009s] (230/236) contextra-graph::integration source_doc_ids_populated::proof_source_doc_ids_consistent_after_multiple_compacts
        PASS [   0.008s] (231/236) contextra-graph::integration source_doc_ids_populated::proof_source_doc_ids_empty_before_first_compact
        PASS [   0.010s] (232/236) contextra-graph::integration source_doc_ids_populated::proof_source_doc_ids_set_after_compact
        PASS [   0.009s] (233/236) contextra-graph::integration star_expansion_equals_clique::test_star_expansion_equals_clique_schur_complement
        PASS [   0.009s] (234/236) contextra-graph::integration supersession_characterization_tests::test_characterize_document_supersession_edge_cascade
        PASS [   0.008s] (235/236) contextra-graph::integration supersession_characterization_tests::test_characterize_hyperedge_supersession_cascade
        PASS [   2.159s] (236/236) contextra-graph::ppr_alloc test_ppr_alloc_reduction_100k_nodes
────────────
     Summary [  10.364s] 236 tests run: 236 passed, 0 skipped

##### doc: cargo test --release -p contextra-graph --locked --no-fail-fast --doc
    Finished `release` profile [optimized] target(s) in 0.23s
   Doc-tests contextra_graph

running 1 test
test crates/contextra-graph/src/lib.rs - ReadmeDoctests (line 104) ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 1.95s

```

## `stress__sys` - UNGUELTIG

31 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 7 Laeufe [nextest] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar)

```
    Starting 31 tests across 3 binaries
        PASS [   0.017s] ( 1/31) contextra-sys acl_win32::tests::test_verify_file_acl_owner_only_negative_permissions
        PASS [   0.018s] ( 2/31) contextra-sys acl_win32::tests::test_set_restrictive_file_acl_nonexistent_file
        PASS [   0.019s] ( 3/31) contextra-sys durability::tests::test_durable_flush_dir_nonexistent_path
        PASS [   0.022s] ( 4/31) contextra-sys acl_win32::tests::test_verify_file_acl_owner_only_other_read
        PASS [   0.022s] ( 5/31) contextra-sys acl_win32::tests::test_verify_file_acl_owner_only_group_executable
        PASS [   0.022s] ( 6/31) contextra-sys mmap::tests::test_mmap_readonly_access_boundary
        PASS [   0.026s] ( 7/31) contextra-sys acl_win32::tests::test_verify_file_acl_owner_only_nonexistent_file
        PASS [   0.026s] ( 8/31) contextra-sys durability::tests::test_write_all_durable_and_flush_file
        PASS [   0.028s] ( 9/31) contextra-sys mmap::tests::test_mmap_readonly_empty_file
        PASS [   0.031s] (10/31) contextra-sys mmap::tests::test_mmap_readonly
        PASS [   0.037s] (11/31) contextra-sys durability::tests::test_write_all_durable_empty_buffer
        PASS [   0.022s] (12/31) contextra-sys mmap::tests::test_mmap_readonly_large_file
        PASS [   0.039s] (13/31) contextra-sys durability::tests::test_durable_flush_dir
        PASS [   0.037s] (14/31) contextra-sys durability::tests::test_inv_sys_fsync_1_poisoning
        PASS [   0.020s] (15/31) contextra-sys posix::tests::test_reopen_and_dup2_invalid_path
        PASS [   0.041s] (16/31) contextra-sys durability::tests::test_write_all_durable_chunked
        PASS [   0.022s] (17/31) contextra-sys posix::tests::test_reopen_and_dup2
        PASS [   0.017s] (18/31) contextra-sys::dirlock acquiring_keeps_existing_content
        PASS [   0.026s] (19/31) contextra-sys mmap::tests::test_sealed_map_and_file
        PASS [   0.043s] (20/31) contextra-sys acl_win32::tests::test_set_and_verify_file_acl_owner_only
        PASS [   0.027s] (21/31) contextra-sys posix::tests::test_ensure_fd_limit
        PASS [   0.018s] (22/31) contextra-sys::dirlock second_holder_is_rejected_until_first_drops
        PASS [   0.025s] (23/31) contextra-sys posix::tests::test_ensure_fd_limit_high
        PASS [   0.021s] (24/31) contextra-sys posix::tests::test_set_fd_limit
        PASS [   0.048s] (25/31) contextra-sys durability::tests::test_durable_flush_file_metadata_variations
        PASS [   0.010s] (26/31) contextra-sys::integration_tests test_typed_error_conversions
        PASS [   0.015s] (27/31) contextra-sys::integration_tests test_posix_resource_limits
        PASS [   0.017s] (28/31) contextra-sys::integration_tests test_file_acl_restriction_and_verification
        PASS [   0.029s] (29/31) contextra-sys::integration_tests test_durability_file_and_directory_lifecycle
        PASS [   0.023s] (30/31) contextra-sys::integration_tests test_durable_file_poisoning_contract
        PASS [   0.023s] (31/31) contextra-sys::integration_tests test_mmap_and_sealed_map_lifecycle
────────────
     Summary [   0.063s] 31 tests run: 31 passed, 0 skipped

##### par#4: cargo nextest run --release -p contextra-sys --locked --no-fail-fast --retries 0 --color never --status-level pass --no-tests pass --lib --test dirlock --test integration_tests
    Finished `release` profile [optimized] target(s) in 0.21s
────────────
 Nextest run ID a6f3b96a-ea25-4139-aeb6-7e484b5a4e02 with nextest profile: default
    Starting 31 tests across 3 binaries
        PASS [   0.011s] ( 1/31) contextra-sys durability::tests::test_durable_flush_dir_nonexistent_path
        PASS [   0.013s] ( 2/31) contextra-sys acl_win32::tests::test_set_and_verify_file_acl_owner_only
        PASS [   0.014s] ( 3/31) contextra-sys acl_win32::tests::test_verify_file_acl_owner_only_group_executable
        PASS [   0.014s] ( 4/31) contextra-sys acl_win32::tests::test_set_restrictive_file_acl_nonexistent_file
        PASS [   0.015s] ( 5/31) contextra-sys acl_win32::tests::test_verify_file_acl_owner_only_nonexistent_file
        PASS [   0.015s] ( 6/31) contextra-sys acl_win32::tests::test_verify_file_acl_owner_only_other_read
        PASS [   0.016s] ( 7/31) contextra-sys acl_win32::tests::test_verify_file_acl_owner_only_negative_permissions
        PASS [   0.027s] ( 8/31) contextra-sys durability::tests::test_durable_flush_dir
        PASS [   0.013s] ( 9/31) contextra-sys mmap::tests::test_mmap_readonly
        PASS [   0.013s] (10/31) contextra-sys mmap::tests::test_mmap_readonly_access_boundary
        PASS [   0.020s] (11/31) contextra-sys durability::tests::test_write_all_durable_and_flush_file
        PASS [   0.023s] (12/31) contextra-sys durability::tests::test_durable_flush_file_metadata_variations
        PASS [   0.021s] (13/31) contextra-sys durability::tests::test_inv_sys_fsync_1_poisoning
        PASS [   0.024s] (14/31) contextra-sys durability::tests::test_write_all_durable_chunked
        PASS [   0.023s] (15/31) contextra-sys durability::tests::test_write_all_durable_empty_buffer
        PASS [   0.015s] (16/31) contextra-sys mmap::tests::test_mmap_readonly_empty_file
        PASS [   0.014s] (17/31) contextra-sys mmap::tests::test_sealed_map_and_file
        PASS [   0.018s] (18/31) contextra-sys mmap::tests::test_mmap_readonly_large_file
        PASS [   0.015s] (19/31) contextra-sys posix::tests::test_reopen_and_dup2
        PASS [   0.016s] (20/31) contextra-sys posix::tests::test_ensure_fd_limit
        PASS [   0.016s] (21/31) contextra-sys posix::tests::test_ensure_fd_limit_high
        PASS [   0.014s] (22/31) contextra-sys posix::tests::test_set_fd_limit
        PASS [   0.016s] (23/31) contextra-sys posix::tests::test_reopen_and_dup2_invalid_path
        PASS [   0.017s] (24/31) contextra-sys::dirlock acquiring_keeps_existing_content
        PASS [   0.018s] (25/31) contextra-sys::dirlock second_holder_is_rejected_until_first_drops
        PASS [   0.016s] (26/31) contextra-sys::integration_tests test_file_acl_restriction_and_verification
        PASS [   0.016s] (27/31) contextra-sys::integration_tests test_posix_resource_limits
        PASS [   0.014s] (28/31) contextra-sys::integration_tests test_typed_error_conversions
        PASS [   0.024s] (29/31) contextra-sys::integration_tests test_durable_file_poisoning_contract
        PASS [   0.024s] (30/31) contextra-sys::integration_tests test_mmap_and_sealed_map_lifecycle
        PASS [   0.027s] (31/31) contextra-sys::integration_tests test_durability_file_and_directory_lifecycle
────────────
     Summary [   0.075s] 31 tests run: 31 passed, 0 skipped

##### t1#5: cargo nextest run --release -p contextra-sys --locked --no-fail-fast --retries 0 --color never --status-level pass --no-tests pass --lib --test dirlock --test integration_tests --test-threads 1
    Finished `release` profile [optimized] target(s) in 0.23s
────────────
 Nextest run ID c3f66bb0-d199-45b5-912e-683013dd7a51 with nextest profile: default
    Starting 31 tests across 3 binaries
        PASS [   0.010s] ( 1/31) contextra-sys acl_win32::tests::test_set_and_verify_file_acl_owner_only
        PASS [   0.009s] ( 2/31) contextra-sys acl_win32::tests::test_set_restrictive_file_acl_nonexistent_file
        PASS [   0.009s] ( 3/31) contextra-sys acl_win32::tests::test_verify_file_acl_owner_only_group_executable
        PASS [   0.009s] ( 4/31) contextra-sys acl_win32::tests::test_verify_file_acl_owner_only_negative_permissions
        PASS [   0.009s] ( 5/31) contextra-sys acl_win32::tests::test_verify_file_acl_owner_only_nonexistent_file
        PASS [   0.009s] ( 6/31) contextra-sys acl_win32::tests::test_verify_file_acl_owner_only_other_read
        PASS [   0.020s] ( 7/31) contextra-sys durability::tests::test_durable_flush_dir
        PASS [   0.008s] ( 8/31) contextra-sys durability::tests::test_durable_flush_dir_nonexistent_path
        PASS [   0.014s] ( 9/31) contextra-sys durability::tests::test_durable_flush_file_metadata_variations
        PASS [   0.013s] (10/31) contextra-sys durability::tests::test_inv_sys_fsync_1_poisoning
        PASS [   0.014s] (11/31) contextra-sys durability::tests::test_write_all_durable_and_flush_file
        PASS [   0.015s] (12/31) contextra-sys durability::tests::test_write_all_durable_chunked
        PASS [   0.016s] (13/31) contextra-sys durability::tests::test_write_all_durable_empty_buffer
        PASS [   0.012s] (14/31) contextra-sys mmap::tests::test_mmap_readonly
        PASS [   0.011s] (15/31) contextra-sys mmap::tests::test_mmap_readonly_access_boundary
        PASS [   0.011s] (16/31) contextra-sys mmap::tests::test_mmap_readonly_empty_file
        PASS [   0.014s] (17/31) contextra-sys mmap::tests::test_mmap_readonly_large_file
        PASS [   0.011s] (18/31) contextra-sys mmap::tests::test_sealed_map_and_file
        PASS [   0.009s] (19/31) contextra-sys posix::tests::test_ensure_fd_limit
        PASS [   0.010s] (20/31) contextra-sys posix::tests::test_ensure_fd_limit_high
        PASS [   0.011s] (21/31) contextra-sys posix::tests::test_reopen_and_dup2
        PASS [   0.011s] (22/31) contextra-sys posix::tests::test_reopen_and_dup2_invalid_path
        PASS [   0.012s] (23/31) contextra-sys posix::tests::test_set_fd_limit
        PASS [   0.011s] (24/31) contextra-sys::dirlock acquiring_keeps_existing_content
        PASS [   0.012s] (25/31) contextra-sys::dirlock second_holder_is_rejected_until_first_drops
        PASS [   0.022s] (26/31) contextra-sys::integration_tests test_durability_file_and_directory_lifecycle
        PASS [   0.017s] (27/31) contextra-sys::integration_tests test_durable_file_poisoning_contract
        PASS [   0.012s] (28/31) contextra-sys::integration_tests test_file_acl_restriction_and_verification
        PASS [   0.017s] (29/31) contextra-sys::integration_tests test_mmap_and_sealed_map_lifecycle
        PASS [   0.009s] (30/31) contextra-sys::integration_tests test_posix_resource_limits
        PASS [   0.009s] (31/31) contextra-sys::integration_tests test_typed_error_conversions
────────────
     Summary [   0.380s] 31 tests run: 31 passed, 0 skipped

##### t2n#6: cargo nextest run --release -p contextra-sys --locked --no-fail-fast --retries 0 --color never --status-level pass --no-tests pass --lib --test dirlock --test integration_tests --test-threads 16
    Finished `release` profile [optimized] target(s) in 0.26s
────────────
 Nextest run ID 11cd6c01-2bb1-4eda-9d80-95656cd1ed47 with nextest profile: default
    Starting 31 tests across 3 binaries
        PASS [   0.018s] ( 1/31) contextra-sys acl_win32::tests::test_verify_file_acl_owner_only_nonexistent_file
        PASS [   0.019s] ( 2/31) contextra-sys durability::tests::test_durable_flush_dir_nonexistent_path
        PASS [   0.020s] ( 3/31) contextra-sys acl_win32::tests::test_verify_file_acl_owner_only_group_executable
        PASS [   0.022s] ( 4/31) contextra-sys acl_win32::tests::test_verify_file_acl_owner_only_negative_permissions
        PASS [   0.023s] ( 5/31) contextra-sys acl_win32::tests::test_set_and_verify_file_acl_owner_only
        PASS [   0.025s] ( 6/31) contextra-sys mmap::tests::test_mmap_readonly_empty_file
        PASS [   0.028s] ( 7/31) contextra-sys acl_win32::tests::test_verify_file_acl_owner_only_other_read
        PASS [   0.028s] ( 8/31) contextra-sys acl_win32::tests::test_set_restrictive_file_acl_nonexistent_file
        PASS [   0.030s] ( 9/31) contextra-sys mmap::tests::test_mmap_readonly
        PASS [   0.032s] (10/31) contextra-sys durability::tests::test_inv_sys_fsync_1_poisoning
        PASS [   0.031s] (11/31) contextra-sys durability::tests::test_write_all_durable_chunked
        PASS [   0.034s] (12/31) contextra-sys mmap::tests::test_mmap_readonly_access_boundary
        PASS [   0.037s] (13/31) contextra-sys durability::tests::test_durable_flush_dir
        PASS [   0.023s] (14/31) contextra-sys posix::tests::test_ensure_fd_limit
        PASS [   0.022s] (15/31) contextra-sys posix::tests::test_reopen_and_dup2
        PASS [   0.019s] (16/31) contextra-sys::dirlock acquiring_keeps_existing_content
        PASS [   0.028s] (17/31) contextra-sys mmap::tests::test_sealed_map_and_file
        PASS [   0.048s] (18/31) contextra-sys durability::tests::test_write_all_durable_empty_buffer
        PASS [   0.027s] (19/31) contextra-sys posix::tests::test_ensure_fd_limit_high
        PASS [   0.024s] (20/31) contextra-sys posix::tests::test_set_fd_limit
        PASS [   0.054s] (21/31) contextra-sys durability::tests::test_write_all_durable_and_flush_file
        PASS [   0.039s] (22/31) contextra-sys mmap::tests::test_mmap_readonly_large_file
        PASS [   0.033s] (23/31) contextra-sys posix::tests::test_reopen_and_dup2_invalid_path
        PASS [   0.059s] (24/31) contextra-sys durability::tests::test_durable_flush_file_metadata_variations
        PASS [   0.017s] (25/31) contextra-sys::integration_tests test_typed_error_conversions
        PASS [   0.032s] (26/31) contextra-sys::dirlock second_holder_is_rejected_until_first_drops
        PASS [   0.028s] (27/31) contextra-sys::integration_tests test_file_acl_restriction_and_verification
        PASS [   0.033s] (28/31) contextra-sys::integration_tests test_durable_file_poisoning_contract
        PASS [   0.027s] (29/31) contextra-sys::integration_tests test_mmap_and_sealed_map_lifecycle
        PASS [   0.022s] (30/31) contextra-sys::integration_tests test_posix_resource_limits
        PASS [   0.043s] (31/31) contextra-sys::integration_tests test_durability_file_and_directory_lifecycle
────────────
     Summary [   0.076s] 31 tests run: 31 passed, 0 skipped

##### ign: cargo nextest run --release -p contextra-sys --locked --no-fail-fast --retries 0 --color never --status-level pass --no-tests pass --lib --test dirlock --test integration_tests --run-ignored all --test-threads 1
    Finished `release` profile [optimized] target(s) in 0.22s
────────────
 Nextest run ID c0fd7e23-beb3-47b6-8273-1c983fa85358 with nextest profile: default
    Starting 31 tests across 3 binaries
        PASS [   0.008s] ( 1/31) contextra-sys acl_win32::tests::test_set_and_verify_file_acl_owner_only
        PASS [   0.007s] ( 2/31) contextra-sys acl_win32::tests::test_set_restrictive_file_acl_nonexistent_file
        PASS [   0.007s] ( 3/31) contextra-sys acl_win32::tests::test_verify_file_acl_owner_only_group_executable
        PASS [   0.009s] ( 4/31) contextra-sys acl_win32::tests::test_verify_file_acl_owner_only_negative_permissions
        PASS [   0.007s] ( 5/31) contextra-sys acl_win32::tests::test_verify_file_acl_owner_only_nonexistent_file
        PASS [   0.007s] ( 6/31) contextra-sys acl_win32::tests::test_verify_file_acl_owner_only_other_read
        PASS [   0.020s] ( 7/31) contextra-sys durability::tests::test_durable_flush_dir
        PASS [   0.007s] ( 8/31) contextra-sys durability::tests::test_durable_flush_dir_nonexistent_path
        PASS [   0.015s] ( 9/31) contextra-sys durability::tests::test_durable_flush_file_metadata_variations
        PASS [   0.013s] (10/31) contextra-sys durability::tests::test_inv_sys_fsync_1_poisoning
        PASS [   0.013s] (11/31) contextra-sys durability::tests::test_write_all_durable_and_flush_file
        PASS [   0.013s] (12/31) contextra-sys durability::tests::test_write_all_durable_chunked
        PASS [   0.018s] (13/31) contextra-sys durability::tests::test_write_all_durable_empty_buffer
        PASS [   0.015s] (14/31) contextra-sys mmap::tests::test_mmap_readonly
        PASS [   0.011s] (15/31) contextra-sys mmap::tests::test_mmap_readonly_access_boundary
        PASS [   0.012s] (16/31) contextra-sys mmap::tests::test_mmap_readonly_empty_file
        PASS [   0.016s] (17/31) contextra-sys mmap::tests::test_mmap_readonly_large_file
        PASS [   0.012s] (18/31) contextra-sys mmap::tests::test_sealed_map_and_file
        PASS [   0.008s] (19/31) contextra-sys posix::tests::test_ensure_fd_limit
        PASS [   0.009s] (20/31) contextra-sys posix::tests::test_ensure_fd_limit_high
        PASS [   0.009s] (21/31) contextra-sys posix::tests::test_reopen_and_dup2
        PASS [   0.010s] (22/31) contextra-sys posix::tests::test_reopen_and_dup2_invalid_path
        PASS [   0.009s] (23/31) contextra-sys posix::tests::test_set_fd_limit
        PASS [   0.008s] (24/31) contextra-sys::dirlock acquiring_keeps_existing_content
        PASS [   0.009s] (25/31) contextra-sys::dirlock second_holder_is_rejected_until_first_drops
        PASS [   0.021s] (26/31) contextra-sys::integration_tests test_durability_file_and_directory_lifecycle
        PASS [   0.013s] (27/31) contextra-sys::integration_tests test_durable_file_poisoning_contract
        PASS [   0.008s] (28/31) contextra-sys::integration_tests test_file_acl_restriction_and_verification
        PASS [   0.013s] (29/31) contextra-sys::integration_tests test_mmap_and_sealed_map_lifecycle
        PASS [   0.007s] (30/31) contextra-sys::integration_tests test_posix_resource_limits
        PASS [   0.010s] (31/31) contextra-sys::integration_tests test_typed_error_conversions
────────────
     Summary [   0.348s] 31 tests run: 31 passed, 0 skipped

##### doc: cargo test --release -p contextra-sys --locked --no-fail-fast --doc
    Finished `release` profile [optimized] target(s) in 0.21s
   Doc-tests contextra_sys

running 1 test
test crates/contextra-sys/src/acl_win32.rs - acl_win32::set_restrictive_file_acl (line 50) - compile ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.04s

```

## `stress__engine` - UNGUELTIG

249 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 7 Laeufe [nextest] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar)

```
        PASS [   8.163s] ( 61/249) contextra-engine collection::query_builder::tests::test_rerank_candidate_pool_max_cap_k100_capped_at_200
        PASS [   4.391s] ( 62/249) contextra-engine collection::query_builder::tests::test_rerank_candidate_pool_size_k10_fetches_100_candidates
        PASS [   0.140s] ( 63/249) contextra-engine collection::query_builder::tests::test_reranker_deadline_falls_back
        PASS [   0.008s] ( 64/249) contextra-engine collection::query_builder::tests::test_reranker_expands_to_100_for_k10
        PASS [   0.009s] ( 65/249) contextra-engine collection::relate::role_id_tests::role_id_keeps_the_persisted_low_32_bits
        PASS [   0.164s] ( 66/249) contextra-engine collection::relate::tests::test_relate_n_ary_basic
        PASS [   0.080s] ( 67/249) contextra-engine collection::relate::tests::test_relate_n_ary_insufficient_participants
        PASS [   0.075s] ( 68/249) contextra-engine collection::tests::concurrency_tests::test_apm3_lock_contention_fallback
        PASS [   0.124s] ( 69/249) contextra-engine collection::tests::concurrency_tests::test_batch_insert_deterministic_lock_order_no_deadlock
        PASS [   0.054s] ( 70/249) contextra-engine collection::tests::concurrency_tests::test_begin_transaction_returns_active_db_transaction
        PASS [   0.050s] ( 71/249) contextra-engine collection::tests::concurrency_tests::test_collection_allocate_tx_sequence
        PASS [   0.340s] ( 72/249) contextra-engine collection::tests::concurrency_tests::test_concurrent_insert_and_write_ops_lock_safety
        PASS [   0.391s] ( 73/249) contextra-engine collection::tests::concurrency_tests::test_concurrent_insert_many_collision_safety
        PASS [   0.100s] ( 74/249) contextra-engine collection::tests::concurrency_tests::test_graph_mapping_invariant_missing_entity_graceful_degradation
        PASS [   0.080s] ( 75/249) contextra-engine collection::tests::concurrency_tests::test_insert_does_not_block_on_collection_wide_lock
        PASS [   0.010s] ( 76/249) contextra-engine collection::tests::concurrency_tests::test_kv_locks_guard_release_on_panic_unwind
        PASS [   0.009s] ( 77/249) contextra-engine collection::tests::concurrency_tests::test_kv_locks_try_lock_blocking
        PASS [   0.080s] ( 78/249) contextra-engine collection::tests::hybrid_search_tests::test_hybrid_search_caps_k_at_max_search_k
        PASS [   0.175s] ( 79/249) contextra-engine collection::tests::hybrid_search_tests::test_hybrid_search_community_boost_consistency_across_fusion_strategies
        PASS [   0.127s] ( 80/249) contextra-engine collection::tests::hybrid_search_tests::test_hybrid_search_fusion_capping_and_resilient_anchors
        PASS [   0.145s] ( 81/249) contextra-engine collection::tests::hybrid_search_tests::test_hybrid_search_fusion_strategy_rrf_golden_parity
        PASS [   0.071s] ( 82/249) contextra-engine collection::tests::hybrid_search_tests::test_hybrid_search_k_clamping_boundaries
        PASS [   0.169s] ( 83/249) contextra-engine collection::tests::hybrid_search_tests::test_hybrid_search_mixed_signal_fusion_strategies
        PASS [   0.130s] ( 84/249) contextra-engine collection::tests::hybrid_search_tests::test_hybrid_search_score_normalized_constant_scores_fallback_to_rrf
        PASS [   2.551s] ( 85/249) contextra-engine collection::tests::hybrid_search_tests::test_hybrid_search_score_normalized_determinism_100_runs
        PASS [   0.178s] ( 86/249) contextra-engine collection::tests::hybrid_search_tests::test_hybrid_search_score_normalized_reorders_results
        PASS [   0.157s] ( 87/249) contextra-engine collection::tests::hybrid_search_tests::test_hybrid_search_single_fusion_strategy_regression_parity
        PASS [   0.124s] ( 88/249) contextra-engine collection::tests::hybrid_search_tests::test_hybrid_search_snapshot_unsupported_strategies
        PASS [   0.237s] ( 89/249) contextra-engine collection::tests::hybrid_search_tests::test_hybrid_search_with_query_memory_type_filter
        PASS [   0.146s] ( 90/249) contextra-engine collection::tests::hybrid_search_tests::test_hybrid_search_with_strategy_score_normalized_ranking
        PASS [   0.081s] ( 91/249) contextra-engine collection::tests::insert_tests::test_insert_backward_compatible_has_semantic_default
        PASS [   0.080s] ( 92/249) contextra-engine collection::tests::insert_tests::test_insert_typed_episodic_has_decay_metadata
        PASS [   0.076s] ( 93/249) contextra-engine collection::tests::insert_tests::test_insert_typed_working_has_ttl_metadata
        PASS [   0.247s] ( 94/249) contextra-engine collection::tests::insert_tests::test_insert_with_ttl_and_reap_expired_documents
        PASS [   0.009s] ( 95/249) contextra-engine collection::tests::insert_tests::test_put_kv_if_absent_rollback_failure_returns_conflict_error
        PASS [   0.138s] ( 96/249) contextra-engine collection::tests::link_tests::test_link_memories_cycle_prevention_for_all_relations
        PASS [   0.079s] ( 97/249) contextra-engine collection::tests::link_tests::test_relate_rollback_semantics_on_graph_commit_failure
        PASS [   0.009s] ( 98/249) contextra-engine collection::tests::link_tests::test_relate_rollback_semantics_on_storage_commit_failure
        PASS [   0.075s] ( 99/249) contextra-engine collection::tests::link_tests::test_relate_success_visible_in_storage_and_graph
        PASS [   0.100s] (100/249) contextra-engine collection::tests::misc_tests::test_apm7_utf8_multibyte_boundary_handling
        PASS [   0.009s] (101/249) contextra-engine collection::tests::misc_tests::test_collection_embedder_async_embed
        PASS [   0.090s] (102/249) contextra-engine collection::tests::misc_tests::test_collection_mandatory_matrix_empty_inputs
        PASS [   0.057s] (103/249) contextra-engine collection::tests::misc_tests::test_collection_mandatory_matrix_error_paths
        PASS [   0.095s] (104/249) contextra-engine collection::tests::misc_tests::test_collection_mandatory_matrix_happy_path_hand_calculated
        PASS [   0.009s] (105/249) contextra-engine collection::tests::misc_tests::test_compute_default_importance_entropy_and_clamping
        PASS [   0.083s] (106/249) contextra-engine collection::tests::misc_tests::test_doc_id_collision_rejected
        PASS [   0.009s] (107/249) contextra-engine collection::tests::misc_tests::test_extract_effective_importance_defaults
        PASS [   0.008s] (108/249) contextra-engine collection::tests::misc_tests::test_extract_text_with_contextual_prefix
        PASS [   0.010s] (109/249) contextra-engine collection::tests::misc_tests::test_importance_metadata_integration_and_filtering
        PASS [   0.055s] (110/249) contextra-engine collection::tests::misc_tests::test_input_guards_boundary_validation
        PASS [   0.052s] (111/249) contextra-engine collection::tests::misc_tests::test_invalid_doc_ids_rejected
        PASS [   0.014s] (112/249) contextra-engine collection::tests::misc_tests::test_prop_markdown_chunker_never_panics_on_arbitrary_utf8
        PASS [   0.019s] (113/249) contextra-engine collection::tests::read_tests::test_collection_scan_prefix_batches_via_mock_storage
        PASS [  57.021s] (114/249) contextra-engine collection::tests::read_tests::test_maintenance_pagination_over_10k_documents
        PASS [   0.065s] (115/249) contextra-engine collection::tests::read_tests::test_migrate_doc_keys_v1
        PASS [   0.009s] (116/249) contextra-engine collection::tests::search_tests::test_checkpoint_unpin_on_search_error_path
        PASS [   0.158s] (117/249) contextra-engine collection::tests::search_tests::test_community_boost_post_rrf_preserves_non_community_and_reranks
        PASS [   0.220s] (118/249) contextra-engine collection::tests::search_tests::test_post_rrf_supersedes_displacement_truncation_preserves_k
        PASS [   0.141s] (119/249) contextra-engine collection::tests::search_tests::test_query_builder_query_config_include_superseded_displacement
        PASS [   0.053s] (120/249) contextra-engine collection::tests::search_tests::test_search_dimension_mismatch_rejected
        PASS [   0.056s] (121/249) contextra-engine collection::tests::search_tests::test_search_k_zero_returns_canonical_error_message
        PASS [   0.110s] (122/249) contextra-engine collection::tests::update_delete_tests::test_expiry_cleanup_deletes_decayed_working_memory
        PASS [   0.079s] (123/249) contextra-engine collection::tests::update_delete_tests::test_expiry_cleanup_never_deletes_semantic_no_decay
        PASS [   0.080s] (124/249) contextra-engine collection::tests::update_delete_tests::test_ttl_missing_created_at_does_not_expire
        PASS [   0.083s] (125/249) contextra-engine collection::tests::update_delete_tests::test_ttl_overflow_does_not_expire
        PASS [   0.078s] (126/249) contextra-engine collection::tests::update_delete_tests::test_ttl_zero_does_not_expire
        PASS [   0.088s] (127/249) contextra-engine collection::tests::update_delete_tests::test_update_document_importance_persists_model_id_provenance
        PASS [   0.112s] (128/249) contextra-engine contextra_impl::lifecycle::consolidation_launcher_tests::test_custom_lsm_configuration_passthrough
        PASS [   0.213s] (129/249) contextra-engine contextra_impl::lifecycle::consolidation_launcher_tests::test_instance_bound_consolidation_launchers_isolation
        PASS [   0.107s] (130/249) contextra-engine contextra_impl::lifecycle::consolidation_launcher_tests::test_without_consolidation_launcher_initializes_cleanly
        PASS [   0.181s] (131/249) contextra-engine erasure::api::tests::await_purged_starts_purge_without_coalescing_delay
        PASS [   0.442s] (132/249) contextra-engine export::tests::test_export_import_roundtrip
        PASS [   0.063s] (133/249) contextra-engine export::tests::test_import_schema_version_mismatch_fails
        PASS [   0.009s] (134/249) contextra-engine filter::tests::test_extract_memory_type_missing_key_returns_semantic
        PASS [   0.008s] (135/249) contextra-engine filter::tests::test_filter_in_nin_exists_operators
        PASS [   0.010s] (136/249) contextra-engine filter::tests::test_filter_type_mismatch_safety
        PASS [   0.009s] (137/249) contextra-engine filter::tests::test_try_from_all_filter_ops
        PASS [   0.008s] (138/249) contextra-engine filter::tests::test_try_from_empty_and_or_returns_invalid_input_error
        PASS [   0.009s] (139/249) contextra-engine orchestration::tests::test_engine_service_container_wiring
        PASS [   0.009s] (140/249) contextra-engine orchestration::tests::test_typestate_workflow_failure
        PASS [   0.008s] (141/249) contextra-engine orchestration::tests::test_typestate_workflow_success
        PASS [   0.010s] (142/249) contextra-engine temporal_filter::tests::test_apply_temporal_validity_filter_at_historical_superseded_chunk
        PASS [   0.008s] (143/249) contextra-engine temporal_filter::tests::test_bitemporal_and_logic_business_valid_tx_invalid
        PASS [   0.009s] (144/249) contextra-engine temporal_filter::tests::test_temporal_filter_fail_open_without_metadata
        PASS [   0.009s] (145/249) contextra-engine temporal_filter::tests::test_temporal_filter_valid_until_in_past_filtered_out
        PASS [   0.008s] (146/249) contextra-engine temporal_filter::tests::test_validity_window_exact_boundary_semantics
        PASS [   0.007s] (147/249) contextra-engine transaction::compensating_actions::tests::test_docid_u64_overflow_handling
        PASS [   0.009s] (148/249) contextra-engine transaction::db_transaction_rollback::tests::test_rollback_docid_overflow_handling
        PASS [   0.008s] (149/249) contextra-engine transaction::tests::test_commit_intent_arc_serde_kompatibel_mit_vec
        PASS [   0.106s] (150/249) contextra-engine transaction::tests::test_db_transaction_drop_triggers_cleanup
        PASS [   0.115s] (151/249) contextra-engine transaction::tests::test_db_transaction_staging_and_commit
        PASS [   0.053s] (152/249) contextra-engine transaction::tests::test_db_transaction_staging_and_rollback
        PASS [   0.008s] (153/249) contextra-engine::integration auto_extraction_default_enabled::test_auto_extraction_config_default_value
        PASS [   0.087s] (154/249) contextra-engine::integration auto_extraction_runtime_mode::test_auto_extraction_disabled_mode_creates_no_triples_and_provenance_empty
        PASS [   0.088s] (155/249) contextra-engine::integration auto_extraction_runtime_mode::test_auto_extraction_enabled_mode_creates_triples
        PASS [   0.113s] (156/249) contextra-engine::integration auto_extraction_runtime_mode::test_auto_extraction_profile_switch_affects_only_new_inserts
        PASS [   0.091s] (157/249) contextra-engine::integration auto_extraction_wiring::test_auto_extraction_default_config_creates_edges_in_graph_index
        PASS [   0.087s] (158/249) contextra-engine::integration auto_extraction_wiring::test_auto_extraction_disabled_no_llm_calls
        PASS [   0.087s] (159/249) contextra-engine::integration auto_extraction_wiring::test_auto_extraction_enabled_creates_edges
        PASS [   0.090s] (160/249) contextra-engine::integration auto_extraction_wiring::test_auto_extraction_llm_error_best_effort
        PASS [   0.090s] (161/249) contextra-engine::integration auto_extraction_wiring::test_auto_extraction_low_confidence_ignored
        PASS [   0.169s] (162/249) contextra-engine::integration auto_triple_extraction::test_auto_triple_extraction_default_config_creates_graph_edges
        PASS [   0.009s] (163/249) contextra-engine::integration chunker_golden_tests::test_golden_cases_01_to_27
        PASS [   0.011s] (164/249) contextra-engine::integration chunker_hardening_tests::prop_source_span_matches_unsynthesized_content
        PASS [   0.008s] (165/249) contextra-engine::integration chunker_hardening_tests::test_crlf_document_span_accuracy
        PASS [   0.008s] (166/249) contextra-engine::integration chunker_hardening_tests::test_extreme_configs_max_tokens_zero_and_usize_max
        PASS [   0.010s] (167/249) contextra-engine::integration chunker_hardening_tests::test_fence_length_4_nested_backticks
        PASS [   0.008s] (168/249) contextra-engine::integration chunker_hardening_tests::test_setext_headings_h1_and_h2
        PASS [   0.009s] (169/249) contextra-engine::integration chunker_hardening_tests::test_tilde_fence_with_ignored_heading
        PASS [   0.008s] (170/249) contextra-engine::integration chunker_robustness::test_chunker_markdown_utf8_and_boundary_safety
        PASS [   0.010s] (171/249) contextra-engine::integration collection_differential_oracle::test_collection_search_differential_against_oracle
        PASS [   0.009s] (172/249) contextra-engine::integration collection_differential_oracle::test_tie_breaking_total_order_oracle
        PASS [   0.008s] (173/249) contextra-engine::integration collection_tenant_isolation_veto_f10::test_veto_f10_doc_id_namespace_isolation
        PASS [   0.009s] (174/249) contextra-engine::integration collection_tenant_isolation_veto_f10::test_veto_f10_namespace_never_from_search_params
        PASS [   0.261s] (175/249) contextra-engine::integration commit_crash_consistency::test_crash_after_storage_commit_recovers_indices_from_storage
        PASS [   0.075s] (176/249) contextra-engine::integration commit_crash_consistency::test_storage_commit_failure_leaves_no_orphaned_index_entries
        PASS [   0.131s] (177/249) contextra-engine::integration crud_error_robustness::test_crud_error_path_robustness_returns_typed_errors
        PASS [   0.009s] (178/249) contextra-engine::integration decay_and_expiry::test_adaptive_decay_controller_temperature_and_eviction
        PASS [   0.271s] (179/249) contextra-engine::integration decay_and_expiry::test_expiry_reaper_cleans_expired_working_memory
        PASS [   0.167s] (180/249) contextra-engine::integration decay_and_expiry::test_trigger_expiry_cleanup_with_custom_clock
        PASS [   0.055s] (181/249) contextra-engine::integration engine_commit_crash_points::test_f19_intent_put_failure_triggers_rollback
        PASS [   0.078s] (182/249) contextra-engine::integration engine_commit_crash_points::test_f20_pending_intent_written_first
        PASS [   0.078s] (183/249) contextra-engine::integration engine_commit_crash_points::test_fingerprint_commit_failure_binds_nothing
        PASS [   0.106s] (184/249) contextra-engine::integration engine_commit_crash_points::test_insert_pending_commit_failure_keeps_old_document_and_vector
        PASS [   0.224s] (185/249) contextra-engine::integration engine_commit_crash_points::test_t06_committed_marker_write_failure_retries
        PASS [   0.126s] (186/249) contextra-engine::integration engine_recovery_crash_windows::test_crash_after_graph_staging_before_storage_commit
        PASS [   0.124s] (187/249) contextra-engine::integration engine_recovery_crash_windows::test_crash_after_text_staging_before_intent_write
        PASS [   0.088s] (188/249) contextra-engine::integration engine_recovery_crash_windows::test_pending_intent_without_storage_commit_cleans_indices
        PASS [   0.267s] (189/249) contextra-engine::integration engine_recovery_crash_windows::test_storage_commit_success_committed_marker_failure_recovery
        PASS [   0.365s] (190/249) contextra-engine::integration export_import_roundtrip::test_export_import_collection_roundtrip_and_schema_validation
        PASS [   0.270s] (191/249) contextra-engine::integration filter_metadata_eval::test_filter_metadata_expression_evaluation_and_error_paths
        PASS [   8.184s] (192/249) contextra-engine::integration hybrid_adaptive_overfetch::test_adaptive_overfetch_1_percent_selectivity
        PASS [   2.630s] (193/249) contextra-engine::integration hybrid_adaptive_overfetch::test_adaptive_overfetch_stage_progression_reporting
        PASS [   0.215s] (194/249) contextra-engine::integration hybrid_pathrag_snapshot::test_pathrag_snapshot_isolation
        PASS [   0.203s] (195/249) contextra-engine::integration hybrid_query_fusion::test_hybrid_query_fusion_signals_ranking_and_k_zero_boundary
        PASS [   0.096s] (196/249) contextra-engine::integration hybrid_signal_failure_semantics::test_signal_failure_degrade_policy_delivers_partial_results_with_report
        PASS [   0.097s] (197/249) contextra-engine::integration hybrid_signal_failure_semantics::test_signal_failure_fail_policy_returns_error
        PASS [   0.460s] (198/249) contextra-engine::integration invariant_determinism::test_determinism_p28_identical_sequence_produces_bit_identical_output
        PASS [   0.202s] (199/249) contextra-engine::integration invariant_durability::test_durability_after_wal_commit_and_simulated_crash
        PASS [   0.159s] (200/249) contextra-engine::integration invariant_isolation::test_mvcc_isolation_uncommitted_writes_invisible
        PASS [   0.214s] (201/249) contextra-engine::integration invariant_tenant_isolation::test_tenant_isolation_cross_tenant_document_and_collection_operations
        PASS [   0.190s] (202/249) contextra-engine::integration invariant_tenant_isolation::test_tenant_isolation_via_collection_for_tenant
        PASS [   0.056s] (203/249) contextra-engine::integration kv_lock_send_and_ordering::test_collection_futures_are_send
        PASS [   0.193s] (204/249) contextra-engine::integration kv_lock_send_and_ordering::test_concurrent_lock_acquisition_deadlock_free
        PASS [   0.135s] (205/249) contextra-engine::integration metrics_instrumentation::test_default_noop_metrics_sink_runs_without_errors
        PASS [   0.137s] (206/249) contextra-engine::integration metrics_instrumentation::test_insert_emits_commit_latency_metric
        PASS [   0.138s] (207/249) contextra-engine::integration metrics_instrumentation::test_panicking_metrics_sink_does_not_fail_commit
        PASS [   0.114s] (208/249) contextra-engine::integration metrics_instrumentation::test_repair_emits_rebuild_duration_metric
        PASS [   0.154s] (209/249) contextra-engine::integration metrics_instrumentation::test_search_emits_signal_latency_metrics_without_pii
        PASS [   0.131s] (210/249) contextra-engine::integration multi_index_transaction::test_db_transaction_multi_index_staging_commit_and_rollback
        PASS [   0.086s] (211/249) contextra-engine::integration openie_determinism_and_provenance::test_openie_deletion_orphan_simulation
        PASS [   0.084s] (212/249) contextra-engine::integration openie_determinism_and_provenance::test_openie_edge_provenance_source_doc_id
        PASS [   0.009s] (213/249) contextra-engine::integration openie_determinism_and_provenance::test_openie_extraction_determinism
        PASS [   0.235s] (214/249) contextra-engine::integration pending_embeddings::late_vector_never_revives_deleted_or_overwritten_document
        PASS [   0.136s] (215/249) contextra-engine::integration pending_embeddings::pending_overwrite_removes_old_vector
        PASS [   0.231s] (216/249) contextra-engine::integration pending_embeddings::pending_survives_restart_and_dimension_is_fixed_later
        PASS [   0.133s] (217/249) contextra-engine::integration query_builder_scope_acorn::test_acorn_hard_boundary_scoping_returns_only_allowed_doc_ids
        PASS [   0.109s] (218/249) contextra-engine::integration query_builder_scope_acorn::test_query_builder_without_scope_preserves_standard_execution
        PASS [   0.080s] (219/249) contextra-engine::integration query_builder_scope_acorn::test_scope_with_unsupported_index_returns_capability_error
        PASS [   0.252s] (220/249) contextra-engine::integration query_builder_time_travel::test_query_builder_as_of_historical_time_travel_filtering
        PASS [   0.009s] (221/249) contextra-engine::integration rule_based_extraction_determinism::test_rule_based_extraction_100_runs_determinism
        PASS [   0.008s] (222/249) contextra-engine::integration rule_based_extraction_determinism::test_rule_based_extraction_edge_cases
        PASS [   0.082s] (223/249) contextra-engine::integration rule_based_extraction_determinism::test_rule_based_extraction_provenance_100_percent
        PASS [   0.009s] (224/249) contextra-engine::integration ssi_read_path_coverage::test_non_ssi_storage_engine_startup_behavior
        PASS [   0.138s] (225/249) contextra-engine::integration ssi_read_path_coverage::test_ssi_coverage_get_tracked
        PASS [   0.116s] (226/249) contextra-engine::integration ssi_read_path_coverage::test_ssi_coverage_link_memories
        PASS [   0.095s] (227/249) contextra-engine::integration ssi_read_path_coverage::test_ssi_coverage_update_importance
        PASS [   0.146s] (228/249) contextra-engine::integration tenant_collection_handle_sharing::test_tenant_handles_are_isolated_for_different_tenants
        PASS [   0.140s] (229/249) contextra-engine::integration tenant_collection_handle_sharing::test_tenant_handles_are_shared_for_same_tenant_and_collection
        PASS [   0.402s] (230/249) contextra-engine::integration tenant_index_persistence_reload::test_tenant_drop_collection_invalidates_cache_and_clears_data
        PASS [   0.260s] (231/249) contextra-engine::integration tenant_index_persistence_reload::test_tenant_index_persistence_and_vector_search_reload
        PASS [   0.103s] (232/249) contextra-engine::integration tenant_policy_required::test_tenant_policy_optional_allows_non_tenant_collections
        PASS [   0.113s] (233/249) contextra-engine::integration tenant_policy_required::test_tenant_policy_required_denies_non_tenant_collections
        PASS [   0.363s] (234/249) contextra-engine::integration tenant_wrapper_coverage::test_tenant_scoped_storage_full_coverage
        PASS [   0.162s] (235/249) contextra-engine::integration tx_fault_injection::test_tx_fault_after_hnsw_insert
        PASS [   0.190s] (236/249) contextra-engine::integration tx_fault_injection::test_tx_fault_after_lsm_write
        PASS [   0.159s] (237/249) contextra-engine::integration tx_fault_injection::test_tx_fault_after_text_index_update
        PASS [   0.208s] (238/249) contextra-engine::integration tx_fault_injection::test_tx_fault_crash_between_intent_log_and_execution
        PASS [   0.111s] (239/249) contextra-engine::integration tx_fault_injection::test_tx_fault_double_failure_in_compensation
        PASS [   0.134s] (240/249) contextra-engine::integration tx_fault_injection::test_tx_ghost_hit_prevention_after_rollback
        PASS [   0.229s] (241/249) contextra-engine::integration tx_recovery_and_erasure::test_tx_erasure_across_all_indices
        PASS [   0.203s] (242/249) contextra-engine::integration tx_recovery_and_erasure::test_tx_erasure_tombstone_consistency
        PASS [   0.119s] (243/249) contextra-engine::integration tx_recovery_and_erasure::test_tx_idempotency_of_compensation_and_recovery
        PASS [   0.142s] (244/249) contextra-engine::integration tx_recovery_and_erasure::test_tx_multi_document_rollback
        PASS [   0.155s] (245/249) contextra-engine::integration tx_recovery_and_erasure::test_tx_no_orphaned_intents_after_commit_and_rollback
        PASS [   0.173s] (246/249) contextra-engine::integration tx_recovery_and_erasure::test_tx_tenant_isolation_during_rollback
        PASS [   3.074s] (247/249) contextra-engine::integration write_skew_via_engine_api::prop_concurrent_engine_transactions_serializable
        PASS [   0.060s] (248/249) contextra-engine::integration write_skew_via_engine_api::test_engine_storage_supports_ssi_tracking
        PASS [   0.146s] (249/249) contextra-engine::integration write_skew_via_engine_api::test_write_skew_prevention_via_engine_api
────────────
     Summary [ 175.442s] 249 tests run: 249 passed, 0 skipped

##### doc: cargo test --release -p contextra-engine --locked --no-fail-fast --doc
    Finished `release` profile [optimized] target(s) in 0.21s
   Doc-tests contextra_engine

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

```

## `stress__arch-tests` - UNGUELTIG

8 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 4 Laeufe [nextest] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar)

```

$ cargo test --release -p contextra-arch-tests --locked --no-fail-fast --no-run --lib --test arch
   Compiling serde_core v1.0.229
   Compiling serde v1.0.229
   Compiling equivalent v1.0.2
   Compiling hashbrown v0.17.1
   Compiling indexmap v2.14.1
   Compiling serde_spanned v0.6.9
   Compiling toml_datetime v0.6.11
   Compiling toml_write v0.1.2
   Compiling winnow v0.7.15
   Compiling toml_edit v0.22.27
   Compiling toml v0.8.23
   Compiling contextra-arch-tests v0.1.0 (<REPO>/tests/arch)
    Finished `release` profile [optimized] target(s) in 50.72s
  Executable unittests src/lib.rs (target/release/deps/contextra_arch_tests-0aee398dafc54dde)
  Executable tests/arch.rs (target/release/deps/arch-656fb164fa0b0dd9)

##### par#1: cargo nextest run --release -p contextra-arch-tests --locked --no-fail-fast --retries 0 --color never --status-level pass --no-tests pass --lib --test arch
    Finished `release` profile [optimized] target(s) in 0.15s
────────────
 Nextest run ID b1cb8bd0-6fef-4bad-86e8-cfd12b63951a with nextest profile: default
    Starting 8 tests across 2 binaries
        PASS [   0.010s] (1/8) contextra-arch-tests tests::erkennt_aufwaerts_abhaengigkeit
        PASS [   0.010s] (2/8) contextra-arch-tests tests::erkennt_tokio_in_ring0
        PASS [   0.010s] (3/8) contextra-arch-tests tests::erlaubt_abwaerts_abhaengigkeit
        PASS [   0.010s] (4/8) contextra-arch-tests tests::capabilities_erkennt_verbotene_interne_abhaengigkeit
        PASS [   0.010s] (5/8) contextra-arch-tests tests::strip_comments_and_strings_ignoriert_falschpositive_und_erhaelt_zeilen
        PASS [   0.020s] (6/8) contextra-arch-tests::arch ring_regeln_gelten
        PASS [   0.021s] (7/8) contextra-arch-tests::arch capabilities_kanten_gelten
        PASS [   0.194s] (8/8) contextra-arch-tests::arch unsafe_nur_in_inseln
────────────
     Summary [   0.195s] 8 tests run: 8 passed, 0 skipped

##### t1#2: cargo nextest run --release -p contextra-arch-tests --locked --no-fail-fast --retries 0 --color never --status-level pass --no-tests pass --lib --test arch --test-threads 1
    Finished `release` profile [optimized] target(s) in 0.16s
────────────
 Nextest run ID f3afea3c-de32-4e64-9b5b-368a8782b6d0 with nextest profile: default
    Starting 8 tests across 2 binaries
        PASS [   0.007s] (1/8) contextra-arch-tests tests::capabilities_erkennt_verbotene_interne_abhaengigkeit
        PASS [   0.008s] (2/8) contextra-arch-tests tests::erkennt_aufwaerts_abhaengigkeit
        PASS [   0.007s] (3/8) contextra-arch-tests tests::erkennt_tokio_in_ring0
        PASS [   0.008s] (4/8) contextra-arch-tests tests::erlaubt_abwaerts_abhaengigkeit
        PASS [   0.008s] (5/8) contextra-arch-tests tests::strip_comments_and_strings_ignoriert_falschpositive_und_erhaelt_zeilen
        PASS [   0.014s] (6/8) contextra-arch-tests::arch capabilities_kanten_gelten
        PASS [   0.010s] (7/8) contextra-arch-tests::arch ring_regeln_gelten
        PASS [   0.081s] (8/8) contextra-arch-tests::arch unsafe_nur_in_inseln
────────────
     Summary [   0.145s] 8 tests run: 8 passed, 0 skipped

##### t2n#3: cargo nextest run --release -p contextra-arch-tests --locked --no-fail-fast --retries 0 --color never --status-level pass --no-tests pass --lib --test arch --test-threads 16
    Finished `release` profile [optimized] target(s) in 0.16s
────────────
 Nextest run ID 556db2eb-f9fc-4926-be41-4af589e3c12b with nextest profile: default
    Starting 8 tests across 2 binaries
        PASS [   0.010s] (1/8) contextra-arch-tests tests::erkennt_tokio_in_ring0
        PASS [   0.011s] (2/8) contextra-arch-tests tests::erkennt_aufwaerts_abhaengigkeit
        PASS [   0.011s] (3/8) contextra-arch-tests tests::erlaubt_abwaerts_abhaengigkeit
        PASS [   0.011s] (4/8) contextra-arch-tests tests::strip_comments_and_strings_ignoriert_falschpositive_und_erhaelt_zeilen
        PASS [   0.011s] (5/8) contextra-arch-tests tests::capabilities_erkennt_verbotene_interne_abhaengigkeit
        PASS [   0.013s] (6/8) contextra-arch-tests::arch ring_regeln_gelten
        PASS [   0.014s] (7/8) contextra-arch-tests::arch capabilities_kanten_gelten
        PASS [   0.084s] (8/8) contextra-arch-tests::arch unsafe_nur_in_inseln
────────────
     Summary [   0.085s] 8 tests run: 8 passed, 0 skipped

##### ign: cargo nextest run --release -p contextra-arch-tests --locked --no-fail-fast --retries 0 --color never --status-level pass --no-tests pass --lib --test arch --run-ignored all --test-threads 1
    Finished `release` profile [optimized] target(s) in 0.16s
────────────
 Nextest run ID 29e2e424-8e9d-4386-adf9-cb8cbb37280f with nextest profile: default
    Starting 8 tests across 2 binaries
        PASS [   0.007s] (1/8) contextra-arch-tests tests::capabilities_erkennt_verbotene_interne_abhaengigkeit
        PASS [   0.008s] (2/8) contextra-arch-tests tests::erkennt_aufwaerts_abhaengigkeit
        PASS [   0.008s] (3/8) contextra-arch-tests tests::erkennt_tokio_in_ring0
        PASS [   0.008s] (4/8) contextra-arch-tests tests::erlaubt_abwaerts_abhaengigkeit
        PASS [   0.007s] (5/8) contextra-arch-tests tests::strip_comments_and_strings_ignoriert_falschpositive_und_erhaelt_zeilen
        PASS [   0.013s] (6/8) contextra-arch-tests::arch capabilities_kanten_gelten
        PASS [   0.010s] (7/8) contextra-arch-tests::arch ring_regeln_gelten
        PASS [   0.082s] (8/8) contextra-arch-tests::arch unsafe_nur_in_inseln
────────────
     Summary [   0.145s] 8 tests run: 8 passed, 0 skipped

##### doc: cargo test --release -p contextra-arch-tests --locked --no-fail-fast --doc
    Finished `release` profile [optimized] target(s) in 0.16s
   Doc-tests contextra_arch_tests

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

```

## `stress__bench` - UNGUELTIG

31 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 4 Laeufe [nextest] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar)

```
   Compiling contextra-types v0.1.0 (<REPO>/crates/contextra-types)
   Compiling contextra-ports v0.1.0 (<REPO>/crates/contextra-ports)
   Compiling tokio v1.54.1
   Compiling contextra-sys v0.1.0 (<REPO>/crates/contextra-sys)
   Compiling aes-gcm-siv v0.11.1
   Compiling contextra-mvcc v0.1.0 (<REPO>/crates/contextra-mvcc)
   Compiling contextra-crypto v0.1.0 (<REPO>/crates/contextra-crypto)
   Compiling tokio-util v0.7.19
   Compiling adler2 v2.0.1
   Compiling simd-adler32 v0.3.10
   Compiling contextra-text v0.1.0 (<REPO>/crates/contextra-text)
   Compiling miniz_oxide v0.9.1
   Compiling contextra-store v0.1.0 (<REPO>/crates/contextra-store)
   Compiling contextra-vector v0.1.0 (<REPO>/crates/contextra-vector)
   Compiling contextra-graph v0.1.0 (<REPO>/crates/contextra-graph)
   Compiling contextra-checkpoint v0.1.0 (<REPO>/crates/contextra-checkpoint)
   Compiling contextra-rank v0.1.0 (<REPO>/crates/contextra-rank)
   Compiling anyhow v1.0.104
   Compiling contextra-engine v0.1.0 (<REPO>/crates/contextra-engine)
   Compiling flate2 v1.1.10
   Compiling crossbeam-channel v0.5.17
   Compiling nom v8.0.0
   Compiling base64 v0.22.1
   Compiling hdrhistogram v7.6.0
   Compiling contextra-db v0.1.0 (<REPO>/crates/contextra-db)
   Compiling contextra-bench v0.1.0 (<REPO>/benchmarks/contextra-bench)
   Compiling criterion v0.5.1
    Finished `release` profile [optimized] target(s) in 9m 33s
  Executable unittests src/lib.rs (target/release/deps/contextra_bench-15f1b54fd837dfe9)
  Executable unittests src/bin/compare_baseline.rs (target/release/deps/compare_baseline-bd6424c7e362e9a1)
  Executable unittests src/main.rs (target/release/deps/contextra_bench-930e04271d26aaf7)
  Executable unittests src/bin/scale_100k.rs (target/release/deps/scale_100k-f79d5f6e86917226)
  Executable tests/compare_baseline_test.rs (target/release/deps/compare_baseline_test-7491e75ed98fde81)
  Executable tests/scale_100k_smoke.rs (target/release/deps/scale_100k_smoke-18f4e93e08858f09)

##### par#1: cargo nextest run --release -p contextra-bench --locked --no-fail-fast --retries 0 --color never --status-level pass --no-tests pass --lib --bin compare-baseline --bin contextra-bench --bin scale-100k --test compare_baseline_test --test scale_100k_smoke
    Finished `release` profile [optimized] target(s) in 0.30s
────────────
 Nextest run ID d3e1622a-806b-4af7-a42c-4810fb6f67c5 with nextest profile: default
    Starting 31 tests across 6 binaries
        PASS [   0.014s] ( 1/31) contextra-bench compare::tests::test_compare_metrics_missing_section
        PASS [   0.014s] ( 2/31) contextra-bench compare::tests::test_compare_metrics_nan_and_inf_detection
        PASS [   0.014s] ( 3/31) contextra-bench compare::tests::test_compare_metrics_regression_exceeds_threshold
        PASS [   0.016s] ( 4/31) contextra-bench adapters::tests::test_adapter_sketches_basic_contract
        PASS [   0.016s] ( 5/31) contextra-bench compare::tests::test_compare_metrics_within_threshold_passes
        PASS [   0.017s] ( 6/31) contextra-bench compare::tests::test_compare_metrics_improvement_emits_info
        PASS [   0.017s] ( 7/31) contextra-bench compare::tests::test_compare_metrics_invalid_threshold
        PASS [   0.018s] ( 8/31) contextra-bench compare::tests::test_compare_metrics_happy_path_equal
        PASS [   0.013s] ( 9/31) contextra-bench compare::tests::test_compare_metrics_zero_baseline
        PASS [   0.014s] (10/31) contextra-bench matrix::tests::test_rank_api_rrf_integration
        PASS [   0.015s] (11/31) contextra-bench matrix::tests::test_rank_api_score_normalized_integration
        PASS [   0.015s] (12/31) contextra-bench metrics::tests::test_mrr_at_k_hand_calculated
        PASS [   0.015s] (13/31) contextra-bench metrics::tests::test_ndcg_at_k_hand_calculated
        PASS [   0.017s] (14/31) contextra-bench matrix::tests::test_rank_api_weighted_rrf_integration
        PASS [   0.016s] (15/31) contextra-bench metrics::tests::test_recall_at_k_hand_calculated
        PASS [   0.019s] (16/31) contextra-bench metrics::tests::test_latency_percentiles_hand_calculated
        PASS [   0.019s] (17/31) contextra-bench regression_gate::tests::test_regression_gate_error_cases
        PASS [   0.018s] (18/31) contextra-bench regression_gate::tests::test_regression_gate_passes_when_equal
        PASS [   0.021s] (19/31) contextra-bench regression_gate::tests::test_regression_gate_fails_on_drop
        PASS [   0.020s] (20/31) contextra-bench regression_gate::tests::test_regression_gate_updates_baseline
        PASS [   0.019s] (21/31) contextra-bench::compare_baseline_test test_missing_metric_sections_triggers_regression
        PASS [   0.021s] (22/31) contextra-bench::compare_baseline_test test_compare_metrics_files_errors
        PASS [   0.019s] (23/31) contextra-bench::compare_baseline_test test_nan_inf_metric_values_trigger_regression
        PASS [   0.021s] (24/31) contextra-bench::compare_baseline_test test_simulated_current_10pp_below_baseline_triggers_regression
        PASS [   0.015s] (25/31) contextra-bench::compare_baseline_test test_simulated_current_above_baseline_emits_info_no_regression
        PASS [   0.019s] (26/31) contextra-bench::compare_baseline_test test_simulated_current_within_tolerance_passes
        PASS [   0.018s] (27/31) contextra-bench::compare_baseline_test test_zero_baseline_cases
        PASS [   0.018s] (28/31) contextra-bench::bin/contextra-bench tests::skipped_reranking_is_not_reported_as_zero_recall
        PASS [   0.021s] (29/31) contextra-bench::bin/contextra-bench tests::test_create_synthetic_corpus_integrity
        PASS [  27.714s] (30/31) contextra-bench::bin/contextra-bench tests::test_benchmark_scenarios_execution
        SLOW [> 60.000s] (─────) contextra-bench::scale_100k_smoke test_scale_100k_smoke
        PASS [  61.271s] (31/31) contextra-bench::scale_100k_smoke test_scale_100k_smoke
────────────
     Summary [  61.325s] 31 tests run: 31 passed (1 slow), 0 skipped

##### t1#2: cargo nextest run --release -p contextra-bench --locked --no-fail-fast --retries 0 --color never --status-level pass --no-tests pass --lib --bin compare-baseline --bin contextra-bench --bin scale-100k --test compare_baseline_test --test scale_100k_smoke --test-threads 1
    Finished `release` profile [optimized] target(s) in 0.22s
────────────
 Nextest run ID 9b4084fc-e3a0-45f6-b8de-9098c8626d12 with nextest profile: default
    Starting 31 tests across 6 binaries
        PASS [   0.008s] ( 1/31) contextra-bench adapters::tests::test_adapter_sketches_basic_contract
        PASS [   0.008s] ( 2/31) contextra-bench compare::tests::test_compare_metrics_happy_path_equal
        PASS [   0.009s] ( 3/31) contextra-bench compare::tests::test_compare_metrics_improvement_emits_info
        PASS [   0.008s] ( 4/31) contextra-bench compare::tests::test_compare_metrics_invalid_threshold
        PASS [   0.008s] ( 5/31) contextra-bench compare::tests::test_compare_metrics_missing_section
        PASS [   0.007s] ( 6/31) contextra-bench compare::tests::test_compare_metrics_nan_and_inf_detection
        PASS [   0.009s] ( 7/31) contextra-bench compare::tests::test_compare_metrics_regression_exceeds_threshold
        PASS [   0.008s] ( 8/31) contextra-bench compare::tests::test_compare_metrics_within_threshold_passes
        PASS [   0.009s] ( 9/31) contextra-bench compare::tests::test_compare_metrics_zero_baseline
        PASS [   0.008s] (10/31) contextra-bench matrix::tests::test_rank_api_rrf_integration
        PASS [   0.008s] (11/31) contextra-bench matrix::tests::test_rank_api_score_normalized_integration
        PASS [   0.009s] (12/31) contextra-bench matrix::tests::test_rank_api_weighted_rrf_integration
        PASS [   0.008s] (13/31) contextra-bench metrics::tests::test_latency_percentiles_hand_calculated
        PASS [   0.009s] (14/31) contextra-bench metrics::tests::test_mrr_at_k_hand_calculated
        PASS [   0.008s] (15/31) contextra-bench metrics::tests::test_ndcg_at_k_hand_calculated
        PASS [   0.009s] (16/31) contextra-bench metrics::tests::test_recall_at_k_hand_calculated
        PASS [   0.008s] (17/31) contextra-bench regression_gate::tests::test_regression_gate_error_cases
        PASS [   0.009s] (18/31) contextra-bench regression_gate::tests::test_regression_gate_fails_on_drop
        PASS [   0.009s] (19/31) contextra-bench regression_gate::tests::test_regression_gate_passes_when_equal
        PASS [   0.008s] (20/31) contextra-bench regression_gate::tests::test_regression_gate_updates_baseline
        PASS [   0.010s] (21/31) contextra-bench::compare_baseline_test test_compare_metrics_files_errors
        PASS [   0.008s] (22/31) contextra-bench::compare_baseline_test test_missing_metric_sections_triggers_regression
        PASS [   0.007s] (23/31) contextra-bench::compare_baseline_test test_nan_inf_metric_values_trigger_regression
        PASS [   0.008s] (24/31) contextra-bench::compare_baseline_test test_simulated_current_10pp_below_baseline_triggers_regression
        PASS [   0.008s] (25/31) contextra-bench::compare_baseline_test test_simulated_current_above_baseline_emits_info_no_regression
        PASS [   0.007s] (26/31) contextra-bench::compare_baseline_test test_simulated_current_within_tolerance_passes
        PASS [   0.007s] (27/31) contextra-bench::compare_baseline_test test_zero_baseline_cases
        PASS [  45.145s] (28/31) contextra-bench::scale_100k_smoke test_scale_100k_smoke
        PASS [   0.008s] (29/31) contextra-bench::bin/contextra-bench tests::skipped_reranking_is_not_reported_as_zero_recall
        PASS [  13.947s] (30/31) contextra-bench::bin/contextra-bench tests::test_benchmark_scenarios_execution
        PASS [   0.011s] (31/31) contextra-bench::bin/contextra-bench tests::test_create_synthetic_corpus_integrity
────────────
     Summary [  59.336s] 31 tests run: 31 passed, 0 skipped

##### t2n#3: cargo nextest run --release -p contextra-bench --locked --no-fail-fast --retries 0 --color never --status-level pass --no-tests pass --lib --bin compare-baseline --bin contextra-bench --bin scale-100k --test compare_baseline_test --test scale_100k_smoke --test-threads 16
    Finished `release` profile [optimized] target(s) in 0.23s
────────────
 Nextest run ID 6a5831da-fd68-4898-a742-bc19eb19994b with nextest profile: default
    Starting 31 tests across 6 binaries
        PASS [   0.011s] ( 1/31) contextra-bench compare::tests::test_compare_metrics_invalid_threshold
        PASS [   0.011s] ( 2/31) contextra-bench compare::tests::test_compare_metrics_zero_baseline
        PASS [   0.011s] ( 3/31) contextra-bench matrix::tests::test_rank_api_rrf_integration
        PASS [   0.012s] ( 4/31) contextra-bench compare::tests::test_compare_metrics_regression_exceeds_threshold
        PASS [   0.015s] ( 5/31) contextra-bench compare::tests::test_compare_metrics_happy_path_equal
        PASS [   0.018s] ( 6/31) contextra-bench compare::tests::test_compare_metrics_nan_and_inf_detection
        PASS [   0.018s] ( 7/31) contextra-bench metrics::tests::test_mrr_at_k_hand_calculated
        PASS [   0.020s] ( 8/31) contextra-bench compare::tests::test_compare_metrics_improvement_emits_info
        PASS [   0.021s] ( 9/31) contextra-bench adapters::tests::test_adapter_sketches_basic_contract
        PASS [   0.022s] (10/31) contextra-bench metrics::tests::test_recall_at_k_hand_calculated
        PASS [   0.025s] (11/31) contextra-bench metrics::tests::test_ndcg_at_k_hand_calculated
        PASS [   0.025s] (12/31) contextra-bench compare::tests::test_compare_metrics_within_threshold_passes
        PASS [   0.016s] (13/31) contextra-bench regression_gate::tests::test_regression_gate_fails_on_drop
        PASS [   0.027s] (14/31) contextra-bench compare::tests::test_compare_metrics_missing_section
        PASS [   0.018s] (15/31) contextra-bench regression_gate::tests::test_regression_gate_error_cases
        PASS [   0.014s] (16/31) contextra-bench::compare_baseline_test test_missing_metric_sections_triggers_regression
        PASS [   0.031s] (17/31) contextra-bench metrics::tests::test_latency_percentiles_hand_calculated
        PASS [   0.032s] (18/31) contextra-bench matrix::tests::test_rank_api_weighted_rrf_integration
        PASS [   0.014s] (19/31) contextra-bench::compare_baseline_test test_simulated_current_10pp_below_baseline_triggers_regression
        PASS [   0.019s] (20/31) contextra-bench::compare_baseline_test test_nan_inf_metric_values_trigger_regression
        PASS [   0.026s] (21/31) contextra-bench regression_gate::tests::test_regression_gate_updates_baseline
        PASS [   0.040s] (22/31) contextra-bench matrix::tests::test_rank_api_score_normalized_integration
        PASS [   0.019s] (23/31) contextra-bench::compare_baseline_test test_simulated_current_within_tolerance_passes
        PASS [   0.027s] (24/31) contextra-bench::compare_baseline_test test_compare_metrics_files_errors
        PASS [   0.014s] (25/31) contextra-bench::bin/contextra-bench tests::skipped_reranking_is_not_reported_as_zero_recall
        PASS [   0.031s] (26/31) contextra-bench regression_gate::tests::test_regression_gate_passes_when_equal
        PASS [   0.023s] (27/31) contextra-bench::compare_baseline_test test_simulated_current_above_baseline_emits_info_no_regression
        PASS [   0.019s] (28/31) contextra-bench::compare_baseline_test test_zero_baseline_cases
        PASS [   0.022s] (29/31) contextra-bench::bin/contextra-bench tests::test_create_synthetic_corpus_integrity
        PASS [  24.664s] (30/31) contextra-bench::bin/contextra-bench tests::test_benchmark_scenarios_execution
        PASS [  56.718s] (31/31) contextra-bench::scale_100k_smoke test_scale_100k_smoke
────────────
     Summary [  56.746s] 31 tests run: 31 passed, 0 skipped

##### ign: cargo nextest run --release -p contextra-bench --locked --no-fail-fast --retries 0 --color never --status-level pass --no-tests pass --lib --bin compare-baseline --bin contextra-bench --bin scale-100k --test compare_baseline_test --test scale_100k_smoke --run-ignored all --test-threads 1
    Finished `release` profile [optimized] target(s) in 0.23s
────────────
 Nextest run ID d5c90064-e014-4512-b3fd-7832b83f6a2f with nextest profile: default
    Starting 31 tests across 6 binaries
        PASS [   0.009s] ( 1/31) contextra-bench adapters::tests::test_adapter_sketches_basic_contract
        PASS [   0.008s] ( 2/31) contextra-bench compare::tests::test_compare_metrics_happy_path_equal
        PASS [   0.007s] ( 3/31) contextra-bench compare::tests::test_compare_metrics_improvement_emits_info
        PASS [   0.007s] ( 4/31) contextra-bench compare::tests::test_compare_metrics_invalid_threshold
        PASS [   0.009s] ( 5/31) contextra-bench compare::tests::test_compare_metrics_missing_section
        PASS [   0.008s] ( 6/31) contextra-bench compare::tests::test_compare_metrics_nan_and_inf_detection
        PASS [   0.009s] ( 7/31) contextra-bench compare::tests::test_compare_metrics_regression_exceeds_threshold
        PASS [   0.007s] ( 8/31) contextra-bench compare::tests::test_compare_metrics_within_threshold_passes
        PASS [   0.007s] ( 9/31) contextra-bench compare::tests::test_compare_metrics_zero_baseline
        PASS [   0.009s] (10/31) contextra-bench matrix::tests::test_rank_api_rrf_integration
        PASS [   0.010s] (11/31) contextra-bench matrix::tests::test_rank_api_score_normalized_integration
        PASS [   0.009s] (12/31) contextra-bench matrix::tests::test_rank_api_weighted_rrf_integration
        PASS [   0.008s] (13/31) contextra-bench metrics::tests::test_latency_percentiles_hand_calculated
        PASS [   0.007s] (14/31) contextra-bench metrics::tests::test_mrr_at_k_hand_calculated
        PASS [   0.009s] (15/31) contextra-bench metrics::tests::test_ndcg_at_k_hand_calculated
        PASS [   0.008s] (16/31) contextra-bench metrics::tests::test_recall_at_k_hand_calculated
        PASS [   0.009s] (17/31) contextra-bench regression_gate::tests::test_regression_gate_error_cases
        PASS [   0.008s] (18/31) contextra-bench regression_gate::tests::test_regression_gate_fails_on_drop
        PASS [   0.010s] (19/31) contextra-bench regression_gate::tests::test_regression_gate_passes_when_equal
        PASS [   0.007s] (20/31) contextra-bench regression_gate::tests::test_regression_gate_updates_baseline
        PASS [   0.009s] (21/31) contextra-bench::compare_baseline_test test_compare_metrics_files_errors
        PASS [   0.007s] (22/31) contextra-bench::compare_baseline_test test_missing_metric_sections_triggers_regression
        PASS [   0.009s] (23/31) contextra-bench::compare_baseline_test test_nan_inf_metric_values_trigger_regression
        PASS [   0.007s] (24/31) contextra-bench::compare_baseline_test test_simulated_current_10pp_below_baseline_triggers_regression
        PASS [   0.007s] (25/31) contextra-bench::compare_baseline_test test_simulated_current_above_baseline_emits_info_no_regression
        PASS [   0.009s] (26/31) contextra-bench::compare_baseline_test test_simulated_current_within_tolerance_passes
        PASS [   0.009s] (27/31) contextra-bench::compare_baseline_test test_zero_baseline_cases
        PASS [  48.812s] (28/31) contextra-bench::scale_100k_smoke test_scale_100k_smoke
        PASS [   0.008s] (29/31) contextra-bench::bin/contextra-bench tests::skipped_reranking_is_not_reported_as_zero_recall
        PASS [  12.835s] (30/31) contextra-bench::bin/contextra-bench tests::test_benchmark_scenarios_execution
        PASS [   0.011s] (31/31) contextra-bench::bin/contextra-bench tests::test_create_synthetic_corpus_integrity
────────────
     Summary [  61.893s] 31 tests run: 31 passed, 0 skipped

##### doc: cargo test --release -p contextra-bench --locked --no-fail-fast --doc
    Finished `release` profile [optimized] target(s) in 0.22s
   Doc-tests contextra_bench

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

```

## `stress__checkpoint` - UNGUELTIG

124 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 4 Laeufe [nextest] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar)

```
        PASS [   0.016s] ( 68/124) contextra-checkpoint::integration crash_recovery_and_tenant_isolation::test_crash_recovery_dropped_guard_with_newer_tx_skipped_by_open_and_recover
        PASS [   0.013s] ( 69/124) contextra-checkpoint::integration crash_recovery_and_tenant_isolation::test_crash_recovery_open_and_recover_rolls_back_orphaned_checkpoints
        PASS [   0.043s] ( 70/124) contextra-checkpoint::integration checkpoint_clock_determinism::test_a_stores_with_same_clock_produce_identical_timestamps
        PASS [   0.016s] ( 71/124) contextra-checkpoint::integration crash_recovery_and_tenant_isolation::test_crash_recovery_open_and_recover_clean_state_when_no_orphans
        PASS [   0.021s] ( 72/124) contextra-checkpoint::integration crash_recovery_and_tenant_isolation::test_crash_recovery_corrupted_manifest_skipped_during_recovery
        PASS [   0.014s] ( 73/124) contextra-checkpoint::integration crash_recovery_and_tenant_isolation::test_crash_recovery_step_1_pin_failure_leaves_clean_state
        PASS [   0.019s] ( 74/124) contextra-checkpoint::integration crash_recovery_and_tenant_isolation::test_crash_recovery_open_and_recover_drains_orphaned_pins
        PASS [   0.036s] ( 75/124) contextra-checkpoint::integration checkpoint_systematic_crash::systematic_crash_at_every_checkpoint_io_point
        PASS [   0.048s] ( 76/124) contextra-checkpoint::integration checkpoint_clock_determinism::test_d_default_constructors_smoke_test_with_system_clock
        PASS [   0.017s] ( 77/124) contextra-checkpoint::integration crash_recovery_and_tenant_isolation::test_crash_recovery_step_3_commit_failure_rolls_back_and_unpins
        PASS [   0.032s] ( 78/124) contextra-checkpoint::integration crash_recovery_and_tenant_isolation::test_crash_recovery_hardlink_clone_fallback_to_copy_on_fault
        PASS [   0.040s] ( 79/124) contextra-checkpoint::integration clock_determinism::test_checkpoint_store_clock_determinism
        PASS [   0.070s] ( 80/124) contextra-checkpoint store::tests::test_pin_guard_unpins_checkpoint_on_storage_write_failure
        PASS [   0.025s] ( 81/124) contextra-checkpoint::integration crash_recovery_and_tenant_isolation::test_tenant_isolation_drop_checkpoint_same_name_does_not_affect_other_tenant
        PASS [   0.026s] ( 82/124) contextra-checkpoint::integration crash_recovery_and_tenant_isolation::test_tenant_isolation_checkpoints_never_visible_across_namespaces
        PASS [   0.027s] ( 83/124) contextra-checkpoint::integration crash_recovery_and_tenant_isolation::test_crash_recovery_txid_monotonicity_and_counter_hwm
        PASS [   0.028s] ( 84/124) contextra-checkpoint::integration crash_recovery_and_tenant_isolation::test_tenant_isolation_get_checkpoint_cross_tenant_returns_none
        PASS [   0.042s] ( 85/124) contextra-checkpoint::integration crash_recovery_and_tenant_isolation::test_crash_recovery_open_and_recover_handles_mixed_orphans
        PASS [   0.035s] ( 86/124) contextra-checkpoint::integration crash_recovery_and_tenant_isolation::test_crash_recovery_step_2_put_failure_cleans_up_pinned_seq
        PASS [   0.030s] ( 87/124) contextra-checkpoint::integration crash_recovery_and_tenant_isolation::test_tenant_isolation_orphan_recovery_isolated_by_namespace
        PASS [   0.032s] ( 88/124) contextra-checkpoint::integration crash_recovery_and_tenant_isolation::test_tenant_isolation_restore_checkpoint_never_affects_other_tenant
        PASS [   0.022s] ( 89/124) contextra-checkpoint::integration guard_exit_paths::test_drop_no_syscall_on_worker
        PASS [   0.034s] ( 90/124) contextra-checkpoint::integration error_paths_and_boundaries::test_identifier_input_boundary_validation
        PASS [   0.027s] ( 91/124) contextra-checkpoint::integration error_paths_and_boundaries::test_storage_commit_failure_handling
        PASS [   0.038s] ( 92/124) contextra-checkpoint::integration error_paths_and_boundaries::test_restore_nonexistent_checkpoint_returns_not_found
        PASS [   0.031s] ( 93/124) contextra-checkpoint::integration error_paths_and_boundaries::test_storage_put_failure_handling
        PASS [   0.033s] ( 94/124) contextra-checkpoint::integration guard_exit_paths::test_checkpoint_guard_drop_latency_sub_millisecond
        PASS [   0.032s] ( 95/124) contextra-checkpoint::integration guard_exit_paths::test_concurrent_50_parallel_guard_drops_no_worker_blocking
        PASS [   0.026s] ( 96/124) contextra-checkpoint::integration guard_exit_paths::test_guard_dropped_outside_tokio_runtime_persists_orphan_and_recovers_on_startup
        PASS [   0.020s] ( 97/124) contextra-checkpoint::integration guard_exit_paths::test_guard_exit_path_e_nested_guards_lifo_resolution
        PASS [   0.033s] ( 98/124) contextra-checkpoint::integration guard_exit_paths::test_for_agent_step_e2e_cycle
        PASS [   0.025s] ( 99/124) contextra-checkpoint::integration guard_exit_paths::test_pin_guard_drop_latency_sub_millisecond
        PASS [   0.015s] (100/124) contextra-checkpoint::integration hardlink_cloner_tests::test_successful_hardlink_clone_and_inode_identity
        PASS [   0.037s] (101/124) contextra-checkpoint::integration guard_exit_paths::test_guard_exit_path_a_normal_commit_drop
        PASS [   0.039s] (102/124) contextra-checkpoint::integration guard_exit_paths::test_guard_exit_path_b_uncommitted_drop_triggers_rollback
        PASS [   0.042s] (103/124) contextra-checkpoint::integration guard_exit_paths::test_guard_exit_path_c_panic_unwind_triggers_rollback
        PASS [   0.030s] (104/124) contextra-checkpoint::integration guard_proptest::prop_manifest_checksum_integrity
        PASS [   0.038s] (105/124) contextra-checkpoint::integration guard_exit_paths::test_guard_uncommitted_drop_with_newer_committed_tx_preserves_newer_tx
        PASS [   0.031s] (106/124) contextra-checkpoint::integration hardlink_cloner_tests::test_cross_device_link_error_handling
        PASS [   0.024s] (107/124) contextra-checkpoint::integration manifest_fault_injection::test_manifest_crash_between_writes
        PASS [   0.044s] (108/124) contextra-checkpoint::integration guard_exit_paths::test_guard_exit_path_d_explicit_rollback_and_drop_idempotent
        PASS [   0.025s] (109/124) contextra-checkpoint::integration manifest_fault_injection::test_manifest_empty_components_valid
        PASS [   0.033s] (110/124) contextra-checkpoint::integration hardlink_cloner_tests::test_snapshot_registry_compaction_gc_exclusion_during_cloning
        PASS [   0.017s] (111/124) contextra-checkpoint::integration time_travel_correctness::test_concurrent_pinning_lifecycle_isolation
        PASS [   0.026s] (112/124) contextra-checkpoint::integration manifest_fault_injection::test_manifest_tampered_checksum_rejected
        PASS [   0.013s] (113/124) contextra-checkpoint::integration txid_monotonicity_and_recovery::test_txid_regression_collision_check_returns_hard_error
        PASS [   0.017s] (114/124) contextra-checkpoint::integration time_travel_correctness::test_time_travel_sequence_byte_exact_recovery
        PASS [   0.029s] (115/124) contextra-checkpoint::integration manifest_fault_injection::test_manifest_roundtrip_json_stable
        PASS [   0.046s] (116/124) contextra-checkpoint::integration id_gen_determinism_test::test_checkpoint_id_gen_determinism
        PASS [   0.027s] (117/124) contextra-checkpoint::integration time_travel_correctness::test_concurrent_raii_guard_unwind_isolation
        PASS [   0.037s] (118/124) contextra-checkpoint::integration manifest_fault_injection::test_manifest_partial_write_rejected
        PASS [   0.023s] (119/124) contextra-checkpoint::integration txid_monotonicity_and_recovery::test_crash_recovery_reconstructs_highest_txid_when_meta_missing_or_corrupt
        PASS [   0.025s] (120/124) contextra-checkpoint::integration txid_monotonicity_and_recovery::test_txid_monotonicity_across_process_restart
        PASS [   0.031s] (121/124) contextra-checkpoint::integration time_travel_correctness::test_concurrent_two_session_time_travel_isolation
        PASS [   0.087s] (122/124) contextra-checkpoint::integration guard_proptest::prop_guard_random_lifecycle_sequences
        PASS [   0.215s] (123/124) contextra-checkpoint store::tests::test_concurrent_checkpoint_index_atomicity
        PASS [   0.075s] (124/124) contextra-checkpoint::integration time_travel_correctness::test_concurrent_two_session_rollback_race_stress_100_iterations
────────────
     Summary [   0.281s] 124 tests run: 124 passed, 0 skipped

##### ign: cargo nextest run --release -p contextra-checkpoint --locked --no-fail-fast --retries 0 --color never --status-level pass --no-tests pass --lib --test integration --run-ignored all --test-threads 1
    Finished `release` profile [optimized] target(s) in 0.21s
────────────
 Nextest run ID 8c3ac32b-01ee-4a34-9c55-f479080db671 with nextest profile: default
    Starting 124 tests across 2 binaries
        PASS [   0.051s] (  1/124) contextra-checkpoint guard::tests::checkpoint_guard_CASE_commit_moves_ownership
        PASS [   0.051s] (  2/124) contextra-checkpoint guard::tests::checkpoint_guard_CASE_rollback_consumed_returns_err
        PASS [   0.051s] (  3/124) contextra-checkpoint guard::tests::checkpoint_guard_CASE_uncommitted_guard_holds_state
        PASS [   0.052s] (  4/124) contextra-checkpoint guard::tests::test_checkpoint_guard_for_agent_step
        PASS [   0.051s] (  5/124) contextra-checkpoint guard::tests::test_checkpoint_metrics_commit_duration
        PASS [   0.052s] (  6/124) contextra-checkpoint guard::tests::test_checkpoint_metrics_drop_rollback_duration
        PASS [   0.052s] (  7/124) contextra-checkpoint guard::tests::test_orphan_registry_persists_across_drop
        PASS [   0.054s] (  8/124) contextra-checkpoint guard::tests::test_rollback_blocking_in_async_context_returns_error
        PASS [   0.052s] (  9/124) contextra-checkpoint guard::tests::test_rollback_blocking_in_sync_context
        PASS [   0.053s] ( 10/124) contextra-checkpoint manifest::tests::test_checkpoint_manifest_CASE_tampered_manifest_fails_verify
        PASS [   0.051s] ( 11/124) contextra-checkpoint manifest::tests::test_checkpoint_manifest_CASE_whitespace_component_rejected
        PASS [   0.050s] ( 12/124) contextra-checkpoint manifest::tests::test_manifest_creation_invalid_meta_name
        PASS [   0.052s] ( 13/124) contextra-checkpoint manifest::tests::test_manifest_validation_blank_component
        PASS [   0.112s] ( 14/124) contextra-checkpoint manifest::tests::test_prop_manifest_roundtrip
        PASS [   0.051s] ( 15/124) contextra-checkpoint meta::tests::checkpoint_meta_CASE_serialization_roundtrip
        PASS [   0.050s] ( 16/124) contextra-checkpoint meta::tests::into_workflow_state_CASE_valid_conversion
        PASS [   0.050s] ( 17/124) contextra-checkpoint meta::tests::state_checkpoint_CASE_serialization_roundtrip
        PASS [   0.051s] ( 18/124) contextra-checkpoint meta::tests::state_checkpoint_deserializes_legacy_json_without_namespace
        PASS [   0.051s] ( 19/124) contextra-checkpoint meta::tests::test_validate_identifier_boundary_oversized_257
        PASS [   0.052s] ( 20/124) contextra-checkpoint meta::tests::test_validate_identifier_empty_or_whitespace
        PASS [   0.057s] ( 21/124) contextra-checkpoint orphan::tests::prop_monotonic_timestamp_ms_increases_or_equals
        PASS [   0.051s] ( 22/124) contextra-checkpoint orphan::tests::test_deprecated_global_orphan_path_warns
        PASS [   0.051s] ( 23/124) contextra-checkpoint orphan::tests::test_instance_orphan_registry_clear_nonexistent
        PASS [   0.051s] ( 24/124) contextra-checkpoint orphan::tests::test_instance_orphan_registry_drain_pins_and_checkpoints
        PASS [   0.052s] ( 25/124) contextra-checkpoint orphan::tests::test_instance_orphan_registry_empty_path_persistence_noop
        PASS [   0.058s] ( 26/124) contextra-checkpoint orphan::tests::test_instance_orphan_registry_with_vfs
        PASS [   0.053s] ( 27/124) contextra-checkpoint orphan::tests::test_two_instance_registries_independent
        PASS [   0.052s] ( 28/124) contextra-checkpoint orphan::tests::timestamp_ms_is_monotonic
        PASS [   0.053s] ( 29/124) contextra-checkpoint store::tests::test_allocate_tx_CASE_parity_with_deprecated_next_tx
        PASS [   0.063s] ( 30/124) contextra-checkpoint store::tests::test_auto_rollback_tracking_and_await
        PASS [   0.053s] ( 31/124) contextra-checkpoint store::tests::test_checkpoint_creation_rollback_on_failure
        PASS [   0.104s] ( 32/124) contextra-checkpoint store::tests::test_checkpoint_guard_commit_prevents_rollback
        PASS [   0.053s] ( 33/124) contextra-checkpoint store::tests::test_checkpoint_guard_dropped_outside_tokio_runtime
        PASS [   0.061s] ( 34/124) contextra-checkpoint store::tests::test_checkpoint_guard_rollback_on_drop
        PASS [   0.053s] ( 35/124) contextra-checkpoint store::tests::test_checkpoint_not_found_returns_err
        PASS [   0.053s] ( 36/124) contextra-checkpoint store::tests::test_concurrent_checkpoint_creation_is_safe
        PASS [   0.256s] ( 37/124) contextra-checkpoint store::tests::test_concurrent_checkpoint_index_atomicity
        PASS [   0.053s] ( 38/124) contextra-checkpoint store::tests::test_create_and_load
        PASS [   0.054s] ( 39/124) contextra-checkpoint store::tests::test_create_checkpoint_CASE_exact_max_len_256
        PASS [   0.056s] ( 40/124) contextra-checkpoint store::tests::test_create_checkpoint_CASE_unicode_and_multibyte_name
        PASS [   0.055s] ( 41/124) contextra-checkpoint store::tests::test_drop_checkpoint_CASE_nonexistent_returns_ok
        PASS [   0.055s] ( 42/124) contextra-checkpoint store::tests::test_drop_checkpoint_uses_unique_tx_and_unpins
        PASS [   0.053s] ( 43/124) contextra-checkpoint store::tests::test_get_orphaned_checkpoints_for_namespace
        PASS [   0.053s] ( 44/124) contextra-checkpoint store::tests::test_input_validation_empty_and_oversized_names
        PASS [   0.053s] ( 45/124) contextra-checkpoint store::tests::test_list_checkpoints_CASE_corrupted_storage_data_propagates_err
        PASS [   0.054s] ( 46/124) contextra-checkpoint store::tests::test_list_checkpoints_cache_matches_storage
        PASS [   0.052s] ( 47/124) contextra-checkpoint store::tests::test_list_checkpoints_empty_initially
        PASS [   0.053s] ( 48/124) contextra-checkpoint store::tests::test_list_named_checkpoints_after_reopen
        PASS [   0.053s] ( 49/124) contextra-checkpoint store::tests::test_multi_instance_orphan_isolation
        PASS [   0.053s] ( 50/124) contextra-checkpoint store::tests::test_name_uniqueness
        PASS [   0.053s] ( 51/124) contextra-checkpoint store::tests::test_next_tx_overflow_returns_err
        PASS [   0.053s] ( 52/124) contextra-checkpoint store::tests::test_orphan_recovery_on_startup
        PASS [   0.058s] ( 53/124) contextra-checkpoint store::tests::test_panic_unwind_triggers_orphan_registration_and_recovery
        PASS [   0.052s] ( 54/124) contextra-checkpoint store::tests::test_pin_before_unpin_invariant_on_failure
        PASS [   0.105s] ( 55/124) contextra-checkpoint store::tests::test_pin_guard_unpins_checkpoint_on_storage_write_failure
        PASS [   0.057s] ( 56/124) contextra-checkpoint store::tests::test_restore_checkpoint_CASE_not_found_returns_err
        PASS [   0.053s] ( 57/124) contextra-checkpoint store::tests::test_restore_fails_closed_when_read_gate_blocks_checkpoint_key
        PASS [   0.054s] ( 58/124) contextra-checkpoint store::tests::test_store_skipped_rollback_count_and_checkpoint_counter
        PASS [   0.055s] ( 59/124) contextra-checkpoint store::tests::test_store_traits_roundtrip_coverage
        PASS [   0.055s] ( 60/124) contextra-checkpoint::integration cache_concurrency_pinning::test_cache_hit_and_miss_reloading
        PASS [   0.071s] ( 61/124) contextra-checkpoint::integration cache_concurrency_pinning::test_concurrent_stress_read_write
        PASS [   0.053s] ( 62/124) contextra-checkpoint::integration cache_concurrency_pinning::test_pinning_and_gc_exclusion_lifecycle
        PASS [   0.053s] ( 63/124) contextra-checkpoint::integration checkpoint_clock_determinism::test_a_stores_with_same_clock_produce_identical_timestamps
        PASS [   0.052s] ( 64/124) contextra-checkpoint::integration checkpoint_clock_determinism::test_b_clock_backward_jump_preserves_monotonicity
        PASS [   0.052s] ( 65/124) contextra-checkpoint::integration checkpoint_clock_determinism::test_c_unfinalized_guard_drop_records_orphan_with_test_clock
        PASS [   0.053s] ( 66/124) contextra-checkpoint::integration checkpoint_clock_determinism::test_d_default_constructors_smoke_test_with_system_clock
        PASS [   0.052s] ( 67/124) contextra-checkpoint::integration checkpoint_clock_determinism::test_e_pin_guard_with_clock_determinism
        PASS [   0.016s] ( 68/124) contextra-checkpoint::integration checkpoint_systematic_crash::crash_during_checkpoint_deletion_leaves_clean_state
        PASS [   0.008s] ( 69/124) contextra-checkpoint::integration checkpoint_systematic_crash::systematic_crash_at_every_checkpoint_io_point
        PASS [   0.007s] ( 70/124) contextra-checkpoint::integration clock_determinism::test_agent_step_with_clock_determinism
        PASS [   0.008s] ( 71/124) contextra-checkpoint::integration clock_determinism::test_checkpoint_store_clock_determinism
        PASS [   0.010s] ( 72/124) contextra-checkpoint::integration concurrency::test_concurrent_checkpoint_creation_same_name
        PASS [   0.009s] ( 73/124) contextra-checkpoint::integration concurrency::test_concurrent_drop_checkpoints
        PASS [   0.009s] ( 74/124) contextra-checkpoint::integration crash_recovery_and_tenant_isolation::test_crash_recovery_corrupted_manifest_skipped_during_recovery
        PASS [   0.008s] ( 75/124) contextra-checkpoint::integration crash_recovery_and_tenant_isolation::test_crash_recovery_dropped_guard_with_newer_tx_skipped_by_open_and_recover
        PASS [   0.011s] ( 76/124) contextra-checkpoint::integration crash_recovery_and_tenant_isolation::test_crash_recovery_hardlink_clone_fallback_to_copy_on_fault
        PASS [   0.010s] ( 77/124) contextra-checkpoint::integration crash_recovery_and_tenant_isolation::test_crash_recovery_open_and_recover_clean_state_when_no_orphans
        PASS [   0.017s] ( 78/124) contextra-checkpoint::integration crash_recovery_and_tenant_isolation::test_crash_recovery_open_and_recover_drains_orphaned_pins
        PASS [   0.009s] ( 79/124) contextra-checkpoint::integration crash_recovery_and_tenant_isolation::test_crash_recovery_open_and_recover_handles_mixed_orphans
        PASS [   0.008s] ( 80/124) contextra-checkpoint::integration crash_recovery_and_tenant_isolation::test_crash_recovery_open_and_recover_rolls_back_orphaned_checkpoints
        PASS [   0.009s] ( 81/124) contextra-checkpoint::integration crash_recovery_and_tenant_isolation::test_crash_recovery_step_1_pin_failure_leaves_clean_state
        PASS [   0.009s] ( 82/124) contextra-checkpoint::integration crash_recovery_and_tenant_isolation::test_crash_recovery_step_2_put_failure_cleans_up_pinned_seq
        PASS [   0.008s] ( 83/124) contextra-checkpoint::integration crash_recovery_and_tenant_isolation::test_crash_recovery_step_3_commit_failure_rolls_back_and_unpins
        PASS [   0.010s] ( 84/124) contextra-checkpoint::integration crash_recovery_and_tenant_isolation::test_crash_recovery_txid_monotonicity_and_counter_hwm
        PASS [   0.008s] ( 85/124) contextra-checkpoint::integration crash_recovery_and_tenant_isolation::test_tenant_isolation_checkpoints_never_visible_across_namespaces
        PASS [   0.009s] ( 86/124) contextra-checkpoint::integration crash_recovery_and_tenant_isolation::test_tenant_isolation_drop_checkpoint_same_name_does_not_affect_other_tenant
        PASS [   0.010s] ( 87/124) contextra-checkpoint::integration crash_recovery_and_tenant_isolation::test_tenant_isolation_get_checkpoint_cross_tenant_returns_none
        PASS [   0.011s] ( 88/124) contextra-checkpoint::integration crash_recovery_and_tenant_isolation::test_tenant_isolation_orphan_recovery_isolated_by_namespace
        PASS [   0.008s] ( 89/124) contextra-checkpoint::integration crash_recovery_and_tenant_isolation::test_tenant_isolation_restore_checkpoint_never_affects_other_tenant
        PASS [   0.009s] ( 90/124) contextra-checkpoint::integration error_paths_and_boundaries::test_identifier_input_boundary_validation
        PASS [   0.010s] ( 91/124) contextra-checkpoint::integration error_paths_and_boundaries::test_restore_nonexistent_checkpoint_returns_not_found
        PASS [   0.009s] ( 92/124) contextra-checkpoint::integration error_paths_and_boundaries::test_storage_commit_failure_handling
        PASS [   0.009s] ( 93/124) contextra-checkpoint::integration error_paths_and_boundaries::test_storage_put_failure_handling
        PASS [   0.008s] ( 94/124) contextra-checkpoint::integration guard_exit_paths::test_checkpoint_guard_drop_latency_sub_millisecond
        PASS [   0.010s] ( 95/124) contextra-checkpoint::integration guard_exit_paths::test_concurrent_50_parallel_guard_drops_no_worker_blocking
        PASS [   0.008s] ( 96/124) contextra-checkpoint::integration guard_exit_paths::test_drop_no_syscall_on_worker
        PASS [   0.010s] ( 97/124) contextra-checkpoint::integration guard_exit_paths::test_for_agent_step_e2e_cycle
        PASS [   0.010s] ( 98/124) contextra-checkpoint::integration guard_exit_paths::test_guard_dropped_outside_tokio_runtime_persists_orphan_and_recovers_on_startup
        PASS [   0.009s] ( 99/124) contextra-checkpoint::integration guard_exit_paths::test_guard_exit_path_a_normal_commit_drop
        PASS [   0.010s] (100/124) contextra-checkpoint::integration guard_exit_paths::test_guard_exit_path_b_uncommitted_drop_triggers_rollback
        PASS [   0.010s] (101/124) contextra-checkpoint::integration guard_exit_paths::test_guard_exit_path_c_panic_unwind_triggers_rollback
        PASS [   0.009s] (102/124) contextra-checkpoint::integration guard_exit_paths::test_guard_exit_path_d_explicit_rollback_and_drop_idempotent
        PASS [   0.009s] (103/124) contextra-checkpoint::integration guard_exit_paths::test_guard_exit_path_e_nested_guards_lifo_resolution
        PASS [   0.009s] (104/124) contextra-checkpoint::integration guard_exit_paths::test_guard_uncommitted_drop_with_newer_committed_tx_preserves_newer_tx
        PASS [   0.009s] (105/124) contextra-checkpoint::integration guard_exit_paths::test_pin_guard_drop_latency_sub_millisecond
        PASS [   0.028s] (106/124) contextra-checkpoint::integration guard_proptest::prop_guard_random_lifecycle_sequences
        PASS [   0.009s] (107/124) contextra-checkpoint::integration guard_proptest::prop_manifest_checksum_integrity
        PASS [   0.008s] (108/124) contextra-checkpoint::integration hardlink_cloner_tests::test_cross_device_link_error_handling
        PASS [   0.009s] (109/124) contextra-checkpoint::integration hardlink_cloner_tests::test_snapshot_registry_compaction_gc_exclusion_during_cloning
        PASS [   0.009s] (110/124) contextra-checkpoint::integration hardlink_cloner_tests::test_successful_hardlink_clone_and_inode_identity
        PASS [   0.010s] (111/124) contextra-checkpoint::integration id_gen_determinism_test::test_checkpoint_id_gen_determinism
        PASS [   0.007s] (112/124) contextra-checkpoint::integration manifest_fault_injection::test_manifest_crash_between_writes
        PASS [   0.008s] (113/124) contextra-checkpoint::integration manifest_fault_injection::test_manifest_empty_components_valid
        PASS [   0.010s] (114/124) contextra-checkpoint::integration manifest_fault_injection::test_manifest_partial_write_rejected
        PASS [   0.009s] (115/124) contextra-checkpoint::integration manifest_fault_injection::test_manifest_roundtrip_json_stable
        PASS [   0.010s] (116/124) contextra-checkpoint::integration manifest_fault_injection::test_manifest_tampered_checksum_rejected
        PASS [   0.009s] (117/124) contextra-checkpoint::integration time_travel_correctness::test_concurrent_pinning_lifecycle_isolation
        PASS [   0.008s] (118/124) contextra-checkpoint::integration time_travel_correctness::test_concurrent_raii_guard_unwind_isolation
        PASS [   0.041s] (119/124) contextra-checkpoint::integration time_travel_correctness::test_concurrent_two_session_rollback_race_stress_100_iterations
        PASS [   0.009s] (120/124) contextra-checkpoint::integration time_travel_correctness::test_concurrent_two_session_time_travel_isolation
        PASS [   0.010s] (121/124) contextra-checkpoint::integration time_travel_correctness::test_time_travel_sequence_byte_exact_recovery
        PASS [   0.008s] (122/124) contextra-checkpoint::integration txid_monotonicity_and_recovery::test_crash_recovery_reconstructs_highest_txid_when_meta_missing_or_corrupt
        PASS [   0.009s] (123/124) contextra-checkpoint::integration txid_monotonicity_and_recovery::test_txid_monotonicity_across_process_restart
        PASS [   0.008s] (124/124) contextra-checkpoint::integration txid_monotonicity_and_recovery::test_txid_regression_collision_check_returns_hard_error
────────────
     Summary [   4.570s] 124 tests run: 124 passed, 0 skipped

##### doc: cargo test --release -p contextra-checkpoint --locked --no-fail-fast --doc
    Finished `release` profile [optimized] target(s) in 0.20s
   Doc-tests contextra_checkpoint

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

```

## `stress__cli` - UNGUELTIG

2 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 4 Laeufe [nextest] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar)

```

$ cargo test --release -p contextra-cli --locked --no-fail-fast --no-run --lib --bin contextra
   Compiling syn v3.0.4
   Compiling smallvec v1.15.2
   Compiling futures-channel v0.3.34
   Compiling futures-macro v0.3.34
   Compiling futures-util v0.3.34
   Compiling serde_derive v1.0.229
   Compiling serde v1.0.229
   Compiling synstructure v0.14.0
   Compiling thiserror-impl v2.0.20
   Compiling thiserror v2.0.20
   Compiling zerofrom-derive v0.1.8
   Compiling zerofrom v0.1.8
   Compiling yoke-derive v0.8.4
   Compiling tokio-macros v2.7.2
   Compiling stable_deref_trait v1.2.1
   Compiling yoke v0.8.4
   Compiling tokio v1.54.1
   Compiling ahash v0.8.12
   Compiling bincode v1.3.3
   Compiling contextra-types v0.1.0 (<REPO>/crates/contextra-types)
   Compiling zerovec-derive v0.11.7
   Compiling zerovec v0.11.9
   Compiling contextra-ports v0.1.0 (<REPO>/crates/contextra-ports)
   Compiling parking_lot_core v0.9.12
   Compiling displaydoc v0.2.7
   Compiling parking_lot v0.12.5
   Compiling tinystr v0.8.5
   Compiling litemap v0.8.3
   Compiling utf_types v1.0.0
   Compiling writeable v0.6.4
   Compiling icu_locale_core v2.4.0
   Compiling utf8_iter v1.1.0
   Compiling zerotrie v0.2.5
   Compiling potential_utf v0.1.6
   Compiling ring v0.17.14
   Compiling icu_properties_data v2.4.0
   Compiling icu_normalizer_data v2.4.0
   Compiling icu_collections v2.4.0
   Compiling icu_provider v2.4.0
   Compiling http v1.6.0
   Compiling percent-encoding v2.3.2
   Compiling http-body v1.1.0
   Compiling tokio-util v0.7.19
   Compiling rustls-pki-types v1.16.0
   Compiling futures-executor v0.3.34
   Compiling httparse v1.10.1
   Compiling untrusted v0.9.0
   Compiling contextra-sys v0.1.0 (<REPO>/crates/contextra-sys)
   Compiling futures v0.3.34
   Compiling icu_normalizer v2.4.0
   Compiling icu_properties v2.4.0
   Compiling contextra-sync v0.1.0 (<REPO>/crates/contextra-sync)
   Compiling tower-service v0.3.3
   Compiling try-lock v0.2.5
   Compiling rustls v0.23.48
   Compiling want v0.3.2
   Compiling contextra-mvcc v0.1.0 (<REPO>/crates/contextra-mvcc)
   Compiling idna_adapter v1.2.2
   Compiling contextra-crypto v0.1.0 (<REPO>/crates/contextra-crypto)
   Compiling rustls-webpki v0.103.17
   Compiling contextra-simd v0.1.0 (<REPO>/crates/contextra-simd)
   Compiling form_urlencoded v1.2.3
   Compiling atomic-waker v1.1.2
   Compiling contextra-store v0.1.0 (<REPO>/crates/contextra-store)
   Compiling contextra-text v0.1.0 (<REPO>/crates/contextra-text)
   Compiling hyper v1.13.0
   Compiling contextra-vector v0.1.0 (<REPO>/crates/contextra-vector)
   Compiling idna v1.1.0
   Compiling contextra-graph v0.1.0 (<REPO>/crates/contextra-graph)
   Compiling contextra-checkpoint v0.1.0 (<REPO>/crates/contextra-checkpoint)
   Compiling contextra-rank v0.1.0 (<REPO>/crates/contextra-rank)
   Compiling sync_wrapper v1.0.2
   Compiling base64 v0.23.1
   Compiling ipnet v2.12.3
   Compiling tower-layer v0.3.3
   Compiling tower v0.5.3
   Compiling hyper-util v0.1.21
   Compiling contextra-engine v0.1.0 (<REPO>/crates/contextra-engine)
   Compiling url v2.5.9
   Compiling tokio-rustls v0.26.6
   Compiling webpki-roots v1.0.12
   Compiling bitflags v2.13.1
   Compiling tinyvec_macros v0.1.1
   Compiling ryu v1.0.23
   Compiling serde_urlencoded v0.7.1
   Compiling tinyvec v1.12.0
   Compiling tower-http v0.6.11
   Compiling hyper-rustls v0.27.10
   Compiling contextra-db v0.1.0 (<REPO>/crates/contextra-db)
   Compiling http-body-util v0.1.5
   Compiling tracing-subscriber v0.3.23
   Compiling reqwest v0.12.28
   Compiling contextra v0.1.0 (<REPO>/crates/contextra)
   Compiling unicode-normalization v0.1.25
   Compiling contextra-mcp v0.1.0 (<REPO>/crates/contextra-mcp)
   Compiling contextra-infer-http v0.1.0 (<REPO>/crates/contextra-infer-http)
   Compiling contextra-cli v0.1.0 (<REPO>/crates/contextra-cli)
    Finished `release` profile [optimized] target(s) in 4m 00s
  Executable unittests src/lib.rs (target/release/deps/contextra_cli-d1719b252e14ce84)
  Executable unittests src/main.rs (target/release/deps/contextra-58ae1e376f44b91c)

##### par#1: cargo nextest run --release -p contextra-cli --locked --no-fail-fast --retries 0 --color never --status-level pass --no-tests pass --lib --bin contextra
    Finished `release` profile [optimized] target(s) in 0.24s
────────────
 Nextest run ID 33f3d669-7efe-45cb-a979-8f384318771c with nextest profile: default
    Starting 2 tests across 2 binaries
        PASS [   0.007s] (1/2) contextra-cli mcp::tests::argument_beats_env_and_unknown_is_rejected
        PASS [   0.008s] (2/2) contextra-cli tests::parses_gui_subcommand
────────────
     Summary [   0.008s] 2 tests run: 2 passed, 0 skipped

##### t1#2: cargo nextest run --release -p contextra-cli --locked --no-fail-fast --retries 0 --color never --status-level pass --no-tests pass --lib --bin contextra --test-threads 1
    Finished `release` profile [optimized] target(s) in 0.25s
────────────
 Nextest run ID 23305e28-3c70-486e-a164-2091e8eacc4d with nextest profile: default
    Starting 2 tests across 2 binaries
        PASS [   0.007s] (1/2) contextra-cli mcp::tests::argument_beats_env_and_unknown_is_rejected
        PASS [   0.009s] (2/2) contextra-cli tests::parses_gui_subcommand
────────────
     Summary [   0.017s] 2 tests run: 2 passed, 0 skipped

##### t2n#3: cargo nextest run --release -p contextra-cli --locked --no-fail-fast --retries 0 --color never --status-level pass --no-tests pass --lib --bin contextra --test-threads 16
    Finished `release` profile [optimized] target(s) in 0.25s
────────────
 Nextest run ID ee2f0f41-e1f9-4734-b499-a1cee41f87df with nextest profile: default
    Starting 2 tests across 2 binaries
        PASS [   0.009s] (1/2) contextra-cli tests::parses_gui_subcommand
        PASS [   0.009s] (2/2) contextra-cli mcp::tests::argument_beats_env_and_unknown_is_rejected
────────────
     Summary [   0.009s] 2 tests run: 2 passed, 0 skipped

##### ign: cargo nextest run --release -p contextra-cli --locked --no-fail-fast --retries 0 --color never --status-level pass --no-tests pass --lib --bin contextra --run-ignored all --test-threads 1
    Finished `release` profile [optimized] target(s) in 0.29s
────────────
 Nextest run ID af4b8cc8-a232-491c-9dbf-5a6f3ee8b9db with nextest profile: default
    Starting 2 tests across 2 binaries
        PASS [   0.009s] (1/2) contextra-cli mcp::tests::argument_beats_env_and_unknown_is_rejected
        PASS [   0.009s] (2/2) contextra-cli tests::parses_gui_subcommand
────────────
     Summary [   0.018s] 2 tests run: 2 passed, 0 skipped

##### doc: cargo test --release -p contextra-cli --locked --no-fail-fast --doc
    Finished `release` profile [optimized] target(s) in 0.28s
   Doc-tests contextra_cli

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

```

## `stress__contextra` - UNGUELTIG

40 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 4 Laeufe [nextest] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar)

```
────────────
 Nextest run ID 156d34f1-f8c0-4169-bef2-a5e1a998b86f with nextest profile: default
    Starting 40 tests across 2 binaries
        PASS [   0.011s] ( 1/40) contextra builder::tests::test_builder_defaults
        PASS [   0.012s] ( 2/40) contextra builder::tests::test_builder_custom_configuration
        PASS [   0.012s] ( 3/40) contextra agent_memory::tests::test_fallback_id_prefix_and_monotonicity
        PASS [   0.012s] ( 4/40) contextra builder::tests::test_empty_passphrase_rejected
        PASS [   0.013s] ( 5/40) contextra builder::tests::test_encryption_passphrase_redaction
        PASS [   0.014s] ( 6/40) contextra agent_memory::tests::test_fallback_id_reproducibility_from_initial_state
        PASS [   0.109s] ( 7/40) contextra builder::tests::test_explicit_unencrypted_mode
        PASS [   0.109s] ( 8/40) contextra builder::tests::test_builder_build_roundtrip
        PASS [   0.148s] ( 9/40) contextra::integration agent_memory_hyperedges::test_relate_n_ary_insufficient_participants
        PASS [   0.190s] (10/40) contextra::integration agent_memory_hyperedges::test_relate_n_ary_empty_predicate_or_role
        PASS [   0.200s] (11/40) contextra::integration agent_memory_hyperedges::test_relate_n_ary_nonexistent_memory_id
        PASS [   0.290s] (12/40) contextra::integration agent_memory_hyperedges::test_relate_n_ary_forget_participant_does_not_panic
        PASS [   0.009s] (13/40) contextra::integration encryption_builder_test::test_empty_passphrase_rejection
        PASS [   0.319s] (14/40) contextra tests::test_facade_open_and_builder_entrypoints
        PASS [   0.010s] (15/40) contextra::integration encryption_builder_test::test_encryption_mode_redaction_and_facade
        PASS [   0.395s] (16/40) contextra::integration agent_memory_facade::test_agent_memory_facade_lifecycle
        PASS [   0.257s] (17/40) contextra::integration agent_memory_idgen_test::test_agent_memory_fallback_id_generation
        PASS [   0.009s] (18/40) contextra::integration llm_query_rewriter::test_a_plain_line_list_parsing
        PASS [   0.116s] (19/40) contextra::integration encryption_builder_test::test_encrypted_storage_roundtrip
        PASS [   0.009s] (20/40) contextra::integration llm_query_rewriter::test_b_json_list_in_code_fence
        PASS [   0.008s] (21/40) contextra::integration llm_query_rewriter::test_c_more_lines_than_max_subqueries
        PASS [   0.010s] (22/40) contextra::integration llm_query_rewriter::test_e_garbage_and_empty_response_yields_ok_empty_vec
        PASS [   0.011s] (23/40) contextra::integration llm_query_rewriter::test_d_duplicates_and_original_query_removed
        PASS [   0.010s] (24/40) contextra::integration llm_query_rewriter::test_f_generator_error_propagates_as_err
        PASS [   0.010s] (25/40) contextra::integration llm_query_rewriter::test_g_unicode_multi_byte_snippet_not_split_mid_char
        PASS [   0.120s] (26/40) contextra::integration encryption_builder_test::test_explicit_unencrypted_mode_building
        PASS [   0.353s] (27/40) contextra::integration agent_memory_hyperedges::test_relate_n_ary_success_and_unique_ids
        PASS [   0.011s] (28/40) contextra::integration llm_query_rewriter::test_h_snippet_with_embedded_instruction_isolated_in_untrusted_context
        PASS [   0.010s] (29/40) contextra::integration type_identity_test::test_facade_type_identities
        PASS [   0.119s] (30/40) contextra::integration encryption_builder_test::test_implicit_unencrypted_mode_warning
        PASS [   0.110s] (31/40) contextra::integration wiring_matrix::config_durability_reaches_lsm_config
        PASS [   0.526s] (32/40) contextra::integration agent_memory_idgen_test::test_agent_memory_deterministic_id_generation
        PASS [   0.434s] (33/40) contextra::integration deletion_e2e::test_delete_is_retire_not_purge
        PASS [   0.223s] (34/40) contextra::integration tenant_isolation_facade::startup_ssi_tracking_check
        PASS [   0.300s] (35/40) contextra::integration wiring_matrix::confirmed_commit_survives_drop_reopen
        PASS [   0.260s] (36/40) contextra::integration wiring_matrix::flush_preserves_pinned_snapshot
        PASS [   0.654s] (37/40) contextra::integration deletion_e2e::test_tdel_1_canary_bytes_erased_after_erase_purged
        PASS [   0.469s] (38/40) contextra::integration tenant_isolation_facade::tenant_a_cannot_read_tenant_b
        PASS [   1.105s] (39/40) contextra::integration vertical_path_ssi_under_write_load::vertical_path_test_3_ssi_under_write_load_b16
        PASS [   2.123s] (40/40) contextra::integration wiring_matrix::second_open_same_directory_rejected
────────────
     Summary [   2.759s] 40 tests run: 40 passed, 0 skipped

##### t1#2: cargo nextest run --release -p contextra --locked --no-fail-fast --retries 0 --color never --status-level pass --no-tests pass --lib --test integration --test-threads 1
    Finished `release` profile [optimized] target(s) in 0.22s
────────────
 Nextest run ID fcefe30c-70bf-427d-9e44-f894205428b1 with nextest profile: default
    Starting 40 tests across 2 binaries
        PASS [   0.008s] ( 1/40) contextra agent_memory::tests::test_fallback_id_prefix_and_monotonicity
        PASS [   0.008s] ( 2/40) contextra agent_memory::tests::test_fallback_id_reproducibility_from_initial_state
        PASS [   0.064s] ( 3/40) contextra builder::tests::test_builder_build_roundtrip
        PASS [   0.008s] ( 4/40) contextra builder::tests::test_builder_custom_configuration
        PASS [   0.009s] ( 5/40) contextra builder::tests::test_builder_defaults
        PASS [   0.008s] ( 6/40) contextra builder::tests::test_empty_passphrase_rejected
        PASS [   0.008s] ( 7/40) contextra builder::tests::test_encryption_passphrase_redaction
        PASS [   0.054s] ( 8/40) contextra builder::tests::test_explicit_unencrypted_mode
        PASS [   0.142s] ( 9/40) contextra tests::test_facade_open_and_builder_entrypoints
        PASS [   0.188s] (10/40) contextra::integration agent_memory_facade::test_agent_memory_facade_lifecycle
        PASS [   0.107s] (11/40) contextra::integration agent_memory_hyperedges::test_relate_n_ary_empty_predicate_or_role
        PASS [   0.146s] (12/40) contextra::integration agent_memory_hyperedges::test_relate_n_ary_forget_participant_does_not_panic
        PASS [   0.076s] (13/40) contextra::integration agent_memory_hyperedges::test_relate_n_ary_insufficient_participants
        PASS [   0.153s] (14/40) contextra::integration agent_memory_hyperedges::test_relate_n_ary_nonexistent_memory_id
        PASS [   0.307s] (15/40) contextra::integration agent_memory_hyperedges::test_relate_n_ary_success_and_unique_ids
        PASS [   0.461s] (16/40) contextra::integration agent_memory_idgen_test::test_agent_memory_deterministic_id_generation
        PASS [   0.217s] (17/40) contextra::integration agent_memory_idgen_test::test_agent_memory_fallback_id_generation
        PASS [   0.315s] (18/40) contextra::integration deletion_e2e::test_delete_is_retire_not_purge
        PASS [   0.484s] (19/40) contextra::integration deletion_e2e::test_tdel_1_canary_bytes_erased_after_erase_purged
        PASS [   0.008s] (20/40) contextra::integration encryption_builder_test::test_empty_passphrase_rejection
        PASS [   0.071s] (21/40) contextra::integration encryption_builder_test::test_encrypted_storage_roundtrip
        PASS [   0.008s] (22/40) contextra::integration encryption_builder_test::test_encryption_mode_redaction_and_facade
        PASS [   0.065s] (23/40) contextra::integration encryption_builder_test::test_explicit_unencrypted_mode_building
        PASS [   0.064s] (24/40) contextra::integration encryption_builder_test::test_implicit_unencrypted_mode_warning
        PASS [   0.008s] (25/40) contextra::integration llm_query_rewriter::test_a_plain_line_list_parsing
        PASS [   0.009s] (26/40) contextra::integration llm_query_rewriter::test_b_json_list_in_code_fence
        PASS [   0.008s] (27/40) contextra::integration llm_query_rewriter::test_c_more_lines_than_max_subqueries
        PASS [   0.008s] (28/40) contextra::integration llm_query_rewriter::test_d_duplicates_and_original_query_removed
        PASS [   0.011s] (29/40) contextra::integration llm_query_rewriter::test_e_garbage_and_empty_response_yields_ok_empty_vec
        PASS [   0.008s] (30/40) contextra::integration llm_query_rewriter::test_f_generator_error_propagates_as_err
        PASS [   0.008s] (31/40) contextra::integration llm_query_rewriter::test_g_unicode_multi_byte_snippet_not_split_mid_char
        PASS [   0.011s] (32/40) contextra::integration llm_query_rewriter::test_h_snippet_with_embedded_instruction_isolated_in_untrusted_context
        PASS [   0.141s] (33/40) contextra::integration tenant_isolation_facade::startup_ssi_tracking_check
        PASS [   0.411s] (34/40) contextra::integration tenant_isolation_facade::tenant_a_cannot_read_tenant_b
        PASS [   0.008s] (35/40) contextra::integration type_identity_test::test_facade_type_identities
        PASS [   1.016s] (36/40) contextra::integration vertical_path_ssi_under_write_load::vertical_path_test_3_ssi_under_write_load_b16
        PASS [   0.077s] (37/40) contextra::integration wiring_matrix::config_durability_reaches_lsm_config
        PASS [   0.274s] (38/40) contextra::integration wiring_matrix::confirmed_commit_survives_drop_reopen
        PASS [   0.235s] (39/40) contextra::integration wiring_matrix::flush_preserves_pinned_snapshot
        PASS [   2.121s] (40/40) contextra::integration wiring_matrix::second_open_same_directory_rejected
────────────
     Summary [   7.341s] 40 tests run: 40 passed, 0 skipped

##### t2n#3: cargo nextest run --release -p contextra --locked --no-fail-fast --retries 0 --color never --status-level pass --no-tests pass --lib --test integration --test-threads 16
    Finished `release` profile [optimized] target(s) in 0.20s
────────────
 Nextest run ID dcd89146-c11e-46f5-9859-8e881d0a6f3b with nextest profile: default
    Starting 40 tests across 2 binaries
        PASS [   0.014s] ( 1/40) contextra agent_memory::tests::test_fallback_id_reproducibility_from_initial_state
        PASS [   0.018s] ( 2/40) contextra builder::tests::test_empty_passphrase_rejected
        PASS [   0.020s] ( 3/40) contextra agent_memory::tests::test_fallback_id_prefix_and_monotonicity
        PASS [   0.024s] ( 4/40) contextra builder::tests::test_builder_custom_configuration
        PASS [   0.024s] ( 5/40) contextra builder::tests::test_encryption_passphrase_redaction
        PASS [   0.025s] ( 6/40) contextra builder::tests::test_builder_defaults
        PASS [   0.011s] ( 7/40) contextra::integration encryption_builder_test::test_empty_passphrase_rejection
        PASS [   0.011s] ( 8/40) contextra::integration encryption_builder_test::test_encryption_mode_redaction_and_facade
        PASS [   0.314s] ( 9/40) contextra builder::tests::test_builder_build_roundtrip
        PASS [   0.314s] (10/40) contextra builder::tests::test_explicit_unencrypted_mode
        PASS [   0.295s] (11/40) contextra::integration encryption_builder_test::test_encrypted_storage_roundtrip
        PASS [   0.011s] (12/40) contextra::integration llm_query_rewriter::test_a_plain_line_list_parsing
        PASS [   0.011s] (13/40) contextra::integration llm_query_rewriter::test_b_json_list_in_code_fence
        PASS [   0.291s] (14/40) contextra::integration encryption_builder_test::test_implicit_unencrypted_mode_warning
        PASS [   0.291s] (15/40) contextra::integration encryption_builder_test::test_explicit_unencrypted_mode_building
        PASS [   0.010s] (16/40) contextra::integration llm_query_rewriter::test_c_more_lines_than_max_subqueries
        PASS [   0.011s] (17/40) contextra::integration llm_query_rewriter::test_d_duplicates_and_original_query_removed
        PASS [   0.009s] (18/40) contextra::integration llm_query_rewriter::test_g_unicode_multi_byte_snippet_not_split_mid_char
        PASS [   0.010s] (19/40) contextra::integration llm_query_rewriter::test_f_generator_error_propagates_as_err
        PASS [   0.011s] (20/40) contextra::integration llm_query_rewriter::test_e_garbage_and_empty_response_yields_ok_empty_vec
        PASS [   0.010s] (21/40) contextra::integration llm_query_rewriter::test_h_snippet_with_embedded_instruction_isolated_in_untrusted_context
        PASS [   0.010s] (22/40) contextra::integration type_identity_test::test_facade_type_identities
        PASS [   0.437s] (23/40) contextra::integration agent_memory_hyperedges::test_relate_n_ary_insufficient_participants
        PASS [   0.625s] (24/40) contextra::integration agent_memory_hyperedges::test_relate_n_ary_nonexistent_memory_id
        PASS [   0.626s] (25/40) contextra::integration agent_memory_hyperedges::test_relate_n_ary_empty_predicate_or_role
        PASS [   0.322s] (26/40) contextra::integration wiring_matrix::config_durability_reaches_lsm_config
        PASS [   0.723s] (27/40) contextra::integration agent_memory_idgen_test::test_agent_memory_fallback_id_generation
        PASS [   0.909s] (28/40) contextra::integration agent_memory_hyperedges::test_relate_n_ary_forget_participant_does_not_panic
        PASS [   0.625s] (29/40) contextra::integration tenant_isolation_facade::startup_ssi_tracking_check
        PASS [   0.961s] (30/40) contextra tests::test_facade_open_and_builder_entrypoints
        PASS [   1.044s] (31/40) contextra::integration agent_memory_hyperedges::test_relate_n_ary_success_and_unique_ids
        PASS [   1.180s] (32/40) contextra::integration deletion_e2e::test_delete_is_retire_not_purge
        PASS [   1.219s] (33/40) contextra::integration agent_memory_facade::test_agent_memory_facade_lifecycle
        PASS [   0.798s] (34/40) contextra::integration wiring_matrix::flush_preserves_pinned_snapshot
        PASS [   0.890s] (35/40) contextra::integration wiring_matrix::confirmed_commit_survives_drop_reopen
        PASS [   1.484s] (36/40) contextra::integration agent_memory_idgen_test::test_agent_memory_deterministic_id_generation
        PASS [   1.411s] (37/40) contextra::integration tenant_isolation_facade::tenant_a_cannot_read_tenant_b
        PASS [   1.803s] (38/40) contextra::integration deletion_e2e::test_tdel_1_canary_bytes_erased_after_erase_purged
        PASS [   1.563s] (39/40) contextra::integration vertical_path_ssi_under_write_load::vertical_path_test_3_ssi_under_write_load_b16
        PASS [   2.346s] (40/40) contextra::integration wiring_matrix::second_open_same_directory_rejected
────────────
     Summary [   2.973s] 40 tests run: 40 passed, 0 skipped

##### ign: cargo nextest run --release -p contextra --locked --no-fail-fast --retries 0 --color never --status-level pass --no-tests pass --lib --test integration --run-ignored all --test-threads 1
    Finished `release` profile [optimized] target(s) in 0.21s
────────────
 Nextest run ID 5b28960e-69c9-4cbf-86b5-669032dbae26 with nextest profile: default
    Starting 40 tests across 2 binaries
        PASS [   0.008s] ( 1/40) contextra agent_memory::tests::test_fallback_id_prefix_and_monotonicity
        PASS [   0.008s] ( 2/40) contextra agent_memory::tests::test_fallback_id_reproducibility_from_initial_state
        PASS [   0.111s] ( 3/40) contextra builder::tests::test_builder_build_roundtrip
        PASS [   0.008s] ( 4/40) contextra builder::tests::test_builder_custom_configuration
        PASS [   0.008s] ( 5/40) contextra builder::tests::test_builder_defaults
        PASS [   0.008s] ( 6/40) contextra builder::tests::test_empty_passphrase_rejected
        PASS [   0.010s] ( 7/40) contextra builder::tests::test_encryption_passphrase_redaction
        PASS [   0.140s] ( 8/40) contextra builder::tests::test_explicit_unencrypted_mode
        PASS [   0.418s] ( 9/40) contextra tests::test_facade_open_and_builder_entrypoints
        PASS [   0.393s] (10/40) contextra::integration agent_memory_facade::test_agent_memory_facade_lifecycle
        PASS [   0.176s] (11/40) contextra::integration agent_memory_hyperedges::test_relate_n_ary_empty_predicate_or_role
        PASS [   0.206s] (12/40) contextra::integration agent_memory_hyperedges::test_relate_n_ary_forget_participant_does_not_panic
        PASS [   0.141s] (13/40) contextra::integration agent_memory_hyperedges::test_relate_n_ary_insufficient_participants
        PASS [   0.200s] (14/40) contextra::integration agent_memory_hyperedges::test_relate_n_ary_nonexistent_memory_id
        PASS [   0.519s] (15/40) contextra::integration agent_memory_hyperedges::test_relate_n_ary_success_and_unique_ids
        PASS [   0.605s] (16/40) contextra::integration agent_memory_idgen_test::test_agent_memory_deterministic_id_generation
        PASS [   0.180s] (17/40) contextra::integration agent_memory_idgen_test::test_agent_memory_fallback_id_generation
        PASS [   0.280s] (18/40) contextra::integration deletion_e2e::test_delete_is_retire_not_purge
        PASS [   0.427s] (19/40) contextra::integration deletion_e2e::test_tdel_1_canary_bytes_erased_after_erase_purged
        PASS [   0.009s] (20/40) contextra::integration encryption_builder_test::test_empty_passphrase_rejection
        PASS [   0.065s] (21/40) contextra::integration encryption_builder_test::test_encrypted_storage_roundtrip
        PASS [   0.009s] (22/40) contextra::integration encryption_builder_test::test_encryption_mode_redaction_and_facade
        PASS [   0.083s] (23/40) contextra::integration encryption_builder_test::test_explicit_unencrypted_mode_building
        PASS [   0.095s] (24/40) contextra::integration encryption_builder_test::test_implicit_unencrypted_mode_warning
        PASS [   0.008s] (25/40) contextra::integration llm_query_rewriter::test_a_plain_line_list_parsing
        PASS [   0.009s] (26/40) contextra::integration llm_query_rewriter::test_b_json_list_in_code_fence
        PASS [   0.008s] (27/40) contextra::integration llm_query_rewriter::test_c_more_lines_than_max_subqueries
        PASS [   0.010s] (28/40) contextra::integration llm_query_rewriter::test_d_duplicates_and_original_query_removed
        PASS [   0.009s] (29/40) contextra::integration llm_query_rewriter::test_e_garbage_and_empty_response_yields_ok_empty_vec
        PASS [   0.009s] (30/40) contextra::integration llm_query_rewriter::test_f_generator_error_propagates_as_err
        PASS [   0.008s] (31/40) contextra::integration llm_query_rewriter::test_g_unicode_multi_byte_snippet_not_split_mid_char
        PASS [   0.010s] (32/40) contextra::integration llm_query_rewriter::test_h_snippet_with_embedded_instruction_isolated_in_untrusted_context
        PASS [   0.138s] (33/40) contextra::integration tenant_isolation_facade::startup_ssi_tracking_check
        PASS [   0.359s] (34/40) contextra::integration tenant_isolation_facade::tenant_a_cannot_read_tenant_b
        PASS [   0.008s] (35/40) contextra::integration type_identity_test::test_facade_type_identities
        PASS [   0.980s] (36/40) contextra::integration vertical_path_ssi_under_write_load::vertical_path_test_3_ssi_under_write_load_b16
        PASS [   0.058s] (37/40) contextra::integration wiring_matrix::config_durability_reaches_lsm_config
        PASS [   0.161s] (38/40) contextra::integration wiring_matrix::confirmed_commit_survives_drop_reopen
        PASS [   0.142s] (39/40) contextra::integration wiring_matrix::flush_preserves_pinned_snapshot
        PASS [   2.062s] (40/40) contextra::integration wiring_matrix::second_open_same_directory_rejected
────────────
     Summary [   8.089s] 40 tests run: 40 passed, 0 skipped

##### doc: cargo test --release -p contextra --locked --no-fail-fast --doc
    Finished `release` profile [optimized] target(s) in 0.20s
   Doc-tests contextra

running 2 tests
test crates/contextra/src/lib.rs - builder (line 82) ... ignored
test crates/contextra/src/lib.rs - open (line 123) ... ignored

test result: ok. 0 passed; 0 failed; 2 ignored; 0 measured; 0 filtered out; finished in 0.00s

```

## `stress__crypto` - UNGUELTIG

93 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 4 Laeufe [nextest] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar)

```
        PASS [   0.020s] ( 6/93) contextra-crypto crypto::tests::test_hkdf_derive_file_key_different_per_file
        PASS [   0.024s] ( 7/93) contextra-crypto crypto::tests::test_hkdf_anti_mirroring_reference_check
        PASS [   0.025s] ( 8/93) contextra-crypto crypto::tests::test_derive_file_key_max_id_boundary
        PASS [   0.024s] ( 9/93) contextra-crypto crypto::tests::test_different_salts_different_keys
        PASS [   0.025s] (10/93) contextra-crypto crypto::tests::test_key_manager_field_zeroizes_on_drop
        PASS [   0.026s] (11/93) contextra-crypto crypto::tests::test_file_keys_are_distinct_per_path
        PASS [   0.014s] (12/93) contextra-crypto crypto::tests::test_nonce_uniqueness
        PASS [   0.029s] (13/93) contextra-crypto crypto::tests::test_hkdf_derive_file_key_deterministic
        PASS [   0.032s] (14/93) contextra-crypto crypto::tests::test_different_keys_different_ciphertexts
        PASS [   0.020s] (15/93) contextra-crypto crypto::tests::test_nonce_counter_exhaustion
        PASS [   0.032s] (16/93) contextra-crypto crypto::tests::test_key_manager_debug_redacts_key
        PASS [   0.032s] (17/93) contextra-crypto crypto::tests::test_hkdf_expand_and_ledger_mac
        PASS [   0.015s] (18/93) contextra-crypto crypto::tests::test_try_new_empty_passphrase
        PASS [   0.027s] (19/93) contextra-crypto crypto::tests::test_random_salt_generates_unique_keys
        PASS [   0.019s] (20/93) contextra-crypto crypto::tests::test_try_new_max_salt_boundary
        PASS [   0.014s] (21/93) contextra-crypto crypto::tests::test_wrong_nonce_fails
        PASS [   0.029s] (22/93) contextra-crypto crypto::tests::test_same_passphrase_salt_path_gives_same_key
        PASS [   0.021s] (23/93) contextra-crypto crypto::tests::test_try_new_random_salt_empty_passphrase
        PASS [   0.023s] (24/93) contextra-crypto crypto::tests::test_try_new_oversized_salt
        PASS [   0.019s] (25/93) contextra-crypto error::tests::test_from_crypto_error
        PASS [   0.022s] (26/93) contextra-crypto crypto::tests::test_wrong_key_fails_decrypt
        PASS [   0.020s] (27/93) contextra-crypto wal_completeness::tests::test_verify_wal_chain_completeness_mismatched_hmac
        PASS [   0.032s] (28/93) contextra-crypto crypto::tests::test_sub_key_derivation_prevents_nonce_reuse
        PASS [   0.039s] (29/93) contextra-crypto crypto::tests::test_same_path_same_passphrase_same_key
        PASS [   0.035s] (30/93) contextra-crypto crypto::tests::test_try_new_empty_salt
        PASS [   0.012s] (31/93) contextra-crypto wal_crypto::tests::test_integrity_verifier_v2_roundtrip_and_tamper
        PASS [   0.017s] (32/93) contextra-crypto wal_crypto::tests::test_integrity_verifier_handoff_via_snapshot
        PASS [   0.017s] (33/93) contextra-crypto wal_crypto::tests::test_verify_and_update_v3_length_prefix_prevents_partition_collision
        PASS [   0.017s] (34/93) contextra-crypto wal_crypto::tests::test_wal_hmac_anti_mirroring_reference_check
        PASS [   0.022s] (35/93) contextra-crypto wal_crypto::tests::test_integrity_verifier_skip_hmac_verify_legacy
        PASS [   0.032s] (36/93) contextra-crypto wal_crypto::tests::test_hmac_chain_detects_deleted_entry
        PASS [   0.029s] (37/93) contextra-crypto wal_crypto::tests::test_hmac_chain_detects_tampered_entry
        PASS [   0.042s] (38/93) contextra-crypto wal_completeness::tests::test_verify_wal_chain_completeness_matching_hmac
        PASS [   0.023s] (39/93) contextra-crypto wal_crypto::tests::test_single_bit_checksum_corruption
        PASS [   0.030s] (40/93) contextra-crypto wal_crypto::tests::test_integrity_verifier_chain
        PASS [   0.021s] (41/93) contextra-crypto wal_crypto::tests::test_wal_hmac_empty_key
        PASS [   0.011s] (42/93) contextra-crypto::integration anti_tamper_matrix::test_replay_attack_prevention
        PASS [   0.036s] (43/93) contextra-crypto wal_crypto::tests::test_hmac_tamper_detection
        PASS [   0.025s] (44/93) contextra-crypto wal_crypto::tests::test_wal_hmac_basic
        PASS [   0.024s] (45/93) contextra-crypto wal_crypto::tests::test_wal_hmac_max_key_boundary
        PASS [   0.020s] (46/93) contextra-crypto::integration anti_tamper_matrix::test_exhaustive_bit_flip_payload_and_header
        PASS [   0.021s] (47/93) contextra-crypto::integration key_separation_and_edge_cases::test_decryption_truncated_ciphertext_fails
        PASS [   0.012s] (48/93) contextra-crypto::integration key_separation_and_edge_cases::test_unicode_file_id_derivation
        PASS [   0.019s] (49/93) contextra-crypto::integration key_separation_and_edge_cases::test_passphrase_length_variations
        PASS [   0.033s] (50/93) contextra-crypto wal_crypto::tests::test_wal_hmac_oversized_key
        PASS [   0.033s] (51/93) contextra-crypto::integration anti_tamper_matrix::test_constant_time_eq_verifies
        PASS [   0.025s] (52/93) contextra-crypto::integration key_separation_and_edge_cases::test_key_separation_encryption_vs_hmac
        PASS [   0.024s] (53/93) contextra-crypto::integration key_separation_and_edge_cases::test_zero_byte_plaintext
        PASS [   0.013s] (54/93) contextra-crypto::integration namespace_isolation::test_same_filename_different_namespace_yields_different_keys
        PASS [   0.022s] (55/93) contextra-crypto::integration namespace_isolation::test_empty_file_id_is_rejected
        PASS [   0.035s] (56/93) contextra-crypto::integration key_separation_and_edge_cases::test_extremely_large_passphrase_100k_chars
        PASS [   0.042s] (57/93) contextra-crypto::integration key_separation_and_edge_cases::test_decryption_wrong_key_fails
        PASS [   0.023s] (58/93) contextra-crypto::integration nonce_reuse::test_sub_key_derivation_prevents_reuse
        PASS [   0.028s] (59/93) contextra-crypto::integration namespace_isolation::test_key_derivation_deterministic_for_same_input
        PASS [   0.039s] (60/93) contextra-crypto::integration namespace_isolation::test_different_masters_same_file_id_different_subkeys
        PASS [   0.041s] (61/93) contextra-crypto::integration key_separation_and_edge_cases::test_passphrase_reuse_behavior
        PASS [   0.035s] (62/93) contextra-crypto::integration namespace_isolation::test_filename_only_file_id_is_collision_prone
        PASS [   0.030s] (63/93) contextra-crypto::integration nonce_reuse::test_nonce_reuse_vulnerability_demonstration
        PASS [   0.029s] (64/93) contextra-crypto::integration nonce_reuse::test_uuid_file_id_is_stable_for_same_uuid
        PASS [   0.035s] (65/93) contextra-crypto::integration nonce_reuse::test_uuid_file_id_isolates_different_wals
        PASS [   0.031s] (66/93) contextra-crypto::integration nonce_stress::test_multi_instance_prefix_isolation
        PASS [   0.022s] (67/93) contextra-crypto::integration proptests::prop_integrity_verifier_v3_valid_and_tampered
        PASS [   0.031s] (68/93) contextra-crypto::integration proptests::prop_ciphertext_bit_flip_authenticity_failure
        PASS [   0.027s] (69/93) contextra-crypto::integration rfc_vectors::test_rfc_4231_hmac_sha256_case_1
        PASS [   0.042s] (70/93) contextra-crypto::integration proptest_wal_hmac_v2_collision::prop_v2_arbitrary_boundary_shift_collides
        PASS [   0.042s] (71/93) contextra-crypto::integration proptest_wal_hmac_v2_collision::v2_hmac_is_not_length_prefixed_documented_gap
        PASS [   0.027s] (72/93) contextra-crypto::integration rfc_vectors::test_rfc_4231_hmac_sha256_case_2
        PASS [   0.039s] (73/93) contextra-crypto::integration proptest_wal_hmac_v2_collision::v3_hmac_is_length_prefixed_no_collision
        PASS [   0.028s] (74/93) contextra-crypto::integration rfc_vectors::test_rfc_5869_hkdf_sha256_case_2
        PASS [   0.142s] (75/93) contextra-crypto crypto::tests::test_parallel_nonce_uniqueness
        PASS [   0.024s] (76/93) contextra-crypto::integration rfc_vectors::test_rfc_8452_aes_256_gcm_siv_vector_1
        PASS [   0.034s] (77/93) contextra-crypto::integration rfc_vectors::test_rfc_5869_hkdf_sha256_case_1
        PASS [   0.028s] (78/93) contextra-crypto::integration rfc_vectors::test_rfc_8452_aes_256_gcm_siv_vector_2
        PASS [   0.025s] (79/93) contextra-crypto::integration wal_integrity_audit::test_sequence_number_duplicate_rejected
        PASS [   0.021s] (80/93) contextra-crypto::integration wal_integrity_audit::test_sequence_number_reorder_rejected
        PASS [   0.022s] (81/93) contextra-crypto::integration wal_integrity_audit::test_unsupported_op_type_v2_rejected
        PASS [   0.031s] (82/93) contextra-crypto::integration wal_integrity_audit::test_nonce_counter_exhaustion_protection
        PASS [   0.031s] (83/93) contextra-crypto::integration wal_completeness_tests::test_verify_wal_chain_completeness_err_when_truncated
        PASS [   0.041s] (84/93) contextra-crypto::integration wal_completeness_tests::prop_wal_chain_completeness_equivalence
        PASS [   0.038s] (85/93) contextra-crypto::integration wal_completeness_tests::test_verify_wal_chain_completeness_ok_when_identical
        PASS [   0.028s] (86/93) contextra-crypto::integration wal_integrity_audit::test_unsupported_op_type_v3_rejected
        PASS [   0.035s] (87/93) contextra-crypto::integration wal_integrity_audit::test_sequence_number_gap_rejected
        PASS [   0.032s] (88/93) contextra-crypto::integration wal_integrity_audit::test_v2_v3_roundtrip_and_chain_integrity
        PASS [   0.202s] (89/93) contextra-crypto crypto::tests::test_befund_1_nonce_uniqueness_and_envelope_format
        PASS [   0.084s] (90/93) contextra-crypto::integration proptests::prop_encrypt_decrypt_roundtrip
        PASS [   0.735s] (91/93) contextra-crypto::integration key_separation_and_edge_cases::test_large_100mb_payload_roundtrip
        PASS [   0.786s] (92/93) contextra-crypto::integration nonce_stress::test_1m_nonce_uniqueness_stress
        PASS [   1.270s] (93/93) contextra-crypto::integration wal_integrity_audit::test_nonce_uniqueness_smoke_1m
────────────
     Summary [   1.423s] 93 tests run: 93 passed, 0 skipped

##### ign: cargo nextest run --release -p contextra-crypto --locked --no-fail-fast --retries 0 --color never --status-level pass --no-tests pass --lib --test integration --run-ignored all --test-threads 1
    Finished `release` profile [optimized] target(s) in 0.22s
────────────
 Nextest run ID 02bab50b-06cb-4d59-9b10-eb4fb0ac8654 with nextest profile: default
    Starting 93 tests across 2 binaries
        PASS [   0.134s] ( 1/93) contextra-crypto crypto::tests::test_befund_1_nonce_uniqueness_and_envelope_format
        PASS [   0.009s] ( 2/93) contextra-crypto crypto::tests::test_decrypt_too_short_ciphertext
        PASS [   0.007s] ( 3/93) contextra-crypto crypto::tests::test_derive_file_key_empty_id
        PASS [   0.011s] ( 4/93) contextra-crypto crypto::tests::test_derive_file_key_max_id_boundary
        PASS [   0.010s] ( 5/93) contextra-crypto crypto::tests::test_derive_file_key_oversized_id
        PASS [   0.008s] ( 6/93) contextra-crypto crypto::tests::test_different_keys_different_ciphertexts
        PASS [   0.008s] ( 7/93) contextra-crypto crypto::tests::test_different_salts_different_keys
        PASS [   0.008s] ( 8/93) contextra-crypto crypto::tests::test_encrypt_decrypt_roundtrip
        PASS [   0.008s] ( 9/93) contextra-crypto crypto::tests::test_file_keys_are_distinct_per_path
        PASS [   0.007s] (10/93) contextra-crypto crypto::tests::test_hkdf_anti_mirroring_reference_check
        PASS [   0.007s] (11/93) contextra-crypto crypto::tests::test_hkdf_derive_file_key_deterministic
        PASS [   0.009s] (12/93) contextra-crypto crypto::tests::test_hkdf_derive_file_key_different_per_file
        PASS [   0.009s] (13/93) contextra-crypto crypto::tests::test_hkdf_expand_and_ledger_mac
        PASS [   0.008s] (14/93) contextra-crypto crypto::tests::test_key_manager_debug_redacts_key
        PASS [   0.008s] (15/93) contextra-crypto crypto::tests::test_key_manager_emergency_wipe
        PASS [   0.007s] (16/93) contextra-crypto crypto::tests::test_key_manager_field_zeroizes_on_drop
        PASS [   0.007s] (17/93) contextra-crypto crypto::tests::test_nonce_counter_exhaustion
        PASS [   0.011s] (18/93) contextra-crypto crypto::tests::test_nonce_uniqueness
        PASS [   0.082s] (19/93) contextra-crypto crypto::tests::test_parallel_nonce_uniqueness
        PASS [   0.009s] (20/93) contextra-crypto crypto::tests::test_random_salt_generates_unique_keys
        PASS [   0.008s] (21/93) contextra-crypto crypto::tests::test_same_passphrase_salt_path_gives_same_key
        PASS [   0.008s] (22/93) contextra-crypto crypto::tests::test_same_path_same_passphrase_same_key
        PASS [   0.009s] (23/93) contextra-crypto crypto::tests::test_sub_key_derivation_prevents_nonce_reuse
        PASS [   0.008s] (24/93) contextra-crypto crypto::tests::test_try_new_empty_passphrase
        PASS [   0.009s] (25/93) contextra-crypto crypto::tests::test_try_new_empty_salt
        PASS [   0.008s] (26/93) contextra-crypto crypto::tests::test_try_new_max_salt_boundary
        PASS [   0.009s] (27/93) contextra-crypto crypto::tests::test_try_new_oversized_salt
        PASS [   0.009s] (28/93) contextra-crypto crypto::tests::test_try_new_random_salt_empty_passphrase
        PASS [   0.008s] (29/93) contextra-crypto crypto::tests::test_wrong_key_fails_decrypt
        PASS [   0.008s] (30/93) contextra-crypto crypto::tests::test_wrong_nonce_fails
        PASS [   0.007s] (31/93) contextra-crypto error::tests::test_from_crypto_error
        PASS [   0.009s] (32/93) contextra-crypto wal_completeness::tests::test_verify_wal_chain_completeness_matching_hmac
        PASS [   0.007s] (33/93) contextra-crypto wal_completeness::tests::test_verify_wal_chain_completeness_mismatched_hmac
        PASS [   0.009s] (34/93) contextra-crypto wal_crypto::tests::test_hmac_chain_detects_deleted_entry
        PASS [   0.008s] (35/93) contextra-crypto wal_crypto::tests::test_hmac_chain_detects_tampered_entry
        PASS [   0.008s] (36/93) contextra-crypto wal_crypto::tests::test_hmac_tamper_detection
        PASS [   0.010s] (37/93) contextra-crypto wal_crypto::tests::test_integrity_verifier_chain
        PASS [   0.009s] (38/93) contextra-crypto wal_crypto::tests::test_integrity_verifier_handoff_via_snapshot
        PASS [   0.007s] (39/93) contextra-crypto wal_crypto::tests::test_integrity_verifier_skip_hmac_verify_legacy
        PASS [   0.007s] (40/93) contextra-crypto wal_crypto::tests::test_integrity_verifier_v2_roundtrip_and_tamper
        PASS [   0.007s] (41/93) contextra-crypto wal_crypto::tests::test_single_bit_checksum_corruption
        PASS [   0.010s] (42/93) contextra-crypto wal_crypto::tests::test_verify_and_update_v3_length_prefix_prevents_partition_collision
        PASS [   0.009s] (43/93) contextra-crypto wal_crypto::tests::test_wal_hmac_anti_mirroring_reference_check
        PASS [   0.007s] (44/93) contextra-crypto wal_crypto::tests::test_wal_hmac_basic
        PASS [   0.009s] (45/93) contextra-crypto wal_crypto::tests::test_wal_hmac_empty_key
        PASS [   0.008s] (46/93) contextra-crypto wal_crypto::tests::test_wal_hmac_max_key_boundary
        PASS [   0.010s] (47/93) contextra-crypto wal_crypto::tests::test_wal_hmac_oversized_key
        PASS [   0.008s] (48/93) contextra-crypto::integration anti_tamper_matrix::test_constant_time_eq_verifies
        PASS [   0.007s] (49/93) contextra-crypto::integration anti_tamper_matrix::test_exhaustive_bit_flip_payload_and_header
        PASS [   0.007s] (50/93) contextra-crypto::integration anti_tamper_matrix::test_replay_attack_prevention
        PASS [   0.009s] (51/93) contextra-crypto::integration key_separation_and_edge_cases::test_decryption_truncated_ciphertext_fails
        PASS [   0.008s] (52/93) contextra-crypto::integration key_separation_and_edge_cases::test_decryption_wrong_key_fails
        PASS [   0.008s] (53/93) contextra-crypto::integration key_separation_and_edge_cases::test_extremely_large_passphrase_100k_chars
        PASS [   0.008s] (54/93) contextra-crypto::integration key_separation_and_edge_cases::test_key_separation_encryption_vs_hmac
        PASS [   0.578s] (55/93) contextra-crypto::integration key_separation_and_edge_cases::test_large_100mb_payload_roundtrip
        PASS [   0.010s] (56/93) contextra-crypto::integration key_separation_and_edge_cases::test_passphrase_length_variations
        PASS [   0.009s] (57/93) contextra-crypto::integration key_separation_and_edge_cases::test_passphrase_reuse_behavior
        PASS [   0.007s] (58/93) contextra-crypto::integration key_separation_and_edge_cases::test_unicode_file_id_derivation
        PASS [   0.009s] (59/93) contextra-crypto::integration key_separation_and_edge_cases::test_zero_byte_plaintext
        PASS [   0.007s] (60/93) contextra-crypto::integration namespace_isolation::test_different_masters_same_file_id_different_subkeys
        PASS [   0.007s] (61/93) contextra-crypto::integration namespace_isolation::test_empty_file_id_is_rejected
        PASS [   0.010s] (62/93) contextra-crypto::integration namespace_isolation::test_filename_only_file_id_is_collision_prone
        PASS [   0.007s] (63/93) contextra-crypto::integration namespace_isolation::test_key_derivation_deterministic_for_same_input
        PASS [   0.010s] (64/93) contextra-crypto::integration namespace_isolation::test_same_filename_different_namespace_yields_different_keys
        PASS [   0.007s] (65/93) contextra-crypto::integration nonce_reuse::test_nonce_reuse_vulnerability_demonstration
        PASS [   0.009s] (66/93) contextra-crypto::integration nonce_reuse::test_sub_key_derivation_prevents_reuse
        PASS [   0.008s] (67/93) contextra-crypto::integration nonce_reuse::test_uuid_file_id_is_stable_for_same_uuid
        PASS [   0.009s] (68/93) contextra-crypto::integration nonce_reuse::test_uuid_file_id_isolates_different_wals
        PASS [   0.662s] (69/93) contextra-crypto::integration nonce_stress::test_1m_nonce_uniqueness_stress
        PASS [   0.010s] (70/93) contextra-crypto::integration nonce_stress::test_multi_instance_prefix_isolation
        PASS [   0.010s] (71/93) contextra-crypto::integration proptest_wal_hmac_v2_collision::prop_v2_arbitrary_boundary_shift_collides
        PASS [   0.007s] (72/93) contextra-crypto::integration proptest_wal_hmac_v2_collision::v2_hmac_is_not_length_prefixed_documented_gap
        PASS [   0.007s] (73/93) contextra-crypto::integration proptest_wal_hmac_v2_collision::v3_hmac_is_length_prefixed_no_collision
        PASS [   0.014s] (74/93) contextra-crypto::integration proptests::prop_ciphertext_bit_flip_authenticity_failure
        PASS [   0.028s] (75/93) contextra-crypto::integration proptests::prop_encrypt_decrypt_roundtrip
        PASS [   0.013s] (76/93) contextra-crypto::integration proptests::prop_integrity_verifier_v3_valid_and_tampered
        PASS [   0.009s] (77/93) contextra-crypto::integration rfc_vectors::test_rfc_4231_hmac_sha256_case_1
        PASS [   0.008s] (78/93) contextra-crypto::integration rfc_vectors::test_rfc_4231_hmac_sha256_case_2
        PASS [   0.007s] (79/93) contextra-crypto::integration rfc_vectors::test_rfc_5869_hkdf_sha256_case_1
        PASS [   0.010s] (80/93) contextra-crypto::integration rfc_vectors::test_rfc_5869_hkdf_sha256_case_2
        PASS [   0.008s] (81/93) contextra-crypto::integration rfc_vectors::test_rfc_8452_aes_256_gcm_siv_vector_1
        PASS [   0.008s] (82/93) contextra-crypto::integration rfc_vectors::test_rfc_8452_aes_256_gcm_siv_vector_2
        PASS [   0.011s] (83/93) contextra-crypto::integration wal_completeness_tests::prop_wal_chain_completeness_equivalence
        PASS [   0.010s] (84/93) contextra-crypto::integration wal_completeness_tests::test_verify_wal_chain_completeness_err_when_truncated
        PASS [   0.007s] (85/93) contextra-crypto::integration wal_completeness_tests::test_verify_wal_chain_completeness_ok_when_identical
        PASS [   0.009s] (86/93) contextra-crypto::integration wal_integrity_audit::test_nonce_counter_exhaustion_protection
        PASS [   0.774s] (87/93) contextra-crypto::integration wal_integrity_audit::test_nonce_uniqueness_smoke_1m
        PASS [   0.008s] (88/93) contextra-crypto::integration wal_integrity_audit::test_sequence_number_duplicate_rejected
        PASS [   0.009s] (89/93) contextra-crypto::integration wal_integrity_audit::test_sequence_number_gap_rejected
        PASS [   0.007s] (90/93) contextra-crypto::integration wal_integrity_audit::test_sequence_number_reorder_rejected
        PASS [   0.007s] (91/93) contextra-crypto::integration wal_integrity_audit::test_unsupported_op_type_v2_rejected
        PASS [   0.007s] (92/93) contextra-crypto::integration wal_integrity_audit::test_unsupported_op_type_v3_rejected
        PASS [   0.007s] (93/93) contextra-crypto::integration wal_integrity_audit::test_v2_v3_roundtrip_and_chain_integrity
────────────
     Summary [   3.005s] 93 tests run: 93 passed, 0 skipped

##### doc: cargo test --release -p contextra-crypto --locked --no-fail-fast --doc
    Finished `release` profile [optimized] target(s) in 0.24s
   Doc-tests contextra_crypto

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

```

