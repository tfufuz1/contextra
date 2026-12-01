# PLAN.md — `contextra-store` (Disjunkte Implementierungs- & Optimierungsspezifikation)

> Stand: 2026-12-01 · Normative Basis: `docs/SPEC.md` (MSA v3.0, §6.2 `S-01..S-07`, §9 `R0..R4`).
> Entscheidungen `DEC-xx` → `SPEC.md` §1 · Status & Locks → `STATUS.md`.
> Befehle: `RUSTUP_TOOLCHAIN=stable cargo test -p contextra-store --locked` (bzw. Conda 1.89).

## 1. Schwachstellen- & Optimierungsmatrix
| ID | Komponente | IST-Schwachstelle (Beleg) | Maßnahme / Optimierung & Trade-off | Prio | MSA-Ref | WP |
|---|---|---|---|---|---|---|
| **S-01** | `memtable::shard_for` | `((val * 16) / 65536)` verwarf Byte 1; Tenant-Keys landeten auf Shard 7; Band-Prädikate inkonsistent | **DONE (`WP-M1`):** Zwei-Band-Invariante `INV-MT-SHARD-1` (`band_overlap`) + $O(n \log 16)$ `iter()` | P0 | §6.2 `S-01` | `WP-M1` (DONE) |
| **S-02** | `DirLock` | Öffnet nur `.dirlock` ohne echtes OS-Locking (`PLAT-F04`) | Echter exklusiver OS-Lock über `contextra_sys::DirLock` (`File::try_lock()`) + `StoreLifetime` | P0 | §6.2 `S-02`, `D-27`, `R1.1` | `WP-L1` |
| **S-03a** | `LeaderCancelGuard::drop` | Nutzt `try_lock()` (`write.rs:768-780`) → Livelock bei Follower-Kollision | Synchrones `parking_lot::Mutex` statt `try_lock` + `Action::Block`/`abort()`-Test | P0 | §6.2 `S-03`, `R0.3`/`R1.2` | `WP-T2` |
| **S-03b** | `wal/flusher.rs` | Poison-Drain verwirft `Truncate`/`Scan`/`Rewrite`; `guards_len == 0` hebelt D-04 aus; Drain dupliziert; `flusher_last_hmac` tot | Nur `Append` bei Poison ablehnen; Control-Cmds in `pending_cmd` behalten; Drain deduplizieren | P0 | §6.2 `S-03`, `R1.2` | `WP-W1` |
| **S-03c** | Lock-Hierarchie | `compaction.rs:21,60` (`flush→commit`) & `write.rs` (`commit→intent`) verletzen `lock_order.rs` | `lock_order.rs` an reale Ränge angleichen (`flush=190`, `intent=990`, `250/420/450`) + `debug_assertions`-Checker | P1 | §6.2 `S-03`, `R-5`, `R1.2` | `WP-X1` |
| **S-04** | `DurabilityMode` & Allokationen | `WalNoHmac`/`MemoryOnly` rechnen HMAC-SHA256 (`write.rs:508,545`); 4–5× Key/Val-Clones; unbedingtes `all_wal_entries.clone()` (`:947`) | Default-WAL auf CRC-32 IEEE (HMAC nur bei Verschlüsselung); `MemoryOnly` ohne WAL; `Bytes`-Zero-Copy & bedingtes Observer-Cloning | P1 | §6.2 `S-04`, `D-29`, `D-31`, `R1.2`/`R2.2` | `WP-W1` |
| **S-05** | `StorageEngine` Scan & SSI | `Vec<(Vec<u8>,Vec<u8>)>` (242 KB DHAT, 3,15× `redb`); `_per_source_limit` tot (`scan.rs:90`); `scan_prefix_at` setzt `check_accumulator = false`; `scan_prefix_tracked` ohne `ReadSet::record_prefix` | `WP-R1` (DONE): `seek_start_block`, Lock-Freigabe vor I/O, `scan_bytes`. `WP-R2`: Port auf `(Bytes, Bytes)`, Limit-Pushdown, Accumulator-Guard, `ReadSet::record_prefix` | P1 | §6.2 `S-05`, `R2.2` | `WP-R1` (DONE), `WP-R2` |
| **S-06** | `io_seam.rs` & Tests | Rest-`tokio::fs` (`wal/mod.rs`, `lsm/engine.rs`, `scanner/*`); `copy_durable` lädt Datei in `Vec<u8>`; `uuid`/`memmap2` ungenutzt | `WP-T1` (DONE) fixte Test-Defekte. `WP-G1`: `RealFs` isolieren, `copy_durable` streaming, `tokio::fs` → `StoreIo`, `uuid`/`memmap2` raus | P0 | §6.2 `S-06`, `R0.2`/`R0.3` | `WP-T1` (DONE), `WP-G1` |
| **S-07** | `StoreErasureKernel` (Altlast) | 8-MiB-Boot-Journal, `ErasureLedger`, `PendingDelete`-Saga, unverdrahtete `LayerRegistry` (`D-34`) | Rückbau `src/erasure/**` → pragmatisches Löschmodell (Tombstone + `delete_prefix` + `compact()`) | P1 | §5, `D-34`, `R1.4` | `WP-E0` |
| **S-08** | `ContextraError` & `WalError` | `Poisoned`/`DurabilityOutcomeUnknown` nur als `Storage(String)` (`R-6`) | Internes `WalError` → typsicheres `ContextraError::Poisoned` / `DurabilityOutcomeUnknown` (nach `types`-Update) | P1 | `R-6`, `R1.2` | `WP-W1` |

