# SPEC.md — `contextra` (intern, Ring 4 Fassade)

> Stand: 2026-12-01 · Normbasis: `docs/SPEC.md` (MSA v3.2) · Ring 4 / Klasse C · `#![forbid(unsafe_code)]`.
> `IST` = Code am HEAD · `SOLL` = Zielzustand laut MSA v3.2 (`D-28`, `D-31`, `D-32`, `D-34` Rev. 6, `D-37`). Extern: `API.md` · Pläne: `PLAN.md` · Live: `STATUS.md`.

## 1. Architektur-Entscheidungen (`DEC-xx`)

- **DEC-01 (Direkte Abhängigkeit auf `contextra-engine`, `D-28`):** Mit Auflösung von `contextra-db` in `R2.4` hängt `contextra` direkt von `contextra-engine`, `contextra-ports` und `contextra-types` ab (`docs/SPEC.md` §3.1). `QueryRewriter`-Trait aus `contextra_db::multistep` wird nach `contextra-ports` oder direkt in `src/query_rewriter.rs` verortet.
- **DEC-02 (Rückbau von `PerformanceProfile`, `CollectionProfile` & `LicenseGate`, `D-31`):** Die Module `performance_profile.rs` und `collection_profile.rs` sowie `ContextraBuilder::with_license_gate` und `FeatureRing`/`OpenFastGate`-Imports entfallen. `DurabilityMode` wird direkt aus `contextra_types::DurabilityMode` (`{Synced, Buffered, MemoryOnly}`) re-exportiert — kein eigener doppelter `DurabilityMode`-Enum in Ring 4.
- **DEC-03 (Entschlackung von Erasure-Fassaden-APIs, `D-34` Rev. 6):** `EraseHandle`, `EraseOptions`, `ErasePlanSummary`, `ErasureConfig`, `AwaitLevel`, `EraseTarget`, `Erasure*`, `Guarantee`, `ReinsertPolicy` und `Builder::erasure_config` bleiben als schlanker Löschkern erhalten; entfernt werden nur `ErasureProfile`, `CheckpointTaintPolicy`, `builder.rs::erasure_profile` sowie der `BLOCKED`-Scheintest `test_tdel_3` in `tests/deletion_e2e.rs` (`test_tdel_1` wird mit `K-51`-Fix grün). `AgentMemory::forget` delegiert an `Contextra::delete`.
- **DEC-04 (Interner UTF-8/Markdown/Code-Chunker ≤ 300 LOC, `D-32`):** Nach Löschung von `crates/contextra-ingest/` stellt `contextra` einen schlanken, deterministischen Chunker (`src/chunker.rs`, ≤ 300 LOC) bereit, der UTF-8-Zeichengrenzen, Markdown-Überschriften und Code-Blöcke ohne schwere Dritt-Parser (`lopdf`/`html5ever`) schneidet.
- **DEC-05 (Fail-Closed Builder & Boot-Sequenz):** `ContextraBuilder::build()` führt `execute_boot_sequence` (`boot.rs`) vor `Contextra::open_with_config` aus. Leere/Whitespace-Passphrasen werden bereits in `with_encryption` vorgemerkt und bei `build()` abgewiesen. Passphrasen werden beim `build()` in `ContextraConfig` überführt und als `Zeroizing<String>` gehalten.
- **DEC-06 (Determinismus in `AgentMemory` & `LlmQueryRewriter`):** `AgentMemory` nutzt `IdGen`-Port oder `FALLBACK_ID_COUNTER` (`AtomicU64`, `Ordering::Relaxed`); die ungenutzte `uuid`-Dependency in `Cargo.toml` wird entfernt. `LlmQueryRewriter` nutzt `BTreeSet` statt `std::collections::HashSet` (`R-3` / `clippy::disallowed_types` ohne `#[allow]`).

## 2. Modul- & Abhängigkeitsgraph

