# Contextra – Entscheidungsregister Rev. 7 (Synchronisiert mit MSA v3.2 + Erratum `E-43`)

**Stand:** 2026-12-02 · **Basis:** `main` HEAD `ffd75a6b0` (Rev. 7: `D-38`…`D-45`, Benchmark-Evidenz `evidence/bench-20261202T011303Z-b792f7f32/`); Rev. 6 auf `7e17f1b58` · **Rolle:** Principal Rust Engineer · **Geltung:** normativ (Rang 2 nach `docs/SPEC.md` MSA v3.2); bei Widerspruch gilt `docs/SPEC.md` v3.2 inkl. Anhang A (`E-43`).

> **Verifikationsgrenze (unverändert ehrlich).** Für die vorherige Basis (`a4dfa1e79`) wurden der Klon statisch gelesen (`grep`, `sed`, Typdefinitionen) und `python3 tools/erasure_gates.py` ausgeführt. Für **Rev. 6 (`D-34` / Erratum `E-34`) am `HEAD 7e17f1b58`** wurden zusätzlich `python3 tools/erasure_gates.py` (605 Dateien, 0 Verstöße, 28 Altlasten) sowie gezielte `cargo test`-Läufe der Löschkette ausgeführt (`contextra-store --lib erasure::` 14/14 PASS, `contextra-store --test core erasure_` 12/12 PASS, `contextra-engine --lib erasure::` 1/1 PASS, `contextra-engine --test tx_recovery_and_erasure` 6/6 PASS, `contextra --test deletion_e2e` 2/3 mit reproduziertem 60s-Timeout `K-51` in `test_tdel_1_canary_bytes_erased_after_erase_purged`). Ein vollständiger `--workspace`-Lauf steht für die R0-Pakete weiterhin aus. Jede Aussage trägt deshalb eine Evidenzklasse:
> **✔ Code** am Klon gelesen · **✔ Lauf** ausgeführt · **◆ Entscheidung** Festlegung ohne Messbedarf · **▷ Abnahme** Entscheidung steht, ein Lauf bestätigt nur die Abnahmekriterien.
> „Offen“ heißt ab jetzt ausschließlich: *Entscheidung getroffen, Ausführung steht aus*. Es gibt keine ungeklärte Fachfrage mehr.

**Namensraum.** `D-xx` bezeichnet ausschließlich Einträge dieses Registers; es ist **nicht** das `D-06` aus der Konzeptquelle (SPEC ADR A „revidiert D-06“) und nicht `V-D6` des Vectors.

**Leseregel.** §1 = D-01…D-26, §1b = D-27…D-37. §2 = Prüfaufträge PA-xx mit Ergebnis. §3 = Korrekturen an den Eingangsdokumenten. §4 = Verweis auf den Umsetzungsplan.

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

**Entscheidung.** E9 bleibt für *Standard* opt-in, wird für *Regulated* aber Pflicht und liegt vor dessen Auslieferung. Begründung: ohne Krypto-Löschung gibt es für Klartext-Medien keine belastbare Aussage jenseits des Dateisystems. Empfehlung an den Produkt-Owner: *Regulated* ohne verschlüsselte Medien startet nicht. **Freigabe durch den Owner steht aus.**

### D-25 Scrub über Port statt Kante `store → durable-fs` (K-61) ◆
**Status (Rev. 6 / MSA v3.2):** **SUPERSEDED durch D-34** (`MediaScrub`-Port entfällt; `contextra-durable-fs` wird nach `D-27` entfernt).

**Entscheidung (Vorschlag, ändert ADR B nur in der Ausführung).** Neuer Port `MediaScrub` in `ports`; Adapter in `engine`/`contextra` nutzt `durable-fs::scrub`. Reihenfolge je Datei in `PendingDelete`: Eintrag persistieren ⇒ Scrub ⇒ `fsync` ⇒ `remove_file` ⇒ `sync_dir`. Scrub-Fehler ⇒ Eintrag bleibt, Retry; nach `pending_retry_limit` ⇒ `MediaResidue`. Damit entfällt die nach §3.2 Regel 3 eintragspflichtige Kante. **Freigabe durch den Owner steht aus.**

### D-26 Group-Commit hält `commit_mutex` über I/O (WP-2, Option B) ◆ ✔ Lauf

