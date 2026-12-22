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
| `B-39c` | P4 | Unterkommando `wal repair`. | — | `D-171` | Soll |
| `B-32` | P4 | Unterkommando `reembed`. | `B-26` | `D-171` | Soll |
| `B-850` | P4 | README mit Kommandos, Exit-Codes (`0`, `2`–`10`) und Umgebungsvariablen anlegen. | — | `D-179` | Statisch geprüft |
| `B-853` | P2 | Feature `ingest-office` (Default an) an die Fassade weiterreichen (`contextra` mit `default-features = false`), damit Geräte-Builds per `--no-default-features` ohne Office-Parser auskommen. | `B-754` | SPEC §6.2 | Soll |
| `B-854` | P2 | Löschkette CLI (`src/commands.rs`, `src/output.rs`): Berichte ohne Hash; bei Rest nicht nur Exit 7, sondern auch keine Meldung `purged`; Hardlink und ausstehende Datei bei `--resume` ergeben 7. | `B-756` | `D-222` | Statisch geprüft |

## Spezifikationen

### `B-851`: Eindeutige CLI-Semantik & Exit-Codes (`SPEC §9.3`)

- **Zieldateien:** `src/lib.rs`, `src/commands.rs`.
- **Verbindliche Exit-Codes:** `0` Erfolg, `2` Input, `3` Config, `4` I/O, `5` Corruption, `6` Capacity, `7` Fund bei `verify-erased`, `8` Nachweis ungültig, `9` Deadline überschritten, `10` Policy-Verletzung (`LegalHold`/`Regulated`).
- **Nicht tun:** `delete` darf ab 1.0 kein stilles physisches Purge mehr auslösen (klare Trennung `delete` = Retire vs. `erase --stage purged`).

### `B-850`: README mit Kommandos, Exit-Codes und Umgebungsvariablen

- **Inhalt.** Alle Unterkommandos, die Exit-Codes `0` und `2`–`10` mit ihrer Bedeutung, und die gelesenen Umgebungsvariablen. Exit-Codes sind eine **Schnittstelle**: Skripte hängen daran, also gehören sie dokumentiert, bevor sich jemand darauf verlässt.
- **Zu beachten (`D-203`).** Die Doku beschreibt `delete` als logisches Ausblenden (`Retired`) und `erase --stage purged` als physische Bereinigung. Sie darf nicht den Eindruck erwecken, `delete` entferne Daten vom Medium (`D-101`, Gate `K7`). Vor 1.0 wird der 0.x-Befehl `delete` zu `erase` vereinheitlicht — die README benennt den heutigen Stand und den geplanten Schnitt.
- **Abgrenzung.** Kein zweiter Pflegeort für die Schnittstellenliste (`B-53`): Die README beschreibt den **Gebrauch**, die Signaturen bleiben bei `--help` und Rustdoc.

### `B-39c`: `wal repair`

- Gilt für das `MFW5`-WAL in `Single-Truth-8R` (`D-211`) und entfällt nur dann ersatzlos, wenn der bedingte Fallback `O2` (`Format 9S` ohne `WalTailPolicy`) greift. Priorität P4 bleibt unverändert.

## Wissen für Änderungen

- Keine Fachlogik: Das Crate übersetzt Argumente in Aufrufe der Fassade `contextra`.
- Exit-Codes sind Vertrag (`D-110`, `tests/e2e/README.md`).

### Löschbefehle (Befunde L-01 bis L-14, Stand 2026-12-22)

- **L-02:** `erase --resume` setzt angenommene Löschungen fort; `doctor` nennt den Rückstand und endet mit Exit 7, solange etwas offen ist.
- **L-04:** `verify-erased <QUELLE> [--collection]`: Exit 0 nur mit Beleg, 3 unbekannt, 7 vorhanden oder offen. `verify-erased --bytes <FOLGE>` sucht nur Bytes. Exit 3 heißt sonst Konfigurationsfehler (`D-110`), das gehört in die README aus `B-850`.
- **L-06:** Im Bericht ist `stage` `null`, sobald eine Quelle scheitert.
- **L-07, L-10:** `erase --reason`, `--cascade`, `--keep-derived`; Ausnahmen aus dem Siegel stehen im Bericht.
- **Prozessabbruch:** `tests/erase_batch.rs::kill_waehrend_des_loeschens_wird_fortgesetzt` beendet das Binary ohne Testfeatures mit SIGKILL und prüft nach `erase --resume`, dass keine Quelle halb gelöscht ist.
- Übrige L-Punkte: `contextra-engine` und `contextra-store`.
