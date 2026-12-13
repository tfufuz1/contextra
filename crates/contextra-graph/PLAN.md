<!-- PLAN.md, Rang 4 nach docs/SPEC.md §2 (D-106). Normtext steht in der SPEC; diese Datei beschreibt nur die Umsetzung. -->
# PLAN `contextra-graph`

## 1. Kopf

| Feld | Wert |
| --- | --- |
| Crate | `contextra-graph` (`crates/contextra-graph`) |
| Ring/Klasse | 0 / A |
| Disposition | behalten, optional, Default aus (`D-134`) |
| Stand | 11.12.2026, `HEAD f8b5c2f` (Revision 2, ersetzt die Fassung vom 10.12.2026) |
| Messbasis | `cargo test -p contextra-graph --locked`: 136 bestanden, 0 rot. Zero-Panic-Clippy (`-F`) auf lib: grün. Rust **1.97.0** (gepinnte 1.89.0 nicht ladbar). `clippy -D warnings` mit 1.97.0 bricht an neuen Lints in `contextra-types` ab und ist für dieses Crate **nicht bewertet** |
| Reifegrad | H1 (Rückbau, Kodierer, synchroner Port, Sichtbarkeit) fertig; Persistenz und Löschung korrekt (`G5a`…`G5c`); PPR ohne Kopie, Lesepfad ohne `writer` (`G6a`); Einfügen linear (`G6`); offen Einzel-`apply` (`GX-4`) |
| Entscheidungen | D-33, D-34, D-45, D-58, D-64, D-72, D-73, D-134, D-150 |
| Befunde | `GX-4`, `GX-11`…`GX-19`, `AU-N06`, `AU-N07` |
| SPEC | §3.1, §4, §6.9, §8.7, §11 |

## 2. Zweck und Abgrenzung

Optionales Graph-Signal: CSR-Index (Compressed Sparse Row, kompakte Nachbarschaftslisten), Breitensuche, Personalized PageRank (PPR), Löschschicht. Vor 1.0 nicht im Release-Baum (`D-134`). Rückkehr nur als abgeleitete, `CommitSeq`-treue Sicht über den Commit-Pfad (SPEC §6.9) und nur mit Eval-Gewinn ≥ +0,02 nDCG@10 auf dem Multi-Hop-Teilset.

**Nicht Aufgabe:** Commit, Rollback, Versionsprotokoll (Store), bitemporale Traversierung (`D-124`), Community-Erkennung, Perkolation, PathRAG, Hyperkanten.

## 3. Ist-Stand

Status: **E** · C `G0`…`G5b` · T `G0`…`G5b` · M –. Übergabe: `crates/contextra-graph/HANDOFF.md`.

Beleg: **[P]** mit temporärer Probe ausgeführt (nicht eingecheckt) · **[C]** am Code gelesen.

