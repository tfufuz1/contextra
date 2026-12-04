# Contextra Microbenchmark-Bericht (`bench_micro.py`)

- Commit: `6dce125f4` | Profil: `laptop` | Dauer: `3.3 min`
- Host: Linux-7.3.3-1-liquorix-amd64-x86_64-with-glibc2.41 | 8 CPUs | 9.7 GiB RAM | fsync wirksam: `True` (median=4448.82 us)

## Schritte

| Schritt | Status | Qualitaet | Sek | RSS MiB | Temp Peak C | Swap-I/O | Detail |
|---|---|---|---:|---:|---:|---:|---|
| `bench__vector__hnsw_bench` | PASS | INVALID | 197.9 | 397.3 | 102.8 | 21260 | 9 Benches x 5 Laeufe \| Qualitaet: aktives Swap-Thrashing waehrend Messung (21260 Seiten); Thermik-Spitze 102.8 C >= 88.0 |

## Messergebnisse (9 Benchmarks)

| Crate | Benchmark | Median | MAD | CV % | Belastbar | Hinweise |
|---|---|---:|---:|---:|---|---|
| vector | `mmap_open/open_100k_full` | 33.5 ms | 1.54 ms | 7.1 | ja |  |
| vector | `HNSW_Insertion/insert_100_docs` | 4.64 ms | 425 us | 115.0 | nein | NICHT BELASTBAR (CV 115 %) |
| vector | `hnsw_search_concurrent/threads_8` | 233 us | 37.7 us | 91.5 | nein | NICHT BELASTBAR (CV 92 %) |
| vector | `hnsw_search_concurrent/threads_4` | 149 us | 42.5 us | 82.6 | nein | NICHT BELASTBAR (CV 83 %) |
| vector | `mmap_open/open_100k_fast` | 141 us | 13.1 us | 73.1 | nein | NICHT BELASTBAR (CV 73 %) |
| vector | `hnsw_search_concurrent/threads_2` | 94.2 us | 4.77 us | 101.6 | nein | NICHT BELASTBAR (CV 102 %) |
| vector | `hnsw_search_concurrent/threads_1` | 81.8 us | 6.25 us | 10.2 | ja |  |
| vector | `HNSW_Search/search_k10` | 36.8 us | 670 ns | 119.6 | nein | NICHT BELASTBAR (CV 120 %) |
| vector | `HNSW_Search/search_k50` | 36 us | 81.3 ns | 1.1 | ja |  |
