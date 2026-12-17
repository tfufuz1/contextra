# Contextra Benchmark-, Audit- und Verifikations-Werkzeuge

Dieses Handbuch beschreibt die hardware-angepassten, fehlertoleranten Mess- und Audit-Werkzeuge unter `tools/`. Sie sind speziell auf Ressourcen-schonende Messungen (z. B. 4-Kern/8-Thread-Laptop mit 9–10 GiB RAM, aktivem Desktop-Swap und thermischem Limit ~90 °C) ausgelegt, ohne Messergebnisse zu verfälschen.

## Grundprinzipien

1. **Unverfälschte Durability (D-01):** `CONTEXTRA_BENCH_ALLOW_FAST_FS` wird niemals automatisch gesetzt. Alle Durability-Benchmarks laufen über `BENCH_DATA_DIR` und `TMPDIR` auf einem echten Blockgerät (Standard: `<REPO>/target/bench-data`).
2. **Kein Komplett-Abbruch bei Einzel- oder Umgebungsproblemen:** Ein kaputtes Crate (z. B. `contextra-crypto` bei Clippy oder `contextra-vector` unter `--features experimental-diskann`) oder ruhender Desktop-Swap (0 Seiten Swap-I/O) bricht nie die gesamte Suite ab.
3. **Ehrliche Qualitätsstufen pro Schritt (`telemetry.csv`):**
   - `CLEAN`: kein Swap-I/O, Temperatur unter Drosselungsschwelle (`< 88 °C`), ruhige Host-Last, wirksames `fsync` (für Durability-Crates).
   - `DEGRADED`: leichtes Swap-Paging (`1..255` Seiten), thermische Spitze `>= 88 °C`, erhöhte Host-Last oder `CV > 30 %`.
   - `INVALID`: aktives Swap-Thrashing (`>= 256` Seiten) oder wirkungsloses `fsync` auf einem Durability-Crate.
4. **Crash-Sicherheit:** Alle Reports (`results.json`, `summary.md`, `bench_results.csv`, `scale_curve.csv`, `telemetry.csv`) werden atomar geschrieben und nach jedem Einzelschritt aktualisiert.

---

## Die 6 Werkzeuge im Überblick

| Werkzeug | Zweck | Typischer Aufruf |
| --- | --- | --- |
| `tools/bench/bench_doctor.py` | Preflight: CPU, Thermik, Live-Swap-I/O, `fsync`-Latenz, `target/`-Größe, Toolchains | `python3 tools/bench/bench_doctor.py` |
| `tools/bench/bench_micro.py` | Feingranulare Criterion-Benchmarks pro Crate / Bench / Regex-Filter | `python3 tools/bench/bench_micro.py --crate store --bench wal_bench --profil laptop` |
| `tools/bench/bench_scale.py` | Skalierungskurve (`scale-100k`) & Retrieval/ANN-Harness mit RSS-Watchdog | `python3 tools/bench/bench_scale.py --preset laptop` |
| `tools/bench/bench_verify.py` | Static-Gates (`fmt`, per-crate `clippy --no-deps`, `deny`, `audit`), `fsync`-strace, Stress (Nextest + Feature-Fallback), Deep (`loom`, `miri`, `asan`, `tsan`, `fuzz`) | `python3 tools/bench/bench_verify.py --suites static,fsync` |
| `tools/bench/bench_compare.py` | 3×MAD-Regressionsgate inkl. Telemetrie-Vergleich & Evidenz-Dashboard | `python3 tools/bench/bench_compare.py --overview evidence/` |
| `tools/bench/bench_all.py` | Gesamtorchestrator (v3) mit `--profil laptop`, Cooldown, `--resume-latest` | `python3 tools/bench/bench_all.py --profil laptop` |

### Wann ein Ergebnis zählt

`bench_all.py` meldet nur, was es nachweisen kann:

- **Medium:** Geprüft wird das Verzeichnis, in das der Schritt wirklich schreibt. Ohne wirksames `fsync` (z. B. `tmpfs`) ist das Ergebnis `UNGUELTIG`. `full_audit.py` startet dann gar nicht.
- **Wärme:** Builds und Tests pausieren, bis das Gerät die Fortsetz-Temperatur erreicht (höchstens 15 Minuten). Kühlt es nicht ab oder wird eine Messung zu heiß, wird der Schritt bis zu zweimal wiederholt; danach läuft der Rest weiter. Messungen werden nie pausiert.
- **Prozessbaum:** Speicherlimit, Pause und Abbruch gelten für alle Prozesse der Sitzung, auch für Tests unter `cargo nextest`.
- **Leere Nachweise:** Ein Testfilter ohne Treffer, eine fehlende `storebench`-Größe oder noch lesbare gelöschte Daten sind `FAIL`. Weniger als 3.500 bestätigte Schreibvorgänge gelten nicht als Absturznachweis.
- **Fortsetzen:** `--resume` verlangt denselben Quellstand und dasselbe Profil. Reine Doku-Commits stören nicht.

---

## Typische Arbeitsabläufe auf schwacher Hardware

### 1. Systemzustand vor der Messung prüfen
```bash
python3 tools/bench/bench_doctor.py
```
Zeigt u. a. ob `target/debug` unnötig viel Platz belegt, ob Swap aktiv paginiert oder nur ruht, und welches `--profil` sowie `CARGO_BUILD_JOBS` sicher sind.

### 2. Gezielten Microbenchmark mit Vergleich gegen Baseline fahren
```bash
python3 tools/bench/bench_micro.py --crate store --bench redb_comparative_bench --filter sequential_write --profil laptop
```
- Wartet automatisch bis CPU-Temperatur `<= 82 °C` (abschaltbar mit `--no-cooldown`).
- Berechnet `CARGO_BUILD_JOBS` vor dem Build dynamisch aus `MemAvailable`.
- Vergleicht bei `--compare <alter_lauf>` automatisch mit 3×MAD und Telemetrie-Warnung.

### 3. Skalierungskurve ohne OOM messen
```bash
python3 tools/bench/bench_scale.py --preset laptop
```
Fährt die Stufen `2k`, `10k`, `25k` (Dim 128) unter hartem RSS/Adressraum-Limit. `scale-100k` speichert nach jedem Intervall atomar, sodass auch bei einem Watchdog-Abbruch alle bis dahin gemessenen Intervalle als `PARTIAL` erhalten bleiben.

### 4. Statische Audits & Stress-Tests isoliert ausführen
```bash
# Nur statische Gates (inkl. per-crate clippy --no-deps) + strace fsync-Nachweis:
python3 tools/bench/bench_verify.py --suites static,fsync

# Stress-Tests via cargo-nextest mit RAM-schonendem Fast-Build (LTO=off nur fuer Tests):
python3 tools/bench/bench_verify.py --suites stress --crates mvcc,store,vector --profil laptop
```

### 5. Voll-Lauf mit Unterbrechungs-Resume
```bash
python3 tools/bench/bench_all.py --profil laptop
# Nach Abbruch oder Timeout nahtlos fortsetzen:
python3 tools/bench/bench_all.py --profil laptop --resume-latest
```
