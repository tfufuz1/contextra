# Contextra Benchmark und Belastungstest

- Commit `65e486de6` (2026-12-20 01:06:35 +0100), Branch `main`, ungespeicherte Aenderungen: True, Cargo.lock `7184b8d4c69f`, reproduzierbar: NEIN
- Start 2026-12-20T00:06:39+00:00, Dauer 18.1 min, Profil `auto`, Wiederholungen je Bench 3 (adaptiv bis 5 bei CV > 30 %) — **nicht entscheidungsfaehig: Messung n=3 < 5**
- Host: Linux-7.3.3-1-liquorix-amd64-x86_64-with-glibc2.41 | 8 CPUs | 9 GiB RAM
- CPU: AMD Ryzen 5 3500U with Radeon Vega Mobile Gfx
- Toolchain: rustc 1.89.0 (29483883e 2025-08-04)
- Messverzeichnis: `<REPO>/evidence/bench-live-stress3/tmp`, fsync wirksam: True
- native: False, Overflow-Checks aus: False, tune: False

## Gesamt

- **INFO**: 1
- **PASS**: 12

**Warnungen zur Messumgebung:**
- Swap belegt (2421 MiB), aber ruhend (0 Seiten I/O -> kein Messabbruch)
- RLIMIT_MEMLOCK hard=8192 KiB: mlock(FailClosed) in sys_bench/Compliance-Profil scheitert wahrscheinlich (limits.conf / `ulimit -Hl unlimited`)
- Arbeitsbaum dirty: Lauf nicht exakt reproduzierbar (worktree.patch liegt bei)

## Rote Schritte, Abbrueche und Luecken

Keine.

## Abdeckungsmatrix (schlechtester Status je Crate; `-` = kein Schritt geplant = Evidenzluecke)

| Crate | stress | loom | miri | asan | tsan | fuzz |
|---|---|---|---|---|---|---|
| vector | PASS | - | - | - | - | - |

## Stress / Belastungstests (Release, mehrere Laeufe)

| Crate | Status | Tests | Laeufe | rot | flaky | Hang/Crash | Detail |
|---|---|---|---|---|---|---|---|
| vector | PASS | - | - | - | - | - | Test-Build ok [+fast-build] |
| vector__par_1 | PASS | 196 | 1 | 0 | 0 | 0 | 196 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build], 1 Waermepause(n): Zeitgrenzen in Tests nicht wertbar |
| vector__t1_2 | PASS | 196 | 1 | 0 | 0 | 0 | 196 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| vector__t2n_3 | PASS | 196 | 1 | 0 | 0 | 0 | 196 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| vector__par_4 | PASS | 196 | 1 | 0 | 0 | 0 | 196 Tests (par#4), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build], 1 Waermepause(n): Zeitgrenzen in Tests nicht wertbar |
| vector__t1_5 | PASS | 196 | 1 | 0 | 0 | 0 | 196 Tests (t1#5), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| vector__t2n_6 | PASS | 196 | 1 | 0 | 0 | 0 | 196 Tests (t2n#6), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| vector | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |

## Ressourcenverbrauch (Top 12 nach CPU-Zeit)

| Schritt | Wand s | CPU user s | CPU sys s | Spitzen-RSS MiB |
|---|---:|---:|---:|---:|
| `stress__vector__par_4` | 165.1 | 230.8 | 4.1 | 141.3 |
| `stress__vector__par_1` | 165.1 | 230.5 | 4.1 | 141.5 |
| `stress__vector__t2n_6` | 160.5 | 213.9 | 3.7 | 118.6 |
| `stress__vector__t2n_3` | 160.4 | 213.7 | 3.6 | 118.6 |
| `stress__vector__t1_5` | 214.1 | 208.3 | 3.5 | 88.7 |
| `stress__vector__t1_2` | 213.3 | 207.7 | 3.5 | 88.8 |
| `stress_build__vector` | 2.2 | 1.7 | 0.4 | 232.5 |
| `stress_doc__vector` | 0.7 | 0.4 | 0.2 | 115.5 |

## Evidenz-Vollstaendigkeit

| Gruppe | geplant | PASS/INFO | rot (FAIL/TIMEOUT/PARTIAL/UNGUELTIG/ABGEBROCHEN) | Luecke (SKIPPED) |
|---|---|---|---|---|
| setup | 5 | 5 | 0 | 0 |
| stress | 8 | 8 | 0 | 0 |

## Nicht gemessen (aus diesem Lauf nicht ableitbar)

- Hybrid-Retrieval gegen bestes Einzelsignal (P1): kein Korpus mit echten Embeddings
- Hybrid-Recall gegen echte Embeddings (scale-100k nutzt synthetische Zufallsvektoren: Recall@10 der Vektorsuche, Hybrid-Latenz, Reopen)
- Reranking (keine ONNX-Inferenz)

## Alle Schritte

| Gruppe | Schritt | Status | Sek | CPU s | RSS MiB | Detail |
|---|---|---|---|---|---|---|
| setup | `system_deps` | PASS | 0.0 | 0.0 | 0.0 | cc, git, curl, make vorhanden |
| setup | `rust_toolchain` | PASS | 0.1 | 0.0 | 0.0 | cargo 1.89.0 (c24e10642 2025-06-23) \| Pin 1.89.0 |
| setup | `workspace_metadata` | PASS | 0.1 | 0.0 | 0.0 | 22 Workspace-Crates, 1 ausgewaehlt, target=<REPO>/target |
| setup | `cargo_fetch` | PASS | 0.5 | 0.0 | 0.0 | Abhaengigkeiten offline im Cache vorhanden |
| setup | `messumgebung` | INFO | 2.4 | 0.0 | 0.0 | Swap belegt (2421 MiB), aber ruhend (0 Seiten I/O -> kein Messabbruch); RLIMIT_MEMLOCK hard=8192 KiB: mlock(FailClosed) in sys_bench/Complia |
| stress | `stress_build__vector` | PASS | 2.2 | 2.1 | 232.5 | Test-Build ok [+fast-build] |
| stress | `stress__vector__par_1` | PASS | 165.1 | 234.6 | 141.5 | 196 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build], 1 Waermepause(n): Zeitgrenzen in Tests nicht wertbar |
| stress | `stress__vector__t1_2` | PASS | 213.3 | 211.2 | 88.8 | 196 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__vector__t2n_3` | PASS | 160.4 | 217.3 | 118.6 | 196 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__vector__par_4` | PASS | 165.1 | 234.9 | 141.3 | 196 Tests (par#4), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build], 1 Waermepause(n): Zeitgrenzen in Tests nicht wertbar |
| stress | `stress__vector__t1_5` | PASS | 214.1 | 211.8 | 88.7 | 196 Tests (t1#5), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__vector__t2n_6` | PASS | 160.5 | 217.6 | 118.6 | 196 Tests (t2n#6), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__vector` | PASS | 0.7 | 0.6 | 115.5 | 0 Doctests, 0 rot (rc=0) |
