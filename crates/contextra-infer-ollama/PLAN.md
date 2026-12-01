# PLAN.md — `contextra-infer-ollama` (Disjunkte Implementierungs- & Optimierungsspezifikation)

> Stand: 2026-12-01 · Normative Basis: `docs/SPEC.md` (MSA v3.1, §3.1, §7.6, §9 `R3.1`, `D-32`).
> Entscheidungen `DEC-xx` → `SPEC.md` §1 · Status → `STATUS.md`.

## 1. Schwachstellen- & Optimierungsmatrix
| ID | Komponente | IST-Schwachstelle (Beleg) | Maßnahme / Optimierung & Trade-off | Prio | MSA-Ref | WP |
|---|---|---|---|---|---|---|
| **OLL-01** | Workspace- & `capabilities.toml`-Integration (`Cargo.toml`) | Crate fehlt in Root-`Cargo.toml` `members` und `capabilities.toml`; `futures-util` nicht workspace-konsistent (`client`-Feature) | Aufnahme in `members` (exkl. `default-members` für Offline-CI) & `capabilities.toml` (Ring 2, Klasse A), `futures-util`-Fix (`R3.1`) | P0 | §3.1, §9 `R3.1`, `D-32` | `WP-01` |
| **OLL-02** | `ContextraError`-Mapping (`src/error.rs:50-72`) | `From<OllamaError> for ContextraError` konstruiert `String`-Varianten; bricht bei `R-6` (`Box<str>` ≤ 24 B) | Anpassung der `From`-Implementierung auf `Box<str>` nach Landung von `R1.1` in `contextra-types` | P1 | §4 `R-6`, `R1.1` | `WP-02` |
| **OLL-03** | `EndpointPolicy` (`Cargo.toml` / `client/policy.rs`) | Im `#[cfg(not(feature = "client"))]`-Fallback (`client/config.rs:3-7`) fehlt `allowed_remote_hosts`/`allowed_unix_sockets` gegenüber der vollen `EndpointPolicy` | Einheitliche `EndpointPolicy`-Definition unabhängig vom `client`-Feature (oder `EndpointPolicy` nach `client/config.rs` ziehen) | P2 | – | `WP-03` |
| **OLL-04** | `OllamaEmbedder` (`src/embedding.rs`) | `#[allow(dead_code)]` / `concurrency`-Feld in `OllamaEmbedder` wird bei `embed_batch` noch nicht zur Chunking-/Parallelitätsbegrenzung gegen `OllamaClient` genutzt | Batch-Splitting nach `MAX_BATCH_SIZE` / `concurrency` absichern und mit Mock-HTTP-Tests abdecken | P2 | §7.6 | `WP-03` |

## 2. Abhängigkeitsgraph (DAG) & Strikte Disjunktheit
```
WP-01 (Workspace, capabilities.toml, futures-util-Fix, R3.1) ──► WP-02 (R-6 Error-Sync nach R1.1)
                                                             └──► WP-03 (Policy-Parity & Batch-Tests)
```
`WP-02` berührt ausschließlich `src/error.rs`, `WP-03` berührt `src/client/config.rs`, `src/client/policy.rs`, `src/embedding.rs` — strikt disjunkt.

## 3. Disjunkte Arbeitspakete (`WP-xx`)

### `WP-01` — Workspace-, `capabilities.toml`-Integration & `futures-util`-Fix (`R3.1`)
1. **Ziel & DEC:** `DEC-02` (`docs/SPEC.md` §3.1, §9 `R3.1`). `contextra-infer-ollama` sauber in den Workspace und die Architektur-Gates (`tests/arch`) aufnehmen.
2. **Scope:**
   - Modify: `crates/contextra-infer-ollama/Cargo.toml` (`futures-util`-Abhängigkeit bereinigen), Root-`Cargo.toml` (`members` + `[workspace.dependencies]`), `capabilities.toml` (`[crates.contextra-infer-ollama]`).
   - Out-of-Scope: `contextra-mcp`-Verdrahtung (eigenes WP in `crates/contextra-mcp`).
3. **Abhängigkeiten:** Depends on: `R2.4` · Unblocks: `contextra-mcp` (`R3.1`), `WP-02`, `WP-03`.
4. **Implementierungsschritte:**
   - `futures-util` in `crates/contextra-infer-ollama/Cargo.toml` an Workspace-Version angleichen (oder über `futures` ohne doppelte Stream-Deps abbilden, falls `futures-util` bereits im Workspace liegt).
   - Crate in Root-`Cargo.toml` `members` und `[workspace.dependencies]` eintragen (`default-members` exkludiert wegen optionalem Live-Ollama).
   - `[crates.contextra-infer-ollama]` in `capabilities.toml` (`klasse = 'A'`, `ring = 'Ring 2'`, `may_depend_on = ['contextra-ports', 'contextra-types']`, `unsafe_island = false`) ergänzen.
5. **Verifikations-Gate:**
   - `cargo check -p contextra-infer-ollama --no-default-features --locked`
   - `cargo test -p contextra-infer-ollama --all-features --locked`
   - `cargo clippy -p contextra-infer-ollama --all-targets --all-features -- -D warnings`
   - `cargo test -p arch` (Layering- & `capabilities.toml`-Gate)

### `WP-02` — `ContextraError`-Shrink-Sync (`R-6` / `R1.1`)
1. **Ziel & DEC:** `DEC-05` (`docs/SPEC.md` §4 `R-6`).
2. **Scope:** Modify: `crates/contextra-infer-ollama/src/error.rs`. Out-of-Scope: `OllamaError` selbst (bleibt `#[non_exhaustive]` Lokal-Enum).
3. **Abhängigkeiten:** Depends on: `WP-01` und `R1.1` (`contextra-types` `Box<str>`).
4. **Implementierungsschritte:** `From<OllamaError> for contextra_types::ContextraError` auf `.into()` (`Box<str>`) umstellen; Gegenrichtung `From<ContextraError> for OllamaError` prüfen.
5. **Verifikations-Gate:** `cargo test -p contextra-infer-ollama --features client,ports-compat --locked`.

### `WP-03` — `EndpointPolicy`-Feature-Parität & Batch-Absicherung
1. **Ziel & DEC:** `DEC-03`.
2. **Scope:** Modify: `crates/contextra-infer-ollama/src/client/config.rs`, `src/client/policy.rs`, `src/embedding.rs`.
3. **Abhängigkeiten:** Depends on: `WP-01`.
4. **Implementierungsschritte:**
   - `EndpointPolicy`-Struct auch ohne `client`-Feature mit identischen Feldern (`allow_remote`, `allowed_remote_hosts`, `allowed_unix_sockets`) bereitstellen (nur `check_endpoint` bleibt hinter `client`/`Url`).
   - Batch-Chunking/Concurrency-Verhalten in `OllamaEmbedder::embed_batch` gegen `MAX_BATCH_SIZE` testen.
5. **Verifikations-Gate:**
   - `cargo test -p contextra-infer-ollama --no-default-features --locked`
   - `cargo test -p contextra-infer-ollama --all-features --locked`
