# PLAN.md — `contextra-types`: Disjunkte Implementierungs- & Optimierungsspezifikation

> Stand: 2026-12-01 (abgeglichen mit `docs/SPEC.md` MSA v3.1, Basis `a4dfa1e79`). Entscheidungen `DEC-xx`: `SPEC.md` §1.

## 1. Schwachstellen- & Optimierungsmatrix

| ID | Komponente | IST-Schwachstelle | Maßnahme & Trade-off | Priorität | WP |
|---|---|---|---|---|---|
| F-01 | `src/erasure.rs`, `ids.rs`, `refs.rs`, `witness.rs` | 756+ LOC Erasure-Saga-Typen ohne Produktzweck (`D-34`) | Komplett entfernen (`R0.3a`) → bricht nur bereits rückzubauende Erasure-Kanten | `P1` | `WP-01` |
| F-02 | `src/error.rs` | `ContextraError` > 24 B (`String`-Payloads, inline Detail-Felder), fehlende Varianten `Poisoned`/`DurabilityOutcomeUnknown`/`DirSyncUnavailable` (`R-6`) | `Box<str>` + `Box<...Detail>` + `const assert!(size_of <= 24)` (`DEC-01`) → minimale Heap-Indirektion nur im Fehlerpfad | `P0` | `WP-02` |
| F-03 | `Cargo.toml` | `bincode` Dependency (`RUSTSEC-2025-0141`, `R-7`) + `ContextraError::Bincode` | `bincode` + `Bincode`-Variante entfernen (`R1.1`) → `cargo deny` ohne Ausnahme | `P0` | `WP-02` |
| F-04 | `src/types/domain/ids.rs` | `TenantId::DEFAULT = Self(0)` kollidiert mit `TenantId::SYSTEM` (`D-37`, `M-01`) | Auf `TenantId(1)` umstellen (`DEC-02`, `R2.4`) → konsistent mit `McpServer::with_sandbox` | `P0` | `WP-03` |
| F-05 | `Cargo.toml`, `tests/` | `clippy::derivable_impls` Drift unter neuerer Toolchain; Integrationstests nicht konsolidiert (`R-9`) | Clippy-Warnungen bereinigen, `autotests = false` (max 4–8 Binaries) | `P2` | `WP-04` |

---

## 2. Disjunkte Arbeitspakete (`WP-xx`)

### DAG (Azyklischer Abhängigkeitsgraph)
```
WP-01 (Erasure-Rückbau, R0.3a) ──> WP-02 (Error ≤ 24B + bincode raus, R1.1) ──> WP-03 (TenantId::DEFAULT = 1, R2.4) ──> WP-04 (Hygiene & Test-Konsolidierung, R-9)
```
*(Hinweis: Da `WP-01`, `WP-02`, `WP-03` unterschiedliche Dateien berühren, sind `WP-02` und `WP-03` nach `WP-01` grundsätzlich parallelisierbar, sofern `lib.rs` nicht gleichzeitig editiert wird; `WP-02` berührt `error.rs`/`error_dto.rs`/`Cargo.toml`, `WP-03` berührt `types/domain/ids.rs`.)*

### `WP-01` — Erasure-Typen rückbauen (`R0.3a` / `DEC-03`)
1. **Ziel & Referenz:** Entfernung des Erasure-Saga-Typapparats gemäß `docs/SPEC.md` §3.2 #2 (`D-34`, `DEC-03`).
2. **Scope:**
   - **Delete:** `src/erasure.rs`
   - **Modify:** `src/lib.rs` (Entfernung `pub mod erasure` und `pub use erasure::*`), `src/ids.rs` (`ErasureId`, `GateId` entfernen), `src/refs.rs` (`SubjectRef`, `OperatorRef` entfernen, falls ohne verbleibenden Aufrufer), `src/witness.rs` (Bereinigung nicht mehr genutzter Saga-Typen).
   - **Out-of-Scope:** `src/error.rs` (`Erased` wird in `WP-02` entfernt, bzw. zeitgleich mit `R0.3a`/`R1.1`), `types/domain/ids.rs`.
3. **Depends on:** – · **Unblocks:** `WP-02`.
4. **Implementierungsschritte:**
   - `src/erasure.rs` löschen; Re-Exports in `src/lib.rs` entfernen.
   - `ErasureId`/`GateId` aus `src/ids.rs` und `src/lib.rs` entfernen.
   - Betroffene Unit-Tests in `contextra-types` bereinigen.
