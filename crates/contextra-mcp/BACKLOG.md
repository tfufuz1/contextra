# Backlog: `contextra-mcp`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-mcp --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-mcp`).
- **Änderungen wirken auf:** `cli`.
- **Neue Kennungen:** `B-800` bis `B-849`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-45g` | P3 | Zeitlimit der Werkzeuge an die Frist der Fassade (`search_within`/`recall_within`) binden (`DEADLINE_CHECK_STRIDE = 64`). Heute gibt das Zeitlimit nur den Aufrufer frei, die Suche läuft weiter. | `B-45f` | `D-186`, `D-204` | Statisch geprüft |
| `B-801` | P3 | `contextra_consolidate` (1.1) ergänzen und sicherstellen, dass keine redundante `contextra_forget`-Doppelung zu `contextra_erase` entsteht (`SPEC §9.3`, `INV-MCP-1/2`). | `B-711` | `D-200`, `D-203` | Soll |
| `B-810` | P2 | Kein MCP-Werkzeug für `Contextra::purge()`: Das Inventar in `SPEC §9.3` ist abschließend (`INV-MCP`, Test `TOOL_REGISTRY weicht von SPEC §9.3 ab`). `purge` wirkt zudem auf alle Collections. Entscheidung nötig (Werkzeug `contextra_purge` unter `--allow-erase` + `confirm: true` mit SPEC-Änderung, oder nur CLI). | Koordinator | Audit F2, `SPEC §9.3` | Statisch geprüft |

## Spezifikationen

### `B-45g`: Kooperative Fristweitergabe

- **Zieldateien:** `src/server_tools.rs`, `src/tools_recall.rs`.
- **Umsetzung:** `max_execution_ms` (Default `5000`) direkt als `Duration` an `search_within` / `recall_within` durchreichen und `deadline_hit`/`degraded_signals` im JSON-Tool-Result ausgeben.

## Wissen für Änderungen

- **Profilabhängige Löschfrist (`B-812`, erledigt).** `McpServer` führt `purge_deadline: PurgeDeadline` (Default `PurgeDeadline::Base`, konfigurierbar über `with_purge_deadline`), genutzt in `run_purge_schedule` und `run_purge_schedule_until`. Die CLI reicht `PurgeDeadline::for_profile(profile)` (`Regulated` = 24 h) durch.
- **Injection-Schutz beim Start (`B-805`, erledigt).** Eine benannte, aber nicht lesbare oder ungültige `CONTEXTRA_MCP_INJECTION_CONFIG` (auch unbekannte Felder) oder `CONTEXTRA_MCP_PATTERNS_FILE` bricht `McpServer::with_write_permission` mit `InvalidInput` ab; die Musterdatei gilt auch neben einer Konfigurationsdatei. Nur dieser Konstruktor liest die Umgebung, `with_sandbox` nimmt die Standardmuster. `PromptInjectionGuard::from_env` liefert `Result`. Tests: `src/prompt_injection/env_tests.rs` (rot geprüft mit verschluckten Fehlern). Suite und beide Clippy (`--no-deps`) grün am 2026-12-23.
- **Rest-Probe (`B-804`).** `contextra_erase_meldet_bei_rest_nie_purged` legt den Rest in `time_index.bin`: `segment-loss/` duldet seit `B-583` nur leere Vermerke, dort verweigert der Store schon das Siegel (`DurabilityOutcomeUnknown`).
- `sandbox.rs` `TOOL_REGISTRY` (Kategorie `DatabaseRead|Write|Erase|CodeExecution`, `INV-MCP-1`) ist Single Source of Truth für `tools/list`.
- `contextra_recall` (`tools_recall.rs`): die `install.key`-Rahmung erzeugt ausschließlich `CollectionHandle::recall`; `content_provenance = retrieved_untrusted_data` bleibt Pflicht.
- `contextra_erase` erfordert `--allow-erase` und `confirm: true` (`INV-MCP-2`).

### Löschwerkzeuge (Befunde L-01 bis L-14, Stand 2026-12-22)

- **L-06:** `contextra_erase` meldet `state: null` und `purged: false`, sobald ein Dokument scheitert.
- **L-07, L-10:** `reason` geht in den Auftrag; `derived` (`reject` als Standard, `cascade`, `keep`) entscheidet über abgeleitete Dokumente; `exceptions` nennt die Ausnahmen aus dem Siegel. `contextra_delete` nennt `derived_documents`, die sichtbar bleiben.
- Test: `src/tests.rs::contextra_erase_meldet_teilerfolg_und_ausnahmen_ehrlich`. Übrige L-Punkte: `contextra-engine` und `contextra-store`.

## Abgebrochene Prüfwelle 2026-12-26 (in Arbeitsbaum übernommen, Prüflauf offen)

Code aus `wt/prod-mcp` (`dce872d59`, `B-815`..`B-822` und Teile von `B-825`) wurde in den Hauptarbeitsbaum übernommen und mit `AP5`/`AP6`/`AP7`/`B-810`/`B-765` zusammengeführt (`signal_label` um `Graph`/`IndexCatchingUp`/`_` ergänzt, `contextra_purge` und produktives `contextra_drop_collection` erhalten). `B-822` nutzt keyed BLAKE3 statt HMAC. Noch nicht übersetzt oder getestet; zentraler Build-, Test-, Clippy- und Zero-Panic-Lauf durch Orchestrator ausstehend.

Befunde aus dieser Welle (Prüflauf offen):

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-815` | P1 | `tools_erase.rs` `target`/`handle_erase_status`: `collection` mit falschem Typ wird abgewiesen (`optional_str`), fällt nicht mehr auf `default` zurück. | Prüflauf | Review 2026-12-26 | Ungeprüft |
| `B-816` | P1 | `server_tools.rs` `contextra_search`: `security_index_rebuilding`, `deadline_hit`, `degraded_signals` werden im JSON-Result weitergereicht (`search_payload`). | Prüflauf | Review 2026-12-26 | Ungeprüft |
| `B-817` | P1 | `server_dispatch.rs`: Zeitlimit gilt über `run_tool` nur für lesende Werkzeuge; Schreib- und Löschaufträge (`DatabaseWrite`/`DatabaseErase`) laufen zu Ende. | Prüflauf | Review 2026-12-26 | Ungeprüft |
| `B-818` | P2 | Ungültige/wirkungslose Eingaben abgewiesen: `metadata` als Nicht-Objekt, `arguments` als Nicht-Objekt, `auto_extraction: enabled` (`unsupported`), unbekannte Argumente in `contextra-mcp-server`. | Prüflauf | Review 2026-12-26 | Ungeprüft |
| `B-819` | P2 | `guard.rs`: `name=<Base64>` (`=` als Trennzeichen) und Unicode-Tag-Zeichen (U+E0000–U+E007F) abgedeckt. | Prüflauf | Review 2026-12-26 | Ungeprüft |
| `B-820` | P2 | `server_dispatch.rs`: Antworten eines Batches auf `MAX_BATCH_RESPONSE_BYTES` (32 MiB) begrenzt (`-32000`). | Prüflauf | Review 2026-12-26 | Ungeprüft |
| `B-821` | P2 | `config.rs` `verify_embedding_provider`: `current_thread`-Laufzeit nutzt eigenen Thread statt `block_in_place`. | Prüflauf | Review 2026-12-26 | Ungeprüft |
| `B-822` | P2 | IDs in Protokollen nur noch als MAC (`pseudonym.rs`), Audit-Datei und Schlüssel 0600: übernommen, Prüflauf offen. Rest (a) Altzeilen: Audit-Logs früherer Versionen nennen IDs im Klartext; der Start zählt sie und warnt, schreibt sie nicht um. (b) Nullen des Schlüssels nur mit `black_box`, weil `zeroize` als Kante `Cargo.lock` änderte. (c) keyed BLAKE3 statt HMAC-SHA256 (Kante zu `contextra-crypto` nicht erlaubt). (d) `collection` steht im Klartext; der Puffer `doc_id` im Aufrufer ist nicht genullt. (e) Schlüssel unter Nicht-Unix nicht erzeugbar, `escalate` mit Log startet dort nicht. | Phase 2, Prüflauf | Freigabe Besitzer 2026-12-26 | Ungeprüft |
| `B-823` | P3 | `contextra_search` nutzt `CollectionHandle::search` und verliert `text_index_rebuilding`, das nur die Fassade nachträgt; braucht öffentlichen Zugriff in `contextra`. | `contextra` | Review 2026-12-26 | Statisch geprüft |
| `B-824` | P3 | Kein Bench und keine zählbare Größe für die heißen Pfade (`PromptInjectionGuard::detect` je Ergebniszeichenkette, Dispatch). Der Guard läuft zudem synchron auf dem Executor. | — | Review 2026-12-26 | Statisch geprüft |
| `B-825` | P3 | `SIGTERM`/`SIGINT` (`run_stdio_until`, auch in `contextra mcp` CLI angebunden) und nicht-UTF-8-Werte von `CONTEXTRA_MCP_*`: übernommen, Prüflauf offen. Rest: `backfill_pending` ruft das Binary nie auf (ohne produktiven Embedding-Provider wirkungslos); `get`/`explain`/`delete` begrenzen IDs auf 256 Bytes, `erase` auf 4096. | Phase 2, Prüflauf | Review 2026-12-26 | Ungeprüft |
