# Contextra: Spezifikation der Löschkette (Ist-Stand `868a643`)

| Feld | Inhalt |
| --- | --- |
| **Code-Stand** | `868a643` (`main`, geklont von `github.com/tfufuz1/contextra`) |
| **Methode** | **Statische Quelltextanalyse.** Es wurde kein `cargo build`/`cargo test` ausgeführt (kein Cargo in der Analyseumgebung). Aussagen über Testergebnisse sind daher nicht belegt. |
| **Vergleichsbasis** | `docs/SPEC.md` §5 (Stand `b6c2716`), `docs/contextra-stabilisierung-implementierungsspezifikation.md`, `AGENTS.md` |
| **Nicht im Repo** | `docs/erasure/00–14`, `KONZEPT-LOESCHKETTE-FUNDAMENT.md` (laut `SPEC.md` referenziert, aber nicht vorhanden). Invarianten I-1…I-12 sind daher nur in der Kurzform aus `SPEC.md` §5.1 bekannt. |

**Beleg-Legende:** **[V-Q]** am Quelltext gelesen · **[H]** Schlussfolgerung aus dem Code, durch einen genannten Test zu falsifizieren · **[N]** nicht geprüft.

---

## 1. Kernaussage

Die Löschkette ist als **Fundament** (Typen, Ports, Store-Kernel mit Journal, Gate, Pending-Delete, LSM-Purge) weitgehend implementiert. Sie ist aber **nicht durchgängig bis in die oberen Schichten verdrahtet**. Das gilt für jede Löschung, nicht nur für Randfälle:

1. Im Produktionspfad ist **kein einziger sekundärer Layer** (Text, Vektor, Graph, Checkpoint) bei der Löschkette registriert.
2. Der Kernel stellt `purged = true` aus, **ohne** dass Text-, Vektor-, Graph- oder Checkpoint-Zeugen verlangt werden.
3. Der Verifikationszeuge des Stores prüft den **gesamten Mandanten-Präfix statt des gelöschten Scopes**.
4. Audit-Ledger, stabile Schlüsselwurzel und das Profil *Regulated* sind im Produktionspfad **nicht erreichbar bzw. wirkungslos**.
5. Der Checkpoint-Restore-Schutz ist im Produktionspfad **nicht scharf geschaltet**.

Solange diese Punkte offen sind, trägt die Aussage „gelöschte Daten sind physisch nicht auffindbar“ (`AGENTS.md`, SPEC §1) **nur für die LSM-Dateien des Stores**, und selbst dort ist der Nachweis (Zeuge) unzuverlässig. Eine Löschzusage gegenüber Nutzern wäre derzeit durch den Code nicht gedeckt (Root-Regel 8).

---

## 2. Komponenten der Löschkette

### 2.1 Inventar nach Schicht

