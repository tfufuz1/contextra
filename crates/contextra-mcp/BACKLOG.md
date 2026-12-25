# Backlog: `contextra-mcp`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-mcp --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-mcp`).
- **Änderungen wirken auf:** `cli`.
- **Neue Kennungen:** `B-800` bis `B-849`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-806` | P2 | `contextra mcp` (`contextra-cli/src/mcp.rs:serve`) ruft am Ende von stdin nie `close()`: Die Restprüfung und das Nachholen überfälliger Verdichtungen beim Schließen (`B-593`) laufen dort nicht, Reste bleiben bis zum nächsten Öffnen ungemeldet. | — | `L-4` | Statisch geprüft |
| `B-45g` | P3 | Zeitlimit der Werkzeuge an die Frist der Fassade (`search_within`/`recall_within`) binden (`DEADLINE_CHECK_STRIDE = 64`). Heute gibt das Zeitlimit nur den Aufrufer frei, die Suche läuft weiter. | `B-45f` | `D-186`, `D-204` | Statisch geprüft |
| `B-801` | P3 | `contextra_consolidate` (1.1) ergänzen und sicherstellen, dass keine redundante `contextra_forget`-Doppelung zu `contextra_erase` entsteht (`SPEC §9.3`, `INV-MCP-1/2`). | `B-711` | `D-200`, `D-203` | Soll |
| `B-810` | P2 | Kein MCP-Werkzeug für `Contextra::purge()`: Das Inventar in `SPEC §9.3` ist abschließend (`INV-MCP`, Test `TOOL_REGISTRY weicht von SPEC §9.3 ab`). `purge` wirkt zudem auf alle Collections. Entscheidung nötig (Werkzeug `contextra_purge` unter `--allow-erase` + `confirm: true` mit SPEC-Änderung, oder nur CLI). | Koordinator | Audit F2, `SPEC §9.3` | Statisch geprüft |
| `B-811` | P3 | `src/bin/contextra-mcp-server.rs` öffnet über die Fassade ohne `with_erase_reserve(true)`, anders als `contextra mcp`; das Vorgabeverzeichnis `./contextra_data` weicht von der CLI ab. | — | Audit F4 | Statisch geprüft |
| `B-812` | P2 | Der Bereinigungslauf (`server.rs:run_purge_schedule`) nutzt fest `PurgeDeadline::Base` (7 Tage); `Regulated` (24 h, `INV-DELETE-5`) ist an keinem Binary wählbar, solange es keine Profilwahl gibt. | `INV-CFG-2` (Profile) | `SPEC §5.6` | Statisch geprüft |
| `B-813` | P2 | `src/tools_erase.rs` an die Fassade aus AP2 anschließen: `exceptions_unknown` (`B-742`) statt leerer Liste, `unchecked_own_keys` im Löschstatus (`B-763`) | — | `L-5` | Statisch geprüft |

## Spezifikationen

### `B-45g`: Kooperative Fristweitergabe

- **Zieldateien:** `src/server_tools.rs`, `src/tools_recall.rs`.
- **Umsetzung:** `max_execution_ms` (Default `5000`) direkt als `Duration` an `search_within` / `recall_within` durchreichen und `deadline_hit`/`degraded_signals` im JSON-Tool-Result ausgeben.

## Wissen für Änderungen

- **Injection-Schutz beim Start (`B-805`, erledigt).** Eine benannte, aber nicht lesbare oder ungültige `CONTEXTRA_MCP_INJECTION_CONFIG` (auch unbekannte Felder) oder `CONTEXTRA_MCP_PATTERNS_FILE` bricht `McpServer::with_write_permission` mit `InvalidInput` ab; die Musterdatei gilt auch neben einer Konfigurationsdatei. Nur dieser Konstruktor liest die Umgebung, `with_sandbox` nimmt die Standardmuster. `PromptInjectionGuard::from_env` liefert `Result`. Tests: `src/prompt_injection/env_tests.rs` (rot geprüft mit verschluckten Fehlern). Suite und beide Clippy (`--no-deps`) grün am 2026-12-23.
- **Rest-Probe (`B-804`).** `contextra_erase_meldet_bei_rest_nie_purged` legt den Rest in `time_index.bin`: `segment-loss/` duldet seit `B-583` nur leere Vermerke, dort verweigert der Store schon das Siegel (`DurabilityOutcomeUnknown`).
- `sandbox.rs` `TOOL_REGISTRY` (Kategorie `DatabaseRead|Write|Erase|CodeExecution`, `INV-MCP-1`) ist Single Source of Truth für `tools/list`.
- `contextra_recall` (`tools_recall.rs`): die `install.key`-Rahmung erzeugt ausschließlich `CollectionHandle::recall`; `content_provenance = retrieved_untrusted_data` bleibt Pflicht.
- `contextra_erase` erfordert `--allow-erase` und `confirm: true` (`INV-MCP-2`).

### Löschwerkzeuge (Befunde L-01 bis L-14, Stand 2026-12-22)

- **L-06:** `contextra_erase` meldet `state: null` und `purged: false`, sobald ein Dokument scheitert.
- **L-07, L-10:** `reason` geht in den Auftrag; `derived` (`reject` als Standard, `cascade`, `keep`) entscheidet über abgeleitete Dokumente; `exceptions` nennt die Ausnahmen aus dem Siegel. `contextra_delete` nennt `derived_documents`, die sichtbar bleiben.
- Test: `src/tests.rs::contextra_erase_meldet_teilerfolg_und_ausnahmen_ehrlich`. Übrige L-Punkte: `contextra-engine` und `contextra-store`.
