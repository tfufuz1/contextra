# contextra-ports

> Beschreibend (Rang 6). Verbindlich sind [`docs/SPEC.md`](../../docs/SPEC.md), [`docs/ENTSCHEIDUNGEN.md`](../../docs/ENTSCHEIDUNGEN.md) und [`capabilities.toml`](../../capabilities.toml). Offene Arbeit steht nur in [`BACKLOG.md`](../../BACKLOG.md).

Abstrakte Port-Schnittstellen und Trait-Definitionen für Entkopplung.

Normativitätsklasse: **Kern `[K]`** (Ring 0, `stable`; §6.1, §6.9, Anhang A, `capabilities.toml`).

## Rolle & Zweck
`contextra-ports` ist das Schnittstellen-Fundament des modularen Baukastensystems. Es definiert alle abstrakten Port-Traits (VFS, Storage, Vektor-Index, Volltext, Inferenz, Policy, Löschkette mit `ErasureLayer`, `ErasureKernel`, `ReadGate`), über die die einzelnen Lego-Bausteine miteinander kommunizieren.

Durch die Verwendung von Ports existieren keine direkten Abhängigkeiten zwischen konkreten Speicher- und Index-Engines.

## Baukasten-Einordnung & Status
- **Ring:** Ring 0 (Port-Fundament, deterministisch)
- **Status:** 🟢 Autarker Baustein (Contract M1-M11)
- **Sicherheits-Invariante:** `#![forbid(unsafe_code)]`
- **Abhängigkeiten:** aus dem Workspace ausschließlich `contextra-types`; extern `blake3`, `bytes`, `serde`, `serde_json`, `thiserror`, `futures-util`.
- **Features:** keine.

## Modul-Übersicht & Sub-Preludes
- **`env`:** Injektion der Umgebung (`Clock`, `Rng`, `IdGen`, `MetricsSink`). Sub-Prelude: `contextra_ports::env::prelude::*`.
- **`fs`:** Virtuelles Dateisystem (`Vfs`, `VfsFile`, `VfsOpenOptions`, `VerifiedVia`). Sub-Prelude: `contextra_ports::fs::prelude::*`.
- **`storage`:** Key-Value- und LSM-Speicherabstraktionen (`StorageEngine`). Die synchronen Ports `KvRead`, `CommitSink` und `IndexCache` sind angelegt; nach `D-207` ersetzen sie `StorageEngine` (`B-152`, `B-153`).
- **`index_cache` / `index_cache_format`:** `IndexCache` (ersetzbarer Cache abgeleiteter Indizes), Nutzlastkopf (`seal_index_cache`, `open_index_cache`), Fehlgrund `CacheMiss` und `CacheReader` (`B-43e`). Layout: `docs/SPEC-IMPL-DR2.md` §4.1.
- **`index`:** Vektor-, Volltext- und Graph-Indizes (`HybridSearchProvider`, `SyncTextIndex`, `GraphIndex`). Sub-Prelude: `contextra_ports::index::prelude::*`.
- **`inference`:** Modell-, Embedding- und Reranker-Ports (`TextEmbeddingEngine`, `EmbeddingProvider`, `Reranker`). Sub-Prelude: `contextra_ports::inference::prelude::*`.
- **`policy`:** Governance- und Autorisierungsports (`EgressPolicy`, `EgressDecision`). Sub-Prelude: `contextra_ports::policy::prelude::*`.

## Einbettungsbeispiel
Ein eigenständiges Beispiel befindet sich unter `examples/standalone.rs`:
```bash
cargo run -p contextra-ports --example standalone
```