| ID | Sev | Befund | Beleg |
| --- | --- | --- | --- |
| `GX-11` | erledigt (`G5c`), P1 | **RAM wird vor dem Commit veröffentlicht.** `apply_persisted` puffert in `tx` und ruft danach sofort `apply`. Verwirft der Aufrufer `tx`, behält der Graph die Änderung bis zum Neustart. | [P] 2 Kanten im RAM vor `commit`; `csr/graph_persist.rs` |
| `GX-12` | erledigt (`G5b`), P1 | **Persistenz verliert parallele Kanten und Herkunft.** Schlüssel ist nur `__graph:edge:{from}:{to}`, der RAM hält aber mehrere Kanten je Paar. Zwei Dokumente 10 und 11 mit derselben Kante: nach Neuladen 1 Kante, Dokument 10 verschwunden. Folge: andere Sichtbarkeit (`D-150`) nach Neustart, und das Löschen von Dokument 11 entfernt auch die Aussage von Dokument 10. | [P] |
| `GX-13` | erledigt (`G5c`), P1 | **Löschung wirkt nur im RAM.** `GraphErasure::purge_sync` fasst keine `__graph:*`-Schlüssel an; `load_from_storage` bringt die gelöschten Kanten zurück. `GraphScanner` durchsucht nur den RAM und kann das nicht bemerken. | [C] `erasure.rs` |
| `GX-14` | erledigt (`G5c`), P2 | **Stufe `gated` ist wirkungslos.** `on_gate` merkt sich Dokumente, aber kein Lesepfad fragt danach (`is_doc_gated` ist `cfg(test)`). Zwischen Gate und Purge liefert `AllSources` die Kanten. | [C] |
| `GX-15` | erledigt (`G5a`), P2 | **Traversierung nicht deterministisch.** Sortierung nur nach Score (`partial_cmp`), Eingabe aus `ahash`-Map. 20 Aufrufe bei Gleichstand: 20 Reihenfolgen. Verletzt `I-GRA-2` und R-3. | [P] `csr/graph_index/traversal.rs` |
| `GX-16` | P2 | erledigt (`G6a`). **PPR kopiert je Anfrage den ganzen Graphen.** `compute_ppr_at` baut ein neues `GraphInner` aus allen sichtbaren Kanten und kompaktiert es, auch unter `AllSources`. Widerspricht `I-GRA-6`. | [C] `ppr/snapshot.rs` |
| `GX-17` | P2 | erledigt (`G6a`). **Lesepfad schreibt.** `personalized_page_rank_at` ruft `compact_within_budget`, nimmt also den Schreiber-Lock. Leser warten auf Schreiber (gegen §5.2). Der Aufruf ist nutzlos, weil `GX-16` ohnehin neu kompaktiert. | [C] |
| `GX-18` | erledigt (`G5a`), P3 | Ungeprüfte Multiplikationen `estimated_bytes * 2`, `max_mb * 1024 * 1024` (Konfigurationswert; mit `overflow-checks` Panic, R-1/R-9). | [C] `csr/graph_read/mod.rs` |
| `GX-19` | erledigt (`G5a`), P3 | `EntityId(0)` ist stiller Platzhalter: eine Entität mit ID 0 wird angenommen und ist danach unsichtbar. | [C] `csr/inner/mod.rs` |
| `GX-4` | P3 | teilweise erledigt (`G6`). Gemessen: Superlinear waren die Vollkopie von `doc_to_edges` je Kante (mit Quelle 1 530 → 5 244 µs/Kante bei 60k → 300k) und die Kompaktierung alle 1 000 Kanten (`AU-N06`). Behoben durch `CowDocEdges`, `CowPendingEdges` über `CowVec` und die Schwelle `max(4_096, E/8)`; jetzt linear. Offen: Ein `apply` je Kante kostet wegen Snapshot-Veröffentlichung (Pfadkopien, Klon der Wurzeln) 8–20 µs; erst gebündelt (≥ 1 000 Kanten je `apply`) ≈ 1–3 µs. | [C] `csr/inner/cow.rs` |

Alle `GX-11`…`GX-19` sind neu und werden im ersten Schritt ihres Pakets in `docs/fehlerinventar.md` eingetragen. Schweregrade sind relativ zum Feature: Es ist abgeschaltet und ohne Aufrufer, deshalb kein P0.

## 4. Abhängigkeiten

| Richtung | Crate | Stand HEAD | Ziel |
| --- | --- | --- | --- |
| nutzt | `contextra-ports` | `GraphIndex` synchron, `SourceScope`, Erasure-/Scanner-Ports, `StorageEngine` | `StorageEngine` entfällt (`G7`) |
| nutzt | `contextra-types` | IDs, `Edge`, `PprConfig`, Fehler | `Edge` ohne `tx_valid_*` |
| nutzt | `ahash`, `parking_lot`, `tracing`, `blake3`, `thiserror`, `bytes`, `serde`, `serde_json` | | `serde_json` entfällt (Wurzel `RP-1`, per Lint bestätigen) |
| wird genutzt von | `contextra-engine` | optionale Kante, `src` ohne Treffer; acht Testdateien importieren `CsrGraph` | Anbindung erst `G7` |

`capabilities.toml` (`ports`, `types`) bleibt unverändert.

## 5. Zielarchitektur

### 5.1 Nebenläufigkeit (umgesetzt, bleibt)

Ein Schreiber, viele Leser, Veröffentlichung durch Zeigertausch: `writer: Mutex<Arc<GraphInner>>` → `published: RwLock<Arc<GraphInner>>`. Beide sind Blatt-Locks. Sichtbar wird nur durch explizites `publish()`. Neu verbindlich: **Kein Lesepfad nimmt `writer`** (`GX-17`).

