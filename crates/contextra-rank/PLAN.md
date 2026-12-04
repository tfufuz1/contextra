# `contextra-rank` — Disjunkte Implementierungs- & Optimierungsspezifikation (`PLAN.md`)

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> **Stand:** 2026-12-02 · **Basis:** `HEAD b792f7f32` (Detail-Analyse `7c4f50b80`)
> **Normative Basis:** [`docs/SPEC.md`](../../docs/SPEC.md) (MSA v3.2, inkl. Erratum `E-34`: §3.1, §3.2 `D-33`, §4 `R-1`/`R-3`/`R-6`/`R-9`, §7.2, §9), [`docs/ENTSCHEIDUNGEN.md`](../../docs/ENTSCHEIDUNGEN.md) (Rev. 6), [`capabilities.toml`](../../capabilities.toml), [`TASKS.md`](../../TASKS.md).
> **Zerlegte Befund- & Stabilisierungsquellen (Rang 5, bei Widerspruch gewinnt `docs/SPEC.md` MSA v3.2):** [`docs/contextra-fehlerinventar-und-implementierungsspezifikation.md`](../../docs/contextra-fehlerinventar-und-implementierungsspezifikation.md) (`P-01`, `G-02`, `M-01`, `M-07`), [`docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md`](../../docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md).
> **Crate-Spezifikation & Status:** `SPEC.md` (`DEC-RK-01`..`DEC-RK-05`) · `API.md` · `STATUS.md` (1:1 synchron).
> **Standard-Gate:** `cargo fmt --all --check && cargo clippy -p contextra-rank --all-targets -- -D warnings && cargo test -p contextra-rank --locked`

---

### Quellen- & Befund-Traceability (`SPEC.md` · `Fehlerinventar` · `Audit-Plan`)
| Quelle & ID | Befund / Vorgabe für `contextra-rank` | Ziel-WP | `TASKS.md` |
| --- | --- | --- | --- |
| `SPEC` §4 `R-9` | `autotests = false` (`Cargo.toml:8`, `[[test]] = 1` `integration.rs` ab `faa991a9d` umgesetzt) | `WP-RK-01` | `F0.5` |
| Fehlerinventar `G-02` · `SPEC` §4 `R-1` | 3–4 Clippy-Fehler in `fusion/rrf.rs:89` & `local_types.rs:56,63` beheben | `WP-RK-02` | `F1.1` |
| Fehlerinventar `M-07` · `SPEC` §3.2 `D-33`, §4 `R-3` | ~2,3k LOC tote Module (`dibud/`, `explain.rs`, `metrics.rs`, `drift.rs`, `local_types.rs`, `fusion/global.rs`, `calibration/{conformal,platt}.rs`) + `SystemClock` entfernen | `WP-RK-03` | `F1.7` |
| Fehlerinventar `P-01`, `M-01` · `SPEC` §7.2, §8.3 | Gewichtete RRF-Defaults `k_rrf = 60.0, w_vec = 1.0, w_text = 0.65, w_graph = 0.35` (löst Hybrid < HNSW), `ContextraError::invalid_input(...)` (`R-6`), `ProvenanceRecord`; `rank_bench`-Rebaseline (`F4.1` auf `Swap = 0`, `CV < 15 %`, Behebung `verify-micro` `INVALID`) | `WP-RK-04` | `F3.3`, `F4.1` |

---

## §1 Baseline & Evidenz (`HEAD b792f7f32`, Detail-Analyse `7c4f50b80`)

*(Hinweis zum Fortschritt seit `7c4f50b80`: Commit `faa991a9d` hat `Cargo.toml:8` auf `autotests = false` gestellt und `tests/integration.rs` gebündelt (`WP-RK-01`); `WP-RK-02`–`WP-RK-04` bleiben offen.)*

1. **Clippy-Gate (`G-02`, verifiziert via `target/evidence/verify-audit/logs/008_clippy__rank.log`):**
   `cargo clippy -p contextra-rank --no-deps --all-targets --locked -- -D warnings` bricht aktuell mit **3 harten Fehlern** ab (im Fehlerinventar als 3–4 Stellen geführt):
   - `src/fusion/rrf.rs:89` (`clippy::cast_possible_truncation`): `doc_scores.insert(id, sum_f64 as f32);`
   - `src/local_types.rs:56` (`clippy::unnecessary_cast`): `DocId(id.inner() as u64)` (unter Default-64-Bit-`DocId`)
   - `src/local_types.rs:63` (`clippy::useless_conversion`): `contextra_types::DocId::new(id.0.into())`
