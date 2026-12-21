# Vollständige Technische Implementierungsspezifikation `SPEC-IMPL-8R` für CONTEXTRA (`O7 — Single-Truth-8R`)

> **Verbindlicher Rang:** Technische Implementierungsspezifikation zu [`D-211`](entscheidungen/D-211-single-truth-8r-architekturentscheid.md) (Rang unter [`docs/SPEC.md`](SPEC.md), maßgeblich für alle Implementierungen der Phasen 0 bis 4). Format 9S ([`docs/Contextra-Store_Format_9S.md`](Contextra-Store_Format_9S.md)) bleibt ausschließlich bedingter Fallback (`O2`) gemäß `D-207 §1.5` / `D-211`.

**Bezugsstand:** Commit `82611d4e0743ccb58741e2160a0a9ab73f7eea4f` (`2026-12-21`); Rust `1.89.0` stabil (`--locked`); verbindlicher Architekturentscheid **`O7 — Single-Truth-8R`** (`D-211`).

**Evidenz-Legende:** `[V]` Verifiziert am Code / in `evidence/` · `[Q]` Primärquelle / Norm · `[D]` Verbindliche Designfestlegung · `[S]` Aufwands-/Budgetschätzung · `[H]` Hypothese (experimentell zu prüfen).

---

## 1. Architektur-Zielbild `Single-Truth-8R`

### 1.1 Modulbaum von `contextra-store/src` (Ist vs. Ziel & LoC-Bilanz)

Der Arbeitsbaum zählt in `crates/contextra-store/src` exakt **49.389 LoC** (**35.950 Prod-LoC + 13.439 Inline-Test-LoC** in 97 Dateien; im gesamten Crate inkl. Integrationstests 76.177 LoC in 279 Dateien mit 226 `pub`-Items und 25 API-Lecks, davon 9 `csg2`-Funktionen) `[V]`. Das verbindliche Code-Budget für `crates/contextra-store/src` beträgt **`<= 30.000 Prod-LoC`** und **`<= 41.000 Gesamt-LoC`**; `txn/pins.rs` (`SnapshotRegistry`, 1.947 LoC) verbleibt als MVCC-Snapshot-Pinning im Kern, während Legacy-`txn/buffer.rs` (`TxBuffer`/SSI, 1.465 LoC) mit `B-153` entfällt `[D]`.

| Modul / Dateigruppe (`crates/contextra-store/src/`) | Status in `8R` | Prod-Delta (LoC) | Inline-Test-Delta (LoC) | Verantwortung im Zielbild |
| --- | --- | ---: | ---: | --- |
| `csg2.rs` | Entfernt (`C4.3`) | -1.251 | -410 | Abgeschafft; ersetzt durch `IndexCache` (`Kind 4`); schließt 9 API-Lecks `[V][D]` |
| `lsm/ops/segment_merge.rs` | Entfernt (`C4.3`) | -408 | -144 | Abgeschafft (keine parallele `CSG2`-Segmentzusammenführung) `[D]` |
| `erasure/purge_segments.rs` | Entfernt (`C4.3`) | -425 | -160 | Abgeschafft (`O(N)`-Segmentklon in `plan()` entfällt) `[V][D]` |
| `lsm/catalog_state.rs` | Entfernt (`C4.3`) | -1.079 | -210 | Abgeschafft (`ACT7` ersetzt durch PII-freie SST-KV-Präfixe) `[D]` |
| `segments.rs` | Entfernt (`C4.3`) | -120 | -30 | Abgeschafft (`ERASE_RESERVE_MIN` aus `contextra-types::constants`) `[V][D]` |
| `txn/buffer.rs` | Entfernt (`C5.4`, `B-153`) | -1.465 | -100 | Legacy-`TxBuffer`/SSI (`D-201` gestrichen) nach `StorageEngine`-Ablösung `[V][D]` |
| `lsm/flush.rs`, `lsm/ops/cutover.rs` | Verschlankt (`C4.2`–`C4.3`) | -1.120 | -320 | Entfernung `FusedFlush`/`CSG2`/`ACT7`-Zweige `[D]` |
| `lsm/recovery.rs`, `manifest/core.rs` | Verschlankt (`C4.2`–`C4.3`) | -960 | -290 | Wegfall `CSG2`/`ACT7`-Recovery und Legacy-CMAN v1/v2 `[D]` |
| 8 Dateien mit `use_mmap`/`memmap2` | Bereinigt (`C4.2`, `K-06`) | -310 | -110 | Vollständige Entfernung von `LsmConfig::use_mmap` `[V][D]` |
| `tokio`-Plumbing & `StorageEngine`-Impl | Ersetzt (`C5.1`–`C5.4`) | -2.240 | -1.140 | Ausbau aller 150 Prod-`tokio`-Refs & 209 `async fn` `[D]` |
| `manifest/v3.rs` | Neu (`C4.1`) | +460 | +180 | Atomares `MANIFEST` v3, `BLAKE3`-Digests, `DurableFileWitness` `[D]` |
| `compaction/fade.rs` | Neu (`C4.1`) | +410 | +150 | Lethe/FADE-Level-TTL, 20-%-Dichtetrigger, `subject_bloom`-Filter `[D]` |
| `sstable/fade_footer.rs` | Neu (`C4.1`) | +260 | +110 | 96-B-`FADE1`-Trailer & 10-Bit-Cache-Line-Blocked-`subject_bloom` `[D]` |
| `lsm/commit_actor.rs` | Neu (`C5.1`) | +540 | +180 | `std::thread`-`CommitActor` (`P0`–`P3`), `CommitTicket`, `MaintActor` `[D]` |
| `lsm/ranked_mutex.rs` | Neu (`C5.3`) | +190 | +80 | Compile-Time-`RankedMutex` & `LockScope<HELD>` (Rust 1.89 stabil) `[D]` |
| `lsm/catalog_kv.rs` | Neu (`C4.1`) | +340 | +110 | PII-freies SST-KV-Katalogschema (`0x01`–`0x06`, `B-500`) `[D]` |
| `index_cache.rs` | Neu (`C1.4`/`C4.1`) | +420 | +110 | Ersetzbarer `IndexCache` (`Kind 4`, `Z-9`-Flags, atomarer Swap) `[D]` |
| `sync_prim.rs` | Neu (`C5.1`/`C6.1`) | +150 | +60 | 3-Backend-Concurrency-Fassade (`std`/`contextra_loom`/`contextra_shuttle`) `[D]` |
| **Gesamtbilanz `contextra-store/src`** | **Ziel erfüllt** | **-6.608 (`35.950 -> 29.342`)** | **-1.934 (`13.439 -> 11.505`)** | **Endstand: `29.342 Prod-LoC` (`<= 30.000`) / `40.847 Gesamt` (`<= 41.000`)** `[S]` |

### 1.2 Datenfluss- und Threading-Architektur

Ring 0 (`types`, `ports`, `sys`, `simd`, `crypto`, `text`, `vector`) und Ring 1 (`contextra-store`) sind im Zielbild zu 100 % frei von `tokio`, `tokio-util`, `futures`, `ahash`, `rand` und `memmap2` `[D]`.

```text
Ring 4 (tokio): contextra-cli / contextra-mcp / contextra (Facade, <= 20 Methoden)
    | async API (upsert_batch, search_within, erase, quiesce)
Ring 3 (tokio): contextra-engine
    |-- ComputePool (rayon L1/L2 Permits, 0 tokio-Worker-Blockade)
    |   |-- MandatorySync: VisTable + MetadataIndex + RelationIndex + tainted
    |   |-- RankingAsync:  SegmentedHnswCell (SQ8-only) + TextView (BM25)
    |   `-- StoreRescoreReader (SST V5 Top-3k/5k via get_blocks_sync_with_qd)
    `-- CommitTicket::await (core::future::Future Waker-Bruecke, 0 tokio in Ring 1)
    | synchrone Ports (KvRead, KvCursor, CommitSink, IndexCache, BackupSource)
Ring 1 (0 tokio): contextra-store (Single-Truth-8R)
    |-- CommitActor (1 dedizierter std::thread "ctx-commit")
    |   `-- Lanes P0..P3 -> AdaptiveBatchPolicy -> MFW5 WAL (fdatasync)
    |-- MaintActor (1 gedrosselter std::thread "ctx-maint", IoRateLimit)
    |   `-- MemTable->SST V5 Flush | FADE-Compaction | MANIFEST v3 | PendingDelete
    |-- Lockfreier Lesepfad (Snapshot -> ArcSwap + Live-ReadGate)
    |   `-- SstableReader (O_DIRECT + S3-FIFO oder BufferedNoCache nach EXP-3)
    `-- Keys / Compliance: SubjectKeyStore (keys/subjects.kdb, 2-Slot Ping-Pong)
Ring 0 (0 tokio):
    contextra-sys    (KernelCapabilities, LockedRegion mlock, CountingAlloc) [unsafe-Insel]
    contextra-simd   (AVX-512/AVX2/NEON SQ8 & f64-Rescore)                   [unsafe-Insel]
    contextra-crypto (AES-256-GCM-SIV+CMT-4, Argon2id, Ed25519 DeletionProofV4)
    contextra-text   (sync IndexCache, 0 futures, 0 async fn)
    contextra-vector (SQ8-only FlatIndex, ParlayANN HNSW, ACORN-1, 0 contextra-sys)
```

