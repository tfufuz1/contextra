# PLAN.md — `contextra-store` (Implementierungsspezifikation, Rev. 9)

> **Rev. 9 (2026-12-04):** Vollständige Überarbeitung. Ist-Stand gegen Code neu verifiziert (HEAD `218a3f80f` + uncommitteter Arbeitsbaum). Erledigte Pakete stehen nur noch als Statuszeile in §0; offene Pakete tragen Scope, Schritte, Akzeptanzkriterien und Gate. Neue Pakete `WP-S1`, `WP-S2`, `WP-N9`, `WP-Q1`, `WP-DOC1`, `WP-H1` schließen Lücken aus dem Ist-Abgleich.
> **Normen (Rang 1–2):** `docs/SPEC.md` (MSA v4.0, eingefroren) · `docs/ENTSCHEIDUNGEN.md` (Rev. 8, `D-01`…`D-64`, Erratum `E-46`). Bei Widerspruch gewinnt die höhere Rangzahl-niedrige Quelle; diese Datei ist Rang 5.
> **Ring / Klasse / Unsafe:** Ring 1 / Klasse B / `#![forbid(unsafe_code)]` (`capabilities.toml`, `Cargo.toml`, `src/lib.rs`).
> **Pakete & Phasen:** Die Paket-IDs `WP-xx` sind über `TASKS.md` den Phasen `F0`–`F4` zugeordnet. Die Zustandsführung für Pakete liegt in `TASKS.md`; diese Datei enthält die Spezifikation.
> **Gate-Befehl (Pflicht):** `./scripts/verify.sh -p contextra-store --fault --nextest`; nur Exit-Code `0` zählt. Zusätzlich `cargo clippy -p contextra-store --no-deps --all-targets -- -D warnings`.

---

## §0 Ist-Status (verifiziert 2026-12-04)

Jede Zeile wurde gegen den Code geprüft. „Beleg“ nennt die geprüfte Stelle.

| WP | Status | Beleg (Code) | Rest |
|---|---|---|---|
| `WP-G1` I/O-Seam, Deps-Cleanup | **ERLEDIGT** | `Cargo.toml`: kein `lru`, `quick_cache`, `uuid`, `memmap2`; `sstable/block_cache.rs:220` `pub type BlockCacheShard = SieveCacheBackend`; `io_seam/real_fs.rs` vorhanden; `temp_path_for` (`io_seam.rs:27`) | `wal/mod.rs:80-84` `secure_fs` re-exportiert `tokio::fs::*` → `WP-W1` |
| `WP-E0` Löschkern-Entschlackung | **ERLEDIGT** | `erasure/ledger.rs`, `lsm/fence.rs`, `src/scanner/` fehlen; `erasure/mod.rs:46` `DEFAULT_RESERVE_BYTES = 64 KiB` | — |
| `WP-L1` Lebensdauer & `DirLock` | **TEIL** | `lsm/lifetime.rs` (`TaskTracker`, `acquire_dir_lock`); `lsm/engine.rs:74` `closed: AtomicBool`; `contextra_sys::DirLock` in `contextra-sys/src/dirlock.rs:17`; `ContextraError::{Poisoned, DurabilityOutcomeUnknown, AlreadyLocked}` in `contextra-types/src/error.rs:404-423` | **2 produktive Ausnahmen** (Flusher-Actor `wal/flusher.rs:388`, Observer-Worker `lsm/observer.rs:134,213`), in `no_untracked_spawn` als `ALLOWED` gedeckelt → `WP-L1r` |
| `WP-M2` MemTable Hash-Sharding | **ERLEDIGT** | `memtable.rs:150` `XxHash3_64::oneshot`, `SHARD_COUNT = 16`; keine `HASH_BAND_*`-Symbole | `next_batch`-Cursor per Test belegen (Vorbedingung `WP-R2`) |
| `WP-M1` Zwei-Band-Sharding | **ÜBERHOLT** | durch `WP-M2` ersetzt | — |
| `WP-X1` Lock-Ordnung & Primitive | **TEIL** | `lsm/lock_order.rs:36-51` Ränge exakt `100…960` (Soll `R-5`); `src/sync.rs` entfernt; `Cargo.toml:33` `contextra-sync` | Loom-Modelle fehlen; `contextra_sync` wird nur in `erasure/gate.rs` genutzt → `WP-X1r` |
| `WP-T2` Cancel-Safety | **TEIL** | `lsm/ops/write.rs:860` `LeaderCancelGuard::drop` ohne `try_lock`; `pending_commit_queue` ist `parking_lot::Mutex` (`engine.rs:83`) | **`write.rs:903` ruft noch `forget_from`** → `WP-S1`; `stress__store` 3× offen |
| `WP-W1` WAL v4, Flusher, Modi | **TEIL** | `wal/v4.rs` (`MFW4`), `flusher.rs:204` `drain_ready`, `has_more_in_flight` ohne `guards_len == 0`-Ausnahme (`flusher.rs:439-445`), `flusher_last_hmac` entfernt, `lsm/config.rs:10` `pub use contextra_types::DurabilityMode`, `validate_against_features` entfernt | `WalOp`/`TxBuffer` weiter `Vec<u8>` (`wal/encode.rs:48-54`); kein Typ `WalError` (`wal/error.rs` hat anderen Aufbau); `tokio::fs` in `secure_fs` |
| `WP-F1` Golden-Fixtures | **laut `TASKS.md` ERLEDIGT** | `tests/core/format_golden_compat.rs` (per `TASKS.md`) | Verzeichnis `tests/fixtures/golden/` im Snapshot nicht bestätigt → `WP-Q1` prüft |
| `WP-P0` Panic-Ratchet | **ERLEDIGT** | `.panic-baseline.json` im Repo-Root; `tools/zero_panic_analyzer.py --crate contextra-store --json` → `findings_prod: []` | Analyzer zählt kein Slice-Indexing (deckt Clippy `indexing_slicing = deny`) |
| `WP-B1` Bench-Validität | **TEIL** | Setup außerhalb der Messung (`TASKS.md`) | 3 Läufe mit CV < 15 % offen → `WP-Q1` |
| `WP-P1` Hash-Umstellung | **TEIL** (Code erledigt) | MemTable XXH3; Bloom XXH3-128 mit `bloom_hash_id`, SSTable V5 (`sstable/bloom.rs` `BloomHash`), Golden `sst_mfsx_v5.sst` | `bloom_probe`: Fehltreffer 12 ns, **Treffer 81 ns (Ziel ≤ 15 ns offen)** |
| `WP-R1` Scan-Bausteine | **ERLEDIGT** | `sstable/cursor.rs` (ein Decoder), `lsm/merge.rs`; `collect_visible_entries` entfernt | — |
| `WP-R2` `StorageEngine` `(Bytes, Bytes)` | **TEIL** | `contextra-ports` `KvPair`; fauler k-Way-Merge mit `limit`-Pushdown; `register_prefix` (Phantomschutz); `tests/core/lazy_scan_merge.rs`; 13 Allokationen je 500er-Scan (vorher 1092) | **`range_scan` 1,64× `redb` (Ziel ≤ 1,5×)**; **`sstable_scan` (Stream) rund 50 % langsamer als HEAD `451136156`** |
| `WP-P2` Zero-Copy-Lesepfad | **TEIL** | `SealedMap`-Blöcke, kein `spawn_blocking`, `multi_get_at`; `tests/core/sealed_read_path.rs`; ungecacht 1,2 µs | **`multi_get_at` k=10: 6,6 µs (Ziel ≤ 6 µs offen)** |
| `WP-P3` Open-/Build-Latenz | **OFFEN** | Messwerte in §1 veraltet | → `WP-P3` |
| `WP-A1` Schichtung & API | **OFFEN (teilweise)** | `src/kv/mod.rs` und Sealer-Typen entfernt; `src/limits.rs`, `src/health.rs`, `layering_guard`, Demotionen fehlen | → `WP-A1` |
| `WP-D1` ENOSPC | **OFFEN (P2)** | `src/reserve.rs` fehlt | → `WP-D1` |
| `N9-STORE-1` verworfene Ergebnisse | **OFFEN** | `rg 'let _ ='` in `src/` (ohne `tests/`-Verzeichnisse): ≈ 80 Stellen (Grobzählung, inkl. Inline-Tests) | → `WP-N9` |

