# Fehlerauszuege (letzte 200 Zeilen je nicht gruenem Schritt)

## `clippy` - FAIL

11/20 Crates gruen; rot: contextra(4), bench(22), db(6), engine(47), graph(121), mcp(23), mvcc(2), store(143), text(120)

```
    = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#indexing_slicing

error: indexing may panic
   --> crates/contextra-text/src/morphology/trie.rs:161:17
    |
161 |                 builder[curr].children.push((b, new_idx));
    |                 ^^^^^^^^^^^^^
    |
    = help: consider using `.get(n)` or `.get_mut(n)` instead
    = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#indexing_slicing

error: indexing may panic
   --> crates/contextra-text/src/morphology/trie.rs:165:9
    |
165 |         builder[curr].is_terminal = true;
    |         ^^^^^^^^^^^^^
    |
    = help: consider using `.get(n)` or `.get_mut(n)` instead
    = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#indexing_slicing

error: indexing may panic
   --> crates/contextra-text/src/morphology/trie.rs:179:25
    |
179 |             let b_idx = bfs_order[head];
    |                         ^^^^^^^^^^^^^^^
    |
    = help: consider using `.get(n)` or `.get_mut(n)` instead
    = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#indexing_slicing

error: casting `usize` to `u32` may truncate the value on targets with 64-bit wide pointers
   --> crates/contextra-text/src/morphology/trie.rs:180:28
    |
180 |             remap[b_idx] = head as u32;
    |                            ^^^^^^^^^^^
    |
    = help: if this is intentional allow the lint with `#[allow(clippy::cast_possible_truncation)]` ...
    = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#cast_possible_truncation
help: ... or use `try_from` and handle the error accordingly
    |
180 -             remap[b_idx] = head as u32;
180 +             remap[b_idx] = u32::try_from(head);
    |

error: indexing may panic
   --> crates/contextra-text/src/morphology/trie.rs:180:13
    |
180 |             remap[b_idx] = head as u32;
    |             ^^^^^^^^^^^^
    |
    = help: consider using `.get(n)` or `.get_mut(n)` instead
    = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#indexing_slicing

error: indexing may panic
   --> crates/contextra-text/src/morphology/trie.rs:182:39
    |
182 |             let mut sorted_children = builder[b_idx].children.clone();
    |                                       ^^^^^^^^^^^^^^
    |
    = help: consider using `.get(n)` or `.get_mut(n)` instead
    = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#indexing_slicing

error: indexing may panic
   --> crates/contextra-text/src/morphology/trie.rs:190:27
    |
190 |             let b_node = &builder[b_idx];
    |                           ^^^^^^^^^^^^^^
    |
    = help: consider using `.get(n)` or `.get_mut(n)` instead
    = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#indexing_slicing

error: casting `usize` to `u32` may truncate the value on targets with 64-bit wide pointers
   --> crates/contextra-text/src/morphology/trie.rs:191:31
    |
191 |             let edges_start = edges.len() as u32;
    |                               ^^^^^^^^^^^^^^^^^^
    |
    = help: if this is intentional allow the lint with `#[allow(clippy::cast_possible_truncation)]` ...
    = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#cast_possible_truncation
help: ... or use `try_from` and handle the error accordingly
    |
191 -             let edges_start = edges.len() as u32;
191 +             let edges_start = u32::try_from(edges.len());
    |

error: indexing may panic
   --> crates/contextra-text/src/morphology/trie.rs:195:35
    |
195 |                 edges.push((byte, remap[child_b_idx]));
    |                                   ^^^^^^^^^^^^^^^^^^
    |
    = help: consider using `.get(n)` or `.get_mut(n)` instead
    = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#indexing_slicing

error: casting `usize` to `u16` may truncate the value
   --> crates/contextra-text/src/morphology/trie.rs:199:28
    |
199 |                 edges_len: sorted_children.len() as u16,
    |                            ^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
    = help: if this is intentional allow the lint with `#[allow(clippy::cast_possible_truncation)]` ...
    = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#cast_possible_truncation
help: ... or use `try_from` and handle the error accordingly
    |
199 -                 edges_len: sorted_children.len() as u16,
199 +                 edges_len: u16::try_from(sorted_children.len()),
    |

error: slicing may panic
   --> crates/contextra-text/src/morphology/trie.rs:233:22
    |
233 |         let slice = &self.edges[start..start + len];
    |                      ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
    |
    = help: consider using `.get(n..m)` or `.get_mut(n..m)` instead
    = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#indexing_slicing

error: indexing may panic
   --> crates/contextra-text/src/morphology/trie.rs:248:28
    |
248 |                 .map(|idx| slice[idx].1)
    |                            ^^^^^^^^^^
    |
    = help: consider using `.get(n)` or `.get_mut(n)` instead
    = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#indexing_slicing

error: casting to the same type is unnecessary (`u64` -> `u64`)
   --> crates/contextra-text/src/posting_list.rs:219:29
    |
219 |             let p_doc_raw = p.doc_id as u64;
    |                             ^^^^^^^^^^^^^^^ help: try: `p.doc_id`
    |
    = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#unnecessary_cast
    = note: `-D clippy::unnecessary-cast` implied by `-D warnings`
    = help: to override `-D warnings` add `#[allow(clippy::unnecessary_cast)]`

error: use of a disallowed type `std::collections::HashSet`
  --> crates/contextra-text/src/tokenizer.rs:23:1
   |
23 | use std::collections::HashSet;
   | ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^
   |
   = note: P28: HashSet mit RandomState ist nicht-deterministisch in Kernlogik.
   = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#disallowed_types

error: use of a disallowed type `std::collections::HashSet`
  --> crates/contextra-text/src/tokenizer.rs:28:28
   |
28 | static STOPWORDS: OnceLock<HashSet<String>> = OnceLock::new();
   |                            ^^^^^^^^^^^^^^^
   |
   = note: P28: HashSet mit RandomState ist nicht-deterministisch in Kernlogik.
   = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#disallowed_types

error: use of a disallowed type `std::collections::HashSet`
   --> crates/contextra-text/src/tokenizer.rs:120:32
    |
120 | fn get_stopwords() -> &'static HashSet<String> {
    |                                ^^^^^^^^^^^^^^^
    |
    = note: P28: HashSet mit RandomState ist nicht-deterministisch in Kernlogik.
    = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#disallowed_types

error: use of a disallowed type `std::collections::HashSet`
   --> crates/contextra-text/src/tokenizer.rs:461:23
    |
461 |     stopwords: Option<HashSet<String>>,
    |                       ^^^^^^^^^^^^^^^
    |
    = note: P28: HashSet mit RandomState ist nicht-deterministisch in Kernlogik.
    = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#disallowed_types

error: use of a disallowed type `std::collections::HashSet`
   --> crates/contextra-text/src/tokenizer.rs:493:48
    |
493 |     pub fn with_stopwords(mut self, stopwords: HashSet<String>) -> Self {
    |                                                ^^^^^^^^^^^^^^^
    |
    = note: P28: HashSet mit RandomState ist nicht-deterministisch in Kernlogik.
    = help: for further information visit https://rust-lang.github.io/rust-clippy/master/index.html#disallowed_types

error: could not compile `contextra-text` (lib) due to 119 previous errors

$ cargo clippy -p contextra-types --no-deps --all-targets --locked -- -D warnings
    Checking criterion v0.5.1
    Checking contextra-types v0.1.0 (<REPO>/crates/contextra-types)
    Finished `dev` profile [unoptimized] target(s) in 9.41s

$ cargo clippy -p contextra-vector --no-deps --all-targets --locked -- -D warnings
    Checking ppv-lite86 v0.2.21
    Checking contextra-types v0.1.0 (<REPO>/crates/contextra-types)
    Checking rand_chacha v0.3.1
    Checking rand v0.8.8
    Checking contextra-ports v0.1.0 (<REPO>/crates/contextra-ports)
    Checking contextra-simd v0.1.0 (<REPO>/crates/contextra-simd)
    Checking rand_chacha v0.9.0
    Checking zeroize v1.9.0
    Checking criterion v0.5.1
    Checking proptest v1.11.0
    Checking contextra-vector v0.1.0 (<REPO>/crates/contextra-vector)
    Finished `dev` profile [unoptimized] target(s) in 17.87s
```

## `stress__store` - FAIL

0 Tests, 0 rot, 0 flaky, 1 Hang/Timeout/Crash, 2 Laeufe [nextest +fast-build], Features ['fault-injection', 'inspect', 'legacy-wal-key', 'test-hooks']

```
                233,
                168,
                127,
                84,
                117,
                64,
                178,
                125,
                145,
                179,
                137,
                163,
                213,
                74,
                212,
                72,
                184,
                107,
                50,
                13,
                116,
                173,
                117,
                236,
                180,
                132,
                198,
                7,
                17,
                226,
                121,
                48,
                41,
                26,
                71,
                164,
                207,
                102,
                217,
                100,
                189,
                71,
                138,
                119,
                150,
                90,
                41,
                201,
                0,
                98,
                144,
                28,
                85,
                104,
                247,
                208,
                75,
                14,
                123,
                41,
                111,
                39,
                100,
                20,
                46,
                83,
                56,
                134,
                56,
                136,
                8,
                46,
                26,
                92,
                170,
                65,
                47,
                94,
                158,
                81,
                146,
                138,
                214,
                62,
                96,
                165,
                98,
                14,
                31,
                247,
                193,
                194,
                39,
                57,
                84,
                22,
                108,
                199,
                253,
                63,
                17,
                41,
                35,
                160,
                143,
                227,
                36,
                55,
                243,
                120,
                132,
                142,
                42,
                219,
                92,
                247,
                149,
                114,
                197,
                57,
                88,
                99,
                223,
                131,
                227,
                149,
                116,
                48,
                94,
                169,
                1,
                255,
                253,
                190,
                108,
                192,
                165,
                185,
                153,
                160,
                91,
                202,
                205,
                65,
                218,
                110,
                155,
                32,
                162,
                61,
                15,
                124,
                186,
                247,
                181,
                138,
                250,
                43,
                242,
                127,
                194,
                114,
                135,
                184,
                114,
                25,
                169,
                226,
                129,
                31,
                36,
                79,
                6,
                122,
                96,
                196,
                82,
                44,
                173,
                48,
                209,
                214,
                127,
                170,
                114,
                89,
                93,
                179,
                231,
                101,
                237,
                52,
                109,
                84,
                62,
                67,
                94,
                206,
                10,
        
```

## `stress__vector` - FAIL

Build der Tests fehlgeschlagen: error: target `diskann_corruption_fallback_test` in package `contextra-vector` requires the features: `experimental-diskann` | FEATURE-DEFEKT: Ziel braucht Features `experimental-diskann`

```

$ cargo test --release -p contextra-vector --locked --no-fail-fast --features docid-128,experimental-diskann,inspect,ports-compat --no-run --lib --test diskann_corruption_fallback_test --test diskann_fault_injection_test --test diskann_recall_test --test docid_128_hnsw --test integration --test loom_quantizer_race_test --test loom_quantizer_test --test mmap_toctou_test --test quantize_persistence_audit --test recall_audit
   Compiling ppv-lite86 v0.2.21
   Compiling bytemuck v1.25.2
   Compiling futures-util v0.3.34
   Compiling rand_chacha v0.3.1
   Compiling byteorder v1.5.0
   Compiling roaring v0.10.12
   Compiling rand v0.8.8
   Compiling contextra-ports v0.1.0 (<REPO>/crates/contextra-ports)
   Compiling contextra-simd v0.1.0 (<REPO>/crates/contextra-simd)
   Compiling rand_chacha v0.9.0
   Compiling zeroize v1.9.0
   Compiling criterion v0.5.1
   Compiling proptest v1.11.0
   Compiling tokio v1.54.1
   Compiling contextra-vector v0.1.0 (<REPO>/crates/contextra-vector)
error[E0308]: mismatched types
   --> crates/contextra-vector/src/diskann/vector_index_impl.rs:184:58
    |
184 |         let deleted_count = crate::casting::u64_to_usize(self.inner.tombstones.read().len())?;
    |                             ---------------------------- ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `u64`, found `usize`
    |                             |
    |                             arguments to this function are incorrect
    |
note: function defined here
   --> crates/contextra-vector/src/casting.rs:23:8
    |
23  | pub fn u64_to_usize(val: u64) -> Result<usize> {
    |        ^^^^^^^^^^^^ --------
help: you can convert a `usize` to a `u64` and panic if the converted value doesn't fit
    |
184 |         let deleted_count = crate::casting::u64_to_usize(self.inner.tombstones.read().len().try_into().unwrap())?;
    |                                                                                            ++++++++++++++++++++

For more information about this error, try `rustc --explain E0308`.
error: could not compile `contextra-vector` (lib) due to 1 previous error

# FEATURE_BUILD_FAIL: Fallback auf Default-Features fuer Stresslauf

$ cargo test --release -p contextra-vector --locked --no-fail-fast --no-run --lib --test diskann_corruption_fallback_test --test diskann_fault_injection_test --test diskann_recall_test --test docid_128_hnsw --test integration --test loom_quantizer_race_test --test loom_quantizer_test --test mmap_toctou_test --test quantize_persistence_audit --test recall_audit
error: target `diskann_corruption_fallback_test` in package `contextra-vector` requires the features: `experimental-diskann`
Consider enabling them by passing, e.g., `--features="experimental-diskann"`
```

## `stress__graph` - FAIL

0 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 2 Laeufe [nextest +fast-build]

```
        PASS [   0.008s] (202/358) contextra-graph session_dag::tests::test_invalid_parent_branching_fails
        PASS [   0.010s] (203/358) contextra-graph session_dag::tests::test_linear_append
        PASS [   0.007s] (204/358) contextra-graph session_dag::tests::test_load_CASE_corrupt_data_returns_serialization_error
        PASS [   0.009s] (205/358) contextra-graph session_dag::tests::test_load_CASE_non_existent_namespace_returns_not_found
        PASS [   0.008s] (206/358) contextra-graph session_dag::tests::test_new_CASE_empty_and_unicode_strings
        PASS [   0.060s] (207/358) contextra-graph session_dag::tests::test_path_to_head_depth_limit
        PASS [   0.007s] (208/358) contextra-graph session_dag::tests::test_path_to_head_detects_cycle
        PASS [   0.010s] (209/358) contextra-graph session_dag::tests::test_serialization_roundtrip_CASE_agent_state_node_and_dag_edge
        PASS [   0.007s] (210/358) contextra-graph session_dag::tests::test_session_dag_branch_from_arbitrary_node
        PASS [   0.009s] (211/358) contextra-graph session_dag::tests::test_session_dag_survives_restart
        PASS [   0.007s] (212/358) contextra-graph session_dag::tests::test_set_active_head
        PASS [   0.007s] (213/358) contextra-graph session_dag::tests::test_set_active_head_invalid_node_returns_error
        PASS [   0.009s] (214/358) contextra-graph tl_hfd::lovasz::tests::test_lovasz_extension_basic
        PASS [   0.007s] (215/358) contextra-graph tl_hfd::lovasz::tests::test_lovasz_extension_equal_x
        PASS [   0.009s] (216/358) contextra-graph tl_hfd::lovasz::tests::test_lovasz_tie_breaker
        PASS [   0.007s] (217/358) contextra-graph tl_hfd::lovasz::tests::test_truncation
        PASS [   0.007s] (218/358) contextra-graph tl_hfd::params::tests::test_default_params_valid
        PASS [   0.007s] (219/358) contextra-graph tl_hfd::params::tests::test_invalid_params
        PASS [   0.008s] (220/358) contextra-graph tl_hfd::tests::test_thresholded_local_hfd_diagnostic_path
        PASS [   0.007s] (221/358) contextra-graph::integration algorithm_test_doubles::test_path_rag_engine_with_mock_double
        PASS [   0.010s] (222/358) contextra-graph::integration community_hyperedges_included_flag::test_community_hyperedges_included_flag_effect
        PASS [   0.477s] (223/358) contextra-graph::integration csr_benchmark::test_add_edge_median_latency_10k_nodes_100k_edges
        PASS [  15.714s] (224/358) contextra-graph::integration csr_benchmark::test_csr_delta_buffer_incremental_benchmark
        PASS [  57.913s] (225/358) contextra-graph::integration csr_complexity_bench::bench_amortized_1m_edge_inserts
        PASS [  45.543s] (226/358) contextra-graph::integration csr_complexity_bench::bench_single_compaction_scaling
        PASS [   0.008s] (227/358) contextra-graph::integration dangling_nodes_audit_test::test_ppr_graph_1_single_dangling_node
        PASS [   0.013s] (228/358) contextra-graph::integration dangling_nodes_audit_test::test_ppr_graph_2_extreme_90_percent_dangling_nodes
        PASS [   0.010s] (229/358) contextra-graph::integration dangling_nodes_audit_test::test_ppr_graph_3_group_of_dangling_nodes
        PASS [   0.008s] (230/358) contextra-graph::integration docid_128_path_rag::test_path_rag_to_rrf_signal_docid_conversion_and_sorting
        PASS [   0.008s] (231/358) contextra-graph::integration entity_extraction_benchmark::test_measure_entity_extraction_gold_standard
        PASS [   0.009s] (232/358) contextra-graph::integration entity_extraction_edge_cases::test_empty_and_whitespace_and_punctuation_only_input
        PASS [   0.010s] (233/358) contextra-graph::integration entity_extraction_edge_cases::test_extraction_determinism_repeated_runs
        PASS [   0.009s] (234/358) contextra-graph::integration entity_extraction_edge_cases::test_strict_confidence_boundary_precision
        PASS [   0.009s] (235/358) contextra-graph::integration entity_extraction_edge_cases::test_unicode_umlauts_accents_emojis_and_multilingual
        PASS [   0.011s] (236/358) contextra-graph::integration entity_extraction_edge_cases::test_very_long_input_stress_and_bounded_execution
        PASS [   0.009s] (237/358) contextra-graph::integration entity_extraction_tests::test_confidence_filtering
        PASS [   0.009s] (238/358) contextra-graph::integration entity_extraction_tests::test_ingest_extracted_relations_to_graph
        PASS [   0.009s] (239/358) contextra-graph::integration entity_extraction_tests::test_rule_based_entity_extractor_sample_cases
        PASS [   0.008s] (240/358) contextra-graph::integration golden_ports_type_compatibility::test_golden_hyperedge_id_serde_bincode_compatibility
        PASS [   0.008s] (241/358) contextra-graph::integration golden_ports_type_compatibility::test_golden_role_binding_serde_bincode_compatibility
        PASS [   0.007s] (242/358) contextra-graph::integration golden_ports_type_compatibility::test_golden_role_id_serde_bincode_compatibility
        PASS [   0.008s] (243/358) contextra-graph::integration graph_collection_mutation_trait_test::test_csr_graph_collection_mutation_via_dyn_trait
        PASS [   0.009s] (244/358) contextra-graph::integration graph_persist_robustness::test_bit_flip_fuzz_simulation_on_serialized_payloads
        PASS [   0.008s] (245/358) contextra-graph::integration graph_persist_robustness::test_load_from_storage_handles_corrupt_edge_key
        PASS [   0.009s] (246/358) contextra-graph::integration graph_persist_robustness::test_load_from_storage_handles_corrupt_entity_bincode
        PASS [   0.008s] (247/358) contextra-graph::integration graph_persist_robustness::test_load_from_storage_handles_truncated_and_legacy_edge_payloads
        SLOW [> 60.000s] (───────) contextra-graph::integration hub_node_benchmark::test_hub_node_bfs_scaling_benchmark
        SLOW [>120.000s] (───────) contextra-graph::integration hub_node_benchmark::test_hub_node_bfs_scaling_benchmark
 TERMINATING [>180.000s] (───────) contextra-graph::integration hub_node_benchmark::test_hub_node_bfs_scaling_benchmark
     TIMEOUT [ 180.017s] (248/358) contextra-graph::integration hub_node_benchmark::test_hub_node_bfs_scaling_benchmark
  stdout ───

    running 1 test

    === HUB-NODE BFS TRAVERSAL SCALING BENCHMARK ===
    Evaluating peak queue/visited size, memory overhead, and CPU latency across hub out-degrees

    --- HUB OUT-DEGREE: 1000 ---
    Graph Entities       : 1002
    Graph Edges          : 1001
    Final Results Count  : 1001
    Peak BFS Queue Items : 1000
    Peak Visited Entries : 1002
    Peak Queue Mem (est) : 23.44 KB
    Peak Visited Mem(est): 31.31 KB
    Total Peak Traversal : 54.75 KB (0.05 MB)
    Wall-Clock Latency   : 130.174µs

    --- HUB OUT-DEGREE: 10000 ---
    Graph Entities       : 10002
    Graph Edges          : 10001
    Final Results Count  : 9999
    Peak BFS Queue Items : 10000
    Peak Visited Entries : 10002
    Peak Queue Mem (est) : 234.38 KB
    Peak Visited Mem(est): 312.56 KB
    Total Peak Traversal : 546.94 KB (0.53 MB)
    Wall-Clock Latency   : 1.124227ms

    test hub_node_benchmark::test_hub_node_bfs_scaling_benchmark has been running for over 60 seconds

    (test timed out)

        PASS [   0.252s] (249/358) contextra-graph::integration hyperedge_cascade_crash_recovery::test_hyperedge_cascade_crash_recovery
        PASS [   0.427s] (250/358) contextra-graph::integration hyperedge_cascade_fanout::test_hyperedge_cascade_fanout_limit_and_termination
        PASS [   0.212s] (251/358) contextra-graph::integration hyperedge_cascade_queue_persistence::test_hyperedge_cascade_queue_persistence_and_drain
        PASS [   0.030s] (252/358) contextra-graph::integration hyperedge_compact_race::test_hyperedge_compact_race
        PASS [   0.010s] (253/358) contextra-graph::integration hyperedge_memory_budget::test_capacity_based_memory_budgeting
        PASS [   0.008s] (254/358) contextra-graph::integration hyperedge_memory_budget::test_hyperedge_role_bindings_payload_sharing
        PASS [   0.008s] (255/358) contextra-graph::integration hyperedge_payload_sharing::test_hyperedge_payload_sharing_arc_ptr_eq
        PASS [   0.010s] (256/358) contextra-graph::integration hyperedge_persistence_survives_restart::test_hyperedge_persistence_survives_restart
        PASS [   0.010s] (257/358) contextra-graph::integration hyperedge_suggest::test_co_occurrence_counting_is_deterministic_on_input_permutation
        PASS [   0.008s] (258/358) contextra-graph::integration hyperedge_suggest::test_combinations_below_min_co_occurrence_filtered_out
        PASS [   0.009s] (259/358) contextra-graph::integration hyperedge_suggest::test_combinations_exceeding_max_relate_participants_discarded_not_truncated
        PASS [   0.008s] (260/358) contextra-graph::integration hyperedge_suggest::test_mock_llm_rejection_results_in_accepted_false_without_error
        PASS [   0.009s] (261/358) contextra-graph::integration hyperedge_suggest::test_validate_candidates_exceeding_budget_returns_err
        PASS [   0.009s] (262/358) contextra-graph::integration hyperedge_suggest_llm_test::test_validate_candidates_llm_budget_guard
        PASS [   0.009s] (263/358) contextra-graph::integration hyperedge_suggest_llm_test::test_validate_candidates_llm_rejection
        PASS [   0.009s] (264/358) contextra-graph::integration hyperedge_suggest_llm_test::test_validate_candidates_llm_success
        PASS [   0.010s] (265/358) contextra-graph::integration hyperedge_suggest_tests::prop_candidates_participants_bounds
        PASS [   0.009s] (266/358) contextra-graph::integration hyperedge_suggest_tests::prop_idempotency_of_candidate_computation
        PASS [   0.008s] (267/358) contextra-graph::integration hyperedge_suggest_tests::prop_output_candidates_are_canonically_sorted
        PASS [   0.008s] (268/358) contextra-graph::integration hyperedge_suggest_tests::test_determinism_under_all_permutations
        PASS [   0.007s] (269/358) contextra-graph::integration hyperedge_suggest_tests::test_duplicate_entities_and_self_references_in_same_document
        PASS [   0.008s] (270/358) contextra-graph::integration hyperedge_suggest_tests::test_empty_input_returns_no_candidates
        PASS [   0.007s] (271/358) contextra-graph::integration hyperedge_suggest_tests::test_error_variants_and_conversions
        PASS [   0.008s] (272/358) contextra-graph::integration hyperedge_suggest_tests::test_exact_boundary_max_relate_participants_64_included
        PASS [   0.007s] (273/358) contextra-graph::integration hyperedge_suggest_tests::test_exact_boundary_max_relate_participants_plus_one_65_discarded
        PASS [   0.008s] (274/358) contextra-graph::integration hyperedge_suggest_tests::test_single_participant_is_discarded
        PASS [   0.008s] (275/358) contextra-graph::integration hyperedge_suggest_tests::test_unknown_or_sparse_node_ids
        PASS [   0.008s] (276/358) contextra-graph::integration hyperedge_suggest_tests::test_validate_candidates_llm_response_parsing_variants
        PASS [   0.008s] (277/358) contextra-graph::integration hyperedge_suggest_tests::test_validate_candidates_with_llm_budget_zero_and_exceeded
        PASS [   0.008s] (278/358) contextra-graph::integration integration_graph::test_bitemporal_graph_time_travel_integration
        PASS [   0.007s] (279/358) contextra-graph::integration integration_graph::test_graph_integration_pipeline
        PASS [   0.008s] (280/358) contextra-graph::integration integration_graph::test_temporal_graph_time_travel
        PASS [   0.008s] (281/358) contextra-graph::integration ip08_resource_tracker_test::test_compact_async_resource_tracker_budget_exhaustion
        PASS [   0.008s] (282/358) contextra-graph::integration leanrag_cascade_through_superedge::test_leanrag_cascade_conservative_multidoc_superedge
        PASS [   0.008s] (283/358) contextra-graph::integration leanrag_cascade_through_superedge::test_leanrag_cascade_cycle_termination
        PASS [   0.038s] (284/358) contextra-graph::integration leanrag_cascade_through_superedge::test_leanrag_cascade_fanout_limit_and_background_queue
        PASS [   0.008s] (285/358) contextra-graph::integration leanrag_cascade_through_superedge::test_leanrag_cascade_recursive_through_superedges
        PASS [   0.009s] (286/358) contextra-graph::integration leanrag_cascade_through_superedge::test_leanrag_cascade_topological_ancestor_before_child_order
        PASS [   0.008s] (287/358) contextra-graph::integration leanrag_cascade_through_superedge::test_leanrag_legacy_bincode_deserialization
        PASS [   0.009s] (288/358) contextra-graph::integration leanrag_graph_sink_batch_commit::test_batch_commit_single_rcu_publish_and_atomic_rollback
        PASS [   0.010s] (289/358) contextra-graph::integration leiden_reference_validation::leiden_is_deterministic_with_fixed_seed
        PASS [   0.011s] (290/358) contextra-graph::integration leiden_reference_validation::leiden_on_karate_club_matches_reference
        PASS [   0.009s] (291/358) contextra-graph::integration path_rag_at_snapshot::test_path_rag_at_concurrent_mutations_isolation
        PASS [   0.008s] (292/358) contextra-graph::integration path_rag_at_snapshot::test_path_rag_at_deleted_edge_visibility
        PASS [   0.009s] (293/358) contextra-graph::integration path_rag_at_snapshot::test_path_rag_at_deterministic_ordering
        PASS [   0.009s] (294/358) contextra-graph::integration path_rag_at_snapshot::test_path_rag_at_edge_visibility_by_seq
        PASS [   0.025s] (295/358) contextra-graph::integration path_rag_at_snapshot::test_path_rag_at_hub_entity_budget
        PASS [   0.009s] (296/358) contextra-graph::integration path_rag_at_snapshot::test_path_rag_at_latest_seq_matches_latest_state
        PASS [   0.009s] (297/358) contextra-graph::integration path_rag_at_snapshot::test_path_rag_at_unknown_anchor_returns_empty
        PASS [   0.008s] (298/358) contextra-graph::integration path_rag_at_snapshot::test_path_rag_at_via_graph_index_trait_snapshot_isolation
        PASS [   0.008s] (299/358) contextra-graph::integration persistence_test::edges_survive_restart
        PASS [   0.008s] (300/358) contextra-graph::integration persistence_test::test_graph_survives_reload
        PASS [   0.008s] (301/358) contextra-graph::integration persistence_test::test_graph_survives_restart
        PASS [   2.239s] (302/358) contextra-graph::integration ppr_alloc_test::test_ppr_alloc_reduction_100k_nodes
        PASS [   0.010s] (303/358) contextra-graph::integration ppr_candidate_stream::test_chain_graph_batches_and_ordering
        PASS [   0.008s] (304/358) contextra-graph::integration ppr_candidate_stream::test_determinism_across_multiple_streams
        PASS [   0.009s] (305/358) contextra-graph::integration ppr_candidate_stream::test_empty_seeds_exhausted_immediately
        PASS [   0.013s] (306/358) contextra-graph::integration ppr_candidate_stream::test_exclude_seeds_option
        PASS [   0.009s] (307/358) contextra-graph::integration ppr_candidate_stream::test_next_batch_docs_skips_unresolvable_entities
        PASS [   0.009s] (308/358) contextra-graph::integration ppr_candidate_stream::test_snapshot_behavior_isolated_from_subsequent_mutations
        PASS [   0.010s] (309/358) contextra-graph::integration ppr_candidate_stream::test_unsupported_ppr_capability_propagated
        PASS [   0.010s] (310/358) contextra-graph::integration ppr_cost_model_selection::test_ppr_cost_model_fallback_when_stats_missing
        PASS [   0.009s] (311/358) contextra-graph::integration ppr_cost_model_selection::test_ppr_cost_model_forward_push_cost_monotonicity
        PASS [   0.008s] (312/358) contextra-graph::integration ppr_cost_model_selection::test_ppr_cost_model_selection_sparse_vs_dense
        PASS [   0.007s] (313/358) contextra-graph::integration ppr_cost_model_selection::test_ppr_cost_model_tie_break
        PASS [   0.009s] (314/358) contextra-graph::integration ppr_reference_validation::test_ppr_differential_against_power_iteration_fixed_seeds
        PASS [   0.008s] (315/358) contextra-graph::integration ppr_reference_validation::test_ppr_hand_calculated_diamond_4_nodes
        PASS [   0.008s] (316/358) contextra-graph::integration ppr_snapshot_isolation::test_ppr_snapshot_isolation_algorithms_parity
        PASS [   0.010s] (317/358) contextra-graph::integration ppr_snapshot_isolation::test_ppr_snapshot_isolation_empty_seeds_and_determinism
        PASS [   0.008s] (318/358) contextra-graph::integration ppr_snapshot_isolation::test_ppr_snapshot_isolation_hyperedge_visibility
        PASS [   0.008s] (319/358) contextra-graph::integration ppr_snapshot_isolation::test_ppr_snapshot_isolation_matches_live_at_latest_seq
        PASS [   0.008s] (320/358) contextra-graph::integration ppr_snapshot_isolation::test_ppr_snapshot_isolation_temporal_visibility
        PASS [   0.009s] (321/358) contextra-graph::integration ppr_snapshot_isolation::test_ppr_snapshot_isolation_tombstone_and_validity_range
        PASS [   0.008s] (322/358) contextra-graph::integration ppr_strategy_equivalence::test_ppr_strategy_top_k_equivalence_and_tie_breaking
        PASS [   0.014s] (323/358) contextra-graph::integration proptest_csr_invariants::prop_1_adjacency_after_compact_has_no_tombstones
        PASS [   0.012s] (324/358) contextra-graph::integration proptest_csr_invariants::prop_2_edge_weights_non_negative
        PASS [   0.015s] (325/358) contextra-graph::integration proptest_csr_invariants::prop_3_source_doc_ids_not_none_after_compact
        PASS [   0.013s] (326/358) contextra-graph::integration proptest_csr_invariants::prop_4_compact_is_idempotent
        PASS [   0.012s] (327/358) contextra-graph::integration proptest_csr_invariants::prop_5_node_count_monotonically_non_decreasing
        PASS [   0.013s] (328/358) contextra-graph::integration proptest_tl_hfd_diffusion::prop_tl_hfd_diffusion_matches_bruteforce_reference_small_graph
        PASS [   0.035s] (329/358) contextra-graph::integration proptest_tl_hfd_diffusion::prop_tl_hfd_diffusion_objective_is_monotonically_non_increasing
        PASS [   0.010s] (330/358) contextra-graph::integration proptest_tl_hfd_diffusion::test_regression_max_hyperedge_sort_size_cutoff_in_full_diffusion
        PASS [   0.009s] (331/358) contextra-graph::integration proptest_tl_hfd_lovasz::prop_lovasz_extension_is_nonnegative
        PASS [   0.008s] (332/358) contextra-graph::integration proptest_tl_hfd_lovasz::prop_lovasz_extension_matches_bruteforce_reference
        PASS [   0.008s] (333/358) contextra-graph::integration proptest_tl_hfd_lovasz::prop_lovasz_extension_max_min_are_distinct_or_none
        PASS [   0.008s] (334/358) contextra-graph::integration proptest_tl_hfd_lovasz::prop_truncate_participants_preserves_min_and_top_k
        PASS [   0.008s] (335/358) contextra-graph::integration proptest_tl_hfd_lovasz::prop_truncate_participants_result_length_bounded
        PASS [   0.008s] (336/358) contextra-graph::integration proptest_tl_hfd_lovasz::test_audit_f3_regression_15_node_hypergraph_truncation_cutoff
        PASS [   0.008s] (337/358) contextra-graph::integration provider_tests::test_in_memory_graph_provider_community_detection
        PASS [   0.009s] (338/358) contextra-graph::integration provider_tests::test_in_memory_graph_provider_hyperedges
        PASS [   0.008s] (339/358) contextra-graph::integration provider_tests::test_in_memory_graph_provider_pagerank
        PASS [   0.007s] (340/358) contextra-graph::integration provider_tests::test_in_memory_graph_provider_path_rag
        PASS [   0.010s] (341/358) contextra-graph::integration source_doc_ids_populated::proof_source_doc_ids_consistent_after_multiple_compacts
        PASS [   0.008s] (342/358) contextra-graph::integration source_doc_ids_populated::proof_source_doc_ids_empty_before_first_compact
        PASS [   0.008s] (343/358) contextra-graph::integration source_doc_ids_populated::proof_source_doc_ids_set_after_compact
        PASS [   0.008s] (344/358) contextra-graph::integration star_expansion_equals_clique::test_star_expansion_equals_clique_schur_complement
        PASS [   0.028s] (345/358) contextra-graph::integration stress_dag::stress_session_dag_deadlock_freedom
        PASS [   0.010s] (346/358) contextra-graph::integration stress_dag::test_nodes_guard_compile_time_guarantee_documented
        PASS [   0.010s] (347/358) contextra-graph::integration supersession_characterization_tests::test_characterize_document_supersession_edge_cascade
        PASS [   0.009s] (348/358) contextra-graph::integration supersession_characterization_tests::test_characterize_hyperedge_supersession_cascade
        PASS [   0.009s] (349/358) contextra-graph::integration tl_hfd_default_flip_gate::test_custom_gate_trait_implementation
        PASS [   0.007s] (350/358) contextra-graph::integration tl_hfd_default_flip_gate::test_default_flip_gate_threshold_constants
        PASS [   0.007s] (351/358) contextra-graph::integration tl_hfd_default_flip_gate::test_tl_hfd_default_flip_gate_table
        PASS [   0.011s] (352/358) contextra-graph::integration tlhfd_shadow_mode_parity::test_determinism_20_runs_and_seed_permutations
        PASS [   0.014s] (353/358) contextra-graph::integration tlhfd_shadow_mode_parity::test_locality_bounded_visited_set
        PASS [   0.013s] (354/358) contextra-graph::integration tlhfd_shadow_mode_parity::test_p24_boundary_large_hyperedge
        PASS [   0.007s] (355/358) contextra-graph::integration tlhfd_shadow_mode_parity::test_parameter_validation_and_no_panic
        PASS [   0.010s] (356/358) contextra-graph::integration tlhfd_shadow_mode_parity::test_shadow_mode_discrepancy_reported
        PASS [   0.008s] (357/358) contextra-graph::integration tlhfd_shadow_mode_parity::test_shadow_mode_parity_2_cluster_graph
        PASS [   0.008s] (358/358) contextra-graph::integration tlhfd_shadow_mode_parity::test_symmetric_graph_tie_breaker_order
────────────
     Summary [ 316.047s] 358 tests run: 354 passed, 3 failed, 1 timed out, 0 skipped
        FAIL [   0.009s] ( 63/358) contextra-graph csr::tests::basic_tests::test_sentinel_txid_zero_debug_assert_panics
        FAIL [   0.008s] ( 65/358) contextra-graph csr::tests::basic_tests::test_wallclock_txid_debug_assert_panics
        FAIL [   2.069s] (177/358) contextra-graph ppr::tests::context_tests::test_forward_push_performance_benchmark_vs_dense
     TIMEOUT [ 180.017s] (248/358) contextra-graph::integration hub_node_benchmark::test_hub_node_bfs_scaling_benchmark
error: test run failed
```

## `stress__db` - FAIL

0 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 2 Laeufe [nextest +fast-build], nicht kompilierbare Ziele: ['diskann_collection_fallback'], Features ['experimental-diskann']

```

    thread 'sprint2_acid_tests::test_drop_collection_frees_storage' panicked at crates/contextra-db/tests/sprint2_acid_tests.rs:61:5:
    assertion `left == right` failed: Re-opened collection must be empty after drop
      left: 2
     right: 0
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        FAIL [   0.122s] (134/156) contextra-db::integration sprint2_acid_tests::test_drop_collection_removes_all_data
  stdout ───

    running 1 test
    test sprint2_acid_tests::test_drop_collection_removes_all_data ... FAILED

    failures:

    failures:
        sprint2_acid_tests::test_drop_collection_removes_all_data

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 130 filtered out; finished in 0.11s

  stderr ───

    thread 'sprint2_acid_tests::test_drop_collection_removes_all_data' panicked at crates/contextra-db/tests/sprint2_acid_tests.rs:126:5:
    storage.scan_prefix for collection prefix must be empty after drop
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.067s] (135/156) contextra-db::integration sprint2_acid_tests::test_drop_default_collection_is_rejected
        PASS [   0.422s] (136/156) contextra-db::integration sprint2_acid_tests::test_partial_compaction_preserves_tombstones
        PASS [   0.091s] (137/156) contextra-db::integration sprint2_acid_tests::test_repair_idempotent
        PASS [   0.071s] (138/156) contextra-db::integration stabilization_sprint_tests::test_allocate_tx_concurrent_monotonicity
        PASS [   0.097s] (139/156) contextra-db::integration stabilization_sprint_tests::test_concurrent_inserts_toctou_safety
        PASS [   0.173s] (140/156) contextra-db::integration stabilization_sprint_tests::test_hybrid_search_uses_all_signals_and_weights
        PASS [   2.915s] (141/156) contextra-db::integration stress::test_orchestrator_stress_concurrency
        FAIL [   0.216s] (142/156) contextra-db::integration supersedes_cascading_tombstone_test::test_pathrag_ignores_superseded_edges
  stdout ───

    running 1 test
    test supersedes_cascading_tombstone_test::test_pathrag_ignores_superseded_edges ... FAILED

    failures:

    failures:
        supersedes_cascading_tombstone_test::test_pathrag_ignores_superseded_edges

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 130 filtered out; finished in 0.21s

  stderr ───

    thread 'supersedes_cascading_tombstone_test::test_pathrag_ignores_superseded_edges' panicked at crates/contextra-db/tests/supersedes_cascading_tombstone_test.rs:137:5:
    PathRAG must ignore edge whose source document was superseded
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        FAIL [   0.155s] (143/156) contextra-db::integration supersedes_cascading_tombstone_test::test_supersedes_tombstone_retained_after_db_reopen
  stdout ───

    running 1 test
    test supersedes_cascading_tombstone_test::test_supersedes_tombstone_retained_after_db_reopen ... FAILED

    failures:

    failures:
        supersedes_cascading_tombstone_test::test_supersedes_tombstone_retained_after_db_reopen

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 130 filtered out; finished in 0.15s

  stderr ───

    thread 'supersedes_cascading_tombstone_test::test_supersedes_tombstone_retained_after_db_reopen' panicked at crates/contextra-db/tests/supersedes_cascading_tombstone_test.rs:185:9:
    Path must be invalidated before closing database
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        FAIL [   0.146s] (144/156) contextra-db::integration supersedes_cascading_tombstone_test::test_supersedes_triggers_edge_tombstone
  stdout ───

    running 1 test
    test supersedes_cascading_tombstone_test::test_supersedes_triggers_edge_tombstone ... FAILED

    failures:

    failures:
        supersedes_cascading_tombstone_test::test_supersedes_triggers_edge_tombstone

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 130 filtered out; finished in 0.14s

  stderr ───

    thread 'supersedes_cascading_tombstone_test::test_supersedes_triggers_edge_tombstone' panicked at crates/contextra-db/tests/supersedes_cascading_tombstone_test.rs:49:5:
    Automatic edge registration in doc_edge_index failed
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.139s] (145/156) contextra-db::integration text_integration::test_inverted_index_persistence
        PASS [   1.251s] (146/156) contextra-db::integration transaction_isolation::test_transaction_atomicity_under_load
        FAIL [   1.019s] (147/156) contextra-db::integration truncation_filter_recall_test::test_hybrid_search_with_query_recall_10k_selective
  stdout ───

    running 1 test
    test truncation_filter_recall_test::test_hybrid_search_with_query_recall_10k_selective ... FAILED

    failures:

    failures:
        truncation_filter_recall_test::test_hybrid_search_with_query_recall_10k_selective

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 130 filtered out; finished in 1.01s

  stderr ───

    thread 'truncation_filter_recall_test::test_hybrid_search_with_query_recall_10k_selective' panicked at crates/contextra-db/tests/truncation_filter_recall_test.rs:87:14:
    insert_many chunk failed: Transaction("Text index commit failed: Transaction error: Transaction TxId(1) exceeded max staging capacity (10000 ops)")
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.175s] (148/156) contextra-db::integration truncation_filter_recall_test::test_memory_type_filter_recall
        FAIL [   3.720s] (149/156) contextra-db::integration truncation_filter_recall_test::test_search_with_filter_expr_recall_10k_selective
  stdout ───

    running 1 test
    test truncation_filter_recall_test::test_search_with_filter_expr_recall_10k_selective ... FAILED

    failures:

    failures:
        truncation_filter_recall_test::test_search_with_filter_expr_recall_10k_selective

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 130 filtered out; finished in 3.71s

  stderr ───

    thread 'truncation_filter_recall_test::test_search_with_filter_expr_recall_10k_selective' panicked at crates/contextra-db/tests/truncation_filter_recall_test.rs:87:14:
    insert_many chunk failed: Transaction("Text index commit failed: Transaction error: Transaction TxId(1) exceeded max staging capacity (10000 ops)")
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        FAIL [   1.040s] (150/156) contextra-db::integration truncation_filter_recall_test::test_unselective_filter_performance_regression
  stdout ───

    running 1 test
    test truncation_filter_recall_test::test_unselective_filter_performance_regression ... FAILED

    failures:

    failures:
        truncation_filter_recall_test::test_unselective_filter_performance_regression

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 130 filtered out; finished in 1.03s

  stderr ───

    thread 'truncation_filter_recall_test::test_unselective_filter_performance_regression' panicked at crates/contextra-db/tests/truncation_filter_recall_test.rs:87:14:
    insert_many chunk failed: Transaction("Text index commit failed: Transaction error: Transaction TxId(1) exceeded max staging capacity (10000 ops)")
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.139s] (151/156) contextra-db::integration zettelkasten_links_test::test_relation_cycle_does_not_hang
        PASS [   0.112s] (152/156) contextra-db::integration zettelkasten_links_test::test_supersedes_cycle_prevention
        PASS [   0.106s] (153/156) contextra-db::integration zettelkasten_links_test::test_supersedes_displacement_logic
        FAIL [   0.057s] (154/156) contextra-db::integration zettelkasten_links_test::test_txid_boundary_hardening
  stdout ───

    running 1 test
    test zettelkasten_links_test::test_txid_boundary_hardening ... FAILED

    failures:

    failures:
        zettelkasten_links_test::test_txid_boundary_hardening

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 130 filtered out; finished in 0.05s

  stderr ───

    thread 'zettelkasten_links_test::test_txid_boundary_hardening' panicked at crates/contextra-db/tests/zettelkasten_links_test.rs:174:59:
    called `Result::unwrap()` on an `Err` value: Storage("Datenverzeichnis bereits in Benutzung")
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.144s] (155/156) contextra-db::integration zettelkasten_links_test::test_zettelkasten_memory_links_and_traversal
        PASS [   0.169s] (156/156) contextra-db::loom_relate_n_ary test_concurrent_relate_n_ary_deadlock_free_overlapping_participants
