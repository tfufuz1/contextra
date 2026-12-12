# API.md — `contextra-store` (externe Crate-Grenze)

> **Rang 6 (`D-106`, `D-119`):** Diese Datei ist beschreibend und wird bei Bedarf neu erzeugt. Bei Widerspruch gelten `docs/SPEC.md`, das Register, `capabilities.toml` und die `PLAN.md` dieses Crates. Hinweise auf frühere Steuerdateien (`TASKS.md`, `AGENTS.md`) unten sind veraltet.

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> Stand: 2026-12-01 · Normative Basis: `docs/SPEC.md` (MSA v3.2, HEAD `7e17f1b58`).
> Legende: **IST** = im Code am HEAD beobachtet · **SOLL** = Zielzustand laut `docs/SPEC.md` (§5, §6 `S-01..S-07`, `D-27..D-36`, `E-34`) und `SPEC.md` (`DEC-xx`).
> Fakten zur externen Schnittstelle leben hier; interne Architektur/Invarianten in `SPEC.md`; Arbeitspakete in `PLAN.md`; Live-Status in `STATUS.md`.

## 1. Verantwortung & Non-Goals
- **Verantwortung:** Persistenter LSM-KV-Store (WAL → MemTable → SSTable V4 → Manifest v2 → Compaction) mit Snapshot-Isolation/SSI über das eigene Modul `txn` (früher `contextra-mvcc`, `D-77`), Implementierung von `contextra_ports::StorageEngine` (`src/lsm/ops.rs`), mandantenfähigem Präfix-Wrapper (`TenantScopedStorage`, `src/tenant_codec.rs`) sowie schlankem `StoreErasureKernel` (`src/erasure/{mod,journal,gate,filter,pending,purge_lsm}.rs` — `E-34`).
- **Löschmodell (MSA v3.2 §5 / `D-34` Rev. 6):** Tombstones (`delete`) + `StoreErasureKernel` (G1 `StoreGate` mit ~1 ns Fast-Path + G3 `MemTable::retain`/1:1-SSTable-Rewrite/`erase_wal_cut`/`PendingDelete`) + `compact()`. Entfernt werden in `F1.2` (`WP-E0`) nur `erasure/ledger.rs` (`StoreLedger`), `lsm/fence.rs` (`FlushPurgeFence`) und `src/scanner/`; behoben werden `KernelStoreScanner` (`K-51`), die 8-MiB-Boot-Reserve (lazy/≤ 64 KiB) und dynamische `expected_layers`.
- **Non-Goals:** Keine Vektor-/Text-/Graph-Indizes; keine Behörden-Löschzertifikate/Audit-Ledger/MediaScrub (`D-34` Rev. 6); kein HTTP/Netzwerk; kein `unsafe` (`#![forbid(unsafe_code)]`).

## 2. Konsumenten (Workspace)
| Crate | Dep-Art | Genutzte Symbole (Pfad) |
|---|---|---|
| `contextra-engine` | `[dependencies]` | `LsmStorage` (`src/lib.rs`, `backends.rs`, `contextra_impl/*.rs`, `collection/mod.rs`), `LsmConfig` (`contextra_impl/lifecycle.rs`), `lsm::DurabilityMode`, `SystemPressure`/`PressureLevel` (`collection/mod.rs`, `collection/crud/internal.rs`), `tenant_codec::TenantScopedStorage` (`contextra_impl/collections.rs`, `lib.rs`), `LsmStorage::snapshot_registry` (`erasure/mod.rs` — entfällt mit `D-34`), `pressure_receiver`, `set_metrics_sink`, `get_tracked`, `get_at_seq_tracked`, `close`, `shutdown`, `wait_shutdown`, `pin_checkpoint`, `put_if_absent`, `scan_bounded`, `scan_bytes` (SOLL) |
| `contextra-db` | `[dependencies]` (IST) | `LsmConfig`, `LsmStorage`, `PressureLevel`, `SystemPressure`, `CompactionConfig` — **SOLL (`D-28`, `F0.2/F0.4`):** `contextra-db` wird aufgelöst |
| `contextra-bench` | `[dependencies]` | `LsmConfig`, `LsmStorage` (`benches/competitive_kv.rs`) |