| Ebene | Crate | Komponente | Ort | Aufgabe | Stand |
| --- | --- | --- | --- | --- | --- |
| Typen | `types` | `EraseTarget` (Document/Collection/Tenant), `ErasureState`, `Guarantee`, `ErasureException`, `ErasureStatus`, `ErasureError`, `ErasureProfile`, `ErasurePolicy` | `contextra-types/src/erasure.rs` | Datenmodell, Zustandsautomat (`can_transition_to`) | ✔ |
| Ports | `ports` | `ErasureKernel`, `ErasureLayer`, `ReadGate`, `LayerScanner`, `PrivilegedRead`, `ProgressSink`, `IoBudget`, `Cancel`, `KeyScope`, `ResolvedScope`, `WitnessLayer` | `contextra-ports/src/{erasure,gate}.rs`, `scanner/` | Verträge zwischen Schichten | ✔ |
| Krypto | `crypto` | `ErasureRoot`, `ErasureLabel` | `contextra-crypto/src/erasure_root.rs` | Schlüsselableitung für Journal/Ledger | ◐ implementiert, **ohne Verwender** |
| Kernel | `store` | `StoreErasureKernel` (`open_early`, `accept`, `publish_gate`, `begin_purge`, `purge_store`, `record_layer`, `seal`, `complete`, `fail`, `register_collapse`) | `contextra-store/src/erasure/mod.rs` | Zustandsautomat, Journal-Schreiber, Seal | ◐ |
| Journal | `store` | `Journal` (Frames, Torn-Tail, Poison) | `erasure/journal.rs` | Write-ahead-Protokoll der Aufträge (I-2) | ✔ |
| Gate | `store` | `StoreGate` (RAM-Snapshot, Epoche, `check`, `check_version`, `check_prefix`) | `erasure/gate.rs` | G1: Lesesperre, Schreibsperre | ✔ |
| Ledger | `store` | `StoreLedger` (HMAC-Kette, externer Pfad, Anchor) | `erasure/ledger.rs` | Audit-Nachweis | ◐ im Produktionspfad nicht aktiv |
| Pending-Delete | `store` | `PendingDelete` | `erasure/pending.rs` | Crash-sicheres Entfernen von Dateien (`remove_file`) | ✔ (nur Unlink, siehe LK-12) |
| Filter | `store` | `EraseFilter`, `CollapseMap` | `erasure/filter.rs` | Verwerfen gelöschter Versionen bei Compaction/Replay | ✔ |
| LSM-Purge | `store` | `purge_memtables`, `erase_compact_tick`, `erase_wal_cut`, `PrivilegedReader` | `erasure/purge_lsm.rs` | G3 für MemTable, SSTables, WAL | ◐ |
| Zeugen (Store) | `store` | `KernelStoreScanner` (Memtable, SSTable, WAL) | `erasure/purge_lsm.rs:714` | Verifikation vor `Sealed` | ✖ fehlerhaft (LK-03) |
| Gate-Einbindung | `store` | Prüfungen in Commit, Lesen, Scan, Compaction, Replay | `lsm/ops/{write,read,compaction}.rs`, `lsm/{commit,scan,recovery}.rs`, `compaction/engine.rs` | G1 im Daten-Pfad | ◐ |
| MVCC | `mvcc` | Snapshot-Entzug (`revoke_covering`), Pin-Alterung | `contextra-mvcc` | Alte Lesesichten sperren | ✔ |
| Treiber | `engine` | `ErasureDriver` (`accept_and_gate`, `drive_job`, `purge_phase`, `collect_witnesses`, `verify_and_seal`, `on_failure`) | `erasure/driver.rs` | Saga über Layer und Store | ◐ |
| Registry | `engine` | `LayerRegistry`, `LayerOrder` (Text 10, Graph 20, Vector 30, Checkpoint 40) | `erasure/registry.rs` | Layer-Zuordnung pro Collection | ◐ **leer im Betrieb** |
| Resolver | `engine` | `ScopeResolverImpl` (`document`, `collection`, `tenant`) | `erasure/resolver.rs` | Löschziel → Schlüsselregeln | ◐ Lücken (LK-05) |
| Runtime/Worker | `engine` | `ErasureRuntime`, Worker, `EngineIoBudget`, `EpochCache`/Observer | `erasure/mod.rs`, `background_workers/erasure_worker.rs`, `erasure/{budget,caches}.rs` | Hintergrundarbeit, Drosselung | ✔ |
| Engine-API | `engine` | `erase`, `erase_status`, `erase_dry_run`, `register_erasure_layer`, `register_erasure_observer`, `drop_collection_with_erasure` | `erasure/api.rs`, `contextra_impl/collections.rs` | Einstiegspunkte | ◐ |
| Layer Text | `text` | `TextErasure`, `TextScanner` | `contextra-text/src/erasure.rs` | G3 für Textindex | ◐ **nicht verdrahtet** |
| Layer Vektor | `vector` | `HnswErasure`, `HnswScanner` | `contextra-vector/src/compat/erasure.rs` | G1/G3 für HNSW | ◐ **nicht verdrahtet**, nur RAM |
| Layer Graph | `graph` | – (nur alter `Purger`: `graph_purger`) | `contextra-graph/src/purger.rs` | – | ✖ **fehlt** |
| Layer Checkpoint | `checkpoint` | – (nur Restore-Sperre `ensure_restore_allowed`) | `contextra-checkpoint/src/store.rs` | – | ✖ **fehlt** |
| Fassade | `contextra` | `Contextra::erase` (Re-Export), Builder `erasure_config`/`erasure_profile` | `contextra/src/builder.rs` | Konfiguration | ◐ Profil wirkungslos (LK-09) |
| Protokoll | `mcp` | `contextra_erase`, `contextra_erase_status`, `contextra_erase_dry_run` | `contextra-mcp/src/tools_erase.rs` | Agentenzugang | ✔ (Tenant-Erase bewusst abgelehnt) |
| Testwerkzeuge | `testkit` | Mocks, Modell, Konformanzsuite, Loom, `CrashVfs` | `contextra-testkit/` | Prüfinfrastruktur | ✔ |
| Gates | `tools` | `erasure_gates.py` (G-1…G-9) | `tools/` | statische Regeln | ✔ [N] nicht ausgeführt |

### 2.2 Zustandsautomat (aus `contextra-types`, verifiziert)

```text
Requested → Planned → Gating → Gated → [KeysDestroying] → Purging → Verifying → Sealed → Completed
   Seitenzustände: Failed{layer,attempt}, Quarantined{layer}
   Failed → Purging | Verifying | Quarantined;  Quarantined → Purging
   Verifying → Purging (Rest gefunden) | Sealed | Failed
```

`reached()`: ab `Gated` ist `gated = true`; erst `Sealed`/`Completed` setzt `purged = true`. `crypto_erased` wird vom Zustandsautomaten nie gesetzt, sondern vom Kernel über `keys_destroyed` (Stufe 2, nicht implementiert).

---

## 3. Ablauf Ende-zu-Ende

### 3.1 Soll (aus SPEC §5.6)

