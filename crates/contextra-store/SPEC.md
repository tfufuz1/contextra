# SPEC.md — `contextra-store` (interne Architektur & Entscheidungen)

> Stand: 2026-12-01 · Normative Basis: `docs/SPEC.md` (MSA v3.2, HEAD `7e17f1b58`).
> Externe Grenze: `API.md` · Arbeitspakete: `PLAN.md` · Live-Status: `STATUS.md` · Regeln: `AGENTS.md`.
> Rangfolge bei Widerspruch: `docs/SPEC.md` → `capabilities.toml` → Code am HEAD → diese Datei.

## 1. Architekturentscheidungen (`DEC-xx`)
Format: **Problem → Entscheidung → Konsequenz/Invariante.**

- **DEC-01 Lock-Hierarchie (`INV-LOCK-ORDER-1`, `R-5`, `S-03`).** `src/lsm/lock_order.rs` ist einzige Quelle (SSoT) mit den verbindlichen Rängen aus `docs/SPEC.md` §4 `R-5` (`100 RANK_FLUSH_MUTEX < 150 RANK_ERASURE_KERNEL < 200 RANK_COMMIT_MUTEX < 250 RANK_PENDING_COMMIT_QUEUE < ... < 950 RANK_BLOCK_CACHE < 960 RANK_ERASURE_GATE`). Erzwingung über maschinenlesbare Konstante `LOCK_ORDER`, Registry-Test und `debug_assertions`-Lock-Order-Checker (`WP-X1`). Kein Blatt-Guard (≥ 900) über `.await`.
- **DEC-02 Abhängigkeits-Wahrheit (`R-7`, §3.2 Nr. 8).** Ungenutzte `uuid` und `memmap2` werden aus `Cargo.toml` entfernt (`WP-G1`). `contextra-crypto` wird gemäß `D-29` verschlankt genutzt (nur `KeyManager` / `WalHmac` für optionales `encryption-at-rest`). `contextra-sys` liefert zentrale OS-Primitiven (`D-27`).
- **DEC-03 Public-Surface-Tiers (`API.md` §3).** Tier A eingefroren; Tier B `#[doc(hidden)]`/Feature-gated; Tier C wird nach `rg`-Nachweis auf `pub(crate)` demoted (`WP-A1`).
- **DEC-04 Persistenzformate eingefroren.** WAL `MFW3` (liest `MFW2`), SSTable V4 (`MFSX`, liest `MFST`/`<4`), Manifest v2 (`CMAN`, liest `MFMN`), Tenant-Präfix `t:<tenant>:`. Änderungen nur mit Migration + Golden-Fixture (`WP-F1`) + Kompatibilitätstest.
- **DEC-05 Feature `inspect` (entfernt, `WP-E0`).** `src/scanner/**` ist gelöscht; das Feature `inspect` hatte keinen Nutzer mehr und wurde aus `Cargo.toml` entfernt.
- **DEC-06 / DEC-07 Altlasten-Cleanup.** Verwaistes `src/kv/mod.rs` und doppelte Sealer-Traits (`util::{RecordSealer, RecordAuthenticator, SealedEnvelope}`) entfernen (`WP-A1`).
- **DEC-08 / DEC-09 Test-Hooks & Fault-Injection.** Alle `*_for_test` hinter `any(test, feature = "test-hooks")`; Fault-Injection (`WalFaults`) strikt instanzgebunden hinter `feature = "fault-injection"` (keine globalen Statics).
- **DEC-10 Flaky Chaos-Test = Blocker.** `test_chaos_task_massacre` wird deterministisch mit Seed und `Action::Block` + `JoinHandle::abort()` stabilisiert (`WP-T2`).
- **DEC-11 Commit-I/O unter `commit_mutex` (`D-26` abgeschlossen).** Option B (`commit_mutex` über `fsync`) ist dauerhaft akzeptiert (`25,6 Commits/fsync` bei 32 Writern belegt). `INV-COMMIT-1`: Sichtbarkeit (`last_committed_tx`) steigt monoton und erst nach WAL-`fsync` + MemTable-Apply.
- **DEC-12 / DEC-34 Poison-Zustandsmaschine & typisierte WAL-Fehler (`R-4`, `R-6`).** `Wal::poison` (`AtomicU8`, `compare_exchange(0, cause)`): nach `FsyncFailed | WriteFailed | TruncateFailed | HmacChainDiverged` irreversibel vergiftet; nur `TornWrite` über Open-Heal behebbar. Internes `src/wal/error.rs` (`WalError`) mappt auf typsicheres `ContextraError::Poisoned` / `DurabilityOutcomeUnknown` (`WP-W1`).
- **DEC-14 `LsmConfig`-Secret-Hygiene.** `encryption_passphrase` mit `#[serde(skip_serializing)]` und redigiertem `Debug`.
- **DEC-16 Loom-Scope.** `crate::sync` schaltet zwischen `parking_lot`/`std` und `loom` um. Sichtbarkeits-Atomics und Gate-Snapshots sind per `#[cfg(loom)]` prüfbar (`FlushPurgeFence` entfällt in `WP-E0`).
- **DEC-19 Altlast `validate_against_features` (`D-31`).** `DurabilityMode::validate_against_features` und `FeatureRing`-Nutzung werden entfernt; ausschließlich `validate_durability` bleibt.
- **DEC-20 `snapshot_registry`-Zugriff.** Accessor `LsmStorage::snapshot_registry(&self) -> &Arc<SnapshotRegistry>` (Tier A), danach Feld `pub(crate)`.
- **DEC-22 Modul-Schichtung & Zyklenabbau.** Zyklen `sstable → lsm`, `util → lsm::config`, `erasure → lsm` durch `src/limits.rs` und `src/health.rs` sowie `tests/layering_guard.rs` auflösen (`WP-A1`).
- **DEC-23 Test-Harness-Konsolidierung (`WP-B1`, DONE).** `autotests = false` in `Cargo.toml`; 8 Harness-Binaries (`core`, `fault`, `legacy`, `differential`, `stress`, `loom_gate`, `proc_fd_exhaustion`, `proc_resource_leaks`).
- **DEC-24 MemTable-Zwei-Band-Partitionierung (`INV-MT-SHARD-1`, `S-01`, `WP-M1`, `SUPERSEDED` durch DEC-48).** Schlüssel im System-Band `B = [b"__", b"_\x60")` werden per Hash verteilt; alle übrigen Schlüssel monoton range-partitioniert. Einheitliche `band_overlap`-Funktion; `iter()`/`iter_latest()` in $O(n \log 16)$.
- **DEC-25 `StoreLifetime` & zweiphasiges `close()` (`WP-L1`).** `StoreLifetime { dir_lock, tracker, cancel }` hält `DirLock` über die gesamte Lebensdauer aller getrackten Tasks (`StoreSpawner`). `close()` setzt `closed: AtomicBool`, draint In-Flight-Commits, flusht und fährt Tasks herunter. `open()` wartet gebunden bis `dir_lock_wait`.
- **DEC-26 I/O-Seam & einheitliche Temp-Namen (`R-4`, `WP-G1`).** `RealFs` in `src/io_seam/real_fs.rs` ist einzige Produktionsdatei mit direktem FS-Zugriff; `temp_path_for` nutzt `.{ziel}.{pid}.{counter}.tmp` (`AtomicU64`, `create_new` → `write_all` → `sync_all` → `rename` → `sync_dir`). `copy_durable` arbeitet streaming (`S-06`). **Stand `WP-G1b`:** `RealFs`/`RealFsFile` in `io_seam/real_fs.rs` (Ratchet `no_direct_fs_in_production`: `io_seam/real_fs.rs` 25, `io_seam.rs` 1, `wal/mod.rs` 18 [`WP-W1`], `util.rs` 1 [`DirLock`, `WP-L1`]); `lsm/engine.rs` ohne `tokio::fs` (Legacy-WAL-Migration über `StoreIo`); Recovery entfernt Temp-Reste beider Schemata (`is_legacy_temp_name`). Nicht migriert (Out-of-Scope): Temp-Namen in `sstable/builder.rs` (`{name}.tmp.{pid}`, von Alt-Schema-Bereinigung erfasst), `wal/hmac.rs` (`WP-W1`), `manifest/rollover.rs` (`MANIFEST.new.*`).
- **DEC-27..DEC-31 & DEC-33 (`SUPERSEDED` durch MSA v3.0 `D-26`, `D-27`, `D-34`).** Die v2.0-Entscheidungen `StoreKeyring`/`CKR1`, `Journal`-Codecs, fail-closed `Erasure`-Zeugen, `MediaScrub` (`WP-K1`, `WP-E1..E3`) sowie `CommitOrderGate` (`WP-C1`) sind **verworfen/abgelöst**.
- **DEC-35 Scan-Pfad Zero-Copy & Pushdown (`S-05`, `WP-R1` Teil 1 DONE / `WP-R2`).** `SstableReader::seek_start_block`, `collect_visible_entries` gibt Leselocks vor SST-I/O frei, `LsmStorage::scan_bytes`. In `WP-R2`: `StorageEngine::scan`/`scan_prefix` auf `(Bytes, Bytes)`, Limit-Pushdown, aktiver Accumulator-Guard, `ReadSet::record_prefix` in `scan_prefix_tracked`.
- **DEC-38 ENOSPC-Degraded-Modus (`WP-D1`).** `RESERVE`-Datei + `StorageHealth::DiskFull` bei `ENOSPC` ohne Datenverlust.
- **DEC-41 Schlanker Löschkern bleibt; Compliance-/Altlasten-Mantel entfällt (`D-34` Rev. 6, `E-34`, `R0.3a`, `WP-E0`).** `StoreErasureKernel` (`src/erasure/{mod,journal,gate,filter,pending,purge_lsm}.rs`) bleibt erhalten (26/26 Tests grün, ~1 ns `AtomicBool`-Fast-Path). Entfernt werden nur `erasure/ledger.rs` (`StoreLedger`), `lsm/fence.rs` (`FlushPurgeFence`, `enter_purge` hat 0 Aufrufer) und das alte `src/scanner/`-Duplikat. In `WP-E0` werden `KernelStoreScanner` (`K-51` auf `ResolvedScope`), `Journal::open` (lazy/≤ 64 KiB Reserve statt 8 MiB on Boot) und dynamische `expected_layers` gefixt.
- **DEC-42 `DurabilityMode` & Commit-Allokationen (`S-04`, `D-29`, `R1.2`, `WP-W1`).** Default-WAL nutzt **CRC-32 IEEE** (`crc32fast`); HMAC-SHA256 nur bei aktivierter Verschlüsselung (`KeyManager`). `WalNoHmac` und `MemoryOnly` rechnen kein HMAC; `MemoryOnly` umgeht WAL komplett. `Bytes`-Zero-Copy im Write-Pfad + bedingtes `all_wal_entries.clone()` nur bei aktiven Observern.
- **DEC-43 Echter OS-`DirLock` (`S-02`, `D-27`, `R1.1`, `WP-L1`).** `DirLock` wird aus `contextra-sys` (`File::try_lock()`) bezogen statt einer leeren `.dirlock`-Datei.
- **DEC-44 Flusher & Cancel-Guard-Korrekturen (`S-03`, `R1.2`, `WP-T2`/`WP-W1`).** `LeaderCancelGuard::drop` nutzt synchrones `parking_lot::Mutex` statt `try_lock` (verhindert Follower-Livelock). `wal/flusher.rs` Poison-Drain lehnt nur `Append` ab und behält Control-Commands (`Truncate`/`Scan`/`Rewrite`) in `pending_cmd`; `guards_len == 0`-Zweig (D-04-Bypass) und totes `flusher_last_hmac` werden entfernt; Drain-Schleife dedupliziert.
- **DEC-45 Panikfreie Dekodier- & Konvertierungshelfer (`R-1`, `G-01`/`G-03`, `R0.2`, `WP-G1`).** Persistierte Formate (SSTable-Index/-Trailer/-Bloom, WAL-Replay, Journal) werden über `util::{slice_at, array_at, le_u16_at, le_u32_at, le_u64_at, usize_from_u64}` dekodiert; zu kurze Puffer oder nicht darstellbare Längen liefern `ContextraError::Storage("corrupted …")` statt Panic/Wrap. Hash→Index über `util::hash_index` (Modulo in `u64`, auf 64-Bit bit-identisch zu `(h as usize) % m` ⇒ Bloom-Bitpositionen formatkompatibel). Metrik-/Raten-Casts ausschließlich über `util::saturating_f64_to_{u64,usize}` / `saturating_u128_to_u64` (dokumentierte Sättigung; einzige `#[expect(cast_*)]`-Stelle). Persistierte `u16`-Längen im Journal (`len_u16`) schlagen bei Überlauf mit `ErasureError::InvalidTarget` fehl statt still zu kürzen. Kernlogik nutzt `BTreeMap`/`BTreeSet` (u. a. `LsmStorage::intent_locks`, Recovery-`pending_tx_map`, Manifest-Live/Dead-Sets). Testcode erlaubt nur `unwrap/expect/panic/indexing_slicing/cast_*` (gleicher Satz wie `lib.rs` `cfg_attr(test)`); Wanduhr/`env::var` in Tests nur per dateilokalem `#![allow(clippy::disallowed_methods, reason = …)]` (Ablösung `WP-T2`).
- **DEC-46 Erasure-Härtung abgeschlossen (`WP-E0`, `R0.3a`, `D-34` Rev. 6, `E-34`).** `KernelStoreScanner` prüft record-genau gegen `ResolvedScope` (MemTable, SSTable-Keys, WAL-Records inkl. entschlüsseltem `MFW3`; `K-51`); `Journal` wird lazy angelegt, Reserve 64 KiB; `expected_layers` = 3 Store-Layer ∪ `plan.expected_layers` (Engine-`LayerRegistry`); altes `ledger.log` wird beim Open per `tracing::info!` gemeldet und ignoriert; Feature `inspect` entfernt. Live/Replay-Divergenz nach Crash in `Sealed` behoben (s. Schnittstelle „Journal-Replay `Sealed`“). Crash je Phase (`Planned`, `Gated`, Purge-Tick, Fault vor/nach `rename` der Ersatz-SSTable, nach Purge, `Sealed`) in `tests/core/erasure_crash_phases.rs`: nach Neustart nie halb sichtbar, Fortsetzung bis `Completed`, Canary physisch entfernt. Crash-Modell: Prozessabbruch (`drop` ohne `close`) bzw. fail-stop per Fault-VFS; Power-Loss (`CrashVfs`) bleibt offen, da WAL/SSTable-Pfade noch nicht vollständig über `Vfs` laufen (`WP-W1`).
- **DEC-47 Store-Lebensdauer (`WP-L1`, Teilumsetzung von `DEC-25`/`DEC-43`).** `lsm/lifetime.rs`: Hintergrund-Tasks und WAL-Flusher halten einen Anteil an der Verzeichnissperre; die Sperrdatei wird nie gelöscht. `open()` wartet bis `dir_lock_wait`. `close()` ist idempotent und bei vergiftetem WAL fail-closed. Offen bis `contextra-types` `WP-03` / `contextra-sys` `WP-02`: `contextra_sys::DirLock` (`.dirlock`, `AlreadyLocked`), `ContextraError::Poisoned`/`DurabilityOutcomeUnknown`; bis dahin lokaler `util::DirLock` (`dir/LOCK`) und `ContextraError::Storage`.
- **DEC-48 MemTable-Hash-Sharding (`WP-M2`, `S-01`, `D-35`/`D-37`/`D-41`; löst DEC-24 ab).** Shard = XXH3-64(key, Seed 0) mod 16 (`twox-hash`); keine Sonderbänder. Geordnete Sichten (`iter`, `iter_latest`, `next_batch`) entstehen im 16-Wege-`BinaryHeap`-Merge, der alle Shard-Read-Guards (Rang 700, Index-Reihenfolge) für genau einen synchronen Aufruf hält; Schreiber halten nie mehr als einen Shard-Guard. `next_batch(range, cursor, n)` liefert höchstens `n` Keys mit allen Versionen und überlebt kein `.await`; `MEMTABLE_SCAN_BATCH = 256`. Prefix-/Range-Scans besuchen immer alle 16 Shards. Nur RAM-Struktur, kein Persistenzformat betroffen.
- **DEC-49 Abbruchsicherer Commit (`WP-T2`, Teilumfang, `INV-FSYNC-1`/`R-5`).** Wird ein Commit-Future nach Übergabe an den Flusher verworfen, merkt `Drop` `(Startoffset, Start-HMAC)` im `Wal` vor; `prepare_batch`, Flush- und Erasure-WAL-Tausch kürzen vor jeder weiteren Nutzung darauf zurück (FIFO hinter dem `Append`). `state.read` wird vor dem Append erworben, damit zwischen `fsync` und MemTable-Apply kein abbrechbares `.await` liegt (`400 → 500`). Der Leader gibt `commit_mutex` erst nach seinem Cleanup frei (SSI-Rücknahme `S-12` ohne `forget_range` korrekt) und fasst nach Übernahme seiner Queue die gemeinsame Queue nicht mehr an. `pending_commit_queue` ist `parking_lot::Mutex`. Ebenso reparieren `rollback_to_tx` (vor der Offsetsuche) und `close()` (auch bei leerer MemTable). Grenze: Crash oder Drop ohne weiteren Schreiber vor der Reparatur ⇒ der abgebrochene Batch kann beim Replay erscheinen (Ausgang ungewiss, `K-017`).