5. **Verifikations-Gate:** `cargo test -p contextra-types --locked`, `cargo test -p contextra-types --features docid-128 --locked`, `cargo clippy -p contextra-types --all-targets -- -D warnings`.

### `WP-02` — `ContextraError` ≤ 24 B & `bincode`-Entfernung (`R1.1` / `DEC-01`, `DEC-03`)
1. **Ziel & Referenz:** `size_of::<ContextraError>() <= 24`, neue Durability-/Sys-Varianten, `bincode` entfernen (`docs/SPEC.md` §4 `R-6`, `R-7`, `DEC-01`).
2. **Scope:**
   - **Modify:** `Cargo.toml` (`bincode` entfernen), `src/error.rs`, `src/error_dto.rs` (Mapping neuer/geänderter Varianten), `src/schema.rs` (`Box<str>`/`into()` falls `String` konstruiert).
   - **Out-of-Scope:** `src/types/domain/ids.rs`, `src/erasure.rs`.
3. **Depends on:** `WP-01` · **Unblocks:** `WP-04` (und Workspace-`R1.1`).
4. **Implementierungsschritte:**
   - Alle `String`-Payloads in `ContextraError` auf `Box<str>` umstellen.
   - Mehr-Feld-Varianten (`WalCorruption`, `ChecksumMismatch`, `WalTruncationDetected`, `Timeout`, `LimitExceeded`, `CapabilityUnsupported`, `OrphanedVectorReference`, `CrossDeviceLink`) in `Box<...Detail>` auslagern.
   - Entfernen: `Bincode`, `HnswConnectivityDegraded`, `GraphRepairFailed`, `Cluster`, `ModelLoad`, `Plugin`, `KvDeleteModeConfig`, `KvQuantization`, `Erased`.
   - Am Ende anhängen: `Poisoned { reason: Box<str> }`, `DurabilityOutcomeUnknown { reason: Box<str> }`, `DirSyncUnavailable { path: Box<str> }`.
   - `const _: () = assert!(std::mem::size_of::<ContextraError>() <= 24);` hinzufügen.
   - `bincode` aus `Cargo.toml` und Tests entfernen.
5. **Verifikations-Gate:** `./scripts/verify.sh --workspace` (da `ContextraError` alle Crates betrifft), `cargo test -p contextra-types --features docid-128 --locked`.

### `WP-03` — `TenantId::DEFAULT = TenantId(1)` (`R2.4` / `DEC-02`)
1. **Ziel & Referenz:** Einheitlicher Mandanten-Keyspace (`docs/SPEC.md` §7.1 `D-37`, `DEC-02`).
2. **Scope:**
   - **Modify:** `src/types/domain/ids.rs` (`TenantId::DEFAULT = Self(1)`, Deprecation-Hinweis entfernen, `Default`-Impl prüfen).
   - **Out-of-Scope:** `src/error.rs`, `src/lib.rs`.
3. **Depends on:** `WP-01` · **Unblocks:** `WP-04` (und `R2.4` in `contextra-engine`).
4. **Implementierungsschritte:**
   - `TenantId::DEFAULT` auf `Self(1)` setzen; `#[deprecated]` entfernen.
   - Sicherstellen, dass `TenantId::SYSTEM == Self(0)` und `TenantId::try_new(0)` weiterhin `Err(InvalidInput)` liefern.
   - Unit-Test für `TenantId::DEFAULT != TenantId::SYSTEM` und `TenantId::try_new(TenantId::DEFAULT.as_u64()).is_ok()` ergänzen.
5. **Verifikations-Gate:** `cargo test -p contextra-types --locked`, `cargo check --workspace --locked`.

### `WP-04` — Test-Konsolidierung & Clippy-Hygiene (`R-9`)
1. **Ziel & Referenz:** Konsolidierung der Test-Binaries (`docs/SPEC.md` §4 `R-9`) und Clippy-Freiheit.
2. **Scope:**
   - **Modify:** `Cargo.toml` (`autotests = false` falls > 5 Integrationstest-Dateien), `tests/*.rs`, `benches/types_bench.rs`.
3. **Depends on:** `WP-02`, `WP-03` · **Unblocks:** –.
4. **Verifikations-Gate:** `./scripts/verify.sh -p contextra-types --nextest`, `cargo clippy -p contextra-types --all-targets -- -D warnings`.
