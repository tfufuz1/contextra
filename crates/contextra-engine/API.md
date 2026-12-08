# API.md — `contextra-engine` (extern)

> **Rang 6 (`D-106`, `D-119`):** Diese Datei ist beschreibend und wird bei Bedarf neu erzeugt. Bei Widerspruch gelten `docs/SPEC.md`, das Register, `capabilities.toml` und die `PLAN.md` dieses Crates. Hinweise auf frühere Steuerdateien (`TASKS.md`, `AGENTS.md`) unten sind veraltet.

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> Stand: 2026-12-01 · Normbasis: `docs/SPEC.md` (MSA v3.1) · Ring 3 / Klasse C / Reife beta · `#![forbid(unsafe_code)]`.
> Zweck: Nutzung ohne Lektüre der Implementierung. Intern: `SPEC.md` · Pläne: `PLAN.md` · Live: `STATUS.md`.
> Legende: `IST` = aktueller Code am HEAD · `SOLL` = Zielzustand laut `docs/SPEC.md` (MSA v3.1) & `SPEC.md` (`DEC-xx`).

## 1. Crate-Verantwortung & Non-Goals
- **Verantwortung:** Orchestrierung von Dokument-KV (LSM), Vektor- (HNSW), Text- (BM25/WAND) und Graph-Index (CSR) zu `Collection`-Handles mit ein-phasigem Transaktions-Commit, fail-closed Recovery beim Open, einheitlichem `TenantId(0)`-Keyspace, `FilterIndex` (`RoaringBitmap`), paralleler Hybrid-Suche (`Vector ∥ Text`, gewichtetes RRF, 1× Hydration), synchronem `drop_collection`/`compact()` (`D-34`) und abbrechbaren Hintergrund-Workern.
- **Non-Goals:** Keine eigene WAL/SSTable/`fsync`-Logik (`contextra-store`), keine Index-Algorithmen (`vector`/`text`/`graph`), keine Embedding-Inferenz (`infer-ollama`/`infer-onnx`), kein MCP/HTTP (`contextra-mcp`), keine Erasure-Saga/Löschzertifikate/Lizenzprüfung (`D-31`, `D-34` — im Rückbau `F1.1`/`R0.3`), kein Compute-Pool (`capabilities.toml`-Drift, `DEC-13`).

## 2. Exporte (Public Surface)

### 2.1 Crate-Wurzel `src/lib.rs`
| Symbol | Kategorie | Cfg / Feature | Stufe | IST → SOLL (MSA v3.1) |
|---|---|---|---|---|
| `Contextra` | Facade-Struct | `not(loom)` | T1 | Entfernt `license_gate`, `erasure`; vereint `collections` + `tenant_collections` in **eine** `collections: RwLock<BTreeMap<(TenantId, String), Arc<Collection<...>>>>` (`D-37`) |
| `ContextraConfig` | Config (alle Felder `pub`) | `not(loom)` | T1 | Entfernt `deletion_proof_active`, `erasure`, `with_erasure`; `durability_mode: DurabilityMode` (`Synced`/`Buffered`/`MemoryOnly`, `D-31`) |
| `ContextraStats` | Stats | – | T1 | Stabil |
| `Document { id: String, metadata: Option<Value> }` | Ergebnistyp | `not(loom)` | T1 | Stabil |
| `TenantPolicy { Optional(default), Required }`, `EmbeddingBackend`, `CommunityDetectionConfig` | Config-Typen | – | T1 | `TenantId::DEFAULT = TenantId(0)` (`D-37`) |
| `Collection`, `CollectionConfig` | Handle / Config | – | T1 | `Collection` erhält `FilterIndex` (`RoaringBitmap`) + `AutoExtractionState` direkt als Felder (`§7.2`) |
| `HybridQueryBuilder`, `SearchStrategy`, `SignalWeights` | Query | `not(loom)` | T1 | Defaults RRF: `k_rrf = 60.0`, `w_vec = 1.0`, `w_text = 0.65`, `w_graph = 0.35` (`§7.2`) |
| `SearchResult`, `ProvenanceRecord`, `SignalContribution` | Ergebnis (Re-Export `fusion`) | `not(loom)` | T1 | Stabil |
| `Language`, `DistanceMetric`, `TextEmbeddingEngine`, `VectorDeleteMode`, `DriftStatusProvider`, `DurabilityMode`, `json!`, `contextra_checkpoint` | Re-Exports | `DurabilityMode` `not(loom)` | T1 | `DurabilityMode` aus `contextra_types` (`{Synced, Buffered, MemoryOnly}`) |
| `Backends` (Trait), `DefaultBackends` | Baukasten | `not(loom)` | T2 | Stabil |
| `ConsolidationLauncher` | Launcher | `#[deprecated]` | T2 | No-Op `register_consolidation_launcher` entfernt (2026-12-05) |
| `AdaptiveDecayController`, `DecayControllerConfig`, `DecaySignalInputs` | Decay | `not(loom)` | T2 | Stabil |
| `PercolationConfig`, `PercolationResult` | Percolation | `graph-connectivity-health` | T2 | Stabil |
| `start_expiry_cleanup_worker`, `start_orphan_cleanup_worker`, `start_decay_cleanup_worker` | Worker | letzterer `background-maintenance` | T2 | Genau 1 Expiry-Worker je `(TenantId, Name)` (`DEC-16`) |
| `ExportCollectionV1`, `ExportDocumentV1`, `ExportMemoryV1`, `ExportRelationV1`, `ImportSummary`, `SCHEMA_VERSION_V1`, `MAX_SCAN_RESULTS` | Export/Import/Konstanten | `not(loom)` | T1/T2 | Stabil |
| `pub mod`: `adapters`, `backends`, `background_workers`, `chunker`, `collection`, `decay_controller`, `export`, `extraction` (`entity-extraction`), `filter`, `fusion`, `import`, `metrics_names`, `orchestration`, `temporal_filter`, `transaction`, `contextra_impl` | Modul-Exporte | je `not(loom)` außer `adapters`, `backends`, `collection`, `orchestration` | T2 | **`erasure` entfällt (`D-34`, `R0.3`)**; `chunker` wandert perspektivisch in `contextra` (`D-32`) |
| `Contextra::inner_storage()` | `#[doc(hidden)]` | – | T3 | Intern |
| `TenantCollectionMap` | Typalias | `not(loom)` | T3 | Entfällt mit einheitlicher `BTreeMap<(TenantId, String), ...>` (`D-37`) |

