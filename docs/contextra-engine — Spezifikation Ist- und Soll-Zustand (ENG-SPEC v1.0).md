# contextra-engine — Spezifikation Ist- und Soll-Zustand (ENG-SPEC v1.0)

*Stand 29.11.2026 · Basis: `tfufuz1/contextra` `main`, HEAD `56f2fd43b` (Engine-Code seit `b6c2716` unverändert, per `git diff --stat` belegt) · Autor-Rolle: Principal Rust Engineer · Status: Entwurf zur Freigabe · Detailnorm unter **MSA v2.0** (`docs/SPEC.md`)*

---

## 0. Verifikationsstand und Lesehilfe

**Was wirklich ausgeführt wurde** (Toolchain Rust 1.89.0 über conda-forge, wie in `AGENTS.md` beschrieben):

| Prüfung | Ergebnis |
| --- | --- |
| `cargo check -p contextra-engine --locked` | ✔ kompiliert (4 Warnungen: veraltete Methode `search_filtered_at`, veraltete Struktur) |
| `cargo clippy -p contextra-engine --no-deps` (Workspace-Lints) | ✖ **10 Fehler** auf Deny-Ebene (9× `slicing may panic`, 1× `indexing may panic`), 19× verbotener Typ (`HashMap`/`HashSet`), 1× verbotene Methode (`Instant::now`), 18+ Cast-Warnungen |
| `cargo fmt --check` | ✖ 27 Diff-Blöcke |
| `cargo test -p contextra-engine` | siehe Anhang V (Umgebungsproblem: Datenträger voll, Lauf wiederholt) |

**Bedeutung:** MSA v2.0 hielt fest, dass nichts kompiliert wurde. Diese Spezifikation ersetzt diese Aussage für die Engine durch Messwerte. Aussagen über Laufzeitverhalten (Crash, Nebenläufigkeit) sind **statisch aus dem Code abgeleitet** und tragen die Marke ✔ nur mit Datei:Zeile; fehlt ein Lauf, steht **\[?\]** mit Prüfauftrag.

**Zeichen:** ✔ belegt (Datei:Zeile) · ◐ teilweise · ✖ Defekt/offen · **\[?\]** nicht entscheidbar ohne Lauf. Befund-IDs `ENG-F-nn`, Invarianten `ENG-INV-nn`, Arbeitspakete `ENG-WP-nn`, Entscheidungen `ENG-D-nn`, Widersprüche `ENG-W-nn`.

**Rangfolge.** Dieses Dokument konkretisiert MSA v2.0 für `contextra-engine`. Bei Konflikt gilt: MSA v2.0 → `capabilities.toml` → diese Spezifikation → Code → `README.md`/`AGENTS.md`/Kopfkommentare. Jede hier gefundene Abweichung von MSA v2.0 ist als Erratum-Entwurf in §13 aufgeführt und wird nicht stillschweigend übernommen (MSA §10.1 Regel 4).

---

## 1. Rolle, Abgrenzung, Einordnung

**Rolle.** `contextra-engine` ist die Komposition der vier unabhängigen Bausteine LSM-Store (`store`), HNSW (`vector`), BM25 (`text`) und CSR-Graph (`graph`) zu **einer** transaktionalen RAG-Ausführungsumgebung: Collections, CRUD, Hybrid-Suche (Fusion über `rank`), Hintergrundpflege, Export/Import und der **Erase-Treiber** (Löschkette, Engine-Anteil).

**Einordnung (MSA §3.1).** Ring 3, Klasse C, `#![forbid(unsafe_code)]`, Obergrenze der internen Abhängigkeiten: checkpoint, graph, mvcc, ports, rank, store, text, types, vector. `db` und `contextra` (Fassade) setzen darauf auf. Ring 2 ist leer.

**Nicht Aufgabe der Engine.** Eigene Persistenzformate für Indizes (liegen in `vector`/`text`/`graph`), WAL/Manifest/Compaction (`store`), Schlüsselmaterial (`crypto`), Löschkernel/Journal/Ledger (`store`), Layer-Implementierungen (`text`, `vector`, `graph`, `checkpoint`).

**Verantwortung der Engine (normativ):**

1. Atomare, crashsichere Sichtbarkeit eines Schreibvorgangs über alle vier Datenhaltungen (§6).
2. Eindeutige Wiederherstellung beim Öffnen (§7).
3. Nebenläufigkeit, Abbruchsicherheit, geordnetes Herunterfahren (§8).
4. Treiber der Löschkette: Planen, Gaten, Layer-Reihenfolge, Verifikation, Beobachter (§9; Details MSA §5.6).
5. Mandantentreue und Konfigurationsvalidierung (§10).

---

## 2. Ist-Aufbau

**Umfang.** 134 Rust-Dateien; `src/` ≈ 16,0k Zeilen (inkl. Inline-Testmodule), mit `tests/` ≈ 30,5k Zeilen. MSA §3.1 nennt 23,1k Zeilen — **Abweichung** (ENG-W-10).

| Modul | Zweck | Anmerkung |
| --- | --- | --- |
| `contextra_impl/` | Fassade `Contextra`: `open*`, Sammlungen, Lebenszyklus, CRUD-Weiterleitung | `lifecycle.rs` enthält die Öffnungsreihenfolge (§7) |
| `collection/` | `Collection`, CRUD, Suche, Query-Builder, KV-Sperren, Wartung (`repair`, Konsolidierung, Percolation) | `maintenance.rs` 983 Zeilen |
| `transaction/` | `DbTransaction`, 2PC mit Intent, `CommitLedger`, Kompensation, Recovery der Intents | Kern der Befunde |
| `erasure/` | Runtime, Treiber, Registry, Resolver, Budget, Caches, API (10 Dateien, deckt MSA §5.3) | `register_erasure_layer` ohne Produktivaufrufer ✔ |
| `background_workers/` | Ablauf-, Orphan-, Hyperedge-, Erase-Worker (`step()`-Primitiven, Clock-Injektion) | mehrere untracked `tokio::spawn` |
| `chunker/`, `extraction/`, `fusion.rs`, `filter.rs`, `temporal_filter.rs`, `decay_controller.rs` | Textaufbereitung, Triple-Extraktion (Feature), RRF/Fusion, Metadatenfilter, Zeitfilter, adaptiver Zerfall |  |
| `export.rs`, `import.rs` | Schema `ExportCollectionV1` | Versionsfeld vorhanden ✔ |
| `backends.rs`, `adapters/` | Trait-Bündel `Backends`, Brücken zu Port-Traits |  |
| `metrics_names.rs`, `orchestration/` | Metrikkonstanten (mit `catch_unwind`), Orchestrierung |  |

**Features (Cargo.toml):** `reranking`, `experimental-diskann`, `background-maintenance`, `graph-connectivity-health`, `edge-reinforcement-learning`, `entity-extraction`, `auto-extraction-opt-out`; `default = []`. Mehrere sind leere Schalter \[?\] (Prüfauftrag P-3).

**Locks heute.** `collections` und `tenant_collections` (beide `tokio::sync::RwLock`), `kv_locks` (16 `tokio::sync::Mutex`-Shards, feste Seeds), `embedder`/`router`/`calibrator`/`metrics_sink` (`parking_lot::RwLock`), Erase-Runtime: `registry`/`observers` (`parking_lot::RwLock`), `sched` (`parking_lot::Mutex`), Staging in `DbTransaction` (`std::sync::Mutex`, Poison wird mit `into_inner()` übergangen).

---

## 3. Befundregister (Ist)

Schwere nach MSA §5.4: **S1** Datenverlust/Falschzusage/Hänger, **S2** Härtung, **S3** Hygiene. Alle S1-Befunde brauchen einen Test, der **vor** der Korrektur rot ist (MSA §10.2).

### 3.1 S1 — Konsistenz, Wiederherstellung, Abbruch

