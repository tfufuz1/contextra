<!-- PLAN.md, Rang 4 nach docs/SPEC.md §2 (D-106). Normtext steht in der SPEC; diese Datei beschreibt nur die Umsetzung. -->
# PLAN `contextra-engine`

## 1. Kopf

| Feld | Wert |
| --- | --- |
| Crate | `contextra-engine` (`crates/contextra-engine`) |
| Ring/Klasse | 3 / C (Komposition) |
| Disposition | umbauen (`D-140`) |
| Stand | 08.12.2026, `HEAD ec076072c` |
| Reifegrad | Suche funktionsfähig; Schreibpfad am Altstand |
| Entscheidungen | D-140, D-118, D-120, D-123, D-100, D-79 |
| Befunde | `W-48`, `W-49`, `W-77`, `ST-02`, `ST-36`, `A-05`, `A-01`, `P-17` |
| SPEC | §5, §6.9, §8.1–§8.6 |

## 2. Zweck und Abgrenzung

Fachlogik: Collections, Dokumentmodell (ein Dokument = ein Commit mit allen Chunks), Übersetzung in Store-Commits, Index-Sichten über `CommitApplier`, Hybrid-Suche mit `QueryScope`, Fusion, Hydration, Kontext-Packer, Löschkette, Import/Export.

**Nicht Aufgabe dieses Crates:**

- Chunking (Ingest)
- Workflow-Automaten, Agentenlogik (`orchestration/` entfällt)
- Entitätsextraktion, Zerfall/Decay
- Plattenformat (Store)

## 3. Ist-Stand

Zählung am HEAD (`rg --files -t rust`, `wc -l`, `rg -c 'pub fn'`): **140** Rust-Dateien, **31107** Zeilen gesamt, davon **22940** unter `src/`, **356** `pub fn`. 45 Testdateien, kein Bench im Crate.

**Module:** `adapters/` (`text.rs`), `backends.rs`, `background_workers/` (`erasure_worker`, `expiry_workers`, `hyperedge_worker`, `orphan_workers`), `chunker/` (1 533 Zeilen), `collection/` (12 834 Zeilen; `crud/insert.rs` ruft `begin_transaction` Zeilen 214, 415, 542, 613, 662), `contextra_impl/`, `decay_controller.rs`, `erasure/`, `export.rs`, `extraction/` (642 Zeilen), `filter.rs`, `fusion.rs` (Re-Export `rank`), `import.rs`, `orchestration/` (336 Zeilen), `temporal_filter.rs`, `transaction/` (1 077 Zeilen)

**Fähigkeiten** (Statusmarker nach `D-107`: E entschieden · C im Code · T durch Test · M durch Messung):

| Fähigkeit | E | C | T | M | Fundstelle / Anmerkung |
| --- | --- | --- | --- | --- | --- |
| Dokument = ein Store-Commit (`PutManifest` + FCW) | ✔ | ✗ | ✗ | ✗ | Engine nutzt `begin_transaction` statt `submit_commit` (`W-48`) |
| `CommitApplier` für Sichten | ✔ | ✗ | ✗ | – | nur `NoopCommitApplier` |
| `QueryScope` | ✔ | ✗ | ✗ | – | Typ fehlt (`W-47`) |
| Hybrid parallel + 1× Hydration | ✔ | ◐ | ◐ | ✗ | Signale sequenziell (`P-17`) |
| Kontext-Packer `recall` | ✔ | ✗ | ✗ | ✗ | `F2.3` |
| Löschkette `delete`/`erase` | ✔ | ◐ | ◐ | – | `erasure/` |
| ohne Fremdmodule | ✔ | ✗ | – | – | `chunker/`, `extraction/`, `decay_controller.rs`, `orchestration/` |

**Bekannte Defekte und Abweichungen:**

- `ST-02` Vektoren nach `close()` verloren; `ST-36` verlorene Aktualisierung (kein `expected_version`).
- `A-05` mehrere dauerhafte Commits je Dokument im Altpfad.
- `A-01` Vektorsignal ohne Snapshot.