## 2. Abhängigkeitsgraph (DAG) & Strikte Disjunktheit
```
DONE: WP-B1, WP-M1, WP-T1, WP-R1
CANCELLED (D-34 / D-26): WP-K1, WP-E1, WP-E2, WP-E3, WP-C1

WP-B1 (DONE) ──┬─► WP-L1 (StoreLifetime + DirLock) ──┐
               ├─► WP-G1 (IoSeam + Deps-Cleanup) ────┼─► WP-W1 (Flusher + DurabilityMode + WalError)
               ├─► WP-F1 (Golden-Fixtures) ──────────┤         │
               └─► WP-T2 (Cancel-Safety / Chaos) ────┘         ▼
                                                        WP-E0 (Erasure-Rückbau D-34) ──► WP-R2 (Port Bytes + SSI)
                                                                                               │
                                                                                               ▼
                                                        WP-X1 (Lock-Order-Checker) ────► WP-D1 (ENOSPC) ──► WP-A1 (Lint/API-Sync)
```
**Disjunkte Datei-Ownership:** Kein paralleles WP teilt sich dieselbe Produktionsdatei. `lsm/ops/write.rs` wird sequentiell (`WP-T2` → `WP-W1`) bearbeitet; `lsm/recovery.rs` sequentiell (`WP-L1` → `WP-E0`).

## 3. Disjunkte Arbeitspakete (`WP-xx`)

### `WP-L1` — `StoreLifetime`, `DirLock` (`contextra-sys`) & `closed`-Guard (`R0.3` / `R1.1`)
1. **Ziel & DEC:** `DEC-25`, `DEC-43` (`S-02`). Echter OS-Lock über `contextra_sys::DirLock` (`File::try_lock()`), gebundene Task-Lebensdauer und fail-closed `close()`.
2. **Scope:**
   - Create: `src/lsm/lifetime.rs`, `tests/core/lsm_lifecycle.rs`, `tests/core/no_untracked_spawn.rs`.
   - Modify: `src/lsm/engine.rs`, `src/lsm/recovery.rs`, `src/lsm/ops.rs`, `src/lsm/config.rs`, `src/manifest/core.rs`, `src/util.rs`, `src/lsm/observer.rs`, `src/system_pressure.rs`, `tests/core/resource_leaks.rs`.
   - Out-of-Scope: WAL-Flusher-Logik (`WP-W1`), Erasure-Rückbau (`WP-E0`).