- **Schreibpfad (Non-Blocking in Ring 3):** `CommitSink::submit_opaque(lane, ops)` legt den kodierten Batch in eine beschränkte Warteschlange von `ctx-commit` und liefert sofort ein `CommitTicket` `[D]`. Nach dem durablen `fdatasync` des `MFW5`-Frames aktualisiert `ctx-commit` `visible_seq`, weckt `Condvar`-Waiter und ruft registrierte `std::task::Waker` außerhalb jedes Locks auf `[D]`.
- **Lesepfad (`INV-VIEW-2` & `Z-9`):** Jeder Leser lädt einmalig `ArcSwap<SuperVersion>` (lockfrei, `0` Retries) und prüft das Löschgate live je Zugriff (`INV-DELETE-2`) `[V][D]`. Suchanfragen in `contextra-engine` klammern ihren effektiven Lese-Wasserstand streng auf `eff_seq = min(snapshot.seq(), engine_applied_seq.load(Acquire))`, sodass ein asynchrones `Apply` niemals vor den `MandatorySync`-Sichten liest `[V][D]`.

### 1.3 Zustandsautomaten (`StorageHealth` und `EraseStage`)

#### `StorageHealth` (`AtomicU8` + `DegradedCause`)

| Von-Zustand | Ereignis / Errno | Ziel-Zustand | Verbindliches Systemverhalten |
| --- | --- | --- | --- |
| `Healthy` | `ENOSPC` oder `EDQUOT` | `ReadOnlyDegraded(NoSpace / QuotaExceeded)` | `RESERVE` (`20/72/264 MiB`) freigeben; Lesen & `erase` bleiben offen; Schreib-Commits lehnen mit `CommitRefused::ReadOnlyDegraded` ab `[V][D]` |
| `ReadOnlyDegraded(NoSpace)` | `erase` + `RESERVE`-Refill (`fallocate(0)` + `fsync` + `sync_dir`) | `Healthy` | Schreibpfad erst nach verifizierter Reserve-Wiederherstellung entsperrt `[V][D]` |
| `Healthy` / `ReadOnlyDegraded` | `EROFS` (z. B. ext4 `errors=remount-ro`) | `ReadOnlyDegraded(ReadOnlyFilesystem)` | Schreiben UND `erase` typisiert gesperrt (`StoreError::ReadOnlyFilesystem`); nur `close()` + Remount heilt `[V][Q][D]` |
| `Healthy` / `ReadOnlyDegraded` | `EIO` / Short-Write bei `pwrite`/`fdatasync`/`fsync` oder `ESTALE` | `Poisoned(PoisonCauseKind)` | **fsyncgate (`K-08`):** 0 weitere `fsync`-Aufrufe; offene Tickets erhalten `DurabilityOutcomeUnknown`; Lesen bis `last_confirmed_seq` erlaubt; Heilung nur über `reload_cold()` mit verifiziertem `O_DIRECT` `[V][Q][D]` |
| `Healthy` / `ReadOnlyDegraded` | `EMFILE` / `ENFILE` / `ENOMEM` | Unverändert (kein Poisoning) | Rückgabe `Overloaded` (retrybar); `reserved_emergency_fd` sichert `prepare_shutdown` `[V][D]` |
| `Healthy` / `ReadOnlyDegraded` | `EINTR` | Retry mit Offset-Fortschritt | Bis `MAX_EINTR_RETRIES = 16`, danach `EIO -> Poisoned` `[V][D]` |
| Beliebig | `prepare_shutdown()` / `close()` | `Draining -> Closed` | Stopp `MaintActor` -> Queue leeren -> letzter `fdatasync` -> `MANIFEST` v3 -> `.dirlock` halten bis Drop `[V][D]` |

#### `EraseStage` (`D-203`, `K-07`)

| Von-Stufe | Operation / Bedingung | Ziel-Stufe | Garantie & Nachweisregel |
| --- | --- | --- | --- |
| `Active` | `delete()` (API/CLI/MCP) | `Retired` | Logisches Ausblenden ab `CommitSeq`; Rohdaten verbleiben `[V]` |
| `Active` / `Retired` | `erase(scope)` gestartet | `Gated` | Sofortige Live-Sperre in `ReadGate` (`INV-DELETE-2`), inkl. aktiver Snapshots `[V][D]` |
| `Gated` | Aktiver `LegalHold` erkannt | `Restricted` | Atomare Umschlüsselung auf `Hold-DEK(hold_id)`; Subject-DEK für übrige Daten widerrufen; `ErasureException::LegalHold` im `DeletionProofV4` (Art. 17 Abs. 3 lit. b/e DSGVO) `[V][Q][D]` |
| `Gated` | `SubjectKeyStore::revoke_subject()` (3-Phasen-Epochen-Rotation) | `CryptoErased` | `O(1)`-Widerruf (`< 10 ms`) in `keys/subjects.kdb` (`KEK_e -> KEK_{e+1}`); Alt-Slot genullt + `fsync` `[V][D]` |
| `CryptoErased` | FADE-SST-Compaction + `IndexCache::invalidate` + `MANIFEST` v3 | `Purging` | Nur `subject_bloom`-getroffene SSTables neu geschrieben; `FileLease::is_released()` vor `unlink` abgewartet `[V][D]` |
| `Purging` | `unlink` / `sync_dir` nach Backoff-Timeout noch offen (`EBUSY`/Lease) | `ErasePending { outstanding_files }` | **Kein** `DeletionProofV4` ausgestellt; idempotente Fortsetzung im `MaintActor` und in `open()` `[D]` |
| `Purging` / `ErasePending` | `outstanding == 0`, `st_nlink == 1`, `verify-erased` (Stufe 1+2) = 0 Funde | `Purged` | Commit `EraseComplete` + Signatur Ed25519-`DeletionProofV4` (`verify_strict` prüfbar) `[V][D]` |

---

## 2. Lückenlose Traceability-Matrix