## 2. Modul- & Abhängigkeitsgraph
### 2.1 Zielschichten (SOLL)
| Schicht | Module | Verantwortung | Erlaubte interne Importe |
|---|---|---|---|
| **L0 Blätter** | `memtable.rs`, `key_source.rs`, `system_pressure.rs`, `io_seam/**`, `fsync.rs`, `sync.rs`, `limits.rs`, `health.rs` | RAM-Struktur, Schlüsselmaterial, Druck-Signal, VFS-Seam, Sync-Primitive, Limits | nur L0 (`fsync → io_seam`) |
| **L1 Bausteine** | `wal/**`, `manifest/**`, `sstable/**`, `util.rs` | Dateiformate, Integrität (CRC-32 / opt. HMAC), Block-Cache | L0 |
| **L1.5** | `io_budget.rs` | Token-Bucket / I/O-Budget | `system_pressure` |
| **L2 Dienste** | `compaction/**`, `erasure/**` (ohne `ledger.rs`) | Merge/Retention, Tombstone-Bereinigung, `StoreErasureKernel` | L0, L1 |
| **L3 Orchestrierung** | `lsm/**` | `LsmStorage`, Commit, Flush, Recovery, Scan, Observer, `StoreLifetime` | L0–L2 |
| **L4 Adapter** | `tenant_codec.rs`, `engine/memory_only.rs`, `loom_api.rs` | Tenant-Isolation, Test-Double | L0–L3 |