### 5.2 Anwenden erst nach Commit (`GX-11`)

Der Graph ist eine abgeleitete Sicht. Kodieren und Anwenden werden getrennt, damit die Reihenfolge nicht mehr falsch aufrufbar ist:

```rust
impl GraphBatch {
    /// Prüft den Batch und liefert die Schreiboperationen. Ändert den Graphen nicht.
    pub fn encode(&self, view: &CsrGraph) -> Result<Vec<GraphKvOp>>;
}
pub enum GraphKvOp { Put { key: Vec<u8>, value: Vec<u8> }, Delete { key: Vec<u8> } }
// Aufrufer (ab G7 der CommitApplier): encode → Commit dauerhaft → graph.apply(batch)
```

`apply_persisted`, das Feld `storage`, `with_storage` und `with_config_and_storage` entfallen. Damit verschwinden auch alle `TxId`-Verweise aus der Schreibseite. Begründung: Ein Trait-Aufruf `put`/`commit` ist der Altpfad (`D-118`); neuen Code darauf zu bauen wäre doppelte Arbeit.

### 5.3 Kantenidentität (`GX-12`)

Eine Kante ist eindeutig durch `(from, to, source: Option<DocId>)`. Zwei Dokumente dürfen dieselbe Beziehung behaupten; beide Aussagen werden getrennt gespeichert, sichtbar und gelöscht. Dieselbe Quelle ersetzt ihre eigene Kante (kein unbegrenztes Duplizieren bei erneutem Ingest). Schlüssel: `__graph:edge:{from}:{to}:{source|-}`.

### 5.4 PPR ohne Kopie (`GX-16`)

Forward-Push und Dense lesen über eine Sicht statt über ein kopiertes `GraphInner`:

```rust
struct ScopedView<'a> { inner: &'a GraphInner, scope: &'a dyn SourceScope }
impl ScopedView<'_> {
    fn for_each_edge(&self, node: usize, f: impl FnMut(usize /*Ziel*/, f32 /*Gewicht*/));
    fn out_weight_sum(&self, node: usize) -> f32; // je Anfrage lazy, in PprContext gepuffert
}
```

Die Ausgangsgewichtssumme muss unter dem Scope berechnet werden, sonst fließt Gewicht unsichtbarer Kanten in die Normierung (Informationsleck über Scores, vgl. `D-100`).

### 5.5 Sichtbarkeit und Gate

Allein `SourceScope` entscheidet (`D-150`). `gated` wird vom Aufrufer durchgesetzt (die Engine nimmt gesperrte Dokumente aus `QueryScope.allowed`). Das tote Gate-Feld im Graphen wird entfernt statt ein zweiter Filter gebaut (`GX-14`); `on_gate` liefert `Ok` und dokumentiert die Zuständigkeit. Test beim Wiedereinstieg: `gated_doc_edges_invisible_in_graph_signal`.

## 6. Datenformate und Persistenz

| Rahmen | Inhalt |
| --- | --- |
| `CGE3` (Entität) | Magic 4 B, Version 1 B, `EntityId` u64 LE, Name und Typ mit u32-Länge |
| `CGP3` (Kantenpayload) | Magic, Version, Gewicht f32 LE (endlich, ≥ 0), `DocId` (16 B), Geschäftszeit mit Tag-Byte |

Die Schlüsseländerung aus §5.3 ändert das Layout auf der Platte. Da das Feature in keinem Release enthalten ist, gibt es keine Bestandsdaten und keine Migration (`D-92`). RG-1 ist am 11.12.2026 freigegeben und umgesetzt (`G5b`). Quelle `DocId(0)` ist reserviert (CSR-Platzhalter für „ohne Quelle“) und wird abgewiesen; die Quelle im Schlüssel muss zum Payload passen, sonst `SegmentCorrupt`. Ein alter Schlüssel mit zwei Segmenten wird als `SegmentCorrupt` gemeldet, nicht still gelesen. Die Altmarker `graph:entity:deleted:` samt Lesepfad entfallen im selben Schritt.

## 7. Fehlerverhalten

