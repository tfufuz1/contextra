# SPEC.md — `contextra-infer-onnx` (interne Architektur & Entscheidungen)

> Stand: 2026-12-01 · Normative Basis: `docs/SPEC.md` (MSA v3.1, §3.1, §7.6, §9 `R3.1`, `D-32`, HEAD `a4dfa1e79`).
> Externe Grenze: `API.md` · Arbeitspakete: `PLAN.md` · Live-Status: `STATUS.md` · Regeln: `AGENTS.md`.

## 1. Architekturentscheidungen (`DEC-xx`)
- **DEC-01 Pure-Rust-Default & Feature-Gating (`onnx`).** Im Default-Build (`--no-default-features`) kompiliert das Crate vollständig ohne C/C++-Runtime (`ort`), `tokenizers` oder `ndarray`; `OnnxEmbedder`/`OnnxReranker` liefern fail-closed `Error::Unsupported`, während `FakeEmbedder`/`FakeReranker` voll lauffähig bleiben.
- **DEC-02 Workspace- & `ports-compat`-Integration (`R3.1`, `D-32`).** `contextra-infer-onnx` wird in `R3.1` in Root-`Cargo.toml` (`members`, exkl. `default-members`) und `capabilities.toml` (Ring 2, Klasse A, `may_depend_on = ['contextra-ports', 'contextra-types']`) aufgenommen und erhält ein optionales `ports-compat`-Feature für `contextra_ports::EmbeddingProvider`.
- **DEC-03 Synchrones Session-Modell (`spawn_blocking`-Pflicht beim Aufrufer).** `OnnxEmbedder` und `OnnxReranker` sind rein synchron (`parking_lot::Mutex<Session>`). Async-Aufrufer (z. B. `contextra-mcp`, `contextra-engine`) dürfen `embed`/`embed_batch`/`score` niemals direkt auf dem Tokio-Worker-Thread ausführen, sondern nutzen `tokio::task::spawn_blocking`.
- **DEC-04 Kryptografische Modellintegrität & Pfadsicherheit.** Vor dem Laden von Modell/Tokenizer prüft `validate()` optionale `ModelHash::{Blake3, Sha256}`-Prüfsummen. `verify_path_safety` verhindert Path-Traversal (in `WP-02` auch für absolute Pfade außerhalb `base` gehärtet).
- **DEC-05 Bereinigung toter Features.** Ungenutzte Features (`download = ["dep:reqwest"]`, `inspect`, `experimental`) werden entfernt, um die Supply-Chain-Fläche minimal zu halten.

## 2. Modul- & Abhängigkeitsgraph
| Modul (`src/`) | Verantwortung | Interne Importe | Interne Exporte |
|---|---|---|---|
| `error.rs` | `Error` (`#[non_exhaustive]`), `Result<T>` | – (Blatt) | `Error`, `Result` |
| `traits.rs` | Synchrone Adapter-Traits `Embedder`, `Reranker` | `error::Result` | `Embedder`, `Reranker` |
| `config.rs` | `ModelHash`, `verify_path_safety`, `PoolingMode`, `EmbedderConfig`, `RerankerConfig` | `error` | Konfig- & Validierungstypen |
| `fakes.rs` | Deterministische Test-Doubles `FakeEmbedder`, `FakeReranker` | `error`, `traits` | `FakeEmbedder`, `FakeReranker` |
| `embedder.rs` | `OnnxEmbedder` (Tokenisierung, Padding, `ort::Session`, Mean/CLS-Pooling, L2-Norm) | `config`, `error`, `traits` | `OnnxEmbedder` |
| `reranker/mod.rs` | `OnnxReranker` (Cross-Encoder + Sigmoid), `CrossEncoderReranker` | `config`, `error`, `traits`, `fakes` | `OnnxReranker`, `CrossEncoderReranker` |
| `lib.rs` | Re-Exports, `default_model_cache_dir`, `#![deny(missing_docs)]` | alle Module | Public Surface |

**Verbotene Abhängigkeiten:** Keine Abhängigkeit auf Ring 3/4 (`contextra-engine`, `contextra`, `contextra-mcp`) oder Ring 1 (`contextra-store`); kein `tokio` in `[dependencies]`; kein `unsafe` (`#![forbid(unsafe_code)]`).

## 3. Daten-Ownership & Zustandsmaschinen
- **Initialisierung:** `OnnxEmbedder::new` / `OnnxReranker::new` validiert zuerst `config.validate()` (inkl. `ModelHash::verify_file`), lädt danach `Tokenizer::from_file` und baut `ort::Session` mit `with_intra_threads(config.num_threads)`.
- **Batch-Inferenz (`OnnxEmbedder::embed_batch`):**
  1. Leerer Batch → `Ok(Vec::new())`.
  2. `tokenizer.encode_batch` → `seq_len = min(first_len, max_sequence_length)`.
  3. `seq_len == 0` → Nullvektoren der Länge `expected_dimension`.
  4. `Array2` (`input_ids`, `attention_mask`) → `session.lock().run(...)` → `last_hidden_state` (Shape `[B, S, H]`).
  5. Prüfung `H == expected_dimension` (sonst `Error::InvalidDimension`), `PoolingMode::{Mean, Cls}`, optionale L2-Normalisierung (`norm > 1e-6`).
- **Reranking (`OnnxReranker::score`):** Paar-Encoding `(query, doc)` → `logits` → `1.0 / (1.0 + (-raw_score).exp())`.

## 4. Concurrency-, Lock- & Durability-Modell
- **Locks:** Jeweils genau ein `Arc<parking_lot::Mutex<ort::Session>>` in `OnnxEmbedder` und `OnnxReranker`. Keine geschachtelten Locks; keine `.await`-Punkte im Crate.
- **Durability / Tenant-Isolation:** Zustandslose Inferenz ohne eigenen Storage; Read-Only-Zugriff auf Modell-/Tokenizer-Dateien.

## 5. Interne Schnittstellen-Tabelle
| Komponente | Datei | Signatur | Invarianten | Aufrufer |
|---|---|---|---|---|
| Config-Validierung | `src/config.rs` | `EmbedderConfig::validate(&self) -> Result<()>` | `expected_dimension > 0`, `max_sequence_length > 0`, `num_threads >= 1`, Hash-Check | `OnnxEmbedder::new` |
| Reranker-Validierung | `src/config.rs` | `RerankerConfig::validate(&self) -> Result<()>` | `max_length > 0`, `num_threads >= 1`, Hash-Check | `OnnxReranker::new` |
| Hash-Prüfung | `src/config.rs` | `ModelHash::verify_file(&self, path: &Path) -> Result<()>` | Case-insensitiver Hex-Vergleich | `validate()` |
