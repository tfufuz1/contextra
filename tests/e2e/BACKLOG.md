# Backlog: `contextra-e2e`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-e2e --locked` (mit `--features acceptance`), danach `cargo clippy` nur für dieses Crate (`-p contextra-e2e`).
- **Änderungen wirken auf:** der Release-Freigabe.
- **Neue Kennungen:** `B-1000` bis `B-1049`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-1000` | P2 | Exit-Codes exakt prüfen: Heute unterscheiden die Tests nur 0 und ungleich 0, der Vertrag in `README.md` nennt acht Werte. | — | `D-110`, `R-11` | Statisch geprüft |
| `B-1001` | P2 | `e2e_2_degraded_then_backfill` gegen die Einteilung in vorübergehende und endgültige Fehler laufen lassen und um einen endgültigen Fehler ergänzen. | `B-36` | `D-178` | Ungeprüft |

## Wissen für Änderungen

- Läuft nur mit `--features acceptance` gegen `target/release/contextra`. Ohne das Feature läuft kein Test.
- Vorher bauen: `tools/cc/iso.sh cargo build --release --locked -p contextra-cli`.
