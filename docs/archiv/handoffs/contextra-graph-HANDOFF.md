# Übergabe `contextra-graph`

**Stand:** 2026-12-11, 16:15 CET, nach `G6` (Commit `defde5250`, gepusht auf `main`).

Für die nächsten Implementierer. Normativ bleiben SPEC, Register (`D-45`, `D-134`, `D-150`) und `PLAN.md`. Dieses Dokument fasst zusammen, was man vor dem nächsten Schritt wissen muss. Die Historie steht in `PLAN.md` §15.

## 1. Stand

| Schritt | Inhalt | Commit |
| --- | --- | --- |
| `G0`…`G2` | Lint-Lücke, Rückbau entfallener Module (Hyperkanten, Community, PathRAG …) | siehe `PLAN.md` §15 |
| `G3` | Kodierer `CGE3`/`CGP3`, explizites `publish()` statt `ArcSwap` | `9eeb0e1f5` |
| `G4` | `GraphIndex` synchron und nur lesend, kein `tokio`, nicht in `default-members` | `856371b1a` |
| `G5` | Sichtbarkeit nur über `SourceScope` (`D-150`), `GraphBatch` statt Staging | `cd649d81c` |
| `G5a` | Totale Ordnung (`total_cmp` + `EntityId`), sättigendes Budget, `EntityId 0` reserviert | `3e2a14a2b` |
| `G5b` | Kantenidentität `(from, to, source)`, Schlüssel `__graph:edge:{from}:{to}:{source\|-}` (RG-1) | `d50f276dd` |
| `G5c` | `encode` und `apply` getrennt, `StorageEngine` nur noch beim Laden, Löschung erreicht die Platte | `7b7c019ad` |
| `G6a` | PPR über `ScopedView` ohne Graphkopie, kein `compact` im Lesepfad (`I-GRA-6`, `I-GRA-7`) | `b73be6f7a` |
| `G6` | `CowDocEdges`, `CowPendingEdges` über `CowVec`, Schwelle `max(rebuild_threshold, E/8)` | `defde5250` |

Tests: 107 Lib-Tests + 45 + 1 + 1, alle grün. Beide Clippy-Läufe und `fmt` sind sauber.

**Nächster Schritt: `G7`** (Wiedereinstieg, `PLAN.md` §10). Er ist **nicht autonom**: Vorher sind eine Rückfrage zum Plattenformat des Graph-Segments unter `store_format` und eine Eval Multi-Hop (≥ +0,02 nDCG@10) nötig.

## 2. Modell in sechs Sätzen

1. `CsrGraph` ist ein reiner RAM-Index aus CSR-Arrays plus Pending-Puffer in `GraphInner`. Leser holen über `inner_read()` den mit `publish()` veröffentlichten `Arc<GraphInner>` und nehmen nie den `writer`-Lock (`I-GRA-7`).
2. Geschrieben wird nur über `GraphBatch`. Ablauf beim Aufrufer: erst `encode(&graph)` (prüft und kodiert, ohne Seiteneffekt), dann den Commit, dann `apply`. `apply` prüft erneut, arbeitet auf einer COW-Arbeitskopie und ruft genau einmal `publish()` auf.
3. Die Kantenidentität ist `(from, to, source)`. Eine Kante mit gleicher Quelle ersetzt die alte, Kanten mit verschiedener Quelle bestehen parallel. `RemoveEdge` und `RemoveEntity` entfernen alle Identitäten physisch.
4. Sichtbarkeit beim Lesen läuft über `&dyn SourceScope` (`AllSources`, `AllowedSources`), wahlweise zusätzlich über das Business-Zeitfenster (halboffen).
5. PPR (`forward_push`, `dense`) liest über `ppr::ScopedView`. Die Sicht verkettet CSR und Pending und filtert nach Scope, gelöschten Zielen und Gewicht > 0. Vorberechnete Ausgangssummen gelten nur ohne Scope, ohne Löschungen und ohne Pending.
6. Löschen nach `D-34`: `GraphErasure::erase_ops` liefert die Plattenschlüssel. `purge` entfernt Kanten und Entitäten, die dadurch keine Kante mehr haben, auch im RAM.

