<!-- PLAN.md, Rang 4 nach docs/SPEC.md §2 (D-106). Normtext steht in der SPEC; diese Datei beschreibt nur die Umsetzung. -->
# PLAN `contextra-sys`

## 1. Kopf

| Feld | Wert |
| --- | --- |
| Crate | `contextra-sys` (`crates/contextra-sys`) |
| Ring/Klasse | 0 / A (Unsafe-Insel) |
| Disposition | behalten und ausbauen (`D-129`) |
| Stand | 08.12.2026, `HEAD ec076072c` |
| Reifegrad | funktionsfähig; `FsClass` nur über Pfade |
| Entscheidungen | D-129, D-84, D-109, D-27 |
| Befunde | `PA-37`, `AU-F13`, `AU-H03` |
| SPEC | §3.1, §4 R-2, R-4, §9.3 |

## 2. Zweck und Abgrenzung

Einziger Ort für betriebssystemnahe Dauerhaftigkeit: `fsync`/`F_FULLFSYNC`/`FlushFileBuffers`, `sync_dir` mit `DirSyncStatus`, `write_atomic`, `DirLock`, `mmap`, Dateisystemklasse `FsClass`, Windows-ACL.

**Nicht Aufgabe dieses Crates:**

- Formatwissen (WAL, SST, Segmente)
- Wiederholungslogik nach `fsync`-Fehlern (verboten, R-4)

## 3. Ist-Stand

Zählung am HEAD (`rg --files -t rust`, `wc -l`, `rg -c 'pub fn'`): **14** Rust-Dateien, **3108** Zeilen gesamt, davon **2745** unter `src/`, **60** `pub fn`. 2 Testdateien, 1 Bench, kein Fuzz.

**Module:** `acl_win32.rs`, `durability.rs` (`F_FULLFSYNC` Zeile 100), `durable.rs` (aus `vector` übernommen), `fsclass.rs` (`classify_filesystem` Zeile 25), `mmap.rs`

**Fähigkeiten** (Statusmarker nach `D-107`: E entschieden · C im Code · T durch Test · M durch Messung):

| Fähigkeit | E | C | T | M | Fundstelle / Anmerkung |
| --- | --- | --- | --- | --- | --- |
| `fsync` je Plattform | ✔ | ✔ | ◐ | ◐ | `durability.rs`; `sys_bench` misst nur im per `findmnt` geprüften Verzeichnis (`BENCH_DATA_DIR`/`target`), tmpfs ⇒ `INVALID`, Exit 2 (`PA-37`) |
| `sync_dir` → `DirSyncStatus` | ✔ | ◐ | ◐ | – | `D-84` |
| `durable.rs` (früher `vector`) | ✔ | ✔ | ◐ | – | `src/durable.rs`; SPEC §3.2 nannte das als offen (`W-130`) |
| `FsClass` echte Erkennung | ✔ | ✔ | ◐ | – | `fsclass.rs` arbeitet über Pfadmuster |
| Einziger `sync_all`-Ort | ✔ | ✗ | ◐ | – | `checkpoint/src/hardlink_cloner.rs` (3 Stellen) |

**Bekannte Defekte und Abweichungen:**

- Durability-Messwerte vor dem 09.12.2026 können auf tmpfs entstanden sein: Gate prüfte `target/`, der Bench maß aber in `/tmp` (`PA-37`).
- Gate `d109_kein_sync_all_ausserhalb_sys` (`tests/arch`) steht seit 09.12.2026; Ausnahmen (`SYNC_AUSNAHMEN`): `checkpoint` (2 Produktionsstellen, nicht 3; die dritte liegt im Testteil) sowie `store`, `ports/conformance`, `testkit/bench_support`, die der Plan nicht nannte.

## 4. Abhängigkeiten

| Richtung | Am HEAD | Ziel | Grund |
| --- | --- | --- | --- |
| intern | – | – | Ring 0, Wurzel |
| Nutzer | `store`, `vector` | `store`, `vector`, `checkpoint` | `D-109` |

