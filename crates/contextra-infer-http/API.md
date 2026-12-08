# API.md — `contextra-infer-http` (externe Crate-Grenze)

> **Rang 6 (`D-106`, `D-119`):** Diese Datei ist beschreibend und wird bei Bedarf neu erzeugt. Bei Widerspruch gelten `docs/SPEC.md`, das Register, `capabilities.toml` und die `PLAN.md` dieses Crates. Hinweise auf frühere Steuerdateien (`TASKS.md`, `AGENTS.md`) unten sind veraltet.

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> Stand: 2026-12-01 · Normative Basis: `docs/SPEC.md` (MSA v3.1, §3.1, §7.6, §9 `F0.2`, `D-32`, HEAD `a4dfa1e79`).
> Legende: **IST** = im Code am HEAD beobachtet · **SOLL** = Zielzustand laut `docs/SPEC.md` und `SPEC.md` (`DEC-xx`).
> Interne Architektur: `SPEC.md` · Arbeitspakete: `PLAN.md` · Live-Status: `STATUS.md` · Governance: `AGENTS.md`.

## 1. Crate-Verantwortung & Non-Goals
- **Verantwortung:** Optionaler Ring-2-Adapter (Klasse A) für lokale/konfigurierte Ollama-Inferenzserver (HTTP/REST über `reqwest`): Embeddings (`OllamaEmbedder`), Cross-Domain-Helfer (`ContextPrefixEngine`, `score_importance*`, `OllamaQueryRewriter`), Egress-Policy (`EndpointPolicy`, `PayloadGate`) und Circuit-Breaker.
- **Non-Goals:** Keine In-Process-ONNX-Inferenz (`contextra-infer-onnx`); kein Storage/WAL/MVCC; keine unkontrollierten Remote-Requests (Loopback-Default); kein `unsafe` (`#![forbid(unsafe_code)]`).

## 2. Konsumenten (Workspace)
| Crate | Dep-Art | Genutzte Symbole (Pfad) |
|---|---|---|
| *(IST: keine)* | – | **IST:** Noch nicht in Root-`Cargo.toml` `members` oder `capabilities.toml` aufgenommen. |
| `contextra-mcp` | `[dependencies]` (optional, **SOLL `F0.2`**) | Feature `ollama` in `contextra-mcp` bindet `OllamaEmbedder` / `EmbeddingProvider` als wählbaren Embedder (`--embedder ollama`) ein (`docs/SPEC.md` §3.1, §7.6). |

## 3. Exporte (Public Surface)
Alle öffentlichen Typen sind `Send + Sync` (sofern nicht anders vermerkt), zustandslos oder hinter `Arc`/`parking_lot::Mutex` ohne Lock-Haltung über `.await`. Keine eigene Persistenz/Durability.

### 3.1 Kern-Traits & Fehler (`src/traits.rs`, `src/error.rs`)
| Pfad & Signatur | Vor-/Nachbedingungen & Fehlersemantik | Concurrency & Determinismus |
|---|---|---|
| `BoxFuture<'a, T>` (`src/traits.rs`) | `Pin<Box<dyn Future<Output = T> + Send + 'a>>`. | `Send` |
| `trait Embedder: Send + Sync` (`src/traits.rs`) | `provider_name(&self) -> &str`, `embed(&self, text: &str) -> BoxFuture<Result<Vec<f32>>>`, `embedding_dim(&self) -> usize`, `embed_batch(&self, texts: &[&str]) -> BoxFuture<Result<Vec<Vec<f32>>>>`. | `Send + Sync`; Dimension konsistent |
| `trait AsyncEmbedder: Send + Sync` (`src/traits.rs`) | `model_name(&self) -> &str`, `embed_async`, `embed_batch_async`. | `Send + Sync` |
| `trait TextGenerator: Send + Sync` (`src/traits.rs`) | `generate(&self, prompt: &str) -> BoxFuture<Result<String>>`. | `Send + Sync` |
| `enum OllamaError` (`src/error.rs`, `#[non_exhaustive]`) | `InvalidInput`, `ModelNotFound`, `Network`, `Timeout`, `Server`, `Deserialization`, `EgressViolation`, `CircuitBreakerOpen`, `Internal`. Alias `Result<T>`. Unter `ports-compat`: `From<OllamaError>` ↔ `ContextraError` & `EmbeddingError`. | `Send + Sync + Clone + PartialEq` |
| `LocalClock`, `SystemClock`, `LocalRng`, `LocalSeededRng`, `LocalImportanceScore`, `LocalQueryRewriteOutput` (`src/error.rs`) | Entkoppelte Zeit-/RNG-/DTO-Typen (Klasse A). Unter `ports-compat`: `LocalClock for contextra_ports::SystemClock`. | `Send + Sync`; `LocalSeededRng` via `AtomicU64` |

