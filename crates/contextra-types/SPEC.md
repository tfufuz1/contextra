# SPEC.md — `contextra-types`: Interne Schnittstellen- & Design-Spezifikation

> Stand: 2026-12-01 (abgeglichen mit `docs/SPEC.md` MSA v3.2, Basis `7e17f1b58`). Externe Signaturen: `API.md`. Arbeitspakete: `PLAN.md`.

## 1. Architektur-Entscheidungen (`DEC-xx`)

### `DEC-01` — Fehlergröße `size_of::<ContextraError>() <= 24` & Fehler-Bereinigung (`docs/SPEC.md` §4 `R-6`)
- **Problem:** `ContextraError` hält aktuell `String`-Felder (24 B) und große Mehr-Feld-Varianten inline, wodurch der Enum-Umfang über 24 Bytes wächst und jeden `Result<T>`-Hot-Path aufbläht. Zudem existieren tote Alt-Varianten (`Bincode`, `Plugin`, `Cluster`, etc.).
- **Entscheidung:** Statischer Compile-Time-Assert `const _: () = assert!(std::mem::size_of::<ContextraError>() <= 24);` in `src/error.rs`. Text-Varianten nutzen `Box<str>` (16 B), Mehr-Feld-Varianten (`WalCorruption`, `ChecksumMismatch`, `WalTruncationDetected`, `Timeout`, `LimitExceeded`, `CapabilityUnsupported`, `OrphanedVectorReference`, `CrossDeviceLink`) nutzen `Box<...Detail>` (8 B). Alt-Varianten entfallen (`ContextraError::Erased` bleibt als 0-Byte-Unit-Variante für `StoreGate`/`D-06` erhalten); `Poisoned { reason: Box<str> }`, `DurabilityOutcomeUnknown { reason: Box<str> }`, `DirSyncUnavailable { path: Box<str> }` werden am Ende angehängt.
- **Invariante (`I-1`):** `size_of::<ContextraError>() <= 24` wird zur Compile-Zeit erzwungen.

### `DEC-02` — Kanonischer Default-Mandant `TenantId::DEFAULT = TenantId(1)` (`docs/SPEC.md` §7.1 `D-37`)
- **Problem:** Im IST (`src/types/domain/ids.rs:37`) ist `TenantId::DEFAULT = Self(0)` identisch zu `TenantId::SYSTEM`, was `INV-TENANT-1` (`TenantId(0)` exklusiv für System) und `McpServer::with_sandbox` widerspricht.
- **Entscheidung:** `TenantId::DEFAULT` wird auf `TenantId(1)` geändert (`TenantId::SYSTEM` bleibt `TenantId(0)`). `TenantId::try_new(0)` liefert weiterhin `Err(InvalidInput)`.
- **Invariante (`I-2`):** `TenantId::DEFAULT != TenantId::SYSTEM` und `TenantId::try_new(TenantId::DEFAULT.as_u64()).is_ok()`.

### `DEC-03` — Entschlackung von Erasure-Typen und Entfernung von `bincode` (`docs/SPEC.md` §3.2, §4 `R-7`, `D-33`, `D-34` Rev. 6)
- **Problem:** `src/erasure.rs` enthält noch Compliance-Typen (`ErasureProfile::Regulated`, `CheckpointTaintPolicy`, `ErasureStatus.ledger_index`), während `bincode` (`RUSTSEC-2025-0141`) entfernt werden muss.
- **Entscheidung:** `src/erasure.rs` und `ErasureId` **bleiben** für den schlanken Löschkern erhalten und werden in `R0.3a` entschlackt (`ErasureProfile::Regulated`, `CheckpointTaintPolicy`, `ledger_index` raus); `bincode` wird in `R1.1` aus `Cargo.toml` entfernt.
- **Invariante (`I-3`):** Keine `bincode`- oder Compliance-Profil-Abhängigkeit nach Abschluss von `R1.1`.

### `DEC-04` — `DurabilityMode` auf exakt drei Varianten normiert (`docs/SPEC.md` §6.2 `S-04`, `D-31`)
- **Entscheidung:** `DurabilityMode` hat exakt `Synced` (Default), `Buffered` und `MemoryOnly`. Keine Compliance-/Erasure-Sonderprofile.

---

## 2. Modul- & Abhängigkeitsgraph

