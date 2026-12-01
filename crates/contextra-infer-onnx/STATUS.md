# STATUS.md — `contextra-infer-onnx` (Live-Board)

> Stand: 2026-12-01 · Normative Basis: `docs/SPEC.md` (MSA v3.1, §3.1, §9 `R3.1`, `D-32`, HEAD `a4dfa1e79`).
> Pflege-Regeln → `AGENTS.md`.

## 1. Gesamtstand
- **Phase:** Pure-Rust-Kern inkl. `FakeEmbedder`/`FakeReranker` und `onnx`-Backend implementiert; Workspace- & `capabilities.toml`-Aufnahme in `R3.1` ausstehend.
- **Letzter verifizierter Build-/Test-Stand:** Statisch gegen `docs/SPEC.md` (MSA v3.1) geprüft; kein neuer Cargo-Lauf in dieser Revision (Crate ist noch nicht in Root-`Cargo.toml` `members`).
- **Aktive Blocker:** Aufnahme in Root-`Cargo.toml`, `capabilities.toml` & `ports-compat` (`WP-01` / `R3.1`); Pfadsicherheits-Fix (`WP-02`).

## 2. Work-Package-Board
| WP-ID | Titel | Status | Owner/Lock | Berührte Dateien (Kurz) | Abhängigkeiten | Nächster Schritt |
|---|---|---|---|---|---|---|
| `WP-01` | Workspace, `capabilities.toml`, `ports-compat`, Cleanup (`R3.1`) | **TODO** | – | `Cargo.toml` (Crate & Root), `capabilities.toml`, `src/embedder.rs` | `R2.4` | In `R3.1` aufnehmen & `--no-default-features` prüfen |
| `WP-02` | `verify_path_safety` Härtung (absolute Pfade) | **TODO** | – | `src/config.rs` | `WP-01` | `starts_with(base)`-Check + Tests |
| `WP-03` | Batch-`seq_len`-Fix (`max` statt `first`) | **TODO** | – | `src/embedder.rs`, `src/reranker/mod.rs` | `WP-01` | Nach `WP-01` umsetzen |

## 3. Offene Übergaben / Handoff-Notizen
- `[2026-12-01] [principal-eng] [MSA-v3.1]`: `API.md`, `SPEC.md`, `PLAN.md`, `STATUS.md` und `AGENTS.md` an `docs/SPEC.md` (MSA v3.1) angepasst. Hinweis an `contextra-mcp`: `OnnxEmbedder`/`OnnxReranker` sind synchron/blockierend und müssen im Async-Server über `spawn_blocking` aufgerufen werden.
