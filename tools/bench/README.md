# Contextra Benchmark-, Audit- und Verifikations-Werkzeuge

Dieses Handbuch beschreibt die hardware-angepassten, fehlertoleranten Mess- und Audit-Werkzeuge unter `tools/`. Sie sind speziell auf Ressourcen-schonende Messungen (z. B. 4-Kern/8-Thread-Laptop mit 9–10 GiB RAM, aktivem Desktop-Swap und thermischem Limit ~90 °C) ausgelegt, ohne Messergebnisse zu verfälschen.

## Grundprinzipien

1. **Unverfälschte Durability (D-01):** `CONTEXTRA_BENCH_ALLOW_FAST_FS` wird niemals automatisch gesetzt. Alle Durability-Benchmarks laufen über `BENCH_DATA_DIR` und `TMPDIR` auf einem echten Blockgerät (Standard: `<REPO>/target/bench-data`).
2. **Kein Komplett-Abbruch bei Einzel- oder Umgebungsproblemen:** Ein kaputtes Crate (z. B. `contextra-crypto` bei Clippy oder `contextra-vector` unter `--features experimental-diskann`) oder ruhender Desktop-Swap (0 Seiten Swap-I/O) bricht nie die gesamte Suite ab.
3. **Ehrliche Qualitätsstufen pro Schritt (`telemetry.csv`):**
   - `CLEAN`: kein Swap-I/O, Temperatur unter Drosselungsschwelle (`< 88 °C`), ruhige Host-Last, wirksames `fsync` (für Durability-Crates).
   - `UNGEPRUEFT`: keine Stoerung beobachtet, aber eine Bedingung ist nicht lesbar (z. B. Turbo-Zustand in VMs); nur eingeschraenkt belastbar.
   - `DEGRADED`: leichtes Swap-Paging (`1..255` Seiten), thermische Spitze `>= 88 °C`, erhöhte Host-Last oder `CV > 30 %`.
   - `INVALID`: aktives Swap-Thrashing (`>= 256` Seiten) oder wirkungsloses `fsync` auf einem Durability-Crate.
4. **Crash-Sicherheit:** Alle Reports (`results.json`, `summary.md`, `bench_results.csv`, `scale_curve.csv`, `telemetry.csv`) werden atomar geschrieben und nach jedem Einzelschritt aktualisiert.

---

## Google Colab (`colab_bench.py` & `contextra_colab.ipynb`)

Vollständige Messung und Kompatibilitätsprüfung auf einer Colab-VM. `bench_all.py` läuft dort unverändert; `colab_bench.py` klont das Repo, entkoppelt den Lauf vom Notebook und spiegelt die Ergebnisse nach Drive.

**Einrichtung (einmal je Rechner):** `uv tool install git+https://github.com/googlecolab/colab-mcp`. Gestartet wird über [`colab_mcp_start.py`](colab_mcp_start.py): Er öffnet statt des leeren Notebooks direkt `contextra_colab.ipynb` (eigene Drive-Kopie: `CONTEXTRA_COLAB_NOTEBOOK=/drive/<id>`) und nutzt Firefox, falls `BROWSER` nicht gesetzt ist.
- Claude Code: [`.mcp.json`](../../.mcp.json) + `enabledMcpjsonServers: ["colab-mcp"]` und freigegebene `mcp__colab-mcp__*`-Tools in [`.claude/settings.json`](../../.claude/settings.json). Für Sitzungen außerhalb des Repos: `claude mcp add -s user colab-mcp -- python3 <Repo>/tools/bench/colab_mcp_start.py`.
- Antigravity CLI: `~/.gemini/config/mcp_config.json`.
- Wiederverwendbares Notebook im Repo: [`tools/bench/contextra_colab.ipynb`](contextra_colab.ipynb) (in Colab über *Datei → Notebook öffnen → GitHub* laden).

Ablauf:

1. `open_colab_browser_connection` öffnet das Notebook. Der Mensch meldet sich im Browser bei Colab an, wählt **Laufzeit → Laufzeittyp ändern** (CPU-Kerne und RAM zählen, die GPU wird nicht genutzt) und verbindet. Beides kann der MCP-Server nicht.
2. Für flüchtigkeitsfeste Ergebnisse in einer Zelle `from google.colab import drive; drive.mount('/content/drive')` ausführen (Zustimmung im Browser).
3. Nach erneutem `open_colab_browser_connection` (Antwort `true`): „Alle ausführen“ im Notebook fährt die vollständige Messung (`--profil max --teile kompat,bench`), wartet auf das Ende, lädt die Ergebnisse herunter und wird bei einem nicht grünen Lauf rot. Von Hand in Code-Zellen:

```sh
!curl -sSfL https://raw.githubusercontent.com/tfufuz1/contextra/main/tools/bench/colab_bench.py -o /content/colab_bench.py
!python3 /content/colab_bench.py start          # Kompatibilitätsmatrix, danach bench_all im Profil max
!python3 /content/colab_bench.py warten         # höchstens 9 Minuten je Aufruf, unter dem MCP-Zeitlimit
!python3 /content/colab_bench.py paket          # tar.gz; herunterladen: from google.colab import files; files.download(...)
```

- **Stand:** gemessen wird, was auf GitHub liegt (`--ref` wählt Branch oder Commit). Lokale Commits vorher pushen.
- **Teile:** `--teile kompat` (Gates, jedes Feature einzeln, aarch64 samt Tests unter QEMU, musl, stabiler Compiler) oder `--teile bench`. Optionen nach `--` gehen an `bench_all.py`, z. B. `-- --profil smoke` für einen Funktionstest.
- **Abbruch:** `start --fortsetzen` setzt bei gleichem Commit fort; grüne Matrix-Schritte werden übersprungen. Nach einem Zurücksetzen der Laufzeit geht das nur mit Drive.
- **Was als Messwert zählt:** nur Zeilen mit `belastbar` ungleich `nein` in `bench_results.csv`. Zeilen aus nicht grünen Schritten und aus dem Profil `smoke` sind `nein`; ein roter Build steht als **BUILD ROT** oben in `summary.md`. `bench_all.py --vergleich A B` und `bench_micro.py --compare` lehnen Läufe von anderer Maschine, anderem Compiler oder anderem Profil mit Exit 2 ab.
- **Exit-Codes:** `status` nennt je Teil (`kompat`, `bench`) den Exit-Code; 0 heißt ohne rote Schritte und ohne Lücken.
- **Aussagekraft:** QEMU prüft aarch64 funktional, nicht die Geschwindigkeit und nicht den Jetson-Kernel. Messwerte einer VM sind keine Baseline für den Entwicklungsrechner.
- Nach dem Lauf die Laufzeit trennen und löschen, sie verbraucht sonst weiter Compute Units.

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

- **Medium:** Geprüft wird das Verzeichnis, in das der Schritt wirklich schreibt. Ohne wirksames `fsync` (z. B. `tmpfs`) ist das Ergebnis `UNGUELTIG`.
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
python3 tools/bench/bench_verify.py --suites stress --crates store,vector --profil laptop
```

### 5. Voll-Lauf mit Unterbrechungs-Resume
```bash
python3 tools/bench/bench_all.py --profil laptop
# Nach Abbruch oder Timeout nahtlos fortsetzen:
python3 tools/bench/bench_all.py --profil laptop --resume-latest
```
