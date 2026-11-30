# PLAN.md — `contextra-engine` (Implementierung & Optimierung)

> Stand: 2026-11-30 · HEAD `a462065` · Entscheidungen: `SPEC.md` §1 (`DEC-01…16`) · Offene Fragen: `SPEC.md` §8 (`OQ-xx`) · Live-Board: `STATUS.md`.
> Nichts hier wurde kompiliert oder ausgeführt (kein `cargo` in der Audit-Umgebung); jede Zeile ist **[V-Q]** (Quelltext gelesen) sofern nicht **[H]**.
> Jeder PR enthält zuerst einen **roten** Test (Commit 1), dann den Fix (Commit 2). Ein `WP` = ein PR (Root-`AGENTS.md` Regel 10). Test-Befehle: `cargo test -p contextra-engine --locked` (bzw. `cargo nextest run -p contextra-engine --locked`, falls installiert), `cargo clippy -p contextra-engine --all-targets -- -D warnings`, `cargo check --workspace --locked`; Toolchain-Workaround `RUSTUP_TOOLCHAIN=stable` laut Root-`CLAUDE.md` §3/§4.

## 1. Schwachstellen- und Optimierungsmatrix

| ID | Komponente | IST-Schwachstelle (Kategorie) | Maßnahme / Trade-off | Prio | DEC | WP |
|---|---|---|---|---|---|---|
| S-01 | `transaction/cleanup.rs::recover_pending_intents` | Delete-Commit wird `Aborted`, Update ohne Daten-Commit wird `Committed` (Correctness); Parse-Fehler `continue` (fail-open) | eine `reconcile_intents`, Intent v2 `ops` / Trade-off: Format-Migration | **P0** | 02,03 | 01,02,03 |
| S-02 | `contextra_impl/lifecycle.rs::repair_on_open_internal`, `collection/maintenance.rs::recover_pending_transaction_intents` | `unwrap_or(None)`, `Err(_)=>false`, `unwrap_or_default()` (Crash-Safety, fail-open); 3 Pfade driften | Alt-Pfade delegieren/entfallen | **P0** | 02 | 03 |
| S-03 | `transaction/compensating_actions.rs` | Blindes Pre-Image-`put` (Lost Update), Index-`delete` bei Update (Datenverlust) | entfällt mit DEC-01 (Interimsfix nur falls WP-05 verschoben) | **P0** | 01 | 01,05 |
| S-04 | Open-Reihenfolge `lifecycle.rs:162-169` | Intent wird vor Index-Repair auf `Committed/Aborted` gesetzt (Crash-Safety) [H Wirkung] | Reihenfolge SPEC §4.3, Marker erst nach Repair | **P0** | 11 | 03 |
| S-05 | Tenant-Recovery | Tenant-Intents (`t:<id>:`) werden von Raw-Scans nicht gesehen; `Required` überspringt `initialize_collections` (Crash-Safety) [H] | Tenant-Iteration in `reconcile_intents` / Trade-off: Open-Zeit | **P0** | 10 | 01,06 |
| S-06 | `db_transaction_commit.rs::commit_internal` | 4 Store-Commits je User-Commit (Latenz/fsync), Stage-1-Marker best-effort | 1 Commit / Trade-off: Parallelbetrieb `commit-v2` | P1 | 01 | 05,10 |
| S-07 | `commit_internal` | keine Cancel-Sicherheit nach Daten-Commit (Concurrency) | detached `finalize` / Trade-off: Speicher bei langsamen Indizes ⇒ Obergrenze offener Finalisierungen (Semaphore, Default 64) | P1 | 04 | 05 |
| S-08 | Id-Vergabe (10 rohe `fetch_add`) | Erschöpfungsprüfung umgangen, 4× Verbrauch (Correctness) | `TxAllocator` | P1 | 05 | 02,04,05,03 |
| S-09 | `DbTransaction` Staging | `std::sync::Mutex` + `into_inner` bei Poison (Correctness, 14 Stellen) | `parking_lot::Mutex` | P1 | 06 | 04 |
| S-10 | `commit_graph_staged` | Hyperedge ohne Tx, nicht rollbackbar (Correctness) | in `finalize`, idempotent / `OQ-03` | P1 | 07 | 05 |
| S-11 | Sichtbarkeit | KV-Treffer ohne Suchtreffer im Fenster, Doku behauptet „atomically across 4 indices" (API-Kopplung) | Modell A dokumentieren + Test | P1 | 08 | 05,09 |
| S-12 | `drop_collection_with_erasure` | losgelöster Registry-Task, Cache-Fenster, `Collection::drop_collection` No-Op (Correctness/API) | Option C, Journal, deprecate | P1 | 09 | 07 |
| S-13 | Index-Port-Idempotenz | Voraussetzung für Retry/Recovery ungeprüft (Testlücke) | je Port Doppelanwendungs-Test; ggf. externer Blocker `B-01` | P1 | 15 | 05 |
| S-14 | Tenant-Collection-Open | doppelter `start_expiry_cleanup_worker` je Collection (Latenz/CPU, doppelte Reaps) | ein Worker + Registry | P2 | 16 | 08 |
| S-15 | `Cargo.toml`/`capabilities.toml` | 6 ungenutzte Deps, totes Feature, falsche Capability-Beschreibung (Wartbarkeit) | bereinigen, Erratum | P2 | 13 | 09 |
| S-16 | Lock-Doku | widersprüchliche Hierarchie; `consolidation_guard` ↔ `kv_locks` unbewiesen (Concurrency, Testlücke) | Test + Doku | P2 | 14 | 12,09 |
| S-17 | `Send/Sync` | kein statischer Assert (Testlücke) | `const _: fn() = …`-Asserts | P2 | – | 12 |
| S-18 | Panic-Fläche | ≈59 Treffer `unwrap()/expect(/panic!` in Nicht-Test-Code (grobe Suche, Inline-Test-Module nicht sauber getrennt) (Correctness) | Ratchet, zuerst `transaction/`, `lifecycle.rs` | P2 | – | 11 |
| S-19 | Messbarkeit | keine Engine-Metrik „Store-Commits je User-Commit" (Testlücke) | Zähler-Test + Bench | P2 | 01 | 10 |
| S-20 | `Collection::clone` | `config/clock/metrics` werden kopiert; späteres `set_*` wirkt nicht auf Tx-Klone (API-Kopplung) | dokumentiert (SPEC §3.1); kein Code-Change | P2 | – | – |
| S-21 | Allokationen im Schreibpfad | `serde_json::to_vec(&intent)` je Commit ×3 (IST), `Arc<Vec<DocId>>`-Clones | entfällt weitgehend durch 1 Intent-Write; Messung vor weiterer Optimierung (keine Zielwerte ohne gültige Basismessung) | P2 | 01 | 10 |

