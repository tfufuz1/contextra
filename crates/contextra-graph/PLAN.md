# Implementierungsspezifikation `contextra-graph`

Principal Rust Engineering · Stand 09.12.2026 · Basis: `main` (Shallow-Clone), SPEC MSA v5.0, Register Rev. 13 (`D-01`…`D-148`) · Status: Entwurf zur Freigabe

## 1. Zweck, Rang und Prüfgrenze

Diese Spezifikation übersetzt die normativen Vorgaben (SPEC §3.1, §6.9, §8.7, §11; `D-33`, `D-45`, `D-58`, `D-64`, `D-72`, `D-73`, `D-134`) in einen ausführbaren Umsetzungsplan für `contextra-graph`. Sie hat Rang 4 (wie `PLAN.md`) und ersetzt keine SPEC-Aussage. Wo sie von SPEC oder Register abweicht, ist das in §9 als **Rückfrage** markiert, weil diese Dateien geschützt sind (`CLAUDE.md`).

**Prüfgrenze.** Alle Befunde stammen aus dem Lesen von `docs/` und Quellcode am aktuellen `main`. Es lief kein `cargo build`, `clippy` oder Test (keine Toolchain in der Analyseumgebung). Jeder Befund ist deshalb im ersten Schritt seines Arbeitspakets am Code nachzuprüfen (CLAUDE.md, Ablauf Schritt 1).

## 2. Zielbild in einem Satz

Vor 1.0 wird `contextra-graph` auf **CSR + PPR + Erasure** geschrumpft, aus dem Release-Baum entfernt und hinter Feature `graph` (Default aus) entkoppelt; nach 1.0 kann er nur als **abgeleitete, `CommitSeq`-treue Sicht** über den Commit-Pfad (§6.9) und mit Eval-Gewinn ≥ +0,02 nDCG@10 auf dem Multi-Hop-Teilset zurückkehren (`D-134`).

Daraus folgen zwei Horizonte:

| Horizont | Inhalt | WPs | Gate |
| --- | --- | --- | --- |
| H1 – vor 1.0 | Rückbau, Lint-Lücke, Kodierer, Entkopplung, synchrone Traits | `G0`…`G4` | `cargo tree -p contextra-cli -e normal` ohne `contextra-graph`; Build mit/ohne `graph` |
| H2 – Wiedereinstieg | Sichtbarkeit über `CommitSeq`, Staging außerhalb des Snapshots, Leistung, Eval | `G5`…`G7` | `D-45`-Graph-Gate, `PA-40`-Profil, Eval-Gewinn |

## 3. Ist-Analyse (Befunde am Code)

Die Zählung aus `PLAN.md` §3 (16 342 Zeilen `src`, 177 `pub fn`) ist plausibel; `csr/` ist der größte Block. Zusätzlich zu den bekannten Befunden (`W-71`, `Spez. P-03`, `AU-N06`, `AU-N07`, `AU-F03`, `ST-34`) habe ich folgende Punkte gefunden. Neue Befunde tragen die vorläufige Kennung `GX-n` und sind in `docs/fehlerinventar.md` aufzunehmen.

