# SPEC.md — `contextra-engine` (intern)

> Stand: 2026-12-01 · Normbasis: `docs/SPEC.md` (MSA v3.1) · Ring 3 / Klasse C · `#![forbid(unsafe_code)]`.
> `IST` = Code am HEAD · `SOLL` = Zielzustand laut MSA v3.1 & `DEC-xx`. Extern: `API.md` · Pläne: `PLAN.md` · Live: `STATUS.md`.

## 1. Architektur-Entscheidungen (`DEC-xx`)

- **DEC-01 (Ein durabler Commitpunkt, nur Vorwärts nach Commitpunkt):** Daten-Writes und `CommitIntent::Pending{format:2, ops, data_tx}` landen in **derselben** Store-Tx `self.tx_id` (1 WAL-Batch, 1 `fsync`). Nach Commitpunkt nur idempotente Vorwärts-Finalisierung (`finalize`), **nie** `Compensate*`-Pre-Image-Writes oder Index-Deletes im Fehlerpfad (`INV-E1`, `INV-E2`). Bei `DurabilityOutcomeUnknown`: `Degraded`, kein Abort (`INV-E3`). Temporär hinter `commit-v2` bis Gates grün.
- **DEC-02 (Eine fail-closed Recovery-Funktion):** Genau eine Funktion `transaction::recovery::reconcile_intents`. Alt-Pfade (`recover_pending_intents`, `repair_on_open_internal`, `recover_pending_transaction_intents`) entfallen/delegieren. Jeder Lese-/Parse-/Schreibfehler liefert `Err` (`INV-E5`); kein `unwrap_or(None)` oder `Err(_)=>continue`.
- **DEC-03 (Legacy-Intents format 0):** `format == 0 && stages_completed == 0` → `Failed{reason:"legacy-ambiguous"}` + `Collection::repair` (Rebuild aus KV-Wahrheit). `stages_completed >= 1` → Rebuild.
- **DEC-04 (Cancel-sichere, detached Finalisierung):** `finalize(ctx)` läuft via `TaskTracker::spawn` (`CommitRuntime`, Semaphore Default 64); Aufrufer `await`et nur `JoinHandle`. Bis zu 3 Retries (50/100/150 ms), danach `Degraded` (Metrik), Intent bleibt `Pending` für Open-Recovery (`INV-E6`).
- **DEC-05 (Zentrale Id-Vergabe über `TxAllocator`):** `pub(crate) struct TxAllocator(Arc<AtomicU64>)` in `src/tx_alloc.rs` mit CAS-`alloc() -> Result<TxId>` (erhöht Zähler bei `MAX_COLLECTION_SEQUENCE`-Überschreitung nicht). Ersetzt alle rohen `next_tx.fetch_add` (`INV-E8`).
- **DEC-06 (Staging ohne Poisoning):** Alle Staging-Felder in `DbTransaction` nutzen `parking_lot::Mutex`; nie über `.await` gehalten (`INV-E9`).
- **DEC-07 (Hyperedges durch Finalisierung):** `stage_hyperedge` wird erst in `finalize` idempotent per `HyperEdgeId` angewendet (`INV-E7`).
- **DEC-08 (Sichtbarkeitsmodell A):** KV-Daten sind ab Store-Commit sichtbar; Suchindizes für den Aufrufer nach Rückkehr von `commit()` konsistent (für andere Leser begrenztes Finalisierungsfenster).
- **DEC-09 / `D-34` Rev. 6 (Schlanker Löschkern & ehrliche Löschung, `R0.3a`):** `src/erasure/*` und `erasure_worker.rs` bleiben erhalten (`Notify`-getrieben, 0 Idle-CPU); `LicenseGate`, `deletion_proof_active`, `ErasureProfile::Regulated` und `CheckpointTaintPolicy` entfallen. In `R0.3a` werden `TextErasure`, `HnswErasure` und `GraphErasure` beim Collection-Open in `LayerRegistry` verdrahtet (`§5`).
  1. `delete` = Retire (Tombstone in LSM/Text/`FilterIndex`/Graph + HNSW-`zeroize`).
  2. `erase(target, opts)` = G1 (`StoreGate` + RAM-Masking) + G3 (`erasure_worker` über alle registrierten Layer + `StoreErasureKernel::purge_store`).
  3. `drop_collection` = `drop_collection_with_erasure` (`D-06`, Namenswiederverwendung erst nach `Completed`).
  4. Explizites `compact()`: LSM-Major-Compaction + Text-Posting-Kompaktierung + HNSW-Compact-Save v3.
  1. Atomares `delete(doc_id)`: liest `fw:{doc_id}`, setzt Doc- + Term-Tombstones, löscht `fw:{doc_id}`, entfernt `doc_id` aus `FilterIndex`, tombstoned Graph-Kanten → `storage.commit(tx)`, danach HNSW `deleted_nodes` + `zeroize` RAM-Vektor.
  2. Synchrones `drop_collection(name, tenant_id)`: trägt `(tenant_id, name)` in `dropping_collections: Mutex<BTreeSet<(TenantId, String)>>` ein (parallele Zugriffe erhalten `NotFound`), entfernt Handle aus `collections`, löscht in einer Tx alle Präfixe (`{col}:`, `__txt:{col}:`, `__graph:{col}:`, `__rel:{col}:`, `__col_idx:\x00{col}`), droppt RAM-Strukturen, löscht `hnsw_{tenant}_{col}.idx` via `Vfs::remove_file` + `sync_dir` (Windows `DirSyncUnavailable` toleriert), entfernt Guard per `Drop`.
  3. Explizites `compact()`: LSM-Major-Compaction + Text-Posting-Kompaktierung + HNSW-Compact-Save v3; entfernt Alt-`<data_dir>/erasure/` falls vorhanden.
