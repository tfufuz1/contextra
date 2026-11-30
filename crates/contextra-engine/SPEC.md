# SPEC.md — `contextra-engine` (intern)

> Stand: 2026-11-30 · HEAD `a462065` · Verifikation: **[V-Q]** = im Quelltext gelesen, **nicht kompiliert/ausgeführt** (kein `cargo` in der Audit-Umgebung) · **[H]** = Hypothese, Test in `WP-xx` fordert Beleg.
> `IST` = am HEAD verifiziert · `SOLL` = Zielzustand laut `DEC-xx`. Extern: `API.md`. Arbeitspakete: `PLAN.md`. Live-Stand: `STATUS.md`.
> Vorgänger-Dokument `docs/contextra-engine-implementierungsspezifikation.md` (Code-Stand `120e873be`) ist durch dieses Dokument für das Crate abgelöst; E-1…E-14 dort sind am HEAD erneut geprüft (Tabelle §7).

## 1. Entscheidungsprotokoll

Format: Problem → Entscheidung → Verworfen & Trade-off → Konsequenz/Invariante.

### DEC-01 Ein durabler Commitpunkt, nur Vorwärts nach dem Commitpunkt
- **Problem [V-Q]:** `DbTransaction::commit_internal` (`src/transaction/db_transaction_commit.rs`) macht 4 getrennte Store-Commits (Intent stage 0, Daten, Intent stage 1 best-effort, Intent `Committed`), danach nicht-atomare Index-Commits (Text → Graph → HNSW → Text/Graph-Commit). Fehler lösen `CommitLedger::execute_rollback` aus: `CompensateLsmAction` schreibt Pre-Images ohne Versionsprüfung, `Compensate{Hnsw,Text,Graph}Action` löschen auch bei Update (Altzustand verloren).
- **Entscheidung:** Daten-Writes **und** `CommitIntent::Pending{format:2,…}` landen in **derselben** Store-Tx `self.tx_id` (ein WAL-Batch, ein fsync). Danach nur idempotente Vorwärts-Finalisierung (DEC-04). Keine Kompensation nach dem Commitpunkt. `Committed`-Marker wird lazy/batch geschrieben und ist für Korrektheit irrelevant.
- **Verworfen:** (a) Kompensation reparieren (CAS + Pre-Image-Restore): bleibt Dirty-Read-Fenster, 4 fsyncs, hohe Komplexität; nur als Interimsfix in `WP-05` hinter Flag, falls Store-Voraussetzungen fehlen. (b) Echtes 2PC über Indizes: Ports bieten kein Prepare/Vote.
- **Trade-off:** Intent-Format v2 + Parallelbetrieb eines Releases; Finalisierung kann `Degraded` werden statt hart zu scheitern.
- **Invarianten:** `INV-E1` Commit ist durabel ⇔ Store-Tx mit Daten+Intent committet. `INV-E2` Nach dem Commitpunkt nie `index.delete`/`remove_entity`/Pre-Image-Write im Fehlerpfad.
- **Feature-Flag:** `commit-v2` (Cargo, Default aus bis Gates grün; Entfernung in `WP-09`).

### DEC-02 Eine Recovery-Funktion, fail-closed
- **Problem [V-Q]:** Drei Recovery-Implementierungen mit unterschiedlicher Fehlerbehandlung: `transaction::recover_pending_intents` (`cleanup.rs`, `Err(_)=>continue` bei Parse-Fehler, Klassifikation nur über Doc-Existenz), `Contextra::repair_on_open_internal` (`lifecycle.rs`, `storage.get(..).await.unwrap_or(None)`, `unwrap_or_default()` bei Serialisierung), `Collection::recover_pending_transaction_intents` (`collection/maintenance.rs`, `Err(_)=>false` beim BM25-Existenzcheck, Parse-Fehler übersprungen). `stages_completed` wird nirgends ausgewertet.
- **Entscheidung:** Genau eine Funktion `transaction::recovery::reconcile_intents` (neu, `src/transaction/recovery.rs`). Die drei Alt-Pfade delegieren oder entfallen. Regel §4.2. Jeder Lese-/Parse-/Schreibfehler ⇒ `Err`, Open scheitert (`INV-E5`).
- **Verworfen:** Alt-Pfade behalten und nur patchen (Regelwerk driftet erneut auseinander).
- **Konsequenz:** Open-Reihenfolge wird fest (§4.3); Legacy-Intents (format 0) werden nie geraten (DEC-03).

