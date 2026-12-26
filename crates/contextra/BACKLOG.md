# Backlog: `contextra`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra`).
- **Änderungen wirken auf:** `cli`, `mcp`, `storebench`, später `contextra-ffi`.
- **Neue Kennungen:** `B-750` bis `B-799`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-766` | P3 | **Keine personenbezogene Suche:** Die Bibliothek löscht nach Dokument, Collection, Mandant. Die Betreiberpflicht zur Zuordnung Person → Quelle/Dokumentschlüssel ist in der Betriebsanleitung (`docs/BETRIEB-LOESCHUNG.md`) und in der Rustdoc-API (`src/lib.rs`, `src/erase.rs`) dokumentiert. Eine eigene Subjektkennung in der API bleibt offen als Voraussetzung für `KIND_SUBJECT` (`D-229`). | — | `SPEC §9` | Soll |
| `B-765` | P2 | **`DerivedPolicy::Keep`:** Behaltene Ableitungen können Personenbezug tragen. Wahl nur mit ausdrücklicher Bestätigung, Beleg nennt Zahl und Ausnahme, API-Doku nennt die Voraussetzung (anonym oder eigene Rechtsgrundlage); `Reject` bleibt Vorgabe. | — | `L-8` | Ungeprüft |
| `B-45f` | P3 | `search_within` und `recall_within` mit Frist, Tokio-Umsetzung des `DeadlineTimer`-Ports, Rückkehr spätestens 2 ms nach der Frist. Bisherige Methoden bleiben. Grundlage: `CollectionHandle::search_within`/`recall_within` mit `SearchBudget` und `DeadlineTimer`; die Rückkehr bei hängendem Lesezugriff erzwingt die Fassade, indem sie das Future verwirft und `budget.cancel` setzt. | — | `D-186` | Soll |
| `B-46` | P3 | Beobachtungs-Warteschlange & Lebenszyklus: `Contextra::observations() -> ObservationHandle<'_>`, wait-freier `try_observe` über vorallokierte `rtrb`-SPSC-Stripes (zwingend gegen `RUSTSEC-2026-0274` gepatchte `rtrb`-Version + `const { assert!(!core::mem::needs_drop::<P0QueueItem>()) }`) ohne I/O, ohne Lock und ohne Allokationen (`p99,9 ≤ 50 µs` R1/R2 bzw. `≤ 100 µs` R0), vier Stufen mit festen Kapazitäten (`P0 = 50 %` / `4 MiB` mit Coalescing + `ObserveRejectReason::P0Overflow`, `P1 = 1,5 MiB`, `P2 = 1,5 MiB`, `P3 = 1 MiB`, 8 MiB Vorab-Reservierung am `BudgetLedger`), Tickets, `flush`, `observe_durable`, `LifecycleState` (`Running -> Draining -> Closed`), `prepare_shutdown(budget) -> Result<ShutdownReport>` (Hintergrundstopp zuerst, dann `fdatasync`), sauberer Ticket-Abschluss in `close()`. Kein Embedder-Aufruf im Leerungs-Task, `api_surface.rs` ≤ 20. Loom-Modell ohne verlorenes Ticket. | `B-47d` | `D-187`, `D-199`, `D-201`, `D-204`, `D-208`, `D-211` | Soll |
| `B-47e` | P3 | Zeitfenster, `erase_source` (vorher Warteschlange leeren), `RetentionClass`/`LegalHold` (`Hold-DEK`) und Herkunft in Treffern an der Fassade (`relations()`, `maintenance()`, `compliance()` als Sub-Handles nach `I-FAS-2`). Treffer ohne `_ctx.` liefern `origin = None`. | `B-47d`, `B-46`, `B-300` | `D-188`, `D-200`, `D-203` | Soll |
| `B-50a` | P2 | `DeploymentProfile` (`Micro`, `Edge`, `Standard`, `Regulated`), harte Prüfmatrix in `build()` (`INV-CFG-1`), Profilbindung an `Single-Truth-8R` (`ERASE_RESERVE_MIN = 20/72/264 MiB` durchreichen, kein stiller Fallback auf `DEFAULT_ERASE_RESERVE_BYTES` in `lsm/recovery.rs`), I/O-Grenze (`8 / 32 MiB/s`), `allow_cow_fs` nur in `Standard` (Gate A-4 / Release 1.0). | `B-50b`, `B-100`, `B-534` | `D-192`, `D-201`, `D-207`, `D-208`, `D-211` | Soll |
| `B-761` | P2 | **Löschfrist (F2): Rest nach `D-227`.** (1) Die Bibliothek hat keinen eigenen Takt: Nur MCP-Server und CLI (`ingest`, `search`, `delete`, `erase`) rufen `PurgeSchedule::run_if_due`; ohne Prozess keine Zusage. (2) Akkumulierte Boot-Zeit wird nicht gespeichert: Eine zurückgestellte Uhr, die noch nach dem Retire liegt, verzögert die Frist über Neustarts. (3) `purge` erreicht nur Collections des eigenen Tenants. (4) Ein Lauf bereinigt auch noch nicht Fälliges. | — | `INV-DELETE-5`, `INV-CLOCK-1`, `D-227` | Statisch geprüft |
| `B-762` | P3 | **Rest nach `D-226`** (Marken beim `resume` erledigt, AP2): (3) In einer lange laufenden Instanz bleibt ein vor dem Befund gescheiterter Scan bis zum Neustart `Unscanned`. | — | `B-747`, `D-226` | Verifiziert |
| `B-768` | P3 | **Builder-Optionen ohne Verhaltenstest:** `builder.rs` `with_erase_reserve` (legt `RESERVE` mit 264 MiB an; ein Test braucht eine verkleinerbare Größe), `with_erasure_config`, `with_durability`. | — | `INV-ENOSPC-1` | Statisch geprüft |