## 3. Public Surface
Tier-Modell: **A** = Produktionskonsumenten (eingefroren, Änderungen erfordern Upstream-Sync); **B** = Test-/Tooling-/Feature-Oberfläche (`#[doc(hidden)]` / Feature-Gated); **C** = intern/Kandidat für Demotion auf `pub(crate)` (`DEC-03`).

### 3.1 `LsmStorage` — `src/lsm/engine.rs` (Tier A)
Re-Export: `contextra_store::LsmStorage`, `contextra_store::lsm::LsmStorage`.
Thread-Safety: `Send + Sync + 'static` (`Arc<LsmStorage>`). `Drop` ruft aktuell nur `cancel_token.cancel()` auf (**SOLL `WP-L1` / `DEC-25`:** `StoreLifetime` hält `DirLock` bis zum Ende aller getrackten Tasks; `close()` ist zweiphasig und setzt `closed: AtomicBool` fail-closed für Schreib-APIs).

| Signatur | Vor-/Nachbedingung, Fehler & Concurrency | Tier |
|---|---|---|
| `async fn open(config: LsmConfig) -> Result<Self>` / `new(config: LsmConfig) -> Result<Self>` | Öffnet/heilt WAL-Tail (Open-Heal), spielt Manifest v2 + WAL ab. Hält exklusiven `DirLock` (**SOLL `S-02` / `D-27`:** echter OS-Lock via `contextra_sys::DirLock` / `File::try_lock()`). Fehler: `Storage`, `WalCorruption`, `Io`, `DurabilityConfig` | A |
| `async fn open_with_merge_operator(config, Arc<dyn MergeOperator>)` / `new_with_merge_operator(..)` / `*_with_recovery_policy(.., RecoveryPolicy)` | `RecoveryPolicy::{Quarantine(Default), Fail, Adopt}` für unmanifestierte SSTables | B |
| `async fn close(&self) -> Result<()>` | **IST (`WP-L1`, `DEC-47`):** setzt `closed`, wartet In-Flight-Commits ab, fährt Tasks herunter, flusht; idempotent. Vergiftetes WAL ⇒ `Err` ohne Flush (fail-closed). Danach lehnen Schreib-APIs mit `lsm::STORE_CLOSED_MSG` ab; `is_closed()` meldet den Zustand. `DirLock` fällt, wenn Store und interne Tasks beendet sind | A |
| `fn shutdown(&self)` · `async fn wait_shutdown(&self)` | Kooperativer Task-Shutdown über `CancellationToken` + `TaskTracker` | A |
| `fn pressure_receiver(&self) -> watch::Receiver<SystemPressure>` | Lock-freier Klon des `watch::Receiver` | A |
| `async fn scan_bytes(&self, start: Bound<&[u8]>, end: Bound<&[u8]>, limit: Option<usize>) -> Result<Vec<(Bytes, Bytes)>>` | Zero-Copy-Bereichsscan (`WP-R1`); gibt Leselocks vor SST-I/O frei und nutzt `SstableReader::seek_start_block` | A |
| `async fn get_tracked(&self, TxId, &[u8])` · `get_at_seq_tracked(..)` · `scan_prefix_tracked(..)` | SSI-Read-Tracking; **SOLL (`S-05`, `F3.5`):** `scan_prefix_tracked` ruft `ReadSet::record_prefix` auf | A |
| `fn set_metrics_sink(&self, Arc<dyn MetricsSink>)` · `metrics_sink()` · `with_metrics_sink()` · `set_clock()` · `clock()` · `with_clock()` | `parking_lot::RwLock`-Swap ohne `.await` | A (`set_metrics_sink`), B |
| `fn register_observer` / `deregister_observer` / `set_max_observer_latency` / `max_observer_latency` / `has_observers` | Nicht-blockierende Post-Commit-Observer mit Circuit-Breaker (`DEFAULT_MAX_OBSERVER_LATENCY = 1 ms`) | B |
| `fn last_applied_seq(&self) -> u64` · `fn health(&self) -> StorageHealth` · `fn request_flush(&self)` | `StorageHealth::{Healthy, FlushFailing, JournalPoisoned, DiskFull}`; bei mehreren Ursachen gewinnt `JournalPoisoned` vor `DiskFull` vor `FlushFailing` (`SB-34`) | B |
| `pub snapshot_registry: Arc<SnapshotRegistry>` | **IST** `pub`-Feld; **SOLL (`DEC-20`):** Accessor `snapshot_registry(&self) -> &Arc<SnapshotRegistry>`, danach Feld `pub(crate)` | A |
| `pub ssi_validator: Arc<dyn SsiValidator + Send + Sync>` | **IST** `pub`-Feld; **SOLL:** `pub(crate)` (Setter `set_ssi_validator`/`with_ssi_validator` nutzen) | C |
| `fn erasure_kernel(&self)` · `erasure_pending_delete_notify()` · `erasure_boot_report()` | **SOLL (`D-34` Rev. 6 / `E-34`):** Bleibt für `contextra-engine` erhalten (26/26 Store-Tests grün) | A |
| `async fn force_flush(&self)` · `maybe_compact(&self)` · `rollback_to_tx(&self, TxId)` · `data_path()` · `vfs()` · `faults()` | Diagnose / Wartung / Test | B |
| `fn next_seq_no_for_test` · `sstables_for_test` · `block_cache_for_test` · `budget_for_test` · `manifest_for_test` · `maybe_compact_for_test` | Test-Hooks (`#[cfg(any(test, feature = "test-hooks"))]`) | B |
| `point_lookup_metrics` · `cleanup_intent_locks_where` · `clear_intent_locks_*` | **IST** ungated `pub`; **SOLL:** `pub(crate)` (`DEC-03`) | C |

