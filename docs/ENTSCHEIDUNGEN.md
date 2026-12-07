# Contextra – Entscheidungsregister Rev. 10 (Synchronisiert mit MSA v4.2 + Erratum `E-54`)

**Stand:** 2026-12-07 · **Rev. 10:** `D-79`…`D-87` und Erratum `E-54` auf HEAD `55e121e26` (finale Bereinigung aller offenen Fragen und blinden Flecken, Korrektur von `SPEC` §6.9, `MFW5`, `CommitApplier`, Generationen-`compact()`, `has_vector`, Windows `DirSyncStatus`, Rückbau SSI/Observer) · **Rev. 9:** `D-66`…`D-77` und Erratum `E-50` auf HEAD `ad9f3cd99` (vertikale Verschmelzung, Herleitung `docs/architektur-neuentscheidung-2026-12-05.md`) · **Basis Rev. 8:** Branch `mvcc/wp-03b-registration`, HEAD `b739c6ab0` (Rev. 8: `D-46`…`D-64`, Erratum `E-46`; Nachtrag `D-65`/`E-47` auf `ce8ccd9e7`); Rev. 7 auf `ffd75a6b0`, Rev. 6 auf `7e17f1b58` · **Rolle:** Principal Rust Engineer · **Geltung:** normativ (Rang 2 nach `docs/SPEC.md` MSA v4.2); bei Widerspruch gilt `docs/SPEC.md` v4.2.

> **Verifikationsgrenze (unverändert ehrlich).** Für die vorherige Basis (`a4dfa1e79`) wurden der Klon statisch gelesen (`grep`, `sed`, Typdefinitionen) und `python3 tools/erasure_gates.py` ausgeführt. Für **Rev. 6 (`D-34` / Erratum `E-34`) am `HEAD 7e17f1b58`** wurden zusätzlich `python3 tools/erasure_gates.py` (605 Dateien, 0 Verstöße, 28 Altlasten) sowie gezielte `cargo test`-Läufe der Löschkette ausgeführt (`contextra-store --lib erasure::` 14/14 PASS, `contextra-store --test core erasure_` 12/12 PASS, `contextra-engine --lib erasure::` 1/1 PASS, `contextra-engine --test tx_recovery_and_erasure` 6/6 PASS, `contextra --test deletion_e2e` 2/3 mit reproduziertem 60s-Timeout `K-51` in `test_tdel_1_canary_bytes_erased_after_erase_purged`). Ein vollständiger `--workspace`-Lauf steht für die R0-Pakete weiterhin aus. Jede Aussage trägt deshalb eine Evidenzklasse:
> **✔ Code** am Klon gelesen · **✔ Lauf** ausgeführt · **◆ Entscheidung** Festlegung ohne Messbedarf · **▷ Abnahme** Entscheidung steht, ein Lauf bestätigt nur die Abnahmekriterien.
> „Offen“ heißt ab jetzt ausschließlich: *Entscheidung getroffen, Ausführung steht aus*. Es gibt keine ungeklärte Fachfrage mehr.

**Namensraum.** `D-xx` bezeichnet ausschließlich Einträge dieses Registers; es ist **nicht** das `D-06` aus der Konzeptquelle (SPEC ADR A „revidiert D-06“) und nicht `V-D6` des Vectors.

**Leseregel.** §1 = D-01…D-26, §1b = D-27…D-37, §1c = D-38…D-45, §1d = D-46…D-65, §1f = D-66…D-78 (Rev. 9), §1g = D-79…D-87 (Rev. 10), §1e = Wortlaut aller Errata. §2 = Prüfaufträge PA-xx mit Ergebnis. §3 = Korrekturen an den Eingangsdokumenten. §4 = Verweis auf den Umsetzungsplan.

---

## 1. Entscheidungen

### D-01 Löschsemantik (Plan §12.1, §6.2, Analyse R1/0.3, Store K5) ◆ ✔ Code

**Frage.** Garantiert `delete` physisches Entfernen, oder nur `erase`?
**Entscheidung: Option A.** `delete` = Retire (Tombstone, logisch). Physisches Entfernen (G3) gilt **nur** nach `erase(…, AwaitLevel::Purged)` im Zustand `Sealed` (danach `Completed`). Das ist ADR A und F (SPEC §5.2) und damit keine neue Entscheidung, sondern die Auflösung eines Widerspruchs: Plan §6.2 und Analyse 0.3 führten sie noch als offen.
**Beleg.** `delete` schreibt einen Tombstone (`store/src/lsm/ops/write.rs:130`). `Contextra::erase` existiert (`engine/src/erasure/api.rs:127`), `drop_collection` läuft bereits über `drop_collection_with_erasure` (`engine/src/contextra_impl/collections.rs:308`).
**Fristen.** Erase: SLA 24 h, Koaleszenzfenster 5 min (ADR D). `delete`: **keine** Frist für physische Entfernung, keine Zusage nach Compaction.
**Abgrenzung (wichtig).** `PerformanceProfile::Compliance` (`contextra/src/performance_profile.rs`) und `ErasureProfile::Regulated` (`types/src/erasure.rs:266`) sind **zwei getrennte Achsen**. Nur `ErasureProfile::Regulated` ändert Löschverhalten (ADR F: `delete` löst dort `erase(Document)` aus, Await-Level `Gated`). `PerformanceProfile::Compliance` ändert die Löschsemantik **nie**. Plan-Option B („Compliance mappt `delete` auf `erase(Purged)`“) ist damit **verworfen**.
**Folge.** `deletion_e2e::test_tdel_1_canary_bytes_erased_after_compaction` wird ersetzt durch (a) `test_tdel_1_canary_bytes_erased_after_erase_purged` (`erase(Document, Purged)`, erwartet `ErasureState::Sealed`, Scanner nennt Datei + Offset bei Treffer) und (b) `test_delete_is_retire_not_purge` (nach `delete`+`flush` ist der Schlüssel nicht lesbar, Canary-Bytes dürfen physisch noch existieren; der Test dokumentiert das als Norm). **Abnahme:** beide grün, Mutationsprobe auf (a) rot.
**Status (Rev. 6 / MSA v3.2):** `delete` = Retire (Tombstone) **und** `erase(…, AwaitLevel::Purged)` bis `Sealed` für physische Entfernung auf Dateisystemebene (G3) **BESTÄTIGT**; `ErasureProfile::Regulated` und `PerformanceProfile::Compliance` bleiben **SUPERSEDED durch D-34 / D-31**.

### D-02 Ort der Sync-Fassade (Plan §12.2) ◆

**Entscheidung: neue Crate `contextra-sync`**, Ring 0, Klasse A, `may_depend_on = []`, **keine** Abhängigkeit auf `tokio`; `loom` nur als `cfg(loom)`-Dev-/Target-Abhängigkeit.
**Begründung.** `contextra-sys` ist `unsafe_island` und Miri-Scope; eine Sync-Primitive hat keinen Grund, an dessen Prüfumfang und Review-Fläche zu hängen (R-1: `unsafe` wird auf Inseln begrenzt). Eine eigene Crate hält Klasse-A-Isolation (E-04: eine Primitive je Crate) und lässt sich per `cfg(loom)` getrennt bauen.
**Folge.** (1) Root-`Cargo.toml`: Mitglied + `workspace.dependencies`. (2) `capabilities.toml`: neuer Block `[crates.contextra-sync]`, `klasse='A'`, `ring='Ring 0'`, `unsafe_island=false`, `may_depend_on=[]`, `test="cargo test -p contextra-sync --locked"`; Verbraucher (`store`, `mvcc`, `vector`) tragen `contextra-sync` in `may_depend_on` ein. (3) `deny.toml`: keine Änderung nötig (`deny.toml` enthält keine Sonderregeln für `loom`; geprüft ✔ Code), `loom` bleibt auf `cfg(loom)` beschränkt. (4) Layering-Gate: wirkt erst nach E-29 (Root-Tests laufen nie), siehe WP 0.2.
**Abnahme.** `tests/layering.rs` (als Mitglied-Test, E-29) grün, `cargo tree -p contextra-sync` zeigt 0 interne Kanten.
**Status (Rev. 5 / MSA v3.1):** **BESTÄTIGT**; zusätzlich wird `store/src/sync.rs` auf `contextra-sync` konsolidiert (`tests/arch` übernimmt das Layering-Gate). *Präzisiert durch Erratum `E-44` (`docs/SPEC.md` Anhang A): für `contextra-sync`/`contextra-mvcc` heißt das Cfg `contextra_loom`.*

### D-03 Zielmedium für Durability-Messungen (Plan §12.3) ◆

**Entscheidung.** Durability-Zahlen zählen nur auf einem **validierten Medium** (Plan WP-C5): echtes Blockgerät unter ext4 oder xfs, **nicht** `tmpfs`/`ramfs`/overlay, Median-`fsync` ≥ 20 µs, `findmnt -T "$TMPDIR"`, Governor und Blockgerät in `env.txt`. Es gibt **zwei** Messklassen, die getrennt berichtet und **nie gemittelt** werden: **M-PLP** (NVMe/SSD mit Power-Loss-Protection) und **M-CONSUMER** (ohne PLP). Runner: `runs-on: [self-hosted, bench]` (Plan §8.3), dediziert, Swap = 0, Last < 1, Median-CV < 15 %.
**Entscheidungsregel für Defaults.** Ein Default (`group_commit_window_micros`, `batch_window_micros`) ändert sich nur, wenn die Änderung auf **beiden** Klassen p50 nicht verschlechtert und p99 nicht um mehr als 10 % verschlechtert. Bis dahin bleiben 500 µs / 100 µs unverändert; D-04 wirkt unabhängig davon.

### D-04 Leerlauf-Wartezeiten im Commit (Store B1, Store K2) ◆ ✔ Code

**Entscheidung.** Der Leader wartet das Gruppenfenster **nur**, wenn bereits ein weiterer Commit in der Warteschlange steht oder zeitgleich einreiht; ein Einzel-Writer zahlt **keinen** unbedingten Timer. Entsprechend im Flusher: nach dem `try_recv`-Drain entfällt `timeout_at(…)`, solange `pending_cmd.is_none()` und die Queue leer ist.
**Begründung.** Strukturelle Verbesserung, medienunabhängig: Ein Timer mit ≥ 1 ms effektiver Auflösung kann bei Einzel-Writer nie Nutzen stiften. Nur der Fensterwert (D-03) hängt am Medium, die Existenz des Leerlauf-Timers nicht.
**Folge/Abnahme.** WP-S9: `lsm_commit_probe` (1 Writer, 1 000 Commits à 1 Put) vorher/nachher; Gruppenbildung bei 32 Writern darf nicht schlechter werden. Beide Fenster (LSM und Flusher) werden getrennt gemessen (K2).

### D-05 Hypothesen [H] des Plans ◆

Für jede Hypothese ist die Folge **unabhängig vom Diagnoseergebnis** festgelegt; der Diagnoseschritt wählt nur die Zeile.

| [H] | Entscheidung |
| --- | --- |
| Plan §3.1 Miri mit `mlock`/`mmap`/SIMD-Intrinsics | Tests, die diese Pfade berühren, erhalten `#[cfg(not(miri))]` **und** einen Schattentest über den sicheren Fallback (Scalar-Pfad, `Vec` statt `mmap`); SIMD-Verifikation läuft als Differenzialtest Scalar ↔ SIMD auf nativ, nicht unter Miri. `store` gehört nicht in den Miri-Scope (`#![forbid(unsafe_code)]`, K4). |
| Plan §6.3 Compliance-Profil öffnet nicht | Es gilt der Entscheidungsbaum des Plans; **FailClosed bleibt** bei `MemoryLockFailed`. Der Fehler muss handlungsleitend sein (Limit, aktueller Wert, `ulimit -l`-Hinweis). Der Runner setzt `ulimit -l`. |
| Plan §6.4 Mandanten-Drop | siehe D-06. |

**Status (Rev. 5 / MSA v3.1):** Miri-Regel für `sys`/`simd` **BESTÄTIGT**; `Compliance`/`mlock(FailClosed)` **SUPERSEDED durch D-30 und D-31**.

### D-06 Namenswiederverwendung nach Collection-Drop (Plan §6.4) ◆ ✔ Code

**Entscheidung.** Ein Collection-Name darf **erst nach `ErasureState::Completed`** wiederverwendet werden. Davor liefert `collection_for_tenant` für den Namen `Err(ContextraError::Erased)` (bestehende Variante, DTO-Code `ERASED`, `types/src/error.rs:382`); es wird **keine** neue Fehlervariante eingeführt.
**Begründung.** G3 braucht die Layer-Registrierung bis `Completed` (`drop_collection_with_erasure`); sofortige Wiederverwendung wäre eine Scope-Kollision (I-8).
**Folge.** `test_tenant_drop_collection_invalidates_cache_and_clears_data` wird auf `drop_collection_with_erasure` + `wait_completed` umgestellt; ein zweiter Test prüft `Err(Erased)` **vor** `Completed`; Loom-Modell **M11** (kein Alt-Handle zwischen `erase` und `tenant_collections.write().remove`).
**Status (Rev. 6 / MSA v3.2):** **BESTÄTIGT durch D-34 (Rev. 6)** — Namenswiederverwendung nach `drop_collection_with_erasure` erst ab `ErasureState::Completed`, vorher `Err(ContextraError::Erased)`.

### D-07 Sichtbarkeitsmodell des Stores (Store §7, blockierte WP-S11) ✔ Code ◆

**Befund.** Zwei Zähler: Punkt- und Bereichslesen nutzen die **Sequenznummer** (`last_applied_seq`, `lsm/ops/read.rs:20`); `last_committed_tx` (TxId) dient SSI/Rollback, `get_tx_snapshot` (`read.rs:89`) und dem Purge-Snapshot (`erasure/purge_lsm.rs:573,634`).
**Entscheidung.** **Sichtbarkeitskriterium ist die Sequenznummer** (`last_applied_seq`, Release-Store **nach** Apply, Acquire-Load beim Snapshot). `TxId` ist ausschließlich Konfliktdomäne. Jeder Pfad, der Sichtbarkeit über `last_committed_tx` ableitet, muss entweder beweisen, dass `seq ≤ last_applied_seq` mit `tx ≤ last_committed_tx` äquivalent ist, oder auf `seq` umgestellt werden. Invariante bleibt aus `compaction.rs:214`: `last_committed_tx` wird vor `sstables.push()` aktualisiert.
**Abnahme.** Die Blockade von WP-S11 ist aufgehoben; die Terminierung bleibt Phase 3 (nach S9, S10, S14). Pflichttest: Purge-Snapshot und Lese-Snapshot sehen für denselben Zeitpunkt dieselbe Schlüsselmenge (Property-Test Put/Commit/Purge-Interleaving).

### D-08 `wal_bench` und `spawn_blocking`-Hops (Store §7) ✔ Code

**Befund bestätigt.** `append_batch_concurrency` in `store/benches/wal_bench.rs` legt **in jeder Iteration** `TempDir::new()` und `Wal::open_with_config` an: Jede Zelle enthält Öffnungs- und Verzeichniskosten.
**Entscheidung.** Umbau auf `iter_custom` (Setup außerhalb der Zeitmessung, ein `Wal` je Sample-Gruppe). Bis dahin dürfen aus diesem Bench **keine** absoluten Latenzen zitiert werden. WP-S1 (`AppendFile`) führt Write und Sync **in einem** `spawn_blocking`-Block je Batch aus; der verschlüsselte Pfad (`wal/io.rs`) wird nach WP-S9 (`flusher_write`, `flusher_fsync`) bewertet, nicht vorher geändert.

### D-09 Prüfsumme: CRC-32 IEEE über `crc32fast` (E-11) ✔ Code

**Entscheidung.** `crc32fast`, **CRC-32 IEEE**, Blake3 für Vollintegrität. Die Store-Spec sprach noch von CRC32C über `crc32c`: Die Crate steht **nicht** in `Cargo.lock` (0 Treffer), der gesamte Store nutzt `crc32fast` (WAL, Manifest, SSTable, Erasure-Journal). Doku wird korrigiert, kein Formatwechsel. Ein Wechsel auf CRC32C wäre ein Formatbruch ohne Nutzen und ist ausgeschlossen.

### D-10 Windows (E-16, Vector §7.3) ◆ ✔ Code
**Status (Rev. 8):** **PRÄZISIERT durch `D-57`** — Windows ist Tier 1; `DirSyncUnavailable` und Health `dir_sync: Unproven` bleiben. **Status (Rev. 10):** **PRÄZISIERT durch `D-84`** (`Result<DirSyncStatus>` statt Self-Poisoning).


**Entscheidung.** Windows ist **Tier 2**. Verzeichnis-Sync ist nicht verlässlich verfügbar ⇒ `DurabilityError::DirSyncUnavailable` (**existiert im Code noch nicht**, `grep` 0 Treffer ⇒ Arbeitspaket V2/S1). Der Store läuft im Profil *Standard* mit dokumentiertem Abstrich; *Regulated* **verweigert den Start** (`ErasureProfile::Regulated` + Windows ⇒ `Err`). Vector meldet den Fehler typisiert, statt ihn zu verschlucken.
**Abnahme.** `cfg(windows)`-Test (Dir-Sync liefert den Fehler) und Linux-Test mit `CrashVfs`, der denselben Fehlerpfad simuliert.

### D-11 Manifest-Generationen (E-22) ✔ Code

**Entscheidung.** Alte Manifest-Generationen werden **nicht** aufbewahrt. Einzige Ausnahme `MANIFEST.v1.bak` (Migration v1→v2, `manifest/core.rs:336`). Begründung: Rollover schreibt einen vollständigen Snapshot (`CURRENT_MANIFEST_VERSION = 2`); Aufbewahrung alter Generationen würde Erasure-Restbestände verlängern (I-12).

### D-12 `contextra-durable-fs` im Vector (Vector §7.1, E-18) ◆

**Entscheidung: bewusst duplizieren, kein Adapter-Feature.** Vector (Klasse A, Ring 0) behält die interne Primitive `persistence::durable`. Der Adapter `durable-fs` entfällt endgültig; Gleichheit des Verhaltens sichert die gemeinsame Konformanzsuite (SPEC §8.3, E-04), nicht ein geteilter Code. Befund am Code: `persistence/atomic.rs:40` verschluckt den Dir-Sync-Fehler (`let _ = dir.sync_all();`) ⇒ V2.
**Status (Rev. 5 / MSA v3.1):** `durable-fs`-Entfall **BESTÄTIGT**; statt 3-fach-Duplizierung zentrale kleine OS-Primitiven (`DirLock`, `write_atomic`, `sync_dir`) in `contextra-sys` (**PRÄZISIERT durch D-27**).

### D-13 Fehlertyp des Vectors (Vector §7.2) ◆

**Entscheidung.** `VecError` bleibt **eigenständig** im Vector-Crate und geht **nicht** in `contextra-types` auf. Die Abbildung `VecError → ContextraError` liegt am Ring-1-Rand (Feature `types`, bereits optionale Abhängigkeit). `is_recoverable_by_rebuild()` bleibt typisiert. Begründung: Klasse-A-Autarkie (`may_depend_on` minimal).

### D-14 DocId-Breite (Vector §7.4, E-17) ◆

**Entscheidung.** **Compile-Zeit-Feature** (`docid-128`), Breite im Vector-Header gespeichert und beim Öffnen gegen das Feature geprüft (Mismatch ⇒ typisierter Fehler). Laufzeitbreite ist **verworfen**: Sie kostet Monomorphisierung/Verzweigung im Hot Path und bringt keinen Nutzen, da Breite eine Formateigenschaft ist.

### D-15 Reader-Strategie im Vector (Vector §7.5) ◆ ✔ Code

**Entscheidung: RCU.** Search klont `Arc<Core>` unter kurzem Lock und traversiert ohne `nodes`-Guard. Umsetzung als `RwLock<Arc<Core>>` (Muster ADR C), **ohne** neue Abhängigkeit (`arc-swap` steht nicht im Workspace, geprüft ✔ Code).
**Der Benchmark ist Abnahme, nicht Entscheidung:** `contention_bench`, p99 ≤ 1,5× Einzel-Writer bei 1/4/8 Writern; Spitzen-RAM während Rebuild ≤ 2× Dauerzustand (`ram_reduction`-Tests als Gate). Verfehlt die Speicher-Grenze, wird der Rebuild **inkrementell** gestaltet (Core-Teilmengen), die Reader-Strategie bleibt RCU.
**Status (Rev. 5 / MSA v3.1):** **PRÄZISIERT durch D-35** — `wp14b` zeigte auf 2 vCPU kein Lock-Problem (1,00/0,93/0,97); RCU-Umbau nur bei nachgewiesenem Reader-Engpass auf ≥ 8 dedizierten Kernen.

### D-16 Erasure-Profile: `Embedded` entfällt (neu, E-35) ✔ Code

**Befund.** SPEC §5.1 nannte drei Profile (*Regulated*, *Standard*, *Embedded*). `ErasureProfile` hat **zwei** Varianten (`Standard`, `Regulated`, `types/src/erasure.rs:266–272`); `Embedded` existiert in keinem Crate (Ringsuche, 0 Treffer außerhalb Vector).
**Entscheidung.** Kein drittes Profil. Fehlende Layer (Feature aus) werden in *Standard* als `exceptions += FeatureDisabled{layer}` ausgewiesen, Garantie bleibt `gated`; *Regulated* verweigert fehlende Pflicht-Layer. SPEC §5.1 ist korrigiert.
**Status (Rev. 6 / MSA v3.2):** **SUPERSEDED durch D-34** (kein `ErasureProfile::Regulated`, keine Erasure-Profile-Matrix).

