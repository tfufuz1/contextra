# `contextra-store` — External Interface Specification (`API.md`)

> **Scope:** Crate-boundary contract of `contextra-store` (Ring 1, Class B Storage Bundle).
> **Norm:** `docs/SPEC.md` §2, `capabilities.toml`. Safety invariant: `#![forbid(unsafe_code)]`, `#![deny(dead_code, clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::todo, clippy::unimplemented, clippy::unreachable, clippy::indexing_slicing)]`.

---

## 1. Outgoing Dependencies (Imports from Workspace Crates)

`Cargo.toml` and `capabilities.fragment.toml` allow: `contextra-types`, `contextra-ports`, `contextra-mvcc`, `contextra-crypto`, `contextra-sys`.
*(Note: `contextra-sync` is NOT in `Cargo.toml` or `capabilities.fragment.toml` and is NOT imported anywhere.)*

### 1.1 `contextra-types`
- **Errors & Results:** `Result<T>`, `ContextraError` (`Storage`, `NotFound`, `Internal`, `InvalidInput`, `invalid_input()`, `DurabilityConfig`, `MemoryBudgetExceeded`, `Sandbox`, `Io`, `Erased`), `ErasureError`, `LayerErrorKind`.
- **Identifiers & Primitives:** `TxId` (`new`, `INTERNAL_BASE`), `DocId`, `CollectionId`, `TenantId` (`new`), `ErasureId`, `Seq`, `Timestamp`, `TOMBSTONE_BIT`, `RequestContext` (`new`).
- **Erasure & Policy Types:** `ErasurePolicy`, `ErasureReason`, `ErasureState`, `ErasureStatus`, `ErasureException` (`OutOfScopeExternalCopies`), `TargetKind`, `Guarantee`, `Cursor`, `LayerProgress`, `LayerState`, `LayerStatus`, `ReinsertPolicy` (`AllowAfterSealed`), `CheckpointTaintPolicy`.

### 1.2 `contextra-ports`
- **Storage & Runtime:** `StorageEngine`, `StorageStats`, `BoxFuture`, `Clock`, `SystemClock`, `MetricsSink`, `NoopMetricsSink`, `ResourceTracker`, `ResourceBudget`, `IdGen`, `MAX_SCAN_MERGE_ACCUMULATOR`.
- **VFS:** `Vfs`, `VfsFile`, `VfsOpenOptions`.
- **License:** `FeatureRing` (`Sovereign`).
- **Gate & Erasure:** `ReadGate`, `GateDecision`, `RangeGate` (`EntirelyBlocked`), `DiscardRule` (`MayDrop`), `ErasureKernel`, `EraseRequest`, `AcceptReceipt`, `GateReceipt`, `SealReceipt`, `JobView`, `PrivilegedRead`, `PurgeCx`, `PurgeOutcome`, `DocScope`, `KeyPattern`, `KeyScope`, `ResolvedScope`, `Verdict`, `IoBudget`, `IoClass`, `PressureHint`.
- **Scanner & Ledger:** `LayerScanner`, `LayerWitness`, `ScanSession`, `ScanTarget`, `ScanTechnique` (`Structural`), `WitnessLayer`, `LedgerAnchor`, `LedgerDraft`, `LedgerEntry`, `LedgerHead`, `LedgerSink`, `LedgerVerification`.

### 1.3 `contextra-mvcc`
- `SnapshotRegistry`, `TxBuffer`, `IndexOp`, `SsiValidator`, `SequenceLogSsiValidator` (`new_with_bounds`), `tx_buffer::STAGING_ENTRY_OVERHEAD_BYTES`.

### 1.4 `contextra-crypto` *(Direct coupling — not yet decoupled)*
- `crypto::KeyManager` (`wal/mod.rs`)
- `wal_crypto::{WalHmac, IntegrityVerifier, WalEntrySnapshot}` (`wal/encode.rs`, `wal/io.rs`, `wal/replay.rs`)
- `verify_wal_chain_completeness` (`lsm/recovery.rs`)
- `hkdf_expand`, `ledger_mac` (`erasure/mod.rs`, `erasure/ledger.rs`)

