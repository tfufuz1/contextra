# SPEC-IMPL-DR1: Verbindliche Implementierungsspezifikation für Speicherkern (Single-Truth-8R), Durability, Sync-Concurrency, EU-Compliance-Krypto und Verifikation

Diese Spezifikation (`SPEC-IMPL-DR1`) legt den vollständigen, entscheidungsreifen und auslegungsfreien Bauplan für Teil 1 der Contextra-1.0-Produktionsreife auf Git HEAD `557a91ed5` (Stand 2026-12-22, Rust `1.89.0` stabil, `--locked`) fest [V]. Sie deckt die Ring-0- und Ring-1-Crates `contextra-types`, `contextra-ports`, `contextra-sys`, `contextra-crypto`, `contextra-store` sowie die Verifikations-Crates `contextra-testkit` und `tests/arch` über die Workstreams `WS-0`, `WS-3`, `WS-4`, `WS-5`, `WS-6` und den bedingten Anhang `Blob-V6` ab [V]. Alle Festlegungen folgen streng der normativen Rangordnung `docs/SPEC.md` (v10.2) > `docs/ENTSCHEIDUNGEN.md` (`D-180`–`D-211`) und `docs/SPEC-IMPL-8R.md` > `capabilities.toml` > `BACKLOG.md` > Bestandscode [V].

  

Gegenüber dem älteren Stand `82611d4` aus `docs/SPEC-IMPL-8R.md` erzwingt der verifizierte Stand am HEAD `557a91ed5` fünf verbindliche Korrekturen: Erstens verbietet `tests/arch/tests/graph_entfernung.rs:146` (`D-33`/`D-134`) das Crate `arc-swap` ausdrücklich, weshalb die Lese-Sichtzelle nicht über `arc-swap`, sondern 0-`unsafe` und Loom-/Shuttle-verifizierbar über `RankedRwLock<Arc<SuperVersion>, RANK_VIEW>` (`SuperVersionCell`) umgesetzt wird [V][D]. Zweitens erfordert die RUSTSEC-Lage (Stand Dezember 2026) zwingende Lockfile-Updates auf `serde_json >= 1.0.157` (`RUSTSEC-2026-0649`, `-0650`, `-0659`), `serde >= 1.0.230` (`1.0.229` yanked), `pin-project-lite >= 0.2.19` (`0.2.17` yanked), `curve25519-dalek >= 5.1.0` (`RUSTSEC-2026-0620`), `rustix >= 1.1.6` (`RUSTSEC-2026-0486`) und `bytes >= 1.12.2` (`RUSTSEC-2026-0007`), während `loom` auf dem tatsächlich publizierten `=0.7.2` statt des nicht existenten `0.7.3` gepinnt wird [Q][D]. Drittens klärt die Byte-Geometrie von `keys/subjects.kdb` den exakt `32 B` großen Null-Padding-Rest bei maximaler Slot-Belegung (`1.021 × 64 B = 65.344 B` innerhalb der `65.376 B`-Region) [D]. Viertens liegt die exakte False-Positive-Rate des 10-Bit-Cache-Line-Blocked-`subject_bloom` (512-Bit-Block, `k = 7`) unter Berücksichtigung der Poisson-Blocklast-Varianz bei `0,957 %` (`< 1,0 %`) statt `0,82 %` [Q][D]. Fünftens sind Teile von `B-548`, `B-103`, `B-152` (Teil A), `B-302` (`p = 4`) und `B-55c` am HEAD `557a91ed5` bereits eingespielt; jeder nachfolgende Patch setzt exakt auf dem verifizierten Bestandscode auf [V].

  

**Evidenz-Legende:** `[V]` im Repository-Code am HEAD `557a91ed5` verifiziert · `[Q]` externe Primärquelle / Standard / Advisory · `[D]` verbindliche Designfestlegung dieser Spezifikation.

  

---

## 1. Architektur-Baseline am HEAD 557a91ed5, Normenhierarchie und DR-1/DR-2-Nahtstellenvertrag

### 1.1 Verifizierter Ist-Stand und Abweichungen am HEAD 557a91ed5

Am HEAD `557a91ed5` umfasst `crates/contextra-store/src` exakt **50.681 Gesamt-LoC** in 99 Dateien (`442` `tokio`-Referenzen inkl. Tests, `409` `async fn`, `28` `use_mmap`/`memmap2`-Fundstellen) und überschreitet damit das verbindliche `Single-Truth-8R`-Codebudget von `<= 30.000 Prod-LoC` bzw. `<= 41.000 Gesamt-LoC` [V]. Zudem schlägt `python3 tools/ctx.py checks` am HEAD bei zwei von sechs Schritten fehl: `check-doku` meldet drei Befunde (`crates/contextra-store/BACKLOG.md:68` verweist auf die unregistrierte Kennung `D-91`, `docs/WORKSPACE_MAP.md` ist veraltet, und `B-504` trägt die unzulässige Evidenz `Kein Scrub im Store`), und `karte --check` meldet die veraltete Workspace-Karte [V].

  

Die folgende Delta-Matrix stellt den verifizierten Codebestand am HEAD `557a91ed5` den verbindlich verbleibenden DR-1-Arbeiten gegenüber, sodass Claude Opus 5.6 High weder bereits gelöste Teilpunkte wiederholt noch offene Defekte übersieht [V].

  

|**Bereich / Ticket**|**Bereits am HEAD `557a91ed5` vorhanden `[V]`**|**Verbleibende Lücke / verbindliche Festlegung in DR-1 `[D]`**|
|---|---|---|
|`ctx.py checks` (`W-01`)|`erasure_gates` (416 Dateien, 0 Verstöße), `check-faults`, `check-bench`, `check-git` grün|`D-91`-Verweis in `crates/contextra-store/BACKLOG.md:68` entfernen, `B-504`-Evidenz auf `Statisch geprüft` setzen, `generate_workspace_map.py` ausführen|
|`contextra-types` (`B-101`, `B-103`)|`CommitLane`, `IdempotencyKey`, `WallTrust`, `FusionMode`, `FfiStatusCode`, `SubjectId`, `RegisterId`, `ProfileId`, `RetentionClass`, `ObserveRejectReason::P0Overflow`, `ContextraError::UnsupportedFilesystem`, Kernkonstanten (`ERASE_RESERVE_MIN_*`, `MAX_FILE_BYTES_*`, `IO_ALIGN`, `GROUP_WINDOW_US_MAX`, `RELOCATE_DEAD_RATIO_BPS`)|Fehlende Varianten/Typen am Ende ergänzen (`size_of::<ContextraError>() <= 24` bleibt gewahrt): `ContextraError::Panic(Box<str>)`, `ContextraError::ReadOnlyFilesystem`, `ContextraError::ColdReloadRequiresDirectIo`; `EraseStage`, `DegradedCause`, `ErasureIoStage::QuarantineSyncDir`, `DekId(NonZeroU32)`, `KeyVersion(NonZeroU64)`, `ExpectedVersion`; Konstanten `TOMBSTONE_COMPACT_DENSITY_BPS`, `SPACE_PRESSURE_FREE_PCT`, `RELOCATE_PRESSURE_DEAD_RATIO_BPS`, `MAX_EINTR_RETRIES`, `SCRUB_INTERVAL_DAYS_*`, `SCRUB_RATE_MIB_S_*`|
|`contextra-ports` (`B-152`, `B-153`)|Teil A vorhanden: `KvRead`, `KvCursor`, `IndexCache`, `IndexCacheMeta`, `BackupSource`, `BootClock::boot_uuid`, `Vfs::{open_direct, advise_dontneed, advise_random, fs_class}`, `DurableView`, `CommitApplier::apply_view`|Teil B anlegen: `CommitHandle`, `CommitSink`, `EraseOutcome`, `KvCursor::advance_stoppable`; in `D-194`-Schritt 3 (`B-153`) `StorageEngine` (27 `BoxFuture`-Methoden), `KvPair`, `FrozenViews`, `FrozenCollectionView`, `BoxStream` und `futures-util` entfernen|
|`contextra-sys` (`B-202`, `B-204`)|`AlignedBuffer`, `open_direct_readonly`, `pread_aligned`, `fadvise_dontneed`, `fallocate_reserve`, `pwritev2_dsync`, `pwritev2_dontcache`, `write_all_durable` (mit `durable_flush_file(file, false)`), `boot.rs`, `fsclass.rs`|Neu anlegen: `vault.rs` (`LockedRegion`, `SysVaultError`, `may_depend_on = []` bleibt gewahrt), `capabilities.rs` (`KernelCapabilities::probe` inkl. `RawStatx`, `FALLOC_FL_WRITE_ZEROES`, `/proc/mounts` `data=journal`), `hardware_diag.rs` (`B-203`); `mmap.rs` und `memmap2` in `DR1-18` entfernen|
|`contextra-crypto` (`B-300`–`B-304`)|`KdfParams::DEFAULT` nutzt `p_cost = 4` (`78cf043d5`), `WECHSEL`-Mutex bei `change_passphrase`, vorallozierter `read_secret_bytes`-Puffer, `aead.rs` (`Domain`, `Aad`, `MAX_SEALS_PER_KEY = 1 << 30`)|Neu anlegen: `subject_keys.rs` (`keys/subjects.kdb`), `deletion_proof.rs` (Ed25519 `DeletionProofV4` `270 B`), `record_crypto.rs` (`CMT-4` + ortsunabhängige AAD), `KdfParams::MICRO`/`for_profile`/`validate_for_profile`, `fill_csprng`-Export; alle 7 `B-304`-Befunde schließen|
|`contextra-store` (`F-03`/`B-548`, `B-55c`)|`lsm/actor.rs` besitzt `shrink_write_buf` (`256 KiB`) und `prezero_sync_and_advise` mit `advise_dontneed`; `lsm/reserve.rs` nutzt `fallocate` + `sync_written`; `erasure/mod.rs` droppt `clock.read()` vor I/O|`io_seam/real_fs.rs` ruft rohes `self.file.sync_all()`/`sync_data()` außerhalb `contextra-sys` (`D-109`); `wal/mfw5.rs:926,999` nutzt `SystemClock` über `diagnose_monotonic_nanos()`; `lsm/actor.rs:394` speist `boot_random` aus `SeededRng`; `sstable/reader.rs:321` alloziert pro Chunk einen neuen `AlignedBuffer`; `lsm/engine.rs:249` hat `Notify`-Lost-Wakeup; `CSG2`/`ACT7`/`use_mmap`/`tokio`/`ahash`/`rand`/`txn/buffer.rs` aktiv|
|`SuperVersion`-Lesepfad (`G3`-Konflikt)|`tests/arch/tests/graph_entfernung.rs:146` verbietet `arc-swap` (`D-33`/`D-134`)|Kein `arc-swap` verwenden; stattdessen 0-`unsafe`, 3-Backend-kompatible `SuperVersionCell` auf `RankedRwLock<Arc<SuperVersion>, RANK_VIEW>` (`RANK_VIEW = 40`)|

### 1.2 Verbindliches Architektur-Zielbild Single-Truth-8R

Das Zielbild trennt die asynchrone Anwendungsschicht (Ring 3/4 mit `tokio`) über rein synchrone, dynamisch kompatible Port-Traits in Ring 0 (`contextra-ports`) vollständig vom synchronen `0-tokio`-Speicherkern in Ring 1 (`contextra-store`) [D]. Die folgende Architekturübersicht fixiert sämtliche Ringgrenzen, Thread-Zuständigkeiten, Persistenzdateien und die Compile-Time-Lock-Rangfolge als verbindliche Referenz für alle nachgelagerten Kapitel.

  

Diese strikte Vier-Schichten-Architektur beseitigt die drei strukturellen Wurzelursachen des Format-8-Altkerns in einem Zug [V][D]. Durch den vollständigen Wegfall von `CSG2` und `ACT7` entfallen sowohl die `B-511`-Manifest-Synchronisationsfehler zwischen parallelen Datei-Ketten als auch die `O(N)`-Segment-Vollkopie beim physischen Löschen (`137,91 s` und `+246 MiB` RSS bei 30.000 Dokumenten) [V]. Da Ring 1 keine Abhängigkeit auf `tokio` besitzt, kann kein blockierender Dateisystem-Syscall einen `tokio`-Worker-Thread in Ring 3 oder Ring 4 verhungern lassen [D]. Gleichzeitig entkoppelt der unveränderliche Ring-0-Port-Vertrag in `contextra-ports` und `contextra-types` die parallele Umsetzung von DR-2 (`contextra-engine`, `contextra-vector`, `contextra-text`, `contextra`), weil jede Vertragsänderung zwingend im `D-194`-Dreischritt (ergänzen → Aufrufer umstellen → Altes entfernen) erfolgt [V][D].

  

---

### 1.3 Korrekturen nach dem Code-Audit vom 2026-12-22 (gehen dem Rest dieses Dokuments vor)

Neun lesende Audits haben diesen Bauplan gegen den Code geprüft. Wo unten nichts anderes steht, ist die Evidenz **Statisch geprüft**; vor jeder Umsetzung zuerst den roten Test schreiben.

**Reihenfolge**

- Vektoren zuerst dauerhaft ablegen, dann aus dem RAM entfernen: `DR2-05` → `B-545` → Batch-Lesen und Flush ohne `raw` → `DR2-07` → `DR2-06`. In der alten Reihenfolge gehen Vektoren nach dem Kürzen des WAL verloren.
- `DR1-10` und `DR1-12` warteten gegenseitig aufeinander. `DR1-10` wird geteilt: Block-AAD, Nonce-Zufall, `preflight` und tote SSTables sofort; Rollback-Schutz nach `DR1-12`.
- Die Rot-Probe „0 Treffer für `tokio`/`ahash`/`rand`“ gehört zu `DR1-19`, nicht zu `DR1-17`.

**Korrekturen je Commit**

| Commit | Falsch oder fehlend | Es gilt |
|---|---|---|
| `DR1-02` | `real_fs.rs` ruft `fsync` angeblich an `contextra-sys` vorbei auf; die Bench-Punkte sind erledigt | Offen: Uhr in `wal/mfw5.rs` injizieren, `write_end`-Advise auf beiden Nullpfaden, kein `fsync` nach Poison in der Vornullung, Hintergrund-Tasks beim Beenden abwarten, Schreiblänge im Löschjournal prüfen |
| `DR1-02` (neu) | Nach `fsync`-Fehler und Neustart hängen neue Commits hinter Bytes, die nur im Page-Cache stehen | Gültigen Bereich des letzten WAL-Segments vor dem ersten Commit neu schreiben und syncen; Test `fsyncgate_quittung_nach_neustart_bleibt_lesbar` |
| `DR1-03` | `EraseStage` und `ExpectedVersion` gibt es schon in `contextra-engine`; `error_dto.rs` fehlt in der Dateiliste | In `contextra-types` additiv anlegen, Umzug später |
| `DR1-04` | `Box<dyn CommitHandle>` ist nicht `.await`-bar; `Arc<T>` leitet nur `submit` weiter; `EraseOutcome` ist in der Engine vergeben | `CommitHandle: Future<Output = CommitOutcome> + Send + Unpin`, alle Methoden weiterleiten, anderer Name |
| `DR1-05` | `tests/arch` verbietet `vault.rs`; auf Nicht-Linux fehlt `new`, `Drop` gibt nichts frei | Verbot im selben Commit entfernen, Speicher als Enum |
| `DR1-06` | `tmpfs` nimmt `O_DIRECT` an (**Verifiziert** auf Kernel 7.3.3); `ENOSPC` bricht `probe` ab; unlesbares `/proc/mounts` gilt als unbedenklich | `dio_supported` nur bei `fs_class == Local`; bei `ENOSPC`/`EROFS` konservative Werte; `data=journal` als `Option<bool>` |
| `DR1-07` | `boot_epoch` steht weder im Umschlag noch im Record: nach Neustart unlesbar. `key_epoch` ist mehrdeutig, Records sind im selben Subjekt tauschbar, der Zähler gilt je Instanz | Umschlagkopf `ver, dek_id, key_epoch, boot_epoch`; `key_epoch` = `created_epoch` des DEK; AAD mit Kopf und logischem Schlüssel; ein Zähler je Teilschlüssel; KDF-Grenze nur für neue Stores |
| `DR1-08` | Nullen des inaktiven Slots kann die einzige gültige Tabelle treffen; die Reihenfolge der Anker fehlt | Slot → `keys.hdr` → `MANIFEST` → Nullen; genullt wird erst, wenn der aktive Slot entschlüsselt und geprüft ist; `keys.hdr` = `MANIFEST` + 1 ist zulässig. **Offen:** Recovery-Slot (102 B fassen nur eine Umhüllung), Kante `crypto` → `sys` |
| `DR1-09` | Die Prüfung vertraut dem Schlüssel im Beleg; `verify_strict` prüft kein kanonisches A; der Code übersetzt nicht | Erwarteten Schlüssel und `store_id` als Parameter verlangen, `try_sign`, unzulässige Flag-Kombinationen ablehnen. **Offen:** Herkunft des Signaturschlüssels |
| `DR1-10` | `B-55c` Nr. 2 und 5 sind schon gelöst, der Patch zu Nr. 2 wäre ein Rückschritt | Beide streichen. SST-Version 6 = verschlüsselte Blöcke mit AAD aus Magic, Version, Klasse, Dateiname, Offset; Version 5 bleibt lesbar |
| `DR1-11` | Der Fassade fehlt `try_write`; zwei Konstanten ohne Nutzer | `src/sync.rs` erweitern statt ersetzen |
| `DR1-12` | Im Manifest fehlen `anchor_tag` (verschlüsselter Store öffnet nach WAL-Schnitt nicht) und `next_sst_id`; im Schema `generation`, `next_slot`, `TimeIndex`, Dokumentversion, `DocKey` in der Nutzlast | Alle aufnehmen. Felder von `SstManifestEntry` privat, Digest beim Schreiben bilden, Magic vor Hash prüfen, Größen begrenzen, `rename`-Fehler vergiftet |
| `DR1-13` | Tombstone-Alter ohne Boot-Epoche, `SpacePressure` unerreichbar, Trigger ohne Ende, Bloom real etwa 1,1 % (Simulation) | Epoche mitspeichern, Startbit aus der oberen Hälfte von `h2`, erledigte Dateien je Auftrag merken, SST-Version 7 für den Trailer |
| `DR1-14` | Als ein Commit nicht umsetzbar | Schritte: `use_mmap` entfernen; `finish` liefert Digest und Witness; doppelt schreiben; Katalog aus KV aufbauen und gegen `ACT7`/`CSG2` vergleichen; Manifest umschalten; Altschreiber abschalten; gehashte Schlüssel gemeinsam mit der Engine |
| `DR1-15` | `RankedMutex` ist umgehbar, weil der Guard kein `Drop` hat; doppeltes `with_root` ist nur zur Laufzeit erkennbar (beides **Verifiziert** mit `rustc` 1.89) | Leeres `impl Drop` für alle Guards, `wait`/`wait_timeout` ergänzen, Rangtabelle um die fehlenden Locks erweitern |
| `DR1-16` | `CommitTicket` übersetzt nicht (E0614, **Verifiziert**); erneutes `poll` meldet nach `Committed` ein `Rejected` | `match &mut guard.waker`; Ergebnis merken; alten Waker außerhalb der Sperre freigeben |
| `DR1-18` | `contextra-vector/src/persistence/source.rs` nutzt `mmap` aus `contextra-sys` | Zuerst `DR2-12` |
| `DR1-21` | `B-528` prüft nur eine nackte `CrashVfs`-Datei; `iso.sh` überschreibt ein äußeres `MemoryMax` | Zyklen gegen `LsmStorage` fahren, `ISO_MEM=6G` setzen |

**Vektorablage (`B-545`), entschieden:** eigener Schlüssel neben dem Record, nicht im `ChunkRecord` (DR2 §2.3 ist insoweit überholt), damit Treffer ohne Vektor gelesen werden. Bis `STORE_FORMAT = 8R` heißt er `t:{t}:c:{c}:g:{g}:v:{slot_be32}`, danach `0x05/0x02`. Record und Vektor stehen immer im selben Löschauftrag, sonst bliebe der Vektor nach `Purged` lesbar und wäre nicht mehr auffindbar.

**Grenze der Löschzusage:** Das Überschreiben von Schlüsseln garantiert auf SSD, CoW- und Journal-Dateisystemen keine Vernichtung (`docs/SPEC.md` §9.2). `CRYPTO_ERASED` ohne `HW_ROOT_BACKED` darf nicht mehr behaupten.

**Befehl:** richtig ist `cargo deny --locked check`, nicht `cargo deny check --locked`.

### 1.4 Addendum: Stand vom 2026-12-24

- Diese Spezifikation wurde am HEAD `557a91ed5` geschrieben; der Code steht bei `ee6071576` (rund 200 Commits weiter). Zeilennummern, Ist-Befunde und LoC-Angaben sind vor Gebrauch neu zu prüfen.
- Normativ ist `docs/SPEC.md` v10.3, das Entscheidungsregister reicht bis `D-228`. Bei Widerspruch gehen sie vor.
- Stand je Commit und Wellenplan: Wurzel-`BACKLOG.md`, „Wellen-Protokoll“ und „Stand der Arbeitspakete“. Die Löschkette (`D-224`) geht der Reihenfolge in §8 vor; Arbeitsbäume nach `D-228`.

---
## 2. Single-Truth-8R Store-Reduktion, PII-freies SST-KV-Schema, Atomares MANIFEST v3 und F-03-Fix-Katalog (Paket A)

### 2.1 Exakte Migrations- und Löschmatrix im D-194-Dreischritt

Der Rückbau der Format-8-Doppelpersistenz (`CSG2`, `ACT7`, `segment_merge`, `purge_segments`, `use_mmap`, `txn/buffer.rs`) erfolgt in drei strikt getrennten Stufen (`[S1]` Ergänzen, `[S2]` Umstellen, `[S3]` Entfernen) [V][D]. Kritische Voraussetzung für die Abschaffung von `CSG2` ist das Schließen von `B-545`: Am HEAD enthält `ChunkRecord` (`crates/contextra-store/src/record.rs:77`) keinen Vektor, `WalOp::PutVector` hat keinen KV-Schlüssel (`record.rs:155,179`), und Vollpräzisions-`f32`-Vektoren liegen ausschließlich in `CSG2`-Segmenten (`csg2.rs:562`) [V]. In `Single-Truth-8R` werden `f32`-Vektoren deterministisch unter Präfix `0x05` mit `subkind = 0x02` direkt neben dem zugehörigen `ChunkRecord` (`subkind = 0x01`) in `SSTable V5` abgelegt [D]. Damit liest `StoreRescoreReader` (`B-717`) Top-`3·k`-Vollpräzisionsvektoren per QD4-Prefetch direkt aus `SSTable V5`, ohne Text-Payloads laden oder `CSG2` weiterbetreiben zu müssen [D].

  

Die folgende Migrations- und Löschmatrix ordnet jede betroffene Datei aus den HEAD-Inventaren [V] exakt ihrem Zielstatus und `D-194`-Schritt zu, während `txn/pins.rs` (`SnapshotRegistry`) als MVCC-Pinning-Kern vollständig erhalten bleibt [D]:

  

|**Datei / Fundstellengruppe (`HEAD 557a91ed5`)**|**Ist-LoC `[V]`**|**Zielstatus in `8R` `[D]`**|**`D-194`-Dreischritt & Auswirkung auf DR-2**|
|---|---|---|---|
|`crates/contextra-store/src/csg2.rs`|1.198|**Löschen** (`DR1-18`)|`[S1]` `index_cache.rs` + Präfix `0x05`/`subkind 0x02` anlegen; `[S2]` `engine`/`vector`/`text` auf `IndexCache` + `KvRead` umstellen; `[S3]` Datei + `pub mod csg2;` in `lib.rs:65` entfernen|
|`crates/contextra-store/src/lsm/ops/segment_merge.rs`|408|**Löschen** (`DR1-18`)|`[S2]` `MergeJob`-Feld aus `FlushCtx` (`lsm/ops/compaction.rs`) und `LsmStorage::force_segment_merge` ablösen; `[S3]` Datei und `lsm/tests/segment_merge_tests.rs` (`965` LoC) löschen|
|`crates/contextra-store/src/lsm/ops/segment_restore.rs`|299|**Löschen** (`DR1-18`)|`[S2]` `lsm/recovery.rs:744` stellt abgeleitete Indizes nicht mehr aus `CSG2` her; Engine nutzt `IndexCache` (`Z-9`); `[S3]` Datei löschen|
|`crates/contextra-store/src/erasure/purge_segments.rs`|484|**Löschen** (`DR1-18`)|`[S1]` `compaction/fade.rs` + `sstable/fade_footer.rs` einführen; `[S2]` `erasure/mod.rs:1861` (`erase_segment_layers`) auf FADE-SST-Purge + `IndexCache::invalidate` umstellen; `[S3]` Datei löschen|
|`crates/contextra-store/src/lsm/catalog_state.rs`|1.079|**Löschen** (`DR1-18`)|`[S1]` `lsm/catalog_kv.rs` anlegen, `SourceRecord`/`SourceState` dort exportieren; `[S2]` `lsm/actor.rs`, `lsm/recovery.rs`, `lsm/ops/cutover.rs`, `erasure/mod.rs:330` auf `catalog_kv` umstellen; `[S3]` `catalog_state.rs` (`ACT7`) löschen|
|`crates/contextra-store/src/segments.rs`|120|**Löschen** (`DR1-18`)|`[S2]` Re-Export `contextra_engine::DEFAULT_ERASE_RESERVE_BYTES` (`crates/contextra-engine/src/lib.rs`) und `contextra` direkt auf `contextra_types::ERASE_RESERVE_MIN_BASE` umstellen; `[S3]` `segments.rs` löschen|
|`crates/contextra-store/src/txn/buffer.rs`|1.465|**Löschen** (`DR1-19`, `B-153`)|`[S2]` Alle Legacy-`put`/`delete`/`commit`-Aufrufer auf `CommitSink::submit` umstellen; `[S3]` `txn/buffer.rs` und `tests/txn/campaign_cov_tx_buffer_reap.rs` löschen|
|`crates/contextra-store/src/txn/pins.rs`|1.947|**Erhalten** (0-`tokio`, `RankedMutex`)|`SnapshotRegistry`, `SnapshotGuard`, `pin_current`, `gc_horizon`, `revoke_covering_report`, `reap_expired` bleiben Kernbestandteil; interne `active`-Sperre auf `RankedMutex<..., RANK_PINS>` (`RANK = 60`) umstellen|
|Alle 28 `use_mmap`/`memmap2`-Stellen (8 Dateien in `store` + `contextra-sys/src/mmap.rs`)|~310|**Löschen** (`DR1-14`/`DR1-18`)|Entfernen aus `lsm/config.rs:73,130`, `sstable/reader.rs:246,253,257,283,512,525`, `compaction/engine.rs:225,272,292,601`, `erasure/purge_lsm.rs:54,389,571`, `erasure/quarantine.rs:100`, `lsm/ops/compaction.rs:633`, `lsm/ops/cutover.rs:367`, `lsm/recovery.rs:288..1254`, `sstable/tests.rs:968`; danach `memmap2` aus `contextra-sys/Cargo.toml` und Workspace `Cargo.toml` entfernen|
|`crates/contextra-store/src/manifest/{core,entry,recovery,rollover,state,tests}.rs`|3.886|**Ersetzen** (`DR1-12`–`DR1-18`)|`[S1]` `manifest/v3.rs` + `manifest/tests_v3.rs` anlegen; `[S2]` `lsm/recovery.rs` + `lsm/ops/compaction.rs` + `lsm/commit_actor.rs` auf `ManifestV3` umstellen; `[S3]` alte CMAN-v1/v2-Dateien löschen|
|`crates/contextra-store/src/file_ledger.rs`|189|**Verschlanken** (`DR1-18`)|`CSG2`-Prüfung (`file_ledger.rs:101`) entfernen; prüft `INV-MANIFEST-FILES` für `SSTable V5`, `MANIFEST` v3 und `IndexCache` (`Kind 4`)|

### 2.2 PII-freies SST-KV-Katalogschema (lsm/catalog_kv.rs)

Um `B-500` (Klartext-`DocKey` in `ACT7` und Katalog-Präfixen) rückstandslos zu schließen und gleichzeitig deterministische, lexikografisch gruppierte Bereichsscans (Single-Pass-Rebuild in `Engine::open` und `StoreRescoreReader`) bereitzustellen, ersetzt `crates/contextra-store/src/lsm/catalog_kv.rs` das bisherige Text-Präfixschema (`t:{tenant}:c:{col}:dm:{doc_key}` in `record.rs` [V]) vollständig durch Big-Endian-kodierte Binärschlüssel unter den reservierten Präfixbytes `0x01`–`0x06` [D].

  

Ein `DocKey` (etwa Dateipfad, Kundenkennung oder E-Mail-Adresse) erscheint niemals im Klartext in einem SSTable-Schlüssel, im Katalog oder im Erasure-Journal [V][D]. Die Hash-Ableitung erfolgt über einen domänengetrennten 32-Byte-Schlüssel `catalog_mac_key`: Bei aktiviertem Ruheschutz gilt `catalog_mac_key = HKDF-SHA256-Expand(Store-DEK, b"contextra/catalog-key-hash/v1")`; im unverschlüsselten Betrieb gilt `catalog_mac_key = BLAKE3_derive_key("contextra/catalog-key-hash-unencrypted/v1", &store_id)` (instanzspezifisch gebunden an die 16-Byte-`store_id` aus `MANIFEST` v3, sodass Schlüssel zwischen zwei Stores unkorrelierbar bleiben) [D]. Der 32-Byte-Hash eines Dokumentschlüssels ist strikt längenpräfigiert: `keyed_doc_hash = BLAKE3_keyed(catalog_mac_key, b"CTX-DOCKEY-V1" |

  

| tenant_be64 |

| col_be32 |

| (doc_key.len() as u32).to_be_bytes() |

| doc_key.as_bytes())` [D].

  

|**Präfix**|**Name & Zweck**|**Exaktes Key-Layout (Big-Endian)**|**Key-Länge**|**Payload-Versionierung & Verschlüsselung**|
|---|---|---|---|---|
|`0x01`|Systemmetadaten (`subject_id == 0`)|`0x01 \| key_id: u16be \| sub_id: u64be`|`11 B`|`ver: u8 (=1) \| canonical_body`; geschützt mit `Store-DEK` (bei verschlüsseltem Store) [D]|
|`0x02`|Collection-Definition & `ModelFingerprint`|`0x02 \| tenant_id: u64be \| col_id: u32be \| meta_kind: u8` (`1=Def`, `2=Fingerprint`) bzw. `0x02 \| tenant_id: u64be \| 0u32be \| 3u8 \| name_hash[32]`|`14 B` bzw. `46 B`|`ver: u8 (=1) \| canonical_body`; `meta_kind = 3` bildet `BLAKE3_keyed(catalog_mac_key, name)` → `col_id`, Collection-Name selbst nur im verschlüsselten `Def`-Payload [D]|
|`0x03`|`SourceRecord` (`Active`/`Retired`/`Purged`, ABA-sicher)|`0x03 \| tenant_id: u64be \| col_id: u32be \| keyed_doc_hash: [u8; 32]`|`45 B`|`ver: u8 (=1) \| state: u8 \| gen_id: u64be \| last_commit_seq: u64be \| subject_id: u64be \| slot_count: u32be \| slots: [u32be]`; Payload unter `Store-DEK` [D]|
|`0x04`|`DocumentManifest` (FCW via `KeyVersion = CommitSeq`)|`0x04 \| tenant_id: u64be \| col_id: u32be \| keyed_doc_hash: [u8; 32]`|`45 B`|`ver: u8 (=1) \| subject_id: u64be \| dek_id: u32be \| key_epoch: u64be \| RecordEnvelope(AES-256-GCM-SIV + CMT-4)` unter `Subject-DEK`/`Doc-DEK`/`Hold-DEK` [D]|
|`0x05`|`ChunkRecord` (`0x01`) & Vollpräzisions-`f32`-Vektor (`0x02`, `B-545`)|`0x05 \| tenant_id: u64be \| col_id: u32be \| gen_id: u64be \| slot_id: u32be \| subkind: u8`|`26 B`|`subkind = 0x01`: `ver: u8 (=1) \| RecordEnvelope(ChunkRecord)`; `subkind = 0x02`: `ver: u8 (=1) \| dim: u32le \| RecordEnvelope(f32_le_bytes)` unter identischem DEK [D]|
|`0x06`|Sichtbarkeit & Slot-Tombstones (`VisTable`-Basis für `Z-9`)|`0x06 \| tenant_id: u64be \| col_id: u32be \| gen_id: u64be \| slot_id: u32be`|`25 B`|Exakt `16 B` fester Wert: `ins_seq: u64le \| ret_seq: u64le` (`0` = aktiv, `> 0` = retired; 0 `u64::MAX`-Sentinels, konform mit `D-94`) [D]|