**Verbotene Abhängigkeiten:** Keine Aufwärtskanten (L0/L1/L2 → `lsm`; L0/L1 → `compaction`/`scanner`/`tenant_codec`); kein `unsafe` (`#![forbid(unsafe_code)]`). Modul-Zyklen (`sstable→lsm`, `util→lsm`, `erasure→lsm`) werden in `WP-E0`/`WP-A1` beseitigt und per `tests/layering_guard.rs` überwacht.

## 3. Daten-Ownership & Zustandsmaschinen
### 3.1 Eigentum (`LsmStorage`, `src/lsm/engine.rs`)
- `state: Arc<RwLock<LsmState { memtable, immutable_memtables }>>`: aktive & eingefrorene MemTables.
- `sstables: Arc<RwLock<Vec<Arc<SstableReader>>>>`: Katalog, sortiert nach `max_seq & !TOMBSTONE_BIT` aufsteigend.
- `wal: Arc<RwLock<Arc<Wal>>>` & `pending_sealed_wals: Arc<Mutex<Vec<(PathBuf, [u8; 32])>>>`: aktives & versiegelte WALs bis SST-Flush.
- `manifest: Arc<Manifest>`: append-only unter `catalog_mutex`.
- `next_seq_no`, `last_committed_tx`, `last_applied_seq: Arc<AtomicU64>`: Sequenz & Sichtbarkeit (`fence::publish_visibility`).
- `tx_buffer: TxBuffer<(Vec<u8>, Vec<u8>)>` (**SOLL `S-04`:** `(Bytes, Bytes)`), `intent_locks: std::Mutex<HashMap<Vec<u8>, TxId>>` (Blatt-Lock).
- `erasure: Arc<StoreErasureKernel>` (bleibt als schlanker Löschkern, `E-34`).
- `lifetime: Arc<StoreLifetime>` & `closed: AtomicBool` (**SOLL `WP-L1`**).

