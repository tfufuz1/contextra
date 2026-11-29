# contextra-store: Ist-/Soll-Spezifikation

*Principal-Review (Rust, Systemprogrammierung, Durability, Concurrency, RAG-Speicherkern) · Stand HEAD `56f2fd43b` (29.11.2026) · Rev. 5 · konsolidiert und korrigiert `contextra-store Implementierungsspezifikation.md` (F1–F12, WP-S1…S8), `… Teil 2` (B1–B9, WP-S9…S16) und `ENTSCHEIDUNGEN.md` (D-xx). Bei Widerspruch gilt dieses Dokument, soweit es einen Befund mit Fundstelle belegt.*

## 0. Verifikationsstatus (verbindlich lesen)

| Klasse | Bedeutung |
| --- | --- |
| **✔ Code** | am HEAD gelesen, Fundstelle genannt |
| **✔ Lauf** | tatsächlich ausgeführt |
| **∴** | aus gelesenem Code gefolgert, nicht ausgeführt |
| **[?]** | nicht bewiesen, Prüfauftrag genannt |

**✔ Lauf:** Rust 1.89.0 (conda-forge). `cargo check -p contextra-store --lib --tests` → EXIT 0, 30 Warnungen (15× deprecated `ScanTarget`, 1× deprecated `GraphRepairFailed`, 1× `validate_against_features`, 1× `TenantId::new`, dead-code in `differential_redb`).
**Nicht ausgeführt:** `cargo test` (der Lauf der Lib-Tests brach bei `test_compaction_stress_and_gc` ab; 8 Tests grün, kein Fehlschlag, aber kein Gesamtergebnis), `cargo clippy`, Loom, Fuzz, Benchmarks, Crash-Matrix. Jede Aussage über Testgrün ist damit **unbestätigt**. Alle Codeskizzen sind nicht kompiliert.

---

## 1. Zweck und Einordnung

`contextra-store` (Ring 1, Klasse B) ist der LSM-Speicherkern: Transaktionspuffer → WAL (CRC-32 IEEE + HMAC-SHA256-Kette) → MemTable → Flush → SSTable (Format V4) → Compaction, dazu Manifest als Wahrheitsquelle des SSTable-Katalogs, Erasure-Kernel (physische Löschung nach `erase`), Block-Cache, Mandanten-Codec. Abhängigkeiten: `types`, `ports`, `crypto`, `sys`, `mvcc`. Verbraucher: `engine`, `db`, `checkpoint`, `contextra`.

**Produktzusagen, an denen alles gemessen wird**
1. **Dauerhaftigkeit:** Ein bestätigter Commit überlebt Prozess- und Stromausfall (Modus `Full`).
2. **Atomarität:** Ein Commit ist ganz oder gar nicht sichtbar, auch nach Crash.
3. **Integrität:** Manipulation oder Verlust von Daten wird erkannt (Fail-closed), nie still ignoriert.
4. **Löschung:** `delete` = Tombstone; physisches Entfernen nur über `erase` (D-01).
5. **Nebenläufigkeit:** Keine Deadlocks, keine Sichtbarkeitsanomalien, abbruchsichere Commits.

## 2. Ist-Zustand

### 2.1 Modulstruktur ✔ Code
`lsm/` (engine, recovery, ops/{write,read,compaction}, commit, group_commit, fence, guard, observer, lock_order, config) · `wal/` (mod, flusher, io, file, hmac, encode, replay, telemetry) · `manifest/` (core, entry, state, rollover, recovery) · `sstable/` (builder, reader, reader_ext, block_cache, bloom, stream) · `compaction/` (engine, adaptive, retention, merge_operator) · `erasure/` (mod, journal, ledger, gate, pending, purge_lsm, filter) · `scanner/` · `engine/memory_only.rs` · `io_seam.rs` + `io_seam/append_file.rs` · `sync.rs` · `tenant_codec.rs` · `system_pressure.rs` · `io_budget.rs` · `key_source.rs`. Umfang ≈ 65 000 Zeilen inkl. 140 Testdateien.

Lints (✔ Code `lib.rs`): `forbid(unsafe_code)`, `deny(dead_code)`, `deny` für `unwrap/expect/panic/todo/unimplemented/unreachable/indexing_slicing` (Tests ausgenommen). `manifest/` setzt zusätzlich `deny(cast_possible_truncation)`. Features: `test-hooks`, `inspect`, `memory-only-storage`, `fault-injection`, `block-cache-v2`, `docid-128`, `encryption-at-rest`, `legacy-wal-key` (alle default aus).