### DEC-03 Legacy-Intents (format 0): konservativ, kein Raten
- **Problem:** Ohne `ops`/`data_tx` ist ein Delete nicht von einem nie committeten Update unterscheidbar (`cleanup.rs` markiert Deletes als `Aborted`).
- **Entscheidung:** `format==0 && stages_completed==0` ⇒ Intent `Failed{reason:"legacy-ambiguous"}` und Collection-Rebuild der Indizes aus KV-Stand (`Collection::repair`) — KV ist Quelle der Wahrheit (Daten-Tx ist durabel oder nicht, unabhängig vom Intent). `stages_completed>=1` ⇒ behandeln wie format 2 ohne `ops`: Rebuild.
- **Verworfen:** Heuristik „Doc existiert ⇒ Committed". **Trade-off:** Rebuild-Kosten O(n) nur bei Legacy-Intents.

### DEC-04 Cancel-sichere, detached Finalisierung
- **Problem [V-Q]:** Nach dem Daten-Commit liegen mehrere `.await`-Punkte; Abbruch des Aufrufer-Futures lässt KV und Indizes divergieren bis zum nächsten Open (`CommitLedger` hat kein `Drop`).
- **Entscheidung:** Nach dem Commitpunkt `finalize(ctx)` als `task_tracker.spawn` (Besitz von `Collection`-Clone, `Arc<Vec<DocId>>`, `data_tx`); Aufrufer-Future `await`et nur den `JoinHandle`. Begrenzte Wiederholung (3 Versuche, 50/100/150 ms), danach `Degraded` (Metrik) und Intent bleibt `Pending` → Reconcile beim Open oder durch Hintergrund-Repair.
- **Verworfen:** `tokio::select!`-Guard im Aufrufer (kein Besitz); Sync-Finalisierung (E-10 bleibt).
- **Konsequenz:** `Collection` erhält additiv `pub fn with_commit_runtime(self, rt: CommitRuntime) -> Self` mit `pub(crate) struct CommitRuntime { alloc: TxAllocator, tracker: TaskTracker }` (`src/tx_alloc.rs`); `Contextra` übergibt seinen `TaskTracker`. Ohne Aufruf (z. B. `Collection::new` in Tests/externen Konstruktoren) besitzt die `Collection` einen eigenen `TaskTracker`; Shutdown-Wait nur über `Contextra`. Bestehende `pub`-Konstruktoren bleiben signaturgleich. `INV-E6`.

### DEC-05 Zentrale Id-Vergabe über `TxAllocator`
- **Problem [V-Q]:** `next_tx.fetch_add` roh in `cleanup.rs:31,108`, `db_transaction_commit.rs:227,288,353`, `compensating_actions.rs:92,219,277,346`, `db_transaction_rollback.rs:21`; `allocate_tx` (`collection/tx.rs:27`, `contextra_impl/collections.rs:233`) ist doppelt implementiert und prüft `MAX_COLLECTION_SEQUENCE` erst nach dem `fetch_add` (Zähler läuft trotz Fehler weiter).
- **Entscheidung:** `pub(crate) struct TxAllocator(Arc<AtomicU64>)` in `src/tx_alloc.rs` mit `alloc() -> Result<TxId>` (CAS-Schleife, Zähler wächst bei Erschöpfung nicht) und `peek() -> u64` (ersetzt `next_tx.load` in `maintenance.rs:47,558`). `Collection::allocate_tx`/`Contextra::allocate_tx` delegieren. Feld `next_tx` wird privat.
- **Offen entschieden:** Intent-Marker nutzen weiter die Collection-Sequenz (kein `INTERNAL_BASE`); Prüfung gegen Store-Sichtbarkeit → `OQ-01`, Gate in `WP-02`.
- **Invariante `INV-E8`:** `rg 'next_tx\.fetch_add' crates/contextra-engine/src` ⇒ 0 Treffer.

### DEC-06 Staging-Zustand: kein Poisoning
- **Problem [V-Q]:** `std::sync::Mutex` + `Err(p) => p.into_inner()` an 14 Stellen; nach Panic wird mit Teil-Staging committet; Modulkopf behauptet Fail-Closed.
- **Entscheidung:** Alle Staging-Felder von `DbTransaction` auf `parking_lot::Mutex` (Crate-Dependency vorhanden). Staging-Zugriffe nie über `.await`.
- **Verworfen:** Poison ⇒ `Err(Transaction)` (mehr Code, gleiche Wirkung). **Konsequenz:** `INV-E9`.

### DEC-07 Hyperedges laufen durch die Finalisierung
- **Problem [V-Q]:** `commit_graph_staged` ruft `graph_index.insert_hyperedge(h)` ohne `tx_id` und ohne `await`; nicht Teil von Commit/Rollback (E-9).
- **Entscheidung:** Hyperedges werden erst in `finalize` (nach Commitpunkt) angewendet, idempotent über die Hyperedge-Id. Kein Port-Change in `contextra-graph`. Persistenz/Id-Stabilität über Restart ist ungeprüft → `OQ-03`; bis zur Klärung bleibt der `hyperedge_worker` die Rebuild-Quelle.
- **Konsequenz:** `INV-E7` (jede Index-Mutation hängt an `data_tx` oder ist per Id idempotent).