| ID | Befund | Beleg | Soll |
| --- | --- | --- | --- |
| **ENG-F-01** | **Öffnungsreihenfolge macht den Index-Redo wirkungslos.** `open` ruft zuerst `recover_pending_intents` auf, das jeden `Pending`-Intent nach `Committed`/`Aborted` umschreibt, danach `repair_on_open`, das nur noch `Pending`/`Consolidation` sucht und bei leerer Menge sofort `Ok` liefert. Der eigentliche Redo (`Collection::repair` → `recover_pending_transaction_intents`) läuft damit für Crash-Reste nicht. Die Crash-Tests rufen `col.repair()` direkt auf und decken den Öffnungsweg **nicht** ab | `contextra_impl/lifecycle.rs:162-170`, `:233-260`, `transaction/cleanup.rs:84-101`; `tests/engine_recovery_crash_windows.rs:246,294,358` | §7: eine Recovery-Routine, Marker erst nach erfolgreichem Redo |
| **ENG-F-02** | **Recovery-Heuristik „irgendein Dokument existiert“ ist falsch.** Für Update (Dokument existierte vorher) wird ein nie committeter Vorgang als `Committed` gewertet; für Delete (Dokument fehlt) ein committeter als `Aborted`; bei Mehrdokument-Vorgängen entscheidet das erste Dokument. Der Zweig `Aborted` führt entgegen der Doku **keine** Kompensation aus, er schreibt nur den Marker | `transaction/cleanup.rs:57-101` (Doku `:49-55`) | §7.3: Konvergenz je Dokument gegen die LSM-Wahrheit |
| **ENG-F-03** | **Kompensation nach durablem Commit.** Der LSM-Commit ist vor den Index-Commits sichtbar und dauerhaft; schlägt ein Index fehl, schreibt `CompensateLsmAction` alte Werte als **blinde Puts** unter neuen `TxId`s zurück. Folgen: verlorene Updates, wenn dazwischen jemand dieselben Schlüssel schrieb; Leser sahen den später „zurückgerollten“ Zustand; Crash mitten in der Kompensation lässt einen Mischzustand. `execute_rollback` gibt `()` zurück, der Aufrufer erhält nur den Ursprungsfehler, ein Fehlschlag der Kompensation bleibt ein Log-Eintrag ohne persistenten Zustand | `transaction/db_transaction_commit.rs:197-292`, `transaction/compensating_actions.rs:40-48,81-140` | §6: Commit-Punkt, danach nur Vorwärts-Redo; Zustand `Degraded` |
| **ENG-F-04** | **Marker-Fehler werden verschluckt, Ausgang unbestimmt.** Stage-1-Marker: `if let Ok(..)` und `let _ = commit(..)`. `Committed`-Marker: 3 Versuche, danach nur `error!` und **`Ok(())`** („commit-uncertain“). Serialisierungsfehler fallen auf den ungültigen Wert `{}` zurück. Der verbleibende `Pending`-Intent wird beim nächsten Start nach ENG-F-02 klassifiziert | `db_transaction_commit.rs:262-292,336-368` | §6.4: kein `Ok` bei unbekanntem Ausgang; Fehlerklasse `CommitUncertain` |
| **ENG-F-05** | **Keine Abbruchsicherheit im Commit.** `commit_internal` hat 6+ `.await`-Punkte ohne Schutz; wird die Future (Timeout, `select!`, Task-Abbruch) fallengelassen, bleibt ein Teilzustand (Intent `Pending`, LSM committed, Indizes teils). `Drop` von `DbTransaction` startet ein **untracked** `handle.spawn` und tut ohne Laufzeit gar nichts; der Spawn läuft nicht unter `TaskTracker`, ein Shutdown kann ihn verlieren | `db_transaction.rs:159-195`; widerspricht `AGENTS.md` („Cancellation-Safety“) | §6.5, §8.2 |
| **ENG-F-06** | **Hartkodierte Mandanten.** HNSW-Kompensation nutzt `TenantId::try_new(1).unwrap_or_default()`; `api.rs` nutzt `try_new(100)`; der Löschtreiber fällt auf `TenantId::SYSTEM` zurück (K-56). Eine Kompensation oder ein Repair kann so im falschen Mandantenraum arbeiten | `db_transaction_commit.rs:319`, `erasure/api.rs:253`, `erasure/driver.rs:71` | §10.3 |
| **ENG-F-07** | **Recovery mit hartem 30-s-Abbruch und stillen Fehlern.** `repair_on_open` bricht per `tokio::time::timeout` ab, auch mitten im Redo; große Bestände öffnen dann nie. Zustandsmarker `Failed/Aborted/Committed` werden mit `serde_json::to_vec(..).unwrap_or_default()` erzeugt (bei Fehler **leerer Wert**). Unparsebare Intents werden mit `Err(_) => continue` übersprungen, ohne Zähler | `lifecycle.rs:233-243,306,327,338,363`, `cleanup.rs:41-43`, `maintenance.rs:215` | §7.4 |
| **ENG-F-08** | **Löschkette beim Öffnen leer verdrahtet.** `ErasureRuntime::start` bekommt `LayerRegistry::default()` und läuft **vor** Recovery und Collection-Aufbau; `register_erasure_layer` hat keinen Produktivaufrufer. Das ist K-48/K-58 aus MSA §5.4 und bleibt am HEAD offen | `lifecycle.rs:~133-141`, `erasure/api.rs:218` | §9 |
| **ENG-F-09** | **Untracked Hintergrundaufgaben.** `tokio::spawn` ohne `TaskTracker`: Ablauf-Worker ×2, Orphan-Worker, Hyperedge-Worker, Erase-Worker (`background_workers/erasure_worker.rs:35`), `collection/mod.rs:701`, Beobachter-Zustellung (`erasure/driver.rs:95`), `Drop` (siehe F-05). `ErasureRuntime::stop` verwirft das `JoinError` (`let _ = h.await`) — ein Panic im Worker bleibt unsichtbar | siehe Pfade; `erasure/mod.rs:172` | §8.3 |

### 3.2 S2 — Härtung

| ID | Befund | Beleg | Soll |
| --- | --- | --- | --- |
| **ENG-F-10** | **Intent-Wachstum.** `Committed`/`Aborted`/`Failed`-Intents werden nach Abschluss nie gelöscht (per `grep` nur Consolidation-Intents in `cleanup.rs`/`maintenance.rs:239,368`). Jeder Start scannt alle in den Speicher (`scan_prefix` ohne Limit) | `cleanup.rs`, `lifecycle.rs` | §6.6 Intent-GC mit Wasserstand |
| **ENG-F-11** | **Latenz/Kosten je Schreibvorgang.** Ein Insert erzeugt bis zu 4 getrennte Storage-Commits (Intent, Daten, Stage-1, Committed) mit je eigener `TxId`; Schlüsselsperren (16 Shards) bleiben über den gesamten Vorgang inklusive Fsync gehalten und entwerten das Group-Commit-Fenster | `db_transaction_commit.rs`, `crud/insert.rs:186-187,400,473` | §6.2 ein Batch; §8.4 Sperrdauer |
| **ENG-F-12** | **Lint-Gate rot (Zero-Panic-Anspruch).** 10 Deny-Fehler (`&k[prefix.len()..]` u. ä.): `kv_lock.rs:52`, `maintenance.rs:878`, `cleanup.rs:60,89`, `collections.rs:253,284`, `lifecycle.rs:222,253,255,435` | `/tmp`-Lauf, reproduzierbar mit `cargo clippy -p contextra-engine --no-deps` | `strip_prefix`/`get(..)`, Gate in CI |
| **ENG-F-13** | **Verstöße gegen R-3.** `Instant::now` in `lifecycle.rs:247`; 19× `std::collections::HashSet/HashMap` in Produktivcode (`maintenance.rs` ×6, `search/filtered.rs` ×4, `collections.rs` ×2, `orchestration/mod.rs` ×2, `collection/mod.rs`, `links.rs`, `builder_exec.rs`, `hybrid/mod.rs`, `hybrid/query.rs`). Gate G-5 deckt nur Löschpfade ab | Clippy-Lauf | `Clock`, `BTreeSet`/`AHashSet` mit Begründung |
| **ENG-F-14** | **Konfiguration.** `EmbeddingBackend::default()` ist `Onnx`, die ONNX-Anbindung ist entfernt (`init_embedding_backend` loggt nur); `deletion_proof_active` wird in `open_with_config` und `open_authorized` immer auf `false` gesetzt (totes Feld, widerspricht der „Domänenreinheit“ im README); `encryption_passphrase: Option<String>` ohne Zeroisierung; keine Validierung von `max_elements`, `max_ram_mb`, `group_commit_window_micros`, `memtable_size_limit`; Magic Number `65536` | `lib.rs:228-262,341-366`, `lifecycle.rs:25-70,197-209` | §10.1 |
| **ENG-F-15** | **Ungenutzte Abhängigkeiten.** `hmac`, `sha2`, `bincode`, `blake3`, `zeroize` kommen in `src/` und `tests/` nicht vor (`grep` je 0 Dateien) | `Cargo.toml` | entfernen oder nutzen (Zeroize, F-14) |
| **ENG-F-16** | **Poison-Übergehen.** Staging-Mutexe werden bei Poison mit `into_inner()` weiterverwendet; ein Panic mitten in einer Mutation kann halbfertigen Zustand in den Commit tragen (fail-open statt R-6 fail-closed) | `transaction/*.rs` (≈20 Stellen) | Poison ⇒ Transaktion `Failed`, oder Staging ohne Poison (`parking_lot`) |
| **ENG-F-17** | **Recovery-Probe über Top-1-BM25.** „Text vorhanden?“ wird durch `search_bm25(text,1,None)` und Vergleich der ersten Trefferzeile beurteilt; ein anderer Treffer auf Rang 1 gilt als „fehlt“ | `maintenance.rs:~296-310` | Port-Methode `contains(doc_id)` (§7.3) |
| **ENG-F-18** | **Wiederaufleben bei Repair \[?\].** `repair` liest Dokumente über `storage.get`/`scan_prefix` und fügt sie in HNSW/Text/Graph ein. Ob diese Lesepfade das `ReadGate` anwenden (I-3 „Kein Wiederaufleben“), ist statisch nicht entschieden | `maintenance.rs:169-300` | Prüfauftrag P-1, Test `TST-ENG-REPAIR-ERASED-1` |

