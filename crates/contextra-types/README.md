# contextra-types

> Beschreibend (Rang 6). Verbindlich sind [`docs/SPEC.md`](../../docs/SPEC.md), [`docs/ENTSCHEIDUNGEN.md`](../../docs/ENTSCHEIDUNGEN.md) und [`capabilities.toml`](../../capabilities.toml). Offene Arbeit steht nur in [`BACKLOG.md`](../../BACKLOG.md).

Kanonische Domänenmodelle, Identifikatoren, Budgets, Filter und Fehlerstrukturen.

Normativitätsklasse: **Klasse B (Storage-Bundle-Kerne)** gemäß SPEC v4.0.

## Rolle & Zweck
`contextra-types` ist das typisierte Fundament des Storage-Bundles im Contextra-Baukasten. Es enthält speichermodell-neutrale Domänentypen wie Identifikatoren (`DocId`, `TxId`, `TenantId`), Token-Budgets, Tags und den zentralen kanonischen Fehlerbaum (`ContextraError`).

Der Baustein ist vollständig autark, I/O-frei, deterministisch und enthält keine Laufzeit- oder Speichermodell-Annahmen (LSM, HNSW, BM25).

## Autarke Entnahme (B5 / SPEC §7)
```bash
python3 tools/ctx.py kontext --crate contextra-types --ebene voll --tests --out target/reports/kontext/contextra-types.md
```

## Baukasten-Eigenschaften (SPEC v4.0 Klasse B, B3–B12)
- **Klasse:** Klasse B (Fundament des Storage-Bundles)
- **Sicherheits-Invariante:** `#![forbid(unsafe_code)]`
- **Abhängigkeiten:** Keine internen Workspace-Abhängigkeiten (`may_depend_on = []`).
  - Externe Dependencies: `thiserror`, `serde`, `serde_json`, `bincode`, `ahash`, `blake3`, `sha2`, `bytes` (dev: `proptest`, `criterion`).
- **Features:** keine (`default = []`). `DocId` ist `u64` (`D-206`).
- **Determinismus:** Keine Systemzeit (`SystemTime::now`), kein Thread-Zufall (`thread_rng`), keine I/O-Operationen.
- **Zero-Panic:** Panics und unvollständige Fehlerbehandlung in Konstruktoren und Konvertierungen sind eliminiert.
- **Löschtypen:** `src/erasure.rs` definiert die Löschtypen der Löschkette (`TargetKind`, `EraseTarget`, `ErasurePolicy`, `Guarantee`, `ErasureState`, `ErasureError`). `witness.rs` (`ScanMethod`, `SagaRecord`) ergänzt sie als Beleg-Typen.

## Nicht-Ziele
- Keine Implementierung von Speicher-Engines, Indizes oder Löschprotokollen.
- Kein I/O, keine Netzwerkaufrufe, keine Abhängigkeit von Async-Runtimes.

## Minimalbeispiel
```rust
use contextra_types::{DocId, TenantId, TxId};

let doc = DocId::from_u64(42);
let tenant = TenantId::system();
let tx = TxId::from_u64(1);

assert_eq!(doc.as_u64(), 42);
assert!(tenant.is_system());
assert_eq!(tx.as_u64(), 1);
```

## API-Referenz

Die öffentliche Schnittstelle steht ausschließlich in der Rustdoc: `cargo doc -p contextra-types --no-deps --open`. Eine handgepflegte `API.md` gibt es nicht mehr (`B-53a`).
