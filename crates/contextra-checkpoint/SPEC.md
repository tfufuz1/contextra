# SPEC.md — `contextra-checkpoint`: interne Architektur

> Stand: 2026-12-01 (abgeglichen mit `docs/SPEC.md` MSA v3.1, Basis `a46206512` / `a4dfa1e79`). Externe Signaturen: `API.md` (nicht hier duplizieren). Arbeitspakete: `PLAN.md`.
> Rangfolge bleibt `docs/SPEC.md` §2. `DEC-xx` sind Crate-Entscheidungen darunter. Die in `AGENTS.md` früher genannte Detailspezifikation `docs/contextra-checkpoint – Spezifikation (…).md` existiert nicht.

## 1. Entscheidungen (kanonisch)
Format: **P** Problem · **E** Entscheidung · **V** verworfen / Trade-off · **I** Invariante. Status aller: *beschlossen, nicht implementiert*.

### DEC-01 — Kein destruktives `rollback_to_tx`
- **P:** Auf `LsmStorage` löscht der Pfad Checkpoint-Metadaten im Laufzeitzustand und kann die DB unöffenbar machen (EV-01…03). Zugleich verbietet die Barriere `last_tx > target` jedes Zurückdrehen committeter Nutzerdaten: im zulässigen Fall `last_tx == target` gibt es nichts zurückzudrehen.
- **E:** Das Crate ruft `StorageEngine::rollback_to_tx` an keiner Stelle auf. Eine zentrale Funktion `barrier::plan(last, target)`: `last == target` → `Noop`; `last < target` → `DiscardBuffered`; `last > target` → `Refuse`. Anwendung: Guard-Rollback und Orphan-Recovery führen bei `DiscardBuffered` `storage.rollback(target)` aus. Benannter und Port-Restore behandeln `DiscardBuffered` wie `Refuse` (Checkpoint „aus der Zukunft“).
- **V:** (a) Store reparieren und weiter aufrufen: liegt außerhalb des Crates, bleibt als `EXT-01`. (b) Systemschlüssel nach Rollback neu schreiben: nicht atomar, heilt den WAL-Fehler nicht. (c) Barriere entfernen: Datenverlust. **Trade-off:** Time-Travel auf committete Stände ist ausdrücklich nicht verfügbar. Der Verlust an Funktion ist nach Codelage gering, weil die Barriere ihn schon verhindert. Ausnahme ist `Checkpoint::restore` ohne Barriere: dessen Zurückdrehen entfällt bewusst. `DiscardBuffered` verwirft nur den Puffer von genau `target`, nicht weitere offene TxIds.
- **I-1:** `rg "rollback_to_tx\(" src --glob '!**/tests*'` liefert in Produktionscode keinen Treffer. Aufhebung nur durch neue DEC nach `EXT-01`.

### DEC-02 — Ein Restore-Pfad
- **P:** `Checkpoint::restore` umgeht `write_lock`, Barriere und (bis `R0.3a`) `ReadGate` (EV-02).
- **E:** Beide Restore-Eingänge laufen durch `write_lock` → `barrier::plan` (und optional `ReadGate`; `contextra-checkpoint` hat ab `D-34` Rev. 6 keine `CheckpointErasure`-Schicht (`OutOfScopeExternalCopies`), während `ReadGate` für den Store/Engine-Löschkern im Workspace bleibt). `graph_hash` wird nicht verifiziert und so dokumentiert. Für den vollständigen DB-Restore gilt `docs/SPEC.md` §6.5 (`S-07`): `Contextra::restore_checkpoint(id)` setzt `LsmStorage` auf `meta.tx_id` zurück und baut HNSW-, Text- und Graph-Indizes deterministisch neu auf.
- **V:** Port-Methode entfernen: bricht `CheckpointRegistry: Checkpoint`. Hash prüfen: er kodiert nur `last_seq_no` von `take_snapshot`; die Prüfung würde jeden Restore nach weiteren Writes ablehnen.
- **I-2:** Kein Restore-Eingang ohne `write_lock` und Barriere.

