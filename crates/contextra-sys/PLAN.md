<!-- PLAN.md, Rang 4 nach docs/SPEC.md §2 (D-106). Normtext steht in der SPEC; diese Datei beschreibt nur die Umsetzung. -->
# PLAN `contextra-sys`

## 1. Kopf

| Feld | Wert |
| --- | --- |
| Crate | `contextra-sys` (`crates/contextra-sys`) |
| Ring/Klasse | 0 / A (Unsafe-Insel) |
| Disposition | behalten und ausbauen (`D-129`); **einzige** Implementierung des Durable-Writes (Wurzel `RP-8`, RF-7) |
| Stand | 11.12.2026, `HEAD dd639cc` (Revision 2, ersetzt die Fassung vom 08.12.2026) |
| Reifegrad | funktionsfähig; **zwei parallele Atomic-Write-APIs**, Bausteine für den Store ungenutzt, Windows-`sync_dir` unbestätigt |
| Entscheidungen | D-129, D-84, D-109, D-27, D-151 (offen, RF-1) |
| Befunde | `PA-37`, `AU-F13`, `AU-H03`, Wurzel `B-9`, `B-10`, `RP-8`, RF-7 |
| SPEC | §3.1, §4 R-2, R-4, R-10, §9.3 |

## 2. Zweck und Abgrenzung

Einziger Ort für betriebssystemnahe Dauerhaftigkeit (R-4, `D-109`): `fsync`/`F_FULLFSYNC`/`FlushFileBuffers`, `sync_dir` mit `DirSyncStatus`, atomares Schreiben mit Temp-Datei und Rename, `DirLock`, `mmap`, Dateisystemklasse `FsClass`, Windows-ACL, Prozessgrenzen (`fd`-Limit, freier Platz, physischer Speicher).

**Nicht Aufgabe dieses Crates:**

- Formatwissen (WAL, SST, Segmente, Manifest)
- Wiederholungslogik nach `fsync`-Fehlern (verboten, R-4)
- die Test-Naht `Vfs`/`CrashVfs`/`FaultVfs` (liegt in `ports`/`store`/`testkit`; sie **ruft** `sys` auf und enthält keine eigene Durable-Logik)

## 3. Ist-Stand

Zählung am HEAD `dd639cc`: **10** Dateien unter `src/`, **2 804** Zeilen `src`, **209** Zeilen `tests/` (`dirlock.rs`, `integration_tests.rs`), 1 Bench (`sys_bench`), 1 Example, kein Fuzz, **60** `pub fn` (Ziel ≤ 45). 33 `unsafe`-Treffer (Auszählung je Datei: `acl_win32` 7, `fsclass` 8, `posix` 6, `durability` 5, `memory` 4, `mmap` 2, `durable` 0, `dirlock` 0).

**Größte Module:** `durable.rs` (719), `durability.rs` (611), `acl_win32.rs` (517), `mmap.rs` (292), `posix.rs` (235), `fsclass.rs` (183).

**Fähigkeiten** (Statusmarker nach `D-107`: E entschieden · C im Code · T durch Test · M durch Messung):

