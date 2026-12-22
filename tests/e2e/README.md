# Produkt-Abnahme `E2E-0`…`E2E-3` (`docs/SPEC.md` §10.4)

```sh
cargo build --release --locked -p contextra-cli   # ohne Testfeatures (R-11)
cargo test -p contextra-e2e --features acceptance --locked
```

`CONTEXTRA_BIN` ersetzt `target/release/contextra`. Ohne `--features acceptance` läuft kein Test.

**Status:** Am 2026-12-22 (`daa291bc0`) sind alle 7 Tests gegen das frisch gebaute Release-Binary grün (Linux, `e2e_0_ingest_search_delete_restart`, `e2e_0_pdf_docx`, `e2e_1_mcp_delete_removes_all_chunks`, `e2e_2_degraded_then_backfill`, `e2e_2_permanent_embed_error_stops_backfill`, `e2e_3_kill_during_bulk_ingest`, `e2e_exit_codes_entsprechen_d110`). Windows/macOS sind ungeprüft.

## Vertrag des Binaries (normativ über SPEC §10.4, `D-143`, `D-147`)

Die Tests setzen voraus:

- `contextra {ingest <ordner> | search <frage> --json | delete <quelle>} --data-dir <pfad>`
- `search --json`: Array oder `{"results": [...]}`; jeder Treffer trägt `source` (oder `metadata.source`) und den Text.
- `contextra mcp --data-dir <pfad> --allow-write`
- Provider: `CONTEXTRA_EMBEDDING_PROVIDER=ollama`, `CONTEXTRA_EMBEDDING_BASE_URL=<url>`
- Degradiert: Antwort von `contextra_search` enthält `degraded: ["vector"]`.
- Exit-Codes aus `ErrorClass` (`D-110`): 0 ok, 2 `Input`, 3 `NotFound`, 4 `Conflict`, 5 `Overloaded`, 6 `Degraded`, 7 `Integrity`/`OutcomeUnknown`, 1 sonst. Die Tests prüfen heute nur 0 gegen ungleich 0.

## Diagnose gegen den Alt-Server (kein Abnahmenachweis)

`CONTEXTRA_MCP_BIN=<contextra-mcp-server>` ersetzt `contextra mcp`.
Mit einem `test-utils`-Build und `CONTEXTRA_E2E_PROVIDER=mock` erreicht `E2E-1` den Löschpfad.

`e2e_3_kill_during_bulk_ingest` killt erst, wenn der Ingest ein WAL-Segment angelegt hat (also committet). Ein fester Kill-Zeitpunkt (400 ms) lag in der Startphase, in der nur `RESERVE` existiert und noch keine Collection angelegt ist. `search` meldet dort zu Recht Exit 3 (`collection not found`), der Test prüfte dann nichts.
