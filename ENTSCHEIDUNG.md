# Entscheidung: `contextra-store` behalten vs. Wechsel zu SQLite

## 1. Vorab festgeschriebene Entscheidungsregel

Eigenbau (`contextra-store`) bleibt **NUR**, wenn er mindestens **zwei** der folgenden vier Kriterien deutlich gewinnt **UND** keinen Crash-Verlust (`lost_acked_writes == 0`, `open_failures == 0`) hat:

- **(a)** `RSS@100k <= 512 MiB` UND `>= 30 %` unter SQLite (`contextra <= 0.70 * sqlite`)
- **(b)** Kaltstart `>= 2x` schneller (`contextra * 2.0 <= sqlite`)
- **(c)** Löschnachweis `hits == 0` ohne manuellen Eingriff, während SQLite `> 0` hat
- **(d)** `Recall@10 >= SQLite + 0.02` bei vergleichbarer Latenz (`p95 <= 2.0 * sqlite_p95`)

Sonst: Empfehlung **Wechsel** mit Migrationsskizze.

## 2. Messumgebung

- **CPU**: AMD Ryzen 5 3500U with Radeon Vega Mobile Gfx (8 logische Kerne)
- **RAM**: 9883 MiB
- **Kernel**: Linux 7.3.3-1-liquorix-amd64 #1 ZEN SMP PREEMPT liquorix 7.3-1mx25ahs (2026-11-09) x86_64
- **Dateisystem**: ext4
- **Rust**: rustc 1.89.0 (29483883e 2025-08-04)
- **Korpus**: Seed `42`, 100000 Abschnitte (~1,3 KB), Vektordimension `384`, Gold-Set `320` Paraphrasen, 3 Wiederholungen je Messung

## 3. Gegenkontrolle (Brute-Force-BM25 auf 10.000 Abschnitten)

- **Recall@10**: `0.9719` | **MRR**: `0.8788` (320 Anfragen)

## 4. Messergebnisse (Median, min/max)

