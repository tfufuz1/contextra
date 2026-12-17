# Backlog: `storebench`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p storebench --locked`, danach `cargo clippy` nur für dieses Crate (`-p storebench`).
- **Änderungen wirken auf:** niemandem.
- **Neue Kennungen:** `B-1100` bis `B-1149`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-1102` | P2 | Spalten „50k“ und „100k“ zeigen bei kleinerem `--count` denselben Korpus (`50_000.min(cfg.count)`). Nicht gemessene Stufen als „nicht gemessen“ ausgeben. | — | `D-207` | Statisch geprüft |
| `B-1103` | P2 | `fsync_count` ist die Zahl der Dokumente, keine Messung. Aus Zählern des Stores lesen oder das Feld entfernen. | — | `D-207` | Statisch geprüft |
| `B-1104` | P2 | Bericht mit `repeats < 5` als „nicht entscheidungsfähig“ kennzeichnen; die Wechselregel erst ab fünf Wiederholungen anwenden. `Wartungslast` zählt Testverzeichnisse im Store mit. | — | `D-207` | Statisch geprüft |

## Wissen für Änderungen

- Vergleichswerkzeug für Speicher-Backends. Nicht Teil des Produkts, Ergebnisse nur nach `target/reports/`.