**Migration und Fail-Closed-Ablehnung von** **`MANIFEST`** **v1/v2 (****`INV-MIG-1`****):** `ManifestV3::inspect_store_format` prüft das Datenverzeichnis beim Öffnen rein lesend [D]. Trifft der Prüfer auf `MANIFEST` mit Magic `b"MFMN"` (v1), auf `b"CMAN"` mit Version `< 3` (v2), auf fehlendes `INCOMPAT_SINGLE_TRUTH_8R = 0x0001` oder auf Legacy-WAL-Header (`MFW2`/`3`/`4`), bricht `open()` vor jeder Dateisystem-Mutation mit `Err(ContextraError::UnsupportedStoreVersion { found })` ab [V][D]. Eine In-Place-Migration ist verboten; eine Übernahme erfolgt ausschließlich Side-by-Side (`contextra migrate --from <alt> --to <neu>`, unveränderte Quelle, Abschlussmarker `MIGRATION_COMPLETE` + `fdatasync` + `sync_dir`) [V].

  

```rust
// crates/contextra-store/src/lsm/catalog_kv.rs
#![forbid(unsafe_code)]

use contextra_types::{
    CatalogColId, ChunkSlot, CommitSeq, ContextraError, DocKey, GenerationId, Result, TenantId,
};

pub const PFX_SYSTEM: u8 = 0x01;
pub const PFX_COLLECTION: u8 = 0x02;
pub const PFX_SOURCE: u8 = 0x03;
pub const PFX_DOC_MANIFEST: u8 = 0x04;
pub const PFX_CHUNK: u8 = 0x05;
pub const PFX_VISIBILITY: u8 = 0x06;

pub const COL_META_DEF: u8 = 0x01;
pub const COL_META_FINGERPRINT: u8 = 0x02;
pub const COL_META_NAME_MAP: u8 = 0x03;

pub const CHUNK_SUBKIND_RECORD: u8 = 0x01;
pub const CHUNK_SUBKIND_VECTOR_F32: u8 = 0x02;
pub const VIS_VALUE_LEN: usize = 16;

/// Berechnet den PII-freien 32-Byte-Hash eines Dokumentschlüssels (`B-500`).
#[must_use]
pub fn keyed_doc_hash(
    catalog_mac_key: &[u8; 32],
    tenant: TenantId,
    col: CatalogColId,
    doc_key: &DocKey,
) -> [u8; 32] {
    let mut hasher = blake3::Hasher::new_keyed(catalog_mac_key);
    hasher.update(b"CTX-DOCKEY-V1");
    hasher.update(&tenant.as_u64().to_be_bytes());
    hasher.update(&col.as_u32().to_be_bytes());
    let dk = doc_key.as_bytes();
    let dk_len = u32::try_from(dk.len()).unwrap_or(u32::MAX);
    hasher.update(&dk_len.to_be_bytes());
    hasher.update(dk);
    *hasher.finalize().as_bytes()
}

/// Kodiert einen `0x01`-Systemmetadaten-Schlüssel (11 B).
#[must_use]
pub fn encode_system_key(key_id: u16, sub_id: u64) -> [u8; 11] {
    let mut out = [0u8; 11];
    if let Some(b) = out.get_mut(0) {
        *b = PFX_SYSTEM;
    }
    if let Some(s) = out.get_mut(1..3) {
        s.copy_from_slice(&key_id.to_be_bytes());
    }
    if let Some(s) = out.get_mut(3..11) {
        s.copy_from_slice(&sub_id.to_be_bytes());
    }
    out
}

/// Kodiert einen `0x02`-Collection-Definitions- oder Fingerprint-Schlüssel (14 B).
#[must_use]
pub fn encode_collection_meta_key(tenant: TenantId, col: CatalogColId, meta_kind: u8) -> [u8; 14] {
    let mut out = [0u8; 14];
    if let Some(b) = out.get_mut(0) {
        *b = PFX_COLLECTION;
    }
    if let Some(s) = out.get_mut(1..9) {
        s.copy_from_slice(&tenant.as_u64().to_be_bytes());
    }
    if let Some(s) = out.get_mut(9..13) {
        s.copy_from_slice(&col.as_u32().to_be_bytes());
    }
    if let Some(b) = out.get_mut(13) {
        *b = meta_kind;
    }
    out
}

/// Kodiert einen PII-freien `0x02`-Collection-Namen-zu-ID-Schlüssel (46 B).
#[must_use]
pub fn encode_collection_name_map_key(
    catalog_mac_key: &[u8; 32],
    tenant: TenantId,
    name: &str,
) -> [u8; 46] {
    let mut hasher = blake3::Hasher::new_keyed(catalog_mac_key);
    hasher.update(b"CTX-COLNAME-V1");
    hasher.update(&tenant.as_u64().to_be_bytes());
    hasher.update(name.as_bytes());
    let name_hash = hasher.finalize();

    let mut out = [0u8; 46];
    if let Some(b) = out.get_mut(0) {
        *b = PFX_COLLECTION;
    }
    if let Some(s) = out.get_mut(1..9) {
        s.copy_from_slice(&tenant.as_u64().to_be_bytes());
    }
    if let Some(s) = out.get_mut(9..13) {
        s.copy_from_slice(&0u32.to_be_bytes());
    }
    if let Some(b) = out.get_mut(13) {
        *b = COL_META_NAME_MAP;
    }
    if let Some(s) = out.get_mut(14..46) {
        s.copy_from_slice(name_hash.as_bytes());
    }
    out
}

/// Kodiert einen `0x03`-`SourceRecord`- oder `0x04`-`DocumentManifest`-Schlüssel (45 B, 0 PII).
#[must_use]
pub fn encode_hashed_doc_key(
    prefix: u8,
    tenant: TenantId,
    col: CatalogColId,
    doc_hash: &[u8; 32],
) -> [u8; 45] {
    let mut out = [0u8; 45];
    if let Some(b) = out.get_mut(0) {
        *b = prefix;
    }
    if let Some(s) = out.get_mut(1..9) {
        s.copy_from_slice(&tenant.as_u64().to_be_bytes());
    }
    if let Some(s) = out.get_mut(9..13) {
        s.copy_from_slice(&col.as_u32().to_be_bytes());
    }
    if let Some(s) = out.get_mut(13..45) {
        s.copy_from_slice(doc_hash);
    }
    out
}

/// Kodiert einen `0x05`-Chunk- oder Vollpräzisions-Vektorschlüssel (26 B).
#[must_use]
pub fn encode_chunk_key(
    tenant: TenantId,
    col: CatalogColId,
    gen: GenerationId,
    slot: ChunkSlot,
    subkind: u8,
) -> [u8; 26] {
    let mut out = [0u8; 26];
    if let Some(b) = out.get_mut(0) {
        *b = PFX_CHUNK;
    }
    if let Some(s) = out.get_mut(1..9) {
        s.copy_from_slice(&tenant.as_u64().to_be_bytes());
    }
    if let Some(s) = out.get_mut(9..13) {
        s.copy_from_slice(&col.as_u32().to_be_bytes());
    }
    if let Some(s) = out.get_mut(13..21) {
        s.copy_from_slice(&gen.as_u64().to_be_bytes());
    }
    if let Some(s) = out.get_mut(21..25) {
        s.copy_from_slice(&slot.as_u32().to_be_bytes());
    }
    if let Some(b) = out.get_mut(25) {
        *b = subkind;
    }
    out
}

/// Kodiert einen `0x06`-Sichtbarkeitsschlüssel (25 B) und den 16-B-Wert (0 `u64::MAX`-Sentinels).
#[must_use]
pub fn encode_visibility_kv(
    tenant: TenantId,
    col: CatalogColId,
    gen: GenerationId,
    slot: ChunkSlot,
    ins_seq: CommitSeq,
    ret_seq: Option<CommitSeq>,
) -> ([u8; 25], [u8; VIS_VALUE_LEN]) {
    let mut key = [0u8; 25];
    if let Some(b) = key.get_mut(0) {
        *b = PFX_VISIBILITY;
    }
    if let Some(s) = key.get_mut(1..9) {
        s.copy_from_slice(&tenant.as_u64().to_be_bytes());
    }
    if let Some(s) = key.get_mut(9..13) {
        s.copy_from_slice(&col.as_u32().to_be_bytes());
    }
    if let Some(s) = key.get_mut(13..21) {
        s.copy_from_slice(&gen.as_u64().to_be_bytes());
    }
    if let Some(s) = key.get_mut(21..25) {
        s.copy_from_slice(&slot.as_u32().to_be_bytes());
    }

    let mut val = [0u8; VIS_VALUE_LEN];
    if let Some(s) = val.get_mut(0..8) {
        s.copy_from_slice(&ins_seq.as_u64().to_le_bytes());
    }
    let ret_wire = ret_seq.map_or(0u64, CommitSeq::as_u64);
    if let Some(s) = val.get_mut(8..16) {
        s.copy_from_slice(&ret_wire.to_le_bytes());
    }
    (key, val)
}

/// Dekodiert einen 16-Byte-`0x06`-Sichtbarkeitswert fail-closed.
pub fn decode_visibility_value(bytes: &[u8]) -> Result<(u64, Option<u64>)> {
    let arr: &[u8; VIS_VALUE_LEN] = bytes
        .try_into()
        .map_err(|_| ContextraError::Serialization("visibility value must be 16 bytes".into()))?;
    let (ins_b, ret_b) = arr.split_at(8);
    let ins_raw = u64::from_le_bytes(
        ins_b
            .try_into()
            .map_err(|_| ContextraError::Serialization("ins_seq slice".into()))?,
    );
    let ret_raw = u64::from_le_bytes(
        ret_b
            .try_into()
            .map_err(|_| ContextraError::Serialization("ret_seq slice".into()))?,
    );
    if ins_raw == 0 {
        return Err(ContextraError::Serialization(
            "visibility ins_seq must be non-zero".into(),
        ));
    }
    if ret_raw != 0 && ret_raw < ins_raw {
        return Err(ContextraError::Serialization(
            "visibility ret_seq precedes ins_seq".into(),
        ));
    }
    Ok((ins_raw, (ret_raw != 0).then_some(ret_raw)))
}
```

### 2.3 Atomares MANIFEST v3 (manifest/v3.rs) und Compile-Time-DurableFileWitness (INV-PUB-1)

Jede Veröffentlichung erzeugt eine vollständige, selbstverifizierende `MANIFEST`-Datei unter atomarem Generationen-Rollover (`MANIFEST.{gen:016x}.tmp` → `pwrite` → `fdatasync` → `rename("MANIFEST")` → `sync_dir`) [D]. Es existiert kein Append-Only-Manifest-Log mit Torn-Tail-Truncation mehr; jede Datei ist als Ganzes durch `mac_m` und `hash_h` authentifiziert [D]. Die Byte-Summen jedes Abschnitts sind exakt verifiziert (`64 B` Header, `64 B` Anchor, `128 B` je `SstManifestEntry`, `64 B` Trailer):

  

|**Abschnitt**|**Offset (Bytes)**|**Größe**|**Feldname & Typ**|**Verbindliche Semantik & Validierung**|
|---|---|---|---|---|
|**Fixed Header** (`64 B`)|`0..8`|8|`magic: [u8; 8]`|Konstant `*b"CMAN0003"`; jedes andere Magic (`MFMN`, `CMAN` v2) → `UnsupportedStoreVersion`|
||`8..12`|4|`store_format: u32le`|Konstant `8` (`STORE_FORMAT`)|
||`12..16`|4|`manifest_version: u32le`|Konstant `3` (`CURRENT_MANIFEST_VERSION`)|
||`16..24`|8|`generation: u64le`|Streng monoton steigend (`>= 1`) je atomarer Publikation|
||`24..40`|16|`store_id: [u8; 16]`|Zufällige, unveränderliche Store-UUID aus CSPRNG (`!= [0; 16]`)|
||`40..44`|4|`profile_id: u32le`|`ProfileId::try_from(raw)` (`1=Micro, 2=Edge, 3=Standard, 4=Regulated`)|
||`44..48`|4|`incompat_flags: u32le`|Unbekannte gesetzte Bits → fail-closed `UnsupportedStoreVersion`: `0x0001` `SINGLE_TRUTH_8R` (Pflicht), `0x0002` `ENCRYPTED`, `0x0004` `SUBJECT_DEK`, `0x0008` `FADE_COMPACTION`, `0x0010` `BLOB_V6_ACTIVE`, `0x0020` `LATEST_VALUE_REG`|
||`48..56`|8|`visible_seq: u64le`|Letzte im Manifest abgedeckte `CommitSeq` (`>= wal_checkpoint_seq`)|
||`56..64`|8|`erased_through_seq: u64le`|Höchste vollständig `Purged`-bereinigte Sequenz|
|**Anchor Block** (`64 B`)|`64..72`|8|`wal_checkpoint_seg_id: u64le`|Erste noch abzuspielende `MFW5`-Segment-ID|
||`72..80`|8|`wal_checkpoint_offset: u64le`|Byte-Offset im Segment `wal_checkpoint_seg_id` (`>= 24`)|
||`80..88`|8|`wal_checkpoint_seq: u64le`|`CommitSeq` am WAL-Checkpoint-Anker|
||`88..96`|8|`boot_epoch: u64le`|Monotone Boot-Epoche (erhöht sich bei neuer `boot_id` oder `CLOCK_BOOTTIME`-Rücksprung)|
||`96..112`|16|`last_boot_id: [u8; 16]`|Letzte Kernel-UUID aus `/proc/sys/kernel/random/boot_id` (`[0; 16]` außerhalb Linux)|
||`112..120`|8|`epoch_kek_id: u64le`|Aktive Schlüssel-Epoche (Rollback-Bindung an `keys/subjects.kdb` und `keys.hdr` v2)|
||`120..124`|4|`sst_entry_count: u32le`|Anzahl `SstManifestEntry`-Datensätze (`N <= 65_536`)|
||`124..128`|4|`ext_tlv_count: u32le`|Anzahl Extension-TLVs (`M <= 4_096`)|
|**SST-Tabelle** (`N × 128 B`)|`128 .. 128+128N`|`128` je Eintrag|`SstManifestEntry`|`0..8` `sst_id: u64le` (`sst-{id:016x}.sst`, nie wiederverwendet), `8` `level: u8` (`0..=3`), `9` `flags: u8` (`0x01=HAS_FADE1`, `0x02=ENCRYPTED_V5_AAD`), `10..12` `reserved: u16 (=0)`, `12..16` `tombstone_count: u32le`, `16..24` `file_len: u64le`, `24..32` `min_seq: u64le`, `32..40` `max_seq: u64le`, `40..48` `min_tombstone_seq: u64le`, `48..56` `oldest_tombstone_boot_ns: u64le`, `56..88` `blake3_digest: [u8; 32]`, `88..108` `min_key_prefix: [u8; 20]`, `108..128` `max_key_prefix: [u8; 20]`|
|**Extension-TLVs**|variabel|`8 + len` je TLV|`tag: u16le \| flags: u16le \| len: u32le \| val[len]`|Streng aufsteigende Tag-Reihenfolge (`0x0001` `IndexCacheRef`, `0x0002` `BlobV6FileEntry`, `0x0003` `LatestValueRegister`, `0x0004` `PendingDeleteEntry`); unbekanntes Tag mit `flags & 0x0001 != 0` → fail-closed `UnsupportedStoreVersion`|
|**Trailer** (`64 B`)|`EOF-64..EOF-32`|32|`mac_m: [u8; 32]`|Verschlüsselt: `BLAKE3_keyed(manifest_mac_key, body[0..EOF-64])` mit `manifest_mac_key = HKDF-Expand(Store-DEK, b"CTX-MAN-MAC-V3")`; unverschlüsselt: `[0u8; 32]`|
||`EOF-32..EOF`|32|`hash_h: [u8; 32]`|`BLAKE3-256(file[0..EOF-32])` (deckt Header, Anchor, SST-Tabelle, TLVs und `mac_m`)|

Die Invariante `INV-PUB-1` verhindert auf Typebene, dass eine SSTable in `MANIFEST` v3 aufgenommen wird, bevor Dateiinhalt (`fdatasync`/`sync_all`) UND Verzeichniseintrag (`sync_dir`) dauerhaft gesichert sind [V][D]. `DurableFileWitness` besitzt ausschließlich private Felder, kein `Clone` und kein `Default`, und sein einziger Produktionskonstruktor `seal_tmp_into_final` führt exakt diese Kette aus. Jeder Aufruf von `ManifestV3::publish` schreibt `MANIFEST.{gen:016x}.tmp`, ruft `sync_all`, benennt atomar auf `MANIFEST` um, ruft `sync_dir` auf und vergiftet den Store bei jedem `EIO` oder `is_replaced_sync_open`-Fehler sofort über `fsyncgate` [D].

  

```rust
// crates/contextra-store/src/manifest/v3.rs
#![forbid(unsafe_code)]

use std::path::{Path, PathBuf};

use contextra_ports::{Vfs, VfsOpenOptions};
use contextra_types::{ContextraError, PoisonCauseKind, ProfileId, Result};

pub const MANIFEST_V3_MAGIC: [u8; 8] = *b"CMAN0003";
pub const STORE_FORMAT_8R: u32 = 8;
pub const MANIFEST_VERSION_3: u32 = 3;

pub const INCOMPAT_SINGLE_TRUTH_8R: u32 = 0x0001;
pub const INCOMPAT_ENCRYPTED: u32 = 0x0002;
pub const INCOMPAT_SUBJECT_DEK: u32 = 0x0004;
pub const INCOMPAT_FADE_COMPACTION: u32 = 0x0008;
pub const INCOMPAT_BLOB_V6_ACTIVE: u32 = 0x0010;
pub const INCOMPAT_LATEST_VALUE_REG: u32 = 0x0020;
pub const INCOMPAT_KNOWN_MASK: u32 = INCOMPAT_SINGLE_TRUTH_8R
    | INCOMPAT_ENCRYPTED
    | INCOMPAT_SUBJECT_DEK
    | INCOMPAT_FADE_COMPACTION
    | INCOMPAT_BLOB_V6_ACTIVE
    | INCOMPAT_LATEST_VALUE_REG;

pub const TLV_INDEX_CACHE_REF: u16 = 0x0001;
pub const TLV_BLOB_V6_FILE: u16 = 0x0002;
pub const TLV_LATEST_VALUE_REG: u16 = 0x0003;
pub const TLV_PENDING_DELETE: u16 = 0x0004;
pub const TLV_FLAG_CRITICAL: u16 = 0x0001;

pub const HEADER_LEN: usize = 64;
pub const ANCHOR_LEN: usize = 64;
pub const SST_ENTRY_LEN: usize = 128;
pub const TRAILER_LEN: usize = 64;
pub const MAX_SST_ENTRIES: usize = 65_536;
pub const MAX_EXT_TLVS: usize = 4_096;

/// Compile-Time-Beweis (`INV-PUB-1`): Datei ist per `sync_all`, `rename` und `sync_dir` verankert.
#[derive(Debug)]
pub struct DurableFileWitness {
    sst_id: u64,
    final_path: PathBuf,
    file_len: u64,
    blake3_digest: [u8; 32],
}

impl DurableFileWitness {
    /// Einziger Produktionskonstruktor für neue SSTables: `sync_all -> fadvise -> close -> rename -> sync_dir`.
    pub fn seal_tmp_into_final(
        vfs: &dyn Vfs,
        sst_id: u64,
        tmp_path: &Path,
        final_path: &Path,
        file_len: u64,
        blake3_digest: [u8; 32],
    ) -> Result<Self> {
        let file = vfs.open(
            tmp_path,
            &VfsOpenOptions {
                read: true,
                write: true,
                ..VfsOpenOptions::default()
            },
        )?;
        file.sync_all().map_err(ContextraError::Io)?;
        let actual_len = file.len().map_err(ContextraError::Io)?;
        if actual_len != file_len {
            drop(file);
            if let Err(rm_err) = vfs.remove_file(tmp_path) {
                tracing::warn!(error = %rm_err, "failed removing size-mismatched sst tmp");
            }
            return Err(ContextraError::Storage(
                "DurableFileWitness: file length mismatch after sync".into(),
            ));
        }
        if let Err(adv_err) = file.advise_dontneed(0, actual_len) {
            tracing::debug!(error = %adv_err, "fadvise_dontneed before O_DIRECT switch failed");
        }
        drop(file);

        if let Err(rename_err) = vfs.rename(tmp_path, final_path) {
            if let Err(rm_err) = vfs.remove_file(tmp_path) {
                tracing::warn!(error = %rm_err, "failed removing sst tmp after rename failure");
            }
            return Err(rename_err);
        }

        let parent = crate::io_seam::parent_dir(final_path);
        vfs.sync_dir(parent)
            .map_err(|e| crate::io_seam::wrap_replaced_sync_open(final_path, e))?;

        Ok(Self {
            sst_id,
            final_path: final_path.to_path_buf(),
            file_len,
            blake3_digest,
        })
    }

    pub(crate) fn from_verified_existing(
        sst_id: u64,
        final_path: PathBuf,
        file_len: u64,
        blake3_digest: [u8; 32],
    ) -> Self {
        Self {
            sst_id,
            final_path,
            file_len,
            blake3_digest,
        }
    }

    #[must_use]
    pub const fn sst_id(&self) -> u64 {
        self.sst_id
    }

    #[must_use]
    pub fn final_path(&self) -> &Path {
        &self.final_path
    }

    #[must_use]
    pub const fn file_len(&self) -> u64 {
        self.file_len
    }

    #[must_use]
    pub const fn blake3_digest(&self) -> &[u8; 32] {
        &self.blake3_digest
    }
}

/// Metadaten-Bündel für [`SstManifestEntry::from_witness`] (wahrt `clippy::too_many_arguments <= 7`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct SstEntryMeta {
    pub level: u8,
    pub flags: u8,
    pub tombstone_count: u32,
    pub min_seq: u64,
    pub max_seq: u64,
    pub min_tombstone_seq: u64,
    pub oldest_tombstone_boot_ns: u64,
    pub min_key_prefix: [u8; 20],
    pub max_key_prefix: [u8; 20],
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SstManifestEntry {
    pub sst_id: u64,
    pub level: u8,
    pub flags: u8,
    pub tombstone_count: u32,
    pub file_len: u64,
    pub min_seq: u64,
    pub max_seq: u64,
    pub min_tombstone_seq: u64,
    pub oldest_tombstone_boot_ns: u64,
    pub blake3_digest: [u8; 32],
    pub min_key_prefix: [u8; 20],
    pub max_key_prefix: [u8; 20],
}

impl SstManifestEntry {
    /// Einziger Konstruktor für neue Manifest-Einträge: erzwingt [`DurableFileWitness`] (`INV-PUB-1`).
    #[must_use]
    pub fn from_witness(witness: &DurableFileWitness, meta: SstEntryMeta) -> Self {
        Self {
            sst_id: witness.sst_id(),
            level: meta.level,
            flags: meta.flags,
            tombstone_count: meta.tombstone_count,
            file_len: witness.file_len(),
            min_seq: meta.min_seq,
            max_seq: meta.max_seq,
            min_tombstone_seq: meta.min_tombstone_seq,
            oldest_tombstone_boot_ns: meta.oldest_tombstone_boot_ns,
            blake3_digest: *witness.blake3_digest(),
            min_key_prefix: meta.min_key_prefix,
            max_key_prefix: meta.max_key_prefix,
        }
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManifestExtTlv {
    pub tag: u16,
    pub flags: u16,
    pub value: Vec<u8>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ManifestV3Snapshot {
    pub generation: u64,
    pub store_id: [u8; 16],
    pub profile_id: ProfileId,
    pub incompat_flags: u32,
    pub visible_seq: u64,
    pub erased_through_seq: u64,
    pub wal_checkpoint_seg_id: u64,
    pub wal_checkpoint_offset: u64,
    pub wal_checkpoint_seq: u64,
    pub boot_epoch: u64,
    pub last_boot_id: [u8; 16],
    pub epoch_kek_id: u64,
    pub sst_entries: Vec<SstManifestEntry>,
    pub ext_tlvs: Vec<ManifestExtTlv>,
}

/// Schreibt eine kodierte `MANIFEST` v3-Generation atomar (`MANIFEST.{gen:016x}.tmp -> sync -> rename -> sync_dir`).
/// Setzt bei Sync-Fehlern oder `ReplacedSyncOpen` das `on_poison`-Callback (`fsyncgate`, `K-08`).
pub fn publish_manifest_v3_bytes(
    vfs: &dyn Vfs,
    data_dir: &Path,
    generation: u64,
    encoded: &[u8],
    on_poison: &dyn Fn(PoisonCauseKind),
) -> Result<()> {
    let tmp_path = data_dir.join(format!("MANIFEST.{generation:016x}.tmp"));
    let final_path = data_dir.join("MANIFEST");

    let file = vfs.open(
        &tmp_path,
        &VfsOpenOptions {
            write: true,
            create_new: true,
            ..VfsOpenOptions::default()
        },
    )?;

    let mut written = 0usize;
    while written < encoded.len() {
        let rem = encoded
            .get(written..)
            .ok_or_else(|| ContextraError::Internal("manifest slice OOB".into()))?;
        match file.write_at(rem, u64::try_from(written).unwrap_or(u64::MAX)) {
            Ok(0) => {
                drop(file);
                if let Err(rm_err) = vfs.remove_file(&tmp_path) {
                    tracing::warn!(error = %rm_err, "failed removing zero-write manifest tmp");
                }
                on_poison(PoisonCauseKind::WriteFailed);
                return Err(ContextraError::Poisoned {
                    cause: PoisonCauseKind::WriteFailed,
                });
            }
            Ok(n) => written = written.saturating_add(n),
            Err(io_err) => {
                drop(file);
                if let Err(rm_err) = vfs.remove_file(&tmp_path) {
                    tracing::warn!(error = %rm_err, "failed removing failed manifest tmp");
                }
                if io_err.kind() == std::io::ErrorKind::StorageFull {
                    return Err(ContextraError::ReadOnlyDegraded);
                }
                on_poison(PoisonCauseKind::WriteFailed);
                return Err(ContextraError::Io(io_err));
            }
        }
    }

    if let Err(sync_err) = file.sync_all() {
        drop(file);
        if let Err(rm_err) = vfs.remove_file(&tmp_path) {
            tracing::warn!(error = %rm_err, "failed removing unsynced manifest tmp");
        }
        on_poison(PoisonCauseKind::FsyncFailed);
        return Err(ContextraError::Io(sync_err));
    }
    drop(file);

    if let Err(ren_err) = vfs.rename(&tmp_path, &final_path) {
        if let Err(rm_err) = vfs.remove_file(&tmp_path) {
            tracing::warn!(error = %rm_err, "failed removing unrenamed manifest tmp");
        }
        return Err(ren_err);
    }

    if let Err(dir_err) = vfs.sync_dir(data_dir) {
        on_poison(PoisonCauseKind::FsyncFailed);
        return Err(crate::io_seam::wrap_replaced_sync_open(&final_path, dir_err));
    }
    Ok(())
}
```

**Power-Loss-Recovery-Algorithmus bei mehreren** **`MANIFEST.*.tmp`****-Dateien und alten Generationen (****`INV-PUB-3`****):**

  

1. `ManifestV3::recover(vfs, data_dir, manifest_mac_key)` listet den Verzeichnisinhalt genau einmal.
    
2. Alle Dateien mit Muster `MANIFEST.{gen:016x}.tmp` sind beweisbar unpublizierte Schreibversuche, weil eine neue Generation erst nach `rename("MANIFEST.{gen:016x}.tmp", "MANIFEST")` sichtbar wird. Diese `.tmp`-Dateien werden niemals als aktive Quelle geladen, sondern nach erfolgreicher Verifikation von `MANIFEST` per `unlink + sync_dir` entfernt. Fehlt `MANIFEST` komplett, während `.sst`- oder `.log`-Dateien existieren, bricht `open()` fail-closed mit `UnsupportedStoreVersion`/`WalCorruption` ab; ein stilles Adoptieren einer `.tmp`-Datei ist ausgeschlossen [D].
    
3. `MANIFEST` wird vollständig gelesen und sechsstufig verifiziert: (a) `len >= 192 B` (`HEADER + ANCHOR + TRAILER`), (b) `constant_time_eq(BLAKE3-256(bytes[0..EOF-32]), hash_h)`, (c) bei gesetztem `INCOMPAT_ENCRYPTED` gilt `constant_time_eq(BLAKE3_keyed(manifest_mac_key, bytes[0..EOF-64]), mac_m)` und bei unverschlüsselt `mac_m == [0; 32]`, (d) `magic == b"CMAN0003"`, `store_format == 8`, `manifest_version == 3`, `(incompat_flags & !INCOMPAT_KNOWN_MASK) == 0`, `(incompat_flags & INCOMPAT_SINGLE_TRUTH_8R) != 0` und `ProfileId::try_from(profile_id)` erfolgreich, (e) exakte Längenprüfung `128 + N*128 + sum(8 + tlv.len) + 64 == file_len`, (f) streng aufsteigende TLV-Tags ohne Duplikate und ohne unbekannte Critical-TLVs [D].
    
4. Jede in `SstManifestEntry[0..N]` gelistete Datei `sst-{sst_id:016x}.sst` muss existieren und exakt `entry.file_len` Bytes besitzen; bei aktiviertem `verify_digests_on_open` oder erkanntem Dirty-Shutdown wird zusätzlich `blake3_digest` geprüft. Fehlt eine referenzierte SSTable oder weicht die Dateigröße ab, scheitert `open()` fail-closed (`INV-PUB-3`) ohne stillen Rückfall auf eine ältere Generation [D].
    
5. Dateien `sst-*.sst`, die auf Platte liegen, aber weder in `MANIFEST` noch in `PendingDelete` eingetragen sind, stammen aus einem Absturz zwischen `DurableFileWitness` und `MANIFEST`-`rename` und werden gemäß `RecoveryPolicy` in `quarantine/` mit monotoner `(boot_epoch, boottime_ns)`-Markierung verschoben oder per `unlink + sync_dir` entfernt [D].
    

### 2.4 Exakter F-03-Fix-Katalog (B-548) gegen den verifizierten HEAD 557a91ed5

Am HEAD `557a91ed5` sind `shrink_write_buf`, `prezero_sync_and_advise` und `write_all_durable` bereits teilweise umgesetzt, während vier konkrete Code-Defekte offen geblieben sind [V]:

  

1. **`crates/contextra-store/src/io_seam/real_fs.rs`** **(****`D-109`** **&** **`lsm/reserve.rs`****):** `lsm/reserve.rs:82` delegiert bereits an `crate::io_seam::sync_written(file.as_ref(), true)`, aber `RealFsFile::sync_data`, `RealFsFile::sync_all` und `RealFs::sync_dir` in `io_seam/real_fs.rs` rufen noch rohes `self.file.sync_data()` / `self.file.sync_all()` / `file.sync_all()` außerhalb von `contextra-sys` auf [V]. Alle drei Methoden werden verbindlich auf `contextra_sys::durability::durable_flush_file(&self.file, false/true)` bzw. `contextra_sys::sync_dir(path)` umgestellt, und die `SYNC_AUSNAHMEN`-Obergrenze in `tests/arch/src/lib.rs` wird im selben Commit abgesenkt [D].
    
