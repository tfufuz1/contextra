# PLAN.md — `contextra` (Implementierung & Konsolidierung)

> Stand: 2026-12-01 · Normbasis: `docs/SPEC.md` (MSA v3.1, §3.2, §7.6, §9 `R0`–`R3`) · Entscheidungen: `SPEC.md` §1 (`DEC-01`…`DEC-06`) · Live: `STATUS.md`.
> Regel: Ein `WP` = ein PR; zuerst roter Test, dann Fix; Disjunktheit über Dateibesitz-Tabelle (§2).

## 1. Schwachstellen- und Optimierungsmatrix

| ID | Komponente | IST-Schwachstelle | Maßnahme & Trade-off | Prio | DEC | WP |
|---|---|---|---|---|---|---|
| S-01 | `collection_profile.rs`, `performance_profile.rs`, `builder.rs`, `lib.rs` | Tote `LicenseGate`/`FeatureRing`/`PerformanceProfile`/`DeploymentTier`- und `Erasure*`-Re-Exports widersprechen `D-31`/`D-34`; doppelter `DurabilityMode` | Module & Alt-Re-Exports entfernen; `DurabilityMode` aus `contextra_types` nutzen | **P0** | 02, 03 | WP-01 |
| S-02 | `Cargo.toml`, `lib.rs`, `builder.rs`, `agent_memory.rs`, `query_rewriter.rs` | Hängt an `contextra-db` statt direkt an `contextra-engine` (`D-28`); `uuid` in `Cargo.toml` ungenutzt | Umhängen auf `contextra-engine`; `QueryRewriter` sauber verorten; `uuid` entfernen | **P1** | 01, 06 | WP-02 |
| S-03 | *(fehlend)* / `crates/contextra-ingest/` | `contextra-ingest` kompiliert nicht und wird gelöscht (`D-32`) | Schlanken UTF-8/Markdown/Code-Chunker (≤ 300 LOC) direkt in `src/chunker.rs` bereitstellen | **P1** | 04 | WP-03 |
| S-04 | `query_rewriter.rs`, `boot.rs` | `#[allow(clippy::disallowed_types)] HashSet` in `query_rewriter.rs:31`; `boot.rs` erwähnt `B7Saga`/`License` | `BTreeSet` nutzen (`R-3`); `boot.rs`-Kommentare/Phasen auf MSA v3.1 bereinigen | **P2** | 05, 06 | WP-01, WP-02 |
| S-05 | `tests/` + `crates/contextra-db/tests/` | Erhaltenswerte Integrationstests liegen noch in `contextra-db/tests/` | Migration & Konsolidierung auf max. 4–8 Test-Binaries (`R-9`, `D-28`) | **P1** | 01 | WP-04 |

## 2. Dateibesitz und DAG (Disjunktheit)

| WP | Global-Phase | Create | Modify | Delete | Depends on |
|---|---|---|---|---|---|
| **WP-01** | R0.2 / R0.3 | – | `src/lib.rs`, `src/builder.rs`, `src/boot.rs` | `src/collection_profile.rs`, `src/performance_profile.rs` | – |
| **WP-02** | R2.4 (`D-28`) | – | `Cargo.toml`, `src/lib.rs`, `src/builder.rs`, `src/agent_memory.rs`, `src/query_rewriter.rs` | – | WP-01 |
| **WP-03** | R0.3 / R2.4 (`D-32`) | `src/chunker.rs` | `src/lib.rs` | – | WP-02 |
| **WP-04** | R2.4 (`D-28`, `R-9`) | `tests/` (konsolidierte Test-Binaries aus `contextra-db/tests/`) | `Cargo.toml` (`autotests = false` falls > 5 Binaries) | – | WP-02 |

**DAG:** `WP-01 → WP-02 → {WP-03, WP-04}`.

## 3. Arbeitspakete

### WP-01 Rückbau `LicenseGate`, Profile & Erasure-Re-Exports (`R0.2`/`R0.3`)
1. **Ziel & DEC:** Entfernt `PerformanceProfile`, `CollectionProfile`, `DeploymentTier`, `with_license_gate` und `Erasure*`-Re-Exports (`DEC-02`, `DEC-03`, `D-31`, `D-34`).
2. **Scope:** Delete `src/collection_profile.rs`, `src/performance_profile.rs`; Modify `src/lib.rs`, `src/builder.rs`, `src/boot.rs`. Out-of-Scope: `contextra-db`-Umstellung (`WP-02`).
3. **Depends on:** –. **Unblocks:** WP-02.
4. **Gate:** `cargo test -p contextra --locked`, `cargo clippy -p contextra --all-targets -- -D warnings`, `<= 20 pub fn` in `src/lib.rs`.

### WP-02 Direktanbindung an `contextra-engine` (`R2.4`, `D-28`)
1. **Ziel & DEC:** Ersetzt `contextra-db` durch `contextra-engine`; bereinigt `uuid` und `HashSet` (`DEC-01`, `DEC-06`).
2. **Scope:** Modify `Cargo.toml`, `src/lib.rs`, `src/builder.rs`, `src/agent_memory.rs`, `src/query_rewriter.rs`.
3. **Depends on:** WP-01. **Unblocks:** WP-03, WP-04.
4. **Gate:** `cargo check --workspace --locked`, `cargo test -p contextra --locked`, `rg 'contextra_db' crates/contextra/` = 0.

### WP-03 Interner UTF-8/Markdown/Code-Chunker (`D-32`)
1. **Ziel & DEC:** Schlanker Chunker ≤ 300 LOC direkt in `contextra` (`DEC-04`, `D-32`).
2. **Scope:** Create `src/chunker.rs`; Modify `src/lib.rs` (`pub mod chunker;`).
3. **Depends on:** WP-02. **Unblocks:** –.
4. **Gate:** Unit-Tests für UTF-8-Mehrbyte-Zeichen, Markdown-Header, Code-Fences, 0 Panics/Slice-Indexierung; `wc -l src/chunker.rs <= 300`.

### WP-04 Integrationstest-Migration & Konsolidierung (`R2.4`, `R-9`)
1. **Ziel & DEC:** Übernimmt erhaltenswerte Tests aus `contextra-db/tests/` konsolidiert nach `crates/contextra/tests/` (`DEC-01`, `R-9`).
2. **Scope:** Create konsolidierte Test-Binaries unter `tests/` (max. 4–8 Binaries); Modify `Cargo.toml` (`autotests = false` falls nötig).
3. **Depends on:** WP-02. **Unblocks:** –.
4. **Gate:** `cargo test -p contextra --all-features --locked` grün; `tests/arch` Layering-Gate grün.

## 4. Definition of Done (Crate-Ebene)
1. Alle `WP-01…WP-04` `DONE`; keine Abhängigkeit mehr auf `contextra-db`, keine `LicenseGate`/`PerformanceProfile`/`Erasure`-Reste.
2. `<= 20 pub fn` in `src/lib.rs`, `src/chunker.rs <= 300 LOC`.
3. `cargo fmt --all --check`, `cargo clippy -p contextra --all-targets -- -D warnings`, `cargo test -p contextra --all-features --locked` grün; `API.md`, `SPEC.md`, `PLAN.md`, `STATUS.md` synchron.
