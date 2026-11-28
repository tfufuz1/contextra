---
title: "Crates und Abhängigkeiten"
kind: spec
status: normativ
source: MSA v2.0 §3
---

### 3.1 Crate-Karte

„Obergrenze“ = erlaubte interne `[dependencies]` (auch optionale). `[dev-dependencies]`: Regel 1.

| Crate | Ring/Klasse | LOC | Zweck | Obergrenze (normal) | Unsafe |
| --- | --- | --- | --- | --- | --- |
| `types` | 0/B | 8,3k | Gemeinsame Typen, `ContextraError`, Erase-Zustände | – | verboten |
| `ports` | 0/B | 7,2k | Traits: `Clock`, `Rng`, `Vfs`, `ReadGate`, `ErasureLayer`, `ErasureKernel`, `LedgerSink` | types | verboten |
| `mvcc` | 0/B | 5,3k | Snapshot-Isolation, Sequenzlog, SSI, Pins | ports, types | verboten |
| `sys` | 0/A | 2,2k | OS-Zugriff (mmap, ACL) | – | **Insel** |
| `simd` | 0/A | 3,3k | Distanzkerne | types (optional) | **Insel** |
| `durable-fs` | 0/A | 1,9k | Durable-Write-Referenz, Scrub; **Blatt ohne Abhängige** (DEC-012) | – (Cap.: ports, sys, types) | verboten |
| `crypto` | 0/A | 6,5k | AES-256-GCM-SIV, HMAC, KDF, `ErasureRoot` | ports, types | verboten |
| `text` | 0/A | 9,8k | BM25/Invertierter Index, `TextErasure` | ports, types (optional) | verboten |
| `vector` | 0/A | 16,9k | HNSW, DiskANN/RaBitQ (experimentell), `HnswErasure` | mvcc, ports, simd, sys, types (alle optional, hinter `ports-compat`) | verboten |
| `graph` | 0/A | 22,4k | CSR-Graph, GraphRAG, `EdgeProvenance` | ports, types | verboten |
| `rank` | 0/A | 5,1k | RRF, Kalibrierung, konforme Vorhersage | ports, types | verboten |
| `store` | 1/B | 38,4k | LSM, WAL, Manifest, SSTable, Löschkernel | crypto, mvcc, ports, sys, types | verboten |
| `checkpoint` | 1/B | 5,0k | Blake3-Checkpoints, Restore | ports, types | verboten |
| `engine` | 3/C | 23,1k | Collections, Hybrid-Suche, Erase-Treiber und -Worker | checkpoint, graph, mvcc, ports, rank, store, text, types, vector | verboten |
| `db` | 3/C | 2,1k | Ring-3-Schicht über `engine` | engine, ports, types | verboten |
| `contextra` | 4/C | 2,1k | Fassade, Builder | db, ports, types | verboten |
| `mcp` | 4/C | 5,5k | MCP-Server `contextra-mcp-server`, Python-Launcher | contextra, crypto, ports, rank, types | verboten |
| `testkit` | Tooling/T | 8,0k | Mocks, `CrashVfs`, Referenzmodell, Konformanzsuite | ports, types | verboten |
| `bench` | Tooling/T | – | Benchmarks | db, ports, rank, store, text, types, vector | verboten |

Ring 2 ist leer und reserviert (DEC-030).

### 3.2 Regeln

1. `[dev-dependencies]` dürfen zusätzlich `testkit` und niedrigere Ringe enthalten, nie höhere.
2. `testkit` steht in keinem `[dependencies]` eines Produktions-Crates (INV-EMBED-1). CI-Job `release-feature-boundary` prüft, dass `test-hooks`, `fault-injection`, `memory-only-storage` des Stores nicht im Release-Baum liegen.
3. Eine neue interne Kante ändert gleichzeitig §3.1, `capabilities.toml` und Anhang A.
4. `contextra-index` in `[workspace.dependencies]` ist ein Alias auf `vector`; kein Code nutzt ihn. Entfernen in WP-ARC-04.
5. Gemeinsame Versionen nur über `[workspace.dependencies]`; `cargo deny check` (`deny.toml`) ist Pflicht.
6. Profile: `release` mit `panic = "unwind"`, `lto = "fat"`, `overflow-checks = true`; `release-abort` (`panic = "abort"`) nur für Binaries ohne FFI, nie für Bibliotheken. Der MCP-Server darf `release-abort` nutzen.
