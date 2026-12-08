# API.md — `contextra` (extern, Ring 4 Fassade)

> **Rang 6 (`D-106`, `D-119`):** Diese Datei ist beschreibend und wird bei Bedarf neu erzeugt. Bei Widerspruch gelten `docs/SPEC.md`, das Register, `capabilities.toml` und die `PLAN.md` dieses Crates. Hinweise auf frühere Steuerdateien (`TASKS.md`, `AGENTS.md`) unten sind veraltet.

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> Stand: 2026-12-01 · Normbasis: `docs/SPEC.md` (MSA v3.1) · Ring 4 / Klasse C / Reife `stable` · `#![forbid(unsafe_code)]`.
> Zweck: Nutzung ohne Lektüre der Implementierung. Intern: `SPEC.md` · Pläne: `PLAN.md` · Live: `STATUS.md`.

## 1. Crate-Verantwortung & Non-Goals
- **Verantwortung:** Öffentliche Endanwender-Fassade & Composition Root (`open`, `open_with_config`, `ContextraBuilder`, `AgentMemory`, `LlmQueryRewriter`, Boot-Validierung `execute_boot_sequence` ; Chunking liegt ab `F0.4` in `contextra-ingest`, `D-50` ersetzt den internen Chunker aus `D-32`).
- **Non-Goals:** Keine eigene Storage-, WAL-, Index- oder Graph-Logik (`contextra-engine`/Ring 0–1); keine direkte Abhängigkeit auf Ring-0/1-Crates; keine Lizenzgates, `PerformanceProfile`/`CollectionProfile`/`DeploymentTier`, `ErasureProfile::Regulated` oder `CheckpointTaintPolicy` (`D-31`, `D-34` Rev. 6).

## 2. Exporte (Public Surface)

### 2.1 Einstiegspunkte (`src/lib.rs`, Invariante `<= 20 pub fn`)
| Funktion | Signatur | Vor-/Nachbedingungen & Fehler |
|---|---|---|
| `builder` | `pub fn builder(dimension: usize) -> ContextraBuilder` | Stack-Allokation; Default-Dimension/Pfad `./contextra_data`. |
| `open` | `pub async fn open(path: impl AsRef<Path>) -> Result<Contextra, ContextraError>` | Öffnet/erstellt DB mit Dimension `768`; Fehler: `InvalidInput`, `Io`, `LockConflict` (`.dirlock`). |
| `open_with_config` | `pub async fn open_with_config(path: impl AsRef<Path>, config: ContextraConfig) -> Result<Contextra, ContextraError>` | `config.dimension > 0`; delegiert an `ContextraBuilder::build()`. |

### 2.2 Module & Typen
| Modul / Pfad | Öffentliche Symbole | IST → SOLL (MSA v3.1) |
|---|---|---|
| `builder` (`src/builder.rs`) | `ContextraBuilder` (`new`, `with_storage_path`, `with_max_elements`, `with_distance_metric`, `with_encryption`, `with_encryption_passphrase`, `is_encrypted`, `with_embedding_backend`, `with_consolidation`, `with_embedder`, `with_config`, `erasure_config`, `build`), `EncryptionMode { Passphrase(Zeroizing<String>), Unencrypted }`, `ContextraConfigExt` (`is_encrypted`, `erasure_config`, `set_erasure_config`) | **Entfernt (`F1.1`/`F1.2`):** `with_license_gate` (`D-31`), `with_performance_profile`, `erasure_profile` (`ErasureProfile::Regulated`, `D-34` Rev. 6). |
| `boot` (`src/boot.rs`) | `BootPhase` (`B0ConfigValidation`…`B9OperationalTraffic`), `execute_boot_sequence(path, dimension, passphrase_configured, empty_passphrase) -> Result<(), ContextraError>` | `B7SagaContinuation`/`B8SecurityPortsWiring` werden an saga-/lizenzfreie Boot-Prüfung angepasst (`D-31`, `D-34`). |
| `agent_memory` (`src/agent_memory.rs`) | `AgentMemory` (`new`, `new_arc`, `new_with_id_gen`, `with_id_gen`, `engine`, `remember`, `recall`, `forget`, `relate`, `relate_bidirectional`, `relate_n_ary`), `Memory`, `MemoryId`, `RelationId` | Deterministische IDs via `IdGen`-Port oder `fallback-{seq}` (kein `Uuid::new_v4`); `forget` ruft `Contextra::delete` (`D-34`). |
| `query_rewriter` (`src/query_rewriter.rs`) | `LlmQueryRewriter` (`new`, `with_max_subqueries`, `with_max_context_results`, `with_max_snippet_chars`, `rewrite_query`), `impl QueryRewriter` | Prompt-Injection-Isolation (`<query>`/`<untrusted_context>`), UTF-8-sicheres Truncating; `QueryRewriter`-Trait wandert bei `D-28` aus `contextra-db` nach `contextra-ports` oder `contextra`. |
| `chunker` *(SOLL `D-32`)* | Schlanker UTF-8/Markdown/Code-Chunker (≤ 300 LOC) | Ersetzt `crates/contextra-ingest/` (`D-32`) und `contextra_engine::chunker`. |
| `collection_profile`, `performance_profile` | `CollectionProfile`, `DeploymentTier`, `KvDeleteMode`, `LsmTuning`, `PerformanceProfile`, `DurabilityConfigError`, `DurabilityMode` | **Rückbau (`D-31`, `D-34`):** Module entfallen; `DurabilityMode` kommt ausschließlich aus `contextra_types::DurabilityMode` (`{Synced, Buffered, MemoryOnly}`). |
| Re-Exports (`src/lib.rs`) | `Collection`, `CollectionConfig`, `Contextra`, `ContextraConfig`, `ContextraStats`, `Document`, `DriftStatusProvider`, `EmbeddingBackend`, `SearchResult`, `TextEmbeddingEngine`, `ContextraError`, `DocId`, `ScoredDocument`, `DistanceMetric`, `DurabilityMode`, `EraseHandle`, `EraseOptions`, `ErasePlanSummary`, `ErasureConfig`, `AwaitLevel`, `EraseTarget`, `Erasure*`, `Guarantee`, `ReinsertPolicy` | **Entfernt (`D-34` Rev. 6):** `ErasureProfile`, `CheckpointTaintPolicy`. |

