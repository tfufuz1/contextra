# Implementierungsspezifikation `contextra-engine`

Principal Rust Engineering · Stand 09.12.2026 · Basis: `main` @ `5b38220` · Normquellen: MSA v5.0 (`docs/SPEC.md`, Teile 01–05), Register Rev. 13 (`D-01`…`D-148`), `crates/contextra-engine/PLAN.md` (Rang 4)

## 1. Zweck, Geltung und Rangfolge

Dieses Dokument übersetzt die normativen Entscheidungen zur Engine in eine umsetzbare Spezifikation mit Verträgen, Invarianten, Nebenläufigkeitsmodell und Arbeitspaketen. Es ersetzt keine Norm: Bei Widerspruch gilt SPEC §1–§11 vor dem Register, das Register vor `PLAN.md`, `PLAN.md` vor diesem Dokument. Wo die Codeanalyse eine Lücke zwischen Norm und Partner-Crates zeigt, ist sie als **Befund G-x** markiert und einem Arbeitspaket zugeordnet; solche Befunde sind vor Umsetzung als Register-Eintrag oder `PLAN.md`-Änderung zu bestätigen.

Maßgebliche Stellen: SPEC §5 (Dokumentmodell, Löschung), §6.5/§6.9 (Ports, Commit- und Sichtbarkeitsmodell), §8.1–§8.7 (Abruf, Scope, Packer, Supersede), §11 (Arbeitsplan); Register `D-49`, `D-54`, `D-66`…`D-72`, `D-86`…`D-90`, `D-94`, `D-100`, `D-103`, `D-118`, `D-120`, `D-123`, `D-135`, `D-140`.

## 2. Auftrag der Engine (Soll)

Die Engine ist Ring 3, Klasse C (Komposition). Sie besitzt die Fachlogik: Collections, Dokumentmodell (ein Dokument = ein Store-Commit mit allen Chunks), Übersetzung von Dokumentoperationen in `CommitRequest`, die RAM-Sichten (Sichtbarkeit, Vektor-Tail, Text-Tail, Filter-, ACL-, Taint-Bitmaps) über `CommitApplier`, die Hybrid-Suche mit genau einem `QueryScope` je Anfrage, Fusion, einmalige Hydration, den Kontext-Packer `recall`, die Löschkette auf Engine-Seite sowie Import/Export.

Nicht Aufgabe: Chunking (→ `contextra-ingest`), Plattenformat, WAL, Slot-Vergabe und FCW (→ `contextra-store`-Aktor), Workflow-Automaten, Entitätsextraktion, Decay (Nicht-Ziele `D-46`, `D-64`, `D-140`).

## 3. Ist-Analyse am HEAD

### 3.1 Umfang

`src/` umfasst 22 940 Zeilen in 15 Modulgruppen, 356 `pub fn` (Ziel ≤ 150), 45 Testdateien. Der Schreibpfad ist vollständig am Altstand: `begin_transaction`/`TxBuffer` wird in `collection/crud/{insert,update,delete,document}.rs`, `collection/{tx,relate,fingerprint}.rs` und `background_workers/orphan_workers.rs` genutzt (17 Fundstellen). Es gibt keinen Aufruf von `submit_commit`, keine Engine-Implementierung von `CommitApplier`, keinen Typ `QueryScope` und keine `rayon`-Parallelität. Die Module `chunker/`, `extraction/`, `orchestration/`, `decay_controller.rs`, `transaction/` sind vorhanden und laut `D-140` zu entfernen.

### 3.2 Stand der Partner (Gegenstücke)

`contextra-store` ist bereit: `LsmStorage::open_with_applier(config, Arc<dyn CommitApplier>)`, `submit_commit(CommitRequest) -> CommitOutcome`, `watch_visible_seq()`, `pin_current()`, `resolve_time_at()`, `is_poisoned()`, `is_read_only_degraded()`, `budget_ledger()`. Der Aktor prüft FCW für `DeleteManifest`, vergibt Slots je `PutChunk` und meldet sie in `CommitReceipt.slots`. `contextra-ports` definiert `WalOp`, `StagedOp`, `CommitRequest` (`SubmitBatch`, `CreateCollection`, `BindFingerprint`, `CompactCutover`), `DurableBatch`, `FrozenViews`/`FrozenCollectionView` und den Vertrag von `CommitApplier` (Reihenfolge, Totalität, Replay-Idempotenz, ohne I/O). `contextra-vector` bietet `SearchRequest { query, k, allowed: &RoaringBitmap, ef }`. `contextra-crypto` bietet `InstallKey::marker(&str) -> Result<[u8; 8]>`. `DocumentManifest` und `UpsertPlan` liegen in `contextra-store/src/record.rs`.

### 3.3 Offene Defekte mit Engine-Bezug

`ST-02` (P0) Vektoren nach `close()` verloren; `ST-36` (P1) Lost Update ohne `expected_version`; `A-05` (P0) vier durable Commits je Dokument (≈ 23 ms bei `Synced`); `A-01` (P1) zwei Uhren, Vektorsignal ohne Snapshot; `P-17` Signale sequenziell, `FilterIndex`/`fuse_weighted` fehlen; `W-121` ACL-Umgehung über `get`/`explain`; `W-93` `reembed` ohne Regel; `ST-30` sechs SSI-Tests, die nach `D-83` gelöscht werden müssen.