| Fähigkeit | E | C | T | M | Fundstelle / Anmerkung |
| --- | --- | --- | --- | --- | --- |
| `fsync` je Plattform | ✔ | ✔ | ◐ | ◐ | `durability.rs` (`durable_flush_file`, `F_FULLFSYNC`); `sys_bench` misst nur im geprüften Medium (`PA-37`) |
| `sync_dir` → `DirSyncStatus` | ✔ | ✔ | ◐ | – | `dir.rs` (einziger Verzeichnis-Sync, Store-`RealFs` delegiert); Vergiftung über `DurabilityState::sync_dir`; Windows-Zweig ungetestet (B-9) |
| Atomares Schreiben mit Seam, Vergiftung, Quittung | ✔ | ✔ | ✔ | – | `durable.rs`: `FsOps`, `AtomicFileWriter`, `CommitReceipt`, `DurableError`, `DurabilityState`, `publish`, `sweep_stale_tmp`, `AtomicWriteOptions { private, tmp_scheme }` mit `write_atomic_with` (kein `unsafe`); ENOSPC-Test über `FsOps`; Golden-Test Temp-Schemata und 0600 |
| Atomares Schreiben (zweite API) | – | ✔ | ◐ | – | `durability.rs`: `write_atomic`, `atomic_rename_durable`, `write_all_durable`, `durable_flush_file`, `DurableFile`, **0 Aufrufer außerhalb `sys`** (Wurzel §3.5) |
| `FsClass` echte Erkennung | ✔ | ✔ | ◐ | – | `fsclass.rs`; Linux `statfs`, Windows `GetVolumeInformationW`; macOS/Windows nur CI |
| `DirLock` | ✔ | ✔ | ✔ | – | `dirlock.rs`, Test `dirlock.rs` |
| `mmap` read-only, `SealedMap`/`SealedFile` | ✔ | ✔ | ◐ | – | `mmap.rs`; Nutzer `store` (`sstable/reader.rs`), `vector` |
| ACL `set_restrictive_file_acl`, `verify_file_acl_owner_only` | ✔ | ✔ | ◐ | – | `acl_win32.rs`; Nutzer `store/io_seam/real_fs.rs` |
| Einziger `sync_all`-Ort | ✔ | ✗ | ◐ | – | `tests/arch` führt **12** `SYNC_AUSNAHMEN` (Wurzel `B-10`); darf nur sinken |
| Fehlerinjektion in `durability.rs` | – | ✔ | ◐ | – | `set_fail_fsync`/`should_fail_fsync` (globaler Zustand, Gate `tools/check_no_global_faults.py` prüfen) |

**Bekannte Defekte und Abweichungen:**

- **Zwei APIs für dasselbe** (`durability.rs` 611 Zeilen und `durable.rs` 719 Zeilen); jede hat eigene Fehlertypen. Die vier Elemente von `durability.rs` ohne Produktaufrufer sind **die Bausteine, die R-4 für den Store vorsieht** (RF-7): sie werden übernommen, nicht blind gelöscht.
- `durable.rs::sync_file` und `durability.rs::durable_flush_file` sind zwei `fsync`-Einstiegspunkte; I-SYS-1 (Vergiftung) ist nur in `DurableFile` und `DurabilityState` umgesetzt, nicht im freien Funktionspfad.
- `tracing::warn!` an zwei Stellen (`fsclass.rs:50`, `durable.rs:333`) ist ein Log, kein Fehlerpfad; darf keinen Fehler ersetzen (`D-93`).
- Durability-Messwerte vor dem 09.12.2026 können auf tmpfs entstanden sein (`PA-37`).
- `sys` hat `dev-dependency` auf `contextra-testkit` (Bench-Hilfen); `testkit/bench_support.rs` steht in `SYNC_AUSNAHMEN` und ist nach Schritt 8 auf `sys` umzustellen.

## 4. Abhängigkeiten

| Richtung | Am HEAD | Ziel | Grund |
| --- | --- | --- | --- |
| intern | – | – | Ring 0, Wurzel |
| Nutzer | `store`, `vector`, `engine` (laut `capabilities.toml` erlaubt), `checkpoint` (offen) | `store`, `vector`, `checkpoint`, `testkit` | `D-109` |
| extern | `memmap2`, `thiserror`, `tracing`, `libc` (unix), `windows-sys` (windows) | unverändert | – |
| dev | `criterion`, `tempfile`, `contextra-testkit` | `criterion`, `tempfile`, `testkit` nur für Bench-Medium | – |

## 5. Zielarchitektur

