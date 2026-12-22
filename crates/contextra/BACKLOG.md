# Backlog: `contextra`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra`).
- **Änderungen wirken auf:** `cli`, `mcp`, `storebench`, später `contextra-ffi`.
- **Neue Kennungen:** `B-750` bis `B-799`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-750` | P2 | Öffentliche Fassaden-Methode `Contextra::quiesce(timeout: Duration)` (wartet auf laufende Hintergrundarbeit, meldet Reste). Bis dahin nutzen Messwerkzeuge `close()` + zweites Öffnen/Schließen als Ersatz. | — | `D-207` | Soll |
| `B-45f` | P3 | `search_within` und `recall_within` mit Frist, Tokio-Umsetzung des `DeadlineTimer`-Ports, Rückkehr spätestens 2 ms nach der Frist. Bisherige Methoden bleiben. | `B-45e` | `D-186` | Soll |
| `B-46` | P3 | Beobachtungs-Warteschlange & Lebenszyklus: `Contextra::observations() -> ObservationHandle<'_>`, wait-freier `try_observe` über vorallokierte `rtrb`-SPSC-Stripes (zwingend gegen `RUSTSEC-2026-0274` gepatchte `rtrb`-Version + `const { assert!(!core::mem::needs_drop::<P0QueueItem>()) }`) ohne I/O, ohne Lock und ohne Allokationen (`p99,9 ≤ 50 µs` R1/R2 bzw. `≤ 100 µs` R0), vier Stufen mit festen Kapazitäten (`P0 = 50 %` / `4 MiB` mit Coalescing + `ObserveRejectReason::P0Overflow`, `P1 = 1,5 MiB`, `P2 = 1,5 MiB`, `P3 = 1 MiB`, 8 MiB Vorab-Reservierung am `BudgetLedger`), Tickets, `flush`, `observe_durable`, `LifecycleState` (`Running -> Draining -> Closed`), `prepare_shutdown(budget) -> Result<ShutdownReport>` (Hintergrundstopp zuerst, dann `fdatasync`), sauberer Ticket-Abschluss in `close()`. Kein Embedder-Aufruf im Leerungs-Task, `api_surface.rs` ≤ 20. Loom-Modell ohne verlorenes Ticket. | `B-47d` | `D-187`, `D-199`, `D-201`, `D-204`, `D-208`, `D-211` | Soll |
| `B-47e` | P3 | Zeitfenster, `erase_source` (vorher Warteschlange leeren), `RetentionClass`/`LegalHold` (`Hold-DEK`) und Herkunft in Treffern an der Fassade (`relations()`, `maintenance()`, `compliance()` als Sub-Handles nach `I-FAS-2`). Treffer ohne `_ctx.` liefern `origin = None`. | `B-47d`, `B-46`, `B-300` | `D-188`, `D-200`, `D-203` | Soll |
| `B-50a` | P2 | `DeploymentProfile` (`Micro`, `Edge`, `Standard`, `Regulated`), harte Prüfmatrix in `build()` (`INV-CFG-1`), Profilbindung an `Single-Truth-8R` (`ERASE_RESERVE_MIN = 20/72/264 MiB` durchreichen, kein stiller Fallback auf `DEFAULT_ERASE_RESERVE_BYTES` in `lsm/recovery.rs`), I/O-Grenze (`8 / 32 MiB/s`), `allow_cow_fs` nur in `Standard` (Gate A-4 / Release 1.0). | `B-50b`, `B-100`, `B-534` | `D-192`, `D-201`, `D-207`, `D-208`, `D-211` | Soll |
| `B-751` | P2 | `ingest.rs`: `CHUNKER_VERSION` auf 3 erhöhen. `sections()` hält Codeblöcke und Tabellen zusammen und gibt E-Mails eigene Abschnitte mit Kopfzeilen; ohne Erhöhung behalten eingelesene Quellen die alte Zerlegung. Roter Test: Quelle mit Hash-Präfix `2:` wird neu eingelesen. | `B-603` | SPEC §6.2 | Statisch geprüft |
| `B-752` | P2 | `ingest.rs:extract`: `MAX_SECTIONS_PER_DOCUMENT = 4096` weist gültige Dokumente unter `MAX_INGEST_DOC_BYTES` (10 MiB) ab, ein Abschnitt hat rund 1.000 Zeichen (10 MiB ergeben gut 10.000). Grenze anheben oder auf mehrere Commits verteilen. Roter Test: 9-MiB-Textdatei wird aufgenommen statt in `skipped` gemeldet. | — | `D-201` | Statisch geprüft |
| `B-753` | P2 | `ingest.rs:extract` nimmt nur TXT, Markdown, PDF, DOCX an. RTF, LaTeX, RST, AsciiDoc, EML, MBOX freischalten (`contextra-ingest` belegt sie in `tests/formate_produktpfad.rs`). Roter Test: je eine Datei über `ingest_path` ist danach auffindbar. | `B-603` | SPEC §6.2 | Statisch geprüft |
| `B-754` | P2 | Feature `ingest-office` (Default an) einführen und weiterreichen: `Cargo.toml` mit `contextra-ingest = { default-features = false }` und `ingest-office = ["contextra-ingest/ingest-office"]` statt `features = ["fmt-pdf", "fmt-docx"]`. Nachweis: `cargo tree -p contextra --no-default-features` ohne `lopdf`, `zip`, `mail-parser`. | `B-601` | SPEC §6.2 | Soll |