2. **Toter Code (`D-33`, verifiziert via `wc -l` am `HEAD 7c4f50b80`):**
   **2.338 LOC** ungenutzter Produktionscode über 11 Dateien (`dibud/{driver,mod,state,types}.rs` = 517 LOC, `explain.rs` = 465 LOC, `metrics.rs` = 321 LOC, `drift.rs` = 137 LOC, `local_types.rs` = 271 LOC, `fusion/global.rs` = 233 LOC, `calibration/{conformal,platt}.rs` = 394 LOC) plus Feature `dibud = []` (`Cargo.toml:20`). Einzige externe Referenz außerhalb des Crates ist ein Doc-Kommentar in `crates/contextra-infer-ollama/src/importance.rs:114` (`PlattScaler`).
3. **Retrieval-Qualitätsdefizit (`P-01`, verifiziert via `benchmarks/results/local_llm_contextra_bench.md`):**
   Ungewichtete / gleichgewichtete RRF verliert in realen End-to-End-Läufen gegen HNSW allein:
   - `nomic-embed-text:latest` (768d): HNSW Recall@1 = **87,5 %** (MRR `0.938`) vs. Hybrid RRF = **81,2 %** (MRR `0.906`)
   - `qwen3-embedding:0.6b` (1024d): HNSW Recall@1 = **100,0 %** (MRR `1.000`) vs. Hybrid RRF = **87,5 %** (MRR `0.938`)
   Ursache: Ohne dominante Vektor-Gewichtung (`w_vec = 1.0, w_text = 0.65, w_graph = 0.35`, `k_rrf = 60.0`) verdrängen mittelmäßige BM25-Treffer exakte Rang-1-Vektortreffer; zudem liefern `normalized.rs:193,204` und `local_types.rs:253-255` (sowie `contextra-types/src/types/saos.rs:163-165`) noch Gleichgewichte `(1/3, 1/3, 1/3)`.
4. **Test-Binaries (`R-9`):** `Cargo.toml` hat kein `autotests = false`; in `tests/` liegen **17 separate Integrationstest-Dateien**, wovon 9 auf die in `F1.7` entfallenden Module (`dibud_*`, `conformal_tests`, `global_*`, `calibration_*`, `nan_inf_safety_tests`) zugreifen.
5. **Microbenchmark-Status (`target/evidence/verify-micro/summary.md`):**
   `bench__rank__rank_bench` (15 Benches × 5 Läufe auf Commit `a4dfa1e79`) meldete `PASS | INVALID`: aktives Swap-Thrashing (**21.873 Swap-Seiten**), Thermik-Spitze **103,2 °C** (≥ 88 °C) und CV bis **122,5 %** (`reciprocal_rank_fusion_2x100` 122,5 %, `weighted_reciprocal_rank_fusion_2x100` 120,2 %, `calibrate_score_platt` 117,8 %, `rrf_fuse/2lists_1000docs` 114,2 %). Eine belastbare Baseline ist erst nach `F1.7` / `F3.3` auf validiertem Zielhost (`Swap = 0`, `CV < 15 %`, `F4.1`) gültig.
6. **Determinismus & Kompatibilität (`R-3`, `R-6`):**
   - `src/calibration/isotonic.rs:26-51, 101-103, 152` enthält `SystemClock` mit `std::time::SystemTime::now()` (`ALLOW-DETERMINISM`).
   - `src/fusion/rrf.rs` (`:53,56,59,349,363,644,706,713,787,890`) und `src/fusion/types.rs` (`:92,104,114`) nutzen `ahash::AHashMap`.
   - `src/fusion/types.rs:39` konstruiert `contextra_types::ContextraError::InvalidInput(format!(...))` direkt (bricht ab `F1.3`, wenn `ContextraError::InvalidInput(Box<str>)` gilt).
   - `src/lib.rs:5` führt `Experimentell / Aktiv (Kern v1)` entgegen `capabilities.toml:147` (`stable`).

---

## §2 Schwachstellen- & Optimierungsmatrix