### DEC-08 Sichtbarkeitsmodell A: „KV zuerst, Suche nach Rückkehr von `commit()` konsistent"
- **Problem:** Daten-Tx ist für KV-Leser sichtbar, bevor Indizes finalisiert sind (E-13); Modulkopf behauptet „atomically across all 4 indices".
- **Entscheidung:** Modell A dokumentieren und testen. Garantie nur für den committenden Aufrufer nach `Ok`. Andere Leser: KV-Treffer ohne Suchtreffer für ein begrenztes Fenster (≤ Finalisierungsdauer, Obergrenze = 3 Retries).
- **Verworfen:** Sichtbarkeitsmarke `index_applied_through` (Eingriff in Store-Snapshot-Logik, hohes Risiko). **Folgeoption** falls Produkt Atomarität über Indizes fordert.

### DEC-09 Drop-/Erase-Semantik: Name bleibt bis `Sealed` gesperrt (Option C)
- **Problem [V-Q]:** `drop_collection_with_erasure` (`contextra_impl/collections.rs:310`) entfernt Registry-Eintrag über losgelösten `task_tracker.spawn`; bei `wait_completed`-Fehler oder Crash bleibt er stehen (E-14). Cache-Entfernung (`tenant_collections.write().remove`) liegt nach `erase()`, getrennt von der Gate-Prüfung ⇒ Zeitfenster für neue Handles. `Collection::drop_collection()` (`maintenance.rs:858`) ist ein No-Op (`Ok(())`) mit pub-Sichtbarkeit.
- **Entscheidung:** (1) Name gesperrt bis `Sealed`; `collection_for_tenant` ⇒ `Err(Erased)`. (2) Registry-Entfernung journalisiert (`Dropping→Sealed→Removed`), Reopen setzt fort. (3) Cache-Entfernung und Gate-Setzen in derselben kritischen Sektion (Write-Lock auf `tenant_collections` vor `erase()`-Rückkehr). (4) `Collection::drop_collection()` wird `#[deprecated]`, Entfernung im nächsten Minor (`API.md` §5).
- **Verworfen:** Generation im Schlüssel (Option D; berührt Store-Gate und `LayerRegistry::collection_key`) — Folgeaufgabe.

### DEC-10 Recovery deckt alle Tenant-Namespaces ab
- **Problem [V-Q]:** `recover_pending_intents`/`scan_pending_intents` scannen `self.storage` (roh) auf `__tx_intent:` und `__col_idx:\0`. Tenant-Keys tragen das Präfix `t:<id>:` (`contextra-store/src/tenant_codec.rs`, `scan_prefix_cache`). Tenant-Intents werden nach Lesen des Codes **nicht** gescannt [H, Test in `WP-06`]; `initialize_collections` kehrt bei `TenantPolicy::Required` sofort zurück; `collection_with_language_and_tenant` ruft kein `repair`.
- **Entscheidung:** `reconcile_intents` iteriert über alle Tenants (Prefix-Scan `t:` ⇒ Tenant-Ids) und Collections je Tenant; Aufruf beim Open **und** nach erstem Handle-Open je `(tenant, name)` (idempotent, billig wenn keine Pending-Intents).
- **Trade-off:** Open-Zeit wächst mit Tenant-Zahl; Begrenzung durch Pending-Intent-Scan (Prefix) statt Collection-Scan. Timeout 30 s von `repair_on_open` bleibt, aber Timeout ⇒ `Err` (heute schon), kein stilles Weiterlaufen.

### DEC-11 Open-Reihenfolge fest und fail-closed
- **Problem [V-Q]:** `open_authorized`: `initialize_collections` → `cleanup_orphaned_consolidation_intents` → `recover_pending_intents` (setzt `Pending`→`Committed|Aborted`) → `repair_on_open` (sieht nur noch `Pending|Consolidation`). Index-Repair je Intent kann damit entfallen, weil der Marker bereits umgeschrieben ist [H: Wirkung hängt davon ab, ob `load_index()` HNSW aus KV vollständig neu aufbaut — Test in `WP-03`].
- **Entscheidung:** SOLL-Reihenfolge in §4.3: Store öffnen → Collections laden → `reconcile_intents` (Intent erst nach erfolgreicher Index-Reparatur auf `Committed`) → Worker starten. Kein Marker-Umschreiben vor Repair.