## 4. Abhängigkeiten

| Richtung | Am HEAD | Ziel | Grund |
| --- | --- | --- | --- |
| intern | `checkpoint`, `graph`, `ports`, `rank`, `store`, `text`, `types`, `vector` | `checkpoint`, `crypto`, `graph` (opt.), `ports`, `store`, `text`, `types`, `vector` | `rank` geht auf (`V1`), `crypto` für Marker (`D-123`) |
| Nutzer | `contextra`, `bench` | unverändert | – |

**Externe Abhängigkeiten:** `rayon`, `roaring`, `tokio` (Ring 3).

## 5. Zielarchitektur

```
contextra-engine/src/
  collection/        Collections, Generationen, Fingerprint-Bindung
  commit/            DocumentWrite -> CommitRequest { ops: PutRecord*, Retire*, PutManifest{expected_version} }
  apply/             EngineApplier: impl CommitApplier (Vektor-, Text-, Zeitsicht, has_vector)
  search/scope.rs    QueryScope { seq, tenant, allowed: RoaringBitmap, exclude_tainted }
  search/fusion/     aus contextra-rank (V1)
  search/hydrate.rs  genau 1x multi_get_at nach der Fusion
  packer/            recall (D-52, D-123)
  erasure/, filter.rs, temporal_filter.rs, export.rs, import.rs, background_workers/ (ohne hyperedge)
```
```rust
pub struct QueryScope { pub seq: CommitSeq, pub tenant: TenantId, pub allowed: RoaringBitmap, pub exclude_tainted: bool }
impl QueryScope { pub(crate) fn build(pin: &PinGuard, filter: &Filter, principal: &Principal, gate: &ErasureGate) -> Self; }
```
Nebenläufigkeit: Suche `rayon::join(vector, text)` unter einem Pin; Schreiben ausschließlich über den Store-Aktor; der Applier läuft im Applier-Task des Stores; kein `.await` unter Lock.

## 6. Datenformate und Persistenz

Keine eigenen Dateien. Dokumentmanifest, Datensätze und Katalog liegen unter `store_format` 6 (`D-111`); die Engine bestimmt nur den Inhalt der Werte (versioniert über `store_format`).

## 7. Fehlerverhalten

| Fall | Verhalten | Beleg (Test) |
| --- | --- | --- |
| `Conflict` (FCW) | Aufrufer erhält Klasse `Conflict`; kein stilles Überschreiben | `st36_lost_update_rejected` |
| `DurabilityOutcomeUnknown` | weitergereicht; Dokumentstatus über `CommitSeq` abfragbar | `T-OUT-*` |
| Provider fehlt | Chunks `pending`, Suche `degraded` | `E2E-2` |
| Abbruch einer Suche | Pin wird beim Drop freigegeben | Unit-Test |
| `SnapshotExpired` | Anfrage neu starten | Frist-Test (`V1`) |

## 8. Invarianten und Garantiegrenzen

1. **I-ENG-1** Ein Dokument wird mit allen Chunks in genau einem Commit sichtbar oder gar nicht.
2. **I-ENG-2** Jedes Signal und die Hydration bekommen dieselbe `QueryScope`-Instanz.
3. **I-ENG-3** Hydration läuft genau einmal je Anfrage, nach der Fusion.
4. **I-ENG-4** Kein Treffer außerhalb `allowed`, auch nicht über `get`/`explain` (`W-121`).
5. **I-ENG-5** Gleiche Anfrage am gleichen `CommitSeq` ⇒ byte-gleicher `recall`-Kontext.

**Garantiegrenze:** Ersetzungen verraten das Vorhandensein neuerer Fassungen (SPEC §8.5 Regel 3).

## 9. Öffentliche API

Für `contextra`: `Engine::open`, Collection-Handle mit `insert/upsert/delete/get/search/recall/erase`. Ziel ≤ 150 `pub fn` (HEAD 356); alles andere `pub(crate)`.