2. **`crates/contextra-store/src/wal/mfw5.rs:926, 999`** **&** **`sync_data`****/****`sync_all`****:** `diagnose_monotonic_nanos()` in `mfw5.rs:926,999` umgeht den injizierten `Clock`-Port und reißt `st15_store_umgebung_nur_injiziert` [V]. `Mfw5SegmentReader` erhält ein Feld `clock: Arc<dyn Clock>` aus `StoreEnv::clock`, und `diagnose_monotonic_nanos()` entfällt ersatzlos. Im regulären WAL-Write-Pfad (`write_wal_batch`) bleibt `sync_written(file, grew)` bestehen (`fdatasync` innerhalb vorab genullter Segmente, `fsync` ausschließlich bei Dateiwachstum oder Truncation) [V][D].
    
3. **`crates/contextra-store/src/lsm/actor.rs`** **(****`MAX_RETAINED_WRITE_BUF`** **& Prezero):** Die bestehende Konstante `WAL_WRITE_BUF_SHRINK_CAP = 256 * 1024` [V] wird zur Normierung in `MAX_RETAINED_WRITE_BUF` umbenannt, auch im synchronen `CommitActor` (`DR1-16`) nach jedem Batch erzwungen, und der synchrone Inline-Prezero-Zweig in `write_wal_batch` ruft nach dem Sync zusätzlich `file.advise_dontneed(preallocated_len, target - preallocated_len)` auf, damit Inline-Prezero den Page-Cache nicht aufbläht [D].
    
4. **`crates/contextra-sys/benches/sys_bench.rs`** **&** **`crates/contextra-store/benches/lsm_concurrency_bench.rs`****:** `contextra_sys::durability::write_all_durable` synct am HEAD bereits über `durable_flush_file(file, false)` und trennt `write_all_buffered_nosync` [V]. In `sys_bench.rs:96–98` werden die Benchmark-Gruppen exakt in `durability/write_all_durable_4k` (echtes `fdatasync`) und `buffered/write_all_buffered_nosync_4k` getrennt; in `lsm_concurrency_bench.rs:73–86,117,150–170` wird `LsmStorage::open` vor `iter_custom` ins Setup gezogen und auf `submit_commit` (später `CommitSink::submit`) umgestellt [V][D].
    

---

## 3. Lethe/FADE-Tombstone-Compaction auf SSTable V5, ENOSPC, Scrubbing und bedingtes Blob-V6 (Paket B)

### 3.1 Vergleichende Evaluation: Lethe/FADE vs. RocksDB vs. Pebble

Für die DSGVO-Art.-17-Restbyte-Garantie in aktiven Dateien unter dem harten Flash-WA-Budget (`Block-WA < 6,0×`, Ziel `<= 3,5×`, `eMMC 5.1` auf `R0`) wurden drei produktionserprobte LSM-Compaction-Designs vergleichend bewertet [Q]:

  

|**Kriterium**|**Lethe / FADE (Sarkar et al., SIGMOD 2020) `[Q]`**|**RocksDB `CompactOnDeletionCollector` + `periodic_compaction_seconds` `[Q]`**|**CockroachDB Pebble `DeleteRange` / Range-Key-Compaction `[Q]`**|
|---|---|---|---|
|**Fristgarantie für Löschungen**|Geometrische Level-TTL $d_i = D_{\text{th}} \cdot \frac{(T-1) T^{i-1}}{T^{L-1}-1}$ auf dem ältesten Tombstone je Datei; garantiert $t_1 + \dots + t_{L-1} \le D_{\text{th}}$|Fixe Datei-TTL (`periodic_compaction_seconds`) + Sliding-Window-Dichte je SSTable ohne Stufenbudgetierung über Levels|Fragmentierte Range-Tombstones (`RANGEDEL`) in eigenem Block; Elision erst auf dem untersten Level ohne harte TTL|
|**Subjekt-Löschung (Sekundärschlüssel)**|Ursprünglich KiWi-Seitenumsortierung; in Contextra abgelöst durch `subject_bloom` + `subject_epoch_min` im Metaindex|Kein Subjekt-Filter auf SST-Ebene → erzwingt Voll-Compaction (`CompactRange(None, None)`) mit hohem WA-Spike|Nur für zusammenhängende Schlüsselbereiche effizient; verstreute Subjekt-Chunks erfordern zusätzliche Sekundärindizes|
|**Einfluss auf Flash-WA & Space-Amp**|Moderater WA-Aufschlag (`+4 %` bis `+25 %`), weil Dateien mit konstanter Rate statt in Wellen ablaufen; senkt Space-Amp `2,1–9,8×` und steigert Lesedurchsatz `1,17–1,4×`|Hoch bei `periodic_compaction_seconds`, weil auch saubere Dateien ohne Tombstones regelmäßig umgeschrieben werden|Niedrig bei ganzen Collection-Drops, hoch bei verstreuten Punkt-Tombstones|
|**Urteil für DSGVO Art. 17 +** **`R0`** **eMMC**|**Verbindlich gewählt** **`[D]`****:** harte Obergrenze (`24 h` / `168 h`), selektiver Rewrite nur getroffener SSTs|**Abgelehnt:** kein deterministisches Level-Timing, unnötiger Flash-Wear|**Abgelehnt:** löst verstreute Subjekt-Löschungen nicht ohne Vollscan|

> **Vorgesehen ist davon nur die Frist, noch nicht eingebaut (2026-12-23, `B-593`).** Kein `FADE1`-Trailer: Den Grabsteinstempel trägt das `MANIFEST` v3, dessen Digest ihn schützt. Kein `subject_bloom` und kein `subject_epoch_min`: Ein Löschauftrag nennt seine Schlüssel, und der vorhandene Bloom-Filter findet mit dem Blockindex jede betroffene Tabelle. Keine Stufen-TTL: Die Verdichtung kennt Größenstufen, keine Level (`D-223`). Keine Dichte-Auslöser: Sie belegen keine Zusage.

Contextra `Single-Truth-8R` implementiert verbindlich **Lethe/FADE** (`compaction/fade.rs`) gekoppelt mit einem **10-Bit-Cache-Line-Blocked-****`subject_bloom`** und einem **96-Byte-****`FADE1`****-Trailer** (`sstable/fade_footer.rs`) auf `SSTable V5` [D]. Auf KiWi-Seitenumsortierung wird verzichtet, weil `0x05`-Chunks durch `Subject-DEK`-CryptoShred in `O(1)` (`< 10 ms`) kryptografisch unlesbar werden und `subject_bloom` im anschließenden FADE-Purge exakt die betroffenen SSTables mit `< 1 %` Fehltrefferrate auswählt [D].

  

### 3.2 Quantitatives Budget- und FADE-Profil (LoC, Bloom-FPR und Level-TTL)

Die folgende dreiteilige quantitative Auswertung verankert die drei harten Zielgrößen von Store-Reduktion und FADE-Parametrisierung: die Einhaltung des Codebudgets ab HEAD `557a91ed5`, die exakte Blocked-Bloom-FPR-Kurve nach Putze, Sanders & Singler (2007) und die geometrische Level-TTL-Verteilung nach Sarkar et al. (2020).

  

Die Auswertung belegt zwei architektonisch maßgebliche Punkte: Erstens sinkt `contextra-store/src` ausgehend vom HEAD `557a91ed5` (`50.681` Gesamt-LoC) durch den Abbau von `CSG2`, `segment_merge`, `segment_restore`, `segment_merge_tests`, `purge_segments`, `catalog_state`, `segments`, `txn/buffer`, Legacy-`MANIFEST` und `tokio`-Plumbing um netto `11.430` LoC (`22,6 %`) auf `~39.251` Gesamt-LoC (`~28.100` Prod-LoC) und wahrt damit `~1.900` Prod-LoC Puffer zur harten `30.000`-Obergrenze [V][D]. Zweitens beweist die Poisson-Analyse des Blocked-Bloom-Filters, dass das Zusammenfassen aller `k = 7` Probes auf eine einzelne 64-Byte-Cache-Line (512 Bit) lediglich `0,138` Prozentpunkte FPR-Aufschlag (`0,9571 %` statt `0,8194 %`) kostet, dafür aber garantiert genau einen L1-Cache-Line-Zugriff je SSTable erfordert und zuverlässig unter `1,0 %` bleibt [Q][D].

  

### 3.3 Feinspezifikation sstable/fade_footer.rs und compaction/fade.rs

#### Einbettung von `"ctx.fade.v1"` und 96-B-`FADE1`-Trailer in `SSTable V5`

Das bestehende `SSTable V5`-Format (`sstable/builder.rs:530`, `sstable/reader.rs:507` [V]) platziert den 55-B-V5-Trailer am Dateiende (`EOF - 55 .. EOF`). In `Single-Truth-8R` wird der Metaindex-Block `"ctx.fade.v1"` samt dem 96-B-`FADE1`-Trailer unmittelbar zwischen den `Key Bloom`-Block und den 55-B-V5-Trailer eingeschoben: `[Data Blocks] [Index + CRC32] [Key Bloom + CRC32] [Subject Bloom ("ctx.fade.v1") + CRC32] [96-B FADE1 Trailer] [55-B V5 Trailer]` [D]. Der `SstManifestEntry` in `MANIFEST` v3 signalisiert das Vorhandensein verbindlich über `flags & 0x01` (`SST_FLAG_HAS_FADE1`). Der Reader liest `EOF - 55 - 96 .. EOF - 55`, verifiziert Magic `b"FADE0001"` und `trailer_blake3_128`, und bestimmt das Ende des `Key Bloom`-Blocks deterministisch als `fade1.subject_bloom_offset` (bei `subject_bloom_len > 0`) bzw. `EOF - 55 - 96` (bei `subject_bloom_len == 0`) [D]. Fehlt einer mit `SST_FLAG_HAS_FADE1` markierten SSTable ein gültiger `FADE1`-Trailer, schlägt das Öffnen fail-closed mit `ContextraError::ChecksumMismatch` fehl [D].

  

#### Binärformat und FPR-Herleitung des 10-Bit-Cache-Line-Blocked-`subject_bloom`

Jeder Filter besteht aus 64-Byte-Blöcken (`512` Bit = `[u64; 8]`). Für `n` eindeutige `SubjectId`s (`SubjectId != 0`) beträgt die Blockanzahl `B = max(1, ceil(10 * n / 512))`; bei `n == 0` entfällt der Block (`subject_bloom_len = 0`) [D]. Der Hash verwendet `XXH3-128` (`twox_hash::XxHash3_128`) mit festem Seed `SUBJECT_BLOOM_SEED = 0x4354_5846_4144_4531` (`"CTXFADE1"`): Aus `h: u128 = xxh3_128(subject_id.get().to_le_bytes())` werden `h1 = h as u64` und `h2 = ((h >> 64) as u64) | 1` gebildet; der Blockindex folgt divisionsfrei über Fastrange `((u128::from(h1) * u128::from(num_blocks)) >> 64) as usize`, und die `k = 7` Bitpositionen innerhalb der 512 Bits ergeben sich für `i = 0..7` zu `((h1.rotate_left(17).wrapping_add(i * h2)) & 511)` [D]. Das On-Disk-Format lautet `crc32_le: u32` über `[bei Verschlüsselung: sealed_blob(BlobClass::SstFadeBloom, plain)]`, wobei `plain = b"ctx.fade.v1" (11 B) | pad: u8 (=0) | num_blocks: u32le | words: [u64le; num_blocks * 8]` [D].

  

Bei `b = 10` Bits/Schlüssel und `m = 512` Bits/Block liegt die mittlere Blocklast bei $\lambda = 512 / 10 = 51{,}2$. Gemäß Putze, Sanders & Singler (2007) [Q] ergibt sich die exakte False-Positive-Rate über die Poisson-Mischung zu:

  

$$\text{FPR}_{\text{blocked}}(k) = \sum_{x=0}^{\infty} \frac{e^{-\lambda}\lambda^x}{x!} \left(1 - \left(1 - \frac{1}{512}\right)^{k x}\right)^k$$

Für `k = 7` liefert dies `0,9571 %` (`< 1,0 %`), das globale Optimum auf `[4..=9]`.

  

#### Byte-Layout des 96-Byte-`FADE1`-Trailers

|**Offset (Bytes)**|**Größe**|**Feldname & Typ**|**Verbindliche Semantik**|
|---|---|---|---|
|`0..8`|8|`magic: [u8; 8]`|Konstant `*b"FADE0001"`|
|`8..12`|4|`version: u32le`|Konstant `1`|
|`12..16`|4|`flags: u32le`|Bit `0`: `HAS_SUBJECT_BLOOM`; Bit `1`: `SUBJECT_BLOOM_ENCRYPTED`; unbekannte Bits → fail-closed|
|`16..24`|8|`total_entries: u64le`|Gesamtzahl aller KV-Einträge dieser SSTable|
|`24..32`|8|`tombstone_count: u64le`|Anzahl aller Tombstones (`TOMBSTONE_BIT` oder `0x06` mit `ret_seq > 0`)|
|`32..40`|8|`min_tombstone_seq: u64le`|Kleinste `CommitSeq` eines Tombstones (`0` bei `tombstone_count == 0`)|
|`40..48`|8|`max_tombstone_seq: u64le`|Größte `CommitSeq` eines Tombstones (`0` bei `tombstone_count == 0`)|
|`48..56`|8|`oldest_tombstone_boot_ns: u64le`|Kleinster monotoner `BootClock`-Zeitstempel (ns) eines Tombstones (`0` falls keiner)|
|`56..64`|8|`subject_bloom_offset: u64le`|Byte-Offset des `"ctx.fade.v1"`-Blocks (`0` bei `subject_bloom_len == 0`)|
|`64..68`|4|`subject_bloom_len: u32le`|Byte-Länge des `"ctx.fade.v1"`-Blocks inkl. CRC32/AEAD-Hülle|
|`68..72`|4|`subject_count: u32le`|Anzahl distinkter `SubjectId`s (`> 0`) in dieser SSTable|
|`72..80`|8|`subject_epoch_min: u64le`|Kleinste `key_epoch` aller verschlüsselten Subjekt-Records (`0` falls keine Subjekt-Records enthalten)|
|`80..96`|16|`trailer_blake3_128: [u8; 16]`|Erste 16 Bytes von `BLAKE3(trailer[0..80])`|

```rust
// crates/contextra-store/src/sstable/fade_footer.rs
#![forbid(unsafe_code)]

use contextra_types::{ContextraError, Result, SubjectId};
use twox_hash::XxHash3_128;

pub const FADE1_MAGIC: [u8; 8] = *b"FADE0001";
pub const FADE1_VERSION: u32 = 1;
pub const FADE1_TRAILER_LEN: usize = 96;
pub const FADE1_FLAG_HAS_BLOOM: u32 = 0x0001;
pub const FADE1_FLAG_BLOOM_ENCRYPTED: u32 = 0x0002;
pub const FADE1_KNOWN_FLAGS: u32 = FADE1_FLAG_HAS_BLOOM | FADE1_FLAG_BLOOM_ENCRYPTED;

pub const SUBJECT_BLOOM_MAGIC: [u8; 11] = *b"ctx.fade.v1";
pub const SUBJECT_BLOOM_BITS_PER_KEY: usize = 10;
pub const SUBJECT_BLOOM_HASHES: usize = 7;
const SUBJECT_BLOOM_SEED: u64 = 0x4354_5846_4144_4531;

/// 10-Bit-Cache-Line-Blocked-Bloom-Filter (64-B-Blöcke = `[u64; 8]`, `k = 7`, FPR `0,9571 %`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SubjectBloomFilter {
    num_blocks: u32,
    words: Vec<u64>,
}

impl SubjectBloomFilter {
    /// Legt einen leeren Filter für `expected_subjects` Subjekte an (`0` → `Ok(None)`).
    pub fn with_capacity(expected_subjects: usize) -> Result<Option<Self>> {
        if expected_subjects == 0 {
            return Ok(None);
        }
        let needed_bits = expected_subjects
            .checked_mul(SUBJECT_BLOOM_BITS_PER_KEY)
            .ok_or_else(|| ContextraError::InvalidInput("subject_bloom bit count overflow".into()))?;
        let blocks = needed_bits.div_ceil(512).max(1);
        let num_blocks = u32::try_from(blocks)
            .map_err(|_| ContextraError::InvalidInput("subject_bloom block count exceeds u32".into()))?;
        let word_count = blocks
            .checked_mul(8)
            .ok_or_else(|| ContextraError::InvalidInput("subject_bloom word count overflow".into()))?;
        Ok(Some(Self {
            num_blocks,
            words: vec![0u64; word_count],
        }))
    }

    #[inline]
    fn hash_pair(subject_id: SubjectId) -> (u64, u64) {
        let mut h = XxHash3_128::with_seed(SUBJECT_BLOOM_SEED);
        h.write(&subject_id.get().to_le_bytes());
        let raw = h.finish_128();
        let h1 = raw as u64;
        let h2 = ((raw >> 64) as u64) | 1;
        (h1, h2)
    }

    #[inline]
    fn block_index(&self, h1: u64) -> usize {
        let prod = u128::from(h1).wrapping_mul(u128::from(self.num_blocks));
        usize::try_from(prod >> 64).unwrap_or(0)
    }

    pub fn insert(&mut self, subject_id: SubjectId) {
        let (h1, h2) = Self::hash_pair(subject_id);
        let base_word = self.block_index(h1).saturating_mul(8);
        let mut acc = h1.rotate_left(17);
        for _ in 0..SUBJECT_BLOOM_HASHES {
            let bit = usize::try_from(acc & 511).unwrap_or(0);
            let word_idx = base_word.saturating_add(bit >> 6);
            if let Some(word) = self.words.get_mut(word_idx) {
                *word |= 1u64 << (bit & 63);
            }
            acc = acc.wrapping_add(h2);
        }
    }

    #[must_use]
    pub fn may_contain(&self, subject_id: SubjectId) -> bool {
        let (h1, h2) = Self::hash_pair(subject_id);
        let base_word = self.block_index(h1).saturating_mul(8);
        let mut acc = h1.rotate_left(17);
        for _ in 0..SUBJECT_BLOOM_HASHES {
            let bit = usize::try_from(acc & 511).unwrap_or(0);
            let word_idx = base_word.saturating_add(bit >> 6);
            let Some(&word) = self.words.get(word_idx) else {
                return false;
            };
            if (word & (1u64 << (bit & 63))) == 0 {
                return false;
            }
            acc = acc.wrapping_add(h2);
        }
        true
    }

    pub fn encode(&self) -> Result<Vec<u8>> {
        let body_len = self
            .words
            .len()
            .checked_mul(8)
            .and_then(|n| n.checked_add(16))
            .ok_or_else(|| ContextraError::Serialization("subject_bloom size overflow".into()))?;
        let mut out = Vec::with_capacity(body_len);
        out.extend_from_slice(&SUBJECT_BLOOM_MAGIC);
        out.push(0u8);
        out.extend_from_slice(&self.num_blocks.to_le_bytes());
        for &w in &self.words {
            out.extend_from_slice(&w.to_le_bytes());
        }
        Ok(out)
    }

    pub fn decode(bytes: &[u8]) -> Result<Self> {
        let (hdr, rest) = bytes
            .split_at_checked(16)
            .ok_or_else(|| ContextraError::Serialization("subject_bloom truncated".into()))?;
        let (magic, tail) = hdr.split_at(11);
        if magic != SUBJECT_BLOOM_MAGIC {
            return Err(ContextraError::Serialization("invalid subject_bloom magic".into()));
        }
        if tail.first().copied() != Some(0) {
            return Err(ContextraError::Serialization("non-zero subject_bloom pad".into()));
        }
        let nb_bytes: [u8; 4] = tail
            .get(1..5)
            .ok_or_else(|| ContextraError::Serialization("missing num_blocks".into()))?
            .try_into()
            .map_err(|_| ContextraError::Serialization("invalid num_blocks".into()))?;
        let num_blocks = u32::from_le_bytes(nb_bytes);
        if num_blocks == 0 {
            return Err(ContextraError::Serialization("subject_bloom num_blocks == 0".into()));
        }
        let expected_words = usize::try_from(num_blocks)
            .map_err(|_| ContextraError::Serialization("num_blocks usize overflow".into()))?
            .checked_mul(8)
            .ok_or_else(|| ContextraError::Serialization("word count overflow".into()))?;
        let expected_bytes = expected_words
            .checked_mul(8)
            .ok_or_else(|| ContextraError::Serialization("byte count overflow".into()))?;
        if rest.len() != expected_bytes {
            return Err(ContextraError::Serialization("subject_bloom length mismatch".into()));
        }
        let mut words = Vec::with_capacity(expected_words);
        for chunk in rest.chunks_exact(8) {
            let arr: [u8; 8] = chunk
                .try_into()
                .map_err(|_| ContextraError::Serialization("word slice".into()))?;
            words.push(u64::from_le_bytes(arr));
        }
        Ok(Self { num_blocks, words })
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FadeTrailerV1 {
    pub flags: u32,
    pub total_entries: u64,
    pub tombstone_count: u64,
    pub min_tombstone_seq: u64,
    pub max_tombstone_seq: u64,
    pub oldest_tombstone_boot_ns: u64,
    pub subject_bloom_offset: u64,
    pub subject_bloom_len: u32,
    pub subject_count: u32,
    pub subject_epoch_min: u64,
}

impl FadeTrailerV1 {
    #[must_use]
    pub fn encode(&self) -> [u8; FADE1_TRAILER_LEN] {
        let mut out = [0u8; FADE1_TRAILER_LEN];
        let mut pos = 0usize;
        let mut put = |src: &[u8]| {
            let end = pos.saturating_add(src.len());
            if let Some(dst) = out.get_mut(pos..end) {
                dst.copy_from_slice(src);
            }
            pos = end;
        };
        put(&FADE1_MAGIC);
        put(&FADE1_VERSION.to_le_bytes());
        put(&self.flags.to_le_bytes());
        put(&self.total_entries.to_le_bytes());
        put(&self.tombstone_count.to_le_bytes());
        put(&self.min_tombstone_seq.to_le_bytes());
        put(&self.max_tombstone_seq.to_le_bytes());
        put(&self.oldest_tombstone_boot_ns.to_le_bytes());
        put(&self.subject_bloom_offset.to_le_bytes());
        put(&self.subject_bloom_len.to_le_bytes());
        put(&self.subject_count.to_le_bytes());
        put(&self.subject_epoch_min.to_le_bytes());

        let hash = blake3::hash(out.get(..80).unwrap_or(&[]));
        if let (Some(dst), Some(src)) = (out.get_mut(80..96), hash.as_bytes().get(..16)) {
            dst.copy_from_slice(src);
        }
        out
    }

    pub fn decode(bytes: &[u8]) -> Result<Self> {
        let arr: &[u8; FADE1_TRAILER_LEN] = bytes
            .try_into()
            .map_err(|_| ContextraError::Serialization("FADE1 trailer must be 96 bytes".into()))?;
        let (body, stored_hash) = arr.split_at(80);
        let computed = blake3::hash(body);
        if computed.as_bytes().get(..16) != Some(stored_hash) {
            return Err(ContextraError::Serialization("FADE1 trailer BLAKE3-128 mismatch".into()));
        }
        if body.get(0..8) != Some(FADE1_MAGIC.as_slice()) {
            return Err(ContextraError::Serialization("invalid FADE1 magic".into()));
        }
        let u32_at = |off: usize| -> Result<u32> {
            let end = off
                .checked_add(4)
                .ok_or_else(|| ContextraError::Serialization("FADE1 u32 offset overflow".into()))?;
            let s: [u8; 4] = body
                .get(off..end)
                .ok_or_else(|| ContextraError::Serialization("FADE1 u32 OOB".into()))?
                .try_into()
                .map_err(|_| ContextraError::Serialization("FADE1 u32 conv".into()))?;
            Ok(u32::from_le_bytes(s))
        };
        let u64_at = |off: usize| -> Result<u64> {
            let end = off
                .checked_add(8)
                .ok_or_else(|| ContextraError::Serialization("FADE1 u64 offset overflow".into()))?;
            let s: [u8; 8] = body
                .get(off..end)
                .ok_or_else(|| ContextraError::Serialization("FADE1 u64 OOB".into()))?
                .try_into()
                .map_err(|_| ContextraError::Serialization("FADE1 u64 conv".into()))?;
            Ok(u64::from_le_bytes(s))
        };
        let version = u32_at(8)?;
        if version != FADE1_VERSION {
            return Err(ContextraError::UnsupportedStoreVersion {
                found: format!("FADE version {version}").into_boxed_str(),
            });
        }
        let flags = u32_at(12)?;
        if (flags & !FADE1_KNOWN_FLAGS) != 0 {
            return Err(ContextraError::UnsupportedStoreVersion {
                found: format!("unknown FADE1 flags {flags:#x}").into_boxed_str(),
            });
        }
        Ok(Self {
            flags,
            total_entries: u64_at(16)?,
            tombstone_count: u64_at(24)?,
            min_tombstone_seq: u64_at(32)?,
            max_tombstone_seq: u64_at(40)?,
            oldest_tombstone_boot_ns: u64_at(48)?,
            subject_bloom_offset: u64_at(56)?,
            subject_bloom_len: u32_at(64)?,
            subject_count: u32_at(68)?,
            subject_epoch_min: u64_at(72)?,
        })
    }
}
```

#### Exakter FADE-Compaction-Scheduler (`compaction/fade.rs`), `ENOSPC` und Scrubbing (`B-504`)

`MaintActor` (`ctx-maint`) ruft `FadeScheduler::select_next_job(...)` mit vier streng priorisierten Triggern auf [D]. Priorität 1 (`FadeTrigger::ActiveErase`) wählt exakt die SSTables, bei denen entweder `flags & SST_FLAG_HAS_FADE1 == 0` gilt (konservativ), `subject_bloom.may_contain(target_subject)` wahr ist oder `subject_epoch_min > 0 && subject_epoch_min < active_key_epoch` zutrifft; unbetroffene Dateien bleiben unberührt, und Ausgabe-SSTables werden hart an `MAX_FILE_BYTES` (`4 / 16 / 64 MiB` für `Micro / Edge / Standard+Regulated`) geteilt [V][D]. Priorität 2 (`FadeTrigger::LevelTtlExpired`) prüft die geometrische Level-TTL für `L = 4`, `T = 10` (`Regulated` 24 h: `L0 = 778 s`, `L1 = 7.784 s`, `L2 = 77.838 s`; `Micro`/`Edge`/`Standard` 168 h: `L0 = 5.449 s`, `L1 = 54.486 s`, `L2 = 544.865 s`) gegen `now_boot_ns.saturating_sub(entry.oldest_tombstone_boot_ns)` und kompaktiert fällige Dateien ins nächste Level (auf L3 in-place mit Tombstone-Elision unterhalb `gc_horizon`) [Q][D]. Priorität 3 (`FadeTrigger::TombstoneDensity`) greift ab `tombstone_count * 10_000 >= total_entries * 2_000` (`>= 20 %`) [D]. Priorität 4 (`FadeTrigger::SpacePressure`) greift bei `space_free_pct < 15` ab `dead_ratio_bps >= 2_500` (`>= 25 %`) [D].

  

```rust
// crates/contextra-store/src/compaction/fade.rs (Auszug Scheduler-Kern)
#![forbid(unsafe_code)]

use contextra_types::{
    DeploymentProfile, PURGE_DEADLINE_HOURS_BASE, PURGE_DEADLINE_HOURS_REGULATED,
    RELOCATE_PRESSURE_DEAD_RATIO_BPS, SPACE_PRESSURE_FREE_PCT, SubjectId,
    TOMBSTONE_COMPACT_DENSITY_BPS,
};

#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
pub enum FadeTrigger {
    ActiveErase = 1,
    LevelTtlExpired = 2,
    TombstoneDensity = 3,
    SpacePressure = 4,
}

/// Exakte geometrische Lethe/FADE-Level-TTL in Nanosekunden (`L = 4`, `T = 10`, Nenner `999`).
#[must_use]
pub const fn fade_level_ttl_ns(profile: DeploymentProfile, level: u8) -> u64 {
    let total_hours: u64 = match profile {
        DeploymentProfile::Regulated => PURGE_DEADLINE_HOURS_REGULATED as u64,
        DeploymentProfile::Micro | DeploymentProfile::Edge | DeploymentProfile::Standard => {
            PURGE_DEADLINE_HOURS_BASE as u64
        }
    };
    let total_ns = total_hours.saturating_mul(3_600_000_000_000);
    // (T - 1) * T^(i - 1) / (T^(L - 1) - 1) fuer T=10, L=4 -> 9/999, 90/999, 900/999.
    let num: u64 = match level {
        0 => 9,
        1 => 90,
        _ => 900,
    };
    let wide = (total_ns as u128).saturating_mul(num as u128) / 999u128;
    if wide > u64::MAX as u128 {
        u64::MAX
    } else {
        wide as u64
    }
}

#[derive(Debug, Clone, Copy)]
pub struct FadeCandidateMeta {
    pub sst_id: u64,
    pub level: u8,
    pub has_fade1: bool,
    pub total_entries: u64,
    pub tombstone_count: u64,
    pub oldest_tombstone_boot_ns: u64,
    pub subject_epoch_min: u64,
    pub subject_bloom_hit: bool,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FadeDecision {
    pub sst_id: u64,
    pub trigger: FadeTrigger,
    pub target_level: u8,
}

/// Deterministische Auswahl des höchstpriorisierten FADE-Jobs (`None` wenn kein Trigger aktiv).
#[must_use]
pub fn select_fade_job(
    profile: DeploymentProfile,
    candidates: &[FadeCandidateMeta],
    now_boot_ns: u64,
    active_erase_subject: Option<SubjectId>,
    active_key_epoch: u64,
    space_free_pct: u8,
) -> Option<FadeDecision> {
    let mut best: Option<FadeDecision> = None;

    for c in candidates {
        let trigger = if active_erase_subject.is_some()
            && (!c.has_fade1
                || c.subject_bloom_hit
                || (c.subject_epoch_min > 0 && c.subject_epoch_min < active_key_epoch))
        {
            Some(FadeTrigger::ActiveErase)
        } else if c.tombstone_count > 0
            && now_boot_ns.saturating_sub(c.oldest_tombstone_boot_ns)
                >= fade_level_ttl_ns(profile, c.level)
        {
            Some(FadeTrigger::LevelTtlExpired)
        } else if c.total_entries > 0
            && u128::from(c.tombstone_count).saturating_mul(10_000)
                >= u128::from(c.total_entries).saturating_mul(u128::from(TOMBSTONE_COMPACT_DENSITY_BPS))
        {
            Some(FadeTrigger::TombstoneDensity)
        } else if space_free_pct < SPACE_PRESSURE_FREE_PCT
            && c.total_entries > 0
            && u128::from(c.tombstone_count).saturating_mul(10_000)
                >= u128::from(c.total_entries)
                    .saturating_mul(u128::from(RELOCATE_PRESSURE_DEAD_RATIO_BPS))
        {
            Some(FadeTrigger::SpacePressure)
        } else {
            None
        };

        if let Some(trig) = trigger {
            let decision = FadeDecision {
                sst_id: c.sst_id,
                trigger: trig,
                target_level: c.level.saturating_add(1).min(3),
            };
            let replace = match best {
                None => true,
                Some(prev) => {
                    (decision.trigger, decision.sst_id) < (prev.trigger, prev.sst_id)
                }
            };
            if replace {
                best = Some(decision);
            }
        }
    }
    best
}
```

Die verbindlichen Mindestreserven `ERASE_RESERVE_MIN` (`20 / 72 / 264 MiB` für `Micro / Edge / Standard+Regulated`) genügen `INV-ENOSPC-1`:

  

$$B_{\text{reserve}} \ge \left\lceil 1{,}33 \cdot \left\lceil 1{,}15 \cdot (2 \cdot \text{MAX\_FILE\_BYTES} + \text{LOG\_SEGMENT\_BYTES} + 2 \cdot C_{\max}) \right\rceil \right\rceil$$

Dies ergibt `19 / 71 / 259 MiB` und wird konservativ auf `20 / 72 / 264 MiB` aufgerundet [V][D]. Die zugehörigen `StorageHealth`-Zustandsübergänge sind in der folgenden Matrix fixiert:

  

|**Von-Zustand**|**Ereignis / Errno**|**Ziel-Zustand**|**Verbindliches Systemverhalten**|
|---|---|---|---|
|`Healthy`|`ENOSPC` (`28`) oder `EDQUOT` (`122`)|`ReadOnlyDegraded(NoSpace \| QuotaExceeded)`|`EraseReserve::release()` gibt `RESERVE` frei; Schreib-Commits liefern `Rejected(ReadOnlyDegraded)`; Lesen und `erase(..., Purged)` bleiben voll funktionsfähig [V][D]|
|`ReadOnlyDegraded(NoSpace)`|`erase` + `EraseReserve::refill()` erfolgreich (`fallocate(0)` + `fdatasync` + `sync_dir`)|`Healthy`|Schreibpfad erst nach bestätigter Reserve-Wiederherstellung entsperren [V][D]|
|`Healthy` / `ReadOnlyDegraded`|`EROFS` (`30`, z. B. `ext4 errors=remount-ro`)|`ReadOnlyDegraded(ReadOnlyFilesystem)`|Schreiben und `erase` liefern `Err(ContextraError::ReadOnlyFilesystem)`; kein Poisoning; Heilung erst nach `close()` + Remount [V][D]|
|`Healthy` / `ReadOnlyDegraded`|`EIO` (`5`), `ESTALE` (`116`) oder `WriteZero` bei `pwrite`/`fdatasync`/`fsync`|`Poisoned(PoisonCauseKind)`|`fsyncgate`: 0 weitere `fsync`s; alle offenen Tickets erhalten `DurabilityOutcomeUnknown`; Lesen bis `last_confirmed_seq` erlaubt; Heilung nur über `O_DIRECT` `reload_cold()` [V][D]|
|`Healthy` / `ReadOnlyDegraded`|`EMFILE` (`24`), `ENFILE` (`23`), `ENOMEM` (`12`)|Unverändert|Rückgabe `Overloaded { retry_after_ms: 250 }`; `reserved_emergency_fd` sichert `prepare_shutdown` [V][D]|

**Vollprüfung ruhender Daten (****`B-504`** **Scrub-API,** **`crates/contextra-store/src/scrub.rs`****):** `LsmStorage::scrub(&self, opts: ScrubOptions) -> Result<ScrubReport>` prüft ohne jedes `CSG2`-Relikt sequenziell: (1) `MANIFEST` v3 `hash_h` und `mac_m`, (2) für jede gelistete `SSTable V5` den Datei-`BLAKE3`-Digest gegen `SstManifestEntry::blake3_digest`, den `FADE1`-Trailer, die verschlüsselten `Index`- und `Bloom`-Hüllen sowie jeden Datenblock (CRC32 + AEAD-Tag + `CMT-4`), (3) alle aktiven `MFW5`-WAL-Segmente ab `wal_checkpoint_seg_id`, (4) beide Ping-Pong-Slots von `keys/subjects.kdb` [D]. Alle Lesezugriffe laufen über `O_DIRECT` (oder `RWF_DONTCACHE` / `fadvise_dontneed`), gedrosselt per `IoRateLimit` auf `SCRUB_RATE_MIB_S` (`2 / 8 / 32 / 16 MiB/s` für `Micro / Edge / Standard / Regulated`) mit `0 B` Flash-Write-Wear (`INV-SCRUB-1`) [V][D]. Bei Defekten heilt der Scrubber primäre Dateien niemals stillschweigend: Er erhöht `scrub_corrupt_count`, sperrt die betroffene SSTable im RAM für künftige Lesezugriffe (`ChecksumMismatch`) und liefert `(file_id, offset, defect_kind)` im `ScrubReport`; korrupte `IndexCache`-Dateien (`Kind 4`) werden verworfen und als neu aufzubauen markiert [V][D].

  

### 3.4 Bedingter Escape-Hatch Blob-V6 (0-LoC-Guard vor EXP-1-Trigger)

Vor Eintritt eines gemessenen `EXP-1`-Triggers entstehen exakt **`0`** **LoC** für `Blob-V6` [V][D]. Ein Architekturtest in `tests/arch` blockiert jede Verwendung von `INCOMPAT_BLOB_V6_ACTIVE` bis zur expliziten Gate-Freigabe [D]. Ausschließlich wenn `EXP-1` auf dem eingefrorenen `Single-Truth-8R`-Prüfling eine reale Block-WA `>= 6,0×` (`grp = 1`, 2–3 KiB) bei bestandenem `AB-6` (`100 Erases @30k <= 5 s`) misst (Stop-Loss `<= 9 PW`), wird `Blob-V6` mit exakt folgenden Parametern aktiviert [V][D]:

  

- **Auslagerungsschwelle &** **`BlobRef`** **(****`48 B`****):** Werte `>= 1.024 B` (v. a. `0x05`-Chunks und `f32`-Vektoren) wandern in `blob-{blob_file_id:016x}.ctxb`; in `SSTable V5` steht `tag: u8 (=0xB6) | flags: u8 | reserved: u16 (=0) | blob_file_id: u64le | offset: u64le | len: u32le | subject_id: u64le | value_blake3_128: [u8; 16]` (`48 B`).
    
- **Binärlayout** **`blob-{id:016x}.ctxb`****:** `4.096-B`-Header (`magic b"CTXBLB06"`, `version = 6`, `store_id[16]`, `blob_file_id: u64le`, `min_seq: u64le`, `boot_epoch: u64le`, Null-Padding bis `4064`, `header_blake3[32]`), 8-B-ausgerichtete Blob-Records (`40 B` Kopf `b"BLB6"` + bei Verschlüsselung `48 B` `nonce[12] | cmt4[32] | rsv[4]` + Chiffrat + `16 B` AEAD-Tag), `64-B`-Footer (`b"CTXBLFE6"`, `record_count: u64`, `live_bytes: u64`, `reserved[8]`, `footer_blake3[32]`).
    
- **Publikation, QD4-Prefetch & FADE-Blob-GC:** Aufnahme in `MANIFEST` v3 strikt per `DurableFileWitness` im TLV `0x0002` + `INCOMPAT_BLOB_V6_ACTIVE`; `KvCursor`/`StoreRescoreReader` bündeln Blob-Reads in Offset-Reihenfolge mit QD4-Prefetch; FADE-Blob-GC kompaktiert `.ctxb`-Dateien ab `garbage_ratio >= 0,30` oder bei aktivem `erase(..., Purged)` ohne `Subject-DEK` und entfernt Altdateien per `unlink + sync_dir` erst nach `FileLease::is_released()`.
    

---

## 4. Synchroner 0-Tokio-Kern, CommitActor/MaintActor, CommitTicket, Compile-Time-RankedMutex und Sync-Ports (Paket C)

### 4.1 Vergleichende Evaluation der Sync-Concurrency-Architektur

Für die vollständige Entkopplung von Ring 1 (`contextra-store`) von `tokio` wurden vier Rust-Concurrency-Muster auf MSRV `1.89.0`, 0-`unsafe`, Loom-/Shuttle-Testbarkeit, Latenz und P0–P3-Backpressure verglichen [Q][D]:

  

|**Option**|**MSRV `<= 1.89`**|**`0 unsafe` in Ring 1**|**Loom-/Shuttle-Verifizierbarkeit**|**Latenz & P0–P3-Backpressure**|**Urteil**|
|---|---|---|---|---|---|
|**Dedizierte** **`std::thread`****-Aktoren + eigene bounded Multi-Lane-Queue (****`sync_prim::{Mutex, Condvar}`****) +** **`CommitTicket`** **(****`Waker`****-Bridge, analog** **`sled`****/Fjall-Writer-Muster)**|Ja (Stdlib)|**100 %** **`0 unsafe`**|**Vollständig** (alle Primitiven hinter `sync_prim.rs`)|Direkte `P0`–`P3`-Priorisierung, 1/8 Fair-Share, `AdaptiveBatchPolicy`, 0 Executor-Hops|**Verbindlich gewählt** **`[D]`**|
|`flume` (0-`unsafe` MPMC-Channel)|Ja|Ja (`0 unsafe`)|**Nein:** interne Spinlocks/Waiter nicht durch Loom/Shuttle instrumentierbar|Keine native P0–P3-Prioritätsqueue (4 getrennte Channels nötig)|Abgelehnt|
|`crossbeam-channel`|Ja|**Nein** (umfangreiches `unsafe`)|**Nein:** inkompatibel mit Loom und Shuttle|`select!` schwergewichtig und nicht deterministisch|Abgelehnt|
|`parking_lot` direkt ohne Fassade|Ja|Intern `unsafe` in Dep|**Nein:** Loom/Shuttle erfassen `parking_lot`-Atomics nicht|Kein Prioritäts-Queueing eingebaut|Nur als `std`-Backend hinter `sync_prim.rs`|

