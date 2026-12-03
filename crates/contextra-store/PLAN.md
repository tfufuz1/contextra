# PLAN.md — `contextra-store` (Implementierungs- & Optimierungsspezifikation)

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> **Stand:** 2026-12-02 · **HEAD:** `b792f7f32` (Detail-Analyse `7c4f50b80`) · **Normative Basis:** `docs/SPEC.md` (MSA v3.2, Erratum `E-34`), `docs/ENTSCHEIDUNGEN.md` (Rev. 6, `D-01`…`D-37`), `TASKS.md`
> **Zerlegte Befund- & Stabilisierungsquellen (Rang 5, bei Widerspruch gewinnt `docs/SPEC.md` MSA v3.2):** `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` (`B-03`, `D-01`–`D-07`, `G-03`–`G-06`, `M-05`–`M-07`), `docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md` (`B-02`, `B-05`, `D-01`–`D-06`, `G-03`–`G-05`, `WP-P0-3`, `WP-2B`, `WP-5`, `WP-8`)
> **Architektur-Ring & Klasse:** Ring 1 / Klasse B (`capabilities.toml`, `crates/contextra-store/Cargo.toml:14`) · **Unsafe-Politik:** `#![forbid(unsafe_code)]` (`src/lib.rs:30`)
> **Erlaubte interne `[dependencies]`:**
> - **SOLL (`docs/SPEC.md` §3.1 & `capabilities.toml:178`):** `contextra-crypto`, `contextra-mvcc`, `contextra-ports`, `contextra-sync`, `contextra-sys`, `contextra-types`
> - **IST (`Cargo.toml:31-37` am `b792f7f32`):** `contextra-types`, `contextra-ports`, `contextra-sys`, `contextra-mvcc`, `contextra-crypto` *(Fehlstand: `contextra-sync` noch nicht in `Cargo.toml`, lokale Fassade `src/sync.rs` existiert noch)*
> **Zugeordnete `TASKS.md`-Phasen:** `F0.5` (Workspace/CI/Clippy-Matrix), `F1.1` (Rückbau Welle 1: `LruBlockCacheBackend`/`lru`/`block-cache-v2`/`uuid`/`memmap2`), `F1.2` (Erasure-Entschlackung & Löschkern-Härtung `WP-E0`), `F1.3` (Fundament `DirLock`/`ContextraError`-Sync), `F1.4` (`S-01`/`S-03`/`S-04`, `MFW4`, `MemTable` Hash-Sharding, Lock-Ordnung `R-5`, rote Tests), `F3.2` (`S-05` `StorageEngine` `(Bytes, Bytes)` & lazy k-Way-Merge), `F4.1` (Deep-Checks & `redb`-Abnahme)

---

### Quellen- & Befund-Traceability (`SPEC.md` · `Fehlerinventar` · `Audit-Plan`)
| Quelle & ID | Befund / Vorgabe für `contextra-store` | Ziel-WP | `TASKS.md` |
| --- | --- | --- | --- |
| Fehlerinventar `G-03`, `M-07` · `SPEC` §3.2 #4–5, §4 `R-4`/`R-7` | `LruBlockCacheBackend`/`lru` (`RUSTSEC-2026-0253`), `quick_cache`/`block-cache-v2`, `uuid`, `memmap2` raus; `SieveCacheBackend` alleiniger Standard; `RealFs` in `io_seam/real_fs.rs` | `WP-G1` | `F1.1` |
| Fehlerinventar `M-07` · `SPEC` §3.2 #2, §5, `D-34` Rev. 6 (`E-34`) | `erasure/ledger.rs`, `FlushPurgeFence`, `src/scanner/` löschen; `StoreErasureKernel` behalten & härten (`K-51` `ResolvedScope`, lazy/≤ 64 KiB `Journal`, dynamische `expected_layers`) | `WP-E0` | `F1.2` |
| Fehlerinventar `D-07`, `G-04` · Audit `WP-5` · `SPEC` §4 `R-4`, `D-27` | Zentrales `contextra_sys::DirLock` + `StoreLifetime`/`StoreSpawner` + fail-closed `closed` (inkl. `proc_resource_leaks` FD-Check) | `WP-L1` | `F1.3`, `F1.4` |
| Fehlerinventar `D-01`–`D-04`, `D-06`, `B-03`, `G-05`, `G-06`, `M-05`, `M-06` · Audit `WP-P0-3`, `WP-2B`, `WP-8` · `SPEC` §4 `R-5`/`R-6`, §6.1–§6.3 | `MemTable` Hash-Sharding + 16-Way-Merge (`256` Batch); `WAL_V4_HEADER` (`MFW4`), `DurabilityMode`, `LeaderCancelGuard` (`parking_lot`), `flusher.rs` Poison-Drain + `ContextraError::{Poisoned, DurabilityOutcomeUnknown}`, `lock_order.rs` `100..960` + `contextra-sync`; alle 17+1 roten Tests + `commit_tests.rs:391` + `wal_bench.rs` (`iter_custom`) + `redb_operation_sequence.rs`; Golden-Fixtures; Runner-Build (`stress__store`), `unsafe`-Scanner `store=1` & Panic-Ratchet (`1 256`) | `WP-M2`, `WP-T2`, `WP-W1`, `WP-F1`, `WP-X1` | `F1.4` |
| Fehlerinventar `D-05` · Audit `WP-2B` · `SPEC` §6.4 `S-05`, §8.3 | `StorageEngine` auf `KvPair = (Bytes, Bytes)`, lazy k-Way-Merge + `limit`-Pushdown + `check_accumulator = true` + `ReadSet::record_prefix`, bedingtes Observer-Cloning (`write.rs:947`) → `range_scan ≤ 1,5× redb`; Deep-Checks (`Loom`/`Miri`/`Fuzz`) | `WP-R2`, `WP-A1` | `F3.2`, `F4.1` |

---

## §1 Verifizierte Ist-Baseline & Evidenz (`HEAD b792f7f32`, Basis-Analyse `7c4f50b80`)

Alle Angaben sind am `HEAD 7c4f50b80` gegen Code, `evidence/2026-12-01-store-commit-durchsatz/README.md` (Messbasis `868a64362`), `docs/SPEC.md` §10.2 und gezielte Testläufe verifiziert.

### 1.1 Belastbare Messwerte (`ext4` auf `/dev/vda`, 2 vCPU, `require_real_fsync()` bestanden)
- **WAL-`fsync` je Commit (`strace` über `examples/commit_path_counts.rs`):**
  - 1 Writer (101 Commits): **1,00 `fsync`/Commit** (`(114 - 13) / 101`, `0 fdatasync`).
  - 32 Writer × 4 Commits (128 Commits): **25,6 Commits/`fsync`** (5 `fsync` in 3 Läufen identisch).
  - Einzel-Put-Commit (`lsm_commit_probe_bench`, 1 000 Commits, orientierend): Mittel **294,5–299,8 µs**, davon **`flusher_fsync` 71,5–73,0 %** (`wal_ack` 95,7 %, `flusher_write` 11,1–12,1 %, `prepare` 2,3 %, `flusher_window_wait` 0,15 µs).
- **Vergleich `contextra-store` vs. `redb` (`ext4`, Release, `sample-size 10`, Verhältnisse innerhalb derselben Sitzung belastbar):**
  - `sequential_write` (100 Tx à 100 Puts): `86,0 ms` vs. `68,4 ms` = **1,26×** (Ziel `§8.3`: ≤ 1,5× → erfüllt).
  - `mixed_workload`: `7,04 ms` vs. `4,18 ms` = **1,68×** (Ziel `§8.3`: ≤ 2,0× → erfüllt).
  - `random_read`: `0,72 µs` vs. `0,89 µs` = **0,81×** (schneller als `redb`; Ziel `§8.3`: ≤ 1,0× → erfüllt).
  - `range_scan` (500er-Scan): `133,5 µs` → nach Vorreservierung `results` in `read.rs:296,344` `132,4 µs` vs. `42,1 µs` = **3,15×** (Ziel `§8.3`: ≤ 1,5× → **offen**, blockiert durch `Vec<(Vec<u8>, Vec<u8>)>` in `contextra-ports/src/storage.rs:242-264`).
- **Heap-Allokationen (Valgrind DHAT, Differenzmessung):**
  - Einzel-Commit (`commit_path_counts`): **≈ 45,7 Blöcke / ≈ 7,98 KB** (Hauptposten: `BoxFuture` `2 232 B`, `tx_buffer` `IndexOp`-`Vec` `1 024 B`, `Payload-Vec` `512 B`, `WalFile::write_all` `329 B`, `WalEntry::to_bytes` `329 B`, 2× `spawn_blocking` je `256 B`).
  - 500er-`range_scan` (`scan_path_counts`): **`1 089,8` Blöcke / `242 623 B`** (vor Vorreservierung `1 097` Blöcke / `267 680 B`, `-9,4 %` Bytes); **`1 000` Blöcke** entfallen auf `to_vec()`-Kopien in `src/lsm/ops/read.rs:368`.
- **Widerlegte Annahmen (`D-03`, `D-04`):**
  - Die älteren Verhältnisse `19,6×` / `29,7×` / `6,4×` stammten von `tmpfs` und sind laut `D-03` ungültig.
  - Der Verdacht „unbedingtes 100-µs-Flusher-Fenster im Standardpfad“ ist für `LsmConfig::default()` widerlegt (`wal_flusher_window_micros: Some(0)` in `src/lsm/config.rs:175`; Regressionstest `tests/core/commit_flusher_window_single_writer.rs` per Mutation nachgewiesen: mit `D-04` 0,01 s grün, ohne `D-04` nach 2,15 s rot).