## 3. Was `G6` geändert hat und warum

**Befund (gemessen, Release, gehaltener Leser):** Das Einfügen war superlinear.
- Mit Quelldokument kostete eine Kante 1 530 µs bei 60k Kanten und 5 244 µs bei 300k Kanten.
- Ursache 1: Bei jeder Kante wurde die ganze `doc_to_edges`-Map kopiert.
- Ursache 2: Alle 1 000 Kanten lief eine Vollkompaktierung mit O(E) (`AU-N06`).

**Umsetzung:**
- `src/csr/inner/cow.rs`:
  - `CowDocEdges` verteilt die Einträge auf 1 024 Shards (32 × 32), wie `CowIdMap`. Je Dokument liegt die Kantenmenge hinter einem eigenen `Arc<DocEdgeSet>`.
  - `CowPendingEdges` ist jetzt ein `CowVec<Option<Arc<Vec<EdgePayload>>>>`, dicht über dem Knotenindex. Eine Einfügung kopiert nur einen Block mit 64 Listenzeigern und die Liste des Startknotens.
  - Der gemeinsame Helfer `shard_mut` wird von `CowIdMap` und `CowDocEdges` genutzt.
- `src/csr/graph_index/mutations.rs` (`apply`): kompaktiert erst bei `pending ≥ max(rebuild_threshold, targets.len() / 8)`. Der Default in `src/csr/types.rs` ist 4 096.
- Strukturtests in `cow.rs` (`mod tests`): Nach einem Klon teilen fremde Listen bzw. Kantenmengen weiter denselben `Arc`.
- `benches/binary_edge_regression.rs`:
  - `binary_edge_insert` läuft jetzt mit Default-Schwelle und gehaltenem Leser.
  - Neue Variante `binary_edge_insert_batch1000`.
  - IDs beginnen bei 1, denn `EntityId 0` wird seit `G5a` abgewiesen und der alte Bench wäre am `unwrap` abgebrochen.

**Ergebnis (µs/Kante, Rechner unter Last 39 bei 8 Kernen, Werte schwanken):**

| Fall | 20k/60k | 100k/300k |
| --- | --- | --- |
| Ein `apply` je Kante, ohne Quelle | 13–21 | 19–26 |
| Ein `apply` je Kante, mit Quelle | 15–31 | 20–30 |
| 1 000 Kanten je `apply` | 3,3–5,5 | 7–8,5 |
| Ein `apply` für alle Kanten | ≈ 1,0–1,2 | 2,5–5,7 |

Die Kosten wachsen jetzt linear mit der Kantenzahl; die Vorgabe „höchstens ×5,5 von 60k auf 300k“ ist erfüllt. **`D-45` (≤ 1,5 µs) ist für Einzel-`apply` nicht erreicht** und als offener Rest von `GX-4` in `PLAN.md` §3 und §12 sowie in `docs/fehlerinventar.md` eingetragen.

## 4. Offene Punkte

1. **Einzel-`apply` (`GX-4`, Rest):** Jedes `apply` klont `GraphInner` (Wurzeln aller `CowVec`, O(N/4096)) und kopiert pro Änderung Pfade aus mittleren Blöcken und Blättern zu je 64 Einträgen, weil der veröffentlichte Snapshot sie teilt. Das kostet ≈ 3–7 KB Allokation je Kante. Mögliche Wege:
   - (a) Der `CommitApplier` liefert in `G7` ganze Commits als Batch. Das ist der natürliche Weg und laut Messung ausreichend.
   - (b) Felder bündeln, also weniger `CowVec`s, damit weniger Wurzeln geklont werden.
   - (c) Kleinere Blätter.

   Vor (b) oder (c) messen. Ohne Batching wird 1,5 µs mit Snapshot je `apply` kaum erreichbar sein.