```
contextra-sys/src/
  durable.rs     EINE Durable-Write-Implementierung (Basis, RF-7): FsOps-Seam, AtomicFileWriter,
                 AtomicWriteOptions { private, tmp_scheme }, DurableFile (aus durability.rs), CommitReceipt,
                 DurableError mit DurableStep, DurabilityState (Vergiftung, R-4/R-10), publish, sweep_stale_tmp
  dir.rs         sync_dir(&Path) -> Result<DirSyncStatus>  (einziger Verzeichnis-Sync, auch Windows)
  fsclass.rs     classify(&Path) -> FsClass (statfs / f_fstypename / GetVolumeInformationW; Pfadmuster 2. Stufe)
  dirlock.rs, mmap.rs, acl_win32.rs, posix.rs, memory.rs
  durability.rs  (entfällt nach Schritt 8; Bausteine sind in durable.rs/dir.rs aufgegangen)
```

```rust
/// Optionen für atomares Schreiben. `private` setzt 0600 (Unix) bzw. restriktive ACL (Windows).
pub struct AtomicWriteOptions {
    pub private: bool,
    /// Namensschema der Temp-Datei; Standard `.{ziel}.{pid}.{counter}.tmp`,
    /// Manifest: `MANIFEST.new.<pid>.<rand>` (bestehendes Format, I-21).
    pub tmp_scheme: TmpScheme,
}
pub fn write_atomic_with(dest: &Path, data: &[u8], opts: &AtomicWriteOptions) -> Result<CommitReceipt, DurableError>;
```

Reihenfolge je Durable-Write (eine Stelle, R-4): Temp schreiben → `sync_file(tmp)` → `rename` → `sync_dir(parent)`. Nach einem fehlgeschlagenen `sync_*` ist der Handle vergiftet, es folgt **kein** zweiter `fsync`. `fsync`-EIO im WAL meldet `DurabilityOutcomeUnknown` (R-10); das entscheidet `store`, `sys` liefert nur den Fehler mit `DurableStep`.

Keine Locks außer `DirLock` (Datei-Sperre). Jeder `unsafe`-Block mit `// SAFETY:` und eigenem Test. Globaler Zustand für Fehlerinjektion nur hinter dem Testfeature oder über die `FsOps`-Naht, nie im Release.

## 6. Datenformate und Persistenz

Temporäre Dateien `.{ziel}.{pid}.{counter}.tmp` (R-4); Manifest-Rollover nutzt `MANIFEST.new.<pid>.<rand>`. **Beide Schemata bleiben byte-identisch** (I-21) und sind Optionen, nicht neue Formate. Keine eigenen Inhaltsformate.

## 7. Fehlerverhalten

| Fall | Verhalten | Beleg (Test) |
| --- | --- | --- |
| EIO bei `fsync` | `Err`, Handle vergiftet, kein zweiter `fsync` (R-4) | `FsOps`-Fehlerinjektion in `sys`; `FaultVfs`-Test in `store` |
| ENOSPC bei `write_atomic` | `Err`, Temp entfernt, Ziel unverändert | ✔ ENOSPC-Test über `FsOps` (Write, SyncFile) |
| Verzeichnis fehlt bei `sync_dir` | `NotFound` bleibt `NotFound` | Test Schritt 5 (Wurzel 8.3) |
| Windows ohne Verzeichnis-Sync | `Ok(UnsupportedOnPlatform)`, kein Self-Poisoning | `D-84`-Test, Windows-Runner (`F0.5`) offen |
| Abbruch | synchron, nicht abbrechbar; aufrufende Schicht nutzt `spawn_blocking` | – |
| Rename erfolgreich, `sync_dir` scheitert | `Err` mit `DurableStep::SyncDir`, Zustand „sichtbar, Dauerhaftigkeit ungewiss“ | `CrashVfs`-Matrix (Wurzel P3.6) |

## 8. Invarianten und Garantiegrenzen

