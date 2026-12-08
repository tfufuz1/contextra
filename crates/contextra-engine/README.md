# contextra-engine

> **Rev. 13:** Disposition: umbauen (`D-140`). Umsetzungsschritte in [`PLAN.md`](PLAN.md); bei Widerspruch gilt der Plan (Rang 4) vor dieser Datei (Rang 6).

Transaktions-, Index- und Ausführungsorchestrator (Klasse C, Ring 3).

## Rolle & Zweck
`contextra-engine` verbindet unabhängige Speicher- und Index-Bausteine (LSM-Store, HNSW-Vektorindex, BM25-Volltext, CSR-Graph) zu einer konsistenten Transaktions- und RAG-Ausführungsumgebung.

```
                           +------------------------+
                           |    contextra-engine    |
                           +-----------+------------+
                                       |
                   +-------------------+-------------------+
                   |                   |                   |
                   v                   v                   v
           +---------------+   +---------------+   +---------------+
           | StorageEngine |   |  VectorIndex  |   |   TextIndex   |
           | (contextra-   |   | (contextra-   |   | (contextra-   |
           |    store)     |   |    vector)    |   |    text)      |
           +---------------+   +---------------+   +---------------+
                                       |
                                       v
                               +---------------+
                               |  GraphIndex   |
                               | (contextra-   |
                               |    graph)     |
                               +---------------+
```

## Baukasten-Einordnung & Status
- **Klasse:** Klasse C (Integrations- und Kompositionsschicht)
- **Ring:** Ring 3 (Ausführungsorchestrator)
- **Sicherheits-Invariante:** `#![forbid(unsafe_code)]`
- **Zero-Panic-Doktrin:** Die Deny-Lints (`unwrap`, `expect`, `panic`, Indexierung/Slicing) sind im Produktivcode grün (`cargo clippy -p contextra-engine --no-deps`). Weitere Clippy-Warnungen sind offen (ENG-SPEC §3, WP-01).

## Architektur-Eigenschaften
- **Löschkette:** Die Engine hostet den Erase-Treiber (`src/erasure/`: Planen, Gaten, Layer-Reihenfolge, Verifikation, Beobachter). Löschkernel, Journal und Ledger liegen in `contextra-store`. Die Layer-Registrierung beim Öffnen ist noch offen (ENG-F-08).
- **Transaktions-Isolation:** Mehrindex-Commit (LSM, Text, Graph, Vektor) mit Intent-Logging und Kompensation. Das Protokoll hat bekannte Lücken bei Crash-Recovery, Kompensation nach durablem Commit und Abbruchsicherheit (ENG-F-01…F-05). Das Soll-Protokoll steht in der Spezifikation ENG-SPEC v1.0, §6 und §7.
- **Deterministische Worker:** Hintergrund-Worker stellen synchrone `step()`-Primitiven bereit und nutzen injizierte Clocks.
- **Adapter-Brücken:** Unter `src/adapters/` liegen Brücken zu Port-Traits (`Bm25Scorer`, `OllamaBridge`, `privacy`).

## Minimalbeispiel
```rust,no_run
use contextra_engine::{Contextra, ContextraConfig};
use tempfile::tempdir;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    let dir = tempdir()?;
    let config = ContextraConfig::default();
    let engine = Contextra::open_with_config(dir.path(), config).await?;
    let col = engine.collection("knowledge").await?;
    col.insert("doc1", &[0.1; 768], None).await?;
    Ok(())
}
```
