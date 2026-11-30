# `contextra-store` — Internal Architecture & Interface Specification (`SPEC.md`)

> **Scope:** Internal module boundaries, invariants, persistence formats, lock hierarchy, and core lifecycles of `contextra-store`.

---

## 1. Module Inventory & Responsibilities

| Module | LOC (approx) | Responsibility |
|---|---|---|
| `lsm/` | ~4,600 | Central orchestrator (`LsmStorage`), config, commit pipeline (`write.rs`, `commit.rs`, `commit_stage.rs`, `group_commit.rs`), flush, recovery, scan, lock-order registry, `FlushPurgeFence`, `WalObserver`. |
| `erasure/` | ~5,500 | `StoreErasureKernel` (`ErasureKernel` impl), `StoreGate` (`ReadGate` impl), `Journal` (`journal.log`), `StoreLedger` (`ledger.log`), `PendingDelete` (`pending-delete.list`), `EraseFilter`, `purge_lsm` (memtable/SSTable/WAL purge). |
| `wal/` | ~5,400 | Append-only WAL (`encode`, `flusher`, `hmac`, `io`, `replay`, `file`, `fault`, `telemetry`), HMAC-SHA256 chain, Open-Heal, mmap replay. |
| `sstable/` | ~3,300 | Immutable SSTable V4 builder & reader, 2-level Bloom filters (`bloom.rs`), block binary search, `BlockCache` (LRU / `quick_cache` / unused SIEVE), `SstableStream`. |
| `compaction/` | ~1,600 | `CompactionEngine`, leveled & cost-based adaptive compaction (`adaptive.rs`), `MergeOperator`, `retain_key_versions`. |
| `manifest/` | ~1,700 | Transactional SSTable catalog (`Manifest`), `ManifestState` (live/dead SSTs + WAL HWM), rollover. |
| `memtable.rs` | 1,136 | 16-shard `parking_lot::RwLock<BTreeMap>` MVCC in-memory buffer with tombstone bit & tx rollback. |
| `scanner/` | ~650 | `LayerScanner` impls (`MemtableScanner`, `SstableScanner`, `WalScanner`), `ScannerRuntime`, `StoreInspector`. |
| `io_seam.rs` (+ `append_file.rs`) | ~686 | `StoreIo` async wrapper over `contextra_ports::Vfs`, `RealFs`/`RealFsFile`, atomic write/rename, mmap source. |
| `tenant_codec.rs` | 900 | `TenantKeyCodec` prefixing & `TenantScopedStorage<S>` wrapper. |
| `system_pressure.rs` | 394 | Monitors WAL queue depth & Tokio scheduler/blocking pool pressure (`PressureLevel`). |
| `io_budget.rs` | 332 | `TokenBucket` & `StoreIoBudget` (`IoBudget` impl) for erasure/compaction throttling. |
| `fsync.rs`, `util.rs`, `sync.rs`, `key_source.rs` | ~310 | Fsync helpers, `SealedEnvelope` traits, `cfg(loom)` sync adapters (`crate::sync`), `KeyMaterialSource`. |

---

## 2. Internal Dependency Graph & Architectural Cycles

### Observed Dependencies (`A -> B` means `A` imports `crate::B`)
- `lsm` -> `compaction`, `erasure`, `io_seam`, `key_source`, `manifest`, `memtable`, `sstable`, `system_pressure`, `util`, `wal`
- `erasure` -> `compaction`, `io_seam`, `key_source`, `lsm`, `manifest`, `memtable`, `sstable`, `sync`, `tenant_codec`, `wal`
- `compaction` -> `erasure`, `io_budget`, `io_seam`, `manifest`, `sstable`, `system_pressure`, `wal`
- `sstable` -> `io_seam`, `lsm`, `wal`
- `scanner` -> `lsm`, `memtable`, `sstable`, `tenant_codec`, `util`, `wal`
- `wal` -> `io_seam`, `key_source`, `util`
- `manifest` -> `io_seam`, `util`
- `util` -> `fsync`, `lsm`
- `io_budget` -> `system_pressure`
- `fsync` -> `io_seam`

### Critical Circular Dependencies (Must Be Broken)
1. **`lsm <-> erasure`:** `LsmStorage` owns `StoreErasureKernel`, while `erasure/purge_lsm.rs` reaches back into `LsmStorage` internals via `StoreDeps`.
2. **`lsm <-> compaction`:** `LsmStorage` owns `CompactionEngine`, while `compaction` imports `lsm` helpers.
3. **`lsm <-> sstable` & `sstable -> wal`:** `sstable` should be a pure leaf format layer depending only on `io_seam` (+ `key_source` / `erasure::filter` trait); importing `lsm` and `wal` is a layering violation.
4. **`compaction <-> erasure`:** `compaction` uses `erasure::EraseFilter`; `erasure/purge_lsm.rs` calls `compaction`.
5. **`lsm <-> util`:** `util.rs` imports `crate::lsm` and `crate::fsync`.

---

## 3. Persistent Formats & On-Disk Layout