### DEC-03 — Eindeutige Checkpoint-TxIds
- **P:** (a) HWM-Write nutzt `INTERNAL_BASE + new_hwm`; dieselbe ID wird später erneut vergeben, beim ersten Block `+99` bei `raw = 99` (EV-11). (b) Zähler je Namespace, TxId-Raum je Storage: zwei Namespaces starten beide bei 0 (EV-10) und teilen sich den `tx_buffer`. (c) Je Öffnen mit Allokation verfallen rund 100 IDs (EV-12) von 1 000 000. (d) Lesefehler und Parsefehler des Zählers werden verschluckt.
- **E:** Neuer Typ `CheckpointTxAllocator` (`tx_alloc.rs`), **einer je `StorageEngine`-Instanz**, injiziert per `open_with_allocator`. Alte Konstruktoren erzeugen einen privaten Allocator mit Vertrag „ein Store je Storage“. Blockreservierung `[a, a+16)`: ID `a` trägt den HWM-Write und wird nie ausgegeben; persistiert wird `a+15`. Globaler Schlüssel `__contextra_checkpoint:tx_hwm`; beim Öffnen `start = max(globaler HWM, Namespace-Alt-HWM, Scan-Max) + 1`. Zähler-Lese-/Parsefehler ⇒ `Err`. Allocator-Lock deckt Persistieren und Vergabe.
- **V:** Prozessglobale Map: verstößt gegen die Instanz-Isolation (ADR-053-Linie). Port-Allocator im Store: sauberer, aber fremdes Crate (`EXT-05`). **Trade-off:** Mehrfach-Store-Nutzer müssen den Allocator teilen; Blockgröße 16 kostet etwa 6-mal mehr HWM-Writes. Alt-HWMs anderer, noch ungeöffneter Namespaces sind nicht aufzählbar: Migration öffnet alle bekannten Namespaces vor dem ersten Schreiben (dokumentierter Schritt, `WP-06`).
- **I-3:** Eine ausgegebene oder für HWM benutzte ID wird je Storage nie erneut benutzt.

