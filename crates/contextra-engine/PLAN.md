<!-- PLAN.md, Rang 4 nach docs/SPEC.md §2 (D-106). Normtext steht in der SPEC; diese Datei beschreibt nur die Umsetzung. -->
# PLAN `contextra-engine`

## 1. Kopf

| Feld | Wert |
| --- | --- |
| Crate | `contextra-engine` (`crates/contextra-engine`) |
| Ring/Klasse | 3 / C |
| Disposition | umbauen (Commit über `submit_commit`, `QueryScope`) |
| Stand | 11.12.2026, ab `HEAD fefea00` (ersetzt die Vorfassung, die einen gelöschten Altstand beschrieb) |
| Messbasis | Rust **1.97.0** (gepinnt 1.89.0 war nicht ladbar). Lib 11/11, `v3e_red` 6/6, `catalog` 5/5 grün; `integration`, `document_lifecycle`, `supersedes_semantics` **kompilieren nicht** |
| Entscheidungen | D-54, D-70, D-71, D-72, D-88, D-89, D-93, D-95, D-100, D-101, D-103, D-118 |
| Befunde | EN-1…EN-9 (unten), Wurzel `B-1`, `B-8`, `RP-1`, `RP-3`, `RP-5`, P0.2, P1, P2, P8.4 |
| SPEC | §4, §5, §6.9, §8 |

## 2. Zweck und Abgrenzung

Orchestriert Dokumentoperationen und Abruf: Vorbereitung eines atomaren Commits, `EngineApplier` als einziger Schreiber der Sichten, `QueryScope` als einziger Lese-Eingang, Fusion, Hydration, Kontext-Packer, Engine-Anteil der Löschung.

**Nicht Aufgabe:** Durability und Slot-Vergabe (`store`), Indexalgorithmen (`vector`, `text`, `graph`), Chunking (`ingest`), Protokoll (`mcp`, `cli`).

## 3. Ist-Stand

4 003 Zeilen `src` in 19 Dateien, 58 `pub fn`. Schreibpfad ausschließlich über `submit_commit`.

| Fähigkeit | E | C | T | M |
| --- | --- | --- | --- | --- |
| `insert`/`upsert`/`delete` als ein Commit | ✔ | ✔ | ✔ | – |
| `ChunkSlotRef`, Aktor löst auf (Wurzel RF-3, Option A) | ✔ | ✔ | ✔ | – |
| `QueryScope`, ACL, Mandant und Ersetzung vor Top-k | ✔ | ✔ | ✔ | – |
| Taint vor Top-k, auch nach Neustart | ✔ | ✔ | ✔ | – |
| Dauerhafte Löschsperre | ✔ | ✗ (`Slots` abgelehnt) | ◐ | – |
| Vektor- und Textsignal | ✔ | ◐ Vektor: `VectorWriter` (Flat-Tail ∪ HNSW im Hintergrund); Text: invertierter Index im RAM (`TextTail`) | ✔ | ◐ `scale-100k` 30k×128: Recall@10 1,0, Hybrid p50 9,4 ms (vorher 28 ms); Ziel 100k p50 ≤ 2 ms offen |
| Metadaten- und Zeitfilter | ✔ | ✗ (`build_scope(.., None, ..)`) | ✗ | – |
| Compaction-Auslöser (`D-95`) | ✔ | ✗ | ✗ | – |
| Testsuite | – | – | ✔ Build grün; 39 Dateien in Ratsche `ENGINE_TEST_PORTIERUNG` | – |

**Befunde.** EN-1 bis EN-4 wurden mit einem temporären Test gegen den HEAD reproduziert (Ausgaben in Klammern); der Test ist nicht eingecheckt, Schritt 1 bis 4 legen ihn dauerhaft an.

