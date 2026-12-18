# Backlog: `contextra-graph`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-graph --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-graph`).
- **Änderungen wirken auf:** `engine` (ab Release 1.1 über Feature `graph`, Default aus bis G3).
- **Neue Kennungen:** `B-450` bis `B-499`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-57b` | P1 | `contextra-graph` (CSR, Traversal, Benchmarks, Tests) auf `EntityId(NonZeroU64)` umstellen, sodass ID 0 zur Übersetzungszeit ausgeschlossen ist. Vertrag: Wurzel, `B-57`. | `B-57a` | `D-208` | Statisch geprüft |
| `B-450` | P3 | Vertikale Verschmelzung & EPAG (Release 1.1): `provenance_docs: BTreeSet<DocId>` auf `Entity` (`INV-GRAPH-DEL-1`), gewichtetes Forward-Push-PPR (`r(u) / max(out_weight_sum(u), ε_w) > ε` + Dangling-Nodes), `should_stop` alle `DEADLINE_CHECK_STRIDE = 64` Schritte sowie Portierung der Hyperkanten (`ba8a1832b:archiv/v0/crates/contextra-graph/src/hyperedge.rs`, max. 64 Teilnehmer, `GraphBatch::encode`, lokale Kaskade ≤ 1.000 synchron + persistente Queue `INV-GRAPH-LOCAL-1`). | `B-44d` | `D-200`, `D-202` | Soll |
| `B-451` | P3 | `PathRAG` (`ba8a1832b:archiv/v0/crates/contextra-graph/src/path_rag/`), Leiden-Communities (`community.rs`), `CONTRADICTS`-Register (`a8f95726a`) und Kantenverstärkung (`278ca40ca`, `[0, 1]`-Klemmen) per EPAG portieren und gegen `GraphErasure` (`c1`–`c7`) prüfen. | `B-450` | `D-200`, `D-202` | Soll |
| `B-44d` | P2 | Maps mit Zufallsseed auf `DetMap` / `BTreeMap` umstellen (Liste in `D-185`, Gate A-2 / Release 1.0). `csr/graph_read/pagerank.rs` gibt die Map an Aufrufer zurück: vorher auf Reihenfolgeabhängigkeit prüfen. | — | `D-185` | Soll |
| `B-53g` | P4 | `API.md` ist veraltet: neu schreiben oder entfernen. | — | `D-119` | Statisch geprüft |
| `B-452` | P2 | `csr/graph_persist.rs`, `erasure.rs` und `test_doubles.rs` von `StorageEngine` auf `KvRead` umstellen (Voraussetzung für `B-153` bei Format-9-Neubau). | `B-152` | `D-207` | Soll |

## Spezifikationen

### `B-450`: EPAG-Anbindung für Release 1.1 (`Feature graph`)

- **Ist-Stand (`Statisch geprüft`):** `CsrGraph`, `GraphBatch`, `GraphErasure` (`ErasureLayer` + `LayerScanner`), `ppr` existieren bereits (10.545 LOC).
- **Pflicht-Anpassungen an die 4 Nähte (`D-200`):**
  1. **Persistenz:** Ausschließlich über `GraphBatch::encode` → `GraphKvOp` (`CommitApplier`), niemals direkte Schreibzugriffe auf den Store.
  2. **Löschen (`INV-GRAPH-DEL-1`, `INV-GRAPH-LOCAL-1`):** `Entity` wird erst gelöscht, wenn `provenance_docs` leer ist oder explizit `erase_subject` gerufen wurde; bis 1.000 Hyperkanten synchron, Rest in persistenter Queue; `DeletionProof` erst bei leerer Queue für das Subjekt (`pending_graph_ops(subject) == 0`).
  3. **Gate:** `c1_idempotence` bis `c7_gate_respect` in `contextra-testkit` + `Δ nDCG@10 >= +0,02` auf Mehr-Entitäten-Fragen (G3).

### `B-44d`: Maps mit Zufallsseed auf `DetMap`/`BTreeMap` (Vertrag: Wurzel `B-44`)

- **Zweck.** `std::collections::HashMap` verwendet je Prozess einen zufälligen Seed. Jede Iteration darüber in Entscheidungslogik erzeugt eine andere Reihenfolge und damit ein anderes Ergebnis — in einem Produkt, das bitgleiche Rankings zusichert (`D-185`), ist das ein Korrektheitsfehler, keine Stilfrage.
- **Umsetzung.** Liste der betroffenen Stellen steht in `D-185`. Je Stelle entscheiden: `BTreeMap` (wenn die Reihenfolge fachlich sortiert sein soll) oder `DetMap` mit festem Seed (wenn nur Determinismus zählt und Einfügereihenfolge genügt). `DetMap`/`DetSet` sind in `contextra-types` bereits vorhanden (`B-44a`).
- **Abgrenzung.** Reine Zwischenpuffer ohne Einfluss auf Ergebnis oder Reihenfolge dürfen `HashMap` bleiben. Die Entscheidung je Stelle wird im Commit begründet, sonst ist später nicht unterscheidbar, was geprüft und was übersehen wurde.
- **Abnahme.** Gate A-2 (Release 1.0) grün; das Lint-Gate `B-44e` schlägt bei einer neuen `HashMap` in Entscheidungslogik an. Zusätzlich ein Test, der dieselbe Anfrage in zwei Prozessen ausführt und bytegleiche Rankings erwartet.

### `B-53g`: `API.md`

- Entfernen nach dem zentralen Vertrag `B-53` in der Wurzel-[`BACKLOG.md`](../../BACKLOG.md).
- **Hier zusätzlich zu beachten:** `EntityId(0)` wird in diesem Crate als Belegungsmarke benutzt (`src/csr/inner/mod.rs:45`, `src/csr/graph_index/mutations.rs:94-97`). Die Umstellung auf `NonZeroU64` (`B-57a` in `contextra-types`) beginnt **hier**, nicht dort — Einzelheiten in der Spezifikation zu `B-57a`.

## Wissen für Änderungen

- Kein Default-Feature vor bestandenem G3-Gate (`D-180`, `D-195`).
- `tests/arch/tests/graph_entfernung.rs` erzwingt die Trennung solange `graph` nicht freigegeben ist.
- Das README ist Teil des Rustdoc (`include_str!`), seine Beispiele werden als Doctests ausgeführt.