**Neu aus dem Ist-Abgleich (nicht in früheren Revisionen):** `WP-S1` (SSI-Logikfehler), `WP-S2` (Dateigrößen), `WP-N9` (Fehlerverschlucken), `WP-H1` (Hash-/Map-Determinismus), `WP-DOC1` (Dokumentreferenzen), `WP-Q1` (Messung & Ratchets).

---

## §1 Messlage

**Gültigkeit:** Die folgenden Messwerte stammen vom Basis-HEAD `b792f7f32` (`ext4`, `/dev/vda`, 2 vCPU). Sie sind **historisch**. Vor jeder Entscheidung auf ihnen wird im Paket `WP-Q1` neu gemessen. Die Ziele in §6 bleiben verbindlich.

| Messgröße | Basis `b792f7f32` | Ziel | Status |
|---|---|---|---|
| `sequential_write` vs. `redb` | 1,26× | ≤ 1,5× | erfüllt (alt) |
| `mixed_workload` vs. `redb` | 1,68× | ≤ 2,0× | erfüllt (alt) |
| `random_read` vs. `redb` | 0,81× | ≤ 1,0× | erfüllt (alt) |
| `range_scan` (500er) vs. `redb` | 3,15× | ≤ 1,5× | **offen** (`WP-R2`) |
| Punktzugriff ungecacht | 9,4 µs | ≤ 2 µs | **offen** (`WP-P2`) |
| `lsm_open_close` | 50,5 ms | ≤ 5 ms | **offen** (`WP-P3`) |
| `LSM_Concurrent_Commits` | 88 % Setup | 0 `SETUP_DOMINIERT` | Bench-Fix teilweise (`WP-B1`) |
| Einzel-Commit Heap | ≈ 45,7 Blöcke / 7,98 KB | Hotspots `BoxFuture` (2 232 B) und `IndexOp`-`Vec` ausbauen | **offen** (`WP-S1`/`WP-W1`) |
| 500er-Scan Heap | 1 089,8 Blöcke / 242 623 B (1 000 davon `to_vec()` in `read.rs:368`) | ≤ 100 Blöcke je Scan | **offen** (`WP-R2`) |

**Zusätzliche Messgrößen (neu, `WP-Q1`):** Zeilenabdeckung (Nachtrag: 72,5 %, nicht reproduziert), `stress__store`-Laufzeit und RSS, Anzahl `let _ =` nach `WP-N9`, Dateigrößen nach `WP-S2`.

**Erkenntnis:** Die Messwerte im alten PLAN §1 wurden auf `tmpfs` bzw. älteren HEADs erhoben (`D-03` widerlegt die `tmpfs`-Verhältnisse). Jede Zieldatei nennt künftig Dateisystem, HEAD und CV.

---

## §2 Befund-Matrix (nur offene und neue Befunde)

| ID | Ort (`Datei:Zeile`, verifiziert) | Befund | Korrektur | Prio | WP |
|---|---|---|---|---|---|
| **S-12** | `lsm/ops/write.rs:903` | Abbruch-Pfad rief `forget_from(first_seq)`, also alles ab dem ersten Seq. **Korrektur 2026-12-04:** Unter `commit_mutex` (Zeilen 935–1174) kann kein fremder höherer Batch zwischen Registrierung und Abbruch committen; der Fehler ist im heutigen Lock-Modell **nicht erreichbar**. Befund ist eine Härtung, keine Korrektur: die Invariante hing an der Lock-Disziplin statt am eigenen Batch. | `forget_range(first, last)` über den gemerkten Bereich des eigenen Batches (umgesetzt) | **P2** (Härtung) | `WP-S1` |
| **S-13** | `lsm/ops/write.rs:1070-1084` | `all_wal_entries.clone()` läuft im Standardpfad; Observer-Klon ist nicht erkennbar bedingt. | Klon nur bei `has_observers()` | **P1** | `WP-W1` |
| **S-14** | `wal/flusher.rs:388` (Flusher-Actor, nur `keep_alive`), `lsm/observer.rs:134,213` (Worker-Thread, öffentlicher `AsyncObserverAdapter` mit zurückgegebenem `JoinHandle`) | **Korrektur 2026-12-04:** Die frühere Angabe „7 untracked Stellen“ zählte Testcode mit. Produktiv verbleiben 2 Ausnahmen, die in `tests/core/no_untracked_spawn.rs` (`ALLOWED`) erfasst sind und per Test gedeckelt werden. Der Guard-Test ist grün. | Ausnahmen-Liste auf 0 senken: Flusher-Join über `StoreSpawner` (abhängig von `WP-W1`), Observer-Worker über Tracker; `ALLOWED` ist ein Ratchet | **P1** | `WP-L1r` |
| **S-15** | `src/erasure/{journal.rs (1888 Z.), mod.rs (1731 Z.)}`, `wal/mod.rs (1273)`, `lsm/ops/write.rs (1212)`, `wal/io.rs (1201)`, `sstable/reader.rs (1192)`, `memtable.rs (1152)` | Produktionsdateien mit > 1000 Zeilen mischen Zustandsmaschine, I/O und Format. | Aufteilung nach Verantwortung, verhaltensgleich | **P2** | `WP-S2` |
| **S-16** | ≈ 80 × `let _ =` außerhalb `tests/` (Grobzählung) | Verworfene `Result`s im Durability-Kern ohne Begründung; `sender.send(...)` z. B. in `write.rs` | `let_underscore_must_use` als `deny`; Begründung je Stelle | **P1** | `WP-N9` |
| **S-17** | `erasure/gate.rs:5,34,79-87`, `sstable/block_cache.rs:28,41,53` | `ahash::AHashMap` mit fixem `RandomState`-Seed. Nicht persistent, aber `R-3` verlangt deterministische Kataloge; iterierte Maps dürfen keine Entscheidung beeinflussen. | Nachweis je Stelle: keine Iteration in Entscheidungspfaden; Typ zentral als `FixedHashMap` | **P2** | `WP-H1` |
| **S-18** | `wal/mod.rs:80-84` `secure_fs` → `tokio::fs::*` | Umgehung des `Vfs`-Ports für ACL/`hard_link`; Verstoß gegen `R-4` (`no_direct_fs_in_production` deckt das nicht ab). | Migration auf `StoreIo`-Erweiterung oder dokumentierte, getestete Ausnahme | **P1** | `WP-W1` |
| **S-19** | `wal/encode.rs:48-54`, `wal/encode.rs` `WalOp::Put` | `key: Vec<u8>`, `value: Vec<u8>` im WAL-Datentyp; Zero-Copy-Ziel (`S-04`) nicht erreicht. | `Bytes` (Zero-Copy aus `TxBuffer`) | **P1** | `WP-W1` |
| **S-20** | `crate` Dokumente | `AGENTS.md` referenziert `SPEC.md` (Crate), `STATUS.md` — beide fehlen. `AGENTS.md` nennt MSA v3.2, `docs/SPEC.md` ist MSA v4.0. | Referenzen auf `docs/SPEC.md` + `TASKS.md`/`PROGRESS.log` umstellen | **P2** | `WP-DOC1` |
| **S-21** | `lsm/ops/read.rs:368`, `ports/storage.rs:242` | Scans liefern `Vec<(Vec<u8>, Vec<u8>)>`, 1 000 `to_vec()` je 500er-Scan. | `KvPair = (Bytes, Bytes)` | **P1** | `WP-R2` |
| **S-22** | `sstable/bloom.rs:102` | BLAKE3 je Bloom-Probe (kryptographischer Hash im Hot Path, `D-41`). | XXH3-128, Footer-Byte `bloom_hash_id` (V5) | **P1** | `WP-P1r` |
| **S-23** | `sstable/reader.rs:308,326,493,557,771` | `spawn_blocking`-Hop je Open/Blockread trotz versiegelter Dateien (`E-43`). | `SealedMap`, synchroner Zugriff | **P1** | `WP-P2` |
| **S-24** | `lsm/ops/write.rs:1054` ff. (Commit-Pfad) | `BoxFuture`-Allokation je Commit (2 232 B) | Typisierte Future / `impl Future` im Hot Path | **P2** | `WP-S1` |