**Feature-Flags (`Cargo.toml`):**
- Aktiv (SOLL): `default = []`, `reranking`, `background-maintenance`, `entity-extraction`, `auto-extraction-opt-out` (leitet an `contextra-types/auto-extraction-opt-out` weiter, `§7.2.6`), `graph-connectivity-health` (`contextra-graph/graph-connectivity-health`), temporär `commit-v2` (`DEC-01`).
- **Entfernt (Rückbau `F1.1`/`R0.3`):** `experimental-diskann` (`D-33`), `edge-reinforcement-learning` (`DEC-13`).

### 2.2 Zentrale Signaturen & Lebenszyklus-Methoden
- **Öffnen / Schließen / Checkpoint:**
  - `Contextra::open(path: impl AsRef<Path>) -> Result<Self>`
  - `Contextra::open_with_config(path: impl AsRef<Path>, config: ContextraConfig) -> Result<Self>`
  - *(Rückbau `F1.1`: `open_authorized` und `license_gate()` entfallen mit `D-31`)*
  - `Contextra::restore_checkpoint(&self, id: CheckpointId) -> Result<()>` *(SOLL `§6.5`: setzt `LsmStorage` auf `meta.tx_id` zurück und baut HNSW-, Text- und Graph-Indizes deterministisch neu auf)*
  - `Contextra::repair_on_open(&self) -> Result<()>` *(delegiert an `reconcile_intents`, `DEC-02`)*
  - `Contextra::shutdown(&self)`, `wait_shutdown(&self)`, `close(self) -> Result<()>`, `flush(&self) -> Result<()>`
- **Collections & Mandanten (`D-37`):**
  - `Contextra::collection(&self, name: &str) -> Result<Arc<Collection<...>>>` → delegiert exakt an `collection_for_tenant(name, TenantId::DEFAULT)` (`TenantId(0)`).
  - `Contextra::collection_for_tenant(&self, name: &str, tenant_id: TenantId) -> Result<Arc<Collection<...>>>`
  - `Contextra::collection_with_language(&self, name: &str, language: Language) -> Result<...>` / `collection_with_language_and_tenant(...)`
  - `Contextra::list_collections(&self) -> Result<Vec<String>>` / `list_collections_for_tenant(&self, tenant_id: TenantId) -> Result<Vec<String>>`
  - `Contextra::drop_collection(&self, name: &str, tenant_id: TenantId) -> Result<()>` / `drop_collection_with_erasure(&self, name: &str, tenant_id: TenantId) -> Result<EraseHandle>` *(SOLL `D-34` Rev. 6 / `D-06`: über `erase(EraseTarget::Collection)` + `Completed`-Sperre für Namenswiederverwendung)*
  - `Contextra::{erase, erase_status, erase_dry_run, register_erasure_layer, register_erasure_observer}` *(SOLL `D-34` Rev. 6 / `§5`: bleiben als schlanker Löschkern erhalten; `TextErasure`/`HnswErasure`/`GraphErasure` werden automatisch in `LayerRegistry` registriert)*
  - `Collection::compact(&self) -> Result<()>` *(SOLL `D-34` Rev. 6 / `§5`: erzwingt LSM-Major-Compaction, Text-Posting-Kompaktierung und HNSW-Compact-Save v3)*
