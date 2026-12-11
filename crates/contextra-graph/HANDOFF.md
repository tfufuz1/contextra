# Übergabe `contextra-graph` (Stand nach `G5`, 2026-12-10)

Für die nächsten Implementierer. Normativ bleiben SPEC, Register (`D-134`, `D-150`) und `PLAN.md`; dieses Dokument fasst nur zusammen, was man vor dem ersten Schritt wissen muss.

## 1. Stand

| Schritt | Inhalt | Commit |
| --- | --- | --- |
| `G0`…`G2` | Lint-Lücke, Rückbau entfallener Module | siehe `PLAN.md` §15 |
| `G3` | Kodierer `CGE3`/`CGP3`, explizites `publish()` statt `ArcSwap` | `9eeb0e1f5` |
| `G4` | `GraphIndex` synchron und nur lesend, kein `tokio`, nicht in `default-members` | `856371b1a` |
| `G5` | Sichtbarkeit nur über `SourceScope` (`D-150`), `GraphBatch` statt Staging | `cd649d81c` |

`G6` erledigt bis auf die Einzel-`apply`-Kosten (`PLAN.md` §3 `GX-4`). Nächster Schritt: **`G7`** (Wiedereinstieg), braucht Eval und eine Rückfrage zum Plattenformat.

## 2. Modell in fünf Sätzen

1. `CsrGraph` ist ein reiner RAM-Index: CSR-Arrays plus Pending-Puffer in `GraphInner`, Leser sehen einen per `publish()` veröffentlichten `Arc<GraphInner>` (`I-GRA-3`).
2. Geschrieben wird nur über `GraphBatch` → `CsrGraph::apply`: erst `validate()` (Gewicht endlich und ≥ 0), dann alle Operationen unter dem Writer-Lock, dann genau ein `publish()`. Ein fehlerhafter Batch ändert nichts.
3. Entfernen (`remove_edge`, `remove_entity`) ist physisch (`GraphInner::retain_edges`); es gibt keine Tombstones und keine `TxId`-Fenster.
4. Sichtbarkeit beim Lesen: `traverse_at`, `multi_traverse_at`, `personalized_page_rank_at` nehmen `&dyn SourceScope`. Eine Kante ist sichtbar, wenn `scope.allows(edge.source_doc_id)`; optional zusätzlich das Business-Zeitfenster (`traverse_scoped(.., Some(t))`, halboffen).
5. Löschen nach `D-34`: `GraphErasure::purge` entfernt Kanten mit passender Herkunft physisch und bereinigt `doc_to_edges`.

## 3. Wichtige Stellen

| Datei | Inhalt |
| --- | --- |
| `src/csr/graph_index/mutations.rs` | `GraphBatch`, `GraphOp`, `apply`, Komfortmethoden, Batch-Tests |
| `src/csr/inner/compaction.rs` | `node_edges`, `retain_edges`, `compact`, `recompute_out_weight_sums` |
| `src/csr/visibility.rs` | `is_edge_visible` (Scope, dann Business-Zeit) |
| `src/csr/graph_index/traversal.rs` | eine BFS mit `EdgeFilter` |
| `src/ppr/snapshot.rs` | PPR über den Scope (`E-53` im Graph-Signal) |
| `src/csr/graph_persist.rs` | `apply_persisted`, `load_from_storage`; einzige Produktionsdatei mit `TxId` (bis `G7`) |
| `src/erasure.rs` | `GraphErasure`, `GraphScanner` |
| `tests/arch/tests/graph_entfernung.rs` | Gates `G1`…`G5`, u. a. `I-GRA-4`, `I-GRA-5`, Sperrklinke `pub fn` ≤ 60 |
| `crates/contextra-testkit/src/conformance/graph.rs` | Port-Konformanz inkl. Fall `source_scope` |

## 4. Fallstricke

- **Herkunft fehlt → unsichtbar.** Kanten ohne `source_doc_id` sind unter `AllowedSources` nie sichtbar, nur unter `AllSources`. Wer Kanten einspielt, muss die Herkunft setzen.
- **`Edge.tx_valid_from/to` wird ignoriert.** Die Felder existieren noch in `contextra-types`, haben im Graph aber keine Wirkung (`D-150`). Nicht wieder auswerten; Entfernen ist Sache von types `F1.3`.
- **`add_*` persistiert nicht.** Nur `apply_persisted(storage, tx, batch)` schreibt in die `StorageEngine`. Tests mit Wiederanlauf müssen diesen Weg nehmen.
- **Neue `TxId`-Nutzung** in `src` außerhalb von Tests, `graph_persist.rs` und `test_doubles.rs` macht `g5_graph_sichtbarkeit_ohne_txid` rot. Das ist gewollt.
- **Graph ist kein `default-member`.** Immer `cargo test -p contextra-graph --locked` aus dem Repo-Root; Engine mit `--features graph` prüfen.
- **Parallele Sessions:** Im Arbeitsbaum liegen fremde Änderungen (vector, store, `tests/arch/src/lib.rs`). Nur eigene Pfade committen, nur eigene Dateien mit `rustfmt --edition 2021` formatieren.

## 5. Offene Punkte

Vollständige Liste in `PLAN.md` §14.1; das Wichtigste:

1. Engine: `QueryScope.allowed` → `AllowedSources`, sobald `graph` einen Aufrufer hat (`G7`).
2. testkit-Double `in_memory_graph` trägt noch Tx-Staging; entfernen.
3. `storage`-Feld, `with_storage`, `apply_persisted`, `TxId` in `graph_persist.rs` entfallen mit dem `CommitApplier`-Wiedereinstieg (`G7`, Rückfrage Plattenformat).
4. `CsrGraph` gegen `run_graph_index_suite` laufen lassen (braucht testkit als Dev-Abhängigkeit oder einen Arch-Weg).
5. Engine-Tests mit `graph` bauen nicht wegen fremder Vector-Änderung (`query_builder_scope_acorn`).

## 6. Prüfbefehle

```sh
cargo test -p contextra-graph -p contextra-ports -p contextra-testkit --locked -q
cargo test -p contextra-arch-tests --locked --test graph_entfernung
cargo clippy -p contextra-graph -p contextra-ports -p contextra-testkit --all-targets --locked -- -D warnings
cargo clippy -p contextra-graph --lib --locked -- -F clippy::unwrap_used -F clippy::expect_used -F clippy::panic -F clippy::indexing_slicing -F clippy::todo -F clippy::unimplemented -F clippy::unreachable
cargo check -p contextra-engine --features graph --lib --locked
(cd crates/contextra-graph/fuzz && cargo check --locked)
```
