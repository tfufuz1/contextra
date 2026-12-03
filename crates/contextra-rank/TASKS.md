# TASKS.md — contextra-rank (Ring 0)

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> **Stand:** 2026-12-02 · **Basis-HEAD:** `ffd75a6b0` · **Evidenz:** `evidence/bench-20261202T011303Z-b792f7f32/` · Quelle: `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` · Normen: `docs/SPEC.md` §4/§9, `docs/ENTSCHEIDUNGEN.md` · **Detail-Spezifikation:** [`PLAN.md`](PLAN.md) §5 · Leseweg: `AGENTS.md` → `TASKS.md` → `PLAN.md` → `src/`.
>
> **Pflegeregeln:** ein Paket je Zyklus · nach grünem Gate Paket entfernen + `PROGRESS.log` · Rot-vor-Grün · neue Befunde zuerst hier eintragen.

---

## §1 Verifizierter Ist-Stand
| Befund | Status | Beleg |
| --- | --- | --- |
| `P-01` Hybrid schlechter als HNSW allein | **URSACHE VERIFIZIERT:** `FusionWeights::default()` = `1/3, 1/3, 1/3` (`contextra-types/src/types/saos.rs:160-169`) und `weights_to_signal_factors(None)` ⇒ `(1/3,1/3,1/3)` (`contextra-engine/src/fusion.rs:16-23`); der Bench `local_llm_contextra_bench` nutzt ungewichtetes `rrf_fuse` (`rank/src/fusion/rrf.rs:41`). SPEC §7.2 fordert `k_rrf = 60`, `w_vec = 1.0`, `w_text = 0.65`, `w_graph = 0.35` — `rg "0\.65"` in `rank`/`engine` = 0 Treffer | `rrf.rs`, `fusion.rs` |
| Messwerte (Soll-Ist) | `nomic-embed-text` (768 d): HNSW R@1 **87,5 %**/MRR 0,938 vs. Hybrid **81,2 %**/0,906; `qwen3-embedding:0.6b` (1024 d): **100 %**/1,000 vs. **87,5 %**/0,938; Szenario A −25 pp R@1 | `benchmarks/results/local_llm_contextra_bench.md` §2–§3 |
| Hydration-Konstante | `hydrate.rs:44` hartkodiert `1.0 / (60.0 + rank)` (doppelte Wahrheit zu `k_rrf`) | `engine/src/collection/search/hydrate.rs:44` |
| Tote Module/`SystemClock`/`local_types` (`D-33`) | **OFFEN laut PLAN** (`WP-RK-03`); `src/` = `calibration/`, `fusion/{normalized,provenance,resonance,topk,…}` — per `rg` auf Nutzer prüfen | `ls src/` |

## §2 Offene Arbeitspakete

- [ ] **`WP-RK-04` (`F3.3`) — Gewichtete RRF-Defaults & Qualitätsgate (`P-01`)**
  - **Scope:** `src/fusion/{rrf,types}.rs`, `tests/`, `benches/rank_bench.rs`; Koordination `engine` `WP-13`, `types` (`FusionWeights`)
  - **Spezifikation:**
    1. **Defaults:** `RrfConfig::default() = { k_rrf: 60.0, w_vec: 1.0, w_text: 0.65, w_graph: 0.35 }` (Gewichte **nicht** normalisieren; Score `Σ w_s / (k + rank_s)`, 1-basierter Rang); `FusionWeights::default()` und `weights_to_signal_factors(None)` liefern dieselben Werte (**eine** Quelle der Wahrheit, `const DEFAULT_*`); `hydrate.rs:44` liest `k_rrf` aus der Config.
    2. **Rot-Test (Charakterisierung):** synthetische Rangfälle, in denen BM25-Rang-1 ein schwacher Treffer ist und der Vektor-Rang-1 korrekt: mit 1/3-Gewichten gewinnt der falsche, mit 1.0/0.65 der richtige. Property: bei Einzel-Signal-Eingabe ist die Fusions-Rangfolge identisch zum Einzel-Signal (Idempotenz).
    3. **Determinismus:** Tie-Break `(score desc, doc_id asc)`; keine `HashMap`-Reihenfolge (`AHashMap` in `rrf_fuse` nur für Akkumulation, Ausgabe sortiert) — Test mit permutierten Eingabelisten.
    4. **Qualitätsgate (Retrieval-Eval, nicht nur Unit):** `tools/local-llm`-Eval (≥ 60 Queries, 100 %-Repo-Korpus, beide Embedding-Modelle) fordert Hybrid R@1, R@5, MRR ≥ bestes Einzelsignal; **falls Gewichte allein nicht reichen** (Eval rot), Ursache klären (Kandidatenpool-Größe je Signal, Score-Normalisierung, Kontext-Präfix aus Szenario A) und Parameter per Grid (`w_text ∈ {0.3…0.8}`) auf Dev-Split wählen, auf Test-Split bestätigen — **kein** Anpassen auf dem Testset (Regel 6: Baselines nur mit Messbeleg).
    5. Szenario-A-Regression (Kontext-Präfix 100 → 75 % R@1, 63,9 s/4 Chunks): separater Befund `NEU-RK-1` — A/B mit/ohne Präfix im Eval; Präfix nur aktiv, wenn R@1 nicht sinkt.
  - **Gate:** `./scripts/verify.sh -p contextra-rank`; Eval-Bericht unter `evidence/` (Hybrid ≥ bester Einzel-Retriever).

- [ ] **`WP-RK-03` (`F1.7`) — Rückbau** · **Spezifikation:** ungenutzte Module (~2 275 LOC laut `M-07`) nach `rg`-Nutzungsnachweis löschen (`resonance`, `calibration`, … nur wenn 0 externe Nutzer); `SystemClock` → `Clock`-Port. **Gate:** `cargo check --workspace --all-targets`.
- [ ] **`WP-RK-01/02` (`F0.5`/`F1.1`)** — Test-Binary-Konsolidierung; Clippy bleibt 0. **Gate:** `clippy -p contextra-rank -- -D warnings`.

- [ ] **`WP-RK-05` (`F3.3`, `D-39`, `E-43`) — Fusionskern über `DocId` & Top-k (`P-12`)**
  - **Befund:** `rrf.rs:41-107` (3× `AHashMap<String,_>`, `String`-Klone, Vollsortierung): 2×100 = 50,9 µs, 2×10k = 11,46 ms, 8×10k = 22,6 ms (`evidence/bench-20261202T011303Z-b792f7f32/bench_results.csv`).
  - **Spezifikation:** [`PLAN.md`](PLAN.md) `WP-RK-05` (`fuse_weighted` + `FusionScratch`, Sort-Merge, feste Signalreihenfolge, `select_nth_unstable`; `rrf_fuse` als Adapter).
  - **Gate:** 2×100 ≤ 3 µs · 2×10k ≤ 600 µs · 8×10k ≤ 3 ms · 0 Allokationen Steady State · Proptest gegen Orakel grün.

## §3 Handoffs
- **Liefert an:** `contextra-engine` `WP-13` (gewichtete Defaults), `contextra-bench` (Eval-Gate).