### 1.2 Verifizierter Stand der als `DONE` markierten Pakete & `17+1` rote Tests am `HEAD 7c4f50b80`
| WP / Bereich | Verifikationsbefund direkt am Code (`HEAD 7c4f50b80`) | Konsequenz für MSA v3.2 |
|---|---|---|
| `WP-B1` (Test-Harness) | **Umgesetzt:** `Cargo.toml:11` (`autotests = false`), `:67-100` (8 Binaries: `core`, `fault`, `legacy`, `differential`, `stress`, `loom_gate`, `proc_fd_exhaustion`, `proc_resource_leaks`). | Abgeschlossen. |
| `WP-M1` (`MemTable` Zwei-Band) | **Zwischenstand (`DEC-24`), normativ überholt:** `src/memtable.rs:79-250, 516-626` nutzt Zwei-Band-Sharding (`INV-MT-SHARD-1`: Hash-Band `[b"__", b"_\x60")`, sonst `(b0<<8\|b1)*16/65536`). **Bruch zu MSA v3.2 §6.1 (`S-01`) & `D-37`:** Alle Tenant-Keys `t:*` (`0x743a`) landen zu 100 % auf Shard 7 (`(0x743a * 16) / 65536 == 7`). | Wird in `F1.4` durch **`WP-M2`** ersetzt (reines 64-Bit-Hash-Sharding über den gesamten Key + 16-Wege-`BinaryHeap`-Merge mit `MEMTABLE_SCAN_BATCH = 256`). |
| `WP-T1` (`WalFaults` & Guards) | **Teilumfang umgesetzt:** `src/wal/fault.rs:1-235` (`WalFaults`, `Latch`, `TxMatch`, `Action`), 0 globale Fault-Statics in `src/wal/`/`src/lsm/`; am `7c4f50b80` laufen `flush_durability`, `no_direct_fs_in_production`, `no_test_hooks_in_release_api`, `no_encryption_feature` **grün** (`core`: 6/7 gezielt grün). **Noch rot am `7c4f50b80`:** `wal_backpressure::test_wal_try_append_backpressure_when_queue_full` (`:154`), `wal_backpressure::test_wal_append_blocks_until_flusher_frees_capacity` (`:256`), `group_commit_follower_timeout_chain::test_follower_timeout_chain_integrity` (`:52`) sowie Altlasten der `17+1`-Liste; `commit_tests.rs:391` heißt noch `..._d26`. | Restliste der `17+1` roten Store-Tests wird in **`WP-T2`** und **`WP-W1`** (`F1.4`) vollständig behoben. |
| `WP-R1` (`seek_start_block`, `scan_bytes`) | **Teil 1 umgesetzt:** `src/sstable/reader_ext.rs:161-198` (`seek_start_block` + Upper-Bound-Pruning), `src/lsm/scan.rs:116-126` (Lock-Freigabe vor SST-I/O), `src/lsm/ops/read.rs:328-357` & `src/lsm/engine.rs:166-173` (`scan_bytes`), `tests/core/scan_seek_and_lock_release.rs` **grün**. **Offen:** `collect_visible_entries` baut weiter `BTreeMap` (`scan.rs:97`), `_per_source_limit` ungenutzt (`scan.rs:90,188`), `check_accumulator = false` in `scan_prefix_at`/`scan_bytes` (`read.rs:254,338`), fehlendes `ReadSet::record_prefix` (`read.rs:53-66`), Port auf `Vec<u8>` (`lsm/ops.rs:42-95`). | Teil 2 folgt in **`WP-R2`** (`F3.2`). |
| `StoreErasureKernel` (`E-34`) | **Kern funktionsfähig:** `14/14` Lib- + `12/12` Core-Tests (`erasure_kernel_e2e`, `erasure_canary_matrix`) grün (`7e17f1b58`); `StoreGate` ~1 ns (`gate.rs:410-453`). Offene Defekte: `K-51`, 8-MiB-Reserve, statische `expected_layers`, Altlasten `ledger.rs`/`fence.rs`/`scanner/`. | Härtung & Entschlackung in **`WP-E0`** (`F1.2`). |

---

## §2 Schwachstellen-, Defekt- & Optimierungsmatrix

| ID | Komponente (`Datei:Zeile`) | IST-Befund & Evidenz | Zielmaßnahme & Trade-off | Prio | MSA-/DEC-Ref | WP | `TASKS.md` |
|---|---|---|---|---|---|---|---|
| **S-00a** | `sstable/block_cache.rs:7,198-348`, `Cargo.toml:22,36,49` | `LruBlockCacheBackend` nutzt `lru 0.16.3` (`RUSTSEC-2026-0253`), `block-cache-v2` nutzt optionales `quick_cache`; Default ist noch `LruBlockCacheBackend` (`:344-345`) trotz vorhandenem `SieveCacheBackend` (`:31-161`). | `LruBlockCacheBackend`, `lru`-Dep, `QuickCacheBlockCacheBackend` und Feature `block-cache-v2` komplett löschen; `SieveCacheBackend` als alleinigen `BlockCacheShard` setzen. | **P0** | §3.2 Nr. 4, `D-33`, `R-7` | `WP-G1` | `F1.1` |
| **S-00b** | `Cargo.toml:30-54`, `src/sync.rs:1-38` | `uuid` & `memmap2` ungenutzt in `Cargo.toml:52,44`; `contextra-sync` fehlt in `Cargo.toml` (Abweichung zu `capabilities.toml:178` & §3.1), stattdessen lokales `src/sync.rs`. | `uuid`, `memmap2`, `lru`, `quick_cache` entfernen (`F1.1`); `contextra-sync` einbinden und `src/sync.rs` in `WP-X1` (`F1.4`) ablösen. | **P0** | §3.1, §3.2 Nr. 5, `R-7` | `WP-G1` / `WP-X1` | `F1.1` / `F1.4` |
| **S-07** | `erasure/{mod.rs:51,300,371,951,1007, ledger.rs}`, `journal.rs:1090`, `purge_lsm.rs:714-802`, `lsm/fence.rs:24-90`, `scanner/` | `StoreLedger`, `FlushPurgeFence` (0 Aufrufer für `enter_purge`) und `src/scanner/` (Alt-Duplikat) belasten Store/CI. `Journal::open` allokiert 8 MiB on Boot (`mod.rs:51`). `KernelStoreScanner` nutzt `ctx.tenant_id`-Präfix & grobes `[first..=last]` (`K-51`, 60s-Timeout `test_tdel_1`). `accept()` hardcodiert 3 Store-Layer (`:951,1007`). | Compliance-Mantel (`ledger.rs`, `FlushPurgeFence`, `src/scanner/`) entfernen; `Journal::open` lazy/≤ 64 KiB Reserve; `KernelStoreScanner` auf `ResolvedScope` + echte Key-/WAL-Prüfung (`MFW3`/`MFW4`); `expected_layers` dynamisch aus `LayerRegistry`. Altes `ledger.log` beim Open loggen & ignorieren. | **P0** | §5, `D-34` Rev. 6, `E-34`, `DEC-41` | `WP-E0` | `F1.2` |
| **S-02** | `util.rs:81-117`, `manifest/core.rs:211`, `lsm/{engine.rs:66-67,89-93,185-197}` | `DirLock` in `util.rs:88-115` nutzt `dir/LOCK` lokal statt zentralem `contextra_sys::DirLock` (`File::try_lock` auf `.dirlock` ohne Unlink-on-Drop); `LsmStorage::close()` ist nicht idempotent (`closed: AtomicBool` fehlt); `Drop` setzt nur `cancel_token.cancel()`, `DirLock` steckt in `Manifest`. | `StoreLifetime { dir_lock: contextra_sys::DirLock, tracker, cancel }` + `StoreSpawner` (kein untracked `tokio::spawn`); fail-closed `closed: AtomicBool`; `open()` wartet gebunden bis `dir_lock_wait`. | **P0** | §4 `R-4`, `D-27`, `DEC-25`, `DEC-43` | `WP-L1` | `F1.3` / `F1.4` |
| **S-01** | `src/memtable.rs:79-250, 516-626` | Zwei-Band-Sharding (`DEC-24`) legt **100 % aller `t:*`-Tenant-Keys** (`0x743a`) auf Shard 7 (`(0x743a*16)/65536=7`). `collect_sorted` trennt Bänder über `HASH_BAND_*`. | Reines deterministisches 64-Bit-Hash-Sharding über gesamten Key (`(hash as usize) & 15`, `SHARD_COUNT=16`); 16-Wege-`BinaryHeap`-Merge über `BTreeMap::range(start..end)` mit `MEMTABLE_SCAN_BATCH = 256` (kein `RwLockReadGuard` über `.await`), Early-Exit bei `limit`; `HASH_BAND_*`/`RESERVED_PREFIXES`/`band_overlap` raus. | **P0** | §6.1 `S-01`, `D-35`, `D-37` | `WP-M2` | `F1.4` |
| **S-03a** | `lsm/ops/write.rs:768-780`, `lsm/engine.rs:71,79` | `LeaderCancelGuard::drop` nutzt `pending_commit_queue.try_lock()` auf `tokio::sync::Mutex` → bei Contention werden Follower nie benachrichtigt (Livelock/Hänger in `test_chaos_task_massacre`). | `pending_commit_queue` (`RANK 250`) und `intent_locks` (`RANK 850`) auf synchrones `parking_lot::Mutex` umstellen (`Drop` lockt direkt, < 1 µs, nie über `.await`); deterministischer Seed + `Action::Block` + `abort()`-Test. | **P0** | §4 `R-5`, §6.3 `S-03`, `DEC-10`, `DEC-44` | `WP-T2` | `F1.4` |
| **S-03b** | `lsm/lock_order.rs:48-84`, `lsm/ops/compaction.rs:21,60`, `lsm/ops/write.rs:335,773` | `lock_order.rs` widerspricht Code & `R-5`: `RANK_DOCUMENT_INTENT=100` (Soll `850`), `RANK_FLUSH_MUTEX=300` (Soll `100`), fehlende Ränge `250`, `450`, `550`; kein Laufzeit-Checker. | `lock_order.rs` exakt auf `100..960` nach `docs/SPEC.md` §4 `R-5` angleichen; `#[cfg(debug_assertions)]` Lock-Order-Checker + Registry-Test; `contextra-sync` einführen. | **P1** | §4 `R-5`, `DEC-01` | `WP-X1` | `F1.4` |
| **S-03c** | `wal/flusher.rs:330,348-358,396-400,421-441`, `lsm/ops/write.rs:783`, `wal/mod.rs:38` | Poison-Drain in `flusher.rs:352-356` verwirft Nicht-`Append`-Commands (`Truncate`/`Scan`/`Rewrite`); `guards_len == 0` (`:397`) umgeht `D-04` (ursächlich für rote `wal_backpressure`-Tests); doppelte Drain-Schleife (`:368,:421`); totes `flusher_last_hmac` (`:330`); `write.rs:783` nutzt `forget_from` statt `forget_range` (S-12-Bug). | Poison-Drain lehnt nur `Append` ab und parkt ersten Control-Command in `pending_cmd`; `guards_len == 0` und `flusher_last_hmac` raus; Drain deduplizieren; `write.rs` auf `SequenceLogSsiValidator::forget_range` (`contextra-mvcc`) umstellen; restliche `17+1` rote Tests fixen + `commit_tests.rs:391` umbenennen. | **P0** | §6.3 `S-03`, `D-04`, `DEC-44` | `WP-W1` / `WP-T2` | `F1.4` |
| **S-04** | `wal/{encode.rs:71-82, io.rs:606-611, replay.rs}`, `lsm/{config.rs:10-22,68-107,128}`, `lsm/ops/write.rs:508,545,947`, `lsm/engine.rs:42` | `Full`/`WalNoHmac`/`MemoryOnly` rechnen unnötig HMAC-SHA256 und öffnen WAL; 64 B Overhead/Entry (`checksum+prev_hmac`); 4–5× `Vec<u8>`-Clones im Write-Pfad; `all_wal_entries.clone()` (`write.rs:947`) auch ohne Observer; `validate_against_features` (`config.rs:73`) + unredigierte Passphrase (`:128`); `WalError` fehlt (`ContextraError::Storage(String)`). | `WAL_V4_HEADER = *b"MFW4"` (CRC-32 IEEE Default, spart 64 B/Entry, `MFW3` nur bei Encryption); `contextra_types::DurabilityMode::{Synced, Buffered, MemoryOnly}` (`MemoryOnly` ohne WAL); `TxBuffer<(Bytes, Bytes)>` + `WalOp`/`StagedCommitOp` auf `Bytes`; bedingtes Observer-Cloning; `validate_against_features` raus, `#[serde(skip_serializing)]` + redigiertes `Debug`; `src/wal/error.rs` → `ContextraError::{Poisoned, DurabilityOutcomeUnknown}`. | **P0** | §4 `R-6`, §6.2 `S-04`, `D-29`, `D-31`, `DEC-12/14/19/42` | `WP-W1` | `F1.4` |
| **S-06** | `io_seam.rs:42-76,414-419`, `wal/mod.rs:66-72`, `lsm/engine.rs:409-538` | `copy_durable` (`io_seam.rs:414`) lädt gesamte Datei in `Vec<u8>`; Temp-Schema `{name}.tmp.{pid}.{c}` (`io_seam.rs:49`) weicht von `.{name}.{pid}.{c}.tmp` (`R-4`) ab; `tokio::fs` in `lsm/engine.rs:410,475,491` & `wal/mod.rs:71`. | `RealFs` in `io_seam/real_fs.rs` isolieren; `copy_durable` streaming (64-KiB-Puffer); Temp-Schema `.{ziel}.{pid}.{counter}.tmp` (`create_new`); `lsm/engine.rs` & `wal/mod.rs` auf `StoreIo` migrieren; Ratchet in `no_direct_fs_in_production.rs` auf ausschließlich `io_seam/real_fs.rs` senken. | **P1** | §4 `R-4`, `DEC-26` | `WP-G1` | `F1.1` / `F1.4` |
| **S-08** | `tests/fixtures/*`, `tests/core/format_golden_*.rs` | Keine Golden-Fixtures für alle WAL-Versionen (`MFW2`, `MFW3`, `MFW4`), Manifest v2 (`CMAN`/`MFMN`) und SSTable V4 (`MFSX`/`MFST`). | Deterministische Golden-Fixtures + Kompatibilitäts-/Korruptionstests für `MFW2`/`MFW3`/`MFW4`, `CMAN`/`MFMN` und `MFSX`/`MFST`. | **P1** | `AGENTS.md` R3, §6.2, `DEC-04` | `WP-F1` | `F1.4` |
| **S-05** | `lsm/{ops.rs:42-95, ops/read.rs:53-66,245-371, scan.rs:85-250}` | `StorageEngine::scan*` liefert `Vec<(Vec<u8>, Vec<u8>)>` (1 000 `to_vec()`-Blöcke, `3,15×` `redb`); `collect_visible_entries` materialisiert `BTreeMap`; `_per_source_limit` tot (`scan.rs:90,188`); `check_accumulator = false` in `scan_prefix_at`/`scan_bytes` (`read.rs:254,338`); `scan_prefix_tracked` ohne `ReadSet::record_prefix`. | `StorageEngine` auf `KvPair = (Bytes, Bytes)`; lazy k-Way-Merge über MemTables (256er-Batches ohne Guard über `.await`) + SSTables (`SstableStream`/Block-Seek) mit echtem `limit`-Pushdown; `check_accumulator = true` (100k-Guard) in allen ungeboundeten Scans; `ReadSet::record_prefix` in `scan_prefix_tracked`. Ziel: `range_scan` ≤ 1,5× `redb`. | **P1** | §6.4 `S-05`, §8.3, `DEC-35` | `WP-R2` | `F3.2` |
| **S-09** | `src/reserve.rs` (neu), `lsm/engine.rs:25-29` | Bei `ENOSPC` im WAL/Flush fehlt `RESERVE`-Datei-Fallback und `StorageHealth::DiskFull`. | `RESERVE`-Datei (4 MiB) + `StorageHealth::DiskFull` bei `ENOSPC` ohne Datenverlust. | **P2** | `P2`, `DEC-38` | `WP-D1` | Backlog P2 |
| **S-10** | `src/{lib.rs:90, kv/mod.rs, util.rs:20-74}`, `lsm/engine.rs:46,82,279`, `lsm/scan.rs:47` | Totes `src/kv/mod.rs`, doppelte Traits `RecordSealer`/`RecordAuthenticator`/`SealedEnvelope` (`util.rs:20-74`, `lib.rs:90`), Zyklen (`sstable→lsm`, `util→lsm`), ungated Tier-C-Methoden (`point_lookup_metrics`, `cleanup_intent_locks_where`), `pub snapshot_registry`/`ssi_validator`. | `src/kv/mod.rs`, `RecordSealer`/`RecordAuthenticator`/`SealedEnvelope`, `feature = "inspect"` entfernen; `limits.rs` + `health.rs` + `tests/core/layering_guard.rs` einführen; Tier-C-Demotions; volle Clippy- & Feature-Matrix grün. | **P2** | `DEC-03`, `DEC-06/07/20/22` | `WP-A1` | `F3.2`+ |

