<!-- PLAN.md, Rang 4 nach docs/SPEC.md §2 (D-106). Normtext steht in der SPEC; diese Datei beschreibt nur die Umsetzung. -->
# PLAN `contextra-engine`

## 1. Kopf

| Feld | Wert |
| --- | --- |
| Crate | `contextra-engine` (`crates/contextra-engine`) |
| Ring/Klasse | 3 / C |
| Disposition | umbauen (Commit über `submit_commit`, `QueryScope`) |
| Stand | 13.12.2026, Neufassung auf Basis `HEAD 84b1f12` plus Arbeitsbaum (Schritte 11, 12a, Hygiene; noch nicht committet) |
| Messbasis | **Rust 1.89.0** (gepinnt, Bezug über conda-forge). 64 Tests grün (Lib 19); `fmt`, Clippy `-D warnings`, Zero-Panic-Gate und D-93-Gate sauber; Abdeckung 82,5 % Zeilen, 80,8 % Funktionen, 83,7 % Regionen (`cargo llvm-cov`) |
| Entscheidungen | D-54, D-70, D-71, D-72, D-88, D-89, D-93, D-94, D-95, D-100, D-101, D-103, D-118, D-156, D-158, D-165, D-168 |
| Befunde | EN-1…EN-10, EX-01…EX-25 (`docs/fehlerinventar.md`), Wurzel `B-1`, `B-8`, `RP-1`, `RP-3`, `RP-5`, P0.2, P1, P2, P8.4 |
| SPEC | §4, §5, §6.9, §8 |

## 2. Zweck und Abgrenzung

Orchestriert Dokumentoperationen und Abruf: Vorbereitung eines atomaren Commits, `EngineApplier` als einziger Schreiber der Sichten, `QueryScope` als einziger Lese-Eingang, Fusion, Hydration, Kontext-Packer, Engine-Anteil der Löschung.

**Nicht Aufgabe:** Durability und Slot-Vergabe (`store`), Indexalgorithmen (`vector`, `text`, `graph`), Chunking (`ingest`), Protokoll (`mcp`, `cli`).

## 3. Ist-Stand

4 750 Zeilen `src`, 57 `pub fn`, 48 `pub(crate) fn`. Schreibpfad ausschließlich über `submit_commit`. Tests: 10 eigene `[[test]]`-Ziele plus Unit-Tests; rund 30 Altdateien in `tests/` ohne Ziel stehen in der Ratsche `ENGINE_TEST_PORTIERUNG` (`tests/arch/tests/engine_test_portierung.rs`).

| Fähigkeit | E | C | T | M |
| --- | --- | --- | --- | --- |
| `insert`/`upsert`/`delete` als ein Commit | ✔ | ✔ | ✔ | – |
| `ChunkSlotRef`, Aktor löst auf | ✔ | ✔ | ✔ | – |
| `QueryScope`: ACL, Mandant, Taint vor Top-k, auch nach Neustart | ✔ | ✔ | ✔ | – |
| Gebündelte Hydration (`multi_get_at`) | ✔ | ✔ | ◐ (Unit-Tests; kein Zähler am Store) | – |
| `erase`: Retire, `Gated`, `Purged` für Dokumente, dauerhaft über Neustart | ✔ | ◐ (`Slots` mit `Purged` abgelehnt; nach `delete` nicht auflösbar, EX-02) | ✔ | – |
| Vektorsignal (Flat-Tail ∪ HNSW) | ✔ | ◐ | ✔ | ◐ 30k×128 Recall@10 1,0; 100k offen |
| Textsignal über `contextra-text`, BM25 über `allowed` | ✔ | ✔ | ✔ | ◐ RSS-Abnahme erledigt, Latenz 100k offen |
| `bound_fingerprint` | ✔ | ✔ | ✔ | – |
| Metadaten- und Zeitfilter vor Score | ✔ (Metadatenfilter) | ✔ | ✔ | – |
| Compaction-Auslöser (`D-95`) | ✔ (`compaction_due` / `compact_if_due`) | ✔ | ✔ | – |
| Abdeckung | – | – | 89,0 % Zeilen | gemessen 14.12.2026 |

### Abdeckung je Datei (gemessen, Zeilen)

| Datei | Zeilen | Abdeckung | Lücken (Zeilen, nach Messung) |
| --- | --- | --- | --- |
| `metrics_names.rs` | 33 | 0,0 % | alle (Panic-Schutz um Metrik-Sink) |
| `apply/vis_table.rs` | 169 | 63,9 % | 73–83, 95–105, 128–145, 206–222: Überlauf-Seiten (`overflow`) |
| `packer/mod.rs` | 252 | 67,9 % | 81 Regionen, u. a. Budget- und Sortierzweige |
| `commit/prepare.rs` | 260 | 73,8 % | 68 Regionen, Fehler- und `NoOp`-Zweige |
| `erasure/mod.rs` | 59 | 76,3 % | 14 Zeilen |
| `erasure/kernel.rs` | 94 | 78,7 % | Funktionen 50 % |
| `engine.rs`, `collection/mod.rs`, `apply/mod.rs` | 267 / 660 / 527 | 82–84 % | Fehlerpfade, `explain`, `sources`, Ablehnungen |
| `search/*`, `apply/views.rs` | – | 88–99,5 % | Randfälle |

### Befunde

| ID | Sev | Befund | Status |
| --- | --- | --- | --- |
| EN-1 | P0 | Löschsperre flüchtig, `erase(Document)` ohne Löschkern | ✔ (Dokument); `Slots` bis `gated`, `Purged` → `CapabilityUnsupported` |
| EN-2 | P0 | Mandant des `Principal` nicht gegen Handle geprüft | ✔ `build_scope` liefert `NotFound` |
| EN-3 | P0 | Taint nach Neustart nicht aufgebaut | ✔ Präfix-Scan beim Öffnen |
| EN-4 | P1 | `candidate_k * 2` Überlauf | ✔ `MAX_SEARCH_K`, `saturating_*` |
| EN-5 | P1 | `DurabilityOutcomeUnknown` zu `Internal` | ✔ `CommitOutcome::into_result` |
| EN-6 | P1 | Falsche Anfragedimension liefert still 0 Treffer | ✔ `InvalidInput` |
| EN-7 | P2 | Dekodierfehler verschluckt | ✔ `ApplyInvariantViolation`, Hydration meldet Fehler |
| EN-8 | P2 | Einzel-Reads in der Hydration; Textsignal unter Sicht-Lock | Hydration ✔ (13.12.); Lock-Dauer offen (Schritt 19) |
| EN-9 | P2 | Ungenutzte Kanten, `filter.rs` | ✔ |
| EN-10 | P1 | `parse_manifest_key` verwarf Mandant 0 | ✔ |
| EX-02 | P0 | `erase` nach `delete` unmöglich | Entscheidung E-1, wartet auf Freigabe |
| EX-04 | P0 | Purge deckt nur aktuelle Generation; Vektoren, Postings, HNSW fehlen | offen, Schritt 17 |
| EX-23 | P2 | Nachgereichte Vektoren könnten als `NoOp` verloren gehen | ✔ behoben (`vectors_changed` in `collection/mod.rs` / `prepare_write`) |
| EX-25 | P0 | Slot-Nummern vor dem Commit gelesen, Cutover erhöht Version → `Conflict` | ✔ widerlegt für `Any` (`delete_races_cutover` grün) |