Erledigte Befunde (`S-00a`, `S-00b`, `S-01`, `S-02` teilweise, `S-03a`, `S-03b`, `S-03c` außer `S-12`, `S-07`, `S-06` außer `S-18`, `S-08`, `S-04` außer `S-19`/`S-13`) gelten als geschlossen; Nachweis ist §0.

---

## §3 Architekturvertrag

### 3.1 Engineering-Regeln im Store (`docs/SPEC.md` §4 `R-1`…`R-9`)

- **`R-1` Zero-Panic & Lints.** `[workspace.lints]` verbietet `unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented`, `unreachable`, `indexing_slicing`, `await_holding_lock`. Produktionscode nutzt typisierte `Result`s. **Entscheidung:** `let_underscore_must_use = "deny"` kommt mit `WP-N9` dazu.
- **`R-2` Unsafe-Insel.** `#![forbid(unsafe_code)]`. `mmap`, OS-Locks, FD-Limits liegen in `contextra-sys`.
- **`R-3` Determinismus (P28).** Zeit über `Arc<dyn contextra_ports::Clock>`, Zufall über `Rng`. Persistente und entscheidungsrelevante Kataloge: `BTreeMap`/`BTreeSet`. Nicht-persistente Hash-Maps sind nur mit dokumentiertem Nachweis erlaubt (`WP-H1`).
- **`R-4` OS-Primitive und Schreibpfad.**
  - Das Lock-File ist `contextra_sys::DirLock` auf `<data>/.dirlock`. Es wird **nie** bei `Drop` gelöscht (Race mit neuen Prozessen). Eine Alt-Datei `LOCK` wird nur gelesen, nie geschrieben.
  - Atomarer Ersatz: `.{ziel}.{pid}.{counter}.tmp` mit `create_new(true)` → `write_all` → `sync_all` → `rename` → `sync_dir` (`io_seam::temp_path_for`).
  - **`INV-FSYNC-1`:** Nach einem fehlgeschlagenen `sync_all`/`sync_data`/`sync_dir` ist das Handle irreversibel `Poisoned`. Kein zweiter `fsync` auf demselben Handle. Ursache-Mapping: `PoisonCause::FsyncFailed` → `ContextraError::DurabilityOutcomeUnknown`.
- **`R-5` Lock-Hierarchie (`INV-LOCK-ORDER-1`, SSoT `src/lsm/lock_order.rs`).** Strikt aufsteigend; Nachweis Ranggleichheit Code ↔ Spec ist erbracht (§0).

  | Rang | Konstante | Primitiv | Ressource | Regel |
  |---|---|---|---|---|
  | 100 | `RANK_FLUSH_MUTEX` | `tokio::sync::Mutex` | `flush_mutex` | nie unter `commit_mutex` |
  | 150 | `RANK_ERASURE_KERNEL` | `tokio::sync::Mutex` | `StoreErasureKernel::state` | `publish_gate`: 150 → 200 → 960 |
  | 200 | `RANK_COMMIT_MUTEX` | `tokio::sync::Mutex` | `commit_mutex` | hält über WAL-Append + `fsync` (`D-26` Option B) |
  | 250 | `RANK_PENDING_COMMIT_QUEUE` | `parking_lot::Mutex` | `pending_commit_queue` | synchron, auch in `Drop`; nie über `.await` |
  | 350 | `RANK_CATALOG_MUTEX` | `tokio::sync::Mutex` | `catalog_mutex` | Manifest-Append + SSTable-Swap |
  | 400 | `RANK_STATE_RWLOCK` | `tokio::sync::RwLock` | `state` | Read vor SST-I/O frei |
  | 450 | `RANK_WAL_PTR_RWLOCK` | `tokio::sync::RwLock` | `wal` | aktives WAL-Handle |
  | 500 | `RANK_WAL_TRUNCATE` | `tokio::sync::Mutex` | `Wal::truncate_lock` | `TruncateGuard`; Multi-WAL nach `Arc`-Adresse |
  | 550 | `RANK_WAL_HMAC` | `parking_lot::Mutex` | `Wal::last_hmac` | nur `MFW3`; nie über `.await` |
  | 600 | `RANK_SSTABLES_RWLOCK` | `tokio::sync::RwLock` | `sstables` | Haltedauer < 100 µs; nie über Disk-I/O |
  | 700 | `RANK_MEMTABLE_SHARDS` | `parking_lot::RwLock` | `shards[0..16]` | Blatt |
  | 800 | `RANK_MANIFEST_MUTEX` | `tokio::sync::Mutex` | `Manifest::operation_lock` | Append-only |
  | 850 | `RANK_DOCUMENT_INTENT` | `parking_lot::Mutex` | `intent_locks` | Blatt |
  | 900 | `RANK_OBSERVER_REGISTRY` | `parking_lot::RwLock` | `observers` | Blatt |
  | 950 | `RANK_BLOCK_CACHE` | `parking_lot::RwLock` | `SieveCacheBackend::state` | Blatt |
  | 960 | `RANK_ERASURE_GATE` | `parking_lot::RwLock` | `StoreGate::snap` | Blatt; nie über `.await` |

