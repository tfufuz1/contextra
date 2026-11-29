# contextra-graph – Spezifikation Ist- und Soll-Zustand (CGS v1.0)

*Stand 29.11.2026 · Basis: `tfufuz1/contextra` `main`, HEAD `56f2fd43b` (neuer als der in `docs/SPEC.md` genannte HEAD `b6c2716`) · Status: Entwurf zur Freigabe · Autor-Rolle: Principal Rust Engineer*

> **Verifikationsgrenze.** Statische Lesung des Klons (Quelltext, `Cargo.toml`, `grep`, Skripte). **Nichts wurde kompiliert, gelinted oder ausgeführt** (kein Rust-Toolchain im Arbeitscontainer; Netz-Allowlist erlaubt nur den conda-forge-Umweg aus `AGENTS.md`). Kennzeichnung wie in `docs/SPEC.md`: **✔** per Datei/Symbol belegt · **◐** teilweise · **✖** offen/falsch · **[?]** statisch nicht entscheidbar, Prüfauftrag in §11. Belege: `Datei:Zeile` relativ zu `crates/contextra-graph/` bzw. Repo-Wurzel.

---

## 0. Lesekarte

| Abschnitt | Inhalt |
| --- | --- |
| §1 | Auftrag, Rolle, Nicht-Ziele, Rangfolge der Quellen |
| §2 | Ist-Inventar (Module, Features, Abhängigkeiten, Datenmodell, Tests) |
| §3 | Befundregister G-01…G-20 (Schwere, Beleg, Soll, Test, WP) |
| §4 | Soll-Architektur (Schichtung, Daten, Concurrency, Transaktion, Persistenz, Sichtbarkeit) |
| §5 | Soll-Erasure-Layer `GraphErasure` |
| §6 | Soll-Determinismus, Ressourcen, Fehler, Logging, API, Features |
| §7 | Invariantenkatalog INV-G-1…INV-G-18 mit Testzuordnung |
| §8 | Teststrategie und Gates |
| §9 | Arbeitsplan WP-G0…WP-G9 (abhängigkeitsgeordnet, Abnahme) |
| §10 | Widerspruchsregister (Doku ↔ Doku ↔ Code) |
| §11 | Blinde Flecken und Prüfaufträge P-G1…P-G14 |
| §12 | Entscheidungsregister D-G1…D-G6 (offen, mit Empfehlung) |

---

## 1. Auftrag und Rahmen

**Auftrag.** Crate `contextra-graph` maximal stabil, robust und sauber implementieren: Ist-Stand exakt beschreiben, Soll-Zustand normativ festlegen, Widersprüche und blinde Flecken benennen.

**Rolle im System (SPEC §3.1).** Ring 0 / Klasse A, Signal 3 der Hybrid-Suche: CSR-Graph, PPR, PathRAG, Hyperkanten, Community Detection, `EdgeProvenance`. Verbraucher: `contextra-engine` (`collection/mod.rs:39,278`, `contextra_impl/collections.rs:72,182`, `collection/relate.rs`, `crud/links.rs:90`, `maintenance.rs`), `contextra-db` (Dependency).

**Produktziele, die der Crate tragen muss (SPEC §1).** (a) Kein Datenverlust bei Crash; (b) gelöschte Daten ab `Gated` in allen Schichten unlesbar (G1) und ab `Sealed` physisch nicht auffindbar (G3); (c) kein Panic im Produktionspfad; (d) deterministische Testbarkeit (Zeit, Zufall, I/O injiziert).

**Nicht-Ziele.** Eigene Datei-I/O (Persistenz nur über `StorageEngine`); eigene Async-Runtime; Embedding/LLM-Aufrufe; Mandantenverwaltung; Änderung von `ports`/`types` außer den in §9 genannten Kanten.

**Rangfolge bei Konflikt (niedrigere Zahl gewinnt; übernommen aus SPEC §2, ergänzt).**

| Rang | Quelle |
| --- | --- |
| 1 | `docs/SPEC.md` (MSA v2.0) und `docs/ENTSCHEIDUNGEN.md` (Register gewinnt bei Widerspruch) |
| 2 | **Dieses Dokument** für alles, was `contextra-graph` betrifft und SPEC nicht regelt; bei Abweichung von Rang 1 ist Rang 1 maßgeblich und dieses Dokument zu korrigieren |
| 3 | `capabilities.toml`, `crates/contextra-graph/capabilities.fragment.toml` (müssen mit §3.1 SPEC übereinstimmen) |
| 4 | Code am HEAD samt grünen Tests |
| 5 | `README.md`, `API.md`, Modul-Doku, generierte Berichte (nur informativ) |

---

## 2. Ist-Inventar (HEAD `56f2fd43b`)

### 2.1 Umfang

- 22 439 Zeilen in `src/` (inkl. Inline-Tests), 64 Produktionsdateien ohne Test-Module. SPEC §3.1 nennt 22,4k ✔.
- 414 Test-Vorkommen (`#[test]`, `#[tokio::test]`, `proptest!`) im Crate; 13 Integrationstests in `tests/`; 2 Benches; 1 Fuzz-Target (`fuzz/fuzz_targets/fuzz_graph_persist.rs`); 1 Beispiel.
- Größte Module: `cascade.rs` 1092, `session_dag.rs` 1008, `hyperedge.rs` 796, `community.rs` 636, `consistency_enforcement.rs` 481, `path_rag/mod.rs` 480.

### 2.2 Modulkarte

| Bereich | Dateien | Zweck |
| --- | --- | --- |
| Kern-CSR | `csr/{graph_write,graph_read,graph_index,graph_persist,inner,visibility,path_graph,types}` | Zustand, Schreibpfad, `GraphIndex`-Impl, Persistenz, bitemporale Sichtbarkeit |
| PPR | `ppr/{mod,dense,forward_push,cost,snapshot,shadow_hook,types}`, `ppr_stream.rs`, `tl_hfd/*`, `apprh/*` | Personalized PageRank (dicht, Forward-Push, TL-HFD, APPRH), Schattenvergleich, Flip-Gates |
| PathRAG | `path_rag/{mod,k_path,snapshot}` | Pfadsuche, K-Path-Diffusion |
| Hyperkanten | `hyperedge.rs`, `hyperedge_suggest.rs`, `csr/graph_write/hyperedge.rs` | N-äre Relationen, Rollen, Star-Expansion |
| Community | `community.rs`, `csr/graph_read/communities.rs` | Louvain-artige Erkennung, virtuelle Hyperkanten-Knoten |
| Provenienz/Lösch | `provenance.rs`, `cascade.rs`, `purger.rs` | `DocEdgeIndex`, Supersede-Kaskade, Alt-`Purger` |
| Konsistenz | `consistency_enforcement.rs` | Prädikat-Konflikterkennung |
| Extraktion | `entity_extraction.rs` | Regelbasierte Relationsextraktion |
| Lernen/Health | `edge_reinforcement*.rs`, `percolation.rs` | Feature-gated |
| Session-DAG | `session_dag.rs` | Agent-Zustandsbaum (Feature `experimental-graph`, default an) |
| Sonstiges | `provider.rs` (`GraphProvider`, In-Memory), `arc_slice.rs`, `test_doubles.rs`, `error.rs` | |
| **Verwaist** | `contract.rs` | **In `lib.rs` nicht als Modul deklariert** (✖ G-09) |

### 2.3 Features (`Cargo.toml`)

`default = ["types-compat","ports-compat","experimental-graph"]`. Leere Marker: `docid-128`, `graph-connectivity-health`, `edge-reinforcement-learning`, `ppr-forward-push`, `k-path-diffusion`, `apprh-diffusion`, `experimental-graph`. `physio-percolation` ist Alias. Nur `types-compat` zieht Abhängigkeiten (`dep:contextra-types`, `dep:contextra-ports`).

### 2.4 Abhängigkeiten

- Intern: `contextra-types`, `contextra-ports` (optional, hinter `types-compat`).
- Extern: `bytes`, `parking_lot`, `tracing`, `ahash`, `serde`, `serde_json`, `bincode 1.3`, `blake3`, `arc-swap 1.7`, `scc 2`, `thiserror`. Dev: `tokio`, `tempfile`, `proptest`, `tracing-subscriber`, `futures`, `criterion`.
- `capabilities.fragment.toml`: `may_depend_on = []`, `transitional = ["types-compat","ports-compat"]` (Entfernung „Welle 6“). **SPEC §3.1 erlaubt `ports, types`** → Widerspruch Rang 1 ↔ Rang 3 (§10, W-02).
- Verbraucher-Kanten: `engine → graph` (Pflicht, SPEC ✔), `db → graph` (Cargo.toml:39; SPEC §3.3 nennt „Ist: nur dev“ → Statusdrift [?] P-G12).

### 2.5 Datenmodell

- `EntityId(u64)`, `DocId(u64|u128 mit docid-128)`, `TxId(u64)` aus `contextra-types`. `EntityId::from(&str)`: erst `parse::<u64>`, sonst BLAKE3-Hash, erste 8 Bytes (`ids.rs:387`) → String-Keys kollidieren mit Dezimalzahlen und untereinander mit Wahrscheinlichkeit 2⁻⁶⁴ je Paar.
- `GraphInner` (`csr/inner/mod.rs`): CSR-Basis (`offsets`, `targets`, `weights`, `tx_valid_froms/tos`, `business_valid_froms/tos`, `source_doc_ids`, `out_weight_sums`) + Delta (`pending_edges`, `tombstoned_edges`, `staged_*`) + Indizes (`id_map`, `reverse_map`, `doc_to_edges`, `hyperedges`, `doc_to_hyperedges`, `hyperedge_index`, `child_to_parents`, `communities`). Entity-Sentinel: `EntityId(0)` markiert freie Slots.
- Kante im CSR: `target, weight, tx_valid_{from,to}, business_valid_{from,to}, source_doc_id (genau eines)`. **Kein Label/Prädikat-Feld** (`csr/types.rs:102-122`, `PersistedEdgePayload` `types.rs:55-70`). Label wird nur für den Prädikat-Hash der Konsistenzprüfung genutzt (`graph_index/mutations.rs:123`) [?] P-G9.
- `EdgeProvenance.source_doc_ids: Vec<DocId>` existiert (`provenance.rs:21`), das CSR hält pro Kante nur **ein** `source_doc_id`; `DocEdgeIndex` ist ein zweiter, unabhängiger Index neben `GraphInner.doc_to_edges`.