| ID | Befund | Fundstelle | Wirkung | WP |
| --- | --- | --- | --- | --- |
| `GX-1` | Das crate-eigene `clippy.toml` ersetzt das Workspace-`clippy.toml` vollständig (Clippy liest nur die nächstgelegene Datei, es gibt kein Zusammenführen). Dadurch greifen `disallowed-types` (`std::collections::HashMap`/`HashSet`) und `disallowed-methods` in diesem Crate nicht. | `crates/contextra-graph/clippy.toml`; Produktionscode nutzt `std::collections::{HashMap, HashSet}` u. a. in `csr/inner/mod.rs:12`, `csr/graph_write/tombstone.rs:8`, `ppr/dense.rs:10`, `ppr/types.rs:6` | Regel „kein `std` `HashMap`“ (SPEC §4) unbemerkt verletzt; Gate grün trotz Verstoß | `G0` |
| `GX-2` | Snapshot-Abfragen wandeln die Store-Sequenz direkt in eine Transaktions-ID: `TxId::new(seq_no)`. SPEC §6.9 verbietet genau das (`TxId` ist nicht in `CommitSeq` umwandelbar; jede Sichtbarkeitsprüfung im Graph nimmt `CommitSeq`). | `csr/graph_index/mod.rs:129,171`; Aufrufer `engine/…/hybrid/query.rs:482-492` | Sichtbarkeit hängt an einer zufälligen Übereinstimmung zweier Zähler; falsche Treffer bei `as_of`-Suche möglich | `G5` |
| `GX-3` | Unbestätigte Schreibvorgänge (`staged_entities`, `staged_edges`, `staged_removals`) liegen im veröffentlichten Leser-Snapshot `GraphInner`. `R-03`/`DEC-03` verlangen Trennung. | `csr/inner/mod.rs:44-46` | Leser tragen Staging-Kosten; Korrektheit hängt an Filterdisziplin jeder Lesemethode | `G5` |
| `GX-4` | Jede schreibende Methode veröffentlicht beim `Drop` des Schreib-Guards eine volle Kopie `(*guard).clone()`; Felder wie `doc_to_edges` und `tombstoned_edges` sind `Arc<HashMap/HashSet>` und werden über `Arc::make_mut` bei gehaltenem Snapshot komplett kopiert. | `csr/inner/mod.rs:216-224`, `csr/graph_write/edge_mutation.rs:36-40` | Wahrscheinliche Mitursache des superlinearen Kanten-Inserts (`Spez. P-03`, `PA-40`) | `G6` |
| `GX-5` | `F1.7` (Modulrückbau) hat in `crates/contextra-engine/PLAN.md` kein Gegenstück, obwohl die Engine die zu löschenden Module produktiv nutzt: `cascade` (`crud/links.rs:105`, Supersede-Pfad!), `hyperedge` (`relate.rs`, `background_workers/hyperedge_worker.rs`, `transaction/db_transaction.rs`), `community`/`percolation` (`maintenance.rs`). Außerdem nennt `contextra-types` die Variante `GraphTraversalStrategy::PathRag`, und `contextra-ports` exportiert `GraphCollectionMutation`, `RoleId`, `HyperEdgeId`, `CommunityResolver`, `path_rag_at`. | siehe Spalte | Graph-`PLAN.md` Schritt 1 („Workspace baut“) ist allein nicht erfüllbar | `G1`, `G2` |
| `GX-6` | Reihenfolgekonflikt: SPEC §11 setzt `F1.5` (Nr. 19, Gate `cargo deny` mit `ignore = []`) vor `F1.7` (Nr. 21). `bincode` steckt aber auch in `hyperedge.rs`, das erst `F1.7` löscht. R-7 erlaubt `bincode` „in `graph` hinter Feature / in `F3.7` ersetzt“, `cargo deny` prüft jedoch alle Workspace-Member. | SPEC §4 R-7, §11; `hyperedge.rs:188-204` | Entweder Wegwerf-Kodierer für `hyperedge` oder rotes `F1.5`-Gate | `G2`/`G3`, Rückfrage R1 |
| `GX-7` | `D-64` führt „n-äre Relationen, typisierte Links“ als „Feature `graph`“; `D-134` entfernt `hyperedge`. `D-134` ist jünger und gilt, der Katalog ist aber nicht als ersetzt markiert. Ebenso wird das `D-45`-Gate `hyperedge_2ary_insert ≤ 5 µs` (SPEC §10.2) gegenstandslos. | `02-d27-d65.md:265`, SPEC §10.2 | Widerspruch im Register, totes Gate | Rückfrage R2 |
| `GX-8` | `#![deny(dead_code)]` in `lib.rs` bei 177 `pub fn`: tote öffentliche Funktionen fallen nicht auf (`dead_code` sieht `pub` nicht). | `lib.rs:1` | Öffentliche Oberfläche wächst ungeprüft | `G2` (Gate ≤ 60 `pub fn`) |

**Bestätigte Altbefunde:** `AU-N06` (Default `rebuild_threshold: 1000`, synchrone Vollkompaktierung im Aufruferpfad, `csr/types.rs:73`), `AU-N07` (1 024 COW-Shards, `cow.rs:195-203`), `arc-swap` (`graph_write/mod.rs:11`, `inner/mod.rs:11`), `bincode` (`graph_persist.rs`, `hyperedge.rs`) und die Pflichtkante `engine → graph` (`engine/Cargo.toml:25`, in `default-members`, Root-`Cargo.toml:41`).

## 4. Soll-Architektur

### 4.1 Modulschnitt nach H1