### 3.2 Commit-Zustandsmaschine (`lsm/ops/write.rs`)
`Staged(tx_buffer)` → `InFlight` (`InFlightGuard`) → `Locked` (`commit_mutex`) → `Validated` (ReadSet + `SsiValidator::validate`) → `Prepared` (`Wal::prepare_batch`) → `Appended` (Single oder Group-Leader → Flusher `write` + `fsync`) → `Applied` (`apply_mem_updates`) → `Visible` (`advance_visibility`) → `Notified` (Observer nur bei `has_observers()`).
- **Fehlerpfade:** SSI-Konflikt → Intent-Cleanup + Fehler; Append-Fehler → `rollback_hmac` (falls aktiv) + je `WalError` Truncate (`TornWrite`) oder irreversibles `Poisoned` / `DurabilityOutcomeUnknown`. `LeaderCancelGuard::drop` synchronisiert unter `parking_lot::Mutex` (`S-03`).

### 3.3 Flush-/Rotations-Zustandsmaschine (`lsm/ops/compaction.rs`)
`flush_mutex` → `state.read` (leer ⇒ return) → neues WAL öffnen → `commit_mutex` + `state.write` (MemTable → `immutable_memtables`, WAL tauschen, `pending_sealed_wals.push`) → SSTable schreiben & `fsync` (Locks frei) → `catalog_mutex` (`manifest.append_batch` → `state.write` + `sstables.write`: Immutables entfernen, `advance_visibility`, `sstables.push` + sortieren) → versiegelte WALs löschen.

