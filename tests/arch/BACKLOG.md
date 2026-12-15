# Backlog: `contextra-arch-tests`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-arch-tests --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-arch-tests`).
- **Änderungen wirken auf:** allen Crates (Gate).
- **Neue Kennungen:** `B-950` bis `B-999`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-44e` | P4 | `clippy.toml`: Konstruktoren mit Zufallsseed verbieten und den Lint einmal rot zeigen. | `B-44b`, `B-44c`, `B-44d` | `D-185` | Soll |

## Wissen für Änderungen

- Ring- und Kantenregeln kommen aus `capabilities.toml`, nicht aus dem Testcode.
