# Contextra Benchmark und Belastungstest

- Commit `f23063e8b` (2026-12-19 22:27:59 +0100), Branch `main`, ungespeicherte Aenderungen: True, Cargo.lock `7184b8d4c69f`, reproduzierbar: NEIN
- Start 2026-12-19T22:01:00+00:00, Dauer 118.7 min, Profil `laptop`, Wiederholungen je Bench 3 (adaptiv bis 5 bei CV > 30 %) — **nicht entscheidungsfaehig: Messung n=3 < 5**
- Host: Linux-7.3.3-1-liquorix-amd64-x86_64-with-glibc2.41 | 8 CPUs | 9 GiB RAM
- CPU: AMD Ryzen 5 3500U with Radeon Vega Mobile Gfx
- Toolchain: rustc 1.89.0 (29483883e 2025-08-04)
- Messverzeichnis: `<REPO>/evidence/bench-live-stress2/tmp`, fsync wirksam: True
- native: False, Overflow-Checks aus: False, tune: False

## Gesamt

- **FAIL**: 6
- **INFO**: 1
- **PASS**: 141

**Warnungen zur Messumgebung:**
- Swap belegt (2266 MiB), aber ruhend (0 Seiten I/O -> kein Messabbruch)
- RLIMIT_MEMLOCK hard=8192 KiB: mlock(FailClosed) in sys_bench/Compliance-Profil scheitert wahrscheinlich (limits.conf / `ulimit -Hl unlimited`)
- Arbeitsbaum dirty: Lauf nicht exakt reproduzierbar (worktree.patch liegt bei)

## Rote Schritte, Abbrueche und Luecken

