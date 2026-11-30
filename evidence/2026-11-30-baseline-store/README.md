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
| H-B | vier Tests, `cargo test --test-threads=16`, dreimal | 101 | je ca. 5 s | **Teilweise bestätigt.** `wal_fsync_failure_poisons_handle` und `fault_injection_recover_from_poison` schlagen unter paralleler Ausführung fehl (`Append must fail when fsync fails`) und bestehen isoliert. Das ist Interferenz über Statics. `system_pressure_wal_queue_backpressure_transition` schlägt **in allen Läufen** fehl (siehe unten). |
| H-B | dieselben vier Tests, `cargo nextest run --retries 0` | 100 | 5,2 s | 3 bestanden, 1 fehlgeschlagen. Die Interferenz-Fehler verschwinden. Der Backpressure-Test bleibt rot, damit ist er ein **echter Defekt**. |
| H-C | `test_group_commit_leader_releases_commit_mutex_during_disk_io` | 101 | 0,3 s | **Bestätigt.** Meldung: `commit_mutex must be released during group commit leader disk I/O (wal.append_batch)`. |
| H-E | Backpressure-Test, 20 Läufe im Leerlauf und 20 Läufe unter vier `yes`-Prozessen | – | – | **Widerlegt** als Lastabhängigkeit. Ergebnis: 20/20 fehlgeschlagen im Leerlauf, 20/20 unter Last. Die Fehlerrate ändert sich nicht. Das Verhalten ist deterministisch (`WAL queue depth (0)`). |

## Befunde für die Folge-Arbeit

- **H-A bestätigt N-1.** Der Self-Deadlock ist der Grund für den Hang. Die Ursache liegt im Fehlerpfad, nicht in einem Timing-Problem.
- **Echter Defekt (eigenes Ticket vor WP-3):** `lsm/tests/commit_tests.rs:377` (`test_system_pressure_wal_queue_backpressure_transition`). Der Test erwartet `Critical` bei Queue-Tiefe > 500, beobachtet aber Tiefe 0. Im Leerlauf, unter Last und isoliert gleich. Vermutlich ist die Last in den 600 Tasks nicht im WAL-Queue angekommen. Das ist nicht untersucht.
- **Stack-Frames:** Der gdb-Auszug (`logs/H-A-gdb-bt.txt`) zeigt nur den parkenden Testthread im Tokio-Reaktor. Die Lock-Wartestelle ist dort nicht per Frame belegt. Belegt ist sie über die Trace-Zeilen.

## Nicht ausgeführt

- H-D (vollständiger Integrationslauf mit 140 Binaries): nach WP-1A vorgesehen.
- H-E mit `stress-ng`: nicht installiert. Ersatz war eine künstliche Last mit `yes`.

## Logs

Im Verzeichnis `logs/`. Jede Datei enthält die letzten 200 Zeilen der Ausgabe, kürzere vollständig. Pfade sind relativ.
