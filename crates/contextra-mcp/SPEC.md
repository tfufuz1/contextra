# SPEC.md — `contextra-mcp`

> Mikrofeingranulare interne Design-Spezifikation für präzise Änderungen bei minimalem Kontextverbrauch.

## 1. Architektur-Entscheidungen (`DEC-xx`)
- **DEC-01 (Stdio-exklusiver MCP-Transport, ADR-010):** `contextra-mcp` kommuniziert ausschließlich über `stdin`/`stdout` (JSON-RPC 2.0, `MAX_RPC_BYTES = 4 MiB`, `MAX_JSON_DEPTH = 32`, `MAX_BATCH_SIZE = 100`). HTTP-/Axum-Abhängigkeiten sind strikt verboten.
- **DEC-02 (Einheitlicher Tenant `TenantId::DEFAULT`, `docs/SPEC.md` §7.1):** `McpServer` verwendet denselben `tenant_id: TenantId` (Default `TenantId(1) == TenantId::DEFAULT`) konsistent über **jedes** Tool.
- **DEC-03 (Entfernung `plugin_registry` & `contextra_forget`, Erhalt `tools_erase.rs`, `docs/SPEC.md` §3.2, §7.6):** `McpServer::plugin_registry`, `with_plugin_registry` und `contextra_forget` werden in `R0.2` entfernt. `tools_erase.rs` (`contextra_erase`, `contextra_erase_status`, `contextra_erase_dry_run`, geschützt durch `allow_erase` + `confirm: true`) **bleibt** als Teil des schlanken Löschkerns (`D-34` Rev. 6) neben `contextra_delete`, `contextra_drop_collection` und `contextra_compact`.
- **DEC-04 (`contextra_upsert` & `contextra_explain`, `docs/SPEC.md` §7.6):** `contextra_upsert` muss `col.upsert()` aufrufen (idempotentes Update); `contextra_explain` gibt den echten `ProvenanceRecord` der Hybrid-Fusion zurück.
- **DEC-05 (Optionale Inference-Features `ollama` / `onnx`, `R3.1`):** `Cargo.toml` definiert optionale Features `ollama` (`contextra-infer-ollama`) und `onnx` (`contextra-infer-onnx`); `default = []`. Ohne Feature oder bei explizitem Test-Flag ist `mock` zulässig (nur Offline-Tests).
- **DEC-06 (Fail-Closed Untrusted-Input & Prompt-Injection):** `PromptInjectionGuard` normalisiert Unicode (NFKC, Zero-Width-Strip, Homoglyph-Skeleton) und prüft Base64-Kandidaten bis `MAX_RECURSION_DEPTH = 2`; `McpSandbox` prüft `ToolCategory` und `allow_db_writes` vor jeder Ausführung.

## 2. Modul- & Abhängigkeitsgraph
```
bin/contextra-mcp-server.rs (CLI/Env -> EmbeddingConfig + McpServer::run_stdio)
 └── lib.rs
      ├── server.rs          (McpServer, run_stdio -> io, protocol, sandbox, prompt_injection, validation)
      ├── server_dispatch.rs (impl McpServer: handle_value, handle -> protocol, server_tools, tools_crud)
      ├── server_tools.rs    (Search/Get/Collections/Explain -> explain, sandbox, prompt_injection)
      ├── tools_crud.rs      (Insert/Upsert/Delete/Create/Drop/Compact -> validation, sandbox)
      ├── tools_erase.rs     (aktiv: contextra_erase*, allow_erase + confirm: true)
      ├── explain.rs         (ExplainRequest/Response -> contextra_rank::fusion::ProvenanceRecord)
      ├── sandbox.rs         (TOOL_REGISTRY, McpSandbox, VolatileToolResult -> contextra_crypto)
      ├── prompt_injection/  (guard.rs, policy.rs, audit.rs -> contextra_ports::Clock)
      ├── config.rs          (EmbeddingConfig, LlmConfig, MockEmbedder -> contextra_ports)
      ├── protocol.rs        (JsonRpcRequest/Response, McpError, depth check)
      ├── io.rs              (read_line_bounded, MAX_RPC_BYTES)
      └── validation.rs      (is_write_allowed_by_env, validate_collection_name)
```
- **Interne Exporte:** `config::{ResolvedProviderSetting, resolve_provider_setting}` (`pub(crate)`), `tools_erase::format_erasure_id` (`pub(crate)`).
- **Verbotene Abhängigkeiten:** Kein HTTP/Axum/Reqwest im Transportpfad (außer indirekt hinter optionalem `ollama`-Feature innerhalb `contextra-infer-ollama`); keine direkten Imports von `contextra-store`, `contextra-mvcc`, `contextra-sys` (`capabilities.toml`).