| Modul | Inhalt | Bleibt, weil |
| --- | --- | --- |
| `csr/` | `CsrBase` (Offsets, Ziele, Gewichte), `GraphDelta`, `GraphWriterState`, Traversierung, Kompaktierung | Kern von `D-58`/`R-03` |
| `ppr/` | Forward-Push, Dense, Kostenmodell, `PprContext` | einziges verbleibendes Signalverfahren (`D-64`) |
| `codec.rs` (neu) | versionierter LE-Kodierer `CGE3`/`CGP3` | ersetzt `bincode` (`D-33`, `D-126`) |
| `erasure.rs` | `GraphErasure`, `GraphScanner` | Löschkern `D-34` |
| `error.rs`, `lib.rs` | `GraphError` | – |

Entfällt: `community/`, `percolation`, `path_rag/`, `hyperedge.rs`, `cascade.rs`, `arc_slice.rs` (sofern nach Rückbau ohne Nutzer), Feature `graph-connectivity-health`, Communities-Persistenz (`__graph:community:`), `test_doubles` für entfernte Traits.

### 4.2 Nebenläufigkeitsmodell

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
2. **Schreiber** nehmen `writer`, bauen ein neues `GraphDelta` (Copy-on-Write nur der berührten Adjazenzlisten) und tauschen unter `published.write()` den Arc. Lock-Reihenfolge strikt `writer` → `published`; `published` wird nie gehalten, während `writer` angefordert wird.
3. Beide Locks sind **Blatt-Locks**: Während sie gehalten werden, ruft der Graph keinen Store, keinen Port und keinen Callback auf. Damit braucht der Graph keinen Rang in der Store-Ordnung R-5.
4. **Kompaktierung** (`base + delta → neue base`) läuft außerhalb beider Locks auf einer Kopie; veröffentlicht wird nur, wenn `delta` zwischendurch nicht gewachsen ist, sonst wird das Restdelta neu aufgesetzt (kein Verlust, kein Wiederholen ohne Grenze: höchstens ein Nachlauf je Kompaktierung).
5. Schwelle `max(4_096, base_edges / 8)` statt fester 1 000 (`D-35`/`R-03`, behebt `AU-N06`); Kompaktierung nie im Aufruferpfad eines Inserts, sondern auf Anforderung des Besitzers (Engine-Wartungstakt).

`arc-swap` entfällt damit ersatzlos (`D-134`). Loom ist für diesen Crate nicht nötig: Es gibt keine Atomics mit eigener Ordnungslogik, nur `parking_lot`-Locks.

### 4.3 Traits (`D-72`)

`GraphIndex` wird **synchron** und frei von I/O. Ich trenne Lesen, Anwenden und Persistieren, weil der heutige Trait alle drei mischt und deshalb `async` sein muss:

| Teil | Ort | Form |
| --- | --- | --- |
| Lesen: `traverse_at`, `multi_traverse_at`, `personalized_page_rank_at`, `stats` | `contextra-ports::GraphIndex` | `fn … -> Result<Vec<(EntityId, f32)>>`, nimmt ab `G5` `CommitSeq` statt `u64` |
| Anwenden: Entität/Kante hinzufügen, Kanten eines Dokuments zurückziehen | inhärente Methoden von `CsrGraph` (später `CommitApplier`-Anteil der Engine) | synchron, nur RAM |
| Persistieren/Laden | freie Funktionen `codec::encode_*`/`decode_*` + Engine-Randcode | `async` nur in der Engine (I/O-Rand) |

Entfällt aus dem Port: `commit`, `rollback`, `rollback_to_tx`, `last_tx_id`, `traverse_at_time`, `traverse_at_bitemporal`, `path_rag_at`, `add_bidirectional`, `GraphCollectionMutation`, `CommunityResolver`. Begründung: Commit und Rollback gehören dem Store (§6.9: keine Kompensation, kein Index-eigenes Versionsprotokoll); bitemporale Graph-Traversierung ist verworfen (`D-124` Z4).

### 4.4 Sichtbarkeit (Ziel für H2, `G5`)

Entscheidung: **Der Graph führt keine eigenen Tombstones und keine `TxId`-Fenster.** Jede Kante trägt die Herkunft `source: DocId` (heute schon `source_doc_ids`). Eine Kante ist bei einer Anfrage sichtbar, wenn ihr Quelldokument in `QueryScope.allowed` liegt (`D-71`, `D-140`). Damit gelten Sichtbarkeit, Ersetzung (`E-53`), Zugriffsfilter (`D-54`) und Mandantengrenze automatisch so wie für Vektor und Text, ohne zweite Wahrheit.

