<!-- PLAN.md, Rang 4 nach docs/SPEC.md §2 (D-106). Normtext steht in der SPEC; diese Datei beschreibt nur die Umsetzung. -->
# PLAN `contextra-sys`

## 1. Kopf

| Feld | Wert |
| --- | --- |
| Crate | `contextra-sys` (`crates/contextra-sys`) |
| Ring/Klasse | 0 / A (Unsafe-Insel) |
| Disposition | behalten und ausbauen (`D-129`); einzige Implementierung des Durable-Writes |
| Stand | 14.12.2026, Basis `12fd4a434` (Ist-Stand nachgeprüft; die Fixes aus „Revision 3“ standen nie im Code) |
| Reifegrad | Linux durch Tests belegt; macOS kompiliert lintfrei, Windows baut nicht (F-8); beide nie ausgeführt |
| Entscheidungen | D-27, D-84, D-109, D-129, ES-1 bis ES-7 (§5) |
| Befunde | `B-9`, `B-10`, `RP-8`, RF-7 |
| SPEC | §3.1, §4 R-2, R-4, R-10 |

## 2. Zweck und Abgrenzung

Einziger Ort für betriebssystemnahe Dauerhaftigkeit (R-4): `fsync`/`F_FULLFSYNC`/`FlushFileBuffers`, Verzeichnis-Sync, atomares Schreiben, `DirLock`, `mmap`, Dateisystemklasse, Eigentümer-Rechte, Prozessgrenzen (FD-Limit, freier Platz, RAM).

Nicht Aufgabe: Formatwissen (WAL, SST, Manifest), Wiederholung nach `fsync`-Fehlern (verboten), die Test-Naht `Vfs`/`CrashVfs`/`FaultVfs` (Partner-Crates; sie ruft `sys` auf).

## 3. Ist-Stand

Gezählt am 14.12.2026 (`12fd4a434`): 11 Dateien unter `src/`, 35 Zeilen mit `unsafe`, 63 `pub fn` (textuell), 52 Tests. Ziel bleibt ≤ 45 `pub fn` und ist erst mit Schritt 8 erreichbar. Die Zeilenabdeckung ist nicht neu gemessen.

| Fähigkeit | E | C | T | M | Anmerkung |
| --- | --- | --- | --- | --- | --- |
| `fsync`-Primitiv | ✔ | ✔ | ✔ | ◐ | `durability.rs`; `durable::RealFs` nutzt dasselbe |
| Verzeichnis-Sync, `DirSyncStatus` | ✔ | ✔ | ◐ | – | `dir.rs`; Windows nicht ausgeführt |
| Atomares Schreiben | ✔ | ✔ | ✔ | – | nur `durable.rs`; `durability::write_atomic` ist eine Hülle |
| Append-Handle mit Vergiftung | ✔ | ✔ | ✔ | – | `DurableFile`, noch ohne Aufrufer außerhalb `sys` |
| `DirLock` | ✔ | ✔ | ✔ | – | `dirlock.rs` |
| `FsClass` | ✔ | ✔ | ◐ | – | Linux getestet |
| `mmap` | ✔ | ✔ | ✔ | – | Vorbedingung siehe §8 |
| Eigentümer-Rechte | ✔ | ✔ | ◐ | – | Unix getestet, Windows-DACL nur kompiliert |
| Freier Platz | ✔ | ✔ | ◐ | – | Unix `statvfs`, Windows `GetDiskFreeSpaceExW` |

Offene Fehler (in „Revision 3“ als behoben geführt, am Code nachgeprüft offen; „Beleg“ nennt den noch zu schreibenden Test):

| Nr. | Fehler | Beleg |
| --- | --- | --- |
| ✔ F-1 | `commit` veröffentlichte nach ignoriertem Schreibfehler eine halbe Datei | `commit_after_failed_write_is_refused` |
| ✔ F-2 | `DurableFile` blieb nach Schreibfehler benutzbar | `failed_write_poisons_handle` |
| ✔ F-3 | `reopen_and_dup2` schloss das Ziel wieder und meldete Erfolg | Funktion entfernt (ES-9) |
| ✔ F-4 | `write_atomic` mit bloßem Dateinamen: `Err` nach erfolgtem `rename` | `write_atomic_mit_blossem_dateinamen` |
| ✔ F-5 | `available_space`/`classify_filesystem` versagten bei fehlendem relativem Pfad | `tests/relative_pfade.rs` |
| ✔ F-6 | `sweep_stale_tmp` löschte Temp-Dateien längerer Zielnamen | `sweep_spares_longer_target_names` |
| ✔ F-7 | Fehlerinjektion war prozessweit und traf parallele Tests | `injected_fault_stays_in_its_thread` |
| ✔ F-8 | Windows: Crate kompilierte nicht (`DRIVE_REMOTE`) | Cross-`clippy` |
| ✔ F-9 | Windows: unausgerichtete Puffer für `TOKEN_USER`/`ACL` (undefiniertes Verhalten) | Cross-`clippy`, nicht ausgeführt |
| ✔ F-10 | Windows: `available_space` meldete `u64::MAX`; ACL-Prüfung akzeptierte jeden ACE-Typ; `sync_and_publish` synchronisierte ein Nur-Lese-Handle | Cross-`clippy`, nicht ausgeführt |