| Problem-ID | Prio | Zugeordnete Backlog-IDs | Workstream | Commit-Slices | Verbindliches Gate | Pflicht-Rot-Probe (`R-12`) |
| --- | --- | --- | --- | --- | --- | --- |
| `W-01` | P0 | `check-doku` (8 Befunde) | `WS-0` | `C0.1` | `ctx.py checks` 6/6 PASS, 0 Ringschlüsse | Zyklus `B-718 <-> B-359` injizieren -> `K10` rot `[V]` |
| `W-02` | P0 | `B-1071`, `Cargo.lock`, `arch_gate` | `WS-0` | `C0.2`, `C0.3` | `cargo deny`, `cargo audit`, `clippy --all-targets`, `arch_gate` grün | Yanked Crate / `#[allow]` in Prod -> Gate rot `[V]` |
| `F-15` | P0 | `B-1072`, `B-1071`, `B-34`, `B-43a` | `WS-0` | `C0.4`, `C0.6` | `0` Swap-Seiten, `n >= 5`, `r1_confirmed = true`, Otava aktiv | `repeat = 3` oder `swap_delta = 1` -> Harness `INVALID` `[D]` |
| `F-02` | P0 | `B-1060`, `B-204` | `WS-0`, `WS-4` | `C0.4`, `C0.6`, `C4.5` | `EXP-1` Block-WA `< 6,0x` (`grp = 1`), Ziel `<= 3,5x` | Fehlendes `/sys/block`-Readout -> Harness fail-closed `[D]` |
| `F-03` | P1 | `B-548`, `B-1060` | `WS-0`, `WS-5` | `C0.5`, `C5.1` | Einzel-Commit `<= 1,2x` Roh-`fdatasync`; `write_buf` schrumpft; `D-109` grün | `write_all_durable` ohne `sync_data` -> `FaultVfs`-Test rot `[D]` |
| `F-01` | P0 | `B-539`, `B-511`, `B-713` | `WS-1`, `WS-4`, `WS-5`, `WS-6` | `C1.4`, `C4.1`–`C4.3`, `C5.4`, `C6.4` | `derived_rebuild_needed()` behandelt; `CSG2`/`ACT7` 0 LoC; `B-539` grün | Korruptes `IndexKind::Visibility` -> `MandatorySync`-Rebuild erzwungen `[D]` |
| `F-07` | P1 | `B-717`, `B-350`, `B-50a`, `B-1062` | `WS-0`, `WS-1`, `WS-4` | `C0.4`, `C1.1`, `C4.5` | Edge RAM @100k × 384d `<= 220 MiB` (`cgroup`), `store_raw` entfernt | `store_raw = true` -> RAM-Gate `> 250 MiB` rot `[D]` |
| `F-08` | P0 | `B-718`, `B-359`, `B-709` | `WS-1` | `C1.2`, `C1.3` | Settle @30k `<= 10 s`, Recall@10 `>= 0,95` (geclustert/real), 0 Tokio-Build | `tokio::spawn_blocking` in `views.rs` -> `arch_gate` rot `[D]` |
| `F-05` | P1 | `B-43e`, `B-716`, `B-1063`, `B-547` | `WS-0`, `WS-1` | `C0.4`, `C1.4`, `C1.5` | Clean-Open kalt `<= 50 ms` (Edge/Std), Crash-Open `<= 500 ms` | Korrupter `VisTable`-Cache -> `hits == []` + `SecurityIndexRebuilding` `[D]` |
| `F-06` | P1 | `B-546`, `B-549`, `B-1064`, `B-1061` | `WS-0`, `WS-1`, `WS-4` | `C0.6`, `C1.1`, `C1.5`, `C4.2` | `BorrowingScan <= 80 us` (0 Allocs), `EXP-3` entschieden, `0 use_mmap` | Allozierender `scan` in `scan_alloc` -> `CountingAlloc > 0` rot `[D]` |
| `F-11` | P1 | `B-50b`, `B-712`, `B-45e`–`g`, `B-950` | `WS-1`, `WS-5` | `C1.6`, `C5.3` | 0 `Conflict` bei `>= 2` Cutovern, `SearchBudget` aktiv, `-F`-Clippy grün | `.await` unter `MutexGuard` oder `&"ÄÖÜ"[0..1]` -> Clippy `-F` rot `[V][D]` |
| `F-09` | P0 | `B-250`, `B-252`, `B-58`, `B-350` | `WS-2` | `C2.1`–`C2.3` | 0 Scalar-Fallbacks auf AVX-512/NEON; Cross-ISA SHA-256 bitgleich | `vfmaq_f64` statt FMA-freiem `f64` -> `EXP-4`-Test rot `[D]` |
| `F-04` | P0 | `B-300`–`B-303`, `B-500`, `B-535`, `B-202`, `B-851`, `B-1002` | `WS-3`, `WS-4` | `C3.1`–`C3.5`, `C4.4` | 100 Erases @30k `<= 5 s`, `0` Restbytes, `subjects.kdb`, Proof v4, 5× `B-55c` | Injizierter Canary in SST -> `verify-erased` Exit `7` `[V][D]` |
| `F-13` | P0 | `B-542`, `B-528`, `B-539`, `B-903`, `B-900`, `B-40` | `WS-6` | `C6.1`–`C6.4` | `AB-1`–`AB-6` revidiert grün, Miri `< 180 s`, LazyFS `>= 300` Zyklen | Entferntes `fdatasync` in WAL -> LazyFS meldet ACK-Verlust `[D]` |
| `F-14` | P2 | `B-952`, `B-102`, `B-100`, `B-150`, `B-44e`, `B-951` | `WS-2`, `WS-7` | `C2.2`, `C7.1`, `C7.2` | `syn`-AST + `semver-checks` grün, `0` Test-`unsafe` außer Inseln, `0` fehlende `SAFETY` | Zufalls-`HashMap` / Test-`unsafe` in `text` -> Gate rot `[D]` |
| `W-03` | P1 | `SPEC`, `D-207`, `D-196`, `D-203`, `deny.toml`, `capabilities.toml` | `WS-7` | `C7.5` | `docs_consistency.py` 100 % grün, `Z-4`–`Z-9` & `R-14` geschlossen | Widerspruch `ERASE_RESERVE_MIN` -> `R-14`-Gate rot `[D]` |
| `W-04` | P2 | `B-30`, `B-650`, `B-600`–`602`, `B-203`, `B-852`, `B-750`, `B-26`, `B-101` | `WS-7` | `C7.3`, `C7.4` | Localhost-Egress-Test, `doctor` HW-Check, `B-30` AGPLv3+OEM, CDX 1.6 | Nicht-Localhost-IP im Offline-Profil -> `INV-EGRESS-1` fail `[D]` |
| `F-10` | P2 | `B-715`, `B-710`, `B-1069` | `WS-8` (+ `WS-1`) | `C8.1` | 1.0 kompiliert mit `FusionMode` + `RetrievalConfidenceFeatures` Anker | Unbekanntes `FusionMode`-Tag -> Fail-closed Deserialisierung `[D]` |
| `F-12` | P2 | `B-46`, `B-47a`–`e`, `B-151`, `B-48`, `B-538`, `B-1070`, `B-707`, `B-711` | `WS-8` (`mlock` `WS-3`, `doctor`/`quiesce` `WS-7`) | `C8.1`, `C8.2` | `CommitLane` `P0`–`P3`, `boot_uuid`, `MANIFEST` v3 TLV `0x0003`, `rtrb` Advisory-Gate | FFI-Build mit `panic=abort` -> `compile_error!` `[V][D]` |
| `W-05` | Bed. | `Blob-V6` Escape-Hatch (nur bei `AB-5 >= 6x`) | Anhang §11.2 | `CB.1`–`CB.3` (bed.) | Nur bei `EXP-1 >= 6,0x` & `AB-6` PASS; Stop-Loss `<= 9 PW` | Manipuliertes `BlobRef`-Digest -> `CorruptSegment` fail-closed `[D]` |

---

## 3. `WS-0` — Phase 0: CI-Wiederherstellung, Messhygiene, `F-03`-Fixes & `EXP-1`-Sondierung

### 3.1 Doku-, Lockfile- und CI-Wiederherstellung (`W-01`, `W-02`)

1. **Alle 8 `check-doku`-Befunde bereinigen:** Ringschluss `B-718 <-> B-359` auflösen (`B-359` wartet auf `B-717`, `B-718` wartet auf `B-359`), Evidenzklassen auf gültige Werte (`Ungeprüft`) setzen, undefinierte `E-0x`-Kennungen durch kanonische `B-xxx`-Kennungen ersetzen.
2. **Lockfile-Bereinigung (`Cargo.lock`, `K-01`):**
   - `pin-project-lite 0.2.17` (yanked) → **`0.2.19`** (MSRV `1.37`, MIT OR Apache-2.0) `[Q]`.
   - `serde`, `serde_core`, `serde_derive 1.0.229` (yanked) → via `cargo update -p serde -p serde_core -p serde_derive` auf unyanked Nachfolge-Patch anheben und mit `cargo deny check advisories` verifizieren `[Q][D]`.
   - Sicherheits-Pins: `rustix >= 1.1.6` (`RUSTSEC-2026-0486`) und `bytes >= 1.12.2` (`RUSTSEC-2026-0007`) `[Q]`. `redb 2.6.x` bleibt als Dev-Dep bewusst auf `2.6.x` (Rust-`1.89.0`-kompatibel; `redb 5.0.1` fordert MSRV `1.90`) `[Q][D]`.