### 2.6 Concurrency-Modell (Ist, aus Code)

`CsrGraph` (`csr/graph_write/mod.rs:22`): `inner: Arc<ArcSwap<GraphInner>>` (Leser, lock-frei), `write_state: Arc<Mutex<GraphInner>>` (ein Schreiber), `consistency_enforcer: Option<RwLock<_>>`, `doc_edge_index` (intern `RwLock<AHashMap>`), `cascade_queue: Arc<Mutex<VecDeque>>`, `last_tx_id: AtomicU64`. **Alle Felder `pub`.** Publikation: `InnerWriteGuard::drop` klont das **gesamte** `GraphInner` und speichert es per `ArcSwap::store`, sobald der Guard je `DerefMut` genutzt wurde (`csr/inner/mod.rs:140-162`). `lib.rs:11-20` beschreibt stattdessen „`parking_lot::RwLock`“ (✖ Doku-Drift).

### 2.7 Persistenz (Ist)

`csr/graph_persist.rs`: Schlüssel `__graph:entity:{id}`, `__graph:edge:{from}:{to}` (Dezimal-ASCII → `split_once(':')` ist sicher ✔), `__graph:community:{id}`, Tombstone-Marker `graph:entity:deleted:{id}` (**ohne** `__`-Präfix, `csr/types.rs:11`). Werte: `bincode` ohne Versionskennung, ohne Prüfsumme; Kanten-Payload mit drei Legacy-Fallbacks per Versuch-und-Irrtum-Deserialisierung. Laden = Vollscan `scan_prefix(b"")` über den **gesamten** Store mit JSON-Sniffing zur Re-Auswertung von `Supersedes`-Links (`graph_persist.rs:150-180`).

### 2.8 Lint- und Regelstatus (statisch; Skript `/tmp/scan.py`, Test-Module per Klammerabgleich entfernt)

| Regel | Befund |
| --- | --- |
| `unwrap`/`expect`/`panic!`/`todo!`/`unreachable!` in Produktion | **0** ✔ (R-1) |
| `unsafe` | 0 ✔, `#![forbid(unsafe_code)]` in `lib.rs:28` ✔ |
| `std::collections::HashMap/HashSet` | **21 Dateien** importieren sie (✖ R-3/P28); `scc::HashMap` in `hyperedge.rs:10` |
| `ahash::AHashMap/AHashSet` | 89 Vorkommen; Iterationsreihenfolge beobachtbar in `DocEdgeIndex::edges_for_doc` (`provenance.rs:77`) |
| Direkte Indexausdrücke `x[i]` | ≈109 Regex-Treffer (Obergrenze); Produktionsbeispiele `csr/graph_write/tombstone.rs:42-50`, `graph_index/mutations.rs` (`inner.entities[idx] = entity`), ✖ `clippy::indexing_slicing = deny` [?] P-G2 |
| `as`-Casts | 62 (warn) |
| `let _ =` | 4 (`hyperedge.rs`, `graph_persist.rs`, `graph_write/hyperedge.rs`, `graph_write/mod.rs`) |
| `unwrap_or_default` | 9 |
| `#[allow]` ohne `// allow: <ADR>` | 19 (`contract.rs` ×6, `session_dag.rs` ×7 `non_snake_case`, `edge_mutation.rs` ×3, `purger.rs` `#![allow(deprecated)]`, u. a.) |
| `tokio` in Produktion | 0 ✔ (R-5) |
| `std::fs`, `Instant::now`, `SystemTime`, `thread_rng`, `env` | 0 ✔ (R-3/R-4) |

---

## 3. Befundregister

Schwere nach SPEC: **S1** Löschzusage falsch / Datenverlust / Auslieferungsstopp · **S2** Härtung · **S3** Hygiene. Tests zu S1 müssen **vor** der Korrektur rot sein.

### 3.1 S1

| ID | Befund (Ist) | Beleg | Soll | WP |
| --- | --- | --- | --- | --- |
| **G-01** | **Kein Erase-Layer.** `GraphErasure`/`LAYER_GRAPH`/Zeuge fehlen (SPEC §5.3 ✖ bestätigt). Der Alt-Pfad `GraphPurger` (`purger.rs`) ist ein deprecated `Purger`, wird nicht aufgerufen und ist inhaltlich unzureichend (G-02). `tools/erasure_gates.py:27` verweist auf nicht existentes `src/erasure.rs` | `purger.rs:1-9`, `lib.rs` | §5 `GraphErasure` | G6 |
| **G-02** | **Purger löscht nicht, er maskiert nur Kanten.** (a) `tx_valid_to = TxId::MAX` (außerhalb `INTERNAL_BASE`-Bereich; `is_edge_visible` liefert für `as_of < MAX` „sichtbar“, nur die separate `tombstoned_edges`-Menge versteckt die Kante); (b) CSR-Arrays (`targets`, `weights`, `source_doc_ids`) und alle früheren `ArcSwap`-Generationen behalten die Bytes; (c) persistierte `__graph:edge:*`-Schlüssel bleiben → **Wiederaufleben nach Neustart** (`load_from_storage` lädt sie neu; `tombstoned_edges` wird nicht persistiert) – Verletzung I-3; (d) Entities, Hyperkanten, Communities, `doc_to_edges`, `doc_to_hyperedges`, `staged_*`, `cascade_queue` unberührt; (e) `bytes_freed = count × size_of::<(u32,u32,f32)>()` ist erfunden (I-6); (f) nur Scope „einzelne DocId“; Fehler beim Parsen von `target_id` ⇒ stilles `Ok(0)` (fail-open) | `purger.rs:34-60`, `csr/graph_write/tombstone.rs:22-65`, `csr/visibility.rs:50-60` | §5 | G6 |
| **G-03** | **Ladepfad fail-open und O(Store).** Tombstone-Schlüssel mit ungültigem UTF-8 werden verschluckt (→ gelöschte Entity wird geladen, I-3); `let _ = tombstone_edges_direct(..)` verwirft Fehler; ungültige Kanten-Schlüssel nur `warn!` + Skip; Communities mit ungültigem Wert still übersprungen; keine Format-Version, keine Prüfsumme (R-9 ✖); Legacy-Formate per Versuch-und-Irrtum (bincode 1.x akzeptiert Trailing-Bytes → Fehlklassifikation möglich); **Vollscan des gesamten Stores** (`scan_prefix(b"")`) samt JSON-Parse jedes Werts bei jedem Start | `graph_persist.rs:62-180` | §4.5 | G3 |
| **G-04** | **`rollback_to_tx` ist No-op** (`Ok(())`), obwohl Trait-Vertrag und `API.md §2.1` Rückrollen zusagen. Aufrufer können Fehler nicht erkennen | `csr/graph_index/mod.rs` (`rollback_to_tx`) | §4.4: implementieren **oder** `Err(NotSupported)`; nie stilles `Ok` | G4 |
| **G-05** | **Snapshot-Publikation klont den Gesamtzustand.** `InnerWriteGuard::drop` kopiert `GraphInner` vollständig (O(\|G\|) je Mutation, auch für ein einzelnes Staging); `commit` ruft zusätzlich `compact()` unter dem Schreib-Mutex (`rebuild_threshold = 1000`). Unter `panic = "unwind"` (Release-Profil) **publiziert `Drop` beim Unwind einen halb mutierten Zustand** (Verletzung Atomarität/I-7). `DerefMut` setzt `changed` auch ohne echte Änderung | `csr/inner/mod.rs:140-162`, `graph_index/mutations.rs:186-200` | §4.3 | G2 |
| **G-06** | **Persistenz nicht an Transaktion gekoppelt.** `remove_edge` stagt im RAM **und** löscht sofort im Storage (`delete_edge_persistence(storage, tx, …)`), `rollback` verwirft nur RAM-Staging; `doc_edge_index.record(..)` erfolgt beim Staging und wird bei `rollback` nicht bereinigt (`mutations.rs:149`). Ob `StorageEngine::delete(tx, …)` tx-gepuffert ist, ist ungeprüft [?] P-G3 | `graph_index/mutations.rs:206-220`, `:140-150` | §4.4 | G4 |
| **G-07** | **Keine Konformität mit R-1/R-3.** 21 Dateien nutzen `std::HashMap/HashSet` (P28), Produktionscode mit direkter Indizierung (`indexing_slicing = deny`), nicht-deterministische Reihenfolgen (`DocEdgeIndex::edges_for_doc`, `scc::HashMap`, `AHashSet`) → Replay-/Journal-Reproduzierbarkeit verletzt | §2.8 | §6.1 | G5 |

### 3.2 S2

