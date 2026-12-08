# `contextra-rank` — Externe Schnittstellen-Spezifikation (`API.md`)

> **Rang 6 (`D-106`, `D-119`):** Diese Datei ist beschreibend und wird bei Bedarf neu erzeugt. Bei Widerspruch gelten `docs/SPEC.md`, das Register, `capabilities.toml` und die `PLAN.md` dieses Crates. Hinweise auf frühere Steuerdateien (`TASKS.md`, `AGENTS.md`) unten sind veraltet.

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> Normative Basis: [`docs/SPEC.md`](../../docs/SPEC.md) (MSA v3.1, §3.1–§3.2, §7.2, §9) · Stand: 2026-12-01

## 1. Crate-Verantwortung & Non-Goals

- **Verantwortung:** Reine, zustandslose Retrieval-Ranking- und Score-Fusions-Logik: gewichtete Reciprocal Rank Fusion (RRF / mRRF), Score-Normalisierung, Resonance-/Coherence-Bonus, Isotonische Kalibrierung (`IsotonicCalibrator`), Top-k-Selektion (`BoundedTopK`) und `ProvenanceRecord`.
- **Ring / Klasse:** Ring 0 / Klasse `A` (`#![forbid(unsafe_code)]`, `#![warn(missing_docs)]`).
- **Non-Goals:** Keine I/O, kein `tokio` in `[dependencies]`, keine Systemzeit (`R-3`), keine Hydration oder Storage-Zugriffe (`1× Hydration` erfolgt erst nach RRF in `contextra-engine`).
- **Rückbau-Hinweis (`D-33`, `WP F1.7`):** `dibud/`, `explain.rs`, `metrics.rs`, `fusion/global.rs`, `calibration/conformal.rs`, `calibration/platt.rs`, `drift.rs` und `local_types.rs` entfallen vollständig.

---

## 2. Exporte (Public Surface)

### 2.1 Feature-Flags (`Cargo.toml`)

| Feature | Default | Wirkung / Status |
| --- | --- | --- |
| `std` | Ja | Standardbibliothek |
| `types-compat` | Ja | Aktiviert `contextra-types` & `contextra-ports` (inkl. `From<RankError> for ContextraError`, `TryFrom<SearchResult> for ContextChunk`, `weights_to_signal_factors_types_compat`) |
| `dibud` | Nein *(entfällt in `F1.7`)* | Streaming-Fusion unter Zeit-/Kanalbudgets (`D-33`: wird entfernt) |

### 2.2 Fehler- & Result-Typen (`error.rs`)
- `#[non_exhaustive] pub enum RankError`:
  - `InvalidInput(String)` — z. B. `k < 1`, `NaN`/`Inf`-Scores
  - `Calibration(String)` — ungültiges Kalibrator-Format oder Trainingsfehler
  - `FusionFailed(String)` — Fusionsfehler
- `pub type Result<T> = core::result::Result<T, RankError>;`
- `#[cfg(feature = "types-compat")] impl From<RankError> for contextra_types::ContextraError` (alle Varianten mappen auf `ContextraError::invalid_input(...)`).

### 2.3 Fusion & Provenance (`fusion::*` & Crate-Re-Exports)
- **Kernfunktionen (`fusion/rrf.rs`, `fusion/normalized.rs`, `fusion/resonance.rs`):**
  - `pub fn rrf_fuse(ranked_lists: &[Vec<ScoredItem>], k: usize) -> Result<Vec<ScoredItem>>`
    - *Vorbedingung:* `k >= 1`, alle Scores endlich (`is_finite()`).
    - *Garantie:* Bit-exakt kommutativ unabhängig von der Listenreihenfolge durch sortierte Rang-Akkumulation in `f64`.
  - `pub fn weighted_reciprocal_rank_fusion(...)`, `weighted_reciprocal_rank_fusion_mrrf(...)`, `weighted_reciprocal_rank_fusion_with_options(...)`, `weighted_reciprocal_rank_fusion_with_priority(...)`
  - `pub fn fuse_search_results_with_strategy(...)`, `fuse_search_results_with_signal_strategies(...)`
  - `pub fn score_normalized_fusion_with_options(...)`, `weights_to_signal_factors(...)`
  - `#[cfg(feature = "types-compat")] pub fn weights_to_signal_factors_types_compat(...)`
  - `pub fn apply_resonance_bonus(...)`, `pub fn fuse_signals(...)`, `pub fn modulate_and_renormalize_weights(...)`, `pub fn g(x: f32) -> f32` (`x / (1 + |x|)`, `0.0` bei nicht-endlichem `x`).
  - **Normative RRF-Defaults (`docs/SPEC.md` §8.2):** `k_rrf = 60.0`, `w_vec = 1.0`, `w_text = 0.65`, `w_graph = 0.35` (per Query überschreibbar).