```text
MCP/Fassade → Engine.erase()
  1 Resolver: Ziel → ResolvedScope (KeyScope + DocScopes)
  2 kernel.accept        (Journal: Plan durabel, I-2)
  3 kernel.publish_gate  (GateIntent durabel → Gate im RAM unter commit_mutex → Gated durabel)
  4 Observer + Layer.on_gate (RAM-Maskierung aller Schichten)
  5 Worker, je Auftrag ein Tick: Text → Graph → Vektor → Store → Checkpoints
  6 Verifikation: Zeugen aller erwarteten Layer; Rest > 0 → zurück zu 5
  7 kernel.seal (Ledger zuerst, dann Journal) → Complete (Gate-Ende)
```

### 3.2 Ist (am Quelltext verifiziert)

```text
Engine.erase()                                             api.rs
  Resolver (Document/Collection/Tenant)                    ✔ (Lücken: LK-05)
  accept_and_gate → accept + publish_gate                  ✔
     publish_gate: GateIntent → [commit_mutex] Gate-Snapshot → Gated    ✔
  mask_layers → Registry LEER → nichts                     ✖ LK-01
  Worker: purge_phase
     Layer-Schleife → Registry LEER                        ✖ LK-01
     purge_store (MemTable → Compaction → WAL-Cut)         ◐
     Checkpoint-Layer → Registry LEER                      ✖ LK-01, LK-04
  Verifikation: kernel.store_scanners() + (leere) Layer    ✖ LK-02, LK-03
  seal: expected_layers = {Memtable, SSTables, WAL} fest   ✖ LK-02
  Ledger: nie aktiv (ledger_path = None)                   ✖ LK-08
  Complete
```

---

## 4. Verdrahtungsmatrix (Kante für Kante)

| Kante | Erwartung | Ist | Beleg |
| --- | --- | --- | --- |
| Engine → Registry | Layer pro Collection beim Anlegen/Öffnen registrieren | **Registry bleibt leer** | `contextra_impl/lifecycle.rs:129–131` (`LayerRegistry::default()`); `register_erasure_layer` (`api.rs:241`) hat keinen Produktivaufrufer **[V-Q]** |
| Engine → Text | `TextErasure` je Collection-Index | nicht registriert | Suche nach `TextErasure` außerhalb `text`/Tests: kein Treffer **[V-Q]** |
| Engine → Vektor | `HnswErasure` je Index | nicht registriert | wie oben für `HnswErasure` **[V-Q]** |
| Engine → Graph | `GraphErasure` | **existiert nicht** | Suche `GraphErasure`: kein Treffer **[V-Q]** |
| Engine → Checkpoint | `CheckpointErasure`, Gate am `CheckpointStore` | **existiert nicht**; `with_gate` nur in Tests | `checkpoint/src/store/tests.rs:157` ist einziger Aufrufer **[V-Q]** |
| Kernel ← Layer-Zeugen | `expected_layers` = registrierte Layer | fest `{LsmMemtable, SsTableAllLevels, WalAllSegments}` | `store/src/erasure/mod.rs:951–957`, genutzt in `accept` **[V-Q]** |
| Seal → Pflicht-Layer | `required_layers` (A-6) | **nicht vorhanden** | Suche `required_layers` im Nicht-Testcode: kein Treffer **[V-Q]** |
| Store → Gate (Schreiben) | Ablehnung vor Seq-Vergabe | ✔ `check_erasure_gate_for_staged_ops`; Late-Apply nur Zähler | `lsm/ops/write.rs:383–405`, `lsm/commit.rs:100–110` **[V-Q]** |
| Store → Gate (Lesen/Scan/Compaction/Replay) | blockiert | ✔ je eine Prüfstelle | `read.rs:105`, `scan.rs:100`, `compaction.rs:130`, `recovery.rs:350` **[V-Q]** |
| Store-Start → Kernel | konfigurierbar (Ledger, Wurzel, Anchor) | hartkodiert | `lsm/recovery.rs:228–240` **[V-Q]** |
| Fassade → Profil | `Regulated` setzt Pflichten durch | **wirkungslos** | `builder.rs:177–178` setzt das Feld; weder `engine` noch `store` lesen es **[V-Q]** (Suche nach `Regulated`/`.profile`) |
| Fassade → Erase-Resume | `erase_resume` (A-8) | **nicht vorhanden** | Suche `erase_resume`: kein Treffer **[V-Q]** |
| MCP → Engine | erase, status, dry_run | ✔; Tenant-Erase abgelehnt; `allow_erase` und `confirm` Pflicht | `mcp/src/tools_erase.rs` **[V-Q]** |

---

## 5. Befunde (neu am HEAD bestätigt)

Schwere: **S1** Löschzusage falsch oder Kette wirkungslos · **S2** Härtung.

