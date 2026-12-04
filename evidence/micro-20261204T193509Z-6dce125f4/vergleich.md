# Benchmark-Vergleich

- **Baseline A:** `/home/freddy/Projekte/contextra/evidence/bench-20261202T011303Z-b792f7f32`
- **Kandidat B:** `/home/freddy/Projekte/contextra/evidence/micro-20261204T193509Z-6dce125f4`

Regressions-Gate: Fehler nur, wenn `Median_B > Median_A * 1.10` UND `Delta > 3 * max(MAD_A, MAD_B)` UND beide Messungen belastbar (`belastbar == ja`).

**Telemetrie-Warnungen:**
- Lauf A: 29 Schritt(e) mit Qualitaet DEGRADED/INVALID (bench__bench__competitive_kv, bench__checkpoint__checkpoint_bench, bench__crypto__crypto_benchmarks, bench__graph__binary_edge_regression, bench__graph__csr_traversal_bench)
- Lauf B: 1 Schritt(e) mit Qualitaet DEGRADED/INVALID (bench__vector__hnsw_delete_search_bench)

| Benchmark | A | B | Delta | 3xMAD | Urteil |
|---|---:|---:|---:|---:|---|
| `vector/HNSW_Delete_Search/search_k10/0pct_deleted` | 163 us | 218 us | +33.4 % | 53.9 us | REGRESSION |
| `vector/HNSW_Delete_Search/search_k10/10pct_deleted` | 158 us | 183 us | +16.4 % | 36.7 us | im Rauschen |
| `vector/HNSW_Delete_Search/search_k10/30pct_deleted` | 113 us | 127 us | +12.7 % | 17.8 us | NICHT BELASTBAR |
| `vector/HNSW_Delete_Search/search_k10/50pct_deleted` | 77.3 us | 88.3 us | +14.2 % | 18.2 us | im Rauschen |

**Verglichene Benchmarks:** 4 | **Schneller:** 0 | **Regressionen:** 1
