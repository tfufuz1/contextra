# Werkzeuge für Contextra (`tools/`)

Ein Einstieg für alles: `tools/ctx.py`. Ohne Argument zeigt es alle Aktionen, jede Aktion reicht ihre Argumente an das Einzelskript durch.

```sh
python3 tools/ctx.py                     # Übersicht aller Aktionen
python3 tools/ctx.py doku                # alle Kontextdokumente nach docs/kontext/ erzeugen
python3 tools/ctx.py checks              # alle schnellen Gates ohne Cargo
python3 tools/ctx.py <aktion> --help     # Optionen einer Aktion
```

| Ordner | Inhalt | Aktionen in `ctx.py` |
| --- | --- | --- |
| `extract/` | Code-Kontext, Signaturen, Kopplung, Funktionsinventar, Workspace-Karte | `kontext`, `kopplung`, `funktionen`, `crate`, `karte` |
| `audit/` | Diagnosen am Quellcode (berichten, ändern nichts am Code) | `panics`, `unsafe`, `unsafe-spur`, `muster`, `toter-code`, `toter-code-probe`, `ringe`, `budget` |
| `bench/` | Messen und Verifizieren | `bench`, `bench-micro`, `bench-scale`, `bench-compare`, `bench-verify`, `bench-doctor`, `bench-nacht` |
| `checks/` | Gates mit Exit-Code | `check-doku`, `check-loeschen`, `check-faults`, `check-bench`, `check-git`, `check-release` |
| `cc/` | Cargo-Gates mit knapper Ausgabe, siehe unten | direkt aufrufen |
| `tests/` | Tests der Python-Werkzeuge | `python3 -m unittest discover -s tools/tests` |

**Generierte Berichte (`D-119`)** werden nie eingecheckt. Standardziel ist `target/reports/`; nur `ctx.py doku` schreibt nach `docs/kontext/`, das in `.gitignore` steht.

---

# Benchmark- & Audit-Leitfaden

Dieser Leitfaden erklärt, wie du auf deinem Gerät (**AMD Ryzen 5 3500U, ~9,7 GiB RAM, Laptop-Thermik, NVMe ext4**) sowohl **vollautomatische Über-Nacht-Läufe** als auch **gezielte Einzel-Benchmarks und Audits** ausführst.

> Ein roter Check oder ein defektes Einzel-Crate würgt die restlichen Messungen nicht ab. Jede Messung wird mit Hardware-Telemetrie (`CLEAN` / `DEGRADED` / `INVALID`) bewertet.

---

## 1. Über-Nacht-Komplettlauf (Empfohlen für nachts)

Das Skript [`bench_overnight.py`](bench/bench_overnight.py) kombiniert **Audit + `fsync`-Nachweis + alle Microbenchmarks + Skalierung + Stress-Tests + zeitbudgetierte Deep-Checks** in einem einzigen Durchlauf und erzeugt am Ende einen zentralen Morgen-Bericht (`REPORT.md`).

### Schritt A: Vorbereitung vor dem Schlafengehen (1–2 Minuten)

1. **Systemzustand prüfen:**
   ```bash
   python3 tools/bench/bench_doctor.py
   ```
2. **Optional (empfohlen für `CLEAN`-Messungen ohne Swap-Rauschen):**
   - Browser/IDE schließen und Swap einmal leeren:
     ```bash
     sudo swapoff -a && sudo swapon -a
     ```
   - Kühlungs-/Lüfter-Modus aktivieren (verhindert 90–103 °C Drosselung über Nacht):
     ```bash
     sudo ./tools/bench/thermal_protect.sh llm-mode
     ```
   - Falls der freie Plattenplatz unter 15 GiB fällt (`target/debug` belegt oft ~89 GiB):
     ```bash
     rm -rf target/debug
     ```

### Schritt B: Über-Nacht-Lauf starten (in `tmux` oder mit `nohup`)

**Variante 1 — Kompletter Audit + alle Benchmarks + Stress + Deep-Checks (max. 8 Stunden):**
```bash
tmux new -s bench
python3 tools/bench/bench_overnight.py --profil laptop --compare-prev --max-hours 8
```
*(In `tmux` mit `Strg+B`, dann `D` abkoppeln; später wieder anhängen mit `tmux attach -t bench`.)*