### DEC-12 Public-Surface-Stufen
- **Problem:** `lib.rs` exportiert `pub mod` für `transaction`, `background_workers`, `chunker`, `export`, `filter`, `import`, `temporal_filter`, `erasure`, `collection::*`; `contextra-db::advanced` re-exportiert sie (`crates/contextra-db/src/lib.rs:72-83`). Alles ist faktisch Upstream-Vertrag.
- **Entscheidung:** Stufen T1 (stabil: `prelude`-Re-Exports von `contextra-db`), T2 (semver-instabil: `advanced`-Module), T3 (`#[doc(hidden)]`/intern). Tabelle in `API.md` §4. Es werden in diesem Zyklus **keine** Symbole verengt; `Compensate*`/`CommitLedger` (T2) werden in `WP-05` entfernt (Breaking T2, erlaubt, Konsument nur Re-Export-Modul `transaction`).

### DEC-13 Manifest-Wahrheit
- **Problem [V-Q]:** (a) `Cargo.toml` deklariert `blake3, bincode, hmac, sha2, zeroize, thiserror` ohne Quelltext-Treffer in `src/`; (b) Feature `edge-reinforcement-learning` ohne `cfg(feature=…)`-Treffer in `src/` (tot); (c) `capabilities.toml` beschreibt die Engine als „Compute Pool und Asynchrone Storage-Execution Layer (ADR-N02)", `capabilities=['bounded-compute-pool','ring0-async-wrapper']` — im Code nicht vorhanden (bereits in `AGENTS.md` als ENG-W-07 vermerkt); (d) `capabilities.toml` `may_depend_on` nennt `contextra-crypto`, `contextra-sys`, die Cargo nicht deklariert (Obergrenze, zulässig).
- **Entscheidung:** (a) entfernen; (b) Feature entfernen **oder** an Code binden — Entscheidung: entfernen (kein Konsument: `contextra-db` re-exportiert nur `background-maintenance`, `graph-connectivity-health`); (c) Beschreibung und Capabilities auf Ist korrigieren (Erratum nach Repo-Regel 1); (d) Obergrenze unverändert.
- **Konsequenz:** `WP-09`. `capabilities.toml` und `docs/SPEC.md` liegen außerhalb des Crates → externe Änderung, im PR als solche zu kennzeichnen.

### DEC-14 Lock-Hierarchie (kanonisch)
- **Problem [V-Q]:** `lib.rs` FILE-CONTEXT: `collections (RwLock) -> kv_locks -> embedder`; `Collection`-Doc (`collection/mod.rs`): `kv_locks -> embedder`; `consolidation_guard` (`tokio::sync::Mutex`) ist in keiner Hierarchie genannt; Verhältnis `consolidation_guard` ↔ `kv_locks` ungeprüft (`OQ-04`).
- **Entscheidung (SOLL, §5.1):** L0 `Contextra::{collections,tenant_collections}` (tokio `RwLock`, nie über Storage-/Index-`.await` gehalten) < L1 `Collection::consolidation_guard` < L2 `Collection::kv_locks` (Shards aufsteigend, `lock_many_sorted`) < L3 `parking_lot`-Blätter (`embedder`, `config`, `clock`, `metrics`, `pressure_rx`, Staging) — L3 nie über `.await`. Verifikation `WP-12`.

### DEC-15 Idempotenz der Index-Ports ist Vertragsbedingung
- **Problem:** `INV-E4` verlangt idempotente `upsert_document/index.insert/add_entity/add_edge` mit `data_tx`. Port-Verhalten ist in diesem Crate nicht beweisbar (`OQ-02`).
- **Entscheidung:** `WP-05`-Gate enthält je Port einen Test „Doppelanwendung = identischer Zustand". Schlägt er fehl ⇒ externer Blocker `B-01` (Fix im jeweiligen Ring-0-Crate), `commit-v2` bleibt aus.

### DEC-16 Doppelter Expiry-Worker pro Tenant-Collection
- **Problem [V-Q]:** `collection_with_language_and_tenant` (`contextra_impl/collections.rs`, nach `write_guard.insert`) startet `start_expiry_cleanup_worker` **zweimal** identisch.
- **Entscheidung:** Ein Worker je `(tenant,name)`; Worker-Handles werden in `Contextra` registriert und beim Drop/Erase der Collection gecancelt (Kind-Token). `WP-08`.

## 2. Modul- und Abhängigkeitsgraph

Ring 3. Layer-Regel: `lib.rs` → `contextra_impl` → `collection`/`erasure`/`background_workers` → `transaction` → `Ports (extern)`. **Rückwärtskanten sind verboten**, Ausnahmen: keine.

