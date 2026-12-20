# Fehlerauszuege (letzte 200 Zeilen je nicht gruenem Schritt)

## `stress__engine__t2n_3` - FAIL

154 Tests (t2n#3), 1 rot, 1 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build]

```

##### t2n#3: cargo nextest run --release -p contextra-engine --locked --no-fail-fast --retries 0 --color never --status-level pass --no-tests pass --features test-utils --lib --test relations --test integration --test document_lifecycle --test v3e_red --test catalog --test en_regressions --test commit_crash --test commit_semantics --test erase --test erase_residue --test install_key_open --test filter_metadata_eval --test open_report --test erase_generations --test key_provider --test loom_vis_table --test loom_cutover_snapshot --test relation_erasure_conformance --test upsert_erase_100_rounds --test upsert_batch --test-threads 4
    Finished `release` profile [optimized] target(s) in 0.26s
────────────
 Nextest run ID 2c0c3553-9a6c-4987-8105-d94202456594 with nextest profile: default
    Starting 154 tests across 21 binaries (1 test skipped)
        PASS [   0.011s] (  1/154) contextra-engine apply::decode_tests::corrupt_record_is_not_skipped
        PASS [   0.011s] (  2/154) contextra-engine apply::decode_tests::manifest_key_parsing_separates_foreign_from_corrupt
        PASS [   0.014s] (  3/154) contextra-engine apply::freeze_delta_tests::cutover_frame_rekeys_view
        PASS [   0.014s] (  4/154) contextra-engine apply::freeze_delta_tests::freeze_delta_contains_only_changes_since
        PASS [   0.014s] (  5/154) contextra-engine apply::freeze_delta_tests::p4_restore_uses_segment_postings_on_fp_match_and_falls_back_on_mismatch
        PASS [   0.011s] (  6/154) contextra-engine apply::metadata::tests::metadata_index_evaluates_all_operators_and_remaps
        PASS [   0.011s] (  7/154) contextra-engine apply::metadata::tests::zahlen_werden_exakt_verglichen_und_normalisiert
        PASS [   0.085s] (  8/154) contextra-engine apply::cutover_tests::compact_collection_rekeys_engine_view_live_and_after_replay
        PASS [   0.014s] (  9/154) contextra-engine apply::views::tests::stale_build_keeps_dirty
        PASS [   0.016s] ( 10/154) contextra-engine apply::views::text_view_tests::bereinigung_wartet_auf_den_aeltesten_leser
        PASS [   0.013s] ( 11/154) contextra-engine apply::views::text_view_tests::erase_bereinigt_auch_unter_der_schwelle
        PASS [   0.013s] ( 12/154) contextra-engine apply::views::text_view_tests::erase_respektiert_aeltesten_leser
        PASS [   0.014s] ( 13/154) contextra-engine apply::views::text_view_tests::freeze_enthaelt_keine_retirten_slots
        PASS [   0.013s] ( 14/154) contextra-engine apply::views::text_view_tests::restore_segment_postings_gleicht_tail
        PASS [   0.014s] ( 15/154) contextra-engine apply::views::text_view_tests::stats_over_gleicht_corpus_stats_over_nach_insert_purge_und_remap
        PASS [   0.011s] ( 16/154) contextra-engine apply::vis_table::tests::overflow_pages_support_insert_retire_and_snapshots
        PASS [   0.043s] ( 17/154) contextra-engine collection::doc_locks::tests::exklusiv_sperrt_geteilt_und_geteilte_teilen
        PASS [   0.011s] ( 18/154) contextra-engine collection::doc_locks::tests::purge_many_dedupliziert_streifen_ohne_selbst_deadlock
        PASS [   0.013s] ( 19/154) contextra-engine collection::doc_locks::tests::purge_many_gegenlaeufige_reihenfolge_ohne_deadlock
        PASS [   0.316s] ( 20/154) contextra-engine apply::views::tests::hnsw_catches_up_without_blocking_commit
        PASS [   0.117s] ( 21/154) contextra-engine collection::purge_tests::older_generations_liest_jede_seite_einmal
        PASS [   0.531s] ( 22/154) contextra-engine apply::views::tests::hnsw_union_flat_matches_exact_scan
        PASS [   0.121s] ( 23/154) contextra-engine collection::search_slots_tests::cutover_einzel_nutzt_previous_ohne_retry
        PASS [   0.202s] ( 24/154) contextra-engine collection::search_slots_tests::cutover_ueberlappend_retry_und_limit_conflict
        PASS [   0.179s] ( 25/154) contextra-engine collection::search_slots_tests::cutover_zwischen_pin_und_sicht_leert_scope_nicht
        PASS [   0.072s] ( 26/154) contextra-engine collection::search_slots_tests::fremder_mandant_wartet_nicht
        PASS [   0.114s] ( 27/154) contextra-engine collection::search_slots_tests::get_bleibt_bei_cutover_konsistent
        PASS [   0.212s] ( 28/154) contextra-engine collection::search_slots_tests::platz_gehoert_dem_blocking_task
        PASS [   0.634s] ( 29/154) contextra-engine collection::search_slots_tests::suche_blockiert_executor_nicht
        PASS [   0.173s] ( 30/154) contextra-engine collection::search_slots_tests::wartende_suche_haelt_keinen_pin
        PASS [   0.082s] ( 31/154) contextra-engine collection::tests::bulk_failure_keeps_error_class
        PASS [   0.127s] ( 32/154) contextra-engine collection::tests::compact_now_verdichtet_trotz_unterschrittener_schwelle
        PASS [   0.185s] ( 33/154) contextra-engine collection::tests::compaction_triggers_at_retired_ratio
        PASS [   0.139s] ( 34/154) contextra-engine collection::tests::suche_stoesst_hnsw_aufbau_an
        PASS [   0.010s] ( 35/154) contextra-engine commit::prepare::tests::duplicate_chunk_index_is_invalid_input
        PASS [   0.011s] ( 36/154) contextra-engine commit::prepare::tests::prepare_write_handles_fcw_noop_and_manifest_only
        PASS [   0.011s] ( 37/154) contextra-engine commit::prepare::tests::validate_write_rejects_invalid_inputs
        PASS [   0.010s] ( 38/154) contextra-engine commit::prepare::tests::write_with_foreign_collection_is_invalid_input
        PASS [   0.011s] ( 39/154) contextra-engine commit::prepare::tests::write_with_reserved_ctx_metadata_prefix_is_invalid_input
        PASS [   0.011s] ( 40/154) contextra-engine commit::tests::commit_outcome_unknown_keeps_class
        PASS [   0.011s] ( 41/154) contextra-engine compute_pool::tests::compute_pool_ein_kern_bypass_funktioniert
        PASS [   0.012s] ( 42/154) contextra-engine compute_pool::tests::compute_pool_l2_verdraengt_l1_nicht
        PASS [   0.011s] ( 43/154) contextra-engine compute_pool::tests::compute_pool_micro_hat_genau_ein_permit
        PASS [   0.011s] ( 44/154) contextra-engine erasure::kernel::tests::never_cancel_unthrottled_and_erasure_id_are_deterministic
        PASS [   0.025s] ( 45/154) contextra-engine packer::tests::empty_budget_dedup_edges_first_and_trimming
        PASS [   0.032s] ( 46/154) contextra-engine packer::tests::marker_in_text_yields_other_marker
        PASS [   0.030s] ( 47/154) contextra-engine packer::tests::recall_is_byte_stable_and_respects_budget
        PASS [   0.010s] ( 48/154) contextra-engine relations::path::tests::find_paths_stoppable_immediate_cancel_returns_empty_with_flag
        PASS [   0.012s] ( 49/154) contextra-engine relations::path::tests::find_paths_stoppable_respects_stride_and_returns_anytime_results
        PASS [   0.011s] ( 50/154) contextra-engine search::fusion::tests::fuse_weighted_combines_signals_and_breaks_ties_deterministically
        PASS [   0.278s] ( 51/154) contextra-engine::catalog acl_survives_clean_reopen
        PASS [   2.329s] ( 52/154) contextra-engine collection::search_slots_tests::punktpruefung_gleicht_vollem_scope
        PASS [   0.314s] ( 53/154) contextra-engine::catalog collection_is_found_after_reopen
        PASS [   0.314s] ( 54/154) contextra-engine::catalog other_fingerprint_is_model_mismatch
        PASS [   0.107s] ( 55/154) contextra-engine::catalog unknown_collection_is_not_found
        PASS [   0.494s] ( 56/154) contextra-engine::catalog second_tenant_collection_accepts_writes
        PASS [   0.043s] ( 57/154) contextra-engine::commit_crash one_fsync_per_document
        PASS [   0.388s] ( 58/154) contextra-engine::commit_crash insert_is_atomic_and_durable_at_every_crash_point
        PASS [   0.338s] ( 59/154) contextra-engine::commit_crash upsert_crash_keeps_old_or_new_never_mixed
        PASS [   4.293s] ( 60/154) contextra-engine apply::freeze_delta_tests::prop_freeze_at_and_delta_match_vis_table
        PASS [   0.472s] ( 61/154) contextra-engine::commit_semantics disjoint_documents_both_commit
        PASS [   0.468s] ( 62/154) contextra-engine::commit_semantics erase_document_survives_restart
        PASS [   0.368s] ( 63/154) contextra-engine::commit_semantics late_vector_is_not_noop
        PASS [   0.919s] ( 64/154) contextra-engine::commit_semantics delete_races_cutover
        PASS [   0.344s] ( 65/154) contextra-engine::commit_semantics one_commit_updates_every_view
        PASS [   0.052s] ( 66/154) contextra-engine::commit_semantics t_out_wal_fsync_eio_is_outcome_unknown_and_poisons
        PASS [   0.304s] ( 67/154) contextra-engine::commit_semantics st36_lost_update_rejected
        PASS [   0.355s] ( 68/154) contextra-engine::document_lifecycle delete_document_removes_every_chunk_across_restart
        PASS [   0.596s] ( 69/154) contextra-engine::commit_semantics readers_never_see_a_torn_document
        PASS [   0.303s] ( 70/154) contextra-engine::document_lifecycle get_reads_latest_committed_state
        PASS [   0.305s] ( 71/154) contextra-engine::en_regressions foreign_principal_sees_nothing
        PASS [   0.311s] ( 72/154) contextra-engine::document_lifecycle replace_document_drops_stale_chunks_and_is_all_or_nothing
        PASS [   0.323s] ( 73/154) contextra-engine::en_regressions search_wrong_dim_is_rejected
        PASS [   0.331s] ( 74/154) contextra-engine::en_regressions search_with_huge_k_is_rejected_not_panicking
        PASS [   0.661s] ( 75/154) contextra-engine::en_regressions p4_reopen_from_segments_and_wal_gap_matches_live_text_search
        PASS [   0.299s] ( 76/154) contextra-engine::erase erase_accepted_reports_retired
        PASS [   0.351s] ( 77/154) contextra-engine::en_regressions taint_excluded_before_topk_after_reopen
        PASS [   0.395s] ( 78/154) contextra-engine::erase doc_stays_writable_after_cutover
        PASS [   0.343s] ( 79/154) contextra-engine::erase erase_dead_slot_is_rejected_and_blocks_nothing
        PASS [   0.431s] ( 80/154) contextra-engine::erase erase_document_purged_removes_bytes
        PASS [   0.594s] ( 81/154) contextra-engine::erase erase_all_slots_leaves_deletable_doc
        PASS [   0.320s] ( 82/154) contextra-engine::erase erase_slots_survives_reopen
        PASS [   6.981s] ( 83/154) contextra-engine collection::purge_tests::erase_liest_nur_eigene_datensaetze
        PASS [   0.328s] ( 84/154) contextra-engine::erase erase_slots_then_delete_and_upsert_succeed
        PASS [   0.345s] ( 85/154) contextra-engine::erase gate_survives_cutover
        PASS [   0.309s] ( 86/154) contextra-engine::erase recreated_doc_stays_writable
        PASS [   0.395s] ( 87/154) contextra-engine::erase purge_retired_with_marks_covers_all_retired_versions
        PASS [   0.349s] ( 88/154) contextra-engine::erase upsert_between_marks_and_erase_is_covered
        PASS [   0.818s] ( 89/154) contextra-engine::erase purge_retired_removes_soft_deleted_and_overwritten_versions
        PASS [   0.318s] ( 90/154) contextra-engine::erase version_never_reused_after_delete
        PASS [   0.422s] ( 91/154) contextra-engine::erase_generations erase_nach_delete_vor_verdichtung
        PASS [   0.462s] ( 92/154) contextra-engine::erase_generations erase_nach_verdichtung_entfernt_alte_generation
        PASS [   0.879s] ( 93/154) contextra-engine::erase_generations erase_nach_neustart_zwischen_verdichtung_und_erase
        PASS [   0.584s] ( 94/154) contextra-engine::erase_generations erase_nach_zwei_verdichtungen
        PASS [   0.644s] ( 95/154) contextra-engine::erase_generations purge_retired_nach_verdichtung_entfernt_alte_generation
        PASS [   0.632s] ( 96/154) contextra-engine::erase_generations quelle_nach_erase_purged_und_wieder_loeschbar
        PASS [   0.905s] ( 97/154) contextra-engine::erase_residue erase_unter_64_toten_eintraegen_hinterlaesst_keine_csg2_reste_nach_flush
        PASS [   0.375s] ( 98/154) contextra-engine::erase_residue wp2_quarantine_blocker_returns_outcome_unknown_never_silent_ok
        PASS [   1.493s] ( 99/154) contextra-engine::erase_residue wp1_erase_residue_scan_after_update_flush_checkpoint
        PASS [   0.679s] (100/154) contextra-engine::erase_residue wp5_negative_probe_without_purge_detects_canary
        PASS [   0.576s] (101/154) contextra-engine::erase_residue wp5b_parallel_delete_and_search_never_returns_erased_after_gated
        PASS [   0.060s] (102/154) contextra-engine::erase_residue wp5c_crash_during_delete_resumes_to_zero_hits
        PASS [   0.347s] (103/154) contextra-engine::filter_metadata_eval filter_applies_before_topk
        PASS [   1.066s] (104/154) contextra-engine::erase_residue wp5a_canary_zero_hits_after_restart
        PASS [   0.385s] (105/154) contextra-engine::filter_metadata_eval filter_operators_and_bounds
        PASS [   0.388s] (106/154) contextra-engine::filter_metadata_eval filter_survives_reopen
        PASS [   0.090s] (107/154) contextra-engine::install_key_open open_auf_neuem_pfad_gelingt
        PASS [   0.011s] (108/154) contextra-engine::integration collection_differential_oracle::test_collection_search_differential_against_oracle
        PASS [   0.010s] (109/154) contextra-engine::integration collection_differential_oracle::test_tie_breaking_total_order_oracle
        PASS [   0.011s] (110/154) contextra-engine::integration collection_tenant_isolation_veto_f10::test_veto_f10_doc_id_namespace_isolation
        PASS [   0.010s] (111/154) contextra-engine::integration collection_tenant_isolation_veto_f10::test_veto_f10_namespace_never_from_search_params
        PASS [   0.353s] (112/154) contextra-engine::integration portierte_invarianten::fehlender_vektor_folgt_der_degradationspolitik
        PASS [   0.263s] (113/154) contextra-engine::integration portierte_invarianten::fehlerpfade_liefern_typisierte_fehler
        PASS [   0.969s] (114/154) contextra-engine::integration portierte_invarianten::gleiche_folge_liefert_bitgleiche_rangfolge
        PASS [   0.460s] (115/154) contextra-engine::integration portierte_invarianten::handles_teilen_den_stand_unter_nebenlaeufigen_schreibern
        PASS [   0.365s] (116/154) contextra-engine::integration portierte_invarianten::nachgereichter_vektor_belebt_nichts_wieder
        PASS [   2.156s] (117/154) contextra-engine::key_provider key_provider_und_change_passphrase_am_engine_pfad
        PASS [   0.430s] (118/154) contextra-engine::open_report gekuerztes_wal_ende_wird_herausgegeben
        PASS [   0.331s] (119/154) contextra-engine::open_report sauberer_start_meldet_keinen_verlust
        PASS [   0.010s] (120/154) contextra-engine::relation_erasure_conformance blind_relation_scanner_fails_positive_control
        PASS [   0.010s] (121/154) contextra-engine::relation_erasure_conformance c1_idempotence
        PASS [   0.011s] (122/154) contextra-engine::relation_erasure_conformance c2_resumption
        PASS [   0.010s] (123/154) contextra-engine::relation_erasure_conformance c3_scope_isolation
        PASS [   0.010s] (124/154) contextra-engine::relation_erasure_conformance c4_witness_honesty
        PASS [   0.011s] (125/154) contextra-engine::relation_erasure_conformance c5_fault_injection
        PASS [   0.011s] (126/154) contextra-engine::relation_erasure_conformance c6_cancel_safety
        PASS [   0.010s] (127/154) contextra-engine::relation_erasure_conformance c7_gate_respect
        PASS [   0.011s] (128/154) contextra-engine::relation_erasure_conformance k1_gate_idempotent
        PASS [   0.010s] (129/154) contextra-engine::relation_erasure_conformance k2_determinism
        PASS [   0.100s] (130/154) contextra-engine::relations acl_verbirgt_relationen
        PASS [   0.155s] (131/154) contextra-engine::relations delete_cascade_ist_transitiv_und_laesst_unbeteiligte
        PASS [   6.140s] (132/154) contextra-engine::filter_metadata_eval filtered_search_matches_flat_scan_postfilter
        PASS [   0.800s] (133/154) contextra-engine::relations erase_cascade_erfasst_bereits_zurueckgezogene_ableitungen
        PASS [   0.987s] (134/154) contextra-engine::relations erase_cascade_erfasst_zurueckgezogene_ableitungen_nach_neustart
        PASS [   0.098s] (135/154) contextra-engine::relations gueltigkeits_und_kenntniszeit_filtern_unabhaengig
        PASS [   0.111s] (136/154) contextra-engine::relations hyperkante_ist_von_jedem_mitglied_auffindbar
        PASS [   0.116s] (137/154) contextra-engine::relations pathrag_findet_mehrschrittpfad_mit_belegen_und_achtet_richtung
        PASS [   0.885s] (138/154) contextra-engine::relations erase_cascade_purged_entfernt_ableitungen_auch_nach_neustart
        PASS [   0.141s] (139/154) contextra-engine::relations relationen_ueberstehen_kompaktierung_mit_neuen_slots
        PASS [   0.102s] (140/154) contextra-engine::relations ungueltige_relation_wird_vor_dem_commit_abgelehnt
        PASS [   0.114s] (141/154) contextra-engine::relations upsert_ersetzt_und_delete_entfernt_relationen
        PASS [   0.099s] (142/154) contextra-engine::upsert_batch upsert_batch_alles_oder_nichts_duplikat_und_limit
        PASS [   0.355s] (143/154) contextra-engine::relations relationen_ueberstehen_neustart
        PASS [   0.068s] (144/154) contextra-engine::upsert_batch upsert_batch_idempotenz_ein_commit_und_crash_praefix
        PASS [   0.422s] (145/154) contextra-engine::upsert_batch upsert_batch_differenztest_gegen_einzel_upserts
        PASS [   0.923s] (146/154) contextra-engine::v3e_red bm25_scores_independent_of_hidden_docs
        PASS [   0.357s] (147/154) contextra-engine::v3e_red delete_document_removes_every_chunk_across_restart
        PASS [   0.290s] (148/154) contextra-engine::v3e_red erase_and_recall_and_reembed_e2e
        PASS [   0.313s] (149/154) contextra-engine::v3e_red get_and_explain_hidden_doc_is_not_found
        PASS [   0.388s] (150/154) contextra-engine::v3e_red st36_lost_update_rejected
        PASS [   0.350s] (151/154) contextra-engine::v3e_red vectors_survive_close_reopen
        FAIL [  30.122s] (152/154) contextra-engine::erase upsert_waehrend_purge_retired_geht_nicht_verloren
  stdout ───

    running 1 test
    test upsert_waehrend_purge_retired_geht_nicht_verloren ... FAILED

    failures:

    failures:
        upsert_waehrend_purge_retired_geht_nicht_verloren

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 14 filtered out; finished in 30.11s

  stderr ───

    thread 'upsert_waehrend_purge_retired_geht_nicht_verloren' panicked at crates/contextra-engine/tests/erase.rs:515:48:
    called `Result::unwrap()` on an `Err` value: Internal("Scanner: Storage error: manifest locked during synchronous segment scan")
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [  27.573s] (153/154) contextra-engine::upsert_erase_100_rounds gate_a3_hundert_runden_nebenlaeufiges_upsert_und_erase
        PASS [  47.818s] (154/154) contextra-engine::erase upsert_waehrend_erase_geht_nicht_verloren
────────────
     Summary [  55.457s] 154 tests run: 153 passed, 1 failed, 1 skipped
        FAIL [  30.122s] (152/154) contextra-engine::erase upsert_waehrend_purge_retired_geht_nicht_verloren
error: test run failed
```

## `stress_build__contextra` - ABGEBROCHEN

Abbruch durch Signal SIGTERM

```

$ cargo test --release -p contextra --locked --no-fail-fast --no-run --lib --test ps_kernfehler --test ps_speicher --test ps_speicher_alloc --test ps_ingest --test ps_loeschen --test api_surface --test key_provider
   Compiling contextra-sys v0.1.0 (<REPO>/crates/contextra-sys)
   Compiling contextra-crypto v0.1.0 (<REPO>/crates/contextra-crypto)
   Compiling contextra-vector v0.1.0 (<REPO>/crates/contextra-vector)
   Compiling contextra-store v0.1.0 (<REPO>/crates/contextra-store)
```

## `stress__contextra__par_1` - ABGEBROCHEN

Abbruch durch Signal SIGTERM

## `stress__contextra__t1_2` - ABGEBROCHEN

Abbruch durch Signal SIGTERM

## `stress__contextra__t2n_3` - ABGEBROCHEN

Abbruch durch Signal SIGTERM

## `stress_doc__contextra` - ABGEBROCHEN

Abbruch durch Signal SIGTERM

## `stress_build__adapt` - ABGEBROCHEN

Abbruch durch Signal SIGTERM

## `stress__adapt__par_1` - ABGEBROCHEN

Abbruch durch Signal SIGTERM

## `stress__adapt__t1_2` - ABGEBROCHEN

Abbruch durch Signal SIGTERM

## `stress__adapt__t2n_3` - ABGEBROCHEN

Abbruch durch Signal SIGTERM

## `stress_doc__adapt` - ABGEBROCHEN

Abbruch durch Signal SIGTERM

## `stress_build__arch-tests` - ABGEBROCHEN

Abbruch durch Signal SIGTERM

## `stress__arch-tests__par_1` - ABGEBROCHEN

Abbruch durch Signal SIGTERM

## `stress__arch-tests__t1_2` - ABGEBROCHEN

Abbruch durch Signal SIGTERM

## `stress__arch-tests__t2n_3` - ABGEBROCHEN

Abbruch durch Signal SIGTERM

## `stress_doc__arch-tests` - ABGEBROCHEN

Abbruch durch Signal SIGTERM

## `stress_build__bench` - ABGEBROCHEN

Abbruch durch Signal SIGTERM

## `stress__bench__par_1` - ABGEBROCHEN

Abbruch durch Signal SIGTERM

## `stress__bench__t1_2` - ABGEBROCHEN

Abbruch durch Signal SIGTERM

## `stress__bench__t2n_3` - ABGEBROCHEN

Abbruch durch Signal SIGTERM

## `stress_doc__bench` - ABGEBROCHEN

Abbruch durch Signal SIGTERM

## `stress_build__checkpoint` - ABGEBROCHEN

Abbruch durch Signal SIGTERM

## `stress__checkpoint__par_1` - ABGEBROCHEN

Abbruch durch Signal SIGTERM

## `stress__checkpoint__t1_2` - ABGEBROCHEN

Abbruch durch Signal SIGTERM

## `stress__checkpoint__t2n_3` - ABGEBROCHEN

Abbruch durch Signal SIGTERM

## `stress_doc__checkpoint` - ABGEBROCHEN

Abbruch durch Signal SIGTERM

## `stress_build__e2e` - ABGEBROCHEN

Abbruch durch Signal SIGTERM

## `stress__e2e__par_1` - ABGEBROCHEN

Abbruch durch Signal SIGTERM

## `stress__e2e__t1_2` - ABGEBROCHEN

Abbruch durch Signal SIGTERM

## `stress__e2e__t2n_3` - ABGEBROCHEN

Abbruch durch Signal SIGTERM

## `stress_doc__e2e` - ABGEBROCHEN

Abbruch durch Signal SIGTERM

## `stress_build__storebench` - ABGEBROCHEN

Abbruch durch Signal SIGTERM

## `stress__storebench__par_1` - ABGEBROCHEN

Abbruch durch Signal SIGTERM

## `stress__storebench__t1_2` - ABGEBROCHEN

Abbruch durch Signal SIGTERM

## `stress__storebench__t2n_3` - ABGEBROCHEN

Abbruch durch Signal SIGTERM

## `stress_doc__storebench` - ABGEBROCHEN

Abbruch durch Signal SIGTERM

## `stress__engine__par_4` - UNGUELTIG

154 Tests (par#4), 0 rot, 1 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build], 1 Waermepause(n): Zeitgrenzen in Tests nicht wertbar | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar)

```

##### par#4: cargo nextest run --release -p contextra-engine --locked --no-fail-fast --retries 0 --color never --status-level pass --no-tests pass --features test-utils --lib --test relations --test integration --test document_lifecycle --test v3e_red --test catalog --test en_regressions --test commit_crash --test commit_semantics --test erase --test erase_residue --test install_key_open --test filter_metadata_eval --test open_report --test erase_generations --test key_provider --test loom_vis_table --test loom_cutover_snapshot --test relation_erasure_conformance --test upsert_erase_100_rounds --test upsert_batch
    Finished `release` profile [optimized] target(s) in 0.26s
────────────
 Nextest run ID 7bdf6eb5-e399-4c19-b6e4-0e370f2ff548 with nextest profile: default
    Starting 154 tests across 21 binaries (1 test skipped)
        PASS [   0.016s] (  1/154) contextra-engine apply::decode_tests::manifest_key_parsing_separates_foreign_from_corrupt
        PASS [   0.016s] (  2/154) contextra-engine apply::metadata::tests::metadata_index_evaluates_all_operators_and_remaps
        PASS [   0.020s] (  3/154) contextra-engine apply::decode_tests::corrupt_record_is_not_skipped
        PASS [   0.020s] (  4/154) contextra-engine apply::freeze_delta_tests::cutover_frame_rekeys_view
        PASS [   0.020s] (  5/154) contextra-engine apply::freeze_delta_tests::freeze_delta_contains_only_changes_since
        PASS [   0.025s] (  6/154) contextra-engine apply::freeze_delta_tests::p4_restore_uses_segment_postings_on_fp_match_and_falls_back_on_mismatch
        PASS [   0.015s] (  7/154) contextra-engine apply::metadata::tests::zahlen_werden_exakt_verglichen_und_normalisiert
        PASS [   0.016s] (  8/154) contextra-engine apply::views::tests::stale_build_keeps_dirty
        PASS [   0.018s] (  9/154) contextra-engine apply::views::text_view_tests::bereinigung_wartet_auf_den_aeltesten_leser
        PASS [   0.017s] ( 10/154) contextra-engine apply::views::text_view_tests::erase_bereinigt_auch_unter_der_schwelle
        PASS [   0.019s] ( 11/154) contextra-engine apply::views::text_view_tests::erase_respektiert_aeltesten_leser
        PASS [   0.018s] ( 12/154) contextra-engine apply::views::text_view_tests::freeze_enthaelt_keine_retirten_slots
        PASS [   0.017s] ( 13/154) contextra-engine apply::views::text_view_tests::restore_segment_postings_gleicht_tail
        PASS [   0.019s] ( 14/154) contextra-engine apply::views::text_view_tests::stats_over_gleicht_corpus_stats_over_nach_insert_purge_und_remap
        PASS [   0.015s] ( 15/154) contextra-engine apply::vis_table::tests::overflow_pages_support_insert_retire_and_snapshots
        PASS [   0.015s] ( 16/154) contextra-engine collection::doc_locks::tests::purge_many_dedupliziert_streifen_ohne_selbst_deadlock
        PASS [   0.016s] ( 17/154) contextra-engine collection::doc_locks::tests::purge_many_gegenlaeufige_reihenfolge_ohne_deadlock
        PASS [   0.092s] ( 18/154) contextra-engine apply::cutover_tests::compact_collection_rekeys_engine_view_live_and_after_replay
        PASS [   0.045s] ( 19/154) contextra-engine collection::doc_locks::tests::exklusiv_sperrt_geteilt_und_geteilte_teilen
        PASS [   0.175s] ( 20/154) contextra-engine collection::purge_tests::older_generations_liest_jede_seite_einmal
        PASS [   0.173s] ( 21/154) contextra-engine collection::search_slots_tests::cutover_einzel_nutzt_previous_ohne_retry
        PASS [   0.171s] ( 22/154) contextra-engine collection::search_slots_tests::cutover_zwischen_pin_und_sicht_leert_scope_nicht
        PASS [   0.220s] ( 23/154) contextra-engine collection::search_slots_tests::cutover_ueberlappend_retry_und_limit_conflict
        PASS [   0.320s] ( 24/154) contextra-engine apply::views::tests::hnsw_catches_up_without_blocking_commit
        PASS [   0.099s] ( 25/154) contextra-engine collection::search_slots_tests::fremder_mandant_wartet_nicht
        PASS [   0.148s] ( 26/154) contextra-engine collection::search_slots_tests::get_bleibt_bei_cutover_konsistent
        PASS [   0.096s] ( 27/154) contextra-engine collection::tests::bulk_failure_keeps_error_class
        PASS [   0.232s] ( 28/154) contextra-engine collection::search_slots_tests::platz_gehoert_dem_blocking_task
        PASS [   0.167s] ( 29/154) contextra-engine collection::search_slots_tests::wartende_suche_haelt_keinen_pin
        PASS [   0.537s] ( 30/154) contextra-engine apply::views::tests::hnsw_union_flat_matches_exact_scan
        PASS [   0.011s] ( 31/154) contextra-engine commit::prepare::tests::duplicate_chunk_index_is_invalid_input
        PASS [   0.011s] ( 32/154) contextra-engine commit::prepare::tests::prepare_write_handles_fcw_noop_and_manifest_only
        PASS [   0.012s] ( 33/154) contextra-engine commit::prepare::tests::validate_write_rejects_invalid_inputs
        PASS [   0.011s] ( 34/154) contextra-engine commit::prepare::tests::write_with_foreign_collection_is_invalid_input
        PASS [   0.011s] ( 35/154) contextra-engine commit::prepare::tests::write_with_reserved_ctx_metadata_prefix_is_invalid_input
        PASS [   0.011s] ( 36/154) contextra-engine commit::tests::commit_outcome_unknown_keeps_class
        PASS [   0.011s] ( 37/154) contextra-engine compute_pool::tests::compute_pool_ein_kern_bypass_funktioniert
        PASS [   0.012s] ( 38/154) contextra-engine compute_pool::tests::compute_pool_l2_verdraengt_l1_nicht
        PASS [   0.011s] ( 39/154) contextra-engine compute_pool::tests::compute_pool_micro_hat_genau_ein_permit
        PASS [   0.011s] ( 40/154) contextra-engine erasure::kernel::tests::never_cancel_unthrottled_and_erasure_id_are_deterministic
        PASS [   0.185s] ( 41/154) contextra-engine collection::tests::compact_now_verdichtet_trotz_unterschrittener_schwelle
        PASS [   0.168s] ( 42/154) contextra-engine collection::tests::suche_stoesst_hnsw_aufbau_an
        PASS [   0.043s] ( 43/154) contextra-engine packer::tests::empty_budget_dedup_edges_first_and_trimming
        PASS [   0.211s] ( 44/154) contextra-engine collection::tests::compaction_triggers_at_retired_ratio
        PASS [   0.040s] ( 45/154) contextra-engine packer::tests::marker_in_text_yields_other_marker
        PASS [   0.040s] ( 46/154) contextra-engine packer::tests::recall_is_byte_stable_and_respects_budget
        PASS [   0.012s] ( 47/154) contextra-engine relations::path::tests::find_paths_stoppable_immediate_cancel_returns_empty_with_flag
        PASS [   0.013s] ( 48/154) contextra-engine relations::path::tests::find_paths_stoppable_respects_stride_and_returns_anytime_results
        PASS [   0.012s] ( 49/154) contextra-engine search::fusion::tests::fuse_weighted_combines_signals_and_breaks_ties_deterministically
        PASS [   0.594s] ( 50/154) contextra-engine collection::search_slots_tests::suche_blockiert_executor_nicht
        PASS [   0.079s] ( 51/154) contextra-engine::catalog unknown_collection_is_not_found
        PASS [   0.288s] ( 52/154) contextra-engine::catalog other_fingerprint_is_model_mismatch
        PASS [   0.047s] ( 53/154) contextra-engine::commit_crash one_fsync_per_document
        PASS [   0.384s] ( 54/154) contextra-engine::catalog second_tenant_collection_accepts_writes
        PASS [   0.396s] ( 55/154) contextra-engine::catalog collection_is_found_after_reopen
        PASS [   0.401s] ( 56/154) contextra-engine::catalog acl_survives_clean_reopen
        PASS [   0.818s] ( 57/154) contextra-engine::commit_crash insert_is_atomic_and_durable_at_every_crash_point
        PASS [   0.798s] ( 58/154) contextra-engine::commit_crash upsert_crash_keeps_old_or_new_never_mixed
        PASS [   0.838s] ( 59/154) contextra-engine::commit_semantics disjoint_documents_both_commit
        PASS [   0.879s] ( 60/154) contextra-engine::commit_semantics erase_document_survives_restart
        PASS [   0.494s] ( 61/154) contextra-engine::commit_semantics late_vector_is_not_noop
        PASS [   0.052s] ( 62/154) contextra-engine::commit_semantics t_out_wal_fsync_eio_is_outcome_unknown_and_poisons
        PASS [   0.520s] ( 63/154) contextra-engine::commit_semantics one_commit_updates_every_view
        PASS [   0.478s] ( 64/154) contextra-engine::commit_semantics st36_lost_update_rejected
        PASS [   1.362s] ( 65/154) contextra-engine::commit_semantics delete_races_cutover
        PASS [   0.725s] ( 66/154) contextra-engine::commit_semantics readers_never_see_a_torn_document
        PASS [   0.368s] ( 67/154) contextra-engine::document_lifecycle get_reads_latest_committed_state
        PASS [   0.429s] ( 68/154) contextra-engine::document_lifecycle delete_document_removes_every_chunk_across_restart
        PASS [   0.408s] ( 69/154) contextra-engine::en_regressions foreign_principal_sees_nothing
        PASS [   0.408s] ( 70/154) contextra-engine::document_lifecycle replace_document_drops_stale_chunks_and_is_all_or_nothing
        PASS [   0.389s] ( 71/154) contextra-engine::en_regressions search_with_huge_k_is_rejected_not_panicking
        PASS [   0.396s] ( 72/154) contextra-engine::en_regressions search_wrong_dim_is_rejected
        PASS [   0.425s] ( 73/154) contextra-engine::en_regressions taint_excluded_before_topk_after_reopen
        PASS [   0.467s] ( 74/154) contextra-engine::erase doc_stays_writable_after_cutover
        PASS [   0.347s] ( 75/154) contextra-engine::erase erase_accepted_reports_retired
        PASS [   0.836s] ( 76/154) contextra-engine::en_regressions p4_reopen_from_segments_and_wal_gap_matches_live_text_search
        PASS [   0.406s] ( 77/154) contextra-engine::erase erase_dead_slot_is_rejected_and_blocks_nothing
        PASS [   0.493s] ( 78/154) contextra-engine::erase erase_document_purged_removes_bytes
        PASS [   0.406s] ( 79/154) contextra-engine::erase erase_slots_survives_reopen
        PASS [   0.734s] ( 80/154) contextra-engine::erase erase_all_slots_leaves_deletable_doc
        PASS [   0.421s] ( 81/154) contextra-engine::erase erase_slots_then_delete_and_upsert_succeed
        PASS [   3.739s] ( 82/154) contextra-engine collection::search_slots_tests::punktpruefung_gleicht_vollem_scope
        PASS [   0.465s] ( 83/154) contextra-engine::erase gate_survives_cutover
        PASS [   0.388s] ( 84/154) contextra-engine::erase recreated_doc_stays_writable
        PASS [   0.520s] ( 85/154) contextra-engine::erase purge_retired_with_marks_covers_all_retired_versions
        PASS [   0.481s] ( 86/154) contextra-engine::erase upsert_between_marks_and_erase_is_covered
        PASS [   0.436s] ( 87/154) contextra-engine::erase version_never_reused_after_delete
        PASS [   1.090s] ( 88/154) contextra-engine::erase purge_retired_removes_soft_deleted_and_overwritten_versions
        PASS [   0.565s] ( 89/154) contextra-engine::erase_generations erase_nach_delete_vor_verdichtung
        PASS [   5.000s] ( 90/154) contextra-engine apply::freeze_delta_tests::prop_freeze_at_and_delta_match_vis_table
        PASS [   0.647s] ( 91/154) contextra-engine::erase_generations erase_nach_verdichtung_entfernt_alte_generation
        PASS [   1.323s] ( 92/154) contextra-engine::erase_generations erase_nach_neustart_zwischen_verdichtung_und_erase
        PASS [   0.888s] ( 93/154) contextra-engine::erase_generations erase_nach_zwei_verdichtungen
        PASS [   0.870s] ( 94/154) contextra-engine::erase_generations quelle_nach_erase_purged_und_wieder_loeschbar
        PASS [   0.977s] ( 95/154) contextra-engine::erase_generations purge_retired_nach_verdichtung_entfernt_alte_generation
        PASS [   0.535s] ( 96/154) contextra-engine::erase_residue wp2_quarantine_blocker_returns_outcome_unknown_never_silent_ok
        PASS [   1.257s] ( 97/154) contextra-engine::erase_residue erase_unter_64_toten_eintraegen_hinterlaesst_keine_csg2_reste_nach_flush
        PASS [   0.081s] ( 98/154) contextra-engine::erase_residue wp5c_crash_during_delete_resumes_to_zero_hits
        PASS [   0.907s] ( 99/154) contextra-engine::erase_residue wp5_negative_probe_without_purge_detects_canary
        PASS [   0.564s] (100/154) contextra-engine::erase_residue wp5b_parallel_delete_and_search_never_returns_erased_after_gated
        PASS [   0.464s] (101/154) contextra-engine::filter_metadata_eval filter_applies_before_topk
        PASS [   0.470s] (102/154) contextra-engine::filter_metadata_eval filter_operators_and_bounds
        PASS [   1.306s] (103/154) contextra-engine::erase_residue wp5a_canary_zero_hits_after_restart
        PASS [   0.011s] (104/154) contextra-engine::integration collection_differential_oracle::test_collection_search_differential_against_oracle
        PASS [   0.010s] (105/154) contextra-engine::integration collection_differential_oracle::test_tie_breaking_total_order_oracle
        PASS [   0.011s] (106/154) contextra-engine::integration collection_tenant_isolation_veto_f10::test_veto_f10_doc_id_namespace_isolation
        PASS [   0.011s] (107/154) contextra-engine::integration collection_tenant_isolation_veto_f10::test_veto_f10_namespace_never_from_search_params
        PASS [   0.100s] (108/154) contextra-engine::install_key_open open_auf_neuem_pfad_gelingt
        PASS [   0.483s] (109/154) contextra-engine::filter_metadata_eval filter_survives_reopen
        PASS [   0.324s] (110/154) contextra-engine::integration portierte_invarianten::fehlerpfade_liefern_typisierte_fehler
        PASS [   1.930s] (111/154) contextra-engine::erase_residue wp1_erase_residue_scan_after_update_flush_checkpoint
        PASS [   0.414s] (112/154) contextra-engine::integration portierte_invarianten::fehlender_vektor_folgt_der_degradationspolitik
        PASS [   1.379s] (113/154) contextra-engine::integration portierte_invarianten::nachgereichter_vektor_belebt_nichts_wieder
        PASS [   1.383s] (114/154) contextra-engine::integration portierte_invarianten::handles_teilen_den_stand_unter_nebenlaeufigen_schreibern
        PASS [   1.841s] (115/154) contextra-engine::integration portierte_invarianten::gleiche_folge_liefert_bitgleiche_rangfolge
        PASS [   0.010s] (116/154) contextra-engine::relation_erasure_conformance blind_relation_scanner_fails_positive_control
        PASS [   0.011s] (117/154) contextra-engine::relation_erasure_conformance c1_idempotence
        PASS [   0.012s] (118/154) contextra-engine::relation_erasure_conformance c2_resumption
        PASS [   0.011s] (119/154) contextra-engine::relation_erasure_conformance c3_scope_isolation
        PASS [   0.011s] (120/154) contextra-engine::relation_erasure_conformance c4_witness_honesty
        PASS [   0.011s] (121/154) contextra-engine::relation_erasure_conformance c5_fault_injection
        PASS [   0.012s] (122/154) contextra-engine::relation_erasure_conformance c6_cancel_safety
        PASS [   0.012s] (123/154) contextra-engine::relation_erasure_conformance c7_gate_respect
        PASS [   0.011s] (124/154) contextra-engine::relation_erasure_conformance k1_gate_idempotent
        PASS [   0.011s] (125/154) contextra-engine::relation_erasure_conformance k2_determinism
        PASS [   0.128s] (126/154) contextra-engine::relations acl_verbirgt_relationen
        PASS [   0.445s] (127/154) contextra-engine::open_report sauberer_start_meldet_keinen_verlust
        PASS [   0.464s] (128/154) contextra-engine::open_report gekuerztes_wal_ende_wird_herausgegeben
        PASS [   0.193s] (129/154) contextra-engine::relations delete_cascade_ist_transitiv_und_laesst_unbeteiligte
        PASS [   9.997s] (130/154) contextra-engine collection::purge_tests::erase_liest_nur_eigene_datensaetze
        PASS [   0.197s] (131/154) contextra-engine::relations gueltigkeits_und_kenntniszeit_filtern_unabhaengig
        PASS [   0.132s] (132/154) contextra-engine::relations hyperkante_ist_von_jedem_mitglied_auffindbar
        PASS [   0.141s] (133/154) contextra-engine::relations pathrag_findet_mehrschrittpfad_mit_belegen_und_achtet_richtung
        PASS [   1.160s] (134/154) contextra-engine::relations erase_cascade_erfasst_bereits_zurueckgezogene_ableitungen
        PASS [   0.198s] (135/154) contextra-engine::relations relationen_ueberstehen_kompaktierung_mit_neuen_slots
        PASS [   0.109s] (136/154) contextra-engine::relations ungueltige_relation_wird_vor_dem_commit_abgelehnt
        PASS [   3.128s] (137/154) contextra-engine::key_provider key_provider_und_change_passphrase_am_engine_pfad
        PASS [   1.192s] (138/154) contextra-engine::relations erase_cascade_purged_entfernt_ableitungen_auch_nach_neustart
        PASS [   1.360s] (139/154) contextra-engine::relations erase_cascade_erfasst_zurueckgezogene_ableitungen_nach_neustart
        PASS [   0.054s] (140/154) contextra-engine::upsert_batch upsert_batch_idempotenz_ein_commit_und_crash_praefix
        PASS [   0.103s] (141/154) contextra-engine::upsert_batch upsert_batch_alles_oder_nichts_duplikat_und_limit
        PASS [   0.144s] (142/154) contextra-engine::relations upsert_ersetzt_und_delete_entfernt_relationen
        PASS [   0.392s] (143/154) contextra-engine::relations relationen_ueberstehen_neustart
        PASS [   0.270s] (144/154) contextra-engine::upsert_batch upsert_batch_differenztest_gegen_einzel_upserts
        PASS [   0.326s] (145/154) contextra-engine::v3e_red delete_document_removes_every_chunk_across_restart
        PASS [   0.334s] (146/154) contextra-engine::v3e_red erase_and_recall_and_reembed_e2e
        PASS [   0.334s] (147/154) contextra-engine::v3e_red get_and_explain_hidden_doc_is_not_found
        PASS [   0.682s] (148/154) contextra-engine::v3e_red bm25_scores_independent_of_hidden_docs
        PASS [   0.335s] (149/154) contextra-engine::v3e_red st36_lost_update_rejected
        PASS [   0.346s] (150/154) contextra-engine::v3e_red vectors_survive_close_reopen
        PASS [   6.997s] (151/154) contextra-engine::filter_metadata_eval filtered_search_matches_flat_scan_postfilter
        PASS [  34.790s] (152/154) contextra-engine::upsert_erase_100_rounds gate_a3_hundert_runden_nebenlaeufiges_upsert_und_erase

# [THERMAL] Pause bei 85.2 C >= 85.0 C
        SLOW [> 60.000s] (───────) contextra-engine::erase upsert_waehrend_purge_retired_geht_nicht_verloren
        SLOW [> 60.000s] (───────) contextra-engine::erase upsert_waehrend_erase_geht_nicht_verloren

# [THERMAL] Fortgesetzt bei 76.9 C nach 122 s
        PASS [ 166.524s] (153/154) contextra-engine::erase upsert_waehrend_purge_retired_geht_nicht_verloren
        PASS [ 172.011s] (154/154) contextra-engine::erase upsert_waehrend_erase_geht_nicht_verloren
────────────
     Summary [ 176.064s] 154 tests run: 154 passed (2 slow), 1 skipped
```

## `stress__engine__t1_5` - UNGUELTIG

154 Tests (t1#5), 0 rot, 1 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar)

```

##### t1#5: cargo nextest run --release -p contextra-engine --locked --no-fail-fast --retries 0 --color never --status-level pass --no-tests pass --features test-utils --lib --test relations --test integration --test document_lifecycle --test v3e_red --test catalog --test en_regressions --test commit_crash --test commit_semantics --test erase --test erase_residue --test install_key_open --test filter_metadata_eval --test open_report --test erase_generations --test key_provider --test loom_vis_table --test loom_cutover_snapshot --test relation_erasure_conformance --test upsert_erase_100_rounds --test upsert_batch --test-threads 1
   Compiling contextra-store v0.1.0 (<REPO>/crates/contextra-store)
   Compiling contextra-engine v0.1.0 (<REPO>/crates/contextra-engine)
    Finished `release` profile [optimized] target(s) in 12m 14s
────────────
 Nextest run ID f633a7bd-faae-4cc1-b817-f939dd60a521 with nextest profile: default
    Starting 154 tests across 21 binaries (1 test skipped)
        PASS [   0.092s] (  1/154) contextra-engine apply::cutover_tests::compact_collection_rekeys_engine_view_live_and_after_replay
        PASS [   0.010s] (  2/154) contextra-engine apply::decode_tests::corrupt_record_is_not_skipped
        PASS [   0.010s] (  3/154) contextra-engine apply::decode_tests::manifest_key_parsing_separates_foreign_from_corrupt
        PASS [   0.013s] (  4/154) contextra-engine apply::freeze_delta_tests::cutover_frame_rekeys_view
        PASS [   0.013s] (  5/154) contextra-engine apply::freeze_delta_tests::freeze_delta_contains_only_changes_since
        PASS [   0.014s] (  6/154) contextra-engine apply::freeze_delta_tests::p4_restore_uses_segment_postings_on_fp_match_and_falls_back_on_mismatch
        PASS [   4.168s] (  7/154) contextra-engine apply::freeze_delta_tests::prop_freeze_at_and_delta_match_vis_table
        PASS [   0.011s] (  8/154) contextra-engine apply::metadata::tests::metadata_index_evaluates_all_operators_and_remaps
        PASS [   0.010s] (  9/154) contextra-engine apply::metadata::tests::zahlen_werden_exakt_verglichen_und_normalisiert
        PASS [   0.315s] ( 10/154) contextra-engine apply::views::tests::hnsw_catches_up_without_blocking_commit
        PASS [   0.530s] ( 11/154) contextra-engine apply::views::tests::hnsw_union_flat_matches_exact_scan
        PASS [   0.012s] ( 12/154) contextra-engine apply::views::tests::stale_build_keeps_dirty
        PASS [   0.013s] ( 13/154) contextra-engine apply::views::text_view_tests::bereinigung_wartet_auf_den_aeltesten_leser
        PASS [   0.012s] ( 14/154) contextra-engine apply::views::text_view_tests::erase_bereinigt_auch_unter_der_schwelle
        PASS [   0.012s] ( 15/154) contextra-engine apply::views::text_view_tests::erase_respektiert_aeltesten_leser
        PASS [   0.013s] ( 16/154) contextra-engine apply::views::text_view_tests::freeze_enthaelt_keine_retirten_slots
        PASS [   0.013s] ( 17/154) contextra-engine apply::views::text_view_tests::restore_segment_postings_gleicht_tail
        PASS [   0.013s] ( 18/154) contextra-engine apply::views::text_view_tests::stats_over_gleicht_corpus_stats_over_nach_insert_purge_und_remap
        PASS [   0.010s] ( 19/154) contextra-engine apply::vis_table::tests::overflow_pages_support_insert_retire_and_snapshots
        PASS [   0.042s] ( 20/154) contextra-engine collection::doc_locks::tests::exklusiv_sperrt_geteilt_und_geteilte_teilen
        PASS [   0.011s] ( 21/154) contextra-engine collection::doc_locks::tests::purge_many_dedupliziert_streifen_ohne_selbst_deadlock
        PASS [   0.012s] ( 22/154) contextra-engine collection::doc_locks::tests::purge_many_gegenlaeufige_reihenfolge_ohne_deadlock
        PASS [   2.485s] ( 23/154) contextra-engine collection::purge_tests::erase_liest_nur_eigene_datensaetze
        PASS [   0.079s] ( 24/154) contextra-engine collection::purge_tests::older_generations_liest_jede_seite_einmal
        PASS [   0.071s] ( 25/154) contextra-engine collection::search_slots_tests::cutover_einzel_nutzt_previous_ohne_retry
        PASS [   0.105s] ( 26/154) contextra-engine collection::search_slots_tests::cutover_ueberlappend_retry_und_limit_conflict
        PASS [   0.091s] ( 27/154) contextra-engine collection::search_slots_tests::cutover_zwischen_pin_und_sicht_leert_scope_nicht
        PASS [   0.048s] ( 28/154) contextra-engine collection::search_slots_tests::fremder_mandant_wartet_nicht
        PASS [   0.072s] ( 29/154) contextra-engine collection::search_slots_tests::get_bleibt_bei_cutover_konsistent
        PASS [   0.174s] ( 30/154) contextra-engine collection::search_slots_tests::platz_gehoert_dem_blocking_task
        PASS [   1.206s] ( 31/154) contextra-engine collection::search_slots_tests::punktpruefung_gleicht_vollem_scope
        PASS [   0.558s] ( 32/154) contextra-engine collection::search_slots_tests::suche_blockiert_executor_nicht
        PASS [   0.129s] ( 33/154) contextra-engine collection::search_slots_tests::wartende_suche_haelt_keinen_pin
        PASS [   0.053s] ( 34/154) contextra-engine collection::tests::bulk_failure_keeps_error_class
        PASS [   0.085s] ( 35/154) contextra-engine collection::tests::compact_now_verdichtet_trotz_unterschrittener_schwelle
        PASS [   0.085s] ( 36/154) contextra-engine collection::tests::compaction_triggers_at_retired_ratio
        PASS [   0.167s] ( 37/154) contextra-engine collection::tests::suche_stoesst_hnsw_aufbau_an
        PASS [   0.010s] ( 38/154) contextra-engine commit::prepare::tests::duplicate_chunk_index_is_invalid_input
        PASS [   0.010s] ( 39/154) contextra-engine commit::prepare::tests::prepare_write_handles_fcw_noop_and_manifest_only
        PASS [   0.010s] ( 40/154) contextra-engine commit::prepare::tests::validate_write_rejects_invalid_inputs
        PASS [   0.010s] ( 41/154) contextra-engine commit::prepare::tests::write_with_foreign_collection_is_invalid_input
        PASS [   0.010s] ( 42/154) contextra-engine commit::prepare::tests::write_with_reserved_ctx_metadata_prefix_is_invalid_input
        PASS [   0.010s] ( 43/154) contextra-engine commit::tests::commit_outcome_unknown_keeps_class
        PASS [   0.010s] ( 44/154) contextra-engine compute_pool::tests::compute_pool_ein_kern_bypass_funktioniert
        PASS [   0.011s] ( 45/154) contextra-engine compute_pool::tests::compute_pool_l2_verdraengt_l1_nicht
        PASS [   0.011s] ( 46/154) contextra-engine compute_pool::tests::compute_pool_micro_hat_genau_ein_permit
        PASS [   0.010s] ( 47/154) contextra-engine erasure::kernel::tests::never_cancel_unthrottled_and_erasure_id_are_deterministic
        PASS [   0.023s] ( 48/154) contextra-engine packer::tests::empty_budget_dedup_edges_first_and_trimming
        PASS [   0.020s] ( 49/154) contextra-engine packer::tests::marker_in_text_yields_other_marker
        PASS [   0.024s] ( 50/154) contextra-engine packer::tests::recall_is_byte_stable_and_respects_budget
        PASS [   0.010s] ( 51/154) contextra-engine relations::path::tests::find_paths_stoppable_immediate_cancel_returns_empty_with_flag
        PASS [   0.011s] ( 52/154) contextra-engine relations::path::tests::find_paths_stoppable_respects_stride_and_returns_anytime_results
        PASS [   0.010s] ( 53/154) contextra-engine search::fusion::tests::fuse_weighted_combines_signals_and_breaks_ties_deterministically
        PASS [   0.165s] ( 54/154) contextra-engine::catalog acl_survives_clean_reopen
        PASS [   0.240s] ( 55/154) contextra-engine::catalog collection_is_found_after_reopen
        PASS [   0.123s] ( 56/154) contextra-engine::catalog other_fingerprint_is_model_mismatch
        PASS [   0.152s] ( 57/154) contextra-engine::catalog second_tenant_collection_accepts_writes
        PASS [   0.040s] ( 58/154) contextra-engine::catalog unknown_collection_is_not_found
        PASS [   0.201s] ( 59/154) contextra-engine::commit_crash insert_is_atomic_and_durable_at_every_crash_point
        PASS [   0.033s] ( 60/154) contextra-engine::commit_crash one_fsync_per_document
        PASS [   0.210s] ( 61/154) contextra-engine::commit_crash upsert_crash_keeps_old_or_new_never_mixed
        PASS [   0.336s] ( 62/154) contextra-engine::commit_semantics delete_races_cutover
        PASS [   0.163s] ( 63/154) contextra-engine::commit_semantics disjoint_documents_both_commit
        PASS [   0.172s] ( 64/154) contextra-engine::commit_semantics erase_document_survives_restart
        PASS [   0.254s] ( 65/154) contextra-engine::commit_semantics late_vector_is_not_noop
        PASS [   0.184s] ( 66/154) contextra-engine::commit_semantics one_commit_updates_every_view
        PASS [   0.268s] ( 67/154) contextra-engine::commit_semantics readers_never_see_a_torn_document
        PASS [   0.161s] ( 68/154) contextra-engine::commit_semantics st36_lost_update_rejected
        PASS [   0.037s] ( 69/154) contextra-engine::commit_semantics t_out_wal_fsync_eio_is_outcome_unknown_and_poisons
        PASS [   0.172s] ( 70/154) contextra-engine::document_lifecycle delete_document_removes_every_chunk_across_restart
        PASS [   0.158s] ( 71/154) contextra-engine::document_lifecycle get_reads_latest_committed_state
        PASS [   0.173s] ( 72/154) contextra-engine::document_lifecycle replace_document_drops_stale_chunks_and_is_all_or_nothing
        PASS [   0.172s] ( 73/154) contextra-engine::en_regressions foreign_principal_sees_nothing
        PASS [   0.643s] ( 74/154) contextra-engine::en_regressions p4_reopen_from_segments_and_wal_gap_matches_live_text_search
        PASS [   0.208s] ( 75/154) contextra-engine::en_regressions search_with_huge_k_is_rejected_not_panicking
        PASS [   0.180s] ( 76/154) contextra-engine::en_regressions search_wrong_dim_is_rejected
        PASS [   0.205s] ( 77/154) contextra-engine::en_regressions taint_excluded_before_topk_after_reopen
        PASS [   0.196s] ( 78/154) contextra-engine::erase doc_stays_writable_after_cutover
        PASS [   0.147s] ( 79/154) contextra-engine::erase erase_accepted_reports_retired
        PASS [   0.332s] ( 80/154) contextra-engine::erase erase_all_slots_leaves_deletable_doc
        PASS [   0.181s] ( 81/154) contextra-engine::erase erase_dead_slot_is_rejected_and_blocks_nothing
        PASS [   0.222s] ( 82/154) contextra-engine::erase erase_document_purged_removes_bytes
        PASS [   0.173s] ( 83/154) contextra-engine::erase erase_slots_survives_reopen
        PASS [   0.190s] ( 84/154) contextra-engine::erase erase_slots_then_delete_and_upsert_succeed
        PASS [   0.205s] ( 85/154) contextra-engine::erase gate_survives_cutover
        PASS [   0.417s] ( 86/154) contextra-engine::erase purge_retired_removes_soft_deleted_and_overwritten_versions
        PASS [   0.226s] ( 87/154) contextra-engine::erase purge_retired_with_marks_covers_all_retired_versions
        PASS [   0.184s] ( 88/154) contextra-engine::erase recreated_doc_stays_writable
        PASS [   0.177s] ( 89/154) contextra-engine::erase upsert_between_marks_and_erase_is_covered
        PASS [  30.050s] ( 90/154) contextra-engine::erase upsert_waehrend_erase_geht_nicht_verloren
        PASS [  16.808s] ( 91/154) contextra-engine::erase upsert_waehrend_purge_retired_geht_nicht_verloren
        PASS [   0.193s] ( 92/154) contextra-engine::erase version_never_reused_after_delete
        PASS [   0.191s] ( 93/154) contextra-engine::erase_generations erase_nach_delete_vor_verdichtung
        PASS [   0.404s] ( 94/154) contextra-engine::erase_generations erase_nach_neustart_zwischen_verdichtung_und_erase
        PASS [   0.218s] ( 95/154) contextra-engine::erase_generations erase_nach_verdichtung_entfernt_alte_generation
        PASS [   0.255s] ( 96/154) contextra-engine::erase_generations erase_nach_zwei_verdichtungen
        PASS [   0.279s] ( 97/154) contextra-engine::erase_generations purge_retired_nach_verdichtung_entfernt_alte_generation
        PASS [   0.235s] ( 98/154) contextra-engine::erase_generations quelle_nach_erase_purged_und_wieder_loeschbar
        PASS [   0.375s] ( 99/154) contextra-engine::erase_residue erase_unter_64_toten_eintraegen_hinterlaesst_keine_csg2_reste_nach_flush
        PASS [   0.559s] (100/154) contextra-engine::erase_residue wp1_erase_residue_scan_after_update_flush_checkpoint
        PASS [   0.146s] (101/154) contextra-engine::erase_residue wp2_quarantine_blocker_returns_outcome_unknown_never_silent_ok
        PASS [   0.278s] (102/154) contextra-engine::erase_residue wp5_negative_probe_without_purge_detects_canary
        PASS [   0.370s] (103/154) contextra-engine::erase_residue wp5a_canary_zero_hits_after_restart
        PASS [   0.176s] (104/154) contextra-engine::erase_residue wp5b_parallel_delete_and_search_never_returns_erased_after_gated
        PASS [   0.048s] (105/154) contextra-engine::erase_residue wp5c_crash_during_delete_resumes_to_zero_hits
        PASS [   0.158s] (106/154) contextra-engine::filter_metadata_eval filter_applies_before_topk
        PASS [   0.174s] (107/154) contextra-engine::filter_metadata_eval filter_operators_and_bounds
        PASS [   0.160s] (108/154) contextra-engine::filter_metadata_eval filter_survives_reopen
        PASS [   2.473s] (109/154) contextra-engine::filter_metadata_eval filtered_search_matches_flat_scan_postfilter
        PASS [   0.038s] (110/154) contextra-engine::install_key_open open_auf_neuem_pfad_gelingt
        PASS [   0.010s] (111/154) contextra-engine::integration collection_differential_oracle::test_collection_search_differential_against_oracle
        PASS [   0.010s] (112/154) contextra-engine::integration collection_differential_oracle::test_tie_breaking_total_order_oracle
        PASS [   0.010s] (113/154) contextra-engine::integration collection_tenant_isolation_veto_f10::test_veto_f10_doc_id_namespace_isolation
        PASS [   0.010s] (114/154) contextra-engine::integration collection_tenant_isolation_veto_f10::test_veto_f10_namespace_never_from_search_params
        PASS [   0.143s] (115/154) contextra-engine::integration portierte_invarianten::fehlender_vektor_folgt_der_degradationspolitik
        PASS [   0.118s] (116/154) contextra-engine::integration portierte_invarianten::fehlerpfade_liefern_typisierte_fehler
        PASS [   0.334s] (117/154) contextra-engine::integration portierte_invarianten::gleiche_folge_liefert_bitgleiche_rangfolge
        PASS [   0.156s] (118/154) contextra-engine::integration portierte_invarianten::handles_teilen_den_stand_unter_nebenlaeufigen_schreibern
        PASS [   0.151s] (119/154) contextra-engine::integration portierte_invarianten::nachgereichter_vektor_belebt_nichts_wieder
        PASS [   1.988s] (120/154) contextra-engine::key_provider key_provider_und_change_passphrase_am_engine_pfad
        PASS [   0.232s] (121/154) contextra-engine::open_report gekuerztes_wal_ende_wird_herausgegeben
        PASS [   0.152s] (122/154) contextra-engine::open_report sauberer_start_meldet_keinen_verlust
        PASS [   0.010s] (123/154) contextra-engine::relation_erasure_conformance blind_relation_scanner_fails_positive_control
        PASS [   0.010s] (124/154) contextra-engine::relation_erasure_conformance c1_idempotence
        PASS [   0.010s] (125/154) contextra-engine::relation_erasure_conformance c2_resumption
        PASS [   0.010s] (126/154) contextra-engine::relation_erasure_conformance c3_scope_isolation
        PASS [   0.010s] (127/154) contextra-engine::relation_erasure_conformance c4_witness_honesty
        PASS [   0.010s] (128/154) contextra-engine::relation_erasure_conformance c5_fault_injection
        PASS [   0.011s] (129/154) contextra-engine::relation_erasure_conformance c6_cancel_safety
        PASS [   0.010s] (130/154) contextra-engine::relation_erasure_conformance c7_gate_respect
        PASS [   0.010s] (131/154) contextra-engine::relation_erasure_conformance k1_gate_idempotent
        PASS [   0.010s] (132/154) contextra-engine::relation_erasure_conformance k2_determinism
        PASS [   0.055s] (133/154) contextra-engine::relations acl_verbirgt_relationen
        PASS [   0.073s] (134/154) contextra-engine::relations delete_cascade_ist_transitiv_und_laesst_unbeteiligte
        PASS [   0.519s] (135/154) contextra-engine::relations erase_cascade_erfasst_bereits_zurueckgezogene_ableitungen
        PASS [   0.434s] (136/154) contextra-engine::relations erase_cascade_erfasst_zurueckgezogene_ableitungen_nach_neustart
        PASS [   0.365s] (137/154) contextra-engine::relations erase_cascade_purged_entfernt_ableitungen_auch_nach_neustart
        PASS [   0.049s] (138/154) contextra-engine::relations gueltigkeits_und_kenntniszeit_filtern_unabhaengig
        PASS [   0.049s] (139/154) contextra-engine::relations hyperkante_ist_von_jedem_mitglied_auffindbar
        PASS [   0.052s] (140/154) contextra-engine::relations pathrag_findet_mehrschrittpfad_mit_belegen_und_achtet_richtung
        PASS [   0.072s] (141/154) contextra-engine::relations relationen_ueberstehen_kompaktierung_mit_neuen_slots
        PASS [   0.141s] (142/154) contextra-engine::relations relationen_ueberstehen_neustart
        PASS [   0.046s] (143/154) contextra-engine::relations ungueltige_relation_wird_vor_dem_commit_abgelehnt
        PASS [   0.055s] (144/154) contextra-engine::relations upsert_ersetzt_und_delete_entfernt_relationen
        PASS [   0.046s] (145/154) contextra-engine::upsert_batch upsert_batch_alles_oder_nichts_duplikat_und_limit
        PASS [   0.103s] (146/154) contextra-engine::upsert_batch upsert_batch_differenztest_gegen_einzel_upserts
        PASS [   0.037s] (147/154) contextra-engine::upsert_batch upsert_batch_idempotenz_ein_commit_und_crash_praefix
        PASS [  12.595s] (148/154) contextra-engine::upsert_erase_100_rounds gate_a3_hundert_runden_nebenlaeufiges_upsert_und_erase
        PASS [   0.288s] (149/154) contextra-engine::v3e_red bm25_scores_independent_of_hidden_docs
        PASS [   0.136s] (150/154) contextra-engine::v3e_red delete_document_removes_every_chunk_across_restart
        PASS [   0.128s] (151/154) contextra-engine::v3e_red erase_and_recall_and_reembed_e2e
        PASS [   0.138s] (152/154) contextra-engine::v3e_red get_and_explain_hidden_doc_is_not_found
        PASS [   0.144s] (153/154) contextra-engine::v3e_red st36_lost_update_rejected
        PASS [   0.152s] (154/154) contextra-engine::v3e_red vectors_survive_close_reopen
────────────
     Summary [  90.959s] 154 tests run: 154 passed, 1 skipped
```

## `stress__engine__t2n_6` - UNGUELTIG

154 Tests (t2n#6), 0 rot, 1 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar)

```

##### t2n#6: cargo nextest run --release -p contextra-engine --locked --no-fail-fast --retries 0 --color never --status-level pass --no-tests pass --features test-utils --lib --test relations --test integration --test document_lifecycle --test v3e_red --test catalog --test en_regressions --test commit_crash --test commit_semantics --test erase --test erase_residue --test install_key_open --test filter_metadata_eval --test open_report --test erase_generations --test key_provider --test loom_vis_table --test loom_cutover_snapshot --test relation_erasure_conformance --test upsert_erase_100_rounds --test upsert_batch --test-threads 4
    Finished `release` profile [optimized] target(s) in 0.26s
────────────
 Nextest run ID 69ef47e3-cc2c-4e0f-b8f1-d607f2c07cc5 with nextest profile: default
    Starting 154 tests across 21 binaries (1 test skipped)
        PASS [   0.011s] (  1/154) contextra-engine apply::decode_tests::corrupt_record_is_not_skipped
        PASS [   0.011s] (  2/154) contextra-engine apply::decode_tests::manifest_key_parsing_separates_foreign_from_corrupt
        PASS [   0.014s] (  3/154) contextra-engine apply::freeze_delta_tests::cutover_frame_rekeys_view
        PASS [   0.014s] (  4/154) contextra-engine apply::freeze_delta_tests::freeze_delta_contains_only_changes_since
        PASS [   0.014s] (  5/154) contextra-engine apply::freeze_delta_tests::p4_restore_uses_segment_postings_on_fp_match_and_falls_back_on_mismatch
        PASS [   0.011s] (  6/154) contextra-engine apply::metadata::tests::metadata_index_evaluates_all_operators_and_remaps
        PASS [   0.011s] (  7/154) contextra-engine apply::metadata::tests::zahlen_werden_exakt_verglichen_und_normalisiert
        PASS [   0.079s] (  8/154) contextra-engine apply::cutover_tests::compact_collection_rekeys_engine_view_live_and_after_replay
        PASS [   0.012s] (  9/154) contextra-engine apply::views::tests::stale_build_keeps_dirty
        PASS [   0.013s] ( 10/154) contextra-engine apply::views::text_view_tests::bereinigung_wartet_auf_den_aeltesten_leser
        PASS [   0.013s] ( 11/154) contextra-engine apply::views::text_view_tests::erase_bereinigt_auch_unter_der_schwelle
        PASS [   0.012s] ( 12/154) contextra-engine apply::views::text_view_tests::erase_respektiert_aeltesten_leser
        PASS [   0.014s] ( 13/154) contextra-engine apply::views::text_view_tests::freeze_enthaelt_keine_retirten_slots
        PASS [   0.014s] ( 14/154) contextra-engine apply::views::text_view_tests::restore_segment_postings_gleicht_tail
        PASS [   0.014s] ( 15/154) contextra-engine apply::views::text_view_tests::stats_over_gleicht_corpus_stats_over_nach_insert_purge_und_remap
        PASS [   0.011s] ( 16/154) contextra-engine apply::vis_table::tests::overflow_pages_support_insert_retire_and_snapshots
        PASS [   0.043s] ( 17/154) contextra-engine collection::doc_locks::tests::exklusiv_sperrt_geteilt_und_geteilte_teilen
        PASS [   0.011s] ( 18/154) contextra-engine collection::doc_locks::tests::purge_many_dedupliziert_streifen_ohne_selbst_deadlock
        PASS [   0.013s] ( 19/154) contextra-engine collection::doc_locks::tests::purge_many_gegenlaeufige_reihenfolge_ohne_deadlock
        PASS [   0.315s] ( 20/154) contextra-engine apply::views::tests::hnsw_catches_up_without_blocking_commit
        PASS [   0.127s] ( 21/154) contextra-engine collection::purge_tests::older_generations_liest_jede_seite_einmal
        PASS [   0.532s] ( 22/154) contextra-engine apply::views::tests::hnsw_union_flat_matches_exact_scan
        PASS [   0.093s] ( 23/154) contextra-engine collection::search_slots_tests::cutover_einzel_nutzt_previous_ohne_retry
        PASS [   0.160s] ( 24/154) contextra-engine collection::search_slots_tests::cutover_zwischen_pin_und_sicht_leert_scope_nicht
        PASS [   0.173s] ( 25/154) contextra-engine collection::search_slots_tests::cutover_ueberlappend_retry_und_limit_conflict
        PASS [   0.099s] ( 26/154) contextra-engine collection::search_slots_tests::fremder_mandant_wartet_nicht
        PASS [   0.147s] ( 27/154) contextra-engine collection::search_slots_tests::get_bleibt_bei_cutover_konsistent
        PASS [   0.203s] ( 28/154) contextra-engine collection::search_slots_tests::platz_gehoert_dem_blocking_task
        PASS [   0.623s] ( 29/154) contextra-engine collection::search_slots_tests::suche_blockiert_executor_nicht
        PASS [   0.231s] ( 30/154) contextra-engine collection::search_slots_tests::wartende_suche_haelt_keinen_pin
        PASS [   0.107s] ( 31/154) contextra-engine collection::tests::bulk_failure_keeps_error_class
        PASS [   0.166s] ( 32/154) contextra-engine collection::tests::compact_now_verdichtet_trotz_unterschrittener_schwelle
        PASS [   0.242s] ( 33/154) contextra-engine collection::tests::compaction_triggers_at_retired_ratio
        PASS [   0.168s] ( 34/154) contextra-engine collection::tests::suche_stoesst_hnsw_aufbau_an
        PASS [   0.011s] ( 35/154) contextra-engine commit::prepare::tests::duplicate_chunk_index_is_invalid_input
        PASS [   0.011s] ( 36/154) contextra-engine commit::prepare::tests::prepare_write_handles_fcw_noop_and_manifest_only
        PASS [   0.010s] ( 37/154) contextra-engine commit::prepare::tests::validate_write_rejects_invalid_inputs
        PASS [   0.010s] ( 38/154) contextra-engine commit::prepare::tests::write_with_foreign_collection_is_invalid_input
        PASS [   0.011s] ( 39/154) contextra-engine commit::prepare::tests::write_with_reserved_ctx_metadata_prefix_is_invalid_input
        PASS [   0.011s] ( 40/154) contextra-engine commit::tests::commit_outcome_unknown_keeps_class
        PASS [   0.010s] ( 41/154) contextra-engine compute_pool::tests::compute_pool_ein_kern_bypass_funktioniert
        PASS [   0.012s] ( 42/154) contextra-engine compute_pool::tests::compute_pool_l2_verdraengt_l1_nicht
        PASS [   0.012s] ( 43/154) contextra-engine compute_pool::tests::compute_pool_micro_hat_genau_ein_permit
        PASS [   0.011s] ( 44/154) contextra-engine erasure::kernel::tests::never_cancel_unthrottled_and_erasure_id_are_deterministic
        PASS [   0.034s] ( 45/154) contextra-engine packer::tests::empty_budget_dedup_edges_first_and_trimming
        PASS [   0.031s] ( 46/154) contextra-engine packer::tests::marker_in_text_yields_other_marker
        PASS [   0.038s] ( 47/154) contextra-engine packer::tests::recall_is_byte_stable_and_respects_budget
        PASS [   0.011s] ( 48/154) contextra-engine relations::path::tests::find_paths_stoppable_immediate_cancel_returns_empty_with_flag
        PASS [   0.012s] ( 49/154) contextra-engine relations::path::tests::find_paths_stoppable_respects_stride_and_returns_anytime_results
        PASS [   0.011s] ( 50/154) contextra-engine search::fusion::tests::fuse_weighted_combines_signals_and_breaks_ties_deterministically
        PASS [   0.313s] ( 51/154) contextra-engine::catalog acl_survives_clean_reopen
        PASS [   2.341s] ( 52/154) contextra-engine collection::search_slots_tests::punktpruefung_gleicht_vollem_scope
        PASS [   0.367s] ( 53/154) contextra-engine::catalog collection_is_found_after_reopen
        PASS [   0.304s] ( 54/154) contextra-engine::catalog other_fingerprint_is_model_mismatch
        PASS [   0.090s] ( 55/154) contextra-engine::catalog unknown_collection_is_not_found
        PASS [   0.353s] ( 56/154) contextra-engine::catalog second_tenant_collection_accepts_writes
        PASS [   0.040s] ( 57/154) contextra-engine::commit_crash one_fsync_per_document
        PASS [   0.335s] ( 58/154) contextra-engine::commit_crash insert_is_atomic_and_durable_at_every_crash_point
        PASS [   4.133s] ( 59/154) contextra-engine apply::freeze_delta_tests::prop_freeze_at_and_delta_match_vis_table
        PASS [   0.307s] ( 60/154) contextra-engine::commit_crash upsert_crash_keeps_old_or_new_never_mixed
        PASS [   0.423s] ( 61/154) contextra-engine::commit_semantics disjoint_documents_both_commit
        PASS [   0.414s] ( 62/154) contextra-engine::commit_semantics erase_document_survives_restart
        PASS [   0.757s] ( 63/154) contextra-engine::commit_semantics delete_races_cutover
        PASS [   0.340s] ( 64/154) contextra-engine::commit_semantics late_vector_is_not_noop
        PASS [   0.366s] ( 65/154) contextra-engine::commit_semantics one_commit_updates_every_view
        PASS [   0.054s] ( 66/154) contextra-engine::commit_semantics t_out_wal_fsync_eio_is_outcome_unknown_and_poisons
        PASS [   0.419s] ( 67/154) contextra-engine::commit_semantics st36_lost_update_rejected
        PASS [   0.707s] ( 68/154) contextra-engine::commit_semantics readers_never_see_a_torn_document
        PASS [   0.440s] ( 69/154) contextra-engine::document_lifecycle delete_document_removes_every_chunk_across_restart
        PASS [   0.355s] ( 70/154) contextra-engine::document_lifecycle get_reads_latest_committed_state
        PASS [   0.373s] ( 71/154) contextra-engine::document_lifecycle replace_document_drops_stale_chunks_and_is_all_or_nothing
        PASS [   0.363s] ( 72/154) contextra-engine::en_regressions foreign_principal_sees_nothing
        PASS [   0.405s] ( 73/154) contextra-engine::en_regressions search_with_huge_k_is_rejected_not_panicking
        PASS [   0.410s] ( 74/154) contextra-engine::en_regressions search_wrong_dim_is_rejected
        PASS [   0.832s] ( 75/154) contextra-engine::en_regressions p4_reopen_from_segments_and_wal_gap_matches_live_text_search
        PASS [   0.447s] ( 76/154) contextra-engine::en_regressions taint_excluded_before_topk_after_reopen
        PASS [   0.481s] ( 77/154) contextra-engine::erase doc_stays_writable_after_cutover
        PASS [   0.323s] ( 78/154) contextra-engine::erase erase_accepted_reports_retired
        PASS [   0.372s] ( 79/154) contextra-engine::erase erase_dead_slot_is_rejected_and_blocks_nothing
        PASS [   0.457s] ( 80/154) contextra-engine::erase erase_document_purged_removes_bytes
        PASS [   0.663s] ( 81/154) contextra-engine::erase erase_all_slots_leaves_deletable_doc
        PASS [   0.333s] ( 82/154) contextra-engine::erase erase_slots_survives_reopen
        PASS [   7.334s] ( 83/154) contextra-engine collection::purge_tests::erase_liest_nur_eigene_datensaetze
        PASS [   0.341s] ( 84/154) contextra-engine::erase erase_slots_then_delete_and_upsert_succeed
        PASS [   0.353s] ( 85/154) contextra-engine::erase gate_survives_cutover
        PASS [   0.295s] ( 86/154) contextra-engine::erase recreated_doc_stays_writable
        PASS [   0.391s] ( 87/154) contextra-engine::erase purge_retired_with_marks_covers_all_retired_versions
        PASS [   0.357s] ( 88/154) contextra-engine::erase upsert_between_marks_and_erase_is_covered
        PASS [   0.911s] ( 89/154) contextra-engine::erase purge_retired_removes_soft_deleted_and_overwritten_versions
        PASS [   0.443s] ( 90/154) contextra-engine::erase version_never_reused_after_delete
        PASS [   0.607s] ( 91/154) contextra-engine::erase_generations erase_nach_delete_vor_verdichtung
        PASS [   0.461s] ( 92/154) contextra-engine::erase_generations erase_nach_verdichtung_entfernt_alte_generation
        PASS [   0.969s] ( 93/154) contextra-engine::erase_generations erase_nach_neustart_zwischen_verdichtung_und_erase
        PASS [   0.570s] ( 94/154) contextra-engine::erase_generations erase_nach_zwei_verdichtungen
        PASS [   0.615s] ( 95/154) contextra-engine::erase_generations purge_retired_nach_verdichtung_entfernt_alte_generation
        PASS [   0.533s] ( 96/154) contextra-engine::erase_generations quelle_nach_erase_purged_und_wieder_loeschbar
        PASS [   0.776s] ( 97/154) contextra-engine::erase_residue erase_unter_64_toten_eintraegen_hinterlaesst_keine_csg2_reste_nach_flush
        PASS [   0.335s] ( 98/154) contextra-engine::erase_residue wp2_quarantine_blocker_returns_outcome_unknown_never_silent_ok
        PASS [   0.573s] ( 99/154) contextra-engine::erase_residue wp5_negative_probe_without_purge_detects_canary
        PASS [   1.285s] (100/154) contextra-engine::erase_residue wp1_erase_residue_scan_after_update_flush_checkpoint
        PASS [   0.514s] (101/154) contextra-engine::erase_residue wp5b_parallel_delete_and_search_never_returns_erased_after_gated
        PASS [   0.058s] (102/154) contextra-engine::erase_residue wp5c_crash_during_delete_resumes_to_zero_hits
        PASS [   0.325s] (103/154) contextra-engine::filter_metadata_eval filter_applies_before_topk
        PASS [   1.030s] (104/154) contextra-engine::erase_residue wp5a_canary_zero_hits_after_restart
        PASS [   0.368s] (105/154) contextra-engine::filter_metadata_eval filter_operators_and_bounds
        PASS [   0.343s] (106/154) contextra-engine::filter_metadata_eval filter_survives_reopen
        PASS [   0.070s] (107/154) contextra-engine::install_key_open open_auf_neuem_pfad_gelingt
        PASS [   0.011s] (108/154) contextra-engine::integration collection_differential_oracle::test_collection_search_differential_against_oracle
        PASS [   0.010s] (109/154) contextra-engine::integration collection_differential_oracle::test_tie_breaking_total_order_oracle
        PASS [   0.010s] (110/154) contextra-engine::integration collection_tenant_isolation_veto_f10::test_veto_f10_doc_id_namespace_isolation
        PASS [   0.010s] (111/154) contextra-engine::integration collection_tenant_isolation_veto_f10::test_veto_f10_namespace_never_from_search_params
        PASS [   0.351s] (112/154) contextra-engine::integration portierte_invarianten::fehlender_vektor_folgt_der_degradationspolitik
        PASS [   0.255s] (113/154) contextra-engine::integration portierte_invarianten::fehlerpfade_liefern_typisierte_fehler
        PASS [   0.818s] (114/154) contextra-engine::integration portierte_invarianten::gleiche_folge_liefert_bitgleiche_rangfolge
        PASS [   0.591s] (115/154) contextra-engine::integration portierte_invarianten::handles_teilen_den_stand_unter_nebenlaeufigen_schreibern
        PASS [   0.336s] (116/154) contextra-engine::integration portierte_invarianten::nachgereichter_vektor_belebt_nichts_wieder
        PASS [   2.206s] (117/154) contextra-engine::key_provider key_provider_und_change_passphrase_am_engine_pfad
        PASS [   0.394s] (118/154) contextra-engine::open_report gekuerztes_wal_ende_wird_herausgegeben
        PASS [   0.322s] (119/154) contextra-engine::open_report sauberer_start_meldet_keinen_verlust
        PASS [   0.010s] (120/154) contextra-engine::relation_erasure_conformance blind_relation_scanner_fails_positive_control
        PASS [   0.010s] (121/154) contextra-engine::relation_erasure_conformance c1_idempotence
        PASS [   0.011s] (122/154) contextra-engine::relation_erasure_conformance c2_resumption
        PASS [   0.010s] (123/154) contextra-engine::relation_erasure_conformance c3_scope_isolation
        PASS [   0.010s] (124/154) contextra-engine::relation_erasure_conformance c4_witness_honesty
        PASS [   0.010s] (125/154) contextra-engine::relation_erasure_conformance c5_fault_injection
        PASS [   0.011s] (126/154) contextra-engine::relation_erasure_conformance c6_cancel_safety
        PASS [   0.010s] (127/154) contextra-engine::relation_erasure_conformance c7_gate_respect
        PASS [   0.010s] (128/154) contextra-engine::relation_erasure_conformance k1_gate_idempotent
        PASS [   0.010s] (129/154) contextra-engine::relation_erasure_conformance k2_determinism
        PASS [   0.102s] (130/154) contextra-engine::relations acl_verbirgt_relationen
        PASS [   5.666s] (131/154) contextra-engine::filter_metadata_eval filtered_search_matches_flat_scan_postfilter
        PASS [   0.168s] (132/154) contextra-engine::relations delete_cascade_ist_transitiv_und_laesst_unbeteiligte
        PASS [   1.002s] (133/154) contextra-engine::relations erase_cascade_erfasst_bereits_zurueckgezogene_ableitungen
        PASS [   1.195s] (134/154) contextra-engine::relations erase_cascade_erfasst_zurueckgezogene_ableitungen_nach_neustart
        PASS [   0.131s] (135/154) contextra-engine::relations gueltigkeits_und_kenntniszeit_filtern_unabhaengig
        PASS [   0.138s] (136/154) contextra-engine::relations hyperkante_ist_von_jedem_mitglied_auffindbar
        PASS [   0.150s] (137/154) contextra-engine::relations pathrag_findet_mehrschrittpfad_mit_belegen_und_achtet_richtung
        PASS [   0.207s] (138/154) contextra-engine::relations relationen_ueberstehen_kompaktierung_mit_neuen_slots
        PASS [   1.206s] (139/154) contextra-engine::relations erase_cascade_purged_entfernt_ableitungen_auch_nach_neustart
        PASS [   0.135s] (140/154) contextra-engine::relations ungueltige_relation_wird_vor_dem_commit_abgelehnt
        PASS [   0.436s] (141/154) contextra-engine::relations relationen_ueberstehen_neustart
        PASS [   0.146s] (142/154) contextra-engine::relations upsert_ersetzt_und_delete_entfernt_relationen
        PASS [   0.109s] (143/154) contextra-engine::upsert_batch upsert_batch_alles_oder_nichts_duplikat_und_limit
        PASS [   0.043s] (144/154) contextra-engine::upsert_batch upsert_batch_idempotenz_ein_commit_und_crash_praefix
        PASS [   0.271s] (145/154) contextra-engine::upsert_batch upsert_batch_differenztest_gegen_einzel_upserts
        PASS [   0.791s] (146/154) contextra-engine::v3e_red bm25_scores_independent_of_hidden_docs
        PASS [   0.319s] (147/154) contextra-engine::v3e_red delete_document_removes_every_chunk_across_restart
        PASS [   0.334s] (148/154) contextra-engine::v3e_red erase_and_recall_and_reembed_e2e
        PASS [   0.355s] (149/154) contextra-engine::v3e_red get_and_explain_hidden_doc_is_not_found
        PASS [   0.359s] (150/154) contextra-engine::v3e_red st36_lost_update_rejected
        PASS [   0.317s] (151/154) contextra-engine::v3e_red vectors_survive_close_reopen
        PASS [  38.008s] (152/154) contextra-engine::erase upsert_waehrend_purge_retired_geht_nicht_verloren
        PASS [  28.533s] (153/154) contextra-engine::upsert_erase_100_rounds gate_a3_hundert_runden_nebenlaeufiges_upsert_und_erase
        PASS [  47.197s] (154/154) contextra-engine::erase upsert_waehrend_erase_geht_nicht_verloren
────────────
     Summary [  55.132s] 154 tests run: 154 passed, 1 skipped
```

## `stress_doc__engine` - UNGUELTIG

0 Doctests, 0 rot (rc=0) | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar)

```

##### doc: cargo test --release -p contextra-engine --locked --no-fail-fast --doc --features test-utils
    Finished `release` profile [optimized] target(s) in 0.25s
   Doc-tests contextra_engine

running 1 test
test crates/contextra-engine/src/collection/purge.rs - collection::purge::ErasureMarks (line 37) - compile fail ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.10s

```

## `stress_build__vector` - UNGUELTIG

Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar)

```

$ cargo test --release -p contextra-vector --locked --no-fail-fast --no-run --lib --test deadline_stop --test integration --test concurrency_quantizer_test --test loom_publish --test reader_writer --test build_job --test flat_recall --test flat_alloc --test acorn_filter --test retire --test hnsw_recall_probe --test hnsw_alloc --test compact_zeroize --test differential_prop --test recall_gate
   Compiling contextra-types v0.1.0 (<REPO>/crates/contextra-types)
   Compiling contextra-sys v0.1.0 (<REPO>/crates/contextra-sys)
   Compiling contextra-ports v0.1.0 (<REPO>/crates/contextra-ports)
   Compiling contextra-vector v0.1.0 (<REPO>/crates/contextra-vector)
    Finished `release` profile [optimized] target(s) in 1m 10s
  Executable unittests src/lib.rs (target/stress-fast/release/deps/contextra_vector-6c1fb78e0905e64d)
  Executable tests/acorn_filter.rs (target/stress-fast/release/deps/acorn_filter-d0dc5725718e5cb6)
  Executable tests/build_job.rs (target/stress-fast/release/deps/build_job-2f0ecf503bc5b09a)
  Executable tests/compact_zeroize.rs (target/stress-fast/release/deps/compact_zeroize-43f3f019e5a82130)
  Executable tests/concurrency_quantizer_test.rs (target/stress-fast/release/deps/concurrency_quantizer_test-14fa950f2a9aa769)
  Executable tests/deadline_stop.rs (target/stress-fast/release/deps/deadline_stop-8f905d3385b79593)
  Executable tests/differential_prop.rs (target/stress-fast/release/deps/differential_prop-a2394166bb0cab15)
  Executable tests/flat_alloc.rs (target/stress-fast/release/deps/flat_alloc-eafae255b339b624)
  Executable tests/flat_recall.rs (target/stress-fast/release/deps/flat_recall-f9b249d794b52c25)
  Executable tests/hnsw_alloc.rs (target/stress-fast/release/deps/hnsw_alloc-75aa782dbc8e4290)
  Executable tests/hnsw_recall_probe.rs (target/stress-fast/release/deps/hnsw_recall_probe-9f22475a524d531c)
  Executable tests/integration.rs (target/stress-fast/release/deps/integration-4cdc0761c9bc9584)
  Executable tests/loom_publish.rs (target/stress-fast/release/deps/loom_publish-ff5da36521adb6f5)
  Executable tests/reader_writer.rs (target/stress-fast/release/deps/reader_writer-3c4d859b966e623c)
  Executable tests/recall_gate.rs (target/stress-fast/release/deps/recall_gate-28ca8c39ed5e342d)
  Executable tests/retire.rs (target/stress-fast/release/deps/retire-b5eb6b5a3e73057a)
```

## `stress_build__simd` - UNGUELTIG

Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar)

```

$ cargo test --release -p contextra-simd --locked --no-fail-fast --no-run --lib --test bench_lastpruefung --test building_block_conformance --test differential_tests --test edge_cases_tests --test kernel_reference_tests --test kernel_ulp_randlaengen --test neon_u8_differential --test no_finite_check_in_kernels --test quantized_and_mixed_precision_tests --test simd_cross_validation
   Compiling contextra-simd v0.1.0 (<REPO>/crates/contextra-simd)
    Finished `release` profile [optimized] target(s) in 21.20s
  Executable unittests src/lib.rs (target/stress-fast/release/deps/contextra_simd-e7a074a2037f78a8)
  Executable tests/bench_lastpruefung.rs (target/stress-fast/release/deps/bench_lastpruefung-81ac8eb6f8884406)
  Executable tests/building_block_conformance.rs (target/stress-fast/release/deps/building_block_conformance-d3a6b0c38b9fc582)
  Executable tests/differential_tests.rs (target/stress-fast/release/deps/differential_tests-bad3e1fc9028509a)
  Executable tests/edge_cases_tests.rs (target/stress-fast/release/deps/edge_cases_tests-288962a1420ccf1f)
  Executable tests/kernel_reference_tests.rs (target/stress-fast/release/deps/kernel_reference_tests-e8540450c136a901)
  Executable tests/kernel_ulp_randlaengen.rs (target/stress-fast/release/deps/kernel_ulp_randlaengen-5ce49079dfe71d7f)
  Executable tests/neon_u8_differential.rs (target/stress-fast/release/deps/neon_u8_differential-602756eb22fe1abd)
  Executable tests/no_finite_check_in_kernels.rs (target/stress-fast/release/deps/no_finite_check_in_kernels-38323cfae5efb949)
  Executable tests/quantized_and_mixed_precision_tests.rs (target/stress-fast/release/deps/quantized_and_mixed_precision_tests-b70c135a64ac37b4)
  Executable tests/simd_cross_validation.rs (target/stress-fast/release/deps/simd_cross_validation-9c005ce0d8949aea)
```

## `stress_build__sys` - UNGUELTIG

Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar)