| ID | Sev | Befund | Fundstelle |
| --- | --- | --- | --- |
| EN-1 | P0 | **Löschsperre ist flüchtig.** `erase(Slots)` meldet `Gated`, setzt nur ein RAM-Bitmap und schreibt nichts. Nach Neustart ist der Inhalt wieder lesbar (`after-reopen get ok=true`). `erase(Document)` ist ein `delete`; `LsmStorage::erasure_kernel` wird nie benutzt. | `erasure/mod.rs`, `collection/mod.rs` `erase` |
| EN-2 | P0 | **Mandant des `Principal` wird nicht gegen den Handle geprüft.** Gate-Bitmap und Datensatzschlüssel der Hydration nutzen `principal.tenant`, die Sicht `handle.tenant`. Mit fremdem Mandanten ist ein gesperrtes Dokument lesbar (`other-tenant get ok=true`). Die Hydration liest dann Schlüssel eines anderen Mandanten (am Code abgeleitet, nicht reproduziert). Fassade und MCP übergeben heute den passenden Mandanten. | `search/scope.rs` `build`, `search/hydrate.rs` |
| EN-3 | P0 | **Taint nach Neustart.** `restore` und `reload_manifests` bauen `tainted` nicht auf. Der Filter greift erst in der Hydration, also nach Top-k: `k=1` liefert 0 statt 1 Treffer. | `apply/mod.rs` `restore`, `apply/views.rs` `index_manifest` |
| EN-4 | P1 | `candidate_k * 2` läuft bei großem `k` über. In `release` (`panic = "unwind"`) fängt `spawn_blocking` den Panic und liefert `Internal`; in den Profilen `release-dist`/`release-abort` (`panic = "abort"`) endet der Prozess. | `search/signals.rs:82` |
| EN-5 | P1 | `DurabilityOutcomeUnknown` wird zu `Internal` umgeschrieben (`upsert`, `delete`, `erase`, `reembed`); der Aufrufer verliert die Fehlerklasse. `commit_catalog` macht es richtig. Verstoß gegen `D-89`. | `commit/mod.rs` `map_commit_outcome` |
| EN-6 | P1 | Falsche Anfragedimension liefert still 0 Treffer mit `degraded=false` (reproduziert). | `search/signals.rs` |
| EN-7 | P2 | Dekodierfehler werden verschluckt: `if let Ok(rec)` im Applier, `else { continue }` in der Hydration, `.ok()` in `parse_manifest_key`. Verstoß gegen `D-93`. | `apply/mod.rs`, `search/hydrate.rs` |
| EN-8 | P2 | Hydration liest je Treffer einzeln statt mit einem `multi_get_at`; Textsignal ist O(erlaubte Slots × Terme × Tokens) und läuft unter dem Sicht-Lock. | `search/hydrate.rs`, `signals.rs` |
| EN-10 | P1 | ✔ behoben: `parse_manifest_key` verwarf Mandant 0 (`SYSTEM`), Manifeste blieben nach `delete` in der Sicht. | `apply/mod.rs` |
| EN-9 | P2 | ✔ behoben (Schritt 9). Ungenutzt war: Kanten `checkpoint`, `text`, `vector`, `tracing`; `filter.rs` (429 Zeilen) ohne Nutzer; `compact_retired_ratio` ohne Wirkung. | Wurzel `RP-1`, `RP-3` |

## 4. Abhängigkeiten

| Richtung | Am HEAD | Ziel |
| --- | --- | --- |
| intern | `types`, `ports`, `store`, `crypto`, `checkpoint`, `text`, `vector`, `graph` (optional) | `checkpoint` raus (RF-5), `text`/`vector` bis P8.4 nur dev |
| extern | `bytes`, `serde`, `serde_json`, `tokio`, `tracing`, `parking_lot`, `rayon`, `roaring`, `blake3` | ohne `tracing`, solange ungenutzt |
| Features | `graph`, `background-maintenance` | Features ohne Code entfernen |

## 5. Zielarchitektur

```
DocumentWrite ─ validate ─ prepare ─ submit_commit ─► EngineApplier ─► Sichten
SearchQuery ─ validate ─ CollectionHandle::scope() ─ Signale ─ RRF ─ 1× multi_get_at ─ Packer
erase ─ ErasureKernel des Stores (dauerhaft) ─ Gate als Spiegel des Store-Zustands
```

```rust
// Der Handle besitzt den Mandanten; der Principal darf ihn nicht umstellen.
fn build_scope(&self, principal: &Principal, ..) -> Result<QueryScope> {
    if principal.tenant != self.tenant { return Err(ContextraError::NotFound(..)); } // kein Existenz-Leak
}
```

Die Löschsperre wird nicht in der Engine neu gebaut: `erase` committet zuerst `Retire` (dauerhaft über das WAL, nach dem Öffnen aus `restore` wieder wirksam). `ErasureGate` deckt nur ältere, noch gepinnte Snapshots ab und muss nach einem Neustart nicht wiederhergestellt werden, denn dann gibt es keine älteren Snapshots. `purged` läuft über den Löschkern des Stores (`erasure/kernel.rs`). Nebenläufigkeit: ein Schreiber der Sichten (Applier), Leser unter `RwLock` ohne `.await`.

## 6. Datenformate und Persistenz