**Variante 2 — Ohne `tmux` im Hintergrund via `nohup`:**
```bash
nohup python3 tools/bench/bench_overnight.py --profil laptop --compare-prev --max-hours 8 > overnight.log 2>&1 &
tail -f overnight.log
```

**Variante 3 — Schnellerer Nachtlauf ohne `deep` (kein Miri/ASan/TSan/Fuzz, ~1–2 Stunden):**
```bash
python3 tools/bench/bench_overnight.py --profil laptop --no-deep --compare-prev
```

**Variante 4 — Nach Abbruch oder Zeitbudget-Ende am nächsten Tag nahtlos fortsetzen:**
```bash
python3 tools/bench/bench_overnight.py --profil laptop --resume-latest
```

### Was am Morgen zu öffnen ist

Alle Ergebnisse landen unter `evidence/overnight-<DATUM>-<COMMIT>/`:
- **`REPORT.md`** ← **Zuerst öffnen!** Enthält die Übersicht aller 6 Phasen, Thermik/Speicherplatz Start→Ende und die wichtigsten Kennzahlen.
- `00_preflight/doctor.json` — Hardware-, Thermik-, Swap- und `fsync`-Check.
- `01_static/summary.md` & `01_static/clippy_by_crate.csv` — `fmt`, Per-Crate `clippy --no-deps`, `deny`, `audit`, `strace`-`fsync`-Nachweis.
- `02_micro/summary.md`, `bench_results.csv`, `telemetry.csv` — Alle Criterion-Microbenchmarks inkl. `CLEAN`/`DEGRADED`/`INVALID`.
- `03_scale/summary.md` & `scale_curve.csv` — Retrieval-Genauigkeit & `scale-100k`-Skalierungskurve.
- `04_stress/summary.md` — Release-Testläufe via `cargo-nextest`.
- `05_deep/summary.md` — Loom, Miri, ASan, TSan, Fuzz.
- `06_vergleich.md` — Automatischer 3×MAD-Regressionsvergleich zum vorherigen Nachtlauf (bei `--compare-prev`).

---

## 2. Benchmark-Skripte und Gates im Detail

| Skript | Zweck | Wann nutzen? |
| --- | --- | --- |
| [`bench_overnight.py`](bench/bench_overnight.py) | Vollautonomer Audit- & Benchmark-Lauf über Nacht | Über Nacht / nach größeren Änderungen |
| [`bench_doctor.py`](bench/bench_doctor.py) | Hardware-, Thermik-, Live-Swap-I/O-, `fsync`- & `target/`-Check | Vor jeder Messung (5 Sek.) |
| [`bench_micro.py`](bench/bench_micro.py) | Gezielte Criterion-Microbenchmarks (`--crate`, `--bench`, `--filter`) | Tagsüber für gezielte Performance-Messung |
| [`bench_scale.py`](bench/bench_scale.py) | Retrieval- & `scale-100k`-Skalierungskurve mit RSS-Watchdog | Wenn Skalierung oder Recall geprüft wird |
| [`bench_verify.py`](bench/bench_verify.py) | Isolierte Audit-Suites (`static`, `fsync`, `stress`, `loom`, `miri`, `asan`, `tsan`, `fuzz`) | Gezielte Code-/Durability-/Concurrency-Prüfung |
| [`bench_compare.py`](bench/bench_compare.py) | 3×MAD-Regressionsvergleich & `evidence/`-Dashboard | Vor/Nach Vergleich zweier Läufe |
| [`bench_all.py`](bench/bench_all.py) | Klassischer Gesamtorchestrator (v3, mit `--profil laptop` & `--resume-latest`) | Alternative zu `bench_overnight.py` |
| [`setup_bench_env.sh`](bench/setup_bench_env.sh) | Shell-Preflight (`source tools/bench/setup_bench_env.sh` setzt `TMPDIR`/`BENCH_DATA_DIR`/`CARGO_BUILD_JOBS`) | Für manuelle `cargo bench`-Befehle |
| [`bench_inventory_gate.py`](checks/bench_inventory_gate.py) | Prüft, ob alle Criterion-Benches `harness = false` in `Cargo.toml` haben | Bei neuen Benchmarks |
| [`check_git_hygiene.sh`](checks/check_git_hygiene.sh) | Verhindert Keys, `tmp/` oder `criterion/` im Git-Index | Vor `git commit` |
| [`docs_consistency.py`](checks/docs_consistency.py) | Doku-Konsistenz K1–K10 (Kennungen, Dateiverweise, Workspace-Karte, veraltete Namen, abgeschaffte Steuerdateien, offene Formulierungen, Löschversprechen, `STORE_FORMAT`, Backlogs); `--self-test` fährt je Prüfung eine Rot-Probe |