### DEC-04 — Schlüsselraum und Bezeichner
- **P:** Name `__sys_tx_counter__` wird akzeptiert (EV-13) und kollidiert mit dem Zähler. Namespace `a:checkpoint:x` erscheint in der Liste von `a` (EV-14). Namespace fließt ungeprüft in einen Dateipfad. README (keine Pfadtrenner, 256 Byte) widerspricht Code (erlaubt, 256 `char`).
- **E:** Schlüsselbau nur in `keys.rs`. Namespace: `validate_identifier` + kein `:`, `/`, `\`, Steuerzeichen. Name: `validate_identifier` + Präfix `__sys_` verboten. Namen dürfen `:`, `/` enthalten (sie sind nie Pfade). Limit: 256 `char`; Code ist maßgeblich. Zähler-Skip per exaktem Schlüsselvergleich statt Suffix.
- **V:** Längenpräfix-Kodierung: Formatmigration ohne Zusatznutzen. **Trade-off:** Namespaces mit `:` oder `/` lassen sich nicht mehr öffnen; im Workspace kein solcher Aufrufer gefunden.
- **I-4:** Prefix-Scan eines gültigen Namespace liefert nur eigene Schlüssel. Das ist Namensraum-Trennung, **keine** Mandanten-Sicherheitsgrenze; die liegt beim injizierten Storage (z. B. `TenantScopedStorage`).

### DEC-05 — Name ist Primärschlüssel
- **P:** `by_seq: u64 → Meta` überschreibt bei gleicher `seq_no`; `get("A")` liefert `B` (EV-04). Überschreiben mit gleicher `seq_no` pinnt doppelt, entpinnt nie. `save_checkpoint` (Trait) pinnt nicht.
- **E:** `by_name: BTreeMap<String, CheckpointMeta>`, `by_seq: BTreeMap<u64, BTreeSet<String>>`. Genau ein Pin je persistiertem Namen. Jedes erfolgreiche Überschreiben entpinnt den alten Eintrag **auch bei gleicher `seq_no`**. `save_checkpoint` und `create_checkpoint` teilen einen Pfad. `load_checkpoint(seq)` liefert den lexikografisch kleinsten Namen.
- **V:** `seq_no` eindeutig erzwingen: verbietet legitime Aliasnamen. **Trade-off:** `load_checkpoint(seq)` ist bei Aliasen eine Auswahl.
- **I-5:** `pins_des_crates(seq) == |by_seq[seq]|` nach jeder abgeschlossenen Operation (nach `DEC-07`-Re-Pin).

### DEC-06 — Index-Mutation nur unter `write_lock`
- **P:** `list_checkpoints` (`clear` + Reinsert) und der Cache-Fill in `get_checkpoint_internal` mutieren nach `.await` ohne `write_lock`: gedroppte Einträge können wieder auftauchen, neue verschwinden.
- **E:** Jede Index-Mutation hält `write_lock`; interne Varianten `*_locked`. Cache-Fill verifiziert unter dem Lock.
- **V:** Cache entfernen: einfacher, aber O(n)-Scan für `load_checkpoint`. Generationszähler: komplexer ohne gemessenen Bedarf. **Trade-off:** `list` wartet auf Writer.
- **I-6:** Index ⊆ durabler Zustand zum Zeitpunkt der Lock-Freigabe. `parking_lot`-Guards nie über `.await`.

### DEC-07 — Manifeste sind die Wahrheit, Pins sind abgeleitet
- **P:** LSM-Pins sind flüchtig; `open` pinnt nicht neu. Nach Neustart ist kein Checkpoint geschützt, und `drop` kann den Pin eines anderen Halters derselben `seq_no` lösen.
- **E:** Reihenfolge in `open*`: (1) Recovery der Pin-Orphans, falls verlangt; (2) für jedes verifizierte Manifest des Namespace genau einmal pinnen. Scheitert ein Pin, schlägt `open` fehl und löst die bereits gesetzten. Ein Re-Open desselben Namespace im selben Prozess ohne Prozessende ist vertragswidrig, solange der Port keine Pin-Handles kennt (`EXT-03`). Plain `open` (ohne Recovery) darf alte Pin-Orphans später nicht gegen neue Pins verrechnen: es verwirft die beim Laden vorgefundenen Pin-Einträge nach erfolgreichem Re-Pin.
- **V:** Persistente Pins im Store: Fremdänderung. **Trade-off:** `open` kostet O(n) Scan + n Pins. Annahme „Pins sterben mit dem Prozess“ gilt für `LsmStorage`, ist aber kein Port-Vertrag. Pins schützen nicht rückwirkend bereits kompaktierte Versionen.
- **I-7:** Nach `open` hält jeder gelistete Checkpoint einen Pin.

### DEC-08 — Ein Persistenzpfad für Orphans
- **P:** `flush` ignoriert das Vfs (EV-07a). Ohne Vfs `std::fs::write` (nicht atomar, kein fsync). Defekte Datei ⇒ stiller Leerzustand (EV-07b), nächster Flush überschreibt. Parallele Writer können einen älteren Snapshot zuletzt schreiben; `clear_*` setzt `is_dirty=false` auch nach zwischenzeitlicher Registrierung ⇒ Eintrag wird nie geflusht.
- **E:** (1) Ein privates `write_snapshot()` für alle Pfade. (2) Zustand in **einem** `Mutex<State{pins, checkpoints, generation}>`. (3) `io_lock` serialisiert Snapshot **und** Schreiben; `persisted_generation` ersetzt `is_dirty`. (4) Mit Vfs: `write_atomic`. Ohne Vfs: Temp-Datei im Zielverzeichnis → `sync_all` → `rename` → Verzeichnis-fsync (Unix). (5) Neu `try_open(path, vfs) -> io::Result<Self>`: `NotFound` = leer, sonst Fehler. `new` behält die Signatur, benennt eine defekte Datei nach `<name>.corrupt-<unix_ns>` um und loggt `error`; ist die Datei unlesbar oder die Umbenennung scheitert, wird die Persistenz der Instanz gesperrt (Flush ⇒ Err).
- **V:** `contextra-durable-fs` nutzen: verbotene Kante. Vfs erzwingen: bricht `contextra-engine`. **Trade-off:** duplizierte Atomic-Write-Logik (~30 Zeilen); Windows ohne Verzeichnis-fsync.
- **I-8:** Eine vorhandene Orphan-Datei wird nie durch einen Zustand ersetzt, der sie nicht gelesen hat. Registrierung vor Flush-Ende bleibt dirty.
- **Grenze:** `Drop` bleibt RAM-only. Ein Crash zwischen `Drop` und Flush verliert den Eintrag. Das ist akzeptiert, weil nach `DEC-01` und `DEC-07` Pins und ungeflushte Puffer ohnehin mit dem Prozess enden.

### DEC-09 — Entschärfen erst nach Erfolg
- **P:** `CheckpointGuard::rollback`, `rollback_blocking` und `PinGuard::unpin` nehmen den Zustand vor dem ersten fehlbaren Schritt aus der `Option`. Fehler oder Cancel ⇒ weder zurückgesetzt noch erfasst (EV-08). Verstößt gegen die Crate-Regel „Ein Guard setzt nie stillschweigend nichts zurück“.
- **E:** `take()` erst nach `Ok`. Jeder andere Ausgang läuft in `Drop` ⇒ Orphan. Metrik: `status` wird nach Ergebnis geschrieben, genau einmal.
- **V:** Fehler gibt Guard zurück (`Err((self, e))`): bricht Signaturen. **Trade-off:** `skipped_rollback_count` zählt dann auch gescheiterte explizite Rollbacks.
- **I-9:** Jeder Guard endet in genau einem von: Erfolg, Orphan-Eintrag.

### DEC-10 — Keine versteckten Registries
- **P:** `new`, `with_clock`, `for_agent_step`, `for_agent_step_with_clock` erzeugen private Registries; Orphans verschwinden (EV-07c). Store-`open`/`new` legen Dateien relativ zum CWD an.
- **E:** Diese Konstruktoren werden `#[deprecated]`; Entfernung in der nächsten Breaking-Version. Bis dahin flusht ihr `Drop` nicht, sondern loggt `error` mit `tx_id`.
- **V:** Sofort entfernen: bricht die transitiv öffentliche API und den Konsumententest. Flush in `Drop`: verletzt die Non-Blocking-Regel. **Trade-off:** Verlustpfad bleibt übergangsweise, sichtbar gemacht.
- **I-10:** Neuer Code erzeugt Guards nur mit injizierter Registry.