1. **I-SYS-1** Nach `Err` aus `sync_file` liefert jeder weitere Aufruf auf dem Handle `Poisoned`; gilt für **alle** Einstiege (nicht nur `DurableFile`).
2. **I-SYS-2** `write_atomic` hinterlässt nie eine halbe Zieldatei.
3. **I-SYS-3** `unsafe` nur in diesem Crate und `simd` (`tests/arch`), jeder Block mit `// SAFETY:`.
4. **I-SYS-4** Kein anderes Crate ruft `sync_all`/`sync_data` (Gate `D-109`); `SYNC_AUSNAHMEN` sinkt von 12 auf ≤ 1.
5. **I-SYS-5** Es gibt genau **eine** Implementierung „atomar und dauerhaft schreiben“ (Wurzel Kap. 2.2).
6. **I-SYS-6** Kein Durable-Pfad verschluckt einen Fehler (`let _ =`, `.ok()`, nur `warn!`; I-13, `D-93`).

**Garantiegrenze:** Auf Copy-on-Write-Dateisystemen (btrfs, ZFS, APFS, ReFS) ist Überschreiben kein physisches Entfernen; `FsClass` meldet das, `erase` sagt `Unproven` (SPEC §5.5). Windows-`sync_dir` ist bis zum Windows-Runner **nicht bestätigt**.

## 9. Öffentliche API

Ziel: `write_atomic_with`/`AtomicFileWriter`, `DurableFile`, `sync_file`, `sync_dir`, `DirLock`, `classify`/`FsClass`, `mmap`-Hilfen (`SealedMap`, `SealedFile`), ACL-Funktionen, `available_space`, `ensure_fd_limit`/`set_fd_limit`, `physical_memory_bytes`. Ziel ≤ 45 `pub fn` (HEAD 60). Entfallen nach Schritt 8: die doppelten Einstiege in `durability.rs`. `API.md` ist generiert (Rang 6).

## 10. Umsetzungsschritte

### Vorrang: Rev. 14 (Produktspezifikation, 13.12.2026)

Diese Schritte gehen den übrigen Schritten in §10 vor (`D-168`, SPEC §11). Test zuerst. Status: alle offen.

- **Phase 0.** Übrige offene Schritte ruhen.
- **Phase 1.** `PS-F04`: Verhalten der Dateisystemklassifikation bei fehlendem Verzeichnis mit `store` abstimmen und testen.

Ein Schritt = ein PR, direkt auf `main`. Test zuerst, rot aus dem genannten Grund. Größe: S ≤ 200, M ≤ 600, L ≤ 1 500 geänderte Zeilen. **Vorbedingung für 3 bis 8:** Crash-Matrizen P3.6 und P4.2 des Stores sind grün (Wurzel §8.2), Golden/Fixtures ändern sich nicht (I-21).