### 3.3 S3 — Hygiene

| ID | Befund |
| --- | --- |
| **ENG-F-19** | `#[allow(dead_code)]` über dem gesamten `impl` in `db_transaction_rollback.rs` (`compensate_*`-Methoden dort offenbar ungenutzt, parallele Implementierung zu `compensating_actions.rs`); `#[allow(deprecated)]` an ≈35 Stellen (`MetadataFilter`); `#[allow(dead_code)]` in `auto_extraction.rs:85` ohne `// allow:`-Begründung (Gate L2, MSA §8.1) |
| **ENG-F-20** | Platzhalter, die Argumente verwerfen: `let _ = (collection, doc_id, text, generator, extractor_mode)` (`auto_extraction.rs:312`), `let _ = (model_name, cache_dir)` (`lifecycle.rs:203`) — stille No-Ops statt `Err(FeatureDisabled)` |
| **ENG-F-21** | `rustfmt`: 27 Diff-Blöcke; 4 Compiler-Warnungen (veraltete API) |

---

## 4. Widerspruchsregister (Doku ↔ Code ↔ MSA)

| ID | Widerspruch | Auflösung |
| --- | --- | --- |
| ENG-W-01 | `Ring 2` steht in **78** Dateien (Modulkopf), `Cargo.toml` und MSA sagen Ring 3. MSA E-01 nennt nur `lib.rs:3,5` | WP-0: alle 78 Kopfkommentare per Skript auf Ring 3; Gate D (Doku-Wahrheit) |
| ENG-W-02 | README: „Zero-Panic-Doktrin vollständig konform“ ↔ 10 Deny-Fehler (F-12) | README korrigieren, bis Gate grün; danach Gate verankern |
| ENG-W-03 | README: „keine Saga-, Witness- oder DeletionProof-Logik im Kern“ ↔ MSA §3.1: Engine hostet den Erase-Treiber; Config trägt `deletion_proof_active` | README an MSA angleichen (Engine = Treiber, Logik des Kernels in `store`); Feld streichen (ENG-D-05) |
| ENG-W-04 | README/Modulkopf: „atomarer 4-Index-2PC, idempotenter Rollback“ ↔ F-02/F-03/F-04 | Protokoll nach §6 neu; Doku danach |
| ENG-W-05 | `AGENTS.md`: „Jeder `.await`-Punkt im Schreibpfad cancellation-sicher“ ↔ F-05 | §6.5 + Test `TST-ENG-CANCEL-*` |
| ENG-W-06 | `AGENTS.md`: „Worker zählen Fehler, verschlucken keine“ ↔ `let _ =` an ≥10 Stellen im Produktivcode, F-09 | §8.3, G-2 auf ganze Engine |
| ENG-W-07 | `AGENTS.md` nennt einen „compute pool“; im Code **nicht vorhanden** (kein Symbol, `grep` leer) | Eintrag streichen oder als WP planen (ENG-D-08) |
| ENG-W-08 | `lib.rs`: „Reparaturgarantie beim Öffnen“ ↔ F-01 | §7 |
| ENG-W-09 | `lib.rs`: Lock-Hierarchie `collections → kv_locks → embedder` ↔ zusätzliche Locks (`tenant_collections`, Erase-`registry`/`sched`) ohne Rang | §8.1 Rangtabelle |
| ENG-W-10 | MSA §3.1: 23,1k LOC ↔ gemessen ≈16,0k (`src/`), 30,5k mit Tests | MSA-Erratum |
| ENG-W-11 | MSA R-3/`clippy.toml` „workspace-weit“ ↔ 19+1 Verstöße in der Engine; MSA §8.1: kein CI-Job für Build/Clippy/Test | WP-0 (CI) |
| ENG-W-12 | Kopfkommentar `transaction/mod.rs`: „Lock ordering … not strict“ ↔ MSA R-5 Rangordnung | §8.1 |

---

## 5. Soll-Invarianten (normativ)

Jede Invariante bekommt mindestens einen Test, der bei Verletzung **rot** wird, benannt nach dem Verhalten und mit Kommentar `// Invariante: ENG-INV-nn`. Die Invarianten I-1…I-13 der Löschkette (MSA §5.1) gelten zusätzlich und unverändert.

| ID | Invariante |
| --- | --- |
| **ENG-INV-01** | **Ein Commit-Punkt.** Nutzdaten und Intent eines Schreibvorgangs liegen in **einem** atomaren, durablen Storage-Commit. Davor existiert kein dauerhafter Effekt, danach gibt es **keinen Rollback**, nur Vorwärts-Redo. |
| **ENG-INV-02** | **LSM ist Wahrheit.** Vektor-, Text- und Graphindex sind abgeleitet und konvergieren gegen den Storage-Zustand. Konvergenz ist idempotent und von einem Intent unabhängig korrekt. |
| **ENG-INV-03** | **Sichtbarkeit.** Was die Suche liefert, ist Teilmenge dessen, was Storage sichtbar hält. Jeder Treffer wird vor Rückgabe gegen den Storage hydriert und gefiltert (Tombstone, Gate, Ablauf). Ein Index darf nie „voraus“ sein, ein Index darf kurz „hinterher“ sein, aber nie nach Rückkehr von `commit`. |
| **ENG-INV-04** | **Abbruchsicherheit.** Vor dem Commit-Punkt ist ein Abbruch (Future fallen gelassen) rein lokal und seiteneffektfrei. Ab dem Commit-Punkt läuft das Protokoll bis zum Ende, unabhängig vom Aufrufer (§6.5). |
| **ENG-INV-05** | **Kein `Ok` bei unbekanntem Ausgang.** `commit` liefert `Ok`, nur wenn Commit-Punkt **und** Apply bestätigt sind. Sonst eine typisierte Fehlerklasse, die „dauerhaft, Redo ausstehend“ von „nicht committet“ unterscheidet. |
| **ENG-INV-06** | **Idempotenz.** Apply, Redo und Konvergenz sind durch `(collection, doc_id, seq)` eindeutig bestimmt; mehrfaches Ausführen ergibt denselben Zustand (Property-Test). |
| **ENG-INV-07** | **Eine Recovery.** Es gibt genau eine Wiederherstellungsroutine mit fester Reihenfolge. Sie ist fortsetzbar, schreibt einen Abschlussmarker **erst nach** erfolgreichem Redo und ist durch einen Öffnungstest (kein direkter `repair()`-Aufruf) abgedeckt. |
| **ENG-INV-08** | **Mandantentreue.** Jede `Collection` trägt ihre `TenantId`; Kompensation, Redo und Repair nutzen sie. Kein `TenantId`-Literal im Produktivcode. |
| **ENG-INV-09** | **Kein Wiederaufleben (I-3).** Redo/Repair/Import/Checkpoint-Restore lesen über das `ReadGate` und indizieren nie ein als `Erased`/`Restricted` markiertes Dokument. |
| **ENG-INV-10** | **Keine verschluckten Fehler.** Jede `Err`/`None`-Verzweigung im Produktivcode führt zu Rückgabe, Metrik **und** (bei Zustandsrelevanz) Zustandsübergang. G-2 wird auf die **gesamte** Engine ausgeweitet (heute nur Löschpfade). |
| **ENG-INV-11** | **Determinismus.** Zeit über `Clock`, Zufall über `Rng`/`KeyMaterialSource`, persistierte Formate mit `BTreeMap`/`BTreeSet` (R-3). |
| **ENG-INV-12** | **Lebenszyklus.** Jede Hintergrundaufgabe läuft auf dem `TaskTracker`; Shutdown ist deterministisch (§8.3); `JoinError` wird gezählt und führt zu `Degraded`, nicht zu Schweigen. |
| **ENG-INV-13** | **Sperrordnung.** Feste Rangtabelle (§8.1); kein `.await` unter `std`/`parking_lot`-Sperre; keine Sperre über unbeschränkt lange I/O ohne Zeitgrenze. |
| **ENG-INV-14** | **Formatversionen.** Alles Persistierte trägt ein `v`-Feld; Änderung nur mit Migrationstest und Fixture (MSA §10.2). |
| **ENG-INV-15** | **Doku-Wahrheit.** Ring, Crate-Liste, Zeilenzahlen und Invariantenaussagen in `README.md`, `AGENTS.md` und Modulköpfen werden durch Gate D gegen Code/MSA geprüft. |

---

## 6. Soll: Commit-Protokoll

### 6.1 Prinzip

Das heutige „4-Index-2PC mit Kompensation“ (ENG-F-03) wird ersetzt durch **Prepare → Commit-Punkt → Apply → Publish**. Begründung: Der LSM-Store ist der einzige Baustein mit echter Durabilität und MVCC; ein Rollback nach seinem Commit ist ohne Zwei-Phasen-Unterstützung der Indizes nicht atomar. Vorwärts-Redo gegen eine dauerhafte Wahrheit ist dagegen immer möglich und idempotent.

### 6.2 Ablauf