### 3.4 Neue Befunde aus der Codeanalyse (zu bestätigen)

**G-1 Manifest-Slots bei slot-losem Commit (blockierend für AP-2).** `StagedOp::PutManifest` trägt fertige `manifest_bytes`; der Aktor reicht sie unverändert als `WalOp::PutManifest` weiter (`store/src/lsm/actor.rs:687`). Slots vergibt aber erst der Aktor (SPEC §6.9 Schritt 2: „keine Slot-Vergabe in Schritt 1“). Damit kann die Engine `chunk_slots` des Manifests nicht korrekt füllen. Vorschlag: Das Manifest wird mit `ChunkSlotRef` kodiert (`Existing(ChunkSlot)` für wiederverwendete Slots nach `D-88`, `New(u32)` = Index des `PutChunk` im selben Batch); der Aktor löst `New(i)` beim Anhängen zu konkreten Slots auf und schreibt das aufgelöste Manifest in den Frame. Alternative ohne Formatänderung im Port: Aktor-Hook `ManifestFinalizer` im Store. Entscheidung als Register-Eintrag vor AP-2; Gegenstück `store`.

**G-2 Ports noch asynchron und `TxId`-basiert.** `contextra_ports::VectorIndex::insert(tx: TxId, id: DocId, …)` und `TextIndex::search(query, k)` sind `async` und kennen weder `ChunkSlot` noch `allowed`. Das widerspricht `D-72` (synchrone Index-Traits) und `D-71` (Scope als einziger Lese-Eingang). Die Engine nutzt im Zielpfad die Ports nicht, sondern konkrete Sichten (`FlatIndex`/`VectorIndex::search(&SearchRequest)`, Text-Segmente) hinter Engine-internen Traits; die alten Port-Traits werden in `V5` ersetzt. Bis dahin darf die Engine keine neuen Nutzer dieser Traits einführen.

**G-3 Text ohne Scope-Schnittstelle.** `contextra-text` bietet nur `MemoryIndex::search(tokens, &BM25, limit)` ohne `allowed`. Für AP-5/AP-7 braucht es `search(&TextQuery, &QueryScope-Teil)` mit Statistik über `allowed` (`D-100`). Gegenstück `text`, PLAN-Schritt dort.

**G-4 Abhängigkeiten fehlen.** `PLAN.md` nennt `rayon` und `roaring` als externe Abhängigkeiten; `Cargo.toml` der Engine enthält beide nicht, dafür noch `contextra-rank` und `tokio-util`. Aufnahme in AP-0.

**G-5 Grenzwert `DocKey`.** `insert.rs:200` prüft `id.len() > 1024`; SPEC §5.1 fordert ≤ 256 Byte UTF-8. Validierung zentral über `contextra_types::DocKey` (AP-2).

**G-6 Eigentum der Live-`VisTable`.** `store/src/vis_table.rs` enthält nur Snapshot-Kodierung. Die Live-Tabelle (`ins_seq`/`ret_seq`, `OnceLock`-Pages) gehört nach §6.9 Schritt 3 in die Applier-Sichten, also in die Engine. Der Sentinel `NEVER` darf die Datei nicht verlassen (`D-94`); Engine-Modul `apply/vis_table.rs` ist der einzige Ort.

## 4. Zielarchitektur

```
contextra-engine/src/
  lib.rs               Engine, Re-Exports (≤ 150 pub fn gesamt)
  engine.rs            Engine::open/close, Composition der Sichten, Wartungstakt
  collection/          CollectionHandle, Katalogspiegel, Generationen, Fingerprint-Bindung
  commit/              DocumentWrite → PreparedCommit → CommitRequest; Outcome-Abbildung
    prepare.rs         Validierung, Embedding/pending, Kodierung, UpsertPlan
    codec.rs           kanonische Datensatz-/Manifest-Kodierung (Delegation an store::record)
  apply/               EngineApplier: impl CommitApplier
    vis_table.rs       ins_seq/ret_seq, NEVER privat
    views.rs           CollectionView { gen, has_vector, acl, taint, filter, vec_tail, text_tail }
    freeze.rs          freeze_at → FrozenViews
  search/
    scope.rs           QueryScope + Builder (einziger Lese-Eingang)
    signals.rs         VectorSignal, TextSignal (sync, &QueryScope)
    fusion/            RRF gewichtet, Top-k (aus contextra-rank, D-135)
    hydrate.rs         genau 1× multi_get_at nach Fusion
    supersede.rs       SUPERSEDES-Ausschluss vor Top-k (E-53)
  packer/              recall: Diversität, Budget, Ordnung, Rendering, Marker
  erasure/             G1-Gate-Anbindung, EraseTarget-Auflösung
  filter.rs, temporal_filter.rs, export.rs, import.rs
  background_workers/  compact-Auslöser, HNSW-Nachführung, Fristen (ohne hyperedge)
```

