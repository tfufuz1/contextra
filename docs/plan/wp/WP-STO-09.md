---
title: "WP-STO-09 Commit-Telemetrie und gültige Messung (FND-STO-15, FND-STO-19, FND-STO-20)"
kind: wp
status: offen
id: WP-STO-09
verified_at: null
spec_basis: d9ebd1192
source: Store-Spez. Teil 2
---

# WP-STO-09 — Commit-Telemetrie und gültige Messung (FND-STO-15, FND-STO-19, FND-STO-20)

**Ziel:** Jede weitere Optimierung wird gegen gemessene Stufenanteile entschieden, nicht gegen Hypothesen. Dieses Paket **blockiert** WP-STO-11.

1. **Stufen-Histogramme** über den vorhandenen `metrics_sink` (Zeit über den injizierten `Clock`, nicht `Instant::now`, siehe `clippy.toml`). Neue Namen `lsm_commit_stage_seconds{stage=…}` mit den Stufen `mutex_wait`, `validate`, `prepare` (Seq + HMAC), `linger` (Timer/Gruppenwarten), `wal_ack` (Enqueue bis Ack = Write + fsync + Flusher-Fenster), `apply`, `total`. Kosten bei `NoopMetricsSink`: eine Clock-Lesung je Stufe; Gate: Median `commit_cpu_100ops` (WP-STO-12) ändert sich < 3 %.
2. **Flusher-Stufen** (`wal/flusher.rs`): `flusher_window_wait`, `flusher_write`, `flusher_fsync`, `flusher_batch_size`. Damit ist FND-STO-13(b) von `fsync` getrennt messbar.
3. **Bench `lsm_commit_probe`** (neu, `benches/`): ein Writer, 1 000 Commits à 1 Put, `iter_custom`, ein Kollektor-Sink liefert je Stufe Median/p99. Läuft in vier Zellen: Medium {validiert, `tmpfs`} × Konfiguration {Default, Fenster 0 + Flusher 0}. **Entscheidungsbaum:** `linger + flusher_window_wait` > 50 % von `total` ⇒ WP-STO-10 reicht für Etappenziel; `wal_ack − flusher_window_wait` dominiert ⇒ Medium/fsync bzw. `spawn_blocking`-Hops (WP-STO-01/FND-STO-03); `mutex_wait` dominiert unter Mehr-Writer-Last ⇒ WP-STO-11; `apply`/`prepare` dominieren ⇒ WP-STO-12.
4. **Trennexperiment für K1** (30 Minuten): `T(n) = open + n·c` mit `lsm_concurrency` bei 1 Writer und n ∈ {1, 10, 100} Commits; Achsenabschnitt = Öffnen+Drop, Steigung = Commit. Ergebnis ins Dokument zurückschreiben.
5. **Bench-Korrekturen** (FND-STO-19): `lsm_concurrency` nach `iter_custom` (Setup/Teardown außerhalb der Zeitnahme, Beispiel in Plan D1), TxId ab 1 vergeben, `lsm_open_close` als eigener Bench; `redb_comparative` mit Matrix {`Full`, `WalNoHmac`} × {Memtable 1 MiB, 64 MiB}, Ergebnis je Zelle getrennt ausgewiesen; Baselines als Datei `benchmarks/baselines/store_*.json` (Median, MAD), nicht als Kommentar.
6. **Mediengate:** Jeder Durability-Bench im Store ruft `require_real_fsync()` (Plan WP-C5) und schreibt Dateisystemtyp und `fsync`-Median in seine Ausgabe. Auf `tmpfs`/wirkungslosem fsync ist das Ergebnis `UNGÜLTIG`.

**Akzeptanz:** Stufenverteilung für Default und für `window 0` auf validiertem Medium liegt vor; K1-Experiment ausgewertet; Hypothese FND-STO-15 ist entweder bestätigt oder widerlegt und im Dokument vermerkt.
