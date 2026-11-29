# contextra-mvcc — Ist-Analyse und Soll-Spezifikation

*Stand: 29.11.2026 · Repository `tfufuz1/contextra`, HEAD `56f2fd43b` · Toolchain 1.89 · Rolle: Principal Rust Engineer*

*Analysemethode: vollständige statische Durchsicht von `src/` (lib, seq\_log, snapshot, ssi, tx\_buffer), Crate-Metadaten, Workspace-Gates sowie der Aufrufstellen in `contextra-store` und `contextra-engine`. In der Sandbox ist keine Rust-Toolchain installiert; es wurden **keine Builds und keine Tests ausgeführt**. Alle Aussagen sind deshalb als Code-Befund zu lesen. Was erst ein Test bestätigen muss, ist als \[H\] markiert.*

## 0. Lesehinweise

- **\[C\]** im Code belegt (Datei bzw. Funktion genannt).
- **\[D\]** Widerspruch zwischen Dokumentation und Code oder zwischen zwei Dokumenten.
- **\[H\]** Hypothese. Vor der Umsetzung mit einem Regressionstest reproduzieren.
- **P0** Korrektheits- oder Integritätsrisiko. **P1** Robustheit, Verfügbarkeit, Compliance. **P2** Wartbarkeit und Dokumentation.
- Im Soll-Teil gelten MUSS, SOLL und DARF NICHT im Sinne von RFC 2119. Invarianten tragen IDs (`INV-…`), Befunde `F-nn`, Arbeitspakete `WP-Mn`.

## 1. Zusammenfassung

`contextra-mvcc` ist ein In-Memory-Kern (Ring 0, Klasse B) aus vier Bausteinen: `SequenceLog` (Versionslog), `SnapshotRegistry` (aktive Snapshots, GC-Horizont), `TxBuffer` (gestagete Schreiboperationen) und `SequenceLogSsiValidator` (Konflikterkennung). Der Crate ist für den heutigen Stand solide abgesichert: 17 Integrationstests, Proptests, ein Loom-Modell für die Registry, ein Anomalie-Checker als Referenz, `unsafe` verboten, Zero-Panic-Lints.

Die Analyse zeigt aber ein Muster: **Die Einzelbausteine sind sorgfältig, die Verträge zwischen den Bausteinen und zum Store sind es nicht.** Mehrere Garantien gelten nur, weil der Aufrufer (`contextra-store`) sich zufällig korrekt verhält, nicht weil die API sie erzwingt.

Die wichtigsten Befunde:

1. **F-01 (P0):** Ein Snapshot kann nach dem Lesen der Sequenznummer und vor der Registrierung durch eine Kompaktierung unterlaufen werden. Die Registry kennt keinen GC-Floor.
2. **F-02 (P0):** Der Orphan-Reaper kann eine Transaktion mitten im Commit entfernen. Der Store behandelt „keine Operationen“ als erfolgreichen Leer-Commit. Ein Commit kann so stumm verloren gehen.
3. **F-03 (P0, latent):** Eine nicht-monotone Commit-Registrierung überschreibt die höhere Sequenz eines Schlüssels. Dann entsteht ein False Negative. Die Doku-Behauptung „0 % False Negatives“ gilt nur unter einer Vorbedingung, die niemand erzwingt.
4. **F-05 (P1):** Der Store übergibt `u64::MAX` als Prune-Grenze, sobald keine Leser existieren. `prune_through` ignoriert diesen Wert bewusst. Ohne Leser wird die SSI-Historie nie bereinigt.
5. **F-13 (P1):** Fehlermeldungen und `Debug`-Ausgaben enthalten Schlüsselbytes. Das widerspricht dem Erasure-Konzept des Projekts.
6. **F-15/F-16 (P1):** Die dokumentierte Sperrenordnung stimmt nicht mit dem Code überein, und Loom deckt nur die Registry ab.

Der Soll-Zustand (Teil 4 ff.) behebt das über sieben Hebel: typisierte Sequenznummern, ein einziger GC-Horizont mit Floor, einen atomaren Commit-Validator, einen Transaktions-Zustandsautomaten, ein erzwungenes Ressourcenmodell, ein datenschutzkonformes und deterministisches Fehlermodell sowie eine Sperrenordnung, die vollständig unter Loom geprüft wird.

## 2. Ist-Stand

### 2.1 Rolle, Abhängigkeiten, Konsumenten

- **Einordnung:** `ring = "0"`, `klasse = "B"`, `maturity = stable`. Workspace-Lints: `unsafe_code = deny`, `unwrap/expect/panic/indexing = deny`, `overflow-checks = true` im Release-Profil.
- **Umfang:** `seq_log.rs` 836 Zeilen, `snapshot.rs` 1 733, `ssi.rs` 1 224, `tx_buffer.rs` 1 435, `lib.rs` 97 (jeweils inklusive Unit-Tests). Dazu 17 Integrationstests, 1 Benchmark, 1 Beispiel.
- **Abhängigkeiten (Cargo.toml):** `contextra-types`, `contextra-ports`, `contextra-sync`, `parking_lot`, `ahash`, `serde`, `bytes`, `thiserror`, `tracing`. Im Quelltext ungenutzt sind `bytes` und `thiserror` \[C: keine `use`-Zeilen\].
- **Konsumenten:** `contextra-store` (`SnapshotRegistry` in Kompaktierung und Erasure, `TxBuffer` und `SequenceLogSsiValidator` im Commit-Pfad und in der Recovery), `contextra-engine` (`TxBuffer`-Orphan-Worker, `ReapPolicy` im Erase-Driver, `SnapshotRegistry` im Erasure-Kontext). `contextra-vector` führt eine eigene, autarke Kopie des `SequenceLog` (`hnsw/seq_log.rs`). Es gibt dafür keine gemeinsame Konformitätssuite.

### 2.2 Komponenten und tatsächliches Verhalten

**SequenceLog** (`seq_log.rs`, `&mut self`, nicht thread-sicher, vom Aufrufer per `RwLock` zu schützen)

- Hält `Vec<SeqLogEntry>` plus `deletions`-Map und `pinned_snapshots: Map<seq, Vec<Zeitstempel>>`.
- `is_visible` durchläuft **alle** Einträge: O(n). Die Semantik hängt von der Einfügereihenfolge ab, nicht von `insert_seq`. Es gibt keine Prüfung auf Monotonie.
- `compact(min_active)` gibt `()` zurück und entfernt Versionen mit `delete_seq < min_active`. Das Feld `compacted_below` wird geschrieben, aber nie gelesen.
- `unpin_snapshot` entfernt den **neuesten** Zeitstempel (LIFO), nicht den des tatsächlich freigegebenen Pins.

**SnapshotRegistry** (`snapshot.rs`)

- `Mutex<BTreeMap<seq, Vec<SnapshotMeta>>>` plus `AtomicU64 min_active_seqno` (Store unter Lock, Load `Acquire`). Leere Registry ⇒ Sentinel `u64::MAX`.
- `register` ist unbegrenzt, `try_register` prüft `max_active_snapshots` (Default 100 000) per Summe über alle Einträge unter dem Lock.
- `pin`/`unpin` arbeiten ohne Handle. `unpin(seq)` entfernt den ältesten Pin dieser Sequenz, unabhängig von Besitzer oder Mandant.
- `revoke_covering_report` und `reap_expired` setzen ein `revoked`-Flag und entfernen die Registrierung. Der Leser muss `is_revoked()` selbst abfragen.
- Der Guard hält `contextra_sync::Arc`. Die Registry ist als einziger Baustein über `contextra-sync` Loom-fähig.

**TxBuffer\<T>** (`tx_buffer.rs`)

- 64 Shards (`RwLock`), Zuordnung `TxId % N`. Je Shard `ops`, `read_sets`, `staged_bytes`. Dazu ein getrennter KV-Schlüsselindex `key_shards` (nur für `T = (Vec<u8>, Vec<u8>)`).
- Budgets: `max_ops_per_tx` 10 000, `max_tx_staged_bytes` 16 MiB, `max_total_staged_bytes` 256 MiB, `max_active_tx` 64 (nicht durchgesetzt), `tx_timeout` 30 s.
- `stage` legt eine Transaktion implizit an (`entry().or_insert_with`). `drain` und `discard` löschen ohne Zustandsprüfung. Es gibt keinen Zustandsautomaten.
- `reap_orphans*` nutzt `try_write` (übersprungene Shards werden nicht nachgeholt) und iteriert nur über `ops`.

**SequenceLogSsiValidator** (`ssi.rs`)

- `RwLock<CommittedWrites>` mit `keys: Map<Schlüssel, seq>` und `seq_index: BTreeMap<seq, Exact|Coarsened>`.
- Bei ≥ 80 % von `max_tracked_keys` (1 Mio.) werden Buckets zu Präfixen (LCP, höchstens 2 je Bucket) vergröbert, bis zu 10 Runden je Aufruf.
- `validate` prüft Punkt-Reads, Präfix-Reads und optional das `SequenceLog` (über `changes_since`). Fail-closed bei `snapshot_seq < pruned_through`.
- Ist `len ≥ max_tracked_keys`, **scheitert jede Validierung mit nicht-leerem ReadSet** mit `Conflict`.
- Funktional ist das konservative OCC-Rückwärtsvalidierung auf Read-Set-Basis, nicht SSI nach Cahill (keine Pivot-Erkennung).

### 2.3 Sperren und Atomics (Ist)