### 3.2 HTTP-Client, Policy & Validierung (`src/client.rs`, `src/client/*`)
| Pfad & Signatur | Vor-/Nachbedingungen & Fehlersemantik | Concurrency & Determinismus |
|---|---|---|
| `OllamaConfig` + Konstanten (`DEFAULT_BASE_URL`, `DEFAULT_EMBED_MODEL`, `MAX_RETRIES=3`, `MAX_BATCH_SIZE=512`, `MAX_TEXT_BYTES=10_000_000`, `DEFAULT_MAX_RESPONSE_BYTES=10_000_000`) | Konfiguration für URL, Modell, Timeouts (`30s`/`5s`/`30s`), Limits, `EndpointPolicy`, Circuit-Breaker (`5` Fehler / `30s`). | `Clone + Serialize + Deserialize` |
| `OllamaClient` (`#[cfg(feature = "client")]`) | `Clone` (intern `reqwest::Client` + `Arc<CircuitBreaker>` + `Arc<dyn LocalClock/LocalRng/EgressAuditSink/PayloadGate>`). Prüft `EndpointPolicy`, `PayloadGate`, `CircuitBreaker`, `MAX_BATCH_SIZE`, `MAX_TEXT_BYTES`, `max_response_bytes`. Keine Retries auf `4xx`. | `Send + Sync`; non-blocking HTTP |
| `CircuitBreaker` (`#[cfg(feature = "client")]`) | Dreizustandsautomat (`Closed` / `Open` / `HalfOpen`) über `LocalClock`. Fail-closed `OllamaError::CircuitBreakerOpen` wenn `Open`. | `Send + Sync` via `parking_lot::Mutex` |
| `EndpointPolicy`, `EgressAuditSink`, `NoopEgressAuditSink`, `PayloadGate`, `PermissivePayloadGate` (`#[cfg(feature = "client")]`) | Loopback (`127.0.0.0/8`, `::1`, `localhost`) standardmäßig erlaubt; Remote erfordert `allow_remote = true` + Allowlist + Audit-Log. Userinfo in URLs verboten (`EgressViolation`). | `Send + Sync` |
| `xml_escape`, `build_rag_prompt`, `validate_text_length`, `validate_batch_size`, `validate_model_name` | Prompt-Injection-Escaping & Eingabe-Validierung (`InvalidInput` / `EgressViolation`). | Rein deterministisch |
| `read_response_bytes`, `read_response_text` (`#[cfg(feature = "client")]`) | Streaming-Body-Reader mit striktem `max_bytes`-Limit & UTF-8-Prüfung. | Async, bounded memory |