### SPEC-HO (Einarbeitung 14.12.2026)

Original: `docs/research/spec-haertung-optimierung.md` (informativ, Rang 7).

| Paket | E | C | T | M |
| --- | --- | --- | --- | --- |
| A1 Marken (26, 27) | ✔ | ✔ (`ErasureMarks`, `erase_with_marks`) | ✔ | – |
| A3/1, A5, A6 (25, 28, 21) | ✔ | ✔ | ✔ | – |
| A4 SlotRef (29) | ✔ (Fehlervariante offen) | ✗ | ✗ | – |
| B1, B2 (30, 31) | ✔ | ✗ | ✗ | – |

## 4. Abhängigkeiten

| Richtung | Am HEAD | Ziel |
| --- | --- | --- |
| intern | `types`, `ports`, `store`, `crypto`, `vector`, `text` | unverändert; `checkpoint` bleibt draußen (RF-5), `graph` bleibt draußen (`D-165`) |
| extern | `bytes`, `serde`, `tokio`, `parking_lot`, `rayon`, `roaring`, `blake3`, `tracing` | `tracing` nur behalten, solange `maybe_spawn_hnsw_build` Fehler meldet |
| Dev | `testkit`, `tempfile`, `proptest`, `loom` | `loom` wird mit Schritt 23 erstmals genutzt (sonst entfernen) |
| Features | keine | keine ohne Code |

## 5. Zielarchitektur

```
DocumentWrite ─ validate ─ prepare ─ submit_commit ─► EngineApplier ─► Sichten
SearchQuery ─ validate ─ CollectionHandle::scope() ─ Signale ─ Fusion ─ 1× multi_get_at ─ assemble_hits ─ Packer
erase ─ Retire (WAL) ─ ErasureKernel des Stores ─ Gate als Spiegel des Store-Zustands
```

Nebenläufigkeit: ein Schreiber der Sichten (Applier auf dem Store-Thread, ohne Tokio-Laufzeit), Leser unter `RwLock` ohne `.await`. Die Hydration holt alle Datensätze **vor** dem Lesen der Sicht und hält den Sicht-Lock nur während der synchronen `assemble_hits`.

Die Löschsperre wird nicht in der Engine neu gebaut: `erase` committet zuerst `Retire`; `ErasureGate` deckt nur ältere, noch gepinnte Snapshots ab (Schlüssel `(tenant, col, gen)`).

## 6. Datenformate und Persistenz

Kein eigenes Format. Dauerhaft sind `ChunkRecord` und `DocumentManifest` (Codec im `store`) und `CSG2`-Deltas. Taint und Textsicht werden beim Öffnen aus den Datensätzen aufgebaut (Variante A, kein Formatwechsel). **Einzige geplante Formatänderung:** Tombstone-Manifest (E-1); sie braucht Rückfrage und Eintrag im Register.

## 7. Fehlerverhalten

| Fall | Soll | Beleg |
| --- | --- | --- |
| `fsync`-Ausgang unbekannt | `Err(DurabilityOutcomeUnknown)` unverändert | `commit::tests` |
| Versionskonflikt | `Err(Conflict)`; bei `Any` begrenzte Wiederholung (`PS-F05`) | `st36_lost_update_rejected` |
| `k = 0` oder `> MAX_SEARCH_K` | `Err(InvalidInput)` | `en_regressions` |
| Falsche Dimension | `Err(InvalidInput)` | `en_regressions` |
| Sichtbarer Slot ohne Datensatz, defekter Datensatz, Längenabweichung | `Err(Internal)` bzw. Dekodierfehler, nie überspringen | `search::hydrate::tests` |
| Abgelaufener Pin | `SnapshotExpired` | `D-103` |
| Fremder Mandant | `NotFound` | `en_regressions` |
| Handle nach `close` | `Closed` (auch `bound_fingerprint`) | `bound_fingerprint_after_close_is_closed` |
| Abbruch der Future nach `submit_commit` | Commit läuft zu Ende | Store-Garantie |

## 8. Invarianten und Garantiegrenzen

1. **I-ENG-2** Alle Signale und die Hydration nutzen denselben `&QueryScope`.
2. **I-ENG-3** Genau eine Hydrationsphase mit genau einem gebündelten Read.
3. **I-ENG-4** ACL und Taint wirken vor Score und Top-k, vor und nach Neustart; die Hydration prüft beides erneut.
4. **I-ENG-8** BM25-Statistik nur über `allowed`.
5. **I-ENG-9** `scope.tenant == handle.tenant`.
6. **I-ENG-10** Eine gemeldete Löschstufe übersteht einen Neustart.
7. **I-ENG-11** Kein Eingabewert führt zu Panic.
8. **I-ENG-12 (neu)** Live-Sicht ≡ Replay-Sicht ≡ Restore-Sicht (Sichtbarkeit, Taint, ACL, Manifeste).

Garantiegrenze (`D-101`): `delete` ist Retire. „Physisch entfernt“ gilt erst bei `Purged`, und nur für aktive Contextra-Dateien.

SPEC-HO, berührte Invarianten und ihr Wächter:

- **I-ENG-5** (Gleichstände deterministisch nach aufsteigendem `ChunkSlot`; bisher nur im Code benannt, `search/fusion.rs`): Schritt 30, Wächter `text` I-TXT-8 und Referenzvergleich.
- **I-ENG-8**: Schritt 30, Wächter `text_signal_stats_match_reference`.
- **I-ENG-10**: Schritte 27 und 29, Wächter `erase_survives_reopen`.

## 9. Öffentliche API

`Engine::{open, create_collection, collection, collections, close}`, `CollectionHandle::{insert, upsert, delete, get, search, recall, erase, explain, sources, bulk_upsert, reembed_bind_fingerprint, dimension, bound_fingerprint, vector_index_idle}` und DTOs. 57 `pub fn`, Obergrenze 150 ist kein Engpass. Zu verengen (Schritt 21): `Engine::{applier, storage, erasure_gate, collection_by_id}` auf `pub(crate)` bzw. `#[doc(hidden)]` hinter Testfeature; `pub mod` durch gezielte Re-Exports ersetzen.

## 10. Umsetzungsschritte

### Entscheidungen (final, soweit nicht als Rückfrage markiert)

- **E-1 (EX-02, Rückfrage Format):** Tombstone-Manifest. `delete` hinterlässt `doc_key`, Slot-Liste, Generation, Version und Status `retired`; `erase`/`purge` lösen darüber auf (`D-158`). Gründe: eine Quelle der Wahrheit, kein zweiter Bestand, der sich auseinanderentwickeln kann. Verworfen: Sekundärindex `doc_key → Slots`. **Umsetzung erst nach Freigabe.**
- **E-2 (Schritt 10):** Metadatenfilter über einen Bitmap-Index je Sicht (`feld → wert → RoaringBitmap`, `BTreeMap`, deterministisch). Der Applier pflegt ihn aus `PutRecord`/`Retire`; beim Öffnen wird er aus den Datensätzen aufgebaut (wie Taint). Der Filter schneidet `allowed` vor Score. Kein Formatwechsel. Grenzen aus `FilterExpr::validate_bounds`.
- **E-3 (Abdeckung):** Gate `cargo llvm-cov -p contextra-engine` mit Ratsche: Zeilenabdeckung darf nur steigen, Startwert 82 %; Ziel 90 % gesamt und je Datei ≥ 80 % außer `metrics_names.rs` (Ziel: Test des Panic-Schutzes).
- **E-4 (Testanbindung):** Jede Altdatei wird entweder portiert (eigenes `[[test]]`, Ratsche sinkt) oder mit Begründung gelöscht, wenn Klasse `L` (entferntes Feature, `D-165`). Klasse `K`/`S` zuerst. Keine Abschwächung von Tests.
- **E-5 (Lock-Dauer, EN-8 Rest):** Erst messen, dann ändern. Das Textsignal läuft unter dem Lesesperre der Sicht; Ziel ist, dass ein Schreiber nie länger als eine Postings-Intersection wartet. Ohne Messung kein Umbau.
- **E-6 (Metriken):** `metrics_names.rs` fängt Panics eines Metrik-Sinks ab (`best-effort-telemetry`). Das ist testbar mit einem Sink, der panict; Test wird Pflicht.