Folgen: `tx_valid_froms/tos`, `tombstoned_edges`, `visibility.rs` und die `AGT-GRAPH-001`-Heuristik entfallen; eine zurückgezogene Kante bleibt bis zur nächsten Kompaktierung physisch, ist aber unsichtbar. Physisch entfernt wird über `GraphErasure` (Löschkern `D-34`). Diese Entscheidung braucht einen Registereintrag (Rückfrage R3).

### 4.5 Persistenz und Format

In 1.0 ist das Feature aus, also wird nichts geschrieben (PLAN §6). Für die Zeit bis zum Wiedereinstieg gilt der Kodierer aus `G3`:

| Rahmen | Inhalt | Kodierung |
| --- | --- | --- |
| `CGE3` | Entität | Magic 4 B · Version 1 B · `EntityId` u64 LE · Name, Typ als u32-Länge + UTF-8 |
| `CGP3` | Kantenpayload | Magic · Version · Gewicht f32 LE (endlich, ≥ 0 geprüft beim Lesen) · `DocId` · Business-Fenster als `Option<i64>` (Tag-Byte) |

Unbekannte Version oder Altformat (bincode V1/V2, rohes `f32`) ergibt `ContextraError::FormatIncompatible` und den einmaligen Neuaufbau aus den Dokumenten (`D-33`, 0.1.0-Format-Cut, keine Migration). Kein stilles Überspringen: defekte Datensätze werden gezählt und als Fehler gemeldet (§6.9 „Start“). Nach dem Wiedereinstieg zieht der Graph in ein eigenes Segment unter `store_format` mit Versionsbyte (PLAN §6); das ist ein Plattenformat und braucht dann eine Rückfrage.

### 4.6 Fehlerverhalten

| Fall | Verhalten |
| --- | --- |
| ungültiges Gewicht (NaN, ∞, < 0) | `InvalidInput` an der Einfügegrenze, nichts geändert |
| Anker unbekannt | leeres Ergebnis, kein Fehler |
| Budget überschritten (`MAX_VISITED_NODES`, Speicher) | `ResourceExhausted`; Engine degradiert das Signal (`BestEffortDegrade`, Register Teil 8) |
| defekter persistierter Datensatz | typisierter Fehler mit Zähler, nie Auslassen |
| Feature `graph` aus | kein Typ, kein Staging, kein Laden, 0 Graph-Keys nach Ingest (`D-73`) |

### 4.7 Invarianten

| ID | Invariante | Beleg |
| --- | --- | --- |
| `I-GRA-1` | Release-`contextra-cli` enthält `contextra-graph` nicht | `cargo tree -e normal` (Gate `G4`) |
| `I-GRA-2` | PPR deterministisch bei gleicher Eingabe; Ordnung total: Score absteigend, `EntityId` aufsteigend | Golden- und Property-Test |
| `I-GRA-3` (neu) | Der veröffentlichte Snapshot enthält nur angewandte Änderungen | Property-Test: Leser sieht nie halbe Batches |
| `I-GRA-4` (neu) | Keine Methode von `GraphIndex` führt I/O aus oder ist `async` | Arch-Gate „kein `tokio`/`BoxFuture` in `graph_index.rs`“ |
| `I-GRA-5` (neu, H2) | Keine Sichtbarkeitsentscheidung nutzt `TxId` | `rg 'TxId' crates/contextra-graph/src` leer außer Tests |
| `I-GRA-6` (neu) | Abfragekosten ohne Allokation proportional zur Graphgröße (Zero-Copy-PPR, `R-03a`) | zählender Allocator (`ppr_alloc`) |
| `I-GRA-7` (neu) | Locks des Graphen sind Blatt-Locks | Code-Review-Checkliste + `await_holding_lock` |

### 4.8 Öffentliche API (Ziel ≤ 60 `pub fn`)

`CsrGraph::{new, with_config, add_entity, add_edge, retire_doc_edges, compact, snapshot, memory_estimate}`, `impl GraphIndex for CsrGraph`, `CsrGraphConfig`, `PprContext`, `codec::{encode_entity, decode_entity, encode_edge, decode_edge}`, `GraphErasure`, `GraphScanner`, `GraphError`. Alle heutigen `pub`-Felder von `CsrGraph` werden privat (`DEC-13`).