3. **CI- & `arch_gate`-Fixes (`bench-live-check`):**
   - `crates/contextra-ports/tests/vfs_io_hinweise.rs:111`: `panic!` durch `assert!(matches!(res, Err(ContextraError::Io(_))), ...)` ersetzen.
   - `crates/contextra-store/tests/scan_alloc.rs:17..67`: alle 12 `.expect(...)` durch `Result<(), Box<dyn std::error::Error>>` + `?` ersetzen.
   - `crates/contextra-testkit/tests/fault_fs.rs:181`: `c[..8].try_into().ok()?` ohne `Result::ok` umschreiben (`D-93`).
   - `tests/e2e`: Clippy-Befunde über `cargo clippy -p contextra-e2e --all-targets --locked -- -D warnings` auflösen.
   - `arch_gate` (`vec_wp01_kein_allow_im_produktionscode`): `#[allow(...)]` in `crates/contextra-vector/src/flat.rs:460` und `crates/contextra-vector/src/hnsw/acorn_filtered.rs:230` entfernen.
   - `arch_gate` (`st15_store_umgebung_nur_injiziert`): beide `SystemClock`-Instanziierungen in `crates/contextra-store/src/wal/mfw5.rs:926` und `:999` durch den injizierten `clock: &dyn Clock`-Parameter ersetzen.

### 3.2 Block-Layer-WA- und Harness-Spezifikation (`F-02`, `F-15`, `B-1071`, `B-1060`–`B-1064`)

Neues Modul `benchmarks/contextra-bench/src/block_io.rs` misst ausschließlich Blockschicht- und Hardware-Zähler (`/sys/block/<dev>/stat` Feld 7 `* 512 B`, cgroup v2 `io.stat`, optional `nvme smart-log` / `mmc extcsd`, `/proc/vmstat` `pswpin + pswpout` == 0):
- Partitions-Auflösung via `stat(data_dir)` → `readlink("/sys/dev/block/<major>:<minor>")` → Eltern-Blockgerät (`nvme0n1` / `mmcblk0`).
- `syncfs(data_dir_fd)` unmittelbar vor dem `after`-Snapshot (außerhalb des Latenz-Timers).
- Alle Messläufe unter `systemd-run --user --scope -p MemorySwapMax=0`, `repeat = 5` (Vergleichsläufe `n = 10`), `POSIX_FADV_DONTNEED` vor Kaltstart, `upsert_batch` (`batch_size = 16`) als zweites Ingest-Szenario, `cgroup memory.current` + `sqlite-vec` in `storebench`, Apache Otava Change-Point-Check.

### 3.3 Behebung der echten `F-03`-Code-Defekte (`B-548`)

1. `crates/contextra-store/src/lsm/reserve.rs:82`: rohes `file.sync_all()` auf `contextra_sys::durable` (`sync_data` + `sync_dir`) umstellen (`D-109`).
2. `crates/contextra-store/benches/lsm_concurrency_bench.rs`: `LsmStorage::open` aus `iter_custom` ins Setup verschieben; auf `submit_commit` umstellen.
3. `crates/contextra-store/src/lsm/actor.rs`: `const MAX_RETAINED_WRITE_BUF: usize = 256 * 1024;` mit `shrink_to` nach Spitzen-Batches; nach Hintergrund-Prezero `fdatasync` + `contextra_sys::fadvise_dontneed(fd, 0, seg_len)`.
4. `crates/contextra-store/src/wal/mfw5.rs`: bei vorab-allokierten/genullten WAL-Segmenten zwingend `sync_data()` (`fdatasync`), `sync_all()` nur bei Erstanlage/Truncation + `sync_dir`.
5. `crates/contextra-sys/src/durability.rs::write_all_durable` vs. `sys_bench.rs`: `write_all_durable` erzwingt `file.sync_data()?`; nicht-syncende Vergleichsmessung explizit `write_all_buffered_nosync` benennen.

### 3.4 VoI-Entscheidungsexperiment `EXP-1` (SST-only-Sondierung vor Phase 3)

Temporäres Feature `exp1-sst-only-probe` (im Release-Binary via `tests/arch` gesperrt) unterdrückt in `lsm/flush.rs` `CSG2`-Writes und `segment_merge`. Messmatrix (`R1` NVMe `ext4` und `R0` eMMC 5.1 `ext4`): 100k × 2,74 KiB & 100k × 200 B (20 % Overwrite), `grp = 1` & `16`, Prezero vs. `fallocate(0)` (`n = 5`, `MemorySwapMax=0`):
- `WA_dev(SST-only, grp=1, 2,74 KiB) < 6,0×` → **Go für `WS-4` (`O7 Single-Truth-8R`)**.
- `WA_dev >= 6,0×` UND `AB-6` PASS → **Aktiviere `Blob-V6` (§11.2)**.
- `WA_dev >= 6,0×` UND `AB-6` FAIL (oder `>= 2` strukturelle LazyFS-Defekte) → **Abbruch `O7`, Wechsel zu `O2` (`Format 9S`)**.
- Prezero-Bytes `> 40 %` und `fallocate(0) <= 1,5×` langsamer → Prezero in `Micro`/`Edge` aus.

---

## 4. `WS-1` — Phase 1: Spur A — RAM (`SQ8-only` auf SST V5), Segmentiertes HNSW, `IndexCache` (`Z-9`), `F-01` & Concurrency

### 4.1 `B-717` + `B-350` ohne `CSG2`: `StoreRescoreReader` direkt auf `SSTable V5`

`StoreRescoreReader` liest Top-`3·k` SQ8-Kandidaten (Konfigurations-Fallback `5·k`, falls `EXP-6` Recall `< 0,95`) sortiert über das kanonische `ChunkRecord`-Präfix (`0x05 + col_id_be + gen_id_be + slot_id_be`) direkt aus `SSTable V5` per `SstableReader::get_blocks_sync_with_qd(qd = 4)` (kein Wegwerfcode für `CSG2`). `FlatIndex::new` entfernt `store_raw: true` und `raw: Vec<f32>` vollständig (`FlatIndex::new_sq8_only` wird einziger Konstruktor → `−146,5 MiB` bei 100k × 384d; Vektor+HNSW `54,9–56,5 MiB`, Edge gesamt `~191,9 MiB <= 220 MiB`).

### 4.2 Segmentiertes HNSW, `ComputePool` L2 & Pre-Scope (`B-718`, `B-359`, `B-709`)

- `views.rs`: `VectorViewSnapshot { segments: Vec<Arc<ImmutableHnswSegment>>, flat_tail: Sq8FlatTail }` (`MAX_HNSW_SEGMENTS = 4`, Tiers `4k -> 8k -> 16k -> 32k`, `FLAT_TAIL_FLUSH_THRESHOLD = 4_096`, `HNSW_MIN_VECTORS = 5_000` Edge/Std, Flat-SQ8 bis 50k in `Micro`).
- `maybe_spawn_hnsw_build` startet `BuildJob::run` (ParlayANN `PARLAY_BATCH_SIZE = 512`, bitgleich für Threads 1/2/8) ausschließlich auf `compute_pool.try_run(WorkClass::L2, ...)` — `0` `tokio::spawn_blocking`.
- `rekey_view` nutzt `ImmutableHnswSegment::remap_slots(&moved)`; Einzel-Segment-Rebuild ab `SEGMENT_TOMBSTONE_REBUILD_RATIO = 0.10`.
- `search/signals.rs`: einmaliges Pre-Scope `allowed: RoaringBitmap`; `|allowed| <= 5_000` → `exact_sq8_bitmap_scan`, darüber `search_acorn_into` (ACORN-1).
- Recall-Gate verbindlich auf geclusterte 384d-Vektoren (`Recall@10 >= 0,98`) + reale Embeddings (`EXP-6`, `>= 0,95`) statt 128d-i.i.d.-Zufallsvektoren; Settle @30k `<= 10 s` (Ziel `<= 4 s`).

### 4.3 Ersetzbarer `IndexCache` (`Kind 4`), `Z-9` & `F-01`-Fix (`B-43e`, `B-716`)