### Vorrang: Rev. 14 (Produktspezifikation)

Erledigt: `PS-F01`, `PS-F02`, `PS-F03`, `PS-F05`, `PS-F06`, `PS-F07`, `PS-F08`, `PS-F10`, `PS-F14`. Offen: `D-158` (Phase 4): `erase` nach Retire über den Quellendatensatz, `purge` für weich gelöschte Quellen, `PS-F11` Erase-Freigabe.

### Schritte

Ein Schritt = ein Commit auf `main`; Test zuerst; danach §3 und §15 aktualisieren.

| Nr. | Wurzel | Schritt | Test zuerst (rot, weil …) | Fertig, wenn | Status |
| --- | --- | --- | --- | --- | --- |
| 1 | P4 | EN-1 Löschkern | `erase_survives_reopen` | Neustart-Test grün | ✔ (Dokument) |
| 2–9 | – | EN-2…EN-7, Triage, Klassen C/T, EN-9 | siehe §15 | grün | ✔ |
| 10 | P2.5 | `SearchQuery.filter: Option<FilterExpr>` nach E-2 | `filter_applies_before_topk` (k=1 mit Filter liefert den passenden Treffer), `filter_survives_reopen` | Proptest: gefilterte Suche ≡ Flat-Scan mit Nachfilter | ✔ 14.12. |
| 11 | P2 | EN-8 Hydration | Unit-Tests `assemble_hits` | ein gebündelter Read | ✔ 13.12. |
| 12 | P1.3 | `D-95` `retired_ratio` verdrahten oder zurückstellen | `compaction_triggers_at_retired_ratio` | Entscheidung im Register | ✔ 14.12. (`retired_ratio`, `compaction_due`, `compact_if_due`) |
| 12a | FA-02 | `bound_fingerprint` | `bound_fingerprint_survives_reopen` | grün | ✔ 13.12. |
| 13 | P7.2 | API verdichten | Zähltest | ≤ 150, interne Zugriffe `pub(crate)` | offen → 21 |
| 14 | P8.4 | HNSW/Text-Segmente | Differenzialtest, `hnsw_catches_up_without_blocking_commit` | Bench 100k gemessen | ◐ |
| 15 | E-3 | Abdeckungsmessung als Gate (`tools/cc/gate.sh`), Ratsche | Rot-Probe: Datei mit 0 % senkt Gate | Gate in CI, Startwert 82 % | offen |
| 16 | EX-23, EX-25 | Rote Tests: (a) Upsert mit nachgereichtem Vektor bei gleichem Inhalt darf nicht `Unchanged` sein; (b) `delete`/`upsert` parallel zu `compact` ergibt nie `Conflict` ohne echten Konflikt | `late_vector_is_not_noop`, `delete_races_cutover` | bestätigt oder widerlegt; bei Bestätigung Korrektur mit Store (`store/PLAN.md` §14) | ✔ 14.12. |
| 17 | EX-04 | Purge über alle Generationen, Vektoren, Postings, HNSW; `freeze*` ohne retirte Slots | `purged_leaves_no_trace_in_vectors_and_postings` (Canary in jeder Datei, nach Neustart) | G-DEL: 0 Treffer auf der Platte | offen |
| 18 | E-1 | Tombstone-Manifest, `erase` nach `delete`, Wiederaufsetzen nach Absturz zwischen Retire und `accept` | `erase_after_delete_purges`, `crash_between_retire_and_accept_resumes` | nach Freigabe; Formatänderung im Register | wartet auf Freigabe |
| 19 | E-5 | Lock-Dauer des Textsignals messen; Schreiber-Wartezeit unter Last — SPEC-HO B5 (ruht): Lock-Konvoi betrifft am HEAD das Textsignal (`state.read()` über Statistik und Suche); `run_vector_signal` sucht bereits ohne Lock. Umbau nur, wenn die p99 der Schreiber-Wartezeit ihn belegt. | Messung vorher/nachher in `evidence/` | Zahl dokumentiert, Umbau nur bei Befund | offen |
| 20 | E-6 | Test für `metrics_names.rs` (panikender Sink) | `panicking_sink_does_not_break_search` | Datei ≥ 80 % | ✔ 14.12. (100 %) |
| 21 | P7.2 | `collection_by_id`, `applier`, `storage`, `erasure_gate` nur intern — SPEC-HO A6: auch `unblock_slots` auf `pub(crate)`; Integrationstests (`erase_residue`, `erase`, `tenant_wrapper_coverage`) über Feature `test-utils` mit `required-features`; `collection_by_id` prüft den Katalog oder wird ebenso intern. Das Feature darf nicht in den Release-Baum gelangen. | Zähltest, Kompilierprobe `contextra`/`mcp`/`cli` | Fassade baut Zusätzlich `cargo test -p contextra-engine --features test-utils --locked` und CI-Prüfung `cargo tree` grün. | ✔ 14.12. (`test-utils`-Feature, interne Module verengt) |
| 22 | E-4 | Testanbindung (Klasse K, S zuerst): `invariant_*`, `tenant_*`, `hybrid_*`, `crud_error_robustness`, `export_import_roundtrip`, `pending_embeddings`, `filter_metadata_eval` (mit 10) | je Datei lauffähig | Ratsche sinkt je Datei | offen |
| 23 | P1 | Loom für Applier und Pin (`loom_applier`), Property Live ≡ Replay ≡ Restore (I-ENG-12) | `loom_applier_vs_reader`, `views_equal_after_replay_and_restore` | grün unter `--cfg loom` | offen |
| 24 | E-3 | Lücken schließen: `vis_table` (Überlaufseiten), `packer`, `prepare` (Fehlerzweige), `erasure/kernel` | je Datei Zweig-Tests | Gesamt ≥ 90 %, je Datei ≥ 80 % | ◐ 89,0 % gesamt (`erasure/kernel` 78,2 %, übrige ≥ 82 %) |
| 25 | SPEC-HO A3/1 | `validate_write` (`commit/prepare.rs`) verlangt `write.collection` == Name des Handles und eindeutigen `chunk_index` je Dokument (ca. 30 Zeilen) Vorher prüfen, dass `contextra-bench` und `tools/storebench` weder fremde Collection-Namen noch doppelte `chunk_index` schreiben. | `write_with_foreign_collection_is_invalid_input`, `duplicate_chunk_index_is_invalid_input` (rot: beides wird angenommen) | `cargo test -p contextra-engine --locked` und `cargo test -p contextra --locked` grün | ✔ 14.12. (Engine grün) |
| 26 | SPEC-HO A1a | Opaker Typ `ErasureMarks` (`#[must_use]`, kein Zugriff auf Klartext) über `erasure_marks(doc_key)`; `erasable_texts` verschwindet aus der öffentlichen API (heute `collection/purge.rs:31`, ohne `Principal`). Die Fassade ist ein eigenes Crate, `pub(crate)` allein reicht daher nicht. Gemeinsam mit `contextra` Schritt 4 | `compile_fail`-Doctest: aus `ErasureMarks` ist kein Text lesbar; Marke eines Textes unter 8 Byte ist der ganze Text oder „nicht prüfbar“ | `cargo test -p contextra-engine --locked` grün (inkl. Doctests), `erasable_texts` nicht mehr `pub` | ✔ 14.12. (`ErasureMarks` + `scan_dir`, `contextra/src/erase.rs` umgestellt) |
| 27 | SPEC-HO A1b | Marken im selben Sperrabschnitt sammeln, in dem `erase` die Slots sperrt (schließt das Fenster zwischen Lesen und Retire in `delete_source`); vorher `erasure/` lesen. Nach Schritt 26, Modell `/deep` | `upsert_between_marks_and_erase_is_covered` (Test-Hook zwischen Sammeln und Sperren; rot: neuer Inhalt fehlt in den Marken) | Test mehrfach grün, `cargo test -p contextra-engine --locked` | ✔ 14.12. (`erase_with_marks` sammelt nach dauerhaftem Retire vor Purge) |
| 28 | SPEC-HO A5 | `BulkOutcome.failed: Vec<(DocKey, ContextraError)>`, `BulkOutcome` `#[must_use]` (`collection/mod.rs`) Die Fassade nutzt `BulkOutcome` ebenfalls und wird im selben Schritt angepasst. | `bulk_failure_keeps_error_class` (rot: nur `String`) | `cargo check --workspace --locked` und Engine-Tests grün | ✔ 14.12. |
| 29 | SPEC-HO A4 | `SlotRef { generation, slot }`, nur von der Engine erzeugt; `EraseTarget::Slots` und `ExplainResponse.visible_slots` tragen ihn; veraltete Generation wird mit Fehler abgewiesen. `ports` Schritt 17 und `store` Schritt 16 sind erledigt (14.12.2026); `prepare_write`, `prepare_delete` und `manifest_ops_for_erase` reichen `self.current_gen()` an `StagedOp::Retire` durch. Offen: `SlotRef`-Fassade an `EraseTarget::Slots`/`ExplainResponse` | `stale_generation_slot_ref_is_rejected` (rot: Slot der alten Generation trifft die neue) | `cargo test -p contextra-engine --locked` grün; eigene Fehlervariante: wartet auf Entscheidung (neue Variante am Ende oder vorhandenes `InvalidInput`) | Teil 1 (Store-Anbindung) ✔ 14.12.; `SlotRef`-Fassade offen |
| 30 | SPEC-HO B1 | Engine-Anteil zu `text` S4b/S4c: Baseline messen (`contextra-bench` Schritt 6), dann `run_text_signal` mit Statistik nach I-ENG-8 aus dem Tail-Zustand statt Zählen über alle `allowed` | `text_signal_stats_match_reference` (rot: kein solcher Pfad) | `cargo test -p contextra-engine --locked`; gemessener Faktor gegen Baseline in `evidence/`, Zielwert nach Messung festgelegt | offen |
| 31 | SPEC-HO B2 | Engine-Anteil: `search/signals.rs` reicht das ef-Zertifikat an `recommended_ef` durch, ohne Zertifikat weiter 800. Nach `vector` VEC-WP-60/61 | `uncertified_index_uses_floor_800` (rot, sobald die Signatur wechselt) | Engine-Tests grün; Latenz als gemessener Faktor gegen Baseline | offen (Rev. 14: Vektorpfad nur optionaler Hybrid) |

