# STATUS.md — `contextra-store` (Synchronisiertes Live-Board)

> **Stand:** 2026-12-02 · **HEAD:** `ffd684acb` (+ Working Tree WP-E0) · **Normative Basis:** `docs/SPEC.md` (MSA v3.2, Erratum `E-34`), `docs/ENTSCHEIDUNGEN.md` (Rev. 6), `TASKS.md`
> **1:1 Synchronisation:** Exakte WP-IDs, `TASKS-Ref`, Scope und Abhängigkeiten entsprechen [`PLAN.md`](PLAN.md).

---

## 1. Gesamtstand & Ehrlicher Verifikationsstand

- **Abgeschlossene WPs:** **2 vollständig (`WP-B1`, `WP-R1` Teil 1)** + **2 Teil-/Zwischenstände (`WP-M1`, `WP-T1`)**; **5 verworfen (`WP-K1`, `WP-E1`, `WP-E2`, `WP-E3`, `WP-C1`)**; **11 offene WPs** (`WP-G1`, `WP-E0`, `WP-L1`, `WP-M2`, `WP-T2`, `WP-F1`, `WP-W1`, `WP-X1`, `WP-R2`, `WP-D1`, `WP-A1`).
- **Verifizierte Befunde am `HEAD 7c4f50b80`:**
  - `cargo test -p contextra-store --locked --test core` (7 gezielte Tests aus `17+1` & `WP-R1` am `7c4f50b80`): **6 PASS** (`no_encryption_feature`, `no_direct_fs_in_production`, `no_test_hooks_in_release_api`, `memtable_shard_for_monotonicity_and_prefix_distribution`, `flush_durability`, `scan_seek_and_lock_release`), **1 FAIL** (`wal_backpressure::test_wal_try_append_backpressure_when_queue_full`).
  - Zweiter gezielter `core`-Lauf (2 Timing-Tests am `7c4f50b80`): **0 PASS, 2 FAIL** (`wal_backpressure::test_wal_append_blocks_until_flusher_frees_capacity`, `group_commit_follower_timeout_chain::test_follower_timeout_chain_integrity`).
  - **Architektur-Drift gegenüber MSA v3.2 am `7c4f50b80`:**
    1. `WP-M1` (`src/memtable.rs:79-250`) nutzt `DEC-24` Zwei-Band-Sharding — **legt 100 % aller `t:*`-Tenant-Keys auf Shard 7** (widerspricht `docs/SPEC.md` §6.1 `S-01` / `D-37`; wird durch `WP-M2` ersetzt).
    2. `src/lsm/lock_order.rs:48-84` weicht von `docs/SPEC.md` §4 `R-5` ab (`RANK_DOCUMENT_INTENT=100`, `RANK_FLUSH_MUTEX=300`, fehlende `250`/`450`/`550`; `pending_commit_queue` noch `tokio::sync::Mutex`).
    3. `Cargo.toml` enthält noch `lru` (`RUSTSEC-2026-0253`), `quick_cache`/`block-cache-v2`, `uuid`, `memmap2`, `inspect` und bindet `contextra-sync` noch nicht ein.
    4. Vollständige 8-Binary-Suite + `--features fault-injection,test-hooks` + `clippy --all-targets` + `deny` am `7c4f50b80` nicht vollständig durchgelaufen (Baseline-Lauf auf `868a64362`: 498 PASS / 17+1 FAIL / 12 IGNORED; `erasure::` auf `7e17f1b58`: 14/14 Unit + 12/12 Core PASS).
- **Verifikation 2026-12-02 (`ffd684acb` + Working Tree):** Clippy `-D warnings` = 0 in 5 Feature-Kombinationen, `fmt` = 0; `nextest --features fault-injection,test-hooks`: 581 Tests, 560 PASS / 17 FAIL / 4 TIMEOUT (vorher am HEAD: 19 FAIL + 6 TIMEOUT; alle verbleibenden Fehler vorbestehend, Zuordnung `WP-T2`/`WP-L1`); Erasure 33/33 PASS (inkl. 7 Crash-Phasen); `contextra` `deletion_e2e` 2/2 PASS, `test_tdel_1` 10/10.
- **Aktive Blocker:**
  - `R1.1` / `R1.2`: `contextra_sys::DirLock` (`WP-L1`), `ContextraError::{Poisoned, DurabilityOutcomeUnknown}` + `DurabilityMode` in `contextra-types` (`WP-W1`), `SequenceLogSsiValidator::forget_range` + `TxBuffer<(Bytes, Bytes)>` in `contextra-mvcc` (`WP-T2`/`WP-W1`).
  - `R2.1`: `StorageEngine::scan*` auf `KvPair = (Bytes, Bytes)` + `ReadSet::record_prefix` (`WP-R2`, `range_scan` aktuell `3,15×` `redb`).