## 3. Daten-Ownership & Zustandsmaschinen
- **`McpServer` (`server.rs`):** Hält `Arc<Contextra>`, `Arc<dyn EmbeddingProvider>`, `Arc<McpSandbox>`, `Arc<PromptInjectionGuard>`, `tenant_id: Option<TenantId>`. Alle Handler operieren auf `&self` ohne veränderlichen Server-Zustand.
- **`McpSandbox` (`sandbox.rs`):** Hält `policy: SandboxPolicy` und flüchtige Tool-Ergebnisse (`VolatileToolResult`, verschlüsselt mit `CryptoKey`, begrenzt durch `MAX_VOLATILE_RESULTS = 1_000`, `MAX_VOLATILE_OUTPUT_BYTES = 16 MiB`).
- **`PromptInjectionGuard` (`prompt_injection/guard.rs`):** Hält normalisierte `NormalizedPattern`s, `QuarantinePolicy`, `Clock` und `SecurityAuditLogger` (optional mit `PathBuf`-Logdatei).

## 4. Concurrency-, Lock- & Durability-Modell
- **Async Stdio-Loop:** `run_stdio` liest sequentiell über `BufReader<Stdin>` via `read_line_bounded(..., MAX_RPC_BYTES)` und schreibt synchronisierte JSON-Zeilen nach `Stdout` (`AsyncWriteExt`).
- **Keine Sync-Locks über `.await`:** `SecurityAuditLogger` und `McpSandbox` (`scc`) halten kurze interne Locks ausschließlich synchron innerhalb von `log_event`/`store_volatile`/`get_volatile`.
- **Durability:** Delegiert vollständig an `Contextra` (`contextra-engine` / `contextra-store`); `contextra_compact` triggert physische Bereinigung (`D-34`).

## 5. Interne Schnittstellen-Tabelle
| Komponente | Datei | Interne Funktion / Struktur | Invariante | Aufrufer im Crate |
|---|---|---|---|---|
| `config` | `src/config.rs` | `pub(crate) fn resolve_provider_setting(...) -> ResolvedProviderSetting` | Validiert Provider-Name gegen kompilierte Features | `EmbeddingConfig::build_provider`, `LlmConfig::build_generator` |
| `server_dispatch` | `src/server_dispatch.rs` | `impl McpServer { async fn handle(&self, req: JsonRpcRequest) -> JsonRpcResponse }` | Sandbox-Check vor Tool-Ausführung; einheitlicher `tenant_id` | `handle_value`, `run_stdio` |
| `sandbox` | `src/sandbox.rs` | `TOOL_REGISTRY: &[ToolDefinition]` | 1:1 synchron mit `src/lib.rs`-Tabelle & `tool_registry_classification`-Test | `try_classify_method`, `validate_tool_call` |
| `prompt_injection` | `src/prompt_injection/guard.rs` | `detect_recursive(&self, text: &str, depth: usize)` | `depth <= MAX_RECURSION_DEPTH (2)` verhindert DoS durch verschachteltes Base64 | `detect`, `process_result` |