```

$ cargo test --release -p contextra-sys --locked --no-fail-fast --no-run --lib --test dirlock --test integration_tests --test relative_pfade
   Compiling contextra-ports v0.1.0 (<REPO>/crates/contextra-ports)
   Compiling contextra-testkit v0.1.0 (<REPO>/crates/contextra-testkit)
   Compiling contextra-sys v0.1.0 (<REPO>/crates/contextra-sys)
    Finished `release` profile [optimized] target(s) in 34.22s
  Executable unittests src/lib.rs (target/stress-fast/release/deps/contextra_sys-9d6f4471a77bbb2d)
  Executable tests/dirlock.rs (target/stress-fast/release/deps/dirlock-be15e5379e64570d)
  Executable tests/integration_tests.rs (target/stress-fast/release/deps/integration_tests-2fd3c8c15e48b6ee)
  Executable tests/relative_pfade.rs (target/stress-fast/release/deps/relative_pfade-5fd0cc52ac64c900)
```

## `stress_build__text` - UNGUELTIG

Test-Build ok [+fast-build], Features ['inspect'] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar)

```

$ cargo test --release -p contextra-text --locked --no-fail-fast --features inspect --no-run --lib --test integration
   Compiling contextra-ports v0.1.0 (<REPO>/crates/contextra-ports)
   Compiling contextra-text v0.1.0 (<REPO>/crates/contextra-text)
    Finished `release` profile [optimized] target(s) in 1m 54s
  Executable unittests src/lib.rs (target/stress-fast/release/deps/contextra_text-4cd2a9f8e7999521)
  Executable tests/integration.rs (target/stress-fast/release/deps/integration-29153a0c6dc2313e)
```