- **DEC-10 / D-37 (Einheitlicher Mandanten-Keyspace & Tenant-Recovery):** `TenantId::DEFAULT = TenantId(0)`. `collection(name)` delegiert an `collection_for_tenant(name, TenantId::DEFAULT)`. **Eine** Registry `collections: RwLock<BTreeMap<(TenantId, String), Arc<Collection<...>>>>` (`TenantCollectionMap` entfällt). Beim Öffnen einmalige crash-sichere Migration ungescopeter Legacy-Keys nach `t:0:`. `reconcile_intents` scannt alle `t:<id>:`-Namespaces.
- **DEC-11 (Feste Open-Reihenfolge):** `LsmStorage::new` → `TxAllocator::new(last_tx_id + 1)` → Legacy-Key-Migration (`t:0:`) + Alt-`erasure/`-Log → Collections laden → `reconcile_intents` (Marker erst nach Index-Repair auf `Committed`) → Worker starten.
- **DEC-12 (Public-Surface-Stufen):** T1 (`Contextra`, `Collection`, `HybridQueryBuilder`, `SearchResult`), T2 (`pub mod`-Expertenpfade, `Backends`, Worker), T3 (`#[doc(hidden)]`).
- **DEC-13 (Manifest- & Code-Hygiene):** Ungenutzte Deps (`bincode`, `blake3`, `hmac`, `sha2`, `zeroize`, `thiserror`), totes Feature `edge-reinforcement-learning`, `experimental-diskann` (`D-33`) sowie `capabilities.toml`-Drift („Compute Pool“) bereinigen. `auto-extraction-opt-out` an `contextra-types/auto-extraction-opt-out` durchleiten.
- **DEC-14 (Kanonische Lock-Hierarchie):** L0 `Contextra::collections` (`tokio::sync::RwLock`, vor Collection-Bau freigeben) < L1 `Collection::consolidation_guard` (`tokio::sync::Mutex`) < L2 `Collection::kv_locks` (16 Shards, `lock_many_sorted`) < L3 `parking_lot`-Blätter (`dropping_collections`, `embedder`, `config`, `clock`, `metrics`, `filter_index`, `auto_extraction_state`, Staging) — L3 **nie** über `.await`.
- **DEC-15 (Index-Port-Idempotenz):** `VectorIndex`, `TextIndex`, `GraphIndex` müssen bei Doppelanwendung mit gleicher `data_tx` identischen Zustand liefern.
- **DEC-16 (Ein Expiry-Worker je Collection):** Genau 1 `start_expiry_cleanup_worker` pro `(TenantId, Name)`, registriert mit Kind-`CancellationToken` im `TaskTracker`.
- **DEC-17 / D-35 (Hybrid-Search-Hot-Path & `FilterIndex`):**
  - Vor Signalen: `seq = storage.last_seq_no().await?` + `PinGuard` (`pin_checkpoint(seq)`).
  - `FilterIndex` (`BTreeMap<(Box<str>, ScalarValue), RoaringBitmap>` + `memory_types: BTreeMap<MemoryType, RoaringBitmap>`, kompakte `u32`-Slot-IDs) synchron bei Insert/Update/Delete gepflegt → **0 Full-Collection-LSM-Scans** und **keine** doppelte Post-RRF-Filterung.
  - Parallele Signale `tokio::join!(vector_search_at(seq, allowed_bitmap), text_search_at(seq, allowed_bitmap))`; Graph-Anchors komplett (`&[EntityId]`, Fix `builder_exec.rs:111`); `query.on_signal_failure` strikt beachtet.
  - Gewichtetes RRF (`k_rrf = 60.0`, `w_vec = 1.0`, `w_text = 0.65`, `w_graph = 0.35`).
  - Exakt **1× Hydration** nach RRF via `storage.get_at_seq(doc_key, seq)`.
  - Snapshot-treues `supersedes` auf Basis der geladenen Link-Metadaten unter `seq` (nie `u64::MAX`).
  - `AutoExtractionState` direkt auf `Collection` (keine globale `AUTO_EXTRACTION_REGISTRY`); `relate_bidirectional` in 1 Tx; `relate_n_ary` mit `predicate`-Persistenz, ohne `as u32`-Truncation, mit Rollback-Guard.
