# Fehlerauszuege (letzte 200 Zeilen je nicht gruenem Schritt)

## `bench__bench__competitive_kv` - FAIL

12 Benchmarks x 3 Lauf/Laeufe (12 Einheiten, benchmark) | INVALID: Swap-I/O waehrend Messung (6676 Seiten, erlaubt 0)

```
Benchmarking e_recovery_time_1m/Contextra-LSM_clean_close/1000000
Benchmarking e_recovery_time_1m/Contextra-LSM_clean_close/1000000: Warming up for 1.0000 s
Benchmarking e_recovery_time_1m/Contextra-LSM_clean_close/1000000: Collecting 10 samples in estimated 2.0822 s (330 iterations)
Benchmarking e_recovery_time_1m/Contextra-LSM_clean_close/1000000: Analyzing
e_recovery_time_1m/Contextra-LSM_clean_close/1000000
                        time:   [5.1021 ms 5.1162 ms 5.1363 ms]
                        thrpt:  [194.69 Melem/s 195.46 Melem/s 196.00 Melem/s]
Found 1 outliers among 10 measurements (10.00%)
  1 (10.00%) high severe


##### Lauf 2/3 Einheit=e_recovery_time_1m/Contextra-LSM_unclean_wal_rest/1000000: <REPO>/target/release/deps/competitive_kv-025d3cf435fc1bb5 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^e_recovery_time_1m/Contextra\-LSM_unclean_wal_rest/1000000$
Gnuplot not found, using plotters backend
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp
Benchmarking e_recovery_time_1m/Contextra-LSM_unclean_wal_rest/1000000
Benchmarking e_recovery_time_1m/Contextra-LSM_unclean_wal_rest/1000000: Warming up for 1.0000 s

Warning: Unable to complete 10 samples in 2.0s. You may wish to increase target time to 2.5s.
Benchmarking e_recovery_time_1m/Contextra-LSM_unclean_wal_rest/1000000: Collecting 10 samples in estimated 2.4881 s (10 iterations)
Benchmarking e_recovery_time_1m/Contextra-LSM_unclean_wal_rest/1000000: Analyzing
e_recovery_time_1m/Contextra-LSM_unclean_wal_rest/1000000
                        time:   [250.55 ms 261.56 ms 273.98 ms]
                        thrpt:  [3.6499 Melem/s 3.8232 Melem/s 3.9911 Melem/s]


##### Lauf 2/3 Einheit=e_recovery_time_1m/redb/1000000: <REPO>/target/release/deps/competitive_kv-025d3cf435fc1bb5 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^e_recovery_time_1m/redb/1000000$
Gnuplot not found, using plotters backend
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp
Benchmarking e_recovery_time_1m/redb/1000000
Benchmarking e_recovery_time_1m/redb/1000000: Warming up for 1.0000 s
Benchmarking e_recovery_time_1m/redb/1000000: Collecting 10 samples in estimated 3.3692 s (110 iterations)
Benchmarking e_recovery_time_1m/redb/1000000: Analyzing
e_recovery_time_1m/redb/1000000
                        time:   [4.7403 ms 5.4799 ms 7.0443 ms]
                        thrpt:  [141.96 Melem/s 182.49 Melem/s 210.96 Melem/s]


##### Lauf 3/3 Einheit=a_sequential_write_1m/Contextra-LSM/1000000: <REPO>/target/release/deps/competitive_kv-025d3cf435fc1bb5 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^a_sequential_write_1m/Contextra\-LSM/1000000$
Gnuplot not found, using plotters backend
Benchmarking a_sequential_write_1m/Contextra-LSM/1000000
Benchmarking a_sequential_write_1m/Contextra-LSM/1000000: Warming up for 1.0000 s
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp

Warning: Unable to complete 10 samples in 2.0s. You may wish to increase target time to 112.5s.
Benchmarking a_sequential_write_1m/Contextra-LSM/1000000: Collecting 10 samples in estimated 112.47 s (10 iterations)
Benchmarking a_sequential_write_1m/Contextra-LSM/1000000: Analyzing
a_sequential_write_1m/Contextra-LSM/1000000
                        time:   [8.4563 s 8.7483 s 9.0048 s]
                        thrpt:  [111.05 Kelem/s 114.31 Kelem/s 118.26 Kelem/s]
Found 1 outliers among 10 measurements (10.00%)
  1 (10.00%) low mild


##### Lauf 3/3 Einheit=a_sequential_write_1m/redb/1000000: <REPO>/target/release/deps/competitive_kv-025d3cf435fc1bb5 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^a_sequential_write_1m/redb/1000000$
Gnuplot not found, using plotters backend
Benchmarking a_sequential_write_1m/redb/1000000
Benchmarking a_sequential_write_1m/redb/1000000: Warming up for 1.0000 s
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp

Warning: Unable to complete 10 samples in 2.0s. You may wish to increase target time to 106.6s.
Benchmarking a_sequential_write_1m/redb/1000000: Collecting 10 samples in estimated 106.60 s (10 iterations)
Benchmarking a_sequential_write_1m/redb/1000000: Analyzing
a_sequential_write_1m/redb/1000000
                        time:   [6.8606 s 6.9976 s 7.1194 s]
                        thrpt:  [140.46 Kelem/s 142.91 Kelem/s 145.76 Kelem/s]
Found 1 outliers among 10 measurements (10.00%)
  1 (10.00%) low mild


##### Lauf 3/3 Einheit=b_random_read_100k/Contextra-LSM/100000: <REPO>/target/release/deps/competitive_kv-025d3cf435fc1bb5 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^b_random_read_100k/Contextra\-LSM/100000$
Gnuplot not found, using plotters backend
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp
Benchmarking b_random_read_100k/Contextra-LSM/100000
Benchmarking b_random_read_100k/Contextra-LSM/100000: Warming up for 1.0000 s

Warning: Unable to complete 10 samples in 2.0s. You may wish to increase target time to 5.8s.
Benchmarking b_random_read_100k/Contextra-LSM/100000: Collecting 10 samples in estimated 5.8005 s (10 iterations)
Benchmarking b_random_read_100k/Contextra-LSM/100000: Analyzing
b_random_read_100k/Contextra-LSM/100000
                        time:   [520.11 ms 521.59 ms 523.08 ms]
                        thrpt:  [191.17 Kelem/s 191.72 Kelem/s 192.27 Kelem/s]


##### Lauf 3/3 Einheit=b_random_read_100k/redb/100000: <REPO>/target/release/deps/competitive_kv-025d3cf435fc1bb5 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^b_random_read_100k/redb/100000$
Gnuplot not found, using plotters backend
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp
Benchmarking b_random_read_100k/redb/100000
Benchmarking b_random_read_100k/redb/100000: Warming up for 1.0000 s

Warning: Unable to complete 10 samples in 2.0s. You may wish to increase target time to 2.1s.
Benchmarking b_random_read_100k/redb/100000: Collecting 10 samples in estimated 2.1401 s (10 iterations)
Benchmarking b_random_read_100k/redb/100000: Analyzing
b_random_read_100k/redb/100000
                        time:   [187.56 ms 188.07 ms 188.62 ms]
                        thrpt:  [530.18 Kelem/s 531.72 Kelem/s 533.15 Kelem/s]


##### Lauf 3/3 Einheit=c_mixed_50_50_10k/Contextra-LSM/10000: <REPO>/target/release/deps/competitive_kv-025d3cf435fc1bb5 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^c_mixed_50_50_10k/Contextra\-LSM/10000$
Gnuplot not found, using plotters backend
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp
Benchmarking c_mixed_50_50_10k/Contextra-LSM/10000
Benchmarking c_mixed_50_50_10k/Contextra-LSM/10000: Warming up for 1.0000 s

Warning: Unable to complete 10 samples in 2.0s. You may wish to increase target time to 15.5s.
Benchmarking c_mixed_50_50_10k/Contextra-LSM/10000: Collecting 10 samples in estimated 15.499 s (10 iterations)
Benchmarking c_mixed_50_50_10k/Contextra-LSM/10000: Analyzing
c_mixed_50_50_10k/Contextra-LSM/10000
                        time:   [332.74 ms 355.93 ms 380.95 ms]
                        thrpt:  [26.250 Kelem/s 28.095 Kelem/s 30.054 Kelem/s]


##### Lauf 3/3 Einheit=c_mixed_50_50_10k/redb/10000: <REPO>/target/release/deps/competitive_kv-025d3cf435fc1bb5 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^c_mixed_50_50_10k/redb/10000$
Gnuplot not found, using plotters backend
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp
Benchmarking c_mixed_50_50_10k/redb/10000
Benchmarking c_mixed_50_50_10k/redb/10000: Warming up for 1.0000 s

Warning: Unable to complete 10 samples in 2.0s. You may wish to increase target time to 15.2s.
Benchmarking c_mixed_50_50_10k/redb/10000: Collecting 10 samples in estimated 15.247 s (10 iterations)
Benchmarking c_mixed_50_50_10k/redb/10000: Analyzing
c_mixed_50_50_10k/redb/10000
                        time:   [851.39 ms 937.36 ms 1.0218 s]
                        thrpt:  [9.7864 Kelem/s 10.668 Kelem/s 11.745 Kelem/s]


##### Lauf 3/3 Einheit=d_scan_10k_range/Contextra-LSM/10000: <REPO>/target/release/deps/competitive_kv-025d3cf435fc1bb5 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^d_scan_10k_range/Contextra\-LSM/10000$
Gnuplot not found, using plotters backend
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp
Benchmarking d_scan_10k_range/Contextra-LSM/10000
Benchmarking d_scan_10k_range/Contextra-LSM/10000: Warming up for 1.0000 s
Benchmarking d_scan_10k_range/Contextra-LSM/10000: Collecting 10 samples in estimated 2.3228 s (385 iterations)
Benchmarking d_scan_10k_range/Contextra-LSM/10000: Analyzing
d_scan_10k_range/Contextra-LSM/10000
                        time:   [6.0074 ms 6.0150 ms 6.0256 ms]
                        thrpt:  [1.6596 Melem/s 1.6625 Melem/s 1.6646 Melem/s]


##### Lauf 3/3 Einheit=d_scan_10k_range/redb_borrowed/10000: <REPO>/target/release/deps/competitive_kv-025d3cf435fc1bb5 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^d_scan_10k_range/redb_borrowed/10000$
Gnuplot not found, using plotters backend
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp
Benchmarking d_scan_10k_range/redb_borrowed/10000
Benchmarking d_scan_10k_range/redb_borrowed/10000: Warming up for 1.0000 s
Benchmarking d_scan_10k_range/redb_borrowed/10000: Collecting 10 samples in estimated 2.0216 s (1210 iterations)
Benchmarking d_scan_10k_range/redb_borrowed/10000: Analyzing
d_scan_10k_range/redb_borrowed/10000
                        time:   [1.6437 ms 1.6459 ms 1.6475 ms]
                        thrpt:  [6.0698 Melem/s 6.0757 Melem/s 6.0838 Melem/s]


##### Lauf 3/3 Einheit=d_scan_10k_range/redb_copied/10000: <REPO>/target/release/deps/competitive_kv-025d3cf435fc1bb5 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^d_scan_10k_range/redb_copied/10000$
Gnuplot not found, using plotters backend
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp
Benchmarking d_scan_10k_range/redb_copied/10000
Benchmarking d_scan_10k_range/redb_copied/10000: Warming up for 1.0000 s
Benchmarking d_scan_10k_range/redb_copied/10000: Collecting 10 samples in estimated 2.1029 s (660 iterations)
Benchmarking d_scan_10k_range/redb_copied/10000: Analyzing
d_scan_10k_range/redb_copied/10000
                        time:   [3.1847 ms 3.1987 ms 3.2111 ms]
                        thrpt:  [3.1142 Melem/s 3.1263 Melem/s 3.1400 Melem/s]


##### Lauf 3/3 Einheit=e_recovery_time_1m/Contextra-LSM_clean_close/1000000: <REPO>/target/release/deps/competitive_kv-025d3cf435fc1bb5 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^e_recovery_time_1m/Contextra\-LSM_clean_close/1000000$
Gnuplot not found, using plotters backend
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp
Benchmarking e_recovery_time_1m/Contextra-LSM_clean_close/1000000
Benchmarking e_recovery_time_1m/Contextra-LSM_clean_close/1000000: Warming up for 1.0000 s
Benchmarking e_recovery_time_1m/Contextra-LSM_clean_close/1000000: Collecting 10 samples in estimated 2.0932 s (330 iterations)
Benchmarking e_recovery_time_1m/Contextra-LSM_clean_close/1000000: Analyzing
e_recovery_time_1m/Contextra-LSM_clean_close/1000000
                        time:   [5.1277 ms 5.1698 ms 5.2801 ms]
                        thrpt:  [189.39 Melem/s 193.43 Melem/s 195.02 Melem/s]
Found 2 outliers among 10 measurements (20.00%)
  2 (20.00%) high severe


##### Lauf 3/3 Einheit=e_recovery_time_1m/Contextra-LSM_unclean_wal_rest/1000000: <REPO>/target/release/deps/competitive_kv-025d3cf435fc1bb5 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^e_recovery_time_1m/Contextra\-LSM_unclean_wal_rest/1000000$
Gnuplot not found, using plotters backend
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp
Benchmarking e_recovery_time_1m/Contextra-LSM_unclean_wal_rest/1000000
Benchmarking e_recovery_time_1m/Contextra-LSM_unclean_wal_rest/1000000: Warming up for 1.0000 s

Warning: Unable to complete 10 samples in 2.0s. You may wish to increase target time to 2.5s.
Benchmarking e_recovery_time_1m/Contextra-LSM_unclean_wal_rest/1000000: Collecting 10 samples in estimated 2.4878 s (10 iterations)
Benchmarking e_recovery_time_1m/Contextra-LSM_unclean_wal_rest/1000000: Analyzing
e_recovery_time_1m/Contextra-LSM_unclean_wal_rest/1000000
                        time:   [250.53 ms 262.27 ms 273.49 ms]
                        thrpt:  [3.6564 Melem/s 3.8129 Melem/s 3.9916 Melem/s]


##### Lauf 3/3 Einheit=e_recovery_time_1m/redb/1000000: <REPO>/target/release/deps/competitive_kv-025d3cf435fc1bb5 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^e_recovery_time_1m/redb/1000000$
Gnuplot not found, using plotters backend
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp
Benchmarking e_recovery_time_1m/redb/1000000
Benchmarking e_recovery_time_1m/redb/1000000: Warming up for 1.0000 s
Benchmarking e_recovery_time_1m/redb/1000000: Collecting 10 samples in estimated 2.4955 s (110 iterations)
Benchmarking e_recovery_time_1m/redb/1000000: Analyzing
e_recovery_time_1m/redb/1000000
                        time:   [3.4522 ms 3.9072 ms 4.6278 ms]
                        thrpt:  [216.08 Melem/s 255.94 Melem/s 289.67 Melem/s]

```

## `bench__bench__engine_core_bench` - FAIL

9 Benchmarks x 3 Lauf/Laeufe (9 Einheiten, benchmark) | INVALID: Swap-I/O waehrend Messung (13 Seiten, erlaubt 0)

```
Found 1 outliers among 25 measurements (4.00%)
  1 (4.00%) high mild


##### Lauf 2/3 Einheit=engine_relations_erasure/digest_matching_1k_full: <REPO>/target/release/deps/engine_core_bench-6401e16b7023d1a1 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^engine_relations_erasure/digest_matching_1k_full$
Gnuplot not found, using plotters backend
Benchmarking engine_relations_erasure/digest_matching_1k_full
Benchmarking engine_relations_erasure/digest_matching_1k_full: Warming up for 500.00 ms
Benchmarking engine_relations_erasure/digest_matching_1k_full: Collecting 25 samples in estimated 1.5039 s (4550 iterations)
Benchmarking engine_relations_erasure/digest_matching_1k_full: Analyzing
engine_relations_erasure/digest_matching_1k_full
                        time:   [329.79 µs 330.19 µs 330.56 µs]
Found 2 outliers among 25 measurements (8.00%)
  2 (8.00%) high severe


##### Lauf 2/3 Einheit=engine_relations_pathrag/relations_of_hub: <REPO>/target/release/deps/engine_core_bench-6401e16b7023d1a1 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^engine_relations_pathrag/relations_of_hub$
Gnuplot not found, using plotters backend
Benchmarking engine_relations_pathrag/relations_of_hub
Benchmarking engine_relations_pathrag/relations_of_hub: Warming up for 500.00 ms
Benchmarking engine_relations_pathrag/relations_of_hub: Collecting 25 samples in estimated 1.5014 s (341k iterations)
Benchmarking engine_relations_pathrag/relations_of_hub: Analyzing
engine_relations_pathrag/relations_of_hub
                        time:   [4.4119 µs 4.4202 µs 4.4286 µs]


##### Lauf 2/3 Einheit=engine_relations_pathrag/find_paths_2hop_full: <REPO>/target/release/deps/engine_core_bench-6401e16b7023d1a1 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^engine_relations_pathrag/find_paths_2hop_full$
Gnuplot not found, using plotters backend
Benchmarking engine_relations_pathrag/find_paths_2hop_full
Benchmarking engine_relations_pathrag/find_paths_2hop_full: Warming up for 500.00 ms
Benchmarking engine_relations_pathrag/find_paths_2hop_full: Collecting 25 samples in estimated 1.5233 s (3900 iterations)
Benchmarking engine_relations_pathrag/find_paths_2hop_full: Analyzing
engine_relations_pathrag/find_paths_2hop_full
                        time:   [390.48 µs 391.41 µs 392.57 µs]
Found 1 outliers among 25 measurements (4.00%)
  1 (4.00%) high mild


##### Lauf 2/3 Einheit=engine_relations_pathrag/find_paths_stoppable_deadline_stride: <REPO>/target/release/deps/engine_core_bench-6401e16b7023d1a1 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^engine_relations_pathrag/find_paths_stoppable_deadline_stride$
Gnuplot not found, using plotters backend
Benchmarking engine_relations_pathrag/find_paths_stoppable_deadline_stride
Benchmarking engine_relations_pathrag/find_paths_stoppable_deadline_stride: Warming up for 500.00 ms
Benchmarking engine_relations_pathrag/find_paths_stoppable_deadline_stride: Collecting 25 samples in estimated 1.5067 s (69k iterations)
Benchmarking engine_relations_pathrag/find_paths_stoppable_deadline_stride: Analyzing
engine_relations_pathrag/find_paths_stoppable_deadline_stride
                        time:   [21.787 µs 21.805 µs 21.824 µs]
Found 2 outliers among 25 measurements (8.00%)
  1 (4.00%) low mild
  1 (4.00%) high mild


##### Lauf 2/3 Einheit=engine_end_to_end/insert_durable_fsync_per_commit: <REPO>/target/release/deps/engine_core_bench-6401e16b7023d1a1 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^engine_end_to_end/insert_durable_fsync_per_commit$
Gnuplot not found, using plotters backend
Benchmarking engine_end_to_end/insert_durable_fsync_per_commit
Benchmarking engine_end_to_end/insert_durable_fsync_per_commit: Warming up for 500.00 ms
Benchmarking engine_end_to_end/insert_durable_fsync_per_commit: Collecting 20 samples in estimated 1.7619 s (840 iterations)
Benchmarking engine_end_to_end/insert_durable_fsync_per_commit: Analyzing
engine_end_to_end/insert_durable_fsync_per_commit
                        time:   [2.0708 ms 2.1344 ms 2.2003 ms]
Found 4 outliers among 20 measurements (20.00%)
  1 (5.00%) low mild
  2 (10.00%) high mild
  1 (5.00%) high severe


##### Lauf 2/3 Einheit=engine_end_to_end/search_hybrid_top10_1_callers: <REPO>/target/release/deps/engine_core_bench-6401e16b7023d1a1 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^engine_end_to_end/search_hybrid_top10_1_callers$
Gnuplot not found, using plotters backend
Benchmarking engine_end_to_end/search_hybrid_top10_1_callers
Benchmarking engine_end_to_end/search_hybrid_top10_1_callers: Warming up for 500.00 ms
Benchmarking engine_end_to_end/search_hybrid_top10_1_callers: Collecting 20 samples in estimated 1.6350 s (2100 iterations)
Benchmarking engine_end_to_end/search_hybrid_top10_1_callers: Analyzing
engine_end_to_end/search_hybrid_top10_1_callers
                        time:   [749.22 µs 754.32 µs 759.98 µs]
Found 1 outliers among 20 measurements (5.00%)
  1 (5.00%) low mild


##### Lauf 2/3 Einheit=engine_end_to_end/search_hybrid_top10_16_callers: <REPO>/target/release/deps/engine_core_bench-6401e16b7023d1a1 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^engine_end_to_end/search_hybrid_top10_16_callers$
Gnuplot not found, using plotters backend
Benchmarking engine_end_to_end/search_hybrid_top10_16_callers
Benchmarking engine_end_to_end/search_hybrid_top10_16_callers: Warming up for 500.00 ms
Benchmarking engine_end_to_end/search_hybrid_top10_16_callers: Collecting 20 samples in estimated 2.4066 s (420 iterations)
Benchmarking engine_end_to_end/search_hybrid_top10_16_callers: Analyzing
engine_end_to_end/search_hybrid_top10_16_callers
                        time:   [3.6964 ms 3.7385 ms 3.7795 ms]


##### Lauf 2/3 Einheit=engine_open/reopen_2k_chunks: <REPO>/target/release/deps/engine_core_bench-6401e16b7023d1a1 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^engine_open/reopen_2k_chunks$
Gnuplot not found, using plotters backend
Benchmarking engine_open/reopen_2k_chunks
Benchmarking engine_open/reopen_2k_chunks: Warming up for 500.00 ms
Benchmarking engine_open/reopen_2k_chunks: Collecting 10 samples in estimated 1.7565 s (110 iterations)
Benchmarking engine_open/reopen_2k_chunks: Analyzing
engine_open/reopen_2k_chunks
                        time:   [15.812 ms 15.837 ms 15.873 ms]
Found 1 outliers among 10 measurements (10.00%)
  1 (10.00%) high severe


##### Lauf 3/3 Einheit=engine_relations_erasure/slots_matching_1k_10pct_scope: <REPO>/target/release/deps/engine_core_bench-6401e16b7023d1a1 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^engine_relations_erasure/slots_matching_1k_10pct_scope$
Gnuplot not found, using plotters backend
Benchmarking engine_relations_erasure/slots_matching_1k_10pct_scope
Benchmarking engine_relations_erasure/slots_matching_1k_10pct_scope: Warming up for 500.00 ms
Benchmarking engine_relations_erasure/slots_matching_1k_10pct_scope: Collecting 25 samples in estimated 1.5126 s (30k iterations)
Benchmarking engine_relations_erasure/slots_matching_1k_10pct_scope: Analyzing
engine_relations_erasure/slots_matching_1k_10pct_scope
                        time:   [50.367 µs 50.492 µs 50.627 µs]


##### Lauf 3/3 Einheit=engine_relations_erasure/digest_matching_1k_full: <REPO>/target/release/deps/engine_core_bench-6401e16b7023d1a1 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^engine_relations_erasure/digest_matching_1k_full$
Gnuplot not found, using plotters backend
Benchmarking engine_relations_erasure/digest_matching_1k_full
Benchmarking engine_relations_erasure/digest_matching_1k_full: Warming up for 500.00 ms
Benchmarking engine_relations_erasure/digest_matching_1k_full: Collecting 25 samples in estimated 1.5017 s (4550 iterations)
Benchmarking engine_relations_erasure/digest_matching_1k_full: Analyzing
engine_relations_erasure/digest_matching_1k_full
                        time:   [329.51 µs 330.13 µs 331.02 µs]
Found 4 outliers among 25 measurements (16.00%)
  4 (16.00%) high mild


##### Lauf 3/3 Einheit=engine_relations_pathrag/relations_of_hub: <REPO>/target/release/deps/engine_core_bench-6401e16b7023d1a1 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^engine_relations_pathrag/relations_of_hub$
Gnuplot not found, using plotters backend
Benchmarking engine_relations_pathrag/relations_of_hub
Benchmarking engine_relations_pathrag/relations_of_hub: Warming up for 500.00 ms
Benchmarking engine_relations_pathrag/relations_of_hub: Collecting 25 samples in estimated 1.5005 s (325k iterations)
Benchmarking engine_relations_pathrag/relations_of_hub: Analyzing
engine_relations_pathrag/relations_of_hub
                        time:   [4.6669 µs 4.6796 µs 4.6895 µs]
Found 1 outliers among 25 measurements (4.00%)
  1 (4.00%) high severe


##### Lauf 3/3 Einheit=engine_relations_pathrag/find_paths_2hop_full: <REPO>/target/release/deps/engine_core_bench-6401e16b7023d1a1 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^engine_relations_pathrag/find_paths_2hop_full$
Gnuplot not found, using plotters backend
Benchmarking engine_relations_pathrag/find_paths_2hop_full
Benchmarking engine_relations_pathrag/find_paths_2hop_full: Warming up for 500.00 ms
Benchmarking engine_relations_pathrag/find_paths_2hop_full: Collecting 25 samples in estimated 1.5109 s (3900 iterations)
Benchmarking engine_relations_pathrag/find_paths_2hop_full: Analyzing
engine_relations_pathrag/find_paths_2hop_full
                        time:   [387.34 µs 388.03 µs 388.72 µs]


##### Lauf 3/3 Einheit=engine_relations_pathrag/find_paths_stoppable_deadline_stride: <REPO>/target/release/deps/engine_core_bench-6401e16b7023d1a1 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^engine_relations_pathrag/find_paths_stoppable_deadline_stride$
Gnuplot not found, using plotters backend
Benchmarking engine_relations_pathrag/find_paths_stoppable_deadline_stride
Benchmarking engine_relations_pathrag/find_paths_stoppable_deadline_stride: Warming up for 500.00 ms
Benchmarking engine_relations_pathrag/find_paths_stoppable_deadline_stride: Collecting 25 samples in estimated 1.5049 s (69k iterations)
Benchmarking engine_relations_pathrag/find_paths_stoppable_deadline_stride: Analyzing
engine_relations_pathrag/find_paths_stoppable_deadline_stride
                        time:   [21.781 µs 21.868 µs 21.950 µs]
Found 2 outliers among 25 measurements (8.00%)
  1 (4.00%) low mild
  1 (4.00%) high mild


##### Lauf 3/3 Einheit=engine_end_to_end/insert_durable_fsync_per_commit: <REPO>/target/release/deps/engine_core_bench-6401e16b7023d1a1 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^engine_end_to_end/insert_durable_fsync_per_commit$
Gnuplot not found, using plotters backend
Benchmarking engine_end_to_end/insert_durable_fsync_per_commit
Benchmarking engine_end_to_end/insert_durable_fsync_per_commit: Warming up for 500.00 ms
Benchmarking engine_end_to_end/insert_durable_fsync_per_commit: Collecting 20 samples in estimated 1.8135 s (840 iterations)
Benchmarking engine_end_to_end/insert_durable_fsync_per_commit: Analyzing
engine_end_to_end/insert_durable_fsync_per_commit
                        time:   [2.1191 ms 2.3547 ms 2.7699 ms]
Found 2 outliers among 20 measurements (10.00%)
  2 (10.00%) high severe


##### Lauf 3/3 Einheit=engine_end_to_end/search_hybrid_top10_1_callers: <REPO>/target/release/deps/engine_core_bench-6401e16b7023d1a1 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^engine_end_to_end/search_hybrid_top10_1_callers$
Gnuplot not found, using plotters backend
Benchmarking engine_end_to_end/search_hybrid_top10_1_callers
Benchmarking engine_end_to_end/search_hybrid_top10_1_callers: Warming up for 500.00 ms
Benchmarking engine_end_to_end/search_hybrid_top10_1_callers: Collecting 20 samples in estimated 1.6285 s (2100 iterations)
Benchmarking engine_end_to_end/search_hybrid_top10_1_callers: Analyzing
engine_end_to_end/search_hybrid_top10_1_callers
                        time:   [750.56 µs 754.44 µs 757.60 µs]


##### Lauf 3/3 Einheit=engine_end_to_end/search_hybrid_top10_16_callers: <REPO>/target/release/deps/engine_core_bench-6401e16b7023d1a1 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^engine_end_to_end/search_hybrid_top10_16_callers$
Gnuplot not found, using plotters backend
Benchmarking engine_end_to_end/search_hybrid_top10_16_callers
Benchmarking engine_end_to_end/search_hybrid_top10_16_callers: Warming up for 500.00 ms
Benchmarking engine_end_to_end/search_hybrid_top10_16_callers: Collecting 20 samples in estimated 2.4593 s (420 iterations)
Benchmarking engine_end_to_end/search_hybrid_top10_16_callers: Analyzing
engine_end_to_end/search_hybrid_top10_16_callers
                        time:   [3.7201 ms 3.7551 ms 3.7932 ms]


##### Lauf 3/3 Einheit=engine_open/reopen_2k_chunks: <REPO>/target/release/deps/engine_core_bench-6401e16b7023d1a1 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^engine_open/reopen_2k_chunks$
Gnuplot not found, using plotters backend
Benchmarking engine_open/reopen_2k_chunks
Benchmarking engine_open/reopen_2k_chunks: Warming up for 500.00 ms
Benchmarking engine_open/reopen_2k_chunks: Collecting 10 samples in estimated 1.7903 s (110 iterations)
Benchmarking engine_open/reopen_2k_chunks: Analyzing
engine_open/reopen_2k_chunks
                        time:   [16.059 ms 16.086 ms 16.127 ms]
Found 2 outliers among 10 measurements (20.00%)
  1 (10.00%) high mild
  1 (10.00%) high severe

```

## `bench__crypto__crypto_benchmarks` - FAIL

11 Benchmarks x 3 Lauf/Laeufe (11 Einheiten, benchmark) | INVALID: Swap-I/O waehrend Messung (8 Seiten, erlaubt 0)

