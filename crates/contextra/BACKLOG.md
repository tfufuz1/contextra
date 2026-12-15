# Backlog: `contextra`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra`).
- **Änderungen wirken auf:** `cli`, `mcp`, `storebench`, später `contextra-ffi`.
- **Neue Kennungen:** `B-750` bis `B-799`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-41b` | P1 | `doctor` zeigt `OpenReport`: gekürzte WAL-Enden, Verlusthinweis, `cleanup_failed_total`. `healthy()` ist bei gemeldetem Verlust nicht wahr. | `B-41a`, `B-700` | `D-182`, `D-183` | Soll |
| `B-45f` | P2 | `search_within` und `recall_within` mit Frist, Tokio-Umsetzung des Timer-Ports, Rückkehr spätestens 2 ms nach der Frist. Bisherige Methoden bleiben. | `B-45e` | `D-186` | Soll |
| `B-46` | P2 | Beobachtungs-Warteschlange: `try_observe` ohne I/O und ohne Warten, vier Stufen mit festen Kapazitäten (Anzahl und Bytes), Tickets, `flush_observations`, `observe_durable`, `prepare_shutdown`. Loom-Modell ohne verlorenes Ticket. | `B-47d` | `D-187` | Soll |
| `B-47e` | P2 | Löschen nach Quelle und Herkunft in Treffern an der Fassade. Treffer ohne `_ctx.` liefern `origin = None`. | `B-47b`, `B-47c`, `B-47d` | `D-188` | Soll |
| `B-49c` | P2 | Schlüsselquelle im Builder und Passphrasenwechsel an der Fassade. | `B-49b` | `D-191` | Soll |
| `B-50a` | P2 | `DeploymentProfile` (`Standard`, `Edge`, `Regulated`). `Standard` ändert nichts. Ungültige Kombinationen scheitern in `build()`. | `B-50b` | `D-192` | Soll |
| `B-51` | P2 | `verify_erased` (`src/erase.rs`) meldet geprüfte Dateien mit mehr als einem Hardlink. Test: Hardlink auf ein Segment, `erase`, Klon wird gemeldet. | — | `D-193` | Soll |
| `B-37b` | P3 | Erzwungenes Verdichten an der Fassade. | `B-37a` | `D-95` | Soll |
| `B-39b` | P3 | `wal_repair` ergänzen (Skizze in `API.md` §5). | `B-39a` | `D-171` | Soll |

## Wissen für Änderungen

- Einzige öffentliche Oberfläche des Produkts. `tests/api_surface.rs` hält die Methodenliste fest (Grenze 20): jede neue `pub fn` dort bewusst eintragen und zusammenfassen, wenn die Grenze naht.
- `cli` und `mcp` hängen nur an diesem Crate, nie an `engine` oder `store`.
- Der WAL-Teil von `doctor` kann bei laufendem Schreiber den aktiven Rest kurz als `tail_issue` melden.