| ID | Befund | Beleg | Soll | WP |
| --- | --- | --- | --- | --- |
| **G-08** | **Schein-Features.** `types-compat`/`ports-compat` sind keine echten Schalter: `GraphIndexExt` (`lib.rs:136+`) und alle `csr/*`-Module nutzen `contextra_types`/`contextra_ports` unbedingt → Build mit `--no-default-features` bricht [?] P-G1. `docid-128` wird **nicht** an `contextra-types/docid-128` weitergereicht (cfg im Graph, Typ im Types-Crate) | `Cargo.toml`, `lib.rs`, `path_rag/mod.rs:462` | §6.5, D-G1 | G0 |
| **G-09** | **Verwaistes `contract.rs`**: eigene `Error`, `Clock`, `Rng`, `NodeId`, `Weight`, alles `#[allow(dead_code)]`, kein `mod contract;` in `lib.rs`. README verkauft es als „Vertrag“; `lib.rs` hat gleichzeitig `#![deny(dead_code)]` | `contract.rs`, `README.md` | löschen oder verdrahten (D-G5) | G0 |
| **G-10** | **Kapselung gebrochen.** `CsrGraph`-Felder `inner`, `write_state`, `storage`, `last_tx_id`, `doc_edge_index`, `cascade_queue`, `consistency_enforcer`, `config` sind `pub`; jeder Verbraucher kann Invarianten (Lock-Reihenfolge, `last_tx_id`-Monotonie) umgehen | `csr/graph_write/mod.rs:22-31` | alle `pub(crate)`; Zugriff über Methoden | G1 |
| **G-11** | **Dokumentationsdrift** (Detail §10): Lock-Modell, „4- vs 5-Signal“, README-Doctest (`tokio_test` nicht in dev-deps; README nicht per `include_str!` eingebunden → nie ausgeführt), „133/133 Tests grün“ in `REVIEW-PASS`-Kommentar (414 Tests vorhanden, Aussage unprüfbar), „eigene LICENSE-Dateien“ [?] P-G13, `API.md` nennt `PprConfig` als Graph-Typ (liegt in `contextra-types`) | `lib.rs:1-33`, `README.md`, `API.md` | §6.6 | G0 |
| **G-12** | **TxId-Validierung nur `debug_assert!` + `warn!`**; Release akzeptiert `TxId(0)` und Wall-Clock-ähnliche IDs; `GraphPurger` nutzt `TxId::MAX` | `graph_index/mutations.rs:20-40`, `csr/visibility.rs:34-45` | §4.4 harte Ablehnung | G4 |
| **G-13** | **Relations-Label geht verloren.** CSR/Persistenz tragen kein Label; `README`/`API.md` und `RuleBasedEntityExtractor` (`WORKS_AT`, `LEADS`, …) versprechen typisierte Relationen. Reload verliert Typ; Parallelkanten gleicher `(from,to)` kollabieren auf **einen** Storage-Schlüssel (Bitemporale Historie derselben Kante wird überschrieben) | `csr/types.rs:55-70`, `graph_persist.rs:35-55` | §4.2, D-G3 | G3 |
| **G-14** | **Mehrquellen-Provenienz fehlt im CSR.** Eine Kante hat genau ein `source_doc_id`. Wird die Kante aus zwei Dokumenten abgeleitet, entfernt die Löschung des einen sie vollständig (Überlöschung) oder – bei Aggregation von Gewichten – verbleibt der Beitrag des gelöschten Dokuments (Leck). `DocEdgeIndex` und `doc_to_edges` laufen als zwei Wahrheiten | `provenance.rs`, `csr/inner/mod.rs:42` | §4.2/§5.3, D-G4 | G6 |
| **G-15** | **Entity-Sentinel `EntityId(0)`.** `entity_at()` filtert `id == 0`; `EntityId::from("0")` liefert 0 → gültige Entity unsichtbar; `sentinel_entity()` vermischt Daten und Slot-Zustand | `csr/inner/mod.rs:61-66,96` | Slot als `Option<Entity>`/Bitmap; ID 0 ablehnen an API-Grenze mit Fehler | G1 |
| **G-16** | **Fehlermodell dreigeteilt.** `GraphError` (8 Varianten, `String`-Payload), `ContextraError::Internal(format!(..))` im Persistenzpfad, verwaistes `contract::Error` | `error.rs`, `graph_persist.rs` | §6.3 | G1 |
| **G-17** | **Engine-Aufrufer mit Datenverlust-Risiko.** `RoleId::new(role_doc_id.inner() as u32)` kürzt `DocId` auf 32 Bit (Kollisionen von Rollen); `HyperEdgeId::new(db_tx.tx_id.inner())` koppelt die Hyperkanten-ID an die `TxId` (mehrere Hyperkanten je Tx kollidieren) [?] P-G10 | `engine/collection/relate.rs:132,148` | ID-Vergabe über Graph-API mit Eindeutigkeitsgarantie | G1 (+ engine-Ticket) |
| **G-18** | **Ressourcenbudgets lückenhaft.** `MAX_VISITED_NODES = 10 000` und `MAX_TRAVERSAL_HOPS = 3` als `const`; `stats().memory_usage_bytes` zählt nur 5 Arrays (ohne Delta, Maps, Hyperkanten); `num_edges` zählt Tombstones mit; kein Limit für `staged_*`-Größe, Hyperkanten-Teilnehmer außerhalb `MAX_RELATE_PARTICIPANTS`/`MAX_HYPEREDGE_CASCADE_FANOUT`, `bincode`-Allokationen aus Storage-Werten (kein `with_limit`) | `csr/types.rs:78-82`, `graph_index/mod.rs` (`stats`) | §6.2 | G9 |

### 3.3 S3

| ID | Befund | WP |
| --- | --- | --- |
| **G-19** | Test- und Gate-Lücken: kein `loom`-Test (0 Treffer), ein Fuzz-Target, kein graph-spezifischer CI-Job (`.github/workflows/` enthält nur `erasure-gates.yml`; `Cargo.toml` verweist auf nicht vorhandenes `rust-ci.yml`), kein Crash-Test des Persistenzpfads (nur `hyperedge_cascade_crash_recovery.rs`), Feature-Matrix ungetestet | G7, G8 |
| **G-20** | Hygiene: 19 `#[allow]` ohne ADR-Kommentar; `REVIEW-PASS`/`AI-NOTE`/`ANCHOR`-Kommentare im Produktionscode mit Stempeln, die nicht mehr geprüft werden; `redundantes #![forbid(unsafe_code)]` in `entity_extraction.rs:18`; `GraphIndexExt` lebt in `lib.rs` statt im Modul | G0 |

---

## 4. Soll-Architektur

### 4.1 Schichtung und Abhängigkeiten

1. **Ring 0 / Klasse A bleibt.** Interne Kanten: `ports`, `types` (SPEC §3.1 Rang 1). **Entscheidung D-G1 (Empfehlung A):** beide **nicht optional**; Features `types-compat`/`ports-compat` entfallen; `capabilities.fragment.toml` auf `may_depend_on = ["ports","types"]`, `transitional` leer; Eintrag in SPEC Anhang A (Regel 3, §3.2). Alternative B (Autarkie nach Vector-WP-1: Kern ohne ports/types, Adapter in `compat/` hinter `ports-compat`) ist zulässig, kostet aber einen Neuschnitt von ≈ 22 k LOC und gilt nur, wenn `GraphIndex`-Impl und Persistenz vollständig in `compat/` liegen.
2. **Kein `tokio`**, kein `std::fs`, kein `std::env`, keine Systemuhr. Async nur als `BoxFuture` aus `ports` (Trait-Rand `GraphIndex`, `ErasureLayer`); Kernalgorithmen synchron.
3. **Kein `unsafe`** (`#![forbid(unsafe_code)]`, nur in `lib.rs`; Redundanz in Untermodulen entfernen).
4. Modul-Rand: `csr` (Zustand, Schreiben, Lesen, Persistenz) · `algo` (ppr, tl_hfd, apprh, path_rag, community, percolation) · `provenance`/`cascade`/`erasure` · `hyperedge` · `session_dag` (hinter Feature) · `error`. Algorithmen lesen **ausschließlich** über `GraphSnapshot` (§4.3); kein Algorithmus hält ein Lock.

### 4.2 Datenmodell (Soll)

- **IDs.** `EntityId(0)` ist keine gültige Entity-ID: Eingang (`add_entity`, `add_edge`) liefert `GraphError::InvalidInput`. Slots im CSR als `Vec<Option<Entity>>` (oder Belegungs-Bitmap), kein Sentinel-Wert in Nutzdaten (G-15).
- **Kante.** `EdgeRecord { from, to, label: LabelId, weight: f32, tx_from, tx_to: Option<TxId>, biz_from, biz_to: Option<i64>, sources: SourceSet }`. `LabelId` aus einem `LabelInterner` (analog `RoleInterner`), persistiert als Tabelle `__graph:v1:label:{id}`. **D-G3 (Empfehlung):** Label wird gespeichert und persistiert; Identität einer Kante = `(from, to, label, tx_from)`; ein Storage-Schlüssel je Version.
- **Gewicht.** `weight` endlich und `≥ 0` (`f32::is_finite`), Validierung an API-Grenze und beim Laden (NaN/∞ ⇒ `Corrupt`). `out_weight_sums` werden bei Kompaktion neu berechnet, nicht inkrementell akkumuliert (Float-Drift) – inkrementell nur im Delta, mit Rekonstruktionstest.
- **Provenienz.** `SourceSet`: sortierte, deduplizierte `SmallVec<DocId>` (Obergrenze `MAX_EDGE_SOURCES`, Default 64; Überlauf ⇒ Kante markiert `sources_truncated`, Löschung dieser Kante konservativ nach D-G4). **Ein** Provenienzindex (`doc → {EdgeKey}`) im Snapshot; `DocEdgeIndex` wird intern und in Delta/Basis konsistent gehalten, nie als zweite Wahrheit.
- **Entities.** Tragen `derived_from: SourceSet` (leer = direkt per API angelegt). Entity, die nur aus gelöschten Dokumenten stammt und keine lebende Kante/Hyperkante besitzt, wird mit entfernt (§5.3). [?] P-G9: Felder von `contextra_types::Entity` prüfen.
- **Hyperkanten.** IDs aus einem Graph-eigenen monotonen Zähler (persistiert), nicht aus `TxId` (G-17). `RoleId` ist `u32` aus `RoleInterner`; Aufrufer dürfen keine Kürzung von `DocId` liefern; API `RoleInterner::intern(name)`.

### 4.3 Concurrency- und Publikationsmodell (Soll, ersetzt G-05)

**Prinzip:** *Single Writer, wait-free Leser, atomare Publikation, O(Δ)-Kosten.*

```text
CsrGraph
 ├─ read:   ArcSwap<GraphSnapshot>            (load() ⇒ Arc, nie blockierend)
 ├─ write:  Mutex<WriterState>                (Rang 20)
 └─ gate:   ArcSwap<GateMask>                 (Erase-Maske, §5.2)

GraphSnapshot { gen: u64, base: Arc<CsrBase>, delta: Arc<Delta>, gate: Arc<GateMask> }
CsrBase  : unveränderlich (offsets, targets, weights, validity, sources, id_map)
Delta    : persistente Strukturen (pending, tombstones, entity-overlay); Klon O(Δ)
```

