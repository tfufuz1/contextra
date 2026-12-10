<!-- PLAN.md, Rang 4 nach docs/SPEC.md §2 (D-106). Normtext steht in der SPEC; diese Datei beschreibt nur die Umsetzung. -->
# PLAN `contextra-graph`

## 1. Kopf

| Feld | Wert |
| --- | --- |
| Crate | `contextra-graph` (`crates/contextra-graph`) |
| Ring/Klasse | 0 |
| Disposition | behalten, optional, Default aus (`D-134`) |
| Stand | 10.12.2026, `HEAD 000d50a86` |
| Reifegrad | Entwurf; Befunde am HEAD nachgeprüft (per `grep`, nicht gebaut) |
| Entscheidungen | D-33, D-34, D-45, D-58, D-64, D-72, D-73, D-134 |
| Befunde | `W-71`, `W-42`, `AU-N06`, `AU-N07`, `AU-F03`, `ST-34`, `GX-1`…`GX-8` |
| SPEC | §3.1, §4, §6.9, §8.7, §11 |

**Prüfgrenze.** Die Erstfassung (09.12.2026) entstand ohne Toolchain. Jeder Befund ist im ersten Schritt seines Pakets am Code nachzuprüfen (`CLAUDE.md`, Ablauf Schritt 1). Abweichungen gegenüber der Erstfassung stehen in §3.2.

## 2. Zweck und Abgrenzung

Vor 1.0 wird `contextra-graph` auf **CSR + PPR + Erasure** geschrumpft, aus dem Release-Baum entfernt und hinter Feature `graph` (Default aus) entkoppelt. Nach 1.0 kann er nur als **abgeleitete, `CommitSeq`-treue Sicht** über den Commit-Pfad (SPEC §6.9) zurückkehren, und nur mit einem Eval-Gewinn von mindestens +0,02 nDCG@10 auf dem Multi-Hop-Teilset (`D-134`).

| Horizont | Inhalt | WPs | Gate |
| --- | --- | --- | --- |
| H1 – vor 1.0 | Rückbau, Lint-Lücke, Kodierer, Entkopplung, synchrone Traits | `G-1`…`G4` | `cargo tree -p contextra-cli -e normal` ohne `contextra-graph`; Build mit/ohne `graph` |
| H2 – Wiedereinstieg | Sichtbarkeit über `CommitSeq`, Staging außerhalb des Snapshots, Leistung, Eval | `G5`…`G7` | `D-45`-Graph-Gate, `PA-40`-Profil, Eval-Gewinn |

**Nicht Aufgabe des Crates:** Commit, Rollback und Versionsprotokoll (gehören dem Store, §6.9), bitemporale Traversierung (`D-124` Z4), Community-Erkennung, Perkolation, PathRAG, Hyperkanten (`D-134`).

## 3. Ist-Stand

Status: **E** (Entwurf) · C `G0`…`G5` · T `G0`…`G5` · M –

Umfang am HEAD: 16 342 Zeilen `src` (`csr` 7 320, `ppr` 3 346, `path_rag` 1 059, `cascade` 937, `community` 827, `erasure` 700, `hyperedge` 631, `percolation` 314), 154 `pub fn` (grobe Zählung, `grep -c`).

### 3.1 Befunde

Neue Befunde tragen die Kennung `GX-n` und werden in `docs/fehlerinventar.md` aufgenommen.

