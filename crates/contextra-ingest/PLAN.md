# PLAN.md — `contextra-ingest` (Rückbau- & Migrationsspezifikation)

> Stand: 2026-12-01 · Normative Basis: `docs/SPEC.md` (MSA v3.1, §3.2 Nr. 1, §9 `R0.3`, `D-32`).
> Entscheidungen `DEC-xx` → `SPEC.md` §1 · Status → `STATUS.md`.

## 1. Schwachstellen- & Optimierungsmatrix
| ID | Komponente | IST-Schwachstelle (Beleg) | Maßnahme / Optimierung & Trade-off | Prio | MSA-Ref | WP |
|---|---|---|---|---|---|---|
| **ING-01** | Gesamtes Crate (`Cargo.toml`, `src/formats/**`) | 21.039 LOC, kompiliert nicht wegen 12 fehlender Parser-Dependencies (`lopdf`, `cfb`, `html5ever`, `calamine`, `mail-parser`), 0 Workspace-Konsumenten | Vollständige Entfernung via `git rm -r crates/contextra-ingest/` (`D-32`); Trade-off: Office-/PDF-Parsing entfällt zugunsten wartbarem Soloentwickler-Scope | P0 | §3.2 Nr. 1, `D-32`, `R0.3` | `WP-01` |
| **ING-02** | UTF-8/Markdown/Code-Chunking | Benötigte Chunking-Funktionalität ist im nicht-kompilierenden `ingest`-Crate vergraben | Schlanker UTF-8/Markdown/Code-Chunker (`<= 300 LOC`) direkt in `crates/contextra` bereitstellen (in `contextra`-Scope) | P1 | §3.2 Nr. 1, `D-32` | `WP-02` (in `contextra`) |

## 2. Abhängigkeitsgraph (DAG) & Strikte Disjunktheit
```
WP-01 (git rm -r crates/contextra-ingest/, R0.3) ──► abgeschlossen (keine Nachfolge-WPs in diesem Crate)
```
`WP-02` (interner `<= 300 LOC` Chunker) liegt vollständig im Datei-Scope von `crates/contextra` und ist dateidisjunkt zu `WP-01`.

## 3. Disjunkte Arbeitspakete (`WP-xx`)

### `WP-01` — Vollständiger Rückbau von `crates/contextra-ingest/` (`R0.3` / `D-32`)
1. **Ziel & DEC:** `DEC-01` (`docs/SPEC.md` §3.2, `D-32`). Entfernung des nicht-kompilierenden Alt-Crates ohne Workspace-Konsumenten.
2. **Scope:**
   - Delete: `crates/contextra-ingest/**` (`git rm -r crates/contextra-ingest/`).
   - Verify: Root-`Cargo.toml`, `capabilities.toml`, `deny.toml` auf etwaige verbliebene Referenzen auf `contextra-ingest` prüfen.
   - Out-of-Scope: Implementierung des neuen UTF-8/Markdown/Code-Chunkers in `crates/contextra` (separates `WP` in `crates/contextra`).
3. **Abhängigkeiten:** Depends on: `R0.2` · Unblocks: `R1.1` (sauberer Workspace ohne toten Code).
4. **Implementierungsschritte:**
   - Per `rg "contextra-ingest"` prüfen, dass keine aktiven Crates oder Scripts (`tools/`, `.github/`) auf `crates/contextra-ingest` verweisen.
   - `git rm -r crates/contextra-ingest/` ausführen.
   - Etwaige verwaiste Lockfile-/Workflow-Einträge bereinigen.
5. **Verifikations-Gate:**
   - `cargo fmt --all --check`
   - `cargo clippy --workspace --all-targets -- -D warnings`
   - `cargo test --workspace --locked`
   - `cargo deny check`
