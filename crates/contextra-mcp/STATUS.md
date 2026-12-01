# STATUS.md — `contextra-mcp` (Live-Board)

> Stand: 2026-12-01 · Normative Basis: `docs/SPEC.md` (MSA v3.0/v3.1, §7.6 `M-01..M-04`, ADR-010).
> Pflege-Regeln → `AGENTS.md` §3.

## 1. Gesamtstand
- **Phase:** Spezifikation auf MSA v3.0/v3.1 (`API.md`, `SPEC.md`, `PLAN.md`, `AGENTS.md`) synchronisiert; **0/3 WPs** umgesetzt.
- **Aktive Blocker:** `WP-01` wartet auf `R0.2`-Bereinigung in `contextra-ports`/`contextra`; `WP-02` wartet auf `contextra-engine` `ProvenanceRecord` & `upsert` (`R2.1`/`R2.2`); `WP-03` wartet auf Workspace-Aufnahme von `contextra-infer-ollama` / `contextra-infer-onnx` (`R3.1`/`R3.2`).

## 2. Work-Package-Board
| WP-ID | Titel | Status | Owner/Lock | Berührte Dateien (Kurz) | Abhängigkeiten | Nächster Schritt |
|---|---|---|---|---|---|---|
| `WP-01` | Entfernung `tools_erase.rs`, `contextra_forget` & `plugin_registry` | **TODO** | – | −`tools_erase.rs`, `lib.rs`, `server.rs`, `server_dispatch.rs`, `sandbox.rs`, `tests.rs` | `R0.2` | Erasure-Tools & `plugin_registry` entfernen |
| `WP-02` | `contextra_upsert`, `contextra_compact`, `contextra_explain` & Tenant | **TODO** | – | `tools_crud.rs`, `server_tools.rs`, `explain.rs`, `sandbox.rs`, `tests.rs` | `WP-01`, `R2.1/R2.2` | `col.upsert()`, `ProvenanceRecord`, `TenantId::DEFAULT` |
| `WP-03` | Optionale Features `ollama` & `onnx` (`R3.1`) | **TODO** | – | `Cargo.toml`, `config.rs`, `bin/contextra-mcp-server.rs` | `R3.1` (`infer-*`) | Features `ollama`/`onnx` verdrahten |

## 3. Offene Übergaben / Handoff-Notizen
- `[2026-12-01] [principal-eng] [MSA-v3.0]`: `STATUS.md` passend zu `API.md`, `SPEC.md`, `PLAN.md` und `AGENTS.md` angelegt.