- **`R-6` Fehler.** `ContextraError` ≤ 24 B. `Poisoned`, `DurabilityOutcomeUnknown`, `AlreadyLocked` existieren in `contextra-types` (`error.rs:404-423`). Die interne Ebene `wal/error.rs` mappt **genau einmal** auf diese Varianten. **Entscheidung:** Der interne Typ heißt `WalError`; er wird in `WP-W1` eingeführt (heute fehlt er).
- **`R-7` Supply-Chain.** Keine `lru`, `quick_cache`, `uuid`, `memmap2` (erledigt). `ahash` bleibt nur gemäß `WP-H1`.
- **`R-8` Prüfsummen.** CRC-32 IEEE (`crc32fast`) für WAL-Frames, SSTable-Blöcke, Manifest-Einträge, Journal-Frames. BLAKE3 nur für Vollintegrität (Dateiinhalt, Katalog). Keine Hash-Funktion im Hot Path, die nicht in `D-41` steht.
- **`R-9` Testbinaries.** `autotests = false`; 8 Test-Binaries (`core`, `fault`, `legacy`, `differential`, `stress`, `loom_gate`, `proc_fd_exhaustion`, `proc_resource_leaks`). Dateien je I/O-Seam-Gruppe ≤ 20.

### 3.2 Persistenzformate (`AGENTS.md` Regel 3, `DEC-04`)

Änderungen an einem Format brauchen Migration, Golden-Fixture und Kompatibilitätstest. Ohne diese drei ist die Änderung nicht mergebar.

| Format | Schreibt | Liest | Layout (verbindlich) |
|---|---|---|---|
| WAL unverschlüsselt | `MFW4` (`wal/v4.rs`) | `MFW2`, `MFW3`, `MFW4` | `len:u32le \| crc32:u32le \| seq:u64le \| op:u8 \| tx:u64le \| [klen:u32le \| key \| vlen:u32le \| val]`; CRC-32 über alles ab `seq`; −64 B je Eintrag vs. `MFW3` |
| WAL verschlüsselt | `MFW3` | `MFW2`, `MFW3` | Frame mit `checksum:[u8;32]` und `prev_hmac:[u8;32]`; AES-256-GCM-SIV + HMAC-SHA256 |
| SSTable | V4 `MFSX` (`0x5853_464D`) | `MFST` (Legacy), V2, V3, V4 | Blöcke mit CRC-32, Sparse-Index, Bloom, Footer. **V5:** V4 + Footer-Byte `bloom_hash_id` (`0` = BLAKE3-Legacy, `1` = XXH3-128), siehe `WP-P1r` |
| Manifest | v2 `CMAN` | `MFMN` (v1), headerlos (v0) | 5-B-Header + CRC-32-Frames (`Add`, `Remove`, `Replace`, `WalCheckpoint`, `RollbackComplete`) |
| Erasure-Journal | `journal.log` + `pending-delete.list` | Altes `ledger.log`: geloggt, ignoriert | CRC-32-Frames (`Requested`, `Planned`, `Gated`, `LayerProgress`, `Sealed`, `Completed`, `TempFile`, `PendingDelete`) |
| Durable Pins | `PINS` (atomar, CRC) | `pins_v1.bin` | Laden vor dem Start-Flush (Nutzerentscheidung 2026-12-03, `TASKS.md` `WP-T2`) |

### 3.3 Ehrliche Lösch- und Garantiegrenzen (`AGENTS.md` Regel 8, `D-34` Rev. 6)

- `delete` setzt Tombstones: logische Unsichtbarkeit ab `commit_seq`, keine physische Entfernung vor Compaction/Erase.
- `erase` (`StoreErasureKernel`, `Guarantee::purged`) garantiert ausschließlich: Anwendungssichtbarkeit (G1 `StoreGate`, Fast-Path ~1 ns) und physische Bereinigung **aktiver Contextra-Dateien** (G3: `MemTable::retain`, SSTable-Rewrite + `BlockCache::evict_file`, `erase_wal_cut`, `PendingDelete` mit `sync_dir`).
- **Nicht** versprochen: SSD-Wear-Leveling, OS-Swap, CoW-Snapshots, externe Backups/Checkpoints (`ErasureException::OutOfScopeExternalCopies`), rechtliche Compliance.

### 3.4 Dokumentierte Entscheidungen dieser Revision

| ID | Entscheidung | Begründung |
|---|---|---|
| `PL-D1` | Lock-Ränge bleiben wie in §3.1 (kein Umbau). | Code und Spec sind deckungsgleich. |
| `PL-D2` | Einziger Spawn-Pfad ist `StoreSpawner`. | Die 7 Fundstellen sind untracked, `close()` kann sie nicht abwarten. |
| `PL-D3` | `forget_range(first,last)` ist die einzige Abbruch-Operation der SSI-Historie im Commit-Pfad. | `forget_from` löscht fremde höhere Batches (S-12). |
| `PL-D4` | Hash-Wahl: XXH3-64 für MemTable-Sharding (umgesetzt), XXH3-128 für Bloom in V5. Kein `ahash` in persistenten Bits. | `D-41`; `ahash` ist nicht versionsstabil. |
| `PL-D5` | Keine `spawn_blocking` im Lesepfad versiegelter Dateien; Schreibpfade laufen über `Vfs`. | `E-43`, `INV-SEAL-1`. |
| `PL-D6` | `WalError` ist der einzige interne WAL-Fehlertyp; er mappt einmal auf `ContextraError`. | `R-6`. |
| `PL-D7` | `let_underscore_must_use = "deny"` im Crate-Lint-Block. Ausnahmen nur mit `// ignoriert weil …` **und** `#[allow]` auf der Stelle. | `N9-STORE-1`, Dauerschutz. |
| `PL-D8` | Dateien > 800 Produktionszeilen werden in `WP-S2` gesplittet; Verhalten bleibt byte-identisch (Golden-Tests). | Wartbarkeit der Durability-Pfade. |

---

## §4 Abhängigkeiten & Datei-Ownership

### 4.1 Cross-Crate-Schnittstellen (Stand 2026-12-04)

