# contextra-checkpoint – Spezifikation (Ist-Stand und Soll-Zustand)

*Principal-Rust-Review des Repositories `tfufuz1/contextra`, Crate `crates/contextra-checkpoint` (Ring 1, Klasse B). Stand: 29.11.2026.*

## 0. Methodik und Grenzen

- **Statische Analyse.** Gelesen wurden alle `src/*.rs` des Crates, `Cargo.toml`, README, API.md, AGENTS.md, `capabilities.fragment.toml`, die Port-Verträge (`StorageEngine`, `Vfs`, `TxId`), die Memory- und Testkit-Engines sowie die Abschnitte zu Checkpoint und Erasure in `docs/SPEC.md`, `docs/ENTSCHEIDUNGEN.md` und der Erasure-Spezifikation.
- **Nichts wurde gebaut oder ausgeführt.** In der Sandbox ist kein `cargo` installiert. Jeder Befund ist am Quelltext belegt, aber nicht durch einen laufenden Test bestätigt. Jeder Befund bekommt deshalb in Abschnitt 6 einen rot werdenden Test, der ihn bestätigt oder widerlegt.
- **Nicht geprüft:** die produktive LSM-Anbindung in `contextra-store` (sie läuft über Handle-Traits), die Integrationen in `contextra-db` und `contextra-engine` im Detail, das Verhalten realer Dateisysteme.
- **Schweregrade:** **S1** = Datenverlust, Wiederauferstehen gelöschter Daten oder Verletzung einer dokumentierten Invariante. **S2** = Inkonsistenz, Leck oder Fehlverhalten unter Last oder Crash. **S3** = Doku-Widerspruch, Wartbarkeit.

## 1. Zweck und Scope

`contextra-checkpoint` verwaltet benannte Time-Travel-Checkpoints (Metadaten plus gepinnte MVCC-Sequenznummer), RAII-gesicherte Rollback-Pflichten für Agenten-Schritte (`CheckpointGuard`), Orphan-Recovery nach Abbrüchen und physische Hardlink-Klone von SSTables. Es hängt laut `capabilities.fragment.toml` und SPEC-Tabelle nur an `contextra-ports` und `contextra-types`.

**Nicht Teil des Crates:** die Storage-Engine selbst, MVCC-Snapshot-Registry (`contextra-mvcc`), Erasure-Orchestrierung (`contextra-engine`), Verschlüsselung.

## 2. Ist-Stand

### 2.1 Module

| Modul | Inhalt | Persistenz |
| --- | --- | --- |
| `store` | `PersistentCheckpointStore<S>`: Index (`BTreeMap` by\_seq und by\_name unter einem `parking_lot::RwLock`), `write_lock` und `hwm_lock` (tokio), TxId-Zähler mit High-Water-Mark | Manifest unter Key `{ns}:checkpoint:{name}`, HWM unter `{ns}:checkpoint:__sys_tx_counter__`, beides über `StorageEngine::put/commit/flush` |
| `manifest` | `CheckpointManifest { meta, components, checksum }`, BLAKE3 über `serde_json::to_vec(&(&meta, &components))` | als JSON-Value im Storage |
| `meta` | `CheckpointMeta`, `StateCheckpoint`, `validate_identifier` | – |
| `guard` | `PinGuard`, `CheckpointGuard` (Drop registriert nur einen Orphan im Speicher) | über Orphan-Registry |
| `orphan` | `InstanceOrphanRegistry` (Pins und Checkpoints), `OrphanState`, veraltete globale No-op-Funktionen | JSON-Datei, per Default `std::fs::write` |
| `hardlink_cloner` | `CheckpointHardlinkCloner`, `DefaultHardlinkCloner`, `SnapshotPinner` | Dateisystem |

Bestand: etwa 3,7k Zeilen `src`, 15 Integrationstests, ein Bench, ein Beispiel. Das Crate ist laut README „Stabil / Produktionsreif“.

### 2.2 Zugesicherte Invarianten (AGENTS.md, README, Modul-Doku)

1. Rollbacks sind deterministisch; ein Guard setzt nie „stillschweigend nichts“ zurück.
2. Kein `unwrap`/`expect` im Produktionscode; typisierter Fehler `CheckpointError`.
3. Hardlink-Klone prüfen Inodes; Cross-Device-Verhalten ist deterministisch dokumentiert.
4. TxId-Monotonie und Tenant-Isolation sind getestet.
5. Drop führt kein blockierendes I/O aus; Persistenz erfolgt entkoppelt.
6. Checkpoint-Namen: gültige Bezeichner ohne Pfadtrenner, höchstens 256 Bytes.
7. Manifeständerungen brauchen Fault-Injection.

### 2.3 Zusammenspiel mit Ports

- `TxId::INTERNAL_BASE = u64::MAX − 1_000_000`: Der interne Bereich bietet **genau 1 000 000 IDs**. Der Store allokiert daraus für jede Mutation eine TxId.
- `StorageEngine::rollback_to_tx`, `last_tx_id`, `pin_checkpoint`, `unpin_checkpoint` sind im Port **ohne Semantik** dokumentiert (ein Satz je Methode: Domäne, Refcount, Atomarität fehlen). Die Memory-Engine implementiert `last_tx_id` als „zuletzt committete TxId“ (letzter Schreiber gewinnt, **kein Maximum**) und `rollback_to_tx` als „lösche alle Versionen mit `tx_id > tx`“. Pin und Unpin sind in `contextra-store` und im Testkit No-ops; `rollback_to_tx` im Testkit leert nur den Staging-Puffer.
- Im geklonten Stand implementieren nur Memory-, Mock- und Testkit-Engines `StorageEngine` direkt.

## 3. Befunde

### 3.1 Widersprüche zwischen Dokumentation und Code

