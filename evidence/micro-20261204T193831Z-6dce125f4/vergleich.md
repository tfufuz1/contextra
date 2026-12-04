# Benchmark-Vergleich

- **Baseline A:** `/home/freddy/Projekte/contextra/evidence/bench-20261202T011303Z-b792f7f32`
- **Kandidat B:** `/home/freddy/Projekte/contextra/evidence/micro-20261204T193831Z-6dce125f4`

Regressions-Gate: Fehler nur, wenn `Median_B > Median_A * 1.10` UND `Delta > 3 * max(MAD_A, MAD_B)` UND beide Messungen belastbar (`belastbar == ja`).

**Telemetrie-Warnungen:**
- Lauf A: 29 Schritt(e) mit Qualitaet DEGRADED/INVALID (bench__bench__competitive_kv, bench__checkpoint__checkpoint_bench, bench__crypto__crypto_benchmarks, bench__graph__binary_edge_regression, bench__graph__csr_traversal_bench)
- Lauf B: 1 Schritt(e) mit Qualitaet DEGRADED/INVALID (bench__vector__hnsw_bench)

| Benchmark | A | B | Delta | 3xMAD | Urteil |
|---|---:|---:|---:|---:|---|
| `vector/HNSW_Insertion/insert_100_docs` | 3.74 ms | 4.64 ms | +23.9 % | 1.27 ms | NICHT BELASTBAR |
| `vector/HNSW_Search/search_k10` | 28.4 us | 36.8 us | +29.9 % | 2.01 us | NICHT BELASTBAR |
| `vector/HNSW_Search/search_k50` | 28.9 us | 36 us | +24.6 % | 244 ns | REGRESSION |

**Verglichene Benchmarks:** 3 | **Schneller:** 0 | **Regressionen:** 1