| Partner | Vertrag | Stand | Abhängigkeit für |
|---|---|---|---|
| `contextra-types` (Ring 0) | `ContextraError` (≤ 24 B), `DurabilityMode::{Synced, Buffered, MemoryOnly}`, `TOMBSTONE_BIT` | `Poisoned`, `DurabilityOutcomeUnknown`, `AlreadyLocked`, `DurabilityMode` vorhanden | `WP-W1` ✔ |
| `contextra-ports` (Ring 0) | `StorageEngine` mit `KvPair = (Bytes, Bytes)` | **Fehlt** (`storage.rs:80…247` `Vec<(Vec<u8>, Vec<u8>)>`) | `WP-R2` (ports-Änderung ist Vorbedingung, `ports WP-05`) |
| `contextra-mvcc` (Ring 0) | `TxBuffer<T>`, `ReadSet::record_prefix`, `SequenceLogSsiValidator::forget_range(first,last)` | `forget_range` (`ssi.rs:448`), `record_prefix` (`ssi.rs:107`) vorhanden; `TxBuffer` generisch, aber ohne `(Bytes, Bytes)`-Verwendung | `WP-S1`, `WP-R2` |
| `contextra-sync` (Ring 0) | `Mutex`, `RwLock`, Atomics; Loom-Typen unter `cfg(loom)` | in `Cargo.toml`; genutzt nur in `erasure/gate.rs` | `WP-X1r` |
| `contextra-sys` (Ring 0, Unsafe) | `DirLock`, `write_atomic`, `sync_dir`, `SealedMap` (`mmap.rs:94`) | vorhanden | `WP-L1`, `WP-P2` |
| `contextra-crypto` (Ring 0) | `KeyManager` (AES-256-GCM-SIV), `WalHmac`, `hkdf_expand`, `ledger_mac` | vorhanden | — |

### 4.2 Interner WP-Graph und Datei-Ownership

```text
Erledigt:   G1 · E0 · M2 · P0 · F1 (laut TASKS) · B1 (Teil)
Teil:       L1 (+L1r) · X1 (+X1r) · T2 (+S1) · W1 · P1 (+P1r)

Kritischer Pfad bis Abschluss der Store-Kernlogik:
  S1 (SSI forget_range)  ──┐
  L1r (StoreSpawner)     ──┼──► W1 (Bytes, WalError, S-18, S-13) ──► N9 (let_underscore deny)
  H1 (Hash-Determinismus) ─┘                                          │
                                                                       ▼
  P1r (Bloom XXH3, V5) ──► P2 (SealedMap, kein spawn_blocking) ──► R2 (ports KvPair, lazy Merge)
                                                                       │
  X1r (contextra-sync) ─────────────────────────────────────────────────┤
  S2 (Dateiaufteilung, verhaltensgleich) ◄── nach W1 und R2 ───────────┤
  A1 (limits/health, kv/mod.rs weg) ◄── nach R2, S2 ───────────────────┘
  D1 (ENOSPC) ◄── nach W1  (P2)
  Q1 (Messung, Ratchets) ── läuft nach jedem Paket; Abnahme in §6
  DOC1 ── parallel, nur Dokumentationsdateien
```

**Disjunktheit (je Datei genau ein aktives Paket):**

| Datei | Paket (Reihenfolge) |
|---|---|
| `src/lsm/ops/write.rs` | `S1` → `W1` → `S2` |
| `src/lsm/engine.rs` | `L1r` → `W1` → `A1` |
| `src/lsm/recovery.rs` | `W1` → `S2` |
| `src/memtable.rs` | `S2` (nur Aufteilung); `R2` nur lesender Cursor |
| `src/sstable/{reader,bloom,builder}.rs` | `P1r` → `P2` → `S2` |
| `src/erasure/{mod,journal}.rs` | `S2` (einmalige Aufteilung) |

Ein Paket je Zyklus und PR (`AGENTS.md` Regel 10). Der geprüfte `HEAD`-Commit steht im Bericht.

---

## §5 Arbeitspakete

Jedes Paket hat: **Ziel**, **Scope** (Create/Modify/Out-of-Scope), **Schritte**, **Akzeptanz** (Tests, die zuerst rot sein müssen), **Gate**. Die Reihenfolge folgt §4.2.

### `WP-S1` — SSI-Abbruch-Bereich (`S-12`, `S-24`) · P2 (Härtung, Status: Teil umgesetzt)

> **Stand 2026-12-04:** `S-12` umgesetzt (`LeaderCancelGuard::ssi_recorded_range` + `note_ssi_range`, `forget_range` im Drop). `clippy -D warnings` grün. Gate `--fault --nextest`: Exit 0 (581/581, HEAD `694efdd27`). Vorher Exit 100; Ursachen behoben: Differential-Tests starteten bei jedem `Restart` auch das Orakel `redb` neu (`drop` 45–215 ms) und liefen in den 180-s-Timeout; der Wanduhr-Test `wal_recovery_runtime_stall` läuft in nextest exklusiv. Abbruch-/SSI-Tests (9/9) grün. `S-24` (`BoxFuture`) offen.

- **Ziel:** Ein abgebrochener Batch entfernt ausschließlich seine eigenen SSI-Einträge.
- **Scope:** Modify `src/lsm/ops/write.rs` (`LeaderCancelGuard::drop`, Zeilen 860–910; `ssi_recorded_from` → `ssi_recorded_range: Option<(u64, u64)>`, erledigt). Kein neuer Test (siehe Schritt 1). Out-of-Scope: `contextra-mvcc` (`forget_range` existiert bereits).
- **Schritte:**
  1. **Rot-vor-Grün nicht möglich:** Über die öffentliche API ist der Fehlerfall unter `commit_mutex` nicht erreichbar (Korrektur oben). Abgesichert durch die bestehenden Abbruch-/SSI-Tests (9/9).
  2. Erledigt: `LeaderCancelGuard` merkt sich den Seq-Bereich des eigenen Batches und ruft `forget_range(first, last)`.
  3. `S-24`: Den `BoxFuture` im Commit-Hot-Path durch eine konkrete `async`-Funktion ersetzen, wo die Future-Größe gemessen zurückgeht (DHAT-Nachweis, Vorher/Nachher in `PROGRESS.log`).
- **Akzeptanz:** `chaos_task_massacre` mit Seed 50× grün; DHAT-Blöcke je Einzel-Commit sinken (Zahl vorher/nachher belegen).
- **Gate:** `./scripts/verify.sh -p contextra-store --fault --nextest`.

### `WP-L1r` — Verbleibende Spawn-Ausnahmen auf 0 senken (`S-14`, `PL-D2`) · P1

> **Stand 2026-12-04:** `StoreSpawner` und `StoreLifetime::tracker` existieren bereits (`lsm/lifetime.rs`). Der Guard `tests/core/no_untracked_spawn.rs` ist grün. Die Ausnahmen `wal/flusher.rs` (1) und `lsm/observer.rs` (2) sind dokumentiert, **nicht** behoben. Der Flusher-Join braucht die Shutdown-Neuordnung aus `WP-W1` (Crash-Tests erforderlich), daher bewusst zurückgestellt.

- **Ziel:** `ALLOWED` im Guard-Test auf 0 senken; `close()` wartet auch den Flusher- und Observer-Worker ab.
- **Scope:** `src/wal/flusher.rs` (Join über Spawner), `src/lsm/observer.rs` (`BoundedObserverWorker`-Thread → Tracker oder dokumentierter Owner-Handle mit Join in `close()`), `tests/core/no_untracked_spawn.rs` (ALLOWED-Zähler senken).
- **Schritte:** 1. Observer zuerst (kein Persistenzbezug): Worker-Thread durch Tracker-Task ersetzen; Test „`close()` wartet den Observer-Worker“. 2. Flusher nach `WP-W1`.
- **Akzeptanz:** `production_code_has_no_untracked_spawn` mit ALLOWED-Summe 1 (nur Flusher) nach Schritt 1; 0 nach `WP-W1`.
- **Gate:** `cargo test -p contextra-store --locked --test core no_untracked_spawn` + `./scripts/verify.sh -p contextra-store --fault --nextest`.

