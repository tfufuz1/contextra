# Backlog: `contextra-engine`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-engine --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-engine`).
- **Änderungen wirken auf:** Fassade, `bench`.
- **Neue Kennungen:** `B-700` bis `B-749`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-706` | P0 | **Datenverlust:** Ein bestätigter `upsert` während `erase` oder `purge_retired` desselben Dokuments geht verloren, danach scheitert jeder weitere mit `Conflict`. [Spezifikation](#b-706-schreibsperre-je-dokument). | — | `D-197` | Verifiziert |
| `B-24` | P1 | Reste nach `erase` in abgeleiteten Segmenten prüfen: Test „`erase` mit weniger als 64 toten Einträgen hinterlässt keine `CSG2`-Reste nach Flush“, `tests/erase_residue.rs`, Vektorindex (`VectorState::retire`). | `B-703` | `D-34`, `D-158`, `D-197` | Statisch geprüft |
| `B-41b` | P1 | Vertrag `B-41` (Wurzel): `OpenReport::cleanup_failed_total` ist seit `B-41a` im Store gesetzt (`src/wal/mfw5.rs`). `Engine::open_report()` muss ihn mit den übrigen Zählern herausgeben. Kann jetzt aufbauen. | `B-41a` erledigt | `D-182` | Statisch geprüft |
| `B-700` | P1 | `OpenReport` des Stores (gekürzte WAL-Enden, Verlusthinweis) wird verworfen. `Engine` muss ihn herausgeben, sonst erfährt kein Produkt von verworfenen Schreibresten. | — | `D-183` | Statisch geprüft |
| `B-703` | P1 | `erase` und `purge_retired` ohne Vollscan mit Texten im Speicher, Quelle danach als `Purged` markieren. **Vorsicht:** `source_record` allein findet nicht alle Fassungen. [Spezifikation](#b-703-alle-fassungen-finden-ohne-vollscan). | `B-706` | `D-197` | Verifiziert |
| `B-704` | P1 | Suche baut den Scope auf dem Tokio-Executor und blockiert ihn. [Spezifikation](#b-704-suche-vom-executor-nehmen). | — | `D-198` | Verifiziert |
| `B-702` | P2 | Präfix `_ctx.` auf allen allgemeinen Schreibwegen mit `InvalidInput` ablehnen. | `B-100` | `D-195` | Soll |
| `B-705` | P2 | `SearchResponse`, `RecallContext` und `EraseOutcome` als `#[non_exhaustive]` kennzeichnen. | — | `D-195` | Soll |
| `B-36` | P1 | Nachholen nach Ausfall des Embedders: `Unavailable` heißt später erneut versuchen, `ComputationFailed` ist endgültig. Kein enger Wiederholungstakt gegen einen offenen Breaker (Reset nach 30 s). Referenz: `crates/contextra-infer-http/tests/recovery.rs`. Roter Test fehlt. | `B-23` | `D-178` | Statisch geprüft |
| `B-43c` | P1 | `load_records` (`src/engine.rs`) auf den blockweisen Scan umstellen, Rohpaare nicht mehr sammeln. | `B-43b` | `D-184` | Soll |
| `B-37a` | P2 | Erzwungenes Verdichten: öffentliche Methode neben `CollectionHandle::compact_if_due`, die die Schwelle `compact_retired_ratio` übergeht. | — | `D-95` | Statisch geprüft |
| `B-45e` | P3 | Frist in Suche und `recall`: getrennte L1-/L2-Permits im `SearchLimiter`, Prüfung ab Aufruf, je Filterknoten, vor jeder Phase und zwischen Hydrationen; 20 % der Frist für Fusion und Hydration reservieren; `deadline_hit`, `underfilled` und `degraded_signals` melden (`CommitSeq(0)` bei Pre-Pin-Ablauf). ACL- und Sichtbarkeitsprüfung entfallen nie. | `B-45a`, `B-45b`, `B-45c`, `B-45d`, `B-704` | `D-186` | Soll |
| `B-47d` | P3 | Beobachtungen schreiben, `TimeIndex` (parallele Arrays + `BTreeSet`-Tail + `TimeIndex::remap` in `rekey_view`) mit exaktem `TimeWindow` vor dem Score, Rückfall auf Prozessuhr, Warnung ab 10.000 Werten je Feld ohne Schreibverlust, `RetentionPin`, `erase_source` mit aufsteigenden `DocLocks`-Streifen (`0..256`) und `erased_through`. | `B-47a`, `B-702`, `B-703` | `D-188`, `D-189`, `D-197` | Soll |
| `B-49b` | P2 | `KeyProvider` durchreichen und Passphrasenwechsel anbieten. | `B-49a` | `D-191` | Soll |
| `B-50b` | P3 | Eigener, begrenzter Suchpool statt des globalen Rayon-Pools. Nutzen von `rayon::join` auf vier Kernen messen: unter 10 % bei p95 läuft `Edge` sequenziell. | — | `D-192` | Soll |
| `B-43e` | P2 | Text- und Vektorindex aus Segmenten mit WAL-Rest aufbauen. | `B-43d` | `D-184` | Soll |
| `B-26` | P2 | Wechsel des Embedding-Modells: `reembed_bind_fingerprint` (`src/collection/mod.rs`) lehnt heute mit `ModelMismatch` ab. Ablauf zum Neu-Einbetten als eigene Entscheidung festlegen, dann umsetzen. | — | `D-179` | Statisch geprüft |
| `B-701` | P4 | `src/metrics_names.rs` ist toter Code (`expect(dead_code)`, `EN-MET-1`): an `MetricsSink` anschließen oder entfernen. | — | `D-179` | Statisch geprüft |

