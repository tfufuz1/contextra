# SPEC.md — `contextra-store` (interne Architektur & Entscheidungen)

> Stand 2026-11-30 · HEAD `a462065129a5` · Quelle: statische Lektüre (`rg`, `sed`); **kein** Build/Test ausgeführt. Externe Grenze: `API.md`. Arbeitspakete: `PLAN.md`. Live-Status: `STATUS.md`. Regeln: `AGENTS.md`.
> Rangfolge bei Widerspruch (Repo): `docs/SPEC.md` → `capabilities.toml` → Code am HEAD → Detaildokumente (`docs/contextra-store-implementierungsspezifikation.md`, im Folgenden **Store-Impl-Spec**; deren Kennungen `WP-S*` sind **nicht** identisch mit `WP-xx` hier).
> Umfang IST: 95 `src/**/*.rs`-Dateien (~28 300 Zeilen inkl. `#[cfg(test)]`), 143 Dateien in `tests/`, 7 Benches, 10 Fuzz-Targets, 2 Examples.

## 0. Audit-Zusammenfassung (IST)
| # | Befund | Beleg |
|---|---|---|
| F-01 | Zwei widersprüchliche Lock-Hierarchien dokumentiert (`lsm/mod.rs` 5 Stufen vs. `lsm/lock_order.rs` 13 Ränge). `RANK_*` ist **nirgends erzwungen** (1 Verweis außerhalb `lock_order.rs`: Kommentar `ops/write.rs:333`). | `lsm/mod.rs` Doc, `lsm/lock_order.rs` |
| F-02 | Registry sagt `commit_mutex`(200) → `flush_mutex`(300); Code nimmt `flush_mutex` **vor** `commit_mutex` (`ops/compaction.rs:21→60`, `erasure/purge_lsm.rs:398→411`). Kein Pfad nimmt `commit→flush` (`rg`), also kein belegter Deadlock, aber falsche Norm. | s. links |
| F-03 | Nicht registrierte Locks: `pending_commit_queue` (nach `commit_mutex`, `write.rs:334→368`), `pending_sealed_wals` (unter `state.write` in Rotation; später vor `wal.read`/`truncate_lock`, `ops/compaction.rs:213-237`), `wal: RwLock<Arc<Wal>>`, `WalFile`/`last_hmac`-Mutex. | `lsm/engine.rs:35-80` |
| F-04 | `intent_locks` (`std::sync::Mutex<HashMap<Vec<u8>,TxId>>`) steht in `lock_order.rs` als Rang 100 (äußerst), in `lsm/mod.rs` als Blatt-Lock. Code: Mutex nur kurz gehalten, Konflikt → `Ok(false)`/Fehler, **kein Warten** (`ops/write.rs:44-120`) ⇒ Blatt. | |
| F-05 | `Cargo.toml` deklariert `uuid`, `memmap2` ohne direkte Nutzung in `src/`; `contextra-sync` steht in Manifest-Obergrenze, wird nicht importiert; README behauptet „entkoppelt von crypto/sys" (falsch: 9 bzw. 5 Dateien). | `rg` |
| F-06 | `src/kv/mod.rs` ist nicht im Modulbaum (`lib.rs` ohne `mod kv`), `KvSegment*` ohne Nutzer im Workspace. | |
| F-07 | Feature `inspect` ohne einen einzigen `cfg`-Treffer; README nennt `sstables_snapshot()`/`memtables_snapshot()` (0 Treffer). `scanner` ist ungated `pub`. | |
| F-08 | `RecordSealer`/`RecordAuthenticator`/`SealedEnvelope` in `util.rs` dupliziert Namen aus `contextra_ports::RecordSealer`; kein Workspace-Nutzer. | |
| F-09 | `LsmStorage::next_seq_no_for_test` ungated `pub`; `*_for_test` übrige gated mit `test-utils` (nicht in `[features]` deklariert). | `lsm/engine.rs:353-390` |
| F-10 | `tests/failed_commit_seq_gap_restart.rs` importiert `contextra_store::wal::FAIL_APPEND_FOR_TX` (existiert nicht; `WalFaults::arm(TxMatch,Action)` ist der instanzgebundene Ersatz in `wal/fault.rs`). | |
| F-11 | `tests/chaos_task_massacre.rs::test_chaos_task_massacre` im 10×-Lauf instabil (Angabe alter `AGENTS.md`, nicht reproduziert). | |
| F-12 | `LsmConfig` derive `Serialize` inkl. `encryption_passphrase: Option<String>`; `Debug` fehlt bewusst. | `lsm/config.rs:117` |
| F-13 | Kein `DurabilityOutcomeUnknown` (weder Store noch `contextra-types`); Engine-Spec (INV-E3) und Store-Impl-Spec (WP-S3) erwarten ihn. | `rg` |
| F-14 | `LsmStorage` hat keinen Closed-Zustand; `Drop` cancelt nur; `close()` = `wait_shutdown()` + `flush()`. `flush()` kehrt mit `Ok(())` zurück, wenn ein Purge aktiv ist (`FlushPurgeFence::enter_flush == false`, `ops/compaction.rs:23-27`). | |
| F-15 | Modul-Zyklen im Produktionscode: `sstable→lsm` (`MAX_VALUE_SIZE`, `LsmConfig`), `util→lsm::config::DurabilityMode`, `erasure→lsm::{engine::StorageHealth, guard::LsmState}`, `compaction↔erasure`. | `rg crate::` |
| F-16 | Doku-Drift: `lib.rs`-Doc nennt `checkpoint`/`contextra` als Konsumenten (keine Dep); README: Manifest-Magic `MFMN` (Code: `CMAN` v2, `MFMN` Legacy); `AGENTS.md` verweist auf nicht existierende `docs/contextra-store_Ist-Soll-Spezifikation.md` (existiert: `docs/contextra-store-implementierungsspezifikation.md`); Testdateien 143 (nicht 138). | |
| F-17 | Loom deckt nur `StoreGate` (`tests/loom_gate.rs`, `src/loom_api.rs`); `sync.rs` Loom-Adapter nutzt `.expect(..)` trotz `deny(clippy::expect_used)`. | |
| F-18 | Allokationsmuster [H]: `MemTable::iter()`/`iter_latest()` → `Vec` mit Klonen; `SstableReader::iter()` materialisiert alles (`Result<Vec<..>>`), Streaming-Variante `SstableStream::next` existiert. Kein Messbeleg in diesem Audit. | |