- **DEC-18 (`S-07` Checkpoint-Restore):** `Contextra::restore_checkpoint(id)` setzt `LsmStorage` auf `meta.tx_id` zurück und baut HNSW-, Text- und Graph-Indizes deterministisch vor Freigabe der Lesepfade neu auf.

## 2. Modul- & Abhängigkeitsgraph

Layer-Regel (Ring 3): `lib.rs` → `contextra_impl` → `collection` / `background_workers` → `transaction` → Ports (`contextra-ports`, `contextra-store`, `contextra-vector`, `contextra-text`, `contextra-graph`, `contextra-rank`, `contextra-checkpoint`, `contextra-mvcc`). **Rückwärtskanten verboten.**

| Modul (`src/…`) | Verantwortung | Interne Imports | Interne Exporte | Verboten |
|---|---|---|---|---|
| `lib.rs` | Facade `Contextra`, `ContextraConfig`, Re-Exports | alle | `pub` (`API.md`) | Geschäftslogik |
| `contextra_impl/{lifecycle,collections,crud,diagnostics,wiring}.rs` | Open/Migration/Close, `collections`-Registry, `dropping_collections`, `drop_collection`, `restore_checkpoint` | `collection`, `transaction::recovery`, `background_workers`, `tx_alloc` | – | Direkter Zugriff auf `DbTransaction`-Interna |
| `collection/mod.rs` | `Collection<S,V>`, `FilterIndex`, `AutoExtractionState`, `namespaced_key` | `kv_lock`, `tx`, `filter` | `pub(super)` Felder | Aufruf von `contextra_impl` |
| `collection/crud/*` | Insert/Update/Delete/Read/KV/Links/AutoExtraction | `collection::{kv_lock,tx}`, `transaction::DbTransaction` | `*_op` | Eigenes `storage.commit` außerhalb Tx |
| `collection/search/*`, `query_builder/*` | `PinGuard`, `FilterIndex`-Auswertung, `Vector ∥ Text`, RRF, 1× Hydration, `supersedes` | `fusion`, `filter`, `temporal_filter` | – | Schreibzugriffe, `u64::MAX`-Reads |
| `collection/maintenance.rs` | `repair`, `compact`, Expiry, Decay, Community, Percolation | `transaction::recovery` | `pub(crate)` | Eigene Intent-Logik; No-Op-`drop_collection` |
| `collection/kv_lock.rs` | `KvKeyLocks` (16 Shards, feste Seeds `INV-HASHER-SEEDS`) | – | `pub(crate)` | `RandomState` ohne feste Seeds |
| `collection/tx.rs` | `begin_transaction`, `allocate_tx` | `tx_alloc`, `transaction` | – | Rohes `fetch_add` |
| `transaction/*` | `DbTransaction`, `CommitIntent`, `recovery`, `finalize`, `commit`, `rollback` | `collection::Collection`, `tx_alloc` | `pub` / `pub(crate)` | `contextra_impl`, `Compensate*` (SOLL entfernt) |
| `tx_alloc.rs` *(SOLL)* | `TxAllocator`, `CommitRuntime` | – | `pub(crate)` | – |
| `background_workers/*` | Expiry-/Orphan-/Decay-/Hyperedge-Worker, `erasure_worker` | `collection` | `pub fn start_*`, `erasure_worker_loop` | Expiry-Tasks ohne `CancellationToken`; `erasure_worker` rein `Notify`-getrieben (0 Idle-CPU) |
| `filter.rs`, `fusion.rs`, `temporal_filter.rs`, `export.rs`, `import.rs`, `decay_controller.rs`, `metrics_names.rs`, `orchestration/`, `adapters/`, `backends.rs`, `chunker/` | Filter/RRF/Decay/Export/Import/Orchestrierung | max. `collection` | `pub` | Import von `contextra_impl`, `transaction` |