## 2. Dateibesitz und DAG (maschinenlesbar)

Regel **Disjunktheit:** Zwei `WP`, die im DAG **unvergleichbar** (weder direkt noch transitiv abhängig) sind, teilen keine Datei. Gemeinsame Dateien liegen nur entlang einer Kette. Pfade relativ zu `crates/contextra-engine/`, außer `ext:` (außerhalb des Crates).

| WP | Create | Modify | Delete | Depends on |
|---|---|---|---|---|
| WP-01 | `tests/wp01_recovery_delete_classification.rs`; `tests/wp01_recovery_fail_closed.rs`; `tests/wp01_lost_update_on_compensation.rs`; `tests/wp01_update_restore_on_index_failure.rs`; `tests/wp01_tenant_intent_recovery.rs` | – | – | – |
| WP-02 | `src/tx_alloc.rs`; `src/transaction/recovery.rs`; `tests/fixtures/intent_v1_pending.json` | `src/lib.rs`; `src/collection/mod.rs`; `src/collection/tx.rs`; `src/collection/maintenance.rs`; `src/contextra_impl/collections.rs`; `src/contextra_impl/lifecycle.rs`; `src/transaction/intent.rs`; `src/transaction/mod.rs`; `Cargo.toml` | – | – |
| WP-03 | – | `src/transaction/recovery.rs`; `src/transaction/cleanup.rs`; `src/transaction/mod.rs`; `src/contextra_impl/lifecycle.rs`; `src/collection/maintenance.rs` | – | WP-01, WP-02 |
| WP-04 | – | `src/transaction/db_transaction.rs`; `src/transaction/db_transaction_rollback.rs`; `src/transaction/db_transaction_commit.rs` | – | WP-02 |
| WP-05 | `src/transaction/finalize.rs` | `src/transaction/db_transaction_commit.rs`; `src/transaction/mod.rs`; `src/collection/crud/insert.rs`; `src/collection/crud/update.rs`; `src/collection/crud/delete.rs` | `src/transaction/compensating_actions.rs` | WP-01, WP-03, WP-04 |
| WP-06 | `tests/wp06_tenant_reconcile.rs` | `src/transaction/recovery.rs`; `src/contextra_impl/lifecycle.rs`; `src/contextra_impl/collections.rs` | – | WP-03 |
| WP-07 | `tests/wp07_drop_erase_journal.rs` | `src/contextra_impl/collections.rs`; `src/erasure/api.rs`; `src/erasure/registry.rs`; `src/collection/maintenance.rs` | – | WP-03, WP-06 |
| WP-08 | `tests/wp08_worker_lifecycle.rs` | `src/contextra_impl/collections.rs`; `src/background_workers/expiry_workers.rs`; `src/background_workers/mod.rs` | – | WP-07 |
| WP-09 | – | `Cargo.toml`; `src/lib.rs`; `src/tx_alloc.rs`; `src/collection/mod.rs`; `src/transaction/mod.rs`; `AGENTS.md`; `ext:capabilities.toml`; `ext:docs/SPEC.md` | – | WP-05, WP-08 |
| WP-10 | `tests/wp10_store_commit_count.rs`; `ext:benchmarks/contextra-bench/benches/engine_commit.rs` | – | – | WP-05 |
| WP-11 | – | `src/transaction/db_transaction.rs`; `src/transaction/db_transaction_commit.rs`; `src/transaction/recovery.rs`; `src/contextra_impl/lifecycle.rs`; `src/contextra_impl/collections.rs`; `src/collection/maintenance.rs` | – | WP-09, WP-10 |
| WP-12 | `tests/wp12_lock_hierarchy.rs`; `tests/wp12_send_sync.rs` | – | – | WP-01 |