| Artifact | File Name / Pattern | Magic / Header | Version | Integrity |
|---|---|---|---|---|
| **WAL** | `wal.log`, `wal-<seq>.log` | `MFW2` (`WAL_V2_HEADER`), `MFW3` (`WAL_V3_HEADER`) | V2 / V3 | CRC32 + HMAC-SHA256 chain (key in `.wal_integrity_key`) |
| **SSTable** | `<id>.sst` | Footer `MFSX` (`0x5853_464D`), Legacy `MFST` (`0x4D46_5354`) | V1..V4 (V4 default) | Block trailer checksums + 2-level Bloom filter |
| **Manifest** | `MANIFEST` | `CMAN` (`MANIFEST_HEADER_MAGIC`), Legacy `MFMN` | V2 (`CURRENT_MANIFEST_VERSION`) | Framed batches (`MAX_MANIFEST_ENTRY_SIZE = 1 MiB`) |
| **Rollback Intent** | (in data dir) | `MFRLBK\0\0` (`INTENT_MAGIC`) | — | Atomic write |
| **Crypto Salt** | `SALT` | Raw 32 bytes | — | Atomic write via `StoreIo` |
| **Erasure Journal** | `erasure/journal.log` (compact tmp `journal.new`) | `CTXERJ01` (`JOURNAL_MAGIC`, 16B header) | V1 | Frame header `len(4) + crc(4)` (`MAX_PLAN_BYTES = 16 MiB`) |
| **Erasure Ledger** | `erasure/ledger.log` (or external) | `CTXLDG01` (`LEDGER_MAGIC`, 16B header) | V1 | `contextra_crypto::ledger_mac` |
| **Pending Delete** | `erasure/pending-delete.list` | `CTXPDL01` (`PDL_MAGIC`) | — | Atomic list drained at boot before WAL listing |

### Compatibility & Fixture Gaps
- **Covered by fixtures:** `tests/fixtures/sst_v1_single_version.sst`, `tests/fixtures/sst_v3_multi_block.sst`.
- **Missing fixtures:** WAL V2/V3 binary fixtures, Manifest `MFMN`/`CMAN` V1/V2 fixtures, Erasure `journal.log` / `ledger.log` / `pending-delete.list` binary fixtures.

---

## 4. Lock Hierarchy & Concurrency Model (`INV-LOCK-ORDER-1`)

Defined in `src/lsm/lock_order.rs`. **Strict acquisition order (lower rank -> higher rank):**

| Rank | Constant | Primitive | Target | Hold Bound |
|---|---|---|---|---|
| 100 | `RANK_DOCUMENT_INTENT` | `std::sync::Mutex` | `LsmStorage::intent_locks` | < 10 µs (no `.await`) |
| 150 | `RANK_ERASURE_KERNEL` | `tokio::sync::Mutex` | `StoreErasureKernel::state` | Async |
| 200 | `RANK_COMMIT_MUTEX` | `tokio::sync::Mutex` | `LsmStorage::commit_mutex` | Across WAL append + fsync (D-26) |
| 300 | `RANK_FLUSH_MUTEX` | `tokio::sync::Mutex` | `LsmStorage::flush_mutex` | < 500 ms (Flush I/O) |
| 350 | `RANK_CATALOG_MUTEX` | `tokio::sync::Mutex` | `LsmStorage::catalog_mutex` | Manifest + catalog swap |
| 400 | `RANK_STATE_RWLOCK` | `tokio::sync::RwLock` | `LsmStorage::state` | < 50 µs (W) / < 5 µs (R) |
| 500 | `RANK_WAL_TRUNCATE` | `tokio::sync::Mutex` | `Wal::truncate_lock` | < 10 ms |
| 600 | `RANK_SSTABLES_RWLOCK` | `tokio::sync::RwLock` | `LsmStorage::sstables` | < 100 µs (W) / < 10 µs (R) |
| 700 | `RANK_MEMTABLE_SHARDS` | `parking_lot::RwLock` | `MemTable::shards` | < 5 µs (no `.await`) |
| 800 | `RANK_MANIFEST_MUTEX` | `tokio::sync::Mutex` | `Manifest::file` | < 20 ms |
| 900 | `RANK_OBSERVER_REGISTRY` | `parking_lot::RwLock` | `ObserverRegistry::observers` | < 5 µs (no `.await`) |
| 950 | `RANK_BLOCK_CACHE` | `parking_lot::RwLock` | `BlockCache` shard state | < 2 µs (no `.await`) |
| 960 | `RANK_ERASURE_GATE` | `crate::sync::RwLock` | `StoreGate::snap` | < 2 µs (no `.await`) |

- **Note:** `FlushPurgeFence` (`src/lsm/fence.rs`) coordinates Flush vs. Purge lock-free via atomics (`enter_flush`/`enter_purge`).
- **Sync abstraction:** `crate::sync::{atomic, RwLock}` swaps `std`/`parking_lot` for `loom` under `cfg(loom)` (`INV-V1`).

