# contextra-engine: Implementierungsspezifikation (Commit-Protokoll, Recovery, Löschsemantik)

**Rolle:** Principal Rust Engineer (Systemprogrammierung, Durability, Concurrency, RAG-Speicherkern)
**Code-Stand:** `120e873be`, Toolchain `1.89.0`
**Scope:** `crates/contextra-engine` (Ring 3): Transaktions-Orchestrierung über LSM, HNSW, Text (BM25) und Graph (CSR), Recovery, Collection-Lifecycle, Löschpfad. Die Store-Ebene (WAL, Group-Commit) steht in `contextra-store-implementierungsspezifikation.md`. Die Engine hängt an deren Semantik (siehe Abschnitt 6).

**Legende:** **[V-Q]** am Quelltext gelesen, nicht ausgeführt · **[V-L]** an Logs/Evidenz verifiziert · **[H]** Hypothese.

**Verifikationsgrenze.** In der Sandbox ist kein `cargo` verfügbar. Nichts wurde kompiliert oder ausgeführt. Code-Skizzen sind Entwurf, kein getesteter Code. Gelesen wurden `transaction/` (Commit, Compensation, Intent, Cleanup), `contextra_impl/lifecycle.rs` (Recovery), `contextra_impl/collections.rs` (Drop), `collection/crud/insert.rs`, `collection/tx.rs`. **Nicht gelesen:** `collection/maintenance.rs` (Konsolidierung), `search/hybrid`, `extraction/`, `export/import`, `background_workers`. Diese Teile stehen als offene Punkte in Abschnitt 9.

**Benchmark-Lage für die Engine [V-L].** Im Lauf `bench-20261129T200542Z-bca05eadf` schlug das Messumgebungs-Gate fehl (Swap in Benutzung). Alle `bench__*`- und `harness_*`-Schritte stehen auf `PENDING`, darunter `harness_scale__10000/20000x768/100000`. Es gibt für die Engine **keine gültige Messung**. Die belegten Schwächen der Engine stammen aus den Testrotfällen und aus Code-Lektüre. Zielwerte unten sind Hypothesen.

---

## 1. Kurzfassung

1. Die Engine nennt ihren Commit „atomar über vier Indizes“, ist es aber nicht. Der Commit macht **vier getrennte, jeweils durable Store-Commits** (Intent, Daten, Stufenmarker, Committed-Marker) und danach nicht-atomare Index-Commits.
2. Das Fehlerkonzept ist **Kompensation nach dem durablen Punkt**. Diese Kompensation ist logisch falsch: Sie schreibt Altwerte blind zurück (überschreibt fremde Commits) und **löscht** Dokumente aus HNSW, Text und Graph, auch wenn es sich um ein Update handelt (Altzustand geht verloren).
3. Die **Recovery ignoriert `stages_completed`** und entscheidet allein über „existiert eines der Dokumente“. Das klassifiziert Deletes und nicht committete Updates falsch, und ein Lesefehler wird als „Dokument fehlt“ behandelt (fail-open). Es gibt zwei Recovery-Implementierungen mit unterschiedlicher Fehlerbehandlung.
4. **Lösung:** ein einziger durabler Commitpunkt (Daten und Intent in **einer** Store-Transaktion), danach nur noch **vorwärtsgerichtete, idempotente** Index-Anwendung. Kompensation entfällt. Recovery wird eine Funktion mit eindeutiger Regel und fail-closed.
5. Die Drop-Semantik (`Erased` beim Wiederanlegen) ist eine Spezifikationsentscheidung, keine Zufallsfehler. Empfehlung: Tombstone bis `Sealed`, danach Generation im Schlüssel.

---

## 2. Verifizierte Befunde [V-Q]