| ID | Befund | Fundstelle (HEAD) | Wirkung | WP |
| --- | --- | --- | --- | --- |
| `GX-1` | ✔ erledigt in `G0`. Das crate-eigene `clippy.toml` ersetzte das Workspace-`clippy.toml` vollständig (Clippy liest nur die nächstgelegene Datei). `disallowed-types`/`disallowed-methods` greifen hier nicht. | `crates/contextra-graph/clippy.toml` (in `G0` gelöscht; enthielt nur `await-holding-invalid-types`); am HEAD tatsächlich 108 Treffer in 32 Dateien (auch `csr/`, `ppr/`), dazu ein verschluckter Lesefehler (`.ok()`, D-93) in `is_entity_deleted` | Regel „kein `std` `HashMap`“ (SPEC §4) unbemerkt verletzbar | `G0` |
| `GX-2` | ✔ erledigt in `G5` (`D-150`): Port nimmt `SourceScope` statt `seq_no`. Snapshot-Abfragen wandeln die Store-Sequenz direkt in eine Transaktions-ID (`TxId::new(seq_no)`); SPEC §6.9 verbietet das. | `csr/graph_index/mod.rs:129,171` | Sichtbarkeit hängt an zufälliger Übereinstimmung zweier Zähler | `G5` |
| `GX-3` | ✔ erledigt in `G5` (`D-150`): kein Staging mehr, Mutationen als `GraphBatch` mit einem `publish`. Unbestätigte Schreibvorgänge (`staged_*`) liegen im veröffentlichten Leser-Snapshot `GraphInner`. | `csr/inner/mod.rs:44-46` | Leser tragen Staging-Kosten; Korrektheit hängt an Filterdisziplin | `G5` |
| `GX-4` | Schreib-Guard veröffentlicht beim `Drop` eine volle Kopie; `Arc::make_mut` kopiert große Maps bei gehaltenem Snapshot. | `csr/inner/mod.rs:218-221` | vermutete Mitursache des superlinearen Kanten-Inserts (`Spez. P-03`, `PA-40`), unbelegt bis `G6` | `G6` |
| `GX-5` | (Erstfassung: Engine nutzt `cascade`, `hyperedge`, `community`, `percolation` produktiv.) Am HEAD **nicht mehr zutreffend**: kein `contextra_graph` in `crates/contextra-engine/src`. Offen bleiben die Port- und Typ-Symbole `GraphCollectionMutation`, `RoleId`, `HyperEdgeId`, `CommunityResolver`, `path_rag_at`, `GraphTraversalStrategy::PathRag`. | `contextra-ports`, `contextra-types` | `G1` ist nur Verifikation plus Gate | `G1`, `G2` |
| `GX-6` | Reihenfolgekonflikt: SPEC §11 setzt `F1.5` (Nr. 19) vor `F1.7` (Nr. 21); `bincode` steckt auch in `hyperedge.rs`, das erst `F1.7` löscht. | SPEC §4 R-7, §11; `hyperedge.rs:191,201` | Wegwerf-Kodierer oder rotes `F1.5`-Gate | Rückfrage R1 |
| `GX-7` | `D-64` führt „n-äre Relationen“ als Feature `graph`; `D-134` entfernt `hyperedge`. Das `D-45`-Gate `hyperedge_2ary_insert ≤ 5 µs` (SPEC §10.2) wird gegenstandslos. | Register, SPEC §10.2 | Widerspruch im Register, totes Gate | Rückfrage R2 |
| `GX-8` | `#![deny(dead_code)]` sieht `pub fn` nicht; tote öffentliche Funktionen fallen nicht auf. | `lib.rs:1` | öffentliche Oberfläche wächst ungeprüft | `G2`, `G4` (Gate `pub fn`) |

**Bestätigte Altbefunde:** `AU-N06` (Default `rebuild_threshold: 1000`, synchrone Vollkompaktierung im Aufruferpfad, `csr/types.rs`), `AU-N07` (1 024 COW-Shards), `arc-swap` (`csr/inner/mod.rs`), `bincode` (`graph_persist.rs`, `hyperedge.rs`; `deny.toml` Ausnahme `RUSTSEC-2025-0141`), Graph in Root-`default-members` (`Cargo.toml:43`).

### 3.2 Abweichungen der Erstfassung vom HEAD

| Thema | Erstfassung | HEAD | Folge |
| --- | --- | --- | --- |
| Form | eigene Gliederung | 15 Pflichtabschnitte fehlten (`K3`) | `G-1` |
| `D-149` | Vorschlag „Graph-Sichtbarkeit als `D-149`“ | `D-149` ist vom Store vergeben (`compact`) | ✔ als `D-150` eingetragen (`G5`) |
| Engine-Kante | produktive Nutzung | keine Nutzung in `src`; `engine/Cargo.toml` hat `optional = true` und Feature `graph`, aber kein `cfg(feature = "graph")` | `G1` = Verifikation + Gate |
| Verwaiste Engine-Tests | – | acht Dateien in `crates/contextra-engine/tests/` importieren `contextra_graph::CsrGraph` und sind nicht registriert (`autotests = false`) | Befund `GX-9` in `G1`, Engine-Eigentum |
| `E-53`-Charakterisierung | in `G1` anlegen | `crates/contextra-engine/tests/supersedes_semantics.rs` existiert und ist registriert | in `G1` Abdeckung der Regeln 1–4 prüfen |
| `GX-1`-Fundstellen | `csr/inner`, `tombstone.rs`, `ppr/*` | nur noch `path_rag/*`, `cascade.rs` | Ursache bleibt, `G0` nötig |
| `pub fn` | 177 | 57 (`G4`) | Gate-Schwellen in `G2`/`G4` neu messen |
| Lieferform | „jedes Paket ist ein PR“ | `CLAUDE.md`: keine Branches | Commit-Folge direkt auf `main` |
| Kompaktierung | außerhalb beider Locks mit Nachlauf | vereinfacht: unter `writer`, nicht unter `published` (§5.2) | Rebase-Pfad entfällt bis `G6` |

## 4. Abhängigkeiten

| Richtung | Crate | Art | Stand HEAD | Ziel |
| --- | --- | --- | --- | --- |
| nutzt | `contextra-ports` | `GraphIndex` (async) | Pflicht | synchroner `GraphIndex` (`G4`) |
| nutzt | `contextra-types` | `EntityId`, `DocId`, `GraphTraversalStrategy` | Pflicht | ohne `PathRag` (`G2`) |
| nutzt | `bincode`, `arc-swap` | Kodierung, Veröffentlichung | Pflicht | entfallen (`G3`) |
| wird genutzt von | `contextra-engine` | Feature `graph` | optional, im Code ungenutzt | Anbindung erst `G7` |
| wird genutzt von | `contextra-testkit` | Konformanz `GraphIndex` | Pflicht | synchron (`G4`) |
| Workspace | Root-`Cargo.toml` | `default-members` | enthalten | entfernt (`G4`) |

