# Contextra Microbenchmark-Bericht (`bench_micro.py`)

- Commit: `6dce125f4` | Profil: `laptop` | Dauer: `4.61 min`
- Host: Linux-7.3.3-1-liquorix-amd64-x86_64-with-glibc2.41 | 8 CPUs | 9.7 GiB RAM | fsync wirksam: `True` (median=4875.97 us)

## Schritte

| Schritt | Status | Qualitaet | Sek | RSS MiB | Temp Peak C | Swap-I/O | Detail |
|---|---|---|---:|---:|---:|---:|---|
| `bench__rank__rank_bench` | PASS | INVALID | 276.8 | 571.6 | 104.2 | 137242 | 13 Benches x 5 Laeufe \| Qualitaet: aktives Swap-Thrashing waehrend Messung (137242 Seiten); Thermik-Spitze 104.2 C >= 88 |

## Messergebnisse (13 Benchmarks)

| Crate | Benchmark | Median | MAD | CV % | Belastbar | Hinweise |
|---|---|---:|---:|---:|---|---|
| rank | `rank_fusion/rrf_fuse/8lists_10000docs` | 26.5 ms | 1.47 ms | 39.5 | nein | NICHT BELASTBAR (CV 39 %) |
| rank | `rank_fusion/rrf_fuse/4lists_10000docs` | 16.4 ms | 303 us | 3.5 | ja |  |
| rank | `rank_fusion/rrf_fuse/2lists_10000docs` | 15 ms | 1.17 ms | 105.6 | nein | NICHT BELASTBAR (CV 106 %) |
| rank | `rank_fusion/rrf_fuse/8lists_1000docs` | 1.43 ms | 79.6 us | 54.6 | nein | NICHT BELASTBAR (CV 55 %) |
| rank | `rank_fusion/rrf_fuse/4lists_1000docs` | 837 us | 66.6 us | 13.2 | ja |  |
| rank | `rank_fusion/rrf_fuse/2lists_1000docs` | 588 us | 27 us | 20.1 | ja |  |
| rank | `rank_fusion/rrf_fuse/8lists_100docs` | 140 us | 12.2 us | 99.6 | nein | NICHT BELASTBAR (CV 100 %) |
| rank | `rank_fusion/weighted_reciprocal_rank_fusion_2x100` | 110 us | 24.7 us | 97.3 | nein | NICHT BELASTBAR (CV 97 %) |
| rank | `rank_fusion/rrf_fuse/4lists_100docs` | 81.2 us | 5.56 us | 27.9 | ja |  |
| rank | `rank_fusion/rrf_fuse/2lists_100docs` | 62 us | 4.33 us | 8.6 | ja |  |
| rank | `rank_fusion/reciprocal_rank_fusion_2x100` | 59.7 us | 7.1 us | 121.8 | nein | NICHT BELASTBAR (CV 122 %) |
| rank | `rank_calibration/calibrate_score_isotonic` | 132 ns | 5.77 ns | 121.4 | nein | NICHT BELASTBAR (CV 121 %) |
| rank | `rank_calibration/isotonic_lookup` | 4.33 ns | 0.287 ns | 16.0 | ja |  |