| ID | Schwere | Befund | Folge | Beleg |
| --- | --- | --- | --- | --- |
| **LK-01** | S1 | Keine Layer im Betrieb registriert | Text-RAM-Struktur, HNSW (RAM und Datei), Graph, Checkpoints werden von `erase` nie berührt. Der Kommentar in `collections.rs:329–330` („HNSW, Graph, Checkpoints … werden von der Kette bereinigt“) ist **falsch** | siehe §4 **[V-Q]** |
| **LK-02** | S1 | `expected_layers` fest auf drei Store-Layer; Zeugen registrierter Layer gehen im `seal` nicht in `purged` ein | `purged = true` ohne Text/Vektor/Graph/Checkpoint-Nachweis. Verletzt DoD 8 („ohne Pflicht-Layer nie `purged = true`“) | `store/src/erasure/mod.rs:951`, `seal` ab `:1296` **[V-Q]** |
| **LK-03** | S1 | `KernelStoreScanner` prüft `TenantKeyCodec::new(ctx.tenant_id).scan_prefix()` statt der Scope-Regeln; `target` wird ignoriert | **[H]** Bei Document-/Collection-Erase in einem Mandanten mit weiteren Live-Daten zählt jeder Live-Schlüssel des Mandanten als Rest → dauerhaft `remaining > 0` → Retry bis Quarantäne. Bei Tenant-Erase funktioniert die Logik | `purge_lsm.rs:719–790`; Memtable-Zähler per `starts_with(tenant_prefix)`. **Falsifikation:** Test „erase(Document) bei vorhandenem Nachbardokument im selben Mandanten erreicht `Sealed`“ |
| **LK-04** | S1 | Checkpoint-Gate nie gesetzt, Layer fehlt, kein Erasure-Floor (A-5/K-54) | `restore_checkpoint` → `rollback_to_tx` kann gelöschte Daten wiederherstellen. Selbst mit Gate prüft `ensure_restore_allowed` nur den Meta-Schlüssel `{ns}:checkpoint:{name}` | `checkpoint/src/store.rs:464`, `~800–812` **[V-Q]** |
| **LK-05** | S1 | Resolver deckt nicht alle Datenorte: Collection-Scope enthält `__col:`, `__txt:`, `__graph:prov:`, `__col_idx:`, **nicht** `__graph:entity:`, `__graph:edge:`, `__graph:community:`, `__graph:hyperedge*`, `__rel:`. Document-Scope enthält Nutzerschlüssel, Dokument-Rückschlüssel, Textschlüssel (`scope_keys_for`), Relationsschlüssel mit dem Dokument, Provenienz-Eintrag; **nicht** die daraus abgeleiteten Graph-Entitäten/Kanten. `unprovenanced` wird stets mit `0` übergeben | Graph-Daten einer Collection bzw. eines Dokuments überleben `erase` (Matrix Zeile 13). Keine Ausnahme „Unprovenanced“ im Status | `resolver.rs`, `api.rs` (`resolve_erase_plan`) **[V-Q]** |
| **LK-06** | S1 | `HnswErasure` entfernt nur im RAM (`index.remove`, Tombstone, Zeroize) und meldet `bytes_freed: 0`; persistierte HNSW-/DiskANN-Dateien, Quantisierungs-Codebook und mmap werden nicht neu geschrieben | Vektorbytes bleiben auf Disk bis zum nächsten regulären `save` (Matrix Zeile 12) | `vector/src/compat/erasure.rs:97–190` **[V-Q]** |
| **LK-07** | S1 | `open_early` bekommt `OsKeyMaterialSource` und zieht den PRK **bei jedem Start neu** | `erasure_log_key`/`ledger_key` instabil: `erasure_id_hmac` nach Neustart nicht korrelierbar (K-64); ein bestehendes Ledger wäre nicht mehr verifizierbar. `ErasureRoot` in `crypto` hat keinen Verwender (A-2) | `lsm/recovery.rs:228–238`, `erasure/mod.rs:392–401` **[V-Q]** |
| **LK-08** | S1 | Ledger im Produktionspfad nie aktiv: `StoreErasureConfig::for_data_dir` (`ledger_path = None`, `require_external_ledger = false`), `anchor = None`, keine Konfigurationsmöglichkeit über `LsmConfig` | Kein Audit-Nachweis. Pflicht des Profils *Regulated* (externes Ledger) nicht erfüllbar | `lsm/recovery.rs:226–240` **[V-Q]** |
| **LK-09** | S1 | `ErasureProfile::Regulated` wird gesetzt (`builder.rs:177`, `collection_profile.rs:201`), aber nirgends durchgesetzt | Ein als „Regulated“ konfigurierter Betrieb erhält keine Verschärfung (Pflicht-Layer, Windows-Verweigerung, externe Wurzel) | Suche in `engine`/`store` **[V-Q]** |
| **LK-10** | S1 | WAL-Zeuge liest nur das **aktive** WAL (`wal.path()`) und sucht den Mandanten-Präfix im Rohbyte-Strom | Versiegelte/wartende WAL-Segmente werden nicht verifiziert (K-51). Im verschlüsselten WAL-Modus kann der Präfix im Klartext nie auftreten, der Zeuge meldet systematisch 0. Im Klartext-Modus zählt jeder Live-Eintrag des Mandanten als Rest | `purge_lsm.rs:765–780` **[V-Q]**. Ein anderer Scanner (`store/src/scanner/wal.rs`) listet alle `wal-*.log`, wird aber vom Kernel nicht benutzt **[V-Q]** |
| **LK-11** | S2 | `ErasureId` aus Uhr-gesätem `SeededRng` (K-52); jedes `erase()` zieht eine neue Id, es gibt keine Deduplizierung gleicher Ziele | Vorhersagbare Ids, Mehrfach-Aufträge für dasselbe Ziel | `erasure/mod.rs` (`ErasureRuntime::start`), `api.rs` (`new_id`) **[V-Q]** |
| **LK-12** | S1 (Aussagegrenze) | G3 entfernt Dateien nur per `remove_file`; `ErasureStatus` hat kein Feld für die Medienebene (K-61) | `purged = true` bedeutet „aus dem Namensraum entfernt“, nicht „Bytes unwiederherstellbar“. Es gibt keine Ausnahme `MediaResidue` | `erasure/pending.rs`, `types/src/erasure.rs` (`ErasureStatus`) **[V-Q]** |
| **LK-13** | S2 | Treiber verwirft Fehlerergebnisse: `let _ = self.kernel.fail(...)` an drei Stellen (`accept_and_gate`, `on_failure` ×2) | Ein fehlgeschlagenes `fail` (z. B. Journal-Poison) bleibt unsichtbar (Gate G-8) | `engine/src/erasure/driver.rs` **[V-Q]** |
| **LK-14** | S2 | Kein `erase_resume` (A-8): einziger Weg aus `Quarantined` fehlt | Quarantänierte Aufträge bleiben dauerhaft hängen; `wait_purged` meldet Fehler | Suche **[V-Q]** |
| **LK-15** | S2 | `mask_layers`-Fehler werden nur geloggt, nicht als „unmasked“ geführt; die Spezifikation verlangt, dass Lesepfade bis zur erfolgreichen Maskierung `NotReady` liefern | RAM-Layer können nach Neustart kurz unmaskiert sein, solange das Store-Gate allein schützt | `driver.rs` (`mask_layers`) **[V-Q]**; `NotReady` im Lesepfad **[N]** |