---

## §3 Crate-Kapselung, Architektur- & Invariantenvertrag

### 3.1 Engineering-Regeln (`docs/SPEC.md` §4 `R-1`…`R-9`) im Store
- **`R-1` Zero-Panic & Lints:** `Cargo.toml:1-2` erbt Workspace-Lints (`unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented`, `unreachable`, `indexing_slicing`, `await_holding_lock` = `deny`); `src/lib.rs:30-52` verstärkt dies zusätzlich um `#![deny(dead_code)]`. Kein `.unwrap()` / `.expect()` / `[]` im Produktionspfad.
- **`R-2` Unsafe-Insel-Grenze:** `#![forbid(unsafe_code)]` (`src/lib.rs:30`). Jegliches `mmap`/OS-Locking/FD-Limit bleibt in `contextra-sys` (`contextra_sys::DirLock`, `mmap_readonly`, `available_space`).
- **`R-3` Determinismus (P28):** Alle Zeitmessungen laufen über `Arc<dyn contextra_ports::Clock>` (`LsmStorage::clock`, `SystemPressureMonitor`, `ObserverRegistry`, `StoreErasureKernel`); kein `std::collections::HashMap` für persistente/deterministische Kataloge (`BTreeMap`/`BTreeSet` für Manifest/SSTable/Erasure-Jobs).
- **`R-4` OS-Primitiven, Temp-Schema & `INV-FSYNC-1`:**
  - `DirLock` stammt zentral aus `contextra-sys` (`File::try_lock()` auf `.dirlock`; **niemals** Unlink bei `Drop`, um Open-Race mit neuen Prozessen auszuschließen).
  - Alle atomaren Schreibvorgänge nutzen das einheitliche Temp-Schema `.{zieldatei}.{pid}.{atomic_counter}.tmp` mit `create_new(true)` → `write_all` → `sync_all` → `rename` → `sync_dir` (`io_seam/real_fs.rs` / `contextra_sys::write_atomic`).
  - **`INV-FSYNC-1`:** Nach jedem fehlgeschlagenen `sync_all`, `sync_data` oder `sync_dir` nach `rename` wird das WAL-/Manifest-/Journal-Handle irreversibel vergiftet (`PoisonCause::FsyncFailed`, abgebildet auf `ContextraError::Poisoned` / `DurabilityOutcomeUnknown`); kein zweiter `fsync` auf demselben Handle.
- **`R-5` Verbindliche Lock-Hierarchie (`INV-LOCK-ORDER-1`, SSoT: `src/lsm/lock_order.rs`):**
  Verbindlich gelten die strikt aufsteigenden Ränge aus `docs/SPEC.md` §4 `R-5`. *(IST-Abweichung am `7c4f50b80`: `src/lsm/lock_order.rs:48-84` führt derzeit noch `RANK_DOCUMENT_INTENT = 100`, `RANK_FLUSH_MUTEX = 300`, lässt `250`/`450`/`550` aus und nutzt `std::sync::Mutex` für `intent_locks` sowie `tokio::sync::Mutex` für `pending_commit_queue`; Bereinigung erfolgt in `WP-T2`/`WP-X1`.)*

  | Rang | Konstante (`lock_order.rs`) | Primitiv (SOLL) | Geschützte Ressource | Regel / Schranke |
  |---|---|---|---|---|
  | `100` | `RANK_FLUSH_MUTEX` | `tokio::sync::Mutex` | `LsmStorage::flush_mutex` | Äußere Flush-Serialisierung; **nie** unter `commit_mutex` |
  | `150` | `RANK_ERASURE_KERNEL` | `tokio::sync::Mutex` | `StoreErasureKernel::state` | `publish_gate`: `150 → 200 → 960` |
  | `200` | `RANK_COMMIT_MUTEX` | `tokio::sync::Mutex` | `LsmStorage::commit_mutex` | Hält über WAL-Append + `fsync` (`D-26` Option B) |
  | `250` | `RANK_PENDING_COMMIT_QUEUE` | `parking_lot::Mutex` | `LsmStorage::pending_commit_queue` | Synchron (auch in `Drop`); **nie** über `.await` |
  | `350` | `RANK_CATALOG_MUTEX` | `tokio::sync::Mutex` | `LsmStorage::catalog_mutex` | Serialisiert Manifest-Append + SSTable-Swap |
  | `400` | `RANK_STATE_RWLOCK` | `tokio::sync::RwLock` | `LsmStorage::state` | Aktive & immutable MemTables; Read vor SST-I/O frei |
  | `450` | `RANK_WAL_PTR_RWLOCK` | `tokio::sync::RwLock` | `LsmStorage::wal` | Aktives WAL-Segment-Handle |
  | `500` | `RANK_WAL_TRUNCATE` | `tokio::sync::Mutex` | `Wal::truncate_lock` | Geschützt durch `TruncateGuard`; Multi-WAL nach `Arc`-Adresse |
  | `550` | `RANK_WAL_HMAC` | `parking_lot::Mutex` | `Wal::last_hmac` | Nur `MFW3` (Encryption); **nie** über `.await` |
  | `600` | `RANK_SSTABLES_RWLOCK` | `tokio::sync::RwLock` | `LsmStorage::sstables` | Write-Haltedauer < 100 µs; **nie** über Disk-I/O |
  | `700` | `RANK_MEMTABLE_SHARDS` | `parking_lot::RwLock` | `MemTable::shards[0..16]` | Blatt-Lock; **nie** über `.await` |
  | `800` | `RANK_MANIFEST_MUTEX` | `tokio::sync::Mutex` | `Manifest::operation_lock` | Append-only Manifest-I/O |
  | `850` | `RANK_DOCUMENT_INTENT` | `parking_lot::Mutex` | `LsmStorage::intent_locks` | Blatt-RAM-Lock (`put_if_absent` / `commit`-Cleanup) |
  | `900` | `RANK_OBSERVER_REGISTRY` | `parking_lot::RwLock` | `ObserverRegistry::observers` | Blatt-RAM-Lock |
  | `950` | `RANK_BLOCK_CACHE` | `parking_lot::RwLock` | `SieveCacheBackend::state` | 64 SIEVE-Shards; Blatt-RAM-Lock |
  | `960` | `RANK_ERASURE_GATE` | `parking_lot::RwLock` | `StoreGate::snap` | Blatt-RAM-Lock; **nie** über `.await` |