### 2.2 Datenpfad
**Commit** (`lsm/ops/write.rs`) ✔ Code: Backpressure → Budget-Check → `InFlightGuard` (+1) → `commit_mutex` → ReadSet/`drain_kv` → SSI-Validierung → `prepare_commit_ops` (Erasure-Gate, Sequenzvergabe je Schlüssel über `next_seq_no.fetch_add`) → bei `group_commit_window_micros == 0` Einzelpfad, sonst Leader/Follower mit `pending_commit_queue`. Der Leader wartet nur, wenn `in_flight > 1` und noch nicht alle zugestiegen sind (Timer = Obergrenze, WP-S10 umgesetzt). Das WAL-Append samt fsync läuft **unter `commit_mutex`** (B2 offen).
Defaults ✔ Code: `group_commit_window_micros = 500`, `wal_flusher_window_micros = Some(0)`, `memtable_size_limit = 64 MiB`, `max_ram_mb = 2048`, `tx_timeout = 60 s`, `ssi_max_tracked_keys = 1 000 000`, `durability_mode = Full` (`Full | WalNoHmac | MemoryOnly`).
**Backpressure** ✔ Code: ab 80 % von `max_ram_mb` schläft jeder Commit 5 ms (`commit.rs:58`); bei 95 % Fehler „Memory budget exceeded“. Keine Hysterese.

### 2.3 WAL ✔ Code
Datei `wal-<id>.log`, Header `MFW3`, Frames mit CRC + HMAC-Kette über `(last_hmac, seq, tx, op, key, value)`. `MAX_WAL_SIZE` 128 MiB, `MAX_WAL_ENTRY_SIZE` 64 MiB. Datendatei läuft über `StoreIo`/`VfsFile`; Schlüssel-/UUID-/Markerdateien über `secure_fs` (= `tokio::fs`, bewusste Ausnahme für `hard_link`, Modus 0600). Der Flusher klassifiziert Fehler über `AppendFailure::{Torn, Failed}`; Fault-Injection nutzt weiter **globale Statics** (`FAIL_SYNC_ONCE`, `FAIL_APPEND_PARTIAL_ONCE`, `FAIL_APPEND_FOR_TX`, nur `cfg(feature = "fault-injection")`). Open-Heal kürzt Torn-Tail (`wal/mod.rs` ≈ 850). Poison ist pro Handle irreversibel bei `FsyncFailed`, `WriteFailed`, `TruncateFailed`, `HmacChainDiverged`.
**Kettenmodell (Befund G-1):** Jedes neue Segment initialisiert `last_hmac = [0;32]` (`wal/mod.rs` 654, 799, 1061); der Verifier (`contextra-crypto/src/wal_crypto.rs`) startet je Datei bei Null und prüft Monotonie/Lückenfreiheit der `seq_no` nur **innerhalb** eines Segments. Segmentketten sind **unverbunden**.

### 2.4 Flush ✔ Code (`lsm/ops/compaction.rs`)
`flush_mutex` (300) → Fence (Flush/Purge) → neues WAL vorab öffnen → unter `commit_mutex` + `state.write()`: MemTable und WAL tauschen, altes WAL `sealed`, `(Pfad, last_hmac)` in `pending_sealed_wals` → außerhalb der Locks: SSTable bauen (Erasure-Filter, Versions-Retention gegen `min_active_seqno`), `finish`, Reader öffnen → `catalog_mutex` (350): `manifest.append_batch([Add, WalCheckpoint{hmac}])` → `state.write` + `sstables.write` (nur RAM): Immutable entfernen, `advance_visibility`, SSTable einfügen → Sealed-WALs über `PendingDelete` entfernen → Budget freigeben. Fehler in Phase 3: partielle SSTable wird per `sst_path.exists()` (std-FS, nicht VFS) und `vfs.remove_file` entfernt; MemTable bleibt immutable, WAL bleibt.

### 2.5 SSTable ✔ Code (Auszug)
Magic `MFSX`, Legacy `MFST`, Blockgröße 4096, Builder schreibt Version 4, Bloom je Datei, Block-Cache (Sieve, optional `quick_cache`). Format-Kompatibilität V2/V3→V4 hat eigene Testdateien. `reader.rs`, `block_cache.rs`: **nicht tief gelesen** (WP-S16 offen).

