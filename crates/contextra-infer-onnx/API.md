# API.md — `contextra-infer-onnx` (externe Crate-Grenze)

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> Stand: 2026-12-01 · Normative Basis: `docs/SPEC.md` (MSA v3.1, §3.1, §7.6, §9 `F0.2`, `D-32`, HEAD `a4dfa1e79`).
> Legende: **IST** = im Code am HEAD beobachtet · **SOLL** = Zielzustand laut `docs/SPEC.md` und `SPEC.md` (`DEC-xx`).
> Interne Architektur: `SPEC.md` · Arbeitspakete: `PLAN.md` · Live-Status: `STATUS.md` · Governance: `AGENTS.md`.

## 1. Crate-Verantwortung & Non-Goals
- **Verantwortung:** Autarker Ring-2-Adapter (Klasse A) für In-Process-ONNX-Inferenz: lokale Transformer-Embeddings (`OnnxEmbedder`), Cross-Encoder-Reranking (`OnnxReranker`, `CrossEncoderReranker`), kryptografische Modell-Hash-Prüfung (`ModelHash`) sowie deterministische Offline-Fakes (`FakeEmbedder`, `FakeReranker`).
- **Non-Goals:** Keine HTTP-/Ollama-Clients (`contextra-infer-ollama`); kein Storage/WAL/MVCC; kein `unsafe` (`#![forbid(unsafe_code)]`, `#![deny(missing_docs)]`); kein `tokio` im Produktionspfad (rein synchron).

## 2. Konsumenten (Workspace)
| Crate | Dep-Art | Genutzte Symbole (Pfad) |
|---|---|---|
| *(IST: keine)* | – | **IST:** Noch nicht in Root-`Cargo.toml` `members` oder `capabilities.toml` aufgenommen. |
| `contextra-mcp` | `[dependencies]` (optional, **SOLL `F0.2`**) | Feature `onnx` in `contextra-mcp` bindet `OnnxEmbedder` (`EmbeddingProvider` via `ports-compat`) und `OnnxReranker`/`CrossEncoderReranker` ein (`docs/SPEC.md` §3.1, §7.6). |

## 3. Exporte (Public Surface)
Alle öffentlichen Typen sind synchron und `Send + Sync`. Im `onnx`-Pfad blockieren `embed`, `embed_batch` und `score` den aufrufenden Thread (inkl. `parking_lot::Mutex<Session>`); asynchrone Aufrufer müssen sie über `spawn_blocking` / einen begrenzten Compute-Pool ausführen. Keine eigene Persistenz/Durability.

### 3.1 Traits & Fehler (`src/traits.rs`, `src/error.rs`, `src/lib.rs`)
| Pfad & Signatur | Vor-/Nachbedingungen & Fehlersemantik | Concurrency & Determinismus |
|---|---|---|
| `trait Embedder: Send + Sync` (`src/traits.rs`) | `embed(&self, text: &str) -> Result<Vec<f32>>`, `embed_batch(&self, texts: &[&str]) -> Result<Vec<Vec<f32>>>` (Default-Loop), `dimension(&self) -> usize`. | `Send + Sync`; synchron/blockierend |
| `trait Reranker: Send + Sync` (`src/traits.rs`) | `score(&self, query: &str, docs: &[&str]) -> Result<Vec<f32>>` (Rückgabelänge == `docs.len()`). | `Send + Sync`; synchron/blockierend |
| `enum Error` (`src/error.rs`, `#[non_exhaustive]`) | `ModelNotFound`, `SecurityViolation`, `HashMismatch { path, expected, actual }`, `InvalidDimension { expected, actual }`, `Tokenization`, `Inference`, `Io`, `InvalidConfig`, `Unsupported`. Alias `Result<T>`. | `Send + Sync` |
| `default_model_cache_dir() -> PathBuf` (`src/lib.rs`) | Liefert `.contextra/models`. | Deterministisch |

### 3.2 Konfiguration & Sicherheit (`src/config.rs`)
| Pfad & Signatur | Vor-/Nachbedingungen & Fehlersemantik | Concurrency & Determinismus |
|---|---|---|
| `enum ModelHash` (`Blake3(String)`, `Sha256(String)`) | `verify_file(&self, path: &Path) -> Result<()>` → `HashMismatch` / `Io`. **Hinweis:** `Sha256` erfordert `feature = "onnx"`, sonst `Error::Unsupported`. | Synchron, I/O-lesend |
| `verify_path_safety(base: &Path, user_path: &Path) -> Result<PathBuf>` | Lehnt `..` (`Component::ParentDir`) mit `Error::SecurityViolation` ab. **IST-Lücke:** Absolute `user_path` werden noch nicht gegen `base` geclampt (`WP-02`). | Deterministisch |
| `enum PoolingMode` (`Mean` [Default], `Cls`) | Pooling-Strategie über `last_hidden_state`. | `Copy + Clone + Eq` |
| `struct EmbedderConfig` | `new(model_path, tokenizer_path, expected_dimension)` (`max_sequence_length=512`, `Mean`, `normalize_l2=true`, `num_threads=1`), `validate() -> Result<()>`. | `Clone` |
| `struct RerankerConfig` | `new(model_path, tokenizer_path)` (`max_length=512`, `num_threads=1`), `validate() -> Result<()>`. | `Clone` |