Graph (`A → B` = A unblocks B): `WP-01 → {WP-03, WP-05, WP-12}`; `WP-02 → {WP-03, WP-04}`; `WP-03 → {WP-05, WP-06, WP-07}`; `WP-04 → WP-05`; `WP-06 → WP-07 → WP-08`; `{WP-05, WP-08} → WP-09`; `WP-05 → WP-10`; `{WP-09, WP-10} → WP-11`.
Parallel startbar: `WP-01`, `WP-02`. Danach parallel: `{WP-03, WP-04, WP-12}`; danach `{WP-05, WP-06}` (disjunkt); `WP-10` ∥ `WP-07/08`.
Empfohlene Start-Reihenfolge: **WP-01 → WP-02 → WP-03 → WP-04 → WP-05 → WP-06 → WP-07 → WP-08 → WP-09 → WP-10 → WP-11**, `WP-12` jederzeit nach `WP-01`.
Externe Blocker: `B-01` (Index-Port nicht idempotent, `contextra-{vector,text,graph}`, `OQ-02`), `B-02` (kein typisierter `DurabilityOutcomeUnknown` in `contextra-ports/store`; Fallback in WP-05 Schritt 1), `B-03` (`ext:`-Änderungen an `capabilities.toml`/`docs/SPEC.md` brauchen Erratum in `docs/SPEC.md` Anhang A, Root-Regel 1), `B-04` (Erase-Journal-Zustand `Dropping→Sealed→Removed` evtl. nicht im `ErasureKernel`-Port abbildbar, `contextra-ports`; Fallback in WP-07).

## 3. Arbeitspakete

### WP-01 Charakterisierungstests (rot zuerst)
1. **Ziel:** Befunde S-01…S-05 reproduzierbar belegen. `DEC-02`, `DEC-03`, `DEC-10`.
2. **Scope:** Create 5 Testdateien (Tabelle §2). Out-of-Scope: jeglicher `src/`-Code. Wiederverwendung `tests/tx_fault_injection.rs`, `tests/engine_commit_crash_points.rs`, `tests/tx_recovery_and_erasure.rs`, `contextra-testkit` (Fault-Injection/Latch).
3. **Depends on:** –. **Unblocks:** WP-03, WP-05, WP-12.
4. **Schritte:** (a) `delete_classification`: Daten-Tx für Delete committen, Intent `Pending{stages_completed:0}` simulieren (direkter `storage.put` auf Intent-Key + Neustart); erwarten: Delete angewendet, Intent nicht `Aborted`. (b) `fail_closed`: Fault-Injection lässt `storage.get` im Open-Recovery fehlschlagen ⇒ Open muss `Err` liefern; zusätzlich korrupter Intent-JSON ⇒ `Err`. (c) `lost_update`: Commit A scheitert im Text-Commit nach Daten-Commit; Commit B auf denselben Schlüssel dazwischen ⇒ Wert von B bleibt. (d) `update_restore`: Update eines bestehenden Dokuments, Text-Commit scheitert ⇒ Dokument in KV/HNSW/Text/Graph im **alten** Zustand. (e) `tenant_intent_recovery`: Pending-Intent in `collection_for_tenant`-Namespace, Crash, Neustart ⇒ Intent reconciled (belegt/widerlegt N-2). Edge: Intent für nicht mehr existierende Collection; leerer `doc_ids`; Legacy-`b"pending"`-Wert.
5. **Gate:** Tests kompilieren und sind **rot am HEAD** (erwartete Assertion-Fehler dokumentiert im PR); `cargo clippy -p contextra-engine --all-targets -- -D warnings`; keine `#[ignore]` ohne Ticket. Ergebnis (e) entscheidet Priorität von WP-06 (rot ⇒ P0 bestätigt; grün ⇒ DEC-10 auf P1 senken, STATUS vermerken).