Kein eigenes Format. Dauerhaft sind `ChunkRecord` und `DocumentManifest` (Codec im `store`) und die `CSG2`-Deltas aus `freeze_delta`. Taint steht im `ChunkRecord`; für EN-3 wird er beim Öffnen aus den Datensätzen der Slots oder aus dem Sichtbarkeitssegment rekonstruiert. Variante B braucht ein neues Feld in `CSG2` (Formatänderung, Rückfrage). Empfehlung: Variante A, Taint zusätzlich im Manifest-Spiegel je Slot beim Öffnen laden; Kosten messen.

## 7. Fehlerverhalten

| Fall | Soll | Beleg |
| --- | --- | --- |
| `fsync`-Ausgang unbekannt | `Err(DurabilityOutcomeUnknown)` unverändert | `commit_outcome_unknown_keeps_class` (neu) |
| Versionskonflikt | `Err(Conflict)`, kein Retry | `st36_lost_update_rejected` |
| `k = 0` oder zu groß | `Err(InvalidInput)` | `search_with_huge_k_is_rejected_not_panicking` (neu) |
| Falsche Dimension | `Err(InvalidInput)` | `search_wrong_dim_is_rejected` (neu) |
| Datensatz nicht dekodierbar | typisierter Fehler; im Applier `ApplyInvariantViolation` | `corrupt_record_is_not_skipped` (neu) |
| Abgelaufener Pin | `SnapshotExpired` | `D-103` |
| Fremder Mandant | `NotFound` | `foreign_principal_sees_nothing` (neu) |
| Abbruch der Future nach `submit_commit` | Commit läuft zu Ende | Store-Garantie |

## 8. Invarianten und Garantiegrenzen

1. **I-ENG-2** Alle Signale und die Hydration nutzen denselben `&QueryScope`.
2. **I-ENG-4** ACL und Taint wirken vor Score und Top-k, vor und nach Neustart.
3. **I-ENG-8** BM25-Statistik nur über `allowed`.
4. **I-ENG-9 (neu)** `scope.tenant == handle.tenant`.
5. **I-ENG-10 (neu)** Eine gemeldete Löschstufe übersteht einen Neustart.
6. **I-ENG-11 (neu)** Kein Eingabewert führt zu Panic (`k`, Dimension, Größen).

Garantiegrenze: Die Engine bietet heute nur Retire. Physische Löschung ist erst mit Schritt 1 zusagbar (`D-101`).

## 9. Öffentliche API

`Engine::{open, create_collection, collection, collections, close}`, `CollectionHandle::{insert, upsert, delete, get, search, recall, erase, explain, bulk_upsert, reembed_bind_fingerprint}` und die DTOs. Zu verengen: `Engine::{applier, storage, erasure_gate, collection_by_id}` (`collection_by_id` erlaubt beliebige Kombinationen aus Mandant, Id und Dimension) und die `pub mod`-Liste. Obergrenze 150.

## 10. Umsetzungsschritte

### Vorrang: Rev. 14 (Produktspezifikation, 13.12.2026)

Diese Schritte gehen den übrigen Schritten in §10 vor (`D-168`, SPEC §11). Test zuerst. Status siehe je Punkt.

- **Phase 1.** `PS-F02`: `prepare_write` vergleicht den Fingerprint und liefert `ModelMismatch`; Writes ohne Vektor bleiben erlaubt. **Erledigt 13.12.2026.**
- **Phase 1.** `PS-F05`: `ExpectedVersion::Any` ist Last-Writer-Wins mit begrenzten Wiederholungen. Test: 32 parallele Upserts gelingen; bei `Exactly(1)` genau einer. **Erledigt 13.12.2026.**
- **Phase 1.** `PS-F07`: abweichendes `create_collection` liefert `ModelMismatch`; Umbinden nur über `reembed_bind_fingerprint`. **Erledigt 13.12.2026.**
- **Phase 1.** `PS-F06`: Handles nach `close()` liefern `Closed`. **Erledigt 13.12.2026.**
- **Phase 2.** `PS-F01`, `D-156`: `TextTail`, `tokenize_deterministic` und eigenes BM25 löschen, `contextra-text` anbinden, Neuaufbau bei abweichendem Analyzer-Fingerabdruck. Abnahme: 5.000 Upserts, RSS-Zuwachs zwischen 1.000 und 5.000 ≤ 20 MB, auch nach Neustart. Ersetzt Schritt 14. **Erledigt 13.12.2026.**
- **Phase 3.** `PS-F08`: Treffer und `recall` tragen Quelle und Seite aus dem Manifest. **Erledigt 13.12.2026.**
- **Phase 3.** `PS-F10`: `supersedes`-Pfad und Stichtagsversprechen entfernen; Schritt 7a entfällt. **Erledigt 13.12.2026.**
- **Phase 4.** `D-158`: `erase` nach Retire findet die Slots über den Quellendatensatz (ersetzt die offene E2-Frage); `purge` für weich gelöschte Quellen; `PS-F11`: Erase-Freigabe tatsächlich setzen. **Erledigt 13.12.2026** ohne Quellendatensatz: `Retire` lässt den Datensatz mit Dokumentschlüssel stehen, der Präfix-Scan (`collection/purge.rs`) findet weich gelöschte und überschriebene Fassungen. `PS-F11` liegt in `contextra-mcp` und ist offen.

