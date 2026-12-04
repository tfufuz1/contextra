# PLAN.md — `contextra-types`: Disjunkte Implementierungs- & Optimierungsspezifikation

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> **Stand:** 2026-12-02 · **HEAD:** `b792f7f32` · **Normative Basis:** `docs/SPEC.md` (MSA v3.2, Erratum `E-34`), `docs/ENTSCHEIDUNGEN.md` (Rev. 6, `D-01`–`D-37`), `TASKS.md`
> **Zerlegte Befund- & Stabilisierungsquellen (Rang 5, bei Widerspruch gewinnt `docs/SPEC.md` MSA v3.2):** `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md`, `docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md`
> **Ring / Klasse:** `0/B` · **Unsafe-Status:** `#![forbid(unsafe_code)]` (`src/lib.rs:26`, `src/witness.rs:20`)
> **Interne Deps IST:** `[]` (0 interne Kanten, `Cargo.toml:20-29`) · **SOLL:** `[]` (`capabilities.toml:235-246`, `docs/SPEC.md` §3.1)
> **`TASKS.md`-Phasen:** `F0.5`, `F1.2`, `F1.3`, `F1.4`, `F3.1`
> **Verwandte Crate-Doku:** `SPEC.md` (`DEC-01`–`DEC-04`), `API.md`, `STATUS.md`, `AGENTS.md`

---

### Quellen- & Befund-Traceability (`SPEC.md` · `Fehlerinventar` · `Audit-Plan`)
| Quelle & ID | Befund / Vorgabe für `contextra-types` | Ziel-WP | `TASKS.md` |
| --- | --- | --- | --- |
| Fehlerinventar `G-01` · `SPEC` §4 `R-9`, §8.1 | `cargo fmt` grün; `autotests = false` (`Cargo.toml:8`, 1 `[[test]]`-Binary `integration.rs` ab `faa991a9d` umgesetzt) | `WP-01` | `F0.5` |
| Fehlerinventar `M-07` · `SPEC` §3.2 #2, §5, `D-34` Rev. 6 (`E-34`) | Compliance-/Ledger-Altlasten (`ErasureProfile`, `CheckpointTaintPolicy`, `LedgerCorrupt`, `GateId` etc.) entfernen; schlanken Löschkern inkl. `ContextraError::Erased` behalten | `WP-02` | `F1.2` |
| Fehlerinventar `D-04`, `D-07`, `G-03`, `G-04` · `SPEC` §4 `R-6`/`R-7`, §6.2 | `size_of::<ContextraError>() <= 24` (`Box<str>` + geboxte Details), neue Varianten `Poisoned`, `DurabilityOutcomeUnknown`, `DirSyncUnavailable`; `bincode` raus; 68 Test-Panics verifiziert (`0` in Produktion); `DurabilityMode` kanonisieren | `WP-03`, `WP-04` | `F1.3`, `F1.4` |
| Fehlerinventar `P-08` · `SPEC` §7.1, §7.2, `D-37` | `TenantId::DEFAULT = TenantId(1)` (statt `0`), `FusionWeights::default()` mit RRF-Pfad abstimmen | `WP-05` | `F3.1` |

---

## §1 Verifizierte Ist-Baseline & Evidenz (HEAD `b792f7f32`, Basis-Analyse `7c4f50b80`)

*(Hinweis zum Fortschritt seit `7c4f50b80`: In `faa991a9d` wurde `autotests = false` in `Cargo.toml:8` samt konsolidiertem `[[test]] name = "integration"` ergänzt; die `cargo fmt`-Prüfung und die fachlichen WPs `WP-02`–`WP-05` bleiben zu verifizieren.)*

