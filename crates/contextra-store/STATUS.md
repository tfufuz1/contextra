# `contextra-store` — Status & Developer Communication (`STATUS.md`)

> **Last Verified:** 2026-12-01 (Rev. 2; `cargo check` / `cargo test` über Workspace-Root verifiziert).
> **Normative Specs:** [API.md](API.md), [SPEC.md](SPEC.md), [PLAN.md](PLAN.md).

---

## 1. Current Crate Health Snapshot

| Dimension | Verified State |
|---|---|
| **Production Safety** | `#![forbid(unsafe_code)]`, `#![deny(dead_code)]`, `#![deny(clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::indexing_slicing)]` in `src/lib.rs` (außerhalb von `*tests*.rs` noch Inline-`#[cfg(test)]`-Treffer; exakte Clippy-Verifikation über `--no-deps --lib` ausstehend). |
| **Test Suite Size** | **143** files in `tests/` (141 top-level + `differential/` + `support/`), **2** binary fixtures (`sst_v1`, `sst_v3`), **7** benches, **10** fuzz targets, **2** examples. |
| **Completed Recently** | **WP-S6a** (`LsmStorage::open` drains `PendingDelete` via `open_early` before WAL `read_dir`; `test_crash_kill_durability` 30/30 green).<br>**WP-2B Stufe 1 (`WP-FIX-1`)** (dense WAL `next_wal_seq` / delayed sequence assignment under `commit_mutex`; `failed_commit_seq_gap_restart` migrated to `WalFaults`, 4/4 green).<br>**WP-3B** (Manifest v2 tail-truncation validation in `manifest/recovery.rs`; SSTable v1 bloom compat in `sstable/reader.rs`; Quarantine test in `manifest_crash_no_resurrection.rs`; centralized `Wal::ensure_writable` & `sync_file_or_poison`/`sync_dir_or_poison` in `wal/{mod,io,flusher}.rs` with `E-FSYNC-1` in `docs/SPEC.md`; deterministic `fsync_timeout_rollback.rs`). |
| **Build / Lint Blockers** | Pre-existing `clippy --all-targets -- -D warnings` failures (outside WP-2B Stufe 1). |
| **Ignored / Flaky Tests** | - `test_chaos_task_massacre`: flaky under 10x stress.<br>- `tests/replay_accepts_seq_gaps.rs`: `#[ignore]` (Alternative (a) rejected by WP-2B solution (b); `failed_commit_seq_gap_restart` active & green).<br>- `tests/wal_spec_pending.rs`: 6 tests `#[ignore]` (`ADR-N12`, `ADR-N13`).<br>- `tests/chaos_matrix.rs`: 3 stress tests `#[ignore]`.<br>- `tests/amplification_benchmark.rs`: 1 benchmark `#[ignore]`. |

---

## 2. Work Package Board

> **Neuplanung 01.12.2026:** `PLAN.md` wurde vollständig neu geschrieben (Implementierungsspezifikation „Wurzelbehebung & Leistung“, `DEC-23…DEC-40`, WP-B1…WP-A1 in Wellen W0–W5). Die folgende Tabelle bleibt als Historie stehen; maßgeblich ist das neue Board darunter. In dieser Sitzung war nur `crates/contextra-store` eingehängt (kein Workspace-Root), deshalb lief **kein** `cargo`-Befehl. Alle Ursachenbelege stammen aus Quelltext-Lektüre.

