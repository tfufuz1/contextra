# Contextra Benchmark und Belastungstest

> **UNVOLLSTAENDIG:** Abbruch durch Signal SIGTERM (ABGEBROCHEN: 35, PENDING: 0)

- Commit `5e4f2d3af` (2026-12-19 20:27:13 +0100), Branch `main`, ungespeicherte Aenderungen: True, Cargo.lock `7184b8d4c69f`, reproduzierbar: NEIN
- Start 2026-12-19T20:00:00+00:00, Dauer 120.9 min, Profil `laptop`, Wiederholungen je Bench 3 (adaptiv bis 5 bei CV > 30 %) — **nicht entscheidungsfaehig: Messung n=3 < 5**
- Host: Linux-7.3.3-1-liquorix-amd64-x86_64-with-glibc2.41 | 8 CPUs | 9 GiB RAM
- CPU: AMD Ryzen 5 3500U with Radeon Vega Mobile Gfx
- Toolchain: rustc 1.89.0 (29483883e 2025-08-04)
- Messverzeichnis: `<REPO>/evidence/bench-live-stress/tmp`, fsync wirksam: True
- native: False, Overflow-Checks aus: False, tune: False

## Gesamt

- **FAIL**: 1
- **ABGEBROCHEN**: 35
- **UNGUELTIG**: 17
- **SKIPPED**: 79
- **INFO**: 1
- **PASS**: 15

**Warnungen zur Messumgebung:**
- Swap belegt (2324 MiB), aber ruhend (0 Seiten I/O -> kein Messabbruch)
- RLIMIT_MEMLOCK hard=8192 KiB: mlock(FailClosed) in sys_bench/Compliance-Profil scheitert wahrscheinlich (limits.conf / `ulimit -Hl unlimited`)
- Arbeitsbaum dirty: Lauf nicht exakt reproduzierbar (worktree.patch liegt bei)

## Rote Schritte, Abbrueche und Luecken