## Spezifikationen

### `B-46` & `B-47e`: `I-FAS-2`-Sub-Handles & P0-Coalescing

- **Zieldateien:** `src/lib.rs`, `src/observations.rs` (neu), `src/builder.rs`, `tests/api_surface.rs`.
- **Umsetzung:**
  1. `Contextra` bleibt unter dem Limit von 20 öffentlichen Methoden (`I-FAS-2`); neue Domänen-APIs werden über geborgte Sub-Handles (`observations()`, `relations()`, `maintenance()`, `compliance()`) gebündelt.
  2. In `ObservationHandle::try_observe` koalesziert die P0-Hälfte (`P0_QUEUE_RATIO = 0.5`) identische Ereignisse je `(source_id, event_code)` (`repeat_count += 1`, `last_seen_ns`) und liefert bei Sättigung distinkter P0-Ereignisse sofort `Rejected(ObserveRejectReason::P0Overflow)` ohne Blockieren (`INV-ROB-2`, `INV-ROB-9`).

### `B-750`: `Contextra::quiesce(timeout)`

- **Zweck.** Messwerkzeuge und Tests brauchen einen Punkt, an dem **keine** Hintergrundarbeit mehr läuft. Der heutige Ersatz (`close()` + zweites Öffnen/Schließen) misst dabei zwangsläufig das Öffnen mit und verfälscht jede Kaltstartzahl.
- **Vertrag.** `quiesce(timeout: Duration) -> Result<QuiesceReport>` wartet auf laufende Hintergrundarbeit und **meldet die Reste**, statt sie zu verschweigen. Ein Zeitüberschreiten ist kein Fehler, sondern ein Bericht mit den noch offenen Posten — ein `Ok(())` nach Ablauf der Frist wäre ein Stub, der Erfolg vortäuscht.
- **Abgrenzung.** `quiesce` beendet den Store **nicht** und nimmt keine Annahme zurück; danach ist weiterarbeiten möglich. Das unterscheidet es von `prepare_shutdown(budget) -> ShutdownReport` (`B-46`), das die Annahme schließt. Beide Methoden existieren nebeneinander und dürfen nicht zusammengelegt werden.
- **Fallstricke.** Keine unbegrenzte Warteschleife und kein `block_in_place`. Die Frist wird über `Clock` geprüft, nicht über `Instant`, damit Tests sie steuern können.

## Wissen für Änderungen

- Einzige öffentliche Oberfläche des Produkts. `tests/api_surface.rs` hält die Methodenliste fest (Grenze 20): jede neue `pub fn` dort bewusst eintragen und Sub-Handles nutzen.
- `cli` und `mcp` hängen nur an diesem Crate, nie an `engine` oder `store`.

### Löschen und Nachweis (Befunde L-01 bis L-14, Stand 2026-12-22)

- **L-02:** `Contextra::resume_erasures()`, `DoctorReport::erasures` (offene Aufträge, Alter, wartende Dokumente, gehaltene Dateien).
- **L-04:** `Contextra::verify_erased(Option<&CollectionName>, quelle)` belegt aus Löschbeleg und Bestand; ohne Beleg `ErasureEvidence::Unknown`. Die freie Funktion `verify_erased` ist durch `scan_bytes` ersetzt, das nur Bytes sucht und keine Stufe nennt.
- **L-06:** `EraseReport::stage` ist `Option<EraseStage>`: Minimum der Ergebnisse, `None`, sobald eine Quelle scheitert. Eine doppelt genannte Quelle senkt die Stufe nicht.
- **L-07, L-10:** `delete_source` und `erase_batch` nehmen `impl Into<SourceEraseOptions>` (`soft`, `reason`, `policy`, `derived`; `bool` geht weiter). Ableitungen ohne Entscheidung ergeben `InvalidInput`.
- **L-11:** `NotCheckable::{NotConfirmed, SharedText}` und `shared_marks` trennen „nicht prüfbar“ vom Löschfehler.
- **L-01, L-03, L-05, L-08, L-09, L-12, L-13:** gelöst oder offen in `contextra-engine` und `contextra-store`. **L-14:** nur Doku.
- `src/ingest.rs`: `MAX_SECTIONS_PER_DOCUMENT = 4096` ersetzt das entfernte Feld `IngestLimits::max_chunks_per_document` mit dessen altem Standardwert.
- Tests: `tests/{ps_loeschen,erase_batch,api_surface}.rs`.