- **`R-6` Kompakte Fehler (`<= 24 B`) & `WalError`:** Internes `src/wal/error.rs` (`WalError`) trennt behebbares `TornWrite` von irreversiblen Fehlern und bildet exakt einmal auf `ContextraError::Poisoned` bzw. `ContextraError::DurabilityOutcomeUnknown` ab.
- **`R-7` & `R-8` Supply-Chain & Prüfsummen:** Keine `lru`-, `quick_cache`-, `uuid`- oder `memmap2`-Deps; CRC-32 IEEE (`crc32fast`) für alle WAL-Frames/SSTable-Blöcke/Manifest-Einträge/Journal-Frames; `blake3` ausschließlich für Dateiinhalts-/Katalog-Hashes (`Scanner`, `ErasureKernel`).

### 3.2 Persistenzformate & Kompatibilitätsvertrag (`DEC-04`, `S-04`)
| Datei / Format | Aktuelle Version (Schreiben) | Gelesene Alt-Versionen | Byte-Layout (SOLL) |
|---|---|---|---|
| **WAL (Standard unverschlüsselt)** | `WAL_V4_HEADER = *b"MFW4"` (`Synced`/`Buffered`) | `MFW2`, `MFW3`, `MFW4` | `len:u32le \| crc32:u32le \| seq_no:u64le \| op_type:u8 \| tx_id:u64le \| [key_len:u32le \| key \| val_len:u32le \| val]` (`crc32` ab `seq_no`; **−64 B/Entry** vs. `MFW3`, kein `last_hmac`) |
| **WAL (Verschlüsselt)** | `WAL_V3_HEADER = *b"MFW3"` (`encryption_passphrase.is_some()`) | `MFW2`, `MFW3` (plus `.wal_integrity_key` / `legacy-wal-key`) | `len:u32le \| crc32:u32le \| seq_no:u64le \| checksum:[u8;32] \| prev_hmac:[u8;32] \| op_type:u8 \| tx_id:u64le \| payload` + AES-256-GCM-SIV-Batch-Framing (`wal/io.rs:517-605`) |
| **SSTable** | V4 (`SSTABLE_MAGIC_MFSX = 0x5853_464D`) | `MFST` / V2 / V3 / V4 | Blöcke mit CRC-32 IEEE, `last_key`-Sparse-Index, Bloom-Filter, Metadaten-Footer |
| **Manifest** | v2 (`MANIFEST_HEADER_MAGIC = b"CMAN"`) | `MFMN` (v1), Headerless (v0) | 5-B-Header (`CMAN\x02`) + CRC-32-geprüfte `ManifestEntry`-Frames (`Add`, `Remove`, `Replace`, `WalCheckpoint`, `RollbackComplete`) |
| **Erasure-Journal** | `journal.log` (`StoreErasureKernel`) + `pending-delete.list` | Altes `ledger.log` beim Open geloggt & ignoriert (`§5 Nr. 5`) | CRC-32-Frames (`Requested`, `Planned`, `Gated`, `LayerProgress`, `Sealed`, `Completed`, `TempFile`, `PendingDelete`) |

### 3.3 Ehrliche Lösch- & Garantiegrenzen (`AGENTS.md` Regel 8, `docs/SPEC.md` §5, `D-34` Rev. 6)
- `delete` setzt nur Tombstones (logische Unsichtbarkeit ab `commit_seq`, keine physische Byte-Entfernung vor Compaction/Erase).
- `StoreErasureKernel` (`erase` mit `Guarantee::purged`) garantiert ausschließlich Anwendungssichtbarkeit (G1 `StoreGate`, ~1 ns Fast-Path) und physische Bereinigung aktiver Contextra-Dateien auf Dateisystemebene (G3: `MemTable::retain`, 1:1-SSTable-Rewrite + `BlockCache::evict_file`, `erase_wal_cut`, `PendingDelete` mit `sync_dir`).
- Keine Aussagen über SSD-Wear-Leveling, OS-Swap, CoW-Dateisystem-Snapshots, externe Checkpoints/Backups (`ErasureException::OutOfScopeExternalCopies`) oder rechtliche Compliance.

---

## §4 Abhängigkeitsgraph (DAG), Cross-Crate-Schnittstellen & Datei-Disjunktheit

### 4.1 Cross-Crate-Schnittstellen
| Partner-Crate | Schnittstelle / Vertrag | Zustand & WP-Synchronisation |
|---|---|---|
| `contextra-types` (Ring 0) | `ContextraError` (≤ 24 B, **benötigt** `Poisoned`, `DurabilityOutcomeUnknown`, `DirSyncUnavailable`), `DurabilityMode::{Synced, Buffered, MemoryOnly}`, `TOMBSTONE_BIT == 1 << 63`, `ErasureId`/`ErasureState`/`ErasureError` | `F1.3` liefert Error-Varianten + `DurabilityMode`; `WP-W1` migriert `store::lsm::config::DurabilityMode` darauf |
| `contextra-ports` (Ring 0) | `StorageEngine` (**benötigt** `KvPair = (Bytes, Bytes)` für `scan*`/`put_batch`), `Vfs`/`VfsFile`/`VfsOpenOptions`, `Clock`, `MetricsSink`, `ResourceTracker`, `ErasureKernel`, `ReadGate`, `LayerScanner` (**ohne** `ports/license.rs` & `ports/ledger.rs`) | `F1.1`/`F1.2` entfernen `license.rs`/`ledger.rs`; `F3.2` (`WP-R2`) stellt `StorageEngine` auf `KvPair` um |
| `contextra-mvcc` (Ring 0) | `TxBuffer<(Bytes, Bytes)>` (SOLL `S-04`), `ReadSet::record_prefix` (SOLL `S-05`), `SequenceLogSsiValidator::forget_range(first_seq, last_seq)` (SOLL `S-03`/S-12), `SnapshotRegistry` | `F1.4` liefert `forget_range` & `TxBuffer<(Bytes, Bytes)>`; `F3.2` liefert `ReadSet::record_prefix` |
| `contextra-sync` (Ring 0) | `Mutex`, `RwLock`, `atomic`, `Arc`, `thread` (unter `cfg(loom)` Loom-Typen, sonst `parking_lot`/`std`) | `WP-X1` (`F1.4`) ersetzt `src/sync.rs` durch `contextra_sync` |
| `contextra-sys` (Ring 0, Unsafe) | `DirLock` (`File::try_lock` auf `.dirlock` ohne Unlink), `write_atomic`, `sync_dir` (`DirSyncUnavailable` auf Windows), `available_space`, `set_restrictive_file_acl`, `mmap_readonly` | `F1.3` liefert `DirLock`/`write_atomic`/`sync_dir`; `WP-L1` integriert `DirLock` in `StoreLifetime` |
| `contextra-crypto` (Ring 0) | `KeyManager` (AES-256-GCM-SIV), `WalHmac` (`MFW3`), `hkdf_expand` & `ledger_mac` (~30 LOC für `StoreErasureKernel`) | Bereits schlank nach `F1.1` (`D-29`) |

### 4.2 Interner WP-DAG & disjunkte Datei-Ownership
```text
DONE (abgeschlossen):        WP-B1 (8 Binaries) · WP-R1 (Teil 1: seek_start_block, scan_bytes)
DONE (Teilumfang/überholt):  WP-M1 (DEC-24 Zwei-Band → abgelöst durch WP-M2) · WP-T1 (WalFaults → Rest in WP-T2/W1)
CANCELLED (D-34 / D-26):     WP-K1, WP-E1, WP-E2, WP-E3, WP-C1

F1.1 / F1.2:
  WP-G1 (IoSeam, Lru/quick_cache/uuid/memmap2 raus) ──► WP-E0 (Erasure D-34/E-34: -ledger,-fence,-scanner, K-51, lazy Reserve, expected_layers)

F1.3 / F1.4:
  WP-L1 (StoreLifetime + contextra_sys::DirLock + closed) ──┐
  WP-M2 (MemTable Hash-Sharding + 16-Way-Merge 256) ────────┼─► WP-W1 (MFW4, DurabilityMode, Bytes-Write, flusher Poison-Drain, WalError, 17+1 Fixes)
  WP-T2 (LeaderCancelGuard parking_lot + forget_range) ─────┤         │
  WP-F1 (Golden-Fixtures MFW2/3/4, CMAN/MFMN, MFSX) ────────┘         ▼
                                                                WP-X1 (lock_order 100..960 + Debug-Checker + contextra-sync)

F3.2 & Abschluss:
  WP-E0 + WP-M2 + WP-W1 ──► WP-R2 (StorageEngine KvPair, lazy k-Way-Merge 256, ReadSet::record_prefix)
  WP-W1 ──────────────────► WP-D1 (ENOSPC RESERVE + DiskFull, Backlog P2)
  WP-E0 + WP-R2 + WP-X1 ──► WP-A1 (limits/health, -kv/mod.rs, Layering-Guard, Clippy-/Feature-Matrix)
```
**Disjunktheitsregel:** Kein paralleles WP teilt sich dieselbe Produktionsdatei:
- `src/lsm/ops/write.rs`: strikt sequentiell `WP-T2 → WP-W1`.
- `src/lsm/engine.rs`: strikt sequentiell `WP-G1 → WP-E0 → WP-L1 → WP-W1 → WP-A1`.
- `src/lsm/recovery.rs`: strikt sequentiell `WP-E0 → WP-L1 → WP-W1`.
- `src/memtable.rs`: exklusiv `WP-M2` (danach `WP-R2` nur lesender Cursor).

