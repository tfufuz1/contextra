# Fehlerauszuege (letzte 200 Zeilen je nicht gruenem Schritt)

## `bench__bench__competitive_kv` - FAIL

10 Benchmarks x 1 Lauf/Laeufe | UNGUELTIG: Messumgebung: Swap in Benutzung (6478 MiB, I/O=11 Seiten; --tune versucht swapoff, sonst `sudo swapoff -a`) | INVALID: aktives Swap-Thrashing waehrend Messung (466420 Seiten); Thermik-Spitze 104.5 C >= 88.0 C | Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar)

```
$ cargo bench -p contextra-bench --bench competitive_kv --locked -- --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot
# cwd=<REPO> wiederholungen=1 timeout=1800s speicherlimit=7.7GiB TMPDIR=<REPO>/evidence/bench-20261207T012643Z-5e734d857/tmp

   Compiling contextra-mvcc v0.1.0 (<REPO>/crates/contextra-mvcc)
   Compiling contextra-vector v0.1.0 (<REPO>/crates/contextra-vector)
   Compiling contextra-store v0.1.0 (<REPO>/crates/contextra-store)
   Compiling contextra-engine v0.1.0 (<REPO>/crates/contextra-engine)
   Compiling contextra-bench v0.1.0 (<REPO>/benchmarks/contextra-bench)
    Finished `bench` profile [optimized] target(s) in 6m 13s
     Running benches/competitive_kv.rs (target/release/deps/competitive_kv-f2be853c855178cb)
Gnuplot not found, using plotters backend
Benchmarking a_sequential_write_1m/Contextra-LSM/1000000
Benchmarking a_sequential_write_1m/Contextra-LSM/1000000: Warming up for 1.0000 s

Warning: Unable to complete 10 samples in 2.0s. You may wish to increase target time to 140.0s.
Benchmarking a_sequential_write_1m/Contextra-LSM/1000000: Collecting 10 samples in estimated 140.01 s (10 iterations)
Benchmarking a_sequential_write_1m/Contextra-LSM/1000000: Analyzing
a_sequential_write_1m/Contextra-LSM/1000000
                        time:   [5.7064 s 6.4058 s 7.2906 s]
                        thrpt:  [137.16 Kelem/s 156.11 Kelem/s 175.24 Kelem/s]
Found 2 outliers among 10 measurements (20.00%)
  2 (20.00%) high severe
Benchmarking a_sequential_write_1m/redb/1000000
Benchmarking a_sequential_write_1m/redb/1000000: Warming up for 1.0000 s

Warning: Unable to complete 10 samples in 2.0s. You may wish to increase target time to 80.0s.
Benchmarking a_sequential_write_1m/redb/1000000: Collecting 10 samples in estimated 80.005 s (10 iterations)
Benchmarking a_sequential_write_1m/redb/1000000: Analyzing
a_sequential_write_1m/redb/1000000
                        time:   [5.1595 s 5.9629 s 6.8965 s]
                        thrpt:  [145.00 Kelem/s 167.70 Kelem/s 193.82 Kelem/s]
Found 1 outliers among 10 measurements (10.00%)
  1 (10.00%) high mild

Benchmarking b_random_read_100k/Contextra-LSM/100000
Benchmarking b_random_read_100k/Contextra-LSM/100000: Warming up for 1.0000 s
Benchmarking b_random_read_100k/Contextra-LSM/100000: Collecting 10 samples in estimated 3.7099 s (20 iterations)
Benchmarking b_random_read_100k/Contextra-LSM/100000: Analyzing
b_random_read_100k/Contextra-LSM/100000
                        time:   [189.91 ms 195.28 ms 201.17 ms]
                        thrpt:  [497.10 Kelem/s 512.07 Kelem/s 526.58 Kelem/s]
Benchmarking b_random_read_100k/redb/100000
Benchmarking b_random_read_100k/redb/100000: Warming up for 1.0000 s
Benchmarking b_random_read_100k/redb/100000: Collecting 10 samples in estimated 2.8617 s (20 iterations)
Benchmarking b_random_read_100k/redb/100000: Analyzing
b_random_read_100k/redb/100000
                        time:   [125.17 ms 128.25 ms 132.49 ms]
                        thrpt:  [754.79 Kelem/s 779.74 Kelem/s 798.91 Kelem/s]
Found 1 outliers among 10 measurements (10.00%)
  1 (10.00%) high severe

Benchmarking c_mixed_50_50_10k/Contextra-LSM/10000
Benchmarking c_mixed_50_50_10k/Contextra-LSM/10000: Warming up for 1.0000 s

Warning: Unable to complete 10 samples in 2.0s. You may wish to increase target time to 18.2s.
Benchmarking c_mixed_50_50_10k/Contextra-LSM/10000: Collecting 10 samples in estimated 18.249 s (10 iterations)
Benchmarking c_mixed_50_50_10k/Contextra-LSM/10000: Analyzing
c_mixed_50_50_10k/Contextra-LSM/10000
                        time:   [511.50 ms 562.30 ms 630.49 ms]
                        thrpt:  [15.861 Kelem/s 17.784 Kelem/s 19.550 Kelem/s]
Found 2 outliers among 10 measurements (20.00%)
  1 (10.00%) high mild
  1 (10.00%) high severe
Benchmarking c_mixed_50_50_10k/redb/10000
Benchmarking c_mixed_50_50_10k/redb/10000: Warming up for 1.0000 s

Warning: Unable to complete 10 samples in 2.0s. You may wish to increase target time to 13.1s.
Benchmarking c_mixed_50_50_10k/redb/10000: Collecting 10 samples in estimated 13.078 s (10 iterations)
Benchmarking c_mixed_50_50_10k/redb/10000: Analyzing
c_mixed_50_50_10k/redb/10000
                        time:   [620.00 ms 708.86 ms 795.09 ms]
                        thrpt:  [12.577 Kelem/s 14.107 Kelem/s 16.129 Kelem/s]

Benchmarking d_scan_10k_range/Contextra-LSM/10000
Benchmarking d_scan_10k_range/Contextra-LSM/10000: Warming up for 1.0000 s
Benchmarking d_scan_10k_range/Contextra-LSM/10000: Collecting 10 samples in estimated 2.1783 s (385 iterations)
Benchmarking d_scan_10k_range/Contextra-LSM/10000: Analyzing
d_scan_10k_range/Contextra-LSM/10000
                        time:   [5.5258 ms 5.7910 ms 6.0940 ms]
                        thrpt:  [1.6409 Melem/s 1.7268 Melem/s 1.8097 Melem/s]
Found 1 outliers among 10 measurements (10.00%)
  1 (10.00%) high mild
Benchmarking d_scan_10k_range/redb/10000
Benchmarking d_scan_10k_range/redb/10000: Warming up for 1.0000 s
Benchmarking d_scan_10k_range/redb/10000: Collecting 10 samples in estimated 2.0957 s (880 iterations)
Benchmarking d_scan_10k_range/redb/10000: Analyzing
d_scan_10k_range/redb/10000
                        time:   [1.3003 ms 2.3925 ms 5.1092 ms]
                        thrpt:  [1.9573 Melem/s 4.1798 Melem/s 7.6905 Melem/s]

Benchmarking e_recovery_time_1m/Contextra-LSM/1000000
Benchmarking e_recovery_time_1m/Contextra-LSM/1000000: Warming up for 1.0000 s
Benchmarking e_recovery_time_1m/Contextra-LSM/1000000: Collecting 10 samples in estimated 2.2055 s (385 iterations)
Benchmarking e_recovery_time_1m/Contextra-LSM/1000000: Analyzing
e_recovery_time_1m/Contextra-LSM/1000000
                        time:   [6.3162 ms 14.858 ms 29.592 ms]
                        thrpt:  [33.793 Melem/s 67.302 Melem/s 158.32 Melem/s]
Found 2 outliers among 10 measurements (20.00%)
  2 (20.00%) high severe
Benchmarking e_recovery_time_1m/redb/1000000
Benchmarking e_recovery_time_1m/redb/1000000: Warming up for 1.0000 s
Benchmarking e_recovery_time_1m/redb/1000000: Collecting 10 samples in estimated 2.2346 s (275 iterations)
Benchmarking e_recovery_time_1m/redb/1000000: Analyzing
e_recovery_time_1m/redb/1000000
                        time:   [2.4762 ms 2.6128 ms 2.7198 ms]
                        thrpt:  [367.68 Melem/s 382.74 Melem/s 403.84 Melem/s]

```