| Schritt | Status | Sek | Detail | Log |
|---|---|---|---|---|
| `stress__engine__t2n_3` | FAIL | 56.6 | 154 Tests (t2n#3), 1 rot, 1 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] | `logs/016_stress__engine__t2n_3.log` |
| `stress_build__contextra` | ABGEBROCHEN | 0.0 | Abbruch durch Signal SIGTERM | `logs/113_stress_build__contextra.log` |
| `stress__contextra__par_1` | ABGEBROCHEN | 0.0 | Abbruch durch Signal SIGTERM | `` |
| `stress__contextra__t1_2` | ABGEBROCHEN | 0.0 | Abbruch durch Signal SIGTERM | `` |
| `stress__contextra__t2n_3` | ABGEBROCHEN | 0.0 | Abbruch durch Signal SIGTERM | `` |
| `stress_doc__contextra` | ABGEBROCHEN | 0.0 | Abbruch durch Signal SIGTERM | `` |
| `stress_build__adapt` | ABGEBROCHEN | 0.0 | Abbruch durch Signal SIGTERM | `` |
| `stress__adapt__par_1` | ABGEBROCHEN | 0.0 | Abbruch durch Signal SIGTERM | `` |
| `stress__adapt__t1_2` | ABGEBROCHEN | 0.0 | Abbruch durch Signal SIGTERM | `` |
| `stress__adapt__t2n_3` | ABGEBROCHEN | 0.0 | Abbruch durch Signal SIGTERM | `` |
| `stress_doc__adapt` | ABGEBROCHEN | 0.0 | Abbruch durch Signal SIGTERM | `` |
| `stress_build__arch-tests` | ABGEBROCHEN | 0.0 | Abbruch durch Signal SIGTERM | `` |
| `stress__arch-tests__par_1` | ABGEBROCHEN | 0.0 | Abbruch durch Signal SIGTERM | `` |
| `stress__arch-tests__t1_2` | ABGEBROCHEN | 0.0 | Abbruch durch Signal SIGTERM | `` |
| `stress__arch-tests__t2n_3` | ABGEBROCHEN | 0.0 | Abbruch durch Signal SIGTERM | `` |
| `stress_doc__arch-tests` | ABGEBROCHEN | 0.0 | Abbruch durch Signal SIGTERM | `` |
| `stress_build__bench` | ABGEBROCHEN | 0.0 | Abbruch durch Signal SIGTERM | `` |
| `stress__bench__par_1` | ABGEBROCHEN | 0.0 | Abbruch durch Signal SIGTERM | `` |
| `stress__bench__t1_2` | ABGEBROCHEN | 0.0 | Abbruch durch Signal SIGTERM | `` |
| `stress__bench__t2n_3` | ABGEBROCHEN | 0.0 | Abbruch durch Signal SIGTERM | `` |
| `stress_doc__bench` | ABGEBROCHEN | 0.0 | Abbruch durch Signal SIGTERM | `` |
| `stress_build__checkpoint` | ABGEBROCHEN | 0.0 | Abbruch durch Signal SIGTERM | `` |
| `stress__checkpoint__par_1` | ABGEBROCHEN | 0.0 | Abbruch durch Signal SIGTERM | `` |
| `stress__checkpoint__t1_2` | ABGEBROCHEN | 0.0 | Abbruch durch Signal SIGTERM | `` |
| `stress__checkpoint__t2n_3` | ABGEBROCHEN | 0.0 | Abbruch durch Signal SIGTERM | `` |
| `stress_doc__checkpoint` | ABGEBROCHEN | 0.0 | Abbruch durch Signal SIGTERM | `` |
| `stress_build__e2e` | ABGEBROCHEN | 0.0 | Abbruch durch Signal SIGTERM | `` |
| `stress__e2e__par_1` | ABGEBROCHEN | 0.0 | Abbruch durch Signal SIGTERM | `` |
| `stress__e2e__t1_2` | ABGEBROCHEN | 0.0 | Abbruch durch Signal SIGTERM | `` |
| `stress__e2e__t2n_3` | ABGEBROCHEN | 0.0 | Abbruch durch Signal SIGTERM | `` |
| `stress_doc__e2e` | ABGEBROCHEN | 0.0 | Abbruch durch Signal SIGTERM | `` |
| `stress_build__storebench` | ABGEBROCHEN | 0.0 | Abbruch durch Signal SIGTERM | `` |
| `stress__storebench__par_1` | ABGEBROCHEN | 0.0 | Abbruch durch Signal SIGTERM | `` |
| `stress__storebench__t1_2` | ABGEBROCHEN | 0.0 | Abbruch durch Signal SIGTERM | `` |
| `stress__storebench__t2n_3` | ABGEBROCHEN | 0.0 | Abbruch durch Signal SIGTERM | `` |
| `stress_doc__storebench` | ABGEBROCHEN | 0.0 | Abbruch durch Signal SIGTERM | `` |
| `stress__engine__par_4` | UNGUELTIG | 178.4 | 154 Tests (par#4), 0 rot, 1 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build], 1 Waermepause(n): Zeitgrenzen in Tests nicht wertbar \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) | `logs/017_stress__engine__par_4.log` |
| `stress__engine__t1_5` | UNGUELTIG | 826.7 | 154 Tests (t1#5), 0 rot, 1 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) | `logs/018_stress__engine__t1_5.log` |
| `stress__engine__t2n_6` | UNGUELTIG | 56.3 | 154 Tests (t2n#6), 0 rot, 1 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) | `logs/019_stress__engine__t2n_6.log` |
| `stress_doc__engine` | UNGUELTIG | 0.8 | 0 Doctests, 0 rot (rc=0) \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) | `logs/020_stress_doc__engine.log` |
| `stress_build__vector` | UNGUELTIG | 70.4 | Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) | `logs/021_stress_build__vector.log` |
| `stress_build__simd` | UNGUELTIG | 21.4 | Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) | `logs/029_stress_build__simd.log` |
| `stress_build__sys` | UNGUELTIG | 34.5 | Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) | `logs/037_stress_build__sys.log` |
| `stress_build__text` | UNGUELTIG | 115.1 | Test-Build ok [+fast-build], Features ['inspect'] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) | `logs/045_stress_build__text.log` |
| `stress_build__types` | UNGUELTIG | 41.7 | Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) | `logs/053_stress_build__types.log` |
| `stress_build__ports` | UNGUELTIG | 24.5 | Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) | `logs/061_stress_build__ports.log` |
| `stress_build__crypto` | UNGUELTIG | 36.1 | Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) | `logs/069_stress_build__crypto.log` |
| `stress_build__ingest` | UNGUELTIG | 48.1 | Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) | `logs/077_stress_build__ingest.log` |
| `stress_build__graph` | UNGUELTIG | 46.3 | Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) | `logs/085_stress_build__graph.log` |
| `stress_build__mcp` | UNGUELTIG | 333.7 | Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) | `logs/090_stress_build__mcp.log` |
| `stress_build__cli` | UNGUELTIG | 174.5 | Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) | `logs/098_stress_build__cli.log` |
| `stress_build__testkit` | UNGUELTIG | 35.3 | Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) | `logs/103_stress_build__testkit.log` |
| `stress_build__infer-http` | UNGUELTIG | 71.4 | Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) | `logs/108_stress_build__infer-http.log` |
| `stress__vector__par_1` | SKIPPED | 0.0 | Voraussetzung `stress_build__vector` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/022_stress__vector__par_1.log` |
| `stress__vector__t1_2` | SKIPPED | 0.0 | Voraussetzung `stress_build__vector` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/023_stress__vector__t1_2.log` |
| `stress__vector__t2n_3` | SKIPPED | 0.0 | Voraussetzung `stress_build__vector` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/024_stress__vector__t2n_3.log` |
| `stress__vector__par_4` | SKIPPED | 0.0 | Voraussetzung `stress_build__vector` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/025_stress__vector__par_4.log` |
| `stress__vector__t1_5` | SKIPPED | 0.0 | Voraussetzung `stress_build__vector` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/026_stress__vector__t1_5.log` |
| `stress__vector__t2n_6` | SKIPPED | 0.0 | Voraussetzung `stress_build__vector` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/027_stress__vector__t2n_6.log` |
| `stress_doc__vector` | SKIPPED | 0.0 | Voraussetzung `stress_build__vector` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/028_stress_doc__vector.log` |
| `stress__simd__par_1` | SKIPPED | 0.0 | Voraussetzung `stress_build__simd` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/030_stress__simd__par_1.log` |
| `stress__simd__t1_2` | SKIPPED | 0.0 | Voraussetzung `stress_build__simd` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/031_stress__simd__t1_2.log` |
| `stress__simd__t2n_3` | SKIPPED | 0.0 | Voraussetzung `stress_build__simd` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/032_stress__simd__t2n_3.log` |
| `stress__simd__par_4` | SKIPPED | 0.0 | Voraussetzung `stress_build__simd` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/033_stress__simd__par_4.log` |
| `stress__simd__t1_5` | SKIPPED | 0.0 | Voraussetzung `stress_build__simd` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/034_stress__simd__t1_5.log` |
| `stress__simd__t2n_6` | SKIPPED | 0.0 | Voraussetzung `stress_build__simd` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/035_stress__simd__t2n_6.log` |
| `stress_doc__simd` | SKIPPED | 0.0 | Voraussetzung `stress_build__simd` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/036_stress_doc__simd.log` |
| `stress__sys__par_1` | SKIPPED | 0.0 | Voraussetzung `stress_build__sys` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/038_stress__sys__par_1.log` |
| `stress__sys__t1_2` | SKIPPED | 0.0 | Voraussetzung `stress_build__sys` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/039_stress__sys__t1_2.log` |
| `stress__sys__t2n_3` | SKIPPED | 0.0 | Voraussetzung `stress_build__sys` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/040_stress__sys__t2n_3.log` |
| `stress__sys__par_4` | SKIPPED | 0.0 | Voraussetzung `stress_build__sys` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/041_stress__sys__par_4.log` |
| `stress__sys__t1_5` | SKIPPED | 0.0 | Voraussetzung `stress_build__sys` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/042_stress__sys__t1_5.log` |
| `stress__sys__t2n_6` | SKIPPED | 0.0 | Voraussetzung `stress_build__sys` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/043_stress__sys__t2n_6.log` |
| `stress_doc__sys` | SKIPPED | 0.0 | Voraussetzung `stress_build__sys` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/044_stress_doc__sys.log` |
| `stress__text__par_1` | SKIPPED | 0.0 | Voraussetzung `stress_build__text` ist UNGUELTIG (Test-Build ok [+fast-build], Features ['inspect'] \| Quellstand seit Laufbeginn geaendert (Ergebnis n) | `logs/046_stress__text__par_1.log` |
| `stress__text__t1_2` | SKIPPED | 0.0 | Voraussetzung `stress_build__text` ist UNGUELTIG (Test-Build ok [+fast-build], Features ['inspect'] \| Quellstand seit Laufbeginn geaendert (Ergebnis n) | `logs/047_stress__text__t1_2.log` |
| `stress__text__t2n_3` | SKIPPED | 0.0 | Voraussetzung `stress_build__text` ist UNGUELTIG (Test-Build ok [+fast-build], Features ['inspect'] \| Quellstand seit Laufbeginn geaendert (Ergebnis n) | `logs/048_stress__text__t2n_3.log` |
| `stress__text__par_4` | SKIPPED | 0.0 | Voraussetzung `stress_build__text` ist UNGUELTIG (Test-Build ok [+fast-build], Features ['inspect'] \| Quellstand seit Laufbeginn geaendert (Ergebnis n) | `logs/049_stress__text__par_4.log` |
| `stress__text__t1_5` | SKIPPED | 0.0 | Voraussetzung `stress_build__text` ist UNGUELTIG (Test-Build ok [+fast-build], Features ['inspect'] \| Quellstand seit Laufbeginn geaendert (Ergebnis n) | `logs/050_stress__text__t1_5.log` |
| `stress__text__t2n_6` | SKIPPED | 0.0 | Voraussetzung `stress_build__text` ist UNGUELTIG (Test-Build ok [+fast-build], Features ['inspect'] \| Quellstand seit Laufbeginn geaendert (Ergebnis n) | `logs/051_stress__text__t2n_6.log` |
| `stress_doc__text` | SKIPPED | 0.0 | Voraussetzung `stress_build__text` ist UNGUELTIG (Test-Build ok [+fast-build], Features ['inspect'] \| Quellstand seit Laufbeginn geaendert (Ergebnis n) | `logs/052_stress_doc__text.log` |
| `stress__types__par_1` | SKIPPED | 0.0 | Voraussetzung `stress_build__types` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/054_stress__types__par_1.log` |
| `stress__types__t1_2` | SKIPPED | 0.0 | Voraussetzung `stress_build__types` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/055_stress__types__t1_2.log` |
| `stress__types__t2n_3` | SKIPPED | 0.0 | Voraussetzung `stress_build__types` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/056_stress__types__t2n_3.log` |
| `stress__types__par_4` | SKIPPED | 0.0 | Voraussetzung `stress_build__types` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/057_stress__types__par_4.log` |
| `stress__types__t1_5` | SKIPPED | 0.0 | Voraussetzung `stress_build__types` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/058_stress__types__t1_5.log` |
| `stress__types__t2n_6` | SKIPPED | 0.0 | Voraussetzung `stress_build__types` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/059_stress__types__t2n_6.log` |
| `stress_doc__types` | SKIPPED | 0.0 | Voraussetzung `stress_build__types` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/060_stress_doc__types.log` |
| `stress__ports__par_1` | SKIPPED | 0.0 | Voraussetzung `stress_build__ports` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/062_stress__ports__par_1.log` |
| `stress__ports__t1_2` | SKIPPED | 0.0 | Voraussetzung `stress_build__ports` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/063_stress__ports__t1_2.log` |
| `stress__ports__t2n_3` | SKIPPED | 0.0 | Voraussetzung `stress_build__ports` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/064_stress__ports__t2n_3.log` |
| `stress__ports__par_4` | SKIPPED | 0.0 | Voraussetzung `stress_build__ports` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/065_stress__ports__par_4.log` |
| `stress__ports__t1_5` | SKIPPED | 0.0 | Voraussetzung `stress_build__ports` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/066_stress__ports__t1_5.log` |
| `stress__ports__t2n_6` | SKIPPED | 0.0 | Voraussetzung `stress_build__ports` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/067_stress__ports__t2n_6.log` |
| `stress_doc__ports` | SKIPPED | 0.0 | Voraussetzung `stress_build__ports` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/068_stress_doc__ports.log` |
| `stress__crypto__par_1` | SKIPPED | 0.0 | Voraussetzung `stress_build__crypto` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/070_stress__crypto__par_1.log` |
| `stress__crypto__t1_2` | SKIPPED | 0.0 | Voraussetzung `stress_build__crypto` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/071_stress__crypto__t1_2.log` |
| `stress__crypto__t2n_3` | SKIPPED | 0.0 | Voraussetzung `stress_build__crypto` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/072_stress__crypto__t2n_3.log` |
| `stress__crypto__par_4` | SKIPPED | 0.0 | Voraussetzung `stress_build__crypto` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/073_stress__crypto__par_4.log` |
| `stress__crypto__t1_5` | SKIPPED | 0.0 | Voraussetzung `stress_build__crypto` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/074_stress__crypto__t1_5.log` |
| `stress__crypto__t2n_6` | SKIPPED | 0.0 | Voraussetzung `stress_build__crypto` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/075_stress__crypto__t2n_6.log` |
| `stress_doc__crypto` | SKIPPED | 0.0 | Voraussetzung `stress_build__crypto` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/076_stress_doc__crypto.log` |
| `stress__ingest__par_1` | SKIPPED | 0.0 | Voraussetzung `stress_build__ingest` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/078_stress__ingest__par_1.log` |
| `stress__ingest__t1_2` | SKIPPED | 0.0 | Voraussetzung `stress_build__ingest` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/079_stress__ingest__t1_2.log` |
| `stress__ingest__t2n_3` | SKIPPED | 0.0 | Voraussetzung `stress_build__ingest` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/080_stress__ingest__t2n_3.log` |
| `stress__ingest__par_4` | SKIPPED | 0.0 | Voraussetzung `stress_build__ingest` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/081_stress__ingest__par_4.log` |
| `stress__ingest__t1_5` | SKIPPED | 0.0 | Voraussetzung `stress_build__ingest` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/082_stress__ingest__t1_5.log` |
| `stress__ingest__t2n_6` | SKIPPED | 0.0 | Voraussetzung `stress_build__ingest` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/083_stress__ingest__t2n_6.log` |
| `stress_doc__ingest` | SKIPPED | 0.0 | Voraussetzung `stress_build__ingest` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/084_stress_doc__ingest.log` |
| `stress__graph__par_1` | SKIPPED | 0.0 | Voraussetzung `stress_build__graph` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/086_stress__graph__par_1.log` |
| `stress__graph__t1_2` | SKIPPED | 0.0 | Voraussetzung `stress_build__graph` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/087_stress__graph__t1_2.log` |
| `stress__graph__t2n_3` | SKIPPED | 0.0 | Voraussetzung `stress_build__graph` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/088_stress__graph__t2n_3.log` |
| `stress_doc__graph` | SKIPPED | 0.0 | Voraussetzung `stress_build__graph` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/089_stress_doc__graph.log` |
| `stress__mcp__par_1` | SKIPPED | 0.0 | Voraussetzung `stress_build__mcp` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/091_stress__mcp__par_1.log` |
| `stress__mcp__t1_2` | SKIPPED | 0.0 | Voraussetzung `stress_build__mcp` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/092_stress__mcp__t1_2.log` |
| `stress__mcp__t2n_3` | SKIPPED | 0.0 | Voraussetzung `stress_build__mcp` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/093_stress__mcp__t2n_3.log` |
| `stress__mcp__par_4` | SKIPPED | 0.0 | Voraussetzung `stress_build__mcp` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/094_stress__mcp__par_4.log` |
| `stress__mcp__t1_5` | SKIPPED | 0.0 | Voraussetzung `stress_build__mcp` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/095_stress__mcp__t1_5.log` |
| `stress__mcp__t2n_6` | SKIPPED | 0.0 | Voraussetzung `stress_build__mcp` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/096_stress__mcp__t2n_6.log` |
| `stress_doc__mcp` | SKIPPED | 0.0 | Voraussetzung `stress_build__mcp` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/097_stress_doc__mcp.log` |
| `stress__cli__par_1` | SKIPPED | 0.0 | Voraussetzung `stress_build__cli` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/099_stress__cli__par_1.log` |
| `stress__cli__t1_2` | SKIPPED | 0.0 | Voraussetzung `stress_build__cli` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/100_stress__cli__t1_2.log` |
| `stress__cli__t2n_3` | SKIPPED | 0.0 | Voraussetzung `stress_build__cli` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/101_stress__cli__t2n_3.log` |
| `stress_doc__cli` | SKIPPED | 0.0 | Voraussetzung `stress_build__cli` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/102_stress_doc__cli.log` |
| `stress__testkit__par_1` | SKIPPED | 0.0 | Voraussetzung `stress_build__testkit` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/104_stress__testkit__par_1.log` |
| `stress__testkit__t1_2` | SKIPPED | 0.0 | Voraussetzung `stress_build__testkit` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/105_stress__testkit__t1_2.log` |
| `stress__testkit__t2n_3` | SKIPPED | 0.0 | Voraussetzung `stress_build__testkit` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/106_stress__testkit__t2n_3.log` |
| `stress_doc__testkit` | SKIPPED | 0.0 | Voraussetzung `stress_build__testkit` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/107_stress_doc__testkit.log` |
| `stress__infer-http__par_1` | SKIPPED | 0.0 | Voraussetzung `stress_build__infer-http` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/109_stress__infer-http__par_1.log` |
| `stress__infer-http__t1_2` | SKIPPED | 0.0 | Voraussetzung `stress_build__infer-http` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/110_stress__infer-http__t1_2.log` |
| `stress__infer-http__t2n_3` | SKIPPED | 0.0 | Voraussetzung `stress_build__infer-http` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/111_stress__infer-http__t2n_3.log` |
| `stress_doc__infer-http` | SKIPPED | 0.0 | Voraussetzung `stress_build__infer-http` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) | `logs/112_stress_doc__infer-http.log` |

## Abdeckungsmatrix (schlechtester Status je Crate; `-` = kein Schritt geplant = Evidenzluecke)

| Crate | stress | loom | miri | asan | tsan | fuzz |
|---|---|---|---|---|---|---|
| adapt | ABGEBROCHEN | - | - | - | - | - |
| arch-tests | ABGEBROCHEN | - | - | - | - | - |
| bench | ABGEBROCHEN | - | - | - | - | - |
| checkpoint | ABGEBROCHEN | - | - | - | - | - |
| cli | UNGUELTIG | - | - | - | - | - |
| contextra | ABGEBROCHEN | - | - | - | - | - |
| crypto | UNGUELTIG | - | - | - | - | - |
| e2e | ABGEBROCHEN | - | - | - | - | - |
| engine | FAIL | - | - | - | - | - |
| graph | UNGUELTIG | - | - | - | - | - |
| infer-http | UNGUELTIG | - | - | - | - | - |
| ingest | UNGUELTIG | - | - | - | - | - |
| mcp | UNGUELTIG | - | - | - | - | - |
| ports | UNGUELTIG | - | - | - | - | - |
| simd | UNGUELTIG | - | - | - | - | - |
| store | PASS | - | - | - | - | - |
| storebench | ABGEBROCHEN | - | - | - | - | - |
| sys | UNGUELTIG | - | - | - | - | - |
| testkit | UNGUELTIG | - | - | - | - | - |
| text | UNGUELTIG | - | - | - | - | - |
| types | UNGUELTIG | - | - | - | - | - |
| vector | UNGUELTIG | - | - | - | - | - |

## Stress / Belastungstests (Release, mehrere Laeufe)

| Crate | Status | Tests | Laeufe | rot | flaky | Hang/Crash | Detail |
|---|---|---|---|---|---|---|---|
| store | PASS | - | - | - | - | - | Test-Build ok [+fast-build], Features ['fault-injection', 'test-hooks'] |
| store__par_1 | PASS | 773 | 1 | 0 | 0 | 0 | 773 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build], 3 Waermepause(n): Zeitgrenzen in Tests nicht wertbar |
| store__t1_2 | PASS | 773 | 1 | 0 | 0 | 0 | 773 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| store__t2n_3 | PASS | 773 | 1 | 0 | 0 | 0 | 773 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| store__par_4 | PASS | 773 | 1 | 0 | 0 | 0 | 773 Tests (par#4), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build], 5 Waermepause(n): Zeitgrenzen in Tests nicht wertbar |
| store__t1_5 | PASS | 773 | 1 | 0 | 0 | 0 | 773 Tests (t1#5), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| store__t2n_6 | PASS | 773 | 1 | 0 | 0 | 0 | 773 Tests (t2n#6), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build], 1 Waermepause(n): Zeitgrenzen in Tests nicht wertbar |
| store | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |
| engine | PASS | - | - | - | - | - | Test-Build ok [+fast-build], Features ['test-utils'] |
| engine__par_1 | PASS | 154 | 1 | 0 | 0 | 0 | 154 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| engine__t1_2 | PASS | 154 | 1 | 0 | 0 | 0 | 154 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| engine__t2n_3 | FAIL | 154 | 1 | 1 | 1 | 0 | 154 Tests (t2n#3), 1 rot, 1 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| engine__par_4 | UNGUELTIG | 154 | 1 | 0 | 1 | 0 | 154 Tests (par#4), 0 rot, 1 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build], 1 Waermepause(n): Zeitgrenzen in Tests nicht wertbar \| Quellstand seit Lau |
| engine__t1_5 | UNGUELTIG | 154 | 1 | 0 | 1 | 0 | 154 Tests (t1#5), 0 rot, 1 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten S |
| engine__t2n_6 | UNGUELTIG | 154 | 1 | 0 | 1 | 0 | 154 Tests (t2n#6), 0 rot, 1 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten  |
| engine | UNGUELTIG | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) |
| vector | UNGUELTIG | - | - | - | - | - | Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) |
| vector__par_1 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__vector` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| vector__t1_2 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__vector` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| vector__t2n_3 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__vector` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| vector__par_4 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__vector` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| vector__t1_5 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__vector` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| vector__t2n_6 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__vector` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| vector | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__vector` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| simd | UNGUELTIG | - | - | - | - | - | Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) |
| simd__par_1 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__simd` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| simd__t1_2 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__simd` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| simd__t2n_3 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__simd` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| simd__par_4 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__simd` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| simd__t1_5 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__simd` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| simd__t2n_6 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__simd` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| simd | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__simd` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| sys | UNGUELTIG | - | - | - | - | - | Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) |
| sys__par_1 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__sys` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| sys__t1_2 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__sys` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| sys__t2n_3 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__sys` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| sys__par_4 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__sys` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| sys__t1_5 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__sys` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| sys__t2n_6 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__sys` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| sys | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__sys` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| text | UNGUELTIG | - | - | - | - | - | Test-Build ok [+fast-build], Features ['inspect'] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) |
| text__par_1 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__text` ist UNGUELTIG (Test-Build ok [+fast-build], Features ['inspect'] \| Quellstand seit Laufbeginn geaendert (Ergebnis n) |
| text__t1_2 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__text` ist UNGUELTIG (Test-Build ok [+fast-build], Features ['inspect'] \| Quellstand seit Laufbeginn geaendert (Ergebnis n) |
| text__t2n_3 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__text` ist UNGUELTIG (Test-Build ok [+fast-build], Features ['inspect'] \| Quellstand seit Laufbeginn geaendert (Ergebnis n) |
| text__par_4 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__text` ist UNGUELTIG (Test-Build ok [+fast-build], Features ['inspect'] \| Quellstand seit Laufbeginn geaendert (Ergebnis n) |
| text__t1_5 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__text` ist UNGUELTIG (Test-Build ok [+fast-build], Features ['inspect'] \| Quellstand seit Laufbeginn geaendert (Ergebnis n) |
| text__t2n_6 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__text` ist UNGUELTIG (Test-Build ok [+fast-build], Features ['inspect'] \| Quellstand seit Laufbeginn geaendert (Ergebnis n) |
| text | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__text` ist UNGUELTIG (Test-Build ok [+fast-build], Features ['inspect'] \| Quellstand seit Laufbeginn geaendert (Ergebnis n) |
| types | UNGUELTIG | - | - | - | - | - | Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) |
| types__par_1 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__types` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| types__t1_2 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__types` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| types__t2n_3 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__types` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| types__par_4 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__types` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| types__t1_5 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__types` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| types__t2n_6 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__types` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| types | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__types` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| ports | UNGUELTIG | - | - | - | - | - | Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) |
| ports__par_1 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__ports` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| ports__t1_2 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__ports` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| ports__t2n_3 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__ports` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| ports__par_4 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__ports` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| ports__t1_5 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__ports` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| ports__t2n_6 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__ports` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| ports | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__ports` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| crypto | UNGUELTIG | - | - | - | - | - | Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) |
| crypto__par_1 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__crypto` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| crypto__t1_2 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__crypto` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| crypto__t2n_3 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__crypto` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| crypto__par_4 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__crypto` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| crypto__t1_5 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__crypto` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| crypto__t2n_6 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__crypto` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| crypto | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__crypto` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| ingest | UNGUELTIG | - | - | - | - | - | Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) |
| ingest__par_1 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__ingest` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| ingest__t1_2 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__ingest` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| ingest__t2n_3 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__ingest` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| ingest__par_4 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__ingest` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| ingest__t1_5 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__ingest` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| ingest__t2n_6 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__ingest` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| ingest | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__ingest` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| graph | UNGUELTIG | - | - | - | - | - | Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) |
| graph__par_1 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__graph` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| graph__t1_2 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__graph` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| graph__t2n_3 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__graph` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| graph | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__graph` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| mcp | UNGUELTIG | - | - | - | - | - | Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) |
| mcp__par_1 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__mcp` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| mcp__t1_2 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__mcp` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| mcp__t2n_3 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__mcp` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| mcp__par_4 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__mcp` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| mcp__t1_5 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__mcp` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| mcp__t2n_6 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__mcp` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| mcp | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__mcp` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| cli | UNGUELTIG | - | - | - | - | - | Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) |
| cli__par_1 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__cli` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| cli__t1_2 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__cli` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| cli__t2n_3 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__cli` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| cli | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__cli` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| testkit | UNGUELTIG | - | - | - | - | - | Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) |
| testkit__par_1 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__testkit` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| testkit__t1_2 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__testkit` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| testkit__t2n_3 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__testkit` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| testkit | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__testkit` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| infer-http | UNGUELTIG | - | - | - | - | - | Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) |
| infer-http__par_1 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__infer-http` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| infer-http__t1_2 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__infer-http` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| infer-http__t2n_3 | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__infer-http` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| infer-http | SKIPPED | - | - | - | - | - | Voraussetzung `stress_build__infer-http` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokolliert) |
| contextra | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Signal SIGTERM |
| contextra__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Signal SIGTERM |
| contextra__t1_2 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Signal SIGTERM |
| contextra__t2n_3 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Signal SIGTERM |
| contextra | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Signal SIGTERM |
| adapt | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Signal SIGTERM |
| adapt__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Signal SIGTERM |
| adapt__t1_2 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Signal SIGTERM |
| adapt__t2n_3 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Signal SIGTERM |
| adapt | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Signal SIGTERM |
| arch-tests | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Signal SIGTERM |
| arch-tests__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Signal SIGTERM |
| arch-tests__t1_2 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Signal SIGTERM |
| arch-tests__t2n_3 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Signal SIGTERM |
| arch-tests | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Signal SIGTERM |
| bench | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Signal SIGTERM |
| bench__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Signal SIGTERM |
| bench__t1_2 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Signal SIGTERM |
| bench__t2n_3 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Signal SIGTERM |
| bench | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Signal SIGTERM |
| checkpoint | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Signal SIGTERM |
| checkpoint__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Signal SIGTERM |
| checkpoint__t1_2 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Signal SIGTERM |
| checkpoint__t2n_3 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Signal SIGTERM |
| checkpoint | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Signal SIGTERM |
| e2e | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Signal SIGTERM |
| e2e__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Signal SIGTERM |
| e2e__t1_2 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Signal SIGTERM |
| e2e__t2n_3 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Signal SIGTERM |
| e2e | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Signal SIGTERM |
| storebench | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Signal SIGTERM |
| storebench__par_1 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Signal SIGTERM |
| storebench__t1_2 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Signal SIGTERM |
| storebench__t2n_3 | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Signal SIGTERM |
| storebench | ABGEBROCHEN | - | - | - | - | - | Abbruch durch Signal SIGTERM |

### Rote, flaky und haengende Tests

| Crate | Test | Art | Ergebnisse | Meldung |
|---|---|---|---|---|
| engine | upsert_waehrend_purge_retired_geht_nicht_verloren | flaky | par#1:ok;par#4:ok;t1#2:ok;t1#5:ok;t2n#3:FAILED;t2n#6:ok | t2n#3: crates/contextra-engine/tests/erase.rs:515:48: called `Result::unwrap()` on an `Err` value: Internal("Scanner: Storage error: manifest locked during sync |

## Ressourcenverbrauch (Top 12 nach CPU-Zeit)

| Schritt | Wand s | CPU user s | CPU sys s | Spitzen-RSS MiB |
|---|---:|---:|---:|---:|
| `stress_build__engine` | 793.6 | 761.4 | 24.7 | 779.4 |
| `stress_build__store` | 635.3 | 611.7 | 17.0 | 1168.2 |
| `stress__store__par_1` | 495.7 | 208.4 | 89.4 | 1124.7 |
| `stress__store__par_4` | 499.8 | 204.7 | 89.6 | 1172.5 |
| `stress__store__t2n_3` | 507.1 | 198.8 | 85.4 | 1005.0 |
| `stress__store__t2n_6` | 484.7 | 199.3 | 83.8 | 1005.1 |
| `stress__store__t1_2` | 750.8 | 137.1 | 78.5 | 1007.9 |
| `stress__store__t1_5` | 716.1 | 136.4 | 79.1 | 1004.9 |
| `stress__engine__par_1` | 57.8 | 15.7 | 10.2 | 166.6 |
| `stress__engine__t2n_3` | 56.6 | 14.0 | 9.1 | 132.1 |
| `stress__engine__t1_2` | 90.7 | 12.6 | 8.4 | 93.4 |
| `stress_doc__store` | 1.3 | 0.8 | 0.3 | 245.8 |

## Evidenz-Vollstaendigkeit

| Gruppe | geplant | PASS/INFO | rot (FAIL/TIMEOUT/PARTIAL/UNGUELTIG/ABGEBROCHEN) | Luecke (SKIPPED) |
|---|---|---|---|---|
| setup | 5 | 5 | 0 | 0 |
| stress | 143 | 11 | 53 | 79 |

## Nicht gemessen (aus diesem Lauf nicht ableitbar)

- Hybrid-Retrieval gegen bestes Einzelsignal (P1): kein Korpus mit echten Embeddings
- Hybrid-Recall gegen echte Embeddings (scale-100k nutzt synthetische Zufallsvektoren: Recall@10 der Vektorsuche, Hybrid-Latenz, Reopen)
- Reranking (keine ONNX-Inferenz)

## Alle Schritte

| Gruppe | Schritt | Status | Sek | CPU s | RSS MiB | Detail |
|---|---|---|---|---|---|---|
| setup | `system_deps` | PASS | 0.0 | 0.0 | 0.0 | cc, git, curl, make vorhanden |
| setup | `rust_toolchain` | PASS | 0.1 | 0.0 | 0.0 | cargo 1.89.0 (c24e10642 2025-06-23) \| Pin 1.89.0 |
| setup | `workspace_metadata` | PASS | 0.1 | 0.0 | 0.0 | 22 Workspace-Crates, 22 ausgewaehlt, target=<REPO>/target |
| setup | `cargo_fetch` | PASS | 0.5 | 0.0 | 0.0 | Abhaengigkeiten offline im Cache vorhanden |
| setup | `messumgebung` | INFO | 12.4 | 0.0 | 0.0 | Swap belegt (2324 MiB), aber ruhend (0 Seiten I/O -> kein Messabbruch); RLIMIT_MEMLOCK hard=8192 KiB: mlock(FailClosed) in sys_bench/Complia |
| stress | `stress_build__store` | PASS | 635.3 | 628.7 | 1168.2 | Test-Build ok [+fast-build], Features ['fault-injection', 'test-hooks'] |
| stress | `stress__store__par_1` | PASS | 495.7 | 297.8 | 1124.7 | 773 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build], 3 Waermepause(n): Zeitgrenzen in Tests nicht wertbar |
| stress | `stress__store__t1_2` | PASS | 750.8 | 215.6 | 1007.9 | 773 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__store__t2n_3` | PASS | 507.1 | 284.2 | 1005.0 | 773 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__store__par_4` | PASS | 499.8 | 294.3 | 1172.5 | 773 Tests (par#4), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build], 5 Waermepause(n): Zeitgrenzen in Tests nicht wertbar |
| stress | `stress__store__t1_5` | PASS | 716.1 | 215.5 | 1004.9 | 773 Tests (t1#5), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__store__t2n_6` | PASS | 484.7 | 283.1 | 1005.1 | 773 Tests (t2n#6), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build], 1 Waermepause(n): Zeitgrenzen in Tests nicht wertbar |
| stress | `stress_doc__store` | PASS | 1.3 | 1.1 | 245.8 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__engine` | PASS | 793.6 | 786.1 | 779.4 | Test-Build ok [+fast-build], Features ['test-utils'] |
| stress | `stress__engine__par_1` | PASS | 57.8 | 25.9 | 166.6 | 154 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__engine__t1_2` | PASS | 90.7 | 21.0 | 93.4 | 154 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__engine__t2n_3` | FAIL | 56.6 | 23.1 | 132.1 | 154 Tests (t2n#3), 1 rot, 1 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__engine__par_4` | UNGUELTIG | 178.4 | 25.1 | 162.7 | 154 Tests (par#4), 0 rot, 1 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build], 1 Waermepause(n): Zeitgrenzen in Tests nicht wertbar \| |
| stress | `stress__engine__t1_5` | UNGUELTIG | 826.7 | 749.1 | 806.6 | 154 Tests (t1#5), 0 rot, 1 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht d |
| stress | `stress__engine__t2n_6` | UNGUELTIG | 56.3 | 23.3 | 131.0 | 154 Tests (t2n#6), 0 rot, 1 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht  |
| stress | `stress_doc__engine` | UNGUELTIG | 0.8 | 0.7 | 139.0 | 0 Doctests, 0 rot (rc=0) \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) |
| stress | `stress_build__vector` | UNGUELTIG | 70.4 | 69.5 | 429.4 | Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) |
| stress | `stress__vector__par_1` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__vector` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem p |
| stress | `stress__vector__t1_2` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__vector` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem p |
| stress | `stress__vector__t2n_3` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__vector` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem p |
| stress | `stress__vector__par_4` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__vector` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem p |
| stress | `stress__vector__t1_5` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__vector` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem p |
| stress | `stress__vector__t2n_6` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__vector` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem p |
| stress | `stress_doc__vector` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__vector` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem p |
| stress | `stress_build__simd` | UNGUELTIG | 21.4 | 21.1 | 252.5 | Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) |
| stress | `stress__simd__par_1` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__simd` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem pro |
| stress | `stress__simd__t1_2` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__simd` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem pro |
| stress | `stress__simd__t2n_3` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__simd` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem pro |
| stress | `stress__simd__par_4` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__simd` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem pro |
| stress | `stress__simd__t1_5` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__simd` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem pro |
| stress | `stress__simd__t2n_6` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__simd` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem pro |
| stress | `stress_doc__simd` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__simd` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem pro |
| stress | `stress_build__sys` | UNGUELTIG | 34.5 | 34.0 | 442.7 | Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) |
| stress | `stress__sys__par_1` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__sys` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem prot |
| stress | `stress__sys__t1_2` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__sys` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem prot |
| stress | `stress__sys__t2n_3` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__sys` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem prot |
| stress | `stress__sys__par_4` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__sys` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem prot |
| stress | `stress__sys__t1_5` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__sys` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem prot |
| stress | `stress__sys__t2n_6` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__sys` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem prot |
| stress | `stress_doc__sys` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__sys` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem prot |
| stress | `stress_build__text` | UNGUELTIG | 115.1 | 114.0 | 604.4 | Test-Build ok [+fast-build], Features ['inspect'] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenba |
| stress | `stress__text__par_1` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__text` ist UNGUELTIG (Test-Build ok [+fast-build], Features ['inspect'] \| Quellstand seit Laufbeginn geaendert ( |
| stress | `stress__text__t1_2` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__text` ist UNGUELTIG (Test-Build ok [+fast-build], Features ['inspect'] \| Quellstand seit Laufbeginn geaendert ( |
| stress | `stress__text__t2n_3` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__text` ist UNGUELTIG (Test-Build ok [+fast-build], Features ['inspect'] \| Quellstand seit Laufbeginn geaendert ( |
| stress | `stress__text__par_4` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__text` ist UNGUELTIG (Test-Build ok [+fast-build], Features ['inspect'] \| Quellstand seit Laufbeginn geaendert ( |
| stress | `stress__text__t1_5` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__text` ist UNGUELTIG (Test-Build ok [+fast-build], Features ['inspect'] \| Quellstand seit Laufbeginn geaendert ( |
| stress | `stress__text__t2n_6` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__text` ist UNGUELTIG (Test-Build ok [+fast-build], Features ['inspect'] \| Quellstand seit Laufbeginn geaendert ( |
| stress | `stress_doc__text` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__text` ist UNGUELTIG (Test-Build ok [+fast-build], Features ['inspect'] \| Quellstand seit Laufbeginn geaendert ( |
| stress | `stress_build__types` | UNGUELTIG | 41.7 | 41.2 | 430.6 | Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) |
| stress | `stress__types__par_1` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__types` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem pr |
| stress | `stress__types__t1_2` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__types` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem pr |
| stress | `stress__types__t2n_3` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__types` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem pr |
| stress | `stress__types__par_4` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__types` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem pr |
| stress | `stress__types__t1_5` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__types` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem pr |
| stress | `stress__types__t2n_6` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__types` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem pr |
| stress | `stress_doc__types` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__types` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem pr |
| stress | `stress_build__ports` | UNGUELTIG | 24.5 | 24.1 | 344.1 | Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) |
| stress | `stress__ports__par_1` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__ports` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem pr |
| stress | `stress__ports__t1_2` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__ports` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem pr |
| stress | `stress__ports__t2n_3` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__ports` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem pr |
| stress | `stress__ports__par_4` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__ports` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem pr |
| stress | `stress__ports__t1_5` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__ports` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem pr |
| stress | `stress__ports__t2n_6` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__ports` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem pr |
| stress | `stress_doc__ports` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__ports` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem pr |
| stress | `stress_build__crypto` | UNGUELTIG | 36.1 | 35.7 | 448.2 | Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) |
| stress | `stress__crypto__par_1` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__crypto` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem p |
| stress | `stress__crypto__t1_2` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__crypto` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem p |
| stress | `stress__crypto__t2n_3` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__crypto` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem p |
| stress | `stress__crypto__par_4` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__crypto` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem p |
| stress | `stress__crypto__t1_5` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__crypto` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem p |
| stress | `stress__crypto__t2n_6` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__crypto` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem p |
| stress | `stress_doc__crypto` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__crypto` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem p |
| stress | `stress_build__ingest` | UNGUELTIG | 48.1 | 47.4 | 352.8 | Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) |
| stress | `stress__ingest__par_1` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__ingest` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem p |
| stress | `stress__ingest__t1_2` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__ingest` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem p |
| stress | `stress__ingest__t2n_3` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__ingest` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem p |
| stress | `stress__ingest__par_4` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__ingest` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem p |
| stress | `stress__ingest__t1_5` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__ingest` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem p |
| stress | `stress__ingest__t2n_6` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__ingest` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem p |
| stress | `stress_doc__ingest` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__ingest` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem p |
| stress | `stress_build__graph` | UNGUELTIG | 46.3 | 45.7 | 451.1 | Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) |
| stress | `stress__graph__par_1` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__graph` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem pr |
| stress | `stress__graph__t1_2` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__graph` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem pr |
| stress | `stress__graph__t2n_3` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__graph` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem pr |
| stress | `stress_doc__graph` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__graph` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem pr |
| stress | `stress_build__mcp` | UNGUELTIG | 333.7 | 330.6 | 810.3 | Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) |
| stress | `stress__mcp__par_1` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__mcp` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem prot |
| stress | `stress__mcp__t1_2` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__mcp` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem prot |
| stress | `stress__mcp__t2n_3` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__mcp` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem prot |
| stress | `stress__mcp__par_4` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__mcp` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem prot |
| stress | `stress__mcp__t1_5` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__mcp` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem prot |
| stress | `stress__mcp__t2n_6` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__mcp` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem prot |
| stress | `stress_doc__mcp` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__mcp` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem prot |
| stress | `stress_build__cli` | UNGUELTIG | 174.5 | 172.9 | 795.1 | Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) |
| stress | `stress__cli__par_1` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__cli` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem prot |
| stress | `stress__cli__t1_2` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__cli` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem prot |
| stress | `stress__cli__t2n_3` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__cli` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem prot |
| stress | `stress_doc__cli` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__cli` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem prot |
| stress | `stress_build__testkit` | UNGUELTIG | 35.3 | 34.9 | 354.7 | Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) |
| stress | `stress__testkit__par_1` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__testkit` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem  |
| stress | `stress__testkit__t1_2` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__testkit` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem  |
| stress | `stress__testkit__t2n_3` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__testkit` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem  |
| stress | `stress_doc__testkit` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__testkit` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem  |
| stress | `stress_build__infer-http` | UNGUELTIG | 71.4 | 70.4 | 527.5 | Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht dem protokollierten Stand zuordenbar) |
| stress | `stress__infer-http__par_1` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__infer-http` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht d |
| stress | `stress__infer-http__t1_2` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__infer-http` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht d |
| stress | `stress__infer-http__t2n_3` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__infer-http` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht d |
| stress | `stress_doc__infer-http` | SKIPPED | 0.0 | 0.0 | 0.0 | Voraussetzung `stress_build__infer-http` ist UNGUELTIG (Test-Build ok [+fast-build] \| Quellstand seit Laufbeginn geaendert (Ergebnis nicht d |
| stress | `stress_build__contextra` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Signal SIGTERM |
| stress | `stress__contextra__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Signal SIGTERM |
| stress | `stress__contextra__t1_2` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Signal SIGTERM |
| stress | `stress__contextra__t2n_3` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Signal SIGTERM |
| stress | `stress_doc__contextra` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Signal SIGTERM |
| stress | `stress_build__adapt` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Signal SIGTERM |
| stress | `stress__adapt__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Signal SIGTERM |
| stress | `stress__adapt__t1_2` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Signal SIGTERM |
| stress | `stress__adapt__t2n_3` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Signal SIGTERM |
| stress | `stress_doc__adapt` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Signal SIGTERM |
| stress | `stress_build__arch-tests` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Signal SIGTERM |
| stress | `stress__arch-tests__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Signal SIGTERM |
| stress | `stress__arch-tests__t1_2` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Signal SIGTERM |
| stress | `stress__arch-tests__t2n_3` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Signal SIGTERM |
| stress | `stress_doc__arch-tests` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Signal SIGTERM |
| stress | `stress_build__bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Signal SIGTERM |
| stress | `stress__bench__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Signal SIGTERM |
| stress | `stress__bench__t1_2` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Signal SIGTERM |
| stress | `stress__bench__t2n_3` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Signal SIGTERM |
| stress | `stress_doc__bench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Signal SIGTERM |
| stress | `stress_build__checkpoint` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Signal SIGTERM |
| stress | `stress__checkpoint__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Signal SIGTERM |
| stress | `stress__checkpoint__t1_2` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Signal SIGTERM |
| stress | `stress__checkpoint__t2n_3` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Signal SIGTERM |
| stress | `stress_doc__checkpoint` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Signal SIGTERM |
| stress | `stress_build__e2e` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Signal SIGTERM |
| stress | `stress__e2e__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Signal SIGTERM |
| stress | `stress__e2e__t1_2` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Signal SIGTERM |
| stress | `stress__e2e__t2n_3` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Signal SIGTERM |
| stress | `stress_doc__e2e` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Signal SIGTERM |
| stress | `stress_build__storebench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Signal SIGTERM |
| stress | `stress__storebench__par_1` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Signal SIGTERM |
| stress | `stress__storebench__t1_2` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Signal SIGTERM |
| stress | `stress__storebench__t2n_3` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Signal SIGTERM |
| stress | `stress_doc__storebench` | ABGEBROCHEN | 0.0 | 0.0 | 0.0 | Abbruch durch Signal SIGTERM |