**`impl StorageEngine for LsmStorage` (`src/lsm/ops.rs`):**
- Gepuffert pro `TxId` (`TxBuffer`) bis `commit(tx)`; `commit` ist die einzige Durability-Barriere.
- Limits: Key `1..=MAX_KEY_SIZE` (65 535 B), Value `<= MAX_VALUE_SIZE` (15 MiB), WAL-Frame je Commit `<= 64 MiB` (Verstoß: `Rejected(InvalidInput)`, `SB-31`). Ist das Schreibbudget voll, wartet ein Commit bis 2 s, dann `Overloaded`; passt er nie hinein, `InvalidInput` (`SB-32`), `delete_many <= MAX_BATCH_SIZE` (10 000).
- `put_if_absent`: nicht-blockierend, `Ok(false)` bei gestagetem Key oder fremdem Intent-Lock.
- Backpressure: ≥ 95 % Speicherbudget → `ContextraError::MemoryBudgetExceeded` / `Storage`.
- **Durability (`contextra_types::DurabilityMode`, re-exportiert als `lsm::DurabilityMode`; `D-31`):**
  - `Synced` (Default): `fsync` je Batch vor der Bestätigung.
  - `Buffered`: kein `fsync` je Commit; stromausfallsicher erst nach `flush()`/`close()`. Nach Stromausfall kann die Gap-Regel ein unvollständiges Segment als Korruption melden (Open schlägt fehl).
  - `MemoryOnly`: Commits berühren das WAL nicht (die leere Datei wird weiterhin angelegt).
  - Die früheren Varianten `Full`/`WalNoHmac` und `validate_durability` sind entfallen (Breaking Change).
- **WAL-Format:** ohne Verschlüsselung `MFW4` (CRC-32, **keine** Manipulationserkennung, Kürzung an Frame-Grenzen unerkennbar), mit Verschlüsselung `MFW3`. Bestehende Segmente behalten ihr Format bis zur Rotation; `MFW4` in einem verschlüsselten Store wird abgelehnt. Ältere Binaries können `MFW4` nicht lesen.
- **Gap-Regel (`D-56`, `MFW4`):** ungültiger Frame ohne gültigen Nachfolger = abgerissenes Ende (gekürzt), sonst `WalCorruption`.
- **Rollback:** Scheitert `rollback_to_tx` oder wird er abgebrochen, lehnt die Instanz Schreiben, `flush` und `close` ab, bis neu geöffnet wurde (der Neustart holt ihn nach).
- **Crash- & Fehler-Garantie:** Nach `Ok` von `commit` (`Synced`) ist der Commit nach Neustart sichtbar. Nach fehlgeschlagenem `fsync` ist der Handle irreversibel vergiftet (`Poisoned`, `R-4`).
- **SOLL (`S-05`, `F3.5`):** `StorageEngine::scan` / `scan_prefix` auf `(Bytes, Bytes)` umstellen + Limit-Pushdown + aktiver `check_accumulator`-Guard.

