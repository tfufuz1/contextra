# Crate-Kopplungsbericht

- Erzeugt: 2026-12-08 15:59
- Workspace-Root: `/home/freddy/Projekte/contextra`
- Analysierte Crates: 22 · Komponenten-Tiefe: 1 · Zeilen (ohne Leerzeilen): 229.908
- Legende: **prod** = src/bin/build ohne `cfg(test)`; **dev** = tests/benches/examples/fuzz und `cfg(test)`-Code.
- Hinweis: Textuelle Analyse ohne Compiler. Glob-Importe (`*`) sind nicht auflösbar. Siehe Kopf des Skripts für Grenzen.

## 1. Überblick

| Crate | Ring | Zeilen | Fan-out prod | Fan-in prod | Cargo-Deps intern (n/d/b) | Pub-Items | API-Lecks | Zyklus |
|---|---|---:|---:|---:|---|---:|---:|---|
| [contextra](#contextra) | 4 | 3280 | 3 | 2 | 3/0/0 | 13 | 6 | – |
| [contextra-arch-tests](#contextra-arch-tests) | – | 1169 | 0 | 0 | 0/0/0 | 19 | 0 | – |
| [contextra-bench](#contextra-bench) | tooling | 4170 | 4 | 0 | 7/1/0 | 51 | 2 | – |
| [contextra-checkpoint](#contextra-checkpoint) | 1 | 9143 | 2 | 1 | 2/1/0 | 1 | 0 | – |
| [contextra-cli](#contextra-cli) | 4 | 345 | 2 | 0 | 5/0/0 | 6 | 0 | – |
| [contextra-crypto](#contextra-crypto) | 0 | 2988 | 1 | 1 | 2/1/0 | 9 | 1 | – |
| [contextra-e2e](#contextra-e2e) | – | 595 | 0 | 0 | 0/0/0 | 12 | 0 | – |
| [contextra-engine](#contextra-engine) | 3 | 28181 | 8 | 1 | 8/1/0 | 112 | 34 | – |
| [contextra-graph](#contextra-graph) | 0 | 20005 | 2 | 1 | 2/1/0 | 45 | 4 | – |
| [contextra-gui](#contextra-gui) | 4 | 2127 | 2 | 1 | 2/0/0 | 38 | 3 | – |
| [contextra-infer-http](#contextra-infer-http) | 2 | 6505 | 2 | 0 | 2/0/0 | 57 | 1 | – |
| [contextra-mcp](#contextra-mcp) | 4 | 8075 | 4 | 0 | 4/1/0 | 29 | 5 | – |
| [contextra-ports](#contextra-ports) | 0 | 6891 | 1 | 13 | 1/0/0 | 126 | 1 | – |
| [contextra-rank](#contextra-rank) | 0 | 4488 | 2 | 3 | 2/0/0 | 10 | 3 | – |
| [contextra-simd](#contextra-simd) | 0 | 6218 | 1 | 1 | 1/0/0 | 38 | 1 | – |
| [contextra-store](#contextra-store) | 1 | 62997 | 5 | 1 | 5/1/0 | 183 | 10 | – |
| [contextra-sync](#contextra-sync) | 0 | 126 | 0 | 1 | 0/0/0 | 0 | 0 | – |
| [contextra-sys](#contextra-sys) | 0 | 2777 | 0 | 2 | 0/1/0 | 47 | 0 | – |
| [contextra-testkit](#contextra-testkit) | tooling | 10095 | 2 | 0 | 2/0/0 | 81 | 9 | – |
| [contextra-text](#contextra-text) | 0 | 16852 | 2 | 1 | 2/0/0 | 76 | 6 | – |
| [contextra-types](#contextra-types) | 0 | 10059 | 0 | 16 | 0/0/0 | 111 | 0 | – |
| [contextra-vector](#contextra-vector) | 0 | 22822 | 4 | 2 | 4/0/0 | 82 | 9 | – |

## 2. Workspace-weite Auffälligkeiten

### 2.1 Zyklen

- Kein Zyklus im prod-Code-Graphen gefunden.
- Kein Zyklus in den normalen Cargo-Abhängigkeiten.

### 2.2 Abweichungen Cargo.toml ↔ Code

| Crate | Ziel | Deklariert als | Befund |
|---|---|---|---|
| `contextra-bench` | `contextra-engine` | normal | kein Code-Zugriff gefunden (prüfen: Makro, Feature, cfg, oder entfernen) |
| `contextra-bench` | `contextra-store` | normal | kein Code-Zugriff gefunden (prüfen: Makro, Feature, cfg, oder entfernen) |
| `contextra-bench` | `contextra-text` | normal | kein Code-Zugriff gefunden (prüfen: Makro, Feature, cfg, oder entfernen) |
| `contextra-cli` | `contextra` | normal | kein Code-Zugriff gefunden (prüfen: Makro, Feature, cfg, oder entfernen) |
| `contextra-cli` | `contextra-infer-http` | normal | kein Code-Zugriff gefunden (prüfen: Makro, Feature, cfg, oder entfernen) |
| `contextra-cli` | `contextra-mcp` | normal | kein Code-Zugriff gefunden (prüfen: Makro, Feature, cfg, oder entfernen) |
| `contextra-crypto` | `contextra-ports` | normal | kein Code-Zugriff gefunden (prüfen: Makro, Feature, cfg, oder entfernen) |
| `contextra-crypto` | `contextra-testkit` | dev | kein Code-Zugriff gefunden (prüfen: Makro, Feature, cfg, oder entfernen) |
| `contextra-graph` | `contextra-graph` | dev | kein Code-Zugriff gefunden (prüfen: Makro, Feature, cfg, oder entfernen) |
| `contextra-mcp` | `contextra-mcp` | dev | kein Code-Zugriff gefunden (prüfen: Makro, Feature, cfg, oder entfernen) |

### 2.3 Schwache Kanten (billig zu trennen)

Kanten im prod-Code mit höchstens 3 verschiedenen Symbolen. Reihenfolge: wenigste Symbole, dann wenigste Fundstellen.

| Von | Nach | Symbole | Fundstellen | Dateien | Symbole (prod) |
|---|---|---:|---:|---:|---|
| `contextra-checkpoint` | `contextra-types` | 1 | 1 | 1 | `Seq` |
| `contextra-mcp` | `contextra-ports` | 1 | 1 | 1 | `EmbeddingProvider` |
| `contextra-mcp` | `contextra-rank` | 1 | 1 | 1 | `fusion::ProvenanceRecord` |
| `contextra-bench` | `contextra-ports` | 1 | 1 | 1 | `VectorIndex` |
| `contextra-bench` | `contextra-vector` | 1 | 1 | 1 | `DistanceMetric::Euclidean` |
| `contextra-bench` | `contextra-rank` | 1 | 1 | 1 | `RankError` |
| `contextra-cli` | `contextra-ports` | 1 | 1 | 1 | `EmbeddingProvider` |
| `contextra-crypto` | `contextra-types` | 1 | 2 | 1 | `ContextraError`×2 |
| `contextra-rank` | `contextra-ports` | 1 | 2 | 1 | `Clock`×2 |
| `contextra-store` | `contextra-sync` | 2 | 2 | 1 | `RwLock`, `atomic` |
| `contextra-bench` | `contextra-types` | 2 | 2 | 1 | `Result`, `ContextraError::capability_unsupported` |
| `contextra` | `contextra-ports` | 2 | 2 | 2 | `IdGen`, `TextEmbeddingEngine` |
| `contextra-gui` | `contextra` | 2 | 2 | 2 | `open`, `ContextraError` |
| `contextra-cli` | `contextra-gui` | 2 | 2 | 1 | `GuiOptions`, `run` |
| `contextra-ports` | `contextra-types` | 2 | 3 | 3 | `RequestContext`×2, `ids::ErasureId` |
| `contextra-gui` | `contextra-types` | 2 | 6 | 4 | `ErasureId`×4, `try_narrow`×2 |
| `contextra-engine` | `contextra-checkpoint` | 3 | 4 | 3 | `InstanceOrphanRegistry`×2, `InstanceOrphanRegistry::new`, `(crate)` |
| `contextra-mcp` | `contextra-types` | 3 | 7 | 4 | `ContextraError`×5, `ContextraError::InvalidInput`, `ContextraError::NotFound` |
| `contextra` | `contextra-engine` | 3 | 7 | 2 | `erasure::ErasureConfig`×5, `collection::EmbeddingFingerprint`, `erasure` |

**Nur in Tests/Benches/Beispielen** (für das Produkt irrelevant, aber sie koppeln den Test-Build):

| Von | Nach | Fundstellen | Symbole |
|---|---|---:|---|
| `contextra-bench` | `contextra-sys` | 1 | `ensure_fd_limit` |
| `contextra-checkpoint` | `contextra-testkit` | 5 | `InMemoryStorageEngine`×2, `crash_vfs`, `FaultVfs`, `gates::AlwaysRestrictedGate` |
| `contextra-engine` | `contextra-testkit` | 1 | `InMemoryStorageEngine` |
| `contextra-store` | `contextra-testkit` | 24 | `ManualClock`×7, `ReferenceModel`×4, `crash_vfs`×3, `bench_support::require_real_fsync`×2 … (+6) |
| `contextra-sys` | `contextra-testkit` | 1 | `bench_support::require_real_fsync` |

### 2.4 Hub-Symbole (Kandidaten für types/ports)

Symbole, die aus einem Nicht-Basis-Crate von mindestens 3 verschiedenen Crates im prod-Code importiert werden. Wer sie in ein schmales Basis-Crate verschiebt, kann viele Kanten kappen.

Keine.

### 2.5 API-Lecks

Öffentliche Items, deren Signatur oder öffentliche Felder Typen anderer Workspace-Crates enthalten, sowie `pub use` fremder Crates. Diese Stellen machen eine Entkopplung am schwersten, weil Nutzer des Crates die fremde Abhängigkeit mitsehen.

| Crate | Komponente | Item | Fremde Crates | Fundstelle |
|---|---|---|---|---|
| `contextra` | `boot` | `fn execute_boot_sequence` | `contextra-types` | `src/boot.rs:39` |
| `contextra` | `(crate-root)` | `fn open` | `contextra-types` | `src/lib.rs:130` |
| `contextra` | `(crate-root)` | `fn open_with_config` | `contextra-types` | `src/lib.rs:162` |
| `contextra` | `(crate-root)` | `pub use contextra_engine::collection::EmbeddingFingerprint` | `contextra-engine` | `src/lib.rs:46` |
| `contextra` | `(crate-root)` | `pub use contextra_types::error::ContextraError` | `contextra-types` | `src/lib.rs:53` |
| `contextra` | `(crate-root)` | `pub use contextra_types::DistanceMetric` | `contextra-types` | `src/lib.rs:55` |
| `contextra-bench` | `ann_benchmarks` | `fn compute_ground_truth` | `contextra-vector` | `src/ann_benchmarks.rs:96` |
| `contextra-bench` | `matrix` | `fn fuse_via_rank_rrf` | `contextra-rank` | `src/matrix.rs:113` |
| `contextra-crypto` | `error` | `enum CryptoError` | `contextra-types` | `src/error.rs:19` |
| `contextra-engine` | `background_workers::expiry_workers` | `fn start_decay_cleanup_worker` | `contextra-ports` | `src/background_workers/expiry_workers.rs:75` |
| `contextra-engine` | `collection::crud::auto_extraction` | `pub use contextra_types::AutoExtractionMode` | `contextra-types` | `src/collection/crud/auto_extraction.rs:18` |
| `contextra-engine` | `collection::maintenance` | `pub use contextra_graph::percolation::PercolationConfig` | `contextra-graph` | `src/collection/maintenance.rs:705` |
| `contextra-engine` | `collection` | `fn compute_default_importance` | `contextra-types` | `src/collection/mod.rs:106` |
| `contextra-engine` | `collection` | `struct Collection` | `contextra-store`, `contextra-vector` | `src/collection/mod.rs:257` |
| `contextra-engine` | `collection::query_builder::scope` | `struct ScopeConstraint` | `contextra-types` | `src/collection/query_builder/scope.rs:19` |
| `contextra-engine` | `collection::query_builder::strategy` | `enum SearchStrategy` | `contextra-types` | `src/collection/query_builder/strategy.rs:11` |
| `contextra-engine` | `erasure::config` | `struct EraseOptions` | `contextra-types` | `src/erasure/config.rs:36` |
| `contextra-engine` | `erasure` | `struct ErasureRuntimeInner` | `contextra-store`, `contextra-types` | `src/erasure/mod.rs:39` |
| `contextra-engine` | `extraction::open_ie` | `fn extract_triples` | `contextra-ports` | `src/extraction/open_ie.rs:80` |
| `contextra-engine` | `fusion` | `fn weights_to_signal_factors` | `contextra-types` | `src/fusion.rs:16` |
| `contextra-engine` | `fusion` | `fn fuse_search_results_with_strategy` | `contextra-types` | `src/fusion.rs:26` |
| `contextra-engine` | `fusion` | `fn fuse_search_results_with_signal_strategies` | `contextra-types` | `src/fusion.rs:45` |
| `contextra-engine` | `(crate-root)` | `type ConsolidationLauncher` | `contextra-store` | `src/lib.rs:106` |
| `contextra-engine` | `(crate-root)` | `struct ContextraStats` | `contextra-ports` | `src/lib.rs:133` |
| `contextra-engine` | `(crate-root)` | `struct ContextraConfig` | `contextra-ports`, `contextra-store`, `contextra-types` | `src/lib.rs:196` |
| `contextra-engine` | `(crate-root)` | `type TenantCollectionMap` | `contextra-store`, `contextra-types` | `src/lib.rs:329` |
| `contextra-engine` | `(crate-root)` | `pub use contextra_ports::TextEmbeddingEngine` | `contextra-ports` | `src/lib.rs:28` |
| `contextra-engine` | `(crate-root)` | `pub use contextra_ports::VectorDeleteMode` | `contextra-ports` | `src/lib.rs:29` |
| `contextra-engine` | `(crate-root)` | `pub use contextra_store::lsm::DurabilityMode` | `contextra-store` | `src/lib.rs:30` |
| `contextra-engine` | `(crate-root)` | `pub use contextra_checkpoint` | `contextra-checkpoint` | `src/lib.rs:100` |
| `contextra-engine` | `(crate-root)` | `pub use contextra_text::Language` | `contextra-text` | `src/lib.rs:101` |
| `contextra-engine` | `(crate-root)` | `pub use contextra_ports::DriftStatusProvider` | `contextra-ports` | `src/lib.rs:149` |
| `contextra-engine` | `(crate-root)` | `pub use contextra_types::DistanceMetric` | `contextra-types` | `src/lib.rs:365` |
| `contextra-engine` | `metrics_names` | `fn record_histogram_safe` | `contextra-ports` | `src/metrics_names.rs:33` |
| `contextra-engine` | `metrics_names` | `fn record_gauge_safe` | `contextra-ports` | `src/metrics_names.rs:49` |
| `contextra-engine` | `metrics_names` | `fn record_counter_safe` | `contextra-ports` | `src/metrics_names.rs:65` |
| `contextra-engine` | `temporal_filter` | `type FusionResult` | `contextra-rank` | `src/temporal_filter.rs:22` |
| `contextra-engine` | `temporal_filter` | `struct ValidityWindow` | `contextra-types` | `src/temporal_filter.rs:25` |
| `contextra-engine` | `temporal_filter` | `fn sort_candidates_deterministic` | `contextra-rank` | `src/temporal_filter.rs:166` |
| `contextra-engine` | `temporal_filter` | `fn apply_temporal_validity_filter_with_clock` | `contextra-ports`, `contextra-rank`, `contextra-types` | `src/temporal_filter.rs:177` |
| `contextra-engine` | `temporal_filter` | `fn apply_temporal_validity_filter` | `contextra-rank`, `contextra-types` | `src/temporal_filter.rs:191` |
| `contextra-engine` | `temporal_filter` | `fn apply_temporal_validity_filter_at` | `contextra-rank` | `src/temporal_filter.rs:211` |
| `contextra-engine` | `transaction::db_transaction` | `struct DbTransaction` | `contextra-vector` | `src/transaction/db_transaction.rs:18` |
| `contextra-graph` | `path_rag` | `struct GraphPath` | `contextra-types` | `src/path_rag/mod.rs:25` |
| `contextra-graph` | `path_rag` | `fn forward_push_ppr` | `contextra-types` | `src/path_rag/mod.rs:90` |
| `contextra-graph` | `path_rag` | `pub use contextra_types::EntityId` | `contextra-types` | `src/path_rag/mod.rs:19` |
| `contextra-graph` | `percolation` | `fn find_rebonding_candidates` | `contextra-ports`, `contextra-types` | `src/percolation.rs:94` |
| `contextra-gui` | `actions` | `enum UiAction` | `contextra-types` | `src/actions.rs:15` |
| `contextra-gui` | `api` | `struct EraseStatusView` | `contextra-types` | `src/api.rs:70` |
| `contextra-gui` | `api` | `enum Command` | `contextra-types` | `src/api.rs:140` |
| `contextra-infer-http` | `error` | `struct SystemClock` | `contextra-ports` | `src/error.rs:138` |
| `contextra-mcp` | `config` | `fn verify_embedding_provider` | `contextra-types` | `src/config.rs:78` |
| `contextra-mcp` | `config` | `fn create_embedding_provider` | `contextra-types` | `src/config.rs:231` |
| `contextra-mcp` | `config` | `fn create_llm_text_generator` | `contextra-types` | `src/config.rs:300` |
| `contextra-mcp` | `explain` | `struct ExplainResponse` | `contextra-rank` | `src/explain.rs:23` |
| `contextra-mcp` | `server` | `struct McpServer` | `contextra`, `contextra-ports` | `src/server.rs:25` |
| `contextra-ports` | `observer` | `struct ErasureEvent` | `contextra-types` | `src/observer.rs:29` |
| `contextra-rank` | `calibration::isotonic` | `trait Clock` | `contextra-ports` | `src/calibration/isotonic.rs:14` |
| `contextra-rank` | `fusion::normalized` | `fn weights_to_signal_factors_types_compat` | `contextra-types` | `src/fusion/normalized.rs:195` |
| `contextra-rank` | `fusion::types` | `enum FusionStrategy` | `contextra-types` | `src/fusion/types.rs:126` |
| `contextra-simd` | `metric` | `enum DistanceMetric` | `contextra-types` | `src/metric.rs:3` |
| `contextra-store` | `lsm::actor` | `struct ActorInit` | `contextra-crypto` | `src/lsm/actor.rs:67` |
| `contextra-store` | `lsm::config` | `struct LsmConfig` | `contextra-types` | `src/lsm/config.rs:16` |
| `contextra-store` | `lsm::config` | `pub use contextra_types::DurabilityMode` | `contextra-types` | `src/lsm/config.rs:10` |
| `contextra-store` | `lsm::tests` | `pub use contextra_types::TOMBSTONE_BIT` | `contextra-types` | `src/lsm/tests.rs:7` |
| `contextra-store` | `record` | `fn wal_op_key` | `contextra-ports` | `src/record.rs:131` |
| `contextra-store` | `record` | `fn decode_catalog_key` | `contextra-types` | `src/record.rs:244` |
| `contextra-store` | `vis_table` | `fn encode_vis_table_snapshot` | `contextra-ports` | `src/vis_table.rs:24` |
| `contextra-store` | `wal::mfw5` | `fn replay_segment_streaming` | `contextra-crypto` | `src/wal/mfw5.rs:1078` |
| `contextra-store` | `wal::mfw5` | `fn scan_segment_readonly` | `contextra-crypto` | `src/wal/mfw5.rs:1136` |
| `contextra-store` | `wal` | `pub use contextra_crypto::crypto::KeyManager` | `contextra-crypto` | `src/wal/mod.rs:8` |
| `contextra-testkit` | `conformance::clock` | `fn run_clock_suite` | `contextra-ports` | `src/conformance/clock.rs:24` |
| `contextra-testkit` | `conformance::graph` | `fn run_graph_index_suite` | `contextra-ports` | `src/conformance/graph.rs:31` |
| `contextra-testkit` | `conformance::metrics` | `fn run_metrics_sink_suite` | `contextra-ports` | `src/conformance/metrics.rs:22` |
| `contextra-testkit` | `conformance::rng` | `fn run_rng_suite` | `contextra-ports` | `src/conformance/rng.rs:26` |
| `contextra-testkit` | `conformance::storage` | `fn run_storage_engine_suite` | `contextra-ports` | `src/conformance/storage.rs:39` |
| `contextra-testkit` | `conformance::text` | `fn run_text_index_suite` | `contextra-ports` | `src/conformance/text.rs:31` |
| `contextra-testkit` | `conformance::vector` | `fn run_vector_index_suite` | `contextra-ports` | `src/conformance/vector.rs:37` |
| `contextra-testkit` | `conformance::vfs` | `fn run_vfs_suite` | `contextra-ports` | `src/conformance/vfs.rs:24` |
| `contextra-testkit` | `(crate-root)` | `fn mint_witness_for_tests` | `contextra-ports` | `src/lib.rs:151` |
| `contextra-text` | `(crate-root)` | `struct Bm25Scorer` | `contextra-ports` | `src/lib.rs:82` |
| `contextra-text` | `stream` | `struct Bm25CandidateStream` | `contextra-ports` | `src/stream.rs:42` |
| `contextra-text` | `types` | `struct DocId` | `contextra-types` | `src/types.rs:5` |
| `contextra-text` | `types` | `struct DocId` | `contextra-types` | `src/types.rs:11` |
| `contextra-text` | `types` | `struct TextHit` | `contextra-types` | `src/types.rs:87` |
| `contextra-text` | `wand` | `fn block_max_wand_search` | `contextra-ports` | `src/wand.rs:267` |
| `contextra-vector` | `compat::candidate_stream` | `struct VectorCandidateStream` | `contextra-ports` | `src/compat/candidate_stream.rs:43` |
| `contextra-vector` | `distance` | `fn validate_vector` | `contextra-simd` | `src/distance.rs:26` |
| `contextra-vector` | `distance` | `fn compute_distance` | `contextra-simd` | `src/distance.rs:50` |
| `contextra-vector` | `distance` | `fn compute_distance_trusted` | `contextra-simd` | `src/distance.rs:59` |
| `contextra-vector` | `distance` | `fn compute_distance_f32_bytes_trusted` | `contextra-simd` | `src/distance.rs:66` |
| `contextra-vector` | `distance` | `fn cosine_distance` | `contextra-simd` | `src/distance.rs:76` |
| `contextra-vector` | `distance` | `fn dot_product_distance` | `contextra-simd` | `src/distance.rs:81` |
| `contextra-vector` | `distance` | `fn euclidean_distance` | `contextra-simd` | `src/distance.rs:86` |
| `contextra-vector` | `persistence` | `pub use contextra_sys::durable` | `contextra-sys` | `src/persistence/mod.rs:9` |

## 3. Kantenliste

| Von | Nach | prod Fundstellen | prod Symbole | dev Fundstellen | Cargo-Art |
|---|---|---:|---:|---:|---|
| `contextra-engine` | `contextra-types` | 248 | 60 | 183 | normal |
| `contextra-vector` | `contextra-types` | 103 | 29 | 24 | normal? |
| `contextra-store` | `contextra-ports` | 88 | 30 | 202 | normal |
| `contextra-store` | `contextra-types` | 66 | 26 | 168 | normal |
| `contextra-checkpoint` | `contextra-ports` | 58 | 10 | 8 | normal |
| `contextra-engine` | `contextra-ports` | 51 | 23 | 22 | normal |
| `contextra-rank` | `contextra-types` | 39 | 18 | 1 | normal? |
| `contextra-testkit` | `contextra-types` | 35 | 8 | 13 | normal |
| `contextra-infer-http` | `contextra-types` | 34 | 13 | 1 | normal? |
| `contextra-text` | `contextra-types` | 29 | 14 | 138 | normal? |
| `contextra-engine` | `contextra-store` | 28 | 14 | 101 | normal |
| `contextra-graph` | `contextra-ports` | 23 | 18 | 31 | normal |
| `contextra-graph` | `contextra-types` | 23 | 10 | 28 | normal |
| `contextra-engine` | `contextra-graph` | 22 | 18 | 74 | normal |
| `contextra-testkit` | `contextra-ports` | 21 | 16 | 9 | normal |
| `contextra-infer-http` | `contextra-ports` | 16 | 14 | 3 | normal? |
| `contextra-engine` | `contextra-rank` | 14 | 6 | 2 | normal |
| `contextra-vector` | `contextra-simd` | 14 | 14 | 1 | normal |
| `contextra-engine` | `contextra-vector` | 13 | 7 | 125 | normal |
| `contextra-simd` | `contextra-types` | 13 | 6 | 0 | normal? |
| `contextra-text` | `contextra-ports` | 13 | 5 | 112 | normal? |
| `contextra` | `contextra-types` | 9 | 5 | 20 | normal |
| `contextra-store` | `contextra-sys` | 9 | 7 | 1 | normal |
| `contextra` | `contextra-engine` | 7 | 3 | 0 | normal |
| `contextra-engine` | `contextra-text` | 7 | 5 | 66 | normal |
| `contextra-mcp` | `contextra` | 7 | 5 | 10 | normal |
| `contextra-mcp` | `contextra-types` | 7 | 3 | 4 | normal |
| `contextra-gui` | `contextra-types` | 6 | 2 | 1 | normal |
| `contextra-store` | `contextra-crypto` | 6 | 4 | 0 | normal |
| `contextra-vector` | `contextra-ports` | 6 | 4 | 57 | normal? |
| `contextra-vector` | `contextra-sys` | 5 | 4 | 0 | normal? |
| `contextra-engine` | `contextra-checkpoint` | 4 | 3 | 0 | normal |
| `contextra-ports` | `contextra-types` | 3 | 2 | 18 | normal |
| `contextra` | `contextra-ports` | 2 | 2 | 5 | normal |
| `contextra-bench` | `contextra-types` | 2 | 2 | 1 | normal |
| `contextra-cli` | `contextra-gui` | 2 | 2 | 0 | normal? |
| `contextra-crypto` | `contextra-types` | 2 | 1 | 1 | normal |
| `contextra-gui` | `contextra` | 2 | 2 | 2 | normal |
| `contextra-rank` | `contextra-ports` | 2 | 1 | 0 | normal? |
| `contextra-store` | `contextra-sync` | 2 | 2 | 1 | normal |
| `contextra-bench` | `contextra-ports` | 1 | 1 | 1 | normal |
| `contextra-bench` | `contextra-rank` | 1 | 1 | 0 | normal |
| `contextra-bench` | `contextra-vector` | 1 | 1 | 0 | normal |
| `contextra-checkpoint` | `contextra-types` | 1 | 1 | 17 | normal |
| `contextra-cli` | `contextra-ports` | 1 | 1 | 0 | normal |
| `contextra-mcp` | `contextra-ports` | 1 | 1 | 39 | normal |
| `contextra-mcp` | `contextra-rank` | 1 | 1 | 0 | normal |
| `contextra-bench` | `contextra-sys` | 0 | 0 | 1 | dev |
| `contextra-checkpoint` | `contextra-testkit` | 0 | 0 | 5 | dev |
| `contextra-engine` | `contextra-testkit` | 0 | 0 | 1 | dev |
| `contextra-store` | `contextra-testkit` | 0 | 0 | 24 | dev |
| `contextra-sys` | `contextra-testkit` | 0 | 0 | 1 | dev |

## 4. Crates im Detail

### contextra

- Pfad: `crates/contextra` · Zeilen: 3280 · Rust-Dateien: 19 · Ring: 4
- Interne Cargo-Abhängigkeiten: `contextra-engine` (normal), `contextra-ports` (normal), `contextra-types` (normal)

**Ausgehend (Importe aus anderen Workspace-Crates)**

| Ziel | prod | dev | Dateien (prod) | Symbole (prod) | Symbole (nur dev) |
|---|---:|---:|---:|---|---|
| `contextra-types` | 9 | 20 | 5 | `error::ContextraError`×4, `DistanceMetric`×2, `types::domain`, `error::Result`, `ScoredEntry` | `DocId`×3, `ContextraError`×2, `DocId::new`×2, `ContextraError::InvalidInput`, `ScoredDocument` … (+2) |
| `contextra-engine` | 7 | 0 | 2 | `erasure::ErasureConfig`×5, `collection::EmbeddingFingerprint`, `erasure` | – |
| `contextra-ports` | 2 | 5 | 2 | `IdGen`, `TextEmbeddingEngine` | `BoxFuture`×3, `SequentialIdGen`, `StorageEngine` |

**Pro Komponente**

- `(crate-root)` (191 Zeilen)
  - → `contextra-engine`: prod: `collection::EmbeddingFingerprint`, `erasure`
  - → `contextra-types`: prod: `error::ContextraError`, `DistanceMetric`, `types::domain`
- `agent_memory` (385 Zeilen)
  - → `contextra-ports`: prod: `IdGen`
  - → `contextra-types`: prod: `error::ContextraError`
- `boot` (96 Zeilen)
  - → `contextra-types`: prod: `error::ContextraError`
- `builder` (405 Zeilen)
  - → `contextra-engine`: prod: `erasure::ErasureConfig`×5
  - → `contextra-ports`: prod: `TextEmbeddingEngine`
  - → `contextra-types`: prod: `error::ContextraError`, `DistanceMetric`
- `query_rewriter` (249 Zeilen)
  - → `contextra-types`: prod: `error::Result`, `ScoredEntry`
- `examples/embedded_facade.rs` (47 Zeilen)
  - → `contextra-types`: dev: `DistanceMetric`
- `tests/agent_memory_facade.rs` (84 Zeilen)
  - → `contextra-ports`: dev: `BoxFuture`
  - → `contextra-types`: dev: `error::Result`
- `tests/agent_memory_hyperedges.rs` (149 Zeilen)
  - → `contextra-ports`: dev: `BoxFuture`
  - → `contextra-types`: dev: `error::Result`
- `tests/agent_memory_idgen_test.rs` (83 Zeilen)
  - → `contextra-ports`: dev: `BoxFuture`, `SequentialIdGen`
  - → `contextra-types`: dev: `error::Result`
- `tests/llm_query_rewriter.rs` (209 Zeilen)
  - → `contextra-types`: dev: `error::ContextraError`, `ScoredEntry`, `error::Result`
- `tests/type_identity_test.rs` (44 Zeilen)
  - → `contextra-types`: dev: `ContextraError`×2, `DocId`×2, `DocId::new`×2, `DistanceMetric`×2 … (+3)
- `tests/v0_defect_classes.rs` (425 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `DocId`, `domain`

**Öffentliche Schnittstelle** (erreichbar über `pub mod`-Kette oder `pub use`)

- `(crate-root)`
  - 3 fn
    - `fn builder`
    - `fn open` ⚠ fremd: `contextra-types`
    - `fn open_with_config` ⚠ fremd: `contextra-types`
- `agent_memory`
  - 4 struct
    - `struct MemoryId` · 2 Methoden
    - `struct RelationId`
    - `struct Memory`
    - `struct AgentMemory` · 10 Methoden
- `boot`
  - 1 enum, 1 fn
    - `enum BootPhase`
    - `fn execute_boot_sequence` ⚠ fremd: `contextra-types`
- `builder`
  - 1 enum, 1 struct, 1 trait
    - `enum EncryptionMode`
    - `trait ContextraConfigExt` · Methoden: is_encrypted, erasure_config, set_erasure_config
    - `struct ContextraBuilder` · 13 Methoden
- `query_rewriter`
  - 1 struct
    - `struct LlmQueryRewriter` · 5 Methoden
- Zusätzlich 3 `pub`-Items in privaten Modulen ohne Re-Export (nicht Teil der echten API).
- ⚠ Re-Exporte **fremder Crates**: `contextra_engine::collection::EmbeddingFingerprint`, `contextra_types::error::ContextraError`, `contextra_types::DistanceMetric`

**Eingehend (wer nutzt dieses Crate)**

| Nutzer | Symbole prod | Symbole dev |
|---|---|---|
| `contextra-mcp` | `EmbeddingFingerprint`×2, `ChunkWrite`×2, `Contextra`, `chunker::MarkdownChunker::new`, `chunker::ChunkerConfig::default` | – |
| `contextra-gui` | `open`, `ContextraError` | `ContextraConfig::default` |

**Nach außen ungenutzte öffentliche Items (Heuristik, 12 von 13)**: `MemoryId`, `RelationId`, `Memory`, `AgentMemory`, `BootPhase`, `execute_boot_sequence`, `EncryptionMode`, `ContextraConfigExt`, `ContextraBuilder`, `builder`, `open_with_config`, `LlmQueryRewriter`

### contextra-arch-tests

- Pfad: `tests/arch` · Zeilen: 1169 · Rust-Dateien: 2
- Interne Cargo-Abhängigkeiten: keine

**Ausgehend (Importe aus anderen Workspace-Crates)**

Keine.

**Pro Komponente**

Keine Importe aus anderen Workspace-Crates.

**Öffentliche Schnittstelle** (erreichbar über `pub mod`-Kette oder `pub use`)

- `(crate-root)`
  - 3 const, 1 enum, 13 fn, 2 struct
    - `enum Ring`
    - `const RING_TABLE`
    - `const UNSAFE_ISLANDS`
    - `struct Ausnahme`
    - `const ALLOWLIST`
    - `fn parse_datum`
    - `fn ausnahme_gilt`
    - `fn ausnahme_verstoesse`
    - `struct Krate`
    - `fn ring_of`
    - `fn collect_dep_names`
    - `fn load_crates`
    - `fn check_layering`
    - `fn check_capabilities`
    - `fn strip_comments_and_strings`
    - `fn check_unsafe`
    - `fn check_d94_seq_rules`
    - `fn check_store_env_injection`
    - `fn check_d93_expect_reasons`

**Eingehend (wer nutzt dieses Crate)**

Wird von keinem anderen analysierten Workspace-Crate importiert.

**Nach außen ungenutzte öffentliche Items (Heuristik, 19 von 19)**: `Ring`, `RING_TABLE`, `UNSAFE_ISLANDS`, `Ausnahme`, `ALLOWLIST`, `parse_datum`, `ausnahme_gilt`, `ausnahme_verstoesse`, `Krate`, `ring_of`, `collect_dep_names`, `load_crates`, `check_layering`, `check_capabilities`, `strip_comments_and_strings`, `check_unsafe`, `check_d94_seq_rules`, `check_store_env_injection`, `check_d93_expect_reasons`

### contextra-bench

- Pfad: `benchmarks/contextra-bench` · Zeilen: 4170 · Rust-Dateien: 14 · Ring: tooling
- Interne Cargo-Abhängigkeiten: `contextra-sys` (dev), `contextra-engine` (normal), `contextra-ports` (normal), `contextra-rank` (normal), `contextra-store` (normal), `contextra-text` (normal), `contextra-types` (normal), `contextra-vector` (normal)

**Ausgehend (Importe aus anderen Workspace-Crates)**

| Ziel | prod | dev | Dateien (prod) | Symbole (prod) | Symbole (nur dev) |
|---|---:|---:|---:|---|---|
| `contextra-types` | 2 | 1 | 1 | `Result`, `ContextraError::capability_unsupported` | `TxId` |
| `contextra-ports` | 1 | 1 | 1 | `VectorIndex` | `StorageEngine` |
| `contextra-rank` | 1 | 0 | 1 | `RankError` | – |
| `contextra-vector` | 1 | 0 | 1 | `DistanceMetric::Euclidean` | – |
| `contextra-sys` | 0 | 1 | 0 | – | `ensure_fd_limit` |

**Pro Komponente**

- `(crate-root)` (1040 Zeilen)
  - → `contextra-types`: prod: `Result`, `ContextraError::capability_unsupported`
- `ann_benchmarks` (286 Zeilen)
  - → `contextra-ports`: prod: `VectorIndex`
  - → `contextra-vector`: prod: `DistanceMetric::Euclidean`
- `matrix` (196 Zeilen)
  - → `contextra-rank`: prod: `RankError`
- `benches/competitive_kv.rs` (492 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-sys`: dev: `ensure_fd_limit`
  - → `contextra-types`: dev: `TxId`

**Öffentliche Schnittstelle** (erreichbar über `pub mod`-Kette oder `pub use`)

- `adapters`
  - 5 struct, 2 trait
    - `struct BenchmarkDocument`
    - `struct EngineHit`
    - `struct QueryLatencyStats`
    - `trait FullTextEngineAdapter` · Methoden: name, index_batch, search, commit
    - `trait VectorEngineAdapter` · Methoden: name, dimension, insert_vectors, search_knn
    - `struct TantivyAdapterSketch` · 1 Methoden
    - `struct LanceDbAdapterSketch` · 1 Methoden
- `ann_benchmarks`
  - 6 fn, 2 struct
    - `struct AnnBenchResult`
    - `struct EfPoint`
    - `fn generate_synthetic_vectors`
    - `fn compute_ground_truth` ⚠ fremd: `contextra-vector`
    - `fn recall_at_k`
    - `fn run_ann_benchmark`
    - `fn run_ann_benchmark_synthetic_ci`
    - `fn run_ann_benchmark_synthetic`
- `beir_eval`
  - 6 fn, 3 struct
    - `struct BeirDocument`
    - `struct BeirQuery`
    - `struct BeirMetrics`
    - `fn load_beir_corpus`
    - `fn load_beir_queries`
    - `fn ndcg_at_k`
    - `fn map_at_k`
    - `fn recall_at_k`
    - `fn run_beir_eval`
- `compare`
  - 2 fn, 4 struct
    - `struct LongMemEvalMetricsSummary`
    - `struct LocomoMetricsSummary`
    - `struct CombinedMetrics`
    - `struct MetricComparisonResult`
    - `fn compare_metrics`
    - `fn compare_metrics_files`
- `matrix`
  - 1 enum, 6 fn, 2 struct
    - `enum EvaluatedStrategy` · 1 Methoden
    - `struct StrategyMatrixRow`
    - `struct ComparisonMatrixReport`
    - `fn to_rank_items`
    - `fn from_rank_items`
    - `fn to_search_results`
    - `fn fuse_via_rank_rrf` ⚠ fremd: `contextra-rank`
    - `fn fuse_via_rank_weighted_rrf`
    - `fn fuse_via_rank_score_normalized`
- `metrics`
  - 5 fn, 4 struct
    - `struct RelevanceGrade`
    - `struct RankedResult`
    - `struct QueryEvaluation`
    - `struct AggregateMetrics`
    - `fn calculate_recall_at_k`
    - `fn calculate_mrr_at_k`
    - `fn calculate_ndcg_at_k`
    - `fn calculate_latency_percentiles`
    - `fn read_process_rss_bytes`
- `regression_gate`
  - 1 const, 1 fn, 1 struct
    - `const DEFAULT_TOLERANCE_THRESHOLD`
    - `struct RegressionGateResult`
    - `fn run_regression_gate`
- Zusätzlich 7 `pub`-Items in privaten Modulen ohne Re-Export (nicht Teil der echten API).

**Eingehend (wer nutzt dieses Crate)**

Wird von keinem anderen analysierten Workspace-Crate importiert.

**Nach außen ungenutzte öffentliche Items (Heuristik, 51 von 51)**: `BenchmarkDocument`, `EngineHit`, `QueryLatencyStats`, `FullTextEngineAdapter`, `VectorEngineAdapter`, `TantivyAdapterSketch`, `LanceDbAdapterSketch`, `AnnBenchResult`, `EfPoint`, `generate_synthetic_vectors`, `compute_ground_truth`, `recall_at_k`, `run_ann_benchmark`, `run_ann_benchmark_synthetic_ci`, `run_ann_benchmark_synthetic`, `BeirDocument`, `BeirQuery`, `BeirMetrics`, `load_beir_corpus`, `load_beir_queries`, `ndcg_at_k`, `map_at_k`, `recall_at_k`, `run_beir_eval`, `LongMemEvalMetricsSummary`, `LocomoMetricsSummary`, `CombinedMetrics`, `MetricComparisonResult`, `compare_metrics`, `compare_metrics_files` …

**Auffälligkeiten**

- contextra-engine: kein Code-Zugriff gefunden (prüfen: Makro, Feature, cfg, oder entfernen)
- contextra-store: kein Code-Zugriff gefunden (prüfen: Makro, Feature, cfg, oder entfernen)
- contextra-text: kein Code-Zugriff gefunden (prüfen: Makro, Feature, cfg, oder entfernen)

### contextra-checkpoint

- Pfad: `crates/contextra-checkpoint` · Zeilen: 9143 · Rust-Dateien: 28 · Ring: 1
- Interne Cargo-Abhängigkeiten: `contextra-testkit` (dev), `contextra-ports` (normal), `contextra-types` (normal)

**Ausgehend (Importe aus anderen Workspace-Crates)**

| Ziel | prod | dev | Dateien (prod) | Symbole (prod) | Symbole (nur dev) |
|---|---:|---:|---:|---|---|
| `contextra-ports` | 58 | 8 | 4 | `Clock`×20, `StorageEngine`×14, `Vfs`×7, `MetricsSink`×6, `BoxFuture`×3, `SystemClock`×2, `Checkpoint`×2, `ReadGate`×2, `KvPair`, `CheckpointCoordinator` | – |
| `contextra-types` | 1 | 17 | 1 | `Seq` | `Result`×7, `TxId`×4, `ContextraError`×2, `ContextraError::Internal`×2, `TxId::new` … (+1) |
| `contextra-testkit` | 0 | 5 | 0 | – | `InMemoryStorageEngine`×2, `crash_vfs`, `FaultVfs`, `gates::AlwaysRestrictedGate` |

**Pro Komponente**

- `guard` (1105 Zeilen)
  - → `contextra-ports`: prod: `Clock`×9, `StorageEngine`×6, `MetricsSink`×3, `SystemClock` · dev: `MetricsSink`×2, `Clock`
- `hardlink_cloner` (631 Zeilen)
  - → `contextra-ports`: prod: `BoxFuture`×2
  - → `contextra-testkit`: dev: `crash_vfs`
- `manifest` (215 Zeilen)
  - → `contextra-types`: dev: `TxId`
- `orphan` (845 Zeilen)
  - → `contextra-ports`: prod: `Clock`×8, `Vfs`×7, `SystemClock`, `StorageEngine`
  - → `contextra-testkit`: dev: `FaultVfs`
- `store` (1737 Zeilen)
  - → `contextra-ports`: prod: `StorageEngine`×7, `Clock`×3, `MetricsSink`×3, `Checkpoint`×2, `ReadGate`×2, `BoxFuture`, `KvPair`, `CheckpointCoordinator` · dev: `CheckpointCoordinator`×5
  - → `contextra-testkit`: dev: `gates::AlwaysRestrictedGate`
  - → `contextra-types`: prod: `Seq`
- `examples/checkpoint_memvfs.rs` (34 Zeilen)
  - → `contextra-testkit`: dev: `InMemoryStorageEngine`
  - → `contextra-types`: dev: `TxId::new`, `TxId::INTERNAL_BASE`
- `tests/checkpoint_clock_determinism.rs` (178 Zeilen)
  - → `contextra-types`: dev: `TxId`
- `tests/checkpoint_systematic_crash.rs` (225 Zeilen)
  - → `contextra-testkit`: dev: `InMemoryStorageEngine`
- `tests/clock_determinism.rs` (114 Zeilen)
  - → `contextra-types`: dev: `TxId`
- `tests/hardlink_cloner_tests.rs` (217 Zeilen)
  - → `contextra-types`: dev: `Result`×7, `ContextraError`
- `tests/manifest_fault_injection.rs` (82 Zeilen)
  - → `contextra-types`: dev: `TxId`
- `tests/time_travel_correctness.rs` (740 Zeilen)
  - → `contextra-types`: dev: `ContextraError::Internal`×2, `ContextraError`

**Öffentliche Schnittstelle** (erreichbar über `pub mod`-Kette oder `pub use`)

- `manifest`
  - 1 struct
    - `struct CheckpointManifest` *(re-exportiert)* · 2 Methoden
- Zusätzlich 28 `pub`-Items in privaten Modulen ohne Re-Export (nicht Teil der echten API).

**Eingehend (wer nutzt dieses Crate)**

| Nutzer | Symbole prod | Symbole dev |
|---|---|---|
| `contextra-engine` | `InstanceOrphanRegistry`×2, `InstanceOrphanRegistry::new`, `(crate)` | – |

**Nach außen ungenutzte öffentliche Items (Heuristik, 1 von 1)**: `CheckpointManifest`

### contextra-cli

- Pfad: `crates/contextra-cli` · Zeilen: 345 · Rust-Dateien: 3 · Ring: 4
- Interne Cargo-Abhängigkeiten: `contextra` (normal), `contextra-gui` (normal/optional via gui,gui-demo), `contextra-infer-http` (normal), `contextra-mcp` (normal), `contextra-ports` (normal)

**Ausgehend (Importe aus anderen Workspace-Crates)**

| Ziel | prod | dev | Dateien (prod) | Symbole (prod) | Symbole (nur dev) |
|---|---:|---:|---:|---|---|
| `contextra-gui` | 2 | 0 | 1 | `GuiOptions`, `run` | – |
| `contextra-ports` | 1 | 0 | 1 | `EmbeddingProvider` | – |

**Pro Komponente**

- `(crate-root)` (165 Zeilen)
  - → `contextra-gui`: prod: `GuiOptions`, `run`
- `mcp` (180 Zeilen)
  - → `contextra-ports`: prod: `EmbeddingProvider`

**Öffentliche Schnittstelle** (erreichbar über `pub mod`-Kette oder `pub use`)

- `(crate-root)`
  - 1 const, 1 enum, 1 fn, 2 struct
    - `const USAGE`
    - `struct GuiArgs`
    - `struct McpArgs`
    - `enum Command`
    - `fn parse`
- `mcp`
  - 1 fn
    - `fn serve`

**Eingehend (wer nutzt dieses Crate)**

Wird von keinem anderen analysierten Workspace-Crate importiert.

**Nach außen ungenutzte öffentliche Items (Heuristik, 6 von 6)**: `USAGE`, `GuiArgs`, `McpArgs`, `Command`, `parse`, `serve`

**Auffälligkeiten**

- contextra: kein Code-Zugriff gefunden (prüfen: Makro, Feature, cfg, oder entfernen)
- contextra-infer-http: kein Code-Zugriff gefunden (prüfen: Makro, Feature, cfg, oder entfernen)
- contextra-mcp: kein Code-Zugriff gefunden (prüfen: Makro, Feature, cfg, oder entfernen)

### contextra-crypto

- Pfad: `crates/contextra-crypto` · Zeilen: 2988 · Rust-Dateien: 19 · Ring: 0
- Interne Cargo-Abhängigkeiten: `contextra-testkit` (dev), `contextra-ports` (normal), `contextra-types` (normal)

**Ausgehend (Importe aus anderen Workspace-Crates)**

| Ziel | prod | dev | Dateien (prod) | Symbole (prod) | Symbole (nur dev) |
|---|---:|---:|---:|---|---|
| `contextra-types` | 2 | 1 | 1 | `ContextraError`×2 | – |

**Pro Komponente**

- `error` (91 Zeilen)
  - → `contextra-types`: prod: `ContextraError`×2 · dev: `ContextraError`

**Öffentliche Schnittstelle** (erreichbar über `pub mod`-Kette oder `pub use`)

- `crypto`
  - 2 fn, 1 struct
    - `fn hkdf_expand`
    - `fn ledger_mac`
    - `struct KeyManager` · 10 Methoden
- `error`
  - 1 enum, 1 type
    - `type Result`
    - `enum CryptoError` · 1 Methoden ⚠ fremd: `contextra-types`
- `wal_completeness`
  - 1 fn
    - `fn verify_wal_chain_completeness`
- `wal_crypto`
  - 3 struct
    - `struct WalHmac` · 3 Methoden
    - `struct WalEntrySnapshot`
    - `struct IntegrityVerifier` · 9 Methoden
- Zusätzlich 2 `pub`-Items in privaten Modulen ohne Re-Export (nicht Teil der echten API).

**Eingehend (wer nutzt dieses Crate)**

| Nutzer | Symbole prod | Symbole dev |
|---|---|---|
| `contextra-store` | `ledger_mac`×2, `KeyManager`×2, `hkdf_expand`, `crypto::KeyManager` | – |

**Nach außen ungenutzte öffentliche Items (Heuristik, 6 von 9)**: `Result`, `CryptoError`, `verify_wal_chain_completeness`, `WalHmac`, `WalEntrySnapshot`, `IntegrityVerifier`

**Auffälligkeiten**

- contextra-ports: kein Code-Zugriff gefunden (prüfen: Makro, Feature, cfg, oder entfernen)
- contextra-testkit: kein Code-Zugriff gefunden (prüfen: Makro, Feature, cfg, oder entfernen)

### contextra-e2e

- Pfad: `tests/e2e` · Zeilen: 595 · Rust-Dateien: 2
- Interne Cargo-Abhängigkeiten: keine

**Ausgehend (Importe aus anderen Workspace-Crates)**

Keine.

**Pro Komponente**

Keine Importe aus anderen Workspace-Crates.

**Öffentliche Schnittstelle** (erreichbar über `pub mod`-Kette oder `pub use`)

- `(crate-root)`
  - 9 fn, 2 struct, 1 type
    - `type Res`
    - `fn ensure`
    - `fn fixtures`
    - `fn contextra_bin`
    - `fn cli_command`
    - `fn cli`
    - `fn cli_search`
    - `fn hits`
    - `fn containing`
    - `fn is_degraded`
    - `struct Mcp` · 2 Methoden
    - `struct FakeOllama` · 2 Methoden

**Eingehend (wer nutzt dieses Crate)**

Wird von keinem anderen analysierten Workspace-Crate importiert.

**Nach außen ungenutzte öffentliche Items (Heuristik, 12 von 12)**: `Res`, `ensure`, `fixtures`, `contextra_bin`, `cli_command`, `cli`, `cli_search`, `hits`, `containing`, `is_degraded`, `Mcp`, `FakeOllama`

### contextra-engine

- Pfad: `crates/contextra-engine` · Zeilen: 28181 · Rust-Dateien: 141 · Ring: 3
- Interne Cargo-Abhängigkeiten: `contextra-testkit` (dev), `contextra-checkpoint` (normal), `contextra-graph` (normal), `contextra-ports` (normal), `contextra-rank` (normal), `contextra-store` (normal), `contextra-text` (normal), `contextra-types` (normal), `contextra-vector` (normal)

**Ausgehend (Importe aus anderen Workspace-Crates)**

| Ziel | prod | dev | Dateien (prod) | Symbole (prod) | Symbole (nur dev) |
|---|---:|---:|---:|---|---|
| `contextra-types` | 248 | 183 | 40 | `ContextraError::invalid_input`×54, `EntityId`×15, `HybridQuery`×13, `MAX_SEARCH_K`×11, `Result`×10, `domain::MemoryLink`×9, `ImportanceScore::new`×8, `ContextraError::Internal`×7, `EntityId::from_key`×7, `ContextraError::Serialization`×6 … (+50) | `ContextraError::from`×10, `ContextraError::LimitExceeded`×2, `FusionWeights::new`×2, `domain::LinkRelation::Elaborates`×2, `FilterExpr::Eq`×2 … (+10) |
| `contextra-ports` | 51 | 22 | 24 | `MetricsSink`×9, `StorageEngine`×6, `erasure`×6, `ErasureLayer`×5, `Clock`×3, `VectorIndexStats`×2, `Reranker`×2, `DriftStatusProvider`×2, `observer`×2, `VectorIndex` … (+13) | `Clock::now_unix_nanos` |
| `contextra-store` | 28 | 101 | 12 | `LsmStorage`×8, `SystemPressure`×4, `tenant_codec::TenantScopedStorage`×3, `PressureLevel::Critical`×2, `tenant_codec::TenantScopedStorage::new`×2, `txn::buffer::TxBuffer`, `PressureLevel::Normal`, `PressureLevel::Elevated`, `LsmConfig`, `io_budget::StoreIoBudget` … (+4) | `lsm`×11, `txn::buffer::TxBufferConfig`×2, `txn::buffer::IndexOp` |
| `contextra-graph` | 22 | 74 | 7 | `hyperedge::HyperEdgeId`×2, `percolation::PercolationConfig`×2, `CsrGraph::load_from_storage`×2, `hyperedge::HyperEdge`×2, `cascade_invalidate_edges_for_superseded_doc`, `percolation::compute_percolation_health`, `percolation::should_trigger_rebonding`, `percolation::find_rebonding_candidates`, `CsrGraph`, `hyperedge::HyperEdgeId::new` … (+8) | `csr::CsrGraph`×15, `csr`, `CsrGraph::new` |
| `contextra-rank` | 14 | 2 | 4 | `SearchResult`×8, `IsotonicCalibrator`×2, `fusion`, `fusion::fuse_search_results_with_strategy`, `fusion::fuse_search_results_with_signal_strategies`, `fusion::fuse_signals` | – |
| `contextra-vector` | 13 | 125 | 10 | `HnswIndex`×4, `hnsw::HnswIndex`×2, `casting::f64_to_usize`×2, `DocId`×2, `acorn::FilteredIndex`, `HnswConfig`, `HnswErasure::new` | `DistanceMetric::Cosine`×7, `hnsw::HnswConfig::default`, `hnsw::HnswIndex::try_new`, `acorn`, `DocId::try_from` … (+1) |
| `contextra-text` | 7 | 66 | 5 | `inverted::InvertedIndex`×2, `Language`×2, `TextErasure::new`, `TextErasureConfig::default`, `TextTxSource` | `Language::English`×62, `Language::German`×4 |
| `contextra-checkpoint` | 4 | 0 | 3 | `InstanceOrphanRegistry`×2, `InstanceOrphanRegistry::new`, `(crate)` | – |
| `contextra-testkit` | 0 | 1 | 0 | – | `InMemoryStorageEngine` |

**Pro Komponente**

- `(crate-root)` (346 Zeilen)
  - → `contextra-checkpoint`: prod: `(crate)`, `InstanceOrphanRegistry`
  - → `contextra-ports`: prod: `MetricsSink`×3, `StorageEngine`, `TextEmbeddingEngine`, `VectorDeleteMode`, `DriftStatusProvider`, `VectorIndexStats`, `StorageStats`
  - → `contextra-rank`: prod: `IsotonicCalibrator`
  - → `contextra-store`: prod: `lsm::DurabilityMode`, `LsmStorage`, `LsmConfig::default_max_ram_mb`, `tenant_codec::TenantScopedStorage`
  - → `contextra-text`: prod: `Language`
  - → `contextra-types`: prod: `DistanceMetric`×2, `TenantId`, `DistanceMetric::Cosine`
  - → `contextra-vector`: prod: `HnswIndex`
- `adapters` (54 Zeilen)
  - → `contextra-text`: prod: `inverted::InvertedIndex`
- `backends` (28 Zeilen)
  - → `contextra-store`: prod: `LsmStorage`
  - → `contextra-vector`: prod: `HnswIndex`
- `background_workers` (1164 Zeilen)
  - → `contextra-graph`: prod: `hyperedge::HyperEdgeId` · dev: `CsrGraph`×8, `hyperedge::HyperEdgeId`
  - → `contextra-ports`: prod: `StorageEngine`×2, `VectorIndex`, `Clock`, `SystemClock::new` · dev: `SystemClock::new`, `Clock::now_unix_nanos`
  - → `contextra-store`: prod: `txn::buffer::TxBuffer` · dev: `LsmStorage`×8, `LsmConfig`×8, `txn::buffer::TxBuffer`×2, `txn::buffer::TxBufferConfig`×2 … (+1)
  - → `contextra-text`: dev: `Language::English`×8
  - → `contextra-types`: prod: `Result`×4, `TxId` · dev: `Result`×2, `ContextraError::Internal`
  - → `contextra-vector`: prod: `hnsw::HnswIndex`×2 · dev: `HnswIndex`×8, `HnswConfig`×8, `hnsw::HnswConfig::default`, `hnsw::HnswIndex::try_new`
- `chunker` (1371 Zeilen)
  - → `contextra-vector`: prod: `casting::f64_to_usize`
- `collection` (11622 Zeilen)
  - → `contextra-graph`: prod: `percolation::PercolationConfig`×2, `cascade_invalidate_edges_for_superseded_doc`, `percolation::compute_percolation_health`, `percolation::should_trigger_rebonding`, `percolation::find_rebonding_candidates`, `CsrGraph`, `hyperedge::HyperEdgeId`, `hyperedge::HyperEdgeId::new`, `hyperedge::RoleBinding`, `hyperedge::RoleBinding::new` … (+5) · dev: `CsrGraph`×38, `csr::CsrGraph`×15, `csr`, `percolation::PercolationConfig`
  - → `contextra-ports`: prod: `VectorIndexStats`, `GraphIndex`, `Reranker`, `StorageEngine` · dev: `StorageStats`×5, `StorageEngine`×3, `TextEmbeddingEngine`, `BoxFuture`
  - → `contextra-store`: prod: `SystemPressure`×3, `PressureLevel::Critical`×2, `PressureLevel::Normal`, `PressureLevel::Elevated`, `LsmStorage` · dev: `LsmStorage`×34, `LsmConfig`×33, `lsm`×10
  - → `contextra-text`: prod: `inverted::InvertedIndex`, `Language` · dev: `Language::English`×49, `Language::German`×4
  - → `contextra-types`: prod: `ContextraError::invalid_input`×41, `HybridQuery`×12, `MAX_SEARCH_K`×11, `EntityId`×11, `domain::MemoryLink`×9, `ImportanceScore::new`×8, `ContextraError::Internal`×7, `EntityId::from_key`×7, `DecayFunction::None`×6, `Entity::new`×5 … (+36) · dev: `Result`×26, `ContextraError::InvalidInput`×15, `ContextraError::from`×10, `MAX_SEARCH_K`×4 … (+27)
  - → `contextra-vector`: prod: `DocId`×2, `HnswIndex`, `acorn::FilteredIndex`, `casting::f64_to_usize` · dev: `HnswIndex`×43, `HnswConfig`×43, `DistanceMetric::Cosine`
- `contextra_impl` (1155 Zeilen)
  - → `contextra-checkpoint`: prod: `InstanceOrphanRegistry`, `InstanceOrphanRegistry::new`
  - → `contextra-graph`: prod: `CsrGraph::load_from_storage`×2, `GraphErasure::new`
  - → `contextra-ports`: prod: `ErasureLayer`×3, `MetricsSink`×3, `erasure::DocScope`, `StorageEngine`, `Reranker`, `NoopMetricsSink`, `DriftStatusProvider`
  - → `contextra-rank`: prod: `IsotonicCalibrator`
  - → `contextra-store`: prod: `LsmStorage`×3, `tenant_codec::TenantScopedStorage`×2, `tenant_codec::TenantScopedStorage::new`×2, `LsmConfig`
  - → `contextra-text`: prod: `TextErasure::new`, `TextErasureConfig::default`
  - → `contextra-types`: prod: `ContextraError::invalid_input`×8, `EntityId`×4, `ContextraError::Erased`×3, `FusionWeights`×2, `ErasureState`, `ContextraError::Transaction`, `MemoryType`, `GraphTraversalStrategy`, `HybridQuery`, `Result` · dev: `Result`×3
  - → `contextra-vector`: prod: `HnswConfig`, `HnswErasure::new`
- `decay_controller` (172 Zeilen)
  - → `contextra-ports`: prod: `Clock`
- `erasure` (1652 Zeilen)
  - → `contextra-ports`: prod: `erasure`×6, `ErasureLayer`×2, `observer`×2, `scanner::WitnessLayer`, `StorageEngine`, `ErasureObserver`, `BoxFuture`, `scanner`, `SeededRng::new`
  - → `contextra-store`: prod: `LsmStorage`×2, `io_budget::StoreIoBudget`, `SystemPressure`, `txn::ReapPolicy`, `txn::SnapshotRegistry`
  - → `contextra-text`: prod: `TextTxSource`
  - → `contextra-types`: prod: `TenantId`×2, `ErasureError`, `ErasureReason`, `AwaitLevel`, `ErasurePolicy`, `ErasureReason::UserRequest`, `AwaitLevel::default`, `ContextraError`, `ErasureId`
- `export` (347 Zeilen)
  - → `contextra-types`: prod: `TxId::new` · dev: `DocId::from_key`×4
- `extraction` (556 Zeilen)
  - → `contextra-ports`: prod: `LlmTextGenerator`
- `filter` (388 Zeilen)
  - → `contextra-types`: prod: `ContextraError::invalid_input`×2, `ContextraError` · dev: `ContextraError::InvalidInput`×2
- `fusion` (63 Zeilen)
  - → `contextra-rank`: prod: `fusion`, `fusion::fuse_search_results_with_strategy`, `fusion::fuse_search_results_with_signal_strategies`, `fusion::fuse_signals`
  - → `contextra-types`: prod: `FusionWeights`, `DEFAULT_RRF_WEIGHTS`, `FusionStrategy`, `SignalFusionStrategies`
- `import` (129 Zeilen)
  - → `contextra-types`: prod: `ContextraError::invalid_input`×3, `ContextraError::Serialization`×2, `Result`
- `metrics_names` (66 Zeilen)
  - → `contextra-ports`: prod: `MetricsSink`×3
- `temporal_filter` (343 Zeilen)
  - → `contextra-ports`: prod: `Clock`
  - → `contextra-rank`: prod: `SearchResult`×8 · dev: `SearchResult`×2
  - → `contextra-types`: prod: `TxId`
- `transaction` (976 Zeilen)
  - → `contextra-graph`: prod: `hyperedge::HyperEdge`×2 · dev: `CsrGraph`
  - → `contextra-store`: dev: `LsmStorage`, `LsmConfig`
  - → `contextra-text`: dev: `Language::English`
  - → `contextra-types`: dev: `DocId`×2, `EntityId`
  - → `contextra-vector`: prod: `HnswIndex` · dev: `HnswIndex`, `HnswConfig`
- `tests/auto_extraction_runtime_mode.rs` (236 Zeilen)
  - → `contextra-types`: dev: `Result`
- `tests/auto_extraction_wiring.rs` (297 Zeilen)
  - → `contextra-types`: dev: `EntityId::from_key`×5
- `tests/auto_triple_extraction.rs` (124 Zeilen)
  - → `contextra-types`: dev: `EntityId::from_key`×2
- `tests/chunker_golden_tests.rs` (625 Zeilen)
  - → `contextra-types`: dev: `DocId`
- `tests/chunker_hardening_tests.rs` (164 Zeilen)
  - → `contextra-types`: dev: `DocId`
- `tests/chunker_robustness.rs` (71 Zeilen)
  - → `contextra-types`: dev: `DocId`
- `tests/collection_tenant_isolation_veto_f10.rs` (26 Zeilen)
  - → `contextra-types`: dev: `DocId`
- `tests/commit_crash_consistency.rs` (293 Zeilen)
  - → `contextra-graph`: dev: `CsrGraph`
  - → `contextra-text`: dev: `Language::English`
  - → `contextra-vector`: dev: `HnswIndex`, `HnswConfig`
- `tests/crud_error_robustness.rs` (111 Zeilen)
  - → `contextra-types`: dev: `ContextraError`, `Result`
- `tests/decay_and_expiry.rs` (165 Zeilen)
  - → `contextra-ports`: dev: `Clock`
  - → `contextra-types`: dev: `Result`×2, `MemoryType`
- `tests/document_lifecycle.rs` (195 Zeilen)
  - → `contextra-types`: dev: `domain::LinkRelation`, `DocId`, `FusionWeights::new`
- `tests/engine_commit_crash_points.rs` (234 Zeilen)
  - → `contextra-graph`: dev: `CsrGraph`
  - → `contextra-text`: dev: `Language::English`
  - → `contextra-vector`: dev: `HnswIndex`, `HnswConfig`
- `tests/engine_recovery_crash_windows.rs` (261 Zeilen)
  - → `contextra-graph`: dev: `CsrGraph`
  - → `contextra-text`: dev: `Language::English`
  - → `contextra-vector`: dev: `HnswIndex`, `HnswConfig`
- `tests/export_import_roundtrip.rs` (97 Zeilen)
  - → `contextra-types`: dev: `ContextraError`, `Result`
- `tests/filter_metadata_eval.rs` (112 Zeilen)
  - → `contextra-types`: dev: `FilterExpr`, `Result`
- `tests/hybrid_adaptive_overfetch.rs` (140 Zeilen)
  - → `contextra-graph`: dev: `CsrGraph`
  - → `contextra-vector`: dev: `DistanceMetric::Cosine`
- `tests/hybrid_pathrag_snapshot.rs` (118 Zeilen)
  - → `contextra-graph`: dev: `CsrGraph`
  - → `contextra-vector`: dev: `DistanceMetric::Cosine`
- `tests/hybrid_query_fusion.rs` (101 Zeilen)
  - → `contextra-types`: dev: `Result`
- `tests/hybrid_signal_failure_semantics.rs` (116 Zeilen)
  - → `contextra-graph`: dev: `CsrGraph`
  - → `contextra-vector`: dev: `DistanceMetric::Cosine`
- `tests/invariant_determinism.rs` (87 Zeilen)
  - → `contextra-types`: dev: `Result`×2
- `tests/invariant_durability.rs` (117 Zeilen)
  - → `contextra-types`: dev: `Result`
- `tests/invariant_isolation.rs` (135 Zeilen)
  - → `contextra-types`: dev: `Result`, `ContextraError::Internal`
- `tests/invariant_tenant_isolation.rs` (130 Zeilen)
  - → `contextra-types`: dev: `Result`×2
- `tests/metrics_instrumentation.rs` (209 Zeilen)
  - → `contextra-ports`: dev: `MetricsSink`
  - → `contextra-types`: dev: `Result`×5
- `tests/multi_index_transaction.rs` (112 Zeilen)
  - → `contextra-types`: dev: `Result`
- `tests/query_builder_scope_acorn.rs` (258 Zeilen)
  - → `contextra-graph`: dev: `CsrGraph`
  - → `contextra-vector`: dev: `DistanceMetric::Cosine`×2, `DocId`×2, `acorn`, `DocId::try_from`
- `tests/query_builder_time_travel.rs` (88 Zeilen)
  - → `contextra-types`: dev: `Result`
- `tests/rule_based_extraction_determinism.rs` (179 Zeilen)
  - → `contextra-types`: dev: `Result`
- `tests/ssi_read_path_coverage.rs` (177 Zeilen)
  - → `contextra-graph`: dev: `CsrGraph::new`
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-testkit`: dev: `InMemoryStorageEngine`
  - → `contextra-text`: dev: `Language::English`
  - → `contextra-types`: dev: `domain::LinkRelation::Elaborates`
  - → `contextra-vector`: dev: `HnswIndex::try_new`, `HnswConfig`, `DistanceMetric::Cosine`
- `tests/supersedes_semantics.rs` (289 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId::new`×2, `domain::LinkRelation`, `DocId`
- `tests/tenant_collection_handle_sharing.rs` (76 Zeilen)
  - → `contextra-types`: dev: `Result`×2, `TenantId`
- `tests/tenant_index_persistence_reload.rs` (128 Zeilen)
  - → `contextra-types`: dev: `Result`×2, `TenantId`, `ContextraError::Erased`, `ErasureState::Completed`
- `tests/tenant_policy_required.rs` (65 Zeilen)
  - → `contextra-types`: dev: `Result`×2
- `tests/tenant_wrapper_coverage.rs` (213 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `Result`
- `tests/tx_fault_injection.rs` (230 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`, `VectorIndex`
  - → `contextra-types`: dev: `Result`×6
- `tests/tx_recovery_and_erasure.rs` (246 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`, `VectorIndex`
  - → `contextra-types`: dev: `Result`×6
- `tests/v0_red_hypotheses.rs` (383 Zeilen)
  - → `contextra-graph`: dev: `CsrGraph`
  - → `contextra-store`: dev: `lsm`
  - → `contextra-types`: dev: `FilterExpr::Eq`×2
- `tests/write_skew_via_engine_api.rs` (213 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `Result`×2, `ContextraError`

**Öffentliche Schnittstelle** (erreichbar über `pub mod`-Kette oder `pub use`)

- `(crate-root)`
  - 2 enum, 5 struct, 2 type
    - `type ConsolidationLauncher` ⚠ fremd: `contextra-store`
    - `struct Document`
    - `struct ContextraStats` ⚠ fremd: `contextra-ports`
    - `struct CommunityDetectionConfig`
    - `enum EmbeddingBackend`
    - `enum TenantPolicy`
    - `struct ContextraConfig` · 4 Methoden ⚠ fremd: `contextra-ports`, `contextra-store`, `contextra-types`
    - `type TenantCollectionMap` ⚠ fremd: `contextra-store`, `contextra-types`
    - `struct Contextra` · 2 Methoden
- `adapters`
  - 1 struct
    - `struct Bm25Scorer` · 1 Methoden
- `backends`
  - 1 struct, 1 trait
    - `trait Backends`
    - `struct DefaultBackends`
- `background_workers`
  - 1 fn
    - `fn start_decay_cleanup_worker` *(re-exportiert)* ⚠ fremd: `contextra-ports`
- `chunker`
  - 1 fn, 2 struct
    - `struct ChunkerConfig` *(re-exportiert)*
    - `fn estimate_tokens` *(re-exportiert)*
    - `struct MarkdownChunker` · 3 Methoden
- `collection`
  - 4 const, 1 enum, 4 fn, 9 struct
    - `struct ChunkWrite` *(re-exportiert)*
    - `const MAX_SCAN_RESULTS` *(re-exportiert)*
    - `struct EmbeddingFingerprint`
    - `fn sorted_unique_shards`
    - `struct PercolationResult`
    - `struct CollectionConfig`
    - `struct StoredDocument`
    - `struct StoredDocumentMeta`
    - `fn compute_default_importance` ⚠ fremd: `contextra-types`
    - `fn ensure_importance_metadata`
    - `fn extract_effective_importance`
    - `struct Collection` · 34 Methoden ⚠ fremd: `contextra-store`, `contextra-vector`
    - `const METRIC_SEARCH_LATENCY_VECTOR`
    - `const METRIC_SEARCH_LATENCY_TEXT`
    - `const METRIC_SEARCH_LATENCY_GRAPH`
    - `struct ScopeConstraint` *(re-exportiert)* · 2 Methoden ⚠ fremd: `contextra-types`
    - `enum SearchStrategy` *(re-exportiert)* · 3 Methoden ⚠ fremd: `contextra-types`
    - `struct SignalWeights` *(re-exportiert)* · 1 Methoden
- `decay_controller`
  - 3 struct
    - `struct DecaySignalInputs`
    - `struct DecayControllerConfig`
    - `struct AdaptiveDecayController` · 11 Methoden
- `erasure`
  - 2 enum, 15 struct
    - `struct KernelProgress`
    - `struct TokenCancel`
    - `struct EngineIoBudget` · 3 Methoden
    - `struct ObserverFn`
    - `struct EpochCache` · 6 Methoden
    - `struct ErasureConfig`
    - `struct EraseOptions` ⚠ fremd: `contextra-types`
    - `struct JobSched`
    - `enum DriveOutcome`
    - `struct ErasureRuntimeInner` ⚠ fremd: `contextra-store`, `contextra-types`
    - `struct ErasureRuntime` · 3 Methoden
    - `enum LayerOrder`
    - `struct LayerRegistry` · 8 Methoden
    - `struct ScopeResolverImpl` · 4 Methoden
    - `struct EngineTextTxSource` · 1 Methoden
    - `struct EraseHandle`
    - `struct ErasePlanSummary`
- `export`
  - 1 const, 4 struct
    - `const SCHEMA_VERSION_V1`
    - `struct ExportDocumentV1`
    - `struct ExportCollectionV1`
    - `struct ExportMemoryV1`
    - `struct ExportRelationV1`
- `extraction`
  - 2 const, 1 enum, 4 fn, 4 struct, 1 trait
    - `trait EntityExtractor` · Methoden: extract_triples
    - `struct OpenIeExtractor`
    - `fn create_extractor`
    - `fn extract_triples_for_mode`
    - `fn extract_triples_for_config`
    - `fn extract_triples` ⚠ fremd: `contextra-ports`
    - `const MAX_EXTRACTION_TEXT_LENGTH`
    - `const MAX_EXTRACTED_TRIPLES`
    - `struct RuleBasedExtractor` · 2 Methoden
    - `struct ExtractedTriple`
    - `struct EntityExtractionConfig`
    - `enum ExtractorMode`
- `filter`
  - 2 const, 2 enum, 2 fn
    - `const MAX_FILTER_DEPTH`
    - `const MAX_FILTER_NODES`
    - `fn validate_filter_expr_bounds`
    - `fn extract_memory_type`
    - `enum FilterOp`
    - `enum MetadataFilter` · 2 Methoden
- `fusion`
  - 4 fn
    - `fn weights_to_signal_factors` ⚠ fremd: `contextra-types`
    - `fn fuse_search_results_with_strategy` ⚠ fremd: `contextra-types`
    - `fn fuse_search_results_with_signal_strategies` ⚠ fremd: `contextra-types`
- `import`
  - 1 const, 1 struct
- `metrics_names`
  - 9 const, 3 fn
- `orchestration`
  - 8 struct, 1 trait
- `temporal_filter`
  - 5 fn, 1 struct, 1 type
- `transaction`
  - 1 struct
  - … 32 weitere Items nicht aufgelistet (`--max-items`)
- Zusätzlich 36 `pub`-Items in privaten Modulen ohne Re-Export (nicht Teil der echten API).
- ⚠ Re-Exporte **fremder Crates**: `contextra_types::AutoExtractionMode`, `contextra_graph::percolation::PercolationConfig`, `contextra_ports::TextEmbeddingEngine`, `contextra_ports::VectorDeleteMode`, `contextra_store::lsm::DurabilityMode`, `contextra_checkpoint`, `contextra_text::Language`, `contextra_ports::DriftStatusProvider`, `contextra_types::DistanceMetric`

**Eingehend (wer nutzt dieses Crate)**

| Nutzer | Symbole prod | Symbole dev |
|---|---|---|
| `contextra` | `erasure::ErasureConfig`×5, `collection::EmbeddingFingerprint`, `erasure` | – |

**Nach außen ungenutzte öffentliche Items (Heuristik, 110 von 112)**: `Bm25Scorer`, `Backends`, `DefaultBackends`, `start_decay_cleanup_worker`, `ChunkerConfig`, `estimate_tokens`, `MarkdownChunker`, `ChunkWrite`, `MAX_SCAN_RESULTS`, `sorted_unique_shards`, `PercolationResult`, `CollectionConfig`, `StoredDocument`, `StoredDocumentMeta`, `compute_default_importance`, `ensure_importance_metadata`, `extract_effective_importance`, `Collection`, `METRIC_SEARCH_LATENCY_VECTOR`, `METRIC_SEARCH_LATENCY_TEXT`, `METRIC_SEARCH_LATENCY_GRAPH`, `ScopeConstraint`, `SearchStrategy`, `SignalWeights`, `DecaySignalInputs`, `DecayControllerConfig`, `AdaptiveDecayController`, `KernelProgress`, `TokenCancel`, `EngineIoBudget` …

### contextra-graph

- Pfad: `crates/contextra-graph` · Zeilen: 20005 · Rust-Dateien: 92 · Ring: 0
- Interne Cargo-Abhängigkeiten: `contextra-graph` (dev), `contextra-ports` (normal), `contextra-types` (normal)

**Ausgehend (Importe aus anderen Workspace-Crates)**

| Ziel | prod | dev | Dateien (prod) | Symbole (prod) | Symbole (nur dev) |
|---|---:|---:|---:|---|---|
| `contextra-ports` | 23 | 31 | 6 | `BoxFuture`×4, `graph::HyperEdgeId::new`×2, `GraphIndex`×2, `StorageEngine`, `GraphIndex::personalized_page_rank_at`, `GraphIndex::rollback_to_tx`, `graph::RoleBinding`, `graph::HyperEdgeId`, `graph::GraphMutationError`, `graph::GraphMutationError::LockAcquisitionTimeout` … (+8) | `erasure::Bytes`×3, `graph_index::GraphIndex` |
| `contextra-types` | 23 | 28 | 12 | `EntityId`×7, `TxId`×3, `ContextraError::InvalidInput`×2, `Edge`×2, `Edge::new`×2, `PprConfig`×2, `Result`×2, `MemoryLink`, `LinkRelation::Supersedes`, `DocId` | `Entity::new`×13, `PprAlgorithm::Auto`×4 |

**Pro Komponente**

- `cascade` (804 Zeilen)
  - → `contextra-ports`: dev: `GraphIndex`
  - → `contextra-types`: prod: `ContextraError::InvalidInput`×2 · dev: `Entity::new`×10, `Edge`
- `community` (1301 Zeilen)
  - → `contextra-ports`: dev: `GraphIndex`
- `csr` (6505 Zeilen)
  - → `contextra-ports`: prod: `BoxFuture`×4, `graph::HyperEdgeId::new`×2, `StorageEngine`, `GraphIndex::personalized_page_rank_at`, `GraphIndex::rollback_to_tx`, `graph::RoleBinding`, `graph::HyperEdgeId`, `graph::GraphMutationError`, `graph::GraphMutationError::LockAcquisitionTimeout`, `graph::GraphMutationError::RoleBindingInvalid` … (+6) · dev: `GraphIndex`×3
  - → `contextra-types`: prod: `EntityId`×5, `Edge`×2, `Edge::new`×2, `PprConfig`×2, `Result`×2, `TxId`×2, `MemoryLink`, `LinkRelation::Supersedes` · dev: `Result`
- `erasure` (590 Zeilen)
  - → `contextra-ports`: dev: `erasure::Bytes`×3
  - → `contextra-types`: prod: `TxId` · dev: `Entity::new`×3, `Edge::new`×2
- `hyperedge` (571 Zeilen)
  - → `contextra-ports`: prod: `graph`
- `path_rag` (1121 Zeilen)
  - → `contextra-types`: prod: `DocId`, `EntityId`
- `percolation` (274 Zeilen)
  - → `contextra-ports`: prod: `GraphIndex`×2 · dev: `GraphIndex`
  - → `contextra-types`: prod: `EntityId`
- `ppr` (2980 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`×3, `GraphIndex`×2
- `benches/csr_traversal_bench.rs` (276 Zeilen)
  - → `contextra-ports`: dev: `GraphIndex`
  - → `contextra-types`: dev: `Edge::new`×2
- `examples/isolated_graph_traversal.rs` (54 Zeilen)
  - → `contextra-ports`: dev: `GraphIndex`
- `tests/algorithm_test_doubles.rs` (55 Zeilen)
  - → `contextra-types`: dev: `EntityId`
- `tests/community_hyperedges_included_flag.rs` (127 Zeilen)
  - → `contextra-ports`: dev: `GraphIndex`
- `tests/dangling_nodes_audit_test.rs` (246 Zeilen)
  - → `contextra-ports`: dev: `GraphIndex`
  - → `contextra-types`: dev: `PprAlgorithm::Auto`×3
- `tests/delta_equivalence.rs` (51 Zeilen)
  - → `contextra-ports`: dev: `GraphIndex`
- `tests/golden_ports_type_compatibility.rs` (60 Zeilen)
  - → `contextra-types`: dev: `EntityId`
- `tests/graph_collection_mutation_trait_test.rs` (69 Zeilen)
  - → `contextra-ports`: dev: `graph`
- `tests/hyperedge_cascade_crash_recovery.rs` (148 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
- `tests/hyperedge_cascade_queue_persistence.rs` (69 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
- `tests/hyperedge_memory_budget.rs` (96 Zeilen)
  - → `contextra-types`: dev: `EntityId`
- `tests/hyperedge_payload_sharing.rs` (38 Zeilen)
  - → `contextra-types`: dev: `EntityId`
- `tests/hyperedge_persistence_survives_restart.rs` (100 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
- `tests/integration_graph.rs` (117 Zeilen)
  - → `contextra-ports`: dev: `GraphIndex`
- `tests/leiden_reference_validation.rs` (155 Zeilen)
  - → `contextra-ports`: dev: `GraphIndex`
- `tests/path_rag_at_snapshot.rs` (311 Zeilen)
  - → `contextra-ports`: dev: `GraphIndex`
- `tests/ppr_alloc_test.rs` (121 Zeilen)
  - → `contextra-types`: dev: `PprAlgorithm::Auto`
- `tests/ppr_reference_validation.rs` (266 Zeilen)
  - → `contextra-ports`: dev: `GraphIndex`
- `tests/ppr_snapshot_isolation.rs` (356 Zeilen)
  - → `contextra-ports`: dev: `GraphIndex`
- `tests/ppr_strategy_equivalence.rs` (98 Zeilen)
  - → `contextra-ports`: dev: `graph_index::GraphIndex`
- `tests/proptest_csr_invariants.rs` (334 Zeilen)
  - → `contextra-ports`: dev: `GraphIndex`
- `tests/source_doc_ids_populated.rs` (154 Zeilen)
  - → `contextra-ports`: dev: `GraphIndex`
- `tests/star_expansion_equals_clique.rs` (48 Zeilen)
  - → `contextra-types`: dev: `EntityId`

**Öffentliche Schnittstelle** (erreichbar über `pub mod`-Kette oder `pub use`)

- `arc_slice`
  - 1 struct
    - `struct ArcSlice` · 8 Methoden
- `cascade`
  - 2 const, 4 fn, 2 struct
    - `const MAX_HYPEREDGE_CASCADE_FANOUT`
    - `struct CascadeInvalidationReport`
    - `fn cascade_invalidate_edges_for_superseded_doc`
    - `const CASCADE_QUEUE_PREFIX`
    - `struct HyperedgeCascadeReport`
    - `fn topological_sort_hyperedge_closure`
    - `fn cascade_invalidate_hyperedges_for_superseded_doc`
    - `fn verify_doc_hyperedge_deletion_completeness`
- `community`
  - 1 fn, 4 struct
    - `struct CommunityDetectionConfig`
    - `struct VirtualHyperedgeNode` · 1 Methoden
    - `struct StarExpansionIterator` · 2 Methoden
    - `struct CommunityAssignment`
    - `fn detect_communities`
- `csr`
  - 2 struct
    - `struct CsrGraph` *(re-exportiert)* · 15 Methoden
    - `struct MemoryEstimate` *(re-exportiert)* · 1 Methoden
- `erasure`
  - 2 struct
    - `struct GraphScanner` · 1 Methoden
    - `struct GraphErasure` · 1 Methoden
- `error`
  - 2 enum, 1 type
    - `type Result`
    - `enum GraphError`
    - `enum GraphMutationError`
- `hyperedge`
  - 2 const, 2 fn, 3 struct
    - `const HYPEREDGE_PREFIX`
    - `const HYPEREDGE_BY_ENTITY_PREFIX`
    - `fn star_weight`
    - `struct HyperEdge` · 9 Methoden
    - `struct HyperEdgeView` · 1 Methoden
    - `fn sort_dedup_entities`
    - `struct ConsolidationNodesGuard` · 4 Methoden
- `path_rag`
  - 1 const, 1 fn, 5 struct, 1 trait
    - `struct GraphPath` ⚠ fremd: `contextra-types`
    - `trait PathGraph` · Methoden: neighbors_with_weights, predecessors_with_weights, hyperedges_for_entity, get_hyperedge, hyperedge_participants
    - `struct PprParams`
    - `fn forward_push_ppr` ⚠ fremd: `contextra-types`
    - `const DEFAULT_SUFFICIENCY_THRESHOLD`
    - `struct PathRAGConfig`
    - `struct PathRAGEngine` · 9 Methoden
    - `struct SnapshotPathGraph` · 1 Methoden
- `percolation`
  - 3 fn, 1 struct
    - `struct PercolationConfig`
    - `fn compute_percolation_health`
    - `fn should_trigger_rebonding`
    - `fn find_rebonding_candidates` ⚠ fremd: `contextra-ports`, `contextra-types`
- `ppr`
  - 1 fn, 4 struct
    - `struct GraphStats` · 1 Methoden
    - `struct PprCostEstimate` · 1 Methoden
    - `fn estimate_ppr_cost`
    - `struct DeletedView` · 3 Methoden
    - `struct PprContext` · 1 Methoden
- Zusätzlich 25 `pub`-Items in privaten Modulen ohne Re-Export (nicht Teil der echten API).
- ⚠ Re-Exporte **fremder Crates**: `contextra_types::EntityId`

**Eingehend (wer nutzt dieses Crate)**

| Nutzer | Symbole prod | Symbole dev |
|---|---|---|
| `contextra-engine` | `hyperedge::HyperEdgeId`×2, `percolation::PercolationConfig`×2, `CsrGraph::load_from_storage`×2, `hyperedge::HyperEdge`×2, `cascade_invalidate_edges_for_superseded_doc`, `percolation::compute_percolation_health`, `percolation::should_trigger_rebonding`, `percolation::find_rebonding_candidates`, `CsrGraph`, `hyperedge::HyperEdgeId::new` … (+8) | `csr::CsrGraph`×15, `csr`, `CsrGraph::new` |

**Nach außen ungenutzte öffentliche Items (Heuristik, 37 von 45)**: `ArcSlice`, `MAX_HYPEREDGE_CASCADE_FANOUT`, `CascadeInvalidationReport`, `CASCADE_QUEUE_PREFIX`, `HyperedgeCascadeReport`, `topological_sort_hyperedge_closure`, `cascade_invalidate_hyperedges_for_superseded_doc`, `verify_doc_hyperedge_deletion_completeness`, `CommunityDetectionConfig`, `VirtualHyperedgeNode`, `StarExpansionIterator`, `CommunityAssignment`, `detect_communities`, `MemoryEstimate`, `GraphScanner`, `GraphErasure`, `Result`, `GraphError`, `GraphMutationError`, `HYPEREDGE_BY_ENTITY_PREFIX`, `star_weight`, `HyperEdgeView`, `sort_dedup_entities`, `ConsolidationNodesGuard`, `GraphPath`, `PathGraph`, `PprParams`, `forward_push_ppr`, `DEFAULT_SUFFICIENCY_THRESHOLD`, `PathRAGConfig` …

**Auffälligkeiten**

- contextra-graph: kein Code-Zugriff gefunden (prüfen: Makro, Feature, cfg, oder entfernen)

### contextra-gui

- Pfad: `crates/contextra-gui` · Zeilen: 2127 · Rust-Dateien: 17 · Ring: 4
- Interne Cargo-Abhängigkeiten: `contextra` (normal), `contextra-types` (normal)

**Ausgehend (Importe aus anderen Workspace-Crates)**

| Ziel | prod | dev | Dateien (prod) | Symbole (prod) | Symbole (nur dev) |
|---|---:|---:|---:|---|---|
| `contextra-types` | 6 | 1 | 4 | `ErasureId`×4, `try_narrow`×2 | `TenantId::try_new` |
| `contextra` | 2 | 2 | 2 | `open`, `ContextraError` | `ContextraConfig::default` |

**Pro Komponente**

- `actions` (225 Zeilen)
  - → `contextra-types`: prod: `ErasureId`
- `api` (226 Zeilen)
  - → `contextra-types`: prod: `ErasureId`
- `backend` (370 Zeilen)
  - → `contextra`: prod: `open`
  - → `contextra-types`: prod: `ErasureId`×2, `try_narrow`×2
- `error` (109 Zeilen)
  - → `contextra`: prod: `ContextraError`
- `tests/facade.rs` (215 Zeilen)
  - → `contextra`: dev: `open`, `ContextraConfig::default`
  - → `contextra-types`: dev: `TenantId::try_new`

**Öffentliche Schnittstelle** (erreichbar über `pub mod`-Kette oder `pub use`)

- `(crate-root)`
  - 1 fn, 1 struct
    - `struct GuiOptions`
    - `fn run`
- `actions`
  - 1 const, 2 enum, 1 struct
    - `const SINGLE_DOCUMENT_DELETION_ENABLED`
    - `enum UiAction` ⚠ fremd: `contextra-types`
    - `enum Rejected`
    - `struct Dispatcher` · 1 Methoden
- `api`
  - 5 enum, 8 struct
    - `struct CmdId`
    - `struct SearchLimit` · 2 Methoden
    - `enum GuiEraseTarget`
    - `struct PlanSnapshot`
    - `struct EraseStatusView` ⚠ fremd: `contextra-types`
    - `enum SearchMode`
    - `struct CollectionInfo`
    - `struct Health`
    - `struct SearchHit`
    - `struct DocumentView`
    - `enum Command` ⚠ fremd: `contextra-types`
    - `enum Reply`
    - `enum Event`
- `backend`
  - 1 struct, 1 trait
    - `struct FacadeBackend` · 1 Methoden
    - `trait Backend` · Methoden: health, collections, search, document, delete_document, erase_plan…
- `error`
  - 1 enum
    - `enum GuiError` · 1 Methoden
- `state`
  - 2 enum, 1 struct
    - `enum DbState`
    - `enum Notice`
    - `struct UiState` · 2 Methoden
- `text`
  - 7 const, 1 fn
    - `const NO_SOURCE`
    - `const BM25_ONLY`
    - `const SINGLE_DELETE_DISABLED`
    - `const NO_COLLECTION_SELECTED`
    - `const NO_HITS`
    - `const PLAN_CHANGED`
    - `const DEMO`
    - `fn erase_dialog`
- `worker`
  - 3 const, 1 fn, 1 struct
    - `const COMMAND_CAPACITY`
    - `const EVENT_CAPACITY`
    - `const SHUTDOWN_TIMEOUT`
    - `struct WorkerHandle` · 4 Methoden
    - `fn spawn`
- Zusätzlich 1 `pub`-Items in privaten Modulen ohne Re-Export (nicht Teil der echten API).

**Eingehend (wer nutzt dieses Crate)**

| Nutzer | Symbole prod | Symbole dev |
|---|---|---|
| `contextra-cli` | `GuiOptions`, `run` | – |

**Nach außen ungenutzte öffentliche Items (Heuristik, 36 von 38)**: `SINGLE_DOCUMENT_DELETION_ENABLED`, `UiAction`, `Rejected`, `Dispatcher`, `CmdId`, `SearchLimit`, `GuiEraseTarget`, `PlanSnapshot`, `EraseStatusView`, `SearchMode`, `CollectionInfo`, `Health`, `SearchHit`, `DocumentView`, `Command`, `Reply`, `Event`, `FacadeBackend`, `Backend`, `GuiError`, `DbState`, `Notice`, `UiState`, `NO_SOURCE`, `BM25_ONLY`, `SINGLE_DELETE_DISABLED`, `NO_COLLECTION_SELECTED`, `NO_HITS`, `PLAN_CHANGED`, `DEMO` …

### contextra-infer-http

- Pfad: `crates/contextra-infer-http` · Zeilen: 6505 · Rust-Dateien: 25 · Ring: 2
- Interne Cargo-Abhängigkeiten: `contextra-ports` (normal/optional via ports-compat), `contextra-types` (normal/optional via ports-compat)

**Ausgehend (Importe aus anderen Workspace-Crates)**

| Ziel | prod | dev | Dateien (prod) | Symbole (prod) | Symbole (nur dev) |
|---|---:|---:|---:|---|---|
| `contextra-types` | 34 | 1 | 3 | `Result`×6, `ContextraError::Internal`×5, `ContextraError`×3, `ContextraError::Io`×3, `QueryRewriteOutput`×3, `ImportanceScore`×3, `ContextraError::InvalidInput`×2, `ContextraError::NotFound`×2, `ContextraError::Storage`×2, `ContextraError::PolicyViolation`×2 … (+3) | – |
| `contextra-ports` | 16 | 3 | 3 | `Rng`×2, `BoxFuture`×2, `LlmTextGenerator`, `LlmTextGeneratorStreaming`, `BoxStream`, `SegmentSynthesizer`, `EmbeddingError`, `EmbeddingError::Unavailable`, `EmbeddingError::ComputationFailed`, `SystemClock` … (+4) | `EmbeddingProvider`×2 |

**Pro Komponente**

- `client` (3637 Zeilen)
  - → `contextra-ports`: prod: `Rng`×2, `BoxFuture`×2, `LlmTextGenerator`, `LlmTextGeneratorStreaming`, `BoxStream`, `SegmentSynthesizer` · dev: `EmbeddingProvider`, `SegmentSynthesizer`
  - → `contextra-types`: prod: `Result`×4, `ConfigFingerprint` · dev: `ConfigFingerprint`
- `embedding` (412 Zeilen)
  - → `contextra-ports`: dev: `EmbeddingProvider`
- `error` (267 Zeilen)
  - → `contextra-ports`: prod: `EmbeddingError`, `EmbeddingError::Unavailable`, `EmbeddingError::ComputationFailed`, `SystemClock`, `Clock::now_unix_nanos`, `Clock::monotonic_nanos`, `SeededRng`, `Rng::next_u64`
  - → `contextra-types`: prod: `ContextraError::Internal`×4, `ContextraError`×3, `ContextraError::Io`×3, `QueryRewriteOutput`×3, `ImportanceScore`×3, `ContextraError::InvalidInput`×2, `ContextraError::NotFound`×2, `ContextraError::Storage`×2, `ContextraError::PolicyViolation`×2, `QueryRewriteOutput::new` … (+1)
- `query_rewriter` (317 Zeilen)
  - → `contextra-types`: prod: `Result`×2, `ContextraError::Internal`

**Öffentliche Schnittstelle** (erreichbar über `pub mod`-Kette oder `pub use`)

- `client`
  - 6 const, 1 enum, 8 fn, 6 struct, 2 trait
    - `struct CircuitBreaker` *(re-exportiert)* · 5 Methoden
    - `struct EndpointPolicy`
    - `const DEFAULT_BASE_URL`
    - `const DEFAULT_EMBED_MODEL`
    - `const MAX_RETRIES`
    - `const MAX_BATCH_SIZE`
    - `const MAX_TEXT_BYTES`
    - `const DEFAULT_MAX_RESPONSE_BYTES`
    - `enum Dialect`
    - `struct OllamaConfig`
    - `fn is_transient_network_error` *(re-exportiert)*
    - `fn classify_reqwest_error` *(re-exportiert)*
    - `fn is_transient_error` *(re-exportiert)*
    - `trait EgressAuditSink` · Methoden: audit_egress, is_noop
    - `trait PayloadGate` · Methoden: check_payload
    - `struct PermissivePayloadGate`
    - `struct NoopEgressAuditSink`
    - `struct EndpointPolicy` · 2 Methoden
    - `fn xml_escape`
    - `fn build_rag_prompt`
    - `fn validate_text_length`
    - `fn validate_batch_size`
    - `fn validate_model_name`
- `context_prefixer`
  - 3 fn, 2 struct, 1 type
    - `struct ContextPrefixConfig`
    - `struct ContextPrefixEngine` · 5 Methoden
    - `type ContextPrefixer`
    - `fn compute_max_prefix_chars`
    - `fn truncate_chars`
    - `fn truncate_prefix`
- `embedding`
  - 1 struct
    - `struct OllamaEmbedder` *(re-exportiert)* · 7 Methoden
- `error`
  - 1 enum, 4 struct, 2 trait, 1 type
    - `enum OllamaError`
    - `type Result`
    - `trait LocalClock` · Methoden: now, monotonic_nanos
    - `struct SystemClock` ⚠ fremd: `contextra-ports`
    - `trait LocalRng` · Methoden: next_u64, next_f64
    - `struct LocalSeededRng` · 1 Methoden
    - `struct LocalQueryRewriteOutput` · 2 Methoden
    - `struct LocalImportanceScore` · 1 Methoden
- `importance`
  - 1 enum, 5 fn, 1 struct, 1 trait
    - `trait ImportanceCalibrator` · Methoden: calibrated_probability, record_outcome
    - `fn score_importance_batch`
    - `enum Confidence`
    - `struct ImportanceAssessment` · 4 Methoden
    - `fn score_importance`
    - `fn score_importance_with_calibrator`
    - `fn record_importance_outcome`
    - `fn parse_importance_score_response`
- `model_info`
  - 1 fn, 1 struct
    - `struct ModelInfo`
    - `fn known_dimension`
- `query_rewriter`
  - 3 fn, 2 struct
    - `struct OllamaQueryRewriterConfig`
    - `struct OllamaQueryRewriter` · 4 Methoden
    - `fn truncate_chars`
    - `fn build_rewrite_prompt_from_snippets`
    - `fn parse_rewrite_response`
- `traits`
  - 3 trait, 1 type
    - `type BoxFuture`
    - `trait Embedder` · Methoden: provider_name, embed, embedding_dim, embed_batch
    - `trait AsyncEmbedder` · Methoden: model_name, embed_async, embed_batch_async
    - `trait TextGenerator` · Methoden: generate
- Zusätzlich 5 `pub`-Items in privaten Modulen ohne Re-Export (nicht Teil der echten API).

**Eingehend (wer nutzt dieses Crate)**

Wird von keinem anderen analysierten Workspace-Crate importiert.

**Nach außen ungenutzte öffentliche Items (Heuristik, 57 von 57)**: `CircuitBreaker`, `EndpointPolicy`, `DEFAULT_BASE_URL`, `DEFAULT_EMBED_MODEL`, `MAX_RETRIES`, `MAX_BATCH_SIZE`, `MAX_TEXT_BYTES`, `DEFAULT_MAX_RESPONSE_BYTES`, `Dialect`, `OllamaConfig`, `is_transient_network_error`, `classify_reqwest_error`, `is_transient_error`, `EgressAuditSink`, `PayloadGate`, `PermissivePayloadGate`, `NoopEgressAuditSink`, `EndpointPolicy`, `xml_escape`, `build_rag_prompt`, `validate_text_length`, `validate_batch_size`, `validate_model_name`, `ContextPrefixConfig`, `ContextPrefixEngine`, `ContextPrefixer`, `compute_max_prefix_chars`, `truncate_chars`, `truncate_prefix`, `OllamaEmbedder` …

### contextra-mcp

- Pfad: `crates/contextra-mcp` · Zeilen: 8075 · Rust-Dateien: 35 · Ring: 4
- Interne Cargo-Abhängigkeiten: `contextra-mcp` (dev), `contextra` (normal), `contextra-ports` (normal), `contextra-rank` (normal), `contextra-types` (normal)

**Ausgehend (Importe aus anderen Workspace-Crates)**

| Ziel | prod | dev | Dateien (prod) | Symbole (prod) | Symbole (nur dev) |
|---|---:|---:|---:|---|---|
| `contextra` | 7 | 10 | 3 | `EmbeddingFingerprint`×2, `ChunkWrite`×2, `Contextra`, `chunker::MarkdownChunker::new`, `chunker::ChunkerConfig::default` | – |
| `contextra-types` | 7 | 4 | 4 | `ContextraError`×5, `ContextraError::InvalidInput`, `ContextraError::NotFound` | `TenantId::try_new`, `ContextraError::ModelMismatch`, `TenantId`, `MAX_SEARCH_K` |
| `contextra-ports` | 1 | 39 | 1 | `EmbeddingProvider` | `EmbeddingError`×17, `BoxFuture`×12, `Clock`×2 |
| `contextra-rank` | 1 | 0 | 1 | `fusion::ProvenanceRecord` | – |

**Pro Komponente**

- `config` (565 Zeilen)
  - → `contextra-ports`: dev: `BoxFuture`×2, `EmbeddingError`
  - → `contextra-types`: prod: `ContextraError`
- `degraded` (110 Zeilen)
  - → `contextra`: prod: `EmbeddingFingerprint`
  - → `contextra-types`: prod: `ContextraError`
- `explain` (248 Zeilen)
  - → `contextra`: dev: `Contextra`
  - → `contextra-ports`: dev: `EmbeddingError`×2, `BoxFuture`, `EmbeddingProvider`
  - → `contextra-rank`: prod: `fusion::ProvenanceRecord`
- `prompt_injection` (1200 Zeilen)
  - → `contextra-ports`: dev: `Clock`×2
- `protocol` (178 Zeilen)
  - → `contextra-types`: prod: `ContextraError`×2, `ContextraError::InvalidInput`, `ContextraError::NotFound`
- `sandbox` (539 Zeilen)
  - → `contextra-types`: prod: `ContextraError`
- `server` (175 Zeilen)
  - → `contextra`: prod: `Contextra`, `EmbeddingFingerprint`
  - → `contextra-ports`: prod: `EmbeddingProvider`
- `server_tools` (386 Zeilen)
  - → `contextra`: prod: `ChunkWrite`×2, `chunker::MarkdownChunker::new`, `chunker::ChunkerConfig::default`
- `tests` (866 Zeilen)
  - → `contextra`: dev: `Contextra`
  - → `contextra-ports`: dev: `EmbeddingError`×2, `BoxFuture`, `EmbeddingProvider`
  - → `contextra-types`: dev: `TenantId::try_new`
- `tests/confirm_required_semantics.rs` (142 Zeilen)
  - → `contextra`: dev: `Contextra`
  - → `contextra-ports`: dev: `BoxFuture`×2, `EmbeddingError`×2, `EmbeddingProvider`
- `tests/degraded_mode.rs` (153 Zeilen)
  - → `contextra`: dev: `EmbeddingFingerprint`×2
  - → `contextra-types`: dev: `ContextraError::ModelMismatch`
- `tests/dispatch_direct_tests.rs` (328 Zeilen)
  - → `contextra`: dev: `Contextra`
  - → `contextra-ports`: dev: `EmbeddingError`×2, `BoxFuture`, `EmbeddingProvider`
- `tests/mcp_test.rs` (1088 Zeilen)
  - → `contextra`: dev: `Contextra`
  - → `contextra-ports`: dev: `EmbeddingError`×2, `BoxFuture`, `EmbeddingProvider`
- `tests/server_lifecycle_tests.rs` (169 Zeilen)
  - → `contextra`: dev: `Contextra`
  - → `contextra-ports`: dev: `EmbeddingError`×2, `BoxFuture`, `EmbeddingProvider`
  - → `contextra-types`: dev: `TenantId`
- `tests/tool_registry_classification.rs` (159 Zeilen)
  - → `contextra`: dev: `Contextra`
  - → `contextra-ports`: dev: `BoxFuture`×2, `EmbeddingError`×2, `EmbeddingProvider`
- `tests/tools_crud_direct_tests.rs` (456 Zeilen)
  - → `contextra`: dev: `Contextra`
  - → `contextra-ports`: dev: `EmbeddingError`×2, `BoxFuture`, `EmbeddingProvider`
  - → `contextra-types`: dev: `MAX_SEARCH_K`

**Öffentliche Schnittstelle** (erreichbar über `pub mod`-Kette oder `pub use`)

- `config`
  - 4 fn, 2 struct
    - `fn available_compiled_providers`
    - `fn verify_embedding_provider` ⚠ fremd: `contextra-types`
    - `struct EmbeddingConfig` · 4 Methoden
    - `fn create_embedding_provider` ⚠ fremd: `contextra-types`
    - `struct LlmConfig` · 3 Methoden
    - `fn create_llm_text_generator` ⚠ fremd: `contextra-types`
- `degraded`
  - 1 struct
    - `struct NoEmbedder` · 1 Methoden
- `explain`
  - 2 struct
    - `struct ExplainRequest`
    - `struct ExplainResponse` ⚠ fremd: `contextra-rank`
- `io`
  - 2 const, 1 fn
    - `const MAX_RPC_BYTES`
    - `const MAX_SEARCH_QUERY_BYTES`
    - `fn read_line_bounded`
- `protocol`
  - 2 const, 1 enum, 3 fn, 3 struct
    - `const MAX_JSON_DEPTH`
    - `const MAX_BATCH_SIZE`
    - `enum McpError` · 6 Methoden
    - `struct JsonRpcRequest`
    - `struct JsonRpcError`
    - `struct JsonRpcResponse` · 2 Methoden
    - `fn measure_json_depth`
    - `fn validate_json_depth`
    - `fn response_from_error`
- `sandbox`
  - 1 const, 1 enum, 3 struct
    - `struct ToolDefinition`
    - `const TOOL_REGISTRY`
    - `enum ToolCategory`
    - `struct SandboxPolicy`
    - `struct McpSandbox` · 6 Methoden
- `server`
  - 1 struct
    - `struct McpServer` · 7 Methoden ⚠ fremd: `contextra`, `contextra-ports`
- `validation`
  - 2 fn
    - `fn is_write_allowed_by_env`
    - `fn validate_collection_name`
- Zusätzlich 8 `pub`-Items in privaten Modulen ohne Re-Export (nicht Teil der echten API).

**Eingehend (wer nutzt dieses Crate)**

Wird von keinem anderen analysierten Workspace-Crate importiert.

**Nach außen ungenutzte öffentliche Items (Heuristik, 29 von 29)**: `available_compiled_providers`, `verify_embedding_provider`, `EmbeddingConfig`, `create_embedding_provider`, `LlmConfig`, `create_llm_text_generator`, `NoEmbedder`, `ExplainRequest`, `ExplainResponse`, `MAX_RPC_BYTES`, `MAX_SEARCH_QUERY_BYTES`, `read_line_bounded`, `MAX_JSON_DEPTH`, `MAX_BATCH_SIZE`, `McpError`, `JsonRpcRequest`, `JsonRpcError`, `JsonRpcResponse`, `measure_json_depth`, `validate_json_depth`, `response_from_error`, `ToolDefinition`, `TOOL_REGISTRY`, `ToolCategory`, `SandboxPolicy`, `McpSandbox`, `McpServer`, `is_write_allowed_by_env`, `validate_collection_name`

**Auffälligkeiten**

- contextra-mcp: kein Code-Zugriff gefunden (prüfen: Makro, Feature, cfg, oder entfernen)

### contextra-ports

- Pfad: `crates/contextra-ports` · Zeilen: 6891 · Rust-Dateien: 36 · Ring: 0
- Interne Cargo-Abhängigkeiten: `contextra-types` (normal)

**Ausgehend (Importe aus anderen Workspace-Crates)**

| Ziel | prod | dev | Dateien (prod) | Symbole (prod) | Symbole (nur dev) |
|---|---:|---:|---:|---|---|
| `contextra-types` | 3 | 18 | 3 | `RequestContext`×2, `ids::ErasureId` | `Seq`×4, `TargetKind`×4, `Timestamp`×3, `EraseTarget`×2, `ErasureError`×2 … (+3) |

**Pro Komponente**

- `(crate-root)` (215 Zeilen)
  - → `contextra-types`: dev: `Seq`×2, `Timestamp`×2, `TargetKind`×2, `EraseTarget` … (+1)
- `contract_tests` (535 Zeilen)
  - → `contextra-types`: dev: `EraseTarget::Tenant`, `ErasureId::new`, `TargetKind::Tenant`
- `observer` (112 Zeilen)
  - → `contextra-types`: prod: `ids::ErasureId`
- `policy` (25 Zeilen)
  - → `contextra-types`: prod: `RequestContext`
- `scanner` (559 Zeilen)
  - → `contextra-types`: prod: `RequestContext`
- `tests/erasure_ports.rs` (595 Zeilen)
  - → `contextra-types`: dev: `Seq`×2, `TargetKind`×2, `Timestamp`, `EraseTarget` … (+1)

**Öffentliche Schnittstelle** (erreichbar über `pub mod`-Kette oder `pub use`)

- `(crate-root)`
  - 2 type
    - `type BoxFuture`
    - `type BoxStream`
- `checkpoint`
  - 2 trait
    - `trait Checkpoint` · Methoden: take_snapshot, restore
    - `trait CheckpointCoordinator` · Methoden: create_named_checkpoint, restore_named_checkpoint, drop_named_checkpoint, list_named_checkpoints
- `clock`
  - 1 struct, 1 trait
    - `trait Clock` · Methoden: now_unix_nanos, monotonic_nanos
    - `struct SystemClock` · 1 Methoden
- `commit_applier`
  - 4 enum, 5 struct, 1 trait
    - `enum WalOp`
    - `enum StagedOp`
    - `enum CommitRequest`
    - `enum CommitOutcome` · 1 Methoden
    - `struct DurableBatch`
    - `struct ApplyInvariantViolation`
    - `struct FrozenCollectionView`
    - `struct FrozenViews`
    - `trait CommitApplier` · Methoden: apply_batch, freeze_at
    - `struct NoopCommitApplier`
- `conformance`
  - 16 fn
    - `fn assert_checkpoint_contract`
    - `fn assert_checkpoint_coordinator_contract`
    - `fn assert_vector_index_contract`
    - `fn assert_graph_index_contract`
    - `fn assert_lifecycle_contract`
    - `fn assert_embedding_contract`
    - `fn assert_observability_contract`
    - `fn assert_reranker_contract`
    - `fn assert_text_index_contract`
    - `fn assert_storage_engine_contract`
    - `fn assert_vfs_file_contract`
    - `fn assert_read_gate_contract`
    - `fn assert_seal_contract`
    - `fn assert_erasure_contract`
    - `fn assert_egress_policy_contract`
    - `fn assert_visitor_methods`
- `embedding`
  - 1 enum, 1 struct, 5 trait
    - `struct ContextSegment` · 3 Methoden
    - `trait TextEmbeddingEngine` · Methoden: embed, embed_batch
    - `enum EmbeddingError`
    - `trait EmbeddingProvider` · Methoden: provider_name, embed, embedding_dim, embed_batch
    - `trait TextGenerator` · Methoden: generate_text
    - `trait LlmTextGenerator` · Methoden: generate, generate_with_context
    - `trait LlmTextGeneratorStreaming` · Methoden: generate_stream
- `erasure`
  - 5 enum, 1 fn, 10 struct, 6 trait
    - `enum KeyPattern` · 2 Methoden
    - `enum Verdict`
    - `struct KeyScope` · 4 Methoden
    - `enum DocScope`
    - `fn compute_plan_hash`
    - `struct ResolvedScope` · 2 Methoden
    - `enum IoClass`
    - `enum PressureHint`
    - `trait IoBudget` · Methoden: acquire, pressure
    - `trait ProgressSink` · Methoden: record
    - `trait Cancel` · Methoden: is_cancelled, cancelled
    - `struct PurgeCx`
    - `trait PrivilegedRead` · Methoden: get, scan_prefix
    - `struct PurgeOutcome`
    - `struct LayerError`
    - `trait ErasureLayer` · Methoden: layer, on_gate, purge, scanner
    - `struct EraseRequest`
    - `struct AcceptReceipt`
    - `struct GateReceipt`
    - `struct SealReceipt`
    - `struct JobView`
    - `trait ErasureKernel` · Methoden: accept, publish_gate, purge_store, record_layer, seal, complete…
- `gate`
  - 3 enum, 1 trait
    - `enum GateDecision` · 1 Methoden
    - `enum RangeGate`
    - `enum DiscardRule`
    - `trait ReadGate` · Methoden: is_active, epoch, check, check_version, check_prefix, discard_rule…
- `graph`
  - 1 enum, 3 struct, 1 trait
    - `struct RoleId` · 2 Methoden
    - `struct RoleBinding` · 1 Methoden
    - `struct HyperEdgeId` · 2 Methoden
    - `enum GraphMutationError`
    - `trait GraphCollectionMutation` · Methoden: relate_n_ary
- `graph_index`
  - 1 struct, 2 trait
    - `trait GraphIndex` · Methoden: traverse, neighbors, remove_edge, add_bidirectional, multi_traverse, multi_traverse_at…
    - `struct GraphIndexStats`
    - `trait CommunityResolver` · Methoden: get_community
- `id_gen`
  - 1 struct, 1 trait
    - `trait IdGen` · Methoden: next_id
    - `struct SequentialIdGen` · 1 Methoden
- `lifecycle`
  - 1 struct, 3 trait
    - `struct GroundingAssessment`
    - `trait GroundingValidator` · Methoden: validate_grounding
    - `trait ResponseGroundingValidator` · Methoden: score_grounding
    - `trait ContextPreparer` · Methoden: prepare_context
- `metrics`
  - 5 struct, 1 trait
    - `trait MetricsSink` · Methoden: record_counter, record_gauge, record_histogram
- `observability`
  - 1 trait
- `observer`
  - 2 enum, 1 struct, 1 trait
- `policy`
  - 1 enum, 1 trait
- `query_rewriter`
  - 1 trait
- `report_signer`
  - 1 enum, 1 struct, 1 trait, 1 type
- `reranker`
  - 1 trait
- `rng`
  - 1 struct, 1 trait
- `scanner`
  - 2 const, 3 enum, 2 struct, 1 trait
- `seal`
  - 2 struct, 1 trait
- `storage`
  - 1 const, 1 struct, 1 trait, 1 type
- `text_index`
  - 1 struct, 2 trait
- `vector_index`
  - 1 enum, 1 struct, 2 trait
- `vfs`
  - 1 enum, 1 struct, 2 trait
  - … 46 weitere Items nicht aufgelistet (`--max-items`)
- Zusätzlich 9 `pub`-Items in privaten Modulen ohne Re-Export (nicht Teil der echten API).
- Interne Re-Exporte (`pub use`): `QueryRewriter`, `Reranker`, `TextEmbeddingEngine`

**Eingehend (wer nutzt dieses Crate)**

| Nutzer | Symbole prod | Symbole dev |
|---|---|---|
| `contextra-store` | `Clock`×16, `gate::ReadGate`×8, `erasure`×6, `VfsFile`×6, `MetricsSink`×6, `StorageStats`×5, `Vfs`×3, `ResourceTracker`×3, `KvPair`×3, `WalOp`×3 … (+20) | `StorageEngine`×107, `ResourceBudget`×28, `ResourceTracker::new`×27, `clock::SystemClock`×4 … (+4) |
| `contextra-checkpoint` | `Clock`×20, `StorageEngine`×14, `Vfs`×7, `MetricsSink`×6, `BoxFuture`×3, `SystemClock`×2, `Checkpoint`×2, `ReadGate`×2, `KvPair`, `CheckpointCoordinator` | – |
| `contextra-engine` | `MetricsSink`×9, `StorageEngine`×6, `erasure`×6, `ErasureLayer`×5, `Clock`×3, `VectorIndexStats`×2, `Reranker`×2, `DriftStatusProvider`×2, `observer`×2, `VectorIndex` … (+13) | `Clock::now_unix_nanos` |
| `contextra-graph` | `BoxFuture`×4, `graph::HyperEdgeId::new`×2, `GraphIndex`×2, `StorageEngine`, `GraphIndex::personalized_page_rank_at`, `GraphIndex::rollback_to_tx`, `graph::RoleBinding`, `graph::HyperEdgeId`, `graph::GraphMutationError`, `graph::GraphMutationError::LockAcquisitionTimeout` … (+8) | `erasure::Bytes`×3, `graph_index::GraphIndex` |
| `contextra-testkit` | `Clock`×2, `erasure`×2, `scanner`×2, `Vfs`×2, `gate`×2, `gate::ReadGate`, `GraphIndex`, `MetricsSink`, `Rng`, `StorageEngine` … (+6) | `TextEmbeddingEngine`, `erasure::Cancel`, `BoxFuture`, `erasure::PurgeCx` |
| `contextra-infer-http` | `Rng`×2, `BoxFuture`×2, `LlmTextGenerator`, `LlmTextGeneratorStreaming`, `BoxStream`, `SegmentSynthesizer`, `EmbeddingError`, `EmbeddingError::Unavailable`, `EmbeddingError::ComputationFailed`, `SystemClock` … (+4) | `EmbeddingProvider`×2 |
| `contextra-text` | `StorageEngine`×5, `gate::ReadGate`×2, `erasure`×2, `scanner`×2, `erasure::IoClass::Erase`×2 | `BoxFuture`×50, `StorageStats`×37, `clock::SystemClock`×3, `erasure::ResolvedScope::new`×3 … (+7) |
| `contextra-vector` | `VectorIndex`×2, `VectorIndexStats`×2, `erasure`, `scanner` | `erasure::Bytes`×3, `clock::SystemClock` |
| `contextra` | `IdGen`, `TextEmbeddingEngine` | `BoxFuture`×3, `SequentialIdGen`, `StorageEngine` |
| `contextra-rank` | `Clock`×2 | – |
| `contextra-bench` | `VectorIndex` | `StorageEngine` |
| `contextra-cli` | `EmbeddingProvider` | – |
| `contextra-mcp` | `EmbeddingProvider` | `EmbeddingError`×17, `BoxFuture`×12, `Clock`×2 |

**Nach außen ungenutzte öffentliche Items (Heuristik, 73 von 126)**: `StagedOp`, `CommitRequest`, `CommitOutcome`, `ApplyInvariantViolation`, `CommitApplier`, `NoopCommitApplier`, `assert_checkpoint_contract`, `assert_checkpoint_coordinator_contract`, `assert_vector_index_contract`, `assert_graph_index_contract`, `assert_lifecycle_contract`, `assert_embedding_contract`, `assert_observability_contract`, `assert_reranker_contract`, `assert_text_index_contract`, `assert_storage_engine_contract`, `assert_vfs_file_contract`, `assert_read_gate_contract`, `assert_seal_contract`, `assert_erasure_contract`, `assert_egress_policy_contract`, `assert_visitor_methods`, `ContextSegment`, `TextGenerator`, `Verdict`, `KeyScope`, `compute_plan_hash`, `IoClass`, `PressureHint`, `IoBudget` …

### contextra-rank

- Pfad: `crates/contextra-rank` · Zeilen: 4488 · Rust-Dateien: 26 · Ring: 0
- Interne Cargo-Abhängigkeiten: `contextra-ports` (normal/optional via types-compat), `contextra-types` (normal/optional via types-compat)

**Ausgehend (Importe aus anderen Workspace-Crates)**

| Ziel | prod | dev | Dateien (prod) | Symbole (prod) | Symbole (nur dev) |
|---|---:|---:|---:|---|---|
| `contextra-types` | 39 | 1 | 3 | `DocId`×4, `SignalFusionStrategies`×4, `ContextraError::invalid_input`×3, `FusionWeights`×3, `FusionStrategy`×3, `OnSignalFailure`×3, `ContextraError`×2, `ConfigFingerprint`×2, `FusionStrategy::Rrf`×2, `FusionStrategy::ScoreNormalized`×2 … (+8) | `DEFAULT_RRF_WEIGHTS` |
| `contextra-ports` | 2 | 0 | 1 | `Clock`×2 | – |

**Pro Komponente**

- `calibration` (420 Zeilen)
  - → `contextra-ports`: prod: `Clock`×2
- `error` (28 Zeilen)
  - → `contextra-types`: prod: `ContextraError::invalid_input`×3, `ContextraError`
- `fusion` (2280 Zeilen)
  - → `contextra-types`: prod: `DocId`×4, `SignalFusionStrategies`×4, `FusionWeights`×3, `FusionStrategy`×3, `OnSignalFailure`×3, `ConfigFingerprint`×2, `FusionStrategy::Rrf`×2, `FusionStrategy::ScoreNormalized`×2, `OnSignalFailure::Fail`×2, `OnSignalFailure::Degrade`×2 … (+7) · dev: `DEFAULT_RRF_WEIGHTS`

**Öffentliche Schnittstelle** (erreichbar über `pub mod`-Kette oder `pub use`)

- `calibration`
  - 1 enum, 1 fn, 1 struct, 1 trait
    - `trait Clock` · Methoden: now_unix_nanos, monotonic_nanos ⚠ fremd: `contextra-ports`
    - `struct IsotonicCalibrator` · 13 Methoden
    - `enum Calibrator` · 1 Methoden
    - `fn calibrate_score`
- `error`
  - 1 enum, 1 type
    - `enum RankError`
    - `type Result`
- `fusion`
  - 1 enum, 1 fn, 2 struct
    - `fn weights_to_signal_factors_types_compat` *(re-exportiert)* ⚠ fremd: `contextra-types`
    - `struct ProvenanceBuilder` *(re-exportiert)* · 10 Methoden
    - `struct BoundedTopK` *(re-exportiert)* · 6 Methoden
    - `enum FusionStrategy` *(re-exportiert)* ⚠ fremd: `contextra-types`
- Zusätzlich 32 `pub`-Items in privaten Modulen ohne Re-Export (nicht Teil der echten API).
- Interne Re-Exporte (`pub use`): `FusionStrategy`

**Eingehend (wer nutzt dieses Crate)**

| Nutzer | Symbole prod | Symbole dev |
|---|---|---|
| `contextra-engine` | `SearchResult`×8, `IsotonicCalibrator`×2, `fusion`, `fusion::fuse_search_results_with_strategy`, `fusion::fuse_search_results_with_signal_strategies`, `fusion::fuse_signals` | – |
| `contextra-bench` | `RankError` | – |
| `contextra-mcp` | `fusion::ProvenanceRecord` | – |

**Nach außen ungenutzte öffentliche Items (Heuristik, 8 von 10)**: `Clock`, `Calibrator`, `calibrate_score`, `Result`, `weights_to_signal_factors_types_compat`, `ProvenanceBuilder`, `BoundedTopK`, `FusionStrategy`

### contextra-simd

- Pfad: `crates/contextra-simd` · Zeilen: 6218 · Rust-Dateien: 18 · Ring: 0
- Interne Cargo-Abhängigkeiten: `contextra-types` (normal/optional via types-compat)

**Ausgehend (Importe aus anderen Workspace-Crates)**

| Ziel | prod | dev | Dateien (prod) | Symbole (prod) | Symbole (nur dev) |
|---|---:|---:|---:|---|---|
| `contextra-types` | 13 | 0 | 2 | `ContextraError::invalid_input`×3, `DistanceMetric`×3, `DistanceMetric::Cosine`×2, `DistanceMetric::Euclidean`×2, `DistanceMetric::DotProduct`×2, `ContextraError` | – |

**Pro Komponente**

- `error` (32 Zeilen)
  - → `contextra-types`: prod: `ContextraError::invalid_input`×3, `ContextraError`
- `metric` (29 Zeilen)
  - → `contextra-types`: prod: `DistanceMetric`×3, `DistanceMetric::Cosine`×2, `DistanceMetric::Euclidean`×2, `DistanceMetric::DotProduct`×2

**Öffentliche Schnittstelle** (erreichbar über `pub mod`-Kette oder `pub use`)

- `(crate-root)`
  - 4 fn
    - `fn validate_vector`
    - `fn compute_distance`
    - `fn compute_distance_trusted`
    - `fn compute_distance_f32_bytes_trusted`
- `dispatch`
  - 1 enum, 11 fn, 2 struct
    - `enum SimdTarget`
    - `struct Dispatcher` · 14 Methoden
    - `struct KernelTable`
    - `fn detect_best_target`
    - `fn all_finite`
    - `fn cosine_distance`
    - `fn euclidean_distance`
    - `fn dot_product_distance`
    - `fn cosine_distance_f32_bytes`
    - `fn euclidean_distance_f32_bytes`
    - `fn dot_product_distance_f32_bytes`
    - `fn dot_product_u8`
    - `fn euclidean_distance_sq_u8`
    - `fn cosine_similarity_parts_u8`
- `error`
  - 1 enum, 2 type
    - `enum SimdError`
    - `type Result`
    - `type Error`
- `kernels`
  - 14 fn, 2 struct
    - `struct CosineSimilarityPartsU8`
    - `struct CosineSimilarityPartsF32U8`
    - `fn all_finite_scalar`
    - `fn cosine_distance_scalar`
    - `fn euclidean_distance_scalar`
    - `fn dot_product_scalar`
    - `fn cosine_distance_f32_bytes_scalar`
    - `fn euclidean_distance_f32_bytes_scalar`
    - `fn dot_product_f32_bytes_scalar`
    - `fn dot_product_u8_scalar`
    - `fn euclidean_distance_sq_u8_scalar`
    - `fn cosine_similarity_parts_u8_scalar`
    - `fn dot_product_f32_u8`
    - `fn euclidean_distance_sq_f32_u8`
    - `fn cosine_similarity_parts_f32_u8`
    - `fn normalize_inplace`
- `metric`
  - 1 enum
    - `enum DistanceMetric` ⚠ fremd: `contextra-types`

**Eingehend (wer nutzt dieses Crate)**

| Nutzer | Symbole prod | Symbole dev |
|---|---|---|
| `contextra-vector` | `validate_vector`, `DistanceMetric`, `DistanceMetric::Cosine`, `DistanceMetric::Euclidean`, `DistanceMetric::DotProduct`, `SimdError`, `compute_distance_trusted`, `compute_distance_f32_bytes_trusted`, `cosine_distance`, `dot_product_distance` … (+4) | – |

**Nach außen ungenutzte öffentliche Items (Heuristik, 27 von 38)**: `SimdTarget`, `Dispatcher`, `KernelTable`, `detect_best_target`, `all_finite`, `cosine_distance_f32_bytes`, `euclidean_distance_f32_bytes`, `dot_product_distance_f32_bytes`, `Result`, `Error`, `CosineSimilarityPartsU8`, `CosineSimilarityPartsF32U8`, `all_finite_scalar`, `cosine_distance_scalar`, `euclidean_distance_scalar`, `dot_product_scalar`, `cosine_distance_f32_bytes_scalar`, `euclidean_distance_f32_bytes_scalar`, `dot_product_f32_bytes_scalar`, `dot_product_u8_scalar`, `euclidean_distance_sq_u8_scalar`, `cosine_similarity_parts_u8_scalar`, `dot_product_f32_u8`, `euclidean_distance_sq_f32_u8`, `cosine_similarity_parts_f32_u8`, `normalize_inplace`, `compute_distance`

### contextra-store

- Pfad: `crates/contextra-store` · Zeilen: 62997 · Rust-Dateien: 277 · Ring: 1
- Interne Cargo-Abhängigkeiten: `contextra-testkit` (dev), `contextra-crypto` (normal), `contextra-ports` (normal), `contextra-sync` (normal), `contextra-sys` (normal), `contextra-types` (normal)

**Ausgehend (Importe aus anderen Workspace-Crates)**

| Ziel | prod | dev | Dateien (prod) | Symbole (prod) | Symbole (nur dev) |
|---|---:|---:|---:|---|---|
| `contextra-ports` | 88 | 202 | 32 | `Clock`×16, `gate::ReadGate`×8, `erasure`×6, `VfsFile`×6, `MetricsSink`×6, `StorageStats`×5, `Vfs`×3, `ResourceTracker`×3, `KvPair`×3, `WalOp`×3 … (+20) | `StorageEngine`×107, `ResourceBudget`×28, `ResourceTracker::new`×27, `clock::SystemClock`×4, `scanner::ScanTechnique`×3 … (+3) |
| `contextra-types` | 66 | 168 | 24 | `Seq`×8, `TOMBSTONE_BIT`×6, `TxId`×6, `Result`×5, `ContextraError::NotFound`×5, `ContextraError::Io`×4, `TxId::INTERNAL_BASE`×4, `ContextraError::Internal`×3, `ErasureError`×3, `ContextraError::MemoryBudgetExceeded`×2 … (+16) | `ContextraError`×6, `DocId`×4, `ContextraError::Serialization`×4, `ContextraError::Poisoned`×3, `DocKey::try_new`×2 … (+9) |
| `contextra-sys` | 9 | 1 | 4 | `available_space`×2, `DirLock`×2, `physical_memory_bytes`, `DirLock::try_acquire`, `DirLock::try_acquire_file`, `Error::AlreadyLocked`, `Error::Unsupported` | `set_fd_limit` |
| `contextra-crypto` | 6 | 0 | 4 | `ledger_mac`×2, `KeyManager`×2, `hkdf_expand`, `crypto::KeyManager` | – |
| `contextra-sync` | 2 | 1 | 1 | `RwLock`, `atomic` | – |
| `contextra-testkit` | 0 | 24 | 0 | – | `ManualClock`×7, `ReferenceModel`×4, `crash_vfs`×3, `bench_support::require_real_fsync`×2, `FaultVfs::new`×2 … (+5) |

**Pro Komponente**

- `compaction` (3617 Zeilen)
  - → `contextra-ports`: prod: `StorageStats`×2, `ResourceTracker`×2, `Clock`×2, `gate::ReadGate`, `Vfs`, `ContextraError::NotFound` · dev: `ResourceTracker::new`×27, `ResourceBudget`×27, `StorageEngine`×2
  - → `contextra-types`: prod: `ContextraError::Internal`×3, `ContextraError::MemoryBudgetExceeded`×2, `ContextraError::invalid_input`×2, `ContextraError::Storage`, `ContextraError::Sandbox`, `Result`, `TOMBSTONE_BIT` · dev: `TxId::new`×3, `TOMBSTONE_BIT`×2, `ContextraError::MemoryBudgetExceeded`×2, `TxId`
- `engine` (371 Zeilen)
  - → `contextra-ports`: prod: `KvPair`
- `erasure` (5361 Zeilen)
  - → `contextra-crypto`: prod: `ledger_mac`×2, `hkdf_expand`
  - → `contextra-ports`: prod: `erasure`×4, `Clock`×3, `scanner`×2, `gate::DiscardRule`, `gate`, `scanner::WitnessLayer`, `vfs`, `gate::ReadGate`, `BoxFuture`, `erasure::KeyScope::default` · dev: `erasure`, `erasure::KeyPattern`
  - → `contextra-sync`: prod: `RwLock`, `atomic`
  - → `contextra-sys`: prod: `available_space`×2
  - → `contextra-types`: prod: `ContextraError::NotFound`×5, `ContextraError::Io`×4, `Seq`, `ReinsertPolicy::AllowAfterSealed`, `ErasureError`, `TxId::INTERNAL_BASE`, `TxId::new`, `Result` · dev: `ErasureId`
- `io_budget` (314 Zeilen)
  - → `contextra-ports`: prod: `clock::Clock`, `BoxFuture`, `erasure` · dev: `clock::SystemClock`
  - → `contextra-types`: prod: `ErasureError`
- `io_seam` (812 Zeilen)
  - → `contextra-ports`: prod: `VfsFile`
- `loom_api` (65 Zeilen)
  - → `contextra-ports`: prod: `erasure`, `gate`
- `lsm` (7838 Zeilen)
  - → `contextra-crypto`: prod: `KeyManager`
  - → `contextra-ports`: prod: `gate::ReadGate`×6, `Clock`×6, `MetricsSink`×5, `ErasureKernel`×2, `FrozenViews`×2, `StorageStats`×2, `gate::DiscardRule::MayDrop`×2, `MAX_SCAN_MERGE_ACCUMULATOR`×2, `VfsOpenOptions::write_create`, `WalOp` … (+6) · dev: `Clock`
  - → `contextra-sys`: prod: `physical_memory_bytes`
  - → `contextra-testkit`: dev: `ManualClock`
  - → `contextra-types`: prod: `Seq`×7, `TxId`×6, `TxId::INTERNAL_BASE`×2, `TOMBSTONE_BIT`×2, `DurabilityMode`, `ErasureId`, `ErasureError`, `Result`, `ContextraError::ReadOnlyDegraded` · dev: `DocKey::try_new`×2, `CollectionName::try_new`, `TOMBSTONE_BIT`
- `manifest` (3245 Zeilen)
  - → `contextra-ports`: prod: `VfsOpenOptions`×2 · dev: `vfs`
  - → `contextra-testkit`: dev: `FaultVfs::new`×2, `FaultConfig`×2, `crash_vfs`×2, `FaultConfig::default`
  - → `contextra-types`: prod: `CommitSeq::from_wire`×2, `CommitSeq`, `CommitSeq::ZERO`
- `memtable` (1031 Zeilen)
  - → `contextra-types`: dev: `TOMBSTONE_BIT`
- `record` (695 Zeilen)
  - → `contextra-ports`: prod: `WalOp`×2
  - → `contextra-types`: prod: `CollectionName`, `CollectionName::try_new`
- `sstable` (3618 Zeilen)
  - → `contextra-ports`: prod: `VfsFile`
  - → `contextra-types`: prod: `TOMBSTONE_BIT`×3, `Result`×2, `try_narrow`, `TxId::INTERNAL_BASE` · dev: `ContextraError`
- `system_pressure` (341 Zeilen)
  - → `contextra-ports`: prod: `Clock`×3, `MetricsSink`
- `tenant_codec` (805 Zeilen)
  - → `contextra-ports`: prod: `KvPair`, `StorageStats`
- `txn` (3018 Zeilen)
  - → `contextra-ports`: prod: `Clock`×2
  - → `contextra-testkit`: dev: `ManualClock`×2
  - → `contextra-types`: prod: `error`×2, `types`×2 · dev: `types::TOMBSTONE_BIT`
- `util` (177 Zeilen)
  - → `contextra-sys`: prod: `DirLock`×2, `DirLock::try_acquire`, `DirLock::try_acquire_file`, `Error::AlreadyLocked`, `Error::Unsupported`
- `vis_table` (100 Zeilen)
  - → `contextra-ports`: prod: `FrozenCollectionView`
- `wal` (1819 Zeilen)
  - → `contextra-crypto`: prod: `KeyManager`, `crypto::KeyManager`
  - → `contextra-ports`: prod: `VfsFile`×4, `Vfs`, `VfsOpenOptions`, `VfsOpenOptions::read_only`
- `benches/lsm_commit_probe_bench.rs` (164 Zeilen)
  - → `contextra-testkit`: dev: `bench_support::require_real_fsync`
  - → `contextra-types`: dev: `TxId`
- `benches/lsm_concurrency_bench.rs` (186 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `benches/redb_comparative_bench.rs` (557 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-testkit`: dev: `bench_support::require_real_fsync`
  - → `contextra-types`: dev: `TxId`
- `benches/sstable_bench.rs` (179 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId::new`
- `examples/chaos_writer.rs` (60 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
- `examples/commit_path_counts.rs` (58 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `examples/scan_path_counts.rs` (60 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `examples/store_standalone.rs` (36 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `examples/txn_basic.rs` (44 Zeilen)
  - → `contextra-types`: dev: `types`
- `fuzz/fuzz_targets/fuzz_compaction_interleave.rs` (110 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `fuzz/fuzz_targets/fuzz_recovery_arbitrary_state.rs` (52 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
- `tests/core/adaptive_compaction_determinism.rs` (35 Zeilen)
  - → `contextra-ports`: dev: `StorageStats`
- `tests/core/adaptive_compaction_regression.rs` (37 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/core/adaptive_compaction_tombstone.rs` (42 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/core/blocking_util_pool_measurement.rs` (101 Zeilen)
  - → `contextra-ports`: dev: `MetricsSink`
- `tests/core/campaign_fuzzregress_memtable_concurrent.rs` (95 Zeilen)
  - → `contextra-types`: dev: `TxId`
- `tests/core/campaign_j11_memory_deletion.rs` (52 Zeilen)
  - → `contextra-ports`: dev: `storage::StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/core/campaign_j21_hypotheses.rs` (434 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
- `tests/core/campaign_j41_store.rs` (36 Zeilen)
  - → `contextra-types`: dev: `TenantId`
- `tests/core/commit_cancel_chain_consistency.rs` (48 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/core/commit_cancellation_atomicity.rs` (142 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/core/commit_core_cancel_safety.rs` (54 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/core/commit_flusher_window_single_writer.rs` (40 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/core/commit_linger_wp_s10.rs` (113 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/core/commit_paths_equivalence.rs` (93 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/core/commit_read_lock_concurrency.rs` (56 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/core/compaction_contiguous_selection.rs` (154 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`, `StorageStats`
  - → `contextra-types`: dev: `TxId`
- `tests/core/compaction_correctness_and_pinning.rs` (80 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
- `tests/core/compaction_key_range_selection.rs` (101 Zeilen)
  - → `contextra-ports`: dev: `ResourceTracker`, `ResourceBudget`
- `tests/core/compaction_merge_operator.rs` (482 Zeilen)
  - → `contextra-testkit`: dev: `ManualClock`
- `tests/core/compaction_noncontiguous_shadowing.rs` (78 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
- `tests/core/compaction_overlap_scan_and_tombstone.rs` (220 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/core/compaction_sst_name_restart.rs` (119 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
- `tests/core/crash_kill_durability.rs` (445 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/core/crash_prefix_enumeration.rs` (129 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-testkit`: dev: `ReferenceModel`
  - → `contextra-types`: dev: `TxId`
- `tests/core/crash_recovery.rs` (111 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/core/determinism_injection_test.rs` (145 Zeilen)
  - → `contextra-ports`: dev: `erasure`, `scanner`
- `tests/core/docid_128_kv_engine.rs` (64 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
- `tests/core/durability_mode_feature_gate.rs` (56 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/core/durable_pins.rs` (100 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/core/encryption_test.rs` (106 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/core/erasure_canary_matrix.rs` (346 Zeilen)
  - → `contextra-ports`: dev: `clock::SystemClock`, `scanner::ScanTechnique`, `erasure`, `ErasureKernel` … (+1)
  - → `contextra-testkit`: dev: `canary`, `canary::Hit`
  - → `contextra-types`: dev: `DocId`×4, `DocId::from`
- `tests/core/erasure_crash_phases.rs` (909 Zeilen)
  - → `contextra-ports`: dev: `clock::SystemClock`, `scanner::ScanTechnique`, `erasure`, `vfs` … (+2)
  - → `contextra-types`: dev: `Cursor`×2
- `tests/core/erasure_kernel_e2e.rs` (637 Zeilen)
  - → `contextra-ports`: dev: `clock::SystemClock`, `scanner::ScanTechnique`, `erasure`, `vfs` … (+2)
- `tests/core/fault_injection_recovery.rs` (120 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/core/filename_uniqueness_test.rs` (88 Zeilen)
  - → `contextra-types`: dev: `TxId`
- `tests/core/flush_crash_simulation.rs` (183 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
- `tests/core/flush_mvcc_versions.rs` (176 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/core/flush_recovery_lifecycle.rs` (187 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/core/flush_threshold_boundary.rs` (72 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
- `tests/core/fsync_syscall_verification.rs` (66 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/core/group_commit_leader_cancel_chain.rs` (63 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/core/group_commit_stress.rs` (143 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/core/io_seam_temp_names.rs` (252 Zeilen)
  - → `contextra-ports`: dev: `Vfs`
  - → `contextra-testkit`: dev: `fault_vfs`
- `tests/core/lazy_scan_merge.rs` (127 Zeilen)
  - → `contextra-ports`: dev: `KvPair`×2
- `tests/core/lsm_lifecycle.rs` (344 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`, `Result`, `ContextraError::Poisoned`, `PoisonCauseKind::FsyncFailed`
- `tests/core/lsm_robustness_fixes.rs` (139 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/core/lsm_storage_merge_operator.rs` (110 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `ContextraError::InvalidInput`×2
- `tests/core/manifest_compaction_audit.rs` (117 Zeilen)
  - → `contextra-types`: dev: `TOMBSTONE_BIT`
- `tests/core/manifest_crash_no_resurrection.rs` (233 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
- `tests/core/manifest_replace_rank_compat.rs` (99 Zeilen)
  - → `contextra-types`: dev: `ContextraError::Serialization`×4, `Result`
- `tests/core/memory_only_crash_semantics.rs` (52 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/core/metrics_sink_test.rs` (282 Zeilen)
  - → `contextra-ports`: dev: `MetricsSink`, `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/core/model_based_mvcc_flush.rs` (191 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-testkit`: dev: `ReferenceModel`
  - → `contextra-types`: dev: `TxId`
- `tests/core/observer_blocking_failopen.rs` (179 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/core/observer_deadline_no_runtime_block.rs` (71 Zeilen)
  - → `contextra-types`: dev: `TxId`
- `tests/core/pa24_document_anomaly.rs` (100 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/core/read_path_audit.rs` (210 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
- `tests/core/recovery_pending_delete_ordering.rs` (308 Zeilen)
  - → `contextra-types`: dev: `TxId`
- `tests/core/replay_accepts_seq_gaps.rs` (62 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/core/rollback_fail_closed.rs` (69 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`, `Result`
- `tests/core/rollback_sstables.rs` (106 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/core/scan_limits_and_ranges.rs` (59 Zeilen)
  - → `contextra-types`: dev: `TxId`
- `tests/core/scan_seek_and_lock_release.rs` (88 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/core/sealed_read_path.rs` (147 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/core/seq_high_water_reopen.rs` (51 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/core/spec_invariants_agents_sec4.rs` (236 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
- `tests/core/ssi_tracked_read_seq_clamp.rs` (119 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
- `tests/core/ssi_tracked_reads_via_trait.rs` (118 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
- `tests/core/ssi_unbounded_snapshot_seq.rs` (159 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
- `tests/core/ssi_write_skew_integration.rs` (271 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
- `tests/core/sstable_format_v3_to_v4_compat.rs` (158 Zeilen)
  - → `contextra-types`: dev: `TOMBSTONE_BIT`
- `tests/core/sstable_format_v5_bloom_hash.rs` (145 Zeilen)
  - → `contextra-ports`: dev: `Vfs`
  - → `contextra-testkit`: dev: `crash_vfs`
- `tests/core/st_befunde.rs` (706 Zeilen)
  - → `contextra-ports`: dev: `Vfs`×2, `StorageEngine`, `VfsOpenOptions`, `VfsFile`
  - → `contextra-types`: dev: `Result`×15, `TxId`, `ContextraError::Poisoned`, `PoisonCauseKind::ApplyInvariantViolated`
- `tests/core/tenant_scoped_storage.rs` (131 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
- `tests/core/test_wp02_flush_mvcc_bug.rs` (38 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-testkit`: dev: `ReferenceModel`
  - → `contextra-types`: dev: `TxId`, `Result`
- `tests/core/toctou_put_if_absent.rs` (212 Zeilen)
  - → `contextra-types`: dev: `ContextraError`, `Result`, `*`
- `tests/core/tombstone_scan.rs` (122 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/core/wal_backpressure.rs` (214 Zeilen)
  - → `contextra-types`: dev: `TxId`
- `tests/core/wal_hmac_chain_ordering.rs` (193 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/core/wal_legacy_key_migration_store.rs` (93 Zeilen)
  - → `contextra-types`: dev: `TxId`
- `tests/core/wal_mfw5_v0_red.rs` (129 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/core/wal_no_hmac_replay.rs` (58 Zeilen)
  - → `contextra-types`: dev: `TxId`
- `tests/core/wal_observer.rs` (194 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/core/wal_observer_contract.rs` (154 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-testkit`: dev: `ManualClock`
  - → `contextra-types`: dev: `TxId`
- `tests/core/wal_observer_integration.rs` (288 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-testkit`: dev: `ManualClock`
  - → `contextra-types`: dev: `TxId`
- `tests/core/wal_observer_test.rs` (194 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/core/wal_systematic_crash.rs` (192 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `ContextraError::Storage`×2, `TxId`
- `tests/core/wal_truncate_ordering.rs` (447 Zeilen)
  - → `contextra-types`: dev: `ContextraError`
- `tests/core/wal_v4_format_and_modes.rs` (195 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
- `tests/differential/campaign_prop_lsm_ops.rs` (417 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`, `KvPair`
  - → `contextra-types`: dev: `TxId`
- `tests/differential/proptest_model_based.rs` (241 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`, `Result`
- `tests/differential/redb_operation_sequence.rs` (917 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/fault/append_failure_no_deadlock.rs` (223 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`×2, `ContextraError`, `Result`
- `tests/fault/commit_cancel_after_handoff.rs` (111 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/fault/commit_core_batch_rollback.rs` (47 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/fault/commit_rollback_batch_scoped.rs` (102 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/fault/disk_full_during_write.rs` (82 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`, `ContextraError::Poisoned`
- `tests/fault/durability_outcome_typed.rs` (72 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
- `tests/fault/failed_commit_seq_gap_restart.rs` (216 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
- `tests/fault/fault_instance_isolation.rs` (111 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `Result`×2, `TxId`
- `tests/fault/flusher_poison_drain.rs` (47 Zeilen)
  - → `contextra-types`: dev: `TxId`
- `tests/fault/fsync_timeout_rollback.rs` (144 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/fault/group_commit_fault_injection.rs` (106 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
- `tests/fault/group_commit_flush_race.rs` (184 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/fault/group_commit_follower_cancel.rs` (109 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`, `Result`
- `tests/fault/group_commit_follower_timeout_chain.rs` (74 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`, `ContextraError::CommitTimeout`
- `tests/fault/group_commit_overlapping_batch_rollback.rs` (75 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/fault/group_commit_test.rs` (232 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `ContextraError`
- `tests/fault/group_commit_timeout.rs` (103 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `Result`
- `tests/fault/st_befunde_fault.rs` (55 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
- `tests/fault/t_apply_1_replay_over_budget.rs` (58 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
- `tests/fault/t_out_1_flusher_drop.rs` (46 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
- `tests/fault/wal_flusher_rollback.rs` (109 Zeilen)
  - → `contextra-types`: dev: `Result`×2, `TxId`
- `tests/fault/wal_hmac_rollback_race.rs` (124 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/fault/wal_poison_causes.rs` (167 Zeilen)
  - → `contextra-types`: dev: `Result`×5, `TxId`
- `tests/fault/wal_torn_write_fault_injection.rs` (114 Zeilen)
  - → `contextra-types`: dev: `TxId`
- `tests/fault/wal_write_failure_recovery.rs` (66 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
- `tests/loom_gate.rs` (69 Zeilen)
  - → `contextra-ports`: dev: `gate::GateDecision`
- `tests/proc_fd_exhaustion.rs` (119 Zeilen)
  - → `contextra-sys`: dev: `set_fd_limit`
  - → `contextra-types`: dev: `CommitSeq`
- `tests/proc_resource_leaks.rs` (102 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
- `tests/stress/amplification_benchmark.rs` (343 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/stress/campaign_stress_store.rs` (234 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/stress/chaos_bitflip_sstable.rs` (409 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
- `tests/stress/chaos_matrix.rs` (282 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
- `tests/stress/chaos_memory_pressure.rs` (194 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
- `tests/stress/chaos_power_cut.rs` (186 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `ContextraError`
- `tests/stress/chaos_task_massacre.rs` (183 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/support/mod.rs` (133 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-testkit`: dev: `ReferenceModel`
- `tests/txn/campaign_cov_tx_buffer_reap.rs` (61 Zeilen)
  - → `contextra-testkit`: dev: `ManualClock`
  - → `contextra-types`: dev: `TxId`
- `tests/txn/loom_snapshot_registry.rs` (362 Zeilen)
  - → `contextra-sync`: dev: `atomic`

**Öffentliche Schnittstelle** (erreichbar über `pub mod`-Kette oder `pub use`)

- `budget`
  - 2 struct
    - `struct BudgetLedger` · 11 Methoden
    - `struct BudgetReservation` · 1 Methoden
- `compaction`
  - 1 enum, 1 fn, 7 struct, 2 trait
    - `struct WorkloadMetrics` · 4 Methoden
    - `struct WorkloadMetricsSnapshot`
    - `enum CompactionStrategy`
    - `struct AdaptiveCompactionPlan`
    - `trait AdaptiveCompactionPlanner` · Methoden: plan_compaction
    - `struct CostBasedAdaptivePlanner` · 2 Methoden
    - `struct CompactionConfig` *(re-exportiert)*
    - `struct CompactionEngine` *(re-exportiert)* · 16 Methoden
    - `trait MergeOperator` · Methoden: merge
    - `fn retain_key_versions`
    - `struct TtlMetadata`
- `engine`
  - 1 struct
    - `struct InMemoryStorageEngine` · 1 Methoden
- `erasure`
  - 3 struct
    - `struct StoreErasureConfig` · 1 Methoden
    - `struct BootReport`
    - `struct StoreErasureKernel` · 4 Methoden
- `io_budget`
  - 2 struct
    - `struct TokenBucket` · 6 Methoden
    - `struct StoreIoBudget` · 1 Methoden
- `io_seam`
  - 1 const, 2 fn, 2 struct
    - `struct StoreEnv` *(re-exportiert)* · 2 Methoden
    - `const COPY_CHUNK_BYTES`
    - `fn temp_path_for`
    - `fn is_legacy_temp_name`
    - `struct StoreIo` · 20 Methoden
- `key_source`
  - 2 struct, 1 trait
    - `trait KeyMaterialSource` · Methoden: fill_key_bytes
    - `struct OsKeyMaterialSource`
    - `struct StaticKeyMaterialSource` · 1 Methoden
- `loom_api`
  - 1 struct
    - `struct GateModel` · 7 Methoden
- `lsm`
  - 16 const, 2 enum, 4 fn, 9 struct
    - `struct FlushBarrierSnapshot`
    - `struct ActorInit` ⚠ fremd: `contextra-crypto`
    - `struct Mfw5PipelineHandle` · 17 Methoden
    - `struct CatalogState` · 2 Methoden
    - `struct LsmConfig` · 1 Methoden ⚠ fremd: `contextra-types`
    - `enum RecoveryPolicy`
    - `enum StorageHealth` *(re-exportiert)*
    - `const STORE_CLOSED_MSG` *(re-exportiert)*
    - `struct LsmStorage` *(re-exportiert)* · 39 Methoden
    - `const RANK_FLUSH_MUTEX`
    - `const RANK_ERASURE_KERNEL`
    - `const RANK_CATALOG_MUTEX`
    - `const RANK_STATE_RWLOCK`
    - `const RANK_SSTABLES_RWLOCK`
    - `const RANK_MEMTABLE_SHARDS`
    - `const RANK_MANIFEST_MUTEX`
    - `const RANK_BLOCK_CACHE`
    - `const RANK_ERASURE_GATE`
    - `const RANK_SNAPSHOT_REGISTRY`
    - `const ALL_RANKS`
    - `fn allows_same_rank`
    - `fn operation` *(re-exportiert)*
    - `fn operation` *(re-exportiert)*
    - `struct Ranked`
    - `fn ranked`
    - `struct OrderedMutex` · 4 Methoden
    - `struct OrderedRwLock` · 4 Methoden
    - `const MAX_KEY_SIZE`
    - `const MAX_VALUE_SIZE`
    - `const MAX_BATCH_SIZE`
    - `const MAX_GROUP_COMMIT_BATCH_SIZE`
- `manifest`
  - 2 const, 1 struct
    - `struct Manifest` *(re-exportiert)* · 9 Methoden
    - `const MAX_MANIFEST_ENTRY_SIZE`
    - `const DEFAULT_ROLLOVER_THRESHOLD_BYTES`
- `memtable`
  - 1 const, 2 fn, 1 struct, 1 type
    - `fn is_tombstone`
    - `fn is_valid_range_bounds`
    - `const MEMTABLE_SCAN_BATCH`
    - `type MemTableVersion`
    - `struct MemTable` · 18 Methoden
- `record`
  - 2 const, 2 enum, 10 fn, 4 struct
    - `const CHUNK_RECORD_VERSION`
    - `const DOC_MANIFEST_VERSION`
    - `struct RecordFlags` · 3 Methoden
    - `enum MetadataScalar`
    - `struct ChunkRecord` · 2 Methoden
    - `struct ManifestSource`
    - `struct DocumentManifest` · 3 Methoden
    - `enum UpsertPlan`
    - `fn record_key`
    - `fn wal_op_key` ⚠ fremd: `contextra-ports`
    - `fn record_prefix`
    - `fn manifest_key`
    - `fn manifest_prefix`
- `segments`
  - 3 const, 4 fn, 3 struct
- `sstable`
  - 4 const, 1 enum, 9 fn, 8 struct, 1 trait, 1 type
- `system_pressure`
  - 6 const, 1 enum, 2 struct
- `tenant_codec`
  - 2 struct, 1 trait
- `time_index`
  - 1 struct
- `txn`
  - 6 const, 2 enum, 10 struct, 2 trait
- `vis_table`
  - 2 fn, 1 struct
- `wal`
  - 8 const, 3 enum, 8 fn, 9 struct
  - … 103 weitere Items nicht aufgelistet (`--max-items`)
- Zusätzlich 25 `pub`-Items in privaten Modulen ohne Re-Export (nicht Teil der echten API).
- ⚠ Re-Exporte **fremder Crates**: `contextra_types::DurabilityMode`, `contextra_crypto::crypto::KeyManager`

**Eingehend (wer nutzt dieses Crate)**

| Nutzer | Symbole prod | Symbole dev |
|---|---|---|
| `contextra-engine` | `LsmStorage`×8, `SystemPressure`×4, `tenant_codec::TenantScopedStorage`×3, `PressureLevel::Critical`×2, `tenant_codec::TenantScopedStorage::new`×2, `txn::buffer::TxBuffer`, `PressureLevel::Normal`, `PressureLevel::Elevated`, `LsmConfig`, `io_budget::StoreIoBudget` … (+4) | `lsm`×11, `txn::buffer::TxBufferConfig`×2, `txn::buffer::IndexOp` |

**Nach außen ungenutzte öffentliche Items (Heuristik, 173 von 183)**: `BudgetLedger`, `BudgetReservation`, `WorkloadMetrics`, `WorkloadMetricsSnapshot`, `CompactionStrategy`, `AdaptiveCompactionPlan`, `AdaptiveCompactionPlanner`, `CostBasedAdaptivePlanner`, `CompactionConfig`, `CompactionEngine`, `MergeOperator`, `retain_key_versions`, `TtlMetadata`, `InMemoryStorageEngine`, `StoreErasureConfig`, `BootReport`, `StoreErasureKernel`, `TokenBucket`, `StoreEnv`, `COPY_CHUNK_BYTES`, `temp_path_for`, `is_legacy_temp_name`, `StoreIo`, `KeyMaterialSource`, `OsKeyMaterialSource`, `StaticKeyMaterialSource`, `GateModel`, `FlushBarrierSnapshot`, `ActorInit`, `Mfw5PipelineHandle` …

### contextra-sync

- Pfad: `crates/contextra-sync` · Zeilen: 126 · Rust-Dateien: 3 · Ring: 0
- Interne Cargo-Abhängigkeiten: keine

**Ausgehend (Importe aus anderen Workspace-Crates)**

Keine.

**Pro Komponente**

Keine Importe aus anderen Workspace-Crates.

**Öffentliche Schnittstelle** (erreichbar über `pub mod`-Kette oder `pub use`)

Keine pub-Items erkannt (Bibliothek ohne lib.rs, nur Binary, oder alles intern).
- Zusätzlich 2 `pub`-Items in privaten Modulen ohne Re-Export (nicht Teil der echten API).

**Eingehend (wer nutzt dieses Crate)**

| Nutzer | Symbole prod | Symbole dev |
|---|---|---|
| `contextra-store` | `RwLock`, `atomic` | – |

### contextra-sys

- Pfad: `crates/contextra-sys` · Zeilen: 2777 · Rust-Dateien: 14 · Ring: 0
- Interne Cargo-Abhängigkeiten: `contextra-testkit` (dev)

**Ausgehend (Importe aus anderen Workspace-Crates)**

| Ziel | prod | dev | Dateien (prod) | Symbole (prod) | Symbole (nur dev) |
|---|---:|---:|---:|---|---|
| `contextra-testkit` | 0 | 1 | 0 | – | `bench_support::require_real_fsync` |

**Pro Komponente**

- `benches/sys_bench.rs` (106 Zeilen)
  - → `contextra-testkit`: dev: `bench_support::require_real_fsync`

**Öffentliche Schnittstelle** (erreichbar über `pub mod`-Kette oder `pub use`)

- `acl_win32`
  - 6 fn
    - `fn set_restrictive_file_acl`
    - `fn verify_file_acl_owner_only`
    - `fn set_restrictive_file_acl`
    - `fn verify_file_acl_owner_only`
    - `fn set_restrictive_file_acl`
    - `fn verify_file_acl_owner_only`
- `dirlock`
  - 1 const, 1 struct
    - `const DIR_LOCK_FILE`
    - `struct DirLock` · 2 Methoden
- `durability`
  - 1 enum, 6 fn, 1 struct
    - `fn durable_flush_file`
    - `fn durable_flush_dir`
    - `enum DirSyncStatus`
    - `fn sync_dir`
    - `fn atomic_rename_durable`
    - `fn write_atomic`
    - `fn write_all_durable`
    - `struct DurableFile` · 6 Methoden
- `durable`
  - 1 enum, 9 fn, 5 struct, 1 trait
    - `enum DurableStep` · 1 Methoden
    - `struct DurableError`
    - `trait FsOps` · Methoden: create_new, before_write, sync_file, rename, open_dir, sync_dir…
    - `struct RealFs`
    - `fn unique_tmp_path`
    - `fn sync_file`
    - `fn publish_with`
    - `fn publish`
    - `fn unlink_with`
    - `fn unlink_durable`
    - `fn sync_and_publish`
    - `struct CommitReceipt`
    - `struct AtomicFileWriter` · 5 Methoden
    - `fn write_atomic_bytes`
    - `fn sweep_stale_tmp`
    - `struct DurabilityState` · 4 Methoden
- `error`
  - 1 enum, 1 type
    - `enum Error`
    - `type Result`
- `fsclass`
  - 1 enum, 1 fn
    - `enum SysFsClass`
    - `fn classify_filesystem`
- `memory`
  - 1 fn
    - `fn physical_memory_bytes`
- `mmap`
  - 1 fn, 4 struct
    - `fn mmap_readonly`
    - `struct SealedReadOnly`
    - `struct Unsealed`
    - `struct SealedFile` · 4 Methoden
    - `struct SealedMap` · 7 Methoden
- `posix`
  - 5 fn
    - `fn reopen_and_dup2`
    - `fn reopen_and_dup2`
    - `fn ensure_fd_limit`
    - `fn set_fd_limit`
    - `fn available_space`

**Eingehend (wer nutzt dieses Crate)**

| Nutzer | Symbole prod | Symbole dev |
|---|---|---|
| `contextra-store` | `available_space`×2, `DirLock`×2, `physical_memory_bytes`, `DirLock::try_acquire`, `DirLock::try_acquire_file`, `Error::AlreadyLocked`, `Error::Unsupported` | `set_fd_limit` |
| `contextra-vector` | `durable::DurableError`×2, `durable::DurableStep`, `mmap_readonly`, `durable` | – |
| `contextra-bench` | – | `ensure_fd_limit` |

**Nach außen ungenutzte öffentliche Items (Heuristik, 39 von 47)**: `set_restrictive_file_acl`, `verify_file_acl_owner_only`, `set_restrictive_file_acl`, `verify_file_acl_owner_only`, `set_restrictive_file_acl`, `verify_file_acl_owner_only`, `DIR_LOCK_FILE`, `durable_flush_file`, `durable_flush_dir`, `DirSyncStatus`, `sync_dir`, `atomic_rename_durable`, `write_atomic`, `write_all_durable`, `DurableFile`, `FsOps`, `RealFs`, `unique_tmp_path`, `sync_file`, `publish_with`, `publish`, `unlink_with`, `unlink_durable`, `sync_and_publish`, `CommitReceipt`, `AtomicFileWriter`, `write_atomic_bytes`, `sweep_stale_tmp`, `DurabilityState`, `Error` …

### contextra-testkit

- Pfad: `crates/contextra-testkit` · Zeilen: 10095 · Rust-Dateien: 36 · Ring: tooling
- Interne Cargo-Abhängigkeiten: `contextra-ports` (normal), `contextra-types` (normal)

**Ausgehend (Importe aus anderen Workspace-Crates)**

| Ziel | prod | dev | Dateien (prod) | Symbole (prod) | Symbole (nur dev) |
|---|---:|---:|---:|---|---|
| `contextra-types` | 35 | 13 | 5 | `ContextraError::Io`×13, `Result`×12, `try_narrow`×3, `ContextraError::NotFound`×3, `ErasureError::Layer`, `TxId`, `witness::ScanMethod::Structural`, `ContextraError` | `*` |
| `contextra-ports` | 21 | 9 | 14 | `Clock`×2, `erasure`×2, `scanner`×2, `Vfs`×2, `gate`×2, `gate::ReadGate`, `GraphIndex`, `MetricsSink`, `Rng`, `StorageEngine` … (+6) | `TextEmbeddingEngine`, `erasure::Cancel`, `BoxFuture`, `erasure::PurgeCx` |

**Pro Komponente**

- `(crate-root)` (144 Zeilen)
  - → `contextra-ports`: prod: `scanner::WitnessLayer`, `scanner::ScanTechnique`, `scanner::LayerWitness`, `scanner::mint_witness_for_testkit`
- `conformance` (2077 Zeilen)
  - → `contextra-ports`: prod: `Clock`, `gate::ReadGate`, `erasure`, `scanner`, `GraphIndex`, `MetricsSink`, `Rng`, `StorageEngine`, `TextIndex`, `VectorIndex` … (+1)
  - → `contextra-types`: prod: `Result`, `ErasureError::Layer`, `TxId`
- `crash_vfs` (1149 Zeilen)
  - → `contextra-types`: prod: `try_narrow`×3
- `erasure_mocks` (1040 Zeilen)
  - → `contextra-ports`: prod: `erasure`, `gate`, `scanner`
  - → `contextra-types`: prod: `witness::ScanMethod::Structural`, `ContextraError`, `Result`
- `fault_vfs` (524 Zeilen)
  - → `contextra-ports`: prod: `Vfs` · dev: `Vfs`×2
  - → `contextra-types`: prod: `ContextraError::Io`×13, `Result`×10, `ContextraError::NotFound`×3 · dev: `Result`
- `gates` (162 Zeilen)
  - → `contextra-ports`: prod: `gate`
- `manual_clock` (150 Zeilen)
  - → `contextra-ports`: prod: `Clock`
- `mocks` (276 Zeilen)
  - → `contextra-ports`: dev: `TextEmbeddingEngine`
- `benches/testkit_bench.rs` (32 Zeilen)
  - → `contextra-ports`: dev: `Clock`
- `examples/standalone_testkit.rs` (49 Zeilen)
  - → `contextra-types`: dev: `TxId`
- `tests/conformance_selftest.rs` (476 Zeilen)
  - → `contextra-types`: dev: `Result`×8
- `tests/crash_vfs.rs` (362 Zeilen)
  - → `contextra-types`: dev: `ContextraError`, `Result`
- `tests/layer_conformance_selftest.rs` (173 Zeilen)
  - → `contextra-ports`: dev: `erasure`, `scanner`, `erasure::Cancel`, `BoxFuture` … (+1)
  - → `contextra-types`: dev: `*`

**Öffentliche Schnittstelle** (erreichbar über `pub mod`-Kette oder `pub use`)

- `(crate-root)`
  - 1 fn
    - `fn mint_witness_for_tests` ⚠ fremd: `contextra-ports`
- `bench_support`
  - 1 fn
    - `fn require_real_fsync`
- `canary`
  - 1 const, 1 enum, 3 fn, 3 struct
    - `const VALUE_NEEDLE_LEN`
    - `struct Canary` · 1 Methoden
    - `struct ScanOpts`
    - `enum FileKind`
    - `fn classify`
    - `struct Hit`
    - `fn scan_tree`
    - `fn canary_scan`
- `conformance`
  - 1 enum, 17 fn, 1 struct, 1 trait, 1 type
    - `fn run_clock_suite` ⚠ fremd: `contextra-ports`
    - `enum FaultSpec` · 1 Methoden
    - `trait LayerFixture` · Methoden: new, layer, seed, scope, neighbor_docs, neighbor_digest…
    - `fn c1_idempotence`
    - `fn c2_resumption`
    - `fn c3_scope_isolation`
    - `fn c4_witness_honesty`
    - `fn c5_fault_injection`
    - `fn c6_cancel_safety`
    - `fn c7_gate_respect`
    - `fn k1_gate_idempotent`
    - `fn k2_determinism`
    - `struct ConformanceFailure` · 1 Methoden
    - `type ConformanceResult`
    - `fn run_graph_index_suite` ⚠ fremd: `contextra-ports`
    - `fn run_metrics_sink_suite` ⚠ fremd: `contextra-ports`
    - `fn run_rng_suite` ⚠ fremd: `contextra-ports`
    - `fn run_storage_engine_suite` ⚠ fremd: `contextra-ports`
    - `fn run_text_index_suite` ⚠ fremd: `contextra-ports`
    - `fn run_vector_index_suite` ⚠ fremd: `contextra-ports`
    - `fn run_vfs_suite` ⚠ fremd: `contextra-ports`
- `crash_vfs`
  - 3 enum, 3 fn, 10 struct
    - `struct CrashSeed`
    - `enum OpKind`
    - `struct OpRecord`
    - `fn path_hash`
    - `enum ErrKind`
    - `enum CrashPolicy`
    - `struct FileState`
    - `struct TreeSnapshot` · 1 Methoden
    - `struct CrashVfs` · 14 Methoden
    - `struct Scenario` · 1 Methoden
    - `struct CrashPoint`
    - `struct CrashLoopConfig`
    - `struct CrashReport`
    - `struct CrashLoopFailure`
    - `fn for_each_crash_point_with`
    - `fn for_each_crash_point`
- `erasure_mocks`
  - 1 const, 1 enum, 1 fn, 6 struct
    - `struct MockPrivilegedRead` · 3 Methoden
    - `struct MockProgressSink` · 3 Methoden
    - `struct ManualIoBudget` · 4 Methoden
    - `const MOCK_QUARANTINE_ATTEMPTS`
    - `struct MockErasureKernel` · 2 Methoden
    - `enum Defect`
    - `struct MockLayer`
    - `struct MockLayerFixture` · 1 Methoden
    - `fn mock_fixture`
- `erasure_model`
  - 2 enum, 1 fn, 4 struct, 1 trait, 1 type
    - `struct DocRecord`
    - `struct ObjRef`
    - `enum Op`
    - `enum Entry`
    - `type Inventory`
    - `trait SystemUnderTest` · Methoden: inventory, visible
    - `struct ModelDiff`
    - `fn kv_key`
    - `struct ErasureModel` · 8 Methoden
- `fault_vfs`
  - 2 struct
    - `struct FaultConfig`
    - `struct FaultVfs` · 10 Methoden
- `gates`
  - 1 enum, 3 struct
    - `struct AlwaysOpenGate`
    - `struct AlwaysRestrictedGate`
    - `enum GateCall`
    - `struct RecordingGate` · 2 Methoden
- `in_memory_graph`
  - 1 struct
    - `struct InMemoryGraphIndex` · 1 Methoden
- `in_memory_store`
  - 1 struct
    - `struct InMemoryStorageEngine` · 1 Methoden
- `in_memory_text`
  - 1 struct
    - `struct InMemoryTextIndex` · 1 Methoden
- `in_memory_vector`
  - 1 struct
    - `struct InMemoryVectorIndex` · 1 Methoden
- `manual_clock`
  - 1 struct
    - `struct ManualClock` · 6 Methoden
- `mocks`
  - 1 enum, 2 struct
    - `struct MockEmbedder` · 2 Methoden
    - `enum MetricEvent`
    - `struct TestMetricsSink` · 3 Methoden
- `reference_model`
  - 1 enum, 1 struct
    - `enum RefOp`
  - … 1 weitere Items nicht aufgelistet (`--max-items`)
- Interne Re-Exporte (`pub use`): `InMemoryGraphIndex`, `InMemoryStorageEngine`, `InMemoryTextIndex`, `InMemoryVectorIndex`, `ManualClock`, `*`

**Eingehend (wer nutzt dieses Crate)**

| Nutzer | Symbole prod | Symbole dev |
|---|---|---|
| `contextra-checkpoint` | – | `InMemoryStorageEngine`×2, `crash_vfs`, `FaultVfs`, `gates::AlwaysRestrictedGate` |
| `contextra-engine` | – | `InMemoryStorageEngine` |
| `contextra-store` | – | `ManualClock`×7, `ReferenceModel`×4, `crash_vfs`×3, `bench_support::require_real_fsync`×2 … (+6) |
| `contextra-sys` | – | `bench_support::require_real_fsync` |

**Nach außen ungenutzte öffentliche Items (Heuristik, 73 von 81)**: `VALUE_NEEDLE_LEN`, `Canary`, `ScanOpts`, `FileKind`, `classify`, `scan_tree`, `canary_scan`, `run_clock_suite`, `FaultSpec`, `LayerFixture`, `c1_idempotence`, `c2_resumption`, `c3_scope_isolation`, `c4_witness_honesty`, `c5_fault_injection`, `c6_cancel_safety`, `c7_gate_respect`, `k1_gate_idempotent`, `k2_determinism`, `ConformanceFailure`, `ConformanceResult`, `run_graph_index_suite`, `run_metrics_sink_suite`, `run_rng_suite`, `run_storage_engine_suite`, `run_text_index_suite`, `run_vector_index_suite`, `run_vfs_suite`, `CrashSeed`, `OpKind` …

### contextra-text

- Pfad: `crates/contextra-text` · Zeilen: 16852 · Rust-Dateien: 62 · Ring: 0
- Interne Cargo-Abhängigkeiten: `contextra-ports` (normal/optional via types-compat), `contextra-types` (normal/optional via types-compat)

**Ausgehend (Importe aus anderen Workspace-Crates)**

| Ziel | prod | dev | Dateien (prod) | Symbole (prod) | Symbole (nur dev) |
|---|---:|---:|---:|---|---|
| `contextra-types` | 29 | 138 | 5 | `ContextraError::Internal`×3, `ContextraError`×3, `ContextraError::InvalidInput`×3, `ContextraError::Storage`×3, `DocId`×3, `ScoredDocument`×3, `ContextraError::Erased`×2, `ContextraError::Text`×2, `ContextraError::Io`×2, `Seq` … (+4) | `Result`×67, `TOMBSTONE_BIT`×57, `TxId`×8, `TxId::new`×2, `ContextraError::CapabilityUnsupported`×2 … (+1) |
| `contextra-ports` | 13 | 112 | 6 | `StorageEngine`×5, `gate::ReadGate`×2, `erasure`×2, `scanner`×2, `erasure::IoClass::Erase`×2 | `BoxFuture`×50, `StorageStats`×37, `clock::SystemClock`×3, `erasure::ResolvedScope::new`×3, `erasure::KeyScope::default`×3 … (+6) |

**Pro Komponente**

- `(crate-root)` (312 Zeilen)
  - → `contextra-ports`: prod: `StorageEngine`×3 · dev: `BoxFuture`
- `erasure` (707 Zeilen)
  - → `contextra-ports`: prod: `erasure::IoClass::Erase`×2, `gate::ReadGate`, `erasure`, `scanner`
  - → `contextra-types`: prod: `ContextraError::Internal`×2, `ContextraError::Erased`×2, `Seq`, `Seq::new`
- `error` (72 Zeilen)
  - → `contextra-types`: prod: `ContextraError`×3, `ContextraError::InvalidInput`×3, `ContextraError::Storage`×3, `ContextraError::Text`×2, `ContextraError::Io`×2, `ContextraError::Internal`
- `inverted` (2467 Zeilen)
  - → `contextra-ports`: prod: `gate::ReadGate`, `erasure`, `scanner` · dev: `StorageStats`×3
  - → `contextra-types`: prod: `TenantId` · dev: `TOMBSTONE_BIT`×6, `ContextChunk`
- `memory_index` (455 Zeilen)
  - → `contextra-types`: prod: `try_narrow`
- `stream` (162 Zeilen)
  - → `contextra-ports`: prod: `StorageEngine`
- `types` (100 Zeilen)
  - → `contextra-types`: prod: `DocId`×3, `ScoredDocument`×3, `DocId::new`
- `wand` (853 Zeilen)
  - → `contextra-ports`: prod: `StorageEngine` · dev: `StorageStats`×2, `BoxFuture`
  - → `contextra-types`: dev: `TxId`×7, `TOMBSTONE_BIT`×6, `TxId::new`×2
- `benches/text_bench.rs` (99 Zeilen)
  - → `contextra-ports`: dev: `TextIndex`
- `tests/alloc_profiler.rs` (487 Zeilen)
  - → `contextra-ports`: dev: `TextIndex`
- `tests/audit_inspection.rs` (605 Zeilen)
  - → `contextra-ports`: dev: `BoxFuture`×32, `StorageStats`×4
  - → `contextra-types`: dev: `Result`×34, `TOMBSTONE_BIT`×10
- `tests/bm25_candidate_stream.rs` (325 Zeilen)
  - → `contextra-ports`: dev: `StorageStats`×2
- `tests/concurrent_metadata.rs` (202 Zeilen)
  - → `contextra-ports`: dev: `StorageStats`×2
- `tests/corrupt_blobs.rs` (68 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
- `tests/docid_128_tombstone_resolution.rs` (259 Zeilen)
  - → `contextra-ports`: dev: `BoxFuture`×16, `StorageStats`×2
  - → `contextra-types`: dev: `Result`×17, `TOMBSTONE_BIT`×6
- `tests/index_purge_proptests.rs` (542 Zeilen)
  - → `contextra-ports`: dev: `erasure::ResolvedScope::new`×3, `erasure::KeyScope::default`×3, `erasure::DocScope::Set`×2, `clock::SystemClock` … (+5)
- `tests/pipeline_identity_regression.rs` (278 Zeilen)
  - → `contextra-ports`: dev: `StorageStats`×2
  - → `contextra-types`: dev: `TOMBSTONE_BIT`×6
- `tests/posting_roundtrip_tests.rs` (167 Zeilen)
  - → `contextra-types`: dev: `DocId`
- `tests/proptest_bm25_invariants.rs` (339 Zeilen)
  - → `contextra-ports`: dev: `StorageStats`×2
  - → `contextra-types`: dev: `TOMBSTONE_BIT`×6
- `tests/support/fast_ram_storage.rs` (121 Zeilen)
  - → `contextra-ports`: dev: `StorageStats`×2
  - → `contextra-types`: dev: `Result`×16, `TxId`
- `tests/text_erasure_conformance.rs` (395 Zeilen)
  - → `contextra-ports`: dev: `StorageStats`×2, `clock::SystemClock`, `erasure`, `gate` … (+1)
- `tests/text_scanner_purger_tests.rs` (538 Zeilen)
  - → `contextra-ports`: dev: `StorageStats`×2, `clock::SystemClock`, `erasure`, `gate` … (+1)
- `tests/text_search_at_wrappers.rs` (336 Zeilen)
  - → `contextra-ports`: dev: `StorageStats`×2
  - → `contextra-types`: dev: `TOMBSTONE_BIT`×6, `ContextraError::CapabilityUnsupported`×2
- `tests/tombstone_read_your_writes.rs` (271 Zeilen)
  - → `contextra-ports`: dev: `StorageStats`×2
  - → `contextra-types`: dev: `TOMBSTONE_BIT`×6
- `tests/tombstone_update.rs` (227 Zeilen)
  - → `contextra-ports`: dev: `StorageStats`×2
- `tests/wand_differential.rs` (450 Zeilen)
  - → `contextra-ports`: dev: `StorageStats`×2
  - → `contextra-types`: dev: `TOMBSTONE_BIT`×5
- `tests/wand_tie_break_threshold.rs` (236 Zeilen)
  - → `contextra-ports`: dev: `StorageStats`×2
- `tests/write_amplification.rs` (225 Zeilen)
  - → `contextra-ports`: dev: `StorageStats`×2

**Öffentliche Schnittstelle** (erreichbar über `pub mod`-Kette oder `pub use`)

- `(crate-root)`
  - 1 struct
    - `struct Bm25Scorer` · 1 Methoden ⚠ fremd: `contextra-ports`
- `bm25`
  - 2 const, 3 fn, 3 struct, 1 type
    - `const BM25_K1`
    - `const BM25_B`
    - `struct BM25` · 2 Methoden
    - `fn score_term`
    - `fn score_term_with_params`
    - `type FieldId`
    - `struct FieldWeight` · 1 Methoden
    - `struct BM25F` · 2 Methoden
    - `fn score_term_bm25f`
- `contract`
  - 1 enum, 2 struct, 2 trait, 1 type
    - `enum Error`
    - `type Result`
    - `trait Clock` · Methoden: now_unix_ms
    - `trait Rng` · Methoden: next_u64
    - `struct DocKey`
    - `struct Epoch`
- `domain`
  - 4 fn, 4 static, 2 struct, 1 trait
    - `struct LegalDomainVocabulary`
    - `fn get_legal_compound_stems`
    - `fn get_legal_protected_terms`
    - `static LEGAL_COMPOUND_STEMS`
    - `static LEGAL_PROTECTED_TERMS`
    - `struct MedicalDomainVocabulary`
    - `fn get_medical_compound_stems`
    - `fn get_medical_protected_terms`
    - `static MEDICAL_COMPOUND_STEMS`
    - `static MEDICAL_PROTECTED_TERMS`
    - `trait DomainVocabulary` · Methoden: compound_stems, protected_terms, domain_id
- `erasure`
  - 2 struct, 1 trait
    - `trait TextTxSource` · Methoden: begin, rollback, register_collapse
    - `struct TextErasureConfig`
    - `struct TextErasure` · 1 Methoden
- `error`
  - 1 enum, 1 type
    - `enum TextError`
    - `type Result`
- `inverted`
  - 1 enum, 1 fn, 2 struct
    - `struct InvertedIndex` *(re-exportiert)* · 13 Methoden
    - `enum ParsedTextTarget` · 1 Methoden
    - `struct TextScanner` · 1 Methoden
    - `fn text_scanner`
- `memory_index`
  - 3 const, 4 struct
    - `const MAX_DOC_BYTES`
    - `const MAX_DOC_TERMS`
    - `const MAX_POSTINGS_PER_TERM`
    - `struct CompactStats`
    - `struct KeyInspection`
    - `struct IndexSnapshot` · 1 Methoden
    - `struct MemoryTextIndex` · 9 Methoden
- `morphology`
  - 1 struct
    - `struct FlatTrie` *(re-exportiert)* · 8 Methoden
- `posting_list`
  - 2 const, 4 struct, 2 type
    - `const POSTING_LIST_V2_MAGIC`
    - `const BLOCK_SIZE`
    - `type DocIdRaw`
    - `type DocIdRaw`
    - `struct PostingBlockInfo`
    - `struct Posting` · 2 Methoden
    - `struct PostingList` · 10 Methoden
    - `struct ResidentPostingIndex` · 8 Methoden
- `stream`
  - 1 const, 1 struct
    - `const DEFAULT_STREAM_BATCH_SIZE`
    - `struct Bm25CandidateStream` · 7 Methoden ⚠ fremd: `contextra-ports`
- `tokenizer`
  - 2 enum, 3 fn, 5 struct, 3 trait
    - `fn compile_protected_regex`
    - `fn get_protected_regex`
    - `trait Tokenizer` · Methoden: tokenize
    - `struct DefaultTokenizer` · 1 Methoden
    - `struct GermanMorphTokenizer` · 1 Methoden
    - `fn tokenize`
    - `struct Token` · 1 Methoden
    - `enum OverflowPolicy`
    - `struct PipelineLimits`
    - `enum NormalizationPolicy` · 1 Methoden
    - `trait TokenFilter` · Methoden: filter, filter_id
    - `trait Analyzer` · Methoden: analyze, fingerprint
    - `struct AnalyzerPipeline` · 8 Methoden
- `traits`
  - 2 trait
    - `trait Index` · Methoden: insert, remove, search
    - `trait Maintain` · Methoden: compact, vacuum
- `types`
  - 1 const, 3 struct
    - `struct DocId` ⚠ fremd: `contextra-types`
    - `struct DocId` · 5 Methoden ⚠ fremd: `contextra-types`
    - `struct TextHit` ⚠ fremd: `contextra-types`
    - `const MAX_SEARCH_K`
- `wand`
  - 1 fn, 2 struct
    - `struct BoundedTopK` · 4 Methoden
    - `struct WandSearchResult`
    - `fn block_max_wand_search` ⚠ fremd: `contextra-ports`
- Zusätzlich 7 `pub`-Items in privaten Modulen ohne Re-Export (nicht Teil der echten API).

**Eingehend (wer nutzt dieses Crate)**

| Nutzer | Symbole prod | Symbole dev |
|---|---|---|
| `contextra-engine` | `inverted::InvertedIndex`×2, `Language`×2, `TextErasure::new`, `TextErasureConfig::default`, `TextTxSource` | `Language::English`×62, `Language::German`×4 |

**Nach außen ungenutzte öffentliche Items (Heuristik, 74 von 76)**: `BM25_K1`, `BM25_B`, `BM25`, `score_term`, `score_term_with_params`, `FieldId`, `FieldWeight`, `BM25F`, `score_term_bm25f`, `Error`, `Result`, `Clock`, `Rng`, `DocKey`, `Epoch`, `LegalDomainVocabulary`, `get_legal_compound_stems`, `get_legal_protected_terms`, `LEGAL_COMPOUND_STEMS`, `LEGAL_PROTECTED_TERMS`, `MedicalDomainVocabulary`, `get_medical_compound_stems`, `get_medical_protected_terms`, `MEDICAL_COMPOUND_STEMS`, `MEDICAL_PROTECTED_TERMS`, `DomainVocabulary`, `TextErasureConfig`, `TextErasure`, `TextError`, `Result` …

### contextra-types

- Pfad: `crates/contextra-types` · Zeilen: 10059 · Rust-Dateien: 42 · Ring: 0
- Interne Cargo-Abhängigkeiten: keine

**Ausgehend (Importe aus anderen Workspace-Crates)**

Keine.

**Pro Komponente**

Keine Importe aus anderen Workspace-Crates.

**Öffentliche Schnittstelle** (erreichbar über `pub mod`-Kette oder `pub use`)

- `durability`
  - 1 enum
    - `enum DurabilityMode` · 1 Methoden
- `erasure`
  - 10 enum, 6 struct
    - `enum TargetKind`
    - `enum EraseTarget` · 5 Methoden
    - `enum ErasureReason`
    - `enum ReinsertPolicy`
    - `enum AwaitLevel`
    - `struct ErasurePolicy`
    - `struct Guarantee` · 3 Methoden
    - `enum ErasureException`
    - `enum ErasureState` · 4 Methoden
    - `enum LayerState`
    - `struct LayerStatus`
    - `struct ErasureStatus`
    - `struct Cursor` · 2 Methoden
    - `struct LayerProgress`
    - `enum LayerErrorKind`
    - `enum ErasureError` · 1 Methoden
- `error`
  - 5 enum, 12 struct, 1 type
    - `enum HnswDeletionError`
    - `struct StepId` · 2 Methoden
    - `enum CacheDirective`
    - `enum PoisonCauseKind`
    - `struct WalCorruptionDetail`
    - `struct ChecksumMismatchDetail`
    - `struct TimeoutDetail`
    - `struct CapabilityUnsupportedDetail`
    - `struct LimitExceededDetail`
    - `struct ModelLoadDetail`
    - `struct OrphanedVectorReferenceDetail`
    - `struct WalTruncationDetectedDetail`
    - `struct CrossDeviceLinkDetail`
    - `struct ModelMismatchDetail`
    - `enum FsClass` · 2 Methoden
    - `struct WalTailAmbiguousDetail`
    - `type Result`
    - `enum ContextraError` · 14 Methoden
- `error_dto`
  - 1 struct
    - `struct ContextraErrorDto` · 2 Methoden
- `ids`
  - 1 const, 12 struct
    - `const MAX_REF_LEN`
    - `struct DocRef`
    - `struct ErasureId` · 4 Methoden
    - `struct FileId` · 2 Methoden
    - `struct StoreId` · 2 Methoden
    - `struct GateId` · 2 Methoden
    - `struct Seq` · 2 Methoden
    - `struct Timestamp` · 4 Methoden
    - `struct CommitSeq` · 5 Methoden
    - `struct ChunkSlot` · 4 Methoden
    - `struct GenerationId` · 2 Methoden
    - `struct CatalogColId` · 2 Methoden
    - `struct CollectionName` · 2 Methoden
- `model_fingerprint`
  - 1 struct
    - `struct ModelFingerprint` · 1 Methoden
- `narrow`
  - 1 fn
    - `fn try_narrow`
- `retrieval_strategy`
  - 1 enum
    - `enum RetrievalStrategy`
- `schema`
  - 2 enum
    - `enum DocIdWidth` · 2 Methoden
    - `enum ManifestSchemaVersion` · 4 Methoden
- `tenant_scope`
  - 1 enum, 1 struct
    - `struct TenantScoped` · 4 Methoden
    - `enum TenantScopeViolation`
- `tombstone`
  - 1 struct, 1 trait
    - `trait TombstoneSemanticsCheck` · Methoden: is_tombstone, make_tombstone
    - `struct SeqBitTombstone`
- `types`
  - 4 const, 12 enum, 2 fn, 30 struct, 2 type
    - `enum BudgetStrategy`
    - `struct TokenBudget` · 11 Methoden
    - `struct Reservation` · 1 Methoden
    - `struct ResourceBudget`
    - `struct ResourceTracker` · 6 Methoden
    - `enum DistanceMetric` *(re-exportiert)* · 2 Methoden
    - `struct Embedding` *(re-exportiert)* · 5 Methoden
    - `struct ScoredDocument` *(re-exportiert)* · 1 Methoden
    - `struct RerankResult` *(re-exportiert)*
    - `struct TenantId` *(re-exportiert)* · 5 Methoden
    - `struct CollectionId` *(re-exportiert)* · 4 Methoden
    - `struct DocId` *(re-exportiert)*
    - `struct DocId` *(re-exportiert)* · 8 Methoden
    - `struct EntityId` *(re-exportiert)* · 8 Methoden
    - `struct TxId` *(re-exportiert)* · 6 Methoden
    - `fn serialize` *(re-exportiert)*
    - `fn deserialize` *(re-exportiert)*
    - `struct WorkflowState` *(re-exportiert)*
    - `const TOMBSTONE_BIT` *(re-exportiert)*
    - `const EXPIRY_METADATA_KEY` *(re-exportiert)*
    - `const MAX_SEARCH_K` *(re-exportiert)*
    - `enum LinkRelation` *(re-exportiert)*
- `witness`
  - 1 enum, 2 struct
  - … 31 weitere Items nicht aufgelistet (`--max-items`)
- Interne Re-Exporte (`pub use`): `TenantScoped`

**Eingehend (wer nutzt dieses Crate)**

| Nutzer | Symbole prod | Symbole dev |
|---|---|---|
| `contextra-engine` | `ContextraError::invalid_input`×54, `EntityId`×15, `HybridQuery`×13, `MAX_SEARCH_K`×11, `Result`×10, `domain::MemoryLink`×9, `ImportanceScore::new`×8, `ContextraError::Internal`×7, `EntityId::from_key`×7, `ContextraError::Serialization`×6 … (+50) | `ContextraError::from`×10, `ContextraError::LimitExceeded`×2, `FusionWeights::new`×2, `domain::LinkRelation::Elaborates`×2 … (+11) |
| `contextra-vector` | `try_narrow`×20, `Result`×12, `TxId`×9, `DocId`×8, `ContextraError::Index`×7, `ContextraError::invalid_input`×6, `ScoredDocument`×5, `DocId::try_from`×4, `LayerErrorKind::Permanent`×3, `ContextraError`×3 … (+19) | – |
| `contextra-store` | `Seq`×8, `TOMBSTONE_BIT`×6, `TxId`×6, `Result`×5, `ContextraError::NotFound`×5, `ContextraError::Io`×4, `TxId::INTERNAL_BASE`×4, `ContextraError::Internal`×3, `ErasureError`×3, `ContextraError::MemoryBudgetExceeded`×2 … (+16) | `ContextraError`×6, `DocId`×4, `ContextraError::Serialization`×4, `ContextraError::Poisoned`×3 … (+10) |
| `contextra-rank` | `DocId`×4, `SignalFusionStrategies`×4, `ContextraError::invalid_input`×3, `FusionWeights`×3, `FusionStrategy`×3, `OnSignalFailure`×3, `ContextraError`×2, `ConfigFingerprint`×2, `FusionStrategy::Rrf`×2, `FusionStrategy::ScoreNormalized`×2 … (+8) | `DEFAULT_RRF_WEIGHTS` |
| `contextra-testkit` | `ContextraError::Io`×13, `Result`×12, `try_narrow`×3, `ContextraError::NotFound`×3, `ErasureError::Layer`, `TxId`, `witness::ScanMethod::Structural`, `ContextraError` | `*` |
| `contextra-infer-http` | `Result`×6, `ContextraError::Internal`×5, `ContextraError`×3, `ContextraError::Io`×3, `QueryRewriteOutput`×3, `ImportanceScore`×3, `ContextraError::InvalidInput`×2, `ContextraError::NotFound`×2, `ContextraError::Storage`×2, `ContextraError::PolicyViolation`×2 … (+3) | – |
| `contextra-text` | `ContextraError::Internal`×3, `ContextraError`×3, `ContextraError::InvalidInput`×3, `ContextraError::Storage`×3, `DocId`×3, `ScoredDocument`×3, `ContextraError::Erased`×2, `ContextraError::Text`×2, `ContextraError::Io`×2, `Seq` … (+4) | `Result`×67, `TOMBSTONE_BIT`×57, `TxId`×8, `TxId::new`×2 … (+2) |
| `contextra-graph` | `EntityId`×7, `TxId`×3, `ContextraError::InvalidInput`×2, `Edge`×2, `Edge::new`×2, `PprConfig`×2, `Result`×2, `MemoryLink`, `LinkRelation::Supersedes`, `DocId` | `Entity::new`×13, `PprAlgorithm::Auto`×4 |
| `contextra-simd` | `ContextraError::invalid_input`×3, `DistanceMetric`×3, `DistanceMetric::Cosine`×2, `DistanceMetric::Euclidean`×2, `DistanceMetric::DotProduct`×2, `ContextraError` | – |
| `contextra` | `error::ContextraError`×4, `DistanceMetric`×2, `types::domain`, `error::Result`, `ScoredEntry` | `DocId`×3, `ContextraError`×2, `DocId::new`×2, `ContextraError::InvalidInput` … (+3) |
| `contextra-mcp` | `ContextraError`×5, `ContextraError::InvalidInput`, `ContextraError::NotFound` | `TenantId::try_new`, `ContextraError::ModelMismatch`, `TenantId`, `MAX_SEARCH_K` |
| `contextra-gui` | `ErasureId`×4, `try_narrow`×2 | `TenantId::try_new` |
| `contextra-ports` | `RequestContext`×2, `ids::ErasureId` | `Seq`×4, `TargetKind`×4, `Timestamp`×3, `EraseTarget`×2 … (+4) |
| `contextra-bench` | `Result`, `ContextraError::capability_unsupported` | `TxId` |
| `contextra-crypto` | `ContextraError`×2 | – |
| `contextra-checkpoint` | `Seq` | `Result`×7, `TxId`×4, `ContextraError`×2, `ContextraError::Internal`×2 … (+2) |

*Hinweis: Mindestens ein Crate importiert per Glob (`*`); ungenutzte Items sind deshalb nicht bestimmbar.*

### contextra-vector

- Pfad: `crates/contextra-vector` · Zeilen: 22822 · Rust-Dateien: 114 · Ring: 0
- Interne Cargo-Abhängigkeiten: `contextra-ports` (normal/optional via ports-compat), `contextra-simd` (normal), `contextra-sys` (normal/optional via mmap), `contextra-types` (normal/optional via ports-compat)

**Ausgehend (Importe aus anderen Workspace-Crates)**

| Ziel | prod | dev | Dateien (prod) | Symbole (prod) | Symbole (nur dev) |
|---|---:|---:|---:|---|---|
| `contextra-types` | 103 | 24 | 11 | `try_narrow`×20, `Result`×12, `TxId`×9, `DocId`×8, `ContextraError::Index`×7, `ContextraError::invalid_input`×6, `ScoredDocument`×5, `DocId::try_from`×4, `LayerErrorKind::Permanent`×3, `ContextraError`×3 … (+19) | – |
| `contextra-simd` | 14 | 1 | 1 | `validate_vector`, `DistanceMetric`, `DistanceMetric::Cosine`, `DistanceMetric::Euclidean`, `DistanceMetric::DotProduct`, `SimdError`, `compute_distance_trusted`, `compute_distance_f32_bytes_trusted`, `cosine_distance`, `dot_product_distance` … (+4) | – |
| `contextra-ports` | 6 | 57 | 4 | `VectorIndex`×2, `VectorIndexStats`×2, `erasure`, `scanner` | `erasure::Bytes`×3, `clock::SystemClock` |
| `contextra-sys` | 5 | 0 | 3 | `durable::DurableError`×2, `durable::DurableStep`, `mmap_readonly`, `durable` | – |

**Pro Komponente**

- `compat` (1108 Zeilen)
  - → `contextra-ports`: prod: `VectorIndex`×2, `VectorIndexStats`×2, `erasure`, `scanner`
  - → `contextra-types`: prod: `Result`×12, `TxId`×9, `DocId`×8, `ContextraError::Index`×7, `ContextraError::invalid_input`×6, `ScoredDocument`×5, `try_narrow`×4, `DocId::try_from`×4, `LayerErrorKind::Permanent`×3, `ContextraError`×3 … (+19) · dev: `DocId::from`, `DocId::try_from`
- `distance` (209 Zeilen)
  - → `contextra-simd`: prod: `validate_vector`, `DistanceMetric`, `DistanceMetric::Cosine`, `DistanceMetric::Euclidean`, `DistanceMetric::DotProduct`, `SimdError`, `compute_distance_trusted`, `compute_distance_f32_bytes_trusted`, `cosine_distance`, `dot_product_distance` … (+4)
- `error` (158 Zeilen)
  - → `contextra-sys`: prod: `durable::DurableError`×2, `durable::DurableStep`
- `hnsw` (6930 Zeilen)
  - → `contextra-types`: prod: `try_narrow`×16
- `persistence` (1541 Zeilen)
  - → `contextra-sys`: prod: `mmap_readonly`, `durable`
- `benches/audit_benchmarks.rs` (462 Zeilen)
  - → `contextra-ports`: dev: `VectorIndex`
- `benches/contention_bench.rs` (152 Zeilen)
  - → `contextra-ports`: dev: `VectorIndex`
- `benches/distance_bench.rs` (111 Zeilen)
  - → `contextra-simd`: dev: `DistanceMetric`
- `benches/hnsw_bench.rs` (259 Zeilen)
  - → `contextra-ports`: dev: `VectorIndex`
- `benches/hnsw_delete_search_bench.rs` (143 Zeilen)
  - → `contextra-ports`: dev: `VectorIndex`
- `benches/overfetch_selectivity.rs` (87 Zeilen)
  - → `contextra-ports`: dev: `VectorIndex`
- `benches/partial_rebuild_recall_bench.rs` (214 Zeilen)
  - → `contextra-ports`: dev: `VectorIndex`
- `examples/standalone_vector.rs` (41 Zeilen)
  - → `contextra-ports`: dev: `VectorIndex`
- `fuzz/fuzz_targets/fuzz_hnsw_persistence.rs` (121 Zeilen)
  - → `contextra-ports`: dev: `VectorIndex`
- `fuzz/fuzz_targets/hnsw_insert_search.rs` (81 Zeilen)
  - → `contextra-ports`: dev: `VectorIndex`
- `tests/acorn_hnsw_differential.rs` (284 Zeilen)
  - → `contextra-ports`: dev: `VectorIndex`
  - → `contextra-types`: dev: `DocId::try_from`×3, `TxId`
- `tests/acorn_selectivity_edge_cases_test.rs` (99 Zeilen)
  - → `contextra-ports`: dev: `VectorIndex`
  - → `contextra-types`: dev: `TxId`, `DocId::try_from`
- `tests/adaptive_ef_recall.rs` (293 Zeilen)
  - → `contextra-ports`: dev: `VectorIndex`
- `tests/campaign_hnsw_backoff.rs` (54 Zeilen)
  - → `contextra-ports`: dev: `VectorIndex`
- `tests/campaign_j23_vector_index.rs` (489 Zeilen)
  - → `contextra-ports`: dev: `VectorIndex`
  - → `contextra-types`: dev: `ContextraError::Index`×6, `Result`
- `tests/campaign_j24_test.rs` (501 Zeilen)
  - → `contextra-ports`: dev: `VectorIndex`
- `tests/connectivity_regression.rs` (340 Zeilen)
  - → `contextra-ports`: dev: `VectorIndex`
  - → `contextra-types`: dev: `DocId::try_from`
- `tests/deleted_nodes_lock_contention.rs` (180 Zeilen)
  - → `contextra-ports`: dev: `VectorIndex`
- `tests/deletion_ghost_pointer_proptest.rs` (58 Zeilen)
  - → `contextra-ports`: dev: `VectorIndex`
- `tests/deletion_zeroize_test.rs` (50 Zeilen)
  - → `contextra-ports`: dev: `VectorIndex`
- `tests/determinism_test.rs` (120 Zeilen)
  - → `contextra-ports`: dev: `VectorIndex`
- `tests/differential_testing.rs` (87 Zeilen)
  - → `contextra-ports`: dev: `VectorIndex`
- `tests/docid_128_hnsw.rs` (74 Zeilen)
  - → `contextra-ports`: dev: `VectorIndex`
  - → `contextra-types`: dev: `Result`×2, `ContextraError`
- `tests/durable_save.rs` (151 Zeilen)
  - → `contextra-ports`: dev: `VectorIndex`
- `tests/filtered_selectivity_recall.rs` (179 Zeilen)
  - → `contextra-ports`: dev: `VectorIndex`
  - → `contextra-types`: dev: `DocId::try_from`
- `tests/header_v4_migration_test.rs` (235 Zeilen)
  - → `contextra-ports`: dev: `VectorIndex`
- `tests/hnsw_edge_cases.rs` (325 Zeilen)
  - → `contextra-ports`: dev: `VectorIndex`
- `tests/hnsw_layer_determinism.rs` (113 Zeilen)
  - → `contextra-ports`: dev: `VectorIndex`
- `tests/hnsw_rebuild_connectivity_test.rs` (79 Zeilen)
  - → `contextra-ports`: dev: `VectorIndex`
- `tests/hnsw_rebuild_search_consistency.rs` (141 Zeilen)
  - → `contextra-ports`: dev: `VectorIndex`
- `tests/hnsw_scanner_purge_test.rs` (365 Zeilen)
  - → `contextra-ports`: dev: `erasure::Bytes`×3, `clock::SystemClock`, `erasure`, `scanner`
- `tests/hnsw_seed_determinism.rs` (303 Zeilen)
  - → `contextra-ports`: dev: `VectorIndex`
- `tests/hnsw_snapshot_delete_test.rs` (132 Zeilen)
  - → `contextra-ports`: dev: `VectorIndex`
- `tests/k02_snapshot_rebuild_determinism.rs` (169 Zeilen)
  - → `contextra-ports`: dev: `VectorIndex`
- `tests/loom_quantizer_race_test.rs` (228 Zeilen)
  - → `contextra-ports`: dev: `VectorIndex`×2
  - → `contextra-types`: dev: `ContextraError`
- `tests/mmap_neighbor_validation.rs` (63 Zeilen)
  - → `contextra-ports`: dev: `VectorIndex`
- `tests/mmap_toctou_test.rs` (174 Zeilen)
  - → `contextra-ports`: dev: `VectorIndex`×2
- `tests/nan_validation_policy.rs` (188 Zeilen)
  - → `contextra-ports`: dev: `VectorIndex`
  - → `contextra-types`: dev: `ContextraError::InvalidInput`×3
- `tests/partial_rebuild_recall.rs` (254 Zeilen)
  - → `contextra-ports`: dev: `VectorIndex`
- `tests/partial_rebuild_recall_regression.rs` (360 Zeilen)
  - → `contextra-ports`: dev: `VectorIndex`
- `tests/partial_rebuild_veto_f02_guard.rs` (99 Zeilen)
  - → `contextra-ports`: dev: `VectorIndex`
- `tests/persistence_mutation_matrix_test.rs` (111 Zeilen)
  - → `contextra-ports`: dev: `VectorIndex`
- `tests/poisoning.rs` (112 Zeilen)
  - → `contextra-ports`: dev: `VectorIndex`
- `tests/quantizer_encapsulation_regression.rs` (43 Zeilen)
  - → `contextra-ports`: dev: `VectorIndex`
- `tests/ram_reduction.rs` (63 Zeilen)
  - → `contextra-ports`: dev: `VectorIndex`
- `tests/recalibration.rs` (64 Zeilen)
  - → `contextra-ports`: dev: `VectorIndex`
- `tests/recall.rs` (78 Zeilen)
  - → `contextra-ports`: dev: `VectorIndex`
- `tests/recall_vs_brute_force.rs` (167 Zeilen)
  - → `contextra-ports`: dev: `VectorIndex`
- `tests/reconstruction_attack_test.rs` (78 Zeilen)
  - → `contextra-ports`: dev: `VectorIndex`
- `tests/rollback.rs` (58 Zeilen)
  - → `contextra-ports`: dev: `VectorIndex`
- `tests/sq8_rerank_recall.rs` (171 Zeilen)
  - → `contextra-ports`: dev: `VectorIndex`

**Öffentliche Schnittstelle** (erreichbar über `pub mod`-Kette oder `pub use`)

- `acorn`
  - 1 enum, 1 fn, 1 struct, 1 trait
    - `fn compute_gamma_edge_budget`
    - `trait FilteredIndex` · Methoden: search_knn_acorn
    - `enum AcornError`
    - `struct NaiveReferenceIndex` · 3 Methoden
- `casting`
  - 8 fn
    - `fn to_u32`
    - `fn u32_to_usize`
    - `fn u64_to_usize`
    - `fn u64_to_u32`
    - `fn to_u8`
    - `fn to_u64`
    - `fn f32_to_usize`
    - `fn f64_to_usize`
- `compat`
  - 1 const, 1 fn, 4 struct
    - `const DEFAULT_VECTOR_STREAM_BATCH_SIZE`
    - `struct VectorCandidateStream` · 8 Methoden ⚠ fremd: `contextra-ports`
    - `struct HnswErasure` · 2 Methoden
    - `struct HnswScanner` · 2 Methoden
    - `fn hnsw_scanner`
    - `struct ResidualReport` · 1 Methoden
- `compute_pool`
  - 2 struct
    - `struct TaskHandle` · 1 Methoden
    - `struct ComputePool` · 5 Methoden
- `distance`
  - 11 fn, 1 struct
    - `struct CosineSimilarityPartsU8`
    - `fn validate_vector` ⚠ fremd: `contextra-simd`
    - `fn compute_distance` ⚠ fremd: `contextra-simd`
    - `fn compute_distance_trusted` ⚠ fremd: `contextra-simd`
    - `fn compute_distance_f32_bytes_trusted` ⚠ fremd: `contextra-simd`
    - `fn cosine_distance` ⚠ fremd: `contextra-simd`
    - `fn dot_product_distance` ⚠ fremd: `contextra-simd`
    - `fn euclidean_distance` ⚠ fremd: `contextra-simd`
    - `fn try_euclidean_distance_sq_u8`
    - `fn try_dot_product_u8`
    - `fn try_cosine_similarity_parts_u8`
    - `fn euclidean_distance_sq_f32_u8`
- `error`
  - 4 enum, 1 type
    - `enum FormatError`
    - `enum CorruptKind`
    - `enum Section`
    - `enum VectorError` · 1 Methoden
    - `type Result`
- `fixed_hasher`
  - 3 fn, 2 type
    - `fn fixed_hasher`
    - `type FixedHashSet`
    - `type FixedHashMap`
    - `fn new_fixed_hashset`
    - `fn new_fixed_hashmap`
- `hnsw`
  - 5 const, 1 enum, 9 struct, 1 trait, 1 type
    - `struct AdaptiveEfPolicy` · 2 Methoden
    - `struct AdaptiveEfStats`
    - `struct AdaptiveEfStateMachine` · 6 Methoden
    - `const ARENA_ALIGNMENT_BYTES`
    - `const ARENA_ALIGNMENT_U32`
    - `type BacklinkKey`
    - `struct BacklinkTable` · 4 Methoden
    - `struct HnswArena` · 8 Methoden
    - `struct MonotonicCounterClock` · 2 Methoden
    - `struct DeletionStats`
    - `trait GhostFreeVectorIndex` · Methoden: remove_with_graph_repair
    - `struct Sq8Bias` · 2 Methoden
    - `const MAX_OPS_PER_TX`
    - `const MAX_TX_STAGED_BYTES`
    - `const MAX_TOTAL_STAGED_BYTES`
    - `enum VectorStagingOp`
    - `struct VectorTxBuffer` · 4 Methoden
- `partial_rebuild`
  - 1 fn, 2 struct
    - `struct PartialRebuildConfig`
    - `struct TraversalTracker` · 4 Methoden
    - `fn should_trigger_partial_rebuild`
- `persistence`
  - 1 struct
    - `struct NodeRecord` *(re-exportiert)* · 2 Methoden
- `quantize`
  - 3 const, 1 struct
    - `const DEFAULT_P_LOW`
    - `const DEFAULT_P_HIGH`
    - `const SQ8_MAX_ERROR_FACTOR_PER_DIM`
    - `struct ScalarQuantizer` · 18 Methoden
- `types`
  - 2 const, 1 enum, 8 struct, 4 trait
    - `struct DocId`
    - `struct DocId` · 5 Methoden
    - `struct TxId` · 3 Methoden
    - `enum DistanceMetric`
    - `struct ScoredDocument` · 1 Methoden
    - `const MAX_SEARCH_K`
    - `const TOMBSTONE_BIT`
    - `trait Clock` · Methoden: now_unix_nanos, monotonic_nanos
    - `struct SystemClock` · 1 Methoden
    - `trait Rng` · Methoden: next_u64, next_f64
    - `struct SeededRng` · 1 Methoden
    - `trait MetricsSink` · Methoden: record_counter, record_histogram, record_gauge
    - `struct NoopMetricsSink`
  - … 2 weitere Items nicht aufgelistet (`--max-items`)
- Zusätzlich 37 `pub`-Items in privaten Modulen ohne Re-Export (nicht Teil der echten API).
- ⚠ Re-Exporte **fremder Crates**: `contextra_sys::durable`

**Eingehend (wer nutzt dieses Crate)**

| Nutzer | Symbole prod | Symbole dev |
|---|---|---|
| `contextra-engine` | `HnswIndex`×4, `hnsw::HnswIndex`×2, `casting::f64_to_usize`×2, `DocId`×2, `acorn::FilteredIndex`, `HnswConfig`, `HnswErasure::new` | `DistanceMetric::Cosine`×7, `hnsw::HnswConfig::default`, `hnsw::HnswIndex::try_new`, `acorn` … (+2) |
| `contextra-bench` | `DistanceMetric::Euclidean` | – |

**Nach außen ungenutzte öffentliche Items (Heuristik, 78 von 82)**: `compute_gamma_edge_budget`, `AcornError`, `NaiveReferenceIndex`, `to_u32`, `u32_to_usize`, `u64_to_usize`, `u64_to_u32`, `to_u8`, `to_u64`, `f32_to_usize`, `DEFAULT_VECTOR_STREAM_BATCH_SIZE`, `VectorCandidateStream`, `HnswErasure`, `HnswScanner`, `hnsw_scanner`, `ResidualReport`, `TaskHandle`, `ComputePool`, `CosineSimilarityPartsU8`, `validate_vector`, `compute_distance`, `compute_distance_trusted`, `compute_distance_f32_bytes_trusted`, `cosine_distance`, `dot_product_distance`, `euclidean_distance`, `try_euclidean_distance_sq_u8`, `try_dot_product_u8`, `try_cosine_similarity_parts_u8`, `euclidean_distance_sq_f32_u8` …