**Positiv verifiziert (Fundament):**
- Write-ahead: `GateIntent` wird vor dem RAM-Gate durabel (`publish_gate`), `Gated` danach; ein Journalfehler setzt `JournalPoisoned` und lässt das Gate aktiv (fail-closed).
- Gate-Veröffentlichung unter `commit_mutex` (Rang 200): laufende Commit-Batches sind damit gegenüber dem Gate serialisiert.
- Schreibablehnung (`Erased`) vor der Sequenzvergabe; Replay, Compaction, Lesen und Scan prüfen das Gate.
- Journal-Recovery mit Torn-Tail-Kürzung; unlesbare Historie ⇒ Gate fail-closed.
- Tenant-Erase widerruft Snapshots (`revoke_covering`).
- Löschschutz im MCP: `allow_erase`, `confirm = true`, Tenant-Scope abgelehnt, `default`-Collection abgelehnt.

---

## 6. Datenort-Matrix (Ist am HEAD)

Eine Zeile gilt erst als **geschlossen**, wenn G1, G3, Zeuge und Crash-Test belegt sind. Die Spalte „Ist“ bewertet nur, was ich im Code gelesen habe. Crash-Tests habe ich nicht ausgeführt **[N]**.

| # | Datenort | G1 (Sperre) | G3 (Entfernen) | Zeuge | Ist |
| --- | --- | --- | --- | --- | --- |
| 1 | Commit-Pfad in flight | ✔ vor Seq-Vergabe | n. a. | n. a. | ◐ Late-Apply nur Zähler (`erasure_late_apply_total`) |
| 2 | WAL aktiv | ✔ (Replay-Filter) | ◐ `erase_wal_cut` | ✖ LK-10 | offen |
| 3 | WAL versiegelt/pending | ✔ | ◐ | ✖ LK-10 | offen |
| 4 | MemTable | ✔ | ✔ `purge_memtables` | ✖ LK-03 | ◐ |
| 5 | SSTables inkl. Index/Bloom | ✔ | ✔ `erase_compact_tick` | ✖ LK-03 (nur Min/Max-Bereich) | ◐ |
| 6 | Block-Cache | ✔ | ✔ `evict_file` laut SPEC **[N]** | – | ◐ |
| 7 | Manifest (Min/Max, alte Generationen) | – | ◐ | ✖ kein Zeuge | offen |
| 8 | MVCC/Snapshots/Pins | ✔ | ✔ | – | ✔ |
| 9 | Journal-Plan, Pending-Delete, `*.erase.tmp` | – | ✔ nach `Completed` | – | ✔ |
| 10 | Ledger | – | – | – | ✖ LK-07, LK-08 |
| 11 | Text-Index (RAM `resident_index`, `plb:`, Stats) | ✖ | ◐ nur LSM-Schlüssel über Scope | ✖ | ✖ LK-01 |
| 12 | HNSW (RAM, Quantisierung, Dateien) | ◐ nur wenn Layer läuft | ✖ nur RAM | ✖ | ✖ LK-01, LK-06 |
| 13 | Graph (Entitäten, Kanten, Hyperkanten, Communities) | ✖ | ✖ | ✖ | ✖ LK-05 |
| 14 | Checkpoints, Klone, Orphans | ✖ | ✖ | ✖ | ✖ LK-04 |
| 16 | Engine-Caches | ✔ Observer | ✔ `caches.rs` | – | ◐ Replay beim Start K-53 **[N]** |
| 17–20 | Logs, Antworten in Flug, Prozessspeicher, externe Kopien | – | – | – | Garantiegrenze; nur teilweise als `exceptions` ausgewiesen (immer `OutOfScopeExternalCopies`) |
| 21 | Medienebene (freie Blöcke) | – | ✖ nur Unlink | ✖ | ✖ LK-12 |