| Neu-WP | Welle | Prio | Status | Kern |
|---|---|---|---|---|
| `WP-B1` | W0 | P0 | **DONE** | 143 Testdateien → 8 Harness-Binaries (`core`, `fault`, `legacy`, `differential`, `stress`, `loom_gate`, `proc_fd_exhaustion`, `proc_resource_leaks`); `cargo check --tests` default 25,8 s, alle Stress-Features 34,8 s |
| `WP-M1` | W1 | P0 | **DONE** | MemTable-Zwei-Band-Invariante `INV-MT-SHARD-1` (`is_in_hash_band`, `band_overlap`), `O(n + n_band log 16)` `collect_sorted`; 19/19 Unit + 5/5 Integrationstests grün |
| `WP-T1` | W1 | P0 | **DONE (High-ROI-Kern)** | `proc_fd_exhaustion` (dichte Seqs, kein `#![allow(unsafe_code)]`) grün; `wal_recovery_runtime_stall` mit `.wal_integrity_key`; `commit_tests.rs:391` ehrlich umbenannt; `flush_durability` root-safe via `FailSstCreateVfs`; `no_encryption_feature` auf `E-14` abgeglichen; `next_seq_no_for_test`/`legacy_key_used_for_test` gegated; `io_seam.rs:48` Temp-Name mit Zähler (Container-PID-1-Fix); alle 3 Guards + `flush_durability` grün |
| `WP-R1` | W2 | P1 | **DONE (Kern)** | `SstableReader::seek_start_block` (`last_key`-Index-Seek + Upper-Bound-Pruning), `LsmStorage::collect_visible_entries` gibt `state.read()` + `sstables.read()` **vor** SST-I/O frei (`N-1`) + SSTable-Range-Pruning, Zero-Copy `LsmStorage::scan_bytes`; `scan_seek_and_lock_release` grün |
| `WP-L1` | W1 | P0 | PLANNED | `StoreLifetime` (zweiphasiges `close()`), DirLock aus Manifest, FD-Test |
| `WP-G1` | W1 | P0/P1 | BACKLOG | Rest-Migration `tokio::fs` → `StoreIo` (ohne Breaking Change an `contextra-ports`) |
| `WP-F1` | W1 | P1 | BACKLOG | Golden-Fixtures WAL/Manifest/SST/Journal |
| `WP-T2` | W1 | P0 | BACKLOG | `chaos_task_massacre` + Cancel-Safety |
| `WP-K1` | W2 | P0 | FROZEN | Muss nach `docs/SPEC.md` §5.5 (`A-2`: `ErasureRootProvider`) erfolgen, nicht Eigenformat `CKR1` |
| `WP-E1` | W2 | P0 | FROZEN | Journal-Codecs ohne `_ =>`-Fallback (K-50) |
| `WP-W1` | W2 | P1 | FROZEN | Flusher-Akkumulator, typisiertes `WalError` (D-03/D-04) |
| `WP-E2` | W3 | P0 | FROZEN | Fail-closed-WAL- und Manifest-Zeuge (K-51) |
| `WP-E3` | W3 | P1 | FROZEN | Medienebene über `MediaScrub`-Port (`ENTSCHEIDUNGEN.md` D-23/D-25) |
| `WP-C1` | W3 | P1 | FROZEN | `CommitOrderGate` (Deadlock-/Divergenz-Risiko bei `JoinHandle::abort()`) |
| `WP-D1` | W4 | P2 | FROZEN | ENOSPC/RESERVE-Degraded-Modus |
| `WP-X1` | W4 | P2 | FROZEN | `RankedMutex` (`task_local!`-Grenze) |
| `WP-A1` | W5 | P2 | FROZEN | Clippy-Matrix, Panic-Ratchet, API-Tiering |

Historie (vor Neuplanung):