### D-17 Facade-Invariante „≤ 20 `pub fn`“ (PA-20) ◆ ✔ Code

**Befund.** `contextra/src/lib.rs` hat 2 `pub fn`; `grep -c` über `contextra/src` ergibt 36 (builder 15, agent_memory 7, performance_profile 4, query_rewriter 4, collection_profile 3, lib 2, boot 1), nicht 45 (Zählweise der Altmessung unklar).
**Entscheidung.** Die Invariante gilt für die **Wurzelfläche**: `pub fn` in `lib.rs` plus inhärente Methoden des Typs `Contextra`. Builder-Setter, Profil- und Hilfsmodule sind ausgenommen, müssen aber `pub(crate)` bleiben, wenn sie nicht zur dokumentierten API gehören. Kopfkommentar `lib.rs:3` wird präzisiert; Messung als Gate in `tools/` (zählt per `syn`/`rg`, nicht per Hand).
**Status (Rev. 5 / MSA v3.1):** **PRÄZISIERT durch D-28** (gilt für `contextra` nach direkter Anbindung an `contextra-engine` und Auflösung von `contextra-db`).

### D-18 `CheckpointMeta.metadata` (PA-16) ✔ Code

**Entscheidung: Feld bleibt.** Es ist Teil des persistierten Manifests (`checkpoint/src/manifest.rs:117–206`, `meta.rs:69`); Streichen wäre ein Formatwechsel. Dokumentation: freies JSON, nie Klartext schutzbedürftiger Daten (I-12).

### D-19 `Purger`/`ScanTarget`/`ScanSession` (PA-17) ✔ Code

**Entscheidung: Migration nach `ResolvedScope`, kein Löschen.** Verwender sind vorhanden (`text/src/inverted/{purge,scanner}.rs`, `testkit/src/{erasure_mocks,conformance/erasure_layer}.rs`, `ports/src/conformance.rs`).
**Status (Rev. 6 / MSA v3.2):** **PRÄZISIERT durch D-34 (Rev. 6)** — veraltete `Purger`/`ScanTarget`-Altpfade (`store/src/scanner/`, `text/inverted/purge.rs`, `vector/compat/purge.rs`, `graph/purger.rs`) entfallen; `ErasureLayer`/`LayerScanner` und `KernelStoreScanner` nutzen einheitlich `ResolvedScope`.

### D-20 Intent-Dateien beim Start (PA-14) ✔ Code

**Befund.** `lsm/recovery.rs:466–475` erkennt `rollback-*.intent`, sammelt `pending_rollbacks` und verarbeitet sie (`recovery.rs:802`); `*.tmp`, `SALT.tmp.*`, `MANIFEST.new.*` werden entfernt. **Entscheidung:** erledigt; Pflichttest „Intent nach erfolgreichem Rollback gelöscht“ ergänzen (WP-S3).

### D-21 ENOSPC- und FD-Erschöpfung (Store §7) ◆

**Entscheidung.** Beim Öffnen wird eine **Reserve-Datei** (`RESERVE`, 8 MiB, vorab angelegt) wie beim Erasure-Journal gehalten. Bei `ENOSPC` im WAL/Manifest gibt der Store sie frei, schließt Seal/Rollover ab und wechselt in den Zustand **read-only/Degraded** (kein Poison, keine Datenverluste); Wiederaufnahme erst nach freiem Platz und explizitem `resume`. FD-Erschöpfung beim Rollover ⇒ Rollover-Fehler **vor** `rename` (kein Poison, Temp-Datei wird entfernt); Regressionstest existiert (`tests/recovery_fd_exhaustion_regression.rs`).
**Status (Rev. 6 / MSA v3.2):** **PRÄZISIERT** — optionale Store-ENOSPC-Härtung (P2); das Erasure-Journal legt beim Boot keine 8 MiB mehr vorab an (`D-34` Rev. 6: lazy Anlage / Reserve ≤ 64 KiB).

### D-22 Zeit und Zufall (Store §7) ✔ Code

**Entscheidung.** Quarantäne-Zeitstempel (WP-S3) laufen über den `Clock`-Port (`ports/src/clock.rs:8`); `Instant::now`/`SystemTime::now` bleiben per `clippy.toml` verboten (P28).

---

### D-23 Bedeutung von `purged` und neues Feld `media` (K-61) ◆
**Status (Rev. 6 / MSA v3.2):** **PRÄZISIERT / TEILWEISE SUPERSEDED durch D-34 (Rev. 6)** — ehrliche Definition „`purged` = aus allen aktiven Contextra-Dateien entfernt“ bleibt verbindlich (`AGENTS.md` Regel 8); `ErasureStatus.media`, `MediaResidue` und `StoreLedger` entfallen.

**Befund.** G3 entfernt Dateien per `remove_file` (`store/src/erasure/pending.rs:216`). Freie Blöcke behalten die Bytes. `Guarantee` kennt nur `gated`/`purged`/`crypto_erased`; `T-DEL-1` sucht nur in Dateien.
**Entscheidung.** `purged` heißt ausschließlich „aus allen Contextra-Dateien und Zeugen entfernt“. `ErasureStatus` und Ledger führen `media ∈ {Unlinked, Overwritten, CryptoErased}`. Nur `CryptoErased` rechtfertigt „unwiederherstellbar“; sonst `exceptions += MediaResidue`. `Overwritten` ist Best Effort (SSD, CoW, Journaling-Dateisysteme) und nie gleichwertig. Default bleibt `Unlinked` (ADR B).

### D-24 Stufe 2 für *Regulated* vorziehen (K-61) ◆
**Status (Rev. 6 / MSA v3.2):** **SUPERSEDED durch D-34** (kein `Regulated`-Profil, keine Stufe-2-Pflicht).

**Entscheidung.** E9 bleibt für *Standard* opt-in, wird für *Regulated* aber Pflicht und liegt vor dessen Auslieferung. Begründung: ohne Krypto-Löschung gibt es für Klartext-Medien keine belastbare Aussage jenseits des Dateisystems. Empfehlung an den Produkt-Owner: *Regulated* ohne verschlüsselte Medien startet nicht. **Freigabe durch den Owner steht aus.** *(Gegenstandslos — SUPERSEDED durch `D-34`.)*

### D-25 Scrub über Port statt Kante `store → durable-fs` (K-61) ◆
**Status (Rev. 6 / MSA v3.2):** **SUPERSEDED durch D-34** (`MediaScrub`-Port entfällt; `contextra-durable-fs` wird nach `D-27` entfernt).

**Entscheidung (Vorschlag, ändert ADR B nur in der Ausführung).** Neuer Port `MediaScrub` in `ports`; Adapter in `engine`/`contextra` nutzt `durable-fs::scrub`. Reihenfolge je Datei in `PendingDelete`: Eintrag persistieren ⇒ Scrub ⇒ `fsync` ⇒ `remove_file` ⇒ `sync_dir`. Scrub-Fehler ⇒ Eintrag bleibt, Retry; nach `pending_retry_limit` ⇒ `MediaResidue`. Damit entfällt die nach §3.2 Regel 3 eintragspflichtige Kante. **Freigabe durch den Owner steht aus.** *(Gegenstandslos — SUPERSEDED durch `D-34`.)*

### D-26 Group-Commit hält `commit_mutex` über I/O (WP-2, Option B) ◆ ✔ Lauf

**Status (Rev. 5 / MSA v3.1): ABGESCHLOSSEN.** Option B (`commit_mutex` über `fsync`) wird mit WP-2B Stufe 1 (`Wal::next_wal_seq`) dauerhaft akzeptiert, solange Multi-Writer-Batching auf echtem Blockmedium ≥ 20 Commits/`fsync` liefert (`evidence/2026-12-01-store-commit-durchsatz/` belegt 25,6 Commits/`fsync`). Kein `CommitOrderGate` ohne nachgewiesenen Multi-Writer-Engpass; der Test `commit_tests.rs:391` wird entsprechend seinem realen Verhalten ehrlich umbenannt/bereinigt (`AGENTS.md` Regel 9). **Status (Rev. 10):** Ab `V3` **SUPERSEDED durch `D-80`** (Einzelschreiber-WAL-Writer-Aktor ohne `commit_mutex`).

**Frage.** Ticket-Gate (Option A) oder Erratum (Option B)?
**Vorschlag: Option B, befristet** bis INV-SEQ-1 hergestellt ist.
**Grund.** INV-SEQ-1 (Lücken in WAL-Seqs sind erlaubt) gilt am HEAD `aa2d3fc` nicht. `IntegrityVerifier` lehnt jede Lücke ab (`crates/contextra-crypto/src/wal_crypto.rs`, `verify_and_update_v3` und `verify_and_update_v2`, Meldung `Sequence gap detected`). Der Audit-Test `test_sequence_number_gap_rejected` (`crates/contextra-crypto/tests/wal_integrity_audit.rs`) verlangt das ausdrücklich. Spezifikation §6.4 Nr. 4 schreibt für diesen Fall Option B vor.
**Beleg.** `cargo test -p contextra-store --locked --test replay_accepts_seq_gaps -- --ignored`: `Sequence gap detected: expected 3, got 9`.

**Schwerer Folgebefund (Blocker, unabhängig von WP-2).** Ein fehlgeschlagener Commit gibt seine Seqs nicht zurück. Der nächste bestätigte Commit schreibt hinter die Lücke in dasselbe WAL-Segment. Nach einem Crash vor dem Flush scheitert das Öffnen des Stores mit `Sequence gap detected: expected 3, got 5`. Reproduziert für `group_commit_window_micros` 0 und 500: `cargo test -p contextra-store --locked --features fault-injection --test failed_commit_seq_gap_restart -- --ignored` (Crash als Verzeichniskopie vor `close()` simuliert, Standard-`RecoveryPolicy`).

**Kosten von Option B.** Während des Appends wartet jeder andere Commit auf `commit_mutex`. Die Wartezeit enthält die fsync-Dauer. Batches bilden sich nur im Linger-Fenster, nicht während des fsync. Nicht gemessen.
**Teständerung (AGENTS Regel 9).** `test_group_commit_leader_releases_commit_mutex_during_disk_io` heißt jetzt `..._holds_...`. Die Assertion ist **umgekehrt**: vorher `try_lock().is_ok()` (am HEAD in 3 von 3 Läufen rot, H-C), jetzt `try_lock().is_err()`, dazu die Prüfung, dass der Leader noch läuft. Spezifikation §6.7 sieht dieses Umschreiben für Option B vor.
**Nicht gebaut.** `CommitOrderGate`, `quiesce`, `forget_range`, `tests/loom_group_commit.rs`. Loom wurde für Option A daher nicht ausgeführt; über Loom ist nichts ausgesagt.

**Offen (braucht eigene Entscheidung, eigenes Ticket).** Wie wird der Folgebefund behoben? (a) Der Verifier erlaubt streng monotone Lücken. Die HMAC-Kette schützt weiterhin vor entfernten und umgeordneten Einträgen; ob sie jede Funktion der Dichteprüfung ersetzt, ist **nicht** untersucht. Das ändert eine Audit-Invariante und ihren Test. (b) Der Store erzeugt keine Lücken, etwa durch Seq-Vergabe erst beim Schließen des Batches. Das berührt SSI-Registrierung und Follower-Pfade. Beide ändern das WAL-Byteformat nicht; (a) ändert, welche WALs akzeptiert werden.
**Nachtrag WP-2B Stufe 1 (Basis-HEAD `1014edda5`, 01.12.2026):** Folgebefund über **Lösung (b)** behoben (`Wal::next_wal_seq`, verzögerte Sequenzvergabe unter `commit_mutex`, erst bei erfolgreichem Append fortgeschrieben; `failed_commit_seq_gap_restart` auf `WalFaults` migriert und 4/4 grün; `test_sequence_number_gap_rejected` unverändert aktiv). Stufe 2 (`CommitOrderGate` + Loom) folgt als eigenes Arbeitspaket.
**Rückweg zu Option A.** Nach Behebung beide `#[ignore]` entfernen; sind die Tests grün, gilt wieder die Empfehlung aus Spezifikation §6.7.

---

## 1b. Endgültige Entscheidungen Rev. 5 & Rev. 6 (`D-27` … `D-37`, MSA v3.2)

### D-27 Entfernung `contextra-durable-fs` & Konsolidierung in `contextra-sys` ◆ ✔ Code
`crates/contextra-durable-fs/` (3.174 LOC inkl. Tests, 0 Workspace-Abhängige) wird per `git rm -r` entfernt. Produktive OS-Primitiven (`DirLock` via `std::fs::File::try_lock` auf `.dirlock` **ohne** Unlink-on-Drop, `write_atomic` mit `.{ziel}.{pid}.{atomic_counter}.tmp`, `sync_dir` mit typisiertem `DirSyncUnavailable` auf Windows, `PlatformCaps`) liegen zentral in `contextra-sys`; `Vfs`/`StoreIo` bleiben die testbare Seam.

### D-28 Auflösung von `contextra-db` ◆ ✔ Code
`crates/contextra-db/` (740/863 Zeilen Tests in `lib.rs` plus tote Module `homeostat`, `pid_latency_controller`, `multistep`, `volatile_vault`) wird per `git rm -r` entfernt. `contextra` und `contextra-bench` binden direkt `contextra-engine`; erhaltenswerte Integrationstests wandern nach `crates/contextra/tests/`.

### D-29 Radikale Entschlackung `contextra-crypto` ◆ ✔ Code
**Status (Rev. 8):** **PRÄZISIERT durch `D-63`** — Argon2id kehrt als KDF für Passphrasen zurück.

Rund 4.350 LOC (~67 % von `src/`) ohne Produktionsaufrufer (`deletion_proof/`, `kv_shredding.rs`, `revocation_log.rs`, `audit_chain.rs`, `ed25519_proof.rs`, `aead.rs`, `dek.rs`, `secret.rs`, `erasure_root.rs`, `anti_tamper::Blake3Chain`, ungenutzte `wal_crypto`-Stubs, `argon2`-Pfad) werden entfernt. Es bleiben ausschließlich `KeyManager` (AES-256-GCM-SIV), `WalHmac` (nur für verschlüsselte `MFW3`-WALs) sowie die schlanken ~30-LOC-Helfer `hkdf_expand` und `ledger_mac` (auf Basis `hkdf`/`hmac`/`sha2`) für `StoreErasureKernel`. Damit entfallen `ed25519-dalek` / `curve25519-dalek` (**löst `RUSTSEC-2026-0620`**), `lru`, `argon2`, `regex`, `bincode`, `serde_json`, `blake3`, `parking_lot`, `ahash` sowie `default = ["legacy-erasure", "test-utils"]`.

### D-30 Entfernung ungenutzter `vault.rs` / `mlock.rs` / `volatile_vault.rs` ◆ ✔ Code
`crates/contextra-sys/src/{vault.rs, mlock.rs}` (603 LOC) und `crates/contextra-db/src/volatile_vault.rs` (592 LOC) haben 0 Produktionsaufrufer und werden ersatzlos gelöscht.

### D-31 Entfernung `LicenseGate` / `FeatureRing` & `WAL_V4_HEADER` (`MFW4`) ◆ ✔ Code
**Status (Rev. 10):** **PRÄZISIERT durch `D-81`** — neues Format ab `V3` ist `MFW5` (Klartext + verschlüsselt); `MFW4`/`MFW3`/`MFW2` bleiben Read-Only-Legacy.
`ports/src/license.rs`, `ports/src/plugin.rs`, `PerformanceProfile`, `CollectionProfile`/`DeploymentTier`, `AuthorizedRing` und `OpenFastGate` (`builder.rs:374-377`) werden entfernt. `DurabilityMode` hat exakt drei Varianten:
1. `Synced` (Default): unverschlüsselt `WAL_V4_HEADER = *b"MFW4"` (`len:u32le | crc32:u32le | seq_no:u64le | op_type:u8 | tx_id:u64le | ...`, spart 64 B/Eintrag, kein `Wal::last_hmac`/SHA-256) mit `fsync` je Batch; verschlüsselt weiterhin `MFW3` (AES-256-GCM-SIV + HMAC-SHA256). Replay liest `MFW2`, `MFW3`, `MFW4`.
2. `Buffered`: wie `Synced`, ohne `fsync` pro Commit (`flush()`/`close()` erzwingen `fsync`).
3. `MemoryOnly`: kein WAL-Handle, kein `prepare_batch`, reine MemTable-Ausführung.

### D-32 Umgang mit den 3 verwaisten Crates (`infer-ollama`, `infer-onnx`, `ingest`) ◆ ✔ Code
**Status (Rev. 8):** Ingest-Teil **SUPERSEDED durch `D-50`**; Inferenz-Teil **PRÄZISIERT durch `D-48`** (`contextra-infer-http`).

`crates/contextra-ingest/` (21.039 LOC, 12 fehlende schwere Parser-Deps) wird per `git rm -r` entfernt; in `contextra` lebt ein deterministischer UTF-8/Markdown/Code-Chunker ≤ 300 LOC ohne externe Parser-Deps. `crates/contextra-infer-ollama` (mit `futures-util` in `[workspace.dependencies]`) und `crates/contextra-infer-onnx` (`default = []`, `ort` mit `load-dynamic` statt `download-binaries` in Standard-CI) werden als optionale Ring-2-Adapter in Root-`Cargo.toml` (`members`) und `capabilities.toml` aufgenommen und per Feature `ollama`/`onnx` an `contextra-mcp` angebunden.

### D-33 Vollständiger Rückbau toter Index-/Rank-Module & Supply-Chain-Sanierung ◆ ✔ Code
Entfernt werden:
- `contextra-vector`: `quantize_rabitq.rs` (525 LOC) **und** `diskann/` (~4.200 LOC, unverdrahtet, No-op-Transaktionen `last_tx_id = 0`, $O(N \cdot P)$ Inserts, `E0308`-Buildbruch). Fokus zu 100 % auf `HnswIndex` + SQ8 + `mmap` + ACORN.
- `contextra-graph` (~4.900 LOC): `apprh/`, `session_dag.rs`, `tl_hfd/`, `consistency_enforcement.rs`, `edge_reinforcement*.rs`, `entity_extraction.rs`, `provider.rs`, `provenance.rs`, `hyperedge_suggest.rs`, `ppr_stream.rs`.
- `contextra-rank` (~2.275 LOC): `dibud/`, `explain.rs`, `metrics.rs`, `fusion/global.rs`, `calibration/{conformal,platt}.rs`, `drift.rs`, `local_types.rs`.
- Supply Chain: `LruCacheBackend` + `block-cache-v2` in `store/src/sstable/block_cache.rs` löschen (`SieveCacheBackend` einziger Standard → `lru` / `RUSTSEC-2026-0253` weg); `scc` aus `mcp` löschen und in `graph/src/hyperedge.rs` durch `BTreeMap` ersetzen (`RUSTSEC-2026-0205` weg); `sled` aus `benchmarks/contextra-bench/Cargo.toml` löschen (`fxhash` `RUSTSEC-2025-0057` & `instant` `RUSTSEC-2024-0384` weg); `bincode` (`RUSTSEC-2025-0141`) durch versionierte LE-Codecs (`CTM2`/`CTF2` in `text`, `CGE3`/`CGP3`/`CGH3` in `graph` als sauberer 0.1.0-Format-Cut mit einmaligem Sekundärindex-Rebuild aus LSM-JSON bei `FormatIncompatible`) ersetzen; `flatbuffers` löschen; `tokio`/`rustix`/`cpufeatures` aktualisieren → `deny.toml` hält `RUSTSEC-2025-0141` nur bis `R1.3` und hat ab `R1.3` **`advisories.ignore = []`**.

### D-34 Schlanker Löschketten-Kern bleibt; Compliance-/Scrub-Mantel und Alt-Purger entfallen (Erratum `E-34`) ◆ ✔ Code ✔ Lauf
- **Begründung & Evidenz (`HEAD 7e17f1b58`):** Store-Kernel (`store/src/erasure/`, 6.119 LOC) und Engine-Driver (`engine/src/erasure/`, 1.638 LOC) sind zu ~80–90 % umgesetzt, 26/26 Store-Erasure-Tests grün (`14/14` lib + `12/12` core inkl. Canary-Matrix), Hot-Path-Kosten bei Inaktivität ~1 ns (`1× AtomicBool::load(Acquire)`), Worker 0 Idle-CPU (`Notify`-getrieben).
- **Behalten:** `store/src/erasure/{mod,journal,gate,filter,pending,purge_lsm}.rs`, `engine/src/erasure/*` + `erasure_worker.rs`, `ports/src/{erasure,gate}.rs`, `types/src/erasure.rs` (entschlackt), `text/src/{erasure.rs, inverted/scanner.rs}`, `vector/src/compat/{erasure.rs, scanner.rs}`, `mcp/src/tools_erase.rs`, `testkit/src/{erasure_model,erasure_mocks,conformance/erasure_layer}.rs`, `tools/erasure_gates.py`.
- **Entfernt (~7.600 LOC prod + ~3.500 LOC Tests):** `crypto`-Compliance-Module (`deletion_proof/`, `ed25519_proof.rs` → löst `RUSTSEC-2026-0620`, `kv_shredding.rs`, `revocation_log.rs`, `audit_chain.rs`, `erasure_root.rs`), `contextra-durable-fs`, `sys/{vault,mlock}`, `volatile_vault`, `store/src/erasure/ledger.rs` + `ports/src/ledger.rs`, `FlushPurgeFence`, `store/src/scanner/`, `text/src/inverted/purge.rs`, `vector/src/compat/purge.rs`, `graph/src/purger.rs`, `ErasureProfile::Regulated`, `CheckpointTaintPolicy`, `LicenseGate`, Scheintest `test_tdel_3`.
- **Verbindliche Fertigstellungspunkte (`R0.3a`):**
  1. `KernelStoreScanner` auf `ResolvedScope` + echte Key-/WAL-Prüfung (`K-51`, behebt 60s-Timeout in `deletion_e2e::test_tdel_1`).
  2. `Journal::open` lazy / Reserve ≤ 64 KiB statt 8 MiB on Boot (`P2`).
  3. Dynamische `expected_layers` + Verdrahtung von `TextErasure`, `HnswErasure` (Leak-Fix + on-disk Compact-Save/Unlink) und schlankem `GraphErasure` im Collection-Lifecycle.
  4. `delete` bleibt Retire, `drop_collection` nutzt `drop_collection_with_erasure` (`D-06`), `compact()` bleibt expliziter GC, Garantiegrenze strikt nach `AGENTS.md` Regel 8 (externe Checkpoints unter `OutOfScopeExternalCopies`).