```
Benchmarking aes_256_gcm_siv_decrypt/65536: Collecting 25 samples in estimated 1.5219 s (16k iterations)
Benchmarking aes_256_gcm_siv_decrypt/65536: Analyzing
aes_256_gcm_siv_decrypt/65536
                        time:   [93.309 µs 93.432 µs 93.561 µs]
                        thrpt:  [668.01 MiB/s 668.94 MiB/s 669.82 MiB/s]
Found 4 outliers among 25 measurements (16.00%)
  1 (4.00%) low mild
  2 (8.00%) high mild
  1 (4.00%) high severe


##### Lauf 2/3 Einheit=aes_256_gcm_siv_decrypt/1048576: <REPO>/target/release/deps/crypto_benchmarks-d33f1340e18d0840 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^aes_256_gcm_siv_decrypt/1048576$
Gnuplot not found, using plotters backend
Benchmarking aes_256_gcm_siv_decrypt/1048576
Benchmarking aes_256_gcm_siv_decrypt/1048576: Warming up for 500.00 ms
Benchmarking aes_256_gcm_siv_decrypt/1048576: Collecting 25 samples in estimated 1.9508 s (1300 iterations)
Benchmarking aes_256_gcm_siv_decrypt/1048576: Analyzing
aes_256_gcm_siv_decrypt/1048576
                        time:   [1.4972 ms 1.4993 ms 1.5015 ms]
                        thrpt:  [666.00 MiB/s 666.99 MiB/s 667.90 MiB/s]
Found 2 outliers among 25 measurements (8.00%)
  1 (4.00%) high mild
  1 (4.00%) high severe


##### Lauf 2/3 Einheit=aes_256_gcm_siv_decrypt/16777216: <REPO>/target/release/deps/crypto_benchmarks-d33f1340e18d0840 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^aes_256_gcm_siv_decrypt/16777216$
Gnuplot not found, using plotters backend
Benchmarking aes_256_gcm_siv_decrypt/16777216
Benchmarking aes_256_gcm_siv_decrypt/16777216: Warming up for 500.00 ms
Benchmarking aes_256_gcm_siv_decrypt/16777216: Collecting 25 samples in estimated 1.9057 s (75 iterations)
Benchmarking aes_256_gcm_siv_decrypt/16777216: Analyzing
aes_256_gcm_siv_decrypt/16777216
                        time:   [24.954 ms 24.974 ms 24.999 ms]
                        thrpt:  [640.02 MiB/s 640.67 MiB/s 641.19 MiB/s]
Found 1 outliers among 25 measurements (4.00%)
  1 (4.00%) high severe


##### Lauf 2/3 Einheit=hkdf_key_derivation_latency: <REPO>/target/release/deps/crypto_benchmarks-d33f1340e18d0840 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^hkdf_key_derivation_latency$
Gnuplot not found, using plotters backend
Benchmarking hkdf_key_derivation_latency
Benchmarking hkdf_key_derivation_latency: Warming up for 500.00 ms
Benchmarking hkdf_key_derivation_latency: Collecting 25 samples in estimated 1.5002 s (733k iterations)
Benchmarking hkdf_key_derivation_latency: Analyzing
hkdf_key_derivation_latency
                        time:   [2.0503 µs 2.0556 µs 2.0599 µs]


##### Lauf 2/3 Einheit=ledger_mac_hmac_sha256_256b: <REPO>/target/release/deps/crypto_benchmarks-d33f1340e18d0840 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^ledger_mac_hmac_sha256_256b$
Gnuplot not found, using plotters backend
Benchmarking ledger_mac_hmac_sha256_256b
Benchmarking ledger_mac_hmac_sha256_256b: Warming up for 500.00 ms
Benchmarking ledger_mac_hmac_sha256_256b: Collecting 25 samples in estimated 1.5001 s (2.3M iterations)
Benchmarking ledger_mac_hmac_sha256_256b: Analyzing
ledger_mac_hmac_sha256_256b
                        time:   [661.19 ns 661.85 ns 662.48 ns]
Found 1 outliers among 25 measurements (4.00%)
  1 (4.00%) high severe


##### Lauf 3/3 Einheit=argon2id_derive/default_64mib_t3_p1: <REPO>/target/release/deps/crypto_benchmarks-d33f1340e18d0840 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^argon2id_derive/default_64mib_t3_p1$
Gnuplot not found, using plotters backend
Benchmarking argon2id_derive/default_64mib_t3_p1
Benchmarking argon2id_derive/default_64mib_t3_p1: Warming up for 500.00 ms

Warning: Unable to complete 10 samples in 1.5s. You may wish to increase target time to 3.0s.
Benchmarking argon2id_derive/default_64mib_t3_p1: Collecting 10 samples in estimated 3.0026 s (10 iterations)
Benchmarking argon2id_derive/default_64mib_t3_p1: Analyzing
argon2id_derive/default_64mib_t3_p1
                        time:   [298.03 ms 299.02 ms 299.95 ms]


##### Lauf 3/3 Einheit=aes_256_gcm_siv_encrypt/1024: <REPO>/target/release/deps/crypto_benchmarks-d33f1340e18d0840 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^aes_256_gcm_siv_encrypt/1024$
Gnuplot not found, using plotters backend
Benchmarking aes_256_gcm_siv_encrypt/1024
Benchmarking aes_256_gcm_siv_encrypt/1024: Warming up for 500.00 ms
Benchmarking aes_256_gcm_siv_encrypt/1024: Collecting 25 samples in estimated 1.5004 s (664k iterations)
Benchmarking aes_256_gcm_siv_encrypt/1024: Analyzing
aes_256_gcm_siv_encrypt/1024
                        time:   [2.2601 µs 2.2638 µs 2.2684 µs]
                        thrpt:  [430.51 MiB/s 431.39 MiB/s 432.09 MiB/s]
Found 4 outliers among 25 measurements (16.00%)
  1 (4.00%) low mild
  1 (4.00%) high mild
  2 (8.00%) high severe


##### Lauf 3/3 Einheit=aes_256_gcm_siv_encrypt/65536: <REPO>/target/release/deps/crypto_benchmarks-d33f1340e18d0840 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^aes_256_gcm_siv_encrypt/65536$
Gnuplot not found, using plotters backend
Benchmarking aes_256_gcm_siv_encrypt/65536
Benchmarking aes_256_gcm_siv_encrypt/65536: Warming up for 500.00 ms
Benchmarking aes_256_gcm_siv_encrypt/65536: Collecting 25 samples in estimated 1.5152 s (16k iterations)
Benchmarking aes_256_gcm_siv_encrypt/65536: Analyzing
aes_256_gcm_siv_encrypt/65536
                        time:   [93.028 µs 93.106 µs 93.185 µs]
                        thrpt:  [670.71 MiB/s 671.28 MiB/s 671.84 MiB/s]


##### Lauf 3/3 Einheit=aes_256_gcm_siv_encrypt/1048576: <REPO>/target/release/deps/crypto_benchmarks-d33f1340e18d0840 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^aes_256_gcm_siv_encrypt/1048576$
Gnuplot not found, using plotters backend
Benchmarking aes_256_gcm_siv_encrypt/1048576
Benchmarking aes_256_gcm_siv_encrypt/1048576: Warming up for 500.00 ms
Benchmarking aes_256_gcm_siv_encrypt/1048576: Collecting 25 samples in estimated 1.9471 s (1300 iterations)
Benchmarking aes_256_gcm_siv_encrypt/1048576: Analyzing
aes_256_gcm_siv_encrypt/1048576
                        time:   [1.4926 ms 1.4944 ms 1.4962 ms]
                        thrpt:  [668.38 MiB/s 669.18 MiB/s 669.95 MiB/s]
Found 2 outliers among 25 measurements (8.00%)
  1 (4.00%) high mild
  1 (4.00%) high severe


##### Lauf 3/3 Einheit=aes_256_gcm_siv_encrypt/16777216: <REPO>/target/release/deps/crypto_benchmarks-d33f1340e18d0840 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^aes_256_gcm_siv_encrypt/16777216$
Gnuplot not found, using plotters backend
Benchmarking aes_256_gcm_siv_encrypt/16777216
Benchmarking aes_256_gcm_siv_encrypt/16777216: Warming up for 500.00 ms
Benchmarking aes_256_gcm_siv_encrypt/16777216: Collecting 25 samples in estimated 1.9592 s (75 iterations)
Benchmarking aes_256_gcm_siv_encrypt/16777216: Analyzing
aes_256_gcm_siv_encrypt/16777216
                        time:   [25.192 ms 25.212 ms 25.235 ms]
                        thrpt:  [634.05 MiB/s 634.61 MiB/s 635.13 MiB/s]
Found 1 outliers among 25 measurements (4.00%)
  1 (4.00%) high mild


##### Lauf 3/3 Einheit=aes_256_gcm_siv_decrypt/1024: <REPO>/target/release/deps/crypto_benchmarks-d33f1340e18d0840 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^aes_256_gcm_siv_decrypt/1024$
Gnuplot not found, using plotters backend
Benchmarking aes_256_gcm_siv_decrypt/1024
Benchmarking aes_256_gcm_siv_decrypt/1024: Warming up for 500.00 ms
Benchmarking aes_256_gcm_siv_decrypt/1024: Collecting 25 samples in estimated 1.5007 s (658k iterations)
Benchmarking aes_256_gcm_siv_decrypt/1024: Analyzing
aes_256_gcm_siv_decrypt/1024
                        time:   [2.2777 µs 2.2817 µs 2.2872 µs]
                        thrpt:  [426.97 MiB/s 427.99 MiB/s 428.76 MiB/s]
Found 2 outliers among 25 measurements (8.00%)
  2 (8.00%) high severe


##### Lauf 3/3 Einheit=aes_256_gcm_siv_decrypt/65536: <REPO>/target/release/deps/crypto_benchmarks-d33f1340e18d0840 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^aes_256_gcm_siv_decrypt/65536$
Gnuplot not found, using plotters backend
Benchmarking aes_256_gcm_siv_decrypt/65536
Benchmarking aes_256_gcm_siv_decrypt/65536: Warming up for 500.00 ms
Benchmarking aes_256_gcm_siv_decrypt/65536: Collecting 25 samples in estimated 1.5199 s (16k iterations)
Benchmarking aes_256_gcm_siv_decrypt/65536: Analyzing
aes_256_gcm_siv_decrypt/65536
                        time:   [93.363 µs 93.508 µs 93.702 µs]
                        thrpt:  [667.01 MiB/s 668.39 MiB/s 669.43 MiB/s]
Found 3 outliers among 25 measurements (12.00%)
  1 (4.00%) high mild
  2 (8.00%) high severe


##### Lauf 3/3 Einheit=aes_256_gcm_siv_decrypt/1048576: <REPO>/target/release/deps/crypto_benchmarks-d33f1340e18d0840 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^aes_256_gcm_siv_decrypt/1048576$
Gnuplot not found, using plotters backend
Benchmarking aes_256_gcm_siv_decrypt/1048576
Benchmarking aes_256_gcm_siv_decrypt/1048576: Warming up for 500.00 ms
Benchmarking aes_256_gcm_siv_decrypt/1048576: Collecting 25 samples in estimated 1.9530 s (1300 iterations)
Benchmarking aes_256_gcm_siv_decrypt/1048576: Analyzing
aes_256_gcm_siv_decrypt/1048576
                        time:   [1.4967 ms 1.4988 ms 1.5015 ms]
                        thrpt:  [666.01 MiB/s 667.22 MiB/s 668.15 MiB/s]
Found 2 outliers among 25 measurements (8.00%)
  2 (8.00%) high mild


##### Lauf 3/3 Einheit=aes_256_gcm_siv_decrypt/16777216: <REPO>/target/release/deps/crypto_benchmarks-d33f1340e18d0840 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^aes_256_gcm_siv_decrypt/16777216$
Gnuplot not found, using plotters backend
Benchmarking aes_256_gcm_siv_decrypt/16777216
Benchmarking aes_256_gcm_siv_decrypt/16777216: Warming up for 500.00 ms
Benchmarking aes_256_gcm_siv_decrypt/16777216: Collecting 25 samples in estimated 1.9118 s (75 iterations)
Benchmarking aes_256_gcm_siv_decrypt/16777216: Analyzing
aes_256_gcm_siv_decrypt/16777216
                        time:   [25.009 ms 25.022 ms 25.036 ms]
                        thrpt:  [639.09 MiB/s 639.44 MiB/s 639.76 MiB/s]


##### Lauf 3/3 Einheit=hkdf_key_derivation_latency: <REPO>/target/release/deps/crypto_benchmarks-d33f1340e18d0840 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^hkdf_key_derivation_latency$
Gnuplot not found, using plotters backend
Benchmarking hkdf_key_derivation_latency
Benchmarking hkdf_key_derivation_latency: Warming up for 500.00 ms
Benchmarking hkdf_key_derivation_latency: Collecting 25 samples in estimated 1.5001 s (732k iterations)
Benchmarking hkdf_key_derivation_latency: Analyzing
hkdf_key_derivation_latency
                        time:   [2.0483 µs 2.0516 µs 2.0554 µs]
Found 3 outliers among 25 measurements (12.00%)
  3 (12.00%) high mild


##### Lauf 3/3 Einheit=ledger_mac_hmac_sha256_256b: <REPO>/target/release/deps/crypto_benchmarks-d33f1340e18d0840 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^ledger_mac_hmac_sha256_256b$
Gnuplot not found, using plotters backend
Benchmarking ledger_mac_hmac_sha256_256b
Benchmarking ledger_mac_hmac_sha256_256b: Warming up for 500.00 ms
Benchmarking ledger_mac_hmac_sha256_256b: Collecting 25 samples in estimated 1.5000 s (2.3M iterations)
Benchmarking ledger_mac_hmac_sha256_256b: Analyzing
ledger_mac_hmac_sha256_256b
                        time:   [659.77 ns 660.14 ns 660.57 ns]
Found 2 outliers among 25 measurements (8.00%)
  1 (4.00%) high mild
  1 (4.00%) high severe

```

## `bench__graph__binary_edge_regression` - FAIL

12 Benchmarks x 3 Lauf/Laeufe (12 Einheiten, benchmark) | INVALID: Swap-I/O waehrend Messung (323 Seiten, erlaubt 0)

```
binary_edge_regression/binary_edge_insert_batch1000/n=20000_e=60000
                        time:   [152.84 ms 153.70 ms 154.66 ms]
                        thrpt:  [387.94 Kelem/s 390.37 Kelem/s 392.55 Kelem/s]


##### Lauf 2/3 Einheit=binary_edge_regression/binary_edge_lookup/n=20000_e=60000: <REPO>/target/release/deps/binary_edge_regression-e961ac9bf9eb4b1d --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^binary_edge_regression/binary_edge_lookup/n=20000_e=60000$
Gnuplot not found, using plotters backend
Benchmarking binary_edge_regression/binary_edge_lookup/n=20000_e=60000
Benchmarking binary_edge_regression/binary_edge_lookup/n=20000_e=60000: Warming up for 500.00 ms
Benchmarking binary_edge_regression/binary_edge_lookup/n=20000_e=60000: Collecting 10 samples in estimated 1.5000 s (17M iterations)
Benchmarking binary_edge_regression/binary_edge_lookup/n=20000_e=60000: Analyzing
binary_edge_regression/binary_edge_lookup/n=20000_e=60000
                        time:   [88.919 ns 89.195 ns 89.563 ns]
                        thrpt:  [11.165 Melem/s 11.211 Melem/s 11.246 Melem/s]


##### Lauf 2/3 Einheit=binary_edge_regression/binary_edge_insert/n=100000_e=300000: <REPO>/target/release/deps/binary_edge_regression-e961ac9bf9eb4b1d --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^binary_edge_regression/binary_edge_insert/n=100000_e=300000$
Gnuplot not found, using plotters backend
Benchmarking binary_edge_regression/binary_edge_insert/n=100000_e=300000
Benchmarking binary_edge_regression/binary_edge_insert/n=100000_e=300000: Warming up for 500.00 ms

Warning: Unable to complete 10 samples in 1.5s. You may wish to increase target time to 44.5s.
Benchmarking binary_edge_regression/binary_edge_insert/n=100000_e=300000: Collecting 10 samples in estimated 44.549 s (10 iterations)
Benchmarking binary_edge_regression/binary_edge_insert/n=100000_e=300000: Analyzing
binary_edge_regression/binary_edge_insert/n=100000_e=300000
                        time:   [3.3959 s 3.4018 s 3.4087 s]
                        thrpt:  [88.011 Kelem/s 88.188 Kelem/s 88.342 Kelem/s]


##### Lauf 2/3 Einheit=binary_edge_regression/binary_edge_insert_batch1000/n=100000_e=300000: <REPO>/target/release/deps/binary_edge_regression-e961ac9bf9eb4b1d --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^binary_edge_regression/binary_edge_insert_batch1000/n=100000_e=300000$
Gnuplot not found, using plotters backend
Benchmarking binary_edge_regression/binary_edge_insert_batch1000/n=100000_e=300000
Benchmarking binary_edge_regression/binary_edge_insert_batch1000/n=100000_e=300000: Warming up for 500.00 ms

Warning: Unable to complete 10 samples in 1.5s. You may wish to increase target time to 25.4s.
Benchmarking binary_edge_regression/binary_edge_insert_batch1000/n=100000_e=300000: Collecting 10 samples in estimated 25.405 s (10 iterations)
Benchmarking binary_edge_regression/binary_edge_insert_batch1000/n=100000_e=300000: Analyzing
binary_edge_regression/binary_edge_insert_batch1000/n=100000_e=300000
                        time:   [1.4797 s 1.4827 s 1.4860 s]
                        thrpt:  [201.89 Kelem/s 202.33 Kelem/s 202.75 Kelem/s]


##### Lauf 2/3 Einheit=binary_edge_regression/binary_edge_lookup/n=100000_e=300000: <REPO>/target/release/deps/binary_edge_regression-e961ac9bf9eb4b1d --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^binary_edge_regression/binary_edge_lookup/n=100000_e=300000$
Gnuplot not found, using plotters backend
Benchmarking binary_edge_regression/binary_edge_lookup/n=100000_e=300000
Benchmarking binary_edge_regression/binary_edge_lookup/n=100000_e=300000: Warming up for 500.00 ms
Benchmarking binary_edge_regression/binary_edge_lookup/n=100000_e=300000: Collecting 10 samples in estimated 1.5000 s (17M iterations)
Benchmarking binary_edge_regression/binary_edge_lookup/n=100000_e=300000: Analyzing
binary_edge_regression/binary_edge_lookup/n=100000_e=300000
                        time:   [89.353 ns 89.575 ns 89.847 ns]
                        thrpt:  [11.130 Melem/s 11.164 Melem/s 11.192 Melem/s]


##### Lauf 3/3 Einheit=binary_edge_regression/binary_edge_insert/n=1000_e=3000: <REPO>/target/release/deps/binary_edge_regression-e961ac9bf9eb4b1d --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^binary_edge_regression/binary_edge_insert/n=1000_e=3000$
Gnuplot not found, using plotters backend
Benchmarking binary_edge_regression/binary_edge_insert/n=1000_e=3000
Benchmarking binary_edge_regression/binary_edge_insert/n=1000_e=3000: Warming up for 500.00 ms
Benchmarking binary_edge_regression/binary_edge_insert/n=1000_e=3000: Collecting 10 samples in estimated 2.1024 s (110 iterations)
Benchmarking binary_edge_regression/binary_edge_insert/n=1000_e=3000: Analyzing
binary_edge_regression/binary_edge_insert/n=1000_e=3000
                        time:   [12.470 ms 12.487 ms 12.498 ms]
                        thrpt:  [240.04 Kelem/s 240.24 Kelem/s 240.58 Kelem/s]


##### Lauf 3/3 Einheit=binary_edge_regression/binary_edge_insert_batch1000/n=1000_e=3000: <REPO>/target/release/deps/binary_edge_regression-e961ac9bf9eb4b1d --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^binary_edge_regression/binary_edge_insert_batch1000/n=1000_e=3000$
Gnuplot not found, using plotters backend
Benchmarking binary_edge_regression/binary_edge_insert_batch1000/n=1000_e=3000
Benchmarking binary_edge_regression/binary_edge_insert_batch1000/n=1000_e=3000: Warming up for 500.00 ms
Benchmarking binary_edge_regression/binary_edge_insert_batch1000/n=1000_e=3000: Collecting 10 samples in estimated 1.9902 s (220 iterations)
Benchmarking binary_edge_regression/binary_edge_insert_batch1000/n=1000_e=3000: Analyzing
binary_edge_regression/binary_edge_insert_batch1000/n=1000_e=3000
                        time:   [2.1768 ms 2.2017 ms 2.2431 ms]
                        thrpt:  [1.3374 Melem/s 1.3626 Melem/s 1.3782 Melem/s]


##### Lauf 3/3 Einheit=binary_edge_regression/binary_edge_lookup/n=1000_e=3000: <REPO>/target/release/deps/binary_edge_regression-e961ac9bf9eb4b1d --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^binary_edge_regression/binary_edge_lookup/n=1000_e=3000$
Gnuplot not found, using plotters backend
Benchmarking binary_edge_regression/binary_edge_lookup/n=1000_e=3000
Benchmarking binary_edge_regression/binary_edge_lookup/n=1000_e=3000: Warming up for 500.00 ms
Benchmarking binary_edge_regression/binary_edge_lookup/n=1000_e=3000: Collecting 10 samples in estimated 1.5000 s (17M iterations)
Benchmarking binary_edge_regression/binary_edge_lookup/n=1000_e=3000: Analyzing
binary_edge_regression/binary_edge_lookup/n=1000_e=3000
                        time:   [88.035 ns 88.109 ns 88.184 ns]
                        thrpt:  [11.340 Melem/s 11.350 Melem/s 11.359 Melem/s]
Found 2 outliers among 10 measurements (20.00%)
  1 (10.00%) low mild
  1 (10.00%) high mild


##### Lauf 3/3 Einheit=binary_edge_regression/binary_edge_insert/n=5000_e=15000: <REPO>/target/release/deps/binary_edge_regression-e961ac9bf9eb4b1d --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^binary_edge_regression/binary_edge_insert/n=5000_e=15000$
Gnuplot not found, using plotters backend
Benchmarking binary_edge_regression/binary_edge_insert/n=5000_e=15000
Benchmarking binary_edge_regression/binary_edge_insert/n=5000_e=15000: Warming up for 500.00 ms
Benchmarking binary_edge_regression/binary_edge_insert/n=5000_e=15000: Collecting 10 samples in estimated 2.6582 s (20 iterations)
Benchmarking binary_edge_regression/binary_edge_insert/n=5000_e=15000: Analyzing
binary_edge_regression/binary_edge_insert/n=5000_e=15000
                        time:   [91.189 ms 91.410 ms 91.652 ms]
                        thrpt:  [163.66 Kelem/s 164.10 Kelem/s 164.49 Kelem/s]


##### Lauf 3/3 Einheit=binary_edge_regression/binary_edge_insert_batch1000/n=5000_e=15000: <REPO>/target/release/deps/binary_edge_regression-e961ac9bf9eb4b1d --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^binary_edge_regression/binary_edge_insert_batch1000/n=5000_e=15000$
Gnuplot not found, using plotters backend
Benchmarking binary_edge_regression/binary_edge_insert_batch1000/n=5000_e=15000
Benchmarking binary_edge_regression/binary_edge_insert_batch1000/n=5000_e=15000: Warming up for 500.00 ms
Benchmarking binary_edge_regression/binary_edge_insert_batch1000/n=5000_e=15000: Collecting 10 samples in estimated 1.7723 s (30 iterations)
Benchmarking binary_edge_regression/binary_edge_insert_batch1000/n=5000_e=15000: Analyzing
binary_edge_regression/binary_edge_insert_batch1000/n=5000_e=15000
                        time:   [17.557 ms 17.706 ms 17.891 ms]
                        thrpt:  [838.41 Kelem/s 847.19 Kelem/s 854.34 Kelem/s]
Found 2 outliers among 10 measurements (20.00%)
  1 (10.00%) high mild
  1 (10.00%) high severe


##### Lauf 3/3 Einheit=binary_edge_regression/binary_edge_lookup/n=5000_e=15000: <REPO>/target/release/deps/binary_edge_regression-e961ac9bf9eb4b1d --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^binary_edge_regression/binary_edge_lookup/n=5000_e=15000$
Gnuplot not found, using plotters backend
Benchmarking binary_edge_regression/binary_edge_lookup/n=5000_e=15000
Benchmarking binary_edge_regression/binary_edge_lookup/n=5000_e=15000: Warming up for 500.00 ms
Benchmarking binary_edge_regression/binary_edge_lookup/n=5000_e=15000: Collecting 10 samples in estimated 1.5000 s (17M iterations)
Benchmarking binary_edge_regression/binary_edge_lookup/n=5000_e=15000: Analyzing
binary_edge_regression/binary_edge_lookup/n=5000_e=15000
                        time:   [89.106 ns 89.379 ns 89.603 ns]
                        thrpt:  [11.160 Melem/s 11.188 Melem/s 11.223 Melem/s]
Found 2 outliers among 10 measurements (20.00%)
  2 (20.00%) high mild


##### Lauf 3/3 Einheit=binary_edge_regression/binary_edge_insert/n=20000_e=60000: <REPO>/target/release/deps/binary_edge_regression-e961ac9bf9eb4b1d --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^binary_edge_regression/binary_edge_insert/n=20000_e=60000$
Gnuplot not found, using plotters backend
Benchmarking binary_edge_regression/binary_edge_insert/n=20000_e=60000
Benchmarking binary_edge_regression/binary_edge_insert/n=20000_e=60000: Warming up for 500.00 ms

Warning: Unable to complete 10 samples in 1.5s. You may wish to increase target time to 6.6s.
Benchmarking binary_edge_regression/binary_edge_insert/n=20000_e=60000: Collecting 10 samples in estimated 6.6259 s (10 iterations)
Benchmarking binary_edge_regression/binary_edge_insert/n=20000_e=60000: Analyzing
binary_edge_regression/binary_edge_insert/n=20000_e=60000
                        time:   [468.41 ms 469.41 ms 470.45 ms]
                        thrpt:  [127.54 Kelem/s 127.82 Kelem/s 128.09 Kelem/s]


##### Lauf 3/3 Einheit=binary_edge_regression/binary_edge_insert_batch1000/n=20000_e=60000: <REPO>/target/release/deps/binary_edge_regression-e961ac9bf9eb4b1d --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^binary_edge_regression/binary_edge_insert_batch1000/n=20000_e=60000$
Gnuplot not found, using plotters backend
Benchmarking binary_edge_regression/binary_edge_insert_batch1000/n=20000_e=60000
Benchmarking binary_edge_regression/binary_edge_insert_batch1000/n=20000_e=60000: Warming up for 500.00 ms

Warning: Unable to complete 10 samples in 1.5s. You may wish to increase target time to 3.4s.
Benchmarking binary_edge_regression/binary_edge_insert_batch1000/n=20000_e=60000: Collecting 10 samples in estimated 3.3611 s (10 iterations)
Benchmarking binary_edge_regression/binary_edge_insert_batch1000/n=20000_e=60000: Analyzing
binary_edge_regression/binary_edge_insert_batch1000/n=20000_e=60000
                        time:   [152.60 ms 153.59 ms 154.60 ms]
                        thrpt:  [388.10 Kelem/s 390.65 Kelem/s 393.20 Kelem/s]


##### Lauf 3/3 Einheit=binary_edge_regression/binary_edge_lookup/n=20000_e=60000: <REPO>/target/release/deps/binary_edge_regression-e961ac9bf9eb4b1d --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^binary_edge_regression/binary_edge_lookup/n=20000_e=60000$
Gnuplot not found, using plotters backend
Benchmarking binary_edge_regression/binary_edge_lookup/n=20000_e=60000
Benchmarking binary_edge_regression/binary_edge_lookup/n=20000_e=60000: Warming up for 500.00 ms
Benchmarking binary_edge_regression/binary_edge_lookup/n=20000_e=60000: Collecting 10 samples in estimated 1.5000 s (17M iterations)
Benchmarking binary_edge_regression/binary_edge_lookup/n=20000_e=60000: Analyzing
binary_edge_regression/binary_edge_lookup/n=20000_e=60000
                        time:   [89.072 ns 89.397 ns 89.598 ns]
                        thrpt:  [11.161 Melem/s 11.186 Melem/s 11.227 Melem/s]


##### Lauf 3/3 Einheit=binary_edge_regression/binary_edge_insert/n=100000_e=300000: <REPO>/target/release/deps/binary_edge_regression-e961ac9bf9eb4b1d --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^binary_edge_regression/binary_edge_insert/n=100000_e=300000$
Gnuplot not found, using plotters backend
Benchmarking binary_edge_regression/binary_edge_insert/n=100000_e=300000
Benchmarking binary_edge_regression/binary_edge_insert/n=100000_e=300000: Warming up for 500.00 ms

Warning: Unable to complete 10 samples in 1.5s. You may wish to increase target time to 44.6s.
Benchmarking binary_edge_regression/binary_edge_insert/n=100000_e=300000: Collecting 10 samples in estimated 44.560 s (10 iterations)
Benchmarking binary_edge_regression/binary_edge_insert/n=100000_e=300000: Analyzing
binary_edge_regression/binary_edge_insert/n=100000_e=300000
                        time:   [3.4127 s 3.4170 s 3.4216 s]
                        thrpt:  [87.678 Kelem/s 87.797 Kelem/s 87.907 Kelem/s]


##### Lauf 3/3 Einheit=binary_edge_regression/binary_edge_insert_batch1000/n=100000_e=300000: <REPO>/target/release/deps/binary_edge_regression-e961ac9bf9eb4b1d --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^binary_edge_regression/binary_edge_insert_batch1000/n=100000_e=300000$
Gnuplot not found, using plotters backend
Benchmarking binary_edge_regression/binary_edge_insert_batch1000/n=100000_e=300000
Benchmarking binary_edge_regression/binary_edge_insert_batch1000/n=100000_e=300000: Warming up for 500.00 ms

Warning: Unable to complete 10 samples in 1.5s. You may wish to increase target time to 25.5s.
Benchmarking binary_edge_regression/binary_edge_insert_batch1000/n=100000_e=300000: Collecting 10 samples in estimated 25.472 s (10 iterations)
Benchmarking binary_edge_regression/binary_edge_insert_batch1000/n=100000_e=300000: Analyzing
binary_edge_regression/binary_edge_insert_batch1000/n=100000_e=300000
                        time:   [1.4739 s 1.4782 s 1.4823 s]
                        thrpt:  [202.39 Kelem/s 202.95 Kelem/s 203.55 Kelem/s]


##### Lauf 3/3 Einheit=binary_edge_regression/binary_edge_lookup/n=100000_e=300000: <REPO>/target/release/deps/binary_edge_regression-e961ac9bf9eb4b1d --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^binary_edge_regression/binary_edge_lookup/n=100000_e=300000$
Gnuplot not found, using plotters backend
Benchmarking binary_edge_regression/binary_edge_lookup/n=100000_e=300000
Benchmarking binary_edge_regression/binary_edge_lookup/n=100000_e=300000: Warming up for 500.00 ms
Benchmarking binary_edge_regression/binary_edge_lookup/n=100000_e=300000: Collecting 10 samples in estimated 1.5000 s (17M iterations)
Benchmarking binary_edge_regression/binary_edge_lookup/n=100000_e=300000: Analyzing
binary_edge_regression/binary_edge_lookup/n=100000_e=300000
                        time:   [88.812 ns 88.955 ns 89.084 ns]
                        thrpt:  [11.225 Melem/s 11.242 Melem/s 11.260 Melem/s]

```

## `bench__graph__csr_traversal_bench` - FAIL

14 Benchmarks x 3 Lauf/Laeufe (1 Einheiten, benchmark) | INVALID: Swap-I/O waehrend Messung (67 Seiten, erlaubt 0)