## Spezifikationen

### `B-46` & `B-47e`: `I-FAS-2`-Sub-Handles & P0-Coalescing

- **Zieldateien:** `src/lib.rs`, `src/observations.rs` (neu), `src/builder.rs`, `tests/api_surface.rs`.
- **Umsetzung:**
  1. `Contextra` bleibt unter dem Limit von 20 öffentlichen Methoden (`I-FAS-2`); neue Domänen-APIs werden über geborgte Sub-Handles (`observations()`, `relations()`, `maintenance()`, `compliance()`) gebündelt.
  2. In `ObservationHandle::try_observe` koalesziert die P0-Hälfte (`P0_QUEUE_RATIO = 0.5`) identische Ereignisse je `(source_id, event_code)` (`repeat_count += 1`, `last_seen_ns`) und liefert bei Sättigung distinkter P0-Ereignisse sofort `Rejected(ObserveRejectReason::P0Overflow)` ohne Blockieren (`INV-ROB-2`, `INV-ROB-9`).

## Wissen für Änderungen

- Plattenscan und leere Dateien (`B-769`, 2026-12-25): `scan_bytes`, `ErasureMarks::scan_dir`/`confirm_on_disk` (`contextra_engine::open_for_scan`) und der Testkit-Scanner öffnen eine laut Metadaten leere reguläre Datei nicht; sie zählt als geprüft mit 0 Bytes. Die Sperrdateien `.dirlock` und `LOCK` werden nie beschrieben und sind unter Windows verbindlich gesperrt. Keine Ausnahme nach Dateiname: Mit Inhalt wird gelesen, scheitert das, scheitert der Scan. Offen: Nur auf Linux nachgestellt (Modus 0), Windows-CI steht aus. `contextra-cli/tests/erase_batch.rs` schreibt Text in `.dirlock` und erwartet Exit 7; unter Windows ist dort ein Lesefehler (Exit 1) zu erwarten.
- Einzige öffentliche Oberfläche des Produkts. `tests/api_surface.rs` hält die Methodenliste fest (Grenze 20): jede neue `pub fn` dort bewusst eintragen und Sub-Handles nutzen.
- `cli` und `mcp` hängen nur an diesem Crate, nie an `engine` oder `store`.
- Scanbefund je Dokument (`B-767`, 2026-12-25): `erase_batch`/`purge` übergeben die Marken an `CollectionHandle::record_scan`. `content_scan` bekommt nur ein in diesem Aufruf gelöschtes Dokument mit eigener, noch gesuchter Textmarke; geteilter oder leerer Text ergibt `Unscanned`, nicht gelöschte Schlüssel behalten ihren Beleg. Tests `ps_loeschen::{stapel_ohne_eigene_marke_nennt_kein_content_scan, purge_nennt_fuer_geteilten_text_kein_content_scan}` (vor dem Fix rot).
- Gemeldete Stufe folgt dem Beleg (`B-862`, 2026-12-25, `SPEC §9.2.1` `L-5`): Ergibt `erasure_evidence` `Unscanned` oder `Pending`, sind `detail.stage` und `report.stage` höchstens `Purging`; verschlüsselt bleibt `Purged` (`D-226`). `PurgeSchedule` wertet einen solchen Lauf nicht als gelungen und läuft einmal erneut. Test `ps_loeschen::nicht_pruefbarer_scan_meldet_nicht_purged` (vor dem Fix rot); `geteilter_text_ist_kein_rest` erwartet jetzt `Purging`.
- Löschfrist (`D-227`): `ContextraBuilder::with_clock` und `PurgeSchedule::with_clock` brauchen dieselbe Uhr. Geprüft am 2026-12-24: `tests/ps_loeschen.rs` (19 Tests). `Contextra` hat 20 Methoden, das Limit ist erreicht.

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