| ID | S | Widerspruch | Beleg |
| --- | --- | --- | --- |
| W1 | S3 | `lib.rs` nennt die Abhängigkeiten `contextra-mvcc`, `futures-executor`, `dirs` und die Dev-Abhängigkeit `contextra-store`; `Cargo.toml` enthält sie nicht. `hardlink_cloner.rs` enthält `#[cfg(feature = "mvcc")]`-Code für ein Feature, das nicht existiert, und `#![allow(unexpected_cfgs)]` umgeht das Workspace-Lint `unexpected_cfgs = deny`. Der tote Code widerspricht zudem der Ring-Regel (`may_depend_on = [ports, types]`). | `lib.rs`, `Cargo.toml`, `hardlink_cloner.rs`, `capabilities.fragment.toml` |
| W2 | S2 | README und AGENTS: Namen ohne `/` und `\\`, ≤ 256 **Bytes**. Code: nur „nicht leer nach `trim`“ und ≤ 256 **Zeichen** (`chars().count()`). Ein Name aus Mehrbyte-Zeichen überschreitet 256 Bytes und wird akzeptiert; der Proptest `test_prop_manifest_roundtrip` erwartet bei `name.len() > 256` (Bytes) einen Fehler. Trenner, `:` und Steuerzeichen werden nicht geprüft. | `meta.rs::validate_identifier`, `manifest.rs` Proptest |
| W3 | S1 | AGENTS: „Bei Panic und Drop greift der Guard … rollt deterministisch zurück“. Code: `Drop` merkt nur einen Orphan **im Speicher** vor. Der Rollback passiert erst bei einer späteren Recovery. Ein Prozess-Crash vor dem nächsten Flush verliert die Pflicht vollständig. Die veralteten globalen Funktionen `register_orphaned_checkpoint` und `register_pinned_seq_no_orphan` sind **stille No-ops**; `global_orphan_registry()` liefert eine Registry mit leerem Pfad. | `guard.rs` GRD-005/011, `orphan.rs` |
| W4 | S2 | README: „Cross-Device: deterministischer Fallback auf Copy“; AGENTS: „Hardlink-Klone prüfen Inodes“. Code: Es gibt **keine Inode-Prüfung**. Auf **jeden** Hardlink-Fehler folgt ein Copy; nur wenn auch der Copy scheitert und der Hardlink-Fehler cross-device war, kommt `CrossDeviceLink`. `is_cross_device_error` behandelt `raw_os_error == 17` als cross-device, das ist unter Linux `EEXIST`. | `hardlink_cloner.rs` |
| W5 | S2 | Doku von `create_hardlink_clone`: „alle SSTables, die für `seq_no` sichtbar sind“. Code: klont **jede** Datei des Quellverzeichnisses mit Endung `sst` oder `tmp` oder deren Name `.sst` enthält; `seq_no` wird nur gepinnt, nie zum Filtern benutzt. `wal_tail_offset` ist immer `None`. | `hardlink_cloner.rs` |
| W6 | S3 | README: „vollständig typisierte Fehler (`CheckpointError`)“. Der Typ existiert nirgends im Repository; der Code nutzt `ContextraError`-Varianten mit Freitext (`Internal`, `Serialization`, `Transaction`). Eine Prüfsummenabweichung wird als `Serialization` gemeldet statt als Integritätsfehler. | `README.md`, `manifest.rs`, `store.rs` |
| W7 | S1 | SPEC K-54 und A-5: Ein Restore darf nach abgeschlossener Löschung nichts wiederauferstehen lassen (Invariante I-3). Code: `restore_checkpoint` prüft nur aktive Gates auf dem **Meta-Schlüssel**; Klone, Orphans und Layer-Dateien sind nicht erfasst; es gibt keinen Erasure-Floor und keinen Checkpoint-Layer. SPEC führt das selbst als offen (S1). | `store.rs` STO-009, SPEC §K-54 |
| W8 | S2 | AGENTS: „Systematic-Crash-Test“ als Verifikation. Der Test `checkpoint_systematic_crash.rs` nutzt weder `Vfs` noch `CrashVfs` (kein Treffer). Die Orphan-Datei wird standardmäßig mit `std::fs::write` geschrieben, nicht über `Vfs::write_atomic`; die Crash-Matrix der SPEC (CP-1…CP-30) deckt diesen Pfad damit nicht ab. | `orphan.rs`, Tests |

### 3.2 Korrektheits- und Durability-Defekte