```
CSR_Traversal/bfs_2hop/n=10000_e=30000
                        time:   [210.44 ns 210.90 ns 211.28 ns]
Found 1 outliers among 25 measurements (4.00%)
  1 (4.00%) high severe
Benchmarking CSR_Traversal/get_neighbors/n=10000_e=30000
Benchmarking CSR_Traversal/get_neighbors/n=10000_e=30000: Warming up for 500.00 ms
Benchmarking CSR_Traversal/get_neighbors/n=10000_e=30000: Collecting 25 samples in estimated 1.5000 s (17M iterations)
Benchmarking CSR_Traversal/get_neighbors/n=10000_e=30000: Analyzing
CSR_Traversal/get_neighbors/n=10000_e=30000
                        time:   [88.975 ns 89.073 ns 89.195 ns]
Found 2 outliers among 25 measurements (8.00%)
  1 (4.00%) low mild
  1 (4.00%) high severe
Benchmarking CSR_Traversal/bfs_2hop_with_pending/n=10000_e=30000_p=100
Benchmarking CSR_Traversal/bfs_2hop_with_pending/n=10000_e=30000_p=100: Warming up for 500.00 ms
Benchmarking CSR_Traversal/bfs_2hop_with_pending/n=10000_e=30000_p=100: Collecting 25 samples in estimated 1.5000 s (7.3M iterations)
Benchmarking CSR_Traversal/bfs_2hop_with_pending/n=10000_e=30000_p=100: Analyzing
CSR_Traversal/bfs_2hop_with_pending/n=10000_e=30000_p=100
                        time:   [205.33 ns 205.56 ns 205.83 ns]
Found 2 outliers among 25 measurements (8.00%)
  2 (8.00%) high mild

Benchmarking CSR_Mutation/commit_one_edge/delta
Benchmarking CSR_Mutation/commit_one_edge/delta: Warming up for 500.00 ms
Benchmarking CSR_Mutation/commit_one_edge/delta: Collecting 10 samples in estimated 2.1132 s (30 iterations)
Benchmarking CSR_Mutation/commit_one_edge/delta: Analyzing
CSR_Mutation/commit_one_edge/delta
                        time:   [7.5869 µs 7.9872 µs 8.3921 µs]
Benchmarking CSR_Mutation/commit_one_edge/full_rebuild
Benchmarking CSR_Mutation/commit_one_edge/full_rebuild: Warming up for 500.00 ms
Benchmarking CSR_Mutation/commit_one_edge/full_rebuild: Collecting 10 samples in estimated 1.5779 s (20 iterations)
Benchmarking CSR_Mutation/commit_one_edge/full_rebuild: Analyzing
CSR_Mutation/commit_one_edge/full_rebuild
                        time:   [4.9409 µs 5.2479 µs 5.6421 µs]
Found 2 outliers among 10 measurements (20.00%)
  2 (20.00%) high severe
Benchmarking CSR_Mutation/compact_1000_pending/10000
Benchmarking CSR_Mutation/compact_1000_pending/10000: Warming up for 500.00 ms

Warning: Unable to complete 10 samples in 1.5s. You may wish to increase target time to 2.0s.
Benchmarking CSR_Mutation/compact_1000_pending/10000: Collecting 10 samples in estimated 1.9882 s (10 iterations)
Benchmarking CSR_Mutation/compact_1000_pending/10000: Analyzing
CSR_Mutation/compact_1000_pending/10000
                        time:   [1.7106 ms 1.7745 ms 1.8377 ms]
Benchmarking CSR_Mutation/compact_1000_pending/100000
Benchmarking CSR_Mutation/compact_1000_pending/100000: Warming up for 500.00 ms

Warning: Unable to complete 10 samples in 1.5s. You may wish to increase target time to 31.4s.
Benchmarking CSR_Mutation/compact_1000_pending/100000: Collecting 10 samples in estimated 31.410 s (10 iterations)
Benchmarking CSR_Mutation/compact_1000_pending/100000: Analyzing
CSR_Mutation/compact_1000_pending/100000
                        time:   [21.919 ms 22.426 ms 22.985 ms]

Benchmarking CSR_Hub_PPR/bfs_2hop_hub/1000
Benchmarking CSR_Hub_PPR/bfs_2hop_hub/1000: Warming up for 500.00 ms
Benchmarking CSR_Hub_PPR/bfs_2hop_hub/1000: Collecting 10 samples in estimated 1.5017 s (11k iterations)
Benchmarking CSR_Hub_PPR/bfs_2hop_hub/1000: Analyzing
CSR_Hub_PPR/bfs_2hop_hub/1000
                        time:   [135.24 µs 135.52 µs 136.13 µs]
Found 2 outliers among 10 measurements (20.00%)
  2 (20.00%) high severe
Benchmarking CSR_Hub_PPR/bfs_2hop_hub/100000
Benchmarking CSR_Hub_PPR/bfs_2hop_hub/100000: Warming up for 500.00 ms
Benchmarking CSR_Hub_PPR/bfs_2hop_hub/100000: Collecting 10 samples in estimated 1.5738 s (605 iterations)
Benchmarking CSR_Hub_PPR/bfs_2hop_hub/100000: Analyzing
CSR_Hub_PPR/bfs_2hop_hub/100000
                        time:   [2.5753 ms 2.5802 ms 2.5846 ms]
Found 1 outliers among 10 measurements (10.00%)
  1 (10.00%) high severe
Benchmarking CSR_Hub_PPR/ppr_n=5000/forward_push
Benchmarking CSR_Hub_PPR/ppr_n=5000/forward_push: Warming up for 500.00 ms
Benchmarking CSR_Hub_PPR/ppr_n=5000/forward_push: Collecting 10 samples in estimated 1.5090 s (4895 iterations)
Benchmarking CSR_Hub_PPR/ppr_n=5000/forward_push: Analyzing
CSR_Hub_PPR/ppr_n=5000/forward_push
                        time:   [307.89 µs 308.57 µs 309.74 µs]
Found 2 outliers among 10 measurements (20.00%)
  2 (20.00%) high severe
Benchmarking CSR_Hub_PPR/ppr_n=5000/power_iteration
Benchmarking CSR_Hub_PPR/ppr_n=5000/power_iteration: Warming up for 500.00 ms
Benchmarking CSR_Hub_PPR/ppr_n=5000/power_iteration: Collecting 10 samples in estimated 1.5030 s (5060 iterations)
Benchmarking CSR_Hub_PPR/ppr_n=5000/power_iteration: Analyzing
CSR_Hub_PPR/ppr_n=5000/power_iteration
                        time:   [297.39 µs 297.91 µs 298.39 µs]


##### Lauf 3/3 Einheit=ALL: <REPO>/target/release/deps/csr_traversal_bench-8a5da1c18766f4ba --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot
Gnuplot not found, using plotters backend
Benchmarking CSR_Traversal/bfs_2hop/n=1000_e=3000
Benchmarking CSR_Traversal/bfs_2hop/n=1000_e=3000: Warming up for 500.00 ms
Benchmarking CSR_Traversal/bfs_2hop/n=1000_e=3000: Collecting 25 samples in estimated 1.5000 s (7.1M iterations)
Benchmarking CSR_Traversal/bfs_2hop/n=1000_e=3000: Analyzing
CSR_Traversal/bfs_2hop/n=1000_e=3000
                        time:   [210.32 ns 210.51 ns 210.74 ns]
Found 2 outliers among 25 measurements (8.00%)
  1 (4.00%) high mild
  1 (4.00%) high severe
Benchmarking CSR_Traversal/get_neighbors/n=1000_e=3000
Benchmarking CSR_Traversal/get_neighbors/n=1000_e=3000: Warming up for 500.00 ms
Benchmarking CSR_Traversal/get_neighbors/n=1000_e=3000: Collecting 25 samples in estimated 1.5000 s (17M iterations)
Benchmarking CSR_Traversal/get_neighbors/n=1000_e=3000: Analyzing
CSR_Traversal/get_neighbors/n=1000_e=3000
                        time:   [89.072 ns 89.128 ns 89.195 ns]
Found 2 outliers among 25 measurements (8.00%)
  1 (4.00%) high mild
  1 (4.00%) high severe
Benchmarking CSR_Traversal/bfs_2hop_with_pending/n=1000_e=3000_p=100
Benchmarking CSR_Traversal/bfs_2hop_with_pending/n=1000_e=3000_p=100: Warming up for 500.00 ms
Benchmarking CSR_Traversal/bfs_2hop_with_pending/n=1000_e=3000_p=100: Collecting 25 samples in estimated 1.5001 s (1.4M iterations)
Benchmarking CSR_Traversal/bfs_2hop_with_pending/n=1000_e=3000_p=100: Analyzing
CSR_Traversal/bfs_2hop_with_pending/n=1000_e=3000_p=100
                        time:   [1.0568 µs 1.0580 µs 1.0597 µs]
Found 1 outliers among 25 measurements (4.00%)
  1 (4.00%) high severe
Benchmarking CSR_Traversal/bfs_2hop/n=10000_e=30000
Benchmarking CSR_Traversal/bfs_2hop/n=10000_e=30000: Warming up for 500.00 ms
Benchmarking CSR_Traversal/bfs_2hop/n=10000_e=30000: Collecting 25 samples in estimated 1.5000 s (7.1M iterations)
Benchmarking CSR_Traversal/bfs_2hop/n=10000_e=30000: Analyzing
CSR_Traversal/bfs_2hop/n=10000_e=30000
                        time:   [210.95 ns 211.39 ns 211.94 ns]
Found 1 outliers among 25 measurements (4.00%)
  1 (4.00%) high mild
Benchmarking CSR_Traversal/get_neighbors/n=10000_e=30000
Benchmarking CSR_Traversal/get_neighbors/n=10000_e=30000: Warming up for 500.00 ms
Benchmarking CSR_Traversal/get_neighbors/n=10000_e=30000: Collecting 25 samples in estimated 1.5000 s (17M iterations)
Benchmarking CSR_Traversal/get_neighbors/n=10000_e=30000: Analyzing
CSR_Traversal/get_neighbors/n=10000_e=30000
                        time:   [90.216 ns 90.824 ns 91.265 ns]
Found 1 outliers among 25 measurements (4.00%)
  1 (4.00%) high mild
Benchmarking CSR_Traversal/bfs_2hop_with_pending/n=10000_e=30000_p=100
Benchmarking CSR_Traversal/bfs_2hop_with_pending/n=10000_e=30000_p=100: Warming up for 500.00 ms
Benchmarking CSR_Traversal/bfs_2hop_with_pending/n=10000_e=30000_p=100: Collecting 25 samples in estimated 1.5000 s (7.3M iterations)
Benchmarking CSR_Traversal/bfs_2hop_with_pending/n=10000_e=30000_p=100: Analyzing
CSR_Traversal/bfs_2hop_with_pending/n=10000_e=30000_p=100
                        time:   [206.65 ns 207.22 ns 207.72 ns]
Found 1 outliers among 25 measurements (4.00%)
  1 (4.00%) high mild

Benchmarking CSR_Mutation/commit_one_edge/delta
Benchmarking CSR_Mutation/commit_one_edge/delta: Warming up for 500.00 ms
Benchmarking CSR_Mutation/commit_one_edge/delta: Collecting 10 samples in estimated 2.1170 s (30 iterations)
Benchmarking CSR_Mutation/commit_one_edge/delta: Analyzing
CSR_Mutation/commit_one_edge/delta
                        time:   [8.1022 µs 8.5460 µs 9.1466 µs]
Found 1 outliers among 10 measurements (10.00%)
  1 (10.00%) high mild
Benchmarking CSR_Mutation/commit_one_edge/full_rebuild
Benchmarking CSR_Mutation/commit_one_edge/full_rebuild: Warming up for 500.00 ms
Benchmarking CSR_Mutation/commit_one_edge/full_rebuild: Collecting 10 samples in estimated 1.5834 s (20 iterations)
Benchmarking CSR_Mutation/commit_one_edge/full_rebuild: Analyzing
CSR_Mutation/commit_one_edge/full_rebuild
                        time:   [5.0523 µs 5.2217 µs 5.4693 µs]
Found 1 outliers among 10 measurements (10.00%)
  1 (10.00%) high severe
Benchmarking CSR_Mutation/compact_1000_pending/10000
Benchmarking CSR_Mutation/compact_1000_pending/10000: Warming up for 500.00 ms

Warning: Unable to complete 10 samples in 1.5s. You may wish to increase target time to 2.0s.
Benchmarking CSR_Mutation/compact_1000_pending/10000: Collecting 10 samples in estimated 1.9875 s (10 iterations)
Benchmarking CSR_Mutation/compact_1000_pending/10000: Analyzing
CSR_Mutation/compact_1000_pending/10000
                        time:   [1.6759 ms 1.7247 ms 1.7765 ms]
Benchmarking CSR_Mutation/compact_1000_pending/100000
Benchmarking CSR_Mutation/compact_1000_pending/100000: Warming up for 500.00 ms

Warning: Unable to complete 10 samples in 1.5s. You may wish to increase target time to 31.2s.
Benchmarking CSR_Mutation/compact_1000_pending/100000: Collecting 10 samples in estimated 31.200 s (10 iterations)
Benchmarking CSR_Mutation/compact_1000_pending/100000: Analyzing
CSR_Mutation/compact_1000_pending/100000
                        time:   [21.354 ms 21.656 ms 21.992 ms]

Benchmarking CSR_Hub_PPR/bfs_2hop_hub/1000
Benchmarking CSR_Hub_PPR/bfs_2hop_hub/1000: Warming up for 500.00 ms
Benchmarking CSR_Hub_PPR/bfs_2hop_hub/1000: Collecting 10 samples in estimated 1.5071 s (11k iterations)
Benchmarking CSR_Hub_PPR/bfs_2hop_hub/1000: Analyzing
CSR_Hub_PPR/bfs_2hop_hub/1000
                        time:   [135.90 µs 136.02 µs 136.16 µs]
Found 2 outliers among 10 measurements (20.00%)
  2 (20.00%) high mild
Benchmarking CSR_Hub_PPR/bfs_2hop_hub/100000
Benchmarking CSR_Hub_PPR/bfs_2hop_hub/100000: Warming up for 500.00 ms
Benchmarking CSR_Hub_PPR/bfs_2hop_hub/100000: Collecting 10 samples in estimated 1.5549 s (605 iterations)
Benchmarking CSR_Hub_PPR/bfs_2hop_hub/100000: Analyzing
CSR_Hub_PPR/bfs_2hop_hub/100000
                        time:   [2.5504 ms 2.5523 ms 2.5547 ms]
Found 1 outliers among 10 measurements (10.00%)
  1 (10.00%) high severe
Benchmarking CSR_Hub_PPR/ppr_n=5000/forward_push
Benchmarking CSR_Hub_PPR/ppr_n=5000/forward_push: Warming up for 500.00 ms
Benchmarking CSR_Hub_PPR/ppr_n=5000/forward_push: Collecting 10 samples in estimated 1.5143 s (4895 iterations)
Benchmarking CSR_Hub_PPR/ppr_n=5000/forward_push: Analyzing
CSR_Hub_PPR/ppr_n=5000/forward_push
                        time:   [307.99 µs 308.32 µs 308.74 µs]
Benchmarking CSR_Hub_PPR/ppr_n=5000/power_iteration
Benchmarking CSR_Hub_PPR/ppr_n=5000/power_iteration: Warming up for 500.00 ms
Benchmarking CSR_Hub_PPR/ppr_n=5000/power_iteration: Collecting 10 samples in estimated 1.5009 s (5060 iterations)
Benchmarking CSR_Hub_PPR/ppr_n=5000/power_iteration: Analyzing
CSR_Hub_PPR/ppr_n=5000/power_iteration
                        time:   [296.05 µs 296.39 µs 296.74 µs]

```

## `bench__infer-http__ollama_bench` - FAIL

2 Benchmarks x 3 Lauf/Laeufe (2 Einheiten, benchmark) | INVALID: Swap-I/O waehrend Messung (17 Seiten, erlaubt 0)

```

##### Lauf 1/3 Einheit=prompt/build_rag_prompt: <REPO>/target/release/deps/ollama_bench-a55e6789adb6c286 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^prompt/build_rag_prompt$
Gnuplot not found, using plotters backend
Benchmarking prompt/build_rag_prompt
Benchmarking prompt/build_rag_prompt: Warming up for 500.00 ms
Benchmarking prompt/build_rag_prompt: Collecting 25 samples in estimated 1.5001 s (392k iterations)
Benchmarking prompt/build_rag_prompt: Analyzing
prompt/build_rag_prompt time:   [3.8389 µs 3.8938 µs 3.9592 µs]
Found 1 outliers among 25 measurements (4.00%)
  1 (4.00%) high mild


##### Lauf 1/3 Einheit=prompt/xml_escape: <REPO>/target/release/deps/ollama_bench-a55e6789adb6c286 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^prompt/xml_escape$
Gnuplot not found, using plotters backend
Benchmarking prompt/xml_escape
Benchmarking prompt/xml_escape: Warming up for 500.00 ms
Benchmarking prompt/xml_escape: Collecting 25 samples in estimated 1.5006 s (596k iterations)
Benchmarking prompt/xml_escape: Analyzing
prompt/xml_escape       time:   [2.5195 µs 2.5234 µs 2.5278 µs]
Found 1 outliers among 25 measurements (4.00%)
  1 (4.00%) high mild


##### Lauf 2/3 Einheit=prompt/build_rag_prompt: <REPO>/target/release/deps/ollama_bench-a55e6789adb6c286 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^prompt/build_rag_prompt$
Gnuplot not found, using plotters backend
Benchmarking prompt/build_rag_prompt
Benchmarking prompt/build_rag_prompt: Warming up for 500.00 ms
Benchmarking prompt/build_rag_prompt: Collecting 25 samples in estimated 1.5004 s (395k iterations)
Benchmarking prompt/build_rag_prompt: Analyzing
prompt/build_rag_prompt time:   [3.7922 µs 3.8965 µs 4.0029 µs]


##### Lauf 2/3 Einheit=prompt/xml_escape: <REPO>/target/release/deps/ollama_bench-a55e6789adb6c286 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^prompt/xml_escape$
Gnuplot not found, using plotters backend
Benchmarking prompt/xml_escape
Benchmarking prompt/xml_escape: Warming up for 500.00 ms
Benchmarking prompt/xml_escape: Collecting 25 samples in estimated 1.5007 s (593k iterations)
Benchmarking prompt/xml_escape: Analyzing
prompt/xml_escape       time:   [2.5108 µs 2.5233 µs 2.5391 µs]
Found 3 outliers among 25 measurements (12.00%)
  3 (12.00%) high mild


##### Lauf 3/3 Einheit=prompt/build_rag_prompt: <REPO>/target/release/deps/ollama_bench-a55e6789adb6c286 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^prompt/build_rag_prompt$
Gnuplot not found, using plotters backend
Benchmarking prompt/build_rag_prompt
Benchmarking prompt/build_rag_prompt: Warming up for 500.00 ms
Benchmarking prompt/build_rag_prompt: Collecting 25 samples in estimated 1.5008 s (358k iterations)
Benchmarking prompt/build_rag_prompt: Analyzing
prompt/build_rag_prompt time:   [3.8076 µs 3.8646 µs 3.9565 µs]


##### Lauf 3/3 Einheit=prompt/xml_escape: <REPO>/target/release/deps/ollama_bench-a55e6789adb6c286 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^prompt/xml_escape$
Gnuplot not found, using plotters backend
Benchmarking prompt/xml_escape
Benchmarking prompt/xml_escape: Warming up for 500.00 ms
Benchmarking prompt/xml_escape: Collecting 25 samples in estimated 1.5003 s (597k iterations)
Benchmarking prompt/xml_escape: Analyzing
prompt/xml_escape       time:   [2.5049 µs 2.5068 µs 2.5087 µs]
Found 1 outliers among 25 measurements (4.00%)
  1 (4.00%) high severe

```

## `bench__ingest__bm_ingest` - FAIL

1 Benchmarks x 3 Lauf/Laeufe (1 Einheiten, benchmark) | INVALID: Swap-I/O waehrend Messung (4 Seiten, erlaubt 0)

```

##### Lauf 1/3 Einheit=bm_ingest_markdown_text: <REPO>/target/release/deps/bm_ingest-46789a714d8ede38 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^bm_ingest_markdown_text$
Gnuplot not found, using plotters backend
Benchmarking bm_ingest_markdown_text
Benchmarking bm_ingest_markdown_text: Warming up for 500.00 ms
Benchmarking bm_ingest_markdown_text: Collecting 25 samples in estimated 1.5137 s (25k iterations)
Benchmarking bm_ingest_markdown_text: Analyzing
bm_ingest_markdown_text time:   [60.528 µs 60.567 µs 60.619 µs]
Found 3 outliers among 25 measurements (12.00%)
  1 (4.00%) low mild
  2 (8.00%) high severe


##### Lauf 2/3 Einheit=bm_ingest_markdown_text: <REPO>/target/release/deps/bm_ingest-46789a714d8ede38 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^bm_ingest_markdown_text$
Gnuplot not found, using plotters backend
Benchmarking bm_ingest_markdown_text
Benchmarking bm_ingest_markdown_text: Warming up for 500.00 ms
Benchmarking bm_ingest_markdown_text: Collecting 25 samples in estimated 1.5009 s (26k iterations)
Benchmarking bm_ingest_markdown_text: Analyzing
bm_ingest_markdown_text time:   [58.358 µs 58.428 µs 58.493 µs]
Found 1 outliers among 25 measurements (4.00%)
  1 (4.00%) high mild


##### Lauf 3/3 Einheit=bm_ingest_markdown_text: <REPO>/target/release/deps/bm_ingest-46789a714d8ede38 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^bm_ingest_markdown_text$
Gnuplot not found, using plotters backend
Benchmarking bm_ingest_markdown_text
Benchmarking bm_ingest_markdown_text: Warming up for 500.00 ms
Benchmarking bm_ingest_markdown_text: Collecting 25 samples in estimated 1.5095 s (25k iterations)
Benchmarking bm_ingest_markdown_text: Analyzing
bm_ingest_markdown_text time:   [58.800 µs 58.921 µs 59.065 µs]
Found 3 outliers among 25 measurements (12.00%)
  1 (4.00%) high mild
  2 (8.00%) high severe

```

## `bench__simd__simd_bench` - FAIL

56 Benchmarks x 3 Lauf/Laeufe (56 Einheiten, benchmark) | INVALID: Swap-I/O waehrend Messung (36 Seiten, erlaubt 0)

```
Gnuplot not found, using plotters backend
Benchmarking distance_comparison/euclidean_sq_u8/own_simd/768
Benchmarking distance_comparison/euclidean_sq_u8/own_simd/768: Warming up for 500.00 ms
Benchmarking distance_comparison/euclidean_sq_u8/own_simd/768: Collecting 25 samples in estimated 1.5000 s (18M iterations)
Benchmarking distance_comparison/euclidean_sq_u8/own_simd/768: Analyzing
distance_comparison/euclidean_sq_u8/own_simd/768
                        time:   [85.295 ns 85.540 ns 85.803 ns]
                        thrpt:  [8.9507 Gelem/s 8.9783 Gelem/s 9.0041 Gelem/s]
Found 1 outliers among 25 measurements (4.00%)
  1 (4.00%) high mild


##### Lauf 3/3 Einheit=distance_comparison/euclidean_f32/own_simd/1024: <REPO>/target/release/deps/simd_bench-c53f7db2fc8e727a --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^distance_comparison/euclidean_f32/own_simd/1024$
Gnuplot not found, using plotters backend
Benchmarking distance_comparison/euclidean_f32/own_simd/1024
Benchmarking distance_comparison/euclidean_f32/own_simd/1024: Warming up for 500.00 ms
Benchmarking distance_comparison/euclidean_f32/own_simd/1024: Collecting 25 samples in estimated 1.5000 s (10M iterations)
Benchmarking distance_comparison/euclidean_f32/own_simd/1024: Analyzing
distance_comparison/euclidean_f32/own_simd/1024
                        time:   [145.43 ns 145.61 ns 145.82 ns]
                        thrpt:  [7.0223 Gelem/s 7.0327 Gelem/s 7.0410 Gelem/s]
Found 3 outliers among 25 measurements (12.00%)
  1 (4.00%) high mild
  2 (8.00%) high severe


##### Lauf 3/3 Einheit=distance_comparison/euclidean_f32/simsimd/1024: <REPO>/target/release/deps/simd_bench-c53f7db2fc8e727a --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^distance_comparison/euclidean_f32/simsimd/1024$
Gnuplot not found, using plotters backend
Benchmarking distance_comparison/euclidean_f32/simsimd/1024
Benchmarking distance_comparison/euclidean_f32/simsimd/1024: Warming up for 500.00 ms
Benchmarking distance_comparison/euclidean_f32/simsimd/1024: Collecting 25 samples in estimated 1.5000 s (4.9M iterations)
Benchmarking distance_comparison/euclidean_f32/simsimd/1024: Analyzing
distance_comparison/euclidean_f32/simsimd/1024
                        time:   [306.81 ns 306.96 ns 307.12 ns]
                        thrpt:  [3.3342 Gelem/s 3.3359 Gelem/s 3.3375 Gelem/s]


##### Lauf 3/3 Einheit=distance_comparison/euclidean_f32/scalar_autovec/1024: <REPO>/target/release/deps/simd_bench-c53f7db2fc8e727a --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^distance_comparison/euclidean_f32/scalar_autovec/1024$
Gnuplot not found, using plotters backend
Benchmarking distance_comparison/euclidean_f32/scalar_autovec/1024
Benchmarking distance_comparison/euclidean_f32/scalar_autovec/1024: Warming up for 500.00 ms
Benchmarking distance_comparison/euclidean_f32/scalar_autovec/1024: Collecting 25 samples in estimated 1.5000 s (4.0M iterations)
Benchmarking distance_comparison/euclidean_f32/scalar_autovec/1024: Analyzing
distance_comparison/euclidean_f32/scalar_autovec/1024
                        time:   [378.58 ns 378.98 ns 379.47 ns]
                        thrpt:  [2.6985 Gelem/s 2.7020 Gelem/s 2.7049 Gelem/s]
Found 3 outliers among 25 measurements (12.00%)
  2 (8.00%) high mild
  1 (4.00%) high severe


##### Lauf 3/3 Einheit=distance_comparison/cosine_f32/own_simd/1024: <REPO>/target/release/deps/simd_bench-c53f7db2fc8e727a --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^distance_comparison/cosine_f32/own_simd/1024$
Gnuplot not found, using plotters backend
Benchmarking distance_comparison/cosine_f32/own_simd/1024
Benchmarking distance_comparison/cosine_f32/own_simd/1024: Warming up for 500.00 ms
Benchmarking distance_comparison/cosine_f32/own_simd/1024: Collecting 25 samples in estimated 1.5000 s (6.8M iterations)
Benchmarking distance_comparison/cosine_f32/own_simd/1024: Analyzing
distance_comparison/cosine_f32/own_simd/1024
                        time:   [220.78 ns 220.93 ns 221.12 ns]
                        thrpt:  [4.6309 Gelem/s 4.6349 Gelem/s 4.6381 Gelem/s]
Found 2 outliers among 25 measurements (8.00%)
  2 (8.00%) high severe


##### Lauf 3/3 Einheit=distance_comparison/cosine_f32/simsimd/1024: <REPO>/target/release/deps/simd_bench-c53f7db2fc8e727a --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^distance_comparison/cosine_f32/simsimd/1024$
Gnuplot not found, using plotters backend
Benchmarking distance_comparison/cosine_f32/simsimd/1024
Benchmarking distance_comparison/cosine_f32/simsimd/1024: Warming up for 500.00 ms
Benchmarking distance_comparison/cosine_f32/simsimd/1024: Collecting 25 samples in estimated 1.5001 s (4.5M iterations)
Benchmarking distance_comparison/cosine_f32/simsimd/1024: Analyzing
distance_comparison/cosine_f32/simsimd/1024
                        time:   [334.54 ns 334.82 ns 335.15 ns]
                        thrpt:  [3.0553 Gelem/s 3.0584 Gelem/s 3.0609 Gelem/s]
Found 4 outliers among 25 measurements (16.00%)
  2 (8.00%) high mild
  2 (8.00%) high severe


##### Lauf 3/3 Einheit=distance_comparison/cosine_f32/scalar_autovec/1024: <REPO>/target/release/deps/simd_bench-c53f7db2fc8e727a --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^distance_comparison/cosine_f32/scalar_autovec/1024$
Gnuplot not found, using plotters backend
Benchmarking distance_comparison/cosine_f32/scalar_autovec/1024
Benchmarking distance_comparison/cosine_f32/scalar_autovec/1024: Warming up for 500.00 ms
Benchmarking distance_comparison/cosine_f32/scalar_autovec/1024: Collecting 25 samples in estimated 1.5001 s (1.4M iterations)
Benchmarking distance_comparison/cosine_f32/scalar_autovec/1024: Analyzing
distance_comparison/cosine_f32/scalar_autovec/1024
                        time:   [1.1114 µs 1.1127 µs 1.1138 µs]
                        thrpt:  [919.40 Melem/s 920.28 Melem/s 921.33 Melem/s]
Found 1 outliers among 25 measurements (4.00%)
  1 (4.00%) high severe


##### Lauf 3/3 Einheit=distance_comparison/dot_product_f32/own_simd/1024: <REPO>/target/release/deps/simd_bench-c53f7db2fc8e727a --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^distance_comparison/dot_product_f32/own_simd/1024$
Gnuplot not found, using plotters backend
Benchmarking distance_comparison/dot_product_f32/own_simd/1024
Benchmarking distance_comparison/dot_product_f32/own_simd/1024: Warming up for 500.00 ms
Benchmarking distance_comparison/dot_product_f32/own_simd/1024: Collecting 25 samples in estimated 1.5000 s (11M iterations)
Benchmarking distance_comparison/dot_product_f32/own_simd/1024: Analyzing
distance_comparison/dot_product_f32/own_simd/1024
                        time:   [133.84 ns 134.11 ns 134.37 ns]
                        thrpt:  [7.6208 Gelem/s 7.6355 Gelem/s 7.6507 Gelem/s]
Found 4 outliers among 25 measurements (16.00%)
  1 (4.00%) low severe
  2 (8.00%) low mild
  1 (4.00%) high mild


##### Lauf 3/3 Einheit=distance_comparison/dot_product_f32/simsimd/1024: <REPO>/target/release/deps/simd_bench-c53f7db2fc8e727a --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^distance_comparison/dot_product_f32/simsimd/1024$
Gnuplot not found, using plotters backend
Benchmarking distance_comparison/dot_product_f32/simsimd/1024
Benchmarking distance_comparison/dot_product_f32/simsimd/1024: Warming up for 500.00 ms
Benchmarking distance_comparison/dot_product_f32/simsimd/1024: Collecting 25 samples in estimated 1.5000 s (5.0M iterations)
Benchmarking distance_comparison/dot_product_f32/simsimd/1024: Analyzing
distance_comparison/dot_product_f32/simsimd/1024
                        time:   [296.69 ns 296.89 ns 297.08 ns]
                        thrpt:  [3.4469 Gelem/s 3.4491 Gelem/s 3.4514 Gelem/s]
Found 2 outliers among 25 measurements (8.00%)
  1 (4.00%) low mild
  1 (4.00%) high mild


##### Lauf 3/3 Einheit=distance_comparison/dot_product_f32/scalar_autovec/1024: <REPO>/target/release/deps/simd_bench-c53f7db2fc8e727a --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^distance_comparison/dot_product_f32/scalar_autovec/1024$
Gnuplot not found, using plotters backend
Benchmarking distance_comparison/dot_product_f32/scalar_autovec/1024
Benchmarking distance_comparison/dot_product_f32/scalar_autovec/1024: Warming up for 500.00 ms
Benchmarking distance_comparison/dot_product_f32/scalar_autovec/1024: Collecting 25 samples in estimated 1.5000 s (4.0M iterations)
Benchmarking distance_comparison/dot_product_f32/scalar_autovec/1024: Analyzing
distance_comparison/dot_product_f32/scalar_autovec/1024
                        time:   [372.49 ns 372.94 ns 373.55 ns]
                        thrpt:  [2.7413 Gelem/s 2.7457 Gelem/s 2.7490 Gelem/s]
Found 2 outliers among 25 measurements (8.00%)
  2 (8.00%) high mild


##### Lauf 3/3 Einheit=distance_comparison/cosine_f32_bytes/own_simd/1024: <REPO>/target/release/deps/simd_bench-c53f7db2fc8e727a --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^distance_comparison/cosine_f32_bytes/own_simd/1024$
Gnuplot not found, using plotters backend
Benchmarking distance_comparison/cosine_f32_bytes/own_simd/1024
Benchmarking distance_comparison/cosine_f32_bytes/own_simd/1024: Warming up for 500.00 ms
Benchmarking distance_comparison/cosine_f32_bytes/own_simd/1024: Collecting 25 samples in estimated 1.5001 s (6.8M iterations)
Benchmarking distance_comparison/cosine_f32_bytes/own_simd/1024: Analyzing
distance_comparison/cosine_f32_bytes/own_simd/1024
                        time:   [219.07 ns 219.66 ns 220.21 ns]
                        thrpt:  [4.6502 Gelem/s 4.6618 Gelem/s 4.6742 Gelem/s]
Found 3 outliers among 25 measurements (12.00%)
  1 (4.00%) low mild
  1 (4.00%) high mild
  1 (4.00%) high severe


##### Lauf 3/3 Einheit=distance_comparison/euclidean_f32_bytes/own_simd/1024: <REPO>/target/release/deps/simd_bench-c53f7db2fc8e727a --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^distance_comparison/euclidean_f32_bytes/own_simd/1024$
Gnuplot not found, using plotters backend
Benchmarking distance_comparison/euclidean_f32_bytes/own_simd/1024
Benchmarking distance_comparison/euclidean_f32_bytes/own_simd/1024: Warming up for 500.00 ms
Benchmarking distance_comparison/euclidean_f32_bytes/own_simd/1024: Collecting 25 samples in estimated 1.5000 s (10M iterations)
Benchmarking distance_comparison/euclidean_f32_bytes/own_simd/1024: Analyzing
distance_comparison/euclidean_f32_bytes/own_simd/1024
                        time:   [143.34 ns 144.10 ns 144.76 ns]
                        thrpt:  [7.0738 Gelem/s 7.1061 Gelem/s 7.1437 Gelem/s]


##### Lauf 3/3 Einheit=distance_comparison/dot_product_f32_bytes/own_simd/1024: <REPO>/target/release/deps/simd_bench-c53f7db2fc8e727a --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^distance_comparison/dot_product_f32_bytes/own_simd/1024$
Gnuplot not found, using plotters backend
Benchmarking distance_comparison/dot_product_f32_bytes/own_simd/1024
Benchmarking distance_comparison/dot_product_f32_bytes/own_simd/1024: Warming up for 500.00 ms
Benchmarking distance_comparison/dot_product_f32_bytes/own_simd/1024: Collecting 25 samples in estimated 1.5000 s (11M iterations)
Benchmarking distance_comparison/dot_product_f32_bytes/own_simd/1024: Analyzing
distance_comparison/dot_product_f32_bytes/own_simd/1024
                        time:   [132.64 ns 132.93 ns 133.22 ns]
                        thrpt:  [7.6868 Gelem/s 7.7031 Gelem/s 7.7199 Gelem/s]
Found 4 outliers among 25 measurements (16.00%)
  3 (12.00%) high mild
  1 (4.00%) high severe


##### Lauf 3/3 Einheit=distance_comparison/dot_product_u8/own_simd/1024: <REPO>/target/release/deps/simd_bench-c53f7db2fc8e727a --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^distance_comparison/dot_product_u8/own_simd/1024$
Gnuplot not found, using plotters backend
Benchmarking distance_comparison/dot_product_u8/own_simd/1024
Benchmarking distance_comparison/dot_product_u8/own_simd/1024: Warming up for 500.00 ms
Benchmarking distance_comparison/dot_product_u8/own_simd/1024: Collecting 25 samples in estimated 1.5000 s (15M iterations)
Benchmarking distance_comparison/dot_product_u8/own_simd/1024: Analyzing
distance_comparison/dot_product_u8/own_simd/1024
                        time:   [97.067 ns 97.196 ns 97.347 ns]
                        thrpt:  [10.519 Gelem/s 10.535 Gelem/s 10.549 Gelem/s]
Found 6 outliers among 25 measurements (24.00%)
  3 (12.00%) low severe
  1 (4.00%) low mild
  2 (8.00%) high severe


##### Lauf 3/3 Einheit=distance_comparison/euclidean_sq_u8/own_simd/1024: <REPO>/target/release/deps/simd_bench-c53f7db2fc8e727a --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^distance_comparison/euclidean_sq_u8/own_simd/1024$
Gnuplot not found, using plotters backend
Benchmarking distance_comparison/euclidean_sq_u8/own_simd/1024
Benchmarking distance_comparison/euclidean_sq_u8/own_simd/1024: Warming up for 500.00 ms
Benchmarking distance_comparison/euclidean_sq_u8/own_simd/1024: Collecting 25 samples in estimated 1.5000 s (14M iterations)
Benchmarking distance_comparison/euclidean_sq_u8/own_simd/1024: Analyzing
distance_comparison/euclidean_sq_u8/own_simd/1024
                        time:   [109.89 ns 109.96 ns 110.06 ns]
                        thrpt:  [9.3036 Gelem/s 9.3123 Gelem/s 9.3182 Gelem/s]
Found 2 outliers among 25 measurements (8.00%)
  2 (8.00%) high severe

```

## `bench__store__block_cache_bench` - FAIL

3 Benchmarks x 3 Lauf/Laeufe (3 Einheiten, benchmark) | INVALID: Swap-I/O waehrend Messung (7 Seiten, erlaubt 0)