Entfallen: `transaction/`, `chunker/`, `extraction/`, `orchestration/`, `decay_controller.rs`, `adapters/`, `backends.rs` (soweit Alt-Pfad), `fusion.rs` (Re-Export), Features `entity-extraction`, `auto-extraction-opt-out`, `graph-connectivity-health`, `reranking`.

Abhängigkeiten Ziel: `checkpoint`, `crypto` (Marker), `graph` (optional, Feature `graph`, Default aus), `ports`, `store`, `text`, `types`, `vector`; extern `rayon`, `roaring`, `tokio`, `parking_lot`, `tracing`, `bytes`. `rank` und `sys` entfallen (`09-capabilities-diff`).

## 5. Verträge und Kerntypen

### 5.1 Schreibpfad

```rust
pub struct DocumentWrite {
    pub collection: CollectionName,
    pub doc_key: DocKey,                 // ≤ 256 B UTF-8 (G-5)
    pub chunks: Vec<IngestChunk>,        // aus contextra-ingest, chunk_index deterministisch
    pub source: ManifestSource,
    pub acl_labels: BTreeSet<Box<str>>,  // ≤ 32
    pub expected_version: ExpectedVersion,
}
pub enum ExpectedVersion { Any, Absent, Exactly(u64) }

pub(crate) struct PreparedCommit { pub(crate) request: CommitRequest, pub(crate) plan: UpsertPlan }

pub enum WriteOutcome {
    Committed { seq: CommitSeq, version: u64 },
    Unchanged { version: u64 },                 // UpsertPlan::NoOp
}
```

Abläufe (alle genau **ein** `submit_commit`):

- **insert**: `ExpectedVersion::Absent` → `SubmitBatch { PutChunk×n, PutManifest{expected_version: None} }`.
- **upsert**: Manifest unter Pin lesen → `UpsertPlan` (`D-88`): `NoOp` ⇒ kein Commit; `PutManifestOnly` ⇒ nur `PutManifest{Some(v)}`; `ReplaceChunks` ⇒ neue `PutChunk` für geänderte Chunks, `Retire` für nicht wiederverwendete Slots, Wiederverwendung nur bei byte-gleicher kanonischer Kodierung, gleichem Fingerprint und `has_vector[slot]`.
- **delete**: Manifest lesen → `Retire` je `chunk_slot` + `DeleteManifest{expected_version: v}` (§5.2).
- **ExpectedVersion::Any** liest die aktuelle Version unter Pin und setzt sie als `expected_version`; ein FCW-Konflikt wird **nicht** automatisch wiederholt, sondern als `Conflict` gemeldet (kein stilles Überschreiben, `ST-36`).

Vorbereitung (Schritt 1) ist lock-frei und außerhalb des Aktors: Validierung (Dimension, NaN/Inf, Textgröße, `CollectionName`, Fingerprint), Embedding oder `pending`-Markierung (Provider fehlt ⇒ `PutChunk{vector: None}`, `has_vector = false`, Suche meldet `degraded`), kanonische Kodierung, Inhalts-Hash (BLAKE3). Keine Slot-Vergabe.

**Outcome-Abbildung** (`D-89`): `Committed(receipt)` ⇒ `Ok`; `Rejected(e)` ⇒ `Err(e)` (inkl. `Conflict`, `Overloaded`, `ReadOnlyDegraded`); `DurabilityOutcomeUnknown` ⇒ `Err(DurabilityOutcomeUnknown)`, Dokumentstatus danach über `get` unter neuem Pin abfragbar. Abbruch der Aufrufer-Future ändert nichts am Commit.

### 5.2 Applier

```rust
pub(crate) struct EngineApplier {
    views: RwLock<BTreeMap<(TenantId, CatalogColId), Arc<CollectionView>>>,
    applied_seq: AtomicU64,
}
impl CommitApplier for EngineApplier {
    fn apply_batch(&self, b: &DurableBatch) -> Result<(), ApplyInvariantViolation>;
    fn freeze_at(&self, seq: CommitSeq) -> contextra_types::Result<FrozenViews>;
}
```

Regeln: (1) `apply_batch` mit `commit_seq ≤ applied_seq` ist No-op und `Ok` (Replay-Idempotenz, `I-PORT-2`). (2) Lücke (`commit_seq > applied_seq + 1`) ist `ApplyInvariantViolation`. (3) Je Op: `PutRecord` ⇒ `ins_seq[slot] = seq`, Text-Tail tokenisieren, Filter-Bitmaps; `PutVector` ⇒ Vektor-Tail, `has_vector.insert(slot)`; `Retire` ⇒ `ret_seq[slot] = seq`, `retired_slots += 1`; `PutManifest` ⇒ ACL- und Taint-Bits für alle `chunk_slots` neu setzen, SUPERSEDES-Index; `KvDelete` auf `dm:` ⇒ Manifest-Spiegel entfernen. (4) Kein I/O, keine Allokation unbegrenzter Größe außerhalb der im `BudgetLedger` reservierten `applied_bytes`. (5) Kein Panic: jede Indexierung über `get`, jede unbekannte Collection oder Slot-Lücke ist `ApplyInvariantViolation` mit `op_index`. (6) Tokenisierung im Applier ist deterministisch und ohne I/O; ist sie zu teuer, wird sie in Schritt 1 vorgezogen und als Teil des Datensatzes geliefert (Messgate Insert-p99).