**Externe Abhängigkeiten:** `libc`, `windows-sys` (je OS), `memmap2`.

## 5. Zielarchitektur

```
contextra-sys/src/
  durability.rs   sync_file(&File) -> Result<()>; vergiftet Handle bei Err (R-4)
  dir.rs          sync_dir(&Path) -> Result<DirSyncStatus>; DirLock
  atomic.rs       write_atomic(dir, name, bytes) -> Result<DirSyncStatus>
  durable.rs      DurableFile (aus vector)
  fsclass.rs      classify(&Path) -> FsClass  (statfs/f_fstypename/GetVolumeInformationW, Pfadmuster als 2. Stufe)
  mmap.rs, acl_win32.rs
```
Keine Locks außer `DirLock` (Datei-Sperre). Jeder `unsafe`-Block mit `// SAFETY:` und eigenem Test.

## 6. Datenformate und Persistenz

Temporäre Dateien `.{ziel}.{pid}.{counter}.tmp` (R-4). Keine eigenen Inhaltsformate.

## 7. Fehlerverhalten

| Fall | Verhalten | Beleg (Test) |
| --- | --- | --- |
| EIO bei `fsync` | `Err`, Handle vergiftet (`Poisoned`), kein zweiter `fsync` (R-4) | `FaultVfs`-Test in `store`; `sys` Unit-Test mit injiziertem Fehler |
| ENOSPC bei `write_atomic` | `Err`, temporäre Datei entfernt, Ziel unverändert | neuer Test Schritt 3 |
| Windows ohne Verzeichnis-Sync | `Ok(UnsupportedOnPlatform)`, kein Self-Poisoning | `D-84`-Test |
| Abbruch | synchron, nicht abbrechbar | – |

## 8. Invarianten und Garantiegrenzen

1. **I-SYS-1** Nach `Err` aus `sync_file` liefert jeder weitere Aufruf auf dem Handle `Poisoned`.
2. **I-SYS-2** `write_atomic` hinterlässt nie eine halbe Zieldatei.
3. **I-SYS-3** `unsafe` nur in diesem Crate und `simd` (`tests/arch`).
4. **I-SYS-4** Kein anderes Crate ruft `sync_all`/`sync_data` (Gate `D-109`).

**Garantiegrenze:** Auf Copy-on-Write-Dateisystemen (btrfs, ZFS, APFS, ReFS) ist Überschreiben kein physisches Entfernen; `FsClass` meldet das, `erase` sagt `Unproven` (SPEC §5.5).

## 9. Öffentliche API

`sync_file`, `sync_dir`, `write_atomic`, `DirLock`, `DurableFile`, `classify`, `FsClass`, `DirSyncStatus`, `mmap`-Hilfen. Ziel ≤ 45 `pub fn` (HEAD 60).

## 10. Umsetzungsschritte

Ein Schritt = ein PR. Der Test des Schritts wird zuerst geschrieben und ist rot aus dem genannten Grund; danach die einfachste korrekte Umsetzung. Größe: S ≤ 200, M ≤ 600, L ≤ 1 500 geänderte Zeilen. „Rückbau“ = Anteil gelöschter Zeilen.

| Nr. | WP | Schritt | Test zuerst (rot, weil …) | Fertig, wenn | Größe | Rückbau |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | `F0.5` | Arch-Gate „kein `sync_all`/`sync_data` außerhalb `sys`“ mit Ausnahmeliste (nur sinkend) | Gate rot durch `checkpoint/src/hardlink_cloner.rs` | Ausnahmeliste enthält genau diese Stelle | S | 0 % |
| 2 | `F1.3` | `FsClass` echt erkennen (Linux `statfs` f_type, macOS `f_fstypename`, Windows `GetVolumeInformationW`) | Test: tmpfs-Verzeichnis ⇒ `FsClass::Tmpfs` (rot: Pfadmuster erkennt es nicht) | drei OS grün | M | 10 % |
| 3 | `F1.4` | ENOSPC-Test für `write_atomic` über `FaultVfs` | Test erwartet Ziel unverändert (rot: kein Test) | grün | S | 0 % |
| 4 | `F4.1` | `sys_bench` nur auf validiertem Medium (`PA-37`) | Bench bricht auf tmpfs mit `INVALID` ab (rot: misst) | `findmnt`-Prüfung im Bench | S | 0 % |

