# Backlog: `contextra-graph`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-graph --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-graph`).
- **Änderungen wirken auf:** niemandem (zurückgestellt, nicht im Produkt).
- **Neue Kennungen:** `B-450` bis `B-499`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-44d` | P4 | Maps mit Zufallsseed auf `DetMap` umstellen (Liste in `D-185`). `csr/graph_read/pagerank.rs` gibt die Map an Aufrufer zurück: vorher auf Reihenfolgeabhängigkeit prüfen. | `B-44a` | `D-185` | Soll |
| `B-53g` | P4 | `API.md` ist veraltet: neu schreiben oder entfernen. README nennt die entfernten Features `docid-128` und `graph-connectivity-health`. | — | `D-119` | Statisch geprüft |

## Wissen für Änderungen

- Kein Ausbau vor 1.0 (`D-180`). Aufnahme in das Produkt nur mit gemessenem Gewinn bei nDCG@10 ≥ +0,02.
- Das README ist Teil des Rustdoc (`include_str!`), seine Beispiele werden als Doctests ausgeführt.