### D-35 Exakte Hot-Path-Algorithmen & Datenstrukturen ◆ ✔ Code ✔ Evidenz
- **`MemTable` (`S-01`):** Reines deterministisches 64-Bit-Hash-Sharding über den gesamten Key auf 16 Shards + 16-Wege-`BinaryHeap`-Merge für Range-/Prefix-Scans (`HASH_BAND_*` entfällt); der Merge zieht synchron gepufferte Batches (`MEMTABLE_SCAN_BATCH = 256`) und hält niemals `RwLockReadGuard`s über `.await`.
- **Store Lock-Ordnung (`R-5`):** Strikt aufsteigend `100 FLUSH_MUTEX → 150 ERASURE_KERNEL → 200 COMMIT_MUTEX → 250 PENDING_COMMIT_QUEUE (parking_lot) → 350 CATALOG_MUTEX → 400 STATE_RWLOCK → 450 WAL_PTR_RWLOCK → 500 WAL_TRUNCATE → 550 WAL_HMAC → 600 SSTABLES_RWLOCK → 700 MEMTABLE_SHARDS → 800 MANIFEST_MUTEX → 850 DOCUMENT_INTENT → 900 OBSERVER_REGISTRY → 950 BLOCK_CACHE → 960 ERASURE_GATE`.
- **`StorageEngine` (`S-05`):** `pub type KvPair = (Bytes, Bytes)` für alle Scan-/Batch-Methoden, lazy k-Way-Merge mit `limit`-Pushdown, `check_accumulator = true` auf allen ungeboundeten Scans und `ReadSet::record_prefix` in `scan_prefix_tracked`.
- **`contextra-text` (`R-02`):** In-RAM `RwLock<BTreeSet<DocId>>` für Tombstones (`0` LSM-Scans in `wand.rs`, explizites `__txt:{col}:tbs:` ohne `take_while`), `DeltaPostingBuffer` (Flush ab `4_096` Postings), SIEVE-Posting-Cache (`Default 64 MiB`), Transaktions-Staging-Buffer.
- **`contextra-graph` (`R-03`):** `CsrBase` + `GraphDelta` + `GraphWriterState` (außerhalb des Reader-Snapshots, Kompaktierung ab `max(4_096, base_edges / 8)`), Zero-Copy-`SnapshotGraphView` für PPR, 0 `.expect()` in `cow.rs`.
- **`contextra-engine` & `contextra-rank` (`§7.2`):** `PinGuard` vor Signalstart, RAM-`FilterIndex` (`RoaringBitmap`), `tokio::join!(vector, text)`, gewichtetes RRF (`k_rrf = 60.0, w_vec = 1.0, w_text = 0.65, w_graph = 0.35`), exakt 1× Hydration nach RRF, Snapshot-treues `supersedes` unter `seq`, `AutoExtractionState` direkt auf `Collection`.
- **`contextra-vector` & `contextra-simd` (`§7.3`):** Rein lesender HNSW-Suchpfad mit Scratch-Buffer, fusioniertes SIMD-`all_finite` in Distanz-Kernels (untrusted ≤ 1,2×), HNSW-RCU erst nach ≥ 8-Kern-Contention-Nachweis.

### D-36 CI, Fehlergröße (`<= 24 B`), Profile & Scanner ◆ ✔ Code ✔ Evidenz
- `ContextraError`: Compile-Time-Assert `size_of::<ContextraError>() <= 24` (`Box<str>` + geboxte Detail-Structs; `ContextraError::Erased` bleibt als 0-Byte-Unit-Variante für `StoreGate`/`D-06` erhalten; neue Varianten `Poisoned`, `DurabilityOutcomeUnknown`, `DirSyncUnavailable`).
- Profile: `[profile.release]` mit `lto = "thin"`, `[profile.bench]` mit `overflow-checks = false`, `[profile.release-dist]` mit `lto = "fat"`, `codegen-units = 1`, `panic = "abort"`; Test-Binaries per `autotests = false` auf ≤ 8 je Crate konsolidiert.
- `.github/workflows/ci.yml` prüft `fmt`, `clippy --all-targets -- -D warnings`, `test --workspace --locked` (inkl. `tests/arch`) und `deny`/`audit`.
- `tools/contextra_bench_all.py`: korrekte Ausblendung von Testdateien, `#[cfg(loom)]`, Kommentaren und String-Literalen.

### D-37 Einheitlicher Mandanten-Keyspace (`TenantId::DEFAULT = TenantId(1)`) ◆ ✔ Code
`TenantId::DEFAULT` ist `TenantId(1)` (`TenantId(0)` bleibt `TenantId::SYSTEM` gemäß `INV-TENANT-1`). `db.collection(name)` delegiert immer an `db.collection_for_tenant(name, TenantId::DEFAULT)`. Alle Schlüssel liegen einheitlich unter `t:{tenant_id}:...` über eine einzige Collection-Registry; bestehende ungescopete Legacy-Datenbanken werden beim Öffnen einmalig crash-sicher nach `t:1:` migriert. `McpServer` nutzt denselben `tenant_id` für alle Tools.

## 1c. Rev. 7 — Benchmark-getriebene Performance-Härtung (`D-38` … `D-45`, Erratum `E-43`)

**Evidenzbasis.** `evidence/bench-20261202T011303Z-b792f7f32/bench_results.csv` (248 Criterion-Benchmarks, Host Ryzen 5 3500U 4C/8T, ext4, `fsync` wirksam, Swap belegt aber ruhend) plus Code-Lesung am `HEAD ffd75a6b0`. Jede Entscheidung nennt Ursache (`Datei:Zeile`), Lösung auf Datenstruktur-/Signaturebene und ein messbares Gate. Absolute Zeiten gelten für den **Referenzhost R1** (obiger Host); auf anderen Hosts gelten ausschließlich die Verhältnis- und Skalierungsgates. Gates werden nur **verschärft**, nie gelockert (Regel 6).

### D-38 Messvalidität vor Optimierung ◆ ✔ Code ✔ Evidenz
- **Befund.** Mehrere Benchmarks messen nicht, was ihr Name verspricht: `LSM_Concurrent_Commits` ~88 % Open/Close-Fixanteil (`SETUP_DOMINIERT`); `checkpoint_creation_latency` lässt den Zustand über Iterationen wachsen (`crates/contextra-checkpoint/benches/checkpoint_bench.rs:143-165`, neue Namen `cp_{counter}` je Iteration) und meldet 7,8 ms (1 KB) bis 195 ms (100 KB); `restore_checkpoint` 2,3 µs ist für einen Restore physikalisch unplausibel; `types_bench` ist ein Stub; HNSW-Recall wird ausschließlich auf gleichverteilten 128-d-Zufallsvektoren mit unnormiertem `DotProduct` gemessen (`crates/contextra-vector/benches/hnsw_delete_search_bench.rs:29-36,105`), was keine Embedding-Verteilung abbildet; die Engine besitzt **keinen** Hybrid-Query-Latenz-Benchmark, obwohl P1 „p50 < 10 ms“ fordert.
- **Entscheidung.** Jeder Criterion-Benchmark misst genau die benannte Operation: Setup/Teardown via `iter_batched(…, BatchSize::SmallInput|PerIteration)`, Zustandsgröße konstant (Ring-Namen `cp_{counter % 64}` bzw. frischer Zustand), `throughput` gesetzt. Recall-Gates laufen auf **(a)** geclusterten, L2-normierten Gauß-Mischungen (`n=10_000`/`100_000`, `dim=128`/`384`, 64 Cluster, `Cosine`) und **(b)** dem realen Repo-Korpus mit echten Embeddings; gleichverteilte Zufallsvektoren bleiben Diagnose, nie Gate. Neue Pflicht-Benches: `engine/benches/hybrid_query_bench.rs`, `mvcc` `ssi_validation_by_history_len`, `store` `bloom_probe`, `vector` `hnsw_search_concurrent`.
- **Gate.** `tools/contextra_bench_all.py` markiert `SETUP_DOMINIERT` und Einzelläufe als `INVALID ⇒ FAIL`; 0 `INVALID` in `R4.1`.

### D-39 Fusionskern über `DocId` statt `String`, Top-k statt Vollsortierung (`contextra-rank`) ◆ ✔ Code ✔ Evidenz
- **Befund.** `rrf_fuse` (`crates/contextra-rank/src/fusion/rrf.rs:41-107`) alloziert pro Dokument mehrere `String`s (`to_string()` je Liste), nutzt drei `AHashMap`s und je Dokument einen `Vec<usize>` und sortiert **alle** fusionierten Dokumente: 2×100 Docs = **50,9 µs**, 2×10k = **11,46 ms**, 8×10k = **22,6 ms** (≈ 1,1 µs je Dokument-Rang).
- **Entscheidung.** Neuer allokationsarmer Kern `fuse_weighted(signals: &[SignalRanks<'_>], cfg: &RrfConfig, top_k: usize, out: &mut Vec<Fused>)` mit `SignalRanks { kind: SignalKind, ids: &[DocId] }` (Rang = Index + 1, Eingaben bereits rangsortiert) und `Fused { doc: DocId, score: f32, ranks: [u32; 3] }`: (1) alle `(doc, signal, rank)`-Tripel in einen wiederverwendeten `Vec` schreiben, (2) `sort_unstable_by_key(doc)`, (3) linearer Merge mit `f64`-Summe in **fester Signalreihenfolge** `Vector → Text → Graph` (bitgenau deterministisch ohne Hash-Iteration, erfüllt `R-3`), (4) `select_nth_unstable_by` auf `top_k`, danach nur die `top_k` sortieren (Tie-Break `score desc, doc asc`). `rrf_fuse(&[Vec<ScoredItem>], k)` bleibt als dünner Adapter (String-Interning auf `u32` je Aufruf) für Altaufrufer. `contextra-engine` ruft ausschließlich den `DocId`-Kern. Defaults unverändert (`k_rrf = 60`, `1.0/0.65/0.35`).
- **Gate (R1).** `rrf_fuse_docid` 2×100 ≤ **3 µs**, 2×10k ≤ **600 µs**, 8×10k ≤ **3 ms**; 0 Heap-Allokation im Steady State (Puffer wiederverwendet, `dhat`-Test); Property-Test: Ergebnis unabhängig von Listen-Permutation und identisch zum Referenzmodell.

### D-40 SSI-Validierung unabhängig von der Commit-Historie (`contextra-mvcc`) ◆ ✔ Code ✔ Evidenz
**Status (Rev. 10):** Ab `V3` **SUPERSEDED durch `D-83`** (SSI entfällt zugunsten von Dokument-Manifest-FCW).
- **Befund.** `validate_point_reads` iteriert pro gelesenem Key über **alle** `seq_index`-Buckets (`crates/contextra-mvcc/src/ssi.rs:912`) und ruft pro Key `SequenceLog::changes_since` auf, das das **gesamte** Log linear durchläuft und einen `Vec` alloziert (`ssi.rs:947`, `seq_log.rs:463-483`); `validate_range_reads` scannt pro Präfix alle `committed_writes.keys` einer `AHashMap` (`ssi.rs:982`); jede Validierung alloziert und sortiert die Read-Einträge (`ssi.rs:1044`) und lädt `pruned_through` mit `SeqCst` (`ssi.rs:1041`). Messung: 10 → 100 → 1000 Reads = 0,45 → 6,6 → **97 µs** (superlinear); in Produktion skaliert die Kosten zusätzlich mit der Log-Länge, d. h. Commit-Latenz wächst mit der Datenbankgröße.
- **Entscheidung.** Präzisiert `mvcc` `WP-03`/`WP-04` verbindlich: `CommittedWrites.exact: BTreeMap<Box<[u8]>, u64>` (geordnet ⇒ Präfixprüfung per `range(prefix..)`+`take_while(starts_with)`, `O(log K + m)`), Coarsened-Präfixe in eigener `BTreeMap<u64, Vec<Box<[u8]>>>` und nur über `range(snapshot_seq + 1..)` geprüft; die optionale `SequenceLog`-Kopplung des Validators (`SequenceLogSsiValidator::with_sequence_log`, `ssi.rs:613`) hat **0 Produktionsaufrufer** (einziger Nutzer: `crates/contextra-mvcc/tests/isolation_tests.rs:638`; Store und Engine konstruieren ohne Log) und wird entfernt — der Test wandert auf `record_commit_keys_with_seq`; `SequenceLog::changes_since` erhält unabhängig davon einen `partition_point`-Index (`O(log N + Treffer)`, `M-10`); `ReadSet.keys`/`prefixes` werden `BTreeMap` (bereits sortiert, keine Per-Validierung-Sortierung); `pruned_through` mit `Acquire`/`Release`.
- **Gate (R1).** `validate_disjoint/1000` ≤ **30 µs**; neuer Bench `ssi_validation_by_history_len` (16 Reads gegen 1k/100k/1M historische Commits): Verhältnis 1M/1k ≤ **2,0×** und absolut ≤ **4 µs**; Oracle-Proptest (`WP-04`) 0 False Negatives.

### D-41 Ein Hot-Path-Hash: XXH3 für MemTable-Sharding und Bloom-Filter; BLAKE3 nur für Integrität (`contextra-store`) ◆ ✔ Code ✔ Evidenz
- **Befund.** Bloom-Filter hashen jeden Probe/Insert mit kryptographischem BLAKE3 (`crates/contextra-store/src/sstable/bloom.rs:90-91`); der MemTable-Bench vergleicht bereits eine BLAKE3-Sharding-Variante (`new_full_key_blake3_sharding` 2,15 ms vs. Alt 11,97 ms); `docs/SPEC.md` §6.1 lässt „FNV-1a / fester `ahash`-Seed“ offen. FNV-1a ist byteweise seriell (~1 ns/Byte), `ahash` ist nicht plattform-/versionsstabil und damit für persistente Bloom-Bits unzulässig.
- **Entscheidung.** Workspace-Dependency `twox-hash = { version = "2", default-features = false, features = ["xxhash3_64", "xxhash3_128"] }` (MIT, kein `unsafe`-Bedarf im Store). **MemTable:** `shard = (xxh3_64(key) as usize) & (SHARD_COUNT - 1)` (seed `0`, reine RAM-Struktur). **Bloom:** neues SSTable-Format **V5** = V4 + Footer-Byte `bloom_hash_id` (`0` = BLAKE3-Legacy, `1` = XXH3-128 mit Kirsch-Mitzenmacher `h1 = lo64, h2 = hi64 | 1`); Reader liest V3/V4/V5, Writer schreibt V5; Compaction migriert schleichend. BLAKE3 bleibt ausschließlich Vollintegrität (`R-8`). Regel 3: Golden-Fixtures V4+V5, Abwärtskompatibilitätstest, Crash-Test für den neuen Writer.
- **Gate (R1).** `bloom_probe` ≤ **15 ns** (24-B-Key); `MemTable Concurrent Puts` ≤ **1,8 ms**; Shard-Verteilung `max/avg ≤ 1,25` für `t:1:doc:*`.

### D-42 Store-Lesepfad ohne Thread-Hop: `SealedMap` für versiegelte SSTables + `multi_get_at` (`contextra-store`, `contextra-sys`, `contextra-ports`) ◆ ✔ Code ✔ Evidenz
- **Befund.** Jeder nicht gecachte Blockzugriff geht über `tokio::task::spawn_blocking` + `Vec`-Kopie (`crates/contextra-store/src/sstable/reader.rs:789-799`, `get_block` `:881-896`): `point_lookup_without_cache` **9,4 µs** vs. `with_cache` 0,74 µs; `competitive_kv` Random-Read 100k **1,50×** `redb`; `range_scan` **3,83×** `redb`. Hydration lädt Top-k-Dokumente in k getrennten Async-Aufrufen.
- **Entscheidung.** (1) Versiegelte (nach `rename`+`fsync` unveränderliche) SSTables werden über `contextra_sys::SealedFile::new_verified` + `SealedMap` (`crates/contextra-sys/src/mmap.rs:48-100`) read-only gemappt; `madvise(MADV_RANDOM)` für Punktzugriffe, `MADV_SEQUENTIAL` für Scan-/Compaction-Streams (neue sichere Fassade `SealedMap::advise(Advice)` in `contextra-sys`); Blöcke werden als `Bytes::from_owner(MapSlice)` zero-copy ausgegeben, nur verschlüsselte/komprimierte Blöcke werden dekodiert. Kein `spawn_blocking` im Lesepfad versiegelter Dateien. Test-VFS (`CrashVfs`/`FaultVfs`) behalten den `VfsFile::read_at`-Pfad (synchron, ohne Thread-Hop); Schreibpfade bleiben unverändert über `Vfs`. (2) Erasure-Vertrag: `BlockCache::evict_file` + Drop aller Reader-`Arc`s **vor** `unlink`; die Garantie „aus aktiven Contextra-Dateien entfernt“ (Regel 8) bleibt unberührt. (3) Port: `StorageEngine::multi_get_at(&'a [&'a [u8]], seq) -> BoxFuture<'a, Result<Vec<Option<Bytes>>>>` (Keys sortiert, ein MemTable-Pass, ein Pass je SSTable), Default-Implementierung delegiert an `get_at_seq` (additiv, kein Bruch).
- **Gate (R1).** `point_lookup_without_cache` ≤ **2 µs**; `random_read` ≤ **0,8×** `redb`, `competitive_kv` Random-Read 100k ≤ **1,0×**, `range_scan` ≤ **1,2×**, `mixed_workload` ≤ **1,3×**, `sequential_write` 1M ≤ **1,0×**; `lsm_open_close` ≤ **5 ms** (heute 50,5 ms; lazy Journal, paralleles SST-Öffnen); `sstable_build/streaming_build` ≥ **200 MiB/s** ohne `fsync`-Anteil (Build und `fsync` getrennt messen).

### D-43 HNSW-Suchpfad strikt lesend, repräsentative Recall-Gates (`contextra-vector`) ◆ ✔ Code ✔ Evidenz
- **Befund.** (a) Jede Suche nimmt auf Layer 0 einen **Write-Lock** auf den `TraversalTracker` und übergibt einen pro Query allozierten `Vec<u64>` (`crates/contextra-vector/src/hnsw/core_search.rs:84,121,173-176`), Default aktiv (`partial_rebuild.rs:54` `traversal_window: 1000`) — serialisiert parallele Leser. (b) `visited` ist ein pro Query neu allozierter `HashSet` (`core_search.rs:79`). (c) SQ8-Suche ohne exaktes Rescoring. (d) Gefilterte Suche wird bei **kleiner** Selektivität langsamer (1 % = 809 µs vs. 50 % = 450 µs). (e) Basis-Recall auf Zufallsdaten nur **0,604** (0 % gelöscht) bei `ef_search = 64`; das bisherige Gate `partial_rebuild 50 % ≥ 0,514` ist kein Qualitätsmaßstab.
- **Entscheidung.** (1) Telemetrie raus aus dem Hot Path: Tracker erhält nur jede 32. Query (`query_counter.fetch_add(1, Relaxed) & 31 == 0`) über `try_write()` (bei Konkurrenz verwerfen, nie blockieren) mit thread-lokalem, wiederverwendetem Puffer. (2) `VisitedSet` = generationsgestempeltes `Vec<u32>` (Epoch-Zähler, `O(1)`-Reset) im thread-lokalen `SearchScratch` zusammen mit Kandidaten-/Ergebnis-Heaps (0 Allokation im Steady State). (3) Bei `quantize = true` exaktes f32-Rescoring der Top-`max(2·k, ef)` vor Rückgabe. (4) Gefilterte Suche: ist `|allowed| ≤ max(4_096, 2·ef·m)`, wird exakt-flach über die erlaubten IDs gescannt (SIMD, kein Graph-Traversal); sonst ACORN. (5) `ef_search` effektiv `max(ef_search, 2·k)`. (6) Ersetzt das `0,514`-Gate durch repräsentative Gates nach `D-38`.
- **Gate (R1).** Geclustert-normiert `10k×128`, `ef=64`: Recall@10 ≥ **0,95**; nach 50 % Löschung + `partial_rebuild`: ≥ **0,93** und ≥ Recall ohne Rebuild; `search_k10` (100k×384) p50 ≤ **150 µs**; `hnsw_search_concurrent` 8 Threads ≥ **5,5×** Durchsatz von 1 Thread (Lese-Skalierung ohne Lock-Serialisierung); `FilteredSearch` 1 % ≤ **150 µs**; Allokationen je Suche im Steady State = 0 (`dhat`).