- Registry: ein `Mutex`. SSI: `RwLock<CommittedWrites>`, optional `Arc<RwLock<SequenceLog>>` und `Arc<SnapshotRegistry>`. TxBuffer: 2 × N `RwLock`s, nie verschachtelt.
- Nur die Registry nutzt `contextra-sync`. `ssi.rs`, `tx_buffer.rs` und `seq_log.rs` verwenden `parking_lot` und `std::sync` direkt und sind daher für Loom unsichtbar.
- Der SSI-Write-Lock wird gehalten, während `MetricsSink` (externer Code), `tracing::warn!` und der Registry-Mutex (`longest_active_pin_at`) aufgerufen werden.

### 2.4 Integrationsvertrag im Store (Ist)

Commit-Pfad `lsm/ops/write.rs` (unter `commit_mutex`): `get_read_set` → `drain_kv` → bei leeren Ops **`return Ok(())`** → `ssi_validator.validate` → WAL → `record_commit_keys_with_seq` (nur wenn der konkrete Typ vorhanden ist) → bei Fehlern `forget_from`. Flush-Pfad `compaction.rs`: `prune_bound = min(tx_buffer.min_read_snapshot().unwrap_or(MAX), registry.min_active_seqno())`, danach `prune_through(prune_bound)`.

### 2.5 Test- und Gate-Landschaft (Ist)

Unit- und Integrationstests, Proptests (Determinismus, Sichtbarkeit, Coarsening), ein Loom-Test (`loom_snapshot_registry`), `history_anomaly_checker` als Referenz, Benchmarks, `mutants-guarantees.toml`, Layering- und Unsafe-Gates im Workspace. Das Loom-Modell, `contextra-sync` und die Kapazitätsgrenzen sind vorhanden. Es fehlen Modelle für TxBuffer und SSI sowie Tests, die die Verträge zwischen den Bausteinen prüfen.

## 3. Befundkatalog

### P0 — Korrektheit und Integrität

**F-01 Snapshot-Registrierung ohne GC-Floor (TOCTOU Leser ↔ Kompaktierung)** \[C\] `register(seq)` registriert eine vom Aufrufer **vorher** gelesene Sequenznummer. `min_active_seqno()` liefert bei leerer Registry `MAX`; `min_for_compaction(current)` liefert dann `current`. Ablauf: Leser liest `S`, Kompaktierung berechnet den Horizont `C ≥ S` und entfernt Versionen, die bei `S` noch sichtbar waren, Leser registriert `S`. Die Registry kann den Fehler weder erkennen noch ablehnen. Die Invariante „solange ein Guard lebt, keine GC unterhalb seiner Sequenz“ gilt erst ab der Registrierung.

**F-02 Reaper-Race und stummer Leer-Commit** \[C\] `reap_orphans*` entfernt Transaktionen nach `now − begin > tx_timeout`, unabhängig vom Zustand (kein „Committing“). `validate_pending_ops` meldet `Ok` für eine **unbekannte** Transaktion. `drain_kv` liefert für reaped oder unbekannte Transaktionen eine leere Liste, und der Store macht daraus `Ok(())`. Der Reaper läuft im Engine-Worker außerhalb von `commit_mutex`. Folge: ein lang laufender, aber aktiver Schreiber kann ohne Fehlermeldung als „committed“ gelten, obwohl nichts geschrieben wurde.

**F-03 Nicht-monotone Registrierung kann Konflikte verdecken** \[C, latent\] `CommittedWrites::insert` führt `keys.insert(key, commit_seq)` bedingungslos aus. `record_commit_key*` und `validate_and_record` prüfen keine Monotonie. Eine kleinere Sequenz überschreibt eine größere, und ein späterer Leser mit Snapshot dazwischen sieht keinen Konflikt. Der Store registriert unter `commit_mutex` in aufsteigender Reihenfolge, daher latent. Die API erzwingt es nicht.

**F-04 SSI-Bypass bei ersetztem Validator** \[H\] Der Store hält `ssi_validator: Arc<dyn SsiValidator>` und zusätzlich `Option<Arc<SequenceLogSsiValidator>>`. Das Trait kennt nur `validate`. Die Registrierung erfolgt ausschließlich über den konkreten Typ (`write.rs`, `if let Some`). Wird über `set_ssi_validator` ein anderer Validator gesetzt, lernt dieser nie von Commits. Zu prüfen: ob `set_ssi_validator` den konkreten Handle zurücksetzt. Das Trait ist als Port unvollständig.

### P1 — Robustheit, Verfügbarkeit, Compliance

**F-05 Prune-Sentinel** \[C\] — `prune_through(u64::MAX)` liefert 0 (stille Ablehnung), `prune_through_checked(Some(MAX))` liefert `Err`. Der Store übergibt `MAX`, wenn weder Registry noch TxBuffer Leser kennen. Ohne Leser wird SSI-Historie nie gekürzt, sie wächst bis zur Vergröberung (F-07). Zwei widersprüchliche Verhaltensweisen für denselben Eingabewert.

**F-06 Kapazitätsregel erzeugt Dauer-Aborts; `validate_and_record` koarsiert nie** \[C\] — `validate_internal` lehnt bei `len() ≥ max_tracked_keys` jede Validierung mit nicht-leerem ReadSet ab, auch reine Leser. `validate_and_record` ruft `check_and_coarsen_if_needed` nicht auf (die `record_commit_key*`-Varianten schon). Wer nur den dokumentierten „atomaren“ Pfad nutzt, läuft bis zur Kapazitätsgrenze und dann in Dauer-Abort.

**F-07 Vergröberung: Kosten und Präzision** \[C\] — Oberhalb von 80 % läuft pro Registrierung unter Write-Lock `coarsen_oldest_buckets` (klont `seq_index`-Schlüssel und Buckets) und `merge_adjacent_buckets`, bis zu 10 Runden: O(Buckets) je Commit. Der LCP heterogener Schlüssel ist oft leer. Ein leeres Präfix trifft jeden Schlüssel und erzeugt einen Totalkonflikt für alle älteren Snapshots. Das ist sicher, aber ein Verfügbarkeitsrisiko. `validate_point_reads` durchläuft je Schlüssel alle Buckets, `validate_range_reads` je Präfix alle exakten Schlüssel.

**F-08 Restzustand nach Prune und Rollback** \[H\] — Wird ein Schlüssel nach der Vergröberung in einen `Coarsened`-Bucket derselben Sequenz eingefügt, landet er in `keys`, aber nur der Zähler des Buckets wächst. `prune_through` und `remove_from_seq` entfernen nur Schlüssel aus `Exact`-Buckets. Folge: Speicher- und Zählerdrift sowie anhaltende Phantom-Konflikte nach `forget_from`. Test erforderlich.

**F-09 Globales Byte-Budget nicht atomar, Unterzählung, untypisierte Fehler** \[C\] — Prüfung per `load(Relaxed)` und spätere `fetch_add` sind nicht atomar. Parallele Shards überschreiten das Limit. `StagedOpSize for Vec<T>` zählt `len × size_of::<T>()` ohne Heap-Anteil, und die Konstante von 32 Byte Overhead ist nicht gemessen. Verletzungen erscheinen als `Storage(String)` bzw. `Transaction(String)`, obwohl `AGENTS.md` typisierte Ablehnung fordert. Additionen sind nicht saturierend (Release hat `overflow-checks = true`).

**F-10 `max_active_tx` wirkungslos** \[C\] — Feld existiert, wird nirgends gelesen. `begin` ist infallibel. Unbegrenzt viele Transaktionen können angelegt werden.

**F-11 Read-Set-Waisen und uneinheitlicher Horizont** \[C/H\] — `register_read` legt Read-Sets auch ohne `ops`-Eintrag an. Der Reaper iteriert nur über `ops`, solche Einträge leben ewig und halten `min_read_snapshot` fest \[H für den Normalablauf\]. `min_read_snapshot` liest die Shards nacheinander, ist also kein atomarer Schnitt: eine in einem schon gelesenen Shard begonnene Transaktion wird übersehen und der Wert kann zu hoch sein. Es gibt drei unverbundene Horizont-Quellen (Registry, `TxBuffer::min_read_snapshot`, `SequenceLog`-Pins), die der Store von Hand kombiniert.

**F-12 KV-Schlüsselindex inkonsistent** \[C\] — Der Reaper räumt `key_shards` nicht auf (Leak, `staged_status` meldet Phantom-Einträge). `stage_kv` trackt vor dem Staging und entfernt bei Fehler den Eintrag der Transaktion für diesen Schlüssel, auch wenn ein früherer erfolgreicher Stage denselben Eintrag gesetzt hatte. `staged_status` zeigt den Zustand **anderer** Transaktionen (ungecommittete Sicht). `is_key_staged_for_tx` ignoriert gestagete Deletes, obwohl die Doku „Read-your-own-writes“ verspricht. `discard_kv` klont alle Ops nur zum Aufräumen.

**F-13 Schlüsselmaterial in Fehlern, Logs und Debug** \[C\] — Konfliktmeldungen enthalten `String::from_utf8_lossy(key)` und Präfixe. `Debug` von `SequenceLogSsiValidator` gibt `committed_writes` aus, `Debug` von `SequenceLog` alle Einträge. `Blocker`/`PruningBlockerInfo` sind dagegen korrekt „ohne Schlüssel“ dokumentiert. Das verletzt die Löschkonzept-Annahme (Daten dürfen nach Erasure nicht in Fehlerpfaden überleben).

