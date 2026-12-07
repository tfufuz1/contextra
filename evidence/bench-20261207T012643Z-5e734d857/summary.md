# Contextra Benchmark und Belastungstest

- Commit `5e734d857` (2026-12-07 02:19:28 +0100), Branch `main`, ungespeicherte Aenderungen: True, Cargo.lock `6b92645ca5b0`, reproduzierbar: NEIN
- Start 2026-12-07T01:26:43+00:00, Dauer 12.5 min, Profil `laptop`, Wiederholungen je Bench 1 (adaptiv bis 5 bei CV > 30 %)
- Host: Linux-7.3.3-1-liquorix-amd64-x86_64-with-glibc2.41 | 8 CPUs | 9 GiB RAM
- CPU: AMD Ryzen 5 3500U with Radeon Vega Mobile Gfx
- Toolchain: rustc 1.89.0 (29483883e 2025-08-04)
- Messverzeichnis: `<REPO>/evidence/bench-20261207T012643Z-5e734d857/tmp`, fsync wirksam: True
- native: False, Overflow-Checks aus: False, tune: False

## Gesamt

- **FAIL**: 1
- **INFO**: 1
- **PASS**: 4

**MESSUNG UNGUELTIG ODER EINGESCHRAENKT:**
- Umgebung: Swap in Benutzung (6478 MiB, I/O=11 Seiten; --tune versucht swapoff, sonst `sudo swapoff -a`)

## Messqualitaet (bench/harness)

- **INVALID** (1): `bench__bench__competitive_kv`

**Warnungen zur Messumgebung:**
- Swap in Benutzung (6478 MiB, I/O=11 Seiten; --tune versucht swapoff, sonst `sudo swapoff -a`)
- RLIMIT_MEMLOCK hard=8192 KiB: mlock(FailClosed) in sys_bench/Compliance-Profil scheitert wahrscheinlich (limits.conf / `ulimit -Hl unlimited`)
- Arbeitsbaum dirty: Lauf nicht exakt reproduzierbar (worktree.patch liegt bei)

## Rote Schritte, Abbrueche und Luecken