```text
Phase P  Prepare  (rein lokal, abbrechbar)
  P1  Eingaben validieren (id, Embedding, Metadaten, Größen)
  P2  Schlüsselsperren in aufsteigender Shard-Reihenfolge
  P3  Staging in Indizes (HNSW/Text/Graph): Speicher reservieren, Konflikte prüfen,
      KEINE sichtbare Wirkung; Fehler => Staging verwerfen, Err(Invalid|Conflict|Resource)
  P4  Storage-Puts unter tx (Daten) + put(intent_key, Intent v2{Committed,..}) unter DERSELBEN tx

Phase C  Commit-Punkt
  C1  storage.commit(tx)  = EIN atomarer, durabler Batch (Daten + Intent)
      Fehler   => Staging verwerfen, Storage-Rollback, Err(Storage)      [nichts dauerhaft]
      Ausgang unbekannt (Fsync-Fehler, Timeout nach Submit) => Handle vergiftet (R-6),
                  Err(CommitUncertain), Collection Degraded bis Recovery entscheidet

Phase A  Apply  (ab hier detached, vom Aufrufer unabhängig, siehe 6.5)
  A1  Indizes in Reihenfolge Text -> Graph -> Vektor anwenden (idempotent, keyed by seq)
      Ressourcenfehler: begrenzt wiederholen (Clock-Backoff); danach Collection Degraded
  A2  Applied-Wasserstand je Index fortschreiben (Speicher, Persistenz lazy)

Phase V  Publish
  V1  Sichtbarkeitsepoche der Collection erhöhen (Lese-Snapshots sehen Index ab seq)
  V2  Sperren freigeben (6.7), Intent zur GC vormerken (6.6), Metrik, Ok(CommitReceipt{seq})
```

**Eigenschaften.** (1) Ein Fsync statt bis zu vier (ENG-F-11). (2) Kein blinder Rückschreib-Put mehr; ENG-F-03 entfällt. (3) Nach C ist jeder Fehlerpfad Redo, nie Undo. (4) Die Intent-Zeile ist **Teil** der Nutzdatentransaktion, damit entfällt die Klassifikation „war der Storage-Commit da?“ (ENG-F-02): Intent vorhanden ⇔ Commit erfolgt.

**Annahme \[?\] P-2.** `StorageEngine::commit(tx)` ist für mehrere Schlüssel atomar (alles oder nichts, auch bei Crash). Zu prüfen per Crash-Test im Store (`CrashVfs`, Fall: Crash mitten im Batch); falls nicht zugesichert, wird die Zusicherung Teil von `ports::StorageEngine` und der Konformanzsuite (MSA §8.3).

### 6.3 Intent-Format v2 (`CommitIntent`, ENG-INV-14)

```text
{"v":2, "state":"Committed", "seq":<u64>, "doc_ids":[..], "ops":{"text":bool,"graph":bool,"vector":bool},
 "tenant":<u32>, "collection":"<name>"}
Zustände: Committed (Redo nötig) -> Applied (GC-fähig) | Failed{reason_code} (terminal, Betreiber) | Consolidation{..}
```

- `Pending`/`Aborted` entfallen für neue Schreiber (es gibt keinen persistierten „Vorher“-Zustand mehr). Der Leser **muss** v1 (`Pending{stages_completed,..}`, `Committed`, `Aborted`, `Failed`) weiter lesen (Fixture-Test), behandelt v1-`Pending` nach §7.5.
- Serialisierung ist **fallibel nach oben**: ein Serialisierungsfehler ist `Err`, nie der Ersatzwert `{}` oder leere Bytes (ENG-F-04, F-07).
- Schlüssel unverändert (`__tx_intent:` bzw. `__col:<name>:\x03`), damit bestehende Bestände lesbar bleiben.

### 6.4 Fehlerbehandlung je Phase

| Phase | Fehler | Reaktion | Rückgabe | Persistenter Zustand |
| --- | --- | --- | --- | --- |
| P1 | ungültige Eingabe | abbrechen | `InvalidInput` | keiner |
| P3 | Konflikt/SSI/Ressource | Staging verwerfen, Sperren frei | `Conflict`/`Resource` | keiner |
| P4 | Storage-Put-Fehler | Storage-Rollback, Staging verwerfen | `Storage` | keiner |
| C1 | Commit abgelehnt (sicher) | wie P4 | `Storage` | keiner |
| C1 | Ausgang unbekannt | Handle vergiftet, Collection `Degraded{reason=CommitUncertain}`, Recovery entscheidet beim nächsten Öffnen oder per `recover_collection()` | `CommitUncertain` | Intent entscheidet |
| A1 | Ressourcenfehler | begrenzt wiederholen, dann `Degraded{reason=ApplyFailed}`; Redo-Aufgabe in Worker-Queue | `CommitDurableApplyPending{seq}` | Intent `Committed` |
| A1 | Logikfehler/Panic | wie oben, plus `error!` mit Fehlerklasse, `engine_apply_failures_total` | dito | Intent `Committed` |
| V | — | nicht fehlbar (nur atomare Zähler/Epoche) | — | — |

`CommitDurableApplyPending` heißt: **dauerhaft, kein Retry durch den Aufrufer nötig** (idempotent), die Antwort darf als „gespeichert“ gelesen werden. Namensgebung und Variantenposition: ENG-D-02.

### 6.5 Abbruchsicherheit

1. **Vor C:** Das Staging hängt an einem `StagedTx`-Handle, dessen `Drop` ausschließlich **synchrone, nicht blockierende** Arbeit tut: Staging in den Indizes freigeben (reine Speicheroperation), die `TxId` in eine `AbandonedTxQueue` (`parking_lot::Mutex<BTreeSet<TxId>>`) legen. Ein getrackter Reaper-Task fährt den asynchronen Storage-Rollback nach und leert die Queue beim Shutdown. Kein `Handle::try_current()`, kein ungetrackter Spawn, kein stilles Nichtstun ohne Runtime (ENG-F-05).
2. **Ab C:** `commit` startet Phase C–V als **getrackten Task** (`TaskTracker::spawn`) und wartet auf dessen `JoinHandle`. Wird der Aufrufer abgebrochen, läuft der Task weiter. Das Ergebnis geht verloren, der Zustand nicht.
3. **Shutdown:** `TaskTracker::close()` + `wait()` mit `shutdown_grace`; danach `Degraded`-Markierung für nicht beendete Applies und Intent bleibt `Committed` (Redo beim nächsten Start).

### 6.6 Intent-GC (ENG-F-10)

`Applied`-Intents werden in Batches (z. B. je 256) von einem getrackten Worker gelöscht, mit relaxter Durabilität (Verlust eines Löschmarkers ist harmlos: Intent wird beim Start erneut als `Applied` erkannt und erneut gelöscht). `Failed` bleibt bis Betreiberaktion. Start-Scan ist **seitenweise** (`scan_prefix_bounded`), nie ein unbeschränkter `Vec`.

### 6.7 Sperrdauer

Korrektheit zuerst: Schlüsselsperren bleiben bis Ende von Phase A gehalten (Reihenfolge gleicher Schlüssel im Index = Commit-Reihenfolge). Optimierung (ENG-WP-09, nur mit Messung): Sperren nach C1 freigeben und Apply über einen `ApplySequencer` in `seq`-Reihenfolge erzwingen; dazu Messung des Group-Commit-Gewinns (`benchmarks/`), Entscheidung ENG-D-06.

---

## 7. Soll: Wiederherstellung und Öffnungsreihenfolge

### 7.1 Öffnungsreihenfolge (ersetzt `lifecycle.rs:94-205`; stimmt mit MSA §5.6 überein)

```text
 1 Konfiguration validieren (rein, §10.1)                          -> Err(InvalidInput) vor jedem I/O
 2 ErasureRootProvider.root / StoreErasureKernel::open_early /
   LsmStorage-Konstruktor (Gate und Replay-Filter vor WAL-Replay)    [Store-Verantwortung, MSA §5.6 1-3]
 3 Engine-Zustand anlegen, Readiness = NotReady
 4 Collections laden (Indizes aus Persistenz), ohne Recovery-Wirkung
 5 Layer registrieren: Text -> Graph -> Vektor -> Checkpoint        (ENG-D-04: je Collection)
 6 mask_layers + Observer-Replay für alle offenen Erase-Jobs        (Fehler => Retry, nicht frei)
 7 recover_on_open (§7.2)                                          liest über ReadGate (ENG-INV-09)
 8 Readiness = Ready  (NotReady endet)
 9 Worker starten, alle auf TaskTracker: Erase, Ablauf, Orphan, Hyperedge, Konsolidierung
```

Begründung der Reihenfolge 6 vor 7: Die Recovery darf einen gelöschten Datensatz nie in einen RAM-Index zurückholen, bevor die RAM-Maskierung steht. Begründung 5 vor 6: `mask_layers` braucht die registrierten Layer; heute ist die Registry leer (ENG-F-08).

### 7.2 `recover_on_open`

