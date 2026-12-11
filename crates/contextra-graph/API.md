# API.md — `contextra-graph` (externe Crate-Grenze)

> **Rang 6 (`D-106`, `D-119`):** Diese Datei ist beschreibend und wird bei Bedarf neu erzeugt. Bei Widerspruch gelten `docs/SPEC.md`, das Register, `capabilities.toml` und die `PLAN.md` dieses Crates. Hinweise auf frühere Steuerdateien (`TASKS.md`, `AGENTS.md`) unten sind veraltet.

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> Stand: 2026-12-01 · Normative Basis: `docs/SPEC.md` (MSA v3.0, HEAD `a4dfa1e79`).
> Legende: **IST** = im Code am HEAD beobachtet · **SOLL** = Zielzustand laut `docs/SPEC.md` (§3.2 `D-33`, §5 `D-34`, §7.4 `R-03a..c`) und `SPEC.md` (`DEC-xx`).
> Fakten zur externen Schnittstelle leben hier; interne Architektur in `SPEC.md`; Arbeitspakete in `PLAN.md`; Live-Status in `STATUS.md`.

## 1. Verantwortung & Non-Goals
- **Verantwortung:** Ring 0 / Klasse A. In-Memory-CSR-Graph (Entity/Edge, bitemporal), Hyperedges, PPR (Forward-Push / Dense / Auto) und PathRAG/Community-Traversal über `contextra_ports::GraphIndex` & `GraphCollectionMutation`.
- **Persistenz:** Ausschließlich über übergebenen `contextra_ports::StorageEngine` (Schlüsselpräfix `__graph:`); besitzt kein eigenes WAL/`fsync`/Manifest.
- **Non-Goals:** Transaktions-Commit/Durability (Store/Engine), MVCC-Snapshots (`contextra_store::txn`), Behörden-Erasure-Apparat (`D-34`), Vektor-/Textsignale, HTTP/Netzwerk, `unsafe` (`#![forbid(unsafe_code)]`).

## 2. Exporte (Public Surface)
Konsumenten-Legende: `E` = `contextra-engine` (prod), `Et` = Engine-Tests. (`contextra-db` entfällt gemäß `D-28` / `F0.2/F0.4`.)

### 2.1 Kern: `CsrGraph` (`csr/graph_write/mod.rs`, Re-Export `csr::CsrGraph`, Root `CsrGraph`)
Concurrency: `CsrGraph: Send + Sync`; Reads lock-frei (`ArcSwap`); Writes serialisiert über `parking_lot::Mutex`; keine Guards über `.await` (`clippy::await_holding_lock = deny`).

| Symbol | Signatur / Verhalten (IST → SOLL) | Vor-/Nachbedingung & Fehler | Konsument |
|---|---|---|---|
| `CsrGraph::{new, with_config}` | Konstruktoren; kein I/O | – | E, Et |
| `CsrGraph::load_from_storage` | `async fn<S: StorageEngine + ?Sized>(&S) -> Result<Self>` | Einziger Speicherzugriff des Crates; defekte Datensätze → `SegmentCorrupt` | E |
| `GraphBatch::{new, upsert_entity, add_edge, remove_edge, remove_entity}` | Sammelt Änderungen | – | E |
| `GraphBatch::encode(&self, &CsrGraph) -> Result<Vec<GraphKvOp>>` | Prüft und kodiert ohne Seiteneffekt | `InvalidInput` (reservierte ID 0, Quelle `DocId(0)`, ungültiges Gewicht) | E |
| `CsrGraph::apply(&self, GraphBatch) -> Result<()>` | Übernimmt den Batch mit genau einem `publish` | Erst **nach** dem Commit der `encode`-Operationen aufrufen (`GX-11`) | E |
| `GraphKvOp::{Put, Delete}` | Schreiboperation auf `__graph:*` | – | E |
| `add_entity`, `add_edge`, `remove_edge`, `remove_entity` | Ein-Op-Batch über `apply`; nur RAM | – | E, Et |
| `inner_read(&self) -> Arc<GraphInner>` | Veröffentlichter Snapshot | – | intern, Et |
| `compact`, `compact_within_budget` | Führt Pending in die CSR-Basis (Wartung; Lesepfade kompaktieren nie, `I-GRA-7`) | Peak-Limit `CsrGraphConfig::max_compaction_peak_memory_mb` | E |
| `traverse`, `traverse_scoped`, `pagerank`, `personalized_page_rank*` | Lesepfad, totale Ordnung `(score desc, EntityId asc)` (`I-GRA-2`) | `SourceScope` entscheidet die Sichtbarkeit (`D-150`) | E |
| `impl GraphIndex` | Trait-Vertrag aus `contextra-ports` | – | E |