`contextra-store` verwendet exakt zwei dedizierte OS-Threads (`ctx-commit` und `ctx-maint` über `sync_prim::thread::Builder`), eine eigene `0-unsafe` Multi-Lane-Queue (`P0`–`P3`) sowie ein `0-unsafe` `CommitTicket` über `sync_prim::{Arc, Mutex, Condvar, AtomicBool}` [D]. Das bringt null neue Laufzeit-Crates, volle MSRV-`1.89.0`-Kompatibilität, 100 % Loom-/Shuttle-Abdeckung und `0 tokio` in Ring 0 und Ring 1 [D].

  

### 4.2 Vollständige Spezifikation lsm/commit_actor.rs und 0-unsafe CommitTicket

**State-Machine** **`ctx-commit`** **(****`CommitActor`****):** Der Commit-Thread führt die Zustände `Running`, `DegradedNoSpace` (nach `ENOSPC`/`EDQUOT` und `EraseReserve::release()`: nur `Erase`- und Metadaten-Commits zugelassen, Schreib-Commits erhalten `Rejected(ReadOnlyDegraded)`), `Poisoned(PoisonCauseKind)` (`fsyncgate` nach `EIO`/`ESTALE`/`WriteZero`: 0 weitere `fsync`s, alle wartenden Tickets sofort `DurabilityOutcomeUnknown`, neue Einreichungen `Rejected(Poisoned)`), `Draining` (Annahme geschlossen, `P0` zuerst leeren, letzter `fdatasync`) und `Closed` [D]. `LaneQueue` verwaltet vier `VecDeque<PendingCommit>` (`P0`–`P3`) unter `RankedMutex<LaneState, RANK_LANES>` (`RANK = 10`) mit Gesamtkapazität `1.024` (50 % hart für `P0` reserviert). Pro Group-Commit-Zyklus entnimmt `ctx-commit` bis zu `GROUP_MAX_ITEMS = 16` Einträge: `P0` löst ohne Wartezeit (`0 µs`) aus; bei `P1`–`P3` wartet `cvar.wait_timeout` höchstens `AdaptiveBatchPolicy::delay_us(in_flight, has_p0)` (gedeckt auf `GROUP_WINDOW_US_MAX = 250 µs` für `Edge`/`Standard`/`Regulated`, `1.500 µs` für `Micro`, `0 µs` bei Einzelschreiber) [V][D]. Jede volle 16er-Gruppe reserviert mindestens 2 Plätze (`1/8`) für wartende niedrigere Lanes, um Verhungern unter P0-Dauerlast auszuschließen [V][D]. Die feste Ausführungsfolge pro Gruppe lautet: (1) FCW-Versionsprüfung gegen `CatalogKv` + Budget-Check, (2) monotone `CommitSeq`- und `ChunkSlot`-Vergabe, (3) Kodierung in `write_buf` (anschließend `shrink_to(MAX_RETAINED_WRITE_BUF)`), (4) `pwrite` + genau ein `fdatasync` (bzw. `fsync` bei Segmentwachstum), (5) bei `EIO` sofort `fsyncgate`, (6) bei Erfolg sequenzielles `CommitApplier::apply_view(&DurableView)` + MemTable-Insert, (7) `visible_seq.store(last_seq, Release)` + Abschließen aller `CommitTicket`s mit `Condvar::notify_all` und `Waker::wake` strikt außerhalb jedes Locks [D].

  

**State-Machine** **`ctx-maint`** **(****`MaintActor`****):** Der Wartungs-Thread wartet über `Arc<(RankedMutex<MaintInbox, RANK_FLUSH_COMPACT>, Condvar)>` und priorisiert Aufgaben deterministisch: (1) `Shutdown` (sofortiges Setzen des pegelbasierten `CancelFlag`), (2) `FlushMemtable` (MemTable → `SSTable V5` + `FADE1` → `DurableFileWitness` → `MANIFEST` v3 Rollover → `PendingDelete` für alte WAL-Segmente), (3) `PendingDeleteDrain` (Backoff `100 ms..30 s`, prüft `FileLeaseRegistry` vor `unlink + sync_dir`), (4) `FadeCompaction` (4 Trigger aus §3.3, gedrosselt über `IoRateLimit`), (5) `SpaceRecovery` (`EraseReserve::refill()` nach Freiplatz), (6) `BackgroundScrub` (`INV-SCRUB-1`, gedrosselt) [D].

  

Der nachfolgende `CommitTicket`-Entwurf ist vollständig 0-`unsafe`, frei von `std::time::Instant::now` (Zeitprüfung über den injizierten `Clock`-Port gemäß `clippy.toml` `P28` [V]), frei von `CommitSeq::from_wire` (`D-94`-konform [V]) und behandelt gecancelte Futures ohne Waker-Leaks [D]:

  

```rust
// crates/contextra-store/src/lsm/commit_ticket.rs
#![forbid(unsafe_code)]

use core::future::Future;
use core::pin::Pin;
use core::task::{Context, Poll, Waker};
use std::time::Duration;

use contextra_ports::{Clock, CommitHandle, CommitOutcome};
use contextra_types::{CommitSeq, ContextraError};

use crate::sync_prim::{
    atomic::{AtomicBool, Ordering},
    Arc, Condvar, Mutex, StdArc,
};

struct TicketSlot {
    outcome: Option<CommitOutcome>,
    committed_seq: Option<CommitSeq>,
    waker: Option<Waker>,
    consumed: bool,
}

struct TicketInner {
    done: AtomicBool,
    clock: StdArc<dyn Clock>,
    /// Innerster Leaf-Lock (`RANK_TICKET = 80`): erwirbt niemals einen weiteren Lock und wird
    /// vor jedem `Condvar::notify_all()` und `Waker::wake()` freigegeben.
    state: Mutex<TicketSlot>,
    cvar: Condvar,
}

/// Sender-Hälfte im `CommitActor` (`ctx-commit`). Darf genau einmal abgeschlossen werden.
pub struct CommitCompleter {
    inner: Arc<TicketInner>,
    completed: bool,
}

/// 0-`unsafe`, deadlock- und lost-wakeup-freies Ticket für synchrones Warten und `Future::await`.
pub struct CommitTicket {
    inner: Arc<TicketInner>,
}

/// Erzeugt ein zusammengehöriges Paar aus `(CommitCompleter, CommitTicket)`.
#[must_use]
pub fn commit_ticket_pair(clock: StdArc<dyn Clock>) -> (CommitCompleter, CommitTicket) {
    let inner = Arc::new(TicketInner {
        done: AtomicBool::new(false),
        clock,
        state: Mutex::new(TicketSlot {
            outcome: None,
            committed_seq: None,
            waker: None,
            consumed: false,
        }),
        cvar: Condvar::new(),
    });
    (
        CommitCompleter {
            inner: Arc::clone(&inner),
            completed: false,
        },
        CommitTicket { inner },
    )
}

impl CommitCompleter {
    /// Schließt das Ticket ab. `Condvar::notify_all` und `Waker::wake` laufen strikt außerhalb des Locks.
    pub fn complete(mut self, outcome: CommitOutcome) {
        self.completed = true;
        let seq = match outcome {
            CommitOutcome::Committed(ref receipt) => Some(receipt.seq),
            CommitOutcome::Rejected(_) | CommitOutcome::DurabilityOutcomeUnknown { .. } => None,
        };
        let waker = {
            let mut guard = self.inner.state.lock();
            guard.committed_seq = seq;
            guard.outcome = Some(outcome);
            self.inner.done.store(true, Ordering::Release);
            guard.waker.take()
        };
        self.inner.cvar.notify_all();
        if let Some(w) = waker {
            w.wake();
        }
    }
}

impl Drop for CommitCompleter {
    fn drop(&mut self) {
        if !self.completed {
            let waker = {
                let mut guard = self.inner.state.lock();
                if guard.outcome.is_none() {
                    guard.outcome = Some(CommitOutcome::DurabilityOutcomeUnknown {
                        reason: "commit actor terminated before completing ticket".into(),
                    });
                }
                self.inner.done.store(true, Ordering::Release);
                guard.waker.take()
            };
            self.inner.cvar.notify_all();
            if let Some(w) = waker {
                w.wake();
            }
        }
    }
}

impl CommitTicket {
    /// Lockfreier Fast-Path vor Abschluss (`None`); nach Abschluss typisierte `CommitSeq`.
    #[must_use]
    pub fn poll_seq(&self) -> Option<CommitSeq> {
        if !self.inner.done.load(Ordering::Acquire) {
            return None;
        }
        let guard = self.inner.state.lock();
        guard.committed_seq
    }

    /// Blockiert den aktuellen Thread bis zum Abschluss des Commits.
    #[must_use]
    pub fn wait_blocking(self) -> CommitOutcome {
        let mut guard = self.inner.state.lock();
        while guard.outcome.is_none() {
            guard = self.inner.cvar.wait(guard);
        }
        guard.consumed = true;
        guard.outcome.take().unwrap_or_else(|| {
            CommitOutcome::DurabilityOutcomeUnknown {
                reason: "commit ticket outcome already consumed".into(),
            }
        })
    }

    /// Blockiert höchstens `timeout` (Zeitmessung strikt über `Clock::monotonic_nanos`).
    /// Fristablauf liefert `DurabilityOutcomeUnknown` (`SPEC §4 R-6`, `B-104`).
    #[must_use]
    pub fn wait_timeout_blocking(self, timeout: Duration) -> CommitOutcome {
        if self.inner.done.load(Ordering::Acquire) {
            return self.wait_blocking();
        }
        let timeout_ns = u64::try_from(timeout.as_nanos()).unwrap_or(u64::MAX);
        let deadline_ns = self
            .inner
            .clock
            .monotonic_nanos()
            .saturating_add(timeout_ns);
        let mut guard = self.inner.state.lock();
        while guard.outcome.is_none() {
            let now_ns = self.inner.clock.monotonic_nanos();
            if now_ns >= deadline_ns {
                guard.waker = None;
                return CommitOutcome::DurabilityOutcomeUnknown {
                    reason: "commit wait timeout expired; durability outcome unknown".into(),
                };
            }
            let remaining = Duration::from_nanos(deadline_ns.saturating_sub(now_ns));
            let (next_guard, timed_out) = self.inner.cvar.wait_timeout(guard, remaining);
            guard = next_guard;
            if timed_out && guard.outcome.is_none() {
                guard.waker = None;
                return CommitOutcome::DurabilityOutcomeUnknown {
                    reason: "commit wait timeout expired; durability outcome unknown".into(),
                };
            }
        }
        guard.consumed = true;
        guard.outcome.take().unwrap_or_else(|| {
            CommitOutcome::DurabilityOutcomeUnknown {
                reason: "commit ticket outcome already consumed".into(),
            }
        })
    }
}

impl Future for CommitTicket {
    type Output = CommitOutcome;

    fn poll(self: Pin<&mut Self>, cx: &mut Context<'_>) -> Poll<Self::Output> {
        let mut guard = self.inner.state.lock();
        if let Some(outcome) = guard.outcome.take() {
            guard.consumed = true;
            guard.waker = None;
            return Poll::Ready(outcome);
        }
        if guard.consumed {
            return Poll::Ready(CommitOutcome::Rejected(ContextraError::Internal(
                "CommitTicket polled after completion".into(),
            )));
        }
        match guard.waker.as_mut() {
            Some(existing) if existing.will_wake(cx.waker()) => {}
            slot => *slot = Some(cx.waker().clone()),
        }
        Poll::Pending
    }
}

impl Drop for CommitTicket {
    fn drop(&mut self) {
        if !self.inner.done.load(Ordering::Acquire) {
            let mut guard = self.inner.state.lock();
            guard.waker = None;
        }
    }
}

impl CommitHandle for CommitTicket {
    fn wait(self: Box<Self>) -> CommitOutcome {
        (*self).wait_blocking()
    }

    fn wait_timeout(self: Box<Self>, timeout: Duration) -> CommitOutcome {
        (*self).wait_timeout_blocking(timeout)
    }

    fn poll_seq(&self) -> Option<CommitSeq> {
        CommitTicket::poll_seq(self)
    }
}
```

### 4.3 Vollständige Tokio- und Altlasten-Entkopplungs-Migration

Gemäß dem exakten `Datei:Zeile`-Inventar am HEAD `557a91ed5` [V] werden sämtliche `tokio`-, `tokio-util`-, `futures`-, `ahash`-, `rand`- und `memmap2`-Fundstellen in `crates/contextra-store` wie folgt abgelöst:

  

|**Betroffene Dateien am HEAD `557a91ed5` `[V]`**|**Altes Konstrukt**|**Deterministischer 0-`tokio`-Ersatz `[D]`**|
|---|---|---|
|`io_seam.rs:507..732`, `erasure/journal.rs:1296..1551`, `manifest/{core,rollover}.rs`, `lsm/actor.rs:1160..2209`, `lsm/flush.rs:96`, `lsm/recovery.rs:1316`|`tokio::task::spawn_blocking` (36 Prod-Refs)|Direkter synchroner Aufruf in `ctx-commit`/`ctx-maint` bzw. im Aufrufer-Thread (kein Executor-Thread-Hop)|
|`compaction/engine.rs:383..1164`, `lsm/actor.rs:792`, `lsm/flush.rs:82,130`, `lsm/lifetime.rs:28`, `lsm/ops/segment_merge.rs:82..114`|`tokio_util::sync::CancellationToken` & `TaskTracker`|`CancelFlag` (`Arc<(Mutex<bool>, Condvar)>` + `AtomicBool` Fast-Path) + `JoinHandle` für exakt 2 Threads (`ctx-commit`, `ctx-maint`)|
|`erasure/mod.rs:900..927`, `erasure/pending.rs:13..313`, `lsm/actor.rs:118,314`, `lsm/engine.rs:61,234,251`, `lsm/flush.rs:81,128`, `lsm/recovery.rs:1145`|`tokio::sync::Notify` (Lost-Wakeup-anfällig)|Zustandsbehaftetes `SignalFlag` (`Arc<(Mutex<bool>, Condvar)>`, pegelbasiert; schließt `B-55c`-Punkt 1)|
|`compaction/engine.rs:1174`, `erasure/pending.rs:283,312`, `lsm/actor.rs:381,1809`, `lsm/engine.rs:262`, `lsm/flush.rs:85,136,165`|`tokio::select!` & `tokio::time::{sleep, interval, timeout}`|Synchroner Event-Loop auf `LaneQueue`/`MaintInbox` mit `cvar.wait_timeout` + injiziertem `Clock`-Port|
|`compaction/engine.rs:95`, `erasure/purge_lsm.rs:28`, `lsm/lock_order.rs:297..366`, `lsm/ops/compaction.rs:19`, `lsm/pins.rs:81,106`, `lsm/recovery.rs:1157`, `manifest/core.rs:239,392`|`tokio::sync::{Mutex, RwLock, OnceCell}`|`RankedMutex<T, RANK>` / `RankedRwLock<T, RANK>` (`lsm/ranked_mutex.rs`) bzw. `std::sync::OnceLock` / `AtomicBool`|
|`compaction/engine.rs:211,346`, `io_budget.rs:14`, `lsm/engine.rs:25,69,115`, `system_pressure.rs`|`tokio::sync::watch`|`SeqWaiter` (`AtomicU64` + `Mutex<Vec<Waker>>` + `Condvar`) bzw. `AtomicU8` für `PressureLevel`|
|`lsm/scan.rs:198`, `sstable/reader.rs:1462`, `sstable/reader_ext.rs:28,79`, `sstable/stream.rs:25`|`tokio::task::consume_budget().await`|Kooperatives `stop: &dyn Fn() -> bool` alle `SCAN_STOP_CHECK_STRIDE = 64` Schritte (bereits in `BorrowingScan`)|
|`erasure/gate.rs:7`, `sstable/block_cache.rs:392,416`, `txn/buffer.rs:41,388,1431`|`ahash::{AHashMap, AHashSet, RandomState}`|`contextra_types::DetMap` (`gate.rs`), `twox_hash::XxHash3_64::oneshot_with_seed` für `BlockCache`-Shard-Hashing (`block_cache.rs`), Löschung `txn/buffer.rs`|
|`key_source.rs:21,22`, `sstable/tests.rs:354`, `lsm/actor.rs:394`|`rand::rngs::OsRng` / `rand::random`|`key_source.rs` delegiert an `contextra_crypto::fill_csprng(&mut buf)` (`OSRNG_ALLOWLIST` schrumpft auf 1 Datei `contextra-crypto/src/zufall.rs`); Tests nutzen `SeededRng::new(fixed_seed)`|
|`deny.toml` (`TRANSITION E29`)|5 Ausnahmen für Ring 0/1 (`crypto`, `ports`, `store`, `text`, `vector`)|Nach Abschluss von `DR1-19` (und DR-2 `B-405`/`B-356`) alle 5 `TRANSITION E29`-Zeilen vor `2027-04-30` entfernen|

### 4.4 Compile-Time-RankedMutex und LockScope (lsm/ranked_mutex.rs)

Die Compile-Time-Durchsetzung der vollständigen Lock-Ordnung (`INV-LOCK-1`, `SPEC §4 R-5`) nutzt Rust-`1.79+`-stabile **Inline-****`const`****-Blöcke** (`const { assert!(RANK > HELD, ...) }`) ohne Nightly-`generic_const_exprs` [Q][D]. Durch disjunktes Field-Borrowing (`guard.split_mut()`) erzwingt der Borrow-Checker gleichzeitig striktes LIFO-Entsperren und verhindert jedes Ausweichen auf das äußere `LockScope` [D]. Weil Inline-`const`-Assertions Post-Monomorphization-Errors auslösen (die erst bei Codegen/`cargo build`/`cargo test`, nicht zuverlässig bei bloßem `cargo check` feuern [Q]), sind `trybuild`-Compile-Fail-Tests in `crates/contextra-store/tests/ranked_mutex_compile_fail.rs` zwingender Bestandteil der CI [D].

  

```rust
// crates/contextra-store/src/lsm/ranked_mutex.rs
#![forbid(unsafe_code)]

use core::cell::Cell;
use core::marker::PhantomData;
use core::ops::{Deref, DerefMut};

use contextra_types::{ContextraError, Result};

use crate::sync_prim::{Mutex, MutexGuard, RwLock, RwLockReadGuard, RwLockWriteGuard};

/// Verbindliche Lock-Ränge für `Single-Truth-8R` (`SPEC §4 R-5`).
pub const RANK_ROOT: u8 = 0;
pub const RANK_DOC_STRIPES: u8 = 5;
pub const RANK_LANES: u8 = 10;
pub const RANK_FLUSH_COMPACT: u8 = 20;
pub const RANK_MANIFEST: u8 = 30;
pub const RANK_VIEW: u8 = 40;
pub const RANK_KEYS: u8 = 50;
pub const RANK_PINS: u8 = 60;
pub const RANK_PENDING_DEL: u8 = 65;
pub const RANK_CACHE_SHARD: u8 = 70;
pub const RANK_TICKET: u8 = 80;

thread_local! {
    static ROOT_SCOPE_ACTIVE: Cell<bool> = const { Cell::new(false) };
}

struct RootResetGuard;

impl Drop for RootResetGuard {
    fn drop(&mut self) {
        ROOT_SCOPE_ACTIVE.with(|flag| flag.set(false));
    }
}

/// Zero-Sized-Token mit statischem Höchst-Rang `HELD` (`!Send`, `!Sync`).
pub struct LockScope<const HELD: u8> {
    _not_send_sync: PhantomData<*mut ()>,
}

impl LockScope<RANK_ROOT> {
    /// Eintrittspunkt je Thread-Wurzel (höchstens 1 aktiv pro Thread, fail-closed ohne Panic).
    pub fn with_root<R>(f: impl FnOnce(&mut LockScope<RANK_ROOT>) -> R) -> Result<R> {
        let already_active = ROOT_SCOPE_ACTIVE.with(|flag| {
            if flag.get() {
                true
            } else {
                flag.set(true);
                false
            }
        });
        if already_active {
            return Err(ContextraError::Internal(
                "INV-LOCK-1: nested LockScope::with_root on same thread forbidden".into(),
            ));
        }
        let _reset = RootResetGuard;
        let mut root = LockScope {
            _not_send_sync: PhantomData,
        };
        Ok(f(&mut root))
    }
}

#[derive(Debug)]
pub struct RankedMutex<T, const RANK: u8> {
    inner: Mutex<T>,
}

impl<T, const RANK: u8> RankedMutex<T, RANK> {
    pub fn new(value: T) -> Self {
        const {
            assert!(RANK > RANK_ROOT, "INV-LOCK-1: RANK 0 ist fuer ROOT reserviert");
        }
        Self {
            inner: Mutex::new(value),
        }
    }

    /// Erwirbt die Sperre. Kompiliert nur bei streng steigendem Rang (`RANK > HELD`).
    pub fn lock<'m, 's, const HELD: u8>(
        &'m self,
        _scope: &'s mut LockScope<HELD>,
    ) -> RankedMutexGuard<'m, 's, T, RANK> {
        const {
            assert!(
                RANK > HELD,
                "INV-LOCK-1 Verletzung: Lock-Rang muss strikt steigen (RANK > HELD)"
            );
        }
        RankedMutexGuard {
            guard: self.inner.lock(),
            scope: LockScope {
                _not_send_sync: PhantomData,
            },
            _parent: PhantomData,
        }
    }
}

pub struct RankedMutexGuard<'m, 's, T, const RANK: u8> {
    guard: MutexGuard<'m, T>,
    scope: LockScope<RANK>,
    _parent: PhantomData<&'s mut ()>,
}

impl<'m, 's, T, const RANK: u8> RankedMutexGuard<'m, 's, T, RANK> {
    #[inline]
    pub fn split_mut(&mut self) -> (&mut T, &mut LockScope<RANK>) {
        (&mut *self.guard, &mut self.scope)
    }

    #[inline]
    pub fn scope_mut(&mut self) -> &mut LockScope<RANK> {
        &mut self.scope
    }
}

impl<T, const RANK: u8> Deref for RankedMutexGuard<'_, '_, T, RANK> {
    type Target = T;
    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.guard
    }
}

impl<T, const RANK: u8> DerefMut for RankedMutexGuard<'_, '_, T, RANK> {
    #[inline]
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.guard
    }
}

#[derive(Debug)]
pub struct RankedRwLock<T, const RANK: u8> {
    inner: RwLock<T>,
}

impl<T, const RANK: u8> RankedRwLock<T, RANK> {
    pub fn new(value: T) -> Self {
        const {
            assert!(RANK > RANK_ROOT, "INV-LOCK-1: RANK 0 ist fuer ROOT reserviert");
        }
        Self {
            inner: RwLock::new(value),
        }
    }

    pub fn read<'m, 's, const HELD: u8>(
        &'m self,
        _scope: &'s mut LockScope<HELD>,
    ) -> RankedRwLockReadGuard<'m, 's, T, RANK> {
        const {
            assert!(
                RANK > HELD,
                "INV-LOCK-1 Verletzung: RwLock::read erfordert RANK > HELD"
            );
        }
        RankedRwLockReadGuard {
            guard: self.inner.read(),
            scope: LockScope {
                _not_send_sync: PhantomData,
            },
            _parent: PhantomData,
        }
    }

    pub fn write<'m, 's, const HELD: u8>(
        &'m self,
        _scope: &'s mut LockScope<HELD>,
    ) -> RankedRwLockWriteGuard<'m, 's, T, RANK> {
        const {
            assert!(
                RANK > HELD,
                "INV-LOCK-1 Verletzung: RwLock::write erfordert RANK > HELD"
            );
        }
        RankedRwLockWriteGuard {
            guard: self.inner.write(),
            scope: LockScope {
                _not_send_sync: PhantomData,
            },
            _parent: PhantomData,
        }
    }
}

pub struct RankedRwLockReadGuard<'m, 's, T, const RANK: u8> {
    guard: RwLockReadGuard<'m, T>,
    scope: LockScope<RANK>,
    _parent: PhantomData<&'s mut ()>,
}

impl<'m, 's, T, const RANK: u8> RankedRwLockReadGuard<'m, 's, T, RANK> {
    #[inline]
    pub fn split(&mut self) -> (&T, &mut LockScope<RANK>) {
        (&*self.guard, &mut self.scope)
    }
}

impl<T, const RANK: u8> Deref for RankedRwLockReadGuard<'_, '_, T, RANK> {
    type Target = T;
    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.guard
    }
}

pub struct RankedRwLockWriteGuard<'m, 's, T, const RANK: u8> {
    guard: RwLockWriteGuard<'m, T>,
    scope: LockScope<RANK>,
    _parent: PhantomData<&'s mut ()>,
}

impl<'m, 's, T, const RANK: u8> RankedRwLockWriteGuard<'m, 's, T, RANK> {
    #[inline]
    pub fn split_mut(&mut self) -> (&mut T, &mut LockScope<RANK>) {
        (&mut *self.guard, &mut self.scope)
    }
}

impl<T, const RANK: u8> Deref for RankedRwLockWriteGuard<'_, '_, T, RANK> {
    type Target = T;
    #[inline]
    fn deref(&self) -> &Self::Target {
        &self.guard
    }
}

impl<T, const RANK: u8> DerefMut for RankedRwLockWriteGuard<'_, '_, T, RANK> {
    #[inline]
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.guard
    }
}
```

