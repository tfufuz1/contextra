# Backlog: `contextra`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra`).
- **Änderungen wirken auf:** `cli`, `mcp`, `storebench`, später `contextra-ffi`.
- **Neue Kennungen:** `B-750` bis `B-799`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-45f` | P3 | `search_within` und `recall_within` mit Frist, Tokio-Umsetzung des Timer-Ports, Rückkehr spätestens 2 ms nach der Frist. Bisherige Methoden bleiben. | `B-45e` | `D-186` | Soll |
| `B-46` | P3 | Beobachtungs-Warteschlange & Lebenszyklus: `Contextra::observations() -> ObservationHandle<'_>`, `try_observe` ohne I/O und ohne Warten, vier Stufen mit festen Kapazitäten (Anzahl und Bytes, 8 MiB Vorab-Reservierung am `BudgetLedger`), Tickets, `flush`, `observe_durable`, `LifecycleState` (`Running -> Draining -> Closed`), `prepare_shutdown(budget) -> Result<ShutdownReport>`, sauberer Ticket-Abschluss in `close()`. Kein Embedder-Aufruf im Leerungs-Task, `api_surface.rs` ≤ 20. Loom-Modell ohne verlorenes Ticket. | `B-47d` | `D-187`, `D-199` | Soll |
| `B-47e` | P3 | Zeitfenster, Löschen nach Quelle (vorher Warteschlange leeren) und Herkunft in Treffern an der Fassade. Treffer ohne `_ctx.` liefern `origin = None`. | `B-47b`, `B-47c`, `B-47d`, `B-46` | `D-188` | Soll |
| `B-50a` | P3 | `DeploymentProfile` (`Standard`, `Edge`, `Regulated`), harte Prüfmatrix in `build()`, `CompactionConfig::max_io_bytes_per_second` (32 MiB/s in `Edge`/`Regulated`). `Standard` ändert nichts. Ungültige Kombinationen scheitern in `build()`. | `B-50b`, `B-101` | `D-192` | Soll |
| `B-750` | P2 | Öffentliche Fassaden-Methode `Contextra::quiesce(timeout: Duration)` (wartet auf laufende Hintergrund-Merges und `pending-delete`, meldet Reste). Bis dahin nutzen Messwerkzeuge `close()` + zweites Öffnen/Schließen als Ersatz. | — | `D-182` | Soll |
| `B-751` | P2 | Batch-Schreibpfad `CollectionHandle::upsert_batch(&[DocumentWrite])` (mehrere Dokumente je WAL-Commit/fsync) für schnellen Korpusaufbau in `storebench`. Aktuell nur Einzel-`upsert` (~142 Docs/s bei ~12 min/100k). | — | `D-184` | Soll |

## Wissen für Änderungen

- Einzige öffentliche Oberfläche des Produkts. `tests/api_surface.rs` hält die Methodenliste fest (Grenze 20): jede neue `pub fn` dort bewusst eintragen und zusammenfassen, wenn die Grenze naht.
- `cli` und `mcp` hängen nur an diesem Crate, nie an `engine` oder `store`.
- Der WAL-Teil von `doctor` kann bei laufendem Schreiber den aktiven Rest kurz als `tail_issue` melden.