Regeln:

1. **Publikation nur durch `commit` und Kompaktion**, nie durch `Drop`. Mutationen laufen auf einer Arbeitskopie `WriterState.work: DeltaBuilder`; bei Fehler oder Panic wird `work` verworfen, es wird **nichts** publiziert (INV-G-3). `catch_unwind` ist nicht nötig, solange Publikation ein expliziter letzter Schritt ist.
2. **Klonkosten.** `publish()` klont höchstens `Delta` (persistente Maps, z. B. `im`-artig oder Copy-on-Write-Chunks mit `Arc<[T]>`) und tauscht `Arc<CsrBase>` nur in der Kompaktion. Kein Klon von `CsrBase` je Mutation. Messgröße: `commit` mit 1 Kante auf 10⁶ Knoten/10⁷ Kanten ≤ 100 µs p99 (Gate G-PERF-1).
3. **Kompaktion** (`rebuild_threshold`) baut `CsrBase'` **außerhalb** des Schreib-Mutex aus einem Snapshot (Hintergrund über Aufrufer-getriebenen `compact_step(budget)`, kein eigener Thread), danach kurzer Mutex-Abschnitt: Delta-Rest gegen `gen` rebasen, `ArcSwap::store`. Speicher-Peak begrenzt durch `max_compaction_peak_memory_mb` (Schätzung `estimate.rs`), Überschreitung ⇒ `GraphError::BudgetExhausted`, kein OOM.
4. **Lock-Rangordnung** (analog Store, R-5; Erwerb strikt aufsteigend, Laufzeitprüfung in Debug via `RankedMutex`-Wrapper, sobald WP-S7.3 existiert):

| Rang | Lock |
| --- | --- |
| 10 | `commit_mutex` (serialisiert `commit`/`rollback`/Erase-Tick-Mutation) |
| 20 | `write_state` |
| 30 | `consistency_enforcer` |
| 40 | `doc_edge_index`/Provenienz (intern; entfällt, wenn im Snapshot geführt) |
| 50 | `cascade_queue` |

Außerhalb: Store-Ränge (SPEC §5) liegen **über** allem; ein Graph-Lock wird nie über einen `StorageEngine`-Aufruf gehalten. **Kein Lock über `.await`** (`await_holding_lock = deny` ist aktiv; zusätzlich Review-Regel: keine `MutexGuard` in `async fn`-Zuständen).
5. **Snapshot-Lebensdauer.** Leser halten `Arc<GraphSnapshot>`; lange Leser (PPR, Community) arbeiten auf **einem** Snapshot (Konsistenz über den Algorithmus). `SnapshotRegistry` (nur `Weak`-Verweise, Zähler `pinned_generations`) macht gepinnte Generationen für den Erase-Zeugen sichtbar (§5.5).
6. **Gate-Maske** (`GateMask`, §5.2) ist Teil des Snapshots und wird **atomar mit** ihm gelesen; Maskenwechsel publiziert eine neue Snapshot-Generation (kein Fenster, in dem Basis neu und Maske alt ist).

### 4.4 Transaktionssemantik (Soll, ersetzt G-04, G-06, G-12)

Der Graph ist ein **abgeleiteter Index** der Storage-Wahrheit (`__graph:*`-Schlüssel im Store sind die Quelle; das RAM-CSR ist daraus rekonstruierbar).

1. **Staging** (`add_entity`, `add_edge`, `remove_edge`, `remove_entity`, `add_hyperedge`): validiert, schreibt in `staged_*[tx]`; **keine** Storage-Schreibzugriffe außer über die tx-gepufferte Storage-API (`put/delete(tx, …)`), die erst mit dem Storage-Commit wirksam wird. Ist die Storage-API **nicht** tx-gepuffert, ist `remove_edge` ohne vorheriges Staging verboten und der Delete wird ins Commit verschoben (P-G3 entscheidet).
2. **Commit-Reihenfolge (normativ):** (i) Engine committet Storage-Tx (WAL-durabel); (ii) `graph.commit(tx)` wendet Staging an und publiziert (nur RAM, ohne I/O, ohne Fehlerpfad außer `BudgetExhausted`); (iii) Crash zwischen (i) und (ii) ⇒ Rekonstruktion aus Store (§4.5) liefert den committeten Zustand (INV-G-5). `graph.commit` ist idempotent je `tx` (zweiter Aufruf = No-op `Ok`).
3. **Rollback** verwirft `staged_*[tx]` **und** alle tx-abhängigen Indexeinträge (`doc_edge_index`, `cascade_queue`) – Registrierung der Provenienz erst bei Commit (G-06). `rollback_to_tx(t)` ist entweder korrekt implementiert (Wiederherstellung des Snapshots der Generation mit `last_tx ≤ t` aus einem begrenzten Generationenring, Default 0 Einträge ⇒ `Err(GraphError::NotSupported)`) oder liefert `Err(NotSupported)`; **niemals stilles `Ok`**.
4. **TxId-Prüfung** hart: `TxId::INVALID`, Werte im Wall-Clock-Bereich `[WALLCLOCK_TX_HEURISTIC_MIN, INTERNAL_BASE)` ⇒ `GraphError::InvalidInput` (kein `debug_assert!`-only). Interne IDs (`INTERNAL_BASE..`) nur über `pub(crate)`-Pfad. `TxId::MAX` ist für Löschmarkierungen verboten (G-02); Löschmarkierungen tragen die `gated_seq` bzw. Commit-Tx.
5. **`last_tx_id`** monoton (`fetch_max`, ✔ Ist) und nur über Methode lesbar.
6. **Atomarität mehrteiliger Operationen** (`add_bidirectional`, `remove_entity` = n × `remove_edge`, Hyperkanten-Kaskade): alles in **einer** Staging-Tx; Fehler ⇒ vollständiger Rollback; kein Teilzustand außerhalb der Tx sichtbar.

### 4.5 Persistenz und Recovery (Soll, ersetzt G-03, G-13)

**Schlüsselraum** (alles unter `__graph:`, damit `KeyScope`/Gate/Scan ihn erfassen):

| Schlüssel | Wert |
| --- | --- |
| `__graph:v1:meta` | `{format:1, gen, next_hyperedge_id, label_count}` |
| `__graph:v1:label:{id}` | Label-String |
| `__graph:v1:e:{entity_id}` | Entity-Record |
| `__graph:v1:r:{from}:{to}:{label}:{tx_from}` | Edge-Record (eine Version je Schlüssel) |
| `__graph:v1:d:{entity_id}` | Entity-Tombstone (statt `graph:entity:deleted:`) |
| `__graph:v1:c:{entity_id}` | Community-Zuweisung |
| `__graph:v1:h:{hyperedge_id}` | Hyperkante (`HYPEREDGE_PREFIX` angleichen, [?] P-G6) |

**Wertformat.** `[magic:2 = 0x47 0x52][version:1][len:u32 LE][payload][crc32:u32 LE]`, CRC-32 IEEE über Header+Payload mit `crc32fast` (R-9; Workspace-Dependency, neue Kante nur in `Cargo.toml` von graph, kein Layer-Bruch). Payload: `bincode` mit **festen Optionen** (`DefaultOptions::new().with_fixint_encoding().with_little_endian().with_limit(MAX_RECORD_BYTES)`), `MAX_RECORD_BYTES` = 1 MiB (Alloc-Bomben, Fuzz). Keine Versuch-und-Irrtum-Deserialisierung: Version steuert den Decoder.

**Migration** (einmalig, idempotent, crash-sicher): Loader erkennt Alt-Schlüssel (`__graph:entity:`, `__graph:edge:`, `__graph:community:`, `graph:entity:deleted:`) und liest sie mit festen Legacy-Decodern (ein Decoder je dokumentierter Altversion: 3-Feld, 5-Feld, 6-Feld, rohes `f32`; Unterscheidung über **Wertlänge**, nicht über Fehlschlag). Schreiben der v1-Schlüssel + Löschen der Alt-Schlüssel **in einer Storage-Tx**; Wiederholung nach Crash ist ein No-op.

**Laden** (`load_from_storage`):

1. Nur `scan_prefix(b"__graph:")` (kein Vollscan, kein JSON-Sniffing).
2. `RecoveryPolicy::Strict` (Default): **jeder** unlesbare/CRC-falsche/zu lange Record ⇒ `Err(GraphError::Corrupt{kind, count})`; kein Skip, kein `warn!`-und-weiter. `RecoveryPolicy::SkipCorrupt` nur explizit (Diagnose), liefert `LoadReport.corrupt_records > 0`, und der Graph öffnet dann **schreibgeschützt**.
3. Tombstones werden **vor** Entities angewandt; unlesbarer Tombstone-Schlüssel ⇒ `Corrupt` (INV-G-9, kein Wiederaufleben).
4. `Supersedes`-Tombstones von Kanten werden **beim Kaskadieren persistiert** (`tx_to` im Edge-Record, gleiche Storage-Tx wie das Supersede) – der Re-Scan aller Dokumente beim Start entfällt vollständig.
5. Rückgabe `LoadReport {entities, edge_versions, communities, legacy_migrated, corrupt_records}`; Logging nur Zähler (R-7).
6. Startzeit-Budget: O(\|`__graph:`-Records\|); Gate G-PERF-2: 10⁶ Kanten ≤ 5 s kalt [?] Zielwert nach P-G14 messen.

**Fail-closed bei Erase.** Während eines laufenden Erase-Jobs ab `Gated` lädt der Loader nur Records, die `ReadGate::check` für den Roh-Schlüssel mit `Open` beantwortet (INV-G-9 / I-7).

### 4.6 Sichtbarkeit und Bitemporalität (Soll)

