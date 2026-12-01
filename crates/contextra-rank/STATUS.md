# `contextra-rank` — Live-Status & Board (`STATUS.md`)

> **Stand:** 2026-12-01 · **Basis:** `HEAD 7c4f50b80`
> **Normative Basis:** [`docs/SPEC.md`](../../docs/SPEC.md) (MSA v3.2 inkl. Erratum `E-34`), [`docs/ENTSCHEIDUNGEN.md`](../../docs/ENTSCHEIDUNGEN.md) (Rev. 6), [`capabilities.toml`](../../capabilities.toml), [`TASKS.md`](../../TASKS.md).
> **1:1-Spiegel zu:** [`PLAN.md`](PLAN.md) · **Schnittstellen:** [`SPEC.md`](SPEC.md), [`API.md`](API.md).

---

## §1 Aktueller Gesamtstand & Baseline-Evidenz

- **Phase:** Spezifikations-Synchronisation auf MSA v3.2 (`R0`–`R4`) abgeschlossen; **0/4 WPs** umgesetzt.
- **Verifizierte Build-/Audit-Evidenz am `HEAD 7c4f50b80`:**
  - **Clippy (`G-02` — `target/evidence/verify-audit/logs/008_clippy__rank.log`):** **ROT** — 3 Fehler verhindern Grünlauf unter `-D warnings`:
    1. `src/fusion/rrf.rs:89` (`clippy::cast_possible_truncation`: `sum_f64 as f32`)
    2. `src/local_types.rs:56` (`clippy::unnecessary_cast`: `id.inner() as u64`)
    3. `src/local_types.rs:63` (`clippy::useless_conversion`: `id.0.into()`)
  - **Toter Code (`D-33`):** **2.338 LOC** in 11 Dateien (`dibud/`, `explain.rs`, `metrics.rs`, `drift.rs`, `local_types.rs`, `fusion/global.rs`, `calibration/{conformal,platt}.rs`) + `dibud`-Feature (`Cargo.toml:20`) noch vorhanden; einzige externe Nennung im Workspace ist ein Doc-Kommentar (`contextra-infer-ollama/src/importance.rs:114`).
  - **Retrieval-Qualitätsdefizit (`P-01` — `benchmarks/results/local_llm_contextra_bench.md`):** Gleichgewichtete RRF verliert bei Recall@1 gegen HNSW allein (**81,2 % vs. 87,5 %** bei `nomic-embed-text:latest` 768d; **87,5 % vs. 100,0 %** bei `qwen3-embedding:0.6b` 1024d).
  - **Microbench (`target/evidence/verify-micro/summary.md`, Commit `a4dfa1e79`):** `bench__rank__rank_bench` (15 Benches × 5 Läufe) = `PASS | INVALID` (21.873 Swap-Pages, 103,2 °C Thermik-Peak, CV bis 122,5 %). Re-Baseline auf gültigem Zielhost in `R4.1` nötig.
  - **Test-Binaries (`R-9`):** 17 einzelne Dateien in `tests/` ohne `autotests = false`.
  - **Sonstige Normabweichungen:** `SystemClock` (`SystemTime::now()`) in `src/calibration/isotonic.rs:26-51` (`R-3`); `ContextraError::InvalidInput(format!(...))` in `src/fusion/types.rs:39` (`R-6` vor `R1.1`); `src/lib.rs:5` nennt `Experimentell` statt `stable` (`capabilities.toml:147`).
- **Aktive Blocker:** Clippy-Fehler (`G-02` → `WP-RK-02` / `R0.2`), fehlende Test-Konsolidierung (`WP-RK-01` / `R0.1`), anstehender Rückbau (`WP-RK-03` / `R0.3b`) sowie RRF-Gewichtung (`WP-RK-04` / `R2.4`).

---

## §2 Work-Package-Board (1:1 zu `PLAN.md`)