Reihenfolge: 15 (Messrahmen), 16 (Hypothesen klären, kann P0 sein), 10, 20, 22, 24, 17, dann 18 nach Freigabe, 19, 12, 21, 23, 14.

Reihenfolge SPEC-HO (§7): 25, 26, 27, dann 28 und 21, danach 30; 31 nach `vector`; 29 spätestens vor dem ersten Produktionsaufrufer von `compact_collection`. Die bisherige Reihenfolge bleibt für die übrigen Schritte.

SPEC-HO Abschnitt 3.9, Backlog, **nicht eingeplant** (Aufnehmen oder Verwerfen wartet auf Entscheidung; Angaben nur gelesen, vor Umsetzung am Code prüfen):

- `delete_source(soft: bool)` wird `enum DeleteMode`.
- `seq: u64` in `get_at_seq`, `multi_get_at`, `pin_checkpoint` wird `CommitSeq`.
- Lesepfade nutzen `TxId::new(0)` statt `TxId::INVALID`.
- Default von `StorageEngine::get_tracked` verfolgt still nicht.
- `EraseTarget` und `DocId` sind doppelt definiert.

## 11. Teststrategie

- Neustart-Tests immer mit `close` **und** mit `drop` ohne `close`; Handles vorher fallen lassen.
- Property: Live-Sicht ≡ Replay-Sicht ≡ Restore-Sicht einschließlich Taint, ACL, Sperren.
- Reine Funktionen (`assemble_hits`, Fusion, Packer) mit Unit- und Proptests; I/O-Pfade mit Integrationstests über `LsmStorage` im Temp-Verzeichnis (`TMPDIR` unter `target/`).
- Crash-Matrix über jeden I/O-Punkt (`commit_crash`).
- Loom für Applier und Pin; Release-Binary-Abnahme über `tests/e2e`.
- Kommentar-Hygiene: Deutsch, Verweise nur auf bestehende Kennungen (`D-xx`, `EN-xx`, `PS-Fxx`); keine `AP-n`; `#[expect]` nur mit `D-93/<kategorie>`; kein `#[allow]` im Produktionscode außer Cast-Lints mit Begründung.

## 12. Gates und Messungen

| Gate | Schwelle | Status (13.12.2026) |
| --- | --- | --- |
| `cargo test -p contextra-engine --locked` | grün | grün, 64 Tests |
| `cargo fmt`, Clippy `-D warnings`, Zero-Panic, D-93 | sauber | sauber |
| `cargo test -p contextra-arch-tests` | grün | 1 rot (`r3_osrng_nur_in_allowlist`, `contextra-crypto`, am HEAD vorhanden) |
| Abdeckung Zeilen | ≥ 90 % (Ratsche, Start 82 %) | 82,5 % |
| Abdeckung je Datei | ≥ 80 % | 6 Dateien darunter |
| Loom, `cargo deny` | grün | nicht gelaufen |
| Insert-p99 10k vs. 100k | ≤ 1,5 × | nicht gemessen |
| Hybrid 100k × 384 | p50 ≤ 2 ms, p99 ≤ 8 ms | nicht gemessen |
| `pub fn` | ≤ 150 | 57 |

## 13. Risiken und Rückfall