### 2.6 Manifest ✔ Code
Format v2: Header, danach Frames `len:u32 | crc:u32 | tag | body`, CRC-32 IEEE (`crc32fast`). `tag 1` = Batch (ein Frame = atomar), `tag 2` = Snapshot. `ManifestState` (live, dead, rollbacks, wal_hwm) wird per `apply_checked` auf einer Kopie validiert und erst nach durablem Append übernommen. `SstName` validiert (nur Dateiname, endet auf `.sst`). Längen über `try_from`. Rollover (`rollover.rs`): `MANIFEST.new.<pid>.<ctr>` → fsync → `rename` → `sync_dir` → Neuöffnen; jeder Fehler ab `rename` vergiftet. Auslöser intern in `append_batch` bei ≥ 64 KiB. Poison bei `IoFault::SyncFailed | Poisoned`. Torn-Header-Heilung und Tail-Truncate beim Laden vorhanden (PA-06). `MAX_MANIFEST_ENTRY_SIZE` = 1 MiB gilt **auch** für Snapshot-Frames (G-6 ∴). Die Altfunktionen `reconstruct_valid_sstables`, `reconstruct_dead_sstables`, `extract_high_water_mark` existieren weiter (nur noch Tests).

### 2.7 Recovery ✔ Code (`lsm/recovery.rs`)
Reihenfolge: Verzeichnis anlegen + `sync_dir(parent)` → `DirLock` (Retry über `yield_now`) → SALT (fehlt in nicht-leerem Verzeichnis ⇒ Fehler) → Manifest öffnen (`exists` propagiert Fehler) → Erasure-Kernel früh öffnen → alle WALs lesen, Segmente in Dateinamenreihenfolge replayen, Transaktionen erst bei `TxEnd{committed}` anwenden, unvollständige verwerfen → HWM-Prüfung → aktives WAL öffnen → Verzeichnis scannen: `rollback-*.intent` sammeln, Temp-/`MANIFEST.new.*`-Reste löschen, `.sst`: im Live-Set ⇒ laden, im Dead-Set ⇒ löschen, sonst `RecoveryPolicy` (`Quarantine` Default nach `<data>/quarantine/`, `Fail`, `Adopt`) → Reader öffnen, `max_seq`/`max_tx` ableiten → ohne Manifest: alle SSTs + Checkpoint als Batch eintragen → Hintergrundtasks, offene Rollbacks.
**Lücken:** G-1 (HWM-Check), G-2 (keine Existenzprüfung der Live-Dateien), `std::collections::HashMap/HashSet` in der Recovery trotz P28-Verbot in `clippy.toml` **[?]** (Clippy-Lauf fehlt).

### 2.8 Compaction ✔ Code (`compaction/engine.rs`)
Output in `OutputGuard` (armed, löscht bei Drop). Publish unter `catalog_mutex`: Kontiguität prüfen (sonst Abbruch ohne Fehler) → `manifest.append(Replace)` **ohne** `sstables`-Sperre → `guard.commit()` → `sstables.write()` nur für `retain/insert/sort` → Cache-Eviction → Löschung der Inputs über `PendingDelete` (sonst direkt). F9 ist damit behoben. Befund G-3 betrifft den Fehlerpfad.

### 2.9 Erasure ✔ Code (Struktur), Details ∴
`StoreErasureKernel` mit Journal (eigene CRC-Frames), Ledger, Gate (`StoreGate`, Loom-Modell M4 gegen Produktionstyp), `PendingDelete` (`remove_after_commit`), `purge_lsm` (nimmt `flush_mutex` → `commit_mutex` → `catalog_mutex`). `RESERVE`-Bytes (8 MiB) nur im Erasure-Journal, nicht für WAL/Manifest. Tests: `erasure_kernel_e2e`, `erasure_canary_matrix` (✔ kompiliert, nicht ausgeführt).

### 2.10 Sperren ✔ Code
Rangtabelle in `lsm/lock_order.rs`: 100 Intent, 150 Erasure-Kernel, 200 `commit_mutex`, 300 `flush_mutex`, 350 `catalog_mutex`, 400 `state`, 500 `truncate_lock`, 600 `sstables`, 700 MemTable-Shards, 800 Manifest, 900 Observer, 950 Block-Cache, 960 Gate. **Befund G-4:** Dokumentiert ist Commit → Flush; im Code gilt Flush → Commit (`ops/compaction.rs:21→66`, `purge_lsm.rs:396→409`). Der Commit-Pfad nimmt `flush_mutex` nie, daher heute kein Deadlock ∴. Rangprüfung zur Laufzeit existiert nicht.

