# Backlog: `contextra-adapt`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-adapt --locked --features pid,lyapunov,rie-greedy,shadow-mode`, danach `cargo clippy` nur für dieses Crate.
- **Änderungen wirken auf:** bisher nichts (reine Berechnungen, keine Verdrahtung).
- **Neue Kennungen:** `B-1150` bis `B-1199`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-1150` | P4 | Restliche Module aus `restore/quarantine/07-adapt-pid-bandit` (`bandit` (ohne `SketchedProjection`, braucht BLAKE3/`SeededRng`/`TenantId`), `offpolicy`, `shadow_mode`, `rie_greedy`, `drift` (inkl. `DriftPolicyBridge`, Methode hinter Feature `bandit`) und `flow_thompson` sind portiert; offen: nur `SketchedProjection`) je Feature portieren: ohne `serde`/`HashMap`/`Instant`, Zufall nur über `Rng`. | — | `D-180`, `INV-ROB-8` | Soll |
| `B-1151` | P4 | Schattenmodus-Verdrahtung: PID und Lyapunov wirken erst nach Schattenlauf auf Produktivpfade. | `B-1150` | `INV-ROB-8` | Soll |

## Bewusst nicht portiert

- `homeostat.rs`: veralteter Wrapper um `PidController` (`#[deprecated]`), die Frist nutzt `Instant`; Fristen laufen künftig über `SearchBudget`/`Clock`.
- `decay_controller.rs` (`serde`): die Engine enthält `maintenance/decay.rs` (Feature `decay-controller`).
- `pid_latency_controller.rs`: von `pid.rs` abgedeckt.

### `B-1150`: Restliche Module aus der Quarantäne (offen: nur `SketchedProjection`)

- **Stand.** `bandit`, `offpolicy`, `shadow_mode`, `rie_greedy`, `drift` (inkl. `DriftPolicyBridge`) und `flow_thompson` sind portiert. Offen ist allein `SketchedProjection`; es braucht BLAKE3, `SeededRng` und `TenantId`.
- **Determinismus ist hier nicht verhandelbar.** Eine Projektion mit Zufallsanteil muss aus einem **festen** Seed stammen (`Rng`-Port, nie `rand::thread_rng`), sonst liefert dasselbe Modell auf zwei Rechnern verschiedene Ergebnisse. Der Seed gehört an den `TenantId` gebunden, damit Mandanten sich nicht gegenseitig beeinflussen.
- **Schattenpflicht (`INV-ROB-8`).** Nichts aus diesem Crate wirkt auf Produktivpfade, bevor ein Schattenlauf vorliegt (`B-1151`). Das gilt auch für `SketchedProjection`: portieren und messen ja, verdrahten nein.
- **Priorität.** P4 ist korrekt — `contextra-adapt` ist für 1.2 vorgesehen und steht hinter Abnahme und Kern.

## Wissen für Änderungen

- Alle Features sind standardmäßig aus; keine Abhängigkeiten, keine Uhr, kein I/O.