---

## 2. Work-Package-Board (1:1 zu `PLAN.md`)

| WP-ID | `TASKS`-Ref | Titel | Status | Owner/Lock | Berührte Dateien (Kurz) | Abhängigkeiten | Nächster Schritt |
|---|---|---|---|---|---|---|---|
| `WP-B1` | `R0.1` | Test-Harness-Konsolidierung (8 Binaries) | **DONE** | – | `Cargo.toml:11,67-100`, `tests/*` | – | Abgeschlossen (`DEC-23`) |
| `WP-M1` | *(v3.0)* | MemTable Zwei-Band-Sharding (`DEC-24`) | **DONE (überholt)** | – | `memtable.rs:79-250,516-626` | `WP-B1` | Durch `WP-M2` (`S-01`) ablösen (`t:*` → Shard 7) |
| `WP-T1` | *(Vorarbeit)* | `WalFaults`-Instanz & erste Guard-Fixes | **DONE (Teil)** | – | `wal/fault.rs`, `tests/core/{flush_durability,no_*}.rs` | `WP-B1` | Rest der `17+1` roten Tests in `WP-T2`/`WP-W1` |
| `WP-R1` | *(S-05 Teil 1)* | `seek_start_block`, Lock-Release, `scan_bytes` | **DONE (Teil 1)** | – | `sstable/reader_ext.rs:161-198`, `lsm/scan.rs:116-126`, `ops/read.rs:328-357` | `WP-B1` | Teil 2 in `WP-R2` |
| `WP-G1` | `R0.2` | I/O-Seam, `SieveCacheBackend`-Alleinstand, Deps-Cleanup, Clippy-Nullstand (+ `WP-G1b`) | **DONE (Review ausstehend)** | – | `Cargo.toml`, `util.rs`, `io_seam{.rs,/real_fs.rs}`, `lsm/{engine,recovery}.rs`, `sstable/**`, `wal/**`, `tests/**` | `WP-B1` | Maker-Checker-Review (frische Sitzung); Rest-Temp-Namen → `WP-W1` |
| `WP-E0` | `R0.3a` | Entschlackung & Härtung `StoreErasureKernel` (`E-34`) | **DONE (Review ausstehend)** | – | `Cargo.toml` (`-inspect`), `erasure/mod.rs` (Replay `Sealed`), `tests/core/erasure_crash_phases.rs` | `WP-G1` | Maker-Checker-Review; Folgebefunde (a)–(d) in `TASKS.md` |
| `WP-L1` | `R1.1` / `R1.2` | `StoreLifetime`, `contextra_sys::DirLock` & `closed` | **TODO** | – | `lsm/{lifetime,engine,recovery,ops,config,observer}.rs`, `manifest/core.rs`, `util.rs`, `system_pressure.rs` | `WP-E0`, `R1.1` (`sys`) | `StoreLifetime` + `contextra_sys::DirLock` + `StoreSpawner` |
| `WP-M2` | `R1.2` | `MemTable` 64-Bit-Hash-Sharding & 16-Way-Merge (`S-01`) | **DONE (Review ausstehend)** | – | `memtable.rs`, `tests/core/memtable_shard_*.rs` | `WP-B1` | `DEC-48`; Maker-Checker-Review; Bench-Gate nur rauschbehaftet gemessen |
| `WP-T2` | `R1.2` | `LeaderCancelGuard` (`parking_lot`), `forget_range`, `17+1`-Fixes | **TODO** | – | `lsm/engine.rs`, `lsm/ops/write.rs`, `tests/{core,stress,differential}/*`, `proc_fd_exhaustion.rs` | `WP-B1`, `R1.2` (`mvcc::forget_range`) | `pending_commit_queue` auf `parking_lot::Mutex`, `forget_range`, rote Tests grün |
| `WP-F1` | `R1.2` | Golden-Fixtures (`MFW2`/`MFW3`/`MFW4`, `CMAN`/`MFMN`, `MFSX`/`MFST`) | **TODO** | – | `tests/fixtures/*`, `tests/core/format_golden_compat.rs` | `WP-B1` | Binäre Fixtures + Korruptions-Checks erzeugen |
| `WP-W1` | `R1.2` | WAL v4 (`MFW4`), `DurabilityMode`, Flusher-Drain, `Bytes`-Write, `WalError` | **TODO** | – | `wal/{error,encode,flusher,hmac,io,mod,replay}.rs`, `lsm/{config,group_commit,ops/write,ops/compaction,recovery}.rs` | `WP-L1,G1,F1,T2`, `R1.1` (`types`), `R1.2` (`mvcc`) | `MFW4` CRC-32 Default, `MemoryOnly` ohne WAL, Poison-Drain-Fix, `Bytes` in `TxBuffer`/`WalOp` |
| `WP-X1` | `R1.2` | `lock_order.rs` (`100..960`), Debug-Checker, `contextra-sync` | **TODO** | – | `Cargo.toml`, `-src/sync.rs`, `lsm/{lock_order,engine}.rs`, `wal/mod.rs`, `tests/core/lock_order_registry.rs` | `WP-W1` | Ränge exakt nach `R-5` angleichen; `debug_assertions`-Stack-Checker |
| `WP-R2` | `R2.1` | `StorageEngine` `KvPair = (Bytes, Bytes)`, lazy k-Way-Merge, `ReadSet::record_prefix` | **TODO** | – | `lsm/{ops,ops/read,scan}.rs`, `sstable/reader_ext.rs`, `benches/redb_comparative_bench.rs` | `WP-E0,M2,W1`, `R2.1` (`ports`, `mvcc`) | `limit`-Pushdown, `check_accumulator = true`, `range_scan` ≤ 1,5× `redb` |
| `WP-D1` | Backlog P2 | `ENOSPC`-Degraded-Modus (`RESERVE` + `StorageHealth::DiskFull`) | **TODO** | – | `src/reserve.rs`, `lsm/{engine,recovery}.rs`, `wal/io.rs`, `tests/fault/enospc_degraded.rs` | `WP-W1` | Backlog P2 nach `R1.2` |
| `WP-A1` | `R2.1`+ | Schichtung (`limits`/`health`), `-kv/mod.rs`, Clippy-/Feature-Matrix | **TODO** | – | `limits.rs`, `health.rs`, `-kv/mod.rs`, `util.rs`, `lib.rs`, `lsm/{engine,scan,commit}.rs`, `*.md` | `WP-E0,R2,X1` | Zyklen brechen, Tier-C-Demotions, volle Feature-Matrix grün |
| `WP-K1/E1/E2/E3/C1` | – | *Altlasten: Compliance-Apparat & CommitOrderGate* | **CANCELLED** | – | – | – | Abgelöst durch `D-34` Rev. 6 (`E-34`) & `D-26` |