| Fall | Verhalten | Test |
| --- | --- | --- |
| Gewicht NaN, ∞, < 0 | `InvalidInput`, Batch ändert nichts | vorhanden |
| Entität mit ID 0 | `InvalidInput` | `reserved_entity_id_is_rejected` |
| unbekannter Anker | leeres Ergebnis | vorhanden |
| `max_hops` > 100 | `InvalidInput`; ab 4 wird auf 3 gekappt und gewarnt | vorhanden |
| Commit des Aufrufers scheitert | Graph unverändert | `apply_after_commit_only` |
| defekter Datensatz / Schlüssel | gezählt, `SegmentCorrupt` | vorhanden |
| Altformat | `UnsupportedStoreVersion` | vorhanden |
| Speicherbudget für Kompaktierung erschöpft | Kompaktierung vertagt, Abfragen laufen weiter | `budget_defer_keeps_serving` |

## 8. Invarianten und Garantiegrenzen

| ID | Invariante | Status |
| --- | --- | --- |
| `I-GRA-1` | Release-`contextra-cli` enthält den Graph nicht | Gate grün |
| `I-GRA-2` | Ordnung total: Score absteigend, `EntityId` aufsteigend, für Traversierung **und** PPR | grün (`G5a`) |
| `I-GRA-3` | Veröffentlicht werden nur vollständige Batches | grün |
| `I-GRA-4` | `GraphIndex` ohne I/O und ohne `async` | Gate grün |
| `I-GRA-5` | Sichtbarkeit nie über `TxId` | Gate grün |
| `I-GRA-6` | PPR alloziert nicht proportional zur Kantenzahl | grün (`G6a`, `ppr_alloc` mit Scope-Fall) |
| `I-GRA-7` | Locks sind Blatt-Locks, Leser nehmen nie `writer` | grün (`G6a`, `ppr_does_not_take_writer_lock`) |
| `I-GRA-8` (neu) | `load(persist(batches))` ist kantengleich mit dem RAM-Stand | grün (`G5b`, Proptest `reload_matches_ram`) |
| `I-GRA-9` (neu) | Nach `purge` + Commit der Löschoperationen liefert ein Neuladen keine Kante des Dokuments | grün (`purge_then_reload_has_no_edges`) |

Garantiegrenze: Der Graph löscht nur seine eigene Sicht und liefert die Löschschlüssel. Physisch aus Dateien entfernt allein der Store (`erase`). Entitätsnamen können personenbezogen sein; eine Entität ohne verbleibende Kante wird mit der Löschung entfernt (heute nicht, Teil von Schritt 3).

## 9. Öffentliche API

`CsrGraph::{new, with_config, apply, add_entity, add_edge, remove_edge, remove_entity, compact, traverse, traverse_scoped}`, `GraphBatch` (inkl. `encode`), `impl GraphIndex`, `CsrGraphConfig`, `PprContext`, `GraphErasure`, `GraphScanner`, `GraphError`, `codec`.

Wird `pub(crate)`: `inner_read`, `GraphInner`, `get_source_doc_id`, `insert_edge_direct*`, `load_edge_direct`, `compact_within_budget`, die Speicherschätzer. Sperrklinke `pub fn` ≤ 60 bleibt und sinkt mit jedem Schritt.

## 10. Umsetzungsschritte

### Vorrang: Rev. 14 (Produktspezifikation, 13.12.2026)

Diese Schritte gehen den übrigen Schritten in §10 vor (`D-168`, SPEC §11). Test zuerst. Offen ist, was nicht als erledigt markiert ist.

- **Phase 0.** `D-165`: nicht im Standardbuild, nicht beworben, Reifegrad deferred. Die offenen Schritte ruhen. **Erledigt 13.12.2026.**

Erledigt sind `G-1`…`G5`, `G5a`, `G5b`, `G5c`, `G6a` und `G6` (Nachweis in §15, Übersicht in `HANDOFF.md`). Der Rest von `GX-4` (Einzel-`apply`) ist in §3 geführt und wird über das Batching in `G7` angegangen. Je Schritt: Test zuerst (rot aus dem genannten Grund), direkt auf `main`.