3. **Abhängigkeiten:** Depends on `WP-B1` (DONE) · Unblocks `WP-W1`, `WP-E0`.
4. **Implementierungsschritte:**
   - `StoreLifetime { dir_lock: contextra_sys::DirLock, tracker: TaskTracker, cancel: CancellationToken }` + `StoreSpawner`.
   - `DirLock` aus `Manifest` in `StoreLifetime` verschieben; `open()` wartet bei `WouldBlock` mit `Clock`-Backoff bis `dir_lock_wait`.
   - Alle Hintergrund-Tasks über `StoreSpawner` starten (kein untracked `tokio::spawn`).
   - `closed: AtomicBool` in `LsmStorage`; `close()` zweiphasig (Drain+Flush → Shutdown); Schreib-APIs prüfen `closed`.
5. **Verifikations-Gate:** `cargo test -p contextra-store --test core --locked`, `cargo test -p contextra-store --test proc_resource_leaks --locked`, 50× Dir-Lock-Tests.

### `WP-G1` — I/O-Seam, `copy_durable` Streaming & Deps-Cleanup (`R0.2` / `R0.3`)
1. **Ziel & DEC:** `DEC-02`, `DEC-26` (`S-06`). Alle FS-Calls über `StoreIo`, streaming `copy_durable`, ungenutzte `uuid`/`memmap2` entfernen.
2. **Scope:**
   - Create: `src/io_seam/real_fs.rs`, `tests/core/io_seam_temp_names.rs`.
   - Modify: `Cargo.toml` (`uuid`, `memmap2` raus), `src/lib.rs`, `src/io_seam.rs`, `src/wal/mod.rs`, `src/lsm/engine.rs` (`:399,464,480`), `src/scanner/{wal,sstable}.rs`, `tests/core/no_direct_fs_in_production.rs`.
   - Out-of-Scope: `wal/flusher.rs` (`WP-W1`).
3. **Abhängigkeiten:** Depends on `WP-B1` (DONE) · Unblocks `WP-W1`, `WP-E0`.
4. **Implementierungsschritte:**
   - `RealFs` nach `io_seam/real_fs.rs` auslagern; `copy_durable` mit fixem Puffer (64 KiB) statt `Vec<u8>`-Voll-Load implementieren.
   - Einheitliche Temp-Namen `.{ziel}.{pid}.{counter}.tmp` (`AtomicU64`, `create_new` → `write_all` → `sync_all` → `rename` → `sync_dir`).
   - Verbleibende `tokio::fs`-Aufrufe in `lsm/engine.rs`, `wal/mod.rs` und `scanner/*` auf `StoreIo` umstellen.
   - `uuid` und `memmap2` aus `Cargo.toml` entfernen.
5. **Verifikations-Gate:** `cargo test -p contextra-store --test core --locked`, Fault-Crash-Test zwischen `write_all` und `rename`, `cargo clippy -p contextra-store --no-deps --all-targets -- -D warnings`.

### `WP-F1` — Golden-Fixtures (`R0.3`)
1. **Ziel & DEC:** `DEC-04`, `DEC-36`. Deterministische Regressions-Fixtures für WAL V3 (`MFW3`), Manifest v2 (`CMAN` + `MFMN`) und SSTable V4.
2. **Scope:** Create `tests/fixtures/*`, `tests/core/format_golden_*.rs`. Out-of-Scope: Produktionscode.
3. **Abhängigkeiten:** Depends on `WP-B1` (DONE) · Unblocks `WP-W1`, `WP-R2`.
4. **Implementierungsschritte:** Fixtures per `#[ignore]`-Generator erzeugen und mit `blake3`-Prüfsummen im Test verifizieren.
5. **Verifikations-Gate:** `cargo test -p contextra-store --test core format_golden --locked`.

### `WP-T2` — `chaos_task_massacre` & Cancel-Safety (`R0.3` / `R1.2`)
1. **Ziel & DEC:** `DEC-10`, `DEC-44` (`S-03`). Livelock in `LeaderCancelGuard::drop` beheben und `test_chaos_task_massacre` deterministisch grün machen.
2. **Scope:** Modify `src/lsm/ops/write.rs` (`LeaderCancelGuard::drop` + Cancel-Punkte), `tests/fault/chaos_task_massacre.rs`. Out-of-Scope: `DurabilityMode`/`WalError` (`WP-W1`).
3. **Abhängigkeiten:** Depends on `WP-B1` (DONE) · Unblocks `WP-W1`.
4. **Implementierungsschritte:**
   - `LeaderCancelGuard::drop` (`write.rs:768-780`) von `try_lock()` auf synchrones `parking_lot::Mutex` umstellen, sodass Follower nie hängen bleiben.
   - Abbruchpunkte zwischen `prepare_batch` und Ack absichern; Reproduktions-Test mit `Action::Block` + `JoinHandle::abort()` hinzufügen.