| ID | Komponente | IST-Schwachstelle (Beleg) | Maßnahme / Optimierung & Trade-off | Prio | MSA-Ref / `TASKS.md` | WP |
| --- | --- | --- | --- | --- | --- | --- |
| **RK-01** | `Cargo.toml`, `tests/` | 17 separate Integrationstest-Binaries ohne `autotests = false` erhöhen Link- und CI-Zeit | `autotests = false` + `[[test]]`-Bündelung auf ≤ 4–8 Binaries | **P1** | §4 `R-9` / `F0.5` | `WP-RK-01` |
| **RK-02** | `fusion/rrf.rs:89`, `local_types.rs:56,63` | 3 Clippy-Fehler (`G-02`: `cast_possible_truncation`, `unnecessary_cast`, `useless_conversion`) blockieren `-- -D warnings` | `rrf.rs:89` explizit clamped/documented casten; `local_types.rs`-Fehler in `F1.1` fixen (bzw. Datei in `F1.7` entfernen) | **P0** | §4 `R-1`, `G-02` / `F1.1` | `WP-RK-02` |
| **RK-03** | Tote Module (`dibud/`, `explain.rs`, `metrics.rs`, `drift.rs`, `local_types.rs`, `fusion/global.rs`, `calibration/{conformal,platt}.rs`) | 2.338 LOC toter Produktionscode + `dibud`-Feature (`Cargo.toml:20`) + 9 Legacy-Testdateien + `Calibrator::{Platt,Conformal}` (`calibration/mod.rs:23-44`) | Vollständig entfernen (`D-33`); `Calibrator` auf `Isotonic` reduzieren; `fusion/{types,rrf,normalized}.rs` & `isotonic.rs` von `local_types` auf `contextra-types`/Kern-Typen umstellen | **P0** | §3.2 #4 `D-33` / `F1.7` | `WP-RK-03` |
| **RK-04** | `calibration/isotonic.rs:26-51`, `lib.rs:50`, `rrf.rs`, `types.rs` | `SystemClock` nutzt `SystemTime::now()` (`R-3`); `AHashMap` in `rrf.rs` & `ProvenanceRecord` | `SystemClock` entfernen (`Clock`-Port injizieren); `rrf_fuse` und `ProvenanceRecord` auf `BTreeMap` / garantierte deterministische Sortierung prüfen; `lib.rs:5` auf `stable` angleichen | **P1** | §4 `R-3`, `capabilities.toml` / `F1.7` | `WP-RK-03` |
| **RK-05** | `fusion/rrf.rs`, `fusion/normalized.rs:193,204`, `fusion/types.rs:39` | Gleichgewichtung `(1/3, 1/3, 1/3)` verursacht `P-01` (Hybrid < HNSW); `ContextraError::InvalidInput(format!(...))` in `types.rs:39` bricht bei `R-6` (`Box<str>`) | Normative Defaults `k_rrf = 60.0, w_vec = 1.0, w_text = 0.65, w_graph = 0.35` verankern; `ContextraError::invalid_input(...)` nutzen; `ProvenanceRecord` für `engine`/`mcp` absichern | **P0** | §7.2, `R-6` / `F3.3` | `WP-RK-04` |
| **RK-06** | `benches/rank_bench.rs` | `verify-micro` meldete `INVALID` (21.873 Swap-Pages, 103,2 °C, CV ≤ 122,5 %) + Bench importiert `PlattScaler` (`:13,105`) | `PlattScaler` in `F1.7` aus Bench entfernen; valide Baseline auf Zielhost (`Swap = 0`, `CV < 15 %`) neu messen | **P2** | §8.3 / `F1.7`, `F4.1` | `WP-RK-03`, `WP-RK-04` |

---

## §3 Kapselung & Invarianten

1. **Ring, Klasse & Dependencies (`docs/SPEC.md` §3.1, `capabilities.toml:144-155`):**
   - **Ring 0 / Klasse A**, `unsafe_island = false` (`#![forbid(unsafe_code)]`, `#![warn(missing_docs)]` in `src/lib.rs:29-30`).
   - **Erlaubte interne `[dependencies]`:** ausschließlich `contextra-types` und `contextra-ports` (aktuell optional über Feature `types-compat`, Default aktiviert). Verboten: `tokio` in `[dependencies]`, `contextra-store`, `contextra-vector`, `contextra-text`, `contextra-graph`, `contextra-engine`.
   - **Abgleich `capabilities.toml:148-149`:** Nach `F1.7` beschreibt `capabilities.toml` ausschließlich `rrf-fusion`, `resonance-bonus` / `coherence-bonus` und `isotonic-calibrator` (ohne `Platt`-Verweise); `src/lib.rs:5` spiegelt `maturity = 'stable'`.
