# API.md — `contextra-mcp`

> **Rang 6 (`D-106`, `D-119`):** Diese Datei ist beschreibend und wird bei Bedarf neu erzeugt. Bei Widerspruch gelten `docs/SPEC.md`, das Register, `capabilities.toml` und die `PLAN.md` dieses Crates. Hinweise auf frühere Steuerdateien (`TASKS.md`, `AGENTS.md`) unten sind veraltet.

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> Externe Schnittstellen-Spezifikation. Ein Entwickler oder Agent muss dieses Crate nutzen oder anbinden können, ohne dessen Implementierung zu lesen.

## 1. Crate-Verantwortung & Non-Goals
- **Verantwortung:** Ring-4/C-Rand-Crate für den lokalen Model-Context-Protocol-Server (`contextra-mcp-server`) über Stdio JSON-RPC 2.0 (ADR-010): bounded Request-Framing, Sandbox-Policy-Prüfung, Prompt-Injection-Guard, Hybrid-Search/CRUD/Explain-Tools und Embedder-/LLM-Provider-Konfiguration (mit optionalen Features `ollama`, `onnx` ab `F0.4`).
- **Non-Goals:** **Kein** HTTP-/TCP-/Axum-Listener (ADR-010), kein `unsafe`-Code (`#![forbid(unsafe_code)]`), keine direkte Storage-/MVCC-Logik (läuft über `contextra`-Fassade).

## 2. Exporte (Public Surface)

### 2.1 Feature-Flags, Binary & Re-Exports (`Cargo.toml`, `src/lib.rs`)
- **Cargo-Features (IST):** `default = []`, `test-utils = []`.
- **Cargo-Features (SOLL `F0.4`, `docs/SPEC.md` §3.1, §7.6):** `http = ["dep:contextra-infer-http"]`, `onnx` (Default aus; `contextra-infer-ollama` ist durch `contextra-infer-http` ersetzt, `contextra-infer-onnx` entfernt, `E-52`).
- **Binary:** `contextra-mcp-server` (`src/bin/contextra-mcp-server.rs`).
- **Python-Launcher:** `python/contextra_mcp/` (lädt/startet das Server-Binary).
- **Root-Re-Exports (`contextra_mcp::*`):** `config::*`, `explain::{ExplainRequest, ExplainResponse}`, `io::{read_line_bounded, MAX_RPC_BYTES, MAX_SEARCH_QUERY_BYTES}`, `prompt_injection::{PromptInjectionConfig, PromptInjectionGuard, QuarantinePolicy, SecurityAuditLogger, SecurityAuditRecord, DEFAULT_REDACTION_PLACEHOLDER}`, `server::McpServer`, `validation::{is_write_allowed_by_env, validate_collection_name}` sowie alle `pub mod` (`config`, `explain`, `io`, `prompt_injection`, `protocol`, `sandbox`, `server`, `server_dispatch`, `server_tools`, `tools_crud`, `tools_erase`, `validation`).

### 2.2 `server`, `server_dispatch` & `protocol` — JSON-RPC 2.0 Stdio-Server
| Symbol | Signatur / Definition | Vor-/Nachbedingungen & Fehlersemantik | Thread-Safety & Durability |
|---|---|---|---|
| `McpServer` | `pub struct McpServer { pub db: Arc<Contextra>, pub embedder: Arc<dyn EmbeddingProvider>, pub sandbox: Arc<McpSandbox>, pub injection_guard: Arc<PromptInjectionGuard>, pub plugin_registry /* F1.1 del */, pub tenant_id: Option<TenantId>, pub allow_erase: bool }` | `new(db, embedder)`, `with_write_permission(...)`, `with_sandbox(...)`, `with_tenant_id(...)`, `with_injection_guard(...)`, `with_erase_enabled(...)`, `run_stdio(self: Arc<Self>)`. Default-Tenant: `TenantId::DEFAULT` (`TenantId(1)`). | `Send + Sync`; `run_stdio` verarbeitet Stdio sequentiell/async ohne HTTP |
| `McpServer` Dispatch | `handle_value(&self, val: Value) -> Option<Value>`, `handle(&self, req: JsonRpcRequest) -> JsonRpcResponse` (`src/server_dispatch.rs`) | Prüft `MAX_JSON_DEPTH = 32` und `MAX_BATCH_SIZE = 100`; Notifications (`id: None`/`Null`) liefern `None` | Async (`&self`), keine Locks über `.await` |
| `protocol` | `MAX_JSON_DEPTH = 32`, `MAX_BATCH_SIZE = 100`, `McpError` (`parse_error`, `invalid_request`, `method_not_found`, `invalid_params`, `internal_error`, `code() -> i32`), `JsonRpcRequest`, `JsonRpcError`, `JsonRpcResponse` (`ok`, `err`), `measure_json_depth`, `validate_json_depth`, `response_from_error` | JSON-RPC-Fehlercodes `-32700`, `-32600`..`-32603`; maskiert interne Fehlerdetails | `Send + Sync` |
| `io` | `MAX_RPC_BYTES = 4 MiB`, `MAX_SEARCH_QUERY_BYTES = 64 KiB`, `read_line_bounded(...)` | Begrenzt untrusted stdin-Frames strikt auf `MAX_RPC_BYTES` | Async I/O |