| Mess- / Prüfbereich | IST-Befund am HEAD `7c4f50b80` | Verifizierter Beleg (`Datei:Zeile` / Quelle) | Zielzustand (SOLL) |
| --- | --- | --- | --- |
| **`ContextraError`-Größe (`R-6`)** | `ContextraError` (`#[non_exhaustive]`) hält `[u8; 32]` × 2 in `WalTruncationDetected` (64 B Payload → Enum ≥ 72 B auf 64-Bit), zwei `String`-Felder in 4 Varianten (48 B), `u64`/`usize` + `String` (32 B) und 21 Einzel-`String`-Varianten (24 B Payload). Kein `size_of`-Compile-Time-Assert. | `src/error.rs:125-383`, `src/error.rs:364-369` (`WalTruncationDetected`), `:324-329` (`OrphanedVectorReference`), `:373-378` (`CrossDeviceLink`) | `const _: () = assert!(std::mem::size_of::<ContextraError>() <= 24);` via `Box<str>` (16 B) + `Box<...Detail>` (8 B) |
| **Supply Chain / `bincode` (`R-7`)** | `bincode = { workspace = true }` aktiv (`RUSTSEC-2025-0141`, befristet bis `F1.5` in `deny.toml`); `ContextraError::Bincode(#[from] bincode::Error)` und Bincode-Tests aktiv. | `Cargo.toml:24`, `src/error.rs:281,743-773`, `src/error_dto.rs:273-277,484`, `tests/golden_bytes_suite.rs:16-62`, `tests/serde_roundtrips_suite.rs:82-104` | `bincode` komplett entfernt; `ContextraError::Bincode` entfernt; `deny.toml` ab `F1.5` mit `ignore = []` |
| **Erasure-Compliance-Reste (`E-34`)** | Kern-Typen (`ErasureId`, `EraseTarget`, `ErasureState`, `Guarantee`, `ContextraError::Erased`) vorhanden; Altlasten noch im Code: `ErasureProfile`, `CheckpointTaintPolicy`, `ErasurePolicy.checkpoint`, `ErasureStatus.ledger_index`, `ErasureError::LedgerCorrupt`, `GateId`, `SubjectRef`, `OperatorRef`, `DocRef`, `SagaRecord`. | `src/erasure.rs:266-319,577,664`, `src/ids.rs:58-69,170-192`, `src/refs.rs:4`, `src/witness.rs:72-86`, `src/lib.rs:62-81`; workspace-weite `rg`-Prüfung: 0 produktive Aufrufer für `GateId`, `SubjectRef`, `OperatorRef`, `DocRef` | Schlanker Kern bleibt (`D-34` Rev. 6); Compliance-/Ledger-Typen in `F1.2` entfernt (`Erased` bleibt als 0-Byte-Variante) |
| **`DurabilityMode` (`D-31` / `S-04`)** | `DurabilityMode` existiert im IST **nicht** in `contextra-types` (`rg` 0 Treffer in `src/`); stattdessen veraltet als `{Full, WalNoHmac, MemoryOnly}` in `contextra-store/src/lsm/config.rs:12` und dupliziert in `contextra/src/performance_profile.rs`. | `rg DurabilityMode crates/contextra-types/` (0 Code-Treffer); `crates/contextra-store/src/lsm/config.rs:12`; `docs/SPEC.md` §6.3 | Kanonisches `contextra_types::DurabilityMode` (`Synced` Default, `Buffered`, `MemoryOnly`) in `src/types/domain/document.rs` |
| **`TenantId::DEFAULT` (`D-37`)** | `TenantId::DEFAULT` steht auf `Self(0)` (deprecated, kollidiert mit `TenantId::SYSTEM = Self(0)`); `Default::default()` liefert `Self::SYSTEM`. | `src/types/domain/ids.rs:34-40,89-93`; `McpServer::with_sandbox` nutzt bereits `TenantId(1)` | `TenantId::DEFAULT = Self(1)` (nicht-systemischer Standardmandant); `TenantId::SYSTEM = Self(0)` und `try_new(0) -> Err` bleiben |
| **Panic-Oberfläche (`G-04` / `R-1`)** | `G-04` meldet `types=68` (`59 unwrap`, `9 expect` in `logs/038_panic_flaeche.log`, zitiert in `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md:113`). **Code-Verifikation am HEAD:** Alle `.unwrap()`/`.expect()`/`panic!()`-Treffer in `src/` liegen ausschließlich in `#[cfg(test)]`-Modulen (`error.rs`, `error_dto.rs`, `tombstone.rs:93`, `schema.rs:113,117`, `model_fingerprint.rs:74,76`, `types/{budget,saos,filter}.rs`, `types/domain/tests/*`); Produktionspfade = **0** Panics. | `rg` über `crates/contextra-types/src/` + `read_file` der Treffer; `tools/contextra_bench_all.py` `panic_surface()`-Bug (`docs/SPEC.md` §10.2) | 0 produktive Panics beibehalten; Scanner-Fix erfolgt in `F1.4` (`tools/contextra_bench_all.py`) |
| **Format & Test-Binaries (`G-01` / `R-9`)** | `cargo fmt -p contextra-types -- --check` ist rot (u. a. `src/erasure.rs:348,717`, `tests/erasure_types.rs:349`). `tests/` enthält **12** separate Integrations-Testdateien (3 026 LOC gesamt mit `ports`) ohne `autotests = false` (`> 5` Schwelle aus `R-9`). | `cargo fmt -p contextra-types -- --check` (Diff verifiziert); `crates/contextra-types/tests/*.rs` (12 Dateien) | `cargo fmt` grün; Integrationstests via `autotests = false` auf ≤ 6 Binaries konsolidiert |
| **Determinismus (`R-3`)** | Keine `HashMap`/`HashSet`/`SystemTime::now`/`thread_rng` in `src/`. `Entity.attributes` nutzt `ahash::AHashMap<String, serde_json::Value>` (unpersisted/JSON-Map; persistierte Indexstrukturen liegen in `text`/`graph`/`store`). | `src/types/domain/misc.rs:130`, `Cargo.toml:25` | `R-3`-Vertrag eingehalten; keine unseeded `std::collections::HashMap` |

---

## §2 Schwachstellen-, Defekt- & Optimierungsmatrix