| Risiko | Wirkung | Rückfall |
| --- | --- | --- |
| Tombstone-Format ohne Freigabe | `erase` nach `delete` bleibt unmöglich | `delete` + `erase` dokumentiert als zwei getrennte Wege; kein Versprechen für nachträgliches Purge |
| EX-25 bestätigt sich | falsche `Conflict`-Fehler nach Compaction | Slot-Auflösung im Aktor (Store) statt in der Engine |
| Metadaten-Index kostet RAM/Startzeit | Kaltstart | messen; Index nur für Felder, die Filter nennen (lazy je Feld) |
| Abdeckungsgate zu hart | Blockade | Ratsche ab Ist-Wert, nie Grenzwert absenken |
| Altdateien nicht portierbar | stille Lücke | Löschung nur mit Eintrag im Fehlerinventar |
| P8.4 größer als geplant | Flat bleibt | Flat ist Standard, HNSW zugeschaltet ab 20 000 |

## 14. Offene Abhängigkeiten zu anderen Crates

| Partner | Abhängigkeit | Gegenstück |
| --- | --- | --- |
| `contextra-store` | Löschkern (17), Tombstone-Manifest und Aktor-seitige Slot-Auflösung (16, 18), `compact_collection` (12), Test-Zugang zu Read-Zählern für das Gate „1 Read je Suche“ | `crates/contextra-store/PLAN.md` §14 |
| `contextra-types` | `MAX_SEARCH_K`, `FilterExpr` (10) | `crates/contextra-types/PLAN.md` §14 |
| `contextra-vector` | Purge von HNSW und Flat-Tail (17), Segmentformat (14) | `crates/contextra-vector/PLAN.md` §14 |
| `contextra-text` | Purge von Postings (17), Segmentformat (14) | `crates/contextra-text/PLAN.md` §14 |
| `contextra-ports` | synchrone Index-Traits, `StorageEngine::multi_get_at` (Hydration) | `crates/contextra-ports/PLAN.md` §14 |
| `contextra-crypto` | `SecretString` statt `String` in `with_passphrase`; roter Arch-Test `r3_osrng_nur_in_allowlist` | `crates/contextra-crypto/PLAN.md` §14 |
| `contextra` | `bound_fingerprint` für den Start-Abgleich (`FA-02`), API-Verengung (21) | `crates/contextra/PLAN.md` §14 |
| `contextra-mcp` | Löschstufen, neue Fehlerklassen, API-Verengung (21) | `crates/contextra-mcp/PLAN.md` §14 |
| `contextra-cli` | `bound_fingerprint` (`FA-02`), späte Dimensionsbindung | `crates/contextra-cli/PLAN.md` §14 |
| `contextra-ingest` | einziger Chunker liefert `section_id` und `heading_path` | `crates/contextra-ingest/PLAN.md` §14 |
| `contextra-checkpoint` | keine Kante (RF-5); Sicherung läuft über Fassade/CLI | `crates/contextra-checkpoint/PLAN.md` §14 |
| `contextra` | SPEC-HO: Schritt 26 (A1a) vor `contextra` Schritt 4; Schritt 25 vor `contextra` Schritt 5 | `crates/contextra/PLAN.md` §14 |
| `contextra-ports` | SPEC-HO A4: `ports` Schritt 17 vor Schritt 29 | `crates/contextra-ports/PLAN.md` §14 |
| `contextra-vector`, `contextra-text` | SPEC-HO B1/B2: Schritte 30, 31 nach `text` S4b/S4c und VEC-WP-60/61 | jeweilige `PLAN.md` §14 |
| `contextra-bench` | SPEC-HO: Baseline `contextra-bench` 6 vor `engine` 30 | `benchmarks/contextra-bench/PLAN.md` §14 |

## 15. Änderungsprotokoll

- 2026-12-14 (Fortsetzung): Schritte 28 (`BulkOutcome` mit `ContextraError`, `#[must_use]`), 26/27 (`ErasureMarks` opak inkl. `compile_fail`-Doctest, `scan_dir`, `erase_with_marks` nach Retire; `erasable_texts` entfernt, `contextra/src/erase.rs` umgestellt), 21 (`test-utils`-Feature für `Engine::{collection_by_id, applier, storage, erasure_gate}`, `ErasureGate::unblock_slots` und interne Module), 24 (`erasure/kernel.rs`-Unit-Test) und 12 (`D-95` `retired_ratio`, `compaction_due`, `compact_if_due`) umgesetzt.
- 2026-12-14: Schritte 16 (`EX-23`/`EX-25`), 10 (`SearchQuery.filter`), 20 (`metrics_names.rs`), 24 (Abdeckungslücken) und 25 (`SPEC-HO A3/1`) umgesetzt. `EX-23` bestätigt und über `vectors_changed` in `CollectionHandle::upsert_once`/`prepare_write` behoben (`late_vector_is_not_noop`); `EX-25` für `ExpectedVersion::Any` widerlegt (`delete_races_cutover`). `MetadataIndex` (`apply/metadata.rs`, `BTreeMap` + `RoaringBitmap`) im Applier, Cutover-Remap und `load_records` verdrahtet; `SearchQuery.filter` schneidet `allowed` im `QueryScope` vor Top-k nach `FilterExpr::validate_bounds`; `tests/filter_metadata_eval.rs` inkl. Proptest-Orakel portiert. `validate_write` prüft nun `write.collection` und eindeutige `chunk_index`. Clippy-Altlasten in `tests/erase_residue.rs` behoben (`SystemClock`, kein `.ok()`). Gemessen: 72 Tests grün (21 Lib, 51 Integration, 1 ignoriert), `fmt` und Zero-Panic-Clippy (`--no-deps`) sauber; Abdeckung auf 89,02 % Zeilen (89,01 % Regionen, 85,23 % Funktionen) gesteigert.

- 14.12.2026: Einarbeitung SPEC-HO (nur Plan, kein Code): neue Schritte 25–31, Schritte 19 und 21 erweitert, §3, §8, §14.

- 2026-12-13 (Neufassung, Messung unter 1.89.0): Toolchain 1.89.0 über conda-forge (`micromamba`, `rust=1.89.0`, `cargo-llvm-cov` 0.9.4, `llvm-tools-20`). Messbasis ersetzt (vorher 1.97). Schritt 11 (`EN-8`, Hydration): ein gebündelter `multi_get_at` statt Einzel-Reads, reine Funktion `assemble_hits`, Längenabweichung und defekte Datensätze sind Fehler; 6 Unit-Tests. Schritt 12a (`FA-02`): `CollectionHandle::bound_fingerprint` (`tests/bound_fingerprint.rs`, 3 Tests). Hygiene: `AP-n`-Verweise entfernt, Crate-Doku ohne `SUPERSEDES`, totes Feld `PreparedCommit.plan` samt `#[allow(dead_code)]` entfernt. Gemessen: 64 Tests grün, `fmt`, Clippy (`-D warnings`, Zero-Panic, D-93) sauber; Abdeckung 82,5 % Zeilen. Arch-Test `r3_osrng_nur_in_allowlist` ist am HEAD rot (`contextra-crypto`, nicht Engine). Neue Schritte 15–24 und Entscheidungen E-1…E-6 in §10.

