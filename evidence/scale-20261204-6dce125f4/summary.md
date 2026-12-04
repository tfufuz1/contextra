# Contextra Skalierungs- & Harness-Bericht (`bench_scale.py`)

- Commit: `6dce125f4` | Preset: `tiny` | Dauer: `8.92 min`
- Host: Linux-7.3.3-1-liquorix-amd64-x86_64-with-glibc2.41 | 8 CPUs | 9.7 GiB RAM | Mem-Limit: `4.5 GiB`

## Schritte

| Schritt | Status | Qualitaet | Sek | RSS MiB | Temp Peak C | Swap-I/O | Detail |
|---|---|---|---:|---:|---:|---:|---|
| `harness_build` | PASS | CLEAN | 384.6 | 887.5 | - | - | rc=0 |
| `harness_synthetisch` | PASS | DEGRADED | 26.5 | 15.8 | 87.9 | 100 | 10 Metriken \| leichtes Swap-Paging waehrend Messung (100 Seiten) |
| `harness_ann_synthetisch` | PASS | INVALID | 123.9 | 57.1 | 100.5 | 1188 | max_recall_at_10=0.947 qps_at_recall_0_90=392.2 recall_at_10_ef_10=0.22 qps_ef_10=8090.0 recall_at_10_ef_50=0.5345 \| akt |