────────────
     Summary [ 299.397s] 156 tests run: 142 passed, 13 failed, 1 timed out, 2 skipped
        FAIL [   0.100s] (  9/156) contextra-db tests::test_drop_removes_all_data
        FAIL [   0.057s] ( 47/156) contextra-db::integration dimension_validation::test_open_dimension_mismatch_fails
        FAIL [   0.191s] ( 79/156) contextra-db::integration graph_hybrid_search::test_hybrid_search_with_pathrag_strategy
     TIMEOUT [ 180.027s] (107/156) contextra-db::integration proptest_search_invariants::prop_e2e_search_bounded_by_k
        FAIL [   0.323s] (130/156) contextra-db::integration split_brain_vector_orphan_test::test_vector_deleted_process_killed_before_document_tombstone
        FAIL [   0.128s] (133/156) contextra-db::integration sprint2_acid_tests::test_drop_collection_frees_storage
        FAIL [   0.122s] (134/156) contextra-db::integration sprint2_acid_tests::test_drop_collection_removes_all_data
        FAIL [   0.216s] (142/156) contextra-db::integration supersedes_cascading_tombstone_test::test_pathrag_ignores_superseded_edges
        FAIL [   0.155s] (143/156) contextra-db::integration supersedes_cascading_tombstone_test::test_supersedes_tombstone_retained_after_db_reopen
        FAIL [   0.146s] (144/156) contextra-db::integration supersedes_cascading_tombstone_test::test_supersedes_triggers_edge_tombstone
        FAIL [   1.019s] (147/156) contextra-db::integration truncation_filter_recall_test::test_hybrid_search_with_query_recall_10k_selective
        FAIL [   3.720s] (149/156) contextra-db::integration truncation_filter_recall_test::test_search_with_filter_expr_recall_10k_selective
        FAIL [   1.040s] (150/156) contextra-db::integration truncation_filter_recall_test::test_unselective_filter_performance_regression
        FAIL [   0.057s] (154/156) contextra-db::integration zettelkasten_links_test::test_txid_boundary_hardening
error: test run failed
```

## `stress__engine` - FAIL

0 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 2 Laeufe [nextest +fast-build]

```
        PASS [   0.151s] ( 65/245) contextra-engine collection::relate::tests::test_relate_n_ary_basic
        PASS [   0.081s] ( 66/245) contextra-engine collection::relate::tests::test_relate_n_ary_insufficient_participants
        PASS [   0.080s] ( 67/245) contextra-engine collection::tests::concurrency_tests::test_apm3_lock_contention_fallback
        PASS [   0.112s] ( 68/245) contextra-engine collection::tests::concurrency_tests::test_batch_insert_deterministic_lock_order_no_deadlock
        PASS [   0.053s] ( 69/245) contextra-engine collection::tests::concurrency_tests::test_begin_transaction_returns_active_db_transaction
        PASS [   0.055s] ( 70/245) contextra-engine collection::tests::concurrency_tests::test_collection_allocate_tx_sequence
        PASS [   0.055s] ( 71/245) contextra-engine collection::tests::concurrency_tests::test_collection_next_tx_sequence
        PASS [   0.418s] ( 72/245) contextra-engine collection::tests::concurrency_tests::test_concurrent_insert_and_write_ops_lock_safety
        PASS [   0.443s] ( 73/245) contextra-engine collection::tests::concurrency_tests::test_concurrent_insert_many_collision_safety
        PASS [   0.082s] ( 74/245) contextra-engine collection::tests::concurrency_tests::test_graph_mapping_invariant_missing_entity_graceful_degradation
        PASS [   0.083s] ( 75/245) contextra-engine collection::tests::concurrency_tests::test_insert_does_not_block_on_collection_wide_lock
        PASS [   0.009s] ( 76/245) contextra-engine collection::tests::concurrency_tests::test_kv_locks_guard_release_on_panic_unwind
        PASS [   0.009s] ( 77/245) contextra-engine collection::tests::concurrency_tests::test_kv_locks_try_lock_blocking
        PASS [   0.059s] ( 78/245) contextra-engine collection::tests::hybrid_search_tests::test_hybrid_search_caps_k_at_max_search_k
        PASS [   0.138s] ( 79/245) contextra-engine collection::tests::hybrid_search_tests::test_hybrid_search_community_boost_consistency_across_fusion_strategies
        PASS [   0.115s] ( 80/245) contextra-engine collection::tests::hybrid_search_tests::test_hybrid_search_fusion_capping_and_resilient_anchors
        PASS [   0.106s] ( 81/245) contextra-engine collection::tests::hybrid_search_tests::test_hybrid_search_fusion_strategy_rrf_golden_parity
        PASS [   0.055s] ( 82/245) contextra-engine collection::tests::hybrid_search_tests::test_hybrid_search_k_clamping_boundaries
        PASS [   0.099s] ( 83/245) contextra-engine collection::tests::hybrid_search_tests::test_hybrid_search_mixed_signal_fusion_strategies
        PASS [   0.100s] ( 84/245) contextra-engine collection::tests::hybrid_search_tests::test_hybrid_search_score_normalized_constant_scores_fallback_to_rrf
        PASS [   0.131s] ( 85/245) contextra-engine collection::tests::hybrid_search_tests::test_hybrid_search_score_normalized_determinism_100_runs
        PASS [   0.125s] ( 86/245) contextra-engine collection::tests::hybrid_search_tests::test_hybrid_search_score_normalized_reorders_results
        PASS [   0.099s] ( 87/245) contextra-engine collection::tests::hybrid_search_tests::test_hybrid_search_single_fusion_strategy_regression_parity
        PASS [   0.079s] ( 88/245) contextra-engine collection::tests::hybrid_search_tests::test_hybrid_search_snapshot_unsupported_strategies
        PASS [   0.150s] ( 89/245) contextra-engine collection::tests::hybrid_search_tests::test_hybrid_search_with_query_memory_type_filter
        PASS [   0.104s] ( 90/245) contextra-engine collection::tests::hybrid_search_tests::test_hybrid_search_with_strategy_score_normalized_ranking
        PASS [   0.080s] ( 91/245) contextra-engine collection::tests::insert_tests::test_insert_backward_compatible_has_semantic_default
        PASS [   0.084s] ( 92/245) contextra-engine collection::tests::insert_tests::test_insert_typed_episodic_has_decay_metadata
        PASS [   0.078s] ( 93/245) contextra-engine collection::tests::insert_tests::test_insert_typed_working_has_ttl_metadata
        PASS [   0.207s] ( 94/245) contextra-engine collection::tests::insert_tests::test_insert_with_ttl_and_reap_expired_documents
        PASS [   0.009s] ( 95/245) contextra-engine collection::tests::insert_tests::test_put_kv_if_absent_rollback_failure_returns_conflict_error
        PASS [   0.133s] ( 96/245) contextra-engine collection::tests::link_tests::test_link_memories_cycle_prevention_for_all_relations
        PASS [   0.073s] ( 97/245) contextra-engine collection::tests::link_tests::test_relate_rollback_semantics_on_graph_commit_failure
        PASS [   0.010s] ( 98/245) contextra-engine collection::tests::link_tests::test_relate_rollback_semantics_on_storage_commit_failure
        PASS [   0.078s] ( 99/245) contextra-engine collection::tests::link_tests::test_relate_success_visible_in_storage_and_graph
        PASS [   0.074s] (100/245) contextra-engine collection::tests::misc_tests::test_apm7_utf8_multibyte_boundary_handling
        PASS [   0.009s] (101/245) contextra-engine collection::tests::misc_tests::test_collection_embedder_async_embed
        PASS [   0.054s] (102/245) contextra-engine collection::tests::misc_tests::test_collection_mandatory_matrix_empty_inputs
        PASS [   0.048s] (103/245) contextra-engine collection::tests::misc_tests::test_collection_mandatory_matrix_error_paths
        PASS [   0.075s] (104/245) contextra-engine collection::tests::misc_tests::test_collection_mandatory_matrix_happy_path_hand_calculated
        PASS [   0.008s] (105/245) contextra-engine collection::tests::misc_tests::test_compute_default_importance_entropy_and_clamping
        PASS [   0.079s] (106/245) contextra-engine collection::tests::misc_tests::test_doc_id_collision_rejected
        PASS [   0.009s] (107/245) contextra-engine collection::tests::misc_tests::test_extract_effective_importance_defaults
        PASS [   0.009s] (108/245) contextra-engine collection::tests::misc_tests::test_extract_text_with_contextual_prefix
        PASS [   0.008s] (109/245) contextra-engine collection::tests::misc_tests::test_importance_metadata_integration_and_filtering
        PASS [   0.008s] (110/245) contextra-engine collection::tests::misc_tests::test_importance_score_parser_robust
        PASS [   0.056s] (111/245) contextra-engine collection::tests::misc_tests::test_input_guards_boundary_validation
        PASS [   0.052s] (112/245) contextra-engine collection::tests::misc_tests::test_invalid_doc_ids_rejected
        PASS [   0.014s] (113/245) contextra-engine collection::tests::misc_tests::test_prop_markdown_chunker_never_panics_on_arbitrary_utf8
        PASS [   0.017s] (114/245) contextra-engine collection::tests::read_tests::test_collection_scan_prefix_batches_via_mock_storage
        PASS [  59.657s] (115/245) contextra-engine collection::tests::read_tests::test_maintenance_pagination_over_10k_documents
        PASS [   0.070s] (116/245) contextra-engine collection::tests::read_tests::test_migrate_doc_keys_v1
        PASS [   0.009s] (117/245) contextra-engine collection::tests::search_tests::test_checkpoint_unpin_on_search_error_path
        PASS [   0.135s] (118/245) contextra-engine collection::tests::search_tests::test_community_boost_post_rrf_preserves_non_community_and_reranks
        PASS [   0.163s] (119/245) contextra-engine collection::tests::search_tests::test_post_rrf_supersedes_displacement_truncation_preserves_k
        PASS [   0.111s] (120/245) contextra-engine collection::tests::search_tests::test_query_builder_query_config_include_superseded_displacement
        PASS [   0.057s] (121/245) contextra-engine collection::tests::search_tests::test_search_dimension_mismatch_rejected
        PASS [   0.055s] (122/245) contextra-engine collection::tests::search_tests::test_search_k_zero_returns_canonical_error_message
        PASS [   0.104s] (123/245) contextra-engine collection::tests::update_delete_tests::test_expiry_cleanup_deletes_decayed_working_memory
        PASS [   0.084s] (124/245) contextra-engine collection::tests::update_delete_tests::test_expiry_cleanup_never_deletes_semantic_no_decay
        PASS [   0.086s] (125/245) contextra-engine collection::tests::update_delete_tests::test_ttl_missing_created_at_does_not_expire
        PASS [   0.075s] (126/245) contextra-engine collection::tests::update_delete_tests::test_ttl_overflow_does_not_expire
        PASS [   0.086s] (127/245) contextra-engine collection::tests::update_delete_tests::test_ttl_zero_does_not_expire
        PASS [   0.089s] (128/245) contextra-engine collection::tests::update_delete_tests::test_update_document_importance_persists_model_id_provenance
        PASS [   0.106s] (129/245) contextra-engine contextra_impl::lifecycle::consolidation_launcher_tests::test_custom_lsm_configuration_passthrough
        PASS [   0.204s] (130/245) contextra-engine contextra_impl::lifecycle::consolidation_launcher_tests::test_instance_bound_consolidation_launchers_isolation
        PASS [   0.108s] (131/245) contextra-engine contextra_impl::lifecycle::consolidation_launcher_tests::test_without_consolidation_launcher_initializes_cleanly
        PASS [   0.167s] (132/245) contextra-engine erasure::api::tests::await_purged_starts_purge_without_coalescing_delay
        PASS [   0.433s] (133/245) contextra-engine export::tests::test_export_import_roundtrip
        PASS [   0.061s] (134/245) contextra-engine export::tests::test_import_schema_version_mismatch_fails
        PASS [   0.012s] (135/245) contextra-engine filter::tests::test_extract_memory_type_missing_key_returns_semantic
        PASS [   0.012s] (136/245) contextra-engine filter::tests::test_filter_in_nin_exists_operators
        PASS [   0.010s] (137/245) contextra-engine filter::tests::test_filter_type_mismatch_safety
        PASS [   0.008s] (138/245) contextra-engine filter::tests::test_try_from_all_filter_ops
        PASS [   0.011s] (139/245) contextra-engine filter::tests::test_try_from_empty_and_or_returns_invalid_input_error
        PASS [   0.011s] (140/245) contextra-engine orchestration::tests::test_engine_service_container_wiring
        PASS [   0.009s] (141/245) contextra-engine orchestration::tests::test_typestate_workflow_failure
        PASS [   0.009s] (142/245) contextra-engine orchestration::tests::test_typestate_workflow_success
        PASS [   0.010s] (143/245) contextra-engine temporal_filter::tests::test_apply_temporal_validity_filter_at_historical_superseded_chunk
        PASS [   0.009s] (144/245) contextra-engine temporal_filter::tests::test_bitemporal_and_logic_business_valid_tx_invalid
        PASS [   0.011s] (145/245) contextra-engine temporal_filter::tests::test_temporal_filter_fail_open_without_metadata
        PASS [   0.011s] (146/245) contextra-engine temporal_filter::tests::test_temporal_filter_valid_until_in_past_filtered_out
        PASS [   0.011s] (147/245) contextra-engine temporal_filter::tests::test_validity_window_exact_boundary_semantics
        PASS [   0.009s] (148/245) contextra-engine transaction::compensating_actions::tests::test_docid_u64_overflow_handling
        PASS [   0.009s] (149/245) contextra-engine transaction::db_transaction_rollback::tests::test_rollback_docid_overflow_handling
        PASS [   0.009s] (150/245) contextra-engine transaction::tests::test_commit_intent_arc_serde_kompatibel_mit_vec
        PASS [   0.110s] (151/245) contextra-engine transaction::tests::test_db_transaction_drop_triggers_cleanup
        PASS [   0.078s] (152/245) contextra-engine transaction::tests::test_db_transaction_staging_and_commit
        PASS [   0.053s] (153/245) contextra-engine transaction::tests::test_db_transaction_staging_and_rollback
        PASS [   0.011s] (154/245) contextra-engine::integration auto_extraction_default_enabled::test_auto_extraction_config_default_value
        PASS [   0.086s] (155/245) contextra-engine::integration auto_extraction_runtime_mode::test_auto_extraction_disabled_mode_creates_no_triples_and_provenance_empty
        PASS [   0.086s] (156/245) contextra-engine::integration auto_extraction_runtime_mode::test_auto_extraction_enabled_mode_creates_triples
        PASS [   0.109s] (157/245) contextra-engine::integration auto_extraction_runtime_mode::test_auto_extraction_profile_switch_affects_only_new_inserts
        PASS [   0.086s] (158/245) contextra-engine::integration auto_extraction_wiring::test_auto_extraction_default_config_creates_edges_in_graph_index
        PASS [   0.088s] (159/245) contextra-engine::integration auto_extraction_wiring::test_auto_extraction_disabled_no_llm_calls
        PASS [   0.088s] (160/245) contextra-engine::integration auto_extraction_wiring::test_auto_extraction_enabled_creates_edges
        PASS [   0.088s] (161/245) contextra-engine::integration auto_extraction_wiring::test_auto_extraction_llm_error_best_effort
        PASS [   0.087s] (162/245) contextra-engine::integration auto_extraction_wiring::test_auto_extraction_low_confidence_ignored
        PASS [   0.167s] (163/245) contextra-engine::integration auto_triple_extraction::test_auto_triple_extraction_default_config_creates_graph_edges
        PASS [   0.009s] (164/245) contextra-engine::integration chunker_golden_tests::test_golden_cases_01_to_27
        PASS [   0.010s] (165/245) contextra-engine::integration chunker_hardening_tests::prop_source_span_matches_unsynthesized_content
        PASS [   0.010s] (166/245) contextra-engine::integration chunker_hardening_tests::test_crlf_document_span_accuracy
        PASS [   0.008s] (167/245) contextra-engine::integration chunker_hardening_tests::test_extreme_configs_max_tokens_zero_and_usize_max
        PASS [   0.009s] (168/245) contextra-engine::integration chunker_hardening_tests::test_fence_length_4_nested_backticks
        PASS [   0.009s] (169/245) contextra-engine::integration chunker_hardening_tests::test_setext_headings_h1_and_h2
        PASS [   0.009s] (170/245) contextra-engine::integration chunker_hardening_tests::test_tilde_fence_with_ignored_heading
        PASS [   0.008s] (171/245) contextra-engine::integration chunker_robustness::test_chunker_markdown_utf8_and_boundary_safety
        PASS [   0.008s] (172/245) contextra-engine::integration collection_differential_oracle::test_collection_search_differential_against_oracle
        PASS [   0.010s] (173/245) contextra-engine::integration collection_differential_oracle::test_tie_breaking_total_order_oracle
        PASS [   0.007s] (174/245) contextra-engine::integration collection_tenant_isolation_veto_f10::test_veto_f10_doc_id_namespace_isolation
        PASS [   0.009s] (175/245) contextra-engine::integration collection_tenant_isolation_veto_f10::test_veto_f10_namespace_never_from_search_params
        PASS [   0.239s] (176/245) contextra-engine::integration commit_crash_consistency::test_crash_after_storage_commit_recovers_indices_from_storage
        PASS [   0.054s] (177/245) contextra-engine::integration commit_crash_consistency::test_storage_commit_failure_leaves_no_orphaned_index_entries
        PASS [   0.119s] (178/245) contextra-engine::integration crud_error_robustness::test_crud_error_path_robustness_returns_typed_errors
        PASS [   0.008s] (179/245) contextra-engine::integration decay_and_expiry::test_adaptive_decay_controller_temperature_and_eviction
        PASS [   0.258s] (180/245) contextra-engine::integration decay_and_expiry::test_expiry_reaper_cleans_expired_working_memory
        PASS [   0.170s] (181/245) contextra-engine::integration decay_and_expiry::test_trigger_expiry_cleanup_with_custom_clock
        PASS [   0.058s] (182/245) contextra-engine::integration engine_commit_crash_points::test_f19_intent_put_failure_triggers_rollback
        PASS [   0.075s] (183/245) contextra-engine::integration engine_commit_crash_points::test_f20_pending_intent_written_first
        PASS [   0.226s] (184/245) contextra-engine::integration engine_commit_crash_points::test_t06_committed_marker_write_failure_retries
        PASS [   0.077s] (185/245) contextra-engine::integration engine_recovery_crash_windows::test_crash_after_graph_staging_before_storage_commit
        PASS [   1.038s] (186/245) contextra-engine::integration engine_recovery_crash_windows::test_crash_after_text_staging_before_intent_write
        PASS [   0.076s] (187/245) contextra-engine::integration engine_recovery_crash_windows::test_pending_intent_without_storage_commit_cleans_indices
        PASS [   0.244s] (188/245) contextra-engine::integration engine_recovery_crash_windows::test_storage_commit_success_committed_marker_failure_recovery
        PASS [   0.396s] (189/245) contextra-engine::integration export_import_roundtrip::test_export_import_collection_roundtrip_and_schema_validation
        PASS [   0.194s] (190/245) contextra-engine::integration filter_metadata_eval::test_filter_metadata_expression_evaluation_and_error_paths
        PASS [   9.703s] (191/245) contextra-engine::integration hybrid_adaptive_overfetch::test_adaptive_overfetch_1_percent_selectivity
        PASS [   2.805s] (192/245) contextra-engine::integration hybrid_adaptive_overfetch::test_adaptive_overfetch_stage_progression_reporting
        PASS [   0.200s] (193/245) contextra-engine::integration hybrid_pathrag_snapshot::test_pathrag_snapshot_isolation
        PASS [   0.188s] (194/245) contextra-engine::integration hybrid_query_fusion::test_hybrid_query_fusion_signals_ranking_and_k_zero_boundary
        PASS [   0.082s] (195/245) contextra-engine::integration hybrid_signal_failure_semantics::test_signal_failure_degrade_policy_delivers_partial_results_with_report
        PASS [   0.086s] (196/245) contextra-engine::integration hybrid_signal_failure_semantics::test_signal_failure_fail_policy_returns_error
        PASS [   0.441s] (197/245) contextra-engine::integration invariant_determinism::test_determinism_p28_identical_sequence_produces_bit_identical_output
        PASS [   0.223s] (198/245) contextra-engine::integration invariant_durability::test_durability_after_wal_commit_and_simulated_crash
        PASS [   0.162s] (199/245) contextra-engine::integration invariant_isolation::test_mvcc_isolation_uncommitted_writes_invisible
        PASS [   0.213s] (200/245) contextra-engine::integration invariant_tenant_isolation::test_tenant_isolation_cross_tenant_document_and_collection_operations
        PASS [   0.207s] (201/245) contextra-engine::integration invariant_tenant_isolation::test_tenant_isolation_via_collection_for_tenant
        PASS [   0.063s] (202/245) contextra-engine::integration kv_lock_send_and_ordering::test_collection_futures_are_send
        PASS [   0.203s] (203/245) contextra-engine::integration kv_lock_send_and_ordering::test_concurrent_lock_acquisition_deadlock_free
        PASS [   0.146s] (204/245) contextra-engine::integration metrics_instrumentation::test_default_noop_metrics_sink_runs_without_errors
        PASS [   1.283s] (205/245) contextra-engine::integration metrics_instrumentation::test_insert_emits_commit_latency_metric
        PASS [   0.155s] (206/245) contextra-engine::integration metrics_instrumentation::test_panicking_metrics_sink_does_not_fail_commit
        PASS [   0.130s] (207/245) contextra-engine::integration metrics_instrumentation::test_repair_emits_rebuild_duration_metric
        PASS [   0.140s] (208/245) contextra-engine::integration metrics_instrumentation::test_search_emits_signal_latency_metrics_without_pii
        PASS [   0.142s] (209/245) contextra-engine::integration multi_index_transaction::test_db_transaction_multi_index_staging_commit_and_rollback
        PASS [   0.091s] (210/245) contextra-engine::integration openie_determinism_and_provenance::test_openie_deletion_orphan_simulation
        PASS [   0.095s] (211/245) contextra-engine::integration openie_determinism_and_provenance::test_openie_edge_provenance_source_doc_id
        PASS [   0.009s] (212/245) contextra-engine::integration openie_determinism_and_provenance::test_openie_extraction_determinism
        PASS [   0.138s] (213/245) contextra-engine::integration query_builder_scope_acorn::test_acorn_hard_boundary_scoping_returns_only_allowed_doc_ids
        PASS [   0.111s] (214/245) contextra-engine::integration query_builder_scope_acorn::test_query_builder_without_scope_preserves_standard_execution
        PASS [   0.091s] (215/245) contextra-engine::integration query_builder_scope_acorn::test_scope_with_unsupported_index_returns_capability_error
        PASS [   0.174s] (216/245) contextra-engine::integration query_builder_time_travel::test_query_builder_as_of_historical_time_travel_filtering
        PASS [   0.009s] (217/245) contextra-engine::integration rule_based_extraction_determinism::test_rule_based_extraction_100_runs_determinism
        PASS [   0.010s] (218/245) contextra-engine::integration rule_based_extraction_determinism::test_rule_based_extraction_edge_cases
        PASS [   0.096s] (219/245) contextra-engine::integration rule_based_extraction_determinism::test_rule_based_extraction_provenance_100_percent
        PASS [   0.009s] (220/245) contextra-engine::integration ssi_read_path_coverage::test_non_ssi_storage_engine_startup_behavior
        PASS [   0.159s] (221/245) contextra-engine::integration ssi_read_path_coverage::test_ssi_coverage_get_tracked
        PASS [   0.137s] (222/245) contextra-engine::integration ssi_read_path_coverage::test_ssi_coverage_link_memories
        PASS [   0.183s] (223/245) contextra-engine::integration ssi_read_path_coverage::test_ssi_coverage_update_importance
        PASS [   0.159s] (224/245) contextra-engine::integration tenant_collection_handle_sharing::test_tenant_handles_are_isolated_for_different_tenants
        PASS [   0.186s] (225/245) contextra-engine::integration tenant_collection_handle_sharing::test_tenant_handles_are_shared_for_same_tenant_and_collection
        FAIL [   0.099s] (226/245) contextra-engine::integration tenant_index_persistence_reload::test_tenant_drop_collection_invalidates_cache_and_clears_data
  stdout ───

    running 1 test
    test tenant_index_persistence_reload::test_tenant_drop_collection_invalidates_cache_and_clears_data ... FAILED

    failures:

    failures:
        tenant_index_persistence_reload::test_tenant_drop_collection_invalidates_cache_and_clears_data

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 91 filtered out; finished in 0.09s

  stderr ───
    Error: Erased

        PASS [   0.237s] (227/245) contextra-engine::integration tenant_index_persistence_reload::test_tenant_index_persistence_and_vector_search_reload
        PASS [   0.114s] (228/245) contextra-engine::integration tenant_policy_required::test_tenant_policy_optional_allows_non_tenant_collections
        PASS [   0.122s] (229/245) contextra-engine::integration tenant_policy_required::test_tenant_policy_required_denies_non_tenant_collections
        PASS [   0.316s] (230/245) contextra-engine::integration tenant_wrapper_coverage::test_tenant_scoped_storage_full_coverage
        PASS [   0.122s] (231/245) contextra-engine::integration tx_fault_injection::test_tx_fault_after_hnsw_insert
        PASS [   0.119s] (232/245) contextra-engine::integration tx_fault_injection::test_tx_fault_after_lsm_write
        PASS [   0.117s] (233/245) contextra-engine::integration tx_fault_injection::test_tx_fault_after_text_index_update
        PASS [   0.193s] (234/245) contextra-engine::integration tx_fault_injection::test_tx_fault_crash_between_intent_log_and_execution
        PASS [   0.119s] (235/245) contextra-engine::integration tx_fault_injection::test_tx_fault_double_failure_in_compensation
        PASS [   0.127s] (236/245) contextra-engine::integration tx_fault_injection::test_tx_ghost_hit_prevention_after_rollback
        PASS [   0.173s] (237/245) contextra-engine::integration tx_recovery_and_erasure::test_tx_erasure_across_all_indices
        PASS [   0.187s] (238/245) contextra-engine::integration tx_recovery_and_erasure::test_tx_erasure_tombstone_consistency
        PASS [   0.123s] (239/245) contextra-engine::integration tx_recovery_and_erasure::test_tx_idempotency_of_compensation_and_recovery
        PASS [   0.117s] (240/245) contextra-engine::integration tx_recovery_and_erasure::test_tx_multi_document_rollback
        PASS [   0.142s] (241/245) contextra-engine::integration tx_recovery_and_erasure::test_tx_no_orphaned_intents_after_commit_and_rollback
        PASS [   0.150s] (242/245) contextra-engine::integration tx_recovery_and_erasure::test_tx_tenant_isolation_during_rollback
        PASS [   2.994s] (243/245) contextra-engine::integration write_skew_via_engine_api::prop_concurrent_engine_transactions_serializable
        PASS [   0.061s] (244/245) contextra-engine::integration write_skew_via_engine_api::test_engine_storage_supports_ssi_tracking
        PASS [   0.133s] (245/245) contextra-engine::integration write_skew_via_engine_api::test_write_skew_prevention_via_engine_api
────────────
     Summary [ 180.949s] 245 tests run: 244 passed, 1 failed, 0 skipped
        FAIL [   0.099s] (226/245) contextra-engine::integration tenant_index_persistence_reload::test_tenant_drop_collection_invalidates_cache_and_clears_data
error: test run failed
```

## `stress__contextra` - FAIL

0 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 2 Laeufe [nextest +fast-build]

```
12 |     LayerScanner, LayerWitness, ScanTarget, ScanTechnique, WitnessLayer,
   |                                 ^^^^^^^^^^
   |
   = note: `#[warn(deprecated)]` on by default

warning: use of deprecated method `collection::search::filtered::<impl collection::Collection<S, V>>::search_filtered_at`: use Collection::query() instead
   --> crates/contextra-engine/src/collection/search/hybrid/query.rs:228:30
    |
228 | ...                   .search_filtered_at(vector, oversample, Some(&filter_fn), seq)
    |                        ^^^^^^^^^^^^^^^^^^

warning: use of deprecated method `collection::search::filtered::<impl collection::Collection<S, V>>::search_filtered_at`: use Collection::query() instead
   --> crates/contextra-engine/src/collection/search/hybrid/query.rs:256:26
    |
256 |                         .search_filtered_at(vector, oversample, None, seq)
    |                          ^^^^^^^^^^^^^^^^^^

warning: use of deprecated method `collection::search::filtered::<impl collection::Collection<S, V>>::search_filtered_at`: use Collection::query() instead
   --> crates/contextra-engine/src/collection/search/hybrid/query.rs:278:18
    |
278 |             self.search_filtered_at(vector, candidate_k, None, seq)
    |                  ^^^^^^^^^^^^^^^^^^

warning: `contextra-engine` (lib) generated 4 warnings
    Finished `release` profile [optimized] target(s) in 0.13s
────────────
 Nextest run ID 8f3656d8-f3ba-4242-a6b0-41c23a5933b9 with nextest profile: default
    Starting 41 tests across 2 binaries
        PASS [   0.012s] ( 1/41) contextra agent_memory::tests::test_fallback_id_reproducibility_from_initial_state
        PASS [   0.012s] ( 2/41) contextra builder::tests::test_builder_custom_configuration
        PASS [   0.012s] ( 3/41) contextra builder::tests::test_builder_defaults
        PASS [   0.012s] ( 4/41) contextra builder::tests::test_empty_passphrase_rejected
        PASS [   0.012s] ( 5/41) contextra agent_memory::tests::test_fallback_id_prefix_and_monotonicity
        PASS [   0.012s] ( 6/41) contextra builder::tests::test_encryption_passphrase_redaction
        PASS [   0.130s] ( 7/41) contextra builder::tests::test_builder_build_roundtrip
        PASS [   0.135s] ( 8/41) contextra builder::tests::test_explicit_unencrypted_mode
        PASS [   0.157s] ( 9/41) contextra::integration agent_memory_hyperedges::test_relate_n_ary_insufficient_participants
        PASS [   0.204s] (10/41) contextra::integration agent_memory_hyperedges::test_relate_n_ary_empty_predicate_or_role
        PASS [   0.208s] (11/41) contextra::integration agent_memory_hyperedges::test_relate_n_ary_nonexistent_memory_id
        PASS [   0.302s] (12/41) contextra::integration agent_memory_facade::test_agent_memory_facade_lifecycle
        PASS [   0.302s] (13/41) contextra::integration agent_memory_hyperedges::test_relate_n_ary_forget_participant_does_not_panic
        PASS [   0.009s] (14/41) contextra::integration encryption_builder_test::test_empty_passphrase_rejection
        PASS [   0.380s] (15/41) contextra tests::test_facade_open_and_builder_entrypoints
        PASS [   0.009s] (16/41) contextra::integration encryption_builder_test::test_encryption_mode_redaction_and_facade
        PASS [   0.245s] (17/41) contextra::integration agent_memory_idgen_test::test_agent_memory_fallback_id_generation
        PASS [   0.149s] (18/41) contextra::integration encryption_builder_test::test_encrypted_storage_roundtrip
        PASS [   0.009s] (19/41) contextra::integration llm_query_rewriter::test_a_plain_line_list_parsing
        PASS [   0.009s] (20/41) contextra::integration llm_query_rewriter::test_b_json_list_in_code_fence
        PASS [   0.010s] (21/41) contextra::integration llm_query_rewriter::test_c_more_lines_than_max_subqueries
        PASS [   0.382s] (22/41) contextra::integration agent_memory_hyperedges::test_relate_n_ary_success_and_unique_ids
        PASS [   0.011s] (23/41) contextra::integration llm_query_rewriter::test_d_duplicates_and_original_query_removed
        PASS [   0.009s] (24/41) contextra::integration llm_query_rewriter::test_e_garbage_and_empty_response_yields_ok_empty_vec
        PASS [   0.009s] (25/41) contextra::integration llm_query_rewriter::test_f_generator_error_propagates_as_err
        PASS [   0.011s] (26/41) contextra::integration llm_query_rewriter::test_g_unicode_multi_byte_snippet_not_split_mid_char
        PASS [   0.010s] (27/41) contextra::integration llm_query_rewriter::test_h_snippet_with_embedded_instruction_isolated_in_untrusted_context
        PASS [   0.144s] (28/41) contextra::integration encryption_builder_test::test_explicit_unencrypted_mode_building
        PASS [   0.132s] (29/41) contextra::integration encryption_builder_test::test_implicit_unencrypted_mode_warning
        PASS [   0.009s] (30/41) contextra::integration type_identity_test::test_facade_type_identities
        PASS [   0.269s] (31/41) contextra::integration deletion_e2e::test_tdel_3_proof_verification_fails_with_invalid_key
        PASS [   0.463s] (32/41) contextra::integration deletion_e2e::test_delete_is_retire_not_purge
        PASS [   0.127s] (33/41) contextra::integration wiring_matrix::config_durability_reaches_lsm_config
        PASS [   0.570s] (34/41) contextra::integration agent_memory_idgen_test::test_agent_memory_deterministic_id_generation
        PASS [   0.228s] (35/41) contextra::integration tenant_isolation_facade::startup_ssi_tracking_check
        PASS [   0.148s] (36/41) contextra::integration wiring_matrix::second_open_same_directory_rejected
        PASS [   0.327s] (37/41) contextra::integration wiring_matrix::confirmed_commit_survives_drop_reopen
        PASS [   0.392s] (38/41) contextra::integration tenant_isolation_facade::tenant_a_cannot_read_tenant_b
        PASS [   0.255s] (39/41) contextra::integration wiring_matrix::flush_preserves_pinned_snapshot
        PASS [   4.058s] (40/41) contextra::integration vertical_path_ssi_under_write_load::vertical_path_test_3_ssi_under_write_load_b16
        SLOW [> 60.000s] (─────) contextra::integration deletion_e2e::test_tdel_1_canary_bytes_erased_after_erase_purged
        FAIL [  60.378s] (41/41) contextra::integration deletion_e2e::test_tdel_1_canary_bytes_erased_after_erase_purged
  stdout ───

    running 1 test
    test deletion_e2e::test_tdel_1_canary_bytes_erased_after_erase_purged has been running for over 60 seconds
    test deletion_e2e::test_tdel_1_canary_bytes_erased_after_erase_purged ... FAILED

    failures:

    failures:
        deletion_e2e::test_tdel_1_canary_bytes_erased_after_erase_purged

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 31 filtered out; finished in 60.37s

  stderr ───
    Error: Elapsed(())