`VisTable`: `Box<[OnceLock<Box<VisPage>>; 1024]>`, 4096 Slots je Page, Overflow `RwLock<Vec<Arc<VisPage>>>`; Einträge `AtomicU64`, initialisiert mit privatem `NEVER = u64::MAX`; Lese-API `fn visible(&self, slot, s: CommitSeq) -> bool` (`ins ≤ s < ret`) und `fn ins(&self, slot) -> Option<CommitSeq>`. Schreiber ist ausschließlich der Applier-Task (Store-eigener einziger Schreiber), Leser sind lock-frei (`Acquire`/`Release`).

`freeze_at(seq)` liefert eine Kopie aller Collection-Sichten bis `seq` oder `Err`, solange `applied_seq < seq`. Es darf den Applier-Task nicht länger als O(Tail) blockieren.

### 5.3 Lesepfad und `QueryScope`

```rust
pub struct QueryScope {
    pub(crate) seq: CommitSeq,
    pub(crate) tenant: TenantId,
    pub(crate) allowed: RoaringBitmap,
    pub(crate) exclude_tainted: bool,
    pub(crate) view: Arc<CollectionView>,     // Generation fixiert (§5.4)
    pub(crate) _pin: SnapshotGuard,           // Frist max_pin_age (D-103)
}
impl QueryScope {
    pub(crate) fn build(pin: SnapshotGuard, view: Arc<CollectionView>, filter: &Filter,
                        principal: &Principal, gate: &ErasureGate, opts: ScopeOpts) -> Result<Self>;
}
```

`allowed = Sichtbar(seq) ∩ FilterIndex(Metadaten, Zeit) ∩ AccessFilter(Principal) ∖ G1-gesperrt ∖ Taint(falls exclude_tainted) ∖ Ersetzt(seq)`. ACL-Regel (`D-54`): Dokument ohne Label ist erlaubt, sonst Schnitt nicht leer. Ersetzung wirkt vor Top-k, über Mandantengrenzen nie (`E-53`). Der Scope ist nicht `Clone`; Signale erhalten `&QueryScope`. Varianten ohne Scope existieren nicht, auch nicht `pub(crate)`.

Pipeline je Anfrage: Pin → Scope → `rayon::join(vector(&scope), text(&scope))` auf dem Rechen-Pool (aus Async via `spawn_blocking` oder dediziertem Pool, nie auf Tokio-Workern) → Fusion `fuse_weighted` über `ChunkSlot` (RRF `k = 60`, Gewichte 1,0/0,65/0,35, eine Konstante) → optional Rerank (Feature, Default aus) → **genau eine** Hydration `multi_get_at(seq, r:{slot}…)` der Top-k mit ACL-Zweitprüfung → Ergebnis mit `degraded`-Feld nach `BestEffortDegrade` (Default), `FailFast`, `RequirePrimarySignal`. Kandidatenpool je Signal `max(4·k, 50)`. Vektorsuche schneidet `allowed ∩ has_vector`.

Direktzugriffe `get`, `explain`, `include_superseded`, `export` bauen denselben Scope; ein für den Principal unsichtbares Dokument liefert `NotFound` (nicht `Forbidden`, kein Existenz-Leak, `W-121`).

Frist: Ein abgelaufener Pin liefert beim nächsten Zugriff `SnapshotExpired { seq }`, nie ein leeres Ergebnis. Lange Exporte setzen ab `(doc_key, chunk_index)` mit neuem Scope fort.

### 5.4 Kontext-Packer `recall`

`recall(query, RecallOptions)` nach SPEC §8.6 und `D-123`: Kandidaten `k = 50`; `max_chunks_per_doc = 3`; Dedup byte-gleicher Chunks immer an; MMR und `neighbor_expand` Default aus bis `E-P2`; gierige Auswahl nach `score / token_cost` mit 3 % Marge, Kürzung auf dichtestes Satzfenster statt Verwerfen, Fortschrittsgarantie für einen Einzelblock; `StableFirst` sortiert nach `(doc_key, chunk_index)`, alternativ `EdgesFirst`; Marker `hex16(BLAKE3-keyed(install_key, block))` über `InstallKey::marker`, bei Vorkommen im Text mit Zähler neu; Steuerzeichen entfernt; Antwort mit Belegliste (`handle`, `doc_key`, `source`, `page`, `heading_path`, `score`, `taint`) und `omitted`. Token: `ceil(utf8_chars / chars_per_token)`, Default 3,0. Der Packer ist eine reine Funktion `(Kandidaten, Optionen, Marker-Fn) -> RecallContext` ohne Zeit und ohne Zufall (I-ENG-5).

## 6. Invarianten