| Nr. | WP | Schritt | Test zuerst | Fertig, wenn | Größe |
| --- | --- | --- | --- | --- | --- |
| 1 | `G7` | Wiedereinstieg: Anteil am `CommitApplier` (Commits als ein `GraphBatch`), `QueryScope.allowed` → `AllowedSources`, Segment unter `store_format` | Eval Multi-Hop | ≥ +0,02 nDCG@10; Rückfrage Plattenformat; `binary_edge_insert` je Commit ≤ 1,5 µs/Kante (`D-45`) | L |
| 2 | `RP-7` | `codec.rs`: eigenen `Reader` (Zeile ~143, `take`/`array`/`string`/`opt_i64`) auf `contextra_types::ByteReader` umstellen; `Reader::open` (Magic + Version) und `finish` bleiben | Golden-Fixtures `CGE3`/`CGP3` aus dem **alten** Code (bestehende aus `G3` zuerst prüfen), Proptest „kein Panic“ bleibt | Bytes identisch (I-21); `CodecFault::Truncated` → `CodecError::Corrupt`, `InvalidUtf8` → `Corrupt`; `i64`/`f32`/`u128` über `u64_le().cast_signed()`, `f32::from_bits(u32_le)`, zwei `u64_le` | S | nach `types` 7 ✔ |

**Rückfrage RG-1 (freigegeben 11.12.2026):** Schlüssel `__graph:edge:{from}:{to}:{source}` und Kantenidentität nach §5.3. Empfehlung: ja. Ohne sie ist `GX-12` nicht lösbar, nur durch Verbot paralleler Quellen, was Herkunft verliert.

## 11. Teststrategie

- Bestand behalten (`ppr_*`, CSR-Proptests, Kodierer-, Persistenz- und Erasure-Tests).
- Neu: Roundtrip-Proptest `I-GRA-8` über zufällige Batchfolgen **mit** Neuladen (genau das fehlte, deshalb blieb `GX-12` unentdeckt); Löschen-dann-Neuladen; Ordnungs-Property; Stresstest Schreiber + PPR-Leser (`heavy`, 30 Läufe).
- Die `test_doubles::InMemoryStorageEngine` ist eine Schlüssel-Map; `rollback` ist wirkungslos. Seit `G5c` schreibt der Graph nicht mehr selbst, die Attrappe dient nur Laden und der Testhilfe `commit_batch`. Rollback-Semantik wird nicht an Attrappen getestet.
- Kein Loom: keine eigene Atomics-Logik.

## 12. Gates und Messungen

| Gate | Befehl / Schwelle | Status |
| --- | --- | --- |
| Tests | `cargo test -p contextra-graph --locked` | 152/152 |
| Zero-Panic | Clippy `-F` aus `CLAUDE.md`, lib | grün (1.97.0) |
| Entfernung und Port | `tests/arch/tests/graph_entfernung.rs` | Teil des Arch-Laufs |
| Release-Baum | `cargo tree -p contextra-cli -e normal` ohne `contextra-graph` | CI-Job `graph-feature-matrix`, lokal nicht geprüft |
| Oberfläche | `pub fn` ≤ 60 | Sperrklinke |
| Leistung | `binary_edge_insert` ≤ 1,5 µs/Kante | nicht erreicht: einzeln 8–20 µs, Batch 1 000 ≈ 3 µs, ein Batch ≈ 1 µs (20k/60k, gehaltener Leser, Rechner unter Last); linear 60k → 300k (`G6`) |

Nicht ausgeführt in dieser Revision: Fuzz, Benches, `cargo deny`, Engine mit `--features graph`.

## 13. Risiken und Rückfall

| Risiko | Wirkung | Gegenmaßnahme |
| --- | --- | --- |
| Arbeit an einem abgeschalteten Feature | Zeit fehlt beim 1.0-Pfad | `G7` erst nach den P0/P1-Paketen der Wurzel; bis dahin Feature nicht einschalten |
| PPR über Sicht verändert Scores | andere Rangfolge | abgesichert durch Golden `scoped_view_matches_copy_golden` (`G6a`) |
| Schlüsselwechsel | unlesbare Testbestände | keine Releases mit Feature; `SegmentCorrupt` statt stillem Lesen |
| `G7` verfehlt den Eval-Gewinn | Crate ohne Nutzen | dann entfernen; Entscheidung per Register |

Rückfall: jeder Schritt einzeln per `git revert`.

## 14. Offene Abhängigkeiten zu anderen Crates