```

##### Lauf 1/3 Einheit=BlockCache_MultiThreaded_HotSet/readers_8_threads: <REPO>/target/release/deps/block_cache_bench-7da774df7eb36218 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^BlockCache_MultiThreaded_HotSet/readers_8_threads$
Gnuplot not found, using plotters backend
Benchmarking BlockCache_MultiThreaded_HotSet/readers_8_threads
Benchmarking BlockCache_MultiThreaded_HotSet/readers_8_threads: Warming up for 500.00 ms
Benchmarking BlockCache_MultiThreaded_HotSet/readers_8_threads: Collecting 25 samples in estimated 1.5049 s (31k iterations)
Benchmarking BlockCache_MultiThreaded_HotSet/readers_8_threads: Analyzing
BlockCache_MultiThreaded_HotSet/readers_8_threads
                        time:   [47.648 µs 48.242 µs 49.008 µs]
Found 5 outliers among 25 measurements (20.00%)
  1 (4.00%) low mild
  4 (16.00%) high severe


##### Lauf 1/3 Einheit=BlockCache_MultiThreaded_HotSet/readers_16_threads: <REPO>/target/release/deps/block_cache_bench-7da774df7eb36218 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^BlockCache_MultiThreaded_HotSet/readers_16_threads$
Gnuplot not found, using plotters backend
Benchmarking BlockCache_MultiThreaded_HotSet/readers_16_threads
Benchmarking BlockCache_MultiThreaded_HotSet/readers_16_threads: Warming up for 500.00 ms
Benchmarking BlockCache_MultiThreaded_HotSet/readers_16_threads: Collecting 25 samples in estimated 1.5044 s (23k iterations)
Benchmarking BlockCache_MultiThreaded_HotSet/readers_16_threads: Analyzing
BlockCache_MultiThreaded_HotSet/readers_16_threads
                        time:   [63.840 µs 64.302 µs 65.018 µs]
Found 3 outliers among 25 measurements (12.00%)
  1 (4.00%) high mild
  2 (8.00%) high severe


##### Lauf 1/3 Einheit=BlockCache_MultiThreaded_HotSet/readers_32_threads: <REPO>/target/release/deps/block_cache_bench-7da774df7eb36218 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^BlockCache_MultiThreaded_HotSet/readers_32_threads$
Gnuplot not found, using plotters backend
Benchmarking BlockCache_MultiThreaded_HotSet/readers_32_threads
Benchmarking BlockCache_MultiThreaded_HotSet/readers_32_threads: Warming up for 500.00 ms
Benchmarking BlockCache_MultiThreaded_HotSet/readers_32_threads: Collecting 25 samples in estimated 1.5023 s (15k iterations)
Benchmarking BlockCache_MultiThreaded_HotSet/readers_32_threads: Analyzing
BlockCache_MultiThreaded_HotSet/readers_32_threads
                        time:   [101.99 µs 103.06 µs 104.45 µs]
Found 4 outliers among 25 measurements (16.00%)
  2 (8.00%) high mild
  2 (8.00%) high severe


##### Lauf 2/3 Einheit=BlockCache_MultiThreaded_HotSet/readers_8_threads: <REPO>/target/release/deps/block_cache_bench-7da774df7eb36218 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^BlockCache_MultiThreaded_HotSet/readers_8_threads$
Gnuplot not found, using plotters backend
Benchmarking BlockCache_MultiThreaded_HotSet/readers_8_threads
Benchmarking BlockCache_MultiThreaded_HotSet/readers_8_threads: Warming up for 500.00 ms
Benchmarking BlockCache_MultiThreaded_HotSet/readers_8_threads: Collecting 25 samples in estimated 1.5129 s (31k iterations)
Benchmarking BlockCache_MultiThreaded_HotSet/readers_8_threads: Analyzing
BlockCache_MultiThreaded_HotSet/readers_8_threads
                        time:   [47.655 µs 48.118 µs 48.674 µs]
Found 3 outliers among 25 measurements (12.00%)
  1 (4.00%) high mild
  2 (8.00%) high severe


##### Lauf 2/3 Einheit=BlockCache_MultiThreaded_HotSet/readers_16_threads: <REPO>/target/release/deps/block_cache_bench-7da774df7eb36218 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^BlockCache_MultiThreaded_HotSet/readers_16_threads$
Gnuplot not found, using plotters backend
Benchmarking BlockCache_MultiThreaded_HotSet/readers_16_threads
Benchmarking BlockCache_MultiThreaded_HotSet/readers_16_threads: Warming up for 500.00 ms
Benchmarking BlockCache_MultiThreaded_HotSet/readers_16_threads: Collecting 25 samples in estimated 1.5143 s (23k iterations)
Benchmarking BlockCache_MultiThreaded_HotSet/readers_16_threads: Analyzing
BlockCache_MultiThreaded_HotSet/readers_16_threads
                        time:   [64.164 µs 64.638 µs 65.644 µs]
Found 4 outliers among 25 measurements (16.00%)
  1 (4.00%) high mild
  3 (12.00%) high severe


##### Lauf 2/3 Einheit=BlockCache_MultiThreaded_HotSet/readers_32_threads: <REPO>/target/release/deps/block_cache_bench-7da774df7eb36218 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^BlockCache_MultiThreaded_HotSet/readers_32_threads$
Gnuplot not found, using plotters backend
Benchmarking BlockCache_MultiThreaded_HotSet/readers_32_threads
Benchmarking BlockCache_MultiThreaded_HotSet/readers_32_threads: Warming up for 500.00 ms
Benchmarking BlockCache_MultiThreaded_HotSet/readers_32_threads: Collecting 25 samples in estimated 1.5285 s (15k iterations)
Benchmarking BlockCache_MultiThreaded_HotSet/readers_32_threads: Analyzing
BlockCache_MultiThreaded_HotSet/readers_32_threads
                        time:   [101.87 µs 102.97 µs 104.52 µs]
Found 4 outliers among 25 measurements (16.00%)
  4 (16.00%) high severe


##### Lauf 3/3 Einheit=BlockCache_MultiThreaded_HotSet/readers_8_threads: <REPO>/target/release/deps/block_cache_bench-7da774df7eb36218 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^BlockCache_MultiThreaded_HotSet/readers_8_threads$
Gnuplot not found, using plotters backend
Benchmarking BlockCache_MultiThreaded_HotSet/readers_8_threads
Benchmarking BlockCache_MultiThreaded_HotSet/readers_8_threads: Warming up for 500.00 ms
Benchmarking BlockCache_MultiThreaded_HotSet/readers_8_threads: Collecting 25 samples in estimated 1.5051 s (32k iterations)
Benchmarking BlockCache_MultiThreaded_HotSet/readers_8_threads: Analyzing
BlockCache_MultiThreaded_HotSet/readers_8_threads
                        time:   [47.543 µs 47.958 µs 48.431 µs]
Found 3 outliers among 25 measurements (12.00%)
  3 (12.00%) high severe


##### Lauf 3/3 Einheit=BlockCache_MultiThreaded_HotSet/readers_16_threads: <REPO>/target/release/deps/block_cache_bench-7da774df7eb36218 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^BlockCache_MultiThreaded_HotSet/readers_16_threads$
Gnuplot not found, using plotters backend
Benchmarking BlockCache_MultiThreaded_HotSet/readers_16_threads
Benchmarking BlockCache_MultiThreaded_HotSet/readers_16_threads: Warming up for 500.00 ms
Benchmarking BlockCache_MultiThreaded_HotSet/readers_16_threads: Collecting 25 samples in estimated 1.5149 s (23k iterations)
Benchmarking BlockCache_MultiThreaded_HotSet/readers_16_threads: Analyzing
BlockCache_MultiThreaded_HotSet/readers_16_threads
                        time:   [64.047 µs 64.565 µs 65.438 µs]
Found 1 outliers among 25 measurements (4.00%)
  1 (4.00%) high severe


##### Lauf 3/3 Einheit=BlockCache_MultiThreaded_HotSet/readers_32_threads: <REPO>/target/release/deps/block_cache_bench-7da774df7eb36218 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^BlockCache_MultiThreaded_HotSet/readers_32_threads$
Gnuplot not found, using plotters backend
Benchmarking BlockCache_MultiThreaded_HotSet/readers_32_threads
Benchmarking BlockCache_MultiThreaded_HotSet/readers_32_threads: Warming up for 500.00 ms
Benchmarking BlockCache_MultiThreaded_HotSet/readers_32_threads: Collecting 25 samples in estimated 1.5098 s (15k iterations)
Benchmarking BlockCache_MultiThreaded_HotSet/readers_32_threads: Analyzing
BlockCache_MultiThreaded_HotSet/readers_32_threads
                        time:   [101.93 µs 102.67 µs 103.71 µs]
Found 4 outliers among 25 measurements (16.00%)
  1 (4.00%) low severe
  1 (4.00%) high mild
  2 (8.00%) high severe

```

## `bench__store__lsm_commit_probe_bench` - FAIL

1 Benchmarks x 3 Lauf/Laeufe (1 Einheiten, benchmark) | INVALID: Swap-I/O waehrend Messung (3 Seiten, erlaubt 0)

```

##### Lauf 1/3 Einheit=lsm_commit_probe/single_writer_1put_per_commit: <REPO>/target/release/deps/lsm_commit_probe_bench-b370021e20438f74 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^lsm_commit_probe/single_writer_1put_per_commit$
Gnuplot not found, using plotters backend
[lsm_commit_probe] Dateisystem=ext4 Messgueltigkeit=gueltig (sofern Medium real) verschluesselt=false
Benchmarking lsm_commit_probe/single_writer_1put_per_commit
Benchmarking lsm_commit_probe/single_writer_1put_per_commit: Warming up for 500.00 ms
[lsm_commit_probe] total mean=0.000 us

Warning: Unable to complete 10 samples in 1.5s. You may wish to increase target time to 21.3s.
Benchmarking lsm_commit_probe/single_writer_1put_per_commit: Collecting 10 samples in estimated 21.346 s (10 iterations)
[lsm_commit_probe] total mean=0.000 us
[lsm_commit_probe] total mean=0.000 us
[lsm_commit_probe] total mean=0.000 us
[lsm_commit_probe] total mean=0.000 us
[lsm_commit_probe] total mean=0.000 us
[lsm_commit_probe] total mean=0.000 us
[lsm_commit_probe] total mean=0.000 us
[lsm_commit_probe] total mean=0.000 us
[lsm_commit_probe] total mean=0.000 us
[lsm_commit_probe] total mean=0.000 us
Benchmarking lsm_commit_probe/single_writer_1put_per_commit: Analyzing
lsm_commit_probe/single_writer_1put_per_commit
                        time:   [2.4206 s 2.6068 s 2.7902 s]


##### Lauf 2/3 Einheit=lsm_commit_probe/single_writer_1put_per_commit: <REPO>/target/release/deps/lsm_commit_probe_bench-b370021e20438f74 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^lsm_commit_probe/single_writer_1put_per_commit$
Gnuplot not found, using plotters backend
[lsm_commit_probe] Dateisystem=ext4 Messgueltigkeit=gueltig (sofern Medium real) verschluesselt=false
Benchmarking lsm_commit_probe/single_writer_1put_per_commit
Benchmarking lsm_commit_probe/single_writer_1put_per_commit: Warming up for 500.00 ms
[lsm_commit_probe] total mean=0.000 us

Warning: Unable to complete 10 samples in 1.5s. You may wish to increase target time to 21.4s.
Benchmarking lsm_commit_probe/single_writer_1put_per_commit: Collecting 10 samples in estimated 21.373 s (10 iterations)
[lsm_commit_probe] total mean=0.000 us
[lsm_commit_probe] total mean=0.000 us
[lsm_commit_probe] total mean=0.000 us
[lsm_commit_probe] total mean=0.000 us
[lsm_commit_probe] total mean=0.000 us
[lsm_commit_probe] total mean=0.000 us
[lsm_commit_probe] total mean=0.000 us
[lsm_commit_probe] total mean=0.000 us
[lsm_commit_probe] total mean=0.000 us
[lsm_commit_probe] total mean=0.000 us
Benchmarking lsm_commit_probe/single_writer_1put_per_commit: Analyzing
lsm_commit_probe/single_writer_1put_per_commit
                        time:   [2.1773 s 2.3133 s 2.4656 s]


##### Lauf 3/3 Einheit=lsm_commit_probe/single_writer_1put_per_commit: <REPO>/target/release/deps/lsm_commit_probe_bench-b370021e20438f74 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^lsm_commit_probe/single_writer_1put_per_commit$
Gnuplot not found, using plotters backend
[lsm_commit_probe] Dateisystem=ext4 Messgueltigkeit=gueltig (sofern Medium real) verschluesselt=false
Benchmarking lsm_commit_probe/single_writer_1put_per_commit
Benchmarking lsm_commit_probe/single_writer_1put_per_commit: Warming up for 500.00 ms
[lsm_commit_probe] total mean=0.000 us

Warning: Unable to complete 10 samples in 1.5s. You may wish to increase target time to 25.8s.
Benchmarking lsm_commit_probe/single_writer_1put_per_commit: Collecting 10 samples in estimated 25.833 s (10 iterations)
[lsm_commit_probe] total mean=0.000 us
[lsm_commit_probe] total mean=0.000 us
[lsm_commit_probe] total mean=0.000 us
[lsm_commit_probe] total mean=0.000 us
[lsm_commit_probe] total mean=0.000 us
[lsm_commit_probe] total mean=0.000 us
[lsm_commit_probe] total mean=0.000 us
[lsm_commit_probe] total mean=0.000 us
[lsm_commit_probe] total mean=0.000 us
[lsm_commit_probe] total mean=0.000 us
Benchmarking lsm_commit_probe/single_writer_1put_per_commit: Analyzing
lsm_commit_probe/single_writer_1put_per_commit
                        time:   [2.1347 s 2.3751 s 2.6587 s]

```

## `bench__store__lsm_concurrency_bench` - FAIL

5 Benchmarks x 5 Lauf/Laeufe (5 Einheiten, benchmark) | INVALID: Swap-I/O waehrend Messung (8 Seiten, erlaubt 0)

```
LSM_Concurrent_Commits/commit_tps_writers/16
                        time:   [11.312 ms 12.956 ms 16.009 ms]
                        thrpt:  [999.46  elem/s 1.2350 Kelem/s 1.4144 Kelem/s]
Found 1 outliers among 10 measurements (10.00%)
  1 (10.00%) high severe

[LSM_Compaction_Extreme_Load] übersprungen (setze CONTEXTRA_BENCH_NIGHTLY=1 für die Nightly-Gruppe)

##### Lauf 3/3 Einheit=LSM_Concurrent_Commits/commit_tps_writers/32: <REPO>/target/release/deps/lsm_concurrency_bench-4cf497d1f235594a --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^LSM_Concurrent_Commits/commit_tps_writers/32$
Gnuplot not found, using plotters backend
Benchmarking LSM_Concurrent_Commits/commit_tps_writers/32
Benchmarking LSM_Concurrent_Commits/commit_tps_writers/32: Warming up for 500.00 ms
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp

Warning: Unable to complete 10 samples in 10.0s. You may wish to increase target time to 11.5s.
Benchmarking LSM_Concurrent_Commits/commit_tps_writers/32: Collecting 10 samples in estimated 11.472 s (10 iterations)
Benchmarking LSM_Concurrent_Commits/commit_tps_writers/32: Analyzing
LSM_Concurrent_Commits/commit_tps_writers/32
                        time:   [13.352 ms 15.505 ms 17.822 ms]
                        thrpt:  [1.7955 Kelem/s 2.0639 Kelem/s 2.3966 Kelem/s]

[LSM_Compaction_Extreme_Load] übersprungen (setze CONTEXTRA_BENCH_NIGHTLY=1 für die Nightly-Gruppe)

##### Lauf 3/3 Einheit=lsm_open_close: <REPO>/target/release/deps/lsm_concurrency_bench-4cf497d1f235594a --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^lsm_open_close$
Gnuplot not found, using plotters backend
Benchmarking lsm_open_close
Benchmarking lsm_open_close: Warming up for 500.00 ms
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp

Warning: Unable to complete 25 samples in 1.5s. You may wish to increase target time to 29.8s, or reduce sample count to 10.
Benchmarking lsm_open_close: Collecting 25 samples in estimated 29.799 s (25 iterations)
Benchmarking lsm_open_close: Analyzing
lsm_open_close          time:   [15.506 ms 16.338 ms 17.155 ms]
Found 1 outliers among 25 measurements (4.00%)
  1 (4.00%) low mild

[LSM_Compaction_Extreme_Load] übersprungen (setze CONTEXTRA_BENCH_NIGHTLY=1 für die Nightly-Gruppe)

##### Lauf 4/5 Einheit=LSM_Concurrent_Commits/commit_tps_writers/1: <REPO>/target/release/deps/lsm_concurrency_bench-4cf497d1f235594a --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^LSM_Concurrent_Commits/commit_tps_writers/1$
Gnuplot not found, using plotters backend
Benchmarking LSM_Concurrent_Commits/commit_tps_writers/1
Benchmarking LSM_Concurrent_Commits/commit_tps_writers/1: Warming up for 500.00 ms
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp

Warning: Unable to complete 10 samples in 10.0s. You may wish to increase target time to 12.4s.
Benchmarking LSM_Concurrent_Commits/commit_tps_writers/1: Collecting 10 samples in estimated 12.377 s (10 iterations)
Benchmarking LSM_Concurrent_Commits/commit_tps_writers/1: Analyzing
LSM_Concurrent_Commits/commit_tps_writers/1
                        time:   [10.301 ms 11.204 ms 12.256 ms]
                        thrpt:  [81.591  elem/s 89.258  elem/s 97.076  elem/s]
Found 1 outliers among 10 measurements (10.00%)
  1 (10.00%) high mild

[LSM_Compaction_Extreme_Load] übersprungen (setze CONTEXTRA_BENCH_NIGHTLY=1 für die Nightly-Gruppe)

##### Lauf 4/5 Einheit=LSM_Concurrent_Commits/commit_tps_writers/4: <REPO>/target/release/deps/lsm_concurrency_bench-4cf497d1f235594a --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^LSM_Concurrent_Commits/commit_tps_writers/4$
Gnuplot not found, using plotters backend
Benchmarking LSM_Concurrent_Commits/commit_tps_writers/4
Benchmarking LSM_Concurrent_Commits/commit_tps_writers/4: Warming up for 500.00 ms
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp

Warning: Unable to complete 10 samples in 10.0s. You may wish to increase target time to 13.2s.
Benchmarking LSM_Concurrent_Commits/commit_tps_writers/4: Collecting 10 samples in estimated 13.164 s (10 iterations)
Benchmarking LSM_Concurrent_Commits/commit_tps_writers/4: Analyzing
LSM_Concurrent_Commits/commit_tps_writers/4
                        time:   [12.416 ms 13.040 ms 13.732 ms]
                        thrpt:  [291.28  elem/s 306.75  elem/s 322.16  elem/s]

[LSM_Compaction_Extreme_Load] übersprungen (setze CONTEXTRA_BENCH_NIGHTLY=1 für die Nightly-Gruppe)

##### Lauf 4/5 Einheit=LSM_Concurrent_Commits/commit_tps_writers/16: <REPO>/target/release/deps/lsm_concurrency_bench-4cf497d1f235594a --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^LSM_Concurrent_Commits/commit_tps_writers/16$
Gnuplot not found, using plotters backend
Benchmarking LSM_Concurrent_Commits/commit_tps_writers/16
Benchmarking LSM_Concurrent_Commits/commit_tps_writers/16: Warming up for 500.00 ms
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp

Warning: Unable to complete 10 samples in 10.0s. You may wish to increase target time to 12.4s.
Benchmarking LSM_Concurrent_Commits/commit_tps_writers/16: Collecting 10 samples in estimated 12.442 s (10 iterations)
Benchmarking LSM_Concurrent_Commits/commit_tps_writers/16: Analyzing
LSM_Concurrent_Commits/commit_tps_writers/16
                        time:   [11.829 ms 12.741 ms 13.678 ms]
                        thrpt:  [1.1698 Kelem/s 1.2558 Kelem/s 1.3527 Kelem/s]

[LSM_Compaction_Extreme_Load] übersprungen (setze CONTEXTRA_BENCH_NIGHTLY=1 für die Nightly-Gruppe)

##### Lauf 4/5 Einheit=LSM_Concurrent_Commits/commit_tps_writers/32: <REPO>/target/release/deps/lsm_concurrency_bench-4cf497d1f235594a --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^LSM_Concurrent_Commits/commit_tps_writers/32$
Gnuplot not found, using plotters backend
Benchmarking LSM_Concurrent_Commits/commit_tps_writers/32
Benchmarking LSM_Concurrent_Commits/commit_tps_writers/32: Warming up for 500.00 ms
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp

Warning: Unable to complete 10 samples in 10.0s. You may wish to increase target time to 11.3s.
Benchmarking LSM_Concurrent_Commits/commit_tps_writers/32: Collecting 10 samples in estimated 11.275 s (10 iterations)
Benchmarking LSM_Concurrent_Commits/commit_tps_writers/32: Analyzing
LSM_Concurrent_Commits/commit_tps_writers/32
                        time:   [12.053 ms 12.879 ms 13.667 ms]
                        thrpt:  [2.3414 Kelem/s 2.4846 Kelem/s 2.6549 Kelem/s]

[LSM_Compaction_Extreme_Load] übersprungen (setze CONTEXTRA_BENCH_NIGHTLY=1 für die Nightly-Gruppe)

##### Lauf 4/5 Einheit=lsm_open_close: <REPO>/target/release/deps/lsm_concurrency_bench-4cf497d1f235594a --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^lsm_open_close$
Gnuplot not found, using plotters backend
Benchmarking lsm_open_close
Benchmarking lsm_open_close: Warming up for 500.00 ms
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp

Warning: Unable to complete 25 samples in 1.5s. You may wish to increase target time to 30.6s, or reduce sample count to 10.
Benchmarking lsm_open_close: Collecting 25 samples in estimated 30.592 s (25 iterations)
Benchmarking lsm_open_close: Analyzing
lsm_open_close          time:   [16.562 ms 18.535 ms 20.966 ms]
Found 3 outliers among 25 measurements (12.00%)
  1 (4.00%) high mild
  2 (8.00%) high severe

[LSM_Compaction_Extreme_Load] übersprungen (setze CONTEXTRA_BENCH_NIGHTLY=1 für die Nightly-Gruppe)

##### Lauf 5/5 Einheit=LSM_Concurrent_Commits/commit_tps_writers/1: <REPO>/target/release/deps/lsm_concurrency_bench-4cf497d1f235594a --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^LSM_Concurrent_Commits/commit_tps_writers/1$
Gnuplot not found, using plotters backend
Benchmarking LSM_Concurrent_Commits/commit_tps_writers/1
Benchmarking LSM_Concurrent_Commits/commit_tps_writers/1: Warming up for 500.00 ms
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp

Warning: Unable to complete 10 samples in 10.0s. You may wish to increase target time to 15.6s.
Benchmarking LSM_Concurrent_Commits/commit_tps_writers/1: Collecting 10 samples in estimated 15.565 s (10 iterations)
Benchmarking LSM_Concurrent_Commits/commit_tps_writers/1: Analyzing
LSM_Concurrent_Commits/commit_tps_writers/1
                        time:   [9.4095 ms 10.116 ms 11.042 ms]
                        thrpt:  [90.567  elem/s 98.855  elem/s 106.28  elem/s]
Found 1 outliers among 10 measurements (10.00%)
  1 (10.00%) high mild

[LSM_Compaction_Extreme_Load] übersprungen (setze CONTEXTRA_BENCH_NIGHTLY=1 für die Nightly-Gruppe)

##### Lauf 5/5 Einheit=LSM_Concurrent_Commits/commit_tps_writers/4: <REPO>/target/release/deps/lsm_concurrency_bench-4cf497d1f235594a --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^LSM_Concurrent_Commits/commit_tps_writers/4$
Gnuplot not found, using plotters backend
Benchmarking LSM_Concurrent_Commits/commit_tps_writers/4
Benchmarking LSM_Concurrent_Commits/commit_tps_writers/4: Warming up for 500.00 ms
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp

Warning: Unable to complete 10 samples in 10.0s. You may wish to increase target time to 11.6s.
Benchmarking LSM_Concurrent_Commits/commit_tps_writers/4: Collecting 10 samples in estimated 11.617 s (10 iterations)
Benchmarking LSM_Concurrent_Commits/commit_tps_writers/4: Analyzing
LSM_Concurrent_Commits/commit_tps_writers/4
                        time:   [10.156 ms 10.848 ms 11.516 ms]
                        thrpt:  [347.33  elem/s 368.73  elem/s 393.87  elem/s]
Found 3 outliers among 10 measurements (30.00%)
  1 (10.00%) low severe
  1 (10.00%) low mild
  1 (10.00%) high severe

[LSM_Compaction_Extreme_Load] übersprungen (setze CONTEXTRA_BENCH_NIGHTLY=1 für die Nightly-Gruppe)

##### Lauf 5/5 Einheit=LSM_Concurrent_Commits/commit_tps_writers/16: <REPO>/target/release/deps/lsm_concurrency_bench-4cf497d1f235594a --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^LSM_Concurrent_Commits/commit_tps_writers/16$
Gnuplot not found, using plotters backend
Benchmarking LSM_Concurrent_Commits/commit_tps_writers/16
Benchmarking LSM_Concurrent_Commits/commit_tps_writers/16: Warming up for 500.00 ms
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp

Warning: Unable to complete 10 samples in 10.0s. You may wish to increase target time to 10.2s.
Benchmarking LSM_Concurrent_Commits/commit_tps_writers/16: Collecting 10 samples in estimated 10.197 s (10 iterations)
Benchmarking LSM_Concurrent_Commits/commit_tps_writers/16: Analyzing
LSM_Concurrent_Commits/commit_tps_writers/16
                        time:   [10.702 ms 11.020 ms 11.443 ms]
                        thrpt:  [1.3983 Kelem/s 1.4518 Kelem/s 1.4951 Kelem/s]
Found 2 outliers among 10 measurements (20.00%)
  2 (20.00%) high severe

[LSM_Compaction_Extreme_Load] übersprungen (setze CONTEXTRA_BENCH_NIGHTLY=1 für die Nightly-Gruppe)

##### Lauf 5/5 Einheit=LSM_Concurrent_Commits/commit_tps_writers/32: <REPO>/target/release/deps/lsm_concurrency_bench-4cf497d1f235594a --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^LSM_Concurrent_Commits/commit_tps_writers/32$
Gnuplot not found, using plotters backend
Benchmarking LSM_Concurrent_Commits/commit_tps_writers/32
Benchmarking LSM_Concurrent_Commits/commit_tps_writers/32: Warming up for 500.00 ms
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp

Warning: Unable to complete 10 samples in 10.0s. You may wish to increase target time to 10.6s.
Benchmarking LSM_Concurrent_Commits/commit_tps_writers/32: Collecting 10 samples in estimated 10.632 s (10 iterations)
Benchmarking LSM_Concurrent_Commits/commit_tps_writers/32: Analyzing
LSM_Concurrent_Commits/commit_tps_writers/32
                        time:   [11.184 ms 12.093 ms 13.479 ms]
                        thrpt:  [2.3740 Kelem/s 2.6461 Kelem/s 2.8613 Kelem/s]
Found 1 outliers among 10 measurements (10.00%)
  1 (10.00%) high severe

[LSM_Compaction_Extreme_Load] übersprungen (setze CONTEXTRA_BENCH_NIGHTLY=1 für die Nightly-Gruppe)

##### Lauf 5/5 Einheit=lsm_open_close: <REPO>/target/release/deps/lsm_concurrency_bench-4cf497d1f235594a --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^lsm_open_close$
Gnuplot not found, using plotters backend
Benchmarking lsm_open_close
Benchmarking lsm_open_close: Warming up for 500.00 ms
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp

Warning: Unable to complete 25 samples in 1.5s. You may wish to increase target time to 32.4s, or reduce sample count to 10.
Benchmarking lsm_open_close: Collecting 25 samples in estimated 32.356 s (25 iterations)
Benchmarking lsm_open_close: Analyzing
lsm_open_close          time:   [16.596 ms 17.925 ms 19.384 ms]
Found 3 outliers among 25 measurements (12.00%)
  3 (12.00%) high mild

[LSM_Compaction_Extreme_Load] übersprungen (setze CONTEXTRA_BENCH_NIGHTLY=1 für die Nightly-Gruppe)
```

## `bench__store__memtable_bench` - FAIL

2 Benchmarks x 3 Lauf/Laeufe (2 Einheiten, benchmark) | INVALID: Swap-I/O waehrend Messung (159 Seiten, erlaubt 0)

```

##### Lauf 1/3 Einheit=MemTable Concurrent Puts/old_first_byte_sharding: <REPO>/target/release/deps/memtable_bench-717485f7f9dd54c4 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^MemTable\ Concurrent\ Puts/old_first_byte_sharding$
Gnuplot not found, using plotters backend
Benchmarking MemTable Concurrent Puts/old_first_byte_sharding
Benchmarking MemTable Concurrent Puts/old_first_byte_sharding: Warming up for 500.00 ms
Benchmarking MemTable Concurrent Puts/old_first_byte_sharding: Collecting 25 samples in estimated 1.6780 s (100 iterations)
Benchmarking MemTable Concurrent Puts/old_first_byte_sharding: Analyzing
MemTable Concurrent Puts/old_first_byte_sharding
                        time:   [16.483 ms 16.686 ms 16.921 ms]
Found 4 outliers among 25 measurements (16.00%)
  2 (8.00%) high mild
  2 (8.00%) high severe


##### Lauf 1/3 Einheit=MemTable Concurrent Puts/new_full_key_xxh3_sharding: <REPO>/target/release/deps/memtable_bench-717485f7f9dd54c4 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^MemTable\ Concurrent\ Puts/new_full_key_xxh3_sharding$
Gnuplot not found, using plotters backend
Benchmarking MemTable Concurrent Puts/new_full_key_xxh3_sharding
Benchmarking MemTable Concurrent Puts/new_full_key_xxh3_sharding: Warming up for 500.00 ms
Benchmarking MemTable Concurrent Puts/new_full_key_xxh3_sharding: Collecting 25 samples in estimated 1.5173 s (650 iterations)
Benchmarking MemTable Concurrent Puts/new_full_key_xxh3_sharding: Analyzing
MemTable Concurrent Puts/new_full_key_xxh3_sharding
                        time:   [2.2880 ms 2.3088 ms 2.3346 ms]
Found 1 outliers among 25 measurements (4.00%)
  1 (4.00%) high mild


##### Lauf 2/3 Einheit=MemTable Concurrent Puts/old_first_byte_sharding: <REPO>/target/release/deps/memtable_bench-717485f7f9dd54c4 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^MemTable\ Concurrent\ Puts/old_first_byte_sharding$
Gnuplot not found, using plotters backend
Benchmarking MemTable Concurrent Puts/old_first_byte_sharding
Benchmarking MemTable Concurrent Puts/old_first_byte_sharding: Warming up for 500.00 ms
Benchmarking MemTable Concurrent Puts/old_first_byte_sharding: Collecting 25 samples in estimated 1.6547 s (100 iterations)
Benchmarking MemTable Concurrent Puts/old_first_byte_sharding: Analyzing
MemTable Concurrent Puts/old_first_byte_sharding
                        time:   [16.303 ms 16.450 ms 16.640 ms]
Found 3 outliers among 25 measurements (12.00%)
  1 (4.00%) high mild
  2 (8.00%) high severe


##### Lauf 2/3 Einheit=MemTable Concurrent Puts/new_full_key_xxh3_sharding: <REPO>/target/release/deps/memtable_bench-717485f7f9dd54c4 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^MemTable\ Concurrent\ Puts/new_full_key_xxh3_sharding$
Gnuplot not found, using plotters backend
Benchmarking MemTable Concurrent Puts/new_full_key_xxh3_sharding
Benchmarking MemTable Concurrent Puts/new_full_key_xxh3_sharding: Warming up for 500.00 ms
Benchmarking MemTable Concurrent Puts/new_full_key_xxh3_sharding: Collecting 25 samples in estimated 1.5072 s (650 iterations)
Benchmarking MemTable Concurrent Puts/new_full_key_xxh3_sharding: Analyzing
MemTable Concurrent Puts/new_full_key_xxh3_sharding
                        time:   [2.3068 ms 2.3234 ms 2.3457 ms]
Found 1 outliers among 25 measurements (4.00%)
  1 (4.00%) high severe


##### Lauf 3/3 Einheit=MemTable Concurrent Puts/old_first_byte_sharding: <REPO>/target/release/deps/memtable_bench-717485f7f9dd54c4 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^MemTable\ Concurrent\ Puts/old_first_byte_sharding$
Gnuplot not found, using plotters backend
Benchmarking MemTable Concurrent Puts/old_first_byte_sharding
Benchmarking MemTable Concurrent Puts/old_first_byte_sharding: Warming up for 500.00 ms
Benchmarking MemTable Concurrent Puts/old_first_byte_sharding: Collecting 25 samples in estimated 1.6979 s (100 iterations)
Benchmarking MemTable Concurrent Puts/old_first_byte_sharding: Analyzing
MemTable Concurrent Puts/old_first_byte_sharding
                        time:   [16.407 ms 16.545 ms 16.717 ms]
Found 3 outliers among 25 measurements (12.00%)
  1 (4.00%) high mild
  2 (8.00%) high severe


##### Lauf 3/3 Einheit=MemTable Concurrent Puts/new_full_key_xxh3_sharding: <REPO>/target/release/deps/memtable_bench-717485f7f9dd54c4 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^MemTable\ Concurrent\ Puts/new_full_key_xxh3_sharding$
Gnuplot not found, using plotters backend
Benchmarking MemTable Concurrent Puts/new_full_key_xxh3_sharding
Benchmarking MemTable Concurrent Puts/new_full_key_xxh3_sharding: Warming up for 500.00 ms
Benchmarking MemTable Concurrent Puts/new_full_key_xxh3_sharding: Collecting 25 samples in estimated 2.2393 s (975 iterations)
Benchmarking MemTable Concurrent Puts/new_full_key_xxh3_sharding: Analyzing
MemTable Concurrent Puts/new_full_key_xxh3_sharding
                        time:   [2.2760 ms 2.2906 ms 2.3095 ms]
Found 2 outliers among 25 measurements (8.00%)
  1 (4.00%) high mild
  1 (4.00%) high severe

```

## `bench__store__redb_comparative_bench` - FAIL

9 Benchmarks x 3 Lauf/Laeufe (9 Einheiten, benchmark) | INVALID: Swap-I/O waehrend Messung (20 Seiten, erlaubt 0)