- **I-ENG-1 Atomarität:** Ein Dokument wird mit allen Chunks in genau einem Commit sichtbar oder gar nicht; ein `fsync` je Dokument (`A-05`).
- **I-ENG-2 Ein Scope:** Jedes Signal und die Hydration bekommen dieselbe `QueryScope`-Instanz (Zeigergleichheit im Test).
- **I-ENG-3 Eine Hydration:** genau einmal je Anfrage, nach der Fusion; unsichtbare Kandidaten erreichen sie nie.
- **I-ENG-4 ACL:** kein Treffer außerhalb `allowed`, auch nicht über `get`/`explain`/`export`.
- **I-ENG-5 Determinismus:** gleiche Anfrage am gleichen `CommitSeq` ⇒ byte-gleicher `recall`-Kontext und gleiche Rangfolge.
- **I-ENG-6 Replay-Gleichheit:** Zustand nach Live-Anwendung = Zustand nach Neustart-Replay derselben Frames (`s2_live_state_equals_replay_state`-Analogon für Engine-Sichten).
- **I-ENG-7 Kein Schreiben am Store vorbei:** Engine-Code außerhalb `commit/` ruft `submit_commit` nicht auf; kein `TxBuffer`, kein `begin_transaction`.
- **I-ENG-8 BM25 über `allowed`:** Korpora, die sich nur in für P unzugänglichen Dokumenten unterscheiden, liefern P bitgleiche Scores (`D-100`).
- **I-ENG-9 Kein `.await` unter Lock;** Ring-Regel R-5, Lint `await_holding_lock`.

## 7. Nebenläufigkeitsmodell

Schreiber: beliebig viele Aufrufer bereiten parallel vor (Schritt 1, CPU, ggf. Embedding über `async`), dann serialisiert der Store-Aktor. Die Engine hält bei `submit_commit` keinen Lock. Anwenden: ausschließlich im Store-Applier-Task (ein Schreiber); Engine-Sichten sind dafür single-writer/multi-reader. Leser: lock-frei auf `VisTable`, `Arc<CollectionView>` per Klon unter kurzem `RwLock`-Read; Bitmaps des Scopes sind anfragelokal. Rechenarbeit (Signale, Fusion, Packer) auf `rayon`, Async-Grenze über `spawn_blocking`; Abbruch einer Suche gibt Pin und View per `Drop` frei. HNSW-Nachführung als Hintergrundjob; ein Commit wartet nie auf ihn; Tail > 8 192 Slots ⇒ Backpressure `Overloaded`. Loom-Modelle: **L-ENG-1** Applier schreibt `ins/ret`, Leser prüft `visible` (keine Sichtbarkeit vor `Release`); **L-ENG-2** View-Wechsel `g → g+1` während Scope-Aufbau.

## 8. Fehlerbild

| Fall | Verhalten |
| --- | --- |
| FCW-Konflikt | `ErrorClass::Conflict`, kein Retry in der Engine |
| `DurabilityOutcomeUnknown` | weitergereicht; Status über `get` |
| Store vergiftet / `ReadOnlyDegraded` | Schreiben `Err`, Lesen läuft, `erase` möglich |
| Provider fehlt | Chunks `pending`, Suche `degraded` |
| `apply_batch`-Invariantenbruch | live Poison, Replay `WalApplyFailed { seq }` |
| Pin abgelaufen | `SnapshotExpired { seq }` |
| Unsichtbares Dokument bei `get` | `NotFound` |

Fehlertexte enthalten nie Dokumenttext; Löschantworten tragen `stage` (`D-101`).

## 9. Arbeitspakete

Jedes AP ist ein PR (Größe S ≤ 200, M ≤ 600, L ≤ 1 500 geänderte Zeilen). Test zuerst, rot aus dem genannten Grund (R-12); Brückenregel `D-118`: kein Parallelbetrieb von Alt- und Neupfad. Zuordnung zu `PLAN.md`-Schritten in Klammern.

### AP-0 Vorbereitung und Rot-Tests (S, WP `V0`/`V3E`)

Inhalt: `rayon`, `roaring` aufnehmen (G-4); Testgerüst `tests/v3e_red.rs` mit `st36_lost_update_rejected`, `delete_document_removes_every_chunk_across_restart`, `vectors_survive_close_reopen`, `one_fsync_per_document` (Zähler über `contextra-testkit` Crash-VFS); SSI-Tests `ST-30` löschen; `#[ignore = "V3E: …"]` nur, wo CI blockiert. Register-Eintrag für G-1 beantragen. Fertig: Tests existieren und sind aus dem richtigen Grund rot.

### AP-1 Manifest-Slot-Auflösung (M, Gegenstück `store`/`ports`, blockiert AP-2)

Inhalt: G-1 umsetzen. `ChunkSlotRef { Existing(ChunkSlot), New(u32) }` in der Manifest-Kodierung von `store::record`; Aktor löst `New(i)` gegen `CommitReceipt.slots` auf, bevor der Frame geschrieben wird; Validierung: jeder `New(i)` zeigt auf ein `PutChunk` desselben Batches, sonst `Rejected(InvalidInput)`. `store_format` bleibt 6, solange das WAL nur aufgelöste Manifeste enthält. Test zuerst: `manifest_slots_match_receipt` (rot: Manifest enthält keine gültigen Slots). Fertig: Test grün, Format-Golden unverändert.