### DEC-11 — Recovery verwirft nichts
- **P:** Recovery löscht bei Barriere-Verstoß den Eintrag (EV-08), behandelt fremde Namespaces mit, nutzt ein einmal gelesenes `last_tx`.
- **E:** Nur Einträge mit `namespace == Some(eigener)`; andere unangetastet. `Noop`/erfolgreiches `DiscardBuffered` ⇒ löschen, in `recovered_checkpoints`. `Refuse` oder Fehler ⇒ behalten, in `retained_checkpoints`. Reihenfolge absteigend nach `tx_id`. `last_tx` je Eintrag lesen. Explizites Quittieren über `clear_orphaned_checkpoint`.
- **V:** Quarantäne-Datei: zweites Format. **Trade-off:** Registry wächst bis zur Quittierung; neues `pub`-Feld (Breaking). `agent_step`-Orphans brauchen eine Recovery durch den Registry-Eigentümer (`namespace == "agent_step"` wird von keinem Store außer dem gleichnamigen verarbeitet).
- **I-11:** Ein Orphan verlässt die Registry nur durch Erfolg oder expliziten Aufruf.

### DEC-12 — Kein `CheckpointErasure`, keine `CheckpointTaintPolicy` (`D-34` Rev. 6)
- **P:** Frühere Spezifikationen vorsahen ein eigenes `CheckpointErasure`-Subsystem und `CheckpointTaintPolicy` (`K-54`, `A-5`). Mit `docs/SPEC.md` §1 & §5 (`D-34` Rev. 6) entfallen `CheckpointErasure` und `CheckpointTaintPolicy`; `ReadGate` und `ContextraError::Erased` bleiben im Workspace für `StoreErasureKernel` erhalten.
- **E:** Checkpoints und Hardlink-Klone geben keinerlei Lösch-/Erasure-Garantien über `drop_checkpoint` / `compact()` hinaus und werden bei `erase()` ehrlich unter `ErasureException::OutOfScopeExternalCopies` ausgewiesen. `with_gate` in `checkpoint` ist rein optional oder kann entfallen.
- **I-12:** Keine Lösch-/Erasure-Zusage für externe Checkpoints oder Klone in Code oder Doku.

### DEC-13 — Cloner darf Quelle nie verändern
- **P:** Gleiches Quell-/Zielverzeichnis löscht Quelldateien (EV-05). `*.tmp` und `*.sst*` werden geklont (EV-06). Kein fsync. `is_cross_device_error` wertet Code 17 plattformunabhängig; unter Unix ist 17 `EEXIST`.
- **E (`DEC-13` + `docs/SPEC.md` §6.5 `S-07`):** (1) Beide Pfade kanonisieren (Ziel nach `create_dir_all`); gleich oder ineinander ⇒ `InvalidInput` vor jeder Mutation. (2) Ausschließlich `.sst`- und `MANIFEST`-Dateien (niemals `*.tmp`), nur reguläre Dateien, Symlinks nicht folgen. (3) Vorhandene Zieldatei ⇒ `Err` (kein Löschen). (4) Kopie/Hardlink nach Temp-Name, `sync_all` auf kopierten Dateien, `rename`; `sync_dir` auf Zielverzeichnis. (5) Errno `cfg(unix)` 18, `cfg(windows)` 17. (6) Fehler ⇒ nur in diesem Lauf erzeugte Dateien entfernen. Inode-Prüfung (`AGENTS.md`-Regel) wird als Unix-Test implementiert; IST prüft der Produktionscode keine Inodes.
- **V:** Staging-Verzeichnis + Directory-Rename: verlangt nicht existierendes Ziel, bricht Nachnutzung. **Trade-off:** Wiederholung in dasselbe Ziel braucht Aufräumen durch den Aufrufer. Kein `seq_no`-Filter: ohne Store-Manifest nicht korrekt bestimmbar.
- **I-13:** Kein Dateisystemschreiben unterhalb von `source_dir`.

### DEC-14 — Manifest fail-closed
- **P:** Scheitert das Parsen als Manifest, wird als ungeprüfte `CheckpointMeta` weitergeparst. `determine_tx_counter_bounds` verifiziert nicht und überspringt Unlesbares.
- **E:** Ein Dekoder `manifest::decode_entry`: JSON-Objekt mit Feld `checksum` **oder** `meta` ⇒ muss als Manifest parsen und `verify()` bestehen. Sonst Legacy-`CheckpointMeta`. Zusätzlich: Schlüsselsuffix == `meta.name`. Alle drei Lesestellen nutzen ihn.
- **V:** Legacy sofort streichen: Datenverlust für Altbestand ohne Migration. Keyed MAC: Schlüsselverwaltung außerhalb des Ziels. **Trade-off:** gezieltes Umschreiben in Legacy-Form bleibt unentdeckt. Formatversion erst mit der Legacy-Abschaltung.
- **I-14:** Ein als Manifest erkennbarer Eintrag wird nie unverifiziert akzeptiert.