### 3.2 `LsmConfig`, `DurabilityMode`, `RecoveryPolicy` — `src/lsm/config.rs` (Tier A/B)
`LsmConfig` (`Clone, Serialize, Deserialize`, `#[serde(default)]`; `encryption_passphrase` wird nie serialisiert):
- `path: PathBuf` (`"contextra_data"`), `memtable_size_limit: usize` (64 MiB), `max_ram_mb: u64` (2048), `tx_timeout: Duration` (60 s), `compaction: CompactionConfig`, `encryption_passphrase: Option<String>`, `group_commit_window_micros: u64` (500), `wal_flusher_window_micros: Option<u64>` (`Some(0)`), `block_cache_shards: usize` (64), `durability_mode: DurabilityMode` (`Synced`), `ssi_max_tracked_keys: usize` (1 000 000), `env: StoreEnv` (`#[serde(skip)]`), `dir_lock_wait: Duration` (2 s; gebundenes Warten auf die Verzeichnissperre, `ZERO` = ein Versuch).

### 3.3 Weitere Tier-A-Exporte
| Pfad | Signatur / Inhalt | Vertrag |
|---|---|---|
| `src/system_pressure.rs` | `PressureLevel::{Normal, Elevated, Critical}`, `SystemPressure`, `SystemPressureMonitor`, Schwellenwerte (`WAL_QUEUE_*`, `SCHEDULER_QUEUE_*`, `BLOCKING_UTIL_*`) | `watch`-Publikation; `f32 ∈ [0, 1]` |
| `src/tenant_codec.rs` | `TenantKeyCodec` (`t:<tenant>:…`), `StorageEngineHandle`, `TenantScopedStorage<S>` (`impl StorageEngine`) | Strikte Tenant-Präfix-Isolation für alle Zugriffe über den Wrapper |
| `src/compaction/**` | `CompactionConfig`, `CompactionEngine`, `MergeOperator`, `AdaptiveCompactionPlanner`, `CostBasedAdaptivePlanner`, `WorkloadMetrics*`, `CompactionStrategy`, `TtlMetadata` | `MergeOperator: Send + Sync` (fail-safe) |

### 3.4 Tier B/C-Module (Auszug)
- `wal/**`: `Wal`, `WalConfig`, `WalEntry`, `WalOp`, `WalFaults` (nur `fault-injection`), `KeyManager`-Re-Export, `MAX_WAL_ENTRY_SIZE = 64 MiB`, `WAL_V3_HEADER = b"MFW3"`, `WAL_V2_HEADER = b"MFW2"`.
- `fault-injection` zusätzlich: `WalFaults::block_next_sync(Latch)` (Haltepunkt zwischen `write` und `fsync`).
- `memtable.rs`: `MemTable`, `is_tombstone`, `is_valid_range_bounds`, `MEMTABLE_SCAN_BATCH = 256`, `MemTableVersion = (u64, Bytes, u64)`, `MemTable::{shard_for, next_batch}`, `TOMBSTONE_BIT = 1 << 63`. Entfernt mit `WP-M2` (DEC-48): `RESERVED_PREFIXES`, `is_in_hash_band`.
- `sstable/**`: `SstableReader`, `SstableBuilder`, `BlockBuilder`, `SstableMetadata`, `SstableStream`, `BloomFilter`, `BlockCache`, `SSTABLE_MAGIC_MFSX = 0x5853_464D`, `SSTABLE_MAGIC_LEGACY = 0x4D46_5354`.
- `manifest/**`: `Manifest`, `ManifestEntry`, `MANIFEST_HEADER_MAGIC = b"CMAN"`, `CURRENT_MANIFEST_VERSION = 2`, `LEGACY_MANIFEST_HEADER_MAGIC = b"MFMN"`.
- `io_seam.rs`, `fsync.rs`, `key_source.rs`: `RealFs`, `RealFsFile`, `StoreIo`, `KeyMaterialSource`, `OsKeyMaterialSource`, `StaticKeyMaterialSource`.
- `StoreEnv { io, clock, rng, free_space }`; `FreeSpaceProbe` = `dyn Fn(&Path) -> io::Result<u64>`, entscheidet über die Rückkehr aus `ReadOnlyDegraded` (`SB-33`).
- `io_seam` (WP-G1b, `DEC-26`): `temp_path_for(&Path) -> PathBuf` (Schema `.{ziel}.{pid}.{counter}.tmp`), `is_legacy_temp_name(&str) -> bool` (Alt-Schema `*.tmp.<pid>[.<c>]`, Recovery-Bereinigung), `COPY_CHUNK_BYTES: usize` (64 KiB); `StoreIo::copy_durable` streamt blockweise (`spawn_blocking`) und bereinigt die Temp-Datei bei Fehler vor `rename`; `RealFs::write_atomic` folgt `R-4`.
- `scanner/**`: `StoreInspector`, `*Scanner` (**SOLL (`D-34` Rev. 6 / `WP-E0`):** altes Duplikat entfernen; `KernelStoreScanner` auf `ResolvedScope` ist einzige Store-Scanner-Implementierung).
- `engine/memory_only.rs`: `InMemoryStorageEngine` (`feature = "memory-only-storage"`, Test-Double).
- `erasure/**`: `StoreErasureKernel`, `BootReport`, `StoreErasureConfig` (**SOLL (`D-34` Rev. 6 / `E-34`):** bleibt als schlanker Löschkern erhalten; nur `ledger.rs` entfällt).