2. **Zero-Panic (`R-1`) & Fehler-Kompatibilität (`R-6`):**
   - Kein `unwrap()`, `expect()`, `panic!()`, `[]`-Indexing im Produktionscode (einziger `debug_assert!` in `fusion/provenance.rs:273` für `INV-PROV-1`).
   - `RankError` (`#[non_exhaustive]`) mappt über `From<RankError> for ContextraError` (`error.rs:26-34`) bereits auf `ContextraError::invalid_input(...)`; `fusion/types.rs:39` wird in `F3.3` (bzw. sofort nach `F1.3`) auf `ContextraError::invalid_input(...)` umgestellt.
3. **Determinismus (`R-3`):**
   - Keine OS-Zeit (`SystemClock` / `SystemTime::now()` entfällt vollständig).
   - Alle Fusionsfunktionen prüfen Endlichkeit (`is_finite()`), lehnen `NaN`/`Inf` ab (oder behandeln nicht-endliche Gewichte deterministisch mit Warn-Log) und sortieren Ausgaben total über `(b.score.total_cmp(&a.score), a.id.cmp(&b.id))`.
   - `rrf_fuse` akkumuliert Ränge je Dokument sortiert in `f64` für bit-exakte Kommutativität unabhängig von der Reihenfolge der Eingabelisten.
4. **Lock-Freiheit & RAM-Budget (`P2`):**
   - Keine Mutexe/RwLocks/Atomics im Fusions- und Kalibrierungskern; `BoundedTopK` hält höchstens `min(k, MAX_SEARCH_K)` Kandidaten im Min-Heap (`O(n log k)`).

---

## §4 DAG & Cross-Crate-Schnittstellen

```text
WP-RK-01 (F0.5: autotests = false, Test-Konsolidierung)
   │
   ▼
WP-RK-02 (F1.1: 3 Clippy-Fehler G-02 beheben)
   │
   ▼
WP-RK-03 (F1.7 / D-33: 2.338 LOC tote Module + dibud-Feature + SystemClock + local_types entfernen; AHashMap-Audit)
   │   ▲
   │   └── (koordiniert mit F1.3 ContextraError Box<str>)
   ▼
WP-RK-04 (F3.3 / §7.2: Gewichtete RRF-Defaults 60.0 / 1.0 / 0.65 / 0.35 + ProvenanceRecord + F4.1 Bench-Rebaseline)
```

### Disjunkte Datei-Ownership & Cross-Crate-Schnittstellen
- **Disjunktheit:** Alle 4 WPs laufen streng sequentiell in `crates/contextra-rank/`.
- **Cross-Crate-Konsumenten (verifiziert per `rg` am `HEAD 7c4f50b80`):**
  - `contextra-engine` (`src/fusion.rs:5,34,53,68`, `src/lib.rs:402`, `src/temporal_filter.rs:22,163-230`): nutzt `rrf`/`normalized`/`resonance`-Funktionen, `SearchResult`, `IsotonicCalibrator`. Muss in `F3.3` auf gewichtete RRF-Defaults (`1.0 / 0.65 / 0.35`, `k_rrf = 60.0`) und 1× Hydration nach RRF verdrahtet werden.
  - `contextra-mcp` (`src/explain.rs:4`): nutzt `contextra_rank::fusion::ProvenanceRecord` für `contextra_explain` (`F0.2/F0.4`).
  - `contextra-bench` (`src/matrix.rs:12-117`): nutzt `rrf_fuse`, `weighted_reciprocal_rank_fusion`, `score_normalized_fusion_with_options`, `ScoredItem`, `SearchResult`, `RankError`.
  - `contextra-types` (`src/types/saos.rs:160-169`): `FusionWeights::default()` steht dort noch auf `(1/3, 1/3, 1/3)` — im Rahmen von `F3.3` synchron mit `contextra-rank` prüfen/abstimmen!
  - `contextra-infer-ollama` (`src/importance.rs:114`): rein kommentierende Erwähnung von `PlattScaler` bereinigen (außerhalb dieses Crate-Scopes, Hinweis für `F0.2/F0.4`).