`capabilities.toml`: `may_depend_on = ["contextra-ports", "contextra-types"]` bleibt; nur die Beschreibung ändert sich (`W-42`, Rückfrage R3).

**Engine-Kante:** Die `PLAN.md` der Engine hat noch nicht die Pflichtgliederung (`K3`, vorbestehend). Die Engine-Zeile steht deshalb hier und nicht in §14, bis die Engine-Planung normalisiert ist. Engine-Gegenstücke: `G1` (Gate, Befund `GX-9`) und `G7` (Anbindung).

## 5. Zielarchitektur

### 5.1 Modulschnitt nach H1

| Modul | Inhalt | Bleibt, weil |
| --- | --- | --- |
| `csr/` | `CsrBase` (Offsets, Ziele, Gewichte), `GraphDelta`, `GraphWriterState`, Traversierung, Kompaktierung | Kern von `D-58`/`R-03` |
| `ppr/` | Forward-Push, Dense, Kostenmodell, `PprContext` | einziges verbleibendes Signalverfahren (`D-64`) |
| `codec.rs` (neu) | versionierter LE-Kodierer `CGE3`/`CGP3` | ersetzt `bincode` (`D-33`) |
| `erasure.rs` | `GraphErasure`, `GraphScanner` | Löschkern `D-34` |
| `error.rs`, `lib.rs` | `GraphError` | – |

Entfällt: `community/`, `percolation`, `path_rag/`, `hyperedge.rs`, `cascade.rs`, `arc_slice.rs` (sofern danach ohne Nutzer), Feature `graph-connectivity-health`, Communities-Persistenz, `test_doubles` für entfernte Traits.

### 5.2 Nebenläufigkeitsmodell

Entscheidung: **ein Schreiber, viele Leser, Veröffentlichung durch Zeigertausch.** Das ist das einfachste korrekte Modell und passt zum Applier-Prinzip aus §6.9 (genau ein Schreiber).

```rust
pub struct CsrGraph {
    config: CsrGraphConfig,
    // Zustand des einzigen Schreibers; nie für Leser sichtbar.
    writer: parking_lot::Mutex<GraphWriterState>,
    // Veröffentlichter, unveränderlicher Stand. Leser klonen nur den Arc.
    published: parking_lot::RwLock<Arc<GraphSnapshot>>,
}

pub(crate) struct GraphSnapshot {
    base: Arc<CsrBase>,      // kompaktiert, unveränderlich
    delta: Arc<GraphDelta>,  // nur bestätigte Änderungen seit base
    applied: CommitSeq,      // höchste angewandte Sequenz (ab G5)
}
```

Regeln:

1. **Leser** halten `published.read()` nur für `Arc::clone` (O(1)) und rechnen danach ohne Lock. Kein Lock über `.await`, kein Lock während PPR.
2. **Schreiber** nehmen `writer`, bauen ein neues `GraphDelta` (Copy-on-Write nur der berührten Adjazenzlisten) und tauschen unter `published.write()` den Arc. Lock-Reihenfolge strikt `writer` → `published`. Veröffentlicht wird **explizit** mit `publish()` nach erfolgreichem Batch, nie implizit im `Drop`; ein Fehler mitten im Batch veröffentlicht nichts (`I-GRA-3`).
3. Beide Locks sind **Blatt-Locks**: Während sie gehalten werden, ruft der Graph keinen Store, keinen Port und keinen Callback auf. Der Graph braucht damit keinen Rang in der Store-Ordnung R-5.
4. **Kompaktierung** (`base + delta → neue base`) läuft zunächst unter dem `writer`-Lock, aber nicht unter `published`. Leser werden nie blockiert, und es gibt keinen Nachlauf- oder Rebase-Pfad mit eigener Fehlerfläche. Kompaktierung außerhalb des Locks mit Rebase wird erst erwogen, wenn die Messung in `G6` einen untragbaren Schreiber-Stillstand zeigt.
5. Schwelle `max(4_096, base_edges / 8)` statt fester 1 000 (`AU-N06`, umgesetzt in `G6`). Kompaktierung nie im Insert-Pfad, sondern auf Anforderung des Besitzers.

`arc-swap` entfällt damit ersatzlos (`D-134`). Loom ist nicht nötig: keine eigene Atomics-Logik, nur `parking_lot`-Locks. Stattdessen Stresstest (§11).

### 5.3 Sichtbarkeit (Ziel für H2, `G5`)