| Nr. | WP | Schritt | Test zuerst (rot, weil …) | Fertig, wenn | Größe | Rückbau |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | `F0.5` | ✔ Arch-Gate `d109` mit sinkender Ausnahmeliste | Gate rot durch Altbestand | erledigt (09.12.) | S | 0 % |
| 2 | `F1.3` | ✔ `FsClass` echt erkennen | `tmpfs` ⇒ `Tmpfs` | erledigt (`b3395f690`); Windows/macOS nur CI | M | 10 % |
| 3 | `F1.4` | ✔ ENOSPC-Test über `FsOps` | Ziel unverändert | erledigt | S | 0 % |
| 4 | `F4.1` | ✔ `sys_bench` nur auf validiertem Medium | tmpfs ⇒ `INVALID` | erledigt (`PA-37`) | S | 0 % |
| 5 | `RP-8` 8.0/8.1 | ✔ Aufrufer von `durability::*` und `durable::*` außerhalb `sys` zählen und im PR festhalten; `AtomicWriteOptions { private, tmp_scheme }` einführen | `write_atomic_private_sets_0600_and_scheme` (Modusbits 0600 Unix, Namensschema, Aufräumen alter Temp-Dateien; rot: Optionen fehlen) | erledigt (11.12.): `AtomicWriteOptions`, `TmpScheme { Hidden, NewSuffix }`, `write_atomic_with`; Aufrufer siehe §15 | M | 0 % |
| 6 | `RP-8` 8.2/8.3 | ✔ `sys::sync_dir` als einziger Verzeichnis-Sync, `DirSyncStatus` auf beiden Plattformen; `RealFs::sync_dir` im Store delegiert (Partnerschritt `store`) | `sync_dir_missing_dir_is_notfound` und `sync_dir_after_failure_poisons` (rot: Poison nur in `DurableFile`) | erledigt (11.12.): `dir.rs`, `DurabilityState::sync_dir`, Store delegiert; Windows-Test erst mit Runner (`F0.5`), bis dahin `B-9` offen | S | 0 % |
| 7 | `RP-8` 8.4 | `DurableFile`/`write_all_durable`/`durable_flush_file` übernehmen für WAL (`io_seam/append_file`, `wal/mfw5`), SST-Builder, Manifest, Journal, Aktor; je `SYNC_AUSNAHMEN`-Eintrag ein PR im Partner-Crate | Test „nach fehlgeschlagenem `sync_*` folgt kein zweiter `fsync`“ (Zähler), `one_fsync_per_document` | `SYNC_AUSNAHMEN` je Pfad gesenkt | M je Pfad | – |
| 8 | `RP-8` 8.5–8.8 | `vector/persistence/durable`, `checkpoint/hardlink_cloner`, `testkit/bench_support` auf `sys`; danach `durability.rs` und doppelte Fehlertypen löschen; `sys/PLAN.md`, `API.md` nachführen | `SYNC_AUSNAHMEN` ≤ 1 (testkit/conformance); Rot-Probe: ein `sync_all` in `store` einfügen | eine Implementierung; `pub fn` ≤ 45 | L | ca. 600 Zeilen (obere Grenze Wurzel) |
| 9 | `F0.5` | Windows-Runner: `sync_dir`, ACL, `FsClass` | CI-Job rot ohne Runner | `B-9` geschlossen oder Plattformaussage eingeschränkt | M | 0 % |
| 10 | `RP-4` | `set_fail_fsync`/`should_fail_fsync` auf `FsOps`-Naht beschränken; Gate `check_no_global_faults.py` grün prüfen | Gate rot, falls globaler Zustand im Release | Fehlerinjektion nicht im Release-Baum | S | – |

**Reihenfolge:** 5 und 6 zuerst (klein, abwärtskompatibel), 7 je Pfad seriell (Wurzel §8.3), 8 zuletzt; 9 unabhängig und früh, sobald ein Runner existiert.

## 11. Teststrategie

- Unit-Tests je Plattformpfad (CI drei OS).
- Fehlerinjektion über die `FsOps`-Naht und `contextra-testkit::FaultVfs`; Crash-Matrix über `CrashVfs` im Store.
- Jeder `unsafe`-Block hat einen Test, der ihn ausführt.
- Golden: Temp-Dateinamen-Schemata und Datei-Modusbits (0600) als Tests, damit `AtomicWriteOptions` kein Format ändert.
- Bench `sys_bench` nur auf realem Medium; Messwerte in `evidence/`.

## 12. Gates und Messungen

| Gate | Befehl / Messung | Schwelle | Status |
| --- | --- | --- | --- |
| Unsafe-Insel | `tests/arch` `unsafe_nur_in_inseln` | 0 Verstöße | ✔ |
| `sync_all` nur hier | `tests/arch` `d109_kein_sync_all_ausserhalb_sys` | `SYNC_AUSNAHMEN` 12 → ≤ 1 | ◐ (Gate steht, Liste nicht gesenkt) |
| Eine Durable-Implementierung | Arch-Zähler (Aufrufer der doppelten API) | 0 | neu, rot bis Schritt 8 |
| `fsync` je Commit-Batch | `strace -c` (Linux, R1), Zähler über `CrashVfs` | ≤ 1 | offen bis `V3E`/`F3.2` |
| `pub fn` | Zähltest | ≤ 45 | 60, rot |
| Windows `sync_dir` | Windows-Runner | grün | offen (B-9) |

## 13. Risiken und Rückfall