| ID | Schwere | Befund | Beleg |
| --- | --- | --- | --- |
| E-1 | Hoch | Ein Engine-Commit besteht aus **vier** durablen Store-Commits: (a) `CommitIntent::Pending{stage 0}`, (b) die eigentliche Daten-Tx, (c) `Pending{stage 1}`, (d) `Committed`. Jeder verbraucht eine eigene `TxId`. Das sind mindestens vier WAL-Batches je User-Commit, auch für einen einzelnen `insert` | `transaction/db_transaction_commit.rs` Phasen (a) bis (d) |
| E-2 | Hoch | Der Stufenmarker `stages_completed = 1` wird best-effort geschrieben (`if let Ok(..)`, `let _ = commit(..)`). Fehler bleiben unbemerkt | ebd., Abschnitt nach `CompensateLsmAction::new` |
| E-3 | **Blocker** | Recovery ignoriert `stages_completed`. Regel: Intent wird `Aborted`, wenn **kein** Dokument der `doc_ids` existiert, sonst `Committed`. Falsch für Delete (Daten committed, Dokument weg → `Aborted`), für Update ohne durablen Daten-Commit (Altdokument existiert → `Committed`). Der Intent enthält weder die Daten-`TxId` noch die Operationsart je Dokument | `contextra_impl/lifecycle.rs` (`repair_on_open`), `transaction/cleanup.rs:52-131` |
| E-4 | Hoch | Fail-open: `repair_on_open` nutzt `col.storage.get(..).await.unwrap_or(None)`. Ein I/O-Fehler wird als „Dokument fehlt“ gelesen und kann einen committeten Intent auf `Aborted` setzen. `cleanup.rs` nutzt dagegen `?` (bricht ab). Zwei Implementierungen, zwei Fehlerregeln | `lifecycle.rs` (Schleife über `doc_ids`), `cleanup.rs:102` |
| E-5 | **Blocker** | `CompensateLsmAction` schreibt Pre-Images per `storage.put(rollback_tx, ..)` **ohne** Versionsprüfung. Hat zwischen Daten-Commit und Kompensation ein anderer Commit dieselben Schlüssel geändert, wird er überschrieben (Lost Update). Zusätzlich war der Zwischenzustand für Leser sichtbar (Dirty Read eines später abgebrochenen Commits) | `transaction/compensating_actions.rs` (`CompensateLsmAction::execute`) |
| E-6 | **Blocker** | `CompensateHnswAction`, `CompensateTextAction`, `CompensateGraphAction` **löschen** das Dokument aus dem Index (`index.delete`, `remove_entity`). Bei einem Update stellt das den Altzustand nicht wieder her, sondern zerstört ihn. Die LSM-Kompensation stellt das alte KV-Objekt wieder her, der Index kennt es danach nicht mehr | ebd. |
| E-7 | Mittel | `CompensateHnswAction` bekommt `TenantId::try_new(1).unwrap_or_default()` fest übergeben und nutzt den Wert nur für Logging. Die Meldung „tenant boundary validation“ validiert nichts | `db_transaction_commit.rs`, `compensating_actions.rs` |
| E-8 | Mittel | `CompensateGraphAction` wird erst **nach** `graph_index.commit` gepusht. Danach gibt es keinen fehlschlagbaren Schritt mehr, der `execute_rollback` auslöst. Die Aktion ist im Fehlerpfad nie erreichbar | `db_transaction_commit.rs`, Phase (c) |
| E-9 | Mittel | `commit_graph_staged` ruft `insert_hyperedge(hyperedge)` **ohne** `tx_id` und ohne `await` auf. Hyperedges sind sofort sichtbar und weder Teil von Commit noch Rollback | ebd. |
| E-10 | Hoch | Keine Cancel-Sicherheit: Nach dem Daten-Commit folgen mehrere `await`-Punkte (Stufenmarker, Text-, Graph-, HNSW-Commit, Committed-Marker). Wird das Commit-Future abgebrochen (Timeout, Client-Disconnect), bleibt der Zustand zwischen KV und Indizes bis zum nächsten Open inkonsistent. Der `CommitLedger` hat kein `Drop`-Verhalten | `commit_internal` |
| E-11 | Mittel | Staging-Zustand liegt in `std::sync::Mutex` und wird bei Poisoning mit `into_inner()` weiterverwendet (14 Stellen in `commit_internal` und `commit_*_staged`). Nach einem Panic mit halbem Staging läuft der Commit mit unvollständigen Daten weiter. Das widerspricht der im Modulkopf behaupteten Fail-Closed-Invariante | `db_transaction_commit.rs` |
| E-12 | Mittel | Rohe `next_tx.fetch_add(1, ..)` an mindestens fünf Stellen (Commit, Kompensation, Recovery). Sie umgehen die Erschöpfungsprüfung in `allocate_tx()` (`MAX_COLLECTION_SEQUENCE`). Mit vier Ids je Commit (E-1) wird der Bereich viermal schneller verbraucht | `collection/tx.rs:27`, `db_transaction_commit.rs`, `compensating_actions.rs`, `lifecycle.rs`, `cleanup.rs` |
| E-13 | Mittel | Sichtbarkeit: Die Daten-Tx ist für Leser sichtbar, bevor die Indizes committet sind. KV-Lesen findet das Dokument, Suche (HNSW/BM25/Graph) noch nicht. Die Behauptung „atomically across all 4 indices“ gilt nur für den Aufrufer nach Rückkehr von `commit()` | `commit_internal`, Reihenfolge der Phasen |
| E-14 | Mittel | `drop_collection_with_erasure`: Die Bereinigung der Layer-Registrierung läuft als losgelöster Task (`task_tracker.spawn`). Liefert `wait_completed` einen Fehler, wird der Eintrag nie entfernt. Ein Crash verliert den Task. Ein Neuanlegen unter demselben Namen trifft danach auf das Gate (`Erased`) | `contextra_impl/collections.rs:~325-352` |
| E-15 | Niedrig | In Produktionscode stehen laut grober Suche noch rund 59 Treffer für `unwrap()/expect(/panic!/unreachable!` (Test- und Inline-Testmodule nicht sauber ausgeschlossen). Der Messbericht nennt 445 Panic-Stellen für den Crate, vermutlich inklusive Tests | `rg`-Suche, Zahl ungenau |