## 5. Arbeitspakete

Jedes Paket ist ein PR (oder eine kurze Folge), Test zuerst, Größe nach PLAN-Regel (S ≤ 200, M ≤ 600, L ≤ 1 500 geänderte Zeilen). Die SPEC-Kennung steht in Klammern.

### G0 – Lint-Lücke schließen (`F1.1`, S)

- **Ziel:** Workspace-Regeln gelten auch in `contextra-graph`.
- **Test zuerst:** Lint-Lauf `cargo clippy -p contextra-graph --lib --locked -- -D clippy::disallowed_types` mit zusammengeführter Konfiguration ist rot (Fundstellen aus `GX-1`).
- **Umsetzung:** Inhalt des Workspace-`clippy.toml` in `crates/contextra-graph/clippy.toml` übernehmen (oder lokale Datei löschen und `await-holding-invalid-types` in die Workspace-Datei heben; bevorzugt, weil eine Quelle). Fundstellen auf `ahash`/`BTreeMap` umstellen. Gleiche Prüfung für alle anderen crate-eigenen `clippy.toml` im Workspace als Befund anlegen.
- **Fertig:** beide Clippy-Läufe grün; `tests/arch` prüft, dass kein Crate ein `clippy.toml` ohne die P28-Liste hat (Rot-Probe nach R-12).

### G1 – Engine von entfallenden Graph-Modulen lösen (`F1.7`, Engine-Gegenstück, L)

- **Ziel:** Die Engine nutzt nur noch CSR, PPR und Erasure.
- **Test zuerst:** `tests/arch`-Entfernungsliste um die Symbole `cascade_invalidate_*`, `HyperEdge`, `detect_communities`, `compute_percolation_health` in `crates/contextra-engine/src` erweitert (rot).
- **Umsetzung:** (a) Supersede-Pfad in `crud/links.rs` ohne `cascade` – Ersetzungen sind Dokument-Metadaten (`W-114`, SPEC §8.7); vorher Charakterisierungstest für `E-53`-Regeln 1–4. (b) `relate_n_ary`, `hyperedge_worker`, Hyperkanten-Staging in `db_transaction` entfernen; `ST-34` damit erledigt. (c) `maintenance.rs`: Community- und Perkolationspfad samt Feature `graph-connectivity-health` entfernen (überschneidet sich mit Engine-Schritt 8, `F1.8` – dort zusammenlegen). (d) `GraphTraversalStrategy::PathRag` aus `contextra-types` entfernen.
- **Fertig:** Engine baut, Supersede-Tests unverändert grün, Zeilenzahl sinkt.
- **Abhängigkeit:** Partnerschritt in `crates/contextra-engine/PLAN.md` §10 und §14 neu anlegen (fehlt heute, `GX-5`).

### G2 – Modulrückbau im Graph (`F1.7`, L)

- **Test zuerst:** `tests/arch`-Entfernungsliste für `community/`, `percolation.rs`, `path_rag/`, `hyperedge.rs`, `cascade.rs` und Feature `graph-connectivity-health` (rot).
- **Umsetzung:** Module, zugehörige Tests, Benches (`hyperedge_insert_scaling`), Fuzz-Anteile und Ports-Typen (`GraphCollectionMutation`, `RoleId`, `HyperEdgeId`, `CommunityResolver`, `path_rag_at`) löschen. Felder `hyperedges`, `doc_to_hyperedges`, `hyperedge_index`, `child_to_parents`, `communities*` und `cascade_queue` aus `GraphInner`/`CsrGraph` entfernen. `mutants-guarantees.toml` bereinigen (`Audit F-29`). `capabilities.toml`-Beschreibung nach Register Teil 9 (`W-42`).
- **Gate:** Workspace baut mit und ohne `graph`; `rg -c 'pub fn' crates/contextra-graph/src` ≤ 80 (Zwischenziel; Endziel 60 nach `G4`).

### G3 – Eigener Kodierer und `arc-swap` ersetzen (`F1.5`, M)