---

## 7. Soll-Spezifikation der Verdrahtung (verbindlich für die Umsetzung)

Dieser Abschnitt beschreibt, was die Kette erfüllen muss, damit „lückenlos“ gilt. Er ergänzt `SPEC.md` §5 und ändert sie nicht.

### 7.1 Registrierung (schließt LK-01)

- Beim Anlegen oder Öffnen **jeder Collection** registriert die Engine in fester Reihenfolge `TextErasure`, `GraphErasure`, `HnswErasure` (und `CheckpointErasure` sobald vorhanden) über `register_erasure_layer`.
- Registrierung geschieht **vor** der Freigabe der Lesepfade und **vor** dem Start des Workers (Startreihenfolge SPEC §5.6, Schritt 4 vor 5–7).
- Ein Test (`TST-ENG-WIRE-1`) legt eine Collection an und prüft, dass `registry.layers_for(scope)` für Document-, Collection- und Tenant-Scope alle erwarteten Layer enthält. Der Test wird rot, wenn die Registrierung entfernt wird.
- Der irreführende Kommentar in `collections.rs` wird erst entfernt, wenn der Test grün ist.

### 7.2 Pflicht-Layer und Seal (schließt LK-02)

- `ErasureConfig.required_layers` (A-6). Der Kernel übernimmt `expected_layers` aus den **registrierten** Layern des Auftrags plus den drei Store-Layern. Er darf `purged = true` nur setzen, wenn für jeden Pflicht-Layer ein Zeuge mit `remaining == 0` und gültiger Technik vorliegt.
- Fehlt ein Pflicht-Layer: `ErasureError::LayerMissing` bei `accept`.
- Profil *Standard*: fehlende Layer werden als `exceptions += FeatureDisabled{layer}` ausgewiesen, `purged` bleibt `false`.
- Profil *Regulated*: Pflicht-Layer `{Text, Vector, Graph, Checkpoints}`; fehlt einer, wird der Auftrag abgelehnt.

### 7.3 Scope-treuer Zeuge (schließt LK-03, LK-10)

- `LayerScanner::scan` bekommt den `ResolvedScope` (oder die Regelmenge) und zählt nur Einheiten, die von `KeyScope::contains` erfasst werden.
- SSTable-Überlappung nicht nur über Min/Max (`TST-STORE-SST-3`), sondern über einen Block-/Index-Scan der Kandidaten.
- WAL-Zeuge über **alle** `wal-*.log`-Segmente inklusive `pending_sealed_wals`. Im verschlüsselten Modus über entschlüsselte Records (Technik `Structural` nur, wenn Entschlüsselung unmöglich, mit Abschlag in `Guarantee`).
- Neuer Test: Document-Erase mit Nachbardokument im selben Mandanten erreicht `Sealed` und lässt das Nachbardokument intakt.

### 7.4 Schlüsselwurzel und Ledger (schließt LK-07, LK-08, LK-09, LK-11)

- `ErasureRootProvider` mit `FileErasureRoot` (`<erasure_dir>/root.key`, Modus `0600`, atomar + `sync_dir`, nur beim allerersten Start erzeugt). Fehlt die Wurzel bei vorhandenem Journal oder Ledger: Start verweigert, nie stille Neuerzeugung (A-2).
- `LsmConfig` erhält eine Erasure-Konfiguration (Pfad Ledger, `require_external_ledger`, Wurzelquelle, Anchor). `recovery.rs` übernimmt sie statt `for_data_dir`.
- `ErasureProfile::Regulated` wird im Store-Start und im Engine-Start durchgesetzt: externes Ledger Pflicht, externe Wurzel Pflicht, `StaticKeyMaterialSource` verboten, Pflicht-Layer (7.2), Windows verweigert.
- `ErasureId` über `KeyMaterialSource` (OS-CSPRNG), `SeededRng` nur in Tests (A-7).