### 2.11 Shutdown ✔ Code
`close()` = `wait_shutdown()` (Cancel + `task_tracker.wait`) + `flush()`. `Drop` ruft nur `cancel_token.cancel()`. Ein „closed“-Zustand, der spätere `put/commit/get` ablehnt, ist in den gelesenen Dateien nicht vorhanden (G-5 ∴).

### 2.12 Tests und Gates ✔ Code (nicht ausgeführt)
140 Testdateien: Crash (`crash_*`, `chaos_*`, `flush_crash_simulation`, `manifest_crash_no_resurrection`, `wal_lifecycle_crash_point_matrix`), Gruppen-Commit (`group_commit_*`, `commit_linger_wp_s10`), Property/Differential (`proptest_model_based`, `differential_redb`), Format (`sstable_format_*`), Erasure, Gates (`no_direct_fs_in_production` als Ratchet, `no_test_hooks_in_release_api`, `loom_gate`). Loom: **eine** Datei (`loom_gate.rs`, M4, gegen `loom_api::GateModel`).

## 3. Statusabgleich der Alt-Pakete

| Paket | Inhalt | Status am HEAD |
| --- | --- | --- |
| S1 | Ein I/O-Port | **teilweise**: WAL-Daten und Manifest über `StoreIo`; Ratchet-Ausnahmen `wal/mod.rs`(18), `util.rs`(1), `scanner/wal.rs`(2), `scanner/sstable.rs`(2), `lsm/engine.rs`(3); `sst_path.exists()` im Flush |
| S2 | Manifest v2 | **umgesetzt** (✔ Code); Altfunktionen noch vorhanden |
| S3 | Orphan-Politik | **umgesetzt** (Quarantine/Fail/Adopt) |
| S4 | Katalog-Serialisierung | **umgesetzt**; kein Loom-Modell `loom_catalog_publish` mehr |
| S5 | WAL-Fehler typisieren | **teilweise** (`AppendFailure`), Statics bleiben |
| S6 | Typisierung | **teilweise** (`SstName`, `deny(cast_possible_truncation)` nur in `manifest/`) |
| S7 | Wartbarkeit | **offen**: Rangprüfung, `allow(dead_code)` in `wal/mod.rs`, Loom-`allow` in `lib.rs` |
| S9/S10 | Telemetrie, Leerlauf-Timer | **umgesetzt** (Messwerte fehlen) |
| S11 | Commit-Pipeline | **offen** |
| S12 | Arbeit je Commit | **offen** [?] |
| S13 | Löschnachweis | Tests vorhanden, nicht ausgeführt |
| S14 | Loom gegen Produktion | **teilweise** (nur M4) |
| S15 | Öffnen/Backpressure/Build | **offen** |
| S16 | Review ungelesener Module | **offen** |

## 4. Befunde (neu und bestätigt)

