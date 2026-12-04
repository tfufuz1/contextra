# Benchmark-Vergleich

- **Baseline A:** `/home/freddy/Projekte/contextra/evidence/bench-20261202T011303Z-b792f7f32`
- **Kandidat B:** `/home/freddy/Projekte/contextra/evidence/micro-20261204T195039Z-6dce125f4`

Regressions-Gate: Fehler nur, wenn `Median_B > Median_A * 1.10` UND `Delta > 3 * max(MAD_A, MAD_B)` UND beide Messungen belastbar (`belastbar == ja`).

**Telemetrie-Warnungen:**
- Lauf A: 29 Schritt(e) mit Qualitaet DEGRADED/INVALID (bench__bench__competitive_kv, bench__checkpoint__checkpoint_bench, bench__crypto__crypto_benchmarks, bench__graph__binary_edge_regression, bench__graph__csr_traversal_bench)
- Lauf B: 1 Schritt(e) mit Qualitaet DEGRADED/INVALID (bench__rank__rank_bench)

| Benchmark | A | B | Delta | 3xMAD | Urteil |
|---|---:|---:|---:|---:|---|
| `rank/rank_calibration/calibrate_score_isotonic` | 117 ns | 132 ns | +12.8 % | 17.3 ns | NICHT BELASTBAR |
| `rank/rank_calibration/isotonic_lookup` | 3.72 ns | 4.33 ns | +16.4 % | 0.861 ns | NICHT BELASTBAR |
| `rank/rank_fusion/reciprocal_rank_fusion_2x100` | 49.8 us | 59.7 us | +19.9 % | 21.3 us | NICHT BELASTBAR |
| `rank/rank_fusion/rrf_fuse/2lists_10000docs` | 11.5 ms | 15 ms | +30.8 % | 3.5 ms | NICHT BELASTBAR |
| `rank/rank_fusion/rrf_fuse/2lists_1000docs` | 525 us | 588 us | +12.0 % | 81.1 us | im Rauschen |
| `rank/rank_fusion/rrf_fuse/2lists_100docs` | 50.9 us | 62 us | +21.9 % | 13 us | im Rauschen |
| `rank/rank_fusion/rrf_fuse/4lists_10000docs` | 15.5 ms | 16.4 ms | +5.7 % | 908 us | im Rauschen |
| `rank/rank_fusion/rrf_fuse/4lists_1000docs` | 710 us | 837 us | +17.9 % | 200 us | im Rauschen |
| `rank/rank_fusion/rrf_fuse/4lists_100docs` | 74.8 us | 81.2 us | +8.6 % | 16.7 us | im Rauschen |
| `rank/rank_fusion/rrf_fuse/8lists_10000docs` | 22.6 ms | 26.5 ms | +17.3 % | 4.41 ms | NICHT BELASTBAR |
| `rank/rank_fusion/rrf_fuse/8lists_1000docs` | 1.14 ms | 1.43 ms | +25.0 % | 239 us | NICHT BELASTBAR |
| `rank/rank_fusion/rrf_fuse/8lists_100docs` | 123 us | 140 us | +14.1 % | 36.6 us | NICHT BELASTBAR |
| `rank/rank_fusion/weighted_reciprocal_rank_fusion_2x100` | 80.5 us | 110 us | +36.0 % | 74.2 us | NICHT BELASTBAR |

**Verglichene Benchmarks:** 13 | **Schneller:** 0 | **Regressionen:** 0
