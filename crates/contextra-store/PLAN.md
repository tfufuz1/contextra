# `contextra-store` — Implementation & Architecture Plan (`PLAN.md`)

> **Goal:** Production-ready, cycle-free, crash-consistent LSM storage engine with resolved contradictions, clean boundaries, and deterministic verification.
> **Rule:** One work package (`WP-*`) per PR. Every write-path change requires a crash/fault-injection test; every persistence format change requires a migration fixture.

---

## Principal Decisions (Resolving Open Contradictions)

1. **`INV-SEQ-1` Sequence Gap Policy:** **Decision:** Allocate `next_seq_no` *optimistically* in `prepare_commit_ops`, **AND** roll back `next_seq_no` on single-commit failure/cancel while holding `commit_mutex`; for group-commit or crash-recovery gaps, **WAL replay MUST accept monotonic sequence gaps** (a failed/aborted pre-append tx never entered the WAL, so strict density is an invalid assumption).
   - *Trade-off:* Accepting monotonic gaps in replay is simpler and 100% crash-safe without blocking concurrent sequence allocation; HMAC chain continuity (`prev_hmac`) already proves no committed frame was silently dropped.
2. **Crypto & Sys Decoupling (`README.md` vs `Cargo.toml`):** **Decision:** Acknowledge that `contextra-store` is Class B (Storage Bundle) and *legitimately* depends on `contextra-crypto` and `contextra-sys` per `capabilities.fragment.toml`. Update `README.md` to match reality instead of maintaining unused `RecordSealer`/`RecordAuthenticator` shims, OR complete the trait migration in `WP-ARCH-2` only if Ring-0 isolation is required. **Chosen:** Keep `contextra-crypto`/`contextra-sys` as direct bundle deps (as `capabilities.fragment.toml` permits) and remove the false decoupling claim in `README.md`.
3. **`contextra-sync` Dependency:** **Decision:** Remove `contextra-sync` from `crates/contextra-store/AGENTS.md` (not in `Cargo.toml`, not in `capabilities.fragment.toml`, not imported).
4. **Block Cache Backend Consolidation:** **Decision:** Remove dead `SieveCacheBackend` (which has an $O(N)$ `VecDeque::remove` bug and is unreferenced by `BlockCacheShard`). Keep `LruBlockCacheBackend` (default) and `QuickCacheBlockCacheBackend` (`block-cache-v2`), and consider making `block-cache-v2` the default after benchmarking.
5. **Feature Flag Hygiene:** **Decision:** Wire `inspect` to gate `scanner::{StoreInspector, ResidualInspectionReport}`; replace undeclared `feature = "test-utils"` in `src/lsm/engine.rs` with `feature = "test-hooks"`; gate `next_seq_no_for_test` and `legacy_key_used_for_test` behind `cfg(any(test, feature = "test-hooks"))`.

---

## Disjunctive Work Packages

### `WP-FIX-1`: Fix `tests/failed_commit_seq_gap_restart.rs` & Resolve `INV-SEQ-1`
- **Owner files:** `tests/failed_commit_seq_gap_restart.rs`, `tests/replay_accepts_seq_gaps.rs`, `src/wal/replay.rs`, `src/lsm/ops/write.rs`
- **Changes:**
  1. Migrate `tests/failed_commit_seq_gap_restart.rs` from removed `FAIL_APPEND_FOR_TX` to `storage.faults().arm(TxMatch::Next, Action::FailAppend(...))`.
  2. Roll back `next_seq_no` in `SingleCommitGuard::drop` when `!self.committed` (safe while `commit_mutex` is held) AND update `wal/replay.rs` to validate strict monotonicity (`seq > prev_seq`) rather than strict `+1` density.
  3. Remove `#[ignore]` from `tests/failed_commit_seq_gap_restart.rs` and `tests/replay_accepts_seq_gaps.rs`.
- **Verification:** `cargo test -p contextra-store --features fault-injection --locked --test failed_commit_seq_gap_restart --test replay_accepts_seq_gaps`.

### `WP-FIX-2`: Stabilize `test_chaos_task_massacre` & Cancel-Safety Audit
- **Owner files:** `tests/chaos_task_massacre.rs`, `src/lsm/ops/write.rs`, `src/lsm/group_commit.rs`
- **Changes:**
  1. Audit `follower_commit_path` and `leader_commit_path` for `tokio::select!` / `handle.abort()` cancel-safety (ensure a cancelled follower/leader never leaves `pending_commit_queue` poisoned or `in_flight_commits` skewed).
  2. Replace brittle `sleep(8ms)` warmup in `chaos_task_massacre.rs` with deterministic progress synchronization (abort after N commits observed) while keeping `handle.abort()` stress.
- **Verification:** 30x stress loop of `cargo test -p contextra-store --test chaos_task_massacre --locked`.