────────────
     Summary [  60.607s] 41 tests run: 40 passed, 1 failed, 0 skipped
        FAIL [  60.378s] (41/41) contextra::integration deletion_e2e::test_tdel_1_canary_bytes_erased_after_erase_purged
error: test run failed

##### t1#2: cargo nextest run --release -p contextra --locked --no-fail-fast --lib --test integration --test-threads 1
warning: use of deprecated struct `contextra_ports::ScanTarget`: Ersetzt durch ResolvedScope (WP-02); nach WP-6..8 entfernen
  --> crates/contextra-store/src/scanner/mod.rs:84:39
   |
84 |             contextra_ports::scanner::ScanTarget::new("default", *blake3::hash(key).as_bytes());
   |                                       ^^^^^^^^^^
   |
   = note: `#[warn(deprecated)]` on by default

warning: use of deprecated associated function `contextra_ports::TenantId::new`: Nutze TenantId::try_new() oder TenantId::SYSTEM — new() umgeht INV-TENANT-1 und wird in einer künftigen Version entfernt.
  --> crates/contextra-store/src/scanner/mod.rs:86:40
   |
86 |             contextra_types::TenantId::new(0),
   |                                        ^^^

warning: `contextra-store` (lib) generated 2 warnings
warning: use of deprecated struct `contextra_ports::ScanTarget`: Ersetzt durch ResolvedScope (WP-02); nach WP-6..8 entfernen
  --> crates/contextra-engine/src/erasure/driver.rs:12:33
   |
12 |     LayerScanner, LayerWitness, ScanTarget, ScanTechnique, WitnessLayer,
   |                                 ^^^^^^^^^^
   |
   = note: `#[warn(deprecated)]` on by default

warning: use of deprecated method `collection::search::filtered::<impl collection::Collection<S, V>>::search_filtered_at`: use Collection::query() instead
   --> crates/contextra-engine/src/collection/search/hybrid/query.rs:228:30
    |
228 | ...                   .search_filtered_at(vector, oversample, Some(&filter_fn), seq)
    |                        ^^^^^^^^^^^^^^^^^^

warning: use of deprecated method `collection::search::filtered::<impl collection::Collection<S, V>>::search_filtered_at`: use Collection::query() instead
   --> crates/contextra-engine/src/collection/search/hybrid/query.rs:256:26
    |
256 |                         .search_filtered_at(vector, oversample, None, seq)
    |                          ^^^^^^^^^^^^^^^^^^

warning: use of deprecated method `collection::search::filtered::<impl collection::Collection<S, V>>::search_filtered_at`: use Collection::query() instead
   --> crates/contextra-engine/src/collection/search/hybrid/query.rs:278:18
    |
278 |             self.search_filtered_at(vector, candidate_k, None, seq)
    |                  ^^^^^^^^^^^^^^^^^^

warning: `contextra-engine` (lib) generated 4 warnings
    Finished `release` profile [optimized] target(s) in 0.12s
────────────
 Nextest run ID 362c10bb-7db7-4397-8d7f-01f2e329a303 with nextest profile: default
    Starting 41 tests across 2 binaries
        PASS [   0.008s] ( 1/41) contextra agent_memory::tests::test_fallback_id_prefix_and_monotonicity
        PASS [   0.010s] ( 2/41) contextra agent_memory::tests::test_fallback_id_reproducibility_from_initial_state
        PASS [   0.065s] ( 3/41) contextra builder::tests::test_builder_build_roundtrip
        PASS [   0.008s] ( 4/41) contextra builder::tests::test_builder_custom_configuration
        PASS [   0.008s] ( 5/41) contextra builder::tests::test_builder_defaults
        PASS [   0.008s] ( 6/41) contextra builder::tests::test_empty_passphrase_rejected
        PASS [   0.007s] ( 7/41) contextra builder::tests::test_encryption_passphrase_redaction
        PASS [   0.055s] ( 8/41) contextra builder::tests::test_explicit_unencrypted_mode
        PASS [   0.151s] ( 9/41) contextra tests::test_facade_open_and_builder_entrypoints
        PASS [   0.152s] (10/41) contextra::integration agent_memory_facade::test_agent_memory_facade_lifecycle
        PASS [   0.161s] (11/41) contextra::integration agent_memory_hyperedges::test_relate_n_ary_empty_predicate_or_role
        PASS [   0.244s] (12/41) contextra::integration agent_memory_hyperedges::test_relate_n_ary_forget_participant_does_not_panic
        PASS [   0.094s] (13/41) contextra::integration agent_memory_hyperedges::test_relate_n_ary_insufficient_participants
        PASS [   0.106s] (14/41) contextra::integration agent_memory_hyperedges::test_relate_n_ary_nonexistent_memory_id
        PASS [   0.191s] (15/41) contextra::integration agent_memory_hyperedges::test_relate_n_ary_success_and_unique_ids
        PASS [   0.292s] (16/41) contextra::integration agent_memory_idgen_test::test_agent_memory_deterministic_id_generation
        PASS [   0.109s] (17/41) contextra::integration agent_memory_idgen_test::test_agent_memory_fallback_id_generation
        PASS [   0.230s] (18/41) contextra::integration deletion_e2e::test_delete_is_retire_not_purge
        SLOW [> 60.000s] (─────) contextra::integration deletion_e2e::test_tdel_1_canary_bytes_erased_after_erase_purged
        FAIL [  60.196s] (19/41) contextra::integration deletion_e2e::test_tdel_1_canary_bytes_erased_after_erase_purged
  stdout ───

    running 1 test
    test deletion_e2e::test_tdel_1_canary_bytes_erased_after_erase_purged has been running for over 60 seconds
    test deletion_e2e::test_tdel_1_canary_bytes_erased_after_erase_purged ... FAILED

    failures:

    failures:
        deletion_e2e::test_tdel_1_canary_bytes_erased_after_erase_purged

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 31 filtered out; finished in 60.19s

  stderr ───
    Error: Elapsed(())

        PASS [   0.120s] (20/41) contextra::integration deletion_e2e::test_tdel_3_proof_verification_fails_with_invalid_key
        PASS [   0.009s] (21/41) contextra::integration encryption_builder_test::test_empty_passphrase_rejection
        PASS [   0.057s] (22/41) contextra::integration encryption_builder_test::test_encrypted_storage_roundtrip
        PASS [   0.008s] (23/41) contextra::integration encryption_builder_test::test_encryption_mode_redaction_and_facade
        PASS [   0.055s] (24/41) contextra::integration encryption_builder_test::test_explicit_unencrypted_mode_building
        PASS [   0.056s] (25/41) contextra::integration encryption_builder_test::test_implicit_unencrypted_mode_warning
        PASS [   0.009s] (26/41) contextra::integration llm_query_rewriter::test_a_plain_line_list_parsing
        PASS [   0.009s] (27/41) contextra::integration llm_query_rewriter::test_b_json_list_in_code_fence
        PASS [   0.008s] (28/41) contextra::integration llm_query_rewriter::test_c_more_lines_than_max_subqueries
        PASS [   0.009s] (29/41) contextra::integration llm_query_rewriter::test_d_duplicates_and_original_query_removed
        PASS [   0.009s] (30/41) contextra::integration llm_query_rewriter::test_e_garbage_and_empty_response_yields_ok_empty_vec
        PASS [   0.008s] (31/41) contextra::integration llm_query_rewriter::test_f_generator_error_propagates_as_err
        PASS [   0.009s] (32/41) contextra::integration llm_query_rewriter::test_g_unicode_multi_byte_snippet_not_split_mid_char
        PASS [   0.008s] (33/41) contextra::integration llm_query_rewriter::test_h_snippet_with_embedded_instruction_isolated_in_untrusted_context
        PASS [   0.106s] (34/41) contextra::integration tenant_isolation_facade::startup_ssi_tracking_check
        PASS [   0.186s] (35/41) contextra::integration tenant_isolation_facade::tenant_a_cannot_read_tenant_b
        PASS [   0.008s] (36/41) contextra::integration type_identity_test::test_facade_type_identities
        PASS [   3.706s] (37/41) contextra::integration vertical_path_ssi_under_write_load::vertical_path_test_3_ssi_under_write_load_b16
        PASS [   0.051s] (38/41) contextra::integration wiring_matrix::config_durability_reaches_lsm_config
        PASS [   0.160s] (39/41) contextra::integration wiring_matrix::confirmed_commit_survives_drop_reopen
        PASS [   0.125s] (40/41) contextra::integration wiring_matrix::flush_preserves_pinned_snapshot
        PASS [   0.054s] (41/41) contextra::integration wiring_matrix::second_open_same_directory_rejected
────────────
     Summary [  66.871s] 41 tests run: 40 passed, 1 failed, 0 skipped
        FAIL [  60.196s] (19/41) contextra::integration deletion_e2e::test_tdel_1_canary_bytes_erased_after_erase_purged
error: test run failed
```

## `stress__mcp` - FAIL

0 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 2 Laeufe [nextest +fast-build]

```
        PASS [   0.081s] ( 22/142) contextra-mcp explain::tests::test_contextra_explain_missing_id_returns_32602
        PASS [   0.107s] ( 23/142) contextra-mcp explain::tests::test_contextra_explain_returns_content_provenance_untrusted_data
        PASS [   0.072s] ( 24/142) contextra-mcp explain::tests::test_tools_list_contains_contextra_explain_schema
        PASS [   0.009s] ( 25/142) contextra-mcp prompt_injection::tests::test_base64_encoded_injection_phrase_in_tool_output_detected
        PASS [   0.010s] ( 26/142) contextra-mcp prompt_injection::tests::test_clean_text_passed_through_unchanged
        PASS [   0.008s] ( 27/142) contextra-mcp prompt_injection::tests::test_clock_injection_guard_timestamp
        PASS [   0.032s] ( 28/142) contextra-mcp prompt_injection::tests::test_detect_recursive_precomputed_patterns_performance
        PASS [   0.010s] ( 29/142) contextra-mcp prompt_injection::tests::test_double_nested_base64_detected_and_depth3_capped
        PASS [   0.009s] ( 30/142) contextra-mcp prompt_injection::tests::test_escalate_mode_logs_security_event_and_redacts
        PASS [   0.008s] ( 31/142) contextra-mcp prompt_injection::tests::test_flag_only_mode_keeps_original_text
        PASS [   0.011s] ( 32/142) contextra-mcp prompt_injection::tests::test_greek_homoglyph_attack_detected
        PASS [   0.011s] ( 33/142) contextra-mcp prompt_injection::tests::test_harmless_legitimate_tool_output_with_base64_hash_no_false_positive
        PASS [   0.008s] ( 34/142) contextra-mcp prompt_injection::tests::test_homoglyph_cyrillic_attack_detected
        PASS [   0.008s] ( 35/142) contextra-mcp prompt_injection::tests::test_homoglyph_legitimate_cyrillic_greek_text_no_false_positive
        PASS [   0.010s] ( 36/142) contextra-mcp prompt_injection::tests::test_homoglyph_mixed_latin_cyrillic_attack_detected
        PASS [   0.009s] ( 37/142) contextra-mcp prompt_injection::tests::test_load_from_file_with_custom_patterns
        PASS [   0.009s] ( 38/142) contextra-mcp prompt_injection::tests::test_obfuscation_detection_with_normalization
        PASS [   0.010s] ( 39/142) contextra-mcp prompt_injection::tests::test_prompt_injection_guard_five_bypass_patterns
        PASS [   0.009s] ( 40/142) contextra-mcp prompt_injection::tests::test_strict_mode_redacts_text_and_sets_flags
        PASS [   0.010s] ( 41/142) contextra-mcp prompt_injection::tests::test_zero_width_and_bidi_controls_normalized
        PASS [   0.009s] ( 42/142) contextra-mcp prompt_injection::tests::test_zero_width_character_obfuscated_injection_detected
        PASS [   0.010s] ( 43/142) contextra-mcp protocol::tests::test_measure_json_depth
        PASS [   0.008s] ( 44/142) contextra-mcp protocol::tests::test_validate_json_depth
        PASS [   0.008s] ( 45/142) contextra-mcp sandbox::tests::test_sandbox_default_policy
        PASS [   0.061s] ( 46/142) contextra-mcp sandbox::tests::test_sandbox_execution_timeout
        PASS [   0.008s] ( 47/142) contextra-mcp sandbox::tests::test_sandbox_permitting_policy
        PASS [   0.009s] ( 48/142) contextra-mcp sandbox::tests::test_sandbox_validate_tool_call_method_length_checks
        PASS [   0.008s] ( 49/142) contextra-mcp sandbox::tests::test_tool_registry_classification_completeness
        PASS [   0.009s] ( 50/142) contextra-mcp sandbox::tests::test_try_classify_method_and_unknown_tool_rejection
        PASS [   0.008s] ( 51/142) contextra-mcp sandbox::tests::test_unknown_method_classifies_as_code_execution
        PASS [   0.008s] ( 52/142) contextra-mcp sandbox::tests::test_volatile_result_encryption_roundtrip
        PASS [   0.008s] ( 53/142) contextra-mcp sandbox::tests::test_volatile_result_error_path_zeroizes_intermediate_data
        PASS [   0.008s] ( 54/142) contextra-mcp sandbox::tests::test_volatile_storage_boundary_guards
        PASS [   0.010s] ( 55/142) contextra-mcp sandbox::tests::test_volatile_storage_capacity_limit
        PASS [   0.010s] ( 56/142) contextra-mcp sandbox::tests::test_volatile_tool_result_roundtrip
        PASS [   0.083s] ( 57/142) contextra-mcp tests::test_batch_request_handling
        PASS [   0.138s] ( 58/142) contextra-mcp tests::test_contextra_delete_single_doc_fields
        PASS [   0.098s] ( 59/142) contextra-mcp tests::test_contextra_forget_removed_and_rejected
        PASS [   0.104s] ( 60/142) contextra-mcp tests::test_contextra_search_executes_query_builder_successfully
        PASS [   0.112s] ( 61/142) contextra-mcp tests::test_create_collection_with_auto_extraction_param
        PASS [   0.080s] ( 62/142) contextra-mcp tests::test_get_validates_oversized_id
        PASS [   0.076s] ( 63/142) contextra-mcp tests::test_insert_validates_oversized_id
        PASS [   0.125s] ( 64/142) contextra-mcp tests::test_insert_validates_vector_nan_inf_and_empty
        PASS [   0.008s] ( 65/142) contextra-mcp tests::test_internal_error_returns_32603
        PASS [   0.084s] ( 66/142) contextra-mcp tests::test_inv_mcp_classify_1_tools_list_classification_completeness_and_mapping
        PASS [   0.124s] ( 67/142) contextra-mcp tests::test_inv_no_forbidden_phrases
        PASS [   0.009s] ( 68/142) contextra-mcp tests::test_invalid_rpc_request_returns_invalid_request_code
        PASS [   0.009s] ( 69/142) contextra-mcp tests::test_malformed_json_returns_parse_error
        PASS [   0.071s] ( 70/142) contextra-mcp tests::test_missing_required_param_returns_invalid_params_32602
        PASS [   0.078s] ( 71/142) contextra-mcp tests::test_notification_expects_no_response
        PASS [   0.009s] ( 72/142) contextra-mcp tests::test_protocol_request_deserialization_no_panic
        PASS [   0.009s] ( 73/142) contextra-mcp tests::test_protocol_response_serialization_no_panic
        PASS [   0.009s] ( 74/142) contextra-mcp tests::test_read_line_bounded_enforces_limit
        PASS [   0.021s] ( 75/142) contextra-mcp tests::test_read_line_bounded_idle_timeout_soft_reset
        PASS [   0.149s] ( 76/142) contextra-mcp tests::test_read_tools_always_allowed_regardless_of_flag
        PASS [   0.079s] ( 77/142) contextra-mcp tests::test_request_id_echo_roundtrip
        PASS [   0.081s] ( 78/142) contextra-mcp tests::test_search_validates_empty_or_oversized_query
        PASS [   0.008s] ( 79/142) contextra-mcp tests::test_stdout_not_polluted_by_logs
        PASS [   0.069s] ( 80/142) contextra-mcp tests::test_tools_list_returns_all_tools
        PASS [   0.067s] ( 81/142) contextra-mcp tests::test_unknown_method_rejected_via_code_execution_fail_closed_path
        PASS [   0.072s] ( 82/142) contextra-mcp tests::test_unknown_method_returns_method_not_found
        PASS [   0.087s] ( 83/142) contextra-mcp tests::test_unregistered_tools_rejected_fail_closed
        PASS [   0.083s] ( 84/142) contextra-mcp tests::test_whitespace_collection_name_fallback_or_rejection
        PASS [   0.130s] ( 85/142) contextra-mcp tests::test_write_tool_allowed_when_explicitly_enabled
        PASS [   0.078s] ( 86/142) contextra-mcp tests::test_write_tool_rejected_when_read_only
        PASS [   0.009s] ( 87/142) contextra-mcp::integration campaign_j27_mcp_test::test_h3_prompt_injection_obfuscation_evasion_matrix
        PASS [   0.009s] ( 88/142) contextra-mcp::integration campaign_j27_mcp_test::test_h9_destructive_tools_confirm_flag_strictness
        PASS [   0.009s] ( 89/142) contextra-mcp::integration campaign_j27_mcp_test::test_h9_mcp_tool_registry_and_sandbox_classification
        PASS [   0.009s] ( 90/142) contextra-mcp::integration campaign_j42_mcp::test_campaign_j42_mcp_all_registered_tools_classified
        PASS [   0.008s] ( 91/142) contextra-mcp::integration campaign_j42_mcp::test_campaign_j42_mcp_counter_factual_mutation_check
        PASS [   0.009s] ( 92/142) contextra-mcp::integration campaign_j42_mcp::test_campaign_j42_mcp_unknown_tool_strict_rejection_oracle
        PASS [   0.104s] ( 93/142) contextra-mcp::integration confirm_required_semantics::test_confirm_required_semantics_table_test
        PASS [   0.009s] ( 94/142) contextra-mcp::integration dispatch_direct_tests::test_bounded_reader_exceeds_max_rpc_bytes
        PASS [   0.121s] ( 95/142) contextra-mcp::integration dispatch_direct_tests::test_dispatch_direct_tool_methods
        PASS [   0.115s] ( 96/142) contextra-mcp::integration dispatch_direct_tests::test_dispatch_handle_value_batch_mixed
        PASS [   0.154s] ( 97/142) contextra-mcp::integration dispatch_direct_tests::test_dispatch_handle_value_non_object_and_empty_batch
        PASS [   0.109s] ( 98/142) contextra-mcp::integration dispatch_direct_tests::test_dispatch_handle_value_notification_vs_request
        PASS [   0.085s] ( 99/142) contextra-mcp::integration dispatch_direct_tests::test_dispatch_invalid_protocol_version
        PASS [   0.125s] (100/142) contextra-mcp::integration dispatch_direct_tests::test_dispatch_lifecycle_initialize_and_ping
        PASS [   0.081s] (101/142) contextra-mcp::integration dispatch_direct_tests::test_dispatch_tools_call_missing_or_empty_name
        PASS [   0.077s] (102/142) contextra-mcp::integration dispatch_direct_tests::test_dispatch_tools_call_unknown_tool
        PASS [   0.080s] (103/142) contextra-mcp::integration dispatch_direct_tests::test_dispatch_tools_list
        PASS [   0.082s] (104/142) contextra-mcp::integration dispatch_direct_tests::test_dispatch_unknown_method
        PASS [   0.091s] (105/142) contextra-mcp::integration mcp_test::mcp_method_not_found_returns_32601
        PASS [   0.159s] (106/142) contextra-mcp::integration mcp_test::mcp_parse_error_returns_rpc_32700
        FAIL [   0.111s] (107/142) contextra-mcp::integration mcp_test::test_e2e_stdio_demo_flow
  stdout ───

    running 1 test
    test mcp_test::test_e2e_stdio_demo_flow ... FAILED

    failures:

    failures:
        mcp_test::test_e2e_stdio_demo_flow

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 55 filtered out; finished in 0.10s

  stderr ───
    Error: Error("EOF while parsing a value", line: 1, column: 0)

        PASS [   0.087s] (108/142) contextra-mcp::integration mcp_test::test_empty_or_too_large_insert_text_returns_error
        PASS [   0.105s] (109/142) contextra-mcp::integration mcp_test::test_get_nonexistent_id_returns_controlled_response
        PASS [   0.113s] (110/142) contextra-mcp::integration mcp_test::test_insert_empty_text_returns_error
        PASS [   0.160s] (111/142) contextra-mcp::integration mcp_test::test_insert_missing_collection_field_returns_error
        PASS [   0.081s] (112/142) contextra-mcp::integration mcp_test::test_invalid_collection_name_returns_error
        PASS [   0.072s] (113/142) contextra-mcp::integration mcp_test::test_invalid_doc_id_returns_error
        PASS [   0.087s] (114/142) contextra-mcp::integration mcp_test::test_invalid_tool_name
        PASS [   0.096s] (115/142) contextra-mcp::integration mcp_test::test_jsonrpc_null_id_preserved_in_error_response
        PASS [   0.083s] (116/142) contextra-mcp::integration mcp_test::test_k_capping_at_max_search_k
        PASS [   0.095s] (117/142) contextra-mcp::integration mcp_test::test_list_tools
        PASS [   0.092s] (118/142) contextra-mcp::integration mcp_test::test_malformed_request_returns_error
        FAIL [   0.090s] (119/142) contextra-mcp::integration mcp_test::test_max_rpc_bytes_overflow_and_line_draining_stdio
  stdout ───

    running 1 test
    test mcp_test::test_max_rpc_bytes_overflow_and_line_draining_stdio ... FAILED

    failures:

    failures:
        mcp_test::test_max_rpc_bytes_overflow_and_line_draining_stdio

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 55 filtered out; finished in 0.08s

  stderr ───

    thread 'mcp_test::test_max_rpc_bytes_overflow_and_line_draining_stdio' panicked at crates/contextra-mcp/tests/mcp_test.rs:1101:10:
    write oversized req: Os { code: 32, kind: BrokenPipe, message: "Broken pipe" }
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.123s] (120/142) contextra-mcp::integration mcp_test::test_mcp_flow_insert_get_search_collections
        PASS [   1.038s] (121/142) contextra-mcp::integration mcp_test::test_mcp_insert_large_document_over_2000_tokens
        PASS [   0.154s] (122/142) contextra-mcp::integration mcp_test::test_mcp_insert_multi_chunk_document
        PASS [   0.128s] (123/142) contextra-mcp::integration mcp_test::test_mcp_prompt_injection_quarantine_modes_integration
        PASS [   0.144s] (124/142) contextra-mcp::integration mcp_test::test_missing_arguments
        PASS [   0.128s] (125/142) contextra-mcp::integration mcp_test::test_prompt_injection_detection_and_content_provenance
        PASS [   0.116s] (126/142) contextra-mcp::integration mcp_test::test_sandbox_policy_enforcement
        PASS [   0.110s] (127/142) contextra-mcp::integration mcp_test::test_search_missing_collection_returns_error
        FAIL [   0.112s] (128/142) contextra-mcp::integration mcp_test::test_slowloris_stdio_attack_simulation
  stdout ───

    running 1 test
    test mcp_test::test_slowloris_stdio_attack_simulation ... FAILED

    failures:

    failures:
        mcp_test::test_slowloris_stdio_attack_simulation

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 55 filtered out; finished in 0.10s

  stderr ───

    thread 'mcp_test::test_slowloris_stdio_attack_simulation' panicked at crates/contextra-mcp/tests/mcp_test.rs:1178:37:
    write byte: Os { code: 32, kind: BrokenPipe, message: "Broken pipe" }
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        FAIL [   0.097s] (129/142) contextra-mcp::integration mcp_test::test_stdio_transport_stability
  stdout ───

    running 1 test
    test mcp_test::test_stdio_transport_stability ... FAILED

    failures:

    failures:
        mcp_test::test_stdio_transport_stability

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 55 filtered out; finished in 0.09s

  stderr ───

    thread 'mcp_test::test_stdio_transport_stability' panicked at crates/contextra-mcp/tests/mcp_test.rs:932:10:
    response line present
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.078s] (130/142) contextra-mcp::integration mcp_test::test_tools_call_without_name_field_returns_error
        PASS [   0.077s] (131/142) contextra-mcp::integration mcp_test::test_unknown_tool_returns_error
        PASS [   0.087s] (132/142) contextra-mcp::integration server_lifecycle_tests::test_server_constructors_and_builder_options
        PASS [   0.083s] (133/142) contextra-mcp::integration server_lifecycle_tests::test_server_idempotency_multiple_calls
        PASS [   0.009s] (134/142) contextra-mcp::integration server_lifecycle_tests::test_server_parse_error_simulation
        PASS [   0.010s] (135/142) contextra-mcp::integration server_lifecycle_tests::test_server_read_line_bounded_eof_and_empty_lines
        PASS [   0.080s] (136/142) contextra-mcp::integration server_lifecycle_tests::test_server_stdio_processing_loop_simulation
        PASS [   0.091s] (137/142) contextra-mcp::integration tool_registry_classification::test_tool_registry_alignment_with_tools_list_and_dispatch
        PASS [   0.119s] (138/142) contextra-mcp::integration tools_crud_direct_tests::test_crud_create_collection_variants_and_boundaries
        PASS [   0.111s] (139/142) contextra-mcp::integration tools_crud_direct_tests::test_crud_drop_collection_preflight_and_tenant_origin
        PASS [   0.109s] (140/142) contextra-mcp::integration tools_crud_direct_tests::test_crud_handle_delete_boundaries_and_semantics
        PASS [   0.158s] (141/142) contextra-mcp::integration tools_crud_direct_tests::test_crud_insert_upsert_and_get
        PASS [   0.080s] (142/142) contextra-mcp::integration tools_crud_direct_tests::test_crud_search_and_explain
────────────
     Summary [   8.943s] 142 tests run: 138 passed, 4 failed, 0 skipped
        FAIL [   0.111s] (107/142) contextra-mcp::integration mcp_test::test_e2e_stdio_demo_flow
        FAIL [   0.090s] (119/142) contextra-mcp::integration mcp_test::test_max_rpc_bytes_overflow_and_line_draining_stdio
        FAIL [   0.112s] (128/142) contextra-mcp::integration mcp_test::test_slowloris_stdio_attack_simulation
        FAIL [   0.097s] (129/142) contextra-mcp::integration mcp_test::test_stdio_transport_stability
error: test run failed
```

## `stress__testkit` - FAIL

0 Tests, 0 rot, 0 flaky, 0 Hang/Timeout/Crash, 2 Laeufe [nextest +fast-build]

```
        PASS [   0.011s] ( 79/113) contextra-testkit::in_memory_doubles test_test_metrics_sink_conformance
        PASS [   0.013s] ( 80/113) contextra-testkit::in_memory_doubles test_storage_engine_snapshot_and_seq_visibility
        PASS [   0.010s] ( 81/113) contextra-testkit::in_memory_doubles test_text_index_empty_and_whitespace_search
        PASS [   0.012s] ( 82/113) contextra-testkit::in_memory_doubles test_text_index_german_normalization_comprehensive
        PASS [   0.015s] ( 83/113) contextra-testkit::in_memory_doubles test_text_index_delete_nonexistent
        PASS [   0.010s] ( 84/113) contextra-testkit::in_memory_doubles test_vector_index_delete_nonexistent
        PASS [   0.013s] ( 85/113) contextra-testkit::in_memory_doubles test_text_index_ranking_stability_and_tie_breaking
        PASS [   0.010s] ( 86/113) contextra-testkit::in_memory_doubles test_vector_index_empty_search_and_zero_k
        PASS [   0.015s] ( 87/113) contextra-testkit::in_memory_doubles test_text_index_rollback_and_stats
        PASS [   0.013s] ( 88/113) contextra-testkit::in_memory_doubles test_vector_index_non_finite_and_dimension_validation
        PASS [   0.011s] ( 89/113) contextra-testkit::in_memory_doubles test_vector_index_tie_breaking_deterministic_order
        PASS [   0.010s] ( 90/113) contextra-testkit::invariant_coverage id_parsing_and_matching
        PASS [   0.017s] ( 91/113) contextra-testkit::in_memory_doubles test_vector_index_rollback
        FAIL [   0.012s] ( 92/113) contextra-testkit::invariant_coverage every_invariant_test_id_exists_or_is_pending
  stdout ───

    running 1 test
    test every_invariant_test_id_exists_or_is_pending ... FAILED

    failures:

    failures:
        every_invariant_test_id_exists_or_is_pending

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1 filtered out; finished in 0.00s

  stderr ───

    thread 'every_invariant_test_id_exists_or_is_pending' panicked at crates/contextra-testkit/tests/invariant_coverage.rs:121:52:
    called `Result::unwrap()` on an `Err` value: Os { code: 2, kind: NotFound, message: "No such file or directory" }
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.018s] ( 93/113) contextra-testkit::layer_conformance_selftest c1_idempotence
        PASS [   0.012s] ( 94/113) contextra-testkit::layer_conformance_selftest c4_witness_honesty
        PASS [   0.015s] ( 95/113) contextra-testkit::layer_conformance_selftest c3_scope_isolation
        PASS [   0.018s] ( 96/113) contextra-testkit::layer_conformance_selftest c2_resumption
        PASS [   0.011s] ( 97/113) contextra-testkit::layer_conformance_selftest c7_gate_respect
        PASS [   0.015s] ( 98/113) contextra-testkit::layer_conformance_selftest c6_cancel_safety
        PASS [   0.017s] ( 99/113) contextra-testkit::layer_conformance_selftest c5_fault_injection
        PASS [   0.011s] (100/113) contextra-testkit::layer_conformance_selftest k1_gate_idempotent
        PASS [   0.013s] (101/113) contextra-testkit::layer_conformance_selftest kernel::mock_kernel_contract_order_gate_lifetime_and_witnesses
        PASS [   0.016s] (102/113) contextra-testkit::layer_conformance_selftest k2_determinism
        PASS [   0.016s] (103/113) contextra-testkit::layer_conformance_selftest red_c1_recount
        PASS [   0.013s] (104/113) contextra-testkit::layer_conformance_selftest red_c3_neighbor
        PASS [   0.013s] (105/113) contextra-testkit::layer_conformance_selftest red_c4_blind
        PASS [   0.013s] (106/113) contextra-testkit::layer_conformance_selftest red_c5_partial_ok
        PASS [   0.019s] (107/113) contextra-testkit::layer_conformance_selftest red_c2_skip
        PASS [   0.014s] (108/113) contextra-testkit::layer_conformance_selftest red_c6_progress
        PASS [   0.011s] (109/113) contextra-testkit::layer_conformance_selftest red_c7_gate
        PASS [   0.014s] (110/113) contextra-testkit::layer_conformance_selftest red_c7_direct
        PASS [   0.010s] (111/113) contextra-testkit::layer_conformance_selftest red_k2_order
        PASS [   0.017s] (112/113) contextra-testkit::layer_conformance_selftest red_k1_gate
        PASS [   0.214s] (113/113) contextra-testkit::erasure_model system_matches_model
────────────
     Summary [   0.290s] 113 tests run: 112 passed, 1 failed, 0 skipped
        FAIL [   0.012s] ( 92/113) contextra-testkit::invariant_coverage every_invariant_test_id_exists_or_is_pending
error: test run failed

##### t1#2: cargo nextest run --release -p contextra-testkit --locked --no-fail-fast --lib --test canary --test conformance_selftest --test crash_vfs --test erasure_model --test in_memory_doubles --test invariant_coverage --test layer_conformance_selftest --test loom_erasure --test-threads 1
    Finished `release` profile [optimized] target(s) in 0.13s
────────────
 Nextest run ID d77d3495-0743-4b50-b6ed-5bbaef7dd25e with nextest profile: default
    Starting 113 tests across 9 binaries
        PASS [   0.008s] (  1/113) contextra-testkit bench_support::tests::duration_micros_returns_microseconds
        PASS [   0.007s] (  2/113) contextra-testkit bench_support::tests::gate_threshold_is_compared_in_microseconds
        PASS [   0.008s] (  3/113) contextra-testkit conformance::macros::tests::test_assert_conformance_macro_failure
        PASS [   0.007s] (  4/113) contextra-testkit conformance::macros::tests::test_assert_conformance_macro_success
        PASS [   0.007s] (  5/113) contextra-testkit fault_vfs::tests::test_fault_vfs_crash_matrix_invariants
        PASS [   0.007s] (  6/113) contextra-testkit fault_vfs::tests::test_fault_vfs_port_interface
        PASS [   0.007s] (  7/113) contextra-testkit fault_vfs::tests::test_fault_vfs_sync_failure
        PASS [   0.007s] (  8/113) contextra-testkit fault_vfs::tests::test_fault_vfs_write_limit
        PASS [   0.007s] (  9/113) contextra-testkit gates::tests::recording_gate_delegates_and_records
        PASS [   0.007s] ( 10/113) contextra-testkit in_memory_store::tests::test_in_memory_store_extended_api
        PASS [   0.009s] ( 11/113) contextra-testkit in_memory_store::tests::test_in_memory_store_put_get_commit
        PASS [   0.008s] ( 12/113) contextra-testkit in_memory_store::tests::test_in_memory_store_rollback
        PASS [   0.008s] ( 13/113) contextra-testkit manual_clock::tests::test_manual_clock_advance
        PASS [   0.007s] ( 14/113) contextra-testkit manual_clock::tests::test_manual_clock_as_dyn_clock
        PASS [   0.007s] ( 15/113) contextra-testkit manual_clock::tests::test_manual_clock_set
        PASS [   0.007s] ( 16/113) contextra-testkit mocks::tests::test_embedding_provider_batch_and_blanket_trait
        PASS [   0.007s] ( 17/113) contextra-testkit mocks::tests::test_mock_embedder_methods
        PASS [   0.007s] ( 18/113) contextra-testkit mocks::tests::test_test_metrics_sink
        PASS [   0.007s] ( 19/113) contextra-testkit reference_model::tests::test_reference_model_mvcc_isolation
        PASS [   0.009s] ( 20/113) contextra-testkit::canary canary_scan_finds_json_escaped_bytes_and_classifies_sealed_wals
        PASS [   0.017s] ( 21/113) contextra-testkit::canary finds_content_across_chunk_boundaries_once_and_in_names
        PASS [   0.008s] ( 22/113) contextra-testkit::canary needles_are_deterministic_and_distinct
        PASS [   0.007s] ( 23/113) contextra-testkit::canary scan_is_fail_closed
        PASS [   0.008s] ( 24/113) contextra-testkit::conformance_selftest test_clock_conformance_mutant_red
        PASS [   0.007s] ( 25/113) contextra-testkit::conformance_selftest test_clock_conformance_reference_green
        PASS [   0.007s] ( 26/113) contextra-testkit::conformance_selftest test_graph_index_conformance_mutant_red
        PASS [   0.007s] ( 27/113) contextra-testkit::conformance_selftest test_graph_index_conformance_reference_green
        PASS [   0.008s] ( 28/113) contextra-testkit::conformance_selftest test_metrics_sink_conformance_mutant_red
        PASS [   0.007s] ( 29/113) contextra-testkit::conformance_selftest test_metrics_sink_conformance_reference_green
        PASS [   0.007s] ( 30/113) contextra-testkit::conformance_selftest test_rng_conformance_mutant_red
        PASS [   0.007s] ( 31/113) contextra-testkit::conformance_selftest test_rng_conformance_reference_green
        PASS [   0.007s] ( 32/113) contextra-testkit::conformance_selftest test_storage_engine_conformance_mutant_red
        PASS [   0.011s] ( 33/113) contextra-testkit::conformance_selftest test_storage_engine_conformance_reference_green
        PASS [   0.007s] ( 34/113) contextra-testkit::conformance_selftest test_text_index_conformance_mutant_red
        PASS [   0.008s] ( 35/113) contextra-testkit::conformance_selftest test_text_index_conformance_reference_green
        PASS [   0.008s] ( 36/113) contextra-testkit::conformance_selftest test_vector_index_conformance_mutant_red
        PASS [   0.007s] ( 37/113) contextra-testkit::conformance_selftest test_vector_index_conformance_reference_green
        PASS [   0.008s] ( 38/113) contextra-testkit::conformance_selftest test_vfs_conformance_mutant_red
        PASS [   0.007s] ( 39/113) contextra-testkit::conformance_selftest test_vfs_conformance_reference_green
        PASS [   0.007s] ( 40/113) contextra-testkit::crash_vfs bit_flip_changes_exactly_one_bit_under_prefix
        PASS [   0.007s] ( 41/113) contextra-testkit::crash_vfs crash_after_and_before
        PASS [   0.007s] ( 42/113) contextra-testkit::crash_vfs crash_loop_passes_correct_and_fails_broken_protocol
        PASS [   0.008s] ( 43/113) contextra-testkit::crash_vfs crash_loop_reports_panics_and_samples_deterministically
        PASS [   0.007s] ( 44/113) contextra-testkit::crash_vfs cross_directory_rename_needs_both_directories
        PASS [   0.008s] ( 45/113) contextra-testkit::crash_vfs durable_and_volatile_are_separate
        PASS [   0.007s] ( 46/113) contextra-testkit::crash_vfs file_sync_without_dir_sync_loses_the_name
        PASS [   0.007s] ( 47/113) contextra-testkit::crash_vfs hardlink_keeps_content_until_last_name_is_gone
        PASS [   0.007s] ( 48/113) contextra-testkit::crash_vfs injected_sync_and_write_faults
        PASS [   0.009s] ( 49/113) contextra-testkit::crash_vfs older_pending_rename_never_overrides_newer_atomic_write
        PASS [   0.008s] ( 50/113) contextra-testkit::crash_vfs rename_without_sync_dir_is_lost_or_kept_by_policy
        PASS [   0.007s] ( 51/113) contextra-testkit::crash_vfs sync_dir_does_not_persist_its_own_name
        PASS [   0.011s] ( 52/113) contextra-testkit::crash_vfs torn_write_is_a_sector_aligned_prefix
        PASS [   0.007s] ( 53/113) contextra-testkit::crash_vfs unsynced_parent_directory_loses_children
        PASS [   0.007s] ( 54/113) contextra-testkit::crash_vfs vfs_surface_open_options_listing_and_log
        PASS [   0.007s] ( 55/113) contextra-testkit::crash_vfs write_atomic_is_all_or_nothing_under_every_policy
        PASS [   0.008s] ( 56/113) contextra-testkit::erasure_model erase_is_atomic_at_every_crash_point
        PASS [   0.008s] ( 57/113) contextra-testkit::erasure_model model_detects_erase_that_keeps_history
        PASS [   0.009s] ( 58/113) contextra-testkit::erasure_model retire_is_not_erase_and_canary_disappears
        PASS [   1.194s] ( 59/113) contextra-testkit::erasure_model system_matches_model
        PASS [   0.049s] ( 60/113) contextra-testkit::in_memory_doubles test_graph_index_cycle_and_decay_traversal
        PASS [   0.048s] ( 61/113) contextra-testkit::in_memory_doubles test_graph_index_duplicate_entities_and_edges
        PASS [   0.049s] ( 62/113) contextra-testkit::in_memory_doubles test_graph_index_empty_and_unknown_queries
        PASS [   0.049s] ( 63/113) contextra-testkit::in_memory_doubles test_graph_index_remove_nonexistent_edge
        PASS [   0.049s] ( 64/113) contextra-testkit::in_memory_doubles test_graph_index_rollback
        PASS [   0.048s] ( 65/113) contextra-testkit::in_memory_doubles test_in_memory_graph_index_conformance
        PASS [   0.064s] ( 66/113) contextra-testkit::in_memory_doubles test_in_memory_storage_engine_conformance
        PASS [   0.048s] ( 67/113) contextra-testkit::in_memory_doubles test_in_memory_text_index_conformance
        PASS [   0.049s] ( 68/113) contextra-testkit::in_memory_doubles test_in_memory_vector_index_conformance
        PASS [   0.050s] ( 69/113) contextra-testkit::in_memory_doubles test_manual_clock_conformance
        PASS [   0.048s] ( 70/113) contextra-testkit::in_memory_doubles test_manual_clock_large_advance_and_set
        PASS [   0.049s] ( 71/113) contextra-testkit::in_memory_doubles test_manual_clock_never_runs_backward
        PASS [   0.049s] ( 72/113) contextra-testkit::in_memory_doubles test_reference_model_edge_cases
        PASS [   0.050s] ( 73/113) contextra-testkit::in_memory_doubles test_reference_model_vs_in_memory_store_equivalence
        PASS [   0.048s] ( 74/113) contextra-testkit::in_memory_doubles test_seeded_rng_conformance
        PASS [   0.049s] ( 75/113) contextra-testkit::in_memory_doubles test_storage_engine_delete_nonexistent_key
        PASS [   0.049s] ( 76/113) contextra-testkit::in_memory_doubles test_storage_engine_empty_scans
        PASS [   0.049s] ( 77/113) contextra-testkit::in_memory_doubles test_storage_engine_put_if_absent_semantics
        PASS [   0.049s] ( 78/113) contextra-testkit::in_memory_doubles test_storage_engine_scan_prefix_at_seq
        PASS [   0.047s] ( 79/113) contextra-testkit::in_memory_doubles test_storage_engine_snapshot_and_seq_visibility
        PASS [   0.049s] ( 80/113) contextra-testkit::in_memory_doubles test_storage_engine_stats_and_last_tx
        PASS [   0.048s] ( 81/113) contextra-testkit::in_memory_doubles test_test_metrics_sink_conformance
        PASS [   0.048s] ( 82/113) contextra-testkit::in_memory_doubles test_text_index_delete_nonexistent
        PASS [   0.049s] ( 83/113) contextra-testkit::in_memory_doubles test_text_index_empty_and_whitespace_search
        PASS [   0.049s] ( 84/113) contextra-testkit::in_memory_doubles test_text_index_german_normalization_comprehensive
        PASS [   0.049s] ( 85/113) contextra-testkit::in_memory_doubles test_text_index_ranking_stability_and_tie_breaking
        PASS [   0.048s] ( 86/113) contextra-testkit::in_memory_doubles test_text_index_rollback_and_stats
        PASS [   0.072s] ( 87/113) contextra-testkit::in_memory_doubles test_vector_index_delete_nonexistent
        PASS [   0.050s] ( 88/113) contextra-testkit::in_memory_doubles test_vector_index_empty_search_and_zero_k
        PASS [   0.047s] ( 89/113) contextra-testkit::in_memory_doubles test_vector_index_non_finite_and_dimension_validation
        PASS [   0.049s] ( 90/113) contextra-testkit::in_memory_doubles test_vector_index_rollback
        PASS [   0.048s] ( 91/113) contextra-testkit::in_memory_doubles test_vector_index_tie_breaking_deterministic_order
        FAIL [   0.051s] ( 92/113) contextra-testkit::invariant_coverage every_invariant_test_id_exists_or_is_pending
  stdout ───

    running 1 test
    test every_invariant_test_id_exists_or_is_pending ... FAILED

    failures:

    failures:
        every_invariant_test_id_exists_or_is_pending

    test result: FAILED. 0 passed; 1 failed; 0 ignored; 0 measured; 1 filtered out; finished in 0.01s

  stderr ───

    thread 'every_invariant_test_id_exists_or_is_pending' panicked at crates/contextra-testkit/tests/invariant_coverage.rs:121:52:
    called `Result::unwrap()` on an `Err` value: Os { code: 2, kind: NotFound, message: "No such file or directory" }
    stack backtrace:
    note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

        PASS [   0.047s] ( 93/113) contextra-testkit::invariant_coverage id_parsing_and_matching
        PASS [   0.050s] ( 94/113) contextra-testkit::layer_conformance_selftest c1_idempotence
        PASS [   0.052s] ( 95/113) contextra-testkit::layer_conformance_selftest c2_resumption
        PASS [   0.050s] ( 96/113) contextra-testkit::layer_conformance_selftest c3_scope_isolation
        PASS [   0.051s] ( 97/113) contextra-testkit::layer_conformance_selftest c4_witness_honesty
        PASS [   0.050s] ( 98/113) contextra-testkit::layer_conformance_selftest c5_fault_injection
        PASS [   0.066s] ( 99/113) contextra-testkit::layer_conformance_selftest c6_cancel_safety
        PASS [   0.050s] (100/113) contextra-testkit::layer_conformance_selftest c7_gate_respect
        PASS [   0.050s] (101/113) contextra-testkit::layer_conformance_selftest k1_gate_idempotent
        PASS [   0.051s] (102/113) contextra-testkit::layer_conformance_selftest k2_determinism
        PASS [   0.049s] (103/113) contextra-testkit::layer_conformance_selftest kernel::mock_kernel_contract_order_gate_lifetime_and_witnesses
        PASS [   0.051s] (104/113) contextra-testkit::layer_conformance_selftest red_c1_recount
        PASS [   0.050s] (105/113) contextra-testkit::layer_conformance_selftest red_c2_skip
        PASS [   0.050s] (106/113) contextra-testkit::layer_conformance_selftest red_c3_neighbor
        PASS [   0.050s] (107/113) contextra-testkit::layer_conformance_selftest red_c4_blind
        PASS [   0.052s] (108/113) contextra-testkit::layer_conformance_selftest red_c5_partial_ok
        PASS [   0.063s] (109/113) contextra-testkit::layer_conformance_selftest red_c6_progress
        PASS [   0.052s] (110/113) contextra-testkit::layer_conformance_selftest red_c7_direct
        PASS [   0.052s] (111/113) contextra-testkit::layer_conformance_selftest red_c7_gate
        PASS [   0.050s] (112/113) contextra-testkit::layer_conformance_selftest red_k1_gate
        PASS [   0.052s] (113/113) contextra-testkit::layer_conformance_selftest red_k2_order