### 7.5 Vollständiger Scope (schließt LK-05)

- Collection-Scope ergänzt um alle Graph-Präfixe der Collection bzw. des Mandanten (`__graph:entity:`, `__graph:edge:`, `__graph:community:`, `__graph:hyperedge:`, `__graph:hyperedge_by_entity:`, `__rel:`). Da Graph-Schlüssel mandantenweit liegen (K-38), ist zuerst `CsrGraphConfig.key_prefix` pro Collection zu setzen (Handoff X-02 in `contextra-graph/STATUS.md`). Bis dahin darf Collection-Erase **nicht** `purged = true` melden, sondern weist `exceptions += NotMeasured{Graph}` aus.
- Document-Scope: Graph-Bereinigung über die Provenienz (`DocEdgeIndex`): alle Kanten, deren `source_doc_ids` ausschließlich dieses Dokument enthalten, werden entfernt; gemischte Kanten verlieren nur den Beleg. Entitäten ohne verbleibende Kante und ohne Beleg werden entfernt. `unprovenanced` wird aus dem Altbestand tatsächlich gezählt und als Ausnahme ausgewiesen.

### 7.6 Layer-Inhalte

- **Text:** RAM-Struktur (`resident_index`, `plb:`, `meta:stats`) wird über `TextErasure` bereinigt. Konformanzsuite C1–C8 muss grün sein.
- **Vektor:** `HnswErasure::purge` schreibt die persistierten Dateien ohne die gelöschten Einträge neu (`erase_and_persist`), entlinkt die Vorgängergeneration über Pending-Delete und prüft Codebook/Quantisierung (`TST-VEC-CB-1`). Interaktion mit `INV-VEC-ZEROIZE-1`: siehe Prompt 3 (Epoch-Drain).
- **Graph:** neuer `GraphErasure` in `contextra-graph` (Layer-Name `LAYER_GRAPH`/`WitnessLayer::CsrGraph`), arbeitet auf dem veröffentlichten Snapshot und der Provenienz. Publikation nur über `commit`/`compact` (DEC-03).
- **Checkpoint:** `CheckpointErasure` mit Taint-Politik (`Drop`/`Rewrite`/`LegalHold`), Erasure-Floor (A-5): `restore_checkpoint` liefert `Erased`, wenn `gated_seq > meta.seq_no` und der Checkpoint nicht neu geschrieben wurde. Das Gate wird beim Aufbau des `CheckpointStore` in der Engine **immer** gesetzt (`with_gate`).

### 7.7 Ausweis der Garantiegrenze (schließt LK-12)

- `ErasureStatus.media` mit `Unlinked | Overwritten | CryptoErased` und `exceptions += MediaResidue`, solange nur `remove_file` stattfindet. Dokumentation und MCP-Antwort dürfen „physisch gelöscht“ nur für `Overwritten`/`CryptoErased` behaupten.
- `exceptions` enthält zusätzlich Prozessspeicher (Zeile 19) als Dauergrenze.

### 7.8 Treiber-Härtung (schließt LK-13, LK-14, LK-15)

- Alle Ergebnisse von `fail`, `record_layer`, `on_gate` werden ausgewertet. Fehler ⇒ typisierter Zustand, nie `let _ =`.
- `erase_resume(id)` als einziger Weg aus `Quarantined`, **kein** MCP-Werkzeug.
- Schlägt `mask_layers` fehl, gilt der Auftrag als „unmasked“ und die Lesepfade liefern `NotReady` bis zur erfolgreichen Wiederholung.

---

## 8. Querbeziehung zu den vier Agenten-Prompts (`contextra-agenten-prompts.md`)

- **Prompt 2 (`contextra-store`, `CommitOrderGate`):** Die Gate-Veröffentlichung hängt verifiziert an `commit_mutex` (`publish_gate`). Wird `commit_mutex` während der Disk-I/O freigegeben, muss die Gate-Prüfung **in der Ausführungsphase (`Turn`)** vor `wal.append_batch` wiederholt werden (K-1), und `publish_gate` muss auf `gate.quiesce()` warten. Sonst entsteht ein Zeitfenster, in dem ein bereits validierter Commit nach Gate-Veröffentlichung noch ins WAL geschrieben wird. **Dieser Punkt ist im Prompt 2 bisher nicht enthalten und sollte ergänzt werden.**
- **Prompt 3 (`contextra-vector`):** Die Zeroize-Entscheidung (a) „Epoch-Drain“ ist die Voraussetzung für einen deterministischen G3 im Vektor-Layer (7.6).
- **Prompt 1 (`contextra-graph`):** Die Entkopplung von Staging und Snapshot (DEC-03) ist Voraussetzung für `GraphErasure`.
- **Prompt 4 (`contextra-engine`):** Die Teilaufgaben `tdel_3` und D-06 prüfen Löschverhalten, ersetzen aber nicht 7.1–7.8.

---