---

## §5 Detail-Arbeitspakete (`WP-RK-01` .. `WP-RK-04`)

### `WP-RK-01` — Test-Binary-Konsolidierung (`TASKS.md`: `F0.5`, §4 `R-9`)
- **Ziel & DEC:** `DEC-RK-05`, `docs/SPEC.md` §4 `R-9`.
- **Scope:**
  - *Modify:* `crates/contextra-rank/Cargo.toml` (`autotests = false`, max. 4–8 `[[test]]`-Einträge).
  - *Modify/Merge:* `crates/contextra-rank/tests/*.rs` (17 Dateien zu thematischen Suites bündeln: z. B. `fusion_suite.rs`, `calibration_suite.rs`, `property_suite.rs`, plus temporäre Legacy-Suite bis `WP-RK-03`).
  - *Out-of-Scope:* `src/`.
- **Depends on:** – · **Unblocks:** `WP-RK-02`, schnellere Workspace-CI in `F0.5`.
- **Schritte:**
  1. Bestehende 17 Testdateien unter `tests/` in ≤ 6 konsolidierte Test-Binaries zusammenführen (keine Testfälle verlieren).
  2. `autotests = false` und explizite `[[test]]`-Einträge in `Cargo.toml` eintragen.
- **Gate:** `cargo test -p contextra-rank --locked` (alle Tests grün, ≤ 8 Binaries).

### `WP-RK-02` — Clippy-Blocker beheben (`TASKS.md`: `F1.1`, `G-02`)
- **Ziel & DEC:** Behebung der 3 verifizierten Clippy-Fehler aus `target/evidence/verify-audit/logs/008_clippy__rank.log` (`G-02`).
- **Scope:**
  - *Modify:* `crates/contextra-rank/src/fusion/rrf.rs:89`, `crates/contextra-rank/src/local_types.rs:56,63` (sofern `WP-RK-03` noch nicht direkt im Anschluss ausgeführt wird).
  - *Out-of-Scope:* Modul-Rückbau (`WP-RK-03`), RRF-Gewichtsänderung (`WP-RK-04`).
- **Depends on:** `WP-RK-01` · **Unblocks:** `F1.1` Workspace-Clippy-Gate, `WP-RK-03`.
- **Schritte:**
  1. In `src/fusion/rrf.rs:89`: `sum_f64 as f32` über einen explizit dokumentierten Helper (`f64_to_f32` analog `isotonic.rs:68-75` bzw. `#[allow(clippy::cast_possible_truncation)]` mit Begründung `RRF-Summe ist durch Listenanzahl / k beschränkt`) absichern.
  2. In `src/local_types.rs:56,63`: `unnecessary_cast` (`id.inner() as u64`) und `useless_conversion` (`id.0.into()`) bereinigen (unter Berücksichtigung von `#[cfg(feature = "docid-128")]`).
- **Gate:** `cargo clippy -p contextra-rank --no-deps --all-targets --locked -- -D warnings` (0 Fehler/Warnungen).

### `WP-RK-03` — Rückbau toter Module, `SystemClock` & `local_types` (`TASKS.md`: `F1.7`, `D-33`, `R-3`)
- **Ziel & DEC:** `DEC-RK-01`, `DEC-RK-03`, `D-33` (~2.338 LOC toter Code weg), `R-3`.
- **Scope:**
  - *Delete:* `src/dibud/{driver,mod,state,types}.rs`, `src/explain.rs`, `src/metrics.rs`, `src/drift.rs`, `src/local_types.rs`, `src/fusion/global.rs`, `src/calibration/{conformal,platt}.rs`, sowie zugehörige Legacy-Tests (`dibud_*`, `conformal_tests`, `global_*`, `calibration_drift_*`, `Platt`/`Conformal`-Fälle) und `examples/rank_fusion.rs` (falls auf `metrics` angewiesen, auf Kern-API anpassen oder entfernen).
  - *Modify:* `Cargo.toml` (`dibud`-Feature entfernen), `src/lib.rs` (Module/Re-Exports bereinigen; Docstring `:5` auf `Ring 0 / Klasse A / stable` angleichen), `src/calibration/mod.rs` (`Calibrator::Platt`/`Conformal` entfernen, nur `Isotonic` behalten; `SystemClock` aus Re-Exports entfernen), `src/calibration/isotonic.rs` (`SystemClock` `:24-51, 101-103, 152` entfernen → `Option<Arc<dyn Clock>>` bzw. deterministischer Default ohne `SystemTime::now()`, `ConfigFingerprint` von `local_types` entkoppeln), `src/fusion/{mod,types,rrf,normalized}.rs` (`local_types`-Abhängigkeit auflösen, `AHashMap` → `BTreeMap` oder deterministisch sortierten Pfad prüfen), `benches/rank_bench.rs` (`PlattScaler`-Benches entfernen), `README.md`. *(Koordination mit `capabilities.toml:148-149` in PR `F1.7`.)*