### 3.5 Feature-Flags (`Cargo.toml [features]`)
| Feature | Zweck |
|---|---|
| `default = []` | Minimaler Produktionsbuild |
| `test-hooks` | Instanz-Test-Hooks (`*_for_test`, `queue_depth`, `flusher_parked`) |
| `fault-injection` | `WalFaults` für Crash-/Fault-Tests (darf nicht im Release-Default von `contextra` landen, §8.1) |
| `memory-only-storage` | `InMemoryStorageEngine` Test-Double |
| `block-cache-v2` | `QuickCacheBlockCacheBackend` (`dep:quick_cache`) |
| `docid-128` | `contextra-types/docid-128` |
| `encryption-at-rest` | Optionale Verschlüsselung / WAL-HMAC (`KeyManager`) |
| `legacy-wal-key` | Legacy-Integritätsschlüssel + Migration |

### Scan-, Lese- und Formatvertrag (`WP-P1r`, `WP-P2`, `WP-R2`)

- `StorageEngine::scan*` liefert `Vec<KvPair>` (`KvPair = (Bytes, Bytes)`), die `*_bounded`-Varianten zusätzlich `Option<Bytes>` als Cursor; `put_batch` nimmt `&[KvPair]`. Schlüssel und Werte können Ausschnitte eines SSTable-Blocks sein: Wer sie lange hält, kopiert sie (`Bytes::copy_from_slice`), sonst bleibt der Block bzw. die Abbildung belegt.
- Scans lesen faul; `limit` bricht den Merge ab. Mehr als `MAX_SCAN_MERGE_ACCUMULATOR` Treffer liefern `LimitExceeded` (gezählt werden Ergebnisse, nicht mehr Kandidaten samt Tombstones). Ein Scan-Cursor engt den Bereich nur ein.
- `scan_prefix_tracked` registriert zusätzlich den Präfix (`TxBuffer::register_prefix`): ein später eingefügter Schlüssel darunter ist ein SSI-Konflikt.
- `StorageEngine::multi_get_at`, `Vfs::open_sealed_source`, `SealedMap::{advise_random, advise_will_need}`, `SstableReader::is_memory_mapped`.
- SSTable V5 (`SSTABLE_FORMAT_CURRENT = 5`): V4-Footer plus `bloom_hash_id` (`BloomHash`: 0 = BLAKE3-Legacy, 1 = XXH3-128). V3/V4 bleiben lesbar; ältere Binärstände lesen V5 nicht. `bloom::hash_pair` ist entfallen (`BloomHash::pair`).

### Durable Checkpoint-Pins

`pin_checkpoint` / `unpin_checkpoint` sind ab `Ok` durabel (`PINS`, atomar geschrieben) und gelten über Neustarts. Jeder `pin` braucht genau ein `unpin`; Aufrufer pinnen nach dem Öffnen **nicht** erneut. Nach `close()` liefern beide einen Fehler. Eine beschädigte `PINS` verhindert das Öffnen. Mandantenlose Pins führen bei `erase` zu `OverlappingSnapshotPinned`, solange sie bestehen. Ältere Binärstände ignorieren die Datei und schützen die Historie nicht.