────────────
     Summary [   4.421s] 113 tests run: 112 passed, 1 failed, 0 skipped
        FAIL [   0.051s] ( 92/113) contextra-testkit::invariant_coverage every_invariant_test_id_exists_or_is_pending
error: test run failed
```

## `bench__types__types_bench` - FAIL

Criterion lieferte keine Daten (Ziel lief, aber keine estimates.json)

```
$ cargo bench -p contextra-types --bench types_bench --locked -- --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot
# cwd=<REPO> wiederholungen=3 timeout=1200s speicherlimit=4.5GiB TMPDIR=<REPO>/evidence/bench-20261202T011303Z-b792f7f32/tmp


##### Lauf 1/3
    Finished `bench` profile [optimized] target(s) in 0.13s
     Running benches/types_bench.rs (target/release/deps/types_bench-b54e8fbe2d4275a8)
Gnuplot not found, using plotters backend

##### Lauf 2/3
    Finished `bench` profile [optimized] target(s) in 0.11s
     Running benches/types_bench.rs (target/release/deps/types_bench-b54e8fbe2d4275a8)
Gnuplot not found, using plotters backend

##### Lauf 3/3
    Finished `bench` profile [optimized] target(s) in 0.12s
     Running benches/types_bench.rs (target/release/deps/types_bench-b54e8fbe2d4275a8)
Gnuplot not found, using plotters backend
```

## `harness_build` - FAIL

error[E0308]: mismatched types | error: could not compile `contextra-bench` (lib) due to 1 previous error

```
$ cargo build --release -p contextra-bench --bins --features external-benchmarks --locked
# cwd=<REPO> wiederholungen=1 timeout=7200s speicherlimit=0.0GiB TMPDIR=<REPO>/evidence/bench-20261202T011303Z-b792f7f32/tmp

   Compiling cfg-if v1.0.4
   Compiling libc v0.2.189
   Compiling proc-macro2 v1.0.107
   Compiling quote v1.0.47
   Compiling unicode-ident v1.0.24
   Compiling version_check v0.9.5
   Compiling generic-array v0.14.7
   Compiling syn v3.0.4
   Compiling getrandom v0.2.17
   Compiling typenum v1.20.1
   Compiling rand_core v0.6.4
   Compiling memchr v2.8.3
   Compiling crypto-common v0.1.7
   Compiling subtle v2.6.1
   Compiling once_cell v1.21.4
   Compiling pin-project-lite v0.2.17
   Compiling zerocopy v0.8.56
   Compiling serde_core v1.0.229
   Compiling syn v2.0.119
   Compiling block-buffer v0.10.4
   Compiling futures-core v0.3.34
   Compiling cpufeatures v0.2.17
   Compiling shlex v2.0.1
   Compiling futures-sink v0.3.34
   Compiling thiserror v2.0.20
   Compiling serde v1.0.229
   Compiling find-msvc-tools v0.1.11
   Compiling cc v1.4.4
   Compiling futures-channel v0.3.34
   Compiling digest v0.10.7
   Compiling futures-macro v0.3.34
   Compiling serde_derive v1.0.229
   Compiling thiserror-impl v2.0.20
   Compiling slab v0.4.12
   Compiling zmij v1.0.23
   Compiling getrandom v0.3.4
   Compiling futures-io v0.3.34
   Compiling futures-task v0.3.34
   Compiling futures-util v0.3.34
   Compiling blake3 v1.8.7
   Compiling ahash v0.8.12
   Compiling bytes v1.12.1
   Compiling serde_json v1.0.151
   Compiling tracing-core v0.1.36
   Compiling constant_time_eq v0.4.2
   Compiling cpufeatures v0.3.1
   Compiling arrayvec v0.7.8
   Compiling itoa v1.0.18
   Compiling bincode v1.3.3
   Compiling sha2 v0.10.9
   Compiling tracing-attributes v0.1.31
   Compiling smallvec v1.15.2
   Compiling parking_lot_core v0.9.12
   Compiling tracing v0.1.44
   Compiling contextra-types v0.1.0 (<REPO>/crates/contextra-types)
   Compiling scopeguard v1.2.0
   Compiling lock_api v0.4.14
   Compiling contextra-ports v0.1.0 (<REPO>/crates/contextra-ports)
   Compiling parking_lot v0.12.5
   Compiling inout v0.1.4
   Compiling cipher v0.4.4
   Compiling ppv-lite86 v0.2.21
   Compiling zeroize_derive v1.5.0
   Compiling aho-corasick v1.1.5
   Compiling tokio-macros v2.7.2
   Compiling crc32fast v1.5.1
   Compiling regex-syntax v0.8.11
   Compiling regex-automata v0.4.18
   Compiling tokio v1.54.1
   Compiling zeroize v1.9.0
   Compiling rand_chacha v0.3.1
   Compiling universal-hash v0.5.1
   Compiling opaque-debug v0.3.1
   Compiling rustversion v1.0.23
   Compiling polyval v0.6.2
   Compiling rand v0.8.8
   Compiling ctr v0.9.2
   Compiling aes v0.8.4
   Compiling hmac v0.12.1
   Compiling aead v0.5.2
   Compiling bytemuck v1.25.2
   Compiling byteorder v1.5.0
   Compiling aes-gcm-siv v0.11.1
   Compiling hkdf v0.12.4
   Compiling contextra-sync v0.1.0 (<REPO>/crates/contextra-sync)
   Compiling futures-executor v0.3.34
   Compiling memmap2 v0.9.11
   Compiling crossbeam-utils v0.8.22
   Compiling autocfg v1.5.1
   Compiling num-traits v0.2.19
   Compiling contextra-sys v0.1.0 (<REPO>/crates/contextra-sys)
   Compiling futures v0.3.34
   Compiling contextra-mvcc v0.1.0 (<REPO>/crates/contextra-mvcc)
   Compiling arc-swap v1.9.2
   Compiling contextra-crypto v0.1.0 (<REPO>/crates/contextra-crypto)
   Compiling roaring v0.10.12
   Compiling contextra-simd v0.1.0 (<REPO>/crates/contextra-simd)
   Compiling tokio-util v0.7.19
   Compiling regex v1.13.1
   Compiling rustix v1.1.6
   Compiling simd-adler32 v0.3.10
   Compiling getrandom v0.4.3
   Compiling unicode-segmentation v1.13.3
   Compiling adler2 v2.0.1
   Compiling miniz_oxide v0.9.1
   Compiling contextra-text v0.1.0 (<REPO>/crates/contextra-text)
   Compiling contextra-store v0.1.0 (<REPO>/crates/contextra-store)
warning: use of deprecated struct `contextra_ports::ScanTarget`: Ersetzt durch ResolvedScope (WP-02); nach WP-6..8 entfernen
  --> crates/contextra-store/src/scanner/mod.rs:84:39
   |
84 |             contextra_ports::scanner::ScanTarget::new("default", *blake3::hash(key).as_bytes());
   |                                       ^^^^^^^^^^
   |
   = note: `#[warn(deprecated)]` on by default

warning: use of deprecated associated function `contextra_ports::TenantId::new`: Nutze TenantId::try_new() oder TenantId::SYSTEM — new() umgeht INV-TENANT-1 und wird in einer künftigen Version entfernt.
  --> crates/contextra-store/src/scanner/mod.rs:86:40
   |
86 |             contextra_types::TenantId::new(0),
   |                                        ^^^

warning: `contextra-store` (lib) generated 2 warnings
   Compiling contextra-vector v0.1.0 (<REPO>/crates/contextra-vector)
   Compiling contextra-graph v0.1.0 (<REPO>/crates/contextra-graph)
   Compiling contextra-checkpoint v0.1.0 (<REPO>/crates/contextra-checkpoint)
   Compiling contextra-rank v0.1.0 (<REPO>/crates/contextra-rank)
   Compiling log v0.4.34
   Compiling lazy_static v1.5.0
   Compiling linux-raw-sys v0.12.1
   Compiling bitflags v2.13.1
   Compiling anyhow v1.0.104
   Compiling sharded-slab v0.1.7
   Compiling tracing-log v0.2.0
   Compiling contextra-engine v0.1.0 (<REPO>/crates/contextra-engine)
warning: use of deprecated struct `contextra_ports::ScanTarget`: Ersetzt durch ResolvedScope (WP-02); nach WP-6..8 entfernen
  --> crates/contextra-engine/src/erasure/driver.rs:12:33
   |
12 |     LayerScanner, LayerWitness, ScanTarget, ScanTechnique, WitnessLayer,
   |                                 ^^^^^^^^^^
   |
   = note: `#[warn(deprecated)]` on by default

warning: use of deprecated method `collection::search::filtered::<impl collection::Collection<S, V>>::search_filtered_at`: use Collection::query() instead
   --> crates/contextra-engine/src/collection/search/hybrid/query.rs:228:30
    |
228 | ...                   .search_filtered_at(vector, oversample, Some(&filter_fn), seq)
    |                        ^^^^^^^^^^^^^^^^^^

warning: use of deprecated method `collection::search::filtered::<impl collection::Collection<S, V>>::search_filtered_at`: use Collection::query() instead
   --> crates/contextra-engine/src/collection/search/hybrid/query.rs:256:26
    |
256 |                         .search_filtered_at(vector, oversample, None, seq)
    |                          ^^^^^^^^^^^^^^^^^^

warning: use of deprecated method `collection::search::filtered::<impl collection::Collection<S, V>>::search_filtered_at`: use Collection::query() instead
   --> crates/contextra-engine/src/collection/search/hybrid/query.rs:278:18
    |
278 |             self.search_filtered_at(vector, candidate_k, None, seq)
    |                  ^^^^^^^^^^^^^^^^^^

warning: `contextra-engine` (lib) generated 4 warnings
   Compiling crossbeam-channel v0.5.17
   Compiling flate2 v1.1.10
   Compiling matchers v0.2.0
   Compiling nom v8.0.0
   Compiling thread_local v1.1.10
   Compiling nu-ansi-term v0.50.3
   Compiling fastrand v2.5.0
   Compiling base64 v0.22.1
   Compiling hdrhistogram v7.6.0
   Compiling tempfile v3.27.0
   Compiling tracing-subscriber v0.3.23
   Compiling contextra-db v0.1.0 (<REPO>/crates/contextra-db)
   Compiling contextra-bench v0.1.0 (<REPO>/benchmarks/contextra-bench)
error[E0308]: mismatched types
   --> benchmarks/contextra-bench/src/ann_benchmarks.rs:160:30
    |
160 |             distance_metric: DistanceMetric::Euclidean,
    |                              ^^^^^^^^^^^^^^^^^^^^^^^^^ expected `contextra_vector::DistanceMetric`, found `contextra_types::DistanceMetric`
    |
    = note: `contextra_types::DistanceMetric` and `contextra_vector::DistanceMetric` have similar names, but are actually distinct types
note: `contextra_types::DistanceMetric` is defined in crate `contextra_types`
   --> <REPO>/crates/contextra-types/src/types/domain/document.rs:20:1
    |