| ID | Komponente (`Datei:Zeile`) | IST-Befund & Evidenz | Zielmaßnahme & Trade-off | Prio | MSA- / DEC- / Inventar-Ref | WP | `TASKS.md` |
| --- | --- | --- | --- | --- | --- | --- | --- |
| **T-01** | `Cargo.toml`, `src/erasure.rs:348,717`, `tests/*.rs` (12 Dateien) | `cargo fmt` rot (`G-01`); 12 separate Test-Binaries überschreiten `R-9`-Grenze (`> 5`), erhöhen Linkzeit im Workspace-CI. | `cargo fmt --all`; Integrationstests in `Cargo.toml` mit `autotests = false` auf ≤ 6 Test-Binaries bündeln. Trade-off: leicht angepasste Test-Aufrufnamen. | P1 | `docs/SPEC.md` §4 `R-9`, §8.1; Inventar `G-01` | `WP-01` | `F0.5` |
| **T-02** | `src/erasure.rs:266-319,577,664`, `src/ids.rs:58-69,170-192`, `src/refs.rs:4`, `src/witness.rs:72-86`, `src/lib.rs:62-81` | Compliance-/Ledger-Altlasten (`ErasureProfile`, `CheckpointTaintPolicy`, `ErasureStatus.ledger_index`, `LedgerCorrupt`, `GateId`, `SubjectRef`, `OperatorRef`, `DocRef`, `SagaRecord`) trotz Rückbau-Beschluss `D-34` Rev. 6. | Altlasten entfernen; schlanken Löschkern (`ErasureId`, `EraseTarget`, `ErasureState`, `Guarantee`, `AwaitLevel`, `ErasureError`, `ContextraError::Erased`, `RequestContext`, `ScanMethod`) beibehalten (`DEC-03`). | P1 | `docs/SPEC.md` §3.2 #2, §5; `D-34` Rev. 6 (`E-34`); `SPEC.md` `DEC-03` | `WP-02` | `F1.2` |
| **T-03** | `src/error.rs:125-383` (`ContextraError`), `src/error_dto.rs:107-360` | Enum-Größe ≥ 72 B (`[u8; 32]` × 2 in `WalTruncationDetected`, `String`-Payloads 24 B/48 B); `Poisoned`, `DurabilityOutcomeUnknown`, `DirSyncUnavailable` fehlen (`D-04`/`D-10`); 8 tote Alt-Varianten aktiv. | `Box<str>` (16 B) + `Box<...Detail>` (8 B) + `const assert!(size_of <= 24)`; Alt-Varianten streichen; 3 neue Varianten am Ende anhängen (`DEC-01`). Trade-off: Heap-Indirektion nur im Fehlerpfad. | P0 | `docs/SPEC.md` §4 `R-6`, §6.2; `D-10`, `D-36`; Inventar `D-04`; `SPEC.md` `DEC-01` | `WP-03` | `F1.3` |
| **T-04** | `Cargo.toml:24`, `src/error.rs:281`, `src/error_dto.rs:273`, `tests/{golden_bytes_suite,serde_roundtrips_suite}.rs` | `bincode` Dependency (`RUSTSEC-2025-0141`) blockiert `cargo deny check` (`ignore = []` Ziel). | `bincode`, `ContextraError::Bincode` und bincode-Tests entfernen (`DEC-03`). | P0 | `docs/SPEC.md` §4 `R-7`; `D-33` | `WP-03` | `F1.3` |
| **T-05** | `src/types/domain/document.rs`, `src/lib.rs` (fehlend im IST) | `contextra_types::DurabilityMode` fehlt; stattdessen divergierende Enums in `contextra-store` (`Full`/`WalNoHmac`/`MemoryOnly`) und `contextra` (`performance_profile.rs`). | Kanonisches `DurabilityMode { Synced (Default), Buffered, MemoryOnly }` in `types::domain::document` definieren und in `lib.rs` re-exportieren (`DEC-04`). | P0 | `docs/SPEC.md` §6.3 `S-04`; `D-31`; `SPEC.md` `DEC-04` | `WP-04` | `F1.3`/`F1.4` |
| **T-06** | `src/types/domain/ids.rs:34-40,89-93` | `TenantId::DEFAULT = Self(0)` kollidiert mit `TenantId::SYSTEM = Self(0)` (`INV-TENANT-1`) und divergiert von `McpServer::with_sandbox` (`TenantId(1)`). | `TenantId::DEFAULT = Self(1)` setzen, `#[deprecated]` entfernen (`DEC-02`). `TenantId::SYSTEM = Self(0)` und `try_new(0) -> Err` unverändert. | P0 | `docs/SPEC.md` §8.1; `D-37`; `SPEC.md` `DEC-02` | `WP-05` | `F3.1` |
| **T-07** | `src/types/saos.rs:160-169` (`FusionWeights::default`) | `FusionWeights::default()` setzt gleichverteilt `1/3, 1/3, 1/3` statt dokumentierter RRF-Gewichtung (`1.0 / 0.65 / 0.35`, `§7.2`), sofern dort genutzt. | In `WP-05`/`F3.1` prüfen und ggf. nur dann anpassen, wenn `FusionWeights` im RRF-Pfad normalisierte Summen `== 1.0` erfordert (sonst separate RRF-Parameter in `engine`/`rank`). | P2 | `docs/SPEC.md` §8.2 | `WP-05` | `F3.1` |

