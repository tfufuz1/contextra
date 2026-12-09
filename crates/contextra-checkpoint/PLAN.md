<!-- PLAN.md, Rang 4 nach docs/SPEC.md §2 (D-106). Normtext steht in der SPEC; diese Datei beschreibt nur die Umsetzung. -->
# PLAN `contextra-checkpoint`

## 1. Kopf

| Feld | Wert |
| --- | --- |
| Crate | `contextra-checkpoint` (`crates/contextra-checkpoint`) |
| Ring/Klasse | 1 / B |
| Disposition | umbauen (`D-137`) |
| Stand | 08.12.2026, `HEAD ec076072c` |
| Reifegrad | vorhanden, eigener Durable-Pfad |
| Entscheidungen | D-137, D-109, D-77 |
| Befunde | `W-73`, `W-90`, `W-97` |
| SPEC | §6.7, §9.4 |

## 2. Zweck und Abgrenzung

Sicherung und Wiederherstellung: Kopie der unveränderlichen Dateien plus WAL-Präfix bis zu einer `CommitSeq`; Wiederherstellung öffnet wie ein Start.

**Nicht Aufgabe dieses Crates:**

- Hardlink-Klone
- eigene `fsync`-Aufrufe
- Kopie von Quarantäne-Dateien

## 3. Ist-Stand

Zählung am HEAD (`rg --files -t rust`, `wc -l`, `rg -c 'pub fn'`): **28** Rust-Dateien, **10250** Zeilen gesamt, davon **5435** unter `src/`, **101** `pub fn`. 15 Testdateien, 1 Bench.

**Module:** u. a. `hardlink_cloner.rs` (3× `sync_all`); im Crate-Wurzelverzeichnis liegen `*_orphaned_checkpoints.json` (Testartefakte)

**Fähigkeiten** (Statusmarker nach `D-107`: E entschieden · C im Code · T durch Test · M durch Messung):

| Fähigkeit | E | C | T | M | Fundstelle / Anmerkung |
| --- | --- | --- | --- | --- | --- |
| Sicherung/Wiederherstellung | ✔ | ◐ | ◐ | ✗ | Restore-Crash-Test fehlt |
| Schreiben nur über `sys` | ✔ | ✗ | ✗ | – | `hardlink_cloner.rs` |
| Lease statt Pin | ✔ | ✗ | ✗ | – | `W-90` |

**Bekannte Defekte und Abweichungen:**

- Eigener Durable-Pfad (`W-73`).
- Testartefakte im Crate-Wurzelverzeichnis.

## 4. Abhängigkeiten

| Richtung | Am HEAD | Ziel | Grund |
| --- | --- | --- | --- |
| intern | `ports`, `types` | `ports`, `sys`, `types` | Durable-Pfad |
| Nutzer | `engine` | `engine`, `cli` (über `contextra`) | `backup`/`restore` |

## 5. Zielarchitektur

```
contextra-checkpoint/src/
  backup.rs   backup(store: &StoreFiles, target: &Path) -> Result<BackupReport>  // nimmt Lease, kopiert, gibt Lease frei
  restore.rs  restore(source: &Path, data_dir: &Path) -> Result<()>            // in Temp-Verzeichnis, dann rename
  manifest.rs BackupManifest { store_format, commit_seq, files: Vec<(name, blake3)> }
```
Wiederherstellung: in `{data_dir}.restore.tmp`, prüfen (BLAKE3), `write_atomic`/`rename` über `sys`; nie Mischzustand.

## 6. Datenformate und Persistenz

`BackupManifest` (JSON, Versionsfeld) + Dateikopien. Sicherungen tragen `store_format`; eine Sicherung mit anderem Format wird mit `UnsupportedStoreVersion` abgelehnt (`D-92`).

## 7. Fehlerverhalten

| Fall | Verhalten | Beleg (Test) |
| --- | --- | --- |
| EIO/ENOSPC beim Kopieren | Abbruch, Ziel-Temp entfernt, Quelle unberührt | Schritt 2 |
| Kill während Restore | altes oder neues Verzeichnis, nie Mischung | Restore-Crash-Test |
| Lease abgelaufen (Prozessende) | Lease ist prozessgebunden; nach Neustart frei | Schritt 3 |

## 8. Invarianten und Garantiegrenzen

1. **I-CKP-1** Jede Datei der Sicherung stimmt mit ihrem BLAKE3 im Manifest überein.
2. **I-CKP-2** Restore verändert das Zielverzeichnis atomar.
3. **I-CKP-3** Keine Quarantäne-Datei in einer Sicherung.

**Garantiegrenze:** Externe Kopien einer Sicherung erfasst `erase` nicht (SPEC §5.5).

## 9. Öffentliche API

`backup`, `restore`, `BackupReport`. Ziel ≤ 20 `pub fn` (HEAD 101).

## 10. Umsetzungsschritte

Ein Schritt = ein PR. Der Test des Schritts wird zuerst geschrieben und ist rot aus dem genannten Grund; danach die einfachste korrekte Umsetzung. Größe: S ≤ 200, M ≤ 600, L ≤ 1 500 geänderte Zeilen. „Rückbau“ = Anteil gelöschter Zeilen.

| Nr. | WP | Schritt | Test zuerst (rot, weil …) | Fertig, wenn | Größe | Rückbau |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | `F1.5` | `hardlink_cloner.rs` und Testartefakte entfernen; Kopie über `contextra-sys` | Arch-Gate „kein `sync_all` außerhalb `sys`“ (rot durch diese Datei) | Ausnahmeliste leer | M | 50 % |
| 2 | `F1.5` | Restore in Temp-Verzeichnis mit atomarem Tausch | `restore_crash_never_mixes` mit `CrashVfs` (rot) | grün | M | 10 % |
| 3 | `F4.2` | Lease statt Lese-Pin (Gegenstück `store` Schritt 9) | `backup_longer_than_pin_age_succeeds` (rot: `SnapshotExpired`) | grün | S | 0 % |

## 11. Teststrategie

- Crash-Tests über `contextra-testkit::CrashVfs`.
- Roundtrip: Sicherung → Restore → gleiche Suchergebnisse.

## 12. Gates und Messungen

| Gate | Befehl / Messung | Schwelle | Status |
| --- | --- | --- | --- |
| Restore-Crash-Test | `CrashVfs` | nie Mischzustand | fehlt |
| Kein eigener `fsync` | `tests/arch` | 0 | rot |

## 13. Risiken und Rückfall

| Risiko | Wirkung | Rückfall |
| --- | --- | --- |
| Große Bestände: Kopie dauert lange | `erase` lange `Pending` | `doctor` zeigt Lease; Sicherung abbrechbar |

## 14. Offene Abhängigkeiten zu anderen Crates

| Partner | Abhängigkeit | Gegenstück |
| --- | --- | --- |
| `contextra-store` | nutzt Lease statt Pin (checkpoint Schritt 3) | `crates/contextra-store/PLAN.md` §14 |
| `contextra-sys` | Schreiben über `sys` (checkpoint Schritt 1) | `crates/contextra-sys/PLAN.md` §14 |

## 15. Änderungsprotokoll

| Datum | HEAD | Änderung | Entscheidung |
| --- | --- | --- | --- |
| 08.12.2026 | `ec076072c` | Erstfassung Rev. 13 | D-137 |
| 09.12.2026 | `plan/store-s9` | Gegenstück `store` Schritt 9 (`F4.2`, `W-90`): `FileLeaseRegistry`/`FileLeaseGuard` in `contextra-store::file_lease` bereit (`lease_blocks_erase_as_pending` grün) | W-90, D-137 |