| ID | S | Befund | Folge |
| --- | --- | --- | --- |
| D1 | S1 | **Index und Pins sind pro `seq_no` statt pro Name.** `by_seq: BTreeMap<u64, CheckpointMeta>`: Zwei Checkpoints mit gleicher `seq_no` (üblich, wenn zwischen zwei `create` nichts geschrieben wurde) überschreiben sich gegenseitig; `get_by_name` liefert dann die Meta des anderen Namens. Die Pins werden nicht gezählt: Beim Ersetzen von Checkpoint A (alte `seq_no` = X) wird `unpin(X)` aufgerufen, obwohl Checkpoint B noch X braucht. Gleicher Name und gleiche `seq_no` pinnen doppelt ohne Gegen-Unpin. | Falsche Metadaten, Compaction löscht Daten, die ein Checkpoint noch braucht |
| D2 | S1 | **TxId-Domänen vermischt.** Manifeste und HWM werden unter internen TxIds (`BASE + n`) committet, die Barriere `last_tx > meta.tx_id` vergleicht aber mit einer Collection-TxId. Weil `last_tx_id()` „zuletzt committet“ liefert, ist es nach jedem Checkpoint-Write intern; die Barriere lehnt dann jeden Restore eines Collection-Checkpoints ab. Passiert sie doch (z. B. nach einem Reset), löscht `rollback_to_tx(tx)` alle Versionen mit `tx_id > tx`, also auch **alle Manifeste und den HWM**; nach einem Neustart beginnt der Zähler bei 0 und vergibt TxIds erneut. | Restore entweder unmöglich oder zerstört die Registry; TxId-Wiederverwendung |
| D3 | S1 | **HWM-Commit kollidiert mit vergebbaren IDs.** `persist_hwm_internal` committet unter `BASE + new_hwm`, einer ID, die der Zähler später als normale Checkpoint-TxId vergibt (`new_hwm = raw + 99`, später `raw = 99`). Dieselbe TxId wird zweimal committet. | Je nach Engine Abweisung, Vermischung oder Verletzung der Eindeutigkeit |
| D4 | S1 | **Fail-open beim Öffnen.** `determine_tx_counter_bounds` verwirft Lesefehler des Zählers (`_ => None`), Fehler von `last_tx_id` (`if let Ok`) und nicht parsebare Manifeste. Ist der Zähler unlesbar und der Scan leer oder beschädigt, startet der Zähler bei 0. Zudem lädt `scan_prefix` alle Werte in den Speicher. | TxId-Regression ohne Fehlermeldung |
| D5 | S1 | **Reservierter Schlüssel nicht geschützt.** Ein Checkpoint namens `__sys_tx_counter__` überschreibt den HWM-Eintrag und wird in `list_checkpoints` übersprungen. Namespace und Name sind nicht validiert (`:` im Namespace, `..` im Dateipfad der Orphan-Datei). Namespace `a` und ein Namespace `a:checkpoint:b` haben überlappende Präfixe. | Zählerkorruption, Cross-Tenant-Lesen, Pfadmanipulation |
| D6 | S1 | **Der TxId-Vorrat ist endlich und wird verschwendet.** Hartes Limit `raw >= 1_000_000` pro Namespace über die gesamte Lebensdauer; es gibt keine Rückgewinnung. Jeder Neustart verbrennt bis zu 99 IDs (`start = hwm + 1`). Nach etwa 10 000 Neustarts im Worst Case oder 1 M Operationen sind `create`, `drop` und `save` dauerhaft nicht mehr möglich; der Fehler ist `Internal` ohne Metrik, ohne Warnschwelle und ohne Degraded-Modus. | Dauerhafter Ausfall nach langer Laufzeit |
| D7 | S1 | **Crash-Fenster bei Pins.** `PinGuard::pin` pinnt in der Engine, der Orphan-Eintrag entsteht aber erst im `Drop`. Ein Crash zwischen Pin und Defuse hinterlässt einen dauerhaft gepinnten Stand ohne jeden Eintrag. Schlägt `unpin(old)` nach erfolgreichem Create fehl, bleibt es bei einem `warn!`; der Pin ist verloren. | Dauerhaftes Leck, Compaction blockiert |
| D8 | S2 | **`drop_checkpoint` ist nicht idempotent im Fehlerfall.** Wenn `unpin_checkpoint(..)?` nach dem erfolgreichen Delete scheitert, kehrt die Funktion mit Fehler zurück, ohne den Index zu bereinigen. Der Cache zeigt dann einen gelöschten Checkpoint; ein Retry löscht und entpinnt erneut. | Geisterobjekte, doppeltes Unpin |
| D9 | S1 | **Guard-Rollback verliert die Pflicht bei Fehler.** `rollback()` und `rollback_blocking()` entnehmen `checkpoint` per `take()` vor der Barriereprüfung und vor `rollback_to_tx`. Bei Fehler (Barriere, Engine-Fehler) wird der Guard ohne Orphan-Eintrag verworfen: der Zustand ist weder zurückgesetzt noch vorgemerkt. `rollback_blocking` flusht die Registry nicht. | Verstoß gegen Invariante 1 |
| D10 | S1 | **Recovery verwirft Pflichten.** `recover_orphaned_checkpoints` löscht Orphans, die an der Barriere scheitern, **ohne Rollback und ohne Meldung** im `RecoveryReport`. `last_tx` wird einmal vor der Schleife gelesen und nicht nach jedem Rollback; die Reihenfolge ist die der Registry. Fehlgeschlagene Rollbacks bleiben im Speicher, aber die Funktion liefert `Ok`. | Verstoß gegen Invariante 1, nicht deterministisch |
| D11 | S1 | **Orphan-Registry ist nicht crash-sicher.** Standardpfad ist `std::fs::write` (nicht atomar, kein fsync). `load_sync` schluckt jeden Parse- und Lesefehler und liefert leeren Zustand (fail-open, Orphans verschwinden). Persist-Aufrufe sind nicht serialisiert (Flush über `spawn_blocking` gegen synchrones `persist_sync` in `clear_*` und `drain_*`); ein älterer Snapshot kann einen neueren überschreiben. `drain_*` und `clear_*` setzen `is_dirty = false` nach dem Persistieren, auch wenn dazwischen ein Eintrag registriert wurde. `clear_orphan_pin` schreibt synchron auf der Disk, auch aus async Recovery-Pfaden (Verstoß gegen Invariante 5). | Verlust oder Wiederkehr von Orphans |
| D12 | S1 | **Pfade sind relativ zum Arbeitsverzeichnis und nicht pro Instanz eindeutig.** `{ns}_orphaned_checkpoints.json` liegt im CWD. `CheckpointGuard::new`, `with_clock` und `for_agent_step*` legen jeweils eine **eigene** Registry auf demselben Pfad mit dem festen Namespace `agent_step` an: zwei Guards überschreiben gegenseitig ihre Datei; alle Mandanten teilen sich den Namespace. | Lost Updates, Cross-Tenant-Vermischung |
| D13 | S1 | **Restore ist engine-global, Checkpoints sind namespace-lokal.** `rollback_to_tx` wirkt auf die gesamte Engine; `collection_id` und Namespace werden beim Rollback ignoriert. Jeder Restore oder jede Orphan-Recovery eines Mandanten setzt alle anderen Mandanten derselben Engine zurück. Die Orphan-Recovery filtert nicht nach `StateCheckpoint.namespace`. | Bruch der Tenant-Isolation |
| D14 | S2 | **Check-then-act in `restore`.** Die Barriere (`last_tx`) und der Rollback sind nicht atomar gegenüber externen Schreibern; `write_lock` schützt nur Aufrufer dieses Stores. Ein Crash mitten im Restore hat keine Intent-Datei. | Verlust neuerer Commits |
| D15 | S2 | **Cache-Races.** `list_checkpoints` läuft ohne `write_lock`, leert den Index und befüllt ihn aus einem älteren Snapshot. Ein parallel gelöschter Checkpoint erscheint dadurch wieder im Cache (Geisterobjekt), ein parallel erzeugter verschwindet bis zum nächsten Miss. `with_clock` ignoriert bei geteilter Registry (`Arc::get_mut` schlägt fehl) stillschweigend die Uhr. | Inkonsistente Lesesicht |
| D16 | S2 | **Manifest nicht kanonisch.** Die Prüfsumme hängt an `serde_json`-Serialisierung inklusive `Value` (Schlüsselreihenfolge hängt vom Feature `preserve_order` ab, das ein anderes Crate im Workspace einschalten kann; Gleitkomma-Darstellung). Keine Formatversion, keine Bindung an Namespace und Key: Ein Manifest eines anderen Keys oder Mandanten wird akzeptiert, wenn es in sich stimmig ist. Der Fallback auf unverifizierte `CheckpointMeta` (Legacy) ist ein Downgrade-Pfad. `list_checkpoints` bricht bei **einem** defekten Manifest vollständig ab. `components` ist fest `["storage"]` und ohne Funktion. | Nicht reproduzierbare Prüfsummen, Replay, Totalausfall des Listings |
| D17 | S2 | **Zeitstempel.** `checkpoint_counter` ist ein `fetch_max` über Wall-Clock-Millisekunden und liefert `max(prev, wall)`: nicht streng monoton (Gleichstand). Nach Neustart beginnt er bei 0; `created_at` kann hinter bereits persistierte Werte zurückfallen. | Mehrdeutige Reihenfolge |
| D18 | S2 | **Hardlink-Cloner.** Nimmt `.tmp`-Dateien (halb geschriebene SSTs) mit; filtert nicht nach `seq_no`; kein fsync der Zielverzeichnisse; kein Staging und kein Commit-Marker; ein Teilergebnis bleibt bei Fehler liegen; ein vorhandenes Ziel wird ohne Prüfung gelöscht; Symlinks werden über `is_file()` gefolgt; Dateisystemaufrufe `is_file()` blockieren in async; der Copy-Fallback schreibt direkt in die Zieldatei (nicht atomar); der Default-Pinner `()` pinnt nichts; unter `cfg(loom)` liefert das Dateisystem-Mock feste Werte, die Loom-Tests beweisen daher nichts über den Cloner. | Korrupte oder unvollständige Klone |
| D19 | S2 | **Konstruktoren und Lebenszyklus.** Der synchrone `new` nutzt `block_in_place` oder startet einen Thread mit eigener Runtime. Storage-Futures, die an die äußere Runtime gebunden sind, scheitern dort; auf einer Current-Thread-Runtime blockiert `join` die Runtime. `commit()` startet einen nicht verfolgten Hintergrund-Flush; `shutdown()` wartet nicht darauf. Nach `shutdown` sind alle Operationen weiter erlaubt. | Deadlocks, verlorene Flushes |
| D20 | S3 | **Defaults mit stillem Erfolg.** `CheckpointRegistry::recover_orphaned_*` und `flush_orphan_registry` haben Default-Implementierungen, die `Ok(leer)` liefern: ein Implementierer, der sie vergisst, meldet Erfolg ohne Wirkung. `await_pending_rollbacks()` und `pending_rollback_count()` sind Konstanten. | Fail-open API |
| D21 | S2 | **Testbasis trägt die Aussagen nicht.** Pin, Unpin und `rollback_to_tx` sind in Testkit und Memory-Engine No-ops oder Vereinfachungen; Refcount-, Domänen- und Barriere-Verhalten (D1, D2, D14) sind damit nicht prüfbar. Ein referenzgetreues Test-Backend fehlt. | Grüne Tests ohne Beweiskraft |

### 3.3 Blinde Flecken (nirgends spezifiziert)

1. Welche Domäne `last_tx_id` und `rollback_to_tx` haben (Collection, intern, beide) und ob Pins gezählt werden.
2. Wie Checkpoints behandelt werden, die nach einem Restore in einer verworfenen Zukunft liegen (Zeitlinie).
3. Der Lebenszyklus von Klonen: Registrierung, Aufräumen, Verwendung beim Restore, Einbeziehung in Erasure. Hardlinks teilen Inodes mit den Live-SSTs, ein Löschen eines Links shreddet keine Daten.
4. Grenzen: Anzahl Checkpoints, Größe von `metadata`, Größe der Orphan-Datei, Paginierung von `list`.
5. Verhalten bei `ENOSPC`, geschlossener Runtime, Abbruch (Cancellation) einzelner `await`-Punkte.
6. Der Zustand „Degraded“: SPEC D-21 definiert ihn für den Store, der Checkpoint-Store hat keinen.
7. Authentizität von Manifesten: BLAKE3 sichert Integrität, nicht Herkunft.

### 3.4 Zentraler Konzeptwiderspruch (D22, S1)