---

## §3 Crate-Kapselung, Architektur- & Invariantenvertrag

1. **Ring-0 / Klasse-B-Grenzen (`docs/SPEC.md` §3.1, `capabilities.toml:235-246`):**
   - **0 interne Abhängigkeiten** (`may_depend_on = []`), auch nicht über `[dev-dependencies]`.
   - **Strikte Verbote:** kein `tokio`, kein `std::fs`, kein `std::net`, kein `SystemTime::now()` / `Instant::now()`, kein `thread_rng()`, keine unseeded `std::collections::HashMap`/`HashSet` (`R-3`).
   - **`#![forbid(unsafe_code)]`** in `src/lib.rs:26` und `src/witness.rs:20` (`R-2`).
   - **`#![deny(dead_code)]`** (`src/lib.rs:1`) und **`#![warn(missing_docs)]`** (`src/lib.rs:27`).
2. **Zero-Panic & Fehlervertrag (`R-1`, `R-6`):**
   - Workspace-Lints (`unwrap_used`, `expect_used`, `panic`, `todo`, `unimplemented`, `unreachable`, `indexing_slicing` = `deny`) gelten in allen Nicht-Test-Modulen; alle 68 in `G-04` gezählten Stellen liegen in `#[cfg(test)]`.
   - **`size_of::<ContextraError>() <= 24`:** Per Compile-Time-Assert in `src/error.rs` garantiert (`Box<str>` = 16 B, `Box<...Detail>` = 8 B, `#[non_exhaustive]`). Neue Varianten ausschließlich am Ende anhängen; `ContextraErrorDto` (`src/error_dto.rs:107`) besitzt **keinen** `_ =>`-Wildcard-Arm, sodass jede Variantenänderung vom Compiler geprüft wird.
3. **Domänen-Invarianten (`SPEC.md` §3):**
   - **`INV-TENANT-1` (`src/types/domain/ids.rs:10,60-68`):** `TenantId::SYSTEM == Self(0)`, `TenantId::try_new(0)` ist fail-closed (`Err(InvalidInput)`). `TenantId::DEFAULT == Self(1)` (`D-37`) muss `try_new(1).is_ok()` erfüllen.
   - **`TxId`-Partitionierung (`src/types/domain/ids.rs:447-468`):** Collection-TxIds `[1, MAX_COLLECTION_SEQUENCE]` (`10^12`) sind strikt disjunkt von internen System-TxIds `[INTERNAL_BASE, u64::MAX]`.
   - **Feature-Dualität (`docid-128`):** `DocId` (`u64` vs. `u128`), `DocIdWidth::current()` und `ManifestSchemaVersion` müssen unter `--no-default-features` und `--features docid-128` fehlerfrei kompilieren und testen.
   - **Redaktion (`src/refs.rs`, `src/erasure.rs:85-105`):** `Debug` auf `TenantRef`, `CollectionRef`, `DocKey`, `EraseTarget` gibt niemals Rohbytes aus (`[REDACTED]`).
   - **Ehrliche Löschsemantik (`D-34` Rev. 6):** `Guarantee` wahrt `purged ⇒ gated` und `crypto_erased ⇒ gated`; `ContextraError::Erased` enthält keine Schlüssel-/Pfaddetails.

---

## §4 Abhängigkeitsgraph (DAG), Cross-Crate-Schnittstellen & Datei-Disjunktheit

### 4.1 Interner WP-DAG
```text
WP-01 (F0.5: fmt + autotests ≤ 6)
  │
  ▼
WP-02 (F1.2: Erasure-Entschlackung)
  │
  ▼
WP-03 (F1.3: ContextraError ≤ 24 B + bincode raus)
  │
  ▼
WP-04 (F1.3/F1.4: DurabilityMode::{Synced,Buffered,MemoryOnly})
  │
  ▼
WP-05 (F3.1: TenantId::DEFAULT = TenantId(1))
```

### 4.2 Datei-Disjunktheit & Cross-Crate-Eskalation (`AGENTS.md` §5)
- `src/lib.rs` wird sequentiell entlang `WP-02 → WP-03 → WP-04` editiert (nie parallel).
- **Pflicht-Eskalation (`./scripts/verify.sh --workspace`):** Da nahezu alle 18 Bibliotheks-Crates sowie `contextra-testkit` und `contextra-bench` direkt von `contextra-types` abhängen, erfordert **jede** Signatur-, Varianten- oder Export-Änderung (`WP-02`, `WP-03`, `WP-04`, `WP-05`) einen vollständigen Workspace-Check (`./scripts/verify.sh --workspace`) statt eines isolierten `-p contextra-types`.
- **Koordinierte Cross-Crate-Übergänge:**
  - `WP-02` (`F1.2`) ↔ `contextra-ports` (`WP-03`), `contextra-store` (`WP-E0`), `contextra-engine` (`WP-00b`), `contextra` (`WP-01`), `contextra-testkit`.
  - `WP-03` (`F1.3`) ↔ alle Aufrufer von `ContextraError`-Varianten (`contextra-store` `WalCorruption`/`ChecksumMismatch`/`WalTruncationDetected`/`Poisoned`/`DurabilityOutcomeUnknown`, `contextra-sys` `DirSyncUnavailable`, `contextra-checkpoint` `CrossDeviceLink`, `contextra-mvcc`/`store` `LimitExceeded`, `contextra-ports`/`engine`/`text`/`vector`/`graph` `CapabilityUnsupported`/`OrphanedVectorReference`/`Timeout`).
  - `WP-04` (`F1.3`/`F1.4`) ↔ `contextra-store` (`lsm/config.rs` ersetzt lokales `DurabilityMode::{Full,WalNoHmac,MemoryOnly}` durch `contextra_types::DurabilityMode`), `contextra-engine`, `contextra`.
  - `WP-05` (`F3.1`) ↔ `contextra-engine` (Legacy-Migration ungescopeter Keys nach `t:1:` beim Öffnen, `D-37`).

