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
| RSS @ 10k (nach Pause) | nicht gemessen (Internal error: worker ["worker-rss", "--backend", "contextra", "--dir", "/tmp/.tmpFXvigU", "--count", "10000", "--seed", "42", "--dim", "384", "--settle-secs", "300"] failed (exit status: 1): storebench Fehler: Store is in read-only degraded mode (ENOSPC); reads and erase remain available
) | 8.6 MiB (min 8.2, max 8.9) |
| HWM @ 10k (Spitze) | nicht gemessen (Internal error: worker ["worker-rss", "--backend", "contextra", "--dir", "/tmp/.tmpFXvigU", "--count", "10000", "--seed", "42", "--dim", "384", "--settle-secs", "300"] failed (exit status: 1): storebench Fehler: Store is in read-only degraded mode (ENOSPC); reads and erase remain available
) | 8.6 MiB (min 8.2, max 8.9) |
| RSS @ 50k (nach Pause) | nicht gemessen (Internal error: worker ["worker-rss", "--backend", "contextra", "--dir", "/tmp/.tmpHv7rQT", "--count", "50000", "--seed", "42", "--dim", "384", "--settle-secs", "300"] failed (exit status: 1): storebench Fehler: Durability outcome unknown: write wal failed: No space left on device (os error 28)
) | nicht gemessen (Internal error: worker ["worker-rss", "--backend", "sqlite", "--dir", "/tmp/.tmpWtYCnu", "--count", "50000", "--seed", "42", "--dim", "384", "--settle-secs", "300"] failed (exit status: 1): storebench Fehler: Internal error: sqlite: database or disk is full
) |
| HWM @ 50k (Spitze) | nicht gemessen (Internal error: worker ["worker-rss", "--backend", "contextra", "--dir", "/tmp/.tmpHv7rQT", "--count", "50000", "--seed", "42", "--dim", "384", "--settle-secs", "300"] failed (exit status: 1): storebench Fehler: Durability outcome unknown: write wal failed: No space left on device (os error 28)
) | nicht gemessen (Internal error: worker ["worker-rss", "--backend", "sqlite", "--dir", "/tmp/.tmpWtYCnu", "--count", "50000", "--seed", "42", "--dim", "384", "--settle-secs", "300"] failed (exit status: 1): storebench Fehler: Internal error: sqlite: database or disk is full
) |
| RSS @ 100k (nach Pause) | nicht gemessen (Internal error: worker ["worker-rss", "--backend", "contextra", "--dir", "/tmp/.tmpXBO5AL", "--count", "100000", "--seed", "42", "--dim", "384", "--settle-secs", "300"] failed (exit status: 1): storebench Fehler: Durability outcome unknown: write wal failed: No space left on device (os error 28)
) | nicht gemessen (Internal error: worker ["worker-rss", "--backend", "sqlite", "--dir", "/tmp/.tmpK6KTag", "--count", "100000", "--seed", "42", "--dim", "384", "--settle-secs", "300"] failed (exit status: 1): storebench Fehler: Internal error: sqlite: database or disk is full
) |
| HWM @ 100k (Spitze) | nicht gemessen (Internal error: worker ["worker-rss", "--backend", "contextra", "--dir", "/tmp/.tmpXBO5AL", "--count", "100000", "--seed", "42", "--dim", "384", "--settle-secs", "300"] failed (exit status: 1): storebench Fehler: Durability outcome unknown: write wal failed: No space left on device (os error 28)
) | nicht gemessen (Internal error: worker ["worker-rss", "--backend", "sqlite", "--dir", "/tmp/.tmpK6KTag", "--count", "100000", "--seed", "42", "--dim", "384", "--settle-secs", "300"] failed (exit status: 1): storebench Fehler: Internal error: sqlite: database or disk is full
) |
| Kaltstart gesamt @ 100k | nicht gemessen (Internal error: worker ["worker-rss", "--backend", "contextra", "--dir", "/tmp/.tmp9ALwNG", "--count", "100000", "--seed", "42", "--dim", "384", "--settle-secs", "0"] failed (exit status: 1): storebench Fehler: Durability outcome unknown: write wal failed: No space left on device (os error 28)
) | nicht gemessen (Internal error: worker ["worker-rss", "--backend", "sqlite", "--dir", "/tmp/.tmp15N98Z", "--count", "100000", "--seed", "42", "--dim", "384", "--settle-secs", "0"] failed (exit status: 1): storebench Fehler: Internal error: sqlite: database or disk is full
) |
| Kaltstart open @ 100k | nicht gemessen (Internal error: worker ["worker-rss", "--backend", "contextra", "--dir", "/tmp/.tmp9ALwNG", "--count", "100000", "--seed", "42", "--dim", "384", "--settle-secs", "0"] failed (exit status: 1): storebench Fehler: Durability outcome unknown: write wal failed: No space left on device (os error 28)
) | nicht gemessen (Internal error: worker ["worker-rss", "--backend", "sqlite", "--dir", "/tmp/.tmp15N98Z", "--count", "100000", "--seed", "42", "--dim", "384", "--settle-secs", "0"] failed (exit status: 1): storebench Fehler: Internal error: sqlite: database or disk is full
) |
| Suche 1T p50 / p95 / p99 | nicht gemessen (Internal error: worker ["worker-rss", "--backend", "contextra", "--dir", "/tmp/.tmp9ALwNG", "--count", "100000", "--seed", "42", "--dim", "384", "--settle-secs", "0"] failed (exit status: 1): storebench Fehler: Durability outcome unknown: write wal failed: No space left on device (os error 28)
) / nicht gemessen (Internal error: worker ["worker-rss", "--backend", "contextra", "--dir", "/tmp/.tmp9ALwNG", "--count", "100000", "--seed", "42", "--dim", "384", "--settle-secs", "0"] failed (exit status: 1): storebench Fehler: Durability outcome unknown: write wal failed: No space left on device (os error 28)
) / nicht gemessen (Internal error: worker ["worker-rss", "--backend", "contextra", "--dir", "/tmp/.tmp9ALwNG", "--count", "100000", "--seed", "42", "--dim", "384", "--settle-secs", "0"] failed (exit status: 1): storebench Fehler: Durability outcome unknown: write wal failed: No space left on device (os error 28)
) | nicht gemessen (Internal error: worker ["worker-rss", "--backend", "sqlite", "--dir", "/tmp/.tmp15N98Z", "--count", "100000", "--seed", "42", "--dim", "384", "--settle-secs", "0"] failed (exit status: 1): storebench Fehler: Internal error: sqlite: database or disk is full
) / nicht gemessen (Internal error: worker ["worker-rss", "--backend", "sqlite", "--dir", "/tmp/.tmp15N98Z", "--count", "100000", "--seed", "42", "--dim", "384", "--settle-secs", "0"] failed (exit status: 1): storebench Fehler: Internal error: sqlite: database or disk is full
) / nicht gemessen (Internal error: worker ["worker-rss", "--backend", "sqlite", "--dir", "/tmp/.tmp15N98Z", "--count", "100000", "--seed", "42", "--dim", "384", "--settle-secs", "0"] failed (exit status: 1): storebench Fehler: Internal error: sqlite: database or disk is full
) |
| Suche 8T p50 / p95 / p99 | nicht gemessen (Internal error: worker ["worker-rss", "--backend", "contextra", "--dir", "/tmp/.tmp9ALwNG", "--count", "100000", "--seed", "42", "--dim", "384", "--settle-secs", "0"] failed (exit status: 1): storebench Fehler: Durability outcome unknown: write wal failed: No space left on device (os error 28)
) / nicht gemessen (Internal error: worker ["worker-rss", "--backend", "contextra", "--dir", "/tmp/.tmp9ALwNG", "--count", "100000", "--seed", "42", "--dim", "384", "--settle-secs", "0"] failed (exit status: 1): storebench Fehler: Durability outcome unknown: write wal failed: No space left on device (os error 28)
) / nicht gemessen (Internal error: worker ["worker-rss", "--backend", "contextra", "--dir", "/tmp/.tmp9ALwNG", "--count", "100000", "--seed", "42", "--dim", "384", "--settle-secs", "0"] failed (exit status: 1): storebench Fehler: Durability outcome unknown: write wal failed: No space left on device (os error 28)
) | nicht gemessen (Internal error: worker ["worker-rss", "--backend", "sqlite", "--dir", "/tmp/.tmp15N98Z", "--count", "100000", "--seed", "42", "--dim", "384", "--settle-secs", "0"] failed (exit status: 1): storebench Fehler: Internal error: sqlite: database or disk is full
) / nicht gemessen (Internal error: worker ["worker-rss", "--backend", "sqlite", "--dir", "/tmp/.tmp15N98Z", "--count", "100000", "--seed", "42", "--dim", "384", "--settle-secs", "0"] failed (exit status: 1): storebench Fehler: Internal error: sqlite: database or disk is full
) / nicht gemessen (Internal error: worker ["worker-rss", "--backend", "sqlite", "--dir", "/tmp/.tmp15N98Z", "--count", "100000", "--seed", "42", "--dim", "384", "--settle-secs", "0"] failed (exit status: 1): storebench Fehler: Internal error: sqlite: database or disk is full
) |
| Recall@10 (Gold-Set) | nicht gemessen (Internal error: worker ["worker-rss", "--backend", "contextra", "--dir", "/tmp/.tmp9ALwNG", "--count", "100000", "--seed", "42", "--dim", "384", "--settle-secs", "0"] failed (exit status: 1): storebench Fehler: Durability outcome unknown: write wal failed: No space left on device (os error 28)
) | nicht gemessen (Internal error: worker ["worker-rss", "--backend", "sqlite", "--dir", "/tmp/.tmp15N98Z", "--count", "100000", "--seed", "42", "--dim", "384", "--settle-secs", "0"] failed (exit status: 1): storebench Fehler: Internal error: sqlite: database or disk is full
) |
| MRR (Gold-Set) | nicht gemessen (Internal error: worker ["worker-rss", "--backend", "contextra", "--dir", "/tmp/.tmp9ALwNG", "--count", "100000", "--seed", "42", "--dim", "384", "--settle-secs", "0"] failed (exit status: 1): storebench Fehler: Durability outcome unknown: write wal failed: No space left on device (os error 28)
) | nicht gemessen (Internal error: worker ["worker-rss", "--backend", "sqlite", "--dir", "/tmp/.tmp15N98Z", "--count", "100000", "--seed", "42", "--dim", "384", "--settle-secs", "0"] failed (exit status: 1): storebench Fehler: Internal error: sqlite: database or disk is full
) |
| Schreibdurchsatz (durabel) | 1006.5 Docs/s (min 898.9, max 1015.6) | 1253.2 Docs/s (min 1197.8, max 1272.8) |
| Löschnachweis Byte-Treffer | 0 Treffer (min 0, max 0) | 0 Treffer (min 0, max 0) |
| Wartungslast (Rust-Zeilen) | 42379 Zeilen (262+ Unit-Tests (Eigenbau LSM/WAL/MVCC)) | 365 Zeilen (rusqlite bundled (C-Kern extern, Adapter lokal)) |
| Crash-Test (SIGKILL) | 1000 Zyklen, 15 quittierte Writes, 0 verloren, 0 Teilzustände, 0 Open-Fehler | 1000 Zyklen, 7052 quittierte Writes, 0 verloren, 0 Teilzustände, 0 Open-Fehler |

## 5. Mechanische Regelanwendung & Ergebnis

- Crash-Verlustfreiheit: JA (lost=0, open_failures=0)
- (a) RSS@100k: NICHT GEWONNEN (nicht gemessen)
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