- 2026-12-13 (Rev. 14, Phase 2): `PS-F01`, `PS-F03`. Eigener `TextTail`, `tokenize_deterministic` und eigenes BM25 gelöscht; die Textsicht nutzt `contextra-text` (`k1` = 1,2, `b` = 0,75). Retirete Slots werden gebündelt bereinigt, sobald kein angemeldeter Lesestand sie mehr sieht. Beim Öffnen wird der Index parallel aus den Chunk-Texten neu aufgebaut; die Postings der Segmente bleiben ungenutzt, ein gespeicherter Analyzer-Fingerabdruck ist damit unnötig. Kante `engine → text`.

- 2026-12-13 (Rev. 14, Phase 1): `PS-F02`, `PS-F05`, `PS-F06`, `PS-F07`, NUL-Prüfung (`PS-F14`). Der Zwischenspeicher `collections` entfiel; Id und Bindung kommen aus dem Store-Katalog. Tests: `crates/contextra/tests/ps_kernfehler.rs`. Offen: Modellwechsel über `reembed_bind_fingerprint` lehnt der Store ab (`docs/fehlerinventar.md`, Rest zu `PS-F07`).

- 2026-12-12 (`EX-05`, Paket E5): Manifest-Version und Store-Version liefen nach `delete`+Neuanlage und nach jedem Cutover auseinander; jeder weitere `upsert`/`delete` endete mit `Conflict`. Der Store setzt die Version beim Zusammenbau des Manifests (`lsm/actor.rs`, `lsm/ops/cutover.rs`), `upsert` liest sie nach dem Commit zurück. Die Compaction erhöht damit die Dokumentversion: `ExpectedVersion::Exactly` mit älterem Stand liefert `Conflict`.

- 2026-12-12 (`EX-03`, Paket E3): `ErasureGate` ist nach `(tenant, col, gen)` geschlüsselt; `block_slots`, `unblock_slots`, `blocked_bitmap` und `is_blocked` nehmen die Generation. Damit gilt die Annahme aus §5 („Gate muss nach Neustart nicht wiederhergestellt werden“) auch mit Compaction. Test `gate_survives_cutover` (vorher rot). Neue Hypothese `EX-25` (Slot-Nummern über einen Cutover hinweg) muss vor Schritt 12 geklärt sein.

- 2026-12-12 (`EX-01`, Paket E1): `erase(Slots)` entfernt die Slots im selben Commit aus den betroffenen Manifesten (`commit/prepare.rs` `prepare_manifest_without`, FCW vor den Retires); ein Dokument ohne Slots wird gelöscht. Das teilgelöschte Manifest trägt einen Null-Hash, damit der nächste `upsert` nie ein `NoOp` ist. `delete`, `upsert` und `erase(Document)` filtern bereits retirte Slots (`VisTable::is_retired`); `erase(Document, Purged)` sperrt und purgt weiterhin alle Slots des Manifests. Kein Formatwechsel. Tests `erase_slots_then_delete_and_upsert_succeed`, `erase_all_slots_leaves_deletable_doc` (vorher rot). Die Löschsperre in §3 gilt für `Slots` bis `gated`. Offen: `EX-02`…`EX-23` in `docs/fehlerinventar.md`; `purged` für Slots fehlt weiterhin.

- 2026-12-11: Schritt 9 (EN-9). `src/filter.rs` entfernt (kein Nutzer; `MetadataFilter`, `FilterOp`, `extract_memory_type` waren tot). Die Grenzprüfung lebt jetzt als `FilterExpr::validate_bounds` samt `MAX_FILTER_DEPTH`/`MAX_FILTER_NODES` in `contextra-types` (Test `validate_bounds_limits_depth_and_nodes`), Schritt 10 ruft sie auf. `Cargo.toml`: Kanten `checkpoint`, `text`, `vector`, `graph`, `tracing` und `serde_json` sowie die Features `graph` und `background-maintenance` entfernt (ohne Code). `text` und `vector` kommen mit Schritt 14 zurück. `capabilities.toml` bleibt unverändert (`may_depend_on` ist eine Obergrenze; Anpassung braucht Rückfrage). Die nicht kompilierten Altdateien in `tests/` (Ratsche) nutzen weiter `vector`/`graph`; sie müssen beim Portieren die Kante neu begründen. Ein Lint `unused_crate_dependencies` ist nicht eingeschaltet; die Prüfung war manuell per `rg` je Abhängigkeit. `check`, `clippy -D warnings` (engine, types) und alle Engine- und Arch-Tests grün.

- 2026-12-11 (Gate `erasure_gates`): G-2 bei `erasure/mod.rs` `blocked_bitmap` behoben. Der fehlende Eintrag heißt fachlich „nichts gesperrt“, daher jetzt ausdrücklich `map_or_else(RoaringBitmap::new, …)` statt `unwrap_or_default()`; Verhalten unverändert. Die G-3-Baseline (`crud/kv.rs`, `crud/read.rs`, `crud/update.rs`, `contextra_impl/crud.rs`, 16 Altlasten) war veraltet und ist auf 0 gesenkt (Ratsche).

- 2026-12-11: Schritt 7 (Testtriage, Wurzel P0.2/RF-6). `integration` bindet nur noch die zwei kompilierenden Module ein; die 38 übrigen und `supersedes_semantics.rs` stehen mit Klasse und Ziel-WP in der Ratsche `ENGINE_TEST_PORTIERUNG` (`tests/arch/tests/engine_test_portierung.rs`, nur sinkend, Obergrenze 39, Rot-Probe gelaufen). Keine Testdatei gelöscht. `document_lifecycle` auf `Engine`/`CollectionHandle` portiert (Löschen über Neustart, Alles-oder-nichts beim Ersetzen, `get` liest den letzten Stand); die zwei `SUPERSEDES`-Fälle daraus gehören zu 7a. Dabei SPEC-Verstoß behoben: `compute_superseded_slots` verlangte eine sichtbare (ACL-gefilterte) Quelle und widersprach so §8.7 Regeln 2 und 3; die Funktion nimmt keine Sichtbarkeit mehr. Regeln 1–3 als Unit-Tests in `search::supersede`, Regel 4 ist `include_superseded` im Scope. Neu Schritt 7a: Link-Schreibpfad fehlt ganz (`supersedes` hat keinen Schreiber), braucht ein KV-Schlüsselformat (Rückfrage). Vorbefund außerhalb des Schritts: `d94_from_wire_allowlist_gilt` meldet `collection/mod.rs:181` und `search/scope.rs:93` (seit `4f76d283d`).

- 2026-12-11: Schritt 3 (EN-3). `Engine::open` liest je Collection die `ChunkRecord`s der aktuellen Generation per Präfix-Scan und übergibt die Taint-Bitmap an `EngineApplier::reload_manifests`, das sie wie Manifeste und ACL ersetzt (KV-Stand nach dem Öffnen ist maßgeblich). Variante A ohne Formatänderung. Kosten: ein Scan und Dekodieren aller Datensätze beim Öffnen, nicht gemessen. Test `taint_excluded_before_topk_after_reopen` (vorher rot: 0 statt 1 Treffer nach Neustart).

- 2026-12-11: Schritt 6 (EN-7). Der Applier bricht bei defektem `ChunkRecord` mit `ApplyInvariantViolation` ab, bevor er die Sicht ändert. `parse_manifest_key` liefert `Result<Option<_>>`: fremde Schlüssel `None`, Manifest-Form mit unzulässigem Inhalt `Err`. Die Hydration meldet fehlende oder defekte Datensätze sichtbarer Slots als Fehler. Dabei gefunden und behoben (EN-10): `TenantId::try_new(0)` lehnt `SYSTEM` ab, daher hat `KvDelete` Manifeste des System-Mandanten nie aus der Sicht entfernt. Tests `decode_tests::*`; Applier-Tests nutzen gültige Datensätze (`test_record_bytes`). Clippy der Engine ist nur noch durch `retired_ratio` (Schritt 12) rot.

