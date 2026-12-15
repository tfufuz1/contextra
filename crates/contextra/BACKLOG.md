# Backlog: `contextra`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra`).
- **Änderungen wirken auf:** `cli`, `mcp`, `storebench`, später `contextra-ffi`.
- **Neue Kennungen:** `B-750` bis `B-799`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-41b` | P1 | `doctor` zeigt `OpenReport`: gekürzte WAL-Enden, Verlusthinweis, `cleanup_failed_total`. `healthy()` ist bei gemeldetem Verlust nicht wahr. | `B-41a`, `B-700` | `D-182`, `D-183` | Soll |
| `B-45f` | P3 | `search_within` und `recall_within` mit Frist, Tokio-Umsetzung des Timer-Ports, Rückkehr spätestens 2 ms nach der Frist. Bisherige Methoden bleiben. | `B-45e` | `D-186` | Soll |
| `B-46` | P3 | Beobachtungs-Warteschlange & Lebenszyklus: `Contextra::observations() -> ObservationHandle<'_>`, `try_observe` ohne I/O und ohne Warten, vier Stufen mit festen Kapazitäten (Anzahl und Bytes, 8 MiB Vorab-Reservierung am `BudgetLedger`), Tickets, `flush`, `observe_durable`, `LifecycleState` (`Running -> Draining -> Closed`), `prepare_shutdown(budget) -> Result<ShutdownReport>`, sauberer Ticket-Abschluss in `close()`. Kein Embedder-Aufruf im Leerungs-Task, `api_surface.rs` ≤ 20. Loom-Modell ohne verlorenes Ticket. | `B-47d` | `D-187`, `D-199` | Soll |
| `B-47e` | P3 | Zeitfenster, Löschen nach Quelle (vorher Warteschlange leeren) und Herkunft in Treffern an der Fassade. Treffer ohne `_ctx.` liefern `origin = None`. | `B-47b`, `B-47c`, `B-47d`, `B-46` | `D-188` | Soll |
| `B-49c` | P2 | Schlüsselquelle im Builder und Passphrasenwechsel an der Fassade. | `B-49b` | `D-191` | Soll |
| `B-50a` | P3 | `DeploymentProfile` (`Standard`, `Edge`, `Regulated`), harte Prüfmatrix in `build()`, `CompactionConfig::max_io_bytes_per_second` (32 MiB/s in `Edge`/`Regulated`). `Standard` ändert nichts. Ungültige Kombinationen scheitern in `build()`. | `B-50b`, `B-101` | `D-192` | Soll |
| `B-51` | P2 | `verify_erased` (`src/erase.rs`) meldet geprüfte Dateien mit mehr als einem Hardlink. Test: Hardlink auf ein Segment, `erase`, Klon wird gemeldet. | — | `D-193` | Soll |
| `B-752` | P1 | Vertrag `B-41` (Wurzel): `cleanup_failed_total` aus `OpenReport` (seit `B-41a` im Store gesetzt) in der Fassade und im Öffnungsbericht ausweisen. Kann nach `B-41b` aufbauen. | `B-41b` | `D-182` | Statisch geprüft |
| `B-750` | P2 | Öffentliche Antworttypen (`EraseReport`, `DoctorReport` und weitere) als `#[non_exhaustive]` kennzeichnen, damit 1.1 Felder ergänzen kann. | — | `D-195` | Soll |
| `B-751` | P2 | `resolve` (`src/erase.rs`) klont für jedes Löschen die Quellenliste der ganzen Collection, und zwar auf dem Tokio-Executor (`CollectionHandle::sources`). Zuerst den Schlüssel direkt bilden und das Manifest lesen, nur ohne Treffer die Liste durchsuchen. | `B-703` | `D-197` | Statisch geprüft |
| `B-37b` | P4 | Erzwungenes Verdichten an der Fassade. | `B-37a` | `D-95` | Soll |
| `B-39b` | P4 | `wal_repair` ergänzen (Skizze in `API.md` §5). | `B-39a` | `D-171` | Soll |

## Wissen für Änderungen

- Einzige öffentliche Oberfläche des Produkts. `tests/api_surface.rs` hält die Methodenliste fest (Grenze 20): jede neue `pub fn` dort bewusst eintragen und zusammenfassen, wenn die Grenze naht.
- `cli` und `mcp` hängen nur an diesem Crate, nie an `engine` oder `store`.
- Der WAL-Teil von `doctor` kann bei laufendem Schreiber den aktiven Rest kurz als `tail_issue` melden.