| Modul (`src/…`) | Verantwortung | Interne Imports | Interne Exporte | Verboten |
|---|---|---|---|---|
| `lib.rs` | Facade `Contextra`, `ContextraConfig`, Re-Exports | alle | `pub` (siehe API) | Logik >20 Zeilen |
| `contextra_impl/{lifecycle,collections,crud,diagnostics,wiring}.rs` | `impl Contextra` (Open/Close, Collection-Cache, Delegation, Wiring) | `collection`, `transaction::recovery`, `erasure`, `background_workers` | – | direkter Zugriff auf `DbTransaction`-Interna |
| `collection/mod.rs` | `Collection<S,V>` Zustand, Key-Namespacing (`namespaced_key`) | `kv_lock`, `transaction` (nur über `begin_transaction`) | `pub(super)` Felder | Aufruf von `contextra_impl` |
| `collection/crud/*` | Insert/Update/Delete/Read/KV/Links | `collection::{kv_lock,tx}`, `transaction::DbTransaction` | `*_op(&DbTransaction,…)` | eigenes `storage.commit` |
| `collection/search/*`, `query_builder/*` | Basis-/Hybrid-/Filtersuche, Snapshot-Pin | `fusion`, `filter`, `temporal_filter` | – | Schreibzugriffe |
| `collection/maintenance.rs` | Repair, Expiry, Decay, Community, Percolation | `transaction::recovery` (SOLL) | `pub(crate) erasure_extra_document_keys` | eigene Intent-Logik (SOLL) |
| `collection/kv_lock.rs` | `KvKeyLocks` (16 Shards, feste Seeds) | – | `pub(crate)` | `RandomState` ohne feste Seeds |
| `collection/tx.rs` | `begin_transaction`, `allocate_tx` | `tx_alloc`, `transaction` | – | rohes `fetch_add` |
| `transaction/*` | `DbTransaction`, `CommitIntent`, Commit, Rollback (SOLL: `recovery`, `finalize`) | `collection::Collection`, `tx_alloc` | `pub` `DbTransaction`, `CommitIntent` | `contextra_impl`, `erasure` |
| `tx_alloc.rs` (SOLL, neu) | `TxAllocator` | – | `pub(crate)` | – |
| `erasure/*` | Erase-Saga, Registry, Resolver, Budget, Caches | `contextra_impl` nur via `api.rs` (`impl Contextra`) | `pub` Typen | direkter Zugriff auf `transaction::*` |
| `background_workers/*` | Expiry/Orphan/Decay/Hyperedge/Erasure-Worker | `collection`, `erasure` | `pub fn start_*` | unbeaufsichtigte Tasks ohne `CancellationToken` |
| `chunker/*`, `extraction/*`, `fusion.rs`, `filter.rs`, `temporal_filter.rs`, `export.rs`, `import.rs`, `decay_controller.rs`, `metrics_names.rs`, `orchestration/mod.rs`, `adapters/*`, `backends.rs` | Querschnittsfunktionen ohne Zustand zur Engine (Ausnahmen: `export/import` nutzen `Collection`) | max. `collection` | `pub` | Import von `contextra_impl`, `transaction` |

`#[cfg(loom)]`: nur `orchestration`, `adapters`, `collection` (Teil), `Collection` ohne Facade sind unter Loom kompiliert (`lib.rs` Gating); `Contextra` selbst nicht. Features: `entity-extraction` ⇒ `extraction`; `background-maintenance` ⇒ `start_decay_cleanup_worker`; `graph-connectivity-health` ⇒ `PercolationConfig/Result`; `reranking`, `experimental-diskann`, `auto-extraction-opt-out` (gate in `collection/crud/auto_extraction.rs`).

## 3. Daten-Ownership und Zustandsmaschinen

### 3.1 Ownership
| Objekt | Owner | Lebensdauer | Teilen via |
|---|---|---|---|
| `Arc<LsmStorage>` | `Contextra.storage` | Prozess | `Arc`-Clone in jede `Collection` (roh oder `TenantScopedStorage`) |
| `TxAllocator` (SOLL; IST `Arc<AtomicU64> next_tx`) | `Contextra` | Prozess | Clone in jede `Collection`; **eine** Sequenz für alle Collections/Tenants |
| `Collection<S,V>` | `Contextra.collections` / `tenant_collections` (`Arc`) | bis Drop/Erase | `Arc`; `Collection::clone` dupliziert `parking_lot`-Felder (`embedder`, `config`, `clock`, `metrics`) **als Kopien** — spätere `set_*` auf einem Klon wirken nicht auf andere |
| `DbTransaction` | Aufrufer (verbraucht durch `commit(self)`/`rollback`) | pro Tx | – |
| `TaskTracker`/`CancellationToken` | `Contextra` | Prozess | Clone in Worker |

**IST-Risiko [V-Q]:** `Collection::clone` kopiert `config`/`clock`/`metrics` — `DbTransaction::new(self.clone(), …)` arbeitet mit Momentaufnahme. Entscheidung: akzeptiert (kurzlebig), im `API.md` dokumentiert.