### 3.3 Embedder, Reranker & Fakes (`src/embedder.rs`, `src/reranker/mod.rs`, `src/fakes.rs`)
| Pfad & Signatur | Vor-/Nachbedingungen & Fehlersemantik | Concurrency & Determinismus |
|---|---|---|
| `struct OnnxEmbedder` (`src/embedder.rs`) | `new(EmbedderConfig) -> Result<Self>`, `config(&self) -> &EmbedderConfig`, `impl Embedder`. Ohne `feature = "onnx"`: `Error::Unsupported`. Prüft `hidden_dim == expected_dimension` (`InvalidDimension`). | `Send + Sync`; `Arc<Mutex<Session>>` (`parking_lot`) |
| `struct OnnxReranker` (`src/reranker/mod.rs`) | `new(RerankerConfig) -> Result<Self>`, `config(&self) -> &RerankerConfig`, `impl Reranker`. Ohne `feature = "onnx"`: `Error::Unsupported`. Sigmoid-Normalisierung auf `[0, 1]`. | `Send + Sync`; `Arc<Mutex<Session>>` (`parking_lot`) |
| `enum CrossEncoderReranker` (`Onnx(OnnxReranker)` \| `Fake(FakeReranker)`) | `passthrough() -> Self`, `from_config(RerankerConfig) -> Result<Self>`, `impl Reranker`. | `Send + Sync` |
| `struct FakeEmbedder` (`src/fakes.rs`) | `new(dimension: usize) -> Result<Self>` (`0` → `InvalidDimension`), `impl Embedder`. Deterministische L2-normalisierte BLAKE3-Vektoren. | `Clone + Send + Sync`; 100 % deterministisch |
| `struct FakeReranker` (`src/fakes.rs`) | `new() -> Self`, `Default`, `impl Reranker`. Deterministischer Token-Jaccard-Score in `[0.0, 1.0]`. | `Clone + Default + Send + Sync`; 100 % deterministisch |

**Feature-Flags (`Cargo.toml`):** `default = []`, `std = []`, `serde = ["dep:serde", "dep:serde_json"]`, `tracing = ["dep:tracing"]`, `onnx = ["dep:ort", "dep:tokenizers", "dep:ndarray", "dep:sha2"]`, `reranking = ["onnx"]`, sowie ungenutzte Alt-Flags `inspect`, `experimental`, `download = ["dep:reqwest"]` (**SOLL:** bereinigen; `ports-compat` für `contextra-ports`/`contextra-types` ergänzen).

## 4. Importe (Externe Abhängigkeiten)
| Quelle | Importierte Symbole | Zweck & Annahmen |
|---|---|---|
| *(IST: keine Workspace-Crates)* | – | **SOLL (`F0.2`):** Optional `contextra-ports` & `contextra-types` hinter `ports-compat` (`docs/SPEC.md` §3.1). |
| `ort` (opt., `onnx`) | `Session`, `Value`, `inputs!` | In-Process ONNX Runtime (`2.0.0-rc.12`, `download-binaries`, `tls-rustls`). |
| `tokenizers` (opt., `onnx`) | `Tokenizer` | HuggingFace `tokenizer.json` Batch-Encoding. |
| `ndarray` (opt., `onnx`) | `Array2` | Tensor-Erstellung `[batch_size, seq_len]`. |
| `blake3`, `sha2` (opt., `onnx`), `parking_lot`, `thiserror` | `Hasher`, `Sha256`, `Mutex`, `Error` | Hash-Verifikation, Fake-Embeddings, Session-Locking, Fehler. |

## 5. Stabilitäts- & Breaking-Change-Regeln
- **Frei refaktorierbar:** Internes Tensor-Batching, Padding-Strategien und Session-Pooling hinter `OnnxEmbedder` / `OnnxReranker`.
- **Breaking (erfordert Sync mit `contextra-mcp` / `SPEC.md`):** Änderungen an `Embedder`, `Reranker`, `EmbedderConfig`, `RerankerConfig`, `ModelHash`, `Error` oder Feature-Flags (`onnx`, `reranking`, `ports-compat`).