---

## §5 Ausführbare Arbeitspakete (`WP-xx`)

### `WP-01` — Formatierung (`G-01`) & Test-Binary-Konsolidierung (`TASKS.md: F0.5`)
- **Ziel & Referenz:** `cargo fmt` grün (`G-01`); Integrationstests von 12 Dateien auf ≤ 6 Binaries gemäß `docs/SPEC.md` §4 `R-9` konsolidieren.
- **Abhängigkeiten:** Depends on: `–` · Unblocks: `WP-02` (und `F0.5` Workspace-CI).
- **Datei-Scope:**
  - Modify: `crates/contextra-types/Cargo.toml` (`autotests = false` + `[[test]]`-Einträge), `crates/contextra-types/src/erasure.rs` (fmt), `crates/contextra-types/tests/*.rs` (in ≤ 6 konsolidierte Test-Einstiegspunkte, z. B. `types_core_suite`, `erasure_types`, `serde_and_schema_suite`, `error_and_witness_suite`, `saos_and_filter_suite`, `newtype_and_tenant_suite`).
  - Out-of-Scope: Semantische Änderungen an Typen/Varianten.
- **Anti-Patterns:** Bestehende `#[cfg(feature = "docid-128")]`- oder Oracle-Tests durch Konsolidierung still ausklammern.
- **Abnahme-Gate:** `cargo fmt -p contextra-types -- --check`, `cargo clippy -p contextra-types --all-targets -- -D warnings`, `cargo test -p contextra-types --locked`, `cargo test -p contextra-types --features docid-128 --locked`.