**On-Disk-Binärformat `idx-{id:016x}.cseg` (`Kind 4`, Little Endian, 4.096-B-Header):**
- `0..8` `magic b"CTXIC004"`, `8..12` `format_version = 4`, `12..14` `index_kind: u16` (`1=Visibility, 2=Metadata, 3=Relation, 4=Text, 5=Vector`), `14..16` `flags: u16` (`ENCRYPTED | MANDATORY_SYNC | MULTI_COLLECTION_CACHE`), `16..32` `store_id`, `32..40` `segment_id`, `40..56` `tenant_id_hash` (0 PII), `56..60` `col_id`, `60..68` `gen_id`, `68..76` `covered_seq`, `76..84` `analyzer_fingerprint`, `84..116` `schema_fingerprint`, `116..124` `epoch_kek_id`, `124..128` `payload_blocks`, `128..132` `dir_entries`, `132..136` `reserved_align = 0`, `136..144` `payload_bytes`, `144..4064` `reserved = 0`, `4064..4096` `header_blake3`.
- Payload ab Offset `4096` in 4-KiB-Blöcken: AES-256-GCM-SIV unter `Store-DEK` (AAD `store_id + segment_id + block_idx`) oder 8-B-`XXH3-64`-Trailer (`store_id`-Seed). Atomarer Swap (`idx-{id}.tmp -> pwrite -> fdatasync -> rename -> sync_dir`); jeder Prüfsummen-/Fingerprint-Fehler verwirft fail-soft (`Ok(None)`).
- **`Z-9` & `F-01`-Fix:** `MandatorySync` (`index_kind` 1, 2, 3) wird bei Cache-Miss oder `storage.derived_rebuild_needed() == true` in `Engine::open` **synchron vor dem ersten Treffer** in genau einem `BorrowingScan` über Präfixe `0x02`–`0x06` aufgebaut (entfernt Doppelscan `reload_manifests` + `load_records`); davor liefert Suche fail-closed `hits = []` + `DegradedSignal::SecurityIndexRebuilding`. `RankingAsync` (4, 5) baut im `ComputePool` L2 mit `DegradedSignal::IndexCatchingUp` nach.

### 4.4 Concurrency, Multi-Generationen-`ViewSlot` & Budgets (`F-11`, `B-50b`, `B-45e`–`g`, `B-950`)

- `cascade_plan` (`collection/relations.rs`) nutzt `acquire_consistent_snapshot()?`.
- `ViewSlotCell<V>` (`apply/view_slot.rs`): `ArcSwap<PinnedGen<V>>` + `retained: Mutex<VecDeque<Arc<PinnedGen<V>>>>` (`MAX_PINNED_GENERATIONS = 8`, 0 Locks im Lese-Fastpath; bei `>= 8` deterministisch `Overloaded`).
- `SearchBudget` reserviert 20 % für Fusion/Hydration, prüft `CLOCK_BOOTTIME` alle `DEADLINE_CHECK_STRIDE = 64` Schritte; `contextra-mcp` bindet `max_execution_ms` (Default `5_000`) direkt an `search_within`/`recall_within`.
- `B-950`: `-F clippy::await_holding_lock -F clippy::await_holding_refcell_ref -F clippy::string_slice`.

---

## 5. `WS-2` — Phase 1: SIMD-Vervollständigung, Cross-ISA-Bit-Identität & ARM64-Parität (`F-09`, `B-250`)

- **AVX-512-Dispatch (`dispatch.rs`):** Alle 5 Scalar-Fallbacks (`batch_dot_u8_u8_x4`, `batch_dot_u8_i8_x4`, `euclidean_sq_f32_u8`, `cosine_parts_f32_u8_scaled`, `cosine_parts_u8_u8_scaled`) auf AVX-512-VNNI bzw. verifizierte AVX2-Kernels verdrahten (0 Scalar-Fallbacks).
- **ARM64-NEON (`kernels/neon.rs`):** `batch_dot_u8_u8_x4_neon` (`vdotq_u32` mit `dotprod` auf R2, `vmull_u8` + `vpadalq_u16` auf R0 Cortex-A53), `cosine_parts_f32_u8_scaled_neon` und `cosine_parts_u8_u8_scaled_neon` streng **FMA-frei** (`vmulq_f64` + `vaddq_f64`, kein `vfmaq_f32`/`vfmaq_f64`) → bit-identische Top-`k`-Rankings über AVX-512, AVX2, NEON und Scalar (`EXP-4` unter `qemu-aarch64 -cpu max` und `-cpu cortex-a53`).
- **`distance.rs` & `// SAFETY:`:** `ValidatedVec<'a> { slice, norm_sq }` über `contextra_simd::validate_and_norm_sq` (Bitmaske `0x7F80_0000` + Norm in einem Pass); alle 17 fehlenden `// SAFETY:`-Kommentare in `dispatch.rs` (`95, 97, 99, 105..115, 1482..1484`) ergänzen.

---

## 6. `WS-3` — Phase 2: EU-Compliance, Kryptografie, `mlock`-Vault & alle 5 `B-55c`-Fixes (`F-04`)

### 6.1 `keys/subjects.kdb` (`B-300`, `D-203`)

- **On-Disk-Binärlayout (`2 × 65.536 B = 131.072 B` Ping-Pong-Slots, Little Endian, außerhalb von Daten-Backups, `mode 0600`):**
  - Header (`0..64`, AAD): `magic b"CTXKDB01"` (8), `version = 1` (4), `slot_index` (1), `flags` (1: `HW_ROOT_BACKED | HAS_RECOVERY_SLOT | HAS_OVERFLOW_SHARDS`), `reserved0` (2), `store_id` (16), `epoch_kek_id` (8), `generation` (8, `(generation & 1) == slot_index`), `entry_count` (4, `<= 1.021`), `ciphertext_len` (4, `entry_count * 64`), `boot_epoch` (8).
  - Schutz & Nutzdaten: `nonce` (12, `64..76`), `cmt4_commitment` (32, `76..108`), `reserved1` (4, `108..112`), `ciphertext_region` (65.376 B AES-256-GCM-SIV, `112..65488`), `aead_tag` (16, `65488..65504`), `slot_blake3` (32, `65504..65536`).
  - `KeyEntry` (`64 B` Klartext): `kind` (`1=StoreDek, 2=SubjectDek, 3=DocDek, 4=HoldDek`), `flags`, `reserved`, `dek_id: u32`, `id_hash: [u8; 16]`, `key_material: [u8; 32]`, `created_epoch: u64`.
- **3-Phasen-Epochen-Rotation & Crash-Recovery:** (1) Inaktiven Slot unter `KEK_{e+1}` schreiben + `fsync`; (2) atomarer Epochenwechsel `KEK_e -> KEK_{e+1}` in TPM2-NV/KMS/`keys.hdr`; (3) alten Slot mit `0x00` überschreiben + `fsync` + Zeroize. `SubjectKeyStore::open()` nullt bei Crash zwischen Phase 2 und 3 jeden inaktiven Slot mit `epoch_kek_id < active_epoch` + `fsync` vor Handle-Rückgabe. Overflow ab `> 1.021` Subjekten via `subjects-{shard:04x}.kdb`.

### 6.2 Ed25519-`DeletionProofV4` (`B-301`, `B-851`, `B-1002`)

- **Abhängigkeiten:** `ed25519-dalek = { version = "=3.0.0", default-features = false, features = ["fast", "zeroize"] }` (`BSD-3-Clause`, ohne `"std"`) + `curve25519-dalek = ">=5.1.0"` (behebt `RUSTSEC-2026-0620`, AVX-512-Bug auf `rustc >= 1.89`). Verifier nutzt ausschließlich `VerifyingKey::verify_strict`.
- **Kanonisches TLV (`270 B` bei 0 Ausnahmen, streng aufsteigende Tags `0x01..=0x0D`, unbekannte/fehlende/umsortierte Tags fail-closed):** `0x01` `version=4`, `0x02` `erasure_id(16)`, `0x03` `store_id(16)`, `0x04` `subject_hash(32)` (0 PII), `0x05` `gated_seq`, `0x06` `purged_seq`, `0x07` `key_epoch`, `0x08` `guarantee_flags`, `0x09` `timestamp_utc_ms`, `0x0A` `witness_merkle_root(32)`, `0x0B` `exceptions_blob`, `0x0C` `verifying_key(32)`, `0x0D` `signature(64)` über `b"CTX-DEL-PROOF-V4"` + TLVs `0x01..=0x0C`.

### 6.3 Krypto-Härtung (`B-302`, `B-303`, `B-500`) & `mlock`-Vault (`B-202`)