### `WP-X1r` — Primitive über `contextra-sync` & Loom-Modelle · P1

- **Ziel:** Alle Store-Locks stammen aus `contextra_sync`; Loom-Modelle für Commit-Queue und Flusher-Handoff.
- **Scope:** Modify `src/lsm/lock_order.rs` (Typen über `contextra_sync` re-exportieren), `src/lsm/engine.rs`, `src/wal/mod.rs`, `src/erasure/gate.rs` (nur Import). Create `tests/loom_gate.rs`-Modelle `loom_commit_queue_handoff`, `loom_flusher_drain`.
- **Schritte:**
  1. Inventar der `std::sync`, `parking_lot`- und `tokio::sync`-Verwendungen (`rg`), Ergebnis in `PROGRESS.log`.
  2. Umstellung auf `contextra_sync`-Typen; Verhalten gleich (keine API-Änderung nach außen).
  3. Loom-Modelle (`RUSTFLAGS="--cfg loom"`) für die beiden Übergaben; Modellgröße so wählen, dass `loom` in ≤ 120 s endet.
  4. Debug-Checker: Registry-Test `tests/core/lock_order_registry.rs` prüft Rangsortierung der Konstanten gegen §3.1.
- **Akzeptanz:** `loom_gate` grün; `lock_order_registry` grün; Debug-Suite ohne Rangverletzung.
- **Gate:** `RUSTFLAGS="--cfg loom" cargo test -p contextra-store --test loom_gate --locked` Exit 0.

### `WP-T2` — Cancel-Safety-Rest & Test-Härtung · P0 (Teil)

- **Ziel:** Die verbleibenden Tests aus `TASKS.md` (`WP-T2`) laufen deterministisch.
- **Scope:** `tests/stress/chaos_task_massacre.rs`, `tests/core/`- und `src/lsm/tests/`-Dateien aus der Liste in `TASKS.md`.
- **Schritte:**
  1. Ohne `WP-S1` nicht abschließbar (`S1` liefert den SSI-Test).
  2. Timing-Assertions durch `Latch`/`Notify`/`Barrier` ersetzen; Wanduhr-Latenz nur in Benches.
  3. `stress__store` 3× Nextest, 0 FAIL, 0 TIMEOUT.
- **Akzeptanz:** wie `TASKS.md` `WP-T2` (Gate).

### `WP-W1` — WAL-Rest: `Bytes`, `WalError`, `secure_fs` · P1

- **Ziel:** `S-13`, `S-18`, `S-19`, `R-6` schließen.
- **Scope:** Create `src/wal/error.rs`-Typ `WalError` (vorhandene Datei umbauen), Test `tests/core/wal_error_mapping.rs`. Modify `src/wal/encode.rs` (`WalOp` → `Bytes`), `src/wal/mod.rs` (`secure_fs`), `src/wal/hmac.rs`, `src/lsm/ops/write.rs` (`:1070-1084` Observer-Klon), `src/lsm/group_commit.rs`.
- **Schritte:**
  1. **Rot zuerst:** Test „jede irreversible Ursache (`FsyncFailed`, `WriteFailed`, `TruncateFailed`, `HmacChainDiverged`) liefert `DurabilityOutcomeUnknown` und ruft `truncate` 0× auf“ (Zähler im `FaultVfs`).
  2. `WalError::{Poisoned{cause}, DurabilityOutcomeUnknown{cause}, TornWrite{..}, …}`, genau eine `From`-Abbildung auf `ContextraError`.
  3. `WalOp::Put { key: Bytes, value: Bytes }`; `TxBuffer<(Bytes, Bytes)>`.
  4. `secure_fs`: Entweder `StoreIo` um `hard_link`/Modus/ACL erweitern (bevorzugt) oder die Ausnahme in `no_direct_fs_in_production.rs` als explizite, getestete Whitelist führen. Die Entscheidung wird im PR begründet.
  5. Observer-Klon nur bei `has_observers()`.
- **Akzeptanz:** `wal_v4_format_and_modes` (Roundtrip, 0 HMAC-Bytes bei `MFW4`), `durability_outcome_typed`, Golden-Fixtures `MFW2`/`MFW3`/`MFW4` unverändert grün, `crash_kill_durability` 30×.
- **Gate:** `./scripts/verify.sh -p contextra-store --fault --nextest`.

### `WP-N9` — Verworfene Ergebnisse klassifizieren (`S-16`, `PL-D7`) · P1

- **Ziel:** Kein stilles Verwerfen von `Result` im Produktionscode.
- **Scope:** Modify alle `src/**` (ohne `#[cfg(test)]`), `Cargo.toml` (`[lints]`-Block des Crates).
- **Schritte:**
  1. Inventar: `rg -n 'let _ =' src` → je Stelle eine Zeile in `PROGRESS.log` mit Klasse: **propagieren**, **loggen** (`tracing::warn!`) oder **begründet ignorieren** (`// ignoriert weil …`).
  2. `let_underscore_must_use = "deny"` aktivieren; Stellen mit Begründung per `#[allow(clippy::let_underscore_must_use)]` auf der Anweisung markieren.
  3. Je **propagiert oder geloggt** geänderter Stelle ein Fault-Test (`FaultVfs` oder Channel-Drop), Rot-vor-Grün.
- **Akzeptanz:** Clippy grün; 0 unbegründete `let _ =`; Anzahl der `#[allow]` als Ratchet in `Q1`.
- **Gate:** `cargo clippy -p contextra-store --no-deps --all-targets -- -D warnings` und `./scripts/verify.sh -p contextra-store --fault --nextest`.

### `WP-H1` — Hash-Map-Determinismus (`S-17`, `R-3`) · P2

- **Ziel:** Jede `ahash`-Nutzung ist begründet und nicht entscheidungsrelevant.
- **Scope:** Modify `src/erasure/gate.rs`, `src/sstable/block_cache.rs`. Create `src/util/fixed_map.rs` mit `FixedHashMap<K,V>` (fester Seed, eine Stelle).
- **Schritte:** (1) Nachweis je Stelle: keine Iteration, die eine Entscheidung oder Persistenz beeinflusst (`rg` auf `.iter()`/`.keys()`). (2) Typ zentral, Seed-Konstante dokumentiert. (3) Test: Ergebnis einer Gate-Entscheidung ist bei zwei Prozessen mit unterschiedlicher Einfügereihenfolge gleich (Property-Test).
- **Akzeptanz:** `erasure_gate` Tests grün; `block_cache`-Bench ohne Regression > 5 %.
- **Gate:** `./scripts/verify.sh -p contextra-store --nextest`.

### `WP-P1r` — Bloom auf XXH3-128, SSTable V5 · P1

