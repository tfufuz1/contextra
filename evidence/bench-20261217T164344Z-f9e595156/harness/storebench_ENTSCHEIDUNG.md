# Entscheidung: `contextra-store` behalten vs. Wechsel zu SQLite

> **NICHT ENTSCHEIDUNGSFÄHIG:** Nur 3 Wiederholung(en) (< 5). Die Wechselregel wird nicht angewendet (B-1104).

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
- **Korpus**: Seed `42`, 10000 Abschnitte (~1,3 KB), Vektordimension `384`, Gold-Set `320` Paraphrasen, 3 Wiederholungen je Messung

## 3. Gegenkontrolle (Brute-Force-BM25 auf 10.000 Abschnitten)

- **Recall@10**: `0.9719` | **MRR**: `0.8788` (320 Anfragen)

## 4. Messergebnisse (Median, min/max)

| Kennzahl | Backend A: `contextra` | Backend B: `sqlite` |
| --- | --- | --- |
| RSS @ 10k (nach Pause) | 101.1 MiB (min 98.8, max 102.0) | 9.4 MiB (min 9.3, max 9.7) |
| HWM @ 10k (Spitze) | 101.1 MiB (min 99.5, max 102.0) | 9.4 MiB (min 9.3, max 9.7) |
| RSS @ 50k (nach Pause) | nicht gemessen (Korpus hat nur 10000 Eintraege (< 50000)) | nicht gemessen (Korpus hat nur 10000 Eintraege (< 50000)) |
| HWM @ 50k (Spitze) | nicht gemessen (Korpus hat nur 10000 Eintraege (< 50000)) | nicht gemessen (Korpus hat nur 10000 Eintraege (< 50000)) |
| RSS @ 100k (nach Pause) | nicht gemessen (Korpus hat nur 10000 Eintraege (< 100000)) | nicht gemessen (Korpus hat nur 10000 Eintraege (< 100000)) |
| HWM @ 100k (Spitze) | nicht gemessen (Korpus hat nur 10000 Eintraege (< 100000)) | nicht gemessen (Korpus hat nur 10000 Eintraege (< 100000)) |
| Kaltstart gesamt @ 10000 | 490.64 ms (min 477.92, max 723.94) | 10.17 ms (min 9.97, max 10.27) |
| Kaltstart open @ 10000 | 485.54 ms (min 474.30, max 719.83) | 0.88 ms (min 0.86, max 0.90) |
| Suche 1T p50 / p95 / p99 | 3.22 ms (min 3.20, max 3.29) / 4.48 ms (min 4.33, max 4.76) / 4.75 ms (min 4.73, max 5.06) | 24.87 ms (min 24.86, max 25.17) / 29.64 ms (min 29.38, max 29.82) / 30.78 ms (min 30.62, max 31.01) |
| Suche 8T p50 / p95 / p99 | 11.90 ms (min 11.66, max 12.46) / 16.62 ms (min 16.48, max 16.92) / 18.56 ms (min 18.46, max 18.72) | 37.88 ms (min 37.52, max 39.66) / 45.26 ms (min 44.75, max 48.77) / 48.06 ms (min 47.87, max 52.83) |
| Recall@10 (Gold-Set) | 0.9719  (min 0.9719, max 0.9719) | 0.9688  (min 0.9688, max 0.9688) |
| MRR (Gold-Set) | 0.8788  (min 0.8788, max 0.8788) | 0.8714  (min 0.8714, max 0.8714) |
| Schreibdurchsatz (durabel) | 352.5 Docs/s (min 331.3, max 357.6) | 121.1 Docs/s (min 112.2, max 131.4) |
| Löschnachweis Byte-Treffer | 0 Treffer (min 0, max 0) | 2 Treffer (min 2, max 2) |
| Wartungslast (Rust-Zeilen) | 40644 Zeilen (262+ Unit-Tests (Eigenbau LSM/WAL/MVCC)) | 363 Zeilen (rusqlite bundled (C-Kern extern, Adapter lokal)) |
| Crash-Test (SIGKILL) | 50 Zyklen, 4788 quittierte Writes, 0 verloren, 0 Teilzustände, 0 Open-Fehler | 50 Zyklen, 4740 quittierte Writes, 0 verloren, 0 Teilzustände, 0 Open-Fehler |

## 5. Mechanische Regelanwendung & Ergebnis

- Nicht entscheidungsfähig: nur 3 Wiederholung(en) (< 5); Wechselregel wird nicht angewendet.
- Crash-Verlustfreiheit: JA (lost=0, partial=0, open_failures=0)
- (a) RSS@100k: NICHT GEWONNEN (nicht gemessen)
- (b) Kaltstart >= 2x schneller: NICHT GEWONNEN (contextra=490.64 ms, sqlite=10.17 ms)
- (c) Löschnachweis hits==0 vs SQLite>0: GEWONNEN (contextra=0, sqlite=2)
- (d) Recall@10 >= SQLite + 0.02 bei vergleichbarer Latenz (p95 <= 2x): NICHT GEWONNEN (contextra=0.9719/4.48ms, sqlite=0.9688/29.64ms)

**Gewonnene Kriterien:** 1 / 4 | **Crash-Verlustfreiheit:** JA

### Regelergebnis: **Nicht entscheidungsfähig (3 < 5 Wiederholungen)**

## 7. Bekannte Verzerrungen und Unsicherheiten

- **Synthetischer Korpus**: Die 100.000 Abschnitte und 320 Paraphrasen sind deterministisch generiert; reale Dokumente haben eine breitere Termverteilung.
- **Zufällige Vektoren**: Vektoren (Dim 384) dienen als deterministische Speicher- und I/O-Last; Retrieval-Qualität wird fair über Text (denselben `contextra-text`-Analyzer) gemessen.
- **Vektor-Baseline in SQLite**: Vektoren liegen als BLOB mit Brute-Force-Kosinus (f32, ohne SIMD) vor; `sqlite-vec` wurde wegen fehlender Systempakete/Offline-Build nicht eingebunden.