### DEC-15 — Drop-Semantik
- **P:** Port-Doku verlangt `NotFound`, Code liefert `Ok(())` (EV-09). Unpin-Fehler nach durablem Delete lässt den Cache stehen.
- **E:** Idempotentes `Ok(())` bleibt. Nach `commit`: erst Index entfernen, dann unpinnen; Unpin-Fehler ⇒ Pin-Orphan registrieren und `Err`. Fehler beim Unpin des Vorgängers in `create` ⇒ ebenfalls Pin-Orphan, Ergebnis `Ok`.
- **V:** `NotFound`: bricht Retry-Sicherheit. **Trade-off:** Port-Doku muss folgen (`EXT-04`).
- **I-15:** Nach durablem Delete ist der Name unsichtbar.

### DEC-16 — Toten Code und Fehlangaben entfernen
- **P:** `cfg(feature="mvcc")` ohne Feature/Dependency; `cfg(loom)`-Mock ohne Loom-Test; `#![allow(unexpected_cfgs)]`; nicht eingebundene `src/{guard,meta,orphan}/tests.rs` (EV-15); `lib.rs`-Doku nennt nicht vorhandene Abhängigkeiten; README-Beispiel und `CheckpointError` existieren nicht; globale No-op-Funktionen verwerfen Daten.
- **E:** Entfernen bzw. korrigieren. Tote Testdateien: vor dem Löschen jeden Testfall gegen die Inline-Module abgleichen, fehlende übernehmen. Globals entfallen, sobald `EXT-06` erledigt ist.
- **V:** `mvcc`-Feature nachrüsten: `capabilities.toml` erlaubt die Kante nicht. **Trade-off:** Breaking für die Globals.
- **I-16:** Jede `.rs`-Datei unter `src/` ist im Modulbaum.

### Externe Punkte (nicht in diesem Crate lösbar)
| ID | Ziel | Inhalt | Beleg |
|---|---|---|---|
| EXT-01 | `contextra-store` | `rollback_to_tx` + Neustart: Laufzeit/Platte divergieren (EV-03 F1), `WalTruncationDetected` nach Flush (F3). Vorbedingung jeder Time-Travel-Funktion | Test |
| EXT-02 | `ports`/`engine` | **ENTFALLEN (`D-34`)** — Erasure-Floor & `ReadGate` gestrichen | `docs/SPEC.md` §1, §5 |
| EXT-03 | `engine`, `ports` | Pin-Handles/-Klassen im Port (Erasure-`reap_expired`-Teil entfallen durch `D-34`) | Code |
| EXT-04 | `contextra-ports` | Doku `drop_named_checkpoint` an `DEC-15` | Code |
| EXT-05 | `ports`/`store` | zentrale System-TxId-Vergabe; Exklusivität des Bereichs `>= INTERNAL_BASE` ist nirgends zugesichert | Code |
| EXT-06 | `contextra-db` / `contextra` Tests | Globals aus `instance_orphan_registry_test.rs` entfernen (`contextra-db` wird in `R3.1` per `D-28` nach `contextra` aufgelöst) | Code |

## 2. Belege
Toolchain: `RUSTUP_TOOLCHAIN=stable` (cargo 1.97.0); MSRV 1.89 **nicht** geprüft. Probe-Tests waren temporär und sind nicht im Repo; `PLAN.md` verlangt sie als dauerhafte Tests. `M` = `contextra_testkit::InMemoryStorageEngine`, `L` = `LsmStorage` (`LsmConfig::default()` + tempdir).