---

## 3. Feingranulare Einzeltests (für tagsüber)

### System-Check & Umgebung
```bash
python3 tools/bench/bench_doctor.py
# oder für die aktuelle Shell:
source tools/bench/setup_bench_env.sh
```

### Einzelnes Crate oder einzelner Benchmark
```bash
# Alle verfügbaren Benchmarks auflisten:
python3 tools/bench/bench_micro.py --list

# Nur Store WAL-Benchmark messen:
python3 tools/bench/bench_micro.py --crate store --bench wal_bench --profil laptop

# Nur einen bestimmten Criterion-Filter messen und mit vorherigem Lauf vergleichen:
python3 tools/bench/bench_micro.py --crate store --bench redb_comparative_bench --filter sequential_write --profil laptop --compare evidence/micro-ALT
```

### Skalierung & Retrieval
```bash
# Schneller Test (1.000 Docs):
python3 tools/bench/bench_scale.py --preset tiny

# Laptop-Leiter (2k, 10k, 25k Docs, Dim 128, Speicherlimit ~4,5 GiB):
python3 tools/bench/bench_scale.py --preset laptop
```

### Static-Gates, `fsync`-Nachweis & Stress-Tests
```bash
# Nur Static-Checks (inkl. Per-Crate Clippy) + strace fsync-Nachweis:
python3 tools/bench/bench_verify.py --suites static,fsync

# Nur Stress-Tests für ausgewählte Crates (nutzt cargo-nextest + Fast-Build):
python3 tools/bench/bench_verify.py --suites stress --crates store,vector --profil laptop

# Gezielte Deep-Checks (z. B. nur Loom + Miri für store und simd; `mvcc` ist seit dem Umzug nach `store/src/txn/` kein Crate mehr):
python3 tools/bench/bench_verify.py --suites loom,miri --crates store,simd --profil laptop
```

### Ergebnisse vergleichen & Übersicht anzeigen
```bash
# Alle bisherigen Läufe in evidence/ als Tabelle anzeigen:
python3 tools/bench/bench_compare.py --overview evidence/

# Zwei Läufe direkt vergleichen (Exit 1 bei Regression > 10 % und > 3xMAD):
python3 tools/bench/bench_compare.py --compare evidence/ALT evidence/NEU
```

---

## 4. Ergebnisse richtig interpretieren

Jeder Messschritt trennt sauber zwischen **Programmlauf (`status`)** und **physikalischer Messqualität (`qualitaet` in `telemetry.csv`)**:

- **`CLEAN`:** Kein Swap-Paging (`swap_io_seiten = 0`), CPU-Temperatur `< 88 °C`, ruhige Host-Last und (bei Durability-Crates) wirksames `fsync` auf echtem Blockgerät (`ext4`/`xfs`).
- **`UNGEPRUEFT`:** Keine Störung beobachtet, aber eine Bedingung ist nicht prüfbar (z. B. Turbo-Zustand in VMs). Der Grund steht in `hinweise`; nur eingeschränkt belastbar.
- **`DEGRADED`:** Leichtes Swap-Paging (`1..255` Seiten), thermische Spitze `>= 88 °C`, erhöhte Host-Last oder hohe Streuung (`CV > 30 %`). Die Zahlen zeigen die Größenordnung, taugen aber nicht für enge Regressions-Gates.
- **`INVALID`:** Aktives Swap-Thrashing (`>= 256` Seiten) während der Messung oder wirkungsloses `fsync` (z. B. `tmpfs` / `eatmydata`) bei einem Durability-Crate.

