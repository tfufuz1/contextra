# API.md — `contextra-types`: Externe Schnittstellen-Spezifikation

> **Rang 6 (`D-106`, `D-119`):** Diese Datei ist beschreibend und wird bei Bedarf neu erzeugt. Bei Widerspruch gelten `docs/SPEC.md`, das Register, `capabilities.toml` und die `PLAN.md` dieses Crates. Hinweise auf frühere Steuerdateien (`TASKS.md`, `AGENTS.md`) unten sind veraltet.

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> Stand: 2026-12-01 (abgeglichen mit `docs/SPEC.md` MSA v3.1, Basis `a4dfa1e79`). **IST** = im Code am `HEAD`. **SOLL** = Zielzustand gemäß `docs/SPEC.md` & `SPEC.md` §1 (`DEC-xx`).

## 0. Crate-Verantwortung & Non-Goals
- **Verantwortung:** Kanonische Ring-0/Klasse-B-Domänentypen (`DocId`, `TxId`, `TenantId`, `EntityId`, `CollectionId`), Budgets, Metadatenfilter, Suchabfragen (`SAOS`), Modell-Fingerabdrücke, Tombstone-Bitmasken und der einheitliche Fehlerbaum `ContextraError` (`Result<T>`).
- **Non-Goals:** Keine async Runtime (`tokio`), keine I/O- oder Dateisystemoperationen, keine Systemuhr/`thread_rng`, keine `unsafe`-Blöcke (`#![forbid(unsafe_code)]`), keine Abhängigkeiten zu anderen Workspace-Crates.

---

## 1. Feature-Flags, Konstanten & Fehler-Enum (`src/error.rs`, `src/error_dto.rs`, `Cargo.toml`)

### 1.1 Cargo-Features (`Cargo.toml`)
| Feature | IST | SOLL | Vertrag |
|---|---|---|---|
| `default = []` | aktiv | unverändert | 64-Bit `DocId` (`DocIdWidth::Bit64`) |
| `docid-128` | aktiv | unverändert | Schaltet `DocId` auf 128-Bit (`DocIdWidth::Bit128`); beide Varianten müssen kompilieren & testen |
| `auto-extraction-opt-out` | aktiv | unverändert (`R-01e`) | Opt-out-Flag für Auto-Extraktion; `contextra-engine/Cargo.toml` leitet hierher weiter |

### 1.2 Fehler-Enums & DTOs
- `pub type Result<T> = std::result::Result<T, ContextraError>;` (`src/error.rs`)
- Seit 2026-12-03: `ContextraError::{Poisoned, DurabilityOutcomeUnknown, AlreadyLocked, DirSyncUnavailable}`, `PoisonCauseKind` (`src/error.rs`) und `DurabilityMode::{Synced, Buffered, MemoryOnly}` (`src/durability.rs`).
- `#[non_exhaustive] pub enum ContextraError` (`src/error.rs`): Einziger kanonischer Fehlertyp im Workspace (`Send + Sync + 'static`, `std::error::Error`, `#[from] std::io::Error`).
  - **IST:** Hält `String`-Payloads (24 B) und Alt-Varianten (`Bincode`, `HnswConnectivityDegraded`, `GraphRepairFailed`, `Cluster`, `ModelLoad`, `Plugin`, `KvDeleteModeConfig`, `KvQuantization`).
  - **SOLL (`R-6` / `DEC-01`, Umsetzung in `F1.3`):**
    - Statischer Assert: `const _: () = assert!(std::mem::size_of::<ContextraError>() <= 24);`
    - Text-Varianten nutzen `Box<str>` (16 B), Mehr-Feld-Varianten (`WalCorruption`, `ChecksumMismatch`, `WalTruncationDetected`, `Timeout`, `LimitExceeded`, `CapabilityUnsupported`, `OrphanedVectorReference`, `CrossDeviceLink`) nutzen `Box<...Detail>` (8 B).
    - Entfernte Varianten: `Bincode`, `HnswConnectivityDegraded`, `GraphRepairFailed`, `Cluster`, `ModelLoad`, `Plugin`, `KvDeleteModeConfig`, `KvQuantization`. (`ContextraError::Erased` bleibt als 0-Byte-Unit-Variante für `StoreGate`/`D-06` erhalten.)
    - Neue Varianten (streng am Ende angehängt): `Poisoned { reason: Box<str> }`, `DurabilityOutcomeUnknown { reason: Box<str> }`, `DirSyncUnavailable { path: Box<str> }`.