### WP-02 Basis: `TxAllocator`, Intent v2, Feature-Flag
1. **Ziel:** Gemeinsame Basistypen vor allen parallelen Änderungen. `DEC-01`, `DEC-04`, `DEC-05`, `OQ-01`.
2. **Scope:** Create `src/tx_alloc.rs` (`TxAllocator`, `CommitRuntime`), `src/transaction/recovery.rs` (leerer Rahmen: `pub(crate) async fn reconcile_intents` mit `todo`-freiem Stub `Ok(0)`). Modify: `lib.rs` (`mod tx_alloc;`, `Contextra.next_tx: TxAllocator`), `collection/mod.rs` (Feld `next_tx: TxAllocator`, `with_commit_runtime`; **`pub`-Konstruktoren `new`/`with_hnsw` behalten `next_tx: Arc<AtomicU64>`**, wrappen intern per `TxAllocator::from_shared`), `collection/tx.rs`, `collection/maintenance.rs` (`next_tx.load` ⇒ `peek()`), `contextra_impl/collections.rs` (`allocate_tx` delegiert), `contextra_impl/lifecycle.rs` (nur Allocator-Initialisierung), `transaction/intent.rs` (`DocOp`, Felder `ops`,`data_tx`,`format` mit `#[serde(default)]`), `transaction/mod.rs` (`mod recovery;`), `Cargo.toml` (Feature `commit-v2 = []`). Out-of-Scope: Migration der rohen `fetch_add`-Aufrufer (WP-03/04/05).
3. **Depends on:** –. **Unblocks:** WP-03, WP-04.
4. **Schritte:** `TxAllocator::alloc` per `fetch_update` (CAS, `AcqRel/Acquire`), bei `id > MAX_COLLECTION_SEQUENCE` Fehler **ohne** Zähler zu erhöhen; Kompatibilitäts-Shims `#[doc(hidden)] pub(crate) fn fetch_add/load/legacy_atomic(&self)->&AtomicU64/legacy_arc(&self)->Arc<AtomicU64>` für noch nicht migrierte Aufrufer (`cleanup.rs`, `compensating_actions.rs`, `db_transaction_commit.rs`, `Collection::new`-Aufrufe in `collections.rs`; Entfernung WP-09); `CommitIntent` Roundtrip-Test (alt→neu, neu→alt-ignorierend); Fixture alter Intent-JSONs unter `tests/fixtures/` (Create, ergänzt Tabelle: gehört zu WP-02); `OQ-01` klären: Store-Code `lsm/commit.rs` lesen, Ergebnis in `SPEC.md` §8 eintragen; Default bleibt Collection-Sequenz. Edge: Überlauf bei `u64::MAX`, parallele `alloc` (Loom nicht nötig, CAS-Test mit 8 Threads).
5. **Gate:** `cargo test -p contextra-engine --locked`; alte Intent-Fixtures deserialisieren; `cargo check --workspace --locked`; Unit-Test „Erschöpfung erhöht Zähler nicht"; `cargo clippy … -D warnings`.

