# Backlog: `contextra-adapt`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-adapt --locked --features pid,lyapunov,rie-greedy,shadow-mode`, danach `cargo clippy` nur für dieses Crate.
- **Änderungen wirken auf:** bisher nichts (reine Berechnungen, keine Verdrahtung).
- **Neue Kennungen:** `B-1150` bis `B-1199`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-1152` | P1 | Basis-Unit-Tests ergänzen und im Test-Runner `--all-features` übergeben, damit im Default-Feature-Lauf keine 0-Test-Warnung entsteht. | — | `D-208` | Verifiziert |
| `B-1150` | P4 | Restliche Module aus `restore/quarantine/07-adapt-pid-bandit` (`bandit` (ohne `SketchedProjection`, braucht BLAKE3/`SeededRng`/`TenantId`), `offpolicy`, `shadow_mode`, `rie_greedy`, `drift` (inkl. `DriftPolicyBridge`, Methode hinter Feature `bandit`) und `flow_thompson` sind portiert; offen: nur `SketchedProjection`) je Feature portieren: ohne `serde`/`HashMap`/`Instant`, Zufall nur über `Rng`. | — | `D-180`, `INV-ROB-8` | Soll |
| `B-1151` | P4 | Schattenmodus-Verdrahtung: PID und Lyapunov wirken erst nach Schattenlauf auf Produktivpfade. | `B-1150` | `INV-ROB-8` | Soll |

## Bewusst nicht portiert

- `homeostat.rs`: veralteter Wrapper um `PidController` (`#[deprecated]`), die Frist nutzt `Instant`; Fristen laufen künftig über `SearchBudget`/`Clock`.
- `decay_controller.rs` (`serde`): die Engine enthält `maintenance/decay.rs` (Feature `decay-controller`).
- `pid_latency_controller.rs`: von `pid.rs` abgedeckt.

## Wissen für Änderungen

- Alle Features sind standardmäßig aus; keine Abhängigkeiten, keine Uhr, kein I/O.