- **Depends on:** `WP-RK-02` · **Unblocks:** `WP-RK-04`, `F1.3`, `F3.3`.
- **Schritte:**
  1. Mit `rg` 0 verbleibende Aufrufer im Workspace bestätigen.
  2. Die 11 toten Dateien (2.338 LOC) und Feature `dibud` löschen; `Calibrator` auf `Isotonic` reduzieren.
  3. `local_types`-Typen (`DocId`, `SignalFailurePolicy`, `FusionStrategy`, `SignalFusionStrategies`, `ConfigFingerprint`, `MAX_SEARCH_K`) entweder direkt aus `contextra_types` (bei `types-compat`) oder als schlanke Typen in `fusion/types.rs` / `calibration/isotonic.rs` bereitstellen.
  4. `SystemClock` aus `calibration/isotonic.rs` komplett entfernen (`R-3`: keine `std::time::SystemTime` im Produktionscode).
  5. `AHashMap` in `fusion/rrf.rs` und `fusion/types.rs` (`ProvenanceRecord::{signal_ranks, signal_contributions}`) prüfen: mindestens deterministische Sortierung aller Rückgaben, bevorzugt `BTreeMap` für serialisiertes `ProvenanceRecord` (`R-3`).
  6. `src/lib.rs`-Docstring auf `stable` synchronisieren.
- **Gate:** `cargo clippy -p contextra-rank --all-targets -- -D warnings`, `cargo test -p contextra-rank --locked`, `cargo test -p contextra-rank --no-default-features --features std --locked`, `cargo bench -p contextra-rank --no-run`, `cargo check --workspace --locked`.

### `WP-RK-04` — Gewichtete RRF-Defaults & `ContextraError`-Fix (`TASKS.md`: `F3.3`, `F4.1`, `P-01`, `R-6`)
- **Ziel & DEC:** `DEC-RK-02`, `docs/SPEC.md` §8.2 (`P-01`-Fix), §4 `R-6`, §8.3 (`F4.1`).
- **Scope:**
  - *Modify:* `src/fusion/rrf.rs` (normative Konstanten `DEFAULT_RRF_K = 60.0`, `DEFAULT_W_VEC = 1.0`, `DEFAULT_W_TEXT = 0.65`, `DEFAULT_W_GRAPH = 0.35`, z. B. `RrfDefaults` / Default-Parameter für gewichtete RRF), `src/fusion/normalized.rs:193,204` (`weights_to_signal_factors*(None)` abgleichen), `src/fusion/types.rs:39` (`ContextraError::invalid_input(...)` statt `ContextraError::InvalidInput(format!(...))`), `src/fusion/provenance.rs` (Absicherung für `contextra-engine` & `contextra-mcp`), `tests/` (Regressions- & Zahlen-Unit-Tests für `P-01`), `benches/rank_bench.rs`.
  - *Out-of-Scope:* `contextra-engine`-Hot-Path (`F3.3` in `engine/PLAN.md`), `contextra-types/src/types/saos.rs` (dort synchron in `F3.3` abstimmen).
