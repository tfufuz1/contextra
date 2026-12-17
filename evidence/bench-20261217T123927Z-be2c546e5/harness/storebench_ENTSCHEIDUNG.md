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
| RSS @ 10k (nach Pause) | 99.5 MiB (min 99.5, max 99.5) | 8.8 MiB (min 8.8, max 8.8) |
| HWM @ 10k (Spitze) | 99.5 MiB (min 99.5, max 99.5) | 8.8 MiB (min 8.8, max 8.8) |
| RSS @ 50k (nach Pause) | 99.1 MiB (min 99.1, max 99.1) | 8.9 MiB (min 8.9, max 8.9) |
| HWM @ 50k (Spitze) | 99.1 MiB (min 99.1, max 99.1) | 8.9 MiB (min 8.9, max 8.9) |
| RSS @ 100k (nach Pause) | 98.6 MiB (min 98.6, max 98.6) | 8.9 MiB (min 8.9, max 8.9) |
| HWM @ 100k (Spitze) | 99.1 MiB (min 99.1, max 99.1) | 8.9 MiB (min 8.9, max 8.9) |
| Kaltstart gesamt @ 100k | 452.19 ms (min 452.19, max 452.19) | 10.33 ms (min 10.33, max 10.33) |
| Kaltstart open @ 100k | 447.99 ms (min 447.99, max 447.99) | 0.98 ms (min 0.98, max 0.98) |
| Suche 1T p50 / p95 / p99 | 3.23 ms (min 3.23, max 3.23) / 4.27 ms (min 4.27, max 4.27) / 4.72 ms (min 4.72, max 4.72) | 24.97 ms (min 24.97, max 24.97) / 29.59 ms (min 29.59, max 29.59) / 30.91 ms (min 30.91, max 30.91) |
| Suche 8T p50 / p95 / p99 | 11.63 ms (min 11.63, max 11.63) / 16.37 ms (min 16.37, max 16.37) / 18.04 ms (min 18.04, max 18.04) | 38.18 ms (min 38.18, max 38.18) / 46.50 ms (min 46.50, max 46.50) / 50.84 ms (min 50.84, max 50.84) |
| Recall@10 (Gold-Set) | 0.9719  (min 0.9719, max 0.9719) | 0.9688  (min 0.9688, max 0.9688) |
| MRR (Gold-Set) | 0.8788  (min 0.8788, max 0.8788) | 0.8714  (min 0.8714, max 0.8714) |
| Schreibdurchsatz (durabel) | 388.8 Docs/s (min 388.8, max 388.8) | 173.8 Docs/s (min 173.8, max 173.8) |
| Löschnachweis Byte-Treffer | 0 Treffer (min 0, max 0) | 2 Treffer (min 2, max 2) |
| Wartungslast (Rust-Zeilen) | 45622 Zeilen (262+ Unit-Tests (Eigenbau LSM/WAL/MVCC)) | 363 Zeilen (rusqlite bundled (C-Kern extern, Adapter lokal)) |
| Crash-Test (SIGKILL) | 50 Zyklen, 307 quittierte Writes, 0 verloren, 0 Teilzustände, 0 Open-Fehler | 50 Zyklen, 262 quittierte Writes, 0 verloren, 0 Teilzustände, 0 Open-Fehler |

## 5. Mechanische Regelanwendung & Ergebnis

- Crash-Verlustfreiheit: JA (lost=0, partial=0, open_failures=0)
- (a) RSS@100k <= 512 MiB & <= 70% SQLite: NICHT GEWONNEN (contextra=98.6 MiB, sqlite=8.9 MiB)
- (b) Kaltstart >= 2x schneller: NICHT GEWONNEN (contextra=452.19 ms, sqlite=10.33 ms)
- (c) Löschnachweis hits==0 vs SQLite>0: GEWONNEN (contextra=0, sqlite=2)
- (d) Recall@10 >= SQLite + 0.02 bei vergleichbarer Latenz (p95 <= 2x): NICHT GEWONNEN (contextra=0.9719/4.27ms, sqlite=0.9688/29.59ms)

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
