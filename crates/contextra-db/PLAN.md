# PLAN.md — `contextra-db` (Migrations- & Rückbauplan `D-28`)

> Stand: 2026-12-01 · Normbasis: `docs/SPEC.md` (MSA v3.1, §3.2, §9 `R2.4`, `D-28`) · Entscheidungen: `SPEC.md` §1 (`DEC-01`…`DEC-03`) · Live: `STATUS.md`.

## 1. Schwachstellen- und Optimierungsmatrix

| ID | Komponente | IST-Schwachstelle | Maßnahme & Trade-off | Prio | DEC | WP |
|---|---|---|---|---|---|---|
| S-01 | `src/lib.rs` | Unnötige Ring-3-Zwischenschicht (2.089 LOC Shim zwischen `contextra-engine` und `contextra`) | Crate auflösen (`D-28`); `contextra` & `contextra-bench` direkt auf `contextra-engine` | **P1** | 01 | WP-02, WP-03 |
| S-02 | `homeostat.rs`, `pid_latency_controller.rs`, `multistep.rs`, `volatile_vault.rs` | Tote/unverdrahtete Adaptions- & Vault-Module + überbreite `Cargo.toml`-Deps | Mit Crate entfernen; `QueryRewriter` sauber nach `contextra` bzw. `contextra-ports` umziehen | **P1** | 02 | WP-02, WP-03 |
| S-03 | `tests/` (~45 Dateien), `examples/` | Viele Test-Binaries erhöhen Build-Zeit; Alt-Tests zu `diskann`/`erasure`/`volatile_vault` | Erhaltenswerte Tests nach `crates/contextra/tests/` konsolidieren (`R-9`), Rest löschen | **P1** | 03 | WP-01 |

## 2. Dateibesitz und DAG (Disjunktheit)

| WP | Global-Phase | Create | Modify | Delete | Depends on |
|---|---|---|---|---|---|
| **WP-01** | R2.4 | `ext:crates/contextra/tests/` (konsolidierte Test-Binaries) | – | – | – |
| **WP-02** | R2.4 | – | `ext:crates/contextra/Cargo.toml`, `ext:crates/contextra/src/{lib,builder,agent_memory,query_rewriter}.rs`, `ext:crates/contextra-bench/Cargo.toml` | – | WP-01 |
| **WP-03** | R2.4 | – | `ext:Cargo.toml` (Root `members`), `ext:capabilities.toml` | `crates/contextra-db/*` (komplettes Verzeichnis via `git rm -r`) | WP-01, WP-02 |

**DAG:** `WP-01 → WP-02 → WP-03`.

## 3. Arbeitspakete

### WP-01 Test-Triage & Migration nach `crates/contextra/tests/`
1. **Ziel & DEC:** Erhaltenswerte Integrationstests sichern vor Crate-Löschung (`DEC-03`, `D-28`, `R-9`).
2. **Scope:** Sichtung von `crates/contextra-db/tests/*`; Übernahme der Kern-Tests (Hybrid-Suche, Collection-Lifecycle, Tenant-Isolation) in konsolidierte Binaries unter `crates/contextra/tests/` (max. 4–8 Binaries). Out-of-Scope: `erasure`, `diskann`, `volatile_vault`, `homeostat`, `pid_latency_controller`.
3. **Depends on:** –. **Unblocks:** WP-02, WP-03.
4. **Gate:** `cargo test -p contextra --locked` mit migrierten Tests grün.

### WP-02 Konsumenten direkt auf `contextra-engine` umhängen
1. **Ziel & DEC:** Direkte Abhängigkeit `contextra` → `contextra-engine` und `contextra-bench` → `contextra-engine` (`DEC-01`, `DEC-02`).
2. **Scope:** `contextra/Cargo.toml` (`contextra-db` → `contextra-engine`), Imports in `contextra/src/*.rs` (`contextra_db::` → `contextra_engine::` / `contextra_ports::`), `QueryRewriter`-Trait in `contextra/src/query_rewriter.rs` (oder `contextra-ports`) eigenständig definieren, `contextra-bench/Cargo.toml` umstellen.
3. **Depends on:** WP-01. **Unblocks:** WP-03.
4. **Gate:** `cargo check --workspace --locked` ohne `contextra-db`-Nutzung außerhalb von `crates/contextra-db/`.

### WP-03 `crates/contextra-db/` entfernen (`git rm -r`)
1. **Ziel & DEC:** Vollständige Entfernung des Crates (`DEC-01`, `D-28`).
2. **Scope:** `git rm -r crates/contextra-db/`, Eintrag aus Root-`Cargo.toml` und `capabilities.toml` entfernen, `tests/arch` Layering-Gate prüfen.
3. **Depends on:** WP-01, WP-02. **Unblocks:** –.
4. **Gate:** `cargo fmt --all --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo test --workspace --locked` (inkl. `tests/arch`) grün.

## 4. Definition of Done (Crate-Ebene)
`crates/contextra-db/` ist rückstandsfrei entfernt, alle erhaltenswerten Tests laufen grün unter `crates/contextra/tests/`, und `cargo test --workspace --locked` ist grün.