## 10. Umsetzungsschritte

Ein Schritt = ein PR. Der Test des Schritts wird zuerst geschrieben und ist rot aus dem genannten Grund; danach die einfachste korrekte Umsetzung. Größe: S ≤ 200, M ≤ 600, L ≤ 1 500 geänderte Zeilen. „Rückbau“ = Anteil gelöschter Zeilen.

| Nr. | WP | Schritt | Test zuerst (rot, weil …) | Fertig, wenn | Größe | Rückbau |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | `V3E` | `commit/`: Dokumentoperationen als `CommitRequest` über `submit_commit` mit `PutManifest { expected_version }` | `st36_lost_update_rejected` und `delete_document_removes_every_chunk_across_restart` (rot: Altpfad) | beide grün; ein `fsync` je Dokument | L | 10 % |
| 2 | `V3E` | `apply/`: `EngineApplier` für Vektor-, Text-, Zeitsicht; Registrierung beim Öffnen (Gegenstück `store` Schritt 2) | `vectors_survive_close_reopen` (rot: `ST-02`) | grün | L | 0 % |
| 3 | `V3E` | `transaction/` und alle `begin_transaction`-Aufrufer entfernen | Arch-Gate `TxBuffer`-Nutzer außerhalb `store` = 0 (rot: `orphan_workers.rs`) | Gate grün | L | 90 % |
| 4 | `V1` | `search/scope.rs` mit `QueryScope`; Vektor- und Textsignal nehmen `&QueryScope` | `signals_share_one_scope` (rot: Typ fehlt) | grün, `A-01` behoben | M | 10 % |
| 5 | `V1` | Fusion aus `rank` übernehmen, eine RRF-Konstante (Gegenstück `rank` Schritt 1) | Fusionstests (rot nach Entfernen von `rank`) | RRF-Bench ≤ 600 µs (Ziel) | M | 0 % |
| 6 | `F2.4` | `get`/`explain` und Hydration prüfen `QueryScope` und Labels | `get_hidden_doc_is_not_found` (rot) | Property-Test ACL grün | M | 0 % |
| 7 | `F0.4` | `chunker/` entfernen, Chunks kommen aus `ingest` (Gegenstück `ingest` Schritt 2) | Golden-Tests über `ingest::chunk` (rot: zwei Chunker) | `chunker/` weg | M | 100 % |
| 8 | `F1.8` | `extraction/`, `decay_controller.rs`, `orchestration/`, Features `entity-extraction`, `auto-extraction-opt-out`, `graph-connectivity-health`, `reranking` entfernen | `tests/arch` Entfernungsliste (rot) | Zeilenzahl `src` ≤ 17 000 | L | 100 % |
| 9 | `F2.2` | Bulk-Commit, Wiederaufnahme, `reembed` mit Sichtwechsel per Commit (`W-93`) | `reembed_switches_atomically` (rot) | Re-Ingest-Gate, `E2E-3` | L | 0 % |
| 10 | `F2.3` | `packer/` mit Marker (`D-123`), Token-Schätzung, Dedup | `recall_is_byte_stable` (rot: Packer fehlt) | Golden grün, `E2E-1` auf `recall` | L | 0 % |
| 11 | `V5` | `graph` hinter Feature, Default aus (Gegenstück `graph` Schritt 3) | Build ohne Feature (rot: Pflichtkante) | beide Builds grün | M | 10 % |
| 12 | `F2.5` | Experimente `E-F1` (Fusion), `E-P2` (MMR/Nachbarn), `E-A1` (Abstention) über `contextra-bench` | Bench meldet `INVALID` ohne Goldset (rot) | Ergebnisse im Register | M | 0 % |

## 11. Teststrategie

- Referenzmodell aus `contextra-testkit` (Dokumentoperationen gegen Modell).
- Property-Tests: Atomarität je Dokument, ACL, Scope-Gleichheit.
- Golden-Tests Packer.
- Crash-Tests über den Store-Pfad.
- `E2E-0`…`E2E-3` über das Binary.