| Schritt | Status | Sek | Detail | Log |
|---|---|---|---|---|
| `bench__bench__competitive_kv` | FAIL | 667.4 | 10 Benchmarks x 1 Lauf/Laeufe \| UNGUELTIG: Messumgebung: Swap in Benutzung (6478 MiB, I/O=11 Seiten; --tune versucht swapoff, sonst `sudo swapoff -a`) \| INVALID: aktives Swap-Thrashing waehrend Messung (466420 Seiten); Thermik-Spitze 104.5 C >= 88.0 C \| Quellstand seit Laufbeginn geaendert (Ergebnis | `logs/005_bench__bench__competitive_kv.log` |

## Abdeckungsmatrix (schlechtester Status je Crate; `-` = kein Schritt geplant = Evidenzluecke)

| Crate | stress | loom | miri | asan | tsan | fuzz |
|---|---|---|---|---|---|---|
| bench | - | - | - | - | - | - |

## Criterion: 10 Benchmarks, 0 mit CV > 10 %, 10 NICHT BELASTBAR (CV > 30 % bzw. Einzellauf)

Kennzahl ist der Median der Lauf-Mediane (robust gegen Ausreisser), dazu Min..Max und MAD. Die 30 langsamsten; vollstaendig in `bench_results.csv`, jede Wiederholung in `bench_runs.csv`.

| Crate | Benchmark | Median | min..max | MAD | CV % | Durchsatz | Hinweise |
|---|---|---:|---:|---:|---:|---:|---|
| bench | a_sequential_write_1m/Contextra-LSM/1000000 | 6 s | - | - | - | 1.67e+05 Elem/s | UNGUELTIG: Messbedingungen; EINZELLAUF |
| bench | a_sequential_write_1m/redb/1000000 | 5.58 s | - | - | - | 1.79e+05 Elem/s | UNGUELTIG: Messbedingungen; EINZELLAUF |
| bench | c_mixed_50_50_10k/redb/10000 | 744 ms | - | - | - | 1.34e+04 Elem/s | UNGUELTIG: Messbedingungen; EINZELLAUF |
| bench | c_mixed_50_50_10k/Contextra-LSM/10000 | 520 ms | - | - | - | 1.92e+04 Elem/s | UNGUELTIG: Messbedingungen; EINZELLAUF |
| bench | b_random_read_100k/Contextra-LSM/100000 | 191 ms | - | - | - | 5.22e+05 Elem/s | UNGUELTIG: Messbedingungen; EINZELLAUF |
| bench | b_random_read_100k/redb/100000 | 126 ms | - | - | - | 7.96e+05 Elem/s | UNGUELTIG: Messbedingungen; EINZELLAUF |
| bench | e_recovery_time_1m/Contextra-LSM/1000000 | 8.47 ms | - | - | - | 1.18e+08 Elem/s | UNGUELTIG: Messbedingungen; EINZELLAUF |
| bench | d_scan_10k_range/Contextra-LSM/10000 | 5.54 ms | - | - | - | 1.8e+06 Elem/s | UNGUELTIG: Messbedingungen; EINZELLAUF |
| bench | d_scan_10k_range/redb/10000 | 4.92 ms | - | - | - | 2.03e+06 Elem/s | UNGUELTIG: Messbedingungen; EINZELLAUF |
| bench | e_recovery_time_1m/redb/1000000 | 2.53 ms | - | - | - | 3.95e+08 Elem/s | UNGUELTIG: Messbedingungen; EINZELLAUF |

## Ressourcenverbrauch (Top 12 nach CPU-Zeit)

| Schritt | Wand s | CPU user s | CPU sys s | Spitzen-RSS MiB |
|---|---:|---:|---:|---:|
| `bench__bench__competitive_kv` | 667.4 | 900.9 | 34.8 | 1410.4 |

## Evidenz-Vollstaendigkeit

| Gruppe | geplant | PASS/INFO | rot (FAIL/TIMEOUT/PARTIAL/UNGUELTIG/ABGEBROCHEN) | Luecke (SKIPPED) |
|---|---|---|---|---|
| setup | 5 | 5 | 0 | 0 |
| bench | 1 | 0 | 1 | 0 |

## Nicht gemessen (aus diesem Lauf nicht ableitbar)

- Hybrid-Retrieval gegen bestes Einzelsignal (P1): kein Korpus mit echten Embeddings
- Recall in der Skalierungsleiter (scale-100k misst nur Vektorsuche: Latenz, Einfuegerate, RSS)
- Reranking (keine ONNX-Inferenz)

## Alle Schritte

| Gruppe | Schritt | Status | Sek | CPU s | RSS MiB | Detail |
|---|---|---|---|---|---|---|
| setup | `system_deps` | PASS | 0.0 | 0.0 | 0.0 | cc, git, curl, make vorhanden |
| setup | `rust_toolchain` | PASS | 0.1 | 0.0 | 0.0 | cargo 1.89.0 (c24e10642 2025-06-23) \| Pin 1.89.0 |
| setup | `workspace_metadata` | PASS | 0.1 | 0.0 | 0.0 | 23 Workspace-Crates, 23 ausgewaehlt, target=<REPO>/target |
| setup | `cargo_fetch` | PASS | 0.2 | 0.0 | 0.0 | Abhaengigkeiten offline im Cache vorhanden |
| setup | `messumgebung` | INFO | 83.0 | 0.0 | 0.0 | UNGUELTIG-Modus (--allow-dirty-env): Swap in Benutzung (6478 MiB, I/O=11 Seiten; --tune versucht swapoff, sonst `sudo swapoff -a`); RLIMIT_M |
| bench | `bench__bench__competitive_kv` | FAIL | 667.4 | 935.7 | 1410.4 | 10 Benchmarks x 1 Lauf/Laeufe \| UNGUELTIG: Messumgebung: Swap in Benutzung (6478 MiB, I/O=11 Seiten; --tune versucht swapoff, sonst `sudo sw |
