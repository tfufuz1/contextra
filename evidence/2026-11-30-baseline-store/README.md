# Baseline `contextra-store`: Falsifikation der Hypothesen H-A bis H-E

**Datum:** 2026-11-30
**Code-HEAD:** `120e873bead65a13bff5f586d601de498c18b163` („Shell-Commit“, flacher Klon `--depth 1`)
**Abweichung:** Die Spezifikation nennt `c7189b8d7`, CLAUDE.md nennt `d5fa77f`. Gemessen wurde am tatsächlichen HEAD `120e873`.
**Toolchain:** `cargo 1.97.0` (stable). Der Pin `1.89.0` ist in dieser Sandbox nicht erreichbar (`static.rust-lang.org` liefert HTTP 403 über den Proxy). Die conda-forge-Route aus CLAUDE.md §3 wurde nicht getestet.
**Hardware:** 2 Kerne, 7 GiB RAM.
**Features:** `fault-injection,inspect,legacy-wal-key,test-hooks`
**Build:** `cargo test --release --locked --lib --no-run`. Für die Symbolauflösung in H-A wurde mit `CARGO_PROFILE_RELEASE_STRIP=false` und `CARGO_PROFILE_RELEASE_DEBUG=line-tables-only` gebaut (nur Umgebungsvariablen, nicht committet).
**nextest:** `cargo-nextest 0.9.152`

## Ergebnisse

| ID | Experiment | Exit | Laufzeit | Ergebnis |
| --- | --- | --- | --- | --- |
| H-A | `test_lsm_commit_append_failure_restores_hmac`, `--test-threads=1`, `timeout 90` | 124 | 90 s | **Bestätigt.** Hang. Instrumentiert (temporär, verworfen): `Wal::truncate` wird betreten (`TRACE-HA truncate: entered, awaiting truncate_lock`), die Zeile „acquired“ erscheint nie. Der Aufrufer hält `truncate_lock` bereits. |
| H-B | vier Tests, `cargo test --test-threads=16`, dreimal | 101 | je ca. 5 s | **Teilweise bestätigt.** `wal_fsync_failure_poisons_handle` und `fault_injection_recover_from_poison` schlagen unter paralleler Ausführung fehl (`Append must fail when fsync fails`) und bestehen isoliert. Das ist Interferenz über Statics. `system_pressure_wal_queue_backpressure_transition` schlug **in allen Release-Läufen** fehl (siehe unten und „Nachtrag H-E“). |
| H-B | dieselben vier Tests, `cargo nextest run --retries 0` | 100 | 5,2 s | 3 bestanden, 1 fehlgeschlagen. Die Interferenz-Fehler verschwinden. Der Backpressure-Test bleibt im Release-Profil rot; Interferenz über Statics erklärt ihn dort nicht. Er ist profil- und lastabhängig (siehe „Nachtrag H-E“). |
| H-C | `test_group_commit_leader_releases_commit_mutex_during_disk_io` | 101 | 0,3 s | **Bestätigt.** Meldung: `commit_mutex must be released during group commit leader disk I/O (wal.append_batch)`. |
| H-E | Backpressure-Test, Release-Profil, 20 Läufe im Leerlauf und 20 Läufe unter vier `yes`-Prozessen | – | – | **Nicht widerlegt, profilabhängig** (korrigiert, siehe „Nachtrag H-E“). Release: 20/20 fehlgeschlagen im Leerlauf und 20/20 unter Last (`WAL queue depth (0)`). Weil die Fehlerrate in beiden Armen am Maximum liegt, belegt das nur: im Release-Profil auf dieser Hardware keine messbare Lastwirkung. |

## Befunde für die Folge-Arbeit

- **H-A bestätigt N-1.** Der Self-Deadlock ist der Grund für den Hang. Die Ursache liegt im Fehlerpfad, nicht in einem Timing-Problem.
- **Eigenes Ticket vor WP-3:** `lsm/tests/commit_tests.rs` (`test_system_pressure_wal_queue_backpressure_transition`). Der Test erwartet `Critical` bei Queue-Tiefe > 500. Ob er das beobachtet, hängt von Profil und Auslastung ab (Nachtrag H-E). Die Ursache ist nicht untersucht.
- **Stack-Frames:** Der gdb-Auszug (`logs/H-A-gdb-bt.txt`) zeigt nur den parkenden Testthread im Tokio-Reaktor. Die Lock-Wartestelle ist dort nicht per Frame belegt. Belegt ist sie über die Trace-Zeilen.

## Nachtrag H-E: Dev-Profil (korrigiert die frühere Einstufung)

Die erste Fassung führte H-E als „widerlegt“. Das gilt nicht allgemein: Gemessen war nur das Release-Profil.

**Messung:** je 4 Läufe, nur dieser Test, `cargo nextest run -p contextra-store --locked --features $F --lib --retries 0`. Dev-Profil mit `CARGO_INCREMENTAL=0`, `CARGO_PROFILE_DEV_DEBUG=0`, `CARGO_PROFILE_TEST_DEBUG=0`, stable, 2 Kerne. Stände: `6ec0502` (main vor WP-1A) und `aa2d3fc` (main mit WP-1A). Last: vier `yes`-Prozesse.

| Stand | Leerlauf | Unter Last |
| --- | --- | --- |
| `6ec0502` (ohne WP-1A) | 4/4 rot (`WAL queue depth (0)`, ca. 5,2 s) | 3/4 grün, 1/4 rot |
| `aa2d3fc` (mit WP-1A) | 4/4 rot (`WAL queue depth (0)`, ca. 5,2 s) | 4/4 grün (ca. 0,2 s) |

**Befund:**

- Im Dev-Profil ändert Last das Ergebnis deutlich, und zwar in Richtung **grün**. Das ist die Gegenrichtung zur ursprünglichen Hypothese („Fehlerrate steigt unter Last“).
- Im Release-Profil war keine Lastwirkung messbar (20/20 in beiden Armen; nicht neu gemessen).
- Ein Unterschied durch WP-1A ist bei n = 4 je Zelle nicht erkennbar.
- Vermutung, nicht geprüft: Das Ergebnis hängt davon ab, ob mehr als 500 Follower innerhalb des 200-ms-Fensters beitreten und der 100-ms-Sampler diesen Moment erfasst.
- Einzelne grüne Dev-Läufe (wie in PR #6109 berichtet) sind damit kein Beleg für eine Regression oder deren Fehlen.

Logs: `logs/H-E-dev-*.txt`.

## Nicht ausgeführt

- H-D (vollständiger Integrationslauf mit 140 Binaries): nach WP-1A vorgesehen.
- H-E mit `stress-ng`: nicht installiert. Ersatz war eine künstliche Last mit `yes`.

## Logs

Im Verzeichnis `logs/`. Jede Datei enthält die letzten 200 Zeilen der Ausgabe, kürzere vollständig. Pfade sind relativ.
