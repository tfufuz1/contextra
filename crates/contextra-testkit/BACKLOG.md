# Backlog: `contextra-testkit`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-testkit --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-testkit`).
- **Änderungen wirken auf:** Tests von `store`, `engine` und anderen (nur `dev-dependencies`).
- **Neue Kennungen:** `B-900` bis `B-949`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-53k` | P3 | `API.md` ist veraltet: aus dem Code neu schreiben oder entfernen und auf Rustdoc verweisen. | — | `D-119` | Statisch geprüft |

## Wissen für Änderungen

- Darf nie in den Release-Abhängigkeitsbaum gelangen.
- Referenzmodelle bleiben einfach und unabhängig vom Produktionscode, sonst prüfen sie sich selbst.