5. **Verifikations-Gate:** `test_chaos_task_massacre` 50× grün unter `--features fault-injection,test-hooks`.

### `WP-W1` — Flusher-Fix, `DurabilityMode` (CRC-32 Default) & `WalError` (`R1.2` / `R2.2`)
1. **Ziel & DEC:** `DEC-12`, `DEC-19`, `DEC-42`, `DEC-44` (`S-03`, `S-04`, `R-6`).
2. **Scope:**
   - Create: `src/wal/error.rs`, `tests/fault/durability_outcome_typed.rs`, `tests/core/flusher_window_unguarded.rs`.
   - Modify: `src/wal/flusher.rs`, `src/wal/io.rs`, `src/wal/mod.rs`, `src/wal/hmac.rs`, `src/lsm/config.rs` (`validate_against_features` raus, Passphrase-Redaktion), `src/lsm/group_commit.rs`, `src/lsm/ops/write.rs`.
   - Out-of-Scope: `ContextraError`-Definition in `contextra-types` (externer Vorläufer `R-6`).
3. **Abhängigkeiten:** Depends on `WP-L1`, `WP-G1`, `WP-F1`, `WP-T2` · Unblocks `WP-E0`.
4. **Implementierungsschritte:**
   - `wal/flusher.rs`: Poison-Drain lehnt nur `Append` ab und behält `Truncate`/`Scan`/`Rewrite` in `pending_cmd`; `guards_len == 0`-Zweig entfernen; Drain-Schleife deduplizieren; totes `flusher_last_hmac` entfernen.
   - `DurabilityMode`: Default-WAL nutzt CRC-32 IEEE (`crc32fast`), HMAC-SHA256 nur bei aktivierter Verschlüsselung (`KeyManager`); `WalNoHmac` ohne HMAC; `MemoryOnly` umgeht WAL komplett.
   - `Bytes`-Zero-Copy im Write-Pfad; `all_wal_entries.clone()` nur wenn `observer_registry.has_observers()`.
   - `WalError` auf `ContextraError::Poisoned` / `DurabilityOutcomeUnknown` abbilden.
5. **Verifikations-Gate:** `cargo test -p contextra-store --features fault-injection,test-hooks --locked`, `crash_kill_durability` 30×, `wal_bench` & `lsm_commit_probe_bench` ohne Regression.

### `WP-E0` — Rückbau `StoreErasureKernel` → Pragmatisches Löschmodell (`R1.4` / `D-34`)
1. **Ziel & DEC:** `DEC-41` (`D-34`, §5). Entfernung des unverdrahteten 8-MiB-Boot-Journals, `ErasureLedger`, `PendingDelete`-Saga und `StoreGate`.
2. **Scope:**
   - Delete: `src/erasure/**` (oder Reduktion auf reinen Compaction-Filter-Stub falls nötig), zugehörige Alt-Erasure-Tests.
   - Modify: `src/lib.rs`, `src/lsm/engine.rs`, `src/lsm/recovery.rs`, `src/lsm/ops/compaction.rs`, `src/compaction/engine.rs`.
   - Out-of-Scope: Engine-seitige `drop_collection`-Orchestrierung.
3. **Abhängigkeiten:** Depends on `WP-W1` · Unblocks `WP-R2`, `WP-A1`.
4. **Implementierungsschritte:**
   - `StoreErasureKernel::open_early` (8 MiB Boot-Allokation + 3 Syncs) aus `LsmStorage::open` entfernen.
   - `LsmStorage::erasure` / `erasure_boot_report` entfernen; `delete` = Tombstone, `drop_collection` = `delete_prefix` + `compact()`.
   - `FlushPurgeFence` auf reine Flush/Compaction-Koordination vereinfachen.
