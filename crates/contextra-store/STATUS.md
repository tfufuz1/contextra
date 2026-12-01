# `contextra-store` — Status & Developer Communication (`STATUS.md`)

> **Last Verified:** 2026-11-30 (HEAD inspection; note: workspace root & sibling crates are not mounted in this environment, so `cargo` build/test was not executed here).
> **Normative Specs:** [API.md](file:///home/freddy/Projekte/contextra/crates/contextra-store/API.md), [SPEC.md](file:///home/freddy/Projekte/contextra/crates/contextra-store/SPEC.md), [PLAN.md](file:///home/freddy/Projekte/contextra/crates/contextra-store/PLAN.md).

---

## 1. Current Crate Health Snapshot

| Dimension | Verified State |
|---|---|
| **Production Safety** | `#![forbid(unsafe_code)]`, `#![deny(dead_code)]`, **0** `.unwrap()` / `.expect()` / `panic!` in non-loom production paths. |
| **Test Suite Size** | **143** files in `tests/` (141 top-level + `differential/` + `support/`), **2** binary fixtures (`sst_v1`, `sst_v3`), **7** benches, **10** fuzz targets, **2** examples. |
| **Completed Recently** | **WP-S6a** (`LsmStorage::open` drains `PendingDelete` via `open_early` before WAL `read_dir`; `test_crash_kill_durability` 30/30 green).<br>**WP-2B Stufe 1 (`WP-FIX-1`)** (dense WAL `next_wal_seq` / delayed sequence assignment under `commit_mutex`; `failed_commit_seq_gap_restart` migrated to `WalFaults`, 4/4 green).<br>**WP-3B** (Manifest v2 tail-truncation validation in `manifest/recovery.rs`; SSTable v1 bloom compat in `sstable/reader.rs`; Quarantine test in `manifest_crash_no_resurrection.rs`; centralized `Wal::ensure_writable` & `sync_file_or_poison`/`sync_dir_or_poison` in `wal/{mod,io,flusher}.rs` with `E-FSYNC-1` in `docs/SPEC.md`; deterministic `fsync_timeout_rollback.rs`). |
| **Build / Lint Blockers** | Pre-existing `clippy --all-targets -- -D warnings` failures (outside WP-2B Stufe 1). |
| **Ignored / Flaky Tests** | - `test_chaos_task_massacre`: flaky under 10x stress.<br>- `tests/replay_accepts_seq_gaps.rs`: `#[ignore]` (Alternative (a) rejected by WP-2B solution (b); `failed_commit_seq_gap_restart` active & green).<br>- `tests/wal_spec_pending.rs`: 6 tests `#[ignore]` (`ADR-N12`, `ADR-N13`).<br>- `tests/chaos_matrix.rs`: 3 stress tests `#[ignore]`.<br>- `tests/amplification_benchmark.rs`: 1 benchmark `#[ignore]`. |

---

## 2. Work Package Board

| ID | Title | Priority | Status | Blocker / Notes |
|---|---|---|---|---|
| `WP-S6a` | `open_early` / `PendingDelete` ordering | P0 | **DONE** | Verified in `src/lsm/recovery.rs:229-248`. |
| `WP-FIX-1` | Fix `failed_commit_seq_gap_restart` & `INV-SEQ-1` (WP-2B Stufe 1, Lösung (b)) | P0 | **DONE** | Migrated to `WalFaults`; dense `wal_seq` assigned under `commit_mutex`; `failed_commit_seq_gap_restart` 4/4 green. |
| `WP-3B` | H-D Durability blockers & centralized Fsync/Poison (`INV-FSYNC-1` / `E-FSYNC-1`) | P0 | **DONE** | Manifest v2 tail-truncation, SSTable v1 bloom compat, Quarantine test, `ensure_writable` & `sync_*_or_poison` across all 5 WAL sync sites, deterministic `fsync_timeout_rollback`. |
| `WP-FIX-2` | Stabilize `test_chaos_task_massacre` & cancel-safety | P0 | **READY** | Audit `leader_commit_path`/`follower_commit_path` on task abort. |
| `WP-IO-1` | Migrate remaining `tokio::fs` to `StoreIo` (`INV-IO1`) | P1 | **READY** | 7 calls across `lsm/engine.rs`, `scanner/wal.rs`, `scanner/sstable.rs`. |
| `WP-HYGIENE-1` | Dead code, feature gates, clippy & `README.md` | P1 | **READY** | Remove `src/kv/mod.rs` & `SieveCacheBackend`; fix `inspect`/`test-hooks`. |
| `WP-ARCH-1` | Break internal module cycles (`lsm<->erasure`, `sstable->lsm`) | P2 | **PLANNED** | See `SPEC.md` §2. |
| `WP-MOD-1` | Split >1,000 LOC files & narrow `pub` surface | P2 | **PLANNED** | Target `erasure/journal.rs`, `erasure/mod.rs`, `lsm/recovery.rs`. |
| `WP-TEST-1` | Add WAL/Manifest/Erasure fixtures; resolve `ADR-N12`/`N13` | P2 | **PLANNED** | Coordinate with workspace `docs/SPEC.md`. |
| `WP-PERF-1` | Benchmark `block-cache-v2` & group commit contention | P3 | **BACKLOG** | Run Criterion suite before changing defaults. |

---

## 3. Inter-Developer Handoff Notes

- **Workspace Context:** When running inside `/home/freddy/Projekte/contextra/crates/contextra-store` standalone, `cargo` cannot resolve `{ workspace = true }` dependencies unless the workspace root is mounted. Run verification commands from the workspace root.
- **Direct FS Ratchet (`INV-IO1`):** Do **not** add any `std::fs` or `tokio::fs` calls in `src/`; `tests/no_direct_fs_in_production.rs` enforces strict per-file ceilings.
- **Test-Hook Ratchet:** `tests/no_test_hooks_in_release_api.rs` enforces `#[cfg(any(test, feature = "test-hooks"))]` on `*_for_test` functions.
- **Next Action:** Pick up `WP-FIX-1` first to restore `--all-features` compilation, then `WP-FIX-2` and `WP-HYGIENE-1`.
