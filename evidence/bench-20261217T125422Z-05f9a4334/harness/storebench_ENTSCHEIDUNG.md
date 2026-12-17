# Entscheidung: `contextra-store` behalten vs. Wechsel zu SQLite

## 1. Vorab festgeschriebene Entscheidungsregel

Eigenbau (`contextra-store`) bleibt **NUR**, wenn er mindestens **zwei** der folgenden vier Kriterien deutlich gewinnt **UND** keinen Crash-Verlust (`lost_acked_writes == 0`, `partial_states == 0`, `open_failures == 0`) hat:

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
- **Korpus**: Seed `42`, 10000 Abschnitte (~1,3 KB), Vektordimension `384`, Gold-Set `320` Paraphrasen, 1 Wiederholungen je Messung

## 3. Gegenkontrolle (Brute-Force-BM25 auf 10.000 Abschnitten)

- **Recall@10**: `0.9719` | **MRR**: `0.8788` (320 Anfragen)

## 4. Messergebnisse (Median, min/max)

| Kennzahl | Backend A: `contextra` | Backend B: `sqlite` |
| --- | --- | --- |
| RSS @ 10k (nach Pause) | 100.6 MiB (min 100.6, max 100.6) | 8.8 MiB (min 8.8, max 8.8) |
| HWM @ 10k (Spitze) | 100.6 MiB (min 100.6, max 100.6) | 8.8 MiB (min 8.8, max 8.8) |
| RSS @ 50k (nach Pause) | 95.5 MiB (min 95.5, max 95.5) | 8.9 MiB (min 8.9, max 8.9) |
| HWM @ 50k (Spitze) | 96.0 MiB (min 96.0, max 96.0) | 8.9 MiB (min 8.9, max 8.9) |
| RSS @ 100k (nach Pause) | 94.1 MiB (min 94.1, max 94.1) | 8.9 MiB (min 8.9, max 8.9) |
| HWM @ 100k (Spitze) | 98.3 MiB (min 98.3, max 98.3) | 8.9 MiB (min 8.9, max 8.9) |
| Kaltstart gesamt @ 100k | 457.81 ms (min 457.81, max 457.81) | 10.32 ms (min 10.32, max 10.32) |
| Kaltstart open @ 100k | 453.36 ms (min 453.36, max 453.36) | 0.96 ms (min 0.96, max 0.96) |
| Suche 1T p50 / p95 / p99 | 3.29 ms (min 3.29, max 3.29) / 4.37 ms (min 4.37, max 4.37) / 4.71 ms (min 4.71, max 4.71) | 24.57 ms (min 24.57, max 24.57) / 29.17 ms (min 29.17, max 29.17) / 30.51 ms (min 30.51, max 30.51) |
| Suche 8T p50 / p95 / p99 | 10.80 ms (min 10.80, max 10.80) / 16.35 ms (min 16.35, max 16.35) / 17.99 ms (min 17.99, max 17.99) | 37.77 ms (min 37.77, max 37.77) / 45.23 ms (min 45.23, max 45.23) / 48.33 ms (min 48.33, max 48.33) |
| Recall@10 (Gold-Set) | 0.9719  (min 0.9719, max 0.9719) | 0.9688  (min 0.9688, max 0.9688) |
| MRR (Gold-Set) | 0.8788  (min 0.8788, max 0.8788) | 0.8714  (min 0.8714, max 0.8714) |
| Schreibdurchsatz (durabel) | 372.2 Docs/s (min 372.2, max 372.2) | 171.1 Docs/s (min 171.1, max 171.1) |
| Löschnachweis Byte-Treffer | 0 Treffer (min 0, max 0) | 2 Treffer (min 2, max 2) |
| Wartungslast (Rust-Zeilen) | 45622 Zeilen (262+ Unit-Tests (Eigenbau LSM/WAL/MVCC)) | 363 Zeilen (rusqlite bundled (C-Kern extern, Adapter lokal)) |
| Crash-Test (SIGKILL) | 50 Zyklen, 4795 quittierte Writes, 0 verloren, 0 Teilzustände, 0 Open-Fehler | 50 Zyklen, 4736 quittierte Writes, 0 verloren, 0 Teilzustände, 0 Open-Fehler |

## 5. Mechanische Regelanwendung & Ergebnis

- Crash-Verlustfreiheit: JA (lost=0, partial=0, open_failures=0)
- (a) RSS@100k <= 512 MiB & <= 70% SQLite: NICHT GEWONNEN (contextra=94.1 MiB, sqlite=8.9 MiB)
- (b) Kaltstart >= 2x schneller: NICHT GEWONNEN (contextra=457.81 ms, sqlite=10.32 ms)
- (c) Löschnachweis hits==0 vs SQLite>0: GEWONNEN (contextra=0, sqlite=2)
- (d) Recall@10 >= SQLite + 0.02 bei vergleichbarer Latenz (p95 <= 2x): NICHT GEWONNEN (contextra=0.9719/4.37ms, sqlite=0.9688/29.17ms)

**Gewonnene Kriterien:** 1 / 4 | **Crash-Verlustfreiheit:** JA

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
