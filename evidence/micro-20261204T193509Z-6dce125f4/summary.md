# Contextra Microbenchmark-Bericht (`bench_micro.py`)

- Commit: `6dce125f4` | Profil: `laptop` | Dauer: `3.34 min`
- Host: Linux-7.3.3-1-liquorix-amd64-x86_64-with-glibc2.41 | 8 CPUs | 9.7 GiB RAM | fsync wirksam: `True` (median=4590.74 us)

## Schritte

| Schritt | Status | Qualitaet | Sek | RSS MiB | Temp Peak C | Swap-I/O | Detail |
|---|---|---|---:|---:|---:|---:|---|
| `bench__vector__hnsw_delete_search_bench` | PASS | INVALID | 200.5 | 456.6 | 103.0 | 109763 | 4 Benches x 3 Laeufe \| Qualitaet: aktives Swap-Thrashing waehrend Messung (109763 Seiten); Thermik-Spitze 103.0 C >= 88. |

## Messergebnisse (4 Benchmarks)

| Crate | Benchmark | Median | MAD | CV % | Belastbar | Hinweise |
|---|---|---:|---:|---:|---|---|
| vector | `HNSW_Delete_Search/search_k10/0pct_deleted` | 218 us | 18 us | 10.1 | ja |  |
| vector | `HNSW_Delete_Search/search_k10/10pct_deleted` | 183 us | 12.2 us | 6.9 | ja |  |
| vector | `HNSW_Delete_Search/search_k10/30pct_deleted` | 127 us | 5.94 us | 5.4 | ja |  |
| vector | `HNSW_Delete_Search/search_k10/50pct_deleted` | 88.3 us | 6.08 us | 14.5 | ja |  |