Entscheidung (`D-150`): **Der Graph führt keine eigenen Tombstones und keine `TxId`-Fenster.** Jede Kante trägt die Herkunft `source: DocId` (heute `source_doc_ids`). Eine Kante ist sichtbar, wenn ihr Quelldokument in `QueryScope.allowed` liegt. Sichtbarkeit, Ersetzung (`E-53`), Zugriffsfilter (`D-54`) und Mandantengrenze gelten so wie für Vektor und Text, ohne zweite Wahrheit.

Folgen: `tx_valid_froms/tos`, `tombstoned_edges`, `visibility.rs` und die `AGT-GRAPH-001`-Heuristik entfallen. Eine zurückgezogene Kante bleibt bis zur nächsten Kompaktierung physisch, ist aber unsichtbar. Physisch entfernt wird über `GraphErasure` (`D-34`). Eingetragen als `D-150`. Port: `GraphIndex::traverse_at`/`personalized_page_rank_at`/`multi_traverse_at` nehmen `&dyn SourceScope` (`AllSources`, `AllowedSources`); die Engine bildet `QueryScope.allowed` darauf ab, sobald das Feature `graph` einen Aufrufer hat.

## 6. Datenformate und Persistenz

In 1.0 ist das Feature aus, also wird nichts geschrieben. Bis zum Wiedereinstieg gilt der Kodierer aus `G3`:

| Rahmen | Inhalt | Kodierung |
| --- | --- | --- |
| `CGE3` | Entität | Magic 4 B · Version 1 B · `EntityId` u64 LE · Name, Typ je u32-Länge + UTF-8 |
| `CGP3` | Kantenpayload | Magic · Version · Gewicht f32 LE (beim Lesen auf endlich und ≥ 0 geprüft) · `DocId` · Business-Fenster als `Option<i64>` mit Tag-Byte |

Unbekannte Version oder Altformat (bincode, rohes `f32`) ergibt `ContextraError::FormatIncompatible` (`D-33`, 0.1.0-Format-Cut, keine Migration). Kein stilles Überspringen: defekte Datensätze werden gezählt und als Fehler gemeldet. Neue `ContextraError`-Varianten nur am Ende. Weil bei ausgeschaltetem Feature nichts persistiert wird, ist das Format bis `G7` nicht an ein Plattenformat des Stores gebunden. Nach dem Wiedereinstieg zieht der Graph in ein eigenes Segment unter `store_format` mit Versionsbyte; das ist ein Plattenformat und braucht dann eine Rückfrage.

## 7. Fehlerverhalten

| Fall | Verhalten |
| --- | --- |
| ungültiges Gewicht (NaN, ∞, < 0) | `InvalidInput` an der Einfügegrenze, nichts geändert |
| Anker unbekannt | leeres Ergebnis, kein Fehler |
| Budget überschritten (`MAX_VISITED_NODES`, Speicher) | `ResourceExhausted`; Engine degradiert das Signal |
| defekter persistierter Datensatz | typisierter Fehler mit Zähler, nie Auslassen |
| Altformat oder unbekannte Version | `FormatIncompatible` |
| Feature `graph` aus | kein Typ, kein Staging, kein Laden, 0 Graph-Keys nach Ingest (`D-73`) |

## 8. Invarianten und Garantiegrenzen

| ID | Invariante | Beleg |
| --- | --- | --- |
| `I-GRA-1` | Release-`contextra-cli` enthält `contextra-graph` nicht | `cargo tree -e normal` (Gate `G4`) |
| `I-GRA-2` | PPR deterministisch; Ordnung total: Score absteigend, `EntityId` aufsteigend | Golden- und Property-Test |
| `I-GRA-3` | Der veröffentlichte Snapshot enthält nur vollständig angewandte Batches | Property-Test mit nebenläufigem Leser (`G3`) |
| `I-GRA-4` | Keine Methode von `GraphIndex` führt I/O aus oder ist `async` | Arch-Gate: kein `tokio`/`BoxFuture` in den Trait-Dateien (`G4`) |
| `I-GRA-5` (H2) | Keine Sichtbarkeitsentscheidung nutzt `TxId` | Arch-Gate `g5_graph_sichtbarkeit_ohne_txid`: kein `TxId` in `src` außer Tests, `graph_persist.rs`, `test_doubles.rs` (`G5`) |
| `I-GRA-6` | Abfragen ohne größenproportionale Allokation (Zero-Copy-PPR) | Test `ppr_alloc` |
| `I-GRA-7` | Locks des Graphen sind Blatt-Locks | Lint `await_holding_lock`, Review |

**Garantiegrenze:** Seit `G5` folgt die Graph-Sichtbarkeit nur dem Scope (`D-150`). Der Persistenz-Adapter schreibt bis `G7` über `StorageEngine` mit `TxId`; das berührt keine Sichtbarkeit.

## 9. Öffentliche API

### 9.1 Traits (`D-72`)

`GraphIndex` wird **synchron** und frei von I/O. Lesen, Anwenden und Persistieren werden getrennt, weil der heutige Trait alle drei mischt und deshalb `async` sein muss:

| Teil | Ort | Form |
| --- | --- | --- |
| Lesen: `traverse_at`, `multi_traverse_at`, `personalized_page_rank_at`, `stats` | `contextra-ports::GraphIndex` | `fn … -> Result<Vec<(EntityId, f32)>>`, ab `G5` mit `CommitSeq` |
| Anwenden: Entität/Kante hinzufügen, Kanten eines Dokuments zurückziehen | inhärente Methoden von `CsrGraph` (später `CommitApplier`-Anteil der Engine) | synchron, nur RAM |
| Persistieren/Laden | freie Funktionen in `codec` | `async` nur am I/O-Rand der Engine |

Entfällt aus dem Port: `commit`, `rollback`, `rollback_to_tx`, `last_tx_id`, `traverse_at_time`, `traverse_at_bitemporal`, `path_rag_at`, `add_bidirectional`, `GraphCollectionMutation`, `CommunityResolver`. Commit und Rollback gehören dem Store (§6.9); bitemporale Graph-Traversierung ist verworfen (`D-124` Z4).

### 9.2 Zieloberfläche (≤ 60 `pub fn`)

`CsrGraph::{new, with_config, add_entity, add_edge, retire_doc_edges, publish, compact, snapshot, memory_estimate}`, `impl GraphIndex for CsrGraph`, `CsrGraphConfig`, `PprContext`, `codec::{encode_entity, decode_entity, encode_edge, decode_edge}`, `GraphErasure`, `GraphScanner`, `GraphError`. Alle heutigen `pub`-Felder von `CsrGraph` werden privat (`DEC-13`).

## 10. Umsetzungsschritte

Ein Schritt ist eine Commit-Folge direkt auf `main` (kein Branch, kein PR). Der Test des Schritts wird zuerst geschrieben und ist rot aus dem genannten Grund; danach die einfachste korrekte Umsetzung. Größe: S ≤ 200, M ≤ 600, L ≤ 1 500 geänderte Zeilen. Jedes neue Gate wird einmal absichtlich rot gefahren (R-12).

| Nr. | WP | Schritt | Test zuerst (rot, weil …) | Fertig, wenn | Größe | Rückbau |
| --- | --- | --- | --- | --- | --- | --- |
| 0 | `G-1` | `PLAN.md` auf 15 Pflichtabschnitte | `docs_consistency.py` meldet `K3` für den Graph-Crate | `K3`/`K6` für den Graph-Crate weg, keine neuen Meldungen | S | 0 % |
| 1 | `G0` (`F1.1`) | ✔ Lint-Lücke `GX-1`: eine `clippy.toml`-Quelle | `cargo clippy -p contextra-graph --lib -- -D clippy::disallowed_types` zeigt `path_rag/*`, `cascade.rs`; Arch-Gate „kein crate-eigenes `clippy.toml` ohne P28-Liste“ mit Rot-Probe | beide Clippy-Läufe grün, Gate mit Selbsttest | S | 0 % |
| 2 | `G1` (`F1.7`) | ✔ Engine-Verifikation: Entfernungsprüfung in `tests/arch` um Graph-Symbole für Engine, Fassade, CLI, MCP erweitern; `E-53`-Abdeckung in `supersedes_semantics.rs` prüfen; `GX-9` eintragen | Rot-Probe: Symbol absichtlich in die Engine geschrieben | Gate grün, Befund eingetragen; braucht R1 | S | 0 % |
| 3 | `G2` (`F1.7`) | ✔ Modulrückbau: `community/`, `percolation.rs`, `path_rag/`, `hyperedge.rs`, `cascade.rs`, Feature `graph-connectivity-health`, Port-/Typ-/Testkit-Symbole, Benches, Fuzz-Anteile, `mutants-guarantees.toml` | Entfernungsliste in `tests/arch` (rot: Module vorhanden) | Workspace baut; `pub fn` ≤ 80 (neu gemessen); braucht R1, R3 | L | ≈ 25 % |
| 4 | `G3` (`F1.5`) | ✔ `codec.rs` (`CGE3`/`CGP3`), `graph_persist.rs` umstellen, `ArcSwap` durch §5.2 ersetzen, `publish()` explizit | `cargo tree -p contextra-graph -e normal` enthält `bincode`/`arc-swap`; Golden-Fixtures fehlen; Altformat-Test; `I-GRA-3`-Property | Roundtrip-Proptest, Fuzz baut, `cargo deny check`, Stresstest 1 000× (`heavy`) | M | ≈ 5 % |
| 5 | ✔ `G4` (`V5`) | aus `default-members`, `GraphIndex` synchron, `pub`-Felder privat, Arch-Ausnahme `graph → tokio` weg, CI-Matrix mit/ohne `graph` | Gate „Graph nicht in `default-members`“ und `I-GRA-4` (Rot-Probe) | `I-GRA-1`, `I-GRA-4`, `pub fn` ≤ 60 (gemessen) | M | ≈ 5 % |
| 6 | ✔ `G5` (`F3.7`) | Sichtbarkeit über `CommitSeq` und `QueryScope.allowed`, Staging aus dem Snapshot | Engine-Test `as_of` vor Commit findet Kanten (rot wegen `GX-2`) | `I-GRA-5`; `E-53` auch im Graph-Signal; braucht R4 | L | ≈ 10 % |
| 7 | `G6` (`F3.7`, `PA-40`) | Profil `GX-4`, COW je Adjazenzliste, Schwelle `max(4_096, base_edges / 8)` | Bench `binary_edge_insert` mit Default-Konfiguration und gehaltenem Leser | ≤ 1,5 µs/Kante; 60k → 300k höchstens ×5,5 | M | – |
| 8 | `G7` | Wiedereinstieg: `CommitApplier`-Anteil, Segment unter `store_format`, Start ohne Neuaufbau | Eval Multi-Hop | ≥ +0,02 nDCG@10 (`D-134`); Rückfrage Plattenformat | L | – |