- `pub struct ContextraErrorDto { pub kind: String, pub message: String, pub details: Option<serde_json::Value> }` (`src/error_dto.rs`): Serialisierbares IPC/FFI-DTO (`From<ContextraError>`, `From<&ContextraError>`, `Display`, `Error`).
- `pub enum HnswDeletionError` (`src/error.rs`): `NodeNotFound(DocId)`, `DisconnectedComponent(DocId)`, `VerificationFailed { remaining_pointers: usize }`.
- `pub struct StepId(pub u64)` (`src/error.rs`): `const fn new(u64) -> Self`, `const fn inner(self) -> u64`.
- `pub enum CacheDirective` (`src/error.rs`): `Pin { ttl: Option<Duration> }`, `NeverCache`, `Auto` (Default), `ReleaseAfterStep { step_id: StepId }`.

---

## 2. Öffentliche Module & Exporte (`src/lib.rs`)

Alle `pub`-Items sind über `contextra_types::*` (Root-Re-Export in `src/lib.rs`) und ihre jeweiligen Module erreichbar. Alle Typen sind `Send + Sync` (sofern enthaltene Generics `Send + Sync` sind), lock-frei und rein deterministisch.

| Modul | Zentrale `pub`-Symbole & Signaturen | Vor-/Nachbedingungen, Fehler & Garantien |
|---|---|---|
| `types::domain::ids` | `TenantId(pub u64)` (`SYSTEM = Self(0)`, `try_new(u64) -> Result<Self>`, `as_u64() -> u64`, `is_system() -> bool`), `DocId`, `EntityId`, `TxId` (`INTERNAL_BASE`), `CollectionId(pub u64)` | **`INV-TENANT-1`:** `TenantId::try_new(0)` liefert `Err(InvalidInput)`. **IST:** `TenantId::DEFAULT == Self(0)` (deprecated). **SOLL (`D-37` / `DEC-02`, `F3.1`):** `TenantId::DEFAULT = TenantId(1)`. `TxId` trennt Collection-IDs `[1, MAX_COLLECTION_SEQUENCE]` von System-IDs `[INTERNAL_BASE, u64::MAX]`. |
| `types::domain::document` | `Document`, `StoredDocument`, `Chunk`, `Embedding`, `DistanceMetric`, `DurabilityMode` | `DurabilityMode` (`D-31` / `S-04`): exakt `Synced` (Default), `Buffered`, `MemoryOnly`. Deterministische BLAKE3-basierte ID-Ableitung ohne I/O. |
| `types::domain::misc` | `Entity`, `Edge`, `MemoryType`, `WorkflowState`, Verfallskonstanten | `WorkflowState` trägt `graph_hash` u. a. für `Checkpoint`-Port. |
| `types::budget` | `ResourceBudget`, `ResourceTracker`, `TokenBudget` | Sättigende/geprüfte Budget-Arithmetik ohne Panics. |
| `types::filter` | Filter-AST-Typen, `ScalarValue` | Deterministische Metadaten-Filterausdrücke. |
| `types::importance` | Decay-/Relevanz-Typen | Rein rechnerisch ohne implizite Systemzeit. |
| `types::saos` | `ContextChunk`, `ContextWindow`, `QueryRewriteOutput`, `RerankResult`, `ScoredEntry` | Einheitliche 4-Signal-Abfrage- und Ergebnis-DTOs. |
| `tenant_scope` | `TenantScoped<T>`, `TenantScopeViolation::Mismatch { expected, actual }` | `new(TenantId, T)`, `tenant_id(&self) -> &TenantId`, `into_inner_checked(self, &TenantId) -> Result<T, TenantScopeViolation>`, `map(self, impl FnOnce(T) -> U)`. Fail-closed bei Tenant-Mismatch. |
| `tombstone` | `pub trait TombstoneSemanticsCheck`, `pub struct SeqBitTombstone` | `is_tombstone(seq: u64, flags: u8) -> bool` prüft Bit 63 (`TOMBSTONE_BIT = 1 << 63`) oder Flag-Bit 0 (`0x01`); `make_tombstone(seq: u64) -> Vec<u8>` liefert 8 B LE. Garantiert panic-frei. |
| `schema` | `DocIdWidth` (`Bit64 = 64`, `Bit128 = 128`), `ManifestSchemaVersion` (`V1 = 1`, `V2 = 2`) | `DocIdWidth::current()`, `bytes_len() -> usize`; `ManifestSchemaVersion::from_u8(u8) -> Result<Self>` (`Err(Serialization)` bei unbekanntem Byte), `is_compatible_with_current_build() -> bool`. |
| `model_fingerprint` | `ModelFingerprint { pub hash: [u8; 32], pub model_id: String, pub quantization: String }` | `new([u8; 32], impl Into<String>, impl Into<String>) -> Self`. SHA-256-Fingerabdruck über Gewichte + Quantisierung. |
| `retrieval_strategy` | `#[non_exhaustive] pub enum RetrievalStrategy` | Varianten: `Vector`, `Text`, `Graph`, `Hybrid`, `Global { max_community_nodes, min_community_size }`. |
| `refs` | `MAX_REF_LEN = 256`, `TenantRef`, `CollectionRef`, `DocKey`, `DocRef`; **IST (entfällt `D-34` Rev. 6):** `SubjectRef`, `OperatorRef` | `try_new(Vec<u8>) -> Result<Self>` (`InvalidInput` bei leer oder `> 256` B); `Debug` redaktiert Inhalt (`[REDACTED N bytes]`). |
| `ids` | `FileId([u8; 16])`, `StoreId([u8; 16])`, `Seq`, `Timestamp`, `ErasureId`; **IST (entfällt `D-34` Rev. 6):** `GateId` | `#[allow(deprecated)]`-Re-Exports in `lib.rs`. |
| `erasure` | `TargetKind`, `EraseTarget`, `ErasureState`, `ErasureError`, `AwaitLevel`, `Guarantee`, u. v. m. | **SOLL (`D-34` Rev. 6 / `F1.2`):** Bleibt als schlanker Kern erhalten; `ErasureProfile::Regulated`, `CheckpointTaintPolicy` und `ErasureStatus.ledger_index` entfallen. |
| `witness` | `RequestContext`, `SagaRecord`, `ScanMethod` | **SOLL (`D-34` Rev. 6 / `F1.2`):** Bereinigung nicht mehr benötigter Compliance-/Ledger-Typen. |