**F-14 Nichtdeterminismus** \[C/H\] — `derive_doc_id_for_key` nutzt für Nicht-UTF-8-Schlüssel `AHasher::default()`. Dessen Schlüssel sind je nach ahash-Konfiguration prozessweit zufällig \[H: Feature `runtime-rng` prüfen\], also über Neustarts nicht stabil. Fehlertexte nennen den „ersten“ Treffer einer `AHashMap`-Iteration, der Text ist nicht reproduzierbar. AGENTS.md verlangt „keine Abhängigkeit von Hash-Reihenfolge“.

**F-15 Sperrenordnung: Doku ≠ Code** \[C/D\] — `lib.rs` ordnet Registry (3) vor SequenceLog/SSI (4). Der Code hält jedoch den SSI-Write-Lock (4) und ruft darunter den Registry-Mutex (3), `MetricsSink` und `tracing` auf. Zusätzlich liest SSI das `SequenceLog` unter dem `committed_writes`-Lock. Die Aussage „ruft keinen externen Code auf“ gilt für die Registry, nicht für SSI.

**F-16 Modellprüfung deckt nur die Registry ab** \[C/D\] — AGENTS.md fordert für jede Änderung an Lock-Reihenfolge ein Loom-Modell. TxBuffer, SSI und SequenceLog nutzen aber nicht `contextra-sync` und sind unter `--cfg loom` nicht modellierbar. Offen \[H\]: ob `Arc<dyn Clock>` mit dem Loom-`Arc` kompiliert (Unsize-Coercion).

**F-17 SequenceLog-Semantik** \[C/D\] — Siehe 2.2: O(n)-Sichtbarkeit statt dokumentiertem O(1), reihenfolgeabhängig, `compacted_below` ungenutzt (kein Fail-closed für `as_of` unterhalb der Verdichtung), LIFO-Unpin verfälscht Ablaufprüfung, eigene Pin-Verwaltung parallel zur Registry (zwei Wahrheiten). `min_retention_seq_at` schreibt Warnungen in einen lesenden Getter (Log-Flut möglich).

**F-18 Pin-/Reap-API widersprüchlich** \[C\] — `pin`/`unpin` ohne Handle (falscher Pin wird freigegeben). `reap_expired_pins_at` (Legacy) entfernt **auch Guards**, Doku spricht von Pins. Defaults: `ReapPolicy.max_pin_age` 7 Tage, `DEFAULT_MAX_PIN_DURATION` 300 s, `SnapshotRegistryConfig.max_snapshot_age` 300 s (nirgends gelesen). Revoke und Reap entfernen die Registrierung sofort, der Leser liest weiter, bis er `is_revoked()` prüft. Das ist kooperativ und nicht erzwungen.