### 1.5 `contextra-sys` *(Direct coupling — not yet decoupled)*
- `available_space` (`erasure/journal.rs`, `erasure/purge_lsm.rs`)
- `mmap_readonly` (`wal/replay.rs`)
- `set_restrictive_file_acl` (`wal/io.rs`)

---

## 2. Incoming Surface (Exports from `src/lib.rs`)

### 2.1 Crate-Root Re-Exports (`pub use`)
| Item | Source | Gate | Purpose |
|---|---|---|---|
| `LsmStorage`, `StorageHealth` | `lsm` | `not(loom)` | Primary LSM engine & health state |
| `LsmConfig`, `RecoveryPolicy` | `lsm` | `not(loom)` | Engine config & orphan-SSTable policy |
| `WalObserver`, `ObserverRegistry`, `CommittedBatch`, `WalEntryRef`, `WriteOrigin`, `DEFAULT_MAX_OBSERVER_LATENCY` | `lsm` | `not(loom)` | Post-commit WAL observation |
| `StoreErasureKernel`, `StoreErasureConfig`, `BootReport` | `erasure` | `not(loom)` | Erasure kernel & boot diagnostics |
| `CompactionConfig`, `CompactionEngine`, `MergeOperator`, `TtlMetadata` | `compaction` | `not(loom)` | Compaction & merge customization |
| `AdaptiveCompactionPlan`, `AdaptiveCompactionPlanner`, `CompactionStrategy`, `CostBasedAdaptivePlanner`, `WorkloadMetrics`, `WorkloadMetricsSnapshot` | `compaction::adaptive` | `not(loom)` | Adaptive compaction planning |
| `Manifest`, `ManifestEntry` | `manifest` | `not(loom)` | SSTable catalog manifest |
| `TenantKeyCodec`, `TenantScopedStorage` | `tenant_codec` | `not(loom)` | Multi-tenant key prefixing & isolation |
| `PressureLevel`, `SystemPressure`, `SystemPressureMonitor` | `system_pressure` | `not(loom)` | Backpressure & resource telemetry |
| `KeyMaterialSource`, `OsKeyMaterialSource`, `StaticKeyMaterialSource` | `key_source` | — | Key material abstraction |
| `RecordSealer`, `RecordAuthenticator`, `SealedEnvelope` | `util` | — | Crypto decoupling traits (currently unused by WAL) |
| `StoreIo`, `RealFs`, `RealFsFile` | `io_seam` | — | VFS seam & default OS filesystem |

### 2.2 Public Modules (`pub mod` in `src/lib.rs`)
- `compaction` (`not(loom)`), `engine`, `erasure` (`not(loom)`), `fsync`, `io_budget` (`not(loom)`), `io_seam`, `key_source`, `lsm` (`not(loom)`), `manifest` (`not(loom)`), `memtable` (`not(loom)`), `scanner` (`not(loom)`), `sstable` (`not(loom)`), `system_pressure` (`not(loom)`), `tenant_codec` (`not(loom)`), `util`, `wal`, `loom_api` (`cfg(loom)` only).
- **Orphaned file:** `src/kv/mod.rs` (`KvSegment`, `KvSegmentStore`) is NOT declared in `src/lib.rs` (dead code on disk).

---

## 3. Primary External APIs

### 3.1 `LsmStorage` (`src/lsm/engine.rs`, `recovery.rs`, `ops.rs`, `flush.rs`, `scan.rs`)
- **Lifecycle:**
  - `open(config: LsmConfig) -> Result<Self>` / `new(config: LsmConfig) -> Result<Self>`
  - `open_with_merge_operator(config: LsmConfig, merge_operator: Arc<dyn MergeOperator>) -> Result<Self>`
  - `open_with_recovery_policy(config: LsmConfig, recovery_policy: RecoveryPolicy) -> Result<Self>`
  - `shutdown(&self)`, `wait_shutdown(&self)`, `close(&self) -> Result<()>`, `spawn_tracked<F>(&self, future: F)`
- **SSI Tracked Reads:**
  - `get_tracked(&self, tx_id: TxId, key: &[u8]) -> Result<Option<Bytes>>`
  - `get_at_seq_tracked(&self, tx_id: TxId, key: &[u8], snapshot_seq: u64) -> Result<Option<Bytes>>`
  - `scan_prefix_tracked(&self, tx_id: TxId, prefix: &[u8]) -> Result<Vec<(Vec<u8>, Vec<u8>)>>`