## 4. Abhängigkeiten

| Richtung | Stand | Grund |
| --- | --- | --- |
| intern | keine | Ring 0, Wurzel |
| Nutzer | `store`, `vector`, `engine` (erlaubt), `benchmarks/contextra-bench` | `D-109` |
| extern | `memmap2`, `thiserror`, `tracing`, `libc`, `windows-sys` (neu: Features `SystemServices`, `WindowsProgramming`) | keine neue Crate |
| dev | `criterion`, `tempfile`, `contextra-testkit` | Bench-Medium |

## 5. Zielarchitektur

```
durable.rs     einzige Folge: Temp -> write -> fsync -> rename -> fsync(dir); FsOps-Naht,
               AtomicFileWriter, Optionen, DurabilityState
durability.rs  fsync-Primitiv, atomic_rename_durable, DurableFile; Hülle write_atomic
dir.rs         Verzeichnis-Sync
probe.rs       nächster existierender Vorfahr (crate-intern)
dirlock, fsclass, mmap, acl_win32, memory, posix, error
```

Entscheidungen dieser Revision (crate-lokal, umkehrbar):

| Nr. | Entscheidung | Begründung | Verworfen |
| --- | --- | --- | --- |
| ES-1 | `write_atomic` delegiert an `durable.rs`, Signatur bleibt | eine Implementierung ohne Bruch für Aufrufer; Temp-Name bytegleich | Funktion löschen: erst mit Schritt 8 |
| ES-2 | Ein `fsync`-Primitiv (`durable_flush_file`) für Writer, Verzeichnis und Append | eine Stelle für `EINTR` und Plattformunterschiede | `File::sync_all` daneben |
| ES-3 | Jeder Schreibfehler vergiftet `DurableFile` | Teil-Schreiben macht die Append-Position ungewiss. ENOSPC im WAL führt ohnehin zu `ReadOnlyDegraded` (R-10) | nur bei EIO vergiften |
| ES-4 | `mmap_readonly` bleibt eine sichere Funktion mit dokumentierter Vorbedingung | `unsafe fn` trüge `unsafe` nach `store` und `vector` (R-2) | Kopie in den Heap: verliert Zero-Copy |
| ES-5 | Ohne Rechtemodell liefern die ACL-Funktionen `Unsupported` | ein No-Op täuscht Schutz vor | Best Effort |
| ES-6 | `durability.rs` wird noch nicht gelöscht | Store-Pfade sind nicht umgestellt (RF-7) | sofort löschen |
| ES-7 | `reopen_and_dup2` lehnt `O_CREAT`/`O_TMPFILE` ab | ohne `mode`-Argument sind die Rechte undefiniert | `mode`-Parameter ohne Aufrufer |
| ES-9 | `reopen_and_dup2`, `fsmeta`, `map` entfernt; ersetzt ES-7 | keine Aufrufer und kein Plan; `dup2` war ungenutztes `unsafe` | behalten |
| ES-10 | `DurableFile`, `durable_flush_file`, `write_all_durable`, `atomic_rename_durable`, `write_atomic` bleiben | Bausteine für Schritt 7 (RF-7); `write_atomic` steht in SPEC R-4 | jetzt löschen |
| ES-8 | `sweep` verschont Temp-Dateien laufender Prozesse (Unix) | Löschen mitten im Schreiben lässt dessen `rename` scheitern; bei wiederverwendeter PID bleibt höchstens ein Rest liegen | Alter der Datei: braucht Uhr und Grenzwert |

## 6. Datenformate und Persistenz

