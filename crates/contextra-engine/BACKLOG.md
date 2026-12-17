# Backlog: `contextra-engine`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-engine --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-engine`).
- **Änderungen wirken auf:** Fassade, `bench`.
- **Neue Kennungen:** `B-700` bis `B-749`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-708` | P2 | Pfadsuche (`src/relations/path.rs`) und `RelationIndex` (`src/relations/index.rs`) auf Naht 2 & Naht 3 härten: (a) kooperativen Abbruch per `should_stop: &dyn Fn() -> bool` (`DEADLINE_CHECK_STRIDE = 64`) in `find_paths` einbauen, (b) `RelationIndex` mit `ErasureLayer` + `LayerScanner` (`LayerWitness` + `c1`–`c7`-Conformance) ausstatten, (c) Löschen als sicheren Default für alle transitiven Ableitungen sicherstellen (`D-203`). | — | `D-200`, `D-202`, `D-203`, `D-204` | Statisch geprüft |
| `B-709` | P2 | Pre-Scope-Retrieval (`INV-SEARCH-3`): `allowed = VisTable(seq) \ ErasureGate \ Superseded ∩ MetadataIndex(Φ) ∩ TimeWindow ∩ ValidityWindow ∩ MemoryType ∩ TrustMin ∩ Scope` **vor** Vektor-/Textsignal berechnen und in `search_stoppable` / SQ8-Crossover (`≤ 5.000`) / ACORN-1 injizieren; Top-`k`-Kürzung erst nach Fusion. | `B-351`, `B-403` | `D-202` | Soll |
| `B-45e` | P3 | Frist in Suche und `recall`: getrennte L1-/L2-Permits im `SearchLimiter` (`ComputePool`), Prüfung ab Aufruf, je Filterknoten, vor jeder Phase und zwischen Hydrationen; 20 % der Frist für Fusion und Hydration reservieren; `deadline_hit`, `underfilled` und `degraded_signals` melden (`CommitSeq(0)` bei Pre-Pin-Ablauf). ACL- und Sichtbarkeitsprüfung entfallen nie. | `B-45a`, `B-45b`, `B-45c`, `B-45d`, `B-709` | `D-186`, `D-204` | Soll |
| `B-47d` | P3 | Beobachtungen schreiben (`_ctx.`-Präfix), `TimeIndex` (parallele Arrays + `BTreeSet`-Tail + `TimeIndex::remap` in `rekey_view`) mit exaktem `TimeWindow` vor dem Score, `(boot_epoch, CLOCK_BOOTTIME)` mit Prozessuhr-Fallback, Warnung ab 10.000 Werten je Feld ohne Schreibverlust, `RetentionPin`, `erase_source` mit aufsteigenden `DocLocks`-Streifen (`0..256`) und `erased_through`. | `B-47a`, `B-151` | `D-188`, `D-189`, `D-197`, `D-202` | Soll |
| `B-710` | P3 | Rohfeature-Kalibrierung & statische Split-Conformal-Abstention (`platt.rs`, `isotonic.rs`, `conformal.rs` aus `ba8a1832b:archiv/v0/rank_archived/calibration/`, auf Rohsignal-Features — nie RRF, `τ_abstain = 0,35`), `DiBuD` (`search/dibud.rs`, Feature `dibud`, default aus) und `isotonic.rs` (PAVA) sind portiert (`ae9c1bb90`, DiBuD-Commit); Rank-Fusion `contextra-rank/src/fusion/*` wird nicht portiert (RRF liegt in `search/fusion.rs`, `contextra-rank` ist arch-gesperrt); offen: Verdrahtung in die Suche (QueryScope/SearchBudget), Kanal-`ChunkSlot`-Adapter, async-Treiber, sowie Clean-Room-Habituation (`habituation`, `T_habit = 60 s` auf `boottime_ns`). | `B-709` | `D-200`, `D-202` | Soll |
| `B-711` | P3 | Deterministische Kognition & Arbeitskontext (1.1): Konsolidierung Stufe 1 (`fed037d62`, `30eec4fb5`) + `transitivity_veto.rs` (Quelle `restore/quarantine/09-katc-rank-cognition/ba8a1832b/archiv/v0/crates/contextra-cognition/src/`; Befund: hängt an `AggregationNode`/`AggregationConfig`/`detect_near_duplicates` und nutzt HashMap/tracing, daher erst zusammen mit der Konsolidierung clean-room, kein Einzelport) + `GroundingValidator` (Löschen als Default für transitive Ableitungen, `D-203`), `ClmScratchpad` (`4efb4ced3`, `ZeroizeOnDrop`, `INV-CLM-1`) + Missionsschleife/`dlq:`. | `B-708`, `B-710` | `D-200`, `D-203` | Soll |
| `B-50b` | P3 | Eigener, begrenzter `ComputePool` (`L1_PERMITS`/`L2_PERMITS`, `Micro`: 1, `Edge`/`Regulated`: ≤ 2) statt des globalen Rayon-Pools; via `oneshot` vom Tokio-I/O-Executor getrennt. | — | `D-192`, `D-204` | Soll |
| `B-43e` | P2 | Text- und Vektorindex sowie `MetadataIndex`/`VisTable` aus `CSG2`-Segmenten (inkl. `analyzer_fingerprint`-Prüfung) auch mit WAL-Rest wiederherstellen. | `B-43d`, `B-403`, `B-517` | `D-184`, `D-202` | Soll |
| `B-26` | P2 | Wechsel des Embedding-Modells: `reembed_bind_fingerprint` (`src/collection/mod.rs`) lehnt heute mit `ModelMismatch` ab. Atomaren Wechsel über neue `GenerationId` + Doppelleser umsetzen (`SPEC §6.2`). | — | `D-179` | Statisch geprüft |
| `B-701` | P4 | `src/metrics_names.rs` ist toter Code (`expect(dead_code)`, `EN-MET-1`): an `MetricsSink` anschließen oder entfernen. | — | `D-179` | Statisch geprüft |
| `B-707` | P3 | Relationen (`D-202`) über MCP und CLI anbieten: `relations_of`, `find_paths`, Kaskadenlöschung. Dabei `_ctx.relations` aus der rohen Metadatenausgabe (`document_to_json`) nehmen und als eigenes Feld ausgeben. Aufbauzeit und RAM des `RelationIndex` bei 100.000 Chunks messen. | `B-708` | `D-202` | Soll |

## Spezifikationen

Reihenfolge: `B-703`, `B-24`. `B-704` ist unabhängig davon. Je Eintrag ein Commit, rote Tests zuerst. Alle Typen sind `pub(crate)`, sofern nicht anders genannt.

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

## Stand (letzte Sitzung)

- **`B-706` (erledigt im Code, Commit siehe Git-Log):** `DocLocks` in `src/collection/doc_locks.rs`, geteilter Guard um `upsert`, exklusiver Guard in `erase_document_impl` und je Dokument in `purge_retired_with_marks`. Roter Test vorher bestätigt (`upsert_waehrend_erase_geht_nicht_verloren`, `upsert_waehrend_purge_retired_geht_nicht_verloren` schlugen fehl). Grün: `cargo test -p contextra-engine --features test-utils --locked` (alle Tests), Stresslauf der beiden Tests 5× grün.
- **`B-706` ungeprüft:** `clippy --all-targets -D warnings` und Zero-Panic-Clippy sind bei Abbruch nicht sauber verifiziert (keine Warnzeilen gesehen, Lauf nicht eindeutig protokolliert). `rustfmt --check` auf `purge.rs` und `erase.rs` ist nach Formatierung grün; `cargo fmt --all --check` scheitert nur an fremden Dateien in `contextra-store/tests/core`. Ein einmal beobachteter Hang eines Tests (`upsert_waehrend_purge_retired…`, Ende des Laufs nicht gesehen) ist nicht reproduziert (weitere Läufe grün), Ursache ungeklärt. Bitte die Tests unter Last wiederholen.
- **`B-700`, `B-704` (erledigt im Code):** `Engine::open_report()`; Suche über `max_concurrent_searches` und `spawn_blocking`, `QueryScope::build_points` für `get`/`explain`. **Ungeprüft:** Messung p50/p95 (1 und 16 Aufrufer) vor/nach der Änderung wurde nicht gelaufen; die 5-%-Grenze ist nicht belegt.