---

## §5 Ausführbare Arbeitspakete (`WP-xx`)

### `WP-G1` — I/O-Seam-Härtung, `SieveCacheBackend`-Alleinstand & Deps-Cleanup (`TASKS.md`: `F1.1`)
> **Status 2026-12-02:** umgesetzt inkl. `WP-G1b` (Gate grün; Restpunkte → `TASKS.md`).
- **Ziel & Ref:** `docs/SPEC.md` §3.2 Nr. 4–5, §4 `R-4`, `R-7`, `D-33`, `DEC-02`, `DEC-26`.
- **Scope:**
  - *Create:* `src/io_seam/real_fs.rs`, `tests/core/io_seam_temp_names.rs`.
  - *Modify:* `Cargo.toml` (`uuid`, `memmap2`, `lru`, `quick_cache`, `feature = "block-cache-v2"` raus), `src/sstable/block_cache.rs` (`LruBlockCacheBackend` `:198-277` & `QuickCacheBlockCacheBackend` `:279-348` raus → `pub type BlockCacheShard = SieveCacheBackend;`), `src/io_seam.rs` (`RealFs` nach `real_fs.rs`, Temp-Schema `.{name}.{pid}.{counter}.tmp` mit `create_new`, streaming `copy_durable`), `src/wal/mod.rs` (`secure_fs` über `StoreIo`/FS-Seam soweit ohne ACL/hard_link möglich, sonst klar in `no_direct_fs_in_production.rs` dokumentiert), `src/lsm/engine.rs:409-538` (`tokio::fs` → `StoreIo`), `tests/core/no_direct_fs_in_production.rs`.
  - *Out-of-Scope:* `src/scanner/**` (wird in `WP-E0` gelöscht — dort keine `tokio::fs`-Migration mehr investieren!), `wal/flusher.rs` (`WP-W1`), `DirLock` (`WP-L1`).
- **Details & Edge-Cases:**
  - `copy_durable(from, to)`: Öffnet Quelle via `Vfs::open(read_only)` und Ziel als `.{to}.{pid}.{counter}.tmp` (`create_new`), kopiert in 64-KiB-Chunks über `spawn_blocking`, ruft `sync_all` → `rename` → `sync_dir` auf; bei Fehler vor `rename` wird `.tmp` bereinigt. Keine OOM-Gefahr bei großen WALs/SSTables.
  - `BlockCache::evict_file` (`block_cache.rs:147-160`): `SieveCacheBackend::evict_file` entfernt Map-Einträge und zieht `node.value.len()` von `current_bytes` ab (Queue-Einträge werden beim Hand-Sweep über `!s.map.contains_key` übersprungen).
- **Anti-Patterns:** Kein `#[cfg(feature = "block-cache-v2")]`-Rest in Tests (`src/sstable/tests.rs:912,916` bereinigen); kein unbereinigtes `.tmp` bei Schreibfehler.
- **Pflicht-Tests & Gate:** `io_seam_temp_names` (Temp-Muster `.{ziel}.{pid}.{c}.tmp`), Fault-Crash zwischen `write_all` und `rename` (`FaultVfs`), `no_direct_fs_in_production` mit gesenktem Ratchet, `cargo clippy -p contextra-store --no-deps --all-targets -- -D warnings`, `cargo test -p contextra-store --locked`.

### `WP-E0` — Erasure-Entschlackung & Härtung `StoreErasureKernel` (`TASKS.md`: `F1.2`)
> **Status 2026-12-02:** umgesetzt (Gate grün; `DEC-46`, Folgebefunde → `TASKS.md`).
- **Ziel & Ref:** `docs/SPEC.md` §3.2 Nr. 2, §5, `D-34` Rev. 6, Erratum `E-34`, `DEC-41`.
- **Scope:**
  - *Delete:* `src/erasure/ledger.rs` (`StoreLedger`), `src/lsm/fence.rs` (`FlushPurgeFence` — `publish_visibility` wandert nach `src/lsm/commit.rs`), `src/scanner/**` (gesamtes Modul).
  - *Modify:* `Cargo.toml` (`feature = "inspect"` raus), `src/lib.rs:69-70`, `src/lsm/mod.rs:86`, `src/lsm/engine.rs:63,540-557`, `src/lsm/recovery.rs:212-241,761`, `src/lsm/ops/compaction.rs:23-35`, `src/erasure/{mod.rs, journal.rs, purge_lsm.rs}`.
  - *Out-of-Scope:* `contextra-engine/src/erasure/*` & `LayerRegistry` (`F1.2` im Engine-Crate).
- **Details & Edge-Cases:**
  - **`erasure/mod.rs`:** `ledger`-Feld (`:300`), `ledger_path`/`require_external_ledger` in `StoreErasureConfig` (`:67,79`), `StoreLedger::open` (`:403-409`) und `validate_external_ledger_path` entfernen. Existiert beim Öffnen einer Altdatenbank `<data_dir>/erasure/ledger.log`, wird dieses mit `tracing::info!` protokolliert und ignoriert (`§5 Nr. 5`).
  - **Lazy / kleine Journal-Reserve (`P2`):** `DEFAULT_RESERVE_BYTES` (`erasure/mod.rs:51`) von `8 MiB` auf `64 KiB` (`64 * 1024`) senken; `Journal::open` (`erasure/journal.rs:1086-1125`) legt `journal.log` erst bei Bedarf (lazy beim ersten `accept()`/`erase()`) an bzw. allokiert maximal 64 KiB beim Open, wenn keine offenen Jobs vorliegen (`test_memory_rss` & Open-Latenz entlastet).
  - **`KernelStoreScanner` auf `ResolvedScope` (`K-51`, `erasure/purge_lsm.rs:700-802`):** `scan_units` prüft nicht mehr pauschal `TenantKeyCodec::new(ctx.tenant_id)` und nicht mehr `[first..=last]`-Überlappung (`:770-772`), sondern prüft konkret gegen `ResolvedScope` (`keys` / `DocScope` / `KeyPattern`) in MemTable, per `SstableStream` in überlappenden SSTables sowie record-genau über `Wal::replay` / `scan_entries` für `MFW3` und `MFW4` (statt roher `bytes.windows(needle)` auf verschlüsselten/geframeten WAL-Bytes in `:790-796`, was verschlüsselte `MFW3`-Payloads verfehlt). Positiv-Canary (`ctx-erasure-control-canary`) bleibt erhalten.
  - **Dynamische `expected_layers` (`erasure/mod.rs:951,1007`):** `accept()` / `StoreErasureKernel` übernimmt `plan.expected_layers` (falls gesetzt) bzw. die dynamisch registrierten Layer aus der Schichtkonfiguration statt hart nur die 3 Store-Layer (`LsmMemtable`, `SsTableAllLevels`, `WalAllSegments`).
  - **`publish_visibility`:** Aus `src/lsm/fence.rs:94-108` nach `src/lsm/commit.rs` verschieben, `FlushPurgeFence` (`compaction.rs:24-34`, `engine.rs:63`, `recovery.rs:761`) ersatzlos löschen.
- **Anti-Patterns:** Keine Entfernung von `StoreErasureKernel`, `StoreGate`, `Journal`, `PendingDelete` oder `purge_lsm` (`E-34` beachten!). Kein Lock über Layer-Calls hinweg.
- **Pflicht-Tests & Gate:** `cargo test -p contextra-store --locked` (alle 14+12 Store-Erasure-Tests grün), `KernelStoreScanner`-Test mit 2 Docs im selben Tenant (`K-51`, prüft dass Nachbardokument erhalten bleibt und gelöschtes Doc im verschlüsselten & unverschlüsselten WAL gefunden/gepurgt wird), `Journal`-Größe bei frischem Open ≤ 64 KiB (0 B bei lazy), `cargo test -p contextra --test deletion_e2e` (`test_tdel_1` grün ohne 60s-Timeout).

### `WP-L1` — `StoreLifetime`, `contextra_sys::DirLock` & fail-closed `close()` (`TASKS.md`: `F1.3` / `F1.4`)
- **Ziel & Ref:** `docs/SPEC.md` §4 `R-4`, `D-27`, `DEC-25`, `DEC-43`. *Vorbedingung:* `F1.3` (`contextra_sys::DirLock`).
- **Scope:**
  - *Create:* `src/lsm/lifetime.rs`, `tests/core/lsm_lifecycle.rs`, `tests/core/no_untracked_spawn.rs`.
  - *Modify:* `src/util.rs:76-117` (lokales `DirLock` raus), `src/manifest/core.rs:211` (`_dir_lock` raus), `src/lsm/{engine.rs, recovery.rs, ops.rs, config.rs, observer.rs}`, `src/system_pressure.rs`, `tests/core/recovery_salt_dirlock.rs`.
- **Details & Edge-Cases:**
  - `StoreLifetime { dir_lock: contextra_sys::DirLock, tracker: tokio_util::task::TaskTracker, cancel: tokio_util::sync::CancellationToken }` + `StoreSpawner` (kapselt alle Hintergrund-Tasks: Pressure-Monitor, Compaction-Loop, Flusher/Observer, damit **0** untracked `tokio::spawn` existieren).
  - `LsmStorage::open` erwirbt `contextra_sys::DirLock` auf `<path>/.dirlock` (mit gebundenem Backoff über `Clock` bis `config.dir_lock_wait` bei `WouldBlock`). Bei `Drop` von `StoreLifetime` wird `.dirlock` **nicht** gelöscht (`R-4`).
  - `closed: AtomicBool` in `LsmStorage`: `close(&self)` setzt `closed` atomar (idempotent), wartet laufende In-Flight-Commits ab, ruft `flush().await?` auf, fährt getrackte Tasks über `cancel.cancel(); tracker.wait().await` herunter; Schreib-APIs (`put`, `put_if_absent`, `delete*`, `commit`) lehnen nach `closed == true` fail-closed ab.
- **Anti-Patterns:** `DirLock` vor `tracker.wait().await` droppen; `.dirlock`-Datei in `Drop` unlinken.
- **Pflicht-Tests & Gate:** `lsm_lifecycle` (Idempotentes `close()`, Write-Rejection nach `close()`), `no_untracked_spawn` (Static-Guard auf `src/`), 50× paralleles `DirLock`-Open/Drop, `proc_resource_leaks` (inkl. `test_file_descriptor_leak_on_repeated_open_close` grün!).