Temp-Namen `.{ziel}.{pid}.{seq}.tmp` und `{ziel}.new.{pid}.{seq}` bleiben bytegleich (I-21, Golden-Test `write_atomic_private_sets_0600_and_scheme`). Das Aufräumen verlangt seit Revision 3 hinter dem Zielnamen eine numerische PID. Unter Unix bleiben Dateien laufender Prozesse liegen (`kill(pid, 0)`, ES-8). Sperrdatei `.dirlock`, wird nie gelöscht. Keine Inhaltsformate.

## 7. Fehlerverhalten

| Fall | Verhalten | Beleg (Test) |
| --- | --- | --- |
| EIO bei `fsync` | `Err`, Zustand bzw. Handle vergiftet, kein zweiter `fsync` | `poison_matrix_by_step_and_error_kind`, `failed_sync_data_poisons_handle` |
| ENOSPC beim atomaren Schreiben | `Err`, Temp entfernt, Ziel unverändert, wiederholbar | `enospc_leaves_target_unchanged_and_removes_tmp` |
| Schreibfehler vom Aufrufer ignoriert | `commit` verweigert | `commit_after_failed_write_is_refused` |
| Schreibfehler am Append-Handle | Handle vergiftet | `failed_write_poisons_handle` |
| `rename` scheitert | `DurableStep::Rename`, Temp entfernt | `failed_publish_removes_tmp_and_reports_rename` |
| Verzeichnis-Sync scheitert nach `rename` | `Err`, neuer Inhalt sichtbar, Dauerhaftigkeit ungewiss | `fault_at_every_step_yields_err_and_old_or_no_tmp` |
| Verzeichnis fehlt | `NotFound`, keine Vergiftung | `sync_dir_not_found_does_not_poison` |
| Plattform ohne Verzeichnis-Sync | `Ok(UnsupportedOnPlatform)` | `publish_without_dir_sync_support_is_ok_and_reports_unsupported` |
| Abbruch | synchron, nicht abbrechbar; Aufrufer nutzt `spawn_blocking` | – |

## 8. Invarianten und Garantiegrenzen

1. I-SYS-1: Nach fehlgeschlagenem `sync_*` folgt auf demselben Handle bzw. `DurabilityState` kein zweiter `fsync`. Die freien Funktionen `sync_dir`, `sync_file`, `durable_flush_file` sind zustandslos; dort trägt der Aufrufer diese Pflicht.
2. I-SYS-2: Atomares Schreiben macht nie eine unvollständige Datei sichtbar.
3. I-SYS-3: `unsafe` nur in `sys` und `simd`, jeder Block mit `// SAFETY:`.
4. I-SYS-4: Kein anderes Crate ruft `sync_all`/`sync_data`; offen bis Schritt 7/8.
5. I-SYS-5: Genau eine Implementierung „atomar und dauerhaft schreiben“ (innerhalb `sys` erfüllt, workspaceweit erst nach Schritt 8).
6. I-SYS-6: Kein Durable-Pfad verschluckt einen Fehler. Ausnahme ist das Aufräumen der Temp-Datei nach einem Primärfehler.

Garantiegrenzen: `mmap_readonly` und `SealedFile` erzwingen Unveränderlichkeit nicht; `SealedFile::new_verified` prüft nur die Länge. Kürzt ein fremder Prozess eine abgebildete Datei, endet der Prozess mit `SIGBUS`. `DirLock` wirkt nur gegen kooperierende Prozesse. Auf Windows entsteht eine private Temp-Datei kurz mit geerbten Rechten, solange sie leer ist. Auf Copy-on-Write-Dateisystemen ist Überschreiben kein Entfernen. `set_fd_limit`/`ensure_fd_limit` liefern auf Windows `true`, weil es dort kein `rlimit` gibt.

## 9. Öffentliche API

`durable` (Writer, Optionen, `publish`, `sweep_stale_tmp`, `DurabilityState`), `durability` (`durable_flush_file`, `write_all_durable`, `write_atomic`, `atomic_rename_durable`, `DurableFile`), `dir`, `DirLock`, `fsclass`, `mmap`, ACL, `memory`, `posix`, `Error`. Entfallen (ES-9): `reopen_and_dup2`, `fsmeta`, `map`. Verhaltensänderungen: F-1, F-2, F-6, ES-5, ES-8. Beschreibung in `crates/contextra-sys/API.md`.

## 10. Umsetzungsschritte

Test zuerst. Größe: S ≤ 200, M ≤ 600, L ≤ 1 500 geänderte Zeilen. Vorbedingung für 7 und 8: die Crash-Matrizen des Stores sind grün.

