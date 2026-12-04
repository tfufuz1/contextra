# Contextra Microbenchmark-Bericht (`bench_micro.py`)

- Commit: `6dce125f4` | Profil: `laptop` | Dauer: `5.3 min`
- Host: Linux-7.3.3-1-liquorix-amd64-x86_64-with-glibc2.41 | 8 CPUs | 9.7 GiB RAM | fsync wirksam: `True` (median=4611.34 us)

## Schritte

| Schritt | Status | Qualitaet | Sek | RSS MiB | Temp Peak C | Swap-I/O | Detail |
|---|---|---|---:|---:|---:|---:|---|
| `bench__store__wal_bench` | PASS | INVALID | 318.2 | 906.9 | 102.5 | 20755 | 15 Benches x 5 Laeufe \| Qualitaet: aktives Swap-Thrashing waehrend Messung (20755 Seiten); Thermik-Spitze 102.5 C >= 88. |

## Messergebnisse (15 Benchmarks)

| Crate | Benchmark | Median | MAD | CV % | Belastbar | Hinweise |
|---|---|---:|---:|---:|---|---|
| store | `WAL_GroupCommit_Throughput/append_batch_concurrency/window_0us_producers_128` | 13.6 ms | 2.7 ms | 20.0 | ja |  |
| store | `WAL_GroupCommit_Throughput/append_batch_concurrency/window_0us_producers_32` | 11.6 ms | 606 us | 17.7 | ja |  |
| store | `WAL_GroupCommit_Throughput/append_batch_concurrency/window_500us_producers_128` | 11 ms | 601 us | 21.6 | ja |  |
| store | `WAL_GroupCommit_Throughput/append_batch_concurrency/window_100us_producers_128` | 11 ms | 341 us | 20.6 | ja |  |
| store | `WAL_GroupCommit_Throughput/append_batch_concurrency/window_100us_producers_8` | 10.9 ms | 251 us | 7.1 | ja |  |
| store | `WAL_GroupCommit_Throughput/append_batch_concurrency/window_0us_producers_8` | 10.6 ms | 549 us | 7.3 | ja |  |
| store | `WAL_GroupCommit_Throughput/append_batch_concurrency/window_500us_producers_32` | 10.6 ms | 225 us | 2.7 | ja |  |
| store | `WAL_GroupCommit_Throughput/append_batch_concurrency/window_100us_producers_32` | 10.1 ms | 230 us | 6.5 | ja |  |
| store | `WAL_GroupCommit_Throughput/append_batch_concurrency/window_500us_producers_8` | 9.94 ms | 121 us | 6.5 | ja |  |
| store | `WAL_GroupCommit_Throughput/append_batch_concurrency/window_0us_producers_1` | 5.44 ms | 556 us | 12.7 | ja |  |
| store | `WAL_GroupCommit_Throughput/append_batch_concurrency/window_500us_producers_1` | 5.18 ms | 81.7 us | 6.3 | ja |  |
| store | `WAL_GroupCommit_Throughput/append_batch_concurrency/window_100us_producers_1` | 5.15 ms | 152 us | 11.7 | ja |  |
| store | `WAL_Encryption/batch_preparation/128` | 91.3 us | 30.3 us | 92.1 | nein | NICHT BELASTBAR (CV 92 %) |
| store | `WAL_Encryption/batch_preparation/32` | 16.2 us | 111 ns | 8.2 | ja |  |
| store | `WAL_Encryption/batch_preparation/8` | 5.66 us | 106 ns | 136.9 | nein | NICHT BELASTBAR (CV 137 %) |