```
##### Lauf 2/3 Einheit=mixed_workload/redb_mixed_workload: <REPO>/target/release/deps/redb_comparative_bench-700835f1c737a774 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^mixed_workload/redb_mixed_workload$
Gnuplot not found, using plotters backend
[redb_comparative] Messverzeichnis=<REPO>/evidence/bench-live-bench/tmp durability_mode=Synced verschluesselt=false (WAL-HMAC-Kette aktiv bei Full/WalNoHmac; redb ohne Verschluesselung und ohne HMAC)

--- PHYSICAL DISK AMPLIFICATION (10000 items, 128B values) ---
  contextra-store physical dir size: 2049652 bytes (1.95 MB)
  redb physical dir size:           4747264 bytes (4.53 MB)
------------------------------------------------------------

Benchmarking mixed_workload/redb_mixed_workload
Benchmarking mixed_workload/redb_mixed_workload: Warming up for 500.00 ms

Warning: Unable to complete 25 samples in 1.5s. You may wish to increase target time to 8.6s, or reduce sample count to 10.
Benchmarking mixed_workload/redb_mixed_workload: Collecting 25 samples in estimated 8.6156 s (25 iterations)
Benchmarking mixed_workload/redb_mixed_workload: Analyzing
mixed_workload/redb_mixed_workload
                        time:   [41.154 ms 43.078 ms 45.263 ms]
Found 2 outliers among 25 measurements (8.00%)
  2 (8.00%) high mild


##### Lauf 3/3 Einheit=sequential_write/contextra_store_sequential_write: <REPO>/target/release/deps/redb_comparative_bench-700835f1c737a774 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^sequential_write/contextra_store_sequential_write$
Gnuplot not found, using plotters backend
Benchmarking sequential_write/contextra_store_sequential_write
Benchmarking sequential_write/contextra_store_sequential_write: Warming up for 500.00 ms
[redb_comparative] Messverzeichnis=<REPO>/evidence/bench-live-bench/tmp durability_mode=Synced verschluesselt=false (WAL-HMAC-Kette aktiv bei Full/WalNoHmac; redb ohne Verschluesselung und ohne HMAC)

Warning: Unable to complete 25 samples in 1.5s. You may wish to increase target time to 40.8s, or reduce sample count to 10.
Benchmarking sequential_write/contextra_store_sequential_write: Collecting 25 samples in estimated 40.774 s (25 iterations)
Benchmarking sequential_write/contextra_store_sequential_write: Analyzing
sequential_write/contextra_store_sequential_write
                        time:   [467.34 ms 568.17 ms 717.65 ms]
Found 3 outliers among 25 measurements (12.00%)
  2 (8.00%) high mild
  1 (4.00%) high severe


--- PHYSICAL DISK AMPLIFICATION (10000 items, 128B values) ---
  contextra-store physical dir size: 2978062 bytes (2.84 MB)
  redb physical dir size:           4747264 bytes (4.53 MB)
------------------------------------------------------------


##### Lauf 3/3 Einheit=sequential_write/redb_sequential_write: <REPO>/target/release/deps/redb_comparative_bench-700835f1c737a774 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^sequential_write/redb_sequential_write$
Gnuplot not found, using plotters backend
Benchmarking sequential_write/redb_sequential_write
Benchmarking sequential_write/redb_sequential_write: Warming up for 500.00 ms
[redb_comparative] Messverzeichnis=<REPO>/evidence/bench-live-bench/tmp durability_mode=Synced verschluesselt=false (WAL-HMAC-Kette aktiv bei Full/WalNoHmac; redb ohne Verschluesselung und ohne HMAC)

Warning: Unable to complete 25 samples in 1.5s. You may wish to increase target time to 44.2s, or reduce sample count to 10.
Benchmarking sequential_write/redb_sequential_write: Collecting 25 samples in estimated 44.153 s (25 iterations)
Benchmarking sequential_write/redb_sequential_write: Analyzing
sequential_write/redb_sequential_write
                        time:   [615.63 ms 708.89 ms 840.69 ms]
Found 2 outliers among 25 measurements (8.00%)
  2 (8.00%) high severe


--- PHYSICAL DISK AMPLIFICATION (10000 items, 128B values) ---
  contextra-store physical dir size: 2049652 bytes (1.95 MB)
  redb physical dir size:           4747264 bytes (4.53 MB)
------------------------------------------------------------


##### Lauf 3/3 Einheit=random_read/contextra_store_random_read: <REPO>/target/release/deps/redb_comparative_bench-700835f1c737a774 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^random_read/contextra_store_random_read$
Gnuplot not found, using plotters backend
[redb_comparative] Messverzeichnis=<REPO>/evidence/bench-live-bench/tmp durability_mode=Synced verschluesselt=false (WAL-HMAC-Kette aktiv bei Full/WalNoHmac; redb ohne Verschluesselung und ohne HMAC)

--- PHYSICAL DISK AMPLIFICATION (10000 items, 128B values) ---
  contextra-store physical dir size: 2049610 bytes (1.95 MB)
  redb physical dir size:           4747264 bytes (4.53 MB)
------------------------------------------------------------

Benchmarking random_read/contextra_store_random_read
Benchmarking random_read/contextra_store_random_read: Warming up for 500.00 ms
Benchmarking random_read/contextra_store_random_read: Collecting 25 samples in estimated 1.5002 s (1.2M iterations)
Benchmarking random_read/contextra_store_random_read: Analyzing
random_read/contextra_store_random_read
                        time:   [1.2658 µs 1.2690 µs 1.2733 µs]


##### Lauf 3/3 Einheit=random_read/redb_random_read: <REPO>/target/release/deps/redb_comparative_bench-700835f1c737a774 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^random_read/redb_random_read$
Gnuplot not found, using plotters backend
[redb_comparative] Messverzeichnis=<REPO>/evidence/bench-live-bench/tmp durability_mode=Synced verschluesselt=false (WAL-HMAC-Kette aktiv bei Full/WalNoHmac; redb ohne Verschluesselung und ohne HMAC)

--- PHYSICAL DISK AMPLIFICATION (10000 items, 128B values) ---
  contextra-store physical dir size: 2049610 bytes (1.95 MB)
  redb physical dir size:           4747264 bytes (4.53 MB)
------------------------------------------------------------

Benchmarking random_read/redb_random_read
Benchmarking random_read/redb_random_read: Warming up for 500.00 ms
Benchmarking random_read/redb_random_read: Collecting 25 samples in estimated 1.5000 s (878k iterations)
Benchmarking random_read/redb_random_read: Analyzing
random_read/redb_random_read
                        time:   [1.7092 µs 1.7163 µs 1.7229 µs]


##### Lauf 3/3 Einheit=range_scan/contextra_store_range_scan: <REPO>/target/release/deps/redb_comparative_bench-700835f1c737a774 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^range_scan/contextra_store_range_scan$
Gnuplot not found, using plotters backend
[redb_comparative] Messverzeichnis=<REPO>/evidence/bench-live-bench/tmp durability_mode=Synced verschluesselt=false (WAL-HMAC-Kette aktiv bei Full/WalNoHmac; redb ohne Verschluesselung und ohne HMAC)

--- PHYSICAL DISK AMPLIFICATION (10000 items, 128B values) ---
  contextra-store physical dir size: 2049652 bytes (1.95 MB)
  redb physical dir size:           4747264 bytes (4.53 MB)
------------------------------------------------------------

Benchmarking range_scan/contextra_store_range_scan
Benchmarking range_scan/contextra_store_range_scan: Warming up for 500.00 ms
Benchmarking range_scan/contextra_store_range_scan: Collecting 25 samples in estimated 1.5272 s (12k iterations)
Benchmarking range_scan/contextra_store_range_scan: Analyzing
range_scan/contextra_store_range_scan
                        time:   [123.31 µs 123.43 µs 123.56 µs]
Found 2 outliers among 25 measurements (8.00%)
  1 (4.00%) high mild
  1 (4.00%) high severe


##### Lauf 3/3 Einheit=range_scan/redb_range_scan: <REPO>/target/release/deps/redb_comparative_bench-700835f1c737a774 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^range_scan/redb_range_scan$
Gnuplot not found, using plotters backend
[redb_comparative] Messverzeichnis=<REPO>/evidence/bench-live-bench/tmp durability_mode=Synced verschluesselt=false (WAL-HMAC-Kette aktiv bei Full/WalNoHmac; redb ohne Verschluesselung und ohne HMAC)

--- PHYSICAL DISK AMPLIFICATION (10000 items, 128B values) ---
  contextra-store physical dir size: 2049652 bytes (1.95 MB)
  redb physical dir size:           4747264 bytes (4.53 MB)
------------------------------------------------------------

Benchmarking range_scan/redb_range_scan
Benchmarking range_scan/redb_range_scan: Warming up for 500.00 ms
Benchmarking range_scan/redb_range_scan: Collecting 25 samples in estimated 1.5180 s (19k iterations)
Benchmarking range_scan/redb_range_scan: Analyzing
range_scan/redb_range_scan
                        time:   [79.781 µs 80.011 µs 80.224 µs]
Found 6 outliers among 25 measurements (24.00%)
  5 (20.00%) low mild
  1 (4.00%) high severe


##### Lauf 3/3 Einheit=range_scan/redb_range_scan_copied: <REPO>/target/release/deps/redb_comparative_bench-700835f1c737a774 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^range_scan/redb_range_scan_copied$
Gnuplot not found, using plotters backend
[redb_comparative] Messverzeichnis=<REPO>/evidence/bench-live-bench/tmp durability_mode=Synced verschluesselt=false (WAL-HMAC-Kette aktiv bei Full/WalNoHmac; redb ohne Verschluesselung und ohne HMAC)

--- PHYSICAL DISK AMPLIFICATION (10000 items, 128B values) ---
  contextra-store physical dir size: 2049652 bytes (1.95 MB)
  redb physical dir size:           4747264 bytes (4.53 MB)
------------------------------------------------------------

Benchmarking range_scan/redb_range_scan_copied
Benchmarking range_scan/redb_range_scan_copied: Warming up for 500.00 ms
Benchmarking range_scan/redb_range_scan_copied: Collecting 25 samples in estimated 1.5515 s (9425 iterations)
Benchmarking range_scan/redb_range_scan_copied: Analyzing
range_scan/redb_range_scan_copied
                        time:   [161.19 µs 161.35 µs 161.56 µs]
Found 1 outliers among 25 measurements (4.00%)
  1 (4.00%) high mild


##### Lauf 3/3 Einheit=mixed_workload/contextra_store_mixed_workload: <REPO>/target/release/deps/redb_comparative_bench-700835f1c737a774 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^mixed_workload/contextra_store_mixed_workload$
Gnuplot not found, using plotters backend
[redb_comparative] Messverzeichnis=<REPO>/evidence/bench-live-bench/tmp durability_mode=Synced verschluesselt=false (WAL-HMAC-Kette aktiv bei Full/WalNoHmac; redb ohne Verschluesselung und ohne HMAC)

--- PHYSICAL DISK AMPLIFICATION (10000 items, 128B values) ---
  contextra-store physical dir size: 2049618 bytes (1.95 MB)
  redb physical dir size:           4747264 bytes (4.53 MB)
------------------------------------------------------------

Benchmarking mixed_workload/contextra_store_mixed_workload
Benchmarking mixed_workload/contextra_store_mixed_workload: Warming up for 500.00 ms

Warning: Unable to complete 25 samples in 1.5s. You may wish to increase target time to 8.1s, or reduce sample count to 10.
Benchmarking mixed_workload/contextra_store_mixed_workload: Collecting 25 samples in estimated 8.0735 s (25 iterations)
Benchmarking mixed_workload/contextra_store_mixed_workload: Analyzing
mixed_workload/contextra_store_mixed_workload
                        time:   [36.348 ms 48.551 ms 69.862 ms]
Found 5 outliers among 25 measurements (20.00%)
  1 (4.00%) high mild
  4 (16.00%) high severe


##### Lauf 3/3 Einheit=mixed_workload/redb_mixed_workload: <REPO>/target/release/deps/redb_comparative_bench-700835f1c737a774 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^mixed_workload/redb_mixed_workload$
Gnuplot not found, using plotters backend
[redb_comparative] Messverzeichnis=<REPO>/evidence/bench-live-bench/tmp durability_mode=Synced verschluesselt=false (WAL-HMAC-Kette aktiv bei Full/WalNoHmac; redb ohne Verschluesselung und ohne HMAC)

--- PHYSICAL DISK AMPLIFICATION (10000 items, 128B values) ---
  contextra-store physical dir size: 2049652 bytes (1.95 MB)
  redb physical dir size:           4747264 bytes (4.53 MB)
------------------------------------------------------------

Benchmarking mixed_workload/redb_mixed_workload
Benchmarking mixed_workload/redb_mixed_workload: Warming up for 500.00 ms

Warning: Unable to complete 25 samples in 1.5s. You may wish to increase target time to 8.8s, or reduce sample count to 10.
Benchmarking mixed_workload/redb_mixed_workload: Collecting 25 samples in estimated 8.7900 s (25 iterations)
Benchmarking mixed_workload/redb_mixed_workload: Analyzing
mixed_workload/redb_mixed_workload
                        time:   [44.112 ms 48.099 ms 54.009 ms]
Found 3 outliers among 25 measurements (12.00%)
  1 (4.00%) high mild
  2 (8.00%) high severe

```

## `bench__store__sstable_bench` - FAIL

8 Benchmarks x 3 Lauf/Laeufe (8 Einheiten, benchmark) | INVALID: Swap-I/O waehrend Messung (7 Seiten, erlaubt 0)

```
  1 (4.00%) high mild
  2 (8.00%) high severe


##### Lauf 2/3 Einheit=sstable_build/streaming_build/5000: <REPO>/target/release/deps/sstable_bench-78ec91af75bf3986 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^sstable_build/streaming_build/5000$
Gnuplot not found, using plotters backend
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp
Benchmarking sstable_build/streaming_build/5000
Benchmarking sstable_build/streaming_build/5000: Warming up for 500.00 ms
Benchmarking sstable_build/streaming_build/5000: Collecting 25 samples in estimated 1.8347 s (100 iterations)
Benchmarking sstable_build/streaming_build/5000: Analyzing
sstable_build/streaming_build/5000
                        time:   [24.201 ms 28.659 ms 33.761 ms]
                        thrpt:  [14.124 MiB/s 16.639 MiB/s 19.704 MiB/s]
Found 1 outliers among 25 measurements (4.00%)
  1 (4.00%) high mild


##### Lauf 2/3 Einheit=bloom_probe/hit: <REPO>/target/release/deps/sstable_bench-78ec91af75bf3986 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^bloom_probe/hit$
Gnuplot not found, using plotters backend
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp
Benchmarking bloom_probe/hit
Benchmarking bloom_probe/hit: Warming up for 500.00 ms
Benchmarking bloom_probe/hit: Collecting 25 samples in estimated 1.5000 s (13M iterations)
Benchmarking bloom_probe/hit: Analyzing
bloom_probe/hit         time:   [116.89 ns 117.00 ns 117.12 ns]
Found 1 outliers among 25 measurements (4.00%)
  1 (4.00%) high mild


##### Lauf 2/3 Einheit=bloom_probe/miss: <REPO>/target/release/deps/sstable_bench-78ec91af75bf3986 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^bloom_probe/miss$
Gnuplot not found, using plotters backend
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp
Benchmarking bloom_probe/miss
Benchmarking bloom_probe/miss: Warming up for 500.00 ms
Benchmarking bloom_probe/miss: Collecting 25 samples in estimated 1.5000 s (82M iterations)
Benchmarking bloom_probe/miss: Analyzing
bloom_probe/miss        time:   [18.154 ns 18.169 ns 18.189 ns]
Found 3 outliers among 25 measurements (12.00%)
  1 (4.00%) low severe
  1 (4.00%) high mild
  1 (4.00%) high severe


##### Lauf 2/3 Einheit=sstable_lookups/point_lookup_with_cache: <REPO>/target/release/deps/sstable_bench-78ec91af75bf3986 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^sstable_lookups/point_lookup_with_cache$
Gnuplot not found, using plotters backend
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp
Benchmarking sstable_lookups/point_lookup_with_cache
Benchmarking sstable_lookups/point_lookup_with_cache: Warming up for 500.00 ms
Benchmarking sstable_lookups/point_lookup_with_cache: Collecting 25 samples in estimated 1.5003 s (1.7M iterations)
Benchmarking sstable_lookups/point_lookup_with_cache: Analyzing
sstable_lookups/point_lookup_with_cache
                        time:   [868.22 ns 870.47 ns 872.83 ns]


##### Lauf 2/3 Einheit=sstable_lookups/point_lookup_without_cache: <REPO>/target/release/deps/sstable_bench-78ec91af75bf3986 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^sstable_lookups/point_lookup_without_cache$
Gnuplot not found, using plotters backend
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp
Benchmarking sstable_lookups/point_lookup_without_cache
Benchmarking sstable_lookups/point_lookup_without_cache: Warming up for 500.00 ms
Benchmarking sstable_lookups/point_lookup_without_cache: Collecting 25 samples in estimated 1.5010 s (418k iterations)
Benchmarking sstable_lookups/point_lookup_without_cache: Analyzing
sstable_lookups/point_lookup_without_cache
                        time:   [3.5778 µs 3.5821 µs 3.5876 µs]


##### Lauf 2/3 Einheit=sstable_scan/sequential_scan/5000: <REPO>/target/release/deps/sstable_bench-78ec91af75bf3986 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^sstable_scan/sequential_scan/5000$
Gnuplot not found, using plotters backend
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp
Benchmarking sstable_scan/sequential_scan/5000
Benchmarking sstable_scan/sequential_scan/5000: Warming up for 500.00 ms
Benchmarking sstable_scan/sequential_scan/5000: Collecting 25 samples in estimated 1.5295 s (3575 iterations)
Benchmarking sstable_scan/sequential_scan/5000: Analyzing
sstable_scan/sequential_scan/5000
                        time:   [427.53 µs 428.31 µs 429.28 µs]
                        thrpt:  [1.0847 GiB/s 1.0872 GiB/s 1.0892 GiB/s]
Found 3 outliers among 25 measurements (12.00%)
  2 (8.00%) high mild
  1 (4.00%) high severe


##### Lauf 2/3 Einheit=lsm_point/multi_get_at_k10: <REPO>/target/release/deps/sstable_bench-78ec91af75bf3986 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^lsm_point/multi_get_at_k10$
Gnuplot not found, using plotters backend
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp
Benchmarking lsm_point/multi_get_at_k10
Benchmarking lsm_point/multi_get_at_k10: Warming up for 500.00 ms
Benchmarking lsm_point/multi_get_at_k10: Collecting 25 samples in estimated 1.5028 s (159k iterations)
Benchmarking lsm_point/multi_get_at_k10: Analyzing
lsm_point/multi_get_at_k10
                        time:   [9.3993 µs 9.4094 µs 9.4219 µs]


##### Lauf 2/3 Einheit=lsm_point/get_x10: <REPO>/target/release/deps/sstable_bench-78ec91af75bf3986 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^lsm_point/get_x10$
Gnuplot not found, using plotters backend
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp
Benchmarking lsm_point/get_x10
Benchmarking lsm_point/get_x10: Warming up for 500.00 ms
Benchmarking lsm_point/get_x10: Collecting 25 samples in estimated 1.5033 s (129k iterations)
Benchmarking lsm_point/get_x10: Analyzing
lsm_point/get_x10       time:   [11.647 µs 11.663 µs 11.680 µs]


##### Lauf 3/3 Einheit=sstable_build/streaming_build/5000: <REPO>/target/release/deps/sstable_bench-78ec91af75bf3986 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^sstable_build/streaming_build/5000$
Gnuplot not found, using plotters backend
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp
Benchmarking sstable_build/streaming_build/5000
Benchmarking sstable_build/streaming_build/5000: Warming up for 500.00 ms
Benchmarking sstable_build/streaming_build/5000: Collecting 25 samples in estimated 1.7157 s (100 iterations)
Benchmarking sstable_build/streaming_build/5000: Analyzing
sstable_build/streaming_build/5000
                        time:   [20.954 ms 24.844 ms 29.277 ms]
                        thrpt:  [16.287 MiB/s 19.193 MiB/s 22.757 MiB/s]


##### Lauf 3/3 Einheit=bloom_probe/hit: <REPO>/target/release/deps/sstable_bench-78ec91af75bf3986 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^bloom_probe/hit$
Gnuplot not found, using plotters backend
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp
Benchmarking bloom_probe/hit
Benchmarking bloom_probe/hit: Warming up for 500.00 ms
Benchmarking bloom_probe/hit: Collecting 25 samples in estimated 1.5000 s (13M iterations)
Benchmarking bloom_probe/hit: Analyzing
bloom_probe/hit         time:   [116.66 ns 116.77 ns 116.90 ns]
Found 1 outliers among 25 measurements (4.00%)
  1 (4.00%) high mild


##### Lauf 3/3 Einheit=bloom_probe/miss: <REPO>/target/release/deps/sstable_bench-78ec91af75bf3986 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^bloom_probe/miss$
Gnuplot not found, using plotters backend
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp
Benchmarking bloom_probe/miss
Benchmarking bloom_probe/miss: Warming up for 500.00 ms
Benchmarking bloom_probe/miss: Collecting 25 samples in estimated 1.5000 s (82M iterations)
Benchmarking bloom_probe/miss: Analyzing
bloom_probe/miss        time:   [18.205 ns 18.229 ns 18.261 ns]
Found 3 outliers among 25 measurements (12.00%)
  1 (4.00%) high mild
  2 (8.00%) high severe


##### Lauf 3/3 Einheit=sstable_lookups/point_lookup_with_cache: <REPO>/target/release/deps/sstable_bench-78ec91af75bf3986 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^sstable_lookups/point_lookup_with_cache$
Gnuplot not found, using plotters backend
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp
Benchmarking sstable_lookups/point_lookup_with_cache
Benchmarking sstable_lookups/point_lookup_with_cache: Warming up for 500.00 ms
Benchmarking sstable_lookups/point_lookup_with_cache: Collecting 25 samples in estimated 1.5002 s (1.7M iterations)
Benchmarking sstable_lookups/point_lookup_with_cache: Analyzing
sstable_lookups/point_lookup_with_cache
                        time:   [871.86 ns 873.42 ns 875.31 ns]
Found 1 outliers among 25 measurements (4.00%)
  1 (4.00%) high mild


##### Lauf 3/3 Einheit=sstable_lookups/point_lookup_without_cache: <REPO>/target/release/deps/sstable_bench-78ec91af75bf3986 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^sstable_lookups/point_lookup_without_cache$
Gnuplot not found, using plotters backend
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp
Benchmarking sstable_lookups/point_lookup_without_cache
Benchmarking sstable_lookups/point_lookup_without_cache: Warming up for 500.00 ms
Benchmarking sstable_lookups/point_lookup_without_cache: Collecting 25 samples in estimated 1.5001 s (417k iterations)
Benchmarking sstable_lookups/point_lookup_without_cache: Analyzing
sstable_lookups/point_lookup_without_cache
                        time:   [3.5863 µs 3.5910 µs 3.5975 µs]


##### Lauf 3/3 Einheit=sstable_scan/sequential_scan/5000: <REPO>/target/release/deps/sstable_bench-78ec91af75bf3986 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^sstable_scan/sequential_scan/5000$
Gnuplot not found, using plotters backend
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp
Benchmarking sstable_scan/sequential_scan/5000
Benchmarking sstable_scan/sequential_scan/5000: Warming up for 500.00 ms
Benchmarking sstable_scan/sequential_scan/5000: Collecting 25 samples in estimated 1.5356 s (3575 iterations)
Benchmarking sstable_scan/sequential_scan/5000: Analyzing
sstable_scan/sequential_scan/5000
                        time:   [428.75 µs 429.33 µs 430.13 µs]
                        thrpt:  [1.0826 GiB/s 1.0846 GiB/s 1.0861 GiB/s]
Found 3 outliers among 25 measurements (12.00%)
  2 (8.00%) high mild
  1 (4.00%) high severe


##### Lauf 3/3 Einheit=lsm_point/multi_get_at_k10: <REPO>/target/release/deps/sstable_bench-78ec91af75bf3986 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^lsm_point/multi_get_at_k10$
Gnuplot not found, using plotters backend
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp
Benchmarking lsm_point/multi_get_at_k10
Benchmarking lsm_point/multi_get_at_k10: Warming up for 500.00 ms
Benchmarking lsm_point/multi_get_at_k10: Collecting 25 samples in estimated 1.5029 s (157k iterations)
Benchmarking lsm_point/multi_get_at_k10: Analyzing
lsm_point/multi_get_at_k10
                        time:   [9.5674 µs 9.5749 µs 9.5830 µs]


##### Lauf 3/3 Einheit=lsm_point/get_x10: <REPO>/target/release/deps/sstable_bench-78ec91af75bf3986 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^lsm_point/get_x10$
Gnuplot not found, using plotters backend
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp
Benchmarking lsm_point/get_x10
Benchmarking lsm_point/get_x10: Warming up for 500.00 ms
Benchmarking lsm_point/get_x10: Collecting 25 samples in estimated 1.5000 s (128k iterations)
Benchmarking lsm_point/get_x10: Analyzing
lsm_point/get_x10       time:   [11.737 µs 11.751 µs 11.764 µs]
Found 1 outliers among 25 measurements (4.00%)
  1 (4.00%) high mild

```

## `bench__store__txn_bench` - FAIL

7 Benchmarks x 3 Lauf/Laeufe (7 Einheiten, benchmark) | INVALID: Swap-I/O waehrend Messung (4 Seiten, erlaubt 0)

```
Found 1 outliers among 25 measurements (4.00%)
  1 (4.00%) low mild


##### Lauf 1/3 Einheit=snapshot_registry_pin_current/pin_current_and_drop/1000: <REPO>/target/release/deps/txn_bench-a18e59f61f5a7ee2 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^snapshot_registry_pin_current/pin_current_and_drop/1000$
Gnuplot not found, using plotters backend
Benchmarking snapshot_registry_pin_current/pin_current_and_drop/1000
Benchmarking snapshot_registry_pin_current/pin_current_and_drop/1000: Warming up for 500.00 ms
Benchmarking snapshot_registry_pin_current/pin_current_and_drop/1000: Collecting 25 samples in estimated 1.5001 s (5.2M iterations)
Benchmarking snapshot_registry_pin_current/pin_current_and_drop/1000: Analyzing
snapshot_registry_pin_current/pin_current_and_drop/1000
                        time:   [282.88 ns 283.28 ns 283.75 ns]
Found 3 outliers among 25 measurements (12.00%)
  2 (8.00%) high mild
  1 (4.00%) high severe


##### Lauf 1/3 Einheit=snapshot_registry_pin_current/pin_current_and_drop/100000: <REPO>/target/release/deps/txn_bench-a18e59f61f5a7ee2 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^snapshot_registry_pin_current/pin_current_and_drop/100000$
Gnuplot not found, using plotters backend
Benchmarking snapshot_registry_pin_current/pin_current_and_drop/100000
Benchmarking snapshot_registry_pin_current/pin_current_and_drop/100000: Warming up for 500.00 ms
Benchmarking snapshot_registry_pin_current/pin_current_and_drop/100000: Collecting 25 samples in estimated 1.5001 s (4.7M iterations)
Benchmarking snapshot_registry_pin_current/pin_current_and_drop/100000: Analyzing
snapshot_registry_pin_current/pin_current_and_drop/100000
                        time:   [318.89 ns 319.45 ns 320.05 ns]


##### Lauf 1/3 Einheit=tx_buffer_stage_drain_kv: <REPO>/target/release/deps/txn_bench-a18e59f61f5a7ee2 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^tx_buffer_stage_drain_kv$
Gnuplot not found, using plotters backend
Benchmarking tx_buffer_stage_drain_kv
Benchmarking tx_buffer_stage_drain_kv: Warming up for 500.00 ms
Benchmarking tx_buffer_stage_drain_kv: Collecting 25 samples in estimated 1.5000 s (2.7M iterations)
Benchmarking tx_buffer_stage_drain_kv: Analyzing
tx_buffer_stage_drain_kv
                        time:   [545.81 ns 546.40 ns 547.11 ns]


##### Lauf 2/3 Einheit=snapshot_registry_min_active/min_active_seqno/10: <REPO>/target/release/deps/txn_bench-a18e59f61f5a7ee2 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^snapshot_registry_min_active/min_active_seqno/10$
Gnuplot not found, using plotters backend
Benchmarking snapshot_registry_min_active/min_active_seqno/10
Benchmarking snapshot_registry_min_active/min_active_seqno/10: Warming up for 500.00 ms
Benchmarking snapshot_registry_min_active/min_active_seqno/10: Collecting 25 samples in estimated 1.5000 s (993M iterations)
Benchmarking snapshot_registry_min_active/min_active_seqno/10: Analyzing
snapshot_registry_min_active/min_active_seqno/10
                        time:   [1.4813 ns 1.5018 ns 1.5276 ns]
Found 4 outliers among 25 measurements (16.00%)
  2 (8.00%) high mild
  2 (8.00%) high severe


##### Lauf 2/3 Einheit=snapshot_registry_min_active/min_active_seqno/1000: <REPO>/target/release/deps/txn_bench-a18e59f61f5a7ee2 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^snapshot_registry_min_active/min_active_seqno/1000$
Gnuplot not found, using plotters backend
Benchmarking snapshot_registry_min_active/min_active_seqno/1000
Benchmarking snapshot_registry_min_active/min_active_seqno/1000: Warming up for 500.00 ms
Benchmarking snapshot_registry_min_active/min_active_seqno/1000: Collecting 25 samples in estimated 1.5000 s (1.0B iterations)
Benchmarking snapshot_registry_min_active/min_active_seqno/1000: Analyzing
snapshot_registry_min_active/min_active_seqno/1000
                        time:   [1.4828 ns 1.4901 ns 1.4971 ns]
Found 1 outliers among 25 measurements (4.00%)
  1 (4.00%) high mild


##### Lauf 2/3 Einheit=snapshot_registry_min_active/min_active_seqno/100000: <REPO>/target/release/deps/txn_bench-a18e59f61f5a7ee2 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^snapshot_registry_min_active/min_active_seqno/100000$
Gnuplot not found, using plotters backend
Benchmarking snapshot_registry_min_active/min_active_seqno/100000
Benchmarking snapshot_registry_min_active/min_active_seqno/100000: Warming up for 500.00 ms
Benchmarking snapshot_registry_min_active/min_active_seqno/100000: Collecting 25 samples in estimated 1.5000 s (1.0B iterations)
Benchmarking snapshot_registry_min_active/min_active_seqno/100000: Analyzing
snapshot_registry_min_active/min_active_seqno/100000
                        time:   [1.4802 ns 1.4867 ns 1.4951 ns]
Found 4 outliers among 25 measurements (16.00%)
  2 (8.00%) high mild
  2 (8.00%) high severe


##### Lauf 2/3 Einheit=snapshot_registry_pin_current/pin_current_and_drop/10: <REPO>/target/release/deps/txn_bench-a18e59f61f5a7ee2 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^snapshot_registry_pin_current/pin_current_and_drop/10$
Gnuplot not found, using plotters backend
Benchmarking snapshot_registry_pin_current/pin_current_and_drop/10
Benchmarking snapshot_registry_pin_current/pin_current_and_drop/10: Warming up for 500.00 ms
Benchmarking snapshot_registry_pin_current/pin_current_and_drop/10: Collecting 25 samples in estimated 1.5001 s (5.4M iterations)
Benchmarking snapshot_registry_pin_current/pin_current_and_drop/10: Analyzing
snapshot_registry_pin_current/pin_current_and_drop/10
                        time:   [274.18 ns 275.65 ns 277.11 ns]


##### Lauf 2/3 Einheit=snapshot_registry_pin_current/pin_current_and_drop/1000: <REPO>/target/release/deps/txn_bench-a18e59f61f5a7ee2 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^snapshot_registry_pin_current/pin_current_and_drop/1000$
Gnuplot not found, using plotters backend
Benchmarking snapshot_registry_pin_current/pin_current_and_drop/1000
Benchmarking snapshot_registry_pin_current/pin_current_and_drop/1000: Warming up for 500.00 ms
Benchmarking snapshot_registry_pin_current/pin_current_and_drop/1000: Collecting 25 samples in estimated 1.5001 s (5.3M iterations)
Benchmarking snapshot_registry_pin_current/pin_current_and_drop/1000: Analyzing
snapshot_registry_pin_current/pin_current_and_drop/1000
                        time:   [283.26 ns 283.63 ns 284.01 ns]
Found 2 outliers among 25 measurements (8.00%)
  1 (4.00%) high mild
  1 (4.00%) high severe


##### Lauf 2/3 Einheit=snapshot_registry_pin_current/pin_current_and_drop/100000: <REPO>/target/release/deps/txn_bench-a18e59f61f5a7ee2 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^snapshot_registry_pin_current/pin_current_and_drop/100000$
Gnuplot not found, using plotters backend
Benchmarking snapshot_registry_pin_current/pin_current_and_drop/100000
Benchmarking snapshot_registry_pin_current/pin_current_and_drop/100000: Warming up for 500.00 ms
Benchmarking snapshot_registry_pin_current/pin_current_and_drop/100000: Collecting 25 samples in estimated 1.5001 s (4.7M iterations)
Benchmarking snapshot_registry_pin_current/pin_current_and_drop/100000: Analyzing
snapshot_registry_pin_current/pin_current_and_drop/100000
                        time:   [320.55 ns 321.26 ns 321.97 ns]


##### Lauf 2/3 Einheit=tx_buffer_stage_drain_kv: <REPO>/target/release/deps/txn_bench-a18e59f61f5a7ee2 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^tx_buffer_stage_drain_kv$
Gnuplot not found, using plotters backend
Benchmarking tx_buffer_stage_drain_kv
Benchmarking tx_buffer_stage_drain_kv: Warming up for 500.00 ms
Benchmarking tx_buffer_stage_drain_kv: Collecting 25 samples in estimated 1.5001 s (2.8M iterations)
Benchmarking tx_buffer_stage_drain_kv: Analyzing
tx_buffer_stage_drain_kv
                        time:   [544.27 ns 545.05 ns 545.95 ns]
Found 2 outliers among 25 measurements (8.00%)
  2 (8.00%) high mild


##### Lauf 3/3 Einheit=snapshot_registry_min_active/min_active_seqno/10: <REPO>/target/release/deps/txn_bench-a18e59f61f5a7ee2 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^snapshot_registry_min_active/min_active_seqno/10$
Gnuplot not found, using plotters backend
Benchmarking snapshot_registry_min_active/min_active_seqno/10
Benchmarking snapshot_registry_min_active/min_active_seqno/10: Warming up for 500.00 ms
Benchmarking snapshot_registry_min_active/min_active_seqno/10: Collecting 25 samples in estimated 1.5000 s (995M iterations)
Benchmarking snapshot_registry_min_active/min_active_seqno/10: Analyzing
snapshot_registry_min_active/min_active_seqno/10
                        time:   [1.4863 ns 1.5013 ns 1.5150 ns]
Found 4 outliers among 25 measurements (16.00%)
  3 (12.00%) high mild
  1 (4.00%) high severe


##### Lauf 3/3 Einheit=snapshot_registry_min_active/min_active_seqno/1000: <REPO>/target/release/deps/txn_bench-a18e59f61f5a7ee2 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^snapshot_registry_min_active/min_active_seqno/1000$
Gnuplot not found, using plotters backend
Benchmarking snapshot_registry_min_active/min_active_seqno/1000
Benchmarking snapshot_registry_min_active/min_active_seqno/1000: Warming up for 500.00 ms
Benchmarking snapshot_registry_min_active/min_active_seqno/1000: Collecting 25 samples in estimated 1.5000 s (1.0B iterations)
Benchmarking snapshot_registry_min_active/min_active_seqno/1000: Analyzing
snapshot_registry_min_active/min_active_seqno/1000
                        time:   [1.4856 ns 1.4942 ns 1.5095 ns]


##### Lauf 3/3 Einheit=snapshot_registry_min_active/min_active_seqno/100000: <REPO>/target/release/deps/txn_bench-a18e59f61f5a7ee2 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^snapshot_registry_min_active/min_active_seqno/100000$
Gnuplot not found, using plotters backend
Benchmarking snapshot_registry_min_active/min_active_seqno/100000
Benchmarking snapshot_registry_min_active/min_active_seqno/100000: Warming up for 500.00 ms
Benchmarking snapshot_registry_min_active/min_active_seqno/100000: Collecting 25 samples in estimated 1.5000 s (983M iterations)
Benchmarking snapshot_registry_min_active/min_active_seqno/100000: Analyzing
snapshot_registry_min_active/min_active_seqno/100000
                        time:   [1.4782 ns 1.4805 ns 1.4851 ns]
Found 1 outliers among 25 measurements (4.00%)
  1 (4.00%) high severe


##### Lauf 3/3 Einheit=snapshot_registry_pin_current/pin_current_and_drop/10: <REPO>/target/release/deps/txn_bench-a18e59f61f5a7ee2 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^snapshot_registry_pin_current/pin_current_and_drop/10$
Gnuplot not found, using plotters backend
Benchmarking snapshot_registry_pin_current/pin_current_and_drop/10
Benchmarking snapshot_registry_pin_current/pin_current_and_drop/10: Warming up for 500.00 ms
Benchmarking snapshot_registry_pin_current/pin_current_and_drop/10: Collecting 25 samples in estimated 1.5001 s (5.6M iterations)
Benchmarking snapshot_registry_pin_current/pin_current_and_drop/10: Analyzing
snapshot_registry_pin_current/pin_current_and_drop/10
                        time:   [263.75 ns 265.39 ns 266.68 ns]


##### Lauf 3/3 Einheit=snapshot_registry_pin_current/pin_current_and_drop/1000: <REPO>/target/release/deps/txn_bench-a18e59f61f5a7ee2 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^snapshot_registry_pin_current/pin_current_and_drop/1000$
Gnuplot not found, using plotters backend
Benchmarking snapshot_registry_pin_current/pin_current_and_drop/1000
Benchmarking snapshot_registry_pin_current/pin_current_and_drop/1000: Warming up for 500.00 ms
Benchmarking snapshot_registry_pin_current/pin_current_and_drop/1000: Collecting 25 samples in estimated 1.5000 s (5.2M iterations)
Benchmarking snapshot_registry_pin_current/pin_current_and_drop/1000: Analyzing
snapshot_registry_pin_current/pin_current_and_drop/1000
                        time:   [286.33 ns 287.22 ns 288.21 ns]
Found 2 outliers among 25 measurements (8.00%)
  1 (4.00%) low severe
  1 (4.00%) high severe


##### Lauf 3/3 Einheit=snapshot_registry_pin_current/pin_current_and_drop/100000: <REPO>/target/release/deps/txn_bench-a18e59f61f5a7ee2 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^snapshot_registry_pin_current/pin_current_and_drop/100000$
Gnuplot not found, using plotters backend
Benchmarking snapshot_registry_pin_current/pin_current_and_drop/100000
Benchmarking snapshot_registry_pin_current/pin_current_and_drop/100000: Warming up for 500.00 ms
Benchmarking snapshot_registry_pin_current/pin_current_and_drop/100000: Collecting 25 samples in estimated 1.5000 s (4.7M iterations)
Benchmarking snapshot_registry_pin_current/pin_current_and_drop/100000: Analyzing
snapshot_registry_pin_current/pin_current_and_drop/100000
                        time:   [316.90 ns 318.08 ns 319.40 ns]


##### Lauf 3/3 Einheit=tx_buffer_stage_drain_kv: <REPO>/target/release/deps/txn_bench-a18e59f61f5a7ee2 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^tx_buffer_stage_drain_kv$
Gnuplot not found, using plotters backend
Benchmarking tx_buffer_stage_drain_kv
Benchmarking tx_buffer_stage_drain_kv: Warming up for 500.00 ms
Benchmarking tx_buffer_stage_drain_kv: Collecting 25 samples in estimated 1.5001 s (2.8M iterations)
Benchmarking tx_buffer_stage_drain_kv: Analyzing
tx_buffer_stage_drain_kv
                        time:   [550.97 ns 552.63 ns 555.07 ns]
Found 4 outliers among 25 measurements (16.00%)
  1 (4.00%) high mild
  3 (12.00%) high severe

```