---

## 3. Workspace-Konsumenten (IST)

`contextra-types` wird von nahezu allen Workspace-Crates direkt importiert:
- **Ring 0:** `contextra-ports`, `contextra-crypto`, `contextra-vector`, `contextra-text`, `contextra-graph`, `contextra-rank`, `contextra-simd` (optional), `contextra-durable-fs` *(entfällt `D-27`)*
- **Ring 1:** `contextra-store`, `contextra-checkpoint`
- **Ring 2–4:** `contextra-infer-ollama`, `contextra-infer-onnx`, `contextra-engine`, `contextra`, `contextra-mcp`, `contextra-db` *(entfällt `D-28`)*
- **Tooling:** `contextra-testkit`, `contextra-bench`

---

## 4. Importe (Externe Abhängigkeiten)

`contextra-types` hat **0 interne Workspace-Abhängigkeiten** (`capabilities.toml`: `may_depend_on = []`).

| Externe Crate | Nutzung | Getroffene Annahmen |
|---|---|---|
| `thiserror` | `#[derive(Error)]` für `ContextraError`, `HnswDeletionError`, `TenantScopeViolation` | Zero-Panic `Display`-Implementierung |
| `serde` / `serde_json` | Serialisierung aller Domänen-/DTO-/Schema-Typen | Deterministische JSON-Repräsentation |
| `bincode` *(IST)* | Wire-Tests/Legacy-Derives | **SOLL (`R-7` / `F1.3`):** Komplett entfernen (`RUSTSEC-2025-0141`) |
| `ahash` (mit `serde`) | Deterministisches Hashing in Domänen-/Key-Typen | Feste Seed-Nutzung wo Determinismus erforderlich |
| `blake3`, `sha2` | `DocId::from_key` (BLAKE3), `ModelFingerprint` (SHA-256) | Kollisionsresistente, deterministische Hash-Funktionen |
| `bytes` | Zero-Copy-Bytepuffer in Domänentypen | Thread-sichere Refcount-Klone (`Bytes`) |

---

## 5. Stabilitäts- & Breaking-Change-Regeln

- **Frei intern refaktorierbar:** Private Hilfsfunktionen, Modul-Aufteilung hinter `pub use` in `lib.rs`, Fehler-Detail-Box-Layouts (`Box<...Detail>`), solange öffentliche Varianten und `Result<T>`-Signaturen kompatibel bleiben.
- **Breaking (erfordert Workspace-Check):** Änderungen an `ContextraError`-Varianten (neue Varianten **nur am Ende** wegen `#[non_exhaustive]`-Binärkompatibilität), `DocId`/`TxId`/`TenantId`-Repräsentation, `DurabilityMode`-Varianten, `TenantId::DEFAULT` (`D-37`), `serde`-Feldnamen persistierter Typen (`StoredDocument`, `ManifestSchemaVersion`).
- **Pflicht-Gate bei jeder Änderung:** `cargo test -p contextra-types --locked`, `cargo test -p contextra-types --features docid-128 --locked` und `cargo check --workspace --locked`.