### Einordnung der drei Rotfälle (Engine/Facade)

| Test | Befund im Code | Einordnung |
| --- | --- | --- |
| `test_tenant_drop_collection_invalidates_cache_and_clears_data` (`Error: Erased`) | `drop_collection` ruft `erase(Collection, Gated)` und entfernt danach den Cache-Eintrag (E-14). `collection_for_tenant` mit demselben Namen trifft auf das Gate | **Spezifikationsentscheidung** D-E2, kein Zufallsfehler |
| `test_tdel_1_canary_…` | Im Repo bereits durch `…_erased_after_erase_purged` ersetzt (laut vorliegender Stabilisierungsspezifikation) | Testvertrag, kein Engine-Fix |
| `test_tdel_3_proof_verification_fails_with_invalid_key` | Test prüft laut Bericht keinen Proof | Testfehler |

---

## 3. Systemdesign: Invarianten

- **INV-E1 (Ein durabler Commitpunkt):** Der Commit einer User-Transaktion ist durabel, genau dann wenn **eine** Store-Transaktion (Daten **und** `CommitIntent`) committet ist. Davor existiert nichts Durables, danach ist der Commit endgültig.
- **INV-E2 (Vorwärts statt Kompensation):** Nach dem Commitpunkt wird nie zurückgerollt. Fehler bei der Index-Anwendung führen zu Wiederholung und notfalls zum Zustand `Degraded` mit Repair, nie zu einem Löschen von Daten.
- **INV-E3 (Unbekanntes Ergebnis ist kein Abbruch):** Liefert der Store `DurabilityOutcomeUnknown`, führt die Engine **weder** Kompensation noch `Aborted`-Marker aus. Der Commit-Aufrufer erhält denselben Fehler, die Collection geht in `Degraded` und die Recovery entscheidet beim Reopen.
- **INV-E4 (Idempotente Index-Anwendung):** Jede Index-Operation (`upsert(doc, version)`, `delete(doc, version)`) ist idempotent und trägt die Daten-`TxId`. Wiederholung und Recovery erzeugen dasselbe Ergebnis.
- **INV-E5 (Recovery ist deterministisch und fail-closed):** Eine Funktion, eine Regel. Lese- und Deserialisierungsfehler führen zu Fehler und `Failed`-Zustand, nie zu einer stillen Annahme „fehlt“.
- **INV-E6 (Cancel-Sicherheit):** Nach dem Commitpunkt läuft die Finalisierung in einem von `task_tracker` verwalteten Task weiter, auch wenn das Aufrufer-Future abgebrochen wird.
- **INV-E7 (Keine unprotokollierten Mutationen):** Jede Index-Mutation hängt an einer `TxId` und wird vom Commit oder Rollback erfasst (Hyperedges eingeschlossen).
- **INV-E8 (Ids zentral):** Alle `TxId`s kommen aus einer Funktion mit Erschöpfungsprüfung.