### AP-2 `commit/` – Dokumentoperationen über `submit_commit` (L, Schritt 1)

Inhalt: `DocumentWrite`, `ExpectedVersion`, `prepare.rs` (Validierung inkl. `DocKey ≤ 256`, NaN/Inf, Dimension), `UpsertPlan` aus `store::record`, Abbildung `CommitOutcome → Result`; `CollectionHandle::{insert, upsert, delete}` rufen nur noch `commit/`. Collection-Anlage über `CommitRequest::CreateCollection`, Fingerprint über `BindFingerprint`. Test zuerst: `st36_lost_update_rejected`, `delete_document_removes_every_chunk_across_restart`, Property-Test „Atomarität je Dokument gegen Referenzmodell“ (`contextra-testkit::reference_model`). Fertig: grün, ein `fsync` je Dokument, `A-05` geschlossen.

### AP-3 `apply/` – `EngineApplier` (L, Schritt 2)

Inhalt: `VisTable` (G-6), `CollectionView` mit `has_vector`, ACL-/Taint-/Filter-Bitmaps, Vektor-Tail (SQ8 + f32), Text-Tail; `freeze_at`; Registrierung über `open_with_applier` in `Engine::open`; Zähler `retired_slots/total_slots` je Generation für den `compact`-Auslöser (`D-95`). Test zuerst: `vectors_survive_close_reopen` (rot: `ST-02`), `replay_is_idempotent`, `apply_gap_is_invariant_violation`, Loom L-ENG-1, `live_state_equals_replay_state`. Fertig: alle grün, `ST-02` geschlossen.

### AP-4 Rückbau Alt-Schreibpfad (L, Schritt 3, Rückbau ≈ 90 %)

Inhalt: `transaction/`, `collection/tx.rs`, alle `begin_transaction`-Aufrufer inkl. `orphan_workers.rs`, `StoredDocument(Meta)` (JSON), `Collection::load_index`, Intent-Recovery in `contextra_impl/lifecycle.rs` und `maintenance.rs` entfernen. Test zuerst: Arch-Gate `TxBuffer`-Nutzer außerhalb `store` = 0 (rot). Fertig: Gate grün; WP `V3E` abnahmebereit (`T-OUT-1`…`4`, `E2E-1` mit `search`).

### AP-5 `search/scope.rs` und Signale (M, Schritt 4, WP `V1`)

Inhalt: `QueryScope` nach §5.3, `ErasureGate`-Anbindung, `SnapshotGuard` mit `max_pin_age`; `VectorSignal` über `contextra_vector::SearchRequest` mit `allowed ∩ has_vector`; `TextSignal` über neue Scope-Schnittstelle von `text` (G-3); `rayon::join`. Test zuerst: `signals_share_one_scope` (Zeigergleichheit), `vector_signal_respects_seq` (rot: `A-01`), Frist-Test mit `ManualClock` (`SnapshotExpired`). Fertig: grün, `A-01` und `P-17` (Parallelität) geschlossen.

### AP-6 Fusion aus `rank` (M, Schritt 5)

Inhalt: `search/fusion/` mit `fuse_weighted` (sort-merge über `ChunkSlot`, Top-k per `select_nth_unstable`), eine RRF-Konstante; `contextra-rank` aus den Abhängigkeiten. Test zuerst: übernommene Fusionstests (rot nach Entfernen der Kante). Fertig: RRF-Bench 2×10k ≤ 600 µs (Ziel), `tests/arch` ohne `rank`.

### AP-7 Hydration, Direktzugriffe, ACL und BM25 über `allowed` (M, Schritt 6, WP `F2.4`)

Inhalt: `hydrate.rs` (genau ein `multi_get_at`, ACL-Zweitprüfung), `get`/`explain`/`export` über Scope, SUPERSEDES-Ausschluss vor Top-k (`E-53` Regeln 1–4), BM25-Statistik nach `D-100` inkl. Schnellpfad und SIEVE-Cache. Test zuerst: `get_hidden_doc_is_not_found` (rot: `W-121`), `hydration_runs_once` (Zähler), Property-Test ACL, Property-Test I-ENG-8, Supersede-Property-Tests. Fertig: alle grün.

### AP-8 Chunker entfernen (M, Schritt 7, WP `F0.4`, Rückbau 100 %)

Inhalt: `chunker/` löschen, `DocumentWrite.chunks` aus `contextra_ingest::chunk`; Golden-Tests `chunker_golden_tests.rs` nach `ingest` verschieben. Test zuerst: Golden über `ingest::chunk` (rot: zwei Chunker). Fertig: ein Chunker, Golden grün.

### AP-9 Fremdmodule entfernen (L, Schritt 8, WP `F1.8`, Rückbau 100 %)