| Partner | Abhängigkeit | Gegenstück |
| --- | --- | --- |
| `contextra-ports` | `GraphIndex`/`SourceScope` stabil; `CommitApplier`-Wiedereinstieg (`G7`) | `crates/contextra-ports/PLAN.md` §14 |
| `contextra-types` | `Edge.tx_valid_from/to` entfernen (types `F1.3`); Codec für Schritt 2 (types Schritt 7 ✔) | `crates/contextra-types/PLAN.md` §14 |
| `contextra-testkit` | `in_memory_graph` ohne Tx-Staging; `CsrGraph` gegen `run_graph_index_suite` (inkl. Ordnungsfall aus `G5a`) | `crates/contextra-testkit/PLAN.md` §14 |
| `contextra-arch-tests` | Gates `graph_entfernung`; Verbot `StorageEngine` im Graph außer beim Laden (seit `G5c`) | `tests/arch/PLAN.md` §14 |

Engine (ohne eigene Zeile, solange der Engine-Plan den Graph nicht führt): `QueryScope.allowed` → `AllowedSources`, Gate-Durchsetzung nach §5.5, Anbindung `G7`; die Engine-Tests mit `CsrGraph` gehören zur Triage der Wurzel (`P0.2`, Klasse G).

## 15. Änderungsprotokoll