## `bench__store__wal_bench` - FAIL

10 Benchmarks x 3 Lauf/Laeufe (10 Einheiten, benchmark) | INVALID: Swap-I/O waehrend Messung (10 Seiten, erlaubt 0)

```
Gnuplot not found, using plotters backend
Benchmarking MFW5_Commit_Throughput/concurrent_commits/32
Benchmarking MFW5_Commit_Throughput/concurrent_commits/32: Warming up for 500.00 ms
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp
Benchmarking MFW5_Commit_Throughput/concurrent_commits/32: Collecting 20 samples in estimated 2.0790 s (420 iterations)
Benchmarking MFW5_Commit_Throughput/concurrent_commits/32: Analyzing
MFW5_Commit_Throughput/concurrent_commits/32
                        time:   [4.7497 ms 5.0996 ms 5.5229 ms]
                        thrpt:  [5.7940 Kelem/s 6.2750 Kelem/s 6.7373 Kelem/s]
Found 1 outliers among 20 measurements (5.00%)
  1 (5.00%) high mild


##### Lauf 2/3 Einheit=MFW5_VfsFile_Sync_Baseline/growing_write_at_sync_all: <REPO>/target/release/deps/wal_bench-d2229acbd7ba4ce2 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^MFW5_VfsFile_Sync_Baseline/growing_write_at_sync_all$
Gnuplot not found, using plotters backend
Benchmarking MFW5_VfsFile_Sync_Baseline/growing_write_at_sync_all
Benchmarking MFW5_VfsFile_Sync_Baseline/growing_write_at_sync_all: Warming up for 500.00 ms
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp
Benchmarking MFW5_VfsFile_Sync_Baseline/growing_write_at_sync_all: Collecting 20 samples in estimated 2.4003 s (420 iterations)
Benchmarking MFW5_VfsFile_Sync_Baseline/growing_write_at_sync_all: Analyzing
MFW5_VfsFile_Sync_Baseline/growing_write_at_sync_all
                        time:   [5.8036 ms 6.2485 ms 6.8186 ms]
Found 2 outliers among 20 measurements (10.00%)
  1 (5.00%) high mild
  1 (5.00%) high severe


##### Lauf 2/3 Einheit=MFW5_VfsFile_Sync_Baseline/prezeroed_write_at_sync_data: <REPO>/target/release/deps/wal_bench-d2229acbd7ba4ce2 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^MFW5_VfsFile_Sync_Baseline/prezeroed_write_at_sync_data$
Gnuplot not found, using plotters backend
Benchmarking MFW5_VfsFile_Sync_Baseline/prezeroed_write_at_sync_data
Benchmarking MFW5_VfsFile_Sync_Baseline/prezeroed_write_at_sync_data: Warming up for 500.00 ms
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp
Benchmarking MFW5_VfsFile_Sync_Baseline/prezeroed_write_at_sync_data: Collecting 20 samples in estimated 1.8387 s (840 iterations)
Benchmarking MFW5_VfsFile_Sync_Baseline/prezeroed_write_at_sync_data: Analyzing
MFW5_VfsFile_Sync_Baseline/prezeroed_write_at_sync_data
                        time:   [2.0843 ms 2.1642 ms 2.2591 ms]


##### Lauf 2/3 Einheit=E_ST1_Flush_Latency/merge_paused: <REPO>/target/release/deps/wal_bench-d2229acbd7ba4ce2 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^E_ST1_Flush_Latency/merge_paused$
Gnuplot not found, using plotters backend
Benchmarking E_ST1_Flush_Latency/merge_paused
Benchmarking E_ST1_Flush_Latency/merge_paused: Warming up for 500.00 ms
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp

Warning: Unable to complete 10 samples in 1.5s. You may wish to increase target time to 14.5s.
Benchmarking E_ST1_Flush_Latency/merge_paused: Collecting 10 samples in estimated 14.500 s (10 iterations)
Benchmarking E_ST1_Flush_Latency/merge_paused: Analyzing
E_ST1_Flush_Latency/merge_paused
                        time:   [63.061 ms 72.915 ms 89.353 ms]
Found 1 outliers among 10 measurements (10.00%)
  1 (10.00%) high severe


##### Lauf 2/3 Einheit=E_ST1_Flush_Latency/with_merge_job: <REPO>/target/release/deps/wal_bench-d2229acbd7ba4ce2 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^E_ST1_Flush_Latency/with_merge_job$
Gnuplot not found, using plotters backend
Benchmarking E_ST1_Flush_Latency/with_merge_job
Benchmarking E_ST1_Flush_Latency/with_merge_job: Warming up for 500.00 ms
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp

Warning: Unable to complete 10 samples in 1.5s. You may wish to increase target time to 13.2s.
Benchmarking E_ST1_Flush_Latency/with_merge_job: Collecting 10 samples in estimated 13.154 s (10 iterations)
Benchmarking E_ST1_Flush_Latency/with_merge_job: Analyzing
E_ST1_Flush_Latency/with_merge_job
                        time:   [68.982 ms 70.666 ms 72.327 ms]


##### Lauf 3/3 Einheit=MFW5_Encryption/encode_frame_aead/8: <REPO>/target/release/deps/wal_bench-d2229acbd7ba4ce2 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^MFW5_Encryption/encode_frame_aead/8$
Gnuplot not found, using plotters backend
Benchmarking MFW5_Encryption/encode_frame_aead/8
Benchmarking MFW5_Encryption/encode_frame_aead/8: Warming up for 500.00 ms
Benchmarking MFW5_Encryption/encode_frame_aead/8: Collecting 25 samples in estimated 1.5003 s (1.0M iterations)
Benchmarking MFW5_Encryption/encode_frame_aead/8: Analyzing
MFW5_Encryption/encode_frame_aead/8
                        time:   [1.4559 µs 1.4573 µs 1.4587 µs]
                        thrpt:  [5.4845 Melem/s 5.4897 Melem/s 5.4951 Melem/s]
Found 2 outliers among 25 measurements (8.00%)
  2 (8.00%) high mild


##### Lauf 3/3 Einheit=MFW5_Encryption/encode_frame_aead/32: <REPO>/target/release/deps/wal_bench-d2229acbd7ba4ce2 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^MFW5_Encryption/encode_frame_aead/32$
Gnuplot not found, using plotters backend
Benchmarking MFW5_Encryption/encode_frame_aead/32
Benchmarking MFW5_Encryption/encode_frame_aead/32: Warming up for 500.00 ms
Benchmarking MFW5_Encryption/encode_frame_aead/32: Collecting 25 samples in estimated 1.5007 s (498k iterations)
Benchmarking MFW5_Encryption/encode_frame_aead/32: Analyzing
MFW5_Encryption/encode_frame_aead/32
                        time:   [3.0077 µs 3.0106 µs 3.0137 µs]
                        thrpt:  [10.618 Melem/s 10.629 Melem/s 10.639 Melem/s]


##### Lauf 3/3 Einheit=MFW5_Encryption/encode_frame_aead/128: <REPO>/target/release/deps/wal_bench-d2229acbd7ba4ce2 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^MFW5_Encryption/encode_frame_aead/128$
Gnuplot not found, using plotters backend
Benchmarking MFW5_Encryption/encode_frame_aead/128
Benchmarking MFW5_Encryption/encode_frame_aead/128: Warming up for 500.00 ms
Benchmarking MFW5_Encryption/encode_frame_aead/128: Collecting 25 samples in estimated 1.5019 s (163k iterations)
Benchmarking MFW5_Encryption/encode_frame_aead/128: Analyzing
MFW5_Encryption/encode_frame_aead/128
                        time:   [9.1653 µs 9.1776 µs 9.1926 µs]
                        thrpt:  [13.924 Melem/s 13.947 Melem/s 13.966 Melem/s]
Found 3 outliers among 25 measurements (12.00%)
  1 (4.00%) high mild
  2 (8.00%) high severe


##### Lauf 3/3 Einheit=MFW5_Commit_Throughput/concurrent_commits/1: <REPO>/target/release/deps/wal_bench-d2229acbd7ba4ce2 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^MFW5_Commit_Throughput/concurrent_commits/1$
Gnuplot not found, using plotters backend
Benchmarking MFW5_Commit_Throughput/concurrent_commits/1
Benchmarking MFW5_Commit_Throughput/concurrent_commits/1: Warming up for 500.00 ms
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp
Benchmarking MFW5_Commit_Throughput/concurrent_commits/1: Collecting 20 samples in estimated 1.8870 s (840 iterations)
Benchmarking MFW5_Commit_Throughput/concurrent_commits/1: Analyzing
MFW5_Commit_Throughput/concurrent_commits/1
                        time:   [2.8417 ms 3.1107 ms 3.4667 ms]
                        thrpt:  [288.46  elem/s 321.48  elem/s 351.90  elem/s]
Found 3 outliers among 20 measurements (15.00%)
  3 (15.00%) high severe


##### Lauf 3/3 Einheit=MFW5_Commit_Throughput/concurrent_commits/8: <REPO>/target/release/deps/wal_bench-d2229acbd7ba4ce2 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^MFW5_Commit_Throughput/concurrent_commits/8$
Gnuplot not found, using plotters backend
Benchmarking MFW5_Commit_Throughput/concurrent_commits/8
Benchmarking MFW5_Commit_Throughput/concurrent_commits/8: Warming up for 500.00 ms
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp
Benchmarking MFW5_Commit_Throughput/concurrent_commits/8: Collecting 20 samples in estimated 2.0822 s (420 iterations)
Benchmarking MFW5_Commit_Throughput/concurrent_commits/8: Analyzing
MFW5_Commit_Throughput/concurrent_commits/8
                        time:   [4.7143 ms 5.2150 ms 5.9397 ms]
                        thrpt:  [1.3469 Kelem/s 1.5340 Kelem/s 1.6970 Kelem/s]
Found 1 outliers among 20 measurements (5.00%)
  1 (5.00%) high mild


##### Lauf 3/3 Einheit=MFW5_Commit_Throughput/concurrent_commits/32: <REPO>/target/release/deps/wal_bench-d2229acbd7ba4ce2 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^MFW5_Commit_Throughput/concurrent_commits/32$
Gnuplot not found, using plotters backend
Benchmarking MFW5_Commit_Throughput/concurrent_commits/32
Benchmarking MFW5_Commit_Throughput/concurrent_commits/32: Warming up for 500.00 ms
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp
Benchmarking MFW5_Commit_Throughput/concurrent_commits/32: Collecting 20 samples in estimated 2.2205 s (420 iterations)
Benchmarking MFW5_Commit_Throughput/concurrent_commits/32: Analyzing
MFW5_Commit_Throughput/concurrent_commits/32
                        time:   [4.5704 ms 4.8621 ms 5.1796 ms]
                        thrpt:  [6.1781 Kelem/s 6.5815 Kelem/s 7.0016 Kelem/s]


##### Lauf 3/3 Einheit=MFW5_VfsFile_Sync_Baseline/growing_write_at_sync_all: <REPO>/target/release/deps/wal_bench-d2229acbd7ba4ce2 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^MFW5_VfsFile_Sync_Baseline/growing_write_at_sync_all$
Gnuplot not found, using plotters backend
Benchmarking MFW5_VfsFile_Sync_Baseline/growing_write_at_sync_all
Benchmarking MFW5_VfsFile_Sync_Baseline/growing_write_at_sync_all: Warming up for 500.00 ms
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp
Benchmarking MFW5_VfsFile_Sync_Baseline/growing_write_at_sync_all: Collecting 20 samples in estimated 2.5614 s (420 iterations)
Benchmarking MFW5_VfsFile_Sync_Baseline/growing_write_at_sync_all: Analyzing
MFW5_VfsFile_Sync_Baseline/growing_write_at_sync_all
                        time:   [4.9575 ms 5.1169 ms 5.3211 ms]
Found 1 outliers among 20 measurements (5.00%)
  1 (5.00%) high severe


##### Lauf 3/3 Einheit=MFW5_VfsFile_Sync_Baseline/prezeroed_write_at_sync_data: <REPO>/target/release/deps/wal_bench-d2229acbd7ba4ce2 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^MFW5_VfsFile_Sync_Baseline/prezeroed_write_at_sync_data$
Gnuplot not found, using plotters backend
Benchmarking MFW5_VfsFile_Sync_Baseline/prezeroed_write_at_sync_data
Benchmarking MFW5_VfsFile_Sync_Baseline/prezeroed_write_at_sync_data: Warming up for 500.00 ms
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp
Benchmarking MFW5_VfsFile_Sync_Baseline/prezeroed_write_at_sync_data: Collecting 20 samples in estimated 1.7584 s (840 iterations)
Benchmarking MFW5_VfsFile_Sync_Baseline/prezeroed_write_at_sync_data: Analyzing
MFW5_VfsFile_Sync_Baseline/prezeroed_write_at_sync_data
                        time:   [2.0134 ms 2.1053 ms 2.1759 ms]
Found 2 outliers among 20 measurements (10.00%)
  1 (5.00%) low mild
  1 (5.00%) high severe


##### Lauf 3/3 Einheit=E_ST1_Flush_Latency/merge_paused: <REPO>/target/release/deps/wal_bench-d2229acbd7ba4ce2 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^E_ST1_Flush_Latency/merge_paused$
Gnuplot not found, using plotters backend
Benchmarking E_ST1_Flush_Latency/merge_paused
Benchmarking E_ST1_Flush_Latency/merge_paused: Warming up for 500.00 ms
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp

Warning: Unable to complete 10 samples in 1.5s. You may wish to increase target time to 13.2s.
Benchmarking E_ST1_Flush_Latency/merge_paused: Collecting 10 samples in estimated 13.206 s (10 iterations)
Benchmarking E_ST1_Flush_Latency/merge_paused: Analyzing
E_ST1_Flush_Latency/merge_paused
                        time:   [73.369 ms 93.890 ms 118.20 ms]
Found 2 outliers among 10 measurements (20.00%)
  2 (20.00%) high mild


##### Lauf 3/3 Einheit=E_ST1_Flush_Latency/with_merge_job: <REPO>/target/release/deps/wal_bench-d2229acbd7ba4ce2 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^E_ST1_Flush_Latency/with_merge_job$
Gnuplot not found, using plotters backend
Benchmarking E_ST1_Flush_Latency/with_merge_job
Benchmarking E_ST1_Flush_Latency/with_merge_job: Warming up for 500.00 ms
Messmedium gültig: <REPO>/evidence/bench-live-bench/tmp

Warning: Unable to complete 10 samples in 1.5s. You may wish to increase target time to 14.0s.
Benchmarking E_ST1_Flush_Latency/with_merge_job: Collecting 10 samples in estimated 14.007 s (10 iterations)
Benchmarking E_ST1_Flush_Latency/with_merge_job: Analyzing
E_ST1_Flush_Latency/with_merge_job
                        time:   [72.318 ms 79.064 ms 87.495 ms]
Found 1 outliers among 10 measurements (10.00%)
  1 (10.00%) high mild

```

## `bench__sys__sys_bench` - FAIL

10 Benchmarks x 5 Lauf/Laeufe (10 Einheiten, benchmark) | INVALID: Swap-I/O waehrend Messung (49 Seiten, erlaubt 0)

```


##### Lauf 4/5 Einheit=durability/durable_file_sync_data: <REPO>/target/release/deps/sys_bench-cdedd7a9487a043c --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^durability/durable_file_sync_data$
Gnuplot not found, using plotters backend
Benchmarking durability/durable_file_sync_data
Benchmarking durability/durable_file_sync_data: Warming up for 500.00 ms

Warning: Unable to complete 25 samples in 1.5s. You may wish to increase target time to 2.7s, enable flat sampling, or reduce sample count to 10.
Benchmarking durability/durable_file_sync_data: Collecting 25 samples in estimated 2.6936 s (325 iterations)
Benchmarking durability/durable_file_sync_data: Analyzing
durability/durable_file_sync_data
                        time:   [6.5328 ms 7.8419 ms 10.114 ms]
Found 3 outliers among 25 measurements (12.00%)
  3 (12.00%) high severe


##### Lauf 4/5 Einheit=mmap/mmap_readonly_map: <REPO>/target/release/deps/sys_bench-cdedd7a9487a043c --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^mmap/mmap_readonly_map$
Gnuplot not found, using plotters backend
Benchmarking mmap/mmap_readonly_map
Benchmarking mmap/mmap_readonly_map: Warming up for 500.00 ms
Benchmarking mmap/mmap_readonly_map: Collecting 25 samples in estimated 1.5007 s (111k iterations)
Benchmarking mmap/mmap_readonly_map: Analyzing
mmap/mmap_readonly_map  time:   [13.457 µs 13.508 µs 13.569 µs]
Found 2 outliers among 25 measurements (8.00%)
  2 (8.00%) high mild


##### Lauf 4/5 Einheit=mmap/sealed_file_map_readonly: <REPO>/target/release/deps/sys_bench-cdedd7a9487a043c --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^mmap/sealed_file_map_readonly$
Gnuplot not found, using plotters backend
Benchmarking mmap/sealed_file_map_readonly
Benchmarking mmap/sealed_file_map_readonly: Warming up for 500.00 ms
Benchmarking mmap/sealed_file_map_readonly: Collecting 25 samples in estimated 1.5019 s (111k iterations)
Benchmarking mmap/sealed_file_map_readonly: Analyzing
mmap/sealed_file_map_readonly
                        time:   [13.584 µs 13.617 µs 13.649 µs]


##### Lauf 4/5 Einheit=direct_io_m5/buffered_fadvise_point_read_4k: <REPO>/target/release/deps/sys_bench-cdedd7a9487a043c --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^direct_io_m5/buffered_fadvise_point_read_4k$
Gnuplot not found, using plotters backend
Benchmarking direct_io_m5/buffered_fadvise_point_read_4k
Benchmarking direct_io_m5/buffered_fadvise_point_read_4k: Warming up for 500.00 ms
Benchmarking direct_io_m5/buffered_fadvise_point_read_4k: Collecting 25 samples in estimated 1.5001 s (1.2M iterations)
Benchmarking direct_io_m5/buffered_fadvise_point_read_4k: Analyzing
direct_io_m5/buffered_fadvise_point_read_4k
                        time:   [1.2370 µs 1.2438 µs 1.2484 µs]


##### Lauf 4/5 Einheit=direct_io_m5/buffered_fadvise_rerank_30x4k: <REPO>/target/release/deps/sys_bench-cdedd7a9487a043c --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^direct_io_m5/buffered_fadvise_rerank_30x4k$
Gnuplot not found, using plotters backend
Benchmarking direct_io_m5/buffered_fadvise_rerank_30x4k
Benchmarking direct_io_m5/buffered_fadvise_rerank_30x4k: Warming up for 500.00 ms
Benchmarking direct_io_m5/buffered_fadvise_rerank_30x4k: Collecting 25 samples in estimated 1.5094 s (41k iterations)
Benchmarking direct_io_m5/buffered_fadvise_rerank_30x4k: Analyzing
direct_io_m5/buffered_fadvise_rerank_30x4k
                        time:   [36.064 µs 36.103 µs 36.141 µs]
Found 1 outliers among 25 measurements (4.00%)
  1 (4.00%) high mild


##### Lauf 4/5 Einheit=direct_io_m5/o_direct_point_read_4k: <REPO>/target/release/deps/sys_bench-cdedd7a9487a043c --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^direct_io_m5/o_direct_point_read_4k$
Gnuplot not found, using plotters backend
Benchmarking direct_io_m5/o_direct_point_read_4k
Benchmarking direct_io_m5/o_direct_point_read_4k: Warming up for 500.00 ms
Benchmarking direct_io_m5/o_direct_point_read_4k: Collecting 25 samples in estimated 1.5061 s (14k iterations)
Benchmarking direct_io_m5/o_direct_point_read_4k: Analyzing
direct_io_m5/o_direct_point_read_4k
                        time:   [105.93 µs 107.24 µs 109.97 µs]
Found 5 outliers among 25 measurements (20.00%)
  3 (12.00%) low mild
  2 (8.00%) high severe


##### Lauf 4/5 Einheit=direct_io_m5/o_direct_rerank_30x4k: <REPO>/target/release/deps/sys_bench-cdedd7a9487a043c --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^direct_io_m5/o_direct_rerank_30x4k$
Gnuplot not found, using plotters backend
Benchmarking direct_io_m5/o_direct_rerank_30x4k
Benchmarking direct_io_m5/o_direct_rerank_30x4k: Warming up for 500.00 ms
Benchmarking direct_io_m5/o_direct_rerank_30x4k: Collecting 25 samples in estimated 2.0726 s (650 iterations)
Benchmarking direct_io_m5/o_direct_rerank_30x4k: Analyzing
direct_io_m5/o_direct_rerank_30x4k
                        time:   [3.1572 ms 3.1946 ms 3.2558 ms]
Found 4 outliers among 25 measurements (16.00%)
  1 (4.00%) low mild
  1 (4.00%) high mild
  2 (8.00%) high severe


##### Lauf 5/5 Einheit=durability/durable_flush_file_no_meta: <REPO>/target/release/deps/sys_bench-cdedd7a9487a043c --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^durability/durable_flush_file_no_meta$
Gnuplot not found, using plotters backend
Benchmarking durability/durable_flush_file_no_meta
Benchmarking durability/durable_flush_file_no_meta: Warming up for 500.00 ms
Benchmarking durability/durable_flush_file_no_meta: Collecting 25 samples in estimated 1.9466 s (975 iterations)
Benchmarking durability/durable_flush_file_no_meta: Analyzing
durability/durable_flush_file_no_meta
                        time:   [2.2554 ms 2.7603 ms 3.3849 ms]
Found 2 outliers among 25 measurements (8.00%)
  2 (8.00%) high severe


##### Lauf 5/5 Einheit=durability/durable_flush_file_with_meta: <REPO>/target/release/deps/sys_bench-cdedd7a9487a043c --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^durability/durable_flush_file_with_meta$
Gnuplot not found, using plotters backend
Benchmarking durability/durable_flush_file_with_meta
Benchmarking durability/durable_flush_file_with_meta: Warming up for 500.00 ms

Warning: Unable to complete 25 samples in 1.5s. You may wish to increase target time to 1.5s, enable flat sampling, or reduce sample count to 10.
Benchmarking durability/durable_flush_file_with_meta: Collecting 25 samples in estimated 1.5362 s (325 iterations)
Benchmarking durability/durable_flush_file_with_meta: Analyzing
durability/durable_flush_file_with_meta
                        time:   [4.8262 ms 5.0841 ms 5.3453 ms]
Found 3 outliers among 25 measurements (12.00%)
  3 (12.00%) high mild


##### Lauf 5/5 Einheit=durability/write_all_durable_4k: <REPO>/target/release/deps/sys_bench-cdedd7a9487a043c --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^durability/write_all_durable_4k$
Gnuplot not found, using plotters backend
Benchmarking durability/write_all_durable_4k
Benchmarking durability/write_all_durable_4k: Warming up for 500.00 ms
Benchmarking durability/write_all_durable_4k: Collecting 25 samples in estimated 1.5011 s (45k iterations)
Benchmarking durability/write_all_durable_4k: Analyzing
durability/write_all_durable_4k
                        time:   [20.123 µs 23.666 µs 29.604 µs]


##### Lauf 5/5 Einheit=durability/durable_file_sync_data: <REPO>/target/release/deps/sys_bench-cdedd7a9487a043c --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^durability/durable_file_sync_data$
Gnuplot not found, using plotters backend
Benchmarking durability/durable_file_sync_data
Benchmarking durability/durable_file_sync_data: Warming up for 500.00 ms
Benchmarking durability/durable_file_sync_data: Collecting 25 samples in estimated 1.6455 s (175 iterations)
Benchmarking durability/durable_file_sync_data: Analyzing
durability/durable_file_sync_data
                        time:   [5.4679 ms 5.6130 ms 5.7592 ms]


##### Lauf 5/5 Einheit=mmap/mmap_readonly_map: <REPO>/target/release/deps/sys_bench-cdedd7a9487a043c --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^mmap/mmap_readonly_map$
Gnuplot not found, using plotters backend
Benchmarking mmap/mmap_readonly_map
Benchmarking mmap/mmap_readonly_map: Warming up for 500.00 ms
Benchmarking mmap/mmap_readonly_map: Collecting 25 samples in estimated 1.5021 s (110k iterations)
Benchmarking mmap/mmap_readonly_map: Analyzing
mmap/mmap_readonly_map  time:   [13.604 µs 13.642 µs 13.686 µs]
Found 2 outliers among 25 measurements (8.00%)
  1 (4.00%) low mild
  1 (4.00%) high mild


##### Lauf 5/5 Einheit=mmap/sealed_file_map_readonly: <REPO>/target/release/deps/sys_bench-cdedd7a9487a043c --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^mmap/sealed_file_map_readonly$
Gnuplot not found, using plotters backend
Benchmarking mmap/sealed_file_map_readonly
Benchmarking mmap/sealed_file_map_readonly: Warming up for 500.00 ms
Benchmarking mmap/sealed_file_map_readonly: Collecting 25 samples in estimated 1.5001 s (110k iterations)
Benchmarking mmap/sealed_file_map_readonly: Analyzing
mmap/sealed_file_map_readonly
                        time:   [13.544 µs 13.570 µs 13.603 µs]
Found 1 outliers among 25 measurements (4.00%)
  1 (4.00%) high severe


##### Lauf 5/5 Einheit=direct_io_m5/buffered_fadvise_point_read_4k: <REPO>/target/release/deps/sys_bench-cdedd7a9487a043c --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^direct_io_m5/buffered_fadvise_point_read_4k$
Gnuplot not found, using plotters backend
Benchmarking direct_io_m5/buffered_fadvise_point_read_4k
Benchmarking direct_io_m5/buffered_fadvise_point_read_4k: Warming up for 500.00 ms
Benchmarking direct_io_m5/buffered_fadvise_point_read_4k: Collecting 25 samples in estimated 1.5003 s (1.2M iterations)
Benchmarking direct_io_m5/buffered_fadvise_point_read_4k: Analyzing
direct_io_m5/buffered_fadvise_point_read_4k
                        time:   [1.2080 µs 1.2112 µs 1.2141 µs]


##### Lauf 5/5 Einheit=direct_io_m5/buffered_fadvise_rerank_30x4k: <REPO>/target/release/deps/sys_bench-cdedd7a9487a043c --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^direct_io_m5/buffered_fadvise_rerank_30x4k$
Gnuplot not found, using plotters backend
Benchmarking direct_io_m5/buffered_fadvise_rerank_30x4k
Benchmarking direct_io_m5/buffered_fadvise_rerank_30x4k: Warming up for 500.00 ms
Benchmarking direct_io_m5/buffered_fadvise_rerank_30x4k: Collecting 25 samples in estimated 1.5052 s (41k iterations)
Benchmarking direct_io_m5/buffered_fadvise_rerank_30x4k: Analyzing
direct_io_m5/buffered_fadvise_rerank_30x4k
                        time:   [36.067 µs 36.153 µs 36.264 µs]


##### Lauf 5/5 Einheit=direct_io_m5/o_direct_point_read_4k: <REPO>/target/release/deps/sys_bench-cdedd7a9487a043c --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^direct_io_m5/o_direct_point_read_4k$
Gnuplot not found, using plotters backend
Benchmarking direct_io_m5/o_direct_point_read_4k
Benchmarking direct_io_m5/o_direct_point_read_4k: Warming up for 500.00 ms
Benchmarking direct_io_m5/o_direct_point_read_4k: Collecting 25 samples in estimated 1.5102 s (14k iterations)
Benchmarking direct_io_m5/o_direct_point_read_4k: Analyzing
direct_io_m5/o_direct_point_read_4k
                        time:   [102.33 µs 104.84 µs 108.28 µs]
Found 4 outliers among 25 measurements (16.00%)
  2 (8.00%) high mild
  2 (8.00%) high severe


##### Lauf 5/5 Einheit=direct_io_m5/o_direct_rerank_30x4k: <REPO>/target/release/deps/sys_bench-cdedd7a9487a043c --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^direct_io_m5/o_direct_rerank_30x4k$
Gnuplot not found, using plotters backend
Benchmarking direct_io_m5/o_direct_rerank_30x4k
Benchmarking direct_io_m5/o_direct_rerank_30x4k: Warming up for 500.00 ms
Benchmarking direct_io_m5/o_direct_rerank_30x4k: Collecting 25 samples in estimated 2.0986 s (650 iterations)
Benchmarking direct_io_m5/o_direct_rerank_30x4k: Analyzing
direct_io_m5/o_direct_rerank_30x4k
                        time:   [3.1473 ms 3.2071 ms 3.2825 ms]
Found 2 outliers among 25 measurements (8.00%)
  2 (8.00%) high severe

```

## `bench__testkit__testkit_bench` - FAIL

2 Benchmarks x 3 Lauf/Laeufe (2 Einheiten, benchmark) | INVALID: Swap-I/O waehrend Messung (4 Seiten, erlaubt 0)