```text
recover_on_open(deadline_policy):
  for col in collections (BTreeMap-Ordnung, deterministisch):
      cursor = col.recovery_cursor()                 // fortsetzbar
      loop page in scan_prefix_bounded(intent_prefix(col), cursor, PAGE):
          for (key, raw) in page:
              intent = decode(raw)                   // v1 und v2; Fehler => ScanReport.corrupt += 1,
                                                     //   Intent bleibt unverändert, col Degraded{CorruptIntent}
              match intent.state:
                  Committed | v1 Pending -> converge(col, intent.doc_ids)   // 7.3
                  Applied | v1 Committed -> mark_gc(key)
                  v1 Aborted             -> converge(col, intent.doc_ids)   // Sicherheitsnetz, billig
                  Failed                 -> col.Degraded{Failed}; weiter
              auf Erfolg: Intent -> Applied (v2) in Batch, NIE vorher
          cursor = page.last_key; checkpoint cursor (nicht durabel nötig)
          wenn deadline_policy abgelaufen UND an Seitengrenze: return Err(RecoveryIncomplete{cursor})
  report -> Metriken (scanned, converged, removed, skipped_corrupt, failed)
```

**Kernaussage:** Die Entscheidung „committed oder nicht“ ersetzt eine **Konvergenz je Dokument** gegen die LSM-Wahrheit. Das macht Recovery korrekt auch für v1-Intents, Updates, Deletes, Mehrdokument-Vorgänge und Crashes mitten in der Kompensation.

### 7.3 Konvergenz je Dokument (`converge`)

| Storage-Zustand (gated gelesen) | Index-Zustand | Aktion |
| --- | --- | --- |
| Dokument vorhanden | fehlt | in Text/Graph/Vektor einfügen (idempotent) |
| Dokument vorhanden | vorhanden, Version `seq` älter | ersetzen |
| Dokument vorhanden | vorhanden, aktuell | nichts |
| Tombstone / fehlt | vorhanden | aus Index entfernen (Vektor nach `VectorDeleteMode`) |
| Tombstone / fehlt | fehlt | nichts |
| `Erased`/`Restricted` (Gate) | beliebig | **nie einfügen**; vorhandenen Eintrag entfernen oder maskieren (ENG-INV-09) |

Das Prüfen „Text vorhanden?“ erfolgt über eine neue Port-Methode `TextIndex::contains(doc_id) -> bool` (kein Top-1-BM25, ENG-F-17). Graph analog (`has_entity`). Portänderung nach MSA §3.2 Regel 3 (ports ist Ring 0; additive Methode, Default „Unsupported“ verboten, damit keine stille Lücke entsteht).

### 7.4 Zeit und Fehler

- Kein fester 30-s-Abbruch. Stattdessen Fortschrittsbudget (`recovery_deadline`, Default: keine Grenze, Operator setzbar), Abbruch **nur an Seitengrenzen**, Rückgabe `RecoveryIncomplete{cursor}`; erneutes Öffnen setzt fort.
- Ein nicht lesbarer Intent ist **nie** Grund zum Überspringen ohne Spur: Zähler, `Degraded{CorruptIntent}`, Intent unverändert.
- Fehler beim Schreiben des Abschlussmarkers: `Err`, kein `continue`.
- Erfolgreiche Recovery bei `Degraded`-Ursache `CommitUncertain` hebt den Zustand auf.

### 7.5 Legacy v1

- v1 `Pending{stages_completed=1}`: Storage war committed ⇒ `converge`.
- v1 `Pending{stages_completed=0}`: Ausgang ungewiss ⇒ `converge` entscheidet allein anhand der Storage-Wahrheit (7.3); die heutige „jedes Dokument existiert“-Heuristik entfällt.
- v1 `Committed`/`Aborted`: GC-fähig; `Aborted` zusätzlich einmal `converge` (billig, deckt ENG-F-02-Altlasten).
- Fixtures: je ein v1-Intent pro Zustand in `tests/fixtures/intents_v1/`.

### 7.6 Integritätsprüfung

`Collection::verify_integrity()` (Vollscan, read-only, getrackt, abbrechbar) vergleicht Storage und Indizes nach 7.3 und liefert einen `IntegrityReport`. Sie ist das Sicherheitsnetz für Defekte außerhalb von Intents (Bit-Rot, Bugs) und wird nach jedem Crash-Test-Lauf aufgerufen (Differential-Orakel, `tests/collection_differential_oracle.rs` existiert ✔).

---

## 8. Soll: Nebenläufigkeit, Abbruch, Lebenszyklus

### 8.1 Rangtabelle der Engine-Sperren (ersetzt `lib.rs`-Kommentar)

Engine-Ränge liegen **unter** den Store-Rängen (MSA R-5: 100…960), damit sie als gemeinsame, aufsteigende Ordnung lesbar sind. Erwerb strikt aufsteigend.

| Rang | Sperre | Art | Regel |
| --- | --- | --- | --- |
| 10 | `collections` | `tokio::RwLock` | nie über Storage-I/O gehalten, nur Karte lesen/schreiben |
| 20 | `tenant_collections` | `tokio::RwLock` | nie zusammen mit 10 in umgekehrter Folge; **\[?\] P-5** Code prüfen |
| 30 | `kv_locks[shard]` | `tokio::Mutex` | aufsteigend nach Shard, dedupliziert (`lock_many_sorted` ✔) |
| 40 | Index-interne Sperren | je Crate | gehalten nur in Index-Aufrufen |
| 50 | `erasure.registry`, `erasure.observers` | `parking_lot::RwLock` | nie über `.await` |
| 55 | `erasure.sched` | `parking_lot::Mutex` | nie über `.await` |
| 60 | `embedder`, `router`, `calibrator`, `metrics_sink` | `parking_lot::RwLock` | Arc klonen, Sperre vor `.await` freigeben |

Laufzeitprüfung: `RankedMutex` aus `contextra-sync` \[?\] (im Workspace vorhanden, Nutzbarkeit in der Engine zu prüfen, P-6); sonst Debug-Assertion mit Thread-/Task-Local-Stapel.

### 8.2 Abbruchsicherheit (Regeln)

1. Jeder `async fn` im Schreibpfad dokumentiert im Kopf **„Cancel-Safety: sicher bis Phase X“**.
2. Kein `.await` nach dem ersten dauerhaften Effekt außerhalb eines getrackten Tasks.
3. Keine Zustandsänderung, die erst im `Drop` rückgängig gemacht wird, wenn `Drop` asynchron wäre.
4. Tests mit Abbruchinjektion an jedem `.await` (`TST-ENG-CANCEL-1`: Drop der Commit-Future an jedem Punkt, danach `recover_on_open`, danach `verify_integrity` = sauber).

### 8.3 Hintergrundaufgaben und Shutdown

- **Register:** alle Tasks über `Contextra::spawn_supervised(name, fut)` auf dem `TaskTracker`; Name, Start, Fehler, Panics (via `JoinError::is_panic`) werden gezählt (`engine_task_panics_total{task}`).
- **Supervision:** Panic eines Workers ⇒ begrenzter Neustart mit Backoff (`Clock`), danach `Degraded{WorkerDead}`; nie still.
- **Shutdown-Reihenfolge:** Readiness = `ShuttingDown` → `cancel` → `tracker.close()` → `tracker.wait()` (Grenze `shutdown_grace`) → `AbandonedTxQueue` leeren → Storage-`flush` → Erase-Runtime `stop()` (JoinError **auswerten**) → Handles freigeben.
- Die heutigen `tokio::spawn` in `expiry_workers.rs:30,93`, `orphan_workers.rs:45`, `hyperedge_worker.rs:59`, `erasure_worker.rs:35`, `collection/mod.rs:701`, `driver.rs:95` werden auf `spawn_supervised` umgestellt; Gate G-7 gilt dann für das **ganze** Crate, nicht nur `engine/src/erasure/`.

### 8.4 Last und Gegendruck

- `backpressure_delay_ms` nutzt `tokio::time::sleep`; Soll: über `Clock`-Port, damit Tests deterministisch bleiben (R-3).
- Backpressure-Entscheidung kommt aus `pressure_receiver()` des Stores (Erase-Budget nutzt ihn bereits ✔); Engine-Schreibpfad bekommt dieselbe Quelle.
- Metriken: Wartezeit auf Schlüsselsperren, Apply-Dauer je Index, Redo-Warteschlange, Anzahl `Degraded`-Collections.

### 8.5 Loom

Die Engine kompiliert unter `cfg(loom)` fast alle Module weg (`#[cfg(not(loom))]` an 30+ Stellen). Soll: Commit-Zustandsmaschine, `AbandonedTxQueue`, `ApplySequencer` und Rangprüfung als **reines Modul ohne `tokio`** (`commit_model.rs`) führen, das unter `loom` vollständig läuft. Modelle: (a) Schreiber ∥ Schreiber gleicher Schlüssel, (b) Commit ∥ Abbruch, (c) Apply ∥ Epochenpublikation, (d) Schreiber ∥ Gate-Veröffentlichung (übernimmt `loom_erasure` aus MSA §5.8).

---

## 9. Löschkette: Engine-Anteil

Normative Details stehen in MSA §5; hier nur, was die **Engine** schuldet und wo ihr Ist abweicht.

