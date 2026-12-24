# Backlog: `contextra`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra`).
- **Änderungen wirken auf:** `cli`, `mcp`, `storebench`, später `contextra-ffi`.
- **Neue Kennungen:** `B-750` bis `B-799`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-45f` | P3 | `search_within` und `recall_within` mit Frist, Tokio-Umsetzung des `DeadlineTimer`-Ports, Rückkehr spätestens 2 ms nach der Frist. Bisherige Methoden bleiben. Grundlage: `CollectionHandle::search_within`/`recall_within` mit `SearchBudget` und `DeadlineTimer`; die Rückkehr bei hängendem Lesezugriff erzwingt die Fassade, indem sie das Future verwirft und `budget.cancel` setzt. | — | `D-186` | Soll |
| `B-46` | P3 | Beobachtungs-Warteschlange & Lebenszyklus: `Contextra::observations() -> ObservationHandle<'_>`, wait-freier `try_observe` über vorallokierte `rtrb`-SPSC-Stripes (zwingend gegen `RUSTSEC-2026-0274` gepatchte `rtrb`-Version + `const { assert!(!core::mem::needs_drop::<P0QueueItem>()) }`) ohne I/O, ohne Lock und ohne Allokationen (`p99,9 ≤ 50 µs` R1/R2 bzw. `≤ 100 µs` R0), vier Stufen mit festen Kapazitäten (`P0 = 50 %` / `4 MiB` mit Coalescing + `ObserveRejectReason::P0Overflow`, `P1 = 1,5 MiB`, `P2 = 1,5 MiB`, `P3 = 1 MiB`, 8 MiB Vorab-Reservierung am `BudgetLedger`), Tickets, `flush`, `observe_durable`, `LifecycleState` (`Running -> Draining -> Closed`), `prepare_shutdown(budget) -> Result<ShutdownReport>` (Hintergrundstopp zuerst, dann `fdatasync`), sauberer Ticket-Abschluss in `close()`. Kein Embedder-Aufruf im Leerungs-Task, `api_surface.rs` ≤ 20. Loom-Modell ohne verlorenes Ticket. | `B-47d` | `D-187`, `D-199`, `D-201`, `D-204`, `D-208`, `D-211` | Soll |
| `B-47e` | P3 | Zeitfenster, `erase_source` (vorher Warteschlange leeren), `RetentionClass`/`LegalHold` (`Hold-DEK`) und Herkunft in Treffern an der Fassade (`relations()`, `maintenance()`, `compliance()` als Sub-Handles nach `I-FAS-2`). Treffer ohne `_ctx.` liefern `origin = None`. | `B-47d`, `B-46`, `B-300` | `D-188`, `D-200`, `D-203` | Soll |
| `B-50a` | P2 | `DeploymentProfile` (`Micro`, `Edge`, `Standard`, `Regulated`), harte Prüfmatrix in `build()` (`INV-CFG-1`), Profilbindung an `Single-Truth-8R` (`ERASE_RESERVE_MIN = 20/72/264 MiB` durchreichen, kein stiller Fallback auf `DEFAULT_ERASE_RESERVE_BYTES` in `lsm/recovery.rs`), I/O-Grenze (`8 / 32 MiB/s`), `allow_cow_fs` nur in `Standard` (Gate A-4 / Release 1.0). | `B-50b`, `B-100`, `B-534` | `D-192`, `D-201`, `D-207`, `D-208`, `D-211` | Soll |
| `B-759` | P2 | Fassadenteil von `B-747` geschrieben, **nicht übersetzt**: `src/erase.rs:record_check` führt jeden Scanausgang als `DiskFinding`, `evidence_rank`/`verify_erased` kennen `Unscanned` (Stufe `Purging`), `#[ignore]` an `abgebrochener_scan_ergibt_nie_purged` entfernt. Offen: Testlauf `ps_loeschen`, Rot-Probe, danach Zeile streichen. | Prüf-Token | `D-222` Nr. 9 | Ungeprüft |
| `B-760` | P1 | **Plattenprüfung ist nur eine Stichprobe (F6), Behebung liegt in der Engine** (`contextra-engine/src/collection/purge.rs`): `ErasureMarks::push_text` (Z. 84-106) nimmt je Text nur die letzten `MARK_MAX = 64` Byte; `ErasureMarks::scan`/`DiskScan::file` und `exclude` (Z. 218-356) vergleichen mit Groß-/Kleinschreibung; `DocRecords::add` (Z. 384-395) nimmt keine Vektorbytes. Vorschlag: Fenster an Anfang, Mitte und Ende je Text; je Fenster eine `to_lowercase`-Variante (oder Puffer und Marken ASCII-klein, `exclude` gleich); `push_vector` mit den Bytes aus `contextra-store/src/record.rs:encode_vector` (ohne Kopf, Normierung vor dem Speichern prüfen), Vektormarken zählen nicht als Text (`B-745`). Außerdem: Sind nur einige Marken bestätigt (`unconfirmed_count() > 0`), meldet die Fassade trotzdem `Clean`. Fassadenseitig nur benannt (Doku an `DiskCheck::Clean`); das CLI-Etikett `clean` (`contextra-cli/src/output.rs:disk_check_label`) sollte `sample_clean` heißen. | Engine | `INV-DELETE-3` | Statisch geprüft |
| `B-761` | P1 | **Löschfrist (F2): Rest nach `PurgeSchedule`.** (1) Kein dauerhafter Zeitstempel des Retire: `StagedOp::Retire` (`contextra-ports`) und `contextra-engine/src/collection/purge.rs:retire_group`/`commit/prepare.rs` löschen das Manifest ohne Wanduhrzeit, `ChunkRecord` trägt keine; auch Altfassungen aus `upsert` haben keine. Nötig: `retired_at_unix_ms` je zurückgezogenem Slot im Store (verwandt `B-592`, `B-593`). Bis dahin bereinigt der Lauf alles im Abstand der halben Frist, auch weich Gelöschtes, das noch nicht alt ist. (2) Niemand ruft `PurgeSchedule::run_if_due`: MCP-Server und CLI müssen ihn anschließen (Profilwahl `Base`/`Regulated`, bis `B-50a`). Kurzlebige CLI-Aufrufe und Stillstandszeiten halten keine Frist. (3) `purge` erreicht nur Collections des eigenen Tenants. | `B-592` | `INV-DELETE-5`, `INV-CLOCK-1` | Statisch geprüft |
| `B-762` | P2 | **Folgen von `Unscanned`:** (1) `contextra-cli/src/output.rs:format_verify_erased` und `contextra-mcp/src/tools_erase.rs` (Zustandsabfrage) werfen dafür einen internen Fehler; beide brauchen den Zweig `unscanned`. Betrifft jeden verschlüsselten Store. (2) Bricht `check_disk` oder eine spätere Collection in `purge` ab, bleiben die Belege dauerhaft `Unscanned`: Die Marken sind fort, ein neuer Scan ist nicht möglich. (3) `EraseReport::stage` bleibt ohne Scan `Purged` (struktureller Nachweis), `verify_erased` sagt `Purging`; zu entscheiden, ob der Bericht angeglichen wird. (4) `From<bool> for DiskFinding` (`contextra-engine/src/erasure/mod.rs`) hat keinen Nutzer mehr und kann entfallen. | — | `B-747` | Statisch geprüft |

