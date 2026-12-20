# Fehlerauszuege (letzte 200 Zeilen je nicht gruenem Schritt)

## `harness_ann_synthetisch` - FAIL

last_je_cpu_vor=0.19 swap_mb_vor=2382 max_recall_at_10=0.9515 qps_at_recall_0_90=407.3 qps_at_recall_0_95=407.3 recall_at_10_ef_10=0.324 | INVALID: Swap-I/O waehrend Messung (1 Seiten, erlaubt 0)

```
$ <REPO>/target/release/contextra-bench --ann
# cwd=<REPO>/evidence/bench-live-harness/harness/work_ann wiederholungen=1 timeout=1800s speicherlimit=6.0GiB TMPDIR=<REPO>/evidence/bench-live-harness/tmp

=== Running ANN-Benchmark (Synthetic CI Version) ===
  HNSW-Aufbau: 76.05 s, Ergebnis Published, abgedeckt 20000

ANN Synthetic Benchmark Summary:
  Dataset          : synthetic-20k-128d
  Vectors          : 20000 (128d)
  Max Recall@10    : 0.9515
  QPS at Recall 0.90: 407.3
  QPS at Recall 0.95: 407.3
  Recall 0.99 nicht erreicht
  Recall at 10 ef 10 : 0.3240
  QPS ef 10 : 4684.4
  Recall at 10 ef 50 : 0.5395
  QPS ef 50 : 2307.1
  Recall at 10 ef 100 : 0.7210
  QPS ef 100 : 1285.8
  Recall at 10 ef 200 : 0.8745
  QPS ef 200 : 711.9
  Recall at 10 ef 400 : 0.9515
  QPS ef 400 : 407.3
  P50 Latency      : 0.769 ms
  P99 Latency      : 2.529 ms

Expected Baseline Thresholds:
  - BEIR NFCorpus : NDCG@10 >= 0.25 (BM25 Baseline: ~0.32)
  - ANN synthetic : Recall@10 >= 0.95, QPS >= 500
```

## `harness_scale__30000` - FAIL

3 Intervalle, erreicht=30000 | Recall@10 fehlt oder unter 0.9 bei [(30000, 0.755)]

```
$ <REPO>/target/release/scale-100k --docs 30000 --step 10000 --dim 128 --seed 42 --out <REPO>/evidence/bench-live-harness/harness/scale__30000.json
# cwd=<REPO>/evidence/bench-live-harness/harness/work_scale__30000 wiederholungen=1 timeout=7200s speicherlimit=6.0GiB TMPDIR=<REPO>/evidence/bench-live-harness/tmp

[10000/30000 docs] Insert: 351.0 docs/s | Search p50: 943698 ns, p95: 996177 ns, p99: 1102657 ns | RSS: 37 MB | settle 0s (ok) | hybrid p50: 2042568 ns, p99: 2478404 ns | recall@10 1.000
[20000/30000 docs] Insert: 436.8 docs/s | Search p50: 1702270 ns, p95: 1779594 ns, p99: 1834237 ns | RSS: 83 MB | settle 62s (ok) | hybrid p50: 4242149 ns, p99: 4759819 ns | recall@10 1.000
[30000/30000 docs] Insert: 449.5 docs/s | Search p50: 2496518 ns, p95: 2606945 ns, p99: 2743131 ns | RSS: 130 MB | settle 109s (ok) | hybrid p50: 5490588 ns, p99: 6259779 ns | recall@10 0.755
Erase: 100 Dokumente | gesamt 137905 ms | p50 1377.0 ms | p99 1642.2 ms | RSS 133 -> Spitze 379 -> 379 MiB
Reopen: open 431.0 ms (Engine::open 430.9, collection 0.0; 0 Frames, 99 Segmente) | erste Anfrage 3.7 ms | 10 Treffer | recall@10 1.000
Benchmark completed successfully. Output written to `<REPO>/evidence/bench-live-harness/harness/scale__30000.json`.
```

## `harness_r1_measure` - FAIL

r1 docs=10000 wal_rest=0B cold=0.328s (open=322.252ms) wa=6.013x pss_anon=56.645MiB p95=3.565ms recall=1.0 | INVALID: Swap-I/O waehrend Messung (12 Seiten, erlaubt 0)