- **Test zuerst:** `cargo tree -p contextra-graph -e normal` enthält weder `bincode` noch `arc-swap` (rot); Golden-Fixtures für `CGE3`/`CGP3` (rot: Modul fehlt); Test „Altformat ⇒ `FormatIncompatible`“.
- **Umsetzung:** `codec.rs` nach §4.5; `graph_persist.rs` darauf umstellen; Fuzz-Target `fuzz_graph_persist` auf den neuen Dekodierer richten. `ArcSwap` durch das Modell aus §4.2 ersetzen (Schreib-Guard veröffentlicht nicht mehr implizit beim `Drop`, sondern explizit mit `publish()`).
- **Gate:** Roundtrip-Proptest; Fuzz baut; `cargo deny check` ohne Graph-Ausnahme.
- **Reihenfolge:** erst nach `G2` (sonst Kodierer für `hyperedge`, das gelöscht wird); siehe Rückfrage R1.

### G4 – Optional, aus `default-members`, synchrone Traits (`V5`, M + Engine S)

- **Test zuerst:** `cargo tree -p contextra-cli -e normal | grep contextra-graph` leer (rot: Pflichtkante); Engine-Test „ohne Feature 0 Graph-Keys nach Ingest“ (`D-73`).
- **Umsetzung:** `contextra-graph` aus Root-`default-members`; in `engine`, `contextra`, `cli` `optional = true` hinter Feature `graph`; `Collection.graph_index` als `Option`-freies `#[cfg(feature = "graph")]`-Feld, Suche ohne Feature ohne Graph-Signal. `GraphIndex` synchron nach §4.3, Aufrufer in `hybrid/query.rs` und `hybrid/mod.rs` über `rayon::join` (`D-127`). `pub`-Felder privat. Arch-Ausnahme `graph → tokio` und `deny.toml`-Übergang `E29` für `graph` entfernen.
- **Gate:** CI-Matrix baut und testet `engine` mit und ohne `graph`; `I-GRA-1`, `I-GRA-4`; `pub fn` ≤ 60.

### G5 – Sichtbarkeit über `CommitSeq`, Staging aus dem Snapshot (`F3.7`, L)

- **Test zuerst:** (a) Engine-Test: Suche `as_of` vor dem Commit eines Dokuments findet dessen Kanten nicht, auch wenn `TxId`- und Sequenzwerte zufällig übereinstimmen (rot wegen `GX-2`). (b) Property-Test `I-GRA-3` mit nebenläufigem Leser (rot wegen `GX-3`).
- **Umsetzung:** Signaturen auf `CommitSeq`; Sichtbarkeit nach §4.4 über `QueryScope.allowed`; `GraphWriterState` getrennt vom `GraphSnapshot`; `visibility.rs`, `tx_valid_*`, `tombstoned_edges`, `last_tx_id` entfernen.
- **Gate:** `I-GRA-5`; Supersede-Regeln aus `E-53` auch im Graph-Signal (Property-Test).
- **Voraussetzung:** Rückfrage R3; Engine hat `QueryScope` (`V1`) und `submit_commit` (`V3E`).

### G6 – Leistung und Messung (`F3.7`, `PA-40`, M)

- **Test zuerst:** Bench `binary_edge_insert` 20k/60k mit Default-Konfiguration und gehaltenem Leser-Snapshot (heute mit 10⁷-Schwelle gemessen, `AU-N06`); `csr_traversal_bench` auf `iter_batched` (`AU-F03`).
- **Umsetzung:** Profil (Ursache `GX-4` bestätigen oder verwerfen), COW nur je berührter Adjazenzliste, Schwelle `max(4_096, base_edges / 8)`, Kompaktierung aus dem Insert-Pfad. `AU-N07`: Shard-Größe nur nach Messung ändern.
- **Gate (R1, ext4):** `binary_edge_insert` ≤ 1,5 µs/Kante amortisiert (`D-45`); Skalierung 60k → 300k höchstens ×5,5 statt ×12,9 (linear plus Logarithmus); `ppr_alloc` ohne größenproportionale Allokation.

### G7 – Wiedereinstieg nach 1.0 (Eval, Format, Applier)

- **Inhalt:** Graph-Anteil im `CommitApplier` der Engine (Kanten aus Dokument-Links), eigenes Segment unter `store_format`, Start ohne Neuaufbau (§6.9 „Start“), Anker-Abbildung Text → Entität ohne String-Konvention (`EntityId::from_key`, `hybrid/mod.rs:204`).
- **Gate:** Hybrid mit Graph ≥ Hybrid ohne Graph + 0,02 nDCG@10 auf dem Multi-Hop-Teilset (`D-134`, Eval-Methodik `D-121`), `G6`-Gates grün. Erst dann Registereintrag „Graph als Default“.

