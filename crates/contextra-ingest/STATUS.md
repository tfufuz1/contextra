# STATUS.md — `contextra-ingest` (Live-Board)

> Stand: 2026-12-01 · HEAD: `7c4f50b80` · Normative Basis: [`docs/SPEC.md`](../../docs/SPEC.md) (MSA v3.2, `E-34`), [`docs/ENTSCHEIDUNGEN.md`](../../docs/ENTSCHEIDUNGEN.md) (Rev. 6, `D-32`), [`TASKS.md`](../../TASKS.md) · **STATUS: DECOMMISSIONING / AUFLÖSUNG**

---

## 1. Gesamtstand

| Feld | Wert |
|---|---|
| Phase | **DECOMMISSIONING (`R0.3b` / `D-32` / `B-04`)** — Crate nicht-kompilierend, zur vollständigen Löschung in `WP R0.3b` freigegeben |
| Basis-HEAD | `7c4f50b80` (MSA v3.2, `E-34`) |
| Verifizierte LOC | `21.039` `src/` + `8.269` `tests/` + `484` `benches/examples/fuzz` = **29.792 Rust-LOC** (142 Dateien) |
| Build-/Test-Status | **Kompiliert nicht (`B-04`)** — 12+ fehlende Parser-Dependencies in Root-`Cargo.toml`; nicht in `members`/`capabilities.toml` |
| Workspace-Abhängige | **0** außerhalb `crates/contextra-ingest/**` |
| Aktive Blocker | Bewusst ungefixt (`B-04`) — wird in `R0.3b` per `git rm -r` aufgelöst (wartet auf `R0.2`) |

---

## 2. Work-Package-Board (1:1 synchron zu `PLAN.md`)

| WP-ID | TASKS-Ref | Titel | Status | Owner/Lock | Scope | Abhängigkeiten | Nächster Schritt |
|---|---|---|---|---|---|---|---|
| **WP-ING-01** | `R0.3b` | Vollständiger Rückbau von `crates/contextra-ingest/` (`D-32`, `B-04`) | `TODO` | – | `crates/contextra-ingest/**` (del) | `R0.2` | `rg`-Check (`0` Treffer), `git rm -r crates/contextra-ingest/` & `./scripts/verify.sh --workspace --nextest` |

---

## 3. Handoffs an Ziel-Crates

- **→ `crates/contextra` (`WP-03` in `crates/contextra/PLAN.md`, `D-32`):** Implementiert den schlanken, deterministischen UTF-8-/Markdown-/Code-Chunker (`<= 300 LOC`, ohne externe Parser-Deps, 0 Panics / keine Slice-Indexierung) direkt in `crates/contextra/src/chunker.rs`.
- **→ `crates/contextra-ingest` (intern):** **Keine** Build-Fixes, Dependency-Ergänzungen oder Refactorings mehr in diesem Crate vornehmen; vollständige Löschung in `R0.3b`.