### WP-03 Eine Recovery-Funktion, fail-closed, Open-Reihenfolge
1. **Ziel:** S-01, S-02, S-04. `DEC-02`, `DEC-03`, `DEC-11`, `OQ-06`.
2. **Scope:** Modify `transaction/recovery.rs` (Implementierung `reconcile_intents`, `pub(crate) async fn apply_ops` — **einzige** Index-Anwendungsfunktion, wird von WP-05 `finalize` wiederverwendet), `transaction/cleanup.rs` (`recover_pending_intents` ⇒ dünner Delegierer oder Entfernung aus `pub use`; `cleanup_orphaned_consolidation_intents` bleibt), `transaction/mod.rs`, `contextra_impl/lifecycle.rs` (Reihenfolge §4.3; `repair_on_open` delegiert; `scan_pending_intents` entfällt; Fehler propagieren statt `unwrap_or_default`), `collection/maintenance.rs` (`recover_pending_transaction_intents` entfällt, `repair_internal` ruft `reconcile` für diese Collection). Out-of-Scope: Tenant-Namespaces (WP-06), Commit-Pfad.
3. **Depends on:** WP-01, WP-02. **Unblocks:** WP-05, WP-06, WP-07.
4. **Schritte:** (1) Intent-Key-Parser zentral (`parse_intent_key(&[u8]) -> Result<(CollectionRef, TxId)>`) für Default (`__tx_intent:`) und `__col:<name>:\x00\x03`. (2) Regel SPEC §4.2 implementieren; Legacy ⇒ `Failed` + `Collection::repair`. (3) Intent erst nach erfolgreicher `apply_ops` auf `Committed`. (4) `OQ-06`: Test, ob `load_index()` HNSW vollständig aus KV baut; Ergebnis in SPEC. (5) `pub use transaction::recover_pending_intents` bleibt als `#[deprecated]`-Wrapper (T2-Kompatibilität) bis WP-09. (6) Fehlertext nennt Collection + Intent-Key. Edge: Intent für gelöschte Collection ⇒ Intent `Failed` ohne Open-Abbruch **nur wenn** Collection im Erase-Journal `Sealed` (sonst `Err`); Konsolidierungs-Intent mit fehlendem Ziel ⇒ löschen; zwei Intents auf dasselbe Doc ⇒ Anwendung in `data_tx`-Reihenfolge; Timeout 30 s ⇒ `Err`.
5. **Gate:** WP-01 (a),(b) grün; Property-Test (proptest): zufällige Folge Insert/Update/Delete × Crash an jedem `crash_point` (Muster `engine_commit_crash_points.rs`) ⇒ nach Recovery KV = Modell und Indizes = KV; Fault-VFS lässt Lesen/Parsen/Schreiben einzeln scheitern ⇒ immer `Err`; bestehende `engine_recovery_crash_windows.rs`, `commit_crash_consistency.rs`, `invariant_durability.rs`, `tx_recovery_and_erasure.rs` grün; `rg 'unwrap_or\(None\)|unwrap_or_default\(\)' src/contextra_impl/lifecycle.rs src/transaction src/collection/maintenance.rs` ohne Recovery-Treffer; clippy.

### WP-04 Staging-Härtung
1. **Ziel:** S-09, S-08 (Teil). `DEC-06`, `DEC-07` (Staging-Seite).
2. **Scope:** Modify `transaction/db_transaction.rs` (Felder `staged_*` auf `parking_lot::Mutex`; neue `pub(crate) fn record_doc_op(&self, DocId, DocOp)`, `pub(crate) fn take_staging(&self) -> Staged` als einzelne Entnahme), `transaction/db_transaction_rollback.rs` (`next_tx` roh ⇒ Allocator, Poison-Handling entfällt). Out-of-Scope: Commit-Pfad (`db_transaction_commit.rs` bleibt bis WP-05 auf `std`-API kompatibel — **Achtung:** Typwechsel bricht dessen `lock()`-Matches; daher in WP-04 `take_staging` bereitstellen und `db_transaction_commit.rs` **minimal** mitziehen ⇒ Datei gehört zusätzlich zu WP-04).
   *Konsequenz (Disjunktheitskorrektur):* `db_transaction_commit.rs` liegt in WP-04 **und** WP-05; WP-04 → WP-05 (Kette) ⇒ zulässig. Tabelle §2 ergänzt `src/transaction/db_transaction_commit.rs` in WP-04 `Modify`.
3. **Depends on:** WP-02. **Unblocks:** WP-05.
4. **Schritte:** Typwechsel; alle 14 `match lock() { Err(p)=>p.into_inner() }` entfernen; `take_staging` entnimmt alle Felder atomar in fester Reihenfolge; `DbTransaction` bleibt `!Clone`. Edge: Staging-Closure mit Panic ⇒ Test erwartet, dass **kein** partielles Staging angewendet wird (Commit liefert `Err`, `committed==false`); Drop ohne Commit/Rollback ⇒ Staging verworfen.
5. **Gate:** `transaction/tests.rs` + `multi_index_transaction.rs` grün; neuer Panic-Test; `rg 'into_inner\(\)' src/transaction` ohne Poison-Treffer; clippy (`await_holding_lock` deny).