Die Barriere „`last_tx > meta.tx_id` ⇒ Fehler“ gilt in `restore_checkpoint`, in `CheckpointGuard::rollback` und in der Orphan-Recovery. Ein Rollback auf `tx_id` hat aber nur dann etwas zu tun, wenn **neuere** Commits existieren, und genau diese sperrt die Barriere. Der Rollback gelingt damit nur, wenn nichts zurückzusetzen ist. Zeitreise (README: „Time-Travel“) und Agenten-Rollback sind so entweder wirkungslos oder hängen an einer nicht definierten Bedeutung von `tx_id` (Stand *vor* oder *nach* dem Schritt?). Der Widerspruch ist in keiner Doku aufgelöst und muss vor jeder Detailarbeit entschieden werden (Abschnitt 4.7, ADR-C4).

## 4. Soll-Zustand (normativ)

**MUSS**, **DARF NICHT** und **SOLL** sind im Sinne von RFC 2119 zu lesen. Jede Anforderung trägt eine ID (R-…) und ist in Abschnitt 6 einem Test zugeordnet.

### 4.1 Garantien und Nicht-Ziele

| ID | Garantie |
| --- | --- |
| G1 | **Keine verlorene Pflicht.** Jede übernommene Rollback- oder Unpin-Pflicht ist stets in genau einem Zustand: erledigt, aktiv oder im Journal (inklusive `Blocked` und `Failed`). Sie wird nie ohne Eintrag im Bericht verworfen. |
| G2 | **Crash-Atomarität.** Jede Mutation ist an jeder Crash-Stelle entweder vollständig sichtbar oder gar nicht; Recovery ist idempotent und vollendet oder macht rückgängig. |
| G3 | **TxId-Eindeutigkeit.** Pro Namespace wird nie eine TxId zweimal committet oder vergeben; der Zähler fällt nie zurück. Unsicherheit beim Öffnen ⇒ Fehler, nie Raten. |
| G4 | **Pin-Bilanz.** Pins der Engine = Referenzen aus Manifesten + Journal (Abgleich beim Öffnen, Befund D1/D7). |
| G5 | **Mandanten-Isolation** auf drei Ebenen: Schlüsselraum, Journaldateien und Wirkung eines Rollbacks. |
| G6 | **Kein Wiederaufleben** gelöschter Daten (SPEC I-3) durch Restore, Klon oder Orphan-Recovery. |
| G7 | **Fail-closed.** Korruption, unlesbare Zustände und Port-Fehler führen zu typisierten Fehlern oder zum Zustand `Degraded`, nie zu Leer-Defaults. |
| G8 | **Drop-Pfad:** ohne I/O, ohne Panik, ohne Fehlermöglichkeit; auch beim Unwinding und bei beendeter Runtime. |

**Nicht-Ziele:** verteilte Checkpoints, verzweigende Zeitlinien, Authentizität gegen Angreifer mit Schreibzugriff auf den Storage (optional MAC, ADR-C5), automatische „Force“-Wiederherstellung ohne Bestätigung.

### 4.2 Begriffe

- **Collection-Domäne:** TxIds in `[1, MAX_COLLECTION_SEQUENCE]`. **Interne Domäne:** `[INTERNAL_BASE, u64::MAX)`; dort liegen ausschließlich Verwaltungs-Writes des Checkpoint-Stores.
- **Checkpoint:** Name + `seq_no` + `tx_id` (Collection-Domäne, **Stand nach dem letzten enthaltenen Commit**, so wird `tx_id` fortan definiert) + `collection_id` + `metadata`.
- **Pflicht (Obligation):** ein Eintrag im Journal: `PinIntent { seq }`, `RollbackObligation { tx_id, namespace }` oder `RestoreIntent`.
- **Systempartition:** Schlüsselraum der Checkpoint-Metadaten, der von `rollback_to_tx` nicht berührt wird (4.3).

### 4.3 Port-Vertrag (ADR-C1, Blocker für Restore)

Die folgenden Zusicherungen fehlen im Port und müssen in `contextra-ports` als Vertrag samt Konformanztests (`contextra-testkit`) festgeschrieben werden. Der Store prüft sie über eine neue Methode `StorageEngine::capabilities()`; fehlt eine Zusicherung, schlägt die betroffene Operation mit `CapabilityUnsupported` fehl (G7).

| ID | Zusicherung | Behebt |
| --- | --- | --- |
| P1 | `rollback_to_tx(tx)` entfernt nur Versionen der **Collection-Domäne** mit `tx_id > tx`. Versionen der internen Domäne bleiben unberührt. | D2, D14 |
| P2 | Neue Methode `last_collection_tx_id()` = Maximum der committeten Collection-TxIds (nicht „zuletzt committet“). `last_tx_id()` bleibt unverändert und wird vom Crate nicht mehr für Barrieren benutzt. | D2 |
| P3 | `pin_checkpoint(seq)` und `unpin_checkpoint(seq)` sind **zählend**; `unpin` eines nicht gepinnten Standes liefert `Ok` (kein Unterlauf). Der Store zählt zusätzlich selbst und ruft den Port nur bei Übergängen 0→1 und 1→0 auf; damit funktionieren zählende und idempotente Engines. | D1, D7 |
| P4 | `rollback_to_tx_if_last(tx, expected_last_collection_tx)`: atomarer Vergleich und Rollback (CAS). Alternativ ein Quiesce-Handle, das Schreiber bis zum Ende des Rollbacks aussperrt. | D14 |
| P5 | `Vfs` bietet `hard_link`, `file_id(path) -> (dev, ino)` und `try_lock_exclusive(path)` (Einzel-Schreiber-Sperre pro Zustandsdatei). | D12, D18 |

Bis P1–P4 vorliegen, ist die Betriebsart `Restore` deaktiviert; alle anderen Operationen funktionieren.

### 4.4 Namen, Schlüssel, Formate

