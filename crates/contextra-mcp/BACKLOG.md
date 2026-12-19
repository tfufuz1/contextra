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
| `B-53j` | P4 | `API.md` ist veraltet: aus dem Code neu schreiben oder entfernen und auf Rustdoc verweisen. | — | `D-119` | Statisch geprüft |

## Spezifikationen

### `B-45g`: Kooperative Fristweitergabe

- **Zieldateien:** `src/server_tools.rs`, `src/tools_recall.rs`.
- **Umsetzung:** `max_execution_ms` (Default `5000`) direkt als `Duration` an `search_within` / `recall_within` durchreichen und `deadline_hit`/`degraded_signals` im JSON-Tool-Result ausgeben.

### `B-53j`: `API.md`

- Entfernen nach dem zentralen Vertrag `B-53` in der Wurzel-[`BACKLOG.md`](../../BACKLOG.md).
- **Hier zusätzlich zu beachten:** Die MCP-Werkzeugbeschreibungen sind die Schnittstelle, die ein Modell liest. Sie dürfen `delete` nicht als physisches Entfernen beschreiben (`D-203`: logisches Ausblenden als `Retired`; physische Bereinigung nur über `erase`). Eine falsche Beschreibung hier führt dazu, dass ein Modell dem Nutzer eine Löschung zusagt, die nicht stattgefunden hat.

## Wissen für Änderungen

- `sandbox.rs` `TOOL_REGISTRY` (Kategorie `DatabaseRead|Write|Erase|CodeExecution`, `INV-MCP-1`) ist Single Source of Truth für `tools/list`.
- `contextra_recall` (`tools_recall.rs`): die `install.key`-Rahmung erzeugt ausschließlich `CollectionHandle::recall`; `content_provenance = retrieved_untrusted_data` bleibt Pflicht.
- `contextra_erase` erfordert `--allow-erase` und `confirm: true` (`INV-MCP-2`).

### Übergabe aus `contextra-types` (`c49b6d543`)

- `tools_erase.rs:63-68`: exhaustives Match auf `EraseStage` muss `Restricted` behandeln, sobald die Engine die Variante einführt.