### D-44 Engine-Latenzbudget und Kandidatenpools (`contextra-engine`, `contextra`, `contextra-mcp`) ◆ ✔ Code
- **Befund.** Hybrid-Signale laufen sequenziell (`crates/contextra-engine/src/collection/search/hybrid/query.rs:143,158,171`), jede Query ruft `self.len().await` (`query.rs:103`) und filtert Metadaten **vor** RRF auf bereits hydrierten Treffern (`query.rs:105-124`, `K-004`); es existiert kein Latenz-Benchmark.
- **Entscheidung.** Ergänzt `engine` `WP-13`: Kandidatenpool je Signal `pool = max(4·k, 50)` (bei Cross-Encoder `max(rerank_k, 4·k)`), Dokumentanzahl als `AtomicU64` auf `Collection` (`O(1)`), Signale `tokio::join!` auf demselben gepinnten `seq`, Fusion über `D-39`, Hydration genau 1× via `multi_get_at` (`D-42`). Latenzbudget (R1, 100k Docs, 384 d, exkl. Embedding): Vektor ≤ 0,4 ms, BM25 ≤ 1,0 ms, Fusion ≤ 0,05 ms, Hydration (k=10) ≤ 0,3 ms.
- **Gate (R1).** `hybrid_query_bench`: p50 ≤ **2 ms**, p99 ≤ **8 ms**, ≤ **256 KiB** Heap-Allokation je Query; MCP-Overhead (`contextra_search` Stdio-Roundtrip ohne Embedding) ≤ **0,5 ms** zusätzlich; Qualitätsgate unverändert (Hybrid ≥ bester Einzel-Retriever).

### D-45 Absolute Skalierungsziele für Graph-Mutation, Text-Abfrage und Checkpoint (`contextra-graph`, `contextra-text`, `contextra-checkpoint`) ◆ ✔ Code ✔ Evidenz
- **Befund.** Graph: `binary_edge_insert` 20k/60k = 3,9 µs/Kante, `hyperedge_2ary_insert` 5k/15k = **515 µs/Kante** (Deep-Clone, `crates/contextra-graph/src/csr/inner/mod.rs:170-175`); Text: kein BM25-Abfrage-Latenzbench über Korpusgröße; Checkpoint: siehe `D-38`.
- **Entscheidung.** Verhältnisgates aus `docs/SPEC.md` §8.3 bleiben und werden um absolute Amortisationsziele ergänzt; Hyperedge-Index über `BTreeMap<EntityId, SmallVec<[HyperEdgeId; 4]>>` (`O(arity · log n)` je Insert) im `GraphDelta`.
- **Status (Rev. 8):** Graph-Gates gelten nur für das Einschalten des Features `graph` (`D-58`).
- **Gate (R1).** Graph: `binary_edge_insert` ≤ **1,5 µs/Kante** amortisiert (20k/60k), `hyperedge_2ary_insert` ≤ **5 µs/Kante** (5k/15k); Text: `bm25_query_3terms` p50 ≤ **1 ms** bei 100k Docs (WAND, warmer Cache), `analyzer_pipeline_short_de` ≤ **2,5 µs**; Checkpoint: `create_checkpoint` (In-Memory-Storage, konstanter Zustand) 1 KB ≤ **100 µs**, 100 KB ≤ **1,5 ms**; `restore_checkpoint` misst einen echten Restore inkl. Index-Rebuild-Vertrag (`S-07`) und wird als Durchsatz (Docs/s) berichtet.

## 1d. Rev. 8 — Produktzuschnitt, Durchstich und Ressourcenökonomie (`D-46` … `D-64`, Erratum `E-46`)

**Evidenzbasis.** Code-Lesung am HEAD `b739c6ab0`; Build und Start von `contextra-mcp-server` (alle Provider-Werte Exit 1); `evidence/bench-20261202T011303Z-b792f7f32/bench_results.csv`; `target/criterion/{MemTable Concurrent Puts, journal_append}`; `evidence/2026-12-01-*`; `benchmarks/results/local_llm_contextra_bench.md`; gezielte Lektüre von `docs/concepts/*` (Mnemos, EngramDB, Lethe, Erasure-Native Core, SPEC(20), Acta, Plattform-Spezifikation) und des Archivstands vom 10.11.2026 (Commit `b0ec208dc`, damals `crates/archive/`; nicht gebaut). Es lief **keine** Testsuite und **kein** Benchmark für Rev. 8. Herkunft einer übernommenen Idee steht in Klammern.

### D-46 Produktumfang: Kern plus optionaler Ring (Modell B) ◆
- **Befund.** MSA v3.2 §1 definierte „Soloentwickler-Fokus“; der Auftrag lautet Wissensschicht für europäische Unternehmen. Der Stand vom 10.11. (39 Crates) war mit einer Person nicht verifizierbar; der Stand am HEAD (20 Crates) liefert keinen Ingest und startet nicht.
- **Entscheidung.** Zielgruppe: Unternehmen mit eigenem IT-Team, Referenzgerät Büro-Rechner (4 Kerne, 8 GB, SSD). Kern = heutige Crates ohne `contextra-db`; Ring = `contextra-ingest`, `contextra-infer-http`, `contextra-infer-onnx`, `contextra-cli`; nach 1.0 `contextra-py`, `privacy-lite`. Nicht-Ziele: Agenten-Framework, eigene Inferenz, Bandit-Routing, Git-Versionierung, Krypto-Shredding je Löscheinheit, signierte Löschbeweise, Netzwerk-Listener im MCP, Rechtsdokument-Generatoren.
- **Gate.** Aufnahmekriterien `docs/SPEC.md` §3.3 für jedes neue Crate.

### D-47 Reihenfolge: Durchstich vor Optimierung ◆
- **Befund.** Der Plan R0–R4 setzte die Inferenz-Anbindung (`R3.1`) ans Ende; mehrere Gates waren nachweislich blind (`M-01`, `M-03`, K-020, K-021).
- **Entscheidung.** Phasen F0 (Durchstich) → F1 (Korrektheit) → F2 (Nutzen) → F3 (Leistung) → F4 (Freigabe); Inhalte aus R0–R4 bleiben als Arbeitspakete erhalten (`docs/SPEC.md` §11). Jede Phase endet an Produkt-Abnahmetests gegen das Release-Binary ohne Testfeatures (R-11) und mit Rot-Probe je Gate (R-12).
- **Gate.** `E2E-0`…`E2E-3` (`docs/SPEC.md` §10.4).

### D-48 Inferenz-Anbindung, Fingerprint, degradierter Betrieb, ein Binary ◆ ✔ Lauf
- **Befund.** `create_embedding_provider` (`crates/contextra-mcp/src/config.rs`) kennt nur `mock` unter `test`/`test-utils`; der Server bricht mit jedem Provider-Wert ab. `contextra-infer-ollama`/`-onnx` sind keine Workspace-Member. Der Archivstand hatte die Features `ollama`/`onnx` bereits verdrahtet (`crates/archive/contextra-mcp/src/config.rs:22-26`).
- **Entscheidung.** (1) `contextra-infer-ollama` wird zu `contextra-infer-http` mit Dialekten `ollama` und `openai` (llama.cpp, vLLM, LM Studio, LocalAI) (Acta §11.1). (2) Neues Crate `contextra-cli`, Binary `contextra` mit Unterbefehlen; `contextra-mcp` wird reine Bibliothek. (3) Fingerprint `{provider, model, dim, normalize, model_digest?}` je Collection; Abweichung ⇒ `ModelMismatch`; Wechsel nur über `reembed` (Acta §11.4). (4) Ohne oder bei ausgefallenem Embedder: Start trotzdem, BM25-only mit `degraded: ["vector"]`, neue Chunks `embedding: pending`, Nachholen beim nächsten Start mit Provider (Acta §11.5).
- **Gate.** `E2E-2`; Test: Fingerprint-Abweichung ⇒ `ModelMismatch`, nichts geschrieben.

### D-49 Dokumentmodell mit atomaren Chunks ◆ ✔ Code
- **Befund.** `contextra_insert` speichert lange Texte als `{id}:chunk:{i}` (`crates/contextra-mcp/src/server_tools.rs`, jeder Chunk ein eigener `insert`); `contextra_delete` ruft `col.delete(id)` (`tools_crud.rs`), `Collection::delete_op` löscht genau einen Schlüssel; `source_id` wird nirgends ausgewertet. Gelöschte Dokumente bleiben damit auffindbar; ein Abbruch hinterlässt halbe Dokumente; ein kürzeres Update hinterlässt alte Chunks.
- **Entscheidung.** Dokument-Manifest `t:{tenant}:c:{col}:dm:{doc_key}` mit `content_hash`, Chunk-Liste, Quelle, ACL-Labels, Fingerprint, `version`; Einfügen, Ersetzen, Löschen je eine Transaktion; `upsert` mit gleichem `content_hash` ist No-op (Mnemos §6.9, Acta §9.1 Idempotenz); stabile Chunk-IDs `xxh3_64(tenant ‖ col ‖ doc_key ‖ chunk_index)` mit Kollisionsprüfung; einmalige Migration des Alt-Schemas über `source_id`.
- **Gate.** `E2E-1`; Crash-Test je Absturzpunkt der Dokument-Transaktion; Migrationsfixture (Regel 3).
- **Rev. 9:** Chunk-Identität `xxh3_64(…)` mit Kollisionsprüfung **ersetzt durch `D-68`** (dichter `ChunkSlot`, externe Identität `(doc_key, chunk_index)`); Transaktion = ein Batch-Commit nach `D-67`. Manifest, Idempotenz und Migration bleiben.

### D-50 `contextra-ingest` kehrt zurück (ersetzt `D-32`, Ingest-Teil) ◆
- **Befund.** Ohne Format-Import ist das Produkt für Unternehmen nicht einsetzbar. Das Archiv enthält eine durchdachte Ingest-Schicht (`limits.rs` mit `IngestLimits`, `safe/{archive,opc,xml}.rs`, `formats/*`, strukturbewusstes Chunking); die spätere Fassung kompilierte laut MSA v3.2 §3.2 nicht (fehlende Parser-Abhängigkeiten).
- **Entscheidung.** Neues `contextra-ingest` (Ring 2, Klasse A, nur `types`), modulweise aus dem Archiv übernommen, ein Feature je Format in der Reihenfolge `text` → `pdf` → `docx` → `email` → `xlsx` → `pptx` → `odf`; kein OCR, keine OLE-Altformate in 1.0. Fremde Binärformate laufen im Unterprozess `contextra ingest-worker` mit Grenzen (Acta §9.1); PII-Markierung mit Prüfziffern als Feature `pii` (Archiv `contextra-privacy`, nur Erkennung); Prompt-Injection-Markierung über den vorhandenen Guard; Fehlerliste mit Wiederholung statt Abbruch (Archiv `contextra-agent::dlq`, nur das Muster). Chunker v1: 300/450/60 Wörter, Überlappung nur bei Fließtext, `heading_path`, `section_id`, `page` (Acta §9.1.1).
- **Gate.** Fuzz-Target je Parser baut in CI; Golden-Tests Chunker; Ingest ohne Embedding ≥ 2000 Chunks/s (Markdown), ≥ 200 Seiten/s (PDF-Text) auf R1; Worker-Kill-Test.

### D-51 Embedding-Ökonomie ◆ ✔ Evidenz
- **Befund.** Embedding dominiert die Ingest-Zeit (R1: `nomic-embed-text` 20,9 Dok/s, `qwen3-embedding:0.6b` 7,1 Dok/s); der MCP-Pfad bettet je Chunk einzeln ein; ein `fsync` kostet auf R1 ~5,8 ms (`journal_append/append_always_sync`), ein Commit je Chunk deckelt den Durchsatz bei ~170 Chunks/s.
- **Entscheidung.** `embed_batch` (Default 32); Ableitungs-Cache über `blake3(Chunk-Text ‖ heading_path) ‖ fingerprint` — unveränderte Chunks werden nie neu eingebettet (Mnemos §9.1 Derivation Cache); exakte Dubletten teilen einen Vektor (Alias); SIEVE-Query-Embedding-Cache (256); Bulk-Commits bis 64 Dokumente oder 4 MiB; wiederaufnehmbarer Fortschritt je Datei (`path`, `mtime`, `size`, `content_hash`).
- **Gate.** Re-Ingest eines unveränderten Ordners: 0 Embedding-Aufrufe, ≥ 10× schneller als der Erst-Ingest; `E2E-3`.

### D-52 Kontext-Packer `recall` unter Token-Budget ◆
- **Befund.** Auf schwacher Hardware dominiert der Prefill des LLM die Antwortzeit; Top-k fester Chunks verschwendet Token durch Dubletten und abgeschnittene Zusammenhänge.
- **Entscheidung.** `recall(query, budget_tokens)`: Hybrid-Kandidaten (k = 50) → MMR (λ = 0,7) und höchstens 3 Chunks je Dokument → Nachbar-Chunks derselben `section_id` zusammenführen → gierige Auswahl nach `score / token_cost` mit 3 % Marge und Kürzung auf das dichteste Satzfenster statt Verwerfen → Ordnung `StableFirst` (byte-gleiche Präfixe für den Prefix-Cache des Inferenz-Servers) oder `EdgesFirst` (gegen „Lost in the Middle“) → kompaktes Rendering mit kurzen Handles und Belegliste (Mnemos §8.3–8.5, EngramDB §4.2 Schritte 6–7, Acta §9.4 Kontextaufbau). Port `TokenCounter`, Default-Schätzer `ceil(chars / 3,6)`.
- **Nicht in 1.0.** Zoom-Stufen mit LLM-Zusammenfassungen, Citation-Token mit MAC, Evidenz-/Enthaltungssignal (siehe `D-61`).
- **Gate.** Packer ≤ 0,5 ms zusätzlich zur Hybrid-Query; Property-Tests: Budget nie überschritten, deterministische Ausgabe, kein Satzbruch; Eval: gleiche oder bessere Antwortqualität bei ≤ 70 % der Token von Top-k.

### D-53 Vektorindex adaptiv: Flat bis 20 000, HNSW darüber ◆
- **Befund.** Typische Unternehmens-Collections sind klein; HNSW kostet Bauzeit (R1: 3,74 ms je 100 Inserts), RAM und Recall (< 1,0). Gefilterte Suche wird bei kleiner Selektivität langsamer (1 % = 809 µs).
- **Entscheidung.** Unter `flat_threshold = 20 000` exakter SIMD-Scan über SQ8 mit f32-Rescoring, kein Graph (Acta §9.3); Übergang per Hintergrundaufbau, Rückfall bei `compact()` unter 50 %. Gefilterte Ausführung A (exakt über erlaubte Menge) / B (ACORN) / C (Overfetch bei σ ≥ 0,5) mit Laufzeit-Fallback B → A (EngramDB §2.9).
- **Gate.** Flat-Scan 20k×384 p50 ≤ 1 ms; gefilterte Suche 1 % ≤ 150 µs; Kaltstart ≤ 1 s bei 100k Chunks.
- **Rev. 9:** Präzisiert durch `D-70`. Der Flat-Scan ist zusätzlich Grundpfad für den noch nicht vom HNSW abgedeckten Tail; der HNSW ist ein im Hintergrund nachgeführter Beschleuniger. Am HEAD existiert kein Flat-Pfad (`A-16`).

### D-54 Zugriffsfilter über ACL-Labels ◆
- **Befund.** Weder Engine noch MCP kennen Zugriffsrechte; für Unternehmen ist das ein Ausschlusskriterium.
- **Entscheidung.** `acl_labels` je Dokument (≤ 32), `Principal { labels }` je Anfrage, Bitmap je Label, Filter vor dem Ranking und erneut bei der Hydration (Acta §9.4, EngramDB §2.7). Dokumentierte Grenze: BM25-Statistik ist je Collection global; strikte Trennung über Collections/Tenants. Der Stdio-Server authentifiziert nicht; er setzt den Principal aus der Startkonfiguration.
- **Gate.** Property-Test: kein Treffer, Packer-Block oder `get` ohne passendes Label.

### D-55 Ressourcenbudget und Admission Control ◆
- **Befund.** Caches und MemTables haben getrennte Grenzen ohne Gesamtbuchführung; unter Last droht OOM statt Gegendruck; Compaction konkurriert ungebremst mit Queries.
- **Entscheidung.** `ResourceBudget { max_memory_bytes }` (Default 25 % RAM, ≥ 256 MiB) mit festen Anteilen und lock-freier Buchführung (`AtomicU64`); Schreibseite wartet bis `write_deadline`, dann `Overloaded { retry_after_ms }`; Query-Semaphor; begrenzte Embedding-Warteschlange; Compaction-Drossel 64 MiB/s in Schritten ≤ 1 MiB; ENOSPC ⇒ `ReadOnlyDegraded` mit weiter laufenden Reads und `erase` (Lethe §4.1 Nr. 8, §4.10, §4.11; Archiv `contextra-agent::budget` als Muster der CAS-Buchführung). Ein adaptiver PID-/Homeostat-Regler wird **nicht** eingeführt: statische Grenzen sind deterministisch testbar.
- **Gate.** RSS 100k × 384 d ≤ 512 MiB ohne Modell; Query-p99 unter Compaction ≤ 2× Leerlauf; ENOSPC-Test.

### D-56 WAL-Gap-Regel: Torn Tail vs. Korruption ◆
**Status (Rev. 10):** **PRÄZISIERT durch `D-81`** (3-Wege-Tail-Klassifikation `Torn`/`Ambiguous`/`Corrupt` über `RecoveryPolicy`, Gapless-Invariante `I-WAL-1`).
- **Befund.** Das WAL kürzt einen ungültigen Rest beim Öffnen (`PA-05`); ob ein ungültiger Frame mitten im Log von einem Torn Tail unterschieden wird, ist nicht spezifiziert.
- **Entscheidung.** Erster ungültiger Frame an Offset *o*: folgt danach ein gültiger Frame mit lückenlos anschließender `seq_no`, ist es Korruption (fail-stop, `WalCorruption { segment, offset }`, keine Kürzung); sonst Torn Tail (abschneiden). Batches werden strikt seriell geschrieben und gesynct (Lethe §4.9).
- **Gate.** Fault-Tests „Bitflip mitten im Segment“ (fail-stop) und „abgeschnittenes Ende“ (Kürzung, kein Datenverlust bestätigter Commits).

### D-57 Plattformen Tier 1, Dateisystem-Klassen, CI-Matrix (präzisiert `D-10`) ◆
**Status (Rev. 10):** **PRÄZISIERT durch `D-84`** (`sync_dir` liefert `Result<DirSyncStatus>` statt Self-Poisoning auf Windows).
- **Befund.** CI läuft nur auf `ubuntu-latest`; Windows war „Tier 2“; Netz- und Cloud-Sync-Ordner (OneDrive) sind in Unternehmen der Normalfall für Nutzerordner und zerstören Sperr- und Sync-Annahmen; Windows kann gemappte Dateien nicht löschen, `D-42` mappt aber SSTables.
- **Entscheidung.** Tier 1: Linux, macOS, Windows 10 22H2+/11 (Plattform-Spezifikation PLAT-1). `FsClass` in `contextra-sys`; Netzlaufwerke, FUSE, Cloud-Sync, exFAT/FAT ⇒ `UnsupportedFilesystem`. Windows-Rename über `MoveFileExW(… | MOVEFILE_WRITE_THROUGH)`, `sync_dir` bleibt `DirSyncUnavailable`, Health `dir_sync: Unproven` (PLAT-2/3). Gemappte Dateien werden erst nach Drop des letzten Halters gelöscht; mit lebender Map gilt eine Datei als `Pending` (PLAT-5). Die Bibliothek errät keine Pfade (PLAT-7).
- **Gate.** CI-Matrix drei OS je PR; `E2E-0` auf drei OS; Test „Löschen unter lebender Map“ auf Windows.

### D-58 Graph hinter Feature, Default aus ◆ ✔ Evidenz
- **Befund.** `contextra-graph` ist mit ~17k Zeilen eines der größten Crates, hat P0-Defekte (Deep-Clone, 515 µs je Hyperedge-Kante, TSan-Timeout) und keinen belegten Retrieval-Gewinn.
- **Entscheidung.** Feature `graph`, Default aus in `contextra` und `contextra-cli`. `R-03` und die Graph-Gates aus `D-45` sind Voraussetzung nur fürs Einschalten. Einschaltkriterium: +0,02 nDCG@10 auf der Eval-Suite. `SUPERSEDES`-Links bleiben als Dokument-Metadaten unabhängig vom Feature.
- **Gate.** Build und Tests mit und ohne Feature.

### D-59 Eval-Suite als Freigabekriterium, RRF-Kalibrierung ◆ ✔ Evidenz
- **Befund.** Hybrid-RRF lag im lokalen Bericht bei Recall@1 unter reinem HNSW (81,2 % vs. 87,5 %; 87,5 % vs. 100 %), auf einer Stichprobe von 16 Anfragen.
- **Entscheidung.** `contextra eval` (Recall@k, MRR, nDCG@10, p50/p95/p99) mit Goldsets: deutscher Unternehmenskorpus ≥ 200 Fragen (≥ 20 % unbeantwortbar), Repo-Korpus ≥ 60 Fragen. RRF-Gewichte je Collection kalibrierbar (`--calibrate`). Freigabe-Grenzen gegen das letzte Release: Recall@10 −0,02, nDCG@10 −0,02, p95 +20 % (Acta §9.7).
- **Gate.** Hybrid ≥ bester Einzel-Retriever auf beiden Goldsets.

### D-60 Store: Feature-Stopp bis 1.0, Austauschkriterium ◆
- **Entscheidung.** Bis 1.0 nur die entschiedenen Store-Änderungen (`D-41`, `D-42`, `D-56`, `S-05`, Fehlerpfade). Ist die Crash-Matrix nach F1 nicht stabil grün, wird ein `redb`-Adapter hinter `StorageEngine` evaluiert und der Löschkern neu bewertet. Messung (R1): `random_read` 0,93× `redb`, `sequential_write` 0,97×, `mixed_workload` 1,83×, `range_scan` 3,83×.
- **Rev. 9: ersetzt durch `D-67`/`D-69`.** Der Store erhält den typisierten Batch-Frame und den verschmolzenen Flush (ein Manifest-Eintrag für SST und Index-Segmente). Das Austauschkriterium `redb` entfällt: Die Kernbefunde (`A-01`…`A-15`) liegen in `engine` und `vector` und würden durch einen Adapter nicht gelöst.