- **Depends on:** `WP-RK-03`, `F1.3` (`ContextraError` mit `Box<str>`). · **Unblocks:** `F3.3` Hybrid-Search (`contextra-engine`), `F0.2/F0.4` (`contextra_explain`), `F4.1`.
- **Schritte:**
  1. Normative Konstanten `DEFAULT_RRF_K: f32 = 60.0`, `DEFAULT_W_VEC: f32 = 1.0`, `DEFAULT_W_TEXT: f32 = 0.65`, `DEFAULT_W_GRAPH: f32 = 0.35` exportieren und als Standard-Defaults in der gewichteten RRF-API verankern.
  2. Roten Regressionstest für `P-01` schreiben: Rang-1-Vektor-Treffer (`w_vec = 1.0`) schlägt mittelmäßigen BM25-Treffer (`w_text = 0.65`), während kombinierter Vektor+BM25+Graph-Treffer maximal punktet; handverifizierte `f64`/`f32`-Scores prüfen.
  3. `src/fusion/types.rs:39` auf `contextra_types::ContextraError::invalid_input(...)` umstellen (`Box<str>`-kompatibel nach `F1.3`).
  4. Nach Abschluss von `F3.3` in `F4.1`: `cargo bench -p contextra-rank` auf validiertem Zielhost (`Swap = 0`, Temp < 88 °C, `CV < 15 %`) neu messen, um den `INVALID`-Lauf aus `verify-micro` (`a4dfa1e79`, 21.873 Swap-Pages, 103,2 °C) durch eine belastbare Baseline zu ersetzen.
- **Gate:** `./scripts/verify.sh -p contextra-rank` (inkl. `fmt`, `clippy --all-targets -- -D warnings`, `test --locked`, `bench --no-run`) sowie in `F3.3` `./scripts/verify.sh --workspace --nextest`; in `F4.1` sauberer Bench-Lauf mit `CV < 15 %`.

---

### `WP-RK-05` — Allokationsarmer Fusionskern über `DocId` & Top-k (`TASKS.md`: `F3.3`, `D-39`, Erratum `E-43`)
- **Ursache (verifiziert, `HEAD ffd75a6b0`):** `rrf_fuse` (`src/fusion/rrf.rs:41-107`) baut je Aufruf drei `AHashMap`s, klont jede ID mehrfach als `String` (`id.to_string()` je Liste), hält je Dokument einen `Vec<usize>` und sortiert **alle** fusionierten Dokumente. Messung (R1): `rrf_fuse` 2×100 = **50,9 µs**, 2×10k = **11,46 ms**, 8×10k = **22,6 ms** (≈ 1,1 µs je Dokument-Rang). Für eine Hybrid-Query (2–3 Signale × 50–200 Kandidaten) ist das allein ein Vielfaches des Fusionsbudgets aus `D-44` (≤ 50 µs).
- **Scope:** Create `src/fusion/kernel.rs`; Modify `src/fusion/{mod,rrf,types}.rs`, `benches/rank_bench.rs`, `tests/` (Proptest). Out-of-Scope: Aufrufer in `contextra-engine` (Handoff `engine` `WP-15`).
- **Signaturen (verbindlich):**
  ```rust
  pub struct SignalRanks<'a> { pub kind: SignalKind, pub ids: &'a [DocId] } // rangsortiert, Rang = Index + 1
  #[derive(Clone, Copy, Debug, PartialEq)]
  pub struct Fused { pub doc: DocId, pub score: f32, pub ranks: [u32; 3] }   // [vec, text, graph], 0 = fehlt
  #[derive(Default)]
  pub struct FusionScratch { triples: Vec<(DocId, u8, u32)> }              // vom Aufrufer wiederverwendet
  pub fn fuse_weighted(signals: &[SignalRanks<'_>], cfg: &RrfConfig, top_k: usize,
                       scratch: &mut FusionScratch, out: &mut Vec<Fused>) -> Result<()>;
  ```