| MSA-ID | Engine-Pflicht | Ist | WP |
| --- | --- | --- | --- |
| K-45/K-46/K-47 | Treiber ruft `begin_purge` vor erstem Layer, wertet `fail()` aus, eine Quarantäneschwelle im Kernel | `driver.rs:127,335,339` verwerfen `fail`-Ergebnis (`let _ =`) ✖ | ENG-WP-04 (= E0) |
| K-48, A-6 | `required_layers`, Layer-Registrierung im Builder/Öffnen | Registry leer ✖ (ENG-F-08) | ENG-WP-05 (= E3) |
| K-49, K-58 | `on_gate`-Fehler ⇒ Layer „unmasked“ ⇒ Retry; `NotReady` bis Maskierung | nur `warn!` (`driver.rs:~109`) ✖ | ENG-WP-05 |
| K-52, A-7 | `ErasureId` aus `KeyMaterialSource` | `SeededRng` aus Uhr (`erasure/mod.rs:93-98`) ✖ | ENG-WP-06 (= E6) |
| K-53 | Observer auf `TaskTracker`, Replay `Gated` beim Start | `tokio::spawn` (`driver.rs:95`) ✖ | ENG-WP-05 |
| K-55 | `reap_expired`-Ergebnis erfassen | `let _ =` (`driver.rs:490`) ✖ | ENG-WP-07 (= E7) |
| K-56 | leerer Scope ⇒ `InvalidTarget`, kein `SYSTEM`-Fallback | `driver.rs:71` ✖ | ENG-WP-07 |
| K-57 | ein Tick je Job und Pass, SLA-Jobs zuerst | siehe MSA | ENG-WP-06 |
| K-44 | `drop_collection` läuft als `erase(Collection)` | `drop_collection_with_erasure` ✔ (laut ENTSCHEIDUNGEN D-xx), Atomarität \[?\] P-7 | ENG-WP-07 |
| Matrix Z. 16 | Engine-Caches (Epoch/Antwort/Embedding/Query-Plan) beim Gate invalidieren | `caches.rs` ✔ | prüfen im Konformanztest |

**Zusätzliche Engine-Regeln (aus ENG-INV-09):** (1) Recovery, Repair, Import, Konsolidierung und Checkpoint-Restore drürfen keinen gegateten Schlüssel in einen Index tragen. (2) Der Export (`export.rs`) liest gated. (3) Test `TST-ENG-REPAIR-ERASED-1`: Dokument erasen, Crash zwischen Gate und Layer-Purge, Öffnen, `verify_integrity` ⇒ Dokument in **keinem** Index.

---

## 10. Soll: Konfiguration, Mandanten, Fehler, Features

### 10.1 Konfigurationsvalidierung (`ContextraConfig::validate`, ENG-F-14)

Reine Funktion vor jedem I/O (Öffnungsschritt 1). Grenzen sind benannte Konstanten, keine Literale. **Vorgeschlagene** Werte (Messung/Freigabe: ENG-D-09):

| Feld | Regel |
| --- | --- |
| `dimension` | `1..=MAX_DIMENSION` (65 536, heute Literal in `lifecycle.rs`) |
| `max_elements` | `>= 1`, `<= MAX_ELEMENTS` (Obergrenze durch Index festlegen) |
| `max_ram_mb`, `memtable_size_limit` | Untergrenzen, `memtable_size_limit <= max_ram_mb` |
| `group_commit_window_micros` | obere Grenze (Latenzschutz) |
| `durability_mode` × `encryption_passphrase` | Kombination wird von `store` geprüft (`DurabilityConfigError` ✔); Engine reicht den Fehler typisiert durch |
| `erasure.*` | Profilregeln (`Regulated` braucht externe Wurzel, MSA §5.1) |
| `embedding_backend` | `Onnx` nur, wenn gebaut; sonst `Err(FeatureDisabled)` statt stillem No-Op |

**Standardwerte:** `EmbeddingBackend::default()` wird `None` (ENG-D-07). `deletion_proof_active` entfällt (ENG-D-05).

### 10.2 Geheimnisse

`encryption_passphrase` wird `SecretString` (Newtype mit `Zeroize`/`ZeroizeOnDrop`; nutzt damit die vorhandene, heute ungenutzte Abhängigkeit `zeroize`); `Debug` bleibt redigiert ✔; `Clone` nur über expliziten Aufruf, nie `derive`.

### 10.3 Mandanten

`Collection` trägt `tenant: TenantId` ab Konstruktion. Gate G-T1 (neu, `tools/`): kein `TenantId::try_new(<Literal>)`, kein `TenantId::SYSTEM` und kein `unwrap_or_default()` auf `TenantId` in `crates/contextra-engine/src/**` außerhalb `cfg(test)`. Zusätzlich Test `TST-ENG-TENANT-COMP-1`: Kompensation/Redo in Collection von Mandant 7 berührt nur Mandant 7 (Differential gegen Referenzmodell).

### 10.4 Fehlermodell

`ContextraError` ist `#[non_exhaustive]`; neue Varianten **nur am Ende** (MSA R-6; geplant `NotReady`). Neu aus dieser Spezifikation (Namen: ENG-D-02): `CommitUncertain`, `CommitDurableApplyPending`, `RecoveryIncomplete`, `FeatureDisabled`. Jede Variante hat eine dokumentierte **Wiederholbarkeitsklasse** (`Retryable | Permanent | Poisoned | ScopeViolation | Cancelled`, wie Löschkette) und einen Test.

### 10.5 Feature-Matrix

Jedes Feature einzeln und in der Vollkombination bauen und testen (`AGENTS.md` fordert das; heute kein CI): `cargo test -p contextra-engine --locked` · `--no-default-features` · `--all-features` · je ein Lauf je Feature. Leere Features (`reranking`, `edge-reinforcement-learning`, `auto-extraction-opt-out` \[?\] P-3) werden entweder verdrahtet oder entfernt; ein deklariertes Feature ohne Code ist ein Doku-Wahrheits-Verstoss (ENG-INV-15).

### 10.6 Log-Hygiene (R-7)

Dokument-IDs und Schlüssel erscheinen in `tracing`-Feldern der Engine im Klartext (z. B. `doc_id {:?}` in den Kompensationsmeldungen, `key = ?intent_key` in `maintenance.rs:240`). Soll: gekürzter keyed HMAC über einen Helfer `redact::id(&DocId)`; Gate G-3 (heute nur `instrument` ohne `skip`) wird auf `error!/warn!/info!`-Felder mit `doc_id`/`key`/`target` erweitert \[?\] P-4 (Umfang zählen).

---

## 11. Testmatrix

### 11.1 Rot-Grün-Tests (S1 zuerst rot, MSA §10.2)

| Test | Prüft | Befund |
| --- | --- | --- |
| `TST-ENG-OPEN-REPAIR-1` | Crash nach C1 vor Apply, Neustart **über `Contextra::open*`** (nicht `col.repair()`): Dokument in Storage **und** allen Indizes | F-01 |
| `TST-ENG-OPEN-ORDER-1` | Ereignisspur der Öffnung entspricht §7.1 (Schritt 5 < 6 < 7 < 8 < 9) | F-01, F-08 |
| `TST-ENG-REC-UPDATE-1`, `-DELETE-1`, `-MULTI-1` | Update, Delete, Mehrdokument-Vorgang, Crash an jeder Stelle ⇒ Konvergenz nach §7.3 | F-02 |
| `TST-ENG-REC-V1-1` | je ein v1-Intent (`Pending 0/1`, `Committed`, `Aborted`, `Failed`) aus Fixture ⇒ erwarteter Endzustand | F-02, ENG-INV-14 |
| `TST-ENG-COMMIT-ATOM-1` | Fehlerinjektion je Phase (P3, P4, C1 sicher/unsicher, A1) ⇒ Zeilen der Tabelle §6.4 | F-03, F-04 |
| `TST-ENG-NOLOSTUPDATE-1` | Indexfehler in A1, während ein zweiter Schreiber denselben Schlüssel ändert ⇒ zweiter Wert bleibt | F-03 |
| `TST-ENG-MARKER-1` | Marker-/Intent-Schreibfehler wird `Err`, nie `Ok` | F-04 |
| `TST-ENG-CANCEL-1` | Commit-Future an **jedem** `.await` fallen lassen ⇒ danach `recover_on_open` + `verify_integrity` sauber | F-05 |
| `TST-ENG-CANCEL-2` | `StagedTx` ohne Tokio-Laufzeit droppen ⇒ kein Panic, Eintrag in `AbandonedTxQueue` | F-05 |
| `TST-ENG-TENANT-COMP-1` | Redo/Kompensation in Mandant 7 berührt nur Mandant 7 | F-06 |
| `TST-ENG-REC-DEADLINE-1` | Recovery mit Budget bricht an Seitengrenze ab, Wiederaufnahme vollendet; kein 30-s-Abbruch | F-07 |
| `TST-ENG-INTENT-GC-1` | Intent-Bestand bleibt beschränkt; Start-Scan seitenweise (Speicherspitze begrenzt) | F-10 |
| `TST-ENG-TASKS-1` | alle Tasks auf dem Tracker; Shutdown wartet; Worker-Panic ⇒ Zähler + `Degraded` | F-09 |
| `TST-ENG-CFG-1`, `TST-ENG-SECRET-1` | Validierungsmatrix §10.1; Passphrase zeroisiert, `Debug` redigiert | F-14 |
| `TST-ENG-REPAIR-ERASED-1` | gelöschtes Dokument taucht nach Crash+Öffnen in **keinem** Index auf | F-18, ENG-INV-09 |
| `TST-ENG-FEAT-1` | Feature-Matrix (einzeln, kombiniert, keine) baut und testet | §10.5 |