Inhalt: `extraction/`, `decay_controller.rs`, `orchestration/`, `background_workers/hyperedge_worker`, `adapters/`, `backends.rs`, `fusion.rs`, Features `entity-extraction`, `auto-extraction-opt-out`, `graph-connectivity-health`, `reranking`; zugehörige Tests (`openie_*`, `rule_based_*`, `decay_and_expiry` soweit Decay, `auto_extraction_*`). Test zuerst: `tests/arch` Entfernungsliste (rot). Fertig: `src` ≤ 17 000 Zeilen.

### AP-10 Öffentliche API verdichten (M, neu, begleitet AP-4/AP-9)

Inhalt: `Engine::open`, `CollectionHandle::{insert, upsert, delete, get, search, recall, erase, explain}`, Typen für Optionen und Ergebnisse; Rest `pub(crate)`. Test zuerst: Zähltest `pub fn ≤ 150` (rot: 356). Fertig: Zähltest grün, `contextra`-Fassade baut nur über diese API (`D-141`).

### AP-11 Bulk-Commit, Wiederaufnahme, `reembed` (L, Schritt 9, WP `F2.2`)

Inhalt: Bulk als Folge von Dokument-Commits mit Group-Commit des Aktors (kein Mehrdokument-Commit, Atomarität bleibt je Dokument); Wiederaufnahme über `content_hash`-Idempotenz; `pending`-Nachholen schreibt neuen Slot + `Retire`; `reembed`: neue Vektorsicht unter neuem Fingerprint, Umschalten atomar per Commit, alte Sicht über Löschkette (`W-93`). Test zuerst: `reembed_switches_atomically` (rot). Fertig: Re-Ingest-Gate, `E2E-3`.

### AP-12 `packer/` und `recall` (L, Schritt 10, WP `F2.3`)

Inhalt: §5.4. Test zuerst: `recall_is_byte_stable` (rot: Packer fehlt), `marker_in_text_yields_other_marker`, Budget-Property (`≤ budget_tokens` außer Einzelblock-Garantie), Golden-Tests. Fertig: Golden grün, `E2E-1` auf `recall`, MCP-Tool im Gegenstück `mcp`.

### AP-13 Löschkette Engine-Seite (M, WP `F1.2`)

Inhalt: `EraseTarget::Document` löst über das Manifest alle `chunk_slots` auf; G1-Bitmap fließt in `allowed`; `stage` in Antworten; `compact()`-Auslöser nach `D-95`, Phase A an `S_base` aus `freeze_at`, Phase B über `CompactCutover` mit umgeschlüsselten Manifesten; Loom L-ENG-2. Test zuerst: `erase_document_is_invisible_to_old_snapshot` (rot), `compact_cutover_keeps_readers_on_old_gen`. Fertig: `deletion_e2e` 3× stabil.

### AP-14 `graph` optional (M, Schritt 11, WP `V5`)

Inhalt: Kante zu `contextra-graph` hinter Feature `graph`, Default aus; SUPERSEDES bleibt Manifest-Metadatum unabhängig vom Feature. Test zuerst: Build ohne Feature (rot: Pflichtkante). Fertig: Builds mit und ohne Feature grün.

### AP-15 Experimente (M, Schritt 12, WP `F2.5`)

Inhalt: `E-F1` (konvexe Kombination vs. RRF), `E-P2` (MMR/Nachbarn), `E-A1` (Abstention) über `contextra-bench`. Test zuerst: Bench meldet `INVALID` ohne Goldset (rot). Fertig: Ergebnisse im Register; Default-Wechsel nur nach `D-120`/`D-121`.

### Reihenfolge und kritischer Pfad

AP-0 → AP-1 → AP-2 → AP-3 → AP-4 bildet `V3E` (kritischer Pfad, blockiert alles Weitere). Danach parallel möglich: AP-5 → AP-6 → AP-7 (`V1`/`F2.4`, abhängig von G-3 in `text`), AP-8 (nach `ingest` Schritt 2), AP-9 → AP-10. AP-11, AP-12 nach AP-7; AP-13 nach AP-5; AP-14 nach AP-9; AP-15 nach Goldset (`D-121`).

## 10. Gates und Messungen

| Gate | Schwelle | AP |
| --- | --- | --- |
| `TxBuffer` außerhalb `store` (`tests/arch`) | 0 | AP-4 |
| `fsync` je Dokument | 1 | AP-2 |
| Hybrid-Query 100k×384 (R1) | p50 ≤ 2 ms, p99 ≤ 8 ms | AP-5–7 |
| RRF 2×10k | ≤ 600 µs | AP-6 |
| `recall` über 50 Kandidaten | ≤ 0,5 ms zusätzlich | AP-12 |
| Insert-p99 10k vs. 100k | ≤ 1,5× | AP-3 |
| `pub fn` | ≤ 150 | AP-10 |
| Zeilen `src` | ≤ 17 000 | AP-9 |
| Loom L-ENG-1/2 | grün | AP-3, AP-13 |

Alle Messwerte sind Ziele mit Messgate (SPEC §10.6), bis ein Lauf auf R1 sie belegt. Jedes neue Gate bekommt eine Rot-Probe im PR (R-12).