## 9. Arbeitspakete (disjunktiv nach Crate, Reihenfolge nach Abhängigkeit)

| Paket | Crate(s) | Inhalt | Schließt | Abhängig von |
| --- | --- | --- | --- | --- |
| **E-A** | `store` | Scope-treue Zeugen, alle WAL-Segmente, `expected_layers` aus Registrierung, `required_layers`, `LayerMissing` | LK-02, LK-03, LK-10 | – |
| **E-B** | `store`, `crypto` | `ErasureRootProvider`, `LsmConfig`-Erasure-Konfiguration, Ledger aktivierbar, Profil *Regulated* im Store | LK-07, LK-08, LK-09 (Store-Teil) | – |
| **E-C** | `graph` | `GraphErasure`, Provenienz-Bereinigung, `key_prefix` pro Collection | LK-05 (Graph-Teil) | Prompt 1 |
| **E-D** | `vector` | `erase_and_persist`, Datei-Rewrite, Codebook | LK-06 | Prompt 3 |
| **E-E** | `text` | Konformanzsuite voll, C8-Filter | LK-01 (Text-Teil) | – |
| **E-F** | `checkpoint` | `CheckpointErasure`, Floor, Gate-Pflicht | LK-04 | E-A |
| **E-G** | `engine` | Registrierung, Resolver-Erweiterung, `ErasureId`-Quelle, `erase_resume`, Treiber-Härtung, Profil *Regulated* im Engine-Start | LK-01, LK-05, LK-09, LK-11, LK-13–LK-15 | E-A…E-F |
| **E-H** | `types`, `ports`, `store`, `engine` | `ErasureStatus.media`, `MediaScrub`-Port | LK-12 | E-A |
| **E-I** | `contextra`, `mcp` | End-zu-End-Canary über alle Datenorte, Statusausgabe mit `exceptions`/`media` | Abnahme | E-G |

---

## 10. Abnahme „lückenlos“ (jeder Punkt braucht einen Test, der bei Verletzung rot wird)

1. **Registrierungs-Test:** Für jede Collection und jeden Scope enthält die Registry alle Pflicht-Layer (`TST-ENG-WIRE-1`).
2. **Seal-Test:** Ohne Zeuge eines Pflicht-Layers wird nie `purged = true` (Mutation: Layer entfernen ⇒ Test rot).
3. **Scope-Test:** Document-Erase mit Nachbardokument im selben Mandanten erreicht `Sealed`; Nachbar bleibt lesbar.
4. **Canary `T-DEL-1` über alle Orte:** Eindeutige Bytefolge in Dokument, Text, Vektor, Graph und Checkpoint schreiben, `erase`, alle Dateien durchsuchen: 0 Treffer, in Klartext- und verschlüsseltem WAL-Modus, **nach Neustart**.
5. **Restore-Test:** Checkpoint vor dem Erase wiederherstellen ⇒ `Erased`.
6. **Crash-Matrix** CP-1…CP-37 über `CrashVfs` für jeden neuen Schreibpfad (Root-Regel 4).
7. **Profil-Test:** *Regulated* ohne externes Ledger/Wurzel ⇒ Start verweigert; ohne Pflicht-Layer ⇒ `LayerMissing`.
8. **Wahrheits-Test (I-13):** `exceptions` und `media` entsprechen dem tatsächlich Geprüften.
9. **Gates G-1…G-9** grün; `let _ =` im Treiber entfernt.
10. **Medienebene:** `purged = true` wird in MCP/Fassade nie als „physisch unwiederbringlich“ formuliert, solange `media = Unlinked`.

---

## 11. Offene Verifikation und Grenzen dieser Analyse

- **Keine Testläufe.** Insbesondere `erasure_canary_matrix`, `erasure_kernel_e2e`, `deletion_e2e`, `loom_erasure` und `tools/erasure_gates.py` habe ich nicht ausgeführt. Der Zustand der Tests am HEAD ist **[N]**.
- **LK-03** ist eine Schlussfolgerung aus dem Scanner-Code **[H]**. Der genannte Test entscheidet.
- Nicht gelesen bzw. nicht vollständig geprüft: `StoreGate`-Implementierung im Detail (`gate.rs`, 731 Zeilen), `EraseFilter`-Semantik bei Mixed-Versionen, `erase_wal_cut` (Reihenfolge Manifest/WAL-Unlink, CP-37), `purge_lsm`-Fehlerpfade, `NotReady`-Verhalten der Lesepfade, Observer-Replay beim Start, die Konformanzsuite im `testkit`, MCP-Konfiguration der `confirmation token`-Option.
- Die Kommentare im Code und `docs/SPEC.md` sind teilweise älter als der HEAD. Wo sie dem Code widersprechen, gilt der Code (SPEC §2, Rangfolge).
- Dieses Dokument ändert keine Norm. Neue Entscheidungen (zum Beispiel Pflicht-Layer je Profil) gehören als Erratum in `docs/SPEC.md` Anhang A (Root-Regel 1).