### D-61 Verworfene Konzeptideen (für 1.0) ◆
| Idee (Quelle) | Grund der Ablehnung |
| --- | --- |
| Git-Semantik, Branches, Drei-Wege-Merge, Prolly-Trees (EngramDB §2.3/§3, Mnemos §6, SPEC(20) §8) | Neues Speicherformat, kein Beitrag zu Latenz oder RAM; Agenten-Sessions sind kein Ziel |
| Krypto-Shredding je Löscheinheit, Cohort-Rewrap, Ledger mit Anker (Lethe, Erasure-Native Core, SPEC(20) §9) | Formatbruch, Keyring als Single Point of Loss; G1/G3-Löschkern genügt der Garantiegrenze aus Regel 8 |
| Gelerntes Layout, Hot-Head/Cold-Tail-Extents (Mnemos §5.2–5.3) | Erst nach Messung eines I/O-Engpasses; 1× Hydration nach der Fusion deckt den Kern der Idee |
| Prefix-/KV-Cache-Store (Mnemos §12, Archiv `contextra-kvcache`) | Zustände liegen im Inferenz-Server; stabile Präfixe (`D-52`) erzielen den Effekt ohne eigenen Store |
| Adaptives Group-Commit-Fenster 50–500 µs (Lethe §4.1) | Messung `WAL_GroupCommit_Throughput` zeigt keinen belastbaren Fensterunterschied; `D-04` bleibt |
| Festkomma-Ranking Q32.32, exakt deterministische Vektorsuche (Acta §9.2–9.3) | Hoher Aufwand; Determinismus über feste Signalreihenfolge und Tie-Break genügt (`D-39`) |
| Zoom-Leiter mit LLM-Zusammenfassungen, Konsolidierung, GMM-Aggregation (Mnemos §4.4, Archiv `contextra-cognition`) | Kostet LLM-Zeit auf schwacher Hardware; Nutzen erst per Pilot zu belegen |
| Citation-Token mit MAC, Grounding-Verifier, Enthaltungssignal (EngramDB §4.1, Acta §9.6) | Gehört in die Anwendungsschicht über dem Retrieval; Handles und Belegliste genügen in 1.0 |
| Bitemporalität über `valid_from/valid_to` hinaus (EngramDB §3.6, Mnemos §6.7) | Vorhandener `temporal_filter` bleibt; keine zweite Zeitachse |
| Separater Parse-Worker ohne Dateisystem und Netz mit Sandbox (Acta §13.2) | Unterprozess mit Grenzen (`D-50`) genügt; OS-Sandboxing ist plattformspezifisch |

### D-62 Verwertung des Archivs vom 10.11.2026 ◆ ✔ Code
- **Befund.** Das unversionierte Verzeichnis `crates/archive/` (35 Crates, 1726 `.rs`-Dateien) war bitgleich mit `crates/` in Commit `b0ec208dc` (Tree `9e4c81d3…`). Es ließ den Stop-Hook `.agents/hooks/stop_verify_gate.py` bei jedem Abschluss feuern.
- **Entscheidung.** Verzeichnis gelöscht (2026-12-03, auf Anweisung des Nutzers); Referenz ist der Commit. Übernommen werden nur die in `docs/archiv-extrakt-2026-11-10.md` gelisteten Module: `contextra-ingest` (Grenzen, sichere Leser, Text/PDF/DOCX/E-Mail, Chunking, Tests, Fuzz), PII-Erkenner aus `contextra-privacy`, `FsClass` aus `contextra-durable-fs`, Provider-Muster aus `contextra-mcp`, DLQ-Muster aus `contextra-agent`. CAS-Budget, `ModelFingerprint` und `embed_batch` sind am HEAD bereits vorhanden. Jede Übernahme kommt mit eigenen Tests in einem eigenen WP.
- **Gate.** Keine Archivdatei ohne zugehöriges WP in `TASKS.md`.

### D-63 Passphrase über Argon2id-KEK statt HKDF direkt ◆ ✔ Code
- **Befund.** `KeyManager::try_new` (`crates/contextra-crypto/src/crypto.rs:99-120`) leitet den AES-Schlüssel per HKDF-SHA256 direkt aus der Passphrase ab. HKDF ist kein Passwort-Hash; eine schwache Passphrase ist offline mit hoher Rate zu raten. `D-29` hatte den Argon2-Pfad als ungenutzt entfernt.
- **Entscheidung.** Zufälliger 256-Bit-DEK, umhüllt mit KEK = Argon2id(Passphrase, Salt 16 B), Defaults `m = 64 MiB`, `t = 3`, `p = 1`; Header `keys.hdr` (`CKH1`, Format in `docs/SPEC.md` §6.8) über `write_atomic`; Passphrasenwechsel = neu umhüllen. HKDF bleibt für Teilschlüssel je Datei. Migration: alter HKDF-Schlüssel wird zum DEK, Daten bleiben unverändert. Präzisiert `D-29` (Argon2id kehrt als einzige KDF für Passphrasen zurück).
- **Gate.** Ableitung ≤ 1 s auf R1; Fixtures alt/neu; Crash-Test zwischen Header-Schreiben und `sync_dir`; falsche Passphrase ⇒ typisierter Fehler ohne Teildaten.

### D-64 Algorithmenkatalog: Einordnung aller Verfahren ◆
Grundlage: Algorithmen-Übersicht des Systems (Stand HEAD und Archiv) vom 03.12.2026. Spalte „Status“: **Kern** = Default an, **Feature** = hinter Feature/Option, **Eval** = nur als Messvariante, **Zurück** = aus dem Archiv übernehmen, **Nein** = verworfen für 1.0.

| Bereich | Verfahren | Status | Begründung / Bedingung |
| --- | --- | --- | --- |
| Vektor | HNSW mit Diversitäts-Heuristik | Kern | ab 20 000 Vektoren (`D-53`) |
| Vektor | Delete-and-Backfill (2-Hop, Entry-Point-Nachfolge) | Kern | ersetzt `partial_rebuild` als Standard; Gate Recall ≥ 0,93 nach 50 % Löschung |
| Vektor | SQ8 dimensionsweise mit Perzentil-Clipping, ADC | Kern | 4× weniger RAM; f32-Rescoring (`D-43`) |
| Vektor | Exakter Flat-Scan | Kern | unter 20 000 Vektoren und für kleine Filtermengen (`D-53`) |
| Vektor | ACORN mit 2-Hop-Brücken | Kern | Ausführungsart B (`D-53`) |
| Vektor | SIMD AVX2/AVX-512/NEON mit Skalar-Kreuzvalidierung | Kern | unverändert |
| Vektor | RaBitQ (1-Bit) | Nein | erst neu bewerten, wenn das RSS-Gate bei 1M Chunks scheitert |
| Vektor | DiskANN/Vamana | Nein | `D-33`; Zielgröße ≤ 1M Chunks passt in SQ8 + `mmap` |
| Text | BM25 mit Feldgewichten (Body 1,0, `heading_path` 2,0, Titel 2,0) und IDF-Clamping | Kern | `heading_path` als Feld (`D-50`) |
| Text | Block-Max WAND | Kern | unverändert |
| Text | Umlaut-/Unicode-Faltung, Komposita-Zerlegung mit Fugenlauten, Stoppwörter, Stemming | Kern | Kernunterscheidung für deutsche Daten; Golden-Test ≥ 500 Komposita |
| Text | CoW-Snapshots im Inverted Index | Kern | unverändert |
| Graph | CSR + Delta-Overlay, Forward-Push-PPR | Feature `graph` | `D-58` |
| Graph | n-äre Relationen, typisierte Links | Feature `graph` | außer `SUPERSEDES` |
| Graph | `SUPERSEDES`-Kaskade | Kern | als Dokument-Metadatum, Snapshot-treu |
| Graph | K-Path-Diffusion, APPRH, Leiden/Louvain, Perkolation, Kanten-Reinforcement | Nein | `D-33`; kein belegter Retrieval-Gewinn |
| Extraktion | OpenIE-Tripel, regelbasierte Entitäten (`open_ie`, `rule_based`) | Feature, Default `Off` | Ingest-CPU; Einschalten nur mit Eval-Gewinn |
| Abruf | Multi-Step-Retrieval mit PID-Tiefenregelung | Nein | Agentenaufgabe; mehrere LLM-Runden auf schwacher Hardware |
| Abruf | Query-Builder: Scope, Gewichte, Hydration, Checkpoint-Suche | Kern | unverändert |
| Abruf | Adaptives Overfetching | Kern | als Ausführungsart C (`D-53`) |
| Abruf | Teilausfall-Semantik `BestEffortDegrade` / `FailFast` / `RequirePrimarySignal` | Kern | Default `BestEffortDegrade` (`D-48`) |
| Abruf | Token-budgetbewusste Kürzung auf dichteste Spanne | Kern | im Packer (`D-52`) |
| Abruf | Metadaten-Filter-AST mit Pushdown, `temporal_filter` (`valid_from/valid_to`) | Kern | über `FilterIndex`-Bitmaps |
| Rang | Gewichtetes RRF | Kern | kalibrierbar (`D-59`) |
| Rang | mRRF, Resonanz-Bonus | Eval | Default nur bei +0,02 nDCG@10 |
| Rang | Isotonic (PAVA), Platt, Conformal, Drift-Erkennung | Nein | `D-33`; ohne Feedback-Daten nicht kalibrierbar |
| Agent | StateGraph, Routing, DLQ, Scratchpad, Tool-Registry, Audit | Nein | `D-46`; nur DLQ- und CAS-Budget-Muster übernommen (`D-62`) |
| Agent | System-Prompt-Pinning | Kern (als Idee) | entspricht `StableFirst` (`D-52`) |
| Kognition | Near-Duplicate (exakter Hash) | Kern | `D-51` Alias |
| Kognition | Near-Duplicate (MinHash/SimHash), Kompaktierung, Aggregation, Decay, Grounding-Validator | Nein | nach 1.0 mit Pilotbedarf |
| Routing | LinUCB, FC-TS, RIE-Greedy, Catoni, IPS, Shadow-Mode | Nein | `D-46`; ohne Nutzungsdaten nicht messbar |
| Regelung | PID, Homeostat, Decay-Controller, Lyapunov | Nein | statische Admission Control (`D-55`) |
| Datenschutz | PII-Erkennung mit Prüfziffern (IBAN, Luhn, Steuer-ID) | Zurück, Feature `pii` | nur Markierung (`D-50`) |
| Datenschutz | Pseudonymisierung mit Rehydrierung | Nein (nach 1.0, `privacy-lite`) | erst bei Cloud-Egress |
| Datenschutz | k-NN-Egress-Guard, Bulk-Exfiltration, Redaktions-Audit-Kette | Nein | kein Cloud-Egress in 1.0 |
| Datenschutz | Prompt-Injection-Erkennung | Kern | vorhandener Guard, beim Ingest als Markierung |
| Krypto | AES-256-GCM-SIV | Kern | unverändert |
| Krypto | Argon2id für Passphrasen, HKDF für Teilschlüssel | Kern | `D-63` |
| Krypto | DEK je Dokument/Mandant mit Krypto-Shredding | Nein | `D-61` |
| Krypto | Ed25519-Löschbeweise, Revocation-Log, Audit-Chain | Nein | `D-29`, `D-34` |
| Krypto | WAL-HMAC-Kette | Kern | nur bei Verschlüsselung (`MFW3`) |
| Krypto | Modell-Fingerprint | Kern | als Embedding-Fingerprint (`D-48`) |
| Krypto | `mlock`/`VirtualLock`, Volatile Vault | Nein | `D-30`; `Zeroizing` für Schlüssel bleibt |
| Compliance | Audit-Export, BSI-Mapping, AVV-Generator | Nein | Rechtsaussagen gehören nicht in den Kern; Vorlagen ggf. als Doku |
| Speicher | Durable-FS-Journal, Scrubbing, Health-State-Machine | Nein (Teile in `sys`) | `D-27`; Health als `doctor` (`docs/SPEC.md` §9.4) |
| Speicher | LSM, MemTable XXH3, Bloom (SST- und Blockebene), WAL, Orphan-Scanner | Kern | `D-41`, `D-42` |
| Speicher | Merge-Operatoren | Kern | nur soweit von Text-Postings genutzt |
| MVCC | SSI mit ReadSet, Sequence-Log | Nein (ab `V3`, `D-83`) | ersetzt durch Snapshot-Isolation + Dokument-Manifest-FCW |
| MVCC | 2PC/Intent-Log/kompensierende Aktionen über Indizes | **Verwerfen (Rev. 9, `D-67`)** | ersetzt durch einen Batch-Commit mit abgeleiteten Sichten; Kompensation löschte statt wiederherzustellen (`A-07`) |
| Checkpoint | Hardlink-Cloner, Time-Travel-Restore, Orphan-Bereinigung | Kern | `S-07` |
| Checkpoint | RAII-`CheckpointGuard` | Nein | Agentenmuster |
| Sandbox | WASM Fuel-Budgeting | Nein | kein Code-Ausführungsziel |
| Ingest | Strukturbewusstes Chunking, Export/Import | Kern | `D-50`; Export/Import bleibt Werkzeug für Migration |
| Inferenz | Candle/GGUF in-process | Nein (nach 1.0) | `D-46` |
| Inferenz | ONNX mit Session-Pooling, Cross-Encoder | Nein (entfernt `E-52`, `D-85`) | `contextra-infer-onnx` entfernt; erst nach 1.0 per §3.3 |
| Inferenz | Ollama/OpenAI-REST mit Circuit-Breaker | Kern (`contextra-infer-http`) | `D-48` |
| Schnittstellen | MCP Stdio | Kern | als Unterbefehl `contextra mcp` |
| Schnittstellen | Python-Bindings | Nach 1.0 | nach API-Freeze, mit Tests und Wheels für drei OS |
| Bench | BEIR + `de_mini`, ANN-Kurven | Kern | Teil von `D-59` |
| Bench | LoCoMo, LongMemEval, PathRAG-Sweeps | Nein | Agenten-/Graph-Gedächtnis ist kein 1.0-Ziel |

### D-65 Lokale Oberfläche `contextra-gui` ◆ ✔ Code ✔ Lauf
- **Befund.** Betrieb, Prüfung und Löschung haben keine Oberfläche. Die Vorlage (GUI-Spezifikation vom 2026-12-03) setzt `contextra-cli` voraus; das Crate existierte nicht. `eframe` 0.33.3 (`glow`) kompiliert mit 1.89.0.
- **Entscheidung (finalisiert durch `D-85`).** (E3) `egui`/`eframe` endgültig bestätigt; `P12` (Tauri) verworfen. (E4) Bibliothek, gestartet über `contextra gui` hinter Feature `gui` (Default aus); kein zweites Binary (`D-48`). (E5) UI-freie Schicht zunächst als Modul `api`. (E2) Die GUI hält für `G.1`/`G.2` den exklusiven `DirLock` selbst (kein IPC-Multiplexer in 1.0). (E6) Plan-Bindung durch erneuten Dry-Run im Worker; Lücke dokumentiert. Kanäle: `tokio::sync::mpsc` statt `std::sync::mpsc`, weil blockierendes `recv` die `current_thread`-Laufzeit samt Hintergrund-Tasks anhielte. Mandant fest `TenantId(1)` (`D-37`).
- **Final gelöst (`D-85`).** (E1 / `G.3`) Steuerung durch Agenten: endgültig verworfen (Agenten nutzen `contextra mcp`, Menschen CLI/GUI). (E7) `cargo deny --all-features` ist mit `eframe` 0.33.3 rot (`RUSTSEC-2026-0192` in `ttf-parser 0.25.1` sowie `BSL-1.0`, `OFL-1.1`, `Ubuntu-font-1.0`). Entscheidung: **0 Advisory-Ausnahmen in `deny.toml` (`P5`/`R-7`)**; `contextra-gui` ist **nicht Teil von 1.0** und wird erst nach 1.0 mit einer Advisory-freien `eframe`/Font-Backend-Version freigegeben. (V11) `ErasePlanSummary::docs` ist bei Collection-Zielen 0 und wird in `G.2` aus der Engine geliefert.
- **Befund Löschen.** `EraseTarget::Document` löst nur den Basisschlüssel auf (`crates/contextra-engine/src/erasure/api.rs:93-133`). Bis `V3` (`D-67`/`D-49`) sind `delete` und `erase` für Einzeldokumente in der GUI gesperrt.
- **Befristete Ausnahme.** `contextra-gui` und `contextra-cli` sind ohne Benchmark und CI auf drei OS aufgenommen (`docs/SPEC.md` §3.3); für `contextra-cli` nachzuholen in `F0.4`/`F0.5`, für `contextra-gui` nach 1.0 (`G.1`).
- **Stand.** `G.0`: Grundgerüst mit Platzhaltern. Kein Fenster gestartet, Windows und macOS ungeprüft.
- **Gate.** `GUI-A1`…`GUI-A4` (`docs/SPEC.md` §10.4).

## 1f. Rev. 9 — Vertikale Verschmelzung (`D-66` … `D-77`, Erratum `E-50`)

**Evidenzbasis.** Statische Code-Lektüre am HEAD `ad9f3cd99` sowie eine unabhängige Zweitanalyse, deren Befunde nur nach eigener Nachprüfung an der Zeile übernommen wurden. **Kein** Build, Test oder Benchmark für Rev. 9. Befund-IDs `A-01`…`A-20` und die Begründung je Entscheidung: `docs/architektur-neuentscheidung-2026-12-05.md`. Rev. 9 ist eine Neuentscheidung im Auftrag des Nutzers ohne Bindung an frühere Festlegungen. Wo sie einer älteren Entscheidung widerspricht, gilt Rev. 9; die alte Entscheidung trägt einen Rev.-9-Vermerk.

### D-66 Eine Sequenzdomäne `CommitSeq` ◆ ✔ Code
**Status (Rev. 10):** **PRÄZISIERT durch `D-79`** (`CommitSeq` ohne `From<u64>`/`From<TxId>`, gelocktes `SnapshotRegistry::pin_current`).
- **Befund.** HNSW stempelt Sichtbarkeit mit der Engine-`TxId` (`crates/contextra-vector/src/hnsw/vector_index_impl.rs:289-307`), der Store vergibt Sequenzen je Operation (`crates/contextra-store/src/lsm/ops/write.rs:597-598`), Abfragen pinnen die Store-Sequenz (`crates/contextra-engine/src/collection/crud/read.rs:30-31`). Nach jedem Neustart tragen alle Vektoren dieselbe Sequenz (`crates/contextra-engine/src/collection/mod.rs:585-609`).
- **Entscheidung.** Typ `CommitSeq(u64)` in `contextra-types`; der Store vergibt **eine** `CommitSeq` je Commit-Batch. `TxId` ist reine Puffer-Identität ohne Umwandlung in `CommitSeq`. Alle Sichtbarkeitsprüfungen nehmen `CommitSeq`; Lese-APIs ohne Sequenz entfallen; Zeitbezüge (`as_of`, TTL) laufen über einen Zeit→Sequenz-Index des Stores.
- **Gate.** T-1 (Property: jedes Signal liefert zu jedem `s` exakt die Modellmenge), T-3 (Snapshot über Neustart), T-15 (Zeitreise/TTL); kein `u64::MAX` im Query-Pfad (Arch-Gate).

### D-67 Ein Commit = ein WAL-Batch = ein `fsync`; Indizes sind abgeleitete Sichten ◆ ✔ Code
**Status (Rev. 10):** **PRÄZISIERT durch `D-79`…`D-82`** (Slot-Vergabe erst in Schritt 2, Store-eigener WAL-Writer-Aktor → Applier-Task, `MFW5`, Rückbau `WalObserver`).
- **Befund.** Vier durable Commits je Transaktion, fünf mit Text (`crates/contextra-engine/src/transaction/db_transaction_commit.rs:224-385`, `crates/contextra-text/src/inverted/index_struct.rs:768-771`); Kompensation löscht statt wiederherzustellen (`crates/contextra-engine/src/transaction/compensating_actions.rs:255-330`); `CompensateGraphAction` unerreichbar (`db_transaction_commit.rs:336-348`); verschluckte Marker-Fehler (`:285-296,357-391`); fester Mandant 1 (`:318-323`); committete Intents nie gelöscht.
- **Entscheidung.** Validierung vor dem Append; typisierter Batch-Frame (`PutRecord`, `PutVector`, `Retire`, `PutManifest`, `KvPut`, `KvDelete`) mit einem `fsync` (Group-Commit bleibt); danach Anwendung auf MemTable und RAM-Sichten unter der Batch-`CommitSeq`, erst dann Publikation von `visible_seq`. Recovery = Replay ab dem kleinsten persistierten `applied_seq`; eine defekte Sicht wird neu aufgebaut, nie durch Löschen „kompensiert“. Rückbau von `CommitIntent`, `CommitLedger`, allen `Compensate*Action`, Intent-Recovery und Altwert-Lesezugriffen; Migration löscht vorhandene Intent-Keys.
- **Gate.** B-1: höchstens ein `fsync` je Commit (`strace -c`); T-6 Crash an jedem Absturzpunkt vor/nach Append: Dokument in allen Signalen oder in keinem; T-7a: gescheitertes Update lässt alten Zustand in **allen** Signalen.