- 2026-12-11: Sofortschritte aus §10 umgesetzt. Schritt 1 (erster Teil): `EraseTarget::Slots` → `CapabilityUnsupported`, Löschkern-Anbindung offen. Schritt 2: Mandantenprüfung in `build_scope` (`NotFound`); `collection_by_id` bleibt bis Schritt 13 `pub`. Schritt 4: `validate_query` (`k` in `1..=MAX_SEARCH_K`, Dimension, auch `recall.candidate_k` über `search`), `saturating_mul` in `signals.rs`; ein Proptest über `k` steht noch aus, abgedeckt sind Grenzwerte. Schritt 5: `CommitOutcome::into_result` statt drei eigener Abbildungen (`commit_catalog` entfällt). Nebenbei: Casts im Packer über `sat_usize`. Clippy bleibt rot nur durch EN-7 (Schritt 6) und `retired_ratio` (Schritt 12). Befunde in `docs/fehlerinventar.md` eingetragen.

- 2026-12-11: Neufassung nach Wurzel-PLAN Rev. 2 in den 15 Pflichtabschnitten. Befunde EN-1…EN-9, davon EN-1…EN-4 und EN-6 per temporärem Test reproduziert. Die AP-Gliederung der Vorfassung ist durch die Schritte in §10 ersetzt.

### Frühere Einträge (unverändert übernommen)