### `WP-M2` — `MemTable` 64-Bit-Hash-Sharding & 16-Wege-`BinaryHeap`-Merge (`TASKS.md`: `F1.4`, `S-01`)
> **Status 2026-12-02:** umgesetzt (`DEC-48`; Restpunkte → `TASKS.md`).
- **Ziel & Ref:** `docs/SPEC.md` §6.2 (`S-01`), `D-35`, `D-37` (löst Zwei-Band-Zustand `WP-M1` / `DEC-24` ab!).
- **Scope:**
  - *Modify:* `src/memtable.rs`, `tests/core/memtable_shard_distribution.rs`, `tests/core/memtable_shard_prefix_distribution.rs`.
  - *Out-of-Scope:* `src/lsm/scan.rs` (k-Way-Merge über MemTables + SSTables folgt in `WP-R2`, nutzt aber den hier bereitgestellten Batch-Cursor).
- **Details & Edge-Cases:**
  - `SHARD_COUNT = 16`, `pub const MEMTABLE_SCAN_BATCH: usize = 256;`.
  - `shard_for(key: &[u8]) -> usize`: Reines deterministisches 64-Bit-Hash-Sharding über den **gesamten** Key (**XXH3-64**, Seed 0 — verbindlich nach `D-41`/`WP-P1`; `(hash as usize) & (SHARD_COUNT - 1)`). Alle Sonderfall-Konstanten (`HASH_BAND_START`, `HASH_BAND_END`, `HASH_BAND_ADJACENT_SHARD`, `RESERVED_PREFIXES`, `is_in_hash_band`, `band_overlap`) entfallen.
  - **Punktzugriffe (`put`, `get_at_seq`, `delete`):** $O(1)$ Shard-Auswahl, gleichmäßige 16-Shard-Verteilung auch für `t:1:...`-Tenant-Keys.
  - **Range-/Prefix-Merge & `iter()`:** Deterministischer **16-Wege-`BinaryHeap`-Merge** über `BTreeMap::range(start..end)` aller 16 Shards mit Early-Exit bei `limit`. Für async Caller (`WP-R2`) stellt `MemTable` eine synchrone Cursor-Methode `next_batch(&self, range, cursor: &mut Option<Bytes>, batch_size: usize /* = 256 */)` bereit, die maximal `MEMTABLE_SCAN_BATCH` Keys pro Aufruf einsammelt und **alle** `parking_lot::RwLockReadGuard`s vor der Rückkehr (und damit vor jedem `.await`) freigibt (`R-5`).
- **Anti-Patterns:** Niemals `RwLockReadGuard`s von Shards im Iterator-Zustand über `.await` halten; keine Shard-Kollision für `t:*`-Präfixe.
- **Pflicht-Tests & Gate:** Verteilungstest für `t:1:doc:*`, `t:42:*`, `__col:*` und User-Keys über alle 16 Shards (alle 16 aktiv, max/avg ≤ 2×); `proptest` Äquivalenz von 16-Way-Merge + `next_batch(256)` gegen Referenz-`BTreeMap` bei gleichzeitigen Mutationen; `memtable_bench`.

### `WP-T2` — Cancel-Safety (`LeaderCancelGuard`), `forget_range` & deterministische Test-Härtung (`TASKS.md`: `F1.4`, `S-03`)
- **Ziel & Ref:** `docs/SPEC.md` §6.3 (`S-03`), `DEC-10`, `DEC-44`. *Vorbedingung:* `SequenceLogSsiValidator::forget_range(first_seq, last_seq)` in `contextra-mvcc`.
- **Scope:**
  - *Modify:* `src/lsm/engine.rs` (`pending_commit_queue: parking_lot::Mutex<Option<PendingCommitQueue>>`, `intent_locks: parking_lot::Mutex<HashMap<Vec<u8>, TxId>>`), `src/lsm/ops/write.rs` (`LeaderCancelGuard::drop`, `follower_commit_path`, `forget_range`), `tests/stress/chaos_task_massacre.rs`, betroffene Tests der `17+1`-Liste (`tests/core/wal_backpressure.rs`, `tests/core/group_commit_follower_timeout_chain.rs`, `tests/core/wal_observer_integration.rs`, `tests/stress/chaos_dropped_write.rs`, `src/wal/tests/io_tests.rs`, `tests/proc_fd_exhaustion.rs`, `tests/stress/wal_recovery_runtime_stall.rs`, `tests/differential/redb_operation_sequence.rs`, `src/lsm/tests/commit_tests.rs:321,391`).
  - *Out-of-Scope:* `WAL_V4_HEADER` / `DurabilityMode` / `WalError` (`WP-W1`).
- **Details & Edge-Cases:**
  - `LeaderCancelGuard::drop` (`write.rs:750-788`): `pending_commit_queue` ist `parking_lot::Mutex` (`RANK 250`). `Drop` ruft blockierfrei `.lock()` (statt `try_lock()`, das Follower verhungern ließ) und benachrichtigt alle Follower sauber. In `follower_commit_path` (`:671`) wird `queue_guard` vor jedem `.await` gedroppt.
  - **Fix S-12 (`forget_range`):** `LeaderCancelGuard` merkt sich `(first_seq, last_seq)` seines eigenen Batches und ruft im Fehler-/Cancel-Fall `seq_val.forget_range(first_seq, last_seq)` auf statt `forget_from(first_seq)` (`write.rs:783`), damit fremde höhere Batches ihre SSI-Einträge behalten.
  - **Root-Cause-Bereinigung der verbleibenden roten Tests (`17+1`):**
    1. `test_wal_rotate_and_seal_readonly_guarantee` (`io_tests.rs:475`) & `test_chaos_dropped_write_error_propagation_and_recovery` (`chaos_dropped_write.rs:25`): Root-Bypass auf `0o444`/`readonly` über `Vfs`-Fehler-Wrapper bzw. `euid == 0`-Check (ohne Invariante unter Non-Root abzuschwächen).
    2. `test_recovery_fd_exhaustion_regression` (`proc_fd_exhaustion.rs`): Fixture-Sequenznummern korrigieren (monoton steigende `Seq` pro `Put`/`TxEnd`).
    3. `test_wal_recovery_linear_throughput_no_runtime_stall` (`wal_recovery_runtime_stall.rs:48`): Key-Management im Fixture konsistent zu `open_read_only` erzeugen.
    4. Timing-Tests (`test_wal_try_append_backpressure_when_queue_full`, `test_wal_append_blocks_until_flusher_frees_capacity`, `test_follower_timeout_chain_integrity`, `test_observer_fail_open_timeout_and_latency_unaffected`, `test_system_pressure_wal_queue_backpressure_transition`): Statt `sleep`/Race deterministische `WalFaults::Block(Latch)` bzw. explizite Synchronisation (`Notify`/`Barrier`) nutzen.
    5. `differential_lsm_vs_redb` / `prop_model_based_lsm_simulation`: Isolierte `TempDir`-Pfade pro `proptest`-Case (`DirLock`-Kollisionen beseitigen).
    6. `commit_tests.rs:391`: Umbenennen in `test_group_commit_leader_holds_commit_mutex_across_append` (`docs/SPEC.md` §6.3).
- **Pflicht-Tests & Gate:** `test_chaos_task_massacre` (mit deterministischem Seed + `Action::Block` + `abort()`-Test) 50× grün unter `--features fault-injection,test-hooks`; neuer SSI-Test „Rollback von Batch A (Seq 5–7) erhält SSI-Keys von Batch B (Seq 8–9)“; alle bisher timing-/fixture-roten Tests aus der `17+1`-Liste 10× unter `--test-threads=16` grün.

### `WP-F1` — Golden-Fixtures (`MFW2`, `MFW3`, `MFW4`, `CMAN`/`MFMN`, `MFSX`/`MFST`) (`TASKS.md`: `F1.4`)
- **Ziel & Ref:** `AGENTS.md` Regel 3, `docs/SPEC.md` §6.3, `DEC-04`.
- **Scope:** *Create:* `tests/fixtures/*`, `tests/core/format_golden_compat.rs`. *Out-of-Scope:* Produktionscode.
- **Details:** Unveränderliche binäre Golden-Fixtures + `blake3`-Prüfummen für WAL (`MFW2`, `MFW3` Encrypted, `MFW4` CRC-32), Manifest (`MFMN` v1, `CMAN` v2) und SSTable (`MFST`, `MFSX` V4), inkl. Korruptions- & Torn-Tail-Fällen.
- **Pflicht-Tests & Gate:** `cargo test -p contextra-store --test core format_golden --locked`.

### `WP-W1` — WAL v4 (`MFW4`), `DurabilityMode`, Flusher-Drain, `Bytes`-Write-Pfad & `WalError` (`TASKS.md`: `F1.4`)
- **Ziel & Ref:** `docs/SPEC.md` §4 `R-4`/`R-6`, §6.2 (`S-04`), §6.3 (`S-03`), `D-29`, `D-31`, `DEC-12`, `DEC-14`, `DEC-19`, `DEC-42`, `DEC-44`. *Vorbedingungen:* `WP-L1`, `WP-G1`, `WP-F1`, `WP-T2` sowie `contextra_types::{ContextraError::{Poisoned, DurabilityOutcomeUnknown}, DurabilityMode::{Synced, Buffered, MemoryOnly}}` (`F1.3`) und `TxBuffer<(Bytes, Bytes)>` (`contextra-mvcc`).
- **Scope:**
  - *Create:* `src/wal/error.rs`, `tests/fault/durability_outcome_typed.rs`, `tests/core/wal_v4_format_and_modes.rs`, `tests/core/flusher_window_unguarded.rs`.
  - *Modify:* `src/wal/{encode.rs, flusher.rs, hmac.rs, io.rs, mod.rs, replay.rs}`, `src/lsm/{config.rs, group_commit.rs, ops/write.rs, ops/compaction.rs, recovery.rs}`, `tests/core/durability_mode_feature_gate.rs`.