### WP-05 Commit v2: ein Commitpunkt, detached Finalisierung, Kompensation entfernt
1. **Ziel:** S-03, S-06, S-07, S-10, S-11, S-13. `DEC-01`, `DEC-04`, `DEC-07`, `DEC-08`, `DEC-15`, `OQ-02`, `OQ-03`, `OQ-05`, `B-01`, `B-02`.
2. **Scope:** Create `transaction/finalize.rs`. Modify `db_transaction_commit.rs`, `transaction/mod.rs` (Exports `Compensate*`, `CommitLedger`, `CompensatingAction`, `RollbackStagedAction` entfernen), `collection/crud/{insert,update,delete}.rs` (`record_doc_op`; Guard `kv_locks` bis nach `commit().await`). Delete `transaction/compensating_actions.rs`. Out-of-Scope: Recovery-Logik (nur Aufruf `recovery::apply_ops`), Tenant-Handling.
3. **Depends on:** WP-01, WP-03, WP-04. **Unblocks:** WP-09, WP-10.
4. **Schritte:** (0) **Port-Idempotenz-Tests** (`OQ-02`) je Index (Doppelaufruf mit gleicher `tx`) ⇒ rot ⇒ `B-01`, WP bleibt hinter Flag. (1) Typisierung: `contextra_store`-Fehler auf `DurabilityOutcomeUnknown` prüfen (`B-02`); fehlt der Typ, gilt **jeder** `storage.commit`-Fehler als „unbekannt" (konservativ: kein Abort, kein Compensate, `Degraded`). (2) `commit_v2`-Zweig: Intent-Put in `self.tx_id` + `storage.commit(self.tx_id)` (1 Batch); Intent-Key aus `namespaced_key(tx,3)`; `data_tx = Some(self.tx_id)`, `ops` aus `record_doc_op`. (3) `finalize` via `collection.commit_runtime.tracker.spawn`; Aufrufer `await`et `JoinHandle`; 3 Versuche (50/100/150 ms, `tokio::time::sleep`, testbar mit `pause()`); `apply_ops` aus WP-03; danach Intent→`Committed` **lazy** (Batch im Hintergrund, Fehler nur Metrik); Fehler ⇒ `Degraded`-Metrik (`metrics_names`) + `warn!`. (4) Hyperedges in `finalize` (`DEC-07`). (5) Semaphore (Default 64) für offene Finalisierungen, Backpressure am Eingang. (6) Altpfad bleibt hinter `not(feature="commit-v2")` mit Interimsfix nur wenn Flag-Default nicht geflippt wird: Pre-Image-Restore bei `Update`, CAS beim LSM-Rollback (`put_if_matches` fehlt? ⇒ Fehler `CompensationConflict`), `CompensateGraphAction` vor fehlschlagbarem Schritt. (7) Modulköpfe `transaction/mod.rs`: Modell A (`DEC-08`). Edge: Abbruch des Aufrufer-Futures direkt nach Commitpunkt; `insert_many` mit 1 024 Docs ⇒ ein Intent mit 1 024 `ops` (Größe prüfen, Split bei >1 MiB [H Limit]); Update desselben Docs parallel (Guard bis Ende `commit`); leere Tx (kein Staging) ⇒ kein Intent.
5. **Gate:** WP-01 (c),(d) grün; Store-Commits je `insert` = 1 (`WP-10`-Zähler, heute 4); Cancel-Test: `tokio::select!` bricht nach Commitpunkt ab ⇒ nach `task_tracker.wait()` alle Indizes konsistent; Crash-Matrix `engine_commit_crash_points.rs` erweitert um *vor/nach Commitpunkt*, *mitten in Finalisierung*, *vor lazy-Marker*; `engine_recovery_crash_windows.rs`, `commit_crash_consistency.rs`, `invariant_durability.rs`, `collection_differential_oracle.rs` grün (Differenztest erweitert um Fehlerinjektion je Index-Commit); `loom`-Target kompiliert (`RUSTFLAGS="--cfg loom"`); `cargo test --all-features`; `rg 'index\.delete|remove_entity' src/transaction` ohne Fehlerpfad-Treffer; clippy.

### WP-06 Tenant-Recovery und Open-Pfade
1. **Ziel:** S-05. `DEC-10`.
2. **Scope:** Modify `transaction/recovery.rs` (Tenant-Iteration über `t:`-Prefix), `contextra_impl/lifecycle.rs` (`initialize_collections` bei `Required`), `contextra_impl/collections.rs` (`collection_with_language_and_tenant`: Reconcile beim ersten Handle-Open je `(tenant,name)`). Create `tests/wp06_tenant_reconcile.rs`.
3. **Depends on:** WP-03. **Unblocks:** WP-07.
4. **Schritte:** Tenant-Ids aus Prefix-Scan `t:<id>:__col_idx:` ableiten (Parser-Test gegen `tenant_codec`-Format); je Tenant `TenantScopedStorage` + `reconcile_intents`; Open-Zeitbudget messen (Tenants × Pending-Intents). Edge: `TenantPolicy::Required` ohne Default-Collection; Tenant-Id mit Ziffern > `u32`; Cross-Tenant-Leck (Reconcile von A darf B nicht berühren — Test an `invariant_tenant_isolation.rs` anlehnen).
5. **Gate:** WP-01 (e) grün; `invariant_tenant_isolation.rs`, `tenant_policy_required.rs`, `tenant_index_persistence_reload.rs`, `collection_tenant_isolation_veto_f10.rs` grün; clippy.