- **Configuration & Observability:**
  - `pressure_receiver(&self) -> watch::Receiver<SystemPressure>`
  - `erasure_kernel(&self) -> Arc<dyn ErasureKernel>`, `erasure_pending_delete_notify(&self) -> Arc<Notify>`, `erasure_boot_report(&self) -> BootReport`
  - `register_observer(&self, observer: Arc<dyn WalObserver>)`, `deregister_observer(&self, observer: &Arc<dyn WalObserver>)`, `has_observers(&self) -> bool`, `set_max_observer_latency(&self, Duration)`, `max_observer_latency(&self) -> Duration`
  - `metrics_sink(&self) -> Arc<dyn MetricsSink>`, `set_metrics_sink(&self, ...)`, `with_metrics_sink(self, ...) -> Self`
  - `clock(&self) -> Arc<dyn Clock>`, `set_clock(&self, ...)`, `with_clock(self, ...) -> Self`
  - `set_ssi_validator(&mut self, ...)`, `with_ssi_validator(self, ...) -> Self`
- **Diagnostics & Maintenance:**
  - `health(&self) -> StorageHealth`, `last_applied_seq(&self) -> u64`, `budget_tracking_drift_bytes(&self) -> u64`, `request_flush(&self)`, `force_flush(&self) -> Result<()>`, `rollback_to_tx(&self, target_tx: TxId) -> Result<()>`, `data_path(&self) -> &Path`, `vfs(&self) -> &Arc<dyn Vfs>`, `point_lookup_metrics(&self, key: &[u8]) -> (usize, usize, usize, usize, bool)`
- **Legacy WAL Migration:**
  - `has_pending_legacy_wal_migration_path(path: &Path) -> Result<bool>`
  - `has_pending_legacy_wal_migration(&self) -> Result<bool>`
  - `migrate_legacy_wal_keys(&self) -> Result<usize>`
- **Feature-Gated / Test Hooks (`#[doc(hidden)]`):**
  - `#[cfg(feature = "fault-injection")] faults(&self) -> &WalFaults`
  - `#[cfg(any(test, feature = "test-utils", feature = "test-hooks"))]` `sstables_for_test`, `block_cache_for_test`, `budget_for_test`, `manifest_for_test`, `maybe_compact_for_test`
  - `next_seq_no_for_test(&self) -> u64` *(Warning: missing `cfg(any(test, feature = "test-hooks"))` gate, only `#[doc(hidden)]`)*

### 3.2 `TenantScopedStorage<S>` & `TenantKeyCodec` (`src/tenant_codec.rs`)
- `TenantKeyCodec`: `new(TenantId)`, `encode_chunk_key(&CollectionId, DocId) -> Vec<u8>`, `encode_graph_key(&CollectionId, u64) -> Vec<u8>`, `scan_prefix(&self) -> &[u8]`, `collection_prefix(&CollectionId) -> Vec<u8>`, `decode_tenant_id(&[u8]) -> Option<TenantId>`, `decode_chunk_key(&[u8]) -> Option<(TenantId, CollectionId, DocId)>`.
- `TenantScopedStorage<S: StorageEngineHandle>`: Enforces tenant prefix isolation on all KV/scan operations. Implemented for `LsmStorage` (`impl StorageEngineHandle for LsmStorage`).

### 3.3 `scanner` (`src/scanner/mod.rs`)
- `StoreInspector::new(Arc<LsmStorage>)`, `inspect_key(&[u8]) -> Result<ResidualInspectionReport>`, `has_residual_key(&[u8]) -> Result<bool>`
- `lsm_scanners(storage: &Arc<LsmStorage>) -> Vec<Arc<dyn LayerScanner>>` (returns `MemtableScanner`, `SstableScanner`, `WalScanner`).

### 3.4 `StoreErasureKernel` (`src/erasure/mod.rs`)
- `pending_delete_notify(&self) -> Arc<Notify>`, `pending_delete_remaining(&self) -> u64`, `register_collapse(&self, ...)`.

---

## 4. Foreign Trait Implementations