## Spezifikationen

Reihenfolge: `B-706`, `B-703`, `B-24`. `B-704` ist unabhängig davon. Je Eintrag ein Commit, rote Tests zuerst. Alle Typen sind `pub(crate)`, sofern nicht anders genannt.

### `B-706`: Schreibsperre je Dokument

**Umsetzung**
1. Neues Modul `src/collection/doc_locks.rs`: `DocLocks` mit 256 `Arc<tokio::sync::RwLock<()>>`. Streifen = erstes Byte von `blake3(tenant_be ‖ col_be ‖ doc_key)`. Zugriff ohne `[]` (Zero-Panic).
2. `write(tenant, col, &DocKey)` liefert den geteilten, `purge(tenant, col, &DocKey)` den exklusiven Guard, beide als `Owned…Guard`.
3. `Engine` besitzt ein `Arc<DocLocks>` und gibt es jedem `CollectionHandle` mit. Pro Handle eine eigene Instanz wäre wirkungslos.
4. `upsert` und `insert`: geteilter Guard um die ganze `retry_any`-Schleife. Nicht je Versuch holen.
5. `erase_document_impl`: exklusiver Guard als erste Anweisung, gehalten bis zum Ende der Funktion.
6. `purge_retired_with_marks`: je Dokument exklusiver Guard, **danach** Manifest lesen, dann `purge_keys`. Nie zwei Guards zugleich halten.

**Nicht tun:** Guard in `delete` oder `erase_slots` nehmen (unnötig), einen synchronen Lock über `.await` halten, die Sperre nur um `purge_keys` legen (das Fenster beginnt beim Lesen des Manifests).

**Rote Tests**
- `upsert_waehrend_erase_geht_nicht_verloren` (`tests/erase.rs`, vier Worker): 500 Fülldokumente, dann 100 Runden `erase_with_marks` parallel zu `upsert` desselben Dokuments. Nach jedem bestätigten `upsert`, der nach dem Ausblenden kam, ist das Dokument lesbar, und ein weiterer `upsert` gelingt. Vor der Änderung in der ersten Runde rot.
- Derselbe Ablauf mit `delete` und `purge_retired_with_marks`.
- Nach der Schleife schließen, öffnen, `upsert` gelingt.
- Modultest `DocLocks`: Solange der exklusive Guard lebt, ist ein geteilter für dasselbe Dokument nicht zu haben. Zwei geteilte gehen zugleich.

### `B-703`: Alle Fassungen finden ohne Vollscan

**Umsetzung** in `src/collection/purge.rs`
1. `struct DocRecords { keys: BTreeSet<Bytes>, marks: ErasureMarks }`. Keine Texte, keine `ChunkRecord`.
2. `current_records(&DocKey) -> Result<DocRecords>`: `source_record` holen. Für jeden Slot Schlüssel mit der Generation **aus dem Quellendatensatz** (`rec.gen`, nicht `current_gen()`) bilden, unter einem Pin per `get_at_seq_tracked` lesen, Marke bilden. Fehlende Datensätze überspringen, sie sind schon entfernt.
3. `older_generations(want: Option<&BTreeSet<DocKey>>) -> Result<BTreeMap<DocKey, DocRecords>>`: für jede Generation `0..gen` der Sicht `scan_prefix_bounded` mit Seiten zu 256 Datensätzen und Cursor. `None` heißt: alle Dokumente. Bei Generation 0 ist nichts zu tun.
4. `erase_document_impl` unter dem Guard aus `B-706`: ausblenden, dann 2. und 3. vereinigen, `NotFound`, wenn weder Manifest noch Datensatz da ist, `purge_keys` mit dem Manifestschlüssel, zuletzt `mark_source_purged`.
5. `affected_slots` bleibt bei `Purged` die Zahl der gefundenen Datensätze aller Generationen. Bei `Accepted` und `Gated` reicht die Slotzahl des Manifests, trotzdem müssen die Marken vollständig sein.
6. `purge_retired_with_marks`: aktuelle Generation ebenfalls seitenweise lesen und nur zurückgezogene Slots aufnehmen, dazu 3. mit `None`. Sicht **einmal** holen und Generation und Sichtbarkeit aus ihr nehmen. Je Dokument unter dem Guard:
   - Manifest vorhanden: nur die gesammelten Schlüssel löschen, **nicht** markieren.
   - Manifest fehlt: zusätzlich `current_records` aufnehmen (das Dokument kann nach dem Scan gelöscht worden sein), Manifestschlüssel dazu, löschen, dann `mark_source_purged`.