- **Ziel:** Kein BLAKE3 im Bloom-Probe-Pfad (`S-22`, `PL-D4`).
- **Scope:** Modify `Cargo.toml` (Workspace-Dep `twox-hash` mit `xxhash3_128`, `deny.toml` prüfen), `src/sstable/{bloom,builder,reader,block_cache}.rs` (Konstante `SSTABLE_MAGIC_MFSX` bleibt, Versionsbyte in Footer), `tests/fixtures/golden/`, `benches/sstable_bench.rs`.
- **Schritte:**
  1. **Rot zuerst:** Golden-Fixture V4 bleibt lesbar (Test ist bereits grün, muss grün bleiben).
  2. Bloom: `h1 = lo64(xxh3_128(key))`, `h2 = hi64 | 1`. Hash-ID im Footer: `bloom_hash_id ∈ {0, 1}`; `0` = BLAKE3-Legacy (Lesepfad), `1` = XXH3-128.
  3. Reader akzeptiert V3/V4/V5 und wählt die Funktion ausschließlich über `bloom_hash_id`. Writer schreibt V5.
  4. Migration schleichend: Compaction schreibt V5. Kein Big-Bang-Rewrite.
  5. Golden-Fixture V5 mit Bloom-Bits; Korruptionstest für `bloom_hash_id ∉ {0,1}` (typisierter Formatfehler); Crash-Test für den V5-Writer (`CrashVfs`).
- **Akzeptanz:** `bloom_probe` (24-B-Key) ≤ 15 ns; Golden-Tests V3/V4/V5 grün; Abwärtskompatibilitätstest „V4 lesen, compacten ⇒ V5“.
- **Gate:** `./scripts/verify.sh -p contextra-store --fault --nextest`.

### `WP-P2` — Zero-Copy-Lesepfad `SealedMap` & `multi_get_at` · P1

- **Ziel:** Kein `spawn_blocking` im Lesepfad versiegelter SSTables (`S-23`, `PL-D5`).
- **Scope:** Modify `src/sstable/reader.rs` (`:308,326,493,557,771`), `src/sstable/block_cache.rs`, `src/lsm/ops/read.rs` (`multi_get_at`), `contextra-sys` nur über `SealedMap`-API (Vorbedingung `sys WP-04`).
- **Schritte:**
  1. **Rot zuerst:** Test „Lesepfad ruft `spawn_blocking` 0× auf“. Umsetzung: Static-Guard über `src/sstable/reader.rs` (Grep-Test wie `no_direct_fs_in_production`) plus Laufzeitnachweis über einen Zähler im `test-hooks`-Pfad; die konkrete Methode wird im PR festgelegt und begründet.
  2. Öffnen versiegelter SSTable nach `rename` + `fsync`: `SealedFile::new_verified` + `SealedMap`. Punkte `Advice::Random`, Scans `Advice::Sequential`.
  3. `get_block` liefert `Bytes::from_owner(Arc<SealedMap>)`-Slices. Nur verschlüsselte Blöcke werden dekodiert.
  4. `erase`/`compact()`: `BlockCache::evict_file` und Drop aller Reader-`Arc`s **vor** `unlink`. Test: nach `erase(Purged)` hält kein Mapping die Datei (Linux: `/proc/self/maps`).
  5. `multi_get_at(keys)`: sortieren, ein MemTable-Pass, je SSTable ein Pass über Bloom → Index → Block.
  6. Miri: `cfg(miri)`-Fallback mit `read_at`.
- **Akzeptanz:** ungecachter Punktzugriff ≤ 2 µs; `multi_get_at` (k = 10, SST-resident) ≤ 6 µs.
- **Gate:** `./scripts/verify.sh -p contextra-store --fault --nextest`; Benches nach `WP-Q1`.

### `WP-R2` — `StorageEngine` `(Bytes, Bytes)`, lazy k-Way-Merge · P1

- **Ziel:** `range_scan` ≤ 1,5× `redb` (`S-21`).
- **Scope:** Modify `src/lsm/ops.rs`, `src/lsm/ops/read.rs`, `src/lsm/scan.rs`, `src/sstable/reader_ext.rs`, `benches/redb_comparative_bench.rs`, `examples/scan_path_counts.rs`. Vorbedingung: `ports WP-05` (`KvPair`).
- **Schritte:**
  1. **Rot zuerst:** `scan_path_counts` schlägt mit ≤ 100 Blöcken je 500er-Scan fehl (heute 1 089,8).
  2. `StorageEngine::scan*` → `Vec<KvPair>`; `scan_bounded`, `scan_prefix_bounded` → `(Vec<KvPair>, Option<Bytes>)`; `put_batch(&[KvPair])`.
  3. Lazy k-Way-Merge über MemTables (`next_batch`, 256er-Batches, Guards vor jedem `.await` frei) und SSTable-Cursor mit `BlockCache`-`Bytes::slice`.
  4. `limit`-Pushdown: Der Merge bricht nach `limit` gültigen Keys ab.
  5. `check_accumulator = true` in ungeboundeten Pfaden (`MAX_SCAN_MERGE_ACCUMULATOR = 100_000`, `read.rs:254,338`).
  6. `scan_prefix_tracked` ruft `ReadSet::record_prefix` (Phantom-Lücke schließen).
- **Akzeptanz:** SSI-Phantom-Konflikt-Test; `MAX_SCAN_MERGE_ACCUMULATOR`-Grenztest; `range_scan` ≤ 1,5× `redb` auf `ext4`, CV < 15 %.
- **Gate:** `./scripts/verify.sh -p contextra-store --nextest`; Bench nach `WP-Q1`.

### `WP-S2` — Dateiaufteilung nach Verantwortung (`S-15`, `PL-D8`) · P2

- **Ziel:** Keine Produktionsdatei über 800 Zeilen; Verhalten byte-identisch.
- **Scope:** `src/erasure/{journal.rs, mod.rs}`, `src/wal/mod.rs`, `src/lsm/ops/write.rs`, `src/wal/io.rs`, `src/sstable/reader.rs`, `src/memtable.rs`.
- **Schritte:**
  1. Vor jeder Aufteilung: Golden- und Crash-Tests grün, Ausgabe-Hash eines Testlaufs notieren.
  2. Je Datei ein PR; Aufteilung in Untermodule (z. B. `journal/{frame,state,open}.rs`), `pub(crate)`-Signaturen unverändert.
  3. Nachweis: keine öffentliche API-Änderung (`API.md` unverändert).
- **Akzeptanz:** Alle Tests vor und nach der Aufteilung identisch grün; `wc -l` je Produktionsdatei ≤ 800.
- **Gate:** `./scripts/verify.sh -p contextra-store --fault --nextest`.

### `WP-A1` — Schichtung, Limits, `kv/mod.rs` · P2

- **Stand 2026-12-05:** Löschung von `src/kv/mod.rs` und `RecordSealer`/`RecordAuthenticator`/`SealedEnvelope` erledigt; Rest offen.
- **Ziel:** `S-10` schließen.
- **Scope:** Create `src/limits.rs`, `src/health.rs`, `tests/core/layering_guard.rs`. Delete `src/kv/mod.rs`, `RecordSealer`/`RecordAuthenticator`/`SealedEnvelope` (`src/util.rs:20-74`, `src/lib.rs:90`). Modify `src/lib.rs`, `src/lsm/{engine,scan,commit}.rs`.
- **Schritte:** Zyklen `sstable → lsm` und `util → lsm::config` über `limits`/`health` brechen; `snapshot_registry(&self) -> &Arc<SnapshotRegistry>` ergänzen; Feld `snapshot_registry`/`ssi_validator` und Tier-C-Methoden auf `pub(crate)` demoten.
- **Akzeptanz:** `layering_guard` grün; `API.md` synchron.
- **Gate:** `cargo clippy` mit `-D warnings` + Feature-Matrix (`default`, `fault-injection,test-hooks`, `legacy-wal-key`, `docid-128`, `encryption-at-rest`, `memory-only-storage`, `cfg(loom)`).

