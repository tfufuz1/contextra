# Benchmark-Vergleich

- **Baseline A:** `/home/freddy/Projekte/contextra/evidence/bench-20261202T011303Z-b792f7f32`
- **Kandidat B:** `/home/freddy/Projekte/contextra/evidence/micro-20261204T194150Z-6dce125f4`

Regressions-Gate: Fehler nur, wenn `Median_B > Median_A * 1.10` UND `Delta > 3 * max(MAD_A, MAD_B)` UND beide Messungen belastbar (`belastbar == ja`).

**Telemetrie-Warnungen:**
- Lauf A: 29 Schritt(e) mit Qualitaet DEGRADED/INVALID (bench__bench__competitive_kv, bench__checkpoint__checkpoint_bench, bench__crypto__crypto_benchmarks, bench__graph__binary_edge_regression, bench__graph__csr_traversal_bench)
- Lauf B: 1 Schritt(e) mit Qualitaet DEGRADED/INVALID (bench__store__wal_bench)

| Benchmark | A | B | Delta | 3xMAD | Urteil |
|---|---:|---:|---:|---:|---|
| `store/WAL_Encryption/batch_preparation/128` | 46.5 us | 91.3 us | +96.3 % | 91 us | NICHT BELASTBAR |
| `store/WAL_Encryption/batch_preparation/32` | 12 us | 16.2 us | +34.6 % | 333 ns | NICHT BELASTBAR |
| `store/WAL_Encryption/batch_preparation/8` | 3.32 us | 5.66 us | +70.6 % | 319 ns | NICHT BELASTBAR |
| `store/WAL_GroupCommit_Throughput/append_batch_concurrency/window_0us_producers_1` | 5.12 ms | 5.44 ms | +6.4 % | 1.67 ms | im Rauschen |
| `store/WAL_GroupCommit_Throughput/append_batch_concurrency/window_0us_producers_128` | 12 ms | 13.6 ms | +13.6 % | 8.09 ms | im Rauschen |
| `store/WAL_GroupCommit_Throughput/append_batch_concurrency/window_100us_producers_128` | 10.4 ms | 11 ms | +6.0 % | 1.02 ms | im Rauschen |
| `store/WAL_GroupCommit_Throughput/append_batch_concurrency/window_100us_producers_8` | 9.46 ms | 10.9 ms | +15.4 % | 753 us | REGRESSION |
| `store/WAL_GroupCommit_Throughput/append_batch_concurrency/window_500us_producers_1` | 5.52 ms | 5.18 ms | -6.0 % | 296 us | im Rauschen |

**Verglichene Benchmarks:** 15 | **Schneller:** 0 | **Regressionen:** 1
