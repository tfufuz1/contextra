# SPEC.md — `contextra-infer-ollama` (interne Architektur & Entscheidungen)

> Stand: 2026-12-01 · Normative Basis: `docs/SPEC.md` (MSA v3.1, §3.1, §7.6, §9 `R3.1`, `D-32`, HEAD `a4dfa1e79`).
> Externe Grenze: `API.md` · Arbeitspakete: `PLAN.md` · Live-Status: `STATUS.md` · Regeln: `AGENTS.md`.

## 1. Architekturentscheidungen (`DEC-xx`)
- **DEC-01 Klasse-A-Autarkie mit optionalem `ports-compat` (`docs/SPEC.md` §3.1).** Im Default-Build (`--no-default-features`) besitzt das Crate **0** Workspace-Abhängigkeiten (`LocalClock`, `LocalRng`, `OllamaError`, lokale `Embedder`/`TextGenerator`-Traits). `contextra-ports` und `contextra-types` sind strikt hinter `feature = "ports-compat"` gekoppelt.
- **DEC-02 Workspace- & `capabilities.toml`-Integration (`R3.1`, `D-32`).** `contextra-infer-ollama` wird in `R3.1` offiziell in Root-`Cargo.toml` (`members`, optional aus `default-members` ausgenommen für Offline-Läufe) und `capabilities.toml` (Ring 2, Klasse A, `may_depend_on = ['contextra-ports', 'contextra-types']`) aufgenommen; `futures-util`-Dependency wird bereinigt.
- **DEC-03 Egress-Sicherheit & Fail-Closed Circuit-Breaker.** Jeder HTTP-Aufruf läuft über `OllamaClient` → `EndpointPolicy::check_endpoint` (Loopback-Default, Userinfo verboten, Remote nur per Allowlist + `EgressAuditSink`) → `PayloadGate::check_payload` → `CircuitBreaker::check`.
- **DEC-04 Dimensions-Locking gegen stille Index-Korruption.** `OllamaEmbedder` prüft beim ersten Embedding-Response die Vektorlänge gegen `expected_dimension` (aus `known_dimension(model)` oder explizit gesetzt) und friert `observed_dimension` ein; spätere Abweichungen liefern `OllamaError::Internal`.
- **DEC-05 `ContextraError` <= 24 B Sync (`R-6`).** Nach Umsetzung von `R1.1` (`Box<str>` in `ContextraError`) werden die `From<OllamaError> for ContextraError`-Konvertierungen in `src/error.rs` angepasst.

## 2. Modul- & Abhängigkeitsgraph
| Modul (`src/`) | Verantwortung | Interne Importe | Interne Exporte |
|---|---|---|---|
| `error.rs` | `OllamaError`, `LocalClock`, `LocalRng`, `LocalSeededRng`, lokale DTOs | – (Blatt) | Fehler & Zeit/RNG-Traits |
| `traits.rs` | `BoxFuture`, `Embedder`, `AsyncEmbedder`, `TextGenerator` | `error::Result` | Adapter-Traits |
| `client/config.rs` | `OllamaConfig`, Limits & Defaults | `client::policy::EndpointPolicy` (unter `client`) | Konfig & Konstanten |
| `client/policy.rs` | `EndpointPolicy`, `EgressAuditSink`, `PayloadGate` | `error` | Policy-Guards |
| `client/circuit_breaker.rs` | `CircuitBreaker`, `BreakerStatus` | `error::LocalClock` | Fail-Closed Schutzschalter |
| `client/validation.rs` | `xml_escape`, `build_rag_prompt`, Input-Validierung | `client::config`, `error` | Validierungsfunktionen |
| `client/errors.rs`, `client/wire.rs` | `reqwest`-Fehlerklassifikation, JSON-Serde-DTOs | `error` | `pub(super)` an `client/core.rs` |
| `client/core.rs` | `OllamaClient`, Retry/Jitter, Streaming-Reader | `client/*`, `error` | `OllamaClient`, `read_response_*` |
| `client/trait_impls.rs` | Trait-Adapter (`ports-compat`) | `client::core`, `traits`, `error` | Trait-Impls |
| `model_info.rs` | `known_dimension`, `ModelInfo`, `show_model`, `validate_model_available` | `client`, `error` | Dimensions-Lookup |
| `embedding.rs` | `OllamaEmbedder` (`Embedder` + `EmbeddingProvider`) | `client`, `model_info`, `traits`, `error` | `OllamaEmbedder` |
| `context_prefixer.rs` | `ContextPrefixEngine`, `ContextPrefixConfig` | `client`, `error` | Chunk-Prefixing |
| `importance.rs` | `score_importance*`, `ImportanceCalibrator`, `Confidence` | `client`, `error` | Importance-Scoring |
| `query_rewriter.rs` | `OllamaQueryRewriter` (`QueryRewriter` unter `ports-compat`) | `client`, `error` | Query-Rewriting |

**Verbotene Abhängigkeiten:** Keine Abhängigkeit auf Ring 3/4 (`contextra-engine`, `contextra`, `contextra-mcp`) oder Ring 1 (`contextra-store`); kein `tokio::spawn` mit unbegrenzter Parallelität; kein `unsafe` (`#![forbid(unsafe_code)]`).

## 3. Daten-Ownership & Zustandsmaschinen
- **CircuitBreaker (`client/circuit_breaker.rs`):** `Closed` → (`consecutive_failures >= failure_threshold`) → `Open` (speichert `open_until_nanos = now + reset_timeout`) → (`now >= open_until_nanos`) → `HalfOpen` → (`record_success` → `Closed` / `record_failure` → `Open`).
- **Dimensions-Pinning (`embedding.rs`):** `observed_dimension: Arc<Mutex<Option<usize>>>` beginnt als `None` und geht beim ersten erfolgreichen `embed`/`embed_batch` irreversibel in `Some(dim)` über.

## 4. Concurrency-, Lock- & Durability-Modell
- **Locks:** Ausschließlich zwei Blatt-`parking_lot::Mutex`-Instanzen:
  1. `CircuitBreaker::state: Mutex<BreakerState>` (Haltedauer: Nanosekunden, reines State-Update).
  2. `OllamaEmbedder::observed_dimension: Arc<Mutex<Option<usize>>>` (Haltedauer: Nanosekunden, nach `.await`).
- **`.await`-Regel:** Kein `parking_lot::MutexGuard` wird jemals über `.await` gehalten.
- **Atomics:** `LocalSeededRng::state: AtomicU64` (lockfrei).
- **Durability / Tenant-Isolation:** Zustandsloser HTTP-Client ohne Disk-Persistenz; Mandanten-Isolation erfolgt über explizite `EndpointPolicy`/`PayloadGate`-Instanzen pro Client.

## 5. Interne Schnittstellen-Tabelle
| Komponente | Datei | Signatur | Invarianten | Aufrufer |
|---|---|---|---|---|
| Retry-Jitter | `src/client/core.rs` | `pub(crate) fn retry_jitter(rng: &dyn LocalRng) -> Duration` | `0..100 ms` über `LocalRng` | `client/core.rs`, Tests |
| HTTP-Fehler | `src/client/errors.rs` | `classify_reqwest_error(...)`, `is_transient_error(...)` | 4xx niemals transient/retried | `client/core.rs`, `model_info.rs` |
| Dimensions-Lock | `src/embedding.rs` | `fn check_and_lock_dimension(&self, dim: usize) -> Result<()>` | Einmalig fixierte Dimension | `OllamaEmbedder::{embed, embed_batch}` |