- **R-NAME-1** Namespace: `[A-Za-z0-9._-]{1,64}`, nicht `.` oder `..`, kein Präfix `__`. Checkpoint-Name: 1–256 **Bytes** UTF-8, ohne Steuerzeichen, ohne `/`, `\\`, `:` und NUL, nicht `.` oder `..`, kein Präfix `__sys`. `collection_id` wird gleich validiert (ohne Namensbeschränkung auf `__sys`). Die Validierung geschieht in einem `Namespace`-Newtype und `CheckpointName`-Newtype (Parse, don't validate); der Public-API-Eintritt ist nur über diese Typen oder `TryFrom<&str>`.
- **R-KEY-1** Schlüsselraum: Nutzer-Checkpoints unter `{ns}:ckpt:{name}`, Systemdaten (HWM, Seal) unter `{ns}:sys:{kind}`. Ein Nutzername kann nie einen Systemschlüssel erreichen, weil `:` im Namen verboten ist. Die Präfixe verschiedener Namespaces sind disjunkt, weil `:` im Namespace verboten ist.
- **R-MAN-2** Manifest v2: `{ format_version: 2, namespace, name, collection_id, seq_no, tx_id, created_at, metadata_c14n: String, components: [] , checksum }`. `metadata_c14n` ist **kanonisches JSON (RFC 8785)**, als String gespeichert; die Prüfsumme wird über die gespeicherten Bytes gebildet, nicht über eine erneute Serialisierung. `checksum = BLAKE3(derive_key("contextra-checkpoint manifest v2"), len-prefixed Felder)`. Sie bindet Namespace und Name; beim Laden MUSS `manifest.namespace` und `manifest.name` mit dem Key übereinstimmen. `components` entfällt aus der Prüfsumme, solange es keine Funktion hat, und wird als leere Liste geschrieben (Entfernen = spätere Formatversion).
- **R-MAN-3** Legacy (v1 mit Checksumme, nackte `CheckpointMeta`): nur lesend in `migrate()`, das unter `write_lock` auf v2 hochschreibt; danach `allow_legacy_read = false` (Default nach einer Release-Stufe). Jeder Legacy-Treffer erhöht den Zähler `checkpoint_legacy_reads_total`.
- **R-MAN-4** `list` und `get` brechen bei defekten Manifesten nicht ab: Ein defekter Eintrag wird als `CorruptEntry { key, reason }` gemeldet (Teil der Ergebnisstruktur) und erhöht `checkpoint_corrupt_manifests_total`; `open` MUSS jedoch scheitern, wenn der Zähler-Eintrag oder mehr als ein konfigurierbarer Anteil der Einträge defekt ist (G3/G7). `metadata` ≤ 64 KiB und Verschachtelungstiefe ≤ 32; Nutzer dürfen keine schutzbedürftigen Klartexte ablegen (ENTSCHEIDUNGEN D-18).
- **R-FMT-1** Alle persistenten Formate tragen `format_version`, werden mit `#[serde(deny_unknown_fields)]` gelesen (außer in der Migration) und haben ein Fuzz-Target.

### 4.5 TxId-Vergabe und Zähler

- **R-TX-1** Jede Verwaltungs-Mutation verbraucht genau **eine** TxId. HWM-Writes beziehen ihre eigene TxId aus demselben Zähler (kein `BASE + new_hwm`), sodass keine ID zweimal committet wird (D3).
- **R-TX-2** `open` liest Zähler, Scan und `last_tx_id` und **scheitert** bei jedem Lese-, Parse- oder Plausibilitätsfehler (D4). Ausnahme ist nur der erste Start (Zählerschlüssel nachweislich nicht vorhanden **und** Namespace leer). Der Scan verwendet `scan_prefix_bounded` und hält nie alle Werte im Speicher.
- **R-TX-3** `shutdown` schreibt einen **Seal** (exakter nächster Zählerwert); `open` setzt bei vorhandenem gültigem Seal exakt dort fort und verbrennt keine Batch-Reste. Ohne Seal (Crash) beginnt der Zähler bei `HWM + 1`.
- **R-TX-4** Der Vorrat (1 000 000 pro Namespace) wird überwacht: Gauge `checkpoint_tx_budget_remaining`, Warnung bei ≤ 20 %, Fehler-Log bei ≤ 5 %. Bei Erschöpfung liefert der Store den typisierten Fehler `TxBudgetExhausted` und wechselt in `ReadOnly`; Lesen bleibt möglich. Langfristig entscheidet ADR-C2 (Erweiterung der internen Domäne oder Engine-API `put_system` ohne TxId-Vorrat).

### 4.6 Pins und Index

- **R-IDX-1** Primärindex `by_name: BTreeMap<CheckpointName, CheckpointMeta>`; Sekundärindex `by_seq: BTreeMap<u64, BTreeSet<CheckpointName>>`; `pin_refs: BTreeMap<u64, u32>` wird daraus abgeleitet und beim Öffnen mit der Engine abgeglichen (G4).
- **R-IDX-2** Der Index ist ein **Lese-Cache**. Mutationen laufen nur unter `write_lock`; jeder Zugriff, der einen Snapshot aus dem Storage anwendet (`list`), prüft eine `cache_epoch` (atomarer Zähler, bei jeder Mutation erhöht) und verwirft den Snapshot bei Abweichung (D15). Der `RwLock` wird nie über ein `.await` gehalten (Lint `await_holding_lock` bleibt `deny`).
- **R-IDX-3** `create` mit vorhandenem Namen **ersetzt** (bestehende Semantik bleibt, ist dokumentiert und getestet). Reihenfolge der Pins beim Ersetzen: neuen Pin setzen → Manifest schreiben → alten Pin freigeben, jeweils über Journal (4.9).

### 4.7 Operationen

**Restore- und Rollback-Semantik (Auflösung von D22).** Ein Rollback verwirft Commits **nach** `checkpoint.tx_id`. Er ist destruktiv und läuft deshalb zweistufig:

1. `restore_plan(name) -> RestorePlan { checkpoint, discard_after_tx, observed_last_collection_tx, affected_checkpoints, plan_id }` (rein lesend, `plan_id` = BLAKE3 über die Felder).
2. `restore_checkpoint(plan)` führt `rollback_to_tx_if_last(plan.discard_after_tx, plan.observed_last_collection_tx)` aus. Hat sich `last_collection_tx_id` geändert, schlägt der Aufruf mit `PlanStale` fehl; ein Retry braucht einen neuen Plan. Die bisherige „Serialization barrier violation“ entfällt als Fehlerklasse.

Voraussetzung ist die Richtlinie `RestorePolicy::EngineExclusive` (**Default**, einzige andere Stufe: `Forbidden`): Der Store besitzt die Engine allein oder alle Mandanten sind einverstanden, weil `rollback_to_tx` engine-global wirkt (D13). Eine Engine, die von mehreren Mandanten geteilt wird, MUSS `Forbidden` konfigurieren; Restore und Guard-Rollback liefern dann `RestoreForbidden`.

| Operation | Ablauf (jeder Schritt = Crash-Schnitt) | Postbedingung |
| --- | --- | --- |
| `create(name, …)` | Validieren (`seq_no ≤ last_seq_no`, `tx_id` in Collection-Domäne) → `write_lock` → **Journal: `PinIntent(seq)`** → Pin (0→1) → Manifest-Put/Commit/Flush → alten Pin freigeben → Journal-Einträge schließen → Index | Nach jedem Schnitt gilt G4: Recovery liest den Intent, prüft das Manifest und schließt oder macht rückgängig |
| `drop(name)` | `write_lock` → Delete-Commit → **Index sofort entfernen** → `unpin` mit Journal-Intent; schlägt `unpin` fehl, bleibt `PinIntent(release)` im Journal und der Aufruf meldet `Ok` mit Warnung im Bericht (D8) | Idempotent; Retry ist harmlos |
| `restore(plan)` | Policy und Gate prüfen → **Journal: `RestoreIntent{plan_id, tx, expected}`** (fsync) → CAS-Rollback → Checkpoints mit `tx_id > plan.discard_after_tx` atomar droppen (Batch in der Systempartition) → Intent schließen → Cache neu laden | Crash nach Intent: `open` führt den Rollback idempotent zu Ende oder meldet `PlanStale` |
| `open` | Journal laden (Korruption ⇒ Fehler und Quarantäne) → Zähler/Seal prüfen (R-TX-2) → Manifeste scannen → Pin-Bilanz herstellen → offene Intents abarbeiten (in dieser Reihenfolge) → `RecoveryReport` | Bericht enthält `recovered`, `blocked`, `failed` je mit Grund |
| `shutdown` | Neue Mutationen abweisen (`Closed`) → laufende abwarten → Flusher beenden und joinen → Seal schreiben | Kein verwaister Hintergrundtask |

**Recovery-Regeln.** Pflichten werden nach `tx_id` **absteigend** abgearbeitet; vor jeder wird `last_collection_tx_id` neu gelesen (D10). Eine nicht ausführbare Pflicht wird `Blocked { reason }` im Journal und im `RecoveryReport.blocked`, **nie gelöscht**. Aufheben kann sie nur `resolve_blocked(id, Discard | Retry)` mit Audit-Log. `RecoveryReport` ist `#[non_exhaustive]`.

### 4.8 `CheckpointGuard`

Zustandsautomat: `Armed → { Committed | RolledBack | Failed(tracked) | Orphaned }`. Es gibt keinen Zustand „verbraucht ohne Spur“.

- **R-GRD-1** Konstruktoren: `store.arm_guard(tx, Durability).await`. `Durability::Durable` (Default für `for_agent_step`) schreibt `RollbackObligation` (fsync) **vor** der Rückgabe; `Durability::Volatile` ist Opt-in und dokumentiert, dass ein Prozess-Crash keinen Rollback garantiert. Die frei konstruierenden `new`, `with_clock` und `for_agent_step*` (je mit eigener Registry auf festem Pfad, D12) sind `#[deprecated]` und werden entfernt.
- **R-GRD-2** `commit(self).await` (für `Durable` async) schließt die Pflicht **vor der Rückgabe** dauerhaft, sonst könnte die Recovery nach einem Crash einen bereits bestätigten Schritt zurücksetzen. Für `Volatile` gibt es `commit()` synchron ohne Flush. Es gibt keinen ungetrackten Hintergrund-Flush mehr.
- **R-GRD-3** `rollback(self).await`: Die Pflicht bleibt bis zum erfolgreichen Rollback im Journal. Bei Fehler bleibt der Guard im Zustand `Failed`; die Pflicht ist weiter registriert, der Fehler ist typisiert (`RollbackError { kind, tx, source }`). `rollback_blocking` ist nur hinter dem Feature `blocking` erhältlich und verhält sich identisch.
- **R-GRD-4** `Drop` in `Armed`: infallible Insert in die Registry (`parking_lot::Mutex`, kein Poisoning, keine Allokation im Fehlerfall über vorab reservierte Kapazität), dann nicht blockierendes `Notify` an den Flusher des Stores. Kein I/O, kein `block_on`, kein `spawn` auf einer möglicherweise beendeten Runtime. Die Registry hat ein Limit (`max_obligations`, Default 100 000); das Limit wird bei `arm_guard` geprüft (Fehler `TooManyObligations`), nie im `Drop`.
- **R-GRD-5** Guards tragen Namespace und Store-Instanz; die Recovery eines Stores berührt nur Pflichten seines Namespaces (G5).

### 4.9 Journal (Orphan-Registry v2)

- **R-JNL-1** Ein Journal pro `(state_dir, namespace)`; `state_dir` ist ein **Pflichtparameter** (kein CWD, kein `temp_dir`). Die Datei heißt `{ns}.journal.v2` und wird beim Öffnen über `try_lock_exclusive` gesperrt (zwei Instanzen auf derselben Datei sind ein Fehler `JournalLocked`).
- **R-JNL-2** Format: `magic | version | body_len | BLAKE3(body) | body(JSON)`. Schreiben ausschließlich über `Vfs::write_atomic` (Temp, fsync, Rename, Verzeichnis-fsync). Der Default nutzt das produktive Vfs, nicht `std::fs`.
- **R-JNL-3** Laden: fehlende Datei ⇒ leer; **jede andere Abweichung** (Prüfsumme, Version, Parse) ⇒ Datei in `*.corrupt-{ts}` umbenennen und `Corruption` zurückgeben; nur `RecoveryPolicy::DiscardCorruptJournal` (explizit, Audit-Log) setzt mit leerem Journal fort (D11).
- **R-JNL-4** Persistieren ist **serialisiert** durch einen Flusher-Task und eine Generationsnummer: Es wird nur geschrieben, wenn `generation > persisted_generation`; Schreiben läuft ausschließlich dort (nie synchron in `clear_*`, nie auf einem Runtime-Worker ohne `spawn_blocking`). `clear_*`, `drain_*` und `register_*` ändern nur den Speicher und erhöhen die Generation; `is_dirty` entfällt.
- **R-JNL-5** Die globalen No-op-Funktionen (`global_orphan_registry`, `register_*`, `get_*`, `clear_*`, `await_pending_rollbacks`, `pending_rollback_count`, `orphaned_checkpoint_count`) werden entfernt (0.2.0). Bis dahin schlagen sie **laut** fehl (`debug_assert` ist verboten, also `tracing::error!` und Zähler), nicht still.

### 4.10 Nebenläufigkeit

**Lock-Hierarchie (Erwerb nur von oben nach unten):** `write_lock` (tokio) → `hwm_lock` (tokio) → `index` (RwLock, sync) → `registry` (Mutex, sync, Blatt). Kein synchroner Lock wird über `.await` gehalten. I/O erfolgt nie unter `index` oder `registry`.

- **R-CON-1 Cancellation-Safety:** Jede `pub async fn` dokumentiert ihr Abbruchverhalten und hat einen Test, der an jedem `.await` abbricht (Timeout-Injection). Zielzustand: jeder Abbruch hinterlässt Journal-Intents, die die Recovery vollendet (G1/G2). `create` nach Pin, aber vor Manifest-Commit: `PinIntent` liegt im Journal; kein Leck.
- **R-CON-2** `PersistentCheckpointStore<S>` ist `Send + Sync`, wenn `S: Send + Sync`; alle Futures sind `Send` (statische Assertion im Crate).
- **R-CON-3** Der synchrone `new` und `new_with_orphan_registry` sind `#[deprecated]` und nur hinter `feature = "blocking"` verfügbar; sie dokumentieren, dass Storage-Futures runtime-unabhängig sein müssen. Der Normalfall ist `open(..).await`.
- **R-CON-4 Uhr:** `monotonic_timestamp_ms` liefert **streng** monotone Werte (`prev + 1` bei Gleichstand) und wird beim Öffnen mit dem höchsten persistierten `created_at` initialisiert. `with_clock` ist nur vor dem Teilen der Registry erlaubt (Builder statt `Arc::get_mut`); der Store besitzt die Uhr und gibt sie an Guards und Journal weiter.

### 4.11 Hardlink-Cloner

Der Cloner arbeitet auf einer **Liste**, nicht auf einem Verzeichnis-Listing: neuer Port `SnapshotSource { visible_files(seq) -> Vec<SstRef { name, len, blake3 }>, manifest_bytes(seq) }`, geliefert von der Engine (ADR-C6). Ohne diesen Port ist `create_hardlink_clone` mit `CapabilityUnsupported` deaktiviert.

1. Staging-Verzeichnis `{target}.staging-{uuid}` anlegen; Dateinamen validieren (nur `[A-Za-z0-9._-]`, kein Symlink, keine `.tmp`, keine Pfadtrenner).
2. Je Datei `Vfs::hard_link`; danach `file_id` vergleichen (gleiches `(dev, ino)`), sonst Fehler `InodeMismatch`.
3. **Copy-Fallback nur bei `EXDEV`** (Linux 18, Windows `ERROR_NOT_SAME_DEVICE` 17 – plattformspezifisch getrennt, nicht als Rohzahl) **und** `CrossDevicePolicy::Copy` (Default). Kopie über Temp-Datei, fsync, Rename, BLAKE3-Vergleich mit `SstRef.blake3`. Jede Datei meldet `LinkKind::{Hardlink, Copy}`; das Ergebnis enthält `fallback_copies`. Andere Fehler (EEXIST, EACCES, ENOSPC) sind harte Fehler.
4. `CLONE_MANIFEST` (Version, `seq_no`, Dateiliste mit Größe und Hash, `manifest_bytes`, `wal_tail_offset: Option<u64>`) wird zuletzt atomar geschrieben; Verzeichnis-fsync; **Rename des Staging-Verzeichnisses** in das Ziel ist der Commit-Punkt.
5. Bei jedem Fehler wird das Staging-Verzeichnis entfernt; `open` räumt übrig gebliebene `*.staging-*` auf. `wal_tail_offset` ist nur dann `None`, wenn die Engine `wal_included = false` meldet; ein Klon ist ausdrücklich **SST-konsistent bei `seq_no`**, nicht allein wiederherstellbar.
6. Klone werden in der Systempartition registriert (`{ns}:sys:clone:{id}`) und haben `remove_clone(id)`, das nur Verzeichnisse mit gültigem `CLONE_MANIFEST` löscht. Der Default-Pinner `()` entfällt; ein Pinner ist Pflicht.
7. Dateisystemaufrufe laufen über `Vfs` oder `spawn_blocking`; unter Loom wird ein echtes Vfs-Modell statt fester Rückgabewerte verwendet.

### 4.12 Erasure und Restore-Schutz (SPEC K-54, A-5, E5)

- **R-ERA-1** Der Store wird mit `ErasurePolicy::{Unmanaged, Gated(Arc<dyn ReadGate>)}` konstruiert. Profil *Regulated* verlangt `Gated`; `Unmanaged` ist im Builder nur für andere Profile erlaubt.
- **R-ERA-2** `restore` prüft Gate **und** persistenten Floor (A-5): `Erased`, wenn `gated_seq > meta.seq_no` und der Checkpoint nicht `Rewritten` ist. Die Prüfung wird nach der Plan-Phase und unmittelbar vor dem CAS wiederholt (Epoch-Vergleich bleibt erhalten).
- **R-ERA-3** `CheckpointErasure` (Layer `LAYER_CHECKPOINTS`) enumeriert Manifeste, Journal-Einträge und **Klone** im Scope der Löschung. Manifeste, die gelöschte Schlüssel erreichen könnten, werden `Tainted` und gedroppt oder `Rewritten`. Klone sind nicht umschreibbar (geteilte Inodes): betroffene Klone werden gelöscht, bei `LegalHold` liefert der Layer `LegalHold`. `purged = true` gilt erst nach Räumung aller drei.

### 4.13 Fehler, Grenzen, Beobachtbarkeit

- **R-ERR-1** Eigener Fehlertyp `CheckpointError` (`#[non_exhaustive]`, `thiserror`), mit Varianten `InvalidName`, `NotFound`, `Corruption { key }`, `JournalLocked`, `TxBudgetExhausted`, `PlanStale`, `RestoreForbidden`, `Erased`, `CapabilityUnsupported`, `Storage(source)`, `Io(source)`, `Closed`; `From<CheckpointError> for ContextraError` bewahrt die Kompatibilität. Integritätsfehler sind nie `Serialization`.
- **R-LIM-1** Grenzen als `CheckpointLimits` (konfigurierbar, Defaults): 10 000 Checkpoints/Namespace, `metadata` 64 KiB, Journal 100 000 Einträge, `list_page(after, limit)` berührt nie mehr als `limit` Einträge im Speicher.
- **R-OBS-1** Zustand `StoreHealth { Healthy, Degraded(reason), ReadOnly(reason), Closed }`; `ENOSPC` bei Manifest oder Journal ⇒ `ReadOnly` (analog SPEC D-21), Wiederaufnahme nur explizit. Metriken: `checkpoint_duration_seconds{op,status}`, `checkpoint_orphan_pins`, `checkpoint_orphan_checkpoints`, `checkpoint_blocked_obligations`, `checkpoint_skipped_rollbacks_total`, `checkpoint_tx_budget_remaining`, `checkpoint_corrupt_manifests_total`, `checkpoint_legacy_reads_total`. Die Label `status="rollback"` wird nur bei tatsächlichem Rollback vergeben (nicht im Drop).

### 4.14 Öffentliche API und Kompatibilität

- 0.x-Versionierung; Breaking Changes gebündelt in **0.2.0**: `#[non_exhaustive]` auf `CheckpointMeta`, `StateCheckpoint`, `RecoveryReport`, `HardlinkCloneResult`; Newtypes für Namespace und Name; Entfernung der Deprecated-Funktionen (R-JNL-5) und der Aliasse (`close`, `checkpoint_guard_skipped_rollback_count`, `into_workflow_state`); Default-Implementierungen von `CheckpointRegistry::recover_*` entfallen (D20).
- `CheckpointMeta::to_workflow_state` verwendet bisher `BLAKE3("seq-N")` und bindet weder Inhalt noch Mandant. Neu: `graph_hash = BLAKE3(derive_key(ctx), namespace | seq_no | tx_id | manifest.checksum)`. Folge: `take_snapshot` und Manifest-Zustand stimmen überein. Nutzer des alten Hashes (`contextra-db`, `contextra-engine`) sind vor der Änderung zu prüfen (ADR-C7).
- **R-DEP-1** Abhängigkeiten = `Cargo.toml`: `contextra-types`, `contextra-ports`, `bytes`, `tokio`, `tracing`, `serde`, `serde_json`, `parking_lot`, `blake3`, (neu) `thiserror`. Die `mvcc`-Implementierung von `SnapshotPinner` wandert in `contextra-mvcc` oder `contextra-engine` (Ring-Regel); `#![allow(unexpected_cfgs)]` entfällt; die Doku in `lib.rs` wird korrigiert (W1).

## 5. Offene Entscheidungen (ADR-Kandidaten)

| ADR | Frage | Empfehlung |
| --- | --- | --- |
| C1 | Domänentrennung bei `rollback_to_tx`, `last_collection_tx_id`, zählende Pins, CAS-Rollback im Port | Wie 4.3 (P1–P5); Voraussetzung für Restore |
| C2 | TxId-Vorrat (1 M) | Erst Überwachung und Seal (R-TX-3/4), dann `put_system` ohne Vorrat oder erweiterte interne Domäne |
| C3 | Guard-Durability-Default | `Durable` bei `for_agent_step`, `Volatile` nur explizit; Kosten (ein fsync pro Schritt) im Bench ausweisen |
| C4 | Bedeutung von `tx_id` und Restore-Semantik | Stand nach dem letzten Commit; zweistufiger Plan mit CAS; `EngineExclusive` als Default (4.7) |
| C5 | Manifest-Authentizität (MAC) | Optional über einen von außen injizierten Signer-Port; nicht im Crate (Ring) |
| C6 | `SnapshotSource`-Port für den Cloner | Ja; Cloner ohne Dateiliste der Engine ist nicht korrekt zu machen (W5, D18) |
| C7 | `graph_hash`-Definition | Wie 4.14; Migration der Verwender |

## 6. Verifikation

### 6.1 Befund → rot werdender Test

| Befunde | Test |
| --- | --- |
| D1 | Zwei Namen auf derselben `seq_no`; Ersetzen von A; B bleibt lesbar und gepinnt (Referenz-Engine mit zählenden Pins) |
| D2, D3, D14 | Referenz-Engine mit Domänentrennung: Restore lässt Manifeste und HWM unberührt; TxId wird nie zweimal committet (Zählung in der Engine) |
| D4, D5, D16 | Property-Test: beliebig beschädigter Zähler/Manifest/Name ⇒ `open` Fehler oder typisierter Eintrag, nie Neustart bei 0; Name `__sys_tx_counter__` und `a:b` abgelehnt |
| D6 | Zähler nahe 1 000 000: Warnmetrik, `TxBudgetExhausted`, `ReadOnly`; 10 000 Neustarts mit Seal verbrennen keine IDs |
| D7, D8, D9, D10, D22 | Crash-Matrix (6.2); Guard `rollback` mit Engine-Fehler ⇒ Pflicht bleibt im Journal; Recovery meldet `Blocked` statt zu löschen |
| D11, D12 | Journal: Kill zwischen Temp-Write und Rename (CrashVfs); korrupte Datei ⇒ `Corruption` und Quarantäne; zwei Instanzen ⇒ `JournalLocked`; Loom: `register` ∥ `flush` ∥ `clear` ohne Verlust der neueren Generation |
| D13 | Zwei Namespaces auf einer Engine: `RestorePolicy::EngineExclusive` verweigert, wenn ein zweiter Store aktiv ist; `Forbidden` verweigert immer |
| D15 | Loom: `list` ∥ `create` ∥ `drop` – kein Geisterobjekt, kein Verlust (Epoch-Prüfung) |
| D17 | Property-Test: `monotonic_timestamp_ms` streng monoton, auch bei rückwärts springender Uhr und nach Neustart |
| D18, D19 | Cloner mit `.tmp`, Symlink, `EEXIST`, `EXDEV`, `ENOSPC`, Crash zwischen Link und Rename; Stress: `shutdown` wartet auf Flusher; `blocking`-Konstruktor auf Current-Thread-Runtime |
| D20, D21 | Konformanz-Suite (`contextra-testkit`) für P1–P5; Referenz-Engine mit MVCC-Versionen, zählenden Pins und Fehlerinjektion ersetzt die No-op-Engines in allen Crash- und Guard-Tests |
| W1–W8 | CI-Gates: `cargo deny`, `unexpected_cfgs` ohne `allow`, Doku-Linter, der `lib.rs`-Abhängigkeitsliste mit `Cargo.toml` vergleicht, und ein Test, der jede `AGENTS.md`-Invariante einem Testnamen zuordnet |

### 6.2 Crash-Matrix (alle über `CrashVfs` und eine Referenz-Engine, Kill nach jedem Schritt)

| ID | Operation | Schnitte |
| --- | --- | --- |
| CC-01–06 | `create` | nach Intent; nach Pin; nach Manifest-Put; nach Commit; nach Flush; nach Alt-Unpin |
| CC-07–09 | `drop` | nach Delete-Commit; nach Index; nach Unpin-Intent |
| CC-10–14 | `restore` | nach Plan; nach RestoreIntent; nach CAS-Rollback; nach Drop der Folge-Checkpoints; nach Intent-Close |
| CC-15–17 | Guard | nach `arm`; nach Engine-Commit vor `commit()`; während `rollback` |
| CC-18–20 | Journal | Temp-Write; Rename; Verzeichnis-fsync |
| CC-21–23 | Cloner | nach Link; nach Manifest-Write; vor Staging-Rename |
| CC-24 | Doppelter Crash | Crash während der Recovery von CC-xx |

Erwartung je Schnitt: nach `open` gilt G1–G4; ein zweites `open` ändert nichts (Idempotenz).

### 6.3 Weitere Werkzeuge

- **Modellbasierter Proptest** (Zustandsautomat gegen ein Referenzmodell) für `create`/`drop`/`restore`/Guard-Sequenzen.
- **Loom-Modelle:** `allocate_tx` ∥ `allocate_tx` mit HWM-Wechsel; Index-Epochen; Journal-Generationen; Guard-`Drop` ∥ Recovery.
- **Fuzzing:** Manifest-v1/v2-Decoder, Journal-Decoder, `CLONE_MANIFEST`.
- **Mutationstests** über `mutants-guarantees.toml` für G1–G4; **Miri** für Index und Journal; **Bench** mit Grenzwerten (`create` p99, `list` bei 10 000 Einträgen, Kosten von `Durable`).
- **Statik:** Clippy (`deny`-Liste des Workspace), `await_holding_lock`, `cargo public-api` als API-Snapshot, `#![forbid(unsafe_code)]` bleibt.

### 6.4 Definition of Done

1. G1–G8 haben je einen Test, der bei Entfernen der Maßnahme rot wird; Mutationsrate in `mutants-guarantees.toml` ≥ Schwellwert des Workspace.
2. Crash-Matrix CC-01…CC-24 grün, jeweils mit zweitem `open`.
3. Keine Doku-Aussage ohne Test oder Gate (W1–W8 geschlossen); `README`, `API.md`, `lib.rs` und `AGENTS.md` stimmen mit dem Code überein und werden aus ihm geprüft.
4. Keine Finding-ID D1–D22 offen oder mit ADR und Termin versehen.
5. `cargo test -p contextra-checkpoint --locked`, Loom, Fuzz-Smoke und Bench laufen in der CI.

## 7. Umsetzungsplan

| Phase | Inhalt | Abhängigkeit | Ausstiegskriterium |
| --- | --- | --- | --- |
| P0 | Reine Korrekturen ohne Verhaltensänderung an Persistenz: Doku und Cfg (W1, W6), Namen/Schlüssel-Validierung (D5, W2), strenge Zeitstempel (D17), Tests als Gründe-Tests für die Findings anlegen (rot) | – | W1, W2, W6 geschlossen; D5 und D17 grün |
| P1 | Fail-closed `open` (D4), HWM-ID-Fix (D3), Seal und Budget (D6); Journal v2 mit Vfs, Sperre, Quarantäne, Flusher (D11, D12) | P0 | Crash-Matrix CC-18–20 und Zählertests grün |
| P2 | **ADR-C1/C4/C2 entscheiden**, Port-Vertrag P1–P5, Referenz-Engine und Konformanz-Suite im Testkit (D21) | – (parallel zu P1) | Suite grün gegen Referenz-Engine und gegen `contextra-store` |
| P3 | Index nach Name, Pin-Bilanz, Intents, Manifest v2 mit Migration (D1, D7, D8, D15, D16) | P1, P2 | CC-01–09 grün; Migration getestet |
| P4 | Guard-Zustandsautomat, Recovery-Regeln, Restore-Plan mit CAS und Policy (D9, D10, D13, D14, D22) | P2, P3 | CC-10–17, CC-24 grün |
| P5 | `SnapshotSource`, neuer Cloner, Klon-Registry (D18, W4, W5) | P2 (ADR-C6) | CC-21–23 grün |
| P6 | Erasure: Floor, `CheckpointErasure`, Klon-Löschung (W7) | P3, P5, Engine-Floor (A-5) | T-DEL-1 und `TST-CKPT-RESTORE-3` grün |
| P7 | 0.2.0-Breaking-Release: Newtypes, `CheckpointError`, Entfernungen (D19, D20, W3) | P1–P6 | API-Snapshot freigegeben, Changelog |

**Reihenfolge-Begründung.** P0/P1 sind risikoarm und beseitigen die Daten-Verlust-Pfade (D3–D6, D11). P2 ist der kritische Pfad: Ohne definierten Port-Vertrag sind Restore und Guard-Rollback nicht korrekt zu implementieren. Bis dahin bleibt Restore per `CapabilityUnsupported` abgeschaltet, statt mit falscher Semantik zu laufen.

## 8. Annahmen und offene Prüfpunkte

- Alle Befunde sind statisch aus dem Quelltext abgeleitet und werden in P0 zunächst als rote Tests reproduziert; ein Befund, der sich nicht reproduzieren lässt, wird mit Begründung gestrichen.
- Die produktive LSM-Engine, `contextra-db`/`contextra-engine` als Verwender und das tatsächliche `Vfs`-Produktivverhalten (insbesondere `write_atomic` auf Windows) wurden nicht im Detail geprüft; Anforderungen mit Port-Bezug (P1–P5, `SnapshotSource`) sind vor der Umsetzung gegen diese Teile abzugleichen.
- Die Zahlenwerte (Limits, Schwellen, Defaults) sind begründete Startwerte und gelten erst nach Messung im Bench als festgeschrieben.
