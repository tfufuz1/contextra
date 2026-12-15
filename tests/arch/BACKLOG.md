# Backlog: `contextra-arch-tests`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-arch-tests --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-arch-tests`).
- **Änderungen wirken auf:** allen Crates (Gate).
- **Neue Kennungen:** `B-950` bis `B-999`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-16` | P1 | `v0_red_d94_kein_u64_max_in_seq_pfad` (`tests/arch.rs`) ist ignoriert, seine Begründung nennt Dateien, die es nicht mehr gibt. Laufen lassen, dann `ignore` entfernen oder die echten Fundstellen nennen. | — | `R-11` | Statisch geprüft |
| `B-44e` | P4 | `clippy.toml`: Konstruktoren mit Zufallsseed verbieten und den Lint einmal rot zeigen. | `B-44b`, `B-44c`, `B-44d` | `D-185` | Soll |

## Wissen für Änderungen

- Ring- und Kantenregeln kommen aus `capabilities.toml`, nicht aus dem Testcode.