- **CRUD, Graph & Transaktionen:**
  - `Collection::{insert, insert_typed, insert_with_ttl, insert_text_only, insert_many, upsert, upsert_text_only, upsert_many, update, delete}`
  - `Collection::{get, get_at_snapshot, get_doc_tx, scan, scan_prefix, put_kv, put_kv_if_absent, get_kv, link_memories, get_links}`
  - `Collection::{relate, relate_with_provenance, relate_bidirectional, relate_n_ary}` *(SOLL `§7.2.6`: `relate_bidirectional` in **einer** Tx; `relate_n_ary` persistiert `predicate`, ohne `as u32`-Truncation, mit Rollback-Guard)*
  - `Collection::begin_transaction(&self) -> Result<DbTransaction<S, V>>` → `DbTransaction::{record_keys*, stage_*, commit(self), rollback(self)}`
- **Suche (`§7.2`):**
  - `Collection::{search, search_with_filter, search_with_filter_expr, search_text, search_filtered}`
  - `Collection::{hybrid_search, hybrid_search_reranked, hybrid_search_with_weights, hybrid_search_with_strategy, hybrid_search_with_query, hybrid_search_with_query_at, hybrid_search_with_query_and_report_at}`
  - `Collection::query(&self) -> HybridQueryBuilder<'_, S, V>`

### 2.3 Verträge (Vor-/Nachbedingungen, Concurrency, Durability, Determinismus)
- **Fehlertyp (`R-6`):** `contextra_types::ContextraError` (`size_of <= 24` B). Typisierte Weitergabe von `DurabilityOutcomeUnknown` und `Poisoned` (SOLL `DEC-01`) statt opaker `Transaction(String)`.
- **Open & Migration (`D-37`, `§5.4`):** Beim Öffnen prüft `Contextra`, ob ungescopete Legacy-Keys ohne `t:`-Präfix vorliegen (`__col_idx:` oder Dokument-Keys), und migriert diese einmalig crash-sicher nach `t:0:`. Existiert `<data_dir>/erasure/`, wird es beim Start protokolliert (`tracing::info!`) und bei `compact()` entfernt.
- **Write & Commit (`DEC-01`, `DEC-04`, `DEC-08`):**
  - Embedding-Länge = `dimension` (1..=65536), NaN/Inf werden abgewiesen (`InvalidInput`).
  - Serialisierung pro `id` über `kv_locks` (16 Shards, `lock_many_sorted` aufsteigend); `DbTransaction` ist `!Clone`.
  - Nach `commit()` (SOLL `commit-v2`): genau **1** Store-Commit (Daten + `CommitIntent::Pending{format:2}`), danach cancel-sichere `finalize`-Ausführung. Nach `Ok` sind KV und Indizes für den Aufrufer konsistent.
- **Delete & Drop (`D-34`, `§5`):**
  - `delete(doc_id)` setzt innerhalb einer Tx Dokument-Tombstone, Term-Tombstones (`fw:{doc_id}`), entfernt `doc_id` aus `FilterIndex` und tombstoned Graph-Kanten; nach Commit markiert HNSW `deleted_nodes` + zeroized RAM-Vektor. Unsichtbar ab `seq > commit_seq`.
  - `drop_collection` ist synchron; parallele Zugriffe während Drop erhalten `ContextraError::NotFound`.
- **Query (`§7.2`):** `PinGuard` pinnt `seq = storage.last_seq_no()` vor Signalen; `FilterIndex` liefert `RoaringBitmap`; `Vector ∥ Text` laufen parallel; exakt 1× Hydration nach RRF; `supersedes` nutzt `seq` (nie `u64::MAX`).
- **Thread-Safety & Determinismus:** `Contextra` und `Collection` sind `Send + Sync` (statisch verifiziert in `WP-12`). Keine Reentrancy auf `kv_locks`. Zeit über `Clock`, Zufall über `Rng`, deterministische Maps (`BTreeMap`/`BTreeSet`).