## 4. Importe (Externe Abhängigkeiten & Annahmen)
| Quelle | Importierte Symbole & Nutzung | Annahmen des Crates |
|---|---|---|
| `contextra-types` | `ContextraError`, `Result`, `TxId`, `Seq`, `TenantId`, `CollectionId`, `DocId`, `Timestamp`, `TOMBSTONE_BIT` | `TOMBSTONE_BIT == 1 << 63` (Compile-Assertion); `DocId` 64 Bit (128 Bit mit `docid-128`); **SOLL (`R-6`):** `ContextraError` ≤ 24 B mit typsicherem `Poisoned`/`DurabilityOutcomeUnknown` |
| `contextra-ports` | `StorageEngine`, `StorageStats`, `BoxFuture`, `Vfs`, `VfsFile`, `VfsOpenOptions`, `Clock`, `MetricsSink`, `IdGen`, `ResourceTracker`, `ResourceBudget` (`erasure::*`/`license::FeatureRing` entfallen mit `D-31`/`D-34`) | `Vfs` liefert atomare Rename-/Fsync-Semantik; `Clock` monoton; `StorageEngine::scan*` auf `(Bytes, Bytes)` (`KvPair`) |
| `contextra_store::txn` (eigenes Modul, früher `contextra-mvcc`, `D-77`) | `SnapshotRegistry`, `TxBuffer<(Vec<u8>, Vec<u8>)>`, `IndexOp`, `SsiValidator`, `SequenceLogSsiValidator`, `ReadSet` | `SnapshotRegistry` liefert aktive Floors für Compaction; `SsiValidator::validate` ist synchron, kurz und lock-frei gegenüber Store-Locks |
| `contextra-crypto` | `wal_crypto::{WalHmac, IntegrityVerifier, WalEntrySnapshot}`, `crypto::KeyManager` (`D-29`: verschlankte Crypto-Oberfläche) | `KeyManager` thread-safe (`Arc`); HMAC-SHA256 nur bei aktivierter Verschlüsselung (`S-04`) |
| `contextra-sys` | `available_space`, `set_restrictive_file_acl`, `mmap_readonly`; **SOLL (`D-27`, `F1.3`):** `DirLock` (`File::try_lock`), `write_atomic`, `sync_dir`, `PlatformCaps` | `mmap_readonly` unveränderlich während Replay; `DirLock` hält exklusiven OS-Lock bis Drop |
| Dritt-Crates | `tokio`, `tokio-util`, `parking_lot`, `bytes`, `blake3`, `crc32fast`, `ahash`, `lru`, `quick_cache` (opt.), `thiserror`, `serde`, `rand`, `tracing`, `loom` (`cfg(contextra_loom)`); **SOLL (`F1.1`):** ungenutzte `uuid` und `memmap2` aus `Cargo.toml` entfernen | `--locked` über `Cargo.lock` |

## 5. Stabilitäts- & Breaking-Change-Regeln
- **Breaking für Upstream-Crates (`contextra-engine`, `contextra-bench`):**
  1. Signaturen/Semantik von **Tier-A**-Symbolen (§3.1–§3.3) und `impl StorageEngine`.
  2. Persistenzformate (`DEC-04`): WAL `MFW3` (liest `MFW2`), SSTable V4 (`MFSX`, liest `MFST` / `<4`), Manifest v2 (`CMAN`, liest `MFMN`), Tenant-Präfix `t:<tenant>:`. Jede Formatänderung erfordert Migration, Fixture und Kompatibilitätstest (`AGENTS.md` Regel 3).
  3. Neue interne Abhängigkeiten erfordern im selben PR Updates in `capabilities.toml`, `docs/SPEC.md` §3.1 & Anhang A (`AGENTS.md` Regel 2).
- **Frei refaktorierbar:** Alle `pub(crate)`/`pub(super)`/privaten Items, Tier-C-Demotions, interne Lock-Implementierung (unter Einhaltung von `INV-LOCK-ORDER-1`) sowie interne Cache-Backends.