## `stress_build__types` - UNGUELTIG

Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar)

```

$ cargo test --release -p contextra-types --locked --no-fail-fast --no-run --lib --test integration --test error_class_suite
   Compiling contextra-types v0.1.0 (<REPO>/crates/contextra-types)
    Finished `release` profile [optimized] target(s) in 41.50s
  Executable unittests src/lib.rs (target/stress-fast/release/deps/contextra_types-d0baa2b82fb88953)
  Executable tests/error_class_suite.rs (target/stress-fast/release/deps/error_class_suite-e823f416989e1087)
  Executable tests/integration.rs (target/stress-fast/release/deps/integration-ab56944d12842e54)
```

## `stress_build__ports` - UNGUELTIG

Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar)

```

$ cargo test --release -p contextra-ports --locked --no-fail-fast --no-run --lib --test erasure_ports --test port_vertraege --test vfs_io_hinweise
   Compiling contextra-types v0.1.0 (<REPO>/crates/contextra-types)
   Compiling contextra-ports v0.1.0 (<REPO>/crates/contextra-ports)
    Finished `release` profile [optimized] target(s) in 24.33s
  Executable unittests src/lib.rs (target/stress-fast/release/deps/contextra_ports-6bda074856288f30)
  Executable tests/erasure_ports.rs (target/stress-fast/release/deps/erasure_ports-88187c8044e8a9bf)
  Executable tests/port_vertraege.rs (target/stress-fast/release/deps/port_vertraege-fc6b19417da61cd5)
  Executable tests/vfs_io_hinweise.rs (target/stress-fast/release/deps/vfs_io_hinweise-cf5c0cb2ead589fb)
```