## 12. Gates und Messungen

| Gate | Befehl / Messung | Schwelle | Status |
| --- | --- | --- | --- |
| Hybrid-Query 100k×384 | Bench R1 | p50 ≤ 2 ms, p99 ≤ 8 ms | ungemessen |
| `recall` über 50 Kandidaten | Bench R1 | ≤ 0,5 ms zusätzlich | ungemessen |
| Insert-p99 10k vs 100k | Bench R1 | ≤ 1,5× | ungemessen |
| `TxBuffer` außerhalb `store` | `tests/arch` | 0 | rot bis `V3E` |

## 13. Risiken und Rückfall

| Risiko | Wirkung | Rückfall |
| --- | --- | --- |
| `V3E` bricht viele Engine-Tests gleichzeitig | langer roter Zeitraum | Schritte 1–3 als getrennte PR; Brückenregel `D-118` |
| Applier zu langsam | Sichtbarkeit verzögert | Messung Insert-p99; HNSW-Einbau im Hintergrund (`D-70`) |

## 14. Offene Abhängigkeiten zu anderen Crates

| Partner | Abhängigkeit | Gegenstück |
| --- | --- | --- |
| `contextra-store` | `V3E`: schreibt nur über `submit_commit`; registriert `EngineApplier` (engine Schritt 1–2) | `crates/contextra-store/PLAN.md` §14 |
| `contextra-ports` | implementiert `CommitApplier` (engine Schritt 2) | `crates/contextra-ports/PLAN.md` §14 |
| `contextra-rank` | übernimmt Fusion in `V1` (engine Schritt 5) | `crates/contextra-rank/PLAN.md` §14 |
| `contextra-vector` | liefert `allowed` aus `QueryScope` (engine Schritt 4) | `crates/contextra-vector/PLAN.md` §14 |
| `contextra-text` | liefert `allowed` für Statistik (engine Schritt 4, 6) | `crates/contextra-text/PLAN.md` §14 |
| `contextra-ingest` | bekommt Chunks aus `ingest::chunk` (engine Schritt 7) | `crates/contextra-ingest/PLAN.md` §14 |
| `contextra-crypto` | Packer-Marker über `InstallKey` (engine Schritt 10) | `crates/contextra-crypto/PLAN.md` §14 |
| `contextra-graph` | `graph` optional (engine Schritt 11) | `crates/contextra-graph/PLAN.md` §14 |
| `contextra-bench` | Experimente `E-F1`, `E-P2`, `E-A1` (engine Schritt 12) | `benchmarks/contextra-bench/PLAN.md` §14 |
| `contextra` | Fassade ist einziger Nutzer neben `bench` | `crates/contextra/PLAN.md` §14 |
| `contextra-arch-tests` | Ziel 0 (engine Schritt 3) | `tests/arch/PLAN.md` §14 |

## 15. Änderungsprotokoll

| Datum | HEAD | Änderung | Entscheidung |
| --- | --- | --- | --- |
| 08.12.2026 | `ec076072c` | Erstfassung Rev. 13 | D-140 |
| 09.12.2026 | `plan/vector-s1` | Partner-Update: `contextra-vector` Schritt 1 (`FlatIndex::search(q, k, allowed)`) bereit | D-70, D-132 |
| 09.12.2026 | `plan/vector-s2` | Partner-Update: `contextra-vector` Schritt 2 (`VectorIndex::search(&SearchRequest)` + Rückbau `seq_log`) bereit | D-70, A-03, A-04 |
| 09.12.2026 | `3a055b970` | Gegenstück crypto Schritt 3: `InstallKey::marker(&str) -> Result<[u8; 8]>` verfügbar | D-123 |
| 09.12.2026 | `plan/store-s2` | Gegenstück `store` Schritt 2 (`V3E`): `open_with_applier`/`freeze_at`/`latest_fused_artifacts` und Tests `vectors_survive_close_reopen`/`two_collections_keep_both_hnsw` grün | D-136, ST-02, ST-13 |