**Wichtig:** Ruhender Desktop-Swap (z. B. 900 MiB belegt, aber `0` Seiten Swap-I/O während der Messung) macht eine Messung **nicht** ungültig und blockiert den Lauf nicht mehr — erst echtes Paging während der Messung stuft die Qualität herab.

---

## 5. Wichtige Hinweise für dieses Gerät

1. **Thermisches Cooldown:** Alle Mess-Runner warten vor Benchmarks automatisch, bis die CPU unter `80–82 °C` abgekühlt ist (konfigurierbar über `--cool-target-c` / `--cool-wait-sec`, abschaltbar mit `--no-cooldown`).
2. **Speicherplatz im Blick behalten:** `bench_overnight.py` stoppt rechtzeitig vor dem Volllaufen der NVMe (`--min-free-gb 6.0`, Status `SKIPPED_DISK`).
3. **Ehrliche Durability (D-01):** `CONTEXTRA_BENCH_ALLOW_FAST_FS` wird niemals automatisch gesetzt. Alle Datenverzeichnisse (`BENCH_DATA_DIR`, `TMPDIR`) zeigen standardmäßig auf `<REPO>/target/bench-data` auf `/dev/nvme0n1p3` (`ext4`).
4. **Tests der Tools selbst ausführen:**
   ```bash
   python3 -m unittest discover -s tools/tests -v
   ```

---

## 6. `tools/cc/`: knappe Ausgabe für Claude Code

Die Skripte in `tools/cc/` schreiben die volle Ausgabe nach `target/cc-logs/` und zeigen auf stdout nur eine Zeile je Schritt (`OK`/`FAIL` mit Sekunden). Bei `FAIL` folgen höchstens 60 gefilterte Fehlerzeilen und der Log-Pfad. Exit-Code ungleich 0 bei Fehlschlag.

| Skript | Zweck |
| --- | --- |
| `tools/cc/gate.sh fast` | `fmt --check` und `cargo check` |
| `tools/cc/gate.sh lint` | Clippy Standard (`-D warnings`), Zero-Panic-Lauf und Clippy für Code hinter Features (`fault-injection`, `simd-avx512`, Ingest-Formate) |
| `tools/cc/gate.sh test <filter>` | `cargo nextest run` (Fallback `cargo test`); `-p <crate>` ist durchreichbar |
| `tools/cc/gate.sh arch` | Ring-, Unsafe- und Kanten-Gate (`contextra-arch-tests`) |
| `tools/cc/gate.sh ci [loom] [e2e]` | Alle Pflicht-Gates aus `CLAUDE.md`; stoppt beim ersten `FAIL` |
| `tools/cc/lookup.sh <ID>` | Sucht `D-xx`, `E-xx`, `B-xx` … in SPEC, Entscheidungen und Backlog, Befundkennungen (`ST-xx`) ersatzweise im Code |
| `tools/cc/spec.sh <Nr> [--head N]` | Gibt einen Abschnitt aus `docs/SPEC.md` aus, z. B. `5.2` |
| `tools/backlog.py [crate] [--alle]` | Zeigt offene Arbeit aller Backlogs, nach Priorität und mit aufgelösten Abhängigkeiten (`D-194`) |
| `tools/cc/iso.sh <kommando …>` | Führt ein Kommando mit hartem Speicherlimit, zwei Kernen und Testdaten auf der Platte aus; meldet Laufzeit und Speicherspitze. Bis zu drei Läufe zugleich (`ISO_SLOTS`), solange der freie Speicher reicht, sonst wartet der Aufruf. `ISO_VORRANG=1` lässt einen wartenden Lauf vor allen anderen starten, nur für den kritischen Pfad. Messungen und Tests mit Zeitschranken mit `ISO_ALLEIN=1` starten |

Die Skripte laufen nicht in `.github/workflows/ci.yml`. Die CI ruft die Befehle weiterhin direkt auf.

## Messrechner einrichten

`sudo tools/system/messrechner.sh install` schaltet Turbo dauerhaft aus (Hitze, Reproduzierbarkeit) und setzt die Speicher-Parameter für zram. `status` zeigt den Ist-Zustand, `remove` macht es rückgängig.