| Datum | HEAD | Änderung | Entscheidung |
| --- | --- | --- | --- |
| 11.12.2026 | `defde5250` | §10 auf den offenen Schritt `G7` gekürzt (erledigte Schritte nur noch in §15); `HANDOFF.md` neu für den Stand nach `G6` | – |
| 11.12.2026 | `HEAD` | `G6`: `doc_to_edges` als `CowDocEdges` (Shard-COW, Menge je Dokument hinter `Arc`), `CowPendingEdges` dicht über `CowVec` (klont je Einfügung nur 64 Listenzeiger + 1 Liste), Kompaktierungsschwelle `max(rebuild_threshold, E/8)`, Default 4 096 (`AU-N06`). Bench `binary_edge_insert` mit Default-Schwelle, gehaltenem Leser und Variante `batch1000`; reservierte `EntityId 0` aus dem Bench entfernt. Messung siehe §3 `GX-4`; `D-45` für Einzel-`apply` nicht erreicht | D-45, D-134 |
| 11.12.2026 | `HEAD` | `G6a`: PPR liest über `ppr::ScopedView` (CSR + Pending, Filter nach Scope, gelöschten Zielen, Platzhaltern, Gewicht ≤ 0); Ausgangsgewichtssumme unter dem Scope, vorberechnete Summen nur ohne Scope, Löschungen und Pending. `ppr/snapshot.rs` (Kopie je Anfrage) entfernt (`GX-16`). Kein `compact` mehr in `personalized_page_rank*` und `pagerank` (`GX-17`); `compact_within_budget` bleibt Wartungsaufruf. Drei Kopien der Kantenschleife in Dense/Forward-Push zu `for_each_edge` zusammengelegt. Tests: `ppr_does_not_take_writer_lock` (Rot-Probe mit `compact`: Timeout), Golden `scoped_view_matches_copy_golden` gegen den alten Kopierpfad (4 Scopes × 2 Verfahren × 3 Seeds, Toleranz 1e-5), `pagerank_reads_pending_without_compact`, `ppr_alloc` um Scope-Fall (≤ 20 Allokationen) erweitert; Rot-Probe dafür nicht ausgeführt (Altpfad kopierte je Knoten). 152 Tests grün | D-150, D-100 |
| 11.12.2026 | `HEAD` | `G5c`: `GraphBatch::encode(&view) -> Vec<GraphKvOp>` prüft und kodiert ohne Seiteneffekt; Aufrufer: `encode` → Commit → `apply` (`GX-11`). Entfernt: `apply_persisted`, Feld `storage`, `with_storage`, `with_config_and_storage`; `StorageEngine` nur noch in `load_from_storage`. `GraphErasure::erase_ops` liefert Löschschlüssel der Kanten und der dadurch kantenlosen Entitäten, `purge` vergisst diese Entitäten auch im RAM (`GX-13`, §8). Gate-Zustand entfernt, `on_gate` liefert `Ok` (`GX-14`). Abweichung: `GraphScanner` prüft weiter nur den RAM; die Plattenschlüssel prüft der Store-Scanner, sonst bräuchte der Graph wieder einen Speicherport. Tests zuerst rot: `purge_then_reload_has_no_edges` (`I-GRA-9`), `apply_after_commit_only`; dazu `encode_rejects_invalid_batch`, `encode_remove_entity_deletes_all_identities`. Testhilfe `InMemoryStorageEngine::commit_batch`. 149 Tests grün | D-150, D-118 |
| 11.12.2026 | `HEAD` | `G5b` (RG-1 freigegeben): Kantenidentität `(from, to, source)`; gleiche Quelle ersetzt ihre Kante (ein Umbaulauf je Batch, `keep_newest_per_identity`); Schlüssel `__graph:edge:{from}:{to}:{source\|-}` mit strengem Parser (vorher hashte `EntityId::from(&str)` ungültige Segmente still), Quelle Schlüssel ≠ Payload → `SegmentCorrupt`; `RemoveEdge`/`RemoveEntity` löschen jede Identität; Quelle `DocId(0)` abgewiesen; Altmarker `graph:entity:deleted:` samt Lesepfad entfernt; Einzelhelfer `persist_*` in `apply_persisted` aufgegangen, ihr Test ohne Zusicherung gelöscht. Tests zuerst rot: `reload_keeps_parallel_edges_by_source`, `same_source_replaces_own_edge`, `reserved_source_doc_id_is_rejected`, `legacy_two_segment_key_is_corrupt`, `key_source_must_match_payload`, Proptest `reload_matches_ram` (`I-GRA-8`). 145 Tests grün | D-150 |
| 11.12.2026 | `HEAD` | `G5a`: totale Ordnung `total_cmp` + `EntityId` in Traversierung, Forward-Push und Dense-PPR (`GX-15`, Test `traverse_ties_are_stable` rot vorher: Gleichstände ungeordnet); Budget sättigend (`GX-18`, `huge_budget_config_no_panic` rot vorher: Überlauf-Panic); `EntityId(0)` in `GraphBatch::validate` abgewiesen (`GX-19`, `reserved_entity_id_is_rejected`). `tests/source_doc_ids_populated.rs` nutzte ID 0 und beginnt jetzt bei 1. 140 Tests grün | D-150 |
| 11.12.2026 | `f8b5c2f` | Revision 2: Baseline gebaut (136 Tests); neue Befunde `GX-11`…`GX-19`, davon `GX-11`, `GX-12`, `GX-15` per Probe bestätigt; Schritte `G5a`…`G6a` vor `G6` eingeschoben; Rückfrage RG-1 | D-134, D-150 |
| 10.12.2026 | `HEAD` | `G5`: `D-150` eingetragen (R4). Port `SourceScope` (`AllSources`, `AllowedSources`) statt `seq_no`; Graph ohne Staging, Tombstones und Tx-Fenster (`GX-2`, `GX-3`); `EdgePayload` mit Business-Fenster und `source_doc_id`. Mutationen als `GraphBatch` + `apply` mit genau einem `publish`, Validierung vor jeder Änderung; Entfernen physisch über `retain_edges`; `apply_persisted` schreibt zusätzlich über `StorageEngine`. `GraphErasure::purge` entfernt Kanten physisch. Altmarker `graph:entity:deleted:` werden nur noch gelesen. Abweichung: Feld `storage` und `with_storage` bleiben bis `G7` (Persistenz-Adapter). Tests: Batch-Atomarität (Rot-Probe ohne Validierung), Scope in Traversierung und PPR, Referenzmodell-Proptest statt Tx-Fenster-Proptests; Tx-Isolationstests entfallen mit der Semantik. Arch-Gate `I-GRA-5` mit Selbsttest und Rot-Probe; Testkit-Fall `source_scope` mit Mutante | D-150 |
| 10.12.2026 | `cd649d81c` | Offene Punkte nach `G5` in §14.1 und §13; Übergabedokument `HANDOFF.md` | D-150 |
| 09.12.2026 | – | Erstfassung (Implementierungsspezifikation, ohne Toolchain) | D-134 |
| 10.12.2026 | `HEAD` | `G4`: `GraphIndex` synchron und nur lesend (`traverse_at`, `multi_traverse_at` mit Default, `personalized_page_rank_at`, `stats`); Löschzustand für PPR aus dem RAM statt per Speicherzugriff (Test `ppr_liest_loeschzustand_ohne_speicherzugriff` ersetzt den D-93-Test, der Lesefehler kann nicht mehr auftreten). Abweichung: Mutationen (`add_entity`, `add_edge`, `remove_*`) bleiben inhärent `async`, weil sie noch über `StorageEngine` persistieren (bis `G5`/`G7`); `commit`/`rollback` synchron. Graph ohne `tokio`, auch nicht als dev-dependency (`test_doubles::block_on`, globaler Test-Subscriber `test_log`); Arch-Ausnahme `graph → tokio` entfernt. Felder `CsrGraph` crate-intern, `arc_slice` ohne Nutzer gelöscht, `visibility`/`cow` crate-intern: `pub fn` 57, Sperrklinke 60. Aus `default-members` entfernt; CI-Job `graph-feature-matrix` (Engine mit/ohne `graph`, `I-GRA-1` per `cargo tree`, Rot-Probe mit Engine+`graph`). Testkit-Konformanz synchron mit Mutant-Selbsttest | D-134 |
| 10.12.2026 | `000d50a86` | `G-1`: auf 15 Pflichtabschnitte gebracht; Befunde am HEAD nachgeprüft (§3.2); Kompaktierung unter `writer` vereinfacht; Lieferform Commit auf `main`; Partner in §14 | D-106 |
| 10.12.2026 | `2a8ed41d6` | `G0`: lokale `clippy.toml` gelöscht, `await-holding-invalid-types` im Root; `std` `HashMap`/`HashSet` → `ahash`; D-93: Lesefehler des Lösch-Markers wird bis PPR gemeldet (Test `ppr_meldet_speicherfehler_beim_loeschmarker`); Arch-Gate `clippy_konfig` mit Selbsttest und Rot-Probe | D-93 |
| 10.12.2026 | `HEAD` | `G1`: Engine, Fassade, CLI, MCP ohne Graph-Symbole bestätigt; Arch-Gate `graph_entfernung` mit Selbsttest und Rot-Probe; Befunde `GX-9`, `GX-10`; R1–R3 vom Auftraggeber freigegeben | D-134 |
| 10.12.2026 | `HEAD` | `G3`: Kodierer `CGE3`/`CGP3` (Golden-Fixtures, Proptests), Altformat → `UnsupportedStoreVersion`, defekte Datensätze/Schlüssel gezählt → `SegmentCorrupt` (kein eigenes `FormatIncompatible`, keine neue Fehlervariante); `DocId` immer 16 Byte; Attribute und Tx-Felder nicht kodiert (entfallen mit `G5`). `ArcSwap` durch Writer-`Mutex` + `published`-`RwLock` mit explizitem `publish()` ersetzt (`I-GRA-3`, Rot-Probe), Stresstest 1 000 Batches in `heavy`, 30 Läufe grün. Arch-Gate ohne `bincode`/`arc-swap`; `bincode` bleibt transitiv über `contextra-types` (offen, Typ-Crate). `pub fn` 104 → ≤ 100 durch Rückbau `set_storage`, `persist_*` crate-intern; Fuzz-Ziel repariert | D-134 |
| 10.12.2026 | `HEAD` | `G2`: `cascade`, `community`, `hyperedge`, `path_rag`, `percolation`, Feature `graph-connectivity-health`, `GraphMutationError`, ungelesene `communities` entfernt; Ports ohne `graph.rs`, `CommunityResolver`, `path_rag_at`; Typen ohne `PathRag`; 18 Testdateien, 1 Bench gelöscht, `binary_edge_regression` nur noch binär; `neighbors_with_weights` als inhärente Methode für die CSR-Proptests behalten. Gate „entfallene Module“ und Sperrklinke `pub fn` ≤ 100 (gemessen; Abweichung vom Planwert 80, Senkung auf 60 in `G4`). Teile davon landeten durch Fremd-Commit `a591b439b` vorzeitig auf `main`. | D-134 |
| 2026-12-13 | c66c4cdf1 | Abschnitt „Vorrang: Rev. 14“ in §10 ergänzt (`docs/PRODUKTSPEZIFIKATION.md`); nur Planänderung, kein Code. | `D-168` |

- 2026-12-11 Partnerschritt `types` 7 (`RP-7`): `contextra_types::codec` liegt vor. Schritt 2 (Leser auf `ByteReader`) angelegt; Golden vor der Umstellung. Der Graph-`Reader` ist einer der fünf handgebauten Leser.