| Nr. | WP | Schritt | Test zuerst (rot, weil …) | Fertig, wenn | Größe |
| --- | --- | --- | --- | --- | --- |
| 1 | `F0.5` | ✔ Arch-Gate `d109` mit sinkender Ausnahmeliste | Altbestand | erledigt | S |
| 2 | `F1.3` | ✔ `FsClass` echt erkennen | `tmpfs` | erledigt | M |
| 3 | `F1.4` | ✔ ENOSPC über `FsOps` | Ziel verändert | erledigt | S |
| 4 | `F4.1` | ✔ `sys_bench` nur auf gültigem Medium | tmpfs | erledigt | S |
| 5 | `RP-8` | ✔ `AtomicWriteOptions` | Optionen fehlen | erledigt | M |
| 6 | `RP-8` | ✔ ein Verzeichnis-Sync | Vergiftung fehlt | erledigt | S |
| 6a | `RP-8` | ✔ F-1 bis F-10, ES-1 bis ES-7, `PS-F04`-Anteil in `sys` | Tests in §3 | erledigt (14.12.) | M |
| 7 | `RP-8` | Store-Pfade (WAL, SST, Manifest, Journal, Aktor) auf `DurableFile`/`durable`, je Pfad ein Commit | zweiter `fsync` nach Fehler möglich | `SYNC_AUSNAHMEN` je Pfad gesenkt | M je Pfad |
| 8 | `RP-8` | `vector`, `checkpoint`, `testkit` umstellen; danach `durability.rs` auf das Primitiv reduzieren | `sync_all` in `store` bleibt unbemerkt | `SYNC_AUSNAHMEN` ≤ 1, `pub fn` ≤ 45 | L |
| 9 | `F0.5` | Windows- und macOS-Runner: `cargo test -p contextra-sys`, Cross-`clippy` als billige Vorstufe | CI ohne Ziel-Lauf grün trotz Baufehler (F-8) | `B-9` geschlossen | M |
| 10 | `RP-4` | ✔ Fehlerinjektion nur `cfg(test)` und je Thread (F-7) | paralleler Test sieht Fehler | `check_no_global_faults.py` grün | S |

Nächster Schritt: 9, danach 7.

## 11. Teststrategie

- Unit-Tests neben dem Code; `tests/` nur über die öffentliche API.
- Tests, die Prozesszustand ändern (FD-Limit, Deskriptornummern), liegen in eigener Test-Binary: `tests/relative_pfade.rs` (Arbeitsverzeichnis).
- Temporäre Dateien nur über `tempfile`; Ausnahme ist der Test mit bloßem Dateinamen.
- Fehlerinjektion über `FsOps` oder den thread-lokalen Schalter.
- Cross-Prüfung: `cargo clippy -p contextra-sys --lib --target x86_64-pc-windows-msvc -- -D warnings`, ebenso `x86_64-apple-darwin`.
- Nicht testbar ohne passenden Host: Windows-DACL, `F_FULLFSYNC`, FAT/NFS/FUSE-Erkennung, echte EIO-Fehler des Kernels.

## 12. Gates und Messungen

| Gate | Befehl / Messung | Schwelle | Status (14.12., nach Schritt 6a) |
| --- | --- | --- | --- |
| Tests | `cargo test -p contextra-sys --locked` | grün | grün, 60 Tests, 20 Wiederholungen |
| Lint | `clippy --all-targets -D warnings`, Zero-Panic `-F` | grün | grün; `fmt` in `sys` grün (workspaceweit rot in `contextra`, `vector`) |
| Zielplattformen | Cross-`clippy` `--lib` | grün | macOS und Windows GNU grün; MSVC-Target nicht installiert |
| Fault-Gate | `tools/check_no_global_faults.py` | grün | grün |
| Unsafe-Insel, `d109` | `tests/arch` | 0 Verstöße | grün; `r3_osrng` rot (`crypto`) |
| Zeilenabdeckung | `llvm-cov` | ≥ 90 % Linux | nicht gemessen |
| `pub fn` | Zählung | ≤ 45 | 63, rot bis Schritt 8 |
| `fsync`-Latenz | `sys_bench` | Vorher/Nachher | nicht gemessen |

## 13. Risiken und Rückfall

| Risiko | Wirkung | Rückfall |
| --- | --- | --- |
| Windows-Zweige nie ausgeführt | Datenverlust oder zu offene Rechte unbemerkt | Schritt 9; Plattformaussage bis dahin einschränken |
| `durable_flush_file` statt `File::sync_all` verhält sich anders | Dauerhaftigkeit | Linux `fsync`, macOS `F_FULLFSYNC` wie zuvor; ein Commit rücksetzbar |
| Strengeres Aufräumschema übersieht alte Temp-Namen ohne PID | verwaiste Datei bleibt liegen, kein Datenverlust | Muster erweitern |
| Fremde Kürzung einer abgebildeten Datei | `SIGBUS` | `DirLock`, unveränderliche Dateien |
| Umstellung des Stores ändert `fsync`-Reihenfolge | Verlust bei Crash | Crash-Matrix zuerst, ein Pfad je Commit |