### 2.3 `sandbox` & Tool-Surface (`src/sandbox.rs`, `src/server_tools.rs`, `src/tools_crud.rs`, `src/explain.rs`, `src/validation.rs`)
| Symbol | Signatur / Definition | Vor-/Nachbedingungen & Fehler | Thread-Safety |
|---|---|---|---|
| `ToolDefinition`, `TOOL_REGISTRY`, `ToolCategory` | `DatabaseRead` vs. `DatabaseWrite`; `MAX_VOLATILE_RESULTS = 1_000`, `MAX_VOLATILE_KEY_BYTES = 256`, `MAX_VOLATILE_OUTPUT_BYTES = 16 MiB` | **SOLL (`docs/SPEC.md` §8.8):** `contextra_search`, `contextra_get`, `contextra_collections`, `contextra_explain`, `contextra_insert`, `contextra_upsert`, `contextra_delete`, `contextra_create_collection`, `contextra_drop_collection`, `contextra_compact`, `contextra_erase`, `contextra_erase_status`, `contextra_erase_dry_run` (`allow_erase` + `confirm: true`). Entfernt: `contextra_forget`. | `Sync` (`static`) |
| `SandboxPolicy`, `McpSandbox` | `McpSandbox::new(policy)`, `policy()`, `validate_tool_call(method, params)`, `try_classify_method(method)`, `classify_method(method)`, `execute_with_timeout` | Fail-closed: unbekannte/verbotene Tools werden abgelehnt; Schreib-Tools erfordern `allow_db_writes` (`is_write_allowed_by_env()`) | `Send + Sync` (unveränderliche Policy, keine Locks) |
| `ExplainRequest`, `ExplainResponse` | `src/explain.rs` | `contextra_explain` liefert den echten `ProvenanceRecord` aus `contextra-rank` (`docs/SPEC.md` §8.8) | `Send + Sync` |
| `validate_collection_name` | `pub fn validate_collection_name(name: &str) -> Result<(), McpError>` | Verhindert Keyspace-/Prefix-Injection in Collection-Namen | `Sync` |

### 2.4 `prompt_injection` — Prompt-Injection-Guard (`src/prompt_injection/{guard,policy,audit}.rs`)
| Symbol | Signatur / Definition | Vor-/Nachbedingungen & Fehler | Thread-Safety |
|---|---|---|---|
| `QuarantinePolicy`, `PromptInjectionConfig` | `QuarantinePolicy::from_env()`, `DEFAULT_REDACTION_PLACEHOLDER`, `default_redaction_placeholder()` | Fail-closed Policy für erkannte Injection-Muster | `Send + Sync` |
| `PromptInjectionGuard` | `new(...)`, `with_clock(Arc<dyn Clock>)`, `clock()`, `default_patterns()`, `policy()`, `patterns()`, `audit_logger()`, `load_from_file(path)`, `from_env()`, `is_zero_width`, `skeletonize_char`, `normalize_text`, `collapse_whitespace`, `strip_whitespace`, `decode_base64`, `extract_base64_candidates`, `detect_recursive` (`MAX_RECURSION_DEPTH = 2`), `detect`, `process_result` | Unicode-NFKC/Zero-Width/Homoglyph-Normalisierung + rekursive Base64-Dekodierung; schreibt Audit-Events via `SecurityAuditLogger` | `Send + Sync` |
| `SecurityAuditLogger`, `SecurityAuditRecord` | `new(Option<PathBuf>)`, `log_event(record)`, `get_recorded_events()` | Protokolliert blockierte/redaktierte Events mit `Clock`-Zeitstempel | `Send + Sync` |

