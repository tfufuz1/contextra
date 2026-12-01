# API.md — `contextra-store` (externe Crate-Grenze)

> Stand: 2026-11-30 · Code-HEAD `a462065129a5` · Verifikation: **statische Lektüre + `rg`**. `cargo build/test/clippy` wurde **nicht** ausgeführt (kein `cargo` in der Erstellungsumgebung). Legende: **IST** = im Code gelesen, **SOLL** = Zielzustand laut `DEC-xx` (`SPEC.md` §1), **[H]** = Hypothese, messen/prüfen.
> Fakten leben hier (öffentliche Grenze) bzw. in `SPEC.md` (intern). Querverweise nur per ID/Pfad.

## 1. Verantwortung & Non-Goals
- Persistenter LSM-KV-Store (WAL mit HMAC-Kette → MemTable → SSTable V4 → Manifest → Compaction), Snapshot-Isolation/SSI über `contextra-mvcc`, implementiert `contextra_ports::StorageEngine` (`src/lsm/ops.rs`).
- Hostet den store-seitigen Erasure-Kernel (`StoreErasureKernel: ErasureKernel`) samt Gate, Journal, Ledger, Pending-Delete (`src/erasure/**`) und den Tenant-Schlüssel-Codec (`src/tenant_codec.rs`).
- Non-Goals: keine Vektor-/Text-/Graph-Indizes; keine Erasure-Orchestrierung/Sagas/Policy (liegt in `contextra-engine`); keine Bit-Rot-*Reparatur* (nur Erkennung via CRC/HMAC); kein HTTP/Netzwerk; kein `unsafe` (`#![forbid(unsafe_code)]`).