- Systemzeit: Kante sichtbar für `as_of` ⇔ `tx_from ≤ as_of < tx_to` (Halboffen, ✔ Ist `is_edge_visible`). Businesszeit unabhängig, nur ausgewertet wenn `business_as_of` gesetzt **und** mindestens ein Business-Feld gesetzt (✔ Ist).
- `tx_to`-Sentinel: `None` (nicht `TxId::MAX`, nicht `INVALID`-Kodierung in Arrays): Arrays kodieren `None` intern als `u64::MAX`/`i64::MIN`, **diese Kodierung ist API-intern** und wird beim Persistieren in `Option` zurückübersetzt; Werte `u64::MAX` als echtes `tx_to` werden an der API abgelehnt (Kollision, G-02).
- **Eine** Sichtbarkeitsfunktion `visible(edge, ctx)` wird von **allen** Lesepfaden verwendet (Traversal, PPR dense/push/TL-HFD/APPRH, PathRAG, Communities, Hyperkanten, `neighbors`, `stats`); Tombstone-Menge, Zeitfenster und Gate-Maske sind Teil von `ctx`. Property-Test: jeder Algorithmus liefert nie eine Kante, die `visible` verneint (INV-G-7).
- `traverse`-Budgets: `max_hops ≤ MAX_TRAVERSAL_HOPS` wird durch **Fehler** (`InvalidInput`) statt stilles Kappen angezeigt, oder Kappung wird im Ergebnis ausgewiesen (`truncated: bool`); Entscheidung D-G6.

---

## 5. Soll-Erasure-Layer `GraphErasure` (schließt G-01, G-02, G-14)

Bezug: SPEC §5.1–§5.7, A-3/A-6, E5; Port `ErasureLayer { layer, on_gate, purge, scanner }`, `LayerScanner::scan_units`, `ReadGate`.

### 5.1 Verdrahtung und Voraussetzungen

1. `ports`: `LAYER_GRAPH: &str = "GraphIndex"` und `WitnessLayer::graph()` analog A-3 (`ports/src/scanner/layer.rs`); Name festlegen in D-G2-Nachtrag.
2. `graph`: Modul `erasure` (Datei `src/erasure.rs` – der Pfad, den `tools/erasure_gates.py:27` bereits erwartet) mit `GraphErasure`, `GraphScanner`, `GateMask`.
3. `engine`: `register_erasure_layer` in Reihenfolge **Text → Graph → Vektor → Checkpoint** (SPEC §5.6); Pflicht-Layer in `Regulated` (A-6).
4. **Harte Reihenfolge (K-62):** WP-G6 beginnt erst, wenn der Treiber `begin_purge` aufruft (E0, K-45). Vorher bleibt `GraphErasure` im Code, ist aber nicht registriert (sonst `InvalidTransition`).

### 5.2 `on_gate` (RAM-Maske, < 10 ms, ohne I/O, idempotent)

- Baut aus `ResolvedScope` (`keys`, `docs`) eine **unveränderliche** `GateMask { docs: BTreeSet<DocId>, entities: BTreeSet<EntityId>, edge_keys: sortierter Vec, epoch }` und publiziert sie als neue Snapshot-Generation (§4.3.6).
- Maske wird aus dem Provenienzindex in O(\|betroffene Kanten\|) abgeleitet; `Unprovenanced`-Zähler = Anzahl Kanten/Entities ohne `sources` im Scope (landet in `ResolvedScope.unprovenanced`/`exceptions`, I-6).
- Alle Lesepfade filtern **über `visible(edge, ctx)`** mit Maske (C8, `CONF-LAYER-READ-1`), **unabhängig davon, ob `on_gate` gelaufen ist**: ist `ReadGate::is_active()` und die Maske für einen aktiven Job nicht bereit ⇒ Lesepfad liefert `NotReady` (K-58) bzw. behandelt den Knoten als `Restricted` (I-7).
- Wiederholter Aufruf mit gleichem `plan_hash` ⇒ identisches Ergebnis, keine neue Generation (I-4).

### 5.3 Löschsemantik je Scope

| Scope | Graph-Wirkung |
| --- | --- |
| `Document(d)` | Alle Kanten/Hyperkanten mit `d ∈ sources`; Policy D-G4 |
| `Collection(c)` | Alle Dokumente der Collection (Plan liefert `docs`), danach wie `Document`; Kanten ohne Provenienz ⇒ `exceptions += Unprovenanced{n}` |
| `Tenant(t)` | Gesamter Graph des Mandanten: alle `__graph:`-Schlüssel unter dem Mandantenpräfix, CSR-Basis verwerfen, Maske „alles“ |
| `Subject` | nur `Regulated`, Plan liefert Dokumente (ADR E) |

**D-G4 (Empfehlung, konservativ/fail-closed):** `DropIfAnySourceErased` – eine Kante verschwindet, sobald **irgendeine** ihrer Quellen gelöscht wird (kein Gewichtsleck, deterministisch). Option `RecomputeWithoutErased` (Gewicht ohne gelöschte Beiträge neu berechnen) nur in *Standard* und nur, wenn Beiträge einzeln gespeichert sind; für `Regulated` verboten. Entities: entfernt, wenn `derived_from ⊆ erased` **und** keine lebende Kante/Hyperkante; andernfalls erhalten, aber `derived_from` bereinigt. Communities: Zuordnung entfernter Entities löschen, `communities_loaded = false` (Neuberechnung durch Wartung).

### 5.4 `purge(s, cx)` – resumierbar, idempotent, kein `block_on`

Ablauf je Tick (≤ `cx.max_units` Einheiten; Einheit = eine Kante, Entity, Hyperkante oder Community-Eintrag):

1. **Reihenfolge deterministisch** (aufsteigend nach `(Typ, EntityId, EntityId, LabelId, tx_from)`); `Cursor` = letzter vollständig verarbeiteter Schlüssel (Bytes, ohne Klartext-IDs im Journal – nur was `Cursor` fachlich braucht; R-7).
2. Pro Einheit in dieser Reihenfolge (I-1/I-2): (a) **Storage-Löschung** der zugehörigen `__graph:`-Schlüssel (siehe 5.4.1), (b) **RAM-Entfernung** im Writer-Delta, (c) Fortschritt über `cx.progress`.
3. Nach der letzten Einheit: **Kompaktion** der CSR-Basis ohne gelöschte Elemente (`CsrBase'`), Publikation, danach Retire aller älteren Generationen (§5.5). `PurgeOutcome.bytes_freed` = tatsächlich gemessene Differenz der geschätzten Arraygrößen (`MemoryEstimate`), **nie** eine Rechenformel aus Anzahl × Konstante (I-6).
4. `cx.cancel`/`cx.budget` werden pro Einheit geprüft; Abbruch ⇒ `LayerErrorKind::Cancelled`/`Retryable`, Zustand konsistent (jede Einheit ist atomar).
5. Fehler (Storage, Budget, Poison) ⇒ `Err(LayerError{kind, layer, detail: &'static str})`, **nie** `let _ =`, nie `unwrap_or_default` (G-2/G-9); `detail` ohne Schlüsselbytes.
6. Scope-Treue (I-8): der Layer liest über `cx.reader` (`PrivilegedRead`) nur Schlüssel mit `s.keys.contains(..)`; sonst `ScopeViolation`.

#### 5.4.1 Offene Schnittstellenfrage (D-G2)

Die Graph-Schlüssel liegen im Store; `ErasureLayer::purge` besitzt keinen direkten Löschpfad. Zwei konforme Wege:

- **Variante 1 (Empfehlung):** Der Plan (`ResolvedScope.keys`) enthält die **abgeleiteten** Graph-Schlüssel. Dazu liefert `GraphErasure::derive_keys(docs) -> Vec<KeyPattern>` im Planungsschritt (Engine, vor `Gated`) die `__graph:v1:r:…`/`e:`/`h:`-Schlüssel aus dem Provenienzindex; `purge_store` (Kernel) entfernt sie physisch (Gate, Journal, Pending-Delete vorhanden). Der Graph-Layer räumt nur **RAM** und verifiziert (Zeuge). Vorteil: ein Löschpfad, Journal-Format unverändert.
- **Variante 2:** `PurgeCx` bekommt einen `KeyDeleter`-Port. Erfordert Änderung an `ports` (neue Kante, §3.2 Regel 3) – nur wählen, wenn Variante 1 an Altbeständen ohne Provenienz scheitert.

### 5.5 Physische Vollständigkeit im RAM (Zeuge für G3)

Gelöschte Daten dürfen nach `Sealed` weder in der aktuellen Generation noch in noch lebenden älteren `ArcSwap`-Generationen stehen:

- `SnapshotRegistry` hält `Weak<GraphSnapshot>` je Generation `< retire_gen`; Zeuge zählt `strong_count > 0`.
- Bleibt eine ältere Generation gepinnt (langer Leser), liefert der Scan `remaining = n_pinned` ⇒ `Retryable` (Treiber wiederholt mit Backoff); nach `pin_timeout` (Default 5 min, Clock-injiziert) ⇒ `exceptions += PinnedSnapshot` und Garantie sinkt auf `gated` (I-6) statt falschem `purged`.
- Zeroisierung der Speicherseiten ist **kein** Ziel (kein `unsafe`); die Garantie lautet „nicht erreichbar über API, nicht im Store, nicht in lebenden Generationen“. Der Hinweis „Unlink ≠ Löschung“ (K-61) gilt unverändert für Medienebene.

### 5.6 Zeuge `GraphScanner` (`LayerScanner::scan_units`)

- Technik `IndexIntrospection`: durchläuft Snapshot (Basis + Delta + Maske), `doc_to_edges`, `DocEdgeIndex`, `doc_to_hyperedges`, `hyperedge_index`, `child_to_parents`, `communities`, `staged_*`, `cascade_queue`, `SnapshotRegistry`; zählt je Treffer `session.record_unit(digest, matched)`; **Kontrolltreffer** (`record_control_match`) über einen vorab eingefügten Canary-Datensatz (Pflicht, sonst „NotMeasured“).
- Unlesbare Einheit ⇒ `Err(ScanFailed)` ⇒ `Retryable`, nie `remaining = 0` (SPEC §5.6 Zeugen).
- Zusätzlich Store-Zeuge: `scan_prefix(b"__graph:")` über den Roh-Schlüsselraum zählt verbliebene Schlüssel im Scope (Ergänzung zu `T-DEL-1`).