## `stress_build__crypto` - UNGUELTIG

Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar)

```

$ cargo test --release -p contextra-crypto --locked --no-fail-fast --no-run --lib --test integration --test zufall_gate --test key_provider
   Compiling contextra-crypto v0.1.0 (<REPO>/crates/contextra-crypto)
   Compiling contextra-testkit v0.1.0 (<REPO>/crates/contextra-testkit)
    Finished `release` profile [optimized] target(s) in 35.87s
  Executable unittests src/lib.rs (target/stress-fast/release/deps/contextra_crypto-cb8f217fa2e52f82)
  Executable tests/integration.rs (target/stress-fast/release/deps/integration-c87fd85881520904)
  Executable tests/key_provider.rs (target/stress-fast/release/deps/key_provider-231fd5c533934c72)
  Executable tests/zufall_gate.rs (target/stress-fast/release/deps/zufall_gate-033236b162e4a0e8)
```

## `stress_build__ingest` - UNGUELTIG

Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar)

```

$ cargo test --release -p contextra-ingest --locked --no-fail-fast --no-run --lib --test chunk_email_tests --test chunk_paged_acceptance --test chunk_paged_proptest --test chunk_prose_edge_cases --test chunk_prose_parity --test chunk_prose_proptest --test contract_tests --test detect_proptest --test detect_tests --test docid_golden --test docx_entities --test docx_test --test email_golden_tests --test inv_ingest_archive_bomb_tests --test inv_ingest_bounded_tests --test pdf_extractor_tests --test sections_golden --test text_extractors_test --test text_proptest
   Compiling contextra-types v0.1.0 (<REPO>/crates/contextra-types)
   Compiling contextra-ingest v0.1.0 (<REPO>/crates/contextra-ingest)
    Finished `release` profile [optimized] target(s) in 47.78s
  Executable unittests src/lib.rs (target/stress-fast/release/deps/contextra_ingest-7b66baa304248fa3)
  Executable tests/chunk_email_tests.rs (target/stress-fast/release/deps/chunk_email_tests-ecd7407efc083dda)
  Executable tests/chunk_paged_acceptance.rs (target/stress-fast/release/deps/chunk_paged_acceptance-5198f11005fb7278)
  Executable tests/chunk_paged_proptest.rs (target/stress-fast/release/deps/chunk_paged_proptest-82ae11eb2d3213de)
  Executable tests/chunk_prose_edge_cases.rs (target/stress-fast/release/deps/chunk_prose_edge_cases-143386601549a4ca)
  Executable tests/chunk_prose_parity.rs (target/stress-fast/release/deps/chunk_prose_parity-10b7403afbdfd71a)
  Executable tests/chunk_prose_proptest.rs (target/stress-fast/release/deps/chunk_prose_proptest-80fa8d9bd04c4826)
  Executable tests/contract_tests.rs (target/stress-fast/release/deps/contract_tests-cad33a8f17200360)
  Executable tests/detect_proptest.rs (target/stress-fast/release/deps/detect_proptest-8d3961e54521974b)
  Executable tests/detect_tests.rs (target/stress-fast/release/deps/detect_tests-1b4d27892a0c7df1)
  Executable tests/docid_golden.rs (target/stress-fast/release/deps/docid_golden-b3453f035cf857f3)
  Executable tests/docx_entities.rs (target/stress-fast/release/deps/docx_entities-8b8cf85ba755ced3)
  Executable tests/docx_test.rs (target/stress-fast/release/deps/docx_test-da82c5a97dc56d05)
  Executable tests/email_golden_tests.rs (target/stress-fast/release/deps/email_golden_tests-bd69acc6cbae0674)
  Executable tests/inv_ingest_archive_bomb_tests.rs (target/stress-fast/release/deps/inv_ingest_archive_bomb_tests-936832edc0be320c)
  Executable tests/inv_ingest_bounded_tests.rs (target/stress-fast/release/deps/inv_ingest_bounded_tests-9434abebeb64fb3e)
  Executable tests/pdf_extractor_tests.rs (target/stress-fast/release/deps/pdf_extractor_tests-cfbf8103a5d937b4)
  Executable tests/sections_golden.rs (target/stress-fast/release/deps/sections_golden-9f1ffe1e92e9cd9c)
  Executable tests/text_extractors_test.rs (target/stress-fast/release/deps/text_extractors_test-2286b732b7954c4a)
  Executable tests/text_proptest.rs (target/stress-fast/release/deps/text_proptest-0f15154dd51092f4)
```