### `WP-IO-1`: Eliminate Remaining Direct FS Calls (`INV-IO1`)
- **Owner files:** `src/lsm/engine.rs`, `src/scanner/wal.rs`, `src/scanner/sstable.rs`, `src/util.rs`, `tests/no_direct_fs_in_production.rs`
- **Changes:**
  1. Replace `tokio::fs::read_dir`/`read` in `lsm/engine.rs` (`has_pending_legacy_wal_migration*`, `migrate_legacy_wal_keys`) with `StoreIo`.
  2. Replace `tokio::fs` canary/dir calls in `scanner/wal.rs` and `scanner/sstable.rs` with `storage.vfs()` / `StoreIo`.
  3. Tighten `ALLOWED` ratchet in `tests/no_direct_fs_in_production.rs` down to `io_seam.rs` and `wal/mod.rs` (`secure_fs` ACL/hardlink) only.
- **Verification:** `cargo test -p contextra-store --test no_direct_fs_in_production --locked`.

### `WP-HYGIENE-1`: Dead Code, Feature Gates & Clippy Cleanup
- **Owner files:** `src/kv/mod.rs` (delete), `src/sstable/block_cache.rs`, `src/lsm/engine.rs`, `src/scanner/mod.rs`, `src/wal/mod.rs`, `README.md`
- **Changes:**
  1. Delete orphaned `src/kv/mod.rs`.
  2. Remove dead `SieveCacheBackend` from `src/sstable/block_cache.rs`.
  3. Gate `StoreInspector` & `ResidualInspectionReport` with `#[cfg(feature = "inspect")]`; fix `test-utils` -> `test-hooks`; gate `next_seq_no_for_test` and `legacy_key_used_for_test`.
  4. Fix `README.md` contradictions (CRC-32 IEEE vs CRC32C, `contextra-crypto`/`sys` direct deps).
  5. Resolve pre-existing `clippy --all-targets -- -D warnings` lints in `contextra-store`.
- **Verification:** `cargo clippy -p contextra-store --all-targets --all-features -- -D warnings` and `--no-default-features`.

### `WP-ARCH-1`: Break Internal Module Cycles
- **Owner files:** `src/sstable/*`, `src/util.rs`, `src/erasure/purge_lsm.rs`, `src/compaction/engine.rs`, `src/lsm/*`
- **Changes:**
  1. **Decouple `sstable` from `lsm` and `wal`:** Pass `KeyManager` / config / `BlockCache` via parameters or small traits; `sstable` should depend only on `io_seam`, `key_source`, and `erasure::filter` (or a port `DiscardPredicate`).
  2. **Decouple `util` from `lsm` and `fsync`:** Move LSM-specific helpers out of `util.rs`.
  3. **Decouple `compaction` <-> `erasure` <-> `lsm`:** Define narrow internal trait interfaces (`PurgeTarget`, `CatalogUpdater`) in `lsm` or a shared `internal_ports` module so `erasure` and `compaction` do not circularly import `lsm`.
- **Verification:** Clean acyclic internal dependency graph + full test suite.

### `WP-MOD-1`: Split Oversized Files (> 1,000 LOC) & Narrow Public Surface
- **Owner files:** `src/erasure/journal.rs` (1,887 LOC -> `codec.rs` + `journal.rs`), `src/erasure/mod.rs` (1,764 LOC -> `job.rs` + `kernel.rs`), `src/lsm/recovery.rs` (1,060 LOC -> `salt.rs` + `wal_replay.rs` + `orphan.rs`), `src/lib.rs`
- **Changes:**
  1. Split codec/serialization from state machines in `erasure/journal.rs` and `erasure/mod.rs`.
  2. Extract `memtable`, `fsync`, `io_budget`, and `wal` internals to `pub(crate)` once external tests are updated to use `LsmStorage` / `StorageEngine`.

### `WP-TEST-1`: Binary Format Fixtures & `ADR-N12`/`ADR-N13` Decision
- **Owner files:** `tests/fixtures/`, `tests/wal_spec_pending.rs`, `src/wal/*`, `src/manifest/*`
- **Changes:**
  1. Add binary compatibility fixtures for WAL V2/V3, Manifest `MFMN`/`CMAN`, and Erasure `journal.log`/`ledger.log`.
  2. Decide on `tests/wal_spec_pending.rs` (`ADR-N12` HWM anchoring & `ADR-N13` Frame V4): either schedule implementation in dedicated PRs or formally supersede in `SPEC` Errata.

### `WP-PERF-1`: Performance & Optimization Pass
- **Targets:**
  1. Benchmark `block-cache-v2` (`quick_cache`) vs `lru` via `cargo bench -p contextra-store --bench block_cache_bench` and promote `block-cache-v2` to `default` if lock contention & hit ratio improve.
  2. Profile `commit_mutex` hold duration under `group_commit_window_micros > 0` (`lsm_commit_probe_bench`, `lsm_concurrency_bench`).
  3. Tune Bloom filter FPR and adaptive compaction thresholds (`CostBasedAdaptivePlanner`).