### 3.3 Embedder, Prefixing, Importance, QueryRewriter, ModelInfo
| Pfad & Signatur | Vor-/Nachbedingungen & Fehlersemantik | Concurrency & Determinismus |
|---|---|---|
| `OllamaEmbedder` (`src/embedding.rs`, `#[cfg(feature = "client")]`) | `new`, `with_config`, `with_defaults`, `with_concurrency`, `with_expected_dimension`, `model`, `config`. Implementiert `Embedder` sowie unter `ports-compat` `contextra_ports::EmbeddingProvider`. Sperrt Dimension beim ersten Aufruf; Abweichung → `OllamaError::Internal`. | `Clone + Send + Sync`; `observed_dimension: Arc<Mutex<Option<usize>>>` (nur synchron kurz gelockt) |
| `ModelInfo`, `known_dimension(&str) -> Option<usize>`, `OllamaClient::{validate_model_available, show_model}` (`src/model_info.rs`) | Statisches Dimensions-Mapping (z. B. `nomic-embed-text` → `768`, `mxbai-embed-large` → `1024`, `bge-m3` → `1024`) + `/api/tags` / `/api/show`. | `Send + Sync` |
| `ContextPrefixConfig`, `ContextPrefixEngine`, `ContextPrefixer` (`src/context_prefixer.rs`) | `generate_prefix(&self, full_document, chunk_content)` (`#[cfg(feature = "client")]`); lehnt leere Inputs (`InvalidInput`) ab, escaped XML, kürzt auf `max_document_chars` (Default `8000`). | `Send + Sync` |
| `ImportanceCalibrator`, `Confidence`, `ImportanceAssessment`, `parse_importance_score_response`, `score_importance*` (`src/importance.rs`) | `score_importance_batch` begrenzt Parallelität (`clamp(1, 32)`) via `futures::stream::buffer_unordered`; Einzelfehler fallen deterministisch auf `0.5` (`Confidence::Unparseable`). | `Send + Sync`; `OnceLock<Regex>` |
| `OllamaQueryRewriterConfig`, `OllamaQueryRewriter` (`src/query_rewriter.rs`, `#[cfg(all(feature = "client", feature = "ports-compat"))]`) | Implementiert `contextra_ports::QueryRewriter`; bei Ollama-Fehler Fallback auf Original-Query (`LocalQueryRewriteOutput::text_only`). | `Send + Sync` |

**Feature-Flags (`Cargo.toml`):** `default = []`, `client = ["dep:reqwest", "dep:tokio", "dep:futures", "dep:futures-util"]`, `http = ["client"]`, `ports-compat = ["dep:contextra-ports", "dep:contextra-types"]`, `types-compat = ["ports-compat"]`.

## 4. Importe (Externe Abhängigkeiten)
| Quelle | Importierte Symbole | Zweck & Annahmen |
|---|---|---|
| `contextra-ports` (opt., `ports-compat`) | `EmbeddingProvider`, `EmbeddingError`, `QueryRewriter`, `BoxFuture`, `Clock`, `SystemClock` | Optionale Port-Konformität für Ring 3/4-Konsumenten. |
| `contextra-types` (opt., `ports-compat`) | `ContextraError`, `QueryRewriteOutput`, `ScoredEntry`, `Result` | Fehler-/DTO-Mapping; **Annahme:** Bei `R-6` (`Box<str>`) in `types` muss `From<OllamaError>` mitgezogen werden. |
| `reqwest` (opt., `client`) | `Client`, `Response`, `StatusCode`, `Url` | HTTP-Pool & Streaming ohne OpenSSL (`rustls-tls`). |
| `tokio`, `futures`, `futures-util` (opt., `client`) | `StreamExt`, `buffer_unordered` | Asynchrone Streams & begrenzte Batch-Parallelität. |
| `parking_lot`, `serde`, `serde_json`, `tracing`, `regex`, `thiserror` | `Mutex`, `Serialize`/`Deserialize`, `Regex`, `Error` | Kurze synchrone Locks, JSON-Wire-Format, Logging, Fehler. |

## 5. Stabilitäts- & Breaking-Change-Regeln
- **Frei refaktorierbar:** `client/{wire, errors, trait_impls}.rs`, interne HTTP-Retry-Heuristiken und Prompt-Templates (solange XML-Escaping & `build_rag_prompt`-Vertrag erhalten bleiben).
- **Breaking (erfordert Sync mit `contextra-mcp` / `SPEC.md`):** Änderungen an `OllamaEmbedder`, `OllamaConfig`, `OllamaError`, `EndpointPolicy`, `ports-compat`-Impls oder Feature-Flags (`client`, `ports-compat`).
