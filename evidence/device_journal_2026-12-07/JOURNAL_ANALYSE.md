# Geräte-Journal & Absturz-/Telemetrie-Analyse (2026-12-07)

Erstellt aus `journalctl`, `/sys/class/hwmon`, `/sys/class/thermal`, `/proc/meminfo`, `swapon`/`zramctl` sowie den vorherigen Benchmark-Evidenzen unter `evidence/bench-*`.

## 1. Hardware-Profil & aktuelle Systemwerte

- **CPU:** AMD Ryzen 5 3500U with Radeon Vega Mobile Gfx (4 Kerne / 8 Threads)
- **RAM:** 9,7 GiB gesamt (`MemTotal`), zum Diagnosezeitpunkt 6,9 GiB belegt, nur **1,8–2,7 GiB verfügbar** (`MemAvailable`)
- **Swap:** 17 GiB gesamt (davon 4,8 GiB `zram0`), **7,1 GiB belegt**
- **NVMe:** `SAMSUNG MZALQ512HALU-000L2` (476,9 GiB; `/home` 152 GiB frei)
- **Thermik (Leerlauf/leichte Last):**
  - `k10temp` (`hwmon5`): **99,4 °C**
  - `acpitz` (`hwmon1` / `thermal_zone0`): **95,0–100,0 °C**
  - `amdgpu` (`hwmon4`): **99,0 °C**
  - Lüfter (`hwmon6/fan1_input`): 3100 RPM
  - `scaling_governor`: `performance`, AMD-Boost (`cpufreq/boost`): `1` (aktiv)

## 2. Befunde aus dem Geräte-Journal (`journalctl`)

- **Hinweis zu Zugriffsrechten:** Der Benutzer `freddy` ist nicht Mitglied der Gruppen `adm` oder `systemd-journal`; Kernel-Ringpuffer (`dmesg` / `journalctl -k`) sind daher ohne `sudo` gesperrt. Alle benutzerseitigen Systemd-Journaldaten und Boot-Historien wurden vollständig gesichert.
- **Boot-Historie (`journal_boots.txt`):**
  - Boot `-1`: `2026-12-06 08:37:19 CET` bis `2026-12-06 09:29:40 CET` (Abbruch/Neustart 4 Minuten nach letztem Update von `bench-20261206T073813Z-492100b77`).
  - Boot `0`: `2026-12-06 13:46:19 CET` bis laufend (`2026-12-07 02:39 CET`).
- **Speicher-/Swap-Druck in User-Slices (`journal_crash_memory_thermal.txt`):**
  - Parallele Desktop-Workloads (z. B. `app-firefox` mit 6,6 GiB Peak / 5,6 GiB Swap, `app-chromium` 4,7 GiB Peak, `app-org.kde.konsole` 4,2 GiB Peak) belegen bereits einen Großteil des 9,7-GiB-RAMs und treiben den Swap auf > 6–7 GiB.

## 3. Ursachenanalyse der bisherigen Benchmark-Abstürze (aus `evidence/bench-*`)

1. **Thermische Überhitzung bis TjMax (105 °C):**
   - `bench-20261205T192241Z-492100b77`: `bench__checkpoint__checkpoint_bench` erreichte **104,1 °C**, `bench__bench__competitive_kv` **100,4 °C**, `bench__crypto__crypto_benchmarks` **98,9 °C**.
   - `bench-20261207T012643Z-5e734d857`: `bench__bench__competitive_kv` erreichte **104,5 °C** (Schwelle `88,0 °C`).
   - Im bisherigen Skript gab es **keinen** aktiven Thermik-Wächter während laufender Prozesse (weder `SIGSTOP`/`SIGCONT`-Abkühlpause noch Notabbruch vor 105 °C) und **keinen** Cooldown vor `build`-, `stress`-, `check`- und `deep`-Schritten.
2. **Monolithische Schritte ohne feingranulare Zerlegung:**
   - `bench-20261206T073813Z-492100b77`: `stress__store` lief **2577,5 s (43 Minuten)** am Stück (6 Läufe × 698 Tests + Doctests) in einem einzigen Schritt; 104 nachfolgende Schritte blieben `PENDING`, bevor das System bei `09:29 CET` neu startete.
   - `bench-20261207T012643Z-5e734d857`: `bench__bench__competitive_kv` führte alle 10 Benchmarks in einem 667-s-Prozess aus und verursachte **466.420 Swap-I/O-Seiten** und **111.413 Major Faults** (`MemAvailable` fiel auf 1330,5 MiB).
3. **Fehlende `build`-Trennung bei `--gruppen bench` und unbegrenzte `CARGO_BUILD_JOBS`:**
   - Bei `--gruppen bench` wurden `build__*`-Schritte aus dem Plan gefiltert, sodass `cargo bench` im Messschritt `bench__bench__competitive_kv` zunächst **6m 13s** lang kompilierte (`failures.md`).
   - `CARGO_BUILD_JOBS` wurde nur in `make_stress` dynamisch begrenzt, nicht vor jedem Build/Bench/Clippy-Schritt.

## 4. Gesicherte Dateien in diesem Verzeichnis

- `journal_boots.txt` — Übersicht aller Boots im Journal
- `journal_errors_all_boots.txt` — Fehler (`err..emerg`) über die Boots
- `journal_boot_0_tail.txt`, `journal_boot_-1_tail.txt`, `journal_boot_-2_tail.txt` — Auszüge der letzten 3 Boots
- `journal_crash_memory_thermal.txt` — Gefilterte Einträge zu Speicher, Swap, Crash, Shutdown, Thermik
- `system_snapshot.txt` — Aktueller Hardware-, Speicher-, Swap-, Thermal-, Governor- und Disk-Snapshot