- **Kerntypen (`fusion/types.rs`, `fusion/signal.rs`, `fusion/topk.rs`, `fusion/provenance.rs`):**
  - `ScoredItem`, `SearchResult`, `SearchReport`, `FusedScore`, `Signal`, `SignalKind`, `SignalContribution`, `SignalCalibrationContext`, `MetadataMergePriority`
  - `ProvenanceRecord` (u. a. `vector_distance: Option<f32>`, `bm25_score: Option<f32>`, `graph_score: Option<f32>`, `rerank_score: Option<f32>`, Rang-Map), `ProvenanceBuilder`
  - `BoundedTopK` — partielle Top-k-Selektion ohne Vollsortierung.
  - `#[cfg(feature = "types-compat")] impl TryFrom<SearchResult> for contextra_types::ContextChunk`.

### 2.4 Kalibrierung (`calibration::*`)
- `pub enum Calibrator` (`Platt`, `Isotonic`, `Conformal` — nach `F1.7` verbleibt `Isotonic` bzw. `IsotonicCalibrator` als Zielkern gemäß `D-33`)
- `pub fn calibrate_score(raw: f32, calibrator: &Calibrator) -> Result<f32>`
  - *Fehlersemantik:* `RankError::InvalidInput` bei nicht-endlichem `raw`, `RankError::Calibration` bei unbekannter `format_version != 1`.
- `IsotonicCalibrator` (PAVA — Pool-Adjacent Violators Algorithm, garantiert monotone Transformation).

### 2.5 Abgekündigte Exporte (Entfernung in `WP F1.7`, `D-33`)
- `dibud::*`, `explain::*`, `metrics::*`, `drift::*`, `fusion::global::*`, `calibration::{conformal, platt}::*`, `local_types::*`, `calibration::isotonic::SystemClock`. **In neuem Code nicht mehr verwenden.**

### 2.6 Concurrency- & Determinismus-Vertrag
- Alle verbleibenden Kernstrukturen (`ProvenanceRecord`, `ScoredItem`, `SearchResult`, `IsotonicCalibrator`, `BoundedTopK`) sind `Send + Sync`, lock-frei und rein funktional/zustandslos (keine internen Mutexe, keine Systemzeit, keine Zufallszahlen).
- Deterministische Tie-Breaking-Sortierung nach Score + Dokument-ID; `rrf_fuse` akkumuliert in `f64` über sortierte Ränge.

### 2.7 Workspace-Konsumenten
- `crates/contextra-engine/` (Hybrid-Search-Pipeline: gewichtete RRF-Fusion & `ProvenanceRecord`)
- `crates/contextra-mcp/` (`contextra_explain` gibt `ProvenanceRecord` zurück)
- `benchmarks/contextra-bench/` (Ranking-Benchmarks)
- *(Hinweis: `crates/contextra-db/` entfällt in `WP F3.3` per `D-28`.)*

---

## 3. Importe (Externe Abhängigkeiten)

| Abhängigkeit | Genutzte Symbole | Zweck | Getroffene Annahmen |
| --- | --- | --- | --- |
| `contextra-types` *(optional via `types-compat`)* | `ContextraError`, `DocId`, `ContextChunk`, `MemoryLink`, `FusionWeights`, `FusionStrategy` | Fehlermapping, `ContextChunk`-Konvertierung, Domain-Typen | `ContextraError::invalid_input(...)` existiert (`R-6`: `Box<str>`-kompatibel) |
| `contextra-ports` *(optional via `types-compat`)* | Port-Kompatibilität | Optionale Trait-/Typ-Kompatibilität | Ring-0-frei |
| `serde`, `serde_json` | `Serialize`, `Deserialize`, `Value` | Serialisierung von `ProvenanceRecord`, `Calibrator`, `SearchResult`-Metadaten | Keine `bincode`-Abhängigkeit |
| `ahash` | `AHashMap` | Schnelle temporäre Score-Akkumulation | Endergebnisse werden vor Rückgabe deterministisch sortiert (`R-3`) |
| `thiserror` | `#[derive(Error)]` | `RankError` | `#[non_exhaustive]` bleibt gewahrt |

---

## 4. Stabilitäts- & Breaking-Change-Regeln

- **Frei intern refaktorierbar:** Interne Akkumulations-Container (`AHashMap` → `BTreeMap` oder sortierter `Vec`), interne Heap-Implementierung von `BoundedTopK`, private Hilfsfunktionen (`estimate_tokens`, `TopKCandidate`).
- **Breaking Changes (erfordern Abstimmung mit `contextra-engine`, `contextra-mcp`, `contextra-bench`):**
  1. Änderungen an `rrf_fuse`, `weighted_reciprocal_rank_fusion*`, `ProvenanceRecord`, `ScoredItem`, `SearchResult`.
  2. Änderung der Default-RRF-Gewichte (`k_rrf = 60.0`, `w_vec = 1.0`, `w_text = 0.65`, `w_graph = 0.35`).
  3. `WP F1.7`: Entfernung von `dibud`, `explain`, `metrics`, `drift`, `fusion/global`, `calibration/{conformal,platt}`, `local_types` — erfordert gleichzeitige Bereinigung evtl. verbliebener Aufrufer in `engine`/`mcp`/`contextra`.