- **Details & Edge-Cases:**
  1. **WAL v4 (`MFW4`) & `DurabilityMode` (`S-04`):**
     - `lsm/config.rs`: Lokales `DurabilityMode::{Full, WalNoHmac, MemoryOnly}` und `#[deprecated] validate_against_features` (`config.rs:10-22,68-107`) entfernen; ausschließlich `contextra_types::DurabilityMode::{Synced, Buffered, MemoryOnly}` verwenden. `LsmConfig::encryption_passphrase` erhält `#[serde(skip_serializing)]` + redigiertes `Debug` (`DEC-14`).
     - `DurabilityMode::Synced` + `encryption_passphrase == None`: Schreibt **`WAL_V4_HEADER = *b"MFW4"`** (`encode.rs`) mit Frame-Layout `len:u32le | crc32:u32le | seq_no:u64le | op_type:u8 | tx_id:u64le | [key_len:u32le | key | val_len:u32le | val]` (`crc32` = CRC-32 IEEE über alles ab `seq_no`). Spart 64 B/Eintrag vs. `MFW3`; kein `Wal::last_hmac`, kein `WalHmac` / SHA-256 im Standardpfad. `fsync` je Batch.
     - `DurabilityMode::Synced` + `encryption_passphrase == Some(...)`: Schreibt weiterhin **`MFW3`** (AES-256-GCM-SIV + verketteter HMAC-SHA256).
     - `DurabilityMode::Buffered`: Identisches Format (`MFW4`/`MFW3`), aber ohne `fsync` pro Commit; `flush()` und `close()` führen `sync_all()` + `sync_dir()` aus.
     - `DurabilityMode::MemoryOnly`: Öffnet keine WAL-Datei (`wal: Option<Arc<Wal>>` oder No-op-Guard), ruft weder `prepare_batch` noch `lock_truncate` auf (`write.rs:564` / `group_commit.rs:48`).
     - `Wal::replay` (`wal/replay.rs`) erkennt `MFW2`, `MFW3` und `MFW4` anhand des 4-Byte-Headers.
  2. **Flusher-Härtung (`wal/flusher.rs:330-456`):**
     - Poison-Drain (`:348-358`): Bei Fehler von `check_writable_state(&poison_state, false)` werden ausschließlich `WalCommand::Append`-Einträge aus `rx.try_recv()` mit `WalError::Poisoned` beantwortet; der erste Nicht-`Append`-Befehl (`Truncate` / `RecoveryTruncate` / `Scan` / `Rewrite`) wird in `pending_cmd` geparkt (`break`), damit `RecoveryTruncate` nach `TornWrite` nicht verloren geht.
     - `guards_len == 0`-Ausnahme (`:397`) entfernen (`has_more_in_flight` prüft strikt `in_flight_appends.load(Acquire) > guards_len`), doppelte `try_recv()`-Drain-Schleife (`:368-388` / `:421-441`) in eine Hilfsfunktion zusammenführen, totes `flusher_last_hmac` (`:330,586`) entfernen.
     - Alle `sync_all`/`sync_data`/`sync_dir`-Stellen laufen über `sync_file_or_poison` (`INV-FSYNC-1`).
  3. **Typisierte Fehler (`wal/error.rs`, `R-6`):**
     - `WalError::{Poisoned { cause }, DurabilityOutcomeUnknown { cause }, TornWrite { .. }, ...}` mappt genau einmal auf `ContextraError::Poisoned` / `ContextraError::DurabilityOutcomeUnknown`.
     - Irreversible Ursachen (`FsyncFailed`, `WriteFailed`, `TruncateFailed`, `HmacChainDiverged`) rufen niemals `truncate` auf und melden `DurabilityOutcomeUnknown` (Fehlermeldung in `write.rs:573,966` bereinigen — kein „WAL anchor rollback executed“ bei irreversibler Ursache!). Nur `TornWrite` darf `RecoveryTruncate` + `CAS(TornWrite -> 0)` auslösen.
  4. **`Bytes`-Zero-Copy im Write-Pfad (`S-04`):**
     - `LsmStorage::tx_buffer` auf `TxBuffer<(Bytes, Bytes)>`, `StagedCommitOp` (`group_commit.rs:13-16`) und `WalOp` (`wal/encode.rs:48-59`) auf `Bytes` umstellen; `all_wal_entries` in `write.rs:947` nur klonen, wenn `storage.has_observers()` wahr ist.
- **Anti-Patterns:** Kein `fsync`-Retry auf vergiftetem Handle (`INV-FSYNC-1`); kein HMAC-Aufruf in `Synced` ohne Encryption oder in `Buffered`/`MemoryOnly`.
- **Pflicht-Tests & Gate:** `cargo test -p contextra-store --features fault-injection,test-hooks --locked`, `durability_outcome_typed` (jede irreversible Ursache liefert `DurabilityOutcomeUnknown`, Zähler = 0 Truncates), `wal_v4_format_and_modes` (`MFW4`-Roundtrip, Replay von `MFW2`/`MFW3`/`MFW4`-Fixtures, 0 HMAC-Bytes bei `MFW4`), `crash_kill_durability` 30×, `wal_bench` & `lsm_commit_probe_bench`.

### `WP-X1` — `lock_order.rs`-Sync, `debug_assertions`-Lock-Checker & `contextra-sync` (`TASKS.md`: `F1.4`)
- **Ziel & Ref:** `docs/SPEC.md` §3.1, §4 `R-5`, `DEC-01`, `DEC-16`. *Vorbedingung:* `WP-W1` & `contextra-sync` in `Cargo.toml`.
- **Scope:**
  - *Create:* `tests/core/lock_order_registry.rs`.
  - *Delete:* `src/sync.rs` (ersetzt durch `contextra_sync`).
  - *Modify:* `Cargo.toml` (`contextra-sync = { workspace = true }`), `src/lib.rs:73`, `src/lsm/lock_order.rs`, `src/wal/mod.rs` (`last_hmac` → `parking_lot::Mutex` / `contextra_sync::Mutex`), `src/lsm/engine.rs` (Lock-Typen verifizieren).
- **Details & Edge-Cases:**
  - `lock_order.rs` auf die exakten 16 Ränge `100..960` aus §3.1 (`docs/SPEC.md` §4 `R-5`) synchronisieren.
  - Unter `#[cfg(debug_assertions)]`: task-/thread-lokaler Stack (`tokio::task_local!` + `thread_local!`), der bei Akquisition strikt `new_rank > current_max_rank` prüft (gleicher Shard-Rang in `MemTable` / `BlockCache` oder Multi-WAL nach `Arc`-Adresse erlaubt, wenn dokumentiert).
- **Pflicht-Tests & Gate:** `lock_order_registry`, komplette Test-Suite unter Debug (`debug_assertions`) ohne Rangverletzung, `cargo test -p contextra-store --test loom_gate --locked` (mit `RUSTFLAGS="--cfg loom"`).

### `WP-R2` — `StorageEngine` `(Bytes, Bytes)`-Port, Lazy k-Way-Merge & SSI-Prefix-Tracking (`TASKS.md`: `F3.2`, `S-05`)
- **Ziel & Ref:** `docs/SPEC.md` §6.5 (`S-05`), §8.3, `DEC-35`. *Vorbedingungen:* `WP-E0`, `WP-M2`, `WP-W1`, `contextra-ports` (`KvPair = (Bytes, Bytes)`), `contextra-mvcc` (`ReadSet::record_prefix`).
- **Scope:**
  - *Modify:* `src/lsm/ops.rs:42-95`, `src/lsm/ops/read.rs:53-66,175-371`, `src/lsm/scan.rs:85-250`, `src/sstable/reader_ext.rs`, `benches/redb_comparative_bench.rs`, `examples/scan_path_counts.rs`.
- **Details & Edge-Cases:**
  - `StorageEngine::scan`, `scan_prefix`, `scan_prefix_tracked`, `scan_prefix_at` liefern `Vec<KvPair>` (`KvPair = (Bytes, Bytes)`), `scan_bounded` & `scan_prefix_bounded` liefern `(Vec<KvPair>, Option<Bytes>)`, `put_batch` nimmt `&[KvPair]`.
  - `collect_visible_entries` wird durch einen **lazy k-Way-Merge-Iterator** über `MemTable::next_batch(..., MEMTABLE_SCAN_BATCH = 256)` (aktive + immutable MemTables, alle `parking_lot`-Read-Guards vor jedem `.await` frei!), überlappende `SstableStream`/Block-Seek-Cursor (mit `BlockCache` zero-copy `Bytes::slice`) und `StoreGate::check_version` ersetzt.
  - **Echter `limit`-Pushdown & `check_accumulator = true`:** Sobald `limit` gültige (nicht-tombstoned, nicht-gegated) Keys geliefert wurden, bricht der k-Way-Merge sofort ab (keine volle Materialisierung). Ungeboundete Pfade (`scan_prefix_at`, `scan_prefix`, `scan(..., None)`) aktivieren `check_accumulator = true` (`MAX_SCAN_MERGE_ACCUMULATOR = 100_000`, `read.rs:254,338` behoben).
  - **`scan_prefix_tracked` (`read.rs:53-66`):** Ruft `storage.tx_buffer.record_prefix(tx_id, prefix, snapshot_seq)` (via `ReadSet::record_prefix`) auf statt nur `register_read` pro gefundenem Einzelkey (schließt Phantom-Lücke).
- **Pflicht-Tests & Gate:** `redb_comparative_bench` auf `ext4` (`range_scan` ≤ **1,5×** `redb`), `scan_path_counts` DHAT (0 `to_vec()`-Allokationen pro Eintrag), SSI-Prefix-Phantom-Konflikt-Test, `MAX_SCAN_MERGE_ACCUMULATOR`-Grenzwerttest für `scan_prefix_at` und `scan_bytes`.

### `WP-D1` — `ENOSPC`-Degraded-Modus (`RESERVE`-Datei + `StorageHealth::DiskFull`) (Backlog `P2`)
- **Ziel & Ref:** `DEC-38`, `P2`. *Vorbedingung:* `WP-W1`.
- **Scope:** *Create:* `src/reserve.rs`, `tests/fault/enospc_degraded.rs`; *Modify:* `src/lsm/{engine.rs:25-29, recovery.rs}`, `src/wal/io.rs`.
- **Details:** Reserviert eine 4-MiB-`RESERVE`-Datei beim Open; bei `ENOSPC` während Flush/Checkpoint-Recovery wird `StorageHealth::DiskFull` gesetzt, neue Schreib-Commits werden fail-closed abgewiesen, während Lese-/Delete-/Compact-Pfade mit freigegebener Reserve sauber auslaufen.
- **Pflicht-Tests & Gate:** `FaultVfs` mit `ErrorKind::StorageFull` (`ENOSPC`) → `DiskFull`, kein Datenverlust, Reopen nach Platzfreigabe gesund.

### `WP-A1` — Modul-Schichtung, Clippy-Feature-Matrix & API-Sync (`TASKS.md`: `F3.2`+)
- **Ziel & Ref:** `docs/SPEC.md` §4 `R-1`, §8.1, `DEC-03`, `DEC-06/07`, `DEC-20`, `DEC-22`. *Vorbedingungen:* `WP-E0`, `WP-R2`, `WP-X1`. *(Hinweis: `src/scanner/**` und `feature = "inspect"` sind bereits in `WP-E0` gelöscht und dürfen hier nicht wieder eingeführt werden.)*
- **Scope:**
  - *Create:* `src/limits.rs`, `src/health.rs`, `tests/core/layering_guard.rs`.
  - *Delete:* `src/kv/mod.rs`, `RecordSealer`/`RecordAuthenticator`/`SealedEnvelope` (`src/util.rs:20-74`, `src/lib.rs:90`).
  - *Modify:* `src/lib.rs`, `src/util.rs`, `src/lsm/{engine.rs, scan.rs, commit.rs}`, `crates/contextra-store/{API,SPEC,PLAN,STATUS,AGENTS}.md`.
