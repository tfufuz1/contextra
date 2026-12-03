# API.md — `contextra-db` (extern, **DEPRECATED / Auflösung in `F3.1`**)

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> Stand: 2026-12-01 · Normbasis: `docs/SPEC.md` (MSA v3.1, §3.2, §9 `F3.1`, `D-28`) · Ring 3 / Klasse C · `#![forbid(unsafe_code)]`.
> **Status:** Dieses Crate ist **eingefroren** und wird in `F3.1` vollständig entfernt (`git rm -r crates/contextra-db/`, `D-28`). Keine neuen Features oder öffentlichen Symbole.

## 1. Crate-Verantwortung & Non-Goals
- **Verantwortung (IST):** Dünner Re-Export-Shim über `contextra-engine` (`prelude`, `advanced`) sowie Alt-Module (`homeostat`, `multistep`, `pid_latency_controller`, `volatile_vault`) und Integrations-/Beispiel-Hub.
- **Non-Goals (SOLL `D-28`):** Eigene Geschäftslogik, Weiterentwicklung oder dauerhafter Bestand. Alle erhaltenswerten Integrationstests wandern nach `crates/contextra/tests/`; `contextra` und `contextra-bench` hängen ab `F3.1` direkt an `contextra-engine`.

## 2. Exporte (Public Surface — Eingefroren bis `F3.1`)

### 2.1 Module & Re-Exports (`src/lib.rs`)
| Pfad / Symbol | Quelle / Inhalt | Feature | Migrationsziel (`D-28`) |
|---|---|---|---|
| `pub mod prelude` | Re-Exports aus `contextra_engine` (`Contextra`, `ContextraConfig`, `ContextraStats`, `DbStats`, `Document`, `EmbeddingBackend`, `HybridQueryBuilder`, `Language`, `ProvenanceRecord`, `SearchResult`, `SearchStrategy`, `SignalContribution`, `SignalWeights`, `collection::{self, Collection, CollectionConfig}`) + `contextra_types::{DistanceMetric, DocId, RequestContext, TenantId, TxId}` + `multistep::*` | `volatile-vault` (opt) | `contextra` importiert direkt aus `contextra_engine` / `contextra_types` |
| `pub mod advanced` | Re-Exports aus `contextra_engine` (`DurabilityMode`, `background_workers`, `chunker`, `export`, `filter`, `import`, `temporal_filter`, `transaction`, `CommunityDetectionConfig`, `Export*V1`, `ImportSummary`, `MAX_SCAN_RESULTS`, `SCHEMA_VERSION_V1`, `engine`) + `decay_controller::*` + `homeostat::*` + `pid_latency_controller::*` | – | `contextra_engine` direkt; `homeostat` & `pid_latency_controller` entfallen |
| Root Re-Exports (`pub use advanced::*; pub use prelude::*;`) | Alle obigen Symbole + `erasure::{EraseHandle, EraseOptions, ErasePlanSummary, ErasureConfig}`, `fusion`, `DriftStatusProvider`, `SegmentSynthesizer`, `TextEmbeddingEngine`, `serde_json::json` | – | `erasure::*` entfällt (`D-34`); Rest direkt aus `contextra_engine`/`contextra_ports` |
| `pub mod decay_controller` | `pub use contextra_engine::decay_controller::*` | – | Direkt in `contextra_engine` |
| `pub mod homeostat` | `RerankDeadline`, `RerankPidController` (`#[deprecated]`) | – | **Entfällt (`D-28`)** |
| `pub mod multistep` | `MultiStepConfig`, `MultiStepEngine`, `MultiStepResult`, `QueryRewriter` | – | **Entfällt (`D-28`)** (oder `QueryRewriter`-Trait nach `contextra-ports` / `contextra`, falls noch benötigt) |
| `pub mod pid_latency_controller` | `LatencyBudgetGuard`, `PidLatencyController`, `DEFAULT_TARGET_LATENCY_MS`, `MAX_SCALING_FACTOR`, `MIN_SCALING_FACTOR` | – | **Entfällt (`D-28`)** |
| `pub mod volatile_vault` | Ephemerer In-Memory-Vault | `volatile-vault` | **Entfällt (`D-28`, `D-30`)** |

**Feature-Flags (`Cargo.toml`):** `default = []`, `bench`, `reranking`, `experimental-diskann` (entfällt `D-33`), `background-maintenance`, `graph-connectivity-health`, `coherence-bonus-fusion`, `volatile-vault`, `edge-reinforcement-learning` (tot).

### 2.2 Verträge (Concurrency, Durability, Determinismus)
- **Thread-Safety & Durability:** Reiner Pass-through an `contextra-engine`; keine eigenen Locks, kein eigener persistenter Zustand. (`volatile_vault` ist rein in-memory und wird entfernt.)
- **Fehlertyp:** `contextra_types::ContextraError`.

### 2.3 Tatsächliche Workspace-Konsumenten
| Konsument | Beleg | Genutzt |
|---|---|---|
| `crates/contextra` | `Cargo.toml:15`, `src/{lib,builder,agent_memory,query_rewriter}.rs` | `Contextra`, `ContextraConfig`, `ContextraStats`, `Collection`, `CollectionConfig`, `Document`, `EmbeddingBackend`, `SearchResult`, `ProvenanceRecord`, `DriftStatusProvider`, `TextEmbeddingEngine`, `chunker`, `QueryRewriter`, `ErasureConfig` (entfällt) |
| `crates/contextra-bench` | `Cargo.toml` | Benchmarks (wechseln in `F3.1` direkt auf `contextra-engine`) |

## 3. Importe (Externe Abhängigkeiten)
`Cargo.toml` deklariert `contextra-engine`, `contextra-types`, `contextra-ports`, `bytes`, `blake3`, `ahash`, `serde`, `serde_json`, `tokio`, `tracing`, `parking_lot`, `tokio-util`, `zeroize`, `thiserror` sowie 7 zusätzliche `dev-dependencies` (`contextra-store`, `contextra-graph`, `contextra-text`, `contextra-checkpoint`, `contextra-rank`, `contextra-vector`, `contextra-testkit`).
- **Genutzt in `src/lib.rs`:** `contextra_engine` (Haupt-Re-Export), `contextra_ports` (`DriftStatusProvider`, `SegmentSynthesizer`, `TextEmbeddingEngine`), `contextra_types` (`DistanceMetric`, `DocId`, `RequestContext`, `TenantId`, `TxId`), `serde_json::json`.

## 4. Stabilitäts- & Breaking-Change-Regeln
- **Absolute Freeze-Regel:** Keine neuen `pub`-Symbole, keine neuen Features.
- **Geplanter Breaking Change (`F3.1`, `D-28`):** Das gesamte Crate wird nach Migration der Konsumenten (`contextra`, `contextra-bench`) und der erhaltenswerten Tests (`crates/contextra/tests/`) aus dem Workspace gelöscht.