| ID | Sev | Befund | Beleg |
| --- | --- | --- | --- |
| **G-1** | P1 | **WAL-Kettenanker wirkungslos.** Segmentketten starten bei Null und sind nicht verbunden. Der HWM-Check setzt `check_hmac = expected_hwm`, wenn der HWM im Replay vorkommt **oder** irgendeine Live-SSTable existiert; `verify_wal_chain_completeness(hwm, hwm)` ist dann trivial wahr. Nur ohne SSTables und ohne HWM im Replay wird gegen den Tail geprüft (praktisch nie, da jeder Flush eine SSTable anlegt). Eine fehlende mittlere/ältere Segmentdatei oder ein gekürztes versiegeltes Segment wird nicht erkannt. Der HWM markiert zudem die Flush-Untergrenze, nicht den Tail; Tail-Kürzung des aktiven Segments ist damit prinzipiell nicht erkennbar. | ✔ Code `lsm/recovery.rs` (HWM-Block), `wal/mod.rs` 654/799, `wal_crypto.rs` 402–475, `wal_completeness.rs` 45 |
| **G-2** | P0/P1 | **Fehlende Live-SSTable wird still ignoriert.** Recovery iteriert über vorhandene Dateien; es gibt keinen Abgleich `manifest.live ⊆ gefundene Dateien`. Der Store öffnet mit Datenverlust ohne Fehler und ohne `BootReport`-Eintrag. | ✔ Code (`grep missing` in `recovery.rs` findet nur die SALT-Meldung); Laufbeleg fehlt (Sonde nicht ausgeführt) |
| **G-3** | P0 ∴ | **Compaction: unbekannter fsync-Ausgang löscht den Output.** `manifest.append(Replace)` kann mit `SyncFailed` (Poison) enden, obwohl die Bytes auf Platte liegen. Der Fehlerpfad gibt `Err` zurück, der armed `OutputGuard` löscht die Output-Datei. Nach Neustart: `Replace` live → Inputs tot (werden gelöscht), Output fehlt → mit G-2 stiller Verlust. Kein WAL-Fallback (anders als beim Flush). | ✔ Code `compaction/engine.rs` (Publish-Block, `OutputGuard`) |
| **G-4** | P2 | Lock-Rangtabelle widerspricht dem Code (Flush → Commit). | ✔ Code |
| **G-5** | P2 ∴ | Kein Closed-Zustand; Nutzung nach `close()` nicht typisiert abgelehnt; `Drop` ohne Warten auf Tasks. | ✔ Code (Grep) |
| **G-6** | P2 ∴ | Snapshot-Frame > 1 MiB (sehr viele Live-SSTs) lässt Rollover scheitern; Fehler wird bei nicht vergiftetem Handle nur gewarnt, Manifest wächst unbegrenzt. | ✔ Code `entry.rs` `finish_v2_frame`, `core.rs` Rollover-Warnzweig |
| G-7 | P2 | Fault-Injection über globale Statics, parallele Tests beeinflussen sich. | ✔ Code `wal/flusher.rs`, `wal/mod.rs:359` |
| G-8 | P2 | Rest-Ausnahmen vom I/O-Port (siehe S1), `sst_path.exists()` umgeht VFS/Fault-Injection. | ✔ Code |
| B1* | gelöst | Leerlauf-Timer: ohne Gegenüber kein Timer (`leader_linger`). Messung auf validiertem Medium fehlt. | ✔ Code |
| B2 | P1 | `commit_mutex` über WAL-Append + fsync; Gruppenbildung nur im Fenster. | ✔ Code |
| B6 | P1 | Loom deckt nur das Gate (M2/M3/M9/Katalog ohne Modell gegen Produktion). | ✔ Code |
| B8 | P2 [?] | Backpressure 5-ms-Sleep je Commit ab 80 %; Öffnen ≈ 280 ms nicht aufgeklärt. | ✔ Code / Messwert aus Altdoku |
| F10 | P2 | CRC-Doku in `lib.rs` ist inzwischen korrekt (IEEE); verbleibend: Loom-`allow(dead_code)`, `allow(dead_code)` in `wal/mod.rs`. | ✔ Code |

## 5. Soll-Zustand

### 5.1 Normative Invarianten

**Manifest/Katalog**
- **INV-M1** Der durable Manifest-Zustand ist die Reduktion aller bestätigten Einträge; Rollover verliert nichts. *(Ist: erfüllt.)*
- **INV-M3** Ein Batch ist ein Frame. *(Ist: erfüllt.)*
- **INV-M4** Nach Teilschreibung: bewiesene Rücknahme oder Poison; kein Retry nach fsync-Fehler. *(Ist: erfüllt für Manifest.)*
- **INV-M5** Unbekannte `.sst` werden nie still ignoriert oder gelöscht. *(Ist: erfüllt.)*
- **INV-M6 (neu)** *Katalog-Vollständigkeit:* Beim Öffnen existiert jede Live-Datei des Manifests, oder der Start schlägt typisiert fehl (`MissingLiveSstable{names}`) bzw. wird nach expliziter Policy `Degraded` gemeldet. Nie stilles Weiterstarten.
- **INV-M7 (neu)** *Outcome-unknown löscht nie Daten:* Nach `Poisoned`/`SyncFailed` löscht kein Pfad (Compaction-Output, Flush-Output, Inputs) Dateien, die durch den möglicherweise durablen Eintrag referenziert werden. Der Store wechselt in `Degraded` (read-only) und verlangt Neustart/Recovery.
- **INV-C1/C2** Katalogänderungen serialisiert unter `catalog_mutex`; `sstables.write()` nur RAM. *(Ist: erfüllt.)*

