# STATUS.md — `contextra-infer-ollama` (Live-Board)

> Stand: 2026-12-01 · Normative Basis: `docs/SPEC.md` (MSA v3.1, §3.1, §9 `R3.1`, `D-32`, HEAD `a4dfa1e79`).
> Pflege-Regeln → `AGENTS.md`.

## 1. Gesamtstand
- **Phase:** Klasse-A-Adapter implementiert (`client`, `ports-compat`); Workspace- & `capabilities.toml`-Aufnahme in `R3.1` ausstehend.
- **Letzter verifizierter Build-/Test-Stand:** Statisch gegen `docs/SPEC.md` (MSA v3.1) geprüft; kein neuer Cargo-Lauf in dieser Revision (Crate ist noch nicht in Root-`Cargo.toml` `members`).
- **Aktive Blocker:** Aufnahme in Root-`Cargo.toml`, `capabilities.toml` & `futures-util`-Fix (`WP-01` / `R3.1`); `ContextraError`-Sync (`WP-02`) wartet auf `R1.1`.

## 2. Work-Package-Board
| WP-ID | Titel | Status | Owner/Lock | Berührte Dateien (Kurz) | Abhängigkeiten | Nächster Schritt |
|---|---|---|---|---|---|---|
| `WP-01` | Workspace, `capabilities.toml` & `futures-util`-Fix (`R3.1`) | **TODO** | – | `Cargo.toml` (Crate & Root), `capabilities.toml` | `R2.4` | In `R3.1` aufnehmen & `cargo test --all-features` prüfen |
| `WP-02` | `ContextraError`-Shrink-Sync (`R-6`) | **TODO** | – | `src/error.rs` | `WP-01`, `R1.1` | Wartet auf `R1.1` (`Box<str>` in `contextra-types`) |
| `WP-03` | `EndpointPolicy`-Parität & Batch-Tests | **TODO** | – | `src/client/{config,policy}.rs`, `src/embedding.rs` | `WP-01` | Nach `WP-01` umsetzen |

## 3. Offene Übergaben / Handoff-Notizen
- `[2026-12-01] [principal-eng] [MSA-v3.1]`: `API.md`, `SPEC.md`, `PLAN.md`, `STATUS.md` und `AGENTS.md` an `docs/SPEC.md` (MSA v3.1) angepasst. Hinweis an `contextra-mcp`: Einbindung erfolgt in `R3.1` über optionales Feature `ollama` (`contextra_ports::EmbeddingProvider`).
