# Backlog: `contextra-checkpoint`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-checkpoint --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-checkpoint`).
- **Änderungen wirken auf:** niemandem (ruht).
- **Neue Kennungen:** `B-550` bis `B-599`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-35` | P3 | Ruht bis nach 1.0. Freigabe erst mit einer Löschliste je Sicherung: Eine Wiederherstellung wendet spätere Löschungen an, bevor gelesen werden kann. Hardlink-Klone sind im Profil `Regulated` unzulässig. | — | `D-193` | Soll |

## Wissen für Änderungen

- Keine Arbeit ohne ausdrücklichen Auftrag. 1.0 liefert keine Checkpoint-Funktion (`D-193`).
- Der vorhandene Klon erzeugt keinen öffnungsfähigen Store.