---

## 4. Soll-Protokoll

### 4.1 Ablauf eines Commits

1. **Vorbereitung (fallible, nicht durabel):** Embedding, Analyse, Validierung, Staging in den Indizes. Fehler hier lösen nur `RollbackStaged` aus. Kein Store-Zustand, keine Kompensation.
2. **Commitpunkt:** **eine** Store-Transaktion mit Datenschreibungen und dem Intent `CommitIntent::Pending { v: 2, data_tx, ops: [(DocId, DocOp)], … }`. Ein WAL-Batch, ein fsync.
3. **Finalisierung (vorwärts, idempotent):** Text-, Graph-, HNSW-Commit mit `data_tx`. Bei Fehler begrenzte Wiederholung. Danach `Degraded`, Intent bleibt `Pending`, Repair holt es nach.
4. **Aufräumen:** `Committed`-Marker bzw. Löschen des Intents **lazy** in einem Hintergrund-Batch. Er ist nicht Teil des Commit-Pfads und für die Korrektheit nicht nötig.

```rust
pub enum DocOp { Insert, Update, Delete }

pub enum CommitIntent {
    Pending {
        doc_ids: Arc<Vec<DocId>>,           // bleibt für Alt-Reader
        #[serde(default)] ops: Vec<(DocId, DocOp)>,
        #[serde(default)] data_tx: Option<TxId>,
        #[serde(default)] has_text: bool,
        #[serde(default)] has_graph: bool,
        #[serde(default)] stages_completed: u8,   // nur Legacy
        #[serde(default)] format: u8,             // 0 = Legacy, 2 = neu
    },
    Committed, Aborted, Consolidation { /* unverändert */ }, Failed { reason: String },
}
```

Das Format bleibt abwärtskompatibel (`serde(default)`). Es entsteht keine neue Dateistruktur im WAL, nur ein erweiterter Wert im Intent-Schlüssel.

### 4.2 Recovery-Regel (eine Funktion)

```text
für jeden Intent im Zustand Pending, Format 2:
    der Intent ist durabel => die Daten-Tx ist durabel (gleiche Store-Tx)
    => Indizes für jede Operation idempotent nachziehen (Repair),
       danach Committed markieren.
für Format 0 (Legacy):
    stages_completed == 0  -> Aborted, wenn keine der Daten in der Store-Sicht auftaucht (Existenz je DocOp unbekannt):
                              konservativ Failed markieren und Repair mit voller Neuaufnahme der Collection auslösen
    stages_completed >= 1  -> wie Format 2
Lese-/Parse-Fehler an irgendeiner Stelle -> Collection Failed, Open schlägt mit klarer Meldung fehl.
```

Der Legacy-Zweig ist bewusst konservativ: Ohne `ops` und `data_tx` lässt sich ein Delete nicht von einem nie committeten Update unterscheiden. Statt zu raten, geht die Engine in den Repair-Pfad, der die Indizes aus dem KV-Stand neu aufbaut.

### 4.3 Sichtbarkeit (Entscheidung D-E1)

- **Option A (empfohlen):** Dokumentiertes Modell „KV zuerst, Suche nach Rückkehr von `commit()` konsistent“. Der Aufrufer sieht nach `commit()` alles. Andere Leser können kurzzeitig ein Dokument per KV, aber nicht per Suche sehen. Invariante und Obergrenze werden dokumentiert und getestet.
- Option B: Collection-weite Sichtbarkeitsmarke `index_applied_through`, KV-Reads über den Snapshot bis zu dieser Marke. Strenger, berührt aber die Store-Snapshot-Logik (`last_committed_tx`) und erhöht das Risiko.

