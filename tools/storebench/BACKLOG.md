# Backlog: `storebench`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p storebench --locked`, danach `cargo clippy` nur für dieses Crate (`-p storebench`).
- **Änderungen wirken auf:** niemandem.
- **Neue Kennungen:** `B-1100` bis `B-1149`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-1100` | P1 | **„Suche unter Schreiblast“ misst das Werkzeug:** `worker_search_under_load` legt das Backend hinter einen gemeinsamen `std::sync::Mutex`, Schreiber und Sucher laufen also nie gleichzeitig. Backend wie in `worker_search` teilen (`insert_doc` auf `&self`), Schreibfehler melden statt `let _ = join()`, erreichte statt gewünschter Schreibrate ausgeben, verschiedene Anfragevektoren. Liegt die Bedienzeit über dem Anfrageabstand, „überlastet“ statt Perzentilen melden. | — | `D-207` | Statisch geprüft |
| `B-1101` | P1 | **Löschscan übersieht Terme:** `scan_directory_for_bytes` sucht die Marke nur in Großschreibung, der Analyzer speichert klein. Beide Schreibweisen und die tokenisierte Form suchen, dazu je Lauf eine Positivkontrolle mit einem nicht gelöschten Dokument. Einmal rot zeigen (`R-12`). | — | `D-207` | Verifiziert |
| `B-1102` | P2 | Spalten „50k“ und „100k“ zeigen bei kleinerem `--count` denselben Korpus (`50_000.min(cfg.count)`). Nicht gemessene Stufen als „nicht gemessen“ ausgeben. | — | `D-207` | Statisch geprüft |
| `B-1103` | P2 | `fsync_count` ist die Zahl der Dokumente, keine Messung. Aus Zählern des Stores lesen oder das Feld entfernen. | — | `D-207` | Statisch geprüft |
| `B-1104` | P2 | Bericht mit `repeats < 5` als „nicht entscheidungsfähig“ kennzeichnen; die Wechselregel erst ab fünf Wiederholungen anwenden. `Wartungslast` zählt Testverzeichnisse im Store mit. | — | `D-207` | Statisch geprüft |

## Wissen für Änderungen

- Vergleichswerkzeug für Speicher-Backends. Nicht Teil des Produkts, Ergebnisse nur nach `target/reports/`.