## 2. Konsumenten (IST, `rg`-verifiziert)
| Crate | Dep-Art | Genutzte Symbole (Pfad) |
|---|---|---|
| `contextra-engine` | `[dependencies]` | `LsmStorage` (`src/lib.rs:34`, `backends.rs:20`, `contextra_impl/*.rs`, `erasure/mod.rs:27`, `collection/mod.rs:46`), `LsmConfig` (`contextra_impl/lifecycle.rs:70`), `lsm::DurabilityMode` (re-exportiert `src/lib.rs:32`), `SystemPressure`/`PressureLevel` (`collection/mod.rs:298`, `collection/crud/internal.rs:63`), `io_budget::StoreIoBudget` (`erasure/budget.rs:9`), `tenant_codec::TenantScopedStorage` (`contextra_impl/collections.rs:22,60,275`, `lib.rs:380`), Feld `LsmStorage::snapshot_registry` (`erasure/mod.rs:121`); Methoden (Namens-Heuristik): `pressure_receiver`, `erasure_kernel`, `erasure_pending_delete_notify`, `set_metrics_sink`, `get_tracked`, `get_at_seq_tracked`, `close`, `shutdown`, `wait_shutdown`, `pin_checkpoint`, `put_if_absent`, `scan_bounded` |
| `contextra-db` | `[dependencies]` | `LsmConfig`, `LsmStorage` (`::new`), `PressureLevel`, `SystemPressure`, `CompactionConfig`, `lsm::{LsmConfig,LsmStorage}` (überwiegend in `tests/*.rs`) |
| `contextra-bench` | `[dependencies]` | `LsmConfig`, `LsmStorage` (`benches/competitive_kv.rs:6`) |
| `contextra-checkpoint`, `contextra` (Fassade), `contextra-testkit` | **keine** Dep auf Store | — (Aussage in altem `src/lib.rs`-Doc „genutzt von checkpoint/contextra" ist falsch → `DEC-13`) |

## 3. Public Surface
Tier: **A** = von Workspace-Crates genutzt → eingefroren (§5). **B** = Test-/Tooling-/Feature-Oberfläche, nicht für Produktionskonsumenten. **C** = versehentlich `pub`, Kandidat für Demotion (`DEC-03`). Alle Pfade relativ zu `crates/contextra-store/`. Kein Item hier ist `unsafe`.

### 3.1 `LsmStorage` — `src/lsm/engine.rs` (Tier A)
Re-Export: `contextra_store::LsmStorage`, `contextra_store::lsm::LsmStorage`.
Thread-Safety: `Send + Sync + 'static` (folgt aus `StorageEngine: Send + Sync + 'static`); Nutzung als `Arc<LsmStorage>`. `Drop` ruft nur `cancel_token.cancel()` auf — **kein Flush, kein Warten auf Tasks** (IST). Ein expliziter „closed"-Zustand existiert **nicht** (kein Feld in `struct LsmStorage`); Operationen nach `close()` sind ungeschützt (**SOLL `DEC-21`**: fail-closed).

| Signatur | Vor-/Nachbedingung, Fehler | Tier |
|---|---|---|
| `async fn new(config: LsmConfig) -> Result<Self>` (`lsm/recovery.rs:94`) | = `new_with_merge_operator_and_policy(config, None, RecoveryPolicy::Quarantine)`. Hält Verzeichnis-Lock (`util::DirLock`, `pub(crate)`) bis Drop. Open-Heal am WAL-Tail, Manifest-Replay, `StoreErasureKernel::open_early` **vor** WAL-Listing (WP-S6a, `tests/recovery_pending_delete_ordering.rs`). Fehler: `ContextraError::Storage`/`WalCorruption`/`Io`/`DurabilityConfig` | A |
| `async fn open(config: LsmConfig) -> Result<Self>` (`engine.rs:111`) | Alias zu `new_with_merge_operator(config, None)` → identisches Verhalten wie `new` | A |
| `async fn open_with_merge_operator(config, Arc<dyn MergeOperator>) -> Result<Self>` (`engine.rs:125`) · `new_with_merge_operator(config, Option<Arc<dyn MergeOperator>>)` (`recovery.rs:119`) | Merge-Operator wirkt nur in Compaction | B |
| `async fn new_with_recovery_policy(config, RecoveryPolicy)` · `open_with_recovery_policy(config, RecoveryPolicy)` (`recovery.rs:104,112`) | `RecoveryPolicy::{Quarantine(default),Fail,Adopt}` für Manifest-fremde SSTables | B |
| `async fn close(&self) -> Result<()>` (`engine.rs:175`) | `wait_shutdown()` dann `flush()`. Idempotenz/Reentranz **nicht** garantiert (IST: kein Zustandsflag) | A |
| `fn shutdown(&self)` · `async fn wait_shutdown(&self)` | `cancel_token.cancel()`; `wait_shutdown` wartet auf `task_tracker` (inkl. `spawn_tracked`-Tasks) | A |
| `fn spawn_tracked<F>(&self, F)` | `F: Future<Output=()> + Send + 'static` (Bound aus Signatur; Zeile 182) | B |
| `fn pressure_receiver(&self) -> watch::Receiver<SystemPressure>` | Klon des internen Empfängers | A |
| `fn erasure_kernel(&self) -> Arc<dyn ErasureKernel>` · `fn erasure_pending_delete_notify(&self) -> Arc<Notify>` · `fn erasure_boot_report(&self) -> BootReport` | Kernel lebt so lange wie `LsmStorage` | A |
| `async fn scan_bytes(&self, start: Bound<&[u8]>, end: Bound<&[u8]>, limit: Option<usize>) -> Result<Vec<(Bytes, Bytes)>>` | Zero-Copy-Bereichsscan (`WP-R1` / `DEC-35`); nutzt SSTable-Block-Index-Seek und gibt Locks vor SST-I/O frei | A |
| `fn register_observer(&self, Arc<dyn WalObserver>)` · `deregister_observer(&self, &Arc<dyn WalObserver>)` · `set_max_observer_latency(Duration)` · `max_observer_latency()` · `has_observers()` | Observer werden nach Commit benachrichtigt; Timeout-Überschreitung → Drop-Zähler + Circuit-Breaker, blockiert Commit nicht (`lsm/observer.rs`). Default-Latenz `DEFAULT_MAX_OBSERVER_LATENCY = 1 ms` | B |
| `fn metrics_sink()/set_metrics_sink()/with_metrics_sink()` · `fn clock()/set_clock()/with_clock()` | Ports `MetricsSink`, `Clock`; Setter nutzt `parking_lot::RwLock` (kein `.await`) | A (`set_metrics_sink`), B (Rest) |
| `fn set_ssi_validator()/with_ssi_validator()` | tauscht `Arc<dyn SsiValidator + Send + Sync>` | B |
| `async fn get_tracked(TxId,&[u8])` · `get_at_seq_tracked(..)` · `scan_prefix_tracked(..)` | SSI-Read-Tracking (eigene Inherent-Methoden, delegieren an `lsm/ops/read.rs`); zusätzlich Trait-Impl | A |
| `fn last_applied_seq() -> u64` · `fn health() -> StorageHealth` · `fn request_flush()` | `StorageHealth::{Healthy,FlushFailing,JournalPoisoned}` (`Serialize/Deserialize`) | B |
| `pub snapshot_registry: Arc<SnapshotRegistry>` (**pub Feld**) | von Engine direkt gelesen (`erasure/mod.rs:121`). **SOLL `DEC-20`**: zusätzlich `fn snapshot_registry(&self) -> &Arc<SnapshotRegistry>`; Feld bleibt bis Engine migriert | A |
| `pub ssi_validator: Arc<dyn SsiValidator+Send+Sync>` (**pub Feld**) | kein externer Nutzer (IST) → Tier C | C |
| `async fn force_flush()`, `maybe_compact() -> Result<bool>` (`lsm/flush.rs`) | externer Aufruf `compact` per Heuristik 1× gefunden (nicht zugeordnet) | B |
| `fn data_path() -> &Path` · `fn vfs() -> &Arc<dyn Vfs>` · `fn faults() -> &WalFaults` · `fn budget_tracking_drift_bytes() -> u64` · `const ROLLBACK_INLINE_THRESHOLD_ENTRIES: usize = 1` | Diagnose/Test | B |
| `async fn rollback_to_tx(&self, TxId)` (inherent, `recovery.rs:852`) · `has_pending_legacy_wal_migration[_path]` · `migrate_legacy_wal_keys` | nur sinnvoll mit Feature `legacy-wal-key` (Migration) | B |
| `fn next_seq_no_for_test()` (`engine.rs:353`) | **IST: ungated `pub`**. **SOLL `DEC-08`**: `#[cfg(any(test, feature="test-hooks"))]` | C |
| `sstables_for_test`, `block_cache_for_test`, `budget_for_test`, `manifest_for_test`, `maybe_compact_for_test` | IST: gated `any(test, feature="test-utils", feature="test-hooks")`. Hinweis: Feature `test-utils` ist **nicht** in `[features]` deklariert (nur in Workspace-`check-cfg`) | B |
| `point_lookup_metrics` (`lsm/scan.rs:47`), `cleanup_intent_locks_where`, `clear_intent_locks_for_tx`, `clear_intent_locks_above_tx` (`lsm/commit.rs`) | IST `pub` ohne Gate, kein externer Nutzer | C |

**`impl StorageEngine for LsmStorage`** (`src/lsm/ops.rs:12`): alle Trait-Methoden aus `contextra-ports/src/storage.rs` (`get, get_at_seq, *_tracked, put, put_if_absent, put_batch, delete, delete_many, delete_prefix, commit, rollback, rollback_to_tx, flush, stats, last_seq_no, last_tx_id, pin_checkpoint, unpin_checkpoint, scan_prefix, scan_prefix_bounded, scan_prefix_at, scan, scan_bounded`). Semantik:
- Schreiben ist **gepuffert** pro `TxId` (`TxBuffer`) bis `commit(tx)`; `commit` ist die einzige Durability-Barriere.
- Limits: Schlüssel 1..=`MAX_KEY_SIZE` Bytes (leer → `InvalidInput`), Wert ≤ `MAX_VALUE_SIZE`, `delete_many` ≤ `MAX_BATCH_SIZE`.
- `put_if_absent` liefert `Ok(false)` bei bereits gestagetem Insert oder fremdem Intent-Lock (nicht-blockierend, IST `write.rs:44ff`).
- Reservierte Präfixe (`memtable::RESERVED_PREFIXES`, Band-Prädikat `memtable::is_in_hash_band`: `B = [b"__", b"_\x60")`) beeinflussen nur die MemTable-Shard-Wahl (`INV-MT-SHARD-1`), **nicht** die Zulässigkeit.
- Backpressure: Schreibpfad ruft `apply_backpressure()`; Speicherbudget ≥ 95 % → `ContextraError::Storage("Memory budget exceeded (95%)")`.
- Durability je `DurabilityMode` (`lsm/config.rs`, `#[non_exhaustive]`): `Full` = WAL+HMAC-Kette+fsync-Gruppen-Commit; `WalNoHmac` = WAL ohne HMAC-Kette; `MemoryOnly` = keine Persistenzzusage. `validate_durability(integrity_chain_required, require_persistence)` lehnt `WalNoHmac`/`MemoryOnly` bei geforderter Integritätskette ab (`DurabilityConfigError::IncompatibleCombination` → `ContextraError::DurabilityConfig`).
- Crash-Garantie (IST, Tests `crash_kill_durability`, `recovery_*`): nach `Ok` von `commit` (Modus `Full`) ist der Commit nach Neustart sichtbar; ein WAL-Tail mit Torn-Write wird beim Öffnen abgeschnitten (Open-Heal). Nach irreversiblem Poison (`FsyncFailed|WriteFailed|TruncateFailed|HmacChainDiverged`, `wal/mod.rs:34`) sind weitere Appends fehlerhaft; **Ausgang eines fehlgeschlagenen Commits ist heute nur als `ContextraError::Storage(String)` erkennbar** (`DurabilityOutcomeUnknown` existiert weder in `contextra-store` noch in `contextra-types`; **SOLL `DEC-12`**, extern abhängig von Handoff H-1 in `STATUS.md`).
- Determinismus: Zeit ausschließlich über `Clock`-Port (`set_clock`), IDs über `IdGen`-Port, Schlüsselmaterial über `KeyMaterialSource`; MemTable/SSTable-Ordnung bytewise lexikographisch; Sichtbarkeit via `last_committed_tx`/`last_applied_seq` (`lsm/fence.rs::publish_visibility`/`load_snapshot_tx`).

### 3.2 `LsmConfig`, `DurabilityMode`, `RecoveryPolicy` — `src/lsm/config.rs` (Tier A bzw. B)
`#[derive(Clone, Serialize, Deserialize)] #[serde(default)] pub struct LsmConfig` — **kein `Debug`** (IST).
| Feld | Typ | Default | Bemerkung |
|---|---|---|---|
| `path` | `PathBuf` | `"contextra_data"` | Datenverzeichnis |
| `memtable_size_limit` | `usize` | 64 MiB | Rotation/Flush-Schwelle |
| `max_ram_mb` | `u64` | 2048 | speist `ResourceTracker` |
| `tx_timeout` | `Duration` | 60 s | `TxBuffer`-Timeout |
| `compaction` | `CompactionConfig` | `Default` | |
| `encryption_passphrase` | `Option<String>` | `None` | **IST: wird mit-serialisiert** → **SOLL `DEC-14`**: `#[serde(skip_serializing)]` + redigiertes `Debug` |
| `group_commit_window_micros` | `u64` | 500 | `0` = `single_commit_path` |
| `wal_flusher_window_micros` | `Option<u64>` | `Some(0)` | `None` = `WalFlusherConfig`-Default (100 µs) |
| `block_cache_shards` | `usize` | 64 | |
| `durability_mode` | `DurabilityMode` | `Full` | |
| `ssi_max_tracked_keys` | `usize` | 1 000 000 | |
| `vfs` | `Option<StoreIo>` (`#[serde(skip)]`) | `None` | Test-/Fault-Seam |
`DurabilityMode::validate_against_features(bool, FeatureRing)` ist `#[deprecated]` und hat keinen Workspace-Konsumenten außer `tests/durability_mode_feature_gate.rs` (**SOLL `DEC-19`**: entfernen). Konstanten `MAX_KEY_SIZE=65_535`, `MAX_VALUE_SIZE=134_217_728`, `MAX_BATCH_SIZE=10_000`, `MAX_INTERNAL_MERGE_ENTRIES_FACTOR=8`, `MAX_GROUP_COMMIT_BATCH_SIZE=1_000`, `MIN_ENTRIES_FOR_SSTABLE_REBUILD=8` (`lsm/mod.rs`).

### 3.3 Weitere Tier-A-Exporte
| Pfad | Signatur/Inhalt | Vertrag |
|---|---|---|
| `src/system_pressure.rs` | `enum PressureLevel{Normal,Elevated,Critical}` (`Copy,Eq`); `struct SystemPressure{wal_queue_depth:usize, scheduler_queue_depth:f32, blocking_util:f32, embedding_queue_depth:usize, pressure_level:PressureLevel}` (`Clone,PartialEq`); `SystemPressureMonitor::{new(Duration), new_with_clock(..), with_clock, compute_pressure(..), run(..), run_with_metrics_sink(..)}`; `trait SystemPressureSignal: Send+Sync`; Konstanten `WAL_QUEUE_CRITICAL_THRESHOLD=500`, `WAL_QUEUE_ELEVATED_THRESHOLD=100`, `SCHEDULER_QUEUE_CRITICAL=0.85`, `SCHEDULER_QUEUE_ELEVATED=0.60`, `BLOCKING_UTIL_*` | Publikation über `tokio::sync::watch`; Felder `f32` ∈ [0,1] |
| `src/io_budget.rs` | `struct StoreIoBudget` (`impl contextra_ports::erasure::IoBudget`), `new(..)`; `struct TokenBucket{new(max_bps, Arc<dyn Clock>), charge_step, charge_step_with_limit, on_sleep_complete[_with_limit], async charge}` | `charge`: kooperatives Warten via Clock; nicht `Sync` (`&mut self`) |
| `src/tenant_codec.rs` | `TenantKeyCodec{new(TenantId), encode_chunk_key(&CollectionId, DocId)->Vec<u8>, encode_graph_key(..), scan_prefix()->&[u8], collection_prefix(..), decode_tenant_id(&[u8])->Option<TenantId>, decode_chunk_key(&[u8])->Option<(TenantId,CollectionId,DocId)>}`; `trait StorageEngineHandle: Send+Sync+'static`; `TenantScopedStorage<S>{new(S, TenantId), tenant_id()}` mit `impl<S: StorageEngineHandle> StorageEngine` | Alle Schlüssel erhalten Tenant-Präfix (Format `t:<tenant>:…`, Beleg `erasure/filter.rs` Test); Decode verweigert zusätzliche Segmente (`None`). Isolation gilt nur für Zugriffe **durch** `TenantScopedStorage`; direkter `LsmStorage`-Zugriff ist unisoliert |
| `src/compaction/**` (Re-Export `lib.rs`) | `CompactionConfig`, `CompactionEngine`, `trait MergeOperator{fn merge(&self,&[u8],&[u8])->Result<Vec<u8>>}` (`Send+Sync`; Fail-Safe-Pflicht für Sandbox-Implementierungen, siehe Trait-Doc), `AdaptiveCompactionPlanner`/`CostBasedAdaptivePlanner`/`WorkloadMetrics*`/`CompactionStrategy`, `retention::retain_key_versions`, `TtlMetadata` (leerer Stub, „Option B") | `CompactionConfig` ist `Serialize/Deserialize` |

### 3.4 Tier B/C — Module und Re-Exports (Auszug, vollständig per `rg "^pub "`)
| Pfad | Items | Tier / Bemerkung |
|---|---|---|
| `src/wal/**` (`pub mod wal`) | `Wal` (`open*`, `append_batch`, `try_append_batch`, `replay*`, `truncate`, `lock_truncate()->TruncateGuard`, `rotate_and_seal`, `find_tx_offset`, `next_wal_seq`, `prepare_batch`, `poison_with_cause`, …), `WalConfig`, `WalEntry`, `WalOp`, `PreparedBatch`, `WalVersion`, `WalParseError`, `PoisonCause`(`#[non_exhaustive]`), `WalFlusherConfig`, `WalFaults/Action/TxMatch/Latch/FaultGuard`, `LegacyKeyStatus`, `migrate_legacy_key`, `ReplayProgressSink`, `MAX_WAL_SIZE=128 MiB`, `MAX_WAL_ENTRY_SIZE=64 MiB`, `DEFAULT_WAL_QUEUE_CAPACITY=1024`, `WAL_V2_HEADER=b"MFW2"`, `WAL_V3_HEADER=b"MFW3"`, **`pub use contextra_crypto::crypto::KeyManager`** | B. Persistenz-Interna; Test-/Tooling-Zugriff. Re-Export `KeyManager` macht `contextra-crypto` Teil der Public API (`DEC-03`: keine weiteren Dep-Re-Exports) |
| `src/memtable.rs` | `MemTable{new,put,get,get_at_seq,rollback,retain,size,is_empty,iter,iter_latest,scan_*_into[_matching],shard_for,shard_entry_counts,tx_range}`, `is_tombstone`, `is_valid_range_bounds`, `RESERVED_PREFIXES` | B. `TOMBSTONE_BIT == 1<<63` per `const _` Assertion (`memtable.rs:49`) |
| `src/sstable/**` | `SstableReader{open*,get,get_at,stream,iter,metadata,first_key,last_key,min/max_tx_id,file_path,file_id,lookup_metrics}`, `SstableBuilder{create*,with_*,set_*,add,finish}`, `BlockBuilder`, `SstableMetadata`, `SstableStream{next,next_entry}`, `BloomFilter`, `BlockCache{new,new_with_shards,get,insert,…}`, `BlockCacheBackend`, `SieveCacheBackend`, `LruBlockCacheBackend`, `QuickCacheBlockCacheBackend`(Feature), `create_block_cache[_with_shards]`, `BLOCK_CACHE_SHARDS=64`, `SSTABLE_MAGIC_MFSX=0x5853_464D`, `SSTABLE_MAGIC_LEGACY=0x4D46_5354` | B. Glob-Re-Exports (`pub use block_cache::*` …) → Tier C für nicht gelistete Items |
| `src/manifest/**` | `Manifest{open,append,append_batch,load,reconstruct_*,extract_high_water_mark,is_poisoned,path}`, `ManifestEntry`, `MANIFEST_HEADER_MAGIC=b"CMAN"`, `LEGACY_MANIFEST_HEADER_MAGIC=b"MFMN"`, `CURRENT_MANIFEST_VERSION=2`, `MAX_MANIFEST_ENTRY_SIZE=1 MiB`, `DEFAULT_ROLLOVER_THRESHOLD_BYTES=64 KiB` | B |
| `src/lsm/{observer,fence,group_commit,…}` | `WalObserver`, `AsyncObserverAdapter`, `ObserverRegistry`, `CommittedBatch`, `CommitContext`, `WalEntryRef`, `WriteOrigin{UserWrite}`, `FlushPurgeFence`, `publish_visibility`, `load_snapshot_tx`, `lock_order::RANK_*` | B (`lock_order::RANK_*` ist Doku-Registry, `DEC-01`) |
| `src/io_seam.rs` | `RealFs`(impl `Vfs`), `RealFsFile`, `StoreIo{new(Arc<dyn Vfs>), open, read, read_at, write_atomic, rename, remove_file, sync_file, sync_parent_dir, sync_dir, …}` | B (Test-Seam; `LsmConfig.vfs`) |
| `src/fsync.rs`, `src/key_source.rs` | `sync_file`, `sync_parent_dir`, `fsync_parent_dir`; `KeyMaterialSource`(`Send+Sync+Debug`), `OsKeyMaterialSource`(OS-CSPRNG, fail-closed), `StaticKeyMaterialSource` | B |
| `src/erasure/mod.rs` (Re-Export `BootReport`, `StoreErasureConfig`, `StoreErasureKernel`) | `StoreErasureConfig::for_data_dir`, `StoreErasureKernel::{pending_delete_notify, pending_delete_remaining, register_collapse, …}`, `impl ErasureKernel` | B; Untermodule `pub(crate)` |
| `src/scanner/**` | `StoreInspector`, `ResidualInspectionReport`, `MemtableScanner`, `SstableScanner`, `WalScanner`, `ScannerRuntime`, `lsm_scanners[_with_handle|_with_runtime]` | B; **IST ungated** (Feature `inspect` hat 0 `cfg`-Treffer). **SOLL `DEC-05`**: hinter `inspect` |
| `src/engine/memory_only.rs` | `InMemoryStorageEngine` (`impl StorageEngine`), Feature `memory-only-storage` | B (Test-Double) |
| `src/util.rs` | `RecordSealer`, `RecordAuthenticator`, `SealedEnvelope` (Re-Export `lib.rs:90`) | C: Namensdublette zu `contextra_ports::RecordSealer`, kein Workspace-Nutzer → **SOLL `DEC-07`** entfernen |
| `src/kv/mod.rs` | `KvSegment`, `KvSegmentStore` | **nicht im Modulbaum** (`lib.rs` ohne `mod kv`) → kein Export; **SOLL `DEC-06`** Datei löschen |
| `src/loom_api.rs` | `GateModel` | nur `cfg(loom)` |

### 3.5 Feature-Flags (`Cargo.toml [features]`, IST)
| Feature | Wirkung (IST, `rg cfg`-Treffer src/tests) | Abhängig |
|---|---|---|
| `default = []` | minimal | — |
| `test-hooks` | 10/7 | — |
| `fault-injection` | 35/19; `WalFaults` instanzgebunden | — |
| `inspect` | **0/0 — wirkungslos** (`DEC-05`) | — |
| `memory-only-storage` | 1/0 → `engine::memory_only` | — |
| `block-cache-v2` | 7/0 → `QuickCacheBlockCacheBackend` | `dep:quick_cache` |
| `docid-128` | 5/1 → `lsm/validate.rs::derive_doc_id` (blake3 → 128 Bit) | `contextra-types/docid-128` |
| `encryption-at-rest` | 13/0, ausschließlich in `#[cfg(test)]`-Modulen (z. B. `wal/tests.rs`, `wal/hmac.rs:447`) | — |
| `legacy-wal-key` | 9/0; aktiviert Legacy-Integritätsschlüssel + Migration (`wal/hmac.rs`) | — |
Feature-Kombinationen sind **nicht als Matrix verifiziert** (`DEC-17`). `tests/failed_commit_seq_gap_restart.rs` ist auf `WalFaults` (`DEC-09`) migriert und kompiliert mit `fault-injection,inspect,legacy-wal-key,test-hooks` fehlerfrei (WP-2B Stufe 1).

### 3.6 Fehler
Ausschließlich `contextra_types::ContextraError` / `Result` (aus `contextra-types`). Häufigste Varianten im Crate (Zählung `rg`): `Storage`(415), `Serialization`(114), `Io`(43), `wal_corruption`/`WalCorruption`(45), `ParseError`(24), `InvalidInput`(37), `NotFound`(13), `Internal`(6), `ChecksumMismatch`, `MemoryBudgetExceeded`(4), `LimitExceeded`(3), `DurabilityConfig`. Store-eigene Fehler: `DurabilityConfigError` (`thiserror`, `From` → `ContextraError::DurabilityConfig`), `WalParseError`. Erasure-Pfade nutzen `contextra_types::ErasureError`. **Kein Panic im Produktionspfad**: Lints `unwrap_used|expect_used|panic|todo|unimplemented|unreachable|indexing_slicing = deny` (Crate-`#![deny]`, `cfg(test)` ausgenommen).

## 4. Importe (externe Abhängigkeiten und getroffene Annahmen)
| Quelle | Symbole (Nutzung) | Annahme des Stores |
|---|---|---|
| `contextra-types` (68 Dateien) | `ContextraError`, `Result`, `TxId`, `Seq`, `TenantId`, `CollectionId`, `DocId`, `ErasureId`, `ErasurePolicy`, `ErasureReason`, `ErasureError`, `TargetKind`, `Guarantee`, `Timestamp`, `RequestContext`, `TOMBSTONE_BIT` | `TOMBSTONE_BIT == 1<<63` (Compile-Assertion `memtable.rs:49`); `TxId::new(u64)`; `DocId` 64 Bit, 128 Bit mit `docid-128` |
| `contextra-ports` (47 Dateien) | `StorageEngine`, `StorageStats`, `BoxFuture`, `Vfs`, `VfsFile`, `VfsOpenOptions`, `Clock`, `SystemClock`, `MetricsSink`, `InMemoryMetricsSink`, `IdGen`, `ResourceTracker`, `ResourceBudget`, `ErasureKernel`; `gate::{ReadGate,GateDecision,RangeGate,DiscardRule}`; `scanner::{LayerScanner,ScanSession,WitnessLayer,LayerWitness,ScanTarget,ScanTechnique}`; `erasure::{KeyPattern,KeyScope,Verdict,DocScope,ResolvedScope,IoBudget,IoClass,PressureHint}`; `ledger::{LedgerAnchor,LedgerDraft,LedgerSink}`; `license::FeatureRing` (nur deprecated `validate_against_features`) | Port-Futures sind `BoxFuture` (`Send`); `Vfs` liefert fsync-Semantik für `sync_file/sync_dir`; `Clock` monoton genug für TokenBucket |
| `contextra-mvcc` (9) | `SnapshotRegistry`, `TxBuffer<(Vec<u8>,Vec<u8>)>`, `IndexOp`, `SsiValidator`, `SequenceLogSsiValidator`, `tx_buffer::STAGING_ENTRY_OVERHEAD_BYTES` | Registry liefert pinned Snapshots für Compaction-Retention; `SsiValidator::validate(tx, &ReadSet)` ist synchron und wird unter `commit_mutex` aufgerufen → muss kurz und nicht blockierend sein |
| `contextra-crypto` (9) | `wal_crypto::{WalHmac,IntegrityVerifier,WalEntrySnapshot}`, `crypto::KeyManager`, `ledger_mac`, `hkdf_expand` | HMAC-SHA256 32 Byte (`[u8;32]`-Kette); `KeyManager` thread-safe (`Arc`) |
| `contextra-sys` (5) | `available_space`, `set_restrictive_file_acl`, `mmap_readonly` (WAL-Replay), `verify_file_acl_owner_only` (Test) | `mmap_readonly` liefert unveränderliche Abbildung; Aufrufer garantiert, dass die Datei währenddessen nicht verkürzt wird |
| Workspace dev | `contextra-testkit` (`CrashVfs`, `CrashPolicy`, `CrashSeed`, `ManualClock`) | — |
| Dritt-Crates | `tokio` (sync, `spawn`, `watch`, `Notify`), `tokio-util` (`CancellationToken`, `TaskTracker`), `parking_lot`, `bytes`, `blake3`, `crc32fast` (Manifest-Frames), `ahash`, `lru`, `quick_cache`(opt), `thiserror`, `serde`, `rand` (`OsRng` in `key_source.rs`), `loom` (`cfg(loom)`); dev: `proptest`, `redb` (Differential-Test), `criterion`, `libc`, `futures`, `tempfile` | Lockfile (`Cargo.lock`) bindend (`--locked`) |
| **Deklariert, ungenutzt (IST `rg`)** | `uuid` (0 Treffer in `src/`), `memmap2` (kein direkter Treffer; Zugriff läuft über `contextra_sys::mmap_readonly`) | → `DEC-02`: aus `Cargo.toml` entfernen (Gate: `cargo check`, `cargo machete`/`udeps` — nicht ausgeführt) |
| **Manifest-Obergrenze** | `capabilities.fragment.toml`/`capabilities.toml`: `contextra-crypto, -mvcc, -ports, -sync, -sys, -types`. `contextra-sync` wird **nicht** importiert (0 Treffer) | `DEC-02` |

## 5. Stabilitäts- & Breaking-Change-Regeln
**Bricht Upstream-Crates (Engine/DB/Bench) — nur mit gleichzeitigem Update + `cargo check --workspace --locked`:**
1. Signatur/Semantik aller **Tier-A**-Symbole aus §3.1–§3.3 (inkl. `LsmConfig`-Felder + Defaults, `DurabilityMode`-Varianten, `snapshot_registry`).
2. `impl StorageEngine for LsmStorage`/`TenantScopedStorage` (Verhalten bei Limits, Fehlerklassen, SSI-Tracking).
3. Persistenzformate (`DEC-04`): WAL `MFW3` (liest `MFW2`), SSTable V4 (Magic `MFSX`, liest Legacy `MFST` und Formate <4), Manifest `CMAN` v2 (liest `MFMN`), Schlüssel-/Tenant-Präfixformat `t:<tenant>:…`, reservierte Präfixe. Änderung = Migration + Fixture + Kompatibilitätstest.
4. Neue Re-Exports fremder Crate-Typen (siehe `KeyManager`) und neue interne Abhängigkeit (Manifest + `docs/SPEC.md` §3.1 + Anhang A).
5. Feature-Semantik (`docid-128` ändert `DocId`-Breite und Schlüsselableitung).

**Frei refaktorierbar:** alles `pub(crate)`/`pub(super)`/private; Tier-C-Items (nach `DEC-03` Demotion); Modulaufteilung unterhalb von `src/lsm`, `src/wal`, `src/sstable`, `src/compaction`, `src/erasure` solange Re-Exports aus `lib.rs` stabil bleiben; Lock-Implementierung (`DEC-01`), sofern Rangordnung und `.await`-Regeln gelten; interne Cache-Backends hinter `BlockCache`.

**Prozess:** Jede Änderung an §3/§4/§5 → Pflicht-Update dieser Datei im selben PR (`AGENTS.md` §3).