### 4.4 Cancel-Sicherheit

```rust
// nach dem Commitpunkt
let fin = self.collection.task_tracker.spawn(finalize(ctx));   // läuft auch bei Abbruch des Aufrufers
fin.await.map_err(...)?                                         // Aufrufer wartet, ist aber nicht der Eigentümer
```

`finalize` besitzt alles, was es braucht (Clone der Collection, `Arc` der doc_ids, `data_tx`). Beim Shutdown wartet `task_tracker.wait()` darauf.

---

## 5. Pakete

| Phase | Paket | Inhalt | Risiko | Abhängigkeit |
| --- | --- | --- | --- | --- |
| 0 | WP-E0 | Charakterisierungstests (rot) für E-3, E-4, E-5, E-6 | gering | – |
| 1 | WP-E1 | Intent-Format v2, **eine** Recovery-Funktion, fail-closed | mittel | E0 |
| 1 | WP-E4a | Poisoning fail-closed (E-11), Hyperedge mit Tx (E-9) | gering | – |
| 1 | WP-E5 | Zentrale `TxId`-Vergabe (E-12) | gering | – |
| 2 | WP-E2 | Ein Commitpunkt, vorwärtsgerichtete Finalisierung, Cancel-Sicherheit | **hoch** | E1, Store WP-S1/S3 |
| 2 | WP-E3 | Kompensation entfernen, Interimsfix falls E2 verschoben | mittel | E2 |
| 3 | WP-E6 | Drop-/Erase-Semantik (Tombstone, Generation, journalisierte Registry) | mittel | Entscheidung D-E2 |
| 3 | WP-E7 | Engine-Benchmarks und Messvalidität | gering | Runner-Gate (WP-6 der Stabilisierungsspezifikation) |
| 4 | WP-E8 | Panic-Fläche, Lints, Doku | gering | – |

Jeder PR enthält einen Test, der ohne den Fix rot ist (roter Commit zuerst).

### WP-E0 Charakterisierungstests (vor jedem Fix)

1. **E-3:** Intent `Pending` mit einem Delete, dessen Daten-Tx committet ist. Nach Neustart erwartet der Test `Committed`/Delete angewendet. Heute: `Aborted`.
2. **E-4:** Fault-VFS lässt `storage.get` im Recovery fehlschlagen. Erwartung: Open scheitert mit Fehler. Heute: Intent wird stillschweigend entschieden.
3. **E-5:** Zwei Commits auf denselben Schlüssel; der erste scheitert beim Text-Commit. Erwartung: Wert des zweiten bleibt. Heute: wird mit dem Pre-Image überschrieben.
4. **E-6:** Update eines vorhandenen Dokuments, Text-Commit schlägt fehl. Erwartung: Dokument ist in HNSW, Text, Graph und KV im **alten** Zustand vorhanden. Heute: Index ohne das Dokument.

### WP-E1 Intent v2 und einheitliche Recovery

- `transaction::recover_pending_intents` und `repair_on_open` werden zu **einer** Funktion `reconcile_intents(&self, mode)` in `transaction/recovery.rs`. Beide Aufrufer delegieren.
- Regel aus 4.2. Fehler propagieren, kein `unwrap_or(None)`, kein `unwrap_or_default()` für Serialisierung.
- `Failed { reason }` bleibt erhalten; der Open-Fehler nennt Collection und Intent-Schlüssel.
- **Abnahme:** E0-Tests 1 und 2 grün. Property-Test: zufällige Folge aus Insert/Update/Delete mit Crash an jedem `crash_point` (vorhandenes Muster in `engine_commit_crash_points.rs`); nach Recovery gilt: KV-Stand = Modellstand und alle drei Indizes stimmen mit dem KV überein.

### WP-E2 Ein Commitpunkt und vorwärtsgerichtete Finalisierung