### 11.2 Eigenschaften, Crash, Loom, Mutation

- **Property (ENG-INV-06):** zufällige Operationsfolgen (Insert/Update/Delete/Relate) mit zufälligen Crashs gegen das Referenzmodell aus `testkit`; Endzustand nach `recover_on_open` stimmt mit Modell überein, `verify_integrity` ist sauber; Wiederholung der Recovery ändert nichts.
- **Engine-Crashmatrix `ENG-CP-1…`** (getrennt von MSA-`CP-1…CP-37`, läuft über `CrashVfs`, nicht über den Wrapper-Mock in `engine_recovery_crash_windows.rs`): 1 nach P4 vor C1 · 2 mitten in C1 (Torn Write) · 3 nach C1 vor A1 · 4 mitten in A1/Text · 5 mitten in A1/Graph · 6 mitten in A1/Vektor · 7 nach A1 vor V · 8 während Intent-GC · 9 zweiter Crash in Recovery · 10 zwischen Gate-Veröffentlichung und `mask_layers` · 11 Disk-voll (`ENOSPC`) in P4, C1, A1.
- **Loom:** Modelle aus §8.5.
- **Mutation:** `commit_model.rs`, `recover_on_open`/`converge`, `AbandonedTxQueue` in `mutants-guarantees.toml` aufnehmen (Datei existiert ✔); Schwelle: alle Mutanten in diesen Modulen getötet.
- **Fuzz:** Intent-Decoder (v1/v2), `converge` mit beliebigen Storage-/Indexzuständen.

### 11.3 Messungen (Optimierungsfokus aus `AGENTS.md`)

Benchmarks in `benchmarks/contextra-bench`: Fsync je Commit (Soll 1), p50/p99-Commit-Latenz je Dokumentgröße, Gesamtkosten je Schreibpfad über alle Indizes, Sperr-Wartezeit je Shard, Redo-Dauer je 10 000 Dokumente, Erase-Last unter Schreiblast. Ergebnisse als Beleg für ENG-D-06 und ENG-D-09.

---

## 12. Arbeitspakete

**Regeln (MSA §9, §10.2):** je Zeile ein Branch; jeder Commit kompiliert; S1-Tests zuerst, rot gesehen; Feature-Matrix, Clippy `-D warnings`, `fmt`, `deny` grün; Baseline-Ratsche wächst nie; kein `#[ignore]` ohne Verweis.

| WP | Inhalt | Befunde | Nach | Abnahme (zusätzlich zur DoD) |
| --- | --- | --- | --- | --- |
| **ENG-WP-00** | Baseline und Doku-Wahrheit: CI-Job `build/test/clippy/fmt/deny` für `contextra-engine` (MSA 0.1), Skript setzt `Ring 3` in 78 Kopfkommentaren, README/`AGENTS.md` korrigieren (W-01…W-08), Gate D (Ring, Features, „compute pool“) | W-01…W-12, F-21 | — | CI rot bei Abweichung; Gate D mit Rot-/Grün-Selbsttest |
| **ENG-WP-01** | Lint- und Format-Grün: 10 Slicing-/Indexing-Fehler (`strip_prefix`, `get`), `Instant::now` → `Clock`, 19× `HashSet/HashMap` (→ `BTreeSet` oder `AHashSet` mit `// allow:`), `allow(dead_code)`, Platzhalter-No-Ops → `FeatureDisabled` | F-12, F-13, F-19, F-20 | 00 | `cargo clippy -p contextra-engine --all-targets -- -D warnings` grün |
| **ENG-WP-02** | Testfundament: alle S1-Tests aus §11.1 geschrieben und **rot** gesehen; `CrashVfs`-Harness für `ENG-CP-*`; v1-Intent-Fixtures | F-01…F-09 | 00 | Rot-Protokoll je Test im PR |
| **ENG-WP-10** | Recovery §7: `recover_on_open`, `converge`, `verify_integrity`, `TextIndex::contains`/`GraphIndex::has_entity`, Wegfall des 30-s-Timeouts, kein `unwrap_or_default()` bei Markern, Öffnungsreihenfolge-Teil (Recovery nach Maskierung) | F-01, F-02, F-07, F-17, F-18 | 02 | `TST-ENG-OPEN-*`, `-REC-*` grün; Crash-Matrix 3–9 grün |
| **ENG-WP-04** | **E0** Treiber: `begin_purge` vor Layer, `fail()` auswerten, eine Schwelle (MSA K-45/46/47, A-4) | K-45…K-47 | 00, MSA 0.1 | `TST-DRV-ORDER-1`, `-FAIL-*`, `-RESET-1` |
| **ENG-WP-03** | Commit-Protokoll §6: Intent v2 (v1 lesbar), ein Commit-Punkt, `StagedTx` + `AbandonedTxQueue`, getrackte Phase C–V, `CommitReceipt`, neue Fehlerklassen (am Ende von `ContextraError`), Poison → Tx `Failed` | F-03, F-04, F-05, F-11, F-16 | 10 | `TST-ENG-COMMIT-ATOM-1`, `-CANCEL-*`, `-NOLOSTUPDATE-1`, `-MARKER-1` grün; Fsync je Commit = 1 (Benchmark) |
| **ENG-WP-08** | Lebenszyklus: `spawn_supervised`, Shutdown-Reihenfolge, `JoinError` auswerten, Backpressure über `Clock` | F-09 | 03 | `TST-ENG-TASKS-1`; G-7 auf ganzes Crate |
| **ENG-WP-05** | **E3/E2** Öffnungsreihenfolge §7.1 vollständig, Layer-Registrierung je Collection, `required_layers`, `NotReady`, Observer-Replay auf Tracker (K-48/49/53/58, A-6) | F-08 | 04, 08, MSA E1 | `TST-ENG-WIRE-1`, `-NOTREADY-1`, `TST-ENG-OPEN-ORDER-1` |
| **ENG-WP-06** | **E6** Scheduler, `ErasureId` aus `KeyMaterialSource`, `resume` (K-52/57, A-7/A-8) | — | 04 | `TST-DRV-SCHED-1`, `TST-ENG-ID-1` |
| **ENG-WP-07** | **E7** G-2 auf ganze Engine, Baseline-Abbau (K-55/56/59), Mandanten-Literale (F-06) + Gate G-T1, Log-Hygiene (§10.6), G-7…G-9 | F-06, K-55/56/59 | 05, 06 | Baseline schrumpft, G-T1 rot/grün getestet |
| **ENG-WP-11** | Konfiguration §10: `validate`, `SecretString`, Defaults, ungenutzte Abhängigkeiten entfernen (`hmac`, `sha2`, `bincode`, `blake3`, oder `zeroize` nutzen), Feature-Matrix, leere Features | F-14, F-15 | 00 | `TST-ENG-CFG-1`, `-SECRET-1`, `-FEAT-1`; `abhaengigkeits_budget.py` grün |
| **ENG-WP-09** | Sperrdauer/Shards (§6.7), nur mit Messung | F-11 | 03, §11.3 | Benchmark belegt Gewinn, Loom-Modell (c) grün |
| **ENG-WP-12** | Loom-Modul `commit_model.rs`, Property-/Fuzz-/Mutationstests (§11.2) | — | 03 | Mutanten getötet, Loom grün |

**Kritischer Pfad.** 00 → 02 → 10 → 03 → 08 → 05 (mit MSA E0→E1→E2 parallel) → 07. Begründung für 10 **vor** 03: Die Recovery nach §7 ist für v1 **und** v2 korrekt und behebt F-01/F-02 sofort und mit geringem Risiko; das neue Commit-Protokoll ruht auf ihr. **Auslieferungsstopp** (MSA K-33/E1) bleibt unberührt.

**Definition of Done je WP (Ergänzung zu MSA §10.2):** (1) `cargo test -p contextra-engine --locked` in der Feature-Matrix, (2) `cargo clippy -p contextra-engine --all-targets -- -D warnings`, (3) `cargo fmt --check`, (4) relevante `ENG-CP`-Punkte über `CrashVfs` grün, (5) Integrationstests `contextra` und `contextra-db` grün, (6) Doku/Anhang aktualisiert (Gate D), (7) keine neue Baseline-Zeile, (8) Messwert für Kosten je Schreibpfad dokumentiert, wenn das WP ihn berührt.

---

## 13. Entscheidungen und Errata