### 3.2 Commit-Zustandsmaschine (SOLL, `commit-v2`)
```text
Staging ──fallibel, nicht durabel──► Prepared
Prepared ──(Store-Tx: Daten + Intent Pending{v2})──► Committed*   (Commitpunkt, INV-E1)
Committed* ──finalize (detached, idempotent, ≤3 Versuche)──► Applied
Committed* ──Finalize-Fehler──► Degraded (Intent bleibt Pending; Repair/Open holt nach)
Prepared ──Fehler vor Commitpunkt──► RolledBack (nur RollbackStaged, kein Store-Zustand)
Store: DurabilityOutcomeUnknown ──► Degraded, kein Abort, kein Compensate (INV-E3)
Applied ──lazy Batch──► Intent Committed (löschbar)
```
IST (`commit-v2` aus): Pending(0) → Daten → Pending(1, best effort) → Text/Graph/HNSW → `Committed`; Fehler ⇒ `execute_rollback`.

### 3.3 Intent-Format
`CommitIntent` (`src/transaction/intent.rs`, `Serialize/Deserialize`, JSON). SOLL-Erweiterung additiv (`#[serde(default)]`):
```rust
pub enum DocOp { Insert, Update, Delete }
Pending { doc_ids: Arc<Vec<DocId>>, has_text: bool, has_graph: bool, stages_completed: u8,
          #[serde(default)] ops: Vec<(DocId, DocOp)>,
          #[serde(default)] data_tx: Option<TxId>,
          #[serde(default)] format: u8 /*0=legacy,2=v2*/ }
```
Intent-Schlüssel: `namespaced_key(&tx_id.to_le_bytes(), 3)` (Default-Collection: `__tx_intent:<…>`, sonst `__col:<name>:\x00\x03<…>`; Parser in `lifecycle.rs`/`cleanup.rs` hängen an dieser Form — `WP-03` zentralisiert in `recovery.rs`). Neben JSON gilt der Legacy-Wert `b"pending"` (nur gelesen in `scan_pending_intents`). `format` ist Migrationsfall (Repo-Regel 3): Fixture + Migrationstest in `WP-03`.

### 3.4 Fehler-/Rollback-Pfade
| Phase | Fehler | IST | SOLL |
|---|---|---|---|
| Staging | Embedding/Validierung | `rollback()` → `RollbackStagedAction` | unverändert |
| Intent-Write | Store-Fehler | `execute_rollback` | Teil des Commitpunkts, Fehler ⇒ `Err`, nichts durabel |
| Daten-Commit | `Err` | Rollback, `Transaction(String)` | typisierter Store-Fehler; `OutcomeUnknown` ⇒ `INV-E3` |
| Index-Commit | `Err` | `execute_rollback` (löscht Daten) | Retry, dann `Degraded` |
| `Committed`-Marker | `Err` | 3 Retries, dann `error!` | lazy Batch, Fehler nur Metrik |

## 4. Recovery

### 4.1 Auslöser
`Contextra::open_authorized` (`lifecycle.rs`) und `Contextra::repair_on_open` (pub). Timeout 30 s (`tokio::time::timeout`).

### 4.2 Regel `reconcile_intents` (SOLL)
```text
für jede Collection c (alle Tenants, DEC-10), für jeden Intent i unter c.intent_prefix:
  parse(i) schlägt fehl                      → Err (INV-E5)
  i = Pending{format:2}                      → Daten-Tx ist durabel (INV-E1)
        für (doc, op) in ops: Indizes idempotent auf KV-Zustand bringen
        (Insert/Update: KV lesen → upsert; Delete: delete) → danach Intent := Committed
  i = Pending{format:0}                      → DEC-03: Failed{legacy-ambiguous} + Collection::repair (Rebuild)
  i = Consolidation{target_id,…}             → target existiert ⇒ Text/HNSW nachziehen; sonst Intent löschen
  i ∈ {Committed, Aborted, Failed}           → unverändert
  jeder Store-Lese-/Schreibfehler            → Err; Collection → Failed; Open scheitert mit Collection+Intent-Key
```
### 4.3 Open-Reihenfolge (SOLL)
1. `LsmStorage::new` (Store-Recovery, extern) → `TxAllocator::new(last_tx_id+1)`. 2. Dimension prüfen. 3. `ErasureRuntime::start` (maskiert offene Jobs vor Traffic). 4. Collections laden (`initialize_collections`, bei `TenantPolicy::Required` Tenants aus Prefix-Scan). 5. `reconcile_intents`. 6. Worker/Launcher starten. `repair_on_open` bleibt pub und delegiert an Schritt 5.

## 5. Concurrency-, Lock- und Durability-Modell