- **Argon2id (`SPEC §9.1` maßgeblich):** `Micro` `m = 19.456 KiB (19 MiB), t = 3, p = 1`; `Edge`/`Standard`/`Regulated` `m = 65.536 KiB (64 MiB), t = 3, p = 4` (ältere v1-Header mit `p = 1` bleiben abwärtslesbar).
- **AES-256-GCM-SIV + 32-B-`CMT-4`:** `CMT-4 = BLAKE3_keyed(DEK, "CTX-COMMIT-V1" + nonce + aad + tag)`, ortsunabhängige `AAD = store_id(16) + subject_id_hash(16) + key_epoch(8) + dek_id(4) + record_kind(1)`; harte Rotation ab `2^30` Nachrichten.
- **`B-500`:** Jeder Klartext-`DocKey` in Katalog und `erasure/journal.rs` wird durch `BLAKE3_keyed(catalog_mac_key, tenant_id + col_id + doc_key)` ersetzt.
- **`contextra-sys/src/vault.rs` (`B-202`):** `may_depend_on = []` bleibt gewahrt (eigener Fehlerenum `SysVaultError`, Konstante `MAX_LOCKED_VAULT_BYTES = 524_288` per Test gegen `contextra-types` abgeglichen). `mmap(MAP_PRIVATE | MAP_ANONYMOUS)` + `madvise(MADV_DONTDUMP)` + `mlock` (nie `mlockall`); `Drop`: `write_volatile`-Zeroize + `compiler_fence(SeqCst)` + `munlock` + `munmap`. Bei knappem `RLIMIT_MEMLOCK`: `Micro`/`Edge`/`Standard` degradieren dokumentiert (`DegradedSignal::VaultUnlocked`), `Regulated` fail-closed.

### 6.4 Alle 5 `B-55c`-Fixes

1. `StoreErasureKernel::seal` (`erasure/mod.rs`): `let clock = Arc::clone(&*self.clock.read());` vor `scan_and_prune_quarantine` und `drain_pending` droppen; `sync_dir`-Fehler fail-closed propagieren (`ErasureIoStage::QuarantineSyncDir`).
2. `quarantine_first_seen` (`erasure/mod.rs`): persistente monotone `(boot_epoch, boottime_ns)` im Dateinamen (`q-{boot_epoch:08x}-{boottime_ns:016x}-{id}.quar`).
3. `PendingDelete::retry_until_drained` (`erasure/pending.rs`): `Arc<(Mutex<PendingState>, Condvar)>` mit `stop: bool` und Backoff `100 ms..30 s`; nach 5 s Timeout typisiertes `EraseOutcome::PendingUnlink { outstanding_files }` (`EraseStage::ErasePending`) **ohne** `DeletionProofV4`.
4. `is_replaced_sync_open` (`io_seam.rs`): produktiv in `StoreIo::open_existing` und nach `rename` verdrahten.
5. `LsmStorage::open_with_env(cfg, StoreEnv)`: injiziertes `Vfs` für deterministische `FaultVfs`-`sync_dir`-Tests (`B-55d`).

---

## 7. `WS-4` — Phase 3: `Single-Truth-8R` Store-Reduktion, `MANIFEST` v3, Lethe/FADE-Compaction, Kernel-Detection & `ENOSPC`

### 7.1 `D-194`-Dreischritt & PII-freies SST-KV-Schema (`lsm/catalog_kv.rs`)

- `STORE_FORMAT = 8`, `CURRENT_MANIFEST_VERSION = 3`, Pflicht-Flag `INCOMPAT_SINGLE_TRUTH_8R = 0x0001`. Ältere `MANIFEST` v1/v2 werden fail-closed mit `UnsupportedStoreVersion` abgelehnt.
- **Big-Endian-KV-Präfixe:** `0x01` Systemmetadaten (`subject_id == 0`), `0x02` Collection & `ModelFingerprint`, `0x03` `SourceRecord`, `0x04` `DocumentManifest` (`keyed_doc_hash`, Payload unter Subject-DEK), `0x05` `ChunkRecord` (`col_id + gen_id + slot_id`, bedient Single-Pass-Rebuild & `StoreRescoreReader`), `0x06` Sichtbarkeits- & Slot-Tombstones (`16 B`).
- **Dreischritt:** `C4.1` Einführen (`manifest/v3.rs`, `catalog_kv.rs`, `fade_footer.rs`, `compaction/fade.rs`) → `C4.2` Umschalten + `use_mmap` aus allen 8 Dateien entfernen → `C4.3` Löschen (`csg2.rs`, `segment_merge.rs`, `purge_segments.rs`, `catalog_state.rs`, `segments.rs`).

### 7.2 Atomares `MANIFEST` v3 & `DurableFileWitness`

- **Fixed Header (`0..64`):** `magic b"CMAN0003"` (8), `store_format = 8` (4), `manifest_version = 3` (4), `generation: u64` (8), `store_id: [u8; 16]` (16), `profile_id: u32` (4, via `TryFrom`), `incompat_flags: u32` (4: `SINGLE_TRUTH_8R | ENCRYPTED | SUBJECT_DEK | FADE_COMPACTION | BLOB_V6_ACTIVE | LATEST_VALUE_REG`), `visible_seq: u64` (8), `erased_through_seq: u64` (8).
- **Anchor Block (`64..128`):** `wal_checkpoint_seg_id`, `wal_checkpoint_offset`, `wal_checkpoint_seq`, `boot_epoch`, `last_boot_id(16)`, `epoch_kek_id`, `sst_entry_count: u32`, `ext_tlv_count: u32`.
- **`SstManifestEntry[N]` (`128 B` je Eintrag):** `sst_id: u64` (`sst-{id:016x}.sst`, nie wiederverwendet), `level: u8`, `flags: u8`, `reserved: u16`, `tombstone_count: u32`, `file_len: u64`, `min_seq`, `max_seq`, `min_tombstone_seq`, `oldest_tombstone_boot_ns`, `blake3_digest: [u8; 32]`, `min_key_prefix: [u8; 20]`, `max_key_prefix: [u8; 20]`.
- **Extension-TLVs (`tag: u16 + flags: u16 + len: u32 + val`):** `0x0001` `IndexCacheRef`, `0x0002` `BlobV6FileEntry`, `0x0003` `LatestValueRegister` (1.1), `0x0004` `PendingDeleteEntry`.
- **Trailer (`64 B`):** `mac_m: [u8; 32]` (`BLAKE3_keyed("CTX-MAN-MAC-V3", Store-DEK)` bzw. `0`) + `hash_h: [u8; 32]` (`BLAKE3-256` über `0..EOF-32`).
- **`DurableFileWitness` (`INV-PUB-1`):** Nur konstruierbar nach `fdatasync(file)` UND `sync_dir(parent_dir)`. Publikation: `MANIFEST.{gen:016x}.tmp -> pwrite -> fdatasync -> rename -> sync_dir`; jedes `EIO` setzt atomar `Poisoned` (0 weitere `fsync`s).

### 7.3 Lethe/FADE-Tombstone-Compaction auf `SSTable V5`

- Metaindex-Block `"ctx.fade.v1"`: **10-Bit-Cache-Line-Blocked-`subject_bloom`** (`~0,8 %` FPR) + fixer **96-B-`FADE1`-Trailer** (`magic b"FADE0001"`, `version = 1`, `flags`, `total_entries`, `tombstone_count`, `min/max_tombstone_seq`, `oldest_tombstone_boot_ns`, `subject_bloom_offset/len`, `subject_count`, `subject_epoch_min`, `trailer_blake3_128`).
- **Geometrische Level-TTL (`L = 4`, `T = 10`):** `d_i = D_th * ((T - 1) * T^(i-1)) / (T^(L-1) - 1)` → `Regulated` (`24 h`): `13,0 min / 2,16 h / 21,62 h`; `Edge`/`Standard` (`168 h`): `90,8 min / 15,14 h / 151,35 h`.
- **Vier Trigger:** (a) FADE-Level-TTL abgelaufen, (b) `tombstone_count / total_entries >= 0,20` (`TOMBSTONE_COMPACT_DENSITY_BPS = 2_000`), (c) aktives `erase(..., Purged)` mit Treffer im `subject_bloom` oder `subject_epoch_min < active_epoch`, (d) `space_free_pct < 15 %` bei `dead_ratio >= 0,25`.
- **Profil-Kappen & Reserve (`SPEC Anh. A`):** `MAX_FILE_BYTES = 4 / 16 / 64 MiB`, `ERASE_RESERVE_MIN = 20 / 72 / 264 MiB` (`Micro / Edge / Standard+Regulated`).

### 7.4 Laufzeit-Kernel-Feature-Detection (`contextra-sys/src/capabilities.rs`)