### `WP-02` — Erasure-Typen entschlacken (`TASKS.md: F1.2`, `D-34` Rev. 6 / `E-34`)
- **Ziel & Referenz:** Entfernung reiner Compliance-/Ledger-Typen bei Erhalt des schlanken Löschkerns (`docs/SPEC.md` §3.2 #2, §5; `SPEC.md` `DEC-03`).
- **Abhängigkeiten:** Depends on: `WP-01` (und `F1.1`, sodass `deletion_proof` bereits entfernt ist) · Unblocks: `WP-03`.
- **Datei-Scope & exakte Typänderungen:**
  - `src/erasure.rs`:
    - **Behalten:** `TargetKind`, `EraseTarget`, `ErasureReason`, `ReinsertPolicy`, `AwaitLevel`, `ErasurePolicy` (ohne `checkpoint`), `Guarantee`, `ErasureException`, `ErasureState`, `LayerState`, `LayerStatus`, `ErasureStatus` (ohne `ledger_index`), `Cursor`, `LayerProgress`, `LayerErrorKind`, `ErasureError` (ohne `LedgerCorrupt`, falls alle Ledger-Aufrufer in `store`/`ports` im selben `F1.2`-PR entfernt sind).
    - **Entfernen:** `ErasureProfile` (`:266-272`), `CheckpointTaintPolicy` (`:286-294`), Feld `pub checkpoint: CheckpointTaintPolicy` in `ErasurePolicy` (`:312`), Feld `pub ledger_index: Option<u64>` in `ErasureStatus` (`:577`), `ErasureError::LedgerCorrupt` (`:664,711,734`).
  - `src/ids.rs`:
    - **Behalten:** `ErasureId` (`:73`), `FileId` (`:118`), `StoreId` (`:144`), `Seq` (`:196`), `Timestamp` (`:212`), `TenantRef` (`:56`), `CollectionRef` (`:57`), `DocKey` (`:60`).
    - **Entfernen:** `GateId` (`:170-192`), `SubjectRef` (`:58`), `OperatorRef` (`:59`), `DocRef` (`:64-69`, hält `subject: Option<SubjectRef>`, 0 Aufrufer im Workspace).
  - `src/refs.rs:4`: `SubjectRef`, `OperatorRef`, `DocRef` aus Re-Export entfernen.
  - `src/witness.rs`: `RequestContext` und `ScanMethod` **behalten** (genutzt von `ports/src/scanner/witness.rs`, `ports/src/policy.rs`, `testkit/src/erasure_mocks.rs`); `SagaRecord` (`:72-86`, 0 Aufrufer nach `F1.1`) entfernen.
  - `src/lib.rs:55-81`: Re-Exports bereinigen (`CheckpointTaintPolicy`, `ErasureProfile`, `GateId`, `OperatorRef`, `SubjectRef`, `SagaRecord` raus); veralteten Doku-Kommentar `:22` (`contextra-db`) entfernen.
  - `tests/erasure_types.rs:252,265,417`: `ledger_index`- und Profil-Assertions bereinigen.
- **Edge-Cases:** `TargetKind::Subject` (`src/erasure.rs:32`) **behalten**, da `contextra-store/src/erasure/journal.rs:152,164` Tag `4` beim Journal-Replay dekodiert. `ContextraError::Erased` (`src/error.rs:382`) **behalten** (`StoreGate`, `D-06`).
- **Anti-Patterns:** Versehentliches Löschen von `ErasureId`, `EraseTarget`, `ErasureState`, `Guarantee`, `ScanMethod` oder `RequestContext` (bricht Löschkern / `ports`).
- **Abnahme-Gate:** `./scripts/verify.sh --workspace` (koordiniert im `F1.2`-PR mit `ports`/`store`/`engine`/`contextra`/`testkit`), `cargo test -p contextra-types --features docid-128 --locked`.

### `WP-03` — `ContextraError` ≤ 24 B (`R-6`) & `bincode`-Entfernung (`R-7`) (`TASKS.md: F1.3`)
- **Ziel & Referenz:** `size_of::<ContextraError>() <= 24`, Entfernung toter Fehlervarianten und von `bincode` (`RUSTSEC-2025-0141`), Hinzufügen der drei Durability-/Sys-Varianten (`docs/SPEC.md` §4 `R-6`, `R-7`, `SPEC.md` `DEC-01`).
- **Abhängigkeiten:** Depends on: `WP-02` · Unblocks: `WP-04` (und `F1.3` Workspace-weit).
- **Datei-Scope & exakte Typ-Signaturen:**
  - `Cargo.toml`: `bincode = { workspace = true }` (`:24`) entfernen.
  - `src/lib.rs`: `bincode` aus Doku-Kommentar (`:18`) entfernen.
  - `src/error.rs`:
    1. **Statischer Compile-Time-Assert:** `const _: () = assert!(std::mem::size_of::<ContextraError>() <= 24);`
    2. **Text-Varianten auf `Box<str>` (16 B):** `Internal(Box<str>)`, `InvalidInput(Box<str>)`, `NotFound(Box<str>)`, `PolicyViolation(Box<str>)`, `Storage(Box<str>)`, `Transaction(Box<str>)`, `Conflict(Box<str>)`, `Index(Box<str>)`, `Text(Box<str>)`, `Sandbox(Box<str>)`, `MemoryLimitExceeded(Box<str>)`, `SandboxTimeout(Box<str>)`, `Serialization(Box<str>)`, `Crypto(Box<str>)`, `ParseError(Box<str>)`, `SnapshotUnsupportedForSignal(Box<str>)`, `StaleRead(Box<str>)`, `DurabilityConfig(Box<str>)`.
    3. **Geboxte Detail-Structs (`Box<...Detail>`, 8 B):**
       - `pub struct WalCorruptionDetail { pub offset: u64, pub reason: Box<str> }` → `WalCorruption(Box<WalCorruptionDetail>)`
       - `pub struct ChecksumMismatchDetail { pub path: Box<str>, pub block_id: u64 }` → `ChecksumMismatch(Box<ChecksumMismatchDetail>)`
       - `pub struct TimeoutDetail { pub operation: Box<str>, pub timeout_ms: u64 }` → `Timeout(Box<TimeoutDetail>)`
       - `pub struct CapabilityUnsupportedDetail { pub capability: Box<str>, pub reason: Box<str> }` → `CapabilityUnsupported(Box<CapabilityUnsupportedDetail>)`
       - `pub struct LimitExceededDetail { pub limit: usize, pub context: Box<str> }` → `LimitExceeded(Box<LimitExceededDetail>)`
       - `pub struct OrphanedVectorReferenceDetail { pub doc_id: Box<str>, pub index_id: Box<str> }` → `OrphanedVectorReference(Box<OrphanedVectorReferenceDetail>)`
       - `pub struct WalTruncationDetail { pub expected_hmac: [u8; 32], pub actual_hmac: [u8; 32] }` → `WalTruncationDetected(Box<WalTruncationDetail>)`
       - `pub struct CrossDeviceLinkDetail { pub source_path: Box<str>, pub target_path: Box<str> }` → `CrossDeviceLink(Box<CrossDeviceLinkDetail>)`
       *(Hinweis: Bestehende Konstruktor-Helfer `wal_corruption`, `checksum_mismatch`, `limit_exceeded`, `orphaned_vector_reference`, `capability_unsupported`, `cross_device_link`, `wal_truncation_detected`, `invalid_input`, `durability_config`, `snapshot_unsupported_for_signal` bleiben erhalten und kapseln das Boxing; zusätzlich `timeout(op, ms)`, `poisoned(reason)`, `durability_outcome_unknown(reason)`, `dir_sync_unavailable(path)` bereitstellen.)*
    4. **Entfernte Varianten:** `Bincode`, `HnswConnectivityDegraded`, `GraphRepairFailed`, `Cluster`, `ModelLoad`, `Plugin`, `KvDeleteModeConfig`, `KvQuantization` (samt Konstruktoren `model_load`, `kv_quantization`).
    5. **Erhaltene Unit-Varianten:** `CheckpointNotFound`, `Erased` (0 B).
    6. **Neue Varianten strikt am Ende (`#[non_exhaustive]`):**
       - `Poisoned { reason: Box<str> }` (alternativ `Poisoned(Box<str>)` — gemäß `docs/SPEC.md` §4 `R-6`: `Poisoned { reason: Box<str> }`)
       - `DurabilityOutcomeUnknown { reason: Box<str> }`
       - `DirSyncUnavailable { path: Box<str> }`
    7. **Interne Anpassungen in `types`:** `src/schema.rs:91`, `src/types/domain/{ids,document,misc}.rs`, `src/types/saos.rs`, `src/erasure.rs:720-754` (`.into()` bzw. Konstruktor-Helfer statt `String`-Konstruktion); `src/error_dto.rs:107-360` (alle entfernten Varianten raus, geboxte Detail-Varianten dereferenzieren, 3 neue Varianten explizit ohne `_ =>`-Wildcard mappen).
    8. **Tests:** `bincode`-Tests in `tests/golden_bytes_suite.rs` (auf `serde_json` oder deterministisches Byte-Layout umstellen) und `tests/serde_roundtrips_suite.rs:82-104` entfernen/anpassen; `size_of::<ContextraError>() <= 24`-Test sowie Display-/DTO-Tests für `Poisoned`, `DurabilityOutcomeUnknown`, `DirSyncUnavailable` ergänzen.
- **Edge-Cases:** Auf 64-Bit muss die größte Inline-Variante (`Box<str>` = 16 B, `TransactionTimeout`/`EmbeddingDimensionMismatch`/`MemoryBudgetExceeded` = 16 B) inkl. Discriminant-Tag + Alignment ≤ 24 B bleiben (durch `const _: () = assert!(std::mem::size_of::<ContextraError>() <= 24);` verifiziert). `From<std::array::TryFromSliceError>` liefert `Self::ParseError(e.to_string().into())`.
- **Anti-Patterns:** `_ =>` Catch-All in `error_dto.rs:107`; Entfernen von `ContextraError::Erased`; ungenutzte `Box<String>` (24 B + 8 B Doppel-Indirektion statt `Box<str>` = 16 B).
- **Abnahme-Gate:** `./scripts/verify.sh --workspace` (alle Workspace-Pattern-Matches auf `WalCorruption { .. }`, `ChecksumMismatch { .. }` etc. im selben `F1.3`-PR migrieren), `cargo test -p contextra-types --features docid-128 --locked`.

### `WP-04` — Kanonisches `DurabilityMode` in `contextra-types` (`TASKS.md: F1.3`/`F1.4`, `D-31`, `S-04`)
- **Ziel & Referenz:** Bereitstellung der einzigen kanonischen `DurabilityMode`-Definition in Ring 0 (`docs/SPEC.md` §6.3 `S-04`, `D-31`, `SPEC.md` `DEC-04`), damit `contextra-store` (`F1.4`), `contextra-engine` und `contextra` ihre redundanten Enums abbauen können.
- **Abhängigkeiten:** Depends on: `WP-03` · Unblocks: `F1.4` (`contextra-store` `WP-W1`).
- **Datei-Scope & exakte Typ-Signaturen:**
  - `src/types/domain/document.rs`:
    ```rust
    /// Canonical WAL durability mode (`docs/SPEC.md` §6.3, `D-31`).
    #[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Default, serde::Serialize, serde::Deserialize)]
    #[non_exhaustive]
    pub enum DurabilityMode {
        /// WAL write + fsync per commit batch (`MFW4` CRC-32 default, `MFW3` if encrypted).
        #[default]
        Synced,
        /// WAL write without per-commit fsync (`flush()`/`close()` syncs).
        Buffered,
        /// In-memory MemTable only (no WAL file opened).
        MemoryOnly,
    }
    ```
  - `src/types/domain/mod.rs` & `src/lib.rs`: `DurabilityMode` re-exportieren (`API.md:43`).
  - `tests/`: Serde-Roundtrip- und `Default::default() == DurabilityMode::Synced`-Tests ergänzen.
- **Edge-Cases:** `#[serde(alias = "Full")]` / `#[serde(alias = "WalNoHmac")]` falls deserialisierte Konfigurationsdateien Altwerte enthalten (optional prüfen; kein Silent-Fallback bei ungültigen Strings).
- **Anti-Patterns:** Wiedereinführung von `Compliance`- oder `License`-Varianten.
- **Abnahme-Gate:** `./scripts/verify.sh --workspace`, `cargo test -p contextra-types --features docid-128 --locked`.

### `WP-05` — `TenantId::DEFAULT = TenantId(1)` (`TASKS.md: F3.1`, `D-37`, `M-01`)
- **Ziel & Referenz:** Beseitigung der Kollision `TenantId::DEFAULT == TenantId::SYSTEM == TenantId(0)` (`docs/SPEC.md` §8.1 `D-37`, `SPEC.md` `DEC-02`).
- **Abhängigkeiten:** Depends on: `WP-04` · Unblocks: `F3.1` (`contextra-engine` einheitlicher Mandanten-Keyspace `t:1:` + Legacy-Migration).
- **Datei-Scope & exakte Typänderungen:**
  - `src/types/domain/ids.rs:34-40`:
    ```rust
    pub const SYSTEM: Self = Self(0);
    pub const DEFAULT: Self = Self(1);
    ```
    (`#[deprecated]` auf `DEFAULT` entfernen; `INVALID` und `new()` unverändert oder `INVALID` belassen.)
  - `src/types/domain/ids.rs:89-93`: Prüfen, ob `impl Default for TenantId` auf `Self::DEFAULT` (`TenantId(1)`) oder `Self::SYSTEM` zeigen soll; falls bestehende System-Initialisierer `TenantId::default()` für `SYSTEM` erwarten, explizit auf `TenantId::SYSTEM` umstellen und `Default` auf `Self::DEFAULT` setzen (workspace-weit via `rg "TenantId::default"` absichern).
  - `tests/`: Assertion `assert_ne!(TenantId::DEFAULT, TenantId::SYSTEM); assert!(TenantId::try_new(TenantId::DEFAULT.as_u64()).is_ok());` ergänzen.
- **Edge-Cases:** `TenantId::try_new(0)` muss weiterhin `Err(ContextraError::InvalidInput(..))` liefern (`INV-TENANT-1`).
- **Anti-Patterns:** `TenantId::DEFAULT` ohne gleichzeitige `t:1:`-Legacy-Migration in `contextra-engine` (`F3.1`) im Bestand ausrollen.
- **Abnahme-Gate:** `./scripts/verify.sh --workspace` (koordiniert mit `F3.1`), `cargo test -p contextra-types --features docid-128 --locked`.

---

## §6 Crate-Abnahmekriterien (DoD)

- [ ] `cargo fmt -p contextra-types -- --check` und `cargo clippy -p contextra-types --all-targets -- -D warnings` grün (`0` Warnungen, `0` produktive Panics).
- [ ] `cargo test -p contextra-types --locked` und `cargo test -p contextra-types --features docid-128 --locked` vollständig grün; ≤ 6 konsolidierte Test-Binaries (`R-9`).
- [ ] Compile-Time-Assert `size_of::<ContextraError>() <= 24` aktiv und grün (`R-6`).
- [ ] `bincode` vollständig aus `Cargo.toml`, `src/` und `tests/` entfernt (`R-7`).
- [ ] `DurabilityMode` (`Synced`, `Buffered`, `MemoryOnly`) und `TenantId::DEFAULT = TenantId(1)` aktiv; Compliance-Reste aus `erasure.rs`/`ids.rs`/`refs.rs`/`witness.rs` entfernt (`D-31`, `D-34` Rev. 6, `D-37`).
- [ ] `./scripts/verify.sh --workspace` nach jedem Cross-Crate-Breaking-WP (`WP-02`–`WP-05`) grün (`AGENTS.md` §5).
- [ ] `API.md`, `SPEC.md`, `PLAN.md`, `STATUS.md` synchron (`crates/contextra-types/AGENTS.md` §3).

---

## Nachtrag Rev. 9 (2026-12-03) — Ist-Abgleich und neue Befunde

> Basis: HEAD 7cf9fa82f + uncommitteter Arbeitsbaum. Messwerte aus `evidence/bench-20261202T011303Z-b792f7f32` stammen vom älteren HEAD `b792f7f32` und sind vor einer Optimierung neu zu messen. Befunde unten sind **aus dem Code gelesen**, nicht per Test belegt; jeder beginnt mit dem roten Test. Bei Widerspruch zu den Abschnitten oben gilt für den Ist-Stand dieser Nachtrag, für Normen `docs/SPEC.md`.

### Messlage

- `types_bench` liefert keine Criterion-Daten.
- Umfang: ≈3 955 Zeilen; 19 `allow`.
- Clippy 1.89.0 (2026-12-03, `--all-targets -D warnings`): keine Fehler gemeldet.
- Tests und Zeilenabdeckung am aktuellen Stand: **offen** (Messlauf bei Redaktionsschluss nicht beendet).

### Neue Befunde

- Stichprobe per Muster-Suche ergab keinen neuen Befund. Das ist kein Fehlerfreiheitsnachweis; es fand kein vollständiges Code-Review statt.

### Messwerkzeuge

- `types_bench` reparieren (`F3.1`).

### Testergebnisse 2026-12-03 (Nachtrag)

- Lauf 2026-12-03: ohne Befund. Abdeckung Zeilen 90,2 %.