## 14. Offene Abhängigkeiten zu anderen Crates

| Partner | Abhängigkeit | Gegenstück |
| --- | --- | --- |
| `contextra-store` | Durable-Pfade umstellen (Schritt 7) | `crates/contextra-store/PLAN.md` §14 |
| `contextra-checkpoint` | Durable-Kopie (Schritt 8) | `crates/contextra-checkpoint/PLAN.md` §14 |
| `contextra-vector` | `persistence/durable` auf `sys::durable`; `DurabilityState::clear` bleibt für `vector` öffentlich | `crates/contextra-vector/PLAN.md` §14 |
| `contextra-testkit` | `bench_support` auf `sys` (Schritt 8) | `crates/contextra-testkit/PLAN.md` §14 |
| `contextra-arch-tests` | Gate `sync_all` | `tests/arch/PLAN.md` §14 |
| `contextra-ingest` | `limit_address_space` (`RLIMIT_AS`) für den Worker; wartet auf R-2 der Partner-Datei (neue Kante) | `crates/contextra-ingest/PLAN.md` §14 |

## 15. Änderungsprotokoll

| Datum | HEAD | Änderung | Entscheidung |
| --- | --- | --- | --- |
| 08.12.2026 | `ec076072c` | Erstfassung Rev. 13 | D-129 |
| 09.12.2026 | `b3395f690` | Schritte 1 bis 4 | D-109, D-57, D-84 |
| 11.12.2026 | `34cef743f` | Revision 2; Schritte 5 und 6 (`AtomicWriteOptions`, `dir.rs`) | RP-8, D-123, I-21 |
| 13.12.2026 | `c66c4cdf1` | Poison-Matrix, `dir_sync` in der Quittung, Windows ohne Verzeichnis-Sync | R-4, D-84 |
| 13.12.2026 | Basis `84b1f1294` | Revision 3: Schritte 6a und 10; Plan neu gefasst; `API.md`, `README.md` korrigiert | D-129, ES-1 bis ES-7 |
| 14.12.2026 | `12fd4a434` | §1, §3, §10, §12 auf den nachgeprüften Ist-Stand korrigiert; Revision-3-Fixes als offen geführt | R-12 |
| 14.12.2026 | Basis `12fd4a434` | F-1, F-2 behoben (Tests vorher rot): `commit` verweigert nach Schreibfehler, `DurableFile` vergiftet bei Schreibfehler | ES-1 bis ES-7 |
| 14.12.2026 | Basis `12fd4a434` | F-3, ES-7 behoben (tests/dup2_fd_kollision.rs und Flag-Test vorher rot) | ES-1 bis ES-7 |
| 14.12.2026 | Basis `12fd4a434` | F-4, F-5 behoben (tests/relative_pfade.rs vorher rot); ES-1/ES-2: `write_atomic` delegiert an `durable.rs`, ein `fsync`-Primitiv | ES-1 bis ES-7 |
| 14.12.2026 | Basis `12fd4a434` | F-6 behoben: `sweep` verlangt numerische PID und Folgenummer (Tests vorher rot); Fixtures auf das echte Namensschema | ES-1 bis ES-7 |
| 14.12.2026 | Basis `12fd4a434` | F-7 behoben: Fehlerinjektion je Thread mit RAII-Guard (Rot-Lauf riss vier fremde Tests mit) | ES-1 bis ES-7 |
| 14.12.2026 | Basis `12fd4a434` | F-8 bis F-10, ES-5 behoben; Beleg nur Cross-`clippy` (windows-gnu), nicht ausgeführt | ES-1 bis ES-7 |
| 14.12.2026 | Basis `0e70b406c` | `sweep` verschont laufende Schreiber (`sweep_spares_live_writers` vorher rot); Grenze: PID-Namensräume und fremde Hosts | ES-8 |
| 14.12.2026 | Basis `61fef6414` | API-Bereinigung und `unsafe`-Audit: tote Exporte entfernt, `mmap`-Vorbedingung im Rustdoc, `ensure_fd_limit` mit zwei kleinen Blöcken, Property-Test für Temp-Namen; `API.md`, `README.md` neu | ES-9, ES-10 |
