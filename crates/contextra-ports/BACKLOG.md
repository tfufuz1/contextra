# Backlog: `contextra-ports`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-ports --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-ports`).
- **Änderungen wirken auf:** `store`, `engine`, `vector`, `text`, `crypto`, `infer-http`, `mcp`, Fassade.
- **Neue Kennungen:** `B-150` bis `B-199`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-53b` | P4 | `API.md` ist veraltet: neu schreiben oder entfernen. README nennt das entfernte Feature `contract-tests`. | — | `D-119` | Statisch geprüft |

## Wissen für Änderungen

- Das Crate bleibt frei von `tokio`. Die Tokio-Umsetzung eines Ports gehört in die Fassade.
- `SystemClock::monotonic_nanos` zählt ab Prozessstart, nicht ab Boot.

> Stand (Vektor- und Typen-Agent): `B-102` in `contextra-types` (Varianten `EmbeddingUnavailable`, `EmbeddingFailed`) ist eingetragen und umgesetzt, `B-23` ist damit frei. `B-11b` wartet weiterhin auf `B-11a` (in `contextra-vector` offen: Fuzz-Ziele kompilieren nicht) und `B-11c`.