Ein Schritt = ein Commit auf `main`; Test zuerst.

| Nr. | Wurzel | Schritt | Test zuerst (rot, weil …) | Fertig, wenn | Größe |
| --- | --- | --- | --- | --- | --- |
| 1 | P4 | EN-1: sofort `EraseTarget::Slots` ablehnen; danach Löschkern des Stores anbinden und Stufen `retired, gated, purging, purged` melden | `erase_survives_reopen` (rot: Inhalt wieder da) | Neustart-Test grün; keine Stufe ohne Dauerhaftigkeit | S + L ✔ 2026-12-11 |
| 2 | P2.1 | EN-2: Mandantenprüfung in `build_scope`; `collection_by_id` `pub(crate)` | `foreign_principal_sees_nothing` | `get`, `explain`, `search` grün | S |
| 3 | P2.1 | EN-3: Taint beim Öffnen rekonstruieren | `taint_excluded_before_topk_after_reopen` (rot: 0 Treffer) | grün vor und nach Neustart | M |
| 4 | RP-5, P2.8 | EN-4, EN-6: vorhandenes `contextra_types::MAX_SEARCH_K` (1 000; kein zweites `MAX_QUERY_K` anlegen), Dimensionsprüfung, `saturating_*`, auch `recall.candidate_k` | beide Tests aus §7 | Proptest über `k` grün | S |
| 5 | P1.2 | EN-5: `map_commit_outcome` reicht die Variante durch | `commit_outcome_unknown_keeps_class` | Fehlerklasse `OutcomeUnknown` | S |
| 6 | P1 | EN-7: keine verschluckten Dekodierfehler | `corrupt_record_is_not_skipped` | `D-93`-Gate grün | S |
| 7 | P0.2 | Testtriage nach Wurzel-Anhang C (RF-6): rote Module aus `integration` nehmen, Ratschenliste, `document_lifecycle` und `supersedes_semantics` portieren (Regeln `E-53` **nicht** löschen) | `cargo test -p contextra-engine --locked` | Build grün, Liste vollständig | M |
| 8 | P1.4, P1.5 | Klassen C (Crash) und T portieren, `one_fsync_per_document` | je Datei der Nachfolgetest | Liste ohne C und T | L ✔ 2026-12-11 |
| 9 | RP-1, RP-3 | EN-9: Kanten und `filter.rs` entfernen; Filterfälle vorher nach `types` | Lint `unused_crate_dependencies` | grün | S ✔ 2026-12-11 |
| 10 | P2.5 | `SearchQuery.filter: Option<FilterExpr>` vor Score anwenden | `filter_applies_before_topk` | grün | M |
| 11 | P2 | EN-8: `multi_get_at`; Scoring nicht unter dem Schreib-Lock halten (Messung zuerst) | Zähler über Attrappe | 1 Aufruf je Suche | M |
| 12 | P1.3 | `D-95`: `retired_ratio` verdrahten (`compact_collection`) oder per Registereintrag zurückstellen | `compaction_triggers_at_retired_ratio` | Entscheidung dokumentiert | M |
| 12a | `FA-02` | Lesezugriff auf gebundenen Fingerprint und Dimension (`CollectionHandle::bound_fingerprint`), Wunsch von `cli`/`mcp` | `bound_fingerprint_survives_reopen` | Fassade nutzt ihn | S |
| 13 | P7.2 | API verdichten | Zähltest | ≤ 150 | M |
| 14 | P8.4 | HNSW und invertierten Index anschließen, ohne eigene Tombstones; vorher Teilplan mit `vector` und `text` | Differenzialtest gegen Flat-Scan, `hnsw_catches_up_without_blocking_commit` | Bench-Ziele gemessen | L ◐ 2026-12-12 Teil 1 (HNSW, Vektor), Teil 2 (Text: invertierter Index im RAM); Segmentierter Text-Index auf Platte und Messung 100k offen |

Reihenfolge: 2, 4, 5 und die Ablehnung aus 1 sofort (klein, kein Format); dann 3, 6, 7, 8; dann 1 vollständig; 9 bis 13; 14 zuletzt.