### 3.4 Open-/Recovery-Reihenfolge (`lsm/recovery.rs`)
`DirLock` (`contextra_sys::DirLock` via `File::try_lock`) → WAL-Listing → Manifest-Replay/Open-Heal → unmanifestierte SSTables (`RecoveryPolicy`) → WAL-Replay (CRC-32 / opt. HMAC) → MemTable-Rebuild → `rollback_to_tx_locked` → Hintergrundtasks (`StoreSpawner`). *(Mit `WP-E0` entfällt `StoreErasureKernel::open_early` inkl. 8-MiB-Boot-Journal.)*

## 4. Concurrency-, Lock- & Durability-Modell
### 4.1 Lock-Register (SSoT: `src/lsm/lock_order.rs`)
| Rang | Konstante | Primitiv | Feld | Hinweis |
|---|---|---|---|---|
| 190 | `RANK_FLUSH_MUTEX` | `tokio::Mutex` | `flush_mutex` | Vor `commit_mutex` (`S-03`, `compaction.rs`) |
| 200 | `RANK_COMMIT_MUTEX` | `tokio::Mutex` | `commit_mutex` | Hält über `fsync` (`D-26` Option B) |
| 250 | `RANK_PENDING_COMMIT_QUEUE` | `tokio::Mutex` | `pending_commit_queue` | Gruppen-Commit-Queue |
| 350 | `RANK_CATALOG_MUTEX` | `tokio::Mutex` | `catalog_mutex` | Manifest + SSTables-Swap |
| 400 | `RANK_STATE_RWLOCK` | `tokio::RwLock` | `state` | MemTable + Immutables |
| 420 | `RANK_PENDING_SEALED_WALS` | `tokio::Mutex` | `pending_sealed_wals` | Nach `state` in Rotation |
| 450 | `RANK_WAL_HANDLE` | `tokio::RwLock` | `wal` | Aktives WAL |
| 500 | `RANK_WAL_TRUNCATE` | `tokio::Mutex` | `Wal::truncate_lock` | Open-Heal / Rollback |
| 600 | `RANK_SSTABLES_RWLOCK` | `tokio::RwLock` | `sstables` | Reads klonen `Vec` und geben Lock vor I/O frei (`WP-R1`) |
| 700 | `RANK_MEMTABLE_SHARDS` | `parking_lot::RwLock` | `MemTable::shards` | Blatt, nie `.await` |
| 800 | `RANK_MANIFEST_MUTEX` | `tokio::Mutex` | `Manifest::file` | Append-only |
| 900 | `RANK_OBSERVER_REGISTRY` | `parking_lot::RwLock` | `ObserverRegistry` | Blatt |
| 950 | `RANK_BLOCK_CACHE` | `parking_lot::RwLock` | `BlockCache` | Blatt |
| 990 | `RANK_DOCUMENT_INTENT` | `std::Mutex` | `intent_locks` | Blatt, nicht-wartend (`S-03`) |