### 2.4 Tatsächliche Workspace-Konsumenten
| Konsument | Status | Genutzt |
|---|---|---|
| `crates/contextra-db` | **Wird in `F3.1/F3.3` aufgelöst (`D-28`)** | Aktuell Re-Export-Shim (`prelude`, `advanced`, `engine`) |
| `crates/contextra` | **SOLL-Direktkonsument ab `F3.1/F3.3` (`D-28`)** | `Contextra`, `ContextraConfig`, `Collection`, `HybridQueryBuilder`, `Document`, `SearchResult`, `ProvenanceRecord`, `DurabilityMode`, `EmbeddingBackend`, `TextEmbeddingEngine` |
| `crates/contextra-bench` | **SOLL-Direktkonsument ab `F3.1/F3.3` (`D-28`)** | Engine- und End-to-End-RAG-Benchmarks |
| Eigene Tests (`crates/contextra-engine/tests/`) | Aktiv (`autotests = false`, max 4–8 Binaries, `R-9`) | Gesamte `pub`-Fläche |

## 3. Importe (Externe Abhängigkeiten)
Gemäß `docs/SPEC.md` §3.1 darf `contextra-engine` (Ring 3) ausschließlich abhängen von:
`contextra-checkpoint`, `contextra-graph`, `contextra-ports`, `contextra-rank`, `contextra-store`, `contextra-text`, `contextra-types`, `contextra-vector`.
*(Keine Abhängigkeit auf `contextra-crypto`, `contextra-sys`, `bincode` (`R-7`, entfernt 2026-12-05); `blake3`, `hmac`, `sha2`, `zeroize`, `thiserror` werden im Zuge `DEC-13` / `F1.1` bereinigt.)*

| Import | Wozu | Annahme dieses Crates |
|---|---|---|
| `contextra_ports::StorageEngine` | KV (`put/get/get_at_seq/delete/commit`), Scans mit `KvPair = (Bytes, Bytes)` (`S-05`), `last_seq_no`, `pin_checkpoint` | `commit(tx)` atomar/durabel nach `DurabilityMode`; `DurabilityOutcomeUnknown` typisiert; `scan_prefix` Snapshot-konsistent |
| `VectorIndex`, `TextIndex`, `GraphIndex` | Index-Ports (`insert/delete/commit(tx)`, `upsert_document`, `add_entity/add_edge`) | Idempotent bei Wiederholung mit derselben `data_tx` (`DEC-15`) |
| `TextEmbeddingEngine`, `Reranker`, `LlmTextGenerator` | Optionale Inferenz/Reranking/Extraction | `Send + Sync`, Fehler über `Result` |
| `Clock`, `Rng`, `MetricsSink`, `DriftStatusProvider` | Deterministische Systemports & Observability | `Clock` monoton, `MetricsSink` nicht-blockierend |
| `contextra_store::{LsmStorage, LsmConfig, SystemPressure, tenant_codec::TenantScopedStorage}` | Konkretes Storage-Backend & `t:{tenant}:`-Prefix-Codec | `TenantScopedStorage` präfixiert alle Keys deterministisch mit `t:{id}:` |
| `contextra_vector::{HnswIndex, HnswConfig}`, `contextra_text::{InvertedIndex, Language}`, `contextra_graph::{CsrGraph, HyperEdge, percolation}`, `contextra_checkpoint::InstanceOrphanRegistry`, `contextra_rank::IsotonicCalibrator`, `contextra_store::txn::{TxBuffer, SnapshotRegistry}` | Konkrete Indizes, Checkpoints, RRF/Kalibrierung, MVCC | Fallible Konstruktoren; 0 Panics (`R-1`) |
| `contextra_types::*` | `TxId`, `DocId`, `TenantId`, `EntityId`, `ContextraError`, `DurabilityMode`, `HybridQuery`, `MemoryType`, `FilterExpr` | `TenantId::DEFAULT == TenantId(0)`; `size_of::<ContextraError>() <= 24` |

## 4. Stabilitäts- & Breaking-Change-Regeln
- **Intern frei refaktorierbar:** `pub(crate)`/`pub(super)`-Helfer, `FilterIndex`-Interna, Lock-Sharding, `CommitRuntime`, `finalize`-Retry-Policy, Intent-Format-Interna (solange Migrationstest grün).
- **Bricht Upstream (`contextra`, `contextra-mcp`, `contextra-bench`):**
  - Änderungen an T1-Signaturen (`Contextra`, `Collection`, `HybridQueryBuilder`, `SearchResult`, `ContextraConfig`-Felder).
  - Änderungen an Persistenzformaten (`CommitIntent` JSON, Intent-Keys, `__meta:dimension`, `__col_idx:`, Export-Schema `1.0`) erfordern Migration + Fixture + Test (`AGENTS.md` Regel 3).
  - Entfernte Alt-APIs (`erasure/*`, `LicenseGate`, `open_authorized`, `experimental-diskann`) erfolgen gezielt in `F1.1`/`R0.3` gemäß `docs/SPEC.md` §11.