Alle Store-Locks werden vollständig dem folgenden `LOCK_INVENTORY` zugeordnet; das `tests/arch/tests/lock_rank.rs`-Gate erlaubt im Produktionscode von `contextra-store` ausschließlich `RankedMutex`/`RankedRwLock` sowie die dokumentierte Leaf-Ausnahme `CommitTicket` (`RANK_TICKET = 80`, da `Future::poll` keinen `&mut LockScope` entgegennimmt und intern niemals weitere Locks erwirbt) [D]:

  

|**Rang**|**Konstante**|**Lock-Typ & Eigentümer**|**Disk-I/O erlaubt?**|**Schutzgegenstand & Haltedauer**|
|---|---|---|---|---|
|`0`|`RANK_ROOT`|`LockScope<0>` (Thread-Wurzel)|—|Einstiegspunkt, höchstens 1 aktiv pro Thread|
|`5`|`RANK_DOC_STRIPES`|Engine-Dokumentsperren (Ring 3)|Nein|Serialisiert Dokument-`erase` bis `Gated`|
|`10`|`RANK_LANES`|`RankedMutex<LaneState, 10>` (`CommitActor`)|Nein|`P0`–`P3` Warteschlangen, Batch-Drain (< 5 µs)|
|`20`|`RANK_FLUSH_COMPACT`|`RankedMutex<MaintInbox, 20>` (`MaintActor`)|Nein|Serialisiert Flush-, FADE-Compaction- und Erase-Job-Start|
|`30`|`RANK_MANIFEST`|`RankedMutex<ManifestV3State, 30>` (`manifest/v3.rs`)|**Ja (einzige Disk-I/O-Sperre im Store)**|Atomarer `MANIFEST` v3 Rollover + `fdatasync` + `rename` + `sync_dir`|
|`40`|`RANK_VIEW`|`RankedRwLock<Arc<SuperVersion>, 40>` (`SuperVersionCell`)|Nein|Ersetzt `arc-swap` (`G3`-konform): Leser klont `Arc`, Writer tauscht Pointer|
|`50`|`RANK_KEYS`|`RankedRwLock<SubjectKeyCache, 50>` (`SubjectKeyStore`)|Nein|RAM-Key-Map (wird erst nach `subjects.kdb`-Disk-Commit getauscht)|
|`60`|`RANK_PINS`|`RankedMutex<PinTable, 60>` (`SnapshotRegistry`) + `StoreGate::snap`|Nein|Aktive MVCC-Snapshots, `gc_horizon`, Live-`ReadGate`-Snapshot|
|`65`|`RANK_PENDING_DEL`|`RankedMutex<PendingState, 65>` (`PendingDelete`)|Nein (`unlink` strikt außerhalb!)|Liste obsoleter Dateien & Backoff-Zustand|
|`70`|`RANK_CACHE_SHARD`|`RankedRwLock<S3FifoState, 70>` (`BlockCache`) + `MemTable::shards`|Nein|64 × 128-B-`CachePadded` S3-FIFO-Shards / MemTable-Shards|
|`80`|`RANK_TICKET`|Leaf-`Mutex<TicketSlot>` (`CommitTicket`)|Nein (`wake`/`notify` außerhalb!)|Innerster Leaf-Lock für Ergebnis + `Waker`|

### 4.5 Exakte synchrone Port-Verträge (contextra-ports B-152/B-153) — DR-1/DR-2-Nahtstelle

Am HEAD `557a91ed5` sind `KvRead`, `KvCursor`, `IndexCache`, `IndexCacheMeta`, `BackupSource`, `BootClock::boot_uuid`, `Vfs::{open_direct, advise_dontneed, advise_random, fs_class}` und `DurableView` bereits in `contextra-ports` vorhanden [V]. `KeyProvider` liegt in Ring 0 unter `crates/contextra-crypto/src/provider.rs:41` [V] und bleibt dort unverändert, damit `contextra-types` frei von `zeroize` bleibt und kein Ring-Zyklus entsteht [D]. Zur Vervollständigung der unveränderlichen DR-1/DR-2-Nahtstelle werden in `DR1-04` exakt zwei additive Ergänzungen eingespielt:

  

1. **Neues Modul** **`crates/contextra-ports/src/commit_sink.rs`** **(****`CommitHandle`****,** **`CommitSink`****,** **`EraseOutcome`****):**
    

```rust
// crates/contextra-ports/src/commit_sink.rs
#![forbid(unsafe_code)]

use std::sync::Arc;
use std::time::Duration;

use contextra_types::{CommitLane, CommitSeq, ContextraError, Result};

use crate::commit_applier::{CommitOutcome, CommitReceipt, CommitRequest, StagedOp};

/// Objektsicheres, nicht-blockierendes Ticket eines eingereichten Commits (`SPEC §5.9`, `B-152`).
pub trait CommitHandle: Send {
    fn wait(self: Box<Self>) -> CommitOutcome;
    fn wait_timeout(self: Box<Self>, timeout: Duration) -> CommitOutcome;
    fn poll_seq(&self) -> Option<CommitSeq>;
}

/// Synchroner, nicht-blockierender Schreib-Port des Speicherkerns (`SPEC §5.9`, `B-152`).
pub trait CommitSink: Send + Sync {
    fn submit(&self, lane: CommitLane, req: CommitRequest) -> Result<Box<dyn CommitHandle>>;

    fn submit_opaque(&self, lane: CommitLane, ops: Vec<StagedOp>) -> Result<Box<dyn CommitHandle>> {
        self.submit(lane, CommitRequest::SubmitBatch { ops })
    }

    /// Bequemlichkeits-Helfer nur für CLI-/Verwaltungspfade.
    /// In Ring 3 (`contextra-engine`) durch `tests/arch` verboten (`INV-ASYNC-1`).
    fn commit_opaque_blocking(
        &self,
        lane: CommitLane,
        ops: Vec<StagedOp>,
    ) -> Result<CommitReceipt> {
        let handle = self.submit_opaque(lane, ops)?;
        match handle.wait() {
            CommitOutcome::Committed(receipt) => Ok(receipt),
            CommitOutcome::Rejected(err) => Err(err),
            CommitOutcome::DurabilityOutcomeUnknown { reason } => {
                Err(ContextraError::DurabilityOutcomeUnknown { reason })
            }
        }
    }
}

impl<T: CommitSink + ?Sized> CommitSink for Arc<T> {
    fn submit(&self, lane: CommitLane, req: CommitRequest) -> Result<Box<dyn CommitHandle>> {
        (**self).submit(lane, req)
    }
}

/// Typisiertes Ergebnis eines `erase(..., Purged)`-Aufrufs (`SPEC-IMPL-8R §1.3`, `B-535`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum EraseOutcome {
    /// Alle Dateien physisch entfernt, `verify-erased` Stufe 1 & 2 mit 0 Funden bestanden.
    Purged { purged_seq: CommitSeq },
    /// Aktiver `LegalHold`: Dokumente auf `Hold-DEK` umgeschlüsselt (`EraseStage::Restricted`).
    Restricted { held_docs: u64, purged_seq: CommitSeq },
    /// `unlink`/`sync_dir` durch `FileLease` oder `EBUSY` blockiert; kein `DeletionProofV4` ausgestellt.
    PendingUnlink { outstanding_files: usize },
}
```

2. **Additive Erweiterung von** **`KvCursor`** **(****`crates/contextra-ports/src/kv_read.rs`****):** `KvCursor` behält `advance(&mut self) -> Result<Option<(&[u8], &[u8])>>` und `seek(&mut self, target: &[u8]) -> Result<()>` exakt unverändert [V] und erhält additiv die Default-Methode `advance_stoppable(&mut self, should_stop: &dyn Fn() -> bool) -> Result<Option<(&[u8], &[u8])>>` (prüft `should_stop()` alle `DEADLINE_CHECK_STRIDE = 64` Schritte und gibt bei Abbruch `Err(ContextraError::Timeout(...))` zurück), die `BorrowingScan` zero-alloc bedient [D].
    

**`D-194`****-Übergangsadapter für** **`contextra-engine`****:** Zwischen `DR1-16` (Aktivierung von `CommitActor` und `CommitSink`) und `DR1-19` (`B-153` Löschung von `StorageEngine`) stellt `LsmStorage` die neuen synchronen Ports (`KvRead`, `KvCursor`, `CommitSink`, `IndexCache`, `BackupSource`) bereit und exponiert gleichzeitig in einem strikt isolierten Übergangsmodul `lsm/legacy_bridge.rs` die alten Signaturen (`submit_commit` als dünne 3-Zeilen-Brücke über `CommitTicket::await`, bereits ohne `tokio`-Crate-Abhängigkeit, da `core::future::Future` Teil der Stdlib ist). Sobald DR-2 die drei Aufrufer (`B-713` Engine, `B-405` Text, `B-356` Vector) umgestellt hat und `rg 'StorageEngine' crates/ --glob '*.rs'` außerhalb von `contextra-ports` exakt `0` Treffer ergibt, löscht `DR1-19` `lsm/legacy_bridge.rs`, `txn/buffer.rs`, `StorageEngine`, `KvPair`, `FrozenViews`, `FrozenCollectionView`, `BoxStream` und `futures-util` rückstandslos [V][D].

  

---

## 5. Linux-Kernel-Probes, O_DIRECT + S3-FIFO, fsyncgate und mlock-Vault (Paket D)

### 5.1 Laufzeit-Syscall-Probes (contextra-sys/src/capabilities.rs)

Weil NVIDIA-Jetson-Ziele auf Linux `5.15` (JetPack 6.x) und Linux `6.8` (JetPack 7.x) laufen, während Server-Hosts Linux `6.14+` und `6.17+` nutzen [V], ist jedes `uname`-Versionsparsing verboten: Kernel-Backports und Dateisystem-Mount-Optionen entkoppeln Fähigkeiten von der Versionsnummer [D]. `KernelCapabilities::probe(data_dir)` führt deshalb beim `open()` genau einmal echte Syscall-Probes auf einer temporären 8-KiB-Datei `.ctx-cap-probe.<pid>.tmp` im `data_dir` aus und löscht sie unmittelbar per `unlink` [D].

  

|**Feature / Syscall**|**Linux-UAPI-Konstante**|**Wert (Hex)**|**Eingeführt ab**|**Fehlercode & verbindlicher Fallback `[D]`**|
|---|---|---|---|---|
|`pwritev2` Sync-Write|`RWF_DSYNC`|`0x0000_0002`|Linux `4.7`|`EOPNOTSUPP` / `EINVAL` → `pwrite` + `fdatasync`|
|`pwritev2` / `preadv2` Uncached|`RWF_DONTCACHE`|`0x0000_0080`|Linux `6.14`|`EOPNOTSUPP` / `EINVAL` → `posix_fadvise(POSIX_FADV_DONTNEED)` (relevant für JetPack 6.x `5.15` & 7.x `6.8`)|
|`statx` / `pwritev2` Torn-Free Atomic|`STATX_WRITE_ATOMIC` / `RWF_ATOMIC`|`0x0001_0000` / `0x0000_0040`|Linux `6.11`|Nicht in `stx_mask` oder `!(unit_min <= 4096 <= unit_max)` → Prüfsummen-Frames (`MFW5`)|
|`fallocate` Hardware-Zeroes|`FALLOC_FL_WRITE_ZEROES`|`0x0000_0080`|Linux `6.17`|`EOPNOTSUPP` / `EINVAL` → `fallocate(0)` + 4-KiB-Prezero|
|`statx` Direct-I/O Alignment|`STATX_DIOALIGN`|`0x0000_2000`|Linux `6.1`|Nicht in `stx_mask` oder `stx_dio_mem_align == 0` → `4_096 B` (`IO_ALIGN`) Fallback|
|`/proc/mounts` `ext4` Journal-Modus|Mount-Option `data=journal`|String-Token|Alle Kernels|**Fail-Closed ablehnen** (`UnsupportedFilesystem`): deaktiviert `O_DIRECT`, `dioread_nolock` und Fast Commit und verdoppelt die WA [Q]|

Die Offsets des 256-Byte-`struct statx` (`include/uapi/linux/stat.h`) sind binärstabil [Q]: `stx_mask` (`0..4`), `stx_dio_mem_align` (`152..156`), `stx_dio_offset_align` (`156..160`), `stx_subvol` (`160..168`), `stx_atomic_write_unit_min` (`168..172`), `stx_atomic_write_unit_max` (`172..176`), `stx_atomic_write_segments_max` (`176..180`). Eine eigene `#[repr(C)] struct RawStatx` mit `const _: () = assert!(core::mem::size_of::<RawStatx>() == 256);` macht die Probe unabhängig von älteren `libc`-Crate-Definitionen [D].

  

Für sämtliche `O_DIRECT`-Zugriffe gelten drei unverrückbare Regeln [Q][D]: Erstens wird `O_DIRECT` niemals mit `O_CREAT` kombiniert; jede neue Datei wird gepuffert (`O_WRONLY | O_CREAT | O_EXCL`) geschrieben, per `fdatasync`/`fsync` synchronisiert, per `posix_fadvise(POSIX_FADV_DONTNEED)` aus dem Page Cache verdrängt und geschlossen, bevor derselbe Pfad mit `open_direct_readonly` geöffnet wird — dies verhindert Page-Cache/DIO-Kohärenz-UB (`open(2)`) und `ext4`-unwritten-extent-Bugs [Q]. Zweitens müssen Pufferadresse (`% dio_mem_align == 0`), Datei-Offset (`% dio_offset_align == 0`) und Transferlänge (`% dio_offset_align == 0`) strikt ausgerichtet sein. Drittens behebt `contextra_sys::direct_io::pread_aligned_slice(file, aligned_off, aligned_buf, start_idx, len)` den Reallokations-Defekt aus `sstable/reader.rs:321` [V]: Es liest per `libc::pread` direkt in `&mut aligned_buf[start_idx..]` (Adresse `ptr + start_idx` bleibt durch `start_idx % IO_ALIGN == 0` ausgerichtet), wiederholt `EINTR` bis `MAX_EINTR_RETRIES = 16` und verarbeitet Short-Reads bis `EOF` ohne zusätzliche Heap-Allokation [D].

  

```rust
// crates/contextra-sys/src/capabilities.rs
#![allow(unsafe_code)]
#![deny(unsafe_op_in_unsafe_fn)]

use std::fs::OpenOptions;
use std::io;
use std::path::Path;

use crate::fsclass::{classify_filesystem, SysFsClass};

/// Erkannte Kernel- und Dateisystem-Fähigkeiten für ein Datenverzeichnis (`B-204`, `D-211`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KernelCapabilities {
    pub fs_class: SysFsClass,
    pub ext4_data_journal: bool,
    pub rwf_dsync: bool,
    pub rwf_dontcache: bool,
    pub rwf_atomic: bool,
    pub atomic_write_unit_min: u32,
    pub atomic_write_unit_max: u32,
    pub falloc_write_zeroes: bool,
    pub dio_supported: bool,
    pub dio_mem_align: u32,
    pub dio_offset_align: u32,
}

#[cfg(target_os = "linux")]
#[repr(C)]
struct RawStatxTimestamp {
    tv_sec: i64,
    tv_nsec: u32,
    __reserved: i32,
}

#[cfg(target_os = "linux")]
#[repr(C)]
struct RawStatx {
    stx_mask: u32,
    stx_blksize: u32,
    stx_attributes: u64,
    stx_nlink: u32,
    stx_uid: u32,
    stx_gid: u32,
    stx_mode: u16,
    __spare0: u16,
    stx_ino: u64,
    stx_size: u64,
    stx_blocks: u64,
    stx_attributes_mask: u64,
    stx_atime: RawStatxTimestamp,
    stx_btime: RawStatxTimestamp,
    stx_ctime: RawStatxTimestamp,
    stx_mtime: RawStatxTimestamp,
    stx_rdev_major: u32,
    stx_rdev_minor: u32,
    stx_dev_major: u32,
    stx_dev_minor: u32,
    stx_mnt_id: u64,
    stx_dio_mem_align: u32,
    stx_dio_offset_align: u32,
    stx_subvol: u64,
    stx_atomic_write_unit_min: u32,
    stx_atomic_write_unit_max: u32,
    stx_atomic_write_segments_max: u32,
    stx_dio_read_offset_align: u32,
    stx_atomic_write_unit_max_opt: u32,
    __spare2: u32,
    __spare3: [u64; 8],
}

#[cfg(target_os = "linux")]
const _: () = assert!(core::mem::size_of::<RawStatx>() == 256);

#[cfg(target_os = "linux")]
const STATX_DIOALIGN_BIT: u32 = 0x0000_2000;
#[cfg(target_os = "linux")]
const STATX_WRITE_ATOMIC_BIT: u32 = 0x0001_0000;
#[cfg(target_os = "linux")]
const FALLOC_FL_WRITE_ZEROES_BIT: libc::c_int = 0x80;

impl KernelCapabilities {
    /// Ermittelt alle Fähigkeiten über echte Laufzeit-Syscall-Probes (0 `uname`-Parsing).
    pub fn probe(data_dir: &Path) -> io::Result<Self> {
        let fs_class = classify_filesystem(data_dir);
        #[cfg(not(target_os = "linux"))]
        {
            Ok(Self {
                fs_class,
                ext4_data_journal: false,
                rwf_dsync: false,
                rwf_dontcache: false,
                rwf_atomic: false,
                atomic_write_unit_min: 0,
                atomic_write_unit_max: 0,
                falloc_write_zeroes: false,
                dio_supported: false,
                dio_mem_align: 4_096,
                dio_offset_align: 4_096,
            })
        }
        #[cfg(target_os = "linux")]
        {
            probe_linux(data_dir, fs_class)
        }
    }
}

#[cfg(target_os = "linux")]
fn probe_linux(data_dir: &Path, fs_class: SysFsClass) -> io::Result<KernelCapabilities> {
    use std::os::unix::io::AsRawFd;

    let ext4_data_journal = detect_ext4_data_journal(data_dir);
    let probe_path = data_dir.join(format!(".ctx-cap-probe.{}.tmp", std::process::id()));
    let file = OpenOptions::new()
        .read(true)
        .write(true)
        .create(true)
        .truncate(true)
        .open(&probe_path)?;

    let mut caps = KernelCapabilities {
        fs_class,
        ext4_data_journal,
        rwf_dsync: false,
        rwf_dontcache: false,
        rwf_atomic: false,
        atomic_write_unit_min: 0,
        atomic_write_unit_max: 0,
        falloc_write_zeroes: false,
        dio_supported: false,
        dio_mem_align: 4_096,
        dio_offset_align: 4_096,
    };

    // 1. Probe FALLOC_FL_WRITE_ZEROES (Linux >= 6.17); Fallback: 8 KiB genullter Schreibvorgang.
    let fd = file.as_raw_fd();
    // SAFETY: `fd` ist ein gültiger offener Schreib-Deskriptor der Probe-Datei.
    let rc_wz = unsafe { libc::fallocate(fd, FALLOC_FL_WRITE_ZEROES_BIT, 0, 8_192) };
    if rc_wz == 0 {
        caps.falloc_write_zeroes = true;
    } else {
        let zero_block = [0u8; 8_192];
        let mut f_ref = &file;
        if let Err(err) = std::io::Write::write_all(&mut f_ref, &zero_block) {
            drop(file);
            if let Err(rm_err) = std::fs::remove_file(&probe_path) {
                tracing::warn!(error = %rm_err, "failed removing probe file after zero-write error");
            }
            return Err(err);
        }
    }

    // 2. Probe RWF_DSYNC (0x02) und RWF_DONTCACHE (0x80) via pwritev2.
    let sample = [0xA5u8; 4_096];
    let iov = [io::IoSlice::new(&sample)];
    caps.rwf_dsync = crate::direct_io::pwritev2_dsync(&file, &iov, 0).is_ok();
    caps.rwf_dontcache = crate::direct_io::pwritev2_dontcache(&file, &iov, 4_096).is_ok();

    // 3. Probe STATX_DIOALIGN (0x2000) & STATX_WRITE_ATOMIC (0x10000) via SYS_statx.
    if let Some(stx) = raw_statx_fd(fd) {
        if (stx.stx_mask & STATX_DIOALIGN_BIT) != 0
            && stx.stx_dio_mem_align > 0
            && stx.stx_dio_offset_align > 0
        {
            caps.dio_mem_align = stx.stx_dio_mem_align.max(4_096);
            caps.dio_offset_align = stx.stx_dio_offset_align.max(4_096);
        }
        if (stx.stx_mask & STATX_WRITE_ATOMIC_BIT) != 0
            && stx.stx_atomic_write_unit_min > 0
            && stx.stx_atomic_write_unit_min <= 4_096
            && stx.stx_atomic_write_unit_max >= 4_096
        {
            caps.rwf_atomic = true;
            caps.atomic_write_unit_min = stx.stx_atomic_write_unit_min;
            caps.atomic_write_unit_max = stx.stx_atomic_write_unit_max;
        }
    }

    // 4. Gepufferten FD synchronisieren, aus Page-Cache verdrängen und schließen VOR O_DIRECT-Probe.
    if let Err(err) = crate::durability::durable_flush_file(&file, true) {
        tracing::debug!(error = %err, "capability probe flush failed before O_DIRECT check");
    }
    if let Err(err) = crate::direct_io::fadvise_dontneed(&file, 0, 8_192) {
        tracing::debug!(error = %err, "capability probe fadvise_dontneed failed");
    }
    drop(file);

    if !ext4_data_journal {
        if let Ok(dio_file) = crate::direct_io::open_direct_readonly(&probe_path) {
            if let Ok(mut buf) = crate::direct_io::AlignedBuffer::new_zeroed(4_096) {
                caps.dio_supported = crate::direct_io::pread_aligned(&dio_file, 0, &mut buf).is_ok();
            }
            drop(dio_file);
        }
    }

    if let Err(rm_err) = std::fs::remove_file(&probe_path) {
        if rm_err.kind() != io::ErrorKind::NotFound {
            tracing::warn!(error = %rm_err, "failed to remove capability probe file");
        }
    }
    Ok(caps)
}

#[cfg(target_os = "linux")]
fn raw_statx_fd(fd: libc::c_int) -> Option<RawStatx> {
    let mut stx = core::mem::MaybeUninit::<RawStatx>::zeroed();
    let empty = b"\0";
    let mask = STATX_DIOALIGN_BIT | STATX_WRITE_ATOMIC_BIT;
    // SAFETY: `fd` ist gültig, `empty` nullterminiert (`AT_EMPTY_PATH`), `stx` 256-B-aligned
    // und gemäß Linux-UAPI `statx(2)` bei Rückgabewert 0 vollständig initialisiert.
    let rc = unsafe {
        libc::syscall(
            libc::SYS_statx,
            fd,
            empty.as_ptr().cast::<libc::c_char>(),
            libc::AT_EMPTY_PATH,
            mask,
            stx.as_mut_ptr(),
        )
    };
    if rc == 0 {
        // SAFETY: Kernel hat bei rc == 0 `RawStatx` initialisiert.
        Some(unsafe { stx.assume_init() })
    } else {
        None
    }
}

/// Parst `/proc/mounts` mit Longest-Prefix-Match auf dem kanonischen Pfad (`ext4 data=journal`).
#[cfg(target_os = "linux")]
pub fn detect_ext4_data_journal(path: &Path) -> bool {
    let Ok(mounts) = std::fs::read_to_string("/proc/mounts") else {
        return false;
    };
    let canonical = std::fs::canonicalize(crate::probe::nearest_existing(path))
        .unwrap_or_else(|_| path.to_path_buf());
    let target_str = canonical.to_string_lossy();
    parse_mounts_ext4_data_journal(&mounts, &target_str)
}

/// Reine Parser-Funktion für `/proc/mounts` (Miri- und Unit-Test-tauglich).
#[must_use]
pub fn parse_mounts_ext4_data_journal(mounts_content: &str, canonical_path: &str) -> bool {
    let mut best_len = 0usize;
    let mut best_is_data_journal = false;

    for line in mounts_content.lines() {
        let mut fields = line.split_whitespace();
        let Some(_dev) = fields.next() else { continue };
        let Some(mp) = fields.next() else { continue };
        let Some(fstype) = fields.next() else { continue };
        let Some(opts) = fields.next() else { continue };

        let matches_prefix = mp == "/"
            || canonical_path == mp
            || canonical_path
                .strip_prefix(mp)
                .is_some_and(|rest| rest.starts_with('/'));
        if matches_prefix && mp.len() >= best_len {
            best_len = mp.len();
            best_is_data_journal =
                fstype == "ext4" && opts.split(',').any(|o| o == "data=journal");
        }
    }
    best_is_data_journal
}
```

### 5.2 fsyncgate (K-08) und reload_cold()

Die Linux-Page-Cache-Fehlersemantik wurde 2018 durch PostgreSQLs „fsyncgate“ (Craig Ringer, Thomas Munro, LWN 752063, USENIX 2020) dokumentiert [Q]: Scheitert das Zurückschreiben einer schmutzigen Page (`EIO`), markiert der Linux-Kernel die Page als sauber (oder verwirft sie) und notiert den Fehler einmalig im `errseq_t` der `address_space` [Q]. Der nächste `fsync`/`fdatasync` auf diesem FD meldet genau einmal `-1 (EIO)` und rückt den FD-Zähler vor; jeder zweite `fsync` auf demselben oder einem neu geöffneten FD sieht weder schmutzige Pages noch ein ungesehenes Fehler-Bit und liefert fälschlich **`0`** **(Erfolg)** [Q].

  

Contextra setzt diese Erkenntnis über vier strikte Invarianten durch [D]: Jeder Nicht-`EINTR`-Fehler bei `pwrite`, `fdatasync`, `fsync` oder `sync_dir` auf WAL, SSTable oder `MANIFEST` v3 setzt sofort atomar `StorageHealth::Poisoned(PoisonCauseKind::FsyncFailed)` (`Release`) und sperrt das `DurableFile`/`AppendFile`-Handle dauerhaft (`0` weitere `fsync`-Aufrufe) [V][D]. Alle in der fehlgeschlagenen Group-Commit-Gruppe wartenden `CommitTicket`s erhalten zwingend `CommitOutcome::DurabilityOutcomeUnknown { reason }`, niemals `Rejected`, weil Teile der Gruppe das Medium erreicht haben können; alle nachfolgenden Einreichungen werden sofort mit `Rejected(ContextraError::Poisoned { cause })` abgewiesen [V][D]. Lese-Snapshots bis `last_confirmed_seq` bleiben zulässig, da sie vor dem Fehler nachweislich dauerhaft waren [V].

  

Die Wiederherstellung ohne Prozessneustart erfolgt ausschließlich über `LsmStorage::reload_cold(&self) -> Result<ColdReloadReport>` (`INV-RECOVER-3`): Zunächst prüft `reload_cold()` zwingend `self.capabilities.dio_supported == true`; ist `O_DIRECT` nicht verfügbar (etwa auf `tmpfs`), bleibt der Store fail-closed `Poisoned` und liefert `Err(ContextraError::ColdReloadRequiresDirectIo)` [V][D]. Bei verifiziertem `O_DIRECT` stoppt `reload_cold()` die Threads `ctx-commit` und `ctx-maint`, schließt alle offenen WAL- und SST-FDs und leert `BlockCache` und MemTables vollständig [D]. Danach öffnet es `MANIFEST` v3, alle gelisteten `SSTable V5` und das aktive `MFW5`-WAL-Ende ausschließlich über `open_direct_readonly` (liest garantiert vom physischen Medium statt aus einem verworfenen Page-Cache), verifiziert Hashes, MACs und `MFW5`-Ketten, schneidet jeden erkannten unbestätigten Torn-Tail am Log-Ende per `ftruncate` + `fsync` an der 4-KiB-Grenze ab, und hebt das Poison-Bit erst nach vollständig fehlerfreier `O_DIRECT`-Verifikation auf, bevor `ctx-commit` und `ctx-maint` neu starten [D].

  

### 5.3 mlock-Vault (contextra-sys/src/vault.rs, B-202)

`crates/contextra-sys/src/vault.rs` wahrt strikt `may_depend_on = []` in `capabilities.toml` (keine Kante `contextra-sys -> contextra-types`) [V][D]. Die Obergrenze `pub const MAX_LOCKED_VAULT_BYTES: usize = 524_288;` (512 KiB) wird per Test in `tests/arch` gegen `contextra_types::MAX_LOCKED_VAULT_BYTES` auf bitweise Gleichheit geprüft (`R-14`-Wächter ohne Ring-Verletzung) [D]. Niemals wird `mlockall()` aufgerufen [V].

  