Echte Syscall-Probes auf temporärer 8-KiB-Datei bei `open()` (kein `uname`-Parsing):
- `rwf_dsync` (≥ 4.7), `rwf_dontcache` (≥ 6.14 → sonst `POSIX_FADV_DONTNEED`, wichtig für JetPack 6.x Linux 5.15 & JetPack 7.x Linux 6.8), `rwf_atomic` (`STATX_WRITE_ATOMIC` + `unit_min <= 4096 <= unit_max` → sonst Prüfsummen-Frames), `falloc_write_zeroes` (≥ 6.17 → sonst `fallocate(0)` + Prezero), `dio_mem_align`/`dio_offset_align` (`STATX_DIOALIGN` ≥ 6.1 → sonst `4096`), `ext4_data_journal` (`/proc/mounts` → fail-closed ablehnen), `SealedReadMode::{ODirectS3Fifo, BufferedNoCache}` (nach `EXP-3`).
- Niemals `O_DIRECT | O_CREAT` kombinieren; CoW-/Overlay-/Virtio-/Tmpfs-FS fail-closed ablehnen (`allow_cow_fs` nur in `Standard` ohne `INV-ENOSPC-1`).

---

## 8. `WS-5` — Phase 3: Synchrone Store-Architektur (`0 tokio`, `0 ahash`, `0 rand`), Sync-Ports & `RankedMutex`

### 8.1 `CommitActor` (`std::thread`) & `0-unsafe`-`CommitTicket`

- Genau zwei benannte `std::thread::Builder`-Threads: `ctx-commit` (Lanes `P0`–`P3`, `AdaptiveBatchPolicy`, `write_buf.shrink_to`) und `ctx-maint` (Flush, FADE-Compaction, `PendingDelete`, gedrosselt via `IoRateLimit`).
- `CommitTicket`: `Arc<AtomicBool>` (Fast-Path `Acquire`) + `Arc<(Mutex<TicketSlot>, Condvar)>` (`RANK_TICKET = 80`), implementiert synchrones `wait`/`wait_timeout` UND `core::future::Future` via `std::task::Waker` — `0 tokio`, `0 futures`, `0 unsafe`. `Condvar::notify_all` und `Waker::wake` stets **außerhalb des Locks**.

### 8.2 `tokio`-Entkopplungsmatrix (33 Prod-Dateien, 150 Prod-Refs, 209 `async fn`)

| `tokio`-Konstrukt (Prod-Refs) | Deterministischer Sync-Ersatz in Ring 1 (`0 tokio`) |
| --- | --- |
| `tokio::task::spawn_blocking` (36) | Direkter synchroner Aufruf in `ctx-commit`/`ctx-maint` bzw. Aufrufer-Thread (Ring 3 nutzt `ComputePool`) |
| `tokio::time::sleep` / `interval` / `Instant` (16) | `Condvar::wait_timeout` auf Stop-Signal + injizierter `Clock`/`BootClock`-Port |
| `tokio_util::sync::CancellationToken` (13) | `CancelFlag(Arc<AtomicBool>)` + `Condvar`-Notify |
| `tokio::sync::Notify` (11) | `Arc<(Mutex<bool>, Condvar)>` (zustandsbehaftet, kein Lost-Wakeup) |
| `tokio::select!` (10) | Event-Loop auf `std::sync::mpsc` / `Condvar` mit typisiertem `ActorCmd`-Enum |
| `tokio::sync::Mutex` / `RwLock` (10) | `RankedMutex<T, RANK>` / `RankedRwLock<T, RANK>` |
| `tokio::sync::watch` (7) | `SeqWaiter` (`AtomicU64` + `Mutex<Vec<Waker>>` + `Condvar`) |
| `tokio::task::consume_budget` (5) | Kooperatives `stop: &dyn Fn() -> bool` + `IoBudget` Token-Bucket |
| `tokio::spawn` (4) | 2 langlebige `std::thread::Builder`-Threads (`ctx-commit`, `ctx-maint`) |
| `tokio::fs` (1) | Synchrone `Vfs`/`StoreIo`-Implementierung |

Zusätzlich: `ahash` (`erasure/gate.rs`, `sstable/block_cache.rs`) → `DetMap`/`BTreeMap`; `rand` (`key_source.rs`) → injizierter `Rng`-Port; `memmap2` entfernen.

### 8.3 Compile-Time-`RankedMutex` (Rust `1.89.0` stabil)

Inline `const { assert!(RANK > HELD, "INV-LOCK-1: Lock-Rang muss strikt steigen") }` in `RankedMutex::lock(&self, _held: &mut LockScope<HELD>)`. Konsolidiertes `LOCK_INVENTORY` für `Single-Truth-8R`:
`0 ROOT -> 5 DOC_STRIPES (Engine) -> 10 LANES -> 20 FLUSH_COMPACT -> 30 MANIFEST (einzige Disk-I/O-Sperre im Store) -> 40 VIEW (Prod lockfrei via ArcSwap) -> 50 KEYS -> 60 PINS -> 65 PENDING_DEL (0 Lock über I/O) -> 70 CACHE_SHARD -> 80 TICKET`.

### 8.4 Synchrone Ports, `contextra-text`/`vector`-Entkopplung & `deny.toml`-Abschluss

- `contextra-ports` (`B-152`): `KvRead`, `KvCursor`, `CommitSink`, `IndexCache`, `BackupSource`, `Vfs::fs_class`.
- `contextra-text` (`B-405`): Umstellung auf `IndexCache` + `KvRead`; `futures = "0.3"` und alle 209 `async fn` entfernen.
- `contextra-vector` (`B-356`): Persistenz über `IndexCache`; Kante `contextra-vector -> contextra-sys` inkl. `MmapIndex` entfernen.
- `contextra-engine` (`B-713`) → `B-153` löscht Legacy-`StorageEngine` (27 `BoxFuture`-Methoden), `KvPair`, `FrozenViews`, `txn/buffer.rs`.
- `deny.toml`: alle 5 `TRANSITION E29`-Zeilen vor `2027-04-30` streichen; `B-951` prüft `0 tokio`/`futures`/`ahash`/`rand`/`async fn`/`use_mmap`/`u64::MAX`-Sentinels in Ring 0/1.

---

## 9. `WS-6` — Phase 4: Verifikation, Crash-Matrizen, Sanitizer & revidierte Abnahme (`F-13`)

- **3-Backend-Fassade (`B-903`):** `std` / `contextra_loom` (`loom 0.7.3`) / `contextra_shuttle` (`shuttle 0.9.x`, MSRV `<= 1.89.0` lokal prüfen) mit `compile_error!` bei Doppelaktivierung; reduzierte Shards (`SHARD_COUNT = 2`, `STRIPES = 4`); Loom auf `CommitTicket`, `ReadGate`, `BudgetLedger`, `SnapshotRegistry`, `ViewSlotCell`, `PendingDelete`; Shuttle-PCT (2.000 Läufe) auf `CommitActor` + `MaintActor`; 2 `unused_imports`-Warnings in `io_seam.rs` beseitigen.
- **10-GB-RAM-taugliches `AB-2`:** Ausschließlich cgroup v2 `MemoryMax=6G` (nie `ulimit -v`, da ASan 16+ TB virtuellen Adressraum mappt), `MemorySwapMax=0`, `CARGO_BUILD_JOBS=2`, `-- --test-threads=2`, strikt **target-weise sequenziell** über alle 13 Store-, 19 Engine- und 15 Vector-Targets; ASan `quarantine_size_mb=16:detect_leaks=1`, TSan `history_size=4:halt_on_error=1`; Miri (`B-542`) auf `InMemoryVfs`-Partition (`--lib`, `>= 50` Tests, `< 180 s`, Stacked + Tree Borrows).
- **`AB-3` & `AB-4`:** LazyFS `>= 300` Zyklen (`150× clear-cache + SIGKILL`, `100× before rename MANIFEST`, `50× torn-op` auf `MFW5`, `>= 3.500` ACKs, 0 Verluste); `dm-log-writes` (`--check fua` + `e2fsck -fn`); `dm-flakey` `error_writes` (`fsyncgate`-Beweis: `Poisoned`, 0 Folge-`fdatasync`s, `reload_cold()` per `O_DIRECT`); 100 % volles Loopback-`ext4` (`B-50c`: `64 MiB` Micro, `256 MiB` Edge); `AB-4` (10 × 100k × 384d Soak + `doctor`); `B-900` (`c1`–`c7`); vor Feldfreigabe `EXP-H1` (1.000 physische Stromtrennungen auf `R0`/`R2`).

---

## 10. `WS-7` — Phase 4: Gates, Hygiene, Edge-Security, Lizenz & Normen-Diffs (`F-14`, `W-03`, `W-04`)