| Schritt | Status | Sek | Detail | Log |
|---|---|---|---|---|
| `stress__vector__par_1` | FAIL | 164.4 | 196 Tests (par#1), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build], 1 Waermepause(n): Zeitgrenzen in Tests nicht wertbar | `logs/022_stress__vector__par_1.log` |
| `stress__vector__t1_2` | FAIL | 213.1 | 196 Tests (t1#2), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] | `logs/023_stress__vector__t1_2.log` |
| `stress__vector__t2n_3` | FAIL | 159.8 | 196 Tests (t2n#3), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] | `logs/024_stress__vector__t2n_3.log` |
| `stress__vector__par_4` | FAIL | 164.1 | 196 Tests (par#4), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build], 1 Waermepause(n): Zeitgrenzen in Tests nicht wertbar | `logs/025_stress__vector__par_4.log` |
| `stress__vector__t1_5` | FAIL | 213.7 | 196 Tests (t1#5), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] | `logs/026_stress__vector__t1_5.log` |
| `stress__vector__t2n_6` | FAIL | 160.0 | 196 Tests (t2n#6), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] | `logs/027_stress__vector__t2n_6.log` |

## Abdeckungsmatrix (schlechtester Status je Crate; `-` = kein Schritt geplant = Evidenzluecke)

| Crate | stress | loom | miri | asan | tsan | fuzz |
|---|---|---|---|---|---|---|
| adapt | PASS | - | - | - | - | - |
| arch-tests | PASS | - | - | - | - | - |
| bench | PASS | - | - | - | - | - |
| checkpoint | PASS | - | - | - | - | - |
| cli | PASS | - | - | - | - | - |
| contextra | PASS | - | - | - | - | - |
| crypto | PASS | - | - | - | - | - |
| e2e | PASS | - | - | - | - | - |
| engine | PASS | - | - | - | - | - |
| graph | PASS | - | - | - | - | - |
| infer-http | PASS | - | - | - | - | - |
| ingest | PASS | - | - | - | - | - |
| mcp | PASS | - | - | - | - | - |
| ports | PASS | - | - | - | - | - |
| simd | PASS | - | - | - | - | - |
| store | PASS | - | - | - | - | - |
| storebench | PASS | - | - | - | - | - |
| sys | PASS | - | - | - | - | - |
| testkit | PASS | - | - | - | - | - |
| text | PASS | - | - | - | - | - |
| types | PASS | - | - | - | - | - |
| vector | FAIL | - | - | - | - | - |

## Stress / Belastungstests (Release, mehrere Laeufe)

| Crate | Status | Tests | Laeufe | rot | flaky | Hang/Crash | Detail |
|---|---|---|---|---|---|---|---|
| store | PASS | - | - | - | - | - | Test-Build ok [+fast-build], Features ['fault-injection', 'test-hooks'] |
| store__par_1 | PASS | 773 | 1 | 0 | 0 | 0 | 773 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| store__t1_2 | PASS | 773 | 1 | 0 | 0 | 0 | 773 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| store__t2n_3 | PASS | 773 | 1 | 0 | 0 | 0 | 773 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| store__par_4 | PASS | 773 | 1 | 0 | 0 | 0 | 773 Tests (par#4), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| store__t1_5 | PASS | 773 | 1 | 0 | 0 | 0 | 773 Tests (t1#5), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| store__t2n_6 | PASS | 773 | 1 | 0 | 0 | 0 | 773 Tests (t2n#6), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| store | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |
| engine | PASS | - | - | - | - | - | Test-Build ok [+fast-build], Features ['test-utils'] |
| engine__par_1 | PASS | 154 | 1 | 0 | 0 | 0 | 154 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| engine__t1_2 | PASS | 154 | 1 | 0 | 0 | 0 | 154 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| engine__t2n_3 | PASS | 154 | 1 | 0 | 0 | 0 | 154 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| engine__par_4 | PASS | 154 | 1 | 0 | 0 | 0 | 154 Tests (par#4), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| engine__t1_5 | PASS | 154 | 1 | 0 | 0 | 0 | 154 Tests (t1#5), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| engine__t2n_6 | PASS | 154 | 1 | 0 | 0 | 0 | 154 Tests (t2n#6), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| engine | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |
| vector | PASS | - | - | - | - | - | Test-Build ok [+fast-build] |
| vector__par_1 | FAIL | 196 | 1 | 1 | 0 | 0 | 196 Tests (par#1), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build], 1 Waermepause(n): Zeitgrenzen in Tests nicht wertbar |
| vector__t1_2 | FAIL | 196 | 1 | 1 | 0 | 0 | 196 Tests (t1#2), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| vector__t2n_3 | FAIL | 196 | 1 | 1 | 0 | 0 | 196 Tests (t2n#3), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| vector__par_4 | FAIL | 196 | 1 | 1 | 0 | 0 | 196 Tests (par#4), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build], 1 Waermepause(n): Zeitgrenzen in Tests nicht wertbar |
| vector__t1_5 | FAIL | 196 | 1 | 1 | 0 | 0 | 196 Tests (t1#5), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| vector__t2n_6 | FAIL | 196 | 1 | 1 | 0 | 0 | 196 Tests (t2n#6), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| vector | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |
| simd | PASS | - | - | - | - | - | Test-Build ok [+fast-build] |
| simd__par_1 | PASS | 96 | 1 | 0 | 0 | 0 | 96 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| simd__t1_2 | PASS | 96 | 1 | 0 | 0 | 0 | 96 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| simd__t2n_3 | PASS | 96 | 1 | 0 | 0 | 0 | 96 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| simd__par_4 | PASS | 96 | 1 | 0 | 0 | 0 | 96 Tests (par#4), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| simd__t1_5 | PASS | 96 | 1 | 0 | 0 | 0 | 96 Tests (t1#5), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| simd__t2n_6 | PASS | 96 | 1 | 0 | 0 | 0 | 96 Tests (t2n#6), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| simd | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |
| sys | PASS | - | - | - | - | - | Test-Build ok [+fast-build] |
| sys__par_1 | PASS | 68 | 1 | 0 | 0 | 0 | 68 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| sys__t1_2 | PASS | 68 | 1 | 0 | 0 | 0 | 68 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| sys__t2n_3 | PASS | 68 | 1 | 0 | 0 | 0 | 68 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| sys__par_4 | PASS | 68 | 1 | 0 | 0 | 0 | 68 Tests (par#4), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| sys__t1_5 | PASS | 68 | 1 | 0 | 0 | 0 | 68 Tests (t1#5), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| sys__t2n_6 | PASS | 68 | 1 | 0 | 0 | 0 | 68 Tests (t2n#6), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| sys | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |
| text | PASS | - | - | - | - | - | Test-Build ok [+fast-build], Features ['inspect'] |
| text__par_1 | PASS | 283 | 1 | 0 | 0 | 0 | 283 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| text__t1_2 | PASS | 283 | 1 | 0 | 0 | 0 | 283 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| text__t2n_3 | PASS | 283 | 1 | 0 | 0 | 0 | 283 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| text__par_4 | PASS | 283 | 1 | 0 | 0 | 0 | 283 Tests (par#4), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| text__t1_5 | PASS | 283 | 1 | 0 | 0 | 0 | 283 Tests (t1#5), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| text__t2n_6 | PASS | 283 | 1 | 0 | 0 | 0 | 283 Tests (t2n#6), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| text | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |
| types | PASS | - | - | - | - | - | Test-Build ok [+fast-build] |
| types__par_1 | PASS | 236 | 1 | 0 | 0 | 0 | 236 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| types__t1_2 | PASS | 236 | 1 | 0 | 0 | 0 | 236 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| types__t2n_3 | PASS | 236 | 1 | 0 | 0 | 0 | 236 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| types__par_4 | PASS | 236 | 1 | 0 | 0 | 0 | 236 Tests (par#4), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| types__t1_5 | PASS | 236 | 1 | 0 | 0 | 0 | 236 Tests (t1#5), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| types__t2n_6 | PASS | 236 | 1 | 0 | 0 | 0 | 236 Tests (t2n#6), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| types | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |
| ports | PASS | - | - | - | - | - | Test-Build ok [+fast-build] |
| ports__par_1 | PASS | 54 | 1 | 0 | 0 | 0 | 54 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| ports__t1_2 | PASS | 54 | 1 | 0 | 0 | 0 | 54 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| ports__t2n_3 | PASS | 54 | 1 | 0 | 0 | 0 | 54 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| ports__par_4 | PASS | 54 | 1 | 0 | 0 | 0 | 54 Tests (par#4), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| ports__t1_5 | PASS | 54 | 1 | 0 | 0 | 0 | 54 Tests (t1#5), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| ports__t2n_6 | PASS | 54 | 1 | 0 | 0 | 0 | 54 Tests (t2n#6), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| ports | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |
| crypto | PASS | - | - | - | - | - | Test-Build ok [+fast-build] |
| crypto__par_1 | PASS | 88 | 1 | 0 | 0 | 0 | 88 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| crypto__t1_2 | PASS | 88 | 1 | 0 | 0 | 0 | 88 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| crypto__t2n_3 | PASS | 88 | 1 | 0 | 0 | 0 | 88 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| crypto__par_4 | PASS | 88 | 1 | 0 | 0 | 0 | 88 Tests (par#4), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| crypto__t1_5 | PASS | 88 | 1 | 0 | 0 | 0 | 88 Tests (t1#5), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| crypto__t2n_6 | PASS | 88 | 1 | 0 | 0 | 0 | 88 Tests (t2n#6), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| crypto | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |
| ingest | PASS | - | - | - | - | - | Test-Build ok [+fast-build] |
| ingest__par_1 | PASS | 95 | 1 | 0 | 0 | 0 | 95 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| ingest__t1_2 | PASS | 95 | 1 | 0 | 0 | 0 | 95 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| ingest__t2n_3 | PASS | 95 | 1 | 0 | 0 | 0 | 95 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| ingest__par_4 | PASS | 95 | 1 | 0 | 0 | 0 | 95 Tests (par#4), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| ingest__t1_5 | PASS | 95 | 1 | 0 | 0 | 0 | 95 Tests (t1#5), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| ingest__t2n_6 | PASS | 95 | 1 | 0 | 0 | 0 | 95 Tests (t2n#6), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| ingest | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |
| graph | PASS | - | - | - | - | - | Test-Build ok [+fast-build] |
| graph__par_1 | PASS | 153 | 1 | 0 | 0 | 0 | 153 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| graph__t1_2 | PASS | 153 | 1 | 0 | 0 | 0 | 153 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| graph__t2n_3 | PASS | 153 | 1 | 0 | 0 | 0 | 153 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| graph | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |
| mcp | PASS | - | - | - | - | - | Test-Build ok [+fast-build] |
| mcp__par_1 | PASS | 174 | 1 | 0 | 0 | 0 | 174 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| mcp__t1_2 | PASS | 174 | 1 | 0 | 0 | 0 | 174 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| mcp__t2n_3 | PASS | 174 | 1 | 0 | 0 | 0 | 174 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| mcp__par_4 | PASS | 174 | 1 | 0 | 0 | 0 | 174 Tests (par#4), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| mcp__t1_5 | PASS | 174 | 1 | 0 | 0 | 0 | 174 Tests (t1#5), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| mcp__t2n_6 | PASS | 174 | 1 | 0 | 0 | 0 | 174 Tests (t2n#6), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| mcp | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |
| cli | PASS | - | - | - | - | - | Test-Build ok [+fast-build] |
| cli__par_1 | PASS | 28 | 1 | 0 | 0 | 0 | 28 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| cli__t1_2 | PASS | 28 | 1 | 0 | 0 | 0 | 28 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| cli__t2n_3 | PASS | 28 | 1 | 0 | 0 | 0 | 28 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| cli | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |
| testkit | PASS | - | - | - | - | - | Test-Build ok [+fast-build] |
| testkit__par_1 | PASS | 123 | 1 | 0 | 0 | 0 | 123 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| testkit__t1_2 | PASS | 123 | 1 | 0 | 0 | 0 | 123 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| testkit__t2n_3 | PASS | 123 | 1 | 0 | 0 | 0 | 123 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| testkit | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |
| infer-http | PASS | - | - | - | - | - | Test-Build ok [+fast-build] |
| infer-http__par_1 | PASS | 96 | 1 | 0 | 0 | 0 | 96 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| infer-http__t1_2 | PASS | 96 | 1 | 0 | 0 | 0 | 96 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| infer-http__t2n_3 | PASS | 96 | 1 | 0 | 0 | 0 | 96 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| infer-http | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |
| contextra | PASS | - | - | - | - | - | Test-Build ok [+fast-build] |
| contextra__par_1 | PASS | 45 | 1 | 0 | 0 | 0 | 45 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| contextra__t1_2 | PASS | 45 | 1 | 0 | 0 | 0 | 45 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| contextra__t2n_3 | PASS | 45 | 1 | 0 | 0 | 0 | 45 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| contextra | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |
| adapt | PASS | - | - | - | - | - | Test-Build ok [+fast-build], Features ['bandit', 'drift', 'flow-thompson', 'lyapunov', 'offpolicy', 'pid', 'rie-greedy', 'shadow-mode'] |
| adapt__par_1 | PASS | 63 | 1 | 0 | 0 | 0 | 63 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| adapt__t1_2 | PASS | 63 | 1 | 0 | 0 | 0 | 63 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| adapt__t2n_3 | PASS | 63 | 1 | 0 | 0 | 0 | 63 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| adapt | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |
| arch-tests | PASS | - | - | - | - | - | Test-Build ok [+fast-build] |
| arch-tests__par_1 | PASS | 61 | 1 | 0 | 0 | 0 | 61 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| arch-tests__t1_2 | PASS | 61 | 1 | 0 | 0 | 0 | 61 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| arch-tests__t2n_3 | PASS | 61 | 1 | 0 | 0 | 0 | 61 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| arch-tests | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |
| bench | PASS | - | - | - | - | - | Test-Build ok [+fast-build] |
| bench__par_1 | PASS | 43 | 1 | 0 | 0 | 0 | 43 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| bench__t1_2 | PASS | 43 | 1 | 0 | 0 | 0 | 43 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| bench__t2n_3 | PASS | 43 | 1 | 0 | 0 | 0 | 43 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| bench | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |
| checkpoint | PASS | - | - | - | - | - | Test-Build ok [+fast-build], Features ['fault-injection'] |
| checkpoint__par_1 | PASS | 24 | 1 | 0 | 0 | 0 | 24 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| checkpoint__t1_2 | PASS | 24 | 1 | 0 | 0 | 0 | 24 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| checkpoint__t2n_3 | PASS | 24 | 1 | 0 | 0 | 0 | 24 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| checkpoint | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |
| e2e | PASS | - | - | - | - | - | Test-Build ok [+fast-build], Features ['acceptance'] |
| e2e__par_1 | PASS | 7 | 1 | 0 | 0 | 0 | 7 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| e2e__t1_2 | PASS | 7 | 1 | 0 | 0 | 0 | 7 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| e2e__t2n_3 | PASS | 7 | 1 | 0 | 0 | 0 | 7 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| e2e | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |
| storebench | PASS | - | - | - | - | - | Test-Build ok [+fast-build] |
| storebench__par_1 | PASS | 21 | 1 | 0 | 0 | 0 | 21 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| storebench__t1_2 | PASS | 21 | 1 | 0 | 0 | 0 | 21 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| storebench__t2n_3 | PASS | 21 | 1 | 0 | 0 | 0 | 21 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| storebench | PASS | 0 | 1 | 0 | - | - | 0 Doctests, 0 rot (rc=0) |

### Rote, flaky und haengende Tests

| Crate | Test | Art | Ergebnisse | Meldung |
|---|---|---|---|---|
| vector | recall_30k_random_at_recommended_ef | rot | par#1:FAILED;par#4:FAILED;t1#2:FAILED;t1#5:FAILED;t2n#3:FAILED;t2n#6:FAILED | par#1: crates/contextra-vector/tests/hnsw_recall_probe.rs:141:5: Recall@10 0 < 0,90 \| stack backtrace: |

## Ressourcenverbrauch (Top 12 nach CPU-Zeit)

| Schritt | Wand s | CPU user s | CPU sys s | Spitzen-RSS MiB |
|---|---:|---:|---:|---:|
| `stress_build__store` | 573.0 | 554.2 | 15.2 | 1169.2 |
| `stress_build__contextra` | 370.7 | 354.6 | 13.3 | 794.3 |
| `stress_build__bench` | 317.9 | 305.2 | 10.3 | 784.3 |
| `stress__store__par_4` | 467.6 | 200.8 | 84.2 | 1005.0 |
| `stress__store__par_1` | 483.8 | 200.2 | 84.2 | 1004.7 |
| `stress__store__t2n_3` | 505.0 | 201.1 | 82.4 | 1005.0 |
| `stress__store__t2n_6` | 486.7 | 198.4 | 81.2 | 1005.3 |
| `stress__vector__par_1` | 164.4 | 229.5 | 3.9 | 142.0 |
| `stress__vector__par_4` | 164.1 | 229.3 | 4.0 | 142.0 |
| `stress__vector__t2n_6` | 160.0 | 214.0 | 3.6 | 118.1 |
| `stress__store__t1_2` | 758.5 | 138.6 | 78.2 | 1005.1 |
| `stress__vector__t2n_3` | 159.8 | 212.6 | 3.6 | 118.3 |

## Evidenz-Vollstaendigkeit

| Gruppe | geplant | PASS/INFO | rot (FAIL/TIMEOUT/PARTIAL/UNGUELTIG/ABGEBROCHEN) | Luecke (SKIPPED) |
|---|---|---|---|---|
| setup | 5 | 5 | 0 | 0 |
| stress | 143 | 137 | 6 | 0 |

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
| setup | `messumgebung` | INFO | 14.9 | 0.0 | 0.0 | Swap belegt (2266 MiB), aber ruhend (0 Seiten I/O -> kein Messabbruch); RLIMIT_MEMLOCK hard=8192 KiB: mlock(FailClosed) in sys_bench/Complia |
| stress | `stress_build__store` | PASS | 573.0 | 569.4 | 1169.2 | Test-Build ok [+fast-build], Features ['fault-injection', 'test-hooks'] |
| stress | `stress__store__par_1` | PASS | 483.8 | 284.4 | 1004.7 | 773 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__store__t1_2` | PASS | 758.5 | 216.8 | 1005.1 | 773 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__store__t2n_3` | PASS | 505.0 | 283.5 | 1005.0 | 773 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__store__par_4` | PASS | 467.6 | 285.0 | 1005.0 | 773 Tests (par#4), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__store__t1_5` | PASS | 737.2 | 210.6 | 1009.0 | 773 Tests (t1#5), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__store__t2n_6` | PASS | 486.7 | 279.6 | 1005.3 | 773 Tests (t2n#6), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__store` | PASS | 1.3 | 1.1 | 247.6 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__engine` | PASS | 0.5 | 0.3 | 67.7 | Test-Build ok [+fast-build], Features ['test-utils'] |
| stress | `stress__engine__par_1` | PASS | 52.1 | 23.4 | 167.0 | 154 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__engine__t1_2` | PASS | 96.3 | 21.0 | 93.3 | 154 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__engine__t2n_3` | PASS | 55.9 | 22.1 | 130.8 | 154 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__engine__par_4` | PASS | 50.4 | 23.7 | 165.3 | 154 Tests (par#4), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__engine__t1_5` | PASS | 94.7 | 20.4 | 92.3 | 154 Tests (t1#5), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__engine__t2n_6` | PASS | 56.4 | 22.7 | 131.1 | 154 Tests (t2n#6), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__engine` | PASS | 0.8 | 0.7 | 138.9 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__vector` | PASS | 0.5 | 0.3 | 68.0 | Test-Build ok [+fast-build] |
| stress | `stress__vector__par_1` | FAIL | 164.4 | 233.4 | 142.0 | 196 Tests (par#1), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build], 1 Waermepause(n): Zeitgrenzen in Tests nicht wertbar |
| stress | `stress__vector__t1_2` | FAIL | 213.1 | 210.9 | 88.6 | 196 Tests (t1#2), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__vector__t2n_3` | FAIL | 159.8 | 216.2 | 118.3 | 196 Tests (t2n#3), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__vector__par_4` | FAIL | 164.1 | 233.3 | 142.0 | 196 Tests (par#4), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build], 1 Waermepause(n): Zeitgrenzen in Tests nicht wertbar |
| stress | `stress__vector__t1_5` | FAIL | 213.7 | 211.7 | 88.7 | 196 Tests (t1#5), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__vector__t2n_6` | FAIL | 160.0 | 217.6 | 118.1 | 196 Tests (t2n#6), 1 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__vector` | PASS | 0.7 | 0.6 | 115.4 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__simd` | PASS | 0.4 | 0.3 | 62.8 | Test-Build ok [+fast-build] |
| stress | `stress__simd__par_1` | PASS | 1.4 | 2.9 | 89.0 | 96 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__simd__t1_2` | PASS | 2.5 | 2.5 | 88.5 | 96 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__simd__t2n_3` | PASS | 1.5 | 2.5 | 89.1 | 96 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__simd__par_4` | PASS | 1.4 | 2.9 | 88.8 | 96 Tests (par#4), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__simd__t1_5` | PASS | 2.5 | 2.5 | 89.3 | 96 Tests (t1#5), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__simd__t2n_6` | PASS | 1.4 | 2.5 | 89.2 | 96 Tests (t2n#6), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__simd` | PASS | 0.5 | 0.4 | 85.3 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__sys` | PASS | 0.4 | 0.3 | 64.9 | Test-Build ok [+fast-build] |
| stress | `stress__sys__par_1` | PASS | 1.5 | 1.8 | 89.1 | 68 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__sys__t1_2` | PASS | 2.2 | 1.6 | 89.2 | 68 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__sys__t2n_3` | PASS | 1.6 | 1.7 | 89.3 | 68 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__sys__par_4` | PASS | 1.6 | 1.8 | 89.1 | 68 Tests (par#4), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__sys__t1_5` | PASS | 2.4 | 1.6 | 89.3 | 68 Tests (t1#5), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__sys__t2n_6` | PASS | 1.5 | 1.6 | 89.1 | 68 Tests (t2n#6), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__sys` | PASS | 0.6 | 0.5 | 93.3 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__text` | PASS | 0.4 | 0.3 | 66.4 | Test-Build ok [+fast-build], Features ['inspect'] |
| stress | `stress__text__par_1` | PASS | 4.2 | 16.9 | 329.3 | 283 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__text__t1_2` | PASS | 11.9 | 12.0 | 329.3 | 283 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__text__t2n_3` | PASS | 4.6 | 13.1 | 328.8 | 283 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__text__par_4` | PASS | 4.2 | 16.8 | 329.2 | 283 Tests (par#4), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__text__t1_5` | PASS | 12.0 | 12.0 | 329.2 | 283 Tests (t1#5), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__text__t2n_6` | PASS | 4.5 | 13.0 | 329.0 | 283 Tests (t2n#6), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__text` | PASS | 1.1 | 1.0 | 126.0 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__types` | PASS | 0.4 | 0.3 | 64.8 | Test-Build ok [+fast-build] |
| stress | `stress__types__par_1` | PASS | 1.4 | 4.1 | 89.0 | 236 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__types__t1_2` | PASS | 3.4 | 3.3 | 89.1 | 236 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__types__t2n_3` | PASS | 1.6 | 3.5 | 89.4 | 236 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__types__par_4` | PASS | 1.4 | 4.2 | 89.1 | 236 Tests (par#4), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__types__t1_5` | PASS | 3.4 | 3.3 | 89.1 | 236 Tests (t1#5), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__types__t2n_6` | PASS | 1.6 | 3.4 | 89.2 | 236 Tests (t2n#6), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__types` | PASS | 1.3 | 1.1 | 173.5 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__ports` | PASS | 0.4 | 0.3 | 61.1 | Test-Build ok [+fast-build] |
| stress | `stress__ports__par_1` | PASS | 1.1 | 1.7 | 89.2 | 54 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__ports__t1_2` | PASS | 1.5 | 1.4 | 88.8 | 54 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__ports__t2n_3` | PASS | 1.2 | 1.4 | 88.7 | 54 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__ports__par_4` | PASS | 1.1 | 1.6 | 89.0 | 54 Tests (par#4), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__ports__t1_5` | PASS | 1.5 | 1.4 | 88.9 | 54 Tests (t1#5), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__ports__t2n_6` | PASS | 1.2 | 1.5 | 89.3 | 54 Tests (t2n#6), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__ports` | PASS | 1.0 | 1.3 | 127.9 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__crypto` | PASS | 0.5 | 0.3 | 68.9 | Test-Build ok [+fast-build] |
| stress | `stress__crypto__par_1` | PASS | 2.5 | 7.0 | 303.2 | 88 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__crypto__t1_2` | PASS | 6.1 | 6.0 | 303.2 | 88 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__crypto__t2n_3` | PASS | 2.6 | 6.2 | 303.0 | 88 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__crypto__par_4` | PASS | 2.5 | 6.9 | 303.3 | 88 Tests (par#4), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__crypto__t1_5` | PASS | 6.2 | 6.0 | 303.3 | 88 Tests (t1#5), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__crypto__t2n_6` | PASS | 2.6 | 6.2 | 303.0 | 88 Tests (t2n#6), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__crypto` | PASS | 0.8 | 0.5 | 140.8 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__ingest` | PASS | 0.5 | 0.3 | 70.9 | Test-Build ok [+fast-build] |
| stress | `stress__ingest__par_1` | PASS | 2.4 | 4.3 | 89.1 | 95 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__ingest__t1_2` | PASS | 3.8 | 4.0 | 89.0 | 95 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__ingest__t2n_3` | PASS | 2.4 | 4.1 | 88.9 | 95 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__ingest__par_4` | PASS | 2.4 | 4.3 | 88.9 | 95 Tests (par#4), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__ingest__t1_5` | PASS | 3.7 | 3.9 | 88.9 | 95 Tests (t1#5), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__ingest__t2n_6` | PASS | 2.4 | 4.0 | 89.1 | 95 Tests (t2n#6), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__ingest` | PASS | 0.8 | 0.7 | 120.6 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__graph` | PASS | 0.4 | 0.3 | 66.5 | Test-Build ok [+fast-build] |
| stress | `stress__graph__par_1` | PASS | 3.8 | 6.9 | 88.9 | 153 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__graph__t1_2` | PASS | 6.2 | 6.2 | 88.8 | 153 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__graph__t2n_3` | PASS | 4.0 | 6.3 | 89.2 | 153 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__graph` | PASS | 1.0 | 0.9 | 134.6 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__mcp` | PASS | 0.5 | 0.5 | 79.8 | Test-Build ok [+fast-build] |
| stress | `stress__mcp__par_1` | PASS | 3.6 | 4.0 | 88.8 | 174 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__mcp__t1_2` | PASS | 7.7 | 3.5 | 89.1 | 174 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__mcp__t2n_3` | PASS | 4.2 | 3.6 | 89.0 | 174 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__mcp__par_4` | PASS | 3.7 | 3.9 | 89.3 | 174 Tests (par#4), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__mcp__t1_5` | PASS | 7.7 | 3.5 | 89.0 | 174 Tests (t1#5), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__mcp__t2n_6` | PASS | 4.2 | 3.7 | 89.1 | 174 Tests (t2n#6), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__mcp` | PASS | 0.8 | 0.6 | 147.4 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__cli` | PASS | 0.5 | 0.4 | 79.7 | Test-Build ok [+fast-build] |
| stress | `stress__cli__par_1` | PASS | 17.0 | 16.8 | 89.0 | 28 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__cli__t1_2` | PASS | 17.3 | 16.7 | 89.4 | 28 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__cli__t2n_3` | PASS | 17.0 | 16.7 | 89.4 | 28 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__cli` | PASS | 0.7 | 0.5 | 131.1 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__testkit` | PASS | 0.4 | 0.3 | 66.4 | Test-Build ok [+fast-build] |
| stress | `stress__testkit__par_1` | PASS | 1.4 | 3.0 | 88.8 | 123 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__testkit__t1_2` | PASS | 2.5 | 2.5 | 89.1 | 123 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__testkit__t2n_3` | PASS | 1.4 | 2.6 | 89.0 | 123 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__testkit` | PASS | 0.6 | 0.5 | 112.3 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__infer-http` | PASS | 0.5 | 0.4 | 75.9 | Test-Build ok [+fast-build] |
| stress | `stress__infer-http__par_1` | PASS | 2.0 | 2.3 | 89.0 | 96 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__infer-http__t1_2` | PASS | 5.2 | 2.2 | 89.0 | 96 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__infer-http__t2n_3` | PASS | 2.5 | 2.2 | 89.1 | 96 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__infer-http` | PASS | 0.8 | 0.6 | 127.8 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__contextra` | PASS | 370.7 | 367.9 | 794.3 | Test-Build ok [+fast-build] |
| stress | `stress__contextra__par_1` | PASS | 45.4 | 23.7 | 143.7 | 45 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__contextra__t1_2` | PASS | 46.8 | 23.0 | 94.1 | 45 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__contextra__t2n_3` | PASS | 44.5 | 23.1 | 122.3 | 45 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__contextra` | PASS | 0.8 | 0.7 | 165.3 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__adapt` | PASS | 3.6 | 3.3 | 238.4 | Test-Build ok [+fast-build], Features ['bandit', 'drift', 'flow-thompson', 'lyapunov', 'offpolicy', 'pid', 'rie-greedy', 'shadow-mode'] |
| stress | `stress__adapt__par_1` | PASS | 1.1 | 1.6 | 88.8 | 63 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__adapt__t1_2` | PASS | 1.5 | 1.4 | 88.7 | 63 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__adapt__t2n_3` | PASS | 1.1 | 1.4 | 88.9 | 63 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__adapt` | PASS | 1.9 | 1.7 | 216.7 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__arch-tests` | PASS | 0.4 | 0.3 | 58.8 | Test-Build ok [+fast-build] |
| stress | `stress__arch-tests__par_1` | PASS | 1.9 | 3.0 | 88.6 | 61 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__arch-tests__t1_2` | PASS | 2.4 | 2.4 | 88.7 | 61 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__arch-tests__t2n_3` | PASS | 1.6 | 2.5 | 89.3 | 61 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__arch-tests` | PASS | 0.5 | 0.3 | 80.5 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__bench` | PASS | 317.9 | 315.5 | 784.3 | Test-Build ok [+fast-build] |
| stress | `stress__bench__par_1` | PASS | 4.9 | 3.7 | 88.7 | 43 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__bench__t1_2` | PASS | 9.1 | 3.5 | 88.8 | 43 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__bench__t2n_3` | PASS | 5.6 | 3.7 | 89.1 | 43 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__bench` | PASS | 0.7 | 0.6 | 123.4 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__checkpoint` | PASS | 32.2 | 31.8 | 434.3 | Test-Build ok [+fast-build], Features ['fault-injection'] |
| stress | `stress__checkpoint__par_1` | PASS | 1.1 | 1.1 | 89.2 | 24 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__checkpoint__t1_2` | PASS | 1.3 | 1.1 | 89.0 | 24 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__checkpoint__t2n_3` | PASS | 1.1 | 1.1 | 89.2 | 24 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__checkpoint` | PASS | 0.5 | 0.3 | 99.4 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__e2e` | PASS | 162.8 | 161.5 | 795.5 | Test-Build ok [+fast-build], Features ['acceptance'] |
| stress | `stress__e2e__par_1` | PASS | 23.6 | 40.4 | 112.9 | 7 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__e2e__t1_2` | PASS | 50.2 | 39.3 | 89.2 | 7 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__e2e__t2n_3` | PASS | 22.5 | 39.8 | 103.5 | 7 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__e2e` | PASS | 0.5 | 0.3 | 78.8 | 0 Doctests, 0 rot (rc=0) |
| stress | `stress_build__storebench` | PASS | 141.4 | 140.0 | 662.4 | Test-Build ok [+fast-build] |
| stress | `stress__storebench__par_1` | PASS | 5.8 | 6.6 | 89.4 | 21 Tests (par#1), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__storebench__t1_2` | PASS | 10.9 | 6.6 | 88.5 | 21 Tests (t1#2), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress__storebench__t2n_3` | PASS | 6.1 | 6.6 | 89.4 | 21 Tests (t2n#3), 0 rot, 0 flaky gesamt, 0 Hang/Timeout/Crash [nextest +fast-build] |
| stress | `stress_doc__storebench` | PASS | 0.8 | 0.7 | 149.7 | 0 Doctests, 0 rot (rc=0) |