Abgrenzung `G4`: Das Graph-Signal in der Hybrid-Suche existiert am HEAD nicht. Anker-Abbildung, `rayon::join` und `CommitApplier`-Anteil sind Engine-Arbeit in `G7`.

**Reihenfolge:** `G-1` → `G0` → `G1` → `G2` → `G3` → `G4` (H1, Pflicht vor 1.0) → `G5` → `G6` → `G7`. `G1`/`G2` liegen in SPEC §11 auf Nr. 21 (`F1.7`), `G3` auf Nr. 19 (`F1.5`); das Vorziehen ist Rückfrage R1.

**Rückfragen (geschützte Dateien):**

- **R1 Reihenfolge.** `G1`/`G2` vor `F1.5` ziehen, damit kein Wegwerf-Kodierer für `hyperedge` entsteht (`GX-6`). Betrifft SPEC §11 und R-7.
- **R2 Register.** `D-64`-Zeile „n-äre Relationen“ und `D-45`-Gate `hyperedge_2ary_insert` als „ersetzt durch `D-134`“ markieren (`GX-7`).
- **R3 `capabilities.toml`.** Beschreibung des Graph-Crates nach Register Teil 9 (`W-42`); Kante bleibt.
- **R4 Neue Entscheidung.** ✔ freigegeben, eingetragen als `D-150`. Graph-Sichtbarkeit nur über `QueryScope.allowed` und Kanten-Herkunft (§5.3), nächste freie Kennung.

## 11. Teststrategie

- **Behalten:** `ppr_*` (u. a. `ppr_reference_validation`, `ppr_strategy_equivalence`, `ppr_snapshot_isolation`, `ppr_alloc`), `proptest_csr_invariants`, `delta_equivalence`, `persistence_test`, `graph_persist_robustness`, `dangling_nodes_audit_test`, `source_doc_ids_populated`, `integration*`, `ip08_resource_tracker_test`, Erasure-Tests.
- **Löschen mit den Modulen (`G2`):** `hyperedge_*`, `leanrag_*`, `community_*`, `path_rag_at_snapshot`, `docid_128_path_rag`, `leiden_*`, `star_expansion_*`, `graph_collection_mutation_trait_test`, `supersession_characterization_tests` (nach Prüfung der Engine-Abdeckung in `G1`). Übrige einzeln entscheiden, im Zweifel behalten.
- **Neu:** Golden-Fixtures Kodierer, Altformat-Ablehnung, `I-GRA-3` nebenläufig (mehrfach), Build-Matrix mit/ohne `graph`, Ordnungs-Property `I-GRA-2`.
- **Kein Loom** (§5.2); stattdessen Stresstest Schreiber + Leser + Kompaktierung mit Zählern, 1 000 Wiederholungen in der `nextest`-Gruppe `heavy` (`.config/nextest.toml`).

## 12. Gates und Messungen

| Gate | Befehl | Ab |
| --- | --- | --- |
| Doku-Konsistenz | `python3 tools/docs_consistency.py` ohne neue Meldung für den Graph-Crate | `G-1` |
| P28-Liste gilt | `cargo clippy --workspace --all-targets --locked -- -D warnings`; Arch-Gate `clippy.toml` | `G0` |
| Zero-Panic | Clippy-Lauf mit `-F` aus `CLAUDE.md` | immer |
| Entfernung | `tests/arch` Entfernungsliste (Engine-Symbole, Graph-Module) | `G1`, `G2` |
| Abhängigkeiten | `cargo tree -p contextra-graph -e normal` ohne `bincode`, `arc-swap`; `cargo deny check` | `G3` |
| Release-Baum | `cargo tree -p contextra-cli -e normal \| grep contextra-graph` leer | `G4` |
| Oberfläche | `pub fn`-Zählung ≤ 80 (`G2`), ≤ 60 (`G4`), jeweils neu gemessen | `G2`, `G4` |
| Leistung | `binary_edge_insert` ≤ 1,5 µs/Kante (`D-45`), ext4 | `G6` |

## 13. Risiken und Rückfall