**Status (Rev. 5 / MSA v3.1): ABGESCHLOSSEN.** Option B (`commit_mutex` über `fsync`) wird mit WP-2B Stufe 1 (`Wal::next_wal_seq`) dauerhaft akzeptiert, solange Multi-Writer-Batching auf echtem Blockmedium ≥ 20 Commits/`fsync` liefert (`evidence/2026-12-01-store-commit-durchsatz/` belegt 25,6 Commits/`fsync`). Kein `CommitOrderGate` ohne nachgewiesenen Multi-Writer-Engpass; der Test `commit_tests.rs:391` wird entsprechend seinem realen Verhalten ehrlich umbenannt/bereinigt (`AGENTS.md` Regel 9).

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
Rund 4.350 LOC (~67 % von `src/`) ohne Produktionsaufrufer (`deletion_proof/`, `kv_shredding.rs`, `revocation_log.rs`, `audit_chain.rs`, `ed25519_proof.rs`, `aead.rs`, `dek.rs`, `secret.rs`, `erasure_root.rs`, `anti_tamper::Blake3Chain`, ungenutzte `wal_crypto`-Stubs, `argon2`-Pfad) werden entfernt. Es bleiben ausschließlich `KeyManager` (AES-256-GCM-SIV), `WalHmac` (nur für verschlüsselte `MFW3`-WALs) sowie die schlanken ~30-LOC-Helfer `hkdf_expand` und `ledger_mac` (auf Basis `hkdf`/`hmac`/`sha2`) für `StoreErasureKernel`. Damit entfallen `ed25519-dalek` / `curve25519-dalek` (**löst `RUSTSEC-2026-0620`**), `lru`, `argon2`, `regex`, `bincode`, `serde_json`, `blake3`, `parking_lot`, `ahash` sowie `default = ["legacy-erasure", "test-utils"]`.

### D-30 Entfernung ungenutzter `vault.rs` / `mlock.rs` / `volatile_vault.rs` ◆ ✔ Code
`crates/contextra-sys/src/{vault.rs, mlock.rs}` (603 LOC) und `crates/contextra-db/src/volatile_vault.rs` (592 LOC) haben 0 Produktionsaufrufer und werden ersatzlos gelöscht.

### D-31 Entfernung `LicenseGate` / `FeatureRing` & `WAL_V4_HEADER` (`MFW4`) ◆ ✔ Code
`ports/src/license.rs`, `ports/src/plugin.rs`, `PerformanceProfile`, `CollectionProfile`/`DeploymentTier`, `AuthorizedRing` und `OpenFastGate` (`builder.rs:374-377`) werden entfernt. `DurabilityMode` hat exakt drei Varianten:
1. `Synced` (Default): unverschlüsselt `WAL_V4_HEADER = *b"MFW4"` (`len:u32le | crc32:u32le | seq_no:u64le | op_type:u8 | tx_id:u64le | ...`, spart 64 B/Eintrag, kein `Wal::last_hmac`/SHA-256) mit `fsync` je Batch; verschlüsselt weiterhin `MFW3` (AES-256-GCM-SIV + HMAC-SHA256). Replay liest `MFW2`, `MFW3`, `MFW4`.
2. `Buffered`: wie `Synced`, ohne `fsync` pro Commit (`flush()`/`close()` erzwingen `fsync`).
3. `MemoryOnly`: kein WAL-Handle, kein `prepare_batch`, reine MemTable-Ausführung.

### D-32 Umgang mit den 3 verwaisten Crates (`infer-ollama`, `infer-onnx`, `ingest`) ◆ ✔ Code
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
- **Gate (R1).** Graph: `binary_edge_insert` ≤ **1,5 µs/Kante** amortisiert (20k/60k), `hyperedge_2ary_insert` ≤ **5 µs/Kante** (5k/15k); Text: `bm25_query_3terms` p50 ≤ **1 ms** bei 100k Docs (WAND, warmer Cache), `analyzer_pipeline_short_de` ≤ **2,5 µs**; Checkpoint: `create_checkpoint` (In-Memory-Storage, konstanter Zustand) 1 KB ≤ **100 µs**, 100 KB ≤ **1,5 ms**; `restore_checkpoint` misst einen echten Restore inkl. Index-Rebuild-Vertrag (`S-07`) und wird als Durchsatz (Docs/s) berichtet.

## 2. Prüfaufträge (PA) – Ergebnisse

Legende: ✔ Code (gelesen) · ✔ Lauf (ausgeführt) · ▷ Lauf nötig (Konsequenz ist festgelegt).