## 11. Teststrategie

Referenzmodell aus `contextra-testkit` für Dokumentoperationen; Property-Tests für Atomarität, ACL, Scope-Gleichheit, BM25-Unabhängigkeit, Supersede; Crash-Tests ausschließlich über den Store-Pfad mit `crash_vfs`; Golden-Tests für Packer und Kodierung; Loom für Sichtbarkeit und Generationswechsel; `E2E-0`…`E2E-3` gegen das Release-Binary ohne Testfeatures (R-11). Zeit nur über `Clock` (`ManualClock` in Tests), keine `HashMap` in Entscheidungslogik (R-3).

## 12. Risiken

| Risiko | Wirkung | Gegenmaßnahme |
| --- | --- | --- |
| G-1 ungelöst | AP-2 nicht korrekt umsetzbar | Register-Entscheidung vor AP-2; AP-1 als eigenes PR |
| `V3E` bricht viele Alt-Tests | langer roter Zeitraum | AP-2/3/4 getrennt; `#[ignore = "V3E: …"]` nur bei CI-Blockade, Zähler-Gate |
| Tokenisierung im Applier zu teuer | Sichtbarkeit verzögert | in Schritt 1 vorziehen; Messung Insert-p99 |
| Text-Scope-API (G-3) verspätet | AP-5/7 blockiert | Vektorsignal zuerst; Text-Signal hinter internem Trait |
| Async-Port-Altlast (G-2) | doppelte Abstraktion | keine neuen Nutzer; Ersatz in `V5` |

## 13. Definition of Done je AP

Test zuerst rot belegt und im PR-Bericht verlinkt; danach grün auf drei OS; Clippy-Gate `-F` ohne Ausnahmen (R-1); keine neuen `pub fn` ohne Eintrag in `API.md`; `PLAN.md` §3 (Statusmarker `D-107`) und §15 (Änderungsprotokoll) aktualisiert; betroffene Befunde in `docs/fehlerinventar.md` mit Status und Commit geschlossen; Gegenstück-Crate im eigenen `PLAN.md` §14 referenziert.

## Änderungsprotokoll (Nachträge)

- 2026-12-10 (Store WPS-03): `EngineApplier::restore` neu, Gegenstück zum Port `CommitApplier::restore`. Stellt Sichtbarkeit, Vektoren und Text-Tail (aus Postings, Tokenreihenfolge entfällt) her und setzt `applied_seq`. Nicht aus Segmenten: Dokument-Manifeste, ACL-Bitmaps, `tainted` (KV-Bestand, Engine-Schritt 2).
- 2026-12-10 (`EN-01`, `EN-02`): `Engine::create_collection(tenant, name, dim, fingerprint)` liest die `CatalogColId` aus dem Store-Katalog statt sie lokal zu zählen und bindet den echten Fingerprint; `Engine::collection` ist `async` und fällt auf den Katalog zurück; neu `Engine::collections`. `Engine::open` lädt Manifeste und ACL-Bitmaps aus dem KV-Bestand (`EngineApplier::reload_manifests`), schließt damit den „Engine-Schritt 2“ aus WPS-03 bis auf `tainted` (`EN-03`). Tests `tests/catalog.rs`.
- 2026-12-10 (Store WPS-10, `SB-24`): `EngineApplier` übernimmt `CompactCutover`-Frames. Trägt ein Batch Manifeste einer neueren Generation, baut `rekey_cutover_views` die Sicht `g + 1` aus der alten: Abbildung alter → neuer Slot positionsgleich aus altem und neuem Manifest (kein neues WAL-Format), Vektoren, Text-Tail und Taint werden übertragen, Sichtbarkeit ab dem Cutover. Ohne das hätte der erste `PutManifest` der neuen Generation die Sicht leer ersetzt. Tests `apply::freeze_delta_tests::cutover_frame_rekeys_view` und `apply::cutover_tests` (echter Store, live und nach WAL-Replay). Offen: `Engine::compact` als öffentlicher Einstieg und Auslöser nach `D-95` (`engine.rs` hat derzeit fremde, nicht committete Änderungen der Fassade `FA-01`).
- 2026-12-11 (Partner `cli`/`mcp`, `FA-01`/`FA-02`): Gewünscht von `cli` und `mcp`: Lesezugriff auf den gebundenen Fingerprint und die Dimension, z. B. `CollectionHandle::bound_fingerprint()`. Ohne ihn fehlt der Start-Abgleich (`ModelMismatch` vor dem ersten Schreiben). Heute bindet nur `create_collection` neu und weist dabei ab. `Engine::collection` öffnet ungeprüft. Vorbefund außerhalb von `FA-01`: `cargo clippy -p contextra-engine --all-targets -- -D warnings` meldet 16 Fehler (`apply/views.rs:90` `retired_ratio` ungenutzt, `apply/mod.rs:398-407` verbotenes `.ok()`, Casts in `packer/mod.rs:113/230/241/251` und `search/signals.rs:82`). Dadurch ist `cargo clippy --workspace` rot.