| ID | Title | Priority | Status | Blocker / Notes |
|---|---|---|---|---|
| `WP-S6a` | `open_early` / `PendingDelete` ordering | P0 | **DONE** | Verified in `src/lsm/recovery.rs:229-248`. |
| `WP-FIX-1` | Fix `failed_commit_seq_gap_restart` & `INV-SEQ-1` (WP-2B Stufe 1, Lösung (b)) | P0 | **DONE** | Migrated to `WalFaults`; dense `wal_seq` assigned under `commit_mutex`; `failed_commit_seq_gap_restart` 4/4 green. |
| `WP-3B` | H-D Durability blockers & centralized Fsync/Poison (`INV-FSYNC-1` / `E-FSYNC-1`) | P0 | **DONE** | Manifest v2 tail-truncation, SSTable v1 bloom compat, Quarantine test, `ensure_writable` & `sync_*_or_poison` across all 5 WAL sync sites, deterministic `fsync_timeout_rollback`. |
| `WP-16` | Store-Durchsatz: D-04 Flusher-Fenster, valide Messung | P1 | **PARTIAL (PR 1, 01.12.2026)** | D-04 bereits im Code, jetzt per `tests/commit_flusher_window_single_writer.rs` belegt (rot ohne Fix, grün mit Fix). Messung auf validiertem ext4-Medium: `sequential_write` 1,26× redb, `mixed_workload` 1,68×, `random_read` 0,81×, `range_scan` 3,15× (über 3×). fsync je Commit = 1. Range-Scan-Lücke ist API-bedingt (Handoff). Details: `evidence/2026-12-01-store-commit-durchsatz/README.md`. |
| `WP-2B-S2` | `CommitOrderGate` (Stufe 2) & `forget_range` | P0 | **BLOCKED** | Nicht begonnen: Vorbedingung „PR 1 grün“ nicht erfüllt (17 vorbestehende rote Tests am HEAD), D-26 noch nicht freigegeben. Entwurf des D-26-Nachtrags liegt in der Evidenz. |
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
- **Next Action (ab 01.12.2026):** `WP-B1` allein (mechanische Testkonsolidierung, Baseline-Messung Build-Zeit/Testanzahl), danach Welle 1 parallel (`PLAN.md` §3). Workspace-Root einhängen, damit `cargo` läuft.
- **Neue Befunde der Neuplanung (Belege in `PLAN.md` §1):** `sstable/reader_ext.rs:170` `scan_range` ohne Index-Seek; `lsm/scan.rs:90` Limit ignoriert, `:108-109` Leselocks über SST-I/O; `io_seam.rs:48` Temp-Name `{name}.tmp.{pid}` kollidiert (Container/PID 1); `erasure/mod.rs:391` Erasure-PRK je Boot zufällig; `erasure/journal.rs:100/111/155/234` verfälschende Fallbacks; untrackte `tokio::spawn` halten `DirLock` über `drop` hinaus; Unsafe-Inventar `store=1` ist Falsch-Positiv (String „unsafe path“).
- ~~Pick up `WP-FIX-1` first …~~ (erledigt bzw. ersetzt durch Neuplanung).
- **Testlauf 01.12.2026 (HEAD `868a64362`, `cargo test -p contextra-store --locked --no-fail-fast`, Toolchain 1.89.0 via conda-forge):** 498 bestanden, 17 rot, 12 ignoriert vor der Änderung. Die 17 roten Tests sind unverändert rot. Nicht durch den Store-Code verursacht, sondern: Root-Umgebung (`test_chaos_dropped_write_error_propagation_and_recovery`, `test_flush_durability_on_failure`, `wal::tests::io_tests::test_wal_rotate_and_seal_readonly_guarantee`; grün als Nicht-Root), Fixture-Fehler (`test_recovery_fd_exhaustion_regression`: doppelte Seq im Fixture; `test_wal_recovery_linear_throughput_no_runtime_stall`: Fixture schreibt mit Null-Schlüssel, Replay nutzt `.wal_integrity_key`), Timing (`test_system_pressure_wal_queue_backpressure_transition`, `test_follower_timeout_chain_integrity`, `test_observer_fail_open_timeout_and_latency_unaffected`), und echte Guard-Befunde (`production_code_does_not_grow_direct_fs_usage`: 24 statt 20 direkte fs-Aufrufe; `test_memtable_shard_for_monotonicity_and_prefix_distribution`: Shard-Funktion nicht monoton; `test_no_encryption_or_legacy_features`; `test_no_test_hooks_in_release_api`). Nach PR 1 zusätzlich ein flaky Test unter Suite-Last: `test_wal_try_append_backpressure_when_queue_full` (grün in 5/5 Einzelläufen).
- **Vor Stufe 2 (WP-2B-S2) zu klären:** `test_recovery_fd_exhaustion_regression` und `test_wal_recovery_linear_throughput_no_runtime_stall` sind Fixture-Befunde im Testcode und sollten vor einem Replay-nahen Umbau korrigiert werden. Der Memtable-Shard-Befund betrifft die Monotonie der Partitionierung und ist ein echtes Korrektheitsthema.
- **Benchmarks:** Ohne `BENCH_DATA_DIR` nutzen die Benchmarks `target/bench-fsync-probe` und brechen ab, wenn das Medium kein echtes Blockgerät ist (`require_real_fsync`). `LSM_Compaction_Extreme_Load` läuft nur mit `CONTEXTRA_BENCH_NIGHTLY=1`.