```
lib.rs
 ├── error.rs          ──> types::domain::ids (DocId)
 ├── error_dto.rs      ──> error (ContextraError)
 ├── model_fingerprint.rs
 ├── retrieval_strategy.rs
 ├── schema.rs         ──> error
 ├── tenant_scope.rs   ──> types::domain::ids (TenantId)
 ├── tombstone.rs      ──> types::domain::misc (TOMBSTONE_BIT)
 ├── ids.rs            ──> (deprecated ErasureId, GateId; FileId, StoreId, Seq, Timestamp)
 ├── refs.rs           ──> error
 ├── types.rs
 │    ├── types::budget
 │    ├── types::domain::{document, ids, misc}
 │    ├── types::filter
 │    ├── types::importance
 │    └── types::saos
 ├── erasure.rs        ──> error, ids, types  [entschlackt in R0.3a / D-34 Rev. 6]
 └── witness.rs        ──> types::domain::ids [Bereinigung in R0.3a / D-34 Rev. 6]
```

### Verbotene Abhängigkeiten
- **Workspace-Ebene:** Keine internen Abhängigkeiten auf andere `contextra-*`-Crates (auch nicht in `dev-dependencies` außerhalb von Tests, `capabilities.toml`: `may_depend_on = []`).
- **Runtime / I/O:** Verboten: `tokio`, `std::fs`, `std::net`, `std::time::SystemTime::now()`, `rand::thread_rng()`, `std::collections::HashMap`/`HashSet`.
- **Unsafe:** `#![forbid(unsafe_code)]` in `src/lib.rs` und `src/witness.rs`.
- **Modul-Ebene:** `types::domain` darf nicht auf `error_dto`, `schema`, `tenant_scope` oder `erasure` zurückgreifen (zyklusfrei).

---

## 3. Daten-Ownership & Zustandsmaschinen

- **Ownership:** Alle Typen sind reine Werttypen (`Copy` oder `Clone`) ohne versteckten globalen Zustand, ohne Singletons und ohne Hintergrund-Threads.
- **Kritische Invarianten:**
  1. **`INV-TENANT-1` (`types/domain/ids.rs`):** `TenantId(0) == TenantId::SYSTEM`. `try_new(0)` ist fail-closed.
  2. **`TxId`-Partitionierung (`types/domain/ids.rs`):** Collection-TxIds `[1, MAX_COLLECTION_SEQUENCE]` sind strikt disjunkt von System-TxIds `[INTERNAL_BASE, u64::MAX]`.
  3. **Tombstone-Bit (`tombstone.rs`):** Bit 63 (`TOMBSTONE_BIT = 1 << 63`) in `u64`-Sequenzen oder Bit 0 (`0x01`) in `flags: u8` kodiert Soft-Deletions deterministisch und idempotent.
  4. **Tenant-Binding (`tenant_scope.rs`):** `TenantScoped<T>` gibt das innere `T` ausschließlich über `into_inner_checked(&expected)` frei.
  5. **Referenz-Redaktion (`refs.rs`):** `Debug`-Implementierungen von `TenantRef`, `CollectionRef`, `DocKey` geben niemals Rohbytes aus (`[REDACTED N bytes]`).
- **Fehler- & Rollback-Pfade:** Rein funktional/wertbasiert (`Result<T, ContextraError>`). Keine mutierenden Seiteneffekte bei Fehlerabbruch.

---

## 4. Concurrency-, Lock- & Determinismus-Modell

- **Locks:** `contextra-types` enthält **keine** Mutexes, RwLocks oder Atomics (reine Werttypen, vollständig `Send + Sync` per Struktur).
- **Determinismus (`R-3`):** Keine `SystemTime::now()`, kein `thread_rng()`, keine nicht-deterministischen HashMaps (`BTreeMap`/`BTreeSet` für geordnete Sammlungen).
- **Feature-Dualität (`docid-128`):** `DocId` und `DocIdWidth::current()` müssen sowohl unter `--no-default-features` (`Bit64`) als auch `--features docid-128` (`Bit128`) konsistente Byte-Längen (`8` vs. `16`) liefern.

---

## 5. Interne Schnittstellen-Tabelle

| Komponente | Datei | Signatur / Symbol | Invariante | Aufrufer im Crate |
|---|---|---|---|---|
| Fehler-Enum | `src/error.rs` | `pub enum ContextraError` | `size_of <= 24` (`DEC-01`), `#[non_exhaustive]` | alle Module |
| Mandanten-ID | `src/types/domain/ids.rs` | `TenantId::try_new(u64) -> Result<Self>` | `0` → `Err(InvalidInput)` (`INV-TENANT-1`) | `tenant_scope`, `witness` |
| Referenz-Makro | `src/refs.rs` | `define_ref_newtype!(...)` | `1..=256` B, `Debug` redaktiert | `lib.rs` Re-Export |
| Schema-Check | `src/schema.rs` | `ManifestSchemaVersion::from_u8(u8) -> Result<Self>` | nur `1` (`V1`) oder `2` (`V2`) | `lib.rs` Re-Export |
| Tombstone-Bit | `src/tombstone.rs` | `SeqBitTombstone::{is_tombstone, make_tombstone}` | Bit 63 / Flag Bit 0, panic-frei | `lib.rs` Re-Export |