7. `erasure_marks` auf dieselben Funktionen umstellen, `stored_records`, `document_records` und `StoredRecord` entfernen.
8. `mark_source_purged` nur nach `EraseStage::Purged`. Ein Fehler dabei wird zurückgegeben, nicht verschluckt. Ein erneutes `erase` ist dann gefahrlos.

**Nicht tun:** sich allein auf `source_record` oder das Manifest verlassen. Alte Generationen nur durchsuchen, „wenn nötig“: Der Katalog weiß nicht, ob es nötig ist.

**Tests**
- `erase_nach_verdichtung_entfernt_alte_generation`: zwei Fassungen, `compact_collection`, `erase_with_marks(Purged)`. `affected_slots == 3`, Plattenscan ohne Treffer. Ist heute grün und wird mit dem naheliegenden, falschen Weg rot: einmal absichtlich so ausführen (`R-12`).
- Dasselbe mit `delete` **vor** der Verdichtung, mit zwei Verdichtungen und mit Neustart zwischen Verdichtung und `erase`.
- `erase_liest_nur_eigene_datensaetze`: Zähler gelesener Datensätze (nur unter `cfg(test)`), 10 und 1.000 Fülldokumente, Generation 0, gleicher Wert.
- `older_generations` mit zwei Dokumenten liest jede Seite einmal.
- Nach `erase` meldet `source_record` den Zustand `Purged` ohne Slots. Danach neu anlegen, löschen und erneut entfernen geht.
- Bestehende Tests in `tests/erase.rs` und `tests/erase_residue.rs` bleiben unverändert grün.

**Messen:** RSS-Spitze von `erase` bei 100.000 Chunks vorher und nachher, Werte in den Commit.

### `B-704`: Suche vom Executor nehmen

**Umsetzung**
1. `EngineConfig` bekommt `max_concurrent_searches: Option<NonZeroUsize>`. `None` heißt `std::thread::available_parallelism()`, ersatzweise 1. `Engine` besitzt ein `Arc<tokio::sync::Semaphore>` und gibt es jedem Handle mit.
2. `search`: `ensure_open`, `validate_query`, Mandantenprüfung (`NotFound` ohne Warten), dann `acquire_owned().await`, dann `spawn_blocking`.
3. Im Blocking-Task zuerst den Platz in eine lokale Variable übernehmen, dann Pin, Sicht und Scope wie in `build_scope`, dann der heutige Ablauf. Handle dafür klonen (`CollectionHandle` ist `Clone`).
4. `hydrate_once` bleibt außerhalb, ohne Platz. Der Scope hält dabei Pin und Leser wie heute.
5. `QueryScope::build_points(pin, view, principal, gate, opts, slots)` neu in `src/search/scope.rs`: prüft je Slot `vis.visible`, Rechte, Taint und Löschsperre. Die Regeln liegen in **einer** gemeinsamen Funktion mit `build`, nicht kopiert.
6. `get`: Pin, Sicht, Manifest am Stand des Pins lesen, dann `build_points` mit dessen Slots. `explain`: ebenso mit dem Manifest aus der Sicht, bleibt synchron.

**Nicht tun:** `block_in_place`, den Platz im async-Teil behalten (bei Abbruch des Aufrufers wäre er zu früh frei), den Pin vor dem Warten nehmen, in `recall` einen zweiten Platz holen (es ruft `search` auf).

**Rote Tests** (Modultests, sie brauchen die Sicht)
- `suche_blockiert_executor_nicht` (`current_thread`): Ein eigener Thread hält `view.state.write()` 500 ms, daneben zählt ein 10-ms-Timer. Mindestens 20 Ticks. Vor der Änderung 1.
- `platz_gehoert_dem_blocking_task`: Grenze 1, Sicht gesperrt, erste Suche starten und ihren Aufruf abbrechen. Es ist kein Platz frei, bis der Task endet.
- `wartende_suche_haelt_keinen_pin`: Grenze 1, belegt. Eine zweite Suche wartet, `gc_horizon` wandert mit neuen Commits weiter.
- `punktpruefung_gleicht_vollem_scope` (Proptest über Rechte, Taint, Löschsperre und Lesestand): `build_points(slots)` gleicht `build().allowed ∩ slots`.
- Fremder Mandant: `NotFound` auch bei belegter Grenze, ohne Warten.

**Messen:** p50 und p95 der Suche mit 1 und 16 gleichzeitigen Aufrufern, vorher und nachher. Mehr als 5 % langsamer bei einem Aufrufer ist ein Fehler.

## Wissen für Änderungen

- Einziger Schreibweg ist `LsmStorage::submit_commit`.
- Nach einer Verdichtung bleiben die Datensätze der alten Generation auf der Platte, der Katalog kennt deren Slots nicht mehr (`D-197`).
- Ein laufender `spawn_blocking`-Task lässt sich nicht von außen abbrechen, deshalb die kooperative Frist (`D-186`).
- Kein Hintergrund-Rebuild mit vorläufigen Treffern, solange Taint fehlt (`D-184`).