**Regeln:** Strikt aufsteigende Akquisition (geprüft unter `debug_assertions` in `WP-X1`); kein Blatt-Guard über `.await`; `flush()` nie unter `commit_mutex`; `SsiValidator::validate` darf keine Store-Locks nehmen.

### 4.2 Durability- & `fsync`-Barrieren (`R-4`)
- **Durable-Write-Protokoll:** Temp-Datei `.{ziel}.{pid}.{zähler}.tmp` (`AtomicU64`, `create_new`) → `write_all` → `sync_all` → `rename` → `sync_dir`. Nach fehlgeschlagenem `fsync` ist der Handle irreversibel `Poisoned`.
- **WAL:** Frame (CRC-32 IEEE Default; HMAC-SHA256 optional) → Flusher → `write` → `fsync` → Ack.
- **SSTable:** Schreiben → `fsync` Datei → Manifest-Eintrag (`fsync`) → `sync_parent_dir`.

## 5. Interne Schnittstellen-Tabelle
| Komponente | Datei | Signatur (Auszug) | Invarianten | Aufrufer im Crate |
|---|---|---|---|---|
| Commit | `lsm/ops/write.rs` | `pub(super) async fn commit(&LsmStorage, TxId) -> Result<()>` | `InFlightGuard` vor `commit_mutex`; Intent-Cleanup | `lsm/ops.rs` |
| Group-Commit | `lsm/group_commit.rs` | `execute_group_commit_append(..)`, `PendingCommitQueue` | Batch ≤ 1000; Cancel-Safe | `lsm/ops/write.rs` |
| Sichtbarkeit | `lsm/commit.rs`, `lsm/fence.rs` | `advance_visibility`, `publish_visibility`, `load_snapshot_tx` | Monoton; erst nach WAL-`fsync` + Apply | Commit, Flush, Rollback |
| WAL-Flusher | `wal/flusher.rs` | `WalCommand`, `WalFlusherConfig` | Bounded Channel (1024); Poison-Drain behält Control-Cmds (`S-03`) | `wal/mod.rs` |
| WAL-Replay | `wal/replay.rs` | `replay`, `replay_mmap*`, `scan_entries_mmap` | CRC-32 / opt. HMAC; Torn-Tail-Cut | `lsm/recovery.rs` |
| Flush | `lsm/ops/compaction.rs` | `pub(super) async fn flush(&LsmStorage) -> Result<()>` | Nie unter `commit_mutex` | `ops.rs`, `close`, Loop |
| Scan/Merge | `lsm/scan.rs`, `lsm/ops/read.rs` | `collect_visible_entries`, `scan_bytes` | Locks vor SST-I/O frei; `Seek` + Pushdown | `lsm/ops.rs` |
| SSTable | `sstable/{builder,reader,reader_ext}.rs` | `SstableBuilder`, `SstableReader::{open_with_vfs, get_at, seek_start_block, stream}` | V4-Format; Block-CRC | Flush, Compaction, Scan |
| Manifest | `manifest/core.rs` | `Manifest::{open, append, append_batch, load}` | `fsync` je Eintrag; `CMAN` v2 | Flush, Compaction, Recovery |
| Compaction | `compaction/engine.rs` | `CompactionEngine::{maybe_compact_with_cancel, compact_range}` | Retention über `SnapshotRegistry`-Floor; Tombstone-Purge | Flush, Loop |
| I/O-Seam | `io_seam.rs` | `StoreIo`, `RealFs: Vfs`, `temp_path_for` | Einzige Produktionsstelle für FS-Calls | wal, manifest, sstable, compaction |
| Tenant | `tenant_codec.rs` | `TenantKeyCodec`, `TenantScopedStorage<S>` | Präfix `t:<tenant>:` | Engine (extern) |
| Dekodier-Helfer | `util.rs` | `pub(crate) fn {slice_at, array_at::<N>, le_u{16,32,64}_at, usize_from_u64}(..) -> Result<_>`, `hash_index(u64, usize) -> usize`, `saturating_f64_to_{u64,usize}`, `saturating_u128_to_u64` | Kein Panic/Wrap auf persistierten Daten (`DEC-45`) | sstable, wal, memtable, compaction, io_budget, erasure |
| Journal-Replay `Sealed` | `erasure/mod.rs` | `apply_record_to_jobs` | Bei gesetztem `purged`-Bit wird `layer_remaining = 0` für alle `expected_layers` rekonstruiert (exakt ableitbar, da `seal()` `purged` nur bei vollständigen Null-Zeugen setzt); sonst leer ⇒ `complete()` fail-closed. Kein Formatwechsel (`DEC-46`). | `erasure/mod.rs` |
| Erase-Compaction-Tick | `erasure/purge_lsm.rs` | `erase_compact_tick(&StoreDeps, CompactTickJob<'_>, &PurgeCx, &PendingDelete, &Mutex<KernelState>)` | Wiederaufnehmbar per `Cursor`; Parameterbündel `CompactTickJob` | `erasure/mod.rs` |
