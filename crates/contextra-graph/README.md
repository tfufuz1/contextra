# contextra-graph

> Beschreibend (Rang 6). Verbindlich sind [`docs/SPEC.md`](../../docs/SPEC.md), [`docs/ENTSCHEIDUNGEN.md`](../../docs/ENTSCHEIDUNGEN.md) und [`capabilities.toml`](../../capabilities.toml). Offene Arbeit steht nur in [`BACKLOG.md`](../../BACKLOG.md).

CSR Graph-Engine, Path Graphing, Hyperkanten und GraphRAG Community Detection.

## Rolle & Zweck
`contextra-graph` ist der Graph-Baustein von Contextra. Er stellt speichereffiziente Graph-Datenstrukturen im Compressed Sparse Row (CSR) Format, Graph-Traversierung, Personalized PageRank (PPR), Hyperkanten und Community Detection für GraphRAG bereit.

Der Baustein kann für Graph-Algorithmen und semantische Relationen eingesetzt werden.

## Profil
- **Datenstrukturen & Typen:** Der Kern operiert auf Standardtypen sowie Typen wie `DocId`, `EntityId`, `TxId`, `Entity`, `Edge`, `HyperEdgeId`, `RoleBinding`.
- **Fehlerbehandlung:** Kanonischer Fehlertyp `GraphError` und Subtyp `GraphMutationError`.
- **Sicherheit & Unsafe-Freiheit:** `#![forbid(unsafe_code)]` in allen Produktionsmodulen, keine unkontrollierten Panics.
- **Determinismus:** Geordnete Ergebnisse mit totalem Tie-Break (Score absteigend, `EntityId` aufsteigend).
- **Autarkie:** Eigene `LICENSE-MIT` und `LICENSE-APACHE`.

## Features
- `default = []`
- `docid-128`: 128-Bit-`DocId` (weitergereicht an `contextra-types`).
- `graph-connectivity-health`: Perkolations- und Resilienzmetriken für Netze.
- `test-utils`: exportiert `test_doubles`; nicht für den Produktionspfad.
- `types-compat`, `ports-compat`: leere Kompatibilitäts-Aliase.

## Messen

`cargo bench -p contextra-graph` (Criterion; `csr_traversal_bench` ist reine Messung ohne Gate).

## Minimalbeispiel (Doctest)

```rust
use contextra_graph::csr::CsrGraph;
use contextra_graph::GraphBatch;
use contextra_ports::{AllSources, GraphIndex};
use contextra_types::{Edge, Entity, EntityId};

# fn main() -> contextra_types::Result<()> {
// 1. Graph instanziieren
let graph = CsrGraph::new();
let e1 = EntityId::new(100);
let e2 = EntityId::new(200);

// 2. Entitäten und Kanten atomar als ein Batch anwenden (genau ein publish)
let mut batch = GraphBatch::new();
batch
    .upsert_entity(Entity::new(e1, "Concept A", "Concept"))
    .upsert_entity(Entity::new(e2, "Concept B", "Concept"))
    .add_edge(Edge::new(e1, e2, "relates").with_weight(0.9));
graph.apply(batch)?;

// 3. Lesen über den synchronen Port (`I-GRA-4`); Sichtbarkeit über den Scope (D-150)
assert!(!graph.traverse_at(e1, 2, &AllSources)?.is_empty());
# Ok(())
# }
```