### 13.1 Entscheidungen (Vorschlag; bis Freigabe gilt der Vorschlag als Arbeitsstand)

| ID | Frage | Vorschlag | Folge |
| --- | --- | --- | --- |
| **ENG-D-01** | Atomaritätsmodell über vier Datenhaltungen | LSM-Wahrheit, ein Commit-Punkt, Vorwärts-Redo (§6). Verworfen: echtes 2PC mit persistentem Prepare in jedem Index (Indizes bieten keine Prepare-Durabilität), Kompensation nach Commit (F-03) | Intent v2, Recovery §7 |
| **ENG-D-02** | Fehlervarianten | `CommitUncertain`, `CommitDurableApplyPending`, `RecoveryIncomplete`, `FeatureDisabled`, jeweils **am Ende** von `ContextraError` (nach `Erased`, `NotReady`) | R-6 eingehalten, `types`-Änderung |
| **ENG-D-03** | Leseverhalten `Degraded` | Betroffene Collection: Suche fail-closed (`Err`), `get` über Storage erlaubt (Wahrheit), Schreiben abgelehnt; andere Collections unberührt | konsistent mit R-6 |
| **ENG-D-04** | Layer je Engine oder je Collection | je Collection (`required_layers` wird je Collection geprüft) | Erratum E-ENG-03 zu MSA §5.6 |
| **ENG-D-05** | `deletion_proof_active` | entfernen (immer `false`, widerspricht „Domänenreinheit“); Aufrufer in `db`/`contextra`/`mcp`/`bench` per `grep` prüfen \[?\] | Breaking, Version 0.1.0 erlaubt es |
| **ENG-D-06** | Shard-Zahl, Sperrdauer | 16 bleibt, bis Benchmarks Gewinn belegen | WP-09 |
| **ENG-D-07** | `EmbeddingBackend` | Default `None`; `Onnx` liefert `Err(FeatureDisabled)`, Variante in nächster Breaking-Runde entfernen | F-14, F-20 |
| **ENG-D-08** | „Compute pool“ | aus `AGENTS.md` streichen; falls nötig später begrenzter `spawn_blocking`-Pool als eigenes WP nach Messung | W-07 |
| **ENG-D-09** | Zahlenwerte der Konfigurationsgrenzen | nach Messung und Freigabe, bis dahin nur `dimension` fest | §10.1 |
| **ENG-D-10** | `tokio::time::sleep` im Produktivcode | nur über `Clock`-Port; Tests mit pausierter Zeit | R-3 |
| **ENG-D-11** | Poison in Staging-Mutexen | `std::Mutex` bleibt, Poison ⇒ Transaktion `Failed` (fail-closed), nicht `into_inner()` | F-16 |
| **ENG-D-12** | `DocId`-Kollision | als typisierter `Conflict{DocIdCollision}` melden (heute `Internal` mit „Support kontaktieren“, `insert.rs:~250`) | P-8 |

### 13.2 Erratum-Entwürfe gegen MSA v2.0 (nicht stillschweigend übernommen)

| ID | Inhalt |
| --- | --- |
| E-ENG-01 | §3.1: `engine` ≈16,0k Zeilen (`src/`), 30,5k mit Tests (nicht 23,1k) |
| E-ENG-02 | E-01: Ring-2-Bezeichnung steht in **78** Kopfkommentaren, nicht nur `lib.rs:3,5` |
| E-ENG-03 | §5.6: Layer-Registrierung (Schritt 4) hängt am Collection-Aufbau; Engine-Recovery liegt zwischen Schritt 5 und 6 (§7.1 dieses Dokuments) |
| E-ENG-04 | §5.3/§5.4: Engine-Befunde außerhalb der Löschkette (ENG-F-01…F-07, F-09) fehlen; MSA §5 behandelt nur Erase |
| E-ENG-05 | §8.1: Clippy-Ist der Engine = 10 Deny-Fehler; G-2/G-7 auf ganze Engine; neue Gates G-T1 (Mandanten-Literale) und D (Doku-Wahrheit) |
| E-ENG-06 | K-63: `docs/erasure/00–14` und `KONZEPT-LOESCHKETTE-FUNDAMENT.md` fehlen im Repo; dieses Dokument verweist deshalb nur auf MSA; zwei 797-KB-Interface-Spezifikationen gleicher Größe (`..._20261129.md` und ohne Datum) sind Duplikate und als „veraltet/generiert“ zu kennzeichnen oder eine zu entfernen |

---

## 14. Blinde Flecken und Prüfaufträge

### 14.1 Nicht untersucht (ehrliche Grenzen)

Statisch gelesen wurden: Commit-/Rollback-/Kompensationspfad, Intent-Recovery (zwei Pfade), Öffnungsreihenfolge, KV-Sperren, Erase-Runtime/-Treiber (Kopf), Konfiguration, ein Insert-Pfad, Lint-/Compiler-Ergebnisse. **Nur oberflächlich oder gar nicht** geprüft: Hybrid-Suche/Fusion/Query-Builder (Fehlersemantik bei Teilausfall eines Signals), Chunker und Triple-Extraktion, Export/Import, Konsolidierung/Percolation, Hyperedge- und Decay-Worker, `adapters/`, Update-/Delete-/KV-Pfade im Detail. Für diese Bereiche gelten ENG-INV-03, -06, -10 vorbehaltlos; Befunde dort sind **nicht ausgeschlossen**.

### 14.2 Prüfaufträge mit festgelegter Folge

| ID | Auftrag | Folge |
| --- | --- | --- |
| **P-1** | Wenden `repair`-Lesepfade (`storage.get`/`scan_prefix`) das `ReadGate` an? Test: gegatetes Dokument + Crash + Öffnen | nein ⇒ F-18 wird S1, Fix vor WP-10 |
| **P-2** | Ist `StorageEngine::commit` für mehrere Schlüssel crash-atomar? `CrashVfs`-Test im Store | nein ⇒ ENG-D-01 braucht Store-Zusicherung (Store-WP), §6 blockiert |
| **P-3** | Leere Features (`reranking`, `edge-reinforcement-learning`, `auto-extraction-opt-out`): `grep cfg(feature` und Einzelbau | ohne Code ⇒ entfernen oder verdrahten |
| **P-4** | Umfang Klartext-IDs in Logs zählen (`grep` auf `doc_id`/`key =` in `tracing`-Aufrufen) | Zählung in WP-07, Baseline anlegen |
| **P-5** | Lock-Reihenfolge `collections` ↔ `tenant_collections` im Code (alle Erwerbsstellen) | Umkehrung gefunden ⇒ S1 |
| **P-6** | Ist `RankedMutex` aus `contextra-sync` in der Engine nutzbar (Kante ist nach MSA §3.1/D-02 zu prüfen)? | nein ⇒ Debug-Assertion-Variante |
| **P-7** | Ist `drop_collection_with_erasure` atomar gegen Crash (K-44)? | nein ⇒ Teil von WP-07 |
| **P-8** | `EntityId`-Ableitung (8 Byte BLAKE3 laut Doc-Kommentar, `docid-128`-Feature): Kollisionswahrscheinlichkeit und Behandlung; Standard-Feature-Satz prüfen | Kollision möglich ohne Erkennung ⇒ S1 für Graph |
| **P-9** | `max_ram_mb` wird wo durchgesetzt? | nicht durchgesetzt ⇒ Validierung + Backpressure |
| **P-10** | Verhalten bei `ENOSPC` (Disk voll) im Commit und in Indizes | `ENG-CP-11` rot ⇒ §6.4-Zeile `C1`/`A1` anpassen |
| **P-11** | Nutzt der Import den Commit-Pfad (§6) oder schreibt er direkt? | direkt ⇒ gleiche Regeln erzwingen |
| **P-12** | Konsolidierungs-Intent (`Consolidation`) unter §7.3 abgedeckt? (`maintenance.rs:239,368` löscht Intents separat) | nein ⇒ Konvergenz auch dort |
| **P-13** | Wird `std::panic::catch_unwind` in `metrics_names.rs` (3×) zum Verschlucken von Panics genutzt? Semantik prüfen | ja ⇒ durch Fehlerrückgabe ersetzen |

### 14.3 Risiken

| Risiko | Gegenmaßnahme |
| --- | --- |
| Intent-v2 verliert Altbestände | Leser für v1 bleibt, Fixture-Test, `converge` ist formatunabhängig |
| Redo schreibt falschen Zustand in Index | Konvergenz nur aus gated gelesenem Storage; `verify_integrity` nach jedem Crashtest |
| `Degraded` blockiert Betrieb | Policy ENG-D-03, Metrik, `recover_collection()` als Betreiberweg |
| Änderung an `ports`/`types` bricht Abhängige | additive Methoden mit Pflichtimplementierung, `deny`-Lauf, Workspace-Build in jeder PR |
| Lock-Optimierung führt Rennen ein | nur mit Loom-Modell (c) und Benchmark (WP-09) |
| Testlauf in Umgebung mit knappem Speicher | Hinweis Anhang V: `CARGO_INCREMENTAL=0`, Zielverzeichnis bereinigen |