```rust
// crates/contextra-sys/src/vault.rs
#![allow(unsafe_code)]
#![deny(unsafe_op_in_unsafe_fn)]

use core::fmt;
use core::ptr::NonNull;
use core::sync::atomic::{compiler_fence, AtomicUsize, Ordering};
use thiserror::Error;

/// Harte Obergrenze für gepinnten Schlüssel-Tresorspeicher pro Prozess (512 KiB, `SPEC Anhang A`).
pub const MAX_LOCKED_VAULT_BYTES: usize = 524_288;

static LOCKED_BYTES_TOTAL: AtomicUsize = AtomicUsize::new(0);

/// Eigener Fehlertyp des `mlock`-Tresors (wahrt `contextra-sys` `may_depend_on = []`).
#[derive(Debug, Error)]
pub enum SysVaultError {
    #[error("vault allocation of {requested} bytes exceeds 512 KiB hard cap (currently locked: {current})")]
    CapExceeded { requested: usize, current: usize },
    #[error("vault length must be non-zero")]
    ZeroLength,
    #[error("anonymous mmap failed: {0}")]
    MmapFailed(#[source] std::io::Error),
    #[error("madvise(MADV_DONTDUMP) failed: {0}")]
    DontDumpFailed(#[source] std::io::Error),
    #[error("mlock rejected by RLIMIT_MEMLOCK or kernel (errno {errno}): required by Regulated profile")]
    MemlockDenied { errno: i32 },
}

/// Profilpolitik bei knappem `RLIMIT_MEMLOCK`.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VaultPinPolicy {
    /// `Micro`/`Edge`/`Standard`: bei `ENOMEM`/`EPERM` auf `mlock` dokumentiert degradieren.
    DegradeIfDenied,
    /// `Regulated`: fail-closed abbrechen, wenn `mlock` scheitert (`SPEC §9.1`, `B-202`).
    RequireLocked,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VaultLockStatus {
    Locked,
    DegradedUnlocked { errno: i32 },
}

/// Geschützte Speicherregion für Schlüsselmaterial (`R-2`, `B-202`).
/// Kein `Clone`, kein `Default`, kein `Serialize`, geschwärztes `Debug`, `Drop`-Zeroize.
pub struct LockedRegion {
    ptr: NonNull<u8>,
    len: usize,
    map_len: usize,
    status: VaultLockStatus,
}

// SAFETY: `LockedRegion` besitzt die anonyme `mmap`-Region exklusiv ohne Thread-Bindung.
unsafe impl Send for LockedRegion {}
// SAFETY: `&LockedRegion` gewährt ausschließlich unveränderlichen Lesezugriff.
unsafe impl Sync for LockedRegion {}

impl fmt::Debug for LockedRegion {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.debug_struct("LockedRegion")
            .field("len", &self.len)
            .field("status", &self.status)
            .field("bytes", &"***REDACTED***")
            .finish()
    }
}

impl LockedRegion {
    /// Alloziert eine neue genullte Tresor-Region: `mmap(PRIVATE|ANON) -> madvise(DONTDUMP) -> mlock`.
    #[cfg(target_os = "linux")]
    pub fn new(len: usize, policy: VaultPinPolicy) -> Result<Self, SysVaultError> {
        if len == 0 {
            return Err(SysVaultError::ZeroLength);
        }
        // SAFETY: `sysconf(_SC_PAGESIZE)` liest lediglich eine Kernel-Konstante.
        let raw_ps = unsafe { libc::sysconf(libc::_SC_PAGESIZE) };
        let page_size = match usize::try_from(raw_ps) {
            Ok(p) if p >= 4_096 && p.is_power_of_two() => p,
            _ => 4_096,
        };

        let map_len = len
            .checked_add(page_size.saturating_sub(1))
            .map(|n| n & !(page_size.saturating_sub(1)))
            .ok_or(SysVaultError::CapExceeded {
                requested: len,
                current: LOCKED_BYTES_TOTAL.load(Ordering::Acquire),
            })?;

        let reserve = LOCKED_BYTES_TOTAL.fetch_update(Ordering::AcqRel, Ordering::Acquire, |cur| {
            let next = cur.checked_add(map_len)?;
            (next <= MAX_LOCKED_VAULT_BYTES).then_some(next)
        });
        if let Err(current) = reserve {
            return Err(SysVaultError::CapExceeded {
                requested: map_len,
                current,
            });
        }

        // SAFETY: `addr = NULL`, `map_len > 0` seitenausgerichtet, anonyme private RW-Mapping ohne FD.
        let raw = unsafe {
            libc::mmap(
                core::ptr::null_mut(),
                map_len,
                libc::PROT_READ | libc::PROT_WRITE,
                libc::MAP_PRIVATE | libc::MAP_ANONYMOUS,
                -1,
                0,
            )
        };
        if raw == libc::MAP_FAILED || raw.is_null() {
            LOCKED_BYTES_TOTAL.fetch_sub(map_len, Ordering::AcqRel);
            return Err(SysVaultError::MmapFailed(std::io::Error::last_os_error()));
        }

        // SAFETY: `raw` ist ein gültiger, seitenausgerichteter `mmap`-Zeiger der Länge `map_len`.
        if unsafe { libc::madvise(raw, map_len, libc::MADV_DONTDUMP) } != 0 {
            let err = std::io::Error::last_os_error();
            // SAFETY: `raw` und `map_len` stammen exakt aus dem obigen `mmap`-Aufruf.
            if unsafe { libc::munmap(raw, map_len) } != 0 {
                tracing::warn!("munmap failed during madvise rollback");
            }
            LOCKED_BYTES_TOTAL.fetch_sub(map_len, Ordering::AcqRel);
            return Err(SysVaultError::DontDumpFailed(err));
        }

        // Fork-Schutz (Linux >= 4.14): Kindprozesse sehen Nullen statt Schlüssel.
        // SAFETY: `raw` und `map_len` sind gültige anonyme RW-Seiten.
        if unsafe { libc::madvise(raw, map_len, libc::MADV_WIPEONFORK) } != 0 {
            tracing::debug!("madvise(MADV_WIPEONFORK) unsupported on this kernel");
        }

        // SAFETY: `raw` und `map_len` sind gültig und gehören exklusiv dieser Allokation.
        let status = if unsafe { libc::mlock(raw, map_len) } == 0 {
            VaultLockStatus::Locked
        } else {
            let errno = std::io::Error::last_os_error()
                .raw_os_error()
                .unwrap_or(libc::ENOMEM);
            match policy {
                VaultPinPolicy::RequireLocked => {
                    // SAFETY: `raw` und `map_len` stammen aus dem obigen `mmap`-Aufruf.
                    if unsafe { libc::munmap(raw, map_len) } != 0 {
                        tracing::warn!("munmap failed during RequireLocked rollback");
                    }
                    LOCKED_BYTES_TOTAL.fetch_sub(map_len, Ordering::AcqRel);
                    return Err(SysVaultError::MemlockDenied { errno });
                }
                VaultPinPolicy::DegradeIfDenied => {
                    LOCKED_BYTES_TOTAL.fetch_sub(map_len, Ordering::AcqRel);
                    VaultLockStatus::DegradedUnlocked { errno }
                }
            }
        };

        let Some(ptr) = NonNull::new(raw.cast::<u8>()) else {
            // SAFETY: Fail-closed Schutzpfad; `raw` stammt aus dem obigen `mmap`.
            if unsafe { libc::munmap(raw, map_len) } != 0 {
                tracing::warn!("munmap failed on null check");
            }
            if status == VaultLockStatus::Locked {
                LOCKED_BYTES_TOTAL.fetch_sub(map_len, Ordering::AcqRel);
            }
            return Err(SysVaultError::MmapFailed(std::io::Error::other("null mmap")));
        };

        Ok(Self {
            ptr,
            len,
            map_len,
            status,
        })
    }

    #[must_use]
    pub const fn status(&self) -> VaultLockStatus {
        self.status
    }

    #[must_use]
    pub const fn len(&self) -> usize {
        self.len
    }

    #[must_use]
    pub const fn is_empty(&self) -> bool {
        self.len == 0
    }

    #[must_use]
    pub fn as_slice(&self) -> &[u8] {
        // SAFETY: `self.ptr` zeigt auf `self.map_len >= self.len` durch anonyme `mmap` genullte Bytes.
        unsafe { core::slice::from_raw_parts(self.ptr.as_ptr(), self.len) }
    }

    #[must_use]
    pub fn as_mut_slice(&mut self) -> &mut [u8] {
        // SAFETY: `self` besitzt exklusiven Zugriff auf `self.map_len >= self.len` initialisierte Bytes.
        unsafe { core::slice::from_raw_parts_mut(self.ptr.as_ptr(), self.len) }
    }
}

impl Drop for LockedRegion {
    fn drop(&mut self) {
        for idx in 0..self.map_len {
            // SAFETY: `idx < self.map_len` liegt strikt innerhalb der gültigen RW-`mmap`-Region.
            unsafe {
                core::ptr::write_volatile(self.ptr.as_ptr().add(idx), 0u8);
            }
        }
        compiler_fence(Ordering::SeqCst);

        #[cfg(target_os = "linux")]
        {
            if self.status == VaultLockStatus::Locked {
                // `munlock` zwingend VOR `munmap`, damit die Seite vollständig entpinnt wird.
                // SAFETY: `self.ptr` und `self.map_len` wurden identisch per `mlock` fixiert.
                if unsafe { libc::munlock(self.ptr.as_ptr().cast(), self.map_len) } != 0 {
                    tracing::warn!("munlock failed in LockedRegion::drop");
                }
                LOCKED_BYTES_TOTAL.fetch_sub(self.map_len, Ordering::AcqRel);
            }
            // SAFETY: `self.ptr` und `self.map_len` stammen aus `mmap` und werden genau einmal freigegeben.
            if unsafe { libc::munmap(self.ptr.as_ptr().cast(), self.map_len) } != 0 {
                tracing::warn!("munmap failed in LockedRegion::drop");
            }
        }
    }
}
```

Auf Nicht-Linux-Plattformen (Tier 2) legt `LockedRegion::new` bei `VaultPinPolicy::DegradeIfDenied` einen genullten `AlignedBuffer` an und meldet `VaultLockStatus::DegradedUnlocked { errno: 0 }`; bei `VaultPinPolicy::RequireLocked` liefert es fail-closed `Err(SysVaultError::MemlockDenied { errno: 0 })` [D].

  

---

## 6. EU-Compliance-Kryptografie, keys/subjects.kdb, DeletionProofV4, B-304 und alle 5 B-55c-Fixes (Paket E)

### 6.1 Crate-Versionen, MSRV-1.89.0-Prüfung und RUSTSEC-Advisory-Audit (Stand 2026-12-22)

Die folgende Tabelle dokumentiert den geprüften Crate- und Advisory-Stand (Dezember 2026) und korrigiert vier veraltete bzw. unvollständige Angaben in `docs/SPEC-IMPL-8R.md` ausdrücklich [Q][D]:

  

|**Crate**|**Verbindlicher Pin (`Cargo.toml` / `Cargo.lock`)**|**MSRV `<= 1.89.0`**|**Lizenz (`deny.toml`-konform)**|**RUSTSEC-Status & explizite Korrektur zu `SPEC-IMPL-8R` `[Q]`**|
|---|---|---|---|---|
|`serde_json`|`>= 1.0.157`|In `DR1-01` lokal auf `1.89.0` verifizieren (Patch der 1.0-Reihe)|`MIT OR Apache-2.0`|**Korrektur zu** **`SPEC-IMPL-8R`****:** Behebt drei neue Dezember-2026-Advisories: `RUSTSEC-2026-0649` (`RawValue`-Validierung), `RUSTSEC-2026-0650` (Stack-Overflow DoS) und `RUSTSEC-2026-0659` (`bool`-Map-Key non-UTF-8 UB)|
|`serde` / `serde_core` / `serde_derive`|`>= 1.0.230`|In `DR1-01` lokal auf `1.89.0` verifizieren (Patch der 1.0-Reihe)|`MIT OR Apache-2.0`|Ersetzt yanked `1.0.229` (`serde#3088`/`#3141`), publiziert 2026-12-08|
|`pin-project-lite`|`>= 0.2.19`|Verifiziert: `1.37`|`MIT OR Apache-2.0`|Ersetzt yanked `0.2.16`–`0.2.18`|
|`ed25519-dalek`|`=3.0.0` (`default-features = false, features = ["fast", "zeroize"]`)|Verifiziert: **`1.85`** (Edition 2024)|`BSD-3-Clause`|Freigegeben 2026-07-06; `std`-Feature entfernt; 0 Advisories; `verify_strict` Pflicht|
|`curve25519-dalek`|`>= 5.1.0` (expliziter Floor in `contextra-crypto/Cargo.toml`)|Verifiziert: **`1.85`** (Edition 2024)|`BSD-3-Clause`|Behebt **`RUSTSEC-2026-0620`** (2026-11-29: AVX-512-Arithmetikbug in `1.1.0..=5.0.0`, aktiv ab `rustc >= 1.89`)|
|`rustix`|`>= 1.1.6`|In `DR1-01` lokal auf `1.89.0` verifizieren|`Apache-2.0 WITH LLVM-exception OR Apache-2.0 OR MIT`|Behebt **`RUSTSEC-2026-0486`** (`xattr` uninitialized memory bei 0-Byte-Puffer, 2026-11-11); zwingend zusätzlich über `cargo audit` prüfen, da `cargo deny` transitive `unsound`-Hinweise überspringen kann|
|`bytes`|`>= 1.12.2`|In `DR1-01` lokal auf `1.89.0` verifizieren|`MIT`|Behebt **`RUSTSEC-2026-0007`** / `CVE-2026-25541` (`BytesMut::reserve` Integer-Overflow UB, Erstfix `1.11.1`, neueste Version `1.12.2` vom 2026-11-17)|
|`aes-gcm-siv`|`0.11.1` (`aes = "0.8"`, `polyval = "0.6"`, beide `features = ["zeroize"]`)|Verifiziert (`<= 1.89.0`, bereits am HEAD)|`MIT OR Apache-2.0`|0 Advisories; vermeidet `aead 0.6`-Umbau in DR-1 (`0.12.1` vom 2026-08-21 hat MSRV `1.85`)|
|`argon2`|`0.5.3` (`default-features = false, features = ["alloc", "zeroize"]`)|Verifiziert (`<= 1.89.0`, bereits am HEAD)|`MIT OR Apache-2.0`|0 Advisories (`0.6.0` ohne Sicherheitsfix)|
|`blake3`|`>= 1.8.9` (`features = ["zeroize"]`)|Edition 2024 (`>= 1.85`; kein eigenes `rust-version`-Feld)|`CC0-1.0 OR Apache-2.0 OR Apache-2.0 WITH LLVM-exception`|Verifiziert 2026-12-06, 0 Advisories|
|`zeroize`|`>= 1.9.1` (`features = ["zeroize_derive"]`)|Verifiziert: **`1.85`** (Edition 2024)|`MIT OR Apache-2.0`|Verifiziert 2026, 0 Advisories|
|`loom`|`=0.7.2` (`dev-dep` unter `cfg(contextra_loom)`)|Verifiziert (`<= 1.89.0`, bereits am HEAD)|`MIT`|**Korrektur zu** **`SPEC-IMPL-8R §9`****:** `loom 0.7.3` existiert nicht; `0.7.2` ist die aktuelle stabile Version|
|`shuttle`|`0.9.3` (bei MSRV `> 1.89.0` verbindlicher Fallback auf `0.8.1`)|Vor Pin in `DR1-21` lokal auf `rustc 1.89.0` verifizieren|`Apache-2.0`|`awslabs/shuttle` `0.9.x` aktiv (bis `0.9.10` in 2026); exaktes `rust-version`-Feld von `0.9.x` in Quellen nicht einsehbar, daher lokaler Check Pflichtschritt 1 in `DR1-21`|
|`rtrb` (1.1-Anker `B-46`)|`>= 0.3.5` (noch nicht in 1.0 aktiv)|Verifiziert vor `B-46`|`MIT OR Apache-2.0`|Behebt **`RUSTSEC-2026-0274`** (2026-09-01: Double-Free/UAF in `ReadChunk::commit` bei Drop-Panic); `0.3.5` + `const { assert!(!needs_drop::<P0QueueItem>()) }`|

### 6.2 Getrenntes Schlüsselmedium keys/subjects.kdb (B-300) und alle 7 B-304-Fixes

Die Datei `keys/subjects.kdb` liegt physisch getrennt im Unterverzeichnis `keys/` (Unix-Modus `0600`, außerhalb jedes `BackupSet` nach `INV-BACKUP-1`) und umfasst exakt **zwei** Ping-Pong-Slots à `65.536 B` (`131.072 B` gesamt; Slot 0 an Offset `0`, Slot 1 an Offset `65.536`) [V][D].

  

|**Offset im Slot**|**Größe**|**Feldname & Typ**|**Exakte Validierungs- & Krypto-Bindung**|
|---|---|---|---|
|`0..8`|8|`magic: [u8; 8]`|`*b"CTXKDB01"`|
|`8..12`|4|`version: u32le`|`1`|
|`12`|1|`slot_index: u8`|`0` oder `1`; muss `(generation & 1)` und der physischen Slot-Position entsprechen|
|`13`|1|`flags: u8`|Bit `0`: `HW_ROOT_BACKED`, Bit `1`: `HAS_RECOVERY_SLOT`, Bit `2`: `HAS_OVERFLOW_SHARDS`|
|`14..16`|2|`reserved0: u16le`|`0` (fail-closed bei `!= 0`)|
|`16..32`|16|`store_id: [u8; 16]`|Muss exakt `MANIFEST` v3 `store_id` entsprechen|
|`32..40`|8|`epoch_kek_id: u64le`|Monotone Epochen-ID (`>= 1`); gebunden an `MANIFEST` v3 Anchor und `keys.hdr` v2|
|`40..48`|8|`generation: u64le`|Monoton je Slot-Schreibvorgang (`(generation & 1) == slot_index`)|
|`48..52`|4|`entry_count: u32le`|`<= 1_021`|
|`52..56`|4|`ciphertext_len: u32le`|Exakt `entry_count * 64` (`<= 65_344`)|
|`56..64`|8|`boot_epoch: u64le`|Monotone Boot-Epoche beim Schreiben|
|`64..76`|12|`nonce: [u8; 12]`|Frischer 96-Bit CSPRNG-Nonce (`OsRng`)|
|`76..108`|32|`cmt4_commitment: [u8; 32]`|`BLAKE3_keyed(KEK_epoch, b"CTX-KDB-CMT4-V1" \| nonce \| header[0..64] \| aead_tag)`|
|`108..112`|4|`reserved1: [u8; 4]`|`[0; 4]` (fail-closed)|
|`112..112+ct_len`|`0..65.344`|`ciphertext`|AES-256-GCM-SIV unter `KEK_epoch` mit AAD `header[0..64]`, Klartext = `KeyEntry[entry_count]` à `64 B`|
|`112+ct_len..65.488`|`32..65.376`|`zero_pad`|**Zwingend** **`0x00`** (bei `entry_count == 1.021` exakt `32 B` Rest-Padding bis `65.488`; durch `slot_blake3` und Parser fail-closed geprüft) [D]|
|`65.488..65.504`|16|`aead_tag: [u8; 16]`|Detached AES-256-GCM-SIV-Authentifizierungs-Tag|
|`65.504..65.536`|32|`slot_blake3: [u8; 32]`|`BLAKE3-256(slot[0..65.504])`|

Jeder `KeyEntry` (`64 B` im Klartext, im RAM ausschließlich in einer `LockedRegion`) besitzt das Layout `kind: u8` (`1=StoreDek, 2=SubjectDek, 3=DocDek, 4=HoldDek`), `flags: u8` (`0x01=ACTIVE`, übrige Bits reserviert, `D-215`), `reserved: u16le (=0)`, `dek_id: u32le` (`NonZeroU32`), `id_hash: [u8; 16]` (`BLAKE3-128` von `SubjectId`/`DocHash`/`HoldId`), `key_material: [u8; 32]`, `created_epoch: u64le` [D]. Größere Bestände liegen in Blattdateien nach `D-221` (ersetzt die früheren Hash-Shards) [D].

  

**3-Phasen-Epochen-Rotation (****`KEK_e -> KEK_{e+1}`****) und vollständige Crash-Recovery:** Bei jedem `revoke_subject(subject_id)` oder `rekey_for_legal_hold(doc_id, hold_id)` durchläuft `SubjectKeyStore` strikt seriell drei persistente Phasen [D]: In **Phase 1** wird die aktualisierte Schlüsseltabelle (ohne den widerrufenen `Subject-DEK`) unter einem frischen `KEK_{e+1}` in den inaktiven Ping-Pong-Slot geschrieben und per `fdatasync(subjects.kdb)` gesichert. In **Phase 2** schaltet der Wurzel-Anker atomar von `KEK_e` auf `KEK_{e+1}` um (per `rename + sync_dir` auf `keys.hdr` v2 bzw. atomarem TPM2-NV-/KMS-Switch). Erst nach erfolgreichem Abschluss von Phase 2 überschreibt **Phase 3** den alten Slot vollständig mit `0x00`, ruft `fdatasync(subjects.kdb)` auf und nullt `KEK_e` sowie den alten `Subject-DEK` im RAM [D].

  

|**Crash-Punkt**|**Persistenter Zustand auf Disk**|**Deterministische Recovery in `SubjectKeyStore::open()` `[D]`**|
|---|---|---|
|**C1** (vor Phase 1 `fsync`)|Aktiver Slot (`epoch = e`) intakt; inaktiver Slot alt/unvollständig|Wurzel-Anker zeigt `epoch = e` → aktiver Slot wird entschlüsselt; `erase` startet über das Erasure-Journal idempotent neu|
|**C2** (nach Phase 1 `fsync`, vor Phase 2)|Beide Slots syntaktisch valide (`e` und `e+1`), Wurzel-Anker zeigt `epoch = e`|Wurzel-Anker bestimmt maßgebliche Epoche `e` → inaktiver Slot (`e+1`) wird verworfen; `erase` läuft erneut|
|**C3** (zwischen Phase 2 und Phase 3)|Wurzel-Anker zeigt `epoch = e+1`, neuer Slot unter `KEK_{e+1}` intakt, alter Slot trägt noch Alt-Chiffrat (`epoch = e`)|**Pflicht-Nachlauf vor Handle-Rückgabe:** `open()` erkennt inaktiven Slot mit `epoch_kek_id < active_epoch` (oder non-zero Bytes) → überschreibt gesamten Alt-Slot mit `0x00` + `fdatasync(subjects.kdb)` + RAM-Zeroize|
|**C4** (während Phase 3 Zero-Overwrite)|Alter Slot teilweise genullt, neuer Slot unter `KEK_{e+1}` intakt|Wie C3: `open()` nullt den gesamten inaktiven Slot deterministisch erneut vollständig durch + `fdatasync`|

**`Hold-DEK`****-Atomarität (****`LegalHold`** **→** **`EraseStage::Restricted`****):** Steht ein Dokument unter `RetentionClass::LegalHold { reason_id }`, führt `rekey_for_legal_hold(doc_id, hold_id)` zwingend vor `revoke_subject` drei Schritte aus [V][D]: (1) `Hold-DEK(hold_id)` (`kind = 4`) in `keys/subjects.kdb` anlegen bzw. laden (Phase 1–3), (2) `0x04`/`0x05`-Records des gesperrten Dokuments im `LockedRegion`-RAM entschlüsseln, unter `Hold-DEK(hold_id)` neu verschlüsseln und atomar per `MFW5`-Frame + Flush persistieren, (3) erst danach den `Subject-DEK` per 3-Phasen-Rotation vernichten [D]. Das Dokument bleibt damit lesbar (`EraseStage::Restricted`, protokolliert als `ErasureException::LegalHold` im `DeletionProofV4`), während alle übrigen Daten des Subjekts kryptografisch vernichtet sind [V][D]. `emergency_wipe()` nullt alle `LockedRegion`-RAM-Keys, überschreibt `keys.hdr` (alle Slots inkl. Passphrase, TPM2 und Offline-Recovery-Slot) sowie `keys/subjects.kdb` samt aller Overflow-Shards mit `0x00`, ruft `fdatasync`, entfernt sie per `unlink + sync_dir` und evictet TPM2-Handles [V][D].

  

**Schließung aller 7 offenen Krypto-Angreiferbefunde aus** **`B-304`** **(****`crates/contextra-crypto/BACKLOG.md`****)** **`[V][D]`****:**

  

1. **SSTable-Blöcke ohne AAD (****`sstable/builder.rs:480`****,** **`reader.rs:957`****):** Umstellung von `encrypt_auto_nonce` auf `seal_sst_block` mit `Domain::Sst`, AAD = `b"CTX-SSTB-V5" |
    

| store_id[16] |

| sst_id_le64 |

| block_offset_le64`und`CMT-4`; gleich lange Blöcke innerhalb oder zwischen Dateien lassen sich nicht mehr tauschen [V][D]. 2. **Rollback ganzer Dateien (`keys.hdr`, SSTable,` sealed_blob`):**` MANIFEST`v3 bindet jede SSTable über`blake3_digest`und`epoch_kek_id`;` keys.hdr`v2 (Magic`b"CKH2"`, 102 B) bindet` epoch_kek_id: u64le`in AAD und Körper ein, und`change_passphrase`erhöht`epoch_kek_id`stets monoton um`+1`, verpackt den neuen` Epoch-KEK`in`keys.hdr`v2 und führt die 3-Phasen-Rotation auf`keys/subjects.kdb`durch, sodass eine alte`keys.hdr`-Kopie bei höherer` MANIFEST.epoch_kek_id`fail-closed mit`CryptoError::RollbackDetected`abgewiesen wird [V][D]. 3. **DEK-Doppelnutzung für WAL und HKDF-PRK:** Der rohe`Store-DEK`wird niemals direkt als AEAD-Schlüssel verwendet; WAL-Frames nutzen strikt`km.domain_key(Domain::Wal) `(`HKDF-Expand(Store-DEK, b"contextra-domain-key-v1:wal")`) [V][D]. 4. **Nicht-kryptografisches` boot_random `(`lsm/actor.rs:394`,` io_seam/env.rs:34`):**` boot_random: [u8; 8]`für WAL-Nonces wird nicht mehr aus`SeededRng::from_entropy`, sondern ausschließlich über` contextra_crypto::fill_csprng(&mut boot_random)?`aus`OsRng `gefüllt [V][D]. 5. **`KdfParams::DEFAULT`in`lsm/recovery.rs:72`&`1 GiB`-OOM-Grenze:**` KdfParams::for_profile(profile)`wählt`Micro => { m_kib: 19_456, t_cost: 3, p_cost: 1 }`und`Edge | Standard | Regulated => { m_kib: 65_536, t_cost: 3, p_cost: 4 }`; beim Öffnen erzwingt` KdfParams::validate_for_profile(profile) `harte Profil-Obergrenzen (`Micro <= 32 MiB`,` Edge <= 128 MiB`,` Standard/Regulated <= 256 MiB`) gegen OOM-Angriffe über manipulierte` keys.hdr`[V][D]. 6. **Fehlendes`keys.hdr`ohne Passphrase in`preflight `(`lsm/recovery.rs:186`):**` preflight`liest zuerst`MANIFEST`v3; bei gesetztem`INCOMPAT_ENCRYPTED`und fehlendem`keys.hdr`oder fehlendem`KeyProvider`erfolgt sofort fail-closed Abbruch vor jeder Dateisystem-Mutation [V][D]. 7. **Doku-Abgleich:**`docs/SPEC.md:474`und`docs/OFFENE_BEFUNDE_UND_BENCHMARKS.md:101`werden im selben Zug auf`p = 4 `(`Edge+`) /` p = 1 `(`Micro`) synchronisiert [V].

  

### 6.3 Record-Verschlüsselung (B-302, B-303): AES-256-GCM-SIV und 32-B-CMT-4

AES-256-GCM-SIV (RFC 8452) allein ist nicht schlüsselbindend: Wie Albertini et al. (USENIX Security 2022) demonstrierten, kann ein Angreifer mit Kontrolle über zwei Schlüssel `K1` und `K2` ein Chiffrat samt Tag konstruieren, das unter `K1` zu `P1` und unter `K2` zu `P2` entschlüsselt („Invisible Salamanders“) [Q]. Nach Bellare & Hoang (EUROCRYPT 2022, CMT-4-Framework) erreicht eine AEAD-Konstruktion volle **CMT-4-Sicherheit** (Commitment auf das vollständige Eingabe-Quadrupel `(K, N, A, M)`), indem ein kollisionsresistenter 256-Bit-Keyed-Hash Schlüssel, Nonce, AAD und AEAD-Tag bindet [Q].

  

In `crates/contextra-crypto/src/record_crypto.rs` gilt verbindlich [D]: Der Teilschlüssel je `(dek_id, boot_epoch)` lautet `subkey = HKDF-SHA256-Expand(DEK, b"CTX-REC-SUBKEY-V1" |

  

| store_id[16] |

| dek_id_le32 |

| boot_epoch_le64)`in`Zeroizing<[u8; 32]>`. Die 45-Byte-AAD ist streng **ortsunabhängig** (`store_id[16] |

| subject_id_hash[16] |

| key_epoch_le64 |

| dek_id_le32 |

| record_kind_u8`), damit FADE-Compaction lebende Chiffrate ohne` Subject-DEK`umlagern kann [V][D] [cite: 1, 2]. Vor jeder Verschlüsselung prüft der Zähler die harte Grenze`counter < AEAD_MAX_MESSAGES_PER_SUBKEY `(`1 << 30`, sonst` Err(CryptoError::KeyRotationRequired)`), erzeugt` nonce[12] = (random_base_96 + counter) mod 2^96`, berechnet` (ciphertext, tag[16]) = AES-256-GCM-SIV::encrypt_detached(subkey, nonce, aad, plaintext)`und bildet`cmt4[32] = BLAKE3_keyed(subkey, b"CTX-COMMIT-V1" |

| nonce[12] |

| aad[45] |

| tag[16])`. Das Wire-Envelope lautet` nonce[12] |

| cmt4[32] |

| tag[16] |

| ciphertext`. Bei der Entschlüsselung wird zuerst` constant_time_eq(&expected_cmt4, &stored_cmt4)`geprüft und erst danach`decrypt_detached`ausgeführt; jede Abweichung liefert einheitlich`Err(CryptoError::IntegrityViolation)`[V][D] [cite: 17]. Bestehende`keys.hdr `v1 (`CKH1`,` p = 1`) bleiben im Reader abwärtskompatibel lesbar, während neue Stores stets` KdfParams::for_profile(profile)` nutzen [V][D].

  

### 6.4 Ed25519-DeletionProofV4 (B-301)

