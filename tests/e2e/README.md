# Produkt-Abnahme `E2E-0`…`E2E-3` (`docs/SPEC.md` §10.4)

```sh
cargo build --release --locked -p contextra-cli   # ohne Testfeatures (R-11)
cargo test -p contextra-e2e --features acceptance --locked
```

`CONTEXTRA_BIN` ersetzt `target/release/contextra`. Ohne `--features acceptance` läuft kein Test.

## Erwarteter Vertrag des Binaries (umzusetzen in `F0.2`–`F0.4`)

SPEC nennt die Unterbefehle, aber keine Flags und Ausgabeformate. Die Tests setzen voraus:

- `contextra {ingest <ordner> | search <frage> --json | delete <quelle>} --data-dir <pfad>`
- `search --json`: Array oder `{"results": [...]}`; jeder Treffer trägt `source` (oder `metadata.source`) und den Text.
- `contextra mcp --data-dir <pfad> --allow-write`
- Provider: `CONTEXTRA_EMBEDDING_PROVIDER=ollama`, `CONTEXTRA_EMBEDDING_BASE_URL=<url>`
- Degradiert: Antwort von `contextra_search` enthält `degraded: ["vector"]`.

## Diagnose gegen den Alt-Server (kein Abnahmenachweis)

`CONTEXTRA_MCP_BIN=<contextra-mcp-server>` ersetzt `contextra mcp`.
Mit einem `test-utils`-Build und `CONTEXTRA_E2E_PROVIDER=mock` erreicht `E2E-1` den Löschpfad.