| Risiko | Wirkung | Gegenmaßnahme |
| --- | --- | --- |
| Supersede-Verhalten bricht beim Entfernen von `cascade` | falsche Suchtreffer | geprüft in `G1`: Engine nutzt `cascade` nicht, §8.7 trägt die Semantik unabhängig vom Graph; der Engine-Test ist aber defekt (`GX-10`) |
| Rückbau entfernt später nötigen Code | Mehraufwand nach 1.0 | Git-Historie; Rückkehr nur über `G7`-Gate (`D-134`) |
| Verwaiste Engine-Tests (`GX-9`) brechen unbemerkt weiter | toter Testcode | Befund in `docs/fehlerinventar.md`, Entscheidung durch Engine |
| Sichtbarkeit über `QueryScope` teurer als `TxId`-Vergleich | PPR-Latenz | Bitmap-Abfrage je Kante O(1); Messung in `G6` |
| Kompaktierung unter `writer` blockiert Schreiber lange | Schreiber-Stillstand | Messung in `G6`; erst dann Rebase-Variante |
| Kodierer-Fehler | Datenverlust beim Laden | Fuzz, Golden, fail-closed mit `FormatIncompatible` |
| `Edge` in `contextra-types` trägt noch `tx_valid_from/to`; der Graph ignoriert sie stillschweigend | Aufrufer erwarten Tx-Sichtbarkeit, die es nicht mehr gibt | Felder mit types `F1.3` entfernen (offen, Partner `contextra-types`) |
| Kanten ohne `source_doc_id` sind unter `AllowedSources` unsichtbar | Graph-Signal leer, wenn die Ingestion keine Herkunft setzt | Engine setzt Herkunft beim Einspielen; Test beim Wiedereinstieg (`G7`) |

**Rückfall:** Jedes Paket ist eine eigene Commit-Folge auf `main` und einzeln per `git revert` rücknehmbar.

## 14. Offene Abhängigkeiten zu anderen Crates

| Partner | Abhängigkeit | Gegenstück |
| --- | --- | --- |
| `contextra-ports` | `GraphCollectionMutation`, `CommunityResolver`, `path_rag_at` entfernen (`G2`); `GraphIndex` synchron (`G4`); `SourceScope` statt `seq_no` (`G5`) | `crates/contextra-ports/PLAN.md` §14 |
| `contextra-types` | `GraphTraversalStrategy::PathRag` entfernen (`G2`) | `crates/contextra-types/PLAN.md` §14 |
| `contextra-testkit` | Konformanz `GraphIndex` und `in_memory_graph` mitziehen (`G2`, `G4`, `G5`: Fall `source_scope`) | `crates/contextra-testkit/PLAN.md` §14 |
| `contextra-arch-tests` | Gates `clippy.toml` (`G0`), Entfernung (`G1`, `G2`), `default-members` und `I-GRA-4` (`G4`), `I-GRA-5` (`G5`) | `tests/arch/PLAN.md` §14 |

### 14.1 Offene Punkte nach `G5` (Übergabe: `HANDOFF.md`)

| Punkt | Paket | Partner |
| --- | --- | --- |
| Engine bildet `QueryScope.allowed` auf `AllowedSources` ab, sobald Feature `graph` einen Aufrufer hat | `G7` | `contextra-engine` |
| `in_memory_graph` (testkit) enthält noch Tx-Staging (`StagedGraphOp`, `last_tx`); ohne Wirkung auf den Port, entfernen | nächster testkit-Schritt | `contextra-testkit` |
| `CsrGraph` läuft nicht gegen `run_graph_index_suite` (keine testkit-Dev-Abhängigkeit); Scope durch eigene Tests abgedeckt | `G7` oder Arch-Entscheidung | `contextra-testkit` |
| Feld `storage`, `with_storage`, `apply_persisted` und `TxId` in `graph_persist.rs` entfallen mit dem `CommitApplier`-Wiedereinstieg | `G7` | `contextra-store`, `contextra-engine` |
| `tx_valid_from/to` aus `contextra_types::Edge` entfernen | types `F1.3` | `contextra-types` |
| Engine-Tests mit `graph` kompilieren nicht (`query_builder_scope_acorn`, fremde Vector-Änderung) | – | `contextra-engine`, `contextra-vector` |

Engine-Kante: siehe §4 (Engine-Plan ohne Pflichtgliederung).

## 15. Änderungsprotokoll