**WAL**
- **INV-W1** Kein Leerlaufwarten. *(erfüllt)* **INV-W2** `commit_mutex` nie über fsync/Timer/Ack. *(offen, B2)* **INV-W3** Seq = HMAC-Reihenfolge = Byte-Reihenfolge = Apply = Sichtbarkeit. **INV-W4** Rotationssicherheit. **INV-W5** Abbruchsicherheit nach Einreihen. **INV-W6** Fail-Stop der Pipeline.
- **INV-W7 (neu)** *Segmentkontinuität:* Jedes Segment trägt im Header `first_seq` und `anchor_hmac` (letzter HMAC des Vorgängers bzw. `[0;32]` bei Storebeginn). Recovery verlangt: (a) `first_seq(n+1) = last_seq(n)+1`; (b) Anker des ältesten vorhandenen Segments = Manifest-HWM (oder Nullanker bei Storebeginn); (c) Abweichung ⇒ `WalTruncationDetected`, Start verweigert. Der Tautologie-Zweig entfällt.
- **Dokumentierte Nicht-Garantie:** Kürzung am Ende des *aktiven* Segments um bestätigte Commits ist ohne externen Tail-Anker nicht erkennbar; das steht in der Sicherheitsdoku (Bedrohungsmodell), nicht als Versprechen.

**I/O, Sperren, Lebenszyklus**
- **INV-IO1** Jede Produktionsdateioperation über `StoreIo`; verbleibende Ausnahmen nur `io_seam.rs::RealFs` und `secure_fs` (Schlüssel/Marker, mit Begründung). Ratchet auf 0 für alle anderen.
- **INV-L1 (korrigiert)** Gültige Rangfolge ist die **tatsächlich** erzwungene: `flush_mutex (300)` vor `commit_mutex (200)` ist verboten oder Code und Tabelle werden angeglichen. Entscheidung: Tabelle folgt dem Code, d. h. neue Reihenfolge Intent → Erasure → **Flush → Commit** → Catalog → State → … ; die Rangnummern werden entsprechend neu vergeben und per `debug_assertions`-Prüfung (task-lokaler Rangstapel) erzwungen.
- **INV-S1 (neu)** *Lebenszyklus:* Zustände `Open → Closing → Closed` und `Degraded`. Nach `Closing` weist jede Mutation `Err(Closed)` ab; `close()` ist idempotent; `Drop` ohne vorheriges `close()` loggt `warn` und bricht Tasks ab, ohne dass Durability-Zusagen verletzt werden (alle bestätigten Commits sind schon im WAL).
- **INV-R1 (neu)** *Ressourcenfehler:* `ENOSPC`/FD-Erschöpfung ⇒ `Degraded` (read-only), kein Poison, Reserve-Datei (8 MiB) für Seal/Rollover (D-21), Wiederaufnahme per explizitem `resume`.
- **INV-D1** Löschnachweis nach `Sealed`. **INV-V1** Loom gegen Produktionstypen, je Modell ein Seeded-Bug-Test.

### 5.2 Zielverhalten je Subsystem

**Recovery (Zielablauf).** (1) Dir-Lock, SALT, Manifest laden. (2) **Katalogabgleich:** `live` gegen Verzeichnisinhalt prüfen (INV-M6); Ergebnis in `BootReport {orphans, missing_live, dead_removed, wal_segments, tail_truncated_bytes}`. (3) Segmentkontinuität (INV-W7). (4) Replay mit Erasure-Gate. (5) Orphan-Policy. (6) Intents/Rollbacks. Jeder Schritt hat definierte Fehlerklasse: `Corrupt` (Start verweigert), `Degraded` (read-only möglich), `Warn`.

**Flush.** Unverändert in der Struktur; Änderungen: Löschen der Output-Datei im Fehlerpfad nur, wenn das Manifest den Eintrag **nachweislich nicht** geschrieben hat (`IoFault::Clean`); bei `SyncFailed/Poisoned` Datei **behalten**, Store `Degraded`. `exists()` über VFS.

**Compaction-Publish.** Wie Ist, plus INV-M7: `OutputGuard::disarm_on_unknown_outcome()`. Bei `Poisoned` kein Dateilöschen, Inputs bleiben unangetastet im Katalog. Neustart entscheidet anhand des durablen Manifests (Replace sichtbar ⇒ Output vorhanden, Inputs dead; nicht sichtbar ⇒ Output Orphan ⇒ Quarantäne).

**Manifest.** Snapshot-Frames werden ab Grenzwert in mehrere Frames zerlegt (`tag 2` + `tag 3 Continuation`, Gesamt-CRC im Abschlussframe) oder `MAX` für Snapshots separat auf 64 MiB gesetzt (Entscheidung D-26: separates Limit, einfacher, Format bleibt v2). Rollover-Fehler ohne Poison werden als Metrik `manifest_rollover_failed_total` gezählt; ab N Fehlern `Degraded`. Altfunktionen `reconstruct_*` entfallen (Tests auf `ManifestState`).

