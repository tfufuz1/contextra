# PLAN.md — `contextra-mcp`

> Disjunkte Implementierungs- & Optimierungsspezifikation auf Basis von `docs/SPEC.md` (MSA v3.0/v3.1).

## 1. Schwachstellen- & Optimierungsmatrix

| Komponente | IST-Schwachstelle | Konkrete Maßnahme & Trade-off | Priorität |
|---|---|---|---|
| `tools_erase.rs`, `server.rs`, `sandbox.rs` | Erasure-Tools (`contextra_erase*`, `contextra_forget`) und `plugin_registry` (immer `None`) sind noch im Code (`docs/SPEC.md` §3.2). | In `R0.2` entfernen; `contextra_compact` als explizites Tool für physische Bereinigung (`D-34`, §7.6) in `TOOL_REGISTRY` aufnehmen. | `P0` |
| `tools_crud.rs` (`contextra_upsert`) | `contextra_upsert` und `contextra_explain` müssen exakt `col.upsert()` bzw. den echten `ProvenanceRecord` liefern (`docs/SPEC.md` §7.6, `TASKS.md` R3.1). | `tools_crud.rs` auf `col.upsert()` umstellen; `server_tools.rs`/`explain.rs` an echte `ProvenanceRecord`-Daten anbinden. | `P1` |
| `Cargo.toml`, `config.rs`, `bin/contextra-mcp-server.rs` | Optionale Features `ollama` (`contextra-infer-ollama`) und `onnx` (`contextra-infer-onnx`) fehlen noch (`TASKS.md` R3.1). | Features `ollama`/`onnx` in `Cargo.toml` ergänzen (`default = []`), CLI/Env-Auswahl in `config.rs` & Binary verdrahten. | `P1` |
| `server.rs` (`tenant_id`) | `tenant_id` ist `Option<TenantId>` statt garantiertem `TenantId::DEFAULT` über alle Tools (`docs/SPEC.md` §7.1). | Einheitliches `TenantId::DEFAULT` (`TenantId(1)`) in allen Tool-Handlern erzwingen. | `P1` |
| `tools_crud.rs` / `sandbox.rs` | `server_tools.rs` und `tools_crud.rs` prüfen gegen `TOOL_REGISTRY`; bei Tool-Änderungen müssen `src/lib.rs`-Tabelle und `tool_registry_classification` synchron bleiben. | Verifikation über `tool_registry_classification` und `confirm_required_semantics` im CI-Gate. | `P2` |

## 2. Disjunkte Arbeitspakete (`WP-xx`)

### WP-01 — Entfernung `tools_erase.rs`, `contextra_forget` & `plugin_registry` (`R0.2` / §3.2)
- **Ziel & `DEC`:** Bereinigt die MCP-Surface gemäß `DEC-03` (`docs/SPEC.md` §3.2).
- **Scope:**
  - Delete: `crates/contextra-mcp/src/tools_erase.rs`
  - Modify: `crates/contextra-mcp/src/lib.rs` (Modul & Tabelle aktualisieren), `crates/contextra-mcp/src/server.rs` (`plugin_registry`, `allow_erase`, Builder entfernen), `crates/contextra-mcp/src/server_dispatch.rs`, `crates/contextra-mcp/src/sandbox.rs` (`TOOL_REGISTRY`), `crates/contextra-mcp/src/tests.rs`
  - **Out-of-Scope:** `config.rs`, `prompt_injection/*`, `explain.rs`.
- **Abhängigkeiten:** Depends on: `R0.2` (`contextra-ports`/`contextra` Erasure-/Plugin-Entfernung) | Unblocks: `WP-02`.
- **Implementierungsschritte:**
  1. `tools_erase.rs` löschen, `contextra_erase*` & `contextra_forget` aus `TOOL_REGISTRY` und Dispatch entfernen.
  2. `plugin_registry` & `allow_erase` aus `McpServer` entfernen.
  3. `tests.rs` auf verbleibende Tool-Registry- und Confirm-Tests aktualisieren.
- **Verifikations-Gate:** `./scripts/verify.sh -p contextra-mcp`.

### WP-02 — `contextra_upsert`, `contextra_compact`, `contextra_explain` & einheitlicher Tenant (`R3.1` / §7.1, §7.6)
- **Ziel & `DEC`:** Stellt `contextra_upsert` (`col.upsert()`), `contextra_compact`, echte `ProvenanceRecord`-Ausgabe in `contextra_explain` und einheitlichen `TenantId::DEFAULT` sicher (`DEC-02`, `DEC-04`).
- **Scope:**
  - Modify: `crates/contextra-mcp/src/tools_crud.rs`, `crates/contextra-mcp/src/server_tools.rs`, `crates/contextra-mcp/src/explain.rs`, `crates/contextra-mcp/src/sandbox.rs`, `crates/contextra-mcp/src/tests.rs`
  - **Out-of-Scope:** `config.rs`, `prompt_injection/*`, `io.rs`, `protocol.rs`.
- **Abhängigkeiten:** Depends on: `WP-01`, `R2.1`/`R2.2` (`contextra-engine` `ProvenanceRecord` & `upsert`) | Unblocks: `contextra-dev` Dogfooding (`R3.1`).
- **Implementierungsschritte:**
  1. `contextra_upsert` in `tools_crud.rs` auf `col.upsert()` umstellen; `contextra_compact` ergänzen und in `TOOL_REGISTRY` + `lib.rs`-Tabelle eintragen.
  2. `contextra_explain` in `server_tools.rs` / `explain.rs` mit echtem `ProvenanceRecord` verdrahten.
  3. Alle Tool-Pfade auf konsistentes `tenant_id.unwrap_or(TenantId::DEFAULT)` prüfen.
- **Verifikations-Gate:** `./scripts/verify.sh -p contextra-mcp` (inkl. `tool_registry_classification`).

### WP-03 — Optionale Features `ollama` & `onnx` in `config.rs` & Binary (`R3.1` / §3.1, §7.6)
- **Ziel & `DEC`:** Verdrahtet `contextra-infer-ollama` und `contextra-infer-onnx` hinter optionalen Cargo-Features (`DEC-05`).
- **Scope:**
  - Modify: `crates/contextra-mcp/Cargo.toml`, `crates/contextra-mcp/src/config.rs`, `crates/contextra-mcp/src/bin/contextra-mcp-server.rs`
  - **Out-of-Scope:** `sandbox.rs`, `tools_crud.rs`, `server_tools.rs`, `prompt_injection/*`.
- **Abhängigkeiten:** Depends on: `R3.1` (`contextra-infer-ollama` `futures-util`-Fix, `contextra-infer-onnx` `load-dynamic` in Workspace) | Unblocks: Produktive lokale MCP-Embeddings.
- **Implementierungsschritte:**
  1. Optional Dependencies & Features `ollama`, `onnx` in `Cargo.toml` hinzufügen (`default = []`).
  2. `EmbeddingConfig::build_provider` und CLI/Env-Parsing in `config.rs` / `contextra-mcp-server.rs` auf `ollama`/`onnx`/`mock` (nur Test) erweitern.
  3. Feature-Matrix-Build (`--no-default-features`, `--features ollama`, `--features onnx`) verifizieren.
- **Verifikations-Gate:** `./scripts/verify.sh -p contextra-mcp -p contextra-infer-ollama` + `cargo check -p contextra-mcp --features ollama,onnx`.