| ID | Ergebnis | Klasse | Folge |
| --- | --- | --- | --- |
| PA-01 | Seal-Test unter Root nicht ausführbar | ▷ | grün als Nicht-Root ⇒ kein Fix; rot ⇒ Fix in S1 (unverändert) |
| PA-02 | Test `manifest_rollover_keeps_wal_hwm_and_dead_sstables` (`manifest/tests.rs:134`) und `wal_hwm`-Roundtrip (`:60`) **existieren** | ✔ Code / ▷ grün | F1 erledigt, sobald grün |
| PA-03 | `store/tests/loom_catalog_publish.rs` modelliert Flush, Compaction **und Rollover**, prüft aber nur ein **Modell** (B6) | ✔ Code | F2 für das Modell erledigt; Echtcode-Nachweis über D-02 |
| PA-04 | `rollover.rs`: `rename_attempted` ⇒ Poison bei jedem Fehler ab `rename` (inkl. `sync_dir`, Reopen) | ✔ Code | **F4 erledigt** |
| PA-05 | `wal/mod.rs:850` kürzt Torn-Tail beim Öffnen (`wal.truncate`) | ✔ Code | **F5 erledigt** |
| PA-06 | `manifest/core.rs:75,94,263`: leere Datei ⇒ leer; < 5 Byte nur Magic-Präfix ⇒ Neu-Init; Nicht-Präfix ⇒ Fehler | ✔ Code | **F6 erledigt**; Test „1–4 Byte“ ergänzen |
| PA-07 | `compaction.rs:203` `manifest.append_batch` **vor** `sstables.write()` (`:208`) | ✔ Code | **F9 erledigt** (außerhalb) |
| PA-08 | `VfsFile` hat `read_at`, `write_at`, `append`, `set_len`, `len`, `sync_data`, `sync_all` | ✔ Code | Port unverändert; Fehlendes nur additiv |
| PA-09 | Produktives `tokio::fs`: `wal/mod.rs:66` (Shim), `lsm/engine.rs:403,468,484`, `scanner/wal.rs:71,92`, `scanner/sstable.rs:80,148` (`fsync.rs:43` Test, `io_seam.rs` Kommentar) | ✔ Code | **WP-S1 offen**, Zeilenliste präzisiert |
| PA-10/11/12/13/18 | wie SPEC Anhang C | ✔ Code | unverändert |
| PA-14 | siehe D-20 | ✔ Code | Pflichttest ergänzen |
| PA-15 | Nur 2 Dateien der Engine referenzieren `TenantScopedStorage` | ✔ Code (indiz) | **Annahme B:** Pfade nachziehen, Test je Pfad (WP-E) |
| PA-16 | siehe D-18 | ✔ Code | Feld bleibt |
| PA-17 | siehe D-19 | ✔ Code | Migration |
| PA-19 | Build/Test/Clippy/Deny + 3 `#[ignore]` | ▷ | Baseline nicht bestätigt |
| PA-20 | siehe D-17 | ✔ Code | Regel präzisiert |
| PA-21 | `python3 tools/erasure_gates.py`: **487 Dateien, 1 Verstoß, 29 Altlasten**; Verstoß: `crates/contextra-crypto/src/dek.rs` hat Baseline-Eintrag `G-2 … 1`, aber 0 Funde | ✔ Lauf | **Baseline senken** (Eintrag streichen, nie erhöhen); bis dahin ist das Gate rot |
| PA-23 | Re-Verifikation nach Pull auf `b6c2716` (29.11.2026): K-33 (`mod.rs:394`, `recovery.rs:288`), K-45 (`driver.rs:175`), K-46 (`driver.rs:127,335,339`), K-49 (`driver.rs:106–113`) bestätigt; A-4 im Kernel implementiert (`mod.rs:313,1187`); `erasure_gates.py` ⇒ 495 Dateien, 0 Verstöße, 28 Altlasten (PA-21 erledigt) | ✔ Code, ✔ Lauf | SPEC Rev. 4; K-61…K-64; Nichts wurde mit `cargo` gebaut oder getestet |
| PA-22 | `TST-STORE-SST-3`, `TST-VEC-CB-1`, `TST-MCP-CUR-1`, `TST-STORE-LOCK-1` | ▷ | rot ⇒ WP in §9 ergänzen |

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

---

## 4. Verbindlicher Umsetzungsplan

Die alte Folgearbeiten-Tabelle aus Rev. 3 (Nr. 1–11) ist vollständig durch den abhängigkeitsgeordneten Arbeitsplan **`R0.1` bis `R4.1`** (14 fokussierte Arbeitspakete) in [`docs/SPEC.md` §9](SPEC.md) ersetzt.