- **API-Gate (`B-952`):** 14 interne `pub fn` in `contextra-vector` auf `pub(crate)` zurückstufen (`126 -> 112 <= 120`); `registration_gate.rs` durch `syn`-AST-Gate (Stable PR) + `cargo-public-api` & `cargo-semver-checks` (Nightly) ersetzen.
- **`0` Test-`unsafe` außerhalb der Inseln:** Alle 16 Test-`unsafe` (`contextra-text/tests/alloc_profiler.rs`, `contextra-vector/tests/{hnsw_alloc,flat_alloc,registration_gate}.rs`) durch `contextra_sys::counting_alloc::CountingAlloc` bzw. `B-952` beseitigen.
- **Aufräumen:** `B-102` (`types` Pub-Budget `<= 150`), `B-100` (Konstanten-Zentralisierung `R-14`), `B-150`, `B-44e` (`clippy.toml` Random-Seed-Verbot).
- **Edge-Security & Betrieb:** `B-650` (`EndpointPolicy::LocalOnly` auf aufgelöster `SocketAddr::ip().is_loopback()`, 0 Redirects), `B-600`–`602` (`PdfExtractor` `ResourceBudget`, Feature `ingest-office`, `ChunkLimits::for_profile`), `B-203`/`B-852` (`contextra doctor`), `B-750` (`Contextra::quiesce`), `B-26` (`reembed`), `B-101` (`size_of::<ContextraError>() <= 24`).
- **Dual-Licensing & EU CRA (`B-30`):** Nur auf ausdrückliche Besitzer-Freigabe: `AGPL-3.0-only OR LicenseRef-Contextra-Commercial`, `LICENSE-AGPL`/`LICENSE-COMMERCIAL`/`LICENSE-EVAL`, CycloneDX-1.6-SBOM (`cargo cyclonedx --spec-version 1.6 --format json --all`).

---

## 11. `WS-8` (1.1-Anker) & Bedingter Anhang `Blob-V6`

### 11.1 `WS-8` — Minimal-additive 1.1-Anker in Release 1.0 (0 Breaking Change)

- `FusionMode::{WeightedRrf, ConvexCombination}` (`#[non_exhaustive]`, `ConvexCombination` liefert in 1.0 `UnsupportedFeature`) + optionales `RetrievalConfidenceFeatures` in `SearchResponse`.
- `_ctx.`-Präfix reserviert, `CommitLane` (`P0`–`P3`), `BootClock::boot_uuid()`, `FfiStatusCode` (`#[repr(i32)]`), `MANIFEST` v3 Extension-TLV `0x0003` (`LatestValueRegister`).
- **Sicherheitsvorgabe für `B-46` (`rtrb`):** Wegen `RUSTSEC-2026-0274` (Double-Free/UAF in `rtrb::ReadChunk::commit` bei Drop-Panic) darf `B-46` nur eine gepatchte `rtrb`-Version nutzen (`cargo audit` 0 Advisories) UND erzwingt `const { assert!(!core::mem::needs_drop::<P0QueueItem>()) }`.

### 11.2 Bedingter Anhang: Escape-Hatch `Blob-V6` (Value-Separation auf `SSTable V5`)

Wird **ausschließlich** aktiviert, wenn `EXP-1` auf `Single-Truth-8R` eine reale Block-WA `>= 6,0×` (`grp = 1`, 2–3 KiB) bei bestandenem `AB-6` zeigt (Stop-Loss `<= 9 PW`; sonst `0` LoC):
- Dateiformat `blob-{blob_file_id:016x}.ctxb`: 4.096-B-Header (`magic b"CTXBLB06"`, `version = 6`, `store_id`, `blob_file_id`, `min_seq`, `boot_epoch`, `header_blake3`), 8-B-ausgerichtete Blob-Records (`40 B` Kopf `b"BLB6"` + optional `48 B` `nonce`/`cmt4` + Chiffrat + `16 B` Tag), 64-B-Footer (`b"CTXBLFE6"`, `footer_blake3`).
- `BlobRef` (`48 B`, `tag = 0xB6`) in `SSTable V5` für Werte `>= 1.024 B`; Publikation nur per `DurableFileWitness` im `MANIFEST` v3 (TLV `0x0002`, `INCOMPAT_BLOB_V6_ACTIVE`); QD4-Batch-Prefetch in `KvCursor`; FADE-Blob-GC ab `garbage_ratio >= 0,30` oder `erase(..., Purged)` ohne `Subject-DEK`, `unlink + sync_dir` nach `FileLease::is_released()`.

---

## 12. Geordneter Commit-by-Commit-Ausführungsplan (Phase 0 bis Phase 4)

Gesamtumfang (ohne bedingtes `Blob-V6`): **`+14.580 neu / ~11.650 geändert / -12.798 gelöscht` LoC** (`contextra-store/src` schrumpft netto um **`-6.608 Prod-LoC`** auf `29.342 Prod-LoC`), **`68–95 h`** Mindest-Mess-/Testlaufzeit, **15,0–24,0 Solo-PW** `[S]`.

| Phase | Commit-Slice | Vorbedingung | Delta LoC (neu / geänd. / gel.) | Go / No-Go-Gate | Abbruch- / Umkehrregel |
| --- | --- | --- | --- | --- | --- |
| P0 | `C0.1`–`C0.3` | HEAD `82611d4` | `+130 / ~350 / -110` | `6/6 checks`, `0` yanked, `0` Clippy/Arch-Fehler | Blocker sofort beheben; kein `C0.4` bei roter CI |
| P0 | `C0.4`–`C0.6` | `C0.3` | `+1.020 / ~480 / -130` | `0` Swap, `M4`/`M7`/`EXP-1`/`EXP-2`/`EXP-3` `VALID` | `EXP-1` SST-only `>= 6,0×` UND LazyFS `>= 2` Defekte → sofort `O2` |
| P1 | `C1.1`–`C1.3` | `C0.6` | `+1.530 / ~950 / -430` | Edge RAM `<= 220 MiB`, Settle `<= 10 s`, Recall `>= 0,95` | Recall `< 0,95` → Rescore `3k -> 5k` |
| P1 | `C1.4`–`C1.6` | `C1.3` | `+1.420 / ~890 / -190` | Clean-Open `<= 50 ms`, Crash-Open `<= 500 ms`, `F-01` & `B-950` grün | Cache-Miss darf nie ACL/Taint leaken (`Z-9` Rot-Probe) |
| P1 | `C2.1`–`C2.3` | `C0.3` (parallel) | `+780 / ~410 / -140` | `0` Scalar-Fallbacks AVX-512/NEON, Cross-ISA SHA-256 bitgleich | 1-Bit-Divergenz → Kernel-Fix vor Phase 2 |
| P2 | `C3.1`–`C3.5` | `C1.6` | `+2.480 / ~960 / -310` | `subjects.kdb` 3-Phasen-Crash grün, Proof v4 `verify_strict`, 5× `B-55c` | `mlock`-Fehler auf `Regulated` bleibt fail-closed |
| P3 | `C4.1`–`C4.5` | `C3.5`, `C0.6` Go | `+2.040 / ~2.150 / -7.138` | `CSG2`/`ACT7`/`use_mmap` 0 LoC, 100 Erases `<= 5 s`, Block-WA `< 6,0×` | Phase 3 `> 10 PW` → `O2`; `WA >= 6,0×` & `AB-6` PASS → `Blob-V6` |
| P3 | `C5.1`–`C5.4` | `C4.5` | `+1.680 / ~3.420 / -3.490` | `0 tokio`/`futures`/`ahash`/`rand` Ring 0/1, `store/src <= 30.000 Prod-LoC` | `TRANSITION E29` zwingend vor `2027-04-30` schließen |
| P4 | `C6.1`–`C6.4` | `C5.4` | `+1.540 / ~680 / -220` | `AB-1`–`AB-6` revidiert 100 % grün, Miri `< 180 s`, `0` verlorene ACKs | `>= 2` strukturelle Defekte am eingefrorenen 8R-Prüfling → `O2` |
| P4 | `C7.1`–`C7.5` | `C6.4` | `+1.620 / ~1.190 / -640` | `0` Test-`unsafe`, `syn`-Gate grün, CDX 1.6 & Normen-Diffs 100 % grün | `B-30`-Lizenzwechsel nur nach expliziter Besitzer-Freigabe |
| P4 | `C8.1`–`C8.2` | `C7.5` | `+340 / ~180 / -0` | 1.1-Anker kompilieren ohne Breaking Change (`size_of(Error) <= 24`) | Rein additiv; kein 1.1-Feature-Creep vor 1.0-Tag |