## 1. Architekturentscheidungen (`DEC-xx`)
Format: **Problem → Entscheidung → Verworfen & Trade-off → Konsequenz/Invariante**. Zuordnung zu Paketen: `PLAN.md` §3–§4.
> **Neuplanung 01.12.2026:** `DEC-23…DEC-40` stehen bis zu ihrer Umsetzung in `PLAN.md` §2 und werden mit Abschluss des jeweiligen WP hierher übertragen. Bereits bekannte Wirkungen: DEC-11 wird durch DEC-33 **bedingt** ersetzt (nur bei erreichter Bench-Schwelle); DEC-21 geht in DEC-25 (`StoreLifetime`) auf; DEC-14 geht in DEC-27 (`StoreKeyring`) auf; DEC-01 (b) wird zu DEC-39. Die Aussage „monoton“ zu `MemTable::shard_for` gilt nur außerhalb des Bands `__*` (`INV-MT-SHARD-1`, DEC-24).

**DEC-01 Lock-Hierarchie (F-01..F-04, F-17).** *Problem:* zwei Normen, eine falsch invertiert, Locks fehlen, nichts erzwingt sie. → *Entscheidung:* `src/lsm/lock_order.rs` ist einzige Quelle (SSoT); Ränge laut §4.1 (Flush 190 < Commit 200; neue Ränge 250/420/450; Intent → Blatt 990). `lsm/mod.rs` verweist nur noch dorthin. Erzwingung dreistufig: (a) maschinenlesbare Konstante `LOCK_ORDER: &[(&str,u32)]` + Test `tests/lock_order_registry.rs` (jedes Lock-Feld in `LsmStorage`/`Wal`/`Manifest`/`MemTable`/`ObserverRegistry`/`StoreErasureKernel` hat Rang; Doku-Tabelle = Konstante; statischer Quelltext-Scan verbietet Akquisitionsreihenfolge-Verstöße innerhalb einer Funktion), (b) Debug-Lockdep (`cfg(debug_assertions)`, `tokio::task_local!` Rangstapel) an Akquisitionsstellen (WP-07), (c) bestehende Loom-Modelle. → *Verworfen:* Code umordnen (flush nach commit): Flush braucht `commit_mutex` nur kurz für Rotation und muss Rotation vor weiteren Commits serialisieren; Umkehr würde Commit-Latenz an Flush-Dauer koppeln (D-26). Reine Prosa-Korrektur ohne Enforcement: driftet wieder. Laufzeit-Lockdep in Release: Kosten auf Hotpath. → *Invariante `INV-LOCK-ORDER-1`:* Akquisition nur in aufsteigendem Rang; Blatt-Locks (≥900) nie über `.await`; kein `std`/`parking_lot`-Guard über `.await` (`clippy::await_holding_lock`).

**DEC-02 Abhängigkeits-Wahrheit (F-05).** *Entscheidung:* `uuid` und `memmap2` aus `Cargo.toml` entfernen (Gate: `cargo check -p contextra-store --all-targets --locked`, `cargo machete`/`udeps` falls verfügbar). `contextra-sync` bleibt **ungenutzt**; Aufnahme in Manifest-Obergrenze wird per Handoff **H-2** (außerhalb des Crates: `capabilities.toml`, `docs/SPEC.md` §3.1 + Anhang A) bereinigt; lokales `capabilities.fragment.toml` wird auf die real genutzte Menge verengt. *Verworfen:* `contextra-sync` einführen (Loom-Primitive existieren lokal in `src/sync.rs`; neue Dep = 3-fache Pflichtänderung ohne Nutzen). *Konsequenz:* `crypto` und `sys` bleiben bewusst Abhängigkeiten (WAL-HMAC, mmap, ACL); README-Aussage „entkoppelt" entfällt.

**DEC-03 Public-Surface-Tiers (API.md §3).** *Problem:* Glob-Re-Exports (`pub use sstable::*` etc.) und ungegatete Test-/Diagnose-`pub`-Items machen jede Änderung potenziell breaking. *Entscheidung:* Tier A eingefroren (API.md §5), Tier B bleibt `pub`, wird aber in Rustdoc `#[doc(hidden)]` bzw. per Feature `test-hooks` gegated, sofern kein Produktionskonsument existiert; Tier C wird `pub(crate)` oder gelöscht (nur nach `rg`-Nachweis keiner Nutzung in `crates/*`, `benchmarks/*`, `tests/`, `benches/`, `fuzz/`, `examples/`). Keine neuen Re-Exports fremder Crates. *Verworfen:* alles sofort `pub(crate)`: 143 Integrationstests und Benches greifen auf `pub`-Interna zu; würde Testbasis zerstören. *Konsequenz:* Demotion erfolgt inkrementell pro Paket; jede Demotion braucht Nachweis + grüne Test-/Bench-Kompilierung (`cargo check --all-targets`).

**DEC-04 Persistenzformate eingefroren (IST-Werte).** WAL: Header `MFW3` (V3, HMAC-Kette), `MFW2` lesend; SSTable: Format V4 (Builder-Default `format_version: 4`), Magic `MFSX`, Legacy `MFST`, Reader unterstützt Versionen <4 (`reader.rs` Zweige `>=4`, `==3`, `>=1`, 0); Manifest: Magic `CMAN`, `CURRENT_MANIFEST_VERSION = 2`, Legacy `MFMN`; Tenant-Präfix `t:<tenant>:`; reservierte `__…`-Präfixe. *Entscheidung:* README-Angabe `MFMN` wird korrigiert; Formate nur mit Migration+Fixture+Kompatibilitätstest ändern (Repo-Regel 3). WP-08 liefert Golden-Fixtures als Regressionsnetz **bevor** WP-10 Lese-/Scan-Pfade anfasst. *Verworfen:* Format-Bump zur Vereinheitlichung: kein Nutzen, hohes Risiko.