### 5.7 Konformität und Crash-Matrix (Abnahme WP-G6)

- Konformanzsuite C1–C8 des Testkits für `GraphErasure` (`CONF-LAYER-IDEM-1`, `CONF-LAYER-READ-1`, Scope-Treue, Cursor-Wiederaufnahme).
- Crash-Punkte (je mit `CrashVfs`/Store-Fault-Injection und Neustart + `load_from_storage`): ① nach Maskenpublikation, vor erster Löschung · ② nach Storage-Löschung einer Kante, vor RAM-Entfernung · ③ nach RAM-Entfernung, vor Storage-Löschung · ④ mitten in Kompaktion · ⑤ nach Kompaktion, vor `record_layer`. **Erwartung:** nach Wiederanlauf identischer Endzustand wie ohne Crash, kein Wiederaufleben (INV-G-9), Witness `remaining = 0`.
- `T-DEL-1`-Erweiterung: Canary-Entity/-Kante im Graph, Suche über alle `__graph:`-Dateiarten nach Löschung.

---

## 6. Weitere Soll-Festlegungen

### 6.1 Determinismus (R-3, schließt G-07)

- `std::collections::{HashMap,HashSet}` im Crate **verboten** (clippy `disallowed-types` auf `deny` für dieses Crate heben: `#![deny(clippy::disallowed_types)]`, bis Workspace-Level angehoben ist).
- Kernzustand und **jede** beobachtbare Iteration: `BTreeMap`/`BTreeSet` oder `Vec` + sortierte Ausgabe. `AHashMap/AHashSet` nur für reine Lookup-Strukturen, deren Iteration nie nach außen oder in Persistenz/Journal gelangt; jede solche Stelle trägt `// determinism: lookup-only` (CI-Gate G-DET-1).
- `scc::HashMap` (Hyperkanten) ersetzen oder kapseln: Iteration nur über `sorted_ids()`.
- Zeit nur über `Clock` (`ports`), Zufall nur über `Rng` (Seed injiziert, z. B. Community-Detection, Shadow-Sampling); Test: gleiche Eingabe + gleicher Seed ⇒ bitidentisches Ergebnis über Prozessstarts (`apprh_determinism_permutation.rs` auf alle Algorithmen ausweiten).
- Gleitkomma: Reduktionen in fester Reihenfolge; keine Parallelreduktion ohne feste Partitionierung; `f32`-Vergleiche über `total_cmp`; NaN-Eingaben an API-Grenze abgelehnt.

### 6.2 Ressourcen und DoS-Grenzen (schließt G-18)

Alle Grenzen als konfigurierbare Felder in `CsrGraphConfig` (Defaults dokumentiert, Überschreitung ⇒ `GraphError::BudgetExhausted`, nie stilles Kappen, nie Panic):

| Größe | Default | Wirkung |
| --- | --- | --- |
| `max_staged_ops_per_tx` | 1 000 000 | Staging-Obergrenze |
| `max_entities`, `max_edges` | 2³² − 1 (Indextyp `u32`) | Index-Overflow verhindern; `InternalIndex` von `usize` auf `u32` (Cache-Dichte) |
| `max_hyperedge_participants` | `MAX_RELATE_PARTICIPANTS` | |
| `max_edge_sources` | 64 | §4.2 |
| `max_record_bytes` | 1 MiB | §4.5 |
| `max_visited_nodes`, `max_hops` | 10 000 / 3 (konfigurierbar) | §4.6 |
| `max_compaction_peak_memory_mb` | 1024 | ✔ Ist, Schätzung vervollständigen |
| `max_ppr_iterations`, `epsilon_floor` | aus `PprConfig`, validiert | Endlosschleifen ausschließen |

Alle Zähler/Indizes mit `checked_*`/`try_from`; `overflow-checks = true` im Release ist Zusatz, nicht Ersatz. Die 62 `as`-Casts auf `cast_possible_truncation`/`cast_sign_loss` prüfen und durch `try_from` ersetzen (im Graph auf `deny` heben, wie im Store).

### 6.3 Fehlermodell (schließt G-16)

- **Ein** Crate-Fehler `GraphError` (`#[non_exhaustive]`, neue Varianten nur am Ende) mit strukturierten Payloads statt `String`:
  `InvalidInput(&'static str)`, `NotFound(NotFoundKind)`, `PolicyViolation(&'static str)`, `Corrupt{kind: CorruptKind, count: u64}`, `Storage(StorageErrorKind)` (aus `ContextraError` abgebildet, ohne Schlüsselbytes), `BudgetExhausted{what: BudgetKind}`, `NotSupported(&'static str)`, `Poisoned`, `Mutation(GraphMutationError)`, `Internal(&'static str)`.
- `From<GraphError> for ContextraError` an der Crate-Grenze (`ports`-Traits liefern `ContextraError`); kein `ContextraError::Internal(format!(..))` im Crate.
- `contract.rs`: löschen (D-G5 Empfehlung); `Clock`/`Rng` kommen aus `ports`.
- Fehlerklassen für Layer: `Retryable | Permanent | Poisoned | ScopeViolation | Cancelled` (SPEC R-6).

### 6.4 Logging und Observability (R-7)

- Keine `EntityId`/`DocId`/Schlüssel im Klartext in Logs, Spans, Metriken; nur gekürzter keyed HMAC bzw. Zähler. `#[tracing::instrument]` nur mit `skip_all`.
- Metriken (Zähler/Gauges, kein Label mit IDs): `graph_snapshot_generation`, `graph_delta_edges`, `graph_compactions_total`, `graph_load_corrupt_records`, `graph_pinned_generations`, `graph_erase_units_total`.

### 6.5 Features und API-Oberfläche (schließt G-08, G-10)

- Feature-Modell: `default = []` plus echte Schalter: `percolation`, `edge-reinforcement`, `k-path`, `apprh`, `tl-hfd`, `session-dag`, `docid-128 = ["contextra-types/docid-128"]`. Alt-Namen (`graph-connectivity-health`, `edge-reinforcement-learning`, `k-path-diffusion`, `apprh-diffusion`, `physio-percolation`, `experimental-graph`) bleiben als Alias bis zur nächsten Minor-Version (`engine/Cargo.toml:57` nutzt `graph-connectivity-health`). `ppr-forward-push` (leer, „baseline“) entfällt samt CI-Verweis.
- **Feature-Matrix-CI:** `cargo check` für `--no-default-features`, `--all-features`, je ein Feature einzeln, `--features docid-128`.
- Öffentliche API (SemVer-relevant): `CsrGraph` (Konstruktoren, `GraphIndex`/`GraphCollectionMutation`-Impl, `GraphSnapshot`-Zugriff), `PprContext`, `PathRAGEngine`, Hyperkanten-Typen, `GraphErasure`, `GraphError`, `LoadReport`. Alles andere `pub(crate)`. `cargo public-api`-Diff als CI-Gate.
- `GraphIndexExt` wandert nach `csr/ext.rs`; keine Logik in `lib.rs`.

### 6.6 Dokumentation

README/`API.md`/Modul-Doku nach WP-G0 aus Code ableitbar halten: Doc-Gate prüft Symbol-Existenz (Analog K-63), README-Beispiel als `#[doc = include_str!]`-Doctest ausführbar (inkl. `tokio` dev-dep oder `futures::executor::block_on`), keine Prüfstempel („133/133 Tests grün“) im Quelltext.

---

## 7. Invariantenkatalog

Jede Invariante hat mindestens einen Test, der bei Verletzung rot wird (SPEC-Konvention). IDs `INV-G-n`; „I-x“ = SPEC-Invarianten der Löschkette.

| ID | Invariante | Test (Soll) |
| --- | --- | --- |
| INV-G-1 | Kein Panic im Produktionspfad; `unwrap/expect/panic/indexing` = 0 | CI `zero_panic_analyzer.py` + clippy deny |
| INV-G-2 | Genau ein Schreiber; Leser nie blockiert | loom: `Writer × N Reader`, Leser-Fortschritt |
| INV-G-3 | Publikation nur durch `commit`/Kompaktion; Panic im Writer publiziert nichts | Test: `panic!` in Mutation (cfg(test)) ⇒ `inner_read` unverändert |
| INV-G-4 | Snapshot ist intern konsistent (Offsets monoton, `targets < n`, `weights` endlich ≥ 0, `out_weight_sum` = Summe) | `GraphSnapshot::validate()` + proptest über zufällige Mutationsfolgen |
| INV-G-5 | Nach Crash zwischen Storage-Commit und `graph.commit` liefert `load_from_storage` den committeten Zustand | Crash-Test mit `CrashVfs`/Store-Fault |
| INV-G-6 | `commit`/`rollback` idempotent je `tx`; `rollback` hinterlässt keinen Indexeintrag (`doc_edge_index`, `cascade_queue`) | proptest + Zustandsvergleich |
| INV-G-7 | Jeder Lesepfad liefert nur Kanten mit `visible(edge, ctx)` (Zeit, Tombstone, Gate) | proptest über alle Algorithmen |
| INV-G-8 | Bitemporalität: Ergebnis zu `as_of` ist unabhängig von späteren Commits | `bitemporal_tests.rs` + Property |
| INV-G-9 | Kein Wiederaufleben: gelöschte/tombstonierte Elemente erscheinen nach Neustart nicht (I-3) | Crash-Matrix §5.7 |
| INV-G-10 | Persistenzrecords tragen Version + CRC; jeder Defekt ⇒ `Corrupt` (Strict) | Fuzz + Bit-Flip-Test |
| INV-G-11 | Migration Alt→v1 ist idempotent und crash-sicher | Crash-Test an jedem Storage-Schritt |
| INV-G-12 | Determinismus: gleiche Eingabe/Seed ⇒ bitidentische Ausgabe und Persistenz | Golden-Tests, zwei Prozessläufe |
| INV-G-13 | Lock-Rang aufsteigend, kein Lock über `.await`/Storage-Aufruf | `RankedMutex` (Debug), clippy `await_holding_lock` |
| INV-G-14 | Erase: `on_gate` idempotent, < 10 ms, ohne I/O (I-4, I-7) | Konformanz C1–C8 |
| INV-G-15 | Erase: Witness-Ehrlichkeit – `remaining` zählt reale Reste inkl. gepinnter Generationen; `bytes_freed` gemessen (I-6) | Zeugen-Test mit Pin |
| INV-G-16 | Erase: Scope-Treue – kein Zugriff außerhalb `ResolvedScope` (I-8) | Konformanz |
| INV-G-17 | Kein Klartext-ID in Log/Span/Metrik (I-12, R-7) | Gate G-3 + Test mit `tracing-test` |
| INV-G-18 | Ressourcengrenzen lösen `BudgetExhausted` aus, nie OOM/Panic | Property mit Grenzwerten, Fuzz |