### 2.5 `config` — Embedder- & LLM-Provider-Konfiguration (`src/config.rs`)
| Symbol | Signatur / Definition | Vor-/Nachbedingungen & Fehler | Thread-Safety |
|---|---|---|---|
| `EmbeddingConfig`, `LlmConfig` | `from_env()`, `with_expected_dim(dim)`, `provider_opt()`, `build_provider() -> Result<Arc<dyn EmbeddingProvider>, ContextraError>`, `build_generator() -> Result<Arc<dyn LlmTextGenerator>, ContextraError>`, `available_compiled_providers()`, `verify_embedding_provider(...)`, `create_embedding_provider(...)`, `create_llm_text_generator(...)` | Wählbar via CLI/Env (`ollama`, `onnx`, `mock` nur Offline-Tests); in `F0.4` an Features `ollama`/`onnx` gekoppelt | `Send + Sync` |
| `MockEmbedder`, `MockLlmGenerator` | `MockEmbedder::new(dim)`, `with_zero_vectors(dim)` | Deterministische Offline-Test-Mocks | `Send + Sync` |

### 2.6 Tatsächliche Workspace-Konsumenten
- Keine eingehenden Workspace-Abhängigkeiten (Ring-4-Endpunkt; ausschließlich eigenes Binary `src/bin/contextra-mcp-server.rs` und Python-Wrapper `python/contextra_mcp/`).

## 3. Importe (Externe Abhängigkeiten)
| Crate | Importierte Symbole | Zweck & Annahmen |
|---|---|---|
| `contextra` | `Contextra`, Collection-APIs | Einzige DB-Fassade (Ring 4 → Ring 3/4); `upsert()` für idempotentes `contextra_upsert` |
| `contextra-types` | `ContextraError`, `TenantId`, `DocId`, `MAX_SEARCH_K`, `ErasureId` *(F1.1 del)* | Domänen-IDs & Fehler; einheitlicher `TenantId::DEFAULT` (`TenantId(1)`) |
| `contextra-ports` | `EmbeddingProvider`, `LlmTextGenerator`, `Clock`, `SystemClock`, `BoxFuture`, `plugin::PluginRegistry` *(F1.1 del)* | Provider-Traits & deterministische Zeit |
| `contextra-rank` | `fusion::ProvenanceRecord` | Echte Hybrid-Fusion-Provenienz für `contextra_explain` |
| *(Geplant `F0.4`, opt.)* | `contextra-infer-http` | Optionale lokale Embedding-Backends (Dialekte `ollama`/`openai`) |
| `tokio`, `serde`, `serde_json`, `thiserror`, `tracing`, `tracing-subscriber`, `unicode-normalization` | Async Stdio, JSON-RPC, Unicode-Normalisierung | **Kein HTTP/Axum (ADR-010)**; Stdio-Framing streng durch `MAX_RPC_BYTES` begrenzt |

## 4. Stabilitäts- & Breaking-Change-Regeln
- **Breaking (MCP-Protokoll / Python-Launcher):** Änderungen an JSON-RPC-Tool-Namen, Parametern in `TOOL_REGISTRY`, `MAX_RPC_BYTES` oder CLI/Env-Flags von `contextra-mcp-server` müssen mit `python/contextra_mcp/` und `src/lib.rs`-Tabelle synchronisiert werden.
- **Frei intern refaktorierbar:** Interne Dispatch-Aufteilung (`server_dispatch`/`server_tools`/`tools_crud`), Guard-Normalisierungspipeline (solange `PromptInjectionGuard`-Tests grün bleiben).