**Feature-Flags (`Cargo.toml`):** `default = ["embedded"]`, `embedded = []`.

### 2.3 Verträge (Concurrency, Durability, Determinismus)
- **Fehlertyp:** `contextra_types::ContextraError` (`size_of <= 24` B). Ungültige Builder-Konfigurationen (leere Passphrase, `dimension == 0`) schlagen beim `build()` fehl (Fail-Closed).
- **Thread-Safety:** `Contextra`, `AgentMemory` und `LlmQueryRewriter` sind `Send + Sync`. `EncryptionMode::Passphrase` nutzt `zeroize::Zeroizing<String>` und redaktiert `Debug`-Ausgaben (`[REDACTED]`).
- **Durability & Deletion (`D-34`, `D-37`):** Durchgereicht an `contextra-engine` (`TenantId::DEFAULT = TenantId(0)`, atomares `delete`, synchrones `drop_collection`, explizites `compact()`).
- **Determinismus:** `AgentMemory::remember` nutzt `IdGen`-Port (oder deterministischen `AtomicU64`-Fallback `fallback-{seq}`, niemals `Uuid::new_v4()`). `LlmQueryRewriter` hält keine Async-Locks.

### 2.4 Tatsächliche Workspace-Konsumenten
| Konsument | Beleg | Genutzt |
|---|---|---|
| `crates/contextra-mcp` | `crates/contextra-mcp/Cargo.toml:18` | `Contextra`, `ContextraConfig`, `ContextraBuilder`, `EncryptionMode`, `DistanceMetric`, `ContextraError`, `SearchResult` |
| `crates/contextra-bench` | `docs/SPEC.md` §3.1 | End-to-End-RAG-Benchmarks |
| `contextra-dev` (Dogfooding) | `docs/SPEC.md` §8.8 | Nutzt ausschließlich die Ring-4-Fassade `contextra` |

## 3. Importe (Externe Abhängigkeiten)
Gemäß `docs/SPEC.md` §3.1 darf `contextra` (Ring 4) ab `F3.1` (`D-28`) ausschließlich abhängen von:
`contextra-engine`, `contextra-ports`, `contextra-types`.

| Import | Wozu | Annahme dieses Crates |
|---|---|---|
| `contextra_engine` | `Contextra`, `ContextraConfig`, `Collection`, `Document`, `SearchResult`, `ProvenanceRecord`, `EmbeddingBackend` | `Contextra::open_with_config` validiert Path/Lock/Recovery; `delete`/`drop_collection`/`compact` folgen `docs/SPEC.md` §5 |
| `contextra_ports` | `IdGen`, `LlmTextGenerator`, `TextEmbeddingEngine`, `DriftStatusProvider`, `BoxFuture` | `Send + Sync`, deterministische IDs über `IdGen` |
| `contextra_types` | `ContextraError`, `Result`, `DistanceMetric`, `DocId`, `ScoredDocument`, `ScoredEntry`, `DurabilityMode` | `size_of::<ContextraError>() <= 24`; `DurabilityMode::{Synced, Buffered, MemoryOnly}` |
| `zeroize::Zeroizing` | Sicheres Nullen von Passphrasen im RAM | Zeroize-on-Drop |

## 4. Stabilitäts- & Breaking-Change-Regeln
- **Intern frei refaktorierbar:** `boot`-Phasen-Interna, `LlmQueryRewriter`-Prompt-Templates/Parser, Chunker-Interna (`<= 300 LOC`), private Builder-Felder.
- **Bricht Upstream (`contextra-mcp`, `contextra-bench`, `contextra-dev`):**
  - Änderungen an `open`, `open_with_config`, `builder`, `ContextraBuilder`-Methoden, `AgentMemory` und Root-Re-Exports.
  - Geplante Rückbau-Brüche (`F1.1`/`F1.2`): Entfernung von `ErasureProfile`, `CheckpointTaintPolicy`, `with_license_gate`, `PerformanceProfile`, `CollectionProfile`, `DeploymentTier` (`D-31`, `D-34` Rev. 6). `Erase*`-Kern-APIs bleiben erhalten.
  - `lib.rs` darf maximal `20 pub fn` exportieren.
