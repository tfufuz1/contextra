# STATUS.md — `contextra-store` (Live-Board)

> Stand: 2026-12-01 · Normative Basis: `docs/SPEC.md` (MSA v3.0, HEAD `a4dfa1e79`).
> Pflege-Regeln → `AGENTS.md` §3. Erledigte Details werden zu einer Zeile verdichtet.

## 1. Gesamtstand
- **Phase:** MSA v3.0 Abgleich abgeschlossen; **4/14 WPs DONE** (`WP-B1`, `WP-M1`, `WP-T1`, `WP-R1`), **5 WPs CANCELLED** (`D-34`/`D-26`).
- **Letzter verifizierter Build-/Test-Stand:** `WP-B1` (8 Harness-Binaries, 25,8 s `cargo check --tests`), `WP-M1` (19/19 Unit + 5/5 Integration), `WP-T1` (Guards + `flush_durability` grün), `WP-R1` (`scan_seek_and_lock_release` grün). Vollständige Feature-Matrix + `clippy --all-targets` am Workspace-Root ausstehend.
- **Aktive Blocker:** `test_chaos_task_massacre` (`WP-T2`); `ContextraError`-Shrink `≤ 24 B` in `contextra-types` (`R-6` für `WP-W1`); `StorageEngine::scan` `(Bytes, Bytes)` in `contextra-ports` (`S-05` für `WP-R2`).

## 2. Work-Package-Board
| WP-ID | Titel | Status | Owner/Lock | Berührte Dateien (Kurz) | Abhängigkeiten | Nächster Schritt |
|---|---|---|---|---|---|---|
| `WP-B1` | Build-Konsolidierung (8 Binaries) | **DONE** | – | `Cargo.toml`, `tests/*` | – | Abgeschlossen (`DEC-23`) |
| `WP-M1` | MemTable-Band-Invariante (`S-01`) | **DONE** | – | `memtable.rs`, `ops/compaction.rs` | `WP-B1` | Abgeschlossen (`INV-MT-SHARD-1`) |
| `WP-T1` | Testdefekte & Determinismus (`S-06`) | **DONE** | – | `tests/*`, `wal/fault.rs`, `commit_tests.rs` | `WP-B1` | Abgeschlossen (`DEC-29`) |
| `WP-R1` | Scan-Seek, Lock-Release & `scan_bytes` | **DONE** | – | `sstable/reader_ext.rs`, `lsm/scan.rs`, `engine.rs` | `WP-M1` | Abgeschlossen (Kern `S-05`) |
| `WP-L1` | `StoreLifetime`, `DirLock` (`sys`), `closed` | **TODO** | – | `lsm/{lifetime,engine,recovery,ops}.rs`, `manifest/core.rs`, `util.rs` | `WP-B1` | `StoreLifetime` + `contextra_sys::DirLock` |
| `WP-G1` | I/O-Seam, `copy_durable`, `uuid`/`memmap2` raus | **TODO** | – | `Cargo.toml`, `io_seam/**`, `wal/mod.rs`, `lsm/engine.rs`, `scanner/*` | `WP-B1` | `RealFs` isolieren, `uuid`/`memmap2` raus |
| `WP-F1` | Golden-Fixtures (WAL/Manifest/SST) | **TODO** | – | `tests/fixtures/*`, `tests/core/format_golden_*.rs` | `WP-B1` | Fixtures generieren |
| `WP-T2` | `chaos_task_massacre` & `LeaderCancelGuard` | **TODO** | – | `lsm/ops/write.rs`, `tests/fault/chaos_task_massacre.rs` | `WP-B1` | `parking_lot::Mutex` im Cancel-Guard |
| `WP-W1` | Flusher-Fix, CRC-32 Default, `WalError` (`S-03/04`) | **TODO** | – | `wal/{error,flusher,io,mod,hmac}.rs`, `lsm/{config,group_commit,ops/write}.rs` | `WP-L1,G1,F1,T2` | Wartet auf W1-Vorläufer |
| `WP-E0` | Rückbau `StoreErasureKernel` (`D-34`) | **TODO** | – | `src/erasure/**` (D), `lib.rs`, `lsm/{engine,recovery,ops/compaction}.rs` | `WP-W1` | Wartet auf `WP-W1` |
| `WP-R2` | Port `(Bytes, Bytes)`-Scan & SSI-Prefix (`S-05`) | **TODO** | – | `lsm/{ops,ops/read,scan}.rs`, `memtable.rs` | `WP-R1,E0` | Wartet auf `contextra-ports` + `WP-E0` |
| `WP-X1` | `lock_order.rs` + `debug_assertions`-Checker | **TODO** | – | `lsm/lock_order.rs`, `sync.rs`, `tests/core/lock_order_registry.rs` | `WP-E0` | Wartet auf `WP-E0` |
| `WP-D1` | ENOSPC-Degraded-Modus (`RESERVE`) | **TODO** | – | `src/reserve.rs`, `lsm/{recovery,engine}.rs`, `wal/io.rs` | `WP-W1` | Backlog P2 |
| `WP-A1` | Clippy-Matrix, Layering-Guard, API-Sync | **TODO** | – | `limits.rs`, `health.rs`, `lib.rs`, `scanner/*`, `*.md` | `WP-E0,R2,X1` | Abschluss-Sweep |
| `WP-K1/E1/E2/E3/C1` | *Altlasten: Erasure-Apparat & CommitOrderGate* | **CANCELLED** | – | – | – | Abgelöst durch `D-34` & `D-26` (MSA v3.0) |

## 3. Offene Übergaben / Handoff-Notizen
- `[2026-12-01] [principal-eng] [MSA-v3.0]`: `API.md`, `SPEC.md`, `PLAN.md`, `STATUS.md` und `AGENTS.md` auf `docs/SPEC.md` (MSA v3.0) umgestellt. `WP-K1`, `WP-E1..E3` (`D-34`) und `WP-C1` (`D-26`) gestrichen; durch `WP-E0` (Erasure-Rückbau) und `S-01..S-07` ersetzt.
- `[2026-12-01] [principal-eng] [WP-W1]`: Benötigt `ContextraError::Poisoned` / `DurabilityOutcomeUnknown` in `contextra-types` (`R-6`).
- `[2026-12-01] [principal-eng] [WP-R2]`: Benötigt `StorageEngine::scan` / `scan_prefix` auf `(Bytes, Bytes)` in `contextra-ports` (`S-05`).
- `[2026-12-01] [principal-eng] [WP-L1]`: Benötigt `contextra_sys::DirLock` via `File::try_lock()` (`D-27`, `R1.1`).