**Commit-Pipeline (S11, unverändert aus Teil 2 §4/WP-S11, hinter Feature `commit_pipeline`).** Voraussetzungen vor Start: S9-Messwerte auf validiertem Medium, Loom M2/M3/M9 gegen Produktionstypen, Crash-Matrix grün.

**Fehlerinjektion.** `FaultVfs{plan, seed}` instanzgebunden; Statics entfallen (G-7).

## 6. Arbeitspakete

Reihenfolge nach Risiko. Jedes Paket kompiliert allein und erfüllt `deny(dead_code)`; **erst roter Test, dann Fix.**

| WP | Ziel | Inhalt | Abnahme |
| --- | --- | --- | --- |
| **T0** | Basis | Toolchain-Lauf: `cargo test -p contextra-store` (je Testdatei, Zeitlimit), `clippy -D warnings`, Ergebnisliste dieses Dokuments aktualisieren | Bericht mit Grün/Rot je Datei |
| **S17** | G-2, INV-M6 | `BootReport.missing_live`, Fehler `MissingLiveSstable`, Policy `MissingLivePolicy {Fail (Default), Degraded}` | Tests: `.sst` löschen ⇒ Start schlägt fehl; Policy Degraded ⇒ read-only; Positivkontrolle |
| **S18** | G-3, INV-M7 | `IoFault`-Klasse `Clean/Unknown`; Guard-Disarm; Flush-Fehlerpfad analog; `Degraded`-Zustand | Fault-Test: `SyncFailed` bei `Replace` (mit/ohne durabler Bytes) ⇒ Neustart verliert nichts; Crash-Matrix über Publish |
| **S19** | G-1, INV-W7 | WAL-Segmentheader `first_seq`+`anchor_hmac` (Formatversion `MFW4`, Reader liest `MFW3` weiter, Migration beim nächsten Segment), Kontinuitätsprüfung, Tautologiezweig entfernen | Tests: Segment löschen/vertauschen/kürzen ⇒ `WalTruncationDetected`; Alt-WAL (`MFW3`) öffnet weiterhin; Fuzz-Target Frame-Decoder |
| **S20** | G-4, S7 | Rangtabelle korrigieren, `RankedMutex` (`debug_assertions`), `allow(dead_code)` bereinigen | Test löst Rangverletzung aus ⇒ `debug_assert` |
| **S21** | G-5, INV-S1 | Lebenszyklus-Zustände, `Err(Closed)`, `Drop`-Warnung | Tests: Nutzung nach `close`, doppeltes `close`, Drop ohne `close` + Neustart |
| **S22** | G-6 | Snapshot-Limit/Continuation, Rollover-Fehlermetrik | Test mit 50 000 Live-SSTs (MemVfs) |
| **S1b** | G-8 | Ratchet-Abbau: `scanner/*`, `lsm/engine.rs`, `util.rs` auf `StoreIo`; `exists()` im Flush | `no_direct_fs_in_production` ohne diese Einträge |
| **S5b** | G-7 | `FaultVfs`, Statics entfernen | parallele Fault-Tests ohne Interferenz |
| **S11** | B2 | Commit-Pipeline (siehe Teil 2) | wie dort |
| **S14b** | B6 | Loom M2, M3, M9, Katalog-Publish gegen Produktionstypen + Seeded-Bug-Tests | `loom_gate.py` grün, Seeded-Bugs rot |
| **S15/S16** | B8, Review | Backpressure-Hysterese, Öffnen instrumentieren, Review `reader`, `block_cache`, `memtable`, `tenant_codec`, `replay`, `erasure/*` | wie Teil 2 |
| **R1** | INV-R1 | `RESERVE`, `ENOSPC` ⇒ `Degraded`, `resume` | ENOSPC-Fault-Test |

Abhängigkeiten: T0 → (S17, S18, S19 parallel) → S20/S21 → S11 (nach S14b).

## 7. Teststrategie