| Datum | HEAD | Änderung | Entscheidung |
| --- | --- | --- | --- |
| 10.12.2026 | `HEAD` | `G5`: `D-150` eingetragen (R4). Port `SourceScope` (`AllSources`, `AllowedSources`) statt `seq_no`; Graph ohne Staging, Tombstones und Tx-Fenster (`GX-2`, `GX-3`); `EdgePayload` mit Business-Fenster und `source_doc_id`. Mutationen als `GraphBatch` + `apply` mit genau einem `publish`, Validierung vor jeder Änderung; Entfernen physisch über `retain_edges`; `apply_persisted` schreibt zusätzlich über `StorageEngine`. `GraphErasure::purge` entfernt Kanten physisch. Altmarker `graph:entity:deleted:` werden nur noch gelesen. Abweichung: Feld `storage` und `with_storage` bleiben bis `G7` (Persistenz-Adapter). Tests: Batch-Atomarität (Rot-Probe ohne Validierung), Scope in Traversierung und PPR, Referenzmodell-Proptest statt Tx-Fenster-Proptests; Tx-Isolationstests entfallen mit der Semantik. Arch-Gate `I-GRA-5` mit Selbsttest und Rot-Probe; Testkit-Fall `source_scope` mit Mutante | D-150 |
| 10.12.2026 | `cd649d81c` | Offene Punkte nach `G5` in §14.1 und §13; Übergabedokument `HANDOFF.md` | D-150 |
| 09.12.2026 | – | Erstfassung (Implementierungsspezifikation, ohne Toolchain) | D-134 |
| 10.12.2026 | `HEAD` | `G4`: `GraphIndex` synchron und nur lesend (`traverse_at`, `multi_traverse_at` mit Default, `personalized_page_rank_at`, `stats`); Löschzustand für PPR aus dem RAM statt per Speicherzugriff (Test `ppr_liest_loeschzustand_ohne_speicherzugriff` ersetzt den D-93-Test, der Lesefehler kann nicht mehr auftreten). Abweichung: Mutationen (`add_entity`, `add_edge`, `remove_*`) bleiben inhärent `async`, weil sie noch über `StorageEngine` persistieren (bis `G5`/`G7`); `commit`/`rollback` synchron. Graph ohne `tokio`, auch nicht als dev-dependency (`test_doubles::block_on`, globaler Test-Subscriber `test_log`); Arch-Ausnahme `graph → tokio` entfernt. Felder `CsrGraph` crate-intern, `arc_slice` ohne Nutzer gelöscht, `visibility`/`cow` crate-intern: `pub fn` 57, Sperrklinke 60. Aus `default-members` entfernt; CI-Job `graph-feature-matrix` (Engine mit/ohne `graph`, `I-GRA-1` per `cargo tree`, Rot-Probe mit Engine+`graph`). Testkit-Konformanz synchron mit Mutant-Selbsttest | D-134 |
| 10.12.2026 | `000d50a86` | `G-1`: auf 15 Pflichtabschnitte gebracht; Befunde am HEAD nachgeprüft (§3.2); Kompaktierung unter `writer` vereinfacht; Lieferform Commit auf `main`; Partner in §14 | D-106 |
| 10.12.2026 | `2a8ed41d6` | `G0`: lokale `clippy.toml` gelöscht, `await-holding-invalid-types` im Root; `std` `HashMap`/`HashSet` → `ahash`; D-93: Lesefehler des Lösch-Markers wird bis PPR gemeldet (Test `ppr_meldet_speicherfehler_beim_loeschmarker`); Arch-Gate `clippy_konfig` mit Selbsttest und Rot-Probe | D-93 |
| 10.12.2026 | `HEAD` | `G1`: Engine, Fassade, CLI, MCP ohne Graph-Symbole bestätigt; Arch-Gate `graph_entfernung` mit Selbsttest und Rot-Probe; Befunde `GX-9`, `GX-10`; R1–R3 vom Auftraggeber freigegeben | D-134 |
| 10.12.2026 | `HEAD` | `G3`: Kodierer `CGE3`/`CGP3` (Golden-Fixtures, Proptests), Altformat → `UnsupportedStoreVersion`, defekte Datensätze/Schlüssel gezählt → `SegmentCorrupt` (kein eigenes `FormatIncompatible`, keine neue Fehlervariante); `DocId` immer 16 Byte; Attribute und Tx-Felder nicht kodiert (entfallen mit `G5`). `ArcSwap` durch Writer-`Mutex` + `published`-`RwLock` mit explizitem `publish()` ersetzt (`I-GRA-3`, Rot-Probe), Stresstest 1 000 Batches in `heavy`, 30 Läufe grün. Arch-Gate ohne `bincode`/`arc-swap`; `bincode` bleibt transitiv über `contextra-types` (offen, Typ-Crate). `pub fn` 104 → ≤ 100 durch Rückbau `set_storage`, `persist_*` crate-intern; Fuzz-Ziel repariert | D-134 |
| 10.12.2026 | `HEAD` | `G2`: `cascade`, `community`, `hyperedge`, `path_rag`, `percolation`, Feature `graph-connectivity-health`, `GraphMutationError`, ungelesene `communities` entfernt; Ports ohne `graph.rs`, `CommunityResolver`, `path_rag_at`; Typen ohne `PathRag`; 18 Testdateien, 1 Bench gelöscht, `binary_edge_regression` nur noch binär; `neighbors_with_weights` als inhärente Methode für die CSR-Proptests behalten. Gate „entfallene Module“ und Sperrklinke `pub fn` ≤ 100 (gemessen; Abweichung vom Planwert 80, Senkung auf 60 in `G4`). Teile davon landeten durch Fremd-Commit `a591b439b` vorzeitig auf `main`. | D-134 |
