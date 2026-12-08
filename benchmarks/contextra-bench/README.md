# Contextra Benchmark Harness (`contextra-bench`)

> **Rev. 13:** Disposition: behalten (`D-148`). Umsetzungsschritte in [`PLAN.md`](PLAN.md); bei Widerspruch gilt der Plan (Rang 4) vor dieser Datei (Rang 6).

> **Historisches Dokument (Stand vor Reduktion, 30.10.2026).** Beschreibt den Vorzustand bis Commit `3c1f144fa`. Nicht normativ. Maßgeblich: `docs/SPEC.md` und `docs/PLAN.md` (Fassung 4.0).

This crate provides a reproducible evaluation harness for retrieval quality, contextual retrieval, cross-encoder reranking, and standardized long-term conversational memory benchmarks.

---

## 1. Running the Standard Synthetic Benchmark

The built-in synthetic benchmark evaluates contextual retrieval prefixing and cross-encoder reranking over a synthetic multi-domain corpus.

```bash
cargo run -p contextra-bench -- synthetic
```

Or simply run without arguments (defaults to synthetic):

```bash
cargo run -p contextra-bench
```

Output reports are written to `benchmarks/results/results.json` and `benchmarks/results/summary.md`.

---

## 2. Running External Benchmarks

### A. LongMemEval (ICLR 2025 / arXiv:2410.10813)

[LongMemEval](https://github.com/xiaowu0162/longmemeval) benchmarks chat assistants on long-term interactive memory across multi-session histories and evaluates question categories including single-session user/assistant/preference recall, knowledge updates, temporal reasoning, multi-session reasoning, and abstention.

#### How to Obtain the Dataset:
1. Download the official `longmemeval_s.jsonl` or `longmemeval_m.json` file from the official repository:
   - URL: `https://github.com/xiaowu0162/longmemeval`
2. Save or copy the dataset file into `benchmarks/contextra-bench/data/longmemeval_s.jsonl` (or any custom path).

#### Execution:
```bash
cargo run -p contextra-bench -- long-mem-eval --dataset path/to/longmemeval_s.jsonl
```

---

### B. LoCoMo (Long Conversational Memory Benchmark)

[LoCoMo](https://github.com/snap-research/locomo) (SNAP Research) evaluates memory systems over long multi-session dialogues across single-hop, multi-hop, temporal reasoning, open-domain, and adversarial question categories.

#### How to Obtain the Dataset:
1. Download `locomo10.json` from the official repository:
   - URL: `https://github.com/snap-research/locomo`
2. Save or copy the dataset file into `benchmarks/contextra-bench/data/locomo10.json` (or any custom path).

#### Execution:
```bash
cargo run -p contextra-bench -- locomo --dataset path/to/locomo10.json
```

---

## 3. Running Unit and Integration Tests

To run all tests including fixture parsers and mock search metric evaluations:

```bash
cargo test -p contextra-bench
```