| ID | Backend | Ablauf → Beobachtung |
|---|---|---|
| EV-01 | L | `put/commit(1)`; `create_checkpoint("c1")`; `restore_checkpoint("c1")` → `Ok`, danach `list` = `[]`; Re-Open → `WalTruncationDetected` |
| EV-02 | L | `c1`@tx1, tx2, `c2`@tx2; `restore_checkpoint("c1")` → `Transaction`-Err; `Checkpoint::restore(tx=1)` → `Ok`, tx2-Daten weg, `list` = `[]`; Re-Open → `WalTruncationDetected` |
| EV-03 | L, ohne dieses Crate | F1: `commit(1)`, `commit(BASE+1)`, `rollback_to_tx(1)`: live fehlt `BASE+1`, nach Re-Open wieder da. F3: `commit(1)`, `commit(BASE+99)`, `flush`, `commit(BASE)`, `rollback_to_tx(1)` → Re-Open `WalTruncationDetected`. Kontrollen ohne Rollback und F2/F4: Re-Open ok. Ursache im Store **nicht** abschließend analysiert; Verdacht: `wal/io.rs::find_tx_offset` und `lsm/recovery.rs::prune_memtable_above_tx` behandeln System-TxIds unterschiedlich |
| EV-04 | M | `A`@seq7, `B`@seq7: `get("A")` → `B`; nach `drop("A")` liefert `get("B")` noch `B` (aus Storage) |
| EV-05 | FS | `clone(src, src)` → `Err`, Quelldatei existiert nicht mehr |
| EV-06 | FS | `x.tmp` wird mitgeklont |
| EV-07 | FaultVfs/FS | a) `new_with_vfs`+`flush`: Datei nicht im Vfs, aber im Real-FS. b) `{corrupt` lädt mit 0 Pins. c) `drop(CheckpointGuard::new(..))` erzeugt keine Datei |
| EV-08 | M | `rollback()` mit Barriere-Err → 0 Orphans. Recovery eines blockierten Orphans → `recovered=[]`, 0 Orphans übrig |
| EV-09 | M | `drop_checkpoint("nope")` → `Ok` |
| EV-10 | M | Stores `n1`, `n2`: erste `allocate_tx` beide Offset 0 |
| EV-11 | Code | `store.rs::allocate_tx` + `persist_hwm_internal` |
| EV-12 | L | drei Open-Zyklen: Offsets nach je einem `create` 1, 101, 201 |
| EV-13 | M | `create_checkpoint("__sys_tx_counter__")` → `Ok` (Re-Open danach ok; Schaden aus Code: Zähler-Write überschreibt das Manifest) |
| EV-14 | M | Namespace `a` listet `secret` aus Namespace `a:checkpoint:x` |
| EV-15 | Code | `guard.rs`, `meta.rs`, `orphan.rs` haben Inline-`mod tests { … }` |
| EV-16 | – | Baseline: `cargo test -p contextra-checkpoint --locked` grün; `cargo clippy -p contextra-checkpoint --all-targets --locked --no-deps -- -D warnings` grün; ohne `--no-deps` Abbruch in `contextra-types` (`derivable_impls`, Toolchain-Drift); `cargo bench … --no-run` baut; drei `contextra-db`-Checkpoint-Testziele grün |

**Warum die grüne Suite EV-01 nicht sieht:** Kein Test des Crates nutzt `LsmStorage`. `tests/time_travel_correctness.rs::VersionedMockStorage` erhält System-TxIds beim Rollback per Mock-Logik.

## 3. Modulgraph
### IST (`→` = `use crate::`)
| Modul | Verantwortung | importiert | `pub(crate)` exportiert |
|---|---|---|---|
| `lib.rs` | Modulbaum, Re-Exports, `#![deny(dead_code)]`, `forbid(unsafe_code)` | alle | – |
| `meta.rs` | Datentypen, Bezeichnerprüfung | – | `validate_identifier` |
| `manifest.rs` | Checksumme | `meta` | – |
| `orphan.rs` | Registry, Zeit-Helfer, Deprecated-Shims | `meta` | `clock_timestamp_ms` |
| `guard.rs` | `PinGuard`, `CheckpointGuard` | `meta`, `orphan` | Felder von `CheckpointGuard` (`pub(crate)`) |
| `hardlink_cloner.rs` | Datei-Klon | – | – |
| `store.rs` | Index, TxId, CRUD, Restore, Recovery, Port-Impls | alle übrigen | – |

Kein `pub(super)` im Produktionscode.

### SOLL (nach `WP-01`)
| Modul | Verantwortung | darf importieren | Exporte (`pub(crate)`) |
|---|---|---|---|
| `meta` | Typen, `validate_identifier` | – | `validate_identifier` |
| `keys` (neu) | alle Storage-Schlüssel, Namespace-/Namensregeln | `meta` | `validate_namespace`, `validate_checkpoint_name`, `checkpoint_prefix`, `checkpoint_key`, `counter_key` |
| `barrier` (neu) | `DEC-01` | – | `enum RollbackPlan`, `plan`, `apply` |
| `manifest` | Format, `decode_entry` | `meta` | `decode_entry` |
| `index` (neu) | `CheckpointIndex` (ohne Locks, ohne I/O) | `meta` | `CheckpointIndex` |
| `tx_alloc` (neu) | `CheckpointTxAllocator` | `keys` | (`pub` Typ) |
| `orphan` | Registry | `meta` | `clock_timestamp_ms` |
| `guard` | RAII | `meta`, `orphan`, `barrier` | – |
| `hardlink_cloner` | Klon | – | – |
| `recovery` (neu) | `open`-Re-Pin, Orphan-Recovery (`impl PersistentCheckpointStore`) | `store`, `orphan`, `barrier`, `manifest`, `keys`, `index` | `repin_all` |
| `store` | Komposition, CRUD, Restore, Ports | alle, `recovery` nur über Methoden | `pub(crate)`-Felder für `recovery` |