- **Algorithmus:** (1) `scratch.triples.clear()`, alle `(doc, signal_idx, rank)` anhängen (`rank: u32`, Liste > `u32::MAX` ⇒ `InvalidInput`); (2) `sort_unstable()` auf dem Tripel (sortiert nach `doc`, dann Signal, dann Rang) und Duplikate je `(doc, signal)` auf den besten Rang reduzieren; (3) linearer Merge je `doc`: `score = Σ w_s / (k_rrf + rank_s)` in `f64`, Summation **in fester Signalreihenfolge** `Vector → Text → Graph` ⇒ bitgenau deterministisch ohne Hash-Iteration (`R-3`); (4) `out` über `select_nth_unstable_by(top_k)` begrenzen, danach nur die Top-k sortieren (`score desc`, `doc asc`). Komplexität `O(L log L)`, `L = Σ |Liste|`; 0 Heap-Allokation im Steady State. `Fused::ranks` speist `ProvenanceRecord` ohne Zusatz-Map.
- **Adapter:** `rrf_fuse(&[Vec<ScoredItem>], k)` bleibt öffentlich, wird aber auf denselben Sort-Merge über `(&str, list_idx, rank)` umgestellt (keine `String`-Klone außer der Ausgabe); die alte Implementierung wandert als Orakel in `tests/`.
- **Validierung:** `k_rrf` endlich und ≥ 1, Gewichte endlich und ≥ 0, sonst `RankError::InvalidInput`; `top_k == 0` ⇒ leeres `out`.
- **Tests:** Proptest gegen das Orakel (gleiche Rangfolge, Scores bis 1 ULP), Permutationsinvarianz der Signal-Listen, Duplikate innerhalb einer Liste, leere Listen, `top_k > n`, Einzel-Signal-Idempotenz (`WP-RK-04`).
- **Gate (R1, Criterion CV < 15 %):** `rank_fusion/fuse_weighted_docid` 2×100 ≤ **3 µs**, 2×10k ≤ **600 µs**, 8×10k ≤ **3 ms**; `rrf_fuse` (Adapter) 2×10k ≤ **2 ms**; `dhat`-Test: 0 Allokationen ab dem zweiten Aufruf mit wiederverwendetem `FusionScratch`; `./scripts/verify.sh -p contextra-rank`.

## §6 Definition of Done (DoD)

1. **Pro WP:** `./scripts/verify.sh -p contextra-rank` (bzw. `--workspace --nextest` ab `F3.3`) endet mit Exit-Code `0`.
2. **Code-Hygiene:** 0 Clippy-Fehler (`G-02` gelöst), `#![forbid(unsafe_code)]`, 0 `unwrap`/`expect`/`panic!`/`[]` im Produktionscode (`R-1`), kein `SystemTime::now()` / `Instant::now()` (`R-3`), `autotests = false` mit ≤ 8 Test-Binaries (`R-9`).
3. **Rückbau & Qualität (`D-33`, `P-01`):** 2.338 LOC tote Module + `dibud`-Feature entfernt; gewichtete RRF-Defaults (`60.0 / 1.0 / 0.65 / 0.35`) aktiv und per Unit-/Retrieval-Tests belegt; `ProvenanceRecord` vollständig verdrahtet.
4. **Abnahme (`F4.1`):** Saubere Criterion-Baseline auf gültigem Host (`Swap = 0`, `CV < 15 %`) und E2E-Nachweis in `contextra-engine`/`contextra-dev` (Hybrid MRR & R@5 ≥ bester Einzel-Retriever).

---

## Nachtrag Rev. 9 (2026-12-03) — Ist-Abgleich und neue Befunde

> Basis: HEAD 7cf9fa82f + uncommitteter Arbeitsbaum. Messwerte aus `evidence/bench-20261202T011303Z-b792f7f32` stammen vom älteren HEAD `b792f7f32` und sind vor einer Optimierung neu zu messen. Befunde unten sind **aus dem Code gelesen**, nicht per Test belegt; jeder beginnt mit dem roten Test. Bei Widerspruch zu den Abschnitten oben gilt für den Ist-Stand dieser Nachtrag, für Normen `docs/SPEC.md`.

### Messlage

- RRF 2×10k 11,46 ms (Gate ≤ 600 µs, ≈19×); 8×10k 22,6 ms. Treiber für `F3.3`.
- Umfang: ≈2 704 Zeilen; `fusion/rrf.rs` 900.
- Clippy 1.89.0 (2026-12-03, `--all-targets -D warnings`): keine Fehler gemeldet.
- Tests und Zeilenabdeckung am aktuellen Stand: **offen** (Messlauf bei Redaktionsschluss nicht beendet).

### Neue Befunde

- Stichprobe per Muster-Suche ergab keinen neuen Befund. Das ist kein Fehlerfreiheitsnachweis; es fand kein vollständiges Code-Review statt.

### Messwerkzeuge

- Bench für `fuse_weighted` mit exakt dem Gate-Szenario und Allokationszähler.

### Struktur und Altlasten

- `rrf.rs` nach Fusion/Gewichtung/Tie-Break teilen, mit `F3.3`.

### Testergebnisse 2026-12-03 (Nachtrag)

- Lauf 2026-12-03: ohne Befund. Abdeckung Zeilen 75,1 %.
