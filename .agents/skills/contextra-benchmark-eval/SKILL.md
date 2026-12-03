---
name: contextra-benchmark-eval
description: >-
  Use this skill when running Contextra micro, scale, or retrieval benchmarks,
  checking hardware/thermal preflight conditions, validating Criterion bench
  harnesses, or comparing results against protected recall and latency baselines.
---

# Contextra Benchmark- & Recall-Evaluation

Normative Regeln: `AGENTS.md` Regel 6, `docs/SPEC.md` §10.2, `KNOWLEDGE.md` (`K-005`, `K-006`, `K-010`).

## 1. Geschützte Baselines & Retrieval-Regeln

- `baseline_metrics.json` und `baseline_recall.json` (unter `benchmarks/` / `tools/baseline/`) sind **geschützt**: niemals ohne expliziten Messbeleg auf validiertem Medium und Nutzerfreigabe überschreiben.
- **P1 / `K-005`:** Hybride Retrieval-Qualität muss mindestens das beste Einzelsignal erreichen (gewichtetes RRF `w_vec`/`w_text`/`w_graph`, exakt 1× Hydration nach RRF).
- **P2 / `K-006`:** Keine spekulativen RCU-/Lock-Umbauten ohne Contention-Nachweis auf ≥ 8 dedizierten Kernen.

## 2. Preflight vor jedem Benchmark-Lauf (Tier-3 Helper)

Vor `bench_micro.py`, `bench_scale.py` oder `cargo bench` immer Hardware-, Swap-, `fsync`- und Criterion-Harness-Integrität prüfen:

```bash
bash .agents/skills/contextra-benchmark-eval/scripts/preflight_bench.sh
```

## 3. Auswertung & Vergleich

- Verifikation & Regressionstest: `python3 tools/bench_verify.py`
- Vergleich gegen Baseline: `python3 tools/bench_compare.py`
- Criterion-Rohdaten (`evidence/.../criterion/`) und `tmp/` niemals in Git einchecken (`tools/check_git_hygiene.sh`).