**Verboten:** `meta → *` · `manifest → {store, orphan, guard}` · `barrier → *` (nur `contextra_ports`, `contextra_types`) · `index → {store, orphan}` · `orphan → {guard, store}` · `guard → {store, recovery}` · `hardlink_cloner → *` · jede interne Crate-Kante außer `ports`, `types` · `testkit` in `[dependencies]` · `rollback_to_tx` (I-1). Einziger Zyklus-Sonderfall `store ↔ recovery`: ein Typ, zwei `impl`-Dateien.

## 4. Daten-Ownership
| Datum | Eigentümer | Ort | Durabel | Wahrheit |
|---|---|---|---|---|
| Manifest | Store | `{ns}:checkpoint:{name}` | via `commit` | **ja** |
| TxId-HWM | Store (SOLL Allocator) | IST `{ns}:checkpoint:__sys_tx_counter__` | `commit` + `flush` | ja |
| `CheckpointIndex` | Store | RAM | nein | Cache |
| Pin | Engine | RAM der Engine | nein (LSM) | abgeleitet (`DEC-07`) |
| Orphan-Liste | `InstanceOrphanRegistry` (`Arc`, geteilt mit Guards) | RAM + JSON | nach Flush | Hinweis für Recovery |

## 5. Zustandsmaschinen (SOLL; IST-Abweichung in Klammern)
**PinGuard:** `Armed` —`defuse`→ `Kept` · —`unpin` Ok→ `Released` · —`unpin` Err/Cancel, Drop→ `Orphaned` (IST: Err/Cancel → verloren).
**CheckpointGuard:** `Armed` —`commit`→ `Committed` · —`rollback` Ok→ `RolledBack` · —Err/Cancel/Drop→ `Orphaned`.
**Create** (unter `write_lock`): validieren → alten Eintrag lesen → `PinGuard::pin` → `tx` allozieren → `put` → `commit` (Fehler: `rollback(tx)`, unpin) → `defuse` → alten Pin lösen (Fehler: Pin-Orphan) → Index.
- Cancel/Crash zwischen `commit` und `defuse`: Manifest durabel, Pin-Orphan im RAM. Recovery darf diesen Pin nur lösen, wenn kein Manifest ihn beansprucht; `DEC-07` (Recovery vor Re-Pin) stellt das nach Neustart her. **Im laufenden Prozess** muss `recover_orphaned_pins` je `seq_no` höchstens so viele Pins lösen, dass I-5 erhalten bleibt (`WP-07`).
- `commit`-Fehler mit unbekanntem Ausgang: Eintrag kann nach Neustart existieren; er ist dann gültig und wird neu gepinnt.

**Drop-Checkpoint** (unter `write_lock`): lesen → `delete` → `commit` (Fehler: `rollback(tx)`) → Index → unpin (`DEC-15`). Crash nach `commit`: Checkpoint weg, Pin endet mit Prozess.

## 6. Concurrency, Locks, Durability
### Lock-Hierarchie (nur absteigend erwerben)
| Rang | Lock | Typ | Über `.await` |
|---|---|---|---|
| 1 | `store.write_lock` | tokio Mutex | ja (gewollt) |
| 2 | `store.hwm_lock` (SOLL Allocator-Mutex) | tokio Mutex | ja |
| 3 | Locks der `StorageEngine` | extern | – |
| 4a | `registry.io_lock` (SOLL, `DEC-08`) | std/parking_lot, nur in `spawn_blocking` bzw. sync | nein |
| 4b | `store.index` | `parking_lot::RwLock` | **nie** |
| 5 | Registry-Zustand (IST: `checkpoints`, `pins`; nie gemeinsam gehalten) | `parking_lot::Mutex` | **nie** |

`recover_orphaned_pins` hält IST keinen Rang-1-Lock (SOLL: hält ihn). `StorageEngine`-Implementierungen dürfen nicht in den Store zurückrufen (Deadlock auf Rang 1). `drop()` nimmt nur Rang 5.

### Atomics
| Atomic | IST-Ordering | Bewertung / SOLL |
|---|---|---|
| `tx_counter.fetch_add` | `SeqCst` | Wert vor Prüfung verbraucht; Überlauf zählt weiter. SOLL: unter Allocator-Lock |
| `allocated_hwm` | `SeqCst` load/store | Vergleich `raw >= hwm` ⇒ `raw == hwm` reserviert neu (off-by-one, `DEC-03`) |
| `checkpoint_counter.fetch_max` | `SeqCst` | nicht streng monoton; nur Zeitstempel |
| `skipped_rollbacks` | `SeqCst` add / `Relaxed` load | reine Statistik |
| `is_dirty` | `Release` store / `AcqRel` swap | Ordering unzureichend gegen Lost-Update über `clear_*`; SOLL Generation (`DEC-08`) |

