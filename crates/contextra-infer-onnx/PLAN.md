# PLAN.md — `contextra-infer-onnx` (Disjunkte Implementierungs- & Optimierungsspezifikation)

> Stand: 2026-12-01 · Normative Basis: `docs/SPEC.md` (MSA v3.1, §3.1, §7.6, §9 `R3.1`, `D-32`).
> Entscheidungen `DEC-xx` → `SPEC.md` §1 · Status → `STATUS.md`.

## 1. Schwachstellen- & Optimierungsmatrix
| ID | Komponente | IST-Schwachstelle (Beleg) | Maßnahme / Optimierung & Trade-off | Prio | MSA-Ref | WP |
|---|---|---|---|---|---|---|
| **INF-01** | Workspace, `capabilities.toml` & `ports-compat` (`Cargo.toml`) | Crate fehlt in Root-`Cargo.toml` `members` und `capabilities.toml`; kein `ports-compat` (`EmbeddingProvider`) für `contextra-mcp` | Aufnahme in `members` (exkl. `default-members`) & `capabilities.toml` (Ring 2, Klasse A), optionales `ports-compat`-Feature (`R3.1`) | P0 | §3.1, §9 `R3.1`, `D-32` | `WP-01` |
| **INF-02** | `verify_path_safety` (`src/config.rs:71-88`) | Prüft nur `Component::ParentDir` (`..`); absolute `user_path` außerhalb `base` werden unverändert akzeptiert | Absolute Pfade außerhalb `base` ablehnen (`starts_with(base)` / kanonische Pfadprüfung) + Security-Unit-Tests | P0 | – | `WP-02` |
| **INF-03** | `OnnxEmbedder` / `OnnxReranker` (`embedder.rs`, `reranker/mod.rs`) | Einzelner `Mutex<Session>` serialisiert alle parallelen Aufrufer; `seq_len` nutzt nur `encodings.first()` statt `max` über den Batch | Session-Pool (konfigurierbare Pool-Größe oder `Mutex`-Round-Robin) prüfen; Batch-`seq_len` auf `max` über alle Encodings korrigieren | P1 | §7.6 | `WP-03` |
| **INF-04** | Tote Features (`Cargo.toml:21-23`) | `inspect`, `experimental`, `download = ["dep:reqwest"]` haben 0 Nutzung in `src/` | Ungenutzte Features und `reqwest`-Dep entfernen (reduziert Dependency-Baum) | P2 | §4 `R-7` | `WP-01` |

## 2. Abhängigkeitsgraph (DAG) & Strikte Disjunktheit
```
WP-01 (Workspace, capabilities.toml, ports-compat, Feature-Cleanup, R3.1) ──┬─► WP-02 (verify_path_safety Fix)
                                                                           └─► WP-03 (Batch seq_len & Session-Concurrency)
```
`WP-02` berührt nur `src/config.rs`; `WP-03` berührt `src/embedder.rs` und `src/reranker/mod.rs` — strikt disjunkt.

## 3. Disjunkte Arbeitspakete (`WP-xx`)

### `WP-01` — Workspace-, `capabilities.toml`-Integration & `ports-compat` (`R3.1`)
1. **Ziel & DEC:** `DEC-02`, `DEC-05` (`docs/SPEC.md` §3.1, §9 `R3.1`).
2. **Scope:**
   - Modify: `crates/contextra-infer-onnx/Cargo.toml` (`ports-compat` ergänzen; `download`/`inspect`/`experimental`/`reqwest` entfernen), Root-`Cargo.toml` (`members` + `[workspace.dependencies]`), `capabilities.toml` (`[crates.contextra-infer-onnx]`), `src/embedder.rs` / `src/error.rs` (optionales `impl EmbeddingProvider` hinter `ports-compat`).
   - Out-of-Scope: `contextra-mcp`-Verdrahtung (eigenes WP in `crates/contextra-mcp`).
3. **Abhängigkeiten:** Depends on: `R2.4` · Unblocks: `contextra-mcp` (`R3.1`), `WP-02`, `WP-03`.
4. **Implementierungsschritte:**
   - `ports-compat = ["dep:contextra-ports", "dep:contextra-types"]` in `Cargo.toml` ergänzen; tote Features `download`, `inspect`, `experimental` und `reqwest` entfernen.
   - Crate in Root-`Cargo.toml` `members` + `[workspace.dependencies]` sowie `capabilities.toml` (`klasse = 'A'`, `ring = 'Ring 2'`, `may_depend_on = ['contextra-ports', 'contextra-types']`) eintragen.
   - `#[cfg(feature = "ports-compat")] impl contextra_ports::EmbeddingProvider for OnnxEmbedder` (via `spawn_blocking` oder synchronem Adapter gemäß `EmbeddingProvider`-Signatur) ergänzen.
5. **Verifikations-Gate:**
   - `cargo test -p contextra-infer-onnx --no-default-features --locked`
   - `cargo clippy -p contextra-infer-onnx --all-targets -- -D warnings`
   - `cargo test -p arch`

### `WP-02` — `verify_path_safety` Härtung gegen absolute Pfade
1. **Ziel & DEC:** `DEC-04`.
2. **Scope:** Modify: `crates/contextra-infer-onnx/src/config.rs`.
3. **Abhängigkeiten:** Depends on: `WP-01`.
4. **Implementierungsschritte:**
   - In `verify_path_safety(base, user_path)`: `user_path.is_absolute()` nur zulassen, wenn `user_path.starts_with(base)` (bzw. nach Normalisierung); ansonsten `Err(Error::SecurityViolation(...))`.
   - Unit-Tests für `..`, relative Pfade und externe absolute Pfade (`/etc/passwd`) ergänzen.
5. **Verifikations-Gate:** `cargo test -p contextra-infer-onnx --no-default-features --locked`.

### `WP-03` — Batch-`seq_len`-Fix & Session-Concurrency
1. **Ziel & DEC:** `DEC-03`.
2. **Scope:** Modify: `crates/contextra-infer-onnx/src/embedder.rs`, `src/reranker/mod.rs`.
3. **Abhängigkeiten:** Depends on: `WP-01`.
4. **Implementierungsschritte:**
   - `seq_len` in `embed_batch` und `score` als `encodings.iter().map(|e| e.get_ids().len()).max().unwrap_or(0).min(max_len)` berechnen (verhindert Abschneiden längerer Texte nach einem kurzen ersten Text im Batch).
   - Padding-Verhalten in `attention_mask` (`0` für Pad-Positionen) mit Unit-/Property-Tests absichern.
5. **Verifikations-Gate:** `cargo test -p contextra-infer-onnx --all-features --locked` (in CI mit `onnx`-Feature).