- Daten und `Pending`-Intent in **einer** Store-Transaktion. Phasen (a) und (c) entfallen. Phase (d) wird lazy.
- Staging und alle fehleranfälligen Arbeiten vor dem Commitpunkt (4.1, Schritt 1).
- `finalize` läuft detached (4.4), idempotent (INV-E4), mit begrenzter Wiederholung (z. B. 3 Versuche mit Backoff). Danach `Degraded` plus Metrik.
- Store-Fehler `DurabilityOutcomeUnknown` → INV-E3. Der Match auf Store-Fehler wird typisiert (kein Textvergleich auf `ContextraError::Storage(String)`).
- **Abnahme:** `storage.commit`-Aufrufe je `insert` = 1 im Fault-VFS-Zähler (heute 4). Abbruch des Aufrufer-Futures nach dem Commitpunkt führt zu vollständig angewendeten Indizes. Alle bestehenden Dateien `engine_commit_crash_points.rs`, `engine_recovery_crash_windows.rs`, `commit_crash_consistency.rs`, `invariant_durability.rs` bleiben grün.
- **Feature-Flag** `commit_v2`, Default aus, bis die Crash- und Property-Tests grün sind. Ein Release lang beide Pfade, Intent-Format v2 wird von beiden Recovery-Zweigen verstanden.

### WP-E3 Kompensation ablösen

- Nach WP-E2 sind `CompensateLsmAction`, `CompensateHnswAction`, `CompensateTextAction`, `CompensateGraphAction` und der `CommitLedger` nur noch für den Vor-Commitpunkt-Pfad relevant, dort genügt `RollbackStagedAction`. Die vier Aktionen werden gelöscht.
- **Interimsfix**, falls WP-E2 verschoben wird (klein und separat mergebar):
  1. Index-Kompensation stellt den **Pre-Image** wieder her (Upsert mit Altwert) statt zu löschen; für neue Dokumente (`DocOp::Insert`) bleibt Löschen korrekt.
  2. LSM-Kompensation nur, wenn der aktuelle Wert noch dem eigenen Daten-Commit entspricht (Compare-and-Swap über Version bzw. `put_if_matches`). Sonst Fehler `CompensationConflict` und `Degraded`.
  3. `CompensateGraphAction` vor dem fehlschlagbaren Schritt pushen (E-8) oder streichen.
- **Abnahme:** E0-Tests 3 und 4 grün.

### WP-E4a Poisoning und Hyperedges

- Staging-Zustand von `std::sync::Mutex` auf `parking_lot::Mutex` (kein Poisoning) **oder** bei `Err(Poisoned)` den Commit mit `ContextraError::Transaction` abbrechen. Empfehlung: `parking_lot`, weil der Crate es schon nutzt.
- `insert_hyperedge` bekommt `tx_id`, wird gestaged und im Commit angewendet. Rollback erfasst es.
- **Abnahme:** Test mit Panic im Staging-Closure: Commit liefert Fehler, kein partielles Staging wird angewendet. Test: Hyperedge ist vor `commit()` für andere Leser unsichtbar und nach Rollback nicht vorhanden.

### WP-E5 Zentrale TxId-Vergabe

- Alle `next_tx.fetch_add(..)` außerhalb von `allocate_tx` ersetzen. `next_tx` wird privat.
- Prüfen, ob Intent-Marker interne Ids (`TxId::INTERNAL_BASE`-Bereich im Store) nutzen können, damit sie `advance_visibility` nicht berühren. Der Store publiziert Sichtbarkeit nur für Ids unterhalb von `INTERNAL_BASE` (`lsm/commit.rs`). Ob das für Collection-Intents fachlich richtig ist, wurde nicht geprüft.
- **Abnahme:** `rg 'next_tx\.fetch_add' crates/contextra-engine/src` liefert nur `allocate_tx`.

### WP-E6 Drop- und Erase-Semantik

**Entscheidung D-E2 (vor Umsetzung als ADR):**

- **Option C (Empfehlung für Release):** Ein gelöschter Collection-Name bleibt bis `Sealed` gesperrt. `collection_for_tenant` liefert `Err(Erased)`. Der Test wartet vor dem Neuanlegen auf `wait_completed`.
- Option D: Gate-Schlüssel und Registry-Schlüssel tragen eine `generation`. Der Name ist sofort wiederverwendbar. Berührt `LayerRegistry::collection_key` und das Gate-Modell im Store.

**Unabhängig von der Entscheidung zu beheben (E-14):**