### Durability-Barrieren
| Operation | Barriere IST | Garantie |
|---|---|---|
| Create/Drop | `storage.commit(tx)` | so stark wie die Engine (`DurabilityMode`), kein zusätzliches `flush` |
| HWM | `commit` + `flush` vor Vergabe des Blocks | HWM durabel vor Nutzung (bis auf `DEC-03`-Fehler) |
| Orphan-Datei | Piggyback/`shutdown` | IST keine fsync-Garantie |
| Klon | keine | IST keine |
| Mehrschlüssel-Atomarität | keine | Pin und Manifest sind nicht gemeinsam atomar |

### Determinismus
Zeit über `Clock`, aber: `InstanceOrphanRegistry::{new,load_sync}`, `CheckpointGuard::{new,for_agent_step}` und `monotonic_timestamp_ms()` erzeugen `SystemClock`. FS-Zugriffe umgehen `Vfs` außer in `new_with_vfs`/`persist_sync`.

### Isolation
Siehe I-4. Die Orphan-Registry ist instanz-, nicht namespace-gebunden (`DEC-11`). `engine` teilt eine Registry-Instanz je DB.

## 7. Interne Schnittstellen
| Komponente | Datei | Signatur | Invariante | Aufrufer |
|---|---|---|---|---|
| Prüfung | `meta.rs` | `validate_identifier(field: &str, value: &str) -> Result<()>` | nicht leer, ≤256 `char` | `manifest::new`, `store::{create,drop,get,restore}_checkpoint` |
| Zeit | `orphan.rs` | `clock_timestamp_ms(&dyn Clock) -> u64` | = ns / 1e6 | `guard`, `orphan`, `store::monotonic_timestamp_ms` |
| Index IST | `store.rs::CheckpointIndex` | `insert, remove_by_name, remove_by_seq, get_by_name, get_by_seq, clear` | IST verletzt `DEC-05` | `store` |
| TxId IST | `store.rs` | `determine_tx_counter_bounds(&Arc<S>, &str) -> Result<(u64,u64)>`; `persist_hwm_internal(&Arc<S>, &str, u64) -> Result<()>` | `DEC-03` | `open_with_orphan_registry`; `allocate_tx` |
| Persist IST | `store.rs` | `save_checkpoint_with_pin_guard(&self, &CheckpointMeta, u64, u64)`; `save_checkpoint_internal(&self, CheckpointMeta)` | Aufrufer hält `write_lock` | `create_checkpoint`; Trait `save_checkpoint` |
| Lesen IST | `store.rs` | `get_checkpoint_internal(&self, &str)` | verletzt `DEC-06` bei Aufruf ohne Lock | `create/drop/get/restore` |
| Gate (IST, entfällt `R0.3a`/`D-34`) | `store.rs` | `ensure_restore_allowed(&self, &str, &CheckpointMeta) -> Result<()>` | IST: blockiert ⇒ `Erased`; SOLL: entfällt (`D-34`) | `restore_checkpoint` |
| Metrik | `store.rs` | `record_duration_metric(&self, u64, &'static str)` | – | `create`, Pin-Fehlerpfad |
| Cross-Device | `hardlink_cloner.rs` | `is_cross_device_error(&io::Error) -> bool` | `DEC-13` | Cloner |
| SOLL Barriere | `barrier.rs` | `enum RollbackPlan { Noop, DiscardBuffered, Refuse }`; `const fn plan(last: TxId, target: TxId) -> RollbackPlan`; `async fn apply<S: StorageEngine>(&S, target: TxId) -> Result<()>` (`Refuse` ⇒ `Transaction`) | I-1 | `guard`, `store` (Restore wertet `plan` direkt aus), `recovery` |
| SOLL Dekoder | `manifest.rs` | `decode_entry(name: &str, bytes: &[u8]) -> Result<CheckpointMeta>` | I-14 | `index`-Befüllung in `store`, `recovery`, `tx_alloc`-Scan über Aufrufer |
| SOLL Schlüssel | `keys.rs` | `checkpoint_key(ns, name) -> String` u. a. (§3) | I-4 | `store`, `tx_alloc`, `recovery` |
| SOLL Re-Pin | `recovery.rs` | `async fn repin_all(&self) -> Result<usize>` | I-7 | `open_with_orphan_registry` |

`tx_alloc` darf `manifest` nicht importieren: das Scan-Maximum liefert der Aufrufer als Parameter.