Standard-Ed25519-Verifikation divergiert zwischen Bibliotheken bei Public Keys kleiner Ordnung und nicht-kanonischen `S`- oder `R`-Kodierungen (Chalkias, Garillot & Nikolaenko, SSR 2020; Henry de Valence, _It's 255:19AM_) [Q]. `DeletionProofV4::decode_and_verify` erzwingt daher ausschließlich `VerifyingKey::verify_strict` (prüft `S < l`, kanonische `R`/`A`-Kodierung, lehnt Low-Order-Keys ab) plus explizites `!vk.is_weak()` [Q][D].

  

Das kanonische TLV-Format (`tag: u8 | len: u16le | value[len]`, exakt `271 B` bei `0` Ausnahmen) verlangt streng aufsteigende Tags `0x01..=0x0D` ohne Lücken, Duplikate, unbekannte Tags oder überhängende Bytes [V][D]:

  

|**Tag**|**Offset (0 Ausn.)**|**Feldname & Typ**|**Wert-Länge**|**Gesamt**|**PII-Freiheit & Bedeutung**|
|---|---|---|---|---|---|
|`0x01`|`0..5`|`version: u8`, `algorithm: u8`|2|5|Konstant `4`, `1` (Ed25519); unbekannte Kennung fail-closed (`D-216`, `B-313`)|
|`0x02`|`5..24`|`erasure_id: [u8; 16]`|16|19|Opake UUID des Löschauftrags|
|`0x03`|`24..43`|`store_id: [u8; 16]`|16|19|Store-UUID aus `MANIFEST` v3|
|`0x04`|`43..78`|`subject_hash: [u8; 32]`|32|35|Gesalzener `BLAKE3`-Hash des Löschziels (0 Klartext-PII)|
|`0x05`|`78..89`|`gated_seq: u64le`|8|11|`CommitSeq` der Live-Sperrung (`ReadGate`)|
|`0x06`|`89..100`|`purged_seq: u64le`|8|11|`CommitSeq` des `EraseComplete`-Commits (`>= gated_seq`)|
|`0x07`|`100..111`|`key_epoch: u64le`|8|11|Aktive Schlüssel-Epoche nach `keys/subjects.kdb`-Rotation|
|`0x08`|`111..118`|`guarantee_flags: u32le`|4|7|Bit `0`: `GATED`, Bit `1`: `PURGED`, Bit `2`: `CRYPTO_ERASED`, Bit `3`: `HW_ROOT_BACKED`, Bit `4`: `RESTRICTED_LEGAL_HOLD`; Bits `5..31` = `0`|
|`0x09`|`118..129`|`timestamp_utc_ms: u64le`|8|11|UTC-Zeitstempel der Signatur in Millisekunden|
|`0x0A`|`129..164`|`witness_merkle_root: [u8; 32]`|32|35|`BLAKE3`-Wurzel aller `LayerWitness`-Digests + zweistufigem `verify-erased`|
|`0x0B`|`164..169`|`exceptions_blob`|`2 + var`|`5 + var`|`count: u16le` gefolgt von `count` kanonisch sortierten Einträgen `(code: u8 in 1..=4, len: u16le = 32, detail_hash[32])`; bei `count == 0` exakt `2 B`|
|`0x0C`|`169..204`|`verifying_key: [u8; 32]`|32|35|Öffentlicher Ed25519-Schlüssel (`!is_weak()`)|
|`0x0D`|`204..271`|`signature: [u8; 64]`|64|67|Ed25519-Signatur über `b"CTX-DEL-PROOF-V4" \| raw_tlvs(0x01..=0x0C)`|

```rust
// crates/contextra-crypto/src/deletion_proof.rs
#![forbid(unsafe_code)]

use ed25519_dalek::{Signature, Signer, SigningKey, VerifyingKey};
use crate::error::{CryptoError, Result};

pub const DELETION_PROOF_VERSION: u8 = 4;
pub const DELETION_PROOF_DOMAIN: &[u8; 16] = b"CTX-DEL-PROOF-V4";
pub const GUARANTEE_GATED: u32 = 1 << 0;
pub const GUARANTEE_PURGED: u32 = 1 << 1;
pub const GUARANTEE_CRYPTO_ERASED: u32 = 1 << 2;
pub const GUARANTEE_HW_ROOT_BACKED: u32 = 1 << 3;
pub const GUARANTEE_RESTRICTED_HOLD: u32 = 1 << 4;
pub const GUARANTEE_KNOWN_MASK: u32 = GUARANTEE_GATED
    | GUARANTEE_PURGED
    | GUARANTEE_CRYPTO_ERASED
    | GUARANTEE_HW_ROOT_BACKED
    | GUARANTEE_RESTRICTED_HOLD;

#[derive(Debug, Clone, PartialEq, Eq, PartialOrd, Ord)]
pub struct ProofExceptionEntry {
    /// `1 = OutOfScopeExternalCopies`, `2 = LegalHold`, `3 = Unprovenanced`, `4 = NotMeasured`.
    pub code: u8,
    /// PII-freier Detail-Hash (bei `LegalHold`: 32-B `BLAKE3(hold_id)`).
    pub detail_hash: [u8; 32],
}

/// Eingabestruktur für [`DeletionProofV4::sign`] (wahrt `clippy::too_many_arguments <= 7`, 0 `#[allow]`).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeletionProofInput {
    pub erasure_id: [u8; 16],
    pub store_id: [u8; 16],
    pub subject_hash: [u8; 32],
    pub gated_seq: u64,
    pub purged_seq: u64,
    pub key_epoch: u64,
    pub guarantee_flags: u32,
    pub timestamp_utc_ms: u64,
    pub witness_merkle_root: [u8; 32],
    pub exceptions: Vec<ProofExceptionEntry>,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct DeletionProofV4 {
    pub erasure_id: [u8; 16],
    pub store_id: [u8; 16],
    pub subject_hash: [u8; 32],
    pub gated_seq: u64,
    pub purged_seq: u64,
    pub key_epoch: u64,
    pub guarantee_flags: u32,
    pub timestamp_utc_ms: u64,
    pub witness_merkle_root: [u8; 32],
    pub exceptions: Vec<ProofExceptionEntry>,
    pub verifying_key: [u8; 32],
    pub signature: [u8; 64],
}

fn push_tlv(out: &mut Vec<u8>, tag: u8, val: &[u8]) -> Result<()> {
    let len = u16::try_from(val.len())
        .map_err(|_| CryptoError::InvalidLength("TLV value exceeds u16::MAX".into()))?;
    out.push(tag);
    out.extend_from_slice(&len.to_le_bytes());
    out.extend_from_slice(val);
    Ok(())
}

fn encode_exceptions_canonical(exceptions: &[ProofExceptionEntry]) -> Result<Vec<u8>> {
    let mut sorted = exceptions.to_vec();
    for ex in &sorted {
        if !(1..=4).contains(&ex.code) {
            return Err(CryptoError::InvalidInput("unknown proof exception code".into()));
        }
    }
    sorted.sort();
    sorted.dedup();
    let count = u16::try_from(sorted.len())
        .map_err(|_| CryptoError::InvalidLength("too many proof exceptions".into()))?;
    let cap = 2usize
        .checked_add(sorted.len().saturating_mul(35))
        .ok_or_else(|| CryptoError::InvalidLength("exceptions size overflow".into()))?;
    let mut out = Vec::with_capacity(cap);
    out.extend_from_slice(&count.to_le_bytes());
    for ex in &sorted {
        out.push(ex.code);
        out.extend_from_slice(&32u16.to_le_bytes());
        out.extend_from_slice(&ex.detail_hash);
    }
    Ok(out)
}

impl DeletionProofV4 {
    /// Erzeugt und signiert einen kanonischen `DeletionProofV4`.
    pub fn sign(signing_key: &SigningKey, mut input: DeletionProofInput) -> Result<Self> {
        if (input.guarantee_flags & !GUARANTEE_KNOWN_MASK) != 0 {
            return Err(CryptoError::InvalidInput("unknown guarantee_flags bits".into()));
        }
        if input.purged_seq < input.gated_seq {
            return Err(CryptoError::InvalidInput("purged_seq < gated_seq".into()));
        }
        for ex in &input.exceptions {
            if !(1..=4).contains(&ex.code) {
                return Err(CryptoError::InvalidInput("unknown proof exception code".into()));
            }
        }
        input.exceptions.sort();
        input.exceptions.dedup();
        let vk_bytes = signing_key.verifying_key().to_bytes();
        let mut proof = Self {
            erasure_id: input.erasure_id,
            store_id: input.store_id,
            subject_hash: input.subject_hash,
            gated_seq: input.gated_seq,
            purged_seq: input.purged_seq,
            key_epoch: input.key_epoch,
            guarantee_flags: input.guarantee_flags,
            timestamp_utc_ms: input.timestamp_utc_ms,
            witness_merkle_root: input.witness_merkle_root,
            exceptions: input.exceptions,
            verifying_key: vk_bytes,
            signature: [0u8; 64],
        };
        let signed_payload = proof.encode_signed_message()?;
        let sig = signing_key.sign(&signed_payload);
        proof.signature = sig.to_bytes();
        Ok(proof)
    }

    fn encode_tlvs_01_to_0c(&self) -> Result<Vec<u8>> {
        let ex_blob = encode_exceptions_canonical(&self.exceptions)?;
        let cap = 203usize
            .checked_add(ex_blob.len())
            .ok_or_else(|| CryptoError::InvalidLength("proof size overflow".into()))?;
        let mut out = Vec::with_capacity(cap);
        push_tlv(&mut out, 0x01, &[DELETION_PROOF_VERSION])?;
        push_tlv(&mut out, 0x02, &self.erasure_id)?;
        push_tlv(&mut out, 0x03, &self.store_id)?;
        push_tlv(&mut out, 0x04, &self.subject_hash)?;
        push_tlv(&mut out, 0x05, &self.gated_seq.to_le_bytes())?;
        push_tlv(&mut out, 0x06, &self.purged_seq.to_le_bytes())?;
        push_tlv(&mut out, 0x07, &self.key_epoch.to_le_bytes())?;
        push_tlv(&mut out, 0x08, &self.guarantee_flags.to_le_bytes())?;
        push_tlv(&mut out, 0x09, &self.timestamp_utc_ms.to_le_bytes())?;
        push_tlv(&mut out, 0x0A, &self.witness_merkle_root)?;
        push_tlv(&mut out, 0x0B, &ex_blob)?;
        push_tlv(&mut out, 0x0C, &self.verifying_key)?;
        Ok(out)
    }

    fn encode_signed_message(&self) -> Result<Vec<u8>> {
        let tlvs = self.encode_tlvs_01_to_0c()?;
        let cap = DELETION_PROOF_DOMAIN
            .len()
            .checked_add(tlvs.len())
            .ok_or_else(|| CryptoError::InvalidLength("signed msg overflow".into()))?;
        let mut msg = Vec::with_capacity(cap);
        msg.extend_from_slice(DELETION_PROOF_DOMAIN);
        msg.extend_from_slice(&tlvs);
        Ok(msg)
    }

    /// Kanonische Byte-Serialisierung (exakt `271 B` bei `exceptions.is_empty()`).
    pub fn encode(&self) -> Result<Vec<u8>> {
        let mut out = self.encode_tlvs_01_to_0c()?;
        push_tlv(&mut out, 0x0D, &self.signature)?;
        Ok(out)
    }

    /// Dekodiert fail-closed (Tag-Folge `0x01..=0x0D`, 0 Trailing Bytes) und prüft mit `verify_strict`.
    pub fn decode_and_verify(bytes: &[u8]) -> Result<Self> {
        let mut pos = 0usize;
        let mut next_tlv = |expected_tag: u8| -> Result<&[u8]> {
            let hdr_end = pos.checked_add(3).ok_or(CryptoError::IntegrityViolation)?;
            let hdr = bytes.get(pos..hdr_end).ok_or(CryptoError::IntegrityViolation)?;
            let tag = *hdr.first().ok_or(CryptoError::IntegrityViolation)?;
            if tag != expected_tag {
                return Err(CryptoError::IntegrityViolation);
            }
            let len_arr: [u8; 2] = hdr
                .get(1..3)
                .ok_or(CryptoError::IntegrityViolation)?
                .try_into()
                .map_err(|_| CryptoError::IntegrityViolation)?;
            let len = usize::from(u16::from_le_bytes(len_arr));
            let val_end = hdr_end.checked_add(len).ok_or(CryptoError::IntegrityViolation)?;
            let val = bytes.get(hdr_end..val_end).ok_or(CryptoError::IntegrityViolation)?;
            pos = val_end;
            Ok(val)
        };

        let ver = next_tlv(0x01)?;
        if ver != [DELETION_PROOF_VERSION] {
            return Err(CryptoError::IntegrityViolation);
        }
        let erasure_id: [u8; 16] = next_tlv(0x02)?.try_into().map_err(|_| CryptoError::IntegrityViolation)?;
        let store_id: [u8; 16] = next_tlv(0x03)?.try_into().map_err(|_| CryptoError::IntegrityViolation)?;
        let subject_hash: [u8; 32] = next_tlv(0x04)?.try_into().map_err(|_| CryptoError::IntegrityViolation)?;
        let gated_seq = u64::from_le_bytes(next_tlv(0x05)?.try_into().map_err(|_| CryptoError::IntegrityViolation)?);
        let purged_seq = u64::from_le_bytes(next_tlv(0x06)?.try_into().map_err(|_| CryptoError::IntegrityViolation)?);
        let key_epoch = u64::from_le_bytes(next_tlv(0x07)?.try_into().map_err(|_| CryptoError::IntegrityViolation)?);
        let guarantee_flags = u32::from_le_bytes(next_tlv(0x08)?.try_into().map_err(|_| CryptoError::IntegrityViolation)?);
        let timestamp_utc_ms = u64::from_le_bytes(next_tlv(0x09)?.try_into().map_err(|_| CryptoError::IntegrityViolation)?);
        let witness_merkle_root: [u8; 32] = next_tlv(0x0A)?.try_into().map_err(|_| CryptoError::IntegrityViolation)?;
        let ex_raw = next_tlv(0x0B)?;
        let verifying_key: [u8; 32] = next_tlv(0x0C)?.try_into().map_err(|_| CryptoError::IntegrityViolation)?;
        let signed_tlvs_end = pos;
        let signature: [u8; 64] = next_tlv(0x0D)?.try_into().map_err(|_| CryptoError::IntegrityViolation)?;

        if pos != bytes.len() {
            return Err(CryptoError::IntegrityViolation);
        }
        if (guarantee_flags & !GUARANTEE_KNOWN_MASK) != 0 || purged_seq < gated_seq {
            return Err(CryptoError::IntegrityViolation);
        }

        let (cnt_b, mut rest) = ex_raw
            .split_at_checked(2)
            .ok_or(CryptoError::IntegrityViolation)?;
        let cnt = usize::from(u16::from_le_bytes(
            cnt_b.try_into().map_err(|_| CryptoError::IntegrityViolation)?,
        ));
        let mut exceptions = Vec::with_capacity(cnt);
        for _ in 0..cnt {
            let (entry_b, tail) = rest
                .split_at_checked(35)
                .ok_or(CryptoError::IntegrityViolation)?;
            let code = *entry_b.first().ok_or(CryptoError::IntegrityViolation)?;
            if !(1..=4).contains(&code) {
                return Err(CryptoError::IntegrityViolation);
            }
            let dlen = u16::from_le_bytes(
                entry_b
                    .get(1..3)
                    .ok_or(CryptoError::IntegrityViolation)?
                    .try_into()
                    .map_err(|_| CryptoError::IntegrityViolation)?,
            );
            if dlen != 32 {
                return Err(CryptoError::IntegrityViolation);
            }
            let detail_hash: [u8; 32] = entry_b
                .get(3..35)
                .ok_or(CryptoError::IntegrityViolation)?
                .try_into()
                .map_err(|_| CryptoError::IntegrityViolation)?;
            let item = ProofExceptionEntry { code, detail_hash };
            if let Some(prev) = exceptions.last() {
                if item <= *prev {
                    return Err(CryptoError::IntegrityViolation);
                }
            }
            exceptions.push(item);
            rest = tail;
        }
        if !rest.is_empty() {
            return Err(CryptoError::IntegrityViolation);
        }

        let vk = VerifyingKey::from_bytes(&verifying_key).map_err(|_| CryptoError::IntegrityViolation)?;
        if vk.is_weak() {
            return Err(CryptoError::IntegrityViolation);
        }
        let sig = Signature::from_bytes(&signature);
        let raw_tlvs = bytes.get(..signed_tlvs_end).ok_or(CryptoError::IntegrityViolation)?;
        let cap = DELETION_PROOF_DOMAIN
            .len()
            .checked_add(raw_tlvs.len())
            .ok_or(CryptoError::IntegrityViolation)?;
        let mut msg = Vec::with_capacity(cap);
        msg.extend_from_slice(DELETION_PROOF_DOMAIN);
        msg.extend_from_slice(raw_tlvs);
        vk.verify_strict(&msg, &sig)
            .map_err(|_| CryptoError::IntegrityViolation)?;

        Ok(Self {
            erasure_id,
            store_id,
            subject_hash,
            gated_seq,
            purged_seq,
            key_epoch,
            guarantee_flags,
            timestamp_utc_ms,
            witness_merkle_root,
            exceptions,
            verifying_key,
            signature,
        })
    }
}
```

### 6.5 Exakte Patches für alle 5 B-55c-Fixes gegen den realen HEAD 557a91ed5

1. **`erasure/mod.rs`** **(****`seal`** **Z. 1553 &** **`scan_and_prune_quarantine`** **Z. 1954 [V]):** Der `clock.read()`-Guard wird bereits vor dem I/O gedroppt, aber `scan_and_prune_quarantine` liefert bei `sync_dir`-Fehlern noch unstrukturiertes `ErasureError::Io(String)` [V]. In `contextra-types/src/erasure.rs` wird `ErasureIoStage::QuarantineSyncDir` angehängt und jeder `sync_dir`-Fehler in `scan_and_prune_quarantine` fail-closed als `Err(ErasureError::IoStage { stage: ErasureIoStage::QuarantineSyncDir, os_errno })` (0 Pfad-PII) propagiert [D].
    
2. **`erasure/mod.rs`** **(****`quarantine_first_seen`** **Z. 1915–1940 [V]):** Am HEAD verkürzt ein Wanduhrsprung nach vorn die Quarantänefrist über `sighting.advance(wall_now, mono_delta)` [V]. Quarantäne-Dateien erhalten beim Anlegen deterministische Dateinamen `q-{boot_epoch:08x}-{boottime_ns:016x}-{id:016x}.quar` aus `BootClock` und `MANIFEST` v3 `boot_epoch`; `scan_and_prune_quarantine` prüft die Frist ausschließlich gegen monotone `(current_boot_epoch, current_boottime_ns)` (bei Epochenwechsel konservativer Neustart ab `0`, immun gegen NTP-Sprünge) [D].
    
3. **`erasure/pending.rs:259`** **&** **`lsm/engine.rs:249`** **(****`run_pending_delete_worker`** **[V]):** Ersetzt `tokio::sync::{Mutex, Notify}` durch `Arc<(RankedMutex<PendingState, RANK_PENDING_DEL>, Condvar)>` mit pegelbasiertem `stop: bool` (schließt den `Notify`-Lost-Wakeup in `lsm/engine.rs:249`) und exponentiellem Backoff `100 ms..30 s`. Verbleiben nach dem 5-s-Drain-Timeout ausstehende Dateien (`FileLease`/`EBUSY`), liefert `erase` typisiert `EraseOutcome::PendingUnlink { outstanding_files }` (`EraseStage::ErasePending`) ohne `DeletionProofV4`, während `ctx-maint` und `open()` idempotent weiter abbauen [D].
    
4. **`io_seam.rs:64`** **(****`is_replaced_sync_open`** **[V]):** Produktiv verdrahtet in `manifest/v3.rs::publish_manifest_v3_bytes` (sofortiges `StorageHealth::Poisoned(PoisonCauseKind::FsyncFailed)` + `replaced_sync_open_total += 1`) sowie in `StoreIo::open_existing` nach `rename` [D].
    
5. **`LsmStorage::open_with_env`** **(****`lsm/engine.rs`****,** **`B-R2-2`** **[V]):** Öffentlicher Einstieg `pub fn open_with_env(config: LsmConfig, env: StoreEnv, applier: Arc<dyn CommitApplier>) -> Result<Self>` erlaubt `contextra-engine` die deterministischen `B-55d`-`sync_dir`-Fehlerpfad-Tests über `CrashVfs` ohne `RealFs`-Zwang [D].
    

---

## 7. Formale Nebenläufigkeits-, Sanitizer- und Crash-Verifikation (WS-6, Paket F)

### 7.1 3-Backend-Concurrency-Fassade (sync_prim.rs, B-903)

Der Bestand `crates/contextra-store/src/sync.rs` [V] unterstützt nur `parking_lot`/`std` und `contextra_loom` (ohne `Condvar`, ohne `Shuttle` und ohne Doppelaktivierungs-Guard), während `lib.rs:62–140` die Kernmodule unter `cfg(not(contextra_loom))` ausblendet [V]. Das neue Modul `crates/contextra-store/src/sync_prim.rs` ersetzt `sync.rs`, exportiert einheitlich `Arc`, `Mutex`, `MutexGuard`, `RwLock`, `RwLockReadGuard`, `RwLockWriteGuard`, `Condvar`, `atomic` und `thread` über alle drei Backends (`std`, `contextra_loom` mit `loom = "=0.7.2"`, `contextra_shuttle` mit `shuttle`) und bricht bei Doppelaktivierung mit `compile_error!` ab [D]. Die 2 `unused_imports`-Warnungen in `crates/contextra-store/src/io_seam.rs:12–13` unter `cfg(contextra_loom)` [V] werden durch `#[cfg(not(any(contextra_loom, contextra_shuttle)))]` geschlossen, und `Cargo.toml` ergänzt `[workspace.lints.rust] unexpected_cfgs` um `'cfg(contextra_shuttle)'` [D].

  

```rust
// crates/contextra-store/src/sync_prim.rs
#![forbid(unsafe_code)]

#[cfg(all(contextra_loom, contextra_shuttle))]
compile_error!("contextra_loom und contextra_shuttle duerfen nicht gleichzeitig aktiv sein");

#[cfg(not(any(contextra_loom, contextra_shuttle)))]
mod imp {
    use std::time::Duration;

    pub use parking_lot::{Mutex, MutexGuard, RwLock, RwLockReadGuard, RwLockWriteGuard};
    pub use std::sync::{atomic, Arc};
    pub use std::thread;

    #[derive(Debug, Default)]
    pub struct Condvar(parking_lot::Condvar);

    impl Condvar {
        #[must_use]
        pub const fn new() -> Self {
            Self(parking_lot::Condvar::new())
        }

        pub fn wait<'a, T>(&self, mut guard: MutexGuard<'a, T>) -> MutexGuard<'a, T> {
            self.0.wait(&mut guard);
            guard
        }

        pub fn wait_timeout<'a, T>(
            &self,
            mut guard: MutexGuard<'a, T>,
            timeout: Duration,
        ) -> (MutexGuard<'a, T>, bool) {
            let res = self.0.wait_for(&mut guard, timeout);
            (guard, res.timed_out())
        }

        pub fn notify_one(&self) {
            self.0.notify_one();
        }

        pub fn notify_all(&self) {
            self.0.notify_all();
        }
    }
}

#[cfg(contextra_loom)]
mod imp {
    use std::sync::PoisonError;
    use std::time::Duration;

    pub use loom::sync::{atomic, Arc, MutexGuard, RwLockReadGuard, RwLockWriteGuard};
    pub use loom::thread;

    #[derive(Debug)]
    pub struct Mutex<T>(loom::sync::Mutex<T>);

    impl<T> Mutex<T> {
        pub fn new(value: T) -> Self {
            Self(loom::sync::Mutex::new(value))
        }
        pub fn lock(&self) -> MutexGuard<'_, T> {
            self.0.lock().unwrap_or_else(PoisonError::into_inner)
        }
        pub fn try_lock(&self) -> Option<MutexGuard<'_, T>> {
            match self.0.try_lock() {
                Ok(g) => Some(g),
                Err(std::sync::TryLockError::Poisoned(p)) => Some(p.into_inner()),
                Err(std::sync::TryLockError::WouldBlock) => None,
            }
        }
    }

    #[derive(Debug)]
    pub struct RwLock<T>(loom::sync::RwLock<T>);

    impl<T> RwLock<T> {
        pub fn new(value: T) -> Self {
            Self(loom::sync::RwLock::new(value))
        }
        pub fn read(&self) -> RwLockReadGuard<'_, T> {
            self.0.read().unwrap_or_else(PoisonError::into_inner)
        }
        pub fn write(&self) -> RwLockWriteGuard<'_, T> {
            self.0.write().unwrap_or_else(PoisonError::into_inner)
        }
    }

    #[derive(Debug, Default)]
    pub struct Condvar(loom::sync::Condvar);

    impl Condvar {
        pub fn new() -> Self {
            Self(loom::sync::Condvar::new())
        }
        pub fn wait<'a, T>(&self, guard: MutexGuard<'a, T>) -> MutexGuard<'a, T> {
            self.0.wait(guard).unwrap_or_else(PoisonError::into_inner)
        }
        pub fn wait_timeout<'a, T>(
            &self,
            guard: MutexGuard<'a, T>,
            timeout: Duration,
        ) -> (MutexGuard<'a, T>, bool) {
            let (g, res) = self
                .0
                .wait_timeout(guard, timeout)
                .unwrap_or_else(PoisonError::into_inner);
            (g, res.timed_out())
        }
        pub fn notify_one(&self) {
            self.0.notify_one();
        }
        pub fn notify_all(&self) {
            self.0.notify_all();
        }
    }
}

#[cfg(contextra_shuttle)]
mod imp {
    use std::sync::PoisonError;
    use std::time::Duration;

    pub use shuttle::sync::{atomic, Arc, MutexGuard, RwLockReadGuard, RwLockWriteGuard};
    pub use shuttle::thread;

    #[derive(Debug)]
    pub struct Mutex<T>(shuttle::sync::Mutex<T>);

    impl<T> Mutex<T> {
        pub fn new(value: T) -> Self {
            Self(shuttle::sync::Mutex::new(value))
        }
        pub fn lock(&self) -> MutexGuard<'_, T> {
            self.0.lock().unwrap_or_else(PoisonError::into_inner)
        }
        pub fn try_lock(&self) -> Option<MutexGuard<'_, T>> {
            match self.0.try_lock() {
                Ok(g) => Some(g),
                Err(std::sync::TryLockError::Poisoned(p)) => Some(p.into_inner()),
                Err(std::sync::TryLockError::WouldBlock) => None,
            }
        }
    }

    #[derive(Debug)]
    pub struct RwLock<T>(shuttle::sync::RwLock<T>);

    impl<T> RwLock<T> {
        pub fn new(value: T) -> Self {
            Self(shuttle::sync::RwLock::new(value))
        }
        pub fn read(&self) -> RwLockReadGuard<'_, T> {
            self.0.read().unwrap_or_else(PoisonError::into_inner)
        }
        pub fn write(&self) -> RwLockWriteGuard<'_, T> {
            self.0.write().unwrap_or_else(PoisonError::into_inner)
        }
    }

    #[derive(Debug, Default)]
    pub struct Condvar(shuttle::sync::Condvar);

    impl Condvar {
        pub fn new() -> Self {
            Self(shuttle::sync::Condvar::new())
        }
        pub fn wait<'a, T>(&self, guard: MutexGuard<'a, T>) -> MutexGuard<'a, T> {
            self.0.wait(guard).unwrap_or_else(PoisonError::into_inner)
        }
        pub fn wait_timeout<'a, T>(
            &self,
            guard: MutexGuard<'a, T>,
            timeout: Duration,
        ) -> (MutexGuard<'a, T>, bool) {
            let (g, res) = self
                .0
                .wait_timeout(guard, timeout)
                .unwrap_or_else(PoisonError::into_inner);
            (g, res.timed_out())
        }
        pub fn notify_one(&self) {
            self.0.notify_one();
        }
        pub fn notify_all(&self) {
            self.0.notify_all();
        }
    }
}

pub use imp::*;
pub use std::sync::Arc as StdArc;

#[cfg(any(contextra_loom, contextra_shuttle))]
pub const CACHE_SHARD_COUNT: usize = 2;
#[cfg(not(any(contextra_loom, contextra_shuttle)))]
pub const CACHE_SHARD_COUNT: usize = 64;

#[cfg(any(contextra_loom, contextra_shuttle))]
pub const MEMTABLE_STRIPES: usize = 4;
#[cfg(not(any(contextra_loom, contextra_shuttle)))]
pub const MEMTABLE_STRIPES: usize = 32;
```

**Verbindliche Loom- und Shuttle-Modelle (****`B-903`****):** Unter `RUSTFLAGS="--cfg contextra_loom"` (`loom = "=0.7.2"`, `preemption_bound = Some(3)` zur Zustandsraumbegrenzung, `CACHE_SHARD_COUNT = 2`, `MEMTABLE_STRIPES = 4`) laufen sechs Modelle auf derselben Produktionscodebahn [D]: `CommitTicket` (`complete` vs. `wait_blocking`, `Future::poll` mit Waker-Wechsel, Future-Drop, `CommitCompleter::drop` → 0 Lost Wakeups), `ReadGate` (`Restricted`-Sichtbarkeit über `Release`/`Acquire`, Fail-Closed gegen `install_empty` [V]), `BudgetLedger` (`try_reserve` + `settle_to_memtable` [V]), `SnapshotRegistry` (`pin_current`/`gc_horizon`/`revoke_covering_report`, L1–L3 [V]), `PendingDelete` (`SignalFlag` + `stop: bool` vs. `drain_pending`) und `SuperVersionCell` (`RankedRwLock<Arc<SuperVersion>, RANK_VIEW>`). Unter `RUSTFLAGS="--cfg contextra_shuttle"` (`PctScheduler::new(3, 2_000)`) laufen zwei größere End-to-End-Szenarien auf `InMemoryVfs`: Szenario S1 verschränkt 3 Schreiber (`P0`/`P2`/`P3`), `ctx-commit`, `ctx-maint` (Flush + `MANIFEST` v3 Rollover) und 2 Leser über 2.000 PCT-Seeds; Szenario S2 injiziert `EIO` im `CommitActor` unter Last und prüft exakt `0` Folge-`fsync`s sowie `DurabilityOutcomeUnknown` für alle offenen Tickets [D].

  

### 7.2 10-GB-RAM-taugliches AB-2 (ASan, TSan, Miri) und Integration in tools/cc/iso.sh

AddressSanitizer reserviert beim Start auf `x86_64` etwa `16–20 TiB` virtuellen Adressraum (`MAP_NORESERVE`) für Shadow Memory (`ReserveShadowMemoryRange`) [Q]. Ein `ulimit -v` bricht jeden ASan-Lauf noch vor `main()` mit `errno 12 (ENOMEM)` ab [Q]. Auf dem 10-GB-RAM-Host `R1` darf die Speicherbegrenzung deshalb ausschließlich über **cgroup v2** (`systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0`) erfolgen, die ausschließlich physischen RSS/Page-Cache begrenzt [V][Q][D]. Alle 13 `contextra-store`-Targets laufen strikt target-weise sequenziell über `tools/cc/iso.sh` (`ISO_TEST_THREADS=2`, `CARGO_BUILD_JOBS=2`) [V][D]:

  

|**Suite**|**Exakte Flags & Optionen (`[D]`)**|**cgroup v2 & Integration in `tools/cc/iso.sh`**|**Verbindliche Abnahmeschwelle**|
|---|---|---|---|
|**ASan + LSan**|`RUSTFLAGS="-Zsanitizer=address"` `ASAN_OPTIONS="quarantine_size_mb=16:detect_leaks=1:abort_on_error=1:halt_on_error=1"`|`systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0 -- env CARGO_BUILD_JOBS=2 ISO_TEST_THREADS=2 tools/cc/iso.sh cargo +nightly test -p contextra-store --locked --target x86_64-unknown-linux-gnu --test <target> -- --test-threads=2`|Alle 13 Store-Targets (sequenziell): `0` Memory-Safety- & `0` Leak-Fehler|
|**TSan**|`RUSTFLAGS="-Zsanitizer=thread"` `TSAN_OPTIONS="history_size=4:halt_on_error=1:second_deadlock_stack=1"`|Identischer cgroup-v2-Aufruf über `tools/cc/iso.sh`, sequenziell je Target inkl. `chaos_power_cut` & `CommitActor`|Alle 13 Store-Targets: `0` Data-Races, `0` Lock-Order-Inversionen|
|**Miri (Stacked Borrows)**|`MIRIFLAGS="-Zmiri-disable-isolation"` (OS-`fsync`-Tests via `#[cfg_attr(miri, ignore = "requires OS fsync")]` markiert)|`MemoryMax=6G MemorySwapMax=0`, `tools/cc/iso.sh cargo +nightly miri test -p contextra-store --locked --lib`|`< 180 s`, `>= 50` aktive Reinlogik-Tests (`manifest/v3`, `fade_footer`, `catalog_kv`, `memtable`, `bloom`, `erasure/gate`, `txn/pins`, `commit_ticket`, `ranked_mutex`), `0` UB|
|**Miri (Tree Borrows)**|`MIRIFLAGS="-Zmiri-tree-borrows -Zmiri-disable-isolation"`|Identisch zu Stacked Borrows (`-p contextra-store --lib` sowie `-p contextra-sys --lib` für `AlignedBuffer` & `/proc/mounts`-Parser)|`< 180 s`, `>= 50` aktive Tests, `0` UB|

### 7.3 Crash-, Fehler-Injektions-, Compliance-Matrix und revidierte Abnahme-Gates (AB-1 bis AB-6)

Die Crash- und Fehler-Injektions-Verifikation (`AB-3`, `B-528`, `B-539`) kombiniert fünf deterministische und Kernel-nahe Prüfebenen [V][Q][D]:

  

|**Prüfebene**|**Exakte Konfiguration & Fehler-Injektion**|**Abnahmekriterium & Positivkontrolle (`R-12`)**|
|---|---|---|
|**`CrashVfs`****-Sektor-Umordnung** (`B-528`)|`CrashPolicy::{ReorderSectors { sector: 512 }, TornTail { sector: 512 }, PartialNamespace, BitFlip}` gegen externes `AckLog` (`>= 300` Zyklen)|`>= 3.500` bestätigte Commits, `0` verlorene ACKs; Positivkontrolle fängt verschluckte Quittung|
|**LazyFS** (`>= 300` Zyklen, FUSE auf realem `ext4`, fail-closed gegen `tmpfs`)|`150 ×` `lazyfs::clear-cache` + `SIGKILL`; `100 ×` `lazyfs::crash::timing=before::op=rename::to_rgx=MANIFEST`; `50 ×` `lazyfs::torn-op::file=wal_00000001.log::persist=1::parts=2::occurrence=1` über FIFO|`>= 3.500` ACKs im externen `AckLog`, `0` verlorene/halbe Commits, `0` verweigerte Öffnungen; Rot-Probe: entferntes `fdatasync` reißt `AckLog`|
|**`dm-log-writes`** (`--check fua`)|Loopback-`ext4` über `dm-log-writes`; Wiedergabe über `replay-log --log "$LOG_DEV" --replay "$REPLAY_DEV" --check fua` an jedem `REQ_FUA`/`REQ_PREFLUSH` + `e2fsck -fn` + Store-Reopen|`e2fsck -fn` Exit `0` an jedem Barrier-Punkt, `AckLog` 100 % erfüllt|
|**`dm-flakey`** (`error_writes`, `fsyncgate`-Beweis)|Loopback-`ext4` auf `dm-flakey` (`up_interval = 5`, `down_interval = 30`, Option `error_writes`: alle Schreib-BIOs liefern `EIO`, Reads intakt)|Offener Commit → `DurabilityOutcomeUnknown`; `store.health() == Poisoned`; `0` weitere `sync_data`/`sync_all`-Syscalls; Reads bis `last_confirmed_seq` ok; im Up-Fenster stellt `O_DIRECT` `reload_cold()` gesunden Zustand her|
|**Volles Loopback-****`ext4`** (`B-50c`, `INV-ENOSPC-1`)|`64 MiB`-Image (`Micro`, `RESERVE = 20 MiB`) und `256 MiB`-Image (`Edge`, `RESERVE = 72 MiB`): bis `ENOSPC` füllen → `ReadOnlyDegraded` → `erase(..., Purged)` → `RESERVE`-Refill → `Healthy`|`erase(..., Purged)` gelingt bei 100 % Füllstand, danach Rückkehr in `Healthy`|
|**Erasure-Conformance** (`B-900`)|Generischer Harness `c1_idempotence` bis `c7_gate_respect` + `k1`–`k2` für MemTable, `SSTable V5` + `FADE1`, `MFW5`-WAL, `IndexCache`, `keys/subjects.kdb`|`9/9` Conformance-Tests grün je Layer; zweistufiges `verify-erased` meldet gepflanzten verschlüsselten und Klartext-Canary mit Exit `7`|

#### Revidierte Abnahme-Gates `AB-1` bis `AB-6` und Stop-Loss-Eskalationsregeln (`B-539`, `D-207 §1.5`, `D-211`)

|**Gate**|**Prüfumfang am eingefrorenen `Single-Truth-8R`-Prüfling (Release-Binary, echtes `fsync`)**|**Verbindliches Pass-Kriterium `[V][D]`**|
|---|---|---|
|**`AB-1`**|Alle Store-Tests, Fault-Injection, Loom (`6` Modelle), Shuttle (`2.000` PCT-Läufe), `p6_full_*`, Concurrency 20×, Fuzzer 1 h|`0` rote Tests, `0` Panics, `0` Warnings|
|**`AB-2`**|ASan+LSan & TSan (alle 13 Store-Targets sequenziell, `MemoryMax=6G`, `MemorySwapMax=0`) + Miri SB & TB (`--lib`)|`0` Sanitizer-Befunde, Miri `< 180 s` je Backend, `>= 50` aktive Tests|
|**`AB-3`**|`SIGKILL` bei `>= 10k` Docs + LazyFS (`>= 300` Zyklen) + `dm-log-writes --check fua` + `dm-flakey error_writes`|`>= 3.500` ACKs, `0` verlorene/halbe Commits, `0` Folge-`fsync` nach `EIO`|
|**`AB-4`**|`10 × 100.000` Dokumente (`384d`): Ingest, hartes Beenden, Reopen, `contextra doctor` + `scrub()`|`10 / 10` ohne Befund|
|**`AB-5`**|`EXP-1` / `EXP-2` Block-Layer-WA (`/sys/block/*/stat`, cgroup `io.stat`, SMART/EXT_CSD, `MemorySwapMax=0`, `n >= 5`)|`Block-WA < 6,0×` (`grp = 1`, Ziel `<= 3,5×`)|
|**`AB-6`**|100 Erases @30k & @100k + Loopback-`ext4` `ENOSPC` (`RESERVE 20/72/264 MiB`) + `verify-erased` Stufe 1 & 2|`0` Restbytes, 100 Erases @30k `<= 5 s`, `ENOSPC -> Healthy` grün|

Die Eskalationsregel nach Abschluss von `AB-1` bis `AB-6` ist dreistufig und hart bindend [V]: Besteht `Single-Truth-8R` alle sechs Gates (mit höchstens einem behobenen strukturellen Defekt in `AB-1`–`AB-4`), wird **`Single-Truth-8R`** **für Release 1.0 freigegeben**. Scheitert ausschließlich `AB-5` (`Block-WA >= 6,0×`) bei bestandenem `AB-1`–`AB-4` und `AB-6`, wird **`Blob-V6`** **(§3.4)** mit einem Stop-Loss von `<= 9 PW` aktiviert. Treten hingegen `>= 2` strukturelle Defekte in `AB-1`–`AB-4` auf, scheitern `AB-5` und `AB-6` gemeinsam oder überschreitet Phase 3 `10 PW`, wird `8R` abgebrochen und der schlafende Fallback **`O2`** **(****`Format 9S`****,** **`B-527`****–****`B-532`****)** aktiviert [V].

  

---

## 8. Topologischer Commit-by-Commit-Ausführungsplan für main (Paket G Teil 1)

Alle 22 DR-1-Commits sind topologisch nach Abhängigkeiten geordnet, sodass der gesamte Workspace nach jedem einzelnen Commit grün übersetzt (`main` bricht niemals) [D]. Der Standard-Gate-Block `STD_GATE(crate)` gilt für jeden Commit: `tools/cc/iso.sh cargo fmt --all -- --check && tools/cc/iso.sh cargo clippy -p <crate> --all-targets --locked -- -D warnings && tools/cc/iso.sh cargo clippy -p <crate> --lib --bins --locked -- -F clippy::unwrap_used -F clippy::expect_used -F clippy::panic -F clippy::todo -F clippy::unimplemented -F clippy::unreachable -F clippy::indexing_slicing -F clippy::string_slice -F clippy::await_holding_lock -F clippy::await_holding_refcell_ref && tools/cc/iso.sh cargo test -p <crate> --locked && tools/cc/iso.sh cargo test -p contextra-arch-tests --locked && tools/cc/iso.sh cargo deny check --locked`.

  

|**#**|**Commit-ID & WS**|**Vorgänger**|**`D-194`**|**Betroffene Crates & Dateien**|**LoC-Delta (ca.)**|**Pflicht-Prüfbefehl (`tools/cc/iso.sh`) & Pflicht-Rot-Probe (`R-12`)**|
|---|---|---|---|---|---|---|
|1|**`DR1-01`** (`WS-0` `W-01`/`W-02`)|HEAD `557a91ed5`|`[Fix]`|`Cargo.lock`, `Cargo.toml` (`serde 1.0.230`, `serde_json 1.0.157`, `pin-project-lite 0.2.19`, `rustix 1.1.6`, `bytes 1.12.2`), `crates/contextra-store/BACKLOG.md:68`, `docs/WORKSPACE_MAP.md`, Clippy-Fixes (`vfs_io_hinweise.rs`, `scan_alloc.rs`, `fault_fs.rs`)|`+40 / -55`|`python3 tools/ctx.py checks` (6/6 PASS) + `cargo deny check --locked` + `cargo audit` + `cargo check --workspace --locked` (MSRV-Verifikation `1.89.0`). **Rot-Probe:** `D-91` in `BACKLOG.md` belassen → `check-doku` `K1` rot; `serde_json 1.0.154` → `cargo audit` rot (`RUSTSEC-2026-0649`).|
|2|**`DR1-02`** (`WS-0` `B-548` `F-03`)|`DR1-01`|`[Fix]`|`contextra-store/src/io_seam/real_fs.rs`, `wal/mfw5.rs:926,999`, `lsm/actor.rs`, `benches/lsm_concurrency_bench.rs`, `contextra-sys/benches/sys_bench.rs`, `tests/arch/src/lib.rs` (`SYNC_AUSNAHMEN`)|`+95 / -60`|`STD_GATE(contextra-store)` + `cargo test -p contextra-sys --locked`. **Rot-Probe:** Roh-`self.file.sync_all()` in `real_fs.rs` belassen → `D-109` Gate rot; `SystemClock::new()` in `mfw5.rs` → `st15_store_umgebung_nur_injiziert` rot.|
|3|**`DR1-03`** (`WS-0`/`WS-4` `B-101`/`B-103`)|`DR1-01`|`[S1]`|`contextra-types/src/{error.rs, erasure.rs, constants.rs, contracts.rs, lib.rs}` (`ContextraError::{Panic, ReadOnlyFilesystem, ColdReloadRequiresDirectIo}`, `EraseStage`, `DegradedCause`, `ErasureIoStage::QuarantineSyncDir`, `DekId`, `KeyVersion`, `ExpectedVersion`, FADE-/Scrub-Konstanten)|`+240 / -10`|`STD_GATE(contextra-types)` + `cargo test -p contextra-types --locked --test error_class_suite`. **Rot-Probe:** 32-B-Payload in `ContextraError` → `const _: () = assert!(size_of <= 24)` bricht Build.|
|4|**`DR1-04`** (`WS-5` `B-152` Teil B)|`DR1-03`|`[S1]`|`contextra-ports/src/{commit_sink.rs, kv_read.rs, lib.rs}`, `contextra-ports/tests/port_vertraege.rs` (`CommitHandle`, `CommitSink`, `EraseOutcome`, `KvCursor::advance_stoppable`)|`+220 / -5`|`STD_GATE(contextra-ports)`. **Rot-Probe:** Generische Methode auf `CommitSink` → `dyn_safety`-Test rot; blockierendes `submit_opaque` → verzögerter VFS-Test `poll_seq() == None` rot.|
|5|**`DR1-05`** (`WS-3` `B-202`)|`DR1-01`|`[S1]`|`contextra-sys/src/{vault.rs, lib.rs}`, `tests/arch/tests/safety_kommentare.rs` (`LockedRegion`, `SysVaultError`, `VaultPinPolicy`, `MAX_LOCKED_VAULT_BYTES`-Gleichheitstest)|`+270 / -0`|`STD_GATE(contextra-sys)`. **Rot-Probe:** `LockedRegion::new(524_289, ...)` → `CapExceeded`; gesenktes `RLIMIT_MEMLOCK` + `RequireLocked` → `MemlockDenied`; gelöschtes `// SAFETY:` → `safety_kommentare` rot.|
|6|**`DR1-06`** (`WS-4` `B-204` + `B-203`)|`DR1-01`|`[S1]`|`contextra-sys/src/{capabilities.rs, direct_io.rs, hardware_diag.rs, lib.rs}` (`KernelCapabilities::probe`, `RawStatx`, `parse_mounts_ext4_data_journal`, Zero-Realloc `pread_aligned_slice`)|`+420 / -25`|`STD_GATE(contextra-sys)` + Miri auf `parse_mounts_ext4_data_journal` & `AlignedBuffer`. **Rot-Probe:** `/proc/mounts`-Fixture mit `ext4 rw,data=journal` → `ext4_data_journal == true` erzwingt Ablehnung.|
|7|**`DR1-07`** (`WS-3` `B-302`/`B-303`)|`DR1-03`, `DR1-05`|`[S1]`|`contextra-crypto/Cargo.toml` (`blake3 1.8.9`, `zeroize 1.9.1`), `src/{record_crypto.rs, crypto.rs, keys_file.rs, lib.rs}` (`CMT-4`, ortsunabhängige AAD, `2^30`-Hard-Limit, `KdfParams::for_profile`/`validate_for_profile`, `keys.hdr` v2 `epoch_kek_id`, `fill_csprng`)|`+480 / -30`|`STD_GATE(contextra-crypto)`. **Rot-Probe:** Multi-Key-Test (gleiches Chiffrat/Tag unter anderem `subkey` oder manipuliertem `CMT-4`) → `IntegrityViolation`; `counter == 1 << 30` → `KeyRotationRequired`.|
|8|**`DR1-08`** (`WS-3` `B-300`)|`DR1-05`, `DR1-07`|`[S1]`|`contextra-crypto/src/{subject_keys.rs, lib.rs}` (`SubjectKeyStore`, `keys/subjects.kdb` `2 × 65.536 B`, 3-Phasen-Rotation, Crash-Recovery C1–C4, Overflow-Shards, `Hold-DEK`, `emergency_wipe`)|`+690 / -0`|`STD_GATE(contextra-crypto)`. **Rot-Probe:** Crash zwischen Phase 2 & 3 injizieren → fehlendes Alt-Slot-Zeroing lässt `c3_old_slot_must_be_zeroed` rot laufen; Entschlüsselung alter SST-Kopie nach `revoke_subject` schlägt fehl.|
|9|**`DR1-09`** (`WS-3` `B-301`)|`DR1-07`|`[S1]`|`contextra-crypto/Cargo.toml` (`ed25519-dalek = "=3.0.0"`, `curve25519-dalek = ">=5.1.0"`), `src/{deletion_proof.rs, audit_chain.rs, lib.rs}` (`DeletionProofV4` `270 B` kanonisches TLV, `verify_strict`, PII-freie Auditkette)|`+550 / -0`|`STD_GATE(contextra-crypto)` + `cargo audit`. **Rot-Probe:** Vertauschte TLV-Tags `0x05`/`0x06`, unbekanntes Tag `0x0E`, 1 Trailing Byte, Low-Order-Torsion-Public-Key → alle 4 Tests rot bei gelockerter Prüfung.|
|10|**`DR1-10`** (`WS-3` `B-55c` + `B-304`)|`DR1-03`, `DR1-07`, `DR1-08`|`[Fix]`|`contextra-store/src/{erasure/mod.rs, erasure/pending.rs, io_seam.rs, lsm/engine.rs, lsm/recovery.rs, lsm/actor.rs, sstable/builder.rs, sstable/reader.rs}` (alle 5 `B-55c`-Fixes + `B-304` SST-AAD, `boot_random` CSPRNG, `KdfParams::for_profile`, `preflight`-Check, Zero-Realloc `O_DIRECT`)|`+310 / -190`|`STD_GATE(contextra-store)` + `cargo test -p contextra-store --locked --features fault-injection --test fault`. **Rot-Probe:** Zwei gleich lange SST-Blöcke tauschen → AAD-Check rot; `sync_dir`-Fehler in `scan_and_prune_quarantine` → `QuarantineSyncDir` erzwungen.|
|11|**`DR1-11`** (`WS-6` `B-903` Teil 1)|`DR1-02`|`[S1]`|`Cargo.toml` (`unexpected_cfgs` um `contextra_shuttle`), `contextra-store/Cargo.toml` (`loom = "=0.7.2"`), `contextra-store/src/{sync_prim.rs, io_seam.rs, lib.rs}` (3-Backend-Fassade, `compile_error!`, Fix `io_seam.rs:12–13` Loom-Warnings)|`+210 / -100`|`STD_GATE(contextra-store)` + `RUSTFLAGS="--cfg contextra_loom" tools/cc/iso.sh cargo test -p contextra-store --locked --release --test loom_gate --test loom_sync_facade`. **Rot-Probe:** `--cfg contextra_loom --cfg contextra_shuttle` gleichzeitig → `compile_error!` bricht Build.|
|12|**`DR1-12`** (`WS-4` `B-534`/`B-545`)|`DR1-03`, `DR1-06`, `DR1-10`|`[S1]`|`contextra-store/src/{manifest/v3.rs, lsm/catalog_kv.rs, index_cache.rs, scrub.rs}` (`MANIFEST` v3, `DurableFileWitness`, Präfixe `0x01`–`0x06` inkl. `0x05/0x02` `f32`-Vektoren, `IndexCache` `Kind 4`, `B-504` Scrub)|`+1.860 / -0`|`STD_GATE(contextra-store)` + `trybuild` Compile-Fail-Test gegen ungeschützte `SstManifestEntry`-Konstruktion ohne `DurableFileWitness`. **Rot-Probe:** `MANIFEST` v2-Fixture öffnen → `UnsupportedStoreVersion`; fehlende SSTable in `MANIFEST` v3 → fail-closed.|
|13|**`DR1-13`** (`WS-4` `B-535`)|`DR1-08`, `DR1-12`|`[S1]`|`contextra-store/src/{sstable/fade_footer.rs, compaction/fade.rs}` (`"ctx.fade.v1"`, 10-Bit-Blocked-`subject_bloom`, 96-B-`FADE1`-Trailer, 4-Trigger-Scheduler, `MAX_FILE_BYTES`, `ERASE_RESERVE_MIN`)|`+940 / -0`|`STD_GATE(contextra-store)`. **Rot-Probe:** 1-Bit-Flip im `FADE1`-Trailer → `ChecksumMismatch`; abgelaufene `Regulated`-L0-TTL (`779 s`) → `FadeTrigger::LevelTtlExpired` erzwungen.|
|14|**`DR1-14`** (`WS-4` `C4.2` Umstellung)|`DR1-12`, `DR1-13`|`[S2]`|`contextra-store/src/{lsm/recovery.rs, lsm/ops/compaction.rs, lsm/ops/cutover.rs, lsm/flush.rs, lsm/config.rs, erasure/mod.rs, sstable/builder.rs, sstable/reader.rs, compaction/engine.rs}` (Umschalten auf `MANIFEST` v3, `catalog_kv`, `FADE1`, `KernelCapabilities`; Entfernen aller 28 `use_mmap`-Stellen)|`+680 / -1.650`|`STD_GATE(contextra-store)` + `cargo test -p contextra-store --locked --test core --test fault`. **Rot-Probe:** `use_mmap` oder `ext4 data=journal` → fail-closed abgelehnt.|
|15|**`DR1-15`** (`WS-5` `B-533`)|`DR1-11`|`[S1]`|`contextra-store/src/lsm/ranked_mutex.rs`, `contextra-store/tests/ranked_mutex_compile_fail.rs` (`RankedMutex`, `RankedRwLock`, `LockScope`, `SuperVersionCell`, `LOCK_INVENTORY` `0..80`, `trybuild`)|`+290 / -0`|`STD_GATE(contextra-store)` + `cargo test -p contextra-store --locked --test ranked_mutex_compile_fail`. **Rot-Probe:** `trybuild` beweist Compile-Fail für `RANK 20` unter `HELD 30`, gleichen Rang `30 -> 30` und doppeltes `with_root()`.|
|16|**`DR1-16`** (`WS-5` `B-541` `C5.1`)|`DR1-04`, `DR1-14`, `DR1-15`|`[S1]`|`contextra-store/src/lsm/{commit_ticket.rs, commit_actor.rs, maint_actor.rs}` (`ctx-commit` Lanes `P0`–`P3`, `ctx-maint`, 0-`unsafe` `CommitTicket`, `fsyncgate` + `O_DIRECT` `reload_cold()`, `CommitSink`-Impl)|`+1.450 / -0`|`STD_GATE(contextra-store)` + `RUSTFLAGS="--cfg contextra_loom" tools/cc/iso.sh cargo test -p contextra-store --locked --release --test loom_commit_ticket --test loom_super_version`. **Rot-Probe:** `Waker::wake` innerhalb Lock oder fehlendes `Ordering::Release` → Loom rot; `reload_cold()` auf `tmpfs` → `ColdReloadRequiresDirectIo`.|
|17|**`DR1-17`** (`WS-5` `C5.2`–`C5.3` 0-`tokio` Store)|`DR1-16`|`[S2]`|Alle 33 Prod-Dateien in `contextra-store/src` (`LsmStorage`, `erasure/`, `io_seam.rs`, `compaction/`, `sstable/`, `lsm/pins.rs` auf `CommitActor`/`MaintActor`/`RankedMutex`/`DetMap`/`XXH3`/`fill_csprng`; isoliertes `lsm/legacy_bridge.rs` mit 0 `tokio`-Deps für DR-2)|`+720 / -4.850`|`STD_GATE(contextra-store)` + `cargo check --workspace --locked`. **Rot-Probe:** `rg 'tokio::\|ahash\|rand::' crates/contextra-store/src` liefert exakt `0` Prod-Treffer.|
|18|**`DR1-18`** (`WS-4` `C4.3` Löschung)|`DR1-14`, `DR1-17`, DR-2 `B-713`/`B-405`/`B-356`|`[S3]`|Löschen: `csg2.rs`, `lsm/ops/{segment_merge,segment_restore}.rs`, `lsm/tests/segment_merge_tests.rs`, `erasure/purge_segments.rs`, `lsm/catalog_state.rs`, `segments.rs`, `lsm/actor.rs`, `lsm/lock_order.rs`, `manifest/{core,entry,recovery,rollover,state,tests}.rs`, `contextra-sys/src/mmap.rs`, `memmap2` aus `Cargo.toml`|`+60 / -11.450`|`STD_GATE(contextra-store)` + `STD_GATE(contextra-sys)` + LoC-Messung (`<= 30.000 Prod-LoC` / `<= 41.000 Gesamt-LoC`). **Rot-Probe:** Einzelnes `csg2`- oder `memmap2`-Relikt reißt `B-951`.|
|19|**`DR1-19`** (`WS-5` `B-153` & `B-537` Abschluss)|`DR1-18`|`[S3]`|Löschen: `lsm/legacy_bridge.rs`, `txn/buffer.rs`, `StorageEngine` (27 Methoden), `KvPair`, `FrozenViews`, `FrozenCollectionView`, `BoxStream` & `futures-util` in `contextra-ports`; `tokio`/`tokio-util`/`ahash`/`rand` aus `contextra-store/Cargo.toml`; alle 5 `TRANSITION E29`-Zeilen aus `deny.toml`; `capabilities.toml` & `WORKSPACE_MAP.md` aktualisieren|`+45 / -2.310`|`STD_GATE(contextra-ports)` + `STD_GATE(contextra-store)` + `cargo deny check --locked` + `python3 tools/ctx.py checks` (6/6 PASS). **Rot-Probe:** `tokio` testweise in `contextra-store/Cargo.toml` eintragen → `cargo deny` & `arch_gate` rot.|
|20|**`DR1-20`** (`WS-6` `B-950`/`B-951` Arch-Gates)|`DR1-19`|`[S1]`|`tests/arch/tests/{single_truth_8r.rs, lock_rank.rs}`, `tests/arch/src/lib.rs` (0 `tokio`/`futures`/`ahash`/`rand`/`memmap2`/`async fn`/`u64::MAX` in Ring 0/1; 0 `commit_opaque_blocking` in Ring 3; `D-94` `#[ignore]` entfernen; `INCOMPAT_BLOB_V6_ACTIVE`-0-LoC-Guard; `MAX_LOCKED_VAULT_BYTES`-Gleichheitstest)|`+350 / -25`|`tools/cc/iso.sh cargo test -p contextra-arch-tests --locked`. **Rot-Probe (****`R-12`****):** Jede neue Regel einzeln rot prüfen (`.await` unter Guard, `u64::MAX` neben `CommitSeq`, `commit_opaque_blocking` in `contextra-engine`).|
|21|**`DR1-21`** (`WS-6` `B-900`/`B-903`/`B-542`)|`DR1-20`|`[S1]`|`contextra-testkit/src/conformance/`, `contextra-store/Cargo.toml` (`shuttle` nach lokalem `1.89.0`-MSRV-Check), `contextra-store/tests/{loom_pending_delete.rs, shuttle_actors.rs, b50c_enospc_loopback.rs}`, `tools/checks/{lazyfs_runner.py, dm_log_writes_check.sh, dm_flakey_check.sh}`|`+980 / -110`|Loom (6 Modelle) + Shuttle (`2.000` PCT-Läufe) + Miri SB & TB (`< 180 s`, `>= 50` Tests) + `c1`–`c7` Erasure-Conformance + Positivkontrolle `verify-erased` Exit `7`. **Rot-Probe:** Fehlendes `Release` in `PendingDelete` → Loom rot; entfernter Canary-Check → `C4` rot.|
|22|**`DR1-22`** (`WS-6` `B-528`/`B-539` Abnahme)|`DR1-21`|`[Fix]`|`docs/OFFENE_BEFUNDE_UND_BENCHMARKS.md`, `evidence/` Protokolle, Abschluss aller DR-1-Backlog-Einträge nach `AB-1`–`AB-6`|`+120 / -180`|Vollständiger sequenzieller Lauf `AB-1` bis `AB-6` (cgroup `MemoryMax=6G MemorySwapMax=0`, LazyFS `>= 300` Zyklen, `dm-log-writes`, `dm-flakey`, `B-50c`, `EXP-1`/`EXP-2`, `10 × 100k`). **Rot-Probe:** Entferntes `fdatasync` in `CommitActor` → LazyFS meldet sofort verlorene `CommitSeq` aus `AckLog`.|

---

## 9. Übergabe-Checkliste und Anti-Pattern-Wächter für Claude Opus 5.6 High (Paket G Teil 2)

### 9.1 Verbindliche Pre-Commit-Checkliste je Commit

1. **Isolierte Ausführung (****`D-194`****):** Jedes `cargo`-Kommando läuft ausschließlich über `tools/cc/iso.sh`. Commits erfolgen ausschließlich mit expliziter Pfadliste (`git commit -m "<ID>: <Beschreibung>" -- <eigene Pfade>`), niemals mit `git add -A` oder `git add -u` [V].
    
2. **Vollständiger Vierfach-Prüflauf vor jedem Commit:** Vor jedem Commit werden nacheinander `cargo fmt --all -- --check`, `cargo clippy -p <crate> --all-targets --locked -- -D warnings`, Zero-Panic-Clippy (`-F` auf `--lib --bins` inkl. `string_slice`, `await_holding_lock`, `await_holding_refcell_ref`), `cargo test -p <crate> --locked`, `contextra-arch-tests`, `cargo deny check --locked` und `python3 tools/ctx.py checks` grün ausgeführt [V][D].
    
3. **Pflicht-Rot-Probe vor dem Fix (****`R-12`****):** Jeder neue Test und jedes neue Gate wird exakt einmal rot gegen den unkorrigierten Code (oder mit injiziertem Defekt) nachgewiesen und im Commit-Bericht dokumentiert [V].
    
4. **Doku- und Backlog-Synchronität (****`R-13`****,** **`D-194`****):** Erledigte Backlog-Einträge werden im selben Commit aus ihrer `BACKLOG.md` entfernt; jede Änderung an `Cargo.toml` oder `capabilities.toml` regeneriert `docs/WORKSPACE_MAP.md` über `python3 tools/extract/generate_workspace_map.py` im selben Commit [V].
    

### 9.2 Die 12 harten Anti-Pattern-Wächter

|**#**|**Verbotenes Anti-Pattern**|**Konsequenz / Durchsetzungs-Gate**|**Verbindliche Alternative (`[D]`)**|
|---|---|---|---|
|1|`arc-swap` in irgendeiner `Cargo.toml` einführen|Verletzt `tests/arch/tests/graph_entfernung.rs:146` (`G3`, `D-33`/`D-134`) und bricht Loom/Shuttle|`SuperVersionCell` auf `RankedRwLock<Arc<SuperVersion>, RANK_VIEW>` (`0 unsafe`)|
|2|`unwrap()`, `expect()`, `panic!()`, `todo!()`, `slice[i]`, `&s[a..b]` oder `#[allow]` im Prod-Code|Bricht Zero-Panic `-F`-Clippy (`R-1`) und `vec_wp01_kein_allow_im_produktionscode`|`.get()`, `.get_mut()`, `.split_at_checked()`, `try_into()`, `checked_*`, `Result`, Input-Structs bei `> 7` Parametern|
|3|`let _ = ...` auf `Result` oder `.ok()` zum Verschlucken von Fehlern|Bricht `clippy.toml` (`D-93`)|Explizite Fehlerbehandlung (`match` / `if let Err(e) = ... { tracing::warn!(...); }`)|
|4|`unsafe` außerhalb `contextra-sys` oder `contextra-simd` (inkl. Tests)|Bricht `#![forbid(unsafe_code)]` und `UNSAFE_ISLANDS` (`R-2`)|Allokationsmessung ausschließlich über `contextra_sys::counting_alloc::CountingAlloc`|
|5|Zweites `fsync`/`fdatasync` nach einem `EIO` auf demselben Handle|`fsyncgate`-Datenverlust (`K-08`: Linux `errseq_t` meldet beim zweiten Aufruf fälschlich `0`)|Sofort `Poisoned`, alle offenen Tickets `DurabilityOutcomeUnknown`, Heilung nur via `O_DIRECT` `reload_cold()`|
|6|`O_DIRECT \| O_CREAT` kombiniert oder gepuffertes + direktes I/O gleichzeitig auf derselben Datei|Linux-Page-Cache/DIO-Kohärenz-UB & `ext4`-Korruption|Gepuffert schreiben → `fdatasync` → `fadvise_dontneed` → `close` → `open_direct_readonly`|
|7|`Waker::wake()` oder `Condvar::notify_all()` unter gehaltenem `Mutex`|Lock-Order-Inversion & Deadlock im Async-Executor|`waker = guard.waker.take(); drop(guard);` — erst danach `notify_all()` und `wake()`|
|8|Klartext-`DocKey`, Dateipfad oder `SubjectId`-PII in KV-Keys, `MANIFEST`, `DeletionProofV4` oder `ErasureError`|Verletzt DSGVO Art. 17, `B-500` und `R-6`|Ausschließlich `keyed_doc_hash` (`0x03`/`0x04`), `subject_hash`, `ErasureIoStage` + `os_errno`|
|9|`ulimit -v` statt cgroup v2 `MemoryMax=6G` für ASan/TSan|ASan reserviert `16–20 TiB` VMA → sofortiger `ENOMEM`-Abbruch vor `main()`|Ausschließlich `systemd-run --user --scope -p MemoryMax=6G -p MemorySwapMax=0`|
|10|`Blob-V6`- oder `Format-9S`-Code vor Eintritt der jeweiligen `EXP-1`/`B-539`-Eskalationsbedingung schreiben|Verletzung von `D-211` & Codebudget (`<= 30.000 Prod-LoC`)|Strikt `0 LoC` für `Blob-V6` und `O2` vor dokumentiertem Gate-Trigger|
|11|`ContextraError`-Varianten in der Mitte einfügen oder Größe `> 24 B` wachsen lassen|Verletzt `R-6` & `const_assert`|Neue Varianten nur am Ende anhängen, Details immer in `Box<...Detail>`|
|12|`contextra-sys` von `contextra-types` abhängig machen|Verletzt `capabilities.toml` (`may_depend_on = []`)|Eigene Fehler-/Enum-Typen (`SysVaultError`, `SysFsClass`) in `contextra-sys` führen; Konstanten per Test in `tests/arch` gegen `contextra-types` abgleichen|

### 9.3 Handoff-Vertrag an DR-2 (contextra-engine, vector, text, contextra, cli, mcp)

Ab Abschluss von `DR1-04` (Sync-Ports) und `DR1-16` (`CommitSink`, `KvRead`, `IndexCache` und `0x05/0x02`-Vektoreinträge in `SSTable V5`) steht für DR-2 die vollständig eingefrorene, rückwärtskompatible Schnittstelle bereit [D]. `contextra-engine` stellt daraufhin auf `KvRead`/`KvCursor` (`BorrowingScan`), `CommitSink::submit` + `CommitTicket::await` (ohne `commit_opaque_blocking`), `IndexCache` (`Kind 4`, `Z-9` mit `eff_seq = min(snapshot.seq(), engine_applied_seq)`), `StoreRescoreReader` über `0x05/0x02` (`get_blocks_sync_with_qd`) und `LsmStorage::open_with_env` um (`B-713`, `B-717`), während `contextra-text` (`B-405`) und `contextra-vector` (`B-356`) ihre letzten `StorageEngine`- und `CSG2`-Bezüge ablösen [V][D]. Unmittelbar nach diesen DR-2-Commits schließt DR-1 mit `DR1-18` und `DR1-19` den `D-194`-Dreischritt rückstandslos ab (`0` LoC `CSG2`/`ACT7`/`use_mmap`/`TxBuffer`, `0` `tokio`/`futures`/`ahash`/`rand`/`memmap2` in Ring 0/1, `TRANSITION E29` geschlossen) und führt die verbindliche Gesamtabnahme `AB-1` bis `AB-6` (`DR1-22`) aus [D].