| Risiko | Wirkung | Rückfall |
| --- | --- | --- |
| Zusammenlegen verändert Durability-Semantik | Datenverlust bei Crash | Crash-Matrix zuerst; je Pfad ein PR; alte Pfade bleiben bis zum Gleichwertigkeitsbeweis |
| `durability.rs` zu früh gelöscht | R-4 für den Store nicht erfüllbar | Übernehmen vor Löschen (RF-7) |
| `statfs`-Magic unbekannt | falsche Klasse | Pfadmuster als zweite Stufe; unbekannt ⇒ `Unknown` mit Warnung |
| Windows `sync_dir` verhält sich anders als angenommen | Datenverlust-Risiko auf Windows | Windows-Runner; bis dahin Plattformaussage in Doku einschränken |
| Doppelter `fsync` nach Fehler | verletzt R-4/R-10 | Zähler-Test, Poison in allen Einstiegen |

## 14. Offene Abhängigkeiten zu anderen Crates

| Partner | Abhängigkeit | Gegenstück |
| --- | --- | --- |
| `contextra-store` | einziger Durable-Pfad; 9 Pfade der `SYNC_AUSNAHMEN` umzustellen (Schritt 7); `RealFs::sync_dir` delegiert (Schritt 6) | `crates/contextra-store/PLAN.md` §14 |
| `contextra-checkpoint` | `hardlink_cloner` auf `sys` (Schritt 8, mit Wurzel `P7.5`) | `crates/contextra-checkpoint/PLAN.md` §14 |
| `contextra-vector` | `persistence/durable.rs` auf `sys::durable` (Schritt 8); nutzt `write_atomic_bytes`, `mmap_readonly` und seit 11.12.2026 den Typ `ReadOnlyMap` (kein direktes `memmap2` mehr im Vector-Crate) | `crates/contextra-vector/PLAN.md` §14 |
| `contextra-testkit` | `bench_support` auf `sys`; `conformance` bleibt begründete Ausnahme | `crates/contextra-testkit/PLAN.md` §14 |
| `contextra-arch-tests` | Gate-Zähler `SYNC_AUSNAHMEN`, Zähler „doppelte API“ | `tests/arch/PLAN.md` §14 |

## 15. Änderungsprotokoll

