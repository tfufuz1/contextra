# Benchmark-Vergleich

- **Baseline A:** `/home/freddy/Projekte/contextra/evidence/bench-20261202T011303Z-b792f7f32`
- **Kandidat B:** `/home/freddy/Projekte/contextra/evidence/micro-20261204T194709Z-6dce125f4`

Regressions-Gate: Fehler nur, wenn `Median_B > Median_A * 1.10` UND `Delta > 3 * max(MAD_A, MAD_B)` UND beide Messungen belastbar (`belastbar == ja`).

**Telemetrie-Warnungen:**
- Lauf A: 29 Schritt(e) mit Qualitaet DEGRADED/INVALID (bench__bench__competitive_kv, bench__checkpoint__checkpoint_bench, bench__crypto__crypto_benchmarks, bench__graph__binary_edge_regression, bench__graph__csr_traversal_bench)
- Lauf B: 1 Schritt(e) mit Qualitaet DEGRADED/INVALID (bench__text__text_bench)

| Benchmark | A | B | Delta | 3xMAD | Urteil |
|---|---:|---:|---:|---:|---|
| `text/analyzer_pipeline_long_de` | 489 us | 616 us | +26.0 % | 72.6 us | NICHT BELASTBAR |
| `text/analyzer_pipeline_long_en` | 263 us | 345 us | +31.3 % | 10.9 us | REGRESSION |
| `text/analyzer_pipeline_short_de` | 3.68 us | 4.3 us | +16.7 % | 133 ns | REGRESSION |
| `text/analyzer_pipeline_short_en` | 1.34 us | 2.04 us | +52.2 % | 110 ns | REGRESSION |
| `text/bm25_score_term` | 11.6 ns | 13 ns | +11.8 % | 1.37 ns | NICHT BELASTBAR |
| `text/default_tokenizer_sample` | 2.97 us | 3.45 us | +16.2 % | 604 ns | NICHT BELASTBAR |
| `text/german_morph_tokenizer_sample` | 5.55 us | 6.5 us | +17.2 % | 1.3 us | NICHT BELASTBAR |

**Verglichene Benchmarks:** 7 | **Schneller:** 0 | **Regressionen:** 3