### 5.1 Lock-Hierarchie (DEC-14, SOLL; IST in Klammern verifiziert/unverifiziert)
| Ebene | Lock | Typ | Regel |
|---|---|---|---|
| L0 | `Contextra.collections`, `.tenant_collections` | `tokio::sync::RwLock` | nur Map-Zugriff; Read-Guard vor Collection-Aufbau freigeben (IST [V-Q]: so); Write-Guard nur Check-and-Insert |
| L1 | `Collection.consolidation_guard` | `tokio::sync::Mutex<()>` (`lock_owned` in `repair_internal`) | vor L2; Verhältnis zu L2 im IST **ungeprüft** (`OQ-04`) |
| L2 | `Collection.kv_locks` (16 Shards, `ahash` feste Seeds `INV-HASHER-SEEDS`) | `tokio::sync::Mutex` je Shard | Mehrfach-Keys nur über `lock_many_sorted` (aufsteigende Shard-Indizes, dedupliziert); über Storage-`.await` zulässig (async Mutex) |
| L3 | `embedder`, `config`, `clock`, `metrics`, `pressure_rx`, `Contextra.{embedder,router,calibrator,metrics_sink}`, SOLL: Staging | `parking_lot` | **nie** über `.await`; Workspace-Lints `await_holding_lock=deny` |

### 5.2 Atomics
`next_tx`: `fetch_add(SeqCst)` (IST). SOLL `TxAllocator`: CAS mit `AcqRel`/`Acquire`, Monotonie genügt. `mutations_since_community_detection`, `community_detection_trigger_threshold`, `consolidation_in_progress`: `Relaxed` genügt für Zähler/Flags, solange keine Daten dahinter veröffentlicht werden [H — nicht je Stelle geprüft, `WP-12`]. `DbTransaction.committed`: `Release` (Store), gelesen im `Drop`/Rollback.

### 5.3 Durability-Barrieren
Alle fsync/WAL-Barrieren liegen im Store (`contextra-store`, extern). Engine-Beitrag: (i) ein `commit(tx)` pro User-Commit (SOLL), (ii) `DurabilityMode` aus `ContextraConfig` unverändert durchgereicht, (iii) `flush()` = Store-Flush. Ein Intent-`Committed`-Marker ist **keine** Durability-Barriere.

### 5.4 Mandanten-/Namespace-Isolation
Keys: `t:<tenant>:`-Präfix durch `TenantScopedStorage` (extern); Collection-Namespacing `__col:<name>:\x00<type>` (`type`: 0 User-Key, 1 Doc, 2 Relation, 3 Intent; `Collection::namespaced_key`, `collection/mod.rs:520`). `TenantPolicy::Required` verbietet nicht-tenantisierte Handles (`collection()`); `Optional` erlaubt beide. IST-Lücken: DEC-10 (Recovery), E-7 (`TenantId::try_new(1)` im `CompensateHnswAction`, nur Logging) entfällt mit `WP-05`.

## 6. Interne Schnittstellentabelle

| Komponente | Datei | Funktion/Signatur | Invarianten | Aufrufer im Crate |
|---|---|---|---|---|
| Id-Vergabe | `collection/tx.rs:27` | `Collection::allocate_tx(&self)->Result<TxId>` | INV-E8 | `begin_transaction`, `crud/*`, `maintenance.rs` |
| Id-Vergabe | `contextra_impl/collections.rs:232` | `Contextra::allocate_tx(&self)->Result<TxId>` | INV-E8 | `lifecycle.rs`, `erasure/*` |
| Tx-Beginn | `collection/tx.rs` | `begin_transaction(&self)->Result<DbTransaction<S,V>>` | Tx-Id aus Allocator | `crud/insert.rs`, `update.rs`, `delete.rs`, `relate.rs`, `links.rs`, `maintenance.rs` |
| Staging | `transaction/db_transaction.rs:56-150` | `record_keys*`, `stage_text_*`, `stage_graph_*`, `stage_hyperedge` | Staging nur vor `commit`; kein `.await` unter Lock (DEC-06) | `crud/*`, `relate.rs`, `auto_extraction.rs` |
| Commit | `transaction/db_transaction_commit.rs:130` | `DbTransaction::commit(self)->Result<()>` | INV-E1…E4, E6 | `crud/*` (nach `*_op`) |
| Rollback | `transaction/db_transaction_rollback.rs` | `DbTransaction::rollback(self)` | nur vor Commitpunkt | `crud/*` Fehlerpfade |
| Recovery (Alt) | `transaction/cleanup.rs:49` | `recover_pending_intents(&S,&AtomicU64)` | ersetzt durch `reconcile_intents` (DEC-02) | `lifecycle.rs:167` |
| Recovery (Alt) | `contextra_impl/lifecycle.rs:235` | `repair_on_open` | delegiert | `open_authorized` |
| Recovery (Alt) | `collection/maintenance.rs:207` | `recover_pending_transaction_intents(&self,&BTreeSet<DocId>)` | entfällt/delegiert | `Collection::repair_internal` |
| Repair | `collection/maintenance.rs:151` | `Collection::repair(&self)->Result<()>` | hält `consolidation_guard` | `lifecycle.rs`, `reconcile_intents` |
| Erase-Drop | `contextra_impl/collections.rs:310` | `drop_collection_with_erasure` | DEC-09 | `drop_collection` |
| Erase-Saga | `erasure/driver.rs`, `api.rs:137` | `Contextra::erase(target,opts)` | G1 synchron, G3 Hintergrund | `drop_collection_with_erasure`, extern |
| Worker | `background_workers/expiry_workers.rs` | `start_expiry_cleanup_worker(Arc<Collection>,Duration,CancellationToken)->JoinHandle<()>` | abbrechbar, Fehler gezählt | `contextra_impl/collections.rs` (2× pro Tenant-Collection, DEC-16) |