- 2026-12-10 (Store WPS-03): `EngineApplier::restore` neu, Gegenstück zum Port `CommitApplier::restore`. Stellt Sichtbarkeit, Vektoren und Text-Tail (aus Postings, Tokenreihenfolge entfällt) her und setzt `applied_seq`. Nicht aus Segmenten: Dokument-Manifeste, ACL-Bitmaps, `tainted` (KV-Bestand, Engine-Schritt 2).
- 2026-12-10 (`EN-01`, `EN-02`): `Engine::create_collection(tenant, name, dim, fingerprint)` liest die `CatalogColId` aus dem Store-Katalog statt sie lokal zu zählen und bindet den echten Fingerprint; `Engine::collection` ist `async` und fällt auf den Katalog zurück; neu `Engine::collections`. `Engine::open` lädt Manifeste und ACL-Bitmaps aus dem KV-Bestand (`EngineApplier::reload_manifests`), schließt damit den „Engine-Schritt 2“ aus WPS-03 bis auf `tainted` (`EN-03`). Tests `tests/catalog.rs`.
- 2026-12-10 (Store WPS-10, `SB-24`): `EngineApplier` übernimmt `CompactCutover`-Frames. Trägt ein Batch Manifeste einer neueren Generation, baut `rekey_cutover_views` die Sicht `g + 1` aus der alten: Abbildung alter → neuer Slot positionsgleich aus altem und neuem Manifest (kein neues WAL-Format), Vektoren, Text-Tail und Taint werden übertragen, Sichtbarkeit ab dem Cutover. Ohne das hätte der erste `PutManifest` der neuen Generation die Sicht leer ersetzt. Tests `apply::freeze_delta_tests::cutover_frame_rekeys_view` und `apply::cutover_tests` (echter Store, live und nach WAL-Replay). Offen: `Engine::compact` als öffentlicher Einstieg und Auslöser nach `D-95` (`engine.rs` hat derzeit fremde, nicht committete Änderungen der Fassade `FA-01`).
- 2026-12-11 (Partner `cli`/`mcp`, `FA-01`/`FA-02`): Gewünscht von `cli` und `mcp`: Lesezugriff auf den gebundenen Fingerprint und die Dimension, z. B. `CollectionHandle::bound_fingerprint()`. Ohne ihn fehlt der Start-Abgleich (`ModelMismatch` vor dem ersten Schreiben). Heute bindet nur `create_collection` neu und weist dabei ab. `Engine::collection` öffnet ungeprüft. Vorbefund außerhalb von `FA-01`: `cargo clippy -p contextra-engine --all-targets -- -D warnings` meldet 16 Fehler (`apply/views.rs:90` `retired_ratio` ungenutzt, `apply/mod.rs:398-407` verbotenes `.ok()`, Casts in `packer/mod.rs:113/230/241/251` und `search/signals.rs:82`). Dadurch ist `cargo clippy --workspace` rot.
- 2026-12-11 (Schritt 8, P1.4/P1.5): Klassen C und T portiert. `tests/commit_crash.rs` (Nachfolger von `commit_crash_consistency`, `engine_commit_crash_points`, `engine_recovery_crash_windows`, `v0_red_hypotheses`): Crash-Matrix über jeden I/O-Punkt mit `DropUnsynced`, `TornTail512` und `PartialNamespace`, insert und upsert ganz oder gar nicht, `one_fsync_per_document`. `tests/commit_semantics.rs` (Nachfolger von `snapshot_isolation_fcw`, `invariant_isolation`, `tx_fault_injection`, `tx_recovery_and_erasure`, `multi_index_transaction`): ST-36, Snapshot-Leser, `T-OUT` bei WAL-fsync-EIO, erase über Neustart, I-5. Zwei Fehler gefunden und behoben: (1) `prepare_write`/`prepare_delete` stellten die Retires vor das Manifest; ein verlorenes FCW-Rennen endete deshalb als `InvalidInput` statt `Conflict`. Jetzt steht das Manifest vorn. (2) `get` las das Manifest aus der Sicht statt am Snapshot; während eines `upsert` meldete es kurz `NotFound`. Offen: `explain` hat dieselbe Schwäche (synchron, liest aus der Sicht). Ratsche `ENGINE_TEST_PORTIERUNG` von 39 auf 30 gesenkt, Altdateien entfernt.
- 2026-12-11 (Schritt 1, zweiter Teil, `EN-1`): `erase(target, AwaitLevel)` meldet die Stufen aus SPEC §5.5 (`EraseStage::{Retired, Gated, Purging, Purged}`, `Compacted` entfällt). Es gibt keine Stufe ohne Dauerhaftigkeit. `Retire` (bei Dokumenten mit `DeleteManifest`) wird als ein Commit geschrieben und ist vor jeder Meldung dauerhaft. Bei `Purged` folgt der Auftrag an `LsmStorage::erasure_kernel` (`accept → publish_gate → purge_store → Scanner → seal → complete`, `erasure/kernel.rs`). Die Auftrags-ID ist deterministisch aus Mandant und `CommitSeq` des Retire. `Slots` sind bis `gated` möglich. `Slots` mit `Purged` liefert `CapabilityUnsupported`, weil der Port kein Slot-Ziel kennt. Tests `tests/erase.rs` (Neustart, abgewiesener Slot sperrt nichts, Canary nach `Purged` in keiner Datei, `Accepted` = `retired`). Partner `mcp` (`tools_erase.rs`) bildet `await` jetzt auf `AwaitLevel` ab, `purged` ist freigeschaltet. Offen: Purge nach vorherigem `delete` (das Manifest fehlt dann, die Slots sind nicht mehr auflösbar), Drossel bzw. Hintergrund-Worker für `purging`, `erase_status`.
- 2026-12-11 (Aufräumen, Workspace-Gates): `retired_ratio` entfernt (tot; der Auslöser `D-95` kommt mit Schritt 12 neu). `D-94`: `QueryScope::build` nutzt `SnapshotGuard::commit_seq()` (neu im Store, Dekoder in `vis_table`), `erase` `CommitSeq::ZERO` statt `from_wire`. Clippy-Allows auf Dateiebene in `v3e_red`, `catalog`, `en_regressions`, `commit_semantics` (Testcode). `cargo clippy --workspace --all-targets -D warnings` und Zero-Panic-Lauf grün.
- 2026-12-12 (Schritt 14, Teil 1, `P8.4`): Vektorsignal über `contextra_vector::VectorWriter`/`VectorReader` statt linearem Scan über `vec_tail`. `CollectionViewState.vectors` (`VectorState`) hält Flat-Tail und HNSW; der Applier schreibt nur in den Tail (`tail_limit = usize::MAX`, kein `TailFull`, Rückstau regelt `due()`), `Retire` geht an `VectorWriter::retire`. Ab 20 000 Vektoren und ungedecktem Tail ≥ max(8 192, covered/2) baut `maybe_spawn_hnsw_build` einen `BuildJob` auf dem Blocking-Pool (höchstens einer je Sicht); Fehler → `tracing::error!`, der Flat-Pfad bleibt exakt. Leser werden lazy veröffentlicht (`publish` beim ersten Suchen nach einem Schreiben), damit nicht jeder Commit eine Seite kopiert. Cutover (`rekey_view`), `freeze` und `restore` laufen über `VectorWriter::raw_vector`/`slots` (neu in `vector`). Kante `engine → vector` stand in `capabilities.toml` bereits (Rückfrage beantwortet 12.12.). Tests: `hnsw_catches_up_without_blocking_commit` (I-19), `hnsw_union_flat_matches_exact_scan` (Recall@10 ≥ 0,9). Offen: Text-Anschluss (`F2.4`), `restore_serves_flat_until_hnsw_ready` (I-20), Messung Insert-p99 ≤ 1,5×. Bekannte Grenze: `BuildJob` baut den Graphen jedes Mal komplett neu; bei 100k Vektoren dauert das Minuten (Hintergrund, blockiert keinen Commit).
- 2026-12-12 (Schritt 14, Messung): Der Applier läuft auf dem Store-Thread ohne Tokio-Laufzeit, `maybe_spawn_hnsw_build` im Applier lief deshalb nie; der Aufbau wird jetzt zusätzlich von `run_vector_signal` angestoßen. Neu `CollectionHandle::vector_index_idle()` (kein Aufbau läuft oder ist fällig); `scale-100k` wartet darauf, bevor es misst, und meldet `settle_secs`, `settled`, `recall_at_10` (exakter Kosinus-Scan, 20 Anfragen). `ef_search = max(4·candidate_k, 200)`. Messung 30 000 × 128 (gleichverteilt, Release): Insert 18–23k docs/s; Suche p50 2,3 ms, Recall@10 0,755 (ef 50: 0,395). Auf unstrukturierten Zufallsvektoren schlägt HNSW den Flat-Scan bei 30k nicht; die Aussage zu den Bench-Zielen (Schritt 14) bleibt offen, bis ≥ 100k und ein Korpus mit Struktur gemessen sind.
- 2026-12-12 (Schritt 14, Korrektur): Der Aufruf von `maybe_spawn_hnsw_build` in `search/signals.rs::run_vector_signal` lief unter `rayon::join` ohne Tokio-Handle und kehrte still zurück; der Aufbau wurde nie angestoßen. Der Aufruf steht jetzt in `CollectionHandle::search` in der `spawn_blocking`-Closure nach `check_not_expired`. Test `collection::tests::suche_stoesst_hnsw_aufbau_an` (vorher rot: `vector_index_idle` blieb 10 s `false`); `VectorState::with_thresholds` ist dafür `pub(crate)`. Die vorige Zeile („stößt `run_vector_signal` an“) gilt damit nicht mehr.
- 2026-12-12 (Schritt 14, Teil 2, Text): `CollectionViewState.text_tail` ist ein `TextTail` (Tokens je Slot für Freeze/Cutover, Postings `term -> (slot, tf)`, dichte Längen je Slot). `run_text_signal` iteriert nur die Postings der Query-Terme; Dokumentzahl und mittlere Länge bleiben strikt über `scope.allowed` (I-ENG-8). Tests `apply::views::text_tail_tests`, Engine-Suite grün. Vektor: `ef_search` mindestens 800 (`contextra_vector::recommended_ef`), Recall@10 30k×128 von 0,755 auf 1,0 (`evidence/2026-12-12-hnsw-recall/`). Messung `scale-100k` 30 000 × 128 (Release, Laptop): Hybrid p50 28,4 → 9,4 ms, p99 32 → 10,8 ms; Vektorsuche p50 schwankt 2–29 ms zwischen Läufen (HNSW-Aufbau noch im Hintergrund). Offen: Text-Postings leben nur im RAM (Wiederaufbau aus Frames beim Öffnen), kein Segmentformat; 100k-Messung gegen das Gate p50 ≤ 2 ms steht aus.
- 2026-12-13: Abschnitt „Vorrang: Rev. 14“ in §10 ergänzt (`docs/PRODUKTSPEZIFIKATION.md`); nur Planänderung, kein Code.
- 2026-12-13: `PS-F08` `HydratedHit` trägt `source` (Manifest) und `page` (Chunk-Metadatum `page`), `recall` reicht beides durch (`ps_kernfehler::f08`). `PS-F10` `search::supersede`, `ScopeOpts::include_superseded` und `supersedes_semantics.rs` entfernt (`D-165`), Ratsche 30 → 29; Schritt 7a entfällt.

- 2026-12-14 (Partnerstand `contextra-vector`, Entscheidungen `E-1`/`E-3`/`E-4`/`E-7`): `VectorReader::search_into` mit `SearchScratch` (0 Allokationen im Steady State) sowie `EfCertificate`, `recommended_ef_with_cert(k, Option<EfCertificate>)` und `VectorWriter::calibrate_ef` (Ziel-Recall `0.98`) verfügbar; `recommended_ef(k)` bleibt kompatibel (`None`). Für `erase`/`compact` stehen `VectorWriter::compact_into(old_to_new, keep)` und `VectorScanner` (`scan_writer`/`scan_file`/`scan_bytes`) bereit; für den verschmolzenen Flush `VectorWriter::freeze(skip) -> FrozenVectors` und `VectorWriter::from_frozen`. Interne HNSW-/Persistenz-APIs sind auf `pub(crate)` reduziert (`pub fn` ≤ 120).
- 2026-12-14 (`SPEC-HO A4`, Teil 1 / Partnerstand `ports` 17 & `store` 16): `prepare_write`, `prepare_delete` (`commit/prepare.rs`) und `manifest_ops_for_erase` (`collection/mod.rs`) übergeben `self.current_gen()` an `StagedOp::Retire { gen, .. }`. Offen in Schritt 29 bleibt die `SlotRef`-Umstellung an `EraseTarget::Slots` und `ExplainResponse.visible_slots`.