**DEC-05 Feature `inspect` aktivieren (F-07).** *Entscheidung:* `pub mod scanner` und die Re-Exports (`StoreInspector`, `ResidualInspectionReport`, `*Scanner`, `ScannerRuntime`, `lsm_scanners*`) hinter `#[cfg(all(not(loom), feature = "inspect"))]`; `[[test]]`-Einträge/Tests, die sie nutzen (`tests/determinism_injection_test.rs`, `src/scanner/tests.rs`), laufen in der Feature-Matrix (`DEC-17`). Intern nutzt nichts `crate::scanner` (Beleg `rg`). *Verworfen:* Feature streichen (bricht potenzielle externe Feature-Aktivierung nicht, aber verliert den Gating-Zweck „Audit-Oberfläche nur auf Anforderung"); ungated lassen (Scanner-Code im Standard-Build, README widerspricht Code). *Konsequenz:* README-Text über `sstables_snapshot()`/`memtables_snapshot()` entfällt.

**DEC-06 Orphan `src/kv/mod.rs` löschen (F-06).** Kein Modulbaum-Eintrag, keine Nutzer; Datei-Doc selbst verweist Krypto-/Vernichtungslogik an `contextra-crypto`. *Verworfen:* in `lib.rs` aufnehmen (dead code unter `deny(dead_code)`).

**DEC-07 Doppelte Sealer-Traits entfernen (F-08).** `util::{RecordSealer,RecordAuthenticator,SealedEnvelope}` samt Re-Export `lib.rs:90` löschen, sofern `rg` interne Nutzer in `src/` ausschließt (Stand Audit: keine außerhalb `util.rs`/`lib.rs`). Falls später Bedarf: `contextra_ports::RecordSealer` nutzen. *Verworfen:* Umbenennen (bleibt toter Code). *Konsequenz:* `util.rs` behält `DirLock`, `next_temp_file_counter`, `fsync_parent_dir`-Re-Export.

**DEC-08 Test-Hooks nur hinter Feature (F-09).** `next_seq_no_for_test` erhält dasselbe Gate wie die übrigen. `test-utils` wird **nicht** als Feature deklariert; Gate wird auf `any(test, feature = "test-hooks")` vereinheitlicht (Workspace-`check-cfg` erlaubt `test-utils` weiter; Verweis entfällt im Store). *Verworfen:* `test-utils` deklarieren (zweites, redundantes Feature).

**DEC-09 Fault-Injection instanzgebunden (F-10).** Prozessglobale Statics (`FAIL_APPEND_FOR_TX`) werden **nicht** wieder eingeführt. `tests/failed_commit_seq_gap_restart.rs` nutzt `LsmStorage::faults().arm(TxMatch, Action)` (`wal/fault.rs`, nur `feature = "fault-injection"`) und ist in WP-2B Stufe 1 (dichte WAL-Sequenzvergabe ohne Seq-Lücken, Lösung (b)) aktiv geschaltet. *Verworfen:* Static reaktivieren (parallele Tests beeinflussen sich; widerspricht Store-Impl-Spec „Fault-Injection wird instanzgebunden").

**DEC-10 Flaky Chaos-Test = Blocker (F-11).** Kein `#[ignore]`, keine Toleranzerhöhung (Repo-Regel 9). Root-Cause-Analyse mit festem Seed, `--test-threads=1` vs. parallel, 50×-Schleife; Ergebnis entweder Produktionsfix (mit Regressionstest) oder dokumentierter Testfehler (Beleg). Bis dahin in `STATUS.md` als `P0-BLOCKER` geführt.

**DEC-11 Commit-I/O unter `commit_mutex` bleibt (D-26).** Leader hält `commit_mutex` über `prepare_batch`, Append+fsync, Rollback-Pfad, MemTable-Apply, Sichtbarkeit (`lsm/mod.rs`-Doc, `docs/ENTSCHEIDUNGEN.md` D-26). *Entscheidung:* unverändert; Optimierung (Pipelining) nur nach Benchmark-Beleg *und* Loom/Crash-Modell der Seq-/Sichtbarkeitsreihenfolge (`WP-S4` der Store-Impl-Spec nennt `forget_range`, Rotations-/Erasure-Barriere als Pflicht). *Verworfen:* sofortiges Pipelining: Snapshot-Inversion-Risiko. *Invariante `INV-COMMIT-1`:* Sichtbarkeit (`last_committed_tx`) steigt monoton und erst **nach** WAL-fsync + MemTable-Apply; ein Fehler vor fsync hinterlässt keine sichtbare Teilmenge.

**DEC-12 Poison-Zustandsmaschine & Fehlertyp (F-13).** *Entscheidung:* Poison bleibt reiner RAM-Zustand (`AtomicU8`, `compare_exchange(0, cause)`); nach `FsyncFailed|WriteFailed|TruncateFailed|HmacChainDiverged` kein Retry/Truncate-Rollback; nur `TornWrite` ist über `recover_from_poison_locked` behebbar. Commit-Fehler im irreversiblen Fall müssen als **typisierter** Fehler „Ausgang unbekannt" hochgereicht werden. Da `ContextraError` in `contextra-types` liegt, ist das Handoff **H-1**; bis dahin bleibt `ContextraError::Storage(String)` (IST) und Paket WP-06 ist `BLOCKED`. *Verworfen:* String-Präfix-Konvention im Store (Engine-Spec fordert typisierten Match, kein Textvergleich).

**DEC-13 Doku-Drift bereinigen (F-16).** `lib.rs`-Moduldoc, `README.md`, Verweise in `AGENTS.md` auf die realen Fakten (Konsumenten: engine/db/bench; Manifest `CMAN` v2; Verweis auf `docs/contextra-store-implementierungsspezifikation.md`; Testzahl per Befehl, nicht hartkodiert). Single Source: `API.md`/`SPEC.md`; README und `lib.rs` verweisen dorthin statt Fakten zu duplizieren.

**DEC-14 `LsmConfig`-Secret-Hygiene (F-12).** `encryption_passphrase` erhält `#[serde(skip_serializing)]`; manuelles `Debug` (redigiert) ergänzt, Typ bleibt `Option<String>` (kein Breaking Change; kein Workspace-Konsument setzt das Feld — die Fassade `contextra` führt eine eigene Config mit Redaktion). *Verworfen:* `secrecy`-Typ (neue Dep, Breaking). *Hinweis:* Zeroization nicht garantiert; Doc-Kommentar nennt das.

**DEC-15 Integritätsschlüssel-Modell.** Standard: `KeyManager`-abgeleitet oder datei-lokaler Schlüssel `.wal_integrity_key` (nur Bit-Rot-/Versehensschutz, **nicht** Manipulationsschutz bei Schreibrechten; SECURITY NOTE `wal/hmac.rs:226`). Legacy-Schlüssel (obfuskierte Konstante, `LEGACY_INTEGRITY_KEY_OBFUSCATED`) nur mit Feature `legacy-wal-key`, mit Einmal-Warnung (`warn_legacy_key_use_once`) und Migrationspfad (`migrate_legacy_wal_keys`). *Entscheidung:* unverändert; HMAC-Kette darf nicht gelockert werden (bestehende Regel).

**DEC-16 Loom-Scope.** Loom prüft ausschließlich Produktionscode über `crate::sync`-Indirektion (`INV-V1`). Erweiterung auf `FlushPurgeFence` (`lsm/fence.rs`) und `publish_visibility/load_snapshot_tx` (Atomics) per `#[path]`-Einbindung unter `cfg(loom)` (WP-09). Voll-Commit-Pfad (tokio) bleibt außerhalb Loom (Tokio-Abhängigkeit) → dort Crash-/Stress-Tests statt Modellprüfung.

**DEC-17 Crash-Test-Pflicht & Feature-Matrix.** Jede Änderung an WAL/Flush/Manifest/Rename/fsync braucht Fault-/Crash-Test (Repo-Regel 4). Pflicht-Matrix (vor Merge jedes Pakets die betroffenen Zeilen): `default`; `fault-injection,test-hooks`; `fault-injection,inspect,legacy-wal-key,test-hooks`; `legacy-wal-key`; `block-cache-v2`; `docid-128`; `memory-only-storage`; `RUSTFLAGS="--cfg loom"` für Loom-Tests. **Verifikationsstatus: nicht ausgeführt**; erste Aufgabe von WP-01/WP-11 ist, die Matrix real zu fahren und `STATUS.md` zu aktualisieren. `--all-features` wird nicht angenommen funktionsfähig (Kombinationskonflikte ungeprüft).

**DEC-18 Loom-Adapter ohne Panic (F-17).** `sync.rs::RwLock` (Loom) ersetzt `.expect("loom RwLock poisoned")` durch Poison-tolerantes `unwrap_or_else(PoisonError::into_inner)`-Äquivalent (Loom-`LockResult`); Semantik identisch zu `parking_lot` (kein Poisoning).

**DEC-19 Altlast `validate_against_features` & Memory-Only-Begriffe.** Deprecated `DurabilityMode::validate_against_features` (+ Abhängigkeit `contextra_ports::license::FeatureRing`) wird entfernt; Test `tests/durability_mode_feature_gate.rs` migriert auf `validate_durability`. Begriffsklärung (Doku): `DurabilityMode::MemoryOnly` = Betriebsmodus von `LsmStorage` ohne Persistenzzusage; Feature `memory-only-storage` = Testdouble `InMemoryStorageEngine`. *Verworfen:* Umbenennen (Breaking, kein Nutzen).

**DEC-20 `snapshot_registry`-Zugriff.** Engine liest das `pub`-Feld. *Entscheidung:* Accessor `LsmStorage::snapshot_registry(&self) -> &Arc<SnapshotRegistry>` hinzufügen (Tier A); Feld bleibt `pub` bis Handoff **H-3** (Engine migriert), danach `pub(crate)`. `ssi_validator`-Feld → `pub(crate)` + vorhandene Setter (`set_/with_ssi_validator`).

**DEC-21 Lifecycle: fail-closed nach `close()` (F-14).** *Entscheidung:* `closed: AtomicBool` in `LsmStorage`; `close()` setzt es **vor** `wait_shutdown()`; `impl StorageEngine` (`src/lsm/ops.rs`) lehnt `put*/delete*/commit` danach mit `ContextraError::Storage("storage closed")` ab, Lesen bleibt erlaubt bis Drop; `close()` ist idempotent (zweiter Aufruf `Ok(())`). `flush()` während aktivem Purge: unverändert still `Ok`, aber `close()` ruft in einer Schleife `force_flush` bis `FlushPurgeFence::is_purge_active() == false` (mit `Clock`-basierter Obergrenze) und meldet sonst `Storage`-Fehler statt falschem Erfolg. *Verworfen:* `Drop`-Flush (async in `Drop` nicht möglich; blockierender Flush im Destruktor riskiert Deadlock unter Runtime-Shutdown).

**DEC-22 Modul-Schichtung & Zyklenabbau (F-15).** Zielschichten (§2.1). Drei Kanten werden entfernt: (1) `sstable → lsm::MAX_VALUE_SIZE/LsmConfig` → Konstanten in neues `src/limits.rs`, Config-Werte als Parameter; (2) `util → lsm::config::DurabilityMode` → `DirLock`-Schnittstelle erhält Parameter statt Typ (oder `DurabilityMode` wandert nach `src/limits.rs`/bleibt per Re-Export unter `lsm::config`); (3) `erasure → lsm::{StorageHealth,LsmState}` → `StorageHealth` nach `src/health.rs` (Re-Export `lsm::StorageHealth` bleibt, API stabil), `LsmState`-Zugriff über schmale Trait/Closure in `StoreDeps`. Erzwingung: `tests/layering_guard.rs` (statischer `use crate::`-Scan gegen §2.1-Matrix). *Verworfen:* Aufspaltung in mehrere Crates (Workspace-Regel „neue interne Abhängigkeit = 3 Änderungen", hoher Aufwand, kein Korrektheitsgewinn).

## 2. Modul- & Abhängigkeitsgraph
### 2.1 Zielschichten (SOLL) und IST-Kanten
| Schicht | Module (Datei) | Verantwortung | Erlaubte interne Importe (SOLL) |
|---|---|---|---|
| L0 Blätter | `memtable.rs`, `key_source.rs`, `system_pressure.rs`, `io_seam.rs` (+`io_seam/append_file.rs`), `fsync.rs`, `sync.rs`(`pub(crate)`), `limits.rs`*(neu, DEC-22)*, `health.rs`*(neu, DEC-22)* | RAM-Struktur, Schlüsselmaterial, Druck-Signal, VFS-Seam, Sync-Primitive | nur L0 (`fsync→io_seam`) |
| L1 Persistenz-Bausteine | `wal/**`, `manifest/**`, `sstable/**`, `util.rs` (`DirLock`, Temp-Zähler) | Dateiformate, Integrität, Block-Cache | L0 (+ `wal→util`, `manifest→util`, `sstable→wal`? **IST ja**: `sstable→wal`; SOLL: entfernen oder begründen) |
| L1.5 | `io_budget.rs` | Token-Bucket, `IoBudget`-Port | `system_pressure` |
| L2 Dienste | `compaction/**`, `erasure/**` | Merge/Retention, Löschkern (Gate/Journal/Ledger/Pending/Purge) | L0, L1; `compaction→erasure::{gate,filter,pending}` (IST, gewollt: Filter in Merge); `erasure→compaction`: **verboten** (SOLL, IST-Kante prüfen in WP-12) |
| L3 Orchestrierung | `lsm/**` | `LsmStorage`, Commit/Flush/Recovery/Scan/Observer | L0–L2 |
| L4 Adapter | `scanner/**` (`inspect`), `tenant_codec.rs`, `engine/memory_only.rs`, `loom_api.rs` | Port-Implementierungen, Tenant-Isolation, Testdouble | L0–L3 |
**Verbotene Abhängigkeiten (SOLL, per `tests/layering_guard.rs`):** L0/L1/L2 → `lsm`; L0/L1 → `compaction`, `erasure`, `scanner`, `tenant_codec`; jede Rückkante in höhere Schicht. **IST-Verstöße (zu beheben in WP-12):** `sstable→lsm` (`MAX_VALUE_SIZE`, `LsmConfig`), `util→lsm::config::DurabilityMode`, `erasure→lsm::engine::StorageHealth`/`lsm::guard::LsmState`. Hinweis: `manifest→lsm` und `compaction→lsm` treten nur in `#[cfg(test)]` auf (Beleg `rg`; Tests ausgenommen).

### 2.2 Interne Importe/Exporte je Modul (IST, `rg "crate::"`, ohne Tests)
| Modul | importiert intern | exportiert `pub(crate)`/`pub(super)` (Auswahl) |
|---|---|---|
| `wal` | `io_seam`, `key_source`, `util` | `WalFile`, `secure_fs`, `WalCommand`, `recover_from_bak_if_present`, `set_restrictive_file_acl`, `telemetry::{STAGE_*,TelemetryCell}` |
| `memtable` | — | (alles `pub`) |
| `sstable` | `io_seam`, `lsm`(✗), `wal` | `reader_ext`, `io`, `may_contain_key_in_block_bloom` (`pub(super)`) |
| `manifest` | `io_seam`, `util` | `entry::{SstName,encode_*_frame,decode_v2_frame}`, `recovery`, `rollover`, `state` |
| `compaction` | `erasure`, `io_budget`, `io_seam`, `manifest`, `sstable`, `system_pressure`, `wal` | — |
| `erasure` | `compaction`(✗), `io_seam`, `key_source`, `lsm`(✗), `manifest`, `memtable`, `sstable`, `sync`, `tenant_codec`, `wal` | `filter::{EraseFilter,CollapseMap,Decision}`, `gate::{StoreGate,GateSnapshot,JobGate,GatePhase}`, `journal::*`, `ledger::StoreLedger`, `pending::PendingDelete`, `purge_lsm::{StoreDeps,purge_memtables,erase_compact_tick,erase_wal_cut,StorePrivilegedReader,KernelStoreScanner,build_filter}` |
| `lsm` | `compaction`, `erasure`, `io_seam`, `key_source`, `manifest`, `memtable`, `sstable`, `system_pressure`, `util`, `wal` | `engine`, `guard::{LsmState,CommitGuard}`, `commit_stage`, `ops::{read,write,compaction,maintenance}` (`pub(super)`/`pub(crate)`) |
| `scanner` | `lsm`, `memtable`, `sstable`, `tenant_codec`, `util`, `wal` | — |
| `tenant_codec` | `lsm::LsmStorage` (Impl `StorageEngineHandle`) | — |
| `util` | `fsync`, `lsm`(✗) | `DirLock`, `next_temp_file_counter`, `fsync_parent_dir` |
| `io_budget` | `system_pressure` | — |

## 3. Daten-Ownership & Zustandsmaschinen
### 3.1 Eigentum (`LsmStorage`, `src/lsm/engine.rs`)
| Feld | Typ | Owner/Mutation | Zweck |
|---|---|---|---|
| `state` | `Arc<tokio::RwLock<LsmState{memtable, immutable_memtables}>>` | Rotation/Publish (write), Reads (read) | aktive + eingefrorene MemTables |
| `sstables` | `Arc<tokio::RwLock<Vec<Arc<SstableReader>>>>` | Flush/Compaction/Purge (write), Clone-then-release für Reads | Katalog, **sortiert nach `max_seq & !TOMBSTONE_BIT` aufsteigend** (Flush-Publish) |
| `wal` | `Arc<RwLock<Arc<Wal>>>` | Rotation tauscht Arc (write) | aktives WAL |
| `pending_sealed_wals` | `Arc<tokio::Mutex<Vec<(PathBuf,[u8;32])>>>` | Rotation push, Flush-Cleanup drain | versiegelte WALs bis SST dauerhaft |
| `manifest` | `Arc<Manifest>` | nur unter `catalog_mutex` appenden | SSTable-Lebenszyklus (append-only, fsync je Eintrag) |
| `next_seq_no`, `last_committed_tx`, `last_applied_seq` | `Arc<AtomicU64>` | Commit unter `commit_mutex` | Sequenz/Sichtbarkeit (`fence::publish_visibility`) |
| `tx_buffer` | `TxBuffer<(Vec<u8>,Vec<u8>)>` (mvcc) | je `TxId` gepuffert; `drain_kv` im Commit | Staging |
| `intent_locks` | `std::Mutex<HashMap<Vec<u8>,TxId>>` | Blatt, nicht-wartend | Schlüssel-Reservierung (`put_if_absent`) |
| `flush_purge_fence` | `FlushPurgeFence` (Atomics, Dekker-Muster) | `enter/leave_flush`, `enter/leave_purge` | Flush ⟂ Purge |
| `erasure` | `Arc<StoreErasureKernel>` + `BootReport` | Kernel besitzt Gate/Journal/Ledger/Pending | Löschkette |
| `block_cache`, `budget`, `compaction_engine`, `observer_registry`, `metrics_sink`, `clock`, `health`, `pressure_rx`, `cancel_token`, `task_tracker` | je `Arc`/lokal | | Querschnitt |
| `closed` *(SOLL, DEC-21)* | `AtomicBool` | `close()` | fail-closed |

### 3.2 Commit-Zustandsmaschine (IST, `lsm/ops/write.rs::commit`)
`Staged(tx_buffer)` → `InFlight` (`InFlightGuard::enter`, **vor** `commit_mutex`, damit Leader Wartende sieht) → `Locked` (`commit_mutex`) → `Validated` (ReadSet VOR `drain_kv`; SSI `validate` unter Mutex) → `Prepared` (`prepare_commit_ops`: Seq-Allokation, `Wal::prepare_batch` rechnet HMAC-Kette vor) → `Appended` (Single-Pfad oder Gruppen-Leader; fsync via Flusher-Task) → `Applied` (`apply_mem_updates`) → `Visible` (`advance_visibility`) → `Notified` (Observer). Fehlerpfade: leere Ops → Intent-Locks bereinigen, `Ok`; SSI-Konflikt → Intent-Cleanup + Fehler; Append-Fehler → `rollback_hmac(prev_hmac)` + je Poison-Ursache Truncate (nur `TornWrite`) oder Poison/Fehler (`DEC-12`). Intent-Locks werden auf **allen** Pfaden freigegeben (`IntentLockGuard`-Drop, `write.rs:324`).
Gruppen-Commit: Leader schließt Queue unter `commit_mutex`, hält diesen über Append+Apply+Sichtbarkeit; Follower warten auf Ergebnis; Fenster `group_commit_window_micros` nur bei `in_flight_commits > 1`; `0` ⇒ `single_commit_path`. Obergrenze `MAX_GROUP_COMMIT_BATCH_SIZE = 1000`.

### 3.3 Flush-/Rotations-Zustandsmaschine (IST, `lsm/ops/compaction.rs::flush`)
`flush_mutex` → `FlushPurgeFence::enter_flush` (false ⇒ „postponed", still `Ok(())`) → Phase 0 (state.read: leer ⇒ return) → Phase 1 (neues WAL **vor** Write-Lock öffnen) → Phase 2 (`commit_mutex` + `state.write`: MemTable→`immutable_memtables`, WAL tauschen, `old_wal.sealed=true`, `pending_sealed_wals.push`) → SSTable schreiben (Locks frei) → Phase 3 (`catalog_mutex`: `manifest.append_batch([AddSstable…, WalCheckpoint{hmac}])` **dann** `state.write`+`sstables.write`: Immutables entfernen, `advance_visibility(sst_max_tx)` **vor** `sstables.push`, sortieren) → Phase 4 (versiegelte WALs per `PendingDelete::remove_after_commit` entfernen) → Budget freigeben. Invariante: Manifest-`Add` erst nach fsync der SSTable-Datei; Manifest-Eintrag vor Katalog-Publish; kein Zustand ohne gültigen Manifest-Stand.

### 3.4 Poison-/Health-/Fail-Closed-Zustände
- `Wal::poison` (`AtomicU8`, `PoisonCause`): 0=ok; 1 Fsync, 2 Write, 3 Truncate, 4 HmacDiverged (irreversibel); 5 TornWrite (behebbar). Reiner RAM-Zustand; Neustart entscheidet per Replay+HMAC.
- `Manifest::is_poisoned` (INV-FSYNC-1: Definition liegt in `contextra-durable-fs`, nicht in `docs/SPEC.md`).
- `StorageHealth{Healthy,FlushFailing,JournalPoisoned}` (`RwLock`).
- Erasure: `StoreGate::set_fail_closed/is_fail_closed`; `BootReport.fail_closed` bei korruptem Journal; `Journal::poison`; `StoreLedger::is_corrupt`.
- Erasure-Job: `GatePhase{Restricted,Erased}`; `JobGate{id,scope,docs,up_to,phase,reinsert_after_sealed,sealed}`; Gate-Updates ersetzen `Arc<GateSnapshot>` (Copy-on-Write, `install_snapshot`, `with_upserted_job`, `without_job`).

### 3.5 Open-/Recovery-Reihenfolge (IST, belegt: `lsm/recovery.rs`, Test `recovery_pending_delete_ordering.rs`)
DirLock → `StoreErasureKernel::open_early` (inkl. `PendingDelete::drain_pending`) → WAL-Verzeichnis-Listing → Manifest-Replay/Open-Heal → unmanifestierte SSTables nach `RecoveryPolicy` → WAL-Replay (HMAC-Kette) → MemTable-Rebuild → Rollback-Recovery (`rollback_to_tx_locked`) → Hintergrundtasks. Invariante: `drain_pending` **vor** Listing (sonst Löschung zwischen Listing und Replay). *Detailreihenfolge nach `drain_pending` nicht Zeile für Zeile verifiziert [H]; WP-08 Fixtures/Crash-Tests sichern ab.*

## 4. Concurrency-, Lock- & Durability-Modell
### 4.1 Lock-Register (SOLL, `DEC-01`) — kanonisch in `src/lsm/lock_order.rs`
| Rang | Konstante (SOLL) | Primitiv | Feld | Beleg/Änderung |
|---|---|---|---|---|
| 150 | `RANK_ERASURE_KERNEL` | `tokio::Mutex` | `StoreErasureKernel::state` | unverändert; Reihenfolge Kernel→Flush **[H]**, WP-02 prüft `erasure/mod.rs` |
| 190 | `RANK_FLUSH_MUTEX` | `tokio::Mutex` | `flush_mutex` | **von 300 auf 190** (F-02) |
| 200 | `RANK_COMMIT_MUTEX` | `tokio::Mutex` | `commit_mutex` | unverändert |
| 250 | `RANK_PENDING_COMMIT_QUEUE` | `tokio::Mutex` | `pending_commit_queue` | **neu** (`write.rs:334→368`) |
| 350 | `RANK_CATALOG_MUTEX` | `tokio::Mutex` | `catalog_mutex` | unverändert (`recovery.rs:853→890`, `compaction.rs:192`) |
| 400 | `RANK_STATE_RWLOCK` | `tokio::RwLock` | `state` | unverändert |
| 420 | `RANK_PENDING_SEALED_WALS` | `tokio::Mutex` | `pending_sealed_wals` | **neu** (nach `state` in Rotation; vor `wal.read` im Cleanup) |
| 450 | `RANK_WAL_HANDLE` | `tokio::RwLock` | `wal: Arc<RwLock<Arc<Wal>>>` | **neu** (`state.write→wal.write` in Rotation/Purge) |
| 500 | `RANK_WAL_TRUNCATE` | `tokio::Mutex` | `Wal::truncate_lock` | unverändert |
| 600 | `RANK_SSTABLES_RWLOCK` | `tokio::RwLock` | `sstables` | unverändert; Reads klonen Vec und geben frei |
| 700 | `RANK_MEMTABLE_SHARDS` | `parking_lot::RwLock` | `MemTable::shards` | Blatt, nie `.await` |
| 800 | `RANK_MANIFEST_MUTEX` | `tokio::Mutex` | `Manifest::file` | unverändert |
| 900 | `RANK_OBSERVER_REGISTRY` | `parking_lot::RwLock` | `ObserverRegistry::observers` | Blatt |
| 950 | `RANK_BLOCK_CACHE` | `parking_lot::RwLock` | `SieveCacheBackend::state` | Blatt |
| 960 | `RANK_ERASURE_GATE` | `parking_lot` | `StoreGate::snap` | Blatt |
| 990 | `RANK_DOCUMENT_INTENT` | `std::Mutex` | `intent_locks` | **von 100 auf 990** (F-04: Blatt, nicht-wartend) |
Nicht rangiert (Blatt, nie `.await`): `health`, `clock`, `metrics_sink` (`parking_lot::RwLock`), `observer max latency`.
**Belegte Ketten (IST):** `flush→commit→state.write→wal.write→[release]→pending_sealed_wals`; `catalog→manifest(append)`; `catalog→state.write→sstables.write`; `commit→catalog→state.write→wal.read→sstables.write` (Rollback); `flush→commit→state.write→wal.write` (Purge). Alle konsistent mit SOLL-Rängen.
**Regeln:** (1) Aufsteigend. (2) Kein Blatt-Guard über `.await`. (3) Kein Lock über `Vfs`-fsync außer `commit_mutex`/`truncate_lock`/`manifest` (bewusst, D-26). (4) `flush()` darf **nicht** unter `commit_mutex` aufgerufen werden (Deadlock; Doc `ops/compaction.rs:15`). (5) `SsiValidator::validate` läuft unter `commit_mutex` — Implementierung darf nicht auf andere Store-Locks warten **[H, mvcc-intern ungeprüft]**.

### 4.2 Atomics / Memory Ordering (IST, Stichprobe)
`next_seq_no`/`flush_counter`: `fetch_add(…, SeqCst)`; `in_flight_commits`: `load(Acquire)`; `FlushPurgeFence` und `publish_visibility/load_snapshot_tx` (Release/Acquire-Paar, Modell in Loom `DEC-16`); `WalSeal`-Flag `SeqCst`. Alle über `crate::sync::atomic` (Loom-umschaltbar). Änderung der Orderings nur mit Loom-Test.

### 4.3 Durability-/fsync-Barrieren
1. WAL: Frame (CRC + HMAC-Kette, `MFW3`) → Flusher-Task sammelt (`wal_flusher_window_micros`) → `write` → `fsync` → Ack an Commit. 2. SSTable: Datei schreiben → fsync Datei → Manifest-Eintrag (fsync je Eintrag) → Verzeichnis-fsync (`fsync::sync_parent_dir`, Windows: `Unsupported`, E20). 3. Manifest: append-only, `append_batch` atomar als Frame mit CRC32; Rollover bei `DEFAULT_ROLLOVER_THRESHOLD_BYTES`. 4. Löschung: `PendingDelete::remove_after_commit` (Pfade zuerst durable vormerken, dann löschen; `drain_pending` beim Start). 5. fsync-Fehler ⇒ Poison (`DEC-12`), nie „retry as success" (fsyncgate).
Recovery-Garantie: nach Crash entspricht der sichtbare Zustand = Manifest-Stand + gültiger WAL-Präfix (HMAC-Kette); Torn-Tail wird abgeschnitten.

### 4.4 Tenant-/Namespace-Isolation
`TenantScopedStorage<S>` setzt `TenantKeyCodec`-Präfix `t:<tenant>:`; Scans werden auf das Präfix begrenzt, Decode lehnt fremde/zu lange Segmentfolgen ab. Der rohe `LsmStorage` kennt keine Tenants (Erasure-Scopes arbeiten auf Rohschlüssel-Präfixen, `KeyPattern::Prefix`). Verantwortung für korrekte Wrapper-Nutzung liegt beim Konsumenten (Engine).

## 5. Interne Schnittstellen-Tabelle
| Komponente | Datei | Funktion/Trait (Signatur gekürzt) | Invarianten | Aufrufer im Crate |
|---|---|---|---|---|
| Commit-Einstieg | `lsm/ops/write.rs` | `pub(super) async fn commit(&LsmStorage, TxId) -> Result<()>` | `InFlightGuard` vor `commit_mutex`; Intent-Cleanup auf allen Pfaden | `lsm/ops.rs` (`StorageEngine::commit`) |
| Op-Vorbereitung | `lsm/ops/write.rs` | `prepare_commit_ops(&LsmStorage, TxId, &ops) -> Result<(wal_ops, mem_updates, first_seq)>` | Seq lückenlos je Commit; unter `commit_mutex` | `commit` |
| Single-Commit | `lsm/ops/write.rs` | `single_commit_path(storage, tx, wal, wal_ops, mem_updates, first_seq, stages)` | Rollback von HMAC-Kette bei Fehler | `commit` (`group_commit_window_micros==0`) |
| Gruppen-Commit | `lsm/group_commit.rs` | `execute_group_commit_append(..)`, `PendingCommitQueue`, `GroupCommitRequest`, `WalQueueGuard` | Queue unter `commit_mutex` geschlossen; Batch ≤ 1000 | `ops/write.rs` |
| Sichtbarkeit | `lsm/commit.rs` | `advance_visibility(&self, TxId)`; `fence::publish_visibility(&AtomicU64,u64)` / `load_snapshot_tx` | monoton; vor `sstables.push` im Flush (ADR-043) | Commit, Flush, Rollback |
| MemTable-Apply | `lsm/commit.rs` | `apply_mem_updates(..)` | nach WAL-fsync | Commit |
| Intent-Locks | `lsm/commit.rs` | `cleanup_intent_locks_for_tx(s)`, `clear_intent_locks_*` | Blatt-Mutex, Poison → `into_inner` | Commit, Rollback, Recovery |
| Backpressure | `lsm/commit.rs` | `apply_backpressure(&self)` | liest `pressure_rx`/`wal_queue_depth` | `put*` |
| WAL-Batch | `wal/hmac.rs` | `Wal::prepare_batch(Vec<(WalOp,u64)>) -> Result<(PreparedBatch,[u8;32])>`; `rollback_hmac(prev)` / `rollback_hmac_sync(prev)->bool` | Kette lückenlos; Rollback nur mit dem Wert vor `prepare` | Commit-Pfade |
| WAL-Append | `wal/io.rs` | `append_batch`, `try_append_batch`, `*_locked(TruncateGuard)`; `truncate`, `truncate_locked`, `lock_truncate()->TruncateGuard` | `*_locked` nur mit Guard (Typbeweis, kein Doppel-Lock); fsync-Fehler ⇒ Poison | Commit, Rollback, Flush |
| WAL-Flusher | `wal/flusher.rs` | `WalCommand`, `WalFlusherConfig`, `impl Wal` (Task) | bounded Channel `DEFAULT_WAL_QUEUE_CAPACITY=1024`; Poison per `compare_exchange(0,cause)` | `Wal::open_with_config` |
| WAL-Replay | `wal/replay.rs` | `replay`, `replay_stream`, `replay_from(seq)`, `replay_mmap*`, `scan_entries_mmap`; `trait ReplayProgressSink` | HMAC-Kette prüfen; mmap via `contextra_sys::mmap_readonly` | `lsm/recovery.rs` |
| Flush | `lsm/ops/compaction.rs` | `pub(super) async fn flush(&LsmStorage) -> Result<()>` | §3.3; nie unter `commit_mutex` aufrufen | `StorageEngine::flush`, `close`, `request_flush`-Task, Compaction-Loop |
| Rollback | `lsm/recovery.rs` | `rollback_to_tx(&self,TxId)`, `rollback_to_tx_locked(..)` | hält `commit_mutex`→`catalog`→`state`; `MIN_ENTRIES_FOR_SSTABLE_REBUILD=8` | Open, `StorageEngine::rollback_to_tx` |
| Lesepfad | `lsm/ops/read.rs` | `get`, `get_at_seq`, `scan_*`, `*_tracked` | MemTable → Immutables (neu→alt) → SSTables (neu→alt); `sstables` geklont, Lock frei | `lsm/ops.rs` |
| Scan-Merge | `lsm/scan.rs` | `collect_visible_entries<F>(..)`, `SstableScanMode` | `MAX_INTERNAL_MERGE_ENTRIES_FACTOR=8` begrenzt Merge-Menge | Lesepfad |
| Observer | `lsm/observer.rs` | `trait WalObserver`, `ObserverRegistry`, `AsyncObserverAdapter` | bounded, nicht-blockierend; Circuit-Breaker | Commit |
| Fence | `lsm/fence.rs` | `FlushPurgeFence::{enter_flush,leave_flush,enter_purge,leave_purge,is_*_active}` | Dekker: nie beide aktiv | Flush, Purge |
| Manifest | `manifest/core.rs` | `Manifest::{open,append,append_batch,load,reconstruct_valid_sstables,reconstruct_dead_sstables,extract_high_water_mark}` | fsync je Eintrag; Poison bei fsync-Fehler | Flush, Compaction, Recovery |
| SSTable-Schreiben | `sstable/builder.rs` | `SstableBuilder::{create_with_vfs,add,finish}`; `BlockBuilder` | Eingabe sortiert; V4; Bloom je Block+Datei | Flush, Compaction |
| SSTable-Lesen | `sstable/reader.rs` | `SstableReader::{open_with_vfs,get_at,stream}`; `BlockCache::{get,insert,evict_file}` | CRC je Block; Versionszweige ≥4/3/≥1/0 | Lesepfad, Compaction, Scanner |
| Compaction | `compaction/engine.rs` | `CompactionEngine::{maybe_compact_with_cancel,compact_range,merge_sstables_with_cancel,select_compaction_candidates,run_loop}` | `catalog_mutex` für Publish (`:416`); Retention über `SnapshotRegistry`-Floor; Erasure-Filter pro Eintrag | `lsm/ops/compaction.rs`, Hintergrund-Loop |
| Retention | `compaction/retention.rs` | `retain_key_versions<T,F>(entries, get_seq, floor_seq)` | behält jüngste Version ≤ floor + alle > floor | Compaction |
| Erasure-Kernel | `erasure/mod.rs` | `StoreErasureKernel::{open_early,register_collapse,pending_delete_*}`; `impl ErasureKernel` | Gate-Update nur per CoW-Snapshot; Journal vor Wirkung | `LsmStorage::open`, Engine (Port) |
| Purge | `erasure/purge_lsm.rs` | `purge_memtables`, `erase_compact_tick`, `erase_wal_cut`, `StoreDeps`, `StorePrivilegedReader`, `KernelStoreScanner` | `flush→commit→state→wal`; Fence `enter_purge` | Kernel-Tasks |
| Gate/Filter | `erasure/gate.rs`, `erasure/filter.rs` | `StoreGate::{snapshot,install_snapshot,set_fail_closed}`, `impl ReadGate`; `EraseFilter::decide(key, raw_seq, tombstone)->Decision` | Lock-frei lesbar (Arc-Snapshot) | Lesepfad, Compaction, Purge |
| Pending-Delete | `erasure/pending.rs` | `PendingDelete::{open,remove_after_commit,drain_pending,remaining,notify_handle}` | Pfad zuerst durable vormerken | Flush-Cleanup, Purge, Open |
| Journal/Ledger | `erasure/journal.rs`, `erasure/ledger.rs` | `Journal::{open,append_batch,compact,has_space_for,poison}`; `StoreLedger::{open,append,verify,is_corrupt}`; `validate_external_ledger_path` | Journal-Platzreserve (`contextra_sys::available_space`); Ledger-MAC via `contextra_crypto::ledger_mac` | Kernel |
| I/O-Seam | `io_seam.rs` | `StoreIo::{open,read_at,write_atomic,rename,sync_file,sync_parent_dir,sync_dir,copy_durable,…}`; `RealFs: Vfs` | alle Datei-I/O der Persistenzmodule laufen hierüber (Fault-/Crash-VFS-fähig) | wal, manifest, sstable, compaction, erasure, fsync |
| Druck | `system_pressure.rs` | `SystemPressureMonitor::{compute_pressure,run}` | Schwellen-Konstanten API.md §3.3 | Engine (extern), `LsmStorage::pressure_receiver` |
| Tenant | `tenant_codec.rs` | `TenantKeyCodec`, `TenantScopedStorage<S: StorageEngineHandle>` | Präfix `t:<tenant>:` | Engine (extern), `erasure` (Scope-Bau) |