1. Die Entfernung aus `LayerRegistry` wird **journalisiert** statt per losgelöstem Task: Zustand `Dropping → Sealed → Removed` im Erase-Journal. Reopen setzt unfertige Übergänge fort.
2. Bei `wait_completed`-Fehler bleibt die Registrierung bestehen und der Zustand ist über Diagnose sichtbar (`Degraded`), statt still zu bleiben.
3. Zwischen Gate-Setzen und Cache-Entfernung (`drop_collection_with_erasure`, Schritt 3) darf kein neues Handle ausgegeben werden: Cache-Eintrag in derselben kritischen Sektion wie die Gate-Prüfung entfernen.

**Abnahme:** `test_tenant_drop_collection_invalidates_cache_and_clears_data` nach der gewählten Option grün. Neuer Test: Crash zwischen `Gated` und `Removed`, nach Reopen ist der Zustand konsistent und das Journal wird fortgesetzt. Kein `#[ignore]` ohne Ticket-Referenz.

### WP-E7 Engine-Benchmarks und Messvalidität

Weil der letzte Lauf keine Engine-Messung enthält (siehe oben), gilt:

1. **Erst gültigen Lauf herstellen:** Swap = 0 (Preflight vor dem Build), Last-Gate, sonst „nicht belastbar“.
2. **Neue Engine-Benches:** `engine_insert_single` (Auto-Commit), `engine_insert_many` (Batchgrößen 1/16/256/1 024), `engine_commit_fsync_count` (zählt Store-Commits und fsyncs je User-Commit), `engine_search_hybrid` (Latenz bei 10k/100k). Jeder mit Setup **außerhalb** der Messschleife.
3. **Primärmetrik ist die Zahl der Store-Commits und fsyncs je User-Commit**, nicht der Durchsatz. Sie ist deterministisch und unabhängig von Swap und Medium. Heute 4, Ziel 1 nach WP-E2.
4. `scale_100k_smoke` und `harness_scale__100000` mit Speichergrenze je Lauf; Ursache im Graph-Schreibpfad (Stabilisierungsspezifikation WP-13), nicht in der Engine.
5. Zielwerte für Durchsatz erst nach sauberer Basismessung festlegen.

### WP-E8 Hygiene

- `rg 'unwrap\(\)|expect\(|panic!|unreachable!'` ohne Testmodule sauber auswerten (`cargo clippy -p contextra-engine --all-targets` mit den Workspace-Lints). Abbau zuerst in `transaction/` und `contextra_impl/lifecycle.rs`, weil dort ein Panic Konsistenz gefährdet. Ratchet in der Baseline.
- `TenantId::try_new(1).unwrap_or_default()` entfernt (E-7): der Tenant kommt aus der Collection.
- Doku: Modulkopf in `transaction/mod.rs` („atomically across all 4 indices“) auf das tatsächliche Modell (D-E1) korrigieren. `lsm/lock_order.rs` und `CLAUDE.md` ergänzen.

---

## 6. Abhängigkeiten zum Store

| Engine-Bedarf | Store-Paket | Warum |
| --- | --- | --- |
| Typisierter Fehler `DurabilityOutcomeUnknown` | Store WP-S3 | INV-E3: Die Engine darf bei unbekanntem Ergebnis nicht kompensieren oder `Aborted` schreiben |
| Funktionierender Fehlerpfad im Commit | Store WP-S1 | Ohne den Deadlock-Fix lässt sich kein Append-Fehler im Engine-Test auslösen |
| Instanzgebundene Fault-Injection | Store WP-S2a | Engine-Crash- und Fehlertests brauchen `WalFaults` statt Statics |
| Begrenzter SSI-Rollback | Store WP-S2b | Engine-Compare-and-Swap und Abbruchpfade setzen korrekte SSI-Einträge voraus |
| Ein Batch je User-Commit | Store WP-S4 (optional) | Group-Commit nutzt den Gewinn aus E2 erst voll aus |

---

## 7. Teststrategie