## `stress_build__graph` - UNGUELTIG

Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar)

```

$ cargo test --release -p contextra-graph --locked --no-fail-fast --no-run --lib --test integration --test ppr_alloc
   Compiling contextra-graph v0.1.0 (<REPO>/crates/contextra-graph)
    Finished `release` profile [optimized] target(s) in 45.99s
  Executable unittests src/lib.rs (target/stress-fast/release/deps/contextra_graph-750bc37ad29daaf5)
  Executable tests/integration.rs (target/stress-fast/release/deps/integration-1f65899d6c8b3aad)
  Executable tests/ppr_alloc_test.rs (target/stress-fast/release/deps/ppr_alloc-4df09f5450696396)
```

## `stress_build__mcp` - UNGUELTIG

Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar)

```

$ cargo test --release -p contextra-mcp --locked --no-fail-fast --no-run --lib --bin contextra-mcp-server --test integration --test injection_laufzeit
   Compiling contextra-types v0.1.0 (<REPO>/crates/contextra-types)
   Compiling contextra-ports v0.1.0 (<REPO>/crates/contextra-ports)
   Compiling contextra-sys v0.1.0 (<REPO>/crates/contextra-sys)
   Compiling contextra-crypto v0.1.0 (<REPO>/crates/contextra-crypto)
   Compiling contextra-simd v0.1.0 (<REPO>/crates/contextra-simd)
   Compiling contextra-vector v0.1.0 (<REPO>/crates/contextra-vector)
   Compiling contextra-store v0.1.0 (<REPO>/crates/contextra-store)
   Compiling contextra-text v0.1.0 (<REPO>/crates/contextra-text)
   Compiling contextra-ingest v0.1.0 (<REPO>/crates/contextra-ingest)
   Compiling contextra-engine v0.1.0 (<REPO>/crates/contextra-engine)
   Compiling contextra-infer-http v0.1.0 (<REPO>/crates/contextra-infer-http)
   Compiling contextra v0.1.0 (<REPO>/crates/contextra)
   Compiling contextra-mcp v0.1.0 (<REPO>/crates/contextra-mcp)
    Finished `release` profile [optimized] target(s) in 5m 33s
  Executable unittests src/lib.rs (target/stress-fast/release/deps/contextra_mcp-13b64913583301ed)
  Executable unittests src/bin/contextra-mcp-server.rs (target/stress-fast/release/deps/contextra_mcp_server-d9c36bbf2b131752)
  Executable tests/injection_laufzeit.rs (target/stress-fast/release/deps/injection_laufzeit-057ed68327410b4b)
  Executable tests/integration.rs (target/stress-fast/release/deps/integration-76008d2049eaca51)
```

