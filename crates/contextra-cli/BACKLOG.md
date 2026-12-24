# Backlog: `contextra-cli`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-cli --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-cli`).
- **Änderungen wirken auf:** Endnutzer, `e2e`.
- **Neue Kennungen:** `B-850` bis `B-899`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-851` | P2 | CLI-Löschbefehl und Nachweis vereinheitlichen (`SPEC §9.3`): `delete` = logisches Retire, `erase <quelle> --stage purged` = physisches Löschen, `verify-proof <datei> --pubkey <datei>` (1.0), `export`/`import` (HPKE, 1.0), Exit-Codes `9` (Deadline) und `10` (Policy/`LegalHold`) ergänzen. | `B-301`, `B-302` | `D-203` | Soll |
| `B-852` | P2 | `contextra doctor` um Linux-Hardware-Prüfungen (`/proc/mounts` `barrier=1`/`data=ordered`, `/sys/block/<dev>/queue/fua`, NVMe-VWC, `fsync`-Latenzprobe `< 20 µs`, RTC-/NTS-Prüfung in `Regulated`) erweitern. | `B-203` | `D-201`, `D-203` | Soll |
| `B-858` | P2 | Wird `contextra erase` abgebrochen, schließt `erase --resume` die Löschung ab, ohne Plattenscan: Die Suchmarken lagen nur im Speicher des toten Prozesses. `verify-erased <QUELLE>` bleibt dauerhaft `unscanned` (Exit 7), nur `--bytes` kann von Hand prüfen. Lösung braucht die Engine (`resume_erasures` sammelt Marken aus noch vorhandenen Datensätzen und gibt sie der Fassade zum Scan). | `engine` | `tests/erase_batch.rs::kill_waehrend_des_loeschens_wird_fortgesetzt`, `B-762` | Verifiziert |
| `B-856` | P2 | `doctor` kann Zahl und Alter zurückgezogener Daten nicht nennen: `DoctorReport` (`contextra/src/lib.rs`) führt nur den Löschrückstand, `CollectionHandle::retired_ratio` nur einen Anteil ohne Alter. Fassade braucht z. B. `DoctorReport::retired_records` und `oldest_retired_at_ms`; erst dann Ausgabe ergänzen. | Fassade, `engine` | Audit F2 | Statisch geprüft |
| `B-857` | P3 | Schlüssel auf unverschlüsseltem Bestand meldet der Store als `UnsupportedStoreVersion` „verschlüsselter Store ohne keys.hdr“ (`contextra-store/src/lsm/recovery.rs:preflight`), was in die Irre führt. CLI/MCP ergänzen nur einen Hinweis (`contextra-mcp/src/key_source.rs:explain_open_error`). | `store` | Audit F4 | Statisch geprüft |
| `B-39c` | P4 | Unterkommando `wal repair`. | — | `D-171` | Soll |
| `B-32` | P4 | Unterkommando `reembed`. | `B-26` | `D-171` | Soll |

## Spezifikationen

### `B-851`: Eindeutige CLI-Semantik & Exit-Codes (`SPEC §9.3`)

- **Zieldateien:** `src/lib.rs`, `src/commands.rs`.
- **Verbindliche Exit-Codes:** `0` Erfolg, `2` Input, `3` Config, `4` I/O, `5` Corruption, `6` Capacity, `7` Fund bei `verify-erased`, `8` Nachweis ungültig, `9` Deadline überschritten, `10` Policy-Verletzung (`LegalHold`/`Regulated`).
- **Nicht tun:** `delete` darf ab 1.0 kein stilles physisches Purge mehr auslösen (klare Trennung `delete` = Retire vs. `erase --stage purged`).

### `B-39c`: `wal repair`

- Gilt für das `MFW5`-WAL in `Single-Truth-8R` (`D-211`) und entfällt nur dann ersatzlos, wenn der bedingte Fallback `O2` (`Format 9S` ohne `WalTailPolicy`) greift. Priorität P4 bleibt unverändert.

## Wissen für Änderungen

- Keine Fachlogik: Das Crate übersetzt Argumente in Aufrufe der Fassade `contextra`.
- Exit-Codes sind Vertrag (`D-110`, `tests/e2e/README.md`); Befehle, Codes und Variablen stehen in `README.md` und ändern sich mit dem Code.
- Feature `ingest-office` (Default an): `contextra` und `contextra-mcp` werden mit `default-features = false` eingebunden, sonst bliebe die Abwahl wirkungslos.
- Löschberichte (`--report`) nennen Quellen nur nach Position, ohne Klartext und Hash (`D-222` Nr. 8).

### Löschbefehle (Befunde L-01 bis L-14, Stand 2026-12-22)

- **L-02:** `erase --resume` setzt angenommene Löschungen fort; `doctor` nennt den Rückstand und endet mit Exit 7, solange etwas offen ist.
- **L-04:** `verify-erased <QUELLE> [--collection]`: Exit 0 nur mit Beleg, 3 unbekannt, 7 vorhanden oder offen. `verify-erased --bytes <FOLGE>` sucht nur Bytes. Exit 3 heißt sonst Konfigurationsfehler (`D-110`), das gehört in die README aus `B-850`.
- **L-06:** Im Bericht ist `stage` `null`, sobald eine Quelle scheitert.
- **L-07, L-10:** `erase --reason`, `--cascade`, `--keep-derived`; Ausnahmen aus dem Siegel stehen im Bericht.
- **Prozessabbruch:** `tests/erase_batch.rs::kill_waehrend_des_loeschens_wird_fortgesetzt` beendet das Binary ohne Testfeatures mit SIGKILL und prüft nach `erase --resume`, dass keine Quelle halb gelöscht ist. **Stand 2026-12-24 (`65995cb71`):** `erase_batch` 6/7 grün (inkl. `rest_meldet_nie_purged_und_bericht_ohne_quelle`, jetzt mit Rest unter `keys/.subjects.kdb.0.0.tmp` wegen `B-583`); `kill_waehrend_des_loeschens_wird_fortgesetzt` in Runde 5 rot wegen `B-585` (`Katalogzeilen weichen von ACT8 ab`, siehe Store-Backlog).
- Übrige L-Punkte: `contextra-engine` und `contextra-store`.