1. **Crash-Matrix mit `CrashVfs`** über jede Mutation von WAL, Manifest, Flush-Publish, Compaction-Publish und Erasure-Job; Prüfungen: Präfix-Eigenschaft bestätigter Commits, kein gelöschter Schlüssel erscheint, Store öffnet oder meldet typisierten Fehler, `BootReport` konsistent.
2. **Outcome-unknown-Matrix (neu):** Für jede fsync-Stelle zwei Varianten, „Bytes landen trotzdem“ und „Bytes landen nicht“; Erwartung: kein Datenverlust, `Degraded`.
3. **Manipulationstests (neu):** fehlende Live-SST, fehlendes/gekürztes/vertauschtes WAL-Segment, Manifest-Tail-Flip, Header-Flip.
4. **Referenzmodell:** `proptest_model_based` um `Rollover`, `CompactNow`, `FlushNow`, `Crash+Recover` erweitern; Orakel `BTreeMap`-Historie.
5. **Differential:** gegen `redb` (vorhanden), um Compaction- und Recovery-Pfade ergänzen.
6. **Loom:** je Invariante ein Modell, ≤ 3 Threads, Preemption-Bound 2.
7. **Fuzz:** `Manifest::load`, WAL-Frame-Decoder, SSTable-Block-Decoder.
8. **Mutation:** Garantien INV-M6, M7, W7, S1 in `mutants-guarantees.toml`.
9. **Gates:** `no_direct_fs_in_production` (Ratchet), `no_test_hooks_in_release_api`, `forbid(unsafe_code)`, Feature-Unification (`cargo tree -e features`), Doc-Wahrheit (Rangtabelle, CRC-Angabe).
10. **Benchmarks:** nur auf validiertem Medium (D-03); `wal_bench`/`lsm_concurrency` auf `iter_custom` umbauen, bevor Zahlen zitiert werden.

## 8. Widersprüche, Risiken, blinde Flecken

| # | Punkt | Auflösung |
| --- | --- | --- |
| W-11 | Alt-Spec F1/INV-M1 wertet „WAL-HWM überlebt Rollover“ als Schutz gegen Truncation; der Check ist wirkungslos (G-1). | S19; Alt-Aussage zurückgenommen |
| W-12 | Teil 2 behauptet „6 Loom-Dateien ohne Produktionsimport“; am HEAD existiert nur `loom_gate.rs` mit Produktionsimport. | Statusspalte §3 |
| W-13 | Lock-Tabelle (Commit → Flush) ↔ Code (Flush → Commit). | INV-L1 |
| W-14 | ENTSCHEIDUNGEN D-20 „Intent-Dateien erledigt“; Pflichttest „Intent nach Rollback gelöscht“ nicht verifiziert. | T0 |
| W-15 | D-11 (keine Manifest-Generationen) ↔ INV-M7: Bei `Degraded` darf nichts gelöscht werden; kein Widerspruch, aber `MANIFEST.v1.bak`-Lebensdauer muss definiert sein. | Löschung erst nach erstem erfolgreichen Flush *und* Rollover |
| R-1 | Rest-Risiko: Tail-Kürzung des aktiven WAL nicht erkennbar (§5.1). | Dokumentiert, optionaler externer Anker (z. B. signierter Commit-Zähler im Manifest je Flush) als ADR |
| R-2 | Format-Änderungen (`MFW4`) sind nicht abwärts-schreibkompatibel; kein Downgrade. | Release-Note, Migrationstest |
| R-3 | Alle Befunde G-3, G-5, G-6 sind ∴ (nicht reproduziert); G-2 ist im Code eindeutig, ein Lauf fehlt. | T0 liefert die Läufe als erste Tests von S17/S18 |
| R-4 | Messwerte `[B]` aus der Alt-Analyse stammen von einem dirty Stand (`ff2c2a41c`). | Wiederholung vor Abnahme |
| R-5 | `HashMap/HashSet` in Recovery ↔ P28-Verbot. | Clippy-Lauf in T0 klärt, ob Ausnahme existiert |

## 9. Definition of Done (Store gesamt)

1. T0-Bericht: alle Store-Tests grün, Clippy ohne Warnung.
2. INV-M6, M7, W7, S1, L1 durch rote-dann-grüne Tests belegt.
3. Crash- und Outcome-unknown-Matrix grün über alle I/O-Grenzen.
4. Ratchet `no_direct_fs_in_production` nur noch mit `io_seam.rs` und `secure_fs`.
5. Loom-Modelle gegen Produktionstypen inkl. Seeded-Bug-Tests.
6. Doc-Wahrheit: Rangtabelle, Formatbeschreibung, Garantien/Nicht-Garantien (§5.1) entsprechen dem Code.
7. S11-Abnahmekriterien aus Teil 2 (TPS@8 ≥ 4 × TPS@1, Einzel-Writer ≤ fsync + 300 µs) auf validiertem Medium berichtet.