## 6. Reihenfolge und Abhängigkeiten

| Reihenfolge | WP | Hängt ab von | SPEC-Platz |
| --- | --- | --- | --- |
| 1 | `G0` | – | Nr. 7 `F1.1` |
| 2 | `G1` | `G0` | Nr. 21 `F1.7` (vorgezogen, R1) |
| 3 | `G2` | `G1` | Nr. 21 `F1.7` (vorgezogen, R1) |
| 4 | `G3` | `G2` | Nr. 19 `F1.5` |
| 5 | `G4` | `G2`, Engine `V1` | Nr. 25 `V5` |
| 6 | `G5` | `G4`, `V3E`, `V1`, R3 | Nr. 25 `F3.7` |
| 7 | `G6` | `G5` | Nr. 25 `F3.7` |
| 8 | `G7` | `G6`, `F2.5` (Eval) | nach 1.0 |

H1 (`G0`…`G4`) ist der Pflichtteil vor 1.0. `G5` und `G6` dürfen vor 1.0 laufen, sind aber nicht freigaberelevant, weil das Feature aus bleibt.

## 7. Teststrategie

- **Behalten:** CSR- und PPR-Tests, `ppr_reference_validation` (Karate-Club), `ppr_strategy_equivalence`, `ppr_snapshot_isolation`, `ppr_alloc`, `proptest_csr_invariants`, `delta_equivalence`, Erasure-Tests.
- **Löschen mit den Modulen:** alle `hyperedge_*`, `leanrag_*`, `community_*`, `path_rag_*`, `leiden_*`, `star_expansion_*`, `supersession_characterization_tests` (vorher Inhalt nach Engine übertragen, `G1`).
- **Neu:** Golden-Fixtures Kodierer, Altformat-Ablehnung, `I-GRA-3` nebenläufig (mehrfach laufen lassen), Build-Matrix mit/ohne `graph`, Ordnungs-Property für `I-GRA-2`.
- **Kein Loom** nötig (§4.2); stattdessen Stresstest Schreiber + Leser + Kompaktierung mit Zählern, 1 000 Wiederholungen unter `nextest`-Gruppe `heavy`.

## 8. Risiken

| Risiko | Wirkung | Gegenmaßnahme |
| --- | --- | --- |
| Supersede-Verhalten bricht beim Entfernen von `cascade` | sichtbar falsche Suchtreffer (P0) | Charakterisierungstest vor `G1`, Regeln `E-53` 1–4 |
| Rückbau entfernt später nötigen Code | Mehraufwand nach 1.0 | Git-Historie; Rückkehr nur über `G7`-Gate (`D-134`) |
| Sichtbarkeit über `QueryScope` ist teurer als `TxId`-Vergleich | PPR-Latenz | Bitmap-Abfrage je Kante ist O(1); Messung in `G6` |
| Kodierer-Fehler | Datenverlust beim Laden | Fuzz, Golden, fail-closed mit `FormatIncompatible` und Neuaufbau |

## 9. Rückfragen (geschützte Dateien, Produkt)

- **R1 Reihenfolge.** Graph-Teil von `F1.7` (`G1`, `G2`) vor `F1.5` ziehen, damit kein Wegwerf-Kodierer für `hyperedge` entsteht (`GX-6`). Betrifft SPEC §11 und R-7.
- **R2 Register.** `D-64`-Zeile „n-äre Relationen“ und `D-45`-Gate `hyperedge_2ary_insert` als „ersetzt durch `D-134`“ markieren; SPEC §10.2-Zeile streichen (`GX-7`).
- **R3 Neue Entscheidung.** Graph-Sichtbarkeit nur über `QueryScope.allowed` und Kanten-Herkunft, keine eigenen Tombstones (§4.4). Vorschlag als neuer Eintrag `D-149`.
- **R4 Inventar.** `GX-1`…`GX-8` in `docs/fehlerinventar.md` aufnehmen.

## 10. Nicht geprüft

Kein Build, kein Testlauf, keine Messung. Zeilennummern stammen aus dem Klon vom 09.12.2026 und können abweichen. Die Hypothese `GX-4` als Ursache von `Spez. P-03` ist unbelegt, bis das Profil aus `G6` vorliegt.
