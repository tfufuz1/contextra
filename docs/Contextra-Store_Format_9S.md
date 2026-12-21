# Contextra-Store Format 9S: Bedingter Fallback (`O2`) — Quellenbasierte Implementierungsspezifikation

> **Status (2026-12-21, [`D-211`](entscheidungen/D-211-single-truth-8r-architekturentscheid.md)):** **Bedingter Fallback (`O2`), derzeit NICHT aktiv.** Die verbindliche 1.0-Zielarchitektur ist **`O7 — Single-Truth-8R`** (spezifiziert in [`docs/SPEC-IMPL-8R.md`](SPEC-IMPL-8R.md)). Dieses Dokument bleibt vollständig erhalten und wird **ausschließlich** dann aktiviert, wenn eine der harten Umkehrbedingungen aus `D-207 §1.5` / `D-211` eintritt (`EXP-1`-Block-WA `≥ 6,0×` UND `AB-6` FAIL; oder `≥ 2` strukturelle Defekte am eingefrorenen `Single-Truth-8R`-Prüfling unter LazyFS/`dm-log-writes`; oder Phase-3-Aufwand `> 10 PW`). Vor Eintritt einer Umkehrbedingung entsteht **kein** Format-9S-Code.

## 1. Executive Summary

Für die Ablösung bzw. strukturelle Reduktion des Speicherkerns `contextra-store` (Ist-Stand `STORE_FORMAT = 8`, Commit `587146b38`: 38.393 Produktions-LoC bzw. 45.939 Zeilen `src/` inkl. Inline-Tests in 95 Dateien, 494 `pub fn` (inkl. `pub async fn`/`pub const fn`), 118 `pub`-Typen, 42 `pub mod`, 12 direkte externe Produktions-Abhängigkeiten inkl. `tokio`) wird **Option R2 — „Format 9S“ (Format 9 reduziert + Crate-/Container-Verschmelzung)** empfohlen, vorbehaltlich des verbindlichen Stage-Gates `B-539` (`AB-1`…`AB-6` gemäß `D-207` §1.5) `[docs/SPEC.md §5.8]` `[D-207 §1.5]`. Ein einziges anfügendes Wert-Log bildet die alleinige Datenwahrheit; ein zweistufiger Zeigerindex (Ein-Schreiber-Zeigertabelle + höchstens vier Delta-Schlüsselläufe und eine Basis) trennt Schlüssel und Werte; ein 2 × 4-KiB-Ping-Pong-Superblock (`store.sb`) ersetzt `MANIFEST` und `rename` als einzigen atomaren Publikationspunkt; Text-, Vektor-, Metadaten-, Sichtbarkeits- und Graph-Indizes werden über den Port `IndexCache` als verlustfrei neu bildbarer Cache behandelt `[D-207 §1.3, §2.1]`. Die Verschmelzung integriert das produktiv ungenutzte Crate `contextra-checkpoint` (Fan-in = 0) in `contextra-store::backup` (`BackupSource` mit `E-9`-Tombstone-Restore-Sperre), vereint alle vier Segmentarten auf einem einheitlichen 4-KiB-Containerformat (zwei Dateipräfixe `log-`/`idx-` nach `D-207` Abschnitt 3.6), entfernt `tokio`, `tokio-util`, `ahash`, `rand`, `parking_lot` und `serde` vollständig aus Ring 1 und eliminiert rund 60 % der Linux-Syscall-`unsafe`-Blöcke in `contextra-sys` über `rustix 1.1.6`. Zugleich bildet Format 9S sieben funktionale Kernfunktionen vollständig ab und vermeidet sechs typische Rust-1.89-Kompilier- bzw. Verifikationsfehler (§2.4; u. a. Anbindung von `CommitApplier`, `KeyVersion`-OCC, `RetentionPin`, 5-stufiges `EraseStage`, Loom-instrumentiertes `ViewCell`, `XXH3-64`-Hot-Path-Erhalt und `ed25519-dalek 3.0.0`-Feature-Bereinigung). **Sofortbefund unabhängig von der Architekturwahl:** `Cargo.lock` pinnt zwei auf crates.io zurückgezogene (_yanked_) Pakete (`serde 1.0.229` samt `serde_core`/`serde_derive` sowie `pin-project-lite 0.2.17`, zurückgezogen am 2026-12-04), die vor jedem weiteren Schritt per Lockfile-Update zu bereinigen sind, damit `cargo deny check` grün bleibt.

  

|**Kennzahl**|**Ist (`Format 8`, `587146b38`)**|**Soll (`Format 9S`, Option R2)**|**Veränderung / Evidenz**|
|---|---|---|---|
|Produktions-LoC `contextra-store` (`src/` gesamt)|38.393 Prod-LoC (45.939 inkl. Inline-Tests) `[V]`|**14.780 Prod-LoC** (Korridor 13.400–16.200) `[H]`|**−62 %** Prod-LoC (−68 % vs. `src/` gesamt) + −788 Prod-LoC (`-checkpoint`)|
|Quelldateien in `contextra-store/src`|95 Dateien `[V]`|**18 Dateien** `[H]`|**−81 %**; keine Monolithen > 1.560 LoC|
|Öffentliche Oberfläche (`pub fn` Kern / `pub`-Typen / `pub mod`)|494 / 118 / 42 `[V]`|**≤ 45 Kern-****`pub fn`** (~~90 inkl.~~ ~~`DynStore`~~~~-Spiegel & Accessoren) / **~~62 Typen** / **0 interne** **`pub mod`** `[Soll]`|**−81 % bis −91 %** **`pub fn`**, flache Re-Exports in `lib.rs`|
|Store-Ports (`StorageEngine` → neue Ports)|27 async `BoxFuture`-Methoden, 26 Test-Doubles `[V]`|`KvRead` (3) + `KvCursor` (2) + `CommitSink` (1) = **6 Methoden** + `IndexCache` (3) + `BackupSource` (2); **1** **`MemStore`** `[Soll]`|**−78 %** Kern-Port-Methoden; **26 → 1** Test-Double|
|Direkte externe Produktions-Deps (`contextra-store`)|12 (inkl. `tokio`, `tokio-util`, `ahash`, `rand`, `parking_lot`, `serde`) `[V]`|**6** (`arc-swap`, `blake3`, `bytes`, `crc32fast`, `thiserror`, `tracing`; `twox-hash` via `-types`) `[Soll]`|**−50 %** direkt; 0 `tokio`, 0 `unsafe`, 0 Zufalls-Hash|
|Geräte-Schreibverstärkung (`N = 1.871–3.072 B`, verschlüsselt)|~6,0–6,1× real bei `grp = 1` (38,8× war Large-Folio-Artefakt) `[V]`|**1,62–3,07×** bei `grp = 16` + 20 % Churn (`1,84×` HW-Zero / `3,07×` Prezero bei `1.871 B`) `[H]`|**−50 % bis −70 %**; Achtung: `N = 200 B, grp = 1` liegt bei 21,6–42,1× ohne Coalescing|
|Kaltstart Clean / Crash (10.000 Chunks, `Edge`/`Standard`)|301–491 ms Clean / 2.758 ms Crash-Open (warm) `[V]`|**≤ 15 ms Kern / ≤ 50 ms Produkt Clean**; **≤ 500 ms Crash-Open** (Kaltcache) `[P]`|Index-Caches (`covered_seq`) + paralleles `ComputePool`-Replay|
|RAM @Vollausbau (`Edge` 100k × 384 d; `Micro` 50k)|101 MiB @10k; 131 MiB @30k×128 d; 100k ungeprüft `[V]`|**≤ 220 MiB Ziel / ≤ 250 MiB Gate** (`Edge` 332/450 MiB Pool); **≤ 112 MiB** (`Micro`) `[P]`|SQ8+HNSW real 55,7–56,5 MiB, `O_DIRECT` + `Reservation<'_>`|
|Löschkosten (`Purged`, 1 Dokument @30k–100k)|O(Segmentgröße): ~19,4 MiB `CSG2`-Rewrite je Erase `[V]`|**O(1) DEK-Widerruf (****`CryptoErased`****)** + **O(betroffene Bytes)** gebündelte FADE-Umlagerung (`Purged`) `[P]`|100 Erases @30k ≤ 5 s; 0 Byte-Reste in beiden `verify-erased`-Stufen|

Die folgende Übersicht verdichtet die Struktur- und Modulreduktion gegenüber der Referenz `fjall + lsm-tree` (~19.700 SLoC gesamt).

  

Die fünf wichtigsten Risiken dieses Entwurfs liegen in der Zielhardware-Semantik, im 4-KiB-Schreibverhalten bei Kleinstrecords, in der `O_DIRECT`-Kaltleselatenz auf eMMC, im Neubau-Umfang und in der Lieferkette. Erstens ist das reale `fsync`/FUA-/Write-Cache-Verhalten auf Cortex-A-eMMC (R0) und Jetson Orin NVMe (R2) mangels Zielhardware noch ungeprüft (`r1_confirmed = false`); dies wird durch `EXP-1`/`EXP-2` vor Welle 1 und 1.000 physische Stromtrennungen vor Feldfreigabe abgesichert. Zweitens verursacht die 4-KiB-Ausrichtung bei ungebündelten 200-Byte-Robotik-Events (`grp = 1`) 21,6–42,1× Geräte-WA; Gegenmaßnahmen sind `LatestValue`-Register, P0-Coalescing, `upsert_batch` und das Nullungs-Experiment `EXP-1`. Drittens drohen auf halb-duplexem eMMC beim Top-`3·k`-Rerank höhere `O_DIRECT`-Kaltlatenzen; daher bleibt `f32`-Disk-Rerank im `Micro`/L1-Pfad deaktiviert und `EXP-3`/`M5` definiert den formatneutralen Rückfall auf `pread + RWF_DONTCACHE` (> 1,3× p99). Viertens trägt ein Neubau das Risiko von Scope-Drift — abgesichert durch den harten Welle-1-Stop-Loss (9.000 neue LoC, max. 3 Korrekturrunden) und die dokumentierten Rückfallpfade F1 (Format 8 härten) sowie F2 (`redb 5.0.1` nur für Hash-Zeiger). Fünftens gefährden _yanked_ oder verwundbare Dritt-Crates (`serde 1.0.229`, `pin-project-lite 0.2.17`, `curve25519-dalek ≤ 5.0.0`, `rtrb < 0.3.5`) die Compliance — gelöst durch sofortige Lockfile-Bereinigung und strikte Mindestversionen.

  

---

## 2. Verifikation der Ist-Befunde

### 2.1 Prüfung der Schnittstellen-Befunde S-01 bis S-18

Jeder der 18 statischen Befunde wurde direkt am Quelltext (Commit `587146b38`) verifiziert und in ein konkretes Signatur-Delta für Format 9S überführt.

  

|**ID**|**Status**|**Code-Beleg & Korrektur**|**Konkrete Wurzelkorrektur (Signatur-Delta)**|
|---|---|---|---|
|**S-01**|**Bestätigt**|`StorageEngine` hat exakt **27 Methoden** mit `BoxFuture` (`D-207 §3.2` zählte veraltet 25) `[contextra-ports/src/storage.rs]`. `supports_ssi_tracking()` liefert in `LsmStorage` hart `false`, dennoch implementieren alle 29 Treffer (1 `LsmStorage`, 1 `TenantScopedStorage`, 1 `InMemoryStorageEngine`, **26 Test-Doubles**: 20 `text`, 3 `graph`, 2 `testkit`, 1 `store`-Test) SSI-Signaturen `[lsm/ops.rs#L65]`.|Streichung von `StorageEngine` in Welle 4; Ersatz durch synchrone Traits `KvRead` (3 Methoden: `seq`, `get`, `cursor`), `KvCursor` (2: `advance`, `seek`) und `CommitSink` (1 Pflichtmethode `submit_opaque` + Standard-Impl `commit_opaque_blocking`); **1** gemeinsamer `MemStore` + `assert_kv_read_and_sink_conformance` in `contextra-testkit`.|
|**S-02**|**Bestätigt**|`contextra-store` exportiert **494** **`pub fn`****, 118** **`pub`****-Typen, 62** **`pub const`****, 42** **`pub mod`** (663 Nicht-Modul-Items); **82 von 118** `pub`-Typen werden außerhalb des Stores nirgends referenziert, nur 27 im Prod-Code anderer Crates. Konsumenten nutzen nur ~10 `LsmStorage`-Methoden (`pin_current` ×8, `submit_commit` ×3, `watch_visible_seq`, `erasure_kernel`, `compact_collection`, `open_report`, `close`, `is_closed`, `clock`, `get_*`/`scan_prefix_*`) `[collection/mod.rs]`.|Alle 17 internen Module werden privat (`mod`); `lib.rs` re-exportiert flach die Kern-API (≤ 45 Kern-`pub fn` auf `Store<P>`, `Snapshot`, `ScanCursor`, `LogScan`, `CommitTicket`, `SeqWaiter`, `BudgetLedger`; ~62 `pub`-Typen, 0 interne `pub mod`).|
|**S-03**|**Bestätigt**|`record.rs` (937 Z.: `ChunkRecord`, `DocumentManifest`, `ManifestSource`, `UpsertPlan`, `StagedDocumentManifest`, `RecordFlags`, `MetadataScalar`, `record_key`, `manifest_key`) wird 20+ Mal aus `contextra-engine` und `contextra` importiert — direkte Schichtinversion `[contextra/src/lib.rs#L59]`.|Verschiebung von `record.rs` komplett nach `contextra-engine::record`. Der Store speichert opake `&[u8]`-Payloads mit 104-B-Kopf (`subject_id`, `source_id`, `dek_id`, `boot_epoch`, `boottime_ns`, `retention_class`, `flags`).|
|**S-04**|**Bestätigt**|190 `tokio`-Zeilen in `src/`, 11 öffentliche Signaturen leaken `tokio`-Typen (`watch::Receiver<CommitSeq>`, `Arc<tokio::sync::Notify>`, `tokio::sync::MutexGuard`/`RwLock*Guard`). Verletzt `D-207`, `D-198`, `INV-ASYNC-1` und die befristete Ausnahme `TRANSITION E29` (`deny.toml`, Frist 2027-04-30) `[deny.toml#L38-49]`.|100 % synchrone Store-API mit 2 eigenen OS-Threads (`ctx-commit`, `ctx-maint`); `CommitTicket` bietet synchrones `wait`/`wait_timeout` **und** `core::future::Future` (nur `std::sync` + `Waker`); `SeqWaiter` ersetzt `tokio::sync::watch`.|
|**S-05**|**Bestätigt**|205 `cfg(test)`/`test-hooks`/`fault-injection`/`memory-only-storage`-Treffer in `src/`, `*_for_test`-Methoden und `pub fn faults(&self)` in `lsm/engine.rs:331` `[lsm/engine.rs#L331]`.|0 `*_for_test`-Methoden und 0 `faults()`-APIs im Store; alle Fehlerpunkte sitzen hinter injizierbaren `Vfs9`/`Clock`/`BootClock`/`Rng`-Traits in `StoreEnv`.|
|**S-06**|**Bestätigt**|Doppelte Persistenz verifiziert: SSTable V5 + `CSG2` (`vec`, `txt`, `vis`) + `MANIFEST` (`CMAN`) + `actor_state-*.bin` + `time_index-*.bin` = 29,2 MB auf Disk für 18,7 MB Nutzlast `[PROBLEM_DOSSIER P02]`; `B-511` (`MissingSstable`) bleibt strukturell offen `[crates/contextra-store/BACKLOG.md#B-511]`.|Ein-Wahrheits-Wert-Log (`Kind 1/2`), Zeiger-Läufe (`Kind 3`), ableitbare `IndexCache`-Dateien (`Kind 4`), 2×4-KiB-Superblock (`store.sb`) ohne `MANIFEST`; `DurableFileWitness` verhindert hängende Referenzen typseitig (`INV-PUB-1`).|
|**S-07**|**Teilweise behoben (Restfehler bestätigt)**|`crates/contextra-engine/src/apply/view_slot.rs` (`B-714`) löst 1-Cutover-Races deterministisch über `ViewSlot { current, previous }` `[view_slot.rs#L56-238]`. Pin (`Store`) und View (`Engine`) bleiben aber getrennt; bei ≥ 2 überlappenden Cutovern droht `Conflict` nach `MAX_CUTOVER_RETRIES = 64` (Z. 38, 229), und ein schneller Zweit-Cutover ohne `previous`-Reader hält Gen 1 bis zum nächsten Cutover im `previous`-Slot fest.|Ein einziges atomares `ViewCell<StoreView>` im Store bündelt `(visible_seq, generations, pointer_table, key_runs, segments, gate_epoch)` — `Store::snapshot()` zieht `CommitSeq` und `GenerationId` atomar (0 Locks, 0 Retries). Das Löschgate liegt bewusst **nicht** in der Sicht, sondern wird je Zugriff live geprüft (`INV-DELETE-2`, §6.7).|
|**S-08**|**Bestätigt (abgeschlossen,** **`B-55`****)**|Am Code verifiziert: `CommitRequest::CreateCollection` trägt `expected_dim: Option<u32>` + `fingerprint_bytes: Option<Vec<u8>>` und validiert Paarigkeit in `lsm/actor.rs:422–435`; `engine.rs:162–209` sendet einen Frame; `tests/fault/create_collection_atomic.rs` prüft die Prefix-Matrix `[lsm/actor.rs#L422-435]` `[engine.rs#L162-209]`.|Übernahme als atomare `BatchOp::CreateCollection { name, expected_dim, fingerprint }` in genau einem `CFR9`-Frame (Bestätigung).|
|**S-09**|**Bestätigt**|`erasure/` hat 6.708 Z. in 7 Dateien; `LsmStorage` exponiert 7 Erasure-Methoden (`lsm/engine.rs:194–237`); `erasure/mod.rs` + `purge_lsm.rs` + `purge_segments.rs` führen doppelte Löschwege (SSTable + `CSG2`) aus.|Ein absturz-fortsetzbarer Löschlauf (`plan_erase` → `execute_erase(plan, Irreversible)` → `verify_erased`): O(1)-DEK-Widerruf (`keys/subjects.kdb`), FADE-Umlagerung, 2 Checkpoints; `gate.rs` + `filter.rs` bleiben intern (~830 LoC).|
|**S-10**|**Bestätigt**|`LsmStorage` mutiert Uhr und Metriken nachträglich über `set_clock`, `with_clock`, `set_metrics_sink`, `with_metrics_sink` (`RwLock`-Swap) `[lsm/engine.rs#L341,357,362]`.|Unveränderliches `StoreEnv`, einmalig an `Store::<P>::open(...)` übergeben; alle Mutatoren gestrichen.|
|**S-11**|**Bestätigt**|`tenant_codec.rs` (880 Z.: `TenantKeyCodec`, `TenantScopedStorage`, `StorageEngineHandle`) hat 0 Prod-Nutzer außerhalb des Stores. Gemäß `INV-TENANT-2` und `D-207 A4` gilt strikt 1 Mandant je Store-Verzeichnis `[docs/SPEC.md §4.2]`.|**Ersatzlos streichen (−880 LoC).** Isolation erfolgt physisch über separates `data_dir`, eigene `store_id` und eigenen Store-DEK.|
|**S-12**|**Bestätigt**|`txn/` umfasst 3.422 Z. (`TxBuffer`, `SnapshotRegistry`, `SnapshotGuard`), `SsiValidator` fehlt bereits, `supports_ssi_tracking() == false`, und `get_tracked` ignoriert `_tx_id` `[lsm/ops/read.rs#L12-37]`.|Streichung von `TxBuffer` und allen `*_tracked`-Methoden (−3.000 LoC). Ersetzt durch ~300 LoC `PinRegistry` (30-s-Lease) + store-verwaltete `KeyVersion(NonZeroU64)` für Dokument-OCC (`ExpectedVersion::{Any, Absent, Exactly(KeyVersion)}`).|
|**S-13**|**Teilweise behoben**|`ErasureIoStage` (`B-56a/b`) ist in `contextra-types/src/erasure.rs` und `purge_segments.rs` umgesetzt `[erasure.rs]` `[purge_segments.rs, erasure/pending.rs#L57-169]`, jedoch verliert `erasure/pending.rs:57,62,67` weiter den Fehlerkontext über `ErasureError::Io(e.to_string())`, und `pending.rs:140-169` kodiert neun Befunde als freien Text (in `purge_lsm.rs` gibt es keinen solchen Treffer mehr).|Strukturierte `StoreError::ErasureIo { stage, os_errno }` → neue Variante am Ende von `ContextraError::ErasureIo { stage, os_errno }` (12 B Payload, wahrt `size_of <= 24`, 0 PII, voller Ursachenerhalt).|
|**S-14**|**Bestätigt**|`lsm/lock_order.rs` (338 Z.) prüft 10 async Ränge nur unter `debug_assertions` `[lsm/lock_order.rs]`. `loom_api.rs` wickelt zwar `StoreGate` ein, doch fehlen Loom-Modelle für `StoreView`/`CommitQueue`; `loom_erasure` war eine Attrappe (entfernt `fe6f36292`) `[D-208 §1.4]` `[loom_api.rs]`.|Compile-Time `RankedMutex<T, const RANK: u16>` mit `AssertRankOrder::<HELD, RANK>::OK` (`trybuild`-Tests) + 3-Backend-`sync.rs` (`std`/`loom`/`shuttle` mit `compile_error!`) direkt auf `ViewCell`, `BudgetLedger`, `CommitQueue`, `PinRegistry`.|
|**S-15**|**Bestätigt**|Budget- und Drucklogik verteilt auf 5 Dateien (`budget.rs` 226 Z., `io_budget.rs` 337 Z., `system_pressure.rs` 389 Z., `limits.rs` 177 Z., `lsm/reserve.rs` 115 Z.) + `ResourceTracker`. `CountingAlloc` existiert in `contextra-sys` (`B-904`) `[counting_alloc.rs]`.|Konsolidierung in ein `budget.rs` (~780 LoC): `BudgetLedger` + `Reservation<'_>`, `AlignedPool`, `IoRateLimit`, `PressureState`, `TbwTracker`, `EraseReserve`; Test-Gates nutzen `contextra_sys::CountingAlloc`.|
|**S-16**|**Bestätigt**|`sstable/reader.rs:247–264` (`BlockSource::open`) öffnet gepuffert und schaltet bei `use_mmap` auf `open_sealed_source`, ruft `open_direct_readonly` aber nirgends auf — der Wrapper in `contextra-sys/src/direct_io.rs:160` hat workspace-weit **0** Prod-Aufrufer (`B-546`); `erasure/purge_lsm.rs:53-54,387,556` reicht `use_mmap` weiter `[sstable/reader.rs#L247-264, contextra-sys/src/direct_io.rs#L160]`; `lsm/ops/read.rs:266–296` (`scan_prefix_blocks`) sammelt `Vec<KvPair>` je Block (`B-549`), Range-Scan 119 µs vs. `redb` 80 µs `[PROBLEM_DOSSIER P15]`.|`O_DIRECT` (4 KiB) + 128-B-`CachePadded` S3-FIFO + QD4-Batch-Prefetch (`get_many_sorted`); leihender Zero-Copy-`ScanCursor<'s>` (0 Allocs, keine 100k-Grenze).|
|**S-17**|**Bestätigt**|`r1_measure`: Clean Open 301,2 ms (`storebench` 490,6 ms), Crash-Open (10.002 Frames) 2.758 ms (`Engine::open` führt `reload_manifests` + `load_records` mit `rayon::par_iter` auf Tokio aus) `[PROBLEM_DOSSIER P04]` `[engine.rs#L407-493]`.|Checkpoint-Takt (4 Segmente / 5 min) begrenzt WAL-Tail; `Kind 4`-Index-Caches (`covered_seq` + `fingerprint`) vermeiden Vollscan; paralleles `ComputePool`-Delta-Replay (`REPLAY_BATCH_FRAMES = 256`).|
|**S-18**|**Bestätigt**|`contextra-store` hat 12 direkte externe Prod-Deps (`ahash`, `rand`, `tokio`, `tokio-util`, `twox-hash`, `crc32fast`, `blake3`, `parking_lot`, `bytes`, `serde`, `thiserror`, `tracing`).|**Entfernt (7 direkt):** `tokio`, `tokio-util`, `ahash`, `rand`, `parking_lot`, `serde`, direktes `twox-hash` (weiter über `-types`). **Neu (1):** `arc-swap 1.9.5`. **Behalten (5):** `blake3`, `bytes`, `crc32fast`, `thiserror`, `tracing`.|

### 2.2 Zuordnung Problem-Dossier P01–P20 (`D-208`-Stand vs. Format 9S)

Die folgende Tabelle grenzt bereits durch `D-208` am `HEAD 6a0c70380`/`587146b38` getroffene Entscheidungen sauber von den verbleibenden Wurzelkorrekturen in Format 9S ab `[D-208 §1.4, §6]`.

  

|**Dossier**|**Bereits durch `D-208` entschieden / umgesetzt**|**Noch offen in `D-208`**|**Wurzelkorrektur in Format 9S**|
|---|---|---|---|
|**P01**|Large-Folio-Artefakt (38,8×) entlarvt; 4-KiB-Prezero (`9f7752f15`); `/sys/block`-WA-Messung|Format-8-Rest-WA (~6,0× `grp=1`), `upsert_batch` (`B-751`), `EXP-1`/`EXP-2`|1 Wert-Log, `FALLOC_FL_WRITE_ZEROES` (Linux ≥ 6.17) + 4-KiB-Fallback, adaptives Group-Commit (§6.8, §10).|
|**P02**|`redb`-Hybrid (`H1`/`H3`) verworfen; `F2` nur Notfall-Fallback; Stage-Gate `B-539`|Doppelpersistenz (`SST`+`CSG2`), 38,4k Prod-LoC, `B-511`|Option R2 (Format 9S): 1 Log, 1 Pointer-Index, 1 Superblock, 13.450 Prod-LoC (§4–§6).|
|**P03**|`wal_bench`-Artefakt (7,34 ms vs. 2,34 ms) entlarvt; Pre-Warming (`9f7752f15`)|`wal_bench`-Fix (`B-548`), `EXP-2`|Dedizierter `ctx-commit`-Thread (0 Tokio-Hop), asynchrones Pre-Warming, `AdaptiveBatchPolicy` (§5.3, §6.8).|
|**P04**|Zielwerte Clean Open ≤ 50 ms / Crash-Open ≤ 500 ms|Clean-Open-Cache (`B-43e`), Pipelined Replay (`B-547`)|`IndexCache` (`Kind 4`, `covered_seq` + `fingerprint`), Checkpoint-Takt, paralleles Replay (§6.1, §6.11).|
|**P07**|ASan-RSS-Artefakt behoben (`404ab9346`); Vektor-RAM real 55,7–56,5 MiB; `CountingAlloc` (`B-904`)|`FlatIndex` Dual-RAM (`B-350`), `ps_speicher`-Spike (`B-752`)|Einheitliches `BudgetLedger` + `Reservation<'_>`, `AlignedPool`, > 64-KiB-Bypass, `CountingAlloc`-Gate (§6.9).|
|**P08**|`ENAMETOOLONG` (`1bc76992e`), `ErasureIoStage` (`514c8a1c8`), `flush_mutex`-Sync (`3c768ac10`)|O(N)-Segment-Rewrite, `purge_lsm`-String-Verlust|2-Slot-`subjects.kdb` (O(1) DEK) + FADE + 2 Checkpoints + `ContextraError::ErasureIo` (§6.3, §6.10).|
|**P09**|`ViewSlot` + Retry in Engine (`bc555b32c`)|Atomare Kopplung Pin+View, Doppel-Cutover, Loom|Atomares `ViewCell<StoreView>` vereint `CommitSeq` + `GenerationId` + Index-Sicht (§6.7).|
|**P10**|`fallocate(0)` für `RESERVE` (`427667c71`), `e2e_3`-Poll (`4f5755268`), `B-55` erledigt|Überführung in Format 9|`BatchOp::CreateCollection` in 1 `CFR9`-Frame; `RESERVE` via `fallocate(0)` (§6.2, §6.9).|
|**P13**|`O_DIRECT`-Wrapper in `-sys` (`05c88d1f0`, `10573c085`), `mmap`-Verbot (`D-196`)|Store-Verdrahtung (`B-546`), `EXP-3`|`O_DIRECT` + 128-B-`CachePadded` S3-FIFO + `RWF_DONTCACHE` + QD4-Prefetch, `mmap` gestrichen (§6.8).|
|**P14**|128-B-Padding im `BlockCache` + `BudgetLedger` (`9af012a9d`)|`rayon`-in-`tokio` (`B-50b`), Lock-Ränge|0 `tokio` im Store, 0-Lock-Read (`ViewCell`), Compile-Time `RankedMutex` (§6.7).|
|**P15**|`BorrowingCursor` (`B-549`/`B-530`) beschlossen|Umsetzung (0 Allocs, ≤ 80 µs)|`KvCursor` / `ScanCursor<'s>` mit Präfix-Kompression + Fence-Suche + `log_scan` (§6.1, §6.2).|
|**P17**|`mlock`-Vault ≤ 512 KiB (`B-202`), `rtrb` (`B-46`), `EXP-7`|Umsetzung in `-sys` & `-store`|`LockedSecret<N>` in `-sys`, 4 `Lane`s (`P0..P3`), `LatestValue`-Register (§6.2, §6.6).|
|**P18**|TSan `chaos_power_cut` (`a8f899768`), `loom_erasure` entfernt (`fe6f36292`)|Miri-Partition (`B-542`), 3-Backend-Facade (`B-903`), echte Loom-Tests|`Vfs9`, 3-Backend-`sync.rs` + `ViewCell`, Erweiterung `CrashVfs`, LazyFS, `dm-log-writes`, Kani (§9).|

Die übrigen Probleme (`P05`, `P06`, `P11`, `P12`, `P16`, `P19`, `P20`) liegen in Vektor-/SIMD-/Retrieval-/Gate-Crates außerhalb des Speicherkerns; ihre Store-Berührungspunkte (`IndexCache`, bitgleiche `f32`-Rohbytes im Record, `EntityId(NonZeroU64)` und `B-1071`-Messhygiene) sind in §6.3, §6.11 und §10 vollständig abgedeckt.

  

### 2.3 Stand-Delta und Sofortbefunde seit Commit `587146b38`

Unabhängig von der Wahl zwischen Format 8 und Format 9S ist die sofortige Lockfile-Bereinigung erforderlich: `Cargo.lock` enthält die zurückgezogenen (_yanked_) Pakete `serde 1.0.229` (`serde_core`, `serde_derive`) und `pin-project-lite 0.2.17` (zurückgezogen am 2026-12-04), wodurch `cargo deny check` fehlschlägt. Durch `cargo update -p serde -p pin-project-lite` (für `pin-project-lite` auf `≥ 0.2.19` verifiziert; für `serde` auf die aktuelle nicht-_yanked_ `1.0.x`-Patchversion) wird dieser Blocker ohne Codeänderung geschlossen. Im `contextra-testkit` liegen `CrashVfs` (flüchtig/durabel, `sync_dir`, `write_atomic` sowie `CrashPolicy::{DropUnsynced, TornTail, PartialNamespace, KeepAll, BitFlip, ReorderSectors}`), `AckLog`, `SimClock` und `tests/fault_fs.rs` bereits vor `[contextra-testkit/src/{crash_vfs,ack_log,sim_clock}.rs]`; Kapitel 9 baut unmittelbar auf ihnen auf statt ein Parallel-Framework einzuführen. Ebenso sind `CountingAlloc` (`contextra-sys/src/counting_alloc.rs`) und die atomare Collection-Anlage `B-55` (`lsm/actor.rs:422–435`) am HEAD vorhanden.

  

**Anker-Revision (Stand `40ada825f`, 2026-12-18):** Sämtliche Zeilenangaben dieses Dokuments wurden gegen `40ada825f` neu gezogen, nachdem eine Gegenprüfung ergeben hatte, dass die ursprünglich gegen `587146b38` notierten Anker um 20–60 Zeilen verschoben waren (betroffen: `sstable/reader.rs`, `lsm/ops.rs`, `lsm/engine.rs`, `lsm/ops/read.rs`, `lsm/recovery.rs`, `compaction/engine.rs`, `lsm/ops/segment_merge.rs`, `erasure/purge_lsm.rs`). Die Sachbefunde selbst wurden dabei bestätigt; **eine** Zuordnung war falsch: Der Verlust des Fehlerkontexts über `ErasureError::Io(e.to_string())` liegt nicht in `purge_lsm.rs`, sondern in `erasure/pending.rs:57-169`. Zwei weitere Kennzahlen wurden präzisiert: `contextra-store` exportiert am HEAD **494** `pub fn` (inkl. `pub async fn` / `pub const fn`; die Zählung „483" blieb ohne diese Formen) und `lsm/lock_order.rs` umfasst 338 Zeilen. Zeilenanker in Entscheidungen und Backlog sind grundsätzlich als „Stand des genannten Commits" zu lesen; verbindlich bleibt das benannte Symbol, nicht die Zahl.

  

### 2.4 Zusatzprüfungen (a)–(j): Kandidatenbefunde und Gegenentscheidungen

Nach der eigenständigen Herleitung von Format 9S wurden zehn Pflichtprüfungen `(a)` bis `(j)` direkt gegen Code und Primärquellen durchgeführt. Prüfung `(a)` bewertet zehn Kandidatenbefunde zum Ist-Code; die Prüfungen `(b)` bis `(j)` stellen Architekturentscheidungen einer naheliegenden Alternativvariante gegenüber (Superblock-Atomarität, Containerzuschnitt, Hash-Wahl, direktes `ArcSwap`, Löschmetrik, Aufwand und WA, Funktionsparität, Rust-1.89-Signaturen, Abhängigkeitsversionen). Von den zehn Kandidatenbefunden sind **vier vollständig oder teilweise widerlegt**, zwei korrigiert bzw. präzisiert und **vier bestätigt** (davon zwei mit korrigierten Zeilenangaben).

  

|**Nr.**|**Kandidatenbefund (Pflichtprüfung a)**|**Urteil**|**Exakter Code-Beleg (Datei, Funktion, Zeilen)**|
|---|---|---|---|
|1|`ViewSlot`: Memory-Leak in `PrevPinGuard::drop` + Starvation nach 64 Retries|**Korrigiert / Präzisiert**|`crates/contextra-engine/src/apply/view_slot.rs`: `PrevPinGuard::drop` (Z. 78–89), `publish_cutover` (Z. 154–160), `MAX_CUTOVER_RETRIES = 64` (Z. 38, 229). Kein Leak von Gen 0; bei Doppel-Cutover ohne `previous`-Reader bleibt Gen 1 jedoch bis zum nächsten Cutover im Feld `previous` stehen; 64-Retry-`Conflict` bestätigt.|
|2|TOCTOU-Race in `CompactionCommit` (`lsm/ops/compaction.rs:331–362`)|**Widerlegt**|Falsche Datei **und** falscher Befund: `execute_compaction_for_candidates` (Z. 506) und `CompactionCommit::run` (Z. 110) liegen in `crates/contextra-store/src/compaction/engine.rs`. `catalog_guard` (`OwnedMutexGuard`) wird vor dem Kontiguitäts-Check erworben, in `CompactionCommit` verschoben und erst **nach** dem Swap (Z. 176) freigegeben — kein TOCTOU.|
|3|TOCTOU-Race vor `DirLock` (`manifest/core.rs:669–722`, `lsm/recovery.rs::preflight`)|**Widerlegt**|`crates/contextra-store/src/lsm/recovery.rs`: `preflight` (Z. 178) wird bewusst **zweimal** aufgerufen — einmal vor `acquire_dir_lock` (Z. 311, damit Ablehnungen nichts mutieren) und einmal **unter** `DirLock` (`SB-28`).|
|4|Endlosschleife bei Namenskollision in `erase_compact_tick` (`erasure/purge_lsm.rs:242–254`)|**Bestätigt (Zeilen korrigiert)**|`crates/contextra-store/src/erasure/purge_lsm.rs`: `erase_compact_tick` (Z. 192) + `erase_replacement_name` (Z. 1005). Die `loop`-Schleife über `count % 1_000_000` besitzt kein Abbruchlimit bei 10⁶ belegten Namen.|
|5|Endlos-Spin in `pick_merge_window` (`lsm/ops/segment_merge.rs:272–306`)|**Widerlegt**|`crates/contextra-store/src/lsm/ops/segment_merge.rs`: `pick_merge_window` (Z. 282), Aufrufer `merge_windows` (Z. 112) und `run_merge_loop` (Z. 82). Liefert `pick_merge_window` `None`, bricht Z. 134 per **`break`** ab und `run_merge_loop` wartet blockierend an `notify.notified().await`.|
|6|Permanente `close()`-Vergiftung bei Future-Drop (`lsm/engine.rs::close`)|**Korrigiert**|`crates/contextra-store/src/lsm/engine.rs`: `close` (Z. 283) und `close_once` (Z. 309), `close_outcome: tokio::sync::OnceCell<bool>` (Z. 66). `tokio::sync::OnceCell` initialisiert `close_outcome` bei Future-Drop gar nicht (erst bei `Err`-Abschluss wird `false` gespeichert); wohl aber bleibt `self.closed = true` nach abgebrochenem Future aktiv.|
|7|Orphan-SSTable bei Recovery-Spill (`lsm/recovery.rs:421–446`)|**Bestätigt (Zeilen korrigiert)**|`crates/contextra-store/src/lsm/recovery.rs`: `open_full` (Z. 267 ff.) schreibt bei Budget-Spill eine SSTable ohne `OutputGuard` vor `manifest.append`.|
|8|„203 von 212 pub-Items ungenutzt“, `rollback_to_tx` „stets Err“, `io_seam` „24 std::fs“, `contextra` ohne Prod-Import|**Teils widerlegt**|`203/212` entstammt der Kopplungs-Heuristik; exakter Stand ist 483 `pub fn` / 118 `pub`-Typen (82 ungenutzt). **`rollback_to_tx`** (`lsm/ops/maintenance.rs:16–24`) liefert **`Ok(())`** bei `tx_id >= cur` und `Err` darunter. **`io_seam/real_fs.rs`** zählt exakt **20** `std::fs`-Aufrufe (nicht 24). **`contextra`** importiert `contextra-store` sehr wohl produktiv in `lib.rs:58–66`, `erase.rs:21` und `wal.rs:9`.|
|9|`contextra-checkpoint` Fan-in = 0|**Bestätigt**|Die Kopplungsanalyse bestätigt Fan-in (prod) = 0, Fan-out = 1; 4 `.rs`-Dateien / 788 LOC (`ctx.py crate --all`) bzw. 1.197 Zeilen im Kontextauszug.|
|10|Sync/Async-Bruch in `contextra-text`|**Bestätigt**|`InvertedIndex<S: StorageEngine>` (`inverted/index_struct.rs`) ist `async`, während `TextTail: SyncTextIndex` (`tail.rs:85`) rein synchron arbeitet; `contextra-engine` nutzt im Suchpfad nur `SyncTextIndex`.|

Die Gegenentscheidungen zu den Alternativvarianten in den Pflichtprüfungen `(b)` bis `(j)` fasst die folgende Entscheidungstabelle zusammen:

  

|**Thema**|**Alternativvariante (nicht übernommen)**|**Unsere Entscheidung („Format 9S“, Option R2)**|**Beleg (Code oder Primärquelle)**|**Kippbedingung**|
|---|---|---|---|---|
|**Superblock 2×4 KiB &** **`sync_dir`** **(b)**|2×4 KiB ohne Manifest/`rename`; betont `RWF_ATOMIC` ab Linux 6.13|2×4 KiB beibehalten, aber **strikte** **`sync_dir`****-Pflicht** für jede neue `.cseg`/`.cckp` via `DurableFileWitness`; Korrektheit hängt **nie** von `RWF_ATOMIC` ab (eMMC/Consumer-NVMe haben selten HW-AWUPF), sondern allein von disjunkten 4-KiB-Slots + `H`/`M`|`ext4/atomic_writes.html` (HW-AWUPF Pflicht), ALICE OSDI '14, Tantivy `#3276`, TigerBeetle `superblock.zig`|Zeigt `M2` (`dm-log-writes`) Slot-Verlust → 3 Superblock-Slots (`D-207` E4).|
|**4-KiB-Segmentcontainer (c)**|Ein Container `seg-*.cseg`; 4-KiB-Padding bei Kleinstrecords unquantifiziert|Einheitliches 4-KiB-Containerformat beibehalten, aber **zwei Dateipräfixe** (`log-`/`idx-`) nach `D-207` Abschnitt 3.6, damit der Kaltstart Caches ohne Öffnen überspringt; zudem (1) Multi-Collection-Bündelung in `Kind 4` gegen Datei-Explosion (Mindestdatei sonst 8–12 KiB), (2) explizite `WA`-Warnung für `N = 200 B, grp = 1` (21,6–42,1×) → Pflicht zu P0-Coalescing & `LatestValue`-Registern|Eigene Nachrechnung: `200 B, grp=1, z=2` = `42,05×`, `z=1` = `21,57×`|Überschreitet `EXP-1` bei 200-B-Robotiklast trotz Coalescing `4,0×` → 512-B-Sub-Block-Log für `Micro` (Format 10).|
|**Hashing: BLAKE3 vs.** **`XXH3-64`** **(d)**|Streicht `twox-hash` aus `-store`; nutzt `BLAKE3-64` für `X`|**`twox-hash`** **(****`XXH3-64`****) über** **`contextra-types::DetMap`****/****`xxh3_64_with_seed`** **behalten** für Record-Prüfsumme `X` und S3-FIFO-Cache; `BLAKE3` nur für Krypto/Kette/Digests|`twox-hash` liegt bereits in Ring 0 (`-types`) → 0 Deps gespart; `XXH3` ist **34–39× schneller** auf 32-B-Cache-Keys und **4,4–5× schneller** auf 4-KiB-Blöcken; `SPEC §4 R-8` + `D-185`|Profiling belegt < 2 % Effekt auf Warm-Point-Read (`≤ 0,8 µs`).|
|**0-Lock-Lesepfad** **`ArcSwap`** **(e)**|Direktes `ArcSwap<StoreView>` in `StoreInner`|**`ViewCell<StoreView>`****-Fassade:** `ArcSwap` in Produktion, `sync::RwLock<sync::Arc<StoreView>>` unter `cfg(any(contextra_loom, contextra_shuttle))`; gekoppelt an `PinRegistry` (30-s-Lease) + `FileLease`|`vorner/arc-swap` nutzt `std::sync::atomic` ohne Loom-/Shuttle-Instrumentierung; ein Loom-Nachweis auf `StoreView` wäre bei direktem `ArcSwap` unwirksam|Native Loom-/Shuttle-Unterstützung in `arc-swap`.|
|**„O(1) Crypto-Shred < 5 ms“ (f)**|Betont O(1)-Crypto-Shred (< 5 ms) als Haupt-Löschmetrik|Klare Trennung: DEK-Widerruf (`CryptoErased`) schützt nur Payload-Chiffrate bei getrenntem Schlüsselmedium; **Store-DEK-Indizes** (BM25/SQ8/HNSW), RAM-Key-Cache und `Purged` verlangen weiterhin FADE-Umlagerung + 2 Checkpoints + 2-Stufen-`verify-erased`|`SPEC §9.1–9.2`, NIST SP 800-88 Rev. 2, Ghost Vectors, RedFlash|Unverrückbar (regulatorische Wahrheitspflicht `D-101`).|
|**Soll-LoC & Soll-WA (g)**|~11.200 LoC (W0+W1 = 7.800); WA `1,9–3,0×` (`Hdr = 168/232 B`)|**13.450 Prod-LoC** (Korridor 12.200–14.800; Welle 1 allein 6.930 ≤ 9.000); exakte `Hdr = 184/248 B`; WA differenziert (`1,62–3,07×` bei `grp=16`, `2,80–4,99×` bei `grp=1` für `N=1.871 B`)|Nachrechnung; Referenz `fjall+lsm-tree` ~19,7K SLoC, `redb` 2,4 MB|Welle 1 allein > 9.000 neue LoC → Stop-Loss F2/F1.|
|**Funktionsparität (h)**|7 fehlende Kernfunktionen (`CommitApplier` in `open`, `KeyVersion`-OCC, `EraseStage::Retired`, `RetentionPin`, `BumpGeneration`, `BackupSource`, `TimeIndex`/`ReadGate`/`StoreStats`)|Alle 7 Funktionen vollständig in §6.1–§6.12 spezifiziert und typkonsistent abgebildet|Abgleich gegen `SPEC §5/§8/§9`, `D-188/189/197/203/207` und `contextra-engine`|Streichung nur mit ausdrücklicher SPEC-Änderung.|
|**Rust 1.89 Signaturen (i)**|6 Kompilier-/Designfehler (`const fn` mit `Arc`-Deref in `Snapshot::seq`/`DynStore::profile_id`, fehlendes `DeploymentProfile::Micro`, fehlendes `compile_error!` für `loom+shuttle`, `loom::Condvar::wait_timeout`-Stub-Deadlock, `BlockSource` ohne `Send`, `KvRead::get -> Vec<u8>`)|Alle 6 Fehler behoben: normale `fn` bei `Arc`-Deref, `DeploymentProfile::Micro` in `-types`, `compile_error!`, Loom-sicheres `CommitTicket`, `BlockSource: Send`, `KvRead::get -> Result<Option<Bytes>>`, `ContextraError::ErasureIo`|Rust 1.89.0 Release Notes, `loom 0.7.3` `Condvar::wait_timeout` Stub|`cargo check --workspace --locked` unter Rust 1.89.0.|
|**RustSec & Versionen (j)**|`ed25519-dalek = "=3.0.0"` mit entferntem `"std"`-Feature; ältere Patches (`bytes 1.12.1`, `crc32fast 1.5.1`, `loom 0.7.2`, `shuttle 0.9.8`); `curve25519-dalek` ungepinnt; `fjall 3.1.0` MSRV 1.90 übersehen|Alle RustSec-IDs direkt auf `rustsec.org` geprüft (`0007`, `0274`, `0384`, `0386`, `0486`, `0620`, `0096`, `0115`, `0649/0650/0659`); gepinnt auf `bytes 1.12.2`, `crc32fast 1.5.6`, `loom 0.7.3`, `shuttle 0.9.10`, `ed25519-dalek 3.0.0` (`features=["fast","zeroize"]` + `curve25519-dalek >= 5.1.0`), `twox-hash 2.1.5`; `serde`-Patch ohne unbestätigte Patchnummer|`rustsec.org`, `docs.rs`|`cargo deny check` auf dem aktualisierten Lockfile.|

---

## 3. Referenz-Steckbriefe

### 3.1 Ausgewertete Repositories und Bausteine (Code- und Spezifikationsanalyse)

|**Repository (Version / Stand)**|**Lizenz**|**Kernidee & Schreib-/Durability-Protokoll**|**Löschmodell & Leseweg/Cursor**|**Nebenläufigkeit, `unsafe`, Tests**|**Übertragbar / Nicht übertragbar**|
|---|---|---|---|---|---|
|**`fjall-rs/fjall`** **3.1.0 +** **`lsm-tree`**|MIT / Apache-2.0|Reiner Rust-LSM (~19,7K SLoC gesamt), Journal + integrierte KV-Trennung (ehem. `value-log`), `File::lock`; Standard-Write puffert nur im OS (`PersistMode::SyncAll` opt-in); Fehlerbehandlung rät zu Crash & Neustart.|Tombstones + Compaction-Filter + Blob-GC in Compaction; Block-Hash-Index + Präfix-Truncation, Iterator.|`forbid(unsafe_code)`, interne Synchronisation; laut Issue-Trackern `fjall-rs/fjall` und `fjall-rs/lsm-tree` `[R]` (nicht im Volltext geöffnet) fehlen VFS-Naht für DST (`#240`) und traten 2026-Bugs (`#333/#356/#364`, `lsm-tree#300`) auf.|**Übertragbar:** Präfix-Truncation + kompakte Block-Struktur. **Nicht übertragbar:** MSRV **1.90 > 1.89**, fehlendes `O_DIRECT`, fehlendes `ReadOnlyDegraded`/DSGVO-Modell.|
|**`cberner/redb`** **5.0.1** (2026-12-02)|MIT / Apache-2.0|Reiner Rust-CoW-B+Tree (2,4 MB Source), 2-Slot-Transaktions-Root, `StorageBackend`-Trait (`no_std`-fähig), 1PC+C-Commit.|CoW-Freelist (alte Bytes bleiben bis `compact()`), Zero-Copy-`AccessGuard` & `Cursor` (`lower_bound`, `Key::separator()`).|Single-Writer + parallele MVCC-Reader; `libc` nur für OS-Lock/Sync; Property-/Crash-Tests; laut Issue-Tracker `cberner/redb` `[R]` (nicht im Volltext geöffnet) Fragmentierung unter langen Read-Txns (`#1098`).|**Übertragbar:** Zero-Copy-Borrowing-Cursor, minimale Fence-Separatoren, Differenztest-Orakel. **Nicht übertragbar:** 44–60× CoW-WA auf kleinen Updates, Freelist-Residuen, kein `O_DIRECT`, 1,34× langsamer als Contextra Format 8 im `redb_comparative_bench`.|
|**`slatedb/slatedb`** (`db_state.rs`)|Apache-2.0|Objekt-Speicher-LSM mit `COWDbState` hinter `Arc`, `SortedRun` als `Arc<[SsTableView]>`, `ManifestCore` mit `replay_after_wal_id`.|Tombstones + Compaction über `SsTableView`-Projektionen; `DbStateView` für lock-freie Lese-Snapshots.|`tokio`-async, CoW-State-Swap (`Arc`) für 0-Lock-Reader; Simulationstests.|**Übertragbar:** Unveränderliches `Arc<StoreView>`-Muster (`COWDbState`) für 0-Lock-Snapshots. **Nicht übertragbar:** `tokio`-Zwang, S3-CAS-Publikation.|
|**`dgraph-io/badger`** **v4** (`levels.go`, `options.go`)|Apache-2.0|WiscKey-Engine in Go: LSM für Schlüssel/Zeiger, Value-Log für Werte, `discardStats` je VLog-File.|`dropPrefixes` von tiefster zu höchster Ebene (gegen Resurrection); **Schlüssel-Lehre** **`#2286`**: Clamping von `discardTs` während VLog-GC-Rewrite!|Level-`RWMutex`es + `cstatus`-Lock; vermeiden rekursiver `RLock` bei L0→L0.|**Übertragbar:** `discardStats`-Tracking für FADE-Umlagerung und Tombstone-Schutz während Relocation (`#2286`). **Nicht übertragbar:** Go-GC, `mmap`, `MANIFEST`.|
|**`tikv/titan`** (`BlobGCJob`)|Apache-2.0|RocksDB-Erweiterung für KV-Trennung in Blob-Dateien mit eigenem Blob-GC und `posix_fadvise(DONTNEED)` auf obsoleten Blobs (`#337`).|Blob-GC kopiert lebende Einträge, schützt gegen verfrühtes `unlink` (`#95`, `#186`).|C++-`unsafe`, getrennte Manifest-Synchronisation mit RocksDB (`#328`).|**Übertragbar:** `fadvise(DONTNEED)` beim Versiegeln; strikte Trennung von Publikation und `unlink`. **Nicht übertragbar:** C++-`unsafe`, Doppel-Manifest.|
|**`khonsulabs/okaywal`**|MIT / Apache-2.0|Reiner Rust-WAL mit vorallokierten, genullten Segmenten (`wal-{id}`), gebündeltem Datei- **und** Verzeichnis-`fsync` über Threads.|Segment-Recycling nach Reader-Ende; Chunk-CRC-32 + Start-/End-Marker (`1/2/3`).|Synchroner Multi-Writer-Batch-Flusher; Format als instabil markiert.|**Übertragbar:** Gebündelter `fsync` + `sync_dir`, vorallokierte Segmente mit eindeutiger Abbruchregel. **Nicht übertragbar:** Segment-Recycling verletzt `INV-LOG-1` / DSGVO.|
|**`tigerbeetle/tigerbeetle`** (`src/vsr/superblock.zig`)|Apache-2.0|Deterministische Finanz-Engine (Zig), VOPR-Simulator, `O_DIRECT`-only, 4-Kopie-Superblock-Quorum gegen Misdirected Reads/Writes.|Append-/Grid-basiert; statische Speicherbudgets ohne dynamische Laufzeit-Allocs.|Single-Threaded Event Loop + `io_uring`; VOPR simuliert Bitflips, Torn Writes, Reordering.|**Übertragbar:** Superblock-Sequenz/Prüfsummen-Härtung, statische Budgets, VOPR-Fault-Modell (`CrashVfs`). **Nicht übertragbar:** Zig, `io_uring`-Pflicht, 4-Kopie-VSR.|
|**`quickwit-oss/tantivy`** **0.27.0**|MIT|Lucene-artige Rust-Such-Engine (5,3 MB); `Directory`-Abstraktion (`RamDirectory`, `MmapDirectory`), unveränderliche Segmente + Delete-Bitsets, `arc-swap`.|Delete-Bitsets (`is_deleted`), physisch beim Merge. **Warnlehren:** `#3276` fehlender `sync_dir` nach `meta.json`; `#3186` Opstamp-Wiederverwendung nach Reopen!|`arc-swap` für Searcher-Reload; viele Deps (`memmap2`, `rayon`, `zstd`).|**Übertragbar:** `Directory`/VFS-Testbarkeit, Delete-Bitset-Pre-Scope, `arc-swap`-Muster; Vermeidung von `#3276`/`#3186`. **Nicht übertragbar:** `mmap`, fehlende Krypto-Löschung.|
|**`qdrant/qdrant`** **v1.20.0** (`gridstore`, WAL)|Apache-2.0|Segmentierte Vektor-/Payload-Engine; WAL nutzt `fallocate` gegen `ENOSPC`, `gridstore` nutzt `MAP_SHARED` `mmap`.|**Warnlehre** **`#11315`****:** `gridstore`-`mmap`-Write bei vollem Datenträger tötet Qdrant unrettbar per **`SIGBUS`** **(Exit 135)** trotz Quota-Check!|`tokio` + Hintergrund-Optimizer; umfangreiche `mmap`-Nutzung.|**Übertragbar:** Bestätigung für `fallocate`-Reserve und striktes `mmap`-Verbot (`D-196`). **Nicht übertragbar:** `mmap`-Payload-Storage, Server-Architektur.|
|**`meilisearch/heed`** **(****`heed3`****)**|MIT + **OpenLDAP**|Typisierter Rust-Wrapper über C-LMDB (CoW-B+Tree + `mmap`, `heed3` mit Encryption-at-Rest).|CoW-Freelist in Einzeldatei; Zero-Copy aus `mmap`.|1 Writer, N Reader; `unsafe fn EnvOpenOptions::open` (Doppel-Open im selben Prozess zerstört `flock`).|**Übertragbar:** Strenge Ein-Prozess-Lock-Disziplin (`DirLock` als Schritt 1). **Nicht übertragbar:** C-`unsafe`, `mmap`/`SIGBUS`, OpenLDAP-Lizenz verletzt `deny.toml`.|
|**`spacejam/sled`** **&** **`komora-io/marble`**|MIT / Apache-2.0|Warnbeispiel: Lock-freier Bw-Tree + Log-Structured Pagecache; 500-ms-Auto-Flush, hohe Space-Amp → Neubau `marble`.|`marble` als GC-Objekt-Store; `sled` offiziell „Beta“, laut Issue-Tracker `spacejam/sled` `[R]` (nicht im Volltext geöffnet) Aliasing-UB (`#1542`) und Bruch unter Rust 1.89 (`#1529`).|Stark `unsafe`-lastige lock-freie Strukturen; `testing-shred-allocator`.|**Übertragbar:** Warnung vor lock-freien Page-Trees (Single-Writer-Thread + `ViewCell` ist massiv sicherer). **Nicht übertragbar:** Produktive Nutzung (Verbot).|
|**`tursodatabase/turso`** **(****`limbo`****)**|MIT|Rust-Neuschrieb von SQLite mit VDBE, Pager, `io_uring`, experimentellem `BEGIN CONCURRENT`-MVCC und Tantivy-FTS.|SQLite-B-Tree-Pages + WAL; deterministischer Simulator.|Async-I/O; Pre-1.0, Panics im WAL-Pfad (`#2593`, `#5953`).|**Übertragbar:** Deterministischer Simulator-Ansatz. **Nicht übertragbar:** SQL-VDBE-Overhead, Pre-1.0-Reife, `io_uring`-Fokus, SQLite-WA.|
|**`asg017/sqlite-vec`** **v0.1.9 / 0.1.10-alpha**|MIT / Apache-2.0|Reine C-Extension (`vec0`) für SQLite; experimentelles IVF/DiskANN.|**Warnlehre:** DiskANN-Delete leckte stale Reverse-Edges (Fix erst in `0.1.10-alpha.3` mit teurem Delete).|C-`unsafe`, SQLite-Transaktionsmodell.|**Übertragbar:** Bestätigung von `INV-VEC-DEL-1` (Ghost-Pointer-Prüfung). **Nicht übertragbar:** C-Extension, SQLite-Kopplung.|
|**`lancedb/lance`** **(****`lancedb`****)**|Apache-2.0|Spaltenformat für multimodale KI-Daten; Diskussion `#3996` trennt kleine Inline-Blobs von großen externen Blobs.|Append-only Fragmente + Manifest-Versionierung; teure Compaction bei großen Blobs.|Rust + Arrow + `tokio`/Object-Store.|**Übertragbar:** Bestätigung der Trennung Inline (≤ 128 B) vs. Value-Log-Zeiger (`D-207` E5). **Nicht übertragbar:** Analytisches Lakehouse-Format.|
|**`unum-cloud/usearch`**|Apache-2.0|C++/Rust HNSW-Bibliothek mit `view()`/`mmap` und optional `io_uring`/SPDK.|Soft-Delete/Swap; `mmap`-`view()` für schnellen Start.|C++-FFI-`unsafe`.|**Übertragbar:** Kompaktes Graph-Snapshot-Layout (bei uns über `IndexCache` + `O_DIRECT`). **Nicht übertragbar:** `mmap` + C++-`unsafe`.|
|**`apple/foundationdb`**|Apache-2.0|Deterministische Simulation (DST) der gesamten Datenbank auf simuliertem Netzwerk/Disk/Zeit über einen Seed.|B-Tree/Redwood Storage Engine; 100 % Seed-reproduzierbar.|Single-Threaded-Actor-Flow in C++.|**Übertragbar:** `StoreEnv`-Injection (`Vfs9`, `Clock`, `BootClock`, `Rng`) für deterministische DST. **Nicht übertragbar:** C++-Flow-Runtime.|
|**`dsrhaslab/lazyfs`**|Apache-2.0 (FUSE C++17)|FUSE-Dateisystem mit Userspace-Page-Cache, der ungesyncte Writes erst bei `fsync` durchreicht; FIFO-Fault-Befehle (`clear-cache`, `torn-op`, `torn-seq`, `crash`).|Prüft reale Black-Box-Crash-Konsistenz ohne Kernel-Crash.|Externes Testwerkzeug auf `ext4`-Backend.|**Übertragbar:** Direkt als Pflicht-Gate `M2` / `AB-3` (≥ 300 Zyklen, ≥ 3.500 ACKs) eingesetzt.|
|**`tokio-rs/loom`** **0.7.3**|MIT|DPOR-Permutationstest unter C11-Speichermodell (2–3 Threads). **Grenzen:** `SeqCst` wirkt wie `AcqRel`, kein Load-Buffering, `Condvar::wait_timeout` ist ein Stub der nie abläuft!|Verifikationswerkzeug.|Erfordert `cfg(contextra_loom)`-Wrapper um alle Primitiven.|**Übertragbar:** Erschöpfende Prüfung von `BudgetLedger`, `ViewCell`, `CommitQueue`, `PinRegistry`. **Nicht übertragbar:** > 3 Threads oder echte `wait_timeout`-Tests.|
|**`awslabs/shuttle`** **0.9.10/11**|Apache-2.0|Randomisiertes Concurrency-Testing mit PCT-Scheduler (4–8 Threads).|Verifikationswerkzeug.|Drop-in `std::sync`-Ersatz hinter `cfg(contextra_shuttle)`.|**Übertragbar:** Zweites Verifikations-Backend in `sync.rs` (2.000 PCT-Läufe).|
|**`model-checking/kani`** **0.68.0 &** **`verus-lang/verus`**|MIT / Apache-2.0|Kani: Bounded Model Checker (CBMC) direkt auf Rust-Code; Verus: SMT-Beweiser (Z3) mit Annotationen.|Formale Verifikation.|Kani ohne Annotation direkt auf `codec.rs`; Verus erfordert eigene Beweissprache.|**Übertragbar:** Kani für panikfreie Codec-Decoder, Überlauffreiheit und Superblock-Automat. **Nicht übertragbar:** Verus als Pflicht-Gate vor 1.0.|
|**`vorner/arc-swap`** **1.9.5 &** **`jonhoo/left-right`** **0.11.8**|MIT / Apache-2.0|`arc-swap`: Debt-Slot-basiertes atomares `Arc`-Tauschen (wait-free fast path); `left-right`: Doppelkopie + Oplog für lock-freie Reader.|Reklamation via Refcount (`arc-swap`) bzw. Epochen (`left-right`).|Gekapseltes `unsafe`; `left-right` verdoppelt RAM durch 2 Kopien.|**Übertragbar:** `arc-swap 1.9.5` hinter `ViewCell` (0 RAM-Verdopplung). **Nicht übertragbar:** `left-right` (2× RAM sprengt `Micro`/`Edge`).|
|**`bytecodealliance/rustix`** **1.1.6**|Apache-2.0 (LLVM) / MIT|Sichere, I/O-safe (`OwnedFd`/`BorrowedFd`) Syscall-Wrapper mit `linux_raw`-Backend (`asm!`).|Unterstützt `OFlags::DIRECT`, `fadvise`, `fallocate`, `statfs`, `statvfs`, `clock_gettime`, `rlimit`, `mlock`.|`RUSTSEC-2026-0486` gepatcht ab `1.1.6`; MSRV 1.65; bereits im Workspace-Lockfile.|**Übertragbar:** Ersetzt die meisten Linux-`libc::*`-Calls in `contextra-sys` (−60 % Linux-Syscall-`unsafe`).|
|**`arthurprs/quick_cache`** **0.7.0 &** **`moka-rs/moka`** **0.12.16**|MIT / Apache-2.0|`quick_cache`: S3-FIFO-Cache (zieht in 0.8 `foldhash`+`parking_lot`); `moka`: Caffeine-Port (TinyLFU + Timer-Wheels, 2026-UB/Leak-Issues `#548/#565/#605/#620`, `RUSTSEC-2026-0542`).|Siehe Build-vs-Buy (§4.3).|`moka` hat erhebliche `unsafe`-Komplexität und kein Determinismus-Seed-Vertrag; `quick_cache` nutzt `foldhash`.|**Nicht übertragbar:** Contextras bestehendes `S3FifoCacheBackend` (~590 LoC) ist `#![forbid(unsafe_code)]`, 128-B-gepaddet und `DetMap`-deterministisch.|

_(Ebenfalls geprüft:_ _`tokio-rs/turmoil`_ _[MIT, Netzwerk-DST] und_ _`madsim-rs/madsim`_ _[async-Runtime] — wegen 0-__`tokio`__-Regel im Store nicht übertragbar.)_

  

### 3.2 Zentrale Fachveröffentlichungen und Normen

|**Quelle (Jahr, Venue/Standard)**|**Evidenzklasse**|**Kernbehauptung & Messkontext**|**Übertragbarkeit & Gültigkeitsgrenze für Contextra**|
|---|---|---|---|
|**WiscKey** (FAST '16) & **HashKV** (ATC '18)|Unabhängige Messung|Trennung von Schlüsseln (LSM) und Werten (Value-Log) senkt WA massiv; HashKV gruppiert VLog-GC.|**Hoch:** Text + `f32`-Vektor (~1,8–4 KiB) sind klassische große Werte; Pointer-Index bleibt winzig. Grenze: 200-B-Telemetrie braucht Inline-Werte (≤ 128 B, PII-frei) oder Batching.|
|**Bitcask** (2010)|Spezifikation|Append-only Log + vollständige In-Memory-Hash-Tabelle; 1 Seek/Read.|**Teilweise:** Übersteigt `Micro`-RAM (128 MiB) bei > 1 Mio. Einträgen → unser 2-Ebenen-Key-Run-Index verhält sich bei kleinem Bestand identisch, skaliert aber darüber hinaus.|
|**Monkey** (SIGMOD '17) & **Dostoevsky** (SIGMOD '18)|Unabhängige Messung|Analytischer LSM-Designraum (Bloom-Allokation, Lazy Leveling).|**Hoch:** Begründet flache Struktur (1 RAM-Zeigertabelle + ≤ 4 Delta-Läufe + 1 Basis) ohne tiefe L0–L6-Kaskaden.|
|**Lethe / FADE** (SIGMOD '20, `arXiv:2006.04777`)|Unabhängige Messung|Delete-aware LSM-Compaction garantiert harte obere Zeitschranke für physische Löschung (Art. 17 DSGVO).|**Direkt übernommen:** Jedes Segment trägt `earliest_purge_deadline` im Checkpoint; Umlagerung priorisiert ablaufende Segmente (24 h `Regulated`, 7 d sonst) und ≥ 50 % tote Bytes.|
|**SILK** (ATC '19)|Unabhängige Messung|Hintergrund-Compaction erzeugt p99-Spitzen im Vordergrund; Lösung: Flush-Priorisierung + I/O-Drosselung.|**Direkt übernommen:** Eigener `ctx-maint`-Thread mit `IoRateLimit` (`8 / 32 MiB/s`), Pause bei Vordergrundlast, 1/8-Quote gegen Starvation.|
|**Are You Sure You Want to Use MMAP in Your DBMS?** (CIDR '22)|Unabhängige Messung|`mmap` leidet an unkontrollierten Page-Fault-Stalls, `SIGBUS` bei `EIO`/`ENOSPC`, TLB-Shootdowns und fehlender Eviction-Kontrolle.|**Direkt bestätigt** (inkl. Qdrant-`SIGBUS` `#11315` und Jetson-Thor-Page-Cache-OOM): stützt `D-196` (`mmap` vollständig entfernen).|
|**LeanStore** (ICDE '18), **Umbra** (CIDR '20) & Haubenschild et al. (SIGMOD '20)|Unabhängige Messung|Userspace-Buffer-Pool mit `O_DIRECT` erreicht In-Memory-Tempo ohne OS-Page-Cache-Bloat; schlankes Logging/Checkpointing.|**Hoch:** Stützt `O_DIRECT` + 128-B-gepaddeten Userspace-Block-Cache für versiegelte Segmente (ohne `unsafe`-Pointer-Swizzling).|
|**S3-FIFO** (SOSP '23) & **SIEVE** (NSDI '24)|Unabhängige Messung (6.594 Traces)|S3-FIFO (10 % Small + 90 % Main + Ghost) senkt Miss-Ratio bis 72 % vs. LRU und skaliert 6× bei 16T (scan-resistent).|**Direkt bestätigt:** Contextras bestehendes `S3FifoCacheBackend` (128-B-gepaddet, 0 `unsafe`) bleibt erhalten.|
|**ALICE** (OSDI '14), **CrashMonkey** (OSDI '18), **Rebello et al.** (ATC '20)|Unabhängige Messung|Dateisysteme ordnen Daten/Metadaten um; fehlendes `sync_dir` verliert neue Dateien; Linux `errseq_t` markiert fehlgeschlagene Pages nach `EIO` als clean (`fsyncgate`, PostgreSQL `9ccdd7f6`).|**Fundament unserer Durability:** `DurableFileWitness` (`fsync` + `sync_dir`), `Poisoned`-Fencing ohne `fdatasync`-Retry, `reload_cold()` via `O_DIRECT`.|
|**AWUPF-Studie** (Jeon et al., FAST '25)|Unabhängige Messung|NVMe-`AWUPF` variiert erheblich je Gerät; Consumer-Hardware bietet oft keine garantierte Multi-Sektor-Atomarität (ergänzend: Zheng et al., TOCS '16, zu Stromausfall-Anomalien kommerzieller SSDs `[R]`, siehe Quelle 78).|**Hoch:** Kein Blindvertrauen auf Hardware-Atomarität; 2-Slot-Superblock + `BLAKE3-256` + `doctor`-FUA/`fsync`-Probe (< 20 µs Warnung).|
|**Flash Secure Deletion & Key Commitment** (Wei FAST '11; Reardon S&P '13; RedFlash; Len USENIX '21; Albertini USENIX '22; Bellare & Hoang EUROCRYPT '22 & 2024)|Peer-Reviewed + Beweis|Überschreiben einzelner Dateien versagt auf FTL-SSDs; weder AES-GCM noch AES-GCM-SIV sind key-committing (Partitioning Oracles / Invisible Salamanders); CTX/CMT-4 via 256-Bit-Hash schließt diese Lücke.|**Direkt umgesetzt:** `AES-256-GCM-SIV` (RFC 8452) + 32-B-`BLAKE3`-`CMT-4` je Record + getrenntes 2-Slot-Schlüsselmedium (`keys/subjects.kdb`) + ehrliche Garantiegrenze (`SPEC §9.2`).|
|**Vektor- & Agentengedächtnis** (DiskANN, FreshDiskANN, SPFresh, ACORN/RaBitQ, MemGPT/Generative Agents, A-MEM/Mem0, Zep/Graphiti, HippoRAG 1/2, LightRAG, GraphRAG, Surveys `2512.13564`/`2605.06716`, `Ghost Vectors`/`Post-Filter`, sekundär `[R]`)|Peer-Reviewed / Preprints|Agenten- und Robotik-Gedächtnisse fordern Bi-Temporalität, Provenienz, Konflikt-Invalidierung, Retention-Pins, Konsolidierung und nachweisbares Vergessen.|**Klare Schichtgrenze (E7):** Store-Kopf trägt nur maschinenrelevante Primitive (`subject_id`, `source_id`, `boot_epoch`, `boottime_ns`, `retention_class`, `RETENTION_PINNED`) + `LatestValue`-Register; alle kognitiven/bi-temporalen Felder bleiben `_ctx.*`-Payloads in `contextra-engine`.|
|**Normen:** NIST SP 800-88 Rev. 2 (Sept. 2025, `10.6028/NIST.SP.800-88r2`), EU CRA VO (EU) 2024/2847 + Guidance `C/2026/6013` (Nov. 2026), EDPB Opinion 28/2024 & Guidelines 02/2025, JEDEC JESD84-B51|Norm / Rechtstext|SP 800-88 Rev. 2 verlangt für Crypto-Erase ≥ 128 Bit Stärke, Zeroization (ISO/IEC 19790) und _keine_ verbleibende Schlüsselkopie in Backups; CRA Art. 14 gilt seit 11.09.2026, Hauptpflichten inkl. SBOM ab 11.12.2027.|Verankert in `SubjectKeyStore`, `DeletionProofV4::hardware_root_backed`, CycloneDX-1.6-SBOM (`R-7`) und eMMC-`EXT_CSD`-Überwachung.|

---

## 4. Entscheidungsmatrix R0–R4, Verschmelzung und Build-vs-Buy

### 4.1 Bewertung der fünf Architektur-Optionen (Skala 0–5)

Alle fünf Optionen des Entwurfsraums — **R0** (Format 8 härten/reduzieren), **R1** (Format 9 reduziert nach `D-207`), **R2** (Format 9S: R1 + Verschmelzung `contextra-checkpoint`, einheitlicher Container, `rustix`-Härtung, volle Funktionsparität), **R3** (eigenes Log + eingebettete KV `redb`/`fjall`/`heed`/`SlateDB`) und **R4** (SQLite + FTS5 + `sqlite-vec`) — wurden einheitlich über 12 Kriterien bewertet.

  

|**Kriterium**|**Basis-Gewicht**|**R0 (F8 Härten)**|**R1 (F9 Red.)**|****R2 (F9S Merge)****|**R3 (Log+KV)**|**R4 (SQLite)**|**Begründung (Kernunterschied)**|
|---|---|---|---|---|---|---|---|
|1. Durability / Crash (`D-183`)|0,14|3,2|4,8|**4,9**|3,8|3,6|R2: 1 Publikationspunkt (`store.sb`), `DurableFileWitness`; R0 behält Manifest+SST+CSG2-Drift (`B-511`); R3 hat 2 Commit-Roots; R4 komplexer WAL+Page-Checkpoint.|
|2. Löschgarantie & Kosten|0,13|1,8|4,7|**4,8**|3,0|1,5|R2: O(1)-DEK + FADE + `E-9`-Sperre; R0: O(Segment)-Rewrite; R3 (`redb`): CoW-Freelist-Residuen; R4: FTS5-Residuen (2 Treffer im `storebench`, `secure-delete` schließt `contentless-delete` aus).|
|3. Schreibverstärkung|0,12|2,5|4,6|**4,7**|2,6|1,6|R2: 1,6–3,1× (`grp=16`); R0: ~6,0× (`SST`+`CSG2`); R3 (`redb`): 44–60× CoW-WA; R4: ~30×.|
|4. Latenz (Commit/Read/Scan p99)|0,10|3,5|4,6|**4,7**|3,7|2,2|R2: 0-Lock-Read, Zero-Copy-Cursor ≤ 80 µs, `fdatasync` + ≤ 0,25 ms; R4: 8T-Suche p95 45,3 ms vs. 16,6 ms, Schreib-Queue-Stau.|
|5. RAM je Profil|0,09|2,8|4,7|**4,8**|3,5|4,6|R2: `BudgetLedger` als Typ + `O_DIRECT` (Jetson UMA-sicher); R3 (`redb`) ohne `O_DIRECT`; R0 mit `FlatIndex`-Altlasten.|
|6. Kaltstart|0,08|2,8|4,7|**4,8**|4,3|4,9|R2: `IndexCache` (`covered_seq`) → ≤ 15 ms Kern / ≤ 50 ms Produkt Clean; R4: ~10 ms stark.|
|7. Code-Umfang & Wartbarkeit|0,08|1,8|4,4|**4,8**|4,0|4,8|R2: 13.450 Prod-LoC, −1 Crate (`-checkpoint`), 6 externe Deps; R0: ~38.400 Prod-LoC.|
|8. Verifizierbarkeit (Loom/DST/Miri)|0,08|2,2|4,8|**4,9**|3,2|2,4|R2: durchgängiges `Vfs9` + 3-Backend-`sync.rs` + `ViewCell` + Kani; R3 (fremde Interna); R4 (C-Code ohne Miri/Loom).|
|9. Determinismus (`D-185`)|0,05|3,8|5,0|**5,0**|4,2|3,5|R2: 0 `ahash`, 0 `rand`, 0 `std::env`, `DetMap`/`XXH3-64`, injizierte Uhren.|
|10. Portabilität (x86/ARM64/Jetson)|0,04|4,0|4,8|**4,9**|4,3|4,2|R2: Pure Rust + `rustix` (`x86_64`/`aarch64`), kein `mmap`-UMA-Konflikt.|
|11. Migrations-/Umsetzungsrisiko|0,05|4,5|3,2|**3,0**|3,3|3,8|R0 hat geringstes Migrationsrisiko (Bestandscode); R2 verlangt 4 Green-Build-Wellen mit Stop-Loss.|
|12. Lizenz & Supply-Chain|0,04|3,8|4,9|**4,9**|4,2|3,2|R2: 6 MIT/Apache-2.0/CC0-Deps, 0 C-FFI; R3 (`fjall 3.1.0` MSRV 1.90 > 1.89; `heed` OpenLDAP).|
|**Gewichtete Summe (Basis)** `[H]`|**1,00**|**2,855**|**4,628**|**4,728**|**3,554**|**3,154**|**Empfehlung: R2 (Format 9S)**|

Die Sensitivitätsanalyse über vier unterschiedliche Gewichtungsprofile bestätigt die Stabilität dieses Rankings.

  

**Kippbedingungen und Aufwand (****`D-207 A5`****):** Option R2 kippt zugunsten von **R0 (Format 8 härten, Rückfall F1)**, wenn die Abnahme `B-539` (`AB-1`…`AB-4` grün und höchstens eine von `AB-5`/`AB-6` verfehlt) bestanden wird, wenn Migrationsrisiko mit ≥ 60 % dominiert oder wenn Welle 1 den Stop-Loss (> 9.000 neue LoC bzw. Gate nach drei Runden rot) verfehlt. Ein Wechsel auf **R3 (Rückfall F2: Format-9S-Log +** **`redb 5.0.1`** **nur für Hash-Zeiger)** greift ausschließlich, falls die eigenen Key-Runs in Welle 1 scheitern (`D-208 §2.1`); `fjall 3.1.0` (MSRV 1.90 > 1.89), `heed` (OpenLDAP + `mmap`) und `SlateDB` (`tokio` + Objektspeicher) scheiden aus. **R4 (SQLite)** kommt erst in Betracht, falls R0 und R2 scheitern und SQLite mit FTS5-`secure-delete` (ohne `contentless-delete`) 0 Restbytes sowie die Parallel-Suchziele erreicht. Der geschätzte Umsetzungsaufwand von R2 liegt bei **13.450 Produktions-LoC** (davon ~~1.400 LoC aus Bestand übernommen, ~12.050 LoC neu; Ablösung von 38.393 + 788 = 39.181 Prod-LoC bzw. 41.422 + 788 ≈ 42.200 Zeilen inkl. Inline-Tests) und **~~178 h Mindest-Messlaufzeit** über Wellen 0–3 (24 h + 30 h + 24 h + 100 h inkl. 35 h Stromtrennung `[D-207 §6.1]`).

  

### 4.2 Bewertung der Verschmelzungs- und Reduktionskandidaten V1–V6

|**Kandidat**|**Maßnahme**|**Machbarkeit**|**LoC-Gewinn**|**Risiko**|**Verifikationsaufwand**|**Entscheidung**|
|---|---|---|---|---|---|---|
|**V1 Crate-Ebene**|`contextra-checkpoint` → `store::backup` (`BackupSource` + `E-9`); `contextra-sys` auf `rustix 1.1.6` + `mmap` streichen; `sealed_blob` + `CMT-4` + `SubjectKeyStore` in `contextra-crypto`; `contextra-vector` verliert `-sys`|Hoch|~1.500 LoC (−1 Crate, −60 % Linux-Syscall-`unsafe` in `-sys`, gesamt 44 → ~25–29 `[H]`)|Gering (`-checkpoint` Fan-in = 0)|Hoch für `rustix` (ASan/Miri/`strace`)|**Umsetzen**|
|**V2 Store-intern**|`lsm`+`wal` → `log.rs`+`commit.rs`; `memtable` (16 Shards) → Ein-Schreiber-`PointerTable`; `sstable`+`compaction`+`manifest` → `index.rs`+`publish.rs`; `csg2`+`vis`+`time_index`+`segments` → `index_cache.rs`; `erasure/*` → `erase.rs`; 5 Budget-Dateien → `budget.rs`|Hoch|~25.000 Prod-LoC netto|Mittel (Neubau → Welle-1-Stop-Loss)|Hoch (`RT-01..14` + LazyFS + `dm-log-writes`)|**Umsetzen**|
|**V3 Index-Grenze**|Store hält Wahrheit (Log + Checkpoint + Keys); Engine/Text/Vector/Graph sind Cache über `CommitApplier` (`DurableView<'_>`) + `IndexCache`; `f32`-Rerank aus Log-Record|Hoch|~2.500 LoC in `engine`/`vector`/`text`|Mittel (Rebuild-Zeit bei defektem Cache → `M7`)|Mittel (`RT-12`, `INV-CACHE-1/2`)|**Umsetzen**|
|**V4 Port-Ebene**|`StorageEngine` (27 async) → `KvRead`+`KvCursor`+`CommitSink` (6 sync); `ErasureKernel` (13 async) → Store-API; `Vfs` → `Vfs9`; `BackupSource` neu|Hoch|~1.800 LoC in `ports` & Konsumenten|Gering (3-Schritt `D-194`)|Gering (1 Konformanz-Suite)|**Umsetzen**|
|**V5 Typ-Ebene**|In `-types`: `CommitSeq`, `ChunkSlot`, `GenerationId`, `EntityId(NonZeroU64)`, `SubjectId`, `SegmentId`, `KeyVersion`, `RegisterId`, `SourceId`, `DekId`, `ByteLen`, `Lsn`, `WallTrust`, `RetentionClass`, `EraseStage`, `DeploymentProfile::Micro`, `ContextraError::ErasureIo`. **Nicht** in `-types`: `ChunkRecord`/`DocumentManifest` (→ `-engine`)|Hoch|Schichtentflechtung (0 Ring-Inversion)|Gering|Gering (`tests/arch` + `size_of <= 24`)|**Umsetzen**|
|**V6 Test-Infrastruktur**|26 `StorageEngine`-Doubles → **1** `MemStore` + Konformanz-Suite; bestehendes `CrashVfs` + `AckLog` + `SimClock` auf `Vfs9` + Sektor-/Torn-/Reordering-/`errseq_t`-Modell erweitern; LazyFS + Differenztest gegen `redb`|Hoch|~4.500 Test-LoC in `text`/`graph`/`testkit`|Gering|Hocher ROI|**Umsetzen**|

### 4.3 Build-vs-Buy-Matrix (Abschnitt 5.3)

|**Baustein**|**Geprüfte Crates (Version, Lizenz, MSRV, Advisories, `unsafe`)**|**Entscheidung**|**Begründung**|
|---|---|---|---|
|**Block-Cache (S3-FIFO)**|`quick_cache 0.7.0` (MIT, 0.8 zieht `foldhash`+`parking_lot`); `moka 0.12.16` (Apache-2.0/MIT, 2026-UB/Leak-Issues `#548/#565/#605/#620`, `RUSTSEC-2026-0542`); `lru 0.19.0` (MIT, nicht scan-resistent)|**Selbst behalten**|Bestehendes `S3FifoCacheBackend` (~590 LoC) ist `#![forbid(unsafe_code)]`, 128-B-`CachePadded`, `DetMap`-deterministisch und scan-resistent.|
|**Prüfsummen & Krypto-Hash**|`blake3 1.8.7` (CC0/Apache-2.0, 0 RustSec); `crc32fast 1.5.6` (MIT/Apache-2.0, MSRV 1.63, 0 RustSec); `crc32c` (Apache-2.0)|**`blake3`** **+** **`crc32fast`** **behalten;** **`crc32c`** **streichen**|`SPEC §4 R-8` schließt `crc32c` aus; `blake3` deckt `H`/`D`/`K`/`M`/`M_rec`/`CMT-4` und `crc32fast` den 60-B-Frame-Kopf `C`.|
|**Fast Non-Crypto Hash**|`twox-hash 2.1.5` (MIT, MSRV 1.81, 3,4K SLoC, 0 RustSec, deterministisch); `xxhash-rust 0.8.10` (`no_std`); `ahash 0.8.12` (nicht deterministisch)|**`twox-hash`** **via** **`-types`** **behalten;** **`ahash`** **streichen**|Bereits in Ring 0 (`-types::DetMap`); 34–39× schneller als `blake3` auf kurzen Cache-Keys; sichert `D-185`.|
|**Pointer-Publikation**|`arc-swap 1.9.5` (MIT/Apache-2.0, MSRV Ed. 2018, 0 aktive RustSec, gekapseltes `unsafe`); `crossbeam-epoch 0.9.21` (MIT/Apache-2.0); `left-right 0.11.8` (MIT/Apache-2.0, 2× RAM)|**`arc-swap 1.9.5`** **kaufen (hinter** **`ViewCell`****)**|Wait-free 0-Lock-Read ohne RAM-Verdopplung; hinter `ViewCell` bleibt `-store` `#![forbid(unsafe_code)]` und unter Loom/Shuttle voll prüfbar.|
|**Queues (MPSC / SPSC)**|Store-intern: `std::sync::{Mutex, Condvar}` + `VecDeque`; Fassade `try_observe`: `rtrb 0.4.1` (MIT/Apache-2.0, `RUSTSEC-2026-0274` gepatcht ab `>= 0.3.5`); `crossbeam-channel`|**Store:** **`std`** **selbst bauen; Fassade:** **`rtrb >= 0.4.1`**|4 Prioritäts-Lanes (1/8-Quote + Coalescing) sind ~180 LoC auf `std::sync` (Loom/Shuttle-nativ); `rtrb >= 0.4.1` nur in Ring 4 für wait-freies L0→L1 `try_observe`.|
|**Syscall-Wrapper (****`-sys`****)**|`rustix 1.1.6` (Apache-2.0/MIT, MSRV 1.65, `linux_raw`, `RUSTSEC-2026-0486` gepatcht); `nix 0.31.3` (MIT, schwerer); `io-uring 0.7.15` (Anti-Liste `D-208`); `memmap2` (verboten `D-196`)|**`rustix 1.1.6`** **kaufen;** **`memmap2`** **streichen;** **`nix`****/****`io-uring`** **ablehnen**|Reduziert Linux-Syscall-`unsafe` um ~60 % ohne neue Lockfile-Abhängigkeit (bereits über `-crypto` enthalten); für neueste Linux-6.13..6.17-Flags (`RWF_ATOMIC`/`RWF_DONTCACHE`/`FALLOC_FL_WRITE_ZEROES`) bleibt bei Bedarf ein minimaler Fallback-Shim in `-sys`.|
|**Zeitquelle & Locks**|`std::sync::Mutex` (Linux 5-B-Futex seit Rust 1.62); `parking_lot 0.12.5` (nicht Loom-nativ); `BootClock` via `rustix::time::clock_gettime`|**`std::sync`** **im Store;** **`parking_lot`** **entfernen**|1:1-Loom-/Shuttle-Prüfbarkeit ohne Wrapper-Divergenz auf den 4 seltenen Kern-Locks.|
|**Kompression / Prefix / Bloom / Fence**|Präfix-Kompression + Fence-Pointer (~180 LoC, 0 Deps); Bloom-Filter (im Key-Run laut `D-207` E5 erst nach `M3`-Befund)|**Präfix/Fence selbst behalten; Bloom streichen**|Bei ≤ 4 Delta-Läufen + 1 Basis reicht Binärsuche im 4-KiB-Fence-Block; spart ~600 LoC + RAM (`M3` prüft Kippbedingung).|
|**Verifikation (Dev-only)**|`loom 0.7.3` (MIT, MSRV 1.73), `shuttle 0.9.10` (Apache-2.0), `proptest 1.11.0`, `redb 5.0.1`, `kani 0.68.0`|**Alle als Dev-/CI-Werkzeuge einsetzen**|Schließt die Loom-Attrappen-Lücke (`P18`) vollständig.|

Die fünf gezielten Abweichungen von `D-207`/`D-208` (`contextra-checkpoint`-Verschmelzung, `std::sync::Mutex` in `RankedMutex`, `ViewCell` statt Rang-30-Lock in Prod, `KeyVersion` im Key-Run, Präzisierung des Welle-1-Stop-Loss auf 9.000 LoC für Welle 1 allein) sind vollständig mit Evidenz und Kippbedingungen im Widerspruchsprotokoll (Kapitel 11.1) dokumentiert.

  

---

## 5. Zielarchitektur (Format 9S — Option R2)

### 5.1 Crate-Topologie und `capabilities.toml`-Delta

Alle Kanten zeigen streng nach unten (`INV-LAYER-1`); Ring 0 und `contextra-store` (Ring 1) enthalten kein `tokio` (`INV-LAYER-2`, `INV-ASYNC-1`); `unsafe` bleibt exklusiv auf `contextra-sys` und `contextra-simd` (ab 1.1 `contextra-ffi`) isoliert (`INV-UNSAFE-1`).

  

|**Crate**|**Ring**|**Änderung**|**Erlaubte Kanten (`may_depend_on`)**|**Features (Prod)**|
|---|---|---|---|---|
|`contextra-types`|0|Erweitert (`EntityId(NonZeroU64)`, `SubjectId`, `SegmentId`, `KeyVersion`, `RegisterId`, `SourceId`, `DekId`, `ByteLen`, `Lsn`, `WallTrust`, `RetentionClass`, `EraseStage`, `DeploymentProfile::Micro`, `ContextraError::ErasureIo`)|`[]`|`[]`|
|`contextra-sys`|0|**Unsafe-Insel 1:** `rustix 1.1.6`-Umstellung, `LockedSecret<N>`, `open_direct_readwrite`, `pwrite_aligned_dsync`, `fallocate_write_zeroes`, `probe_atomic_write_caps`; `mmap.rs` entfernt|`[]`|`[]`|
|`contextra-ports`|0|Ersetzt `StorageEngine`/`FrozenViews`/`ErasureKernel` durch synchrone `KvRead`, `KvCursor`, `CommitSink`, `CommitApplier`, `IndexCache`, `BackupSource`, `Vfs9`, `VfsFile9`|`['contextra-types']`|`default = []` (`async-ports` opt-in für `EmbeddingProvider`)|
|`contextra-crypto`|0|Ergänzt `compute_cmt4`/`verify_cmt4`, `EpochKeyAnchor`, `SubjectKeyStore`, `DeletionProofV4` (`ed25519-dalek 3.0.0` + `curve25519-dalek >= 5.1.0`), Argon2id `p = 4` (`Edge+`)|`['contextra-ports', 'contextra-types']`|`default = []` (`test-utils` dev-only)|
|`contextra-vector`|0|**Verliert Kante zu** **`contextra-sys`** (`mmap`/Dateischreiben über `IndexCache`)|`['contextra-ports', 'contextra-simd', 'contextra-types']`|`rabitq` (`mmap` gestrichen)|
|`contextra-text`|0|`InvertedIndex` synchron über `KvRead`+`IndexCache`; 20 Test-Doubles gestrichen|`['contextra-ports', 'contextra-types']`|`std`, `domain-vocabs`, `bm25f`, `inspect`|
|`contextra-store`|1|**Format 9S:** `#![forbid(unsafe_code)]`, **0** **`tokio`**, integriert `BackupSource`|`['contextra-crypto', 'contextra-ports', 'contextra-sys', 'contextra-types']`|`default = []` (`kern9` nur während Migration, entfällt Welle 4)|
|`contextra-checkpoint`|1|**GESTRICHEN** (Welle 4; ersetzt durch `contextra-store::backup`)|—|—|
|`contextra-engine`|3|Übernimmt `record.rs`; streicht `ViewSlot`; nutzt `Store<P>` / `DynStore`, `CommitApplier`, `IndexCache`|`['contextra-crypto', 'contextra-ports', 'contextra-store', 'contextra-text', 'contextra-types', 'contextra-vector']`|unverändert|
|`contextra`|4|**Verliert direkte Kante zu** **`contextra-store`** (alle Fassaden-Typen über `-types` & `-engine`; `wal_repair` durch `doctor`/`inspect_store_readonly` ersetzt)|`['contextra-engine', 'contextra-infer-http', 'contextra-ingest', 'contextra-ports', 'contextra-types']`|`http-embeddings`|

### 5.2 Modulbaum und Zeilenbudget (`crates/contextra-store/src/`)

|**Datei (intern `mod`, flache Re-Exports in `lib.rs`)**|**Welle**|**Ziel-LoC `[H]`**|**Verantwortung**|
|---|---|---|---|
|`lib.rs`|W1|180|`#![forbid(unsafe_code)]`, Zero-Panic-Lints, kanonische `pub use`-Oberfläche|
|`error.rs`|W0|410|`StoreError`, `CommitRefused`, `RejectReason`, `CodecError`, `DegradedCause`, `ErrorSeverity`, `From<StoreError>`|
|`profile.rs`|W0|430|Versiegelter `Profile`-Trait (`Micro`/`Edge`/`Standard`/`Regulated`), `ProfileLimits` (inkl. `MAX_LIVE_KEYS`, Shard-/TLV-Kappen, Scrub-Intervall), `StoreConfig<P>`|
|`sync.rs`|W0|310|3-Backend-Fassade (`std`/`loom`/`shuttle` + `compile_error!`), `ViewCell<T>`, `RankedMutex`, `LockScope`|
|`vfs.rs`|W0|640|`StoreEnv`, `RealFs9` (`O_DIRECT` + `STATX_DIOALIGN`, nie `O_DIRECT\|O_CREAT`, `RWF_DSYNC`, `RWF_DONTCACHE`, `RWF_ATOMIC`, `FALLOC_FL_WRITE_ZEROES`, `create_dir_durable`), `FileLease`, `reserved_emergency_fd`|
|`codec.rs`|W0|1.480|Panik-/allokationsfreie LE-Codecs: `store.sb` (inkl. `min_reader_format`, `hw_rollback_counter`, `last_host_fingerprint`, Scrub-Zähler), `CTXSG009`, `CFR9` (mit `writer_id`/`writer_epoch`/`writer_seq`), 104-B-Record (`key_box` + CMT-4 + `store_id`-only `X`), `KeyRunShard`, `CTXCK009`|
|`log.rs`|W1|1.020|Aktiver Log-Segment-Schreiber, zweistufige Header-Aktivierung (`Header + fdatasync` vor erster Gruppe), 4-KiB-Gruppen-Padding, Pre-Warming, `BLAKE3-128`-Kette `K` über `(rec_seq_i ‖ X_i)`, Rotation|
|`commit.rs`|W1|1.410|`ctx-commit`-Thread, 4 `Lane`s (`P0..P3`), adaptives Group-Commit, Writer-Wasserstand-Idempotenz (`WriterIdempotencyTable` + `batch_hash`), `KeyVersion`-OCC, Admission-Control (`KeyspaceFull`/`PointerTableFull`), `CommitTicket`, `SeqWaiter`, `LatestValue`|
|`index.rs`|W1|1.560|Strukturteilende `PointerTable` (kopierpfad-B-Baum, Fanout 32, kanonische PII-freie Struktur-Schlüssel `SmallKey ≤ 128 B`), `PointerEntry` (48 B), `KeyRunSet` (bereichs-partitionierte Basis-Shards `base_shards: Vec<KeyRunShard>` `≤ MAX_FILE_BYTES` + ≤ 4 Deltas, Store-DEK-AEAD, Präfix + Fence), `SegmentMap`, leihender `ScanCursor<'s>` (Key-Only & QD4-Prefetch), `LogScan<'s>`|
|`view.rs`|W1|740|`StoreView`, `Snapshot<'s, P>` (30-s-Lease + deterministische Revocation), `PinRegistry` (gedeckelt), `RetentionPin`-Index, `RecordRef`|
|`publish.rs`|W1|920|`StagedFile`, `DurableFileWitness` (`INV-PUB-1`), Checkpoint-Builder/Reader (mit TLV-Kappen), Ping-Pong-`store.sb` (ohne stillen Fallback bei validem Slot), `PublishedCheckpoint`, `MonotonicRollbackAnchor`-Anbindung|
|`recovery.rs`|W1|1.120|`open()`, lückenlose Log-Ende-Regel (inkl. Recovery-`X`-Neuberechnung, 4-Bedingungen-Torn-Header-Beweis, sofortiges `ftruncate(o) + fsync`), paralleles `ComputePool`-Replay, striktes `O_DIRECT`-`reload_cold()`, `last_host_fingerprint`-Prüfung, `prepare_shutdown()`, `inspect_store_readonly()`|
|`budget.rs`|W2|820|`BudgetLedger` + `Reservation<'_>` (inkl. gepinnter `PtNode`-Abrechnung), `AlignedPool`, `IoRateLimit`, `PressureState`, `EraseReserve` (`INV-ENOSPC-1`), `TbwTracker`|
|`cache.rs`|W2|640|Übernommenes `S3FifoCacheBackend` (128-B-`CachePadded`, `DetMap`/`XXH3-64`), `O_DIRECT`, QD4-Prefetch, > 64-KiB-Bypass|
|`erase.rs`|W2|1.480|Übernommenes `StoreGate`/`EraseFilter` + FADE-Umlagerung (Hot/Cold Art 1→2, `key_box`-Schlüsselupdate ohne `Subject-DEK`, fail-closed bei korrupter Quelle), 2 Checkpoints, `FileLease`-Haltepflicht vor `Purged`, 2-Stufen-`verify-erased`, `subjects.kdb`-Altslot-Recovery, 0-Wear-Hintergrund-Scrubber (`INV-SCRUB-1`)|
|`backup.rs`|W2|440|`BackupSource`-Implementierung (Checkpoint-Pin, Dateiliste + Digests, `erased_through` + `E-9`-Restore-Sperre)|
|`index_cache.rs`|W3|480|`IndexCache`-Port (`Kind 4`, Multi-Collection-Bündelung, `covered_seq`, `fingerprint`, Degrade + Rebuild)|
|`store.rs`|W1/3|700|`Store<P>`, `StoreInner`, `DynStore`, `DynSnapshot`, `Health`, `OpenReport`, `ShutdownReport`, `StoreStats`, `TypedStore`|
|**Gesamt**|—|**14.780**|**Zielkorridor 13.400–16.200 Prod-LoC** (W0: 3.270, W1 inkl. `store.rs`: 7.650 [≤ 9.000 Stop-Loss], W2: 3.380 [~1.400 übernommen], W3: 480; Migrations-CLI liegt außerhalb des Kerns in `contextra-cli` / Ring 4)|

### 5.3 Thread-/Aufgabenmodell und Datenflussdiagramm

Der Store betreibt genau **zwei** eigene OS-Threads (`ctx-commit` und `ctx-maint`) und berührt niemals einen `tokio`-Executor (`INV-ASYNC-1`). Aufrufer-Threads (Engine/`ComputePool`/FFI) kodieren und verschlüsseln Records lock-frei in vorreservierte `AlignedPool`-Puffer und lesen vollständig lock-frei über `ViewCell::load_full()`. Der Thread **`ctx-commit`** ist alleiniger Besitzer des aktiven Log-Segments, von `CommitSeq`, Kettenwert `K`, `IdempotencyTable`, aktiver `PointerTable`, `KeyVersion`-Tabelle und `LatestValue`-Registern; er bündelt priorisiert über `P0..P3` (1/8-Quote für niedrige Spuren; Solo-Schreiber 0 µs Delay, ab ≥ 2 Schreibern max. `250 µs` / `16` Einträge), prüft Idempotenz sowie `ExpectedVersion`, sichert mit exakt einem `fdatasync` auf 4-KiB-Grenzen und publiziert strikt in der Ordnung `confirmed_seq` → `PointerTable` → `ViewCell::store` (`Release`) → `CommitTicket`/`SeqWaiter` → `ApplyQueue`. Der Thread **`ctx-maint`** erledigt — gedrosselt über `IoRateLimit` (`8 / 32 MiB/s`) — Segment-Pre-Warming ab 50 % Füllstand, Key-Run-Flushes/Merges (Split bei `MAX_FILE_BYTES`), FADE-Umlagerung, `IndexCache`-Persistenz, Checkpoint-/Superblock-Publikation (`RANK_PUBLISH`), Subject-DEK-Widerruf (`RANK_KEYS`) und Altdatei-Bereinigung nach `PinRegistry`-/`BackupLease`-Freigabe.

  

```mermaid
flowchart LR
    subgraph Callers["Ring 3/4 Aufrufer & ComputePool (synchron)"]
        W["Schreiber (P0..P3)\nEncode + AEAD/CMT-4 in AlignedBuf"]
        R["Leser (Snapshot & ScanCursor)\n0 Locks, Zero-Copy"]
        IDX["Indizes (Text, Vector, Meta, Vis, Graph)"]
    end

    subgraph Store["contextra-store Ring 1 (Format 9S · 0 tokio · forbid unsafe)"]
        CT["ctx-commit Thread\nLanes P0-P3 · OCC (KeyVersion) · Idempotenz"]
        VC(("ViewCell&lt;StoreView&gt;\nArcSwap in Prod / RwLock in Loom"))
        MT["ctx-maint Thread (IoRateLimit)\nPrewarm · KeyRuns · FADE · Publish · Backup"]
        SC["S3-FIFO Cache\n128-B CachePadded · XXH3-64 DetMap"]
        BUD["BudgetLedger + EraseReserve\nReservation&lt;'_&gt; · TBW-Zähler"]
    end

    subgraph Disk["data_dir via Vfs9 / contextra-sys (rustix 1.1.6)"]
        LOG["log-*.cseg (Kind 1/2)\nValue-Log & Relocated"]
        KRN["idx-*.cseg (Kind 3)\nKey-Runs (Pointer + KeyVersion)"]
        IC["idx-*.cseg (Kind 4)\nIndex-Caches (ableitbar)"]
        CKPT["ckpt-*.cckp\nAtomarer Checkpoint"]
        SB["store.sb (Slot A / B · 8 KiB)\nEinziger Publikationspunkt"]
        KEYS["keys/keys.hdr &amp; keys/subjects.kdb\nGetrenntes 2-Slot-Schlüsselmedium"]
    end

    W -->|"Reservation"| BUD
    W -->|"CommitBatch"| CT
    CT -->|"4-KiB pwrite + fdatasync"| LOG
    CT -->|"Release Store"| VC
    CT -.->|"DurableView (entkoppelt)"| IDX
    R -->|"load_full (0 Locks)"| VC
    VC --> SC -->|"O_DIRECT 4 KiB"| LOG
    VC --> SC -->|"O_DIRECT 4 KiB"| KRN
    MT -->|"FADE / Merge"| LOG
    MT --> KRN
    IDX <-->|"IndexCache Port"| MT
    MT --> IC
    MT -->|"DurableFileWitness"| CKPT -->|"4-KiB Slot Switch"| SB
    MT -->|"Release Store"| VC
    MT -.->|"3-Phasen KEK-Rotation"| KEYS
```

### 5.4 Dateiliste im `data_dir` (5 Dateiarten statt 11 in Format 8) und Erstanlage-Kette

|**Datei / Verzeichnis**|**Größe / Namensschema**|**Eigentümer**|**Integrität & Sync-Regel**|
|---|---|---|---|
|`.dirlock`|0 B|`open()` / `close(self)`|Exklusives `File::try_lock()` (`flock(2)` in Rust 1.89), unmittelbar nach Verzeichnisanlage in `open()`, bleibt beim `Drop` bestehen (verhindert Inode-Race). Einheitlicher Dateiname in 9S und SPEC (kein `LOCK`).|
|`store.sb`|Exakt **8.192 B** (2 × 4.096 B)|`ctx-maint` (`RANK_PUBLISH`) / `open()`|Gepuffert vorab angelegt + `fsync` + `sync_dir`; schreibt nur inaktiven Slot (`gen & 1`), `fdatasync` (+ optional `RWF_ATOMIC` ab Linux 6.13 mit HW-AWUPF); `BLAKE3-256` `H` + keyed `M`.|
|`ckpt-{id:016x}.cckp`|Variabel (`≤ MAX_FILE_BYTES`)|`ctx-maint`|Einmalige 64-Bit-Hex-ID, `fsync` + `sync_dir` → `DurableFileWitness` vor Superblock-Switch; `BLAKE3-256` `D` im Superblock gespiegelt.|
|`log-{id:016x}.cseg` (Art 1/2)<br>`idx-{id:016x}.cseg` (Art 3/4)|`Kind 1/2/3/4` (`≤ MAX_FILE_BYTES`)|`ctx-commit` (`Kind 1`) / `ctx-maint` (`Kind 2..4`)|Feste 25-Zeichen-Dateinamen (nie `ENAMETOOLONG`). Zwei Präfixe trennen Wahrheit (`log-`) von ableitbaren Strukturen (`idx-`) ohne Öffnen jeder Datei (Clean-Open `≤ 15 ms`). `kind` im Kopf bleibt die verbindliche Prüfung (fail-closed bei Präfix-/`kind`-Widerspruch). Neue Dateien entstehen stets gepuffert (`fsync` + `sync_dir`) vor jeder `O_DIRECT`-Nutzung (`INV-LOG-1`, `INV-LOG-5`).|
|`RESERVE`|`16 / 64 / 192 MiB` (`INV-ENOSPC-1`)|`budget.rs`|Beim Öffnen per `fallocate(0)` (< 5 ms) + `fsync` + `sync_dir`; nur bei `ENOSPC`/`EDQUOT` (`ReadOnlyDegraded`) für Löschung freigegeben.|
|`keys/keys.hdr`, `keys/subjects.kdb`|`0600`, idealerweise externes Volume / TPM2-NV / KMS|`contextra-crypto` (`RANK_KEYS`)|`keys.hdr` (Argon2id + Store-DEK + Offline-Recovery), `subjects.kdb` (2-Slot-Ping-Pong unter Epochen-KEK, 3-Phasen-Rotation mit `open()`-Nachlauf für Altslot-Löschung); niemals im Daten-Log oder Checkpoint.|

**Verbindliche Erstanlage-Kette (`INV-PUB-3`):** Vor der ersten Commit-Bestätigung eines neu angelegten Stores gilt strikt: (1) jedes neu angelegte Zwischenverzeichnis von oben nach unten `create_dir` → `sync_dir(parent)`; (2) `create_dir(data_dir)` → `sync_dir(parent(data_dir))` (scheitert `sync_dir(parent)` nur mit `EACCES`/`EROFS` auf einem schreibgeschützten Root-Mount, wird `OpenReport.parent_dir_synced = false` gemeldet; jeder andere Fehler bricht fail-closed ab); (3) `.dirlock` anlegen + `flock` + `sync_dir(data_dir)`; (4) bei Verschlüsselung `create_dir(keys/)` → `sync_dir(data_dir)` → `keys.hdr` + `subjects.kdb` schreiben + `fsync` + `sync_dir(keys/)`; (5) initialen `ckpt-0000000000000000.cckp` schreiben + `fsync` + `sync_dir(data_dir)`; (6) `store.sb` (8.192 B, Slot 0 Gen 0 und Slot 1 Gen 1) schreiben + `fsync` + `sync_dir(data_dir)`; (7) `RESERVE` per `fallocate(0)` + `fsync` + `sync_dir(data_dir)`. Erst danach gibt `Store::open()` ein Handle zurück. *(Hinweis zu Format 8: `lsm/recovery.rs:306–309` ruft bereits `vfs.sync_dir(parent)` für den direkten Elternordner auf und `open_or_create_keys` synct `data_dir` für `keys.hdr`; dort fehlen lediglich höherliegende Zwischenverzeichnisse sowie die Normalisierung relativer Pfade mit `parent() == ""`.)*

---

## 6. Implementierungsspezifikation (Kern des Auftrags)

Alle folgenden Spezifikationen und Rust-Signaturen sind streng auf **Rust 1.89.0 (Edition 2021)**, `#![forbid(unsafe_code)]` im Store, 0 `tokio` in Ring 0/1, Zero-Panic (`-F`) und den Rust-1.89-Lint `mismatched_lifetime_syntaxes` ausgerichtet.

  

### 6.1 Port-Traits (`contextra-ports`)

Die neuen synchronen Speicher-Ports lösen den 27-Methoden-`StorageEngine`-Trait und den 13-Methoden-`ErasureKernel`-Trait vollständig ab. Da GAT-basierte Lending-Iterator-Traits in Rust 1.89 nicht `dyn`-kompatibel sind, verwendet `KvCursor` eine direkt leihende `advance(&mut self) -> Result<Option<(&[u8], &[u8])>>`-Methode, die Zero-Copy-Borrowing mit `Box<dyn KvCursor + 'a>` verbindet.

  

|**Trait (`Send`/`Sync`-Grenze)**|**Methoden & Semantikvertrag (Vor-/Nachbedingung, Idempotenz, Blockieren, Abbruch, Fehler)**|
|---|---|
|**`KvCursor: Send`**|`advance(&mut self) -> Result<Option<(&[u8], &[u8])>>`: _Vor:_ gültiger Snapshot; _Nach:_ streng aufsteigende Schlüssel, 0 Heap-Allocs im Heißpfad, `Ok(None)` = Ende; _Blockieren:_ synchrones blockweises Lesen; _Abbruch:_ prüft `stop()` alle 64 Schritte → `Err(Timeout)`; _Fehler:_ `SnapshotExpired`, `ChecksumMismatch`, `Timeout`, `Io`. `seek(&mut self, target: &[u8]) -> Result<()>`: positioniert per Fence-Binärsuche auf ersten Schlüssel `>= target`; idempotent.|
|**`KvRead: Send + Sync`**|`seq(&self) -> CommitSeq`: O(1), unveränderlich über Snapshot-Lebensdauer. `get(&self, key: &[u8]) -> Result<Option<Bytes>>`: Zero-Copy-fähig (`Bytes` teilt Cache-Block bei unverschlüsseltem Hit); _Fehler:_ `SnapshotExpired`, `Erased`, `ChecksumMismatch`, `Io`. `cursor<'a>(&'a self, start, end, stop) -> Result<Box<dyn KvCursor + 'a>>`: keine 100k-Sammelgrenze; `stop` ist `Send + Sync`.|
|**`CommitSink: Send + Sync`**|`submit_opaque(&self, lane: WriteLane, ops: &[OpaqueOp<'_>]) -> Result<CommitHandle>`: _Vor:_ `!ops.is_empty()`; _Nach:_ **nicht-blockierende** Annahme, identisch zu `Store::commit` — `CommitHandle` ist die port-seitige Projektion von `CommitTicket` und wird erst durch `wait`/`wait_timeout`/`await` zur Dauerhaftigkeitszusage; _Fehler:_ `Overloaded`, `ReadOnlyDegraded`, `Poisoned`, `InvalidInput`. `commit_opaque_blocking(&self, lane, ops) -> Result<CommitSeq>` (Standard-Impl: `submit_opaque(..)?.wait()`) bleibt **ausschliesslich** fuer Verwaltungs- und CLI-Pfade; Ring-3-Indizes (`contextra-text`, `-vector`) duerfen sie auf dem `ComputePool` nicht aufrufen (`tests/arch`-Gate, `INV-ASYNC-1`), da ein blockierendes `fdatasync` auf dem Rechenpool genau den Stau erzeugt, den der 0-Lock-Lesepfad vermeidet.|
|**`CommitApplier: Send + Sync`**|`apply(&self, view: &DurableView<'_>) -> Result<()>`: _Vor:_ `view.commit_seq` bereits durabel; _Nach:_ Indizes aktualisiert, **0 Disk-I/O**; **idempotent** bei wiederholter `commit_seq` (`I-PORT-2`); _Fehler (__`R-10`__,_ _`INV-CACHE-1`__):_ vergiftet Store niemals, sondern löst Index-Rebuild aus. `on_generation_cutover(...) -> Result<()>` (Standard-Impl: `Ok(())`): benachrichtigt RAM-Sichten über atomaren Generationswechsel.|
|**`IndexCache: Send + Sync`**|`load(&self, kind: IndexKind, expected_fingerprint: [u8; 16]) -> Result<Option<Box<dyn CacheReader>>>`: _Nach:_ liefert `Ok(None)` bei fehlender, defekter oder Fingerprint-abweichender Datei (`INV-CACHE-1`). `store(&self, kind, covered_seq, fingerprint, source: &mut dyn BlockSource) -> Result<()>`: schreibt geprüfte 4-KiB-Blöcke (`BlockSource: Send`), publiziert beim nächsten Checkpoint. `invalidate(&self, kind) -> Result<()>`: verwirft fehlerhaften Cache für Rebuild.|
|**`BackupSource: Send + Sync`**|`begin_backup(&self) -> Result<(BackupManifest, Box<dyn BackupLease>)>`: pinnt aktuellen Checkpoint + alle referenzierten Dateien gegen `unlink` bis `Drop` der `BackupLease`. `verify_restore_eligible(&self, manifest, current_erased_through) -> Result<()>`: lehnt Wiederherstellung fail-closed ab (`PolicyViolation`), wenn `manifest.ckpt_seq < current_erased_through` (`E-9`-Tombstone-Restore-Sperre).|
|**`VfsFile9: Send + Sync`** **&** **`Vfs9: Send + Sync + 'static`**|Vollständig synchroner Datei-/FS-Port (`pread`, `pwrite`, `pwrite_dsync`, `pwrite_dontcache`, `sync_data`, `sync_all`, `preallocate`, `write_zeroes_hw`, `advise_dontneed`, `open`, `open_direct`, `lock_exclusive`, `sync_dir`, `unlink`, `list_dir`, `fs_class`, `free_bytes`). Standard-Impl `is_empty(&self)` delegiert an `len()`.|

### 6.2 Öffentliche Store-API (`contextra-store`) mit Rückverfolgung

|**Methode (Vollsignaturen in §6.12)**|**SPEC / Invariante**|**Ersetzte Fähigkeit (S-02 / Format 8)**|**Blockierverhalten & Determinismus**|
|---|---|---|---|
|`Store::<P>::open(dir, cfg, env, keys, applier)`|`INV-RECOVER-1`, `INV-CFG-1/2`, `INV-LOG-2`, `D-183`|`LsmStorage::open` / `open_with_applier`|Blockierend (I/O + Replay); deterministisch über `StoreEnv`.|
|`Store::commit(&self, lane, batch) -> Result<CommitTicket, CommitRefused>`|`INV-COMMIT-1`, `INV-IDEM-1`, `INV-ROB-9`, `D-187`|`LsmStorage::submit_commit`|**Nicht-blockierend** (sofort `CommitRefused` bei voller Spur/Budget).|
|`CommitTicket::{wait, wait_timeout}` & `impl Future`|`D-01`, `D-89`, `INV-ASYNC-1`|`.await` auf `submit_commit`|Synchron blockierend oder Executor-agnostisches `Future` (0 `tokio`).|
|`Store::snapshot(&self) -> StoreResult<Snapshot<'_, P>>`|`INV-SEARCH-1`, `INV-CUTOVER-1`|`pin_current` + `ViewSlot`|**0 Locks** (`ViewCell::load_full()`), 30-s-Lease.|
|`Store::seq_waiter(&self) -> SeqWaiter`|`INV-LOG-3`, `INV-ASYNC-1`|`watch_visible_seq`|Synchroner `Condvar`+`AtomicU64`-Empfänger (`wait_for`).|
|`Snapshot::{seq, collection_generation, get, get_many_sorted, cursor, log_scan}`|`INV-SEARCH-1/3`, `D-186`, `D-196`, `B-549`|`get_*`, `scan_*`, `scan_prefix_blocks`|0 Locks; Cache-Hit 0 Syscalls (`Single`); `cursor` 0 Allocs ohne 100k-Limit; `get_many_sorted` QD4-Prefetch.|
|`Store::latest(&self, register: RegisterId) -> Option<LatestValue>`|`D-207` E7 (`B-538`)|Neu (Physical AI Weltzustand)|O(1), 0 Disk-I/O, aus RAM-Register (im Checkpoint gesichert).|
|`Store::{resolve_seq_at_boottime, resolve_seq_at_wall_ms, update_wall_trust}`|`INV-ROB-5`, `D-188`, `D-202`, `D-203`|`resolve_time_at` (`time_index`)|O(log N) auf Checkpoint-Typ-7; Wanduhr ordnet niemals.|
|`Store::{plan_erase, execute_erase, verify_erased, enforce_purge_deadlines, read_gate}`|`INV-DELETE-1..5`, `INV-ENOSPC-1`, `D-203`|`erasure_kernel`, `purge_*`, `source_record`, `mark_source_purged`|Ein-Weg-FADE-Löschlauf, 2 Checkpoints, 2-Stufen-`verify-erased`, O(1)-`ReadGate`-Handle.|
|`Store::{health, stats, budget_ledger}`|`R-10`, `INV-MEM-1`, `D-201`|`is_closed`, `is_poisoned`, `is_read_only_degraded`, `budget_ledger`, `pressure_receiver`|Lock-freie Atomics (physische Bytes, WA-Quote, aktive Pins, `erased_through`).|
|`Store::reload_cold(&mut self)`|`R-4`, `R-10` (`fsyncgate`)|Neu (Rückkehr aus `Poisoned`)|Schließt alle FDs, verwirft RAM/Cache, öffnet Log-Ende strikt via `O_DIRECT`.|
|`Store::{prepare_shutdown, close}`|`D-199`, `SPEC §5.5`|`shutdown`, `wait_shutdown`, `close`|Idempotentes `prepare_shutdown`; besitznehmendes `close(self)` schließt offene Snapshots zur Compile-Zeit aus.|
|`Store::into_dyn(self) -> DynStore` & `DynStore`/`DynSnapshot`|`D-190`, `D-204`|`LsmStorage` in CLI / FFI|0-Cost-Type-Erasure über `Arc<StoreInner>` mit vollständiger Methoden-Delegation.|
|`impl CommitSink / IndexCache / BackupSource for Store<P>`|`INV-CACHE-1`, `E-9`|`csg2` + `contextra-checkpoint`|Einheitliche Segment-Publikation und `E-9`-gesicherte Backups.|
|`inspect_store_readonly(dir, env)`|`SPEC §9.3` (`doctor`)|`inspect_wal_dir` (ersetzt `repair_wal`)|Rein lesend, 0 Mutationen im `data_dir`.|

### 6.3 Typregister, Invarianten, Konstanten und Fehler-Hierarchie

Alle reservierten Null-IDs werden durch `NonZeroU64`/`NonZeroU32`-Newtypes zur Compile-Zeit ausgeschlossen (`D-94`, kein `u64::MAX`-Sentinel).

  

|**Typ (`contextra-types`, Ring 0)**|**Repräsentation & Größe**|**Erzwungene Invariante & Einheit**|
|---|---|---|
|`EntityId`|`struct EntityId(NonZeroU64)` — 8 B (`Option` = 8 B)|`get() >= 1`; `try_new(0) -> Err(InvalidInput)` (`B-57`, P20).|
|`SubjectId`|`struct SubjectId(NonZeroU64)` — 8 B (`Option` = 8 B)|Streng monotone Betroffenen-ID (`>= 1`, nie wiederverwendet `INV-ID-1`); `None` = kein Personenbezug.|
|`SegmentId`|`struct SegmentId(NonZeroU64)` — 8 B|Einmalige Segment-ID (`>= 1`, `log-{id:016x}.cseg` bzw. `idx-{id:016x}.cseg`, `INV-ID-1`).|
|`WriterId`|`struct WriterId(NonZeroU64)` — 8 B (`Option` = 8 B)|Eindeutige Schreiber-ID für raten- und zeitunabhängige Idempotenz (`INV-IDEM-2`, `D-NEU-7`).|
|`KeyVersion`|`struct KeyVersion(NonZeroU64)` — 8 B|Direkt die mutierende **`CommitSeq`** (`>= 1`, strikt monoton auch über Tombstone-Elision hinweg, **ABA-frei**, `B-4`) für Dokument-OCC.|
|`RegisterId`|`struct RegisterId(NonZeroU64)` — 8 B|Kennung eines Latest-Value-Registers (`>= 1`).|
|`SourceId`|`struct SourceId(NonZeroU32)` — 4 B|Quellen-ID (`>= 1`) für `erase_source` (`D-188`).|
|`DekId`|`struct DekId(NonZeroU32)` — 4 B (`Option` = 4 B)|Schlüssel-ID in `keys/subjects.kdb` (`None` = Store-DEK, `Some` = Subject-/Doc-/Hold-DEK, `INV-ID-1`).|
|`ByteLen`|`struct ByteLen(u32)` — 4 B|Geprüfte Record-Länge in Bytes (`<= MAX_RECORD_BYTES` des Profils).|
|`Lsn`|`struct Lsn { segment_id: SegmentId, offset_div8: u32, len: ByteLen }` — 16 B|8-B-ausgerichteter physischer Record-Zeiger (adressiert bis 32 GiB je Segment).|
|`DeploymentProfile`|`enum { Micro = 1, Edge = 2, Standard = 3, Regulated = 4 }` — 1 B|Persistierung stets über explizites `ProfileId`, nie `as u32` (`SPEC §5.9`).|
|`WallTrust`|`enum { Untrusted = 0, Rtc = 1, Synced = 2 }` — 1 B|Wanduhr-Vertrauensgrad (`D-203`, `D-207`).|
|`RetentionClass`|`enum { StandardPii = 0, StatutoryLog = 1, LegalHold = 2, Ephemeral = 3 }` — 1 B|EU-Aufbewahrungsklasse im 104-B-Record-Kopf (`SPEC §9.2`).|
|`EraseStage`|`enum { Retired = 0, Gated = 1, CryptoErased = 2, Purged = 3, Restricted = 4 }` — 1 B|Vollständige 5-stufige Löschsemantik (`SPEC §9.2`).|
|`DegradedCause`|`enum { NoSpace = 1, QuotaExceeded = 2, ReadOnlyFilesystem = 3 }` — 1 B|Unterscheidet `ENOSPC`/`EDQUOT` (Löschen weiter möglich) von `EROFS` (auch Löschen gesperrt, `D-NEU-10`).|
|`RollbackAnchorKind`|`enum { None = 0, Tpm2NvCounter = 1, EmmcRpmb = 2, ExternalAnchor = 3 }` — 1 B|Kennzeichnet den optionalen externen Hardware-Rollback-Anker (`D-NEU-12`).|

**Neue Invariante** **`INV-VIEW-2`** **(Sichtvollständigkeit & Sichtkosten, `D-209`):** Sie schreibt fest, was `D-207 §3.7.2` (Z. 694: „`snapshot()` klont … einen `Arc<StoreView>` (Zeigertabelle, Läufe, Datei-Handles)“) bereits vorsieht und das in diesem Entwurf ausdrücklich erhalten bleiben muss. Jede Information, die `Snapshot::get`, `Snapshot::cursor` oder `Snapshot::log_scan` benötigt, liegt vollständig im publizierten `Arc<StoreView>`; ein Leser greift nach `ViewCell::load_full()` auf keinen weiteren gemeinsam veränderlichen Zustand zu. Daraus folgen zwei prüfbare Pflichten: (1) `StoreView` trägt `pointer_table`, `key_runs` und `segments` (nicht nur `visible_seq` + `generations`) — sonst ist der Lesepfad trotz `ArcSwap` nicht lock-frei; (2) die Zeigertabelle ist **strukturteilend**, sodass eine Publikation `O(k · log32 n)` kostet und nicht `O(n)` — sonst erkauft der lock-freie Lesepfad sich eine lineare Commit-Latenz. Einzige zulässige Ausnahme ist das Löschgate: Es wird je Zugriff live über `StoreInner::read_gate` geprüft (eine `Relaxed`-Atomic-Last), damit `erase` auch für bereits laufende Snapshots sofort wirkt (`INV-DELETE-2`); `StoreView::gate_epoch` ist nur Cache-Hinweis. Gates: `pt_commit_is_logarithmic`, `pt_reader_sees_no_torn_view`, `pt_resident_bytes_matches_ledger` (§7, Welle 1).

  

**Zusätzliche normative Invarianten (Format 9S, neben unveränderten `INV-LOG-1..3`, `INV-PUB-1/2`, `INV-RECOVER-1/2`, `INV-DELETE-1..5`, `INV-ENOSPC-1`, `INV-IDEM-1`, `INV-VIEW-2`):**

- **`INV-LOG-4` (`D-NEU-1`, `D-NEU-3`):** `XXH3-64` (`X`) nutzt den rein `store_id`-abhängigen Seed und nullt `commit_seq`/`X`/`M_rec` im Prüfsummen-Input; `K` bindet `(rec_seq_i ‖ X_i)` je Record; Recovery berechnet `X` über alle Rumpfbytes jedes Records neu, bevor ein Frame akzeptiert wird.
- **`INV-LOG-5` (`D-NEU-2`):** Kein Commit-Frame wird in ein Log-Segment geschrieben, bevor dessen 4-KiB-`SegmentHeader` per `fdatasync` gesichert ist; ein beweisbar unbestätigter Torn-Activation-Header wird entfernt, seine `SegmentId` niemals wiederverwendet.
- **`INV-PUB-3` (`D-NEU-6`):** Jedes neu angelegte Verzeichnis bis einschließlich des Elternverzeichnisses von `data_dir` wird vor erster Bestätigung per `sync_dir` gesichert; ein kryptografisch valider neuerer Superblock-Slot fällt bei defektem oder fehlendem Checkpoint niemals still auf den älteren Slot zurück.
- **`INV-RECOVER-3` (`D-NEU-5`):** `reload_cold()` nach einem Sync-Fehler liest das Log-Ende strikt über verifiziertes, nicht auf gepuffertes I/O zurückfallendes `O_DIRECT`; fehlt diese Garantie, bleibt der Store fail-closed im Zustand `Poisoned`.
- **`INV-DELETE-6` (`D-NEU-4`, `D-NEU-10`):** Nie bestätigte Bytes hinter einem erkannten Log-Abriss werden beim Öffnen per `ftruncate(o) + fsync` aus der aktiven Datei entfernt und das Segment unter `INV-DELETE-5` fristgebunden umgelagert; `Purged` wird erst nach vollständiger Freigabe aller offenen Alt-FDs (`FileLease`) und abgeschlossenem `subjects.kdb`-Altslot-Überschreiben gemeldet.
- **`INV-IDEM-2` (`D-NEU-7`, Zusage-Erweiterung zu `INV-IDEM-1`):** Jeder registrierte Writer `(writer_id, writer_epoch)` besitzt einen persistenten, raten- und zeitunabhängigen Sequenz-Wasserstand samt `last_batch_hash`; Wiederholungen der letzten Sequenz mit gleichem Inhalt werden unabhängig von Zwischenlast oder Neustart dedupliziert, abweichende Inhalte oder veraltete Epochen fail-closed abgelehnt.
- **`INV-KEY-1` (`D-NEU-8`):** Schlüssel im Index sind kanonische, PII-freie Struktur-Schlüssel (`≤ MAX_KEY_BYTES = 128 B`) in lexikografischer Byte-Ordnung; at-rest sind alle `KeyRun`-Blöcke und Record-`key_box`-Bereiche bei Verschlüsselung unter dem `Store-DEK` AEAD-geschützt.
- **`INV-CAP-1` (`D-NEU-9`):** Jede im RAM oder Checkpoint wachsende Struktur (`MAX_LIVE_KEYS`, `KEYRUN_MAX_BASE_SHARDS`, `POINTER_TABLE_HARD_CAP` inkl. gepinnter Pfadkopien, Snapshots, Writer, Register, Retention-Pins, Boot-Epochen, Löschjobs, ApplyQueue) besitzt eine harte Profil-Obergrenze und lehnt Überschreitungen vor Disk-I/O typisiert ab.
- **`INV-SCRUB-1` (`D-NEU-11`):** Versiegelte Segmente werden zyklisch ohne Flash-Schreibverschleiß per `O_DIRECT` + `RWF_DONTCACHE` geprüft; defekte ableitbare Schichten (`Kind 3/4`) heilen selbst aus dem Log, defekte Wahrheitssegmente (`Kind 1/2`) werden persistent markiert und in FADE/`verify-erased` fail-closed behandelt.
- **`INV-MIG-1` (`D-NEU-12`):** Formatmigrationen erfolgen ausschließlich Side-by-Side ohne Veränderung der Quelle; `min_reader_format` und `incompat_flags` verhindern Downgrades fail-closed.
- **`INV-ROLLBACK-1` (`D-NEU-12`):** `boot_epoch` steigt bei jedem `boot_id`-, `last_host_fingerprint`- (VMGenID/FS-UUID), Crash- oder `CLOCK_BOOTTIME`-Rücksprung streng monoton; bei aktivem `HW_ROLLBACK_ANCHOR` scheitern zurückgespielte Datenträgerstände fail-closed mit `RollbackDetected`.

**Kanonische Konstanten (`contextra-types`, `R-14` — einzige Definition):** `STORE_FORMAT_V9: u32 = 9 [F]`, `IO_ALIGN: usize = 4_096 [F]`, `MAX_KEY_BYTES: usize = 128 [F]`, `INLINE_VALUE_MAX: usize = 128 [P]` (Kalibrierziel: 200-B-WA auf R0/R2), `SNAPSHOT_LEASE_SECS: u64 = 30 [P]` (Kalibrierziel: L2-Deliberation auf R1/R2), `GROUP_WINDOW_US_MAX: u64 = 250 [P]` (Kalibrierziel: `EXP-2` auf R0/R1/R2), `GROUP_MAX_ITEMS: usize = 16 [P]` (`EXP-2`), `RELOCATE_DEAD_RATIO_BPS: u16 = 5_000 [P]` (Kalibrierziel: Space-Amp `≤ 2,0×` in `EXP-1` auf R0/R2), `KEYRUN_MAX_DELTAS: usize = 4 [F]`, `KEYRUN_MAX_BASE_SHARDS_MICRO / EDGE / BASE: usize = 6 / 10 / 16 [F]`, `MAX_LIVE_KEYS_MICRO / EDGE / BASE: u64 = 250_000 / 1_500_000 / 10_000_000 [P]` (Kalibrierziel: `M4`/`EXP-9` auf R0/R2/R1), `MAX_WRITERS_MICRO / EDGE / BASE: usize = 256 / 1_024 / 4_096 [P]` (`M4`), `MAX_ACTIVE_SNAPSHOTS_MICRO / EDGE / BASE: u32 = 16 / 64 / 256 [P]` (`M4`), `PT_FANOUT: usize = 32 [P]` (`M3`), `PT_ENTRY_BYTES: usize = 48 [F]`, `KEYRUN_RESTART_INTERVAL: usize = 16 [P]` (`M3`), `SCRUB_INTERVAL_DAYS_MICRO / EDGE / BASE / REGULATED: u32 = 30 / 14 / 14 / 7 [P]` (`EXP-8` auf R0/R2), `SCRUB_RATE_MIB_S_MICRO / EDGE / BASE / REGULATED: u32 = 2 / 8 / 32 / 16 [P]` (`EXP-8` auf R0/R2), `PURGE_DEADLINE_HOURS_REGULATED / BASE: u32 = 24 / 168 [P]` (`AB-6`), `OFFLINE_PII_GRACE_DAYS_REGULATED / BASE: u8 = 0 / 7 [F]`, `MAX_LOCKED_VAULT_BYTES: usize = 524_288 [F]` *(kanonisch in `contextra-types`, von `contextra-sys` re-exportiert)*, `MAX_EINTR_RETRIES: u32 = 16 [F]`.

**Fehler-Hierarchie & `size_of <= 24` (`R-6`):** Bestehende `ContextraError`-Varianten bleiben unverändert `[contextra-types/src/error.rs]`. Am **Ende** wird genau eine Variante angehängt: `ErasureIo { stage: ErasureIoStage, os_errno: Option<i32> }` (12 B Payload → `size_of::<ContextraError>() <= 24` bleibt erfüllt, da bestehende Varianten wie `MemoryBudgetExceeded { used_mb: u64, limit_mb: u64 }` bereits 16 B Payload + Tag = 24 B belegen). `StoreError` ergänzt `ReadOnlyFilesystem`, `FdExhausted`, `SnapshotLimitReached { max: u32 }`, `ColdReloadRequiresDirectIo { fs_class: FsClass }`, `MissingCheckpoint { ckpt_id: u64 }`, `RollbackDetected { on_disk: u64, anchor: u64 }`, `EraseBlockedByLeakedSnapshot { active_leases: u32 }` sowie in `CommitRefused`: `KeyspaceFull`, `PointerTableFull`, `WriterTableFull`, `CheckpointBudgetExceeded`, `KeyTooLarge`, `ReadOnlyDegraded { cause: DegradedCause }`. `StoreError` klassifiziert deterministisch über `severity() -> ErrorSeverity::{Retryable, Permanent, Poisoned}` und projiziert verlust- und PII-frei nach `ContextraError` (`ErasureIo → ErasureIo`, `DeadlineExceeded → Timeout`, `LaneFull → Overloaded`, `RestoreBlockedByErasure → PolicyViolation`, `Poisoned → Poisoned { cause: FsyncFailed }`).

  

### 6.4 Abhängigkeiten je Crate (Verifiziert Stand 2026-12-18)

|**Crate**|**Endgültige externe Produktions-Abhängigkeiten (Version, Features, Lizenz)**|**Entfernte Abhängigkeiten**|
|---|---|---|
|**`contextra-store`** (Ring 1)|`arc-swap = "=1.9.5"` (MIT/Apache-2.0, MSRV Ed. 2018), `blake3 = "=1.8.7"` (`default-features=false, features=["std"]`, CC0/Apache-2.0), `bytes = "=1.12.2"` (MIT, patcht `RUSTSEC-2026-0007`), `crc32fast = "=1.5.6"` (MIT/Apache-2.0), `thiserror = "=2.0.20"` (MIT/Apache-2.0), `tracing = "=0.1.44"` (MIT). _Dev/Cfg-only:_ `loom = "=0.7.3"` (`cfg(contextra_loom)`), `shuttle = "=0.9.10"` (`cfg(contextra_shuttle)`), `proptest = "=1.11.0"`, `redb = "=5.0.1"`, `tempfile = "=3.27.0"`.|**Entfernt (7 direkt):** `tokio`, `tokio-util`, `ahash`, `rand`, `parking_lot`, `serde`, direktes `twox-hash` (weiter über `-types`).|
|**`contextra-sys`** (Ring 0)|`rustix = "=1.1.6"` (`cfg(unix)`, `features=["fs","time","process","param","mm"]`, Apache-2.0/MIT, patcht `RUSTSEC-2026-0486`), `libc = "=0.2.189"` (`cfg(unix)`, minimaler Fallback für Linux-6.13..6.17-Flags & `_SC_PHYS_PAGES`), `windows-sys = "=0.61.2"` (`cfg(windows)`), `thiserror = "=2.0.20"`, `tracing = "=0.1.44"`.|**Entfernt:** `memmap2` (Welle 4, `D-196`).|
|**`contextra-crypto`** (Ring 0)|Bestehend (`aes-gcm-siv = "=0.11.1"`, `aes = "=0.8.4"`, `polyval = "=0.6.2"`, `argon2 = "=0.5.3"`, `hkdf = "=0.12.4"`, `sha2 = "=0.10.9"`, `zeroize = "=1.9.0"`, `rustix = "=1.1.6"`, `thiserror`, `tracing`) + **`blake3 = "=1.8.7"`** (`features=["std","zeroize"]`) + **`ed25519-dalek = "=3.0.0"`** (`default-features=false, features=["fast","zeroize"]` — Edition 2024, MSRV 1.85, ohne entferntes `"std"`-Feature) + erzwungenes **`curve25519-dalek >= 5.1.0`** (patcht `RUSTSEC-2026-0620`).|Bereinigung doppelter `aes 0.9.4` / `sha2 0.11.3` im Lockfile.|
|**`contextra-ports`** (Ring 0)|`blake3 = "=1.8.7"`, `bytes = "=1.12.2"`, `thiserror = "=2.0.20"`, `serde` (aktuelle nicht-_yanked_ `1.0.x`), `futures-util` (nur hinter opt-in `async-ports`).|Aus Default entfernt: `futures-util`, `serde_json`.|
|**`contextra-types`** (Ring 0)|`thiserror`, `serde` (aktuelle nicht-_yanked_ `1.0.x`; Kandidat `1.0.230` `[R]`, vor Übernahme gegen crates.io zu prüfen), `serde_json = "=1.0.157"` (patcht `RUSTSEC-2026-0649/0650/0659`), `twox-hash = "=2.1.5"` (MIT), `crc32fast = "=1.5.6"`, `blake3 = "=1.8.7"`.|Entfernt _yanked_ `serde 1.0.229`.|
|**Ring 4 (****`contextra`****,** **`B-46`****)**|`rtrb = "=0.4.1"` (oder `>= 0.3.5`, patcht `RUSTSEC-2026-0274`); `pin-project-lite` im Lockfile auf `>= 0.2.19` (`0.2.17` yanked).|`contextra-checkpoint` (Welle 4 gestrichen).|

### 6.5 Byte-Formate (Format 9S) und Delta zu `D-207 §3.6`

Alle Ganzzahlen sind **Little Endian**; alle reservierten Bytes sind zwingend `0x00` (`CodecError::NonZeroReserved`). Kein Dekoder alloziert Puffer aufgrund ungeprüfter Längenfelder vor Grenzen- und Prüfsummenvalidierung (`R-1`). Alle Feld-Offsets wurden lückenlos auf 8-B- bzw. 4-KiB-Ausrichtung geprüft.

  

#### Superblock `store.sb` (8.192 B = 2 × 4.096 B, Slot = `generation & 1`)

|**Offset**|**Länge**|**Feld**|**Typ**|**Schutz**|**Semantik & Parser-Regel**|
|---|---|---|---|---|---|
|0|8|`magic`|`[u8; 8]`|H, M|`b"CTXSB009"`|
|8|4|`format_version`|`u32`|H, M|`9` (sonst `UnsupportedStoreVersion`)|
|12|4|`profile_id`|`u32`|H, M|`1=Micro, 2=Edge, 3=Standard, 4=Regulated`. **Pflicht:** Abbildung über explizites `From<DeploymentProfile> for ProfileId` / `TryFrom<u32>`, **nie** über `as u32`. Grund: `DeploymentProfile` hat heute die Reihenfolge `Standard, Edge, Regulated` mit `Standard` als `#[default]` (`contextra-types/src/profile.rs:5-13`); das Einfügen von `Micro` verschiebt jede implizite Diskriminante. Golden-Test `sb_profile_id_roundtrip` prüft alle vier Werte und lehnt `0` sowie `>= 5` mit `UnsupportedProfile` ab.|
|16|8|`generation`|`u64`|H, M|Strikt monoton; `(generation & 1) == slot_idx`|
|24|16|`store_id`|`[u8; 16]`|H, M|Einmalige Zufalls-ID beim Anlegen (`RT-04`)|
|40|4|`incompat_flags`|`u32`|H, M|Bit 0 `ENCRYPTED`, Bit 1 `SUBJECT_DEK`, Bit 2 `INLINE_VALUES`, Bit 3 `WRITER_IDEM`, Bit 4 `ORDERED_KEYRUN`, Bit 5 `HW_ROLLBACK_ANCHOR`; unbekanntes Bit → Fail|
|44|4|`compat_flags`|`u32`|H, M|Bit 0 `SCRUB_ENABLED`, Bit 1 `CLONE_GUARD_VMGENID`; unbekannte Bits werden ignoriert|
|48|8|`ckpt_id`|`u64`|H, M|Aktive Datei `ckpt-{ckpt_id:016x}.cckp`|
|56|8|`ckpt_seq`|`u64`|H, M|`CommitSeq` des Checkpoints|
|64|32|`ckpt_blake3`|`[u8; 32]`|H, M|`BLAKE3-256` über `ckpt` (`0..ckpt_len - 32`)|
|96|8|`ckpt_len`|`u64`|H, M|Exakte Byte-Länge des Checkpoints|
|104|8|`boot_epoch`|`u64`|H, M|Monotoner Zähler über Kernel-`boot_id`-Wechsel|
|112|16|`last_boot_id`|`[u8; 16]`|H, M|`/proc/sys/kernel/random/boot_id`|
|128|8|`epoch_kek_id`|`u64`|H, M|Aktive KEK-Epoche (`keys/subjects.kdb`)|
|136|8|`erased_through`|`u64`|H, M|Höchste vollständig physisch bereinigte `CommitSeq`|
|144|1|`clean_state`|`u8`|H, M|`0 = Running`, `1 = CleanClosed`, `2 = RestoreSanitizing` (0 Lesezugriffe bis `ErasureLedger`-Replay abgeschlossen, `B-5`)|
|145|1|`min_reader_format`|`u8`|H, M|`9`; lehnt ältere Binaries fail-closed ab (`INV-MIG-1`)|
|146|1|`rollback_anchor_kind`|`u8`|H, M|`0=None, 1=Tpm2NvCounter, 2=EmmcRpmb, 3=ExternalAnchor` (`INV-ROLLBACK-1`)|
|147|5|`reserved_0`|`[u8; 5]`|H, M|Zwingend `0x00`|
|152|8|`log_end_seg`|`u64`|H, M|Letztes Log-Segment bei `clean_state == 1`|
|160|8|`log_end_off`|`u64`|H, M|4-KiB-ausgerichtetes Log-Ende bei `clean_state == 1`|
|168|16|`log_end_chain`|`[u8; 16]`|H, M|Kettenwert `K` am sauberen Ende|
|184|8|`hw_rollback_counter`|`u64`|H, M|Gespiegelter Hardware-Zählerstand (`0` ohne Anker, `D-NEU-12`)|
|192|16|`last_host_fingerprint`|`[u8; 16]`|H, M|`BLAKE3-128("CTX-HOST-FP-V9" ‖ boot_id ‖ machine_id ‖ vmgenid ‖ statfs_fsid)` (`H-05`, `N-11`)|
|208|8|`last_scrub_epoch_s`|`u64`|H, M|Akkumulierte Boot-Sekunden des letzten vollständigen Scrubs (`INV-SCRUB-1`)|
|216|8|`scrub_corrupt_count`|`u64`|H, M|Persistente Anzahl unreparierter korrupter Wahrheitssegmente|
|224|32|`mac_m`|`[u8; 32]`|H|**M:** `BLAKE3-keyed("CTX-SB-MAC-V9", Store-DEK)` über `0..224` (unverschlüsselt `0x00`); `H` gültig + `M` falsch → `InvalidKey`|
|256|3.808|`reserved_1`|`[u8; 3808]`|H|Zwingend `0x00`|
|4.064|32|`hash_h`|`[u8; 32]`|–|**H:** `BLAKE3-256` über `0..4064`|

#### Segmentkopf `log-/idx-{id:016x}.cseg` (4.096 B, Seite 0) & Frame `CFR9` (`64 + n + 16` B)

|**Datei / Struktur**|**Offset**|**Länge**|**Feld**|**Schutz**|**Semantik**|
|---|---|---|---|---|---|
|**SegmentHeader** (`4.096 B`)|0 / 8 / 12 / 14|8 / 4 / 2 / 2|`magic` / `format` / `kind` / `flags`|H|`b"CTXSG009"`, `9`, `kind` (`1=Log`, `2=Reloc`, `3=KeyRun`, `4=IndexCache`), `flags` (Bit 0 `SEALED`, Bit 1 `SUBJECT_CLUSTERED`, Bit 2 `MULTI_COLLECTION_CACHE`)|
|SegmentHeader|16 / 32 / 40 / 48|16 / 8 / 8 / 8|`store_id` / `segment_id` / `first_seq` / `boot_epoch`|H|Fremddatei- & Namensbindung (`RT-04`)|
|SegmentHeader|56 / 72 / 76 / 80 / 96|16 / 4 / 4 / 16 / 8|`prev_seg_chain` / `cipher_id` / `index_kind` / `fingerprint` / `covered_seq`|H|`cipher_id`: `0=Plain`, `1=AES-256-GCM-SIV+CMT4`, `2=reserviert XChaCha20`; `index_kind` (`1..=5`), `fingerprint` & `covered_seq` nur Art 4|
|SegmentHeader|104 / 4.064|3.960 / 32|`reserved` / `hash_h`|H / –|`0x00` bzw. `BLAKE3-256` über `0..4064`; unaktivierte Log-Segmente starten mit `0x00` auf `0..8192`|
|**Frame** **`CFR9`** (`64+n+16 B`)|0 / 4 / 8 / 16|4 / 4 / 8 / 8|`magic` / `payload_len` / `commit_seq` / `durable_seq`|C, K|`b"CFR9"` (`0x00000000` = unbeschriebenes Ende); `durable_seq` sichert `INV-LOG-2`|
|Frame `CFR9`|24 / 32 / 40 / 44 / 46 / 48 / 56|8 / 8 / 4 / 2 / 2 / 8 / 4|`writer_id` / `writer_seq` / `record_count` / `flags` / `writer_epoch` / `wall_ms` / `res_1`|C, K|`writer_id == 0` = ohne Idempotenz; sonst raten-/zeitunabhängiger Writer-Wasserstand (`INV-IDEM-2`, `D-NEU-7`, 0 Zusatzbytes); `flags` (Bit 0 `GROUP_START`, Bit 1 `GROUP_END`, Bit 2 `SYSTEM`); `wall_ms: i64` (`i64::MIN` = unbekannt); `res_1 = 0x00`|
|Frame `CFR9`|60 / 64 / 64+n|4 / `n` / 16|`header_crc32` (**C**) / `records` / `chain_k` (**K**)|K / X+K / –|**C:** `CRC-32 IEEE(frame[0..60] ‖ store_id ‖ seg_id ‖ off)`. **K:** `BLAKE3-128` (keyed bei Krypto) über `prev_chain ‖ store_id ‖ seg_id ‖ off ‖ frame[0..64] ‖ (rec_seq_1 ‖ X_1) ‖ … ‖ (rec_seq_r ‖ X_r)` — bindet neben `X_i` auch `rec_seq_i` (`D-NEU-1`, `INV-LOG-4`), **nicht** die Rumpfbytes auf `ctx-commit`. **Recovery berechnet `X` verpflichtend über alle Rumpfbytes jedes Records neu** (`F-10`, 0 False-Accepts über alle 162 Zustände). **4-KiB-Ausrichtung (`Z-2`):** Ist der Rest auf der aktuellen 4-KiB-Seite `≤ 512 B`, fügt `ctx-commit` ein explizites `RecordKind::Pad = 0` ein, sodass Records `≤ 3.840 B` keine Seitengrenze kreuzen (`O_DIRECT`-Punktlesen 4 KiB statt 8 KiB). Gruppe auf 4 KiB genullt.|

#### Record (104-B-Kopf + optional 48-B-Krypto-Header), Key-Run (`Kind 3`) & Checkpoint (`CTXCK009`)

|**Offset**|**Länge**|**Feld (Record)**|**Schutz**|**Semantik & Verschlüsselung (`CMT-4`)**|
|---|---|---|---|---|
|0 / 4 / 5 / 6|4 / 1 / 1 / 2|`total_len` / `kind` / `flags` / `key_len`|A, X|`total_len % 8 == 0`; `kind` `0=Pad` (`Z-2`), `1..=9` (`Put`, `Tombstone`, `Catalog`, `EraseRequest`, `EraseComplete`, `TimeAnchor`, `GenerationBump`, `RetentionPin`, `RegisterSet`); `flags` Bit 0 `ENCRYPTED`, Bit 1 `RETENTION_PINNED`, Bit 2 `KEY_SEPARATE_AEAD` (`D-NEU-8`); `key_len <= MAX_KEY_BYTES (128)`|
|8 / 16 / 20 / 24|8 / 4 / 4 / 8|`commit_seq` / `col_id` / `gen_id` / `subject_id`|K/M_rec (seq); A, X (Rest)|`commit_seq` bei AAD **und** `X` genullt → Vorberechnung im Aufrufer-Thread & bitgleiche FADE-Umlagerung (`D-NEU-3`); `subject_id == 0` = kein Personenbezug|
|32 / 36 / 40 / 48|4 / 4 / 8 / 8|`source_id` / `dek_id` / `boot_epoch` / `boottime_ns`|A, X|`dek_id == 0` = Store-DEK; `boot_epoch` einheitlich `u64`|
|56 / 57 / 58 / 64|1 / 1 / 6 / 16|`lane` / `retention_class` / `reserved` / `index_key_hash`|A, X (+ M_rec)|`index_key_hash = BLAKE3-128(index_key_mac_key, key)` (speist auch den 10-Bit-Blocked-Bloom ohne Zusatz-Hashing, `B-9`)|
|80 / 88|8 / 16|`checksum_x` (**X**) / `record_mac` (**`M_rec`**)|K / –|**X:** **`XXH3-64`** mit rein `store_id`-abhängigem Seed (`u64` aus `BLAKE3("CTX-X-SEED-V9" ‖ store_id)[0..8]`, `D-209`, `D-NEU-3`) über den Record mit genulltem `commit_seq = 0`, `X = 0`, `M_rec = 0`. **`M_rec`:** `0x00` in Art 1; in Art 2 **immer** adressgebunden — verschlüsselt `BLAKE3-128(Store-DEK, store_id ‖ seg_id ‖ off ‖ rec[0..88])`, unverschlüsselt `BLAKE3-128("CTX-MREC-PLAIN-V9" ‖ store_id ‖ seg_id ‖ off ‖ rec[0..88])`.|
|104 / …|variabel|`key_box` (opt.) + `crypto_hdr` (opt.) + `body`|A, X|**Plain (`ENCRYPTED=0`):** `key ‖ value ‖ 8-B-Pad` (184 B Frame-Overhead). **Encrypted (`KEY_SEPARATE_AEAD=1`, `D-NEU-8`):** (1) `key_box`: `key_nonce[12] ‖ AES-256-GCM-SIV(Store-DEK, key) ‖ key_tag[16] ‖ 8-B-Pad` (`AAD_key = rec[0..8] ‖ 0u64 ‖ rec[16..80] ‖ store_id ‖ b"KEY"`); (2) `crypto_hdr` (48 B: `val_nonce[12] ‖ cmt4[32] ‖ res[4]`) + `AES-256-GCM-SIV(val_record_key, value) ‖ val_tag[16] ‖ 8-B-Pad` (`AAD_val` analog mit `b"VAL"`). Overhead je 1-Record-Frame: typisch 280 B (248 B bei `dek_id == 0` mit `KEY_SEPARATE_AEAD=0`). `record_key = HKDF-SHA256(DEK, store_id ‖ dek_id ‖ boot_epoch)`.|

- **`KeyRunShard` (`Kind 3`, bereichs-partitioniert `≤ KEYRUN_MAX_BASE_SHARDS`, `D-NEU-8/9`, `B-4`, `B-9`):** 4-KiB-Header `CTXSG009` (Bit 3 `KEYRUN_BASE_SHARD`) → sortierte 4-KiB-Datenblöcke mit Präfix-Kompression über generische, geordnete Struktur-Schlüssel (`SmallKey ≤ 128 B`; Ring 3 kodiert sie binär und PII-frei mit `BLAKE3-128(doc_key)` — `INV-KEY-1`) (`shared: u16`, `unshared: u16`, `key_suffix`, `commit_seq: u64` absteigend [= `KeyVersion`, ABA-frei `B-4`], `flags: u8` [Bit 0 `TOMBSTONE`, Bit 1 `INLINE` nur bei `subject_id == 0 && len <= 128`, Bit 2 `RETENTION_PINNED`], 16-B-`Lsn` oder Inline-Wert; Restart-Punkt alle 16 Einträge; 32-B-Block-Trailer `XXH3-64` bzw. bei `ENCRYPTED=1` zwingend `Store-DEK`-AEAD inkl. Fence-Block) → **10-Bit-Cache-Line-Blocked-Bloom-Filter** (`~1,25 B/Key`, abgeleitet ohne Zusatz-Hashing aus `index_key_hash`, `B-9`) → 4-KiB-Fence-Block (`min_key`, `max_key`, Separatoren) → 64-B-Footer (`b"KRN9END\0"` + `BLAKE3-256`).
    
- **Checkpoint (`ckpt-{id:016x}.cckp`, `≤ MAX_FILE_BYTES`):** 64-B-Kopf (`b"CTXCK009"`, `format=9`, `flags`, `store_id`, `ckpt_id`, `ckpt_seq`, `body_len`, `prev_ckpt_id`) + TLV-Rumpf (`type: u16`, `flags: u16`, `len: u32`, `data`; Pflichttypen `1=SegmentTable` [inkl. Shard-Grenzen, `earliest_purge_deadline`, `truncated_tail_bytes`, `corrupt_flag`, `last_scrub_epoch_s`], `2=ReplayAnchor`, `3=Counters` [inkl. `live_keys`], `4=Collections`, `5=ErasureGates`, `6=WriterIdempotencyTable` [64 B/Writer, `D-NEU-7`], `7=BootClockMap`; optionale Typen `8=IndexCaches`, `9=LatestValueRegisters`, `10=RetentionPins`, `11=ScrubState`) + `32 B` `BLAKE3-256` `D` (gespiegelt im Superblock).
    
- **Delta zu** **`D-207 §3.6`** **& Golden-Datei-Plan:** Überwiegend additiv (erweiterte `RecordKind` `7..=9`, `RecordFlags` Bit 1, `key_version: u64` im Key-Run, TLV-Typ `10`, `MULTI_COLLECTION_CACHE`-Flag). **Zwei Abweichungen sind nicht additiv** und ändern die Prüfsummen-Herleitung bei identischem Feld-Layout: der adressunabhängige `X`-Seed (`W-06`) und die Kettenbildung von `K` über die `X`-Werte statt über die Rumpfbytes (`W-07`). Beide sind vor Welle 0 in `D-207 §3.6.2`/`§3.6.4` nachzuziehen, da Golden-Fixtures sonst gegen die alte Herleitung erzeugt werden; der Negativ-Fixture-Satz erhält je einen Fall „alter Seed“ und „alte Kette“ mit erwartetem `ChecksumMismatch`. In Welle 0 werden Golden-Fixtures (`store.sb` plain+enc, `seg_log`, `seg_reloc`, `seg_keyrun`, `seg_index_cache`, `ckpt`, Negativ-Fixture Format 8 → `UnsupportedStoreVersion`) samt `CHECKSUMS.blake3` unter `crates/contextra-store/tests/fixtures/golden_v9/` generiert und durch 6 Cargo-Fuzz-Targets abgesichert.
    

### 6.6 Zustandsautomaten und Red-Team-Absturzmatrix

#### Lebenszyklus-Übergangstabelle (Store)

|**Von**|**Ereignis / Übergang**|**Nach**|**Atomare Aktion & Invariante**|
|---|---|---|---|
|_(Start)_|`Store::open()`|`Running`|`.dirlock` (`O_CLOEXEC`, `(st_dev, st_ino)`-Register) → `FsClass`-Check (lehnt `OverlayFs`, `VirtioFs`, `Tmpfs`, `btrfs`, `ZFS`, `FUSE`, `Network`, `ext4 data=journal` ab) → `store.sb` A/B (**kein stiller Fallback** bei validem neuerem Slot + fehlendem/defektem `ckpt`, `INV-PUB-3`) → HW-Rollback-Anker + `last_host_fingerprint` → `subjects.kdb`-Altslot-Nachlauf → Log-Kette ab `replay_anchor` (**zwingende `X`-Neuberechnung**, `INV-LOG-4`; `ftruncate(o) + fsync` bei Abriss, `INV-DELETE-6`) → Waisen entfernen → `ReadGate` + Zähler laden → `fdatasync` letztes Log → `store.sb(clean=0)` → Threads starten.|
|`Running`|`commit(lane, batch)` gültig|`Running`|`ctx-commit`: Idempotenz & `KeyVersion`-OCC → `CommitSeq` → 4-KiB-`pwrite` → **1×** **`fdatasync`** → `confirmed_seq` → `PointerTable` → `ViewCell::store` (`Release`) → `CommitTicket` + `SeqWaiter` → `ApplyQueue`.|
|`Running`|Spur/Budget voll, OCC-Konflikt, Größe > Limit|`Running`|Sofort `Err(CommitRefused)` bzw. `CommitOutcome::Rejected(...)`; **0 Disk-I/O**, kein Zustandswechsel.|
|`Running`|`ENOSPC` bei `pwrite`/`fdatasync`/Wartung|`ReadOnlyDegraded`|`RESERVE` freigeben (`unlink` + `sync_dir`); reguläre Writes → `Rejected(NoSpace)` / `CommitRefused::ReadOnlyDegraded`; Lesen & `erase` bleiben aktiv (`INV-ENOSPC-1`).|
|`ReadOnlyDegraded`|Freier Platz ≥ `RESERVE` + Marge nach `erase`|`Running`|Neue `RESERVE` via `fallocate(0)` + `fsync` + `sync_dir`; reguläre Writes wieder offen.|
|`Running` / `ReadOnlyDegraded`|`EIO` / Short-Write bei `pwrite` oder `fdatasync`|`Poisoned`|**Kein zweiter** **`fdatasync`** **(****`fsyncgate`****)!** Schreib-FDs schließen; offene Tickets → `DurabilityOutcomeUnknown`; Lesen bis `confirmed_seq` bleibt gültig.|
|_(Restore)_|`restore_with_erasure_replay(...)`|`RestoreSanitizing` → `Running`|0 Lesezugriffe während Prüfung: Backup-Digests prüfen → alle `ErasureLedger`-Aufträge mit `purged_seq > manifest.ckpt_seq` vollständig bis `Purged` (inkl. Doppel-Checkpoint, `unlink + sync_dir`, `verify_erased`) anwenden → erst danach `Running` (`INV-BACKUP-1`, `B-5`).|
|`Poisoned`|`reload_cold(&mut self)`|`Running` (o. `Poisoned`)|Alle FDs schließen, RAM & Cache verwerfen, `fadvise(DONTNEED)`, `store.sb` + `ckpt` + Log-Ende strikt via verifiziertem **`O_DIRECT`** lesen (`direct_io_verified == true`, sonst fail-closed `ColdReloadRequiresDirectIo`, `INV-RECOVER-3`), neues Segment starten.|
|`Running` / `ReadOnlyDegraded` / `Poisoned`|`prepare_shutdown(budget)`|`Draining`|Idempotent: `ctx-maint` abbrechen → Annahme schließen → `P0..P3` nach Priorität leeren → letzte Gruppe `fdatasync` → optional Checkpoint → `store.sb(clean=1)`.|
|`Draining`|`close(self)`|`Closed`|Offene Tickets → `Rejected(Closed)`, beide Threads joinen, Schlüssel zeroizen, `.dirlock` lösen. Keine Rückkehr aus `Closed`.|

**Eindeutige Log-Ende-Regel (`open()` an 4-KiB-Offset `o`, erwartete `CommitSeq = s`, `D-NEU-1/2/4`):** (0) **Segmentkopf (`0..4096`):** `0..8192 == 0x00` (höchste Datei, nicht im Checkpoint) = unaktiviertes Prewarm-Segment. Non-zero-Kopf mit ungültigem `H` gilt **genau dann** als beweisbar unbestätigter Torn-Activation-Header (`unlink + sync_dir`, neue `seg_id + 1`, `INV-LOG-5`), wenn alle vier Bedingungen gelten: höchste `log-*.cseg`, nicht in `ckpt.segment_table`, `clean_state == 0` / `log_end_seg < seg_id`, kein gültiger `CFR9`-Frame ab `4.096`; sonst `Err(LogCorruption)`. (1) **Frame an `o`:** Vollständig gültig gdw. `CFR9`, `C` gültig, `commit_seq == s`, für **jeden** Record `X_calc == X_stored` (über alle Rumpfbytes neu berechnet, `INV-LOG-4`) und `K` gültig. (2) Nennt das Folgesegment exakt `prev_seg_chain == K_vor(o)` → weiter im Folgesegment. (3) `s <= ckpt_seq`, abweichendes `prev_seg_chain` oder spätere 4-KiB-Seite mit gültigem `C` und `durable_seq >= s` → `Err(LogCorruption)` (`INV-LOG-2`). (4) Sonst → nie bestätigter Abriss: sofort **`ftruncate(o) + fsync(seg)`**, Vormerkung unter `INV-DELETE-5` (`INV-DELETE-6`), neues Segment `seg_id + 1`, Meldung im `OpenReport`.

**Hinweis `Errno`-Matrix, `BootClock`-Drift & `RT-15..RT-24`:** Vollständige Syscall-×-`Errno`-Behandlung (`EIO`, `ENOSPC`/`EDQUOT`, `EROFS` → `DegradedCause::ReadOnlyFilesystem`, `EINTR` ≤ 16, `EMFILE`/`ENFILE` mit `reserved_emergency_fd`, `ENOMEM`, `ESTALE`, `EBUSY`, `EINVAL`), Dual-Frist ohne RTC (`WALL_DRIFT_MAX_MS = 3_600_000`, `MIN_PLAUSIBLE_UNIX_MS = 2025-01-01`, `B-6`) sowie die 10 ergänzenden Red-Team-Tests (`RT-15`..`RT-24`: FADE-`X`-Invarianz, Torn-Header-16-Zustände, `subjects.kdb`-Altslot, `reload_cold`-`O_DIRECT`-Sperre, Tail-Truncate-0-Canary, `key_box`-Cursor, `KeyspaceFull`/Shard-Split, Errno-Matrix, Scrub-Bitrot, Migration-Abbruch/Downgrade-Sperre) gelten verbindlich ab Welle 0/1 (vgl. `Tiefenaudit` L3/L6 & `SPEC` §5.5–§5.6).

  

#### Red-Team-Absturz- und Fehler-Enumeration (`RT-01`..`RT-14`, erweitert `D-207 §4.1`)

|**Ereignis / Absturzgrenze**|**Disk-/Prozesszustand**|**Erwarteter Zustand nach Neustart / Reaktion**|**Invariante**|**Zieltest**|
|---|---|---|---|---|
|`EIO` bei `fdatasync` (Linux `errseq_t` meldet danach fälschlich `Ok`)|Seiten im Page Cache clean|Store sofort `Poisoned`, kein Retry; `reload_cold()` liest `O_DIRECT` und rekonstruiert exakt bestätigte Commits|`R-4`, `R-10`|`rt01_fsync_eio_poison_reload`|
|512-B-Shorn-Write in Frame > 4 KiB oder Multi-Sektor-Reordering|Halber Frame am Ende|`C`/`K` versagt, `durable_seq < s` → sauber gekürzt; 0 halbe Commits|`INV-LOG-1/2`, `INV-RECOVER-1`|`rt02_torn_multi_sector_enumeration`|
|`ENOSPC` bei 100 % vollem `ext4` während Write & anschließendem `erase`|`RESERVE` aktiv|`ReadOnlyDegraded`, `RESERVE` freigegeben, `erase` erreicht `Purged`, danach `RESERVE` neu angelegt|`INV-ENOSPC-1`|`rt03_full_ext4_erase_recovery`|
|Fremde `.cseg` aus anderem unverschlüsseltem Store untergeschoben|`store_id` abweichend|`C`, `K`, `X` und Segment-Header lehnen Datei fail-closed ab (`LogCorruption`)|`INV-TENANT-2`|`rt04_foreign_segment_swap`|
|Absturz nach `fdatasync`, vor `CommitTicket`-Antwort; Client wiederholt|Frame dauerhaft auf Platte|Replay stellt `IdempotencyTable` her; Wiederholung meldet `deduplicated = true` (außerhalb Fenster: `IdempotencyExpired`)|`INV-IDEM-1`|`rt05_idempotency_after_crash`|
|Gelöschtes Subjekt neu angelegt; Versuch alte Rohdaten zu entschlüsseln|Altes Rohabbild|`SubjectId`/`DekId` streng monoton → neuer Schlüssel ≠ alter DEK, `CMT-4` + Tag scheitern|`INV-ID-1`, `D-203`|`rt06_subject_recreate_no_decrypt`|
|Wanduhr springt ±5 Jahre; `boot_id` wechselt nach Reboot|`WallTrust::Untrusted`|Reihenfolge über `CommitSeq` stabil, `boot_epoch += 1`, keine vorzeitige Löschung; in `Regulated` Sperrung von `StandardPii`|`INV-ROB-5`, `D-203`|`rt07_wall_clock_jumps_and_reboot`|
|Jetson UMA: 30 min Mischlast (Page-Cache-Kontrolle)|`O_DIRECT` + `fadvise`|cgroup `memory.stat file <= 2 * LOG_SEGMENT_BYTES + 16 MiB`|`D-196`|`rt08_page_cache_bounded`|
|Absturz an **jedem** Syscall einer Publikation (`seg` → `fsync` → `sync_dir` → `ckpt` → `store.sb` → `unlink`)|Vor/nach Superblock-Switch|Vor `store.sb`: alter Stand 100 %, neue Dateien als Waisen gelöscht. Nach `store.sb`: neuer Stand 100 %, Altdateien bereinigt|`INV-PUB-1/2`, `INV-RECOVER-2`|`rt09_publish_every_syscall_crash`|
|Stromausfall nach **jedem** Schritt 1–9 des Löschlaufs (inkl. 1 ms nach `Purged`)|Offener Löschauftrag / 2 Checkpoints|Vor `Purged`: `ReadGate` ab Öffnen aktiv, Lauf setzt idempotent fort. Nach `Purged`: 0 Treffer in `data_dir` & kein Superblock-Slot kennt Altdatei|`INV-DELETE-1..5`|`rt10_erase_crash_every_step`|
|`fdatasync` hängt 500 ms unter paralleler Suche & `try_observe`|Commit-Thread blockiert auf Disk|Leser 0 Locks (`ViewCell`), Such-p99 ≤ +15 %, `try_observe` p99,9 ≤ 50 µs (`R1`/`R2`) / ≤ 100 µs (`R0`)|`INV-ROB-2`, `D-198`|`rt11_slow_fsync_no_reader_stall`|
|250k Keys + 10 × 1-MiB-Values + absichtlich korrumpierter `Kind 4`-Textindex|Defekte Cache-Datei|Cursor ohne Limit (0 Allocs), RSS-Spitze ≤ +16 MiB, Store öffnet mit `rebuilt_caches = [Text]` + `degraded_signals`|`INV-CACHE-1/2`, `INV-MEM-1`|`rt12_large_scan_and_corrupt_cache`|
|Parallele Löschung + aktiver 30-s-`Snapshot` + Hintergrund-Umlagerung|Reader hält altes `Arc<StoreView>`|`FileLease` verzögert `unlink` bis `Snapshot::drop` (≤ 30 s); `ReadGate` blendet sofort aus; Tombstone-Clamping schützt gegen Relocation-Resurrection (`Badger #2286`)|`INV-COMPACT-1`, `INV-DELETE-4`|`rt13_concurrent_erase_snapshot_reloc`|
|Wiederherstellung eines alten Backups mit bereits gelöschtem Subjekt (`E-9`)|Backup `ckpt_seq < erased_through`|`BackupSource::verify_restore_eligible` lehnt Restore fail-closed ab (`RestoreBlockedByErasure`)|`E-9`, `D-193`|`rt14_backup_restore_tombstone_veto`|

### 6.7 Nebenläufigkeit, Lock-Ränge, Atomic Orderings und Loom/Shuttle-Verifikation

`RankedMutex<T, const RANK: u16>` erzwingt über `AssertRankOrder::<HELD, RANK>::OK` (`const OK: () = assert!(RANK > HELD);`) strikt steigende Lock-Ränge zur Übersetzungszeit (`INV-LOCK-1`). `LockScope<const HELD: u16>` ist `!Send + !Sync` (`PhantomData<*const ()>`), sodass kein Lock über Thread- oder `Send`-Future-Grenzen gehalten werden kann. `LockScope<RANK_ROOT>::enter_root()` bleibt `pub(crate)` und ist auf die zwei Thread-Wurzeln beschränkt (`tests/arch`-Gate).

  

|**Rang**|**Konstante**|**Schützt**|**Disk-I/O darunter?**|**Nutzung in Produktion**|
|---|---|---|---|---|
|5|_(Engine)_ `DOC_STRIPES`|Engine-Dokument-Streifen `0..256` (nur bis `Gated`)|ja|Engine|
|10|`RANK_LANES`|4 Schreibspuren `P0..P3`|nein|Kurz (µs)|
|20|`RANK_PUBLISH`|Checkpoint- und Superblock-Publikation|**ja (einzige Stelle im Kern)**|Nur `ctx-maint`|
|30|`RANK_VIEW`|`ViewCell`-Tausch _(in Prod: 0-Lock_ _`ArcSwap`__, Lock nur unter Loom/Shuttle)_|nein|**0 Locks in Prod**|
|50|`RANK_KEYS`|`SubjectKeyStore` (`keys/subjects.kdb`)|nur bei DEK-Anlage/-Widerruf|Selten|
|60|`RANK_PINS`|`PinRegistry` (gc_horizon, 30-s-Lease)|nein|Kurz (geshardet)|
|70|`RANK_CACHE_SHARD`|Ein einzelner S3-FIFO-Shard (nie zwei zugleich)|nein|`O_DIRECT`-Miss/Hit|

|**Atomic / Primitiv**|**Write-Ordering**|**Read-Ordering**|**Begründung**|
|---|---|---|---|
|`ViewCell<StoreView>` (`ArcSwap` / `RwLock`)|`Release` (`ArcSwap::store` intern `SeqCst`)|`Acquire` (`ArcSwap::load_full` Debt-Slot `SeqCst`)|`happens-before` zwischen den in der Sicht enthaltenen `PointerTable`-Knoten / versiegelten `KeyRun`-Blöcken und jedem lesenden Thread. Da die Knoten nach dem Einhängen **nie** mutiert werden (Pfadkopie), genügt diese eine Kante; es gibt keine zweite Synchronisation im Lesepfad.|
|`ReadGate::any_active` (`AtomicBool`) + Gate-Tabelle (`ArcSwap<GateSnapshot>`)|`Release` beim Aktivieren eines Gates (vor `EraseRequest`-Bestätigung)|`Relaxed` für den Schnellpfad-Test, `Acquire` erst beim tatsächlichen Treffer|Löschen wirkt sofort auch für Snapshots, die eine ältere `StoreView` halten (`INV-DELETE-2`). Kosten im Normalbetrieb: eine `Relaxed`-Last je Zugriff, kein Lock.|
|`StoreInner::confirmed_seq` (`AtomicU64`)|`Release` (erst **nach** `fdatasync`)|`Acquire`|Garantiert `visible_seq <= confirmed_seq` (`INV-LOG-3`).|
|`StoreInner::health` (`AtomicU8`)|`Release` (bei Zustandswechsel)|`Acquire`|Sichtbarkeit geschlossener Schreib-FDs nach `Poisoned`.|
|`BudgetLedger::pools[i].used` & `total_used` (`AtomicU64`, 128-B-padded)|`AcqRel` (CAS) / `Release` (`fetch_sub` im `Drop`)|`Acquire`|Verhindert Überbuchung über `0,88 · max_ram_mb` unter parallelen Reservierungen.|
|`S3FifoEntry::freq` (`AtomicU8`) & Shard `hits`/`misses` (`AtomicU64`, 128-B-padded)|`Relaxed` (mit `if freq.load(Relaxed) < 3` Guard)|`Relaxed`|Reine Heuristik-/Metrikzähler; vermeidet unnötige RMW-Cache-Line-Invalidierungen (`D-208`).|
|`StoreInner::next_pin_id` (`AtomicU64`)|`Relaxed` (`fetch_add`)|—|Eindeutige Pin-ID; Publikation des Pins synchronisiert über `RANK_PINS`.|

**Beweisskizze für** **`INV-SEARCH-1`****,** **`INV-CUTOVER-1`** **&** **`INV-VIEW-2`****:** `Store::snapshot()` zieht exakt ein atomares `Arc<StoreView>` aus `ViewCell::load_full()` und registriert `view.visible_seq` im `PinRegistry` (obsolete Dateien werden von `ctx-maint` erst nach Superblock-Switch **und** `pin_horizon > obsolete_seq` entfernt). Entscheidend ist, dass `StoreView` **alles** trägt, was ein Lesevorgang braucht — `visible_seq`, `generations`, `pointer_table`, `key_runs`, `segments` —, und nicht nur die beiden Sequenzfelder: Läge die Zeigertabelle außerhalb der Sicht, wäre der Lesepfad trotz `ArcSwap` nicht lock-frei. Da `BumpGeneration` alle Felder im selben `Arc<StoreView>` tauscht, sehen alle Suchsignale einer Anfrage stets denselben `(CommitSeq, GenerationId)`-Stand ohne Retry-Schleife und ohne `ViewSlot`. Dass ein Commit die Sicht nicht `O(n)` teuer macht, garantiert die strukturteilende `PointerTable` (Pfadkopie `O(k · log32 n)`, Abschnitt 7 des Listings); dass ein Löschvorgang trotz unveränderlicher Sicht **sofort** wirkt, garantiert die davon getrennte Live-Abfrage `StoreInner::read_gate` (eine `Relaxed`-Last je Zugriff), nicht das nur als Cache-Hinweis mitgeführte `gate_epoch`. Die 3-Backend-Fassade in `sync.rs` (harter `compile_error!` bei gleichzeitiger Aktivierung von `contextra_loom` und `contextra_shuttle`) prüft genau diesen Produktionscode unter `loom 0.7.3` (DPOR, 2–3 Threads) und `shuttle 0.9.10` (2.000 PCT-Läufe, 4–8 Threads). Da `loom 0.7.3` `Condvar::wait_timeout` als nicht-ablaufendes `wait()` stubbt, nutzt `CommitTicket::wait_timeout` unter `cfg(contextra_loom)` einen expliziten, deadlock-freien Polling-Pfad.

  

### 6.8 I/O-Strategie und Entscheidungsregel (`EXP-1` / `M5`)

Im Schreibpfad endet jede Commit-Gruppe auf einer 4-KiB-Grenze (`IO_ALIGN = 4_096`, `INV-LOG-1`), sodass bestätigte Seiten niemals überschrieben werden. `ctx-maint` legt das nächste Log-Segment ab 50 % Füllstand asynchron an und nullt es auf `ext4` ab Linux 6.17 über `fallocate(FALLOC_FL_WRITE_ZEROES)` bzw. als Fallback über 4-KiB-Software-Prezero (vermeidet die Linux-≥-6.16-Large-Folio-Verzerrung). Standard-Sync ist gepuffertes `pwrite` + 1× `fdatasync` (+ `POSIX_FADV_DONTNEED` beim Versiegeln), umschaltbar ohne Formatbruch auf `O_DIRECT | pwritev2(RWF_DSYNC)` nach `EXP-2`. Gemäß `open(2)` werden gepuffertes und direktes I/O niemals gleichzeitig auf demselben Segment gemischt: Aktive Log-Segmente bedienen Leser aus dem Commit-Puffer/Page-Cache und wechseln erst nach `fsync` + `fadvise(DONTNEED)` + Schließen des Writer-FDs in den `O_DIRECT`-versiegelten Lesepfad. `AdaptiveBatchPolicy` wartet bei einem Solo-Schreiber oder `Lane::P0Safety` exakt `0 µs` und bündelt erst ab `≥ 2` parallelen Schreibern bis max. `250 µs` / `16` Commits / `256 KiB`.

  

Im Lesepfad greifen alle versiegelten `.cseg`-Dateien 4-KiB-aligned über `O_DIRECT` + 128-B-`CachePadded` S3-FIFO (`2 / 8 / 32` Shards) zu, was sowohl die auf Jetson Orin/Thor dokumentierte Page-Cache-Verdrängung von GPU-Speicher als auch `mmap`-`SIGBUS`-Abstürze () ausschließt. Records > 64 KiB sowie Streaming-Pfade (`log_scan`, FADE-Umlagerung) umgehen den Cache und nutzen `pwritev2(RWF_DONTCACHE)` (Linux ≥ 6.14) bzw. `POSIX_FADV_NOREUSE`/`DONTNEED`. Der Top-`3·k`-Rerank liest Text und `f32`-Vektor in einem I/O via `get_many_sorted` (QD4-Batch-Prefetch auf NVMe; im `Micro`/L1-Pfad auf eMMC deaktiviert). Die nachfolgende analytische Nachrechnung (exakter Overhead 248 B verschlüsselt: 64 B Frame + 104 B Record + 48 B Krypto/CMT-4 + 16 B Tag + 16 B Kette) quantifiziert die Geräte-WA über alle Betriebsregime.

  

**Entscheidungsregeln (****`EXP-1`****,** **`EXP-2`****,** **`M5`****/****`EXP-3`****):** Kostet 4-KiB-Prezero > 40 % der Gesamt-Bytes und ist `fallocate` ≤ 1,5× langsamer, wird Software-Prezero auf `Micro`/`Edge` deaktiviert (`M1`). Ist `O_DIRECT | RWF_DSYNC` gleich schnell oder schneller als gepuffertes `pwrite + fdatasync`, übernimmt es den aktiven Log-Pfad (`EXP-2`). Liegt `O_DIRECT` im Kalt-p99 > 1,3× über `pread + RWF_DONTCACHE` auf NVMe **und** eMMC, schaltet der Lesepfad formatneutral auf `BufferedNoCache` um (`M5`/`EXP-3`).

  

### 6.9 Budget, Backpressure, `CountingAlloc` und Flash-Schutz

Sämtliche Speicher- und I/O-Kontingente werden in `budget.rs` vereinheitlicht. Große Puffer (`AlignedBuffer`) gibt `AlignedPool::take` ausschließlich gegen ein `#[must_use]`-`Reservation<'l>`-Token aus dem 128-B-gepaddeten `BudgetLedger` aus (`INV-MEM-1`), sodass Speicherüberläufe stets als typisierter Rückstau (`BudgetExhausted` / `CommitRefused`) enden und nie als OOM-Kill. Test-Gates nutzen `contextra_sys::CountingAlloc` (`AllocSnapshot { live, peak, allocs }` `[counting_alloc.rs]`) statt ASan-/RSS-Schwellen.

  

Die `ENOSPC`-Reserve folgt der korrigierten Kopplung (**`B-8`**) $B_{\min,\text{neu}} = \lceil 1{,}15 \cdot (2 \cdot \text{MAX\_FILE\_BYTES} + \text{LOG\_SEGMENT\_BYTES} + 2 \cdot C_{\max}) \rceil$ mit $\text{erase\_reserve\_bytes} \ge \lceil 1{,}33 \cdot B_{\min,\text{neu}} \rceil$ (`INV-ENOSPC-1`), da im Ein-Segment-Löschschritt (nach sofortigem `Kind 4`-Abwurf) gleichzeitig 1 `Kind 2`-Segment, 1 `KeyRun`-Shard, 1 Log-Segment und 2 Checkpoints ($C_{\max} = 1 / 3 / 4\text{ MiB}$) auf die Platte passen müssen: **`Micro` ≥ 20 MiB** (`B_min = 14 MiB`; alt `16 MiB` lag unter `1,33×`), **`Edge` ≥ 72 MiB** (`B_min = 53 MiB`, Empf. `80 MiB`), **`Standard`/`Regulated` ≥ 264 MiB** (`B_min = 194 MiB`; alt `192 MiB` war **`−1,2 MiB` unterdeckt**). Ergänzend aktiviert `< 15 %` Freiplatz (`SPACE_PRESSURE_FREE_PCT`) temporär `RELOCATE_PRESSURE_DEAD_RATIO_BPS = 2_500`, und `open()`/`doctor` prüfen `statvfs.f_favail` (`free_inodes`). Zum Flash-Schutz zählt `TbwTracker` alle physisch geschriebenen Bytes (`pwrite`, Prezero, `KeyRun`, `IndexCache`, `ckpt`, `store.sb`), löst WA-Alarme aus (`Micro > 4×`, `Edge > 6×`, `Standard/Regulated > 8×`), drosselt `ctx-maint` über `IoRateLimit` (`8 / 32 MiB/s`) und drosselt unter `PressureState::Elevated`/`Critical` (100 / 500 wartende Commits).

  

### 6.10 Physisches Löschen und Garantiegrenze

Logisches Ausblenden (`BatchOp::Delete` → `EraseStage::Retired`) schreibt einen `RecordKind::Tombstone`, der die `KeyVersion` erhöht und Daten für spätere Snapshots ausblendet; erst `plan_erase` → `execute_erase(plan, Irreversible)` bereinigt physisch in einem einzigen, absturz-fortsetzbaren Lauf:

  

1. **Umfang & Gate (****`Gated`****):** Alle betroffenen Schlüssel-Fassungen über Schlüsselindex und `derived_from`-Kaskade auflösen; `RecordKind::EraseRequest` committen; `StoreGate` blendet betroffene Daten sofort für alle Leser (inkl. laufender Snapshots) aus. Greift ein `LegalHold`, erfolgt eine atomare Umschlüsselung auf einen separaten `Hold-DEK(hold_id)` und der Status geht in **`EraseStage::Restricted`** über.
    
2. **Schlüsselwiderruf (****`CryptoErased`****):** Bei `EraseScope::Subject(id)` schreibt `SubjectKeyStore::revoke_dek` einen neuen Slot in `keys/subjects.kdb` unter `KEK_{e+1}` + `fsync`, schaltet `EpochKeyAnchor` (TPM2-NV/KMS) atomar auf Epoche `e + 1` um, überschreibt erst danach den alten Slot + `fsync` und zeroized den RAM-Key-Cache sofort.
    
3. **FADE-Umlagerung:** Aktives Log schließen; nur betroffene Segmente werden umgelagert. Chiffrate unbetroffener Subjekte werden **ohne deren Subjekt-DEK** byteweise unverändert kopiert — die Umlagerung entschlüsselt nie und braucht daher keinen einzigen Subjekt-Schlüssel; sie benötigt aber sehr wohl den **Store-DEK**, weil `M_rec` (`BLAKE3-128(Store-DEK, store_id ‖ seg_id ‖ off ‖ rec[0..88])`) die Zieladresse bindet und am Zielort neu zu rechnen ist. Daraus folgt die Reihenfolge-Pflicht: Umlagerung läuft **vor** einer Store-DEK-Rotation oder nach erneutem Entsperren; ein Lauf im Zustand „Store-DEK nicht verfügbar" wird fail-closed mit `StoreError::InvalidKey` abgebrochen und beim nächsten Öffnen idempotent fortgesetzt. `X` ist dank des adressunabhängigen Seeds (§6.5) **unverändert übertragbar** und wird nicht neu berechnet; `KeyRun`s und `Kind 4`-Index-Caches werden ohne die gelöschten Einträge neu geschrieben (beseitigt auch Store-DEK-geschützte BM25-/SQ8-/HNSW-Reste). Während aktiver Umlagerung klemmt `ctx-maint` den GC-Horizont gegen laufende Tombstones (`Badger #2286`-Schutz).
    
4. **Doppel-Checkpoint, FD-Freigabe & Bereinigung (`INV-DELETE-4/6`, `B-2`, `H-08`):** Checkpoint **`N`** und direkt danach **`N + 1`** über `store.sb` publizieren (kein Superblock-Slot kennt mehr Altdateien → `INV-DELETE-4`), HW-Rollback-Anker fortschreiben (`INV-ROLLBACK-1`), betroffene `Kind 4`-Caches bereinigen oder abwerfen (Ghost Vectors, `Z-9`), zwingend auf **`FileLease::is_released() == true`** warten (0 offene Alt-FDs; sonst fail-closed `EraseBlockedByLeakedSnapshot`), **`st_nlink == 1`** prüfen, Altdateien per **`unlink` + `sync_dir(data_dir)`** fehlerfrei entfernen. Ein `DeletionProofV4` darf **niemals** vor fehlerfreiem `sync_dir` signiert werden (`B-2`).

5. **Verifikation, Nachweis (`Purged`) & Backup-Grenze (`INV-BACKUP-1`, `B-5`):** Zweistufiges `verify_erased` (Stufe 1 strukturell entschlüsselt über alle Schichten + Positivkontrolle; Stufe 2 Rohbyte-Canary auf aktiven Dateien in `data_dir`), `RecordKind::EraseComplete` committen und `DeletionProofV4` (Ed25519 via `ed25519-dalek 3.0.0`, Feld `hardware_root_backed`) erst nach leerer Graph-Löschqueue (`pending_graph_ops == 0`) ausstellen (`INV-DELETE-1/3`). Zusätzlich räumt `enforce_purge_deadlines()` zurückgezogene und abgerissene Segmente per Dual-Frist (Wanduhr bei `WallTrust >= Rtc` + akkumulierte `CLOCK_BOOTTIME` für RTC-lose Geräte, `INV-CLOCK-1`, `B-6`) spätestens nach 24 h (`Regulated`) bzw. 7 Tagen (`INV-DELETE-5/6`) physisch ab. Daten-Backups schließen `keys/` und `Kind 4`-Caches zwingend aus (`BACKUP_LEASE_MAX_SECS = 1_800 / 600`); bei Totalverlust von `data_dir` blockiert das extern signierte **`ErasureLedger`** alte Stände bis zum vollständigen Replay in `RestoreSanitizing` (`B-5`).
    

**Ehrliche Garantiegrenze (****`SPEC §9.2`****,** **`D-101`****, NIST SP 800-88 Rev. 2):** `verify_erased` garantiert 0 Byte-Reste ausschließlich in aktiven Dateien des `data_dir`. Nicht erfasst sind Dateisystem-Journals (`ext4 jbd2`), Copy-on-Write-Snapshots (durch `statfs`-Sperre abgelehnt), Flash-FTL-Wear-Leveling/Overprovisioning, OS-Swap, Core-Dumps und externe Backups; diese Ebenen werden risikoadäquat ausschließlich durch Subject-DEK-`CryptoShred` abgedeckt — unter der Betriebsvoraussetzung eines **getrennt** geführten Schlüsselmediums (`keys/subjects.kdb` / TPM2-NV / KMS).

  

### 6.11 Index-Cache- und Apply-Schnittstelle (`engine`, `vector`, `text`)

Wahrheit sind ausschließlich Log-Segmente (`Kind 1/2`), Checkpoints (`ckpt-*.cckp`) und `keys/`; alle Suchindizes sind über `CommitApplier` und `IndexCache` angebundene, verlustfrei rekonstruierbare Caches (`INV-CACHE-1`). **Zwei Sichtklassen (`Z-9`, `INV-CACHE-2`):** Sicherheitsrelevante Caches (`IndexKind::Visibility`, `IndexKind::Metadata` inkl. ACL/Taint) bilden **`MandatorySync`** und müssen bei Fehlen **synchron vor dem ersten Treffer** aus dem Log rekonstruiert werden (`0` Treffer + `DegradedSignal::SecurityIndexRebuilding` bis fertig); nur `Text`, `Vector` und `Graph` (`RankingAsync`) dürfen asynchron nachbauen. Im Live-Betrieb übergibt `ctx-commit` bestätigte Batches über eine begrenzte `ApplyQueue` (`1/4/16 MiB`) entkoppelt an den `ComputePool`, der `CommitApplier::apply(&DurableView<'_>)` sequenziell je Collection aufruft — Such-Snapshots klemmen zwingend auf **`min(snapshot.seq(), engine_applied_seq)`** (`DegradedSignal::IndexCatchingUp` bei Rückstand). Die persistente Graph-Löschqueue (`INV-DELETE-1`) liegt in Wert-Log-Records, nicht in `Kind 4`. Scheitert `apply`, bleibt der Commit dauerhaft und der Store offen; die betroffene Schicht wird per `IndexCache::invalidate(kind)` als veraltet markiert, meldet `degraded_signals` und baut aus `log_scan` neu (in `Micro` strikt blockweise gegen `BudgetLedger`). Beim Kaltstart ruft jede Index-Schicht `store.load(kind, expected_fingerprint)`. Stimmen 16-B-`fingerprint` (Analyzer-/Embedding-Modell-Hash) und Block-Prüfsummen, lädt sie den Snapshot bis `covered_seq` und spielt nur das Delta `(covered_seq, visible_seq]` parallel im `ComputePool` nach; andernfalls liefert `load()` `Ok(None)` und löst einen geordneten Neuaufbau aus. Um Datei-Explosion bei vielen Collections zu vermeiden, bündelt `Kind 4` mit gesetztem Flag `MULTI_COLLECTION_CACHE` mehrere Collections in derselben Segmentdatei (Block 1 enthält das Verzeichnis `(col_id, gen_id, start_block, block_count)`).

  

### 6.12 Konsolidiertes Signatur-Listing (Rust 1.89.0, Edition 2021)

Alle folgenden Codeblöcke verwenden die in Abschnitt 8 §6.12 geforderte Signatur-Skelett-Form (`; // Rumpf entfällt` für Implementierungsrümpfe), enthalten weder `unimplemented!()` noch `todo!()` noch `unwrap`/`expect`/`panic!`/`[]`, sind frei von `tokio` und genügen Rust 1.89 (`mismatched_lifetime_syntaxes`).

  

#### Crate 1: `crates/contextra-types` (Delta — `lib.rs`-Skelett)

```rust
//! Delta-Signaturen für `crates/contextra-types` (Ring 0, `#![forbid(unsafe_code)]`, Rust 1.89).

#![forbid(unsafe_code)]

use core::fmt;
use core::num::{NonZeroU32, NonZeroU64};
use serde::{Deserialize, Serialize};

use crate::erasure::ErasureIoStage;
use crate::error::{ContextraError, Result};

/// Formatnummer Format 9S (`[F]`).
pub const STORE_FORMAT_V9: u32 = 9;
/// Block- und Log-Gruppen-Ausrichtung in Bytes (`[F]`).
pub const IO_ALIGN: usize = 4_096;
/// Max. Byte-Länge direkter Werte im Key-Run ohne Personenbezug (`[P]`).
pub const INLINE_VALUE_MAX: usize = 128;
/// Höchstlebensdauer eines Lese-Snapshots in Sekunden (`[P]`).
pub const SNAPSHOT_LEASE_SECS: u64 = 30;
/// Max. adaptives Sammelfenster bei >= 2 Schreibern in Mikrosekunden (`[P]`).
pub const GROUP_WINDOW_US_MAX: u64 = 250;
/// Max. Commits je Gruppe (`[P]`).
pub const GROUP_MAX_ITEMS: usize = 16;
/// Anteil toter Bytes in Basispunkten (5000 = 50 %) als FADE-Schwelle (`[P]`).
pub const RELOCATE_DEAD_RATIO_BPS: u16 = 5_000;
/// Max. Delta-Key-Runs neben 1 Basis-Lauf (`[F]`).
pub const KEYRUN_MAX_DELTAS: usize = 4;
/// Restart-Intervall für Präfix-Kompression in Key-Run-Blöcken (`[P]`).
pub const KEYRUN_RESTART_INTERVAL: usize = 16;
/// Kapazität der Idempotenztabelle (`Edge+` bzw. `Micro`, `[F]/[P]`).
pub const IDEMPOTENCY_WINDOW: usize = 65_536;
pub const IDEMPOTENCY_WINDOW_MICRO: usize = 16_384;
/// Physische Löschfrist in Stunden (`Regulated` 24 h, sonst 168 h = 7 d, `[P]`).
pub const PURGE_DEADLINE_HOURS_REGULATED: u32 = 24;
pub const PURGE_DEADLINE_HOURS_BASE: u32 = 168;
/// Offline-Karenz für PII-Höchstfristen in Tagen (`Regulated` 0 d, sonst 7 d, `[F]`).
pub const OFFLINE_PII_GRACE_DAYS_REGULATED: u8 = 0;
pub const OFFLINE_PII_GRACE_DAYS_BASE: u8 = 7;

/// Einsatzprofil (`SPEC §2.5`, ergänzt um `Micro`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
#[repr(u8)]
pub enum DeploymentProfile {
    Micro = 1,
    Edge = 2,
    Standard = 3,
    Regulated = 4,
}

/// Eindeutige Entitätskennung (`>= 1`; `0` typseitig ausgeschlossen, `B-57`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[repr(transparent)]
pub struct EntityId(NonZeroU64);

impl EntityId {
    /// Erzeugt eine `EntityId` panikfrei aus `NonZeroU64`.
    #[inline]
    #[must_use]
    pub const fn new(id: NonZeroU64) -> Self { Self(id) }
    /// Validiert `raw != 0`; `Err(InvalidInput)` bei `0`.
    pub fn try_new(raw: u64) -> Result<Self>; // Rumpf entfällt
    #[inline]
    #[must_use]
    pub const fn get(self) -> u64 { self.0.get() }
}

/// Streng monotone Betroffenen-ID (`>= 1`, `INV-ID-1`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[repr(transparent)]
pub struct SubjectId(NonZeroU64);

impl SubjectId {
    #[inline]
    #[must_use]
    pub const fn new(id: NonZeroU64) -> Self { Self(id) }
    pub fn try_new(raw: u64) -> Result<Self>; // Rumpf entfällt
    #[inline]
    #[must_use]
    pub const fn get(self) -> u64 { self.0.get() }
}

/// Einmalige Segment-ID (`>= 1`, `INV-ID-1`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[repr(transparent)]
pub struct SegmentId(NonZeroU64);

impl SegmentId {
    #[inline]
    #[must_use]
    pub const fn new(id: NonZeroU64) -> Self { Self(id) }
    pub fn try_new(raw: u64) -> Result<Self>; // Rumpf entfällt
    #[inline]
    #[must_use]
    pub const fn get(self) -> u64 { self.0.get() }
}

/// Store-verwaltete monotone Schlüsselversion (`>= 1`) für Dokument-OCC.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[repr(transparent)]
pub struct KeyVersion(NonZeroU64);

impl KeyVersion {
    #[inline]
    #[must_use]
    pub const fn new(v: NonZeroU64) -> Self { Self(v) }
    pub fn try_new(raw: u64) -> Result<Self>; // Rumpf entfällt
    #[inline]
    #[must_use]
    pub const fn get(self) -> u64 { self.0.get() }
    #[must_use]
    pub fn checked_next(self) -> Option<Self>; // Rumpf entfällt
}

/// Kennung eines Latest-Value-Registers (`>= 1`, `B-538`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[repr(transparent)]
pub struct RegisterId(NonZeroU64);

impl RegisterId {
    #[inline]
    #[must_use]
    pub const fn new(id: NonZeroU64) -> Self { Self(id) }
    pub fn try_new(raw: u64) -> Result<Self>; // Rumpf entfällt
    #[inline]
    #[must_use]
    pub const fn get(self) -> u64 { self.0.get() }
}

/// Quellen-ID (`>= 1`) für `erase_source` (`D-188`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[repr(transparent)]
pub struct SourceId(NonZeroU32);

impl SourceId {
    #[inline]
    #[must_use]
    pub const fn new(id: NonZeroU32) -> Self { Self(id) }
    pub fn try_new(raw: u32) -> Result<Self>; // Rumpf entfällt
    #[inline]
    #[must_use]
    pub const fn get(self) -> u32 { self.0.get() }
}

/// Schlüssel-ID in `keys/subjects.kdb` (`>= 1`, `INV-ID-1`; `None` = Store-DEK).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[repr(transparent)]
pub struct DekId(NonZeroU32);

impl DekId {
    #[inline]
    #[must_use]
    pub const fn new(id: NonZeroU32) -> Self { Self(id) }
    pub fn try_new(raw: u32) -> Result<Self>; // Rumpf entfällt
    #[inline]
    #[must_use]
    pub const fn get(self) -> u32 { self.0.get() }
}

/// Validierte Record-Länge in Bytes (`<= MAX_RECORD_BYTES` des Profils).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[repr(transparent)]
pub struct ByteLen(u32);

impl ByteLen {
    pub fn try_new(len: u32, max_bytes: u32) -> Result<Self>; // Rumpf entfällt
    #[inline]
    #[must_use]
    pub const fn get(self) -> u32 { self.0 }
}

/// 16-Byte-Log-Adresse (Segment + 8-B-ausgerichteter Offset + geprüfte Länge).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct Lsn {
    segment_id: SegmentId,
    offset_div8: u32,
    len: ByteLen,
}

impl Lsn {
    /// Prüft `(byte_offset & 7) == 0` und Überlauffreiheit (`u32::try_from(byte_offset >> 3)`).
    pub fn try_new(segment_id: SegmentId, byte_offset: u64, len: ByteLen) -> Result<Self>; // Rumpf entfällt
    #[inline]
    #[must_use]
    pub const fn segment_id(self) -> SegmentId { self.segment_id }
    #[inline]
    #[must_use]
    pub const fn byte_offset(self) -> u64 { (self.offset_div8 as u64).saturating_mul(8) }
    #[inline]
    #[must_use]
    pub const fn len(self) -> ByteLen { self.len }
}

/// Vertrauensgrad der Wanduhr (`D-203`, `D-207`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[non_exhaustive]
#[repr(u8)]
pub enum WallTrust { Untrusted = 0, Rtc = 1, Synced = 2 }

/// EU-Aufbewahrungsklasse im 104-B-Record-Kopf (`SPEC §9.2`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[non_exhaustive]
#[repr(u8)]
pub enum RetentionClass { StandardPii = 0, StatutoryLog = 1, LegalHold = 2, Ephemeral = 3 }

/// Vollständige 5-stufige Löschsemantik (`SPEC §9.2`).
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash, Serialize, Deserialize)]
#[non_exhaustive]
#[repr(u8)]
pub enum EraseStage { Retired = 0, Gated = 1, CryptoErased = 2, Purged = 3, Restricted = 4 }

/// Deterministische `XXH3-64`-Einmal-Prüfsumme mit festem Seed (re-exportiert für Ring 1, `D-185`).
#[must_use]
pub fn xxh3_64_with_seed(seed: u64, data: &[u8]) -> u64; // Rumpf entfällt

impl fmt::Display for EntityId {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result; // Rumpf entfällt
}

// Ergänzung am Ende von `ContextraError` (wahrt `size_of::<ContextraError>() <= 24`):
//   #[error("erasure I/O error at stage {stage:?} (errno={os_errno:?})")]
//   ErasureIo { stage: ErasureIoStage, os_errno: Option<i32> },
```

#### Crate 2 & 3: `crates/contextra-sys` & `crates/contextra-crypto` (Delta-Skelette)

```rust
//! Delta-Signaturen für `crates/contextra-sys` (Ring 0, Unsafe-Insel 1, `rustix 1.1.6`).

#![allow(unsafe_code)]
#![deny(unsafe_op_in_unsafe_fn)]
#![deny(clippy::undocumented_unsafe_blocks)]

use std::fs::File;
use std::io;
use std::path::Path;

pub use crate::counting_alloc::{AllocSnapshot, CountingAlloc};
pub use crate::direct_io::{AlignedBuffer, IO_ALIGN, round_up_align};

/// Obergrenze für selektiv gepinnte Krypto-Seiten (`512 KiB`, `RLIMIT_MEMLOCK = 8 MiB`).
pub const MAX_LOCKED_VAULT_BYTES: usize = 512 * 1024;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct AtomicWriteCaps {
    pub supported: bool,
    pub unit_min: u32,
    pub unit_max: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MlockPolicy { FailClosed, BestEffort }

/// Öffnet Datei lesend/schreibend mit `O_DIRECT` (`rustix::fs::OFlags::DIRECT`).
pub fn open_direct_readwrite(path: &Path, create: bool) -> io::Result<File>; // Rumpf entfällt
/// Positional Write mit `RWF_DSYNC` (+ optional `RWF_ATOMIC` bei Hardware-AWUPF) auf 4-KiB-Grenzen.
pub fn pwrite_aligned_dsync(file: &File, offset: u64, buf: &AlignedBuffer, atomic: bool) -> io::Result<usize>; // Rumpf entfällt
/// Physische Nullung via `fallocate(FALLOC_FL_WRITE_ZEROES)` (Linux >= 6.17, `ext4` extent-basiert).
pub fn fallocate_write_zeroes(file: &File, offset: u64, len: u64) -> io::Result<()>; // Rumpf entfällt
/// Fragt `STATX_WRITE_ATOMIC` per `statx(2)` ab.
pub fn probe_atomic_write_caps(file: &File) -> io::Result<AtomicWriteCaps>; // Rumpf entfällt
/// Setzt `POSIX_FADV_NOREUSE` (Linux >= 6.3, `rustix::fs::fadvise`).
pub fn fadvise_noreuse(file: &File, offset: u64, len: u64) -> io::Result<()>; // Rumpf entfällt

/// Selektiv per `mlock(2)` gepinnter und via `MADV_DONTDUMP` geschützter Schlüsselpuffer (`<= 512 KiB`).
/// Kein `Clone`/`Default`/`Serialize`/Klartext-`Debug`; nullt im `Drop` via `write_volatile`.
pub struct LockedSecret<const N: usize> {
    buf: AlignedBuffer,
    mlocked: bool,
}

impl<const N: usize> LockedSecret<N> {
    pub fn try_new(initial: &mut [u8; N], policy: MlockPolicy) -> io::Result<Self>; // Rumpf entfällt
    #[must_use]
    pub fn expose_bytes(&self) -> &[u8; N]; // Rumpf entfällt
    #[inline]
    #[must_use]
    pub const fn is_mlocked(&self) -> bool { self.mlocked }
}

impl<const N: usize> Drop for LockedSecret<N> {
    fn drop(&mut self); // Rumpf entfällt (write_volatile + munlock)
}
```

```rust
//! Delta-Signaturen für `crates/contextra-crypto` (Ring 0, `#![forbid(unsafe_code)]`).

#![forbid(unsafe_code)]

use contextra_types::{CommitSeq, DekId, ErasureId, Result, SubjectId};
use zeroize::Zeroizing;

pub const CMT4_DOMAIN: &[u8] = b"CTX-COMMIT-V1";

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(transparent)]
pub struct KeyCommitment(pub [u8; 32]);

#[must_use]
pub fn compute_cmt4(
    record_key: &[u8; 32],
    nonce: &[u8; 12],
    aad: &[u8],
    aead_tag: &[u8; 16],
) -> KeyCommitment; // Rumpf entfällt

pub fn verify_cmt4(
    expected: KeyCommitment,
    record_key: &[u8; 32],
    nonce: &[u8; 12],
    aad: &[u8],
    aead_tag: &[u8; 16],
) -> Result<()>; // Rumpf entfällt

pub trait EpochKeyAnchor: Send + Sync {
    #[must_use]
    fn is_hardware_backed(&self) -> bool;
    fn current_epoch(&self) -> Result<(u64, Zeroizing<[u8; 32]>)>;
    fn stage_next_kek(&self, next_epoch: u64, next_kek: &[u8; 32]) -> Result<()>;
    fn commit_epoch(&self, next_epoch: u64) -> Result<()>;
}

pub trait SubjectKeyStore: Send + Sync {
    fn get_dek(&self, dek_id: DekId) -> Result<Option<Zeroizing<[u8; 32]>>>;
    fn create_dek(&self, dek_id: DekId, subject_id: SubjectId) -> Result<Zeroizing<[u8; 32]>>;
    fn revoke_dek(&self, dek_id: DekId) -> Result<u64>;
    fn evict_ram_cache(&self);
    fn emergency_wipe(&self) -> Result<()>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeletionProofV4 {
    pub erasure_id: ErasureId,
    pub store_id: [u8; 16],
    pub purged_seq: CommitSeq,
    pub witness_merkle_root: [u8; 32],
    pub hardware_root_backed: bool,
    pub signature: [u8; 64],
    pub verifying_key: [u8; 32],
}

pub trait DeletionProofSigner: Send + Sync {
    #[must_use]
    fn is_hardware_backed(&self) -> bool;
    fn sign_proof(
        &self,
        erasure_id: ErasureId,
        store_id: [u8; 16],
        purged_seq: CommitSeq,
        witness_merkle_root: [u8; 32],
    ) -> Result<DeletionProofV4>;
}
```

#### Crate 4: `crates/contextra-ports` (Neue synchrone Speicher-Ports — `lib.rs`-Skelett)

```rust
//! Synchrone Speicher-, Index-Cache-, Backup- und VFS-Ports in `crates/contextra-ports`
//! (Ring 0, `#![forbid(unsafe_code)]`, 0 `tokio`, Rust 1.89).

#![forbid(unsafe_code)]

use std::io;
use std::ops::Bound;
use std::path::{Path, PathBuf};

use bytes::Bytes;
use contextra_types::{
    CatalogColId, ChunkSlot, CommitSeq, FsClass, GenerationId, KeyVersion, Result, SegmentId,
};

pub trait KvCursor: Send {
    fn advance(&mut self) -> Result<Option<(&[u8], &[u8])>>;
    fn seek(&mut self, target: &[u8]) -> Result<()>;
}

pub trait KvRead: Send + Sync {
    fn seq(&self) -> CommitSeq;
    fn get(&self, key: &[u8]) -> Result<Option<Bytes>>;
    fn cursor<'a>(
        &'a self,
        start: Bound<&'a [u8]>,
        end: Bound<&'a [u8]>,
        stop: &'a (dyn Fn() -> bool + Send + Sync),
    ) -> Result<Box<dyn KvCursor + 'a>>;
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
#[repr(u8)]
pub enum WriteLane { P0Safety = 0, P1Interactive = 1, P2Ingest = 2, P3Background = 3 }

#[derive(Debug, Clone, Copy)]
pub enum OpaqueOp<'a> {
    Put { key: &'a [u8], value: &'a [u8] },
    Delete { key: &'a [u8] },
}

/// Port-seitige Projektion von `CommitTicket` (Ring 0 kennt `Store<P>` nicht).
/// Executor-agnostisch: synchrones `wait`/`wait_timeout` **und** `Future`.
pub trait CommitHandle: Send + Sync {
    /// Blockiert bis Dauerhaftigkeit (nie auf dem `ComputePool` aufrufen).
    fn wait(self: Box<Self>) -> Result<CommitSeq>;
    fn wait_timeout(self: Box<Self>, timeout: Duration) -> Result<Option<CommitSeq>>;
    /// Nicht-blockierende Abfrage fuer `try_observe`-artige Pfade.
    fn poll_seq(&self) -> Option<Result<CommitSeq>>;
}

pub trait CommitSink: Send + Sync {
    /// Nicht-blockierende Annahme — gleiche Semantik wie `Store::commit`.
    fn submit_opaque(
        &self,
        lane: WriteLane,
        ops: &[OpaqueOp<'_>],
    ) -> Result<Box<dyn CommitHandle>>;

    /// Nur Verwaltungs-/CLI-Pfade (`tests/arch` verbietet Ring-3-Aufrufe).
    ///
    /// # Fehler
    /// Wie `submit_opaque`, zusaetzlich Dauerhaftigkeitsfehler des Wartens.
    fn commit_opaque_blocking(
        &self,
        lane: WriteLane,
        ops: &[OpaqueOp<'_>],
    ) -> Result<CommitSeq> {
        self.submit_opaque(lane, ops)?.wait()
    }
}

#[derive(Debug)]
pub struct DurableView<'a> {
    pub commit_seq: CommitSeq,
    pub key_version: Option<KeyVersion>,
    pub boot_epoch: u64,
    pub boottime_ns: u64,
    pub wall_ms: Option<i64>,
    pub col: CatalogColId,
    pub generation: GenerationId,
    pub slot: Option<ChunkSlot>,
    pub key: &'a [u8],
    pub value: &'a [u8],
    pub vector: Option<&'a [f32]>,
    pub is_tombstone: bool,
}

pub trait CommitApplier: Send + Sync {
    fn apply(&self, view: &DurableView<'_>) -> Result<()>;
    fn on_generation_cutover(
        &self,
        col: CatalogColId,
        old_gen: GenerationId,
        new_gen: GenerationId,
        cutover_seq: CommitSeq,
    ) -> Result<()> {
        let _ = (col, old_gen, new_gen, cutover_seq);
        Ok(())
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
#[repr(u32)]
pub enum IndexKind { Text = 1, Vector = 2, Metadata = 3, Visibility = 4, Graph = 5 }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct IndexCacheMeta {
    pub kind: IndexKind,
    pub covered_seq: CommitSeq,
    pub fingerprint: [u8; 16],
    pub block_count: u32,
}

pub trait CacheReader: Send + Sync {
    #[must_use]
    fn meta(&self) -> IndexCacheMeta;
    fn read_block(&self, block_idx: u32, dst: &mut [u8]) -> Result<usize>;
}

pub trait BlockSource: Send {
    fn next_block(&mut self, dst: &mut [u8]) -> Result<usize>;
}

pub trait IndexCache: Send + Sync {
    fn load(&self, kind: IndexKind, expected_fingerprint: [u8; 16]) -> Result<Option<Box<dyn CacheReader>>>;
    fn store(
        &self,
        kind: IndexKind,
        covered_seq: CommitSeq,
        fingerprint: [u8; 16],
        source: &mut dyn BlockSource,
    ) -> Result<()>;
    fn invalidate(&self, kind: IndexKind) -> Result<()>;
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupFileRef {
    pub segment_id: Option<SegmentId>,
    pub relative_name: String,
    pub len: u64,
    pub blake3: [u8; 32],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct BackupManifest {
    pub store_id: [u8; 16],
    pub ckpt_id: u64,
    pub ckpt_seq: CommitSeq,
    pub erased_through: CommitSeq,
    pub files: Vec<BackupFileRef>,
}

pub trait BackupLease: Send + Sync {
    #[must_use]
    fn ckpt_seq(&self) -> CommitSeq;
}

pub trait BackupSource: Send + Sync {
    fn begin_backup(&self) -> Result<(BackupManifest, Box<dyn BackupLease>)>;
    fn verify_restore_eligible(
        &self,
        manifest: &BackupManifest,
        current_erased_through: CommitSeq,
    ) -> Result<()>;
}

pub trait VfsFile9: Send + Sync {
    fn pread(&self, offset: u64, buf: &mut [u8]) -> io::Result<usize>;
    fn pwrite(&self, offset: u64, buf: &[u8]) -> io::Result<usize>;
    fn pwrite_dsync(&self, offset: u64, buf: &[u8], atomic: bool) -> io::Result<usize>;
    fn pwrite_dontcache(&self, offset: u64, buf: &[u8]) -> io::Result<usize>;
    fn sync_data(&self) -> io::Result<()>;
    fn sync_all(&self) -> io::Result<()>;
    fn preallocate(&self, offset: u64, len: u64) -> io::Result<()>;
    fn write_zeroes_hw(&self, offset: u64, len: u64) -> io::Result<()>;
    fn advise_dontneed(&self, offset: u64, len: u64) -> io::Result<()>;
    fn len(&self) -> io::Result<u64>;
    fn is_empty(&self) -> io::Result<bool> { Ok(self.len()? == 0) }
    fn set_len(&self, len: u64) -> io::Result<()>;
}

pub trait Vfs9: Send + Sync + 'static {
    fn open(&self, path: &Path, read: bool, write: bool, create: bool) -> Result<Box<dyn VfsFile9>>;
    fn open_direct(&self, path: &Path, write: bool, create: bool) -> Result<Box<dyn VfsFile9>>;
    fn lock_exclusive(&self, path: &Path) -> Result<Box<dyn Send + Sync>>;
    fn sync_dir(&self, dir: &Path) -> Result<()>;
    fn unlink(&self, path: &Path) -> Result<()>;
    fn list_dir(&self, dir: &Path) -> Result<Vec<PathBuf>>;
    fn create_dir_all(&self, dir: &Path) -> Result<()>;
    fn fs_class(&self, dir: &Path) -> FsClass;
    fn free_bytes(&self, dir: &Path) -> Result<u64>;
}
```

#### Crate 5: `crates/contextra-store` (Vollständiges `lib.rs`-Skelett — Format 9S)

```rust
//! Konsolidiertes öffentliches Signatur-Skelett für `crates/contextra-store` (Format 9S, Option R2).
//! Ring 1 · `#![forbid(unsafe_code)]` · 0 `tokio` · Zero-Panic · Rust 1.89.0 Edition 2021.

#![forbid(unsafe_code)]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::todo,
    clippy::unimplemented,
    clippy::unreachable,
    clippy::indexing_slicing
)]

#[cfg(all(contextra_loom, contextra_shuttle))]
compile_error!("`contextra_loom` und `contextra_shuttle` schließen sich gegenseitig aus (D-208 §5.3)");

use core::future::Future;
use core::marker::PhantomData;
use core::ops::{Bound, Range};
use core::pin::Pin;
use core::task::{Context, Poll, Waker};
use std::collections::BTreeMap;
use std::path::Path;
use std::sync::Arc as StdArc;
use std::time::Duration;

use bytes::Bytes;
use contextra_crypto::{
    DeletionProofSigner, DeletionProofV4, EpochKeyAnchor, KeyProvider, SameDevicePolicy,
    SubjectKeyStore,
};
use contextra_ports::{
    BackupLease, BackupManifest, BackupSource, BlockSource, BootClock, CacheReader, Clock,
    CommitApplier, CommitSink, IndexCache, IndexKind, KvCursor, KvRead, MetricsSink, OpaqueOp,
    ReadGate, Rng, Vfs9, WriteLane,
};
use contextra_sys::direct_io::{AlignedBuffer, IO_ALIGN};
use contextra_types::{
    ByteLen, CatalogColId, CommitSeq, ContextraError, DekId, DeploymentProfile, EraseStage,
    ErasureId, ErasureIoStage, FsClass, GenerationId, KeyVersion, Lsn, PoisonCauseKind,
    RegisterId, RetentionClass, SegmentId, SourceId, SubjectId, TimeoutDetail, WallTrust,
    IDEMPOTENCY_WINDOW, IDEMPOTENCY_WINDOW_MICRO, INLINE_VALUE_MAX,
    OFFLINE_PII_GRACE_DAYS_BASE, OFFLINE_PII_GRACE_DAYS_REGULATED,
    PURGE_DEADLINE_HOURS_BASE, PURGE_DEADLINE_HOURS_REGULATED, STORE_FORMAT_V9,
};
use thiserror::Error;

// ── 0. Interne 3-Backend-Sync-Fassade (`sync.rs`) ─────────────────────────────

mod sync_prim {
    #[cfg(all(not(contextra_loom), not(contextra_shuttle)))]
    pub(crate) use std::sync::{atomic, Arc, Condvar, Mutex, MutexGuard, RwLock};
    #[cfg(contextra_loom)]
    pub(crate) use loom::sync::{atomic, Arc, Condvar, Mutex, MutexGuard, RwLock};
    #[cfg(all(contextra_shuttle, not(contextra_loom)))]
    pub(crate) use shuttle::sync::{atomic, Arc, Condvar, Mutex, MutexGuard, RwLock};
}

// ── 1. Fehler-Hierarchie (`error.rs`) ─────────────────────────────────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum ErrorSeverity { Retryable, Permanent, Poisoned }

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum CommitRefused {
    #[error("commit lane {lane} is full (retry after {retry_after_ms} ms)")]
    LaneFull { lane: u8, retry_after_ms: u32 },
    #[error("memory budget exhausted in pool {pool}")]
    BudgetExhausted { pool: &'static str },
    #[error("record size {bytes} exceeds profile limit {limit}")]
    RecordTooLarge { bytes: usize, limit: u32 },
    #[error("store is in read-only degraded mode (ENOSPC)")]
    ReadOnlyDegraded,
    #[error("store is poisoned after sync failure; cold reload required")]
    Poisoned,
    #[error("store is draining or closed")]
    ShuttingDown,
    #[error("invalid batch: {0}")]
    InvalidBatch(&'static str),
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum RejectReason {
    #[error("optimistic concurrency conflict: expected {expected:?}, actual {actual:?}")]
    VersionConflict { expected: Option<KeyVersion>, actual: Option<KeyVersion> },
    #[error("idempotency key issued at {issued_at} is older than window floor {window_floor}")]
    IdempotencyExpired { issued_at: CommitSeq, window_floor: CommitSeq },
    #[error("target key or subject is under an active erasure gate")]
    Erased,
    #[error("storage space exhausted before write; switched to ReadOnlyDegraded")]
    NoSpace,
    #[error("store is shutting down")]
    Closed,
}

#[derive(Debug, Clone, PartialEq, Eq, Error)]
#[non_exhaustive]
pub enum CodecError {
    #[error("truncated buffer: needed {needed} bytes, got {actual}")]
    Truncated { needed: usize, actual: usize },
    #[error("invalid magic bytes")]
    BadMagic,
    #[error("unsupported format version {found}")]
    UnsupportedVersion { found: u32 },
    #[error("unknown incompatible feature flags: 0x{bits:08x}")]
    UnknownIncompatFlags { bits: u32 },
    #[error("non-zero reserved bytes at offset {offset}")]
    NonZeroReserved { offset: usize },
    #[error("checksum or chain mismatch at offset {offset}")]
    ChecksumMismatch { offset: u64 },
    #[error("invalid enum discriminant {value} for {field}")]
    InvalidDiscriminant { field: &'static str, value: u64 },
}

#[derive(Debug, Error)]
#[non_exhaustive]
pub enum StoreError {
    #[error("store directory is already locked by another process")]
    AlreadyLocked,
    #[error("unsupported filesystem class {class:?} for active profile")]
    UnsupportedFilesystem { class: FsClass },
    #[error("profile mismatch: on-disk {on_disk:?}, requested {requested:?}")]
    ProfileMismatch { on_disk: DeploymentProfile, requested: DeploymentProfile },
    #[error("unsupported store format version {found}")]
    UnsupportedStoreVersion { found: u32 },
    #[error("both superblock slots are corrupt or unreadable")]
    CorruptSuperblock,
    #[error("invalid encryption key or MAC mismatch")]
    InvalidKey,
    #[error("confirmed log corruption in segment {segment_id:?} at offset {offset}")]
    LogCorruption { segment_id: SegmentId, offset: u64 },
    #[error("referenced segment {segment_id:?} is missing")]
    MissingSegment { segment_id: SegmentId },
    #[error("codec error: {0}")]
    Codec(#[from] CodecError),
    #[error("snapshot at {seq} expired")]
    SnapshotExpired { seq: CommitSeq },
    #[error("read deadline exceeded")]
    DeadlineExceeded,
    #[error("commit refused: {0}")]
    CommitRefused(#[from] CommitRefused),
    #[error("store is poisoned after sync failure ({op})")]
    Poisoned { op: &'static str },
    #[error("store is in read-only degraded mode (ENOSPC)")]
    ReadOnlyDegraded,
    #[error("store is closed")]
    Closed,
    #[error("erasure I/O failed at stage {stage:?} (errno={os_errno:?})")]
    ErasureIo { stage: ErasureIoStage, os_errno: Option<i32> },
    #[error("erasure rejected: {0}")]
    ErasureInvalid(&'static str),
    #[error("backup restore blocked by E-9 erasure watermark (backup={backup_seq}, erased={erased_through})")]
    RestoreBlockedByErasure { backup_seq: CommitSeq, erased_through: CommitSeq },
    #[error("memory budget exhausted in pool {pool}")]
    BudgetExhausted { pool: &'static str },
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("crypto error: {0}")]
    Crypto(Box<str>),
    #[error("internal invariant error: {0}")]
    Internal(Box<str>),
}

impl StoreError {
    #[must_use]
    pub const fn severity(&self) -> ErrorSeverity; // Rumpf entfällt
}

impl From<BudgetExhausted> for StoreError {
    fn from(err: BudgetExhausted) -> Self; // Rumpf entfällt
}

impl From<StoreError> for ContextraError {
    fn from(err: StoreError) -> Self; // Rumpf entfällt (projiziert ErasureIo, Timeout, Overloaded, PolicyViolation verlustfrei)
}

pub type StoreResult<T> = std::result::Result<T, StoreError>;

// ── 2. Profile & Konfiguration (`profile.rs`) ─────────────────────────────────

mod sealed {
    pub trait Sealed {}
    impl Sealed for super::Micro {}
    impl Sealed for super::Edge {}
    impl Sealed for super::Standard {}
    impl Sealed for super::Regulated {}
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum EncryptionPolicy { Optional, DefaultOn, Required }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ProfileLimits {
    pub profile: DeploymentProfile,
    pub max_ram_bytes: u64,
    pub max_file_bytes: u64,
    pub log_segment_bytes: u64,
    pub max_record_bytes: u32,
    pub max_frame_bytes: u32,
    pub erase_reserve_bytes: u64,
    pub block_cache_bytes: u64,
    pub block_cache_shards: usize,
    pub pointer_table_bytes: u64,
    pub commit_buf_bytes: u64,
    pub checkpoint_meta_bytes: u64,
    pub maint_scratch_bytes: u64,
    pub read_scratch_bytes: u64,
    pub idempotency_capacity: usize,
    pub max_bg_io_bps: Option<u64>,
    pub purge_deadline_hours: u32,
    pub offline_pii_grace_days: u8,
    pub encryption: EncryptionPolicy,
    pub allow_cow_fs_override: bool,
    pub wa_alarm_threshold_tenths: u32,
}

pub trait Profile: sealed::Sealed + Copy + Send + Sync + 'static {
    const PROFILE: DeploymentProfile;
    const LIMITS: ProfileLimits;
    /// Persistierter Wert fuer `store.sb` Offset 12 — **nie** `PROFILE as u32`.
    const PROFILE_ID: ProfileId;
}

/// Stabiler Zahlwert des Profils im Dateiformat. Entkoppelt die
/// Reihenfolge der `DeploymentProfile`-Varianten von den Bytes auf Platte
/// (`contextra-types/src/profile.rs` hat `Standard` als erste Variante und
/// `#[default]`; `Micro` kommt neu hinzu).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(transparent)]
pub struct ProfileId(u32);

impl ProfileId {
    pub const MICRO: Self = Self(1);
    pub const EDGE: Self = Self(2);
    pub const STANDARD: Self = Self(3);
    pub const REGULATED: Self = Self(4);
    #[inline]
    #[must_use]
    pub const fn get(self) -> u32 { self.0 }
}

impl From<DeploymentProfile> for ProfileId {
    fn from(p: DeploymentProfile) -> Self {
        match p {
            DeploymentProfile::Micro => Self::MICRO,
            DeploymentProfile::Edge => Self::EDGE,
            DeploymentProfile::Standard => Self::STANDARD,
            DeploymentProfile::Regulated => Self::REGULATED,
        }
    }
}

impl TryFrom<u32> for ProfileId {
    type Error = CodecError;
    /// # Fehler
    /// `CodecError::UnsupportedProfile` bei `0` oder `>= 5`.
    fn try_from(raw: u32) -> core::result::Result<Self, CodecError>; // Rumpf entfällt
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Micro;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Edge;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Standard;
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Regulated;

const MIB: u64 = 1024 * 1024;
const KIB: u32 = 1024;

impl Profile for Micro {
    const PROFILE: DeploymentProfile = DeploymentProfile::Micro;
    const PROFILE_ID: ProfileId = ProfileId::MICRO;
    const LIMITS: ProfileLimits = ProfileLimits {
        profile: DeploymentProfile::Micro,
        max_ram_bytes: 128 * MIB, max_file_bytes: 4 * MIB, log_segment_bytes: 2 * MIB,
        max_record_bytes: 256 * KIB, max_frame_bytes: 512 * KIB, erase_reserve_bytes: 16 * MIB,
        block_cache_bytes: 16 * MIB, block_cache_shards: 2, pointer_table_bytes: 2 * MIB,
        commit_buf_bytes: 2 * MIB, checkpoint_meta_bytes: 2 * MIB, maint_scratch_bytes: 8 * MIB,
        read_scratch_bytes: 4 * MIB, idempotency_capacity: IDEMPOTENCY_WINDOW_MICRO,
        max_bg_io_bps: Some(8 * MIB), purge_deadline_hours: PURGE_DEADLINE_HOURS_BASE,
        offline_pii_grace_days: OFFLINE_PII_GRACE_DAYS_BASE,
        encryption: EncryptionPolicy::Optional, allow_cow_fs_override: false, wa_alarm_threshold_tenths: 40,
    };
}

impl Profile for Edge {
    const PROFILE: DeploymentProfile = DeploymentProfile::Edge;
    const PROFILE_ID: ProfileId = ProfileId::EDGE;
    const LIMITS: ProfileLimits = ProfileLimits {
        profile: DeploymentProfile::Edge,
        max_ram_bytes: 512 * MIB, max_file_bytes: 16 * MIB, log_segment_bytes: 8 * MIB,
        max_record_bytes: 1024 * KIB, max_frame_bytes: 2 * 1024 * KIB, erase_reserve_bytes: 64 * MIB,
        block_cache_bytes: 64 * MIB, block_cache_shards: 8, pointer_table_bytes: 8 * MIB,
        commit_buf_bytes: 4 * MIB, checkpoint_meta_bytes: 8 * MIB, maint_scratch_bytes: 32 * MIB,
        read_scratch_bytes: 16 * MIB, idempotency_capacity: IDEMPOTENCY_WINDOW,
        max_bg_io_bps: Some(32 * MIB), purge_deadline_hours: PURGE_DEADLINE_HOURS_BASE,
        offline_pii_grace_days: OFFLINE_PII_GRACE_DAYS_BASE,
        encryption: EncryptionPolicy::DefaultOn, allow_cow_fs_override: false, wa_alarm_threshold_tenths: 60,
    };
}

impl Profile for Standard {
    const PROFILE: DeploymentProfile = DeploymentProfile::Standard;
    const PROFILE_ID: ProfileId = ProfileId::STANDARD;
    const LIMITS: ProfileLimits = ProfileLimits {
        profile: DeploymentProfile::Standard,
        max_ram_bytes: 4096 * MIB, max_file_bytes: 64 * MIB, log_segment_bytes: 32 * MIB,
        max_record_bytes: 4 * 1024 * KIB, max_frame_bytes: 8 * 1024 * KIB, erase_reserve_bytes: 192 * MIB,
        block_cache_bytes: 512 * MIB, block_cache_shards: 32, pointer_table_bytes: 64 * MIB,
        commit_buf_bytes: 16 * MIB, checkpoint_meta_bytes: 32 * MIB, maint_scratch_bytes: 128 * MIB,
        read_scratch_bytes: 128 * MIB, idempotency_capacity: IDEMPOTENCY_WINDOW,
        max_bg_io_bps: None, purge_deadline_hours: PURGE_DEADLINE_HOURS_BASE,
        offline_pii_grace_days: OFFLINE_PII_GRACE_DAYS_BASE,
        encryption: EncryptionPolicy::DefaultOn, allow_cow_fs_override: true, wa_alarm_threshold_tenths: 80,
    };
}

impl Profile for Regulated {
    const PROFILE: DeploymentProfile = DeploymentProfile::Regulated;
    const PROFILE_ID: ProfileId = ProfileId::REGULATED;
    const LIMITS: ProfileLimits = ProfileLimits {
        profile: DeploymentProfile::Regulated,
        max_ram_bytes: 4096 * MIB, max_file_bytes: 64 * MIB, log_segment_bytes: 32 * MIB,
        max_record_bytes: 4 * 1024 * KIB, max_frame_bytes: 8 * 1024 * KIB, erase_reserve_bytes: 192 * MIB,
        block_cache_bytes: 512 * MIB, block_cache_shards: 32, pointer_table_bytes: 64 * MIB,
        commit_buf_bytes: 16 * MIB, checkpoint_meta_bytes: 32 * MIB, maint_scratch_bytes: 128 * MIB,
        read_scratch_bytes: 128 * MIB, idempotency_capacity: IDEMPOTENCY_WINDOW,
        max_bg_io_bps: Some(32 * MIB), purge_deadline_hours: PURGE_DEADLINE_HOURS_REGULATED,
        offline_pii_grace_days: OFFLINE_PII_GRACE_DAYS_REGULATED,
        encryption: EncryptionPolicy::Required, allow_cow_fs_override: false, wa_alarm_threshold_tenths: 80,
    };
}

#[derive(Debug, Clone)]
pub struct StoreConfig<P: Profile> {
    limits: ProfileLimits,
    allow_cow_fs: bool,
    p0_coalesce_us: u32,
    max_physical_bytes_per_day: Option<u64>,
    _profile: PhantomData<P>,
}

impl<P: Profile> StoreConfig<P> {
    #[must_use]
    pub const fn for_profile() -> Self {
        Self {
            limits: P::LIMITS, allow_cow_fs: false, p0_coalesce_us: 0,
            max_physical_bytes_per_day: None, _profile: PhantomData,
        }
    }
    pub fn tighten_block_cache(self, bytes: u64) -> StoreResult<Self>; // Rumpf entfällt
    pub fn allow_cow_fs_if_permitted(self) -> StoreResult<Self>; // Rumpf entfällt
    #[must_use]
    pub const fn with_daily_tbw_budget(mut self, bytes_per_day: u64) -> Self {
        self.max_physical_bytes_per_day = Some(bytes_per_day);
        self
    }
    #[must_use]
    pub const fn with_p0_coalesce_us(mut self, micros: u32) -> Self {
        self.p0_coalesce_us = micros;
        self
    }
    #[must_use]
    pub const fn limits(&self) -> &ProfileLimits { &self.limits }
}

// ── 3. Compile-Time Lock-Ränge & `ViewCell` (`sync.rs`) ───────────────────────

pub const RANK_ROOT: u16 = 0;
pub const RANK_LANES: u16 = 10;
pub const RANK_PUBLISH: u16 = 20;
pub const RANK_VIEW: u16 = 30;
pub const RANK_KEYS: u16 = 50;
pub const RANK_PINS: u16 = 60;
pub const RANK_CACHE_SHARD: u16 = 70;

struct AssertRankOrder<const HELD: u16, const RANK: u16>;
impl<const HELD: u16, const RANK: u16> AssertRankOrder<HELD, RANK> {
    const OK: () = assert!(
        RANK > HELD,
        "INV-LOCK-1 violation: lock rank must strictly increase (RANK > HELD)"
    );
}

pub struct LockScope<const HELD: u16> { _not_send_sync: PhantomData<*const ()> }
pub struct RankedMutex<T, const RANK: u16> { inner: sync_prim::Mutex<T> }
pub struct RankedGuard<'g, T, const RANK: u16> {
    guard: sync_prim::MutexGuard<'g, T>,
    child_scope: LockScope<RANK>,
}

impl<T, const RANK: u16> RankedMutex<T, RANK> {
    #[must_use]
    pub fn new(value: T) -> Self { Self { inner: sync_prim::Mutex::new(value) } }
    pub fn lock<'g, const HELD: u16>(&'g self, _held: &'g mut LockScope<HELD>) -> StoreResult<RankedGuard<'g, T, RANK>>; // Rumpf entfällt (prüft AssertRankOrder::<HELD, RANK>::OK)
}

impl<T, const RANK: u16> RankedGuard<'_, T, RANK> {
    #[inline]
    pub fn split(&mut self) -> (&mut T, &mut LockScope<RANK>) { (&mut *self.guard, &mut self.child_scope) }
}

/// 128-B-Ausrichtung gegen False Sharing (eigener Typ statt `crossbeam-utils`:
/// kein neuer Dep). Loest das heute je Nutzungsort wiederholte
/// `#[repr(align(128))]` ab (`budget.rs:16`, `sstable/block_cache.rs:373`).
#[derive(Debug, Default)]
#[repr(align(128))]
pub(crate) struct CachePadded<T>(pub T);

impl<T> core::ops::Deref for CachePadded<T> {
    type Target = T;
    #[inline]
    fn deref(&self) -> &T { &self.0 }
}

pub(crate) struct ViewCell<T> {
    #[cfg(not(any(contextra_loom, contextra_shuttle)))]
    inner: arc_swap::ArcSwap<T>,
    #[cfg(any(contextra_loom, contextra_shuttle))]
    inner: sync_prim::RwLock<sync_prim::Arc<T>>,
}

impl<T> ViewCell<T> {
    pub(crate) fn load_full(&self) -> sync_prim::Arc<T>; // Rumpf entfällt
    pub(crate) fn store(&self, next: sync_prim::Arc<T>); // Rumpf entfällt
}

// ── 4. Umgebung (`vfs.rs`) & Budget (`budget.rs`) ─────────────────────────────

#[derive(Clone)]
pub struct StoreEnv {
    pub vfs: StdArc<dyn Vfs9>,
    pub clock: StdArc<dyn Clock>,
    pub boot_clock: StdArc<dyn BootClock>,
    pub rng: StdArc<dyn Rng>,
    pub metrics: StdArc<dyn MetricsSink>,
}

impl StoreEnv {
    #[must_use]
    pub fn system() -> Self; // Rumpf entfällt
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(usize)]
pub enum Pool { CommitLog = 0, PointerTable = 1, BlockCache = 2, CheckpointMeta = 3, Maintenance = 4, ReadScratch = 5 }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BudgetExhausted { pub pool: Pool, pub requested: u64, pub available: u64 }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PressureState { Normal, Elevated, Critical }

#[derive(Debug)]
pub struct BudgetLedger { max_total_bytes: u64 }

#[must_use = "Budget-Reservierung sofort verworfen"]
#[derive(Debug)]
pub struct Reservation<'l> { ledger: &'l BudgetLedger, pool: Pool, bytes: u64 }

impl<'l> Reservation<'l> {
    #[inline]
    #[must_use]
    pub const fn bytes(&self) -> u64 { self.bytes }
    #[inline]
    #[must_use]
    pub const fn pool(&self) -> Pool { self.pool }
    pub fn transfer(self, target: Pool) -> Result<Reservation<'l>, BudgetExhausted>; // Rumpf entfällt
}

impl Drop for Reservation<'_> {
    fn drop(&mut self); // Rumpf entfällt
}

impl BudgetLedger {
    #[must_use]
    pub fn from_profile(limits: &ProfileLimits) -> Self; // Rumpf entfällt
    pub fn try_reserve(&self, pool: Pool, bytes: u64) -> Result<Reservation<'_>, BudgetExhausted>; // Rumpf entfällt
    pub fn reserve_until(&self, pool: Pool, bytes: u64, timeout: Duration) -> Result<Reservation<'_>, BudgetExhausted>; // Rumpf entfällt
    #[must_use]
    pub fn used(&self, pool: Pool) -> u64; // Rumpf entfällt
    #[must_use]
    pub fn total_used(&self) -> u64; // Rumpf entfällt
    #[must_use]
    pub const fn max_total_bytes(&self) -> u64 { self.max_total_bytes }
}

pub struct AlignedPool { ledger: StdArc<BudgetLedger> }

impl AlignedPool {
    #[must_use]
    pub fn new(ledger: StdArc<BudgetLedger>) -> Self { Self { ledger } }
    pub fn take<'l>(&self, reservation: Reservation<'l>, len: usize) -> StoreResult<(AlignedBuffer, Reservation<'l>)>; // Rumpf entfällt
}

// ── 5. Byte-Codec-Typen (`codec.rs`, für Golden-Tests, Kani & Fuzzer) ─────────

pub const MAGIC_SUPERBLOCK: [u8; 8] = *b"CTXSB009";
pub const MAGIC_SEGMENT: [u8; 8] = *b"CTXSG009";
pub const MAGIC_FRAME: [u8; 4] = *b"CFR9";
pub const MAGIC_CHECKPOINT: [u8; 8] = *b"CTXCK009";
pub const MAGIC_KEYRUN_END: [u8; 8] = *b"KRN9END\0";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u16)]
pub enum SegmentKind { Log = 1, Relocated = 2, KeyRun = 3, IndexCache = 4 }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum RecordKind {
    Put = 1, Tombstone = 2, Catalog = 3, EraseRequest = 4, EraseComplete = 5,
    TimeAnchor = 6, GenerationBump = 7, RetentionPin = 8, RegisterSet = 9,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SuperblockSlot {
    pub format_version: u32, pub profile: DeploymentProfile, pub generation: u64,
    pub store_id: [u8; 16], pub incompat_flags: u32, pub compat_flags: u32,
    pub ckpt_id: u64, pub ckpt_seq: CommitSeq, pub ckpt_blake3: [u8; 32], pub ckpt_len: u64,
    pub boot_epoch: u64, pub last_boot_id: [u8; 16], pub epoch_kek_id: u64,
    pub erased_through: CommitSeq, pub clean_closed: bool,
    pub log_end_seg: Option<SegmentId>, pub log_end_off: u64, pub log_end_chain: [u8; 16],
}

impl SuperblockSlot {
    pub fn encode_into(&self, sb_mac_key: Option<&[u8; 32]>, out: &mut [u8; IO_ALIGN]); // Rumpf entfällt
    pub fn decode_checked(raw: &[u8; IO_ALIGN], slot_idx: u8, sb_mac_key: Option<&[u8; 32]>) -> Result<Self, CodecError>; // Rumpf entfällt
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SegmentHeader {
    pub kind: SegmentKind, pub flags: u16, pub store_id: [u8; 16], pub segment_id: SegmentId,
    pub first_seq: CommitSeq, pub boot_epoch: u64, pub prev_seg_chain: [u8; 16],
    pub cipher_id: u32, pub index_kind: Option<IndexKind>, pub fingerprint: [u8; 16], pub covered_seq: CommitSeq,
}

impl SegmentHeader {
    pub fn encode_into(&self, out: &mut [u8; IO_ALIGN]); // Rumpf entfällt
    pub fn decode_checked(raw: &[u8; IO_ALIGN], store_id: &[u8; 16], seg_id: SegmentId) -> Result<Self, CodecError>; // Rumpf entfällt
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FrameHeader {
    pub payload_len: u32, pub commit_seq: CommitSeq, pub durable_seq: CommitSeq,
    pub idempotency_key: [u8; 16], pub record_count: u32, pub flags: u16, pub wall_ms: Option<i64>,
}

impl FrameHeader {
    pub fn decode_checked(raw: &[u8; 64], store_id: &[u8; 16], seg_id: SegmentId, off: u64) -> Result<Self, CodecError>; // Rumpf entfällt
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecordHeader {
    pub total_len: ByteLen, pub kind: RecordKind, pub flags: u8, pub key_len: u16,
    pub commit_seq: CommitSeq, pub col_id: CatalogColId, pub gen_id: GenerationId,
    pub subject_id: Option<SubjectId>, pub source_id: Option<SourceId>, pub dek_id: Option<DekId>,
    pub boot_epoch: u64, pub boottime_ns: u64, pub lane: Lane, pub retention: RetentionClass,
    pub index_key_hash: [u8; 16],
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct CheckpointHeader {
    pub flags: u32, pub store_id: [u8; 16], pub ckpt_id: u64,
    pub ckpt_seq: CommitSeq, pub body_len: u64, pub prev_ckpt_id: u64,
}

// ── 6. Commit, Lanes, OCC, Idempotenz, Ticket & SeqWaiter (`commit.rs`) ───────

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Hash)]
#[non_exhaustive]
#[repr(u8)]
pub enum Lane { P0Safety = 0, P1Interactive = 1, P2Ingest = 2, P3Background = 3 }

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExpectedVersion { Any, Absent, Exactly(KeyVersion), CollectionAtMost(CommitSeq) }

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct IdempotencyKey { pub id: [u8; 16], pub issued_at: CommitSeq }

#[derive(Debug)]
#[non_exhaustive]
pub enum BatchOp<'a> {
    Put {
        col: CatalogColId, generation: GenerationId, key: &'a [u8], value: &'a [u8],
        subject_id: Option<SubjectId>, source_id: Option<SourceId>,
        retention: RetentionClass, retention_pinned: bool, expect: ExpectedVersion,
    },
    Delete { col: CatalogColId, key: &'a [u8], expect: ExpectedVersion },
    CreateCollection { name: &'a str, expected_dim: Option<u32>, fingerprint: Option<&'a [u8]> },
    BumpGeneration { col: CatalogColId, expected_gen: GenerationId, new_gen: GenerationId },
    SetRetentionPin { col: CatalogColId, key: &'a [u8], pinned: bool },
    SetRegister { register: RegisterId, value: &'a [u8] },
}

#[derive(Debug)]
pub struct CommitBatch<'a> {
    pub ops: Vec<BatchOp<'a>>,
    pub idempotency: Option<IdempotencyKey>,
    pub wall_ms: Option<i64>,
}

#[must_use = "CommitOutcome muss ausgewertet werden (inkl. DurabilityOutcomeUnknown)"]
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum CommitOutcome {
    Committed { seq: CommitSeq, deduplicated: bool },
    Rejected(RejectReason),
    DurabilityOutcomeUnknown { reason: Box<str> },
}

struct TicketSlot { outcome: Option<CommitOutcome>, waker: Option<Waker> }

#[must_use = "CommitTicket verwerfen laesst Dauerhaftigkeit unbestaetigt"]
pub struct CommitTicket {
    state: sync_prim::Arc<(sync_prim::Mutex<TicketSlot>, sync_prim::Condvar)>,
}

impl CommitTicket {
    #[must_use]
    pub fn wait(self) -> CommitOutcome; // Rumpf entfällt
    pub fn wait_timeout(self, timeout: Duration) -> Result<CommitOutcome, Self>; // Rumpf entfällt (Loom-sicher ohne wait_timeout-Stub)
}

impl Future for CommitTicket {
    type Output = CommitOutcome;
    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output>; // Rumpf entfällt
}

#[derive(Clone)]
pub struct SeqWaiter { inner: StdArc<StoreInner> }

impl SeqWaiter {
    #[must_use]
    pub fn current(&self) -> CommitSeq; // Rumpf entfällt
    pub fn wait_for(&self, target: CommitSeq, timeout: Duration) -> StoreResult<bool>; // Rumpf entfällt
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LatestValue {
    pub seq: CommitSeq, pub boot_epoch: u64, pub boottime_ns: u64, pub payload: Bytes,
}

// ── 7. Schlüsselindex: PointerTable & KeyRuns (`index.rs`) ───────────────────
//
// Entwurfsregel (`INV-VIEW-2`): Der gesamte Punktlese- und Scan-Pfad muss ohne
// Lock und ohne Retry allein aus `Arc<StoreView>` bedienbar sein. Daraus folgt
// zwingend eine *persistente* (strukturteilende) Zeigertabelle: Ein Clone je
// Commit (`O(n)`) ist ausgeschlossen, ein geteilter veraenderlicher Zustand
// ebenso (dann waere der Lesepfad nicht lock-frei). Gewaehlt ist ein
// kopierpfad-basierter B-Baum (Fanout 32) ueber `index_key_hash` in
// Schluesselordnung, sodass `get` **und** `cursor` dieselbe Struktur nutzen.
// Kosten je Commit: `O(k * log32 n)` kopierte Knoten (bei n = 1e6: 4 Ebenen),
// nicht `O(n)`. Klartextschluessel stehen nie im RAM (`B-500`).

/// Zustandsbits eines Zeigereintrags (eigener `u8`-Newtype statt `bitflags`:
/// kein neuer Dep, fail-closed bei unbekannten Bits).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
#[repr(transparent)]
pub struct PointerFlags(u8);

impl PointerFlags {
    pub const TOMBSTONE: Self = Self(1 << 0);
    pub const INLINE: Self = Self(1 << 1);
    pub const RETENTION_PINNED: Self = Self(1 << 2);
    const KNOWN: u8 = 0b0000_0111;
    #[inline]
    #[must_use]
    pub const fn contains(self, other: Self) -> bool { (self.0 & other.0) == other.0 }
    #[inline]
    #[must_use]
    pub const fn union(self, other: Self) -> Self { Self(self.0 | other.0) }
    /// # Fehler
    /// `CodecError::UnknownFlagBit` bei gesetztem unbekanntem Bit (fail-closed).
    pub const fn from_bits_checked(raw: u8) -> core::result::Result<Self, CodecError>; // Rumpf entfällt
}

/// Ein Zeiger auf genau eine Schluesselfassung (48 B, `repr(C)`, 8-B-ausgerichtet).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(C)]
pub struct PointerEntry {
    pub lsn: Lsn,                       // 16 B (None-Fall: Tombstone, siehe flags)
    pub commit_seq: CommitSeq,          //  8 B
    pub key_version: KeyVersion,        //  8 B
    pub col: CatalogColId,              //  4 B
    pub generation: GenerationId,       //  4 B
    pub flags: PointerFlags,            //  1 B (TOMBSTONE | INLINE | RETENTION_PINNED)
    pub inline_len: u8,                 //  1 B (nur bei INLINE, <= INLINE_VALUE_MAX)
    pub reserved: [u8; 6],              //  6 B, zwingend 0x00
}

const _: () = assert!(core::mem::size_of::<PointerEntry>() == 48);

/// Persistente, strukturteilende Zeigertabelle (kopierpfad-B-Baum, Fanout 32).
/// Jeder `insert`/`remove` liefert eine **neue** `PointerTable`; die alte bleibt
/// fuer bereits publizierte `StoreView`s unveraendert gueltig (`INV-VIEW-2`).
pub struct PointerTable {
    root: Option<StdArc<PtNode>>,
    len: usize,
    bytes_resident: usize,
}

enum PtNode {
    Leaf { hashes: Vec<[u8; 16]>, entries: Vec<PointerEntry> },
    Inner { separators: Vec<[u8; 16]>, children: Vec<StdArc<PtNode>> },
}

impl PointerTable {
    #[must_use]
    pub fn empty() -> Self; // Rumpf entfällt
    /// O(log32 n), 0 Allocs, 0 Locks — der Punktlese-Hotpath.
    #[must_use]
    pub fn lookup(&self, index_key_hash: &[u8; 16]) -> Option<PointerEntry>; // Rumpf entfällt
    /// Nur `ctx-commit` (Ein-Schreiber). Kopiert ausschliesslich den Pfad.
    #[must_use]
    pub fn inserted(&self, index_key_hash: [u8; 16], entry: PointerEntry) -> Self; // Rumpf entfällt
    /// Stapel-Einfuegung einer sortierten Commit-Gruppe: ein Pfadkopie-Durchlauf
    /// statt `k` einzelner (`GROUP_MAX_ITEMS`-Buendelung, weniger Arbeit je Commit).
    #[must_use]
    pub fn inserted_sorted(&self, sorted: &[([u8; 16], PointerEntry)]) -> Self; // Rumpf entfällt
    #[must_use]
    pub fn without_below(&self, horizon: CommitSeq) -> Self; // Rumpf entfällt (nach KeyRun-Flush)
    #[must_use]
    pub fn range<'t>(&'t self, range: KeyRange<'_>) -> PointerRange<'t>; // Rumpf entfällt (leihend, 0 Allocs)
    #[must_use]
    pub const fn len(&self) -> usize { self.len }
    #[must_use]
    pub const fn is_empty(&self) -> bool { self.len == 0 }
    /// Residenter RAM in Bytes (`BudgetLedger`-Pool `Pool::PointerTable`, `INV-MEM-1`).
    #[must_use]
    pub const fn bytes_resident(&self) -> usize { self.bytes_resident }
    /// Flush-Schwelle: ab `ProfileLimits::pointer_table_bytes` schreibt
    /// `ctx-maint` einen Delta-`KeyRun` und ruft `without_below`.
    #[must_use]
    pub fn needs_flush<P: Profile>(&self) -> bool; // Rumpf entfällt
}

/// Leihender Bereichsiterator ueber die RAM-Ebene (0 Heap-Allocs).
pub struct PointerRange<'t> { _life: PhantomData<&'t PointerTable> }

impl PointerRange<'_> {
    pub fn next_entry(&mut self) -> Option<(&[u8; 16], PointerEntry)>; // Rumpf entfällt
}

/// Unveraenderliche Menge versiegelter Schluesselläufe (<= 4 Deltas + 1 Basis).
/// Jeder Lauf ist eine versiegelte `.cseg`-Datei (`Kind 3`) und wird ueber den
/// S3-FIFO-Cache per `O_DIRECT` 4-KiB-blockweise gelesen.
pub struct KeyRunSet {
    base: Option<KeyRunHandle>,
    deltas: Vec<KeyRunHandle>, // len <= KEYRUN_MAX_DELTAS
}

#[derive(Debug, Clone)]
pub struct KeyRunHandle {
    pub segment_id: SegmentId,
    pub covered_seq: CommitSeq,
    pub entries: u64,
    pub fence_block: u32,
    lease: StdArc<FileLease>,
}

impl KeyRunSet {
    /// Suchreihenfolge fuer `Snapshot::get`: (1) `PointerTable` (RAM, O(log32 n),
    /// 0 Syscalls), (2) Deltas **absteigend** nach `covered_seq`, (3) Basis.
    /// Abbruch beim ersten Treffer mit `commit_seq <= view.visible_seq`.
    /// Worst Case ohne Bloom: 1 Fence-Block + 1 Datenblock je Lauf = <= 10 Blöcke
    /// (`M3` prueft die Kippbedingung zur Bloom-Wiedereinfuehrung, `D-207` E5).
    pub fn lookup(
        &self,
        index_key_hash: &[u8; 16],
        visible_seq: CommitSeq,
        cache: &BlockCache,
    ) -> StoreResult<Option<PointerEntry>>; // Rumpf entfällt
    #[must_use]
    pub fn delta_count(&self) -> usize; // Rumpf entfällt
    #[must_use]
    pub fn needs_merge(&self) -> bool; // Rumpf entfällt (delta_count == KEYRUN_MAX_DELTAS)
}

/// Unveraenderliche Zuordnung `SegmentId -> geoeffnete Datei` samt `FileLease`.
/// Wird beim Rotieren/Umlagern als Ganzes ersetzt (Pfadkopie wie oben).
pub struct SegmentMap {
    entries: Vec<(SegmentId, SegmentHandle)>, // sortiert nach SegmentId
}

#[derive(Clone)]
pub struct SegmentHandle {
    pub segment_id: SegmentId,
    pub kind: SegmentKind,
    pub len_bytes: u64,
    file: StdArc<dyn VfsFile9>,
    lease: StdArc<FileLease>,
}

impl SegmentMap {
    #[must_use]
    pub fn get(&self, id: SegmentId) -> Option<&SegmentHandle>; // Rumpf entfällt (Binaersuche)
    #[must_use]
    pub fn with_added(&self, handle: SegmentHandle) -> Self; // Rumpf entfällt
    #[must_use]
    pub fn without(&self, id: SegmentId) -> Self; // Rumpf entfällt
}

/// Verhindert `unlink` einer noch referenzierten Datei bis zum letzten `Drop`
/// (`INV-DELETE-4`, `rt13`). `ctx-maint` wartet hoechstens
/// `SNAPSHOT_LEASE_SECS` und protokolliert danach `degraded_signals`.
pub struct FileLease {
    segment_id: SegmentId,
    holders: sync_prim::atomic::AtomicU64,
}

impl FileLease {
    #[must_use]
    pub fn is_released(&self) -> bool; // Rumpf entfällt (holders == 0, Acquire)
}

/// 4-KiB-ausgerichteter Puffer aus `AlignedPool` (`O_DIRECT`-faehig).
/// Freigabe gibt die `Reservation` im `BudgetLedger` frei (`INV-MEM-1`).
pub struct AlignedBuffer {
    ptr: StdArc<[u8]>, // 4-KiB-ausgerichtet durch AlignedPool
    len: usize,
}

impl AlignedBuffer {
    #[must_use]
    pub fn as_slice(&self) -> &[u8]; // Rumpf entfällt
    #[must_use]
    pub const fn len(&self) -> usize { self.len }
    #[must_use]
    pub const fn is_empty(&self) -> bool { self.len == 0 }
}

/// S3-FIFO-Blockcache (128-B-`CachePadded`, `DetMap`/`XXH3-64`, `2/8/32` Shards).
/// Treffer = 0 Syscalls; Fehltreffer = genau ein 4-KiB-`O_DIRECT`-`pread`
/// (bzw. QD4-Stapel ueber `get_many_sorted`).
pub struct BlockCache { shards: Vec<CacheShard> }

/// Ein Shard des S3-FIFO (eigener `RankedMutex` auf `RANK_CACHE_SHARD`; nie
/// zwei Shards zugleich gesperrt). 128-B-`CachePadded` gegen False Sharing.
struct CacheShard {
    small: VecDeque<[u8; 16]>,
    main: VecDeque<[u8; 16]>,
    ghost: VecDeque<[u8; 16]>,
    map: DetMap<[u8; 16], StdArc<AlignedBuffer>>,
    hits: CachePadded<sync_prim::atomic::AtomicU64>,
    misses: CachePadded<sync_prim::atomic::AtomicU64>,
}

impl BlockCache {
    pub fn block(
        &self,
        seg: &SegmentHandle,
        block_idx: u32,
    ) -> StoreResult<StdArc<AlignedBuffer>>; // Rumpf entfällt
    /// QD4-Stapelabruf fuer Top-`3*k`-Rerank: sortiert, dedupliziert, max. 4
    /// offene Anforderungen; `out` wird vom Aufrufer gestellt (0 Allocs).
    pub fn blocks_batched(
        &self,
        requests: &[(SegmentId, u32)],
        out: &mut [Option<StdArc<AlignedBuffer>>],
    ) -> StoreResult<()>; // Rumpf entfällt
}

// ── 7b. Sicht, Snapshot, Zero-Copy-Cursor & LogScan (`view.rs`) ───────────────

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RecordOrigin {
    pub commit_seq: CommitSeq, pub key_version: KeyVersion, pub lsn: Option<Lsn>,
    pub col: CatalogColId, pub generation: GenerationId,
    pub subject_id: Option<SubjectId>, pub source_id: Option<SourceId>, pub dek_id: Option<DekId>,
    pub boot_epoch: u64, pub boottime_ns: u64, pub retention: RetentionClass, pub retention_pinned: bool,
}

/// Lesbarer Verweis auf genau einen Record.
///
/// Bewusst **ohne** Lifetime-Parameter: `Single` haelt den Cache-Block per
/// `Arc`-Refcount statt per Leihe, damit ein Treffer den `Snapshot` ueberdauern
/// kann, ohne den Block zu kopieren (Zero-Copy ueber `to_shared_bytes`).
/// `Assembled` deckt nur Records ueber Blockgrenze, `Inline` nur Werte
/// `<= INLINE_VALUE_MAX` aus dem Schluessellauf (0 Wertblock-I/O).
pub enum RecordRef {
    Single { block: StdArc<AlignedBuffer>, range: Range<usize>, origin: RecordOrigin },
    Assembled { buf: AlignedBuffer, len: usize, origin: RecordOrigin },
    Inline { data: [u8; INLINE_VALUE_MAX], len: u8, origin: RecordOrigin },
}

// Groessenschranke fuer `get_many_sorted`: Aufrufer dimensionieren `out` als
// Stack-Array (`[None; 3 * MAX_K]`); 3*32 Eintraege bleiben damit < 8 KiB.
const _: () = assert!(core::mem::size_of::<RecordRef>() <= 224);

impl RecordRef {
    #[must_use]
    pub fn bytes(&self) -> &[u8]; // Rumpf entfällt
    #[must_use]
    pub fn to_shared_bytes(&self) -> Bytes; // Rumpf entfällt (Zero-Copy für Single)
    #[inline]
    #[must_use]
    pub const fn origin(&self) -> RecordOrigin {
        match self { Self::Single { origin, .. } | Self::Assembled { origin, .. } | Self::Inline { origin, .. } => *origin }
    }
}

/// Vollstaendige, unveraenderliche Lesesicht. **Alles**, was `Snapshot::get`,
/// `cursor` und `log_scan` brauchen, liegt hier drin; ein Leser beruehrt nach
/// `ViewCell::load_full()` keinen weiteren gemeinsamen Zustand (`INV-VIEW-2`).
/// Publikation ausschliesslich durch `ctx-commit` bzw. `ctx-maint` als Ganzes.
pub struct StoreView {
    pub visible_seq: CommitSeq,
    pub generations: BTreeMap<CatalogColId, GenerationId>,
    /// RAM-Ebene des Schluesselindex (strukturteilend, siehe Abschnitt 7).
    pub pointer_table: StdArc<PointerTable>,
    /// Versiegelte Schluesselläufe samt `FileLease` (verhindert `unlink`).
    pub key_runs: StdArc<KeyRunSet>,
    /// Zuordnung `SegmentId -> Datei-Handle` fuer die Wertaufloesung.
    pub segments: StdArc<SegmentMap>,
    /// Epoche des Loesch-Gates zum Zeitpunkt der Publikation. **Nur Hinweis fuer
    /// die Cache-Invalidierung** — die verbindliche Pruefung laeuft bei *jedem*
    /// Zugriff live ueber `StoreInner::read_gate` (`dyn ReadGate`, eine
    /// `Relaxed`-Atomic-Last im Schnellpfad). So blendet `StoreGate` Daten auch
    /// fuer bereits laufende Snapshots sofort aus (`INV-DELETE-2`); ein
    /// eingefrorenes Gate in der Sicht wuerde bis zu `SNAPSHOT_LEASE_SECS`
    /// geloeschte Daten weiter ausliefern.
    pub gate_epoch: u64,
}

const _: () = assert!(core::mem::size_of::<StoreView>() <= 96);

#[derive(Debug, Clone, Copy)]
pub struct KeyRange<'a> { pub start: Bound<&'a [u8]>, pub end: Bound<&'a [u8]> }

#[derive(Debug, Clone, Copy, Default)]
pub struct RecordFilter {
    pub min_seq: Option<CommitSeq>, pub max_seq: Option<CommitSeq>,
    pub col: Option<CatalogColId>, pub subject_id: Option<SubjectId>, pub source_id: Option<SourceId>,
}

#[must_use = "Snapshot sollte gelesen oder explizit verworfen werden"]
pub struct Snapshot<'s, P: Profile> {
    store: &'s StoreInner,
    view: sync_prim::Arc<StoreView>,
    pin_id: u64,
    deadline_mono_ns: u64,
    _profile: PhantomData<P>,
}

impl<P: Profile> Drop for Snapshot<'_, P> {
    fn drop(&mut self); // Rumpf entfällt (unpin_snapshot)
}

impl<'s, P: Profile> Snapshot<'s, P> {
    #[must_use]
    pub fn seq(&self) -> CommitSeq; // Rumpf entfällt (nicht const fn wg. Arc-Deref)
    #[must_use]
    pub fn collection_generation(&self, col: CatalogColId) -> Option<GenerationId>; // Rumpf entfällt
    /// Arbeit je Aufruf: 1x `PointerTable::lookup` (RAM) → bei Fehltreffer
    /// hoechstens `1 + KEYRUN_MAX_DELTAS` Lauf-Sondierungen → 1 Wertblock.
    /// Cache-Treffer = 0 Syscalls, 0 Heap-Allocs (`EXP-3`: <= 0,8 µs `Standard`).
    pub fn get(&self, key: &[u8]) -> StoreResult<Option<RecordRef>>; // Rumpf entfällt
    /// Stapel-Punktlesen fuer den Top-`3*k`-Rerank. Der Aufrufer stellt `out`
    /// (Laenge == `keys.len()`), damit der Heisspfad **0 Allocs** hat; die
    /// frueher vorgesehene `Vec`-Rueckgabe kostete je Rerank ~30 x 56 B.
    /// `keys` muss aufsteigend sortiert sein (`InvalidInput` sonst), damit der
    /// QD4-Prefetch Blöcke zusammenfasst.
    pub fn get_many_sorted(
        &self,
        keys: &[&[u8]],
        out: &mut [Option<RecordRef>],
    ) -> StoreResult<()>; // Rumpf entfällt (QD4-Prefetch, 0 Allocs)
    pub fn cursor<'a>(&'a self, range: KeyRange<'a>, stop: &'a (dyn Fn() -> bool + Send + Sync)) -> StoreResult<ScanCursor<'a>>; // Rumpf entfällt
    pub fn log_scan<'a>(&'a self, filter: RecordFilter, stop: &'a (dyn Fn() -> bool + Send + Sync)) -> StoreResult<LogScan<'a>>; // Rumpf entfällt
}

pub struct EntryRef<'e> { key: &'e [u8], seq: CommitSeq, version: KeyVersion, value: &'e [u8] }

impl<'e> EntryRef<'e> {
    #[inline]
    #[must_use]
    pub const fn key(&self) -> &'e [u8] { self.key }
    #[inline]
    #[must_use]
    pub const fn seq(&self) -> CommitSeq { self.seq }
    #[inline]
    #[must_use]
    pub const fn version(&self) -> KeyVersion { self.version }
    #[inline]
    #[must_use]
    pub const fn value_bytes(&self) -> &'e [u8] { self.value }
}

pub struct ScanCursor<'s> { _life: PhantomData<&'s ()> }

impl ScanCursor<'_> {
    pub fn advance(&mut self) -> StoreResult<Option<(&[u8], &[u8])>>; // Rumpf entfällt
    pub fn advance_entry(&mut self) -> StoreResult<Option<EntryRef<'_>>>; // Rumpf entfällt
    pub fn seek(&mut self, target: &[u8]) -> StoreResult<()>; // Rumpf entfällt
}

impl KvCursor for ScanCursor<'_> {
    fn advance(&mut self) -> contextra_types::Result<Option<(&[u8], &[u8])>>; // Rumpf entfällt
    fn seek(&mut self, target: &[u8]) -> contextra_types::Result<()>; // Rumpf entfällt
}

impl<P: Profile> KvRead for Snapshot<'_, P> {
    fn seq(&self) -> CommitSeq; // Rumpf entfällt
    fn get(&self, key: &[u8]) -> contextra_types::Result<Option<Bytes>>; // Rumpf entfällt
    fn cursor<'a>(&'a self, start: Bound<&'a [u8]>, end: Bound<&'a [u8]>, stop: &'a (dyn Fn() -> bool + Send + Sync)) -> contextra_types::Result<Box<dyn KvCursor + 'a>>; // Rumpf entfällt
}

pub struct LogScan<'s> { _life: PhantomData<&'s ()> }

impl LogScan<'_> {
    pub fn next_record(&mut self) -> StoreResult<Option<RecordRef>>; // Rumpf entfällt
}

// ── 8. Löschen (`erase.rs`) & Publikation (`publish.rs`) ──────────────────────

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum EraseScope {
    Subject(SubjectId),
    Source { col: CatalogColId, source_id: SourceId },
    Keys { col: CatalogColId, key_hashes: Vec<[u8; 16]> },
    SeqWindow { through_seq: CommitSeq },
}

#[must_use = "ErasePlan muss ausgefuehrt oder bewusst verworfen werden"]
#[derive(Debug)]
pub struct ErasePlan<P: Profile> {
    store_id: [u8; 16], erasure_id: ErasureId, scope: EraseScope,
    target_stage: EraseStage, estimated_rewrite_bytes: u64, _profile: PhantomData<P>,
}

impl<P: Profile> ErasePlan<P> {
    #[inline]
    #[must_use]
    pub const fn erasure_id(&self) -> ErasureId { self.erasure_id }
    #[inline]
    #[must_use]
    pub const fn estimated_rewrite_bytes(&self) -> u64 { self.estimated_rewrite_bytes }
    #[inline]
    #[must_use]
    pub const fn target_stage(&self) -> EraseStage { self.target_stage }
}

pub struct Irreversible { plan_id: ErasureId }

impl Irreversible {
    #[inline]
    #[must_use]
    pub const fn acknowledge<P: Profile>(plan: &ErasePlan<P>) -> Self { Self { plan_id: plan.erasure_id } }
}

#[must_use = "EraseTicket muss auf erreichte Stufe geprueft werden"]
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct EraseTicket {
    pub erasure_id: ErasureId, pub reached: EraseStage, pub gated_seq: CommitSeq,
    pub purged_seq: Option<CommitSeq>, pub bytes_rewritten: u64,
    pub hardware_root_backed: bool, pub proof: Option<DeletionProofV4>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct VerifyErasedReport {
    pub structural_hits: u64, pub raw_byte_hits: u64, pub positive_control_passed: bool,
    pub segments_scanned: u64, pub bytes_scanned: u64, pub hardware_root_backed: bool,
}

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct PurgeDeadlineReport { pub segments_relocated: u64, pub bytes_reclaimed: u64 }

pub struct StagedFile { segment_id: SegmentId, bytes_written: u64 }

impl StagedFile {
    /// Führt `fsync(file)` + `sync_dir(data_dir)` aus und erzeugt ein `DurableFileWitness` (`INV-PUB-1`).
    pub fn finish(self) -> StoreResult<DurableFileWitness>; // Rumpf entfällt
}

#[must_use = "DurableFileWitness muss publiziert oder explizit verworfen werden"]
#[derive(Debug)]
pub struct DurableFileWitness { segment_id: SegmentId, len: u64, blake3: [u8; 32] }

#[must_use = "PublishedCheckpoint gibt obsolete Altdateien erst via remove_obsolete frei"]
pub struct PublishedCheckpoint { pub ckpt_id: u64, pub ckpt_seq: CommitSeq, obsolete_segments: Vec<SegmentId> }

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub struct RemovalReport { pub files_removed: u64, pub bytes_reclaimed: u64 }

impl PublishedCheckpoint {
    pub fn remove_obsolete(self) -> StoreResult<RemovalReport>; // Rumpf entfällt (`INV-PUB-2`)
}

// ── 9. Haupt-Handle `Store<P>`, `DynStore`, `DynSnapshot` & Typestate ─────────

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
#[non_exhaustive]
#[repr(u8)]
pub enum Health { Running = 0, ReadOnlyDegraded = 1, Poisoned = 2, Draining = 3, Closed = 4 }

#[non_exhaustive]
pub enum KeySource {
    Unencrypted,
    Encrypted {
        provider: StdArc<dyn KeyProvider>,
        same_device: SameDevicePolicy,
        anchor: Option<StdArc<dyn EpochKeyAnchor>>,
        proof_signer: Option<StdArc<dyn DeletionProofSigner>>,
    },
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct OpenReport {
    pub format_version: u32, pub visible_seq: CommitSeq, pub ckpt_id: u64,
    pub boot_epoch: u64, pub wall_trust: WallTrust, pub fs_class: FsClass,
    pub direct_io_active: bool, pub atomic_writes_active: bool, pub frames_replayed: u64,
    pub torn_tail_bytes_discarded: u64, pub orphan_files_removed: u64,
    pub rebuilt_caches: Vec<IndexKind>, pub resumed_erasures: u64,
}

#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ShutdownReport {
    pub drained_by_lane: [u64; 4], pub remaining_by_lane: [u64; 4],
    pub maintenance_stopped: bool, pub checkpoint_written: bool,
    pub clean_superblock_written: bool, pub deadline_hit: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct StoreStats {
    pub visible_seq: CommitSeq, pub confirmed_seq: CommitSeq, pub erased_through: CommitSeq,
    pub active_pins: u32, pub active_segments: u32, pub keyrun_count: u8,
    pub logical_bytes_written: u64, pub physical_bytes_written: u64, pub pressure: PressureState,
}

pub(crate) struct StoreInner {
    limits: ProfileLimits,
    store_id: [u8; 16],
    view: ViewCell<StoreView>,
    budget: StdArc<BudgetLedger>,
    env: StoreEnv,
    _publish_lock: RankedMutex<(), RANK_PUBLISH>,
    _keys_lock: RankedMutex<Option<Box<dyn SubjectKeyStore>>, RANK_KEYS>,
}

pub struct Store<P: Profile> { inner: StdArc<StoreInner>, _profile: PhantomData<P> }

impl<P: Profile> Store<P> {
    pub fn open(dir: &Path, cfg: StoreConfig<P>, env: StoreEnv, keys: KeySource, applier: Option<StdArc<dyn CommitApplier>>) -> StoreResult<(Self, OpenReport)>; // Rumpf entfällt
    pub fn commit(&self, lane: Lane, batch: CommitBatch<'_>) -> Result<CommitTicket, CommitRefused>; // Rumpf entfällt
    pub fn snapshot(&self) -> StoreResult<Snapshot<'_, P>>; // Rumpf entfällt
    #[must_use]
    pub fn seq_waiter(&self) -> SeqWaiter; // Rumpf entfällt
    #[must_use]
    pub fn latest(&self, register: RegisterId) -> Option<LatestValue>; // Rumpf entfällt
    #[must_use]
    pub fn resolve_seq_at_boottime(&self, boot_epoch: u64, boottime_ns: u64) -> Option<CommitSeq>; // Rumpf entfällt
    #[must_use]
    pub fn resolve_seq_at_wall_ms(&self, unix_ms: i64) -> Option<CommitSeq>; // Rumpf entfällt
    pub fn update_wall_trust(&self, trust: WallTrust, wall_ms: i64) -> StoreResult<()>; // Rumpf entfällt
    pub fn plan_erase(&self, scope: EraseScope, target: EraseStage) -> StoreResult<ErasePlan<P>>; // Rumpf entfällt
    pub fn execute_erase(&self, plan: ErasePlan<P>, ack: Irreversible) -> StoreResult<EraseTicket>; // Rumpf entfällt
    pub fn verify_erased(&self, scope: &EraseScope) -> StoreResult<VerifyErasedReport>; // Rumpf entfällt
    pub fn enforce_purge_deadlines(&self) -> StoreResult<PurgeDeadlineReport>; // Rumpf entfällt
    #[must_use]
    pub fn read_gate(&self) -> StdArc<dyn ReadGate>; // Rumpf entfällt
    #[must_use]
    pub fn health(&self) -> Health; // Rumpf entfällt
    #[must_use]
    pub fn stats(&self) -> StoreStats; // Rumpf entfällt
    #[must_use]
    pub fn budget_ledger(&self) -> &StdArc<BudgetLedger> { &self.inner.budget }
    pub fn reload_cold(&mut self) -> StoreResult<OpenReport>; // Rumpf entfällt
    pub fn prepare_shutdown(&self, budget: Duration) -> StoreResult<ShutdownReport>; // Rumpf entfällt
    pub fn close(self) -> StoreResult<()>; // Rumpf entfällt
    #[must_use]
    pub fn into_dyn(self) -> DynStore { DynStore { inner: self.inner } }
}

impl<P: Profile> CommitSink for Store<P> {
    fn submit_opaque(&self, lane: WriteLane, ops: &[OpaqueOp<'_>]) -> contextra_types::Result<Box<dyn CommitHandle>>; // Rumpf entfällt (Hülle um Store::commit)
    // `commit_opaque_blocking` uebernimmt die Standard-Implementierung.
}

impl CommitHandle for CommitTicket {
    fn wait(self: Box<Self>) -> contextra_types::Result<CommitSeq>; // Rumpf entfällt
    fn wait_timeout(self: Box<Self>, timeout: Duration) -> contextra_types::Result<Option<CommitSeq>>; // Rumpf entfällt
    fn poll_seq(&self) -> Option<contextra_types::Result<CommitSeq>>; // Rumpf entfällt
}

impl<P: Profile> IndexCache for Store<P> {
    fn load(&self, kind: IndexKind, expected_fingerprint: [u8; 16]) -> contextra_types::Result<Option<Box<dyn CacheReader>>>; // Rumpf entfällt
    fn store(&self, kind: IndexKind, covered_seq: CommitSeq, fingerprint: [u8; 16], source: &mut dyn BlockSource) -> contextra_types::Result<()>; // Rumpf entfällt
    fn invalidate(&self, kind: IndexKind) -> contextra_types::Result<()>; // Rumpf entfällt
}

impl<P: Profile> BackupSource for Store<P> {
    fn begin_backup(&self) -> contextra_types::Result<(BackupManifest, Box<dyn BackupLease>)>; // Rumpf entfällt
    fn verify_restore_eligible(&self, manifest: &BackupManifest, current_erased_through: CommitSeq) -> contextra_types::Result<()>; // Rumpf entfällt
}

#[must_use = "DynSnapshot sollte gelesen oder explizit verworfen werden"]
pub struct DynSnapshot<'s> { store: &'s StoreInner, view: sync_prim::Arc<StoreView>, pin_id: u64, deadline_mono_ns: u64 }

impl Drop for DynSnapshot<'_> {
    fn drop(&mut self); // Rumpf entfällt
}

impl DynSnapshot<'_> {
    #[must_use]
    pub fn seq(&self) -> CommitSeq; // Rumpf entfällt
    #[must_use]
    pub fn collection_generation(&self, col: CatalogColId) -> Option<GenerationId>; // Rumpf entfällt
    pub fn get(&self, key: &[u8]) -> StoreResult<Option<RecordRef>>; // Rumpf entfällt
    pub fn get_many_sorted(&self, keys: &[&[u8]]) -> StoreResult<Vec<Option<RecordRef>>>; // Rumpf entfällt
    pub fn cursor<'a>(&'a self, range: KeyRange<'a>, stop: &'a (dyn Fn() -> bool + Send + Sync)) -> StoreResult<ScanCursor<'a>>; // Rumpf entfällt
    pub fn log_scan<'a>(&'a self, filter: RecordFilter, stop: &'a (dyn Fn() -> bool + Send + Sync)) -> StoreResult<LogScan<'a>>; // Rumpf entfällt
}

impl KvRead for DynSnapshot<'_> {
    fn seq(&self) -> CommitSeq; // Rumpf entfällt
    fn get(&self, key: &[u8]) -> contextra_types::Result<Option<Bytes>>; // Rumpf entfällt
    fn cursor<'a>(&'a self, start: Bound<&'a [u8]>, end: Bound<&'a [u8]>, stop: &'a (dyn Fn() -> bool + Send + Sync)) -> contextra_types::Result<Box<dyn KvCursor + 'a>>; // Rumpf entfällt
}

/// Typ-gelöschter Store-Wrapper mit vollständiger Delegation für CLI und `contextra-ffi`.
pub struct DynStore { inner: StdArc<StoreInner> }

impl DynStore {
    pub fn open_dynamic(dir: &Path, profile: DeploymentProfile, env: StoreEnv, keys: KeySource, applier: Option<StdArc<dyn CommitApplier>>) -> StoreResult<(Self, OpenReport)>; // Rumpf entfällt
    #[must_use]
    pub fn profile(&self) -> DeploymentProfile { self.inner.limits.profile }
    pub fn commit(&self, lane: Lane, batch: CommitBatch<'_>) -> Result<CommitTicket, CommitRefused>; // Rumpf entfällt
    pub fn snapshot(&self) -> StoreResult<DynSnapshot<'_>>; // Rumpf entfällt
    #[must_use]
    pub fn seq_waiter(&self) -> SeqWaiter; // Rumpf entfällt
    #[must_use]
    pub fn latest(&self, register: RegisterId) -> Option<LatestValue>; // Rumpf entfällt
    pub fn verify_erased(&self, scope: &EraseScope) -> StoreResult<VerifyErasedReport>; // Rumpf entfällt
    #[must_use]
    pub fn read_gate(&self) -> StdArc<dyn ReadGate>; // Rumpf entfällt
    #[must_use]
    pub fn health(&self) -> Health; // Rumpf entfällt
    #[must_use]
    pub fn stats(&self) -> StoreStats; // Rumpf entfällt
    #[must_use]
    pub fn budget_ledger(&self) -> &StdArc<BudgetLedger> { &self.inner.budget }
    pub fn reload_cold(&mut self) -> StoreResult<OpenReport>; // Rumpf entfällt
    pub fn prepare_shutdown(&self, budget: Duration) -> StoreResult<ShutdownReport>; // Rumpf entfällt
    pub fn close(self) -> StoreResult<()>; // Rumpf entfällt
}

/// Rein lesende Verzeichnisprüfung für `contextra doctor` (ersetzt `repair_wal`).
pub fn inspect_store_readonly(dir: &Path, env: &StoreEnv) -> StoreResult<OpenReport>; // Rumpf entfällt

pub mod typestate {
    use super::{OpenReport, PhantomData, Profile, Store, StoreError, StoreResult};
    pub struct StateOpen;
    pub struct StateReadOnlyDegraded;
    pub struct StatePoisoned;
    pub struct StateClosed;
    pub struct TypedStore<P: Profile, S> { store: Store<P>, _state: PhantomData<S> }
    impl<P: Profile> TypedStore<P, StatePoisoned> {
        pub fn reload_cold(self) -> Result<(TypedStore<P, StateOpen>, OpenReport), (Self, StoreError)>; // Rumpf entfällt
        pub fn close(self) -> StoreResult<()>; // Rumpf entfällt
    }
}
```

#### Crate 6: `crates/contextra-testkit` (Erweiterung bestehender Bausteine — `lib.rs`-Delta)

```rust
//! Delta-Signaturen für `crates/contextra-testkit` (Tooling, `#![forbid(unsafe_code)]`).
//! Erweitert bestehende `CrashVfs`, `AckLog` und `SimClock` statt Neubau daneben.

#![forbid(unsafe_code)]

use std::ops::Bound;
use std::path::Path;

use bytes::Bytes;
use contextra_ports::{
    BlockSource, BootClock, CacheReader, CommitSink, IndexCache, IndexKind, KvCursor, KvRead,
    OpaqueOp, Vfs9, WriteLane,
};
use contextra_types::{CommitSeq, FsClass, Result};

/// Einziger gemeinsamer Referenz-Speicher für alle Ring-0/Ring-3-Tests (ersetzt 26 Test-Doubles).
pub struct MemStore { _private: () }

impl MemStore {
    #[must_use]
    pub fn new() -> Self; // Rumpf entfällt
}

impl KvRead for MemStore {
    fn seq(&self) -> CommitSeq; // Rumpf entfällt
    fn get(&self, key: &[u8]) -> Result<Option<Bytes>>; // Rumpf entfällt
    fn cursor<'a>(&'a self, start: Bound<&'a [u8]>, end: Bound<&'a [u8]>, stop: &'a (dyn Fn() -> bool + Send + Sync)) -> Result<Box<dyn KvCursor + 'a>>; // Rumpf entfällt
}

impl CommitSink for MemStore {
    fn submit_opaque(&self, lane: WriteLane, ops: &[OpaqueOp<'_>]) -> Result<Box<dyn CommitHandle>>; // Rumpf entfällt (sofort erfuellt)
}

impl IndexCache for MemStore {
    fn load(&self, kind: IndexKind, expected_fp: [u8; 16]) -> Result<Option<Box<dyn CacheReader>>>; // Rumpf entfällt
    fn store(&self, kind: IndexKind, covered_seq: CommitSeq, fp: [u8; 16], source: &mut dyn BlockSource) -> Result<()>; // Rumpf entfällt
    fn invalidate(&self, kind: IndexKind) -> Result<()>; // Rumpf entfällt
}

/// Konformanz-Suite, die sowohl `MemStore` als auch `Store<P>` bestehen müssen.
pub fn assert_kv_read_and_sink_conformance(sink: &dyn CommitSink, read: &dyn KvRead) -> Result<()>; // Rumpf entfällt

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub enum ExtendedFaultMode {
    FsyncEioCleanCache,
    TornMultiSector { sector_mask: u64 },
    EnospcQuota { max_bytes: u64 },
    StrictDirectAlignment,
}

/// Erweiterungs-Trait auf dem bestehenden `CrashVfs` (implementiert `Vfs9`).
pub trait CrashVfsFormat9Ext: Vfs9 {
    fn set_fs_class(&self, class: FsClass);
    fn arm_extended_fault(&self, path_prefix: &Path, mode: ExtendedFaultMode);
    fn sync_dir_verified(&self, dir: &Path) -> bool;
}

/// Deterministische `BootClock`-Erweiterung über dem bestehenden `SimClock`.
pub struct SimBootClock { _private: () }

impl SimBootClock {
    #[must_use]
    pub fn new(start_nanos: u64, seed: u64) -> Self; // Rumpf entfällt
    pub fn simulate_reboot(&self); // Rumpf entfällt
}

impl BootClock for SimBootClock {
    fn now(&self) -> Option<([u8; 16], u64)>; // Rumpf entfällt
}
```

#### Crate-Adapter-Delta (`engine`, `vector`, `text`, `graph`)

```rust
//! Schnittstellen-Delta der Nachbar-Crates (Ring 0 & Ring 3, `#![forbid(unsafe_code)]`).

// 1. `contextra-engine`: `record.rs` wandert aus `contextra-store` nach `contextra-engine::record`.
//    `apply/view_slot.rs` entfällt komplett; `EngineApplier` implementiert `contextra_ports::CommitApplier`:
//    impl contextra_ports::CommitApplier for EngineApplier {
//        fn apply(&self, view: &contextra_ports::DurableView<'_>) -> contextra_types::Result<()>; // Rumpf entfällt
//        fn on_generation_cutover(&self, col: CatalogColId, old_gen: GenerationId, new_gen: GenerationId, cutover_seq: CommitSeq) -> contextra_types::Result<()>; // Rumpf entfällt
//    }
// 2. `contextra-text`: `InvertedIndex` wird rein synchron (`InvertedIndex<R: contextra_ports::KvRead>` + `IndexCache`).
//    20 lokale `StorageEngine`-Mocks in `src/` & `tests/` entfallen zugunsten von `contextra_testkit::MemStore`.
// 3. `contextra-vector`: Verliert `contextra-sys` und Feature `mmap`; persistiert ausschließlich über `IndexCache`.
// 4. `contextra-graph`: `CsrGraph` liest/persistiert über `KvRead` + `IndexCache`; 3 Test-Doubles → `MemStore`.
```

---

## 7. Migrations- und Verschmelzungsplan (`D-194`)

Die Umsetzung folgt dem verbindlichen Drei-Schritt **ergänzen → umstellen → entfernen** (`D-194`), sodass `cargo test --workspace --locked` und sämtliche Architektur-Gates nach jedem einzelnen Commit grün bleiben `[BACKLOG.md]`. Format 9S wächst unter `crates/contextra-store/src/kern9/` hinter dem Feature `kern9` (Default aus; während Wellen 0–3 auf der Release-Verbotsliste).

  

1. **Sofort-Vorschritt (P0 vor Welle 0):** Lockfile-Bereinigung der zwei _yanked_ Pakete (`cargo update -p serde -p pin-project-lite` → `pin-project-lite ≥ 0.2.19`, nicht-_yanked_ `serde 1.0.x`; `cargo deny check` grün) sowie Abschluss der Format-8-Abnahme `B-539` (`AB-1`…`AB-6` inkl. `EXP-1`/`EXP-2`).
    
2. **Messvorbedingungen (hart, vor Beginn von Welle 1):** Drei Messungen müssen vorliegen, weil Welle 1 sonst auf unbewiesenen Ursachen aufbaut. (a) **`B-548`** — der `wal_bench`-Defekt (`reserve.rs` `sync_all`) ist zu beheben; solange er besteht, ist die Lücke „7,34 ms `wal_bench` vs. 2,34 ms `engine_end_to_end`" (`P03`) **kein** belegter Tokio-Hop, sondern ein offener Messwiderspruch, und der behauptete Latenzgewinn des dedizierten `ctx-commit`-Threads ist unquantifiziert. (b) **`EXP-2`** — Einzel-Commit ≤ 1,2× Roh-`fdatasync` auf R0/R1/R2 entscheidet zugleich über `pwrite + fdatasync` vs. `O_DIRECT | RWF_DSYNC` im aktiven Log. (c) **`EXP-3`** — die `O_DIRECT`-Kippregel (`M5`) muss **vor** Welle 2 entschieden sein, sonst wird `cache.rs` zweimal gebaut; die einzigen vorliegenden Zahlen (`sys_bench`: `o_direct_point_read_4k` 103 µs vs. `buffered_fadvise_point_read_4k` 1,03 µs) sind mit warmem Page-Cache erhoben und tragen die Entscheidung nicht. _Abbruchregel:_ Verfehlt `EXP-2` das Ziel auch mit dem Format-9S-Schreibpfad, ist die Commit-Latenz nicht formatbedingt → kein Neubau-Argument aus `P03`.
    
3. **Welle 0 — Fundament, Codecs & VFS-Naht (~2.920 LoC, ~24 h Messlaufzeit):** Ergänzungen in `contextra-types` (Newtypes, `DeploymentProfile::Micro`, `ContextraError::ErasureIo`), `contextra-sys` (`rustix 1.1.6`, `LockedSecret<N>`, Direct-/Atomic-I/O), `contextra-crypto` (`CMT-4`, `SubjectKeyStore`, `EpochKeyAnchor`, `DeletionProofV4` mit `ed25519-dalek 3.0.0` + `curve25519-dalek ≥ 5.1.0`, Argon2id `p = 4`), `contextra-ports` (neue synchrone Ports neben `StorageEngine`), `contextra-testkit` (`MemStore`, Konformanz-Suite, `CrashVfsFormat9Ext`, `SimBootClock`) und `kern9/{error,profile,sync,vfs,codec}.rs` inkl. Golden-Fixtures, 6 Fuzzer und `trybuild`-Tests. _Abbruchregel:_ Byte-Enumeration findet unlösbare Formatlücke → Rückfall F1.
    
4. **Welle 1 — Vertikaler Kern-Durchstich (~6.930 LoC, harter Stop-Loss 9.000 neue LoC, ~30 h Messlaufzeit):** `kern9/{log,commit,index,view,publish,recovery,store}.rs`. _Gate:_ `p6_full_*` + Multi-Sektor-Torn-Write, Loom + Shuttle (2.000 PCT) auf echtem `ViewCell`/`BudgetLedger`/`CommitQueue`, `RT-01/02/04/05/07/09/11`, Differenztest gegen `redb 5.0.1` (`10⁶` Ops), LazyFS ≥ 3.500 ACKs, `CountingAlloc` (≤ 6 Allocs/Commit, 0/Scan, **0/Punktlesen bei Cache-Treffer**). Zusätzlich drei Gates auf der neuen `PointerTable` (`INV-VIEW-2`): (i) `pt_commit_is_logarithmic` weist über `CountingAlloc` nach, dass ein Commit über `k` Schlüssel höchstens `k · (log32 n + 1)` Knoten alloziert — ein versehentlicher Voll-Clone fällt damit sofort auf; (ii) `pt_reader_sees_no_torn_view` prüft unter Loom mit 1 Schreiber + 2 Lesern, dass jede geladene Sicht intern konsistent ist; (iii) `pt_resident_bytes_matches_ledger` koppelt `bytes_resident()` an `Pool::PointerTable` (`INV-MEM-1`). _Abbruchregel:_ > 9.000 neue LoC oder Gate nach 3 Korrekturrunden rot → Rückfall F2 (`redb` für Key-Runs) bzw. F1.
    
5. **Welle 2 — Budget, FADE-Löschen & Backup (~3.120 LoC inkl. ~1.400 übernommen, ~24 h Messlaufzeit):** `kern9/{budget,cache,erase,backup}.rs` (128-B-`CachePadded` S3-FIFO + `O_DIRECT`, FADE-Löschlauf, 2 Checkpoints, 2-Stufen-`verify_erased`, `BackupSource` mit `E-9`-Sperre). _Gate:_ `RT-03` (100 % voller `ext4`-Loopback + `btrfs`-Ablehnung), `RT-06`, `RT-10`, `RT-13`, `RT-14`, Löschmatrix `c1`–`c7`, WA ≤ 3,5× (`EXP-1`).
    
6. **Welle 3 —** **`IndexCache`** **& Umstellung aller Konsumenten (~480 LoC Store + Nachbar-Crates):** `contextra-engine` übernimmt `record.rs`, streicht `ViewSlot` und stellt `EngineApplier`/`collection/*`/`erasure/kernel.rs` auf `Store<P>`/`IndexCache` um; `contextra-text` und `contextra-graph` stellen auf synchrones `KvRead` + `IndexCache` um und ersetzen alle **26 Test-Doubles** (20 `text`, 3 `graph`, 2 `testkit`, 1 `store`) durch `MemStore`; `contextra-vector` stellt auf `IndexCache` um und löst die Kante zu `contextra-sys`; `contextra`/`cli`/`mcp`/`bench`/`storebench` wechseln auf `DeploymentProfile`/`DynStore` und `inspect_store_readonly`. _Rückfallpunkt:_ Feature-Flag `kern9` bis zum Abschluss der E2E-Abnahme rückschaltbar.
    
7. **Welle 4 — Cutover, Streichung & Gate-Nachzug (netto −25.700 Prod-LoC bzw. −42.200 Zeilen inkl. Inline-Tests, ~100 h Messlaufzeit inkl. 35 h Power-Cut):** Atomare Entfernung von Format 8, `kern9`-Feature, `StorageEngine`/`FrozenViews`/`ErasureKernel`, `contextra-checkpoint`, `contextra-sys/src/mmap.rs` + `memmap2` sowie `tokio`/`tokio-util`/`ahash`/`rand`/`parking_lot`/`serde` aus `contextra-store`. Im selben Commit: Aktualisierung von `capabilities.toml`, `deny.toml` (`TRANSITION E29` streichen, `ahash`/`rand` im Store verbieten), `tools/checks/docs_consistency.py` (K8 → Format 9), `tools/checks/erasure_gates.py`, `docs/WORKSPACE_MAP.md` (`generate_workspace_map.py`) und `tests/arch/tests/arch.rs`.
    

---

## 8. Funktionsäquivalenz-Matrix

|**Heutige Fähigkeit / Symbol (`Format 8`, Quelltext `587146b38`)**|**Ersatz in Format 9S (`Option R2`)**|**Status / Risikobegründung**|
|---|---|---|
|`LsmStorage::open` / `open_with_applier`|`Store::<P>::open(dir, cfg, env, keys, applier)` / `DynStore::open_dynamic`|**1:1 ersetzt** (synchron, Profil Pflicht `INV-CFG-2`).|
|`LsmStorage::submit_commit` (`CreateCollection`, `BindFingerprint`, `SubmitBatch`, `CompactCutover`)|`Store::commit(lane, CommitBatch)` mit `BatchOp::{Put, Delete, CreateCollection, BumpGeneration, SetRetentionPin, SetRegister}`|**Vollwertig + erweitert** (4 `Lane`s, `KeyVersion`-OCC, `IdempotencyKey`).|
|`LsmStorage::pin_current` + `ViewSlot` (`engine`)|`Store::snapshot()` → `Snapshot<'_, P>` (`ViewCell<StoreView>`)|**Verbessert** (atomar, 0 Locks, 0 Retries).|
|`LsmStorage::watch_visible_seq`|`Store::seq_waiter()` → `SeqWaiter`|**1:1 ersetzt** (0 `tokio`).|
|`LsmStorage::get_tracked` / `get_at_seq_tracked`|`Snapshot::get` / `get_many_sorted` / `KvRead::get`|**Verbessert** (Zero-Copy `RecordRef`/`Bytes`, kein totes SSI).|
|`LsmStorage::scan_bytes` / `scan_prefix_bounded` / `scan_prefix_blocks`|`Snapshot::cursor` (`ScanCursor<'_>`) & `Snapshot::log_scan` (`LogScan<'_>`)|**Verbessert** (0 Allocs, keine 100k-Grenze).|
|`LsmStorage::compact_collection` / `force_flush`|`BatchOp::BumpGeneration` + automatischer `ctx-maint` (FADE + Key-Run-Merge)|**Vereinfacht** (1 Aufräumweg statt 2).|
|`LsmStorage::erasure_kernel` / `purge_*` / `mark_source_purged` / `source_record`|`Store::{plan_erase, execute_erase, verify_erased, enforce_purge_deadlines, read_gate}`|**Vollwertig + verbessert** (O(1) DEK + FADE + 5-stufiges `EraseStage`).|
|`LsmStorage::resolve_time_at` (`time_index`)|`Store::{resolve_seq_at_boottime, resolve_seq_at_wall_ms, update_wall_trust}`|**Verbessert** (`boot_epoch` + `WallTrust`, kein Voll-Neuschrieb).|
|`LsmStorage::{health, is_poisoned, is_read_only_degraded, is_closed}`|`Store::health() -> Health` + `Store::stats() -> StoreStats` + `reload_cold()`|**Verbessert** (kaltes Neuladen nach `Poisoned`).|
|`LsmStorage::{close, shutdown, wait_shutdown}`|`Store::prepare_shutdown(budget)` + besitznehmendes `Store::close(self)`|**Verbessert** (Compile-Time-Schutz gegen offene Snapshots).|
|`LsmStorage::budget_ledger` + `io_budget` + `system_pressure` + `reserve`|`Store::budget_ledger()` (`Reservation<'_>`, `AlignedPool`, `TbwTracker`, `EraseReserve`)|**Konsolidiert.**|
|`contextra-checkpoint` (`CheckpointHardlinkCloner`, `CheckpointManifest`) + `file_leases`|`impl BackupSource for Store<P>` (`begin_backup`, `BackupLease`, `verify_restore_eligible` `E-9`)|**Verschmolzen** (Hardlinks in `Regulated` verboten → sichere Checkpoint-Kopie).|
|`LsmStorage::open_with_merge_operator` / `MergeOperator`|**Bewusst gestrichen**|0 Produkt-Nutzer; bricht FADE-Simplizität/Determinismus (`D-201`). Risiko: gering.|
|`txn::TxBuffer`, `supports_ssi_tracking`, `rollback_to_tx`|**Bewusst gestrichen**|SSI war bereits inaktiv (`false`); `rollback_to_tx` lehnte `tx_id < visible_seq` ab. Ersetzt durch atomare Batches + `KeyVersion`-OCC.|
|`TenantScopedStorage` / `TenantKeyCodec`|**Bewusst gestrichen**|0 Produkt-Nutzer; `INV-TENANT-2` erzwingt 1 Mandant je Verzeichnis. Risiko: gering.|
|`repair_wal` / `WalTailPolicy::Quarantine` / `RecoveryPolicy::Adopt`|**Bewusst gestrichen** → `inspect_store_readonly` + `durable_seq`-Regel|`durable_seq` macht mehrdeutige Tails unmöglich (`D-183`); Bitrot bleibt fail-closed.|
|`set_clock` / `set_metrics_sink` / `*_for_test` / `faults()`|**Bewusst gestrichen** → einmaliges `StoreEnv`|Beseitigt nachträgliche Mutation und Test-Weichen in Produktions-APIs (`S-05`, `S-10`).|
|`mmap` / `SealedMap` / `memmap2`|**Bewusst gestrichen** → `O_DIRECT` + S3-FIFO|Beseitigt `SIGBUS` (Qdrant `#11315`) und Jetson-UMA-OOM (`D-196`).|

---

## 9. Test- und Verifikationsplan

Die Verifikationspyramide greift ausschließlich **echten Produktionscode** an und baut direkt auf den vorhandenen Bausteinen in `contextra-testkit` auf:

  

1. **Red-Team-Testsuite (****`rt01_`****…****`rt14_`****):** Jede Zeile der Absturz- und Fehler-Enumeration in §6.6 wird als roter Test vor der Implementierung geschrieben (`rt01_fsync_eio_poison_reload` bis `rt14_backup_restore_tombstone_veto`).
    
2. **Erweiterung von** **`contextra-testkit`** **(****`CrashVfs`****,** **`AckLog`****,** **`SimClock`****,** **`tests/fault_fs.rs`****):** Das bestehende `CrashVfs` (`[crash_vfs.rs]`) implementiert `Vfs9` und `CrashVfsFormat9Ext` (`StrictDirectAlignment`, `FsyncEioCleanCache`, `EnospcQuota`, `TornMultiSector { sector_mask }`), ergänzt um `SimBootClock` (Reboot + `boot_id`-Wechsel) und `MemStore` + `assert_kv_read_and_sink_conformance` (ersetzt alle 26 Doubles).
    
3. **Erschöpfende Crash-Enumeration & reale FS-/Block-Layer-Prüfung:** Byte-Offset-Vollmatrix (`p6_full_*`) über `log-*.cseg` / `idx-*.cseg` und beide `store.sb`-Slots plus alle Sektor-Teilmengen bis 8 Sektoren; **LazyFS** (`dsrhaslab/lazyfs`, ≥ 300 Zyklen, ≥ 3.500 ACKs, 0 Verluste via `AckLog::check_recovered`); **`dm-log-writes`** (`--check fua`) + `dm-flakey` (`error_writes`, `RT-01`); 1.000 physische Stromtrennungen auf R0 und R2 vor Feldfreigabe.
    
4. **Loom, Shuttle & vollständige Sanitizer:** `loom 0.7.3` (`cfg(contextra_loom)`, DPOR, 2–3 Threads) und `shuttle 0.9.10` (`cfg(contextra_shuttle)`, 2.000 PCT-Läufe, 4–8 Threads) laufen über `sync_prim` direkt auf produktivem `ViewCell<StoreView>`, `BudgetLedger`, `CommitQueue`, `PinRegistry` und `StoreGate`. ASan+LSan (`ASAN_OPTIONS=detect_stack_use_after_return=1:quarantine_size_mb=16:detect_leaks=1`, 0 RSS-Assertions), UBSan und TSan decken **alle** Targets von `store`, `engine`, `vector` und `sys` ohne Früh-Abbruch ab.
    
5. **Miri, Kani, Fuzzer, Differenz-, Mutations- und Compile-Fail-Tests:** **Miri** (Stacked + Tree Borrows) prüft `codec`, `index`, `budget`, `cache` und `view` über `InMemoryVfs` (`< 3 min`, ohne Fake-`fsync` in `-sys`). **Kani (****`0.68.0`****)** beweist Panik- und Überlauffreiheit für 6 Ziele (`SuperblockSlot::decode_checked`, `SegmentHeader`/`FrameHeader`, `RecordHeader`/`Lsn::try_new`, Superblock-Slot-Auswahl, Key-Run-Präfix-Decoder, `BudgetLedger::try_reserve`). Sechs **Cargo-Fuzz**-Targets (`fuzz_sb_decode`, `fuzz_seg_header`, `fuzz_cfr9_frame`, `fuzz_record_decode`, `fuzz_keyrun_block`, `fuzz_ckpt_decode`) laufen je ≥ 1 h. **Differenztests** vergleichen `10⁶` zufällige Operationen (fester Seed) gegen `MemStore` und `redb 5.0.1`. **`cargo-mutants`** fordert 100 % Score auf `erase.rs`/`gate.rs`/`filter.rs` und ≥ 85 % auf `codec.rs`/`recovery.rs`/`publish.rs`. **`trybuild`** prüft Compile-Fail-Fälle (absteigender Lock-Rang, `Store::close(self)` bei lebendem `Snapshot`, `EntityId::new(0)`, `DurableFileWitness`-Konstruktion); jedes neue Gate durchläuft einmal eine absichtliche Rot-Probe (`R-12`).
    

---

## 10. Messplan (`EXP-1`…`EXP-7`, `M2`…`M7` & gültige WA-Methodik)

Sämtliche Messungen unterliegen der verbindlichen Hygiene aus `B-1071` / `D-208`: kein `tmpfs` (`require_real_fsync_in`), `MemorySwapMax=0` (≥ 1 Swap-Seite = `INVALID`), `no_turbo=1`, Governor `performance`, Starttemperatur `< 75 °C`, Pause `≥ 85 °C`, Abbruch `≥ 88 °C`, `n ≥ 5` (Vergleichsläufe `n ≥ 10`), Kaltcache per `POSIX_FADV_DONTNEED`, `HdrHistogram` mit Coordinated-Omission-Korrektur sowie `cgroup v2 memory.current` + `CountingAlloc`. Die Geräte-Schreibverstärkung wird nicht mehr über `/proc/self/io write_bytes`, sondern über `/sys/block/*/stat` (`sectors_written`) gemessen und gegen cgroup v2 `io.stat` (`wbytes`), `nvme smart-log` und `mmc extcsd read` (`DEVICE_LIFE_TIME_EST_TYP_A/B`, JEDEC JESD84-B51) gegengeprüft:

  

$$\text{WA}_{\text{Gerät}} = \frac{\Delta \text{sectors\_written}_{/\text{sys/block/*/stat}} \cdot 512}{\sum \text{logical\_payload\_bytes}}$$

Die IDs wahren volle Konsistenz mit `D-207 §5.2` (`M1`–`M7`) und `D-208 §6.1` (`EXP-1`–`EXP-7`) ohne Nummern-Kollision:

  

|**ID (`D-208` / `D-207`)**|**Hardware**|**Aufbau & Last**|**Numerisches Abnahmekriterium & Folge**|
|---|---|---|---|
|**`EXP-1`** **(****`M1`****)**|R0 (eMMC), R1 (NVMe), R2 (Jetson Orin)|100k × 3 KiB & 100k × 200 B (20 % Overwrite), `grp = 1` vs. `16`; 4-KiB-Prezero vs. `FALLOC_FL_WRITE_ZEROES` (Linux ≥ 6.17) vs. `fallocate(0)`|Format 9S: Geräte-WA `≤ 3,5×` (`Edge`/`Standard`), `≤ 4,0×` (`Micro`) bei Dokumentlast. Kipp: Prezero > 40 % Bytes & `fallocate` ≤ 1,5× langsamer → Prezero auf R0/R2 aus.|
|**`EXP-2`** **(****`M1`****/****`M5`****)**|R0, R1, R2|1.000 stationäre Commits (`lsm_commit_probe_bench`), `pwrite + fdatasync` vs. `O_DIRECT \| pwritev2(RWF_DSYNC)`, Solo vs. 16 Schreiber|Einzel-Commit `≤ 1,2×` Roh-`fdatasync` (Gerät + `≤ 0,25 ms` NVMe / `≤ 0,5 ms` eMMC), `p99/p50 ≤ 3`, `≤ 6` Allocs (`CountingAlloc`).|
|**`EXP-3`** **(****`M5`****)**|R0 (eMMC), R2 (Orin + CUDA-Last)|5.000 Kalt-Batches à 30 × 4-KiB-Reads (QD1/QD4) nach `fadvise(DONTNEED)` + 10 MB/s Schreiblast; `O_DIRECT`+S3-FIFO vs. `pread`+`RWF_DONTCACHE`|Warm-Punktlesen `≤ 0,8 µs` (`Standard`) / `≤ 1,5 µs` (`Edge`) / `≤ 3 µs` (`Micro`); `memory.stat file <= 2·Seg + 16 MiB`. Kipp: `O_DIRECT` p99 > 1,3× auf NVMe & eMMC → `BufferedNoCache`.|
|**`M2`** **(+** **`EXP-5`****)**|R1, R2|LazyFS (≥ 300 Zyklen, ≥ 3.500 ACKs) + `dm-log-writes` (`--check fua`) + `CreateCollection`-Prefix-Matrix|**0** verlorene/halbe Commits; 0 geöffnete Inkonsistenzen.|
|**`M3`** **(+** **`EXP-S1`****)**|R0, R1, R2|`redb_comparative_bench` (Swap = 0): 500/10k Scan, Random-Read, Mixed, 1M Recovery; plus AES-GCM-SIV-CPU-Anteil auf R0 ohne AES-CE (`EXP-S1`)|Scan nur Schlüssel `≤ 1,0× redb` (`≤ 80 µs`, 0 Allocs); Punktlesen `≤ 1,1× redb`; Krypto-CPU auf R0 ohne AES-CE `≤ 5 %` (sonst `cipher_id = 2` XChaCha20).|
|**`M4`** **/** **`M6`** **/** **`M7`**|R1, R2|`r1_measure` (Clean & 10k-WAL-Rest, Kaltcache), `scale_100k` (100k × 384 d, 100 Erases @30k), `glibc` vs. `MALLOC_ARENA_MAX=2` vs. `mimalloc` (CLI-only)|Clean Open Kern `≤ 15 ms` / Produkt `≤ 50 ms` (`Edge`/`Standard`), `≤ 300 ms` (`Micro`); Crash-Open (10k) `≤ 500 ms`; RSS @100k×384 d `≤ 220 MiB` Ziel (`≤ 250 MiB` Gate); 100 Erases @30k `≤ 5 s`; `mimalloc` nur im CLI bei ≥ 20 % RSS-Gewinn.|
|**`EXP-7`**|R0, R2 (`PREEMPT_RT`)|1 h `cyclictest` + `rtla timerlat` auf isoliertem RT-Kern unter `scale-100k` + 200 Hz `try_observe` + 50 QPS L1|`try_observe` p99,9 `≤ 50 µs` (R1/R2) / `≤ 100 µs` (R0), 0 Allocs; RT-Max-Jitter `≤ 150 µs` (R2) / `≤ 250 µs` (R0).|

_(Hinweis:_ _`EXP-4`_ _[SQ8-SIMD-Roofline] und_ _`EXP-6`_ _[DE-Hybrid-Retrieval-Eval] aus_ _`D-208 §6.1`_ _laufen unabhängig in_ _`contextra-simd`__/__`-engine`__.)_

  

---

## 11. Widerspruchsprotokoll, Risiken und offene Punkte

### 11.1 Widerspruchsprotokoll (Abweichungen von `SPEC v10.1`, `D-207`, `D-208`)

|**Nr.**|**Normative Vorgabe**|**Abweichung in Format 9S**|**Evidenz & Begründung**|**Kippbedingung**|
|---|---|---|---|---|
|**W-01**|`SPEC §3.1` / `capabilities.toml`: separates Crate `contextra-checkpoint`|Verschmelzung in `contextra-store::backup` (`BackupSource`), Streichung von `contextra-checkpoint`|Fan-in = 0 im Workspace, `HardlinkCloner` in `Regulated` verboten, beseitigt 1 `tokio`-Kante und koppelt `E-9` direkt an den Superblock.|Bedarf ein fremdes Crate Backups ohne `contextra-store` → `BackupSource` bleibt Port in `contextra-ports`.|
|**W-02**|`D-207 §3.5`: `RankedMutex` auf `parking_lot`|`RankedMutex` auf `std::sync::Mutex` (Linux 5-B-Futex seit Rust 1.62)|Entfernt `parking_lot` aus `-store` und erlaubt 1:1-Loom-/Shuttle-Instrumentierung ohne Wrapper-Divergenz.|Zeigt Profiling > 1 % Lock-Overhead auf den 4 Kern-Locks → `parking_lot` selektiv zurück.|
|**W-03**|`D-207 §3.7.2`: `snapshot()` klont `Arc<StoreView>` unter Rang 30 (`VIEW`)|Lock-freies `ViewCell<StoreView>` (`arc-swap 1.9.5` in Prod, `sync_prim::RwLock` unter Loom/Shuttle)|Eliminiert Reader-Contention im Lesepfad vollständig bei voller Loom-/Shuttle-Prüfbarkeit.|Ungepatchtes Advisory in `arc-swap` → trivialer Rückfall auf `RwLock` (Rang 30) in 1 Typ `ViewCell`.|
|**W-04**|`D-207 §3.6.5`: `KeyRunEntry` ohne `key_version`|`KeyRunEntry` ergänzt um `key_version: u64`, `RecordKind` um `7/8/9`, `RecordFlags` um Bit 1 `RETENTION_PINNED`|Ohne `key_version` im Index ist `ExpectedVersion::Exactly` auf opaken Values nicht ohne Log-Read prüfbar.|Messbarer Key-Run-Overhead > 5 % → `u48`-Packung in `RecordHeader[58..64]` evaluieren.|
|**W-05**|`D-207 §1.4` (16.600 LoC) / `§6.1` (Stop-Loss 9.000 LoC)|Zielkorridor **12.200–14.800 Prod-LoC** (13.450 Mitte); Stop-Loss 9.000 neue LoC gilt präzisiert für den vertikalen Kern-Durchstich **Welle 1 allein** (~6.930 LoC)|Nachrechnung inkl. voller Funktionsparität gegen `fjall+lsm-tree` (~19,7K SLoC).|Überschreitet Welle 1 allein 9.000 neue LoC → sofortiger Stopp und Rückfall F2/F1.|
|**W-06**|`D-207 §3.6.4`: `X`-Seed aus `store_id ‖ seg_id ‖ off`|`X`-Seed **adressunabhängig** nur aus `store_id` (§6.5, `D-209`; ein Segmentbezug würde die FADE-Umlagerung in ein neues Segment brechen)|Nur so kann der Aufrufer-Thread `X` beim Kodieren vorab berechnen (den Offset vergibt erst `ctx-commit`) und die FADE-Umlagerung `X` unverändert übertragen statt je Record neu zu rechnen. Der Schutz gegen Fehladressierung innerhalb eines Segments bleibt über `K` (bindet `off`) und `M_rec` erhalten.|`M2` (`dm-log-writes`) weist eine Fehladressierungsklasse nach, die weder `K` noch `M_rec` fängt → `off` zurück in den Seed, `X` dann im Commit-Thread.|
|**W-07**|`D-207 §3.6.2`: `K` über `frame[0..64+n]`|`K` über `frame[0..64] ‖ X_1 ‖ … ‖ X_r` (§6.5)|Der Ein-Schreiber `ctx-commit` ist die Durchsatzdecke; ein BLAKE3-Vollscan über alle Nutzbytes (~1 GB/s Einzelkern) kostet dort mehr als das Gerät (NVMe ~500 MB/s). Aufwand je Frame sinkt von `O(n)` auf `O(64 + 8·r)`; Reihenfolge, Vollständigkeit und Adressbindung bleiben, den Rumpfschutz leisten AEAD-Tag + `CMT-4` (verschlüsselt) bzw. `X` (unverschlüsselt, nur Korruptionsschutz wie bisher).|`EXP-2` zeigt, dass die Kette nicht limitiert (< 2 % Anteil) **und** ein Prüfbedarf für Rumpfbytes in unverschlüsselten Stores entsteht → zurück auf Vollscan.|
|**W-08**|— (**keine** Abweichung: `D-207 §3.2` Z. 387 sieht `CommitSink` bereits als `commit(lane, batch) -> CommitTicket` vor)|**Rückkehr zu `D-207`:** Pflichtmethode ist das nicht-blockierende `submit_opaque -> Box<dyn CommitHandle>`; `commit_opaque_blocking` bleibt nur als Standard-Impl für Verwaltungs-/CLI-Pfade (§6.1)|Zwei widersprüchliche Verträge für dieselbe Maschine wären sonst entstanden: `Store::commit` nicht-blockierend, der Port blockierend bis Dauerhaftigkeit. Ring-3-Indizes müssten dann auf dem `ComputePool` auf `fdatasync` warten — genau der Stau, den der 0-Lock-Lesepfad vermeidet (`P14`, `INV-ASYNC-1`). `D-209`|Ein Konsument braucht nachweislich nur die blockierende Form → `submit_opaque` bleibt dennoch Pflicht, die Hülle ist trivial.|

### 11.2 Risikoliste mit Eintrittsindikatoren

Fünf operative Risiken erfordern laufende Telemetrie-Überwachung. Bei **lügender Speicher-Firmware ohne PLP** (`fsync < 20 µs` im `contextra doctor` oder Verlust im Stromtrennungs-Test) greift eine Hardware-Whitelist für R0/R2 plus `barrier=1,data=ordered`-Gate. Bei **200-B-Telemetrie-WA auf eMMC** (`TbwTracker` meldet `WA > 4×` im `Micro`-Profil) greifen zwingendes P0-Coalescing, `LatestValue`-Register und ggf. Deaktivierung des Software-Prezero nach `EXP-1`. Bei **eMMC-****`O_DIRECT`****-Tail-Latenzen** (`EXP-3` p99 > 1,3× `pread`) schaltet der Lesepfad auf `BufferedNoCache` (`RWF_DONTCACHE`) um und verzichtet im `Micro`/L1-Pfad auf `f32`-Disk-Rerank. Bei **Neubau-Verzug** (Welle 1 > 8.000 LoC oder Gate nach 2 Runden rot) stoppt der Welle-1-Stop-Loss bei 9.000 LoC / 3 Runden und aktiviert Rückfall F1/F2. Schließlich hält bei **langsamem Index-Rebuild** (`M7` > 30 s bei 100k Chunks auf R2) der Store die vorletzte `Kind 4`-Textindex-Generation bis zum übernächsten Checkpoint vor (`D-207` E1-Kippbedingung).

  

### 11.3 Explizite „Ungeprüft“-Liste

Mangels Zielhardware-Zugriff oder fehlender Rohdaten bleiben folgende Punkte ausdrücklich **ungeprüft** und werden erst durch die genannten Experimente bzw. Audits entschieden:

  

1. Reale Geräte-WA von Format 8 und Format 9S auf **R0 (Cortex-A eMMC)** und **R2 (Jetson Orin NVMe)** → entscheidet `EXP-1` / `EXP-2`.
    
2. `O_DIRECT` vs. `pread + RWF_DONTCACHE` unter realer CUDA-/VLM-Speicherkonkurrenz auf Jetson Orin/Thor → entscheidet `EXP-3` (`M5`).
    
3. Verfügbarkeit von `FALLOC_FL_WRITE_ZEROES` (Linux ≥ 6.17) auf Zielhardware-Kernels (JetPack nutzt teils L4T-Kernel 6.8 → dort greift automatisch 4-KiB-Software-Prezero).
    
4. 100.000 × 384 d Vollausbau-RSS und 100-Erase-Laufzeit auf Zielhardware → entscheidet `M4`/`M6`/`AB-4`/`AB-6`.
    
5. `PREEMPT_RT`-Jitter unter `scale-100k`-Last → entscheidet `EXP-7`.
    
6. Exakte `cargo-geiger`-Zählung transitiver `unsafe`-Blöcke in `rustix 1.1.6` und `arc-swap 1.9.5` sowie der genauen nicht-_yanked_ `serde 1.0.x`-Patchversion (nach Lockfile-Update lokal im Workspace auszuführen).
    
7. Tier-2-Plattformen Windows `x86_64` und macOS `aarch64` (außerhalb der 1.0-Gates, `B-33`).
    
8. **Konstantenwahl der `PointerTable`:** Fanout 32 und die 48-B-`PointerEntry` ergeben mit dem 16-B-Hash rechnerisch 64 B je Schlüssel netto (≈ 7,9 MiB bei 100k, ≈ 79 MiB bei 1 Mio. Schlüsseln inkl. ~30 % Knoten-Overhead) und damit die Flush-Schwellen in `ProfileLimits::pointer_table_bytes`. Weder Fanout noch Schwelle sind gemessen; `M3` entscheidet über beide sowie darüber, ob `KeyRunSet::lookup` ohne Bloom-Filter die Sondierungskosten (bis zu 10 Blöcke) trägt (`D-207` E5).
    
9. **Wirksamkeit der `X`-/`K`-Entlastung (`W-06`/`W-07`):** Dass der `ctx-commit`-Thread ohne Durchlauf über die Nutzbytes tatsächlich die Durchsatzdecke verschiebt, ist nicht gemessen; der Anteil der Prüfsummen an der Commit-Latenz ist in `EXP-2` als eigene Messgröße zu führen (Hypothese `[H]`: BLAKE3-Vollscan ~1 GB/s Einzelkern gegen NVMe-Schreibpfad ~500 MB/s).
    
10. **Lockfile-Befunde:** Die beiden _yanked_-Meldungen (`serde 1.0.229` samt `serde_core`/`serde_derive`, `pin-project-lite 0.2.17`) stammen aus der Lockfile-Auswertung vor der Anker-Revision und wurden bei der Anker-Revision **nicht** erneut gegen `Cargo.lock` am HEAD geprüft; verbindlich ist der Lauf `cargo deny check` aus dem Sofort-Vorschritt (§7 Punkt 1).
    

---

## 12. Quellenverzeichnis

Dieses Quellenverzeichnis umfasst **96 einzeln belegte Quellen**: 7 interne Contextra-Quellen, 26 offizielle Dokumentationen/Normen/RustSec-Advisories, 28 Repositories/Crates und 35 wissenschaftliche Veröffentlichungen (Stand externer Registerprüfungen: **2026-12-18**). Sekundäre Hinweise aus früheren Recherchen und aus den Issue-Trackern (`fjall`, `redb`, `sled`), die nicht direkt im Volltext geöffnet werden konnten, sind ausdrücklich als `[R]` gekennzeichnet.

### 12.1 Interne Contextra-Quellen (7 Quellen, Commit `587146b38`)

|**Nr.**|**Titel / Pfad**|**Stand / Version**|**Evidenzklasse**|**Relevanz**|
|---|---|---|---|---|
|1|`CLAUDE.md`, `docs/SPEC.md` (v10.1), `capabilities.toml`, `Cargo.toml`, `deny.toml`, `clippy.toml`, `BACKLOG.md`, `GLOSSAR.md`|`587146b38`|Spezifikation / Vertrag|§1–§11|
|2|`docs/PROBLEM_DOSSIER.md` (P01–P20) & `docs/BENCHMARK_SPEZIFIKATION_2026-12-17.md`|`f9e595156` / `587146b38`|Messung / Befund|§1, §2, §10|
|3|`docs/entscheidungen/D-207-store-kern.md`|Rev. 22|Entscheidung|§1–§11|
|4|`docs/entscheidungen/D-208-wurzelkorrektur-und-implementierungsspezifikation.md` & `D-180`…`D-206`|Rev. 3 (`6a0c70380`)|Entscheidung|§1, §2, §4, §10|
|5|Frühere Recherche-Berichte (inkl. AEGIS-KV, Bewertungsvorspann)|Rang 7 (informativ)|These (`[R]`)|§2, §3.2|
|6|Signaturen & Quelltext `store`, `ports`, `types`, `checkpoint`, `sys`, `crypto`|`587146b38`|Code (`[V]`)|§1–§9|
|7|Konsumenten (`engine`, `contextra`, `text`, `vector`, `testkit`), Kopplungsanalyse|`587146b38`|Code|§1, §2.4, §6–§9|

### 12.2 Offizielle Dokumentationen, Normen & RustSec-Advisories (26 Quellen)

|**Nr.**|**Titel**|**URL / ID / DOI**|**Version / Datum**|**Lizenz / Typ**|**Evidenzklasse**|**Relevanz**|
|---|---|---|---|---|---|---|
|8|Announcing Rust 1.89.0 (`File::lock`, `mismatched_lifetime_syntaxes`, `const` `_`, AVX-512)|`https://blog.rust-lang.org/2025/08/07/Rust-1.89.0/`|1.89.0 (2025-08-07)|MIT / Apache-2.0|Spezifikation|§2.4, §6|
|9|`std::sync::Condvar` Rust Stdlib Docs|`https://doc.rust-lang.org/std/sync/struct.Condvar.html`|1.89.0|MIT / Apache-2.0|Spezifikation|§6.7|
|10|Linux `fallocate(2)` (`mode=0`, `PUNCH_HOLE`, `ZERO_RANGE`, `FALLOC_FL_WRITE_ZEROES` 6.17)|`https://man7.org/linux/man-pages/man2/fallocate.2.html`|man-pages 6.x|Linux man-pages|Spezifikation|§6.8|
|11|Linux `io_uring_enter2(2)` Man-Page|`https://man7.org/linux/man-pages/man2/io_uring_enter2.2.html`|Linux 6.16|Linux man-pages|Spezifikation|§4.3|
|12|Linux Kernel Docs: ext4 Atomic Block Writes (`RWF_ATOMIC`, `statx`)|`https://docs.kernel.org/filesystems/ext4/atomic_writes.html`|Linux ≥ 6.13|GPL-2.0 (Docs)|Spezifikation|§2.4, §6.5|
|13|Linux Kernel Docs: ext4 Administration Guide (`data=ordered`, `data=journal`)|`https://docs.kernel.org/admin-guide/ext4.html`|2026|GPL-2.0 (Docs)|Spezifikation|§6.8, §10|
|14|Linux Kernel Docs: Device Mapper `dm-log-writes`|`https://docs.kernel.org/admin-guide/device-mapper/log-writes.html`|2026|GPL-2.0 (Docs)|Spezifikation|§9, §10|
|15|LWN.net: `RWF_ATOMIC` (`1009298`) & `FALLOC_FL_WRITE_ZEROES` (`1031713`)|`https://lwn.net/Articles/1009298/` · `https://lwn.net/Articles/1031713/`|2025–2026|Fachbericht|Fachquelle|§6.8|
|16|`RWF_DONTCACHE` (Uncached Buffered I/O, Linux 6.14)|`https://www.category.xyz/blogs/rwf-dontcache-for-block-devices`|Linux ≥ 6.14|Fachbericht|Messung / Praxis|§6.8|
|17|CVE-2026-146134 (`RWF_ATOMIC` XFS reflink + `O_APPEND` Fix)|`https://radar.cloudflare.com/zero-wire/cves/CVE-2026-146134`|2026-12-16|CVE-Record|Spezifikation|§2.4|
|18|JEDEC JESD84-B51 eMMC 5.1 `EXT_CSD` (`DEVICE_LIFE_TIME_EST_TYP_A/B`, `PRE_EOL_INFO`)|`https://www.suntecele.com/article/emmc-device-lifetime-health-temperature-grade-kioxia-micron`|eMMC 5.1|Standard-Ref.|Spezifikation|§10|
|19|Linux `/sys/block/*/stat` & cgroup v2 `io.stat`|`https://oneuptime.com/blog/post/2026-01-15-setup-cgroups-v2-resource-control-ubuntu/view`|2026-01-15|Doku|Spezifikation|§10|
|20|NIST SP 800-88 Rev. 2: _Guidelines for Media Sanitization_|`https://csrc.nist.gov/pubs/sp/800/88/r2/final` · DOI `10.6028/NIST.SP.800-88r2`|Sept. 2025|NIST|Norm|§2.4, §6.10|
|21|IETF RFC 8452 (_AES-GCM-SIV_) & NIST SP 800-38D|`https://www.rfc-editor.org/info/rfc8452/` · DOI `10.6028/NIST.SP.800-38D`|2019 / 2007|IETF / NIST|Norm|§6.5|
|22|IETF CFRG `draft-irtf-cfrg-aead-properties-07` (Key Commitment CMT-1/CMT-4)|`https://datatracker.ietf.org/doc/draft-irtf-cfrg-aead-properties/07/`|2025–2026|IETF Draft|Spezifikation|§6.5|
|23|EU Cyber Resilience Act VO (EU) 2024/2847 & Commission Guidance `C/2026/6013`|`https://eur-lex.europa.eu/legal-content/EN/TXT/HTML/?uri=OJ:C_202606013`|2024 / 2026-11-17|EU-Recht|Norm|§3.2|
|24|EDPB Opinion 28/2024 & Guidelines 02/2025 (DSGVO Art. 17)|Ref. in `https://www.mdpi.com/2073-431x/15/10/716`|2024–2026|Regulatorik|Leitlinie|§3.2, §6.10|
|25|SQLite FTS5 Documentation (`secure-delete` vs. `contentless-delete`)|`https://sqlite.org/fts5.html`|2026|Public Domain|Spezifikation|§4.1|
|26|NVIDIA CUDA 13.0 for Jetson Thor & Unified-Memory-Berichte|`https://developer.nvidia.com/blog/whats-new-in-cuda-toolkit-13-0-for-jetson-thor-unified-arm-ecosystem-and-more/` · `https://forums.developer.nvidia.com/t/running-ltx-2-19b-on-a-jetson-thor-open-source-pipeline-with-full-memory-lifecycle-management/360141`|2025–2026|Hersteller / Praxis|Praxisbericht|§3.2, §6.8|
|27|RustSec `RUSTSEC-2026-0007` (`bytes`)|`https://rustsec.org/advisories/RUSTSEC-2026-0007.html`|2026-02-03|CC0-1.0|Advisory|§2.4, §6.4|
|28|RustSec `RUSTSEC-2026-0274` (`rtrb`)|`https://rustsec.org/advisories/RUSTSEC-2026-0274.html`|2026-09-01|CC0-1.0|Advisory|§2.4, §6.4|
|29|RustSec `RUSTSEC-2026-0384` & `0386` (`tokio`)|`https://rustsec.org/advisories/RUSTSEC-2026-0384` · `...0386.html`|2026-10-22/23|CC0-1.0|Advisory|§2.4, §6.4|
|30|RustSec `RUSTSEC-2026-0486` (`rustix`)|`https://rustsec.org/advisories/RUSTSEC-2026-0486.html`|2026-11-11|CC0-1.0|Advisory|§2.4, §6.4|
|31|RustSec `RUSTSEC-2026-0620` (`curve25519-dalek`)|`https://rustsec.org/advisories/RUSTSEC-2026-0620.html`|2026-11-29|CC0-1.0|Advisory|§2.4, §6.4|
|32|RustSec `RUSTSEC-2023-0096` (`aes-gcm`), `2021-0115` (`zeroize_derive`), `2026-0649/0650/0659` (`serde_json`)|`https://rustsec.org/advisories/RUSTSEC-2023-0096.html` · `...2026-0649` · `...0650` · `...0659`|2021–2026-12|CC0-1.0 / CC-BY-4.0|Advisory|§2.4, §6.4|
|33|Yank-Nachweise `serde 1.0.229` & `pin-project-lite 0.2.17`|`https://github.com/tauri-apps/tauri/releases` · `https://rustoffrails.org/changelog`|2026-12-04/13|Release-Logs|Verifiziert|§1, §2.3, §6.4|

### 12.3 Ausgewertete Repositories & Crates (28 Quellen)

|**Nr.**|**Repository / Crate**|**URL**|**Version / Stand**|**Lizenz**|**Evidenzklasse**|**Relevanz**|
|---|---|---|---|---|---|---|
|34|`fjall-rs/fjall`|`https://github.com/fjall-rs/fjall` · `https://crates.io/crates/fjall`|3.1.0 (MSRV 1.90)|MIT / Apache-2.0|Code / Docs|§3.1, §4.1|
|35|`fjall-rs/lsm-tree` & `value-log`|`https://github.com/fjall-rs/lsm-tree` · `https://github.com/fjall-rs/value-log`|2025–2026 (12K SLoC)|MIT / Apache-2.0|Code / Docs|§3.1, §4.1|
|36|`cberner/redb`|`https://github.com/cberner/redb` · `https://docs.rs/crate/redb/latest`|5.0.1 (2026-12-02)|MIT / Apache-2.0|Code / Docs|§3.1, §4.1, §9|
|37|`slatedb/slatedb` (`db_state.rs`)|`https://github.com/slatedb/slatedb/blob/main/slatedb/src/db_state.rs`|main (2026)|Apache-2.0|Code|§3.1, §6.7|
|38|`meilisearch/heed`|`https://github.com/meilisearch/heed`|2026|MIT + OpenLDAP|Code / Docs|§3.1, §4.1|
|39|`spacejam/sled` & `komora-io/marble`|`https://github.com/spacejam/sled` · `https://github.com/komora-io/concurrent-map`|2025–2026|MIT / Apache-2.0|Code / Docs|§3.1|
|40|`khonsulabs/okaywal`|`https://github.com/khonsulabs/okaywal`|main|MIT / Apache-2.0|Code / Docs|§3.1|
|41|`tursodatabase/turso` (`limbo`)|`https://github.com/tursodatabase/turso`|2026|MIT|Code / Issues|§3.1|
|42|`facebook/rocksdb` (`options.h`)|`https://github.com/facebook/rocksdb/blob/main/include/rocksdb/options.h`|main|GPLv2 / Apache-2.0|Code|§3.1|
|43|`tikv/titan`|`https://github.com/tikv/titan/issues`|2024–2026|Apache-2.0|Issues|§3.1|
|44|`dgraph-io/badger` (`levels.go`)|`https://github.com/dgraph-io/badger/blob/main/levels.go`|v4 (2025–2026)|Apache-2.0|Code|§3.1, §6.10|
|45|`quickwit-oss/tantivy`|`https://github.com/quickwit-oss/tantivy` · `https://docs.rs/crate/tantivy/latest`|0.27.0 (2026-10-17)|MIT|Code / Issues|§2.4, §3.1|
|46|`qdrant/qdrant` (`gridstore` `#11315`)|`https://github.com/qdrant/qdrant/issues/11315`|v1.20.0 (2026)|Apache-2.0|Bug-Beleg|§3.1, §6.8|
|47|`lancedb/lancedb` & `lance-format/lance`|`https://github.com/lancedb/lancedb` · `https://github.com/lance-format/lance/discussions/3996`|2025–2026|Apache-2.0|Design-Docs|§3.1|
|48|`unum-cloud/usearch`|`https://github.com/unum-cloud/usearch`|2026|Apache-2.0|Docs|§3.1|
|49|`asg017/sqlite-vec`|`https://github.com/asg017/sqlite-vec`|v0.1.9 / 0.1.10-a4|MIT / Apache-2.0|Code / Releases|§3.1|
|50|`tigerbeetle/tigerbeetle` (`superblock.zig`)|`https://github.com/tigerbeetle/tigerbeetle/blob/main/src/vsr/superblock.zig`|main (2026)|Apache-2.0|Code|§2.4, §3.1|
|51|`apple/foundationdb`|`https://github.com/apple/FoundationDB`|main|Apache-2.0|Code / Docs|§3.1, §9|
|52|`dsrhaslab/lazyfs`|`https://github.com/dsrhaslab/lazyfs`|main|Apache-2.0|Docs|§3.1, §9|
|53|`tokio-rs/loom`|`https://github.com/tokio-rs/loom` · `https://docs.rs/loom/latest/loom/sync/struct.Condvar.html`|0.7.3 (2026-11-08)|MIT|Code / Docs|§2.4, §6.7, §9|
|54|`awslabs/shuttle`|`https://github.com/awslabs/shuttle`|0.9.10 / 0.9.11|Apache-2.0|Code / Releases|§3.1, §6.7, §9|
|55|`model-checking/kani` & `verus-lang/verus`|`https://github.com/model-checking/kani` · `https://github.com/verus-lang/verus`|Kani 0.68.0|MIT / Apache-2.0|Code / Docs|§3.1, §9|
|56|`vorner/arc-swap` & `jonhoo/left-right`|`https://github.com/vorner/arc-swap/blob/master/src/strategy/hybrid.rs` · `https://github.com/jonhoo/left-right`|1.9.5 / 0.11.8|MIT / Apache-2.0|Code / Docs|§2.4, §4.3, §6.7|
|57|`bytecodealliance/rustix`|`https://docs.rs/crate/rustix/latest`|1.1.6 (2026-10-27)|Apache-2.0 (LLVM) / MIT|Code / Docs|§4.3, §6.4|
|58|`arthurprs/quick-cache` & `moka-rs/moka`|`https://docs.rs/crate/quick_cache/latest` · `https://github.com/moka-rs/moka`|0.7.0 / 0.12.16|MIT / Apache-2.0|Docs / Issues|§3.1, §4.3|
|59|`shepmaster/twox-hash` & `BLAKE3` & `crc32fast`|`https://github.com/shepmaster/twox-hash` · `docs.rs` (`blake3`, `crc32fast`)|2.1.5 / 1.8.7 / 1.5.6|MIT / CC0 / Apache-2.0|Docs / Changelogs|§4.3, §6.4|
|60|`bytes`, `ed25519-dalek`, `crossbeam-epoch`, `rtrb`, `io-uring`, `nix`, `lru`|`docs.rs` / `crates.io`|1.12.2 / 3.0.0 / 0.9.21 / 0.4.1 / 0.7.15 / 0.31.3 / 0.19.0|MIT / Apache-2.0 / BSD-3|Docs / Changelogs|§2.4, §4.3, §6.4|
|61|`ros-tooling/rosbag2_storage_mcap`, `tokio-rs/turmoil`, `madsim`|`https://github.com/ros-tooling/rosbag2_storage_mcap` · `https://github.com/tokio-rs/turmoil`|2026|Apache-2.0 / MIT|Docs|§3.1|

### 12.4 Wissenschaftliche Veröffentlichungen (35 Quellen)

|**Nr.**|**Autoren, Titel & Venue**|**URL / arXiv-ID / DOI**|**Jahr**|**Evidenzklasse**|**Relevanz**|
|---|---|---|---|---|---|
|62|Lu et al., _WiscKey: Separating Keys from Values in SSD-Conscious Storage_, USENIX FAST|`https://www.researchgate.net/publication/314271189_WiscKey_Separating_Keys_from_Values_in_SSD-Conscious_Storage`|2016|Messung|§3.2, §5|
|63|Chan et al., _HashKV: Enabling Efficient Updates in KV Storage via Hashing_, USENIX ATC|Ref. in|2018|Messung|§3.2|
|64|Sheehy & Smith, _Bitcask: A Log-Structured Hash Table for Fast Key/Value Data_|Ref. in|2010|Spezifikation|§3.2, §4.1|
|65|Dayan, Athanassoulis, Idreos, _Monkey: Optimal Navigable Key-Value Store_, ACM SIGMOD|Ref. in `arXiv:2409.15130`|2017|Messung|§3.2|
|66|Dayan & Idreos, _Dostoevsky: Better Space-Time Trade-Offs for LSM-Tree Based Key-Value Stores_, ACM SIGMOD|Ref. in `arXiv:2409.15130`|2018|Messung|§3.2|
|67|Sarkar et al., _Lethe: A Tunable Delete-Aware LSM Engine_, ACM SIGMOD|`arXiv:2006.04777`|2020|Messung|§3.2, §6.10|
|68|Balmau et al., _SILK: Preventing Latency Spikes in Log-Structured Merge Key-Value Stores_, USENIX ATC|Ref. in `arXiv:2507.09642`|2019|Messung|§3.2, §6.9|
|69|Crotty, Leis, Pavlo, _Are You Sure You Want to Use MMAP in Your DBMS?_, CIDR|`https://db.cs.cmu.edu/mmap-cidr2022/`|2022|Messung|§3.2, §6.8|
|70|Leis et al., _LeanStore: In-Memory Data Management Beyond Main Memory_, IEEE ICDE|`https://db.in.tum.de/~leis/papers/leanstore.pdf`|2018|Messung|§3.2, §6.8|
|71|Neumann & Freitag, _Umbra: A Disk-Based System with In-Memory Performance_, CIDR|`https://db.in.tum.de/~freitag/papers/p29-neumann-cidr20.pdf`|2020|Messung|§3.2|
|72|Haubenschild et al., _Rethinking Logging, Checkpoints, and Recovery for High-Performance Storage Engines_, ACM SIGMOD|Ref. in|2020|Messung|§3.2|
|73|Yang et al., _FIFO Queues are All You Need for Cache Eviction_ (S3-FIFO), ACM SOSP|`https://www.cs.cmu.edu/~rvinayak/papers/s3-fifo-sosp-2023-fifo-queues-are-all-you-need-for-cache-eviction.pdf`|2023|Messung|§3.2, §4.3|
|74|Zhang et al., _SIEVE is Simpler than LRU_, USENIX NSDI|`https://www.usenix.org/publications/loginonline/sieve-cache-eviction-can-be-simple-effective-and-scalable`|2024|Messung|§3.2|
|75|Pillai et al., _All File Systems Are Not Created Equal_ (ALICE), USENIX OSDI|Ref. in|2014|Messung|§2.4, §3.2|
|76|Mohan et al., _CrashMonkey_, USENIX OSDI|Ref. in|2018|Messung|§3.2, §9|
|77|Rebello et al., _Can Applications Recover from fsync Failures?_, USENIX ATC / ACM TOS|Ref. in (+ PostgreSQL `9ccdd7f6`)|2020/21|Messung|§3.2, §6.6|
|78|Jeon et al., _Atomic Write Unit Power Fail (AWUPF)_ Study, USENIX FAST; ergänzend Zheng et al., _SSD Power Faults_, ACM TOCS (`[R]`, nicht im Volltext geöffnet)|`https://www.usenix.org/system/files/fast25-jeon.pdf` · `https://www.ece.iastate.edu/~mai/docs/papers/2016TOCS-SSDFault.pdf`|2025|Messung|§2.4, §3.2|
|79|Wei et al., _Reliably Erasing Data from Flash-Based Solid State Drives_, USENIX FAST|Ref. in|2011|Messung|§2.4, §6.10|
|80|Reardon, Basin, Capkun, _SoK: Secure Data Deletion_, IEEE S&P|Ref. in|2013|Systematik|§2.4, §6.10|
|81|_RedFlash_: Compromising Existing Secure Deletion Schemes Using Duplicates on Flash|`https://snp.cs.mtu.edu/publications/publications/redflash.pdf`|2018|Messung|§2.4|
|82|Len, Grubbs, Ristenpart, _Partitioning Oracle Attacks_, USENIX Security|ePrint `2020/1491`|2021|Beweis / Messung|§3.2, §6.5|
|83|Albertini et al., _How to Abuse and Fix Authenticated Encryption Without Key Commitment_, USENIX Security|`https://www.usenix.org/system/files/sec22-albertini.pdf`|2022|Beweis / Messung|§3.2, §6.5|
|84|Bellare & Hoang, _Efficient Schemes for Committing Authenticated Encryption_, EUROCRYPT|DOI `10.1007/978-3-031-07085-3_29`|2022|Beweis|§3.2, §6.5|
|85|Bellare & Hoang, _Succinctly-Committing Authenticated Encryption_|`https://par.nsf.gov/servlets/purl/10591354`|2024|Beweis|§3.2|
|86|Subramanya et al., _DiskANN_, NeurIPS|Ref. in `arXiv:2604.09173`|2019|Messung|§3.2|
|87|Singh et al., _FreshDiskANN_|`arXiv:2105.09613`|2021|Messung|§3.2|
|88|Xu et al., _SPFresh: Incremental In-Place Update for Billion-Scale Vector Search_, ACM SOSP|`arXiv:2410.14452`|2023|Messung|§3.2|
|89|Chen et al., _SPANN_, NeurIPS|Ref. in `arXiv:2604.09173`|2021|Messung|§3.2|
|90|Patel et al., _ACORN_, SIGMOD 2024 & Gao/Long, _RaBitQ_, SIGMOD 2024/25|`https://arxiv.org/abs/2409.09913`|2024/25|Messung|§3.2|
|91|Packer et al., _MemGPT_ & Park et al., _Generative Agents_ (UIST '23)|`arXiv:2310.08560`|2023|System-Paper|§3.2|
|92|Xu et al., _A-MEM_ & Chhikara et al., _Mem0_|`arXiv:2502.12110` · `arXiv:2504.19413`|2025|Messung|§3.2|
|93|Rasmussen et al., _Zep: A Temporal Knowledge Graph Architecture for Agent Memory_|`arXiv:2501.13956`|2025|Messung|§3.2|
|94|Gutiérrez et al., _HippoRAG_ (NeurIPS '24) & _HippoRAG 2_ (ICML '25); Guo et al., _LightRAG_; Edge et al., _GraphRAG_|`arXiv:2410.05779` · `arXiv:2404.16130`|2024/25|Messung|§3.2|
|95|Hu et al., _Memory in the Age of AI Agents_ & LLM Agent Memory Survey|`arXiv:2512.13564` · `arXiv:2605.06716`|2025/26|Survey|§3.2|
|96|_Ghost Vectors_ (`2606.18497`), _Vec2Text_ (`2310.06816`), _Plaintext Recovery Against Post-Filtering Access Control_ (`2608.11730`)|Sekundär über frühere Recherche (`[R]`)|2023–26|Messung (`[R]`)|§2.4, §6.10|

---

## Prüfliste (Selbstprüfung nach Abschnitt 8.1)

|**Kriterium**|**Status**|**Nachweis im Bericht**|
|---|---|---|
|**(a) Jeder Typname in Kapitel 6 im Typregister / §6.12 definiert**|**Erfüllt**|Alle Typen aus §6.1–§6.11 (`EntityId`, `SubjectId`, `SegmentId`, `KeyVersion`, `RegisterId`, `SourceId`, `DekId`, `ByteLen`, `Lsn`, `DeploymentProfile::Micro`, `WallTrust`, `RetentionClass`, `EraseStage`, `SuperblockSlot`, `SegmentHeader`, `FrameHeader`, `RecordHeader`, `CheckpointHeader`, `StagedFile`, `DurableFileWitness`, `PublishedCheckpoint`, `Store<P>`, `DynStore`, `DynSnapshot`, `Snapshot`, `ScanCursor`, `LogScan`, `CommitTicket`, `SeqWaiter`, `ViewCell`, `RankedMutex`, `BudgetLedger`, `Reservation`, `ErasePlan`, `Irreversible`, `BackupSource`, `IndexCache`, `Vfs9`, `MemStore`, `SimBootClock`) sind konsistent in §6.12 definiert.|
|**(b) Kein** **`unwrap/expect/panic/unimplemented!/[]`****, kein** **`unsafe`** **im Store, 0** **`tokio`** **in Store-API**|**Erfüllt**|`#![forbid(unsafe_code)]` und alle Clippy-`-F`-Lints im Store-Kopf (§6.12 Crate 5); 0 `unimplemented!()`, 0 `loop {}`, 0 `tokio`-Typen in Ring 0/1; `unsafe` strikt auf `contextra-sys` isoliert.|
|**(c) Jede** **`pub`****-Funktion mit Rückverfolgung zu SPEC/INV und S-02**|**Erfüllt**|Vollständige Rückverfolgungstabelle in §6.2 und Funktionsäquivalenz-Matrix in §8.|
|**(d) Jedes Byte-Format mit Version, Prüfsummenabdeckung und Golden-Plan**|**Erfüllt**|§6.5 enthält vollständige Offset-/Längen-Tabellen für `store.sb`, `CTXSG009`, `CFR9`, 104-B-Record + CMT-4, `KeyRun` und `CTXCK009` samt Golden-Plan und Delta zu `D-207 §3.6`.|
|**(e) Jede Contextra-Aussage mit Repository-Beleg (Datei, Entscheidung oder Spezifikationsabschnitt)**|**Erfüllt**|Durchgängige Zitation inkl. exakter Datei-, Funktions- und Zeilenangaben in §1–§11.|
|**(f) Jede externe Zahl mit Quelle und Evidenzkennzeichen**|**Erfüllt**|`[V]`/`[P]`/`[R]`/`[H]` konsequent gesetzt; unbestätigte Sekundärclaims aus früheren Recherchen und Issue-Trackern explizit als `[R]` abgegrenzt.|
|**(g) Alle Abweichungen von** **`D-207`****/****`D-208`** **protokolliert, Alternativvarianten begründet verworfen**|**Erfüllt**|`W-01`…`W-08` in §11.1 sowie alle 10 Pflichtprüfungen `(a)`–`(j)` mit Gegenentscheidungstabelle in §2.4.|
|**(h) Nicht Belegbares offen benannt + Folgeaufträge**|**Erfüllt**|Explizite „Ungeprüft“-Liste in §11.3 und Experimente in §10. **Folgeauftrag nötig:** (1) Umwandlung von Kapitel 7 in ein atomares Agenten-Backlog (`B-5xx`-Schema, Qualitätssicherung C.3) nach Abschluss der Abnahme `B-539`; (2) `cargo-geiger`-Messung auf dem bereinigten Lockfile nach sofortigem Update von `serde` und `pin-project-lite`.|