### D-68 Dichte Slots, append-only, eine Sichtbarkeitstabelle ◆ ✔ Code
**Status (Rev. 10):** **PRÄZISIERT durch `D-79`** (`VisTable` als `OnceLock`-Page-Array ohne `arc-swap`, Initialisierung mit `NEVER = u64::MAX`).
- **Befund.** Interne IDs sind 64-Bit-Hashes (`crates/contextra-types/src/ids.rs`); Sichtbarkeit wird je Index getrennt geführt (HNSW-`seq_log` mit Vollscan je Kandidat und Kopie je Suche, `crates/contextra-vector/src/hnsw/seq_log.rs:194-211`, `vector_index_impl.rs:346-351`; Text-Tombstones je `(doc, term)`); `compact_seq_log` ohne Produktionsaufrufer.
- **Entscheidung.** `ChunkSlot(u32)` dicht je Collection, append-only (Update = neuer Slot + `Retire` des alten). Eine Sichtbarkeitstabelle `ins_seq[slot]`, `ret_seq[slot]` je Collection ist die einzige Sichtbarkeitsquelle aller Signale (`O(1)`). `seq_log.rs`, `tbs:`-Keys und `deleted_nodes` entfallen. Renummerierung nur in `compact()` als neue Generation. Externe Identität `(doc_key, chunk_index)`. Ersetzt die Chunk-ID-Regel aus `D-49`. **Slot-Stabilität:** Beim Ersetzen eines Dokuments behalten Chunks mit gleichem `blake3(Text ‖ heading_path)` und gleichem Fingerprint ihren Slot; nur geänderte Chunks erhalten neue Slots, entfallene werden `Retire` (byte-gleiche Kontext-Pakete über Re-Ingests, kein unnötiger HNSW-Einbau).
- **Gate.** T-11 Differenzialtest gegen naives Modell; T-4 Churn 10⁵ Insert+Delete: RSS beschränkt, `search` bei 10⁶ Retires ≤ 1,2× frisch.

### D-69 Spaltenlayout und verschmolzener Flush ◆ ✔ Code
- **Befund.** Embedding als JSON im `user_key`, einzige dauerhafte Vektorquelle; Text doppelt (`crates/contextra-engine/src/collection/mod.rs:81-101`); HNSW-Persistenz ohne Produktionsaufrufer (`crates/contextra-vector/src/hnsw/types.rs:600-604,795-801,1190-1212`); Start baut aus `scan_prefix` + JSON neu (`collection/mod.rs:579-609`).
- **Entscheidung.** Datensatz `r:{slot}` binär (Header, kompakte Metadaten, Text einmal) im LSM. Vektorspalte als append-only Segmentdateien (f32 + SQ8, slot-geordnet, `mmap`) außerhalb der LSM-Compaction. Textspalte als unveränderliche Posting-Segmente mit RAM-Tail-Segment und Hintergrund-Merge. Ein Flush bis `S` schreibt SST, Vektor-, Text-Segment und Sichtbarkeitstabelle und referenziert sie in **einem** Manifest-Eintrag mit `applied_seq = S`. Start: Manifest, `mmap`, WAL-Tail `> S`.
- **Gate.** B-7 Kaltstart 100k Chunks ≤ 1 s bis erste Antwort; T-13 Neustart-Äquivalenz (200 Anfragen bitgleich nach `kill -9`); T-14 korrupter Datensatz ⇒ typisierter Fehler oder Quarantäne mit Zähler, nie stilles Auslassen; B-4 Bytes je Chunk; Golden-Fixtures je neuem Format, Crash-Test je Flush-Schritt.

### D-70 Vektor: Flat-Scan als Grundpfad, HNSW als Beschleuniger-Cache ◆ ✔ Code
- **Befund.** Kein Flat-Pfad im Produkt (`D-53` unumgesetzt); HNSW-Einbau läuft synchron im Commit unter `write_mutex` (`vector_index_impl.rs:218-307`); `HnswConfig::quantize = false` (`crates/contextra-vector/src/hnsw/config.rs:55`).
- **Entscheidung.** SIMD-Scan über SQ8 mit f32-Rescoring ist Grundpfad für Collections unter `flat_threshold = 20 000` und für den Tail `[covered, next_slot)`. Der HNSW deckt `[0, covered)` ab und wird im Hintergrund parallel nachgeführt; Suche = `HNSW(covered) ∪ Flat(tail)`. Kein Commit wartet auf HNSW-Einbau; Tail begrenzt (Default 8 192, sonst Backpressure `D-55`). Graph-Snapshot optional beim Flush (verdrahtet `crates/contextra-vector/src/persistence/`, Ungenutztes wird gelöscht); fehlt er, startet die Suche flach. SQ8 Default. Präzisiert `D-53`.
- **Gate.** B-8 Flat 20k×384 p50 ≤ 1 ms, 1 %-Filter ≤ 150 µs; T-18 Übergang Flat→HNSW unter Last ohne verlorene oder doppelte Treffer; Insert-Latenz unabhängig von der Indexgröße (p99 10k vs. 100k ≤ 1,5×).

### D-71 `QueryScope` als einziger Lese-Eingang ◆ ✔ Code
- **Befund.** `VectorIndex::search` ohne Sequenz neben `search_at` als Trait-Default (`crates/contextra-ports/src/vector_index.rs:86-112`); Filter als `Fn(DocId)`-Closure; `ScopeConstraint` als `BTreeSet<DocId>`; Injection-Wächter wirkt erst nach der Suche (`crates/contextra-mcp/src/server_tools.rs:91,388`).
- **Entscheidung.** `QueryScope { seq: CommitSeq, tenant: TenantId, allowed: RoaringBitmap, exclude_tainted: bool }`, einmal je Anfrage gebaut aus Pin, Mandant, `FilterIndex`, ACL- und Taint-Bitmaps. Alle Suchpfade und die Hydration nehmen nur `&QueryScope`. Injection-Markierung beim Ingest setzt ein Bit in der Taint-Bitmap. `allowed` schließt die Slots offener Löschjobs aus (G1-ReadGate als Bitmap). `exclude_tainted` setzt der Aufrufer je Anfrage (MCP-Modus `privileged`); im Modus `research` bleiben markierte Chunks sichtbar und gekennzeichnet.
- **Gate.** T-20: markierter Chunk belegt keinen Top-k-Platz; T-8: kein Treffer über Mandantengrenzen; Property-Test ACL (`D-54`).

### D-72 Synchrone Index-Traits ◆ ✔ Code
- **Befund.** `futures::executor::block_on` auf Store-Futures in `crates/contextra-text/src/inverted/scanner.rs:78-83`; alle Index-Traits `async`, obwohl die Indizes reine RAM-Strukturen sind.
- **Entscheidung.** `VectorIndex`, `TextIndex`, `GraphIndex` synchron; CPU-Arbeit auf dem festen Rechen-Pool; `async` nur an I/O-Rändern; Signale parallel über `rayon::join`.
- **Gate.** Arch-Gate: kein `block_on` und kein `tokio` in Ring 0; B-3 zählender Allocator: keine Allokation proportional zur Indexgröße je Anfrage.

### D-73 Graph als echte Option ◆ ✔ Code
- **Befund.** Jeder Insert staged einen Graph-Knoten (`crates/contextra-engine/src/collection/crud/insert.rs:375-378`), jede Collection lädt `CsrGraph` (`crates/contextra-engine/src/contextra_impl/collections.rs:130-133`); `contextra-graph` ist Pflichtabhängigkeit.
- **Entscheidung.** `contextra-graph` `optional = true` hinter Feature `graph` in `engine`, `contextra`, `cli`; ohne Feature kein Typ, kein Staging, kein Laden. Präzisiert `D-58`.
- **Gate.** Build und Tests mit und ohne Feature; ohne Feature 0 Graph-Keys nach Ingest.

### D-74 Ingest in Bündeln ◆ ✔ Code
- **Befund.** MCP-Ingest schreibt jeden Chunk als eigene Transaktion (`crates/contextra-mcp/src/server_tools.rs:306`).
- **Entscheidung.** Ein Dokument = eine Transaktion; CLI und MCP bündeln bis 64 Dokumente oder 4 MiB zu einem Commit. Präzisiert `D-51`.
- **Gate.** Ingest ohne Embedding ≥ 2000 Chunks/s (Markdown, R1, `Synced`).

### D-75 Kontext-Quittung ohne Fälschungsversprechen ◆
- **Befund.** R-7 schließt `ed25519-dalek` aus; `crates/contextra-ports/src/report_signer.rs` ist nur ein Trait.
- **Entscheidung.** Quittung = `CommitSeq` + Modell-Fingerprint + BLAKE3(`QueryScope`) + BLAKE3 je Chunk, optional HMAC mit Installationsschlüssel. Zusage: Reproduzierbarkeit und Konsistenz gegenüber Schlüsselinhabern. „Fälschungssicher“ wird nicht zugesagt. Checkpoints unterliegen `erase` (`crates/contextra-engine/src/erasure/registry.rs:12-19`); `LegalHold` ist eine ausdrückliche, im Löschstatus sichtbare Ausnahme, die die Löschung blockiert. Eine Aussage „Checkpoint beweist Inhalt **und** erfolgte Löschung“ ist ausgeschlossen (`A-22`), ebenso Aussagen zu Rechtskonformität (z. B. EU AI Act).
- **Gate.** T-19: gleiche Anfrage am gleichen `CommitSeq` ⇒ byte-gleiches Kontext-Paket und gleiche Quittung.

### D-76 Reihenfolge: Pilotpfad ◆ ✔ Code
- **Befund.** Das Strategiepapier vom 2026-12-05 fordert „Speicher einfrieren, Manifest in Woche 2, Bitmasken in Woche 4“. Ein Manifest auf der heutigen Saga erbt `A-01`, `A-05` und `A-07`; Bitmasken brauchen dichte Slots. Die Prüfung steht in `docs/architektur-neuentscheidung-2026-12-05.md` §4.
- **Entscheidung.** Bis zum Piloten: `V0` Rot-Tests → `V1` `CommitSeq`, `QueryScope`, Flat-Scan mit HNSW als Hintergrund-Beschleuniger über dem Flat-Tail, RRF-Gewichte `1.0 / 0.65 / 0.35` als **eine** Konstante (`A-21`) → `V2` Slots + Sichtbarkeitstabelle → `V3` Ein-Commit + Dokument-Manifest + binärer Datensatz (übernimmt `F0.3`) → `F0.4` Text-/Markdown-Ingest und minimaler PDF/DOCX-Worker → `F2.3` Packer → `F2.4` ACL + Taint-Bitmap → **Pilot**. Danach `V4` (Segmente, Start ohne JSON-Parse), `V5`, `F3.x`. Der LSM bleibt bis zum Piloten eingefroren, außer Batch-Frame und `CommitSeq` je Batch. `F0.4` darf parallel zu `V0`–`V2` laufen, schreibt aber nur über die Dokument-API. Präzisiert `D-47`.
- **Gate.** Je Paket in `TASKS.md` „Phase V“.

### D-77 Crate-Zuschnitt: fünf Crates gehen auf ◆ ✔ Code
- **Befund.** Nach `D-66`…`D-69` hat eine Zeitbasis (`CommitSeq`) einen Eigentümer, den Store; trotzdem liegen Pins und Konfliktprüfung in `contextra-mvcc` (Nutzer: nur `store` und `engine`), die Lock-Fassade `contextra-sync` (103 Zeilen) dient nur `store` und `mvcc`, die RRF-Gewichte stehen an vier Stellen in zwei Crates (`A-21`), Checkpoints kopieren mit eigener `TxAllocator`-Logik Dateien, die nach `D-69` ohnehin ein Manifest-Eintrag vollständig aufzählt, und `contextra-db` ist seit `D-28` zum Abbau bestimmt. Jede Crate-Grenze kostet hier eine öffentliche API, Konvertierungstypen, ein eigenes Test-Binary und eine Doku-Garnitur, ohne einen Kapselungsgewinn.
- **Entscheidung.** Ziel-Workspace ohne `contextra-db`, `contextra-mvcc`, `contextra-sync`, `contextra-rank`, `contextra-checkpoint`:
  - `contextra-mvcc` → `contextra-store/src/txn/` (`TxBuffer`, `SnapshotRegistry`/Watermark, FCW-Prüfung). `PA-24` ist entschieden (`D-83`): SSI wird in `V3` vollständig gelöscht. Paket `V3`.
  - `contextra-sync` → `contextra-store/src/sync.rs` (Loom-Cfg `contextra_loom`, `E-44`). Paket `V3`.
  - `contextra-checkpoint` → `contextra-store/src/checkpoint/` (Checkpoint = Hardlink-Klon der Dateien eines Manifest-Eintrags + Metadaten; Orphan-Register bleibt; eigener `CheckpointTxAllocator` entfällt). Paket `V4`.
  - `contextra-rank` → `contextra-engine/src/search/fusion/` (eine RRF-Konstante, Fusion über `ChunkSlot`); `ProvenanceRecord` → `contextra-types`. Ungenutzte Module (`M-07`) werden nicht mitgenommen. Paket `V1`.
  - `contextra-db` → bereits entfernt (`E-52`); Tests in Git-Historie `ad9f3cd99`.
  - Bleiben: `crypto` (Schlüsselgrenze, Golden-Vektoren), `sys`/`simd` (Unsafe-Inseln), `vector`/`text`/`graph` (reine RAM-Sichten ohne Store-Abhängigkeit, getrennt testbar), `types`, `ports`, `testkit`, `engine`, `contextra`, `mcp`, `cli`, `gui` (nach 1.0, `D-85`), `infer-http`, `ingest`. (`contextra-infer-onnx` ist endgültig entfernt per `E-52`/`D-85`.)
- **Regel.** Der Umzug ist verhaltensgleich (Tests ziehen mit), entfernt im selben PR die Workspace-Kante, `capabilities.toml`, `docs/SPEC.md` §3.1 und den Crate-Ordner (Regel 2 sinngemäß). Pläne der aufgehenden Crates stehen ab sofort in der `PLAN.md` der Ziel-Crate; die alte `PLAN.md` ist ein Verweis.
- **Gate.** `./scripts/verify.sh --workspace`; `tests/arch` kennt die Crates nicht mehr; Zahl der Test-Binaries sinkt.

### D-78 SSI-Registerbegrenzung durch altersgeordnetes Coarsening (`contextra-mvcc`, Befund U-02 / Audit F-19) ◆ ✔ Code ✔ Lauf
- **Befund.** `validate_and_register` (`crates/contextra-mvcc/src/ssi.rs:461-479`) und `validate_and_record` (`ssi.rs:763-779`) lösten bei vollem Register kein Coarsening aus, sodass ein langlebiger Leser (der `prune_through` festhält) das Register bis `max_tracked_keys` wachsen ließ und nachfolgende Transaktionen fail-closed (`commit key capacity limit reached`) blockierte (`m7_full_register_does_not_reject_disjoint_transactions` war `#[ignore]`). Zudem wandelte `CommittedWrites::coarsen_to` (`committed.rs:213-219`) bei Einzel-Key-Commits zunächst alle exakten Buckets bis hin zum neuesten Commit in grobe Buckets um, bevor alte grobe Buckets zusammengeführt wurden.
- **Entscheidung.** Alle Schreibpfade (`record_commit_key*`, `validate_and_record`, `validate_and_register` + `Registration::confirm`) begrenzen `CommittedWrites` ab 80 % Auslastung auf das Ziel 60 % (`coarsen_to_before`). Dabei werden bereits vergröberte Alt-Buckets bevorzugt zusammengeführt, bevor die ältesten exakten Buckets vergröbert werden; noch nicht bestätigte vorläufige Registrierungen (`seq >= lo`) bleiben bis `confirm()` exakt rücknehmbar.
- **Verfügbarkeits-Kompromiss.** Ältere Commits werden konservativ auf höchstens `PREFIXES_PER_BUCKET = 2` gemeinsame LCP-Präfixe (im Extremfall `""`) verdichtet. Das garantiert **0 % False Negatives** (kein Write-Skew rutscht durch), kann jedoch für sehr alte Snapshots (`snapshot_seq < coarsened_seq_hi`) konservative False-Positive-Konflikte erzeugen. Jüngere, disjunkte Schreiber (`snapshot_seq >= coarsened_seq_hi`) behalten exakte Auflösung im jüngsten Fenster und werden bei `max_tracked_keys >= 4` nicht durch das Kapazitätslimit fail-closed abgewiesen. Das harte Fail-Closed-Limit in `validate_internal` bleibt als letzter Schutz bestehen (z. B. `max_tracked_keys <= 2` oder temporär während eines einzelnen übergroßen unbestätigten Batches).
- **Gate.** `m7_full_register_does_not_reject_disjoint_transactions` aktiv und grün; Proptest + 1-Mio.-Commit-Test mit langlebigem Snapshot (`tests/ssi_coarsening_proptest.rs`); Loom-Modelle (`tests/loom_snapshot_registry.rs`, `--cfg contextra_loom`); `./scripts/verify.sh -p contextra-mvcc --nextest`. *(Verifiziert am `HEAD 55e121e26`: `m7_full_register_does_not_reject_disjoint_transactions` 1/1 grün; ab `V3` entfällt SSI per `D-83`.)*

---

## 1g. Rev. 10 — Finale Architektur-, Durability- und Konsistenz-Entscheidungen (`D-79` … `D-87`, Erratum `E-54`)

**Evidenzbasis.** Statische Prüfung aller relevanten Store-/MVCC-/Vector-/CLI-/E2E-Pfade am `HEAD 55e121e26` sowie gezielter Lauf von `m7_full_register_does_not_reject_disjoint_transactions` (1/1 grün). Wo Rev. 10 älteren Festlegungen in `SPEC` §6.9 oder Rev. 5–9 widerspricht, gilt Rev. 10; alle bisher offenen Punkte (`E-1`…`E-7`, `E1`…`E7`, `PA-24`, Windows `DirSyncUnavailable`, `MFW4`/`MFW5`) sind damit endgültig entschieden.

### D-79 Atomare Schritt-2-Vergabe (`CommitSeq` + `ChunkSlot` + FCW), gelocktes `pin_current` und `OnceLock`-`VisTable` ◆ ✔ Code
- **Befund (K-ARCH-1 / K-ARCH-2).** (1) `SPEC` §6.9 vergab `ChunkSlot`s in Schritt 1 (lock-frei), während `D-70` `HNSW([0, covered)) ∪ Flat([covered, next_slot))` und `D-69` unveränderliche Segmente bis `applied_seq = S` verlangen: überholende oder abgebrochene Writer würden Slots unter `covered` bzw. hinter `S` nachliefern → unsichtbare Dokumente oder nachträgliche Mutation versiegelter Segmente. (2) Ein lock-freies Dekker-`pin()` (`visible.load` → `register` → `gc_horizon.load`) bzw. das heutige ungelockte Laden in `read.rs:34-47` gegen `snapshot.rs:312-430` hat ein TOCTOU-Fenster, in dem GC unter einem aktiven Snapshot Versionen löscht. (3) `arc-swap` für `VisTable` widerspricht `D-15` / `crates/contextra-sync/API.md:7`.
- **Entscheidung.**
  1. Schritt 1 (lock-frei) erzeugt nur einen **slot-losen** `PreparedCommit`. Die atomare Prüfung der Dokument-Manifest-`expected_version` (FCW) sowie die Vergabe von `CommitSeq` und dichten, streng monotonen `ChunkSlot(u32)`s erfolgen gemeinsam in Schritt 2 im WAL-Writer-Aktor in exakter WAL-Reihenfolge.
  2. `CommitSeq(u64)` hat kein `From<u64>` und kein `From<TxId>` (nur `const fn from_wire(u64)` für WAL/Manifest).
  3. `SnapshotRegistry::pin_current(&visible)` lädt `visible.load(Acquire)` **innerhalb** von `active.lock()` (`parking_lot::Mutex`); `gc_horizon(&visible)` berechnet `min(visible, active.min())` unter demselben Lock (Loom-Modell **L1**).
  4. `VisTable` nutzt `Box<[OnceLock<Box<VisPage>>; 1024]>` (4096 Slots/Page, bis 4,19 Mio. Slots lock-frei und ohne `arc-swap`/`unsafe`) + `RwLock<Vec<Arc<VisPage>>>`-Overflow; `ins` und `ret` werden zwingend mit privatem Sentinel `NEVER = u64::MAX` initialisiert (nie `0`).
- **Gate.** Loom-Modell L1 grün; `V1`/`V2`-Gates (`T-1`, `T-4`, `T-11`, `T-18`).