- **Details:** Zyklen `sstable → lsm` und `util → lsm::config` über `limits.rs`/`health.rs` brechen; `snapshot_registry(&self) -> &Arc<SnapshotRegistry>` (Tier A) ergänzen und Feld `snapshot_registry`/`ssi_validator` (`engine.rs:46,82`) sowie Tier-C-Methoden (`point_lookup_metrics`, `cleanup_intent_locks_where`, `clear_intent_locks_*`) auf `pub(crate)` demoten.
- **Pflicht-Tests & Gate:** `layering_guard`, `cargo clippy -p contextra-store --no-deps --all-targets -- -D warnings`, komplette Feature-Matrix (`default`, `fault-injection,test-hooks`, `legacy-wal-key`, `docid-128`, `encryption-at-rest`, `memory-only-storage`, `cfg(loom)`).

---

### `WP-P1` — Ein Hot-Path-Hash: XXH3 für MemTable-Sharding & Bloom, SSTable **V5** (`TASKS.md`: `F1.4`/`F3.2`, `D-41`, Erratum `E-43`)
- **Ursache:** Bloom-Probe und -Insert hashen mit kryptographischem BLAKE3 (`src/sstable/bloom.rs:90-91`); `WP-M2` ließ die Hash-Wahl offen (FNV-1a ist byteweise seriell, `ahash` ist nicht versions-/plattformstabil und darf nie persistente Bits bestimmen).
- **Scope:** `Cargo.toml` (Workspace-Dep `twox-hash = { version = "2", default-features = false, features = ["xxhash3_64", "xxhash3_128"] }`, `deny.toml` prüfen — MIT), `src/memtable.rs` (`shard_for`), `src/sstable/{bloom,builder,reader}.rs`, `tests/core/` (Golden-Fixtures), `benches/sstable_bench.rs` (`bloom_probe`).
- **Details:** (1) `shard_for(key) = (xxh3_64(key) as usize) & (SHARD_COUNT - 1)` — ersetzt die Formulierung „FNV-1a oder fester `ahash`-Seed“ in `WP-M2`. (2) SSTable **V5** = V4 + Footer-Byte `bloom_hash_id` (`0` = BLAKE3-Legacy, `1` = XXH3-128); Bloom-Doppelhashing `h1 = lo64`, `h2 = hi64 | 1`; Reader akzeptiert V3/V4/V5 und wählt die Hashfunktion **ausschließlich** über `bloom_hash_id`; Writer schreibt V5; Compaction migriert schleichend (kein Big-Bang-Rewrite). (3) BLAKE3 bleibt nur für Vollintegrität (`R-8`).
- **Regel 3/4:** Golden-Fixtures V4 + V5 (inkl. Bloom-Bits), Abwärtskompatibilitätstest (V4-Datei lesen, compacten ⇒ V5), Korruptionstest auf `bloom_hash_id ∉ {0,1}` ⇒ typisierter Formatfehler, Crash-Test für den V5-Writer (`CrashVfs`).
- **Gate (R1):** `bloom_probe` (24-B-Key) ≤ **15 ns**; `MemTable Concurrent Puts` ≤ **1,8 ms**; Shard-Verteilung `max/avg ≤ 1,25` für `t:1:doc:*`, `__col:*`, User-Keys; `./scripts/verify.sh -p contextra-store --fault --nextest`.

### `WP-P2` — Zero-Copy-Lesepfad versiegelter SSTables (`SealedMap`) & `multi_get_at` (`TASKS.md`: `F3.2`, `D-42`, Erratum `E-43`)
- **Ursache:** Jeder ungecachte Blockzugriff = `spawn_blocking`-Hop + `Vec`-Kopie (`src/sstable/reader.rs:789-799`, `get_block` `:881-896`): `point_lookup_without_cache` **9,4 µs** vs. `with_cache` 0,74 µs; `competitive_kv` Random-Read 100k **1,50×** `redb`; `range_scan` **3,83×** `redb` (zusätzlich `D-05`-Allokationen). Hydration ruft k getrennte `get_at_seq`.
- **Depends on:** `WP-R2` (`KvPair`, lazy Merge), `contextra-sys` `WP-04` (`SealedMap::advise`, `Bytes`-Owner), `contextra-ports` `WP-06` (`multi_get_at`).
- **Details:** (1) Beim Öffnen einer versiegelten SSTable (nach `rename` + `fsync`, nie wieder beschrieben — `INV-SEAL-1`) `SealedFile::new_verified(file, len)` + `SealedMap`; Punktzugriffe `Advice::Random`, Scan-/Compaction-Streams `Advice::Sequential`. (2) `get_block` liefert `Bytes::from_owner(Arc<SealedMap>)`-Slices (zero-copy); nur verschlüsselte (`MFW3`-Pfad/`KeyManager`) Blöcke werden dekodiert. **Kein** `spawn_blocking` im Lesepfad versiegelter Dateien. (3) Test-VFS (`CrashVfs`/`FaultVfs`) nutzen weiterhin `VfsFile::read_at` — synchron, ohne Thread-Hop. (4) Erasure/`compact()`: `BlockCache::evict_file` + Drop aller Reader-`Arc`s **vor** `unlink` (Test: nach `erase(Purged)` hält kein Mapping mehr die gelöschte Datei — `/proc/self/maps`-Check unter Linux). (5) `LsmStorage::multi_get_at`: Keys sortieren, ein MemTable-Pass, je SSTable ein Pass über Bloom → Index → Block (Block-Wiederverwendung bei benachbarten Keys).
- **Gate (R1):** `point_lookup_without_cache` ≤ **2 µs**; `random_read` ≤ **0,8×** `redb`; `competitive_kv` Random-Read 100k ≤ **1,0×**; `range_scan` ≤ **1,2×**; `mixed_workload` ≤ **1,3×**; `sequential_write` 1M ≤ **1,0×**; `multi_get_at` (k=10, alle SST-resident) ≤ **6 µs**; Miri-Lauf nutzt `cfg(miri)`-Fallback (`read_at`), `miri__store__{sb,tb}` grün.

### `WP-P3` — Open- & Build-Latenz, Bench-Validität (`TASKS.md`: `F3.2`, `D-38`, `D-42`, `M-02`)
- **Befund:** `lsm_open_close` **50,5 ms**; `sstable_build/streaming_build/5000` **24,4 MiB/s**; `LSM_Concurrent_Commits` zu ~88 % Setup.
- **Vorgehen (Messung vor Fix):** `tracing`-Spans je Open-Phase (`DirLock`, Manifest-Load, WAL-Replay, SSTable-Open, Erasure-Journal, Worker-Start) + Bench-Split `lsm_open_existing` / `lsm_create_new`; `sstable_build` getrennt in `build_only` und `build_plus_fsync`. Bekannter Beitrag: 8-MiB-Journal-Vorallokation (`F1.2`, `K-011`). SSTables beim Open parallel (begrenzte `JoinSet`, ≤ `available_parallelism`) öffnen; Index/Bloom lazy beim ersten Zugriff laden. `LSM_Concurrent_Commits` per `iter_batched` (Open außerhalb der Messung).
- **Gate (R1):** `lsm_open_existing` (leer) ≤ **5 ms**, `lsm_create_new` ≤ **10 ms** (inkl. `fsync`); `sstable_build/build_only` ≥ **200 MiB/s**; `LSM_Concurrent_Commits` ohne `SETUP_DOMINIERT`-Markierung.

## §6 Crate-Abnahmekriterien (Definition of Done — `contextra-store`)

1. **Null offene WPs & 0 rote Tests:** Alle WPs bis `WP-A1` (`WP-D1` für P2) abgeschlossen; sämtliche 8 Test-Binaries (`core`, `fault`, `legacy`, `differential`, `stress`, `loom_gate`, `proc_fd_exhaustion`, `proc_resource_leaks`) **inkl. aller `17+1` ehemaligen Befunde** laufen deterministisch grün.
2. **Qualitäts- & Sicherheits-Gates:** `cargo fmt --all --check`, `cargo clippy -p contextra-store --no-deps --all-targets -- -D warnings`, `cargo test -p contextra-store --features fault-injection,test-hooks --locked`, `cargo deny check` (mit 0 Store-Advisories nach Entfernen von `lru`) und `tools/check_release_without_fault_code.sh` bestehen.
3. **Architektur & Format-Integrität:** `#![forbid(unsafe_code)]`, 0 `.unwrap()`/`.expect()`/`[]` im Produktionscode, `tests/core/layering_guard.rs` + `tests/core/lock_order_registry.rs` + `debug_assertions`-Lock-Checker grün, Golden-Fixtures (`MFW2`, `MFW3`, `MFW4`, `CMAN`, `MFMN`, `MFSX`, `MFST`) grün, `StoreErasureKernel`-Gates (`tools/erasure_gates.py`) ohne Verstöße.
4. **Quantitative Benchmark-Abnahme (`docs/SPEC.md` §10.2 auf validiertem `ext4`/`xfs`, Swap = 0, CV < 15 %):**
   - `sequential_write` ≤ **1,5×** `redb` (Ist: `1,26×`)
   - `mixed_workload` ≤ **2,0×** `redb` (Ist: `1,68×`)
   - `random_read` ≤ **1,0×** `redb` (Ist: `0,81×`)
   - `range_scan` ≤ **1,5×** `redb` (Ist: `3,15×` → Ziel nach `WP-R2`)
   - `MemTable`-Hash-Verteilung über alle 16 Shards gleichmäßig für `t:*`-Keys (`WP-M2`).
5. **Dokumentations-Sync:** `API.md`, `SPEC.md`, `PLAN.md`, `STATUS.md` und `AGENTS.md` sind 1:1 synchronisiert; `PROGRESS.log` und `TASKS.md` gemäß `AGENTS.md` §5 fortgeschrieben.

### Testergebnisse 2026-12-03 (Nachtrag)

- Lauf 2026-12-03 (Zwischenstand, Umbau läuft): 1 rot (`wal_hmac_chain_ordering::test_group_commit_hmac_chain_no_bifurcation`), 1 Timeout (`chaos_power_cut_sigkill_recovery`, 180 s). Abdeckung Zeilen 72,5 %. Ergebnis gilt nur für diesen Zwischenstand.
