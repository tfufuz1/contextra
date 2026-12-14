# Evidence: `SPEC-HO B4/0` (`MFW5_VfsFile_Sync_Baseline`) & `Q8` (`E-ST1`)

Datum: 2026-12-14
Crate: `contextra-store`
Dateisystem: ext4 (`/dev/nvme0n1p3`, `BENCH_DATA_DIR=/home/freddy/.cache/contextra-tmp`)
Befehl:
```bash
BENCH_DATA_DIR=/home/freddy/.cache/contextra-tmp cargo bench -p contextra-store --locked --bench wal_bench -- "(MFW5_VfsFile_Sync_Baseline|E_ST1_Flush_Latency)" --noplot
```

## 1. `SPEC-HO` Schritt 17 (`B4/0`): `StoreIo`/`VfsFile` Sync-Baseline

4 KiB `write_at` über `StoreEnv::system().io.vfs().open(&path, &VfsOpenOptions::write_create())`:

| Variante | Zeit (Criterion-Intervall) | Faktor |
| --- | --- | --- |
| `growing_write_at_sync_all` (Baseline) | `[5.1954 ms, 5.4592 ms, 5.7890 ms]` | `1.00×` |
| `prezeroed_write_at_sync_data` (4 MiB vorab genullt) | `[2.0805 ms, 2.1129 ms, 2.1506 ms]` | **`2.58×` schneller** |

Bewertung: Der gemessene Faktor `2.58×` auf ext4 liegt deutlich über dem Schwellwert `1.3×` aus `PLAN.md` §10 Schritt 17 (Go/No-Go-Vorlage für Schritt 18).

## 2. `Q8` (`E-ST1`): Flush-Latenz mit und ohne Hintergrund-Segment-Merge

`LsmStorage::force_flush()` nach je einem `KvPut` (1 KiB Payload):

| Variante | Zeit (Criterion-Intervall) |
| --- | --- |
| `merge_paused` | `[83.723 ms, 86.720 ms, 91.029 ms]` |
| `with_merge_job` | `[88.331 ms, 90.356 ms, 93.781 ms]` |