## Abgebrochene Prüfwelle 2026-12-26

Arbeit auf Wunsch des Besitzers abgebrochen. Zweig `wt/prod-contextra` (`3111ed103`, Worktree `../contextra-wt/prod-contextra`), **nicht in `main`**. Code geschrieben (nur rustfmt), darunter Löschen aller Dokumente je Quelle statt nur eines (dort als B-770 geführt). Die Kennungen B-770 bis B-772 des Zweigs sind schon im Wurzel-Backlog vergeben: vor dem Merge umnummerieren.

Nächster Schritt: Zweig auf `main` rebasen, Tests, beide Clippy-Läufe, Zero-Panic-Lauf und Rot-Proben ausführen, erst dann integrieren.

Befunde aus dieser Welle, für `main` offen:

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-773` | P2 | **Dokumente mit ACL-Label nicht über die URI auffindbar:** `CollectionHandle::sources` filtert mit `Principal::for_tenant` (ohne Labels); Löschen und Prüfen nach Quelle übersehen sie (nach Schlüssel geht beides). | `contextra-engine`: `pub fn source_keys(&self) -> Result<Vec<(DocKey, ManifestSource)>>` ohne ACL-Filter, auch ausgeblendete | `L-5` | Statisch geprüft |
| `B-774` | P3 | **`deletion_proof` bei mehreren Dokumenten je Quelle:** liefert nur den ersten Nachweis; er belegt ein Dokument, nicht die Quelle. | — | `L-7` | Statisch geprüft |
| `B-775` | P2 | **Neue Zerlegung scheitert an unveränderter Datei:** `ingest.rs` `run` lässt den alten Stand stehen (er kann ausgelassenen Text tragen) und nennt das im Bericht; `contextra_ingest` unterscheidet „Parser fehlt im Build“ nicht von „Datei jetzt abgewiesen“, deshalb wird nicht ausgeblendet. | Entscheidung: bei `Corrupt` ausblenden? | `B-614` | Statisch geprüft |
| `B-776` | P3 | **Weich gelöschte Geschwisterdokumente:** Ein ausgeblendetes Dokument mit eigenem `DocKey` und gleicher URI findet `resolve` nicht mehr; physisch entfernt es erst `purge`. | `B-773` | `L-5` | Statisch geprüft |
| `B-777` | P3 | **Messbarkeit:** Die Fassade hat kein Bench-Ziel (`ingest_path` unverändert/geändert, `erase_batch` mit Plattenscan); `resolve` je Quelle und `run` je Dateipfad sind nicht gezählt. | — | `D-119` | Statisch geprüft |