| Datum | HEAD | Änderung | Entscheidung |
| --- | --- | --- | --- |
| 08.12.2026 | `ec076072c` | Erstfassung Rev. 13 | D-129 |
| 09.12.2026 | `3a055b970` | Schritt 1: Gate `d109` mit sinkender Ausnahmeliste | D-109 |
| 09.12.2026 | `b3395f690` | Schritt 2: `SysFsClass::Tmpfs`, Windows-Erkennung über `GetVolumeInformationW`; macOS/Windows ungetestet | D-57 |
| 09.12.2026 | `b3395f690` | Schritt 3: ENOSPC-Test über die `FsOps`-Naht von `durable.rs`; `durability::write_atomic` ohne Naht bleibt ohne ENOSPC-Test | D-84 |
| 09.12.2026 | `b3395f690` | Schritt 4: `bench_data_dir`/`require_real_fsync_in`; `sys_bench` bricht auf tmpfs mit `INVALID` ab | PA-37 |
| 09.12.2026 | `plan/vector-s7` | `vector` Schritt 7 nutzt `durable::write_atomic_bytes` und `mmap::mmap_readonly` | A-16 |
| 11.12.2026 | `dd639cc` | **Revision 2:** Ist-Stand neu gezählt (2 804 Zeilen, 60 `pub fn`); zwei Atomic-Write-APIs als Defekt und `RP-8`-Zielzustand (`durable.rs` als Basis, `durability.rs`-Bausteine übernehmen, RF-7) aufgenommen; neue Schritte 5 bis 10 (`AtomicWriteOptions`, `sync_dir`-Einstieg, Umstellung der 12 `SYNC_AUSNAHMEN`, Windows-Runner, Fehlerinjektion); Schritte 1 bis 4 als erledigt markiert | D-129, Wurzel-PLAN Rev. 2 |
| 11.12.2026 | `e92efe009` | Schritt 5: `AtomicWriteOptions { private, tmp_scheme }`, `TmpScheme::{Hidden, NewSuffix}` (`.{ziel}.{pid}.{seq}.tmp` bzw. `MANIFEST.new.<pid>.<seq>`, bytegleich zu `store`), `write_atomic_with`, `TmpScheme::sweep`; `FsOps::create_new` mit `private` (0600 bzw. Eigentümer-ACL ohne Fenster, `D-123`). Test `write_atomic_private_sets_0600_and_scheme`. **Aufrufer-Zählung 8.0:** `durability::*` außerhalb `sys`: 0; `durable::*`: nur `vector` (`write_atomic_bytes` in `index.rs`, `DurableError`/`DurableStep` in `error.rs`, `sweep_stale_tmp` in `hnsw/types.rs`, Re-Export `persistence::durable`). `pub fn` +4 (`tmp_path`, `sweep`, `create_with_opts`, `write_atomic_with`; Doku von `unique_tmp_path` korrigiert, kein `{rand}`-Anteil) | RP-8, D-123, I-21 |
| 11.12.2026 | `34cef743f` | Schritt 6: neues Modul `dir.rs` mit `sync_dir`/`DirSyncStatus` (aus `durability.rs`); fehlendes Verzeichnis ist auch unter Windows `NotFound`; `DurabilityState::sync_dir` vergiftet nach Fehler und verweigert danach ohne zweiten `fsync`; `durable_flush_dir` aus der öffentlichen API entfernt (keine Aufrufer außerhalb `sys`, `pub fn` −1 netto 0). Store-`RealFs::sync_dir` delegiert. Tests `sync_dir_missing_dir_is_notfound`, `sync_dir_after_failure_poisons`, Store `real_fs_sync_dir_delegates_and_keeps_notfound` | RP-8, B-9, R-4 |
| 2026-12-13 | c66c4cdf1 | Abschnitt „Vorrang: Rev. 14“ in §10 ergänzt (`docs/PRODUKTSPEZIFIKATION.md`); nur Planänderung, kein Code. | `D-168` |
| 2026-12-13 | (uncommitted) | Schritt 1 (S1, SYS-01/02): Windows-`sync_dir` über `FsOps::dir_sync_supported()` als `Ok(UnsupportedOnPlatform)` statt Fehler, `publish_with`/`commit` melden `DirSyncStatus`, `CommitReceipt.dir_sync`; `RealFs::rename` unter Windows `MoveFileExW(REPLACE_EXISTING \| WRITE_THROUGH)`, ohne Retry. Test `publish_without_dir_sync_support_is_ok_and_reports_unsupported` (rot: fehlende API), Test `commit_receipt_carries_dir_sync_status`. Windows-Verhalten nur über den simulierten Pfad belegt, Runner offen (B-9). Plus `contextra-types/error_dto.rs`: Arm für `Closed` (fremde Arbeit, nur Kompilierfix, Duplikat wieder entfernt) | SYS-01, SYS-02, R-4, D-84 |
| 2026-12-13 | (uncommitted) | Schritt 2 (S2, SYS-03/15): Poison-Matrix als `DurableError::poisons()` (fsync-Schritte immer, EIO in jedem Schritt, sonst nie); `observe` nutzt sie. `DurableStep::poisons()` entfällt. `DurabilityState::sync_dir` liefert `SyncDirError::{Poisoned(Poisoned), Io(DurableError)}`; `NotFound` vergiftet nicht mehr. Tests `poison_matrix_by_step_and_error_kind`, `sync_dir_not_found_does_not_poison`, `sync_failure_poisons_and_reports_poisoned_type`. Offen: `DurabilityState::clear()` bleibt `pub`, weil `contextra-vector` es nutzt (Einschränkung braucht Rückfrage d) | SYS-03, SYS-15, R-4 |