---

## 8. Teststrategie und Gates

| Ebene | Inhalt | Werkzeug |
| --- | --- | --- |
| Unit | Sichtbarkeit, Tombstones, ID-Validierung, Format-Decoder je Version | `cargo test` |
| Property | Mutationsfolgen ↔ Referenzmodell (naive `BTreeMap`-Implementierung in `testkit` oder `test_doubles`), Algorithmen ↔ Sichtbarkeit, Persistenz-Roundtrip | `proptest` (Regressionsdatei `proptest-regressions/` einchecken ✔ vorhanden) |
| Loom | Writer/Reader/Compaction/Erase-Maskenwechsel, Modelle gegen **Produktionscode** (Muster `store`, WP-S14); `cfg(loom)` ist in `check-cfg` erlaubt | `RUSTFLAGS="--cfg loom"` |
| Crash | §5.7 Matrix, Persistenz-Schreibpfade, Migration | `testkit::CrashVfs`, Store-Fault-Injection |
| Fuzz | Record-Decoder (`fuzz_graph_persist` erweitern: Versionen, CRC, Längenfelder), Extraktor, Hyperkanten-Eingaben | `cargo fuzz` (Nightly-Job, Korpus einchecken) |
| Golden | PPR-/PathRAG-/Community-Ergebnisse (✔ `ppr/tests/golden_tests.rs`, `ppr_reference_validation.rs`) auf alle Algorithmen und `docid-128` | |
| Konformanz | `ErasureLayer` C1–C8, `GraphIndex`-Port-Konformanz des Testkits | `testkit` |
| Mutation | `mutants-guarantees.toml` um Garantie-Zeilen für Sichtbarkeit, Persistenz-Decoder, Erase-Maske ergänzen | `cargo-mutants` |
| Perf | `csr_traversal_bench`, `binary_edge_regression` + neue: `commit_1_edge`, `load_1e6`, `compaction`, `ppr_push` | `criterion`, Regression-Gate ±10 % |

**CI-Jobs (neu, `graph-ci.yml`):** `fmt` · `clippy -D warnings` (inkl. `disallowed_types`, `indexing_slicing`) · `test` (Feature-Matrix §6.5) · `loom` · `doc` (+Doctest) · `deny` · `public-api` · `fuzz-smoke` (60 s) · `erasure-conformance` · `bench-gate`. `erasure-gates.yml` bleibt für G-1…G-4; `tools/erasure_gates.py` erhält den Pfad `src/erasure.rs` real.

**Rot-vor-grün-Regel:** Tests zu G-01…G-07 werden **vor** der Korrektur committet und müssen am alten Code rot sein (SPEC §5.4).

---

## 9. Arbeitsplan (abhängigkeitsgeordnet)

Notation: `A → B` = B erst nach A. Jedes WP: Ziel · Änderungen · Abnahme (messbar).

| WP | Ziel | Abhängigkeit | Abnahme |
| --- | --- | --- | --- |
| **G0 Hygiene & Baseline** | Doku-/Feature-/Verwaisungsdrift beseitigen, Messbasis | – | `contract.rs` weg (D-G5); Features nach §6.5 (inkl. `docid-128`-Weiterleitung); `capabilities.fragment.toml` ↔ SPEC §3.1 ↔ D-G1 synchron (E-12-Muster); README/`API.md`/`lib.rs`-Doku korrigiert; Feature-Matrix-CI grün; Baseline-Zahlen (unwrap=0, HashMap-Dateien=21, indexing, casts) in `tools/baseline` eingefroren |
| **G1 Kapselung & Fehlermodell** | G-10, G-15, G-16, G-17(Graph-Seite) | G0 | alle Felder `pub(crate)`; `GraphError` §6.3; ID-0-Ablehnung; Hyperkanten-ID-Zähler; `public-api`-Diff reviewt |
| **G2 Concurrency/Publikation** | G-05 | G1 | `GraphSnapshot` (Basis+Delta); `commit` 1 Kante auf 10⁶/10⁷ ≤ 100 µs p99; Panic-Test INV-G-3 grün; loom-Modell Writer×Reader grün; Lock-Rang dokumentiert und geprüft |
| **G3 Persistenz v1 + Recovery** | G-03, G-13 | G1 (Fehler), parallel G2 | Format §4.5 mit CRC/Version; Strict-Loader ohne Vollscan; Migration idempotent (INV-G-11); Fuzz 10 min ohne Fund; Label persistiert; Tombstone-Namensraum `__graph:` |
| **G4 Transaktionssemantik** | G-04, G-06, G-12 | G2, G3, P-G3 | `rollback_to_tx` real oder `Err(NotSupported)`; TxId-Ablehnung hart; Provenienz erst bei Commit; INV-G-5/6 grün (Crash + Property) |
| **G5 Determinismus & Lints** | G-07 | G1 | 0 `std::HashMap/HashSet`; 0 Indexausdrücke in Produktion; `cast_*` auf `deny`; `clippy -D warnings` grün; Zwei-Prozess-Golden-Test grün |
| **G6 Erase-Layer** | G-01, G-02, G-14 | G2, G3, G4, G5; **E0 (K-45) im Treiber**; `ports`: `LAYER_GRAPH`; D-G2/D-G4 entschieden | §5 vollständig; Konformanz C1–C8; Crash-Matrix §5.7; `T-DEL-1`-Graph-Canary; Alt-`Purger` entfernt; `bytes_freed` gemessen |
| **G7 Tests ausbauen** | G-19 | fortlaufend ab G2 | loom, Property-Referenzmodell, Fuzz-Korpus, Mutation-Garantien (§8) |
| **G8 Gates/CI** | G-19, G-20 | G0 | `graph-ci.yml` aktiv; Baselines schrumpfen nur (Ratchet); Doc-Gate (Symbol-Existenz) |
| **G9 Ressourcen/Perf** | G-18 | G2, G3 | Grenzen §6.2 konfigurierbar und getestet (INV-G-18); `stats()` vollständig; Bench-Gates G-PERF-1/2 |

**Kritischer Pfad:** G0 → G1 → (G2 ∥ G3) → G4 → G6 (blockiert zusätzlich durch E0/K-45 und `ports`-Konstante).

**Sofortmaßnahmen ohne Architekturänderung (Risikoreduktion, vor G2):**
1. `rollback_to_tx` ⇒ `Err(NotSupported)` statt `Ok(())` (G-04).
2. `load_from_storage`: unlesbaren Tombstone-Schlüssel und verworfenes `tombstone_edges_direct`-Ergebnis als Fehler propagieren (G-03).
3. `GraphPurger::purge`: Parse-Fehler von `target_id` ⇒ `Err`, `bytes_freed` auf 0 setzen oder entfernen, Doku „nur logische Maskierung, kein Erase“ (G-02), solange G6 aussteht.
4. `InnerWriteGuard::drop`: Publikation bei `std::thread::panicking()` unterdrücken (Minimalfix G-05).

---

## 10. Widerspruchsregister

| ID | Aussage A | Aussage B | Auflösung |
| --- | --- | --- | --- |
| W-01 | `lib.rs:11-20`: Locks sind `parking_lot::RwLock` | Code: `Mutex<GraphInner>` + `ArcSwap` | Code gilt; Doku neu (G0), Modell §4.3 |
| W-02 | SPEC §3.1: graph darf `ports, types` | `capabilities.fragment.toml`: `may_depend_on = []` | SPEC gewinnt (Rang 1), Fragment angleichen (D-G1) |
| W-03 | `lib.rs`: „5-Signal Fusion“ | `Cargo.toml description`: „4-Signal Fusion“ | klären gegen Engine-Hybrid-Suche [?] P-G11; eine Formulierung |
| W-04 | README: „Vertrag in `src/contract.rs`“, `Clock`/`Rng` neutral | `contract.rs` nicht in `lib.rs` deklariert; `ports` liefert `Clock`/`Rng` | Datei löschen (D-G5) |
| W-05 | README: „Determinismus durch `BTreeMap`/`BTreeSet`“ | 21 Dateien `std::HashMap/HashSet`, `scc::HashMap`, `ahash` | Code an Aussage anpassen (§6.1) |
| W-06 | README/`API.md`: `PprConfig`, `PprAlgorithm::{Dense…,ShadowMode}` als Graph-API | `PprConfig` liegt in `contextra-types`; Algorithmenwahl in `ppr/` | `API.md` aus Code generieren (G8) |
| W-07 | `Cargo.toml`: `ppr-forward-push` „CI-Kompatibilität `rust-ci.yml`“ | `rust-ci.yml` existiert nicht (`.github/workflows/` nur `erasure-gates.yml`) | Feature entfernen (§6.5) |
| W-08 | `lib.rs`: „133/133 Tests grün“ | 414 Test-Vorkommen, nie gemessen | Stempel entfernen |
| W-09 | `lib.rs`: `#![deny(dead_code)]` | `contract.rs`: 6× `#[allow(dead_code)]` | durch W-04 erledigt |
| W-10 | SPEC §3.3: `db` nutzt graph „nur dev“ | `db/Cargo.toml:39`: `contextra-graph = { workspace = true }` in Hauptsektion [?] | P-G12 prüfen, SPEC/Capabilities angleichen |
| W-11 | SPEC §5.7 Zeile 13: Schlüssel `__graph:entity/edge/community` | Tombstone-Marker `graph:entity:deleted:` ohne `__` | §4.5 vereinheitlicht |
| W-12 | SPEC §5.1/I-3: kein Wiederaufleben | Purger maskiert nur RAM, Storage-Schlüssel bleiben | G-02 / §5 |
| W-13 | `API.md`: `rollback_to_tx` gelistet | Implementierung No-op | G-04 |
| W-14 | `visibility.rs`: AGT-GRAPH-001 „TxId-Origin-Invariante“ | nur `debug_assert!`+`warn!` | §4.4.4 hart |
| W-15 | `Edge`-Label in README-Beispiel (`"relates"`), Extraktor `WORKS_AT` … | Label weder im CSR noch in der Persistenz | D-G3 |
| W-16 | `tools/erasure_gates.py:27` erwartet `crates/contextra-graph/src/erasure.rs` | Datei existiert nicht | §5.1.2 legt sie an |