## `stress_build__cli` - UNGUELTIG

Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar)

```

$ cargo test --release -p contextra-cli --locked --no-fail-fast --no-run --lib --bin contextra --test ops_commands --test verify_erased
   Compiling contextra-store v0.1.0 (<REPO>/crates/contextra-store)
   Compiling contextra-engine v0.1.0 (<REPO>/crates/contextra-engine)
   Compiling contextra-infer-http v0.1.0 (<REPO>/crates/contextra-infer-http)
   Compiling contextra v0.1.0 (<REPO>/crates/contextra)
   Compiling contextra-mcp v0.1.0 (<REPO>/crates/contextra-mcp)
   Compiling contextra-cli v0.1.0 (<REPO>/crates/contextra-cli)
    Finished `release` profile [optimized] target(s) in 2m 54s
  Executable unittests src/lib.rs (target/stress-fast/release/deps/contextra_cli-92960a07a2ed24ca)
  Executable unittests src/main.rs (target/stress-fast/release/deps/contextra-2a9cb04cd560331e)
  Executable tests/ops_commands.rs (target/stress-fast/release/deps/ops_commands-27c9c878a39a5a02)
  Executable tests/verify_erased.rs (target/stress-fast/release/deps/verify_erased-6753839a5a87773c)
```

## `stress_build__testkit` - UNGUELTIG

Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar)