### WP-07 Drop-/Erase-Semantik
1. **Ziel:** S-12. `DEC-09`.
2. **Scope:** Modify `contextra_impl/collections.rs` (`drop_collection_with_erasure`: Cache-Entfernung und Gate in einer Sektion; Registry-Entfernung journalisiert statt `task_tracker.spawn`), `erasure/api.rs`, `erasure/registry.rs` (Zustand `Dropping→Sealed→Removed`), `collection/maintenance.rs` (`Collection::drop_collection` `#[deprecated]`). Create `tests/wp07_drop_erase_journal.rs`.
3. **Depends on:** WP-03, WP-06. **Unblocks:** WP-08.
4. **Schritte:** Journal im bestehenden Erase-Journal (Kernel-Port, extern) — falls Port keinen Platz bietet ⇒ `B-04` (Erweiterung `contextra-ports::ErasureKernel`), Fallback: Registry-Entfernung beim Open anhand `Sealed`-Jobs nachholen (idempotent). Fehler von `wait_completed` ⇒ Registrierung bleibt, Diagnose zeigt `Degraded`. Test `test_tenant_drop_collection_invalidates_cache_and_clears_data` (Facade-Ebene, `contextra`) wartet auf `wait_completed` vor Neuanlegen. Edge: Crash zwischen `Gated` und `Removed`; zweiter `drop` derselben Collection; `default` ⇒ weiterhin `invalid_input`.
5. **Gate:** neuer Crash-Test (Journal wird fortgesetzt); `tx_recovery_and_erasure.rs`, `tenant_collection_handle_sharing.rs` grün; `cargo check --workspace --locked` (Deprecation-Warnung `-D warnings` im Workspace prüfen); kein `#[ignore]` ohne Ticket.

### WP-08 Worker-Lebenszyklus
1. **Ziel:** S-14, untracked Tasks. `DEC-16`.
2. **Scope:** Modify `contextra_impl/collections.rs` (ein Worker je `(tenant,name)`), `background_workers/expiry_workers.rs`, `background_workers/mod.rs`. Create `tests/wp08_worker_lifecycle.rs`.
3. **Depends on:** WP-07.
4. **Schritte:** Duplikat entfernen; Kind-`CancellationToken` je Collection, beim Drop/Erase gecancelt; `Contextra` hält `JoinHandle`s im `TaskTracker` (bereits `spawn(async{handle.await})`: Doppel-Spawn-Wrapper prüfen, ob nötig); Fehlerzähler statt `warn` allein (Metrik). Edge: Worker läuft während `drop_collection`; Shutdown während Tick; `expiry_reaper_interval=0` [H: Verhalten ungeprüft ⇒ Test].
5. **Gate:** Test zählt Worker-Starts (genau 1); `decay_and_expiry.rs`, `metrics_instrumentation.rs` grün; Feature-Matrix: `--no-default-features`, `--all-features`, je einzeln `background-maintenance`, `entity-extraction`, `reranking`, `auto-extraction-opt-out`; clippy.