---

## 11. Blinde Flecken und Prüfaufträge (statisch nicht entscheidbar)

Jeder Auftrag nennt Befehl/Quelle und die **festgelegte Folge** je Ergebnis.

| ID | Frage | Prüfung | Folge |
| --- | --- | --- | --- |
| P-G1 | Baut der Crate mit `--no-default-features`, `--all-features`, `--features docid-128`? | `cargo check -p contextra-graph --no-default-features` usw. (Toolchain 1.89 über conda-forge, `AGENTS.md`) | Fehler ⇒ G-08 bestätigt, G0-Pflicht |
| P-G2 | Wie viele `clippy`-Verstöße (`indexing_slicing`, `disallowed_types`, `cast_*`) bestehen? | `cargo clippy -p contextra-graph --all-targets -- -D warnings` | Zahl als Baseline für G5-Ratchet |
| P-G3 | Ist `StorageEngine::put/delete(tx, …)` tx-gepuffert (wirksam erst bei Commit)? | `contextra-ports/src/…StorageEngine`, Impl in `store`/Testkit | Nein ⇒ §4.4.1 Alternative (Delete ins Commit), G-06 S1 |
| P-G4 | Greift `traverse`/BFS auf `tombstoned_edges` **und** `is_edge_visible` zu? (alle Algorithmen einzeln) | `grep -n "tombstoned_edges\|is_edge_visible" src` je Pfad | Pfad ohne Tombstone-Check ⇒ S1 (Erase-Leck), Test in INV-G-7 |
| P-G5 | Wird `edge_reinforcement`-/`percolation`-/`session_dag`-Zustand persistiert/gelöscht? | Code lesen; Erase-Scope erweitern | Persistenter Zustand ohne Scope ⇒ neuer Datenort in SPEC §5.7 |
| P-G6 | Werden Hyperkanten unter `HYPEREDGE_PREFIX` / `HYPEREDGE_BY_ENTITY_PREFIX` persistiert, und mit welchem Namensraum? | `hyperedge.rs`, `engine/collection/relate.rs:178` | Außerhalb `__graph:` ⇒ in §4.5 aufnehmen, Migration |
| P-G7 | Löschen `cascade_invalidate_*` (Supersede) persistent? | `cascade.rs` + Engine `crud/links.rs:90` | Nein ⇒ Wiederaufleben nach Restart (INV-G-9) |
| P-G8 | Gilt die Lock-Reihenfolge `collections → kv_locks → embedder` des Engines auch rund um `graph_index`-Aufrufe? | `engine/collection/*` | Graph-Lock unter Engine-Lock über `.await` ⇒ Befund Engine |
| P-G9 | Felder von `contextra_types::Entity`/`Edge` (Label, `derived_from`, Tenant)? | `contextra-types/src/types/domain/*` | Fehlt Label/`derived_from` ⇒ `types`-Änderung (§3.2 Regel 3) in D-G3 |
| P-G10 | Eindeutigkeit von `HyperEdgeId::new(tx_id)` bei mehreren `relate` je Tx; Kürzung `RoleId` | `engine/collection/relate.rs`, Tests | Kollision möglich ⇒ Engine-Ticket, WP-G1 liefert API |
| P-G11 | „4- oder 5-Signal“? | `engine` Hybrid-Suche, `rank` | eine Zahl in allen Doku-Stellen |
| P-G12 | Ist `db → graph` Produktivkante? | `db/Cargo.toml`, `db/src` | SPEC §3.1/§3.3 + `capabilities.toml` + Anhang A angleichen |
| P-G13 | Existieren `LICENSE-MIT`/`LICENSE-APACHE` im Crate (README behauptet es)? | `ls crates/contextra-graph` | Fehlend ⇒ Datei ergänzen oder Aussage streichen |
| P-G14 | Realistische Zielgrößen (Knoten/Kanten je Mandant, Startzeitbudget, p99-Commit)? | Messung mit `csr_traversal_bench`, Produktprofil | G-PERF-1/2 Zielwerte fixieren |

**Bekannte Grenzen dieser Analyse:** keine Laufzeitmessung; Klon war Shell-Commit-Historie (Commit-Messages nicht aussagekräftig); `docs/erasure/00–14` fehlen im Repo (SPEC §2) – Layer-Details für Graph stammen aus `docs/SPEC.md` und `docs/Contextra – Implementierungsspezifikation vollständige Löschung (Erasure).md` (E5-Abschnitt, Zeilen 200–202), nicht aus der fehlenden Detailquelle `08`; Interface-Spezifikationen (`CONTEXTRA_INTERFACE_SPECIFICATION*.md`) wurden gemäß SPEC §0 nicht geladen.

---

## 12. Entscheidungsregister (offen, mit Empfehlung)

| ID | Frage | Empfehlung | Konsequenz bei Alternative |
| --- | --- | --- | --- |
| **D-G1** | Abhängigkeit von `ports`/`types`: Pflicht oder Autarkie? | **A:** Pflicht-Abhängigkeit, Schein-Features entfernen, Capabilities angleichen | B (Autarkie): Neuschnitt ≈ 22 k LOC, `compat/`-Adapter, 6–8× Aufwand von G1 |
| **D-G2** | Wer löscht die `__graph:`-Schlüssel physisch? | **Variante 1:** Plan liefert abgeleitete Schlüssel (`derive_keys`), `purge_store` löscht | Variante 2 braucht `KeyDeleter`-Port in `ports` und Journal-Anpassung |
| **D-G3** | Label und Edge-Identität | Label speichern (`LabelInterner`), Version je Storage-Schlüssel | Ohne Label bleibt typisierte Relationsabfrage unmöglich; README/Extraktor-Doku entsprechend zurücknehmen |
| **D-G4** | Mehrquellen-Löschpolitik | `DropIfAnySourceErased` (konservativ); `Recompute…` nur *Standard* | Recompute verlangt Einzelbeitrags-Speicherung (Speicher ↑) |
| **D-G5** | Schicksal von `contract.rs` | löschen | Alternativ als `ports`-Brücke verdrahten – kein Bedarf erkennbar |
| **D-G6** | Hop-/Knotenlimit-Überschreitung | Fehler oder `truncated`-Flag im Ergebnis, nie stilles Kappen | Stilles Kappen verfälscht Ranking unsichtbar |

---

## Anhang A – Reproduzierbare Evidenz

```bash
cd contextra/crates/contextra-graph
# Umfang
find src -name '*.rs' | xargs cat | wc -l                        # 22439
# std-Collections im Produktionscode (Import-Zeilen)
grep -rn "use std::collections" src --include=*.rs | grep -E "HashMap|HashSet" | grep -v "/tests"
# Orphan-Modul
grep -n "mod contract" src/lib.rs                                 # kein Treffer
# Snapshot-Publikation (Klon im Drop)
sed -n 140,162p src/csr/inner/mod.rs
# No-op-Rollback
grep -n "fn rollback_to_tx" -A4 src/csr/graph_index/mod.rs
# Purger-Tombstone mit TxId::MAX
grep -n "u64::MAX" src/purger.rs
# Persistenz-Vollscan
grep -n 'scan_prefix(b"")' src/csr/graph_persist.rs
# Feature-Weiterleitung docid-128
grep -n "docid-128" Cargo.toml ../contextra-types/Cargo.toml
# Gate erwartet nicht existierende Datei
grep -n "contextra-graph/src/erasure.rs" ../../tools/erasure_gates.py
```

## Anhang B – Traceability Befund → WP → Invariante → Test

| Befund | WP | Invariante | Primärtest |
| --- | --- | --- | --- |
| G-01, G-02 | G6 | INV-G-9, -14, -15, -16 | Konformanz C1–C8, Crash-Matrix, Canary |
| G-03 | G3 | INV-G-9, -10, -11 | Bit-Flip, Fuzz, Migrations-Crash |
| G-04 | G4 | INV-G-6 | `rollback_to_tx_returns_err_or_restores` |
| G-05 | G2 | INV-G-2, -3, -4 | Panic-Test, loom, Perf-Gate |
| G-06 | G4 | INV-G-5, -6 | Crash zwischen Storage-Commit und `graph.commit` |
| G-07 | G5 | INV-G-1, -12 | clippy-Gate, Zwei-Prozess-Golden |
| G-08, G-09, G-11, G-20 | G0 | – | Feature-Matrix-CI, Doc-Gate |
| G-10, G-15, G-16, G-17 | G1 | INV-G-4, -18 | `public-api`-Diff, ID-0-Test |
| G-12 | G4 | INV-G-8 | TxId-Ablehnungstests |
| G-13 | G3 | INV-G-10 | Roundtrip mit Label und Parallelkanten |
| G-14 | G6 | INV-G-15 | Mehrquellen-Löschtest je Policy D-G4 |
| G-18 | G9 | INV-G-18 | Grenzwert-Properties |
| G-19 | G7, G8 | alle | CI-Jobs §8 |