```

##### Lauf 1/3 Einheit=manual_clock_advance_and_read: <REPO>/target/release/deps/testkit_bench-4ed123ca4275432b --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^manual_clock_advance_and_read$
Gnuplot not found, using plotters backend
Benchmarking manual_clock_advance_and_read
Benchmarking manual_clock_advance_and_read: Warming up for 500.00 ms
Benchmarking manual_clock_advance_and_read: Collecting 25 samples in estimated 1.5000 s (133M iterations)
Benchmarking manual_clock_advance_and_read: Analyzing
manual_clock_advance_and_read
                        time:   [11.260 ns 11.281 ns 11.308 ns]
Found 2 outliers among 25 measurements (8.00%)
  2 (8.00%) high severe


##### Lauf 1/3 Einheit=fault_vfs_write_and_read: <REPO>/target/release/deps/testkit_bench-4ed123ca4275432b --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^fault_vfs_write_and_read$
Gnuplot not found, using plotters backend
Benchmarking fault_vfs_write_and_read
Benchmarking fault_vfs_write_and_read: Warming up for 500.00 ms
Benchmarking fault_vfs_write_and_read: Collecting 25 samples in estimated 1.5000 s (7.0M iterations)
Benchmarking fault_vfs_write_and_read: Analyzing
fault_vfs_write_and_read
                        time:   [211.15 ns 212.36 ns 213.52 ns]
Found 3 outliers among 25 measurements (12.00%)
  3 (12.00%) high mild


##### Lauf 2/3 Einheit=manual_clock_advance_and_read: <REPO>/target/release/deps/testkit_bench-4ed123ca4275432b --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^manual_clock_advance_and_read$
Gnuplot not found, using plotters backend
Benchmarking manual_clock_advance_and_read
Benchmarking manual_clock_advance_and_read: Warming up for 500.00 ms
Benchmarking manual_clock_advance_and_read: Collecting 25 samples in estimated 1.5000 s (133M iterations)
Benchmarking manual_clock_advance_and_read: Analyzing
manual_clock_advance_and_read
                        time:   [11.263 ns 11.267 ns 11.273 ns]
Found 2 outliers among 25 measurements (8.00%)
  1 (4.00%) low mild
  1 (4.00%) high severe


##### Lauf 2/3 Einheit=fault_vfs_write_and_read: <REPO>/target/release/deps/testkit_bench-4ed123ca4275432b --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^fault_vfs_write_and_read$
Gnuplot not found, using plotters backend
Benchmarking fault_vfs_write_and_read
Benchmarking fault_vfs_write_and_read: Warming up for 500.00 ms
Benchmarking fault_vfs_write_and_read: Collecting 25 samples in estimated 1.5001 s (7.0M iterations)
Benchmarking fault_vfs_write_and_read: Analyzing
fault_vfs_write_and_read
                        time:   [210.94 ns 212.14 ns 213.51 ns]


##### Lauf 3/3 Einheit=manual_clock_advance_and_read: <REPO>/target/release/deps/testkit_bench-4ed123ca4275432b --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^manual_clock_advance_and_read$
Gnuplot not found, using plotters backend
Benchmarking manual_clock_advance_and_read
Benchmarking manual_clock_advance_and_read: Warming up for 500.00 ms
Benchmarking manual_clock_advance_and_read: Collecting 25 samples in estimated 1.5000 s (133M iterations)
Benchmarking manual_clock_advance_and_read: Analyzing
manual_clock_advance_and_read
                        time:   [11.266 ns 11.277 ns 11.295 ns]
Found 3 outliers among 25 measurements (12.00%)
  1 (4.00%) low mild
  2 (8.00%) high severe


##### Lauf 3/3 Einheit=fault_vfs_write_and_read: <REPO>/target/release/deps/testkit_bench-4ed123ca4275432b --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^fault_vfs_write_and_read$
Gnuplot not found, using plotters backend
Benchmarking fault_vfs_write_and_read
Benchmarking fault_vfs_write_and_read: Warming up for 500.00 ms
Benchmarking fault_vfs_write_and_read: Collecting 25 samples in estimated 1.5000 s (7.0M iterations)
Benchmarking fault_vfs_write_and_read: Analyzing
fault_vfs_write_and_read
                        time:   [209.85 ns 211.12 ns 212.16 ns]

```

## `bench__text__text_bench` - FAIL

11 Benchmarks x 3 Lauf/Laeufe (11 Einheiten, benchmark) | INVALID: Swap-I/O waehrend Messung (111 Seiten, erlaubt 0)

```
Benchmarking tail_search_30k
Benchmarking tail_search_30k: Warming up for 500.00 ms
Benchmarking tail_search_30k: Collecting 25 samples in estimated 1.6322 s (1300 iterations)
Benchmarking tail_search_30k: Analyzing
tail_search_30k         time:   [1.2520 ms 1.2534 ms 1.2555 ms]
Found 3 outliers among 25 measurements (12.00%)
  3 (12.00%) high severe

[S4d] N=1000: approx_bytes=99145, bytes/doc=99.1, insert_p99=9297 ns
[S4d] N=10000: approx_bytes=977545, bytes/doc=97.8, insert_p99=7775 ns
[S4d] N=100000: approx_bytes=9761545, bytes/doc=97.6, insert_p99=8415 ns
[S4d] SegmentPostings::from_decoded(20k): 11.46 ms

##### Lauf 2/3 Einheit=segment_from_decoded_20k: <REPO>/target/release/deps/text_bench-14209fffdbfd6cbf --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^segment_from_decoded_20k$
Gnuplot not found, using plotters backend
[S4d] N=1000: approx_bytes=99145, bytes/doc=99.1, insert_p99=7844 ns
[S4d] N=10000: approx_bytes=977545, bytes/doc=97.8, insert_p99=7564 ns
[S4d] N=100000: approx_bytes=9761545, bytes/doc=97.6, insert_p99=8275 ns
[S4d] SegmentPostings::from_decoded(20k): 11.17 ms
Benchmarking segment_from_decoded_20k
Benchmarking segment_from_decoded_20k: Warming up for 500.00 ms
Benchmarking segment_from_decoded_20k: Collecting 25 samples in estimated 1.7038 s (175 iterations)
Benchmarking segment_from_decoded_20k: Analyzing
segment_from_decoded_20k
                        time:   [9.5575 ms 9.5857 ms 9.6196 ms]
Found 5 outliers among 25 measurements (20.00%)
  2 (8.00%) high mild
  3 (12.00%) high severe


##### Lauf 3/3 Einheit=default_tokenizer_sample: <REPO>/target/release/deps/text_bench-14209fffdbfd6cbf --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^default_tokenizer_sample$
Gnuplot not found, using plotters backend
Benchmarking default_tokenizer_sample
Benchmarking default_tokenizer_sample: Warming up for 500.00 ms
Benchmarking default_tokenizer_sample: Collecting 25 samples in estimated 1.5002 s (319k iterations)
Benchmarking default_tokenizer_sample: Analyzing
default_tokenizer_sample
                        time:   [4.6800 µs 4.6871 µs 4.6936 µs]
Found 4 outliers among 25 measurements (16.00%)
  2 (8.00%) low mild
  2 (8.00%) high mild

[S4d] N=1000: approx_bytes=99145, bytes/doc=99.1, insert_p99=8626 ns
[S4d] N=10000: approx_bytes=977545, bytes/doc=97.8, insert_p99=7995 ns
[S4d] N=100000: approx_bytes=9761545, bytes/doc=97.6, insert_p99=8306 ns
[S4d] SegmentPostings::from_decoded(20k): 11.20 ms

##### Lauf 3/3 Einheit=german_morph_tokenizer_sample: <REPO>/target/release/deps/text_bench-14209fffdbfd6cbf --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^german_morph_tokenizer_sample$
Gnuplot not found, using plotters backend
Benchmarking german_morph_tokenizer_sample
Benchmarking german_morph_tokenizer_sample: Warming up for 500.00 ms
Benchmarking german_morph_tokenizer_sample: Collecting 25 samples in estimated 1.5027 s (168k iterations)
Benchmarking german_morph_tokenizer_sample: Analyzing
german_morph_tokenizer_sample
                        time:   [9.0079 µs 9.0466 µs 9.0759 µs]

[S4d] N=1000: approx_bytes=99145, bytes/doc=99.1, insert_p99=8105 ns
[S4d] N=10000: approx_bytes=977545, bytes/doc=97.8, insert_p99=7654 ns
[S4d] N=100000: approx_bytes=9761545, bytes/doc=97.6, insert_p99=8246 ns
[S4d] SegmentPostings::from_decoded(20k): 11.19 ms

##### Lauf 3/3 Einheit=bm25_score_term: <REPO>/target/release/deps/text_bench-14209fffdbfd6cbf --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^bm25_score_term$
Gnuplot not found, using plotters backend
Benchmarking bm25_score_term
Benchmarking bm25_score_term: Warming up for 500.00 ms
Benchmarking bm25_score_term: Collecting 25 samples in estimated 1.5000 s (84M iterations)
Benchmarking bm25_score_term: Analyzing
bm25_score_term         time:   [17.802 ns 17.846 ns 17.894 ns]
Found 1 outliers among 25 measurements (4.00%)
  1 (4.00%) high mild

[S4d] N=1000: approx_bytes=99145, bytes/doc=99.1, insert_p99=7474 ns
[S4d] N=10000: approx_bytes=977545, bytes/doc=97.8, insert_p99=7774 ns
[S4d] N=100000: approx_bytes=9761545, bytes/doc=97.6, insert_p99=8306 ns
[S4d] SegmentPostings::from_decoded(20k): 11.06 ms

##### Lauf 3/3 Einheit=analyzer_pipeline_short_de: <REPO>/target/release/deps/text_bench-14209fffdbfd6cbf --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^analyzer_pipeline_short_de$
Gnuplot not found, using plotters backend
Benchmarking analyzer_pipeline_short_de
Benchmarking analyzer_pipeline_short_de: Warming up for 500.00 ms
Benchmarking analyzer_pipeline_short_de: Collecting 25 samples in estimated 1.5004 s (248k iterations)
Benchmarking analyzer_pipeline_short_de: Analyzing
analyzer_pipeline_short_de
                        time:   [5.9363 µs 5.9476 µs 5.9628 µs]
Found 2 outliers among 25 measurements (8.00%)
  1 (4.00%) high mild
  1 (4.00%) high severe

[S4d] N=1000: approx_bytes=99145, bytes/doc=99.1, insert_p99=8305 ns
[S4d] N=10000: approx_bytes=977545, bytes/doc=97.8, insert_p99=7905 ns
[S4d] N=100000: approx_bytes=9761545, bytes/doc=97.6, insert_p99=8376 ns
[S4d] SegmentPostings::from_decoded(20k): 11.17 ms

##### Lauf 3/3 Einheit=analyzer_pipeline_long_de: <REPO>/target/release/deps/text_bench-14209fffdbfd6cbf --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^analyzer_pipeline_long_de$
Gnuplot not found, using plotters backend
Benchmarking analyzer_pipeline_long_de
Benchmarking analyzer_pipeline_long_de: Warming up for 500.00 ms
Benchmarking analyzer_pipeline_long_de: Collecting 25 samples in estimated 1.6903 s (1950 iterations)
Benchmarking analyzer_pipeline_long_de: Analyzing
analyzer_pipeline_long_de
                        time:   [866.73 µs 868.14 µs 869.53 µs]
Found 1 outliers among 25 measurements (4.00%)
  1 (4.00%) high severe

[S4d] N=1000: approx_bytes=99145, bytes/doc=99.1, insert_p99=7965 ns
[S4d] N=10000: approx_bytes=977545, bytes/doc=97.8, insert_p99=7795 ns
[S4d] N=100000: approx_bytes=9761545, bytes/doc=97.6, insert_p99=8385 ns
[S4d] SegmentPostings::from_decoded(20k): 11.10 ms

##### Lauf 3/3 Einheit=analyzer_pipeline_short_en: <REPO>/target/release/deps/text_bench-14209fffdbfd6cbf --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^analyzer_pipeline_short_en$
Gnuplot not found, using plotters backend
Benchmarking analyzer_pipeline_short_en
Benchmarking analyzer_pipeline_short_en: Warming up for 500.00 ms
Benchmarking analyzer_pipeline_short_en: Collecting 25 samples in estimated 1.5002 s (578k iterations)
Benchmarking analyzer_pipeline_short_en: Analyzing
analyzer_pipeline_short_en
                        time:   [2.6029 µs 2.6088 µs 2.6140 µs]
Found 1 outliers among 25 measurements (4.00%)
  1 (4.00%) high mild

[S4d] N=1000: approx_bytes=99145, bytes/doc=99.1, insert_p99=7995 ns
[S4d] N=10000: approx_bytes=977545, bytes/doc=97.8, insert_p99=8015 ns
[S4d] N=100000: approx_bytes=9761545, bytes/doc=97.6, insert_p99=8626 ns
[S4d] SegmentPostings::from_decoded(20k): 11.08 ms

##### Lauf 3/3 Einheit=analyzer_pipeline_long_en: <REPO>/target/release/deps/text_bench-14209fffdbfd6cbf --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^analyzer_pipeline_long_en$
Gnuplot not found, using plotters backend
Benchmarking analyzer_pipeline_long_en
Benchmarking analyzer_pipeline_long_en: Warming up for 500.00 ms
Benchmarking analyzer_pipeline_long_en: Collecting 25 samples in estimated 1.6482 s (3575 iterations)
Benchmarking analyzer_pipeline_long_en: Analyzing
analyzer_pipeline_long_en
                        time:   [459.93 µs 460.62 µs 461.57 µs]
Found 3 outliers among 25 measurements (12.00%)
  1 (4.00%) high mild
  2 (8.00%) high severe

[S4d] N=1000: approx_bytes=99145, bytes/doc=99.1, insert_p99=7955 ns
[S4d] N=10000: approx_bytes=977545, bytes/doc=97.8, insert_p99=7714 ns
[S4d] N=100000: approx_bytes=9761545, bytes/doc=97.6, insert_p99=8255 ns
[S4d] SegmentPostings::from_decoded(20k): 11.31 ms

##### Lauf 3/3 Einheit=inverted_index_insert_commit_200_docs: <REPO>/target/release/deps/text_bench-14209fffdbfd6cbf --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^inverted_index_insert_commit_200_docs$
Gnuplot not found, using plotters backend
Benchmarking inverted_index_insert_commit_200_docs
Benchmarking inverted_index_insert_commit_200_docs: Warming up for 500.00 ms
Benchmarking inverted_index_insert_commit_200_docs: Collecting 25 samples in estimated 1.5721 s (150 iterations)
Benchmarking inverted_index_insert_commit_200_docs: Analyzing
inverted_index_insert_commit_200_docs
                        time:   [10.154 ms 10.167 ms 10.181 ms]

[S4d] N=1000: approx_bytes=99145, bytes/doc=99.1, insert_p99=8476 ns
[S4d] N=10000: approx_bytes=977545, bytes/doc=97.8, insert_p99=8276 ns
[S4d] N=100000: approx_bytes=9761545, bytes/doc=97.6, insert_p99=8365 ns
[S4d] SegmentPostings::from_decoded(20k): 11.46 ms

##### Lauf 3/3 Einheit=inverted_index_search_top10_200_docs: <REPO>/target/release/deps/text_bench-14209fffdbfd6cbf --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^inverted_index_search_top10_200_docs$
Gnuplot not found, using plotters backend
Benchmarking inverted_index_search_top10_200_docs
Benchmarking inverted_index_search_top10_200_docs: Warming up for 500.00 ms
Benchmarking inverted_index_search_top10_200_docs: Collecting 25 samples in estimated 1.5090 s (30k iterations)
Benchmarking inverted_index_search_top10_200_docs: Analyzing
inverted_index_search_top10_200_docs
                        time:   [50.435 µs 50.557 µs 50.669 µs]

[S4d] N=1000: approx_bytes=99145, bytes/doc=99.1, insert_p99=7694 ns
[S4d] N=10000: approx_bytes=977545, bytes/doc=97.8, insert_p99=7664 ns
[S4d] N=100000: approx_bytes=9761545, bytes/doc=97.6, insert_p99=8476 ns
[S4d] SegmentPostings::from_decoded(20k): 11.22 ms

##### Lauf 3/3 Einheit=tail_search_30k: <REPO>/target/release/deps/text_bench-14209fffdbfd6cbf --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^tail_search_30k$
Gnuplot not found, using plotters backend
Benchmarking tail_search_30k
Benchmarking tail_search_30k: Warming up for 500.00 ms
Benchmarking tail_search_30k: Collecting 25 samples in estimated 1.6324 s (1300 iterations)
Benchmarking tail_search_30k: Analyzing
tail_search_30k         time:   [1.2532 ms 1.2542 ms 1.2555 ms]
Found 2 outliers among 25 measurements (8.00%)
  2 (8.00%) high mild

[S4d] N=1000: approx_bytes=99145, bytes/doc=99.1, insert_p99=8245 ns
[S4d] N=10000: approx_bytes=977545, bytes/doc=97.8, insert_p99=7584 ns
[S4d] N=100000: approx_bytes=9761545, bytes/doc=97.6, insert_p99=8356 ns
[S4d] SegmentPostings::from_decoded(20k): 11.17 ms

##### Lauf 3/3 Einheit=segment_from_decoded_20k: <REPO>/target/release/deps/text_bench-14209fffdbfd6cbf --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^segment_from_decoded_20k$
Gnuplot not found, using plotters backend
[S4d] N=1000: approx_bytes=99145, bytes/doc=99.1, insert_p99=7985 ns
[S4d] N=10000: approx_bytes=977545, bytes/doc=97.8, insert_p99=7724 ns
[S4d] N=100000: approx_bytes=9761545, bytes/doc=97.6, insert_p99=8306 ns
[S4d] SegmentPostings::from_decoded(20k): 11.20 ms
Benchmarking segment_from_decoded_20k
Benchmarking segment_from_decoded_20k: Warming up for 500.00 ms
Benchmarking segment_from_decoded_20k: Collecting 25 samples in estimated 1.6765 s (175 iterations)
Benchmarking segment_from_decoded_20k: Analyzing
segment_from_decoded_20k
                        time:   [9.5430 ms 9.5555 ms 9.5692 ms]
Found 1 outliers among 25 measurements (4.00%)
  1 (4.00%) high mild

```

## `bench__types__types_bench` - FAIL

8 Benchmarks x 3 Lauf/Laeufe (8 Einheiten, benchmark) | INVALID: Swap-I/O waehrend Messung (3 Seiten, erlaubt 0)

```
Benchmarking filter/and_eq_not_gt: Collecting 25 samples in estimated 1.5000 s (21M iterations)
Benchmarking filter/and_eq_not_gt: Analyzing
filter/and_eq_not_gt    time:   [70.360 ns 70.511 ns 70.699 ns]
Found 2 outliers among 25 measurements (8.00%)
  1 (4.00%) high mild
  1 (4.00%) high severe


##### Lauf 1/3 Einheit=budget/consume_then_available: <REPO>/target/release/deps/types_bench-dd2c91361cdf4c9e --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^budget/consume_then_available$
Gnuplot not found, using plotters backend
Benchmarking budget/consume_then_available
Benchmarking budget/consume_then_available: Warming up for 500.00 ms
Benchmarking budget/consume_then_available: Collecting 25 samples in estimated 1.5000 s (30M iterations)
Benchmarking budget/consume_then_available: Analyzing
budget/consume_then_available
                        time:   [17.304 ns 17.334 ns 17.363 ns]
Found 7 outliers among 25 measurements (28.00%)
  1 (4.00%) low severe
  2 (8.00%) low mild
  2 (8.00%) high mild
  2 (8.00%) high severe


##### Lauf 2/3 Einheit=codec_write_seal: <REPO>/target/release/deps/types_bench-dd2c91361cdf4c9e --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^codec_write_seal$
Gnuplot not found, using plotters backend
Benchmarking codec_write_seal
Benchmarking codec_write_seal: Warming up for 500.00 ms
Benchmarking codec_write_seal: Collecting 25 samples in estimated 1.5000 s (10M iterations)
Benchmarking codec_write_seal: Analyzing
codec_write_seal        time:   [146.78 ns 147.21 ns 147.66 ns]


##### Lauf 2/3 Einheit=codec_open_read: <REPO>/target/release/deps/types_bench-dd2c91361cdf4c9e --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^codec_open_read$
Gnuplot not found, using plotters backend
Benchmarking codec_open_read
Benchmarking codec_open_read: Warming up for 500.00 ms
Benchmarking codec_open_read: Collecting 25 samples in estimated 1.5000 s (18M iterations)
Benchmarking codec_open_read: Analyzing
codec_open_read         time:   [84.805 ns 84.932 ns 85.089 ns]
Found 3 outliers among 25 measurements (12.00%)
  2 (8.00%) high mild
  1 (4.00%) high severe


##### Lauf 2/3 Einheit=tombstone/make: <REPO>/target/release/deps/types_bench-dd2c91361cdf4c9e --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^tombstone/make$
Gnuplot not found, using plotters backend
Benchmarking tombstone/make
Benchmarking tombstone/make: Warming up for 500.00 ms
Benchmarking tombstone/make: Collecting 25 samples in estimated 1.5000 s (91M iterations)
Benchmarking tombstone/make: Analyzing
tombstone/make          time:   [16.484 ns 16.518 ns 16.551 ns]
Found 1 outliers among 25 measurements (4.00%)
  1 (4.00%) high mild


##### Lauf 2/3 Einheit=tombstone/check: <REPO>/target/release/deps/types_bench-dd2c91361cdf4c9e --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^tombstone/check$
Gnuplot not found, using plotters backend
Benchmarking tombstone/check
Benchmarking tombstone/check: Warming up for 500.00 ms
Benchmarking tombstone/check: Collecting 25 samples in estimated 1.5000 s (519M iterations)
Benchmarking tombstone/check: Analyzing
tombstone/check         time:   [2.8847 ns 2.8863 ns 2.8882 ns]
Found 3 outliers among 25 measurements (12.00%)
  2 (8.00%) high mild
  1 (4.00%) high severe


##### Lauf 2/3 Einheit=ids/doc_id_from_key: <REPO>/target/release/deps/types_bench-dd2c91361cdf4c9e --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^ids/doc_id_from_key$
Gnuplot not found, using plotters backend
Benchmarking ids/doc_id_from_key
Benchmarking ids/doc_id_from_key: Warming up for 500.00 ms
Benchmarking ids/doc_id_from_key: Collecting 25 samples in estimated 1.5001 s (9.1M iterations)
Benchmarking ids/doc_id_from_key: Analyzing
ids/doc_id_from_key     time:   [164.14 ns 164.40 ns 164.76 ns]
Found 5 outliers among 25 measurements (20.00%)
  2 (8.00%) low mild
  2 (8.00%) high mild
  1 (4.00%) high severe


##### Lauf 2/3 Einheit=ids/tenant_ref_try_new_64b: <REPO>/target/release/deps/types_bench-dd2c91361cdf4c9e --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^ids/tenant_ref_try_new_64b$
Gnuplot not found, using plotters backend
Benchmarking ids/tenant_ref_try_new_64b
Benchmarking ids/tenant_ref_try_new_64b: Warming up for 500.00 ms
Benchmarking ids/tenant_ref_try_new_64b: Collecting 25 samples in estimated 1.5000 s (8.6M iterations)
Benchmarking ids/tenant_ref_try_new_64b: Analyzing
ids/tenant_ref_try_new_64b
                        time:   [7.1861 ns 7.4349 ns 7.5925 ns]


##### Lauf 2/3 Einheit=filter/and_eq_not_gt: <REPO>/target/release/deps/types_bench-dd2c91361cdf4c9e --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^filter/and_eq_not_gt$
Gnuplot not found, using plotters backend
Benchmarking filter/and_eq_not_gt
Benchmarking filter/and_eq_not_gt: Warming up for 500.00 ms
Benchmarking filter/and_eq_not_gt: Collecting 25 samples in estimated 1.5000 s (21M iterations)
Benchmarking filter/and_eq_not_gt: Analyzing
filter/and_eq_not_gt    time:   [70.400 ns 70.592 ns 70.814 ns]


##### Lauf 2/3 Einheit=budget/consume_then_available: <REPO>/target/release/deps/types_bench-dd2c91361cdf4c9e --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^budget/consume_then_available$
Gnuplot not found, using plotters backend
Benchmarking budget/consume_then_available
Benchmarking budget/consume_then_available: Warming up for 500.00 ms
Benchmarking budget/consume_then_available: Collecting 25 samples in estimated 1.5000 s (31M iterations)
Benchmarking budget/consume_then_available: Analyzing
budget/consume_then_available
                        time:   [17.337 ns 17.358 ns 17.385 ns]
Found 1 outliers among 25 measurements (4.00%)
  1 (4.00%) high severe


##### Lauf 3/3 Einheit=codec_write_seal: <REPO>/target/release/deps/types_bench-dd2c91361cdf4c9e --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^codec_write_seal$
Gnuplot not found, using plotters backend
Benchmarking codec_write_seal
Benchmarking codec_write_seal: Warming up for 500.00 ms
Benchmarking codec_write_seal: Collecting 25 samples in estimated 1.5000 s (10M iterations)
Benchmarking codec_write_seal: Analyzing
codec_write_seal        time:   [144.31 ns 144.69 ns 145.04 ns]
Found 4 outliers among 25 measurements (16.00%)
  2 (8.00%) low mild
  2 (8.00%) high mild


##### Lauf 3/3 Einheit=codec_open_read: <REPO>/target/release/deps/types_bench-dd2c91361cdf4c9e --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^codec_open_read$
Gnuplot not found, using plotters backend
Benchmarking codec_open_read
Benchmarking codec_open_read: Warming up for 500.00 ms
Benchmarking codec_open_read: Collecting 25 samples in estimated 1.5000 s (18M iterations)
Benchmarking codec_open_read: Analyzing
codec_open_read         time:   [84.860 ns 85.119 ns 85.452 ns]
Found 3 outliers among 25 measurements (12.00%)
  2 (8.00%) high mild
  1 (4.00%) high severe


##### Lauf 3/3 Einheit=tombstone/make: <REPO>/target/release/deps/types_bench-dd2c91361cdf4c9e --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^tombstone/make$
Gnuplot not found, using plotters backend
Benchmarking tombstone/make
Benchmarking tombstone/make: Warming up for 500.00 ms
Benchmarking tombstone/make: Collecting 25 samples in estimated 1.5000 s (91M iterations)
Benchmarking tombstone/make: Analyzing
tombstone/make          time:   [16.482 ns 16.508 ns 16.534 ns]
Found 2 outliers among 25 measurements (8.00%)
  2 (8.00%) high mild


##### Lauf 3/3 Einheit=tombstone/check: <REPO>/target/release/deps/types_bench-dd2c91361cdf4c9e --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^tombstone/check$
Gnuplot not found, using plotters backend
Benchmarking tombstone/check
Benchmarking tombstone/check: Warming up for 500.00 ms
Benchmarking tombstone/check: Collecting 25 samples in estimated 1.5000 s (520M iterations)
Benchmarking tombstone/check: Analyzing
tombstone/check         time:   [2.8849 ns 2.8865 ns 2.8886 ns]
Found 4 outliers among 25 measurements (16.00%)
  2 (8.00%) low mild
  1 (4.00%) high mild
  1 (4.00%) high severe


##### Lauf 3/3 Einheit=ids/doc_id_from_key: <REPO>/target/release/deps/types_bench-dd2c91361cdf4c9e --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^ids/doc_id_from_key$
Gnuplot not found, using plotters backend
Benchmarking ids/doc_id_from_key
Benchmarking ids/doc_id_from_key: Warming up for 500.00 ms
Benchmarking ids/doc_id_from_key: Collecting 25 samples in estimated 1.5000 s (9.1M iterations)
Benchmarking ids/doc_id_from_key: Analyzing
ids/doc_id_from_key     time:   [164.01 ns 164.34 ns 164.68 ns]
Found 3 outliers among 25 measurements (12.00%)
  3 (12.00%) high severe


##### Lauf 3/3 Einheit=ids/tenant_ref_try_new_64b: <REPO>/target/release/deps/types_bench-dd2c91361cdf4c9e --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^ids/tenant_ref_try_new_64b$
Gnuplot not found, using plotters backend
Benchmarking ids/tenant_ref_try_new_64b
Benchmarking ids/tenant_ref_try_new_64b: Warming up for 500.00 ms
Benchmarking ids/tenant_ref_try_new_64b: Collecting 25 samples in estimated 1.5000 s (8.6M iterations)
Benchmarking ids/tenant_ref_try_new_64b: Analyzing
ids/tenant_ref_try_new_64b
                        time:   [7.2327 ns 7.4882 ns 7.6446 ns]


##### Lauf 3/3 Einheit=filter/and_eq_not_gt: <REPO>/target/release/deps/types_bench-dd2c91361cdf4c9e --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^filter/and_eq_not_gt$
Gnuplot not found, using plotters backend
Benchmarking filter/and_eq_not_gt
Benchmarking filter/and_eq_not_gt: Warming up for 500.00 ms
Benchmarking filter/and_eq_not_gt: Collecting 25 samples in estimated 1.5000 s (21M iterations)
Benchmarking filter/and_eq_not_gt: Analyzing
filter/and_eq_not_gt    time:   [70.453 ns 70.663 ns 70.980 ns]


##### Lauf 3/3 Einheit=budget/consume_then_available: <REPO>/target/release/deps/types_bench-dd2c91361cdf4c9e --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^budget/consume_then_available$
Gnuplot not found, using plotters backend
Benchmarking budget/consume_then_available
Benchmarking budget/consume_then_available: Warming up for 500.00 ms
Benchmarking budget/consume_then_available: Collecting 25 samples in estimated 1.5000 s (31M iterations)
Benchmarking budget/consume_then_available: Analyzing
budget/consume_then_available
                        time:   [17.369 ns 17.408 ns 17.460 ns]
Found 1 outliers among 25 measurements (4.00%)
  1 (4.00%) high mild

```

## `bench__vector__acorn_vs_post_filter` - FAIL

3 Benchmarks x 3 Lauf/Laeufe (3 Einheiten, benchmark) | INVALID: Swap-I/O waehrend Messung (3 Seiten, erlaubt 0)

```

##### Lauf 1/3 Einheit=ACORN_Vs_PostFilter_Baseline/selectivity_50_percent: <REPO>/target/release/deps/acorn_vs_post_filter-b90e1f8d7b1f1b99 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^ACORN_Vs_PostFilter_Baseline/selectivity_50_percent$
Gnuplot not found, using plotters backend
Benchmarking ACORN_Vs_PostFilter_Baseline/selectivity_50_percent
Benchmarking ACORN_Vs_PostFilter_Baseline/selectivity_50_percent: Warming up for 500.00 ms
Benchmarking ACORN_Vs_PostFilter_Baseline/selectivity_50_percent: Collecting 25 samples in estimated 1.5062 s (37k iterations)
Benchmarking ACORN_Vs_PostFilter_Baseline/selectivity_50_percent: Analyzing
ACORN_Vs_PostFilter_Baseline/selectivity_50_percent
                        time:   [40.565 µs 40.659 µs 40.775 µs]
Found 3 outliers among 25 measurements (12.00%)
  2 (8.00%) high mild
  1 (4.00%) high severe


##### Lauf 1/3 Einheit=ACORN_Vs_PostFilter_Baseline/selectivity_10_percent: <REPO>/target/release/deps/acorn_vs_post_filter-b90e1f8d7b1f1b99 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^ACORN_Vs_PostFilter_Baseline/selectivity_10_percent$
Gnuplot not found, using plotters backend
Benchmarking ACORN_Vs_PostFilter_Baseline/selectivity_10_percent
Benchmarking ACORN_Vs_PostFilter_Baseline/selectivity_10_percent: Warming up for 500.00 ms
Benchmarking ACORN_Vs_PostFilter_Baseline/selectivity_10_percent: Collecting 25 samples in estimated 1.5015 s (163k iterations)
Benchmarking ACORN_Vs_PostFilter_Baseline/selectivity_10_percent: Analyzing
ACORN_Vs_PostFilter_Baseline/selectivity_10_percent
                        time:   [9.2012 µs 9.2053 µs 9.2099 µs]
Found 1 outliers among 25 measurements (4.00%)
  1 (4.00%) low mild


##### Lauf 1/3 Einheit=ACORN_Vs_PostFilter_Baseline/selectivity_01_percent: <REPO>/target/release/deps/acorn_vs_post_filter-b90e1f8d7b1f1b99 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^ACORN_Vs_PostFilter_Baseline/selectivity_01_percent$
Gnuplot not found, using plotters backend
Benchmarking ACORN_Vs_PostFilter_Baseline/selectivity_01_percent
Benchmarking ACORN_Vs_PostFilter_Baseline/selectivity_01_percent: Warming up for 500.00 ms
Benchmarking ACORN_Vs_PostFilter_Baseline/selectivity_01_percent: Collecting 25 samples in estimated 1.5011 s (396k iterations)
Benchmarking ACORN_Vs_PostFilter_Baseline/selectivity_01_percent: Analyzing
ACORN_Vs_PostFilter_Baseline/selectivity_01_percent
                        time:   [3.7788 µs 3.7831 µs 3.7879 µs]
Found 2 outliers among 25 measurements (8.00%)
  1 (4.00%) low mild
  1 (4.00%) high mild


##### Lauf 2/3 Einheit=ACORN_Vs_PostFilter_Baseline/selectivity_50_percent: <REPO>/target/release/deps/acorn_vs_post_filter-b90e1f8d7b1f1b99 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^ACORN_Vs_PostFilter_Baseline/selectivity_50_percent$
Gnuplot not found, using plotters backend
Benchmarking ACORN_Vs_PostFilter_Baseline/selectivity_50_percent
Benchmarking ACORN_Vs_PostFilter_Baseline/selectivity_50_percent: Warming up for 500.00 ms
Benchmarking ACORN_Vs_PostFilter_Baseline/selectivity_50_percent: Collecting 25 samples in estimated 1.5024 s (37k iterations)
Benchmarking ACORN_Vs_PostFilter_Baseline/selectivity_50_percent: Analyzing
ACORN_Vs_PostFilter_Baseline/selectivity_50_percent
                        time:   [40.266 µs 40.336 µs 40.410 µs]
Found 2 outliers among 25 measurements (8.00%)
  2 (8.00%) high severe


##### Lauf 2/3 Einheit=ACORN_Vs_PostFilter_Baseline/selectivity_10_percent: <REPO>/target/release/deps/acorn_vs_post_filter-b90e1f8d7b1f1b99 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^ACORN_Vs_PostFilter_Baseline/selectivity_10_percent$
Gnuplot not found, using plotters backend
Benchmarking ACORN_Vs_PostFilter_Baseline/selectivity_10_percent
Benchmarking ACORN_Vs_PostFilter_Baseline/selectivity_10_percent: Warming up for 500.00 ms
Benchmarking ACORN_Vs_PostFilter_Baseline/selectivity_10_percent: Collecting 25 samples in estimated 1.5029 s (164k iterations)
Benchmarking ACORN_Vs_PostFilter_Baseline/selectivity_10_percent: Analyzing
ACORN_Vs_PostFilter_Baseline/selectivity_10_percent
                        time:   [9.1960 µs 9.2082 µs 9.2241 µs]


##### Lauf 2/3 Einheit=ACORN_Vs_PostFilter_Baseline/selectivity_01_percent: <REPO>/target/release/deps/acorn_vs_post_filter-b90e1f8d7b1f1b99 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^ACORN_Vs_PostFilter_Baseline/selectivity_01_percent$
Gnuplot not found, using plotters backend
Benchmarking ACORN_Vs_PostFilter_Baseline/selectivity_01_percent
Benchmarking ACORN_Vs_PostFilter_Baseline/selectivity_01_percent: Warming up for 500.00 ms
Benchmarking ACORN_Vs_PostFilter_Baseline/selectivity_01_percent: Collecting 25 samples in estimated 1.5001 s (397k iterations)
Benchmarking ACORN_Vs_PostFilter_Baseline/selectivity_01_percent: Analyzing
ACORN_Vs_PostFilter_Baseline/selectivity_01_percent
                        time:   [3.7829 µs 3.7875 µs 3.7926 µs]
Found 2 outliers among 25 measurements (8.00%)
  1 (4.00%) high mild
  1 (4.00%) high severe


##### Lauf 3/3 Einheit=ACORN_Vs_PostFilter_Baseline/selectivity_50_percent: <REPO>/target/release/deps/acorn_vs_post_filter-b90e1f8d7b1f1b99 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^ACORN_Vs_PostFilter_Baseline/selectivity_50_percent$
Gnuplot not found, using plotters backend
Benchmarking ACORN_Vs_PostFilter_Baseline/selectivity_50_percent
Benchmarking ACORN_Vs_PostFilter_Baseline/selectivity_50_percent: Warming up for 500.00 ms
Benchmarking ACORN_Vs_PostFilter_Baseline/selectivity_50_percent: Collecting 25 samples in estimated 1.5064 s (37k iterations)
Benchmarking ACORN_Vs_PostFilter_Baseline/selectivity_50_percent: Analyzing
ACORN_Vs_PostFilter_Baseline/selectivity_50_percent
                        time:   [40.643 µs 40.705 µs 40.778 µs]
Found 4 outliers among 25 measurements (16.00%)
  1 (4.00%) low mild
  1 (4.00%) high mild
  2 (8.00%) high severe


##### Lauf 3/3 Einheit=ACORN_Vs_PostFilter_Baseline/selectivity_10_percent: <REPO>/target/release/deps/acorn_vs_post_filter-b90e1f8d7b1f1b99 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^ACORN_Vs_PostFilter_Baseline/selectivity_10_percent$
Gnuplot not found, using plotters backend
Benchmarking ACORN_Vs_PostFilter_Baseline/selectivity_10_percent
Benchmarking ACORN_Vs_PostFilter_Baseline/selectivity_10_percent: Warming up for 500.00 ms
Benchmarking ACORN_Vs_PostFilter_Baseline/selectivity_10_percent: Collecting 25 samples in estimated 1.5008 s (162k iterations)
Benchmarking ACORN_Vs_PostFilter_Baseline/selectivity_10_percent: Analyzing
ACORN_Vs_PostFilter_Baseline/selectivity_10_percent
                        time:   [9.2036 µs 9.2155 µs 9.2308 µs]
Found 2 outliers among 25 measurements (8.00%)
  1 (4.00%) high mild
  1 (4.00%) high severe


##### Lauf 3/3 Einheit=ACORN_Vs_PostFilter_Baseline/selectivity_01_percent: <REPO>/target/release/deps/acorn_vs_post_filter-b90e1f8d7b1f1b99 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^ACORN_Vs_PostFilter_Baseline/selectivity_01_percent$
Gnuplot not found, using plotters backend
Benchmarking ACORN_Vs_PostFilter_Baseline/selectivity_01_percent
Benchmarking ACORN_Vs_PostFilter_Baseline/selectivity_01_percent: Warming up for 500.00 ms
Benchmarking ACORN_Vs_PostFilter_Baseline/selectivity_01_percent: Collecting 25 samples in estimated 1.5003 s (396k iterations)
Benchmarking ACORN_Vs_PostFilter_Baseline/selectivity_01_percent: Analyzing
ACORN_Vs_PostFilter_Baseline/selectivity_01_percent
                        time:   [3.7816 µs 3.7854 µs 3.7899 µs]
Found 1 outliers among 25 measurements (4.00%)
  1 (4.00%) high severe

```