### D-80 Zweistufige Store-eigene Commit-Pipeline (WAL-Writer-Aktor → Applier-Task) und `FlushBarrier` ◆ ✔ Code
- **Befund (K-ARCH-3).** Heute koordiniert die Aufrufer-Future den Group-Commit-Leader (`lsm/ops/write.rs:1109-1117`) und der Flusher sendet `ack` zurück an den Aufrufer (`wal/flusher.rs`). Ein Future-Abbruch nach dem `fsync` verhindert Anwendung und Publikation. Zudem erzwingt die Zustandsteilung außerhalb des Flushers (`wal/io.rs:639-760`) `truncate_lock`/`truncate_epoch`/`prepare_batch`.
- **Entscheidung.** Zwei Store-eigene Hintergrund-Tasks ersetzen den Aufrufer-Leader (`D-26` Option B entfällt ab `V3`):
  1. **WAL-Writer-Aktor** (besitzt Datei, `next_commit_seq`, Collection-`next_slot`, Manifest-Versionstabelle, `prev_tag`): zieht wartende `CommitRequest`s aus beschränktem Kanal (Group-Commit ohne Leerlauf-Timer, `D-04`), prüft FCW, vergibt `CommitSeq` + `ChunkSlot`s, kodiert `MFW5`-Frames, schreibt + `fsync`t den gesammelten Puffer in **einem** `spawn_blocking`-Aufruf und übergibt `Arc<DurableBatch>` in Sequenzreihenfolge an den Applier-Kanal.
  2. **Applier-Task** (alleiniger Schreiber): wendet rein und synchron zuerst auf `MemTable`/`TimeIndex` an und ruft danach den Ring-0-Port `CommitApplier::apply_batch` (`D-86`) für `VisTable`, `has_vector`-Bitmap, Vektor-Tail, Text-RAM-Segment, Filter-/ACL-/Taint-Bitmaps auf → `visible_seq.store(seq, Release)` → `watch::Sender<CommitSeq>`.
  - `FlushBarrier` und `CompactCutover` (`D-86`) laufen durch dieselbe Pipeline (`WAL-Rotate(S) → FreezeAt(S)`).
  - Bei `write`/`fsync`- oder unerwartetem `apply`-Fehler wird das Handle irreversibel vergiftet (kein Weiterpublizieren, kein kompensierendes Löschen).
  - `commit_mutex`, `pending_commit_queue`, `LeaderCancelGuard`, `SingleCommitGuard`, `truncate_lock`, `truncate_epoch`, `TruncateGuard` und `prepare_batch` entfallen ersatzlos.
- **Gate.** Loom-Modelle L2/L3 grün; Crash-/Cancel-Tests in `V3` (`T-6`, `T-7a`).

### D-81 Einheitliches WAL-Format `MFW5` (Klartext + AEAD-verkettet), 3-Wege-Tail-Klassifikation, `I-WAL-1`, Streaming-Replay und explizite Migration `contextra migrate` ◆ ✔ Code
- **Befund (K-ARCH-4, E-1, E-2, E-3, E-5).** (1) `wal/v4.rs:1-120` implementiert bereits `MFW4` als per-Op-CRC-32-Format, während `SPEC` §6.3 `MFW4` als „nicht implementiert“ und als Batch-Frame beschreibt und verschlüsselte WALs auf dem alten per-Op-Format `MFW3` belässt. (2) `wal/v4.rs:103-112` klassifiziert jeden ungültigen Schlussframe pauschal als `Torn tail` (A1), und `wal/replay.rs:102-124` fällt bei Fehlern auf einen zweiten Pfad zurück. (3) `wal_flusher_rollback.rs:61-87` prüft am HEAD bereits dichte Sequenzen `1, 2`. (4) Automatische Migration beim `open()` scheitert am 30-s-Timeout (`E7`) und an fehlendem Collection-Feld in `CommitIntent::Pending` (`E6`).
- **Entscheidung.**
  1. **Format `MFW5`:** Datei-Header 24 B (`"MFW5" | ver:u8(1) | flags:u8 | rsv:u16 | first_seq:u64le | hdr_crc:u32le | seg_id:u32le`, `flags & 0x01 = FLAG_ENCRYPTED`). Unverschlüsselt: `sync(0xC7F5_A5C7) | len | crc32 | [commit_seq | commit_unix_ms | op_count | ops..] | end(!len)`. Verschlüsselt: `sync | len | nonce[12] | aes_256_gcm_siv([commit_seq | commit_unix_ms | op_count | ops..], aad=[seg_id | frame_offset | prev_tag]) | tag[16] | end(!len)`. `nonce` = `boot_random[8 B] || frame_counter_u32le[4 B]` (je WAL-Open frisch aus `Entropy`/`Rng` gezogen, verhindert Nonce-Wiederverwendung auch nach Crash + Tail-Truncate am selben Offset, `DEC-04`). Vor dem Löschen eines versiegelten WAL-Segments persistiert `MANIFEST` `WalCheckpoint { min_replay_seg_id, min_replay_offset, anchor_tag, retired_hwm_seq }`; endet das Replay unter `retired_hwm_seq` oder weicht `anchor_tag` ab, bricht `open()` fail-stop mit `WalTruncationDetected`/`WalCorruption` ab (`CR-07`, `K-030`). Striktes Downgrade-Verbot bei aktivierter Verschlüsselung. Alle Slot-/Manifest-Ops tragen `(tenant: TenantId, col: CollectionId)` (`D-86`). `MFW4`/`MFW3`/`MFW2` bleiben Read-Only-Legacy.
  2. **Gapless-Invariante `I-WAL-1`:** `commit_seq` aufeinanderfolgender Frames im Segment ist strikt `+1`; nach Fehler Poison.
  3. **Streaming-Replay:** Einziger Replay-Pfad mit 1-MiB-Puffer (`O(MAX_WAL_ENTRY_SIZE)` RAM), Segment-Rotation ab 64 MiB; kein Fallback bei `WalCorruption`.
  4. **3-Wege-Tail-Klassifikation (`D-56` präzisiert):** `Torn` (EOF, Null-Rest oder `end != !len`) → still kürzen + Zähler; `Ambiguous` (`sync` + volle Länge + `end == !len`, aber CRC/AEAD defekt, kein gültiger lückenloser Folgeframe) → unter `RecoveryPolicy::Quarantine` (Default) Rohbytes nach `wal.quarantine/`, kürzen, zwingend `OpenReport.wal_tail_loss = Some(...)` + Metrik (nie still), unter `RecoveryPolicy::Fail` fail-stop `WalTailAmbiguous` (`contextra wal repair --accept-tail-loss`); `Corrupt` (gültiger lückenloser Folgeframe `commit_seq == expected + 1`) → immer fail-stop `WalCorruption`. Kein `wal.tip`. Im `Buffered`-Modus liefern `Torn` und `Ambiguous` `RecoveredWithLoss`, `Corrupt` bleibt fail-stop. Reparatur nur als Präfix (`contextra wal repair --to-last-valid`).
  5. **Explizite Migration:** `open()` liefert bei Altbestand `Err(ContextraError::NeedsMigration { from })`. `contextra migrate` legt zuerst einen Checkpoint an, löst offene `Pending`-Intents gestreamt ohne 30-s-Timeout auf, überführt Dokumente in `ChunkSlot`/`t:{tenant}:c:{col_id}:r:{slot_be32}`/Manifeste (`t:1:`) in Batches ≤ 4 096 und löscht Intent-Keys.
- **Gate.** Fault-Tests für `Torn`/`Ambiguous` (`Quarantine` + `Fail`)/`Corrupt`, `MFW5` Klartext+AEAD & Legacy `MFW2`/`3`/`4`, 1-GiB-RSS-Gate (< 64 MiB), Migrationsfixture + Crash-Tests.

### D-82 Ersatzloser Rückbau der `WalObserver`-Maschinerie; `watch<CommitSeq>` statt spekulativem `CommitFeed` ◆ ✔ Code
- **Befund.** `register_observer` hat 0 Produktionsnutzer außerhalb von `contextra-store` und Tests. `catch_unwind` in `observer.rs:146` ist unter `panic = "abort"` (`release-dist`, `release-abort`) wirkungslos (B1); synchrones `recv_timeout` im Commit-Pfad widerspricht `D-67`.
- **Entscheidung.** `WalObserver`, `ObserverRegistry`, `AsyncObserverAdapter`, `BoundedObserverWorker` und reine Observer-Tests werden in `V3` ersatzlos gelöscht. Intern genügt `tokio::sync::watch::Sender<CommitSeq>`. Ein spekulativer `CommitFeed` wird in `V3` nicht gebaut; braucht `G.1` (nach 1.0) Live-Updates, erhält es ein Best-Effort-`broadcast`-Signal mit Snapshot-Reload bei `Lagged(n)` (nie `read_committed_since`).
- **Gate.** `V3`-Build ohne Observer-Symbole.

### D-83 Finale Entscheidung zu `PA-24`: Dokument-Manifest-FCW ersetzt SSI in `V3`; `F1.0` entfällt ◆ ✔ Code ✔ Lauf
- **Befund.** `cargo test -p contextra-mvcc --locked m7_full_register_does_not_reject_disjoint_transactions` lief am `HEAD 55e121e26` grün (1/1, 0.00 s; `U-02` behoben). Gleichzeitig fordert `D-46` ein eingebettetes RAG-System ohne Cross-Document-SQL-Transaktionen; Dokument-Atomarität (kein Ghost-Chunk bei konkurrierendem `upsert`/`delete`) erfordert lediglich atomare Versionsprüfung je Dokument.
- **Entscheidung.** `PA-24` wird in `V0` als Belegtest für die Dokument-Anomalie ohne Konfliktprüfung ausgeführt. Ab `V3` wird der allgemeine SSI-Validator (`ssi.rs`, `committed.rs`, Coarsening, `ReadSet`) durch `O(1)` Dokument-Manifest-`expected_version`-FCW im WAL-Writer-Aktor ersetzt und vollständig gelöscht. `F1.0` entfällt; nur `SnapshotRegistry` und `TxBuffer` wandern nach `store/src/txn/` (`D-77`).
- **Gate.** `PA-24`-Test in `V0`; FCW-Konflikttest in `V3`.

### D-84 Windows Tier 1 `Result<DirSyncStatus>` statt Self-Poisoning (`D-57`, `R-4`) ◆ ✔ Code
- **Befund (K-ARCH-5).** `D-57` / `D-10` verlangen `sync_dir ⇒ Err(DirSyncUnavailable)` auf Windows, während `flusher.rs:108-120` (`sync_dir_or_poison`) und `durable.rs:167-202` bei jedem `Err` von `sync_dir` den Store irreversibel mit `PoisonCause::FsyncFailed` vergiften.
- **Entscheidung.** `contextra_sys::sync_dir(path)` gibt `Result<DirSyncStatus>` (`Synced | UnsupportedOnPlatform`) zurück. Windows liefert `Ok(DirSyncStatus::UnsupportedOnPlatform)` zusammen mit `MoveFileExW(MOVEFILE_REPLACE_EXISTING | MOVEFILE_WRITE_THROUGH)` beim Rename, setzt `Health.dir_sync = Unproven`, vergiftet den Store aber **nicht**. Echte OS-/I/O-Fehler (`Err`) und Fault-Injection vergiften weiterhin zwingend (`INV-FSYNC-1`). `ContextraError::DirSyncUnavailable` wird nur bei expliziter Strikt-Anforderung (`require_proven_dir_sync = true`) zurückgegeben. `vector/persistence/durable.rs` wird in `V4` auf `contextra-sys` konsolidiert (`D-27`).
- **Gate.** Windows-Test (kein Poison bei `UnsupportedOnPlatform`, Health `Unproven`) + `CrashVfs`-Fehlerpfadtest in `F1.3`.

### D-85 Finale Bereinigung offener Produkt-, GUI-, Verifikations- und Hygiene-Fragen (`onnx`, `D-65`, `-F`-Clippy-Gate, `encryption-at-rest`, `C1`/`B5`/`F-30`/`F6`/`verify.sh`) ◆ ✔ Code
- **Entscheidung:**
  1. **`contextra-infer-onnx`:** endgültig entfernt (`E-52`); alle verbliebenen Verweise (`SPEC` §3.1/§4/§7.1/§8.2/§11, `D-64`, `D-77`) gestrichen.
  2. **GUI (`D-65`):** `E1`/`G.3` (Agentensteuerung) endgültig verworfen; `E2` (exklusiver `DirLock`) und `E3` (`egui`/`eframe`, kein Tauri) bestätigt; `E7` final entschieden als **0 Advisory-Ausnahmen in `deny.toml` (`P5`/`R-7`)** → `contextra-gui` bleibt hinter Feature `gui` (Default aus) und ist erst nach 1.0 mit Advisory-freier `eframe`-Version freigabefähig.
  3. **Panic-Gate (`R-1`):** Python-Panic-Scanner und `.panic-baseline.json` entfallen zugunsten von `cargo clippy --workspace --lib --bins --locked -- -F clippy::unwrap_used -F clippy::expect_used -F clippy::panic -F clippy::indexing_slicing -F clippy::todo -F clippy::unimplemented -F clippy::unreachable` (`E0453` bei `#[allow(...)]` außerhalb `#[cfg(test)]`).
  4. **`encryption-at-rest` (`F5`):** Leeres Feature in `crates/contextra-store/Cargo.toml:22` und `Cargo.toml:123` entfernen, damit alle 8 verschlüsselten WAL-Testmodule immer laufen.
  5. **Hygiene-Fixes (`E-9`/`E-10`):** `purge_lsm.rs:819-820` auf `next_batch` umstellen (`C1`), `compute_pool.rs:72-90` falschen `// SAFETY:` entfernen und Panic als `Err` über `TaskHandle` zurückgeben (`B5`), `io_seam.rs:122` `n > data.len()` als `Err` behandeln (`Audit F-30`), `wal/mod.rs:144-203` Loom-Mock-`permissions()` bereinigen (`F6`); `verify.sh` gibt `<promise>COMPLETE</promise>` nur aus, wenn alle Pflicht-Gates des Pakets (inkl. `--fault`/`test-hooks` bei Store, `K-031`) grün sind.

### D-86 Ring-Grenze (`CommitApplier`), Collection-qualifizierte Slots, `has_vector`-Bitmap, Generationen-`compact()` und vollständiges G1/G3-`erase` ◆ ✔ Code
- **Befund (Blinde Flecken BS-01, BS-03, BS-04, BS-05).**
  1. Ein nackter Schlüssel `r:{slot}` und unqualifizierte `MFW5`-Ops (`PutRecord{slot}`, `Retire{slot}`) kollidieren im gemeinsamen LSM-Store, sobald eine zweite Collection `ChunkSlot(0)` vergibt. Zudem darf `contextra-store` (Ring 1) keine Ring-3-Engine-Sichten (`VisTable`, `FilterIndex`) direkt kennen (`capabilities.toml`).
  2. Ein `compact()` mit Slot-Renummerierung (`D-68`) lässt ohne Umschlüsselung der Dokument-Manifeste `chunk_slots` auf alte Slot-Nummern zeigen (Folge-`delete`/`upsert` träfe fremde Chunks!) und kollidiert mit aktiven `Snapshot`-Lesern.
  3. Degradierte Inserts (`embedding: pending`, `D-48`) haben keinen Vektor, während `D-69`/`D-70` unveränderliche Vektorsegmente und `Flat([covered, next_slot))` verlangen; Nachholen kann keine `mmap`-Segmente in-place überschreiben.
  4. `erase(..., Purged)` (`D-34`) verletzt `T-DEL-1`, wenn Kanarienbytes im unrotierten `MFW5`-WAL oder in geteilten Vektor-/Text-Segmenten verbleiben oder direktes `Collection::get` an `QueryScope` vorbeiliest.
- **Entscheidung:**
  1. **Namespace & Ring-0-Port:** `CollectionId(u32)` in `contextra-types` (im Store-Katalog dicht je `TenantId` vergeben). Physischer Datensatz-Schlüssel ist `t:{tenant}:c:{col_id}:r:{slot_be32}` (`slot` Big-Endian `u32`), Manifest-Schlüssel `t:{tenant}:c:{col_id}:dm:{doc_key}`; alle `MFW5`-Slot-/Manifest-Ops tragen `(tenant, col_id)`. `contextra-ports` (Ring 0) definiert den synchronen Kernel-Port `CommitApplier` (`apply_batch`, `freeze_at`), den `contextra-engine` beim Öffnen injiziert (kein `catch_unwind`, `Err` ⇒ Poison).
  2. **Zweiphasiges `compact()` mit `GenerationId(u64)`:** Jede Collection-Sicht (`Arc<CollectionView>`) trägt `GenerationId`. Leser klonen `Arc<CollectionView>` beim Pinning; alte Dateien leben bis zum Drop des letzten Halters (`D-57`). Phase A baut im Hintergrund an `S_base` Segmente, `VisTable`, HNSW und `old_to_new: Vec<u32>` für Generation `g + 1`; Phase B führt als kurze `CompactCutover`-Barriere in der Pipeline das Delta `(S_base, S_cut]` nach, schreibt alle lebenden Dokument-Manifeste der Collection mit umgeschlüsselten `chunk_slots` (`gen = g + 1`) und aktiviert `g + 1` in **einem** Manifest-Eintrag.
  3. **`has_vector: RoaringBitmap` für `pending`-Embeddings:** Degradierte Inserts schreiben `PutRecord` + `PutManifest` ohne `PutVector` (`has_vector[slot] = false`); die Vektorsuche schneidet `allowed & has_vector`. Nachholen (`reembed --pending`, Start oder Provider-Rückkehr in der Sitzung) schreibt append-only einen neuen Slot mit `PutVector` + `Retire` des alten `pending`-Slots (`D-55`-begrenzt).
  4. **Vollständiges G1/G3-`erase`:** G1 prüft `erased_bitmap`/`StoreGate` auf **allen** Lesewegen (`search`, `recall`, `get`, `include_superseded`, `explain`, `export`). G3 erzwingt vor `ErasureState::Sealed` Flush + WAL-Segment-Rotation/Unlink sowie Neuschrieb betroffener SSTables, Vektor-/Text-Segmente und HNSW-Snapshots ohne die gelöschten/retirierten Slots (`Pending` solange gemappt).
- **Gate.** Multi-Collection-Isolationstest, Crash-Test je `CompactCutover`-Schritt, `E2E-2` + `pending`-Nachholtest, `deletion_e2e` (`T-DEL-1` über WAL + alle Segmente).

### D-87 `TimeIndex` (`commit_unix_ms`), `CollectionName`, Profil-/Arch-/Ignore-Gates und Test-/Bench-Restposten ◆ ✔ Code
- **Entscheidung:**
  1. **`TimeIndex` (`D-66` präzisiert):** Jeder `MFW5`-Batch trägt ein durch den WAL-Writer-Aktor monoton geklemmtes `commit_unix_ms: u64` (`Clock`). Der Store führt einen kompakten `TimeIndex` (beim Flush persistiert, Tail per Replay rekonstruiert), der `as_of` und TTL via `partition_point` deterministisch in `CommitSeq` übersetzt (`T-15`).
  2. **`CollectionName` (`Audit F-14`):** Einziger validierter Newtype in `contextra-types` (`1..=64` ASCII `[a-zA-Z0-9_-]`, nicht leer, kein führendes `_` für Nutzernamen), einheitlich genutzt in Engine, Store, Erasure, MCP, CLI und GUI (`F1.3`/`F3.1`).
  3. **Build-, Arch- & Test-Gates (`Audit F-17`, `F-20`, `F-22`, `F-26`, `F-28`, `F-29`, `F7`, `F8`, `BX-10/13/16/18`, `D7`):**
     - `[profile.bench]` behält `overflow-checks = true` wie `[profile.release]` (`F0.5`/`F1.1`).
     - `tests/arch` prüft neben `[dependencies]` auch `[build-dependencies]` und `benchmarks/` (`WP-ARCH-02`).
     - Jedes `#[ignore]` trägt zwingend `#[ignore = "<WP-ID>: <Grund>"]` mit Zähler-Gate (Ziel 0 bei `F4.1`); Root-`euid == 0`-Guard auf `chmod 0444`-Seal-Tests (`F1.4`); CI-Ablaufdatum-Check auf temporäre `deny.toml`-Einträge (`F0.5`); tote Krypto-Pfade aus `mutants-guarantees.toml` entfernen (`F1.7`).
     - Stumme `REVIEW-PASS`-Kommentare löschen (`F1.1`); feste Nutzerpfade `/home/freddy/…` in `tools/local-llm` durch `CARGO_MANIFEST_DIR`/Argument ersetzen und in Evidenz-Exporten anonymisieren (`F0.5`/`F2.5`); Rest-`mlock`-Sonde aus `sys_bench` entfernen (`D-30`).
     - `competitive_kv` Mixed-Workload auf feste Batch-Granularität deckeln, identisch zwischen Contextra und `redb` (`F0.5`/`F3.2`).
     - `D7`: Die 4 realen Defektklassen aus `ad9f3cd99:crates/contextra-db/tests/` (`drop_collection`-Reste, Dimensions-Mismatch, Snapshot-Isolation, Orphan-Recovery) werden in `V0` gezielt nach `crates/contextra/tests/` übernommen; reine Fassaden-Dubletten entfallen.

---

## 1e. Errata (Wortlaut)

**Erratum `E-34` (2026-12-01, Basis `HEAD 7e17f1b58`):**
- **Belege am Code:** `crates/contextra-store/src/erasure/mod.rs:293-1764` (`StoreErasureKernel` vollständig implementiert), `crates/contextra-store/src/erasure/gate.rs:410-453` (`StoreGate` mit `~1 ns` `AtomicBool::load(Acquire)`-Fast-Path), `crates/contextra-store/src/erasure/journal.rs:1070-1115` (`Journal::open` mit 8-MiB-Vorab-Allokation → auf lazy/≤ 64 KiB umzustellen), `crates/contextra-store/src/erasure/purge_lsm.rs:714-802` (`KernelStoreScanner` mit `K-51`-Scope-Defekt), `crates/contextra-engine/src/erasure/driver.rs:1-544` (resumable Saga ohne Locks über Layer-Calls), `crates/contextra-engine/src/contextra_impl/lifecycle.rs:129-137` (`LayerRegistry::default()` leer), `crates/contextra/tests/deletion_e2e.rs:62-164` (`test_tdel_1` 60s-Timeout durch `K-51`, `test_tdel_3` `BLOCKED`-Scheintest).
- **Verifikation:** `cargo test -p contextra-store --lib erasure::` (14/14 PASS) und `cargo test -p contextra-store --test core erasure_` (12/12 PASS) belegen die Funktionsfähigkeit des Store-Kerns; `D-34` wird daher auf den Rückbau des unverdrahteten Compliance-/Scrub-/Alt-Purger-Mantels präzisiert, während der schlanke Löschketten-Kern erhalten bleibt und in `R0.3a` fertig verdrahtet wird.