20  | pub enum DistanceMetric {
    | ^^^^^^^^^^^^^^^^^^^^^^^
note: `contextra_vector::DistanceMetric` is defined in crate `contextra_vector`
   --> <REPO>/crates/contextra-vector/src/types.rs:137:1
    |
137 | pub enum DistanceMetric {
    | ^^^^^^^^^^^^^^^^^^^^^^^

For more information about this error, try `rustc --explain E0308`.
error: could not compile `contextra-bench` (lib) due to 1 previous error
```

## `loom__engine` - FAIL

error[E0658]: `&contextra_sync::Arc<SnapshotRegistry>` cannot be used as the type of `self` without the `arbitrary_self_types` feature | error[E0658]: `&contextra_sync::Arc<SnapshotRegistry>` cannot be used as the type of `self` without the `arbitrary_self_types` feature | error[E0658]: `&contextra_sync::Arc<SnapshotRegistry>` cannot be used as the type of `self` without the `arbitrary_self_types` feature (0 ok, lib)

```
   Compiling ahash v0.8.12
   Compiling serde_json v1.0.151
   Compiling parking_lot_core v0.9.12
   Compiling bytes v1.12.1
   Compiling tracing v0.1.44
   Compiling arrayvec v0.7.8
   Compiling scopeguard v1.2.0
   Compiling itoa v1.0.18
   Compiling constant_time_eq v0.4.2
   Compiling cpufeatures v0.3.1
   Compiling lock_api v0.4.14
   Compiling bincode v1.3.3
   Compiling sha2 v0.10.9
   Compiling rustversion v1.0.23
   Compiling contextra-types v0.1.0 (<REPO>/crates/contextra-types)
   Compiling parking_lot v0.12.5
   Compiling regex-syntax v0.8.11
   Compiling contextra-ports v0.1.0 (<REPO>/crates/contextra-ports)
   Compiling aho-corasick v1.1.5
   Compiling regex-automata v0.4.18
   Compiling ppv-lite86 v0.2.21
   Compiling log v0.4.34
   Compiling generator v0.8.9
   Compiling inout v0.1.4
   Compiling errno v0.3.14
   Compiling lazy_static v1.5.0
   Compiling sharded-slab v0.1.7
   Compiling signal-hook-registry v1.4.8
   Compiling cipher v0.4.4
   Compiling tracing-log v0.2.0
   Compiling matchers v0.2.0
   Compiling zeroize_derive v1.5.0
   Compiling tokio-macros v2.7.2
   Compiling thread_local v1.1.10
   Compiling mio v1.2.2
   Compiling socket2 v0.6.5
   Compiling nu-ansi-term v0.50.3
   Compiling rustix v1.1.6
   Compiling getrandom v0.4.3
   Compiling tracing-subscriber v0.3.23
   Compiling tokio v1.54.1
   Compiling zeroize v1.9.0
   Compiling rand_chacha v0.3.1
   Compiling rand_core v0.9.5
   Compiling universal-hash v0.5.1
   Compiling scoped-tls v1.0.1
   Compiling bitflags v2.13.1
   Compiling opaque-debug v0.3.1
   Compiling linux-raw-sys v0.12.1
   Compiling autocfg v1.5.1
   Compiling num-traits v0.2.19
   Compiling polyval v0.6.2
   Compiling loom v0.7.2
   Compiling rand v0.8.8
   Compiling aes v0.8.4
   Compiling ctr v0.9.2
   Compiling hmac v0.12.1
   Compiling aead v0.5.2
   Compiling memmap2 v0.9.11
   Compiling fastrand v2.5.0
   Compiling crc32fast v1.5.1
   Compiling bytemuck v1.25.2
   Compiling leb128fmt v0.1.0
   Compiling wasm-encoder v0.259.0
   Compiling tempfile v3.27.0
   Compiling aes-gcm-siv v0.11.1
   Compiling hkdf v0.12.4
   Compiling contextra-sync v0.1.0 (<REPO>/crates/contextra-sync)
   Compiling futures-executor v0.3.34
   Compiling wait-timeout v0.2.1
   Compiling bumpalo v3.20.3
   Compiling byteorder v1.5.0
   Compiling bit-vec v0.8.0
   Compiling quick-error v1.2.3
   Compiling unicode-width v0.2.2
   Compiling fnv v1.0.7
   Compiling rusty-fork v0.3.1
   Compiling wast v259.0.0
   Compiling bit-set v0.8.0
   Compiling roaring v0.10.12
   Compiling futures v0.3.34
   Compiling contextra-mvcc v0.1.0 (<REPO>/crates/contextra-mvcc)
error[E0658]: `&contextra_sync::Arc<SnapshotRegistry>` cannot be used as the type of `self` without the `arbitrary_self_types` feature
   --> crates/contextra-mvcc/src/snapshot.rs:266:31
    |
266 |     pub fn try_register(self: &Arc<Self>, seq_no: u64) -> Result<SnapshotGuard> {
    |                               ^^^^^^^^^^
    |
    = note: see issue #44874 <https://github.com/rust-lang/rust/issues/44874> for more information
    = help: consider changing to `self`, `&self`, `&mut self`, or a type implementing `Receiver` such as `self: Box<Self>`, `self: Rc<Self>`, or `self: Arc<Self>`

error[E0658]: `&contextra_sync::Arc<SnapshotRegistry>` cannot be used as the type of `self` without the `arbitrary_self_types` feature
   --> crates/contextra-mvcc/src/snapshot.rs:272:34
    |
272 |     pub fn try_register_at(self: &Arc<Self>, seq_no: u64, at_nanos: u64) -> Result<SnapshotGuard> {
    |                                  ^^^^^^^^^^
    |
    = note: see issue #44874 <https://github.com/rust-lang/rust/issues/44874> for more information
    = help: consider changing to `self`, `&self`, `&mut self`, or a type implementing `Receiver` such as `self: Box<Self>`, `self: Rc<Self>`, or `self: Arc<Self>`

error[E0658]: `&contextra_sync::Arc<SnapshotRegistry>` cannot be used as the type of `self` without the `arbitrary_self_types` feature
   --> crates/contextra-mvcc/src/snapshot.rs:278:15
    |
278 |         self: &Arc<Self>,
    |               ^^^^^^^^^^
    |
    = note: see issue #44874 <https://github.com/rust-lang/rust/issues/44874> for more information
    = help: consider changing to `self`, `&self`, `&mut self`, or a type implementing `Receiver` such as `self: Box<Self>`, `self: Rc<Self>`, or `self: Arc<Self>`

error[E0658]: `&contextra_sync::Arc<SnapshotRegistry>` cannot be used as the type of `self` without the `arbitrary_self_types` feature
   --> crates/contextra-mvcc/src/snapshot.rs:308:15
    |
308 |         self: &Arc<Self>,
    |               ^^^^^^^^^^
    |
    = note: see issue #44874 <https://github.com/rust-lang/rust/issues/44874> for more information
    = help: consider changing to `self`, `&self`, `&mut self`, or a type implementing `Receiver` such as `self: Box<Self>`, `self: Rc<Self>`, or `self: Arc<Self>`

error[E0658]: `&contextra_sync::Arc<SnapshotRegistry>` cannot be used as the type of `self` without the `arbitrary_self_types` feature
   --> crates/contextra-mvcc/src/snapshot.rs:333:15
    |
333 |         self: &Arc<Self>,
    |               ^^^^^^^^^^
    |
    = note: see issue #44874 <https://github.com/rust-lang/rust/issues/44874> for more information
    = help: consider changing to `self`, `&self`, `&mut self`, or a type implementing `Receiver` such as `self: Box<Self>`, `self: Rc<Self>`, or `self: Arc<Self>`

error[E0658]: `&contextra_sync::Arc<SnapshotRegistry>` cannot be used as the type of `self` without the `arbitrary_self_types` feature
   --> crates/contextra-mvcc/src/snapshot.rs:376:27
    |
376 |     pub fn register(self: &Arc<Self>, seq_no: u64) -> SnapshotGuard {
    |                           ^^^^^^^^^^
    |
    = note: see issue #44874 <https://github.com/rust-lang/rust/issues/44874> for more information
    = help: consider changing to `self`, `&self`, `&mut self`, or a type implementing `Receiver` such as `self: Box<Self>`, `self: Rc<Self>`, or `self: Arc<Self>`

error[E0658]: `&contextra_sync::Arc<SnapshotRegistry>` cannot be used as the type of `self` without the `arbitrary_self_types` feature
   --> crates/contextra-mvcc/src/snapshot.rs:382:38
    |
382 |     pub fn register_for_tenant(self: &Arc<Self>, tenant: TenantId, seq_no: u64) -> SnapshotGuard {
    |                                      ^^^^^^^^^^
    |
    = note: see issue #44874 <https://github.com/rust-lang/rust/issues/44874> for more information
    = help: consider changing to `self`, `&self`, `&mut self`, or a type implementing `Receiver` such as `self: Box<Self>`, `self: Rc<Self>`, or `self: Arc<Self>`

error[E0658]: `&contextra_sync::Arc<SnapshotRegistry>` cannot be used as the type of `self` without the `arbitrary_self_types` feature
   --> crates/contextra-mvcc/src/snapshot.rs:389:15
    |
389 |         self: &Arc<Self>,
    |               ^^^^^^^^^^
    |
    = note: see issue #44874 <https://github.com/rust-lang/rust/issues/44874> for more information
    = help: consider changing to `self`, `&self`, `&mut self`, or a type implementing `Receiver` such as `self: Box<Self>`, `self: Rc<Self>`, or `self: Arc<Self>`

error[E0658]: `&contextra_sync::Arc<SnapshotRegistry>` cannot be used as the type of `self` without the `arbitrary_self_types` feature
   --> crates/contextra-mvcc/src/snapshot.rs:398:30
    |
398 |     pub fn register_at(self: &Arc<Self>, seq_no: u64, at_nanos: u64) -> SnapshotGuard {
    |                              ^^^^^^^^^^
    |
    = note: see issue #44874 <https://github.com/rust-lang/rust/issues/44874> for more information
    = help: consider changing to `self`, `&self`, `&mut self`, or a type implementing `Receiver` such as `self: Box<Self>`, `self: Rc<Self>`, or `self: Arc<Self>`

error[E0308]: mismatched types
   --> crates/contextra-mvcc/src/snapshot.rs:204:26
    |
204 |         Self::with_clock(Arc::new(SystemClock::new()))
    |         ---------------- ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `Arc<dyn Clock>`, found `Arc<SystemClock>`
    |         |
    |         arguments to this function are incorrect
    |
    = note: expected struct `contextra_sync::Arc<(dyn Clock + 'static)>`
               found struct `contextra_sync::Arc<SystemClock>`
    = help: `SystemClock` implements `Clock` so you could box the found value and coerce it to the trait object `Box<dyn Clock>`, you will have to change the expected type as well
note: associated function defined here
   --> crates/contextra-mvcc/src/snapshot.rs:208:12
    |
208 |     pub fn with_clock(clock: Arc<dyn Clock>) -> Self {
    |            ^^^^^^^^^^ ---------------------

error[E0308]: mismatched types
   --> crates/contextra-mvcc/src/snapshot.rs:237:26
    |
237 |         Self::with_clock(Arc::new(ClosureClock(time_fn)))
    |         ---------------- ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `Arc<dyn Clock>`, found `Arc<ClosureClock<F>>`
    |         |
    |         arguments to this function are incorrect
    |
    = note: expected struct `contextra_sync::Arc<(dyn Clock + 'static)>`
               found struct `contextra_sync::Arc<SnapshotRegistry::with_time_fn::ClosureClock<F>>`
    = help: `SnapshotRegistry::with_time_fn::ClosureClock<F>` implements `Clock` so you could box the found value and coerce it to the trait object `Box<dyn Clock>`, you will have to change the expected type as well
note: associated function defined here
   --> crates/contextra-mvcc/src/snapshot.rs:208:12
    |
208 |     pub fn with_clock(clock: Arc<dyn Clock>) -> Self {
    |            ^^^^^^^^^^ ---------------------

Some errors have detailed explanations: E0308, E0658.
For more information about an error, try `rustc --explain E0308`.
error: could not compile `contextra-mvcc` (lib) due to 11 previous errors
```

## `loom__mvcc` - FAIL

error[E0432]: unresolved import `crate::sync::AtomicWaker` | error: could not compile `tokio` (lib) due to 1 previous error (0 ok, tests)

```

##### tests: LOOM_MAX_PREEMPTIONS=2 cargo test --release -p contextra-mvcc --locked --no-fail-fast --test loom_snapshot_registry
   Compiling syn v2.0.119
   Compiling zerocopy v0.8.56
   Compiling zerocopy-derive v0.8.56
   Compiling serde_core v1.0.229
   Compiling serde v1.0.229
   Compiling regex-automata v0.4.18
   Compiling crossbeam-utils v0.8.22
   Compiling futures-core v0.3.34
   Compiling futures-sink v0.3.34
   Compiling memchr v2.8.3
   Compiling serde_json v1.0.151
   Compiling crypto-common v0.1.7
   Compiling tracing-attributes v0.1.31
   Compiling crossbeam-epoch v0.9.20
   Compiling futures-util v0.3.34
   Compiling num-traits v0.2.19
   Compiling tracing v0.1.44
   Compiling digest v0.10.7
   Compiling crossbeam-deque v0.8.7
   Compiling sha2 v0.10.9
   Compiling ahash v0.8.12
   Compiling matchers v0.2.0
   Compiling bincode v1.3.3
   Compiling rayon-core v1.13.0
   Compiling either v1.18.0
   Compiling tracing-subscriber v0.3.23
   Compiling contextra-types v0.1.0 (<REPO>/crates/contextra-types)
   Compiling half v2.7.1
   Compiling plotters-backend v0.3.7
   Compiling ciborium-io v0.2.2
   Compiling anstyle v1.0.14
   Compiling clap_lex v1.1.0
   Compiling loom v0.7.2
   Compiling clap_builder v4.6.6
   Compiling ciborium-ll v0.2.2
   Compiling plotters-svg v0.3.7
   Compiling contextra-ports v0.1.0 (<REPO>/crates/contextra-ports)
   Compiling itertools v0.10.5
   Compiling futures-channel v0.3.34
   Compiling ppv-lite86 v0.2.21
   Compiling cast v0.3.0
   Compiling futures-io v0.3.34
   Compiling same-file v1.0.6
   Compiling walkdir v2.5.0
   Compiling futures v0.3.34
   Compiling criterion-plot v0.5.0
   Compiling rand_chacha v0.9.0
   Compiling rayon v1.12.0
   Compiling plotters v0.3.7
   Compiling ciborium v0.2.2
   Compiling clap v4.6.6
   Compiling contextra-sync v0.1.0 (<REPO>/crates/contextra-sync)
   Compiling rand v0.9.5
   Compiling rand_xorshift v0.4.0
   Compiling tinytemplate v1.2.1
   Compiling regex v1.13.1
   Compiling tokio v1.54.1
error[E0432]: unresolved import `crate::sync::AtomicWaker`
   --> <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/task/local.rs:9:5
    |
9   | use crate::sync::AtomicWaker;
    |     ^^^^^^^^^^^^^^^^^^^^^^^^ no `AtomicWaker` in `sync`
    |
note: found an item that was configured out
   --> <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/sync/mod.rs:489:26
    |
489 |     pub(crate) use task::AtomicWaker;
    |                          ^^^^^^^^^^^
note: the item is gated behind the `sync` feature
   --> <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/macros/cfg.rs:485:19
    |
485 |               #[cfg(feature = "sync")]
    |                     ^^^^^^^^^^^^^^^^
    |
   ::: <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/sync/mod.rs:452:1
    |
452 | / cfg_sync! {
453 | |     /// Named future types.
454 | |     pub mod futures {
455 | |         pub use super::notify::{Notified, OwnedNotified};
...   |
497 | |     pub mod watch;
498 | | }
    | |_- in this macro invocation
note: found an item that was configured out
   --> <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/sync/mod.rs:515:30
    |
515 |         pub(crate) use task::AtomicWaker;
    |                              ^^^^^^^^^^^
note: the item is gated here
   --> <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/macros/cfg.rs:111:13
    |
111 |               #[cfg(not(loom))]
    |               ^^^^^^^^^^^^^^^^^
    |
   ::: <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/sync/mod.rs:513:5
    |
513 | /     cfg_atomic_waker_impl! {
514 | |         mod task;
515 | |         pub(crate) use task::AtomicWaker;
516 | |     }
    | |_____- in this macro invocation
    = note: this error originates in the macro `cfg_sync` which comes from the expansion of the macro `cfg_atomic_waker_impl` (in Nightly builds, run with -Z macro-backtrace for more info)

For more information about this error, try `rustc --explain E0432`.
error: could not compile `tokio` (lib) due to 1 previous error
```

## `loom__store` - FAIL

error[E0658]: `&contextra_sync::Arc<SnapshotRegistry>` cannot be used as the type of `self` without the `arbitrary_self_types` feature | error[E0658]: `&contextra_sync::Arc<SnapshotRegistry>` cannot be used as the type of `self` without the `arbitrary_self_types` feature | error[E0658]: `&contextra_sync::Arc<SnapshotRegistry>` cannot be used as the type of `self` without the `arbitrary_self_types` feature (0 ok, lib)

```

##### lib: LOOM_MAX_PREEMPTIONS=2 cargo test --release -p contextra-store --locked --no-fail-fast --features fault-injection,legacy-wal-key --lib -- loom
   Compiling libc v0.2.189
   Compiling getrandom v0.2.17
   Compiling rand_core v0.6.4
   Compiling crypto-common v0.1.7
   Compiling zerocopy-derive v0.8.56
   Compiling zerocopy v0.8.56
   Compiling getrandom v0.3.4
   Compiling digest v0.10.7
   Compiling serde_json v1.0.151
   Compiling parking_lot_core v0.9.12
   Compiling parking_lot v0.12.5
   Compiling ahash v0.8.12
   Compiling sha2 v0.10.9
   Compiling ppv-lite86 v0.2.21
   Compiling cipher v0.4.4
   Compiling contextra-types v0.1.0 (<REPO>/crates/contextra-types)
   Compiling rand_core v0.9.5
   Compiling errno v0.3.14
   Compiling tracing-subscriber v0.3.23
   Compiling signal-hook-registry v1.4.8
   Compiling generator v0.8.9
   Compiling contextra-ports v0.1.0 (<REPO>/crates/contextra-ports)
   Compiling getrandom v0.4.3
   Compiling universal-hash v0.5.1
   Compiling half v2.7.1
   Compiling socket2 v0.6.5
   Compiling mio v1.2.2
   Compiling loom v0.7.2
   Compiling ciborium-ll v0.2.2
   Compiling tempfile v3.27.0
   Compiling polyval v0.6.2
   Compiling tokio v1.54.1
   Compiling zeroize v1.9.0
   Compiling ctr v0.9.2
   Compiling aes v0.8.4
   Compiling rand_chacha v0.3.1
   Compiling hmac v0.12.1
   Compiling aead v0.5.2
   Compiling wait-timeout v0.2.1
   Compiling redb v2.6.3
   Compiling rusty-fork v0.3.1
   Compiling aes-gcm-siv v0.11.1
   Compiling hkdf v0.12.4
   Compiling rand v0.8.8
   Compiling ciborium v0.2.2
   Compiling contextra-sync v0.1.0 (<REPO>/crates/contextra-sync)
   Compiling rand v0.9.5
   Compiling rand_xorshift v0.4.0
   Compiling rand_chacha v0.9.0
   Compiling tinytemplate v1.2.1
   Compiling memmap2 v0.9.11
   Compiling is-terminal v0.4.17
   Compiling oorandom v11.1.5
   Compiling anes v0.1.6
   Compiling unarray v0.1.4
   Compiling proptest v1.11.0
   Compiling criterion v0.5.1
   Compiling contextra-sys v0.1.0 (<REPO>/crates/contextra-sys)
   Compiling contextra-mvcc v0.1.0 (<REPO>/crates/contextra-mvcc)
error[E0658]: `&contextra_sync::Arc<SnapshotRegistry>` cannot be used as the type of `self` without the `arbitrary_self_types` feature
   --> crates/contextra-mvcc/src/snapshot.rs:266:31
    |
266 |     pub fn try_register(self: &Arc<Self>, seq_no: u64) -> Result<SnapshotGuard> {
    |                               ^^^^^^^^^^
    |
    = note: see issue #44874 <https://github.com/rust-lang/rust/issues/44874> for more information
    = help: consider changing to `self`, `&self`, `&mut self`, or a type implementing `Receiver` such as `self: Box<Self>`, `self: Rc<Self>`, or `self: Arc<Self>`

error[E0658]: `&contextra_sync::Arc<SnapshotRegistry>` cannot be used as the type of `self` without the `arbitrary_self_types` feature
   --> crates/contextra-mvcc/src/snapshot.rs:272:34
    |
272 |     pub fn try_register_at(self: &Arc<Self>, seq_no: u64, at_nanos: u64) -> Result<SnapshotGuard> {
    |                                  ^^^^^^^^^^
    |
    = note: see issue #44874 <https://github.com/rust-lang/rust/issues/44874> for more information
    = help: consider changing to `self`, `&self`, `&mut self`, or a type implementing `Receiver` such as `self: Box<Self>`, `self: Rc<Self>`, or `self: Arc<Self>`

error[E0658]: `&contextra_sync::Arc<SnapshotRegistry>` cannot be used as the type of `self` without the `arbitrary_self_types` feature
   --> crates/contextra-mvcc/src/snapshot.rs:278:15
    |
278 |         self: &Arc<Self>,
    |               ^^^^^^^^^^
    |
    = note: see issue #44874 <https://github.com/rust-lang/rust/issues/44874> for more information
    = help: consider changing to `self`, `&self`, `&mut self`, or a type implementing `Receiver` such as `self: Box<Self>`, `self: Rc<Self>`, or `self: Arc<Self>`

error[E0658]: `&contextra_sync::Arc<SnapshotRegistry>` cannot be used as the type of `self` without the `arbitrary_self_types` feature
   --> crates/contextra-mvcc/src/snapshot.rs:308:15
    |
308 |         self: &Arc<Self>,
    |               ^^^^^^^^^^
    |
    = note: see issue #44874 <https://github.com/rust-lang/rust/issues/44874> for more information
    = help: consider changing to `self`, `&self`, `&mut self`, or a type implementing `Receiver` such as `self: Box<Self>`, `self: Rc<Self>`, or `self: Arc<Self>`

error[E0658]: `&contextra_sync::Arc<SnapshotRegistry>` cannot be used as the type of `self` without the `arbitrary_self_types` feature
   --> crates/contextra-mvcc/src/snapshot.rs:333:15
    |
333 |         self: &Arc<Self>,
    |               ^^^^^^^^^^
    |
    = note: see issue #44874 <https://github.com/rust-lang/rust/issues/44874> for more information
    = help: consider changing to `self`, `&self`, `&mut self`, or a type implementing `Receiver` such as `self: Box<Self>`, `self: Rc<Self>`, or `self: Arc<Self>`

error[E0658]: `&contextra_sync::Arc<SnapshotRegistry>` cannot be used as the type of `self` without the `arbitrary_self_types` feature
   --> crates/contextra-mvcc/src/snapshot.rs:376:27
    |
376 |     pub fn register(self: &Arc<Self>, seq_no: u64) -> SnapshotGuard {
    |                           ^^^^^^^^^^
    |
    = note: see issue #44874 <https://github.com/rust-lang/rust/issues/44874> for more information
    = help: consider changing to `self`, `&self`, `&mut self`, or a type implementing `Receiver` such as `self: Box<Self>`, `self: Rc<Self>`, or `self: Arc<Self>`

error[E0658]: `&contextra_sync::Arc<SnapshotRegistry>` cannot be used as the type of `self` without the `arbitrary_self_types` feature
   --> crates/contextra-mvcc/src/snapshot.rs:382:38
    |
382 |     pub fn register_for_tenant(self: &Arc<Self>, tenant: TenantId, seq_no: u64) -> SnapshotGuard {
    |                                      ^^^^^^^^^^
    |
    = note: see issue #44874 <https://github.com/rust-lang/rust/issues/44874> for more information
    = help: consider changing to `self`, `&self`, `&mut self`, or a type implementing `Receiver` such as `self: Box<Self>`, `self: Rc<Self>`, or `self: Arc<Self>`

error[E0658]: `&contextra_sync::Arc<SnapshotRegistry>` cannot be used as the type of `self` without the `arbitrary_self_types` feature
   --> crates/contextra-mvcc/src/snapshot.rs:389:15
    |
389 |         self: &Arc<Self>,
    |               ^^^^^^^^^^
    |
    = note: see issue #44874 <https://github.com/rust-lang/rust/issues/44874> for more information
    = help: consider changing to `self`, `&self`, `&mut self`, or a type implementing `Receiver` such as `self: Box<Self>`, `self: Rc<Self>`, or `self: Arc<Self>`

error[E0658]: `&contextra_sync::Arc<SnapshotRegistry>` cannot be used as the type of `self` without the `arbitrary_self_types` feature
   --> crates/contextra-mvcc/src/snapshot.rs:398:30
    |
398 |     pub fn register_at(self: &Arc<Self>, seq_no: u64, at_nanos: u64) -> SnapshotGuard {
    |                              ^^^^^^^^^^
    |
    = note: see issue #44874 <https://github.com/rust-lang/rust/issues/44874> for more information
    = help: consider changing to `self`, `&self`, `&mut self`, or a type implementing `Receiver` such as `self: Box<Self>`, `self: Rc<Self>`, or `self: Arc<Self>`

error[E0308]: mismatched types
   --> crates/contextra-mvcc/src/snapshot.rs:204:26
    |
204 |         Self::with_clock(Arc::new(SystemClock::new()))
    |         ---------------- ^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `Arc<dyn Clock>`, found `Arc<SystemClock>`
    |         |
    |         arguments to this function are incorrect
    |
    = note: expected struct `contextra_sync::Arc<(dyn Clock + 'static)>`
               found struct `contextra_sync::Arc<SystemClock>`
    = help: `SystemClock` implements `Clock` so you could box the found value and coerce it to the trait object `Box<dyn Clock>`, you will have to change the expected type as well
note: associated function defined here
   --> crates/contextra-mvcc/src/snapshot.rs:208:12
    |
208 |     pub fn with_clock(clock: Arc<dyn Clock>) -> Self {
    |            ^^^^^^^^^^ ---------------------

error[E0308]: mismatched types
   --> crates/contextra-mvcc/src/snapshot.rs:237:26
    |
237 |         Self::with_clock(Arc::new(ClosureClock(time_fn)))
    |         ---------------- ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `Arc<dyn Clock>`, found `Arc<ClosureClock<F>>`
    |         |
    |         arguments to this function are incorrect
    |
    = note: expected struct `contextra_sync::Arc<(dyn Clock + 'static)>`
               found struct `contextra_sync::Arc<SnapshotRegistry::with_time_fn::ClosureClock<F>>`
    = help: `SnapshotRegistry::with_time_fn::ClosureClock<F>` implements `Clock` so you could box the found value and coerce it to the trait object `Box<dyn Clock>`, you will have to change the expected type as well
note: associated function defined here
   --> crates/contextra-mvcc/src/snapshot.rs:208:12
    |
208 |     pub fn with_clock(clock: Arc<dyn Clock>) -> Self {
    |            ^^^^^^^^^^ ---------------------

Some errors have detailed explanations: E0308, E0658.
For more information about an error, try `rustc --explain E0308`.
error: could not compile `contextra-mvcc` (lib) due to 11 previous errors
```

## `loom__testkit` - FAIL

ATTRAPPE: 8 Loom-Tests gruen, pruefen aber nicht den Produktionscode: loom_erasure: importiert keinen Produktionscode (contextra_testkit)

```

##### tests: LOOM_MAX_PREEMPTIONS=2 cargo test --release -p contextra-testkit --locked --no-fail-fast --test loom_erasure
   Compiling tokio v1.54.1
   Compiling is-terminal v0.4.17
   Compiling criterion v0.5.1
   Compiling proptest v1.11.0
   Compiling contextra-testkit v0.1.0 (<REPO>/crates/contextra-testkit)
    Finished `release` profile [optimized] target(s) in 1m 05s
     Running tests/loom_erasure.rs (target/loom/release/deps/loom_erasure-017d429f88a1df41)

running 8 tests
test loom_r1_detects_publish_outside_commit_mutex - should panic ... ok
test loom_ckpt_detects_missing_epoch_comparison - should panic ... ok
test loom_r1_commit_vs_gate_publish ... ok
test loom_r7_detects_relaxed_fence - should panic ... ok
test loom_r4_detects_missing_epoch_recheck - should panic ... ok
test loom_ckpt_rollback_only_with_same_epoch ... ok
test loom_r7_replay_sees_loaded_gate ... ok
test loom_r4_reader_never_returns_gated_document ... ok

test result: ok. 8 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 0.00s

```

## `loom__vector` - FAIL

error[E0308]: mismatched types | error: could not compile `contextra-vector` (lib) due to 1 previous error (0 ok, tests)

```

##### tests: LOOM_MAX_PREEMPTIONS=2 cargo test --release -p contextra-vector --locked --no-fail-fast --features docid-128,experimental-diskann,ports-compat --test loom_quantizer_race_test --test loom_quantizer_test
   Compiling ppv-lite86 v0.2.21
   Compiling futures-util v0.3.34
   Compiling rand_chacha v0.3.1
   Compiling rand v0.8.8
   Compiling contextra-ports v0.1.0 (<REPO>/crates/contextra-ports)
   Compiling contextra-simd v0.1.0 (<REPO>/crates/contextra-simd)
   Compiling rand_chacha v0.9.0
   Compiling zeroize v1.9.0
   Compiling contextra-vector v0.1.0 (<REPO>/crates/contextra-vector)
error[E0308]: mismatched types
   --> crates/contextra-vector/src/diskann/vector_index_impl.rs:184:58
    |
184 |         let deleted_count = crate::casting::u64_to_usize(self.inner.tombstones.read().len())?;
    |                             ---------------------------- ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `u64`, found `usize`
    |                             |
    |                             arguments to this function are incorrect
    |
note: function defined here
   --> crates/contextra-vector/src/casting.rs:23:8
    |
23  | pub fn u64_to_usize(val: u64) -> Result<usize> {
    |        ^^^^^^^^^^^^ --------
help: you can convert a `usize` to a `u64` and panic if the converted value doesn't fit
    |
184 |         let deleted_count = crate::casting::u64_to_usize(self.inner.tombstones.read().len().try_into().unwrap())?;
    |                                                                                            ++++++++++++++++++++

For more information about this error, try `rustc --explain E0308`.
error: could not compile `contextra-vector` (lib) due to 1 previous error
```

## `miri__store__sb` - FAIL

error: aborting due to 1 previous error; 11 warnings emitted | error: test failed, to rerun pass `-p contextra-store --lib` | error: 1 target failed: (0 ok)

```
   = note: `#[warn(deprecated)]` on by default

warning: use of deprecated struct `contextra_ports::ScanTarget`: Ersetzt durch ResolvedScope (WP-02); nach WP-6..8 entfernen
  --> crates/contextra-store/src/scanner/tests.rs:16:32
   |
16 | use contextra_ports::scanner::{ScanTarget, ScanTechnique};
   |                                ^^^^^^^^^^

warning: use of deprecated struct `contextra_ports::ScanTarget`: Ersetzt durch ResolvedScope (WP-02); nach WP-6..8 entfernen
  --> crates/contextra-store/src/scanner/tests.rs:65:18
   |
65 |     let target = ScanTarget::new(format!("t:{}:", tenant_id.inner()), [0xAA; 32]);
   |                  ^^^^^^^^^^

warning: use of deprecated struct `contextra_ports::ScanTarget`: Ersetzt durch ResolvedScope (WP-02); nach WP-6..8 entfernen
   --> crates/contextra-store/src/scanner/tests.rs:207:18
    |
207 |     let target = ScanTarget::new(format!("t:{}:", tenant_id.inner()), [0xBB; 32]);
    |                  ^^^^^^^^^^

warning: use of deprecated struct `contextra_ports::ScanTarget`: Ersetzt durch ResolvedScope (WP-02); nach WP-6..8 entfernen
   --> crates/contextra-store/src/scanner/tests.rs:246:18
    |
246 |     let target = ScanTarget::new(format!("t:{}:", tenant_id.inner()), [0xCC; 32]);
    |                  ^^^^^^^^^^

warning: use of deprecated struct `contextra_ports::ScanTarget`: Ersetzt durch ResolvedScope (WP-02); nach WP-6..8 entfernen
   --> crates/contextra-store/src/scanner/tests.rs:283:26
    |
283 |             let target = ScanTarget::new(format!("t:{}:", tenant_id.inner()), [0xDD; 32]);
    |                          ^^^^^^^^^^

warning: use of deprecated struct `contextra_ports::ScanTarget`: Ersetzt durch ResolvedScope (WP-02); nach WP-6..8 entfernen
   --> crates/contextra-store/src/scanner/tests.rs:317:18
    |
317 |     let target = ScanTarget::new(format!("t:{}:", tenant_id.inner()), [0xEE; 32]);
    |                  ^^^^^^^^^^

warning: use of deprecated struct `contextra_ports::ScanTarget`: Ersetzt durch ResolvedScope (WP-02); nach WP-6..8 entfernen
   --> crates/contextra-store/src/scanner/tests.rs:366:18
    |
366 |     let target = ScanTarget::new("t:99:".to_string(), [0x99; 32]);
    |                  ^^^^^^^^^^

warning: use of deprecated struct `contextra_ports::ScanTarget`: Ersetzt durch ResolvedScope (WP-02); nach WP-6..8 entfernen
   --> crates/contextra-store/src/scanner/tests.rs:408:18
    |
408 |     let target = ScanTarget::new("t:42:".to_string(), [0x42; 32]);
    |                  ^^^^^^^^^^

warning: use of deprecated method `std::sync::atomic::Atomic::<usize>::fetch_update`: renamed to `try_update` for consistency
   --> crates/contextra-store/src/memtable.rs:479:14
    |
479 |             .fetch_update(Ordering::AcqRel, Ordering::Acquire, |v| {
    |              ^^^^^^^^^^^^
    |
help: replace the use of the deprecated method
    |
479 -             .fetch_update(Ordering::AcqRel, Ordering::Acquire, |v| {
479 +             .try_update(Ordering::AcqRel, Ordering::Acquire, |v| {
    |

warning: use of deprecated associated function `contextra_ports::TenantId::new`: Nutze TenantId::try_new() oder TenantId::SYSTEM — new() umgeht INV-TENANT-1 und wird in einer künftigen Version entfernt.
  --> crates/contextra-store/src/scanner/mod.rs:86:40
   |
86 |             contextra_types::TenantId::new(0),
   |                                        ^^^


running 241 tests
test compaction::retention::tests::test_retain_versions_unpinned_floor_max ... ok
test compaction::retention::tests::test_retain_versions_with_pinned_floor ... ok
test compaction::retention::tests::test_tombstone_bit_masking ... ok
test compaction::tests::advanced::test_chain_linkage_tier_grouping ... error: unsupported operation: `fsync` is only supported on file-backed file descriptors
    --> <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/sys/fs/unix.rs:1253:13
     |
1253 |             libc::fsync(fd)
     |             ^^^^^^^^^^^^^^^ unsupported operation occurred here
     |
     = help: this is likely not a bug in the program; it indicates that the program performed an operation that Miri does not support
     = note: this is on thread `compaction::tes`
     = note: stack backtrace:
             0: std::sys::fs::unix::File::fsync::os_fsync
                 at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/sys/fs/unix.rs:1253:13: 1253:28
             1: std::sys::fs::unix::File::fsync::{closure#0}
                 at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/sys/fs/unix.rs:1244:27: 1244:53
             2: std::sys::pal::unix::cvt_r::<i32, {closure@std::sys::fs::unix::File::fsync::{closure#0}}>
                 at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/sys/pal/unix/mod.rs:250:19: 250:22
             3: std::sys::fs::unix::File::fsync
                 at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/sys/fs/unix.rs:1244:9: 1244:56
             4: std::fs::File::sync_all
                 at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/fs.rs:791:9: 791:27
             5: <io_seam::RealFs as contextra_ports::Vfs>::sync_dir
                 at crates/contextra-store/src/io_seam.rs:172:9: 172:21
             6: <std::sync::Arc<dyn contextra_ports::Vfs> as contextra_ports::Vfs>::sync_dir
                 at crates/contextra-ports/src/vfs.rs:426:9: 426:32
             7: sstable::builder::SstableBuilder::finish::{closure#0}
                 at crates/contextra-store/src/sstable/builder.rs:611:25: 611:50
             8: compaction::tests::advanced::test_chain_linkage_tier_grouping::{closure#0}::create_padded_sst::{closure#0}
                 at crates/contextra-store/src/compaction/tests/advanced.rs:863:26: 863:31
             9: compaction::tests::advanced::test_chain_linkage_tier_grouping::{closure#0}
                 at crates/contextra-store/src/compaction/tests/advanced.rs:867:82: 867:87
             10: <std::pin::Pin<&mut dyn std::future::Future<Output = ()>> as std::future::Future>::poll
                 at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/future/future.rs:133:9: 133:61
             11: tokio::runtime::scheduler::current_thread::CoreGuard::<'_>::block_on::<std::pin::Pin<&mut dyn std::future::Future<Output = ()>>>::{closure#0}::{closure#0}::{closure#0}
                 at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/runtime/scheduler/current_thread/mod.rs:830:54: 830:83
             12: tokio::task::coop::with_budget::<std::task::Poll<()>, {closure@tokio::runtime::scheduler::current_thread::CoreGuard<'_>::block_on<std::pin::Pin<&mut dyn std::future::Future<Output = ()>>>::{closure#0}::{closure#0}::{closure#0}}>
                 at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/task/coop/mod.rs:167:5: 167:8
             13: tokio::task::coop::budget::<std::task::Poll<()>, {closure@tokio::runtime::scheduler::current_thread::CoreGuard<'_>::block_on<std::pin::Pin<&mut dyn std::future::Future<Output = ()>>>::{closure#0}::{closure#0}::{closure#0}}>
                 at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/task/coop/mod.rs:133:5: 133:38
             14: tokio::runtime::scheduler::current_thread::CoreGuard::<'_>::block_on::<std::pin::Pin<&mut dyn std::future::Future<Output = ()>>>::{closure#0}::{closure#0}
                 at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/runtime/scheduler/current_thread/mod.rs:830:25: 830:84
             15: tokio::runtime::scheduler::current_thread::Context::enter::<std::task::Poll<()>, {closure@tokio::runtime::scheduler::current_thread::CoreGuard<'_>::block_on<std::pin::Pin<&mut dyn std::future::Future<Output = ()>>>::{closure#0}::{closure#0}}>
                 at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/runtime/scheduler/current_thread/mod.rs:486:19: 486:22
             16: tokio::runtime::scheduler::current_thread::CoreGuard::<'_>::block_on::<std::pin::Pin<&mut dyn std::future::Future<Output = ()>>>::{closure#0}
                 at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/runtime/scheduler/current_thread/mod.rs:829:36: 831:23
             17: tokio::runtime::scheduler::current_thread::CoreGuard::<'_>::enter::<{closure@tokio::runtime::scheduler::current_thread::CoreGuard<'_>::block_on<std::pin::Pin<&mut dyn std::future::Future<Output = ()>>>::{closure#0}}, std::option::Option<()>>::{closure#0}
                 at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/runtime/scheduler/current_thread/mod.rs:906:68: 906:84
             18: tokio::runtime::context::scoped::Scoped::<tokio::runtime::scheduler::Context>::set::<{closure@tokio::runtime::scheduler::current_thread::CoreGuard<'_>::enter<{closure@tokio::runtime::scheduler::current_thread::CoreGuard<'_>::block_on<std::pin::Pin<&mut dyn std::future::Future<Output = ()>>>::{closure#0}}, std::option::Option<()>>::{closure#0}}, (std::boxed::Box<tokio::runtime::scheduler::current_thread::Core>, std::option::Option<()>)>
                 at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/runtime/context/scoped.rs:40:9: 40:12
             19: tokio::runtime::context::set_scheduler::<(std::boxed::Box<tokio::runtime::scheduler::current_thread::Core>, std::option::Option<()>), {closure@tokio::runtime::scheduler::current_thread::CoreGuard<'_>::enter<{closure@tokio::runtime::scheduler::current_thread::CoreGuard<'_>::block_on<std::pin::Pin<&mut dyn std::future::Future<Output = ()>>>::{closure#0}}, std::option::Option<()>>::{closure#0}}>::{closure#0}
                 at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/runtime/context.rs:186:26: 186:47
             20: std::thread::LocalKey::<tokio::runtime::context::Context>::try_with::<{closure@tokio::runtime::context::set_scheduler<(std::boxed::Box<tokio::runtime::scheduler::current_thread::Core>, std::option::Option<()>), {closure@tokio::runtime::scheduler::current_thread::CoreGuard<'_>::enter<{closure@tokio::runtime::scheduler::current_thread::CoreGuard<'_>::block_on<std::pin::Pin<&mut dyn std::future::Future<Output = ()>>>::{closure#0}}, std::option::Option<()>>::{closure#0}}>::{closure#0}}, (std::boxed::Box<tokio::runtime::scheduler::current_thread::Core>, std::option::Option<()>)>
                 at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/local.rs:470:12: 470:27
             21: std::thread::LocalKey::<tokio::runtime::context::Context>::with::<{closure@tokio::runtime::context::set_scheduler<(std::boxed::Box<tokio::runtime::scheduler::current_thread::Core>, std::option::Option<()>), {closure@tokio::runtime::scheduler::current_thread::CoreGuard<'_>::enter<{closure@tokio::runtime::scheduler::current_thread::CoreGuard<'_>::block_on<std::pin::Pin<&mut dyn std::future::Future<Output = ()>>>::{closure#0}}, std::option::Option<()>>::{closure#0}}>::{closure#0}}, (std::boxed::Box<tokio::runtime::scheduler::current_thread::Core>, std::option::Option<()>)>
                 at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/local.rs:434:15: 434:31
             22: tokio::runtime::context::set_scheduler::<(std::boxed::Box<tokio::runtime::scheduler::current_thread::Core>, std::option::Option<()>), {closure@tokio::runtime::scheduler::current_thread::CoreGuard<'_>::enter<{closure@tokio::runtime::scheduler::current_thread::CoreGuard<'_>::block_on<std::pin::Pin<&mut dyn std::future::Future<Output = ()>>>::{closure#0}}, std::option::Option<()>>::{closure#0}}>
                 at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/runtime/context.rs:186:9: 186:48
             23: tokio::runtime::scheduler::current_thread::CoreGuard::<'_>::enter::<{closure@tokio::runtime::scheduler::current_thread::CoreGuard<'_>::block_on<std::pin::Pin<&mut dyn std::future::Future<Output = ()>>>::{closure#0}}, std::option::Option<()>>
                 at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/runtime/scheduler/current_thread/mod.rs:906:27: 906:85
             24: tokio::runtime::scheduler::current_thread::CoreGuard::<'_>::block_on::<std::pin::Pin<&mut dyn std::future::Future<Output = ()>>>
                 at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/runtime/scheduler/current_thread/mod.rs:819:19: 883:11
             25: tokio::runtime::scheduler::current_thread::CurrentThread::block_on::<std::pin::Pin<&mut dyn std::future::Future<Output = ()>>>::{closure#0}
                 at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/runtime/scheduler/current_thread/mod.rs:216:28: 216:49
             26: tokio::runtime::context::runtime::enter_runtime::<{closure@tokio::runtime::scheduler::current_thread::CurrentThread::block_on<std::pin::Pin<&mut dyn std::future::Future<Output = ()>>>::{closure#0}}, ()>
                 at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/runtime/context/runtime.rs:65:16: 65:38
             27: tokio::runtime::scheduler::current_thread::CurrentThread::block_on::<std::pin::Pin<&mut dyn std::future::Future<Output = ()>>>
                 at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/runtime/scheduler/current_thread/mod.rs:204:9: 239:11
             28: tokio::runtime::Runtime::block_on_inner::<std::pin::Pin<&mut dyn std::future::Future<Output = ()>>>
                 at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/runtime/runtime.rs:379:47: 379:88
             29: tokio::runtime::Runtime::block_on::<std::pin::Pin<&mut dyn std::future::Future<Output = ()>>>
                 at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/runtime/runtime.rs:348:13: 348:74
             30: compaction::tests::advanced::test_chain_linkage_tier_grouping
                 at crates/contextra-store/src/compaction/tests/advanced.rs:875:5: 879:7
             31: compaction::tests::advanced::test_chain_linkage_tier_grouping::{closure#0}
                 at crates/contextra-store/src/compaction/tests/advanced.rs:816:44: 816:44
             32: <{closure@crates/contextra-store/src/compaction/tests/advanced.rs:816:7: 880:2} as std::ops::FnOnce<()>>::call_once - shim
                 at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/ops/function.rs:250:5: 250:71
             33: <fn() -> std::result::Result<(), std::string::String> as std::ops::FnOnce<()>>::call_once - shim(fn() -> std::result::Result<(), std::string::String>)
                 at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/ops/function.rs:250:5: 250:71
             34: test::__rust_begin_short_backtrace::<std::result::Result<(), std::string::String>, fn() -> std::result::Result<(), std::string::String>>
                 at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:701:18: 701:21
             35: test::types::RunnableTest::run
                 at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/types.rs:147:40: 147:71
             36: test::run_test_in_process::{closure#0}
                 at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:724:60: 724:79
             37: <std::panic::AssertUnwindSafe<{closure@test::run_test_in_process::{closure#0}}> as std::ops::FnOnce<()>>::call_once
                 at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/panic/unwind_safe.rs:275:9: 275:19
             38: std::panicking::catch_unwind::do_call::<std::panic::AssertUnwindSafe<{closure@test::run_test_in_process::{closure#0}}>, std::result::Result<(), std::string::String>>
                 at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panicking.rs:573:43: 573:46
             39: std::panicking::catch_unwind::<std::result::Result<(), std::string::String>, std::panic::AssertUnwindSafe<{closure@test::run_test_in_process::{closure#0}}>>
                 at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panicking.rs:541:19: 541:77
             40: std::panic::catch_unwind::<std::panic::AssertUnwindSafe<{closure@test::run_test_in_process::{closure#0}}>, std::result::Result<(), std::string::String>>
                 at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panic.rs:359:14: 359:40
             41: test::run_test_in_process
                 at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:724:27: 724:81
             42: test::run_test::{closure#0}
                 at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:645:43: 653:18
             43: test::run_test::{closure#1}
                 at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:675:41: 675:83
             44: std::sys::backtrace::__rust_begin_short_backtrace::<{closure@test::run_test::{closure#1}}, ()>
                 at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/sys/backtrace.rs:166:18: 166:21
             45: std::thread::lifecycle::spawn_unchecked::<'_, {closure@test::run_test::{closure#1}}, ()>::{closure#1}::{closure#0}
                 at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/lifecycle.rs:70:13: 70:67
             46: <std::panic::AssertUnwindSafe<{closure@std::thread::lifecycle::spawn_unchecked<'_, {closure@test::run_test::{closure#1}}, ()>::{closure#1}::{closure#0}}> as std::ops::FnOnce<()>>::call_once
                 at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/panic/unwind_safe.rs:275:9: 275:19
             47: std::panicking::catch_unwind::do_call::<std::panic::AssertUnwindSafe<{closure@std::thread::lifecycle::spawn_unchecked<'_, {closure@test::run_test::{closure#1}}, ()>::{closure#1}::{closure#0}}>, ()>
                 at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panicking.rs:573:43: 573:46
             48: std::panicking::catch_unwind::<(), std::panic::AssertUnwindSafe<{closure@std::thread::lifecycle::spawn_unchecked<'_, {closure@test::run_test::{closure#1}}, ()>::{closure#1}::{closure#0}}>>
                 at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panicking.rs:541:19: 541:77
             49: std::panic::catch_unwind::<std::panic::AssertUnwindSafe<{closure@std::thread::lifecycle::spawn_unchecked<'_, {closure@test::run_test::{closure#1}}, ()>::{closure#1}::{closure#0}}>, ()>
                 at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panic.rs:359:14: 359:40
             50: std::thread::lifecycle::spawn_unchecked::<'_, {closure@test::run_test::{closure#1}}, ()>::{closure#1}
                 at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/lifecycle.rs:68:26: 71:12
             51: <{closure@std::thread::lifecycle::spawn_unchecked<'_, {closure@test::run_test::{closure#1}}, ()>::{closure#1}} as std::ops::FnOnce<()>>::call_once - shim(vtable)
                 at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/ops/function.rs:250:5: 250:71
             52: <std::boxed::Box<dyn std::ops::FnOnce() + std::marker::Send> as std::ops::FnOnce<()>>::call_once
                 at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/alloc/src/boxed.rs:2387:9: 2387:52
             53: std::sys::thread::unix::Thread::new::thread_start
                 at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/sys/thread/unix.rs:127:17: 127:29

error: aborting due to 1 previous error; 11 warnings emitted

error: test failed, to rerun pass `-p contextra-store --lib`

Caused by:
  process didn't exit successfully: `<HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/bin/cargo-miri runner <REPO>/target/miri/miri/x86_64-unknown-linux-gnu/debug/build/contextra-store/198a93f6edf75f52/out/contextra_store-198a93f6edf75f52 --test-threads=1` (exit status: 1)
note: test exited abnormally; to see the full output pass --no-capture to the harness.
error: 1 target failed:
    `-p contextra-store --lib`
```

## `miri__store__tb` - FAIL

error: aborting due to 1 previous error; 11 warnings emitted | error: test failed, to rerun pass `-p contextra-store --lib` | error: 1 target failed: (0 ok)

```

$ MIRIFLAGS='-Zmiri-strict-provenance -Zmiri-tree-borrows -Zmiri-disable-isolation' cargo +nightly miri test -p contextra-store --locked --no-fail-fast --features fault-injection,legacy-wal-key --lib -- --test-threads=1
warning: unused workspace dependency `contextra-mcp`
   --> Cargo.toml:101:1
    |
101 | contextra-mcp   = { path = "crates/contextra-mcp" }
    | ^^^^^^^^^^^^^
    |
    = note: `cargo::unused_workspace_dependencies` is set to `warn` by default
help: consider removing the workspace dependency `contextra-mcp`
warning: unused workspace dependency `itoa`
  --> Cargo.toml:70:1
   |
70 | itoa = "1"
   | ^^^^
   |
help: consider removing the workspace dependency `itoa`
warning: unused workspace dependency `regex`
  --> Cargo.toml:73:1
   |
73 | regex = "1"
   | ^^^^^
   |
help: consider removing the workspace dependency `regex`
warning: workspace (manifest) generated 3 warnings
warning: use of deprecated method `std::sync::atomic::Atomic::<u64>::fetch_update`: renamed to `try_update` for consistency
   --> crates/contextra-crypto/src/crypto.rs:236:14
    |
236 |             .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |val| {
    |              ^^^^^^^^^^^^
    |
    = note: `#[warn(deprecated)]` on by default
help: replace the use of the deprecated method
    |
236 -             .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |val| {
236 +             .try_update(Ordering::Relaxed, Ordering::Relaxed, |val| {
    |

warning: `contextra-crypto` (lib) generated 1 warning (run `cargo fix --lib -p contextra-crypto` to apply 1 suggestion)
    Finished `test` profile [unoptimized] target(s) in 0.16s
     Running unittests src/lib.rs (target/miri/miri/x86_64-unknown-linux-gnu/debug/build/contextra-store/198a93f6edf75f52/out/contextra_store-198a93f6edf75f52)
warning: use of deprecated struct `contextra_ports::ScanTarget`: Ersetzt durch ResolvedScope (WP-02); nach WP-6..8 entfernen
  --> crates/contextra-store/src/scanner/mod.rs:84:39
   |
84 |             contextra_ports::scanner::ScanTarget::new("default", *blake3::hash(key).as_bytes());
   |                                       ^^^^^^^^^^
   |
   = note: `#[warn(deprecated)]` on by default

warning: use of deprecated struct `contextra_ports::ScanTarget`: Ersetzt durch ResolvedScope (WP-02); nach WP-6..8 entfernen
  --> crates/contextra-store/src/scanner/tests.rs:16:32
   |
16 | use contextra_ports::scanner::{ScanTarget, ScanTechnique};
   |                                ^^^^^^^^^^

warning: use of deprecated struct `contextra_ports::ScanTarget`: Ersetzt durch ResolvedScope (WP-02); nach WP-6..8 entfernen
  --> crates/contextra-store/src/scanner/tests.rs:65:18
   |
65 |     let target = ScanTarget::new(format!("t:{}:", tenant_id.inner()), [0xAA; 32]);
   |                  ^^^^^^^^^^

warning: use of deprecated struct `contextra_ports::ScanTarget`: Ersetzt durch ResolvedScope (WP-02); nach WP-6..8 entfernen
   --> crates/contextra-store/src/scanner/tests.rs:207:18
    |
207 |     let target = ScanTarget::new(format!("t:{}:", tenant_id.inner()), [0xBB; 32]);
    |                  ^^^^^^^^^^

warning: use of deprecated struct `contextra_ports::ScanTarget`: Ersetzt durch ResolvedScope (WP-02); nach WP-6..8 entfernen
   --> crates/contextra-store/src/scanner/tests.rs:246:18
    |
246 |     let target = ScanTarget::new(format!("t:{}:", tenant_id.inner()), [0xCC; 32]);
    |                  ^^^^^^^^^^

warning: use of deprecated struct `contextra_ports::ScanTarget`: Ersetzt durch ResolvedScope (WP-02); nach WP-6..8 entfernen
   --> crates/contextra-store/src/scanner/tests.rs:283:26
    |
283 |             let target = ScanTarget::new(format!("t:{}:", tenant_id.inner()), [0xDD; 32]);
    |                          ^^^^^^^^^^

warning: use of deprecated struct `contextra_ports::ScanTarget`: Ersetzt durch ResolvedScope (WP-02); nach WP-6..8 entfernen
   --> crates/contextra-store/src/scanner/tests.rs:317:18
    |
317 |     let target = ScanTarget::new(format!("t:{}:", tenant_id.inner()), [0xEE; 32]);
    |                  ^^^^^^^^^^

warning: use of deprecated struct `contextra_ports::ScanTarget`: Ersetzt durch ResolvedScope (WP-02); nach WP-6..8 entfernen
   --> crates/contextra-store/src/scanner/tests.rs:366:18
    |
366 |     let target = ScanTarget::new("t:99:".to_string(), [0x99; 32]);
    |                  ^^^^^^^^^^

warning: use of deprecated struct `contextra_ports::ScanTarget`: Ersetzt durch ResolvedScope (WP-02); nach WP-6..8 entfernen
   --> crates/contextra-store/src/scanner/tests.rs:408:18
    |
408 |     let target = ScanTarget::new("t:42:".to_string(), [0x42; 32]);
    |                  ^^^^^^^^^^

warning: use of deprecated method `std::sync::atomic::Atomic::<usize>::fetch_update`: renamed to `try_update` for consistency
   --> crates/contextra-store/src/memtable.rs:479:14
    |
479 |             .fetch_update(Ordering::AcqRel, Ordering::Acquire, |v| {
    |              ^^^^^^^^^^^^
    |
help: replace the use of the deprecated method
    |
479 -             .fetch_update(Ordering::AcqRel, Ordering::Acquire, |v| {
479 +             .try_update(Ordering::AcqRel, Ordering::Acquire, |v| {
    |

warning: use of deprecated associated function `contextra_ports::TenantId::new`: Nutze TenantId::try_new() oder TenantId::SYSTEM — new() umgeht INV-TENANT-1 und wird in einer künftigen Version entfernt.
  --> crates/contextra-store/src/scanner/mod.rs:86:40
   |
86 |             contextra_types::TenantId::new(0),
   |                                        ^^^


running 241 tests
test compaction::retention::tests::test_retain_versions_unpinned_floor_max ... ok
test compaction::retention::tests::test_retain_versions_with_pinned_floor ... ok
test compaction::retention::tests::test_tombstone_bit_masking ... ok
test compaction::tests::advanced::test_chain_linkage_tier_grouping ... error: unsupported operation: `fsync` is only supported on file-backed file descriptors
    --> <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/sys/fs/unix.rs:1253:13
     |
1253 |             libc::fsync(fd)
     |             ^^^^^^^^^^^^^^^ unsupported operation occurred here
     |
     = help: this is likely not a bug in the program; it indicates that the program performed an operation that Miri does not support
     = note: this is on thread `compaction::tes`
     = note: stack backtrace:
             0: std::sys::fs::unix::File::fsync::os_fsync
                 at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/sys/fs/unix.rs:1253:13: 1253:28
             1: std::sys::fs::unix::File::fsync::{closure#0}
                 at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/sys/fs/unix.rs:1244:27: 1244:53
             2: std::sys::pal::unix::cvt_r::<i32, {closure@std::sys::fs::unix::File::fsync::{closure#0}}>
                 at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/sys/pal/unix/mod.rs:250:19: 250:22
             3: std::sys::fs::unix::File::fsync
                 at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/sys/fs/unix.rs:1244:9: 1244:56
             4: std::fs::File::sync_all
                 at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/fs.rs:791:9: 791:27
             5: <io_seam::RealFs as contextra_ports::Vfs>::sync_dir
                 at crates/contextra-store/src/io_seam.rs:172:9: 172:21
             6: <std::sync::Arc<dyn contextra_ports::Vfs> as contextra_ports::Vfs>::sync_dir
                 at crates/contextra-ports/src/vfs.rs:426:9: 426:32
             7: sstable::builder::SstableBuilder::finish::{closure#0}
                 at crates/contextra-store/src/sstable/builder.rs:611:25: 611:50
             8: compaction::tests::advanced::test_chain_linkage_tier_grouping::{closure#0}::create_padded_sst::{closure#0}
                 at crates/contextra-store/src/compaction/tests/advanced.rs:863:26: 863:31
             9: compaction::tests::advanced::test_chain_linkage_tier_grouping::{closure#0}
                 at crates/contextra-store/src/compaction/tests/advanced.rs:867:82: 867:87
             10: <std::pin::Pin<&mut dyn std::future::Future<Output = ()>> as std::future::Future>::poll
                 at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/future/future.rs:133:9: 133:61
             11: tokio::runtime::scheduler::current_thread::CoreGuard::<'_>::block_on::<std::pin::Pin<&mut dyn std::future::Future<Output = ()>>>::{closure#0}::{closure#0}::{closure#0}
                 at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/runtime/scheduler/current_thread/mod.rs:830:54: 830:83
             12: tokio::task::coop::with_budget::<std::task::Poll<()>, {closure@tokio::runtime::scheduler::current_thread::CoreGuard<'_>::block_on<std::pin::Pin<&mut dyn std::future::Future<Output = ()>>>::{closure#0}::{closure#0}::{closure#0}}>
                 at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/task/coop/mod.rs:167:5: 167:8
             13: tokio::task::coop::budget::<std::task::Poll<()>, {closure@tokio::runtime::scheduler::current_thread::CoreGuard<'_>::block_on<std::pin::Pin<&mut dyn std::future::Future<Output = ()>>>::{closure#0}::{closure#0}::{closure#0}}>
                 at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/task/coop/mod.rs:133:5: 133:38
             14: tokio::runtime::scheduler::current_thread::CoreGuard::<'_>::block_on::<std::pin::Pin<&mut dyn std::future::Future<Output = ()>>>::{closure#0}::{closure#0}
                 at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/runtime/scheduler/current_thread/mod.rs:830:25: 830:84
             15: tokio::runtime::scheduler::current_thread::Context::enter::<std::task::Poll<()>, {closure@tokio::runtime::scheduler::current_thread::CoreGuard<'_>::block_on<std::pin::Pin<&mut dyn std::future::Future<Output = ()>>>::{closure#0}::{closure#0}}>
                 at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/runtime/scheduler/current_thread/mod.rs:486:19: 486:22
             16: tokio::runtime::scheduler::current_thread::CoreGuard::<'_>::block_on::<std::pin::Pin<&mut dyn std::future::Future<Output = ()>>>::{closure#0}
                 at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/runtime/scheduler/current_thread/mod.rs:829:36: 831:23
             17: tokio::runtime::scheduler::current_thread::CoreGuard::<'_>::enter::<{closure@tokio::runtime::scheduler::current_thread::CoreGuard<'_>::block_on<std::pin::Pin<&mut dyn std::future::Future<Output = ()>>>::{closure#0}}, std::option::Option<()>>::{closure#0}
                 at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/runtime/scheduler/current_thread/mod.rs:906:68: 906:84
             18: tokio::runtime::context::scoped::Scoped::<tokio::runtime::scheduler::Context>::set::<{closure@tokio::runtime::scheduler::current_thread::CoreGuard<'_>::enter<{closure@tokio::runtime::scheduler::current_thread::CoreGuard<'_>::block_on<std::pin::Pin<&mut dyn std::future::Future<Output = ()>>>::{closure#0}}, std::option::Option<()>>::{closure#0}}, (std::boxed::Box<tokio::runtime::scheduler::current_thread::Core>, std::option::Option<()>)>
                 at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/runtime/context/scoped.rs:40:9: 40:12
             19: tokio::runtime::context::set_scheduler::<(std::boxed::Box<tokio::runtime::scheduler::current_thread::Core>, std::option::Option<()>), {closure@tokio::runtime::scheduler::current_thread::CoreGuard<'_>::enter<{closure@tokio::runtime::scheduler::current_thread::CoreGuard<'_>::block_on<std::pin::Pin<&mut dyn std::future::Future<Output = ()>>>::{closure#0}}, std::option::Option<()>>::{closure#0}}>::{closure#0}
                 at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/runtime/context.rs:186:26: 186:47
             20: std::thread::LocalKey::<tokio::runtime::context::Context>::try_with::<{closure@tokio::runtime::context::set_scheduler<(std::boxed::Box<tokio::runtime::scheduler::current_thread::Core>, std::option::Option<()>), {closure@tokio::runtime::scheduler::current_thread::CoreGuard<'_>::enter<{closure@tokio::runtime::scheduler::current_thread::CoreGuard<'_>::block_on<std::pin::Pin<&mut dyn std::future::Future<Output = ()>>>::{closure#0}}, std::option::Option<()>>::{closure#0}}>::{closure#0}}, (std::boxed::Box<tokio::runtime::scheduler::current_thread::Core>, std::option::Option<()>)>
                 at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/local.rs:470:12: 470:27
             21: std::thread::LocalKey::<tokio::runtime::context::Context>::with::<{closure@tokio::runtime::context::set_scheduler<(std::boxed::Box<tokio::runtime::scheduler::current_thread::Core>, std::option::Option<()>), {closure@tokio::runtime::scheduler::current_thread::CoreGuard<'_>::enter<{closure@tokio::runtime::scheduler::current_thread::CoreGuard<'_>::block_on<std::pin::Pin<&mut dyn std::future::Future<Output = ()>>>::{closure#0}}, std::option::Option<()>>::{closure#0}}>::{closure#0}}, (std::boxed::Box<tokio::runtime::scheduler::current_thread::Core>, std::option::Option<()>)>
                 at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/local.rs:434:15: 434:31
             22: tokio::runtime::context::set_scheduler::<(std::boxed::Box<tokio::runtime::scheduler::current_thread::Core>, std::option::Option<()>), {closure@tokio::runtime::scheduler::current_thread::CoreGuard<'_>::enter<{closure@tokio::runtime::scheduler::current_thread::CoreGuard<'_>::block_on<std::pin::Pin<&mut dyn std::future::Future<Output = ()>>>::{closure#0}}, std::option::Option<()>>::{closure#0}}>
                 at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/runtime/context.rs:186:9: 186:48
             23: tokio::runtime::scheduler::current_thread::CoreGuard::<'_>::enter::<{closure@tokio::runtime::scheduler::current_thread::CoreGuard<'_>::block_on<std::pin::Pin<&mut dyn std::future::Future<Output = ()>>>::{closure#0}}, std::option::Option<()>>
                 at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/runtime/scheduler/current_thread/mod.rs:906:27: 906:85
             24: tokio::runtime::scheduler::current_thread::CurrentThread::block_on::<std::pin::Pin<&mut dyn std::future::Future<Output = ()>>>::{closure#0}
                 at <HOME>/.cargo/registry/src/index.crates.io-1949cf8c6b5b557f/tokio-1.54.1/src/runtime/scheduler/current_thread/mod.rs:216:28: 216:49
             25: compaction::tests::advanced::test_chain_linkage_tier_grouping
                 at crates/contextra-store/src/compaction/tests/advanced.rs:875:5: 879:7
             26: compaction::tests::advanced::test_chain_linkage_tier_grouping::{closure#0}
                 at crates/contextra-store/src/compaction/tests/advanced.rs:816:44: 816:44

note: some details are omitted, run with `MIRIFLAGS=-Zmiri-backtrace=full` for a verbose backtrace

error: aborting due to 1 previous error; 11 warnings emitted

error: test failed, to rerun pass `-p contextra-store --lib`

Caused by:
  process didn't exit successfully: `<HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/bin/cargo-miri runner <REPO>/target/miri/miri/x86_64-unknown-linux-gnu/debug/build/contextra-store/198a93f6edf75f52/out/contextra_store-198a93f6edf75f52 --test-threads=1` (exit status: 1)
note: test exited abnormally; to see the full output pass --no-capture to the harness.
error: 1 target failed:
    `-p contextra-store --lib`
```

## `san__asan__store` - FAIL

error[E0599]: no associated function or constant named `legacy_integrity_key_for_test` found for struct `Wal` in the current scope | error[E0599]: no associated function or constant named `legacy_integrity_key_for_test` found for struct `Wal` in the current scope | error[E0599]: no associated function or constant named `legacy_integrity_key_for_test` found for struct `Wal` in the current scope (0 ok) 

```
    |              ^^^^^^^^^^^^
    |
    = note: `#[warn(deprecated)]` on by default
help: replace the use of the deprecated method
    |
236 -             .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |val| {
236 +             .try_update(Ordering::Relaxed, Ordering::Relaxed, |val| {
    |

warning: `contextra-crypto` (lib) generated 1 warning (run `cargo fix --lib -p contextra-crypto` to apply 1 suggestion)
   Compiling ciborium v0.2.2
   Compiling tokio-util v0.7.19
   Compiling rand_chacha v0.9.0
   Compiling tinytemplate v1.2.1
   Compiling proptest v1.11.0
   Compiling criterion v0.5.1
   Compiling contextra-testkit v0.1.0 (<REPO>/crates/contextra-testkit)
   Compiling contextra-store v0.1.0 (<REPO>/crates/contextra-store)
warning: use of deprecated struct `contextra_ports::ScanTarget`: Ersetzt durch ResolvedScope (WP-02); nach WP-6..8 entfernen
  --> crates/contextra-store/src/scanner/mod.rs:84:39
   |
84 |             contextra_ports::scanner::ScanTarget::new("default", *blake3::hash(key).as_bytes());
   |                                       ^^^^^^^^^^
   |
   = note: `#[warn(deprecated)]` on by default

warning: use of deprecated method `std::sync::atomic::Atomic::<usize>::fetch_update`: renamed to `try_update` for consistency
   --> crates/contextra-store/src/memtable.rs:479:14
    |
479 |             .fetch_update(Ordering::AcqRel, Ordering::Acquire, |v| {
    |              ^^^^^^^^^^^^
    |
help: replace the use of the deprecated method
    |
479 -             .fetch_update(Ordering::AcqRel, Ordering::Acquire, |v| {
479 +             .try_update(Ordering::AcqRel, Ordering::Acquire, |v| {
    |

warning: use of deprecated associated function `contextra_ports::TenantId::new`: Nutze TenantId::try_new() oder TenantId::SYSTEM — new() umgeht INV-TENANT-1 und wird in einer künftigen Version entfernt.
  --> crates/contextra-store/src/scanner/mod.rs:86:40
   |
86 |             contextra_types::TenantId::new(0),
   |                                        ^^^

warning: `contextra-store` (lib) generated 3 warnings (run `cargo fix --lib -p contextra-store` to apply 1 suggestion)
warning: use of deprecated struct `contextra_ports::ScanTarget`: Ersetzt durch ResolvedScope (WP-02); nach WP-6..8 entfernen
 --> crates/contextra-store/tests/core/determinism_injection_test.rs:9:46
  |
9 | use contextra_ports::scanner::{LayerScanner, ScanTarget, ScanTechnique};
  |                                              ^^^^^^^^^^
  |
  = note: `#[warn(deprecated)]` on by default

warning: use of deprecated struct `contextra_ports::ScanTarget`: Ersetzt durch ResolvedScope (WP-02); nach WP-6..8 entfernen
   --> crates/contextra-store/tests/core/determinism_injection_test.rs:136:18
    |
136 |     let target = ScanTarget::new("tenant_system", [0x42; 32]);
    |                  ^^^^^^^^^^

warning: use of deprecated struct `contextra_ports::ScanTarget`: Ersetzt durch ResolvedScope (WP-02); nach WP-6..8 entfernen
  --> crates/contextra-store/tests/core/erasure_canary_matrix.rs:14:32
   |
14 | use contextra_ports::scanner::{ScanTarget, ScanTechnique};
   |                                ^^^^^^^^^^

warning: use of deprecated struct `contextra_ports::ScanTarget`: Ersetzt durch ResolvedScope (WP-02); nach WP-6..8 entfernen
   --> crates/contextra-store/tests/core/erasure_canary_matrix.rs:118:18
    |
118 |     let target = ScanTarget::new(format!("t:{}:", tenant.inner()), [id_byte; 32]);
    |                  ^^^^^^^^^^

warning: use of deprecated struct `contextra_ports::ScanTarget`: Ersetzt durch ResolvedScope (WP-02); nach WP-6..8 entfernen
  --> crates/contextra-store/tests/core/erasure_kernel_e2e.rs:12:32
   |
12 | use contextra_ports::scanner::{ScanTarget, ScanTechnique};
   |                                ^^^^^^^^^^

warning: use of deprecated struct `contextra_ports::ScanTarget`: Ersetzt durch ResolvedScope (WP-02); nach WP-6..8 entfernen
   --> crates/contextra-store/tests/core/erasure_kernel_e2e.rs:448:18
    |
448 |     let target = ScanTarget::new(format!("t:{}:", t_victim.inner()), [0xAA; 32]);
    |                  ^^^^^^^^^^

warning: `contextra-store` (test "core") generated 6 warnings
error[E0599]: no associated function or constant named `legacy_integrity_key_for_test` found for struct `Wal` in the current scope
  --> crates/contextra-store/tests/legacy/hmac_legacy_key_migration.rs:25:27
   |
25 |     let legacy_key = Wal::legacy_integrity_key_for_test().expect("legacy key");
   |                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ associated function or constant not found in `Wal`

error[E0599]: no associated function or constant named `legacy_integrity_key_for_test` found for struct `Wal` in the current scope
  --> crates/contextra-store/tests/legacy/hmac_legacy_key_migration.rs:56:27
   |
56 |     let legacy_key = Wal::legacy_integrity_key_for_test().expect("legacy key");
   |                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ associated function or constant not found in `Wal`

error[E0599]: no associated function or constant named `legacy_integrity_key_for_test` found for struct `Wal` in the current scope
   --> crates/contextra-store/tests/legacy/hmac_legacy_key_migration.rs:122:27
    |
122 |     let legacy_key = Wal::legacy_integrity_key_for_test().expect("legacy key");
    |                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ associated function or constant not found in `Wal`

error[E0599]: no associated function or constant named `legacy_integrity_key_for_test` found for struct `Wal` in the current scope
  --> crates/contextra-store/tests/legacy/wal_legacy_key_forced_migration.rs:17:27
   |
17 |     let legacy_key = Wal::legacy_integrity_key_for_test().expect("legacy key");
   |                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ associated function or constant not found in `Wal`

error[E0599]: no associated function or constant named `legacy_integrity_key_for_test` found for struct `Wal` in the current scope
   --> crates/contextra-store/tests/legacy/wal_legacy_key_forced_migration.rs:106:27
    |
106 |     let legacy_key = Wal::legacy_integrity_key_for_test().expect("legacy key");
    |                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ associated function or constant not found in `Wal`

error[E0599]: no associated function or constant named `legacy_integrity_key_for_test` found for struct `Wal` in the current scope
   --> crates/contextra-store/tests/legacy/wal_legacy_key_forced_migration.rs:153:27
    |
153 |     let legacy_key = Wal::legacy_integrity_key_for_test().expect("legacy key");
    |                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ associated function or constant not found in `Wal`

error[E0599]: no associated function or constant named `legacy_integrity_key_for_test` found for struct `Wal` in the current scope
   --> crates/contextra-store/tests/legacy/wal_legacy_key_forced_migration.rs:199:27
    |
199 |     let legacy_key = Wal::legacy_integrity_key_for_test().expect("legacy key");
    |                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ associated function or constant not found in `Wal`

error[E0599]: no associated function or constant named `legacy_integrity_key_for_test` found for struct `Wal` in the current scope
  --> crates/contextra-store/tests/legacy/wal_legacy_key_retirement_marker.rs:21:27
   |
21 |     let legacy_key = Wal::legacy_integrity_key_for_test().expect("legacy key");
   |                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ associated function or constant not found in `Wal`

error[E0599]: no associated function or constant named `legacy_integrity_key_for_test` found for struct `Wal` in the current scope
  --> crates/contextra-store/tests/legacy/wal_legacy_key_retirement_marker.rs:70:27
   |
70 |     let legacy_key = Wal::legacy_integrity_key_for_test().expect("legacy key");
   |                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ associated function or constant not found in `Wal`

error[E0599]: no method named `allow_legacy_fallback_for_test` found for struct `Wal` in the current scope
  --> crates/contextra-store/tests/legacy/wal_legacy_key_retirement_marker.rs:91:18
   |
91 |         !std_wal.allow_legacy_fallback_for_test(),
   |                  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ method not found in `Wal`

error[E0599]: no associated function or constant named `legacy_integrity_key_for_test` found for struct `Wal` in the current scope
   --> crates/contextra-store/tests/legacy/wal_legacy_key_retirement_marker.rs:107:27
    |
107 |     let legacy_key = Wal::legacy_integrity_key_for_test().expect("legacy key");
    |                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ associated function or constant not found in `Wal`

error[E0599]: no associated function or constant named `legacy_integrity_key_for_test` found for struct `Wal` in the current scope
  --> crates/contextra-store/tests/legacy/wal_legacy_key_tests.rs:49:27
   |
49 |     let legacy_key = Wal::legacy_integrity_key_for_test().expect("legacy key");
   |                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ associated function or constant not found in `Wal`

error[E0599]: no associated function or constant named `legacy_integrity_key_for_test` found for struct `Wal` in the current scope
  --> crates/contextra-store/tests/legacy/wal_legacy_key_tests.rs:85:27
   |
85 |     let legacy_key = Wal::legacy_integrity_key_for_test().expect("legacy key");
   |                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ associated function or constant not found in `Wal`

error[E0599]: no associated function or constant named `legacy_integrity_key_for_test` found for struct `Wal` in the current scope
   --> crates/contextra-store/tests/legacy/wal_legacy_key_tests.rs:142:27
    |
142 |     let legacy_key = Wal::legacy_integrity_key_for_test().expect("legacy key");
    |                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ associated function or constant not found in `Wal`

error[E0599]: no associated function or constant named `legacy_integrity_key_for_test` found for struct `Wal` in the current scope
   --> crates/contextra-store/tests/legacy/wal_legacy_key_tests.rs:184:27
    |
184 |     let legacy_key = Wal::legacy_integrity_key_for_test().expect("legacy key");
    |                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ associated function or constant not found in `Wal`

error[E0599]: no method named `legacy_key_used_for_test` found for struct `Wal` in the current scope
   --> crates/contextra-store/tests/legacy/wal_legacy_key_tests.rs:226:18
    |
226 |         !std_wal.legacy_key_used_for_test(),
    |                  ^^^^^^^^^^^^^^^^^^^^^^^^ method not found in `Wal`

error[E0599]: no method named `allow_legacy_fallback_for_test` found for struct `Wal` in the current scope
   --> crates/contextra-store/tests/legacy/wal_legacy_key_tests.rs:230:18
    |
230 |         !std_wal.allow_legacy_fallback_for_test(),
    |                  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ method not found in `Wal`

error[E0599]: no associated function or constant named `legacy_integrity_key_for_test` found for struct `Wal` in the current scope
  --> crates/contextra-store/tests/legacy/wal_legacy_migration_crash.rs:16:27
   |
16 |     let legacy_key = Wal::legacy_integrity_key_for_test().expect("legacy key");
   |                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ associated function or constant not found in `Wal`

error[E0599]: no associated function or constant named `legacy_integrity_key_for_test` found for struct `Wal` in the current scope
   --> crates/contextra-store/tests/legacy/wal_truncation_and_legacy_isolation.rs:161:31
    |
161 |         let legacy_key = Wal::legacy_integrity_key_for_test().expect("legacy key");
    |                               ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ associated function or constant not found in `Wal`

For more information about this error, try `rustc --explain E0599`.
error: could not compile `contextra-store` (test "legacy") due to 19 previous errors
```

## `miri__sys__sb` - FAIL

error: aborting due to 1 previous error | error: test failed, to rerun pass `-p contextra-sys --lib` | error: 1 target failed: (0 ok)

```

$ MIRIFLAGS='-Zmiri-strict-provenance -Zmiri-symbolic-alignment-check -Zmiri-backtrace=full -Zmiri-disable-isolation' cargo +nightly miri test -p contextra-sys --locked --no-fail-fast --lib -- --test-threads=1
warning: unused workspace dependency `contextra-mcp`
   --> Cargo.toml:101:1
    |
101 | contextra-mcp   = { path = "crates/contextra-mcp" }
    | ^^^^^^^^^^^^^
    |
    = note: `cargo::unused_workspace_dependencies` is set to `warn` by default
help: consider removing the workspace dependency `contextra-mcp`
warning: unused workspace dependency `itoa`
  --> Cargo.toml:70:1
   |
70 | itoa = "1"
   | ^^^^
   |
help: consider removing the workspace dependency `itoa`
warning: unused workspace dependency `regex`
  --> Cargo.toml:73:1
   |
73 | regex = "1"
   | ^^^^^
   |
help: consider removing the workspace dependency `regex`
warning: workspace (manifest) generated 3 warnings
   Compiling syn v2.0.119
   Compiling zerocopy-derive v0.8.56
   Compiling zerocopy v0.8.56
   Compiling futures-core v0.3.34
   Compiling getrandom v0.3.4
   Compiling futures-sink v0.3.34
   Compiling serde_json v1.0.151
   Compiling crypto-common v0.1.7
   Compiling futures-util v0.3.34
   Compiling digest v0.10.7
   Compiling sha2 v0.10.9
   Compiling ahash v0.8.12
   Compiling half v2.7.1
   Compiling regex-syntax v0.8.11
   Compiling contextra-types v0.1.0 (<REPO>/crates/contextra-types)
   Compiling regex-automata v0.4.18
   Compiling ciborium-ll v0.2.2
   Compiling futures-channel v0.3.34
   Compiling tracing-attributes v0.1.31
   Compiling futures-io v0.3.34
   Compiling futures v0.3.34
   Compiling tracing v0.1.44
   Compiling ciborium v0.2.2
   Compiling regex v1.13.1
   Compiling contextra-ports v0.1.0 (<REPO>/crates/contextra-ports)
   Compiling tinytemplate v1.2.1
   Compiling tokio v1.54.1
   Compiling criterion v0.5.1
   Compiling contextra-testkit v0.1.0 (<REPO>/crates/contextra-testkit)
   Compiling contextra-sys v0.1.0 (<REPO>/crates/contextra-sys)
    Finished `test` profile [unoptimized] target(s) in 31.10s
     Running unittests src/lib.rs (target/miri/miri/x86_64-unknown-linux-gnu/debug/build/contextra-sys/f7d39eb758a2c97b/out/contextra_sys-f7d39eb758a2c97b)

running 23 tests
test acl_win32::tests::test_set_and_verify_file_acl_owner_only ... ok
test acl_win32::tests::test_set_restrictive_file_acl_nonexistent_file ... ok
test acl_win32::tests::test_verify_file_acl_owner_only_group_executable ... ok
test acl_win32::tests::test_verify_file_acl_owner_only_negative_permissions ... ok
test acl_win32::tests::test_verify_file_acl_owner_only_nonexistent_file ... ok
test acl_win32::tests::test_verify_file_acl_owner_only_other_read ... ok
test durability::tests::test_durable_flush_dir ... error: unsupported operation: `fsync` is only supported on file-backed file descriptors
  --> crates/contextra-sys/src/durability.rs:79:21
   |
79 |                     libc::fsync(fd)
   |                     ^^^^^^^^^^^^^^^ unsupported operation occurred here
   |
   = help: this is likely not a bug in the program; it indicates that the program performed an operation that Miri does not support
   = note: this is on thread `durability::tes`
   = note: stack backtrace:
           0: durability::raw_os_sync_file
               at crates/contextra-sys/src/durability.rs:79:21: 79:36
           1: durability::durable_flush_file
               at crates/contextra-sys/src/durability.rs:163:5: 163:45
           2: durability::durable_flush_dir
               at crates/contextra-sys/src/durability.rs:172:9: 172:39
           3: durability::tests::test_durable_flush_dir
               at crates/contextra-sys/src/durability.rs:360:9: 360:40
           4: durability::tests::test_durable_flush_dir::{closure#0}
               at crates/contextra-sys/src/durability.rs:345:36: 345:48
           5: <{closure@crates/contextra-sys/src/durability.rs:345:5: 365:6} as std::ops::FnOnce<()>>::call_once - shim
               at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/ops/function.rs:250:5: 250:71
           6: <fn() -> std::result::Result<(), std::string::String> as std::ops::FnOnce<()>>::call_once - shim(fn() -> std::result::Result<(), std::string::String>)
               at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/ops/function.rs:250:5: 250:71
           7: test::__rust_begin_short_backtrace::<std::result::Result<(), std::string::String>, fn() -> std::result::Result<(), std::string::String>>
               at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:701:18: 701:21
           8: test::types::RunnableTest::run
               at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/types.rs:147:40: 147:71
           9: test::run_test_in_process::{closure#0}
               at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:724:60: 724:79
           10: <std::panic::AssertUnwindSafe<{closure@test::run_test_in_process::{closure#0}}> as std::ops::FnOnce<()>>::call_once
               at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/panic/unwind_safe.rs:275:9: 275:19
           11: std::panicking::catch_unwind::do_call::<std::panic::AssertUnwindSafe<{closure@test::run_test_in_process::{closure#0}}>, std::result::Result<(), std::string::String>>
               at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panicking.rs:573:43: 573:46
           12: std::panicking::catch_unwind::<std::result::Result<(), std::string::String>, std::panic::AssertUnwindSafe<{closure@test::run_test_in_process::{closure#0}}>>
               at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panicking.rs:541:19: 541:77
           13: std::panic::catch_unwind::<std::panic::AssertUnwindSafe<{closure@test::run_test_in_process::{closure#0}}>, std::result::Result<(), std::string::String>>
               at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panic.rs:359:14: 359:40
           14: test::run_test_in_process
               at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:724:27: 724:81
           15: test::run_test::{closure#0}
               at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:645:43: 653:18
           16: test::run_test::{closure#1}
               at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/test/src/lib.rs:675:41: 675:83
           17: std::sys::backtrace::__rust_begin_short_backtrace::<{closure@test::run_test::{closure#1}}, ()>
               at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/sys/backtrace.rs:166:18: 166:21
           18: std::thread::lifecycle::spawn_unchecked::<'_, {closure@test::run_test::{closure#1}}, ()>::{closure#1}::{closure#0}
               at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/lifecycle.rs:70:13: 70:67
           19: <std::panic::AssertUnwindSafe<{closure@std::thread::lifecycle::spawn_unchecked<'_, {closure@test::run_test::{closure#1}}, ()>::{closure#1}::{closure#0}}> as std::ops::FnOnce<()>>::call_once
               at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/panic/unwind_safe.rs:275:9: 275:19
           20: std::panicking::catch_unwind::do_call::<std::panic::AssertUnwindSafe<{closure@std::thread::lifecycle::spawn_unchecked<'_, {closure@test::run_test::{closure#1}}, ()>::{closure#1}::{closure#0}}>, ()>
               at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panicking.rs:573:43: 573:46
           21: std::panicking::catch_unwind::<(), std::panic::AssertUnwindSafe<{closure@std::thread::lifecycle::spawn_unchecked<'_, {closure@test::run_test::{closure#1}}, ()>::{closure#1}::{closure#0}}>>
               at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panicking.rs:541:19: 541:77
           22: std::panic::catch_unwind::<std::panic::AssertUnwindSafe<{closure@std::thread::lifecycle::spawn_unchecked<'_, {closure@test::run_test::{closure#1}}, ()>::{closure#1}::{closure#0}}>, ()>
               at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/panic.rs:359:14: 359:40
           23: std::thread::lifecycle::spawn_unchecked::<'_, {closure@test::run_test::{closure#1}}, ()>::{closure#1}
               at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/thread/lifecycle.rs:68:26: 71:12
           24: <{closure@std::thread::lifecycle::spawn_unchecked<'_, {closure@test::run_test::{closure#1}}, ()>::{closure#1}} as std::ops::FnOnce<()>>::call_once - shim(vtable)
               at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/core/src/ops/function.rs:250:5: 250:71
           25: <std::boxed::Box<dyn std::ops::FnOnce() + std::marker::Send> as std::ops::FnOnce<()>>::call_once
               at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/alloc/src/boxed.rs:2387:9: 2387:52
           26: std::sys::thread::unix::Thread::new::thread_start
               at <HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/lib/rustlib/src/rust/library/std/src/sys/thread/unix.rs:127:17: 127:29

error: aborting due to 1 previous error

error: test failed, to rerun pass `-p contextra-sys --lib`

Caused by:
  process didn't exit successfully: `<HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/bin/cargo-miri runner <REPO>/target/miri/miri/x86_64-unknown-linux-gnu/debug/build/contextra-sys/f7d39eb758a2c97b/out/contextra_sys-f7d39eb758a2c97b --test-threads=1` (exit status: 1)
note: test exited abnormally; to see the full output pass --no-capture to the harness.
error: 1 target failed:
    `-p contextra-sys --lib`
```

## `miri__sys__tb` - FAIL

error: aborting due to 1 previous error | error: test failed, to rerun pass `-p contextra-sys --lib` | error: 1 target failed: (0 ok)

```

$ MIRIFLAGS='-Zmiri-strict-provenance -Zmiri-tree-borrows -Zmiri-disable-isolation' cargo +nightly miri test -p contextra-sys --locked --no-fail-fast --lib -- --test-threads=1
warning: unused workspace dependency `contextra-mcp`
   --> Cargo.toml:101:1
    |
101 | contextra-mcp   = { path = "crates/contextra-mcp" }
    | ^^^^^^^^^^^^^
    |
    = note: `cargo::unused_workspace_dependencies` is set to `warn` by default
help: consider removing the workspace dependency `contextra-mcp`
warning: unused workspace dependency `itoa`
  --> Cargo.toml:70:1
   |
70 | itoa = "1"
   | ^^^^
   |
help: consider removing the workspace dependency `itoa`
warning: unused workspace dependency `regex`
  --> Cargo.toml:73:1
   |
73 | regex = "1"
   | ^^^^^
   |
help: consider removing the workspace dependency `regex`
warning: workspace (manifest) generated 3 warnings
    Finished `test` profile [unoptimized] target(s) in 0.10s
     Running unittests src/lib.rs (target/miri/miri/x86_64-unknown-linux-gnu/debug/build/contextra-sys/f7d39eb758a2c97b/out/contextra_sys-f7d39eb758a2c97b)

running 23 tests
test acl_win32::tests::test_set_and_verify_file_acl_owner_only ... ok
test acl_win32::tests::test_set_restrictive_file_acl_nonexistent_file ... ok
test acl_win32::tests::test_verify_file_acl_owner_only_group_executable ... ok
test acl_win32::tests::test_verify_file_acl_owner_only_negative_permissions ... ok
test acl_win32::tests::test_verify_file_acl_owner_only_nonexistent_file ... ok
test acl_win32::tests::test_verify_file_acl_owner_only_other_read ... ok
test durability::tests::test_durable_flush_dir ... error: unsupported operation: `fsync` is only supported on file-backed file descriptors
  --> crates/contextra-sys/src/durability.rs:79:21
   |
79 |                     libc::fsync(fd)
   |                     ^^^^^^^^^^^^^^^ unsupported operation occurred here
   |
   = help: this is likely not a bug in the program; it indicates that the program performed an operation that Miri does not support
   = note: this is on thread `durability::tes`
   = note: stack backtrace:
           0: durability::raw_os_sync_file
               at crates/contextra-sys/src/durability.rs:79:21: 79:36
           1: durability::durable_flush_file
               at crates/contextra-sys/src/durability.rs:163:5: 163:45
           2: durability::durable_flush_dir
               at crates/contextra-sys/src/durability.rs:172:9: 172:39
           3: durability::tests::test_durable_flush_dir
               at crates/contextra-sys/src/durability.rs:360:9: 360:40
           4: durability::tests::test_durable_flush_dir::{closure#0}
               at crates/contextra-sys/src/durability.rs:345:36: 345:48

note: some details are omitted, run with `MIRIFLAGS=-Zmiri-backtrace=full` for a verbose backtrace

error: aborting due to 1 previous error

error: test failed, to rerun pass `-p contextra-sys --lib`

Caused by:
  process didn't exit successfully: `<HOME>/.rustup/toolchains/nightly-x86_64-unknown-linux-gnu/bin/cargo-miri runner <REPO>/target/miri/miri/x86_64-unknown-linux-gnu/debug/build/contextra-sys/f7d39eb758a2c97b/out/contextra_sys-f7d39eb758a2c97b --test-threads=1` (exit status: 1)
note: test exited abnormally; to see the full output pass --no-capture to the harness.
error: 1 target failed:
    `-p contextra-sys --lib`
```

## `san__tsan__engine` - FAIL

error: test failed, to rerun pass `-p contextra-engine --test integration` | error: 1 target failed: (244 ok) 

```
test collection::tests::hybrid_search_tests::test_hybrid_search_community_boost_consistency_across_fusion_strategies ... ok
test collection::tests::hybrid_search_tests::test_hybrid_search_fusion_capping_and_resilient_anchors ... ok
test collection::tests::hybrid_search_tests::test_hybrid_search_fusion_strategy_rrf_golden_parity ... ok
test collection::tests::hybrid_search_tests::test_hybrid_search_k_clamping_boundaries ... ok
test collection::tests::hybrid_search_tests::test_hybrid_search_mixed_signal_fusion_strategies ... ok
test collection::kv_lock::tests::test_prop_sorted_unique_shards_properties ... ok
test collection::tests::hybrid_search_tests::test_hybrid_search_score_normalized_constant_scores_fallback_to_rrf ... ok
test collection::tests::hybrid_search_tests::test_hybrid_search_score_normalized_reorders_results ... ok
test collection::tests::hybrid_search_tests::test_hybrid_search_single_fusion_strategy_regression_parity ... ok
test collection::tests::hybrid_search_tests::test_hybrid_search_snapshot_unsupported_strategies ... ok
test collection::tests::hybrid_search_tests::test_hybrid_search_with_query_memory_type_filter ... ok
test collection::tests::hybrid_search_tests::test_hybrid_search_with_strategy_score_normalized_ranking ... ok
test collection::tests::hybrid_search_tests::test_hybrid_search_score_normalized_determinism_100_runs ... ok
test collection::tests::insert_tests::test_insert_typed_episodic_has_decay_metadata ... ok
test collection::tests::insert_tests::test_insert_backward_compatible_has_semantic_default ... ok
test collection::tests::insert_tests::test_insert_typed_working_has_ttl_metadata ... ok
test collection::tests::insert_tests::test_put_kv_if_absent_rollback_failure_returns_conflict_error ... ok
test collection::tests::link_tests::test_link_memories_cycle_prevention_for_all_relations ... ok
test collection::tests::insert_tests::test_insert_with_ttl_and_reap_expired_documents ... ok
test collection::tests::link_tests::test_relate_rollback_semantics_on_storage_commit_failure ... ok
test collection::tests::link_tests::test_relate_rollback_semantics_on_graph_commit_failure ... ok
test collection::tests::link_tests::test_relate_success_visible_in_storage_and_graph ... ok
test collection::tests::misc_tests::test_collection_embedder_async_embed ... ok
test collection::tests::misc_tests::test_apm7_utf8_multibyte_boundary_handling ... ok
test collection::tests::misc_tests::test_collection_mandatory_matrix_empty_inputs ... ok
test collection::tests::misc_tests::test_collection_mandatory_matrix_error_paths ... ok
test collection::tests::misc_tests::test_compute_default_importance_entropy_and_clamping ... ok
test collection::tests::misc_tests::test_collection_mandatory_matrix_happy_path_hand_calculated ... ok
test collection::tests::misc_tests::test_extract_effective_importance_defaults ... ok
test collection::tests::misc_tests::test_extract_text_with_contextual_prefix ... ok
test collection::tests::misc_tests::test_importance_metadata_integration_and_filtering ... ok
test collection::tests::misc_tests::test_importance_score_parser_robust ... ok
test collection::tests::misc_tests::test_doc_id_collision_rejected ... ok
test collection::tests::misc_tests::test_invalid_doc_ids_rejected ... ok
test collection::tests::misc_tests::test_input_guards_boundary_validation ... ok
test collection::tests::read_tests::test_collection_scan_prefix_batches_via_mock_storage ... ok
test collection::tests::misc_tests::test_prop_markdown_chunker_never_panics_on_arbitrary_utf8 ... ok
test collection::tests::read_tests::test_migrate_doc_keys_v1 ... ok
test collection::tests::search_tests::test_checkpoint_unpin_on_search_error_path ... ok
test collection::tests::search_tests::test_community_boost_post_rrf_preserves_non_community_and_reranks ... ok
test collection::tests::search_tests::test_post_rrf_supersedes_displacement_truncation_preserves_k ... ok
test collection::tests::search_tests::test_query_builder_query_config_include_superseded_displacement ... ok
test collection::tests::search_tests::test_search_dimension_mismatch_rejected ... ok
test collection::tests::search_tests::test_search_k_zero_returns_canonical_error_message ... ok
test collection::tests::update_delete_tests::test_expiry_cleanup_deletes_decayed_working_memory ... ok
test collection::tests::update_delete_tests::test_expiry_cleanup_never_deletes_semantic_no_decay ... ok
test collection::tests::update_delete_tests::test_ttl_missing_created_at_does_not_expire ... ok
test collection::tests::update_delete_tests::test_ttl_overflow_does_not_expire ... ok
test collection::crud::tests::test_scan_default_limit_bounds_full_range_scan ... ok
test collection::tests::update_delete_tests::test_ttl_zero_does_not_expire ... ok
test collection::tests::update_delete_tests::test_update_document_importance_persists_model_id_provenance ... ok
test contextra_impl::lifecycle::consolidation_launcher_tests::test_custom_lsm_configuration_passthrough ... ok
test contextra_impl::lifecycle::consolidation_launcher_tests::test_without_consolidation_launcher_initializes_cleanly ... ok
test contextra_impl::lifecycle::consolidation_launcher_tests::test_instance_bound_consolidation_launchers_isolation ... ok
test erasure::api::tests::await_purged_starts_purge_without_coalescing_delay ... ok
test export::tests::test_import_schema_version_mismatch_fails ... ok
test filter::tests::test_extract_memory_type_missing_key_returns_semantic ... ok
test filter::tests::test_filter_in_nin_exists_operators ... ok
test filter::tests::test_filter_type_mismatch_safety ... ok
test filter::tests::test_try_from_all_filter_ops ... ok
test filter::tests::test_try_from_empty_and_or_returns_invalid_input_error ... ok
test orchestration::tests::test_engine_service_container_wiring ... ok
test orchestration::tests::test_typestate_workflow_failure ... ok
test orchestration::tests::test_typestate_workflow_success ... ok
test temporal_filter::tests::test_apply_temporal_validity_filter_at_historical_superseded_chunk ... ok
test temporal_filter::tests::test_bitemporal_and_logic_business_valid_tx_invalid ... ok
test temporal_filter::tests::test_temporal_filter_fail_open_without_metadata ... ok
test temporal_filter::tests::test_temporal_filter_valid_until_in_past_filtered_out ... ok
test temporal_filter::tests::test_validity_window_exact_boundary_semantics ... ok
test transaction::compensating_actions::tests::test_docid_u64_overflow_handling ... ok
test transaction::db_transaction_rollback::tests::test_rollback_docid_overflow_handling ... ok
test transaction::tests::test_commit_intent_arc_serde_kompatibel_mit_vec ... ok
test transaction::tests::test_db_transaction_drop_triggers_cleanup ... ok
test transaction::tests::test_db_transaction_staging_and_commit ... ok
test transaction::tests::test_db_transaction_staging_and_rollback ... ok
test export::tests::test_export_import_roundtrip ... ok
test collection::tests::concurrency_tests::test_concurrent_insert_many_collision_safety ... ok
test collection::query_builder::tests::test_rerank_candidate_pool_size_k10_fetches_100_candidates ... ok
test collection::crud::tests::test_scan_prefix_exceeds_default_limit_returns_error has been running for over 60 seconds
test collection::query_builder::tests::test_pool_clamping_bounds_extreme_k_and_multipliers has been running for over 60 seconds
test collection::query_builder::tests::test_rerank_candidate_pool_max_cap_k100_capped_at_200 has been running for over 60 seconds
test collection::tests::read_tests::test_maintenance_pagination_over_10k_documents has been running for over 60 seconds
test collection::query_builder::tests::test_rerank_candidate_pool_max_cap_k100_capped_at_200 ... ok
test collection::query_builder::tests::test_pool_clamping_bounds_extreme_k_and_multipliers ... ok
test collection::crud::tests::test_scan_prefix_exceeds_default_limit_returns_error ... ok
test collection::tests::read_tests::test_maintenance_pagination_over_10k_documents ... ok

test result: ok. 153 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out; finished in 584.72s

     Running tests/integration.rs (target/tsan/x86_64-unknown-linux-gnu/debug/build/contextra-engine/307cfb0dfd84d702/out/integration-307cfb0dfd84d702)

running 92 tests
test auto_extraction_default_enabled::test_auto_extraction_config_default_value ... ok
test auto_extraction_runtime_mode::test_auto_extraction_enabled_mode_creates_triples ... ok
test auto_extraction_runtime_mode::test_auto_extraction_disabled_mode_creates_no_triples_and_provenance_empty ... ok
test auto_extraction_wiring::test_auto_extraction_low_confidence_ignored ... ok
test auto_extraction_wiring::test_auto_extraction_enabled_creates_edges ... ok
test auto_extraction_wiring::test_auto_extraction_disabled_no_llm_calls ... ok
test auto_extraction_wiring::test_auto_extraction_default_config_creates_edges_in_graph_index ... ok
test auto_extraction_wiring::test_auto_extraction_llm_error_best_effort ... ok
test chunker_hardening_tests::test_crlf_document_span_accuracy ... ok
test chunker_hardening_tests::test_fence_length_4_nested_backticks ... ok
test chunker_hardening_tests::test_setext_headings_h1_and_h2 ... ok
test chunker_hardening_tests::test_tilde_fence_with_ignored_heading ... ok
test chunker_hardening_tests::test_extreme_configs_max_tokens_zero_and_usize_max ... ok
test collection_differential_oracle::test_collection_search_differential_against_oracle ... ok
test collection_differential_oracle::test_tie_breaking_total_order_oracle ... ok
test collection_tenant_isolation_veto_f10::test_veto_f10_doc_id_namespace_isolation ... ok
test collection_tenant_isolation_veto_f10::test_veto_f10_namespace_never_from_search_params ... ok
test chunker_robustness::test_chunker_markdown_utf8_and_boundary_safety ... ok
test decay_and_expiry::test_adaptive_decay_controller_temperature_and_eviction ... ok
test chunker_golden_tests::test_golden_cases_01_to_27 ... ok
test auto_extraction_runtime_mode::test_auto_extraction_profile_switch_affects_only_new_inserts ... ok
test commit_crash_consistency::test_storage_commit_failure_leaves_no_orphaned_index_entries ... ok
test engine_commit_crash_points::test_f19_intent_put_failure_triggers_rollback ... ok
test engine_commit_crash_points::test_f20_pending_intent_written_first ... ok
test commit_crash_consistency::test_crash_after_storage_commit_recovers_indices_from_storage ... ok
test engine_commit_crash_points::test_t06_committed_marker_write_failure_retries ... ok
test crud_error_robustness::test_crud_error_path_robustness_returns_typed_errors ... ok
test engine_recovery_crash_windows::test_crash_after_graph_staging_before_storage_commit ... ok
test engine_recovery_crash_windows::test_crash_after_text_staging_before_intent_write ... ok
test engine_recovery_crash_windows::test_pending_intent_without_storage_commit_cleans_indices ... ok
test chunker_hardening_tests::prop_source_span_matches_unsynthesized_content ... ok
test decay_and_expiry::test_trigger_expiry_cleanup_with_custom_clock ... ok
test auto_triple_extraction::test_auto_triple_extraction_default_config_creates_graph_edges ... ok
test engine_recovery_crash_windows::test_storage_commit_success_committed_marker_failure_recovery ... ok
test decay_and_expiry::test_expiry_reaper_cleans_expired_working_memory ... ok
test hybrid_signal_failure_semantics::test_signal_failure_degrade_policy_delivers_partial_results_with_report ... ok
test filter_metadata_eval::test_filter_metadata_expression_evaluation_and_error_paths ... ok
test hybrid_signal_failure_semantics::test_signal_failure_fail_policy_returns_error ... ok
test hybrid_pathrag_snapshot::test_pathrag_snapshot_isolation ... ok
test hybrid_query_fusion::test_hybrid_query_fusion_signals_ranking_and_k_zero_boundary ... ok
test invariant_isolation::test_mvcc_isolation_uncommitted_writes_invisible ... ok
test export_import_roundtrip::test_export_import_collection_roundtrip_and_schema_validation ... ok
test invariant_tenant_isolation::test_tenant_isolation_cross_tenant_document_and_collection_operations ... ok
test kv_lock_send_and_ordering::test_collection_futures_are_send ... ok
test invariant_tenant_isolation::test_tenant_isolation_via_collection_for_tenant ... ok
test kv_lock_send_and_ordering::test_concurrent_lock_acquisition_deadlock_free ... ok
test invariant_determinism::test_determinism_p28_identical_sequence_produces_bit_identical_output ... ok
test metrics_instrumentation::test_insert_emits_commit_latency_metric ... ok
test metrics_instrumentation::test_default_noop_metrics_sink_runs_without_errors ... ok
test openie_determinism_and_provenance::test_openie_deletion_orphan_simulation ... ok
test metrics_instrumentation::test_repair_emits_rebuild_duration_metric ... ok
test openie_determinism_and_provenance::test_openie_extraction_determinism ... ok
test metrics_instrumentation::test_search_emits_signal_latency_metrics_without_pii ... ok
test multi_index_transaction::test_db_transaction_multi_index_staging_commit_and_rollback ... ok
test openie_determinism_and_provenance::test_openie_edge_provenance_source_doc_id ... ok
test query_builder_scope_acorn::test_acorn_hard_boundary_scoping_returns_only_allowed_doc_ids ... ok
test rule_based_extraction_determinism::test_rule_based_extraction_100_runs_determinism ... ok
test rule_based_extraction_determinism::test_rule_based_extraction_edge_cases ... ok
test invariant_durability::test_durability_after_wal_commit_and_simulated_crash ... ok
test ssi_read_path_coverage::test_non_ssi_storage_engine_startup_behavior ... ok
test query_builder_scope_acorn::test_scope_with_unsupported_index_returns_capability_error ... ok
test query_builder_scope_acorn::test_query_builder_without_scope_preserves_standard_execution ... ok
test rule_based_extraction_determinism::test_rule_based_extraction_provenance_100_percent ... ok
test query_builder_time_travel::test_query_builder_as_of_historical_time_travel_filtering ... ok
test ssi_read_path_coverage::test_ssi_coverage_get_tracked ... ok
test ssi_read_path_coverage::test_ssi_coverage_update_importance ... ok
test ssi_read_path_coverage::test_ssi_coverage_link_memories ... ok
test tenant_index_persistence_reload::test_tenant_drop_collection_invalidates_cache_and_clears_data ... FAILED
test tenant_policy_required::test_tenant_policy_optional_allows_non_tenant_collections ... ok
test tenant_collection_handle_sharing::test_tenant_handles_are_isolated_for_different_tenants ... ok
test tenant_collection_handle_sharing::test_tenant_handles_are_shared_for_same_tenant_and_collection ... ok
test tenant_policy_required::test_tenant_policy_required_denies_non_tenant_collections ... ok
test tx_fault_injection::test_tx_fault_after_hnsw_insert ... ok
test tx_fault_injection::test_tx_fault_after_lsm_write ... ok
test tx_fault_injection::test_tx_fault_after_text_index_update ... ok
test tx_fault_injection::test_tx_fault_double_failure_in_compensation ... ok
test tenant_wrapper_coverage::test_tenant_scoped_storage_full_coverage ... ok
test tx_fault_injection::test_tx_ghost_hit_prevention_after_rollback ... ok
test tx_recovery_and_erasure::test_tx_erasure_across_all_indices ... ok
test tx_recovery_and_erasure::test_tx_idempotency_of_compensation_and_recovery ... ok
test tx_recovery_and_erasure::test_tx_erasure_tombstone_consistency ... ok
test tx_recovery_and_erasure::test_tx_multi_document_rollback ... ok
test tx_recovery_and_erasure::test_tx_no_orphaned_intents_after_commit_and_rollback ... ok
test write_skew_via_engine_api::test_engine_storage_supports_ssi_tracking ... ok
test tenant_index_persistence_reload::test_tenant_index_persistence_and_vector_search_reload ... ok
test tx_recovery_and_erasure::test_tx_tenant_isolation_during_rollback ... ok
test write_skew_via_engine_api::test_write_skew_prevention_via_engine_api ... ok
test tx_fault_injection::test_tx_fault_crash_between_intent_log_and_execution ... ok
test metrics_instrumentation::test_panicking_metrics_sink_does_not_fail_commit ... ok
test write_skew_via_engine_api::prop_concurrent_engine_transactions_serializable ... ok
test hybrid_adaptive_overfetch::test_adaptive_overfetch_stage_progression_reporting ... ok
test hybrid_adaptive_overfetch::test_adaptive_overfetch_1_percent_selectivity has been running for over 60 seconds
test hybrid_adaptive_overfetch::test_adaptive_overfetch_1_percent_selectivity ... ok

failures:

---- tenant_index_persistence_reload::test_tenant_drop_collection_invalidates_cache_and_clears_data stdout ----
Error: Erased


failures:
    tenant_index_persistence_reload::test_tenant_drop_collection_invalidates_cache_and_clears_data

test result: FAILED. 91 passed; 1 failed; 0 ignored; 0 measured; 0 filtered out; finished in 80.57s

error: test failed, to rerun pass `-p contextra-engine --test integration`
error: 1 target failed:
    `-p contextra-engine --test integration`
```

## `san__tsan__store` - FAIL

error[E0599]: no associated function or constant named `legacy_integrity_key_for_test` found for struct `Wal` in the current scope | error[E0599]: no associated function or constant named `legacy_integrity_key_for_test` found for struct `Wal` in the current scope | error[E0599]: no associated function or constant named `legacy_integrity_key_for_test` found for struct `Wal` in the current scope (0 ok) 

```
    = note: `cargo::unused_workspace_dependencies` is set to `warn` by default
help: consider removing the workspace dependency `contextra-mcp`
warning: unused workspace dependency `itoa`
  --> Cargo.toml:70:1
   |
70 | itoa = "1"
   | ^^^^
   |
help: consider removing the workspace dependency `itoa`
warning: unused workspace dependency `regex`
  --> Cargo.toml:73:1
   |
73 | regex = "1"
   | ^^^^^
   |
help: consider removing the workspace dependency `regex`
warning: workspace (manifest) generated 3 warnings
   Compiling zerocopy-derive v0.8.56
   Compiling zerocopy v0.8.56
   Compiling ahash v0.8.12
   Compiling ppv-lite86 v0.2.21
   Compiling contextra-types v0.1.0 (<REPO>/crates/contextra-types)
   Compiling tracing-core v0.1.36
   Compiling tracing v0.1.44
   Compiling contextra-ports v0.1.0 (<REPO>/crates/contextra-ports)
   Compiling zeroize v1.9.0
   Compiling rand_chacha v0.3.1
   Compiling half v2.7.1
   Compiling ciborium-ll v0.2.2
   Compiling aes-gcm-siv v0.11.1
   Compiling rand v0.8.8
   Compiling regex-automata v0.4.18
   Compiling redb v2.6.3
   Compiling contextra-sys v0.1.0 (<REPO>/crates/contextra-sys)
   Compiling contextra-mvcc v0.1.0 (<REPO>/crates/contextra-mvcc)
   Compiling regex v1.13.1
   Compiling contextra-crypto v0.1.0 (<REPO>/crates/contextra-crypto)
warning: use of deprecated method `std::sync::atomic::Atomic::<u64>::fetch_update`: renamed to `try_update` for consistency
   --> crates/contextra-crypto/src/crypto.rs:236:14
    |
236 |             .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |val| {
    |              ^^^^^^^^^^^^
    |
    = note: `#[warn(deprecated)]` on by default
help: replace the use of the deprecated method
    |
236 -             .fetch_update(Ordering::Relaxed, Ordering::Relaxed, |val| {
236 +             .try_update(Ordering::Relaxed, Ordering::Relaxed, |val| {
    |

warning: `contextra-crypto` (lib) generated 1 warning (run `cargo fix --lib -p contextra-crypto` to apply 1 suggestion)
   Compiling ciborium v0.2.2
   Compiling rand_chacha v0.9.0
   Compiling proptest v1.11.0
   Compiling criterion v0.5.1
   Compiling contextra-testkit v0.1.0 (<REPO>/crates/contextra-testkit)
   Compiling contextra-store v0.1.0 (<REPO>/crates/contextra-store)
warning: use of deprecated struct `contextra_ports::ScanTarget`: Ersetzt durch ResolvedScope (WP-02); nach WP-6..8 entfernen
  --> crates/contextra-store/src/scanner/mod.rs:84:39
   |
84 |             contextra_ports::scanner::ScanTarget::new("default", *blake3::hash(key).as_bytes());
   |                                       ^^^^^^^^^^
   |
   = note: `#[warn(deprecated)]` on by default

warning: use of deprecated method `std::sync::atomic::Atomic::<usize>::fetch_update`: renamed to `try_update` for consistency
   --> crates/contextra-store/src/memtable.rs:479:14
    |
479 |             .fetch_update(Ordering::AcqRel, Ordering::Acquire, |v| {
    |              ^^^^^^^^^^^^
    |
help: replace the use of the deprecated method
    |
479 -             .fetch_update(Ordering::AcqRel, Ordering::Acquire, |v| {
479 +             .try_update(Ordering::AcqRel, Ordering::Acquire, |v| {
    |

warning: use of deprecated associated function `contextra_ports::TenantId::new`: Nutze TenantId::try_new() oder TenantId::SYSTEM — new() umgeht INV-TENANT-1 und wird in einer künftigen Version entfernt.
  --> crates/contextra-store/src/scanner/mod.rs:86:40
   |
86 |             contextra_types::TenantId::new(0),
   |                                        ^^^

warning: `contextra-store` (lib) generated 3 warnings (run `cargo fix --lib -p contextra-store` to apply 1 suggestion)
error[E0599]: no associated function or constant named `legacy_integrity_key_for_test` found for struct `Wal` in the current scope
  --> crates/contextra-store/tests/legacy/hmac_legacy_key_migration.rs:25:27
   |
25 |     let legacy_key = Wal::legacy_integrity_key_for_test().expect("legacy key");
   |                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ associated function or constant not found in `Wal`

error[E0599]: no associated function or constant named `legacy_integrity_key_for_test` found for struct `Wal` in the current scope
  --> crates/contextra-store/tests/legacy/hmac_legacy_key_migration.rs:56:27
   |
56 |     let legacy_key = Wal::legacy_integrity_key_for_test().expect("legacy key");
   |                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ associated function or constant not found in `Wal`

error[E0599]: no associated function or constant named `legacy_integrity_key_for_test` found for struct `Wal` in the current scope
   --> crates/contextra-store/tests/legacy/hmac_legacy_key_migration.rs:122:27
    |
122 |     let legacy_key = Wal::legacy_integrity_key_for_test().expect("legacy key");
    |                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ associated function or constant not found in `Wal`

error[E0599]: no associated function or constant named `legacy_integrity_key_for_test` found for struct `Wal` in the current scope
  --> crates/contextra-store/tests/legacy/wal_legacy_key_forced_migration.rs:17:27
   |
17 |     let legacy_key = Wal::legacy_integrity_key_for_test().expect("legacy key");
   |                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ associated function or constant not found in `Wal`

error[E0599]: no associated function or constant named `legacy_integrity_key_for_test` found for struct `Wal` in the current scope
   --> crates/contextra-store/tests/legacy/wal_legacy_key_forced_migration.rs:106:27
    |
106 |     let legacy_key = Wal::legacy_integrity_key_for_test().expect("legacy key");
    |                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ associated function or constant not found in `Wal`

error[E0599]: no associated function or constant named `legacy_integrity_key_for_test` found for struct `Wal` in the current scope
   --> crates/contextra-store/tests/legacy/wal_legacy_key_forced_migration.rs:153:27
    |
153 |     let legacy_key = Wal::legacy_integrity_key_for_test().expect("legacy key");
    |                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ associated function or constant not found in `Wal`

error[E0599]: no associated function or constant named `legacy_integrity_key_for_test` found for struct `Wal` in the current scope
   --> crates/contextra-store/tests/legacy/wal_legacy_key_forced_migration.rs:199:27
    |
199 |     let legacy_key = Wal::legacy_integrity_key_for_test().expect("legacy key");
    |                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ associated function or constant not found in `Wal`

error[E0599]: no associated function or constant named `legacy_integrity_key_for_test` found for struct `Wal` in the current scope
  --> crates/contextra-store/tests/legacy/wal_legacy_key_retirement_marker.rs:21:27
   |
21 |     let legacy_key = Wal::legacy_integrity_key_for_test().expect("legacy key");
   |                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ associated function or constant not found in `Wal`

error[E0599]: no associated function or constant named `legacy_integrity_key_for_test` found for struct `Wal` in the current scope
  --> crates/contextra-store/tests/legacy/wal_legacy_key_retirement_marker.rs:70:27
   |
70 |     let legacy_key = Wal::legacy_integrity_key_for_test().expect("legacy key");
   |                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ associated function or constant not found in `Wal`

error[E0599]: no method named `allow_legacy_fallback_for_test` found for struct `Wal` in the current scope
  --> crates/contextra-store/tests/legacy/wal_legacy_key_retirement_marker.rs:91:18
   |
91 |         !std_wal.allow_legacy_fallback_for_test(),
   |                  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ method not found in `Wal`

error[E0599]: no associated function or constant named `legacy_integrity_key_for_test` found for struct `Wal` in the current scope
   --> crates/contextra-store/tests/legacy/wal_legacy_key_retirement_marker.rs:107:27
    |
107 |     let legacy_key = Wal::legacy_integrity_key_for_test().expect("legacy key");
    |                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ associated function or constant not found in `Wal`

error[E0599]: no associated function or constant named `legacy_integrity_key_for_test` found for struct `Wal` in the current scope
  --> crates/contextra-store/tests/legacy/wal_legacy_key_tests.rs:49:27
   |
49 |     let legacy_key = Wal::legacy_integrity_key_for_test().expect("legacy key");
   |                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ associated function or constant not found in `Wal`

error[E0599]: no associated function or constant named `legacy_integrity_key_for_test` found for struct `Wal` in the current scope
  --> crates/contextra-store/tests/legacy/wal_legacy_key_tests.rs:85:27
   |
85 |     let legacy_key = Wal::legacy_integrity_key_for_test().expect("legacy key");
   |                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ associated function or constant not found in `Wal`

error[E0599]: no associated function or constant named `legacy_integrity_key_for_test` found for struct `Wal` in the current scope
   --> crates/contextra-store/tests/legacy/wal_legacy_key_tests.rs:142:27
    |
142 |     let legacy_key = Wal::legacy_integrity_key_for_test().expect("legacy key");
    |                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ associated function or constant not found in `Wal`

error[E0599]: no associated function or constant named `legacy_integrity_key_for_test` found for struct `Wal` in the current scope
   --> crates/contextra-store/tests/legacy/wal_legacy_key_tests.rs:184:27
    |
184 |     let legacy_key = Wal::legacy_integrity_key_for_test().expect("legacy key");
    |                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ associated function or constant not found in `Wal`

error[E0599]: no method named `legacy_key_used_for_test` found for struct `Wal` in the current scope
   --> crates/contextra-store/tests/legacy/wal_legacy_key_tests.rs:226:18
    |
226 |         !std_wal.legacy_key_used_for_test(),
    |                  ^^^^^^^^^^^^^^^^^^^^^^^^ method not found in `Wal`

error[E0599]: no method named `allow_legacy_fallback_for_test` found for struct `Wal` in the current scope
   --> crates/contextra-store/tests/legacy/wal_legacy_key_tests.rs:230:18
    |
230 |         !std_wal.allow_legacy_fallback_for_test(),
    |                  ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ method not found in `Wal`

error[E0599]: no associated function or constant named `legacy_integrity_key_for_test` found for struct `Wal` in the current scope
  --> crates/contextra-store/tests/legacy/wal_legacy_migration_crash.rs:16:27
   |
16 |     let legacy_key = Wal::legacy_integrity_key_for_test().expect("legacy key");
   |                           ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ associated function or constant not found in `Wal`

error[E0599]: no associated function or constant named `legacy_integrity_key_for_test` found for struct `Wal` in the current scope
   --> crates/contextra-store/tests/legacy/wal_truncation_and_legacy_isolation.rs:161:31
    |
161 |         let legacy_key = Wal::legacy_integrity_key_for_test().expect("legacy key");
    |                               ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ associated function or constant not found in `Wal`

For more information about this error, try `rustc --explain E0599`.
error: could not compile `contextra-store` (test "legacy") due to 19 previous errors
```

## `san__tsan__vector` - FAIL

error[E0308]: mismatched types | error: could not compile `contextra-vector` (lib) due to 1 previous error (0 ok) 

```
$ RUSTFLAGS='-Zsanitizer=thread' cargo +nightly test -p contextra-vector --locked --no-fail-fast --target x86_64-unknown-linux-gnu -Zbuild-std --features docid-128,experimental-diskann,ports-compat --lib --test diskann_corruption_fallback_test --test diskann_fault_injection_test --test diskann_recall_test --test docid_128_hnsw --test integration --test loom_quantizer_race_test --test loom_quantizer_test --test mmap_toctou_test --test quantize_persistence_audit --test recall_audit
warning: unused workspace dependency `contextra-mcp`
   --> Cargo.toml:101:1
    |
101 | contextra-mcp   = { path = "crates/contextra-mcp" }
    | ^^^^^^^^^^^^^
    |
    = note: `cargo::unused_workspace_dependencies` is set to `warn` by default
help: consider removing the workspace dependency `contextra-mcp`
warning: unused workspace dependency `itoa`
  --> Cargo.toml:70:1
   |
70 | itoa = "1"
   | ^^^^
   |
help: consider removing the workspace dependency `itoa`
warning: unused workspace dependency `regex`
  --> Cargo.toml:73:1
   |
73 | regex = "1"
   | ^^^^^
   |
help: consider removing the workspace dependency `regex`
warning: workspace (manifest) generated 3 warnings
   Compiling ppv-lite86 v0.2.21
   Compiling futures-util v0.3.34
   Compiling rand_chacha v0.3.1
   Compiling rand v0.8.8
   Compiling contextra-ports v0.1.0 (<REPO>/crates/contextra-ports)
   Compiling rand_chacha v0.9.0
   Compiling zeroize v1.9.0
   Compiling criterion v0.5.1
   Compiling proptest v1.11.0
   Compiling contextra-vector v0.1.0 (<REPO>/crates/contextra-vector)
error[E0308]: mismatched types
   --> crates/contextra-vector/src/diskann/vector_index_impl.rs:184:58
    |
184 |         let deleted_count = crate::casting::u64_to_usize(self.inner.tombstones.read().len())?;
    |                             ---------------------------- ^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^^ expected `u64`, found `usize`
    |                             |
    |                             arguments to this function are incorrect
    |
note: function defined here
   --> crates/contextra-vector/src/casting.rs:23:8
    |
 23 | pub fn u64_to_usize(val: u64) -> Result<usize> {
    |        ^^^^^^^^^^^^ --------
help: you can convert a `usize` to a `u64` and panic if the converted value doesn't fit
    |
184 |         let deleted_count = crate::casting::u64_to_usize(self.inner.tombstones.read().len().try_into().unwrap())?;
    |                                                                                            ++++++++++++++++++++

For more information about this error, try `rustc --explain E0308`.
error: could not compile `contextra-vector` (lib) due to 1 previous error
```

## `fuzz__crypto__wal_hmac_chain_verify_fuzz` - FAIL

error: failed to parse manifest at `<REPO>/crates/contextra-crypto/fuzz/Cargo.toml`

```
$ cargo +nightly fuzz run wal_hmac_chain_verify_fuzz -- -max_total_time=45
# cwd=<REPO>/crates/contextra-crypto wiederholungen=1 timeout=1845s speicherlimit=4.5GiB TMPDIR=<REPO>/evidence/bench-20261202T011303Z-b792f7f32/tmp

error: failed to parse manifest at `<REPO>/crates/contextra-crypto/fuzz/Cargo.toml`

Caused by:
  error inheriting `lints` from workspace root manifest's `workspace.lints`

Caused by:
  `workspace.lints` was not defined
Error: failed to build fuzz script: ASAN_OPTIONS="detect_odr_violation=0" RUSTFLAGS=" -Cpasses=sancov-module -Cllvm-args=-sanitizer-coverage-level=4 -Cllvm-args=-sanitizer-coverage-inline-8bit-counters -Cllvm-args=-sanitizer-coverage-pc-table -Cllvm-args=-sanitizer-coverage-trace-compares --cfg fuzzing -Cllvm-args=-simplifycfg-branch-fold-threshold=0 -Zsanitizer=address -Cllvm-args=-sanitizer-coverage-stack-depth -Cdebug-assertions -Ccodegen-units=1" "cargo" "build" "--manifest-path" "<REPO>/crates/contextra-crypto/fuzz/Cargo.toml" "--target" "x86_64-unknown-linux-gnu" "--release" "--config" "profile.release.debug=\"line-tables-only\"" "--bin" "wal_hmac_chain_verify_fuzz"

Stack backtrace:
   0: <anyhow::Error>::msg::<alloc::string::String>
   1: <cargo_fuzz::project::FuzzProject>::exec_build
   2: <cargo_fuzz::project::FuzzProject>::exec_fuzz
   3: cargo_fuzz::main
   4: std::sys::backtrace::__rust_begin_short_backtrace::<fn() -> core::result::Result<(), anyhow::Error>, core::result::Result<(), anyhow::Error>>
   5: std::rt::lang_start::<core::result::Result<(), anyhow::Error>>::{closure#0}
   6: std::rt::lang_start_internal
   7: main
   8: <unknown>
   9: __libc_start_main
  10: _start
```

## `fuzz__mcp__fuzz_jsonrpc_parsing` - FAIL

error: failed to parse manifest at `<REPO>/crates/contextra-mcp/fuzz/Cargo.toml`

```
$ cargo +nightly fuzz run fuzz_jsonrpc_parsing -- -max_total_time=45
# cwd=<REPO>/crates/contextra-mcp wiederholungen=1 timeout=1845s speicherlimit=4.5GiB TMPDIR=<REPO>/evidence/bench-20261202T011303Z-b792f7f32/tmp

error: failed to parse manifest at `<REPO>/crates/contextra-mcp/fuzz/Cargo.toml`

Caused by:
  error inheriting `lints` from workspace root manifest's `workspace.lints`

Caused by:
  `workspace.lints` was not defined
Error: failed to build fuzz script: ASAN_OPTIONS="detect_odr_violation=0" RUSTFLAGS=" -Cpasses=sancov-module -Cllvm-args=-sanitizer-coverage-level=4 -Cllvm-args=-sanitizer-coverage-inline-8bit-counters -Cllvm-args=-sanitizer-coverage-pc-table -Cllvm-args=-sanitizer-coverage-trace-compares --cfg fuzzing -Cllvm-args=-simplifycfg-branch-fold-threshold=0 -Zsanitizer=address -Cllvm-args=-sanitizer-coverage-stack-depth -Cdebug-assertions -Ccodegen-units=1" "cargo" "build" "--manifest-path" "<REPO>/crates/contextra-mcp/fuzz/Cargo.toml" "--target" "x86_64-unknown-linux-gnu" "--release" "--config" "profile.release.debug=\"line-tables-only\"" "--bin" "fuzz_jsonrpc_parsing"

Stack backtrace:
   0: <anyhow::Error>::msg::<alloc::string::String>
   1: <cargo_fuzz::project::FuzzProject>::exec_build
   2: <cargo_fuzz::project::FuzzProject>::exec_fuzz
   3: cargo_fuzz::main
   4: std::sys::backtrace::__rust_begin_short_backtrace::<fn() -> core::result::Result<(), anyhow::Error>, core::result::Result<(), anyhow::Error>>
   5: std::rt::lang_start::<core::result::Result<(), anyhow::Error>>::{closure#0}
   6: std::rt::lang_start_internal
   7: main
   8: <unknown>
   9: __libc_start_main
  10: _start
```

## `fuzz__mcp__fuzz_prompt_injection_guard` - FAIL

error: failed to parse manifest at `<REPO>/crates/contextra-mcp/fuzz/Cargo.toml`

```
$ cargo +nightly fuzz run fuzz_prompt_injection_guard -- -max_total_time=45
# cwd=<REPO>/crates/contextra-mcp wiederholungen=1 timeout=1845s speicherlimit=4.5GiB TMPDIR=<REPO>/evidence/bench-20261202T011303Z-b792f7f32/tmp

error: failed to parse manifest at `<REPO>/crates/contextra-mcp/fuzz/Cargo.toml`

Caused by:
  error inheriting `lints` from workspace root manifest's `workspace.lints`

Caused by:
  `workspace.lints` was not defined
Error: failed to build fuzz script: ASAN_OPTIONS="detect_odr_violation=0" RUSTFLAGS=" -Cpasses=sancov-module -Cllvm-args=-sanitizer-coverage-level=4 -Cllvm-args=-sanitizer-coverage-inline-8bit-counters -Cllvm-args=-sanitizer-coverage-pc-table -Cllvm-args=-sanitizer-coverage-trace-compares --cfg fuzzing -Cllvm-args=-simplifycfg-branch-fold-threshold=0 -Zsanitizer=address -Cllvm-args=-sanitizer-coverage-stack-depth -Cdebug-assertions -Ccodegen-units=1" "cargo" "build" "--manifest-path" "<REPO>/crates/contextra-mcp/fuzz/Cargo.toml" "--target" "x86_64-unknown-linux-gnu" "--release" "--config" "profile.release.debug=\"line-tables-only\"" "--bin" "fuzz_prompt_injection_guard"

Stack backtrace:
   0: <anyhow::Error>::msg::<alloc::string::String>
   1: <cargo_fuzz::project::FuzzProject>::exec_build
   2: <cargo_fuzz::project::FuzzProject>::exec_fuzz
   3: cargo_fuzz::main
   4: std::sys::backtrace::__rust_begin_short_backtrace::<fn() -> core::result::Result<(), anyhow::Error>, core::result::Result<(), anyhow::Error>>
   5: std::rt::lang_start::<core::result::Result<(), anyhow::Error>>::{closure#0}
   6: std::rt::lang_start_internal
   7: main
   8: <unknown>
   9: __libc_start_main
  10: _start
```

## `fuzz__text__fuzz_bm25_tokenize` - FAIL

error: failed to parse manifest at `<REPO>/crates/contextra-text/fuzz/Cargo.toml`

```
$ cargo +nightly fuzz run fuzz_bm25_tokenize -- -max_total_time=45
# cwd=<REPO>/crates/contextra-text wiederholungen=1 timeout=1845s speicherlimit=4.5GiB TMPDIR=<REPO>/evidence/bench-20261202T011303Z-b792f7f32/tmp

error: failed to parse manifest at `<REPO>/crates/contextra-text/fuzz/Cargo.toml`

Caused by:
  error inheriting `lints` from workspace root manifest's `workspace.lints`

Caused by:
  `workspace.lints` was not defined
Error: failed to build fuzz script: ASAN_OPTIONS="detect_odr_violation=0" RUSTFLAGS=" -Cpasses=sancov-module -Cllvm-args=-sanitizer-coverage-level=4 -Cllvm-args=-sanitizer-coverage-inline-8bit-counters -Cllvm-args=-sanitizer-coverage-pc-table -Cllvm-args=-sanitizer-coverage-trace-compares --cfg fuzzing -Cllvm-args=-simplifycfg-branch-fold-threshold=0 -Zsanitizer=address -Cllvm-args=-sanitizer-coverage-stack-depth -Cdebug-assertions -Ccodegen-units=1" "cargo" "build" "--manifest-path" "<REPO>/crates/contextra-text/fuzz/Cargo.toml" "--target" "x86_64-unknown-linux-gnu" "--release" "--config" "profile.release.debug=\"line-tables-only\"" "--bin" "fuzz_bm25_tokenize"

Stack backtrace:
   0: <anyhow::Error>::msg::<alloc::string::String>
   1: <cargo_fuzz::project::FuzzProject>::exec_build
   2: <cargo_fuzz::project::FuzzProject>::exec_fuzz
   3: cargo_fuzz::main
   4: std::sys::backtrace::__rust_begin_short_backtrace::<fn() -> core::result::Result<(), anyhow::Error>, core::result::Result<(), anyhow::Error>>
   5: std::rt::lang_start::<core::result::Result<(), anyhow::Error>>::{closure#0}
   6: std::rt::lang_start_internal
   7: main
   8: <unknown>
   9: __libc_start_main
  10: _start
```

## `fuzz__text__fuzz_tokenizer_smoke` - FAIL

error: failed to parse manifest at `<REPO>/crates/contextra-text/fuzz/Cargo.toml`

```
$ cargo +nightly fuzz run fuzz_tokenizer_smoke -- -max_total_time=45
# cwd=<REPO>/crates/contextra-text wiederholungen=1 timeout=1845s speicherlimit=4.5GiB TMPDIR=<REPO>/evidence/bench-20261202T011303Z-b792f7f32/tmp

error: failed to parse manifest at `<REPO>/crates/contextra-text/fuzz/Cargo.toml`

Caused by:
  error inheriting `lints` from workspace root manifest's `workspace.lints`

Caused by:
  `workspace.lints` was not defined
Error: failed to build fuzz script: ASAN_OPTIONS="detect_odr_violation=0" RUSTFLAGS=" -Cpasses=sancov-module -Cllvm-args=-sanitizer-coverage-level=4 -Cllvm-args=-sanitizer-coverage-inline-8bit-counters -Cllvm-args=-sanitizer-coverage-pc-table -Cllvm-args=-sanitizer-coverage-trace-compares --cfg fuzzing -Cllvm-args=-simplifycfg-branch-fold-threshold=0 -Zsanitizer=address -Cllvm-args=-sanitizer-coverage-stack-depth -Cdebug-assertions -Ccodegen-units=1" "cargo" "build" "--manifest-path" "<REPO>/crates/contextra-text/fuzz/Cargo.toml" "--target" "x86_64-unknown-linux-gnu" "--release" "--config" "profile.release.debug=\"line-tables-only\"" "--bin" "fuzz_tokenizer_smoke"

Stack backtrace:
   0: <anyhow::Error>::msg::<alloc::string::String>
   1: <cargo_fuzz::project::FuzzProject>::exec_build
   2: <cargo_fuzz::project::FuzzProject>::exec_fuzz
   3: cargo_fuzz::main
   4: std::sys::backtrace::__rust_begin_short_backtrace::<fn() -> core::result::Result<(), anyhow::Error>, core::result::Result<(), anyhow::Error>>
   5: std::rt::lang_start::<core::result::Result<(), anyhow::Error>>::{closure#0}
   6: std::rt::lang_start_internal
   7: main
   8: <unknown>
   9: __libc_start_main
  10: _start
```

## `fuzz__vector__fuzz_hnsw_persistence` - FAIL

error: failed to parse manifest at `<REPO>/crates/contextra-vector/fuzz/Cargo.toml`

```
$ cargo +nightly fuzz run fuzz_hnsw_persistence -- -max_total_time=45
# cwd=<REPO>/crates/contextra-vector wiederholungen=1 timeout=1845s speicherlimit=4.5GiB TMPDIR=<REPO>/evidence/bench-20261202T011303Z-b792f7f32/tmp

error: failed to parse manifest at `<REPO>/crates/contextra-vector/fuzz/Cargo.toml`

Caused by:
  error inheriting `lints` from workspace root manifest's `workspace.lints`

Caused by:
  `workspace.lints` was not defined
Error: failed to build fuzz script: ASAN_OPTIONS="detect_odr_violation=0" RUSTFLAGS=" -Cpasses=sancov-module -Cllvm-args=-sanitizer-coverage-level=4 -Cllvm-args=-sanitizer-coverage-inline-8bit-counters -Cllvm-args=-sanitizer-coverage-pc-table -Cllvm-args=-sanitizer-coverage-trace-compares --cfg fuzzing -Cllvm-args=-simplifycfg-branch-fold-threshold=0 -Zsanitizer=address -Cllvm-args=-sanitizer-coverage-stack-depth -Cdebug-assertions -Ccodegen-units=1" "cargo" "build" "--manifest-path" "<REPO>/crates/contextra-vector/fuzz/Cargo.toml" "--target" "x86_64-unknown-linux-gnu" "--release" "--config" "profile.release.debug=\"line-tables-only\"" "--bin" "fuzz_hnsw_persistence"

Stack backtrace:
   0: <anyhow::Error>::msg::<alloc::string::String>
   1: <cargo_fuzz::project::FuzzProject>::exec_build
   2: <cargo_fuzz::project::FuzzProject>::exec_fuzz
   3: cargo_fuzz::main
   4: std::sys::backtrace::__rust_begin_short_backtrace::<fn() -> core::result::Result<(), anyhow::Error>, core::result::Result<(), anyhow::Error>>
   5: std::rt::lang_start::<core::result::Result<(), anyhow::Error>>::{closure#0}
   6: std::rt::lang_start_internal
   7: main
   8: <unknown>
   9: __libc_start_main
  10: _start
```

## `fuzz__vector__hnsw_insert_search` - FAIL

error: failed to parse manifest at `<REPO>/crates/contextra-vector/fuzz/Cargo.toml`

```
$ cargo +nightly fuzz run hnsw_insert_search -- -max_total_time=45
# cwd=<REPO>/crates/contextra-vector wiederholungen=1 timeout=1845s speicherlimit=4.5GiB TMPDIR=<REPO>/evidence/bench-20261202T011303Z-b792f7f32/tmp

error: failed to parse manifest at `<REPO>/crates/contextra-vector/fuzz/Cargo.toml`

Caused by:
  error inheriting `lints` from workspace root manifest's `workspace.lints`

Caused by:
  `workspace.lints` was not defined
Error: failed to build fuzz script: ASAN_OPTIONS="detect_odr_violation=0" RUSTFLAGS=" -Cpasses=sancov-module -Cllvm-args=-sanitizer-coverage-level=4 -Cllvm-args=-sanitizer-coverage-inline-8bit-counters -Cllvm-args=-sanitizer-coverage-pc-table -Cllvm-args=-sanitizer-coverage-trace-compares --cfg fuzzing -Cllvm-args=-simplifycfg-branch-fold-threshold=0 -Zsanitizer=address -Cllvm-args=-sanitizer-coverage-stack-depth -Cdebug-assertions -Ccodegen-units=1" "cargo" "build" "--manifest-path" "<REPO>/crates/contextra-vector/fuzz/Cargo.toml" "--target" "x86_64-unknown-linux-gnu" "--release" "--config" "profile.release.debug=\"line-tables-only\"" "--bin" "hnsw_insert_search"

Stack backtrace:
   0: <anyhow::Error>::msg::<alloc::string::String>
   1: <cargo_fuzz::project::FuzzProject>::exec_build
   2: <cargo_fuzz::project::FuzzProject>::exec_fuzz
   3: cargo_fuzz::main
   4: std::sys::backtrace::__rust_begin_short_backtrace::<fn() -> core::result::Result<(), anyhow::Error>, core::result::Result<(), anyhow::Error>>
   5: std::rt::lang_start::<core::result::Result<(), anyhow::Error>>::{closure#0}
   6: std::rt::lang_start_internal
   7: main
   8: <unknown>
   9: __libc_start_main
  10: _start
```

## `san__tsan__graph` - TIMEOUT

Zeitlimit 20 min

```
  13: <std::thread::local::LocalKey<tokio::runtime::context::Context>>::with::<tokio::runtime::context::set_scheduler<(alloc::boxed::Box<tokio::runtime::scheduler::current_thread::Core>, core::option::Option<()>), <tokio::runtime::scheduler::current_thread::CoreGuard>::enter<<tokio::runtime::scheduler::current_thread::CoreGuard>::block_on<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}, core::option::Option<()>>::{closure#0}>::{closure#0}, (alloc::boxed::Box<tokio::runtime::scheduler::current_thread::Core>, core::option::Option<()>)>
  14: tokio::runtime::context::set_scheduler::<(alloc::boxed::Box<tokio::runtime::scheduler::current_thread::Core>, core::option::Option<()>), <tokio::runtime::scheduler::current_thread::CoreGuard>::enter<<tokio::runtime::scheduler::current_thread::CoreGuard>::block_on<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}, core::option::Option<()>>::{closure#0}>
  15: <tokio::runtime::scheduler::current_thread::CoreGuard>::enter::<<tokio::runtime::scheduler::current_thread::CoreGuard>::block_on<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}, core::option::Option<()>>
  16: <tokio::runtime::scheduler::current_thread::CoreGuard>::block_on::<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>
  17: <tokio::runtime::scheduler::current_thread::CurrentThread>::block_on::<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}
  18: tokio::runtime::context::runtime::enter_runtime::<<tokio::runtime::scheduler::current_thread::CurrentThread>::block_on<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>::{closure#0}, ()>
  19: <tokio::runtime::scheduler::current_thread::CurrentThread>::block_on::<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>
  20: <tokio::runtime::runtime::Runtime>::block_on_inner::<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>
  21: <tokio::runtime::runtime::Runtime>::block_on::<core::pin::Pin<&mut dyn core::future::future::Future<Output = ()>>>
  22: contextra_graph::cascade::tests::test_cascade_invalidate_hyperedges_high_fanout
  23: contextra_graph::cascade::tests::test_cascade_invalidate_hyperedges_high_fanout::{closure#0}
  24: <contextra_graph::cascade::tests::test_cascade_invalidate_hyperedges_high_fanout::{closure#0} as core::ops::function::FnOnce<()>>::call_once
  25: <fn() -> core::result::Result<(), alloc::string::String> as core::ops::function::FnOnce<()>>::call_once
note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.

---- csr::tests::graph_index_tests::test_hub_node_1m_neighbors_bfs_capped stdout ----

thread 'csr::tests::graph_index_tests::test_hub_node_1m_neighbors_bfs_capped' (425671) panicked at crates/contextra-graph/src/csr/tests/graph_index_tests.rs:492:5:
1M neighbor hub node BFS traversal must terminate in < 1 second, took 1.222884475s
stack backtrace:
   0: __rustc::rust_begin_unwind
   1: core::panicking::panic_fmt
   2: contextra_graph::csr::tests::graph_index_tests::test_hub_node_1m_neighbors_bfs_capped::{closure#0}
   3: <core::pin::Pin<&mut dyn core::future::future::Future<Output = core::result::Result<(), contextra_types::error::ContextraError>>> as core::future::future::Future>::poll
   4: <tokio::runtime::scheduler::current_thread::CoreGuard>::block_on::<core::pin::Pin<&mut dyn core::future::future::Future<Output = core::result::Result<(), contextra_types::error::ContextraError>>>>::{closure#0}::{closure#0}::{closure#0}
   5: <tokio::runtime::scheduler::current_thread::CoreGuard>::block_on::<core::pin::Pin<&mut dyn core::future::future::Future<Output = core::result::Result<(), contextra_types::error::ContextraError>>>>::{closure#0}::{closure#0}
   6: <tokio::runtime::scheduler::current_thread::Context>::enter::<core::task::poll::Poll<core::result::Result<(), contextra_types::error::ContextraError>>, <tokio::runtime::scheduler::current_thread::CoreGuard>::block_on<core::pin::Pin<&mut dyn core::future::future::Future<Output = core::result::Result<(), contextra_types::error::ContextraError>>>>::{closure#0}::{closure#0}>
   7: <tokio::runtime::scheduler::current_thread::CoreGuard>::block_on::<core::pin::Pin<&mut dyn core::future::future::Future<Output = core::result::Result<(), contextra_types::error::ContextraError>>>>::{closure#0}
   8: <tokio::runtime::scheduler::current_thread::CoreGuard>::enter::<<tokio::runtime::scheduler::current_thread::CoreGuard>::block_on<core::pin::Pin<&mut dyn core::future::future::Future<Output = core::result::Result<(), contextra_types::error::ContextraError>>>>::{closure#0}, core::option::Option<core::result::Result<(), contextra_types::error::ContextraError>>>::{closure#0}
   9: <tokio::runtime::context::scoped::Scoped<tokio::runtime::scheduler::Context>>::set::<<tokio::runtime::scheduler::current_thread::CoreGuard>::enter<<tokio::runtime::scheduler::current_thread::CoreGuard>::block_on<core::pin::Pin<&mut dyn core::future::future::Future<Output = core::result::Result<(), contextra_types::error::ContextraError>>>>::{closure#0}, core::option::Option<core::result::Result<(), contextra_types::error::ContextraError>>>::{closure#0}, (alloc::boxed::Box<tokio::runtime::scheduler::current_thread::Core>, core::option::Option<core::result::Result<(), contextra_types::error::ContextraError>>)>
  10: tokio::runtime::context::set_scheduler::<(alloc::boxed::Box<tokio::runtime::scheduler::current_thread::Core>, core::option::Option<core::result::Result<(), contextra_types::error::ContextraError>>), <tokio::runtime::scheduler::current_thread::CoreGuard>::enter<<tokio::runtime::scheduler::current_thread::CoreGuard>::block_on<core::pin::Pin<&mut dyn core::future::future::Future<Output = core::result::Result<(), contextra_types::error::ContextraError>>>>::{closure#0}, core::option::Option<core::result::Result<(), contextra_types::error::ContextraError>>>::{closure#0}>::{closure#0}
  11: <std::thread::local::LocalKey<tokio::runtime::context::Context>>::try_with::<tokio::runtime::context::set_scheduler<(alloc::boxed::Box<tokio::runtime::scheduler::current_thread::Core>, core::option::Option<core::result::Result<(), contextra_types::error::ContextraError>>), <tokio::runtime::scheduler::current_thread::CoreGuard>::enter<<tokio::runtime::scheduler::current_thread::CoreGuard>::block_on<core::pin::Pin<&mut dyn core::future::future::Future<Output = core::result::Result<(), contextra_types::error::ContextraError>>>>::{closure#0}, core::option::Option<core::result::Result<(), contextra_types::error::ContextraError>>>::{closure#0}>::{closure#0}, (alloc::boxed::Box<tokio::runtime::scheduler::current_thread::Core>, core::option::Option<core::result::Result<(), contextra_types::error::ContextraError>>)>
  12: <std::thread::local::LocalKey<tokio::runtime::context::Context>>::with::<tokio::runtime::context::set_scheduler<(alloc::boxed::Box<tokio::runtime::scheduler::current_thread::Core>, core::option::Option<core::result::Result<(), contextra_types::error::ContextraError>>), <tokio::runtime::scheduler::current_thread::CoreGuard>::enter<<tokio::runtime::scheduler::current_thread::CoreGuard>::block_on<core::pin::Pin<&mut dyn core::future::future::Future<Output = core::result::Result<(), contextra_types::error::ContextraError>>>>::{closure#0}, core::option::Option<core::result::Result<(), contextra_types::error::ContextraError>>>::{closure#0}>::{closure#0}, (alloc::boxed::Box<tokio::runtime::scheduler::current_thread::Core>, core::option::Option<core::result::Result<(), contextra_types::error::ContextraError>>)>
  13: tokio::runtime::context::set_scheduler::<(alloc::boxed::Box<tokio::runtime::scheduler::current_thread::Core>, core::option::Option<core::result::Result<(), contextra_types::error::ContextraError>>), <tokio::runtime::scheduler::current_thread::CoreGuard>::enter<<tokio::runtime::scheduler::current_thread::CoreGuard>::block_on<core::pin::Pin<&mut dyn core::future::future::Future<Output = core::result::Result<(), contextra_types::error::ContextraError>>>>::{closure#0}, core::option::Option<core::result::Result<(), contextra_types::error::ContextraError>>>::{closure#0}>
  14: <tokio::runtime::scheduler::current_thread::CoreGuard>::enter::<<tokio::runtime::scheduler::current_thread::CoreGuard>::block_on<core::pin::Pin<&mut dyn core::future::future::Future<Output = core::result::Result<(), contextra_types::error::ContextraError>>>>::{closure#0}, core::option::Option<core::result::Result<(), contextra_types::error::ContextraError>>>
  15: <tokio::runtime::scheduler::current_thread::CoreGuard>::block_on::<core::pin::Pin<&mut dyn core::future::future::Future<Output = core::result::Result<(), contextra_types::error::ContextraError>>>>
  16: <tokio::runtime::scheduler::current_thread::CurrentThread>::block_on::<core::pin::Pin<&mut dyn core::future::future::Future<Output = core::result::Result<(), contextra_types::error::ContextraError>>>>::{closure#0}
  17: tokio::runtime::context::runtime::enter_runtime::<<tokio::runtime::scheduler::current_thread::CurrentThread>::block_on<core::pin::Pin<&mut dyn core::future::future::Future<Output = core::result::Result<(), contextra_types::error::ContextraError>>>>::{closure#0}, core::result::Result<(), contextra_types::error::ContextraError>>
  18: <tokio::runtime::scheduler::current_thread::CurrentThread>::block_on::<core::pin::Pin<&mut dyn core::future::future::Future<Output = core::result::Result<(), contextra_types::error::ContextraError>>>>
  19: <tokio::runtime::runtime::Runtime>::block_on_inner::<core::pin::Pin<&mut dyn core::future::future::Future<Output = core::result::Result<(), contextra_types::error::ContextraError>>>>
  20: <tokio::runtime::runtime::Runtime>::block_on::<core::pin::Pin<&mut dyn core::future::future::Future<Output = core::result::Result<(), contextra_types::error::ContextraError>>>>
  21: contextra_graph::csr::tests::graph_index_tests::test_hub_node_1m_neighbors_bfs_capped
  22: contextra_graph::csr::tests::graph_index_tests::test_hub_node_1m_neighbors_bfs_capped::{closure#0}
  23: <contextra_graph::csr::tests::graph_index_tests::test_hub_node_1m_neighbors_bfs_capped::{closure#0} as core::ops::function::FnOnce<()>>::call_once
  24: <fn() -> core::result::Result<(), alloc::string::String> as core::ops::function::FnOnce<()>>::call_once
note: Some details are omitted, run with `RUST_BACKTRACE=full` for a verbose backtrace.


failures:
    cascade::tests::test_cascade_invalidate_hyperedges_high_fanout
    csr::tests::graph_index_tests::test_hub_node_1m_neighbors_bfs_capped

test result: FAILED. 218 passed; 2 failed; 0 ignored; 0 measured; 0 filtered out; finished in 336.93s

error: test failed, to rerun pass `-p contextra-graph --lib`
     Running tests/integration.rs (target/tsan/x86_64-unknown-linux-gnu/debug/build/contextra-graph/ae640fefda6e4645/out/integration-ae640fefda6e4645)

running 138 tests
test algorithm_test_doubles::test_path_rag_engine_with_mock_double ... ok
test dangling_nodes_audit_test::test_ppr_graph_1_single_dangling_node ... ok
test community_hyperedges_included_flag::test_community_hyperedges_included_flag_effect ... ok
test docid_128_path_rag::test_path_rag_to_rrf_signal_docid_conversion_and_sorting ... ok
test dangling_nodes_audit_test::test_ppr_graph_3_group_of_dangling_nodes ... ok
test entity_extraction_edge_cases::test_empty_and_whitespace_and_punctuation_only_input ... ok
test dangling_nodes_audit_test::test_ppr_graph_2_extreme_90_percent_dangling_nodes ... ok
test entity_extraction_edge_cases::test_extraction_determinism_repeated_runs ... ok
test entity_extraction_edge_cases::test_unicode_umlauts_accents_emojis_and_multilingual ... ok
test entity_extraction_edge_cases::test_strict_confidence_boundary_precision ... ok
test entity_extraction_tests::test_confidence_filtering ... ok
test entity_extraction_tests::test_ingest_extracted_relations_to_graph ... ok
test golden_ports_type_compatibility::test_golden_hyperedge_id_serde_bincode_compatibility ... ok
test entity_extraction_tests::test_rule_based_entity_extractor_sample_cases ... ok
test golden_ports_type_compatibility::test_golden_role_binding_serde_bincode_compatibility ... ok
test golden_ports_type_compatibility::test_golden_role_id_serde_bincode_compatibility ... ok
test graph_collection_mutation_trait_test::test_csr_graph_collection_mutation_via_dyn_trait ... ok
test graph_persist_robustness::test_load_from_storage_handles_corrupt_edge_key ... ok
test graph_persist_robustness::test_load_from_storage_handles_corrupt_entity_bincode ... ok
test entity_extraction_benchmark::test_measure_entity_extraction_gold_standard ... ok
test graph_persist_robustness::test_load_from_storage_handles_truncated_and_legacy_edge_payloads ... ok
test graph_persist_robustness::test_bit_flip_fuzz_simulation_on_serialized_payloads ... ok
test entity_extraction_edge_cases::test_very_long_input_stress_and_bounded_execution ... ok
test csr_benchmark::test_add_edge_median_latency_10k_nodes_100k_edges has been running for over 60 seconds
test csr_benchmark::test_csr_delta_buffer_incremental_benchmark has been running for over 60 seconds
test csr_complexity_bench::bench_amortized_1m_edge_inserts has been running for over 60 seconds
test csr_complexity_bench::bench_single_compaction_scaling has been running for over 60 seconds
test hub_node_benchmark::test_hub_node_bfs_scaling_benchmark has been running for over 60 seconds
test hyperedge_cascade_crash_recovery::test_hyperedge_cascade_crash_recovery has been running for over 60 seconds
test hyperedge_cascade_fanout::test_hyperedge_cascade_fanout_limit_and_termination has been running for over 60 seconds
test hyperedge_cascade_queue_persistence::test_hyperedge_cascade_queue_persistence_and_drain has been running for over 60 seconds
test hyperedge_cascade_queue_persistence::test_hyperedge_cascade_queue_persistence_and_drain ... ok
test hyperedge_compact_race::test_hyperedge_compact_race ... ok
test hyperedge_memory_budget::test_capacity_based_memory_budgeting ... ok
test hyperedge_memory_budget::test_hyperedge_role_bindings_payload_sharing ... ok
test hyperedge_payload_sharing::test_hyperedge_payload_sharing_arc_ptr_eq ... ok
test hyperedge_persistence_survives_restart::test_hyperedge_persistence_survives_restart ... ok
test hyperedge_suggest::test_co_occurrence_counting_is_deterministic_on_input_permutation ... ok
test hyperedge_suggest::test_combinations_below_min_co_occurrence_filtered_out ... ok
test hyperedge_suggest::test_combinations_exceeding_max_relate_participants_discarded_not_truncated ... ok
test hyperedge_suggest::test_mock_llm_rejection_results_in_accepted_false_without_error ... ok
test hyperedge_suggest::test_validate_candidates_exceeding_budget_returns_err ... ok
test hyperedge_suggest_llm_test::test_validate_candidates_llm_budget_guard ... ok
test hyperedge_suggest_llm_test::test_validate_candidates_llm_rejection ... ok
test hyperedge_suggest_llm_test::test_validate_candidates_llm_success ... ok
test hyperedge_suggest_tests::prop_candidates_participants_bounds ... ok
test hyperedge_suggest_tests::prop_idempotency_of_candidate_computation ... ok
test hyperedge_suggest_tests::prop_output_candidates_are_canonically_sorted ... ok
test hyperedge_suggest_tests::test_determinism_under_all_permutations ... ok
test hyperedge_suggest_tests::test_duplicate_entities_and_self_references_in_same_document ... ok
test hyperedge_suggest_tests::test_empty_input_returns_no_candidates ... ok
test hyperedge_suggest_tests::test_error_variants_and_conversions ... ok
test hyperedge_suggest_tests::test_exact_boundary_max_relate_participants_64_included ... ok
test hyperedge_suggest_tests::test_exact_boundary_max_relate_participants_plus_one_65_discarded ... ok
test hyperedge_suggest_tests::test_single_participant_is_discarded ... ok
test hyperedge_suggest_tests::test_unknown_or_sparse_node_ids ... ok
test hyperedge_suggest_tests::test_validate_candidates_llm_response_parsing_variants ... ok
test hyperedge_suggest_tests::test_validate_candidates_with_llm_budget_zero_and_exceeded ... ok
test integration_graph::test_bitemporal_graph_time_travel_integration ... ok
test integration_graph::test_graph_integration_pipeline ... ok
test integration_graph::test_temporal_graph_time_travel ... ok
test ip08_resource_tracker_test::test_compact_async_resource_tracker_budget_exhaustion ... ok
test leanrag_cascade_through_superedge::test_leanrag_cascade_conservative_multidoc_superedge ... ok
test leanrag_cascade_through_superedge::test_leanrag_cascade_cycle_termination ... ok
test hyperedge_cascade_crash_recovery::test_hyperedge_cascade_crash_recovery ... ok
test leanrag_cascade_through_superedge::test_leanrag_cascade_recursive_through_superedges ... ok
test leanrag_cascade_through_superedge::test_leanrag_cascade_topological_ancestor_before_child_order ... ok
test leanrag_cascade_through_superedge::test_leanrag_legacy_bincode_deserialization ... ok
test leanrag_graph_sink_batch_commit::test_batch_commit_single_rcu_publish_and_atomic_rollback ... ok
test leiden_reference_validation::leiden_is_deterministic_with_fixed_seed ... ok
test leiden_reference_validation::leiden_on_karate_club_matches_reference ... ok
test path_rag_at_snapshot::test_path_rag_at_concurrent_mutations_isolation ... ok
test path_rag_at_snapshot::test_path_rag_at_deleted_edge_visibility ... ok
test path_rag_at_snapshot::test_path_rag_at_deterministic_ordering ... ok
test path_rag_at_snapshot::test_path_rag_at_edge_visibility_by_seq ... ok
test leanrag_cascade_through_superedge::test_leanrag_cascade_fanout_limit_and_background_queue ... ok
test path_rag_at_snapshot::test_path_rag_at_latest_seq_matches_latest_state ... ok
test path_rag_at_snapshot::test_path_rag_at_unknown_anchor_returns_empty ... ok
test path_rag_at_snapshot::test_path_rag_at_via_graph_index_trait_snapshot_isolation ... ok
test persistence_test::edges_survive_restart ... ok
test persistence_test::test_graph_survives_reload ... ok
test persistence_test::test_graph_survives_restart ... ok
test path_rag_at_snapshot::test_path_rag_at_hub_entity_budget ... ok
test ppr_candidate_stream::test_chain_graph_batches_and_ordering ... ok
test ppr_candidate_stream::test_determinism_across_multiple_streams ... ok
test ppr_candidate_stream::test_empty_seeds_exhausted_immediately ... ok
test ppr_candidate_stream::test_exclude_seeds_option ... ok
test ppr_candidate_stream::test_next_batch_docs_skips_unresolvable_entities ... ok
test ppr_candidate_stream::test_snapshot_behavior_isolated_from_subsequent_mutations ... ok
test ppr_candidate_stream::test_unsupported_ppr_capability_propagated ... ok
test ppr_cost_model_selection::test_ppr_cost_model_fallback_when_stats_missing ... ok
test ppr_cost_model_selection::test_ppr_cost_model_forward_push_cost_monotonicity ... ok
test ppr_cost_model_selection::test_ppr_cost_model_selection_sparse_vs_dense ... ok
test ppr_cost_model_selection::test_ppr_cost_model_tie_break ... ok
test ppr_reference_validation::test_ppr_differential_against_power_iteration_fixed_seeds ... ok
test ppr_reference_validation::test_ppr_hand_calculated_diamond_4_nodes ... ok
test ppr_snapshot_isolation::test_ppr_snapshot_isolation_algorithms_parity ... ok
test ppr_snapshot_isolation::test_ppr_snapshot_isolation_empty_seeds_and_determinism ... ok
test ppr_snapshot_isolation::test_ppr_snapshot_isolation_hyperedge_visibility ... ok
test ppr_snapshot_isolation::test_ppr_snapshot_isolation_matches_live_at_latest_seq ... ok
test ppr_snapshot_isolation::test_ppr_snapshot_isolation_temporal_visibility ... ok
test ppr_snapshot_isolation::test_ppr_snapshot_isolation_tombstone_and_validity_range ... ok
test ppr_strategy_equivalence::test_ppr_strategy_top_k_equivalence_and_tie_breaking ... ok
test proptest_csr_invariants::prop_1_adjacency_after_compact_has_no_tombstones ... ok
test proptest_csr_invariants::prop_2_edge_weights_non_negative ... ok
test proptest_csr_invariants::prop_3_source_doc_ids_not_none_after_compact ... ok
test proptest_csr_invariants::prop_4_compact_is_idempotent ... ok
test proptest_csr_invariants::prop_5_node_count_monotonically_non_decreasing ... ok
test proptest_tl_hfd_diffusion::prop_tl_hfd_diffusion_matches_bruteforce_reference_small_graph ... ok
test proptest_tl_hfd_diffusion::prop_tl_hfd_diffusion_objective_is_monotonically_non_increasing ... ok
test proptest_tl_hfd_diffusion::test_regression_max_hyperedge_sort_size_cutoff_in_full_diffusion ... ok
test proptest_tl_hfd_lovasz::prop_lovasz_extension_is_nonnegative ... ok
test proptest_tl_hfd_lovasz::prop_lovasz_extension_matches_bruteforce_reference ... ok
test proptest_tl_hfd_lovasz::prop_lovasz_extension_max_min_are_distinct_or_none ... ok
test proptest_tl_hfd_lovasz::prop_truncate_participants_preserves_min_and_top_k ... ok
test proptest_tl_hfd_lovasz::prop_truncate_participants_result_length_bounded ... ok
test proptest_tl_hfd_lovasz::test_audit_f3_regression_15_node_hypergraph_truncation_cutoff ... ok
test provider_tests::test_in_memory_graph_provider_community_detection ... ok
test provider_tests::test_in_memory_graph_provider_hyperedges ... ok
test provider_tests::test_in_memory_graph_provider_pagerank ... ok
test provider_tests::test_in_memory_graph_provider_path_rag ... ok
test source_doc_ids_populated::proof_source_doc_ids_consistent_after_multiple_compacts ... ok
test source_doc_ids_populated::proof_source_doc_ids_empty_before_first_compact ... ok
test source_doc_ids_populated::proof_source_doc_ids_set_after_compact ... ok
test star_expansion_equals_clique::test_star_expansion_equals_clique_schur_complement ... ok
test stress_dag::stress_session_dag_deadlock_freedom ... ok
test stress_dag::test_nodes_guard_compile_time_guarantee_documented ... ok
test supersession_characterization_tests::test_characterize_document_supersession_edge_cascade ... ok
test supersession_characterization_tests::test_characterize_hyperedge_supersession_cascade ... ok
test tl_hfd_default_flip_gate::test_custom_gate_trait_implementation ... ok
test tl_hfd_default_flip_gate::test_default_flip_gate_threshold_constants ... ok
test tl_hfd_default_flip_gate::test_tl_hfd_default_flip_gate_table ... ok
test tlhfd_shadow_mode_parity::test_determinism_20_runs_and_seed_permutations ... ok
test tlhfd_shadow_mode_parity::test_locality_bounded_visited_set ... ok
test tlhfd_shadow_mode_parity::test_p24_boundary_large_hyperedge ... ok
test tlhfd_shadow_mode_parity::test_parameter_validation_and_no_panic ... ok
test tlhfd_shadow_mode_parity::test_shadow_mode_discrepancy_reported ... ok
test tlhfd_shadow_mode_parity::test_shadow_mode_parity_2_cluster_graph ... ok
test tlhfd_shadow_mode_parity::test_symmetric_graph_tie_breaker_order ... ok
test hyperedge_cascade_fanout::test_hyperedge_cascade_fanout_limit_and_termination ... FAILED
test ppr_alloc_test::test_ppr_alloc_reduction_100k_nodes has been running for over 60 seconds
test csr_benchmark::test_add_edge_median_latency_10k_nodes_100k_edges ... FAILED
```

## `bench__bench__competitive_kv` - PARTIAL

4 Benchmarks x 1 Lauf/Laeufe >1800s je Lauf (Teilergebnisse gesichert).

```
$ cargo bench -p contextra-bench --bench competitive_kv --locked -- --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot
# cwd=<REPO> wiederholungen=3 timeout=1800s speicherlimit=4.5GiB TMPDIR=<REPO>/evidence/bench-20261202T011303Z-b792f7f32/tmp


##### Lauf 1/3
warning: use of deprecated struct `contextra_ports::ScanTarget`: Ersetzt durch ResolvedScope (WP-02); nach WP-6..8 entfernen
  --> crates/contextra-store/src/scanner/mod.rs:84:39
   |
84 |             contextra_ports::scanner::ScanTarget::new("default", *blake3::hash(key).as_bytes());
   |                                       ^^^^^^^^^^
   |
   = note: `#[warn(deprecated)]` on by default

warning: use of deprecated associated function `contextra_ports::TenantId::new`: Nutze TenantId::try_new() oder TenantId::SYSTEM — new() umgeht INV-TENANT-1 und wird in einer künftigen Version entfernt.
  --> crates/contextra-store/src/scanner/mod.rs:86:40
   |
86 |             contextra_types::TenantId::new(0),
   |                                        ^^^

warning: `contextra-store` (lib) generated 2 warnings
warning: use of deprecated struct `contextra_ports::ScanTarget`: Ersetzt durch ResolvedScope (WP-02); nach WP-6..8 entfernen
  --> crates/contextra-engine/src/erasure/driver.rs:12:33
   |
12 |     LayerScanner, LayerWitness, ScanTarget, ScanTechnique, WitnessLayer,
   |                                 ^^^^^^^^^^
   |
   = note: `#[warn(deprecated)]` on by default

warning: use of deprecated method `collection::search::filtered::<impl collection::Collection<S, V>>::search_filtered_at`: use Collection::query() instead
   --> crates/contextra-engine/src/collection/search/hybrid/query.rs:228:30
    |
228 | ...                   .search_filtered_at(vector, oversample, Some(&filter_fn), seq)
    |                        ^^^^^^^^^^^^^^^^^^

warning: use of deprecated method `collection::search::filtered::<impl collection::Collection<S, V>>::search_filtered_at`: use Collection::query() instead
   --> crates/contextra-engine/src/collection/search/hybrid/query.rs:256:26
    |
256 |                         .search_filtered_at(vector, oversample, None, seq)
    |                          ^^^^^^^^^^^^^^^^^^

warning: use of deprecated method `collection::search::filtered::<impl collection::Collection<S, V>>::search_filtered_at`: use Collection::query() instead
   --> crates/contextra-engine/src/collection/search/hybrid/query.rs:278:18
    |
278 |             self.search_filtered_at(vector, candidate_k, None, seq)
    |                  ^^^^^^^^^^^^^^^^^^

warning: `contextra-engine` (lib) generated 4 warnings
    Finished `bench` profile [optimized] target(s) in 0.19s
     Running benches/competitive_kv.rs (target/release/deps/competitive_kv-fbc838fd5c76f8c8)
Gnuplot not found, using plotters backend
Benchmarking a_sequential_write_1m/Contextra-LSM/1000000
Benchmarking a_sequential_write_1m/Contextra-LSM/1000000: Warming up for 500.00 ms

Warning: Unable to complete 10 samples in 10.0s. You may wish to increase target time to 131.9s.
Benchmarking a_sequential_write_1m/Contextra-LSM/1000000: Collecting 10 samples in estimated 131.94 s (10 iterations)
Benchmarking a_sequential_write_1m/Contextra-LSM/1000000: Analyzing
a_sequential_write_1m/Contextra-LSM/1000000
                        time:   [11.404 s 11.824 s 12.350 s]
                        thrpt:  [80.969 Kelem/s 84.577 Kelem/s 87.685 Kelem/s]
Found 1 outliers among 10 measurements (10.00%)
  1 (10.00%) high mild
Benchmarking a_sequential_write_1m/redb/1000000
Benchmarking a_sequential_write_1m/redb/1000000: Warming up for 500.00 ms

Warning: Unable to complete 10 samples in 10.0s. You may wish to increase target time to 62.7s.
Benchmarking a_sequential_write_1m/redb/1000000: Collecting 10 samples in estimated 62.696 s (10 iterations)
Benchmarking a_sequential_write_1m/redb/1000000: Analyzing
a_sequential_write_1m/redb/1000000
                        time:   [7.5016 s 7.8352 s 8.1755 s]
                        thrpt:  [122.32 Kelem/s 127.63 Kelem/s 133.31 Kelem/s]

Benchmarking b_random_read_100k/Contextra-LSM/100000
Benchmarking b_random_read_100k/Contextra-LSM/100000: Warming up for 500.00 ms
Benchmarking b_random_read_100k/Contextra-LSM/100000: Collecting 10 samples in estimated 19.466 s (110 iterations)
Benchmarking b_random_read_100k/Contextra-LSM/100000: Analyzing
b_random_read_100k/Contextra-LSM/100000
                        time:   [177.61 ms 178.48 ms 179.40 ms]
                        thrpt:  [557.42 Kelem/s 560.27 Kelem/s 563.04 Kelem/s]
Benchmarking b_random_read_100k/redb/100000
Benchmarking b_random_read_100k/redb/100000: Warming up for 500.00 ms
Benchmarking b_random_read_100k/redb/100000: Collecting 10 samples in estimated 14.878 s (110 iterations)
Benchmarking b_random_read_100k/redb/100000: Analyzing
b_random_read_100k/redb/100000
                        time:   [116.55 ms 118.14 ms 120.46 ms]
                        thrpt:  [830.13 Kelem/s 846.43 Kelem/s 858.00 Kelem/s]
Found 1 outliers among 10 measurements (10.00%)
  1 (10.00%) high severe

Benchmarking c_mixed_50_50_100k/Contextra-LSM/100000
Benchmarking c_mixed_50_50_100k/Contextra-LSM/100000: Warming up for 500.00 ms

Warning: Unable to complete 10 samples in 10.0s. You may wish to increase target time to 6168.0s.
Benchmarking c_mixed_50_50_100k/Contextra-LSM/100000: Collecting 10 samples in estimated 6168.0 s (10 iterations)
```

## `bench__graph__binary_edge_regression` - PARTIAL

9 Benchmarks x 1 Lauf/Laeufe >1800s je Lauf (Teilergebnisse gesichert).

```
$ cargo bench -p contextra-graph --bench binary_edge_regression --locked -- --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot
# cwd=<REPO> wiederholungen=3 timeout=1800s speicherlimit=4.5GiB TMPDIR=<REPO>/evidence/bench-20261202T011303Z-b792f7f32/tmp


##### Lauf 1/3
    Finished `bench` profile [optimized] target(s) in 0.17s
     Running benches/binary_edge_regression.rs (target/release/deps/binary_edge_regression-4dc3c60f6df1a832)
Gnuplot not found, using plotters backend
Benchmarking binary_edge_regression/binary_edge_insert/n=1000_e=3000
Benchmarking binary_edge_regression/binary_edge_insert/n=1000_e=3000: Warming up for 500.00 ms
Benchmarking binary_edge_regression/binary_edge_insert/n=1000_e=3000: Collecting 10 samples in estimated 1.7021 s (165 iterations)
Benchmarking binary_edge_regression/binary_edge_insert/n=1000_e=3000: Analyzing
binary_edge_regression/binary_edge_insert/n=1000_e=3000
                        time:   [6.6831 ms 6.9191 ms 7.1003 ms]
                        thrpt:  [422.52 Kelem/s 433.58 Kelem/s 448.90 Kelem/s]
Benchmarking binary_edge_regression/hyperedge_2ary_insert/n=1000_e=3000
Benchmarking binary_edge_regression/hyperedge_2ary_insert/n=1000_e=3000: Warming up for 500.00 ms

Warning: Unable to complete 10 samples in 1.5s. You may wish to increase target time to 2.3s.
Benchmarking binary_edge_regression/hyperedge_2ary_insert/n=1000_e=3000: Collecting 10 samples in estimated 2.2631 s (10 iterations)
Benchmarking binary_edge_regression/hyperedge_2ary_insert/n=1000_e=3000: Analyzing
binary_edge_regression/hyperedge_2ary_insert/n=1000_e=3000
                        time:   [228.84 ms 232.67 ms 235.87 ms]
                        thrpt:  [12.719 Kelem/s 12.894 Kelem/s 13.110 Kelem/s]
Found 2 outliers among 10 measurements (20.00%)
  2 (20.00%) low severe
Benchmarking binary_edge_regression/binary_edge_lookup/n=1000_e=3000
Benchmarking binary_edge_regression/binary_edge_lookup/n=1000_e=3000: Warming up for 500.00 ms
Benchmarking binary_edge_regression/binary_edge_lookup/n=1000_e=3000: Collecting 10 samples in estimated 1.5000 s (62M iterations)
Benchmarking binary_edge_regression/binary_edge_lookup/n=1000_e=3000: Analyzing
binary_edge_regression/binary_edge_lookup/n=1000_e=3000
                        time:   [25.239 ns 25.438 ns 25.654 ns]
                        thrpt:  [38.980 Melem/s 39.311 Melem/s 39.621 Melem/s]
Benchmarking binary_edge_regression/hyperedge_2ary_lookup/n=1000_e=3000
Benchmarking binary_edge_regression/hyperedge_2ary_lookup/n=1000_e=3000: Warming up for 500.00 ms
Benchmarking binary_edge_regression/hyperedge_2ary_lookup/n=1000_e=3000: Collecting 10 samples in estimated 1.5000 s (5.8M iterations)
Benchmarking binary_edge_regression/hyperedge_2ary_lookup/n=1000_e=3000: Analyzing
binary_edge_regression/hyperedge_2ary_lookup/n=1000_e=3000
                        time:   [237.99 ns 239.48 ns 241.09 ns]
                        thrpt:  [4.1478 Melem/s 4.1758 Melem/s 4.2018 Melem/s]
Benchmarking binary_edge_regression/binary_edge_insert/n=5000_e=15000
Benchmarking binary_edge_regression/binary_edge_insert/n=5000_e=15000: Warming up for 500.00 ms
Benchmarking binary_edge_regression/binary_edge_insert/n=5000_e=15000: Collecting 10 samples in estimated 1.6004 s (20 iterations)
Benchmarking binary_edge_regression/binary_edge_insert/n=5000_e=15000: Analyzing
binary_edge_regression/binary_edge_insert/n=5000_e=15000
                        time:   [48.577 ms 49.017 ms 49.495 ms]
                        thrpt:  [303.06 Kelem/s 306.02 Kelem/s 308.79 Kelem/s]
Benchmarking binary_edge_regression/hyperedge_2ary_insert/n=5000_e=15000
Benchmarking binary_edge_regression/hyperedge_2ary_insert/n=5000_e=15000: Warming up for 500.00 ms

Warning: Unable to complete 10 samples in 1.5s. You may wish to increase target time to 72.8s.
Benchmarking binary_edge_regression/hyperedge_2ary_insert/n=5000_e=15000: Collecting 10 samples in estimated 72.755 s (10 iterations)
Benchmarking binary_edge_regression/hyperedge_2ary_insert/n=5000_e=15000: Analyzing
binary_edge_regression/hyperedge_2ary_insert/n=5000_e=15000
                        time:   [7.9456 s 8.8364 s 9.7897 s]
                        thrpt:  [1.5322 Kelem/s 1.6975 Kelem/s 1.8878 Kelem/s]
Benchmarking binary_edge_regression/binary_edge_lookup/n=5000_e=15000
Benchmarking binary_edge_regression/binary_edge_lookup/n=5000_e=15000: Warming up for 500.00 ms
Benchmarking binary_edge_regression/binary_edge_lookup/n=5000_e=15000: Collecting 10 samples in estimated 1.5000 s (56M iterations)
Benchmarking binary_edge_regression/binary_edge_lookup/n=5000_e=15000: Analyzing
binary_edge_regression/binary_edge_lookup/n=5000_e=15000
                        time:   [25.319 ns 26.058 ns 26.713 ns]
                        thrpt:  [37.435 Melem/s 38.375 Melem/s 39.497 Melem/s]
Found 3 outliers among 10 measurements (30.00%)
  1 (10.00%) low severe
  1 (10.00%) low mild
  1 (10.00%) high severe
Benchmarking binary_edge_regression/hyperedge_2ary_lookup/n=5000_e=15000
Benchmarking binary_edge_regression/hyperedge_2ary_lookup/n=5000_e=15000: Warming up for 500.00 ms
Benchmarking binary_edge_regression/hyperedge_2ary_lookup/n=5000_e=15000: Collecting 10 samples in estimated 1.5000 s (5.9M iterations)
Benchmarking binary_edge_regression/hyperedge_2ary_lookup/n=5000_e=15000: Analyzing
binary_edge_regression/hyperedge_2ary_lookup/n=5000_e=15000
                        time:   [242.64 ns 246.15 ns 249.81 ns]
                        thrpt:  [4.0031 Melem/s 4.0626 Melem/s 4.1213 Melem/s]
Found 1 outliers among 10 measurements (10.00%)
  1 (10.00%) high severe
Benchmarking binary_edge_regression/binary_edge_insert/n=20000_e=60000
Benchmarking binary_edge_regression/binary_edge_insert/n=20000_e=60000: Warming up for 500.00 ms

Warning: Unable to complete 10 samples in 1.5s. You may wish to increase target time to 3.6s.
Benchmarking binary_edge_regression/binary_edge_insert/n=20000_e=60000: Collecting 10 samples in estimated 3.5849 s (10 iterations)
Benchmarking binary_edge_regression/binary_edge_insert/n=20000_e=60000: Analyzing
binary_edge_regression/binary_edge_insert/n=20000_e=60000
                        time:   [233.46 ms 237.31 ms 241.34 ms]
                        thrpt:  [248.61 Kelem/s 252.84 Kelem/s 257.00 Kelem/s]
Benchmarking binary_edge_regression/hyperedge_2ary_insert/n=20000_e=60000
Benchmarking binary_edge_regression/hyperedge_2ary_insert/n=20000_e=60000: Warming up for 500.00 ms

Warning: Unable to complete 10 samples in 1.5s. You may wish to increase target time to 2249.1s.
Benchmarking binary_edge_regression/hyperedge_2ary_insert/n=20000_e=60000: Collecting 10 samples in estimated 2249.1 s (10 iterations)
```

## `harness_cli_probe` - SKIPPED

Voraussetzung `harness_build` ist FAIL (error[E0308]: mismatched types | error: could not compile `contextra-bench` (lib) due to 1 previous )

```
SKIPPED: Voraussetzung `harness_build` ist FAIL (error[E0308]: mismatched types | error: could not compile `contextra-bench` (lib) due to 1 previous )
```

## `harness_synthetisch` - SKIPPED

Voraussetzung `harness_cli_probe` ist SKIPPED (Voraussetzung `harness_build` ist FAIL (error[E0308]: mismatched types | error: could not compile `c)

```
SKIPPED: Voraussetzung `harness_cli_probe` ist SKIPPED (Voraussetzung `harness_build` ist FAIL (error[E0308]: mismatched types | error: could not compile `c)
```

## `harness_ann_synthetisch` - SKIPPED

Voraussetzung `harness_cli_probe` ist SKIPPED (Voraussetzung `harness_build` ist FAIL (error[E0308]: mismatched types | error: could not compile `c)

```
SKIPPED: Voraussetzung `harness_cli_probe` ist SKIPPED (Voraussetzung `harness_build` ist FAIL (error[E0308]: mismatched types | error: could not compile `c)
```

## `harness_scale__2000` - SKIPPED

Voraussetzung `harness_cli_probe` ist SKIPPED (Voraussetzung `harness_build` ist FAIL (error[E0308]: mismatched types | error: could not compile `c)

```
SKIPPED: Voraussetzung `harness_cli_probe` ist SKIPPED (Voraussetzung `harness_build` ist FAIL (error[E0308]: mismatched types | error: could not compile `c)
```

## `harness_scale__10000` - SKIPPED

Voraussetzung `harness_cli_probe` ist SKIPPED (Voraussetzung `harness_build` ist FAIL (error[E0308]: mismatched types | error: could not compile `c)

```
SKIPPED: Voraussetzung `harness_cli_probe` ist SKIPPED (Voraussetzung `harness_build` ist FAIL (error[E0308]: mismatched types | error: could not compile `c)
```

## `harness_scale__25000` - SKIPPED

Voraussetzung `harness_cli_probe` ist SKIPPED (Voraussetzung `harness_build` ist FAIL (error[E0308]: mismatched types | error: could not compile `c)

```
SKIPPED: Voraussetzung `harness_cli_probe` ist SKIPPED (Voraussetzung `harness_build` ist FAIL (error[E0308]: mismatched types | error: could not compile `c)
```

## `loom__crypto` - SKIPPED

LUECKE: keine Loom-Modelle (kein tests/loom_*.rs, kein `loom` in src); Concurrency nur per Stress/TSan

```
LUECKE: keine Loom-Modelle (kein tests/loom_*.rs, kein `loom` in src); Concurrency nur per Stress/TSan
```

## `loom__graph` - SKIPPED

LUECKE: keine Loom-Modelle (kein tests/loom_*.rs, kein `loom` in src); Concurrency nur per Stress/TSan

```
LUECKE: keine Loom-Modelle (kein tests/loom_*.rs, kein `loom` in src); Concurrency nur per Stress/TSan
```

