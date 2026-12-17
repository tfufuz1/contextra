# Backlog: `contextra-adapt`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-adapt --locked --features pid,lyapunov`, danach `cargo clippy` nur für dieses Crate.
- **Änderungen wirken auf:** bisher nichts (reine Berechnungen, keine Verdrahtung).
- **Neue Kennungen:** `B-500` bis `B-519`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-500` | P4 | Restliche Module aus `restore/quarantine/07-adapt-pid-bandit` (`bandit`, `flow_thompson`, `homeostat`, `drift`, `offpolicy`, `shadow_mode`) je Feature portieren: ohne `serde`/`HashMap`/`Instant`, Zufall nur über `Rng`. | — | `D-180`, `INV-ROB-8` | Soll |
| `B-501` | P4 | Schattenmodus-Verdrahtung: PID und Lyapunov wirken erst nach Schattenlauf auf Produktivpfade. | `B-500` | `INV-ROB-8` | Soll |

## Wissen für Änderungen

- Alle Features sind standardmäßig aus; keine Abhängigkeiten, keine Uhr, kein I/O.