*(Hinweis `R0.3a`: `src/erasure/*` und `src/background_workers/erasure_worker.rs` bleiben erhalten; nur `ErasureConfig.profile` und `LicenseGate`-Verdrahtung entfallen.)*

## 3. Daten-Ownership & Zustandsmaschinen

### 3.1 Ownership
- `Contextra.storage: Arc<LsmStorage>` → per `Arc`-Clone an jede `Collection` (immer über `TenantScopedStorage` unter `t:{tenant_id}:`, `D-37`).
- `Contextra.next_tx: TxAllocator` → eine globale Sequenz für alle Tenants/Collections.
- `Contextra.collections: tokio::sync::RwLock<BTreeMap<(TenantId, String), Arc<Collection<...>>>>` → einzige Registry (`D-37`).
- `Contextra.dropping_collections: parking_lot::Mutex<BTreeSet<(TenantId, String)>>` → sperrt Namen während synchronem `drop_collection` (`D-34`).
- `Collection.filter_index: parking_lot::RwLock<FilterIndex>` & `Collection.auto_extraction_state: parking_lot::RwLock<AutoExtractionState>` → direkt auf `Collection`.
- `DbTransaction`: `!Clone`, verbraucht durch `commit(self)` oder `rollback(self)`.

### 3.2 Commit-Zustandsmaschine (SOLL `commit-v2`, `DEC-01`/`DEC-04`)
```text
Staging ──fallibel, nicht durabel──► Prepared
Prepared ──(Store-Tx: Daten + Intent Pending{v2})──► Committed*   (INV-E1)
Committed* ──finalize (detached, idempotent, ≤3 Retries)──► Applied ──lazy──► Intent Committed
Committed* ──Finalize-Fehler──► Degraded (Intent bleibt Pending; Open-Recovery holt nach)
Prepared ──Fehler vor Commitpunkt──► RolledBack (nur Staging verworfen)
Store: DurabilityOutcomeUnknown ──► Degraded (kein Abort, kein Compensate, INV-E3)
```

