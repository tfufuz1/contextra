# Backlog: `contextra`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra`).
- **Änderungen wirken auf:** `cli`, `mcp`, `storebench`, später `contextra-ffi`.
- **Neue Kennungen:** `B-750` bis `B-799`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-752` | P0 | `tests/ps_speicher.rs` auf deterministisches `CountingAlloc` (`B-904`) / `dhat` umstellen, `#[cfg(not(sanitize = "address"))]` ergänzen und Ursache des Release-Parallel-Spikes (`+45,25 MiB` in `stress__contextra__par_1` vom 17.12.) prüfen/beheben (ASan-Guard in `redb_operation_sequence.rs` und `ASAN_OPTIONS` erledigt in `404ab9346`). | `B-904` | `D-208` | Verifiziert |
| `B-750` | P2 | Öffentliche Fassaden-Methode `Contextra::quiesce(timeout: Duration)` (wartet auf laufende Hintergrundarbeit, meldet Reste). Bis dahin nutzen Messwerkzeuge `close()` + zweites Öffnen/Schließen als Ersatz. | — | `D-207` | Soll |
| `B-751` | P1 | Batch-Schreibpfad `CollectionHandle::upsert_batch(&self, writes: Vec<DocumentWrite>) -> Result<Vec<WriteOutcome>>` (`MAX_BATCH_DOCS = 64`, ein Commit & `fdatasync` je Batch) zur Reduktion der Geräte-WA auf `4Kn`-Medien und für schnellen Korpusaufbau in `storebench`. | — | `D-184`, `D-208` | Soll |
| `B-45f` | P3 | `search_within` und `recall_within` mit Frist, Tokio-Umsetzung des `DeadlineTimer`-Ports, Rückkehr spätestens 2 ms nach der Frist. Bisherige Methoden bleiben. | `B-45e` | `D-186` | Soll |
| `B-46` | P3 | Beobachtungs-Warteschlange & Lebenszyklus: `Contextra::observations() -> ObservationHandle<'_>`, wait-freier `try_observe` über vorallokierte `rtrb`-SPSC-Stripes ohne I/O, ohne Lock und ohne Allokationen (`p99,9 ≤ 50 µs` R1/R2 bzw. `≤ 100 µs` R0), vier Stufen mit festen Kapazitäten (`P0 = 50 %` / `4 MiB` mit Coalescing + `ObserveRejectReason::P0Overflow`, `P1 = 1,5 MiB`, `P2 = 1,5 MiB`, `P3 = 1 MiB`, 8 MiB Vorab-Reservierung am `BudgetLedger`), Tickets, `flush`, `observe_durable`, `LifecycleState` (`Running -> Draining -> Closed`), `prepare_shutdown(budget) -> Result<ShutdownReport>` (Hintergrundstopp zuerst, dann `fdatasync`), sauberer Ticket-Abschluss in `close()`. Kein Embedder-Aufruf im Leerungs-Task, `api_surface.rs` ≤ 20. Loom-Modell ohne verlorenes Ticket. | `B-47d` | `D-187`, `D-199`, `D-201`, `D-204`, `D-208` | Soll |
| `B-47e` | P3 | Zeitfenster, `erase_source` (vorher Warteschlange leeren), `RetentionClass`/`LegalHold` (`Hold-DEK`) und Herkunft in Treffern an der Fassade (`relations()`, `maintenance()`, `compliance()` als Sub-Handles nach `I-FAS-2`). Treffer ohne `_ctx.` liefern `origin = None`. | `B-47d`, `B-46`, `B-300` | `D-188`, `D-200`, `D-203` | Soll |
| `B-50a` | P2 | `DeploymentProfile` (`Micro`, `Edge`, `Standard`, `Regulated`), harte Prüfmatrix in `build()` (`INV-CFG-1`), Profilbindung an den aktiven Store-Kern, I/O-Grenze (`8 / 32 MiB/s`), `allow_cow_fs` nur in `Standard` (Gate A-4 / Release 1.0). | `B-50b`, `B-100`, `B-539` | `D-192`, `D-201`, `D-207`, `D-208` | Soll |

## Spezifikationen

### `B-46` & `B-47e`: `I-FAS-2`-Sub-Handles & P0-Coalescing

- **Zieldateien:** `src/lib.rs`, `src/observations.rs` (neu), `src/builder.rs`, `tests/api_surface.rs`.
- **Umsetzung:**
  1. `Contextra` bleibt unter dem Limit von 20 öffentlichen Methoden (`I-FAS-2`); neue Domänen-APIs werden über geborgte Sub-Handles (`observations()`, `relations()`, `maintenance()`, `compliance()`) gebündelt.
  2. In `ObservationHandle::try_observe` koalesziert die P0-Hälfte (`P0_QUEUE_RATIO = 0.5`) identische Ereignisse je `(source_id, event_code)` (`repeat_count += 1`, `last_seen_ns`) und liefert bei Sättigung distinkter P0-Ereignisse sofort `Rejected(ObserveRejectReason::P0Overflow)` ohne Blockieren (`INV-ROB-2`, `INV-ROB-9`).

## Wissen für Änderungen

- Einzige öffentliche Oberfläche des Produkts. `tests/api_surface.rs` hält die Methodenliste fest (Grenze 20): jede neue `pub fn` dort bewusst eintragen und Sub-Handles nutzen.
- `cli` und `mcp` hängen nur an diesem Crate, nie an `engine` oder `store`.
