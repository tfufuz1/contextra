# Contextra Microbenchmark-Bericht (`bench_micro.py`)

- Commit: `6dce125f4` | Profil: `laptop` | Dauer: `3.5 min`
- Host: Linux-7.3.3-1-liquorix-amd64-x86_64-with-glibc2.41 | 8 CPUs | 9.7 GiB RAM | fsync wirksam: `True` (median=5541.98 us)

## Schritte

| Schritt | Status | Qualitaet | Sek | RSS MiB | Temp Peak C | Swap-I/O | Detail |
|---|---|---|---:|---:|---:|---:|---|
| `bench__text__text_bench` | PASS | INVALID | 209.7 | 568.4 | 102.2 | 19489 | 7 Benches x 5 Laeufe \| Qualitaet: aktives Swap-Thrashing waehrend Messung (19489 Seiten); Thermik-Spitze 102.2 C >= 88.0 |

## Messergebnisse (7 Benchmarks)

| Crate | Benchmark | Median | MAD | CV % | Belastbar | Hinweise |
|---|---|---:|---:|---:|---|---|
| text | `analyzer_pipeline_long_de` | 616 us | 24.2 us | 130.1 | nein | NICHT BELASTBAR (CV 130 %) |
| text | `analyzer_pipeline_long_en` | 345 us | 3.64 us | 4.3 | ja |  |
| text | `german_morph_tokenizer_sample` | 6.5 us | 433 ns | 128.5 | nein | NICHT BELASTBAR (CV 129 %) |
| text | `analyzer_pipeline_short_de` | 4.3 us | 44.4 ns | 3.0 | ja |  |
| text | `default_tokenizer_sample` | 3.45 us | 201 ns | 130.0 | nein | NICHT BELASTBAR (CV 130 %) |
| text | `analyzer_pipeline_short_en` | 2.04 us | 36.8 ns | 2.9 | ja |  |
| text | `bm25_score_term` | 13 ns | 0.457 ns | 127.2 | nein | NICHT BELASTBAR (CV 127 %) |