---

## 5. Core Lifecycles

### 5.1 `LsmStorage::open` (`src/lsm/recovery.rs`)
1. Validate `block_cache_shards` (> 0, power of 2); initialize `Vfs` / `StoreIo`, `create_dir_all`, `sync_dir`.
2. Acquire `DirLock` (up to 10 `yield_now()` retries on contention).
3. Load or atomically create 32-byte `SALT`; initialize `KeyManager` if passphrase configured.
4. **WP-S6a:** Call `StoreErasureKernel::open_early` -> opens `journal.log` & `pending-delete.list`, **drains pending deletes BEFORE WAL directory listing** so old sealed WALs are not raced between `read_dir` and replay.
5. Enumerate `wal-*.log` / `wal.log` sorted by sequence; open `Manifest` and snapshot `live`/`dead` SSTables + `wal_hwm`.
6. Replay WALs (with Open-Heal tail truncation on torn frames), apply committed txs to `MemTable`, handle orphan SSTables per `RecoveryPolicy` (`Quarantine` | `Fail` | `Adopt`).
7. Attach `StoreDeps` to `StoreErasureKernel` and call `finalize_boot_gates`; spawn background compaction & pressure monitor tasks on `task_tracker`.

### 5.2 Write & Commit Path (`src/lsm/ops/write.rs`)
1. `put`/`delete`: validate key (≤ 65,535 B) & value (≤ 128 MiB), apply backpressure, check 95% memory budget, stage in `TxBuffer`.
2. `commit`: `InFlightGuard` increments `in_flight_commits` -> acquire `commit_mutex` (rank 200) -> drain `TxBuffer` -> SSI `ReadSet` validation -> `prepare_commit_ops` (checks `StoreGate`, allocates `next_seq_no`!).
3. **Single Commit (`group_commit_window_micros == 0`):** `wal.prepare_batch` -> `wal.append_batch_locked` (with `SingleCommitGuard` rollback on error/cancel) -> notify `WalObserver`s -> apply to `MemTable` -> `advance_visibility` -> trigger flush if over `memtable_size_limit`.
4. **Group Commit (`window > 0`):** Leader lingers (`leader_linger`) only while `in_flight_commits > 1` and `joined < in_flight` (`INV-W1`), then executes batched WAL append + MemTable apply for all followers.

### 5.3 Read Path (`src/lsm/ops/read.rs`, `scan.rs`)
- `ReadGate` check (`StoreGate`) -> Active `MemTable` -> Immutable `MemTable`s (newest-first) -> `SstableReader`s (newest-first, Bloom filter -> `BlockCache` -> VFS block read + binary search). Newer `Seq` shadows older `Seq`.

### 5.4 Shutdown (`LsmStorage::close`)
- `cancel_token.cancel()` -> `task_tracker.wait().await` -> `self.flush().await?`.

---

## 6. Known Architectural Weaknesses & Open Bugs

1. **Sequence Gap on Failed/Cancelled Commit (`INV-SEQ-1`, CRITICAL):** `prepare_commit_ops` increments `next_seq_no` *before* `wal.append_batch_locked`. If WAL append fails or the commit future is dropped/cancelled mid-flight, `next_seq_no` is not rolled back, creating a sequence gap in the WAL that causes strict-dense replay to reject restart (`tests/failed_commit_seq_gap_restart.rs`, `tests/replay_accepts_seq_gaps.rs`).
2. **Missing Fault Symbol (`FAIL_APPEND_FOR_TX`):** `tests/failed_commit_seq_gap_restart.rs` imports `contextra_store::wal::FAIL_APPEND_FOR_TX`, which was removed when `WalFaults` replaced static globals.
3. **Direct FS Bypass (`INV-IO1`):** `lsm/engine.rs` (3x `tokio::fs`), `scanner/wal.rs` (2x), `scanner/sstable.rs` (2x), and `util.rs` (1x `std::fs`) bypass `StoreIo`/`Vfs` (tracked by ratchet test `tests/no_direct_fs_in_production.rs`).
4. **Unused / Redundant Block Cache:** `SieveCacheBackend` in `src/sstable/block_cache.rs` is dead/unused code with an $O(N)$ `VecDeque::remove(hand)` eviction bug; only `LruBlockCacheBackend` and `QuickCacheBlockCacheBackend` are wired.
5. **Oversized Orchestration Files:** `erasure/journal.rs` (1,887 LOC), `erasure/mod.rs` (1,764 LOC), `memtable.rs` (1,136 LOC), `sstable/reader.rs` (1,115 LOC), `wal/io.rs` (1,087 LOC), `lsm/recovery.rs` (1,060 LOC), `lsm/ops/write.rs` (995 LOC).
6. **Flaky Chaos Test (`test_chaos_task_massacre`):** Uses `tokio::time::sleep(8ms)` + `handle.abort()` across 50 tasks; aborting a commit mid-flight interacts with `SingleCommitGuard` / `InFlightGuard` / `next_seq_no` gaps and timing-sensitive assertions.