### 2.2 Schreibweg (§5.2 PLAN)
`encode` → Operationen in den Commit des Aufrufers → Commit dauerhaft → `apply`. Scheitert der Commit, bleibt der Graph unverändert. Der Graph schreibt nie selbst.

### 2.3 Module
- `csr`: `CsrGraph`, `GraphBatch`, `GraphKvOp`, `GraphInner`, `CsrGraphConfig`, `MemoryEstimate`, Kantentypen.
- `ppr`: `PprContext`, `DeletedView`.
- `erasure`: `GraphErasure` (`erase_ops` liefert Löschschlüssel der Kanten eines Dokuments und der dadurch kantenlosen Entitäten; `purge` entfernt im RAM; `on_gate` ohne eigenen Zustand, `gated` setzt der Aufrufer über `SourceScope` durch) und `GraphScanner` (prüft den RAM).
- `codec` (`CGE3`, `CGP3`), `error` (`GraphError`, `Result`).

### 2.4 Feature-Flags (`Cargo.toml`)
- `default = []`.
- `types-compat`, `ports-compat`: leere Aliase; `contextra-types`/`contextra-ports` sind Pflicht-Abhängigkeiten.
- `docid-128 = ["contextra-types/docid-128"]`.
- `graph-connectivity-health` (von `contextra-engine` aktiviert).
- `test-utils`: gated `test_doubles`.

## 3. Importe (Externe Abhängigkeiten & Annahmen)
| Quelle | Importierte Symbole & Nutzung | Annahmen des Crates |
|---|---|---|
| `contextra-ports` | `GraphIndex`, `GraphCollectionMutation`, `GraphIndexStats`, `BoxFuture`, `StorageEngine`, `StorageStats`, `graph::{HyperEdgeId, RoleBinding, RoleId, GraphMutationError}` (`scanner::Purger`, `LlmTextGenerator` entfallen mit `D-33`/`D-34`) | `StorageEngine::put/delete(tx, ..)` sind tx-gestaged; Atomizität/Durability liegt beim Store |
| `contextra-types` | `EntityId`, `DocId`, `TxId`, `Entity`, `Edge`, `PprConfig`, `PprAlgorithm`, `TenantId`, `ResourceTracker`, `ContextraError`, `Result` | `EntityId::as_bytes()` liefert Dezimal-String-Bytes (`:`-Split sicher); `ContextraError` ≤ 24 B (`R-6`) |
| Dritt-Crates | `parking_lot`, `arc-swap`, `ahash`, `serde`, `serde_json`, `blake3`, `bytes`, `tracing`, `thiserror`; `bincode` (**SOLL `R-7` / `F1.1`:** durch expliziten Binär-Codec ersetzen, `RUSTSEC-2025-0141`) | `--locked` über `Cargo.lock` |

## 4. Persistenz-Schlüsselformat (extern bindend)
- `__graph:entity:{dec(EntityId)}` → `CGE3` (`codec::encode_entity`)
- `__graph:edge:{dec(from)}:{dec(to)}:{dec(source)|-}` → `CGP3` (`codec::encode_edge_payload`); Kantenidentität `(from, to, source)` (graph `G5b`, RG-1). Die Quelle im Schlüssel muss zum Payload passen; Schlüssel mit zwei Segmenten (Altformat) und unlesbare Segmente zählen als defekt → `SegmentCorrupt`.
- `EntityId(0)` und Quelle `DocId(0)` sind reserviert und werden als `InvalidInput` abgewiesen.

## 5. Stabilitäts- & Breaking-Change-Regeln
- **Breaking für `contextra-engine`:** Tier-A-Signaturen (§2.1–§2.2), `GraphIndex`/`GraphCollectionMutation`-Semantik, Schlüsselformat (§4), Feature-Namen. Pflicht: `cargo check --workspace --locked`.
- **Frei refaktorierbar:** `pub(crate)`-Interna, `csr/inner/**`, `ppr/**`, Delta-Struktur (`R-03b`), Entfernung ungenutzter Module gemäß `D-33` nach `rg`-Nachweis (0 Aufrufer).