```

$ cargo test --release -p contextra-testkit --locked --no-fail-fast --no-run --lib --test backup_source_contract --test canary --test conformance_selftest --test crash_vfs --test erasure_model --test fault_fs --test in_memory_doubles --test layer_conformance_selftest
   Compiling contextra-testkit v0.1.0 (<REPO>/crates/contextra-testkit)
    Finished `release` profile [optimized] target(s) in 35.10s
  Executable unittests src/lib.rs (target/stress-fast/release/deps/contextra_testkit-d71aefcfc2f2107e)
  Executable tests/backup_source_contract.rs (target/stress-fast/release/deps/backup_source_contract-afeb944b7401e07b)
  Executable tests/canary.rs (target/stress-fast/release/deps/canary-2097d64c0fd52960)
  Executable tests/conformance_selftest.rs (target/stress-fast/release/deps/conformance_selftest-f922524be0159279)
  Executable tests/crash_vfs.rs (target/stress-fast/release/deps/crash_vfs-48ad771c646f2db1)
  Executable tests/erasure_model.rs (target/stress-fast/release/deps/erasure_model-8d8fffbcf730e661)
  Executable tests/fault_fs.rs (target/stress-fast/release/deps/fault_fs-503dace33be4d7fc)
  Executable tests/in_memory_doubles.rs (target/stress-fast/release/deps/in_memory_doubles-a713c436e7a147bf)
  Executable tests/layer_conformance_selftest.rs (target/stress-fast/release/deps/layer_conformance_selftest-16d5a5986c186e3f)
```