---

## 3. Offene Übergaben / Cross-Crate-Handoffs

- **`[H-1 · R0.3a -> contextra-engine]`:** Nach `WP-E0` verdrahtet `contextra-engine` (`LayerRegistry` in `collection/mod.rs`/`lifecycle.rs`) `TextErasure`, `HnswErasure` und `GraphErasure`, sodass `StoreErasureKernel::accept` alle aktiven Layer dynamisch in `expected_layers` übernimmt (`deletion_e2e::test_tdel_1` und `D-06` `drop_collection`).
- **`[H-2 · R1.1 -> contextra-sys & contextra-types]`:**
  - `WP-L1` benötigt `contextra_sys::DirLock` (`File::try_lock()` auf `.dirlock` ohne Unlink-on-Drop), `write_atomic` und `sync_dir` (`D-27`, `R-4`).
  - `WP-W1` benötigt `ContextraError::Poisoned` / `DurabilityOutcomeUnknown` (bei `size_of::<ContextraError>() <= 24`, `R-6`) sowie `contextra_types::DurabilityMode::{Synced, Buffered, MemoryOnly}` (`D-31`).
- **`[H-3 · R1.2 -> contextra-mvcc]`:**
  - `WP-T2` benötigt `SequenceLogSsiValidator::forget_range(first_seq, last_seq)` (Fix für `S-12`).
  - `WP-W1` benötigt `TxBuffer<(Bytes, Bytes)>` für den Zero-Copy-Write-Pfad (`S-04`).
- **`[H-4 · R2.1 -> contextra-ports & contextra-mvcc]`:**
  - `WP-R2` benötigt `pub type KvPair = (Bytes, Bytes)` in `contextra_ports::StorageEngine::{scan, scan_prefix, scan_prefix_tracked, scan_prefix_at, scan_bounded, scan_prefix_bounded, put_batch}` (`S-05`) sowie `ReadSet::record_prefix` in `contextra-mvcc`.
- **`[H-5 · R0.2 -> contextra-crypto]`:** `cargo clippy -p contextra-store --all-targets` schlug laut Evidenz wegen `indexing_slicing` in `contextra-crypto/src/deletion_proof/creation.rs:398` fehl; wird durch Löschung von `deletion_proof/` in `R0.2` (`D-29`) behoben.