- **Crash-Matrix:** Die vorhandenen Crash-Punkt-Tests werden um die neuen Punkte (vor/nach Commitpunkt, mitten in der Finalisierung, vor lazy-Marker) erweitert. Nach jedem Crash wird Recovery ausgeführt und gegen ein Referenzmodell (`HashMap<DocId, Doc>` mit Operationslog) geprüft.
- **Differenztest:** `collection_differential_oracle.rs` existiert. Er wird auf Befunde E-5/E-6 erweitert (Fehler-Injektion in jedem Indexcommit).
- **Fail-closed-Tests:** Fault-VFS lässt Lesen, Deserialisieren und Schreiben im Recovery-Pfad einzeln fehlschlagen. Ergebnis immer: Fehler, nie stilles Weitermachen.
- **Cancel-Test:** `tokio::select!` bricht den Commit direkt nach dem Commitpunkt ab; nach kurzem Warten sind alle Indizes konsistent.
- **Determinismus statt Zeit:** `Latch` und `tokio::time::pause()`, keine `sleep`-Synchronisation.
- **`loom`:** Die Engine-Loom-Targets laufen laut Bericht nie. Nächtlicher Job mit `RUSTFLAGS="--cfg loom"`.

---

## 8. Definition of Done (Engine)

1. `stress__engine` und `stress__contextra` laufen in allen vier Modi mit 0 rot; kein `#[ignore]` ohne Ticket-Referenz.
2. Store-Commits je `insert` = 1 (gemessen im Fault-VFS-Zähler), nach `commit_v2` als Default.
3. Recovery: eine Funktion, kein `unwrap_or(None)`, alle E0-Tests grün.
4. Keine Kompensation löscht Daten (kein `index.delete`/`remove_entity` im Fehlerpfad nach dem Commitpunkt).
5. `rg 'next_tx\.fetch_add' crates/contextra-engine/src` nur in `allocate_tx`.
6. ADRs angelegt: D-E1 (Sichtbarkeit), D-E2 (Drop-Semantik), Commit-Protokoll v2. Die Referenz `ADR-002` ist im Repo nicht auffindbar und wird neu angelegt oder berichtigt.

---

## 9. Risiken und offene Punkte

| Risiko | Wirkung | Gegenmaßnahme |
| --- | --- | --- |
| Intent-Format v2 wird von einem alten Binary gelesen | alte Recovery interpretiert `Pending` falsch | `serde(default)`, `format`-Feld, Legacy-Zweig konservativ (Repair statt Raten), ein Release Parallelbetrieb |
| `commit_v2` ändert das Verhalten unter Last (Finalisierung detached) | Speicherwachstum bei langsamen Indizes | Obergrenze für offene Finalisierungen, Backpressure am Eingang, Metrik |
| Interimsfix Compare-and-Swap bricht bestehende Tests | Regression im Fehlerpfad | Nur hinter dem Fehlerpfad aktiv, E0-Tests vorher |
| Option D (Generation) ist größer als gedacht | Verzögerung WP-E6 | Option C für Release, D als Folgeaufgabe |
| Zielwerte aus verrauschtem Lauf | falsche Prioritäten | Primärmetrik Store-Commits je User-Commit, Durchsatz erst nach sauberer Basis |

**Offene Punkte (nicht geprüft)**

1. Sperren `DbTransaction::commit` und `insert_many` alle betroffenen Dokumente über `kv_locks` bis nach der Index-Anwendung? `insert` und `update` halten den Schlüsselsperr-Guard über den Commit, die Transaktions-API wurde nicht gelesen. Das ist Voraussetzung für INV-E4 (Reihenfolge je Dokument).
2. `collection/maintenance.rs` (Konsolidierungs-Intents, `Consolidation`-Variante): Recovery-Verhalten und Idempotenz.
3. Hybrid-Suche (`search/hybrid`): Verhalten bei Teilausfall einzelner Signale (Test `hybrid_signal_failure_semantics.rs` vorhanden).
4. Ob Collection-Intents interne `TxId`s nutzen dürfen (WP-E5).
5. Ob die Index-Operationen der Ports (`upsert_document`, `delete_document`, `index.insert`) heute tatsächlich idempotent sind. INV-E4 ist eine Anforderung an die Ports, keine bestätigte Eigenschaft.