## 7. Re-Verifikation Vorgänger-Befunde (am HEAD `a462065`)
| Alt-ID | Status HEAD | Beleg |
|---|---|---|
| E-1 4 Store-Commits | bestätigt | `db_transaction_commit.rs` Phasen (a)–(d) |
| E-2 Stage-Marker best effort | bestätigt | `if let Ok(..)`, `let _ = …commit` |
| E-3 Recovery ignoriert `stages_completed` | bestätigt, **verschärft**: 3 Pfade (DEC-02) | `cleanup.rs:49-131`, `lifecycle.rs`, `maintenance.rs:207` |
| E-4 fail-open | bestätigt | `lifecycle.rs` `unwrap_or(None)`; `cleanup.rs` `Err(_)=>continue`; `maintenance.rs` `Err(_)=>false` |
| E-5/E-6 Kompensation blind/löschend | bestätigt (Quelltext `compensating_actions.rs`, nicht erneut Zeile für Zeile gelesen) | Alt-Spezifikation + Phasenaufbau |
| E-7 `TenantId::try_new(1)` | bestätigt | `db_transaction_commit.rs` |
| E-8 `CompensateGraphAction` nach letztem Fehlerschritt | bestätigt | Reihenfolge der `ledger.push` |
| E-9 Hyperedge ohne Tx | bestätigt | `commit_graph_staged` |
| E-10 Cancel-Sicherheit | bestätigt (kein `spawn`, kein `Drop`) | `commit_internal` |
| E-11 Poison `into_inner` | bestätigt | 14 Stellen |
| E-12 rohes `fetch_add` | bestätigt, 10 Stellen | Grep §DEC-05 |
| E-14 Registry-Task | bestätigt | `collections.rs:310-352` |
| **Neu** N-1 doppelter Expiry-Worker (Tenant) | DEC-16 | `collections.rs` |
| **Neu** N-2 Tenant-Intents ungescannt [H] | DEC-10 | `tenant_codec.rs`, `lifecycle.rs` |
| **Neu** N-3 Open-Reihenfolge markiert vor Repair | DEC-11 | `lifecycle.rs:162-169` |
| **Neu** N-4 `Collection::drop_collection` No-Op | DEC-09 | `maintenance.rs:858` |
| **Neu** N-5 ungenutzte Deps/totes Feature/Capabilities-Drift | DEC-13 | `Cargo.toml`, `capabilities.toml` |
| **Neu** N-6 Lock-Doku widersprüchlich | DEC-14 | `lib.rs` vs `collection/mod.rs` |

## 8. Offene Fragen (nicht aus Code beantwortbar; Gate je `WP`)
| ID | Frage | Default bis Klärung | Gate |
|---|---|---|---|
| OQ-01 | Dürfen Intent-Marker interne Store-Tx-Ids (`INTERNAL_BASE`) nutzen, ohne `advance_visibility` zu verletzen? | Collection-Sequenz | WP-02 |
| OQ-02 | Idempotenz der Index-Port-Operationen (DEC-15) | nicht angenommen | WP-05 |
| OQ-03 | Persistenz/Id-Stabilität von Hyperedges über Restart | Rebuild durch `hyperedge_worker` | WP-05 |
| OQ-04 | Reihenfolge `consolidation_guard` ↔ `kv_locks` | siehe DEC-14 | WP-12 |
| OQ-05 | Halten `insert_many`/`DbTransaction`-Pfade alle `kv_locks` bis nach Finalisierung? (`insert` hält Guard über den Commit [V-Q]) | Guard bis nach `commit().await` | WP-05 |
| OQ-06 | Baut `load_index()` HNSW vollständig aus KV auf (macht Index-Repair je Intent redundant)? | nein angenommen | WP-03 |