## `bench__vector__distance_bench` - FAIL

48 Benchmarks x 3 Lauf/Laeufe (48 Einheiten, benchmark) | INVALID: Swap-I/O waehrend Messung (16 Seiten, erlaubt 0)

```
                        time:   [107.33 ns 107.52 ns 107.71 ns]
                        thrpt:  [7.1305 Gelem/s 7.1430 Gelem/s 7.1554 Gelem/s]
Found 1 outliers among 25 measurements (4.00%)
  1 (4.00%) low mild


##### Lauf 3/3 Einheit=Distances/dim_768/simd_auto/dot_product: <REPO>/target/release/deps/distance_bench-4719aa6c4aa63c8b --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^Distances/dim_768/simd_auto/dot_product$
Gnuplot not found, using plotters backend
distance benchmark SIMD auto-dispatch target: Avx2
Benchmarking Distances/dim_768/simd_auto/dot_product
Benchmarking Distances/dim_768/simd_auto/dot_product: Warming up for 500.00 ms
Benchmarking Distances/dim_768/simd_auto/dot_product: Collecting 25 samples in estimated 1.5000 s (14M iterations)
Benchmarking Distances/dim_768/simd_auto/dot_product: Analyzing
Distances/dim_768/simd_auto/dot_product
                        time:   [109.87 ns 110.00 ns 110.13 ns]
                        thrpt:  [6.9739 Gelem/s 6.9819 Gelem/s 6.9901 Gelem/s]


##### Lauf 3/3 Einheit=Distances/dim_768/simd_scalar/dot_product: <REPO>/target/release/deps/distance_bench-4719aa6c4aa63c8b --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^Distances/dim_768/simd_scalar/dot_product$
Gnuplot not found, using plotters backend
distance benchmark SIMD auto-dispatch target: Avx2
Benchmarking Distances/dim_768/simd_scalar/dot_product
Benchmarking Distances/dim_768/simd_scalar/dot_product: Warming up for 500.00 ms
Benchmarking Distances/dim_768/simd_scalar/dot_product: Collecting 25 samples in estimated 1.5000 s (5.1M iterations)
Benchmarking Distances/dim_768/simd_scalar/dot_product: Analyzing
Distances/dim_768/simd_scalar/dot_product
                        time:   [292.48 ns 292.70 ns 292.97 ns]
                        thrpt:  [2.6214 Gelem/s 2.6239 Gelem/s 2.6258 Gelem/s]
Found 2 outliers among 25 measurements (8.00%)
  2 (8.00%) high mild


##### Lauf 3/3 Einheit=Distances/dim_1536/vector_public/cosine: <REPO>/target/release/deps/distance_bench-4719aa6c4aa63c8b --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^Distances/dim_1536/vector_public/cosine$
Gnuplot not found, using plotters backend
distance benchmark SIMD auto-dispatch target: Avx2
Benchmarking Distances/dim_1536/vector_public/cosine
Benchmarking Distances/dim_1536/vector_public/cosine: Warming up for 500.00 ms
Benchmarking Distances/dim_1536/vector_public/cosine: Collecting 25 samples in estimated 1.5010 s (500k iterations)
Benchmarking Distances/dim_1536/vector_public/cosine: Analyzing
Distances/dim_1536/vector_public/cosine
                        time:   [2.9920 µs 2.9950 µs 3.0005 µs]
                        thrpt:  [511.91 Melem/s 512.85 Melem/s 513.36 Melem/s]
Found 5 outliers among 25 measurements (20.00%)
  1 (4.00%) low mild
  4 (16.00%) high severe


##### Lauf 3/3 Einheit=Distances/dim_1536/vector_trusted/cosine: <REPO>/target/release/deps/distance_bench-4719aa6c4aa63c8b --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^Distances/dim_1536/vector_trusted/cosine$
Gnuplot not found, using plotters backend
distance benchmark SIMD auto-dispatch target: Avx2
Benchmarking Distances/dim_1536/vector_trusted/cosine
Benchmarking Distances/dim_1536/vector_trusted/cosine: Warming up for 500.00 ms
Benchmarking Distances/dim_1536/vector_trusted/cosine: Collecting 25 samples in estimated 1.5000 s (4.7M iterations)
Benchmarking Distances/dim_1536/vector_trusted/cosine: Analyzing
Distances/dim_1536/vector_trusted/cosine
                        time:   [317.65 ns 318.00 ns 318.44 ns]
                        thrpt:  [4.8235 Gelem/s 4.8302 Gelem/s 4.8355 Gelem/s]
Found 2 outliers among 25 measurements (8.00%)
  1 (4.00%) high mild
  1 (4.00%) high severe


##### Lauf 3/3 Einheit=Distances/dim_1536/simd_auto/cosine: <REPO>/target/release/deps/distance_bench-4719aa6c4aa63c8b --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^Distances/dim_1536/simd_auto/cosine$
Gnuplot not found, using plotters backend
distance benchmark SIMD auto-dispatch target: Avx2
Benchmarking Distances/dim_1536/simd_auto/cosine
Benchmarking Distances/dim_1536/simd_auto/cosine: Warming up for 500.00 ms
Benchmarking Distances/dim_1536/simd_auto/cosine: Collecting 25 samples in estimated 1.5000 s (4.7M iterations)
Benchmarking Distances/dim_1536/simd_auto/cosine: Analyzing
Distances/dim_1536/simd_auto/cosine
                        time:   [317.95 ns 318.42 ns 318.97 ns]
                        thrpt:  [4.8156 Gelem/s 4.8238 Gelem/s 4.8310 Gelem/s]
Found 1 outliers among 25 measurements (4.00%)
  1 (4.00%) high severe


##### Lauf 3/3 Einheit=Distances/dim_1536/simd_scalar/cosine: <REPO>/target/release/deps/distance_bench-4719aa6c4aa63c8b --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^Distances/dim_1536/simd_scalar/cosine$
Gnuplot not found, using plotters backend
distance benchmark SIMD auto-dispatch target: Avx2
Benchmarking Distances/dim_1536/simd_scalar/cosine
Benchmarking Distances/dim_1536/simd_scalar/cosine: Warming up for 500.00 ms
Benchmarking Distances/dim_1536/simd_scalar/cosine: Collecting 25 samples in estimated 1.5003 s (900k iterations)
Benchmarking Distances/dim_1536/simd_scalar/cosine: Analyzing
Distances/dim_1536/simd_scalar/cosine
                        time:   [1.6618 µs 1.6640 µs 1.6675 µs]
                        thrpt:  [921.12 Melem/s 923.06 Melem/s 924.27 Melem/s]
Found 1 outliers among 25 measurements (4.00%)
  1 (4.00%) high severe


##### Lauf 3/3 Einheit=Distances/dim_1536/vector_public/euclidean: <REPO>/target/release/deps/distance_bench-4719aa6c4aa63c8b --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^Distances/dim_1536/vector_public/euclidean$
Gnuplot not found, using plotters backend
distance benchmark SIMD auto-dispatch target: Avx2
Benchmarking Distances/dim_1536/vector_public/euclidean
Benchmarking Distances/dim_1536/vector_public/euclidean: Warming up for 500.00 ms
Benchmarking Distances/dim_1536/vector_public/euclidean: Collecting 25 samples in estimated 1.5005 s (517k iterations)
Benchmarking Distances/dim_1536/vector_public/euclidean: Analyzing
Distances/dim_1536/vector_public/euclidean
                        time:   [2.8915 µs 2.8958 µs 2.9016 µs]
                        thrpt:  [529.36 Melem/s 530.42 Melem/s 531.21 Melem/s]
Found 2 outliers among 25 measurements (8.00%)
  2 (8.00%) high severe


##### Lauf 3/3 Einheit=Distances/dim_1536/vector_trusted/euclidean: <REPO>/target/release/deps/distance_bench-4719aa6c4aa63c8b --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^Distances/dim_1536/vector_trusted/euclidean$
Gnuplot not found, using plotters backend
distance benchmark SIMD auto-dispatch target: Avx2
Benchmarking Distances/dim_1536/vector_trusted/euclidean
Benchmarking Distances/dim_1536/vector_trusted/euclidean: Warming up for 500.00 ms
Benchmarking Distances/dim_1536/vector_trusted/euclidean: Collecting 25 samples in estimated 1.5000 s (7.2M iterations)
Benchmarking Distances/dim_1536/vector_trusted/euclidean: Analyzing
Distances/dim_1536/vector_trusted/euclidean
                        time:   [208.04 ns 208.23 ns 208.41 ns]
                        thrpt:  [7.3702 Gelem/s 7.3765 Gelem/s 7.3834 Gelem/s]
Found 1 outliers among 25 measurements (4.00%)
  1 (4.00%) high severe


##### Lauf 3/3 Einheit=Distances/dim_1536/simd_auto/euclidean: <REPO>/target/release/deps/distance_bench-4719aa6c4aa63c8b --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^Distances/dim_1536/simd_auto/euclidean$
Gnuplot not found, using plotters backend
distance benchmark SIMD auto-dispatch target: Avx2
Benchmarking Distances/dim_1536/simd_auto/euclidean
Benchmarking Distances/dim_1536/simd_auto/euclidean: Warming up for 500.00 ms
Benchmarking Distances/dim_1536/simd_auto/euclidean: Collecting 25 samples in estimated 1.5000 s (6.9M iterations)
Benchmarking Distances/dim_1536/simd_auto/euclidean: Analyzing
Distances/dim_1536/simd_auto/euclidean
                        time:   [216.62 ns 217.01 ns 217.44 ns]
                        thrpt:  [7.0639 Gelem/s 7.0779 Gelem/s 7.0908 Gelem/s]


##### Lauf 3/3 Einheit=Distances/dim_1536/simd_scalar/euclidean: <REPO>/target/release/deps/distance_bench-4719aa6c4aa63c8b --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^Distances/dim_1536/simd_scalar/euclidean$
Gnuplot not found, using plotters backend
distance benchmark SIMD auto-dispatch target: Avx2
Benchmarking Distances/dim_1536/simd_scalar/euclidean
Benchmarking Distances/dim_1536/simd_scalar/euclidean: Warming up for 500.00 ms
Benchmarking Distances/dim_1536/simd_scalar/euclidean: Collecting 25 samples in estimated 1.5001 s (2.6M iterations)
Benchmarking Distances/dim_1536/simd_scalar/euclidean: Analyzing
Distances/dim_1536/simd_scalar/euclidean
                        time:   [572.79 ns 573.19 ns 573.59 ns]
                        thrpt:  [2.6779 Gelem/s 2.6797 Gelem/s 2.6816 Gelem/s]
Found 1 outliers among 25 measurements (4.00%)
  1 (4.00%) high severe


##### Lauf 3/3 Einheit=Distances/dim_1536/vector_public/dot_product: <REPO>/target/release/deps/distance_bench-4719aa6c4aa63c8b --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^Distances/dim_1536/vector_public/dot_product$
Gnuplot not found, using plotters backend
distance benchmark SIMD auto-dispatch target: Avx2
Benchmarking Distances/dim_1536/vector_public/dot_product
Benchmarking Distances/dim_1536/vector_public/dot_product: Warming up for 500.00 ms
Benchmarking Distances/dim_1536/vector_public/dot_product: Collecting 25 samples in estimated 1.5001 s (516k iterations)
Benchmarking Distances/dim_1536/vector_public/dot_product: Analyzing
Distances/dim_1536/vector_public/dot_product
                        time:   [2.8820 µs 2.8846 µs 2.8886 µs]
                        thrpt:  [531.75 Melem/s 532.48 Melem/s 532.97 Melem/s]
Found 2 outliers among 25 measurements (8.00%)
  2 (8.00%) high severe


##### Lauf 3/3 Einheit=Distances/dim_1536/vector_trusted/dot_product: <REPO>/target/release/deps/distance_bench-4719aa6c4aa63c8b --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^Distances/dim_1536/vector_trusted/dot_product$
Gnuplot not found, using plotters backend
distance benchmark SIMD auto-dispatch target: Avx2
Benchmarking Distances/dim_1536/vector_trusted/dot_product
Benchmarking Distances/dim_1536/vector_trusted/dot_product: Warming up for 500.00 ms
Benchmarking Distances/dim_1536/vector_trusted/dot_product: Collecting 25 samples in estimated 1.5001 s (7.2M iterations)
Benchmarking Distances/dim_1536/vector_trusted/dot_product: Analyzing
Distances/dim_1536/vector_trusted/dot_product
                        time:   [207.02 ns 207.21 ns 207.47 ns]
                        thrpt:  [7.4034 Gelem/s 7.4126 Gelem/s 7.4196 Gelem/s]
Found 2 outliers among 25 measurements (8.00%)
  2 (8.00%) high severe


##### Lauf 3/3 Einheit=Distances/dim_1536/simd_auto/dot_product: <REPO>/target/release/deps/distance_bench-4719aa6c4aa63c8b --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^Distances/dim_1536/simd_auto/dot_product$
Gnuplot not found, using plotters backend
distance benchmark SIMD auto-dispatch target: Avx2
Benchmarking Distances/dim_1536/simd_auto/dot_product
Benchmarking Distances/dim_1536/simd_auto/dot_product: Warming up for 500.00 ms
Benchmarking Distances/dim_1536/simd_auto/dot_product: Collecting 25 samples in estimated 1.5000 s (7.1M iterations)
Benchmarking Distances/dim_1536/simd_auto/dot_product: Analyzing
Distances/dim_1536/simd_auto/dot_product
                        time:   [212.06 ns 212.42 ns 212.82 ns]
                        thrpt:  [7.2174 Gelem/s 7.2311 Gelem/s 7.2434 Gelem/s]
Found 1 outliers among 25 measurements (4.00%)
  1 (4.00%) high mild


##### Lauf 3/3 Einheit=Distances/dim_1536/simd_scalar/dot_product: <REPO>/target/release/deps/distance_bench-4719aa6c4aa63c8b --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^Distances/dim_1536/simd_scalar/dot_product$
Gnuplot not found, using plotters backend
distance benchmark SIMD auto-dispatch target: Avx2
Benchmarking Distances/dim_1536/simd_scalar/dot_product
Benchmarking Distances/dim_1536/simd_scalar/dot_product: Warming up for 500.00 ms
Benchmarking Distances/dim_1536/simd_scalar/dot_product: Collecting 25 samples in estimated 1.5000 s (2.6M iterations)
Benchmarking Distances/dim_1536/simd_scalar/dot_product: Analyzing
Distances/dim_1536/simd_scalar/dot_product
                        time:   [569.23 ns 569.81 ns 570.46 ns]
                        thrpt:  [2.6926 Gelem/s 2.6956 Gelem/s 2.6984 Gelem/s]
Found 2 outliers among 25 measurements (8.00%)
  1 (4.00%) low mild
  1 (4.00%) high mild

```

## `bench__vector__distance_nan_impact_bench` - FAIL

2 Benchmarks x 3 Lauf/Laeufe (2 Einheiten, benchmark) | INVALID: Swap-I/O waehrend Messung (1 Seiten, erlaubt 0)

```

##### Lauf 1/3 Einheit=distance_nan_impact/compute_distance_validated_nan_scan: <REPO>/target/release/deps/distance_nan_impact_bench-662cce1393bc8859 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^distance_nan_impact/compute_distance_validated_nan_scan$
Gnuplot not found, using plotters backend
Benchmarking distance_nan_impact/compute_distance_validated_nan_scan
Benchmarking distance_nan_impact/compute_distance_validated_nan_scan: Warming up for 500.00 ms
Benchmarking distance_nan_impact/compute_distance_validated_nan_scan: Collecting 25 samples in estimated 1.5000 s (962k iterations)
Benchmarking distance_nan_impact/compute_distance_validated_nan_scan: Analyzing
distance_nan_impact/compute_distance_validated_nan_scan
                        time:   [1.5516 µs 1.5540 µs 1.5566 µs]


##### Lauf 1/3 Einheit=distance_nan_impact/compute_distance_trusted_no_nan_scan: <REPO>/target/release/deps/distance_nan_impact_bench-662cce1393bc8859 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^distance_nan_impact/compute_distance_trusted_no_nan_scan$
Gnuplot not found, using plotters backend
Benchmarking distance_nan_impact/compute_distance_trusted_no_nan_scan
Benchmarking distance_nan_impact/compute_distance_trusted_no_nan_scan: Warming up for 500.00 ms
Benchmarking distance_nan_impact/compute_distance_trusted_no_nan_scan: Collecting 25 samples in estimated 1.5000 s (7.3M iterations)
Benchmarking distance_nan_impact/compute_distance_trusted_no_nan_scan: Analyzing
distance_nan_impact/compute_distance_trusted_no_nan_scan
                        time:   [204.06 ns 204.25 ns 204.49 ns]
Found 1 outliers among 25 measurements (4.00%)
  1 (4.00%) high severe


##### Lauf 2/3 Einheit=distance_nan_impact/compute_distance_validated_nan_scan: <REPO>/target/release/deps/distance_nan_impact_bench-662cce1393bc8859 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^distance_nan_impact/compute_distance_validated_nan_scan$
Gnuplot not found, using plotters backend
Benchmarking distance_nan_impact/compute_distance_validated_nan_scan
Benchmarking distance_nan_impact/compute_distance_validated_nan_scan: Warming up for 500.00 ms
Benchmarking distance_nan_impact/compute_distance_validated_nan_scan: Collecting 25 samples in estimated 1.5001 s (965k iterations)
Benchmarking distance_nan_impact/compute_distance_validated_nan_scan: Analyzing
distance_nan_impact/compute_distance_validated_nan_scan
                        time:   [1.5508 µs 1.5521 µs 1.5537 µs]
Found 2 outliers among 25 measurements (8.00%)
  1 (4.00%) high mild
  1 (4.00%) high severe


##### Lauf 2/3 Einheit=distance_nan_impact/compute_distance_trusted_no_nan_scan: <REPO>/target/release/deps/distance_nan_impact_bench-662cce1393bc8859 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^distance_nan_impact/compute_distance_trusted_no_nan_scan$
Gnuplot not found, using plotters backend
Benchmarking distance_nan_impact/compute_distance_trusted_no_nan_scan
Benchmarking distance_nan_impact/compute_distance_trusted_no_nan_scan: Warming up for 500.00 ms
Benchmarking distance_nan_impact/compute_distance_trusted_no_nan_scan: Collecting 25 samples in estimated 1.5000 s (7.3M iterations)
Benchmarking distance_nan_impact/compute_distance_trusted_no_nan_scan: Analyzing
distance_nan_impact/compute_distance_trusted_no_nan_scan
                        time:   [213.76 ns 272.59 ns 364.21 ns]
Found 6 outliers among 25 measurements (24.00%)
  1 (4.00%) high mild
  5 (20.00%) high severe


##### Lauf 3/3 Einheit=distance_nan_impact/compute_distance_validated_nan_scan: <REPO>/target/release/deps/distance_nan_impact_bench-662cce1393bc8859 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^distance_nan_impact/compute_distance_validated_nan_scan$
Gnuplot not found, using plotters backend
Benchmarking distance_nan_impact/compute_distance_validated_nan_scan
Benchmarking distance_nan_impact/compute_distance_validated_nan_scan: Warming up for 500.00 ms
Benchmarking distance_nan_impact/compute_distance_validated_nan_scan: Collecting 25 samples in estimated 1.5001 s (962k iterations)
Benchmarking distance_nan_impact/compute_distance_validated_nan_scan: Analyzing
distance_nan_impact/compute_distance_validated_nan_scan
                        time:   [1.5521 µs 1.5542 µs 1.5566 µs]
Found 3 outliers among 25 measurements (12.00%)
  2 (8.00%) high mild
  1 (4.00%) high severe


##### Lauf 3/3 Einheit=distance_nan_impact/compute_distance_trusted_no_nan_scan: <REPO>/target/release/deps/distance_nan_impact_bench-662cce1393bc8859 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot ^distance_nan_impact/compute_distance_trusted_no_nan_scan$
Gnuplot not found, using plotters backend
Benchmarking distance_nan_impact/compute_distance_trusted_no_nan_scan
Benchmarking distance_nan_impact/compute_distance_trusted_no_nan_scan: Warming up for 500.00 ms
Benchmarking distance_nan_impact/compute_distance_trusted_no_nan_scan: Collecting 25 samples in estimated 1.5000 s (7.3M iterations)
Benchmarking distance_nan_impact/compute_distance_trusted_no_nan_scan: Analyzing
distance_nan_impact/compute_distance_trusted_no_nan_scan
                        time:   [204.23 ns 204.41 ns 204.65 ns]
Found 4 outliers among 25 measurements (16.00%)
  3 (12.00%) high mild
  1 (4.00%) high severe

```

## `bench__vector__hnsw_bench` - FAIL

5 Benchmarks x 3 Lauf/Laeufe (1 Einheiten, benchmark) | INVALID: Swap-I/O waehrend Messung (18 Seiten, erlaubt 0)

```

##### Lauf 1/3 Einheit=ALL: <REPO>/target/release/deps/hnsw_bench-af37642c3b7828a7 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot
Gnuplot not found, using plotters backend
Benchmarking vector_index/flat_sq8_k10/20000
Benchmarking vector_index/flat_sq8_k10/20000: Warming up for 500.00 ms
Benchmarking vector_index/flat_sq8_k10/20000: Collecting 30 samples in estimated 1.5395 s (930 iterations)
Benchmarking vector_index/flat_sq8_k10/20000: Analyzing
vector_index/flat_sq8_k10/20000
                        time:   [1.6560 ms 1.6618 ms 1.6668 ms]
Benchmarking vector_index/flat_20k_384_scratch/20000
Benchmarking vector_index/flat_20k_384_scratch/20000: Warming up for 500.00 ms
Benchmarking vector_index/flat_20k_384_scratch/20000: Collecting 30 samples in estimated 1.5212 s (930 iterations)
Benchmarking vector_index/flat_20k_384_scratch/20000: Analyzing
vector_index/flat_20k_384_scratch/20000
                        time:   [1.6341 ms 1.6377 ms 1.6411 ms]
Found 1 outliers among 30 measurements (3.33%)
  1 (3.33%) high severe
Benchmarking vector_index/flat_f32_exact_k10/20000
Benchmarking vector_index/flat_f32_exact_k10/20000: Warming up for 500.00 ms
Benchmarking vector_index/flat_f32_exact_k10/20000: Collecting 30 samples in estimated 2.6465 s (930 iterations)
Benchmarking vector_index/flat_f32_exact_k10/20000: Analyzing
vector_index/flat_f32_exact_k10/20000
                        time:   [2.8222 ms 2.8342 ms 2.8450 ms]
Benchmarking vector_index/hnsw_ef64_k10/20000
Benchmarking vector_index/hnsw_ef64_k10/20000: Warming up for 500.00 ms
Benchmarking vector_index/hnsw_ef64_k10/20000: Collecting 30 samples in estimated 1.6950 s (1860 iterations)
Benchmarking vector_index/hnsw_ef64_k10/20000: Analyzing
vector_index/hnsw_ef64_k10/20000
                        time:   [887.05 µs 890.85 µs 894.28 µs]
Found 2 outliers among 30 measurements (6.67%)
  1 (3.33%) low mild
  1 (3.33%) high mild
Benchmarking vector_index/filtered_1pct_k10/20000
Benchmarking vector_index/filtered_1pct_k10/20000: Warming up for 500.00 ms
Benchmarking vector_index/filtered_1pct_k10/20000: Collecting 30 samples in estimated 1.6997 s (3720 iterations)
Benchmarking vector_index/filtered_1pct_k10/20000: Analyzing
vector_index/filtered_1pct_k10/20000
                        time:   [456.65 µs 457.70 µs 459.03 µs]
Found 4 outliers among 30 measurements (13.33%)
  3 (10.00%) high mild
  1 (3.33%) high severe


##### Lauf 2/3 Einheit=ALL: <REPO>/target/release/deps/hnsw_bench-af37642c3b7828a7 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot
Gnuplot not found, using plotters backend
Benchmarking vector_index/flat_sq8_k10/20000
Benchmarking vector_index/flat_sq8_k10/20000: Warming up for 500.00 ms
Benchmarking vector_index/flat_sq8_k10/20000: Collecting 30 samples in estimated 1.5415 s (930 iterations)
Benchmarking vector_index/flat_sq8_k10/20000: Analyzing
vector_index/flat_sq8_k10/20000
                        time:   [1.6554 ms 1.6589 ms 1.6622 ms]
Benchmarking vector_index/flat_20k_384_scratch/20000
Benchmarking vector_index/flat_20k_384_scratch/20000: Warming up for 500.00 ms
Benchmarking vector_index/flat_20k_384_scratch/20000: Collecting 30 samples in estimated 1.5185 s (930 iterations)
Benchmarking vector_index/flat_20k_384_scratch/20000: Analyzing
vector_index/flat_20k_384_scratch/20000
                        time:   [1.6287 ms 1.6309 ms 1.6335 ms]
Found 2 outliers among 30 measurements (6.67%)
  2 (6.67%) high mild
Benchmarking vector_index/flat_f32_exact_k10/20000
Benchmarking vector_index/flat_f32_exact_k10/20000: Warming up for 500.00 ms
Benchmarking vector_index/flat_f32_exact_k10/20000: Collecting 30 samples in estimated 2.6365 s (930 iterations)
Benchmarking vector_index/flat_f32_exact_k10/20000: Analyzing
vector_index/flat_f32_exact_k10/20000
                        time:   [2.8224 ms 2.8312 ms 2.8415 ms]
Found 8 outliers among 30 measurements (26.67%)
  5 (16.67%) low mild
  2 (6.67%) high mild
  1 (3.33%) high severe
Benchmarking vector_index/hnsw_ef64_k10/20000
Benchmarking vector_index/hnsw_ef64_k10/20000: Warming up for 500.00 ms
Benchmarking vector_index/hnsw_ef64_k10/20000: Collecting 30 samples in estimated 1.6900 s (1860 iterations)
Benchmarking vector_index/hnsw_ef64_k10/20000: Analyzing
vector_index/hnsw_ef64_k10/20000
                        time:   [895.00 µs 898.04 µs 901.03 µs]
Found 3 outliers among 30 measurements (10.00%)
  2 (6.67%) low mild
  1 (3.33%) high mild
Benchmarking vector_index/filtered_1pct_k10/20000
Benchmarking vector_index/filtered_1pct_k10/20000: Warming up for 500.00 ms
Benchmarking vector_index/filtered_1pct_k10/20000: Collecting 30 samples in estimated 1.6991 s (3720 iterations)
Benchmarking vector_index/filtered_1pct_k10/20000: Analyzing
vector_index/filtered_1pct_k10/20000
                        time:   [457.83 µs 458.78 µs 459.66 µs]
Found 1 outliers among 30 measurements (3.33%)
  1 (3.33%) high mild


##### Lauf 3/3 Einheit=ALL: <REPO>/target/release/deps/hnsw_bench-af37642c3b7828a7 --bench --warm-up-time 0.5 --measurement-time 1.5 --sample-size 25 --noplot
Gnuplot not found, using plotters backend
Benchmarking vector_index/flat_sq8_k10/20000
Benchmarking vector_index/flat_sq8_k10/20000: Warming up for 500.00 ms
Benchmarking vector_index/flat_sq8_k10/20000: Collecting 30 samples in estimated 1.5423 s (930 iterations)
Benchmarking vector_index/flat_sq8_k10/20000: Analyzing
vector_index/flat_sq8_k10/20000
                        time:   [1.6621 ms 1.6659 ms 1.6690 ms]
Found 3 outliers among 30 measurements (10.00%)
  3 (10.00%) low mild
Benchmarking vector_index/flat_20k_384_scratch/20000
Benchmarking vector_index/flat_20k_384_scratch/20000: Warming up for 500.00 ms
Benchmarking vector_index/flat_20k_384_scratch/20000: Collecting 30 samples in estimated 1.5174 s (930 iterations)
Benchmarking vector_index/flat_20k_384_scratch/20000: Analyzing
vector_index/flat_20k_384_scratch/20000
                        time:   [1.6260 ms 1.6274 ms 1.6290 ms]
Found 3 outliers among 30 measurements (10.00%)
  2 (6.67%) high mild
  1 (3.33%) high severe
Benchmarking vector_index/flat_f32_exact_k10/20000
Benchmarking vector_index/flat_f32_exact_k10/20000: Warming up for 500.00 ms
Benchmarking vector_index/flat_f32_exact_k10/20000: Collecting 30 samples in estimated 2.6536 s (930 iterations)
Benchmarking vector_index/flat_f32_exact_k10/20000: Analyzing
vector_index/flat_f32_exact_k10/20000
                        time:   [2.8146 ms 2.8272 ms 2.8388 ms]
Benchmarking vector_index/hnsw_ef64_k10/20000
Benchmarking vector_index/hnsw_ef64_k10/20000: Warming up for 500.00 ms
Benchmarking vector_index/hnsw_ef64_k10/20000: Collecting 30 samples in estimated 1.6781 s (1860 iterations)
Benchmarking vector_index/hnsw_ef64_k10/20000: Analyzing
vector_index/hnsw_ef64_k10/20000
                        time:   [883.37 µs 887.95 µs 892.29 µs]
Benchmarking vector_index/filtered_1pct_k10/20000
Benchmarking vector_index/filtered_1pct_k10/20000: Warming up for 500.00 ms
Benchmarking vector_index/filtered_1pct_k10/20000: Collecting 30 samples in estimated 1.6975 s (3720 iterations)
Benchmarking vector_index/filtered_1pct_k10/20000: Analyzing
vector_index/filtered_1pct_k10/20000
                        time:   [457.23 µs 458.03 µs 458.80 µs]
Found 2 outliers among 30 measurements (6.67%)
  2 (6.67%) high mild

```