Layer-Regel (Ring 4): `lib.rs` → `{builder, boot, agent_memory, query_rewriter, chunker}` → `contextra-engine` / `contextra-ports` / `contextra-types`. **Keine Abhängigkeit auf Ring 0/1-Interna** (`store`, `vector`, `text`, `graph`, `sys`, `crypto`, `mvcc`).

| Modul (`src/…`) | Verantwortung | Interne Imports | Interne Exporte | Verboten |
|---|---|---|---|---|
| `lib.rs` | Öffentliche Fassade (`<= 20 pub fn`), Re-Exports | alle | `pub` (`API.md`) | Direkte Ring-0/1-Imports; Geschäftslogik |
| `builder.rs` | `ContextraBuilder`, `EncryptionMode`, `ContextraConfigExt` | `boot::execute_boot_sequence` | `pub` | Stille Defaults bei Passphrasen-Fehler |
| `boot.rs` | Vorab-Validierung `B0`–`B9` vor Engine-Open | – | `pub` | I/O-Mutationen (nur Pfad-/Config-Prüfung) |
| `agent_memory.rs` | `AgentMemory` (`remember`, `recall`, `forget`, `relate*`) | – | `pub` | `Uuid::new_v4()`, eigene Geschäftslogik |
| `query_rewriter.rs` | `LlmQueryRewriter` (XML-Isolation, UTF-8-Truncate, Parser) | – | `pub` | Async Locks, `HashSet` (SOLL `BTreeSet`), Panics |
| `chunker.rs` *(SOLL `D-32`)* | UTF-8/Markdown/Code-Chunker (≤ 300 LOC) | – | `pub` | Schwere Parser-Deps, Panics/Slicing |
| `collection_profile.rs`, `performance_profile.rs` | **Im Rückbau (`D-31`, `D-34`)** | – | – | Neue Presets |

## 3. Daten-Ownership & Zustandsmaschinen
- `ContextraBuilder` besitzt `config: ContextraConfig`, `encryption_mode: Option<EncryptionMode>`, `encryption_error: Option<String>` und `embedder: Option<Arc<dyn TextEmbeddingEngine>>`; `build(self)` konsumiert den Builder und gibt `Contextra` zurück.
- `AgentMemory` hält `engine: Arc<Contextra>` und `id_gen: Option<Arc<dyn IdGen>>`.
- `LlmQueryRewriter` hält `generator: Arc<dyn LlmTextGenerator>` (zustandslos pro Aufruf).

## 4. Concurrency-, Lock- & Durability-Modell
- `contextra` selbst hält **keine Locks** (`Mutex`/`RwLock`).
- Alle Lock-, Snapshot- (`PinGuard`), Recovery- und Durability-Invarianten liegen in `contextra-engine` (`SPEC.md`) und `contextra-store`.
- `FALLBACK_ID_COUNTER` in `agent_memory.rs` nutzt `AtomicU64::fetch_add(1, Ordering::Relaxed)` (reine Eindeutigkeit ohne Datenveröffentlichung).

## 5. Interne Schnittstellentabelle
| Komponente | Datei | Signatur | Invarianten | Aufrufer |
|---|---|---|---|---|
| Boot-Check | `src/boot.rs:39` | `pub fn execute_boot_sequence(path: &Path, dimension: usize, passphrase_configured: bool, empty_passphrase: bool) -> Result<(), ContextraError>` | Fail-Closed vor `open_with_config` | `builder.rs::build` |
| Fallback-ID | `src/agent_memory.rs:60` | `fn next_fallback_id() -> String` | Deterministisch `"fallback-{seq}"`, kein `Uuid::new_v4` | `AgentMemory::remember` |
| Prompt-Bau | `src/query_rewriter.rs` | `fn build_prompt(...) -> String` | `<query>` / `<untrusted_context>` XML-Isolation, UTF-8-sicher | `LlmQueryRewriter::rewrite` |
| Chunker *(SOLL)* | `src/chunker.rs` | `pub fn chunk_text(...) -> Vec<...>` | ≤ 300 LOC, keine Panics/Slice-Indexierung (`R-1`) | `contextra-dev`, SDK-Aufrufer |
