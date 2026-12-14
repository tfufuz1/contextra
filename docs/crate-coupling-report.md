# Crate-Kopplungsbericht

- Erzeugt: 2026-12-14 16:25
- Workspace-Root: `/home/freddy/Projekte/contextra`
- Analysierte Crates: 21 · Komponenten-Tiefe: 1 · Zeilen (ohne Leerzeilen): 204.794
- Legende: **prod** = src/bin/build ohne `cfg(test)`; **dev** = tests/benches/examples/fuzz und `cfg(test)`-Code.
- Hinweis: Textuelle Analyse ohne Compiler. Glob-Importe (`*`) sind nicht auflösbar. Siehe Kopf des Skripts für Grenzen.

## 1. Überblick

| Crate | Ring | Zeilen | Fan-out prod | Fan-in prod | Cargo-Deps intern (n/d/b) | Pub-Items | API-Lecks | Zyklus |
|---|---|---:|---:|---:|---|---:|---:|---|
| [contextra](#contextra) | 4 | 2193 | 5 | 3 | 5/0/0 | 5 | 2 | – |
| [contextra-arch-tests](#contextra-arch-tests) | – | 2955 | 0 | 0 | 0/0/0 | 35 | 0 | – |
| [contextra-bench](#contextra-bench) | tooling | 4312 | 4 | 0 | 6/1/0 | 48 | 1 | – |
| [contextra-checkpoint](#contextra-checkpoint) | 1 | 1335 | 1 | 0 | 2/1/0 | 2 | 0 | – |
| [contextra-cli](#contextra-cli) | 4 | 1633 | 1 | 0 | 2/0/0 | 28 | 1 | – |
| [contextra-crypto](#contextra-crypto) | 0 | 2215 | 2 | 2 | 2/2/0 | 11 | 1 | – |
| [contextra-e2e](#contextra-e2e) | – | 595 | 0 | 0 | 0/0/0 | 12 | 0 | – |
| [contextra-engine](#contextra-engine) | 3 | 13148 | 6 | 2 | 6/1/0 | 20 | 4 | – |
| [contextra-graph](#contextra-graph) | 0 | 10545 | 2 | 0 | 2/1/0 | 21 | 1 | – |
| [contextra-infer-http](#contextra-infer-http) | 2 | 5433 | 2 | 1 | 2/0/0 | 43 | 2 | – |
| [contextra-ingest](#contextra-ingest) | 2 | 15106 | 0 | 1 | 0/0/0 | 116 | 0 | – |
| [contextra-mcp](#contextra-mcp) | 4 | 8222 | 3 | 0 | 3/1/0 | 29 | 5 | – |
| [contextra-ports](#contextra-ports) | 0 | 5546 | 1 | 10 | 1/0/0 | 105 | 1 | – |
| [contextra-simd](#contextra-simd) | 0 | 5853 | 0 | 1 | 0/0/0 | 34 | 0 | – |
| [contextra-store](#contextra-store) | 1 | 65741 | 4 | 2 | 4/2/0 | 207 | 20 | – |
| [contextra-sys](#contextra-sys) | 0 | 3329 | 0 | 2 | 0/1/0 | 50 | 0 | – |
| [contextra-testkit](#contextra-testkit) | tooling | 10605 | 2 | 0 | 2/0/0 | 101 | 17 | – |
| [contextra-text](#contextra-text) | 0 | 18418 | 2 | 1 | 2/0/0 | 94 | 8 | – |
| [contextra-types](#contextra-types) | 0 | 10532 | 0 | 13 | 0/0/0 | 121 | 0 | – |
| [contextra-vector](#contextra-vector) | 0 | 14334 | 3 | 2 | 4/0/0 | 66 | 9 | – |
| [storebench](#storebench) | tooling | 2744 | 2 | 0 | 3/0/0 | 51 | 19 | – |

## 2. Workspace-weite Auffälligkeiten

### 2.1 Zyklen

- Kein Zyklus im prod-Code-Graphen gefunden.
- Kein Zyklus in den normalen Cargo-Abhängigkeiten.

### 2.2 Abweichungen Cargo.toml ↔ Code

| Crate | Ziel | Deklariert als | Befund |
|---|---|---|---|
| `contextra-bench` | `contextra-ports` | normal | nur in Tests/Benches genutzt, aber als normale Abhängigkeit deklariert → dev-dependency? |
| `contextra-bench` | `contextra-text` | normal | kein Code-Zugriff gefunden (prüfen: Makro, Feature, cfg, oder entfernen) |
| `contextra-checkpoint` | `contextra-types` | normal | nur in Tests/Benches genutzt, aber als normale Abhängigkeit deklariert → dev-dependency? |
| `contextra-cli` | `contextra-mcp` | normal | kein Code-Zugriff gefunden (prüfen: Makro, Feature, cfg, oder entfernen) |
| `contextra-crypto` | `contextra-crypto` | dev | kein Code-Zugriff gefunden (prüfen: Makro, Feature, cfg, oder entfernen) |
| `contextra-engine` | `contextra-graph` | – | genutzt, aber nicht in Cargo.toml deklariert (cfg-/Feature-Pfad oder Fehler) |
| `contextra-graph` | `contextra-graph` | dev | kein Code-Zugriff gefunden (prüfen: Makro, Feature, cfg, oder entfernen) |
| `contextra-mcp` | `contextra-mcp` | dev | kein Code-Zugriff gefunden (prüfen: Makro, Feature, cfg, oder entfernen) |
| `contextra-vector` | `contextra-ports` | normal | nur in Tests/Benches genutzt, aber als normale Abhängigkeit deklariert → dev-dependency? |
| `storebench` | `contextra-text` | normal | kein Code-Zugriff gefunden (prüfen: Makro, Feature, cfg, oder entfernen) |

### 2.3 Schwache Kanten (billig zu trennen)

Kanten im prod-Code mit höchstens 3 verschiedenen Symbolen. Reihenfolge: wenigste Symbole, dann wenigste Fundstellen.

| Von | Nach | Symbole | Fundstellen | Dateien | Symbole (prod) |
|---|---|---:|---:|---:|---|
| `contextra-mcp` | `contextra-ports` | 1 | 1 | 1 | `EmbeddingProvider` |
| `contextra-bench` | `contextra-engine` | 1 | 1 | 1 | `search::fusion` |
| `contextra-checkpoint` | `contextra-ports` | 1 | 2 | 1 | `BoxFuture`×2 |
| `contextra-crypto` | `contextra-ports` | 1 | 2 | 2 | `Vfs`×2 |
| `contextra-crypto` | `contextra-types` | 1 | 3 | 2 | `ContextraError`×3 |
| `contextra-bench` | `contextra-store` | 2 | 2 | 1 | `LsmConfig`, `record` |
| `contextra` | `contextra-types` | 2 | 2 | 1 | `ContextraError`, `ContextraError::InvalidInput` |
| `contextra` | `contextra-ports` | 2 | 2 | 2 | `clock`, `EmbeddingProvider` |
| `contextra` | `contextra-engine` | 2 | 2 | 2 | `ScopeOpts`, `Engine` |
| `contextra` | `contextra-infer-http` | 2 | 2 | 1 | `factory`, `factory::build` |
| `storebench` | `contextra` | 2 | 2 | 1 | `open`, `EraseTarget::Document` |
| `contextra-graph` | `contextra-ports` | 2 | 3 | 3 | `SourceScope`×2, `StorageEngine` |
| `contextra-ports` | `contextra-types` | 2 | 3 | 3 | `RequestContext`×2, `ids::ErasureId` |
| `contextra-vector` | `contextra-types` | 2 | 4 | 3 | `ChunkSlot`×2, `try_narrow`×2 |
| `contextra-engine` | `contextra-types` | 2 | 4 | 3 | `GenerationId`×2, `ChunkSlot`×2 |
| `contextra-engine` | `contextra-crypto` | 2 | 4 | 3 | `InstallKey`×3, `SecretString::new` |
| `contextra-graph` | `contextra-types` | 2 | 5 | 3 | `EntityId`×3, `PprConfig`×2 |
| `storebench` | `contextra-types` | 2 | 7 | 7 | `ContextraError`×6, `AwaitLevel` |
| `contextra-bench` | `contextra-types` | 3 | 3 | 2 | `ChunkSlot`, `Result`, `ContextraError::capability_unsupported` |
| `contextra-bench` | `contextra-vector` | 3 | 3 | 1 | `DistanceMetric`, `RoaringBitmap`, `index` |
| `contextra-engine` | `contextra-text` | 3 | 6 | 2 | `LocalResult`×4, `tail`, `tail::PostingSource` |

**Nur in Tests/Benches/Beispielen** (für das Produkt irrelevant, aber sie koppeln den Test-Build):

| Von | Nach | Fundstellen | Symbole |
|---|---|---:|---|
| `contextra-bench` | `contextra-ports` | 1 | `StorageEngine` |
| `contextra-bench` | `contextra-sys` | 1 | `ensure_fd_limit` |
| `contextra-checkpoint` | `contextra-testkit` | 1 | `crash_vfs` |
| `contextra-checkpoint` | `contextra-types` | 10 | `Result`×7, `TxId`×2, `ContextraError` |
| `contextra-crypto` | `contextra-testkit` | 1 | `crash_vfs` |
| `contextra-engine` | `contextra-graph` | 4 | `CsrGraph`×4 |
| `contextra-engine` | `contextra-testkit` | 3 | `crash_vfs`×3 |
| `contextra-store` | `contextra-testkit` | 24 | `ManualClock`×5, `crash_vfs`×4, `ReferenceModel`×4, `bench_support::require_real_fsync`×2 … (+7) |
| `contextra-sys` | `contextra-testkit` | 2 | `bench_support::bench_data_dir`, `bench_support::require_real_fsync_in` |
| `contextra-vector` | `contextra-ports` | 2 | `VectorIndex`×2 |

### 2.4 Hub-Symbole (Kandidaten für types/ports)

Symbole, die aus einem Nicht-Basis-Crate von mindestens 3 verschiedenen Crates im prod-Code importiert werden. Wer sie in ein schmales Basis-Crate verschiebt, kann viele Kanten kappen.

Keine.

### 2.5 API-Lecks

Öffentliche Items, deren Signatur oder öffentliche Felder Typen anderer Workspace-Crates enthalten, sowie `pub use` fremder Crates. Diese Stellen machen eine Entkopplung am schwersten, weil Nutzer des Crates die fremde Abhängigkeit mitsehen.

| Crate | Komponente | Item | Fremde Crates | Fundstelle |
|---|---|---|---|---|
| `contextra` | `(crate-root)` | `pub use contextra_ingest::sections::Section` | `contextra-ingest` | `src/lib.rs:48` |
| `contextra` | `provider` | `enum ProviderStatus` | `contextra-ports` | `src/provider.rs:17` |
| `contextra-bench` | `ann_benchmarks` | `fn compute_ground_truth` | `contextra-vector` | `src/ann_benchmarks.rs:99` |
| `contextra-cli` | `commands` | `fn verify_erased` | `contextra` | `src/commands.rs:139` |
| `contextra-crypto` | `error` | `enum CryptoError` | `contextra-types` | `src/error.rs:19` |
| `contextra-engine` | `(crate-root)` | `pub use contextra_store::lsm::DurabilityMode` | `contextra-store` | `src/lib.rs:45` |
| `contextra-engine` | `search::fusion` | `struct SignalHit` | `contextra-types` | `src/search/fusion.rs:24` |
| `contextra-engine` | `search::fusion` | `struct FusedHit` | `contextra-types` | `src/search/fusion.rs:31` |
| `contextra-engine` | `search::hydrate` | `fn hydrate_once` | `contextra-store` | `src/search/hydrate.rs:32` |
| `contextra-graph` | `(crate-root)` | `pub use contextra_types::EntityId` | `contextra-types` | `src/lib.rs:46` |
| `contextra-infer-http` | `error` | `struct SystemClock` | `contextra-ports` | `src/error.rs:138` |
| `contextra-infer-http` | `factory` | `struct BuiltProvider` | `contextra-ports` | `src/factory.rs:188` |
| `contextra-mcp` | `config` | `fn verify_embedding_provider` | `contextra-types` | `src/config.rs:78` |
| `contextra-mcp` | `config` | `fn create_embedding_provider` | `contextra-types` | `src/config.rs:231` |
| `contextra-mcp` | `config` | `fn create_llm_text_generator` | `contextra-types` | `src/config.rs:300` |
| `contextra-mcp` | `explain` | `struct ExplainResponse` | `contextra-types` | `src/explain.rs:23` |
| `contextra-mcp` | `server` | `struct McpServer` | `contextra`, `contextra-ports` | `src/server.rs:13` |
| `contextra-ports` | `observer` | `struct ErasureEvent` | `contextra-types` | `src/observer.rs:29` |
| `contextra-store` | `csg2` | `fn encode_csg2_container` | `contextra-crypto` | `src/csg2.rs:217` |
| `contextra-store` | `csg2` | `fn encode_csg2_vector` | `contextra-crypto` | `src/csg2.rs:550` |
| `contextra-store` | `csg2` | `fn decode_csg2_vector` | `contextra-crypto` | `src/csg2.rs:637` |
| `contextra-store` | `csg2` | `fn encode_csg2_text` | `contextra-crypto` | `src/csg2.rs:697` |
| `contextra-store` | `csg2` | `fn decode_csg2_text` | `contextra-crypto` | `src/csg2.rs:780` |
| `contextra-store` | `csg2` | `fn encode_csg2_vis` | `contextra-crypto` | `src/csg2.rs:835` |
| `contextra-store` | `csg2` | `fn decode_csg2_vis` | `contextra-crypto` | `src/csg2.rs:884` |
| `contextra-store` | `lsm::actor` | `struct FlushBarrierSnapshot` | `contextra-ports` | `src/lsm/actor.rs:58` |
| `contextra-store` | `lsm::actor` | `struct ActorInit` | `contextra-crypto` | `src/lsm/actor.rs:88` |
| `contextra-store` | `lsm::config` | `struct LsmConfig` | `contextra-crypto`, `contextra-types` | `src/lsm/config.rs:16` |
| `contextra-store` | `lsm::config` | `pub use contextra_types::DurabilityMode` | `contextra-types` | `src/lsm/config.rs:10` |
| `contextra-store` | `lsm::tests` | `pub use contextra_types::TOMBSTONE_BIT` | `contextra-types` | `src/lsm/tests.rs:7` |
| `contextra-store` | `record` | `fn wal_op_key` | `contextra-ports` | `src/record.rs:156` |
| `contextra-store` | `record` | `fn decode_catalog_key` | `contextra-types` | `src/record.rs:269` |
| `contextra-store` | `vis_table` | `fn encode_vis_table_snapshot` | `contextra-ports` | `src/vis_table.rs:40` |
| `contextra-store` | `wal::mfw5` | `fn replay_segment_streaming` | `contextra-crypto` | `src/wal/mfw5.rs:1157` |
| `contextra-store` | `wal::mfw5` | `fn scan_segment_readonly` | `contextra-crypto` | `src/wal/mfw5.rs:1253` |
| `contextra-store` | `wal::mfw5` | `fn inspect_wal_dir` | `contextra-crypto` | `src/wal/mfw5.rs:1451` |
| `contextra-store` | `wal::mfw5` | `fn repair_wal_dir` | `contextra-crypto` | `src/wal/mfw5.rs:1536` |
| `contextra-store` | `wal` | `pub use contextra_crypto::crypto::KeyManager` | `contextra-crypto` | `src/wal/mod.rs:8` |
| `contextra-testkit` | `conformance::clock` | `fn run_clock_suite` | `contextra-ports` | `src/conformance/clock.rs:24` |
| `contextra-testkit` | `conformance::metrics` | `fn run_metrics_sink_suite` | `contextra-ports` | `src/conformance/metrics.rs:22` |
| `contextra-testkit` | `conformance::rng` | `fn run_rng_suite` | `contextra-ports` | `src/conformance/rng.rs:26` |
| `contextra-testkit` | `conformance::storage` | `fn run_storage_engine_suite` | `contextra-ports` | `src/conformance/storage.rs:39` |
| `contextra-testkit` | `conformance::text` | `fn run_text_index_suite` | `contextra-ports` | `src/conformance/text.rs:31` |
| `contextra-testkit` | `conformance::vector` | `fn run_vector_index_suite` | `contextra-ports` | `src/conformance/vector.rs:37` |
| `contextra-testkit` | `conformance::vfs` | `fn run_vfs_suite` | `contextra-ports` | `src/conformance/vfs.rs:24` |
| `contextra-testkit` | `contract::conformance` | `fn assert_embedding_contract` | `contextra-ports` | `src/contract/conformance.rs:87` |
| `contextra-testkit` | `contract::conformance` | `fn assert_observability_contract` | `contextra-ports` | `src/contract/conformance.rs:109` |
| `contextra-testkit` | `contract::conformance` | `fn assert_reranker_contract` | `contextra-ports` | `src/contract/conformance.rs:114` |
| `contextra-testkit` | `contract::conformance` | `fn assert_storage_engine_contract` | `contextra-ports` | `src/contract/conformance.rs:127` |
| `contextra-testkit` | `contract::conformance` | `fn assert_vfs_file_contract` | `contextra-ports` | `src/contract/conformance.rs:149` |
| `contextra-testkit` | `contract::conformance` | `fn assert_read_gate_contract` | `contextra-ports` | `src/contract/conformance.rs:157` |
| `contextra-testkit` | `contract::conformance` | `fn assert_seal_contract` | `contextra-ports` | `src/contract/conformance.rs:175` |
| `contextra-testkit` | `contract::conformance` | `fn assert_erasure_contract` | `contextra-ports` | `src/contract/conformance.rs:188` |
| `contextra-testkit` | `contract::conformance` | `fn assert_egress_policy_contract` | `contextra-ports` | `src/contract/conformance.rs:216` |
| `contextra-testkit` | `(crate-root)` | `fn mint_witness_for_tests` | `contextra-ports`, `contextra-types` | `src/lib.rs:141` |
| `contextra-text` | `inverted::scanner` | `struct TextScanner` | `contextra-ports` | `src/inverted/scanner.rs:45` |
| `contextra-text` | `inverted::scanner` | `fn text_scanner` | `contextra-ports` | `src/inverted/scanner.rs:275` |
| `contextra-text` | `(crate-root)` | `struct Bm25Scorer` | `contextra-ports` | `src/lib.rs:102` |
| `contextra-text` | `stream` | `struct Bm25CandidateStream` | `contextra-ports` | `src/stream.rs:42` |
| `contextra-text` | `tail` | `type FrozenPostings` | `contextra-types` | `src/tail.rs:17` |
| `contextra-text` | `types` | `struct DocId` | `contextra-types` | `src/types.rs:6` |
| `contextra-text` | `types` | `struct TextHit` | `contextra-types` | `src/types.rs:54` |
| `contextra-text` | `wand` | `fn block_max_wand_search` | `contextra-ports` | `src/wand.rs:266` |
| `contextra-vector` | `distance` | `fn compute_distance` | `contextra-simd` | `src/distance.rs:56` |
| `contextra-vector` | `distance` | `fn compute_distance_trusted` | `contextra-simd` | `src/distance.rs:65` |
| `contextra-vector` | `distance` | `fn compute_distance_f32_bytes_trusted` | `contextra-simd` | `src/distance.rs:72` |
| `contextra-vector` | `distance` | `fn cosine_distance` | `contextra-simd` | `src/distance.rs:82` |
| `contextra-vector` | `distance` | `fn dot_product_distance` | `contextra-simd` | `src/distance.rs:87` |
| `contextra-vector` | `distance` | `fn euclidean_distance` | `contextra-simd` | `src/distance.rs:92` |
| `contextra-vector` | `persistence` | `pub use contextra_sys::durable` | `contextra-sys` | `src/persistence/mod.rs:9` |
| `contextra-vector` | `types` | `struct ScoredDocument` | `contextra-types` | `src/types.rs:38` |
| `contextra-vector` | `types` | `pub use contextra_types::ChunkSlot` | `contextra-types` | `src/types.rs:8` |
| `storebench` | `corpus` | `fn brute_force_bm25_reference` | `contextra-types` | `src/corpus.rs:267` |
| `storebench` | `measure` | `fn read_proc_self_memory` | `contextra-types` | `src/measure.rs:160` |
| `storebench` | `measure` | `fn bench_tempdir` | `contextra-types` | `src/measure.rs:179` |
| `storebench` | `measure` | `fn worker_rss` | `contextra-types` | `src/measure.rs:274` |
| `storebench` | `measure` | `fn worker_coldstart` | `contextra-types` | `src/measure.rs:294` |
| `storebench` | `measure` | `fn worker_search` | `contextra-types` | `src/measure.rs:317` |
| `storebench` | `measure` | `fn worker_write` | `contextra-types` | `src/measure.rs:405` |
| `storebench` | `measure` | `fn worker_erasure` | `contextra-types` | `src/measure.rs:426` |
| `storebench` | `measure` | `fn worker_crash_writer` | `contextra-types` | `src/measure.rs:500` |
| `storebench` | `measure` | `fn worker_crash_verify` | `contextra-types` | `src/measure.rs:529` |
| `storebench` | `measure` | `fn run_prepare_db` | `contextra-types` | `src/measure.rs:577` |
| `storebench` | `measure` | `fn measure_rss_scale` | `contextra-types` | `src/measure.rs:602` |
| `storebench` | `measure` | `fn measure_coldstart` | `contextra-types` | `src/measure.rs:639` |
| `storebench` | `measure` | `fn measure_search` | `contextra-types` | `src/measure.rs:677` |
| `storebench` | `measure` | `fn measure_write_throughput` | `contextra-types` | `src/measure.rs:730` |
| `storebench` | `measure` | `fn measure_erasure` | `contextra-types` | `src/measure.rs:758` |
| `storebench` | `measure` | `fn measure_crash` | `contextra-types` | `src/measure.rs:790` |
| `storebench` | `measure` | `fn run_recall_validation` | `contextra-types` | `src/measure.rs:924` |
| `storebench` | `report` | `fn write_entscheidung_md` | `contextra-types` | `src/report.rs:253` |

## 3. Kantenliste

| Von | Nach | prod Fundstellen | prod Symbole | dev Fundstellen | Cargo-Art |
|---|---|---:|---:|---:|---|
| `contextra-store` | `contextra-ports` | 122 | 37 | 221 | normal |
| `contextra-store` | `contextra-types` | 84 | 34 | 170 | normal |
| `contextra-testkit` | `contextra-ports` | 48 | 39 | 10 | normal |
| `contextra-testkit` | `contextra-types` | 44 | 13 | 13 | normal |
| `contextra-text` | `contextra-types` | 35 | 17 | 120 | normal? |
| `contextra-infer-http` | `contextra-types` | 22 | 8 | 0 | normal? |
| `contextra-engine` | `contextra-store` | 19 | 8 | 19 | normal |
| `contextra-infer-http` | `contextra-ports` | 17 | 15 | 3 | normal? |
| `contextra-text` | `contextra-ports` | 17 | 7 | 98 | normal? |
| `contextra-store` | `contextra-crypto` | 15 | 7 | 19 | dev/normal |
| `contextra-mcp` | `contextra` | 13 | 9 | 21 | normal |
| `contextra-store` | `contextra-sys` | 13 | 9 | 2 | normal |
| `contextra-vector` | `contextra-simd` | 13 | 13 | 1 | normal |
| `contextra-cli` | `contextra` | 12 | 10 | 1 | normal |
| `contextra-mcp` | `contextra-types` | 11 | 7 | 4 | normal |
| `contextra` | `contextra-ingest` | 8 | 8 | 0 | normal |
| `contextra-engine` | `contextra-ports` | 8 | 6 | 9 | normal |
| `contextra-vector` | `contextra-sys` | 7 | 6 | 0 | normal |
| `storebench` | `contextra-types` | 7 | 2 | 0 | normal |
| `contextra-engine` | `contextra-text` | 6 | 3 | 2 | normal |
| `contextra-graph` | `contextra-types` | 5 | 2 | 24 | normal |
| `contextra-engine` | `contextra-crypto` | 4 | 2 | 0 | normal |
| `contextra-engine` | `contextra-types` | 4 | 2 | 55 | normal |
| `contextra-engine` | `contextra-vector` | 4 | 4 | 11 | normal |
| `contextra-vector` | `contextra-types` | 4 | 2 | 5 | normal |
| `contextra-bench` | `contextra-types` | 3 | 3 | 2 | normal |
| `contextra-bench` | `contextra-vector` | 3 | 3 | 0 | normal |
| `contextra-crypto` | `contextra-types` | 3 | 1 | 2 | normal |
| `contextra-graph` | `contextra-ports` | 3 | 2 | 15 | normal |
| `contextra-ports` | `contextra-types` | 3 | 2 | 15 | normal |
| `contextra` | `contextra-engine` | 2 | 2 | 0 | normal |
| `contextra` | `contextra-infer-http` | 2 | 2 | 0 | normal? |
| `contextra` | `contextra-ports` | 2 | 2 | 0 | normal |
| `contextra` | `contextra-types` | 2 | 2 | 2 | normal |
| `contextra-bench` | `contextra-store` | 2 | 2 | 0 | normal |
| `contextra-checkpoint` | `contextra-ports` | 2 | 1 | 0 | normal |
| `contextra-crypto` | `contextra-ports` | 2 | 1 | 2 | normal |
| `storebench` | `contextra` | 2 | 2 | 0 | normal |
| `contextra-bench` | `contextra-engine` | 1 | 1 | 1 | normal |
| `contextra-mcp` | `contextra-ports` | 1 | 1 | 39 | normal |
| `contextra-bench` | `contextra-ports` | 0 | 0 | 1 | normal |
| `contextra-bench` | `contextra-sys` | 0 | 0 | 1 | dev |
| `contextra-checkpoint` | `contextra-testkit` | 0 | 0 | 1 | dev |
| `contextra-checkpoint` | `contextra-types` | 0 | 0 | 10 | normal |
| `contextra-crypto` | `contextra-testkit` | 0 | 0 | 1 | dev |
| `contextra-engine` | `contextra-graph` | 0 | 0 | 4 | – |
| `contextra-engine` | `contextra-testkit` | 0 | 0 | 3 | dev |
| `contextra-store` | `contextra-testkit` | 0 | 0 | 24 | dev |
| `contextra-sys` | `contextra-testkit` | 0 | 0 | 2 | dev |
| `contextra-vector` | `contextra-ports` | 0 | 0 | 2 | normal |

## 4. Crates im Detail

### contextra

- Pfad: `crates/contextra` · Zeilen: 2193 · Rust-Dateien: 10 · Ring: 4
- Interne Cargo-Abhängigkeiten: `contextra-engine` (normal), `contextra-infer-http` (normal/optional via http-embeddings), `contextra-ingest` (normal), `contextra-ports` (normal), `contextra-types` (normal)

**Ausgehend (Importe aus anderen Workspace-Crates)**

| Ziel | prod | dev | Dateien (prod) | Symbole (prod) | Symbole (nur dev) |
|---|---:|---:|---:|---|---|
| `contextra-ingest` | 8 | 0 | 2 | `format::FormatId`, `registry::ExtractorRegistry`, `detect`, `extractor`, `limits`, `sections`, `formats::text::markdown`, `sections::Section` | – |
| `contextra-engine` | 2 | 0 | 2 | `ScopeOpts`, `Engine` | – |
| `contextra-infer-http` | 2 | 0 | 1 | `factory`, `factory::build` | – |
| `contextra-ports` | 2 | 0 | 2 | `clock`, `EmbeddingProvider` | – |
| `contextra-types` | 2 | 2 | 1 | `ContextraError`, `ContextraError::InvalidInput` | `ErrorClass::Input`, `CollectionName` |

**Pro Komponente**

- `(crate-root)` (252 Zeilen)
  - → `contextra-engine`: prod: `Engine`
  - → `contextra-ingest`: prod: `sections::Section`
- `builder` (224 Zeilen)
  - → `contextra-types`: dev: `ErrorClass::Input`
- `erase` (380 Zeilen)
  - → `contextra-engine`: prod: `ScopeOpts`
  - → `contextra-ports`: prod: `clock`
- `ingest` (525 Zeilen)
  - → `contextra-ingest`: prod: `format::FormatId`, `registry::ExtractorRegistry`, `detect`, `extractor`, `limits`, `sections`, `formats::text::markdown`
  - → `contextra-types`: dev: `CollectionName`
- `provider` (82 Zeilen)
  - → `contextra-infer-http`: prod: `factory`, `factory::build`
  - → `contextra-ports`: prod: `EmbeddingProvider`
  - → `contextra-types`: prod: `ContextraError`, `ContextraError::InvalidInput`

**Öffentliche Schnittstelle** (erreichbar über `pub mod`-Kette oder `pub use`)

- `(crate-root)`
  - 2 fn, 1 struct
    - `struct Contextra` · 10 Methoden
    - `fn builder`
    - `fn open`
- `builder`
  - 1 struct
    - `struct ContextraBuilder` · 7 Methoden
- `provider`
  - 1 enum
    - `enum ProviderStatus` · 1 Methoden ⚠ fremd: `contextra-ports`
- Zusätzlich 11 `pub`-Items in privaten Modulen ohne Re-Export (nicht Teil der echten API).
- ⚠ Re-Exporte **fremder Crates**: `contextra_ingest::sections::Section`

**Eingehend (wer nutzt dieses Crate)**

| Nutzer | Symbole prod | Symbole dev |
|---|---|---|
| `contextra-mcp` | `ContextraError::NotFound`×3, `open`×2, `ScopeOpts::default`×2, `MetadataScalar::Str`, `Contextra`, `SearchQuery`, `chunk_text`, `Section`, `ExpectedVersion` | – |
| `contextra-cli` | `builder`×2, `DiskCheck::NotPossible`×2, `source_hash`, `unix_timestamp_s`, `verify_erased`, `DiskCheck::Clean`, `DiskCheck::Residue`, `provider`, `ContextraError::DurabilityOutcomeUnknown`, `ProviderStatus` | `SkippedFile` |
| `storebench` | `open`, `EraseTarget::Document` | – |

**Nach außen ungenutzte öffentliche Items (Heuristik, 1 von 5)**: `ContextraBuilder`

### contextra-arch-tests

- Pfad: `tests/arch` · Zeilen: 2955 · Rust-Dateien: 7
- Interne Cargo-Abhängigkeiten: keine

**Ausgehend (Importe aus anderen Workspace-Crates)**

Keine.

**Pro Komponente**

Keine Importe aus anderen Workspace-Crates.

**Öffentliche Schnittstelle** (erreichbar über `pub mod`-Kette oder `pub use`)

- `(crate-root)`
  - 8 const, 1 enum, 23 fn, 3 struct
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
    - `struct SyncAusnahme`
    - `const SYNC_AUSNAHMEN`
    - `fn check_sync_ausserhalb_sys`
    - `const OSRNG_ALLOWLIST`
    - `fn check_osrng_allowlist`
    - `const SCHLUESSELTYPEN`
    - `fn check_schluesseltyp_quelle`
    - `fn check_schluesseltypen`
    - `fn check_allow_quelle`
    - `fn check_kein_allow`
    - `const VEC_PORT_TYPEN`
    - `fn check_port_typ_quelle`
    - `fn check_vec_port_typen`
    - `const ASYNC_MUSTER`
    - `fn check_async_quelle`
    - `fn check_kein_async`

**Eingehend (wer nutzt dieses Crate)**

Wird von keinem anderen analysierten Workspace-Crate importiert.

**Nach außen ungenutzte öffentliche Items (Heuristik, 35 von 35)**: `Ring`, `RING_TABLE`, `UNSAFE_ISLANDS`, `Ausnahme`, `ALLOWLIST`, `parse_datum`, `ausnahme_gilt`, `ausnahme_verstoesse`, `Krate`, `ring_of`, `collect_dep_names`, `load_crates`, `check_layering`, `check_capabilities`, `strip_comments_and_strings`, `check_unsafe`, `check_d94_seq_rules`, `check_store_env_injection`, `check_d93_expect_reasons`, `SyncAusnahme`, `SYNC_AUSNAHMEN`, `check_sync_ausserhalb_sys`, `OSRNG_ALLOWLIST`, `check_osrng_allowlist`, `SCHLUESSELTYPEN`, `check_schluesseltyp_quelle`, `check_schluesseltypen`, `check_allow_quelle`, `check_kein_allow`, `VEC_PORT_TYPEN` …

### contextra-bench

- Pfad: `benchmarks/contextra-bench` · Zeilen: 4312 · Rust-Dateien: 15 · Ring: tooling
- Interne Cargo-Abhängigkeiten: `contextra-sys` (dev), `contextra-engine` (normal), `contextra-ports` (normal), `contextra-store` (normal), `contextra-text` (normal), `contextra-types` (normal), `contextra-vector` (normal)

**Ausgehend (Importe aus anderen Workspace-Crates)**

| Ziel | prod | dev | Dateien (prod) | Symbole (prod) | Symbole (nur dev) |
|---|---:|---:|---:|---|---|
| `contextra-types` | 3 | 2 | 2 | `ChunkSlot`, `Result`, `ContextraError::capability_unsupported` | `TxId` |
| `contextra-vector` | 3 | 0 | 1 | `DistanceMetric`, `RoaringBitmap`, `index` | – |
| `contextra-store` | 2 | 0 | 1 | `LsmConfig`, `record` | – |
| `contextra-engine` | 1 | 1 | 1 | `search::fusion` | `search::fusion::SignalHit` |
| `contextra-ports` | 0 | 1 | 0 | – | `StorageEngine` |
| `contextra-sys` | 0 | 1 | 0 | – | `ensure_fd_limit` |

**Pro Komponente**

- `(crate-root)` (1027 Zeilen)
  - → `contextra-types`: prod: `Result`, `ContextraError::capability_unsupported`
- `ann_benchmarks` (298 Zeilen)
  - → `contextra-types`: prod: `ChunkSlot`
  - → `contextra-vector`: prod: `DistanceMetric`, `RoaringBitmap`, `index`
- `engine_harness` (128 Zeilen)
  - → `contextra-store`: prod: `LsmConfig`, `record`
- `matrix` (104 Zeilen)
  - → `contextra-engine`: prod: `search::fusion` · dev: `search::fusion::SignalHit`
  - → `contextra-types`: dev: `ChunkSlot`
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
- `engine_harness`
  - 1 const, 1 struct
    - `const BENCH_TENANT`
    - `struct BenchStore` · 6 Methoden
- `matrix`
  - 1 enum, 1 fn, 2 struct
    - `enum EvaluatedStrategy` · 1 Methoden
    - `struct StrategyMatrixRow`
    - `struct ComparisonMatrixReport`
    - `fn fuse_via_engine_weighted_rrf`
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
- Zusätzlich 8 `pub`-Items in privaten Modulen ohne Re-Export (nicht Teil der echten API).

**Eingehend (wer nutzt dieses Crate)**

Wird von keinem anderen analysierten Workspace-Crate importiert.

**Nach außen ungenutzte öffentliche Items (Heuristik, 48 von 48)**: `BenchmarkDocument`, `EngineHit`, `QueryLatencyStats`, `FullTextEngineAdapter`, `VectorEngineAdapter`, `TantivyAdapterSketch`, `LanceDbAdapterSketch`, `AnnBenchResult`, `EfPoint`, `generate_synthetic_vectors`, `compute_ground_truth`, `recall_at_k`, `run_ann_benchmark`, `run_ann_benchmark_synthetic_ci`, `run_ann_benchmark_synthetic`, `BeirDocument`, `BeirQuery`, `BeirMetrics`, `load_beir_corpus`, `load_beir_queries`, `ndcg_at_k`, `map_at_k`, `recall_at_k`, `run_beir_eval`, `LongMemEvalMetricsSummary`, `LocomoMetricsSummary`, `CombinedMetrics`, `MetricComparisonResult`, `compare_metrics`, `compare_metrics_files` …

**Auffälligkeiten**

- contextra-ports: nur in Tests/Benches genutzt, aber als normale Abhängigkeit deklariert → dev-dependency?
- contextra-text: kein Code-Zugriff gefunden (prüfen: Makro, Feature, cfg, oder entfernen)

### contextra-checkpoint

- Pfad: `crates/contextra-checkpoint` · Zeilen: 1335 · Rust-Dateien: 7 · Ring: 1
- Interne Cargo-Abhängigkeiten: `contextra-testkit` (dev), `contextra-ports` (normal), `contextra-types` (normal)

**Ausgehend (Importe aus anderen Workspace-Crates)**

| Ziel | prod | dev | Dateien (prod) | Symbole (prod) | Symbole (nur dev) |
|---|---:|---:|---:|---|---|
| `contextra-ports` | 2 | 0 | 1 | `BoxFuture`×2 | – |
| `contextra-testkit` | 0 | 1 | 0 | – | `crash_vfs` |
| `contextra-types` | 0 | 10 | 0 | – | `Result`×7, `TxId`×2, `ContextraError` |

**Pro Komponente**

- `hardlink_cloner` (631 Zeilen)
  - → `contextra-ports`: prod: `BoxFuture`×2
  - → `contextra-testkit`: dev: `crash_vfs`
- `manifest` (215 Zeilen)
  - → `contextra-types`: dev: `TxId`
- `tests/hardlink_cloner_tests.rs` (217 Zeilen)
  - → `contextra-types`: dev: `Result`×7, `ContextraError`
- `tests/manifest_fault_injection.rs` (82 Zeilen)
  - → `contextra-types`: dev: `TxId`

**Öffentliche Schnittstelle** (erreichbar über `pub mod`-Kette oder `pub use`)

- `manifest`
  - 1 struct
    - `struct CheckpointManifest` *(re-exportiert)* · 2 Methoden
- `meta`
  - 1 struct
    - `struct CheckpointMeta` *(re-exportiert)* · 2 Methoden
- Zusätzlich 4 `pub`-Items in privaten Modulen ohne Re-Export (nicht Teil der echten API).

**Eingehend (wer nutzt dieses Crate)**

Wird von keinem anderen analysierten Workspace-Crate importiert.

**Nach außen ungenutzte öffentliche Items (Heuristik, 2 von 2)**: `CheckpointManifest`, `CheckpointMeta`

**Auffälligkeiten**

- contextra-types: nur in Tests/Benches genutzt, aber als normale Abhängigkeit deklariert → dev-dependency?

### contextra-cli

- Pfad: `crates/contextra-cli` · Zeilen: 1633 · Rust-Dateien: 8 · Ring: 4
- Interne Cargo-Abhängigkeiten: `contextra` (normal), `contextra-mcp` (normal)

**Ausgehend (Importe aus anderen Workspace-Crates)**

| Ziel | prod | dev | Dateien (prod) | Symbole (prod) | Symbole (nur dev) |
|---|---:|---:|---:|---|---|
| `contextra` | 12 | 1 | 4 | `builder`×2, `DiskCheck::NotPossible`×2, `source_hash`, `unix_timestamp_s`, `verify_erased`, `DiskCheck::Clean`, `DiskCheck::Residue`, `provider`, `ContextraError::DurabilityOutcomeUnknown`, `ProviderStatus` | `SkippedFile` |

**Pro Komponente**

- `(crate-root)` (619 Zeilen)
  - → `contextra`: prod: `ContextraError::DurabilityOutcomeUnknown`
- `commands` (132 Zeilen)
  - → `contextra`: prod: `DiskCheck::NotPossible`×2, `builder`, `source_hash`, `unix_timestamp_s`, `verify_erased`, `DiskCheck::Clean`, `DiskCheck::Residue`
- `config` (255 Zeilen)
  - → `contextra`: prod: `provider`
- `mcp` (76 Zeilen)
  - → `contextra`: prod: `ProviderStatus`, `builder`
- `output` (307 Zeilen)
  - → `contextra`: dev: `SkippedFile`

**Öffentliche Schnittstelle** (erreichbar über `pub mod`-Kette oder `pub use`)

- `(crate-root)`
  - 3 const, 1 enum, 1 fn, 6 struct
    - `const DEFAULT_COLLECTION`
    - `const DEFAULT_SEARCH_K`
    - `const USAGE`
    - `struct EmbedderArgs`
    - `struct McpArgs`
    - `struct IngestArgs`
    - `struct SearchArgs`
    - `struct DeleteArgs`
    - `struct VerifyErasedArgs`
    - `enum Command`
    - `fn parse`
- `commands`
  - 4 fn
    - `fn ingest`
    - `fn search`
    - `fn delete`
    - `fn verify_erased` ⚠ fremd: `contextra`
- `config`
  - 1 const, 1 enum, 3 fn
    - `const LEGACY_DIR`
    - `enum Platform` · 1 Methoden
    - `fn resolve_data_dir`
    - `fn resolve_provider`
    - `fn ensure_data_dir`
- `error`
  - 1 fn, 1 struct
    - `struct CliError` · 6 Methoden
    - `fn exit_code`
- `mcp`
  - 1 fn
    - `fn serve`
- `output`
  - 5 fn
    - `fn format_search`
    - `fn format_ingest`
    - `fn format_delete`
    - `fn format_delete_report`
    - `fn format_verify_erased`

**Eingehend (wer nutzt dieses Crate)**

Wird von keinem anderen analysierten Workspace-Crate importiert.

**Nach außen ungenutzte öffentliche Items (Heuristik, 28 von 28)**: `ingest`, `search`, `delete`, `verify_erased`, `LEGACY_DIR`, `Platform`, `resolve_data_dir`, `resolve_provider`, `ensure_data_dir`, `CliError`, `exit_code`, `DEFAULT_COLLECTION`, `DEFAULT_SEARCH_K`, `USAGE`, `EmbedderArgs`, `McpArgs`, `IngestArgs`, `SearchArgs`, `DeleteArgs`, `VerifyErasedArgs`, `Command`, `parse`, `serve`, `format_search`, `format_ingest`, `format_delete`, `format_delete_report`, `format_verify_erased`

**Auffälligkeiten**

- contextra-mcp: kein Code-Zugriff gefunden (prüfen: Makro, Feature, cfg, oder entfernen)

### contextra-crypto

- Pfad: `crates/contextra-crypto` · Zeilen: 2215 · Rust-Dateien: 19 · Ring: 0
- Interne Cargo-Abhängigkeiten: `contextra-crypto` (dev), `contextra-testkit` (dev), `contextra-ports` (normal), `contextra-types` (normal)

**Ausgehend (Importe aus anderen Workspace-Crates)**

| Ziel | prod | dev | Dateien (prod) | Symbole (prod) | Symbole (nur dev) |
|---|---:|---:|---:|---|---|
| `contextra-types` | 3 | 2 | 2 | `ContextraError`×3 | – |
| `contextra-ports` | 2 | 2 | 2 | `Vfs`×2 | – |
| `contextra-testkit` | 0 | 1 | 0 | – | `crash_vfs` |

**Pro Komponente**

- `error` (103 Zeilen)
  - → `contextra-types`: prod: `ContextraError`×2 · dev: `ContextraError`
- `install` (66 Zeilen)
  - → `contextra-ports`: prod: `Vfs`
- `keys_file` (205 Zeilen)
  - → `contextra-ports`: prod: `Vfs`
  - → `contextra-types`: prod: `ContextraError`
- `tests/install_key.rs` (109 Zeilen)
  - → `contextra-ports`: dev: `Vfs`
- `tests/keys_file.rs` (136 Zeilen)
  - → `contextra-ports`: dev: `Vfs`
  - → `contextra-testkit`: dev: `crash_vfs`
  - → `contextra-types`: dev: `ContextraError`

**Öffentliche Schnittstelle** (erreichbar über `pub mod`-Kette oder `pub use`)

- `crypto`
  - 2 fn, 4 struct
    - `fn hkdf_expand`
    - `fn ledger_mac`
    - `struct KdfParams` · 3 Methoden
    - `struct SecretString` · 1 Methoden
    - `struct KeysHeader`
    - `struct KeyManager` · 6 Methoden
- `error`
  - 1 enum, 1 type
    - `type Result`
    - `enum CryptoError` · 1 Methoden ⚠ fremd: `contextra-types`
- `install`
  - 1 const, 1 struct
    - `const INSTALL_KEY_FILE`
    - `struct InstallKey` · 2 Methoden
- `keys_file`
  - 1 const
    - `const KEYS_FILE`

**Eingehend (wer nutzt dieses Crate)**

| Nutzer | Symbole prod | Symbole dev |
|---|---|---|
| `contextra-store` | `KeyManager`×6, `ledger_mac`×2, `SecretString`×2, `keys_file::KEYS_FILE`×2, `hkdf_expand`, `KdfParams::DEFAULT`, `crypto::KeyManager` | `SecretString::new`×13, `KeyManager::create` |
| `contextra-engine` | `InstallKey`×3, `SecretString::new` | – |

**Nach außen ungenutzte öffentliche Items (Heuristik, 5 von 11)**: `KdfParams`, `KeysHeader`, `Result`, `CryptoError`, `INSTALL_KEY_FILE`

**Auffälligkeiten**

- contextra-crypto: kein Code-Zugriff gefunden (prüfen: Makro, Feature, cfg, oder entfernen)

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

- Pfad: `crates/contextra-engine` · Zeilen: 13148 · Rust-Dateien: 62 · Ring: 3
- Interne Cargo-Abhängigkeiten: `contextra-testkit` (dev), `contextra-crypto` (normal), `contextra-ports` (normal), `contextra-store` (normal), `contextra-text` (normal), `contextra-types` (normal), `contextra-vector` (normal)

**Ausgehend (Importe aus anderen Workspace-Crates)**

| Ziel | prod | dev | Dateien (prod) | Symbole (prod) | Symbole (nur dev) |
|---|---:|---:|---:|---|---|
| `contextra-store` | 19 | 19 | 12 | `record`×8, `LsmStorage`×3, `record::MetadataScalar`×2, `lsm::DurabilityMode`×2, `record::DocumentManifest`, `record::ManifestSource`, `io_seam::RealFs`, `txn::SnapshotGuard` | `LsmConfig`×5, `csg2`×2, `record::RecordFlags::new` |
| `contextra-ports` | 8 | 9 | 4 | `MetricsSink`×3, `FrozenCollectionView`, `CommitRequest`, `CommitApplier`, `erasure`, `scanner` | `StorageEngine`×2, `clock::Clock::monotonic_nanos`×2, `Clock`, `clock::SystemClock::new`, `Vfs` |
| `contextra-text` | 6 | 2 | 2 | `LocalResult`×4, `tail`, `tail::PostingSource` | `tail::SegmentPostings` |
| `contextra-crypto` | 4 | 0 | 3 | `InstallKey`×3, `SecretString::new` | – |
| `contextra-types` | 4 | 55 | 3 | `GenerationId`×2, `ChunkSlot`×2 | `Result`×26, `EntityId::from_key`×7, `DocId`×4, `ContextraError`×3, `TenantId`×3 … (+7) |
| `contextra-vector` | 4 | 11 | 2 | `DistanceMetric`, `index`, `index::SearchRequest`, `recommended_ef` | `DistanceMetric::Cosine`×5, `DocId`×2, `RoaringBitmap`, `acorn`, `DocId::try_from` |
| `contextra-graph` | 0 | 4 | 0 | – | `CsrGraph`×4 |
| `contextra-testkit` | 0 | 3 | 0 | – | `crash_vfs`×3 |

**Pro Komponente**

- `(crate-root)` (50 Zeilen)
  - → `contextra-store`: prod: `lsm::DurabilityMode`, `record`
- `apply` (2051 Zeilen)
  - → `contextra-ports`: prod: `FrozenCollectionView`
  - → `contextra-store`: prod: `record::MetadataScalar`, `record`, `record::DocumentManifest` · dev: `record`, `record::RecordFlags::new`, `record::ManifestSource`, `csg2`
  - → `contextra-text`: prod: `LocalResult`×4, `tail` · dev: `tail::PostingSource`, `tail::SegmentPostings`
  - → `contextra-types`: dev: `ChunkSlot`×2
  - → `contextra-vector`: prod: `DistanceMetric`, `index` · dev: `index::SearchRequest`, `RoaringBitmap`
- `collection` (1307 Zeilen)
  - → `contextra-crypto`: prod: `InstallKey`
  - → `contextra-store`: prod: `record`×2, `record::ManifestSource`, `LsmStorage` · dev: `LsmConfig`, `record`
  - → `contextra-types`: dev: `ErrorClass::Input`
- `commit` (621 Zeilen)
  - → `contextra-store`: prod: `record`×2 · dev: `record`
  - → `contextra-types`: prod: `GenerationId`×2 · dev: `ContextraError`, `GenerationId`
- `engine` (370 Zeilen)
  - → `contextra-crypto`: prod: `InstallKey`, `SecretString::new`
  - → `contextra-ports`: prod: `CommitRequest`, `CommitApplier`
  - → `contextra-store`: prod: `record`, `lsm::DurabilityMode`, `io_seam::RealFs`
- `erasure` (341 Zeilen)
  - → `contextra-ports`: prod: `erasure`, `scanner`
  - → `contextra-store`: prod: `LsmStorage`
- `metrics_names` (90 Zeilen)
  - → `contextra-ports`: prod: `MetricsSink`×3 · dev: `MetricsSink`
- `packer` (467 Zeilen)
  - → `contextra-crypto`: prod: `InstallKey`
  - → `contextra-store`: dev: `io_seam::RealFs`
- `search` (550 Zeilen)
  - → `contextra-store`: prod: `record::MetadataScalar`, `LsmStorage`, `record`, `txn::SnapshotGuard`
  - → `contextra-text`: prod: `tail::PostingSource`
  - → `contextra-types`: prod: `ChunkSlot`×2
  - → `contextra-vector`: prod: `index::SearchRequest`, `recommended_ef`
- `tests/auto_extraction_runtime_mode.rs` (232 Zeilen)
  - → `contextra-types`: dev: `Result`
- `tests/auto_extraction_wiring.rs` (284 Zeilen)
  - → `contextra-types`: dev: `EntityId::from_key`×5
- `tests/auto_triple_extraction.rs` (122 Zeilen)
  - → `contextra-types`: dev: `EntityId::from_key`×2
- `tests/catalog.rs` (184 Zeilen)
  - → `contextra-store`: dev: `LsmConfig`, `record`
- `tests/chunker_golden_tests.rs` (625 Zeilen)
  - → `contextra-types`: dev: `DocId`
- `tests/chunker_hardening_tests.rs` (164 Zeilen)
  - → `contextra-types`: dev: `DocId`
- `tests/chunker_robustness.rs` (71 Zeilen)
  - → `contextra-types`: dev: `DocId`
- `tests/collection_tenant_isolation_veto_f10.rs` (26 Zeilen)
  - → `contextra-types`: dev: `DocId`
- `tests/commit_crash.rs` (156 Zeilen)
  - → `contextra-testkit`: dev: `crash_vfs`
  - → `contextra-types`: dev: `TenantId`
- `tests/commit_semantics.rs` (293 Zeilen)
  - → `contextra-testkit`: dev: `crash_vfs`
  - → `contextra-types`: dev: `AwaitLevel::Gated`
- `tests/crud_error_robustness.rs` (111 Zeilen)
  - → `contextra-types`: dev: `ContextraError`, `Result`
- `tests/decay_and_expiry.rs` (165 Zeilen)
  - → `contextra-ports`: dev: `Clock`
  - → `contextra-types`: dev: `Result`×2, `MemoryType`
- `tests/document_lifecycle.rs` (190 Zeilen)
  - → `contextra-store`: dev: `LsmConfig`, `record`
- `tests/en_regressions.rs` (173 Zeilen)
  - → `contextra-store`: dev: `LsmConfig`, `record`
- `tests/erase.rs` (397 Zeilen)
  - → `contextra-types`: dev: `TenantId::SYSTEM`×2
- `tests/erase_residue.rs` (583 Zeilen)
  - → `contextra-ports`: dev: `clock::Clock::monotonic_nanos`×2, `StorageEngine`, `clock::SystemClock::new`
  - → `contextra-store`: dev: `csg2`
  - → `contextra-types`: dev: `ErrorClass`
- `tests/export_import_roundtrip.rs` (97 Zeilen)
  - → `contextra-types`: dev: `ContextraError`, `Result`
- `tests/filter_metadata_eval.rs` (374 Zeilen)
  - → `contextra-store`: dev: `record::ManifestSource`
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
- `tests/invariant_tenant_isolation.rs` (130 Zeilen)
  - → `contextra-types`: dev: `Result`×2
- `tests/metrics_instrumentation.rs` (209 Zeilen)
  - → `contextra-ports`: dev: `MetricsSink`
  - → `contextra-types`: dev: `Result`×5
- `tests/openie_determinism_and_provenance.rs` (200 Zeilen)
  - → `contextra-types`: dev: `Result`
- `tests/query_builder_scope_acorn.rs` (258 Zeilen)
  - → `contextra-graph`: dev: `CsrGraph`
  - → `contextra-vector`: dev: `DistanceMetric::Cosine`×2, `DocId`×2, `acorn`, `DocId::try_from`
- `tests/query_builder_time_travel.rs` (88 Zeilen)
  - → `contextra-types`: dev: `Result`
- `tests/rule_based_extraction_determinism.rs` (177 Zeilen)
  - → `contextra-types`: dev: `Result`
- `tests/support/mod.rs` (120 Zeilen)
  - → `contextra-ports`: dev: `Vfs`
  - → `contextra-store`: dev: `record`
  - → `contextra-testkit`: dev: `crash_vfs`
- `tests/tenant_collection_handle_sharing.rs` (76 Zeilen)
  - → `contextra-types`: dev: `Result`×2, `TenantId`
- `tests/tenant_index_persistence_reload.rs` (128 Zeilen)
  - → `contextra-types`: dev: `Result`×2, `TenantId`, `ContextraError::Erased`, `ErasureState::Completed`
- `tests/tenant_policy_required.rs` (65 Zeilen)
  - → `contextra-types`: dev: `Result`×2
- `tests/tenant_wrapper_coverage.rs` (213 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `Result`
- `tests/v3e_red.rs` (354 Zeilen)
  - → `contextra-store`: dev: `LsmConfig`, `record`
  - → `contextra-types`: dev: `AwaitLevel::Gated`

**Öffentliche Schnittstelle** (erreichbar über `pub mod`-Kette oder `pub use`)

- `apply`
  - 1 struct
    - `struct EngineApplier` *(re-exportiert)* · 2 Methoden
- `collection`
  - 1 struct
    - `struct ErasureMarks` *(re-exportiert)* · 5 Methoden
- `search`
  - 4 const, 1 enum, 5 fn, 8 struct
    - `const RRF_K`
    - `const DEFAULT_VECTOR_WEIGHT`
    - `const DEFAULT_TEXT_WEIGHT`
    - `const DEFAULT_TERTIARY_WEIGHT`
    - `struct SignalHit` ⚠ fremd: `contextra-types`
    - `struct FusedHit` ⚠ fremd: `contextra-types`
    - `struct WeightedSignal`
    - `fn fuse_weighted`
    - `struct HydratedHit`
    - `fn hydrate_once` ⚠ fremd: `contextra-store`
    - `struct Principal` · 2 Methoden
    - `struct ScopeOpts`
    - `struct QueryScope` · 5 Methoden
    - `enum DegradePolicy`
    - `struct SignalOutput`
    - `fn run_signals_parallel`
    - `fn run_vector_signal`
    - `fn run_text_signal`
- Zusätzlich 52 `pub`-Items in privaten Modulen ohne Re-Export (nicht Teil der echten API).
- ⚠ Re-Exporte **fremder Crates**: `contextra_store::lsm::DurabilityMode`

**Eingehend (wer nutzt dieses Crate)**

| Nutzer | Symbole prod | Symbole dev |
|---|---|---|
| `contextra` | `ScopeOpts`, `Engine` | – |
| `contextra-bench` | `search::fusion` | `search::fusion::SignalHit` |

**Nach außen ungenutzte öffentliche Items (Heuristik, 18 von 20)**: `EngineApplier`, `ErasureMarks`, `RRF_K`, `DEFAULT_VECTOR_WEIGHT`, `DEFAULT_TEXT_WEIGHT`, `DEFAULT_TERTIARY_WEIGHT`, `FusedHit`, `WeightedSignal`, `fuse_weighted`, `HydratedHit`, `hydrate_once`, `Principal`, `QueryScope`, `DegradePolicy`, `SignalOutput`, `run_signals_parallel`, `run_vector_signal`, `run_text_signal`

**Auffälligkeiten**

- contextra-graph: genutzt, aber nicht in Cargo.toml deklariert (cfg-/Feature-Pfad oder Fehler)

### contextra-graph

- Pfad: `crates/contextra-graph` · Zeilen: 10545 · Rust-Dateien: 63 · Ring: 0
- Interne Cargo-Abhängigkeiten: `contextra-graph` (dev), `contextra-ports` (normal), `contextra-types` (normal)

**Ausgehend (Importe aus anderen Workspace-Crates)**

| Ziel | prod | dev | Dateien (prod) | Symbole (prod) | Symbole (nur dev) |
|---|---:|---:|---:|---|---|
| `contextra-types` | 5 | 24 | 3 | `EntityId`×3, `PprConfig`×2 | `Edge::new`×5, `Entity::new`×4, `PprAlgorithm::Auto`×4, `ContextraError::SegmentCorrupt`×2, `Result`×2 … (+5) |
| `contextra-ports` | 3 | 15 | 3 | `SourceScope`×2, `StorageEngine` | `GraphIndex`×6, `erasure::Bytes`×3, `AllSources`, `GraphIndex::multi_traverse_at`, `graph_index::GraphIndex` |

**Pro Komponente**

- `(crate-root)` (51 Zeilen)
  - → `contextra-types`: prod: `EntityId`
- `csr` (4176 Zeilen)
  - → `contextra-ports`: prod: `StorageEngine`, `SourceScope` · dev: `StorageEngine`×2, `GraphIndex`, `AllSources`, `GraphIndex::multi_traverse_at`
  - → `contextra-types`: prod: `EntityId`×2, `PprConfig`×2 · dev: `Result`×2, `Entity`, `ContextraError::UnsupportedStoreVersion`, `ContextraError::SegmentCorrupt` … (+2)
- `erasure` (535 Zeilen)
  - → `contextra-ports`: dev: `erasure::Bytes`×3, `StorageEngine`
  - → `contextra-types`: dev: `Entity::new`×4, `Edge::new`×3
- `ppr` (2357 Zeilen)
  - → `contextra-ports`: prod: `SourceScope`
- `benches/csr_traversal_bench.rs` (242 Zeilen)
  - → `contextra-types`: dev: `Edge::new`×2
- `tests/codec_g3.rs` (165 Zeilen)
  - → `contextra-types`: dev: `ContextraError`
- `tests/dangling_nodes_audit_test.rs` (237 Zeilen)
  - → `contextra-ports`: dev: `GraphIndex`
  - → `contextra-types`: dev: `PprAlgorithm::Auto`×3
- `tests/delta_equivalence.rs` (51 Zeilen)
  - → `contextra-ports`: dev: `GraphIndex`
- `tests/graph_persist_robustness.rs` (289 Zeilen)
  - → `contextra-types`: dev: `PprConfig`, `ContextraError::Io`, `ContextraError::SegmentCorrupt`
- `tests/ppr_alloc_test.rs` (133 Zeilen)
  - → `contextra-types`: dev: `PprAlgorithm::Auto`
- `tests/ppr_reference_validation.rs` (255 Zeilen)
  - → `contextra-ports`: dev: `GraphIndex`
- `tests/ppr_strategy_equivalence.rs` (91 Zeilen)
  - → `contextra-ports`: dev: `graph_index::GraphIndex`
- `tests/proptest_csr_invariants.rs` (275 Zeilen)
  - → `contextra-ports`: dev: `GraphIndex`
- `tests/source_doc_ids_populated.rs` (149 Zeilen)
  - → `contextra-ports`: dev: `GraphIndex`

**Öffentliche Schnittstelle** (erreichbar über `pub mod`-Kette oder `pub use`)

- `codec`
  - 3 const, 1 enum, 4 fn
    - `const ENTITY_MAGIC`
    - `const EDGE_MAGIC`
    - `const CODEC_VERSION`
    - `enum CodecError`
    - `fn encode_entity`
    - `fn decode_entity`
    - `fn encode_edge_payload`
    - `fn decode_edge_payload`
- `csr`
  - 1 enum, 3 struct
    - `struct GraphBatch` *(re-exportiert)* · 5 Methoden
    - `enum GraphKvOp` *(re-exportiert)*
    - `struct CsrGraph` *(re-exportiert)* · 9 Methoden
    - `struct MemoryEstimate` *(re-exportiert)* · 1 Methoden
- `erasure`
  - 2 struct
    - `struct GraphScanner` · 1 Methoden
    - `struct GraphErasure` · 2 Methoden
- `error`
  - 1 enum, 1 type
    - `type Result`
    - `enum GraphError`
- `ppr`
  - 1 fn, 4 struct
    - `struct GraphStats` · 1 Methoden
    - `struct PprCostEstimate` · 1 Methoden
    - `fn estimate_ppr_cost`
    - `struct DeletedView` · 3 Methoden
    - `struct PprContext` · 1 Methoden
- Zusätzlich 18 `pub`-Items in privaten Modulen ohne Re-Export (nicht Teil der echten API).
- ⚠ Re-Exporte **fremder Crates**: `contextra_types::EntityId`

**Eingehend (wer nutzt dieses Crate)**

| Nutzer | Symbole prod | Symbole dev |
|---|---|---|
| `contextra-engine` | – | `CsrGraph`×4 |

**Nach außen ungenutzte öffentliche Items (Heuristik, 20 von 21)**: `ENTITY_MAGIC`, `EDGE_MAGIC`, `CODEC_VERSION`, `CodecError`, `encode_entity`, `decode_entity`, `encode_edge_payload`, `decode_edge_payload`, `GraphBatch`, `GraphKvOp`, `MemoryEstimate`, `GraphScanner`, `GraphErasure`, `Result`, `GraphError`, `GraphStats`, `PprCostEstimate`, `estimate_ppr_cost`, `DeletedView`, `PprContext`

**Auffälligkeiten**

- contextra-graph: kein Code-Zugriff gefunden (prüfen: Makro, Feature, cfg, oder entfernen)

### contextra-infer-http

- Pfad: `crates/contextra-infer-http` · Zeilen: 5433 · Rust-Dateien: 23 · Ring: 2
- Interne Cargo-Abhängigkeiten: `contextra-ports` (normal/optional via ports-compat), `contextra-types` (normal/optional via ports-compat)

**Ausgehend (Importe aus anderen Workspace-Crates)**

| Ziel | prod | dev | Dateien (prod) | Symbole (prod) | Symbole (nur dev) |
|---|---:|---:|---:|---|---|
| `contextra-types` | 22 | 0 | 2 | `Result`×4, `ContextraError::Internal`×4, `ContextraError`×3, `ContextraError::Io`×3, `ContextraError::InvalidInput`×2, `ContextraError::NotFound`×2, `ContextraError::Storage`×2, `ContextraError::PolicyViolation`×2 | – |
| `contextra-ports` | 17 | 3 | 4 | `Rng`×2, `BoxFuture`×2, `LlmTextGenerator`, `LlmTextGeneratorStreaming`, `BoxStream`, `SegmentSynthesizer`, `EmbeddingError`, `EmbeddingError::Unavailable`, `EmbeddingError::ComputationFailed`, `SystemClock` … (+5) | – |

**Pro Komponente**

- `client` (3634 Zeilen)
  - → `contextra-ports`: prod: `Rng`×2, `BoxFuture`×2, `LlmTextGenerator`, `LlmTextGeneratorStreaming`, `BoxStream`, `SegmentSynthesizer` · dev: `EmbeddingProvider`, `SegmentSynthesizer`
  - → `contextra-types`: prod: `Result`×4
- `embedding` (424 Zeilen)
  - → `contextra-ports`: dev: `EmbeddingProvider`
- `error` (198 Zeilen)
  - → `contextra-ports`: prod: `EmbeddingError`, `EmbeddingError::Unavailable`, `EmbeddingError::ComputationFailed`, `SystemClock`, `Clock::now_unix_nanos`, `Clock::monotonic_nanos`, `SeededRng`, `Rng::next_u64`
  - → `contextra-types`: prod: `ContextraError::Internal`×4, `ContextraError`×3, `ContextraError::Io`×3, `ContextraError::InvalidInput`×2, `ContextraError::NotFound`×2, `ContextraError::Storage`×2, `ContextraError::PolicyViolation`×2
- `factory` (284 Zeilen)
  - → `contextra-ports`: prod: `EmbeddingProvider`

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
- `embedding`
  - 1 struct
    - `struct OllamaEmbedder` *(re-exportiert)* · 8 Methoden
- `error`
  - 1 enum, 2 struct, 2 trait, 1 type
    - `enum OllamaError`
    - `type Result`
    - `trait LocalClock` · Methoden: now, monotonic_nanos
    - `struct SystemClock` ⚠ fremd: `contextra-ports`
    - `trait LocalRng` · Methoden: next_u64, next_f64
    - `struct LocalSeededRng` · 1 Methoden
- `factory`
  - 1 const, 2 enum, 1 fn, 3 struct
    - `const DEFAULT_OPENAI_BASE_URL`
    - `enum ProviderKind`
    - `struct ProviderConfig` · 2 Methoden
    - `enum FactoryError` · 1 Methoden
    - `struct ProviderFingerprint`
    - `struct BuiltProvider` ⚠ fremd: `contextra-ports`
    - `fn build`
- `model_info`
  - 1 fn, 1 struct
    - `struct ModelInfo`
    - `fn known_dimension`
- `traits`
  - 3 trait, 1 type
    - `type BoxFuture`
    - `trait Embedder` · Methoden: provider_name, embed, embedding_dim, embed_batch
    - `trait AsyncEmbedder` · Methoden: model_name, embed_async, embed_batch_async
    - `trait TextGenerator` · Methoden: generate
- Zusätzlich 5 `pub`-Items in privaten Modulen ohne Re-Export (nicht Teil der echten API).

**Eingehend (wer nutzt dieses Crate)**

| Nutzer | Symbole prod | Symbole dev |
|---|---|---|
| `contextra` | `factory`, `factory::build` | – |

**Nach außen ungenutzte öffentliche Items (Heuristik, 42 von 43)**: `CircuitBreaker`, `EndpointPolicy`, `DEFAULT_BASE_URL`, `DEFAULT_EMBED_MODEL`, `MAX_RETRIES`, `MAX_BATCH_SIZE`, `MAX_TEXT_BYTES`, `DEFAULT_MAX_RESPONSE_BYTES`, `Dialect`, `OllamaConfig`, `is_transient_network_error`, `classify_reqwest_error`, `is_transient_error`, `EgressAuditSink`, `PayloadGate`, `PermissivePayloadGate`, `NoopEgressAuditSink`, `EndpointPolicy`, `xml_escape`, `build_rag_prompt`, `validate_text_length`, `validate_batch_size`, `validate_model_name`, `OllamaEmbedder`, `OllamaError`, `Result`, `LocalClock`, `SystemClock`, `LocalRng`, `LocalSeededRng` …

### contextra-ingest

- Pfad: `crates/contextra-ingest` · Zeilen: 15106 · Rust-Dateien: 78 · Ring: 2
- Interne Cargo-Abhängigkeiten: keine

**Ausgehend (Importe aus anderen Workspace-Crates)**

Keine.

**Pro Komponente**

Keine Importe aus anderen Workspace-Crates.

**Öffentliche Schnittstelle** (erreichbar über `pub mod`-Kette oder `pub use`)

- `canonical`
  - 1 fn, 1 struct
    - `struct CanonicalText`
    - `fn sanitize_text`
- `chunking`
  - 1 enum, 18 fn, 15 struct, 1 trait
    - `fn token_count`
    - `fn estimate_tokens`
    - `fn window_split`
    - `fn chunk_text_with_overlap`
    - `fn finalize`
    - `struct ChunkingConfig` · 1 Methoden
    - `struct ProseOptions`
    - `struct PagedOptions`
    - `struct EmailOptions`
    - `struct EmailChunker`
    - `fn build_chunk_metadata`
    - `struct ChunkDraft`
    - `trait IrChunker` · Methoden: strategy, draft
    - `fn draft_document`
    - `fn draft_block_range`
    - `struct PagedChunker`
    - `fn draft_paged`
    - `fn process_paged_document`
    - `enum ParsedBlockKind`
    - `struct ParsedListItem`
    - `struct ParsedMarkdownBlock`
    - `fn parse_markdown_blocks`
    - `fn merge_small_chunks`
    - `struct ProseChunker`
    - `fn draft_prose`
    - `struct SentenceSpan`
    - `fn split_sentences`
    - `struct SplitContext`
    - `fn split_oversized_code`
    - `fn split_oversized_table`
    - `fn split_oversized_list`
    - `fn split_oversized_paragraph`
    - `struct DocId` · 2 Methoden
    - `struct ContextChunkLink`
    - `struct ContextChunk`
- `detect`
  - 1 const, 1 enum, 2 fn, 2 struct
    - `const MAX_DETECT_BYTES`
    - `enum Confidence`
    - `struct DetectHints`
    - `struct Detection`
    - `fn detect_reader`
    - `fn detect`
- `error`
  - 2 enum
    - `enum LimitKind`
    - `enum IngestError`
- `extractor`
  - 3 struct, 1 trait
    - `trait DocumentExtractor` · Methoden: formats, extract
    - `struct ResourceBudget` · 7 Methoden
    - `struct NestGuard`
    - `struct ExtractContext` · 1 Methoden
- `format`
  - 2 enum
    - `enum FormatId` · 5 Methoden
    - `enum ChunkStrategy`
- `formats`
  - 20 fn, 10 struct
    - `struct DocumentParseResult`
    - `fn parse_document_xml`
    - `struct DocxExtractor` · 1 Methoden
    - `struct ExtractedNote`
    - `fn parse_footnotes_or_endnotes`
    - `fn parse_comments`
    - `fn parse_header_footer`
    - `struct NumMap` · 2 Methoden
    - `struct StyleInfo`
    - `struct StyleMap` · 2 Methoden
    - `fn match_heading_string`
    - `fn extract_eml`
    - `fn strip_html`
    - `fn extract_mbox`
    - `struct EmailExtractor` · 1 Methoden
    - `struct PdfExtractor` · 1 Methoden
    - `fn clean_page_text`
    - `fn join_end_of_line_hyphens`
    - `fn reconstruct_paragraphs`
    - `fn normalize_line_digits`
    - `struct HeaderFooterAnalysis`
    - `fn analyze_headers_footers`
    - `fn parse_asciidoc`
    - `fn decode_text`
    - `fn parse_markdown`
    - `struct TextExtractor` · 1 Methoden
    - `fn parse_rst`
    - `fn parse_rtf`
    - `fn parse_tex`
- `fuzz_support`
  - 1 fn
- `ir`
  - 4 enum, 7 struct
- `limits`
  - 2 struct
- `pipeline`
  - 1 fn, 3 struct
- `registry`
  - 1 struct
- `safe`
  - 1 enum, 4 fn, 6 struct
- `sections`
  - 3 const, 1 fn, 1 struct
  - … 36 weitere Items nicht aufgelistet (`--max-items`)
- Zusätzlich 4 `pub`-Items in privaten Modulen ohne Re-Export (nicht Teil der echten API).

**Eingehend (wer nutzt dieses Crate)**

| Nutzer | Symbole prod | Symbole dev |
|---|---|---|
| `contextra` | `format::FormatId`, `registry::ExtractorRegistry`, `detect`, `extractor`, `limits`, `sections`, `formats::text::markdown`, `sections::Section` | – |

**Nach außen ungenutzte öffentliche Items (Heuristik, 111 von 116)**: `CanonicalText`, `sanitize_text`, `token_count`, `estimate_tokens`, `window_split`, `chunk_text_with_overlap`, `finalize`, `ChunkingConfig`, `ProseOptions`, `PagedOptions`, `EmailOptions`, `EmailChunker`, `build_chunk_metadata`, `ChunkDraft`, `IrChunker`, `draft_document`, `draft_block_range`, `PagedChunker`, `draft_paged`, `process_paged_document`, `ParsedBlockKind`, `ParsedListItem`, `ParsedMarkdownBlock`, `parse_markdown_blocks`, `merge_small_chunks`, `ProseChunker`, `draft_prose`, `SentenceSpan`, `split_sentences`, `SplitContext` …

### contextra-mcp

- Pfad: `crates/contextra-mcp` · Zeilen: 8222 · Rust-Dateien: 36 · Ring: 4
- Interne Cargo-Abhängigkeiten: `contextra-mcp` (dev), `contextra` (normal), `contextra-ports` (normal), `contextra-types` (normal)

**Ausgehend (Importe aus anderen Workspace-Crates)**

| Ziel | prod | dev | Dateien (prod) | Symbole (prod) | Symbole (nur dev) |
|---|---:|---:|---:|---|---|
| `contextra` | 13 | 21 | 6 | `ContextraError::NotFound`×3, `open`×2, `ScopeOpts::default`×2, `MetadataScalar::Str`, `Contextra`, `SearchQuery`, `chunk_text`, `Section`, `ExpectedVersion` | – |
| `contextra-types` | 11 | 4 | 8 | `ContextraError`×5, `ProvenanceRecord`, `ContextraError::InvalidInput`, `ContextraError::NotFound`, `MAX_SEARCH_K`, `CapabilityUnsupportedDetail`, `AwaitLevel` | `TenantId::try_new`, `TenantId` |
| `contextra-ports` | 1 | 39 | 1 | `EmbeddingProvider` | `EmbeddingError`×17, `BoxFuture`×12, `Clock`×2 |

**Pro Komponente**

- `bin` (64 Zeilen)
  - → `contextra`: prod: `open`×2
- `config` (565 Zeilen)
  - → `contextra-ports`: dev: `BoxFuture`×2, `EmbeddingError`
  - → `contextra-types`: prod: `ContextraError`
- `degraded` (104 Zeilen)
  - → `contextra-types`: prod: `ContextraError`
- `explain` (263 Zeilen)
  - → `contextra`: prod: `ScopeOpts::default`, `ContextraError::NotFound`, `MetadataScalar::Str` · dev: `open`
  - → `contextra-ports`: dev: `EmbeddingError`×2, `BoxFuture`, `EmbeddingProvider`
  - → `contextra-types`: prod: `ProvenanceRecord`
- `prompt_injection` (1200 Zeilen)
  - → `contextra-ports`: dev: `Clock`×2
- `protocol` (178 Zeilen)
  - → `contextra-types`: prod: `ContextraError`×2, `ContextraError::InvalidInput`, `ContextraError::NotFound`
- `sandbox` (539 Zeilen)
  - → `contextra-types`: prod: `ContextraError`
- `server` (141 Zeilen)
  - → `contextra`: prod: `Contextra`
  - → `contextra-ports`: prod: `EmbeddingProvider`
- `server_tools` (327 Zeilen)
  - → `contextra`: prod: `SearchQuery`, `chunk_text`, `ScopeOpts::default`, `ContextraError::NotFound`
  - → `contextra-types`: prod: `MAX_SEARCH_K`
- `store_access` (215 Zeilen)
  - → `contextra`: prod: `Section`
  - → `contextra-types`: prod: `CapabilityUnsupportedDetail`
- `tests` (943 Zeilen)
  - → `contextra`: dev: `open`
  - → `contextra-ports`: dev: `EmbeddingError`×2, `BoxFuture`, `EmbeddingProvider`
  - → `contextra-types`: dev: `TenantId::try_new`
- `tools_crud` (144 Zeilen)
  - → `contextra`: prod: `ExpectedVersion`, `ContextraError::NotFound`
- `tools_erase` (132 Zeilen)
  - → `contextra-types`: prod: `AwaitLevel`
- `tests/confirm_required_semantics.rs` (148 Zeilen)
  - → `contextra`: dev: `Contextra`, `open`
  - → `contextra-ports`: dev: `BoxFuture`×2, `EmbeddingError`×2, `EmbeddingProvider`
- `tests/degraded_mode.rs` (105 Zeilen)
  - → `contextra`: dev: `open`×4
  - → `contextra-types`: dev: `ContextraError`
- `tests/dispatch_direct_tests.rs` (327 Zeilen)
  - → `contextra`: dev: `Contextra`, `open`
  - → `contextra-ports`: dev: `EmbeddingError`×2, `BoxFuture`, `EmbeddingProvider`
- `tests/mcp_test.rs` (1074 Zeilen)
  - → `contextra`: dev: `open`×3, `Contextra`
  - → `contextra-ports`: dev: `EmbeddingError`×2, `BoxFuture`, `EmbeddingProvider`
- `tests/server_lifecycle_tests.rs` (168 Zeilen)
  - → `contextra`: dev: `open`×2, `Contextra`
  - → `contextra-ports`: dev: `EmbeddingError`×2, `BoxFuture`, `EmbeddingProvider`
  - → `contextra-types`: dev: `TenantId`
- `tests/tool_registry_classification.rs` (158 Zeilen)
  - → `contextra`: dev: `Contextra`, `open`
  - → `contextra-ports`: dev: `BoxFuture`×2, `EmbeddingError`×2, `EmbeddingProvider`
- `tests/tools_crud_direct_tests.rs` (466 Zeilen)
  - → `contextra`: dev: `Contextra`, `open`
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
    - `struct ExplainResponse` ⚠ fremd: `contextra-types`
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

- Pfad: `crates/contextra-ports` · Zeilen: 5546 · Rust-Dateien: 31 · Ring: 0
- Interne Cargo-Abhängigkeiten: `contextra-types` (normal)

**Ausgehend (Importe aus anderen Workspace-Crates)**

| Ziel | prod | dev | Dateien (prod) | Symbole (prod) | Symbole (nur dev) |
|---|---:|---:|---:|---|---|
| `contextra-types` | 3 | 15 | 3 | `RequestContext`×2, `ids::ErasureId` | `Seq`×4, `TargetKind`×4, `Timestamp`×3, `EraseTarget`×2, `ErasureError`×2 |

**Pro Komponente**

- `(crate-root)` (193 Zeilen)
  - → `contextra-types`: dev: `Seq`×2, `Timestamp`×2, `TargetKind`×2, `EraseTarget` … (+1)
- `observer` (112 Zeilen)
  - → `contextra-types`: prod: `ids::ErasureId`
- `policy` (25 Zeilen)
  - → `contextra-types`: prod: `RequestContext`
- `scanner` (547 Zeilen)
  - → `contextra-types`: prod: `RequestContext`
- `tests/erasure_ports.rs` (595 Zeilen)
  - → `contextra-types`: dev: `Seq`×2, `TargetKind`×2, `Timestamp`, `EraseTarget` … (+1)

**Öffentliche Schnittstelle** (erreichbar über `pub mod`-Kette oder `pub use`)

- `(crate-root)`
  - 2 type
    - `type BoxFuture`
    - `type BoxStream`
- `backup`
  - 3 struct, 1 trait
    - `struct BackupLease` · 1 Methoden
    - `struct BackupFile`
    - `struct BackupSet`
    - `trait BackupSource` · Methoden: begin_backup
- `checkpoint`
  - 2 trait
    - `trait Checkpoint` · Methoden: take_snapshot, restore
    - `trait CheckpointCoordinator` · Methoden: create_named_checkpoint, restore_named_checkpoint, drop_named_checkpoint, list_named_checkpoints
- `clock`
  - 1 struct, 1 trait
    - `trait Clock` · Methoden: now_unix_nanos, monotonic_nanos
    - `struct SystemClock` · 1 Methoden
- `commit_applier`
  - 4 enum, 6 struct, 1 trait
    - `enum WalOp`
    - `enum StagedOp`
    - `enum CommitRequest`
    - `struct CommitReceipt`
    - `enum CommitOutcome` · 1 Methoden
    - `struct DurableBatch`
    - `struct ApplyInvariantViolation`
    - `struct FrozenCollectionView`
    - `struct FrozenViews`
    - `trait CommitApplier` · Methoden: apply_batch, freeze_at, freeze_delta, restore
    - `struct NoopCommitApplier`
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
- `graph_index`
  - 3 struct, 2 trait
    - `trait SourceScope` · Methoden: allows
    - `struct AllSources`
    - `struct AllowedSources`
    - `trait GraphIndex` · Methoden: traverse_at, multi_traverse_at, personalized_page_rank_at, stats
    - `struct GraphIndexStats`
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
    - `struct NoopMetricsSink`
    - `struct MetricKey` · 1 Methoden
    - `struct HistogramSnapshot`
    - `struct MetricSnapshot`
    - `struct InMemoryMetricsSink` · 2 Methoden
- `observability`
  - 1 trait
    - `trait DriftStatusProvider` · Methoden: overall_drift_status
- `observer`
  - 2 enum, 1 struct, 1 trait
    - `enum ObservedPhase`
    - `struct ErasureEvent` ⚠ fremd: `contextra-types`
    - `enum ObserverError`
    - `trait ErasureObserver` · Methoden: on_erased
- `policy`
  - 1 enum, 1 trait
    - `enum EgressDecision`
    - `trait EgressPolicy` · Methoden: evaluate
- `reranker`
  - 1 trait
    - `trait Reranker` · Methoden: rerank, record_implicit_feedback, rerank_deadline_ms
- `rng`
  - 1 struct, 1 trait
    - `trait Rng` · Methoden: next_u64, fill_bytes, next_unit_f64
- `scanner`
  - 2 const, 3 enum, 2 struct, 1 trait
- `storage`
  - 1 const, 1 struct, 1 trait, 1 type
- `text_index`
  - 1 struct, 3 trait
- `vector_index`
  - 1 enum, 1 struct, 2 trait
- `vfs`
  - 1 enum, 1 struct, 2 trait
  - … 25 weitere Items nicht aufgelistet (`--max-items`)
- Interne Re-Exporte (`pub use`): `Reranker`, `TextEmbeddingEngine`

**Eingehend (wer nutzt dieses Crate)**

| Nutzer | Symbole prod | Symbole dev |
|---|---|---|
| `contextra-store` | `Clock`×18, `VfsFile`×12, `FrozenCollectionView`×9, `gate::ReadGate`×8, `erasure`×7, `MetricsSink`×6, `StorageStats`×5, `FrozenViews`×4, `gate`×4, `WalOp`×4 … (+27) | `StorageEngine`×77, `ResourceBudget`×28, `ResourceTracker::new`×27, `clock::SystemClock`×5 … (+13) |
| `contextra-testkit` | `scanner`×3, `Clock`×2, `gate::ReadGate`×2, `erasure`×2, `Vfs`×2, `erasure::KeyScope`×2, `erasure::ResolvedScope`×2, `gate`×2, `MetricsSink`, `Rng` … (+29) | `TextEmbeddingEngine`, `backup`, `erasure::Cancel` |
| `contextra-infer-http` | `Rng`×2, `BoxFuture`×2, `LlmTextGenerator`, `LlmTextGeneratorStreaming`, `BoxStream`, `SegmentSynthesizer`, `EmbeddingError`, `EmbeddingError::Unavailable`, `EmbeddingError::ComputationFailed`, `SystemClock` … (+5) | – |
| `contextra-text` | `StorageEngine`×6, `gate::ReadGate`×2, `erasure`×2, `scanner`×2, `erasure::IoClass::Erase`×2, `TextIndexStats`×2, `SyncTextIndex` | `StorageStats`×35, `BoxFuture`×34, `clock::SystemClock`×4, `erasure::ResolvedScope::new`×3 … (+7) |
| `contextra-engine` | `MetricsSink`×3, `FrozenCollectionView`, `CommitRequest`, `CommitApplier`, `erasure`, `scanner` | `StorageEngine`×2, `clock::Clock::monotonic_nanos`×2, `Clock`, `clock::SystemClock::new` … (+1) |
| `contextra-graph` | `SourceScope`×2, `StorageEngine` | `GraphIndex`×6, `erasure::Bytes`×3, `AllSources`, `GraphIndex::multi_traverse_at` … (+1) |
| `contextra` | `clock`, `EmbeddingProvider` | – |
| `contextra-checkpoint` | `BoxFuture`×2 | – |
| `contextra-crypto` | `Vfs`×2 | – |
| `contextra-mcp` | `EmbeddingProvider` | `EmbeddingError`×17, `BoxFuture`×12, `Clock`×2 |
| `contextra-bench` | – | `StorageEngine` |
| `contextra-vector` | – | `VectorIndex`×2 |

**Nach außen ungenutzte öffentliche Items (Heuristik, 50 von 105)**: `BackupLease`, `BackupFile`, `BackupSet`, `BackupSource`, `Checkpoint`, `CheckpointCoordinator`, `StagedOp`, `CommitOutcome`, `ContextSegment`, `Verdict`, `DocScope`, `compute_plan_hash`, `IoClass`, `PressureHint`, `IoBudget`, `ProgressSink`, `PrivilegedRead`, `PurgeOutcome`, `LayerError`, `AcceptReceipt`, `GateReceipt`, `SealReceipt`, `JobView`, `RangeGate`, `AllowedSources`, `GraphIndexStats`, `IdGen`, `SequentialIdGen`, `GroundingAssessment`, `GroundingValidator` …

### contextra-simd

- Pfad: `crates/contextra-simd` · Zeilen: 5853 · Rust-Dateien: 21 · Ring: 0
- Interne Cargo-Abhängigkeiten: keine

**Ausgehend (Importe aus anderen Workspace-Crates)**

Keine.

**Pro Komponente**

Keine Importe aus anderen Workspace-Crates.

**Öffentliche Schnittstelle** (erreichbar über `pub mod`-Kette oder `pub use`)

- `(crate-root)`
  - 2 fn
    - `fn compute_distance_trusted`
    - `fn compute_distance_f32_bytes_trusted`
- `dispatch`
  - 1 enum, 10 fn, 2 struct
    - `enum SimdTarget`
    - `struct Dispatcher` · 13 Methoden
    - `struct KernelTable`
    - `fn detect_best_target`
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
  - 13 fn, 2 struct
    - `struct CosineSimilarityPartsU8`
    - `struct CosineSimilarityPartsF32U8`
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
    - `enum DistanceMetric`
- Zusätzlich 1 `pub`-Items in privaten Modulen ohne Re-Export (nicht Teil der echten API).

**Eingehend (wer nutzt dieses Crate)**

| Nutzer | Symbole prod | Symbole dev |
|---|---|---|
| `contextra-vector` | `DistanceMetric`, `DistanceMetric::Cosine`, `DistanceMetric::Euclidean`, `DistanceMetric::DotProduct`, `SimdError`, `compute_distance_trusted`, `compute_distance_f32_bytes_trusted`, `cosine_distance`, `dot_product_distance`, `euclidean_distance` … (+3) | – |

**Nach außen ungenutzte öffentliche Items (Heuristik, 24 von 34)**: `SimdTarget`, `Dispatcher`, `KernelTable`, `detect_best_target`, `cosine_distance_f32_bytes`, `euclidean_distance_f32_bytes`, `dot_product_distance_f32_bytes`, `Result`, `Error`, `CosineSimilarityPartsU8`, `CosineSimilarityPartsF32U8`, `cosine_distance_scalar`, `euclidean_distance_scalar`, `dot_product_scalar`, `cosine_distance_f32_bytes_scalar`, `euclidean_distance_f32_bytes_scalar`, `dot_product_f32_bytes_scalar`, `dot_product_u8_scalar`, `euclidean_distance_sq_u8_scalar`, `cosine_similarity_parts_u8_scalar`, `dot_product_f32_u8`, `euclidean_distance_sq_f32_u8`, `cosine_similarity_parts_f32_u8`, `normalize_inplace`

### contextra-store

- Pfad: `crates/contextra-store` · Zeilen: 65741 · Rust-Dateien: 257 · Ring: 1
- Interne Cargo-Abhängigkeiten: `contextra-crypto` (dev), `contextra-testkit` (dev), `contextra-crypto` (normal), `contextra-ports` (normal), `contextra-sys` (normal), `contextra-types` (normal)

**Ausgehend (Importe aus anderen Workspace-Crates)**

| Ziel | prod | dev | Dateien (prod) | Symbole (prod) | Symbole (nur dev) |
|---|---:|---:|---:|---|---|
| `contextra-ports` | 122 | 221 | 37 | `Clock`×18, `VfsFile`×12, `FrozenCollectionView`×9, `gate::ReadGate`×8, `erasure`×7, `MetricsSink`×6, `StorageStats`×5, `FrozenViews`×4, `gate`×4, `WalOp`×4 … (+27) | `StorageEngine`×77, `ResourceBudget`×28, `ResourceTracker::new`×27, `clock::SystemClock`×5, `DurableBatch`×4 … (+12) |
| `contextra-types` | 84 | 170 | 26 | `Seq`×9, `TOMBSTONE_BIT`×6, `TxId`×6, `Result`×5, `ContextraError::NotFound`×5, `ChunkSlot`×5, `ContextraError::Internal`×4, `ContextraError::Io`×4, `TxId::INTERNAL_BASE`×4, `ErasureError`×3 … (+24) | `ContextraError::Serialization`×4, `ContextraError::InvalidInput`×3, `ContextraError::Poisoned`×3, `DocKey::try_new`×2, `Cursor`×2 … (+10) |
| `contextra-crypto` | 15 | 19 | 10 | `KeyManager`×6, `ledger_mac`×2, `SecretString`×2, `keys_file::KEYS_FILE`×2, `hkdf_expand`, `KdfParams::DEFAULT`, `crypto::KeyManager` | `SecretString::new`×13, `KeyManager::create` |
| `contextra-sys` | 13 | 2 | 7 | `available_space`×4, `DirLock`×2, `set_restrictive_file_acl`, `sync_dir`, `physical_memory_bytes`, `DirLock::try_acquire`, `DirLock::try_acquire_file`, `Error::AlreadyLocked`, `Error::Unsupported` | `verify_file_acl_owner_only`, `set_fd_limit` |
| `contextra-testkit` | 0 | 24 | 0 | – | `ManualClock`×5, `crash_vfs`×4, `ReferenceModel`×4, `bench_support::require_real_fsync`×2, `FaultVfs::new`×2 … (+6) |

**Pro Komponente**

- `compaction` (3669 Zeilen)
  - → `contextra-ports`: prod: `StorageStats`×2, `ResourceTracker`×2, `Clock`×2, `gate::ReadGate`, `Vfs`, `ContextraError::NotFound` · dev: `ResourceTracker::new`×27, `ResourceBudget`×27, `StorageEngine`×2
  - → `contextra-types`: prod: `ContextraError::Internal`×3, `ContextraError::MemoryBudgetExceeded`×2, `ContextraError::invalid_input`×2, `ContextraError::Storage`, `ContextraError::Sandbox`, `Result`, `TOMBSTONE_BIT` · dev: `TxId::new`×3, `TOMBSTONE_BIT`×2, `ContextraError::MemoryBudgetExceeded`×2, `TxId`
- `csg2` (1101 Zeilen)
  - → `contextra-crypto`: prod: `KeyManager`
  - → `contextra-ports`: prod: `FrozenViews`×2, `FrozenCollectionView`
- `engine` (371 Zeilen)
  - → `contextra-ports`: prod: `KvPair`
- `erasure` (5959 Zeilen)
  - → `contextra-crypto`: prod: `ledger_mac`×2, `hkdf_expand`
  - → `contextra-ports`: prod: `erasure`×5, `Clock`×3, `gate::DiscardRule`×2, `scanner`×2, `erasure::KeyScope`×2, `gate`, `scanner::WitnessLayer`, `vfs`, `gate::ReadGate`, `BoxFuture` … (+6) · dev: `erasure`×2, `erasure::KeyPattern`, `StorageEngine`, `scanner` … (+1)
  - → `contextra-sys`: prod: `available_space`×3
  - → `contextra-types`: prod: `ContextraError::NotFound`×5, `ContextraError::Io`×4, `Result`×2, `Seq`, `ReinsertPolicy::AllowAfterSealed`, `ErasureError`, `TxId::INTERNAL_BASE`, `TxId::new`, `ContextraError::Internal`, `ContextraError` … (+1) · dev: `ErasureId`
- `io_budget` (314 Zeilen)
  - → `contextra-ports`: prod: `clock::Clock`, `BoxFuture`, `erasure` · dev: `clock::SystemClock`
  - → `contextra-types`: prod: `ErasureError`
- `io_seam` (851 Zeilen)
  - → `contextra-ports`: prod: `VfsFile`
  - → `contextra-sys`: prod: `available_space`, `set_restrictive_file_acl`, `sync_dir`
- `limits` (163 Zeilen)
  - → `contextra-ports`: prod: `WalOp` · dev: `DurableBatch`
- `loom_api` (65 Zeilen)
  - → `contextra-ports`: prod: `erasure`, `gate`
- `lsm` (9928 Zeilen)
  - → `contextra-crypto`: prod: `KeyManager`×3, `SecretString`×2, `keys_file::KEYS_FILE`×2, `KdfParams::DEFAULT`
  - → `contextra-ports`: prod: `Clock`×8, `FrozenCollectionView`×7, `gate::ReadGate`×6, `VfsFile`×5, `MetricsSink`×5, `gate`×2, `ErasureKernel`×2, `FrozenViews`×2, `StorageStats`×2, `gate::DiscardRule::MayDrop`×2 … (+10) · dev: `FrozenViews`×4, `DurableBatch`, `ApplyInvariantViolation`, `NoopCommitApplier` … (+1)
  - → `contextra-sys`: prod: `physical_memory_bytes`
  - → `contextra-testkit`: dev: `ManualClock::new`, `ManualClock`
  - → `contextra-types`: prod: `Seq`×8, `TxId`×6, `ChunkSlot`×5, `TxId::INTERNAL_BASE`×2, `TOMBSTONE_BIT`×2, `DurabilityMode`, `ErasureId`, `ErasureError`, `ContextraError::ReadOnlyDegraded`, `ContextraError::SnapshotExpired` … (+1) · dev: `CollectionName::try_new`×3, `Result`×2, `DocKey::try_new`×2, `DocKey` … (+1)
- `manifest` (3500 Zeilen)
  - → `contextra-ports`: prod: `VfsOpenOptions`×2 · dev: `vfs`
  - → `contextra-testkit`: dev: `FaultVfs::new`×2, `FaultConfig`×2, `crash_vfs`×2, `FaultConfig::default`
  - → `contextra-types`: prod: `CommitSeq::from_wire`×2, `CatalogColId`×2, `GenerationId`×2, `TenantId`, `TenantId::SYSTEM`, `TenantId::try_new`, `CommitSeq` · dev: `CommitSeq`
- `memtable` (1031 Zeilen)
  - → `contextra-types`: dev: `TOMBSTONE_BIT`
- `record` (870 Zeilen)
  - → `contextra-ports`: prod: `WalOp`×2
  - → `contextra-types`: prod: `CollectionName`, `CollectionName::try_new`
- `sealed_blob` (128 Zeilen)
  - → `contextra-crypto`: prod: `KeyManager`
- `sstable` (3641 Zeilen)
  - → `contextra-ports`: prod: `VfsFile`
  - → `contextra-types`: prod: `TOMBSTONE_BIT`×3, `Result`×2, `try_narrow`, `TxId::INTERNAL_BASE` · dev: `ContextraError`
- `system_pressure` (341 Zeilen)
  - → `contextra-ports`: prod: `Clock`×3, `MetricsSink`
- `tenant_codec` (805 Zeilen)
  - → `contextra-ports`: prod: `KvPair`, `StorageStats`
- `txn` (3048 Zeilen)
  - → `contextra-ports`: prod: `Clock`×2
  - → `contextra-testkit`: dev: `ManualClock`×2
  - → `contextra-types`: prod: `error`×2, `types`×2, `CommitSeq` · dev: `types::TOMBSTONE_BIT`
- `util` (177 Zeilen)
  - → `contextra-sys`: prod: `DirLock`×2, `DirLock::try_acquire`, `DirLock::try_acquire_file`, `Error::AlreadyLocked`, `Error::Unsupported`
- `vis_table` (108 Zeilen)
  - → `contextra-ports`: prod: `FrozenCollectionView`
- `wal` (2247 Zeilen)
  - → `contextra-crypto`: prod: `KeyManager`, `crypto::KeyManager`
  - → `contextra-ports`: prod: `VfsFile`×5, `VfsOpenOptions::read_only`×4, `Vfs`, `VfsOpenOptions`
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
- `benches/wal_bench.rs` (222 Zeilen)
  - → `contextra-ports`: dev: `VfsOpenOptions`, `CommitOutcome::Committed`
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
- `fuzz/fuzz_targets/fuzz_inspect_frame_slice.rs` (40 Zeilen)
  - → `contextra-types`: dev: `CommitSeq`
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
- `tests/core/backpressure.rs` (64 Zeilen)
  - → `contextra-types`: dev: `ContextraError`
- `tests/core/blocking_util_pool_measurement.rs` (101 Zeilen)
  - → `contextra-ports`: dev: `MetricsSink`
- `tests/core/campaign_fuzzregress_memtable_concurrent.rs` (95 Zeilen)
  - → `contextra-types`: dev: `TxId`
- `tests/core/campaign_j11_memory_deletion.rs` (52 Zeilen)
  - → `contextra-ports`: dev: `storage::StorageEngine`
  - → `contextra-types`: dev: `TxId`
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
- `tests/core/crash_kill_durability.rs` (449 Zeilen)
  - → `contextra-crypto`: dev: `SecretString::new`×2
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/core/crash_prefix_enumeration.rs` (129 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-testkit`: dev: `ReferenceModel`
  - → `contextra-types`: dev: `TxId`
- `tests/core/crash_recovery.rs` (111 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/core/csg2_format.rs` (204 Zeilen)
  - → `contextra-crypto`: dev: `KeyManager`
- `tests/core/determinism_injection_test.rs` (145 Zeilen)
  - → `contextra-ports`: dev: `erasure`, `scanner`
- `tests/core/docid_kv_engine.rs` (28 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
- `tests/core/durability_mode_feature_gate.rs` (58 Zeilen)
  - → `contextra-crypto`: dev: `SecretString::new`
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/core/durable_pins.rs` (100 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/core/encryption_test.rs` (255 Zeilen)
  - → `contextra-crypto`: dev: `SecretString::new`×6, `SecretString`, `KeyManager::create`, `KdfParams::DEFAULT`
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`, `ContextraError::UnsupportedStoreVersion`, `ContextraError::InvalidInput`
- `tests/core/erasure_canary_matrix.rs` (346 Zeilen)
  - → `contextra-ports`: dev: `clock::SystemClock`, `scanner::ScanTechnique`, `erasure`, `ErasureKernel` … (+1)
  - → `contextra-testkit`: dev: `canary`, `canary::Hit`
  - → `contextra-types`: dev: `DocId`×4, `DocId::from`
- `tests/core/erasure_crash_phases.rs` (909 Zeilen)
  - → `contextra-ports`: dev: `clock::SystemClock`, `scanner::ScanTechnique`, `erasure`, `vfs` … (+2)
  - → `contextra-types`: dev: `Cursor`×2
- `tests/core/erasure_kernel_e2e.rs` (668 Zeilen)
  - → `contextra-crypto`: dev: `SecretString::new`
  - → `contextra-ports`: dev: `clock::SystemClock`, `scanner::ScanTechnique`, `erasure`, `vfs` … (+4)
- `tests/core/fault_injection_recovery.rs` (120 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/core/flush_crash_simulation.rs` (183 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
- `tests/core/flush_mvcc_versions.rs` (176 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/core/flush_threshold_boundary.rs` (72 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
- `tests/core/format_golden_compat.rs` (481 Zeilen)
  - → `contextra-types`: dev: `CatalogColId`
- `tests/core/fsync_syscall_verification.rs` (66 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/core/group_commit_leader_cancel_chain.rs` (63 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/core/group_commit_stress.rs` (143 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/core/input_limits.rs` (187 Zeilen)
  - → `contextra-types`: dev: `ContextraError`, `CommitSeq::from_wire`
- `tests/core/io_seam_temp_names.rs` (252 Zeilen)
  - → `contextra-ports`: dev: `Vfs`
  - → `contextra-testkit`: dev: `fault_vfs`
- `tests/core/lazy_scan_merge.rs` (127 Zeilen)
  - → `contextra-ports`: dev: `KvPair`×2
- `tests/core/lsm_lifecycle.rs` (348 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`, `Result`, `ContextraError::Poisoned`, `PoisonCauseKind::FsyncFailed`
- `tests/core/lsm_robustness_fixes.rs` (98 Zeilen)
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
- `tests/core/open_preflight_race.rs` (263 Zeilen)
  - → `contextra-crypto`: dev: `keys_file::KEYS_FILE`, `SecretString`, `SecretString::new`
- `tests/core/pa24_document_anomaly.rs` (100 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/core/read_path_audit.rs` (210 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
- `tests/core/recovery_pending_delete_ordering.rs` (308 Zeilen)
  - → `contextra-types`: dev: `TxId`
- `tests/core/rollback_fail_closed.rs` (69 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`, `Result`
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
- `tests/core/sstable_format_v3_to_v4_compat.rs` (158 Zeilen)
  - → `contextra-types`: dev: `TOMBSTONE_BIT`
- `tests/core/sstable_format_v5_bloom_hash.rs` (145 Zeilen)
  - → `contextra-ports`: dev: `Vfs`
  - → `contextra-testkit`: dev: `crash_vfs`
- `tests/core/st_befunde.rs` (1227 Zeilen)
  - → `contextra-ports`: dev: `FrozenViews`×7, `Vfs`×3, `FrozenCollectionView`×2, `StorageEngine` … (+5)
  - → `contextra-testkit`: dev: `crash_vfs`
  - → `contextra-types`: dev: `Result`×23, `GenerationId`×2, `TxId`, `ContextraError` … (+2)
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
- `tests/core/v0_red_store.rs` (245 Zeilen)
  - → `contextra-ports`: dev: `scanner`, `FrozenViews`, `erasure`, `SystemClock::new`
  - → `contextra-types`: dev: `Result`
- `tests/core/vfs_write_private.rs` (40 Zeilen)
  - → `contextra-ports`: dev: `Vfs`
  - → `contextra-sys`: dev: `verify_file_acl_owner_only`
- `tests/core/wal_mfw5_v0_red.rs` (129 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/core/wal_systematic_crash.rs` (192 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `ContextraError::Storage`×2, `TxId`
- `tests/core/wps_erase_segments.rs` (1067 Zeilen)
  - → `contextra-ports`: dev: `ErasureKernel`×2, `FrozenViews`×2, `clock::SystemClock`, `erasure` … (+2)
  - → `contextra-types`: dev: `Result`×12, `ContextraError`, `ContextraError::Io`, `ErasureState::Sealed` … (+1)
- `tests/core/wps_flush_delta.rs` (562 Zeilen)
  - → `contextra-types`: dev: `GenerationId`
- `tests/core/wps_segment_lifecycle.rs` (702 Zeilen)
  - → `contextra-crypto`: dev: `SecretString::new`×2
  - → `contextra-ports`: dev: `erasure`
  - → `contextra-types`: dev: `ContextraError::SegmentCorrupt`
- `tests/differential/campaign_prop_lsm_ops.rs` (417 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`, `KvPair`
  - → `contextra-types`: dev: `TxId`
- `tests/differential/proptest_model_based.rs` (241 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`, `Result`
- `tests/differential/redb_operation_sequence.rs` (941 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/fault/commit_core_batch_rollback.rs` (47 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`
- `tests/fault/disk_full_during_write.rs` (82 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
  - → `contextra-types`: dev: `TxId`, `ContextraError::Poisoned`
- `tests/fault/durability_outcome_typed.rs` (72 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
- `tests/fault/group_commit_actor.rs` (270 Zeilen)
  - → `contextra-ports`: dev: `FrozenViews`×3, `CommitApplier`, `DurableBatch`, `ApplyInvariantViolation`
  - → `contextra-types`: dev: `Result`×2, `CommitSeq`
- `tests/fault/st_befunde_fault.rs` (55 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
- `tests/fault/t_apply_1_replay_over_budget.rs` (58 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
- `tests/fault/t_out_1_flusher_drop.rs` (46 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
- `tests/fault/v3_actor_faults.rs` (289 Zeilen)
  - → `contextra-ports`: dev: `FrozenViews`
  - → `contextra-types`: dev: `Result`
- `tests/fault/wal_write_failure_recovery.rs` (66 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
- `tests/loom_gate.rs` (69 Zeilen)
  - → `contextra-ports`: dev: `gate::GateDecision`
- `tests/proc_fd_exhaustion.rs` (119 Zeilen)
  - → `contextra-sys`: dev: `set_fd_limit`
  - → `contextra-types`: dev: `CommitSeq`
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
- `tests/stress/chaos_memory_pressure.rs` (183 Zeilen)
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

**Öffentliche Schnittstelle** (erreichbar über `pub mod`-Kette oder `pub use`)

- `budget`
  - 2 struct
    - `struct BudgetLedger` · 11 Methoden
    - `struct BudgetReservation` · 1 Methoden
- `compaction`
  - 1 enum, 2 fn, 7 struct, 2 trait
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
    - `fn retain_key_versions_with_horizon`
    - `struct TtlMetadata`
- `csg2`
  - 6 const, 1 enum, 7 fn, 3 struct, 4 type
    - `type VectorEntry`
    - `type SlotCount`
    - `type TermPostings`
    - `type VisEntry`
    - `const CSG2_MAGIC`
    - `const CSG2_END_MAGIC`
    - `const CSG2_VERSION`
    - `const CSG2_HEADER_LEN`
    - `const CSG2_DEFAULT_BLOCK_SIZE`
    - `const CSG2_FLAG_AEAD`
    - `enum Csg2Kind` · 1 Methoden
    - `struct Csg2Header` · 3 Methoden
    - `struct Csg2BlockEntry`
    - `fn encode_csg2_container` ⚠ fremd: `contextra-crypto`
    - `struct Csg2Reader` · 6 Methoden
    - `fn encode_csg2_vector` ⚠ fremd: `contextra-crypto`
    - `fn decode_csg2_vector` ⚠ fremd: `contextra-crypto`
    - `fn encode_csg2_text` ⚠ fremd: `contextra-crypto`
    - `fn decode_csg2_text` ⚠ fremd: `contextra-crypto`
    - `fn encode_csg2_vis` ⚠ fremd: `contextra-crypto`
    - `fn decode_csg2_vis` ⚠ fremd: `contextra-crypto`
- `engine`
  - 1 struct
    - `struct InMemoryStorageEngine` · 1 Methoden
- `erasure`
  - 3 struct
    - `struct StoreErasureConfig` · 1 Methoden
    - `struct BootReport`
    - `struct StoreErasureKernel` · 4 Methoden
- `file_lease`
  - 1 enum, 2 struct
    - `enum LeaseCheck`
    - `struct FileLeaseRegistry` · 5 Methoden
    - `struct FileLeaseGuard` · 1 Methoden
- `io_budget`
  - 2 struct
    - `struct TokenBucket` · 6 Methoden
    - `struct StoreIoBudget` · 1 Methoden
- `io_seam`
  - 1 const, 2 fn, 1 struct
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
  - 14 const, 3 enum, 4 fn, 10 struct
    - `struct FlushBarrierSnapshot` ⚠ fremd: `contextra-ports`
    - `struct ActorInit` ⚠ fremd: `contextra-crypto`
    - `enum ViewFreeze`
    - `struct Mfw5PipelineHandle` · 17 Methoden
    - `struct CatalogState` · 2 Methoden
    - `struct LsmConfig` · 1 Methoden ⚠ fremd: `contextra-crypto`, `contextra-types`
    - `enum RecoveryPolicy`
    - `enum StorageHealth` *(re-exportiert)*
    - `const STORE_CLOSED_MSG` *(re-exportiert)*
    - `struct LsmStorage` *(re-exportiert)* · 40 Methoden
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
- `manifest`
  - 2 const, 1 struct
- `memtable`
  - 1 const, 2 fn, 1 struct, 1 type
- `record`
  - 3 const, 3 enum, 10 fn, 5 struct
- `segments`
  - 3 const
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
  - 8 const, 3 enum, 11 fn, 10 struct
  - … 127 weitere Items nicht aufgelistet (`--max-items`)
- Zusätzlich 28 `pub`-Items in privaten Modulen ohne Re-Export (nicht Teil der echten API).
- ⚠ Re-Exporte **fremder Crates**: `contextra_types::DurabilityMode`, `contextra_crypto::crypto::KeyManager`

**Eingehend (wer nutzt dieses Crate)**

| Nutzer | Symbole prod | Symbole dev |
|---|---|---|
| `contextra-engine` | `record`×8, `LsmStorage`×3, `record::MetadataScalar`×2, `lsm::DurabilityMode`×2, `record::DocumentManifest`, `record::ManifestSource`, `io_seam::RealFs`, `txn::SnapshotGuard` | `LsmConfig`×5, `csg2`×2, `record::RecordFlags::new` |
| `contextra-bench` | `LsmConfig`, `record` | – |

**Nach außen ungenutzte öffentliche Items (Heuristik, 201 von 207)**: `BudgetLedger`, `BudgetReservation`, `WorkloadMetrics`, `WorkloadMetricsSnapshot`, `CompactionStrategy`, `AdaptiveCompactionPlan`, `AdaptiveCompactionPlanner`, `CostBasedAdaptivePlanner`, `CompactionConfig`, `CompactionEngine`, `MergeOperator`, `retain_key_versions`, `retain_key_versions_with_horizon`, `TtlMetadata`, `VectorEntry`, `SlotCount`, `TermPostings`, `VisEntry`, `CSG2_MAGIC`, `CSG2_END_MAGIC`, `CSG2_VERSION`, `CSG2_HEADER_LEN`, `CSG2_DEFAULT_BLOCK_SIZE`, `CSG2_FLAG_AEAD`, `Csg2Kind`, `Csg2Header`, `Csg2BlockEntry`, `encode_csg2_container`, `Csg2Reader`, `encode_csg2_vector` …

### contextra-sys

- Pfad: `crates/contextra-sys` · Zeilen: 3329 · Rust-Dateien: 17 · Ring: 0
- Interne Cargo-Abhängigkeiten: `contextra-testkit` (dev)

**Ausgehend (Importe aus anderen Workspace-Crates)**

| Ziel | prod | dev | Dateien (prod) | Symbole (prod) | Symbole (nur dev) |
|---|---:|---:|---:|---|---|
| `contextra-testkit` | 0 | 2 | 0 | – | `bench_support::bench_data_dir`, `bench_support::require_real_fsync_in` |

**Pro Komponente**

- `benches/sys_bench.rs` (123 Zeilen)
  - → `contextra-testkit`: dev: `bench_support::bench_data_dir`, `bench_support::require_real_fsync_in`

**Öffentliche Schnittstelle** (erreichbar über `pub mod`-Kette oder `pub use`)

- `acl_win32`
  - 6 fn
    - `fn set_restrictive_file_acl`
    - `fn verify_file_acl_owner_only`
    - `fn set_restrictive_file_acl`
    - `fn verify_file_acl_owner_only`
    - `fn set_restrictive_file_acl`
    - `fn verify_file_acl_owner_only`
- `dir`
  - 2 enum, 1 fn
    - `enum DirSyncStatus`
    - `enum SyncDirError`
    - `fn sync_dir`
- `dirlock`
  - 1 const, 1 struct
    - `const DIR_LOCK_FILE`
    - `struct DirLock` · 2 Methoden
- `durability`
  - 4 fn, 1 struct
    - `fn durable_flush_file`
    - `fn atomic_rename_durable`
    - `fn write_atomic`
    - `fn write_all_durable`
    - `struct DurableFile` · 6 Methoden
- `durable`
  - 2 enum, 10 fn, 7 struct, 1 trait
    - `enum DurableStep`
    - `struct DurableError` · 1 Methoden
    - `trait FsOps` · Methoden: create_new, before_write, sync_file, rename, open_dir, sync_dir…
    - `struct RealFs`
    - `enum TmpScheme` · 2 Methoden
    - `struct AtomicWriteOptions`
    - `fn unique_tmp_path`
    - `fn sync_file`
    - `fn publish_with`
    - `fn publish`
    - `fn unlink_with`
    - `fn unlink_durable`
    - `fn sync_and_publish`
    - `struct CommitReceipt`
    - `struct AtomicFileWriter` · 6 Methoden
    - `fn write_atomic_bytes`
    - `fn write_atomic_with`
    - `fn sweep_stale_tmp`
    - `struct Poisoned`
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
  - 1 fn, 4 struct, 1 type
    - `type ReadOnlyMap`
    - `fn mmap_readonly`
    - `struct SealedReadOnly`
    - `struct Unsealed`
    - `struct SealedFile` · 4 Methoden
    - `struct SealedMap` · 7 Methoden
- `posix`
  - 3 fn
    - `fn ensure_fd_limit`
    - `fn set_fd_limit`
    - `fn available_space`

**Eingehend (wer nutzt dieses Crate)**

| Nutzer | Symbole prod | Symbole dev |
|---|---|---|
| `contextra-store` | `available_space`×4, `DirLock`×2, `set_restrictive_file_acl`, `sync_dir`, `physical_memory_bytes`, `DirLock::try_acquire`, `DirLock::try_acquire_file`, `Error::AlreadyLocked`, `Error::Unsupported` | `verify_file_acl_owner_only`, `set_fd_limit` |
| `contextra-vector` | `durable::DurableError`×2, `durable::DurableStep`, `durable::write_atomic_bytes`, `ReadOnlyMap`, `mmap_readonly`, `durable` | – |
| `contextra-bench` | – | `ensure_fd_limit` |

**Nach außen ungenutzte öffentliche Items (Heuristik, 33 von 50)**: `DirSyncStatus`, `SyncDirError`, `DIR_LOCK_FILE`, `durable_flush_file`, `atomic_rename_durable`, `write_atomic`, `write_all_durable`, `DurableFile`, `FsOps`, `RealFs`, `TmpScheme`, `AtomicWriteOptions`, `unique_tmp_path`, `sync_file`, `publish_with`, `publish`, `unlink_with`, `unlink_durable`, `sync_and_publish`, `CommitReceipt`, `AtomicFileWriter`, `write_atomic_with`, `sweep_stale_tmp`, `Poisoned`, `DurabilityState`, `Error`, `Result`, `SysFsClass`, `classify_filesystem`, `SealedReadOnly` …

### contextra-testkit

- Pfad: `crates/contextra-testkit` · Zeilen: 10605 · Rust-Dateien: 40 · Ring: tooling
- Interne Cargo-Abhängigkeiten: `contextra-ports` (normal), `contextra-types` (normal)

**Ausgehend (Importe aus anderen Workspace-Crates)**

| Ziel | prod | dev | Dateien (prod) | Symbole (prod) | Symbole (nur dev) |
|---|---:|---:|---:|---|---|
| `contextra-ports` | 48 | 10 | 15 | `scanner`×3, `Clock`×2, `gate::ReadGate`×2, `erasure`×2, `Vfs`×2, `erasure::KeyScope`×2, `erasure::ResolvedScope`×2, `gate`×2, `MetricsSink`, `Rng` … (+29) | `TextEmbeddingEngine`, `backup`, `erasure::Cancel` |
| `contextra-types` | 44 | 13 | 6 | `Result`×15, `ContextraError::Io`×13, `try_narrow`×3, `ContextraError::NotFound`×3, `TxId`×2, `ErasureError::Layer`, `witness::ScanMethod::Structural`, `ContextraError`, `RequestContext`, `TenantId::try_new` … (+3) | `*` |

**Pro Komponente**

- `(crate-root)` (172 Zeilen)
  - → `contextra-ports`: prod: `scanner::WitnessLayer`, `scanner::ScanTechnique`, `scanner::LayerWitness`, `scanner`, `erasure::ResolvedScope`, `KeyScope::new`, `KeyPattern::Prefix`, `Verdict::In`, `ResolvedScope::new`
  - → `contextra-types`: prod: `Result`×2, `RequestContext`, `TenantId::try_new`, `EraseTarget::Tenant`, `ErasureId::new`, `RequestContext::new`, `TxId`
- `conformance` (2055 Zeilen)
  - → `contextra-ports`: prod: `Clock`, `gate::ReadGate`, `erasure`, `scanner`, `MetricsSink`, `Rng`, `StorageEngine`, `TextIndex`, `VectorIndex`, `Vfs`
  - → `contextra-types`: prod: `Result`, `ErasureError::Layer`, `TxId`
- `contract` (302 Zeilen)
  - → `contextra-ports`: prod: `erasure::KeyScope`×2, `embedding::TextGenerator`, `observability::DriftStatusProvider`, `reranker::Reranker`, `storage::StorageEngine`, `checkpoint`, `embedding`, `graph_index`, `lifecycle`, `text_index` … (+12)
- `crash_vfs` (1164 Zeilen)
  - → `contextra-types`: prod: `try_narrow`×3
- `erasure_mocks` (1039 Zeilen)
  - → `contextra-ports`: prod: `erasure`, `gate`, `scanner`
  - → `contextra-types`: prod: `witness::ScanMethod::Structural`, `ContextraError`, `Result`
- `fault_vfs` (528 Zeilen)
  - → `contextra-ports`: prod: `Vfs` · dev: `Vfs`×2
  - → `contextra-types`: prod: `ContextraError::Io`×13, `Result`×11, `ContextraError::NotFound`×3 · dev: `Result`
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
- `tests/backup_source_contract.rs` (94 Zeilen)
  - → `contextra-ports`: dev: `backup`
- `tests/conformance_selftest.rs` (491 Zeilen)
  - → `contextra-types`: dev: `Result`×8
- `tests/crash_vfs.rs` (362 Zeilen)
  - → `contextra-types`: dev: `ContextraError`, `Result`
- `tests/layer_conformance_selftest.rs` (173 Zeilen)
  - → `contextra-ports`: dev: `erasure`, `scanner`, `erasure::Cancel`, `BoxFuture` … (+1)
  - → `contextra-types`: dev: `*`

**Öffentliche Schnittstelle** (erreichbar über `pub mod`-Kette oder `pub use`)

- `(crate-root)`
  - 1 fn
    - `fn mint_witness_for_tests` ⚠ fremd: `contextra-ports`, `contextra-types`
- `bench_support`
  - 3 fn
    - `fn require_real_fsync`
    - `fn bench_data_dir`
    - `fn require_real_fsync_in`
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
    - `fn run_graph_index_suite`
    - `fn run_metrics_sink_suite` ⚠ fremd: `contextra-ports`
    - `fn run_rng_suite` ⚠ fremd: `contextra-ports`
    - `fn run_storage_engine_suite` ⚠ fremd: `contextra-ports`
    - `fn run_text_index_suite` ⚠ fremd: `contextra-ports`
    - `fn run_vector_index_suite` ⚠ fremd: `contextra-ports`
    - `fn run_vfs_suite` ⚠ fremd: `contextra-ports`
- `contract`
  - 15 fn, 2 struct, 1 trait
    - `fn assert_checkpoint_contract`
    - `fn assert_checkpoint_coordinator_contract`
    - `fn assert_vector_index_contract`
    - `fn assert_graph_index_contract`
    - `fn assert_lifecycle_contract`
    - `fn assert_embedding_contract` ⚠ fremd: `contextra-ports`
    - `fn assert_observability_contract` ⚠ fremd: `contextra-ports`
    - `fn assert_reranker_contract` ⚠ fremd: `contextra-ports`
    - `fn assert_text_index_contract`
    - `fn assert_storage_engine_contract` ⚠ fremd: `contextra-ports`
    - `fn assert_vfs_file_contract` ⚠ fremd: `contextra-ports`
    - `fn assert_read_gate_contract` ⚠ fremd: `contextra-ports`
    - `fn assert_seal_contract` ⚠ fremd: `contextra-ports`
    - `fn assert_erasure_contract` ⚠ fremd: `contextra-ports`
    - `fn assert_egress_policy_contract` ⚠ fremd: `contextra-ports`
    - `struct SealCtx` · 1 Methoden
    - `struct Envelope` · 2 Methoden
    - `trait RecordSealer` · Methoden: seal, open, evict, make_slots_durable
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
- `fault_vfs`
  - 2 struct
- `gates`
  - 1 enum, 3 struct
- `in_memory_graph`
  - 1 struct
- `in_memory_store`
  - 1 struct
- `in_memory_text`
  - 1 struct
- `in_memory_vector`
  - 1 struct
- `manual_clock`
  - 1 struct
- `mocks`
  - 1 enum, 2 struct
- `reference_model`
  - 1 enum, 1 struct
  - … 21 weitere Items nicht aufgelistet (`--max-items`)
- Interne Re-Exporte (`pub use`): `InMemoryGraphIndex`, `InMemoryStorageEngine`, `InMemoryTextIndex`, `InMemoryVectorIndex`, `ManualClock`, `*`

**Eingehend (wer nutzt dieses Crate)**

| Nutzer | Symbole prod | Symbole dev |
|---|---|---|
| `contextra-checkpoint` | – | `crash_vfs` |
| `contextra-crypto` | – | `crash_vfs` |
| `contextra-engine` | – | `crash_vfs`×3 |
| `contextra-store` | – | `ManualClock`×5, `crash_vfs`×4, `ReferenceModel`×4, `bench_support::require_real_fsync`×2 … (+7) |
| `contextra-sys` | – | `bench_support::bench_data_dir`, `bench_support::require_real_fsync_in` |

**Nach außen ungenutzte öffentliche Items (Heuristik, 94 von 101)**: `VALUE_NEEDLE_LEN`, `Canary`, `ScanOpts`, `FileKind`, `classify`, `scan_tree`, `canary_scan`, `run_clock_suite`, `FaultSpec`, `LayerFixture`, `c1_idempotence`, `c2_resumption`, `c3_scope_isolation`, `c4_witness_honesty`, `c5_fault_injection`, `c6_cancel_safety`, `c7_gate_respect`, `k1_gate_idempotent`, `k2_determinism`, `ConformanceFailure`, `ConformanceResult`, `run_graph_index_suite`, `run_metrics_sink_suite`, `run_rng_suite`, `run_storage_engine_suite`, `run_text_index_suite`, `run_vector_index_suite`, `run_vfs_suite`, `assert_checkpoint_contract`, `assert_checkpoint_coordinator_contract` …

### contextra-text

- Pfad: `crates/contextra-text` · Zeilen: 18418 · Rust-Dateien: 66 · Ring: 0
- Interne Cargo-Abhängigkeiten: `contextra-ports` (normal/optional via types-compat), `contextra-types` (normal/optional via types-compat)

**Ausgehend (Importe aus anderen Workspace-Crates)**

| Ziel | prod | dev | Dateien (prod) | Symbole (prod) | Symbole (nur dev) |
|---|---:|---:|---:|---|---|
| `contextra-types` | 35 | 120 | 6 | `ContextraError::Internal`×4, `ContextraError::Storage`×4, `ContextraError`×3, `ContextraError::InvalidInput`×3, `DocId`×3, `ScoredDocument`×3, `ContextraError::Erased`×2, `ContextraError::Text`×2, `ContextraError::Io`×2, `ContextraError::from`×2 … (+7) | `TOMBSTONE_BIT`×51, `TxId`×8, `TxId::new`×2, `ContextraError::CapabilityUnsupported`×2, `ContextChunk` … (+1) |
| `contextra-ports` | 17 | 98 | 7 | `StorageEngine`×6, `gate::ReadGate`×2, `erasure`×2, `scanner`×2, `erasure::IoClass::Erase`×2, `TextIndexStats`×2, `SyncTextIndex` | `StorageStats`×35, `BoxFuture`×34, `clock::SystemClock`×4, `erasure::ResolvedScope::new`×3, `erasure::KeyScope::default`×3 … (+6) |

**Pro Komponente**

- `(crate-root)` (332 Zeilen)
  - → `contextra-ports`: prod: `StorageEngine`×3 · dev: `BoxFuture`
- `erasure` (685 Zeilen)
  - → `contextra-ports`: prod: `erasure::IoClass::Erase`×2, `gate::ReadGate`, `erasure`, `scanner`
  - → `contextra-types`: prod: `ContextraError::Internal`×2, `ContextraError::Erased`×2, `Seq`, `Seq::new`
- `error` (84 Zeilen)
  - → `contextra-types`: prod: `ContextraError::Storage`×4, `ContextraError`×3, `ContextraError::InvalidInput`×3, `ContextraError::Text`×2, `ContextraError::Io`×2, `ContextraError::Internal`×2
- `inverted` (2462 Zeilen)
  - → `contextra-ports`: prod: `gate::ReadGate`, `StorageEngine`, `erasure`, `scanner` · dev: `StorageStats`×3, `clock::SystemClock`, `erasure`, `scanner`
  - → `contextra-types`: prod: `TenantId` · dev: `TOMBSTONE_BIT`×6, `ContextChunk`
- `memory_index` (455 Zeilen)
  - → `contextra-types`: prod: `try_narrow`
- `stream` (162 Zeilen)
  - → `contextra-ports`: prod: `StorageEngine`
- `tail` (390 Zeilen)
  - → `contextra-ports`: prod: `TextIndexStats`×2, `SyncTextIndex`
  - → `contextra-types`: prod: `ContextraError::from`×2, `ChunkSlot`, `Result`
- `types` (71 Zeilen)
  - → `contextra-types`: prod: `DocId`×3, `ScoredDocument`×3, `DocId::new`
- `wand` (838 Zeilen)
  - → `contextra-ports`: prod: `StorageEngine` · dev: `StorageStats`×2, `BoxFuture`
  - → `contextra-types`: dev: `TxId`×7, `TOMBSTONE_BIT`×6, `TxId::new`×2
- `benches/text_bench.rs` (194 Zeilen)
  - → `contextra-ports`: dev: `TextIndex`
  - → `contextra-types`: dev: `ChunkSlot`×2
- `tests/alloc_profiler.rs` (486 Zeilen)
  - → `contextra-ports`: dev: `TextIndex`
- `tests/analyzer_golden.rs` (306 Zeilen)
  - → `contextra-types`: dev: `ChunkSlot`
- `tests/audit_inspection.rs` (605 Zeilen)
  - → `contextra-ports`: dev: `BoxFuture`×32, `StorageStats`×4
  - → `contextra-types`: dev: `Result`×34, `TOMBSTONE_BIT`×10
- `tests/bm25_candidate_stream.rs` (325 Zeilen)
  - → `contextra-ports`: dev: `StorageStats`×2
- `tests/concurrent_metadata.rs` (202 Zeilen)
  - → `contextra-ports`: dev: `StorageStats`×2
- `tests/corrupt_blobs.rs` (68 Zeilen)
  - → `contextra-ports`: dev: `StorageEngine`
- `tests/index_purge_proptests.rs` (542 Zeilen)
  - → `contextra-ports`: dev: `erasure::ResolvedScope::new`×3, `erasure::KeyScope::default`×3, `erasure::DocScope::Set`×2, `clock::SystemClock` … (+5)
- `tests/pipeline_identity_regression.rs` (278 Zeilen)
  - → `contextra-ports`: dev: `StorageStats`×2
  - → `contextra-types`: dev: `TOMBSTONE_BIT`×6
- `tests/posting_roundtrip_tests.rs` (140 Zeilen)
  - → `contextra-types`: dev: `DocId`
- `tests/proptest_bm25_invariants.rs` (339 Zeilen)
  - → `contextra-ports`: dev: `StorageStats`×2
  - → `contextra-types`: dev: `TOMBSTONE_BIT`×6
- `tests/support/fast_ram_storage.rs` (121 Zeilen)
  - → `contextra-ports`: dev: `StorageStats`×2
  - → `contextra-types`: dev: `Result`×16, `TxId`
- `tests/tail_search.rs` (342 Zeilen)
  - → `contextra-ports`: dev: `SyncTextIndex`
  - → `contextra-types`: dev: `ChunkSlot`, `MAX_SEARCH_K`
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
- `analyzer`
  - 1 const, 1 enum, 3 fn, 5 struct
    - `const ANALYZER_VERSION`
    - `enum Lang`
    - `struct DomainSet`
    - `struct AnalyzerLimits`
    - `struct AnalyzerConfig`
    - `struct Term` · 1 Methoden
    - `struct Analysis`
    - `fn analyze`
    - `fn analyze_query`
    - `fn analyzer_fingerprint`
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
  - 1 fn, 2 struct
    - `struct InvertedIndex` *(re-exportiert)* · 13 Methoden
    - `struct TextScanner` · 1 Methoden ⚠ fremd: `contextra-ports`
    - `fn text_scanner` ⚠ fremd: `contextra-ports`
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
  - 2 const, 4 struct, 1 type
    - `const POSTING_LIST_V2_MAGIC`
    - `const BLOCK_SIZE`
    - `type DocIdRaw`
    - `struct PostingBlockInfo`
    - `struct Posting` · 2 Methoden
    - `struct PostingList` · 10 Methoden
    - `struct ResidentPostingIndex` · 8 Methoden
- `search`
  - 1 fn, 3 struct
    - `struct Bm25Params`
    - `struct CorpusStats` · 1 Methoden
    - `struct SlotHit`
    - `fn search`
- `stream`
  - 1 const, 1 struct
    - `const DEFAULT_STREAM_BATCH_SIZE`
    - `struct Bm25CandidateStream` · 7 Methoden ⚠ fremd: `contextra-ports`
- `tail`
  - 1 enum, 4 struct, 1 trait, 1 type
    - `type FrozenPostings` ⚠ fremd: `contextra-types`
    - `struct PostingCursor`
    - `trait PostingSource` · Methoden: postings, doc_len
    - `struct TextTailLimits`
    - `enum InsertOutcome`
    - `struct TextTail` · 7 Methoden
    - `struct SegmentPostings` · 1 Methoden
- `tokenizer`
  - 2 enum, 3 fn, 5 struct, 3 trait
    - `fn compile_protected_regex`
    - `fn get_protected_regex`
    - `trait Tokenizer` · Methoden: tokenize
    - `struct DefaultTokenizer` · 1 Methoden
    - `struct GermanMorphTokenizer` · 1 Methoden
    - `fn tokenize`
    - `struct Token` · 1 Methoden
- `traits`
  - 2 trait
- `types`
  - 1 const, 2 struct
- `wand`
  - 1 fn, 2 struct
  - … 14 weitere Items nicht aufgelistet (`--max-items`)
- Zusätzlich 7 `pub`-Items in privaten Modulen ohne Re-Export (nicht Teil der echten API).

**Eingehend (wer nutzt dieses Crate)**

| Nutzer | Symbole prod | Symbole dev |
|---|---|---|
| `contextra-engine` | `LocalResult`×4, `tail`, `tail::PostingSource` | `tail::SegmentPostings` |

**Nach außen ungenutzte öffentliche Items (Heuristik, 92 von 94)**: `ANALYZER_VERSION`, `Lang`, `DomainSet`, `AnalyzerLimits`, `AnalyzerConfig`, `Term`, `Analysis`, `analyze`, `analyze_query`, `analyzer_fingerprint`, `BM25_K1`, `BM25_B`, `BM25`, `score_term`, `score_term_with_params`, `FieldId`, `FieldWeight`, `BM25F`, `score_term_bm25f`, `Error`, `Result`, `Clock`, `Rng`, `DocKey`, `Epoch`, `LegalDomainVocabulary`, `get_legal_compound_stems`, `get_legal_protected_terms`, `LEGAL_COMPOUND_STEMS`, `LEGAL_PROTECTED_TERMS` …

### contextra-types

- Pfad: `crates/contextra-types` · Zeilen: 10532 · Rust-Dateien: 50 · Ring: 0
- Interne Cargo-Abhängigkeiten: keine

**Ausgehend (Importe aus anderen Workspace-Crates)**

Keine.

**Pro Komponente**

Keine Importe aus anderen Workspace-Crates.

**Öffentliche Schnittstelle** (erreichbar über `pub mod`-Kette oder `pub use`)

- `codec`
  - 1 enum, 2 fn, 2 struct
    - `enum CodecFault`
    - `struct ByteReader` · 9 Methoden
    - `struct ByteWriter` · 12 Methoden
    - `fn seal_crc`
    - `fn open_crc`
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
  - 6 enum, 13 struct, 1 type
    - `enum HnswDeletionError`
    - `struct StepId` · 2 Methoden
    - `enum CacheDirective`
    - `enum PoisonCauseKind`
    - `struct WalCorruptionDetail`
    - `struct SegmentCorruptDetail`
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
    - `enum ContextraError` · 12 Methoden
    - `enum ErrorClass` · 1 Methoden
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
- `provenance`
  - 2 struct
    - `struct ProvenanceRecord` · 1 Methoden
    - `struct SignalContribution`
- `retrieval_strategy`
  - 1 enum
    - `enum RetrievalStrategy`
- `schema`
  - 2 enum
    - `enum DocIdWidth` · 1 Methoden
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
  - 7 const, 12 enum, 2 fn, 28 struct, 2 type
    - `enum BudgetStrategy`
    - `struct TokenBudget` · 8 Methoden
    - `struct Reservation` · 1 Methoden
    - `struct ResourceBudget`
    - `struct ResourceTracker` · 6 Methoden
    - `enum DistanceMetric` *(re-exportiert)* · 1 Methoden
    - `struct Embedding` *(re-exportiert)* · 5 Methoden
    - `struct ScoredDocument` *(re-exportiert)* · 1 Methoden
    - `struct RerankResult` *(re-exportiert)*
    - `struct TenantId` *(re-exportiert)* · 5 Methoden
    - `struct CollectionId` *(re-exportiert)* · 4 Methoden
    - `struct DocId` *(re-exportiert)* · 4 Methoden
    - `struct EntityId` *(re-exportiert)* · 6 Methoden
- `witness`
  - 1 enum, 2 struct
  - … 41 weitere Items nicht aufgelistet (`--max-items`)
- Interne Re-Exporte (`pub use`): `TenantScoped`

**Eingehend (wer nutzt dieses Crate)**

| Nutzer | Symbole prod | Symbole dev |
|---|---|---|
| `contextra-store` | `Seq`×9, `TOMBSTONE_BIT`×6, `TxId`×6, `Result`×5, `ContextraError::NotFound`×5, `ChunkSlot`×5, `ContextraError::Internal`×4, `ContextraError::Io`×4, `TxId::INTERNAL_BASE`×4, `ErasureError`×3 … (+24) | `ContextraError::Serialization`×4, `ContextraError::InvalidInput`×3, `ContextraError::Poisoned`×3, `DocKey::try_new`×2 … (+11) |
| `contextra-testkit` | `Result`×15, `ContextraError::Io`×13, `try_narrow`×3, `ContextraError::NotFound`×3, `TxId`×2, `ErasureError::Layer`, `witness::ScanMethod::Structural`, `ContextraError`, `RequestContext`, `TenantId::try_new` … (+3) | `*` |
| `contextra-text` | `ContextraError::Internal`×4, `ContextraError::Storage`×4, `ContextraError`×3, `ContextraError::InvalidInput`×3, `DocId`×3, `ScoredDocument`×3, `ContextraError::Erased`×2, `ContextraError::Text`×2, `ContextraError::Io`×2, `ContextraError::from`×2 … (+7) | `TOMBSTONE_BIT`×51, `TxId`×8, `TxId::new`×2, `ContextraError::CapabilityUnsupported`×2 … (+2) |
| `contextra-infer-http` | `Result`×4, `ContextraError::Internal`×4, `ContextraError`×3, `ContextraError::Io`×3, `ContextraError::InvalidInput`×2, `ContextraError::NotFound`×2, `ContextraError::Storage`×2, `ContextraError::PolicyViolation`×2 | – |
| `contextra-mcp` | `ContextraError`×5, `ProvenanceRecord`, `ContextraError::InvalidInput`, `ContextraError::NotFound`, `MAX_SEARCH_K`, `CapabilityUnsupportedDetail`, `AwaitLevel` | `TenantId::try_new`, `TenantId` |
| `storebench` | `ContextraError`×6, `AwaitLevel` | – |
| `contextra-graph` | `EntityId`×3, `PprConfig`×2 | `Edge::new`×5, `Entity::new`×4, `PprAlgorithm::Auto`×4, `ContextraError::SegmentCorrupt`×2 … (+6) |
| `contextra-engine` | `GenerationId`×2, `ChunkSlot`×2 | `Result`×26, `EntityId::from_key`×7, `DocId`×4, `ContextraError`×3 … (+8) |
| `contextra-vector` | `ChunkSlot`×2, `try_narrow`×2 | – |
| `contextra-bench` | `ChunkSlot`, `Result`, `ContextraError::capability_unsupported` | `TxId` |
| `contextra-crypto` | `ContextraError`×3 | – |
| `contextra-ports` | `RequestContext`×2, `ids::ErasureId` | `Seq`×4, `TargetKind`×4, `Timestamp`×3, `EraseTarget`×2 … (+1) |
| `contextra` | `ContextraError`, `ContextraError::InvalidInput` | `ErrorClass::Input`, `CollectionName` |
| `contextra-checkpoint` | – | `Result`×7, `TxId`×2, `ContextraError` |

*Hinweis: Mindestens ein Crate importiert per Glob (`*`); ungenutzte Items sind deshalb nicht bestimmbar.*

### contextra-vector

- Pfad: `crates/contextra-vector` · Zeilen: 14334 · Rust-Dateien: 73 · Ring: 0
- Interne Cargo-Abhängigkeiten: `contextra-ports` (normal), `contextra-simd` (normal), `contextra-sys` (normal), `contextra-types` (normal)

**Ausgehend (Importe aus anderen Workspace-Crates)**

| Ziel | prod | dev | Dateien (prod) | Symbole (prod) | Symbole (nur dev) |
|---|---:|---:|---:|---|---|
| `contextra-simd` | 13 | 1 | 1 | `DistanceMetric`, `DistanceMetric::Cosine`, `DistanceMetric::Euclidean`, `DistanceMetric::DotProduct`, `SimdError`, `compute_distance_trusted`, `compute_distance_f32_bytes_trusted`, `cosine_distance`, `dot_product_distance`, `euclidean_distance` … (+3) | – |
| `contextra-sys` | 7 | 0 | 4 | `durable::DurableError`×2, `durable::DurableStep`, `durable::write_atomic_bytes`, `ReadOnlyMap`, `mmap_readonly`, `durable` | – |
| `contextra-types` | 4 | 5 | 3 | `ChunkSlot`×2, `try_narrow`×2 | – |
| `contextra-ports` | 0 | 2 | 0 | – | `VectorIndex`×2 |

**Pro Komponente**

- `distance` (215 Zeilen)
  - → `contextra-simd`: prod: `DistanceMetric`, `DistanceMetric::Cosine`, `DistanceMetric::Euclidean`, `DistanceMetric::DotProduct`, `SimdError`, `compute_distance_trusted`, `compute_distance_f32_bytes_trusted`, `cosine_distance`, `dot_product_distance`, `euclidean_distance` … (+3)
- `error` (161 Zeilen)
  - → `contextra-sys`: prod: `durable::DurableError`×2, `durable::DurableStep`
- `hnsw` (5090 Zeilen)
  - → `contextra-types`: prod: `try_narrow`×2, `ChunkSlot` · dev: `try_narrow`×5
- `index` (1143 Zeilen)
  - → `contextra-sys`: prod: `durable::write_atomic_bytes`
- `persistence` (1397 Zeilen)
  - → `contextra-sys`: prod: `ReadOnlyMap`, `mmap_readonly`, `durable`
- `types` (99 Zeilen)
  - → `contextra-types`: prod: `ChunkSlot`
- `benches/distance_bench.rs` (111 Zeilen)
  - → `contextra-simd`: dev: `DistanceMetric`
- `fuzz/fuzz_targets/fuzz_hnsw_persistence.rs` (120 Zeilen)
  - → `contextra-ports`: dev: `VectorIndex`
- `fuzz/fuzz_targets/hnsw_insert_search.rs` (80 Zeilen)
  - → `contextra-ports`: dev: `VectorIndex`

**Öffentliche Schnittstelle** (erreichbar über `pub mod`-Kette oder `pub use`)

- `acorn`
  - 1 enum, 1 fn, 1 struct, 1 trait
    - `fn compute_gamma_edge_budget`
    - `trait FilteredIndex` · Methoden: search_knn_acorn
    - `enum AcornError`
    - `struct NaiveReferenceIndex` · 3 Methoden
- `distance`
  - 11 fn, 1 struct
    - `struct CosineSimilarityPartsU8`
    - `fn validate_vector`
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
- `flat`
  - 2 const, 2 struct
    - `const PAGE_SLOTS`
    - `const MAX_SLOT_GAP`
    - `struct FlatScratch`
    - `struct FlatIndex` · 11 Methoden
- `hnsw`
  - 2 struct
    - `struct HnswConfig` *(re-exportiert)*
    - `struct Sq8Bias` · 2 Methoden
- `index`
  - 7 const, 2 enum, 3 fn, 12 struct
    - `const DEFAULT_FLAT_THRESHOLD`
    - `const DEFAULT_TAIL_LIMIT`
    - `struct VectorConfig` · 1 Methoden
    - `enum InsertOutcome`
    - `struct VectorStats`
    - `enum PublishOutcome`
    - `struct BuildJob` · 2 Methoden
    - `struct FrozenVectors` · 3 Methoden
    - `struct BuiltGraph`
    - `struct SearchRequest` · 2 Methoden
    - `const RECALL_EF_FLOOR`
    - `const DEFAULT_TARGET_RECALL`
    - `struct EfCertificate`
    - `fn recommended_ef`
    - `fn recommended_ef_with_cert`
    - `const SEGMENT_MAGIC`
    - `const SEGMENT_VERSION`
    - `const SEGMENT_HEADER_SIZE`
    - `struct SegmentHeader`
    - `fn parse_segment_header`
    - `struct SearchScratch`
    - `struct VectorReader` · 6 Methoden
    - `struct VectorWriter` · 22 Methoden
    - `struct VectorIndex` · 14 Methoden
- `persistence`
  - 1 struct
    - `struct NodeRecord` *(re-exportiert)* · 2 Methoden
- `publish`
  - 1 struct
    - `struct PublishCell` · 3 Methoden
- `quantize`
  - 3 const, 1 struct
    - `const DEFAULT_P_LOW`
    - `const DEFAULT_P_HIGH`
    - `const SQ8_MAX_ERROR_FACTOR_PER_DIM`
    - `struct ScalarQuantizer` · 9 Methoden
- `scan`
  - 1 enum, 2 struct
    - `enum ScanMeasurement`
    - `struct ScanReport`
    - `struct VectorScanner` · 3 Methoden
- `types`
  - 2 const, 1 enum, 1 fn, 2 struct
    - `enum DistanceMetric`
    - `struct ScoredDocument` · 1 Methoden ⚠ fremd: `contextra-types`
    - `const MAX_SEARCH_K`
    - `const TOMBSTONE_BIT`
    - `fn layer_rng`
    - `struct VectorIndexStats`
- Zusätzlich 39 `pub`-Items in privaten Modulen ohne Re-Export (nicht Teil der echten API).
- ⚠ Re-Exporte **fremder Crates**: `contextra_sys::durable`, `contextra_types::ChunkSlot`

**Eingehend (wer nutzt dieses Crate)**

| Nutzer | Symbole prod | Symbole dev |
|---|---|---|
| `contextra-engine` | `DistanceMetric`, `index`, `index::SearchRequest`, `recommended_ef` | `DistanceMetric::Cosine`×5, `DocId`×2, `RoaringBitmap`, `acorn` … (+1) |
| `contextra-bench` | `DistanceMetric`, `RoaringBitmap`, `index` | – |

**Nach außen ungenutzte öffentliche Items (Heuristik, 63 von 66)**: `compute_gamma_edge_budget`, `FilteredIndex`, `AcornError`, `NaiveReferenceIndex`, `CosineSimilarityPartsU8`, `validate_vector`, `compute_distance`, `compute_distance_trusted`, `compute_distance_f32_bytes_trusted`, `cosine_distance`, `dot_product_distance`, `euclidean_distance`, `try_euclidean_distance_sq_u8`, `try_dot_product_u8`, `try_cosine_similarity_parts_u8`, `euclidean_distance_sq_f32_u8`, `FormatError`, `CorruptKind`, `Section`, `VectorError`, `Result`, `PAGE_SLOTS`, `MAX_SLOT_GAP`, `FlatScratch`, `FlatIndex`, `HnswConfig`, `Sq8Bias`, `DEFAULT_FLAT_THRESHOLD`, `DEFAULT_TAIL_LIMIT`, `VectorConfig` …

**Auffälligkeiten**

- contextra-ports: nur in Tests/Benches genutzt, aber als normale Abhängigkeit deklariert → dev-dependency?

### storebench

- Pfad: `tools/storebench` · Zeilen: 2744 · Rust-Dateien: 8 · Ring: tooling
- Interne Cargo-Abhängigkeiten: `contextra` (normal), `contextra-text` (normal), `contextra-types` (normal)

**Ausgehend (Importe aus anderen Workspace-Crates)**

| Ziel | prod | dev | Dateien (prod) | Symbole (prod) | Symbole (nur dev) |
|---|---:|---:|---:|---|---|
| `contextra-types` | 7 | 0 | 7 | `ContextraError`×6, `AwaitLevel` | – |
| `contextra` | 2 | 0 | 1 | `open`, `EraseTarget::Document` | – |

**Pro Komponente**

- `(crate-root)` (476 Zeilen)
  - → `contextra-types`: prod: `ContextraError`
- `backend` (588 Zeilen)
  - → `contextra`: prod: `open`, `EraseTarget::Document`
  - → `contextra-types`: prod: `ContextraError`×2, `AwaitLevel`
- `corpus` (392 Zeilen)
  - → `contextra-types`: prod: `ContextraError`
- `measure` (867 Zeilen)
  - → `contextra-types`: prod: `ContextraError`
- `report` (421 Zeilen)
  - → `contextra-types`: prod: `ContextraError`

**Öffentliche Schnittstelle** (erreichbar über `pub mod`-Kette oder `pub use`)

- `backend`
  - 1 enum, 4 struct, 1 trait
    - `struct ContextraBackend`
    - `enum BackendKind` · 2 Methoden
    - `struct ChunkInput`
    - `struct SearchHit`
    - `trait Backend` · Methoden: open, insert_doc, search, delete_doc, close
    - `struct SqliteBackend`
- `corpus`
  - 3 const, 4 fn, 3 struct
    - `const DEFAULT_NUM_CHUNKS`
    - `const DEFAULT_VECTOR_DIM`
    - `const GOLD_SET_SIZE`
    - `struct CorpusChunk`
    - `struct GoldQuestion`
    - `fn gold_chunk_index`
    - `fn generate_chunk`
    - `fn generate_gold_set`
    - `struct QualityMetrics`
    - `fn brute_force_bm25_reference` ⚠ fremd: `contextra-types`
- `measure`
  - 1 enum, 19 fn, 9 struct, 1 trait
    - `struct SummaryStats` · 1 Methoden
    - `struct RssSample`
    - `struct ColdStartSample`
    - `struct SearchSample`
    - `struct WriteSample`
    - `struct ErasureSample`
    - `struct CrashResult`
    - `enum Measured`
    - `struct BackendResults`
    - `fn read_proc_self_memory` ⚠ fremd: `contextra-types`
    - `fn bench_tempdir` ⚠ fremd: `contextra-types`
    - `trait DynBackend` · Methoden: insert_doc_dyn, search_dyn, delete_doc_dyn, close_dyn
    - `fn worker_rss` ⚠ fremd: `contextra-types`
    - `fn worker_coldstart` ⚠ fremd: `contextra-types`
    - `fn worker_search` ⚠ fremd: `contextra-types`
    - `fn worker_write` ⚠ fremd: `contextra-types`
    - `fn worker_erasure` ⚠ fremd: `contextra-types`
    - `fn worker_crash_writer` ⚠ fremd: `contextra-types`
    - `fn worker_crash_verify` ⚠ fremd: `contextra-types`
    - `fn run_prepare_db` ⚠ fremd: `contextra-types`
    - `fn measure_rss_scale` ⚠ fremd: `contextra-types`
    - `fn measure_coldstart` ⚠ fremd: `contextra-types`
    - `struct SearchStatsBundle`
    - `fn measure_search` ⚠ fremd: `contextra-types`
    - `fn measure_write_throughput` ⚠ fremd: `contextra-types`
    - `fn measure_erasure` ⚠ fremd: `contextra-types`
    - `fn measure_crash` ⚠ fremd: `contextra-types`
    - `fn count_rust_lines`
    - `fn run_recall_validation` ⚠ fremd: `contextra-types`
    - `fn default_dim`
- `report`
  - 2 fn, 3 struct
    - `struct EnvironmentInfo` · 1 Methoden
    - `struct RuleEvaluation`
    - `fn evaluate_rule`
    - `struct FullReport`
    - `fn write_entscheidung_md` ⚠ fremd: `contextra-types`

**Eingehend (wer nutzt dieses Crate)**

Wird von keinem anderen analysierten Workspace-Crate importiert.

**Nach außen ungenutzte öffentliche Items (Heuristik, 51 von 51)**: `ContextraBackend`, `BackendKind`, `ChunkInput`, `SearchHit`, `Backend`, `SqliteBackend`, `DEFAULT_NUM_CHUNKS`, `DEFAULT_VECTOR_DIM`, `GOLD_SET_SIZE`, `CorpusChunk`, `GoldQuestion`, `gold_chunk_index`, `generate_chunk`, `generate_gold_set`, `QualityMetrics`, `brute_force_bm25_reference`, `SummaryStats`, `RssSample`, `ColdStartSample`, `SearchSample`, `WriteSample`, `ErasureSample`, `CrashResult`, `Measured`, `BackendResults`, `read_proc_self_memory`, `bench_tempdir`, `DynBackend`, `worker_rss`, `worker_coldstart` …

**Auffälligkeiten**

- contextra-text: kein Code-Zugriff gefunden (prüfen: Makro, Feature, cfg, oder entfernen)