| WP-ID | Master-WP (`TASKS.md`) | Titel | Status | Owner / Lock | Berührte Dateien (Kurz) | Abhängigkeiten | Nächster Schritt |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `WP-RK-01` | `R0.1` | Test-Binaries konsolidieren (`R-9`) | **TODO** | – | `Cargo.toml`, `tests/*.rs` (17 → ≤ 8) | – | `autotests = false` + Bündelung in `Cargo.toml` & `tests/` |
| `WP-RK-02` | `R0.2` | 3 Clippy-Fehler beheben (`G-02`) | **TODO** | – | `src/fusion/rrf.rs:89`, `src/local_types.rs:56,63` | `WP-RK-01` | `f64_to_f32`-Helper + Cast-Bereinigung |
| `WP-RK-03` | `R0.3b` | Rückbau 2.338 LOC (`D-33`), `SystemClock` (`R-3`), `local_types` & `AHashMap`-Audit | **TODO** | – | `Cargo.toml`, `src/lib.rs`, `src/calibration/*`, `src/fusion/*`, −11 tote Module, `benches/rank_bench.rs` | `WP-RK-02` | Tote Module/Feature/Legacy-Tests löschen, `SystemClock` entfernen, `lib.rs` auf `stable` |
| `WP-RK-04` | `R2.4`, `R4.1` | Gewichtete RRF-Defaults (`60.0 / 1.0 / 0.65 / 0.35`, `P-01`), `R-6`-Fix & Re-Baseline | **TODO** | – | `src/fusion/{rrf,normalized,types,provenance}.rs`, `tests/`, `benches/rank_bench.rs` | `WP-RK-03`, `R1.1` | RRF-Defaults + roten `P-01`-Test; `types.rs:39` auf `invalid_input`; Valid-Host-Bench (`R4.1`) |

---

## §3 Offene Übergaben / Cross-Crate-Handoffs

- **`[2026-12-01] [WP-RK-03 → capabilities.toml]`:** Nach Entfernen von `calibration/{platt,conformal}.rs` (`R0.3b`) `capabilities.toml:148-149` von `platt-scaler`/`Platt` auf `rrf-fusion`, `coherence-bonus`, `isotonic-calibrator` bereinigen.
- **`[2026-12-01] [WP-RK-03 → contextra-infer-ollama]`:** Doc-Kommentar in `crates/contextra-infer-ollama/src/importance.rs:114` erwähnt `PlattScaler`; bei `R3.1` auf `IsotonicCalibrator` bereinigen.
- **`[2026-12-01] [WP-RK-04 → contextra-types / contextra-engine / contextra-mcp]`:**
  1. `src/fusion/types.rs:39` nach `R1.1` auf `ContextraError::invalid_input(...)` (`Box<str>`) umstellen.
  2. In `R2.4` die gewichteten RRF-Defaults (`k_rrf = 60.0, w_vec = 1.0, w_text = 0.65, w_graph = 0.35`) synchron in `contextra-engine` (`src/fusion.rs`, `query_builder/weights.rs`) und ggf. `contextra-types/src/types/saos.rs:160-169` (`FusionWeights::default()`) verankern.
  3. `contextra-mcp` (`src/explain.rs:4`) behält `ProvenanceRecord` für `contextra_explain` (`§7.6`, `R3.1`).
- **`[2026-12-01] [WP-RK-04 → R4.1]`:** `bench__rank__rank_bench` war in `verify-micro` `INVALID` (Swap 21.873 Seiten, 103,2 °C, CV ≤ 122,5 %); nach `WP-RK-03`/`WP-RK-04` saubere Baseline auf dediziertem Host (`Swap = 0`, `CV < 15 %`) erheben.

---

## §4 Pflege-Regeln

- Vor Arbeitsbeginn genau **ein** WP auf `IN_PROGRESS` setzen und Owner/Lock eintragen.
- Abschluss jedes WP ausschließlich nach grünem `./scripts/verify.sh -p contextra-rank` (bzw. `--workspace` bei `R2.4`) und Synchronisation mit `PLAN.md`.