### WP-09 Manifest- und Doku-Hygiene
1. **Ziel:** S-15, S-16 (Doku), S-11 (Doku). `DEC-08`, `DEC-13`, `DEC-14`, `DEC-12`.
2. **Scope:** Modify `Cargo.toml` (6 Deps + Feature `edge-reinforcement-learning` entfernen; `commit-v2` Default-Entscheidung), `src/lib.rs` (FILE-CONTEXT Lock-Hierarchie nach `DEC-14`, Re-Export-Liste), `src/tx_alloc.rs` (Shims entfernen ⇒ `rg 'next_tx\.fetch_add' src` = 0), `src/collection/mod.rs` (Lock-Doku), `src/transaction/mod.rs` (Modulkopf), `AGENTS.md` (Crate; nur Abschnitt „Bekannte Befunde"), `ext:capabilities.toml` (Engine-Beschreibung/Capabilities auf Ist), `ext:docs/SPEC.md` (Erratum Anhang A, `B-03`).
3. **Depends on:** WP-05, WP-08. **Unblocks:** WP-11.
4. **Schritte:** Vor Entfernung jeder Dep `cargo tree -p contextra-engine -i <dep>` und `cargo check --workspace --locked`; `Cargo.lock` mit `--locked` prüfen (Lock-Datei ändert sich ⇒ im PR); `deny.toml`-Lauf falls `cargo deny` verfügbar [H]; Flag-Flip `commit-v2` ⇒ Default an **nur** wenn WP-05/10-Gates grün und `B-01` offen = nein; Flag-Entfernung erst im Folge-Release (`STATUS.md` F-01).
5. **Gate:** `cargo check --workspace --locked`; `cargo test -p contextra-engine --all-features --locked`; `rg 'next_tx\.fetch_add' crates/contextra-engine/src` = 0; Doku-Konsistenzcheck (`API.md`/`SPEC.md`/`PLAN.md`/`STATUS.md` synchron, `AGENTS.md` §Sync).

### WP-10 Messvalidität (Store-Commits je User-Commit)
1. **Ziel:** S-19, S-21. `DEC-01`.
2. **Scope:** Create `tests/wp10_store_commit_count.rs`, `ext:benchmarks/contextra-bench/benches/engine_commit.rs`. Out-of-Scope: Zielwerte für Durchsatz (erst nach gültiger Basismessung; letzter Lauf laut `docs/` hatte Swap-Gate-Fehler — nicht erneut verifiziert).
3. **Depends on:** WP-05.
4. **Schritte:** Zähler über Fault-VFS/Store-Wrapper (Primärmetrik: `storage.commit`-Aufrufe und fsyncs je `insert`/`insert_many(1/16/256/1024)`), Setup außerhalb der Messschleife; Bench `engine_insert_single`, `engine_insert_many`, `engine_commit_fsync_count`.
5. **Gate:** Test: `insert` ⇒ genau 1 Store-Commit (v2) / 4 (Alt, dokumentiert); Bench kompiliert (`cargo bench --no-run -p contextra-bench`); keine Baseline-Änderung ohne Begründung (Root-Regel 6).

### WP-11 Panic-Ratchet (nur nach Kettenende)
1. **Ziel:** S-18.
2. **Scope:** Modify nur Nicht-Test-Code in `db_transaction.rs`, `db_transaction_commit.rs`, `recovery.rs`, `lifecycle.rs`, `collections.rs`, `maintenance.rs` (Panic-dichteste Pfade zuerst). Out-of-Scope: Verhalten ändern.
3. **Depends on:** WP-09, WP-10.
4. **Schritte:** Messung vorher: `cargo clippy -p contextra-engine --lib -- -W clippy::unwrap_used -W clippy::expect_used -W clippy::panic` (nur Nicht-Test); Treffer in Fehlerpfade (`Result`) überführen; Ratchet-Wert in `STATUS.md` festhalten.
5. **Gate:** Anzahl Treffer strikt kleiner als Vorwert; alle Tests grün; clippy.

### WP-12 Lock-Hierarchie- und `Send/Sync`-Verifikation
1. **Ziel:** S-16, S-17. `DEC-14`, `OQ-04`.
2. **Scope:** Create `tests/wp12_lock_hierarchy.rs`, `tests/wp12_send_sync.rs`. Out-of-Scope: Codeänderung (Befunde ⇒ neues `WP`).
3. **Depends on:** WP-01.
4. **Schritte:** Test mit `tokio::time::timeout`: parallel `Collection::repair()` (hält `consolidation_guard`) × `insert`/`insert_many` (hält `kv_locks`) auf überlappenden Keys ⇒ kein Hang; Loom-Modell für `KvKeyLocks::lock_many_sorted` (Erweiterung von `kv_lock_send_and_ordering.rs` nur als **neue** Datei); statische Asserts `fn assert_send_sync<T: Send+Sync>()` für `Contextra`, `Collection<LsmStorage>`, `Arc<Collection<…>>`, Futures von `insert`, `commit`, `search`.
5. **Gate:** Tests grün oder dokumentierter Befund ⇒ neues `WP` (nächste freie ID) und `S-xx` in `PLAN.md`+`STATUS.md`; `RUSTFLAGS="--cfg loom" cargo test -p contextra-engine --test wp12_lock_hierarchy` falls Loom-Variante vorhanden.

## 4. Definition of Done (Crate-Ebene)
1. Alle `WP-01…WP-12` `DONE`; `STATUS.md` ohne `BLOCKED`.
2. Store-Commits je `insert` = 1 (`WP-10`), `commit-v2` Default an, Altpfad entfernt (oder Flag mit Termin `F-01`).
3. Recovery: eine Funktion; kein `unwrap_or(None)`; WP-01-Tests grün; Tenant-Recovery belegt.
4. Keine Kompensation löscht Daten (`INV-E2`); `rg 'next_tx\.fetch_add' crates/contextra-engine/src` = 0 (`INV-E8`).
5. `cargo test -p contextra-engine --locked` **und** `--all-features`, `cargo clippy … -D warnings`, `cargo check --workspace --locked` grün; `API.md`, `SPEC.md`, `PLAN.md`, `STATUS.md` synchron.