### Offene Befundpakete (Stand 12.12.2026)

Zusätzlich zu den Schritten oben läuft die Befundreihe `EX-01`…`EX-25` (`docs/fehlerinventar.md`). Erledigt: `EX-01`, `EX-03`, `EX-05`. Nächstes: rote Tests zu `EX-04`, `EX-23`, `EX-25`, dann E4 und E2. **E2 (`EX-02`, `erase` nach `delete`) wartet auf die Nutzerentscheidung Tombstone-Manifest (empfohlen) oder Sekundärindex.** Stand, Rückfragen und Fallen: `HANDOFF.md`.

## 11. Teststrategie

Neustart-Tests immer mit `close` **und** mit `drop` ohne `close`; Handles vorher fallen lassen. Property: Live-Sicht ≡ Replay-Sicht ≡ Restore-Sicht, einschließlich Taint, ACL und Sperren. Loom für Applier und Pin. E2E gegen das Release-Binary.

## 12. Gates und Messungen

| Gate | Schwelle | Status |
| --- | --- | --- |
| `cargo test -p contextra-engine --locked` | grün | rot (drei Targets) |
| EN-1 bis EN-6 als Regressionstests | grün | EN-1 (`tests/erase.rs`), EN-2, EN-4, EN-5, EN-6 grün (`tests/en_regressions.rs`, `commit::tests`); EN-3 fehlt |
| Insert-p99 10k vs. 100k | ≤ 1,5 × | nicht gemessen |
| Hybrid 100k × 384 | p50 ≤ 2 ms, p99 ≤ 8 ms | nicht gemessen |
| `pub fn` | ≤ 150 | 58 |

## 13. Risiken und Rückfall

| Risiko | Wirkung | Rückfall |
| --- | --- | --- |
| Löschkern-Anbindung dauert | Produktversprechen `erase` offen | `Slots` ablehnen, Doku auf Retire begrenzen |
| Taint-Rekonstruktion verlangsamt Start | Kaltstartziel | messen; Segmentfeld per Rückfrage |
| Testlöschung der Klasse L verliert Abdeckung | stille Lücke | Abgleich mit `ingest`, Eintrag im Fehlerinventar |
| P8.4 größer als geplant | Flat bleibt | Flat ist Standard, HNSW hinter Feature |

## 14. Offene Abhängigkeiten zu anderen Crates

| Partner | Abhängigkeit | Gegenstück |
| --- | --- | --- |
| `contextra-store` | Löschkern (Schritt 1), `compact_collection` (12), Altpfad blockiert durch diese Tests (7, 8) | `crates/contextra-store/PLAN.md` §14 |
| `contextra-types` | `MAX_SEARCH_K` (Schritt 4) und `HybridQuery::validate()` (types Schritt 3 ✔, zusammengelegt) | `crates/contextra-types/PLAN.md` §14 |
| `contextra-vector`, `contextra-text` | Anschluss (14) | jeweils §14 |
| `contextra-ports` | synchrone Index-Traits (14) | `crates/contextra-ports/PLAN.md` §14 |
| `contextra-crypto` | `InstallKey`, `SecretString`: `with_passphrase(String)` auf `SecretString` umstellen | `crates/contextra-crypto/PLAN.md` §14 |
| `contextra`, `contextra-mcp` | neue Fehler (`NotFound`, `InvalidInput`), Löschstufen | jeweils §14 |
| `contextra-ingest` | einziger Chunker liefert `section_id` und `heading_path` | `crates/contextra-ingest/PLAN.md` §14 |
| `contextra-mcp` | Löschstufen und Collection-Löschung über die Fassade (mcp Schritt 10) | `crates/contextra-mcp/PLAN.md` §14 |
| `contextra-cli` | späte Dimensionsbindung, gebundener Fingerprint (`FA-02`) | `crates/contextra-cli/PLAN.md` §14 |
| `contextra-checkpoint` | ungenutzte Kante `checkpoint` entfernen (EN-9, RF-5: checkpoint wird Sicherung über Fassade/CLI, nicht über die Engine) | `crates/contextra-checkpoint/PLAN.md` §14 |

Die drei P0-Befunde sind in `docs/fehlerinventar.md` noch nicht eingetragen; das gehört zum ersten Code-Commit (Schritt 1 bis 3).

## 15. Änderungsprotokoll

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
- 2026-12-13: `D-158` `erase(Document, Purged)` erfasst alle Fassungen und bereits retirte Dokumente; neu `purge_retired`, `erasable_texts`; Auftrags-ID aus Mandant, Stand und Schlüsseln. Kein Formatwechsel.