**F-19 Komplexitätsklassen** \[C\] — `try_register` O(#Sequenzen) unter Lock; SSI-Validierung O(R·B + P·N) unter Lock; je gelesenem Schlüssel `changes_since` (Allokation und Sortierung O(n log n)); `get_read_set`/`get_ops` klonen im Commit-Pfad.

**F-20 Sequenzdomäne ohne Typ** \[C\] — `seq & !TOMBSTONE_BIT` steht an zahlreichen Stellen in allen Modulen. Ungültige Eingaben werden stumm umgedeutet. `prune_through` lehnt dagegen dieselben Werte ab. Der Sentinel `u64::MAX` bedeutet „keine Leser“ und wird gleichzeitig als ungültige Prune-Grenze behandelt. Prüfung `>= i64::MAX as u64` ist redundant zum Tombstone-Bit.

### P2 — Wartbarkeit, Semantik, Dokumentation

**F-21 Semantik und Namensgebung** \[C\] — „SSI“ ist hier OCC-Rückwärtsvalidierung (strenger als SSI, mehr Aborts). Bereichslesen kennt nur Präfixe, keine `[start, end)`-Bereiche. Mandanten-Scoping der Schlüssel ist nicht definiert: Konflikte über Mandantengrenzen sind ein Seitenkanal. Deletes müssen als Write-Keys registriert werden. Der Vertrag steht nirgends.

**F-22 Kein Epochen-/Recovery-Vertrag** \[C\] — `pruned_through` startet nach Neustart bei 0. Ein von außen gehaltenes, vor dem Neustart ausgestelltes Snapshot-Token wird nicht fail-closed abgelehnt. Die Recovery (`lsm/recovery.rs`) erzeugt den Validator ohne Basis-Sequenz.

**F-23 Dokumentationsdrift** \[D\] — `API.md`: `compact -> usize` (Code `()`), „O(1)“-Sichtbarkeit (Code O(n)), `Delete { doc_id, data }` (Code `data: Option<T>`), `record_range_prefix` (Code `record_prefix`), ca. 60 % der öffentlichen API fehlen. `capabilities.fragment.toml` erlaubt nur `types, ports`, `capabilities.toml` und `Cargo.toml` führen `contextra-sync`. README nennt „autark“, die Klasse ist B. Das README-Doctest importiert `contextra_types::types`, `lib.rs` `contextra_mvcc::types`.

**F-24 API-Hygiene** \[C\] — `set_config(&mut self)` ist nach dem Teilen per `Arc` nicht mehr aufrufbar. `new_with_config_ext` ignoriert `_tx_timeout`. `ClosureClock` ist dreimal kopiert. `IndexOp` ist `#[non_exhaustive]` und `Clone`-gebunden, obwohl nur `get_ops` klont. Ungenutzte Abhängigkeiten (2.1). Additionen ohne `checked_`/`saturating_` in Budgetpfaden.

## 4. Soll-Spezifikation

### 4.1 Ziele, Nicht-Ziele, Garantien

**Ziele.** Der Crate liefert (a) konsistente Snapshot-Sichtbarkeit, (b) einen einzigen, beweisbar sicheren GC-Horizont, (c) serialisierbare Commit-Validierung mit begrenztem Speicher, (d) begrenztes, typisiert abgelehntes Transaktions-Staging. Er ist synchron, hat keine Async-Abhängigkeit, enthält keinen `unsafe`-Code und paniert nicht.

**Nicht-Ziele.** Persistenz, WAL, Replikation, Schlüsselverwaltung, Mandantenverwaltung und Erasure-Logik bleiben im Store bzw. in der Engine. MVCC hält nur flüchtigen Zustand und liefert dem Store die Primitive, um diesen Zustand nach einem Neustart korrekt neu aufzusetzen (4.9).

**Isolationsversprechen.** Serializable. Lesen erfolgt auf einem Snapshot. Die Commit-Validierung ist konservative OCC-Rückwärtsvalidierung auf Read-Set-Basis: Jede nach dem Snapshot committete Schreiboperation auf einen gelesenen Schlüssel, ein gelesenes Präfix oder einen gelesenen Bereich führt zum Abbruch. Das ist strenger als SSI nach Cahill. Der Name „SSI“ bleibt, die Doku MUSS aber „konservativ, mehr Aborts als nötig“ nennen. Blind Writes ohne Reads sind serialisierbar, weil die Commit-Reihenfolge die Serialisierungsreihenfolge ist (INV-SSI-1).

### 4.2 Begriffe

- **`Seq`**: validierte Sequenznummer im Bereich `0 ..= 2^63 − 1` (Bit 63 ist frei, das Tombstone-Bit gehört nicht zur Sequenz).
- **Commit-Sequenz**: streng monoton steigende Nummer, die der Store beim Commit vergibt.
- **Snapshot-Sequenz `S`**: Eine Version `(insert, delete)` ist bei `S` sichtbar, wenn `insert ≤ S < delete`.
- **Horizont `H`**: größte Sequenz, bis zu der Versionen entfernt werden dürfen: `H = min(aktuelle Commit-Sequenz, kleinste aktive Registrierung)`.
- **Floor `F`**: monoton steigende Untergrenze der Registry. Registrierungen mit `S < F` werden abgelehnt.
- **Guard / Pin**: Guard = kurzlebige Leserregistrierung (RAII). Pin = langlebige Registrierung (Checkpoint, Backup) mit Besitzer und Handle.
- **Epoche `E` (`pruned_through`)**: Snapshots mit `S < E` kann der Commit-Index nicht mehr validieren und lehnt sie fail-closed ab.

### 4.3 Normative Invarianten

Jede Invariante hat eine ID, eine prüfbare Aussage und einen Verifikationsweg (Kapitel 5).

**Sequenzdomäne**

- **INV-SEQ-1** — Kein öffentlicher Einstiegspunkt akzeptiert eine rohe `u64` als Sequenz. Konstruktion nur über `Seq::new(raw) -> Result` (lehnt Bit 63 ab). Das Entfernen des Tombstone-Bits geschieht ausschließlich an einer benannten Grenzfunktion `Seq::strip_tombstone(raw)` im Store-Adapter, nie stillschweigend im Kern. Behebt F-20.
- **INV-SEQ-2** — „Keine Leser“ wird als `Option::None` ausgedrückt, nie als Sentinel `u64::MAX`. Behebt F-05, F-20.

**Snapshots und GC**

- **INV-SNAP-1 (kein Use-after-GC)** — Für jeden nicht widerrufenen Guard `g` gilt jederzeit `F ≤ g.seq`, und GC darf nur bis `H` entfernen. `H` und `F` werden in **einer** kritischen Sektion der Registry bestimmt (`advance_floor`). Behebt F-01.
- **INV-SNAP-2 (atomare Registrierung)** — `acquire(&SeqCell)` liest die aktuelle Sequenz **unter dem Registry-Lock**. Dadurch ist es unmöglich, zwischen Lesen und Registrieren unter `F` zu fallen. `register_at(seq)` (Zeitreise-Lesen) schlägt bei `seq < F` mit `SnapshotTooOld` fehl.
- **INV-SNAP-3 (erzwungene Revocation)** — Ein Guard bietet `check() -> Result<()>` (prüft Revocation-Flag und `seq ≥ F`). Der Leser MUSS `check()` vor dem Zugriff und nach jedem Leseschritt aufrufen und das Ergebnis bei Fehler verwerfen (Validate-after-read). Reads über einen widerrufenen Guard liefern nie Daten an den Aufrufer.
- **INV-SNAP-4 (Kapazität)** — Jede Registrierung (Guard und Pin) zählt gegen `max_active`. Es gibt einen O(1)-Zähler und keine unbegrenzte öffentliche Registrierung. Systeminterne Pins besitzen ein eigenes, reserviertes Kontingent.
- **INV-SNAP-5 (Pin-Identität)** — Pins werden über ein Handle (`PinHandle`, RAII, oder `RegistrationId`) freigegeben, nie über die Sequenz allein. Der Besitzer (`System(&'static str)` oder `Tenant`) ist Teil der Registrierung.

**Commit-Validierung (SSI)**

- **INV-SSI-1 (Atomarität und Reihenfolge)** — Validierung und Registrierung sind **eine** Operation (`validate_and_record`) unter einem einzigen Write-Lock. Die Commit-Sequenzen eines Requests MÜSSEN größer als die zuletzt registrierte sein, sonst `OutOfOrderCommit` (kein stilles Überschreiben). Pro Schlüssel gilt `max(alt, neu)`. Behebt F-03.
- **INV-SSI-2 (monotone Konservativität)** — Für jeden Zustand `S` und jeden Vergröberungs- oder Prune-Schritt `C` gilt: `Konflikte(S) ⊆ Konflikte(C(S))`. Keine Operation darf einen Konflikt entfernen, der nach Definition besteht. Prüfbar per Orakel-Test (6.2).
- **INV-SSI-3 (Fail-closed)** — `S < E` liefert `StaleSnapshot`. `E` ist monoton. Nach Recovery gilt `E ≥ Basis-Sequenz` (4.9). Behebt F-22.
- **INV-SSI-4 (Determinismus)** — Ergebnis **und Fehlerinhalt** sind eine reine Funktion von (Zustand, Eingabe). Bei mehreren Konflikten wird der kleinste Schlüssel in Byte-Reihenfolge gemeldet. Keine Entscheidung hängt von `AHash`-Zufall oder Iterationsreihenfolge ab. Behebt F-14.
- **INV-SSI-5 (beschränkter Speicher ohne Verfügbarkeitsverlust)** — `tracked ≤ max_tracked` gilt immer. Erreicht der Index die Obergrenze, wird die älteste Gruppe verworfen und `E` auf deren höchste Sequenz angehoben (Grenzfall der Vergröberung). Die Validierung selbst wird nie wegen Kapazität abgelehnt. Ein leeres Präfix ist als Vergröberungsziel verboten; stattdessen erfolgt die Epochen-Anhebung (beobachtbar per Metrik). Behebt F-06, F-07.
- **INV-SSI-6 (Rollback-Präzision)** — `rollback(receipt)` entfernt exakt die Einträge dieses Commits und stellt je Schlüssel den vorherigen Stand wieder her. Erlaubt nur für den jüngsten Commit, sonst `Err`. Behebt F-08(b).
- **INV-SSI-7 (Vollständigkeit der Write-Keys)** — Der Aufrufer registriert **alle** Schlüssel, die das Ergebnis eines anderen Lesers verändern können, einschließlich Deletes und Tombstones. Reads, die aus der eigenen Staging-Area bedient wurden, gehören nicht ins Read-Set.

**Transaktions-Staging**

- **INV-TX-1 (Zustandsautomat)** — `Active → Preparing → {Committed | Aborted}`. Übergänge sind einmalig. `stage`, `register_read` und `prepare` auf eine nicht aktive oder unbekannte Transaktion liefern `TxNotFound` bzw. `TxState`. Kein implizites Anlegen durch `stage`. Behebt F-02.
- **INV-TX-2 (Reaper-Sicherheit)** — Der Reaper entfernt ausschließlich `Active`-Transaktionen nach `now − last_activity > idle_timeout`. `Preparing` wird nie gereapt. Gereapte Transaktionen hinterlassen einen begrenzten Grabstein (`Reaped`), damit ein späterer Commit mit `TxReaped` fehlschlägt statt als leerer Commit zu gelten.
- **INV-TX-3 (begrenzte Anzahl)** — `begin` liefert `Result` und erzwingt `max_active_tx` sowie die Eindeutigkeit der `TxId`. Behebt F-10.
- **INV-TX-4 (keine Read-Set-Waisen)** — Read-Sets leben nur innerhalb des Transaktionseintrags und werden mit ihm entfernt. `register_read` auf eine nicht aktive Transaktion ist ein Fehler. Behebt F-11 (Waisen).
- **INV-BUD-1 (atomare Budgetierung)** — Jede Speicherreservierung läuft über eine `Reservation` mit CAS-Schleife auf den globalen Zähler (`fetch_update`, `AcqRel`). `Drop` gibt frei. Das globale Limit wird auch unter beliebiger Parallelität nie überschritten. Behebt F-09.
- **INV-BUD-2 (konservative Größe)** — `StagedOpSize` liefert eine **obere Schranke** inklusive Heap (für `Vec<T>`: Kapazität × `size_of::<T>()` plus Heap der Elemente, falls `T` Heap besitzt). `STAGING_ENTRY_OVERHEAD_BYTES` bleibt öffentlich (der Store nutzt sie), wird aber per Test gegen `size_of::<IndexOp<_>>()` abgesichert. Alle Summen saturieren.
- **INV-BUD-3 (typisierte Ablehnung)** — Jede Limitverletzung ist `MvccError::CapacityExceeded { kind, limit, requested }` mit `kind ∈ {TxOps, TxBytes, GlobalBytes, ActiveTx, ReadSetEntries, ReadSetBytes, Snapshots}`.

**Horizont, Nebenläufigkeit, Datenschutz**

- **INV-HOR-1 (eine Quelle)** — Der GC-Horizont wird ausschließlich von `SnapshotRegistry::advance_floor` geliefert. Jede Transaktion hält für ihre Lesezeit einen Guard in der Registry. `TxBuffer::min_read_snapshot` ist nur diagnostisch, die `SequenceLog`-Pins entfallen. Behebt F-11 (Horizont), F-17 (Doppel-Pins).
- **INV-LOCK-1 (Sperrenordnung, 4.7)** und **INV-LOCK-2 (kein externer Code unter Lock)**. Behebt F-15.
- **INV-PRIV-1 (keine Schlüssel in Diagnosen)** — Weder `Display`, `Debug`, Fehler, Metrik-Labels noch Logs enthalten Schlüssel- oder Präfixbytes. Sie tragen höchstens Länge, Sequenzen und einen optionalen `KeyFingerprint` (4.6). Behebt F-13.
- **INV-DET-1 (stabile Ableitungen)** — Persistenz- oder entscheidungsrelevante Ableitungen (Schlüssel → `DocId`) nutzen eine dokumentierte, versionsstabile Funktion, nie `AHasher::default()`. `ahash` ist nur für interne Tabellen erlaubt, deren Iterationsreihenfolge nie in Ergebnisse eingeht.

### 4.4 Ziel-Architektur

Modulaufteilung (jede Komponente hat genau einen Zweck):

- `seq` — `Seq`, `SeqCell` (lock-freier `AtomicU64`-Wrapper für die aktuelle Commit-Sequenz), `SeqError`.
- `snapshot` — `SnapshotRegistry` mit Floor/Horizont, `SnapshotGuard`, `PinHandle`, `ReapPolicy`.
- `commit_index` — geordneter Commit-Index (`BTreeMap`), Vergröberung, Epoche, Rollback. Enthält keinen Registry-Zugriff.
- `ssi` — `ReadSet`, `CommitValidator`-Trait, Referenzimplementierung `SequenceLogSsiValidator` als dünne Hülle über `commit_index`.
- `tx_buffer` — Zustandsautomat, Reservation, KV-Schlüsselindex in derselben Datenstruktur wie die Transaktion (kein getrennter Index).
- `seq_log` — reines Versionslog ohne Pins, mit Index (`DocId → Versionen`).
- `error` — `MvccError` mit Abbildung auf `ContextraError`.

**Empfohlene Datenstrukturen** (Wahlfreiheit, solange die Komplexitätsziele in 4.8 gelten):

- *Commit-Index*: `BTreeMap<Box<[u8]>, Seq>` für exakte Schlüssel plus `BTreeMap<Box<[u8]>, Seq>` für vergröberte Präfixe (Wert = höchste Sequenz). Punktlesen: ein Lookup exakt plus je ein Lookup pro Präfix des Schlüssels. Präfixlesen `p`: Bereichs-Scan ab `p` mit Early-Exit plus Lookups aller Präfixe von `p`. Eine zusätzliche `BTreeMap<Seq, Vec<KeyRef>>` ordnet Gruppen nach Alter für Prune und Vergröberung.
- *Vergröberung* ersetzt eine Gruppe exakter Einträge durch deren LCP mit `Seq = max`. Hysterese: Start bei 80 %, Ziel 60 %, damit nicht jeder Commit arbeitet (amortisiert).
- *TxBuffer*: Shard-Map `TxId → TxEntry { state, last_activity, ops, read_set, key_index, bytes }`. Der KV-Schlüsselindex lebt im `TxEntry`, nicht in globalen `key_shards`. Das beseitigt F-12 (Leaks, falscher Rollback, Cross-Tx-Sicht). Ob ein Schlüssel von einer anderen Transaktion gestaget ist, ist keine Aufgabe des Puffers: `staged_status` über Transaktionsgrenzen entfällt, `is_key_staged_for_tx` berücksichtigt Inserts und Deletes.

### 4.5 Ziel-API (Skizze, normativ in Form und Semantik)

```rust
pub struct Seq(u64);
impl Seq {
    pub const MAX: Seq;                                   // 2^63 - 1
    pub fn new(raw: u64) -> Result<Seq, MvccError>;       // Err bei Bit 63
    pub fn strip_tombstone(raw: u64) -> Seq;              // explizite Grenzfunktion
    pub fn get(self) -> u64;
}
pub struct SeqCell(/* AtomicU64 */);                      // vom Store geführt

impl SnapshotRegistry {
    pub fn acquire(self: &Arc<Self>, now: &SeqCell, o: AcquireOpts)
        -> Result<SnapshotGuard, MvccError>;              // liest `now` unter Lock
    pub fn register_at(self: &Arc<Self>, seq: Seq, o: AcquireOpts)
        -> Result<SnapshotGuard, MvccError>;              // Err(SnapshotTooOld{..}) bei seq < floor
    pub fn pin(self: &Arc<Self>, seq: Seq, owner: PinOwner)
        -> Result<PinHandle, MvccError>;
    pub fn advance_floor(&self, current_commit: Seq) -> Horizon;  // atomar: H bestimmen, F anheben
    pub fn horizon_peek(&self, current_commit: Seq) -> Seq;       // nur lesend, für Diagnose
    pub fn reap_expired(&self, p: ReapPolicy, now_nanos: u64) -> Vec<Reaped>;
}
impl SnapshotGuard { pub fn check(&self) -> Result<(), MvccError>; pub fn seq(&self) -> Seq; }

pub trait CommitValidator: Send + Sync {
    fn validate_and_record(&self, r: CommitRequest<'_>) -> Result<CommitReceipt, MvccError>;
    fn rollback(&self, receipt: CommitReceipt) -> Result<(), MvccError>;
    fn prune(&self, horizon: Seq, last_commit: Seq) -> PruneReport;   // horizon <= last_commit
}
// Konstruktor der Referenzimplementierung: SequenceLogSsiValidator::recovered(base: Seq)  // E = base
pub struct CommitRequest<'a> {
    pub tx: TxId,
    pub read_set: &'a ReadSet,
    pub writes: &'a [(&'a [u8], Seq)],   // je Schlüssel eigene Sequenz, aufsteigend
}

impl<T: StagedOpSize + Clone> TxBuffer<T> {
    pub fn begin(&self, tx: TxId) -> Result<(), MvccError>;
    pub fn stage(&self, tx: TxId, op: IndexOp<T>) -> Result<(), MvccError>;
    pub fn register_read(&self, tx: TxId, key: &[u8], s: Seq) -> Result<(), MvccError>;
    pub fn prepare(&self, tx: TxId) -> Result<PreparedTx<T>, MvccError>;   // by value, kein Klon
    pub fn abort(&self, tx: TxId);
}
```

Kompatibilität: Die bisherigen Methoden bleiben für genau einen Release als `#[deprecated]`-Adapter erhalten (WP-M3). `SsiValidator::validate` bleibt als reiner Trockenlauf bestehen und verändert keinen Zustand.

### 4.6 Fehlermodell

`MvccError` ist ein eigenes, typisiertes `enum` (`#[non_exhaustive]`, `thiserror`). Es enthält keine Schlüsselbytes (INV-PRIV-1):

- `SnapshotTooOld { requested, floor }`, `SnapshotRevoked`
- `StaleSnapshot { snapshot, epoch }` (SSI fail-closed)
- `SerializationConflict { kind: Point | Range | Coarsened, commit_seq, snapshot_seq, key_len, fingerprint: Option<KeyFingerprint> }`
- `OutOfOrderCommit { last, given }`, `InvalidSeq`
- `CapacityExceeded { kind, limit, requested }`
- `TxNotFound`, `TxReaped`, `TxState { expected, actual }`, `TxAlreadyActive`
- `Invariant(&'static str)` für unmögliche Zustände. Diese erzeugen **nie** einen Panic, sondern einen Fehler mit Metrik. Der Store schaltet dann fail-closed.

Abbildung auf `ContextraError` (`contextra-types`): `SerializationConflict`, `StaleSnapshot`, `SnapshotRevoked` → `Conflict` (wiederholbar, `is_retryable`); `CapacityExceeded`, `SnapshotTooOld` → `LimitExceeded`; `InvalidSeq` → `InvalidInput`; alles Übrige → `Transaction` bzw. `InvalidState`. Der Fehlertext entsteht aus den typisierten Feldern, nie aus Schlüsselbytes.

`KeyFingerprint`: nicht-kryptografischer 64-Bit-FNV-1a-Wert, rein zur Log-Korrelation. Modus per Konfiguration `FingerprintMode::{Off, LengthOnly (Default), Hash}`. Der Default gibt nur die Länge aus, damit auch nach Löschung keine Rückschlüsse auf niedrig-entropische Schlüssel möglich sind.

### 4.7 Sperrenordnung und Speichermodell

**Ordnung (aufsteigend erwerben, nie rückwärts):**

- **L0** externe Sperren des Aufrufers (Store `commit_mutex`, Schlüssel-/Dokumentsperren). Sie liegen oberhalb des Crates.
- **L1** TxBuffer-Shard (ein Shard zugleich, nie zwei). Der KV-Index liegt im selben Shard, daher entfällt die zweite Sperrklasse.
- **L2** SnapshotRegistry-Mutex.
- **L3** CommitIndex-`RwLock`.
- **L4** `SequenceLog` (Eigentümer ist der Aufrufer).

**Regeln.** (1) L2 und L3 werden **nie gleichzeitig** gehalten. Der CommitIndex ruft die Registry nicht auf. Diagnosen erhalten die benötigten Registry-Werte als Parameter (`PruneContext`). (2) Unter keiner Sperre wird Code außerhalb des Crates aufgerufen: `MetricsSink`, `tracing`-Makros und `Clock`-Implementierungen laufen vor oder nach dem kritischen Abschnitt. Ereignisse werden in einer lokalen Struktur gesammelt und nach dem Freigeben emittiert. (3) Zeit (`Clock`) wird vor dem Lock gelesen und als Wert übergeben. Aus demselben Grund ist `acquire` an `SeqCell` (ein reines Atomic) gebunden und nicht an ein Trait mit Callback. (4) Kein Guard überlebt ein `.await`. Das Crate ist synchron, async-Aufrufer halten nur kurze Abschnitte.

**Atomics.** `min_active` und `floor` werden unter L2 mit `Release` veröffentlicht und lock-frei mit `Acquire` gelesen. `pruned_through` wird unter L3 geschrieben und lock-frei per `Acquire` gelesen. Der globale Byte-Zähler nutzt CAS mit `AcqRel`. `SeqCst` wird nur verwendet, wenn ein Test dafür einen konkreten Gegenbeweis führt. Jede Ordnung trägt einen Kommentar mit Begründung.

**Loom-Pflicht (F-16).** Alle Sperren und Atomics des Crates laufen über `contextra-sync` (`Mutex`, `RwLock`, `atomic::*`, `Arc`, `thread`). Zeit wird als `u64`-Wert übergeben, sodass unter Loom kein `Arc<dyn Clock>` in den modellierten Pfaden nötig ist. Das umgeht die offene Unsize-Frage.

### 4.8 Ressourcen, Konfiguration, Komplexitätsziele

**Konfiguration, vereinheitlicht** (ein Konfigurationstyp je Komponente, alle Felder werden gelesen, jedes Limit hat einen Test):

- `SnapshotRegistryConfig { max_active: 100_000, max_guard_age: None, max_pin_age: 7 Tage, pin_warn_after: 300 s }`. Das ungenutzte `max_snapshot_age` entfällt. `DEFAULT_MAX_PIN_DURATION` heißt künftig `DEFAULT_PIN_WARN_AFTER` und löst nur Diagnose aus. Damit ist der Widerspruch 300 s gegen 7 Tage (F-18) aufgelöst. Das Verhalten der Engine bleibt gleich, weil sie `ReapPolicy` explizit setzt.
- `TxBufferConfig { idle_timeout: 30 s, max_active_tx, max_ops_per_tx: 10_000, max_tx_staged_bytes: 16 MiB, max_total_staged_bytes: 256 MiB, max_read_set_entries: 100_000, max_read_set_bytes }`. `tx_timeout` bleibt als serde-Alias. **Offen:** Der bisherige Default `max_active_tx = 64` wurde nie erzwungen. Vor dem Erzwingen ist die reale Spitze zu messen. Anfangs gilt ein großzügiger Startwert (Annahme: 4096) mit Warnmetrik ab dem alten Wert.
- `CommitIndexConfig { max_tracked: 1_000_000, high_watermark: 80 %, low_watermark: 60 %, max_range_scan, fingerprint: LengthOnly }`.

**Komplexitätsziele** (Messung per Criterion, Regressionsgate): `acquire`/Drop O(log k) mit k = distinkte Sequenzen und O(1) Kapazitätsprüfung; `advance_floor` O(1) bis O(log k); Punktvalidierung O(|Schlüssel| · log n); Präfixvalidierung O(log n + m) mit Early-Exit und Obergrenze `max_range_scan` (Überschreitung ⇒ Konflikt, fail-closed, Metrik); Vergröberung amortisiert O(log n) je Commit; `SequenceLog::is_visible` O(log v) mit v = Versionen des Dokuments; Commit-Pfad ohne Klon von Read-Set und Ops. Konkrete Zeitbudgets werden aus der vorhandenen Benchmark-Baseline (`evidence/bench-…`) abgeleitet und nicht hier erfunden.

### 4.9 Integrationsvertrag mit Store und Engine

Der Store MUSS Folgendes einhalten. Der Crate erzwingt es soweit möglich per Typen und Fehler:

1. **Commit-Pfad (unter `commit_mutex`):** `prepare(tx)` → `validate_and_record(...)` → WAL → bei Fehlern `rollback(receipt)`. Eine leere, aber `Active` gewesene Transaktion ist ein gültiger Leer-Commit. `TxReaped`/`TxNotFound` sind Fehler und werden an den Client gemeldet. Es gibt kein `Ok(())` auf unbekannte Transaktionen (F-02).
2. **Validator-Austausch:** Der Store hält genau **einen** `Arc<dyn CommitValidator>`. Es gibt keinen zweiten, konkreten Handle (F-04).
3. **Flush/Kompaktierung:** `let h = registry.advance_floor(current_commit)`, danach GC bis `h`, danach `validator.prune(h, current_commit)`. Es gibt keinen Sentinel mehr. Ohne Leser ist `h = current_commit` (F-05).
4. **Lesepfad:** `registry.acquire(&seq_cell, ..)` statt „Sequenz lesen, dann registrieren“. Validate-after-read nach jedem Blockschritt (INV-SNAP-3).
5. **Recovery:** Nach WAL-Replay erzeugt der Store `SequenceLogSsiValidator::recovered(last_committed_seq)` und initialisiert `SeqCell` und Registry-Floor mit derselben Basis. Von außen gehaltene Snapshot-Tokens aus der Zeit vor dem Neustart scheitern an `StaleSnapshot` bzw. `SnapshotTooOld` (F-22).
6. **Mandanten:** Schlüssel im Commit-Index sind mandantengepräfixt (`tenant_id(8 Byte) ‖ key`). Vergröberung über Mandantengrenzen hinweg führt zur Epochen-Anhebung (kein Totalkonflikt über ein leeres Präfix). Ob je Mandant ein eigener Index geführt wird, ist offen (Q3).
7. **Erasure:** Nach `revoke_covering_report` MUSS der Store gesperrte Guards per `check()` erkennen. Kein Fehler, kein Log und keine Metrik des Crates enthält gelöschte Schlüssel (INV-PRIV-1).
8. **`contextra-vector`:** Die autarke `SequenceLog`-Kopie bleibt (Autarkie-Ziel). Sie MUSS dieselbe Konformitätssuite (`contextra-testkit`) bestehen wie das Original (WP-M5).

## 5. Verifikationsstrategie

### 5.1 Grundsatz

Jede Invariante aus 4.3 hat mindestens **einen** automatisierten Test, der ohne die Korrektur **fehlschlägt** (Red-first). Reihenfolge je Befund: erst der reproduzierende Test (rot), dann die Korrektur (grün), dann Absicherung gegen Rückfall (Mutation, Loom, Property). Die bestehende Landschaft (Proptests, `history_anomaly_checker`, Loom-Modell der Registry) wird erweitert, nicht ersetzt.

### 5.2 Testebenen

- **Unit:** Grenzwerte jeder Funktion (Sequenz `0`, `Seq::MAX`, Gleichheit `delete == H`, leere Eingaben, `max`-Limits genau erreicht und um eins überschritten).
- **Property (proptest):** Referenzmodell gegen Implementierung für `SequenceLog`, Commit-Index und TxBuffer-Zustandsautomat (6.2).
- **Nebenläufigkeit:** Loom-Modelle für alle Sperr- und Atomic-Interaktionen (6.3). Zusätzlich Stresstests mit echten Threads (Kontention, Wiederholung mit wechselnden Seeds).
- **Systemisch:** Verlauf-Prüfung (`history_anomaly_checker`) auf Histories, die der Store-Commit-Pfad erzeugt (Serialisierbarkeit per Abhängigkeitsgraph, Adya G1/G2).
- **Fuzz:** `cargo fuzz` für Commit-Index-Operationsfolgen und `ReadSet`-Präfixe (außerhalb von `default-members`, nächtlich).
- **Mutation:** `cargo-mutants` mit Erweiterung von `mutants-guarantees.toml`. Überlebende Mutanten in den Zielfunktionen (6.4) sind Fehler.
- **Doku:** Doctests plus generierte API-Doku (5.3).

### 5.3 CI-Gates (müssen tatsächlich laufen)

1. `cargo test -p contextra-mvcc --locked` (alle Features).
2. `RUSTFLAGS="--cfg loom" cargo test -p contextra-mvcc --release --test 'loom_*'` mit festgelegter Preemption-Grenze (`LOOM_MAX_PREEMPTIONS`), damit die Laufzeit begrenzt bleibt.
3. `cargo clippy --all-targets -- -D warnings` mit den Workspace-Lints (insbesondere `indexing_slicing`, `unwrap_used`, `panic`).
4. Zero-Panic-Analyse (`tools/zero_panic_analyzer.py`) und Unsafe-Auditor (`tools/unsafe_boundary_auditor.py`).
5. `cargo deny` und eine Prüfung auf ungenutzte Abhängigkeiten (`bytes`, `thiserror`; F-24).
6. Layering-Gate: `capabilities.fragment.toml`, `capabilities.toml` und `Cargo.toml` müssen übereinstimmen (F-23). Hinweis: `docs/ENTSCHEIDUNGEN.md` vermerkt, dass Root-Tests lange nicht liefen. Vor dem Verlassen auf das Gate ist zu prüfen, dass es in der CI wirklich ausgeführt wird.
7. **Doku-Sync:** Die öffentliche API in `API.md` wird aus Rustdoc generiert (Vorlage: `tools/generate_interface_spec.py`). Jede Abweichung bricht den Build.
8. Benchmark-Gate (`tools/bench_inventory_gate.py`, Criterion) gegen die Baseline unter `evidence/bench-…` mit der in `flake_report.csv` ausgewiesenen Rauschgrenze.
9. MSRV 1.89 (`rust-toolchain.toml`).

## 6. Konkrete Testfälle

### 6.1 Regressionstests je Befund (Red-first)

- **R-01 (F-01)** `register_at_below_floor_is_rejected`; `acquire_reads_seq_under_lock`; Loom `acquire_vs_advance_floor` (INV-SNAP-1/2).
- **R-02 (F-02)** `commit_of_reaped_tx_returns_txreaped`; `preparing_tx_is_never_reaped`; `stage_after_discard_is_error`; `empty_active_tx_commits_ok`.
- **R-03 (F-03)** `out_of_order_commit_is_rejected`; `key_seq_never_decreases` (Property: beliebige Aufrufreihenfolge, Ergebnis `max`).
- **R-04 (F-04)** Integrationstest im Store: Austausch des Validators ändert nichts am Registrieren (es gibt nur einen Handle).
- **R-05 (F-05)** `prune_without_readers_prunes_to_current_commit`; `no_sentinel_in_public_api` (Compiler-Test: `prune` nimmt `Seq`, nicht `u64`).
- **R-06 (F-06)** `validate_and_record_stays_available_at_capacity`; `readers_never_rejected_for_capacity`.
- **R-07 (F-07)** `coarsening_never_targets_empty_prefix`; `coarsening_is_amortized` (Zähler der Elementarschritte pro Commit unter Schwelle); Criterion-Benchmark bei 90 % Füllung.
- **R-08 (F-08)** `late_insert_into_coarsened_group_is_pruned`; `rollback_restores_previous_seq`; `rollback_of_non_latest_commit_is_error`.
- **R-09 (F-09)** `global_budget_never_exceeded_under_contention` (N Threads, Summe der Reservierungen ≤ Limit); Loom `budget_cas`.
- **R-10 (F-10)** `begin_enforces_max_active_tx`; `begin_duplicate_tx_is_error`.
- **R-11 (F-11)** `register_read_on_unknown_tx_is_error`; `horizon_includes_all_active_guards` (Property: nebenläufiger Schnitt).
- **R-12 (F-12)** `kv_index_empty_after_reap`; `kv_index_not_corrupted_by_failed_stage`; `delete_is_visible_to_own_tx`.
- **R-13 (F-13)** **Canary-Test:** Ein eindeutig erkennbarer Schlüssel-Canary wird durch alle Fehlerpfade geschickt (`Display`, `Debug`, Log-Capture, Metrik-Labels). Der Canary darf nirgends auftauchen. Analog zum vorhandenen Canary-Löschnachweis im Store.
- **R-14 (F-14)** `error_payload_is_deterministic`: gleiches Ergebnis über mehrere Prozessstarts und Hash-Seeds (Subprozess-Test); `doc_id_derivation_is_stable` (Golden Vektoren).
- **R-15 (F-15/16)** Loom-Modelle 6.3, Lock-Rang-Prüfer (Debug-Build) nach dem Muster `lsm::lock_order::RANK_*` des Stores.
- **R-16 (F-17)** `seqlog_visibility_matches_reference`; `compact_below_floor_fails_closed`; `unpin_by_handle_only_affects_own_pin`.
- **R-17 (F-18)** `pin_release_by_handle`; `legacy_reap_does_not_touch_guards` (bis zur Entfernung); `default_ages_are_consistent` (ein Test fixiert alle Defaults).
- **R-18 (F-19)** Criterion: `acquire_drop`, `validate_point_100`, `validate_prefix_wide`, `commit_path_alloc_count` (zählender Allocator in Testbuild).
- **R-19 (F-20)** `seq_new_rejects_bit63`; Grep-Gate: kein `TOMBSTONE_BIT` mehr in `src/` außer in `seq.rs`.
- **R-20 (F-22)** `recovered_validator_rejects_pre_restart_snapshots`; `registry_floor_initialized_from_recovery`.
- **R-21 (F-23)** Doku-Sync-Gate (5.3, Punkt 7). Doctests im README und in `lib.rs` werden aus derselben Quelle gespeist.
- **R-22 (F-24)** `config_fields_are_all_read` (Reflexionstest per `Default` + Mutation: jedes Feld verändert beobachtbares Verhalten).

### 6.2 Orakel- und Modelltests

- **Commit-Index-Orakel.** `RefCommitIndex` speichert alle `(Schlüssel, Seq)`-Paare ohne Vergröberung und prüft Konflikte naiv. Für zufällige Operationsfolgen aus `record`, `prune`, `coarsen`, `rollback`, `validate` gilt: (a) **Soundness** `Ref.Konflikte ⊆ Impl.Konflikte` (INV-SSI-2) und (b) **Präzision**, falls weder Vergröberung noch Epochen-Anhebung stattfand: Gleichheit. (c) Bei `S < E` muss `StaleSnapshot` folgen. Das ist die ausführbare Fassung der Behauptung „0 % False Negatives“.
- **SequenceLog-Referenz.** Naive Implementierung mit sortiertem Vektor je Dokument. Verglichen werden `is_visible`, `changes_since`, `compact` (nur bis zum Horizont) für zufällige, auch nicht-monotone Eingaben. Nicht-monotone Eingaben müssen entweder identisch zur Referenz behandelt oder mit Fehler abgelehnt werden.
- **TxBuffer-Zustandsautomat.** Zufällige Befehlsfolgen (`begin`, `stage`, `register_read`, `prepare`, `abort`, `reap`, Zeitsprung) gegen ein reines Zustandsmodell. Invarianten nach jedem Schritt: Summe der Reservierungen = globaler Zähler; kein Eintrag in `Preparing` wird gereapt; Grabstein-Größe begrenzt.
- **Serialisierbarkeit end-to-end.** Mehrere Threads führen Read-Modify-Write-Transaktionen über `begin → acquire → read → stage → prepare → validate_and_record` mit deterministischem Scheduler aus. Aus den Histories wird der Abhängigkeitsgraph gebildet und auf Zyklen geprüft (bestehender `history_anomaly_checker`). Write-Skew-, Phantom- und Lost-Update-Szenarien sind Pflichtfälle.

### 6.3 Loom-Modelle (alle über `contextra-sync`)

1. `acquire` gegen `advance_floor` und GC-Simulation (INV-SNAP-1/2).
2. `register`/Drop/`revoke`/`reap` nebenläufig, `check()` nach Revoke (INV-SNAP-3; Erweiterung des vorhandenen Modells).
3. TxBuffer: Reaper gegen `prepare` (INV-TX-2) und gegen `stage` (kein Auferstehen).
4. Globales Budget: zwei bis drei Threads reservieren und geben frei (INV-BUD-1).
5. CommitIndex: `validate_and_record` gegen `prune` und `rollback` (INV-SSI-1/3/6).
6. Lock-Rang: Debug-Prüfer löst bei jeder Verletzung von L1 < L2 < L3 Fehler aus. Das Modell durchläuft alle Pfade, die zwei Sperren berühren (INV-LOCK-1).

### 6.4 Mutationsziele

Überlebende Mutanten gelten als Fehler in: `SnapshotRegistry::{acquire, register_at, advance_floor, check}`, `commit_index::{record, validate_point, validate_prefix, coarsen, prune, rollback}`, `TxBuffer::{reserve, release, prepare, reap}`, `Seq::new`.

## 7. Umsetzungsplan

Reihenfolge: **WP-M0 → WP-M1 → (WP-M2 ∥ WP-M4) → WP-M3 → WP-M5 → WP-M6.** Jedes Paket beginnt mit seinen Red-first-Tests aus Kapitel 6 und endet mit der Definition of Done (9.2).

**WP-M0 — Konsistenz ohne Verhaltensänderung** (F-23, F-24-Teil) Doku, README-Doctest, `API.md`-Generierung, `capabilities.fragment.toml` angleichen (Abhängigkeit `contextra-sync`, Klasse B statt „autark“), ungenutzte Abhängigkeiten entfernen, tote Konfiguration (`max_snapshot_age`) und ignorierten Parameter markieren. Risiko gering, Voraussetzung für verlässliche Gates.

**WP-M1 — P0-Sofortmaßnahmen, additiv** (F-01, F-02, F-03, F-05, F-13) Neue Methoden und Fehler, bestehende bleiben bestehen: `acquire` und `advance_floor` mit Floor (F-01); Zustandsautomat mit Grabstein, `prepare` und `TxReaped` (F-02); Monotonieprüfung und `max`-Semantik im Commit-Index (F-03); Prune ohne Sentinel (`Option`-basierte Variante, die Aufrufstelle in `compaction.rs:279-284` wird mit umgestellt, F-05); Schlüsselbytes aus Fehlern, `Debug` und Logs entfernen (F-13, geringer Aufwand, hoher Compliance-Nutzen). Store-Anpassung: `write.rs:338-350` (Leer-Commit-Behandlung), `compaction.rs:124,282-284`, `purge_lsm.rs:431`.

**WP-M2 — Commit-Index neu** (F-06, F-07, F-08, F-19-Teil, F-21) Geordneter Index, amortisierte Vergröberung mit Hysterese, Epochen-Anhebung statt Kapazitätsabweisung, Rollback per Receipt, deterministische Fehlerinhalte, Mandantenpräfix-Vertrag. Orakeltest (6.2) wird vor der Umsetzung geschrieben und gegen den Altcode ausgeführt, um F-03/F-08 zu bestätigen. Der Altcode bleibt bis zur Gleichheit unter dem Orakel als Vergleichsimplementierung.

**WP-M4 — Nebenläufigkeit und Modellprüfung** (F-15, F-16, F-09, F-10, F-11, F-12) Alle Primitive über `contextra-sync`, Sperrenordnung nach 4.7 (Ereignisse nach Freigabe emittieren, Registry-Zugriff aus dem Commit-Index entfernen), `Reservation` mit CAS, `max_active_tx`, KV-Index in `TxEntry`, Read-Set-Lebenszyklus, Loom-Modelle 1 bis 6, Lock-Rang-Prüfer. Kann parallel zu WP-M2 laufen, solange beide dieselben Dateien nicht gleichzeitig ändern (`ssi.rs`/`commit_index.rs` gehört WP-M2, `tx_buffer.rs`/`snapshot.rs` gehört WP-M4).

**WP-M3 — Typisierung und API-Migration** (F-04, F-20, F-18, F-24-Rest) `Seq` (Ablage in `contextra-types`, damit der Store dasselbe Typ nutzt, siehe Q2), `MvccError` mit Abbildung auf `ContextraError`, `CommitValidator` als einziger Port, `PinHandle`/`PinOwner`, Entfernen der Legacy-Reaps und der `&mut`-Setter nach Arc. Migration der Aufrufstellen: Store `lsm/ops/write.rs`, `lsm/engine.rs:80-81, 281-293`, `lsm/recovery.rs:685, 765`, `lsm/ops/compaction.rs`, `erasure/purge_lsm.rs`; Engine `erasure/driver.rs:486`, `background_workers/orphan_workers.rs`. Die alten Methoden bleiben einen Release als `#[deprecated]`-Adapter. Danach folgt die Entfernung.

**WP-M5 — SequenceLog und Konformität** (F-17) Per-Dokument-Index, `compacted_below` als Fail-closed-Prüfung, keine eigenen Pins, `changes_since` ohne Allokation/Sortierung (Iterator). Die gemeinsame Konformitätssuite in `contextra-testkit` läuft gegen `contextra-mvcc::SequenceLog` und gegen die autarke Kopie in `contextra-vector`.

**WP-M6 — Leistung und Erweiterungen** (F-19-Rest, F-21-Erweiterung) Commit-Pfad ohne Klone (`PreparedTx` by value), Messung und Feintuning gegen die Benchmark-Baseline, optional Bereichsintervalle `[start, end)` im `ReadSet` und je Mandant getrennter Commit-Index (Q3, Q7).

**Risiken und Gegenmaßnahmen**

- *Breaking Change im Store:* additive Einführung in WP-M1, `#[deprecated]` in WP-M3, Entfernung erst nach grünem Store-Testlauf inklusive Crash-/Recovery-Suite.
- *Verhaltensänderung durch erzwungene Limits* (`max_active_tx`): erst Messung, dann Warnmodus, dann Erzwingung.
- *Mehr Aborts durch Epochen-Anhebung* anstelle von Kapazitätsabweisung: Metrik `ssi_epoch_advances_total` und Alarm ab Schwellwert. Das Verhalten ist fail-closed und wiederholbar.
- *Loom-Laufzeit:* Preemption-Grenze und kleine Modelle (2 bis 3 Threads). Große Szenarien laufen als Stresstest, nicht als Modell.
- *Gate-Wirksamkeit:* Das Layering- und Test-Gate muss in der CI nachweislich laufen (5.3, Punkt 6).

## 8. Offene Entscheidungen (ADR-Kandidaten)

- **Q1 GC-Grenze.** Aktuell wird `delete_seq < H` entfernt (konservativ, hält `delete == H` unnötig). Exakt wäre `delete_seq ≤ H`. Empfehlung: exakte Grenze mit Grenzwerttests, Umsetzung in WP-M5. Risiko gering, Nutzen gering. Daher nicht vor den P0-Fixes.
- **Q2 Ort von `Seq`.** `contextra-types` (gemeinsam mit dem Store, Empfehlung) oder `contextra-mvcc`. Beeinflusst die Abhängigkeitsrichtung und den Zeitpunkt des Breaking Change.
- **Q3 Mandanten-Scoping im Commit-Index.** Gemeinsamer Index mit Präfix (einfach, Seitenkanal über Epochen-Anhebung) oder Index je Mandant (isoliert, mehr Speicher und Verwaltung). Empfehlung: Präfix jetzt, je Mandant bei nachgewiesenem Bedarf.
- **Q4 Defaults.** `max_active_tx` und `max_guard_age` (heute `None`). Ein Default für `max_guard_age` schützt vor hängenden Lesern, ändert aber das Verhalten langer Scans. Entscheidung nach Messung der Lesedauern.
- **Q5 Zweite Konfliktquelle (`SequenceLog` im Validator).** Empfehlung: entfernen. Der Commit-Index ist die einzige Quelle. Der Pfad nutzt eine unstabile Schlüssel-zu-`DocId`-Ableitung und kostet O(n log n) je Schlüssel. Einzige bekannte Nutzer sind Tests. Vor dem Entfernen sind Store- und Engine-Aufrufer zu prüfen.
- **Q6 `KeyFingerprint`-Default.** `LengthOnly` (empfohlen) oder `Hash`. Abwägung Diagnosewert gegen Rückschlussrisiko.
- **Q7 Bereichslesen.** Reichen Präfixe, oder werden `[start, end)`-Intervalle gebraucht? Hängt von den Lesepfaden der Engine ab (Range-Scans, Hybridsuche).
- **Q8 Reihenfolge der Commits bei Gruppen-Commit.** Der Vertrag fordert aufsteigende Registrierung. Wenn der Store künftig Commit-Registrierungen parallelisiert, braucht der Index einen Sequenzier-Puffer. Das ist heute nicht nötig, aber zu entscheiden, bevor der Gruppen-Commit ausgebaut wird.

## 9. Rückverfolgbarkeit, Abnahme, Grenzen der Analyse

### 9.1 Matrix Befund → Invariante → Paket → Test

- F-01 → INV-SNAP-1/2/3 → WP-M1, M4 → R-01, Loom 1
- F-02 → INV-TX-1/2 → WP-M1, M3 → R-02, Loom 3
- F-03 → INV-SSI-1 → WP-M1, M2 → R-03, Orakel
- F-04 → Port `CommitValidator` (4.5, 4.9) → WP-M3 → R-04
- F-05 → INV-SEQ-2, INV-HOR-1 → WP-M1 → R-05
- F-06 → INV-SSI-5 → WP-M2 → R-06
- F-07 → INV-SSI-2/5 → WP-M2 → R-07, Orakel
- F-08 → INV-SSI-6 → WP-M2 → R-08, Orakel
- F-09 → INV-BUD-1/2/3 → WP-M4 → R-09, Loom 4
- F-10 → INV-TX-3 → WP-M4 → R-10
- F-11 → INV-TX-4, INV-HOR-1 → WP-M4 → R-11
- F-12 → Architektur 4.4 → WP-M4 → R-12
- F-13 → INV-PRIV-1 → WP-M1 → R-13
- F-14 → INV-SSI-4, INV-DET-1 → WP-M2 → R-14
- F-15, F-16 → INV-LOCK-1/2 → WP-M4 → R-15, Loom 6
- F-17 → 4.4 (`seq_log`) → WP-M5 → R-16
- F-18 → INV-SNAP-5, 4.8 → WP-M3 → R-17
- F-19 → 4.8 Komplexitätsziele → WP-M2, M6 → R-18
- F-20 → INV-SEQ-1 → WP-M3 → R-19
- F-21 → 4.1, 4.9 (Punkte 6, 7) → WP-M2, M6 → Orakel, Szenarien in 6.2
- F-22 → INV-SSI-3, 4.9 (Punkt 5) → WP-M2 → R-20
- F-23 → Doku-Sync-Gate → WP-M0 → R-21
- F-24 → Hygiene → WP-M0, M3 → R-22

### 9.2 Definition of Done je Arbeitspaket

1. Alle Red-first-Tests des Pakets existierten vor der Korrektur und schlagen ohne sie fehl (Nachweis im PR).
2. Alle CI-Gates aus 5.3 sind grün, inklusive Loom und Mutationsziele aus 6.4 für die berührten Funktionen.
3. Keine neue `unsafe`-, `unwrap`-, `expect`-, `panic`-Stelle und keine Indexierung außerhalb der erlaubten Ausnahmen.
4. `API.md` und Doctests sind aus dem Code generiert und stimmen überein. Die Sperrenordnung in `lib.rs` entspricht 4.7.
5. Kein Schlüsselbyte in Fehlern, `Debug` oder Logs (Canary-Test grün).
6. Benchmarks zeigen keinen Rückschritt oberhalb der Rauschgrenze der Baseline.
7. Betroffene Aufrufstellen in `contextra-store` und `contextra-engine` sind migriert, deren Testsuiten grün.
8. Jeder Befund trägt im PR den Verweis auf Invariante und Test (Matrix 9.1 wird gepflegt).

### 9.3 Zusätzlich geprüfte blinde Flecken

- **Poisoning, Panics in `Drop`:** `parking_lot` kennt kein Poisoning. `SnapshotGuard::drop` ruft nur `release_by_id`, das nicht paniert. Kein Befund.
- **Arc-Zyklen:** Guard → Registry ist einseitig. Kein Befund.
- **Überlauf der Sequenz:** `2^63` ist praktisch unerreichbar. `Seq::new` liefert dennoch Fehler statt Wrap. Additionen in Budgetpfaden werden saturierend (F-09, F-24), weil das Release-Profil `overflow-checks = true` hat und ein Überlauf dort paniert.
- **Reaper-Starvation:** `try_write` überspringt belegte Shards. Dauerhaft belegte Shards werden nie gereapt. Mit dem Zustandsautomaten (INV-TX-2) wird zusätzlich ein Alarm gesetzt, wenn ein Shard über mehrere Durchläufe übersprungen wurde.
- **`TxId`-Wiederverwendung nach Neustart:** liegt beim Store (Vergabe). MVCC erzwingt `TxAlreadyActive` und hält Grabsteine begrenzt. Der Store MUSS `TxId`s über Neustarts hinweg eindeutig vergeben (4.9, Punkt 5).
- **Serde-Kompatibilität:** `TxBufferConfig` und `IndexOp` sind `Serialize`/`Deserialize`. Das Umbenennen von `tx_timeout` braucht einen Alias, damit gespeicherte Konfigurationen weiter lesbar bleiben.
- **Dopplung `contextra-vector`:** autark gewollt, aber ohne gemeinsame Konformität. Siehe WP-M5.

### 9.4 Grenzen dieser Analyse

- Es wurde **nichts gebaut oder ausgeführt** (keine Rust-Toolchain in der Sandbox). Befunde mit \[C\] sind aus dem Quelltext abgeleitet, \[H\] sind zu reproduzieren. Die Reproduktionstests stehen in Kapitel 6.
- Die 17 Integrationstests und die Benchmarks wurden **nicht im Detail gelesen**. Aussagen zur Abdeckung stützen sich auf Dateinamen und auf `lib.rs`/`AGENTS.md`. Einzelne in dieser Spezifikation als fehlend genannte Tests können bereits existieren. Vor WP-M1 ist ein Abgleich der Testnamen mit Kapitel 6 nötig.
- Store und Engine wurden nur an den genannten Aufrufstellen gelesen. Das Verhalten von `set_ssi_validator` (F-04) und die Aufrufer von `with_sequence_log` (Q5) sind nicht vollständig geklärt.
- Das Verhalten von `ahash::AHasher::default()` (F-14) hängt von Version und Features ab und ist zu prüfen. Ebenso, ob `Arc<dyn Clock>` mit dem Loom-`Arc` kompiliert (F-16).
- `docs/SPEC.md`, `docs/ENTSCHEIDUNGEN.md` und die Dateien unter `evidence/` wurden nur gezielt durchsucht. Konflikte mit dortigen Entscheidungen (z. B. D-02, K-55) sind vor Umsetzung per ADR-Abgleich zu prüfen.
- Zahlenwerte für Zeitbudgets und der Startwert für `max_active_tx` sind bewusst nicht festgelegt, sondern müssen aus Messungen kommen.