| Port Trait | Implementor | Location |
|---|---|---|
| `contextra_ports::StorageEngine` | `LsmStorage` | `src/lsm/ops.rs:12` |
| `contextra_ports::StorageEngine` | `InMemoryStorageEngine` (`cfg(feature = "memory-only-storage")`) | `src/engine/memory_only.rs:57` |
| `contextra_ports::ErasureKernel` | `StoreErasureKernel` | `src/erasure/mod.rs:962` |
| `contextra_ports::gate::ReadGate` | `StoreGate` | `src/erasure/gate.rs:410` |
| `contextra_ports::ledger::LedgerSink` | `StoreLedger` | `src/erasure/ledger.rs:369` |
| `contextra_ports::erasure::PrivilegedRead` | `StorePrivilegedReader` | `src/erasure/purge_lsm.rs:566` |
| `contextra_ports::erasure::IoBudget` | `StoreIoBudget` | `src/io_budget.rs:207` |
| `contextra_ports::scanner::LayerScanner` | `KernelStoreScanner`, `MemtableScanner`, `SstableScanner`, `WalScanner` | `src/erasure/purge_lsm.rs:714`, `src/scanner/{memtable,sstable,wal}.rs` |
| `contextra_ports::Vfs` / `VfsFile` | `RealFs` / `RealFsFile` | `src/io_seam.rs:17`, `src/io_seam.rs:189` |
| `contextra_ports::VfsFile` | `LoomMemFile` (`cfg(loom)`) | `src/wal/file.rs:72` |

---

## 5. Feature Flags (`Cargo.toml`)

| Feature | Status | Notes |
|---|---|---|
| `default` | Active | Empty (`[]`); async Tokio runtime is always required (`tokio` is a non-optional dep). |
| `block-cache-v2` | Active (5 cfgs) | Switches `BlockCacheShard` from `LruBlockCacheBackend` to `QuickCacheBlockCacheBackend` (`quick_cache`). |
| `fault-injection` | Active (58 cfgs) | Exposes `wal::fault` (`WalFaults`) and `LsmStorage::faults()`. |
| `test-hooks` | Active (7 cfgs) | Exposes `*_for_test` helpers on `LsmStorage` and `Wal`. |
| `legacy-wal-key` | Active (7 cfgs) | Enables `migrate_legacy_key` fallback for older WAL HMAC keys. |
| `docid-128` | Active (5 cfgs) | Forwards `contextra-types/docid-128` and adjusts `derive_doc_id`. |
| `encryption-at-rest` | Active (10 cfgs) | Gates encryption-at-rest key/passphrase handling. |
| `memory-only-storage` | Active (1 cfg) | Gates `engine::memory_only::InMemoryStorageEngine`. |
| `inspect` | **Declared, unused** | In `Cargo.toml` & `README.md`, but **0** `#[cfg(feature = "inspect")]` occurrences in `src/`. |
| `test-utils` | **Undeclared, referenced** | Referenced in `src/lsm/engine.rs` (`#[cfg(any(test, feature = "test-utils", ...))]`), not in `Cargo.toml`. |

---

## 6. Boundary Decisions & Resolutions
1. **Narrowing Internal Modules:** `memtable`, `fsync`, `io_budget`, `loom_api` (except under `cfg(loom)`), and `wal::flusher`/`wal::io`/`wal::replay` internals are implementation details. Future refactoring (see `PLAN.md`) will narrow non-API modules to `pub(crate)` once integration tests are migrated to public `LsmStorage` / `StorageEngine` APIs.
2. **Test-Hook Hygiene:** `LsmStorage::next_seq_no_for_test` and `Wal::legacy_key_used_for_test` MUST be gated with `#[cfg(any(test, feature = "test-hooks"))]` (removing the undeclared `test-utils` cfg).
3. **`inspect` Feature:** Either gate `scanner::StoreInspector` & `ResidualInspectionReport` behind `feature = "inspect"` or remove the dead feature flag. Decision: gate `StoreInspector` behind `inspect` (matching `README.md`), keeping `lsm_scanners` available for internal erasure/port usage.
4. **Orphaned `src/kv/mod.rs`:** Remove `src/kv/mod.rs` (unused, not in `lib.rs`).
