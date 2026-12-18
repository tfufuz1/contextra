# Fehlerauszuege (letzte 200 Zeilen je nicht gruenem Schritt)

## `clippy` - FAIL

21/22 Crates gruen; rot: text(3)

```
    Checking criterion v0.5.1
    Checking tracing-test v0.2.6
    Checking contextra-infer-http v0.1.0 (<REPO>/crates/contextra-infer-http)
    Finished `dev` profile [unoptimized] target(s) in 17.68s

$ cargo clippy -p contextra-ingest --no-deps --all-targets --locked -- -D warnings
   Compiling syn v2.0.119
   Compiling syn v3.0.4
   Compiling zerocopy-derive v0.8.56
    Checking zerocopy v0.8.56
   Compiling serde_derive v1.0.229
    Checking serde v1.0.229
   Compiling thiserror-impl v2.0.20
    Checking futures-core v0.3.34
    Checking thiserror v2.0.20
    Checking half v2.7.1
    Checking futures-task v0.3.34
    Checking futures-util v0.3.34
    Checking ciborium-ll v0.2.2
    Checking futures-channel v0.3.34
    Checking ppv-lite86 v0.2.21
   Compiling zeroize_derive v1.5.0
    Checking deranged v0.5.9
    Checking num-conv v0.2.2
    Checking powerfmt v0.2.1
    Checking time-core v0.1.9
    Checking contextra-types v0.1.0 (<REPO>/crates/contextra-types)
    Checking time v0.3.55
    Checking futures v0.3.34
    Checking zeroize v1.9.0
    Checking rand_chacha v0.9.0
    Checking ciborium v0.2.2
    Checking tinytemplate v1.2.1
    Checking lopdf v0.48.0
    Checking zip v9.9.0
    Checking proptest v1.11.0
    Checking criterion v0.5.1
    Checking contextra-ingest v0.1.0 (<REPO>/crates/contextra-ingest)
    Finished `dev` profile [unoptimized] target(s) in 53.18s

$ cargo clippy -p contextra-mcp --no-deps --all-targets --locked -- -D warnings
    Checking tokio v1.54.1
    Checking contextra-types v0.1.0 (<REPO>/crates/contextra-types)
    Checking contextra-ports v0.1.0 (<REPO>/crates/contextra-ports)
    Checking contextra-sys v0.1.0 (<REPO>/crates/contextra-sys)
    Checking contextra-crypto v0.1.0 (<REPO>/crates/contextra-crypto)
    Checking contextra-simd v0.1.0 (<REPO>/crates/contextra-simd)
    Checking contextra-vector v0.1.0 (<REPO>/crates/contextra-vector)
    Checking contextra-text v0.1.0 (<REPO>/crates/contextra-text)
    Checking contextra-ingest v0.1.0 (<REPO>/crates/contextra-ingest)
    Checking tokio-util v0.7.19
    Checking hyper v1.13.0
    Checking tokio-rustls v0.26.6
    Checking tower v0.5.3
    Checking hyper-util v0.1.21
    Checking tower-http v0.6.11
    Checking contextra-store v0.1.0 (<REPO>/crates/contextra-store)
    Checking hyper-rustls v0.27.10
    Checking reqwest v0.12.28
    Checking contextra-infer-http v0.1.0 (<REPO>/crates/contextra-infer-http)
    Checking contextra-engine v0.1.0 (<REPO>/crates/contextra-engine)
    Checking contextra v0.1.0 (<REPO>/crates/contextra)
    Checking contextra-mcp v0.1.0 (<REPO>/crates/contextra-mcp)
    Finished `dev` profile [unoptimized] target(s) in 24.54s

$ cargo clippy -p contextra-ports --no-deps --all-targets --locked -- -D warnings
    Checking tempfile v3.27.0
    Checking contextra-types v0.1.0 (<REPO>/crates/contextra-types)
    Checking rusty-fork v0.3.1
    Checking proptest v1.11.0
    Checking contextra-ports v0.1.0 (<REPO>/crates/contextra-ports)
    Finished `dev` profile [unoptimized] target(s) in 5.42s

$ cargo clippy -p contextra-simd --no-deps --all-targets --locked -- -D warnings
   Compiling syn v2.0.119
   Compiling serde_core v1.0.229
   Compiling serde v1.0.229
    Checking serde_json v1.0.157
   Compiling simsimd v6.5.16
   Compiling zerocopy-derive v0.8.56
    Checking zerocopy v0.8.56
    Checking tinytemplate v1.2.1
    Checking contextra-simd v0.1.0 (<REPO>/crates/contextra-simd)
    Checking half v2.7.1
    Checking ppv-lite86 v0.2.21
    Checking ciborium-ll v0.2.2
    Checking ciborium v0.2.2
    Checking rand_chacha v0.9.0
    Checking proptest v1.11.0
    Checking criterion v0.5.1
    Finished `dev` profile [unoptimized] target(s) in 17.63s

$ cargo clippy -p contextra-store --no-deps --all-targets --locked --features fault-injection,test-hooks -- -D warnings
    Checking contextra-types v0.1.0 (<REPO>/crates/contextra-types)
    Checking contextra-sys v0.1.0 (<REPO>/crates/contextra-sys)
    Checking ahash v0.8.12
    Checking criterion v0.5.1
    Checking contextra-ports v0.1.0 (<REPO>/crates/contextra-ports)
    Checking contextra-crypto v0.1.0 (<REPO>/crates/contextra-crypto)
    Checking contextra-testkit v0.1.0 (<REPO>/crates/contextra-testkit)
    Checking contextra-store v0.1.0 (<REPO>/crates/contextra-store)
    Finished `dev` profile [unoptimized] target(s) in 37.09s

$ cargo clippy -p contextra-sys --no-deps --all-targets --locked -- -D warnings
    Checking regex-syntax v0.8.11
    Checking contextra-types v0.1.0 (<REPO>/crates/contextra-types)
    Checking tracing v0.1.44
    Checking regex-automata v0.4.18
    Checking contextra-ports v0.1.0 (<REPO>/crates/contextra-ports)
    Checking contextra-testkit v0.1.0 (<REPO>/crates/contextra-testkit)
    Checking regex v1.13.1
    Checking criterion v0.5.1
    Checking contextra-sys v0.1.0 (<REPO>/crates/contextra-sys)
    Finished `dev` profile [unoptimized] target(s) in 6.40s

$ cargo clippy -p contextra-testkit --no-deps --all-targets --locked -- -D warnings
    Checking contextra-types v0.1.0 (<REPO>/crates/contextra-types)
    Checking criterion v0.5.1
    Checking contextra-ports v0.1.0 (<REPO>/crates/contextra-ports)
    Checking contextra-testkit v0.1.0 (<REPO>/crates/contextra-testkit)
    Finished `dev` profile [unoptimized] target(s) in 6.30s

$ cargo clippy -p contextra-text --no-deps --all-targets --locked --features inspect -- -D warnings
    Checking futures-sink v0.3.34
    Checking contextra-types v0.1.0 (<REPO>/crates/contextra-types)
    Checking futures-channel v0.3.34
    Checking futures-util v0.3.34
    Checking tokio v1.54.1
    Checking futures-executor v0.3.34
    Checking futures v0.3.34
    Checking contextra-ports v0.1.0 (<REPO>/crates/contextra-ports)
    Checking ciborium v0.2.2
    Checking contextra-text v0.1.0 (<REPO>/crates/contextra-text)
    Checking criterion v0.5.1
error: use of a disallowed method `core::result::Result::ok`
   --> crates/contextra-text/src/memory_index.rs:219:52
    |
219 |         let target_raw = DocIdRaw::try_from(key.0).ok();
    |                                                    ^^
    |
    = note: D-93: Kein stilles Verwerfen von Fehlern mit .ok(); Fehler weiterreichen oder #[expect(..., reason = "D-93/<kategorie>: ...")] verwenden.
    = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#disallowed_methods
    = note: `-D clippy::disallowed-methods` implied by `-D warnings`
    = help: to override `-D warnings` add `#[allow(clippy::disallowed_methods)]`

error: could not compile `contextra-text` (lib) due to 1 previous error
warning: build failed, waiting for other jobs to finish...
error: could not compile `contextra-text` (lib test) due to 1 previous error

$ cargo clippy -p contextra-types --no-deps --all-targets --locked -- -D warnings
    Checking ciborium v0.2.2
    Checking tinytemplate v1.2.1
    Checking contextra-types v0.1.0 (<REPO>/crates/contextra-types)
    Checking criterion v0.5.1
    Finished `dev` profile [unoptimized] target(s) in 8.50s

$ cargo clippy -p contextra-vector --no-deps --all-targets --locked -- -D warnings
    Checking ppv-lite86 v0.2.21
   Compiling generator v0.8.9
    Checking contextra-types v0.1.0 (<REPO>/crates/contextra-types)
    Checking contextra-sys v0.1.0 (<REPO>/crates/contextra-sys)
    Checking rand_chacha v0.3.1
    Checking rand_chacha v0.9.0
    Checking contextra-simd v0.1.0 (<REPO>/crates/contextra-simd)
    Checking contextra-ports v0.1.0 (<REPO>/crates/contextra-ports)
    Checking scoped-tls v1.0.1
    Checking proptest v1.11.0
    Checking loom v0.7.2
    Checking criterion v0.5.1
    Checking rand v0.8.8
    Checking contextra-vector v0.1.0 (<REPO>/crates/contextra-vector)
    Finished `dev` profile [unoptimized] target(s) in 10.45s

$ cargo clippy -p storebench --no-deps --all-targets --locked -- -D warnings
    Checking contextra-types v0.1.0 (<REPO>/crates/contextra-types)
    Checking foldhash v0.2.0
    Checking hashbrown v0.17.1
    Checking indexmap v2.14.1
    Checking contextra-ports v0.1.0 (<REPO>/crates/contextra-ports)
    Checking contextra-sys v0.1.0 (<REPO>/crates/contextra-sys)
   Compiling pkg-config v0.3.34
   Compiling vcpkg v0.2.15
    Checking contextra-crypto v0.1.0 (<REPO>/crates/contextra-crypto)
    Checking contextra-simd v0.1.0 (<REPO>/crates/contextra-simd)
   Compiling libsqlite3-sys v0.39.1
    Checking lopdf v0.48.0
    Checking zip v9.9.0
    Checking contextra-vector v0.1.0 (<REPO>/crates/contextra-vector)
    Checking contextra-store v0.1.0 (<REPO>/crates/contextra-store)
    Checking contextra-text v0.1.0 (<REPO>/crates/contextra-text)
    Checking contextra-ingest v0.1.0 (<REPO>/crates/contextra-ingest)
    Checking contextra-engine v0.1.0 (<REPO>/crates/contextra-engine)
    Checking contextra-infer-http v0.1.0 (<REPO>/crates/contextra-infer-http)
    Checking hashlink v0.12.2
    Checking fallible-iterator v0.3.0
    Checking fallible-streaming-iterator v0.1.9
    Checking contextra v0.1.0 (<REPO>/crates/contextra)
    Checking rusqlite v0.41.1
    Checking storebench v0.1.0 (<REPO>/tools/storebench)
    Finished `dev` profile [unoptimized] target(s) in 19.45s
```

## `stress__engine__par_1` - FAIL

146 Tests (par#1), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build]

```

##### par#1: cargo nextest run --release -p contextra-engine --locked --no-fail-fast --retries 0 --color never --status-level pass --no-tests pass --features test-utils --lib --test relations --test integration --test document_lifecycle --test v3e_red --test catalog --test en_regressions --test commit_crash --test commit_semantics --test erase --test erase_residue --test install_key_open --test filter_metadata_eval --test open_report --test erase_generations --test key_provider --test loom_vis_table --test relation_erasure_conformance --test upsert_erase_100_rounds
    Finished `release` profile [optimized] target(s) in 0.25s
────────────
 Nextest run ID 6e3f5092-0b63-4557-b47d-4fbe95542d62 with nextest profile: default
    Starting 146 tests across 19 binaries (1 test skipped)
        PASS [   0.014s] (  1/146) contextra-engine apply::decode_tests::corrupt_record_is_not_skipped
        PASS [   0.014s] (  2/146) contextra-engine apply::decode_tests::manifest_key_parsing_separates_foreign_from_corrupt
        PASS [   0.014s] (  3/146) contextra-engine apply::metadata::tests::metadata_index_evaluates_all_operators_and_remaps
        PASS [   0.017s] (  4/146) contextra-engine apply::freeze_delta_tests::cutover_frame_rekeys_view
        PASS [   0.018s] (  5/146) contextra-engine apply::freeze_delta_tests::freeze_delta_contains_only_changes_since
        PASS [   0.018s] (  6/146) contextra-engine apply::freeze_delta_tests::p4_restore_uses_segment_postings_on_fp_match_and_falls_back_on_mismatch
        PASS [   0.014s] (  7/146) contextra-engine apply::metadata::tests::zahlen_werden_exakt_verglichen_und_normalisiert
        PASS [   0.015s] (  8/146) contextra-engine apply::views::tests::stale_build_keeps_dirty
        PASS [   0.018s] (  9/146) contextra-engine apply::views::text_view_tests::erase_bereinigt_auch_unter_der_schwelle
        PASS [   0.018s] ( 10/146) contextra-engine apply::views::text_view_tests::bereinigung_wartet_auf_den_aeltesten_leser
        PASS [   0.017s] ( 11/146) contextra-engine apply::views::text_view_tests::erase_respektiert_aeltesten_leser
        PASS [   0.016s] ( 12/146) contextra-engine apply::views::text_view_tests::freeze_enthaelt_keine_retirten_slots
        PASS [   0.017s] ( 13/146) contextra-engine apply::views::text_view_tests::restore_segment_postings_gleicht_tail
        PASS [   0.018s] ( 14/146) contextra-engine apply::views::text_view_tests::stats_over_gleicht_corpus_stats_over_nach_insert_purge_und_remap
        PASS [   0.013s] ( 15/146) contextra-engine apply::vis_table::tests::overflow_pages_support_insert_retire_and_snapshots
        PASS [   0.013s] ( 16/146) contextra-engine collection::doc_locks::tests::purge_many_dedupliziert_streifen_ohne_selbst_deadlock
        PASS [   0.014s] ( 17/146) contextra-engine collection::doc_locks::tests::purge_many_gegenlaeufige_reihenfolge_ohne_deadlock
        PASS [   0.085s] ( 18/146) contextra-engine apply::cutover_tests::compact_collection_rekeys_engine_view_live_and_after_replay
        PASS [   0.044s] ( 19/146) contextra-engine collection::doc_locks::tests::exklusiv_sperrt_geteilt_und_geteilte_teilen
        PASS [   0.112s] ( 20/146) contextra-engine collection::search_slots_tests::fremder_mandant_wartet_nicht
        FAIL [   0.139s] ( 21/146) contextra-engine collection::search_slots_tests::cutover_zwischen_pin_und_sicht_leert_scope_nicht
  stdout ───

    running 1 test
    test collection::search_slots_tests::cutover_zwischen_pin_und_sicht_leert_scope_nicht ... FAILED

    failures:

    failures:
        collection::search_slots_tests::cutover_zwischen_pin_und_sicht_leert_scope_nicht

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 47 filtered out; finished in 0.12s

  stderr ───

    thread 'collection::search_slots_tests::cutover_zwischen_pin_und_sicht_leert_scope_nicht' panicked at crates/contextra-engine/src/collection/search_slots_tests.rs:231:5:
    assertion `left == right` failed
      left: GenerationId(0)
     right: GenerationId(1)
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.168s] ( 22/146) contextra-engine collection::purge_tests::older_generations_liest_jede_seite_einmal
        PASS [   0.236s] ( 23/146) contextra-engine collection::search_slots_tests::platz_gehoert_dem_blocking_task
        PASS [   0.320s] ( 24/146) contextra-engine apply::views::tests::hnsw_catches_up_without_blocking_commit
        PASS [   0.159s] ( 25/146) contextra-engine collection::search_slots_tests::wartende_suche_haelt_keinen_pin
        PASS [   0.091s] ( 26/146) contextra-engine collection::tests::bulk_failure_keeps_error_class
        PASS [   0.169s] ( 27/146) contextra-engine collection::tests::compact_now_verdichtet_trotz_unterschrittener_schwelle
        PASS [   0.010s] ( 28/146) contextra-engine commit::prepare::tests::duplicate_chunk_index_is_invalid_input
        PASS [   0.011s] ( 29/146) contextra-engine commit::prepare::tests::prepare_write_handles_fcw_noop_and_manifest_only
        PASS [   0.011s] ( 30/146) contextra-engine commit::prepare::tests::validate_write_rejects_invalid_inputs
        PASS [   0.011s] ( 31/146) contextra-engine commit::prepare::tests::write_with_foreign_collection_is_invalid_input
        PASS [   0.533s] ( 32/146) contextra-engine apply::views::tests::hnsw_union_flat_matches_exact_scan
        PASS [   0.010s] ( 33/146) contextra-engine commit::tests::commit_outcome_unknown_keeps_class
        PASS [   0.010s] ( 34/146) contextra-engine commit::prepare::tests::write_with_reserved_ctx_metadata_prefix_is_invalid_input
        PASS [   0.010s] ( 35/146) contextra-engine erasure::kernel::tests::never_cancel_unthrottled_and_erasure_id_are_deterministic
        PASS [   0.011s] ( 36/146) contextra-engine metrics_names::tests::panicking_sink_is_swallowed_by_safe_helpers
        PASS [   0.185s] ( 37/146) contextra-engine collection::tests::compaction_triggers_at_retired_ratio
        PASS [   0.177s] ( 38/146) contextra-engine collection::tests::suche_stoesst_hnsw_aufbau_an
        PASS [   0.027s] ( 39/146) contextra-engine packer::tests::marker_in_text_yields_other_marker
        PASS [   0.033s] ( 40/146) contextra-engine packer::tests::empty_budget_dedup_edges_first_and_trimming
        PASS [   0.010s] ( 41/146) contextra-engine relations::path::tests::find_paths_stoppable_immediate_cancel_returns_empty_with_flag
        PASS [   0.031s] ( 42/146) contextra-engine packer::tests::recall_is_byte_stable_and_respects_budget
        PASS [   0.012s] ( 43/146) contextra-engine relations::path::tests::find_paths_stoppable_respects_stride_and_returns_anytime_results
        PASS [   0.012s] ( 44/146) contextra-engine search::fusion::tests::fuse_weighted_combines_signals_and_breaks_ties_deterministically
        PASS [   0.593s] ( 45/146) contextra-engine collection::search_slots_tests::suche_blockiert_executor_nicht
        PASS [   0.274s] ( 46/146) contextra-engine::catalog other_fingerprint_is_model_mismatch
        PASS [   0.078s] ( 47/146) contextra-engine::catalog unknown_collection_is_not_found
        PASS [   0.051s] ( 48/146) contextra-engine::commit_crash one_fsync_per_document
        PASS [   0.378s] ( 49/146) contextra-engine::catalog collection_is_found_after_reopen
        PASS [   0.380s] ( 50/146) contextra-engine::catalog acl_survives_clean_reopen
        PASS [   0.376s] ( 51/146) contextra-engine::catalog second_tenant_collection_accepts_writes
        PASS [   0.375s] ( 52/146) contextra-engine::commit_crash insert_is_atomic_and_durable_at_every_crash_point
        PASS [   0.407s] ( 53/146) contextra-engine::commit_crash upsert_crash_keeps_old_or_new_never_mixed
        PASS [   0.411s] ( 54/146) contextra-engine::commit_semantics disjoint_documents_both_commit
        PASS [   0.441s] ( 55/146) contextra-engine::commit_semantics erase_document_survives_restart
        PASS [   0.399s] ( 56/146) contextra-engine::commit_semantics late_vector_is_not_noop
        PASS [   0.050s] ( 57/146) contextra-engine::commit_semantics t_out_wal_fsync_eio_is_outcome_unknown_and_poisons
        PASS [   0.404s] ( 58/146) contextra-engine::commit_semantics one_commit_updates_every_view
        PASS [   0.389s] ( 59/146) contextra-engine::commit_semantics st36_lost_update_rejected
        PASS [   0.835s] ( 60/146) contextra-engine::commit_semantics delete_races_cutover
        PASS [   0.667s] ( 61/146) contextra-engine::commit_semantics readers_never_see_a_torn_document
        PASS [   0.404s] ( 62/146) contextra-engine::document_lifecycle delete_document_removes_every_chunk_across_restart
        PASS [   0.369s] ( 63/146) contextra-engine::document_lifecycle get_reads_latest_committed_state
        PASS [   0.373s] ( 64/146) contextra-engine::en_regressions foreign_principal_sees_nothing
        PASS [   0.397s] ( 65/146) contextra-engine::document_lifecycle replace_document_drops_stale_chunks_and_is_all_or_nothing
        PASS [   0.409s] ( 66/146) contextra-engine::en_regressions search_with_huge_k_is_rejected_not_panicking
        PASS [   0.406s] ( 67/146) contextra-engine::en_regressions search_wrong_dim_is_rejected
        PASS [   0.399s] ( 68/146) contextra-engine::en_regressions taint_excluded_before_topk_after_reopen
        PASS [   0.444s] ( 69/146) contextra-engine::erase doc_stays_writable_after_cutover
        PASS [   0.322s] ( 70/146) contextra-engine::erase erase_accepted_reports_retired
        PASS [   0.810s] ( 71/146) contextra-engine::en_regressions p4_reopen_from_segments_and_wal_gap_matches_live_text_search
        PASS [   0.380s] ( 72/146) contextra-engine::erase erase_dead_slot_is_rejected_and_blocks_nothing
        PASS [   0.483s] ( 73/146) contextra-engine::erase erase_document_purged_removes_bytes
        PASS [   3.032s] ( 74/146) contextra-engine collection::search_slots_tests::punktpruefung_gleicht_vollem_scope
        PASS [   0.755s] ( 75/146) contextra-engine::erase erase_all_slots_leaves_deletable_doc
        PASS [   0.453s] ( 76/146) contextra-engine::erase erase_slots_survives_reopen
        PASS [   0.487s] ( 77/146) contextra-engine::erase erase_slots_then_delete_and_upsert_succeed
        PASS [   0.781s] ( 78/146) contextra-engine::erase gate_survives_cutover
        PASS [   0.744s] ( 79/146) contextra-engine::erase recreated_doc_stays_writable
        PASS [   4.127s] ( 80/146) contextra-engine apply::freeze_delta_tests::prop_freeze_at_and_delta_match_vis_table
        PASS [   0.825s] ( 81/146) contextra-engine::erase upsert_between_marks_and_erase_is_covered
        PASS [   0.900s] ( 82/146) contextra-engine::erase purge_retired_with_marks_covers_all_retired_versions
        PASS [   0.839s] ( 83/146) contextra-engine::erase version_never_reused_after_delete
        PASS [   1.871s] ( 84/146) contextra-engine::erase purge_retired_removes_soft_deleted_and_overwritten_versions
        PASS [   1.126s] ( 85/146) contextra-engine::erase_generations erase_nach_delete_vor_verdichtung
        PASS [   1.174s] ( 86/146) contextra-engine::erase_generations erase_nach_verdichtung_entfernt_alte_generation
        PASS [   1.425s] ( 87/146) contextra-engine::erase_generations erase_nach_zwei_verdichtungen
        PASS [   2.351s] ( 88/146) contextra-engine::erase_generations erase_nach_neustart_zwischen_verdichtung_und_erase
        PASS [   1.354s] ( 89/146) contextra-engine::erase_generations quelle_nach_erase_purged_und_wieder_loeschbar
        PASS [   1.699s] ( 90/146) contextra-engine::erase_generations purge_retired_nach_verdichtung_entfernt_alte_generation
        PASS [   0.760s] ( 91/146) contextra-engine::erase_residue wp2_quarantine_blocker_returns_outcome_unknown_never_silent_ok
        PASS [   1.938s] ( 92/146) contextra-engine::erase_residue erase_unter_64_toten_eintraegen_hinterlaesst_keine_csg2_reste_nach_flush
        PASS [   0.090s] ( 93/146) contextra-engine::erase_residue wp5c_crash_during_delete_resumes_to_zero_hits
        PASS [   1.316s] ( 94/146) contextra-engine::erase_residue wp5_negative_probe_without_purge_detects_canary
        PASS [   0.694s] ( 95/146) contextra-engine::filter_metadata_eval filter_applies_before_topk
        PASS [   0.827s] ( 96/146) contextra-engine::erase_residue wp5b_parallel_delete_and_search_never_returns_erased_after_gated
        PASS [   1.844s] ( 97/146) contextra-engine::erase_residue wp5a_canary_zero_hits_after_restart
        PASS [   0.721s] ( 98/146) contextra-engine::filter_metadata_eval filter_operators_and_bounds
        PASS [   0.010s] ( 99/146) contextra-engine::integration collection_differential_oracle::test_collection_search_differential_against_oracle
        PASS [   0.010s] (100/146) contextra-engine::integration collection_differential_oracle::test_tie_breaking_total_order_oracle
        PASS [   0.010s] (101/146) contextra-engine::integration collection_tenant_isolation_veto_f10::test_veto_f10_doc_id_namespace_isolation
        PASS [   0.010s] (102/146) contextra-engine::integration collection_tenant_isolation_veto_f10::test_veto_f10_namespace_never_from_search_params
        PASS [   0.147s] (103/146) contextra-engine::install_key_open open_auf_neuem_pfad_gelingt
        PASS [   0.764s] (104/146) contextra-engine::filter_metadata_eval filter_survives_reopen
        PASS [   0.480s] (105/146) contextra-engine::integration portierte_invarianten::fehlerpfade_liefern_typisierte_fehler
        PASS [   2.891s] (106/146) contextra-engine::erase_residue wp1_erase_residue_scan_after_update_flush_checkpoint
        PASS [   0.604s] (107/146) contextra-engine::integration portierte_invarianten::fehlender_vektor_folgt_der_degradationspolitik
        PASS [   0.769s] (108/146) contextra-engine::integration portierte_invarianten::nachgereichter_vektor_belebt_nichts_wieder
        PASS [   0.792s] (109/146) contextra-engine::integration portierte_invarianten::handles_teilen_den_stand_unter_nebenlaeufigen_schreibern
        PASS [   1.444s] (110/146) contextra-engine::integration portierte_invarianten::gleiche_folge_liefert_bitgleiche_rangfolge
        PASS [   0.011s] (111/146) contextra-engine::relation_erasure_conformance blind_relation_scanner_fails_positive_control
        PASS [   0.011s] (112/146) contextra-engine::relation_erasure_conformance c1_idempotence
        PASS [   0.011s] (113/146) contextra-engine::relation_erasure_conformance c2_resumption
        PASS [   0.011s] (114/146) contextra-engine::relation_erasure_conformance c3_scope_isolation
        PASS [   0.011s] (115/146) contextra-engine::relation_erasure_conformance c4_witness_honesty
        PASS [   0.011s] (116/146) contextra-engine::relation_erasure_conformance c5_fault_injection
        PASS [   0.011s] (117/146) contextra-engine::relation_erasure_conformance c6_cancel_safety
        PASS [   0.010s] (118/146) contextra-engine::relation_erasure_conformance c7_gate_respect
        PASS [   0.010s] (119/146) contextra-engine::relation_erasure_conformance k1_gate_idempotent
        PASS [   0.010s] (120/146) contextra-engine::relation_erasure_conformance k2_determinism
        PASS [   0.196s] (121/146) contextra-engine::relations acl_verbirgt_relationen
        PASS [   0.655s] (122/146) contextra-engine::open_report sauberer_start_meldet_keinen_verlust
        PASS [   0.697s] (123/146) contextra-engine::open_report gekuerztes_wal_ende_wird_herausgegeben
        PASS [   0.220s] (124/146) contextra-engine::relations delete_cascade_ist_transitiv_und_laesst_unbeteiligte
        PASS [   2.276s] (125/146) contextra-engine::key_provider key_provider_und_change_passphrase_am_engine_pfad
        PASS [  11.616s] (126/146) contextra-engine collection::purge_tests::erase_liest_nur_eigene_datensaetze
        PASS [   0.196s] (127/146) contextra-engine::relations gueltigkeits_und_kenntniszeit_filtern_unabhaengig
        PASS [   0.208s] (128/146) contextra-engine::relations hyperkante_ist_von_jedem_mitglied_auffindbar
        PASS [   0.298s] (129/146) contextra-engine::relations pathrag_findet_mehrschrittpfad_mit_belegen_und_achtet_richtung
        PASS [   0.338s] (130/146) contextra-engine::relations relationen_ueberstehen_kompaktierung_mit_neuen_slots
        PASS [   0.129s] (131/146) contextra-engine::relations ungueltige_relation_wird_vor_dem_commit_abgelehnt
        PASS [   1.741s] (132/146) contextra-engine::relations erase_cascade_erfasst_bereits_zurueckgezogene_ableitungen
        PASS [   0.159s] (133/146) contextra-engine::relations upsert_ersetzt_und_delete_entfernt_relationen
        PASS [   1.802s] (134/146) contextra-engine::relations erase_cascade_purged_entfernt_ableitungen_auch_nach_neustart
        PASS [   0.510s] (135/146) contextra-engine::relations relationen_ueberstehen_neustart
        PASS [   1.944s] (136/146) contextra-engine::relations erase_cascade_erfasst_zurueckgezogene_ableitungen_nach_neustart
        PASS [   0.438s] (137/146) contextra-engine::v3e_red delete_document_removes_every_chunk_across_restart
        PASS [   0.430s] (138/146) contextra-engine::v3e_red erase_and_recall_and_reembed_e2e
        PASS [   0.461s] (139/146) contextra-engine::v3e_red get_and_explain_hidden_doc_is_not_found
        PASS [   0.501s] (140/146) contextra-engine::v3e_red st36_lost_update_rejected
        PASS [   0.982s] (141/146) contextra-engine::v3e_red bm25_scores_independent_of_hidden_docs
        PASS [   0.514s] (142/146) contextra-engine::v3e_red vectors_survive_close_reopen
        PASS [   8.992s] (143/146) contextra-engine::filter_metadata_eval filtered_search_matches_flat_scan_postfilter
        PASS [  30.831s] (144/146) contextra-engine::upsert_erase_100_rounds gate_a3_hundert_runden_nebenlaeufiges_upsert_und_erase
        PASS [  41.525s] (145/146) contextra-engine::erase upsert_waehrend_purge_retired_geht_nicht_verloren
        PASS [  49.687s] (146/146) contextra-engine::erase upsert_waehrend_erase_geht_nicht_verloren
────────────
     Summary [  53.057s] 146 tests run: 145 passed, 1 failed, 1 skipped
        FAIL [   0.139s] ( 21/146) contextra-engine collection::search_slots_tests::cutover_zwischen_pin_und_sicht_leert_scope_nicht
error: test run failed
```

## `stress__engine__t1_2` - FAIL

146 Tests (t1#2), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build]

```

##### t1#2: cargo nextest run --release -p contextra-engine --locked --no-fail-fast --retries 0 --color never --status-level pass --no-tests pass --features test-utils --lib --test relations --test integration --test document_lifecycle --test v3e_red --test catalog --test en_regressions --test commit_crash --test commit_semantics --test erase --test erase_residue --test install_key_open --test filter_metadata_eval --test open_report --test erase_generations --test key_provider --test loom_vis_table --test relation_erasure_conformance --test upsert_erase_100_rounds --test-threads 1
    Finished `release` profile [optimized] target(s) in 0.25s
────────────
 Nextest run ID 54495b03-180c-4f70-85a4-c4d8c3136d14 with nextest profile: default
    Starting 146 tests across 19 binaries (1 test skipped)
        PASS [   0.082s] (  1/146) contextra-engine apply::cutover_tests::compact_collection_rekeys_engine_view_live_and_after_replay
        PASS [   0.010s] (  2/146) contextra-engine apply::decode_tests::corrupt_record_is_not_skipped
        PASS [   0.010s] (  3/146) contextra-engine apply::decode_tests::manifest_key_parsing_separates_foreign_from_corrupt
        PASS [   0.012s] (  4/146) contextra-engine apply::freeze_delta_tests::cutover_frame_rekeys_view
        PASS [   0.013s] (  5/146) contextra-engine apply::freeze_delta_tests::freeze_delta_contains_only_changes_since
        PASS [   0.014s] (  6/146) contextra-engine apply::freeze_delta_tests::p4_restore_uses_segment_postings_on_fp_match_and_falls_back_on_mismatch
        PASS [   4.198s] (  7/146) contextra-engine apply::freeze_delta_tests::prop_freeze_at_and_delta_match_vis_table
        PASS [   0.010s] (  8/146) contextra-engine apply::metadata::tests::metadata_index_evaluates_all_operators_and_remaps
        PASS [   0.010s] (  9/146) contextra-engine apply::metadata::tests::zahlen_werden_exakt_verglichen_und_normalisiert
        PASS [   0.213s] ( 10/146) contextra-engine apply::views::tests::hnsw_catches_up_without_blocking_commit
        PASS [   0.427s] ( 11/146) contextra-engine apply::views::tests::hnsw_union_flat_matches_exact_scan
        PASS [   0.011s] ( 12/146) contextra-engine apply::views::tests::stale_build_keeps_dirty
        PASS [   0.013s] ( 13/146) contextra-engine apply::views::text_view_tests::bereinigung_wartet_auf_den_aeltesten_leser
        PASS [   0.012s] ( 14/146) contextra-engine apply::views::text_view_tests::erase_bereinigt_auch_unter_der_schwelle
        PASS [   0.013s] ( 15/146) contextra-engine apply::views::text_view_tests::erase_respektiert_aeltesten_leser
        PASS [   0.013s] ( 16/146) contextra-engine apply::views::text_view_tests::freeze_enthaelt_keine_retirten_slots
        PASS [   0.012s] ( 17/146) contextra-engine apply::views::text_view_tests::restore_segment_postings_gleicht_tail
        PASS [   0.014s] ( 18/146) contextra-engine apply::views::text_view_tests::stats_over_gleicht_corpus_stats_over_nach_insert_purge_und_remap
        PASS [   0.010s] ( 19/146) contextra-engine apply::vis_table::tests::overflow_pages_support_insert_retire_and_snapshots
        PASS [   0.041s] ( 20/146) contextra-engine collection::doc_locks::tests::exklusiv_sperrt_geteilt_und_geteilte_teilen
        PASS [   0.011s] ( 21/146) contextra-engine collection::doc_locks::tests::purge_many_dedupliziert_streifen_ohne_selbst_deadlock
        PASS [   0.012s] ( 22/146) contextra-engine collection::doc_locks::tests::purge_many_gegenlaeufige_reihenfolge_ohne_deadlock
        PASS [   2.498s] ( 23/146) contextra-engine collection::purge_tests::erase_liest_nur_eigene_datensaetze
        PASS [   0.073s] ( 24/146) contextra-engine collection::purge_tests::older_generations_liest_jede_seite_einmal
        FAIL [   0.053s] ( 25/146) contextra-engine collection::search_slots_tests::cutover_zwischen_pin_und_sicht_leert_scope_nicht
  stdout ───

    running 1 test
    test collection::search_slots_tests::cutover_zwischen_pin_und_sicht_leert_scope_nicht ... FAILED

    failures:

    failures:
        collection::search_slots_tests::cutover_zwischen_pin_und_sicht_leert_scope_nicht

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 47 filtered out; finished in 0.04s

  stderr ───

    thread 'collection::search_slots_tests::cutover_zwischen_pin_und_sicht_leert_scope_nicht' panicked at crates/contextra-engine/src/collection/search_slots_tests.rs:231:5:
    assertion `left == right` failed
      left: GenerationId(0)
     right: GenerationId(1)
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.043s] ( 26/146) contextra-engine collection::search_slots_tests::fremder_mandant_wartet_nicht
        PASS [   0.168s] ( 27/146) contextra-engine collection::search_slots_tests::platz_gehoert_dem_blocking_task
        PASS [   1.088s] ( 28/146) contextra-engine collection::search_slots_tests::punktpruefung_gleicht_vollem_scope
        PASS [   0.549s] ( 29/146) contextra-engine collection::search_slots_tests::suche_blockiert_executor_nicht
        PASS [   0.117s] ( 30/146) contextra-engine collection::search_slots_tests::wartende_suche_haelt_keinen_pin
        PASS [   0.046s] ( 31/146) contextra-engine collection::tests::bulk_failure_keeps_error_class
        PASS [   0.070s] ( 32/146) contextra-engine collection::tests::compact_now_verdichtet_trotz_unterschrittener_schwelle
        PASS [   0.075s] ( 33/146) contextra-engine collection::tests::compaction_triggers_at_retired_ratio
        PASS [   0.103s] ( 34/146) contextra-engine collection::tests::suche_stoesst_hnsw_aufbau_an
        PASS [   0.010s] ( 35/146) contextra-engine commit::prepare::tests::duplicate_chunk_index_is_invalid_input
        PASS [   0.010s] ( 36/146) contextra-engine commit::prepare::tests::prepare_write_handles_fcw_noop_and_manifest_only
        PASS [   0.010s] ( 37/146) contextra-engine commit::prepare::tests::validate_write_rejects_invalid_inputs
        PASS [   0.011s] ( 38/146) contextra-engine commit::prepare::tests::write_with_foreign_collection_is_invalid_input
        PASS [   0.010s] ( 39/146) contextra-engine commit::prepare::tests::write_with_reserved_ctx_metadata_prefix_is_invalid_input
        PASS [   0.010s] ( 40/146) contextra-engine commit::tests::commit_outcome_unknown_keeps_class
        PASS [   0.011s] ( 41/146) contextra-engine erasure::kernel::tests::never_cancel_unthrottled_and_erasure_id_are_deterministic
        PASS [   0.011s] ( 42/146) contextra-engine metrics_names::tests::panicking_sink_is_swallowed_by_safe_helpers
        PASS [   0.027s] ( 43/146) contextra-engine packer::tests::empty_budget_dedup_edges_first_and_trimming
        PASS [   0.020s] ( 44/146) contextra-engine packer::tests::marker_in_text_yields_other_marker
        PASS [   0.019s] ( 45/146) contextra-engine packer::tests::recall_is_byte_stable_and_respects_budget
        PASS [   0.010s] ( 46/146) contextra-engine relations::path::tests::find_paths_stoppable_immediate_cancel_returns_empty_with_flag
        PASS [   0.011s] ( 47/146) contextra-engine relations::path::tests::find_paths_stoppable_respects_stride_and_returns_anytime_results
        PASS [   0.010s] ( 48/146) contextra-engine search::fusion::tests::fuse_weighted_combines_signals_and_breaks_ties_deterministically
        PASS [   0.137s] ( 49/146) contextra-engine::catalog acl_survives_clean_reopen
        PASS [   0.132s] ( 50/146) contextra-engine::catalog collection_is_found_after_reopen
        PASS [   0.101s] ( 51/146) contextra-engine::catalog other_fingerprint_is_model_mismatch
        PASS [   0.152s] ( 52/146) contextra-engine::catalog second_tenant_collection_accepts_writes
        PASS [   0.035s] ( 53/146) contextra-engine::catalog unknown_collection_is_not_found
        PASS [   0.183s] ( 54/146) contextra-engine::commit_crash insert_is_atomic_and_durable_at_every_crash_point
        PASS [   0.030s] ( 55/146) contextra-engine::commit_crash one_fsync_per_document
        PASS [   0.174s] ( 56/146) contextra-engine::commit_crash upsert_crash_keeps_old_or_new_never_mixed
        PASS [   0.278s] ( 57/146) contextra-engine::commit_semantics delete_races_cutover
        PASS [   0.131s] ( 58/146) contextra-engine::commit_semantics disjoint_documents_both_commit
        PASS [   0.152s] ( 59/146) contextra-engine::commit_semantics erase_document_survives_restart
        PASS [   0.138s] ( 60/146) contextra-engine::commit_semantics late_vector_is_not_noop
        PASS [   0.144s] ( 61/146) contextra-engine::commit_semantics one_commit_updates_every_view
        PASS [   0.223s] ( 62/146) contextra-engine::commit_semantics readers_never_see_a_torn_document
        PASS [   0.145s] ( 63/146) contextra-engine::commit_semantics st36_lost_update_rejected
        PASS [   0.035s] ( 64/146) contextra-engine::commit_semantics t_out_wal_fsync_eio_is_outcome_unknown_and_poisons
        PASS [   0.347s] ( 65/146) contextra-engine::document_lifecycle delete_document_removes_every_chunk_across_restart
        PASS [   0.206s] ( 66/146) contextra-engine::document_lifecycle get_reads_latest_committed_state
        PASS [   0.167s] ( 67/146) contextra-engine::document_lifecycle replace_document_drops_stale_chunks_and_is_all_or_nothing
        PASS [   0.169s] ( 68/146) contextra-engine::en_regressions foreign_principal_sees_nothing
        PASS [   0.502s] ( 69/146) contextra-engine::en_regressions p4_reopen_from_segments_and_wal_gap_matches_live_text_search
        PASS [   0.154s] ( 70/146) contextra-engine::en_regressions search_with_huge_k_is_rejected_not_panicking
        PASS [   0.153s] ( 71/146) contextra-engine::en_regressions search_wrong_dim_is_rejected
        PASS [   0.158s] ( 72/146) contextra-engine::en_regressions taint_excluded_before_topk_after_reopen
        PASS [   0.170s] ( 73/146) contextra-engine::erase doc_stays_writable_after_cutover
        PASS [   0.122s] ( 74/146) contextra-engine::erase erase_accepted_reports_retired
        PASS [   0.422s] ( 75/146) contextra-engine::erase erase_all_slots_leaves_deletable_doc
        PASS [   0.177s] ( 76/146) contextra-engine::erase erase_dead_slot_is_rejected_and_blocks_nothing
        PASS [   0.199s] ( 77/146) contextra-engine::erase erase_document_purged_removes_bytes
        PASS [   0.181s] ( 78/146) contextra-engine::erase erase_slots_survives_reopen
        PASS [   0.171s] ( 79/146) contextra-engine::erase erase_slots_then_delete_and_upsert_succeed
        PASS [   0.162s] ( 80/146) contextra-engine::erase gate_survives_cutover
        PASS [   0.338s] ( 81/146) contextra-engine::erase purge_retired_removes_soft_deleted_and_overwritten_versions
        PASS [   0.152s] ( 82/146) contextra-engine::erase purge_retired_with_marks_covers_all_retired_versions
        PASS [   0.126s] ( 83/146) contextra-engine::erase recreated_doc_stays_writable
        PASS [   0.145s] ( 84/146) contextra-engine::erase upsert_between_marks_and_erase_is_covered
        PASS [  27.943s] ( 85/146) contextra-engine::erase upsert_waehrend_erase_geht_nicht_verloren
        PASS [  16.465s] ( 86/146) contextra-engine::erase upsert_waehrend_purge_retired_geht_nicht_verloren
        PASS [   0.153s] ( 87/146) contextra-engine::erase version_never_reused_after_delete
        PASS [   0.193s] ( 88/146) contextra-engine::erase_generations erase_nach_delete_vor_verdichtung
        PASS [   0.411s] ( 89/146) contextra-engine::erase_generations erase_nach_neustart_zwischen_verdichtung_und_erase
        PASS [   0.235s] ( 90/146) contextra-engine::erase_generations erase_nach_verdichtung_entfernt_alte_generation
        PASS [   0.274s] ( 91/146) contextra-engine::erase_generations erase_nach_zwei_verdichtungen
        PASS [   0.296s] ( 92/146) contextra-engine::erase_generations purge_retired_nach_verdichtung_entfernt_alte_generation
        PASS [   0.246s] ( 93/146) contextra-engine::erase_generations quelle_nach_erase_purged_und_wieder_loeschbar
        PASS [   0.394s] ( 94/146) contextra-engine::erase_residue erase_unter_64_toten_eintraegen_hinterlaesst_keine_csg2_reste_nach_flush
        PASS [   0.656s] ( 95/146) contextra-engine::erase_residue wp1_erase_residue_scan_after_update_flush_checkpoint
        PASS [   0.233s] ( 96/146) contextra-engine::erase_residue wp2_quarantine_blocker_returns_outcome_unknown_never_silent_ok
        PASS [   0.348s] ( 97/146) contextra-engine::erase_residue wp5_negative_probe_without_purge_detects_canary
        PASS [   0.416s] ( 98/146) contextra-engine::erase_residue wp5a_canary_zero_hits_after_restart
        PASS [   0.188s] ( 99/146) contextra-engine::erase_residue wp5b_parallel_delete_and_search_never_returns_erased_after_gated
        PASS [   0.045s] (100/146) contextra-engine::erase_residue wp5c_crash_during_delete_resumes_to_zero_hits
        PASS [   0.176s] (101/146) contextra-engine::filter_metadata_eval filter_applies_before_topk
        PASS [   0.172s] (102/146) contextra-engine::filter_metadata_eval filter_operators_and_bounds
        PASS [   0.176s] (103/146) contextra-engine::filter_metadata_eval filter_survives_reopen
        PASS [   2.639s] (104/146) contextra-engine::filter_metadata_eval filtered_search_matches_flat_scan_postfilter
        PASS [   0.038s] (105/146) contextra-engine::install_key_open open_auf_neuem_pfad_gelingt
        PASS [   0.010s] (106/146) contextra-engine::integration collection_differential_oracle::test_collection_search_differential_against_oracle
        PASS [   0.010s] (107/146) contextra-engine::integration collection_differential_oracle::test_tie_breaking_total_order_oracle
        PASS [   0.010s] (108/146) contextra-engine::integration collection_tenant_isolation_veto_f10::test_veto_f10_doc_id_namespace_isolation
        PASS [   0.010s] (109/146) contextra-engine::integration collection_tenant_isolation_veto_f10::test_veto_f10_namespace_never_from_search_params
        PASS [   0.155s] (110/146) contextra-engine::integration portierte_invarianten::fehlender_vektor_folgt_der_degradationspolitik
        PASS [   0.126s] (111/146) contextra-engine::integration portierte_invarianten::fehlerpfade_liefern_typisierte_fehler
        PASS [   0.300s] (112/146) contextra-engine::integration portierte_invarianten::gleiche_folge_liefert_bitgleiche_rangfolge
        PASS [   0.144s] (113/146) contextra-engine::integration portierte_invarianten::handles_teilen_den_stand_unter_nebenlaeufigen_schreibern
        PASS [   0.141s] (114/146) contextra-engine::integration portierte_invarianten::nachgereichter_vektor_belebt_nichts_wieder
        PASS [   1.935s] (115/146) contextra-engine::key_provider key_provider_und_change_passphrase_am_engine_pfad
        PASS [   0.171s] (116/146) contextra-engine::open_report gekuerztes_wal_ende_wird_herausgegeben
        PASS [   0.166s] (117/146) contextra-engine::open_report sauberer_start_meldet_keinen_verlust
        PASS [   0.009s] (118/146) contextra-engine::relation_erasure_conformance blind_relation_scanner_fails_positive_control
        PASS [   0.010s] (119/146) contextra-engine::relation_erasure_conformance c1_idempotence
        PASS [   0.010s] (120/146) contextra-engine::relation_erasure_conformance c2_resumption
        PASS [   0.010s] (121/146) contextra-engine::relation_erasure_conformance c3_scope_isolation
        PASS [   0.010s] (122/146) contextra-engine::relation_erasure_conformance c4_witness_honesty
        PASS [   0.010s] (123/146) contextra-engine::relation_erasure_conformance c5_fault_injection
        PASS [   0.011s] (124/146) contextra-engine::relation_erasure_conformance c6_cancel_safety
        PASS [   0.010s] (125/146) contextra-engine::relation_erasure_conformance c7_gate_respect
        PASS [   0.010s] (126/146) contextra-engine::relation_erasure_conformance k1_gate_idempotent
        PASS [   0.010s] (127/146) contextra-engine::relation_erasure_conformance k2_determinism
        PASS [   0.063s] (128/146) contextra-engine::relations acl_verbirgt_relationen
        PASS [   0.069s] (129/146) contextra-engine::relations delete_cascade_ist_transitiv_und_laesst_unbeteiligte
        PASS [   0.378s] (130/146) contextra-engine::relations erase_cascade_erfasst_bereits_zurueckgezogene_ableitungen
        PASS [   0.539s] (131/146) contextra-engine::relations erase_cascade_erfasst_zurueckgezogene_ableitungen_nach_neustart
        PASS [   0.614s] (132/146) contextra-engine::relations erase_cascade_purged_entfernt_ableitungen_auch_nach_neustart
        PASS [   0.087s] (133/146) contextra-engine::relations gueltigkeits_und_kenntniszeit_filtern_unabhaengig
        PASS [   0.059s] (134/146) contextra-engine::relations hyperkante_ist_von_jedem_mitglied_auffindbar
        PASS [   0.060s] (135/146) contextra-engine::relations pathrag_findet_mehrschrittpfad_mit_belegen_und_achtet_richtung
        PASS [   0.089s] (136/146) contextra-engine::relations relationen_ueberstehen_kompaktierung_mit_neuen_slots
        PASS [   0.139s] (137/146) contextra-engine::relations relationen_ueberstehen_neustart
        PASS [   0.045s] (138/146) contextra-engine::relations ungueltige_relation_wird_vor_dem_commit_abgelehnt
        PASS [   0.054s] (139/146) contextra-engine::relations upsert_ersetzt_und_delete_entfernt_relationen
        PASS [  14.693s] (140/146) contextra-engine::upsert_erase_100_rounds gate_a3_hundert_runden_nebenlaeufiges_upsert_und_erase
        PASS [   0.321s] (141/146) contextra-engine::v3e_red bm25_scores_independent_of_hidden_docs
        PASS [   0.155s] (142/146) contextra-engine::v3e_red delete_document_removes_every_chunk_across_restart
        PASS [   0.138s] (143/146) contextra-engine::v3e_red erase_and_recall_and_reembed_e2e
        PASS [   0.181s] (144/146) contextra-engine::v3e_red get_and_explain_hidden_doc_is_not_found
        PASS [   0.165s] (145/146) contextra-engine::v3e_red st36_lost_update_rejected
        PASS [   0.188s] (146/146) contextra-engine::v3e_red vectors_survive_close_reopen
────────────
     Summary [  89.668s] 146 tests run: 145 passed, 1 failed, 1 skipped
        FAIL [   0.053s] ( 25/146) contextra-engine collection::search_slots_tests::cutover_zwischen_pin_und_sicht_leert_scope_nicht
error: test run failed
```

## `stress__engine__t2n_3` - FAIL

146 Tests (t2n#3), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build]

```

##### t2n#3: cargo nextest run --release -p contextra-engine --locked --no-fail-fast --retries 0 --color never --status-level pass --no-tests pass --features test-utils --lib --test relations --test integration --test document_lifecycle --test v3e_red --test catalog --test en_regressions --test commit_crash --test commit_semantics --test erase --test erase_residue --test install_key_open --test filter_metadata_eval --test open_report --test erase_generations --test key_provider --test loom_vis_table --test relation_erasure_conformance --test upsert_erase_100_rounds --test-threads 4
    Finished `release` profile [optimized] target(s) in 0.25s
────────────
 Nextest run ID 0fa2a86f-17d5-4ad6-8239-61f940b50658 with nextest profile: default
    Starting 146 tests across 19 binaries (1 test skipped)
        PASS [   0.012s] (  1/146) contextra-engine apply::decode_tests::manifest_key_parsing_separates_foreign_from_corrupt
        PASS [   0.012s] (  2/146) contextra-engine apply::decode_tests::corrupt_record_is_not_skipped
        PASS [   0.014s] (  3/146) contextra-engine apply::freeze_delta_tests::cutover_frame_rekeys_view
        PASS [   0.014s] (  4/146) contextra-engine apply::freeze_delta_tests::freeze_delta_contains_only_changes_since
        PASS [   0.014s] (  5/146) contextra-engine apply::freeze_delta_tests::p4_restore_uses_segment_postings_on_fp_match_and_falls_back_on_mismatch
        PASS [   0.010s] (  6/146) contextra-engine apply::metadata::tests::metadata_index_evaluates_all_operators_and_remaps
        PASS [   0.010s] (  7/146) contextra-engine apply::metadata::tests::zahlen_werden_exakt_verglichen_und_normalisiert
        PASS [   0.078s] (  8/146) contextra-engine apply::cutover_tests::compact_collection_rekeys_engine_view_live_and_after_replay
        PASS [   0.011s] (  9/146) contextra-engine apply::views::tests::stale_build_keeps_dirty
        PASS [   0.013s] ( 10/146) contextra-engine apply::views::text_view_tests::bereinigung_wartet_auf_den_aeltesten_leser
        PASS [   0.012s] ( 11/146) contextra-engine apply::views::text_view_tests::erase_bereinigt_auch_unter_der_schwelle
        PASS [   0.014s] ( 12/146) contextra-engine apply::views::text_view_tests::erase_respektiert_aeltesten_leser
        PASS [   0.013s] ( 13/146) contextra-engine apply::views::text_view_tests::freeze_enthaelt_keine_retirten_slots
        PASS [   0.013s] ( 14/146) contextra-engine apply::views::text_view_tests::restore_segment_postings_gleicht_tail
        PASS [   0.014s] ( 15/146) contextra-engine apply::views::text_view_tests::stats_over_gleicht_corpus_stats_over_nach_insert_purge_und_remap
        PASS [   0.010s] ( 16/146) contextra-engine apply::vis_table::tests::overflow_pages_support_insert_retire_and_snapshots
        PASS [   0.042s] ( 17/146) contextra-engine collection::doc_locks::tests::exklusiv_sperrt_geteilt_und_geteilte_teilen
        PASS [   0.011s] ( 18/146) contextra-engine collection::doc_locks::tests::purge_many_dedupliziert_streifen_ohne_selbst_deadlock
        PASS [   0.012s] ( 19/146) contextra-engine collection::doc_locks::tests::purge_many_gegenlaeufige_reihenfolge_ohne_deadlock
        PASS [   0.214s] ( 20/146) contextra-engine apply::views::tests::hnsw_catches_up_without_blocking_commit
        PASS [   0.104s] ( 21/146) contextra-engine collection::purge_tests::older_generations_liest_jede_seite_einmal
        FAIL [   0.083s] ( 22/146) contextra-engine collection::search_slots_tests::cutover_zwischen_pin_und_sicht_leert_scope_nicht
  stdout ───

    running 1 test
    test collection::search_slots_tests::cutover_zwischen_pin_und_sicht_leert_scope_nicht ... FAILED

    failures:

    failures:
        collection::search_slots_tests::cutover_zwischen_pin_und_sicht_leert_scope_nicht

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 47 filtered out; finished in 0.07s

  stderr ───

    thread 'collection::search_slots_tests::cutover_zwischen_pin_und_sicht_leert_scope_nicht' panicked at crates/contextra-engine/src/collection/search_slots_tests.rs:231:5:
    assertion `left == right` failed
      left: GenerationId(0)
     right: GenerationId(1)
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.427s] ( 23/146) contextra-engine apply::views::tests::hnsw_union_flat_matches_exact_scan
        PASS [   0.073s] ( 24/146) contextra-engine collection::search_slots_tests::fremder_mandant_wartet_nicht
        PASS [   0.192s] ( 25/146) contextra-engine collection::search_slots_tests::platz_gehoert_dem_blocking_task
        PASS [   0.591s] ( 26/146) contextra-engine collection::search_slots_tests::suche_blockiert_executor_nicht
        PASS [   0.161s] ( 27/146) contextra-engine collection::search_slots_tests::wartende_suche_haelt_keinen_pin
        PASS [   0.096s] ( 28/146) contextra-engine collection::tests::bulk_failure_keeps_error_class
        PASS [   0.120s] ( 29/146) contextra-engine collection::tests::compact_now_verdichtet_trotz_unterschrittener_schwelle
        PASS [   0.156s] ( 30/146) contextra-engine collection::tests::compaction_triggers_at_retired_ratio
        PASS [   0.156s] ( 31/146) contextra-engine collection::tests::suche_stoesst_hnsw_aufbau_an
        PASS [   0.010s] ( 32/146) contextra-engine commit::prepare::tests::duplicate_chunk_index_is_invalid_input
        PASS [   0.011s] ( 33/146) contextra-engine commit::prepare::tests::prepare_write_handles_fcw_noop_and_manifest_only
        PASS [   0.010s] ( 34/146) contextra-engine commit::prepare::tests::validate_write_rejects_invalid_inputs
        PASS [   0.010s] ( 35/146) contextra-engine commit::prepare::tests::write_with_foreign_collection_is_invalid_input
        PASS [   0.011s] ( 36/146) contextra-engine commit::prepare::tests::write_with_reserved_ctx_metadata_prefix_is_invalid_input
        PASS [   0.010s] ( 37/146) contextra-engine commit::tests::commit_outcome_unknown_keeps_class
        PASS [   0.011s] ( 38/146) contextra-engine erasure::kernel::tests::never_cancel_unthrottled_and_erasure_id_are_deterministic
        PASS [   0.011s] ( 39/146) contextra-engine metrics_names::tests::panicking_sink_is_swallowed_by_safe_helpers
        PASS [   0.034s] ( 40/146) contextra-engine packer::tests::empty_budget_dedup_edges_first_and_trimming
        PASS [   0.022s] ( 41/146) contextra-engine packer::tests::marker_in_text_yields_other_marker
        PASS [   0.028s] ( 42/146) contextra-engine packer::tests::recall_is_byte_stable_and_respects_budget
        PASS [   0.011s] ( 43/146) contextra-engine relations::path::tests::find_paths_stoppable_immediate_cancel_returns_empty_with_flag
        PASS [   0.011s] ( 44/146) contextra-engine relations::path::tests::find_paths_stoppable_respects_stride_and_returns_anytime_results
        PASS [   0.010s] ( 45/146) contextra-engine search::fusion::tests::fuse_weighted_combines_signals_and_breaks_ties_deterministically
        PASS [   0.277s] ( 46/146) contextra-engine::catalog acl_survives_clean_reopen
        PASS [   2.035s] ( 47/146) contextra-engine collection::search_slots_tests::punktpruefung_gleicht_vollem_scope
        PASS [   0.269s] ( 48/146) contextra-engine::catalog collection_is_found_after_reopen
        PASS [   0.230s] ( 49/146) contextra-engine::catalog other_fingerprint_is_model_mismatch
        PASS [   0.071s] ( 50/146) contextra-engine::catalog unknown_collection_is_not_found
        PASS [   0.265s] ( 51/146) contextra-engine::catalog second_tenant_collection_accepts_writes
        PASS [   0.033s] ( 52/146) contextra-engine::commit_crash one_fsync_per_document
        PASS [   0.240s] ( 53/146) contextra-engine::commit_crash insert_is_atomic_and_durable_at_every_crash_point
        PASS [   0.255s] ( 54/146) contextra-engine::commit_crash upsert_crash_keeps_old_or_new_never_mixed
        PASS [   0.308s] ( 55/146) contextra-engine::commit_semantics disjoint_documents_both_commit
        PASS [   0.580s] ( 56/146) contextra-engine::commit_semantics delete_races_cutover
        PASS [   0.299s] ( 57/146) contextra-engine::commit_semantics erase_document_survives_restart
        PASS [   0.286s] ( 58/146) contextra-engine::commit_semantics late_vector_is_not_noop
        PASS [   0.273s] ( 59/146) contextra-engine::commit_semantics one_commit_updates_every_view
        PASS [   0.236s] ( 60/146) contextra-engine::commit_semantics st36_lost_update_rejected
        PASS [   0.049s] ( 61/146) contextra-engine::commit_semantics t_out_wal_fsync_eio_is_outcome_unknown_and_poisons
        PASS [   4.408s] ( 62/146) contextra-engine apply::freeze_delta_tests::prop_freeze_at_and_delta_match_vis_table
        PASS [   0.523s] ( 63/146) contextra-engine::commit_semantics readers_never_see_a_torn_document
        PASS [   0.309s] ( 64/146) contextra-engine::document_lifecycle get_reads_latest_committed_state
        PASS [   0.336s] ( 65/146) contextra-engine::document_lifecycle delete_document_removes_every_chunk_across_restart
        PASS [   0.310s] ( 66/146) contextra-engine::document_lifecycle replace_document_drops_stale_chunks_and_is_all_or_nothing
        PASS [   0.343s] ( 67/146) contextra-engine::en_regressions foreign_principal_sees_nothing
        PASS [   0.345s] ( 68/146) contextra-engine::en_regressions search_with_huge_k_is_rejected_not_panicking
        PASS [   0.576s] ( 69/146) contextra-engine::en_regressions search_wrong_dim_is_rejected
        PASS [   0.938s] ( 70/146) contextra-engine::en_regressions p4_reopen_from_segments_and_wal_gap_matches_live_text_search
        PASS [   0.608s] ( 71/146) contextra-engine::en_regressions taint_excluded_before_topk_after_reopen
        PASS [   0.468s] ( 72/146) contextra-engine::erase erase_accepted_reports_retired
        PASS [   0.631s] ( 73/146) contextra-engine::erase doc_stays_writable_after_cutover
        PASS [   0.592s] ( 74/146) contextra-engine::erase erase_dead_slot_is_rejected_and_blocks_nothing
        PASS [   1.010s] ( 75/146) contextra-engine::erase erase_all_slots_leaves_deletable_doc
        PASS [   0.648s] ( 76/146) contextra-engine::erase erase_document_purged_removes_bytes
        PASS [   0.367s] ( 77/146) contextra-engine::erase erase_slots_survives_reopen
        PASS [   0.400s] ( 78/146) contextra-engine::erase erase_slots_then_delete_and_upsert_succeed
        PASS [   0.340s] ( 79/146) contextra-engine::erase gate_survives_cutover
        PASS [   7.049s] ( 80/146) contextra-engine collection::purge_tests::erase_liest_nur_eigene_datensaetze
        PASS [   0.358s] ( 81/146) contextra-engine::erase purge_retired_with_marks_covers_all_retired_versions
        PASS [   0.280s] ( 82/146) contextra-engine::erase recreated_doc_stays_writable
        PASS [   0.323s] ( 83/146) contextra-engine::erase upsert_between_marks_and_erase_is_covered
        PASS [   0.755s] ( 84/146) contextra-engine::erase purge_retired_removes_soft_deleted_and_overwritten_versions
        PASS [   0.297s] ( 85/146) contextra-engine::erase version_never_reused_after_delete
        PASS [   0.426s] ( 86/146) contextra-engine::erase_generations erase_nach_delete_vor_verdichtung
        PASS [   0.479s] ( 87/146) contextra-engine::erase_generations erase_nach_verdichtung_entfernt_alte_generation
        PASS [   0.873s] ( 88/146) contextra-engine::erase_generations erase_nach_neustart_zwischen_verdichtung_und_erase
        PASS [   0.552s] ( 89/146) contextra-engine::erase_generations erase_nach_zwei_verdichtungen
        PASS [   0.630s] ( 90/146) contextra-engine::erase_generations purge_retired_nach_verdichtung_entfernt_alte_generation
        PASS [   0.547s] ( 91/146) contextra-engine::erase_generations quelle_nach_erase_purged_und_wieder_loeschbar
        PASS [   0.736s] ( 92/146) contextra-engine::erase_residue erase_unter_64_toten_eintraegen_hinterlaesst_keine_csg2_reste_nach_flush
        PASS [   0.334s] ( 93/146) contextra-engine::erase_residue wp2_quarantine_blocker_returns_outcome_unknown_never_silent_ok
        PASS [   0.532s] ( 94/146) contextra-engine::erase_residue wp5_negative_probe_without_purge_detects_canary
        PASS [   1.207s] ( 95/146) contextra-engine::erase_residue wp1_erase_residue_scan_after_update_flush_checkpoint
        PASS [   0.366s] ( 96/146) contextra-engine::erase_residue wp5b_parallel_delete_and_search_never_returns_erased_after_gated
        PASS [   0.050s] ( 97/146) contextra-engine::erase_residue wp5c_crash_during_delete_resumes_to_zero_hits
        PASS [   0.319s] ( 98/146) contextra-engine::filter_metadata_eval filter_applies_before_topk
        PASS [   0.807s] ( 99/146) contextra-engine::erase_residue wp5a_canary_zero_hits_after_restart
        PASS [   0.383s] (100/146) contextra-engine::filter_metadata_eval filter_operators_and_bounds
        PASS [   0.392s] (101/146) contextra-engine::filter_metadata_eval filter_survives_reopen
        PASS [   0.083s] (102/146) contextra-engine::install_key_open open_auf_neuem_pfad_gelingt
        PASS [   0.010s] (103/146) contextra-engine::integration collection_differential_oracle::test_collection_search_differential_against_oracle
        PASS [   0.010s] (104/146) contextra-engine::integration collection_differential_oracle::test_tie_breaking_total_order_oracle
        PASS [   0.010s] (105/146) contextra-engine::integration collection_tenant_isolation_veto_f10::test_veto_f10_doc_id_namespace_isolation
        PASS [   0.010s] (106/146) contextra-engine::integration collection_tenant_isolation_veto_f10::test_veto_f10_namespace_never_from_search_params
        PASS [   0.364s] (107/146) contextra-engine::integration portierte_invarianten::fehlender_vektor_folgt_der_degradationspolitik
        PASS [   0.271s] (108/146) contextra-engine::integration portierte_invarianten::fehlerpfade_liefern_typisierte_fehler
        PASS [   0.736s] (109/146) contextra-engine::integration portierte_invarianten::gleiche_folge_liefert_bitgleiche_rangfolge
        PASS [   0.385s] (110/146) contextra-engine::integration portierte_invarianten::handles_teilen_den_stand_unter_nebenlaeufigen_schreibern
        PASS [   0.325s] (111/146) contextra-engine::integration portierte_invarianten::nachgereichter_vektor_belebt_nichts_wieder
        PASS [   2.041s] (112/146) contextra-engine::key_provider key_provider_und_change_passphrase_am_engine_pfad
        PASS [   0.386s] (113/146) contextra-engine::open_report gekuerztes_wal_ende_wird_herausgegeben
        PASS [   0.368s] (114/146) contextra-engine::open_report sauberer_start_meldet_keinen_verlust
        PASS [   0.010s] (115/146) contextra-engine::relation_erasure_conformance blind_relation_scanner_fails_positive_control
        PASS [   0.010s] (116/146) contextra-engine::relation_erasure_conformance c1_idempotence
        PASS [   0.010s] (117/146) contextra-engine::relation_erasure_conformance c2_resumption
        PASS [   0.011s] (118/146) contextra-engine::relation_erasure_conformance c3_scope_isolation
        PASS [   0.011s] (119/146) contextra-engine::relation_erasure_conformance c4_witness_honesty
        PASS [   0.010s] (120/146) contextra-engine::relation_erasure_conformance c5_fault_injection
        PASS [   0.011s] (121/146) contextra-engine::relation_erasure_conformance c6_cancel_safety
        PASS [   0.010s] (122/146) contextra-engine::relation_erasure_conformance c7_gate_respect
        PASS [   0.011s] (123/146) contextra-engine::relation_erasure_conformance k1_gate_idempotent
        PASS [   0.011s] (124/146) contextra-engine::relation_erasure_conformance k2_determinism
        PASS [   0.114s] (125/146) contextra-engine::relations acl_verbirgt_relationen
        PASS [   0.135s] (126/146) contextra-engine::relations delete_cascade_ist_transitiv_und_laesst_unbeteiligte
        PASS [   5.683s] (127/146) contextra-engine::filter_metadata_eval filtered_search_matches_flat_scan_postfilter
        PASS [   0.967s] (128/146) contextra-engine::relations erase_cascade_erfasst_bereits_zurueckgezogene_ableitungen
        PASS [   1.259s] (129/146) contextra-engine::relations erase_cascade_erfasst_zurueckgezogene_ableitungen_nach_neustart
        PASS [   0.126s] (130/146) contextra-engine::relations gueltigkeits_und_kenntniszeit_filtern_unabhaengig
        PASS [   0.095s] (131/146) contextra-engine::relations hyperkante_ist_von_jedem_mitglied_auffindbar
        PASS [   0.139s] (132/146) contextra-engine::relations pathrag_findet_mehrschrittpfad_mit_belegen_und_achtet_richtung
        PASS [   1.135s] (133/146) contextra-engine::relations erase_cascade_purged_entfernt_ableitungen_auch_nach_neustart
        PASS [   0.216s] (134/146) contextra-engine::relations relationen_ueberstehen_kompaktierung_mit_neuen_slots
        PASS [   0.113s] (135/146) contextra-engine::relations ungueltige_relation_wird_vor_dem_commit_abgelehnt
        PASS [   0.140s] (136/146) contextra-engine::relations upsert_ersetzt_und_delete_entfernt_relationen
        PASS [   0.405s] (137/146) contextra-engine::relations relationen_ueberstehen_neustart
        PASS [   0.654s] (138/146) contextra-engine::v3e_red bm25_scores_independent_of_hidden_docs
        PASS [   0.340s] (139/146) contextra-engine::v3e_red delete_document_removes_every_chunk_across_restart
        PASS [   0.273s] (140/146) contextra-engine::v3e_red erase_and_recall_and_reembed_e2e
        PASS [   0.385s] (141/146) contextra-engine::v3e_red get_and_explain_hidden_doc_is_not_found
        PASS [   0.426s] (142/146) contextra-engine::v3e_red st36_lost_update_rejected
        PASS [   0.368s] (143/146) contextra-engine::v3e_red vectors_survive_close_reopen
        PASS [  37.466s] (144/146) contextra-engine::erase upsert_waehrend_purge_retired_geht_nicht_verloren
        PASS [  27.993s] (145/146) contextra-engine::upsert_erase_100_rounds gate_a3_hundert_runden_nebenlaeufiges_upsert_und_erase
        PASS [  45.736s] (146/146) contextra-engine::erase upsert_waehrend_erase_geht_nicht_verloren
────────────
     Summary [  53.247s] 146 tests run: 145 passed, 1 failed, 1 skipped
        FAIL [   0.083s] ( 22/146) contextra-engine collection::search_slots_tests::cutover_zwischen_pin_und_sicht_leert_scope_nicht
error: test run failed
```

## `stress__engine__par_4` - FAIL

146 Tests (par#4), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build]

```

##### par#4: cargo nextest run --release -p contextra-engine --locked --no-fail-fast --retries 0 --color never --status-level pass --no-tests pass --features test-utils --lib --test relations --test integration --test document_lifecycle --test v3e_red --test catalog --test en_regressions --test commit_crash --test commit_semantics --test erase --test erase_residue --test install_key_open --test filter_metadata_eval --test open_report --test erase_generations --test key_provider --test loom_vis_table --test relation_erasure_conformance --test upsert_erase_100_rounds
    Finished `release` profile [optimized] target(s) in 0.25s
────────────
 Nextest run ID 93cae31b-e763-4cfe-be37-4cec933acabf with nextest profile: default
    Starting 146 tests across 19 binaries (1 test skipped)
        PASS [   0.014s] (  1/146) contextra-engine apply::decode_tests::manifest_key_parsing_separates_foreign_from_corrupt
        PASS [   0.014s] (  2/146) contextra-engine apply::decode_tests::corrupt_record_is_not_skipped
        PASS [   0.015s] (  3/146) contextra-engine apply::metadata::tests::metadata_index_evaluates_all_operators_and_remaps
        PASS [   0.018s] (  4/146) contextra-engine apply::freeze_delta_tests::cutover_frame_rekeys_view
        PASS [   0.019s] (  5/146) contextra-engine apply::freeze_delta_tests::freeze_delta_contains_only_changes_since
        PASS [   0.019s] (  6/146) contextra-engine apply::freeze_delta_tests::p4_restore_uses_segment_postings_on_fp_match_and_falls_back_on_mismatch
        PASS [   0.014s] (  7/146) contextra-engine apply::metadata::tests::zahlen_werden_exakt_verglichen_und_normalisiert
        PASS [   0.015s] (  8/146) contextra-engine apply::views::tests::stale_build_keeps_dirty
        PASS [   0.017s] (  9/146) contextra-engine apply::views::text_view_tests::bereinigung_wartet_auf_den_aeltesten_leser
        PASS [   0.017s] ( 10/146) contextra-engine apply::views::text_view_tests::erase_bereinigt_auch_unter_der_schwelle
        PASS [   0.016s] ( 11/146) contextra-engine apply::views::text_view_tests::erase_respektiert_aeltesten_leser
        PASS [   0.017s] ( 12/146) contextra-engine apply::views::text_view_tests::freeze_enthaelt_keine_retirten_slots
        PASS [   0.016s] ( 13/146) contextra-engine apply::views::text_view_tests::restore_segment_postings_gleicht_tail
        PASS [   0.018s] ( 14/146) contextra-engine apply::views::text_view_tests::stats_over_gleicht_corpus_stats_over_nach_insert_purge_und_remap
        PASS [   0.013s] ( 15/146) contextra-engine apply::vis_table::tests::overflow_pages_support_insert_retire_and_snapshots
        PASS [   0.013s] ( 16/146) contextra-engine collection::doc_locks::tests::purge_many_dedupliziert_streifen_ohne_selbst_deadlock
        PASS [   0.014s] ( 17/146) contextra-engine collection::doc_locks::tests::purge_many_gegenlaeufige_reihenfolge_ohne_deadlock
        PASS [   0.045s] ( 18/146) contextra-engine collection::doc_locks::tests::exklusiv_sperrt_geteilt_und_geteilte_teilen
        PASS [   0.133s] ( 19/146) contextra-engine apply::cutover_tests::compact_collection_rekeys_engine_view_live_and_after_replay
        PASS [   0.130s] ( 20/146) contextra-engine collection::search_slots_tests::fremder_mandant_wartet_nicht
        FAIL [   0.179s] ( 21/146) contextra-engine collection::search_slots_tests::cutover_zwischen_pin_und_sicht_leert_scope_nicht
  stdout ───

    running 1 test
    test collection::search_slots_tests::cutover_zwischen_pin_und_sicht_leert_scope_nicht ... FAILED

    failures:

    failures:
        collection::search_slots_tests::cutover_zwischen_pin_und_sicht_leert_scope_nicht

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 47 filtered out; finished in 0.17s

  stderr ───

    thread 'collection::search_slots_tests::cutover_zwischen_pin_und_sicht_leert_scope_nicht' panicked at crates/contextra-engine/src/collection/search_slots_tests.rs:231:5:
    assertion `left == right` failed
      left: GenerationId(0)
     right: GenerationId(1)
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.230s] ( 22/146) contextra-engine collection::purge_tests::older_generations_liest_jede_seite_einmal
        PASS [   0.319s] ( 23/146) contextra-engine apply::views::tests::hnsw_catches_up_without_blocking_commit
        PASS [   0.258s] ( 24/146) contextra-engine collection::search_slots_tests::platz_gehoert_dem_blocking_task
        PASS [   0.100s] ( 25/146) contextra-engine collection::tests::bulk_failure_keeps_error_class
        PASS [   0.430s] ( 26/146) contextra-engine apply::views::tests::hnsw_union_flat_matches_exact_scan
        PASS [   0.164s] ( 27/146) contextra-engine collection::search_slots_tests::wartende_suche_haelt_keinen_pin
        PASS [   0.011s] ( 28/146) contextra-engine commit::prepare::tests::duplicate_chunk_index_is_invalid_input
        PASS [   0.011s] ( 29/146) contextra-engine commit::prepare::tests::prepare_write_handles_fcw_noop_and_manifest_only
        PASS [   0.012s] ( 30/146) contextra-engine commit::prepare::tests::validate_write_rejects_invalid_inputs
        PASS [   0.011s] ( 31/146) contextra-engine commit::prepare::tests::write_with_foreign_collection_is_invalid_input
        PASS [   0.011s] ( 32/146) contextra-engine commit::prepare::tests::write_with_reserved_ctx_metadata_prefix_is_invalid_input
        PASS [   0.010s] ( 33/146) contextra-engine commit::tests::commit_outcome_unknown_keeps_class
        PASS [   0.011s] ( 34/146) contextra-engine erasure::kernel::tests::never_cancel_unthrottled_and_erasure_id_are_deterministic
        PASS [   0.011s] ( 35/146) contextra-engine metrics_names::tests::panicking_sink_is_swallowed_by_safe_helpers
        PASS [   0.160s] ( 36/146) contextra-engine collection::tests::compact_now_verdichtet_trotz_unterschrittener_schwelle
        PASS [   0.028s] ( 37/146) contextra-engine packer::tests::marker_in_text_yields_other_marker
        PASS [   0.033s] ( 38/146) contextra-engine packer::tests::empty_budget_dedup_edges_first_and_trimming
        PASS [   0.010s] ( 39/146) contextra-engine relations::path::tests::find_paths_stoppable_immediate_cancel_returns_empty_with_flag
        PASS [   0.011s] ( 40/146) contextra-engine relations::path::tests::find_paths_stoppable_respects_stride_and_returns_anytime_results
        PASS [   0.162s] ( 41/146) contextra-engine collection::tests::suche_stoesst_hnsw_aufbau_an
        PASS [   0.010s] ( 42/146) contextra-engine search::fusion::tests::fuse_weighted_combines_signals_and_breaks_ties_deterministically
        PASS [   0.035s] ( 43/146) contextra-engine packer::tests::recall_is_byte_stable_and_respects_budget
        PASS [   0.185s] ( 44/146) contextra-engine collection::tests::compaction_triggers_at_retired_ratio
        PASS [   0.602s] ( 45/146) contextra-engine collection::search_slots_tests::suche_blockiert_executor_nicht
        PASS [   0.290s] ( 46/146) contextra-engine::catalog other_fingerprint_is_model_mismatch
        PASS [   0.076s] ( 47/146) contextra-engine::catalog unknown_collection_is_not_found
        PASS [   0.049s] ( 48/146) contextra-engine::commit_crash one_fsync_per_document
        PASS [   0.382s] ( 49/146) contextra-engine::catalog second_tenant_collection_accepts_writes
        PASS [   0.396s] ( 50/146) contextra-engine::catalog collection_is_found_after_reopen
        PASS [   0.401s] ( 51/146) contextra-engine::catalog acl_survives_clean_reopen
        PASS [   0.399s] ( 52/146) contextra-engine::commit_crash insert_is_atomic_and_durable_at_every_crash_point
        PASS [   0.407s] ( 53/146) contextra-engine::commit_crash upsert_crash_keeps_old_or_new_never_mixed
        PASS [   0.419s] ( 54/146) contextra-engine::commit_semantics disjoint_documents_both_commit
        PASS [   0.431s] ( 55/146) contextra-engine::commit_semantics erase_document_survives_restart
        PASS [   0.405s] ( 56/146) contextra-engine::commit_semantics late_vector_is_not_noop
        PASS [   0.056s] ( 57/146) contextra-engine::commit_semantics t_out_wal_fsync_eio_is_outcome_unknown_and_poisons
        PASS [   0.431s] ( 58/146) contextra-engine::commit_semantics one_commit_updates_every_view
        PASS [   0.409s] ( 59/146) contextra-engine::commit_semantics st36_lost_update_rejected
        PASS [   0.857s] ( 60/146) contextra-engine::commit_semantics delete_races_cutover
        PASS [   0.684s] ( 61/146) contextra-engine::commit_semantics readers_never_see_a_torn_document
        PASS [   0.360s] ( 62/146) contextra-engine::document_lifecycle get_reads_latest_committed_state
        PASS [   0.417s] ( 63/146) contextra-engine::document_lifecycle delete_document_removes_every_chunk_across_restart
        PASS [   0.421s] ( 64/146) contextra-engine::document_lifecycle replace_document_drops_stale_chunks_and_is_all_or_nothing
        PASS [   0.417s] ( 65/146) contextra-engine::en_regressions foreign_principal_sees_nothing
        PASS [   0.403s] ( 66/146) contextra-engine::en_regressions search_wrong_dim_is_rejected
        PASS [   0.411s] ( 67/146) contextra-engine::en_regressions search_with_huge_k_is_rejected_not_panicking
        PASS [   0.405s] ( 68/146) contextra-engine::en_regressions taint_excluded_before_topk_after_reopen
        PASS [   0.489s] ( 69/146) contextra-engine::erase doc_stays_writable_after_cutover
        PASS [   0.463s] ( 70/146) contextra-engine::erase erase_accepted_reports_retired
        PASS [   0.953s] ( 71/146) contextra-engine::en_regressions p4_reopen_from_segments_and_wal_gap_matches_live_text_search
        PASS [   0.567s] ( 72/146) contextra-engine::erase erase_dead_slot_is_rejected_and_blocks_nothing
        PASS [   0.652s] ( 73/146) contextra-engine::erase erase_document_purged_removes_bytes
        PASS [   0.932s] ( 74/146) contextra-engine::erase erase_all_slots_leaves_deletable_doc
        PASS [   0.488s] ( 75/146) contextra-engine::erase erase_slots_survives_reopen
        PASS [   0.508s] ( 76/146) contextra-engine::erase erase_slots_then_delete_and_upsert_succeed
        PASS [   3.358s] ( 77/146) contextra-engine collection::search_slots_tests::punktpruefung_gleicht_vollem_scope
        PASS [   0.467s] ( 78/146) contextra-engine::erase gate_survives_cutover
        PASS [   0.358s] ( 79/146) contextra-engine::erase recreated_doc_stays_writable
        PASS [   0.401s] ( 80/146) contextra-engine::erase upsert_between_marks_and_erase_is_covered
        PASS [   0.456s] ( 81/146) contextra-engine::erase purge_retired_with_marks_covers_all_retired_versions
        PASS [   4.269s] ( 82/146) contextra-engine apply::freeze_delta_tests::prop_freeze_at_and_delta_match_vis_table
        PASS [   0.412s] ( 83/146) contextra-engine::erase version_never_reused_after_delete
        PASS [   1.018s] ( 84/146) contextra-engine::erase purge_retired_removes_soft_deleted_and_overwritten_versions
        PASS [   0.685s] ( 85/146) contextra-engine::erase_generations erase_nach_delete_vor_verdichtung
        PASS [   0.903s] ( 86/146) contextra-engine::erase_generations erase_nach_verdichtung_entfernt_alte_generation
        PASS [   1.192s] ( 87/146) contextra-engine::erase_generations erase_nach_zwei_verdichtungen
        PASS [   1.606s] ( 88/146) contextra-engine::erase_generations erase_nach_neustart_zwischen_verdichtung_und_erase
        PASS [   1.236s] ( 89/146) contextra-engine::erase_generations purge_retired_nach_verdichtung_entfernt_alte_generation
        PASS [   1.023s] ( 90/146) contextra-engine::erase_generations quelle_nach_erase_purged_und_wieder_loeschbar
        PASS [   0.544s] ( 91/146) contextra-engine::erase_residue wp2_quarantine_blocker_returns_outcome_unknown_never_silent_ok
        PASS [   1.340s] ( 92/146) contextra-engine::erase_residue erase_unter_64_toten_eintraegen_hinterlaesst_keine_csg2_reste_nach_flush
        PASS [   0.873s] ( 93/146) contextra-engine::erase_residue wp5_negative_probe_without_purge_detects_canary
        PASS [   0.078s] ( 94/146) contextra-engine::erase_residue wp5c_crash_during_delete_resumes_to_zero_hits
        PASS [   0.538s] ( 95/146) contextra-engine::erase_residue wp5b_parallel_delete_and_search_never_returns_erased_after_gated
        PASS [   1.293s] ( 96/146) contextra-engine::erase_residue wp5a_canary_zero_hits_after_restart
        PASS [   0.480s] ( 97/146) contextra-engine::filter_metadata_eval filter_applies_before_topk
        PASS [   0.497s] ( 98/146) contextra-engine::filter_metadata_eval filter_operators_and_bounds
        PASS [   0.010s] ( 99/146) contextra-engine::integration collection_differential_oracle::test_collection_search_differential_against_oracle
        PASS [   0.010s] (100/146) contextra-engine::integration collection_differential_oracle::test_tie_breaking_total_order_oracle
        PASS [   0.010s] (101/146) contextra-engine::integration collection_tenant_isolation_veto_f10::test_veto_f10_doc_id_namespace_isolation
        PASS [   0.010s] (102/146) contextra-engine::integration collection_tenant_isolation_veto_f10::test_veto_f10_namespace_never_from_search_params
        PASS [   0.114s] (103/146) contextra-engine::install_key_open open_auf_neuem_pfad_gelingt
        PASS [   0.512s] (104/146) contextra-engine::filter_metadata_eval filter_survives_reopen
        PASS [   1.993s] (105/146) contextra-engine::erase_residue wp1_erase_residue_scan_after_update_flush_checkpoint
        PASS [   0.371s] (106/146) contextra-engine::integration portierte_invarianten::fehlerpfade_liefern_typisierte_fehler
        PASS [   0.468s] (107/146) contextra-engine::integration portierte_invarianten::fehlender_vektor_folgt_der_degradationspolitik
        PASS [   0.474s] (108/146) contextra-engine::integration portierte_invarianten::handles_teilen_den_stand_unter_nebenlaeufigen_schreibern
        PASS [   0.467s] (109/146) contextra-engine::integration portierte_invarianten::nachgereichter_vektor_belebt_nichts_wieder
        PASS [   0.978s] (110/146) contextra-engine::integration portierte_invarianten::gleiche_folge_liefert_bitgleiche_rangfolge
        PASS [   0.010s] (111/146) contextra-engine::relation_erasure_conformance blind_relation_scanner_fails_positive_control
        PASS [   0.010s] (112/146) contextra-engine::relation_erasure_conformance c1_idempotence
        PASS [   0.011s] (113/146) contextra-engine::relation_erasure_conformance c2_resumption
        PASS [   0.011s] (114/146) contextra-engine::relation_erasure_conformance c3_scope_isolation
        PASS [   0.011s] (115/146) contextra-engine::relation_erasure_conformance c4_witness_honesty
        PASS [   0.010s] (116/146) contextra-engine::relation_erasure_conformance c5_fault_injection
        PASS [   0.012s] (117/146) contextra-engine::relation_erasure_conformance c6_cancel_safety
        PASS [   0.011s] (118/146) contextra-engine::relation_erasure_conformance c7_gate_respect
        PASS [   0.011s] (119/146) contextra-engine::relation_erasure_conformance k1_gate_idempotent
        PASS [   0.010s] (120/146) contextra-engine::relation_erasure_conformance k2_determinism
        PASS [   0.127s] (121/146) contextra-engine::relations acl_verbirgt_relationen
        PASS [   0.431s] (122/146) contextra-engine::open_report sauberer_start_meldet_keinen_verlust
        PASS [   0.454s] (123/146) contextra-engine::open_report gekuerztes_wal_ende_wird_herausgegeben
        PASS [   0.365s] (124/146) contextra-engine::relations delete_cascade_ist_transitiv_und_laesst_unbeteiligte
        PASS [   9.467s] (125/146) contextra-engine collection::purge_tests::erase_liest_nur_eigene_datensaetze
        PASS [   0.135s] (126/146) contextra-engine::relations gueltigkeits_und_kenntniszeit_filtern_unabhaengig
        PASS [   2.161s] (127/146) contextra-engine::key_provider key_provider_und_change_passphrase_am_engine_pfad
        PASS [   1.357s] (128/146) contextra-engine::relations erase_cascade_erfasst_bereits_zurueckgezogene_ableitungen
        PASS [   0.113s] (129/146) contextra-engine::relations hyperkante_ist_von_jedem_mitglied_auffindbar
        PASS [   0.135s] (130/146) contextra-engine::relations pathrag_findet_mehrschrittpfad_mit_belegen_und_achtet_richtung
        PASS [   0.193s] (131/146) contextra-engine::relations relationen_ueberstehen_kompaktierung_mit_neuen_slots
        PASS [   0.108s] (132/146) contextra-engine::relations ungueltige_relation_wird_vor_dem_commit_abgelehnt
        PASS [   1.593s] (133/146) contextra-engine::relations erase_cascade_erfasst_zurueckgezogene_ableitungen_nach_neustart
        PASS [   1.292s] (134/146) contextra-engine::relations erase_cascade_purged_entfernt_ableitungen_auch_nach_neustart
        PASS [   0.154s] (135/146) contextra-engine::relations upsert_ersetzt_und_delete_entfernt_relationen
        PASS [   0.455s] (136/146) contextra-engine::relations relationen_ueberstehen_neustart
        PASS [   0.400s] (137/146) contextra-engine::v3e_red delete_document_removes_every_chunk_across_restart
        PASS [   0.388s] (138/146) contextra-engine::v3e_red erase_and_recall_and_reembed_e2e
        PASS [   0.545s] (139/146) contextra-engine::v3e_red get_and_explain_hidden_doc_is_not_found
        PASS [   0.936s] (140/146) contextra-engine::v3e_red bm25_scores_independent_of_hidden_docs
        PASS [   0.517s] (141/146) contextra-engine::v3e_red st36_lost_update_rejected
        PASS [   0.501s] (142/146) contextra-engine::v3e_red vectors_survive_close_reopen
        PASS [   6.842s] (143/146) contextra-engine::filter_metadata_eval filtered_search_matches_flat_scan_postfilter
        PASS [  28.882s] (144/146) contextra-engine::upsert_erase_100_rounds gate_a3_hundert_runden_nebenlaeufiges_upsert_und_erase
        PASS [  38.260s] (145/146) contextra-engine::erase upsert_waehrend_purge_retired_geht_nicht_verloren
        PASS [  45.644s] (146/146) contextra-engine::erase upsert_waehrend_erase_geht_nicht_verloren
────────────
     Summary [  49.228s] 146 tests run: 145 passed, 1 failed, 1 skipped
        FAIL [   0.179s] ( 21/146) contextra-engine collection::search_slots_tests::cutover_zwischen_pin_und_sicht_leert_scope_nicht
error: test run failed
```

## `stress__engine__t1_5` - FAIL

146 Tests (t1#5), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build]

```

##### t1#5: cargo nextest run --release -p contextra-engine --locked --no-fail-fast --retries 0 --color never --status-level pass --no-tests pass --features test-utils --lib --test relations --test integration --test document_lifecycle --test v3e_red --test catalog --test en_regressions --test commit_crash --test commit_semantics --test erase --test erase_residue --test install_key_open --test filter_metadata_eval --test open_report --test erase_generations --test key_provider --test loom_vis_table --test relation_erasure_conformance --test upsert_erase_100_rounds --test-threads 1
    Finished `release` profile [optimized] target(s) in 0.25s
────────────
 Nextest run ID 960d04eb-e26d-4858-b85c-07467fcfdbdc with nextest profile: default
    Starting 146 tests across 19 binaries (1 test skipped)
        PASS [   0.073s] (  1/146) contextra-engine apply::cutover_tests::compact_collection_rekeys_engine_view_live_and_after_replay
        PASS [   0.010s] (  2/146) contextra-engine apply::decode_tests::corrupt_record_is_not_skipped
        PASS [   0.010s] (  3/146) contextra-engine apply::decode_tests::manifest_key_parsing_separates_foreign_from_corrupt
        PASS [   0.012s] (  4/146) contextra-engine apply::freeze_delta_tests::cutover_frame_rekeys_view
        PASS [   0.013s] (  5/146) contextra-engine apply::freeze_delta_tests::freeze_delta_contains_only_changes_since
        PASS [   0.014s] (  6/146) contextra-engine apply::freeze_delta_tests::p4_restore_uses_segment_postings_on_fp_match_and_falls_back_on_mismatch
        PASS [   4.201s] (  7/146) contextra-engine apply::freeze_delta_tests::prop_freeze_at_and_delta_match_vis_table
        PASS [   0.010s] (  8/146) contextra-engine apply::metadata::tests::metadata_index_evaluates_all_operators_and_remaps
        PASS [   0.011s] (  9/146) contextra-engine apply::metadata::tests::zahlen_werden_exakt_verglichen_und_normalisiert
        PASS [   0.213s] ( 10/146) contextra-engine apply::views::tests::hnsw_catches_up_without_blocking_commit
        PASS [   0.428s] ( 11/146) contextra-engine apply::views::tests::hnsw_union_flat_matches_exact_scan
        PASS [   0.011s] ( 12/146) contextra-engine apply::views::tests::stale_build_keeps_dirty
        PASS [   0.012s] ( 13/146) contextra-engine apply::views::text_view_tests::bereinigung_wartet_auf_den_aeltesten_leser
        PASS [   0.012s] ( 14/146) contextra-engine apply::views::text_view_tests::erase_bereinigt_auch_unter_der_schwelle
        PASS [   0.012s] ( 15/146) contextra-engine apply::views::text_view_tests::erase_respektiert_aeltesten_leser
        PASS [   0.013s] ( 16/146) contextra-engine apply::views::text_view_tests::freeze_enthaelt_keine_retirten_slots
        PASS [   0.012s] ( 17/146) contextra-engine apply::views::text_view_tests::restore_segment_postings_gleicht_tail
        PASS [   0.013s] ( 18/146) contextra-engine apply::views::text_view_tests::stats_over_gleicht_corpus_stats_over_nach_insert_purge_und_remap
        PASS [   0.010s] ( 19/146) contextra-engine apply::vis_table::tests::overflow_pages_support_insert_retire_and_snapshots
        PASS [   0.042s] ( 20/146) contextra-engine collection::doc_locks::tests::exklusiv_sperrt_geteilt_und_geteilte_teilen
        PASS [   0.010s] ( 21/146) contextra-engine collection::doc_locks::tests::purge_many_dedupliziert_streifen_ohne_selbst_deadlock
        PASS [   0.012s] ( 22/146) contextra-engine collection::doc_locks::tests::purge_many_gegenlaeufige_reihenfolge_ohne_deadlock
        PASS [   3.057s] ( 23/146) contextra-engine collection::purge_tests::erase_liest_nur_eigene_datensaetze
        PASS [   0.079s] ( 24/146) contextra-engine collection::purge_tests::older_generations_liest_jede_seite_einmal
        FAIL [   0.054s] ( 25/146) contextra-engine collection::search_slots_tests::cutover_zwischen_pin_und_sicht_leert_scope_nicht
  stdout ───

    running 1 test
    test collection::search_slots_tests::cutover_zwischen_pin_und_sicht_leert_scope_nicht ... FAILED

    failures:

    failures:
        collection::search_slots_tests::cutover_zwischen_pin_und_sicht_leert_scope_nicht

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 47 filtered out; finished in 0.04s

  stderr ───

    thread 'collection::search_slots_tests::cutover_zwischen_pin_und_sicht_leert_scope_nicht' panicked at crates/contextra-engine/src/collection/search_slots_tests.rs:231:5:
    assertion `left == right` failed
      left: GenerationId(0)
     right: GenerationId(1)
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.045s] ( 26/146) contextra-engine collection::search_slots_tests::fremder_mandant_wartet_nicht
        PASS [   0.169s] ( 27/146) contextra-engine collection::search_slots_tests::platz_gehoert_dem_blocking_task
        PASS [   1.226s] ( 28/146) contextra-engine collection::search_slots_tests::punktpruefung_gleicht_vollem_scope
        PASS [   0.554s] ( 29/146) contextra-engine collection::search_slots_tests::suche_blockiert_executor_nicht
        PASS [   0.132s] ( 30/146) contextra-engine collection::search_slots_tests::wartende_suche_haelt_keinen_pin
        PASS [   0.050s] ( 31/146) contextra-engine collection::tests::bulk_failure_keeps_error_class
        PASS [   0.077s] ( 32/146) contextra-engine collection::tests::compact_now_verdichtet_trotz_unterschrittener_schwelle
        PASS [   0.092s] ( 33/146) contextra-engine collection::tests::compaction_triggers_at_retired_ratio
        PASS [   0.112s] ( 34/146) contextra-engine collection::tests::suche_stoesst_hnsw_aufbau_an
        PASS [   0.010s] ( 35/146) contextra-engine commit::prepare::tests::duplicate_chunk_index_is_invalid_input
        PASS [   0.011s] ( 36/146) contextra-engine commit::prepare::tests::prepare_write_handles_fcw_noop_and_manifest_only
        PASS [   0.010s] ( 37/146) contextra-engine commit::prepare::tests::validate_write_rejects_invalid_inputs
        PASS [   0.010s] ( 38/146) contextra-engine commit::prepare::tests::write_with_foreign_collection_is_invalid_input
        PASS [   0.010s] ( 39/146) contextra-engine commit::prepare::tests::write_with_reserved_ctx_metadata_prefix_is_invalid_input
        PASS [   0.010s] ( 40/146) contextra-engine commit::tests::commit_outcome_unknown_keeps_class
        PASS [   0.010s] ( 41/146) contextra-engine erasure::kernel::tests::never_cancel_unthrottled_and_erasure_id_are_deterministic
        PASS [   0.011s] ( 42/146) contextra-engine metrics_names::tests::panicking_sink_is_swallowed_by_safe_helpers
        PASS [   0.022s] ( 43/146) contextra-engine packer::tests::empty_budget_dedup_edges_first_and_trimming
        PASS [   0.020s] ( 44/146) contextra-engine packer::tests::marker_in_text_yields_other_marker
        PASS [   0.022s] ( 45/146) contextra-engine packer::tests::recall_is_byte_stable_and_respects_budget
        PASS [   0.010s] ( 46/146) contextra-engine relations::path::tests::find_paths_stoppable_immediate_cancel_returns_empty_with_flag
        PASS [   0.011s] ( 47/146) contextra-engine relations::path::tests::find_paths_stoppable_respects_stride_and_returns_anytime_results
        PASS [   0.010s] ( 48/146) contextra-engine search::fusion::tests::fuse_weighted_combines_signals_and_breaks_ties_deterministically
        PASS [   0.159s] ( 49/146) contextra-engine::catalog acl_survives_clean_reopen
        PASS [   0.155s] ( 50/146) contextra-engine::catalog collection_is_found_after_reopen
        PASS [   0.113s] ( 51/146) contextra-engine::catalog other_fingerprint_is_model_mismatch
        PASS [   0.149s] ( 52/146) contextra-engine::catalog second_tenant_collection_accepts_writes
        PASS [   0.036s] ( 53/146) contextra-engine::catalog unknown_collection_is_not_found
        PASS [   0.208s] ( 54/146) contextra-engine::commit_crash insert_is_atomic_and_durable_at_every_crash_point
        PASS [   0.031s] ( 55/146) contextra-engine::commit_crash one_fsync_per_document
        PASS [   0.197s] ( 56/146) contextra-engine::commit_crash upsert_crash_keeps_old_or_new_never_mixed
        PASS [   0.319s] ( 57/146) contextra-engine::commit_semantics delete_races_cutover
        PASS [   0.143s] ( 58/146) contextra-engine::commit_semantics disjoint_documents_both_commit
        PASS [   0.150s] ( 59/146) contextra-engine::commit_semantics erase_document_survives_restart
        PASS [   0.158s] ( 60/146) contextra-engine::commit_semantics late_vector_is_not_noop
        PASS [   0.161s] ( 61/146) contextra-engine::commit_semantics one_commit_updates_every_view
        PASS [   0.248s] ( 62/146) contextra-engine::commit_semantics readers_never_see_a_torn_document
        PASS [   0.159s] ( 63/146) contextra-engine::commit_semantics st36_lost_update_rejected
        PASS [   0.035s] ( 64/146) contextra-engine::commit_semantics t_out_wal_fsync_eio_is_outcome_unknown_and_poisons
        PASS [   0.144s] ( 65/146) contextra-engine::document_lifecycle delete_document_removes_every_chunk_across_restart
        PASS [   0.143s] ( 66/146) contextra-engine::document_lifecycle get_reads_latest_committed_state
        PASS [   0.164s] ( 67/146) contextra-engine::document_lifecycle replace_document_drops_stale_chunks_and_is_all_or_nothing
        PASS [   0.154s] ( 68/146) contextra-engine::en_regressions foreign_principal_sees_nothing
        PASS [   0.340s] ( 69/146) contextra-engine::en_regressions p4_reopen_from_segments_and_wal_gap_matches_live_text_search
        PASS [   0.156s] ( 70/146) contextra-engine::en_regressions search_with_huge_k_is_rejected_not_panicking
        PASS [   0.205s] ( 71/146) contextra-engine::en_regressions search_wrong_dim_is_rejected
        PASS [   0.216s] ( 72/146) contextra-engine::en_regressions taint_excluded_before_topk_after_reopen
        PASS [   0.192s] ( 73/146) contextra-engine::erase doc_stays_writable_after_cutover
        PASS [   0.136s] ( 74/146) contextra-engine::erase erase_accepted_reports_retired
        PASS [   0.286s] ( 75/146) contextra-engine::erase erase_all_slots_leaves_deletable_doc
        PASS [   0.139s] ( 76/146) contextra-engine::erase erase_dead_slot_is_rejected_and_blocks_nothing
        PASS [   0.239s] ( 77/146) contextra-engine::erase erase_document_purged_removes_bytes
        PASS [   0.146s] ( 78/146) contextra-engine::erase erase_slots_survives_reopen
        PASS [   0.161s] ( 79/146) contextra-engine::erase erase_slots_then_delete_and_upsert_succeed
        PASS [   0.168s] ( 80/146) contextra-engine::erase gate_survives_cutover
        PASS [   0.350s] ( 81/146) contextra-engine::erase purge_retired_removes_soft_deleted_and_overwritten_versions
        PASS [   0.188s] ( 82/146) contextra-engine::erase purge_retired_with_marks_covers_all_retired_versions
        PASS [   0.128s] ( 83/146) contextra-engine::erase recreated_doc_stays_writable
        PASS [   0.161s] ( 84/146) contextra-engine::erase upsert_between_marks_and_erase_is_covered
        PASS [  28.558s] ( 85/146) contextra-engine::erase upsert_waehrend_erase_geht_nicht_verloren
        PASS [  17.040s] ( 86/146) contextra-engine::erase upsert_waehrend_purge_retired_geht_nicht_verloren
        PASS [   0.160s] ( 87/146) contextra-engine::erase version_never_reused_after_delete
        PASS [   0.211s] ( 88/146) contextra-engine::erase_generations erase_nach_delete_vor_verdichtung
        PASS [   0.406s] ( 89/146) contextra-engine::erase_generations erase_nach_neustart_zwischen_verdichtung_und_erase
        PASS [   0.212s] ( 90/146) contextra-engine::erase_generations erase_nach_verdichtung_entfernt_alte_generation
        PASS [   0.270s] ( 91/146) contextra-engine::erase_generations erase_nach_zwei_verdichtungen
        PASS [   0.300s] ( 92/146) contextra-engine::erase_generations purge_retired_nach_verdichtung_entfernt_alte_generation
        PASS [   0.243s] ( 93/146) contextra-engine::erase_generations quelle_nach_erase_purged_und_wieder_loeschbar
        PASS [   0.358s] ( 94/146) contextra-engine::erase_residue erase_unter_64_toten_eintraegen_hinterlaesst_keine_csg2_reste_nach_flush
        PASS [   0.657s] ( 95/146) contextra-engine::erase_residue wp1_erase_residue_scan_after_update_flush_checkpoint
        PASS [   0.160s] ( 96/146) contextra-engine::erase_residue wp2_quarantine_blocker_returns_outcome_unknown_never_silent_ok
        PASS [   0.287s] ( 97/146) contextra-engine::erase_residue wp5_negative_probe_without_purge_detects_canary
        PASS [   0.505s] ( 98/146) contextra-engine::erase_residue wp5a_canary_zero_hits_after_restart
        PASS [   0.171s] ( 99/146) contextra-engine::erase_residue wp5b_parallel_delete_and_search_never_returns_erased_after_gated
        PASS [   0.045s] (100/146) contextra-engine::erase_residue wp5c_crash_during_delete_resumes_to_zero_hits
        PASS [   0.140s] (101/146) contextra-engine::filter_metadata_eval filter_applies_before_topk
        PASS [   0.163s] (102/146) contextra-engine::filter_metadata_eval filter_operators_and_bounds
        PASS [   0.165s] (103/146) contextra-engine::filter_metadata_eval filter_survives_reopen
        PASS [   2.620s] (104/146) contextra-engine::filter_metadata_eval filtered_search_matches_flat_scan_postfilter
        PASS [   0.038s] (105/146) contextra-engine::install_key_open open_auf_neuem_pfad_gelingt
        PASS [   0.010s] (106/146) contextra-engine::integration collection_differential_oracle::test_collection_search_differential_against_oracle
        PASS [   0.010s] (107/146) contextra-engine::integration collection_differential_oracle::test_tie_breaking_total_order_oracle
        PASS [   0.010s] (108/146) contextra-engine::integration collection_tenant_isolation_veto_f10::test_veto_f10_doc_id_namespace_isolation
        PASS [   0.010s] (109/146) contextra-engine::integration collection_tenant_isolation_veto_f10::test_veto_f10_namespace_never_from_search_params
        PASS [   0.152s] (110/146) contextra-engine::integration portierte_invarianten::fehlender_vektor_folgt_der_degradationspolitik
        PASS [   0.120s] (111/146) contextra-engine::integration portierte_invarianten::fehlerpfade_liefern_typisierte_fehler
        PASS [   0.406s] (112/146) contextra-engine::integration portierte_invarianten::gleiche_folge_liefert_bitgleiche_rangfolge
        PASS [   0.192s] (113/146) contextra-engine::integration portierte_invarianten::handles_teilen_den_stand_unter_nebenlaeufigen_schreibern
        PASS [   0.222s] (114/146) contextra-engine::integration portierte_invarianten::nachgereichter_vektor_belebt_nichts_wieder
        PASS [   1.935s] (115/146) contextra-engine::key_provider key_provider_und_change_passphrase_am_engine_pfad
        PASS [   0.160s] (116/146) contextra-engine::open_report gekuerztes_wal_ende_wird_herausgegeben
        PASS [   0.143s] (117/146) contextra-engine::open_report sauberer_start_meldet_keinen_verlust
        PASS [   0.010s] (118/146) contextra-engine::relation_erasure_conformance blind_relation_scanner_fails_positive_control
        PASS [   0.010s] (119/146) contextra-engine::relation_erasure_conformance c1_idempotence
        PASS [   0.010s] (120/146) contextra-engine::relation_erasure_conformance c2_resumption
        PASS [   0.010s] (121/146) contextra-engine::relation_erasure_conformance c3_scope_isolation
        PASS [   0.010s] (122/146) contextra-engine::relation_erasure_conformance c4_witness_honesty
        PASS [   0.010s] (123/146) contextra-engine::relation_erasure_conformance c5_fault_injection
        PASS [   0.010s] (124/146) contextra-engine::relation_erasure_conformance c6_cancel_safety
        PASS [   0.010s] (125/146) contextra-engine::relation_erasure_conformance c7_gate_respect
        PASS [   0.010s] (126/146) contextra-engine::relation_erasure_conformance k1_gate_idempotent
        PASS [   0.010s] (127/146) contextra-engine::relation_erasure_conformance k2_determinism
        PASS [   0.054s] (128/146) contextra-engine::relations acl_verbirgt_relationen
        PASS [   0.064s] (129/146) contextra-engine::relations delete_cascade_ist_transitiv_und_laesst_unbeteiligte
        PASS [   0.364s] (130/146) contextra-engine::relations erase_cascade_erfasst_bereits_zurueckgezogene_ableitungen
        PASS [   0.413s] (131/146) contextra-engine::relations erase_cascade_erfasst_zurueckgezogene_ableitungen_nach_neustart
        PASS [   0.391s] (132/146) contextra-engine::relations erase_cascade_purged_entfernt_ableitungen_auch_nach_neustart
        PASS [   0.056s] (133/146) contextra-engine::relations gueltigkeits_und_kenntniszeit_filtern_unabhaengig
        PASS [   0.048s] (134/146) contextra-engine::relations hyperkante_ist_von_jedem_mitglied_auffindbar
        PASS [   0.058s] (135/146) contextra-engine::relations pathrag_findet_mehrschrittpfad_mit_belegen_und_achtet_richtung
        PASS [   0.072s] (136/146) contextra-engine::relations relationen_ueberstehen_kompaktierung_mit_neuen_slots
        PASS [   0.160s] (137/146) contextra-engine::relations relationen_ueberstehen_neustart
        PASS [   0.047s] (138/146) contextra-engine::relations ungueltige_relation_wird_vor_dem_commit_abgelehnt
        PASS [   0.057s] (139/146) contextra-engine::relations upsert_ersetzt_und_delete_entfernt_relationen
        PASS [  15.326s] (140/146) contextra-engine::upsert_erase_100_rounds gate_a3_hundert_runden_nebenlaeufiges_upsert_und_erase
        PASS [   0.286s] (141/146) contextra-engine::v3e_red bm25_scores_independent_of_hidden_docs
        PASS [   0.139s] (142/146) contextra-engine::v3e_red delete_document_removes_every_chunk_across_restart
        PASS [   0.139s] (143/146) contextra-engine::v3e_red erase_and_recall_and_reembed_e2e
        PASS [   0.148s] (144/146) contextra-engine::v3e_red get_and_explain_hidden_doc_is_not_found
        PASS [   0.163s] (145/146) contextra-engine::v3e_red st36_lost_update_rejected
        PASS [   0.157s] (146/146) contextra-engine::v3e_red vectors_survive_close_reopen
────────────
     Summary [  91.561s] 146 tests run: 145 passed, 1 failed, 1 skipped
        FAIL [   0.054s] ( 25/146) contextra-engine collection::search_slots_tests::cutover_zwischen_pin_und_sicht_leert_scope_nicht
error: test run failed
```

## `stress__engine__t2n_6` - FAIL

146 Tests (t2n#6), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build]

```

##### t2n#6: cargo nextest run --release -p contextra-engine --locked --no-fail-fast --retries 0 --color never --status-level pass --no-tests pass --features test-utils --lib --test relations --test integration --test document_lifecycle --test v3e_red --test catalog --test en_regressions --test commit_crash --test commit_semantics --test erase --test erase_residue --test install_key_open --test filter_metadata_eval --test open_report --test erase_generations --test key_provider --test loom_vis_table --test relation_erasure_conformance --test upsert_erase_100_rounds --test-threads 4
    Finished `release` profile [optimized] target(s) in 0.25s
────────────
 Nextest run ID cf8f7cba-0b65-4ba4-a770-8ab1a78ae57e with nextest profile: default
    Starting 146 tests across 19 binaries (1 test skipped)
        PASS [   0.011s] (  1/146) contextra-engine apply::decode_tests::corrupt_record_is_not_skipped
        PASS [   0.011s] (  2/146) contextra-engine apply::decode_tests::manifest_key_parsing_separates_foreign_from_corrupt
        PASS [   0.013s] (  3/146) contextra-engine apply::freeze_delta_tests::cutover_frame_rekeys_view
        PASS [   0.013s] (  4/146) contextra-engine apply::freeze_delta_tests::freeze_delta_contains_only_changes_since
        PASS [   0.014s] (  5/146) contextra-engine apply::freeze_delta_tests::p4_restore_uses_segment_postings_on_fp_match_and_falls_back_on_mismatch
        PASS [   0.010s] (  6/146) contextra-engine apply::metadata::tests::zahlen_werden_exakt_verglichen_und_normalisiert
        PASS [   0.010s] (  7/146) contextra-engine apply::metadata::tests::metadata_index_evaluates_all_operators_and_remaps
        PASS [   0.068s] (  8/146) contextra-engine apply::cutover_tests::compact_collection_rekeys_engine_view_live_and_after_replay
        PASS [   0.011s] (  9/146) contextra-engine apply::views::tests::stale_build_keeps_dirty
        PASS [   0.017s] ( 10/146) contextra-engine apply::views::text_view_tests::bereinigung_wartet_auf_den_aeltesten_leser
        PASS [   0.016s] ( 11/146) contextra-engine apply::views::text_view_tests::erase_bereinigt_auch_unter_der_schwelle
        PASS [   0.012s] ( 12/146) contextra-engine apply::views::text_view_tests::erase_respektiert_aeltesten_leser
        PASS [   0.015s] ( 13/146) contextra-engine apply::views::text_view_tests::freeze_enthaelt_keine_retirten_slots
        PASS [   0.013s] ( 14/146) contextra-engine apply::views::text_view_tests::restore_segment_postings_gleicht_tail
        PASS [   0.014s] ( 15/146) contextra-engine apply::views::text_view_tests::stats_over_gleicht_corpus_stats_over_nach_insert_purge_und_remap
        PASS [   0.010s] ( 16/146) contextra-engine apply::vis_table::tests::overflow_pages_support_insert_retire_and_snapshots
        PASS [   0.042s] ( 17/146) contextra-engine collection::doc_locks::tests::exklusiv_sperrt_geteilt_und_geteilte_teilen
        PASS [   0.011s] ( 18/146) contextra-engine collection::doc_locks::tests::purge_many_dedupliziert_streifen_ohne_selbst_deadlock
        PASS [   0.012s] ( 19/146) contextra-engine collection::doc_locks::tests::purge_many_gegenlaeufige_reihenfolge_ohne_deadlock
        PASS [   0.314s] ( 20/146) contextra-engine apply::views::tests::hnsw_catches_up_without_blocking_commit
        PASS [   0.428s] ( 21/146) contextra-engine apply::views::tests::hnsw_union_flat_matches_exact_scan
        PASS [   0.115s] ( 22/146) contextra-engine collection::purge_tests::older_generations_liest_jede_seite_einmal
        PASS [   0.064s] ( 23/146) contextra-engine collection::search_slots_tests::fremder_mandant_wartet_nicht
        FAIL [   0.075s] ( 24/146) contextra-engine collection::search_slots_tests::cutover_zwischen_pin_und_sicht_leert_scope_nicht
  stdout ───

    running 1 test
    test collection::search_slots_tests::cutover_zwischen_pin_und_sicht_leert_scope_nicht ... FAILED

    failures:

    failures:
        collection::search_slots_tests::cutover_zwischen_pin_und_sicht_leert_scope_nicht

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 47 filtered out; finished in 0.06s

  stderr ───

    thread 'collection::search_slots_tests::cutover_zwischen_pin_und_sicht_leert_scope_nicht' panicked at crates/contextra-engine/src/collection/search_slots_tests.rs:231:5:
    assertion `left == right` failed
      left: GenerationId(0)
     right: GenerationId(1)
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.210s] ( 25/146) contextra-engine collection::search_slots_tests::platz_gehoert_dem_blocking_task
        PASS [   0.581s] ( 26/146) contextra-engine collection::search_slots_tests::suche_blockiert_executor_nicht
        PASS [   0.150s] ( 27/146) contextra-engine collection::search_slots_tests::wartende_suche_haelt_keinen_pin
        PASS [   0.075s] ( 28/146) contextra-engine collection::tests::bulk_failure_keeps_error_class
        PASS [   0.137s] ( 29/146) contextra-engine collection::tests::compact_now_verdichtet_trotz_unterschrittener_schwelle
        PASS [   0.154s] ( 30/146) contextra-engine collection::tests::compaction_triggers_at_retired_ratio
        PASS [   0.150s] ( 31/146) contextra-engine collection::tests::suche_stoesst_hnsw_aufbau_an
        PASS [   0.010s] ( 32/146) contextra-engine commit::prepare::tests::duplicate_chunk_index_is_invalid_input
        PASS [   0.010s] ( 33/146) contextra-engine commit::prepare::tests::prepare_write_handles_fcw_noop_and_manifest_only
        PASS [   0.010s] ( 34/146) contextra-engine commit::prepare::tests::validate_write_rejects_invalid_inputs
        PASS [   0.010s] ( 35/146) contextra-engine commit::prepare::tests::write_with_foreign_collection_is_invalid_input
        PASS [   0.010s] ( 36/146) contextra-engine commit::prepare::tests::write_with_reserved_ctx_metadata_prefix_is_invalid_input
        PASS [   0.010s] ( 37/146) contextra-engine commit::tests::commit_outcome_unknown_keeps_class
        PASS [   0.011s] ( 38/146) contextra-engine erasure::kernel::tests::never_cancel_unthrottled_and_erasure_id_are_deterministic
        PASS [   0.011s] ( 39/146) contextra-engine metrics_names::tests::panicking_sink_is_swallowed_by_safe_helpers
        PASS [   0.036s] ( 40/146) contextra-engine packer::tests::empty_budget_dedup_edges_first_and_trimming
        PASS [   0.035s] ( 41/146) contextra-engine packer::tests::marker_in_text_yields_other_marker
        PASS [   0.037s] ( 42/146) contextra-engine packer::tests::recall_is_byte_stable_and_respects_budget
        PASS [   0.011s] ( 43/146) contextra-engine relations::path::tests::find_paths_stoppable_immediate_cancel_returns_empty_with_flag
        PASS [   0.011s] ( 44/146) contextra-engine relations::path::tests::find_paths_stoppable_respects_stride_and_returns_anytime_results
        PASS [   0.010s] ( 45/146) contextra-engine search::fusion::tests::fuse_weighted_combines_signals_and_breaks_ties_deterministically
        PASS [   1.897s] ( 46/146) contextra-engine collection::search_slots_tests::punktpruefung_gleicht_vollem_scope
        PASS [   0.302s] ( 47/146) contextra-engine::catalog acl_survives_clean_reopen
        PASS [   0.240s] ( 48/146) contextra-engine::catalog other_fingerprint_is_model_mismatch
        PASS [   0.320s] ( 49/146) contextra-engine::catalog collection_is_found_after_reopen
        PASS [   0.077s] ( 50/146) contextra-engine::catalog unknown_collection_is_not_found
        PASS [   0.292s] ( 51/146) contextra-engine::catalog second_tenant_collection_accepts_writes
        PASS [   0.035s] ( 52/146) contextra-engine::commit_crash one_fsync_per_document
        PASS [   0.288s] ( 53/146) contextra-engine::commit_crash insert_is_atomic_and_durable_at_every_crash_point
        PASS [   0.290s] ( 54/146) contextra-engine::commit_crash upsert_crash_keeps_old_or_new_never_mixed
        PASS [   0.311s] ( 55/146) contextra-engine::commit_semantics disjoint_documents_both_commit
        PASS [   0.633s] ( 56/146) contextra-engine::commit_semantics delete_races_cutover
        PASS [   0.347s] ( 57/146) contextra-engine::commit_semantics erase_document_survives_restart
        PASS [   0.304s] ( 58/146) contextra-engine::commit_semantics late_vector_is_not_noop
        PASS [   4.250s] ( 59/146) contextra-engine apply::freeze_delta_tests::prop_freeze_at_and_delta_match_vis_table
        PASS [   0.249s] ( 60/146) contextra-engine::commit_semantics one_commit_updates_every_view
        PASS [   0.083s] ( 61/146) contextra-engine::commit_semantics t_out_wal_fsync_eio_is_outcome_unknown_and_poisons
        PASS [   0.531s] ( 62/146) contextra-engine::commit_semantics st36_lost_update_rejected
        PASS [   0.933s] ( 63/146) contextra-engine::commit_semantics readers_never_see_a_torn_document
        PASS [   0.656s] ( 64/146) contextra-engine::document_lifecycle delete_document_removes_every_chunk_across_restart
        PASS [   0.535s] ( 65/146) contextra-engine::document_lifecycle get_reads_latest_committed_state
        PASS [   0.474s] ( 66/146) contextra-engine::document_lifecycle replace_document_drops_stale_chunks_and_is_all_or_nothing
        PASS [   0.459s] ( 67/146) contextra-engine::en_regressions foreign_principal_sees_nothing
        PASS [   0.347s] ( 68/146) contextra-engine::en_regressions search_with_huge_k_is_rejected_not_panicking
        PASS [   0.340s] ( 69/146) contextra-engine::en_regressions search_wrong_dim_is_rejected
        PASS [   0.725s] ( 70/146) contextra-engine::en_regressions p4_reopen_from_segments_and_wal_gap_matches_live_text_search
        PASS [   0.383s] ( 71/146) contextra-engine::en_regressions taint_excluded_before_topk_after_reopen
        PASS [   0.409s] ( 72/146) contextra-engine::erase doc_stays_writable_after_cutover
        PASS [   0.300s] ( 73/146) contextra-engine::erase erase_accepted_reports_retired
        PASS [   0.354s] ( 74/146) contextra-engine::erase erase_dead_slot_is_rejected_and_blocks_nothing
        PASS [   0.451s] ( 75/146) contextra-engine::erase erase_document_purged_removes_bytes
        PASS [   0.655s] ( 76/146) contextra-engine::erase erase_all_slots_leaves_deletable_doc
        PASS [   0.363s] ( 77/146) contextra-engine::erase erase_slots_survives_reopen
        PASS [   6.903s] ( 78/146) contextra-engine collection::purge_tests::erase_liest_nur_eigene_datensaetze
        PASS [   0.357s] ( 79/146) contextra-engine::erase erase_slots_then_delete_and_upsert_succeed
        PASS [   0.375s] ( 80/146) contextra-engine::erase gate_survives_cutover
        PASS [   0.267s] ( 81/146) contextra-engine::erase recreated_doc_stays_writable
        PASS [   0.360s] ( 82/146) contextra-engine::erase purge_retired_with_marks_covers_all_retired_versions
        PASS [   0.337s] ( 83/146) contextra-engine::erase upsert_between_marks_and_erase_is_covered
        PASS [   0.803s] ( 84/146) contextra-engine::erase purge_retired_removes_soft_deleted_and_overwritten_versions
        PASS [   0.343s] ( 85/146) contextra-engine::erase version_never_reused_after_delete
        PASS [   0.485s] ( 86/146) contextra-engine::erase_generations erase_nach_delete_vor_verdichtung
        PASS [   0.493s] ( 87/146) contextra-engine::erase_generations erase_nach_verdichtung_entfernt_alte_generation
        PASS [   0.951s] ( 88/146) contextra-engine::erase_generations erase_nach_neustart_zwischen_verdichtung_und_erase
        PASS [   0.649s] ( 89/146) contextra-engine::erase_generations erase_nach_zwei_verdichtungen
        PASS [   0.702s] ( 90/146) contextra-engine::erase_generations purge_retired_nach_verdichtung_entfernt_alte_generation
        PASS [   0.636s] ( 91/146) contextra-engine::erase_generations quelle_nach_erase_purged_und_wieder_loeschbar
        PASS [   0.862s] ( 92/146) contextra-engine::erase_residue erase_unter_64_toten_eintraegen_hinterlaesst_keine_csg2_reste_nach_flush
        PASS [   0.431s] ( 93/146) contextra-engine::erase_residue wp2_quarantine_blocker_returns_outcome_unknown_never_silent_ok
        PASS [   1.748s] ( 94/146) contextra-engine::erase_residue wp1_erase_residue_scan_after_update_flush_checkpoint
        PASS [   0.916s] ( 95/146) contextra-engine::erase_residue wp5_negative_probe_without_purge_detects_canary
        PASS [   0.437s] ( 96/146) contextra-engine::erase_residue wp5b_parallel_delete_and_search_never_returns_erased_after_gated
        PASS [   0.056s] ( 97/146) contextra-engine::erase_residue wp5c_crash_during_delete_resumes_to_zero_hits
        PASS [   0.328s] ( 98/146) contextra-engine::filter_metadata_eval filter_applies_before_topk
        PASS [   0.881s] ( 99/146) contextra-engine::erase_residue wp5a_canary_zero_hits_after_restart
        PASS [   0.341s] (100/146) contextra-engine::filter_metadata_eval filter_operators_and_bounds
        PASS [   0.367s] (101/146) contextra-engine::filter_metadata_eval filter_survives_reopen
        PASS [   0.093s] (102/146) contextra-engine::install_key_open open_auf_neuem_pfad_gelingt
        PASS [   0.010s] (103/146) contextra-engine::integration collection_differential_oracle::test_collection_search_differential_against_oracle
        PASS [   0.010s] (104/146) contextra-engine::integration collection_differential_oracle::test_tie_breaking_total_order_oracle
        PASS [   0.010s] (105/146) contextra-engine::integration collection_tenant_isolation_veto_f10::test_veto_f10_doc_id_namespace_isolation
        PASS [   0.010s] (106/146) contextra-engine::integration collection_tenant_isolation_veto_f10::test_veto_f10_namespace_never_from_search_params
        PASS [   0.324s] (107/146) contextra-engine::integration portierte_invarianten::fehlender_vektor_folgt_der_degradationspolitik
        PASS [   0.224s] (108/146) contextra-engine::integration portierte_invarianten::fehlerpfade_liefern_typisierte_fehler
        PASS [   0.998s] (109/146) contextra-engine::integration portierte_invarianten::gleiche_folge_liefert_bitgleiche_rangfolge
        PASS [   0.374s] (110/146) contextra-engine::integration portierte_invarianten::handles_teilen_den_stand_unter_nebenlaeufigen_schreibern
        PASS [   0.333s] (111/146) contextra-engine::integration portierte_invarianten::nachgereichter_vektor_belebt_nichts_wieder
        PASS [   2.054s] (112/146) contextra-engine::key_provider key_provider_und_change_passphrase_am_engine_pfad
        PASS [   0.512s] (113/146) contextra-engine::open_report gekuerztes_wal_ende_wird_herausgegeben
        PASS [   0.466s] (114/146) contextra-engine::open_report sauberer_start_meldet_keinen_verlust
        PASS [   0.010s] (115/146) contextra-engine::relation_erasure_conformance blind_relation_scanner_fails_positive_control
        PASS [   0.010s] (116/146) contextra-engine::relation_erasure_conformance c1_idempotence
        PASS [   0.010s] (117/146) contextra-engine::relation_erasure_conformance c2_resumption
        PASS [   0.010s] (118/146) contextra-engine::relation_erasure_conformance c3_scope_isolation
        PASS [   0.010s] (119/146) contextra-engine::relation_erasure_conformance c4_witness_honesty
        PASS [   0.010s] (120/146) contextra-engine::relation_erasure_conformance c5_fault_injection
        PASS [   0.011s] (121/146) contextra-engine::relation_erasure_conformance c6_cancel_safety
        PASS [   0.010s] (122/146) contextra-engine::relation_erasure_conformance c7_gate_respect
        PASS [   0.010s] (123/146) contextra-engine::relation_erasure_conformance k1_gate_idempotent
        PASS [   0.010s] (124/146) contextra-engine::relation_erasure_conformance k2_determinism
        PASS [   0.146s] (125/146) contextra-engine::relations acl_verbirgt_relationen
        PASS [   0.147s] (126/146) contextra-engine::relations delete_cascade_ist_transitiv_und_laesst_unbeteiligte
        PASS [   5.958s] (127/146) contextra-engine::filter_metadata_eval filtered_search_matches_flat_scan_postfilter
        PASS [   0.859s] (128/146) contextra-engine::relations erase_cascade_erfasst_bereits_zurueckgezogene_ableitungen
        PASS [   1.071s] (129/146) contextra-engine::relations erase_cascade_erfasst_zurueckgezogene_ableitungen_nach_neustart
        PASS [   0.092s] (130/146) contextra-engine::relations gueltigkeits_und_kenntniszeit_filtern_unabhaengig
        PASS [   0.122s] (131/146) contextra-engine::relations hyperkante_ist_von_jedem_mitglied_auffindbar
        PASS [   0.135s] (132/146) contextra-engine::relations pathrag_findet_mehrschrittpfad_mit_belegen_und_achtet_richtung
        PASS [   0.178s] (133/146) contextra-engine::relations relationen_ueberstehen_kompaktierung_mit_neuen_slots
        PASS [   0.969s] (134/146) contextra-engine::relations erase_cascade_purged_entfernt_ableitungen_auch_nach_neustart
        PASS [   0.112s] (135/146) contextra-engine::relations ungueltige_relation_wird_vor_dem_commit_abgelehnt
        PASS [   0.382s] (136/146) contextra-engine::relations relationen_ueberstehen_neustart
        PASS [   0.126s] (137/146) contextra-engine::relations upsert_ersetzt_und_delete_entfernt_relationen
        PASS [   0.660s] (138/146) contextra-engine::v3e_red bm25_scores_independent_of_hidden_docs
        PASS [   0.351s] (139/146) contextra-engine::v3e_red delete_document_removes_every_chunk_across_restart
        PASS [   0.432s] (140/146) contextra-engine::v3e_red erase_and_recall_and_reembed_e2e
        PASS [   0.387s] (141/146) contextra-engine::v3e_red get_and_explain_hidden_doc_is_not_found
        PASS [   0.345s] (142/146) contextra-engine::v3e_red st36_lost_update_rejected
        PASS [   0.417s] (143/146) contextra-engine::v3e_red vectors_survive_close_reopen
        PASS [  38.511s] (144/146) contextra-engine::erase upsert_waehrend_purge_retired_geht_nicht_verloren
        PASS [  29.438s] (145/146) contextra-engine::upsert_erase_100_rounds gate_a3_hundert_runden_nebenlaeufiges_upsert_und_erase
        PASS [  46.960s] (146/146) contextra-engine::erase upsert_waehrend_erase_geht_nicht_verloren
────────────
     Summary [  54.393s] 146 tests run: 145 passed, 1 failed, 1 skipped
        FAIL [   0.075s] ( 24/146) contextra-engine collection::search_slots_tests::cutover_zwischen_pin_und_sicht_leert_scope_nicht
error: test run failed
```

## `stress__vector__par_1` - FAIL

188 Tests (par#1), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build], 1 Waermepause(n): Zeitgrenzen in Tests nicht wertbar

```
        PASS [   0.014s] ( 18/188) contextra-vector hnsw::tests::insert_nan_rejected
        PASS [   0.014s] ( 19/188) contextra-vector hnsw::tests::test_config_rejects_m_beyond_u8_layer_counts
        PASS [   0.014s] ( 20/188) contextra-vector hnsw::sq8_bias::tests::test_sq8_bias_calibration
        PASS [   0.013s] ( 21/188) contextra-vector hnsw::tests::test_delete
        PASS [   0.012s] ( 22/188) contextra-vector hnsw::tests::test_far_slot_rejected_before_mutation
        PASS [   0.012s] ( 23/188) contextra-vector hnsw::tests::test_delete_then_insert_keeps_ram_idx_and_doc_id_consistent
        PASS [   0.012s] ( 24/188) contextra-vector hnsw::tests::test_hnsw_config_builder_and_validation
        PASS [   0.012s] ( 25/188) contextra-vector hnsw::tests::test_hnsw_rebuild_exponential_backoff_and_alarm
        PASS [   0.011s] ( 26/188) contextra-vector hnsw::tests::test_hnsw_rebuild_metrics_duration
        PASS [   0.011s] ( 27/188) contextra-vector hnsw::tests::test_insert_and_search
        PASS [   0.038s] ( 28/188) contextra-vector hnsw::tests::test_acorn_search_does_not_relock_while_writer_waits
        PASS [   0.039s] ( 29/188) contextra-vector hnsw::tests::test_adaptive_search_does_not_relock_nodes_while_writer_waits
        PASS [   0.012s] ( 30/188) contextra-vector hnsw::tests::test_insert_surfaces_arena_slot_mismatch_without_appending
        PASS [   0.029s] ( 31/188) contextra-vector hnsw::tests::test_filtered_search_resolves_mmap_and_ram_candidates
        PASS [   0.013s] ( 32/188) contextra-vector hnsw::tests::test_invalid_config_error
        PASS [   0.027s] ( 33/188) contextra-vector hnsw::tests::test_hnsw_topology_and_search_determinism
        PASS [   0.013s] ( 34/188) contextra-vector hnsw::tests::test_try_new_invalid_config_fails_immediately
        PASS [   0.013s] ( 35/188) contextra-vector persistence::cache::tests::budget_null_und_uebergrosse_bloecke_werden_nicht_gehalten
        PASS [   0.013s] ( 36/188) contextra-vector persistence::cache::tests::budget_wird_nie_ueberschritten
        PASS [   0.011s] ( 37/188) contextra-vector persistence::cache::tests::ghost_treffer_fuehrt_nach_main
        PASS [   0.011s] ( 38/188) contextra-vector persistence::cache::tests::einmaliger_scan_verdraengt_heisse_bloecke_nicht
        PASS [   0.029s] ( 39/188) contextra-vector hnsw::tests::test_insert_traversal_does_not_relock_while_writer_waits
        PASS [   0.011s] ( 40/188) contextra-vector persistence::cache::tests::ladefehler_wird_weitergereicht_und_nicht_gespeichert
        PASS [   0.032s] ( 41/188) contextra-vector hnsw::tests::test_search_does_not_relock_mmap_while_writer_waits
        PASS [   0.012s] ( 42/188) contextra-vector persistence::tests::test_get_connections_rejects_absurd_length_field
        PASS [   0.012s] ( 43/188) contextra-vector persistence::tests::test_get_connections_rejects_out_of_bounds_offset
        PASS [   0.013s] ( 44/188) contextra-vector persistence::tests::test_get_vector_rejects_out_of_bounds_offset
        PASS [   0.013s] ( 45/188) contextra-vector persistence::tests::test_hnsw_header_roundtrip_and_errors
        PASS [   0.012s] ( 46/188) contextra-vector persistence::tests::test_mmap_index_error_paths
        PASS [   0.012s] ( 47/188) contextra-vector persistence::tests::test_node_record_roundtrip_and_errors
        PASS [   0.011s] ( 48/188) contextra-vector persistence::tests::test_open_rejects_invalid_magic
        PASS [   0.023s] ( 49/188) contextra-vector persistence::tests::test_mmap_index_boundary_checks
        PASS [   0.011s] ( 50/188) contextra-vector persistence::tests::test_open_rejects_truncated_header
        PASS [   0.013s] ( 51/188) contextra-vector persistence::tests::test_open_rejects_unsupported_version
        PASS [   0.013s] ( 52/188) contextra-vector persistence::tests::test_v1_legacy_migration_load_degraded_fallback
        PASS [   0.030s] ( 53/188) contextra-vector persistence::tests::test_mmap_save_load_search
        PASS [   0.012s] ( 54/188) contextra-vector persistence::tests::test_verify_v3_trailer_rejects_corrupt_inputs
        PASS [   0.011s] ( 55/188) contextra-vector quantize::quantize_validation_tests::test_drift_ratio_accumulation_and_pure_calculate_vector_drift
        PASS [   0.013s] ( 56/188) contextra-vector quantize::quantize_validation_tests::test_sq8_theoretical_error_bound_property
        PASS [   0.011s] ( 57/188) contextra-vector quantize::quantize_validation_tests::test_try_train_with_infinity_returns_invalid_input
        PASS [   0.013s] ( 58/188) contextra-vector quantize::quantize_validation_tests::test_try_train_with_nan_returns_invalid_input
        PASS [   0.013s] ( 59/188) contextra-vector quantize::tests::test_asymmetric_symmetric_distance_metrics
        PASS [   0.013s] ( 60/188) contextra-vector quantize::tests::test_check_drift
        PASS [   0.013s] ( 61/188) contextra-vector quantize::tests::test_corrupted_quantizer_returns_err_no_panic
        PASS [   0.013s] ( 62/188) contextra-vector quantize::tests::test_dist_dimension_mismatch_returns_error
        PASS [   0.013s] ( 63/188) contextra-vector quantize::tests::test_per_dim_better_recall_than_global
        PASS [   0.014s] ( 64/188) contextra-vector quantize::tests::test_percentile_clipping_in_try_train
        PASS [   0.013s] ( 65/188) contextra-vector quantize::tests::test_percentile_clipping_outlier_recall_improvement
        PASS [   0.056s] ( 66/188) contextra-vector persistence::tests::test_v2_save_load_roundtrip_preserves_per_dim_calibration
        PASS [   0.015s] ( 67/188) contextra-vector quantize::tests::test_quantize_clamping_and_drift_counting
        PASS [   0.014s] ( 68/188) contextra-vector quantize::tests::test_quantize_dequantize_roundtrip
        PASS [   0.013s] ( 69/188) contextra-vector quantize::tests::test_quantizer_try_train_guards
        PASS [   0.023s] ( 70/188) contextra-vector quantize::tests::test_quantized_search_no_panic
        PASS [   0.012s] ( 71/188) contextra-vector quantize::tests::test_serde_roundtrip
        PASS [   0.013s] ( 72/188) contextra-vector quantize::tests::test_train_empty_batch
        PASS [   0.013s] ( 73/188) contextra-vector types::rng_golden_tests::layer_rng_folge_unveraendert
        PASS [   0.014s] ( 74/188) contextra-vector::build_job build_abort_keeps_old_graph
        PASS [   0.057s] ( 75/188) contextra-vector quantize::tests::test_prop_per_dim_mse_le_global_mse
        PASS [   0.014s] ( 76/188) contextra-vector::build_job build_job_publishes_without_blocking_insert
        PASS [   0.012s] ( 77/188) contextra-vector::build_job plan_build_triggers_on_half_tail
        PASS [   0.012s] ( 78/188) contextra-vector::build_job retire_during_build_is_applied_on_publish
        PASS [   0.016s] ( 79/188) contextra-vector::build_job stale_build_is_rejected
        PASS [   0.081s] ( 80/188) contextra-vector::build_job build_job_deterministic_for_seed
        PASS [   0.012s] ( 81/188) contextra-vector::compact_zeroize compact_into_rejects_non_injective_mapping
        PASS [   0.015s] ( 82/188) contextra-vector::compact_zeroize compact_into_removes_all_copies
        PASS [   0.022s] ( 83/188) contextra-vector::compact_zeroize scanner_positive_control_hits
        PASS [   0.013s] ( 84/188) contextra-vector::concurrency_quantizer_test test_quantizer_concurrent_sharing
        PASS [   0.016s] ( 85/188) contextra-vector::differential_prop diff_reader_vs_naive_reference
        PASS [   0.084s] ( 86/188) contextra-vector::differential_prop prop_hits_subset_of_allowed_all_paths
        PASS [   0.244s] ( 87/188) contextra-vector::compact_zeroize compact_into_keeps_all_vectors_beyond_tail_limit
        PASS [   0.084s] ( 88/188) contextra-vector::differential_prop t18_flat_to_hnsw_transition_under_load
        PASS [   0.045s] ( 89/188) contextra-vector::flat_alloc flat_search_zero_alloc_steady_state
        PASS [   0.150s] ( 90/188) contextra-vector::flat_recall flat_exact_recall_is_one
        PASS [   0.223s] ( 91/188) contextra-vector::flat_recall flat_recall_offset_unnormalized
        PASS [   1.264s] ( 92/188) contextra-vector persistence::tests::lesepfade_sind_bitgleich
        PASS [   0.058s] ( 93/188) contextra-vector::flat_recall restart_without_rebuild
        PASS [   0.014s] ( 94/188) contextra-vector::flat_recall search_does_not_copy_seq_log
        PASS [   0.012s] ( 95/188) contextra-vector::flat_recall tail_is_searched_before_hnsw_covers
        PASS [   0.764s] ( 96/188) contextra-vector::flat_recall recall_after_20pct_delete_ge_095
        PASS [   0.372s] ( 97/188) contextra-vector::hnsw_alloc hnsw_search_zero_alloc_steady_state
        PASS [   2.016s] ( 98/188) contextra-vector hnsw::tests::test_rebuild_cannot_renumber_nodes_during_search
        PASS [   1.762s] ( 99/188) contextra-vector::flat_recall filtered_1pct_recall
        PASS [   0.016s] (100/188) contextra-vector::integration acorn_naive_recall::test_gamma_edge_budget_edge_cases
        PASS [   0.014s] (101/188) contextra-vector::integration acorn_naive_recall::test_gamma_edge_budget_monotonicity
        PASS [   0.013s] (102/188) contextra-vector::integration acorn_naive_recall::test_naive_reference_top_k_with_equality_predicate
        PASS [   0.013s] (103/188) contextra-vector::integration campaign_j41_vector::test_j41_docid_u128_truncation_oracle
        PASS [   0.014s] (104/188) contextra-vector::integration campaign_j41_vector::test_j41_neighbor_count_u8_truncation_oracle
        PASS [   0.087s] (105/188) contextra-vector::integration distance_determinism::test_cosine_determinism
        PASS [   0.083s] (106/188) contextra-vector::integration distance_determinism::test_dot_product_determinism
        PASS [   0.086s] (107/188) contextra-vector::integration distance_determinism::test_euclidean_determinism
        PASS [   0.013s] (108/188) contextra-vector::integration distance_determinism_test::test_distance_bit_determinism_repetitions
        PASS [   0.019s] (109/188) contextra-vector::integration durable_gate::raw_durability_calls_only_in_durable_rs
        PASS [   0.451s] (110/188) contextra-vector::integration finite_validation_edge_cases::bad_value_at_every_position_is_rejected
        PASS [   0.013s] (111/188) contextra-vector::integration finite_validation_edge_cases::clean_vectors_pass_for_all_lengths_and_alignments
        PASS [   0.014s] (112/188) contextra-vector::integration finite_validation_edge_cases::compute_distance_rejects_bad_input_in_either_argument
        PASS [   0.013s] (113/188) contextra-vector::integration finite_validation_edge_cases::empty_slice_is_valid
        PASS [   0.021s] (114/188) contextra-vector::integration finite_validation_edge_cases::error_text_is_unchanged
        PASS [   0.014s] (115/188) contextra-vector::integration golden_distance_oracle::test_bytes_kernel_equivalence_golden_table
        PASS [   0.014s] (116/188) contextra-vector::integration golden_distance_oracle::test_fault_and_edge_cases
        PASS [   0.013s] (117/188) contextra-vector::integration golden_distance_oracle::test_golden_table_values
        PASS [   0.015s] (118/188) contextra-vector::integration mmap_malformed_data_test::test_mmap_connection_len_overflow_returns_err
        PASS [   0.014s] (119/188) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_empty_file_returns_error
        PASS [   0.015s] (120/188) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_exact_file_sizes_no_panic
        PASS [   0.014s] (121/188) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_huge_node_count_no_panic
        PASS [   0.014s] (122/188) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_truncated_file_returns_error
        PASS [   0.014s] (123/188) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_wrong_magic_returns_error
        PASS [   0.013s] (124/188) contextra-vector::integration mmap_malformed_data_test::test_try_from_bytes_empty_slice_returns_error
        PASS [   0.014s] (125/188) contextra-vector::integration mmap_malformed_data_test::test_try_from_bytes_truncated_header_returns_error
        PASS [   0.018s] (126/188) contextra-vector::integration mmap_malformed_data_test::test_try_from_bytes_wrong_magic_returns_error
        PASS [   0.025s] (127/188) contextra-vector::integration mmap_malformed_data_test::test_try_from_bytes_wrong_version_returns_error
        PASS [   0.014s] (128/188) contextra-vector::integration mmap_open_mode_test::calibration_beyond_payload_is_section_bounds

# [THERMAL] Pause bei 89.4 C >= 88.0 C
        PASS [   7.373s] (129/188) contextra-vector::integration mmap_open_mode_test::connections_before_node_region_end_is_offset_order
        PASS [   0.011s] (130/188) contextra-vector::integration mmap_open_mode_test::fast_skips_full_checksum_full_and_verify_integrity_detect_it
        PASS [   0.010s] (131/188) contextra-vector::integration mmap_open_mode_test::fast_still_detects_missing_trailer

# [THERMAL] Fortgesetzt bei 78.1 C nach 7 s
        PASS [   0.032s] (132/188) contextra-vector::integration mmap_open_mode_test::node_region_beyond_payload_is_section_bounds
        PASS [   0.015s] (133/188) contextra-vector::integration mmap_open_mode_test::nodes_offset_inside_header_is_header_size
        PASS [   0.014s] (134/188) contextra-vector::integration mmap_open_mode_test::v2_pre_bias_layout_does_not_read_node_bytes_as_bias
        PASS [   0.015s] (135/188) contextra-vector::integration mmap_open_mode_test::v3_file_shorter_than_its_header_is_truncated_header
        PASS [   0.015s] (136/188) contextra-vector::integration mmap_open_mode_test::valid_v4_opens_in_both_modes
        PASS [   0.014s] (137/188) contextra-vector::integration nan_validation_test::test_nan_infinity_strict_rejection
        PASS [   0.014s] (138/188) contextra-vector::integration overflow_guard::cosine_lehnt_nullvektor_ab
        PASS [   0.014s] (139/188) contextra-vector::integration overflow_guard::failed_overwrite_leaves_slot_unchanged
        PASS [   0.015s] (140/188) contextra-vector::integration overflow_guard::insert_rejects_overflowing_values
        PASS [   0.129s] (141/188) contextra-vector::integration overflow_guard::prop_accepted_vectors_yield_finite_distances
        PASS [   0.042s] (142/188) contextra-vector::integration overflow_guard::query_rejects_overflowing_values_flat_and_graph
        PASS [   0.014s] (143/188) contextra-vector::integration overflow_guard::rejected_first_insert_does_not_fix_dimension
        PASS [   0.016s] (144/188) contextra-vector::integration pread_path_test::entfernte_datei_bleibt_ueber_den_deskriptor_lesbar
        PASS [   0.016s] (145/188) contextra-vector::integration pread_path_test::kleines_budget_wird_eingehalten
        PASS [   0.015s] (146/188) contextra-vector::integration pread_path_test::standard_open_liest_per_pread_im_budget
        PASS [   0.017s] (147/188) contextra-vector::integration pread_path_test::trunkierung_nach_dem_oeffnen_ist_ein_fehler_kein_sigbus
        PASS [   0.018s] (148/188) contextra-vector::integration proptest_distance_quantize::prop_cosine_self_distance_is_zero
        PASS [   0.014s] (149/188) contextra-vector::integration proptest_distance_quantize::prop_dimension_mismatch_returns_err
        PASS [   0.022s] (150/188) contextra-vector::integration proptest_distance_quantize::prop_euclidean_non_negative
        PASS [   0.017s] (151/188) contextra-vector::integration proptest_distance_quantize::prop_sq8_quantize_dequantize_roundtrip
        PASS [   0.014s] (152/188) contextra-vector::integration proptest_distance_quantize::test_compute_distance_with_extreme_values_no_panic
        PASS [   0.014s] (153/188) contextra-vector::integration proptest_distance_quantize::test_cosine_zero_vector_is_handled
        PASS [   0.014s] (154/188) contextra-vector::integration registration_gate::every_test_file_is_registered
        PASS [   0.015s] (155/188) contextra-vector::integration registration_gate::feature_gated_test_files_are_rejected
        FAIL [   0.018s] (156/188) contextra-vector::integration registration_gate::pub_fn_and_file_budget
  stdout ───

    running 1 test
    test registration_gate::pub_fn_and_file_budget ... FAILED

    failures:

    failures:
        registration_gate::pub_fn_and_file_budget

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 61 filtered out; finished in 0.01s

  stderr ───

    thread 'registration_gate::pub_fn_and_file_budget' panicked at crates/contextra-vector/tests/registration_gate.rs:99:5:
    src/ hat 126 pub fn (> 120)
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.049s] (157/188) contextra-vector::integration simd_numerical_audit::prop_simd_vs_f64_parity_random_vectors
        PASS [   0.014s] (158/188) contextra-vector::integration simd_numerical_audit::test_extreme_and_special_values
        PASS [   0.014s] (159/188) contextra-vector::integration simd_numerical_audit::test_simd_vs_scalar_vs_f64_all_metrics
        PASS [  11.396s] (160/188) contextra-vector hnsw::tests::filtered_sq8_recall_within_f32_minus_0005
        PASS [   0.017s] (161/188) contextra-vector::integration sq8_bias_calibration::test_sq8_bias_calibration_and_persistence
        PASS [   0.019s] (162/188) contextra-vector::integration sq8_error_bound_proptest::test_sq8_reconstruction_error_bound_proptest
        PASS [   0.013s] (163/188) contextra-vector::reader_writer covered_is_prefix_semantics
        PASS [   0.013s] (164/188) contextra-vector::reader_writer freeze_skips_g1_and_from_frozen_restores_without_rebuild
        PASS [   0.013s] (165/188) contextra-vector::reader_writer insert_returns_tail_full_at_limit
        PASS [   0.014s] (166/188) contextra-vector::reader_writer reader_and_writer_are_send_sync
        PASS [   0.142s] (167/188) contextra-vector::reader_writer calibrate_ef_publishes_certificate_and_holds_recall
        PASS [   0.024s] (168/188) contextra-vector::reader_writer recommended_ef_without_certificate_is_floor
        PASS [   0.073s] (169/188) contextra-vector::reader_writer search_rejects_invalid_requests_on_every_path
        PASS [   0.078s] (170/188) contextra-vector::reader_writer search_takes_shared_ref
        PASS [   0.285s] (171/188) contextra-vector::reader_writer readers_see_complete_published_prefix_under_concurrent_writes
        PASS [   0.014s] (172/188) contextra-vector::reader_writer tail_limit_does_not_apply_below_flat_threshold
        PASS [   0.013s] (173/188) contextra-vector::reader_writer unpublished_inserts_are_invisible_to_readers
        PASS [   0.189s] (174/188) contextra-vector::recall_gate recall_fixture_flat_ge_095
        PASS [   0.360s] (175/188) contextra-vector::reader_writer standard_flat_schwelle_ist_ein_byte_budget
        PASS [  12.210s] (176/188) contextra-vector::acorn_filter filtered_fallback_on_underfill_is_exact
        PASS [   0.647s] (177/188) contextra-vector::retire deletion_ghost_pointer_proptest
        PASS [   0.966s] (178/188) contextra-vector::retire facade_delete_does_not_rebuild_inline
        PASS [  13.526s] (179/188) contextra-vector::acorn_filter filtered_5pct_recall_ge_095
        PASS [  13.563s] (180/188) contextra-vector::acorn_filter acorn_path_used_above_threshold
        PASS [   1.049s] (181/188) contextra-vector::retire recall_after_20pct_delete_ge_095
        PASS [  12.041s] (182/188) contextra-vector::hnsw_recall_probe ef_below_two_k_is_raised_to_two_k
        PASS [   0.134s] (183/188) contextra-vector::retire unpublished_retire_does_not_change_reader_results
        PASS [   0.832s] (184/188) contextra-vector::retire retire_never_blocks_for_rebuild
        PASS [   1.460s] (185/188) contextra-vector::retire retire_deterministic_across_runs
        PASS [  12.933s] (186/188) contextra-vector::recall_gate recall_fixture_hnsw_and_after_20pct_delete_ge_095
        PASS [  23.647s] (187/188) contextra-vector::hnsw_recall_probe d43_recall_clustered_10k_ef64
        SLOW [> 60.000s] (───────) contextra-vector::hnsw_recall_probe recall_30k_random_at_recommended_ef
        SLOW [>120.000s] (───────) contextra-vector::hnsw_recall_probe recall_30k_random_at_recommended_ef
        PASS [ 135.819s] (188/188) contextra-vector::hnsw_recall_probe recall_30k_random_at_recommended_ef
────────────
     Summary [ 137.903s] 188 tests run: 187 passed (1 slow), 1 failed, 1 skipped
        FAIL [   0.018s] (156/188) contextra-vector::integration registration_gate::pub_fn_and_file_budget
error: test run failed
```

## `stress__vector__t1_2` - FAIL

188 Tests (t1#2), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build]

```
        PASS [   0.010s] ( 14/188) contextra-vector hnsw::slot_table::tests::far_slot_is_rejected_without_growth
        PASS [   0.010s] ( 15/188) contextra-vector hnsw::slot_table::tests::insert_get_remove_roundtrip
        PASS [   0.010s] ( 16/188) contextra-vector hnsw::slot_table::tests::iter_is_sorted_by_slot
        PASS [   0.010s] ( 17/188) contextra-vector hnsw::slot_table::tests::remove_trims_trailing_holes
        PASS [   0.010s] ( 18/188) contextra-vector hnsw::sq8_bias::tests::test_sq8_bias_calibration
        PASS [   2.533s] ( 19/188) contextra-vector hnsw::tests::filtered_sq8_recall_within_f32_minus_0005
        PASS [   0.010s] ( 20/188) contextra-vector hnsw::tests::insert_nan_rejected
        PASS [   0.046s] ( 21/188) contextra-vector hnsw::tests::test_acorn_search_does_not_relock_while_writer_waits
        PASS [   0.021s] ( 22/188) contextra-vector hnsw::tests::test_adaptive_search_does_not_relock_nodes_while_writer_waits
        PASS [   0.010s] ( 23/188) contextra-vector hnsw::tests::test_config_rejects_m_beyond_u8_layer_counts
        PASS [   0.010s] ( 24/188) contextra-vector hnsw::tests::test_delete
        PASS [   0.010s] ( 25/188) contextra-vector hnsw::tests::test_delete_then_insert_keeps_ram_idx_and_doc_id_consistent
        PASS [   0.010s] ( 26/188) contextra-vector hnsw::tests::test_far_slot_rejected_before_mutation
        PASS [   0.020s] ( 27/188) contextra-vector hnsw::tests::test_filtered_search_resolves_mmap_and_ram_candidates
        PASS [   0.010s] ( 28/188) contextra-vector hnsw::tests::test_hnsw_config_builder_and_validation
        PASS [   0.010s] ( 29/188) contextra-vector hnsw::tests::test_hnsw_rebuild_exponential_backoff_and_alarm
        PASS [   0.010s] ( 30/188) contextra-vector hnsw::tests::test_hnsw_rebuild_metrics_duration
        PASS [   0.021s] ( 31/188) contextra-vector hnsw::tests::test_hnsw_topology_and_search_determinism
        PASS [   0.010s] ( 32/188) contextra-vector hnsw::tests::test_insert_and_search
        PASS [   0.010s] ( 33/188) contextra-vector hnsw::tests::test_insert_surfaces_arena_slot_mismatch_without_appending
        PASS [   0.020s] ( 34/188) contextra-vector hnsw::tests::test_insert_traversal_does_not_relock_while_writer_waits
        PASS [   0.010s] ( 35/188) contextra-vector hnsw::tests::test_invalid_config_error
        PASS [   2.012s] ( 36/188) contextra-vector hnsw::tests::test_rebuild_cannot_renumber_nodes_during_search
        PASS [   0.045s] ( 37/188) contextra-vector hnsw::tests::test_search_does_not_relock_mmap_while_writer_waits
        PASS [   0.010s] ( 38/188) contextra-vector hnsw::tests::test_try_new_invalid_config_fails_immediately
        PASS [   0.010s] ( 39/188) contextra-vector persistence::cache::tests::budget_null_und_uebergrosse_bloecke_werden_nicht_gehalten
        PASS [   0.010s] ( 40/188) contextra-vector persistence::cache::tests::budget_wird_nie_ueberschritten
        PASS [   0.010s] ( 41/188) contextra-vector persistence::cache::tests::einmaliger_scan_verdraengt_heisse_bloecke_nicht
        PASS [   0.009s] ( 42/188) contextra-vector persistence::cache::tests::ghost_treffer_fuehrt_nach_main
        PASS [   0.009s] ( 43/188) contextra-vector persistence::cache::tests::ladefehler_wird_weitergereicht_und_nicht_gespeichert
        PASS [   0.985s] ( 44/188) contextra-vector persistence::tests::lesepfade_sind_bitgleich
        PASS [   0.010s] ( 45/188) contextra-vector persistence::tests::test_get_connections_rejects_absurd_length_field
        PASS [   0.010s] ( 46/188) contextra-vector persistence::tests::test_get_connections_rejects_out_of_bounds_offset
        PASS [   0.010s] ( 47/188) contextra-vector persistence::tests::test_get_vector_rejects_out_of_bounds_offset
        PASS [   0.010s] ( 48/188) contextra-vector persistence::tests::test_hnsw_header_roundtrip_and_errors
        PASS [   0.019s] ( 49/188) contextra-vector persistence::tests::test_mmap_index_boundary_checks
        PASS [   0.010s] ( 50/188) contextra-vector persistence::tests::test_mmap_index_error_paths
        PASS [   0.025s] ( 51/188) contextra-vector persistence::tests::test_mmap_save_load_search
        PASS [   0.010s] ( 52/188) contextra-vector persistence::tests::test_node_record_roundtrip_and_errors
        PASS [   0.010s] ( 53/188) contextra-vector persistence::tests::test_open_rejects_invalid_magic
        PASS [   0.010s] ( 54/188) contextra-vector persistence::tests::test_open_rejects_truncated_header
        PASS [   0.010s] ( 55/188) contextra-vector persistence::tests::test_open_rejects_unsupported_version
        PASS [   0.010s] ( 56/188) contextra-vector persistence::tests::test_v1_legacy_migration_load_degraded_fallback
        PASS [   0.040s] ( 57/188) contextra-vector persistence::tests::test_v2_save_load_roundtrip_preserves_per_dim_calibration
        PASS [   0.010s] ( 58/188) contextra-vector persistence::tests::test_verify_v3_trailer_rejects_corrupt_inputs
        PASS [   0.010s] ( 59/188) contextra-vector quantize::quantize_validation_tests::test_drift_ratio_accumulation_and_pure_calculate_vector_drift
        PASS [   0.010s] ( 60/188) contextra-vector quantize::quantize_validation_tests::test_sq8_theoretical_error_bound_property
        PASS [   0.010s] ( 61/188) contextra-vector quantize::quantize_validation_tests::test_try_train_with_infinity_returns_invalid_input
        PASS [   0.010s] ( 62/188) contextra-vector quantize::quantize_validation_tests::test_try_train_with_nan_returns_invalid_input
        PASS [   0.010s] ( 63/188) contextra-vector quantize::tests::test_asymmetric_symmetric_distance_metrics
        PASS [   0.010s] ( 64/188) contextra-vector quantize::tests::test_check_drift
        PASS [   0.010s] ( 65/188) contextra-vector quantize::tests::test_corrupted_quantizer_returns_err_no_panic
        PASS [   0.010s] ( 66/188) contextra-vector quantize::tests::test_dist_dimension_mismatch_returns_error
        PASS [   0.010s] ( 67/188) contextra-vector quantize::tests::test_per_dim_better_recall_than_global
        PASS [   0.010s] ( 68/188) contextra-vector quantize::tests::test_percentile_clipping_in_try_train
        PASS [   0.010s] ( 69/188) contextra-vector quantize::tests::test_percentile_clipping_outlier_recall_improvement
        PASS [   0.040s] ( 70/188) contextra-vector quantize::tests::test_prop_per_dim_mse_le_global_mse
        PASS [   0.010s] ( 71/188) contextra-vector quantize::tests::test_quantize_clamping_and_drift_counting
        PASS [   0.009s] ( 72/188) contextra-vector quantize::tests::test_quantize_dequantize_roundtrip
        PASS [   0.016s] ( 73/188) contextra-vector quantize::tests::test_quantized_search_no_panic
        PASS [   0.010s] ( 74/188) contextra-vector quantize::tests::test_quantizer_try_train_guards
        PASS [   0.010s] ( 75/188) contextra-vector quantize::tests::test_serde_roundtrip
        PASS [   0.010s] ( 76/188) contextra-vector quantize::tests::test_train_empty_batch
        PASS [   0.010s] ( 77/188) contextra-vector types::rng_golden_tests::layer_rng_folge_unveraendert
        PASS [   3.703s] ( 78/188) contextra-vector::acorn_filter acorn_path_used_above_threshold
        PASS [   3.700s] ( 79/188) contextra-vector::acorn_filter filtered_5pct_recall_ge_095
        PASS [   3.003s] ( 80/188) contextra-vector::acorn_filter filtered_fallback_on_underfill_is_exact
        PASS [   0.011s] ( 81/188) contextra-vector::build_job build_abort_keeps_old_graph
        PASS [   0.057s] ( 82/188) contextra-vector::build_job build_job_deterministic_for_seed
        PASS [   0.012s] ( 83/188) contextra-vector::build_job build_job_publishes_without_blocking_insert
        PASS [   0.010s] ( 84/188) contextra-vector::build_job plan_build_triggers_on_half_tail
        PASS [   0.011s] ( 85/188) contextra-vector::build_job retire_during_build_is_applied_on_publish
        PASS [   0.012s] ( 86/188) contextra-vector::build_job stale_build_is_rejected
        PASS [   0.174s] ( 87/188) contextra-vector::compact_zeroize compact_into_keeps_all_vectors_beyond_tail_limit
        PASS [   0.010s] ( 88/188) contextra-vector::compact_zeroize compact_into_rejects_non_injective_mapping
        PASS [   0.012s] ( 89/188) contextra-vector::compact_zeroize compact_into_removes_all_copies
        PASS [   0.027s] ( 90/188) contextra-vector::compact_zeroize scanner_positive_control_hits
        PASS [   0.010s] ( 91/188) contextra-vector::concurrency_quantizer_test test_quantizer_concurrent_sharing
        PASS [   0.012s] ( 92/188) contextra-vector::differential_prop diff_reader_vs_naive_reference
        PASS [   0.083s] ( 93/188) contextra-vector::differential_prop prop_hits_subset_of_allowed_all_paths
        PASS [   0.058s] ( 94/188) contextra-vector::differential_prop t18_flat_to_hnsw_transition_under_load
        PASS [   0.032s] ( 95/188) contextra-vector::flat_alloc flat_search_zero_alloc_steady_state
        PASS [   1.243s] ( 96/188) contextra-vector::flat_recall filtered_1pct_recall
        PASS [   0.111s] ( 97/188) contextra-vector::flat_recall flat_exact_recall_is_one
        PASS [   0.158s] ( 98/188) contextra-vector::flat_recall flat_recall_offset_unnormalized
        PASS [   0.524s] ( 99/188) contextra-vector::flat_recall recall_after_20pct_delete_ge_095
        PASS [   0.046s] (100/188) contextra-vector::flat_recall restart_without_rebuild
        PASS [   0.010s] (101/188) contextra-vector::flat_recall search_does_not_copy_seq_log
        PASS [   0.009s] (102/188) contextra-vector::flat_recall tail_is_searched_before_hnsw_covers
        PASS [   0.254s] (103/188) contextra-vector::hnsw_alloc hnsw_search_zero_alloc_steady_state
        PASS [  12.723s] (104/188) contextra-vector::hnsw_recall_probe d43_recall_clustered_10k_ef64
        PASS [   2.723s] (105/188) contextra-vector::hnsw_recall_probe ef_below_two_k_is_raised_to_two_k
        SLOW [> 60.000s] (───────) contextra-vector::hnsw_recall_probe recall_30k_random_at_recommended_ef
        SLOW [>120.000s] (───────) contextra-vector::hnsw_recall_probe recall_30k_random_at_recommended_ef
        PASS [ 128.001s] (106/188) contextra-vector::hnsw_recall_probe recall_30k_random_at_recommended_ef
        PASS [   0.010s] (107/188) contextra-vector::integration acorn_naive_recall::test_gamma_edge_budget_edge_cases
        PASS [   0.009s] (108/188) contextra-vector::integration acorn_naive_recall::test_gamma_edge_budget_monotonicity
        PASS [   0.010s] (109/188) contextra-vector::integration acorn_naive_recall::test_naive_reference_top_k_with_equality_predicate
        PASS [   0.010s] (110/188) contextra-vector::integration campaign_j41_vector::test_j41_docid_u128_truncation_oracle
        PASS [   0.010s] (111/188) contextra-vector::integration campaign_j41_vector::test_j41_neighbor_count_u8_truncation_oracle
        PASS [   0.058s] (112/188) contextra-vector::integration distance_determinism::test_cosine_determinism
        PASS [   0.061s] (113/188) contextra-vector::integration distance_determinism::test_dot_product_determinism
        PASS [   0.059s] (114/188) contextra-vector::integration distance_determinism::test_euclidean_determinism
        PASS [   0.010s] (115/188) contextra-vector::integration distance_determinism_test::test_distance_bit_determinism_repetitions
        PASS [   0.014s] (116/188) contextra-vector::integration durable_gate::raw_durability_calls_only_in_durable_rs
        PASS [   0.428s] (117/188) contextra-vector::integration finite_validation_edge_cases::bad_value_at_every_position_is_rejected
        PASS [   0.010s] (118/188) contextra-vector::integration finite_validation_edge_cases::clean_vectors_pass_for_all_lengths_and_alignments
        PASS [   0.010s] (119/188) contextra-vector::integration finite_validation_edge_cases::compute_distance_rejects_bad_input_in_either_argument
        PASS [   0.010s] (120/188) contextra-vector::integration finite_validation_edge_cases::empty_slice_is_valid
        PASS [   0.009s] (121/188) contextra-vector::integration finite_validation_edge_cases::error_text_is_unchanged
        PASS [   0.010s] (122/188) contextra-vector::integration golden_distance_oracle::test_bytes_kernel_equivalence_golden_table
        PASS [   0.010s] (123/188) contextra-vector::integration golden_distance_oracle::test_fault_and_edge_cases
        PASS [   0.010s] (124/188) contextra-vector::integration golden_distance_oracle::test_golden_table_values
        PASS [   0.010s] (125/188) contextra-vector::integration mmap_malformed_data_test::test_mmap_connection_len_overflow_returns_err
        PASS [   0.010s] (126/188) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_empty_file_returns_error
        PASS [   0.011s] (127/188) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_exact_file_sizes_no_panic
        PASS [   0.010s] (128/188) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_huge_node_count_no_panic
        PASS [   0.010s] (129/188) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_truncated_file_returns_error
        PASS [   0.011s] (130/188) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_wrong_magic_returns_error
        PASS [   0.010s] (131/188) contextra-vector::integration mmap_malformed_data_test::test_try_from_bytes_empty_slice_returns_error
        PASS [   0.010s] (132/188) contextra-vector::integration mmap_malformed_data_test::test_try_from_bytes_truncated_header_returns_error
        PASS [   0.010s] (133/188) contextra-vector::integration mmap_malformed_data_test::test_try_from_bytes_wrong_magic_returns_error
        PASS [   0.010s] (134/188) contextra-vector::integration mmap_malformed_data_test::test_try_from_bytes_wrong_version_returns_error
        PASS [   0.010s] (135/188) contextra-vector::integration mmap_open_mode_test::calibration_beyond_payload_is_section_bounds
        PASS [   0.010s] (136/188) contextra-vector::integration mmap_open_mode_test::connections_before_node_region_end_is_offset_order
        PASS [   0.011s] (137/188) contextra-vector::integration mmap_open_mode_test::fast_skips_full_checksum_full_and_verify_integrity_detect_it
        PASS [   0.010s] (138/188) contextra-vector::integration mmap_open_mode_test::fast_still_detects_missing_trailer
        PASS [   0.010s] (139/188) contextra-vector::integration mmap_open_mode_test::node_region_beyond_payload_is_section_bounds
        PASS [   0.010s] (140/188) contextra-vector::integration mmap_open_mode_test::nodes_offset_inside_header_is_header_size
        PASS [   0.010s] (141/188) contextra-vector::integration mmap_open_mode_test::v2_pre_bias_layout_does_not_read_node_bytes_as_bias
        PASS [   0.010s] (142/188) contextra-vector::integration mmap_open_mode_test::v3_file_shorter_than_its_header_is_truncated_header
        PASS [   0.010s] (143/188) contextra-vector::integration mmap_open_mode_test::valid_v4_opens_in_both_modes
        PASS [   0.010s] (144/188) contextra-vector::integration nan_validation_test::test_nan_infinity_strict_rejection
        PASS [   0.010s] (145/188) contextra-vector::integration overflow_guard::cosine_lehnt_nullvektor_ab
        PASS [   0.010s] (146/188) contextra-vector::integration overflow_guard::failed_overwrite_leaves_slot_unchanged
        PASS [   0.011s] (147/188) contextra-vector::integration overflow_guard::insert_rejects_overflowing_values
        PASS [   0.091s] (148/188) contextra-vector::integration overflow_guard::prop_accepted_vectors_yield_finite_distances
        PASS [   0.028s] (149/188) contextra-vector::integration overflow_guard::query_rejects_overflowing_values_flat_and_graph
        PASS [   0.010s] (150/188) contextra-vector::integration overflow_guard::rejected_first_insert_does_not_fix_dimension
        PASS [   0.012s] (151/188) contextra-vector::integration pread_path_test::entfernte_datei_bleibt_ueber_den_deskriptor_lesbar
        PASS [   0.011s] (152/188) contextra-vector::integration pread_path_test::kleines_budget_wird_eingehalten
        PASS [   0.011s] (153/188) contextra-vector::integration pread_path_test::standard_open_liest_per_pread_im_budget
        PASS [   0.011s] (154/188) contextra-vector::integration pread_path_test::trunkierung_nach_dem_oeffnen_ist_ein_fehler_kein_sigbus
        PASS [   0.012s] (155/188) contextra-vector::integration proptest_distance_quantize::prop_cosine_self_distance_is_zero
        PASS [   0.010s] (156/188) contextra-vector::integration proptest_distance_quantize::prop_dimension_mismatch_returns_err
        PASS [   0.015s] (157/188) contextra-vector::integration proptest_distance_quantize::prop_euclidean_non_negative
        PASS [   0.012s] (158/188) contextra-vector::integration proptest_distance_quantize::prop_sq8_quantize_dequantize_roundtrip
        PASS [   0.010s] (159/188) contextra-vector::integration proptest_distance_quantize::test_compute_distance_with_extreme_values_no_panic
        PASS [   0.009s] (160/188) contextra-vector::integration proptest_distance_quantize::test_cosine_zero_vector_is_handled
        PASS [   0.010s] (161/188) contextra-vector::integration registration_gate::every_test_file_is_registered
        PASS [   0.011s] (162/188) contextra-vector::integration registration_gate::feature_gated_test_files_are_rejected
        FAIL [   0.013s] (163/188) contextra-vector::integration registration_gate::pub_fn_and_file_budget
  stdout ───

    running 1 test
    test registration_gate::pub_fn_and_file_budget ... FAILED

    failures:

    failures:
        registration_gate::pub_fn_and_file_budget

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 61 filtered out; finished in 0.00s

  stderr ───

    thread 'registration_gate::pub_fn_and_file_budget' panicked at crates/contextra-vector/tests/registration_gate.rs:99:5:
    src/ hat 126 pub fn (> 120)
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.034s] (164/188) contextra-vector::integration simd_numerical_audit::prop_simd_vs_f64_parity_random_vectors
        PASS [   0.010s] (165/188) contextra-vector::integration simd_numerical_audit::test_extreme_and_special_values
        PASS [   0.010s] (166/188) contextra-vector::integration simd_numerical_audit::test_simd_vs_scalar_vs_f64_all_metrics
        PASS [   0.010s] (167/188) contextra-vector::integration sq8_bias_calibration::test_sq8_bias_calibration_and_persistence
        PASS [   0.011s] (168/188) contextra-vector::integration sq8_error_bound_proptest::test_sq8_reconstruction_error_bound_proptest
        PASS [   0.092s] (169/188) contextra-vector::reader_writer calibrate_ef_publishes_certificate_and_holds_recall
        PASS [   0.010s] (170/188) contextra-vector::reader_writer covered_is_prefix_semantics
        PASS [   0.010s] (171/188) contextra-vector::reader_writer freeze_skips_g1_and_from_frozen_restores_without_rebuild
        PASS [   0.010s] (172/188) contextra-vector::reader_writer insert_returns_tail_full_at_limit
        PASS [   0.009s] (173/188) contextra-vector::reader_writer reader_and_writer_are_send_sync
        PASS [   0.108s] (174/188) contextra-vector::reader_writer readers_see_complete_published_prefix_under_concurrent_writes
        PASS [   0.009s] (175/188) contextra-vector::reader_writer recommended_ef_without_certificate_is_floor
        PASS [   0.010s] (176/188) contextra-vector::reader_writer search_rejects_invalid_requests_on_every_path
        PASS [   0.009s] (177/188) contextra-vector::reader_writer search_takes_shared_ref
        PASS [   0.214s] (178/188) contextra-vector::reader_writer standard_flat_schwelle_ist_ein_byte_budget
        PASS [   0.010s] (179/188) contextra-vector::reader_writer tail_limit_does_not_apply_below_flat_threshold
        PASS [   0.010s] (180/188) contextra-vector::reader_writer unpublished_inserts_are_invisible_to_readers
        PASS [   0.125s] (181/188) contextra-vector::recall_gate recall_fixture_flat_ge_095
        PASS [  11.144s] (182/188) contextra-vector::recall_gate recall_fixture_hnsw_and_after_20pct_delete_ge_095
        PASS [   0.417s] (183/188) contextra-vector::retire deletion_ghost_pointer_proptest
        PASS [   0.592s] (184/188) contextra-vector::retire facade_delete_does_not_rebuild_inline
        PASS [   0.606s] (185/188) contextra-vector::retire recall_after_20pct_delete_ge_095
        PASS [   1.201s] (186/188) contextra-vector::retire retire_deterministic_across_runs
        PASS [   0.608s] (187/188) contextra-vector::retire retire_never_blocks_for_rebuild
        PASS [   0.094s] (188/188) contextra-vector::retire unpublished_retire_does_not_change_reader_results
────────────
     Summary [ 179.842s] 188 tests run: 187 passed (1 slow), 1 failed, 1 skipped
        FAIL [   0.013s] (163/188) contextra-vector::integration registration_gate::pub_fn_and_file_budget
error: test run failed
```

## `stress__vector__t2n_3` - FAIL

188 Tests (t2n#3), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build]

```
        PASS [   0.010s] ( 14/188) contextra-vector hnsw::slot_table::tests::insert_get_remove_roundtrip
        PASS [   0.010s] ( 15/188) contextra-vector hnsw::slot_table::tests::far_slot_is_rejected_without_growth
        PASS [   0.012s] ( 16/188) contextra-vector hnsw::core_rebuild::tests::test_core_rebuild_no_direct_time_and_deterministic_with_same_seed
        PASS [   0.010s] ( 17/188) contextra-vector hnsw::slot_table::tests::remove_trims_trailing_holes
        PASS [   0.010s] ( 18/188) contextra-vector hnsw::sq8_bias::tests::test_sq8_bias_calibration
        PASS [   0.010s] ( 19/188) contextra-vector hnsw::tests::insert_nan_rejected
        PASS [   0.010s] ( 20/188) contextra-vector hnsw::tests::test_config_rejects_m_beyond_u8_layer_counts
        PASS [   0.012s] ( 21/188) contextra-vector hnsw::tests::test_delete
        PASS [   0.010s] ( 22/188) contextra-vector hnsw::tests::test_delete_then_insert_keeps_ram_idx_and_doc_id_consistent
        PASS [   0.010s] ( 23/188) contextra-vector hnsw::tests::test_far_slot_rejected_before_mutation
        PASS [   0.046s] ( 24/188) contextra-vector hnsw::tests::test_acorn_search_does_not_relock_while_writer_waits
        PASS [   0.051s] ( 25/188) contextra-vector hnsw::tests::test_adaptive_search_does_not_relock_nodes_while_writer_waits
        PASS [   0.011s] ( 26/188) contextra-vector hnsw::tests::test_hnsw_config_builder_and_validation
        PASS [   0.011s] ( 27/188) contextra-vector hnsw::tests::test_hnsw_rebuild_exponential_backoff_and_alarm
        PASS [   0.021s] ( 28/188) contextra-vector hnsw::tests::test_filtered_search_resolves_mmap_and_ram_candidates
        PASS [   0.011s] ( 29/188) contextra-vector hnsw::tests::test_hnsw_rebuild_metrics_duration
        PASS [   0.011s] ( 30/188) contextra-vector hnsw::tests::test_insert_and_search
        PASS [   0.011s] ( 31/188) contextra-vector hnsw::tests::test_insert_surfaces_arena_slot_mismatch_without_appending
        PASS [   0.024s] ( 32/188) contextra-vector hnsw::tests::test_hnsw_topology_and_search_determinism
        PASS [   0.010s] ( 33/188) contextra-vector hnsw::tests::test_invalid_config_error
        PASS [   0.022s] ( 34/188) contextra-vector hnsw::tests::test_insert_traversal_does_not_relock_while_writer_waits
        PASS [   0.010s] ( 35/188) contextra-vector hnsw::tests::test_try_new_invalid_config_fails_immediately
        PASS [   0.021s] ( 36/188) contextra-vector hnsw::tests::test_search_does_not_relock_mmap_while_writer_waits
        PASS [   0.010s] ( 37/188) contextra-vector persistence::cache::tests::budget_null_und_uebergrosse_bloecke_werden_nicht_gehalten
        PASS [   0.010s] ( 38/188) contextra-vector persistence::cache::tests::budget_wird_nie_ueberschritten
        PASS [   0.010s] ( 39/188) contextra-vector persistence::cache::tests::einmaliger_scan_verdraengt_heisse_bloecke_nicht
        PASS [   0.010s] ( 40/188) contextra-vector persistence::cache::tests::ghost_treffer_fuehrt_nach_main
        PASS [   0.010s] ( 41/188) contextra-vector persistence::cache::tests::ladefehler_wird_weitergereicht_und_nicht_gespeichert
        PASS [   0.010s] ( 42/188) contextra-vector persistence::tests::test_get_connections_rejects_absurd_length_field
        PASS [   0.010s] ( 43/188) contextra-vector persistence::tests::test_get_connections_rejects_out_of_bounds_offset
        PASS [   0.010s] ( 44/188) contextra-vector persistence::tests::test_get_vector_rejects_out_of_bounds_offset
        PASS [   0.010s] ( 45/188) contextra-vector persistence::tests::test_hnsw_header_roundtrip_and_errors
        PASS [   0.020s] ( 46/188) contextra-vector persistence::tests::test_mmap_index_boundary_checks
        PASS [   0.010s] ( 47/188) contextra-vector persistence::tests::test_mmap_index_error_paths
        PASS [   0.025s] ( 48/188) contextra-vector persistence::tests::test_mmap_save_load_search
        PASS [   0.010s] ( 49/188) contextra-vector persistence::tests::test_node_record_roundtrip_and_errors
        PASS [   0.010s] ( 50/188) contextra-vector persistence::tests::test_open_rejects_invalid_magic
        PASS [   0.010s] ( 51/188) contextra-vector persistence::tests::test_open_rejects_truncated_header
        PASS [   0.010s] ( 52/188) contextra-vector persistence::tests::test_open_rejects_unsupported_version
        PASS [   0.010s] ( 53/188) contextra-vector persistence::tests::test_v1_legacy_migration_load_degraded_fallback
        PASS [   0.041s] ( 54/188) contextra-vector persistence::tests::test_v2_save_load_roundtrip_preserves_per_dim_calibration
        PASS [   0.010s] ( 55/188) contextra-vector persistence::tests::test_verify_v3_trailer_rejects_corrupt_inputs
        PASS [   0.010s] ( 56/188) contextra-vector quantize::quantize_validation_tests::test_drift_ratio_accumulation_and_pure_calculate_vector_drift
        PASS [   0.010s] ( 57/188) contextra-vector quantize::quantize_validation_tests::test_sq8_theoretical_error_bound_property
        PASS [   0.010s] ( 58/188) contextra-vector quantize::quantize_validation_tests::test_try_train_with_infinity_returns_invalid_input
        PASS [   0.010s] ( 59/188) contextra-vector quantize::quantize_validation_tests::test_try_train_with_nan_returns_invalid_input
        PASS [   0.010s] ( 60/188) contextra-vector quantize::tests::test_asymmetric_symmetric_distance_metrics
        PASS [   0.010s] ( 61/188) contextra-vector quantize::tests::test_check_drift
        PASS [   0.010s] ( 62/188) contextra-vector quantize::tests::test_corrupted_quantizer_returns_err_no_panic
        PASS [   0.010s] ( 63/188) contextra-vector quantize::tests::test_dist_dimension_mismatch_returns_error
        PASS [   0.010s] ( 64/188) contextra-vector quantize::tests::test_per_dim_better_recall_than_global
        PASS [   0.010s] ( 65/188) contextra-vector quantize::tests::test_percentile_clipping_in_try_train
        PASS [   0.010s] ( 66/188) contextra-vector quantize::tests::test_percentile_clipping_outlier_recall_improvement
        PASS [   0.040s] ( 67/188) contextra-vector quantize::tests::test_prop_per_dim_mse_le_global_mse
        PASS [   0.010s] ( 68/188) contextra-vector quantize::tests::test_quantize_clamping_and_drift_counting
        PASS [   0.010s] ( 69/188) contextra-vector quantize::tests::test_quantize_dequantize_roundtrip
        PASS [   0.016s] ( 70/188) contextra-vector quantize::tests::test_quantized_search_no_panic
        PASS [   0.010s] ( 71/188) contextra-vector quantize::tests::test_quantizer_try_train_guards
        PASS [   0.010s] ( 72/188) contextra-vector quantize::tests::test_serde_roundtrip
        PASS [   0.010s] ( 73/188) contextra-vector quantize::tests::test_train_empty_batch
        PASS [   0.010s] ( 74/188) contextra-vector types::rng_golden_tests::layer_rng_folge_unveraendert
        PASS [   0.926s] ( 75/188) contextra-vector persistence::tests::lesepfade_sind_bitgleich
        PASS [   2.013s] ( 76/188) contextra-vector hnsw::tests::test_rebuild_cannot_renumber_nodes_during_search
        PASS [   2.621s] ( 77/188) contextra-vector hnsw::tests::filtered_sq8_recall_within_f32_minus_0005
        PASS [   0.011s] ( 78/188) contextra-vector::build_job build_abort_keeps_old_graph
        PASS [   0.058s] ( 79/188) contextra-vector::build_job build_job_deterministic_for_seed
        PASS [   0.012s] ( 80/188) contextra-vector::build_job build_job_publishes_without_blocking_insert
        PASS [   0.010s] ( 81/188) contextra-vector::build_job plan_build_triggers_on_half_tail
        PASS [   0.012s] ( 82/188) contextra-vector::build_job retire_during_build_is_applied_on_publish
        PASS [   0.013s] ( 83/188) contextra-vector::build_job stale_build_is_rejected
        PASS [   0.178s] ( 84/188) contextra-vector::compact_zeroize compact_into_keeps_all_vectors_beyond_tail_limit
        PASS [   0.010s] ( 85/188) contextra-vector::compact_zeroize compact_into_rejects_non_injective_mapping
        PASS [   0.012s] ( 86/188) contextra-vector::compact_zeroize compact_into_removes_all_copies
        PASS [   0.034s] ( 87/188) contextra-vector::compact_zeroize scanner_positive_control_hits
        PASS [   0.010s] ( 88/188) contextra-vector::concurrency_quantizer_test test_quantizer_concurrent_sharing
        PASS [   0.012s] ( 89/188) contextra-vector::differential_prop diff_reader_vs_naive_reference
        PASS [   0.064s] ( 90/188) contextra-vector::differential_prop prop_hits_subset_of_allowed_all_paths
        PASS [   0.068s] ( 91/188) contextra-vector::differential_prop t18_flat_to_hnsw_transition_under_load
        PASS [   0.033s] ( 92/188) contextra-vector::flat_alloc flat_search_zero_alloc_steady_state
        PASS [   1.289s] ( 93/188) contextra-vector::flat_recall filtered_1pct_recall
        PASS [   3.909s] ( 94/188) contextra-vector::acorn_filter acorn_path_used_above_threshold
        PASS [   0.112s] ( 95/188) contextra-vector::flat_recall flat_exact_recall_is_one
        PASS [   0.160s] ( 96/188) contextra-vector::flat_recall flat_recall_offset_unnormalized
        PASS [   0.046s] ( 97/188) contextra-vector::flat_recall restart_without_rebuild
        PASS [   0.010s] ( 98/188) contextra-vector::flat_recall search_does_not_copy_seq_log
        PASS [   0.010s] ( 99/188) contextra-vector::flat_recall tail_is_searched_before_hnsw_covers
        PASS [   0.259s] (100/188) contextra-vector::hnsw_alloc hnsw_search_zero_alloc_steady_state
        PASS [   3.938s] (101/188) contextra-vector::acorn_filter filtered_5pct_recall_ge_095
        PASS [   0.532s] (102/188) contextra-vector::flat_recall recall_after_20pct_delete_ge_095
        PASS [   3.295s] (103/188) contextra-vector::acorn_filter filtered_fallback_on_underfill_is_exact
        PASS [   0.010s] (104/188) contextra-vector::integration acorn_naive_recall::test_gamma_edge_budget_edge_cases
        PASS [   0.010s] (105/188) contextra-vector::integration acorn_naive_recall::test_gamma_edge_budget_monotonicity
        PASS [   0.010s] (106/188) contextra-vector::integration acorn_naive_recall::test_naive_reference_top_k_with_equality_predicate
        PASS [   0.010s] (107/188) contextra-vector::integration campaign_j41_vector::test_j41_docid_u128_truncation_oracle
        PASS [   0.010s] (108/188) contextra-vector::integration campaign_j41_vector::test_j41_neighbor_count_u8_truncation_oracle
        PASS [   0.060s] (109/188) contextra-vector::integration distance_determinism::test_cosine_determinism
        PASS [   0.062s] (110/188) contextra-vector::integration distance_determinism::test_dot_product_determinism
        PASS [   0.062s] (111/188) contextra-vector::integration distance_determinism::test_euclidean_determinism
        PASS [   0.010s] (112/188) contextra-vector::integration distance_determinism_test::test_distance_bit_determinism_repetitions
        PASS [   0.014s] (113/188) contextra-vector::integration durable_gate::raw_durability_calls_only_in_durable_rs
        PASS [   0.429s] (114/188) contextra-vector::integration finite_validation_edge_cases::bad_value_at_every_position_is_rejected
        PASS [   0.010s] (115/188) contextra-vector::integration finite_validation_edge_cases::clean_vectors_pass_for_all_lengths_and_alignments
        PASS [   0.011s] (116/188) contextra-vector::integration finite_validation_edge_cases::compute_distance_rejects_bad_input_in_either_argument
        PASS [   0.010s] (117/188) contextra-vector::integration finite_validation_edge_cases::empty_slice_is_valid
        PASS [   0.010s] (118/188) contextra-vector::integration finite_validation_edge_cases::error_text_is_unchanged
        PASS [   0.010s] (119/188) contextra-vector::integration golden_distance_oracle::test_bytes_kernel_equivalence_golden_table
        PASS [   0.010s] (120/188) contextra-vector::integration golden_distance_oracle::test_fault_and_edge_cases
        PASS [   0.010s] (121/188) contextra-vector::integration golden_distance_oracle::test_golden_table_values
        PASS [   0.010s] (122/188) contextra-vector::integration mmap_malformed_data_test::test_mmap_connection_len_overflow_returns_err
        PASS [   0.011s] (123/188) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_empty_file_returns_error
        PASS [   0.012s] (124/188) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_exact_file_sizes_no_panic
        PASS [   0.011s] (125/188) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_huge_node_count_no_panic
        PASS [   0.010s] (126/188) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_truncated_file_returns_error
        PASS [   0.011s] (127/188) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_wrong_magic_returns_error
        PASS [   0.010s] (128/188) contextra-vector::integration mmap_malformed_data_test::test_try_from_bytes_empty_slice_returns_error
        PASS [   0.010s] (129/188) contextra-vector::integration mmap_malformed_data_test::test_try_from_bytes_truncated_header_returns_error
        PASS [   0.010s] (130/188) contextra-vector::integration mmap_malformed_data_test::test_try_from_bytes_wrong_magic_returns_error
        PASS [   0.011s] (131/188) contextra-vector::integration mmap_malformed_data_test::test_try_from_bytes_wrong_version_returns_error
        PASS [   0.011s] (132/188) contextra-vector::integration mmap_open_mode_test::calibration_beyond_payload_is_section_bounds
        PASS [   0.011s] (133/188) contextra-vector::integration mmap_open_mode_test::connections_before_node_region_end_is_offset_order
        PASS [   0.011s] (134/188) contextra-vector::integration mmap_open_mode_test::fast_skips_full_checksum_full_and_verify_integrity_detect_it
        PASS [   0.011s] (135/188) contextra-vector::integration mmap_open_mode_test::fast_still_detects_missing_trailer
        PASS [   0.011s] (136/188) contextra-vector::integration mmap_open_mode_test::node_region_beyond_payload_is_section_bounds
        PASS [   0.012s] (137/188) contextra-vector::integration mmap_open_mode_test::nodes_offset_inside_header_is_header_size
        PASS [   0.011s] (138/188) contextra-vector::integration mmap_open_mode_test::v2_pre_bias_layout_does_not_read_node_bytes_as_bias
        PASS [   0.011s] (139/188) contextra-vector::integration mmap_open_mode_test::v3_file_shorter_than_its_header_is_truncated_header
        PASS [   0.011s] (140/188) contextra-vector::integration mmap_open_mode_test::valid_v4_opens_in_both_modes
        PASS [   0.010s] (141/188) contextra-vector::integration nan_validation_test::test_nan_infinity_strict_rejection
        PASS [   0.011s] (142/188) contextra-vector::integration overflow_guard::cosine_lehnt_nullvektor_ab
        PASS [   0.010s] (143/188) contextra-vector::integration overflow_guard::failed_overwrite_leaves_slot_unchanged
        PASS [   0.014s] (144/188) contextra-vector::integration overflow_guard::insert_rejects_overflowing_values
        PASS [   0.096s] (145/188) contextra-vector::integration overflow_guard::prop_accepted_vectors_yield_finite_distances
        PASS [   0.029s] (146/188) contextra-vector::integration overflow_guard::query_rejects_overflowing_values_flat_and_graph
        PASS [   0.010s] (147/188) contextra-vector::integration overflow_guard::rejected_first_insert_does_not_fix_dimension
        PASS [   0.013s] (148/188) contextra-vector::integration pread_path_test::entfernte_datei_bleibt_ueber_den_deskriptor_lesbar
        PASS [   0.012s] (149/188) contextra-vector::integration pread_path_test::kleines_budget_wird_eingehalten
        PASS [   0.012s] (150/188) contextra-vector::integration pread_path_test::standard_open_liest_per_pread_im_budget
        PASS [   0.012s] (151/188) contextra-vector::integration pread_path_test::trunkierung_nach_dem_oeffnen_ist_ein_fehler_kein_sigbus
        PASS [   0.013s] (152/188) contextra-vector::integration proptest_distance_quantize::prop_cosine_self_distance_is_zero
        PASS [   0.011s] (153/188) contextra-vector::integration proptest_distance_quantize::prop_dimension_mismatch_returns_err
        PASS [   0.016s] (154/188) contextra-vector::integration proptest_distance_quantize::prop_euclidean_non_negative
        PASS [   0.013s] (155/188) contextra-vector::integration proptest_distance_quantize::prop_sq8_quantize_dequantize_roundtrip
        PASS [   0.010s] (156/188) contextra-vector::integration proptest_distance_quantize::test_compute_distance_with_extreme_values_no_panic
        PASS [   0.010s] (157/188) contextra-vector::integration proptest_distance_quantize::test_cosine_zero_vector_is_handled
        PASS [   0.010s] (158/188) contextra-vector::integration registration_gate::every_test_file_is_registered
        PASS [   0.011s] (159/188) contextra-vector::integration registration_gate::feature_gated_test_files_are_rejected
        FAIL [   0.014s] (160/188) contextra-vector::integration registration_gate::pub_fn_and_file_budget
  stdout ───

    running 1 test
    test registration_gate::pub_fn_and_file_budget ... FAILED

    failures:

    failures:
        registration_gate::pub_fn_and_file_budget

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 61 filtered out; finished in 0.00s

  stderr ───

    thread 'registration_gate::pub_fn_and_file_budget' panicked at crates/contextra-vector/tests/registration_gate.rs:99:5:
    src/ hat 126 pub fn (> 120)
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.035s] (161/188) contextra-vector::integration simd_numerical_audit::prop_simd_vs_f64_parity_random_vectors
        PASS [   0.010s] (162/188) contextra-vector::integration simd_numerical_audit::test_extreme_and_special_values
        PASS [   0.011s] (163/188) contextra-vector::integration simd_numerical_audit::test_simd_vs_scalar_vs_f64_all_metrics
        PASS [   0.011s] (164/188) contextra-vector::integration sq8_bias_calibration::test_sq8_bias_calibration_and_persistence
        PASS [   0.011s] (165/188) contextra-vector::integration sq8_error_bound_proptest::test_sq8_reconstruction_error_bound_proptest
        PASS [   0.095s] (166/188) contextra-vector::reader_writer calibrate_ef_publishes_certificate_and_holds_recall
        PASS [   0.011s] (167/188) contextra-vector::reader_writer covered_is_prefix_semantics
        PASS [   0.010s] (168/188) contextra-vector::reader_writer freeze_skips_g1_and_from_frozen_restores_without_rebuild
        PASS [   0.010s] (169/188) contextra-vector::reader_writer insert_returns_tail_full_at_limit
        PASS [   0.010s] (170/188) contextra-vector::reader_writer reader_and_writer_are_send_sync
        PASS [   0.129s] (171/188) contextra-vector::reader_writer readers_see_complete_published_prefix_under_concurrent_writes
        PASS [   0.010s] (172/188) contextra-vector::reader_writer recommended_ef_without_certificate_is_floor
        PASS [   0.010s] (173/188) contextra-vector::reader_writer search_rejects_invalid_requests_on_every_path
        PASS [   0.012s] (174/188) contextra-vector::reader_writer search_takes_shared_ref
        PASS [   0.215s] (175/188) contextra-vector::reader_writer standard_flat_schwelle_ist_ein_byte_budget
        PASS [   0.010s] (176/188) contextra-vector::reader_writer tail_limit_does_not_apply_below_flat_threshold
        PASS [   0.010s] (177/188) contextra-vector::reader_writer unpublished_inserts_are_invisible_to_readers
        PASS [   0.128s] (178/188) contextra-vector::recall_gate recall_fixture_flat_ge_095
        PASS [   3.080s] (179/188) contextra-vector::hnsw_recall_probe ef_below_two_k_is_raised_to_two_k
        PASS [   0.447s] (180/188) contextra-vector::retire deletion_ghost_pointer_proptest
        PASS [   0.607s] (181/188) contextra-vector::retire facade_delete_does_not_rebuild_inline
        PASS [   0.627s] (182/188) contextra-vector::retire recall_after_20pct_delete_ge_095
        PASS [   1.238s] (183/188) contextra-vector::retire retire_deterministic_across_runs
        PASS [   0.629s] (184/188) contextra-vector::retire retire_never_blocks_for_rebuild
        PASS [   0.096s] (185/188) contextra-vector::retire unpublished_retire_does_not_change_reader_results
        PASS [  14.520s] (186/188) contextra-vector::hnsw_recall_probe d43_recall_clustered_10k_ef64
        PASS [  12.134s] (187/188) contextra-vector::recall_gate recall_fixture_hnsw_and_after_20pct_delete_ge_095
        SLOW [> 60.000s] (───────) contextra-vector::hnsw_recall_probe recall_30k_random_at_recommended_ef
        SLOW [>120.000s] (───────) contextra-vector::hnsw_recall_probe recall_30k_random_at_recommended_ef
        PASS [ 127.110s] (188/188) contextra-vector::hnsw_recall_probe recall_30k_random_at_recommended_ef
────────────
     Summary [ 132.247s] 188 tests run: 187 passed (1 slow), 1 failed, 1 skipped
        FAIL [   0.014s] (160/188) contextra-vector::integration registration_gate::pub_fn_and_file_budget
error: test run failed
```

## `stress__vector__par_4` - FAIL

188 Tests (par#4), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build]

```
        PASS [   0.014s] ( 14/188) contextra-vector hnsw::core_rebuild::tests::test_core_rebuild_last_rebuild_nanos_field_backoff
        PASS [   0.014s] ( 15/188) contextra-vector hnsw::arena::tests::test_update_backlink_out_of_bounds_returns_err
        PASS [   0.016s] ( 16/188) contextra-vector hnsw::core_rebuild::tests::test_core_rebuild_no_direct_time_and_deterministic_with_same_seed
        PASS [   0.014s] ( 17/188) contextra-vector hnsw::sq8_bias::tests::test_sq8_bias_calibration
        PASS [   0.014s] ( 18/188) contextra-vector hnsw::slot_table::tests::remove_trims_trailing_holes
        PASS [   0.014s] ( 19/188) contextra-vector hnsw::tests::insert_nan_rejected
        PASS [   0.014s] ( 20/188) contextra-vector hnsw::tests::test_config_rejects_m_beyond_u8_layer_counts
        PASS [   0.013s] ( 21/188) contextra-vector hnsw::tests::test_delete
        PASS [   0.012s] ( 22/188) contextra-vector hnsw::tests::test_far_slot_rejected_before_mutation
        PASS [   0.010s] ( 23/188) contextra-vector hnsw::tests::test_hnsw_rebuild_exponential_backoff_and_alarm
        PASS [   0.012s] ( 24/188) contextra-vector hnsw::tests::test_hnsw_config_builder_and_validation
        PASS [   0.012s] ( 25/188) contextra-vector hnsw::tests::test_delete_then_insert_keeps_ram_idx_and_doc_id_consistent
        PASS [   0.031s] ( 26/188) contextra-vector hnsw::tests::test_adaptive_search_does_not_relock_nodes_while_writer_waits
        PASS [   0.032s] ( 27/188) contextra-vector hnsw::tests::test_acorn_search_does_not_relock_while_writer_waits
        PASS [   0.013s] ( 28/188) contextra-vector hnsw::tests::test_insert_surfaces_arena_slot_mismatch_without_appending
        PASS [   0.014s] ( 29/188) contextra-vector hnsw::tests::test_hnsw_rebuild_metrics_duration
        PASS [   0.014s] ( 30/188) contextra-vector hnsw::tests::test_insert_and_search
        PASS [   0.026s] ( 31/188) contextra-vector hnsw::tests::test_filtered_search_resolves_mmap_and_ram_candidates
        PASS [   0.014s] ( 32/188) contextra-vector hnsw::tests::test_invalid_config_error
        PASS [   0.013s] ( 33/188) contextra-vector persistence::cache::tests::budget_null_und_uebergrosse_bloecke_werden_nicht_gehalten
        PASS [   0.013s] ( 34/188) contextra-vector hnsw::tests::test_try_new_invalid_config_fails_immediately
        PASS [   0.030s] ( 35/188) contextra-vector hnsw::tests::test_hnsw_topology_and_search_determinism
        PASS [   0.024s] ( 36/188) contextra-vector hnsw::tests::test_insert_traversal_does_not_relock_while_writer_waits
        PASS [   0.015s] ( 37/188) contextra-vector persistence::cache::tests::budget_wird_nie_ueberschritten
        PASS [   0.011s] ( 38/188) contextra-vector persistence::cache::tests::einmaliger_scan_verdraengt_heisse_bloecke_nicht
        PASS [   0.011s] ( 39/188) contextra-vector persistence::cache::tests::ghost_treffer_fuehrt_nach_main
        PASS [   0.012s] ( 40/188) contextra-vector persistence::cache::tests::ladefehler_wird_weitergereicht_und_nicht_gespeichert
        PASS [   0.029s] ( 41/188) contextra-vector hnsw::tests::test_search_does_not_relock_mmap_while_writer_waits
        PASS [   0.013s] ( 42/188) contextra-vector persistence::tests::test_get_connections_rejects_absurd_length_field
        PASS [   0.013s] ( 43/188) contextra-vector persistence::tests::test_get_connections_rejects_out_of_bounds_offset
        PASS [   0.013s] ( 44/188) contextra-vector persistence::tests::test_get_vector_rejects_out_of_bounds_offset
        PASS [   0.012s] ( 45/188) contextra-vector persistence::tests::test_hnsw_header_roundtrip_and_errors
        PASS [   0.013s] ( 46/188) contextra-vector persistence::tests::test_mmap_index_error_paths
        PASS [   0.012s] ( 47/188) contextra-vector persistence::tests::test_node_record_roundtrip_and_errors
        PASS [   0.022s] ( 48/188) contextra-vector persistence::tests::test_mmap_index_boundary_checks
        PASS [   0.012s] ( 49/188) contextra-vector persistence::tests::test_open_rejects_invalid_magic
        PASS [   0.013s] ( 50/188) contextra-vector persistence::tests::test_open_rejects_truncated_header
        PASS [   0.012s] ( 51/188) contextra-vector persistence::tests::test_open_rejects_unsupported_version
        PASS [   0.013s] ( 52/188) contextra-vector persistence::tests::test_v1_legacy_migration_load_degraded_fallback
        PASS [   0.029s] ( 53/188) contextra-vector persistence::tests::test_mmap_save_load_search
        PASS [   0.011s] ( 54/188) contextra-vector persistence::tests::test_verify_v3_trailer_rejects_corrupt_inputs
        PASS [   0.011s] ( 55/188) contextra-vector quantize::quantize_validation_tests::test_drift_ratio_accumulation_and_pure_calculate_vector_drift
        PASS [   0.013s] ( 56/188) contextra-vector quantize::quantize_validation_tests::test_sq8_theoretical_error_bound_property
        PASS [   0.013s] ( 57/188) contextra-vector quantize::quantize_validation_tests::test_try_train_with_infinity_returns_invalid_input
        PASS [   0.013s] ( 58/188) contextra-vector quantize::quantize_validation_tests::test_try_train_with_nan_returns_invalid_input
        PASS [   0.013s] ( 59/188) contextra-vector quantize::tests::test_asymmetric_symmetric_distance_metrics
        PASS [   0.013s] ( 60/188) contextra-vector quantize::tests::test_check_drift
        PASS [   0.013s] ( 61/188) contextra-vector quantize::tests::test_corrupted_quantizer_returns_err_no_panic
        PASS [   0.013s] ( 62/188) contextra-vector quantize::tests::test_dist_dimension_mismatch_returns_error
        PASS [   0.014s] ( 63/188) contextra-vector quantize::tests::test_per_dim_better_recall_than_global
        PASS [   0.013s] ( 64/188) contextra-vector quantize::tests::test_percentile_clipping_in_try_train
        PASS [   0.053s] ( 65/188) contextra-vector persistence::tests::test_v2_save_load_roundtrip_preserves_per_dim_calibration
        PASS [   0.013s] ( 66/188) contextra-vector quantize::tests::test_percentile_clipping_outlier_recall_improvement
        PASS [   0.012s] ( 67/188) contextra-vector quantize::tests::test_quantize_clamping_and_drift_counting
        PASS [   0.011s] ( 68/188) contextra-vector quantize::tests::test_quantizer_try_train_guards
        PASS [   0.013s] ( 69/188) contextra-vector quantize::tests::test_quantize_dequantize_roundtrip
        PASS [   0.012s] ( 70/188) contextra-vector quantize::tests::test_serde_roundtrip
        PASS [   0.021s] ( 71/188) contextra-vector quantize::tests::test_quantized_search_no_panic
        PASS [   0.011s] ( 72/188) contextra-vector types::rng_golden_tests::layer_rng_folge_unveraendert
        PASS [   0.011s] ( 73/188) contextra-vector quantize::tests::test_train_empty_batch
        PASS [   0.014s] ( 74/188) contextra-vector::build_job build_abort_keeps_old_graph
        PASS [   0.054s] ( 75/188) contextra-vector quantize::tests::test_prop_per_dim_mse_le_global_mse
        PASS [   0.013s] ( 76/188) contextra-vector::build_job build_job_publishes_without_blocking_insert
        PASS [   0.012s] ( 77/188) contextra-vector::build_job plan_build_triggers_on_half_tail
        PASS [   0.014s] ( 78/188) contextra-vector::build_job retire_during_build_is_applied_on_publish
        PASS [   0.014s] ( 79/188) contextra-vector::build_job stale_build_is_rejected
        PASS [   0.082s] ( 80/188) contextra-vector::build_job build_job_deterministic_for_seed
        PASS [   0.012s] ( 81/188) contextra-vector::compact_zeroize compact_into_rejects_non_injective_mapping
        PASS [   0.016s] ( 82/188) contextra-vector::compact_zeroize compact_into_removes_all_copies
        PASS [   0.020s] ( 83/188) contextra-vector::compact_zeroize scanner_positive_control_hits
        PASS [   0.011s] ( 84/188) contextra-vector::concurrency_quantizer_test test_quantizer_concurrent_sharing
        PASS [   0.014s] ( 85/188) contextra-vector::differential_prop diff_reader_vs_naive_reference
        PASS [   0.078s] ( 86/188) contextra-vector::differential_prop prop_hits_subset_of_allowed_all_paths
        PASS [   0.241s] ( 87/188) contextra-vector::compact_zeroize compact_into_keeps_all_vectors_beyond_tail_limit
        PASS [   0.085s] ( 88/188) contextra-vector::differential_prop t18_flat_to_hnsw_transition_under_load
        PASS [   0.049s] ( 89/188) contextra-vector::flat_alloc flat_search_zero_alloc_steady_state
        PASS [   0.152s] ( 90/188) contextra-vector::flat_recall flat_exact_recall_is_one
        PASS [   0.226s] ( 91/188) contextra-vector::flat_recall flat_recall_offset_unnormalized
        PASS [   1.157s] ( 92/188) contextra-vector persistence::tests::lesepfade_sind_bitgleich
        PASS [   0.049s] ( 93/188) contextra-vector::flat_recall restart_without_rebuild
        PASS [   0.012s] ( 94/188) contextra-vector::flat_recall search_does_not_copy_seq_log
        PASS [   0.014s] ( 95/188) contextra-vector::flat_recall tail_is_searched_before_hnsw_covers
        PASS [   0.381s] ( 96/188) contextra-vector::hnsw_alloc hnsw_search_zero_alloc_steady_state
        PASS [   0.797s] ( 97/188) contextra-vector::flat_recall recall_after_20pct_delete_ge_095
        PASS [   2.016s] ( 98/188) contextra-vector hnsw::tests::test_rebuild_cannot_renumber_nodes_during_search
        PASS [   1.836s] ( 99/188) contextra-vector::flat_recall filtered_1pct_recall
        PASS [   0.013s] (100/188) contextra-vector::integration acorn_naive_recall::test_gamma_edge_budget_edge_cases
        PASS [   0.013s] (101/188) contextra-vector::integration acorn_naive_recall::test_gamma_edge_budget_monotonicity
        PASS [   0.014s] (102/188) contextra-vector::integration acorn_naive_recall::test_naive_reference_top_k_with_equality_predicate
        PASS [   0.014s] (103/188) contextra-vector::integration campaign_j41_vector::test_j41_docid_u128_truncation_oracle
        PASS [   0.013s] (104/188) contextra-vector::integration campaign_j41_vector::test_j41_neighbor_count_u8_truncation_oracle
        PASS [   0.087s] (105/188) contextra-vector::integration distance_determinism::test_cosine_determinism
        PASS [   0.085s] (106/188) contextra-vector::integration distance_determinism::test_dot_product_determinism
        PASS [   0.084s] (107/188) contextra-vector::integration distance_determinism::test_euclidean_determinism
        PASS [   0.014s] (108/188) contextra-vector::integration distance_determinism_test::test_distance_bit_determinism_repetitions
        PASS [   0.019s] (109/188) contextra-vector::integration durable_gate::raw_durability_calls_only_in_durable_rs
        PASS [   0.475s] (110/188) contextra-vector::integration finite_validation_edge_cases::bad_value_at_every_position_is_rejected
        PASS [   0.014s] (111/188) contextra-vector::integration finite_validation_edge_cases::clean_vectors_pass_for_all_lengths_and_alignments
        PASS [   0.014s] (112/188) contextra-vector::integration finite_validation_edge_cases::compute_distance_rejects_bad_input_in_either_argument
        PASS [   0.013s] (113/188) contextra-vector::integration finite_validation_edge_cases::empty_slice_is_valid
        PASS [   0.013s] (114/188) contextra-vector::integration finite_validation_edge_cases::error_text_is_unchanged
        PASS [   0.014s] (115/188) contextra-vector::integration golden_distance_oracle::test_bytes_kernel_equivalence_golden_table
        PASS [   0.013s] (116/188) contextra-vector::integration golden_distance_oracle::test_fault_and_edge_cases
        PASS [   0.015s] (117/188) contextra-vector::integration golden_distance_oracle::test_golden_table_values
        PASS [   0.014s] (118/188) contextra-vector::integration mmap_malformed_data_test::test_mmap_connection_len_overflow_returns_err
        PASS [   0.019s] (119/188) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_empty_file_returns_error
        PASS [   0.015s] (120/188) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_exact_file_sizes_no_panic
        PASS [   0.027s] (121/188) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_huge_node_count_no_panic
        PASS [   0.014s] (122/188) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_truncated_file_returns_error
        PASS [   0.015s] (123/188) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_wrong_magic_returns_error
        PASS [   0.013s] (124/188) contextra-vector::integration mmap_malformed_data_test::test_try_from_bytes_empty_slice_returns_error
        PASS [   0.014s] (125/188) contextra-vector::integration mmap_malformed_data_test::test_try_from_bytes_truncated_header_returns_error
        PASS [   0.013s] (126/188) contextra-vector::integration mmap_malformed_data_test::test_try_from_bytes_wrong_magic_returns_error
        PASS [   0.015s] (127/188) contextra-vector::integration mmap_malformed_data_test::test_try_from_bytes_wrong_version_returns_error
        PASS [   0.014s] (128/188) contextra-vector::integration mmap_open_mode_test::calibration_beyond_payload_is_section_bounds
        PASS [   0.014s] (129/188) contextra-vector::integration mmap_open_mode_test::connections_before_node_region_end_is_offset_order
        PASS [   0.015s] (130/188) contextra-vector::integration mmap_open_mode_test::fast_skips_full_checksum_full_and_verify_integrity_detect_it
        PASS [   0.014s] (131/188) contextra-vector::integration mmap_open_mode_test::fast_still_detects_missing_trailer
        PASS [   0.014s] (132/188) contextra-vector::integration mmap_open_mode_test::node_region_beyond_payload_is_section_bounds
        PASS [   0.014s] (133/188) contextra-vector::integration mmap_open_mode_test::nodes_offset_inside_header_is_header_size
        PASS [   0.014s] (134/188) contextra-vector::integration mmap_open_mode_test::v2_pre_bias_layout_does_not_read_node_bytes_as_bias
        PASS [   0.017s] (135/188) contextra-vector::integration mmap_open_mode_test::v3_file_shorter_than_its_header_is_truncated_header
        PASS [   0.014s] (136/188) contextra-vector::integration mmap_open_mode_test::valid_v4_opens_in_both_modes
        PASS [   0.013s] (137/188) contextra-vector::integration nan_validation_test::test_nan_infinity_strict_rejection
        PASS [   0.014s] (138/188) contextra-vector::integration overflow_guard::cosine_lehnt_nullvektor_ab
        PASS [   0.014s] (139/188) contextra-vector::integration overflow_guard::failed_overwrite_leaves_slot_unchanged
        PASS [   0.014s] (140/188) contextra-vector::integration overflow_guard::insert_rejects_overflowing_values
        PASS [   0.135s] (141/188) contextra-vector::integration overflow_guard::prop_accepted_vectors_yield_finite_distances
        PASS [   0.044s] (142/188) contextra-vector::integration overflow_guard::query_rejects_overflowing_values_flat_and_graph
        PASS [   0.014s] (143/188) contextra-vector::integration overflow_guard::rejected_first_insert_does_not_fix_dimension
        PASS [   0.016s] (144/188) contextra-vector::integration pread_path_test::entfernte_datei_bleibt_ueber_den_deskriptor_lesbar
        PASS [   0.016s] (145/188) contextra-vector::integration pread_path_test::kleines_budget_wird_eingehalten
        PASS [   0.015s] (146/188) contextra-vector::integration pread_path_test::standard_open_liest_per_pread_im_budget
        PASS [   0.015s] (147/188) contextra-vector::integration pread_path_test::trunkierung_nach_dem_oeffnen_ist_ein_fehler_kein_sigbus
        PASS [   0.018s] (148/188) contextra-vector::integration proptest_distance_quantize::prop_cosine_self_distance_is_zero
        PASS [   0.014s] (149/188) contextra-vector::integration proptest_distance_quantize::prop_dimension_mismatch_returns_err
        PASS [   0.022s] (150/188) contextra-vector::integration proptest_distance_quantize::prop_euclidean_non_negative
        PASS [   0.017s] (151/188) contextra-vector::integration proptest_distance_quantize::prop_sq8_quantize_dequantize_roundtrip
        PASS [   0.013s] (152/188) contextra-vector::integration proptest_distance_quantize::test_compute_distance_with_extreme_values_no_panic
        PASS [   0.013s] (153/188) contextra-vector::integration proptest_distance_quantize::test_cosine_zero_vector_is_handled
        PASS [   0.013s] (154/188) contextra-vector::integration registration_gate::every_test_file_is_registered
        PASS [   0.014s] (155/188) contextra-vector::integration registration_gate::feature_gated_test_files_are_rejected
        PASS [   4.005s] (156/188) contextra-vector hnsw::tests::filtered_sq8_recall_within_f32_minus_0005
        FAIL [   0.018s] (157/188) contextra-vector::integration registration_gate::pub_fn_and_file_budget
  stdout ───

    running 1 test
    test registration_gate::pub_fn_and_file_budget ... FAILED

    failures:

    failures:
        registration_gate::pub_fn_and_file_budget

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 61 filtered out; finished in 0.01s

  stderr ───

    thread 'registration_gate::pub_fn_and_file_budget' panicked at crates/contextra-vector/tests/registration_gate.rs:99:5:
    src/ hat 126 pub fn (> 120)
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.014s] (158/188) contextra-vector::integration simd_numerical_audit::test_extreme_and_special_values
        PASS [   0.014s] (159/188) contextra-vector::integration simd_numerical_audit::test_simd_vs_scalar_vs_f64_all_metrics
        PASS [   0.047s] (160/188) contextra-vector::integration simd_numerical_audit::prop_simd_vs_f64_parity_random_vectors
        PASS [   0.013s] (161/188) contextra-vector::integration sq8_bias_calibration::test_sq8_bias_calibration_and_persistence
        PASS [   0.014s] (162/188) contextra-vector::integration sq8_error_bound_proptest::test_sq8_reconstruction_error_bound_proptest
        PASS [   0.013s] (163/188) contextra-vector::reader_writer covered_is_prefix_semantics
        PASS [   0.013s] (164/188) contextra-vector::reader_writer freeze_skips_g1_and_from_frozen_restores_without_rebuild
        PASS [   0.013s] (165/188) contextra-vector::reader_writer insert_returns_tail_full_at_limit
        PASS [   0.013s] (166/188) contextra-vector::reader_writer reader_and_writer_are_send_sync
        PASS [   0.099s] (167/188) contextra-vector::reader_writer readers_see_complete_published_prefix_under_concurrent_writes
        PASS [   0.014s] (168/188) contextra-vector::reader_writer recommended_ef_without_certificate_is_floor
        PASS [   0.013s] (169/188) contextra-vector::reader_writer search_rejects_invalid_requests_on_every_path
        PASS [   0.014s] (170/188) contextra-vector::reader_writer search_takes_shared_ref
        PASS [   0.210s] (171/188) contextra-vector::reader_writer calibrate_ef_publishes_certificate_and_holds_recall
        PASS [   0.014s] (172/188) contextra-vector::reader_writer tail_limit_does_not_apply_below_flat_threshold
        PASS [   0.017s] (173/188) contextra-vector::reader_writer unpublished_inserts_are_invisible_to_readers
        PASS [   0.211s] (174/188) contextra-vector::recall_gate recall_fixture_flat_ge_095
        PASS [   0.311s] (175/188) contextra-vector::reader_writer standard_flat_schwelle_ist_ein_byte_budget
        PASS [   4.932s] (176/188) contextra-vector::acorn_filter filtered_fallback_on_underfill_is_exact
        PASS [   0.663s] (177/188) contextra-vector::retire deletion_ghost_pointer_proptest
        PASS [   0.949s] (178/188) contextra-vector::retire facade_delete_does_not_rebuild_inline
        PASS [   0.957s] (179/188) contextra-vector::retire recall_after_20pct_delete_ge_095
        PASS [   6.058s] (180/188) contextra-vector::acorn_filter filtered_5pct_recall_ge_095
        PASS [   4.646s] (181/188) contextra-vector::hnsw_recall_probe ef_below_two_k_is_raised_to_two_k
        PASS [   0.151s] (182/188) contextra-vector::retire unpublished_retire_does_not_change_reader_results
        PASS [   6.242s] (183/188) contextra-vector::acorn_filter acorn_path_used_above_threshold
        PASS [   0.780s] (184/188) contextra-vector::retire retire_never_blocks_for_rebuild
        PASS [   1.498s] (185/188) contextra-vector::retire retire_deterministic_across_runs
        PASS [  12.937s] (186/188) contextra-vector::recall_gate recall_fixture_hnsw_and_after_20pct_delete_ge_095
        PASS [  16.261s] (187/188) contextra-vector::hnsw_recall_probe d43_recall_clustered_10k_ef64
        SLOW [> 60.000s] (───────) contextra-vector::hnsw_recall_probe recall_30k_random_at_recommended_ef
        SLOW [>120.000s] (───────) contextra-vector::hnsw_recall_probe recall_30k_random_at_recommended_ef
        PASS [ 128.739s] (188/188) contextra-vector::hnsw_recall_probe recall_30k_random_at_recommended_ef
────────────
     Summary [ 130.826s] 188 tests run: 187 passed (1 slow), 1 failed, 1 skipped
        FAIL [   0.018s] (157/188) contextra-vector::integration registration_gate::pub_fn_and_file_budget
error: test run failed
```

## `stress__vector__t1_5` - FAIL

188 Tests (t1#5), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build]

```
        PASS [   0.010s] ( 14/188) contextra-vector hnsw::slot_table::tests::far_slot_is_rejected_without_growth
        PASS [   0.010s] ( 15/188) contextra-vector hnsw::slot_table::tests::insert_get_remove_roundtrip
        PASS [   0.010s] ( 16/188) contextra-vector hnsw::slot_table::tests::iter_is_sorted_by_slot
        PASS [   0.010s] ( 17/188) contextra-vector hnsw::slot_table::tests::remove_trims_trailing_holes
        PASS [   0.010s] ( 18/188) contextra-vector hnsw::sq8_bias::tests::test_sq8_bias_calibration
        PASS [   2.528s] ( 19/188) contextra-vector hnsw::tests::filtered_sq8_recall_within_f32_minus_0005
        PASS [   0.010s] ( 20/188) contextra-vector hnsw::tests::insert_nan_rejected
        PASS [   0.029s] ( 21/188) contextra-vector hnsw::tests::test_acorn_search_does_not_relock_while_writer_waits
        PASS [   0.021s] ( 22/188) contextra-vector hnsw::tests::test_adaptive_search_does_not_relock_nodes_while_writer_waits
        PASS [   0.010s] ( 23/188) contextra-vector hnsw::tests::test_config_rejects_m_beyond_u8_layer_counts
        PASS [   0.010s] ( 24/188) contextra-vector hnsw::tests::test_delete
        PASS [   0.010s] ( 25/188) contextra-vector hnsw::tests::test_delete_then_insert_keeps_ram_idx_and_doc_id_consistent
        PASS [   0.010s] ( 26/188) contextra-vector hnsw::tests::test_far_slot_rejected_before_mutation
        PASS [   0.020s] ( 27/188) contextra-vector hnsw::tests::test_filtered_search_resolves_mmap_and_ram_candidates
        PASS [   0.010s] ( 28/188) contextra-vector hnsw::tests::test_hnsw_config_builder_and_validation
        PASS [   0.010s] ( 29/188) contextra-vector hnsw::tests::test_hnsw_rebuild_exponential_backoff_and_alarm
        PASS [   0.010s] ( 30/188) contextra-vector hnsw::tests::test_hnsw_rebuild_metrics_duration
        PASS [   0.022s] ( 31/188) contextra-vector hnsw::tests::test_hnsw_topology_and_search_determinism
        PASS [   0.010s] ( 32/188) contextra-vector hnsw::tests::test_insert_and_search
        PASS [   0.010s] ( 33/188) contextra-vector hnsw::tests::test_insert_surfaces_arena_slot_mismatch_without_appending
        PASS [   0.021s] ( 34/188) contextra-vector hnsw::tests::test_insert_traversal_does_not_relock_while_writer_waits
        PASS [   0.010s] ( 35/188) contextra-vector hnsw::tests::test_invalid_config_error
        PASS [   2.013s] ( 36/188) contextra-vector hnsw::tests::test_rebuild_cannot_renumber_nodes_during_search
        PASS [   0.036s] ( 37/188) contextra-vector hnsw::tests::test_search_does_not_relock_mmap_while_writer_waits
        PASS [   0.010s] ( 38/188) contextra-vector hnsw::tests::test_try_new_invalid_config_fails_immediately
        PASS [   0.010s] ( 39/188) contextra-vector persistence::cache::tests::budget_null_und_uebergrosse_bloecke_werden_nicht_gehalten
        PASS [   0.010s] ( 40/188) contextra-vector persistence::cache::tests::budget_wird_nie_ueberschritten
        PASS [   0.010s] ( 41/188) contextra-vector persistence::cache::tests::einmaliger_scan_verdraengt_heisse_bloecke_nicht
        PASS [   0.010s] ( 42/188) contextra-vector persistence::cache::tests::ghost_treffer_fuehrt_nach_main
        PASS [   0.010s] ( 43/188) contextra-vector persistence::cache::tests::ladefehler_wird_weitergereicht_und_nicht_gespeichert
        PASS [   0.809s] ( 44/188) contextra-vector persistence::tests::lesepfade_sind_bitgleich
        PASS [   0.010s] ( 45/188) contextra-vector persistence::tests::test_get_connections_rejects_absurd_length_field
        PASS [   0.011s] ( 46/188) contextra-vector persistence::tests::test_get_connections_rejects_out_of_bounds_offset
        PASS [   0.010s] ( 47/188) contextra-vector persistence::tests::test_get_vector_rejects_out_of_bounds_offset
        PASS [   0.010s] ( 48/188) contextra-vector persistence::tests::test_hnsw_header_roundtrip_and_errors
        PASS [   0.034s] ( 49/188) contextra-vector persistence::tests::test_mmap_index_boundary_checks
        PASS [   0.010s] ( 50/188) contextra-vector persistence::tests::test_mmap_index_error_paths
        PASS [   0.025s] ( 51/188) contextra-vector persistence::tests::test_mmap_save_load_search
        PASS [   0.010s] ( 52/188) contextra-vector persistence::tests::test_node_record_roundtrip_and_errors
        PASS [   0.011s] ( 53/188) contextra-vector persistence::tests::test_open_rejects_invalid_magic
        PASS [   0.010s] ( 54/188) contextra-vector persistence::tests::test_open_rejects_truncated_header
        PASS [   0.010s] ( 55/188) contextra-vector persistence::tests::test_open_rejects_unsupported_version
        PASS [   0.010s] ( 56/188) contextra-vector persistence::tests::test_v1_legacy_migration_load_degraded_fallback
        PASS [   0.040s] ( 57/188) contextra-vector persistence::tests::test_v2_save_load_roundtrip_preserves_per_dim_calibration
        PASS [   0.010s] ( 58/188) contextra-vector persistence::tests::test_verify_v3_trailer_rejects_corrupt_inputs
        PASS [   0.010s] ( 59/188) contextra-vector quantize::quantize_validation_tests::test_drift_ratio_accumulation_and_pure_calculate_vector_drift
        PASS [   0.010s] ( 60/188) contextra-vector quantize::quantize_validation_tests::test_sq8_theoretical_error_bound_property
        PASS [   0.010s] ( 61/188) contextra-vector quantize::quantize_validation_tests::test_try_train_with_infinity_returns_invalid_input
        PASS [   0.010s] ( 62/188) contextra-vector quantize::quantize_validation_tests::test_try_train_with_nan_returns_invalid_input
        PASS [   0.010s] ( 63/188) contextra-vector quantize::tests::test_asymmetric_symmetric_distance_metrics
        PASS [   0.010s] ( 64/188) contextra-vector quantize::tests::test_check_drift
        PASS [   0.010s] ( 65/188) contextra-vector quantize::tests::test_corrupted_quantizer_returns_err_no_panic
        PASS [   0.010s] ( 66/188) contextra-vector quantize::tests::test_dist_dimension_mismatch_returns_error
        PASS [   0.010s] ( 67/188) contextra-vector quantize::tests::test_per_dim_better_recall_than_global
        PASS [   0.010s] ( 68/188) contextra-vector quantize::tests::test_percentile_clipping_in_try_train
        PASS [   0.010s] ( 69/188) contextra-vector quantize::tests::test_percentile_clipping_outlier_recall_improvement
        PASS [   0.042s] ( 70/188) contextra-vector quantize::tests::test_prop_per_dim_mse_le_global_mse
        PASS [   0.010s] ( 71/188) contextra-vector quantize::tests::test_quantize_clamping_and_drift_counting
        PASS [   0.010s] ( 72/188) contextra-vector quantize::tests::test_quantize_dequantize_roundtrip
        PASS [   0.016s] ( 73/188) contextra-vector quantize::tests::test_quantized_search_no_panic
        PASS [   0.010s] ( 74/188) contextra-vector quantize::tests::test_quantizer_try_train_guards
        PASS [   0.010s] ( 75/188) contextra-vector quantize::tests::test_serde_roundtrip
        PASS [   0.010s] ( 76/188) contextra-vector quantize::tests::test_train_empty_batch
        PASS [   0.010s] ( 77/188) contextra-vector types::rng_golden_tests::layer_rng_folge_unveraendert
        PASS [   3.710s] ( 78/188) contextra-vector::acorn_filter acorn_path_used_above_threshold
        PASS [   3.706s] ( 79/188) contextra-vector::acorn_filter filtered_5pct_recall_ge_095
        PASS [   2.997s] ( 80/188) contextra-vector::acorn_filter filtered_fallback_on_underfill_is_exact
        PASS [   0.011s] ( 81/188) contextra-vector::build_job build_abort_keeps_old_graph
        PASS [   0.057s] ( 82/188) contextra-vector::build_job build_job_deterministic_for_seed
        PASS [   0.011s] ( 83/188) contextra-vector::build_job build_job_publishes_without_blocking_insert
        PASS [   0.010s] ( 84/188) contextra-vector::build_job plan_build_triggers_on_half_tail
        PASS [   0.011s] ( 85/188) contextra-vector::build_job retire_during_build_is_applied_on_publish
        PASS [   0.013s] ( 86/188) contextra-vector::build_job stale_build_is_rejected
        PASS [   0.173s] ( 87/188) contextra-vector::compact_zeroize compact_into_keeps_all_vectors_beyond_tail_limit
        PASS [   0.010s] ( 88/188) contextra-vector::compact_zeroize compact_into_rejects_non_injective_mapping
        PASS [   0.012s] ( 89/188) contextra-vector::compact_zeroize compact_into_removes_all_copies
        PASS [   0.022s] ( 90/188) contextra-vector::compact_zeroize scanner_positive_control_hits
        PASS [   0.010s] ( 91/188) contextra-vector::concurrency_quantizer_test test_quantizer_concurrent_sharing
        PASS [   0.012s] ( 92/188) contextra-vector::differential_prop diff_reader_vs_naive_reference
        PASS [   0.075s] ( 93/188) contextra-vector::differential_prop prop_hits_subset_of_allowed_all_paths
        PASS [   0.059s] ( 94/188) contextra-vector::differential_prop t18_flat_to_hnsw_transition_under_load
        PASS [   0.031s] ( 95/188) contextra-vector::flat_alloc flat_search_zero_alloc_steady_state
        PASS [   1.244s] ( 96/188) contextra-vector::flat_recall filtered_1pct_recall
        PASS [   0.110s] ( 97/188) contextra-vector::flat_recall flat_exact_recall_is_one
        PASS [   0.157s] ( 98/188) contextra-vector::flat_recall flat_recall_offset_unnormalized
        PASS [   0.526s] ( 99/188) contextra-vector::flat_recall recall_after_20pct_delete_ge_095
        PASS [   0.037s] (100/188) contextra-vector::flat_recall restart_without_rebuild
        PASS [   0.010s] (101/188) contextra-vector::flat_recall search_does_not_copy_seq_log
        PASS [   0.009s] (102/188) contextra-vector::flat_recall tail_is_searched_before_hnsw_covers
        PASS [   0.254s] (103/188) contextra-vector::hnsw_alloc hnsw_search_zero_alloc_steady_state
        PASS [  12.708s] (104/188) contextra-vector::hnsw_recall_probe d43_recall_clustered_10k_ef64
        PASS [   2.718s] (105/188) contextra-vector::hnsw_recall_probe ef_below_two_k_is_raised_to_two_k
        SLOW [> 60.000s] (───────) contextra-vector::hnsw_recall_probe recall_30k_random_at_recommended_ef
        SLOW [>120.000s] (───────) contextra-vector::hnsw_recall_probe recall_30k_random_at_recommended_ef
        PASS [ 125.501s] (106/188) contextra-vector::hnsw_recall_probe recall_30k_random_at_recommended_ef
        PASS [   0.010s] (107/188) contextra-vector::integration acorn_naive_recall::test_gamma_edge_budget_edge_cases
        PASS [   0.009s] (108/188) contextra-vector::integration acorn_naive_recall::test_gamma_edge_budget_monotonicity
        PASS [   0.010s] (109/188) contextra-vector::integration acorn_naive_recall::test_naive_reference_top_k_with_equality_predicate
        PASS [   0.010s] (110/188) contextra-vector::integration campaign_j41_vector::test_j41_docid_u128_truncation_oracle
        PASS [   0.010s] (111/188) contextra-vector::integration campaign_j41_vector::test_j41_neighbor_count_u8_truncation_oracle
        PASS [   0.060s] (112/188) contextra-vector::integration distance_determinism::test_cosine_determinism
        PASS [   0.060s] (113/188) contextra-vector::integration distance_determinism::test_dot_product_determinism
        PASS [   0.060s] (114/188) contextra-vector::integration distance_determinism::test_euclidean_determinism
        PASS [   0.010s] (115/188) contextra-vector::integration distance_determinism_test::test_distance_bit_determinism_repetitions
        PASS [   0.014s] (116/188) contextra-vector::integration durable_gate::raw_durability_calls_only_in_durable_rs
        PASS [   0.428s] (117/188) contextra-vector::integration finite_validation_edge_cases::bad_value_at_every_position_is_rejected
        PASS [   0.010s] (118/188) contextra-vector::integration finite_validation_edge_cases::clean_vectors_pass_for_all_lengths_and_alignments
        PASS [   0.010s] (119/188) contextra-vector::integration finite_validation_edge_cases::compute_distance_rejects_bad_input_in_either_argument
        PASS [   0.010s] (120/188) contextra-vector::integration finite_validation_edge_cases::empty_slice_is_valid
        PASS [   0.010s] (121/188) contextra-vector::integration finite_validation_edge_cases::error_text_is_unchanged
        PASS [   0.010s] (122/188) contextra-vector::integration golden_distance_oracle::test_bytes_kernel_equivalence_golden_table
        PASS [   0.010s] (123/188) contextra-vector::integration golden_distance_oracle::test_fault_and_edge_cases
        PASS [   0.010s] (124/188) contextra-vector::integration golden_distance_oracle::test_golden_table_values
        PASS [   0.010s] (125/188) contextra-vector::integration mmap_malformed_data_test::test_mmap_connection_len_overflow_returns_err
        PASS [   0.010s] (126/188) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_empty_file_returns_error
        PASS [   0.011s] (127/188) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_exact_file_sizes_no_panic
        PASS [   0.010s] (128/188) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_huge_node_count_no_panic
        PASS [   0.010s] (129/188) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_truncated_file_returns_error
        PASS [   0.010s] (130/188) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_wrong_magic_returns_error
        PASS [   0.010s] (131/188) contextra-vector::integration mmap_malformed_data_test::test_try_from_bytes_empty_slice_returns_error
        PASS [   0.010s] (132/188) contextra-vector::integration mmap_malformed_data_test::test_try_from_bytes_truncated_header_returns_error
        PASS [   0.010s] (133/188) contextra-vector::integration mmap_malformed_data_test::test_try_from_bytes_wrong_magic_returns_error
        PASS [   0.010s] (134/188) contextra-vector::integration mmap_malformed_data_test::test_try_from_bytes_wrong_version_returns_error
        PASS [   0.010s] (135/188) contextra-vector::integration mmap_open_mode_test::calibration_beyond_payload_is_section_bounds
        PASS [   0.010s] (136/188) contextra-vector::integration mmap_open_mode_test::connections_before_node_region_end_is_offset_order
        PASS [   0.011s] (137/188) contextra-vector::integration mmap_open_mode_test::fast_skips_full_checksum_full_and_verify_integrity_detect_it
        PASS [   0.010s] (138/188) contextra-vector::integration mmap_open_mode_test::fast_still_detects_missing_trailer
        PASS [   0.010s] (139/188) contextra-vector::integration mmap_open_mode_test::node_region_beyond_payload_is_section_bounds
        PASS [   0.010s] (140/188) contextra-vector::integration mmap_open_mode_test::nodes_offset_inside_header_is_header_size
        PASS [   0.010s] (141/188) contextra-vector::integration mmap_open_mode_test::v2_pre_bias_layout_does_not_read_node_bytes_as_bias
        PASS [   0.010s] (142/188) contextra-vector::integration mmap_open_mode_test::v3_file_shorter_than_its_header_is_truncated_header
        PASS [   0.011s] (143/188) contextra-vector::integration mmap_open_mode_test::valid_v4_opens_in_both_modes
        PASS [   0.009s] (144/188) contextra-vector::integration nan_validation_test::test_nan_infinity_strict_rejection
        PASS [   0.010s] (145/188) contextra-vector::integration overflow_guard::cosine_lehnt_nullvektor_ab
        PASS [   0.010s] (146/188) contextra-vector::integration overflow_guard::failed_overwrite_leaves_slot_unchanged
        PASS [   0.010s] (147/188) contextra-vector::integration overflow_guard::insert_rejects_overflowing_values
        PASS [   0.093s] (148/188) contextra-vector::integration overflow_guard::prop_accepted_vectors_yield_finite_distances
        PASS [   0.028s] (149/188) contextra-vector::integration overflow_guard::query_rejects_overflowing_values_flat_and_graph
        PASS [   0.010s] (150/188) contextra-vector::integration overflow_guard::rejected_first_insert_does_not_fix_dimension
        PASS [   0.012s] (151/188) contextra-vector::integration pread_path_test::entfernte_datei_bleibt_ueber_den_deskriptor_lesbar
        PASS [   0.011s] (152/188) contextra-vector::integration pread_path_test::kleines_budget_wird_eingehalten
        PASS [   0.010s] (153/188) contextra-vector::integration pread_path_test::standard_open_liest_per_pread_im_budget
        PASS [   0.010s] (154/188) contextra-vector::integration pread_path_test::trunkierung_nach_dem_oeffnen_ist_ein_fehler_kein_sigbus
        PASS [   0.012s] (155/188) contextra-vector::integration proptest_distance_quantize::prop_cosine_self_distance_is_zero
        PASS [   0.010s] (156/188) contextra-vector::integration proptest_distance_quantize::prop_dimension_mismatch_returns_err
        PASS [   0.015s] (157/188) contextra-vector::integration proptest_distance_quantize::prop_euclidean_non_negative
        PASS [   0.012s] (158/188) contextra-vector::integration proptest_distance_quantize::prop_sq8_quantize_dequantize_roundtrip
        PASS [   0.010s] (159/188) contextra-vector::integration proptest_distance_quantize::test_compute_distance_with_extreme_values_no_panic
        PASS [   0.010s] (160/188) contextra-vector::integration proptest_distance_quantize::test_cosine_zero_vector_is_handled
        PASS [   0.010s] (161/188) contextra-vector::integration registration_gate::every_test_file_is_registered
        PASS [   0.011s] (162/188) contextra-vector::integration registration_gate::feature_gated_test_files_are_rejected
        FAIL [   0.013s] (163/188) contextra-vector::integration registration_gate::pub_fn_and_file_budget
  stdout ───

    running 1 test
    test registration_gate::pub_fn_and_file_budget ... FAILED

    failures:

    failures:
        registration_gate::pub_fn_and_file_budget

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 61 filtered out; finished in 0.00s

  stderr ───

    thread 'registration_gate::pub_fn_and_file_budget' panicked at crates/contextra-vector/tests/registration_gate.rs:99:5:
    src/ hat 126 pub fn (> 120)
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.033s] (164/188) contextra-vector::integration simd_numerical_audit::prop_simd_vs_f64_parity_random_vectors
        PASS [   0.010s] (165/188) contextra-vector::integration simd_numerical_audit::test_extreme_and_special_values
        PASS [   0.010s] (166/188) contextra-vector::integration simd_numerical_audit::test_simd_vs_scalar_vs_f64_all_metrics
        PASS [   0.010s] (167/188) contextra-vector::integration sq8_bias_calibration::test_sq8_bias_calibration_and_persistence
        PASS [   0.011s] (168/188) contextra-vector::integration sq8_error_bound_proptest::test_sq8_reconstruction_error_bound_proptest
        PASS [   0.092s] (169/188) contextra-vector::reader_writer calibrate_ef_publishes_certificate_and_holds_recall
        PASS [   0.010s] (170/188) contextra-vector::reader_writer covered_is_prefix_semantics
        PASS [   0.010s] (171/188) contextra-vector::reader_writer freeze_skips_g1_and_from_frozen_restores_without_rebuild
        PASS [   0.010s] (172/188) contextra-vector::reader_writer insert_returns_tail_full_at_limit
        PASS [   0.009s] (173/188) contextra-vector::reader_writer reader_and_writer_are_send_sync
        PASS [   0.084s] (174/188) contextra-vector::reader_writer readers_see_complete_published_prefix_under_concurrent_writes
        PASS [   0.010s] (175/188) contextra-vector::reader_writer recommended_ef_without_certificate_is_floor
        PASS [   0.009s] (176/188) contextra-vector::reader_writer search_rejects_invalid_requests_on_every_path
        PASS [   0.010s] (177/188) contextra-vector::reader_writer search_takes_shared_ref
        PASS [   0.213s] (178/188) contextra-vector::reader_writer standard_flat_schwelle_ist_ein_byte_budget
        PASS [   0.009s] (179/188) contextra-vector::reader_writer tail_limit_does_not_apply_below_flat_threshold
        PASS [   0.010s] (180/188) contextra-vector::reader_writer unpublished_inserts_are_invisible_to_readers
        PASS [   0.124s] (181/188) contextra-vector::recall_gate recall_fixture_flat_ge_095
        PASS [  11.155s] (182/188) contextra-vector::recall_gate recall_fixture_hnsw_and_after_20pct_delete_ge_095
        PASS [   0.453s] (183/188) contextra-vector::retire deletion_ghost_pointer_proptest
        PASS [   0.589s] (184/188) contextra-vector::retire facade_delete_does_not_rebuild_inline
        PASS [   0.606s] (185/188) contextra-vector::retire recall_after_20pct_delete_ge_095
        PASS [   1.197s] (186/188) contextra-vector::retire retire_deterministic_across_runs
        PASS [   0.608s] (187/188) contextra-vector::retire retire_never_blocks_for_rebuild
        PASS [   0.094s] (188/188) contextra-vector::retire unpublished_retire_does_not_change_reader_results
────────────
     Summary [ 177.135s] 188 tests run: 187 passed (1 slow), 1 failed, 1 skipped
        FAIL [   0.013s] (163/188) contextra-vector::integration registration_gate::pub_fn_and_file_budget
error: test run failed
```

## `stress__vector__t2n_6` - FAIL

188 Tests (t2n#6), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build]

```
        PASS [   0.010s] ( 14/188) contextra-vector hnsw::slot_table::tests::far_slot_is_rejected_without_growth
        PASS [   0.010s] ( 15/188) contextra-vector hnsw::slot_table::tests::insert_get_remove_roundtrip
        PASS [   0.012s] ( 16/188) contextra-vector hnsw::core_rebuild::tests::test_core_rebuild_no_direct_time_and_deterministic_with_same_seed
        PASS [   0.010s] ( 17/188) contextra-vector hnsw::sq8_bias::tests::test_sq8_bias_calibration
        PASS [   0.010s] ( 18/188) contextra-vector hnsw::slot_table::tests::remove_trims_trailing_holes
        PASS [   0.010s] ( 19/188) contextra-vector hnsw::tests::insert_nan_rejected
        PASS [   0.010s] ( 20/188) contextra-vector hnsw::tests::test_config_rejects_m_beyond_u8_layer_counts
        PASS [   0.010s] ( 21/188) contextra-vector hnsw::tests::test_delete
        PASS [   0.025s] ( 22/188) contextra-vector hnsw::tests::test_acorn_search_does_not_relock_while_writer_waits
        PASS [   0.030s] ( 23/188) contextra-vector hnsw::tests::test_adaptive_search_does_not_relock_nodes_while_writer_waits
        PASS [   0.010s] ( 24/188) contextra-vector hnsw::tests::test_delete_then_insert_keeps_ram_idx_and_doc_id_consistent
        PASS [   0.010s] ( 25/188) contextra-vector hnsw::tests::test_far_slot_rejected_before_mutation
        PASS [   0.010s] ( 26/188) contextra-vector hnsw::tests::test_hnsw_config_builder_and_validation
        PASS [   0.010s] ( 27/188) contextra-vector hnsw::tests::test_hnsw_rebuild_exponential_backoff_and_alarm
        PASS [   0.021s] ( 28/188) contextra-vector hnsw::tests::test_filtered_search_resolves_mmap_and_ram_candidates
        PASS [   0.010s] ( 29/188) contextra-vector hnsw::tests::test_hnsw_rebuild_metrics_duration
        PASS [   0.011s] ( 30/188) contextra-vector hnsw::tests::test_insert_and_search
        PASS [   0.012s] ( 31/188) contextra-vector hnsw::tests::test_insert_surfaces_arena_slot_mismatch_without_appending
        PASS [   0.025s] ( 32/188) contextra-vector hnsw::tests::test_hnsw_topology_and_search_determinism
        PASS [   0.011s] ( 33/188) contextra-vector hnsw::tests::test_invalid_config_error
        PASS [   0.036s] ( 34/188) contextra-vector hnsw::tests::test_insert_traversal_does_not_relock_while_writer_waits
        PASS [   0.028s] ( 35/188) contextra-vector hnsw::tests::test_search_does_not_relock_mmap_while_writer_waits
        PASS [   0.010s] ( 36/188) contextra-vector hnsw::tests::test_try_new_invalid_config_fails_immediately
        PASS [   0.010s] ( 37/188) contextra-vector persistence::cache::tests::budget_null_und_uebergrosse_bloecke_werden_nicht_gehalten
        PASS [   0.010s] ( 38/188) contextra-vector persistence::cache::tests::budget_wird_nie_ueberschritten
        PASS [   0.010s] ( 39/188) contextra-vector persistence::cache::tests::einmaliger_scan_verdraengt_heisse_bloecke_nicht
        PASS [   0.010s] ( 40/188) contextra-vector persistence::cache::tests::ghost_treffer_fuehrt_nach_main
        PASS [   0.010s] ( 41/188) contextra-vector persistence::cache::tests::ladefehler_wird_weitergereicht_und_nicht_gespeichert
        PASS [   0.010s] ( 42/188) contextra-vector persistence::tests::test_get_connections_rejects_absurd_length_field
        PASS [   0.010s] ( 43/188) contextra-vector persistence::tests::test_get_connections_rejects_out_of_bounds_offset
        PASS [   0.010s] ( 44/188) contextra-vector persistence::tests::test_get_vector_rejects_out_of_bounds_offset
        PASS [   0.010s] ( 45/188) contextra-vector persistence::tests::test_hnsw_header_roundtrip_and_errors
        PASS [   0.021s] ( 46/188) contextra-vector persistence::tests::test_mmap_index_boundary_checks
        PASS [   0.010s] ( 47/188) contextra-vector persistence::tests::test_mmap_index_error_paths
        PASS [   0.025s] ( 48/188) contextra-vector persistence::tests::test_mmap_save_load_search
        PASS [   0.010s] ( 49/188) contextra-vector persistence::tests::test_node_record_roundtrip_and_errors
        PASS [   0.010s] ( 50/188) contextra-vector persistence::tests::test_open_rejects_invalid_magic
        PASS [   0.010s] ( 51/188) contextra-vector persistence::tests::test_open_rejects_truncated_header
        PASS [   0.010s] ( 52/188) contextra-vector persistence::tests::test_open_rejects_unsupported_version
        PASS [   0.010s] ( 53/188) contextra-vector persistence::tests::test_v1_legacy_migration_load_degraded_fallback
        PASS [   0.040s] ( 54/188) contextra-vector persistence::tests::test_v2_save_load_roundtrip_preserves_per_dim_calibration
        PASS [   0.010s] ( 55/188) contextra-vector persistence::tests::test_verify_v3_trailer_rejects_corrupt_inputs
        PASS [   0.010s] ( 56/188) contextra-vector quantize::quantize_validation_tests::test_drift_ratio_accumulation_and_pure_calculate_vector_drift
        PASS [   0.010s] ( 57/188) contextra-vector quantize::quantize_validation_tests::test_sq8_theoretical_error_bound_property
        PASS [   0.010s] ( 58/188) contextra-vector quantize::quantize_validation_tests::test_try_train_with_infinity_returns_invalid_input
        PASS [   0.010s] ( 59/188) contextra-vector quantize::quantize_validation_tests::test_try_train_with_nan_returns_invalid_input
        PASS [   0.010s] ( 60/188) contextra-vector quantize::tests::test_asymmetric_symmetric_distance_metrics
        PASS [   0.010s] ( 61/188) contextra-vector quantize::tests::test_check_drift
        PASS [   0.010s] ( 62/188) contextra-vector quantize::tests::test_corrupted_quantizer_returns_err_no_panic
        PASS [   0.010s] ( 63/188) contextra-vector quantize::tests::test_dist_dimension_mismatch_returns_error
        PASS [   0.011s] ( 64/188) contextra-vector quantize::tests::test_per_dim_better_recall_than_global
        PASS [   0.010s] ( 65/188) contextra-vector quantize::tests::test_percentile_clipping_in_try_train
        PASS [   0.010s] ( 66/188) contextra-vector quantize::tests::test_percentile_clipping_outlier_recall_improvement
        PASS [   0.040s] ( 67/188) contextra-vector quantize::tests::test_prop_per_dim_mse_le_global_mse
        PASS [   0.010s] ( 68/188) contextra-vector quantize::tests::test_quantize_clamping_and_drift_counting
        PASS [   0.010s] ( 69/188) contextra-vector quantize::tests::test_quantize_dequantize_roundtrip
        PASS [   0.016s] ( 70/188) contextra-vector quantize::tests::test_quantized_search_no_panic
        PASS [   0.010s] ( 71/188) contextra-vector quantize::tests::test_quantizer_try_train_guards
        PASS [   0.010s] ( 72/188) contextra-vector quantize::tests::test_serde_roundtrip
        PASS [   0.010s] ( 73/188) contextra-vector quantize::tests::test_train_empty_batch
        PASS [   0.010s] ( 74/188) contextra-vector types::rng_golden_tests::layer_rng_folge_unveraendert
        PASS [   0.735s] ( 75/188) contextra-vector persistence::tests::lesepfade_sind_bitgleich
        PASS [   2.012s] ( 76/188) contextra-vector hnsw::tests::test_rebuild_cannot_renumber_nodes_during_search
        PASS [   2.614s] ( 77/188) contextra-vector hnsw::tests::filtered_sq8_recall_within_f32_minus_0005
        PASS [   0.011s] ( 78/188) contextra-vector::build_job build_abort_keeps_old_graph
        PASS [   0.058s] ( 79/188) contextra-vector::build_job build_job_deterministic_for_seed
        PASS [   0.012s] ( 80/188) contextra-vector::build_job build_job_publishes_without_blocking_insert
        PASS [   0.010s] ( 81/188) contextra-vector::build_job plan_build_triggers_on_half_tail
        PASS [   0.011s] ( 82/188) contextra-vector::build_job retire_during_build_is_applied_on_publish
        PASS [   0.012s] ( 83/188) contextra-vector::build_job stale_build_is_rejected
        PASS [   0.175s] ( 84/188) contextra-vector::compact_zeroize compact_into_keeps_all_vectors_beyond_tail_limit
        PASS [   0.010s] ( 85/188) contextra-vector::compact_zeroize compact_into_rejects_non_injective_mapping
        PASS [   0.013s] ( 86/188) contextra-vector::compact_zeroize compact_into_removes_all_copies
        PASS [   0.027s] ( 87/188) contextra-vector::compact_zeroize scanner_positive_control_hits
        PASS [   0.010s] ( 88/188) contextra-vector::concurrency_quantizer_test test_quantizer_concurrent_sharing
        PASS [   0.012s] ( 89/188) contextra-vector::differential_prop diff_reader_vs_naive_reference
        PASS [   0.089s] ( 90/188) contextra-vector::differential_prop prop_hits_subset_of_allowed_all_paths
        PASS [   0.084s] ( 91/188) contextra-vector::differential_prop t18_flat_to_hnsw_transition_under_load
        PASS [   0.034s] ( 92/188) contextra-vector::flat_alloc flat_search_zero_alloc_steady_state
        PASS [   1.294s] ( 93/188) contextra-vector::flat_recall filtered_1pct_recall
        PASS [   3.926s] ( 94/188) contextra-vector::acorn_filter acorn_path_used_above_threshold
        PASS [   0.113s] ( 95/188) contextra-vector::flat_recall flat_exact_recall_is_one
        PASS [   0.161s] ( 96/188) contextra-vector::flat_recall flat_recall_offset_unnormalized
        PASS [   0.048s] ( 97/188) contextra-vector::flat_recall restart_without_rebuild
        PASS [   0.010s] ( 98/188) contextra-vector::flat_recall search_does_not_copy_seq_log
        PASS [   0.010s] ( 99/188) contextra-vector::flat_recall tail_is_searched_before_hnsw_covers
        PASS [   3.959s] (100/188) contextra-vector::acorn_filter filtered_5pct_recall_ge_095
        PASS [   0.260s] (101/188) contextra-vector::hnsw_alloc hnsw_search_zero_alloc_steady_state
        PASS [   0.537s] (102/188) contextra-vector::flat_recall recall_after_20pct_delete_ge_095
        PASS [   3.192s] (103/188) contextra-vector::acorn_filter filtered_fallback_on_underfill_is_exact
        PASS [   0.010s] (104/188) contextra-vector::integration acorn_naive_recall::test_gamma_edge_budget_edge_cases
        PASS [   0.010s] (105/188) contextra-vector::integration acorn_naive_recall::test_gamma_edge_budget_monotonicity
        PASS [   0.010s] (106/188) contextra-vector::integration acorn_naive_recall::test_naive_reference_top_k_with_equality_predicate
        PASS [   0.010s] (107/188) contextra-vector::integration campaign_j41_vector::test_j41_docid_u128_truncation_oracle
        PASS [   0.010s] (108/188) contextra-vector::integration campaign_j41_vector::test_j41_neighbor_count_u8_truncation_oracle
        PASS [   0.060s] (109/188) contextra-vector::integration distance_determinism::test_cosine_determinism
        PASS [   0.064s] (110/188) contextra-vector::integration distance_determinism::test_dot_product_determinism
        PASS [   0.058s] (111/188) contextra-vector::integration distance_determinism::test_euclidean_determinism
        PASS [   0.010s] (112/188) contextra-vector::integration distance_determinism_test::test_distance_bit_determinism_repetitions
        PASS [   0.014s] (113/188) contextra-vector::integration durable_gate::raw_durability_calls_only_in_durable_rs
        PASS [   0.429s] (114/188) contextra-vector::integration finite_validation_edge_cases::bad_value_at_every_position_is_rejected
        PASS [   0.010s] (115/188) contextra-vector::integration finite_validation_edge_cases::clean_vectors_pass_for_all_lengths_and_alignments
        PASS [   0.010s] (116/188) contextra-vector::integration finite_validation_edge_cases::compute_distance_rejects_bad_input_in_either_argument
        PASS [   0.010s] (117/188) contextra-vector::integration finite_validation_edge_cases::empty_slice_is_valid
        PASS [   0.010s] (118/188) contextra-vector::integration finite_validation_edge_cases::error_text_is_unchanged
        PASS [   0.010s] (119/188) contextra-vector::integration golden_distance_oracle::test_bytes_kernel_equivalence_golden_table
        PASS [   0.010s] (120/188) contextra-vector::integration golden_distance_oracle::test_fault_and_edge_cases
        PASS [   0.010s] (121/188) contextra-vector::integration golden_distance_oracle::test_golden_table_values
        PASS [   0.011s] (122/188) contextra-vector::integration mmap_malformed_data_test::test_mmap_connection_len_overflow_returns_err
        PASS [   0.011s] (123/188) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_empty_file_returns_error
        PASS [   0.012s] (124/188) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_exact_file_sizes_no_panic
        PASS [   0.011s] (125/188) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_huge_node_count_no_panic
        PASS [   0.010s] (126/188) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_truncated_file_returns_error
        PASS [   0.011s] (127/188) contextra-vector::integration mmap_malformed_data_test::test_mmap_open_wrong_magic_returns_error
        PASS [   0.010s] (128/188) contextra-vector::integration mmap_malformed_data_test::test_try_from_bytes_empty_slice_returns_error
        PASS [   0.010s] (129/188) contextra-vector::integration mmap_malformed_data_test::test_try_from_bytes_truncated_header_returns_error
        PASS [   0.010s] (130/188) contextra-vector::integration mmap_malformed_data_test::test_try_from_bytes_wrong_magic_returns_error
        PASS [   0.010s] (131/188) contextra-vector::integration mmap_malformed_data_test::test_try_from_bytes_wrong_version_returns_error
        PASS [   0.011s] (132/188) contextra-vector::integration mmap_open_mode_test::calibration_beyond_payload_is_section_bounds
        PASS [   0.011s] (133/188) contextra-vector::integration mmap_open_mode_test::connections_before_node_region_end_is_offset_order
        PASS [   0.013s] (134/188) contextra-vector::integration mmap_open_mode_test::fast_skips_full_checksum_full_and_verify_integrity_detect_it
        PASS [   0.011s] (135/188) contextra-vector::integration mmap_open_mode_test::fast_still_detects_missing_trailer
        PASS [   0.011s] (136/188) contextra-vector::integration mmap_open_mode_test::node_region_beyond_payload_is_section_bounds
        PASS [   0.011s] (137/188) contextra-vector::integration mmap_open_mode_test::nodes_offset_inside_header_is_header_size
        PASS [   0.011s] (138/188) contextra-vector::integration mmap_open_mode_test::v2_pre_bias_layout_does_not_read_node_bytes_as_bias
        PASS [   0.011s] (139/188) contextra-vector::integration mmap_open_mode_test::v3_file_shorter_than_its_header_is_truncated_header
        PASS [   0.011s] (140/188) contextra-vector::integration mmap_open_mode_test::valid_v4_opens_in_both_modes
        PASS [   0.010s] (141/188) contextra-vector::integration nan_validation_test::test_nan_infinity_strict_rejection
        PASS [   0.011s] (142/188) contextra-vector::integration overflow_guard::cosine_lehnt_nullvektor_ab
        PASS [   0.011s] (143/188) contextra-vector::integration overflow_guard::failed_overwrite_leaves_slot_unchanged
        PASS [   0.011s] (144/188) contextra-vector::integration overflow_guard::insert_rejects_overflowing_values
        PASS [   0.092s] (145/188) contextra-vector::integration overflow_guard::prop_accepted_vectors_yield_finite_distances
        PASS [   0.030s] (146/188) contextra-vector::integration overflow_guard::query_rejects_overflowing_values_flat_and_graph
        PASS [   0.011s] (147/188) contextra-vector::integration overflow_guard::rejected_first_insert_does_not_fix_dimension
        PASS [   0.013s] (148/188) contextra-vector::integration pread_path_test::entfernte_datei_bleibt_ueber_den_deskriptor_lesbar
        PASS [   0.014s] (149/188) contextra-vector::integration pread_path_test::kleines_budget_wird_eingehalten
        PASS [   0.013s] (150/188) contextra-vector::integration pread_path_test::standard_open_liest_per_pread_im_budget
        PASS [   0.012s] (151/188) contextra-vector::integration pread_path_test::trunkierung_nach_dem_oeffnen_ist_ein_fehler_kein_sigbus
        PASS [   0.014s] (152/188) contextra-vector::integration proptest_distance_quantize::prop_cosine_self_distance_is_zero
        PASS [   0.011s] (153/188) contextra-vector::integration proptest_distance_quantize::prop_dimension_mismatch_returns_err
        PASS [   0.016s] (154/188) contextra-vector::integration proptest_distance_quantize::prop_euclidean_non_negative
        PASS [   0.013s] (155/188) contextra-vector::integration proptest_distance_quantize::prop_sq8_quantize_dequantize_roundtrip
        PASS [   0.010s] (156/188) contextra-vector::integration proptest_distance_quantize::test_compute_distance_with_extreme_values_no_panic
        PASS [   0.010s] (157/188) contextra-vector::integration proptest_distance_quantize::test_cosine_zero_vector_is_handled
        PASS [   0.010s] (158/188) contextra-vector::integration registration_gate::every_test_file_is_registered
        PASS [   0.011s] (159/188) contextra-vector::integration registration_gate::feature_gated_test_files_are_rejected
        FAIL [   0.014s] (160/188) contextra-vector::integration registration_gate::pub_fn_and_file_budget
  stdout ───

    running 1 test
    test registration_gate::pub_fn_and_file_budget ... FAILED

    failures:

    failures:
        registration_gate::pub_fn_and_file_budget

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 61 filtered out; finished in 0.00s

  stderr ───

    thread 'registration_gate::pub_fn_and_file_budget' panicked at crates/contextra-vector/tests/registration_gate.rs:99:5:
    src/ hat 126 pub fn (> 120)
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.035s] (161/188) contextra-vector::integration simd_numerical_audit::prop_simd_vs_f64_parity_random_vectors
        PASS [   0.010s] (162/188) contextra-vector::integration simd_numerical_audit::test_extreme_and_special_values
        PASS [   0.010s] (163/188) contextra-vector::integration simd_numerical_audit::test_simd_vs_scalar_vs_f64_all_metrics
        PASS [   0.011s] (164/188) contextra-vector::integration sq8_bias_calibration::test_sq8_bias_calibration_and_persistence
        PASS [   0.011s] (165/188) contextra-vector::integration sq8_error_bound_proptest::test_sq8_reconstruction_error_bound_proptest
        PASS [   0.095s] (166/188) contextra-vector::reader_writer calibrate_ef_publishes_certificate_and_holds_recall
        PASS [   0.010s] (167/188) contextra-vector::reader_writer covered_is_prefix_semantics
        PASS [   0.010s] (168/188) contextra-vector::reader_writer freeze_skips_g1_and_from_frozen_restores_without_rebuild
        PASS [   0.010s] (169/188) contextra-vector::reader_writer insert_returns_tail_full_at_limit
        PASS [   0.010s] (170/188) contextra-vector::reader_writer reader_and_writer_are_send_sync
        PASS [   0.136s] (171/188) contextra-vector::reader_writer readers_see_complete_published_prefix_under_concurrent_writes
        PASS [   0.010s] (172/188) contextra-vector::reader_writer recommended_ef_without_certificate_is_floor
        PASS [   0.010s] (173/188) contextra-vector::reader_writer search_rejects_invalid_requests_on_every_path
        PASS [   0.011s] (174/188) contextra-vector::reader_writer search_takes_shared_ref
        PASS [   0.215s] (175/188) contextra-vector::reader_writer standard_flat_schwelle_ist_ein_byte_budget
        PASS [   0.010s] (176/188) contextra-vector::reader_writer tail_limit_does_not_apply_below_flat_threshold
        PASS [   0.010s] (177/188) contextra-vector::reader_writer unpublished_inserts_are_invisible_to_readers
        PASS [   0.128s] (178/188) contextra-vector::recall_gate recall_fixture_flat_ge_095
        PASS [   3.057s] (179/188) contextra-vector::hnsw_recall_probe ef_below_two_k_is_raised_to_two_k
        PASS [   0.456s] (180/188) contextra-vector::retire deletion_ghost_pointer_proptest
        PASS [   0.613s] (181/188) contextra-vector::retire facade_delete_does_not_rebuild_inline
        PASS [   0.628s] (182/188) contextra-vector::retire recall_after_20pct_delete_ge_095
        PASS [   1.240s] (183/188) contextra-vector::retire retire_deterministic_across_runs
        PASS [   0.626s] (184/188) contextra-vector::retire retire_never_blocks_for_rebuild
        PASS [   0.099s] (185/188) contextra-vector::retire unpublished_retire_does_not_change_reader_results
        PASS [  14.518s] (186/188) contextra-vector::hnsw_recall_probe d43_recall_clustered_10k_ef64
        PASS [  12.253s] (187/188) contextra-vector::recall_gate recall_fixture_hnsw_and_after_20pct_delete_ge_095
        SLOW [> 60.000s] (───────) contextra-vector::hnsw_recall_probe recall_30k_random_at_recommended_ef
        SLOW [>120.000s] (───────) contextra-vector::hnsw_recall_probe recall_30k_random_at_recommended_ef
        PASS [ 127.088s] (188/188) contextra-vector::hnsw_recall_probe recall_30k_random_at_recommended_ef
────────────
     Summary [ 132.261s] 188 tests run: 187 passed (1 slow), 1 failed, 1 skipped
        FAIL [   0.014s] (160/188) contextra-vector::integration registration_gate::pub_fn_and_file_budget
error: test run failed
```

## `stress__simd__t1_2` - FAIL

94 Tests (t1#2), 1 rot, 1 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build]

```
        0.50127536,
        4.94536,
        -3.1790597,
        -7.623809,
        -0.7754322,
        -1.0301888,
        -2.8954852,
        -6.126924,
        1.9066406,
        -6.3959813,
        3.1823797,
        -5.596211,
        1.7072037,
        3.9256387,
        -7.2238913,
        -2.3628833,
        -9.996021,
        3.1512299,
        -9.629884,
        3.9950666,
        -6.5092125,
        3.053589,
        2.9052296,
        -8.744634,
        -9.939591,
        2.8430407,
        0.05002937,
        -7.705119,
        3.108839,
        8.470235,
        -6.457504,
        8.439963,
        5.292919,
        4.776678,
        2.2027915,
        -4.4284844,
        3.800306,
        -6.296481,
        -3.4548225,
        -0.4132399,
        4.348882,
        -9.67631,
        -0.09966967,
        -4.708601,
        7.398719,
        4.105651,
        0.4694079,
        4.290792,
        2.9790318,
        4.1070223,
        -3.7805133,
        2.1423314,
        4.492268,
        2.0799396,
        5.098677,
        3.5991495,
        -0.9200391,
        -2.533968,
        -5.4342027,
        -5.7790203,
        4.134194,
        4.9934883,
        7.633824,
        6.0788097,
        -5.82528,
        -3.756851,
        -8.273628,
        -1.9510714,
        4.2288637,
        -4.9970446,
        -3.0118997,
        -0.7123341,
        -8.950613,
        0.9663541,
        0.8546078,
        3.2997603,
        -5.5914335,
        -8.363729,
        9.093347,
        -8.008147,
        4.1135836,
        -2.230369,
        0.23023185,
        -1.518791,
        -7.2674413,
        7.603011,
        3.8524008,
        -1.4559977,
        2.591767,
        -1.7974688,
        -9.4534,
        -0.3663691,
        1.3403022,
        -3.9098494,
        6.559844,
        -1.5409683,
        -1.6666543,
        7.430481,
        -7.888412,
        -1.2741983,
        -0.5310796,
        6.219632,
        7.967854,
        4.896872,
        1.1270161,
        9.710517,
        -7.149985,
        9.324074,
        7.328834,
        -7.18315,
        2.5753107,
        3.9508572,
        0.6346085,
        -7.5691924,
        -7.4830575,
        -2.8910544,
        5.7850943,
        -3.3397589,
        -5.4223075,
        -6.2506423,
        8.069135,
        -8.191318,
        -0.30134648,
        -5.862742,
        -1.0794585,
        1.2270265,
        -8.154527,
        9.99891,
        0.8533785,
        0.45027387,
        -6.308807,
        -1.103905,
        -6.3747263,
        5.8658876,
        -0.20881385,
        -6.3403435,
        8.87515,
        -7.199677,
        -7.407656,
        -2.143046,
        -0.8504871,
        7.5374966,
        6.4935637,
        -0.99067456,
        -6.7984104,
        1.1859927,
        -2.2801867,
        1.5031087,
        -9.172429,
        -8.681013,
        -9.609516,
        9.3357315,
        9.373669,
        0.785747,
        0.32123727,
        -1.1967348,
        1.9784132,
        6.760985,
        -8.945743,
        -3.9679515,
    ]
    successes: 119
    local rejects: 0
    global rejects: 0

    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.010s] (67/94) contextra-simd::no_finite_check_in_kernels kernels_und_dispatch_pruefen_nicht_auf_nan_inf
        PASS [   0.009s] (68/94) contextra-simd::quantized_and_mixed_precision_tests test_avx512_vnni_dpbusd_signed_unsigned_wrapping_semantics
        PASS [   0.009s] (69/94) contextra-simd::quantized_and_mixed_precision_tests test_cosine_similarity_parts_u8_varying_vector_magnitudes
        PASS [   0.010s] (70/94) contextra-simd::quantized_and_mixed_precision_tests test_dequantized_euclidean_distance_f32_u8
        PASS [   0.009s] (71/94) contextra-simd::quantized_and_mixed_precision_tests test_euclidean_distance_sq_f32_u8_per_dimension_alphas_and_mins
        PASS [   0.010s] (72/94) contextra-simd::quantized_and_mixed_precision_tests test_mixed_precision_cosine_similarity_parts_f32_u8
        PASS [   0.010s] (73/94) contextra-simd::quantized_and_mixed_precision_tests test_mixed_precision_dot_product_f32_u8_differential
        PASS [   0.009s] (74/94) contextra-simd::quantized_and_mixed_precision_tests test_normalized_vector_self_cosine_distance_is_zero
        PASS [   0.009s] (75/94) contextra-simd::quantized_and_mixed_precision_tests test_sq8_quantization_reconstruction_accuracy
        PASS [   0.010s] (76/94) contextra-simd::quantized_and_mixed_precision_tests test_u8_dot_product_large_range_values
        PASS [   0.009s] (77/94) contextra-simd::quantized_and_mixed_precision_tests test_u8_metrics_all_ones_inputs
        PASS [   0.010s] (78/94) contextra-simd::quantized_and_mixed_precision_tests test_u8_metrics_all_zero_inputs
        PASS [   0.058s] (79/94) contextra-simd::simd_cross_validation simd_vs_scalar_cosine_f32
        PASS [   0.057s] (80/94) contextra-simd::simd_cross_validation simd_vs_scalar_cosine_f32_bytes
        PASS [   0.019s] (81/94) contextra-simd::simd_cross_validation simd_vs_scalar_cosine_similarity_parts_u8
        PASS [   0.057s] (82/94) contextra-simd::simd_cross_validation simd_vs_scalar_dot_product_f32
        PASS [   0.059s] (83/94) contextra-simd::simd_cross_validation simd_vs_scalar_dot_product_f32_bytes
        PASS [   0.019s] (84/94) contextra-simd::simd_cross_validation simd_vs_scalar_dot_product_u8
        PASS [   0.056s] (85/94) contextra-simd::simd_cross_validation simd_vs_scalar_euclidean_f32
        PASS [   0.056s] (86/94) contextra-simd::simd_cross_validation simd_vs_scalar_euclidean_f32_bytes
        PASS [   0.018s] (87/94) contextra-simd::simd_cross_validation simd_vs_scalar_euclidean_sq_u8
        PASS [   0.026s] (88/94) contextra-simd::simd_cross_validation simd_vs_scalar_u8_1_to_4097_unaligned
        PASS [   0.009s] (89/94) contextra-simd::simd_cross_validation test_s1_zero_vector_and_l2_norm
        PASS [   0.009s] (90/94) contextra-simd::simd_cross_validation test_s2_l2_distance_correctness
        PASS [   0.009s] (91/94) contextra-simd::simd_cross_validation test_s3_overflow_behavior
        PASS [   0.151s] (92/94) contextra-simd::simd_cross_validation test_s4_1000_pairs_equivalence_threshold
        PASS [   0.009s] (93/94) contextra-simd::simd_cross_validation test_simd_remainder_boundary_lengths_f32
        PASS [   0.009s] (94/94) contextra-simd::simd_cross_validation test_simd_remainder_boundary_lengths_u8
────────────
     Summary [   1.403s] 94 tests run: 93 passed, 1 failed, 0 skipped
        FAIL [   0.033s] (66/94) contextra-simd::kernel_ulp_randlaengen kernels_stimmen_mit_skalar_auf_randlaengen
error: test run failed
```

## `stress__simd__t2n_3` - FAIL

94 Tests (t2n#3), 1 rot, 1 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build]

```
        3.4517045,
        0.50127536,
        4.94536,
        -3.1790597,
        -7.623809,
        -0.7754322,
        -1.0301888,
        -2.8954852,
        -6.126924,
        1.9066406,
        -6.3959813,
        3.1823797,
        -5.596211,
        1.7072037,
        3.9256387,
        -7.2238913,
        -2.3628833,
        -9.996021,
        3.1512299,
        -9.629884,
        3.9950666,
        -6.5092125,
        3.053589,
        2.9052296,
        -8.744634,
        -9.939591,
        2.8430407,
        0.05002937,
        -7.705119,
        3.108839,
        8.470235,
        -6.457504,
        8.439963,
        5.292919,
        4.776678,
        2.2027915,
        -4.4284844,
        3.800306,
        -6.296481,
        -3.4548225,
        -0.4132399,
        4.348882,
        -9.67631,
        -0.09966967,
        -4.708601,
        7.398719,
        4.105651,
        0.4694079,
        4.290792,
        2.9790318,
        4.1070223,
        -3.7805133,
        2.1423314,
        4.492268,
        2.0799396,
        5.098677,
        3.5991495,
        -0.9200391,
        -2.533968,
        -5.4342027,
        -5.7790203,
        4.134194,
        4.9934883,
        7.633824,
        6.0788097,
        -5.82528,
        -3.756851,
        -8.273628,
        -1.9510714,
        4.2288637,
        -4.9970446,
        -3.0118997,
        -0.7123341,
        -8.950613,
        0.9663541,
        0.8546078,
        3.2997603,
        -5.5914335,
        -8.363729,
        9.093347,
        -8.008147,
        4.1135836,
        -2.230369,
        0.23023185,
        -1.518791,
        -7.2674413,
        7.603011,
        3.8524008,
        -1.4559977,
        2.591767,
        -1.7974688,
        -9.4534,
        -0.3663691,
        1.3403022,
        -3.9098494,
        6.559844,
        -1.5409683,
        -1.6666543,
        7.430481,
        -7.888412,
        -1.2741983,
        -0.5310796,
        6.219632,
        7.967854,
        4.896872,
        1.1270161,
        9.710517,
        -7.149985,
        9.324074,
        7.328834,
        -7.18315,
        2.5753107,
        3.9508572,
        0.6346085,
        -7.5691924,
        -7.4830575,
        -2.8910544,
        5.7850943,
        -3.3397589,
        -5.4223075,
        -6.2506423,
        8.069135,
        -8.191318,
        -0.30134648,
        -5.862742,
        -1.0794585,
        1.2270265,
        -8.154527,
        9.99891,
        0.8533785,
        0.45027387,
        -6.308807,
        -1.103905,
        -6.3747263,
        5.8658876,
        -0.20881385,
        -6.3403435,
        8.87515,
        -7.199677,
        -7.407656,
        -2.143046,
        -0.8504871,
        7.5374966,
        6.4935637,
        -0.99067456,
        -6.7984104,
        1.1859927,
        -2.2801867,
        1.5031087,
        -9.172429,
        -8.681013,
        -9.609516,
        9.3357315,
        9.373669,
        0.785747,
        0.32123727,
        -1.1967348,
        1.9784132,
        6.760985,
        -8.945743,
        -3.9679515,
    ]
    successes: 0
    local rejects: 0
    global rejects: 0

    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.010s] (68/94) contextra-simd::quantized_and_mixed_precision_tests test_avx512_vnni_dpbusd_signed_unsigned_wrapping_semantics
        PASS [   0.009s] (69/94) contextra-simd::quantized_and_mixed_precision_tests test_cosine_similarity_parts_u8_varying_vector_magnitudes
        PASS [   0.011s] (70/94) contextra-simd::quantized_and_mixed_precision_tests test_dequantized_euclidean_distance_f32_u8
        PASS [   0.010s] (71/94) contextra-simd::quantized_and_mixed_precision_tests test_euclidean_distance_sq_f32_u8_per_dimension_alphas_and_mins
        PASS [   0.010s] (72/94) contextra-simd::quantized_and_mixed_precision_tests test_mixed_precision_cosine_similarity_parts_f32_u8
        PASS [   0.010s] (73/94) contextra-simd::quantized_and_mixed_precision_tests test_mixed_precision_dot_product_f32_u8_differential
        PASS [   0.009s] (74/94) contextra-simd::quantized_and_mixed_precision_tests test_normalized_vector_self_cosine_distance_is_zero
        PASS [   0.010s] (75/94) contextra-simd::quantized_and_mixed_precision_tests test_u8_dot_product_large_range_values
        PASS [   0.010s] (76/94) contextra-simd::quantized_and_mixed_precision_tests test_sq8_quantization_reconstruction_accuracy
        PASS [   0.009s] (77/94) contextra-simd::quantized_and_mixed_precision_tests test_u8_metrics_all_ones_inputs
        PASS [   0.010s] (78/94) contextra-simd::quantized_and_mixed_precision_tests test_u8_metrics_all_zero_inputs
        PASS [   0.020s] (79/94) contextra-simd::simd_cross_validation simd_vs_scalar_cosine_similarity_parts_u8
        PASS [   0.063s] (80/94) contextra-simd::simd_cross_validation simd_vs_scalar_cosine_f32_bytes
        PASS [   0.064s] (81/94) contextra-simd::simd_cross_validation simd_vs_scalar_cosine_f32
        PASS [   0.058s] (82/94) contextra-simd::simd_cross_validation simd_vs_scalar_dot_product_f32
        PASS [   0.061s] (83/94) contextra-simd::simd_cross_validation simd_vs_scalar_dot_product_f32_bytes
        PASS [   0.019s] (84/94) contextra-simd::simd_cross_validation simd_vs_scalar_dot_product_u8
        PASS [   0.018s] (85/94) contextra-simd::simd_cross_validation simd_vs_scalar_euclidean_sq_u8
        PASS [   0.027s] (86/94) contextra-simd::simd_cross_validation simd_vs_scalar_u8_1_to_4097_unaligned
        PASS [   0.010s] (87/94) contextra-simd::simd_cross_validation test_s1_zero_vector_and_l2_norm
        PASS [   0.009s] (88/94) contextra-simd::simd_cross_validation test_s2_l2_distance_correctness
        PASS [   0.009s] (89/94) contextra-simd::simd_cross_validation test_s3_overflow_behavior
        PASS [   0.057s] (90/94) contextra-simd::simd_cross_validation simd_vs_scalar_euclidean_f32_bytes
        PASS [   0.061s] (91/94) contextra-simd::simd_cross_validation simd_vs_scalar_euclidean_f32
        PASS [   0.009s] (92/94) contextra-simd::simd_cross_validation test_simd_remainder_boundary_lengths_f32
        PASS [   0.009s] (93/94) contextra-simd::simd_cross_validation test_simd_remainder_boundary_lengths_u8
        PASS [   0.151s] (94/94) contextra-simd::simd_cross_validation test_s4_1000_pairs_equivalence_threshold
────────────
     Summary [   0.474s] 94 tests run: 93 passed, 1 failed, 0 skipped
        FAIL [   0.016s] (67/94) contextra-simd::kernel_ulp_randlaengen kernels_stimmen_mit_skalar_auf_randlaengen
error: test run failed
```

## `stress__simd__par_4` - FAIL

94 Tests (par#4), 1 rot, 1 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build]

```
        6.74374,
        4.848573,
        2.7017012,
        6.715945,
        0.04391764,
        3.4517045,
        0.50127536,
        4.94536,
        -3.1790597,
        -7.623809,
        -0.7754322,
        -1.0301888,
        -2.8954852,
        -6.126924,
        1.9066406,
        -6.3959813,
        3.1823797,
        -5.596211,
        1.7072037,
        3.9256387,
        -7.2238913,
        -2.3628833,
        -9.996021,
        3.1512299,
        -9.629884,
        3.9950666,
        -6.5092125,
        3.053589,
        2.9052296,
        -8.744634,
        -9.939591,
        2.8430407,
        0.05002937,
        -7.705119,
        3.108839,
        8.470235,
        -6.457504,
        8.439963,
        5.292919,
        4.776678,
        2.2027915,
        -4.4284844,
        3.800306,
        -6.296481,
        -3.4548225,
        -0.4132399,
        4.348882,
        -9.67631,
        -0.09966967,
        -4.708601,
        7.398719,
        4.105651,
        0.4694079,
        4.290792,
        2.9790318,
        4.1070223,
        -3.7805133,
        2.1423314,
        4.492268,
        2.0799396,
        5.098677,
        3.5991495,
        -0.9200391,
        -2.533968,
        -5.4342027,
        -5.7790203,
        4.134194,
        4.9934883,
        7.633824,
        6.0788097,
        -5.82528,
        -3.756851,
        -8.273628,
        -1.9510714,
        4.2288637,
        -4.9970446,
        -3.0118997,
        -0.7123341,
        -8.950613,
        0.9663541,
        0.8546078,
        3.2997603,
        -5.5914335,
        -8.363729,
        9.093347,
        -8.008147,
        4.1135836,
        -2.230369,
        0.23023185,
        -1.518791,
        -7.2674413,
        7.603011,
        3.8524008,
        -1.4559977,
        2.591767,
        -1.7974688,
        -9.4534,
        -0.3663691,
        1.3403022,
        -3.9098494,
        6.559844,
        -1.5409683,
        -1.6666543,
        7.430481,
        -7.888412,
        -1.2741983,
        -0.5310796,
        6.219632,
        7.967854,
        4.896872,
        1.1270161,
        9.710517,
        -7.149985,
        9.324074,
        7.328834,
        -7.18315,
        2.5753107,
        3.9508572,
        0.6346085,
        -7.5691924,
        -7.4830575,
        -2.8910544,
        5.7850943,
        -3.3397589,
        -5.4223075,
        -6.2506423,
        8.069135,
        -8.191318,
        -0.30134648,
        -5.862742,
        -1.0794585,
        1.2270265,
        -8.154527,
        9.99891,
        0.8533785,
        0.45027387,
        -6.308807,
        -1.103905,
        -6.3747263,
        5.8658876,
        -0.20881385,
        -6.3403435,
        8.87515,
        -7.199677,
        -7.407656,
        -2.143046,
        -0.8504871,
        7.5374966,
        6.4935637,
        -0.99067456,
        -6.7984104,
        1.1859927,
        -2.2801867,
        1.5031087,
        -9.172429,
        -8.681013,
        -9.609516,
        9.3357315,
        9.373669,
        0.785747,
        0.32123727,
        -1.1967348,
        1.9784132,
        6.760985,
        -8.945743,
        -3.9679515,
    ]
    successes: 0
    local rejects: 0
    global rejects: 0

    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.013s] (73/94) contextra-simd::quantized_and_mixed_precision_tests test_sq8_quantization_reconstruction_accuracy
        PASS [   0.012s] (74/94) contextra-simd::quantized_and_mixed_precision_tests test_u8_dot_product_large_range_values
        PASS [   0.013s] (75/94) contextra-simd::quantized_and_mixed_precision_tests test_u8_metrics_all_ones_inputs
        PASS [   0.015s] (76/94) contextra-simd::quantized_and_mixed_precision_tests test_normalized_vector_self_cosine_distance_is_zero
        PASS [   0.015s] (77/94) contextra-simd::quantized_and_mixed_precision_tests test_mixed_precision_dot_product_f32_u8_differential
        PASS [   0.015s] (78/94) contextra-simd::quantized_and_mixed_precision_tests test_u8_metrics_all_zero_inputs
        PASS [   0.027s] (79/94) contextra-simd::simd_cross_validation simd_vs_scalar_cosine_similarity_parts_u8
        PASS [   0.026s] (80/94) contextra-simd::simd_cross_validation simd_vs_scalar_dot_product_u8
        PASS [   0.025s] (81/94) contextra-simd::simd_cross_validation simd_vs_scalar_euclidean_sq_u8
        PASS [   0.036s] (82/94) contextra-simd::simd_cross_validation simd_vs_scalar_u8_1_to_4097_unaligned
        PASS [   0.012s] (83/94) contextra-simd::simd_cross_validation test_s1_zero_vector_and_l2_norm
        PASS [   0.011s] (84/94) contextra-simd::simd_cross_validation test_s3_overflow_behavior
        PASS [   0.012s] (85/94) contextra-simd::simd_cross_validation test_s2_l2_distance_correctness
        PASS [   0.083s] (86/94) contextra-simd::simd_cross_validation simd_vs_scalar_cosine_f32_bytes
        PASS [   0.086s] (87/94) contextra-simd::simd_cross_validation simd_vs_scalar_cosine_f32
        PASS [   0.080s] (88/94) contextra-simd::simd_cross_validation simd_vs_scalar_dot_product_f32_bytes
        PASS [   0.077s] (89/94) contextra-simd::simd_cross_validation simd_vs_scalar_euclidean_f32_bytes
        PASS [   0.082s] (90/94) contextra-simd::simd_cross_validation simd_vs_scalar_dot_product_f32
        PASS [   0.086s] (91/94) contextra-simd::simd_cross_validation simd_vs_scalar_euclidean_f32
        PASS [   0.014s] (92/94) contextra-simd::simd_cross_validation test_simd_remainder_boundary_lengths_f32
        PASS [   0.010s] (93/94) contextra-simd::simd_cross_validation test_simd_remainder_boundary_lengths_u8
        PASS [   0.154s] (94/94) contextra-simd::simd_cross_validation test_s4_1000_pairs_equivalence_threshold
────────────
     Summary [   0.364s] 94 tests run: 93 passed, 1 failed, 0 skipped
        FAIL [   0.022s] (72/94) contextra-simd::kernel_ulp_randlaengen kernels_stimmen_mit_skalar_auf_randlaengen
error: test run failed
```

## `stress__simd__t1_5` - FAIL

94 Tests (t1#5), 1 rot, 1 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build]

```
        0.50127536,
        4.94536,
        -3.1790597,
        -7.623809,
        -0.7754322,
        -1.0301888,
        -2.8954852,
        -6.126924,
        1.9066406,
        -6.3959813,
        3.1823797,
        -5.596211,
        1.7072037,
        3.9256387,
        -7.2238913,
        -2.3628833,
        -9.996021,
        3.1512299,
        -9.629884,
        3.9950666,
        -6.5092125,
        3.053589,
        2.9052296,
        -8.744634,
        -9.939591,
        2.8430407,
        0.05002937,
        -7.705119,
        3.108839,
        8.470235,
        -6.457504,
        8.439963,
        5.292919,
        4.776678,
        2.2027915,
        -4.4284844,
        3.800306,
        -6.296481,
        -3.4548225,
        -0.4132399,
        4.348882,
        -9.67631,
        -0.09966967,
        -4.708601,
        7.398719,
        4.105651,
        0.4694079,
        4.290792,
        2.9790318,
        4.1070223,
        -3.7805133,
        2.1423314,
        4.492268,
        2.0799396,
        5.098677,
        3.5991495,
        -0.9200391,
        -2.533968,
        -5.4342027,
        -5.7790203,
        4.134194,
        4.9934883,
        7.633824,
        6.0788097,
        -5.82528,
        -3.756851,
        -8.273628,
        -1.9510714,
        4.2288637,
        -4.9970446,
        -3.0118997,
        -0.7123341,
        -8.950613,
        0.9663541,
        0.8546078,
        3.2997603,
        -5.5914335,
        -8.363729,
        9.093347,
        -8.008147,
        4.1135836,
        -2.230369,
        0.23023185,
        -1.518791,
        -7.2674413,
        7.603011,
        3.8524008,
        -1.4559977,
        2.591767,
        -1.7974688,
        -9.4534,
        -0.3663691,
        1.3403022,
        -3.9098494,
        6.559844,
        -1.5409683,
        -1.6666543,
        7.430481,
        -7.888412,
        -1.2741983,
        -0.5310796,
        6.219632,
        7.967854,
        4.896872,
        1.1270161,
        9.710517,
        -7.149985,
        9.324074,
        7.328834,
        -7.18315,
        2.5753107,
        3.9508572,
        0.6346085,
        -7.5691924,
        -7.4830575,
        -2.8910544,
        5.7850943,
        -3.3397589,
        -5.4223075,
        -6.2506423,
        8.069135,
        -8.191318,
        -0.30134648,
        -5.862742,
        -1.0794585,
        1.2270265,
        -8.154527,
        9.99891,
        0.8533785,
        0.45027387,
        -6.308807,
        -1.103905,
        -6.3747263,
        5.8658876,
        -0.20881385,
        -6.3403435,
        8.87515,
        -7.199677,
        -7.407656,
        -2.143046,
        -0.8504871,
        7.5374966,
        6.4935637,
        -0.99067456,
        -6.7984104,
        1.1859927,
        -2.2801867,
        1.5031087,
        -9.172429,
        -8.681013,
        -9.609516,
        9.3357315,
        9.373669,
        0.785747,
        0.32123727,
        -1.1967348,
        1.9784132,
        6.760985,
        -8.945743,
        -3.9679515,
    ]
    successes: 0
    local rejects: 0
    global rejects: 0

    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.010s] (67/94) contextra-simd::no_finite_check_in_kernels kernels_und_dispatch_pruefen_nicht_auf_nan_inf
        PASS [   0.009s] (68/94) contextra-simd::quantized_and_mixed_precision_tests test_avx512_vnni_dpbusd_signed_unsigned_wrapping_semantics
        PASS [   0.009s] (69/94) contextra-simd::quantized_and_mixed_precision_tests test_cosine_similarity_parts_u8_varying_vector_magnitudes
        PASS [   0.010s] (70/94) contextra-simd::quantized_and_mixed_precision_tests test_dequantized_euclidean_distance_f32_u8
        PASS [   0.009s] (71/94) contextra-simd::quantized_and_mixed_precision_tests test_euclidean_distance_sq_f32_u8_per_dimension_alphas_and_mins
        PASS [   0.009s] (72/94) contextra-simd::quantized_and_mixed_precision_tests test_mixed_precision_cosine_similarity_parts_f32_u8
        PASS [   0.010s] (73/94) contextra-simd::quantized_and_mixed_precision_tests test_mixed_precision_dot_product_f32_u8_differential
        PASS [   0.009s] (74/94) contextra-simd::quantized_and_mixed_precision_tests test_normalized_vector_self_cosine_distance_is_zero
        PASS [   0.009s] (75/94) contextra-simd::quantized_and_mixed_precision_tests test_sq8_quantization_reconstruction_accuracy
        PASS [   0.009s] (76/94) contextra-simd::quantized_and_mixed_precision_tests test_u8_dot_product_large_range_values
        PASS [   0.009s] (77/94) contextra-simd::quantized_and_mixed_precision_tests test_u8_metrics_all_ones_inputs
        PASS [   0.009s] (78/94) contextra-simd::quantized_and_mixed_precision_tests test_u8_metrics_all_zero_inputs
        PASS [   0.059s] (79/94) contextra-simd::simd_cross_validation simd_vs_scalar_cosine_f32
        PASS [   0.058s] (80/94) contextra-simd::simd_cross_validation simd_vs_scalar_cosine_f32_bytes
        PASS [   0.018s] (81/94) contextra-simd::simd_cross_validation simd_vs_scalar_cosine_similarity_parts_u8
        PASS [   0.057s] (82/94) contextra-simd::simd_cross_validation simd_vs_scalar_dot_product_f32
        PASS [   0.058s] (83/94) contextra-simd::simd_cross_validation simd_vs_scalar_dot_product_f32_bytes
        PASS [   0.018s] (84/94) contextra-simd::simd_cross_validation simd_vs_scalar_dot_product_u8
        PASS [   0.056s] (85/94) contextra-simd::simd_cross_validation simd_vs_scalar_euclidean_f32
        PASS [   0.058s] (86/94) contextra-simd::simd_cross_validation simd_vs_scalar_euclidean_f32_bytes
        PASS [   0.019s] (87/94) contextra-simd::simd_cross_validation simd_vs_scalar_euclidean_sq_u8
        PASS [   0.026s] (88/94) contextra-simd::simd_cross_validation simd_vs_scalar_u8_1_to_4097_unaligned
        PASS [   0.009s] (89/94) contextra-simd::simd_cross_validation test_s1_zero_vector_and_l2_norm
        PASS [   0.009s] (90/94) contextra-simd::simd_cross_validation test_s2_l2_distance_correctness
        PASS [   0.009s] (91/94) contextra-simd::simd_cross_validation test_s3_overflow_behavior
        PASS [   0.151s] (92/94) contextra-simd::simd_cross_validation test_s4_1000_pairs_equivalence_threshold
        PASS [   0.010s] (93/94) contextra-simd::simd_cross_validation test_simd_remainder_boundary_lengths_f32
        PASS [   0.010s] (94/94) contextra-simd::simd_cross_validation test_simd_remainder_boundary_lengths_u8
────────────
     Summary [   1.386s] 94 tests run: 93 passed, 1 failed, 0 skipped
        FAIL [   0.015s] (66/94) contextra-simd::kernel_ulp_randlaengen kernels_stimmen_mit_skalar_auf_randlaengen
error: test run failed
```

## `stress__simd__t2n_6` - FAIL

94 Tests (t2n#6), 1 rot, 1 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build]

```
        0.50127536,
        4.94536,
        -3.1790597,
        -7.623809,
        -0.7754322,
        -1.0301888,
        -2.8954852,
        -6.126924,
        1.9066406,
        -6.3959813,
        3.1823797,
        -5.596211,
        1.7072037,
        3.9256387,
        -7.2238913,
        -2.3628833,
        -9.996021,
        3.1512299,
        -9.629884,
        3.9950666,
        -6.5092125,
        3.053589,
        2.9052296,
        -8.744634,
        -9.939591,
        2.8430407,
        0.05002937,
        -7.705119,
        3.108839,
        8.470235,
        -6.457504,
        8.439963,
        5.292919,
        4.776678,
        2.2027915,
        -4.4284844,
        3.800306,
        -6.296481,
        -3.4548225,
        -0.4132399,
        4.348882,
        -9.67631,
        -0.09966967,
        -4.708601,
        7.398719,
        4.105651,
        0.4694079,
        4.290792,
        2.9790318,
        4.1070223,
        -3.7805133,
        2.1423314,
        4.492268,
        2.0799396,
        5.098677,
        3.5991495,
        -0.9200391,
        -2.533968,
        -5.4342027,
        -5.7790203,
        4.134194,
        4.9934883,
        7.633824,
        6.0788097,
        -5.82528,
        -3.756851,
        -8.273628,
        -1.9510714,
        4.2288637,
        -4.9970446,
        -3.0118997,
        -0.7123341,
        -8.950613,
        0.9663541,
        0.8546078,
        3.2997603,
        -5.5914335,
        -8.363729,
        9.093347,
        -8.008147,
        4.1135836,
        -2.230369,
        0.23023185,
        -1.518791,
        -7.2674413,
        7.603011,
        3.8524008,
        -1.4559977,
        2.591767,
        -1.7974688,
        -9.4534,
        -0.3663691,
        1.3403022,
        -3.9098494,
        6.559844,
        -1.5409683,
        -1.6666543,
        7.430481,
        -7.888412,
        -1.2741983,
        -0.5310796,
        6.219632,
        7.967854,
        4.896872,
        1.1270161,
        9.710517,
        -7.149985,
        9.324074,
        7.328834,
        -7.18315,
        2.5753107,
        3.9508572,
        0.6346085,
        -7.5691924,
        -7.4830575,
        -2.8910544,
        5.7850943,
        -3.3397589,
        -5.4223075,
        -6.2506423,
        8.069135,
        -8.191318,
        -0.30134648,
        -5.862742,
        -1.0794585,
        1.2270265,
        -8.154527,
        9.99891,
        0.8533785,
        0.45027387,
        -6.308807,
        -1.103905,
        -6.3747263,
        5.8658876,
        -0.20881385,
        -6.3403435,
        8.87515,
        -7.199677,
        -7.407656,
        -2.143046,
        -0.8504871,
        7.5374966,
        6.4935637,
        -0.99067456,
        -6.7984104,
        1.1859927,
        -2.2801867,
        1.5031087,
        -9.172429,
        -8.681013,
        -9.609516,
        9.3357315,
        9.373669,
        0.785747,
        0.32123727,
        -1.1967348,
        1.9784132,
        6.760985,
        -8.945743,
        -3.9679515,
    ]
    successes: 0
    local rejects: 0
    global rejects: 0

    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.012s] (67/94) contextra-simd::no_finite_check_in_kernels kernels_und_dispatch_pruefen_nicht_auf_nan_inf
        PASS [   0.009s] (68/94) contextra-simd::quantized_and_mixed_precision_tests test_avx512_vnni_dpbusd_signed_unsigned_wrapping_semantics
        PASS [   0.009s] (69/94) contextra-simd::quantized_and_mixed_precision_tests test_cosine_similarity_parts_u8_varying_vector_magnitudes
        PASS [   0.010s] (70/94) contextra-simd::quantized_and_mixed_precision_tests test_euclidean_distance_sq_f32_u8_per_dimension_alphas_and_mins
        PASS [   0.010s] (71/94) contextra-simd::quantized_and_mixed_precision_tests test_mixed_precision_cosine_similarity_parts_f32_u8
        PASS [   0.011s] (72/94) contextra-simd::quantized_and_mixed_precision_tests test_dequantized_euclidean_distance_f32_u8
        PASS [   0.010s] (73/94) contextra-simd::quantized_and_mixed_precision_tests test_mixed_precision_dot_product_f32_u8_differential
        PASS [   0.009s] (74/94) contextra-simd::quantized_and_mixed_precision_tests test_sq8_quantization_reconstruction_accuracy
        PASS [   0.010s] (75/94) contextra-simd::quantized_and_mixed_precision_tests test_normalized_vector_self_cosine_distance_is_zero
        PASS [   0.009s] (76/94) contextra-simd::quantized_and_mixed_precision_tests test_u8_dot_product_large_range_values
        PASS [   0.009s] (77/94) contextra-simd::quantized_and_mixed_precision_tests test_u8_metrics_all_ones_inputs
        PASS [   0.010s] (78/94) contextra-simd::quantized_and_mixed_precision_tests test_u8_metrics_all_zero_inputs
        PASS [   0.019s] (79/94) contextra-simd::simd_cross_validation simd_vs_scalar_cosine_similarity_parts_u8
        PASS [   0.063s] (80/94) contextra-simd::simd_cross_validation simd_vs_scalar_cosine_f32_bytes
        PASS [   0.066s] (81/94) contextra-simd::simd_cross_validation simd_vs_scalar_cosine_f32
        PASS [   0.062s] (82/94) contextra-simd::simd_cross_validation simd_vs_scalar_dot_product_f32
        PASS [   0.061s] (83/94) contextra-simd::simd_cross_validation simd_vs_scalar_dot_product_f32_bytes
        PASS [   0.018s] (84/94) contextra-simd::simd_cross_validation simd_vs_scalar_dot_product_u8
        PASS [   0.019s] (85/94) contextra-simd::simd_cross_validation simd_vs_scalar_euclidean_sq_u8
        PASS [   0.026s] (86/94) contextra-simd::simd_cross_validation simd_vs_scalar_u8_1_to_4097_unaligned
        PASS [   0.009s] (87/94) contextra-simd::simd_cross_validation test_s1_zero_vector_and_l2_norm
        PASS [   0.009s] (88/94) contextra-simd::simd_cross_validation test_s2_l2_distance_correctness
        PASS [   0.009s] (89/94) contextra-simd::simd_cross_validation test_s3_overflow_behavior
        PASS [   0.059s] (90/94) contextra-simd::simd_cross_validation simd_vs_scalar_euclidean_f32
        PASS [   0.009s] (91/94) contextra-simd::simd_cross_validation test_simd_remainder_boundary_lengths_f32
        PASS [   0.058s] (92/94) contextra-simd::simd_cross_validation simd_vs_scalar_euclidean_f32_bytes
        PASS [   0.009s] (93/94) contextra-simd::simd_cross_validation test_simd_remainder_boundary_lengths_u8
        PASS [   0.150s] (94/94) contextra-simd::simd_cross_validation test_s4_1000_pairs_equivalence_threshold
────────────
     Summary [   0.468s] 94 tests run: 93 passed, 1 failed, 0 skipped
        FAIL [   0.016s] (66/94) contextra-simd::kernel_ulp_randlaengen kernels_stimmen_mit_skalar_auf_randlaengen
error: test run failed
```

## `stress__contextra__par_1` - FAIL

45 Tests (par#1), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build]

```

##### par#1: cargo nextest run --release -p contextra --locked --no-fail-fast --retries 0 --color never --status-level pass --no-tests pass --lib --test ps_kernfehler --test ps_speicher --test ps_ingest --test ps_loeschen --test api_surface --test key_provider
    Finished `release` profile [optimized] target(s) in 0.32s
────────────
 Nextest run ID 505f865b-37d5-449a-9b29-4964ed5d5b84 with nextest profile: default
    Starting 45 tests across 7 binaries
        PASS [   0.015s] ( 1/45) contextra builder::tests::debug_redacts_passphrase
        PASS [   0.015s] ( 2/45) contextra builder::tests::empty_path_rejected
        PASS [   0.015s] ( 3/45) contextra builder::tests::empty_passphrase_rejected
        PASS [   0.015s] ( 4/45) contextra builder::tests::empty_passphrase_checked_before_provider_probe
        PASS [   0.015s] ( 5/45) contextra builder::tests::remote_url_is_startup_error
        PASS [   0.031s] ( 6/45) contextra erase::tests::scan_needles_finds_needle_across_block_boundary
        PASS [   0.087s] ( 7/45) contextra ingest::tests::unreachable_provider_does_not_create_dim0_collection
        PASS [   0.103s] ( 8/45) contextra builder::tests::without_provider_is_disabled
        PASS [   0.103s] ( 9/45) contextra builder::tests::unreachable_provider_opens_degraded
        PASS [   0.368s] (10/45) contextra tests::missing_collection_is_not_found
        PASS [   0.646s] (11/45) contextra ingest::tests::mismatched_embed_batch_is_skipped
        PASS [   0.628s] (12/45) contextra tests::doctor_meldet_gesunde_instanz
        PASS [   0.010s] (13/45) contextra::api_surface contextra_hat_hoechstens_20_methoden
        PASS [   0.010s] (14/45) contextra::api_surface contextra_oberflaeche_ist_eingefroren
        PASS [   0.010s] (15/45) contextra::api_surface wal_inspect_ist_frei_exportiert
        PASS [   0.010s] (16/45) contextra::api_surface freie_funktion_verify_erased_bleibt_exportiert
        PASS [   0.010s] (17/45) contextra::api_surface wal_repair_ist_frei_exportiert
        PASS [   0.728s] (18/45) contextra ingest::tests::parallel_ingest_creates_collection_once
        PASS [   0.813s] (19/45) contextra ingest::tests::embedding_error_does_not_abort_retire
        PASS [   0.824s] (20/45) contextra tests::open_create_write_reopen
        PASS [   0.955s] (21/45) contextra ingest::tests::provider_bindet_nur_passende_collections
        PASS [   0.884s] (22/45) contextra tests::doctor_meldet_wal_verlust_und_cleanup_failed
        PASS [   0.530s] (23/45) contextra tests::recall_und_compact_ohne_provider
        PASS [   0.153s] (24/45) contextra::ps_kernfehler f04_open_legt_fehlendes_verzeichnis_an
        PASS [   0.586s] (25/45) contextra::ps_ingest ingest_entfernt_nur_im_eingelesenen_bereich
        PASS [   0.575s] (26/45) contextra::ps_ingest mehr_abschnitte_treffer_nur_passender_abschnitt_quelle_und_seite_erhalten
        PASS [   0.613s] (27/45) contextra::ps_kernfehler f02_abweichender_fingerprint_wird_abgelehnt
        PASS [   0.577s] (28/45) contextra::ps_kernfehler f03_deutsche_suche_findet_varianten
        PASS [   0.450s] (29/45) contextra::ps_kernfehler f06_close_gibt_sperre_frei_und_handles_melden_closed
        PASS [   0.474s] (30/45) contextra::ps_kernfehler f07_create_collection_bindet_nicht_um
        PASS [   0.515s] (31/45) contextra::ps_kernfehler f08_treffer_und_recall_tragen_quelle_und_seite
        PASS [   1.080s] (32/45) contextra::ps_ingest ordner_wird_idempotent_eingelesen
        PASS [   0.399s] (33/45) contextra::ps_kernfehler f14_nul_wird_abgelehnt
        PASS [   1.170s] (34/45) contextra::ps_kernfehler f05_any_ist_last_writer_wins
        PASS [   0.011s] (35/45) contextra::ps_loeschen verify_erased_rejects_empty_target
        PASS [   0.657s] (36/45) contextra::ps_loeschen ingest_retire_und_purge_entfernen_alle_bytes
        PASS [   0.516s] (37/45) contextra::ps_loeschen unbekannte_quelle_ist_not_found
        PASS [   1.844s] (38/45) contextra::key_provider builder_key_provider_und_change_passphrase
        PASS [   0.985s] (39/45) contextra::ps_loeschen encrypted_store_is_not_checkable
        PASS [   1.184s] (40/45) contextra::ps_loeschen delete_source_entfernt_auch_alte_fassungen
        PASS [   1.037s] (41/45) contextra::ps_loeschen short_text_is_not_reported_clean
        PASS [   0.719s] (42/45) contextra::ps_speicher compact_now_verdichtet_an_der_fassade
        PASS [   0.996s] (43/45) contextra::ps_loeschen weiches_loeschen_bleibt_bis_purge
        PASS [   1.337s] (44/45) contextra::ps_loeschen verify_erased_meldet_hardlink_klone_nach_erase
        FAIL [  31.660s] (45/45) contextra::ps_speicher f01_updates_lassen_den_speicher_nicht_wachsen
  stdout ───

    running 1 test
    test f01_updates_lassen_den_speicher_nicht_wachsen ... FAILED

    failures:

    failures:
        f01_updates_lassen_den_speicher_nicht_wachsen

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1 filtered out; finished in 31.64s

  stderr ───

    thread 'f01_updates_lassen_den_speicher_nicht_wachsen' panicked at crates/contextra/tests/ps_speicher.rs:81:5:
    Zunahme 46336 KiB
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

────────────
     Summary [  34.085s] 45 tests run: 44 passed, 1 failed, 0 skipped
        FAIL [  31.660s] (45/45) contextra::ps_speicher f01_updates_lassen_den_speicher_nicht_wachsen
error: test run failed
```

## `stress__adapt__par_1` - FAIL

0 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build]

```

##### par#1: cargo nextest run --release -p contextra-adapt --locked --no-fail-fast --retries 0 --color never --status-level pass --no-tests pass --lib
    Finished `release` profile [optimized] target(s) in 0.15s
────────────
 Nextest run ID 6b2c2015-d34b-457a-8d38-770bcd45730a with nextest profile: default
    Starting 0 tests across 1 binary
────────────
     Summary [   0.000s] 0 tests run: 0 passed, 0 skipped
```

## `stress__adapt__t1_2` - FAIL

0 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build]

```

##### t1#2: cargo nextest run --release -p contextra-adapt --locked --no-fail-fast --retries 0 --color never --status-level pass --no-tests pass --lib --test-threads 1
    Finished `release` profile [optimized] target(s) in 0.15s
────────────
 Nextest run ID e235ffca-e5f7-4366-8a2b-ba19be41b56f with nextest profile: default
    Starting 0 tests across 1 binary
────────────
     Summary [   0.000s] 0 tests run: 0 passed, 0 skipped
```

## `stress__adapt__t2n_3` - FAIL

0 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build]

```

##### t2n#3: cargo nextest run --release -p contextra-adapt --locked --no-fail-fast --retries 0 --color never --status-level pass --no-tests pass --lib --test-threads 4
    Finished `release` profile [optimized] target(s) in 0.15s
────────────
 Nextest run ID 4d267bfa-865d-433f-b252-86f4bf8869d3 with nextest profile: default
    Starting 0 tests across 1 binary
────────────
     Summary [   0.000s] 0 tests run: 0 passed, 0 skipped
```

## `stress__bench__par_1` - FAIL

41 Tests (par#1), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build]

```

##### par#1: cargo nextest run --release -p contextra-bench --locked --no-fail-fast --retries 0 --color never --status-level pass --no-tests pass --lib --bin compare-baseline --bin contextra-bench --bin r1-measure --bin scale-100k --test compare_baseline_test --test r1_measure_smoke --test scale_100k_smoke
    Finished `release` profile [optimized] target(s) in 0.27s
────────────
 Nextest run ID 77d689ce-1076-4e4a-af0c-02b7110686a9 with nextest profile: default
    Starting 41 tests across 8 binaries
        PASS [   0.013s] ( 1/41) contextra-bench compare::tests::test_compare_metrics_happy_path_equal
        PASS [   0.013s] ( 2/41) contextra-bench compare::tests::test_compare_metrics_nan_and_inf_detection
        PASS [   0.013s] ( 3/41) contextra-bench compare::tests::test_compare_metrics_within_threshold_passes
        PASS [   0.013s] ( 4/41) contextra-bench adapters::tests::adapter_trait_liefert_nur_echte_treffer
        PASS [   0.013s] ( 5/41) contextra-bench compare::tests::test_compare_metrics_invalid_threshold
        PASS [   0.013s] ( 6/41) contextra-bench compare::tests::test_compare_metrics_missing_section
        PASS [   0.014s] ( 7/41) contextra-bench compare::tests::test_compare_metrics_improvement_emits_info
        PASS [   0.014s] ( 8/41) contextra-bench compare::tests::test_compare_metrics_regression_exceeds_threshold
        PASS [   0.014s] ( 9/41) contextra-bench matrix::tests::test_matrix_weighted_rrf_uses_engine_fusion
        PASS [   0.014s] (10/41) contextra-bench compare::tests::test_compare_metrics_zero_baseline
        PASS [   0.014s] (11/41) contextra-bench metrics::tests::test_latency_percentiles_hand_calculated
        PASS [   0.013s] (12/41) contextra-bench metrics::tests::test_recall_at_k_hand_calculated
        PASS [   0.013s] (13/41) contextra-bench metrics::tests::test_ndcg_at_k_hand_calculated
        PASS [   0.013s] (14/41) contextra-bench metrics::tests::test_mrr_at_k_hand_calculated
        PASS [   0.013s] (15/41) contextra-bench r1::tests::fragen_sind_genug_eindeutig_und_deutsch
        PASS [   0.014s] (16/41) contextra-bench r1::tests::dir_total_bytes_summiert_rekursiv
        PASS [   0.013s] (17/41) contextra-bench r1::tests::nur_anker_enthalten_kompositum
        PASS [   0.013s] (18/41) contextra-bench r1::tests::perzentile_nearest_rank
        PASS [   0.013s] (19/41) contextra-bench r1::tests::proc_io_und_smaps_parse_und_live
        PASS [   0.013s] (20/41) contextra-bench r1::tests::status_nie_erreicht_ohne_r1
        PASS [   0.014s] (21/41) contextra-bench r1::tests::host_erkennung
        PASS [   0.014s] (22/41) contextra-bench r1::tests::proc_status_liefert_rss
        PASS [   0.014s] (23/41) contextra-bench r1::tests::wal_bytes_summiert_segmente_rekursiv
        PASS [   0.014s] (24/41) contextra-bench regression_gate::tests::test_regression_gate_error_cases
        PASS [   0.013s] (25/41) contextra-bench::compare_baseline_test test_missing_metric_sections_triggers_regression
        PASS [   0.013s] (26/41) contextra-bench::compare_baseline_test test_nan_inf_metric_values_trigger_regression
        PASS [   0.014s] (27/41) contextra-bench regression_gate::tests::test_regression_gate_fails_on_drop
        PASS [   0.012s] (28/41) contextra-bench::compare_baseline_test test_simulated_current_10pp_below_baseline_triggers_regression
        PASS [   0.012s] (29/41) contextra-bench::compare_baseline_test test_simulated_current_above_baseline_emits_info_no_regression
        PASS [   0.014s] (30/41) contextra-bench regression_gate::tests::test_regression_gate_passes_when_equal
        PASS [   0.014s] (31/41) contextra-bench::compare_baseline_test test_compare_metrics_files_errors
        PASS [   0.014s] (32/41) contextra-bench regression_gate::tests::test_regression_gate_updates_baseline
        PASS [   0.014s] (33/41) contextra-bench::compare_baseline_test test_zero_baseline_cases
        PASS [   0.014s] (34/41) contextra-bench::compare_baseline_test test_simulated_current_within_tolerance_passes
        PASS [   0.015s] (35/41) contextra-bench::bin/contextra-bench tests::skipped_reranking_is_not_reported_as_zero_recall
        PASS [   0.015s] (36/41) contextra-bench::bin/contextra-bench tests::test_create_synthetic_corpus_integrity
        PASS [   1.069s] (37/41) contextra-bench::bin/contextra-bench tests::test_benchmark_scenarios_execution
        FAIL [   1.542s] (38/41) contextra-bench::r1_measure_smoke bericht_vollstaendig_und_ohne_r1_ungeprueft
  stdout ───

    running 1 test
    build fertig in 1.1 s, RSS nach Ingest 9.4 MiB, Start mit WAL-Rest: false
    R1 bestätigt: false | Host: 8 CPUs, 10120436 KiB RAM, fs Some("ext4")
    Start mit WAL-Rest: false (0 Bytes auf der Platte), Abfragen: 30
    rss_nach_oeffnen                    8.488 MiB    (Pflicht 1024, Ziel 512) → Ungeprüft auf R1
    rss_nach_ingest                     9.434 MiB    (Pflicht 1024, Ziel 512) → Ungeprüft auf R1
    rss_nach_abfragen                   9.238 MiB    (Pflicht 1024, Ziel 512) → Ungeprüft auf R1
    rss_spitze_vmhwm                    9.238 MiB    (Pflicht 1024, Ziel 512) → Ungeprüft auf R1
    kaltstart_bis_erste_suche           0.021 s      (Pflicht 5, Ziel 2) → Ungeprüft auf R1
    oeffnen_ms                         17.428 ms     (Pflicht 5000, Ziel 1500) → Ungeprüft auf R1
    oeffnen_engine_ms                  17.414 ms     (Pflicht 5000, Ziel 1500) → Ungeprüft auf R1
    erste_suche_ms                      2.988 ms     (Pflicht 100, Ziel 20) → Ungeprüft auf R1
    write_amplification               179.755 x      (Pflicht 6, Ziel 3.5) → Ungeprüft auf R1
    space_amplification                 4.416 x      (Pflicht 4, Ziel 2.5) → Ungeprüft auf R1
    bm25_p50                            0.112 ms     (Pflicht 10, Ziel 10) → Ungeprüft auf R1
    bm25_p95                            0.264 ms     (Pflicht 30, Ziel 30) → Ungeprüft auf R1
    top1_nutzlast_median              393.000 Byte   (Pflicht 2048, Ziel 2048) → Ungeprüft auf R1
    top1_trefferquote                   1.000 Anteil (Pflicht 0.95, Ziel 0.95) → Ungeprüft auf R1
    recall_at_10                        1.000 Anteil (Pflicht 0.95, Ziel 0.95) → Ungeprüft auf R1
    pss_anon_nach_oeffnen               1.605 MiB    (Pflicht 512, Ziel 400) → Ungeprüft auf R1
    test bericht_vollstaendig_und_ohne_r1_ungeprueft ... FAILED

    failures:

    failures:
        bericht_vollstaendig_und_ohne_r1_ungeprueft

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2 filtered out; finished in 1.53s

  stderr ───

    thread 'bericht_vollstaendig_und_ohne_r1_ungeprueft' panicked at benchmarks/contextra-bench/tests/r1_measure_smoke.rs:28:5:
    assertion `left == right` failed
      left: 16
     right: 15
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   1.547s] (39/41) contextra-bench::r1_measure_smoke behauptung_ohne_r1_hardware_wird_abgelehnt
        PASS [   1.790s] (40/41) contextra-bench::r1_measure_smoke start_mit_wal_rest_hat_wal_bytes_im_bericht
        PASS [   4.218s] (41/41) contextra-bench::scale_100k_smoke test_scale_100k_smoke
────────────
     Summary [   4.273s] 41 tests run: 40 passed, 1 failed, 0 skipped
        FAIL [   1.542s] (38/41) contextra-bench::r1_measure_smoke bericht_vollstaendig_und_ohne_r1_ungeprueft
error: test run failed
```

## `stress__bench__t1_2` - FAIL

41 Tests (t1#2), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build]

```

##### t1#2: cargo nextest run --release -p contextra-bench --locked --no-fail-fast --retries 0 --color never --status-level pass --no-tests pass --lib --bin compare-baseline --bin contextra-bench --bin r1-measure --bin scale-100k --test compare_baseline_test --test r1_measure_smoke --test scale_100k_smoke --test-threads 1
    Finished `release` profile [optimized] target(s) in 0.27s
────────────
 Nextest run ID 12af5ad3-5081-4496-b995-16f73dadaeca with nextest profile: default
    Starting 41 tests across 8 binaries
        PASS [   0.009s] ( 1/41) contextra-bench adapters::tests::adapter_trait_liefert_nur_echte_treffer
        PASS [   0.009s] ( 2/41) contextra-bench compare::tests::test_compare_metrics_happy_path_equal
        PASS [   0.009s] ( 3/41) contextra-bench compare::tests::test_compare_metrics_improvement_emits_info
        PASS [   0.009s] ( 4/41) contextra-bench compare::tests::test_compare_metrics_invalid_threshold
        PASS [   0.009s] ( 5/41) contextra-bench compare::tests::test_compare_metrics_missing_section
        PASS [   0.009s] ( 6/41) contextra-bench compare::tests::test_compare_metrics_nan_and_inf_detection
        PASS [   0.009s] ( 7/41) contextra-bench compare::tests::test_compare_metrics_regression_exceeds_threshold
        PASS [   0.009s] ( 8/41) contextra-bench compare::tests::test_compare_metrics_within_threshold_passes
        PASS [   0.009s] ( 9/41) contextra-bench compare::tests::test_compare_metrics_zero_baseline
        PASS [   0.009s] (10/41) contextra-bench matrix::tests::test_matrix_weighted_rrf_uses_engine_fusion
        PASS [   0.009s] (11/41) contextra-bench metrics::tests::test_latency_percentiles_hand_calculated
        PASS [   0.009s] (12/41) contextra-bench metrics::tests::test_mrr_at_k_hand_calculated
        PASS [   0.009s] (13/41) contextra-bench metrics::tests::test_ndcg_at_k_hand_calculated
        PASS [   0.009s] (14/41) contextra-bench metrics::tests::test_recall_at_k_hand_calculated
        PASS [   0.010s] (15/41) contextra-bench r1::tests::dir_total_bytes_summiert_rekursiv
        PASS [   0.009s] (16/41) contextra-bench r1::tests::fragen_sind_genug_eindeutig_und_deutsch
        PASS [   0.009s] (17/41) contextra-bench r1::tests::host_erkennung
        PASS [   0.009s] (18/41) contextra-bench r1::tests::nur_anker_enthalten_kompositum
        PASS [   0.009s] (19/41) contextra-bench r1::tests::perzentile_nearest_rank
        PASS [   0.010s] (20/41) contextra-bench r1::tests::proc_io_und_smaps_parse_und_live
        PASS [   0.010s] (21/41) contextra-bench r1::tests::proc_status_liefert_rss
        PASS [   0.009s] (22/41) contextra-bench r1::tests::status_nie_erreicht_ohne_r1
        PASS [   0.010s] (23/41) contextra-bench r1::tests::wal_bytes_summiert_segmente_rekursiv
        PASS [   0.010s] (24/41) contextra-bench regression_gate::tests::test_regression_gate_error_cases
        PASS [   0.010s] (25/41) contextra-bench regression_gate::tests::test_regression_gate_fails_on_drop
        PASS [   0.010s] (26/41) contextra-bench regression_gate::tests::test_regression_gate_passes_when_equal
        PASS [   0.010s] (27/41) contextra-bench regression_gate::tests::test_regression_gate_updates_baseline
        PASS [   0.010s] (28/41) contextra-bench::compare_baseline_test test_compare_metrics_files_errors
        PASS [   0.009s] (29/41) contextra-bench::compare_baseline_test test_missing_metric_sections_triggers_regression
        PASS [   0.009s] (30/41) contextra-bench::compare_baseline_test test_nan_inf_metric_values_trigger_regression
        PASS [   0.009s] (31/41) contextra-bench::compare_baseline_test test_simulated_current_10pp_below_baseline_triggers_regression
        PASS [   0.009s] (32/41) contextra-bench::compare_baseline_test test_simulated_current_above_baseline_emits_info_no_regression
        PASS [   0.009s] (33/41) contextra-bench::compare_baseline_test test_simulated_current_within_tolerance_passes
        PASS [   0.009s] (34/41) contextra-bench::compare_baseline_test test_zero_baseline_cases
        PASS [   1.088s] (35/41) contextra-bench::r1_measure_smoke behauptung_ohne_r1_hardware_wird_abgelehnt
        FAIL [   0.984s] (36/41) contextra-bench::r1_measure_smoke bericht_vollstaendig_und_ohne_r1_ungeprueft
  stdout ───

    running 1 test
    build fertig in 0.7 s, RSS nach Ingest 9.2 MiB, Start mit WAL-Rest: false
    R1 bestätigt: false | Host: 8 CPUs, 10120436 KiB RAM, fs Some("ext4")
    Start mit WAL-Rest: false (0 Bytes auf der Platte), Abfragen: 30
    rss_nach_oeffnen                    8.637 MiB    (Pflicht 1024, Ziel 512) → Ungeprüft auf R1
    rss_nach_ingest                     9.230 MiB    (Pflicht 1024, Ziel 512) → Ungeprüft auf R1
    rss_nach_abfragen                   9.348 MiB    (Pflicht 1024, Ziel 512) → Ungeprüft auf R1
    rss_spitze_vmhwm                    9.348 MiB    (Pflicht 1024, Ziel 512) → Ungeprüft auf R1
    kaltstart_bis_erste_suche           0.018 s      (Pflicht 5, Ziel 2) → Ungeprüft auf R1
    oeffnen_ms                         14.419 ms     (Pflicht 5000, Ziel 1500) → Ungeprüft auf R1
    oeffnen_engine_ms                  14.405 ms     (Pflicht 5000, Ziel 1500) → Ungeprüft auf R1
    erste_suche_ms                      3.002 ms     (Pflicht 100, Ziel 20) → Ungeprüft auf R1
    write_amplification               179.755 x      (Pflicht 6, Ziel 3.5) → Ungeprüft auf R1
    space_amplification                 4.416 x      (Pflicht 4, Ziel 2.5) → Ungeprüft auf R1
    bm25_p50                            0.071 ms     (Pflicht 10, Ziel 10) → Ungeprüft auf R1
    bm25_p95                            0.196 ms     (Pflicht 30, Ziel 30) → Ungeprüft auf R1
    top1_nutzlast_median              393.000 Byte   (Pflicht 2048, Ziel 2048) → Ungeprüft auf R1
    top1_trefferquote                   1.000 Anteil (Pflicht 0.95, Ziel 0.95) → Ungeprüft auf R1
    recall_at_10                        1.000 Anteil (Pflicht 0.95, Ziel 0.95) → Ungeprüft auf R1
    pss_anon_nach_oeffnen               1.586 MiB    (Pflicht 512, Ziel 400) → Ungeprüft auf R1
    test bericht_vollstaendig_und_ohne_r1_ungeprueft ... FAILED

    failures:

    failures:
        bericht_vollstaendig_und_ohne_r1_ungeprueft

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2 filtered out; finished in 0.98s

  stderr ───

    thread 'bericht_vollstaendig_und_ohne_r1_ungeprueft' panicked at benchmarks/contextra-bench/tests/r1_measure_smoke.rs:28:5:
    assertion `left == right` failed
      left: 16
     right: 15
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   1.068s] (37/41) contextra-bench::r1_measure_smoke start_mit_wal_rest_hat_wal_bytes_im_bericht
        PASS [   4.046s] (38/41) contextra-bench::scale_100k_smoke test_scale_100k_smoke
        PASS [   0.010s] (39/41) contextra-bench::bin/contextra-bench tests::skipped_reranking_is_not_reported_as_zero_recall
        PASS [   0.614s] (40/41) contextra-bench::bin/contextra-bench tests::test_benchmark_scenarios_execution
        PASS [   0.015s] (41/41) contextra-bench::bin/contextra-bench tests::test_create_synthetic_corpus_integrity
────────────
     Summary [   8.150s] 41 tests run: 40 passed, 1 failed, 0 skipped
        FAIL [   0.984s] (36/41) contextra-bench::r1_measure_smoke bericht_vollstaendig_und_ohne_r1_ungeprueft
error: test run failed
```

## `stress__bench__t2n_3` - FAIL

41 Tests (t2n#3), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build]

```

##### t2n#3: cargo nextest run --release -p contextra-bench --locked --no-fail-fast --retries 0 --color never --status-level pass --no-tests pass --lib --bin compare-baseline --bin contextra-bench --bin r1-measure --bin scale-100k --test compare_baseline_test --test r1_measure_smoke --test scale_100k_smoke --test-threads 4
    Finished `release` profile [optimized] target(s) in 0.27s
────────────
 Nextest run ID dfe4b4b0-f259-46db-8fb7-d407c69bccbe with nextest profile: default
    Starting 41 tests across 8 binaries
        PASS [   0.010s] ( 1/41) contextra-bench adapters::tests::adapter_trait_liefert_nur_echte_treffer
        PASS [   0.010s] ( 2/41) contextra-bench compare::tests::test_compare_metrics_improvement_emits_info
        PASS [   0.010s] ( 3/41) contextra-bench compare::tests::test_compare_metrics_invalid_threshold
        PASS [   0.011s] ( 4/41) contextra-bench compare::tests::test_compare_metrics_happy_path_equal
        PASS [   0.010s] ( 5/41) contextra-bench compare::tests::test_compare_metrics_missing_section
        PASS [   0.010s] ( 6/41) contextra-bench compare::tests::test_compare_metrics_nan_and_inf_detection
        PASS [   0.010s] ( 7/41) contextra-bench compare::tests::test_compare_metrics_within_threshold_passes
        PASS [   0.010s] ( 8/41) contextra-bench compare::tests::test_compare_metrics_regression_exceeds_threshold
        PASS [   0.010s] ( 9/41) contextra-bench compare::tests::test_compare_metrics_zero_baseline
        PASS [   0.010s] (10/41) contextra-bench metrics::tests::test_mrr_at_k_hand_calculated
        PASS [   0.010s] (11/41) contextra-bench metrics::tests::test_latency_percentiles_hand_calculated
        PASS [   0.010s] (12/41) contextra-bench matrix::tests::test_matrix_weighted_rrf_uses_engine_fusion
        PASS [   0.010s] (13/41) contextra-bench metrics::tests::test_ndcg_at_k_hand_calculated
        PASS [   0.010s] (14/41) contextra-bench metrics::tests::test_recall_at_k_hand_calculated
        PASS [   0.010s] (15/41) contextra-bench r1::tests::fragen_sind_genug_eindeutig_und_deutsch
        PASS [   0.011s] (16/41) contextra-bench r1::tests::dir_total_bytes_summiert_rekursiv
        PASS [   0.010s] (17/41) contextra-bench r1::tests::host_erkennung
        PASS [   0.010s] (18/41) contextra-bench r1::tests::nur_anker_enthalten_kompositum
        PASS [   0.010s] (19/41) contextra-bench r1::tests::perzentile_nearest_rank
        PASS [   0.010s] (20/41) contextra-bench r1::tests::proc_io_und_smaps_parse_und_live
        PASS [   0.010s] (21/41) contextra-bench r1::tests::proc_status_liefert_rss
        PASS [   0.010s] (22/41) contextra-bench r1::tests::status_nie_erreicht_ohne_r1
        PASS [   0.011s] (23/41) contextra-bench r1::tests::wal_bytes_summiert_segmente_rekursiv
        PASS [   0.011s] (24/41) contextra-bench regression_gate::tests::test_regression_gate_error_cases
        PASS [   0.011s] (25/41) contextra-bench regression_gate::tests::test_regression_gate_passes_when_equal
        PASS [   0.010s] (26/41) contextra-bench::compare_baseline_test test_compare_metrics_files_errors
        PASS [   0.010s] (27/41) contextra-bench regression_gate::tests::test_regression_gate_updates_baseline
        PASS [   0.011s] (28/41) contextra-bench regression_gate::tests::test_regression_gate_fails_on_drop
        PASS [   0.010s] (29/41) contextra-bench::compare_baseline_test test_simulated_current_above_baseline_emits_info_no_regression
        PASS [   0.010s] (30/41) contextra-bench::compare_baseline_test test_missing_metric_sections_triggers_regression
        PASS [   0.010s] (31/41) contextra-bench::compare_baseline_test test_simulated_current_10pp_below_baseline_triggers_regression
        PASS [   0.010s] (32/41) contextra-bench::compare_baseline_test test_nan_inf_metric_values_trigger_regression
        PASS [   0.010s] (33/41) contextra-bench::compare_baseline_test test_zero_baseline_cases
        PASS [   0.010s] (34/41) contextra-bench::compare_baseline_test test_simulated_current_within_tolerance_passes
        FAIL [   1.308s] (35/41) contextra-bench::r1_measure_smoke bericht_vollstaendig_und_ohne_r1_ungeprueft
  stdout ───

    running 1 test
    build fertig in 0.9 s, RSS nach Ingest 9.2 MiB, Start mit WAL-Rest: false
    R1 bestätigt: false | Host: 8 CPUs, 10120436 KiB RAM, fs Some("ext4")
    Start mit WAL-Rest: false (0 Bytes auf der Platte), Abfragen: 30
    rss_nach_oeffnen                    8.637 MiB    (Pflicht 1024, Ziel 512) → Ungeprüft auf R1
    rss_nach_ingest                     9.203 MiB    (Pflicht 1024, Ziel 512) → Ungeprüft auf R1
    rss_nach_abfragen                   9.453 MiB    (Pflicht 1024, Ziel 512) → Ungeprüft auf R1
    rss_spitze_vmhwm                    9.453 MiB    (Pflicht 1024, Ziel 512) → Ungeprüft auf R1
    kaltstart_bis_erste_suche           0.018 s      (Pflicht 5, Ziel 2) → Ungeprüft auf R1
    oeffnen_ms                         14.922 ms     (Pflicht 5000, Ziel 1500) → Ungeprüft auf R1
    oeffnen_engine_ms                  14.907 ms     (Pflicht 5000, Ziel 1500) → Ungeprüft auf R1
    erste_suche_ms                      3.065 ms     (Pflicht 100, Ziel 20) → Ungeprüft auf R1
    write_amplification               179.755 x      (Pflicht 6, Ziel 3.5) → Ungeprüft auf R1
    space_amplification                 4.416 x      (Pflicht 4, Ziel 2.5) → Ungeprüft auf R1
    bm25_p50                            0.081 ms     (Pflicht 10, Ziel 10) → Ungeprüft auf R1
    bm25_p95                            0.218 ms     (Pflicht 30, Ziel 30) → Ungeprüft auf R1
    top1_nutzlast_median              393.000 Byte   (Pflicht 2048, Ziel 2048) → Ungeprüft auf R1
    top1_trefferquote                   1.000 Anteil (Pflicht 0.95, Ziel 0.95) → Ungeprüft auf R1
    recall_at_10                        1.000 Anteil (Pflicht 0.95, Ziel 0.95) → Ungeprüft auf R1
    pss_anon_nach_oeffnen               1.609 MiB    (Pflicht 512, Ziel 400) → Ungeprüft auf R1
    test bericht_vollstaendig_und_ohne_r1_ungeprueft ... FAILED

    failures:

    failures:
        bericht_vollstaendig_und_ohne_r1_ungeprueft

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 2 filtered out; finished in 1.30s

  stderr ───

    thread 'bericht_vollstaendig_und_ohne_r1_ungeprueft' panicked at benchmarks/contextra-bench/tests/r1_measure_smoke.rs:28:5:
    assertion `left == right` failed
      left: 16
     right: 15
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.010s] (36/41) contextra-bench::bin/contextra-bench tests::skipped_reranking_is_not_reported_as_zero_recall
        PASS [   1.337s] (37/41) contextra-bench::r1_measure_smoke behauptung_ohne_r1_hardware_wird_abgelehnt
        PASS [   0.014s] (38/41) contextra-bench::bin/contextra-bench tests::test_create_synthetic_corpus_integrity
        PASS [   1.582s] (39/41) contextra-bench::r1_measure_smoke start_mit_wal_rest_hat_wal_bytes_im_bericht
        PASS [   1.031s] (40/41) contextra-bench::bin/contextra-bench tests::test_benchmark_scenarios_execution
        PASS [   4.502s] (41/41) contextra-bench::scale_100k_smoke test_scale_100k_smoke
────────────
     Summary [   4.596s] 41 tests run: 40 passed, 1 failed, 0 skipped
        FAIL [   1.308s] (35/41) contextra-bench::r1_measure_smoke bericht_vollstaendig_und_ohne_r1_ungeprueft
error: test run failed
```

## `stress__e2e__par_1` - FAIL

7 Tests (par#1), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build]

```

##### par#1: cargo nextest run --release -p contextra-e2e --locked --no-fail-fast --retries 0 --color never --status-level pass --no-tests pass --features acceptance --lib --test e2e
    Finished `release` profile [optimized] target(s) in 0.16s
────────────
 Nextest run ID 5feb9beb-ec08-4a1a-9c83-7575ae0dc9a9 with nextest profile: default
    Starting 7 tests across 2 binaries
        PASS [  11.841s] (1/7) contextra-e2e::e2e e2e_2_degraded_then_backfill
        PASS [  11.883s] (2/7) contextra-e2e::e2e e2e_1_mcp_delete_removes_all_chunks
        FAIL [  11.932s] (3/7) contextra-e2e::e2e e2e_3_kill_during_bulk_ingest
  stdout ───

    running 1 test
    test e2e_3_kill_during_bulk_ingest ... FAILED

    failures:

    failures:
        e2e_3_kill_during_bulk_ingest

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 6 filtered out; finished in 11.92s

  stderr ───
    Error: "contextra [\"search\", \"kopfaaaa\", \"--json\"]: exit status: 3\nstderr: contextra: Not found: collection not found: default\nHinweis: Ziel prüfen oder zuerst anlegen"

        PASS [  12.873s] (4/7) contextra-e2e::e2e e2e_2_permanent_embed_error_stops_backfill
        PASS [  14.341s] (5/7) contextra-e2e::e2e e2e_exit_codes_entsprechen_d110
        PASS [  18.914s] (6/7) contextra-e2e::e2e e2e_0_pdf_docx
        PASS [  18.943s] (7/7) contextra-e2e::e2e e2e_0_ingest_search_delete_restart
────────────
     Summary [  18.944s] 7 tests run: 6 passed, 1 failed, 0 skipped
        FAIL [  11.932s] (3/7) contextra-e2e::e2e e2e_3_kill_during_bulk_ingest
error: test run failed
```

## `stress__e2e__t1_2` - FAIL

7 Tests (t1#2), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build]

```

##### t1#2: cargo nextest run --release -p contextra-e2e --locked --no-fail-fast --retries 0 --color never --status-level pass --no-tests pass --features acceptance --lib --test e2e --test-threads 1
    Finished `release` profile [optimized] target(s) in 0.17s
────────────
 Nextest run ID f20b0d44-e881-4fb4-94d8-7729e6201f59 with nextest profile: default
    Starting 7 tests across 2 binaries
        PASS [   7.880s] (1/7) contextra-e2e::e2e e2e_0_ingest_search_delete_restart
        PASS [   6.906s] (2/7) contextra-e2e::e2e e2e_0_pdf_docx
        PASS [   2.312s] (3/7) contextra-e2e::e2e e2e_1_mcp_delete_removes_all_chunks
        PASS [   1.966s] (4/7) contextra-e2e::e2e e2e_2_degraded_then_backfill
        PASS [   2.583s] (5/7) contextra-e2e::e2e e2e_2_permanent_embed_error_stops_backfill
        FAIL [   2.763s] (6/7) contextra-e2e::e2e e2e_3_kill_during_bulk_ingest
  stdout ───

    running 1 test
    test e2e_3_kill_during_bulk_ingest ... FAILED

    failures:

    failures:
        e2e_3_kill_during_bulk_ingest

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 6 filtered out; finished in 2.75s

  stderr ───
    Error: "contextra [\"search\", \"kopfaaaa\", \"--json\"]: exit status: 3\nstderr: contextra: Not found: collection not found: default\nHinweis: Ziel prüfen oder zuerst anlegen"

        PASS [   4.168s] (7/7) contextra-e2e::e2e e2e_exit_codes_entsprechen_d110
────────────
     Summary [  28.580s] 7 tests run: 6 passed, 1 failed, 0 skipped
        FAIL [   2.763s] (6/7) contextra-e2e::e2e e2e_3_kill_during_bulk_ingest
error: test run failed
```

## `stress__e2e__t2n_3` - FAIL

7 Tests (t2n#3), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build]

```

##### t2n#3: cargo nextest run --release -p contextra-e2e --locked --no-fail-fast --retries 0 --color never --status-level pass --no-tests pass --features acceptance --lib --test e2e --test-threads 4
    Finished `release` profile [optimized] target(s) in 0.16s
────────────
 Nextest run ID 45103a01-6f1a-41bf-b01c-bd47ab0cacad with nextest profile: default
    Starting 7 tests across 2 binaries
        PASS [   7.733s] (1/7) contextra-e2e::e2e e2e_1_mcp_delete_removes_all_chunks
        PASS [   7.791s] (2/7) contextra-e2e::e2e e2e_2_degraded_then_backfill
        FAIL [   4.922s] (3/7) contextra-e2e::e2e e2e_3_kill_during_bulk_ingest
  stdout ───

    running 1 test
    test e2e_3_kill_during_bulk_ingest ... FAILED

    failures:

    failures:
        e2e_3_kill_during_bulk_ingest

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 6 filtered out; finished in 4.91s

  stderr ───
    Error: "contextra [\"search\", \"kopfaaaa\", \"--json\"]: exit status: 3\nstderr: contextra: Not found: collection not found: default\nHinweis: Ziel prüfen oder zuerst anlegen"

        PASS [   5.960s] (4/7) contextra-e2e::e2e e2e_2_permanent_embed_error_stops_backfill
        PASS [   4.316s] (5/7) contextra-e2e::e2e e2e_exit_codes_entsprechen_d110
        PASS [  18.652s] (6/7) contextra-e2e::e2e e2e_0_ingest_search_delete_restart
        PASS [  18.671s] (7/7) contextra-e2e::e2e e2e_0_pdf_docx
────────────
     Summary [  18.672s] 7 tests run: 6 passed, 1 failed, 0 skipped
        FAIL [   4.922s] (3/7) contextra-e2e::e2e e2e_3_kill_during_bulk_ingest
error: test run failed
```

## `bench__bench__competitive_kv` - FAIL

12 Benchmarks x 3 Lauf/Laeufe (12 Einheiten, benchmark) | INVALID: aktives Swap-Thrashing waehrend Messung (8589 Seiten)

```
##### Lauf 2/3 Einheit=e_recovery_time_1m/Contextra-LSM_unclean_wal_rest/1000000: <REPO>/target/release/deps/competitive_kv-66045780afa8efbc --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^e_recovery_time_1m/Contextra\-LSM_unclean_wal_rest/1000000$
Gnuplot not found, using plotters backend
Messmedium gültig: <REPO>/evidence/bench-20261217T164344Z-f9e595156/tmp
Benchmarking e_recovery_time_1m/Contextra-LSM_unclean_wal_rest/1000000
Benchmarking e_recovery_time_1m/Contextra-LSM_unclean_wal_rest/1000000: Warming up for 1.0000 s

Warning: Unable to complete 10 samples in 2.0s. You may wish to increase target time to 2.4s or enable flat sampling.
Benchmarking e_recovery_time_1m/Contextra-LSM_unclean_wal_rest/1000000: Collecting 10 samples in estimated 2.3757 s (55 iterations)
Benchmarking e_recovery_time_1m/Contextra-LSM_unclean_wal_rest/1000000: Analyzing
e_recovery_time_1m/Contextra-LSM_unclean_wal_rest/1000000
                        time:   [43.145 ms 43.805 ms 44.225 ms]
                        thrpt:  [22.612 Melem/s 22.828 Melem/s 23.178 Melem/s]
Found 1 outliers among 10 measurements (10.00%)
  1 (10.00%) low mild


##### Lauf 2/3 Einheit=e_recovery_time_1m/redb/1000000: <REPO>/target/release/deps/competitive_kv-66045780afa8efbc --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^e_recovery_time_1m/redb/1000000$
Gnuplot not found, using plotters backend
Messmedium gültig: <REPO>/evidence/bench-20261217T164344Z-f9e595156/tmp
Benchmarking e_recovery_time_1m/redb/1000000
Benchmarking e_recovery_time_1m/redb/1000000: Warming up for 1.0000 s
Benchmarking e_recovery_time_1m/redb/1000000: Collecting 10 samples in estimated 2.8828 s (165 iterations)
Benchmarking e_recovery_time_1m/redb/1000000: Analyzing
e_recovery_time_1m/redb/1000000
                        time:   [4.3316 ms 5.3323 ms 6.2001 ms]
                        thrpt:  [161.29 Melem/s 187.53 Melem/s 230.86 Melem/s]
Found 3 outliers among 10 measurements (30.00%)
  2 (20.00%) low mild
  1 (10.00%) high mild


##### Lauf 3/3 Einheit=a_sequential_write_1m/Contextra-LSM/1000000: <REPO>/target/release/deps/competitive_kv-66045780afa8efbc --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^a_sequential_write_1m/Contextra\-LSM/1000000$
Gnuplot not found, using plotters backend
Benchmarking a_sequential_write_1m/Contextra-LSM/1000000
Benchmarking a_sequential_write_1m/Contextra-LSM/1000000: Warming up for 1.0000 s
Messmedium gültig: <REPO>/evidence/bench-20261217T164344Z-f9e595156/tmp

Warning: Unable to complete 10 samples in 2.0s. You may wish to increase target time to 112.9s.
Benchmarking a_sequential_write_1m/Contextra-LSM/1000000: Collecting 10 samples in estimated 112.86 s (10 iterations)
Benchmarking a_sequential_write_1m/Contextra-LSM/1000000: Analyzing
a_sequential_write_1m/Contextra-LSM/1000000
                        time:   [7.1440 s 7.3458 s 7.5279 s]
                        thrpt:  [132.84 Kelem/s 136.13 Kelem/s 139.98 Kelem/s]


##### Lauf 3/3 Einheit=a_sequential_write_1m/redb/1000000: <REPO>/target/release/deps/competitive_kv-66045780afa8efbc --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^a_sequential_write_1m/redb/1000000$
Gnuplot not found, using plotters backend
Benchmarking a_sequential_write_1m/redb/1000000
Benchmarking a_sequential_write_1m/redb/1000000: Warming up for 1.0000 s
Messmedium gültig: <REPO>/evidence/bench-20261217T164344Z-f9e595156/tmp

Warning: Unable to complete 10 samples in 2.0s. You may wish to increase target time to 87.1s.
Benchmarking a_sequential_write_1m/redb/1000000: Collecting 10 samples in estimated 87.065 s (10 iterations)
Benchmarking a_sequential_write_1m/redb/1000000: Analyzing
a_sequential_write_1m/redb/1000000
                        time:   [6.6077 s 6.7596 s 6.9267 s]
                        thrpt:  [144.37 Kelem/s 147.94 Kelem/s 151.34 Kelem/s]


##### Lauf 3/3 Einheit=b_random_read_100k/Contextra-LSM/100000: <REPO>/target/release/deps/competitive_kv-66045780afa8efbc --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^b_random_read_100k/Contextra\-LSM/100000$
Gnuplot not found, using plotters backend
Messmedium gültig: <REPO>/evidence/bench-20261217T164344Z-f9e595156/tmp
Benchmarking b_random_read_100k/Contextra-LSM/100000
Benchmarking b_random_read_100k/Contextra-LSM/100000: Warming up for 1.0000 s

Warning: Unable to complete 10 samples in 2.0s. You may wish to increase target time to 3.6s.
Benchmarking b_random_read_100k/Contextra-LSM/100000: Collecting 10 samples in estimated 3.6474 s (10 iterations)
Benchmarking b_random_read_100k/Contextra-LSM/100000: Analyzing
b_random_read_100k/Contextra-LSM/100000
                        time:   [294.86 ms 295.61 ms 296.41 ms]
                        thrpt:  [337.37 Kelem/s 338.29 Kelem/s 339.15 Kelem/s]


##### Lauf 3/3 Einheit=b_random_read_100k/redb/100000: <REPO>/target/release/deps/competitive_kv-66045780afa8efbc --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^b_random_read_100k/redb/100000$
Gnuplot not found, using plotters backend
Messmedium gültig: <REPO>/evidence/bench-20261217T164344Z-f9e595156/tmp
Benchmarking b_random_read_100k/redb/100000
Benchmarking b_random_read_100k/redb/100000: Warming up for 1.0000 s

Warning: Unable to complete 10 samples in 2.0s. You may wish to increase target time to 2.0s.
Benchmarking b_random_read_100k/redb/100000: Collecting 10 samples in estimated 2.0334 s (10 iterations)
Benchmarking b_random_read_100k/redb/100000: Analyzing
b_random_read_100k/redb/100000
                        time:   [179.76 ms 180.23 ms 180.84 ms]
                        thrpt:  [552.97 Kelem/s 554.86 Kelem/s 556.29 Kelem/s]
Found 2 outliers among 10 measurements (20.00%)
  2 (20.00%) high severe


##### Lauf 3/3 Einheit=c_mixed_50_50_10k/Contextra-LSM/10000: <REPO>/target/release/deps/competitive_kv-66045780afa8efbc --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^c_mixed_50_50_10k/Contextra\-LSM/10000$
Gnuplot not found, using plotters backend
Messmedium gültig: <REPO>/evidence/bench-20261217T164344Z-f9e595156/tmp
Benchmarking c_mixed_50_50_10k/Contextra-LSM/10000
Benchmarking c_mixed_50_50_10k/Contextra-LSM/10000: Warming up for 1.0000 s

Warning: Unable to complete 10 samples in 2.0s. You may wish to increase target time to 16.2s.
Benchmarking c_mixed_50_50_10k/Contextra-LSM/10000: Collecting 10 samples in estimated 16.223 s (10 iterations)
Benchmarking c_mixed_50_50_10k/Contextra-LSM/10000: Analyzing
c_mixed_50_50_10k/Contextra-LSM/10000
                        time:   [297.61 ms 320.09 ms 345.09 ms]
                        thrpt:  [28.978 Kelem/s 31.242 Kelem/s 33.601 Kelem/s]


##### Lauf 3/3 Einheit=c_mixed_50_50_10k/redb/10000: <REPO>/target/release/deps/competitive_kv-66045780afa8efbc --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^c_mixed_50_50_10k/redb/10000$
Gnuplot not found, using plotters backend
Messmedium gültig: <REPO>/evidence/bench-20261217T164344Z-f9e595156/tmp
Benchmarking c_mixed_50_50_10k/redb/10000
Benchmarking c_mixed_50_50_10k/redb/10000: Warming up for 1.0000 s

Warning: Unable to complete 10 samples in 2.0s. You may wish to increase target time to 12.7s.
Benchmarking c_mixed_50_50_10k/redb/10000: Collecting 10 samples in estimated 12.741 s (10 iterations)
Benchmarking c_mixed_50_50_10k/redb/10000: Analyzing
c_mixed_50_50_10k/redb/10000
                        time:   [741.44 ms 798.72 ms 860.84 ms]
                        thrpt:  [11.617 Kelem/s 12.520 Kelem/s 13.487 Kelem/s]


##### Lauf 3/3 Einheit=d_scan_10k_range/Contextra-LSM/10000: <REPO>/target/release/deps/competitive_kv-66045780afa8efbc --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^d_scan_10k_range/Contextra\-LSM/10000$
Gnuplot not found, using plotters backend
Messmedium gültig: <REPO>/evidence/bench-20261217T164344Z-f9e595156/tmp
Benchmarking d_scan_10k_range/Contextra-LSM/10000
Benchmarking d_scan_10k_range/Contextra-LSM/10000: Warming up for 1.0000 s
Benchmarking d_scan_10k_range/Contextra-LSM/10000: Collecting 10 samples in estimated 2.2207 s (385 iterations)
Benchmarking d_scan_10k_range/Contextra-LSM/10000: Analyzing
d_scan_10k_range/Contextra-LSM/10000
                        time:   [5.7503 ms 5.7570 ms 5.7642 ms]
                        thrpt:  [1.7349 Melem/s 1.7370 Melem/s 1.7390 Melem/s]


##### Lauf 3/3 Einheit=d_scan_10k_range/redb_borrowed/10000: <REPO>/target/release/deps/competitive_kv-66045780afa8efbc --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^d_scan_10k_range/redb_borrowed/10000$
Gnuplot not found, using plotters backend
Messmedium gültig: <REPO>/evidence/bench-20261217T164344Z-f9e595156/tmp
Benchmarking d_scan_10k_range/redb_borrowed/10000
Benchmarking d_scan_10k_range/redb_borrowed/10000: Warming up for 1.0000 s
Benchmarking d_scan_10k_range/redb_borrowed/10000: Collecting 10 samples in estimated 2.0568 s (1210 iterations)
Benchmarking d_scan_10k_range/redb_borrowed/10000: Analyzing
d_scan_10k_range/redb_borrowed/10000
                        time:   [1.6764 ms 1.6778 ms 1.6790 ms]
                        thrpt:  [5.9558 Melem/s 5.9602 Melem/s 5.9652 Melem/s]
Found 1 outliers among 10 measurements (10.00%)
  1 (10.00%) low mild


##### Lauf 3/3 Einheit=d_scan_10k_range/redb_copied/10000: <REPO>/target/release/deps/competitive_kv-66045780afa8efbc --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^d_scan_10k_range/redb_copied/10000$
Gnuplot not found, using plotters backend
Messmedium gültig: <REPO>/evidence/bench-20261217T164344Z-f9e595156/tmp
Benchmarking d_scan_10k_range/redb_copied/10000
Benchmarking d_scan_10k_range/redb_copied/10000: Warming up for 1.0000 s
Benchmarking d_scan_10k_range/redb_copied/10000: Collecting 10 samples in estimated 2.0476 s (440 iterations)
Benchmarking d_scan_10k_range/redb_copied/10000: Analyzing
d_scan_10k_range/redb_copied/10000
                        time:   [4.6627 ms 4.6845 ms 4.7074 ms]
                        thrpt:  [2.1243 Melem/s 2.1347 Melem/s 2.1447 Melem/s]
Found 2 outliers among 10 measurements (20.00%)
  2 (20.00%) high mild


##### Lauf 3/3 Einheit=e_recovery_time_1m/Contextra-LSM_clean_close/1000000: <REPO>/target/release/deps/competitive_kv-66045780afa8efbc --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^e_recovery_time_1m/Contextra\-LSM_clean_close/1000000$
Gnuplot not found, using plotters backend
Messmedium gültig: <REPO>/evidence/bench-20261217T164344Z-f9e595156/tmp
Benchmarking e_recovery_time_1m/Contextra-LSM_clean_close/1000000
Benchmarking e_recovery_time_1m/Contextra-LSM_clean_close/1000000: Warming up for 1.0000 s
Benchmarking e_recovery_time_1m/Contextra-LSM_clean_close/1000000: Collecting 10 samples in estimated 2.2169 s (385 iterations)
Benchmarking e_recovery_time_1m/Contextra-LSM_clean_close/1000000: Analyzing
e_recovery_time_1m/Contextra-LSM_clean_close/1000000
                        time:   [4.5298 ms 4.5419 ms 4.5535 ms]
                        thrpt:  [219.61 Melem/s 220.17 Melem/s 220.76 Melem/s]
Found 1 outliers among 10 measurements (10.00%)
  1 (10.00%) high severe


##### Lauf 3/3 Einheit=e_recovery_time_1m/Contextra-LSM_unclean_wal_rest/1000000: <REPO>/target/release/deps/competitive_kv-66045780afa8efbc --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^e_recovery_time_1m/Contextra\-LSM_unclean_wal_rest/1000000$
Gnuplot not found, using plotters backend
Messmedium gültig: <REPO>/evidence/bench-20261217T164344Z-f9e595156/tmp
Benchmarking e_recovery_time_1m/Contextra-LSM_unclean_wal_rest/1000000
Benchmarking e_recovery_time_1m/Contextra-LSM_unclean_wal_rest/1000000: Warming up for 1.0000 s

Warning: Unable to complete 10 samples in 2.0s. You may wish to increase target time to 2.3s or enable flat sampling.
Benchmarking e_recovery_time_1m/Contextra-LSM_unclean_wal_rest/1000000: Collecting 10 samples in estimated 2.2929 s (55 iterations)
Benchmarking e_recovery_time_1m/Contextra-LSM_unclean_wal_rest/1000000: Analyzing
e_recovery_time_1m/Contextra-LSM_unclean_wal_rest/1000000
                        time:   [41.371 ms 42.067 ms 42.912 ms]
                        thrpt:  [23.304 Melem/s 23.772 Melem/s 24.172 Melem/s]
Found 1 outliers among 10 measurements (10.00%)
  1 (10.00%) low mild


##### Lauf 3/3 Einheit=e_recovery_time_1m/redb/1000000: <REPO>/target/release/deps/competitive_kv-66045780afa8efbc --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^e_recovery_time_1m/redb/1000000$
Gnuplot not found, using plotters backend
Messmedium gültig: <REPO>/evidence/bench-20261217T164344Z-f9e595156/tmp
Benchmarking e_recovery_time_1m/redb/1000000
Benchmarking e_recovery_time_1m/redb/1000000: Warming up for 1.0000 s
Benchmarking e_recovery_time_1m/redb/1000000: Collecting 10 samples in estimated 2.2094 s (110 iterations)
Benchmarking e_recovery_time_1m/redb/1000000: Analyzing
e_recovery_time_1m/redb/1000000
                        time:   [3.6658 ms 3.9802 ms 4.4009 ms]
                        thrpt:  [227.22 Melem/s 251.24 Melem/s 272.79 Melem/s]
Found 1 outliers among 10 measurements (10.00%)
  1 (10.00%) high mild

```

## `bench__graph__csr_traversal_bench` - FAIL

rc=101 (0 Benchmarks gesichert)

```

##### Lauf 1/3 Einheit=ALL: <REPO>/target/release/deps/csr_traversal_bench-8a5da1c18766f4ba --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot
Gnuplot not found, using plotters backend

thread 'main' panicked at crates/contextra-graph/benches/csr_traversal_bench.rs:57:18:
called `Result::unwrap()` on an `Err` value: InvalidInput("EntityId 0 is reserved and cannot be used")
stack backtrace:
note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.
```

## `harness_scale__2000` - FAIL

rc=1 2 Intervalle, erreicht=2000 | Reopen-Messung fehlt

```
$ <REPO>/target/release/scale-100k --docs 2000 --step 1000 --dim 128 --seed 42 --out <REPO>/evidence/bench-20261217T164344Z-f9e595156/harness/scale__2000.json
# cwd=<REPO>/evidence/bench-20261217T164344Z-f9e595156/harness/work_scale__2000 wiederholungen=1 timeout=7200s speicherlimit=6.0GiB TMPDIR=<REPO>/evidence/bench-20261217T164344Z-f9e595156/tmp

[1000/2000 docs] Insert: 450.7 docs/s | Search p50: 187572 ns, p95: 209343 ns, p99: 321803 ns | RSS: 10 MB | settle 0s (ok) | hybrid p50: 353202 ns, p99: 445265 ns | recall@10 1.000
[2000/2000 docs] Insert: 428.6 docs/s | Search p50: 301736 ns, p95: 324007 ns, p99: 336080 ns | RSS: 13 MB | settle 0s (ok) | hybrid p50: 647935 ns, p99: 830977 ns | recall@10 1.000
Error: Storage("erasure io error")
```

## `harness_scale__10000` - FAIL

rc=1 5 Intervalle, erreicht=10000 | Reopen-Messung fehlt

```
$ <REPO>/target/release/scale-100k --docs 10000 --step 2000 --dim 128 --seed 42 --out <REPO>/evidence/bench-20261217T164344Z-f9e595156/harness/scale__10000.json
# cwd=<REPO>/evidence/bench-20261217T164344Z-f9e595156/harness/work_scale__10000 wiederholungen=1 timeout=7200s speicherlimit=6.0GiB TMPDIR=<REPO>/evidence/bench-20261217T164344Z-f9e595156/tmp

[2000/10000 docs] Insert: 331.3 docs/s | Search p50: 303128 ns, p95: 341390 ns, p99: 371296 ns | RSS: 13 MB | settle 0s (ok) | hybrid p50: 643396 ns, p99: 829626 ns | recall@10 1.000
[4000/10000 docs] Insert: 317.5 docs/s | Search p50: 537047 ns, p95: 574697 ns, p99: 606106 ns | RSS: 20 MB | settle 0s (ok) | hybrid p50: 1232650 ns, p99: 1567068 ns | recall@10 1.000
[6000/10000 docs] Insert: 421.4 docs/s | Search p50: 671739 ns, p95: 758632 ns, p99: 786805 ns | RSS: 26 MB | settle 0s (ok) | hybrid p50: 1324382 ns, p99: 1611461 ns | recall@10 1.000
[8000/10000 docs] Insert: 330.6 docs/s | Search p50: 800039 ns, p95: 873217 ns, p99: 910838 ns | RSS: 32 MB | settle 0s (ok) | hybrid p50: 1664581 ns, p99: 2008526 ns | recall@10 1.000
[10000/10000 docs] Insert: 437.3 docs/s | Search p50: 934783 ns, p95: 1004623 ns, p99: 1010744 ns | RSS: 38 MB | settle 0s (ok) | hybrid p50: 2323075 ns, p99: 2418133 ns | recall@10 1.000
Error: Storage("erasure io error")
```

## `harness_scale__30000` - FAIL

rc=1 3 Intervalle, erreicht=30000 | Reopen-Messung fehlt

```
$ <REPO>/target/release/scale-100k --docs 30000 --step 10000 --dim 128 --seed 42 --out <REPO>/evidence/bench-20261217T164344Z-f9e595156/harness/scale__30000.json
# cwd=<REPO>/evidence/bench-20261217T164344Z-f9e595156/harness/work_scale__30000 wiederholungen=1 timeout=7200s speicherlimit=6.0GiB TMPDIR=<REPO>/evidence/bench-20261217T164344Z-f9e595156/tmp

[10000/30000 docs] Insert: 373.5 docs/s | Search p50: 948488 ns, p95: 988833 ns, p99: 1027335 ns | RSS: 37 MB | settle 0s (ok) | hybrid p50: 2021720 ns, p99: 2464340 ns | recall@10 1.000
[20000/30000 docs] Insert: 416.0 docs/s | Search p50: 1704606 ns, p95: 1811956 ns, p99: 1865557 ns | RSS: 83 MB | settle 60s (ok) | hybrid p50: 4202027 ns, p99: 4665526 ns | recall@10 1.000
[30000/30000 docs] Insert: 434.3 docs/s | Search p50: 6148546 ns, p95: 6430685 ns, p99: 6883063 ns | RSS: 131 MB | settle 106s (ok) | hybrid p50: 6012621 ns, p99: 6406941 ns | recall@10 1.000
Error: Storage("erasure io error")
```

## `loom__store` - FAIL

ATTRAPPE: 15 Loom-Tests gruen, pruefen aber nicht den Produktionscode: loom_gate: definiert Mock-/Model-Struktur statt echter Typen

```
   Compiling zeroize_derive v1.5.0
   Compiling thiserror-impl v2.0.20
   Compiling rustversion v1.0.23
   Compiling rustix v1.1.6
   Compiling crossbeam-utils v0.8.22
   Compiling scopeguard v1.2.0
   Compiling bytes v1.12.1
   Compiling cpufeatures v0.2.17
   Compiling crc32fast v1.5.1
   Compiling lock_api v0.4.14
   Compiling zeroize v1.9.0
   Compiling tracing v0.1.44
   Compiling regex-automata v0.4.18
   Compiling ppv-lite86 v0.2.21
   Compiling inout v0.1.4
   Compiling constant_time_eq v0.4.2
   Compiling arrayvec v0.7.8
   Compiling cpufeatures v0.3.1
   Compiling linux-raw-sys v0.12.1
   Compiling autocfg v1.5.1
   Compiling crossbeam-epoch v0.9.20
   Compiling bitflags v2.13.1
   Compiling num-traits v0.2.19
   Compiling cipher v0.4.4
   Compiling parking_lot v0.12.5
   Compiling errno v0.3.14
   Compiling log v0.4.34
   Compiling crossbeam-deque v0.8.7
   Compiling twox-hash v2.1.2
   Compiling getrandom v0.4.3
   Compiling signal-hook-registry v1.4.8
   Compiling contextra-types v0.1.0 (<REPO>/crates/contextra-types)
   Compiling generator v0.8.9
   Compiling rand_core v0.9.5
   Compiling universal-hash v0.5.1
   Compiling tokio-macros v2.7.2
   Compiling socket2 v0.6.5
   Compiling mio v1.2.2
   Compiling opaque-debug v0.3.1
   Compiling either v1.18.0
   Compiling base64ct v1.8.3
   Compiling lazy_static v1.5.0
   Compiling rayon-core v1.13.0
   Compiling sharded-slab v0.1.7
   Compiling password-hash v0.5.0
   Compiling polyval v0.6.2
   Compiling tokio v1.54.1
   Compiling contextra-ports v0.1.0 (<REPO>/crates/contextra-ports)
   Compiling tracing-log v0.2.0
   Compiling ctr v0.9.2
   Compiling aes v0.8.4
   Compiling matchers v0.2.0
   Compiling rand_chacha v0.3.1
   Compiling blake2 v0.10.6
   Compiling hmac v0.12.1
   Compiling half v2.7.1
   Compiling aead v0.5.2
   Compiling ahash v0.8.12
   Compiling thread_local v1.1.10
   Compiling anstyle v1.0.14
   Compiling ciborium-io v0.2.2
   Compiling clap_lex v1.1.0
   Compiling plotters-backend v0.3.7
   Compiling fastrand v2.5.0
   Compiling nu-ansi-term v0.50.3
   Compiling tracing-subscriber v0.3.23
   Compiling tempfile v3.27.0
   Compiling plotters-svg v0.3.7
   Compiling clap_builder v4.6.6
   Compiling ciborium-ll v0.2.2
   Compiling aes-gcm-siv v0.11.1
   Compiling hkdf v0.12.4
   Compiling argon2 v0.5.3
   Compiling rand v0.8.8
   Compiling itertools v0.10.5
   Compiling sha2 v0.10.9
   Compiling futures-executor v0.3.34
   Compiling wait-timeout v0.2.1
   Compiling memmap2 v0.9.11
   Compiling fnv v1.0.7
   Compiling quick-error v1.2.3
   Compiling same-file v1.0.6
   Compiling scoped-tls v1.0.1
   Compiling redb v2.6.3
   Compiling bit-vec v0.8.0
   Compiling cast v0.3.0
   Compiling criterion-plot v0.5.0
   Compiling bit-set v0.8.0
   Compiling walkdir v2.5.0
   Compiling loom v0.7.2
   Compiling rusty-fork v0.3.1
   Compiling contextra-sys v0.1.0 (<REPO>/crates/contextra-sys)
   Compiling futures v0.3.34
   Compiling contextra-crypto v0.1.0 (<REPO>/crates/contextra-crypto)
   Compiling rayon v1.12.0
   Compiling clap v4.6.6
   Compiling ciborium v0.2.2
   Compiling plotters v0.3.7
   Compiling tokio-util v0.7.19
   Compiling rand_xorshift v0.4.0
   Compiling rand v0.9.5
   Compiling rand_chacha v0.9.0
   Compiling regex v1.13.1
   Compiling tinytemplate v1.2.1
   Compiling is-terminal v0.4.17
   Compiling oorandom v11.1.5
   Compiling anes v0.1.6
   Compiling unarray v0.1.4
   Compiling proptest v1.11.0
   Compiling criterion v0.5.1
   Compiling contextra-store v0.1.0 (<REPO>/crates/contextra-store)
warning: unused import: `real_fs::sync_written`
  --> crates/contextra-store/src/io_seam.rs:12:16
   |
12 | pub(crate) use real_fs::sync_written;
   |                ^^^^^^^^^^^^^^^^^^^^^
   |
   = note: `#[warn(unused_imports)]` on by default

warning: `contextra-store` (lib) generated 1 warning (run `cargo fix --lib -p contextra-store` to apply 1 suggestion)
   Compiling contextra-testkit v0.1.0 (<REPO>/crates/contextra-testkit)
    Finished `release` profile [optimized] target(s) in 2m 31s
     Running tests/loom_budget.rs (target/loom/release/deps/loom_budget-dcb0c41e534fb2a4)

running 1 test
test loom_settle_never_opens_a_gap_for_over_admission ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


##### loom_gate: LOOM_MAX_PREEMPTIONS=2 cargo test --release -p contextra-store --locked --no-fail-fast --features fault-injection --test loom_gate
warning: unused import: `real_fs::sync_written`
  --> crates/contextra-store/src/io_seam.rs:12:16
   |
12 | pub(crate) use real_fs::sync_written;
   |                ^^^^^^^^^^^^^^^^^^^^^
   |
   = note: `#[warn(unused_imports)]` on by default

warning: `contextra-store` (lib) generated 1 warning (run `cargo fix --lib -p contextra-store` to apply 1 suggestion)
   Compiling contextra-store v0.1.0 (<REPO>/crates/contextra-store)
    Finished `release` profile [optimized] target(s) in 13.61s
     Running tests/loom_gate.rs (target/loom/release/deps/loom_gate-2de45928e558fb8a)

running 3 tests
test loom_gate_fail_closed_stays_active_under_concurrent_install ... ok
test loom_gate_published_restriction_is_visible_to_later_readers ... ok
test loom_merge_flush_sweep_and_pending_drain_preserve_manifest_files ... ok

test result: ok. 3 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.07s


##### loom_sync_facade: LOOM_MAX_PREEMPTIONS=2 cargo test --release -p contextra-store --locked --no-fail-fast --features fault-injection --test loom_sync_facade
warning: unused import: `real_fs::sync_written`
  --> crates/contextra-store/src/io_seam.rs:12:16
   |
12 | pub(crate) use real_fs::sync_written;
   |                ^^^^^^^^^^^^^^^^^^^^^
   |
   = note: `#[warn(unused_imports)]` on by default

warning: `contextra-store` (lib) generated 1 warning (run `cargo fix --lib -p contextra-store` to apply 1 suggestion)
   Compiling contextra-store v0.1.0 (<REPO>/crates/contextra-store)
    Finished `release` profile [optimized] target(s) in 17.81s
     Running tests/loom_sync_facade.rs (target/loom/release/deps/loom_sync_facade-1f6b770e0a4c38b3)

running 1 test
test loom_mutex_verliert_kein_inkrement ... ok

test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s


##### loom_txn: LOOM_MAX_PREEMPTIONS=2 cargo test --release -p contextra-store --locked --no-fail-fast --features fault-injection --test loom_txn
warning: unused import: `real_fs::sync_written`
  --> crates/contextra-store/src/io_seam.rs:12:16
   |
12 | pub(crate) use real_fs::sync_written;
   |                ^^^^^^^^^^^^^^^^^^^^^
   |
   = note: `#[warn(unused_imports)]` on by default

warning: `contextra-store` (lib) generated 1 warning (run `cargo fix --lib -p contextra-store` to apply 1 suggestion)
   Compiling contextra-store v0.1.0 (<REPO>/crates/contextra-store)
    Finished `release` profile [optimized] target(s) in 18.94s
     Running tests/txn/loom_snapshot_registry.rs (target/loom/release/deps/loom_txn-f34874cef4cb079c)

running 10 tests
test loom_tests::test_loom_rejected_stage_kv_is_never_visible ... ok
test loom_tests::test_loom_l3_caller_cancel_does_not_abort_queued_apply ... ok
test loom_tests::test_loom_stage_kv_vs_reap_kv_leaves_no_tracking ... ok
test loom_tests::test_loom_min_never_exceeds_retained_pin_during_churn ... ok
test loom_tests::test_loom_tx_buffer_stage_drain_vs_reap_no_budget_drift ... ok
test loom_tests::test_loom_snapshot_registry_concurrent_register_release ... ok
test loom_tests::test_loom_snapshot_registry_duplicate_sequence_lifetime ... ok
test loom_tests::test_loom_l2_applier_publication_order_and_poison ... ok
test loom_tests::test_loom_l1_pin_current_vs_publish_and_gc_horizon ... ok
test loom_tests::test_loom_revoke_vs_guard_drop_and_manual_pin ... ok

test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.30s

```

## `loom__testkit` - FAIL

ATTRAPPE: 8 Loom-Tests gruen, pruefen aber nicht den Produktionscode: loom_erasure: importiert keinen Produktionscode (contextra_testkit)

```

##### loom_erasure: LOOM_MAX_PREEMPTIONS=2 cargo test --release -p contextra-testkit --locked --no-fail-fast --test loom_erasure
   Compiling proc-macro2 v1.0.107
   Compiling quote v1.0.47
   Compiling unicode-ident v1.0.24
   Compiling cfg-if v1.0.4
   Compiling libc v0.2.189
   Compiling syn v3.0.4
   Compiling syn v2.0.119
   Compiling shlex v2.0.1
   Compiling find-msvc-tools v0.1.11
   Compiling cc v1.4.4
   Compiling once_cell v1.21.4
   Compiling serde_core v1.0.229
   Compiling pin-project-lite v0.2.17
   Compiling zerocopy v0.8.56
   Compiling zerocopy-derive v0.8.56
   Compiling zmij v1.0.23
   Compiling serde v1.0.229
   Compiling serde_derive v1.0.229
   Compiling getrandom v0.3.4
   Compiling crossbeam-utils v0.8.22
   Compiling regex-syntax v0.8.11
   Compiling serde_json v1.0.157
   Compiling futures-core v0.3.34
   Compiling memchr v2.8.3
   Compiling futures-sink v0.3.34
   Compiling autocfg v1.5.1
   Compiling itoa v1.0.18
   Compiling crossbeam-epoch v0.9.20
   Compiling rustversion v1.0.23
   Compiling num-traits v0.2.19
   Compiling regex-automata v0.4.18
   Compiling blake3 v1.8.7
   Compiling tracing-core v0.1.36
   Compiling futures-macro v0.3.34
   Compiling crossbeam-deque v0.8.7
   Compiling thiserror v2.0.20
   Compiling getrandom v0.4.3
   Compiling crc32fast v1.5.1
   Compiling smallvec v1.15.2
   Compiling rustix v1.1.6
   Compiling futures-task v0.3.34
   Compiling slab v0.4.12
   Compiling futures-util v0.3.34
   Compiling rand_core v0.9.5
   Compiling tracing-attributes v0.1.31
   Compiling thiserror-impl v2.0.20
   Compiling bitflags v2.13.1
   Compiling bytes v1.12.1
   Compiling cpufeatures v0.3.1
   Compiling log v0.4.34
   Compiling constant_time_eq v0.4.2
   Compiling parking_lot_core v0.9.12
   Compiling linux-raw-sys v0.12.1
   Compiling either v1.18.0
   Compiling arrayvec v0.7.8
   Compiling rayon-core v1.13.0
   Compiling tracing v0.1.44
   Compiling generator v0.8.9
   Compiling half v2.7.1
   Compiling anstyle v1.0.14
   Compiling twox-hash v2.1.2
   Compiling plotters-backend v0.3.7
   Compiling ciborium-io v0.2.2
   Compiling clap_lex v1.1.0
   Compiling scopeguard v1.2.0
   Compiling fastrand v2.5.0
   Compiling lazy_static v1.5.0
   Compiling sharded-slab v0.1.7
   Compiling tempfile v3.27.0
   Compiling clap_builder v4.6.6
   Compiling lock_api v0.4.14
   Compiling ciborium-ll v0.2.2
   Compiling plotters-svg v0.3.7
   Compiling contextra-types v0.1.0 (<REPO>/crates/contextra-types)
   Compiling itertools v0.10.5
   Compiling tracing-log v0.2.0
   Compiling matchers v0.2.0
   Compiling futures-channel v0.3.34
   Compiling ppv-lite86 v0.2.21
   Compiling tokio-macros v2.7.2
   Compiling wait-timeout v0.2.1
   Compiling thread_local v1.1.10
   Compiling nu-ansi-term v0.50.3
   Compiling same-file v1.0.6
   Compiling cast v0.3.0
   Compiling bit-vec v0.8.0
   Compiling fnv v1.0.7
   Compiling quick-error v1.2.3
   Compiling futures-io v0.3.34
   Compiling rusty-fork v0.3.1
   Compiling futures v0.3.34
   Compiling bit-set v0.8.0
   Compiling criterion-plot v0.5.0
   Compiling tracing-subscriber v0.3.23
   Compiling walkdir v2.5.0
   Compiling tokio v1.54.1
   Compiling rand_chacha v0.9.0
   Compiling parking_lot v0.12.5
   Compiling rayon v1.12.0
   Compiling contextra-ports v0.1.0 (<REPO>/crates/contextra-ports)
   Compiling clap v4.6.6
   Compiling plotters v0.3.7
   Compiling ciborium v0.2.2
   Compiling rand v0.9.5
   Compiling rand_xorshift v0.4.0
   Compiling regex v1.13.1
   Compiling tinytemplate v1.2.1
   Compiling is-terminal v0.4.17
   Compiling scoped-tls v1.0.1
   Compiling unarray v0.1.4
   Compiling oorandom v11.1.5
   Compiling anes v0.1.6
   Compiling criterion v0.5.1
   Compiling proptest v1.11.0
   Compiling loom v0.7.2
   Compiling contextra-testkit v0.1.0 (<REPO>/crates/contextra-testkit)
    Finished `release` profile [optimized] target(s) in 2m 10s
     Running tests/loom_erasure.rs (target/loom/release/deps/loom_erasure-1f18177e2937951f)

running 8 tests
test loom_ckpt_detects_missing_epoch_comparison - should panic ... ok
test loom_r1_detects_publish_outside_commit_mutex - should panic ... ok
test loom_r4_detects_missing_epoch_recheck - should panic ... ok
test loom_r1_commit_vs_gate_publish ... ok
test loom_r7_detects_relaxed_fence - should panic ... ok
test loom_ckpt_rollback_only_with_same_epoch ... ok
test loom_r7_replay_sees_loaded_gate ... ok
test loom_r4_reader_never_returns_gated_document ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

```

## `san__asan__simd` - FAIL

test:kernel_ulp_randlaengen: error: test failed, to rerun pass `-p contextra-simd --test kernel_ulp_randlaengen` | error: 1 target failed: (0 ok) 

```
    -4.947065,
    -1.7658116,
    -1.3013722,
    3.5533702,
    2.6703773,
    2.5434136,
    -3.8312442,
    -6.6552143,
    -8.146374,
    -9.497312,
    -2.6706052,
    6.74374,
    4.848573,
    2.7017012,
    6.715945,
    0.04391764,
    3.4517045,
    0.50127536,
    4.94536,
    -3.1790597,
    -7.623809,
    -0.7754322,
    -1.0301888,
    -2.8954852,
    -6.126924,
    1.9066406,
    -6.3959813,
    3.1823797,
    -5.596211,
    1.7072037,
    3.9256387,
    -7.2238913,
    -2.3628833,
    -9.996021,
    3.1512299,
    -9.629884,
    3.9950666,
    -6.5092125,
    3.053589,
    2.9052296,
    -8.744634,
    -9.939591,
    2.8430407,
    0.05002937,
    -7.705119,
    3.108839,
    8.470235,
    -6.457504,
    8.439963,
    5.292919,
    4.776678,
    2.2027915,
    -4.4284844,
    3.800306,
    -6.296481,
    -3.4548225,
    -0.4132399,
    4.348882,
    -9.67631,
    -0.09966967,
    -4.708601,
    7.398719,
    4.105651,
    0.4694079,
    4.290792,
    2.9790318,
    4.1070223,
    -3.7805133,
    2.1423314,
    4.492268,
    2.0799396,
    5.098677,
    3.5991495,
    -0.9200391,
    -2.533968,
    -5.4342027,
    -5.7790203,
    4.134194,
    4.9934883,
    7.633824,
    6.0788097,
    -5.82528,
    -3.756851,
    -8.273628,
    -1.9510714,
    4.2288637,
    -4.9970446,
    -3.0118997,
    -0.7123341,
    -8.950613,
    0.9663541,
    0.8546078,
    3.2997603,
    -5.5914335,
    -8.363729,
    9.093347,
    -8.008147,
    4.1135836,
    -2.230369,
    0.23023185,
    -1.518791,
    -7.2674413,
    7.603011,
    3.8524008,
    -1.4559977,
    2.591767,
    -1.7974688,
    -9.4534,
    -0.3663691,
    1.3403022,
    -3.9098494,
    6.559844,
    -1.5409683,
    -1.6666543,
    7.430481,
    -7.888412,
    -1.2741983,
    -0.5310796,
    6.219632,
    7.967854,
    4.896872,
    1.1270161,
    9.710517,
    -7.149985,
    9.324074,
    7.328834,
    -7.18315,
    2.5753107,
    3.9508572,
    0.6346085,
    -7.5691924,
    -7.4830575,
    -2.8910544,
    5.7850943,
    -3.3397589,
    -5.4223075,
    -6.2506423,
    8.069135,
    -8.191318,
    -0.30134648,
    -5.862742,
    -1.0794585,
    1.2270265,
    -8.154527,
    9.99891,
    0.8533785,
    0.45027387,
    -6.308807,
    -1.103905,
    -6.3747263,
    5.8658876,
    -0.20881385,
    -6.3403435,
    8.87515,
    -7.199677,
    -7.407656,
    -2.143046,
    -0.8504871,
    7.5374966,
    6.4935637,
    -0.99067456,
    -6.7984104,
    1.1859927,
    -2.2801867,
    1.5031087,
    -9.172429,
    -8.681013,
    -9.609516,
    9.3357315,
    9.373669,
    0.785747,
    0.32123727,
    -1.1967348,
    1.9784132,
    6.760985,
    -8.945743,
    -3.9679515,
]
	successes: 0
	local rejects: 0
	global rejects: 0

stack backtrace:
   0: __rustc::rust_begin_unwind
   1: core::panicking::panic_fmt
   2: kernel_ulp_randlaengen::kernels_stimmen_mit_skalar_auf_randlaengen
   3: kernel_ulp_randlaengen::kernels_stimmen_mit_skalar_auf_randlaengen::{closure#0}
   4: <kernel_ulp_randlaengen::kernels_stimmen_mit_skalar_auf_randlaengen::{closure#0} as core::ops::function::FnOnce<()>>::call_once
   5: <fn() -> core::result::Result<(), alloc::string::String> as core::ops::function::FnOnce<()>>::call_once
note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.


failures:
    kernels_stimmen_mit_skalar_auf_randlaengen

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.57s

error: test failed, to rerun pass `-p contextra-simd --test kernel_ulp_randlaengen`
error: 1 target failed:
    `-p contextra-simd --test kernel_ulp_randlaengen`
```

## `san__asan__store` - FAIL

test:differential: error: test failed, to rerun pass `-p contextra-store --test differential` | error: 1 target failed: (9 ok) 

```
warning: use of deprecated method `std::sync::atomic::Atomic::<usize>::fetch_update`: renamed to `try_update` for consistency
   --> crates/contextra-store/src/memtable.rs:477:14
    |
477 |             .fetch_update(Ordering::AcqRel, Ordering::Acquire, |v| {
    |              ^^^^^^^^^^^^
    |
help: replace the use of the deprecated method
    |
477 -             .fetch_update(Ordering::AcqRel, Ordering::Acquire, |v| {
477 +             .try_update(Ordering::AcqRel, Ordering::Acquire, |v| {
    |

warning: `contextra-store` (lib) generated 2 warnings (run `cargo fix --lib -p contextra-store` to apply 2 suggestions)
    Finished `test` profile [unoptimized] target(s) in 0.32s
     Running tests/fault/main.rs (target/asan/x86_64-unknown-linux-gnu/debug/build/contextra-store/5f1a39778afad41b/out/fault-5f1a39778afad41b)

running 20 tests
test commit_core_batch_rollback::test_batch_rollback_does_not_truncate_valid_history ... ok
test durability_outcome_typed::failed_fsync_reports_unknown_then_poisoned_and_close_fails_closed ... ok
test durability_outcome_typed::second_open_is_a_typed_lock_error ... ok
test disk_full_during_write::test_disk_full_during_embedding_write_leaves_no_phantom_state ... ok
test gen_cutover::failed_cutover_frame_leaves_old_generation_and_removes_stage ... ok
test gen_cutover::cutover_moves_referenced_records_and_survives_reopen ... ok
test gen_cutover::stale_cutover_is_rejected ... ok
test group_commit_actor::durable_group_reports_committed_when_next_fails ... ok
test group_commit_actor::failed_group_append_outcomes_agree_with_restart ... ok
test group_commit_actor::parallel_commits_all_durable_after_reopen ... ok
test st_befunde_fault::st06_poison_blocks_flush ... ok
test group_commit_actor::torn_write_tail_is_cut_and_never_acked ... ok
test t_apply_1_replay_over_budget::v0_red_t_apply_1_replay_over_budget_must_not_silently_exceed_ram_limit ... ok
test v3_actor_faults::d92_rejects_legacy_store_without_touching_directory ... ok
test v3_actor_faults::f14_enospc_on_flush_enters_read_only_degraded_while_reads_and_erase_work ... ok
test t_out_1_flusher_drop::v0_red_t_out_1_flusher_drop_after_sync_reports_outcome_unknown ... ok
test v3_actor_faults::t_apply_2_invariant_violation_fails_open_with_wal_apply_failed ... ok
test v3_actor_faults::i12_wal_checkpoint_truncation_detected_fail_stop ... ok
test v3_actor_faults::v4_fused_flush_persists_time_index_for_restart_without_wal_replay ... ok
test wal_write_failure_recovery::wal_write_failure_poisons_and_reopen_recovers ... ok

test result: ok. 20 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 2.22s


##### test:differential: cargo +nightly test -p contextra-store --locked --no-fail-fast --target x86_64-unknown-linux-gnu -Zbuild-std --features fault-injection,test-hooks --test differential -- --test-threads=2
warning: unused workspace dependency `contextra-adapt`
   --> Cargo.toml:105:1
    |
105 | contextra-adapt = { path = "crates/contextra-adapt" }
    | ^^^^^^^^^^^^^^^
    |
    = note: `cargo::unused_workspace_dependencies` is set to `warn` by default
help: consider removing the workspace dependency `contextra-adapt`
warning: unused workspace dependency `contextra-checkpoint`
   --> Cargo.toml:104:1
    |
104 | contextra-checkpoint = { path = "crates/contextra-checkpoint" }
    | ^^^^^^^^^^^^^^^^^^^^
    |
help: consider removing the workspace dependency `contextra-checkpoint`
warning: unused workspace dependency `contextra-graph`
   --> Cargo.toml:107:1
    |
107 | contextra-graph = { path = "crates/contextra-graph" }
    | ^^^^^^^^^^^^^^^
    |
help: consider removing the workspace dependency `contextra-graph`
warning: unused workspace dependency `itoa`
  --> Cargo.toml:67:1
   |
67 | itoa = "1"
   | ^^^^
   |
help: consider removing the workspace dependency `itoa`
warning: unused workspace dependency `regex`
  --> Cargo.toml:72:1
   |
72 | regex = "1"
   | ^^^^^
   |
help: consider removing the workspace dependency `regex`
warning: workspace (manifest) generated 5 warnings
warning: use of deprecated method `std::sync::atomic::Atomic::<u64>::fetch_update`: renamed to `try_update` for consistency
   --> crates/contextra-crypto/src/aead.rs:131:14
    |
131 |             .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |v| {
    |              ^^^^^^^^^^^^
    |
    = note: `#[warn(deprecated)]` on by default
help: replace the use of the deprecated method
    |
131 -             .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |v| {
131 +             .try_update(Ordering::Relaxed, Ordering::Relaxed, |v| {
    |

warning: use of deprecated method `std::sync::atomic::Atomic::<u64>::fetch_update`: renamed to `try_update` for consistency
   --> crates/contextra-crypto/src/crypto.rs:338:14
    |
338 |             .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |val| {
    |              ^^^^^^^^^^^^
    |
help: replace the use of the deprecated method
    |
338 -             .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |val| {
338 +             .try_update(Ordering::Relaxed, Ordering::Relaxed, |val| {
    |

warning: `contextra-crypto` (lib) generated 2 warnings (run `cargo fix --lib -p contextra-crypto` to apply 2 suggestions)
warning: use of deprecated method `std::sync::atomic::Atomic::<u64>::fetch_update`: renamed to `try_update` for consistency
   --> crates/contextra-store/src/budget.rs:145:21
    |
145 |     let _ = counter.fetch_update(Ordering::AcqRel, Ordering::Acquire, |cur| {
    |                     ^^^^^^^^^^^^
    |
    = note: `#[warn(deprecated)]` on by default
help: replace the use of the deprecated method
    |
145 -     let _ = counter.fetch_update(Ordering::AcqRel, Ordering::Acquire, |cur| {
145 +     let _ = counter.try_update(Ordering::AcqRel, Ordering::Acquire, |cur| {
    |

warning: use of deprecated method `std::sync::atomic::Atomic::<usize>::fetch_update`: renamed to `try_update` for consistency
   --> crates/contextra-store/src/memtable.rs:477:14
    |
477 |             .fetch_update(Ordering::AcqRel, Ordering::Acquire, |v| {
    |              ^^^^^^^^^^^^
    |
help: replace the use of the deprecated method
    |
477 -             .fetch_update(Ordering::AcqRel, Ordering::Acquire, |v| {
477 +             .try_update(Ordering::AcqRel, Ordering::Acquire, |v| {
    |

warning: `contextra-store` (lib) generated 2 warnings (run `cargo fix --lib -p contextra-store` to apply 2 suggestions)
    Finished `test` profile [unoptimized] target(s) in 0.27s
     Running tests/differential/main.rs (target/asan/x86_64-unknown-linux-gnu/debug/build/contextra-store/2573ade98d47a258/out/differential-2573ade98d47a258)

running 10 tests
test campaign_prop_lsm_ops::prop_counter_probe_prefix_bound_overflow ... ok
test campaign_prop_lsm_ops::prop_counter_probe_scan_ordering_inversion ... ok
test campaign_prop_lsm_ops::prop_counter_probe_uncommitted_rollback_leakage ... ok
test campaign_prop_lsm_ops::prop_campaign_lsm_differential_simulation ... ok
test proptest_model_based::test_failing_proptest_sequence ... ok
test proptest_model_based::prop_model_based_lsm_simulation has been running for over 60 seconds
test proptest_model_based::prop_model_based_lsm_simulation ... ok
test redb_operation_sequence::differential_lsm_vs_redb has been running for over 60 seconds
test redb_operation_sequence::differential_redb_concurrent_compaction_under_load ... ok

running 1 test
test redb_operation_sequence::differential_redb_under_memory_pressure_large_values ... test redb_operation_sequence::differential_lsm_vs_redb ... ok
test redb_operation_sequence::ops_debug_output_is_bounded ... ok

thread 'redb_operation_sequence::differential_redb_under_memory_pressure_large_values' (322871) panicked at crates/contextra-store/tests/differential/redb_operation_sequence.rs:866:1:
Test failed: Memory leak/spike detected at op index 20: RSS grew by 87261184 bytes (prev: 302424064, curr: 389685248), exceeding threshold of 71505364 bytes (written payload: 1465500 bytes).
minimal failing input: ops = Ops(len=46, first=[Get(k47) Restart Get(k33) Compact Scan Put(k51,v489816) Del(k36) Del(k64) Restart Del(k63) Get(k11) Get(k27) Pin Put(k16,v281224) Get(k14) Put(k64,v694329) Scan Del(k22) Del(k39) …])
	successes: 0
	local rejects: 0
	global rejects: 0

stack backtrace:
   0: __rustc::rust_begin_unwind
   1: core::panicking::panic_fmt
   2: differential::redb_operation_sequence::prop_memory_pressure_large_values
   3: differential::redb_operation_sequence::differential_redb_under_memory_pressure_large_values
   4: differential::redb_operation_sequence::differential_redb_under_memory_pressure_large_values::{closure#0}
   5: <differential::redb_operation_sequence::differential_redb_under_memory_pressure_large_values::{closure#0} as core::ops::function::FnOnce<()>>::call_once
   6: <fn() -> core::result::Result<(), alloc::string::String> as core::ops::function::FnOnce<()>>::call_once
note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.
FAILED

failures:

failures:
    redb_operation_sequence::differential_redb_under_memory_pressure_large_values

test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 9 filtered out; finished in 58.67s

test redb_operation_sequence::differential_redb_under_memory_pressure_large_values ... FAILED

failures:

---- redb_operation_sequence::differential_redb_under_memory_pressure_large_values stdout ----

thread 'redb_operation_sequence::differential_redb_under_memory_pressure_large_values' (322869) panicked at crates/contextra-store/tests/differential/redb_operation_sequence.rs:903:5:
Kindprozess fehlgeschlagen: exit status: 101
stack backtrace:
   0: __rustc::rust_begin_unwind
   1: core::panicking::panic_fmt
   2: differential::redb_operation_sequence::differential_redb_under_memory_pressure_large_values
   3: differential::redb_operation_sequence::differential_redb_under_memory_pressure_large_values::{closure#0}
   4: <differential::redb_operation_sequence::differential_redb_under_memory_pressure_large_values::{closure#0} as core::ops::function::FnOnce<()>>::call_once
   5: <fn() -> core::result::Result<(), alloc::string::String> as core::ops::function::FnOnce<()>>::call_once
note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.


failures:
    redb_operation_sequence::differential_redb_under_memory_pressure_large_values

test result: FAILED. 9 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 179.04s

error: test failed, to rerun pass `-p contextra-store --test differential`
error: 1 target failed:
    `-p contextra-store --test differential`
```

## `san__asan__vector` - FAIL

test:integration: error: test failed, to rerun pass `-p contextra-vector --test integration` | error: 1 target failed: (61 ok) 

```
test flat::sq8_tests::sq8_cosine_matches_reference_within_bound ... ok
test hnsw::slot_table::tests::far_slot_is_rejected_without_growth ... ok
test hnsw::slot_table::tests::insert_get_remove_roundtrip ... ok
test hnsw::slot_table::tests::iter_is_sorted_by_slot ... ok
test hnsw::slot_table::tests::remove_trims_trailing_holes ... ok
test hnsw::sq8_bias::tests::test_sq8_bias_calibration ... ok
test hnsw::core_rebuild::tests::test_core_rebuild_no_direct_time_and_deterministic_with_same_seed ... ok
test hnsw::tests::insert_nan_rejected ... ok
test hnsw::tests::test_acorn_search_does_not_relock_while_writer_waits ... ok
test hnsw::tests::test_adaptive_search_does_not_relock_nodes_while_writer_waits ... ok
test hnsw::tests::test_config_rejects_m_beyond_u8_layer_counts ... ok
test hnsw::tests::test_delete ... ok
test hnsw::tests::test_delete_then_insert_keeps_ram_idx_and_doc_id_consistent ... ok
test hnsw::tests::test_far_slot_rejected_before_mutation ... ok
test hnsw::tests::test_filtered_search_resolves_mmap_and_ram_candidates ... ok
test hnsw::tests::test_hnsw_config_builder_and_validation ... ok
test hnsw::tests::test_hnsw_rebuild_exponential_backoff_and_alarm ... ok
test hnsw::tests::test_hnsw_rebuild_metrics_duration ... ok
test hnsw::tests::test_hnsw_topology_and_search_determinism ... ok
test hnsw::tests::test_insert_and_search ... ok
test hnsw::tests::test_insert_surfaces_arena_slot_mismatch_without_appending ... ok
test hnsw::tests::test_insert_traversal_does_not_relock_while_writer_waits ... ok
test hnsw::tests::test_invalid_config_error ... ok
test hnsw::tests::test_rebuild_cannot_renumber_nodes_during_search ... ok
test hnsw::tests::test_search_does_not_relock_mmap_while_writer_waits ... ok
test hnsw::tests::test_try_new_invalid_config_fails_immediately ... ok
test persistence::cache::tests::budget_null_und_uebergrosse_bloecke_werden_nicht_gehalten ... ok
test persistence::cache::tests::budget_wird_nie_ueberschritten ... ok
test persistence::cache::tests::einmaliger_scan_verdraengt_heisse_bloecke_nicht ... ok
test persistence::cache::tests::ghost_treffer_fuehrt_nach_main ... ok
test persistence::cache::tests::ladefehler_wird_weitergereicht_und_nicht_gespeichert ... ok
test persistence::tests::lesepfade_sind_bitgleich ... ok
test persistence::tests::test_get_connections_rejects_absurd_length_field ... ok
test persistence::tests::test_get_connections_rejects_out_of_bounds_offset ... ok
test persistence::tests::test_get_vector_rejects_out_of_bounds_offset ... ok
test persistence::tests::test_hnsw_header_roundtrip_and_errors ... ok
test persistence::tests::test_mmap_index_boundary_checks ... ok
test persistence::tests::test_mmap_index_error_paths ... ok
test persistence::tests::test_mmap_save_load_search ... ok
test persistence::tests::test_node_record_roundtrip_and_errors ... ok
test persistence::tests::test_open_rejects_invalid_magic ... ok
test persistence::tests::test_open_rejects_truncated_header ... ok
test persistence::tests::test_open_rejects_unsupported_version ... ok
test persistence::tests::test_v1_legacy_migration_load_degraded_fallback ... ok
test persistence::tests::test_v2_save_load_roundtrip_preserves_per_dim_calibration ... ok
test persistence::tests::test_verify_v3_trailer_rejects_corrupt_inputs ... ok
test quantize::quantize_validation_tests::test_drift_ratio_accumulation_and_pure_calculate_vector_drift ... ok
test quantize::quantize_validation_tests::test_sq8_theoretical_error_bound_property ... ok
test quantize::quantize_validation_tests::test_try_train_with_infinity_returns_invalid_input ... ok
test quantize::quantize_validation_tests::test_try_train_with_nan_returns_invalid_input ... ok
test quantize::tests::test_asymmetric_symmetric_distance_metrics ... ok
test quantize::tests::test_check_drift ... ok
test quantize::tests::test_corrupted_quantizer_returns_err_no_panic ... ok
test quantize::tests::test_dist_dimension_mismatch_returns_error ... ok
test quantize::tests::test_per_dim_better_recall_than_global ... ok
test quantize::tests::test_percentile_clipping_in_try_train ... ok
test quantize::tests::test_percentile_clipping_outlier_recall_improvement ... ok
test quantize::tests::test_prop_per_dim_mse_le_global_mse ... ok
test quantize::tests::test_quantize_clamping_and_drift_counting ... ok
test quantize::tests::test_quantize_dequantize_roundtrip ... ok
test quantize::tests::test_quantized_search_no_panic ... ok
test quantize::tests::test_quantizer_try_train_guards ... ok
test quantize::tests::test_serde_roundtrip ... ok
test quantize::tests::test_train_empty_batch ... ok
test types::rng_golden_tests::layer_rng_folge_unveraendert ... ok
test hnsw::tests::filtered_sq8_recall_within_f32_minus_0005 has been running for over 60 seconds
test hnsw::tests::filtered_sq8_recall_within_f32_minus_0005 ... ok

test result: ok. 77 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 181.29s


##### test:integration: cargo +nightly test -p contextra-vector --locked --no-fail-fast --target x86_64-unknown-linux-gnu -Zbuild-std --test integration -- --test-threads=2
warning: unused workspace dependency `contextra-adapt`
   --> Cargo.toml:105:1
    |
105 | contextra-adapt = { path = "crates/contextra-adapt" }
    | ^^^^^^^^^^^^^^^
    |
    = note: `cargo::unused_workspace_dependencies` is set to `warn` by default
help: consider removing the workspace dependency `contextra-adapt`
warning: unused workspace dependency `contextra-checkpoint`
   --> Cargo.toml:104:1
    |
104 | contextra-checkpoint = { path = "crates/contextra-checkpoint" }
    | ^^^^^^^^^^^^^^^^^^^^
    |
help: consider removing the workspace dependency `contextra-checkpoint`
warning: unused workspace dependency `contextra-graph`
   --> Cargo.toml:107:1
    |
107 | contextra-graph = { path = "crates/contextra-graph" }
    | ^^^^^^^^^^^^^^^
    |
help: consider removing the workspace dependency `contextra-graph`
warning: unused workspace dependency `itoa`
  --> Cargo.toml:67:1
   |
67 | itoa = "1"
   | ^^^^
   |
help: consider removing the workspace dependency `itoa`
warning: unused workspace dependency `regex`
  --> Cargo.toml:72:1
   |
72 | regex = "1"
   | ^^^^^
   |
help: consider removing the workspace dependency `regex`
warning: workspace (manifest) generated 5 warnings
    Finished `test` profile [unoptimized] target(s) in 0.31s
     Running tests/integration.rs (target/asan/x86_64-unknown-linux-gnu/debug/build/contextra-vector/4da3ceab83e08789/out/integration-4da3ceab83e08789)

running 62 tests
test acorn_naive_recall::test_gamma_edge_budget_edge_cases ... ok
test acorn_naive_recall::test_gamma_edge_budget_monotonicity ... ok
test campaign_j41_vector::test_j41_docid_u128_truncation_oracle ... ok
test acorn_naive_recall::test_naive_reference_top_k_with_equality_predicate ... ok
test campaign_j41_vector::test_j41_neighbor_count_u8_truncation_oracle ... ok
test distance_determinism::test_cosine_determinism ... ok
test distance_determinism::test_dot_product_determinism ... ok
test distance_determinism_test::test_distance_bit_determinism_repetitions ... ok
test durable_gate::raw_durability_calls_only_in_durable_rs ... ok
test distance_determinism::test_euclidean_determinism ... ok
test finite_validation_edge_cases::clean_vectors_pass_for_all_lengths_and_alignments ... ok
test finite_validation_edge_cases::compute_distance_rejects_bad_input_in_either_argument ... ok
test finite_validation_edge_cases::empty_slice_is_valid ... ok
test finite_validation_edge_cases::error_text_is_unchanged ... ok
test golden_distance_oracle::test_bytes_kernel_equivalence_golden_table ... ok
test golden_distance_oracle::test_fault_and_edge_cases ... ok
test golden_distance_oracle::test_golden_table_values ... ok
test mmap_malformed_data_test::test_mmap_connection_len_overflow_returns_err ... ok
test mmap_malformed_data_test::test_mmap_open_empty_file_returns_error ... ok
test mmap_malformed_data_test::test_mmap_open_exact_file_sizes_no_panic ... ok
test mmap_malformed_data_test::test_mmap_open_huge_node_count_no_panic ... ok
test mmap_malformed_data_test::test_mmap_open_truncated_file_returns_error ... ok
test mmap_malformed_data_test::test_mmap_open_wrong_magic_returns_error ... ok
test mmap_malformed_data_test::test_try_from_bytes_empty_slice_returns_error ... ok
test mmap_malformed_data_test::test_try_from_bytes_truncated_header_returns_error ... ok
test mmap_malformed_data_test::test_try_from_bytes_wrong_magic_returns_error ... ok
test mmap_malformed_data_test::test_try_from_bytes_wrong_version_returns_error ... ok
test mmap_open_mode_test::calibration_beyond_payload_is_section_bounds ... ok
test mmap_open_mode_test::connections_before_node_region_end_is_offset_order ... ok
test mmap_open_mode_test::fast_skips_full_checksum_full_and_verify_integrity_detect_it ... ok
test mmap_open_mode_test::fast_still_detects_missing_trailer ... ok
test mmap_open_mode_test::node_region_beyond_payload_is_section_bounds ... ok
test mmap_open_mode_test::nodes_offset_inside_header_is_header_size ... ok
test mmap_open_mode_test::v2_pre_bias_layout_does_not_read_node_bytes_as_bias ... ok
test mmap_open_mode_test::v3_file_shorter_than_its_header_is_truncated_header ... ok
test mmap_open_mode_test::valid_v4_opens_in_both_modes ... ok
test nan_validation_test::test_nan_infinity_strict_rejection ... ok
test overflow_guard::cosine_lehnt_nullvektor_ab ... ok
test overflow_guard::failed_overwrite_leaves_slot_unchanged ... ok
test overflow_guard::insert_rejects_overflowing_values ... ok
test overflow_guard::prop_accepted_vectors_yield_finite_distances ... ok
test finite_validation_edge_cases::bad_value_at_every_position_is_rejected ... ok
test overflow_guard::rejected_first_insert_does_not_fix_dimension ... ok
test pread_path_test::entfernte_datei_bleibt_ueber_den_deskriptor_lesbar ... ok
test pread_path_test::kleines_budget_wird_eingehalten ... ok
test pread_path_test::standard_open_liest_per_pread_im_budget ... ok
test pread_path_test::trunkierung_nach_dem_oeffnen_ist_ein_fehler_kein_sigbus ... ok
test proptest_distance_quantize::prop_cosine_self_distance_is_zero ... ok
test proptest_distance_quantize::prop_dimension_mismatch_returns_err ... ok
test proptest_distance_quantize::prop_euclidean_non_negative ... ok
test proptest_distance_quantize::prop_sq8_quantize_dequantize_roundtrip ... ok
test proptest_distance_quantize::test_compute_distance_with_extreme_values_no_panic ... ok
test proptest_distance_quantize::test_cosine_zero_vector_is_handled ... ok
test registration_gate::every_test_file_is_registered ... ok
test registration_gate::feature_gated_test_files_are_rejected ... ok
test registration_gate::pub_fn_and_file_budget ... FAILED
test overflow_guard::query_rejects_overflowing_values_flat_and_graph ... ok
test simd_numerical_audit::test_extreme_and_special_values ... ok
test simd_numerical_audit::test_simd_vs_scalar_vs_f64_all_metrics ... ok
test sq8_bias_calibration::test_sq8_bias_calibration_and_persistence ... ok
test sq8_error_bound_proptest::test_sq8_reconstruction_error_bound_proptest ... ok
test simd_numerical_audit::prop_simd_vs_f64_parity_random_vectors ... ok

failures:

---- registration_gate::pub_fn_and_file_budget stdout ----

thread 'registration_gate::pub_fn_and_file_budget' (324525) panicked at crates/contextra-vector/tests/registration_gate.rs:99:5:
src/ hat 126 pub fn (> 120)
stack backtrace:
   0: __rustc::rust_begin_unwind
   1: core::panicking::panic_fmt
   2: integration::registration_gate::pub_fn_and_file_budget
   3: integration::registration_gate::pub_fn_and_file_budget::{closure#0}
   4: <integration::registration_gate::pub_fn_and_file_budget::{closure#0} as core::ops::function::FnOnce<()>>::call_once
   5: <fn() -> core::result::Result<(), alloc::string::String> as core::ops::function::FnOnce<()>>::call_once
note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.


failures:
    registration_gate::pub_fn_and_file_budget

test result: FAILED. 61 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 12.87s

error: test failed, to rerun pass `-p contextra-vector --test integration`
error: 1 target failed:
    `-p contextra-vector --test integration`
```

## `san__tsan__engine` - FAIL

lib: error: test failed, to rerun pass `-p contextra-engine --lib` | error: 1 target failed: (47 ok) 

```
  Executable tests/catalog.rs (target/tsan/x86_64-unknown-linux-gnu/debug/build/contextra-engine/ee936882b5c419b5/out/catalog-ee936882b5c419b5)
  Executable tests/commit_crash.rs (target/tsan/x86_64-unknown-linux-gnu/debug/build/contextra-engine/8f67744d3389bc90/out/commit_crash-8f67744d3389bc90)
  Executable tests/commit_semantics.rs (target/tsan/x86_64-unknown-linux-gnu/debug/build/contextra-engine/09e9561a62a71ad8/out/commit_semantics-09e9561a62a71ad8)
  Executable tests/document_lifecycle.rs (target/tsan/x86_64-unknown-linux-gnu/debug/build/contextra-engine/7db53cae6df246d3/out/document_lifecycle-7db53cae6df246d3)
  Executable tests/en_regressions.rs (target/tsan/x86_64-unknown-linux-gnu/debug/build/contextra-engine/5b7468a5e6a46c5f/out/en_regressions-5b7468a5e6a46c5f)
  Executable tests/erase.rs (target/tsan/x86_64-unknown-linux-gnu/debug/build/contextra-engine/7e6426191bc56025/out/erase-7e6426191bc56025)
  Executable tests/erase_generations.rs (target/tsan/x86_64-unknown-linux-gnu/debug/build/contextra-engine/7de7ee2092130f7e/out/erase_generations-7de7ee2092130f7e)
  Executable tests/erase_residue.rs (target/tsan/x86_64-unknown-linux-gnu/debug/build/contextra-engine/766b24edeec0ea10/out/erase_residue-766b24edeec0ea10)
  Executable tests/filter_metadata_eval.rs (target/tsan/x86_64-unknown-linux-gnu/debug/build/contextra-engine/26f0386aecbefda4/out/filter_metadata_eval-26f0386aecbefda4)
  Executable tests/install_key_open.rs (target/tsan/x86_64-unknown-linux-gnu/debug/build/contextra-engine/0f102bb6ea7f8aad/out/install_key_open-0f102bb6ea7f8aad)
  Executable tests/integration.rs (target/tsan/x86_64-unknown-linux-gnu/debug/build/contextra-engine/b14a532316aebc3f/out/integration-b14a532316aebc3f)
  Executable tests/key_provider.rs (target/tsan/x86_64-unknown-linux-gnu/debug/build/contextra-engine/4e4d6b2ac2adc75c/out/key_provider-4e4d6b2ac2adc75c)
  Executable tests/loom_vis_table.rs (target/tsan/x86_64-unknown-linux-gnu/debug/build/contextra-engine/7eff74fa121d6b07/out/loom_vis_table-7eff74fa121d6b07)
  Executable tests/open_report.rs (target/tsan/x86_64-unknown-linux-gnu/debug/build/contextra-engine/2d8727875372efa5/out/open_report-2d8727875372efa5)
  Executable tests/relation_erasure_conformance.rs (target/tsan/x86_64-unknown-linux-gnu/debug/build/contextra-engine/5dfb1fac67fa3b68/out/relation_erasure_conformance-5dfb1fac67fa3b68)
  Executable tests/relations.rs (target/tsan/x86_64-unknown-linux-gnu/debug/build/contextra-engine/4a9ea5de3dd3784e/out/relations-4a9ea5de3dd3784e)
  Executable tests/upsert_erase_100_rounds.rs (target/tsan/x86_64-unknown-linux-gnu/debug/build/contextra-engine/00881193cf384d45/out/upsert_erase_100_rounds-00881193cf384d45)
  Executable tests/v3e_red.rs (target/tsan/x86_64-unknown-linux-gnu/debug/build/contextra-engine/77fdbb296fb98299/out/v3e_red-77fdbb296fb98299)

##### lib: cargo +nightly test -p contextra-engine --locked --no-fail-fast --target x86_64-unknown-linux-gnu -Zbuild-std --features test-utils --lib -- --test-threads=2
warning: unused workspace dependency `contextra-adapt`
   --> Cargo.toml:105:1
    |
105 | contextra-adapt = { path = "crates/contextra-adapt" }
    | ^^^^^^^^^^^^^^^
    |
    = note: `cargo::unused_workspace_dependencies` is set to `warn` by default
help: consider removing the workspace dependency `contextra-adapt`
warning: unused workspace dependency `contextra-checkpoint`
   --> Cargo.toml:104:1
    |
104 | contextra-checkpoint = { path = "crates/contextra-checkpoint" }
    | ^^^^^^^^^^^^^^^^^^^^
    |
help: consider removing the workspace dependency `contextra-checkpoint`
warning: unused workspace dependency `contextra-graph`
   --> Cargo.toml:107:1
    |
107 | contextra-graph = { path = "crates/contextra-graph" }
    | ^^^^^^^^^^^^^^^
    |
help: consider removing the workspace dependency `contextra-graph`
warning: unused workspace dependency `itoa`
  --> Cargo.toml:67:1
   |
67 | itoa = "1"
   | ^^^^
   |
help: consider removing the workspace dependency `itoa`
warning: unused workspace dependency `regex`
  --> Cargo.toml:72:1
   |
72 | regex = "1"
   | ^^^^^
   |
help: consider removing the workspace dependency `regex`
warning: workspace (manifest) generated 5 warnings
warning: use of deprecated method `std::sync::atomic::Atomic::<u64>::fetch_update`: renamed to `try_update` for consistency
   --> crates/contextra-crypto/src/aead.rs:131:14
    |
131 |             .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |v| {
    |              ^^^^^^^^^^^^
    |
    = note: `#[warn(deprecated)]` on by default
help: replace the use of the deprecated method
    |
131 -             .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |v| {
131 +             .try_update(Ordering::Relaxed, Ordering::Relaxed, |v| {
    |

warning: use of deprecated method `std::sync::atomic::Atomic::<u64>::fetch_update`: renamed to `try_update` for consistency
   --> crates/contextra-crypto/src/crypto.rs:338:14
    |
338 |             .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |val| {
    |              ^^^^^^^^^^^^
    |
help: replace the use of the deprecated method
    |
338 -             .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |val| {
338 +             .try_update(Ordering::Relaxed, Ordering::Relaxed, |val| {
    |

warning: `contextra-crypto` (lib) generated 2 warnings (run `cargo fix --lib -p contextra-crypto` to apply 2 suggestions)
warning: use of deprecated method `std::sync::atomic::Atomic::<u64>::fetch_update`: renamed to `try_update` for consistency
   --> crates/contextra-store/src/budget.rs:145:21
    |
145 |     let _ = counter.fetch_update(Ordering::AcqRel, Ordering::Acquire, |cur| {
    |                     ^^^^^^^^^^^^
    |
    = note: `#[warn(deprecated)]` on by default
help: replace the use of the deprecated method
    |
145 -     let _ = counter.fetch_update(Ordering::AcqRel, Ordering::Acquire, |cur| {
145 +     let _ = counter.try_update(Ordering::AcqRel, Ordering::Acquire, |cur| {
    |

warning: use of deprecated method `std::sync::atomic::Atomic::<usize>::fetch_update`: renamed to `try_update` for consistency
   --> crates/contextra-store/src/memtable.rs:477:14
    |
477 |             .fetch_update(Ordering::AcqRel, Ordering::Acquire, |v| {
    |              ^^^^^^^^^^^^
    |
help: replace the use of the deprecated method
    |
477 -             .fetch_update(Ordering::AcqRel, Ordering::Acquire, |v| {
477 +             .try_update(Ordering::AcqRel, Ordering::Acquire, |v| {
    |

warning: `contextra-store` (lib) generated 2 warnings (run `cargo fix --lib -p contextra-store` to apply 2 suggestions)
    Finished `test` profile [unoptimized] target(s) in 0.36s
     Running unittests src/lib.rs (target/tsan/x86_64-unknown-linux-gnu/debug/build/contextra-engine/26355bba09890302/out/contextra_engine-26355bba09890302)

running 48 tests
test apply::decode_tests::corrupt_record_is_not_skipped ... ok
test apply::decode_tests::manifest_key_parsing_separates_foreign_from_corrupt ... ok
test apply::freeze_delta_tests::cutover_frame_rekeys_view ... ok
test apply::freeze_delta_tests::freeze_delta_contains_only_changes_since ... ok
test apply::freeze_delta_tests::p4_restore_uses_segment_postings_on_fp_match_and_falls_back_on_mismatch ... ok
test apply::cutover_tests::compact_collection_rekeys_engine_view_live_and_after_replay ... ok
test apply::metadata::tests::metadata_index_evaluates_all_operators_and_remaps ... ok
test apply::metadata::tests::zahlen_werden_exakt_verglichen_und_normalisiert ... ok
test apply::views::tests::hnsw_catches_up_without_blocking_commit ... ok
test apply::freeze_delta_tests::prop_freeze_at_and_delta_match_vis_table ... ok
test apply::views::tests::stale_build_keeps_dirty ... ok
test apply::views::text_view_tests::bereinigung_wartet_auf_den_aeltesten_leser ... ok
test apply::views::text_view_tests::erase_bereinigt_auch_unter_der_schwelle ... ok
test apply::views::text_view_tests::erase_respektiert_aeltesten_leser ... ok
test apply::views::text_view_tests::freeze_enthaelt_keine_retirten_slots ... ok
test apply::views::text_view_tests::restore_segment_postings_gleicht_tail ... ok
test apply::views::text_view_tests::stats_over_gleicht_corpus_stats_over_nach_insert_purge_und_remap ... ok
test apply::vis_table::tests::overflow_pages_support_insert_retire_and_snapshots ... ok
test collection::doc_locks::tests::exklusiv_sperrt_geteilt_und_geteilte_teilen ... ok
test collection::doc_locks::tests::purge_many_dedupliziert_streifen_ohne_selbst_deadlock ... ok
test collection::doc_locks::tests::purge_many_gegenlaeufige_reihenfolge_ohne_deadlock ... ok
test collection::purge_tests::erase_liest_nur_eigene_datensaetze ... ok
test collection::purge_tests::older_generations_liest_jede_seite_einmal ... ok
test collection::search_slots_tests::cutover_zwischen_pin_und_sicht_leert_scope_nicht ... FAILED
test collection::search_slots_tests::fremder_mandant_wartet_nicht ... ok
test collection::search_slots_tests::platz_gehoert_dem_blocking_task ... ok
test collection::search_slots_tests::punktpruefung_gleicht_vollem_scope ... ok
test collection::search_slots_tests::suche_blockiert_executor_nicht ... ok
test collection::search_slots_tests::wartende_suche_haelt_keinen_pin ... ok
test collection::tests::bulk_failure_keeps_error_class ... ok
test collection::tests::compact_now_verdichtet_trotz_unterschrittener_schwelle ... ok
test collection::tests::compaction_triggers_at_retired_ratio ... ok
test collection::tests::suche_stoesst_hnsw_aufbau_an ... ok
test commit::prepare::tests::duplicate_chunk_index_is_invalid_input ... ok
test commit::prepare::tests::prepare_write_handles_fcw_noop_and_manifest_only ... ok
test commit::prepare::tests::validate_write_rejects_invalid_inputs ... ok
test commit::prepare::tests::write_with_foreign_collection_is_invalid_input ... ok
test commit::prepare::tests::write_with_reserved_ctx_metadata_prefix_is_invalid_input ... ok
test commit::tests::commit_outcome_unknown_keeps_class ... ok
test erasure::kernel::tests::never_cancel_unthrottled_and_erasure_id_are_deterministic ... ok
test metrics_names::tests::panicking_sink_is_swallowed_by_safe_helpers ... ok
test packer::tests::empty_budget_dedup_edges_first_and_trimming ... ok
test packer::tests::marker_in_text_yields_other_marker ... ok
test packer::tests::recall_is_byte_stable_and_respects_budget ... ok
test relations::path::tests::find_paths_stoppable_immediate_cancel_returns_empty_with_flag ... ok
test relations::path::tests::find_paths_stoppable_respects_stride_and_returns_anytime_results ... ok
test search::fusion::tests::fuse_weighted_combines_signals_and_breaks_ties_deterministically ... ok
test apply::views::tests::hnsw_union_flat_matches_exact_scan ... ok

failures:

---- collection::search_slots_tests::cutover_zwischen_pin_und_sicht_leert_scope_nicht stdout ----

thread 'collection::search_slots_tests::cutover_zwischen_pin_und_sicht_leert_scope_nicht' (327488) panicked at crates/contextra-engine/src/collection/search_slots_tests.rs:231:5:
assertion `left == right` failed
  left: GenerationId(0)
 right: GenerationId(1)
stack backtrace:
   0: __rustc::rust_begin_unwind
   1: core::panicking::panic_fmt
   2: core::panicking::assert_failed_inner
   3: core::panicking::assert_failed::<contextra_types::ids::GenerationId, contextra_types::ids::GenerationId>
   4: contextra_engine::collection::search_slots_tests::cutover_zwischen_pin_und_sicht_leert_scope_nicht::{closure#0}
   5: <core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>> as core::future::future::Future>::poll
   6: <tokio::runtime::park::CachedParkThread>::block_on::<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}
   7: <tokio::runtime::park::CachedParkThread>::block_on::<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>
   8: <tokio::runtime::context::blocking::BlockingRegionGuard>::block_on::<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>
   9: <tokio::runtime::scheduler::multi_thread::MultiThread>::block_on::<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}
  10: tokio::runtime::context::runtime::enter_runtime::<<tokio::runtime::scheduler::multi_thread::MultiThread>::block_on<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}, ()>
  11: <tokio::runtime::scheduler::multi_thread::MultiThread>::block_on::<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>
  12: <tokio::runtime::runtime::Runtime>::block_on_inner::<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>
  13: <tokio::runtime::runtime::Runtime>::block_on::<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>
  14: contextra_engine::collection::search_slots_tests::cutover_zwischen_pin_und_sicht_leert_scope_nicht
  15: contextra_engine::collection::search_slots_tests::cutover_zwischen_pin_und_sicht_leert_scope_nicht::{closure#0}
  16: <contextra_engine::collection::search_slots_tests::cutover_zwischen_pin_und_sicht_leert_scope_nicht::{closure#0} as core::ops::function::FnOnce<()>>::call_once
  17: <fn() -> core::result::Result<(), alloc::string::String> as core::ops::function::FnOnce<()>>::call_once
note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.


failures:
    collection::search_slots_tests::cutover_zwischen_pin_und_sicht_leert_scope_nicht

test result: FAILED. 47 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 89.97s

error: test failed, to rerun pass `-p contextra-engine --lib`
error: 1 target failed:
    `-p contextra-engine --lib`
```

## `san__tsan__store` - FAIL

test:stress: error: profile `b01ac59838ebdade` is not defined | error: test failed, to rerun pass `-p contextra-store --test stress` | error: 1 target failed: (10 ok) 

```
test result: ok. 1 passed; 0 failed; 0 ignored; 0 measured; 9 filtered out; finished in 298.41s

test redb_operation_sequence::differential_redb_under_memory_pressure_large_values ... ok

test result: ok. 10 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 459.87s


##### test:stress: cargo +nightly test -p contextra-store --locked --no-fail-fast --target x86_64-unknown-linux-gnu -Zbuild-std --features fault-injection,test-hooks --test stress -- --test-threads=2
warning: unused workspace dependency `contextra-adapt`
   --> Cargo.toml:105:1
    |
105 | contextra-adapt = { path = "crates/contextra-adapt" }
    | ^^^^^^^^^^^^^^^
    |
    = note: `cargo::unused_workspace_dependencies` is set to `warn` by default
help: consider removing the workspace dependency `contextra-adapt`
warning: unused workspace dependency `contextra-checkpoint`
   --> Cargo.toml:104:1
    |
104 | contextra-checkpoint = { path = "crates/contextra-checkpoint" }
    | ^^^^^^^^^^^^^^^^^^^^
    |
help: consider removing the workspace dependency `contextra-checkpoint`
warning: unused workspace dependency `contextra-graph`
   --> Cargo.toml:107:1
    |
107 | contextra-graph = { path = "crates/contextra-graph" }
    | ^^^^^^^^^^^^^^^
    |
help: consider removing the workspace dependency `contextra-graph`
warning: unused workspace dependency `itoa`
  --> Cargo.toml:67:1
   |
67 | itoa = "1"
   | ^^^^
   |
help: consider removing the workspace dependency `itoa`
warning: unused workspace dependency `regex`
  --> Cargo.toml:72:1
   |
72 | regex = "1"
   | ^^^^^
   |
help: consider removing the workspace dependency `regex`
warning: workspace (manifest) generated 5 warnings
warning: use of deprecated method `std::sync::atomic::Atomic::<u64>::fetch_update`: renamed to `try_update` for consistency
   --> crates/contextra-crypto/src/aead.rs:131:14
    |
131 |             .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |v| {
    |              ^^^^^^^^^^^^
    |
    = note: `#[warn(deprecated)]` on by default
help: replace the use of the deprecated method
    |
131 -             .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |v| {
131 +             .try_update(Ordering::Relaxed, Ordering::Relaxed, |v| {
    |

warning: use of deprecated method `std::sync::atomic::Atomic::<u64>::fetch_update`: renamed to `try_update` for consistency
   --> crates/contextra-crypto/src/crypto.rs:338:14
    |
338 |             .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |val| {
    |              ^^^^^^^^^^^^
    |
help: replace the use of the deprecated method
    |
338 -             .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |val| {
338 +             .try_update(Ordering::Relaxed, Ordering::Relaxed, |val| {
    |

warning: `contextra-crypto` (lib) generated 2 warnings (run `cargo fix --lib -p contextra-crypto` to apply 2 suggestions)
warning: use of deprecated method `std::sync::atomic::Atomic::<u64>::fetch_update`: renamed to `try_update` for consistency
   --> crates/contextra-store/src/budget.rs:145:21
    |
145 |     let _ = counter.fetch_update(Ordering::AcqRel, Ordering::Acquire, |cur| {
    |                     ^^^^^^^^^^^^
    |
    = note: `#[warn(deprecated)]` on by default
help: replace the use of the deprecated method
    |
145 -     let _ = counter.fetch_update(Ordering::AcqRel, Ordering::Acquire, |cur| {
145 +     let _ = counter.try_update(Ordering::AcqRel, Ordering::Acquire, |cur| {
    |

warning: use of deprecated method `std::sync::atomic::Atomic::<usize>::fetch_update`: renamed to `try_update` for consistency
   --> crates/contextra-store/src/memtable.rs:477:14
    |
477 |             .fetch_update(Ordering::AcqRel, Ordering::Acquire, |v| {
    |              ^^^^^^^^^^^^
    |
help: replace the use of the deprecated method
    |
477 -             .fetch_update(Ordering::AcqRel, Ordering::Acquire, |v| {
477 +             .try_update(Ordering::AcqRel, Ordering::Acquire, |v| {
    |

warning: `contextra-store` (lib) generated 2 warnings (run `cargo fix --lib -p contextra-store` to apply 2 suggestions)
    Finished `test` profile [unoptimized] target(s) in 0.33s
     Running tests/stress/main.rs (target/tsan/x86_64-unknown-linux-gnu/debug/build/contextra-store/b01ac59838ebdade/out/stress-b01ac59838ebdade)

running 15 tests
test amplification_benchmark::run_amplification_benchmark ... ignored, long-running benchmark
test campaign_stress_store::test_campaign_cancel_safety_intent_locks ... ok
test campaign_stress_store::test_campaign_commit_rollback_flush_interleaving_32_tasks ... ok
test campaign_stress_store::test_campaign_group_commit_stress_200_tasks ... ok
test chaos_bitflip_sstable::prop_chaos_sstable_bloomfilter_bitflip ... ok
test chaos_bitflip_sstable::prop_chaos_sstable_datablock_bitflip ... ok
test chaos_bitflip_sstable::prop_chaos_sstable_index_bitflip ... ok
test chaos_matrix::test_chaos_matrix_bitflip_and_crash_recovery ... ignored, Ressourcenintensiver Chaos-Stresstest (Bitflip Infiltration + Crash Recovery). Ausfuehren mit: cargo test -p contextra-store --test chaos_matrix test_chaos_matrix_bitflip_and_crash_recovery -- --ignored
test chaos_matrix::test_chaos_matrix_full_combos ... ignored, Ressourcenintensiver voller Kombinatorik-Stresstest (alle Chaos-Achsen). Ausfuehren mit: cargo test -p contextra-store --test chaos_matrix test_chaos_matrix_full_combos -- --ignored
test chaos_matrix::test_chaos_matrix_task_massacre_and_memory_pressure ... ignored, Ressourcenintensiver Chaos-Stresstest (Task Massacre + Memory Pressure). Ausfuehren mit: cargo test -p contextra-store --test chaos_matrix test_chaos_matrix_task_massacre_and_memory_pressure -- --ignored
test chaos_memory_pressure::test_chaos_memory_pressure_sequential_and_concurrent ... ok
warning: unused workspace dependency `contextra-adapt`
   --> Cargo.toml:105:1
    |
105 | contextra-adapt = { path = "crates/contextra-adapt" }
    | ^^^^^^^^^^^^^^^
    |
    = note: `cargo::unused_workspace_dependencies` is set to `warn` by default
help: consider removing the workspace dependency `contextra-adapt`
warning: unused workspace dependency `contextra-checkpoint`
   --> Cargo.toml:104:1
    |
104 | contextra-checkpoint = { path = "crates/contextra-checkpoint" }
    | ^^^^^^^^^^^^^^^^^^^^
    |
help: consider removing the workspace dependency `contextra-checkpoint`
warning: unused workspace dependency `contextra-graph`
   --> Cargo.toml:107:1
    |
107 | contextra-graph = { path = "crates/contextra-graph" }
    | ^^^^^^^^^^^^^^^
    |
help: consider removing the workspace dependency `contextra-graph`
warning: unused workspace dependency `itoa`
  --> Cargo.toml:67:1
   |
67 | itoa = "1"
   | ^^^^
   |
help: consider removing the workspace dependency `itoa`
warning: unused workspace dependency `regex`
  --> Cargo.toml:72:1
   |
72 | regex = "1"
   | ^^^^^
   |
help: consider removing the workspace dependency `regex`
warning: workspace (manifest) generated 5 warnings
error: profile `b01ac59838ebdade` is not defined
test chaos_bitflip_sstable::prop_chaos_sstable_trailer_bitflip ... ok
test chaos_power_cut::test_chaos_power_cut_sigkill_recovery ... FAILED
test chaos_task_massacre::test_chaos_task_massacre ... ok
test wal_recovery_runtime_stall::test_wal_recovery_linear_throughput_no_runtime_stall has been running for over 60 seconds
test wal_recovery_runtime_stall::test_wal_recovery_linear_throughput_no_runtime_stall ... ok

failures:

---- chaos_power_cut::test_chaos_power_cut_sigkill_recovery stdout ----

thread 'chaos_power_cut::test_chaos_power_cut_sigkill_recovery' (341139) panicked at crates/contextra-store/tests/stress/chaos_power_cut.rs:51:5:
Building chaos_writer example failed
stack backtrace:
   0: __rustc::rust_begin_unwind
   1: core::panicking::panic_fmt
   2: stress::chaos_power_cut::get_chaos_writer_bin
   3: stress::chaos_power_cut::test_chaos_power_cut_sigkill_recovery::{closure#0}
   4: <core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>> as core::future::future::Future>::poll
   5: <tokio::runtime::scheduler::current_thread::CoreGuard>::block_on::<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}::{closure#0}::{closure#0}
   6: <tokio::runtime::scheduler::current_thread::CoreGuard>::block_on::<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}::{closure#0}
   7: <tokio::runtime::scheduler::current_thread::Context>::enter::<core::task::poll::Poll<()>, <tokio::runtime::scheduler::current_thread::CoreGuard>::block_on<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}::{closure#0}>
   8: <tokio::runtime::scheduler::current_thread::CoreGuard>::block_on::<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}
   9: <tokio::runtime::scheduler::current_thread::CoreGuard>::enter::<<tokio::runtime::scheduler::current_thread::CoreGuard>::block_on<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}, core::option::Option<()>>::{closure#0}
  10: <tokio::runtime::context::scoped::Scoped<tokio::runtime::scheduler::Context>>::set::<<tokio::runtime::scheduler::current_thread::CoreGuard>::enter<<tokio::runtime::scheduler::current_thread::CoreGuard>::block_on<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}, core::option::Option<()>>::{closure#0}, (alloc::boxed::Box<tokio::runtime::scheduler::current_thread::Core>, core::option::Option<()>)>
  11: tokio::runtime::context::set_scheduler::<(alloc::boxed::Box<tokio::runtime::scheduler::current_thread::Core>, core::option::Option<()>), <tokio::runtime::scheduler::current_thread::CoreGuard>::enter<<tokio::runtime::scheduler::current_thread::CoreGuard>::block_on<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}, core::option::Option<()>>::{closure#0}>::{closure#0}
  12: <std::thread::local::LocalKey<tokio::runtime::context::Context>>::try_with::<tokio::runtime::context::set_scheduler<(alloc::boxed::Box<tokio::runtime::scheduler::current_thread::Core>, core::option::Option<()>), <tokio::runtime::scheduler::current_thread::CoreGuard>::enter<<tokio::runtime::scheduler::current_thread::CoreGuard>::block_on<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}, core::option::Option<()>>::{closure#0}>::{closure#0}, (alloc::boxed::Box<tokio::runtime::scheduler::current_thread::Core>, core::option::Option<()>)>
  13: <std::thread::local::LocalKey<tokio::runtime::context::Context>>::with::<tokio::runtime::context::set_scheduler<(alloc::boxed::Box<tokio::runtime::scheduler::current_thread::Core>, core::option::Option<()>), <tokio::runtime::scheduler::current_thread::CoreGuard>::enter<<tokio::runtime::scheduler::current_thread::CoreGuard>::block_on<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}, core::option::Option<()>>::{closure#0}>::{closure#0}, (alloc::boxed::Box<tokio::runtime::scheduler::current_thread::Core>, core::option::Option<()>)>
  14: tokio::runtime::context::set_scheduler::<(alloc::boxed::Box<tokio::runtime::scheduler::current_thread::Core>, core::option::Option<()>), <tokio::runtime::scheduler::current_thread::CoreGuard>::enter<<tokio::runtime::scheduler::current_thread::CoreGuard>::block_on<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}, core::option::Option<()>>::{closure#0}>
  15: <tokio::runtime::scheduler::current_thread::CoreGuard>::enter::<<tokio::runtime::scheduler::current_thread::CoreGuard>::block_on<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}, core::option::Option<()>>
  16: <tokio::runtime::scheduler::current_thread::CoreGuard>::block_on::<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>
  17: <tokio::runtime::scheduler::current_thread::CurrentThread>::block_on::<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}
  18: tokio::runtime::context::runtime::enter_runtime::<<tokio::runtime::scheduler::current_thread::CurrentThread>::block_on<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}, ()>
  19: <tokio::runtime::scheduler::current_thread::CurrentThread>::block_on::<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>
  20: <tokio::runtime::runtime::Runtime>::block_on_inner::<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>
  21: <tokio::runtime::runtime::Runtime>::block_on::<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>
  22: stress::chaos_power_cut::test_chaos_power_cut_sigkill_recovery
  23: stress::chaos_power_cut::test_chaos_power_cut_sigkill_recovery::{closure#0}
  24: <stress::chaos_power_cut::test_chaos_power_cut_sigkill_recovery::{closure#0} as core::ops::function::FnOnce<()>>::call_once
  25: <fn() -> core::result::Result<(), alloc::string::String> as core::ops::function::FnOnce<()>>::call_once
note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.


failures:
    chaos_power_cut::test_chaos_power_cut_sigkill_recovery

test result: FAILED. 10 passed; 1 failed; 4 ignored; 0 measured; 0 filtered out; finished in 159.82s

error: test failed, to rerun pass `-p contextra-store --test stress`
error: 1 target failed:
    `-p contextra-store --test stress`
```

## `san__tsan__vector` - FAIL

test:integration: error: test failed, to rerun pass `-p contextra-vector --test integration` | error: 1 target failed: (61 ok) 

```
test hnsw::slot_table::tests::far_slot_is_rejected_without_growth ... ok
test hnsw::slot_table::tests::insert_get_remove_roundtrip ... ok
test hnsw::slot_table::tests::iter_is_sorted_by_slot ... ok
test hnsw::slot_table::tests::remove_trims_trailing_holes ... ok
test hnsw::sq8_bias::tests::test_sq8_bias_calibration ... ok
test hnsw::core_rebuild::tests::test_core_rebuild_no_direct_time_and_deterministic_with_same_seed ... ok
test hnsw::tests::insert_nan_rejected ... ok
test hnsw::tests::test_acorn_search_does_not_relock_while_writer_waits ... ok
test hnsw::tests::test_adaptive_search_does_not_relock_nodes_while_writer_waits ... ok
test hnsw::tests::test_config_rejects_m_beyond_u8_layer_counts ... ok
test hnsw::tests::test_delete ... ok
test hnsw::tests::test_delete_then_insert_keeps_ram_idx_and_doc_id_consistent ... ok
test hnsw::tests::test_far_slot_rejected_before_mutation ... ok
test hnsw::tests::test_filtered_search_resolves_mmap_and_ram_candidates ... ok
test hnsw::tests::test_hnsw_config_builder_and_validation ... ok
test hnsw::tests::test_hnsw_rebuild_exponential_backoff_and_alarm ... ok
test hnsw::tests::test_hnsw_rebuild_metrics_duration ... ok
test hnsw::tests::test_hnsw_topology_and_search_determinism ... ok
test hnsw::tests::test_insert_and_search ... ok
test hnsw::tests::test_insert_surfaces_arena_slot_mismatch_without_appending ... ok
test hnsw::tests::test_insert_traversal_does_not_relock_while_writer_waits ... ok
test hnsw::tests::test_invalid_config_error ... ok
test hnsw::tests::test_rebuild_cannot_renumber_nodes_during_search ... ok
test hnsw::tests::test_search_does_not_relock_mmap_while_writer_waits ... ok
test hnsw::tests::test_try_new_invalid_config_fails_immediately ... ok
test persistence::cache::tests::budget_null_und_uebergrosse_bloecke_werden_nicht_gehalten ... ok
test persistence::cache::tests::budget_wird_nie_ueberschritten ... ok
test persistence::cache::tests::einmaliger_scan_verdraengt_heisse_bloecke_nicht ... ok
test persistence::cache::tests::ghost_treffer_fuehrt_nach_main ... ok
test persistence::cache::tests::ladefehler_wird_weitergereicht_und_nicht_gespeichert ... ok
test hnsw::tests::filtered_sq8_recall_within_f32_minus_0005 has been running for over 60 seconds
test persistence::tests::lesepfade_sind_bitgleich has been running for over 60 seconds
test persistence::tests::lesepfade_sind_bitgleich ... ok
test persistence::tests::test_get_connections_rejects_absurd_length_field ... ok
test persistence::tests::test_get_connections_rejects_out_of_bounds_offset ... ok
test persistence::tests::test_get_vector_rejects_out_of_bounds_offset ... ok
test persistence::tests::test_hnsw_header_roundtrip_and_errors ... ok
test persistence::tests::test_mmap_index_boundary_checks ... ok
test persistence::tests::test_mmap_index_error_paths ... ok
test persistence::tests::test_mmap_save_load_search ... ok
test persistence::tests::test_node_record_roundtrip_and_errors ... ok
test persistence::tests::test_open_rejects_invalid_magic ... ok
test persistence::tests::test_open_rejects_truncated_header ... ok
test persistence::tests::test_open_rejects_unsupported_version ... ok
test persistence::tests::test_v1_legacy_migration_load_degraded_fallback ... ok
test persistence::tests::test_v2_save_load_roundtrip_preserves_per_dim_calibration ... ok
test persistence::tests::test_verify_v3_trailer_rejects_corrupt_inputs ... ok
test quantize::quantize_validation_tests::test_drift_ratio_accumulation_and_pure_calculate_vector_drift ... ok
test quantize::quantize_validation_tests::test_sq8_theoretical_error_bound_property ... ok
test quantize::quantize_validation_tests::test_try_train_with_infinity_returns_invalid_input ... ok
test quantize::quantize_validation_tests::test_try_train_with_nan_returns_invalid_input ... ok
test quantize::tests::test_asymmetric_symmetric_distance_metrics ... ok
test quantize::tests::test_check_drift ... ok
test quantize::tests::test_corrupted_quantizer_returns_err_no_panic ... ok
test quantize::tests::test_dist_dimension_mismatch_returns_error ... ok
test quantize::tests::test_per_dim_better_recall_than_global ... ok
test quantize::tests::test_percentile_clipping_in_try_train ... ok
test quantize::tests::test_percentile_clipping_outlier_recall_improvement ... ok
test quantize::tests::test_prop_per_dim_mse_le_global_mse ... ok
test quantize::tests::test_quantize_clamping_and_drift_counting ... ok
test quantize::tests::test_quantize_dequantize_roundtrip ... ok
test quantize::tests::test_quantized_search_no_panic ... ok
test quantize::tests::test_quantizer_try_train_guards ... ok
test quantize::tests::test_serde_roundtrip ... ok
test quantize::tests::test_train_empty_batch ... ok
test types::rng_golden_tests::layer_rng_folge_unveraendert ... ok
test hnsw::tests::filtered_sq8_recall_within_f32_minus_0005 ... ok

test result: ok. 77 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 440.74s


##### test:integration: cargo +nightly test -p contextra-vector --locked --no-fail-fast --target x86_64-unknown-linux-gnu -Zbuild-std --test integration -- --test-threads=2
warning: unused workspace dependency `contextra-adapt`
   --> Cargo.toml:105:1
    |
105 | contextra-adapt = { path = "crates/contextra-adapt" }
    | ^^^^^^^^^^^^^^^
    |
    = note: `cargo::unused_workspace_dependencies` is set to `warn` by default
help: consider removing the workspace dependency `contextra-adapt`
warning: unused workspace dependency `contextra-checkpoint`
   --> Cargo.toml:104:1
    |
104 | contextra-checkpoint = { path = "crates/contextra-checkpoint" }
    | ^^^^^^^^^^^^^^^^^^^^
    |
help: consider removing the workspace dependency `contextra-checkpoint`
warning: unused workspace dependency `contextra-graph`
   --> Cargo.toml:107:1
    |
107 | contextra-graph = { path = "crates/contextra-graph" }
    | ^^^^^^^^^^^^^^^
    |
help: consider removing the workspace dependency `contextra-graph`
warning: unused workspace dependency `itoa`
  --> Cargo.toml:67:1
   |
67 | itoa = "1"
   | ^^^^
   |
help: consider removing the workspace dependency `itoa`
warning: unused workspace dependency `regex`
  --> Cargo.toml:72:1
   |
72 | regex = "1"
   | ^^^^^
   |
help: consider removing the workspace dependency `regex`
warning: workspace (manifest) generated 5 warnings
    Finished `test` profile [unoptimized] target(s) in 0.32s
     Running tests/integration.rs (target/tsan/x86_64-unknown-linux-gnu/debug/build/contextra-vector/5a5b1b33977be379/out/integration-5a5b1b33977be379)

running 62 tests
test acorn_naive_recall::test_gamma_edge_budget_edge_cases ... ok
test acorn_naive_recall::test_gamma_edge_budget_monotonicity ... ok
test acorn_naive_recall::test_naive_reference_top_k_with_equality_predicate ... ok
test campaign_j41_vector::test_j41_docid_u128_truncation_oracle ... ok
test campaign_j41_vector::test_j41_neighbor_count_u8_truncation_oracle ... ok
test distance_determinism::test_dot_product_determinism ... ok
test distance_determinism::test_cosine_determinism ... ok
test distance_determinism_test::test_distance_bit_determinism_repetitions ... ok
test durable_gate::raw_durability_calls_only_in_durable_rs ... ok
test distance_determinism::test_euclidean_determinism ... ok
test finite_validation_edge_cases::clean_vectors_pass_for_all_lengths_and_alignments ... ok
test finite_validation_edge_cases::compute_distance_rejects_bad_input_in_either_argument ... ok
test finite_validation_edge_cases::empty_slice_is_valid ... ok
test finite_validation_edge_cases::error_text_is_unchanged ... ok
test golden_distance_oracle::test_bytes_kernel_equivalence_golden_table ... ok
test golden_distance_oracle::test_fault_and_edge_cases ... ok
test golden_distance_oracle::test_golden_table_values ... ok
test mmap_malformed_data_test::test_mmap_connection_len_overflow_returns_err ... ok
test mmap_malformed_data_test::test_mmap_open_empty_file_returns_error ... ok
test mmap_malformed_data_test::test_mmap_open_exact_file_sizes_no_panic ... ok
test mmap_malformed_data_test::test_mmap_open_huge_node_count_no_panic ... ok
test mmap_malformed_data_test::test_mmap_open_truncated_file_returns_error ... ok
test mmap_malformed_data_test::test_mmap_open_wrong_magic_returns_error ... ok
test mmap_malformed_data_test::test_try_from_bytes_empty_slice_returns_error ... ok
test mmap_malformed_data_test::test_try_from_bytes_truncated_header_returns_error ... ok
test mmap_malformed_data_test::test_try_from_bytes_wrong_magic_returns_error ... ok
test mmap_malformed_data_test::test_try_from_bytes_wrong_version_returns_error ... ok
test mmap_open_mode_test::calibration_beyond_payload_is_section_bounds ... ok
test mmap_open_mode_test::connections_before_node_region_end_is_offset_order ... ok
test mmap_open_mode_test::fast_skips_full_checksum_full_and_verify_integrity_detect_it ... ok
test mmap_open_mode_test::fast_still_detects_missing_trailer ... ok
test mmap_open_mode_test::node_region_beyond_payload_is_section_bounds ... ok
test mmap_open_mode_test::nodes_offset_inside_header_is_header_size ... ok
test mmap_open_mode_test::v2_pre_bias_layout_does_not_read_node_bytes_as_bias ... ok
test mmap_open_mode_test::v3_file_shorter_than_its_header_is_truncated_header ... ok
test mmap_open_mode_test::valid_v4_opens_in_both_modes ... ok
test nan_validation_test::test_nan_infinity_strict_rejection ... ok
test overflow_guard::cosine_lehnt_nullvektor_ab ... ok
test overflow_guard::failed_overwrite_leaves_slot_unchanged ... ok
test overflow_guard::insert_rejects_overflowing_values ... ok
test overflow_guard::prop_accepted_vectors_yield_finite_distances ... ok
test overflow_guard::query_rejects_overflowing_values_flat_and_graph ... ok
test overflow_guard::rejected_first_insert_does_not_fix_dimension ... ok
test pread_path_test::entfernte_datei_bleibt_ueber_den_deskriptor_lesbar ... ok
test pread_path_test::kleines_budget_wird_eingehalten ... ok
test pread_path_test::standard_open_liest_per_pread_im_budget ... ok
test pread_path_test::trunkierung_nach_dem_oeffnen_ist_ein_fehler_kein_sigbus ... ok
test proptest_distance_quantize::prop_cosine_self_distance_is_zero ... ok
test proptest_distance_quantize::prop_dimension_mismatch_returns_err ... ok
test proptest_distance_quantize::prop_euclidean_non_negative ... ok
test proptest_distance_quantize::prop_sq8_quantize_dequantize_roundtrip ... ok
test proptest_distance_quantize::test_compute_distance_with_extreme_values_no_panic ... ok
test proptest_distance_quantize::test_cosine_zero_vector_is_handled ... ok
test registration_gate::every_test_file_is_registered ... ok
test registration_gate::feature_gated_test_files_are_rejected ... ok
test registration_gate::pub_fn_and_file_budget ... FAILED
test finite_validation_edge_cases::bad_value_at_every_position_is_rejected ... ok
test simd_numerical_audit::test_extreme_and_special_values ... ok
test simd_numerical_audit::test_simd_vs_scalar_vs_f64_all_metrics ... ok
test sq8_bias_calibration::test_sq8_bias_calibration_and_persistence ... ok
test sq8_error_bound_proptest::test_sq8_reconstruction_error_bound_proptest ... ok
test simd_numerical_audit::prop_simd_vs_f64_parity_random_vectors ... ok

failures:

---- registration_gate::pub_fn_and_file_budget stdout ----

thread 'registration_gate::pub_fn_and_file_budget' (341985) panicked at crates/contextra-vector/tests/registration_gate.rs:99:5:
src/ hat 126 pub fn (> 120)
stack backtrace:
   0: __rustc::rust_begin_unwind
   1: core::panicking::panic_fmt
   2: integration::registration_gate::pub_fn_and_file_budget
   3: integration::registration_gate::pub_fn_and_file_budget::{closure#0}
   4: <integration::registration_gate::pub_fn_and_file_budget::{closure#0} as core::ops::function::FnOnce<()>>::call_once
   5: <fn() -> core::result::Result<(), alloc::string::String> as core::ops::function::FnOnce<()>>::call_once
note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.


failures:
    registration_gate::pub_fn_and_file_budget

test result: FAILED. 61 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 33.23s

error: test failed, to rerun pass `-p contextra-vector --test integration`
error: 1 target failed:
    `-p contextra-vector --test integration`
```

## `fuzz__ingest__fuzz_detect` - FAIL

rc=1

```
$ cargo +nightly fuzz run fuzz_detect -- -max_total_time=45 -rss_limit_mb=2048
# cwd=<REPO>/crates/contextra-ingest wiederholungen=1 timeout=1845s speicherlimit=6.0GiB TMPDIR=<REPO>/evidence/bench-20261217T164344Z-f9e595156/tmp

Error: manifest `<REPO>/crates/contextra-ingest/fuzz/Cargo.toml` does not look like a cargo-fuzz manifest. Add following lines to override:
[package.metadata]
cargo-fuzz = true

Stack backtrace:
   0: <anyhow::Error>::msg::<alloc::string::String>
   1: <cargo_fuzz::project::FuzzProject>::new
   2: cargo_fuzz::main
   3: std::sys::backtrace::__rust_begin_short_backtrace::<fn() -> core::result::Result<(), anyhow::Error>, core::result::Result<(), anyhow::Error>>
   4: std::rt::lang_start::<core::result::Result<(), anyhow::Error>>::{closure#0}
   5: std::rt::lang_start_internal
   6: main
   7: <unknown>
   8: __libc_start_main
   9: _start
```

## `fuzz__ingest__fuzz_docx` - FAIL

rc=1

```
$ cargo +nightly fuzz run fuzz_docx -- -max_total_time=45 -rss_limit_mb=2048
# cwd=<REPO>/crates/contextra-ingest wiederholungen=1 timeout=1845s speicherlimit=6.0GiB TMPDIR=<REPO>/evidence/bench-20261217T164344Z-f9e595156/tmp

Error: manifest `<REPO>/crates/contextra-ingest/fuzz/Cargo.toml` does not look like a cargo-fuzz manifest. Add following lines to override:
[package.metadata]
cargo-fuzz = true

Stack backtrace:
   0: <anyhow::Error>::msg::<alloc::string::String>
   1: <cargo_fuzz::project::FuzzProject>::new
   2: cargo_fuzz::main
   3: std::sys::backtrace::__rust_begin_short_backtrace::<fn() -> core::result::Result<(), anyhow::Error>, core::result::Result<(), anyhow::Error>>
   4: std::rt::lang_start::<core::result::Result<(), anyhow::Error>>::{closure#0}
   5: std::rt::lang_start_internal
   6: main
   7: <unknown>
   8: __libc_start_main
   9: _start
```

## `fuzz__ingest__fuzz_email` - FAIL

rc=1

```
$ cargo +nightly fuzz run fuzz_email -- -max_total_time=45 -rss_limit_mb=2048
# cwd=<REPO>/crates/contextra-ingest wiederholungen=1 timeout=1845s speicherlimit=6.0GiB TMPDIR=<REPO>/evidence/bench-20261217T164344Z-f9e595156/tmp

Error: manifest `<REPO>/crates/contextra-ingest/fuzz/Cargo.toml` does not look like a cargo-fuzz manifest. Add following lines to override:
[package.metadata]
cargo-fuzz = true

Stack backtrace:
   0: <anyhow::Error>::msg::<alloc::string::String>
   1: <cargo_fuzz::project::FuzzProject>::new
   2: cargo_fuzz::main
   3: std::sys::backtrace::__rust_begin_short_backtrace::<fn() -> core::result::Result<(), anyhow::Error>, core::result::Result<(), anyhow::Error>>
   4: std::rt::lang_start::<core::result::Result<(), anyhow::Error>>::{closure#0}
   5: std::rt::lang_start_internal
   6: main
   7: <unknown>
   8: __libc_start_main
   9: _start
```

## `fuzz__ingest__fuzz_pdf` - FAIL

rc=1

```
$ cargo +nightly fuzz run fuzz_pdf -- -max_total_time=45 -rss_limit_mb=2048
# cwd=<REPO>/crates/contextra-ingest wiederholungen=1 timeout=1845s speicherlimit=6.0GiB TMPDIR=<REPO>/evidence/bench-20261217T164344Z-f9e595156/tmp

Error: manifest `<REPO>/crates/contextra-ingest/fuzz/Cargo.toml` does not look like a cargo-fuzz manifest. Add following lines to override:
[package.metadata]
cargo-fuzz = true

Stack backtrace:
   0: <anyhow::Error>::msg::<alloc::string::String>
   1: <cargo_fuzz::project::FuzzProject>::new
   2: cargo_fuzz::main
   3: std::sys::backtrace::__rust_begin_short_backtrace::<fn() -> core::result::Result<(), anyhow::Error>, core::result::Result<(), anyhow::Error>>
   4: std::rt::lang_start::<core::result::Result<(), anyhow::Error>>::{closure#0}
   5: std::rt::lang_start_internal
   6: main
   7: <unknown>
   8: __libc_start_main
   9: _start
```

## `fuzz__ingest__fuzz_pipeline` - FAIL

rc=1

```
$ cargo +nightly fuzz run fuzz_pipeline -- -max_total_time=45 -rss_limit_mb=2048
# cwd=<REPO>/crates/contextra-ingest wiederholungen=1 timeout=1845s speicherlimit=6.0GiB TMPDIR=<REPO>/evidence/bench-20261217T164344Z-f9e595156/tmp

Error: manifest `<REPO>/crates/contextra-ingest/fuzz/Cargo.toml` does not look like a cargo-fuzz manifest. Add following lines to override:
[package.metadata]
cargo-fuzz = true

Stack backtrace:
   0: <anyhow::Error>::msg::<alloc::string::String>
   1: <cargo_fuzz::project::FuzzProject>::new
   2: cargo_fuzz::main
   3: std::sys::backtrace::__rust_begin_short_backtrace::<fn() -> core::result::Result<(), anyhow::Error>, core::result::Result<(), anyhow::Error>>
   4: std::rt::lang_start::<core::result::Result<(), anyhow::Error>>::{closure#0}
   5: std::rt::lang_start_internal
   6: main
   7: <unknown>
   8: __libc_start_main
   9: _start
```

## `fuzz__ingest__fuzz_safe_archive` - FAIL

rc=1

```
$ cargo +nightly fuzz run fuzz_safe_archive -- -max_total_time=45 -rss_limit_mb=2048
# cwd=<REPO>/crates/contextra-ingest wiederholungen=1 timeout=1845s speicherlimit=6.0GiB TMPDIR=<REPO>/evidence/bench-20261217T164344Z-f9e595156/tmp

Error: manifest `<REPO>/crates/contextra-ingest/fuzz/Cargo.toml` does not look like a cargo-fuzz manifest. Add following lines to override:
[package.metadata]
cargo-fuzz = true

Stack backtrace:
   0: <anyhow::Error>::msg::<alloc::string::String>
   1: <cargo_fuzz::project::FuzzProject>::new
   2: cargo_fuzz::main
   3: std::sys::backtrace::__rust_begin_short_backtrace::<fn() -> core::result::Result<(), anyhow::Error>, core::result::Result<(), anyhow::Error>>
   4: std::rt::lang_start::<core::result::Result<(), anyhow::Error>>::{closure#0}
   5: std::rt::lang_start_internal
   6: main
   7: <unknown>
   8: __libc_start_main
   9: _start
```

## `fuzz__ingest__fuzz_safe_xml` - FAIL

rc=1

```
$ cargo +nightly fuzz run fuzz_safe_xml -- -max_total_time=45 -rss_limit_mb=2048
# cwd=<REPO>/crates/contextra-ingest wiederholungen=1 timeout=1845s speicherlimit=6.0GiB TMPDIR=<REPO>/evidence/bench-20261217T164344Z-f9e595156/tmp

Error: manifest `<REPO>/crates/contextra-ingest/fuzz/Cargo.toml` does not look like a cargo-fuzz manifest. Add following lines to override:
[package.metadata]
cargo-fuzz = true

Stack backtrace:
   0: <anyhow::Error>::msg::<alloc::string::String>
   1: <cargo_fuzz::project::FuzzProject>::new
   2: cargo_fuzz::main
   3: std::sys::backtrace::__rust_begin_short_backtrace::<fn() -> core::result::Result<(), anyhow::Error>, core::result::Result<(), anyhow::Error>>
   4: std::rt::lang_start::<core::result::Result<(), anyhow::Error>>::{closure#0}
   5: std::rt::lang_start_internal
   6: main
   7: <unknown>
   8: __libc_start_main
   9: _start
```

## `fuzz__ingest__fuzz_text` - FAIL

rc=1

```
$ cargo +nightly fuzz run fuzz_text -- -max_total_time=45 -rss_limit_mb=2048
# cwd=<REPO>/crates/contextra-ingest wiederholungen=1 timeout=1845s speicherlimit=6.0GiB TMPDIR=<REPO>/evidence/bench-20261217T164344Z-f9e595156/tmp

Error: manifest `<REPO>/crates/contextra-ingest/fuzz/Cargo.toml` does not look like a cargo-fuzz manifest. Add following lines to override:
[package.metadata]
cargo-fuzz = true

Stack backtrace:
   0: <anyhow::Error>::msg::<alloc::string::String>
   1: <cargo_fuzz::project::FuzzProject>::new
   2: cargo_fuzz::main
   3: std::sys::backtrace::__rust_begin_short_backtrace::<fn() -> core::result::Result<(), anyhow::Error>, core::result::Result<(), anyhow::Error>>
   4: std::rt::lang_start::<core::result::Result<(), anyhow::Error>>::{closure#0}
   5: std::rt::lang_start_internal
   6: main
   7: <unknown>
   8: __libc_start_main
   9: _start
```

## `e2e_acceptance` - FAIL

error: test failed, to rerun pass `-p contextra-e2e --test e2e`

```
$ cargo test -p contextra-e2e --features acceptance --locked
# cwd=<REPO> wiederholungen=1 timeout=3600s speicherlimit=6.0GiB TMPDIR=<REPO>/evidence/bench-20261217T164344Z-f9e595156/tmp

   Compiling libc v0.2.189
   Compiling linux-raw-sys v0.12.1
   Compiling rustix v1.1.6
   Compiling getrandom v0.4.3
   Compiling serde_core v1.0.229
   Compiling once_cell v1.21.4
   Compiling memchr v2.8.3
   Compiling tempfile v3.27.0
   Compiling serde_json v1.0.157
   Compiling contextra-e2e v0.1.0 (<REPO>/tests/e2e)
    Finished `test` profile [unoptimized] target(s) in 7.52s
     Running unittests src/lib.rs (target/debug/deps/contextra_e2e-e3562c5e2dbe80ab)

running 0 tests

test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

     Running tests/e2e.rs (target/debug/deps/e2e-76b11be75ede2ee4)

running 7 tests
test e2e_3_kill_during_bulk_ingest ... FAILED
test e2e_1_mcp_delete_removes_all_chunks ... ok
test e2e_2_degraded_then_backfill ... ok
test e2e_2_permanent_embed_error_stops_backfill ... ok
test e2e_exit_codes_entsprechen_d110 ... ok
test e2e_0_pdf_docx ... ok
test e2e_0_ingest_search_delete_restart ... ok

failures:

---- e2e_3_kill_during_bulk_ingest stdout ----
Error: "contextra [\"search\", \"kopfaaaa\", \"--json\"]: exit status: 3\nstderr: contextra: Not found: collection not found: default\nHinweis: Ziel prüfen oder zuerst anlegen"


failures:
    e2e_3_kill_during_bulk_ingest

test result: FAILED. 6 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 21.09s

error: test failed, to rerun pass `-p contextra-e2e --test e2e`
```

## `miri__store__sb` - TIMEOUT

Zeitlimit 20 min, 0 Tests ok, 19 ausgelassen (Iterationen per cfg!(miri) kuerzen)

```
          4: <io_seam::real_fs::RealFs as contextra_ports::Vfs>::sync_dir
              at crates/contextra-store/src/io_seam/real_fs.rs:236:9: 236:38
          5: <std::sync::Arc<dyn contextra_ports::Vfs> as contextra_ports::Vfs>::sync_dir
              at crates/contextra-ports/src/vfs.rs:472:9: 472:32
          6: sstable::builder::SstableBuilder::finish::{closure#0}
              at crates/contextra-store/src/sstable/builder.rs:661:25: 661:50
          7: compaction::tests::basic::create_test_sstable::{closure#0}
              at crates/contextra-store/src/compaction/tests/basic.rs:21:22: 21:27
          8: compaction::tests::basic::test_maybe_compact_full_cycle::{closure#0}
              at crates/contextra-store/src/compaction/tests/basic.rs:592:10: 592:15
          9: <std::pin::Pin<&mut dyn futures::Future<Output = ()>> as futures::Future>::poll
              at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/future/future.rs:133:9: 133:61
          10: tokio::runtime::scheduler::current_thread::CoreGuard::<'_>::block_on::<std::pin::Pin<&mut dyn futures::Future<Output = ()>>>::{closure#0}::{closure#0}::{closure#0}
              at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/runtime/scheduler/current_thread/mod.rs:830:54: 830:83
          11: tokio::task::coop::with_budget::<std::task::Poll<()>, {closure@tokio::runtime::scheduler::current_thread::CoreGuard<'_>::block_on<std::pin::Pin<&mut dyn futures::Future<Output = ()>>>::{closure#0}::{closure#0}::{closure#0}}>
              at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/task/coop/mod.rs:167:5: 167:8
          12: tokio::task::coop::budget::<std::task::Poll<()>, {closure@tokio::runtime::scheduler::current_thread::CoreGuard<'_>::block_on<std::pin::Pin<&mut dyn futures::Future<Output = ()>>>::{closure#0}::{closure#0}::{closure#0}}>
              at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/task/coop/mod.rs:133:5: 133:38
          13: tokio::runtime::scheduler::current_thread::CoreGuard::<'_>::block_on::<std::pin::Pin<&mut dyn futures::Future<Output = ()>>>::{closure#0}::{closure#0}
              at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/runtime/scheduler/current_thread/mod.rs:830:25: 830:84
          14: tokio::runtime::scheduler::current_thread::Context::enter::<std::task::Poll<()>, {closure@tokio::runtime::scheduler::current_thread::CoreGuard<'_>::block_on<std::pin::Pin<&mut dyn futures::Future<Output = ()>>>::{closure#0}::{closure#0}}>
              at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/runtime/scheduler/current_thread/mod.rs:486:19: 486:22
          15: tokio::runtime::scheduler::current_thread::CoreGuard::<'_>::block_on::<std::pin::Pin<&mut dyn futures::Future<Output = ()>>>::{closure#0}
              at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/runtime/scheduler/current_thread/mod.rs:829:36: 831:23
          16: tokio::runtime::scheduler::current_thread::CoreGuard::<'_>::enter::<{closure@tokio::runtime::scheduler::current_thread::CoreGuard<'_>::block_on<std::pin::Pin<&mut dyn futures::Future<Output = ()>>>::{closure#0}}, std::option::Option<()>>::{closure#0}
              at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/runtime/scheduler/current_thread/mod.rs:906:68: 906:84
          17: tokio::runtime::context::scoped::Scoped::<tokio::runtime::scheduler::Context>::set::<{closure@tokio::runtime::scheduler::current_thread::CoreGuard<'_>::enter<{closure@tokio::runtime::scheduler::current_thread::CoreGuard<'_>::block_on<std::pin::Pin<&mut dyn futures::Future<Output = ()>>>::{closure#0}}, std::option::Option<()>>::{closure#0}}, (std::boxed::Box<tokio::runtime::scheduler::current_thread::Core>, std::option::Option<()>)>
              at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/runtime/context/scoped.rs:40:9: 40:12
          18: tokio::runtime::context::set_scheduler::<(std::boxed::Box<tokio::runtime::scheduler::current_thread::Core>, std::option::Option<()>), {closure@tokio::runtime::scheduler::current_thread::CoreGuard<'_>::enter<{closure@tokio::runtime::scheduler::current_thread::CoreGuard<'_>::block_on<std::pin::Pin<&mut dyn futures::Future<Output = ()>>>::{closure#0}}, std::option::Option<()>>::{closure#0}}>::{closure#0}
              at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/runtime/context.rs:186:26: 186:47
          19: std::thread::LocalKey::<tokio::runtime::context::Context>::try_with::<{closure@tokio::runtime::context::set_scheduler<(std::boxed::Box<tokio::runtime::scheduler::current_thread::Core>, std::option::Option<()>), {closure@tokio::runtime::scheduler::current_thread::CoreGuard<'_>::enter<{closure@tokio::runtime::scheduler::current_thread::CoreGuard<'_>::block_on<std::pin::Pin<&mut dyn futures::Future<Output = ()>>>::{closure#0}}, std::option::Option<()>>::{closure#0}}>::{closure#0}}, (std::boxed::Box<tokio::runtime::scheduler::current_thread::Core>, std::option::Option<()>)>
              at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/local.rs:470:12: 470:27
          20: std::thread::LocalKey::<tokio::runtime::context::Context>::with::<{closure@tokio::runtime::context::set_scheduler<(std::boxed::Box<tokio::runtime::scheduler::current_thread::Core>, std::option::Option<()>), {closure@tokio::runtime::scheduler::current_thread::CoreGuard<'_>::enter<{closure@tokio::runtime::scheduler::current_thread::CoreGuard<'_>::block_on<std::pin::Pin<&mut dyn futures::Future<Output = ()>>>::{closure#0}}, std::option::Option<()>>::{closure#0}}>::{closure#0}}, (std::boxed::Box<tokio::runtime::scheduler::current_thread::Core>, std::option::Option<()>)>
              at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/local.rs:434:15: 434:31
          21: tokio::runtime::context::set_scheduler::<(std::boxed::Box<tokio::runtime::scheduler::current_thread::Core>, std::option::Option<()>), {closure@tokio::runtime::scheduler::current_thread::CoreGuard<'_>::enter<{closure@tokio::runtime::scheduler::current_thread::CoreGuard<'_>::block_on<std::pin::Pin<&mut dyn futures::Future<Output = ()>>>::{closure#0}}, std::option::Option<()>>::{closure#0}}>
              at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/runtime/context.rs:186:9: 186:48
          22: tokio::runtime::scheduler::current_thread::CoreGuard::<'_>::enter::<{closure@tokio::runtime::scheduler::current_thread::CoreGuard<'_>::block_on<std::pin::Pin<&mut dyn futures::Future<Output = ()>>>::{closure#0}}, std::option::Option<()>>
              at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/runtime/scheduler/current_thread/mod.rs:906:27: 906:85
          23: tokio::runtime::scheduler::current_thread::CoreGuard::<'_>::block_on::<std::pin::Pin<&mut dyn futures::Future<Output = ()>>>
              at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/runtime/scheduler/current_thread/mod.rs:819:19: 883:11
          24: tokio::runtime::scheduler::current_thread::CurrentThread::block_on::<std::pin::Pin<&mut dyn futures::Future<Output = ()>>>::{closure#0}
              at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/runtime/scheduler/current_thread/mod.rs:216:28: 216:49
          25: tokio::runtime::context::runtime::enter_runtime::<{closure@tokio::runtime::scheduler::current_thread::CurrentThread::block_on<std::pin::Pin<&mut dyn futures::Future<Output = ()>>>::{closure#0}}, ()>
              at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/runtime/context/runtime.rs:65:16: 65:38
          26: tokio::runtime::scheduler::current_thread::CurrentThread::block_on::<std::pin::Pin<&mut dyn futures::Future<Output = ()>>>
              at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/runtime/scheduler/current_thread/mod.rs:204:9: 239:11
          27: tokio::runtime::Runtime::block_on_inner::<std::pin::Pin<&mut dyn futures::Future<Output = ()>>>
              at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/runtime/runtime.rs:379:47: 379:88
          28: tokio::runtime::Runtime::block_on::<std::pin::Pin<&mut dyn futures::Future<Output = ()>>>
              at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/runtime/runtime.rs:348:13: 348:74
          29: compaction::tests::basic::test_maybe_compact_full_cycle
              at crates/contextra-store/src/compaction/tests/basic.rs:616:5: 616:34
          30: compaction::tests::basic::test_maybe_compact_full_cycle::{closure#0}
              at crates/contextra-store/src/compaction/tests/basic.rs:548:41: 548:41
          31: <{closure@crates/contextra-store/src/compaction/tests/basic.rs:548:7: 617:2} as std::ops::FnOnce<()>>::call_once - shim
              at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/ops/function.rs:250:5: 250:71
          32: <fn() -> std::result::Result<(), std::string::String> as std::ops::FnOnce<()>>::call_once - shim(fn() -> std::result::Result<(), std::string::String>)
              at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/ops/function.rs:250:5: 250:71
          33: test::__rust_begin_short_backtrace::<std::result::Result<(), std::string::String>, fn() -> std::result::Result<(), std::string::String>>
              at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:701:18: 701:21
          34: test::types::RunnableTest::run
              at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/types.rs:147:40: 147:71
          35: test::run_test_in_process::{closure#0}
              at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:724:60: 724:79
          36: <std::panic::AssertUnwindSafe<{closure@test::run_test_in_process::{closure#0}}> as std::ops::FnOnce<()>>::call_once
              at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/panic/unwind_safe.rs:275:9: 275:19
          37: std::panicking::catch_unwind::do_call::<std::panic::AssertUnwindSafe<{closure@test::run_test_in_process::{closure#0}}>, std::result::Result<(), std::string::String>>
              at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panicking.rs:573:43: 573:46
          38: std::panicking::catch_unwind::<std::result::Result<(), std::string::String>, std::panic::AssertUnwindSafe<{closure@test::run_test_in_process::{closure#0}}>>
              at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panicking.rs:541:19: 541:77
          39: std::panic::catch_unwind::<std::panic::AssertUnwindSafe<{closure@test::run_test_in_process::{closure#0}}>, std::result::Result<(), std::string::String>>
              at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panic.rs:359:14: 359:40
          40: test::run_test_in_process
              at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:724:27: 724:81
          41: test::run_test::{closure#0}
              at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:645:43: 653:18
          42: test::run_test::{closure#1}
              at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:675:41: 675:83
          43: std::sys::backtrace::__rust_begin_short_backtrace::<{closure@test::run_test::{closure#1}}, ()>
              at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/sys/backtrace.rs:166:18: 166:21
          44: std::thread::lifecycle::spawn_unchecked::<'_, {closure@test::run_test::{closure#1}}, ()>::{closure#1}::{closure#0}
              at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/lifecycle.rs:70:13: 70:67
          45: <std::panic::AssertUnwindSafe<{closure@std::thread::lifecycle::spawn_unchecked<'_, {closure@test::run_test::{closure#1}}, ()>::{closure#1}::{closure#0}}> as std::ops::FnOnce<()>>::call_once
              at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/panic/unwind_safe.rs:275:9: 275:19
          46: std::panicking::catch_unwind::do_call::<std::panic::AssertUnwindSafe<{closure@std::thread::lifecycle::spawn_unchecked<'_, {closure@test::run_test::{closure#1}}, ()>::{closure#1}::{closure#0}}>, ()>
              at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panicking.rs:573:43: 573:46
          47: std::panicking::catch_unwind::<(), std::panic::AssertUnwindSafe<{closure@std::thread::lifecycle::spawn_unchecked<'_, {closure@test::run_test::{closure#1}}, ()>::{closure#1}::{closure#0}}>>
              at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panicking.rs:541:19: 541:77
          48: std::panic::catch_unwind::<std::panic::AssertUnwindSafe<{closure@std::thread::lifecycle::spawn_unchecked<'_, {closure@test::run_test::{closure#1}}, ()>::{closure#1}::{closure#0}}>, ()>
              at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panic.rs:359:14: 359:40
          49: std::thread::lifecycle::spawn_unchecked::<'_, {closure@test::run_test::{closure#1}}, ()>::{closure#1}
              at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/lifecycle.rs:68:26: 71:12
          50: <{closure@std::thread::lifecycle::spawn_unchecked<'_, {closure@test::run_test::{closure#1}}, ()>::{closure#1}} as std::ops::FnOnce<()>>::call_once - shim(vtable)
              at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/ops/function.rs:250:5: 250:71
          51: <std::boxed::Box<dyn std::ops::FnOnce() + std::marker::Send> as std::ops::FnOnce<()>>::call_once
              at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/alloc/src/boxed.rs:2387:9: 2387:52
          52: std::sys::thread::unix::Thread::new::thread_start
              at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/sys/thread/unix.rs:127:17: 127:29

error: aborting due to 1 previous error; 2 warnings emitted

error: test failed, to rerun pass `-p contextra-store --lib`

Caused by:
  process didn't exit successfully: `<HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/bin/cargo-miri runner <REPO>/target/miri/miri/x86_64-unknown-linux-gnu/debug/build/contextra-store/ebbad206825bb995/out/contextra_store-ebbad206825bb995 --test-threads=1 --skip 'compaction::tests::advanced::test_compaction_concurrent_rollback_flush_no_panic' --skip 'compaction::tests::advanced::test_compaction_pressure_awareness' --skip 'compaction::tests::advanced::test_compaction_single_lock_candidate_selection_concurrency' --skip 'compaction::tests::advanced::test_compaction_stress_and_gc' --skip 'compaction::tests::advanced::test_compaction_swap_maintains_shadowing_order_without_restart' --skip 'compaction::tests::advanced::test_concurrent_flush_and_compact_is_safe' --skip 'compaction::tests::advanced::test_mvcc_floor_version_retained_for_active_snapshot' --skip 'compaction::tests::advanced::test_phantom_data_after_partial_compaction' --skip 'compaction::tests::advanced::test_tombstone_retention_floor_with_active_snapshot' --skip 'compaction::tests::basic::test_compact_all_and_compact_range_neutral_maintenance' --skip 'compaction::tests::basic::test_compaction_aborts_on_concurrent_modification' --skip 'compaction::tests::basic::test_compaction_aborts_when_peak_memory_exceeds_limit' --skip 'compaction::tests::basic::test_compaction_backpressure_timeout_exceeded' --skip 'compaction::tests::basic::test_compaction_candidate_selection_follows_chronological_order' --skip 'compaction::tests::basic::test_compaction_removes_uuid_sidecar_files' --skip 'compaction::tests::basic::test_compaction_succeeds_when_peak_memory_within_limit' --skip 'compaction::tests::basic::test_compaction_swap_debug_assert_detects_unsorted_list' --skip 'compaction::tests::basic::test_compaction_swap_restores_shadowing_order_without_restart'` (exit status: 1)
note: test exited abnormally; to see the full output pass --no-capture to the harness.
error: 1 target failed:
    `-p contextra-store --lib`

$ MIRIFLAGS='-Zmiri-strict-provenance -Zmiri-symbolic-alignment-check -Zmiri-backtrace=full -Zmiri-disable-isolation' cargo +nightly miri test -p contextra-store --locked --no-fail-fast --features fault-injection,test-hooks --lib -- --test-threads=1 --skip compaction::tests::advanced::test_compaction_concurrent_rollback_flush_no_panic --skip compaction::tests::advanced::test_compaction_pressure_awareness --skip compaction::tests::advanced::test_compaction_single_lock_candidate_selection_concurrency --skip compaction::tests::advanced::test_compaction_stress_and_gc --skip compaction::tests::advanced::test_compaction_swap_maintains_shadowing_order_without_restart --skip compaction::tests::advanced::test_concurrent_flush_and_compact_is_safe --skip compaction::tests::advanced::test_mvcc_floor_version_retained_for_active_snapshot --skip compaction::tests::advanced::test_phantom_data_after_partial_compaction --skip compaction::tests::advanced::test_tombstone_retention_floor_with_active_snapshot --skip compaction::tests::basic::test_compact_all_and_compact_range_neutral_maintenance --skip compaction::tests::basic::test_compaction_aborts_on_concurrent_modification --skip compaction::tests::basic::test_compaction_aborts_when_peak_memory_exceeds_limit --skip compaction::tests::basic::test_compaction_backpressure_timeout_exceeded --skip compaction::tests::basic::test_compaction_candidate_selection_follows_chronological_order --skip compaction::tests::basic::test_compaction_removes_uuid_sidecar_files --skip compaction::tests::basic::test_compaction_succeeds_when_peak_memory_within_limit --skip compaction::tests::basic::test_compaction_swap_debug_assert_detects_unsorted_list --skip compaction::tests::basic::test_compaction_swap_restores_shadowing_order_without_restart --skip compaction::tests::basic::test_maybe_compact_full_cycle
warning: unused workspace dependency `contextra-adapt`
   --> Cargo.toml:105:1
    |
105 | contextra-adapt = { path = "crates/contextra-adapt" }
    | ^^^^^^^^^^^^^^^
    |
    = note: `cargo::unused_workspace_dependencies` is set to `warn` by default
help: consider removing the workspace dependency `contextra-adapt`
warning: unused workspace dependency `contextra-checkpoint`
   --> Cargo.toml:104:1
    |
104 | contextra-checkpoint = { path = "crates/contextra-checkpoint" }
    | ^^^^^^^^^^^^^^^^^^^^
    |
help: consider removing the workspace dependency `contextra-checkpoint`
warning: unused workspace dependency `contextra-graph`
   --> Cargo.toml:107:1
    |
107 | contextra-graph = { path = "crates/contextra-graph" }
    | ^^^^^^^^^^^^^^^
    |
help: consider removing the workspace dependency `contextra-graph`
warning: unused workspace dependency `itoa`
  --> Cargo.toml:67:1
   |
67 | itoa = "1"
   | ^^^^
   |
help: consider removing the workspace dependency `itoa`
warning: unused workspace dependency `regex`
  --> Cargo.toml:72:1
   |
72 | regex = "1"
   | ^^^^^
   |
help: consider removing the workspace dependency `regex`
warning: workspace (manifest) generated 5 warnings
warning: use of deprecated method `std::sync::atomic::Atomic::<u64>::fetch_update`: renamed to `try_update` for consistency
   --> crates/contextra-crypto/src/aead.rs:131:14
    |
131 |             .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |v| {
    |              ^^^^^^^^^^^^
    |
    = note: `#[warn(deprecated)]` on by default
help: replace the use of the deprecated method
    |
131 -             .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |v| {
131 +             .try_update(Ordering::Relaxed, Ordering::Relaxed, |v| {
    |

warning: use of deprecated method `std::sync::atomic::Atomic::<u64>::fetch_update`: renamed to `try_update` for consistency
   --> crates/contextra-crypto/src/crypto.rs:338:14
    |
338 |             .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |val| {
    |              ^^^^^^^^^^^^
    |
help: replace the use of the deprecated method
    |
338 -             .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |val| {
338 +             .try_update(Ordering::Relaxed, Ordering::Relaxed, |val| {
    |

warning: `contextra-crypto` (lib) generated 2 warnings (run `cargo fix --lib -p contextra-crypto` to apply 2 suggestions)
    Finished `test` profile [unoptimized] target(s) in 0.26s
     Running unittests src/lib.rs (target/miri/miri/x86_64-unknown-linux-gnu/debug/build/contextra-store/ebbad206825bb995/out/contextra_store-ebbad206825bb995)
warning: use of deprecated method `std::sync::atomic::Atomic::<u64>::fetch_update`: renamed to `try_update` for consistency
   --> crates/contextra-store/src/budget.rs:145:21
    |
145 |     let _ = counter.fetch_update(Ordering::AcqRel, Ordering::Acquire, |cur| {
    |                     ^^^^^^^^^^^^
    |
    = note: `#[warn(deprecated)]` on by default
help: replace the use of the deprecated method
    |
145 -     let _ = counter.fetch_update(Ordering::AcqRel, Ordering::Acquire, |cur| {
145 +     let _ = counter.try_update(Ordering::AcqRel, Ordering::Acquire, |cur| {
    |

warning: use of deprecated method `std::sync::atomic::Atomic::<usize>::fetch_update`: renamed to `try_update` for consistency
   --> crates/contextra-store/src/memtable.rs:477:14
    |
477 |             .fetch_update(Ordering::AcqRel, Ordering::Acquire, |v| {
    |              ^^^^^^^^^^^^
    |
help: replace the use of the deprecated method
    |
477 -             .fetch_update(Ordering::AcqRel, Ordering::Acquire, |v| {
477 +             .try_update(Ordering::AcqRel, Ordering::Acquire, |v| {
    |

```

## `miri__store__tb` - PARTIAL

Zeitlimit 20 min, 5 Tests ok, 2 ausgelassen (Iterationen per cfg!(miri) kuerzen)

```
    |
338 -             .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |val| {
338 +             .try_update(Ordering::Relaxed, Ordering::Relaxed, |val| {
    |

warning: `contextra-crypto` (lib) generated 2 warnings (run `cargo fix --lib -p contextra-crypto` to apply 2 suggestions)
    Finished `test` profile [unoptimized] target(s) in 0.25s
     Running unittests src/lib.rs (target/miri/miri/x86_64-unknown-linux-gnu/debug/build/contextra-store/ebbad206825bb995/out/contextra_store-ebbad206825bb995)
warning: use of deprecated method `std::sync::atomic::Atomic::<u64>::fetch_update`: renamed to `try_update` for consistency
   --> crates/contextra-store/src/budget.rs:145:21
    |
145 |     let _ = counter.fetch_update(Ordering::AcqRel, Ordering::Acquire, |cur| {
    |                     ^^^^^^^^^^^^
    |
    = note: `#[warn(deprecated)]` on by default
help: replace the use of the deprecated method
    |
145 -     let _ = counter.fetch_update(Ordering::AcqRel, Ordering::Acquire, |cur| {
145 +     let _ = counter.try_update(Ordering::AcqRel, Ordering::Acquire, |cur| {
    |

warning: use of deprecated method `std::sync::atomic::Atomic::<usize>::fetch_update`: renamed to `try_update` for consistency
   --> crates/contextra-store/src/memtable.rs:477:14
    |
477 |             .fetch_update(Ordering::AcqRel, Ordering::Acquire, |v| {
    |              ^^^^^^^^^^^^
    |
help: replace the use of the deprecated method
    |
477 -             .fetch_update(Ordering::AcqRel, Ordering::Acquire, |v| {
477 +             .try_update(Ordering::AcqRel, Ordering::Acquire, |v| {
    |


running 295 tests
test budget::tests::budget_ledger_rejects_over_limit_and_refunds_on_drop ... ok
test compaction::retention::tests::test_retain_versions_unpinned_floor_max ... ok
test compaction::retention::tests::test_retain_versions_with_pinned_floor ... ok
test compaction::retention::tests::test_tombstone_bit_masking ... ok
test compaction::tests::advanced::test_chain_linkage_tier_grouping ... ignored, requires OS fsync (D-09)
test compaction::tests::advanced::test_compaction_cancellation ... ok
test compaction::tests::advanced::test_compaction_pressure_awareness ... error: unsupported operation: `fsync` is only supported on file-backed file descriptors
 --> crates/contextra-sys/src/durability.rs:89:20
  |
  = note: unsupported operation occurred here
  |
  = help: this is likely not a bug in the program; it indicates that the program performed an operation that Miri does not support
  = note: this is on thread `compaction::tes`
  = note: stack backtrace:
          0: contextra_sys::durability::raw_os_sync_file
              at crates/contextra-sys/src/durability.rs:89:21: 89:36
          1: contextra_sys::durable_flush_file
              at crates/contextra-sys/src/durability.rs:173:5: 173:45
          2: contextra_sys::dir::sync_dir_step
              at crates/contextra-sys/src/dir.rs:70:9: 70:39
          3: contextra_sys::sync_dir
              at crates/contextra-sys/src/dir.rs:62:5: 62:24
          4: <io_seam::real_fs::RealFs as contextra_ports::Vfs>::sync_dir
              at crates/contextra-store/src/io_seam/real_fs.rs:236:9: 236:38
          5: <std::sync::Arc<dyn contextra_ports::Vfs> as contextra_ports::Vfs>::sync_dir
              at crates/contextra-ports/src/vfs.rs:472:9: 472:32
          6: sstable::builder::SstableBuilder::finish::{closure#0}
              at crates/contextra-store/src/sstable/builder.rs:661:25: 661:50
          7: compaction::tests::create_test_sstable::{closure#0}
              at crates/contextra-store/src/compaction/tests.rs:26:22: 26:27
          8: compaction::tests::advanced::test_compaction_pressure_awareness::{closure#0}
              at crates/contextra-store/src/compaction/tests/advanced.rs:444:6: 444:11
          9: <std::pin::Pin<&mut dyn futures::Future<Output = ()>> as futures::Future>::poll
              at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/future/future.rs:133:9: 133:61
          10: tokio::runtime::park::CachedParkThread::block_on::<std::pin::Pin<&mut dyn futures::Future<Output = ()>>>::{closure#0}
              at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/runtime/park.rs:376:60: 376:84
          11: tokio::task::coop::with_budget::<std::task::Poll<()>, {closure@tokio::runtime::park::CachedParkThread::block_on<std::pin::Pin<&mut dyn futures::Future<Output = ()>>>::{closure#0}}>
              at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/task/coop/mod.rs:167:5: 167:8
          12: tokio::task::coop::budget::<std::task::Poll<()>, {closure@tokio::runtime::park::CachedParkThread::block_on<std::pin::Pin<&mut dyn futures::Future<Output = ()>>>::{closure#0}}>
              at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/task/coop/mod.rs:133:5: 133:38
          13: tokio::runtime::park::CachedParkThread::block_on::<std::pin::Pin<&mut dyn futures::Future<Output = ()>>>
              at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/runtime/park.rs:376:31: 376:85
          14: tokio::runtime::context::blocking::BlockingRegionGuard::block_on::<std::pin::Pin<&mut dyn futures::Future<Output = ()>>>
              at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/runtime/context/blocking.rs:66:9: 66:25
          15: tokio::runtime::scheduler::multi_thread::MultiThread::block_on::<std::pin::Pin<&mut dyn futures::Future<Output = ()>>>::{closure#0}
              at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/runtime/scheduler/multi_thread/mod.rs:90:13: 90:38
          16: tokio::runtime::scheduler::multi_thread::MultiThread::block_on::<std::pin::Pin<&mut dyn futures::Future<Output = ()>>>
              at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/runtime/scheduler/multi_thread/mod.rs:89:9: 91:11
          17: compaction::tests::advanced::test_compaction_pressure_awareness
              at crates/contextra-store/src/compaction/tests/advanced.rs:508:5: 512:7
          18: compaction::tests::advanced::test_compaction_pressure_awareness::{closure#0}
              at crates/contextra-store/src/compaction/tests/advanced.rs:385:46: 385:46

note: some details are omitted, run with `MIRIFLAGS=-Zmiri-backtrace=full` for a verbose backtrace

error: aborting due to 1 previous error; 2 warnings emitted

error: test failed, to rerun pass `-p contextra-store --lib`

Caused by:
  process didn't exit successfully: `<HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/bin/cargo-miri runner <REPO>/target/miri/miri/x86_64-unknown-linux-gnu/debug/build/contextra-store/ebbad206825bb995/out/contextra_store-ebbad206825bb995 --test-threads=1 --skip 'compaction::tests::advanced::test_compaction_concurrent_rollback_flush_no_panic'` (exit status: 1)
note: test exited abnormally; to see the full output pass --no-capture to the harness.
error: 1 target failed:
    `-p contextra-store --lib`

$ MIRIFLAGS='-Zmiri-strict-provenance -Zmiri-tree-borrows -Zmiri-disable-isolation' cargo +nightly miri test -p contextra-store --locked --no-fail-fast --features fault-injection,test-hooks --lib -- --test-threads=1 --skip compaction::tests::advanced::test_compaction_concurrent_rollback_flush_no_panic --skip compaction::tests::advanced::test_compaction_pressure_awareness
warning: unused workspace dependency `contextra-adapt`
   --> Cargo.toml:105:1
    |
105 | contextra-adapt = { path = "crates/contextra-adapt" }
    | ^^^^^^^^^^^^^^^
    |
    = note: `cargo::unused_workspace_dependencies` is set to `warn` by default
help: consider removing the workspace dependency `contextra-adapt`
warning: unused workspace dependency `contextra-checkpoint`
   --> Cargo.toml:104:1
    |
104 | contextra-checkpoint = { path = "crates/contextra-checkpoint" }
    | ^^^^^^^^^^^^^^^^^^^^
    |
help: consider removing the workspace dependency `contextra-checkpoint`
warning: unused workspace dependency `contextra-graph`
   --> Cargo.toml:107:1
    |
107 | contextra-graph = { path = "crates/contextra-graph" }
    | ^^^^^^^^^^^^^^^
    |
help: consider removing the workspace dependency `contextra-graph`
warning: unused workspace dependency `itoa`
  --> Cargo.toml:67:1
   |
67 | itoa = "1"
   | ^^^^
   |
help: consider removing the workspace dependency `itoa`
warning: unused workspace dependency `regex`
  --> Cargo.toml:72:1
   |
72 | regex = "1"
   | ^^^^^
   |
help: consider removing the workspace dependency `regex`
warning: workspace (manifest) generated 5 warnings
warning: use of deprecated method `std::sync::atomic::Atomic::<u64>::fetch_update`: renamed to `try_update` for consistency
   --> crates/contextra-crypto/src/aead.rs:131:14
    |
131 |             .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |v| {
    |              ^^^^^^^^^^^^
    |
    = note: `#[warn(deprecated)]` on by default
help: replace the use of the deprecated method
    |
131 -             .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |v| {
131 +             .try_update(Ordering::Relaxed, Ordering::Relaxed, |v| {
    |

warning: use of deprecated method `std::sync::atomic::Atomic::<u64>::fetch_update`: renamed to `try_update` for consistency
   --> crates/contextra-crypto/src/crypto.rs:338:14
    |
338 |             .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |val| {
    |              ^^^^^^^^^^^^
    |
help: replace the use of the deprecated method
    |
338 -             .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |val| {
338 +             .try_update(Ordering::Relaxed, Ordering::Relaxed, |val| {
    |

warning: `contextra-crypto` (lib) generated 2 warnings (run `cargo fix --lib -p contextra-crypto` to apply 2 suggestions)
    Finished `test` profile [unoptimized] target(s) in 0.24s
     Running unittests src/lib.rs (target/miri/miri/x86_64-unknown-linux-gnu/debug/build/contextra-store/ebbad206825bb995/out/contextra_store-ebbad206825bb995)
warning: use of deprecated method `std::sync::atomic::Atomic::<u64>::fetch_update`: renamed to `try_update` for consistency
   --> crates/contextra-store/src/budget.rs:145:21
    |
145 |     let _ = counter.fetch_update(Ordering::AcqRel, Ordering::Acquire, |cur| {
    |                     ^^^^^^^^^^^^
    |
    = note: `#[warn(deprecated)]` on by default
help: replace the use of the deprecated method
    |
145 -     let _ = counter.fetch_update(Ordering::AcqRel, Ordering::Acquire, |cur| {
145 +     let _ = counter.try_update(Ordering::AcqRel, Ordering::Acquire, |cur| {
    |

warning: use of deprecated method `std::sync::atomic::Atomic::<usize>::fetch_update`: renamed to `try_update` for consistency
   --> crates/contextra-store/src/memtable.rs:477:14
    |
477 |             .fetch_update(Ordering::AcqRel, Ordering::Acquire, |v| {
    |              ^^^^^^^^^^^^
    |
help: replace the use of the deprecated method
    |
477 -             .fetch_update(Ordering::AcqRel, Ordering::Acquire, |v| {
477 +             .try_update(Ordering::AcqRel, Ordering::Acquire, |v| {
    |


running 294 tests
test budget::tests::budget_ledger_rejects_over_limit_and_refunds_on_drop ... ok
test compaction::retention::tests::test_retain_versions_unpinned_floor_max ... ok
test compaction::retention::tests::test_retain_versions_with_pinned_floor ... ok
test compaction::retention::tests::test_tombstone_bit_masking ... ok
test compaction::tests::advanced::test_chain_linkage_tier_grouping ... ignored, requires OS fsync (D-09)
test compaction::tests::advanced::test_compaction_cancellation ... ok
test compaction::tests::advanced::test_compaction_single_lock_candidate_selection_concurrency ... 
```