2. **`G7`:** Anteil am `CommitApplier`, Abbildung `QueryScope.allowed` → `AllowedSources` in der Engine, Segment unter `store_format`. Rückfrage zum Plattenformat nötig.
3. testkit-Double `in_memory_graph` hat noch Tx-Staging; entfernen (`PLAN.md` §14).
4. `CsrGraph` gegen `run_graph_index_suite` laufen lassen (testkit als Dev-Abhängigkeit oder über einen Arch-Weg).
5. `Edge.tx_valid_from/to` haben im Graph keine Wirkung; entfernt werden sie in types `F1.3`.
6. Nicht ausgeführt: Fuzz, `cargo deny`, Engine mit `--features graph`, Bench `binary_edge_lookup` und `batch1000` bei ≥ 20k Knoten nach der Umstellung (die Ausgabe war abgeschnitten).

## 5. Fallstricke

- **Herkunft fehlt → unsichtbar** unter `AllowedSources`. Quelle `DocId(0)` und `EntityId(0)` werden abgewiesen.
- **`apply` persistiert nicht.** Ein Aufrufer muss `encode` → Commit → `apply` einhalten. Wer nur `apply` aufruft, verliert die Daten beim Neustart.
- **Kein `compact` im Lesepfad.** Neue Lesefunktionen müssen Pending mitlesen, über `ScopedView::for_each_edge` bzw. CSR + `pending_edges`, statt vorher zu kompaktieren. Der Test `ppr_does_not_take_writer_lock` wacht darüber.
- **Graph ist kein `default-member`.** Immer mit `-p contextra-graph` aus dem Repo-Root arbeiten.
- **Parallele Sitzungen** ändern andere Crates. Nur `crates/contextra-graph` und `docs/fehlerinventar.md` stagen, und zwar erst beim Commit. Kein `git rm`, weil gestagte Löschungen sonst in fremde Commits geraten (passiert mit `snapshot.rs` in `1fe045e42`).
- **Messen:** `perf` ist auf dem Rechner gesperrt (`perf_event_paranoid`). Hilfsweise ein temporäres Example mit zählendem `GlobalAlloc` und Varianten (Schwelle, Batchgröße, Leser gehalten). Die Maschinenlast vorher mit `uptime` prüfen.

## 6. Wichtige Stellen

| Datei | Inhalt |
| --- | --- |
| `src/csr/graph_index/mutations.rs` | `GraphBatch`, `validate`, `apply`, `Removals`, Kompaktierungsschwelle |
| `src/csr/graph_persist.rs` | Schlüssel, `GraphBatch::encode`, `load_from_storage` |
| `src/csr/inner/cow.rs` | `CowVec`, `CowIdMap`, `CowPendingEdges`, `CowDocEdges`, `shard_mut` |
| `src/csr/inner/compaction.rs` | `compact`, `rebuild_edges`, `rebuild_doc_to_edges` |
| `src/ppr/view.rs` | `ScopedView` (einzige Kantensicht für PPR) |
| `src/erasure.rs` | `GraphErasure` (`erase_ops`, `purge`), `GraphScanner` |
| `benches/binary_edge_regression.rs` | `D-45`-Messung |
| `tests/arch/tests/graph_entfernung.rs` | Gates `G1`…`G5`, Sperrklinke `pub fn` ≤ 60 |

## 7. Prüfbefehle

```sh
cargo test -p contextra-graph --locked -q
cargo clippy -p contextra-graph --all-targets --locked -- -D warnings
cargo clippy -p contextra-graph --lib --locked -- -F clippy::unwrap_used -F clippy::expect_used -F clippy::panic -F clippy::indexing_slicing -F clippy::todo -F clippy::unimplemented -F clippy::unreachable
cargo test -p contextra-arch-tests --locked --test graph_entfernung
cargo bench -p contextra-graph --locked --bench binary_edge_regression -- binary_edge_insert --noplot
```

## 8. Notizen für mich

- Pro Paket: Baseline → Test rot → Umsetzung → `fmt`/Clippy/Tests → PLAN §3/§12/§15 + Inventar + dieses Dokument → Commit mit `Co-Authored-By` → Push.
- Bei `G7` zuerst die Rückfrage stellen (Plattenformat ist geschützt), nicht vorab bauen.
- Wenn sich `GX-4` (Rest) lohnt: Erst die Allokationen je `apply` nach Feld zerlegen (zählender Allokator), dann entscheiden. Keine Behauptung ohne Messung vorher und nachher.