```
$ <REPO>/target/release/r1-measure --phase all --docs 10000 --queries 500 --data-dir <REPO>/evidence/bench-live-harness/harness/work_r1_clean --out <REPO>/evidence/bench-live-harness/harness/r1_measure.json --stufen
# cwd=<REPO> wiederholungen=1 timeout=7200s speicherlimit=6.0GiB TMPDIR=<REPO>/evidence/bench-live-harness/tmp

build: 10000/10000 Chunks
build fertig in 27.9 s, RSS nach Ingest 50.0 MiB, Start mit WAL-Rest: false
R1 bestätigt: false | Host: 8 CPUs, 10120436 KiB RAM, fs Some("ext4")
Start mit WAL-Rest: false (0 Bytes auf der Platte), Abfragen: 500
rss_nach_oeffnen                   62.750 MiB    (Pflicht 1024, Ziel 512) → Ungeprüft auf R1
rss_nach_ingest                    50.012 MiB    (Pflicht 1024, Ziel 512) → Ungeprüft auf R1
rss_nach_abfragen                  64.230 MiB    (Pflicht 1024, Ziel 512) → Ungeprüft auf R1
rss_spitze_vmhwm                   65.477 MiB    (Pflicht 1024, Ziel 512) → Ungeprüft auf R1
kaltstart_bis_erste_suche           0.328 s      (Pflicht 5, Ziel 2) → Ungeprüft auf R1
oeffnen_ms                        322.252 ms     (Pflicht 5000, Ziel 1500) → Ungeprüft auf R1
oeffnen_engine_ms                 322.226 ms     (Pflicht 5000, Ziel 1500) → Ungeprüft auf R1
erste_suche_ms                      4.114 ms     (Pflicht 100, Ziel 20) → Ungeprüft auf R1
write_amplification                 6.013 x      (Pflicht 6, Ziel 3.5) → Ungeprüft auf R1
space_amplification                 1.562 x      (Pflicht 4, Ziel 2.5) → Ungeprüft auf R1
bm25_p50                            0.422 ms     (Pflicht 10, Ziel 10) → Ungeprüft auf R1
bm25_p95                            3.565 ms     (Pflicht 30, Ziel 30) → Ungeprüft auf R1
top1_nutzlast_median              398.000 Byte   (Pflicht 2048, Ziel 2048) → Ungeprüft auf R1
top1_trefferquote                   1.000 Anteil (Pflicht 0.95, Ziel 0.95) → Ungeprüft auf R1
recall_at_10                        1.000 Anteil (Pflicht 0.95, Ziel 0.95) → Ungeprüft auf R1
pss_anon_nach_oeffnen              56.645 MiB    (Pflicht 512, Ziel 400) → Ungeprüft auf R1
```

## `harness_r1_measure_wal_rest` - FAIL

r1 docs=10000 wal_rest=22020096B cold=2.826s (open=2821.419ms) wa=4.449x pss_anon=58.129MiB p95=2.077ms recall=1.0 | INVALID: Swap-I/O waehrend Messung (251 Seiten, erlaubt 0)

```
$ <REPO>/target/release/r1-measure --phase all --docs 10000 --queries 500 --mit-wal-rest --data-dir <REPO>/evidence/bench-live-harness/harness/work_r1_wal --out <REPO>/evidence/bench-live-harness/harness/r1_measure_wal_rest.json --stufen
# cwd=<REPO> wiederholungen=1 timeout=7200s speicherlimit=6.0GiB TMPDIR=<REPO>/evidence/bench-live-harness/tmp

build: 10000/10000 Chunks
build fertig in 27.2 s, RSS nach Ingest 49.9 MiB, Start mit WAL-Rest: true
R1 bestätigt: false | Host: 8 CPUs, 10120436 KiB RAM, fs Some("ext4")
Start mit WAL-Rest: true (22020096 Bytes auf der Platte), Abfragen: 500
rss_nach_oeffnen                   64.188 MiB    (Pflicht 1024, Ziel 512) → Ungeprüft auf R1
rss_nach_ingest                    49.926 MiB    (Pflicht 1024, Ziel 512) → Ungeprüft auf R1
rss_nach_abfragen                  64.840 MiB    (Pflicht 1024, Ziel 512) → Ungeprüft auf R1
rss_spitze_vmhwm                   65.285 MiB    (Pflicht 1024, Ziel 512) → Ungeprüft auf R1
kaltstart_bis_erste_suche           2.826 s      (Pflicht 5, Ziel 2) → Ungeprüft auf R1
oeffnen_ms                       2821.419 ms     (Pflicht 5000, Ziel 1500) → Ungeprüft auf R1
oeffnen_engine_ms                2821.387 ms     (Pflicht 5000, Ziel 1500) → Ungeprüft auf R1
erste_suche_ms                      1.321 ms     (Pflicht 100, Ziel 20) → Ungeprüft auf R1
write_amplification                 4.449 x      (Pflicht 6, Ziel 3.5) → Ungeprüft auf R1
space_amplification                 1.177 x      (Pflicht 4, Ziel 2.5) → Ungeprüft auf R1
bm25_p50                            0.425 ms     (Pflicht 10, Ziel 10) → Ungeprüft auf R1
bm25_p95                            2.077 ms     (Pflicht 30, Ziel 30) → Ungeprüft auf R1
top1_nutzlast_median              398.000 Byte   (Pflicht 2048, Ziel 2048) → Ungeprüft auf R1
top1_trefferquote                   1.000 Anteil (Pflicht 0.95, Ziel 0.95) → Ungeprüft auf R1
recall_at_10                        1.000 Anteil (Pflicht 0.95, Ziel 0.95) → Ungeprüft auf R1
pss_anon_nach_oeffnen              58.129 MiB    (Pflicht 512, Ziel 400) → Ungeprüft auf R1
```

## `storebench_build` - ABGEBROCHEN

Swap-Thrashing (101025 Seiten). 

```
$ cargo build --release --locked -p storebench
# cwd=<REPO> wiederholungen=1 timeout=7200s speicherlimit=6.0GiB TMPDIR=<REPO>/evidence/bench-live-harness/tmp

   Compiling contextra-sys v0.1.0 (<REPO>/crates/contextra-sys)
   Compiling contextra-crypto v0.1.0 (<REPO>/crates/contextra-crypto)
   Compiling contextra-vector v0.1.0 (<REPO>/crates/contextra-vector)
   Compiling contextra-store v0.1.0 (<REPO>/crates/contextra-store)

# [THERMAL] Pause bei 85.2 C >= 85.0 C
```

## `harness_storebench` - ABGEBROCHEN

Abbruch wegen Swap-Thrashing (Swap-Thrashing (101025 Seiten, MemAvailable=1246.9 MiB))