**Erratum `E-43` (2026-12-02, Basis `HEAD ffd75a6b0`, Evidenz `evidence/bench-20261202T011303Z-b792f7f32/`) — Performance-Härtung (`D-38`…`D-45`):**
- **Belege am Code:** `crates/contextra-rank/src/fusion/rrf.rs:41-107` (String-/HashMap-Fusion, Vollsortierung; 2×10k = 11,46 ms), `crates/contextra-mvcc/src/ssi.rs:912,947,982,1041-1044` + `seq_log.rs:463-483` (SSI-Validierung `O(R·Historie)`), `crates/contextra-store/src/sstable/bloom.rs:90-91` (BLAKE3 je Bloom-Probe), `crates/contextra-store/src/sstable/reader.rs:789-799,881-896` (`spawn_blocking` je Blocklesevorgang; ungecachter Punktzugriff 9,4 µs), `crates/contextra-vector/src/hnsw/core_search.rs:79-84,173-176` + `partial_rebuild.rs:54` (Write-Lock und Allokationen im Suchpfad), `crates/contextra-vector/benches/hnsw_delete_search_bench.rs:29-36,105` (Recall nur auf Zufallsdaten), `crates/contextra-engine/src/collection/search/hybrid/query.rs:103,143,158,171` (sequenzielle Signale, `len()` je Query), `crates/contextra-checkpoint/benches/checkpoint_bench.rs:143-165` (wachsender Zustand), `crates/contextra-graph/src/csr/inner/mod.rs:170-175` (Deep-Clone).
- **Normänderungen:** (1) §6.1 — die Hash-Wahl „FNV-1a / fester `ahash`-Seed“ wird durch **XXH3-64** (`twox-hash`, Seed 0) ersetzt (`D-41`). (2) §6.2/§3.2-Format-Liste — SSTable **V5** (= V4 + Footer-Byte `bloom_hash_id`) mit Reader-Kompatibilität V3/V4/V5 (Regel 3, `D-41`). (3) §6.4 — `StorageEngine::multi_get_at` (additiv, Default-Implementierung) (`D-42`). (4) §7.3 — HNSW-Suchpfad inkl. Telemetrie lesend; das `0,514`-Recall-Gate aus der Crate-Doku entfällt zugunsten der Gates aus `D-43`. (5) §8.3 — die Abnahmetabelle wird um die R1-Gates aus `D-39`…`D-45` ergänzt; bestehende Schwellen bleiben als Mindestanforderung gültig, die `E-43`-Schwellen sind die Zielwerte für `R4.1`.
- **Verifikation:** statische Code-Lesung + Auswertung `bench_results.csv`; es wurde **kein** `cargo`-Lauf für `E-43` ausgeführt. Jede Entscheidung wird in ihrem Arbeitspaket rot-vor-grün mit dem genannten Gate nachgewiesen.

**Erratum `E-44` (2026-12-03, Basis `HEAD 3d61081cb`) — Loom-Cfg der Sync-Fassade (`D-02`, `B-06`):**
- **Beleg:** Unter globalem `RUSTFLAGS="--cfg loom"` schaltet `tokio` in seinen eigenen Loom-Modus und bricht mit `error[E0432]: unresolved import crate::sync::AtomicWaker` ab (`tokio-1.54.1/src/task/local.rs:9`; `evidence/bench-20261202T011303Z-b792f7f32/results.csv:106`, `logs/104_loom__mvcc.log`; am 2026-12-03 reproduziert).
- **Normänderung:** `contextra-sync` und `contextra-mvcc` schalten auf das eigene Cfg **`contextra_loom`** (`RUSTFLAGS="--cfg contextra_loom"`). Dies präzisiert `D-02` („`cfg(loom)`“), die Loom-Zeile in §3.1 und jede Nennung von `--cfg loom` für diese beiden Crates (§8.1, `crates/contextra-mvcc/{AGENTS,SPEC}.md` `DEC-04`).
- **Nicht umfasst:** `store`, `engine`, `vector`, `testkit` und `db` behalten ihre crate-eigenen `cfg(loom)`-Pfade, bis ihre Pakete migrieren; `check-cfg` führt beide Namen, der Runner wählt das Cfg je Crate.

**Erratum `E-45` (2026-12-03, Basis `HEAD 5e6017a09`) — Commit-Register mit Per-Key-Historie (`D-40`):**
- **Beleg:** Mit dem in `D-40` genannten Modell `exact: BTreeMap<Key, u64>` geht beim Überschreiben die ältere Sequenz verloren; `forget_range` des jüngeren Commits erzeugte dann einen False Negative (`INV-MVCC-SSI-1`). Die bisherige Rekonstruktion durchsuchte ältere Buckets linear (`crates/contextra-mvcc/src/ssi.rs:424-439` am `HEAD e0888142e`; `D-40` verbietet Historien-Scans). Test `forget_range_keeps_older_commit_of_same_key`, `tests/ssi_forget_oracle.rs`.
- **Normänderung:** `exact: BTreeMap<Bytes, VecDeque<u64>>` (alle ungeprunten Sequenzen je Key), Index `by_seq: BTreeMap<u64, Vec<Bytes>>`, `coarse_by_seq: BTreeMap<u64, {seq_lo, Vec<Bytes>}>`. Die Kapazität zählt `(Key, Sequenz)`-Paare plus Präfixe. `forget_range` und Prune bleiben `O(R · log K)`.

**Erratum `E-46` (2026-12-03, Basis `HEAD b739c6ab0`) — MSA v4.0 / Rev. 8 (`D-46`…`D-64`):**
- **Belege am Code:** `crates/contextra-mcp/src/config.rs` (`create_embedding_provider`: nur `mock` unter `test`/`test-utils`; Startversuch des Binaries Exit 1 bei leer, `none`, `ollama`, `onnx`, `mock`); `crates/contextra-mcp/src/server_tools.rs` (Chunks als `{id}:chunk:{i}`, je Chunk ein `insert`) gegen `crates/contextra-mcp/src/tools_crud.rs` (`handle_delete` → `col.delete(id)`) und `crates/contextra-engine/src/collection/crud/delete.rs` (genau ein Schlüssel); `crates/contextra-crypto/src/crypto.rs:99-120` (HKDF direkt aus Passphrase); `.github/workflows/ci.yml` (nur `ubuntu-latest`).
- **Normänderungen:** Produktdefinition `docs/SPEC.md` §1; neue Crates `contextra-ingest`, `contextra-cli`, Umbenennung `contextra-infer-ollama` → `contextra-infer-http` (§3.1; `capabilities.toml` folgt im jeweiligen WP, Regel 2); neue Fehlervarianten R-6; neue Persistenzformate Dokument-Manifest, Ingest-Fortschritt, Fingerprint, `keys.hdr` (Regel 3); Plan R0–R4 → F0–F4; `D-32` (Ingest-Teil) ersetzt durch `D-50`; `D-29` präzisiert durch `D-63`; `D-10` präzisiert durch `D-57`; `D-45`-Graph-Gates nur für Feature `graph`.
- **Verifikation:** Build und Start des MCP-Binaries ausgeführt; alles Übrige statisch gelesen. Kein Test- oder Benchmark-Lauf für E-46.

**Erratum `E-47` (2026-12-03, Basis `HEAD ce8ccd9e7`) — Lokale Oberfläche (`D-65`):** Wortlaut und Belege in `docs/SPEC.md` Anhang A. Verifikation: Crate-Tests, Clippy für `gui`/`cli` und `tests/arch` ausgeführt; `cargo deny check` grün, mit `--all-features` rot (`E7`); keine GUI mit Fenster gestartet.

**Erratum `E-50` (2026-12-05, Basis `HEAD ad9f3cd99`) — Rev. 9 / MSA v4.1, vertikale Verschmelzung (`D-66`…`D-77`):**
- **Belege am Code:** `crates/contextra-engine/src/transaction/db_transaction_commit.rs:224-385` (vier durable Commits, Saga), `crates/contextra-engine/src/transaction/compensating_actions.rs:255-330` (löschende Kompensation), `crates/contextra-vector/src/hnsw/vector_index_impl.rs:289-307,346-351` und `crates/contextra-vector/src/hnsw/seq_log.rs:194-211` (TxId als Sichtbarkeit, Vollscan je Kandidat), `crates/contextra-store/src/lsm/ops/write.rs:597-598` (Sequenz je Operation), `crates/contextra-engine/src/collection/mod.rs:81-101,579-609` (JSON-Embedding, Neuaufbau beim Öffnen), `crates/contextra-vector/src/hnsw/types.rs:600-604,795-801,1190-1212` (Persistenz ohne Produktionsaufrufer), `crates/contextra-mcp/src/server_tools.rs:306` (Commit je Chunk).
- **Normänderungen:** `docs/SPEC.md` §3.1 (Graph optional in `engine`), §5.1 (Chunk-Identität), §5.2 (Löschen = `Retire` des Slots), §6.1 (ersetzt `D-60`), §6.3 (Batch-Frame), neuer §6.9 (Commit- und Sichtbarkeitsmodell), §6.7 (Checkpoint ohne Index-Neuaufbau), §8.2–§8.4 (`QueryScope`, Flat-Grundpfad, Text-Segmente), §10.2/§10.3 (neue Gates), §11 (Phase V). Neue Persistenzformate (Batch-Frame, `r:{slot}`, Vektor-/Text-Segmente, Sichtbarkeitstabelle, Manifest-Eintrag mit `applied_seq`) mit Migration, Fixture und Kompatibilitätstest.
- **Verifikation:** statisch; kein Build-, Test- oder Benchmark-Lauf. Die Wirkungsaussagen zu `A-01`, `A-02`, `A-07` sind Herleitungen und werden in `V0` durch rote Tests bestätigt oder widerlegt.

**Erratum `E-53` (2026-12-05, Basis `HEAD cc648ddad`) — Semantik von `SUPERSEDES`:** Wortlaut in `docs/SPEC.md` §8.7 und Anhang A. Ersetzung ist Korpus-Eigenschaft unter `seq` und wirkt vor dem Top-k; Löschen der Quelle belebt das Ziel nicht; Sichtrechte der Quelle zählen nicht, die Mandantengrenze schon.

**Erratum `E-54` (2026-12-07, Basis `HEAD 55e121e26`) — MSA v4.2 / Rev. 10, finale Architektur-, Durability- und Konsistenz-Entscheidungen (`D-79`…`D-87`):** Wortlaut und vollständige Belegliste in `docs/SPEC.md` Anhang A. Verifikation: `cargo test -p contextra-mvcc --locked m7_full_register_does_not_reject_disjoint_transactions` grün (1/1, 0.00 s); übrige Belege direkt am `HEAD 55e121e26` gelesen.

## 2. Prüfaufträge (PA) – Ergebnisse

Legende: ✔ Code (gelesen) · ✔ Lauf (ausgeführt) · ▷ Lauf nötig (Konsequenz ist festgelegt).

| ID | Ergebnis | Klasse | Folge |
| --- | --- | --- | --- |
| PA-01 | Seal-Test unter Root nicht ausführbar | ▷ | grün als Nicht-Root ⇒ kein Fix; rot ⇒ Fix in S1 (unverändert) |
| PA-02 | Test `manifest_rollover_keeps_wal_hwm_and_dead_sstables` (`manifest/tests.rs:134`) und `wal_hwm`-Roundtrip (`:60`) **existieren** | ✔ Code / ▷ grün | F1 erledigt, sobald grün |
| PA-03 | `store/tests/loom_catalog_publish.rs` modelliert Flush, Compaction **und Rollover**, prüft aber nur ein **Modell** (B6) | ✔ Code | F2 für das Modell erledigt; Echtcode-Nachweis über D-02 |
| PA-04 | `rollover.rs`: `rename_attempted` ⇒ Poison bei jedem Fehler ab `rename` (inkl. `sync_dir`, Reopen) | ✔ Code | **F4 erledigt** |
| PA-05 | `wal/mod.rs:850` kürzt Torn-Tail beim Öffnen (`wal.truncate`) | ✔ Code | **F5 erledigt; in `V3` durch `D-81` (3-Wege-Klassifikation) präzisiert** |
| PA-06 | `manifest/core.rs:75,94,263`: leere Datei ⇒ leer; < 5 Byte nur Magic-Präfix ⇒ Neu-Init; Nicht-Präfix ⇒ Fehler | ✔ Code | **F6 erledigt**; Test „1–4 Byte“ ergänzen |
| PA-07 | `compaction.rs:203` `manifest.append_batch` **vor** `sstables.write()` (`:208`) | ✔ Code | **F9 erledigt** (außerhalb) |
| PA-08 | `VfsFile` hat `read_at`, `write_at`, `append`, `set_len`, `len`, `sync_data`, `sync_all` | ✔ Code | Port unverändert; Fehlendes nur additiv |
| PA-09 | Produktives `tokio::fs`: `wal/mod.rs:66` (Shim), `lsm/engine.rs:403,468,484`, `scanner/wal.rs:71,92`, `scanner/sstable.rs:80,148` (`fsync.rs:43` Test, `io_seam.rs` Kommentar) | ✔ Code | **mit WAL-Writer-Aktor/`StoreIo` in `V3` erledigt** |
| PA-10/11/12/13/18 | wie SPEC Anhang C | ✔ Code | unverändert |
| PA-14 | siehe D-20 | ✔ Code | Pflichttest ergänzen |
| PA-15 | Nur 2 Dateien der Engine referenzieren `TenantScopedStorage` | ✔ Code (indiz) | **Annahme B:** Pfade nachziehen, Test je Pfad (WP-E) |
| PA-16 | siehe D-18 | ✔ Code | Feld bleibt |
| PA-17 | siehe D-19 | ✔ Code | Migration |
| PA-19 | Build/Test/Clippy/Deny + 3 `#[ignore]` | ▷ | **ersetzt durch `-F`-Clippy-Integritätsgate (`D-85`)** |
| PA-20 | siehe D-17 | ✔ Code | Regel präzisiert |
| PA-21 | `python3 tools/erasure_gates.py`: **487 Dateien, 1 Verstoß, 29 Altlasten**; Verstoß: `crates/contextra-crypto/src/dek.rs` hat Baseline-Eintrag `G-2 … 1`, aber 0 Funde | ✔ Lauf | **Baseline senken** (Eintrag streichen, nie erhöhen); bis dahin ist das Gate rot |
| PA-23 | Re-Verifikation nach Pull auf `b6c2716` (29.11.2026): K-33 (`mod.rs:394`, `recovery.rs:288`), K-45 (`driver.rs:175`), K-46 (`driver.rs:127,335,339`), K-49 (`driver.rs:106–113`) bestätigt; A-4 im Kernel implementiert (`mod.rs:313,1187`); `erasure_gates.py` ⇒ 495 Dateien, 0 Verstöße, 28 Altlasten (PA-21 erledigt) | ✔ Code, ✔ Lauf | SPEC Rev. 4; K-61…K-64; Nichts wurde mit `cargo` gebaut oder getestet |
| PA-22 | `TST-STORE-SST-3`, `TST-VEC-CB-1`, `TST-MCP-CUR-1`, `TST-STORE-LOCK-1` | ▷ | rot ⇒ WP in §9 ergänzen |
| PA-24 | Braucht die Engine nach `D-67`/`D-68` noch SSI, oder genügt Snapshot-Isolation mit First-Committer-Wins auf dem Dokument-Manifest? | ◆ entschieden (`D-83`) | `PA-24`-Test in `V0` belegt Ghost-Chunk-Anomalie ohne Konfliktprüfung; in `V3` ersetzt `O(1)` Dokument-Manifest-FCW das SSI-Modul vollständig, SSI wird gelöscht, `F1.0` entfällt |

---

## 3. Korrekturen an den Eingangsdokumenten (aufgefallen beim Gegenlesen)

| # | Widerspruch | Auflösung |
| --- | --- | --- |
| W-1 | Plan §6.2/§12.1 und Analyse 0.3: Löschsemantik „offen“ ↔ SPEC §5.2 ADR A/F „entschieden“ | D-01 (Option A) |
| W-2 | Plan „Compliance“ ↔ SPEC „Regulated“ gleichgesetzt | getrennte Achsen, D-01, E-36 |
| W-3 | SPEC §5.1 nennt Profil *Embedded* ↔ Code hat nur `Standard`, `Regulated` | D-16, E-35 |
| W-4 | Store-Spec: CRC32C/`crc32c` ↔ SPEC E-11 und Code: `crc32fast`/IEEE | D-09 |
| W-5 | SPEC §6.2 F3 nennt `lsm/engine.rs:398,463,479` ↔ Klon: `:403,468,484` | PA-09 |
| W-6 | Vector §5.3/§7 „Entscheidung nach Benchmark“ ↔ SPEC E-18 | D-12, D-15 |
| W-7 | Store K5: „kein neuer ADR“ ↔ Plan §12.1 „offen“ | Plan zurückgeschrieben |
| W-8 | SPEC E-16 und E-22 mit `[?]` | D-10, D-11 |
| W-9 | `DirSyncUnavailable` als Entscheidung geführt, im Code nicht vorhanden | D-10, Arbeitspaket V2 |
| W-10 | PA-21: Baseline `dek.rs` veraltet, Gate rot | PA-21, E-37 |
| W-11 | `SPEC` §6.9 Slot-Vergabe in Schritt 1 ↔ `D-70` `HNSW([0, covered)) ∪ Flat(tail)` & `D-69` unveränderliche Segmente | `D-79` (Slot-Vergabe + FCW erst in Schritt 2) |
| W-12 | Entwurf `pin()` Dekker-Race / `read.rs` ungelocktes `last_applied_seq` ↔ Snapshot-Treue | `D-79` (`visible.load` in `active.lock()`) |
| W-13 | Aufrufer-Leader-Abbruch nach `fsync` (`write.rs:1109`) ↔ Abbruchsicherheit | `D-80` (WAL-Writer-Aktor → Applier-Task) |
| W-14 | `SPEC` §6.3 „`MFW4` nicht implementiert“ & verschlüsseltes `MFW3` (per-Op) ↔ `wal/v4.rs` (`MFW4`) & Phase-V-Batch-Frame (`D-63`/`D-67`) | `D-81` (`MFW5` Klartext + AEAD-verkettet) |
| W-15 | `D-57` Windows Tier 1 (`sync_dir ⇒ Err`) ↔ `flusher.rs:108`/`durable.rs:167` Self-Poisoning | `D-84` (`Result<DirSyncStatus>`) |
| W-16 | Entwurf `VisTable` mit `arc-swap` ↔ `D-15` / `contextra-sync/API.md` | `D-79` (`OnceLock`-Page-Array, `NEVER`-Init) |
| W-17 | `E-52` entfernt `contextra-infer-onnx` und `contextra-db` ↔ verbliebene Verweise in `SPEC` §3.1/§4/§7.1/§8.2/§11 & `D-64`/`D-77` | `D-85` |
| W-18 | `D-65` offene Punkte `E1`/`E2`/`E3`/`P12`/`E7`/`G.3` ↔ `P5`/`R-7` (`deny.toml` 0 Advisory-Ausnahmen) | `D-85` (GUI nach 1.0, `E1`/`G.3` verworfen) |
| W-19 | `SPEC` §5.1 `chunk_ids` & automatische Migration im `open()` ↔ §6.9 `chunk_slots` & `E6`/`E7` | `D-81` (`chunk_slots`, explizites `contextra migrate`) |
| W-20 | Leeres Feature `encryption-at-rest` schaltet 8 Krypto-Tests ab; Python-Panic-Scanner Blindfleck ↔ `R-1`/`P5` | `D-85` (Feature entfernen + `-F`-Clippy-Gate) |
| W-21 | Nacktes `r:{slot}` & unqualifizierte `MFW5`-Ops kollidieren über Collections; Ring-1-Store mutiert Ring-3-Sichten ↔ `capabilities.toml` | `D-86` (`t:{tenant}:c:{col_id}:r:{slot_be32}`, Ring-0-Port `CommitApplier`) |
| W-22 | `compact()`-Slot-Renummerierung ohne Manifest-Remap & Leser-Generationen ↔ `DocumentManifest.chunk_slots` & `Snapshot` | `D-86` (`GenerationId` + zweiphasiges `CompactCutover`) |
| W-23 | Degradierte `pending`-Embeddings ohne Vektor ↔ unveränderliche Vektorsegmente & `Flat([covered, next_slot))` | `D-86` (`has_vector`-Bitmap + append-only Nachhol-Batch) |
| W-24 | `erase(..., Purged)` ohne WAL-Rotation/Segment-Neuschrieb & ohne `get()`-G1-Check ↔ `T-DEL-1` (`D-34`) | `D-86` (G1 auf allen Lesewegen, G3 inkl. WAL-Unlink & Segment-Rewrite) |
| W-25 | Crate-`PLAN.md`s (`store`, `crypto`, `mvcc`, `cli`, `mcp`, `gui`, `ports`, `types`) führten noch `MFW4`-Batch, `onnx`, `PA-24` offen, `E7` offen | Synchronisiert auf Rev. 10 (`D-79`…`D-87`) |

---

## 4. Verbindlicher Umsetzungsplan

Der verbindliche Plan ist [`docs/SPEC.md` §11](SPEC.md) (Phasen `V`, `F0`–`F4`; `D-47`, `D-76`). Die Pakete `R0.1`…`R4.1` aus Rev. 7 bleiben als Arbeitspakete innerhalb dieser Phasen erhalten.
