# Fehlerauszuege (letzte 200 Zeilen je nicht gruenem Schritt)

## `stress__vector__par_1` - FAIL

196 Tests (par#1), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build], 1 Waermepause(n): Zeitgrenzen in Tests nicht wertbar

```
        PASS [   0.013s] ( 32/196) contextra-vector hnsw::tests::test_insert_surfaces_arena_slot_mismatch_without_appending
        PASS [   0.013s] ( 33/196) contextra-vector hnsw::tests::test_invalid_config_error
        PASS [   0.013s] ( 34/196) contextra-vector hnsw::tests::test_try_new_invalid_config_fails_immediately
        PASS [   0.066s] ( 35/196) contextra-vector hnsw::tests::test_adaptive_search_matches_fixed_ef_top_k
        PASS [   0.031s] ( 36/196) contextra-vector hnsw::tests::test_hnsw_topology_and_search_determinism
        PASS [   0.011s] ( 37/196) contextra-vector persistence::cache::tests::budget_null_und_uebergrosse_bloecke_werden_nicht_gehalten
        PASS [   0.010s] ( 38/196) contextra-vector persistence::cache::tests::einmaliger_scan_verdraengt_heisse_bloecke_nicht
        PASS [   0.029s] ( 39/196) contextra-vector hnsw::tests::test_insert_traversal_does_not_relock_while_writer_waits
        PASS [   0.013s] ( 40/196) contextra-vector persistence::cache::tests::budget_wird_nie_ueberschritten
        PASS [   0.012s] ( 41/196) contextra-vector persistence::cache::tests::ghost_treffer_fuehrt_nach_main
        PASS [   0.031s] ( 42/196) contextra-vector hnsw::tests::test_search_does_not_relock_mmap_while_writer_waits
        PASS [   0.013s] ( 43/196) contextra-vector persistence::cache::tests::ladefehler_wird_weitergereicht_und_nicht_gespeichert
        PASS [   0.013s] ( 44/196) contextra-vector persistence::tests::test_get_connections_rejects_absurd_length_field
        PASS [   0.013s] ( 45/196) contextra-vector persistence::tests::test_get_connections_rejects_out_of_bounds_offset
        PASS [   0.014s] ( 46/196) contextra-vector persistence::tests::test_get_vector_rejects_out_of_bounds_offset
        PASS [   0.012s] ( 47/196) contextra-vector persistence::tests::test_hnsw_header_roundtrip_and_errors
        PASS [   0.012s] ( 48/196) contextra-vector persistence::tests::test_mmap_index_error_paths
        PASS [   0.012s] ( 49/196) contextra-vector persistence::tests::test_node_record_roundtrip_and_errors
        PASS [   0.012s] ( 50/196) contextra-vector persistence::tests::test_open_rejects_invalid_magic
        PASS [   0.024s] ( 51/196) contextra-vector persistence::tests::test_mmap_index_boundary_checks
        PASS [   0.013s] ( 52/196) contextra-vector persistence::tests::test_open_rejects_truncated_header
        PASS [   0.013s] ( 53/196) contextra-vector persistence::tests::test_open_rejects_unsupported_version
        PASS [   0.013s] ( 54/196) contextra-vector persistence::tests::test_v1_legacy_migration_load_degraded_fallback
        PASS [   0.031s] ( 55/196) contextra-vector persistence::tests::test_mmap_save_load_search
        PASS [   0.013s] ( 56/196) contextra-vector persistence::tests::test_verify_v3_trailer_rejects_corrupt_inputs
        PASS [   0.013s] ( 57/196) contextra-vector quantize::quantize_validation_tests::test_sq8_theoretical_error_bound_property
        PASS [   0.013s] ( 58/196) contextra-vector quantize::quantize_validation_tests::test_drift_ratio_accumulation_and_pure_calculate_vector_drift
        PASS [   0.013s] ( 59/196) contextra-vector quantize::quantize_validation_tests::test_try_train_with_infinity_returns_invalid_input
        PASS [   0.012s] ( 60/196) contextra-vector quantize::quantize_validation_tests::test_try_train_with_nan_returns_invalid_input
        PASS [   0.013s] ( 61/196) contextra-vector quantize::tests::test_check_drift
        PASS [   0.013s] ( 62/196) contextra-vector quantize::tests::test_asymmetric_symmetric_distance_metrics
        PASS [   0.013s] ( 63/196) contextra-vector quantize::tests::test_corrupted_quantizer_returns_err_no_panic
        PASS [   0.012s] ( 64/196) contextra-vector quantize::tests::test_dist_dimension_mismatch_returns_error
        PASS [   0.013s] ( 65/196) contextra-vector quantize::tests::test_per_dim_better_recall_than_global
        PASS [   0.013s] ( 66/196) contextra-vector quantize::tests::test_percentile_clipping_in_try_train
        PASS [   0.013s] ( 67/196) contextra-vector quantize::tests::test_percentile_clipping_outlier_recall_improvement
        PASS [   0.011s] ( 68/196) contextra-vector quantize::tests::test_quantize_clamping_and_drift_counting
        PASS [   0.011s] ( 69/196) contextra-vector quantize::tests::test_quantize_dequantize_roundtrip
        PASS [   0.010s] ( 70/196) contextra-vector quantize::tests::test_quantizer_try_train_guards
        PASS [   0.011s] ( 71/196) contextra-vector quantize::tests::test_serde_roundtrip
        PASS [   0.019s] ( 72/196) contextra-vector quantize::tests::test_quantized_search_no_panic
        PASS [   0.074s] ( 73/196) contextra-vector persistence::tests::test_v2_save_load_roundtrip_preserves_per_dim_calibration
        PASS [   0.012s] ( 74/196) contextra-vector quantize::tests::test_train_empty_batch
        PASS [   0.012s] ( 75/196) contextra-vector stop::tests::abbruch_bleibt_gesetzt
        PASS [   0.012s] ( 76/196) contextra-vector stop::tests::ohne_pruefung_nie_abbruch
        PASS [   0.013s] ( 77/196) contextra-vector stop::tests::prueft_nur_alle_stride_kandidaten
        PASS [   0.013s] ( 78/196) contextra-vector types::rng_golden_tests::layer_rng_folge_unveraendert
        PASS [   0.052s] ( 79/196) contextra-vector quantize::tests::test_prop_per_dim_mse_le_global_mse
        PASS [   0.030s] ( 80/196) contextra-vector::build_job build_abort_keeps_old_graph
        PASS [   0.014s] ( 81/196) contextra-vector::build_job build_job_publishes_without_blocking_insert
        PASS [   0.012s] ( 82/196) contextra-vector::build_job plan_build_triggers_on_half_tail
        PASS [   0.013s] ( 83/196) contextra-vector::build_job retire_during_build_is_applied_on_publish
        PASS [   0.083s] ( 84/196) contextra-vector::build_job build_job_deterministic_for_seed
        PASS [   0.015s] ( 85/196) contextra-vector::build_job stale_build_is_rejected
        PASS [   0.012s] ( 86/196) contextra-vector::compact_zeroize compact_into_rejects_non_injective_mapping
        PASS [   0.016s] ( 87/196) contextra-vector::compact_zeroize compact_into_removes_all_copies
        PASS [   0.022s] ( 88/196) contextra-vector::compact_zeroize scanner_positive_control_hits
        PASS [   0.013s] ( 89/196) contextra-vector::concurrency_quantizer_test test_quantizer_concurrent_sharing
        PASS [   0.252s] ( 90/196) contextra-vector::compact_zeroize compact_into_keeps_all_vectors_beyond_tail_limit
        PASS [   0.282s] ( 91/196) contextra-vector::deadline_stop flat_bricht_ab_und_prueft_nach_fester_kandidatenzahl
        PASS [   0.165s] ( 92/196) contextra-vector::deadline_stop ohne_abbruch_vollstaendig_und_deterministisch
        PASS [   0.014s] ( 93/196) contextra-vector::differential_prop diff_reader_vs_naive_reference
        PASS [   0.101s] ( 94/196) contextra-vector::differential_prop prop_hits_subset_of_allowed_all_paths
        PASS [   0.091s] ( 95/196) contextra-vector::differential_prop t18_flat_to_hnsw_transition_under_load
        PASS [   0.044s] ( 96/196) contextra-vector::flat_alloc flat_search_zero_alloc_steady_state
        PASS [   1.248s] ( 97/196) contextra-vector persistence::tests::lesepfade_sind_bitgleich
        PASS [   0.156s] ( 98/196) contextra-vector::flat_recall flat_exact_recall_is_one
        PASS [   0.235s] ( 99/196) contextra-vector::flat_recall flat_recall_offset_unnormalized
        PASS [   1.318s] (100/196) contextra-vector::deadline_stop hnsw_bricht_bei_frist_ab_und_liefert_teilergebnis
        PASS [   0.061s] (101/196) contextra-vector::flat_recall restart_without_rebuild
        PASS [   0.013s] (102/196) contextra-vector::flat_recall search_does_not_copy_seq_log
        PASS [   0.013s] (103/196) contextra-vector::flat_recall tail_is_searched_before_hnsw_covers
        PASS [   2.017s] (104/196) contextra-vector hnsw::tests::test_rebuild_cannot_renumber_nodes_during_search
        PASS [   0.406s] (105/196) contextra-vector::hnsw_alloc hnsw_search_zero_alloc_steady_state
        PASS [   0.861s] (106/196) contextra-vector::flat_recall recall_after_20pct_delete_ge_095
        PASS [   2.185s] (107/196) contextra-vector::flat_recall filtered_1pct_recall
        PASS [   0.020s] (108/196) contextra-vector::integration acorn_naive_recall::test_gamma_edge_budget_edge_cases
        PASS [   0.013s] (109/196) contextra-vector::integration acorn_naive_recall::test_gamma_edge_budget_monotonicity
        PASS [   0.013s] (110/196) contextra-vector::integration acorn_naive_recall::test_naive_reference_top_k_with_equality_predicate
        PASS [   0.013s] (111/196) contextra-vector::integration campaign_j41_vector::test_j41_docid_u128_truncation_oracle
        PASS [   0.013s] (112/196) contextra-vector::integration campaign_j41_vector::test_j41_neighbor_count_u8_truncation_oracle
        PASS [   0.083s] (113/196) contextra-vector::integration distance_determinism::test_cosine_determinism
        PASS [   0.087s] (114/196) contextra-vector::integration distance_determinism::test_dot_product_determinism
        PASS [   0.081s] (115/196) contextra-vector::integration distance_determinism::test_euclidean_determinism
        PASS [   0.014s] (116/196) contextra-vector::integration distance_determinism_test::test_distance_bit_determinism_repetitions
        PASS [   0.027s] (117/196) contextra-vector::integration durable_gate::raw_durability_calls_only_in_durable_rs
        PASS [   3.935s] (118/196) contextra-vector hnsw::tests::filtered_sq8_recall_within_f32_minus_0005
        PASS [   0.013s] (119/196) contextra-vector::integration finite_validation_edge_cases::clean_vectors_pass_for_all_lengths_and_alignments
        PASS [   0.013s] (120/196) contextra-vector::integration finite_validation_edge_cases::compute_distance_rejects_bad_input_in_either_argument
        PASS [   0.012s] (121/196) contextra-vector::integration finite_validation_edge_cases::empty_slice_is_valid
        PASS [   0.013s] (122/196) contextra-vector::integration finite_validation_edge_cases::error_text_is_unchanged
        PASS [   0.012s] (123/196) contextra-vector::integration golden_distance_oracle::test_bytes_kernel_equivalence_golden_table
        PASS [   0.013s] (124/196) contextra-vector::integration golden_distance_oracle::test_fault_and_edge_cases
        PASS [   0.013s] (125/196) contextra-vector::integration golden_distance_oracle::test_golden_table_values
        PASS [   0.014s] (126/196) contextra-vector::integration mmap_malformed_data_test::test_mmap_connection_len_overflow_returns_err
        PASS [   0.014s] (127/196) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_empty_file_returns_error
        PASS [   0.452s] (128/196) contextra-vector::integration finite_validation_edge_cases::bad_value_at_every_position_is_rejected
        PASS [   0.014s] (129/196) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_exact_file_sizes_no_panic
        PASS [   0.014s] (130/196) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_huge_node_count_no_panic
        PASS [   0.013s] (131/196) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_wrong_magic_returns_error
        PASS [   0.013s] (132/196) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_truncated_file_returns_error
        PASS [   0.014s] (133/196) contextra-vector::integration mmap_malformed_data_test::test_try_from_bytes_truncated_header_returns_error
        PASS [   0.014s] (134/196) contextra-vector::integration mmap_malformed_data_test::test_try_from_bytes_empty_slice_returns_error
        PASS [   0.013s] (135/196) contextra-vector::integration mmap_malformed_data_test::test_try_from_bytes_wrong_magic_returns_error
        PASS [   0.013s] (136/196) contextra-vector::integration mmap_malformed_data_test::test_try_from_bytes_wrong_version_returns_error
        PASS [   0.014s] (137/196) contextra-vector::integration mmap_open_mode_test::calibration_beyond_payload_is_section_bounds
        PASS [   0.014s] (138/196) contextra-vector::integration mmap_open_mode_test::connections_before_node_region_end_is_offset_order
        PASS [   0.014s] (139/196) contextra-vector::integration mmap_open_mode_test::fast_still_detects_missing_trailer
        PASS [   0.015s] (140/196) contextra-vector::integration mmap_open_mode_test::fast_skips_full_checksum_full_and_verify_integrity_detect_it
        PASS [   0.014s] (141/196) contextra-vector::integration mmap_open_mode_test::node_region_beyond_payload_is_section_bounds
        PASS [   0.014s] (142/196) contextra-vector::integration mmap_open_mode_test::nodes_offset_inside_header_is_header_size
        PASS [   0.013s] (143/196) contextra-vector::integration mmap_open_mode_test::v3_file_shorter_than_its_header_is_truncated_header
        PASS [   0.014s] (144/196) contextra-vector::integration mmap_open_mode_test::v2_pre_bias_layout_does_not_read_node_bytes_as_bias
        PASS [   0.013s] (145/196) contextra-vector::integration nan_validation_test::test_nan_infinity_strict_rejection
        PASS [   0.015s] (146/196) contextra-vector::integration mmap_open_mode_test::valid_v4_opens_in_both_modes
        PASS [   0.014s] (147/196) contextra-vector::integration overflow_guard::cosine_lehnt_nullvektor_ab
        PASS [   0.013s] (148/196) contextra-vector::integration overflow_guard::failed_overwrite_leaves_slot_unchanged
        PASS [   0.015s] (149/196) contextra-vector::integration overflow_guard::insert_rejects_overflowing_values
        PASS [   0.043s] (150/196) contextra-vector::integration overflow_guard::query_rejects_overflowing_values_flat_and_graph
        PASS [   0.013s] (151/196) contextra-vector::integration overflow_guard::rejected_first_insert_does_not_fix_dimension
        PASS [   0.016s] (152/196) contextra-vector::integration pread_path_test::entfernte_datei_bleibt_ueber_den_deskriptor_lesbar
        PASS [   0.016s] (153/196) contextra-vector::integration pread_path_test::kleines_budget_wird_eingehalten
        PASS [   0.014s] (154/196) contextra-vector::integration pread_path_test::standard_open_liest_per_pread_im_budget
        PASS [   0.015s] (155/196) contextra-vector::integration pread_path_test::trunkierung_nach_dem_oeffnen_ist_ein_fehler_kein_sigbus
        PASS [   0.025s] (156/196) contextra-vector::integration proptest_distance_quantize::prop_cosine_self_distance_is_zero
        PASS [   0.014s] (157/196) contextra-vector::integration proptest_distance_quantize::prop_dimension_mismatch_returns_err
        PASS [   0.181s] (158/196) contextra-vector::integration overflow_guard::prop_accepted_vectors_yield_finite_distances
        PASS [   0.021s] (159/196) contextra-vector::integration proptest_distance_quantize::prop_euclidean_non_negative
        PASS [   0.016s] (160/196) contextra-vector::integration proptest_distance_quantize::prop_sq8_quantize_dequantize_roundtrip
        PASS [   0.014s] (161/196) contextra-vector::integration proptest_distance_quantize::test_compute_distance_with_extreme_values_no_panic
        PASS [   0.013s] (162/196) contextra-vector::integration proptest_distance_quantize::test_cosine_zero_vector_is_handled
        PASS [   0.014s] (163/196) contextra-vector::integration registration_gate::every_test_file_is_registered
        PASS [   0.014s] (164/196) contextra-vector::integration registration_gate::feature_gated_test_files_are_rejected
        PASS [   0.016s] (165/196) contextra-vector::integration registration_gate::pub_fn_and_file_budget
        PASS [   0.029s] (166/196) contextra-vector::integration simd_numerical_audit::test_extreme_and_special_values
        PASS [   0.015s] (167/196) contextra-vector::integration simd_numerical_audit::test_simd_vs_scalar_vs_f64_all_metrics
        PASS [   0.062s] (168/196) contextra-vector::integration simd_numerical_audit::prop_simd_vs_f64_parity_random_vectors
        PASS [   0.013s] (169/196) contextra-vector::integration sq8_bias_calibration::test_sq8_bias_calibration_and_persistence
        PASS [   0.017s] (170/196) contextra-vector::integration sq8_error_bound_proptest::test_sq8_reconstruction_error_bound_proptest
        PASS [   0.013s] (171/196) contextra-vector::reader_writer covered_is_prefix_semantics
        PASS [   0.013s] (172/196) contextra-vector::reader_writer freeze_skips_g1_and_from_frozen_restores_without_rebuild
        PASS [   0.013s] (173/196) contextra-vector::reader_writer insert_returns_tail_full_at_limit
        PASS [   0.013s] (174/196) contextra-vector::reader_writer reader_and_writer_are_send_sync
        PASS [   0.153s] (175/196) contextra-vector::reader_writer calibrate_ef_publishes_certificate_and_holds_recall
        PASS [   0.032s] (176/196) contextra-vector::reader_writer recommended_ef_without_certificate_is_floor
        PASS [   0.030s] (177/196) contextra-vector::reader_writer search_rejects_invalid_requests_on_every_path
        PASS [   0.035s] (178/196) contextra-vector::reader_writer search_takes_shared_ref
        PASS [   0.333s] (179/196) contextra-vector::reader_writer readers_see_complete_published_prefix_under_concurrent_writes
        PASS [   0.013s] (180/196) contextra-vector::reader_writer tail_limit_does_not_apply_below_flat_threshold
        PASS [   0.013s] (181/196) contextra-vector::reader_writer unpublished_inserts_are_invisible_to_readers
        PASS [   0.192s] (182/196) contextra-vector::recall_gate recall_fixture_flat_ge_095
        PASS [   0.462s] (183/196) contextra-vector::reader_writer standard_flat_schwelle_ist_ein_byte_budget
        PASS [   5.458s] (184/196) contextra-vector::acorn_filter filtered_fallback_on_underfill_is_exact
        PASS [   0.617s] (185/196) contextra-vector::retire deletion_ghost_pointer_proptest

# [THERMAL] Pause bei 86.2 C >= 85.0 C
        PASS [   7.322s] (186/196) contextra-vector::retire facade_delete_does_not_rebuild_inline

# [THERMAL] Fortgesetzt bei 76.6 C nach 6 s
        PASS [   7.366s] (187/196) contextra-vector::retire recall_after_20pct_delete_ge_095
        PASS [  13.138s] (188/196) contextra-vector::acorn_filter acorn_path_used_above_threshold
        PASS [  13.253s] (189/196) contextra-vector::acorn_filter filtered_5pct_recall_ge_095
        PASS [   0.144s] (190/196) contextra-vector::retire unpublished_retire_does_not_change_reader_results
        PASS [  11.606s] (191/196) contextra-vector::hnsw_recall_probe ef_below_two_k_is_raised_to_two_k
        PASS [   0.945s] (192/196) contextra-vector::retire retire_never_blocks_for_rebuild
        PASS [   1.530s] (193/196) contextra-vector::retire retire_deterministic_across_runs
        PASS [  24.662s] (194/196) contextra-vector::hnsw_recall_probe d43_recall_clustered_10k_ef64
        PASS [  21.807s] (195/196) contextra-vector::recall_gate recall_fixture_hnsw_and_after_20pct_delete_ge_095
        SLOW [> 60.000s] (───────) contextra-vector::hnsw_recall_probe recall_30k_random_at_recommended_ef
        SLOW [>120.000s] (───────) contextra-vector::hnsw_recall_probe recall_30k_random_at_recommended_ef
        FAIL [ 160.705s] (196/196) contextra-vector::hnsw_recall_probe recall_30k_random_at_recommended_ef
  stdout ───

    running 1 test
    test recall_30k_random_at_recommended_ef has been running for over 60 seconds
    n=30000 clustered=false filter=false ef=10 recall@10=0.164
    n=30000 clustered=false filter=false ef=200 recall@10=0.770
    n=30000 clustered=false filter=false ef=400 recall@10=0.910
    n=30000 clustered=false filter=false ef=800 recall@10=0.981
    n=30000 clustered=false filter=false ef=1600 recall@10=0.998
    test recall_30k_random_at_recommended_ef ... FAILED

    failures:

    failures:
        recall_30k_random_at_recommended_ef

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 3 filtered out; finished in 160.69s

  stderr ───

    thread 'recall_30k_random_at_recommended_ef' panicked at crates/contextra-vector/tests/hnsw_recall_probe.rs:141:5:
    Recall@10 0 < 0,90
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

────────────
     Summary [ 163.317s] 196 tests run: 195 passed, 1 failed, 1 skipped
        FAIL [ 160.705s] (196/196) contextra-vector::hnsw_recall_probe recall_30k_random_at_recommended_ef
error: test run failed
```

## `stress__vector__t1_2` - FAIL

196 Tests (t1#2), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build]

```
        PASS [   0.010s] ( 28/196) contextra-vector hnsw::tests::test_far_slot_rejected_before_mutation
        PASS [   0.028s] ( 29/196) contextra-vector hnsw::tests::test_filtered_search_resolves_mmap_and_ram_candidates
        PASS [   0.010s] ( 30/196) contextra-vector hnsw::tests::test_hnsw_config_builder_and_validation
        PASS [   0.010s] ( 31/196) contextra-vector hnsw::tests::test_hnsw_rebuild_exponential_backoff_and_alarm
        PASS [   0.010s] ( 32/196) contextra-vector hnsw::tests::test_hnsw_rebuild_metrics_duration
        PASS [   0.023s] ( 33/196) contextra-vector hnsw::tests::test_hnsw_topology_and_search_determinism
        PASS [   0.010s] ( 34/196) contextra-vector hnsw::tests::test_insert_and_search
        PASS [   0.010s] ( 35/196) contextra-vector hnsw::tests::test_insert_surfaces_arena_slot_mismatch_without_appending
        PASS [   0.021s] ( 36/196) contextra-vector hnsw::tests::test_insert_traversal_does_not_relock_while_writer_waits
        PASS [   0.010s] ( 37/196) contextra-vector hnsw::tests::test_invalid_config_error
        PASS [   2.012s] ( 38/196) contextra-vector hnsw::tests::test_rebuild_cannot_renumber_nodes_during_search
        PASS [   0.028s] ( 39/196) contextra-vector hnsw::tests::test_search_does_not_relock_mmap_while_writer_waits
        PASS [   0.010s] ( 40/196) contextra-vector hnsw::tests::test_try_new_invalid_config_fails_immediately
        PASS [   0.009s] ( 41/196) contextra-vector persistence::cache::tests::budget_null_und_uebergrosse_bloecke_werden_nicht_gehalten
        PASS [   0.010s] ( 42/196) contextra-vector persistence::cache::tests::budget_wird_nie_ueberschritten
        PASS [   0.010s] ( 43/196) contextra-vector persistence::cache::tests::einmaliger_scan_verdraengt_heisse_bloecke_nicht
        PASS [   0.010s] ( 44/196) contextra-vector persistence::cache::tests::ghost_treffer_fuehrt_nach_main
        PASS [   0.010s] ( 45/196) contextra-vector persistence::cache::tests::ladefehler_wird_weitergereicht_und_nicht_gespeichert
        PASS [   0.856s] ( 46/196) contextra-vector persistence::tests::lesepfade_sind_bitgleich
        PASS [   0.010s] ( 47/196) contextra-vector persistence::tests::test_get_connections_rejects_absurd_length_field
        PASS [   0.010s] ( 48/196) contextra-vector persistence::tests::test_get_connections_rejects_out_of_bounds_offset
        PASS [   0.010s] ( 49/196) contextra-vector persistence::tests::test_get_vector_rejects_out_of_bounds_offset
        PASS [   0.010s] ( 50/196) contextra-vector persistence::tests::test_hnsw_header_roundtrip_and_errors
        PASS [   0.023s] ( 51/196) contextra-vector persistence::tests::test_mmap_index_boundary_checks
        PASS [   0.010s] ( 52/196) contextra-vector persistence::tests::test_mmap_index_error_paths
        PASS [   0.033s] ( 53/196) contextra-vector persistence::tests::test_mmap_save_load_search
        PASS [   0.010s] ( 54/196) contextra-vector persistence::tests::test_node_record_roundtrip_and_errors
        PASS [   0.010s] ( 55/196) contextra-vector persistence::tests::test_open_rejects_invalid_magic
        PASS [   0.010s] ( 56/196) contextra-vector persistence::tests::test_open_rejects_truncated_header
        PASS [   0.010s] ( 57/196) contextra-vector persistence::tests::test_open_rejects_unsupported_version
        PASS [   0.012s] ( 58/196) contextra-vector persistence::tests::test_v1_legacy_migration_load_degraded_fallback
        PASS [   0.042s] ( 59/196) contextra-vector persistence::tests::test_v2_save_load_roundtrip_preserves_per_dim_calibration
        PASS [   0.010s] ( 60/196) contextra-vector persistence::tests::test_verify_v3_trailer_rejects_corrupt_inputs
        PASS [   0.010s] ( 61/196) contextra-vector quantize::quantize_validation_tests::test_drift_ratio_accumulation_and_pure_calculate_vector_drift
        PASS [   0.010s] ( 62/196) contextra-vector quantize::quantize_validation_tests::test_sq8_theoretical_error_bound_property
        PASS [   0.010s] ( 63/196) contextra-vector quantize::quantize_validation_tests::test_try_train_with_infinity_returns_invalid_input
        PASS [   0.010s] ( 64/196) contextra-vector quantize::quantize_validation_tests::test_try_train_with_nan_returns_invalid_input
        PASS [   0.010s] ( 65/196) contextra-vector quantize::tests::test_asymmetric_symmetric_distance_metrics
        PASS [   0.010s] ( 66/196) contextra-vector quantize::tests::test_check_drift
        PASS [   0.010s] ( 67/196) contextra-vector quantize::tests::test_corrupted_quantizer_returns_err_no_panic
        PASS [   0.010s] ( 68/196) contextra-vector quantize::tests::test_dist_dimension_mismatch_returns_error
        PASS [   0.010s] ( 69/196) contextra-vector quantize::tests::test_per_dim_better_recall_than_global
        PASS [   0.010s] ( 70/196) contextra-vector quantize::tests::test_percentile_clipping_in_try_train
        PASS [   0.010s] ( 71/196) contextra-vector quantize::tests::test_percentile_clipping_outlier_recall_improvement
        PASS [   0.037s] ( 72/196) contextra-vector quantize::tests::test_prop_per_dim_mse_le_global_mse
        PASS [   0.010s] ( 73/196) contextra-vector quantize::tests::test_quantize_clamping_and_drift_counting
        PASS [   0.010s] ( 74/196) contextra-vector quantize::tests::test_quantize_dequantize_roundtrip
        PASS [   0.016s] ( 75/196) contextra-vector quantize::tests::test_quantized_search_no_panic
        PASS [   0.010s] ( 76/196) contextra-vector quantize::tests::test_quantizer_try_train_guards
        PASS [   0.010s] ( 77/196) contextra-vector quantize::tests::test_serde_roundtrip
        PASS [   0.010s] ( 78/196) contextra-vector quantize::tests::test_train_empty_batch
        PASS [   0.010s] ( 79/196) contextra-vector stop::tests::abbruch_bleibt_gesetzt
        PASS [   0.010s] ( 80/196) contextra-vector stop::tests::ohne_pruefung_nie_abbruch
        PASS [   0.010s] ( 81/196) contextra-vector stop::tests::prueft_nur_alle_stride_kandidaten
        PASS [   0.009s] ( 82/196) contextra-vector types::rng_golden_tests::layer_rng_folge_unveraendert
        PASS [   4.396s] ( 83/196) contextra-vector::acorn_filter acorn_path_used_above_threshold
        PASS [   4.337s] ( 84/196) contextra-vector::acorn_filter filtered_5pct_recall_ge_095
        PASS [   3.517s] ( 85/196) contextra-vector::acorn_filter filtered_fallback_on_underfill_is_exact
        PASS [   0.011s] ( 86/196) contextra-vector::build_job build_abort_keeps_old_graph
        PASS [   0.060s] ( 87/196) contextra-vector::build_job build_job_deterministic_for_seed
        PASS [   0.012s] ( 88/196) contextra-vector::build_job build_job_publishes_without_blocking_insert
        PASS [   0.010s] ( 89/196) contextra-vector::build_job plan_build_triggers_on_half_tail
        PASS [   0.011s] ( 90/196) contextra-vector::build_job retire_during_build_is_applied_on_publish
        PASS [   0.012s] ( 91/196) contextra-vector::build_job stale_build_is_rejected
        PASS [   0.176s] ( 92/196) contextra-vector::compact_zeroize compact_into_keeps_all_vectors_beyond_tail_limit
        PASS [   0.010s] ( 93/196) contextra-vector::compact_zeroize compact_into_rejects_non_injective_mapping
        PASS [   0.012s] ( 94/196) contextra-vector::compact_zeroize compact_into_removes_all_copies
        PASS [   0.035s] ( 95/196) contextra-vector::compact_zeroize scanner_positive_control_hits
        PASS [   0.010s] ( 96/196) contextra-vector::concurrency_quantizer_test test_quantizer_concurrent_sharing
        PASS [   0.204s] ( 97/196) contextra-vector::deadline_stop flat_bricht_ab_und_prueft_nach_fester_kandidatenzahl
        PASS [   0.914s] ( 98/196) contextra-vector::deadline_stop hnsw_bricht_bei_frist_ab_und_liefert_teilergebnis
        PASS [   0.117s] ( 99/196) contextra-vector::deadline_stop ohne_abbruch_vollstaendig_und_deterministisch
        PASS [   0.012s] (100/196) contextra-vector::differential_prop diff_reader_vs_naive_reference
        PASS [   0.091s] (101/196) contextra-vector::differential_prop prop_hits_subset_of_allowed_all_paths
        PASS [   0.063s] (102/196) contextra-vector::differential_prop t18_flat_to_hnsw_transition_under_load
        PASS [   0.032s] (103/196) contextra-vector::flat_alloc flat_search_zero_alloc_steady_state
        PASS [   1.458s] (104/196) contextra-vector::flat_recall filtered_1pct_recall
        PASS [   0.117s] (105/196) contextra-vector::flat_recall flat_exact_recall_is_one
        PASS [   0.160s] (106/196) contextra-vector::flat_recall flat_recall_offset_unnormalized
        PASS [   0.612s] (107/196) contextra-vector::flat_recall recall_after_20pct_delete_ge_095
        PASS [   0.056s] (108/196) contextra-vector::flat_recall restart_without_rebuild
        PASS [   0.010s] (109/196) contextra-vector::flat_recall search_does_not_copy_seq_log
        PASS [   0.010s] (110/196) contextra-vector::flat_recall tail_is_searched_before_hnsw_covers
        PASS [   0.282s] (111/196) contextra-vector::hnsw_alloc hnsw_search_zero_alloc_steady_state
        PASS [  14.963s] (112/196) contextra-vector::hnsw_recall_probe d43_recall_clustered_10k_ef64
        PASS [   3.227s] (113/196) contextra-vector::hnsw_recall_probe ef_below_two_k_is_raised_to_two_k
        SLOW [> 60.000s] (───────) contextra-vector::hnsw_recall_probe recall_30k_random_at_recommended_ef
        SLOW [>120.000s] (───────) contextra-vector::hnsw_recall_probe recall_30k_random_at_recommended_ef
        FAIL [ 150.893s] (114/196) contextra-vector::hnsw_recall_probe recall_30k_random_at_recommended_ef
  stdout ───

    running 1 test
    test recall_30k_random_at_recommended_ef has been running for over 60 seconds
    n=30000 clustered=false filter=false ef=10 recall@10=0.164
    n=30000 clustered=false filter=false ef=200 recall@10=0.770
    n=30000 clustered=false filter=false ef=400 recall@10=0.910
    n=30000 clustered=false filter=false ef=800 recall@10=0.981
    n=30000 clustered=false filter=false ef=1600 recall@10=0.998
    test recall_30k_random_at_recommended_ef ... FAILED

    failures:

    failures:
        recall_30k_random_at_recommended_ef

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 3 filtered out; finished in 150.88s

  stderr ───

    thread 'recall_30k_random_at_recommended_ef' panicked at crates/contextra-vector/tests/hnsw_recall_probe.rs:141:5:
    Recall@10 0 < 0,90
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.010s] (115/196) contextra-vector::integration acorn_naive_recall::test_gamma_edge_budget_edge_cases
        PASS [   0.010s] (116/196) contextra-vector::integration acorn_naive_recall::test_gamma_edge_budget_monotonicity
        PASS [   0.010s] (117/196) contextra-vector::integration acorn_naive_recall::test_naive_reference_top_k_with_equality_predicate
        PASS [   0.009s] (118/196) contextra-vector::integration campaign_j41_vector::test_j41_docid_u128_truncation_oracle
        PASS [   0.009s] (119/196) contextra-vector::integration campaign_j41_vector::test_j41_neighbor_count_u8_truncation_oracle
        PASS [   0.060s] (120/196) contextra-vector::integration distance_determinism::test_cosine_determinism
        PASS [   0.059s] (121/196) contextra-vector::integration distance_determinism::test_dot_product_determinism
        PASS [   0.060s] (122/196) contextra-vector::integration distance_determinism::test_euclidean_determinism
        PASS [   0.010s] (123/196) contextra-vector::integration distance_determinism_test::test_distance_bit_determinism_repetitions
        PASS [   0.014s] (124/196) contextra-vector::integration durable_gate::raw_durability_calls_only_in_durable_rs
        PASS [   0.430s] (125/196) contextra-vector::integration finite_validation_edge_cases::bad_value_at_every_position_is_rejected
        PASS [   0.010s] (126/196) contextra-vector::integration finite_validation_edge_cases::clean_vectors_pass_for_all_lengths_and_alignments
        PASS [   0.010s] (127/196) contextra-vector::integration finite_validation_edge_cases::compute_distance_rejects_bad_input_in_either_argument
        PASS [   0.010s] (128/196) contextra-vector::integration finite_validation_edge_cases::empty_slice_is_valid
        PASS [   0.009s] (129/196) contextra-vector::integration finite_validation_edge_cases::error_text_is_unchanged
        PASS [   0.010s] (130/196) contextra-vector::integration golden_distance_oracle::test_bytes_kernel_equivalence_golden_table
        PASS [   0.010s] (131/196) contextra-vector::integration golden_distance_oracle::test_fault_and_edge_cases
        PASS [   0.009s] (132/196) contextra-vector::integration golden_distance_oracle::test_golden_table_values
        PASS [   0.010s] (133/196) contextra-vector::integration mmap_malformed_data_test::test_mmap_connection_len_overflow_returns_err
        PASS [   0.010s] (134/196) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_empty_file_returns_error
        PASS [   0.011s] (135/196) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_exact_file_sizes_no_panic
        PASS [   0.010s] (136/196) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_huge_node_count_no_panic
        PASS [   0.010s] (137/196) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_truncated_file_returns_error
        PASS [   0.010s] (138/196) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_wrong_magic_returns_error
        PASS [   0.010s] (139/196) contextra-vector::integration mmap_malformed_data_test::test_try_from_bytes_empty_slice_returns_error
        PASS [   0.010s] (140/196) contextra-vector::integration mmap_malformed_data_test::test_try_from_bytes_truncated_header_returns_error
        PASS [   0.010s] (141/196) contextra-vector::integration mmap_malformed_data_test::test_try_from_bytes_wrong_magic_returns_error
        PASS [   0.009s] (142/196) contextra-vector::integration mmap_malformed_data_test::test_try_from_bytes_wrong_version_returns_error
        PASS [   0.010s] (143/196) contextra-vector::integration mmap_open_mode_test::calibration_beyond_payload_is_section_bounds
        PASS [   0.010s] (144/196) contextra-vector::integration mmap_open_mode_test::connections_before_node_region_end_is_offset_order
        PASS [   0.011s] (145/196) contextra-vector::integration mmap_open_mode_test::fast_skips_full_checksum_full_and_verify_integrity_detect_it
        PASS [   0.010s] (146/196) contextra-vector::integration mmap_open_mode_test::fast_still_detects_missing_trailer
        PASS [   0.010s] (147/196) contextra-vector::integration mmap_open_mode_test::node_region_beyond_payload_is_section_bounds
        PASS [   0.010s] (148/196) contextra-vector::integration mmap_open_mode_test::nodes_offset_inside_header_is_header_size
        PASS [   0.010s] (149/196) contextra-vector::integration mmap_open_mode_test::v2_pre_bias_layout_does_not_read_node_bytes_as_bias
        PASS [   0.010s] (150/196) contextra-vector::integration mmap_open_mode_test::v3_file_shorter_than_its_header_is_truncated_header
        PASS [   0.011s] (151/196) contextra-vector::integration mmap_open_mode_test::valid_v4_opens_in_both_modes
        PASS [   0.009s] (152/196) contextra-vector::integration nan_validation_test::test_nan_infinity_strict_rejection
        PASS [   0.010s] (153/196) contextra-vector::integration overflow_guard::cosine_lehnt_nullvektor_ab
        PASS [   0.009s] (154/196) contextra-vector::integration overflow_guard::failed_overwrite_leaves_slot_unchanged
        PASS [   0.010s] (155/196) contextra-vector::integration overflow_guard::insert_rejects_overflowing_values
        PASS [   0.132s] (156/196) contextra-vector::integration overflow_guard::prop_accepted_vectors_yield_finite_distances
        PASS [   0.029s] (157/196) contextra-vector::integration overflow_guard::query_rejects_overflowing_values_flat_and_graph
        PASS [   0.010s] (158/196) contextra-vector::integration overflow_guard::rejected_first_insert_does_not_fix_dimension
        PASS [   0.012s] (159/196) contextra-vector::integration pread_path_test::entfernte_datei_bleibt_ueber_den_deskriptor_lesbar
        PASS [   0.011s] (160/196) contextra-vector::integration pread_path_test::kleines_budget_wird_eingehalten
        PASS [   0.011s] (161/196) contextra-vector::integration pread_path_test::standard_open_liest_per_pread_im_budget
        PASS [   0.010s] (162/196) contextra-vector::integration pread_path_test::trunkierung_nach_dem_oeffnen_ist_ein_fehler_kein_sigbus
        PASS [   0.013s] (163/196) contextra-vector::integration proptest_distance_quantize::prop_cosine_self_distance_is_zero
        PASS [   0.010s] (164/196) contextra-vector::integration proptest_distance_quantize::prop_dimension_mismatch_returns_err
        PASS [   0.015s] (165/196) contextra-vector::integration proptest_distance_quantize::prop_euclidean_non_negative
        PASS [   0.012s] (166/196) contextra-vector::integration proptest_distance_quantize::prop_sq8_quantize_dequantize_roundtrip
        PASS [   0.010s] (167/196) contextra-vector::integration proptest_distance_quantize::test_compute_distance_with_extreme_values_no_panic
        PASS [   0.009s] (168/196) contextra-vector::integration proptest_distance_quantize::test_cosine_zero_vector_is_handled
        PASS [   0.010s] (169/196) contextra-vector::integration registration_gate::every_test_file_is_registered
        PASS [   0.010s] (170/196) contextra-vector::integration registration_gate::feature_gated_test_files_are_rejected
        PASS [   0.011s] (171/196) contextra-vector::integration registration_gate::pub_fn_and_file_budget
        PASS [   0.034s] (172/196) contextra-vector::integration simd_numerical_audit::prop_simd_vs_f64_parity_random_vectors
        PASS [   0.009s] (173/196) contextra-vector::integration simd_numerical_audit::test_extreme_and_special_values
        PASS [   0.010s] (174/196) contextra-vector::integration simd_numerical_audit::test_simd_vs_scalar_vs_f64_all_metrics
        PASS [   0.010s] (175/196) contextra-vector::integration sq8_bias_calibration::test_sq8_bias_calibration_and_persistence
        PASS [   0.011s] (176/196) contextra-vector::integration sq8_error_bound_proptest::test_sq8_reconstruction_error_bound_proptest
        PASS [   0.098s] (177/196) contextra-vector::reader_writer calibrate_ef_publishes_certificate_and_holds_recall
        PASS [   0.010s] (178/196) contextra-vector::reader_writer covered_is_prefix_semantics
        PASS [   0.009s] (179/196) contextra-vector::reader_writer freeze_skips_g1_and_from_frozen_restores_without_rebuild
        PASS [   0.010s] (180/196) contextra-vector::reader_writer insert_returns_tail_full_at_limit
        PASS [   0.010s] (181/196) contextra-vector::reader_writer reader_and_writer_are_send_sync
        PASS [   0.091s] (182/196) contextra-vector::reader_writer readers_see_complete_published_prefix_under_concurrent_writes
        PASS [   0.010s] (183/196) contextra-vector::reader_writer recommended_ef_without_certificate_is_floor
        PASS [   0.010s] (184/196) contextra-vector::reader_writer search_rejects_invalid_requests_on_every_path
        PASS [   0.010s] (185/196) contextra-vector::reader_writer search_takes_shared_ref
        PASS [   0.230s] (186/196) contextra-vector::reader_writer standard_flat_schwelle_ist_ein_byte_budget
        PASS [   0.009s] (187/196) contextra-vector::reader_writer tail_limit_does_not_apply_below_flat_threshold
        PASS [   0.010s] (188/196) contextra-vector::reader_writer unpublished_inserts_are_invisible_to_readers
        PASS [   0.128s] (189/196) contextra-vector::recall_gate recall_fixture_flat_ge_095
        PASS [  13.791s] (190/196) contextra-vector::recall_gate recall_fixture_hnsw_and_after_20pct_delete_ge_095
        PASS [   0.412s] (191/196) contextra-vector::retire deletion_ghost_pointer_proptest
        PASS [   0.645s] (192/196) contextra-vector::retire facade_delete_does_not_rebuild_inline
        PASS [   0.661s] (193/196) contextra-vector::retire recall_after_20pct_delete_ge_095
        PASS [   1.309s] (194/196) contextra-vector::retire retire_deterministic_across_runs
        PASS [   0.667s] (195/196) contextra-vector::retire retire_never_blocks_for_rebuild
        PASS [   0.094s] (196/196) contextra-vector::retire unpublished_retire_does_not_change_reader_results
────────────
     Summary [ 212.019s] 196 tests run: 195 passed, 1 failed, 1 skipped
        FAIL [ 150.893s] (114/196) contextra-vector::hnsw_recall_probe recall_30k_random_at_recommended_ef
error: test run failed
```

## `stress__vector__t2n_3` - FAIL

196 Tests (t2n#3), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build]

```
        PASS [   0.012s] ( 28/196) contextra-vector hnsw::tests::test_hnsw_config_builder_and_validation
        PASS [   0.011s] ( 29/196) contextra-vector hnsw::tests::test_hnsw_rebuild_exponential_backoff_and_alarm
        PASS [   0.010s] ( 30/196) contextra-vector hnsw::tests::test_hnsw_rebuild_metrics_duration
        PASS [   0.036s] ( 31/196) contextra-vector hnsw::tests::test_filtered_search_resolves_mmap_and_ram_candidates
        PASS [   0.010s] ( 32/196) contextra-vector hnsw::tests::test_insert_and_search
        PASS [   0.010s] ( 33/196) contextra-vector hnsw::tests::test_insert_surfaces_arena_slot_mismatch_without_appending
        PASS [   0.023s] ( 34/196) contextra-vector hnsw::tests::test_hnsw_topology_and_search_determinism
        PASS [   0.020s] ( 35/196) contextra-vector hnsw::tests::test_insert_traversal_does_not_relock_while_writer_waits
        PASS [   0.010s] ( 36/196) contextra-vector hnsw::tests::test_invalid_config_error
        PASS [   0.010s] ( 37/196) contextra-vector hnsw::tests::test_try_new_invalid_config_fails_immediately
        PASS [   0.011s] ( 38/196) contextra-vector persistence::cache::tests::budget_null_und_uebergrosse_bloecke_werden_nicht_gehalten
        PASS [   0.022s] ( 39/196) contextra-vector hnsw::tests::test_search_does_not_relock_mmap_while_writer_waits
        PASS [   0.010s] ( 40/196) contextra-vector persistence::cache::tests::einmaliger_scan_verdraengt_heisse_bloecke_nicht
        PASS [   0.011s] ( 41/196) contextra-vector persistence::cache::tests::budget_wird_nie_ueberschritten
        PASS [   0.010s] ( 42/196) contextra-vector persistence::cache::tests::ladefehler_wird_weitergereicht_und_nicht_gespeichert
        PASS [   0.011s] ( 43/196) contextra-vector persistence::cache::tests::ghost_treffer_fuehrt_nach_main
        PASS [   0.010s] ( 44/196) contextra-vector persistence::tests::test_get_connections_rejects_absurd_length_field
        PASS [   0.011s] ( 45/196) contextra-vector persistence::tests::test_get_connections_rejects_out_of_bounds_offset
        PASS [   0.010s] ( 46/196) contextra-vector persistence::tests::test_get_vector_rejects_out_of_bounds_offset
        PASS [   0.010s] ( 47/196) contextra-vector persistence::tests::test_hnsw_header_roundtrip_and_errors
        PASS [   0.022s] ( 48/196) contextra-vector persistence::tests::test_mmap_index_boundary_checks
        PASS [   0.010s] ( 49/196) contextra-vector persistence::tests::test_mmap_index_error_paths
        PASS [   0.026s] ( 50/196) contextra-vector persistence::tests::test_mmap_save_load_search
        PASS [   0.010s] ( 51/196) contextra-vector persistence::tests::test_node_record_roundtrip_and_errors
        PASS [   0.010s] ( 52/196) contextra-vector persistence::tests::test_open_rejects_invalid_magic
        PASS [   0.010s] ( 53/196) contextra-vector persistence::tests::test_open_rejects_truncated_header
        PASS [   0.010s] ( 54/196) contextra-vector persistence::tests::test_open_rejects_unsupported_version
        PASS [   0.010s] ( 55/196) contextra-vector persistence::tests::test_v1_legacy_migration_load_degraded_fallback
        PASS [   0.044s] ( 56/196) contextra-vector persistence::tests::test_v2_save_load_roundtrip_preserves_per_dim_calibration
        PASS [   0.010s] ( 57/196) contextra-vector persistence::tests::test_verify_v3_trailer_rejects_corrupt_inputs
        PASS [   0.011s] ( 58/196) contextra-vector quantize::quantize_validation_tests::test_drift_ratio_accumulation_and_pure_calculate_vector_drift
        PASS [   0.011s] ( 59/196) contextra-vector quantize::quantize_validation_tests::test_sq8_theoretical_error_bound_property
        PASS [   0.011s] ( 60/196) contextra-vector quantize::quantize_validation_tests::test_try_train_with_infinity_returns_invalid_input
        PASS [   0.012s] ( 61/196) contextra-vector quantize::quantize_validation_tests::test_try_train_with_nan_returns_invalid_input
        PASS [   0.010s] ( 62/196) contextra-vector quantize::tests::test_asymmetric_symmetric_distance_metrics
        PASS [   0.011s] ( 63/196) contextra-vector quantize::tests::test_check_drift
        PASS [   0.012s] ( 64/196) contextra-vector quantize::tests::test_corrupted_quantizer_returns_err_no_panic
        PASS [   0.011s] ( 65/196) contextra-vector quantize::tests::test_dist_dimension_mismatch_returns_error
        PASS [   0.010s] ( 66/196) contextra-vector quantize::tests::test_per_dim_better_recall_than_global
        PASS [   0.010s] ( 67/196) contextra-vector quantize::tests::test_percentile_clipping_in_try_train
        PASS [   0.010s] ( 68/196) contextra-vector quantize::tests::test_percentile_clipping_outlier_recall_improvement
        PASS [   0.037s] ( 69/196) contextra-vector quantize::tests::test_prop_per_dim_mse_le_global_mse
        PASS [   0.010s] ( 70/196) contextra-vector quantize::tests::test_quantize_clamping_and_drift_counting
        PASS [   0.010s] ( 71/196) contextra-vector quantize::tests::test_quantize_dequantize_roundtrip
        PASS [   0.016s] ( 72/196) contextra-vector quantize::tests::test_quantized_search_no_panic
        PASS [   0.010s] ( 73/196) contextra-vector quantize::tests::test_quantizer_try_train_guards
        PASS [   0.010s] ( 74/196) contextra-vector quantize::tests::test_serde_roundtrip
        PASS [   0.010s] ( 75/196) contextra-vector quantize::tests::test_train_empty_batch
        PASS [   0.010s] ( 76/196) contextra-vector stop::tests::abbruch_bleibt_gesetzt
        PASS [   0.010s] ( 77/196) contextra-vector stop::tests::ohne_pruefung_nie_abbruch
        PASS [   0.010s] ( 78/196) contextra-vector stop::tests::prueft_nur_alle_stride_kandidaten
        PASS [   0.010s] ( 79/196) contextra-vector types::rng_golden_tests::layer_rng_folge_unveraendert
        PASS [   0.796s] ( 80/196) contextra-vector persistence::tests::lesepfade_sind_bitgleich
        PASS [   2.012s] ( 81/196) contextra-vector hnsw::tests::test_rebuild_cannot_renumber_nodes_during_search
        PASS [   2.661s] ( 82/196) contextra-vector hnsw::tests::filtered_sq8_recall_within_f32_minus_0005
        PASS [   0.011s] ( 83/196) contextra-vector::build_job build_abort_keeps_old_graph
        PASS [   0.062s] ( 84/196) contextra-vector::build_job build_job_deterministic_for_seed
        PASS [   0.012s] ( 85/196) contextra-vector::build_job build_job_publishes_without_blocking_insert
        PASS [   0.010s] ( 86/196) contextra-vector::build_job plan_build_triggers_on_half_tail
        PASS [   0.011s] ( 87/196) contextra-vector::build_job retire_during_build_is_applied_on_publish
        PASS [   0.012s] ( 88/196) contextra-vector::build_job stale_build_is_rejected
        PASS [   0.193s] ( 89/196) contextra-vector::compact_zeroize compact_into_keeps_all_vectors_beyond_tail_limit
        PASS [   0.010s] ( 90/196) contextra-vector::compact_zeroize compact_into_rejects_non_injective_mapping
        PASS [   0.012s] ( 91/196) contextra-vector::compact_zeroize compact_into_removes_all_copies
        PASS [   0.030s] ( 92/196) contextra-vector::compact_zeroize scanner_positive_control_hits
        PASS [   0.011s] ( 93/196) contextra-vector::concurrency_quantizer_test test_quantizer_concurrent_sharing
        PASS [   0.207s] ( 94/196) contextra-vector::deadline_stop flat_bricht_ab_und_prueft_nach_fester_kandidatenzahl
        PASS [   0.957s] ( 95/196) contextra-vector::deadline_stop hnsw_bricht_bei_frist_ab_und_liefert_teilergebnis
        PASS [   0.121s] ( 96/196) contextra-vector::deadline_stop ohne_abbruch_vollstaendig_und_deterministisch
        PASS [   0.012s] ( 97/196) contextra-vector::differential_prop diff_reader_vs_naive_reference
        PASS [   0.082s] ( 98/196) contextra-vector::differential_prop prop_hits_subset_of_allowed_all_paths
        PASS [   0.070s] ( 99/196) contextra-vector::differential_prop t18_flat_to_hnsw_transition_under_load
        PASS [   0.035s] (100/196) contextra-vector::flat_alloc flat_search_zero_alloc_steady_state
        PASS [   4.505s] (101/196) contextra-vector::acorn_filter acorn_path_used_above_threshold
        PASS [   0.119s] (102/196) contextra-vector::flat_recall flat_exact_recall_is_one
        PASS [   0.162s] (103/196) contextra-vector::flat_recall flat_recall_offset_unnormalized
        PASS [   4.548s] (104/196) contextra-vector::acorn_filter filtered_5pct_recall_ge_095
        PASS [   0.055s] (105/196) contextra-vector::flat_recall restart_without_rebuild
        PASS [   0.010s] (106/196) contextra-vector::flat_recall search_does_not_copy_seq_log
        PASS [   0.010s] (107/196) contextra-vector::flat_recall tail_is_searched_before_hnsw_covers
        PASS [   3.711s] (108/196) contextra-vector::acorn_filter filtered_fallback_on_underfill_is_exact
        PASS [   0.286s] (109/196) contextra-vector::hnsw_alloc hnsw_search_zero_alloc_steady_state
        PASS [   1.491s] (110/196) contextra-vector::flat_recall filtered_1pct_recall
        PASS [   0.616s] (111/196) contextra-vector::flat_recall recall_after_20pct_delete_ge_095
        PASS [   0.010s] (112/196) contextra-vector::integration acorn_naive_recall::test_gamma_edge_budget_edge_cases
        PASS [   0.010s] (113/196) contextra-vector::integration acorn_naive_recall::test_gamma_edge_budget_monotonicity
        PASS [   0.010s] (114/196) contextra-vector::integration acorn_naive_recall::test_naive_reference_top_k_with_equality_predicate
        PASS [   0.010s] (115/196) contextra-vector::integration campaign_j41_vector::test_j41_docid_u128_truncation_oracle
        PASS [   0.010s] (116/196) contextra-vector::integration campaign_j41_vector::test_j41_neighbor_count_u8_truncation_oracle
        PASS [   0.062s] (117/196) contextra-vector::integration distance_determinism::test_cosine_determinism
        PASS [   0.058s] (118/196) contextra-vector::integration distance_determinism::test_dot_product_determinism
        PASS [   0.060s] (119/196) contextra-vector::integration distance_determinism::test_euclidean_determinism
        PASS [   0.010s] (120/196) contextra-vector::integration distance_determinism_test::test_distance_bit_determinism_repetitions
        PASS [   0.014s] (121/196) contextra-vector::integration durable_gate::raw_durability_calls_only_in_durable_rs
        PASS [   0.428s] (122/196) contextra-vector::integration finite_validation_edge_cases::bad_value_at_every_position_is_rejected
        PASS [   0.010s] (123/196) contextra-vector::integration finite_validation_edge_cases::clean_vectors_pass_for_all_lengths_and_alignments
        PASS [   0.010s] (124/196) contextra-vector::integration finite_validation_edge_cases::compute_distance_rejects_bad_input_in_either_argument
        PASS [   0.010s] (125/196) contextra-vector::integration finite_validation_edge_cases::empty_slice_is_valid
        PASS [   0.010s] (126/196) contextra-vector::integration finite_validation_edge_cases::error_text_is_unchanged
        PASS [   0.010s] (127/196) contextra-vector::integration golden_distance_oracle::test_bytes_kernel_equivalence_golden_table
        PASS [   0.010s] (128/196) contextra-vector::integration golden_distance_oracle::test_fault_and_edge_cases
        PASS [   0.010s] (129/196) contextra-vector::integration golden_distance_oracle::test_golden_table_values
        PASS [   0.011s] (130/196) contextra-vector::integration mmap_malformed_data_test::test_mmap_connection_len_overflow_returns_err
        PASS [   0.010s] (131/196) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_empty_file_returns_error
        PASS [   0.011s] (132/196) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_exact_file_sizes_no_panic
        PASS [   0.010s] (133/196) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_huge_node_count_no_panic
        PASS [   0.010s] (134/196) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_truncated_file_returns_error
        PASS [   0.011s] (135/196) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_wrong_magic_returns_error
        PASS [   0.010s] (136/196) contextra-vector::integration mmap_malformed_data_test::test_try_from_bytes_empty_slice_returns_error
        PASS [   0.010s] (137/196) contextra-vector::integration mmap_malformed_data_test::test_try_from_bytes_truncated_header_returns_error
        PASS [   0.010s] (138/196) contextra-vector::integration mmap_malformed_data_test::test_try_from_bytes_wrong_magic_returns_error
        PASS [   0.011s] (139/196) contextra-vector::integration mmap_malformed_data_test::test_try_from_bytes_wrong_version_returns_error
        PASS [   0.013s] (140/196) contextra-vector::integration mmap_open_mode_test::calibration_beyond_payload_is_section_bounds
        PASS [   0.013s] (141/196) contextra-vector::integration mmap_open_mode_test::connections_before_node_region_end_is_offset_order
        PASS [   0.011s] (142/196) contextra-vector::integration mmap_open_mode_test::fast_skips_full_checksum_full_and_verify_integrity_detect_it
        PASS [   0.011s] (143/196) contextra-vector::integration mmap_open_mode_test::fast_still_detects_missing_trailer
        PASS [   0.011s] (144/196) contextra-vector::integration mmap_open_mode_test::node_region_beyond_payload_is_section_bounds
        PASS [   0.011s] (145/196) contextra-vector::integration mmap_open_mode_test::nodes_offset_inside_header_is_header_size
        PASS [   0.011s] (146/196) contextra-vector::integration mmap_open_mode_test::v2_pre_bias_layout_does_not_read_node_bytes_as_bias
        PASS [   0.011s] (147/196) contextra-vector::integration mmap_open_mode_test::v3_file_shorter_than_its_header_is_truncated_header
        PASS [   0.012s] (148/196) contextra-vector::integration mmap_open_mode_test::valid_v4_opens_in_both_modes
        PASS [   0.010s] (149/196) contextra-vector::integration nan_validation_test::test_nan_infinity_strict_rejection
        PASS [   0.010s] (150/196) contextra-vector::integration overflow_guard::cosine_lehnt_nullvektor_ab
        PASS [   0.010s] (151/196) contextra-vector::integration overflow_guard::failed_overwrite_leaves_slot_unchanged
        PASS [   0.011s] (152/196) contextra-vector::integration overflow_guard::insert_rejects_overflowing_values
        PASS [   0.126s] (153/196) contextra-vector::integration overflow_guard::prop_accepted_vectors_yield_finite_distances
        PASS [   0.031s] (154/196) contextra-vector::integration overflow_guard::query_rejects_overflowing_values_flat_and_graph
        PASS [   0.011s] (155/196) contextra-vector::integration overflow_guard::rejected_first_insert_does_not_fix_dimension
        PASS [   0.013s] (156/196) contextra-vector::integration pread_path_test::entfernte_datei_bleibt_ueber_den_deskriptor_lesbar
        PASS [   0.012s] (157/196) contextra-vector::integration pread_path_test::kleines_budget_wird_eingehalten
        PASS [   0.012s] (158/196) contextra-vector::integration pread_path_test::standard_open_liest_per_pread_im_budget
        PASS [   0.011s] (159/196) contextra-vector::integration pread_path_test::trunkierung_nach_dem_oeffnen_ist_ein_fehler_kein_sigbus
        PASS [   0.013s] (160/196) contextra-vector::integration proptest_distance_quantize::prop_cosine_self_distance_is_zero
        PASS [   0.011s] (161/196) contextra-vector::integration proptest_distance_quantize::prop_dimension_mismatch_returns_err
        PASS [   0.017s] (162/196) contextra-vector::integration proptest_distance_quantize::prop_euclidean_non_negative
        PASS [   0.013s] (163/196) contextra-vector::integration proptest_distance_quantize::prop_sq8_quantize_dequantize_roundtrip
        PASS [   0.010s] (164/196) contextra-vector::integration proptest_distance_quantize::test_compute_distance_with_extreme_values_no_panic
        PASS [   0.010s] (165/196) contextra-vector::integration proptest_distance_quantize::test_cosine_zero_vector_is_handled
        PASS [   0.011s] (166/196) contextra-vector::integration registration_gate::every_test_file_is_registered
        PASS [   0.011s] (167/196) contextra-vector::integration registration_gate::feature_gated_test_files_are_rejected
        PASS [   0.012s] (168/196) contextra-vector::integration registration_gate::pub_fn_and_file_budget
        PASS [   0.035s] (169/196) contextra-vector::integration simd_numerical_audit::prop_simd_vs_f64_parity_random_vectors
        PASS [   0.010s] (170/196) contextra-vector::integration simd_numerical_audit::test_extreme_and_special_values
        PASS [   0.011s] (171/196) contextra-vector::integration simd_numerical_audit::test_simd_vs_scalar_vs_f64_all_metrics
        PASS [   0.011s] (172/196) contextra-vector::integration sq8_bias_calibration::test_sq8_bias_calibration_and_persistence
        PASS [   0.012s] (173/196) contextra-vector::integration sq8_error_bound_proptest::test_sq8_reconstruction_error_bound_proptest
        PASS [   0.101s] (174/196) contextra-vector::reader_writer calibrate_ef_publishes_certificate_and_holds_recall
        PASS [   0.010s] (175/196) contextra-vector::reader_writer covered_is_prefix_semantics
        PASS [   0.010s] (176/196) contextra-vector::reader_writer freeze_skips_g1_and_from_frozen_restores_without_rebuild
        PASS [   0.010s] (177/196) contextra-vector::reader_writer insert_returns_tail_full_at_limit
        PASS [   0.010s] (178/196) contextra-vector::reader_writer reader_and_writer_are_send_sync
        PASS [   0.088s] (179/196) contextra-vector::reader_writer readers_see_complete_published_prefix_under_concurrent_writes
        PASS [   0.010s] (180/196) contextra-vector::reader_writer recommended_ef_without_certificate_is_floor
        PASS [   0.010s] (181/196) contextra-vector::reader_writer search_rejects_invalid_requests_on_every_path
        PASS [   0.011s] (182/196) contextra-vector::reader_writer search_takes_shared_ref
        PASS [   0.233s] (183/196) contextra-vector::reader_writer standard_flat_schwelle_ist_ein_byte_budget
        PASS [   0.010s] (184/196) contextra-vector::reader_writer tail_limit_does_not_apply_below_flat_threshold
        PASS [   0.010s] (185/196) contextra-vector::reader_writer unpublished_inserts_are_invisible_to_readers
        PASS [   0.129s] (186/196) contextra-vector::recall_gate recall_fixture_flat_ge_095
        PASS [   3.540s] (187/196) contextra-vector::hnsw_recall_probe ef_below_two_k_is_raised_to_two_k
        PASS [   0.437s] (188/196) contextra-vector::retire deletion_ghost_pointer_proptest
        PASS [   0.663s] (189/196) contextra-vector::retire facade_delete_does_not_rebuild_inline
        PASS [   0.683s] (190/196) contextra-vector::retire recall_after_20pct_delete_ge_095
        PASS [   1.372s] (191/196) contextra-vector::retire retire_deterministic_across_runs
        PASS [   0.707s] (192/196) contextra-vector::retire retire_never_blocks_for_rebuild
        PASS [   0.098s] (193/196) contextra-vector::retire unpublished_retire_does_not_change_reader_results
        PASS [  16.719s] (194/196) contextra-vector::hnsw_recall_probe d43_recall_clustered_10k_ef64
        PASS [  14.762s] (195/196) contextra-vector::recall_gate recall_fixture_hnsw_and_after_20pct_delete_ge_095
        SLOW [> 60.000s] (───────) contextra-vector::hnsw_recall_probe recall_30k_random_at_recommended_ef
        SLOW [>120.000s] (───────) contextra-vector::hnsw_recall_probe recall_30k_random_at_recommended_ef
        FAIL [ 152.661s] (196/196) contextra-vector::hnsw_recall_probe recall_30k_random_at_recommended_ef
  stdout ───

    running 1 test
    test recall_30k_random_at_recommended_ef has been running for over 60 seconds
    n=30000 clustered=false filter=false ef=10 recall@10=0.164
    n=30000 clustered=false filter=false ef=200 recall@10=0.770
    n=30000 clustered=false filter=false ef=400 recall@10=0.910
    n=30000 clustered=false filter=false ef=800 recall@10=0.981
    n=30000 clustered=false filter=false ef=1600 recall@10=0.998
    test recall_30k_random_at_recommended_ef ... FAILED

    failures:

    failures:
        recall_30k_random_at_recommended_ef

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 3 filtered out; finished in 152.64s

  stderr ───

    thread 'recall_30k_random_at_recommended_ef' panicked at crates/contextra-vector/tests/hnsw_recall_probe.rs:141:5:
    Recall@10 0 < 0,90
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

────────────
     Summary [ 158.720s] 196 tests run: 195 passed, 1 failed, 1 skipped
        FAIL [ 152.661s] (196/196) contextra-vector::hnsw_recall_probe recall_30k_random_at_recommended_ef
error: test run failed
```

## `stress__vector__par_4` - FAIL

196 Tests (par#4), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build], 1 Waermepause(n): Zeitgrenzen in Tests nicht wertbar

```
        PASS [   0.014s] ( 32/196) contextra-vector hnsw::tests::test_insert_surfaces_arena_slot_mismatch_without_appending
        PASS [   0.013s] ( 33/196) contextra-vector hnsw::tests::test_invalid_config_error
        PASS [   0.013s] ( 34/196) contextra-vector hnsw::tests::test_try_new_invalid_config_fails_immediately
        PASS [   0.031s] ( 35/196) contextra-vector hnsw::tests::test_hnsw_topology_and_search_determinism
        PASS [   0.025s] ( 36/196) contextra-vector hnsw::tests::test_insert_traversal_does_not_relock_while_writer_waits
        PASS [   0.070s] ( 37/196) contextra-vector hnsw::tests::test_adaptive_search_matches_fixed_ef_top_k
        PASS [   0.014s] ( 38/196) contextra-vector persistence::cache::tests::budget_null_und_uebergrosse_bloecke_werden_nicht_gehalten
        PASS [   0.029s] ( 39/196) contextra-vector hnsw::tests::test_search_does_not_relock_mmap_while_writer_waits
        PASS [   0.015s] ( 40/196) contextra-vector persistence::cache::tests::budget_wird_nie_ueberschritten
        PASS [   0.014s] ( 41/196) contextra-vector persistence::cache::tests::ghost_treffer_fuehrt_nach_main
        PASS [   0.015s] ( 42/196) contextra-vector persistence::cache::tests::einmaliger_scan_verdraengt_heisse_bloecke_nicht
        PASS [   0.015s] ( 43/196) contextra-vector persistence::cache::tests::ladefehler_wird_weitergereicht_und_nicht_gespeichert
        PASS [   0.014s] ( 44/196) contextra-vector persistence::tests::test_get_connections_rejects_absurd_length_field
        PASS [   0.014s] ( 45/196) contextra-vector persistence::tests::test_get_connections_rejects_out_of_bounds_offset
        PASS [   0.013s] ( 46/196) contextra-vector persistence::tests::test_hnsw_header_roundtrip_and_errors
        PASS [   0.014s] ( 47/196) contextra-vector persistence::tests::test_get_vector_rejects_out_of_bounds_offset
        PASS [   0.014s] ( 48/196) contextra-vector persistence::tests::test_mmap_index_error_paths
        PASS [   0.012s] ( 49/196) contextra-vector persistence::tests::test_node_record_roundtrip_and_errors
        PASS [   0.012s] ( 50/196) contextra-vector persistence::tests::test_open_rejects_invalid_magic
        PASS [   0.025s] ( 51/196) contextra-vector persistence::tests::test_mmap_index_boundary_checks
        PASS [   0.013s] ( 52/196) contextra-vector persistence::tests::test_open_rejects_truncated_header
        PASS [   0.013s] ( 53/196) contextra-vector persistence::tests::test_v1_legacy_migration_load_degraded_fallback
        PASS [   0.013s] ( 54/196) contextra-vector persistence::tests::test_open_rejects_unsupported_version
        PASS [   0.033s] ( 55/196) contextra-vector persistence::tests::test_mmap_save_load_search
        PASS [   0.014s] ( 56/196) contextra-vector persistence::tests::test_verify_v3_trailer_rejects_corrupt_inputs
        PASS [   0.012s] ( 57/196) contextra-vector quantize::quantize_validation_tests::test_sq8_theoretical_error_bound_property
        PASS [   0.012s] ( 58/196) contextra-vector quantize::quantize_validation_tests::test_drift_ratio_accumulation_and_pure_calculate_vector_drift
        PASS [   0.013s] ( 59/196) contextra-vector quantize::quantize_validation_tests::test_try_train_with_infinity_returns_invalid_input
        PASS [   0.012s] ( 60/196) contextra-vector quantize::tests::test_check_drift
        PASS [   0.012s] ( 61/196) contextra-vector quantize::tests::test_asymmetric_symmetric_distance_metrics
        PASS [   0.012s] ( 62/196) contextra-vector quantize::quantize_validation_tests::test_try_train_with_nan_returns_invalid_input
        PASS [   0.012s] ( 63/196) contextra-vector quantize::tests::test_corrupted_quantizer_returns_err_no_panic
        PASS [   0.012s] ( 64/196) contextra-vector quantize::tests::test_dist_dimension_mismatch_returns_error
        PASS [   0.012s] ( 65/196) contextra-vector quantize::tests::test_per_dim_better_recall_than_global
        PASS [   0.012s] ( 66/196) contextra-vector quantize::tests::test_percentile_clipping_in_try_train
        PASS [   0.055s] ( 67/196) contextra-vector persistence::tests::test_v2_save_load_roundtrip_preserves_per_dim_calibration
        PASS [   0.012s] ( 68/196) contextra-vector quantize::tests::test_percentile_clipping_outlier_recall_improvement
        PASS [   0.012s] ( 69/196) contextra-vector quantize::tests::test_quantize_dequantize_roundtrip
        PASS [   0.012s] ( 70/196) contextra-vector quantize::tests::test_quantize_clamping_and_drift_counting
        PASS [   0.013s] ( 71/196) contextra-vector quantize::tests::test_quantizer_try_train_guards
        PASS [   0.012s] ( 72/196) contextra-vector quantize::tests::test_train_empty_batch
        PASS [   0.013s] ( 73/196) contextra-vector quantize::tests::test_serde_roundtrip
        PASS [   0.022s] ( 74/196) contextra-vector quantize::tests::test_quantized_search_no_panic
        PASS [   0.012s] ( 75/196) contextra-vector stop::tests::abbruch_bleibt_gesetzt
        PASS [   0.012s] ( 76/196) contextra-vector stop::tests::prueft_nur_alle_stride_kandidaten
        PASS [   0.013s] ( 77/196) contextra-vector stop::tests::ohne_pruefung_nie_abbruch
        PASS [   0.013s] ( 78/196) contextra-vector types::rng_golden_tests::layer_rng_folge_unveraendert
        PASS [   0.056s] ( 79/196) contextra-vector quantize::tests::test_prop_per_dim_mse_le_global_mse
        PASS [   0.015s] ( 80/196) contextra-vector::build_job build_abort_keeps_old_graph
        PASS [   0.013s] ( 81/196) contextra-vector::build_job build_job_publishes_without_blocking_insert
        PASS [   0.012s] ( 82/196) contextra-vector::build_job plan_build_triggers_on_half_tail
        PASS [   0.014s] ( 83/196) contextra-vector::build_job retire_during_build_is_applied_on_publish
        PASS [   0.016s] ( 84/196) contextra-vector::build_job stale_build_is_rejected
        PASS [   0.086s] ( 85/196) contextra-vector::build_job build_job_deterministic_for_seed
        PASS [   0.012s] ( 86/196) contextra-vector::compact_zeroize compact_into_rejects_non_injective_mapping
        PASS [   0.015s] ( 87/196) contextra-vector::compact_zeroize compact_into_removes_all_copies
        PASS [   0.022s] ( 88/196) contextra-vector::compact_zeroize scanner_positive_control_hits
        PASS [   0.013s] ( 89/196) contextra-vector::concurrency_quantizer_test test_quantizer_concurrent_sharing
        PASS [   0.252s] ( 90/196) contextra-vector::compact_zeroize compact_into_keeps_all_vectors_beyond_tail_limit
        PASS [   0.305s] ( 91/196) contextra-vector::deadline_stop flat_bricht_ab_und_prueft_nach_fester_kandidatenzahl
        PASS [   0.168s] ( 92/196) contextra-vector::deadline_stop ohne_abbruch_vollstaendig_und_deterministisch
        PASS [   0.016s] ( 93/196) contextra-vector::differential_prop diff_reader_vs_naive_reference
        PASS [   0.143s] ( 94/196) contextra-vector::differential_prop prop_hits_subset_of_allowed_all_paths
        PASS [   0.090s] ( 95/196) contextra-vector::differential_prop t18_flat_to_hnsw_transition_under_load
        PASS [   1.053s] ( 96/196) contextra-vector persistence::tests::lesepfade_sind_bitgleich
        PASS [   0.045s] ( 97/196) contextra-vector::flat_alloc flat_search_zero_alloc_steady_state
        PASS [   0.161s] ( 98/196) contextra-vector::flat_recall flat_exact_recall_is_one
        PASS [   0.215s] ( 99/196) contextra-vector::flat_recall flat_recall_offset_unnormalized
        PASS [   1.388s] (100/196) contextra-vector::deadline_stop hnsw_bricht_bei_frist_ab_und_liefert_teilergebnis
        PASS [   0.060s] (101/196) contextra-vector::flat_recall restart_without_rebuild
        PASS [   0.013s] (102/196) contextra-vector::flat_recall search_does_not_copy_seq_log
        PASS [   0.011s] (103/196) contextra-vector::flat_recall tail_is_searched_before_hnsw_covers
        PASS [   2.017s] (104/196) contextra-vector hnsw::tests::test_rebuild_cannot_renumber_nodes_during_search
        PASS [   0.874s] (105/196) contextra-vector::flat_recall recall_after_20pct_delete_ge_095
        PASS [   0.410s] (106/196) contextra-vector::hnsw_alloc hnsw_search_zero_alloc_steady_state
        PASS [   2.193s] (107/196) contextra-vector::flat_recall filtered_1pct_recall
        PASS [   0.028s] (108/196) contextra-vector::integration acorn_naive_recall::test_gamma_edge_budget_edge_cases
        PASS [   0.013s] (109/196) contextra-vector::integration acorn_naive_recall::test_gamma_edge_budget_monotonicity
        PASS [   0.013s] (110/196) contextra-vector::integration acorn_naive_recall::test_naive_reference_top_k_with_equality_predicate
        PASS [   0.013s] (111/196) contextra-vector::integration campaign_j41_vector::test_j41_docid_u128_truncation_oracle
        PASS [   0.013s] (112/196) contextra-vector::integration campaign_j41_vector::test_j41_neighbor_count_u8_truncation_oracle
        PASS [   0.083s] (113/196) contextra-vector::integration distance_determinism::test_cosine_determinism
        PASS [   0.083s] (114/196) contextra-vector::integration distance_determinism::test_dot_product_determinism
        PASS [   0.084s] (115/196) contextra-vector::integration distance_determinism::test_euclidean_determinism
        PASS [   0.013s] (116/196) contextra-vector::integration distance_determinism_test::test_distance_bit_determinism_repetitions
        PASS [   0.019s] (117/196) contextra-vector::integration durable_gate::raw_durability_calls_only_in_durable_rs
        PASS [   4.033s] (118/196) contextra-vector hnsw::tests::filtered_sq8_recall_within_f32_minus_0005
        PASS [   0.013s] (119/196) contextra-vector::integration finite_validation_edge_cases::clean_vectors_pass_for_all_lengths_and_alignments
        PASS [   0.013s] (120/196) contextra-vector::integration finite_validation_edge_cases::compute_distance_rejects_bad_input_in_either_argument
        PASS [   0.013s] (121/196) contextra-vector::integration finite_validation_edge_cases::empty_slice_is_valid
        PASS [   0.012s] (122/196) contextra-vector::integration finite_validation_edge_cases::error_text_is_unchanged
        PASS [   0.013s] (123/196) contextra-vector::integration golden_distance_oracle::test_bytes_kernel_equivalence_golden_table
        PASS [   0.013s] (124/196) contextra-vector::integration golden_distance_oracle::test_fault_and_edge_cases
        PASS [   0.013s] (125/196) contextra-vector::integration golden_distance_oracle::test_golden_table_values
        PASS [   0.013s] (126/196) contextra-vector::integration mmap_malformed_data_test::test_mmap_connection_len_overflow_returns_err
        PASS [   0.450s] (127/196) contextra-vector::integration finite_validation_edge_cases::bad_value_at_every_position_is_rejected
        PASS [   0.013s] (128/196) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_empty_file_returns_error
        PASS [   0.015s] (129/196) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_exact_file_sizes_no_panic
        PASS [   0.014s] (130/196) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_huge_node_count_no_panic
        PASS [   0.015s] (131/196) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_truncated_file_returns_error
        PASS [   0.014s] (132/196) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_wrong_magic_returns_error
        PASS [   0.013s] (133/196) contextra-vector::integration mmap_malformed_data_test::test_try_from_bytes_empty_slice_returns_error
        PASS [   0.014s] (134/196) contextra-vector::integration mmap_malformed_data_test::test_try_from_bytes_truncated_header_returns_error
        PASS [   0.013s] (135/196) contextra-vector::integration mmap_malformed_data_test::test_try_from_bytes_wrong_magic_returns_error
        PASS [   0.013s] (136/196) contextra-vector::integration mmap_malformed_data_test::test_try_from_bytes_wrong_version_returns_error
        PASS [   0.013s] (137/196) contextra-vector::integration mmap_open_mode_test::calibration_beyond_payload_is_section_bounds
        PASS [   0.014s] (138/196) contextra-vector::integration mmap_open_mode_test::connections_before_node_region_end_is_offset_order
        PASS [   0.016s] (139/196) contextra-vector::integration mmap_open_mode_test::fast_skips_full_checksum_full_and_verify_integrity_detect_it
        PASS [   0.014s] (140/196) contextra-vector::integration mmap_open_mode_test::fast_still_detects_missing_trailer
        PASS [   0.014s] (141/196) contextra-vector::integration mmap_open_mode_test::node_region_beyond_payload_is_section_bounds
        PASS [   0.014s] (142/196) contextra-vector::integration mmap_open_mode_test::nodes_offset_inside_header_is_header_size
        PASS [   0.014s] (143/196) contextra-vector::integration mmap_open_mode_test::v2_pre_bias_layout_does_not_read_node_bytes_as_bias
        PASS [   0.014s] (144/196) contextra-vector::integration mmap_open_mode_test::v3_file_shorter_than_its_header_is_truncated_header
        PASS [   0.015s] (145/196) contextra-vector::integration mmap_open_mode_test::valid_v4_opens_in_both_modes
        PASS [   0.014s] (146/196) contextra-vector::integration nan_validation_test::test_nan_infinity_strict_rejection
        PASS [   0.014s] (147/196) contextra-vector::integration overflow_guard::cosine_lehnt_nullvektor_ab
        PASS [   0.013s] (148/196) contextra-vector::integration overflow_guard::failed_overwrite_leaves_slot_unchanged
        PASS [   0.015s] (149/196) contextra-vector::integration overflow_guard::insert_rejects_overflowing_values
        PASS [   0.043s] (150/196) contextra-vector::integration overflow_guard::query_rejects_overflowing_values_flat_and_graph
        PASS [   0.013s] (151/196) contextra-vector::integration overflow_guard::rejected_first_insert_does_not_fix_dimension
        PASS [   0.017s] (152/196) contextra-vector::integration pread_path_test::entfernte_datei_bleibt_ueber_den_deskriptor_lesbar
        PASS [   0.015s] (153/196) contextra-vector::integration pread_path_test::kleines_budget_wird_eingehalten
        PASS [   0.015s] (154/196) contextra-vector::integration pread_path_test::standard_open_liest_per_pread_im_budget
        PASS [   0.027s] (155/196) contextra-vector::integration pread_path_test::trunkierung_nach_dem_oeffnen_ist_ein_fehler_kein_sigbus
        PASS [   0.018s] (156/196) contextra-vector::integration proptest_distance_quantize::prop_cosine_self_distance_is_zero
        PASS [   0.014s] (157/196) contextra-vector::integration proptest_distance_quantize::prop_dimension_mismatch_returns_err
        PASS [   0.187s] (158/196) contextra-vector::integration overflow_guard::prop_accepted_vectors_yield_finite_distances
        PASS [   0.023s] (159/196) contextra-vector::integration proptest_distance_quantize::prop_euclidean_non_negative
        PASS [   0.017s] (160/196) contextra-vector::integration proptest_distance_quantize::prop_sq8_quantize_dequantize_roundtrip
        PASS [   0.013s] (161/196) contextra-vector::integration proptest_distance_quantize::test_compute_distance_with_extreme_values_no_panic
        PASS [   0.013s] (162/196) contextra-vector::integration proptest_distance_quantize::test_cosine_zero_vector_is_handled
        PASS [   0.014s] (163/196) contextra-vector::integration registration_gate::every_test_file_is_registered
        PASS [   0.015s] (164/196) contextra-vector::integration registration_gate::feature_gated_test_files_are_rejected
        PASS [   0.016s] (165/196) contextra-vector::integration registration_gate::pub_fn_and_file_budget
        PASS [   0.013s] (166/196) contextra-vector::integration simd_numerical_audit::test_extreme_and_special_values
        PASS [   0.014s] (167/196) contextra-vector::integration simd_numerical_audit::test_simd_vs_scalar_vs_f64_all_metrics
        PASS [   0.013s] (168/196) contextra-vector::integration sq8_bias_calibration::test_sq8_bias_calibration_and_persistence
        PASS [   0.048s] (169/196) contextra-vector::integration simd_numerical_audit::prop_simd_vs_f64_parity_random_vectors
        PASS [   0.015s] (170/196) contextra-vector::integration sq8_error_bound_proptest::test_sq8_reconstruction_error_bound_proptest
        PASS [   0.013s] (171/196) contextra-vector::reader_writer covered_is_prefix_semantics
        PASS [   0.013s] (172/196) contextra-vector::reader_writer freeze_skips_g1_and_from_frozen_restores_without_rebuild
        PASS [   0.014s] (173/196) contextra-vector::reader_writer insert_returns_tail_full_at_limit
        PASS [   0.013s] (174/196) contextra-vector::reader_writer reader_and_writer_are_send_sync
        PASS [   0.147s] (175/196) contextra-vector::reader_writer calibrate_ef_publishes_certificate_and_holds_recall
        PASS [   0.050s] (176/196) contextra-vector::reader_writer recommended_ef_without_certificate_is_floor
        PASS [   0.058s] (177/196) contextra-vector::reader_writer search_rejects_invalid_requests_on_every_path
        PASS [   0.039s] (178/196) contextra-vector::reader_writer search_takes_shared_ref
        PASS [   0.237s] (179/196) contextra-vector::reader_writer readers_see_complete_published_prefix_under_concurrent_writes
        PASS [   0.013s] (180/196) contextra-vector::reader_writer tail_limit_does_not_apply_below_flat_threshold
        PASS [   0.014s] (181/196) contextra-vector::reader_writer unpublished_inserts_are_invisible_to_readers
        PASS [   0.190s] (182/196) contextra-vector::recall_gate recall_fixture_flat_ge_095
        PASS [   0.353s] (183/196) contextra-vector::reader_writer standard_flat_schwelle_ist_ein_byte_budget

# [THERMAL] Pause bei 85.4 C >= 85.0 C

# [THERMAL] Fortgesetzt bei 75.6 C nach 6 s
        PASS [  11.931s] (184/196) contextra-vector::acorn_filter filtered_fallback_on_underfill_is_exact
        PASS [   7.077s] (185/196) contextra-vector::retire deletion_ghost_pointer_proptest
        PASS [   0.995s] (186/196) contextra-vector::retire facade_delete_does_not_rebuild_inline
        PASS [  13.089s] (187/196) contextra-vector::acorn_filter filtered_5pct_recall_ge_095
        PASS [   1.041s] (188/196) contextra-vector::retire recall_after_20pct_delete_ge_095
        PASS [   0.146s] (189/196) contextra-vector::retire unpublished_retire_does_not_change_reader_results
        PASS [  13.306s] (190/196) contextra-vector::acorn_filter acorn_path_used_above_threshold
        PASS [  11.452s] (191/196) contextra-vector::hnsw_recall_probe ef_below_two_k_is_raised_to_two_k
        PASS [   0.971s] (192/196) contextra-vector::retire retire_never_blocks_for_rebuild
        PASS [   1.570s] (193/196) contextra-vector::retire retire_deterministic_across_runs
        PASS [  24.664s] (194/196) contextra-vector::hnsw_recall_probe d43_recall_clustered_10k_ef64
        PASS [  21.743s] (195/196) contextra-vector::recall_gate recall_fixture_hnsw_and_after_20pct_delete_ge_095
        SLOW [> 60.000s] (───────) contextra-vector::hnsw_recall_probe recall_30k_random_at_recommended_ef
        SLOW [>120.000s] (───────) contextra-vector::hnsw_recall_probe recall_30k_random_at_recommended_ef
        FAIL [ 160.628s] (196/196) contextra-vector::hnsw_recall_probe recall_30k_random_at_recommended_ef
  stdout ───

    running 1 test
    test recall_30k_random_at_recommended_ef has been running for over 60 seconds
    n=30000 clustered=false filter=false ef=10 recall@10=0.164
    n=30000 clustered=false filter=false ef=200 recall@10=0.770
    n=30000 clustered=false filter=false ef=400 recall@10=0.910
    n=30000 clustered=false filter=false ef=800 recall@10=0.981
    n=30000 clustered=false filter=false ef=1600 recall@10=0.998
    test recall_30k_random_at_recommended_ef ... FAILED

    failures:

    failures:
        recall_30k_random_at_recommended_ef

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 3 filtered out; finished in 160.61s

  stderr ───

    thread 'recall_30k_random_at_recommended_ef' panicked at crates/contextra-vector/tests/hnsw_recall_probe.rs:141:5:
    Recall@10 0 < 0,90
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

────────────
     Summary [ 163.066s] 196 tests run: 195 passed, 1 failed, 1 skipped
        FAIL [ 160.628s] (196/196) contextra-vector::hnsw_recall_probe recall_30k_random_at_recommended_ef
error: test run failed
```

## `stress__vector__t1_5` - FAIL

196 Tests (t1#5), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build]

```
        PASS [   0.010s] ( 28/196) contextra-vector hnsw::tests::test_far_slot_rejected_before_mutation
        PASS [   0.036s] ( 29/196) contextra-vector hnsw::tests::test_filtered_search_resolves_mmap_and_ram_candidates
        PASS [   0.010s] ( 30/196) contextra-vector hnsw::tests::test_hnsw_config_builder_and_validation
        PASS [   0.010s] ( 31/196) contextra-vector hnsw::tests::test_hnsw_rebuild_exponential_backoff_and_alarm
        PASS [   0.010s] ( 32/196) contextra-vector hnsw::tests::test_hnsw_rebuild_metrics_duration
        PASS [   0.022s] ( 33/196) contextra-vector hnsw::tests::test_hnsw_topology_and_search_determinism
        PASS [   0.010s] ( 34/196) contextra-vector hnsw::tests::test_insert_and_search
        PASS [   0.010s] ( 35/196) contextra-vector hnsw::tests::test_insert_surfaces_arena_slot_mismatch_without_appending
        PASS [   0.020s] ( 36/196) contextra-vector hnsw::tests::test_insert_traversal_does_not_relock_while_writer_waits
        PASS [   0.010s] ( 37/196) contextra-vector hnsw::tests::test_invalid_config_error
        PASS [   2.013s] ( 38/196) contextra-vector hnsw::tests::test_rebuild_cannot_renumber_nodes_during_search
        PASS [   0.033s] ( 39/196) contextra-vector hnsw::tests::test_search_does_not_relock_mmap_while_writer_waits
        PASS [   0.011s] ( 40/196) contextra-vector hnsw::tests::test_try_new_invalid_config_fails_immediately
        PASS [   0.010s] ( 41/196) contextra-vector persistence::cache::tests::budget_null_und_uebergrosse_bloecke_werden_nicht_gehalten
        PASS [   0.010s] ( 42/196) contextra-vector persistence::cache::tests::budget_wird_nie_ueberschritten
        PASS [   0.010s] ( 43/196) contextra-vector persistence::cache::tests::einmaliger_scan_verdraengt_heisse_bloecke_nicht
        PASS [   0.010s] ( 44/196) contextra-vector persistence::cache::tests::ghost_treffer_fuehrt_nach_main
        PASS [   0.010s] ( 45/196) contextra-vector persistence::cache::tests::ladefehler_wird_weitergereicht_und_nicht_gespeichert
        PASS [   0.798s] ( 46/196) contextra-vector persistence::tests::lesepfade_sind_bitgleich
        PASS [   0.010s] ( 47/196) contextra-vector persistence::tests::test_get_connections_rejects_absurd_length_field
        PASS [   0.010s] ( 48/196) contextra-vector persistence::tests::test_get_connections_rejects_out_of_bounds_offset
        PASS [   0.010s] ( 49/196) contextra-vector persistence::tests::test_get_vector_rejects_out_of_bounds_offset
        PASS [   0.010s] ( 50/196) contextra-vector persistence::tests::test_hnsw_header_roundtrip_and_errors
        PASS [   0.019s] ( 51/196) contextra-vector persistence::tests::test_mmap_index_boundary_checks
        PASS [   0.010s] ( 52/196) contextra-vector persistence::tests::test_mmap_index_error_paths
        PASS [   0.025s] ( 53/196) contextra-vector persistence::tests::test_mmap_save_load_search
        PASS [   0.010s] ( 54/196) contextra-vector persistence::tests::test_node_record_roundtrip_and_errors
        PASS [   0.010s] ( 55/196) contextra-vector persistence::tests::test_open_rejects_invalid_magic
        PASS [   0.010s] ( 56/196) contextra-vector persistence::tests::test_open_rejects_truncated_header
        PASS [   0.010s] ( 57/196) contextra-vector persistence::tests::test_open_rejects_unsupported_version
        PASS [   0.010s] ( 58/196) contextra-vector persistence::tests::test_v1_legacy_migration_load_degraded_fallback
        PASS [   0.042s] ( 59/196) contextra-vector persistence::tests::test_v2_save_load_roundtrip_preserves_per_dim_calibration
        PASS [   0.010s] ( 60/196) contextra-vector persistence::tests::test_verify_v3_trailer_rejects_corrupt_inputs
        PASS [   0.010s] ( 61/196) contextra-vector quantize::quantize_validation_tests::test_drift_ratio_accumulation_and_pure_calculate_vector_drift
        PASS [   0.010s] ( 62/196) contextra-vector quantize::quantize_validation_tests::test_sq8_theoretical_error_bound_property
        PASS [   0.010s] ( 63/196) contextra-vector quantize::quantize_validation_tests::test_try_train_with_infinity_returns_invalid_input
        PASS [   0.010s] ( 64/196) contextra-vector quantize::quantize_validation_tests::test_try_train_with_nan_returns_invalid_input
        PASS [   0.010s] ( 65/196) contextra-vector quantize::tests::test_asymmetric_symmetric_distance_metrics
        PASS [   0.010s] ( 66/196) contextra-vector quantize::tests::test_check_drift
        PASS [   0.010s] ( 67/196) contextra-vector quantize::tests::test_corrupted_quantizer_returns_err_no_panic
        PASS [   0.010s] ( 68/196) contextra-vector quantize::tests::test_dist_dimension_mismatch_returns_error
        PASS [   0.010s] ( 69/196) contextra-vector quantize::tests::test_per_dim_better_recall_than_global
        PASS [   0.010s] ( 70/196) contextra-vector quantize::tests::test_percentile_clipping_in_try_train
        PASS [   0.010s] ( 71/196) contextra-vector quantize::tests::test_percentile_clipping_outlier_recall_improvement
        PASS [   0.038s] ( 72/196) contextra-vector quantize::tests::test_prop_per_dim_mse_le_global_mse
        PASS [   0.010s] ( 73/196) contextra-vector quantize::tests::test_quantize_clamping_and_drift_counting
        PASS [   0.010s] ( 74/196) contextra-vector quantize::tests::test_quantize_dequantize_roundtrip
        PASS [   0.016s] ( 75/196) contextra-vector quantize::tests::test_quantized_search_no_panic
        PASS [   0.010s] ( 76/196) contextra-vector quantize::tests::test_quantizer_try_train_guards
        PASS [   0.010s] ( 77/196) contextra-vector quantize::tests::test_serde_roundtrip
        PASS [   0.010s] ( 78/196) contextra-vector quantize::tests::test_train_empty_batch
        PASS [   0.009s] ( 79/196) contextra-vector stop::tests::abbruch_bleibt_gesetzt
        PASS [   0.010s] ( 80/196) contextra-vector stop::tests::ohne_pruefung_nie_abbruch
        PASS [   0.010s] ( 81/196) contextra-vector stop::tests::prueft_nur_alle_stride_kandidaten
        PASS [   0.010s] ( 82/196) contextra-vector types::rng_golden_tests::layer_rng_folge_unveraendert
        PASS [   4.296s] ( 83/196) contextra-vector::acorn_filter acorn_path_used_above_threshold
        PASS [   4.320s] ( 84/196) contextra-vector::acorn_filter filtered_5pct_recall_ge_095
        PASS [   3.504s] ( 85/196) contextra-vector::acorn_filter filtered_fallback_on_underfill_is_exact
        PASS [   0.011s] ( 86/196) contextra-vector::build_job build_abort_keeps_old_graph
        PASS [   0.060s] ( 87/196) contextra-vector::build_job build_job_deterministic_for_seed
        PASS [   0.012s] ( 88/196) contextra-vector::build_job build_job_publishes_without_blocking_insert
        PASS [   0.010s] ( 89/196) contextra-vector::build_job plan_build_triggers_on_half_tail
        PASS [   0.011s] ( 90/196) contextra-vector::build_job retire_during_build_is_applied_on_publish
        PASS [   0.012s] ( 91/196) contextra-vector::build_job stale_build_is_rejected
        PASS [   0.178s] ( 92/196) contextra-vector::compact_zeroize compact_into_keeps_all_vectors_beyond_tail_limit
        PASS [   0.010s] ( 93/196) contextra-vector::compact_zeroize compact_into_rejects_non_injective_mapping
        PASS [   0.012s] ( 94/196) contextra-vector::compact_zeroize compact_into_removes_all_copies
        PASS [   0.035s] ( 95/196) contextra-vector::compact_zeroize scanner_positive_control_hits
        PASS [   0.010s] ( 96/196) contextra-vector::concurrency_quantizer_test test_quantizer_concurrent_sharing
        PASS [   0.204s] ( 97/196) contextra-vector::deadline_stop flat_bricht_ab_und_prueft_nach_fester_kandidatenzahl
        PASS [   0.913s] ( 98/196) contextra-vector::deadline_stop hnsw_bricht_bei_frist_ab_und_liefert_teilergebnis
        PASS [   0.117s] ( 99/196) contextra-vector::deadline_stop ohne_abbruch_vollstaendig_und_deterministisch
        PASS [   0.012s] (100/196) contextra-vector::differential_prop diff_reader_vs_naive_reference
        PASS [   0.072s] (101/196) contextra-vector::differential_prop prop_hits_subset_of_allowed_all_paths
        PASS [   0.063s] (102/196) contextra-vector::differential_prop t18_flat_to_hnsw_transition_under_load
        PASS [   0.032s] (103/196) contextra-vector::flat_alloc flat_search_zero_alloc_steady_state
        PASS [   1.455s] (104/196) contextra-vector::flat_recall filtered_1pct_recall
        PASS [   0.116s] (105/196) contextra-vector::flat_recall flat_exact_recall_is_one
        PASS [   0.160s] (106/196) contextra-vector::flat_recall flat_recall_offset_unnormalized
        PASS [   0.615s] (107/196) contextra-vector::flat_recall recall_after_20pct_delete_ge_095
        PASS [   0.056s] (108/196) contextra-vector::flat_recall restart_without_rebuild
        PASS [   0.010s] (109/196) contextra-vector::flat_recall search_does_not_copy_seq_log
        PASS [   0.010s] (110/196) contextra-vector::flat_recall tail_is_searched_before_hnsw_covers
        PASS [   0.281s] (111/196) contextra-vector::hnsw_alloc hnsw_search_zero_alloc_steady_state
        PASS [  14.936s] (112/196) contextra-vector::hnsw_recall_probe d43_recall_clustered_10k_ef64
        PASS [   3.220s] (113/196) contextra-vector::hnsw_recall_probe ef_below_two_k_is_raised_to_two_k
        SLOW [> 60.000s] (───────) contextra-vector::hnsw_recall_probe recall_30k_random_at_recommended_ef
        SLOW [>120.000s] (───────) contextra-vector::hnsw_recall_probe recall_30k_random_at_recommended_ef
        FAIL [ 151.398s] (114/196) contextra-vector::hnsw_recall_probe recall_30k_random_at_recommended_ef
  stdout ───

    running 1 test
    test recall_30k_random_at_recommended_ef has been running for over 60 seconds
    n=30000 clustered=false filter=false ef=10 recall@10=0.164
    n=30000 clustered=false filter=false ef=200 recall@10=0.770
    n=30000 clustered=false filter=false ef=400 recall@10=0.910
    n=30000 clustered=false filter=false ef=800 recall@10=0.981
    n=30000 clustered=false filter=false ef=1600 recall@10=0.998
    test recall_30k_random_at_recommended_ef ... FAILED

    failures:

    failures:
        recall_30k_random_at_recommended_ef

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 3 filtered out; finished in 151.38s

  stderr ───

    thread 'recall_30k_random_at_recommended_ef' panicked at crates/contextra-vector/tests/hnsw_recall_probe.rs:141:5:
    Recall@10 0 < 0,90
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.013s] (115/196) contextra-vector::integration acorn_naive_recall::test_gamma_edge_budget_edge_cases
        PASS [   0.010s] (116/196) contextra-vector::integration acorn_naive_recall::test_gamma_edge_budget_monotonicity
        PASS [   0.011s] (117/196) contextra-vector::integration acorn_naive_recall::test_naive_reference_top_k_with_equality_predicate
        PASS [   0.010s] (118/196) contextra-vector::integration campaign_j41_vector::test_j41_docid_u128_truncation_oracle
        PASS [   0.011s] (119/196) contextra-vector::integration campaign_j41_vector::test_j41_neighbor_count_u8_truncation_oracle
        PASS [   0.060s] (120/196) contextra-vector::integration distance_determinism::test_cosine_determinism
        PASS [   0.060s] (121/196) contextra-vector::integration distance_determinism::test_dot_product_determinism
        PASS [   0.057s] (122/196) contextra-vector::integration distance_determinism::test_euclidean_determinism
        PASS [   0.010s] (123/196) contextra-vector::integration distance_determinism_test::test_distance_bit_determinism_repetitions
        PASS [   0.014s] (124/196) contextra-vector::integration durable_gate::raw_durability_calls_only_in_durable_rs
        PASS [   0.428s] (125/196) contextra-vector::integration finite_validation_edge_cases::bad_value_at_every_position_is_rejected
        PASS [   0.010s] (126/196) contextra-vector::integration finite_validation_edge_cases::clean_vectors_pass_for_all_lengths_and_alignments
        PASS [   0.010s] (127/196) contextra-vector::integration finite_validation_edge_cases::compute_distance_rejects_bad_input_in_either_argument
        PASS [   0.010s] (128/196) contextra-vector::integration finite_validation_edge_cases::empty_slice_is_valid
        PASS [   0.010s] (129/196) contextra-vector::integration finite_validation_edge_cases::error_text_is_unchanged
        PASS [   0.010s] (130/196) contextra-vector::integration golden_distance_oracle::test_bytes_kernel_equivalence_golden_table
        PASS [   0.010s] (131/196) contextra-vector::integration golden_distance_oracle::test_fault_and_edge_cases
        PASS [   0.010s] (132/196) contextra-vector::integration golden_distance_oracle::test_golden_table_values
        PASS [   0.011s] (133/196) contextra-vector::integration mmap_malformed_data_test::test_mmap_connection_len_overflow_returns_err
        PASS [   0.011s] (134/196) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_empty_file_returns_error
        PASS [   0.011s] (135/196) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_exact_file_sizes_no_panic
        PASS [   0.010s] (136/196) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_huge_node_count_no_panic
        PASS [   0.011s] (137/196) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_truncated_file_returns_error
        PASS [   0.010s] (138/196) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_wrong_magic_returns_error
        PASS [   0.010s] (139/196) contextra-vector::integration mmap_malformed_data_test::test_try_from_bytes_empty_slice_returns_error
        PASS [   0.010s] (140/196) contextra-vector::integration mmap_malformed_data_test::test_try_from_bytes_truncated_header_returns_error
        PASS [   0.010s] (141/196) contextra-vector::integration mmap_malformed_data_test::test_try_from_bytes_wrong_magic_returns_error
        PASS [   0.010s] (142/196) contextra-vector::integration mmap_malformed_data_test::test_try_from_bytes_wrong_version_returns_error
        PASS [   0.010s] (143/196) contextra-vector::integration mmap_open_mode_test::calibration_beyond_payload_is_section_bounds
        PASS [   0.010s] (144/196) contextra-vector::integration mmap_open_mode_test::connections_before_node_region_end_is_offset_order
        PASS [   0.011s] (145/196) contextra-vector::integration mmap_open_mode_test::fast_skips_full_checksum_full_and_verify_integrity_detect_it
        PASS [   0.010s] (146/196) contextra-vector::integration mmap_open_mode_test::fast_still_detects_missing_trailer
        PASS [   0.010s] (147/196) contextra-vector::integration mmap_open_mode_test::node_region_beyond_payload_is_section_bounds
        PASS [   0.010s] (148/196) contextra-vector::integration mmap_open_mode_test::nodes_offset_inside_header_is_header_size
        PASS [   0.010s] (149/196) contextra-vector::integration mmap_open_mode_test::v2_pre_bias_layout_does_not_read_node_bytes_as_bias
        PASS [   0.010s] (150/196) contextra-vector::integration mmap_open_mode_test::v3_file_shorter_than_its_header_is_truncated_header
        PASS [   0.011s] (151/196) contextra-vector::integration mmap_open_mode_test::valid_v4_opens_in_both_modes
        PASS [   0.010s] (152/196) contextra-vector::integration nan_validation_test::test_nan_infinity_strict_rejection
        PASS [   0.010s] (153/196) contextra-vector::integration overflow_guard::cosine_lehnt_nullvektor_ab
        PASS [   0.010s] (154/196) contextra-vector::integration overflow_guard::failed_overwrite_leaves_slot_unchanged
        PASS [   0.011s] (155/196) contextra-vector::integration overflow_guard::insert_rejects_overflowing_values
        PASS [   0.133s] (156/196) contextra-vector::integration overflow_guard::prop_accepted_vectors_yield_finite_distances
        PASS [   0.029s] (157/196) contextra-vector::integration overflow_guard::query_rejects_overflowing_values_flat_and_graph
        PASS [   0.010s] (158/196) contextra-vector::integration overflow_guard::rejected_first_insert_does_not_fix_dimension
        PASS [   0.012s] (159/196) contextra-vector::integration pread_path_test::entfernte_datei_bleibt_ueber_den_deskriptor_lesbar
        PASS [   0.011s] (160/196) contextra-vector::integration pread_path_test::kleines_budget_wird_eingehalten
        PASS [   0.011s] (161/196) contextra-vector::integration pread_path_test::standard_open_liest_per_pread_im_budget
        PASS [   0.011s] (162/196) contextra-vector::integration pread_path_test::trunkierung_nach_dem_oeffnen_ist_ein_fehler_kein_sigbus
        PASS [   0.013s] (163/196) contextra-vector::integration proptest_distance_quantize::prop_cosine_self_distance_is_zero
        PASS [   0.010s] (164/196) contextra-vector::integration proptest_distance_quantize::prop_dimension_mismatch_returns_err
        PASS [   0.015s] (165/196) contextra-vector::integration proptest_distance_quantize::prop_euclidean_non_negative
        PASS [   0.012s] (166/196) contextra-vector::integration proptest_distance_quantize::prop_sq8_quantize_dequantize_roundtrip
        PASS [   0.010s] (167/196) contextra-vector::integration proptest_distance_quantize::test_compute_distance_with_extreme_values_no_panic
        PASS [   0.010s] (168/196) contextra-vector::integration proptest_distance_quantize::test_cosine_zero_vector_is_handled
        PASS [   0.010s] (169/196) contextra-vector::integration registration_gate::every_test_file_is_registered
        PASS [   0.011s] (170/196) contextra-vector::integration registration_gate::feature_gated_test_files_are_rejected
        PASS [   0.012s] (171/196) contextra-vector::integration registration_gate::pub_fn_and_file_budget
        PASS [   0.035s] (172/196) contextra-vector::integration simd_numerical_audit::prop_simd_vs_f64_parity_random_vectors
        PASS [   0.010s] (173/196) contextra-vector::integration simd_numerical_audit::test_extreme_and_special_values
        PASS [   0.010s] (174/196) contextra-vector::integration simd_numerical_audit::test_simd_vs_scalar_vs_f64_all_metrics
        PASS [   0.010s] (175/196) contextra-vector::integration sq8_bias_calibration::test_sq8_bias_calibration_and_persistence
        PASS [   0.011s] (176/196) contextra-vector::integration sq8_error_bound_proptest::test_sq8_reconstruction_error_bound_proptest
        PASS [   0.098s] (177/196) contextra-vector::reader_writer calibrate_ef_publishes_certificate_and_holds_recall
        PASS [   0.010s] (178/196) contextra-vector::reader_writer covered_is_prefix_semantics
        PASS [   0.010s] (179/196) contextra-vector::reader_writer freeze_skips_g1_and_from_frozen_restores_without_rebuild
        PASS [   0.010s] (180/196) contextra-vector::reader_writer insert_returns_tail_full_at_limit
        PASS [   0.010s] (181/196) contextra-vector::reader_writer reader_and_writer_are_send_sync
        PASS [   0.126s] (182/196) contextra-vector::reader_writer readers_see_complete_published_prefix_under_concurrent_writes
        PASS [   0.009s] (183/196) contextra-vector::reader_writer recommended_ef_without_certificate_is_floor
        PASS [   0.010s] (184/196) contextra-vector::reader_writer search_rejects_invalid_requests_on_every_path
        PASS [   0.010s] (185/196) contextra-vector::reader_writer search_takes_shared_ref
        PASS [   0.232s] (186/196) contextra-vector::reader_writer standard_flat_schwelle_ist_ein_byte_budget
        PASS [   0.011s] (187/196) contextra-vector::reader_writer tail_limit_does_not_apply_below_flat_threshold
        PASS [   0.010s] (188/196) contextra-vector::reader_writer unpublished_inserts_are_invisible_to_readers
        PASS [   0.132s] (189/196) contextra-vector::recall_gate recall_fixture_flat_ge_095
        PASS [  14.015s] (190/196) contextra-vector::recall_gate recall_fixture_hnsw_and_after_20pct_delete_ge_095
        PASS [   0.469s] (191/196) contextra-vector::retire deletion_ghost_pointer_proptest
        PASS [   0.650s] (192/196) contextra-vector::retire facade_delete_does_not_rebuild_inline
        PASS [   0.661s] (193/196) contextra-vector::retire recall_after_20pct_delete_ge_095
        PASS [   1.310s] (194/196) contextra-vector::retire retire_deterministic_across_runs
        PASS [   0.667s] (195/196) contextra-vector::retire retire_never_blocks_for_rebuild
        PASS [   0.095s] (196/196) contextra-vector::retire unpublished_retire_does_not_change_reader_results
────────────
     Summary [ 212.545s] 196 tests run: 195 passed, 1 failed, 1 skipped
        FAIL [ 151.398s] (114/196) contextra-vector::hnsw_recall_probe recall_30k_random_at_recommended_ef
error: test run failed
```

## `stress__vector__t2n_6` - FAIL

196 Tests (t2n#6), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build]

```
        PASS [   0.011s] ( 28/196) contextra-vector hnsw::tests::test_hnsw_config_builder_and_validation
        PASS [   0.011s] ( 29/196) contextra-vector hnsw::tests::test_hnsw_rebuild_exponential_backoff_and_alarm
        PASS [   0.023s] ( 30/196) contextra-vector hnsw::tests::test_filtered_search_resolves_mmap_and_ram_candidates
        PASS [   0.011s] ( 31/196) contextra-vector hnsw::tests::test_hnsw_rebuild_metrics_duration
        PASS [   0.011s] ( 32/196) contextra-vector hnsw::tests::test_insert_and_search
        PASS [   0.010s] ( 33/196) contextra-vector hnsw::tests::test_insert_surfaces_arena_slot_mismatch_without_appending
        PASS [   0.024s] ( 34/196) contextra-vector hnsw::tests::test_hnsw_topology_and_search_determinism
        PASS [   0.010s] ( 35/196) contextra-vector hnsw::tests::test_invalid_config_error
        PASS [   0.022s] ( 36/196) contextra-vector hnsw::tests::test_insert_traversal_does_not_relock_while_writer_waits
        PASS [   0.010s] ( 37/196) contextra-vector hnsw::tests::test_try_new_invalid_config_fails_immediately
        PASS [   0.021s] ( 38/196) contextra-vector hnsw::tests::test_search_does_not_relock_mmap_while_writer_waits
        PASS [   0.010s] ( 39/196) contextra-vector persistence::cache::tests::budget_null_und_uebergrosse_bloecke_werden_nicht_gehalten
        PASS [   0.010s] ( 40/196) contextra-vector persistence::cache::tests::budget_wird_nie_ueberschritten
        PASS [   0.010s] ( 41/196) contextra-vector persistence::cache::tests::einmaliger_scan_verdraengt_heisse_bloecke_nicht
        PASS [   0.010s] ( 42/196) contextra-vector persistence::cache::tests::ghost_treffer_fuehrt_nach_main
        PASS [   0.010s] ( 43/196) contextra-vector persistence::cache::tests::ladefehler_wird_weitergereicht_und_nicht_gespeichert
        PASS [   0.011s] ( 44/196) contextra-vector persistence::tests::test_get_connections_rejects_absurd_length_field
        PASS [   0.011s] ( 45/196) contextra-vector persistence::tests::test_get_connections_rejects_out_of_bounds_offset
        PASS [   0.012s] ( 46/196) contextra-vector persistence::tests::test_get_vector_rejects_out_of_bounds_offset
        PASS [   0.010s] ( 47/196) contextra-vector persistence::tests::test_hnsw_header_roundtrip_and_errors
        PASS [   0.021s] ( 48/196) contextra-vector persistence::tests::test_mmap_index_boundary_checks
        PASS [   0.010s] ( 49/196) contextra-vector persistence::tests::test_mmap_index_error_paths
        PASS [   0.029s] ( 50/196) contextra-vector persistence::tests::test_mmap_save_load_search
        PASS [   0.010s] ( 51/196) contextra-vector persistence::tests::test_node_record_roundtrip_and_errors
        PASS [   0.010s] ( 52/196) contextra-vector persistence::tests::test_open_rejects_invalid_magic
        PASS [   0.010s] ( 53/196) contextra-vector persistence::tests::test_open_rejects_truncated_header
        PASS [   0.010s] ( 54/196) contextra-vector persistence::tests::test_open_rejects_unsupported_version
        PASS [   0.011s] ( 55/196) contextra-vector persistence::tests::test_v1_legacy_migration_load_degraded_fallback
        PASS [   0.042s] ( 56/196) contextra-vector persistence::tests::test_v2_save_load_roundtrip_preserves_per_dim_calibration
        PASS [   0.010s] ( 57/196) contextra-vector persistence::tests::test_verify_v3_trailer_rejects_corrupt_inputs
        PASS [   0.010s] ( 58/196) contextra-vector quantize::quantize_validation_tests::test_drift_ratio_accumulation_and_pure_calculate_vector_drift
        PASS [   0.010s] ( 59/196) contextra-vector quantize::quantize_validation_tests::test_sq8_theoretical_error_bound_property
        PASS [   0.010s] ( 60/196) contextra-vector quantize::quantize_validation_tests::test_try_train_with_infinity_returns_invalid_input
        PASS [   0.010s] ( 61/196) contextra-vector quantize::quantize_validation_tests::test_try_train_with_nan_returns_invalid_input
        PASS [   0.010s] ( 62/196) contextra-vector quantize::tests::test_asymmetric_symmetric_distance_metrics
        PASS [   0.010s] ( 63/196) contextra-vector quantize::tests::test_check_drift
        PASS [   0.010s] ( 64/196) contextra-vector quantize::tests::test_corrupted_quantizer_returns_err_no_panic
        PASS [   0.010s] ( 65/196) contextra-vector quantize::tests::test_dist_dimension_mismatch_returns_error
        PASS [   0.010s] ( 66/196) contextra-vector quantize::tests::test_per_dim_better_recall_than_global
        PASS [   0.010s] ( 67/196) contextra-vector quantize::tests::test_percentile_clipping_in_try_train
        PASS [   0.010s] ( 68/196) contextra-vector quantize::tests::test_percentile_clipping_outlier_recall_improvement
        PASS [   0.038s] ( 69/196) contextra-vector quantize::tests::test_prop_per_dim_mse_le_global_mse
        PASS [   0.010s] ( 70/196) contextra-vector quantize::tests::test_quantize_clamping_and_drift_counting
        PASS [   0.010s] ( 71/196) contextra-vector quantize::tests::test_quantize_dequantize_roundtrip
        PASS [   0.016s] ( 72/196) contextra-vector quantize::tests::test_quantized_search_no_panic
        PASS [   0.010s] ( 73/196) contextra-vector quantize::tests::test_quantizer_try_train_guards
        PASS [   0.010s] ( 74/196) contextra-vector quantize::tests::test_serde_roundtrip
        PASS [   0.010s] ( 75/196) contextra-vector quantize::tests::test_train_empty_batch
        PASS [   0.010s] ( 76/196) contextra-vector stop::tests::abbruch_bleibt_gesetzt
        PASS [   0.010s] ( 77/196) contextra-vector stop::tests::ohne_pruefung_nie_abbruch
        PASS [   0.010s] ( 78/196) contextra-vector stop::tests::prueft_nur_alle_stride_kandidaten
        PASS [   0.010s] ( 79/196) contextra-vector types::rng_golden_tests::layer_rng_folge_unveraendert
        PASS [   0.848s] ( 80/196) contextra-vector persistence::tests::lesepfade_sind_bitgleich
        PASS [   2.013s] ( 81/196) contextra-vector hnsw::tests::test_rebuild_cannot_renumber_nodes_during_search
        PASS [   2.704s] ( 82/196) contextra-vector hnsw::tests::filtered_sq8_recall_within_f32_minus_0005
        PASS [   0.012s] ( 83/196) contextra-vector::build_job build_abort_keeps_old_graph
        PASS [   0.074s] ( 84/196) contextra-vector::build_job build_job_deterministic_for_seed
        PASS [   0.013s] ( 85/196) contextra-vector::build_job build_job_publishes_without_blocking_insert
        PASS [   0.013s] ( 86/196) contextra-vector::build_job plan_build_triggers_on_half_tail
        PASS [   0.012s] ( 87/196) contextra-vector::build_job retire_during_build_is_applied_on_publish
        PASS [   0.013s] ( 88/196) contextra-vector::build_job stale_build_is_rejected
        PASS [   0.188s] ( 89/196) contextra-vector::compact_zeroize compact_into_keeps_all_vectors_beyond_tail_limit
        PASS [   0.011s] ( 90/196) contextra-vector::compact_zeroize compact_into_rejects_non_injective_mapping
        PASS [   0.013s] ( 91/196) contextra-vector::compact_zeroize compact_into_removes_all_copies
        PASS [   0.042s] ( 92/196) contextra-vector::compact_zeroize scanner_positive_control_hits
        PASS [   0.010s] ( 93/196) contextra-vector::concurrency_quantizer_test test_quantizer_concurrent_sharing
        PASS [   0.222s] ( 94/196) contextra-vector::deadline_stop flat_bricht_ab_und_prueft_nach_fester_kandidatenzahl
        PASS [   0.966s] ( 95/196) contextra-vector::deadline_stop hnsw_bricht_bei_frist_ab_und_liefert_teilergebnis
        PASS [   0.129s] ( 96/196) contextra-vector::deadline_stop ohne_abbruch_vollstaendig_und_deterministisch
        PASS [   0.012s] ( 97/196) contextra-vector::differential_prop diff_reader_vs_naive_reference
        PASS [   0.112s] ( 98/196) contextra-vector::differential_prop prop_hits_subset_of_allowed_all_paths
        PASS [   0.066s] ( 99/196) contextra-vector::differential_prop t18_flat_to_hnsw_transition_under_load
        PASS [   0.033s] (100/196) contextra-vector::flat_alloc flat_search_zero_alloc_steady_state
        PASS [   4.525s] (101/196) contextra-vector::acorn_filter acorn_path_used_above_threshold
        PASS [   0.117s] (102/196) contextra-vector::flat_recall flat_exact_recall_is_one
        PASS [   0.174s] (103/196) contextra-vector::flat_recall flat_recall_offset_unnormalized
        PASS [   4.592s] (104/196) contextra-vector::acorn_filter filtered_5pct_recall_ge_095
        PASS [   0.049s] (105/196) contextra-vector::flat_recall restart_without_rebuild
        PASS [   0.010s] (106/196) contextra-vector::flat_recall search_does_not_copy_seq_log
        PASS [   0.010s] (107/196) contextra-vector::flat_recall tail_is_searched_before_hnsw_covers
        PASS [   3.681s] (108/196) contextra-vector::acorn_filter filtered_fallback_on_underfill_is_exact
        PASS [   0.291s] (109/196) contextra-vector::hnsw_alloc hnsw_search_zero_alloc_steady_state
        PASS [   0.616s] (110/196) contextra-vector::flat_recall recall_after_20pct_delete_ge_095
        PASS [   1.475s] (111/196) contextra-vector::flat_recall filtered_1pct_recall
        PASS [   0.010s] (112/196) contextra-vector::integration acorn_naive_recall::test_gamma_edge_budget_edge_cases
        PASS [   0.010s] (113/196) contextra-vector::integration acorn_naive_recall::test_gamma_edge_budget_monotonicity
        PASS [   0.010s] (114/196) contextra-vector::integration acorn_naive_recall::test_naive_reference_top_k_with_equality_predicate
        PASS [   0.010s] (115/196) contextra-vector::integration campaign_j41_vector::test_j41_docid_u128_truncation_oracle
        PASS [   0.011s] (116/196) contextra-vector::integration campaign_j41_vector::test_j41_neighbor_count_u8_truncation_oracle
        PASS [   0.059s] (117/196) contextra-vector::integration distance_determinism::test_cosine_determinism
        PASS [   0.060s] (118/196) contextra-vector::integration distance_determinism::test_dot_product_determinism
        PASS [   0.060s] (119/196) contextra-vector::integration distance_determinism::test_euclidean_determinism
        PASS [   0.010s] (120/196) contextra-vector::integration distance_determinism_test::test_distance_bit_determinism_repetitions
        PASS [   0.014s] (121/196) contextra-vector::integration durable_gate::raw_durability_calls_only_in_durable_rs
        PASS [   0.430s] (122/196) contextra-vector::integration finite_validation_edge_cases::bad_value_at_every_position_is_rejected
        PASS [   0.011s] (123/196) contextra-vector::integration finite_validation_edge_cases::clean_vectors_pass_for_all_lengths_and_alignments
        PASS [   0.010s] (124/196) contextra-vector::integration finite_validation_edge_cases::compute_distance_rejects_bad_input_in_either_argument
        PASS [   0.010s] (125/196) contextra-vector::integration finite_validation_edge_cases::empty_slice_is_valid
        PASS [   0.010s] (126/196) contextra-vector::integration finite_validation_edge_cases::error_text_is_unchanged
        PASS [   0.010s] (127/196) contextra-vector::integration golden_distance_oracle::test_bytes_kernel_equivalence_golden_table
        PASS [   0.010s] (128/196) contextra-vector::integration golden_distance_oracle::test_fault_and_edge_cases
        PASS [   0.010s] (129/196) contextra-vector::integration golden_distance_oracle::test_golden_table_values
        PASS [   0.011s] (130/196) contextra-vector::integration mmap_malformed_data_test::test_mmap_connection_len_overflow_returns_err
        PASS [   0.011s] (131/196) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_empty_file_returns_error
        PASS [   0.012s] (132/196) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_exact_file_sizes_no_panic
        PASS [   0.011s] (133/196) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_huge_node_count_no_panic
        PASS [   0.010s] (134/196) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_truncated_file_returns_error
        PASS [   0.011s] (135/196) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_wrong_magic_returns_error
        PASS [   0.010s] (136/196) contextra-vector::integration mmap_malformed_data_test::test_try_from_bytes_empty_slice_returns_error
        PASS [   0.011s] (137/196) contextra-vector::integration mmap_malformed_data_test::test_try_from_bytes_truncated_header_returns_error
        PASS [   0.010s] (138/196) contextra-vector::integration mmap_malformed_data_test::test_try_from_bytes_wrong_magic_returns_error
        PASS [   0.010s] (139/196) contextra-vector::integration mmap_malformed_data_test::test_try_from_bytes_wrong_version_returns_error
        PASS [   0.011s] (140/196) contextra-vector::integration mmap_open_mode_test::calibration_beyond_payload_is_section_bounds
        PASS [   0.011s] (141/196) contextra-vector::integration mmap_open_mode_test::connections_before_node_region_end_is_offset_order
        PASS [   0.011s] (142/196) contextra-vector::integration mmap_open_mode_test::fast_skips_full_checksum_full_and_verify_integrity_detect_it
        PASS [   0.010s] (143/196) contextra-vector::integration mmap_open_mode_test::fast_still_detects_missing_trailer
        PASS [   0.011s] (144/196) contextra-vector::integration mmap_open_mode_test::node_region_beyond_payload_is_section_bounds
        PASS [   0.011s] (145/196) contextra-vector::integration mmap_open_mode_test::nodes_offset_inside_header_is_header_size
        PASS [   0.011s] (146/196) contextra-vector::integration mmap_open_mode_test::v2_pre_bias_layout_does_not_read_node_bytes_as_bias
        PASS [   0.010s] (147/196) contextra-vector::integration mmap_open_mode_test::v3_file_shorter_than_its_header_is_truncated_header
        PASS [   0.011s] (148/196) contextra-vector::integration mmap_open_mode_test::valid_v4_opens_in_both_modes
        PASS [   0.010s] (149/196) contextra-vector::integration nan_validation_test::test_nan_infinity_strict_rejection
        PASS [   0.010s] (150/196) contextra-vector::integration overflow_guard::cosine_lehnt_nullvektor_ab
        PASS [   0.010s] (151/196) contextra-vector::integration overflow_guard::failed_overwrite_leaves_slot_unchanged
        PASS [   0.011s] (152/196) contextra-vector::integration overflow_guard::insert_rejects_overflowing_values
        PASS [   0.128s] (153/196) contextra-vector::integration overflow_guard::prop_accepted_vectors_yield_finite_distances
        PASS [   0.030s] (154/196) contextra-vector::integration overflow_guard::query_rejects_overflowing_values_flat_and_graph
        PASS [   0.010s] (155/196) contextra-vector::integration overflow_guard::rejected_first_insert_does_not_fix_dimension
        PASS [   0.013s] (156/196) contextra-vector::integration pread_path_test::entfernte_datei_bleibt_ueber_den_deskriptor_lesbar
        PASS [   0.012s] (157/196) contextra-vector::integration pread_path_test::kleines_budget_wird_eingehalten
        PASS [   0.011s] (158/196) contextra-vector::integration pread_path_test::standard_open_liest_per_pread_im_budget
        PASS [   0.012s] (159/196) contextra-vector::integration pread_path_test::trunkierung_nach_dem_oeffnen_ist_ein_fehler_kein_sigbus
        PASS [   0.013s] (160/196) contextra-vector::integration proptest_distance_quantize::prop_cosine_self_distance_is_zero
        PASS [   0.011s] (161/196) contextra-vector::integration proptest_distance_quantize::prop_dimension_mismatch_returns_err
        PASS [   0.016s] (162/196) contextra-vector::integration proptest_distance_quantize::prop_euclidean_non_negative
        PASS [   0.012s] (163/196) contextra-vector::integration proptest_distance_quantize::prop_sq8_quantize_dequantize_roundtrip
        PASS [   0.010s] (164/196) contextra-vector::integration proptest_distance_quantize::test_compute_distance_with_extreme_values_no_panic
        PASS [   0.010s] (165/196) contextra-vector::integration proptest_distance_quantize::test_cosine_zero_vector_is_handled
        PASS [   0.010s] (166/196) contextra-vector::integration registration_gate::every_test_file_is_registered
        PASS [   0.011s] (167/196) contextra-vector::integration registration_gate::feature_gated_test_files_are_rejected
        PASS [   0.012s] (168/196) contextra-vector::integration registration_gate::pub_fn_and_file_budget
        PASS [   0.036s] (169/196) contextra-vector::integration simd_numerical_audit::prop_simd_vs_f64_parity_random_vectors
        PASS [   0.010s] (170/196) contextra-vector::integration simd_numerical_audit::test_extreme_and_special_values
        PASS [   0.011s] (171/196) contextra-vector::integration simd_numerical_audit::test_simd_vs_scalar_vs_f64_all_metrics
        PASS [   0.011s] (172/196) contextra-vector::integration sq8_bias_calibration::test_sq8_bias_calibration_and_persistence
        PASS [   0.015s] (173/196) contextra-vector::integration sq8_error_bound_proptest::test_sq8_reconstruction_error_bound_proptest
        PASS [   0.100s] (174/196) contextra-vector::reader_writer calibrate_ef_publishes_certificate_and_holds_recall
        PASS [   0.010s] (175/196) contextra-vector::reader_writer covered_is_prefix_semantics
        PASS [   0.010s] (176/196) contextra-vector::reader_writer freeze_skips_g1_and_from_frozen_restores_without_rebuild
        PASS [   0.010s] (177/196) contextra-vector::reader_writer insert_returns_tail_full_at_limit
        PASS [   0.010s] (178/196) contextra-vector::reader_writer reader_and_writer_are_send_sync
        PASS [   0.219s] (179/196) contextra-vector::reader_writer readers_see_complete_published_prefix_under_concurrent_writes
        PASS [   0.010s] (180/196) contextra-vector::reader_writer recommended_ef_without_certificate_is_floor
        PASS [   0.010s] (181/196) contextra-vector::reader_writer search_rejects_invalid_requests_on_every_path
        PASS [   0.011s] (182/196) contextra-vector::reader_writer search_takes_shared_ref
        PASS [   0.229s] (183/196) contextra-vector::reader_writer standard_flat_schwelle_ist_ein_byte_budget
        PASS [   0.010s] (184/196) contextra-vector::reader_writer tail_limit_does_not_apply_below_flat_threshold
        PASS [   0.010s] (185/196) contextra-vector::reader_writer unpublished_inserts_are_invisible_to_readers
        PASS [   0.131s] (186/196) contextra-vector::recall_gate recall_fixture_flat_ge_095
        PASS [   3.635s] (187/196) contextra-vector::hnsw_recall_probe ef_below_two_k_is_raised_to_two_k
        PASS [   0.430s] (188/196) contextra-vector::retire deletion_ghost_pointer_proptest
        PASS [   0.658s] (189/196) contextra-vector::retire facade_delete_does_not_rebuild_inline
        PASS [   0.806s] (190/196) contextra-vector::retire recall_after_20pct_delete_ge_095
        PASS [   1.359s] (191/196) contextra-vector::retire retire_deterministic_across_runs
        PASS [   0.695s] (192/196) contextra-vector::retire retire_never_blocks_for_rebuild
        PASS [   0.098s] (193/196) contextra-vector::retire unpublished_retire_does_not_change_reader_results
        PASS [  16.859s] (194/196) contextra-vector::hnsw_recall_probe d43_recall_clustered_10k_ef64
        PASS [  14.845s] (195/196) contextra-vector::recall_gate recall_fixture_hnsw_and_after_20pct_delete_ge_095
        SLOW [> 60.000s] (───────) contextra-vector::hnsw_recall_probe recall_30k_random_at_recommended_ef
        SLOW [>120.000s] (───────) contextra-vector::hnsw_recall_probe recall_30k_random_at_recommended_ef
        FAIL [ 152.780s] (196/196) contextra-vector::hnsw_recall_probe recall_30k_random_at_recommended_ef
  stdout ───

    running 1 test
    test recall_30k_random_at_recommended_ef has been running for over 60 seconds
    n=30000 clustered=false filter=false ef=10 recall@10=0.164
    n=30000 clustered=false filter=false ef=200 recall@10=0.770
    n=30000 clustered=false filter=false ef=400 recall@10=0.910
    n=30000 clustered=false filter=false ef=800 recall@10=0.981
    n=30000 clustered=false filter=false ef=1600 recall@10=0.998
    test recall_30k_random_at_recommended_ef ... FAILED

    failures:

    failures:
        recall_30k_random_at_recommended_ef

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 3 filtered out; finished in 152.76s

  stderr ───

    thread 'recall_30k_random_at_recommended_ef' panicked at crates/contextra-vector/tests/hnsw_recall_probe.rs:141:5:
    Recall@10 0 < 0,90
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

────────────
     Summary [ 158.883s] 196 tests run: 195 passed, 1 failed, 1 skipped
        FAIL [ 152.780s] (196/196) contextra-vector::hnsw_recall_probe recall_30k_random_at_recommended_ef
error: test run failed
```