| Kennzahl | Backend A: `contextra` | Backend B: `sqlite` |
| --- | --- | --- |
| RSS @ 10k (nach Pause) | 96.2 MiB (min 95.1, max 98.7) | 8.6 MiB (min 8.5, max 8.9) |
| HWM @ 10k (Spitze) | 97.5 MiB (min 97.3, max 98.7) | 8.6 MiB (min 8.5, max 8.9) |
| RSS @ 50k (nach Pause) | 558.0 MiB (min 476.0, max 560.9) | 8.6 MiB (min 8.5, max 8.7) |
| HWM @ 50k (Spitze) | 569.2 MiB (min 560.9, max 629.4) | 8.6 MiB (min 8.5, max 8.7) |
| RSS @ 100k (nach Pause) | 1063.9 MiB (min 936.4, max 1099.2) | 7.9 MiB (min 6.0, max 8.7) |
| HWM @ 100k (Spitze) | 1083.4 MiB (min 992.5, max 1126.6) | 7.9 MiB (min 7.6, max 8.7) |
| Kaltstart gesamt @ 100k | nicht gemessen (Internal error: worker ["worker-coldstart", "--backend", "contextra", "--dir", "/home/freddy/Projekte/contextra/target/storebench-tmp/.tmpJj4qcU", "--dim", "384"] failed (exit status: 1): storebench Fehler: Not found: /home/freddy/Projekte/contextra/target/storebench-tmp/.tmpJj4qcU/vis-t0-c1-g0-s00000000000000038705-l0000021984-m0009.csg
) | 34.47 ms (min 33.57, max 543.41) |
| Kaltstart open @ 100k | nicht gemessen (Internal error: worker ["worker-coldstart", "--backend", "contextra", "--dir", "/home/freddy/Projekte/contextra/target/storebench-tmp/.tmpJj4qcU", "--dim", "384"] failed (exit status: 1): storebench Fehler: Not found: /home/freddy/Projekte/contextra/target/storebench-tmp/.tmpJj4qcU/vis-t0-c1-g0-s00000000000000038705-l0000021984-m0009.csg
) | 1.42 ms (min 1.17, max 1.62) |
| Suche 1T p50 / p95 / p99 | nicht gemessen (Internal error: worker ["worker-search", "--backend", "contextra", "--dir", "/home/freddy/Projekte/contextra/target/storebench-tmp/.tmpJj4qcU", "--dim", "384", "--seed", "42", "--count", "100000"] failed (exit status: 1): storebench Fehler: Not found: /home/freddy/Projekte/contextra/target/storebench-tmp/.tmpJj4qcU/vis-t0-c1-g0-s00000000000000038705-l0000021984-m0009.csg
) / nicht gemessen (Internal error: worker ["worker-search", "--backend", "contextra", "--dir", "/home/freddy/Projekte/contextra/target/storebench-tmp/.tmpJj4qcU", "--dim", "384", "--seed", "42", "--count", "100000"] failed (exit status: 1): storebench Fehler: Not found: /home/freddy/Projekte/contextra/target/storebench-tmp/.tmpJj4qcU/vis-t0-c1-g0-s00000000000000038705-l0000021984-m0009.csg
) / nicht gemessen (Internal error: worker ["worker-search", "--backend", "contextra", "--dir", "/home/freddy/Projekte/contextra/target/storebench-tmp/.tmpJj4qcU", "--dim", "384", "--seed", "42", "--count", "100000"] failed (exit status: 1): storebench Fehler: Not found: /home/freddy/Projekte/contextra/target/storebench-tmp/.tmpJj4qcU/vis-t0-c1-g0-s00000000000000038705-l0000021984-m0009.csg
) | 173.75 ms (min 163.26, max 187.27) / 226.10 ms (min 218.88, max 386.61) / 902.48 ms (min 259.91, max 1476.18) |
| Suche 8T p50 / p95 / p99 | nicht gemessen (Internal error: worker ["worker-search", "--backend", "contextra", "--dir", "/home/freddy/Projekte/contextra/target/storebench-tmp/.tmpJj4qcU", "--dim", "384", "--seed", "42", "--count", "100000"] failed (exit status: 1): storebench Fehler: Not found: /home/freddy/Projekte/contextra/target/storebench-tmp/.tmpJj4qcU/vis-t0-c1-g0-s00000000000000038705-l0000021984-m0009.csg
) / nicht gemessen (Internal error: worker ["worker-search", "--backend", "contextra", "--dir", "/home/freddy/Projekte/contextra/target/storebench-tmp/.tmpJj4qcU", "--dim", "384", "--seed", "42", "--count", "100000"] failed (exit status: 1): storebench Fehler: Not found: /home/freddy/Projekte/contextra/target/storebench-tmp/.tmpJj4qcU/vis-t0-c1-g0-s00000000000000038705-l0000021984-m0009.csg
) / nicht gemessen (Internal error: worker ["worker-search", "--backend", "contextra", "--dir", "/home/freddy/Projekte/contextra/target/storebench-tmp/.tmpJj4qcU", "--dim", "384", "--seed", "42", "--count", "100000"] failed (exit status: 1): storebench Fehler: Not found: /home/freddy/Projekte/contextra/target/storebench-tmp/.tmpJj4qcU/vis-t0-c1-g0-s00000000000000038705-l0000021984-m0009.csg
) | 592.03 ms (min 562.90, max 600.13) / 2490.02 ms (min 2413.71, max 2571.66) / 3130.76 ms (min 2735.78, max 3156.04) |
| Recall@10 (Gold-Set) | nicht gemessen (Internal error: worker ["worker-search", "--backend", "contextra", "--dir", "/home/freddy/Projekte/contextra/target/storebench-tmp/.tmpJj4qcU", "--dim", "384", "--seed", "42", "--count", "100000"] failed (exit status: 1): storebench Fehler: Not found: /home/freddy/Projekte/contextra/target/storebench-tmp/.tmpJj4qcU/vis-t0-c1-g0-s00000000000000038705-l0000021984-m0009.csg
) | 0.9625  (min 0.9625, max 0.9625) |
| MRR (Gold-Set) | nicht gemessen (Internal error: worker ["worker-search", "--backend", "contextra", "--dir", "/home/freddy/Projekte/contextra/target/storebench-tmp/.tmpJj4qcU", "--dim", "384", "--seed", "42", "--count", "100000"] failed (exit status: 1): storebench Fehler: Not found: /home/freddy/Projekte/contextra/target/storebench-tmp/.tmpJj4qcU/vis-t0-c1-g0-s00000000000000038705-l0000021984-m0009.csg
) | 0.8188  (min 0.8188, max 0.8188) |
| Schreibdurchsatz (durabel) | 142.5 Docs/s (min 121.0, max 163.1) | 150.7 Docs/s (min 145.4, max 162.5) |
| Löschnachweis Byte-Treffer | 0 Treffer (min 0, max 0) | 0 Treffer (min 0, max 0) |
| Wartungslast (Rust-Zeilen) | 42399 Zeilen (262+ Unit-Tests (Eigenbau LSM/WAL/MVCC)) | 365 Zeilen (rusqlite bundled (C-Kern extern, Adapter lokal)) |
| Crash-Test (SIGKILL) | 1000 Zyklen, 2 quittierte Writes, 0 verloren, 0 Teilzustände, 0 Open-Fehler | 1000 Zyklen, 1564 quittierte Writes, 0 verloren, 0 Teilzustände, 0 Open-Fehler |