## Spezifikationen

### `B-46` & `B-47e`: `I-FAS-2`-Sub-Handles & P0-Coalescing

- **Zieldateien:** `src/lib.rs`, `src/observations.rs` (neu), `src/builder.rs`, `tests/api_surface.rs`.
- **Umsetzung:**
  1. `Contextra` bleibt unter dem Limit von 20 öffentlichen Methoden (`I-FAS-2`); neue Domänen-APIs werden über geborgte Sub-Handles (`observations()`, `relations()`, `maintenance()`, `compliance()`) gebündelt.
  2. In `ObservationHandle::try_observe` koalesziert die P0-Hälfte (`P0_QUEUE_RATIO = 0.5`) identische Ereignisse je `(source_id, event_code)` (`repeat_count += 1`, `last_seen_ns`) und liefert bei Sättigung distinkter P0-Ereignisse sofort `Rejected(ObserveRejectReason::P0Overflow)` ohne Blockieren (`INV-ROB-2`, `INV-ROB-9`).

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
- `src/ingest.rs`: Ein Dokument ist ein Commit (ein WAL-Rahmen, 64 MiB im Store). `MAX_SECTIONS_PER_DOCUMENT = MAX_INGEST_DOC_BYTES / MIN_CHARS`; passt ein Dokument samt Vektoren nicht in den Rahmen, steht es ganz in `skipped`, nie zum Teil im Bestand. Embedding-Anfragen gehen in Paketen zu 256 Abschnitten. Eine geänderte, nicht mehr aufnehmbare Datei wird ausgeblendet (`B-757`), bei I/O- und Provider-Fehlern nicht. Über der Größengrenze wird nicht gehasht: auch eine unveränderte Datei darüber gilt als veraltet.
- `erase_batch` nimmt Quellen oder Dokumentschlüssel (`EraseSelection`, keine neue Methode wegen `I-FAS-2`); `SourceEraseOptions::await_level` steuert die Stufe. Bei Resttreffern höchstens `Purging`. Vorschau: freie Funktion `erase_preview`; `verify_erased` nennt Ausnahmen und behaltene Ableitungen (`None` = unbekannt). `contextra-mcp` löscht nur über diesen Weg.
- Tests: `tests/{ps_loeschen,erase_batch,api_surface}.rs`. **Stand 2026-12-24:** `ps_loeschen` 14/14 grün (`65995cb71`, `B-583`: neuer Test `rest_in_segment_loss_wird_nie_als_purged_gemeldet`, Rest-Einschleusung auf `keys/.subjects.kdb.0.0.tmp` umgestellt); `has_multiple_hardlinks` nutzt `contextra_sys::hard_link_count` (`22c744737`, `B-200`, `cargo test -p contextra --locked --lib erase` grün).