## 11. Teststrategie

- Unit-Tests je Plattformpfad (CI drei OS).
- Fehlerinjektion über `contextra-testkit::FaultVfs`.
- Jeder `unsafe`-Block hat einen Test, der ihn ausführt.

## 12. Gates und Messungen

| Gate | Befehl / Messung | Schwelle | Status |
| --- | --- | --- | --- |
| Unsafe-Insel | `tests/arch` `unsafe_nur_in_inseln` | 0 Verstöße | ✔ |
| `sync_all` nur hier | `tests/arch` (neu) | Ausnahmeliste sinkt | neu |
| `fsync` je Commit-Batch | `strace -c` (Linux, R1) | ≤ 1 | offen bis `V3E` |

## 13. Risiken und Rückfall

| Risiko | Wirkung | Rückfall |
| --- | --- | --- |
| `statfs`-Magic unbekannt | falsche Klasse | Pfadmuster als zweite Stufe; unbekannt ⇒ `Unknown` mit Warnung |

## 14. Offene Abhängigkeiten zu anderen Crates

| Partner | Abhängigkeit | Gegenstück |
| --- | --- | --- |
| `contextra-store` | einziger Durable-Pfad | `crates/contextra-store/PLAN.md` §14 |
| `contextra-checkpoint` | Gate „kein `sync_all` außerhalb `sys`“ (sys Schritt 1) | `crates/contextra-checkpoint/PLAN.md` §14 |
| `contextra-vector` | hat `durable.rs` übernommen | `crates/contextra-vector/PLAN.md` §14 |
| `contextra-arch-tests` | sys Schritt 1 | `tests/arch/PLAN.md` §14 |

## 15. Änderungsprotokoll

| Datum | HEAD | Änderung | Entscheidung |
| --- | --- | --- | --- |
| 08.12.2026 | `ec076072c` | Erstfassung Rev. 13 | D-129 |
| 09.12.2026 | `3a055b970` | Schritt 1: Gate `d109` mit sinkender Ausnahmeliste; Liste enthält zusätzlich `store`/`ports`/`testkit`-Stellen | D-109 |
| 09.12.2026 | `b3395f690` | Schritt 2: `SysFsClass::Tmpfs`, Windows-Erkennung über `GetVolumeInformationW`, Pfadmuster nur zweite Stufe, `Unknown` mit Warnung; Windows/macOS ungetestet (nur CI). `types::FsClass::Tmpfs` bewusst nicht ergänzt, `store` bildet `Tmpfs` auf `Local` ab | D-57 |
| 09.12.2026 | `b3395f690` | Schritt 3: ENOSPC-Test (`Write`, `SyncFile`) über die `FsOps`-Naht von `durable.rs` statt `FaultVfs` (`FaultVfs` bedient den Port `Vfs`, nicht `FsOps`); `durability::write_atomic` hat keine Naht und bleibt ohne ENOSPC-Test. Rot-Probe: Aufräumen in `Drop` entfernt ⇒ Test rot | D-84 |
| 09.12.2026 | `b3395f690` | Schritt 4: `bench_data_dir`/`require_real_fsync_in` in `testkit`; `sys_bench` misst im geprüften Verzeichnis und bricht auf tmpfs mit `INVALID` ab | PA-37 |
| 09.12.2026 | `plan/vector-s7` | Partner-Update: `contextra-vector` Schritt 7 nutzt `durable::write_atomic_bytes` und `mmap::mmap_readonly` für Vektorsegmente | A-16 |