## 5. Mechanische Regelanwendung & Ergebnis

- Crash-Verlustfreiheit: JA (lost=0, open_failures=0)
- (a) RSS@100k <= 512 MiB & <= 70% SQLite: NICHT GEWONNEN (contextra=1063.9 MiB, sqlite=7.9 MiB)
- (b) Kaltstart: NICHT GEWONNEN (nicht gemessen)
- (c) Löschnachweis hits==0 vs SQLite>0: NICHT GEWONNEN (contextra=0, sqlite=0)
- (d) Recall@10: NICHT GEWONNEN (nicht gemessen)

**Gewonnene Kriterien:** 0 / 4 | **Crash-Verlustfreiheit:** JA

### Regelergebnis: **Wechsel**

## 6. Migrationsskizze (keine Umsetzung)

1. **Port-Implementierung (`crates/contextra-ports`)**: Neue Implementierung der Storage-/Text-Ports auf Basis von `rusqlite` (WAL, `synchronous=FULL`, FTS5 über `contextra-text`-Terme, Vektor-BLOBs + optional HNSW-In-Memory-Index oder `sqlite-vec`).
2. **Engine-Anbindung (`crates/contextra-engine`)**: `Engine` delegiert Persistenz und Sichtbarkeit an die SQLite-Transaktion statt `MFW5`-WAL/`CSG2`-Segmente; `contextra-text` bleibt als reiner Analyzer unverändert.
3. **Löschpfad**: `DELETE` + `PRAGMA secure_delete=ON` + `wal_checkpoint(TRUNCATE)` + `VACUUM` (oder `auto_vacuum=FULL` / gezieltes Re-Vacuum) für physische Löschgarantie.
4. **Datenmigration**: Einmaliges Export/Import-Werkzeug von bestehenden `contextra-store`-Snapshots in das neue SQLite-Schema mit Prüfsummenabgleich.

## 7. Bekannte Verzerrungen und Unsicherheiten

- **Synthetischer Korpus**: Die 100.000 Abschnitte und 320 Paraphrasen sind deterministisch generiert; reale Dokumente haben eine breitere Termverteilung.
- **Zufällige Vektoren**: Vektoren (Dim 384) dienen als deterministische Speicher- und I/O-Last; Retrieval-Qualität wird fair über Text (denselben `contextra-text`-Analyzer) gemessen.
- **Vektor-Baseline in SQLite**: Vektoren liegen als BLOB mit Brute-Force-Kosinus (f32, ohne SIMD) vor; `sqlite-vec` wurde wegen fehlender Systempakete/Offline-Build nicht eingebunden.