5. **Verifikations-Gate:** `cargo test -p contextra-store --locked`, Boot-Zeit/Allokations-Messung, Tombstone+Compaction-Test.

### `WP-R2` — `StorageEngine`-Port `(Bytes, Bytes)` & SSI-Prefix-Tracking (`R2.2` / `S-05`)
1. **Ziel & DEC:** `DEC-35`, `DEC-45` (`S-05`). `range_scan` ≤ 1,5× `redb` auch über den Port; `ReadSet::record_prefix` in `scan_prefix_tracked`.
2. **Scope:** Modify `src/lsm/ops.rs`, `src/lsm/ops/read.rs`, `src/lsm/scan.rs`, `src/memtable.rs` (Cursor), `benches/redb_comparative_bench.rs`.
3. **Abhängigkeiten:** Depends on `WP-R1` (DONE), `WP-E0`, `contextra-ports` `(Bytes, Bytes)`-Signatur · Unblocks `WP-A1`.
4. **Implementierungsschritte:**
   - `StorageEngine::scan` / `scan_prefix` auf `Vec<(Bytes, Bytes)>` umstellen (0 Kopien); `_per_source_limit` aktiv durchreichen.
   - `scan_prefix_at` setzt `check_accumulator = true` (100k-Guard aktiv); `scan_prefix_tracked` ruft `ReadSet::record_prefix` auf.
5. **Verifikations-Gate:** `redb_comparative_bench` (`range_scan` ≤ 1,5× `redb`), SSI-Prefix-Konflikt-Test.

### `WP-X1` — `lock_order.rs`-Sync & `debug_assertions`-Lock-Checker (`R1.2` / `S-03`)
1. **Ziel & DEC:** `DEC-01` (`R-5`). Lock-Hierarchie widerspruchsfrei an Code angleichen und zur Entwicklungszeit prüfen.
2. **Scope:** Modify `src/lsm/lock_order.rs`, `src/sync.rs`; Create `tests/core/lock_order_registry.rs`.
3. **Abhängigkeiten:** Depends on `WP-E0` · Unblocks `WP-A1`.
4. **Implementierungsschritte:** Ränge laut `SPEC.md` §4.1 angleichen; `debug_assertions`-Rank-Guard implementieren; Test-Suite ohne Rangverletzung durchlaufen lassen.
5. **Verifikations-Gate:** `cargo test -p contextra-store --locked`.

### `WP-D1` — ENOSPC-Degraded-Modus (`P2`)
1. **Ziel & DEC:** `DEC-38`. `RESERVE`-Datei + `StorageHealth::DiskFull`.
2. **Scope:** Create `src/reserve.rs`, `tests/fault/enospc_degraded.rs`; Modify `src/lsm/{recovery,engine}.rs`, `src/wal/io.rs`.
3. **Abhängigkeiten:** Depends on `WP-W1` · Unblocks `WP-A1`.
4. **Verifikations-Gate:** Fault-Test `FailWrite(ENOSPC)` → `DiskFull`, kein Datenverlust.

### `WP-A1` — Clippy-Matrix, Modul-Schichtung & API-Sync (`R0.1` / `R3`)
1. **Ziel & DEC:** `DEC-03`, `DEC-05`, `DEC-06`, `DEC-07`, `DEC-20`, `DEC-22`.
2. **Scope:** Create `src/limits.rs`, `src/health.rs`, `tests/core/layering_guard.rs`; Delete `src/kv/mod.rs`; Modify `src/lib.rs`, `src/util.rs`, `src/scanner/**` (`feature = "inspect"`), alle 5 Markdown-Dateien.
3. **Abhängigkeiten:** Depends on `WP-E0`, `WP-R2`, `WP-X1`.
4. **Verifikations-Gate:** `cargo clippy -p contextra-store --no-deps --all-targets -- -D warnings`, Feature-Matrix (`default`, `fault-injection,test-hooks`, `inspect`, `legacy-wal-key`, `block-cache-v2`, `docid-128`, `memory-only-storage`, `loom`).