## `stress_build__infer-http` - UNGUELTIG

Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar)

```

$ cargo test --release -p contextra-infer-http --locked --no-fail-fast --no-run --lib --test campaign_stub_ollama --test factory --test fake_server_tests --test openai_dialect --test property_backoff_tests --test recovery
   Compiling contextra-types v0.1.0 (<REPO>/crates/contextra-types)
   Compiling contextra-ports v0.1.0 (<REPO>/crates/contextra-ports)
   Compiling contextra-infer-http v0.1.0 (<REPO>/crates/contextra-infer-http)
    Finished `release` profile [optimized] target(s) in 1m 11s
  Executable unittests src/lib.rs (target/stress-fast/release/deps/contextra_infer_http-0330fc1f51261362)
  Executable tests/campaign_stub_ollama.rs (target/stress-fast/release/deps/campaign_stub_ollama-f323723d6ef93a1a)
  Executable tests/factory.rs (target/stress-fast/release/deps/factory-b8605aa3c5fdfde4)
  Executable tests/fake_server_tests.rs (target/stress-fast/release/deps/fake_server_tests-376cb3d463524ff0)
  Executable tests/openai_dialect.rs (target/stress-fast/release/deps/openai_dialect-6148fbad57a4a9fb)
  Executable tests/property_backoff_tests.rs (target/stress-fast/release/deps/property_backoff_tests-801119846e3fc04a)
  Executable tests/recovery.rs (target/stress-fast/release/deps/recovery-4cdb5fe72612ec85)
```

## `stress__vector__par_1` - SKIPPED

Voraussetzung `stress_build__vector` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__vector` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__vector__t1_2` - SKIPPED

Voraussetzung `stress_build__vector` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__vector` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__vector__t2n_3` - SKIPPED

Voraussetzung `stress_build__vector` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__vector` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__vector__par_4` - SKIPPED

Voraussetzung `stress_build__vector` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__vector` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__vector__t1_5` - SKIPPED

Voraussetzung `stress_build__vector` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__vector` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__vector__t2n_6` - SKIPPED

Voraussetzung `stress_build__vector` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__vector` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress_doc__vector` - SKIPPED

Voraussetzung `stress_build__vector` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__vector` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__simd__par_1` - SKIPPED

Voraussetzung `stress_build__simd` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__simd` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__simd__t1_2` - SKIPPED

Voraussetzung `stress_build__simd` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__simd` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__simd__t2n_3` - SKIPPED

Voraussetzung `stress_build__simd` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__simd` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__simd__par_4` - SKIPPED

Voraussetzung `stress_build__simd` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__simd` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__simd__t1_5` - SKIPPED

Voraussetzung `stress_build__simd` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__simd` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__simd__t2n_6` - SKIPPED

Voraussetzung `stress_build__simd` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__simd` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress_doc__simd` - SKIPPED

Voraussetzung `stress_build__simd` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__simd` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__sys__par_1` - SKIPPED

Voraussetzung `stress_build__sys` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__sys` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__sys__t1_2` - SKIPPED

Voraussetzung `stress_build__sys` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__sys` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__sys__t2n_3` - SKIPPED

Voraussetzung `stress_build__sys` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__sys` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__sys__par_4` - SKIPPED

Voraussetzung `stress_build__sys` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__sys` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__sys__t1_5` - SKIPPED

Voraussetzung `stress_build__sys` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__sys` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__sys__t2n_6` - SKIPPED

Voraussetzung `stress_build__sys` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__sys` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress_doc__sys` - SKIPPED

Voraussetzung `stress_build__sys` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__sys` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__text__par_1` - SKIPPED

Voraussetzung `stress_build__text` ist UNGUELTIG (Test-Build ok [+fast-build], Features ['inspect'] | Quellstand seit Laufbeginn geaendert (Ergebnis n)

```
SKIPPED: Voraussetzung `stress_build__text` ist UNGUELTIG (Test-Build ok [+fast-build], Features ['inspect'] | Quellstand seit Laufbeginn geaendert (Ergebnis n)
```

## `stress__text__t1_2` - SKIPPED

Voraussetzung `stress_build__text` ist UNGUELTIG (Test-Build ok [+fast-build], Features ['inspect'] | Quellstand seit Laufbeginn geaendert (Ergebnis n)

```
SKIPPED: Voraussetzung `stress_build__text` ist UNGUELTIG (Test-Build ok [+fast-build], Features ['inspect'] | Quellstand seit Laufbeginn geaendert (Ergebnis n)
```

## `stress__text__t2n_3` - SKIPPED

Voraussetzung `stress_build__text` ist UNGUELTIG (Test-Build ok [+fast-build], Features ['inspect'] | Quellstand seit Laufbeginn geaendert (Ergebnis n)

```
SKIPPED: Voraussetzung `stress_build__text` ist UNGUELTIG (Test-Build ok [+fast-build], Features ['inspect'] | Quellstand seit Laufbeginn geaendert (Ergebnis n)
```

## `stress__text__par_4` - SKIPPED

Voraussetzung `stress_build__text` ist UNGUELTIG (Test-Build ok [+fast-build], Features ['inspect'] | Quellstand seit Laufbeginn geaendert (Ergebnis n)

```
SKIPPED: Voraussetzung `stress_build__text` ist UNGUELTIG (Test-Build ok [+fast-build], Features ['inspect'] | Quellstand seit Laufbeginn geaendert (Ergebnis n)
```

## `stress__text__t1_5` - SKIPPED

Voraussetzung `stress_build__text` ist UNGUELTIG (Test-Build ok [+fast-build], Features ['inspect'] | Quellstand seit Laufbeginn geaendert (Ergebnis n)

```
SKIPPED: Voraussetzung `stress_build__text` ist UNGUELTIG (Test-Build ok [+fast-build], Features ['inspect'] | Quellstand seit Laufbeginn geaendert (Ergebnis n)
```

## `stress__text__t2n_6` - SKIPPED

Voraussetzung `stress_build__text` ist UNGUELTIG (Test-Build ok [+fast-build], Features ['inspect'] | Quellstand seit Laufbeginn geaendert (Ergebnis n)

```
SKIPPED: Voraussetzung `stress_build__text` ist UNGUELTIG (Test-Build ok [+fast-build], Features ['inspect'] | Quellstand seit Laufbeginn geaendert (Ergebnis n)
```

## `stress_doc__text` - SKIPPED

Voraussetzung `stress_build__text` ist UNGUELTIG (Test-Build ok [+fast-build], Features ['inspect'] | Quellstand seit Laufbeginn geaendert (Ergebnis n)

```
SKIPPED: Voraussetzung `stress_build__text` ist UNGUELTIG (Test-Build ok [+fast-build], Features ['inspect'] | Quellstand seit Laufbeginn geaendert (Ergebnis n)
```

## `stress__types__par_1` - SKIPPED

Voraussetzung `stress_build__types` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__types` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__types__t1_2` - SKIPPED

Voraussetzung `stress_build__types` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__types` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__types__t2n_3` - SKIPPED

Voraussetzung `stress_build__types` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__types` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__types__par_4` - SKIPPED

Voraussetzung `stress_build__types` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__types` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__types__t1_5` - SKIPPED

Voraussetzung `stress_build__types` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__types` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__types__t2n_6` - SKIPPED

Voraussetzung `stress_build__types` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__types` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress_doc__types` - SKIPPED

Voraussetzung `stress_build__types` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__types` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__ports__par_1` - SKIPPED

Voraussetzung `stress_build__ports` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__ports` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__ports__t1_2` - SKIPPED

Voraussetzung `stress_build__ports` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__ports` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__ports__t2n_3` - SKIPPED

Voraussetzung `stress_build__ports` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__ports` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__ports__par_4` - SKIPPED

Voraussetzung `stress_build__ports` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__ports` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__ports__t1_5` - SKIPPED

Voraussetzung `stress_build__ports` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__ports` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__ports__t2n_6` - SKIPPED

Voraussetzung `stress_build__ports` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__ports` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress_doc__ports` - SKIPPED

Voraussetzung `stress_build__ports` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__ports` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__crypto__par_1` - SKIPPED

Voraussetzung `stress_build__crypto` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__crypto` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__crypto__t1_2` - SKIPPED

Voraussetzung `stress_build__crypto` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__crypto` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__crypto__t2n_3` - SKIPPED

Voraussetzung `stress_build__crypto` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__crypto` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__crypto__par_4` - SKIPPED

Voraussetzung `stress_build__crypto` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__crypto` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__crypto__t1_5` - SKIPPED

Voraussetzung `stress_build__crypto` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__crypto` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__crypto__t2n_6` - SKIPPED

Voraussetzung `stress_build__crypto` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__crypto` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress_doc__crypto` - SKIPPED

Voraussetzung `stress_build__crypto` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__crypto` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__ingest__par_1` - SKIPPED

Voraussetzung `stress_build__ingest` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__ingest` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__ingest__t1_2` - SKIPPED

Voraussetzung `stress_build__ingest` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__ingest` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__ingest__t2n_3` - SKIPPED

Voraussetzung `stress_build__ingest` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__ingest` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__ingest__par_4` - SKIPPED

Voraussetzung `stress_build__ingest` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__ingest` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__ingest__t1_5` - SKIPPED

Voraussetzung `stress_build__ingest` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__ingest` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__ingest__t2n_6` - SKIPPED

Voraussetzung `stress_build__ingest` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__ingest` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress_doc__ingest` - SKIPPED

Voraussetzung `stress_build__ingest` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__ingest` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__graph__par_1` - SKIPPED

Voraussetzung `stress_build__graph` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__graph` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__graph__t1_2` - SKIPPED

Voraussetzung `stress_build__graph` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__graph` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__graph__t2n_3` - SKIPPED

Voraussetzung `stress_build__graph` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__graph` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress_doc__graph` - SKIPPED

Voraussetzung `stress_build__graph` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__graph` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__mcp__par_1` - SKIPPED

Voraussetzung `stress_build__mcp` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__mcp` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__mcp__t1_2` - SKIPPED

Voraussetzung `stress_build__mcp` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__mcp` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__mcp__t2n_3` - SKIPPED

Voraussetzung `stress_build__mcp` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__mcp` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__mcp__par_4` - SKIPPED

Voraussetzung `stress_build__mcp` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__mcp` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__mcp__t1_5` - SKIPPED

Voraussetzung `stress_build__mcp` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__mcp` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__mcp__t2n_6` - SKIPPED

Voraussetzung `stress_build__mcp` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__mcp` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress_doc__mcp` - SKIPPED

Voraussetzung `stress_build__mcp` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__mcp` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__cli__par_1` - SKIPPED

Voraussetzung `stress_build__cli` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__cli` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__cli__t1_2` - SKIPPED

Voraussetzung `stress_build__cli` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__cli` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__cli__t2n_3` - SKIPPED

Voraussetzung `stress_build__cli` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__cli` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress_doc__cli` - SKIPPED

Voraussetzung `stress_build__cli` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__cli` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__testkit__par_1` - SKIPPED

Voraussetzung `stress_build__testkit` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__testkit` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__testkit__t1_2` - SKIPPED

Voraussetzung `stress_build__testkit` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__testkit` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__testkit__t2n_3` - SKIPPED

Voraussetzung `stress_build__testkit` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__testkit` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress_doc__testkit` - SKIPPED

Voraussetzung `stress_build__testkit` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__testkit` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__infer-http__par_1` - SKIPPED

Voraussetzung `stress_build__infer-http` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__infer-http` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__infer-http__t1_2` - SKIPPED

Voraussetzung `stress_build__infer-http` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__infer-http` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress__infer-http__t2n_3` - SKIPPED

Voraussetzung `stress_build__infer-http` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__infer-http` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

## `stress_doc__infer-http` - SKIPPED

Voraussetzung `stress_build__infer-http` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)

```
SKIPPED: Voraussetzung `stress_build__infer-http` ist UNGUELTIG (Test-Build ok [+fast-build] | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert)
```