### 3.3 Intent-Format (`src/transaction/intent.rs`)
Additiv (`#[serde(default)]`): `CommitIntent::Pending { doc_ids, has_text, has_graph, stages_completed, ops: Vec<(DocId, DocOp)>, data_tx: Option<TxId>, format: u8 }`.
Intent-Keys: `namespaced_key(&tx_id.to_le_bytes(), 3)` (`__col:{name}:\x00\x03{tx}` bzw. `__tx_intent:{tx}`).

## 4. Concurrency-, Lock- & Durability-Modell
- **Lock-Hierarchie (`DEC-14`):** `L0 collections (tokio::sync::RwLock)` < `L1 consolidation_guard (tokio::sync::Mutex)` < `L2 kv_locks (16 Shards, lock_many_sorted)` < `L3 parking_lot-Blätter (dropping_collections, filter_index, auto_extraction_state, embedder, config, clock, metrics, Staging)`. L3 **niemals** über `.await` (`await_holding_lock = deny`).
- **Atomics:** `TxAllocator` mit CAS (`AcqRel`/`Acquire`); `DbTransaction.committed` mit `Release`/`Acquire`; Metrik-/Trigger-Zähler mit `Relaxed`.
- **Durability:** WAL/SSTable/`fsync` ausschließlich in `contextra-store`. Engine erzwingt 1 Store-Commit pro User-Tx (SOLL), reicht `DurabilityMode` durch und garantiert Recovery-Konsistenz via `reconcile_intents`.
- **Mandanten-Isolation:** Einheitlicher Keyspace `t:{tenant_id}:` (`TenantId::DEFAULT = 0`), `TenantPolicy::Required` verbietet ungescopete Convenience-Aufrufe.

## 5. Interne Schnittstellentabelle
| Komponente | Datei | Signatur | Invarianten | Aufrufer |
|---|---|---|---|---|
| Id-Vergabe | `tx_alloc.rs` *(SOLL)* | `TxAllocator::alloc(&self) -> Result<TxId>` | `INV-E8`, kein Increment bei Erschöpfung | `collection/tx.rs`, `lifecycle.rs` |
| Tx-Beginn | `collection/tx.rs` | `begin_transaction(&self) -> Result<DbTransaction<S,V>>` | TxId aus `TxAllocator` | `crud/*`, `relate.rs`, `maintenance.rs` |
| Staging | `transaction/db_transaction.rs` | `record_doc_op`, `take_staging`, `stage_*` | `parking_lot::Mutex`, kein `.await` (`DEC-06`) | `crud/*`, `relate.rs` |
| Commit | `transaction/db_transaction_commit.rs` | `DbTransaction::commit(self) -> Result<()>` | `INV-E1..E4`, `DEC-01` | `crud/*`, `relate.rs` |
| Finalisierung | `transaction/finalize.rs` *(SOLL)* | `finalize_commit(...) -> Result<()>` | `INV-E6`, `INV-E7`, max 3 Retries | `db_transaction_commit.rs` |
| Recovery | `transaction/recovery.rs` *(SOLL)* | `reconcile_intents(&self) -> Result<usize>` | `INV-E5` fail-closed, alle Tenants (`DEC-10`) | `lifecycle.rs`, `collections.rs`, `maintenance.rs` |
| Filter-Index | `collection/mod.rs` / `filter.rs` | `FilterIndex::{insert, remove, eval}` | Synchron zu Tx-Commit, `RoaringBitmap` | `crud/*`, `search/hybrid/*` |
| Snapshot-Pin | `collection/search/checkpoint.rs` | `CheckpointPinGuard::new_at_latest` | Hält `seq` über gesamte Query (`§7.2`) | `search/hybrid/query.rs` |