### `WP-D1` — ENOSPC-Degraded-Modus (`P2`)

- **Ziel:** Bei `ENOSPC` kein Datenverlust, Store fail-closed für Schreibpfade.
- **Scope:** Create `src/reserve.rs`, `tests/fault/enospc_degraded.rs`. Modify `src/lsm/{engine,recovery}.rs`, `src/wal/io.rs`.
- **Schritte:** 4-MiB-`RESERVE` beim Open; bei `ENOSPC` in Flush/Checkpoint `StorageHealth::DiskFull`; Schreibpfade abweisen; Lese-/Delete-/Compact-Pfade laufen mit Reserve aus; Reopen nach Platzfreigabe gesund.
- **Akzeptanz:** `FaultVfs` mit `ErrorKind::StorageFull` → `DiskFull`, kein Datenverlust.

### `WP-P3` — Open- & Build-Latenz · P2

- **Ziel:** `lsm_open_existing` ≤ 5 ms; `lsm_create_new` ≤ 10 ms; `sstable_build/build_only` ≥ 200 MiB/s.
- **Schritte:** (1) `tracing`-Spans je Open-Phase (DirLock, Manifest, WAL-Replay, SSTable-Open, Erasure-Journal). (2) Bench-Split `lsm_open_existing`/`lsm_create_new`, `build_only`/`build_plus_fsync`. (3) Erst messen, dann: SSTables parallel (begrenzte `JoinSet`, ≤ `available_parallelism`), Index/Bloom lazy.
- **Gate:** Benches nach `WP-Q1`, drei Läufe, CV < 15 %.

### `WP-DOC1` — Dokumentreferenzen (`S-20`) · P2

- **Ziel:** Keine toten Verweise; eine Wahrheitsquelle je Frage.
- **Scope:** `AGENTS.md` (Lesereihenfolge, MSA-Version auf v4.0, `STATUS.md` ersetzen durch `TASKS.md` + `PROGRESS.log`), `API.md` (Sync-Trigger). Create nichts; `SPEC.md`/`STATUS.md` werden **nicht** neu angelegt (Doppelpflege).
- **Akzeptanz:** `rg -n 'STATUS\.md|crate SPEC\.md|MSA v3\.2' crates/contextra-store` liefert nur historische Stellen mit Kennzeichnung.

### `WP-Q1` — Messung, Ratchets, Zeilenabdeckung · P1 (läuft nach jedem Paket)

- **Ziel:** Jede Leistungsbehauptung ist reproduzierbar belegt.
- **Scope:** `benches/*`, `examples/*`, `tests/core/`-Ratchet-Dateien, `.panic-baseline.json` (Repo-Root).
- **Schritte:**
  1. Vor jeder Messung: Dateisystem (`ext4`), `require_real_fsync()`, Swap = 0, CPU-Governor notieren.
  2. Baseline am aktuellen HEAD (`redb_comparative_bench`, `sstable_bench`, `memtable_bench`, `lsm_commit_probe_bench`), 3 Läufe, CV < 15 %.
  3. Ratchets in `verify.sh`: `let_underscore_must_use`-`#[allow]`-Anzahl (≤ Baseline), `unwrap`/`expect` außerhalb Tests (0 laut Analyzer), `tokio::spawn` außerhalb `StoreSpawner` (0), Dateigröße > 800 (0 nach `S2`).
  4. Zeilenabdeckung: `cargo llvm-cov -p contextra-store --locked --fail-under-lines <Basiswert, mindestens 72>` (Tool-Installation ist Teil dieses Pakets; falls nicht verfügbar, Pakete ohne Abdeckungsgate).
  5. `tests/fixtures/golden/`: Existenz und Checksummen bestätigen.
- **Akzeptanz:** Messprotokoll in `PROGRESS.log`, Ratchets in `verify.sh`, Abdeckung dokumentiert.

---

## §6 Abnahmekriterien (Definition of Done)

1. **Keine offenen `WP` mit P0/P1.** Alle Pakete in §5 mit Priorität P0/P1 sind abgeschlossen; P2 gilt als abgeschlossen oder ist in `TASKS.md` mit Begründung zurückgestellt.
2. **Tests:** `./scripts/verify.sh -p contextra-store --fault --nextest` Exit 0; `stress__store` 3× 0 FAIL, 0 TIMEOUT; Feature-Matrix grün (`fault-injection,test-hooks`, `legacy-wal-key`, `memory-only-storage`, `docid-128`, `encryption-at-rest`).
3. **Qualität:** `cargo fmt --all --check`; `cargo clippy -p contextra-store --no-deps --all-targets -- -D warnings`; `cargo deny check`; `tools/check_release_without_fault_code.sh`; `tools/zero_panic_analyzer.py --crate contextra-store --fail-on-prod` Exit 0.
4. **Architektur & Format:** `#![forbid(unsafe_code)]`; `tests/core/layering_guard.rs`, `lock_order_registry.rs`, `no_untracked_spawn.rs` grün; Golden-Fixtures `MFW2`, `MFW3`, `MFW4`, `CMAN`, `MFMN`, `MFSX`, `MFST`, `V5` grün; `tools/erasure_gates.py` ohne Verstoß.
5. **Benchmarks (`docs/SPEC.md` §10.2, `ext4`, Swap = 0, CV < 15 %):** `sequential_write` ≤ 1,5× · `mixed_workload` ≤ 2,0× · `random_read` ≤ 1,0× · `range_scan` ≤ 1,5× · Punktzugriff ungecacht ≤ 2 µs · `lsm_open_existing` ≤ 5 ms. Ergebnisse je Lauf im Protokoll (`WP-Q1`); Abweichung = Blocker.
6. **Dokumentation:** `API.md`, `AGENTS.md`, `TASKS.md`, `PROGRESS.log` synchron gemäß Trigger-Matrix in `AGENTS.md` §2.
7. **Ehrlicher Bericht:** Jeder Gate-Lauf nennt Befehl, HEAD und Exit-Code. Nicht ausgeführte Gates werden als solche benannt.

---

## §7 Offene Punkte

Keine offenen Produktfragen. Die Entscheidungen, die diese Spezifikation braucht, stehen in §3.4. Zwei Punkte sind bewusst nicht vorentschieden, weil nur die Ausführung sie belegen kann: (a) die konkreten Messwerte nach `WP-Q1` und (b) ob `secure_fs` über `StoreIo` oder über eine getestete Ausnahme gelöst wird (Entscheidung im PR von `WP-W1`, Kriterium: keine neue Ausnahme ohne Test).
