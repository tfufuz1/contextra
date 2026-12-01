# `contextra-durable-fs` — Disjunkte Implementierungs- & Optimierungsspezifikation (`PLAN.md`)

> **STATUS: DECOMMISSIONING (`D-27`, `WP R0.2`)**
> Normative Basis: [`docs/SPEC.md`](../../docs/SPEC.md) (MSA v3.1, §3.2 Nr. 1, §9 `R0.2`) · Stand: 2026-12-01

## 1. Schwachstellen- & Optimierungsmatrix

| Komponente | IST-Schwachstelle | Konkrete Maßnahme & Trade-off | Priorität |
| --- | --- | --- | --- |
| Gesamtes Crate (`3.174 LOC`) | **Redundantes totes Crate (`D-27`):** `0` Workspace-Abhängige; OS-Primitiven werden parallel in `contextra-sys` gepflegt; `lib.rs:1` umgeht Workspace-Lints (`disallowed_types`/`methods`). | Vollständig per `git rm -r crates/contextra-durable-fs/` in `WP R0.2` entfernen; `contextra-sys` als alleinige OS-Basis (`WP R1.1`). | **P0** |
| `scrub.rs` | Altlast des gestrichenen Erasure-Apparats (`D-34`). | Mit dem Crate in `WP R0.2` ersatzlos löschen. | **P0** |
| `capabilities.toml` & Root-`Cargo.toml` | Führen `contextra-durable-fs` noch als aktiven Workspace-Member. | Eintrag in `capabilities.toml` und `Cargo.toml` synchron mit der Löschung in `WP R0.2` entfernen. | **P0** |

---

## 2. Disjunkte Arbeitspakete (`WP-DFS-xx`)

### `WP-DFS-01`: Vollständiger Rückbau von `contextra-durable-fs` (`WP R0.2`, `D-27`)
1. **Ziel & Referenzierte `DEC-xx`:** `DEC-DFS-01`, `DEC-DFS-02`, `DEC-DFS-03` — Entfernung des ungenutzten Crates ohne Funktionsverlust (Funktionalität liegt bzw. wird in `contextra-sys` in `R1.1` konsolidiert).
2. **Exakter Scope:**
   - **Delete:** `crates/contextra-durable-fs/` (komplettes Verzeichnis inkl. `src/`, `tests/`, `benches/`, `Cargo.toml`, Doku).
   - **Modify:** Root-`Cargo.toml` (`members` bereinigen), `capabilities.toml` (`[crates.contextra-durable-fs]` entfernen), `Cargo.lock` (via `cargo check --workspace` aktualisieren).
   - **Out-of-Scope:** Implementierung von `DirLock`, `write_atomic`, `sync_dir` in `contextra-sys` (erfolgt in `WP R1.1`).
3. **Abhängigkeiten:**
   - `Depends on`: – (bereits `0` Abhängige im Workspace).
   - `Unblocks`: `WP R1.1` (saubere Einzelverantwortung in `contextra-sys`), reduzierte Workspace-CI-Laufzeit.
4. **Implementierungsschritte:**
   1. Per `rg "contextra[-_]durable[-_]fs"` sicherstellen, dass keine versteckten Referenzen in `Cargo.toml`, Workflows oder Tests verblieben sind.
   2. `git rm -r crates/contextra-durable-fs/`.
   3. Root-`Cargo.toml` und `capabilities.toml` aktualisieren.
5. **Verifikations-Gate:**
   - `cargo clippy --workspace --all-targets -- -D warnings`
   - `cargo test --workspace --locked` (inkl. `tests/arch` Layering-Gate gegen `capabilities.toml`).
