# Produkt-Abnahme `E2E-0`…`E2E-3` (`docs/SPEC.md` §10.4)

```sh
cargo build --release --locked -p contextra-cli   # ohne Testfeatures (R-11)
cargo test -p contextra-e2e --features acceptance --locked
```

`CONTEXTRA_BIN` ersetzt `target/release/contextra`. Ohne `--features acceptance` läuft kein Test.

**Status (Register Rev. 13, `D-147`):** Die Tests sind am HEAD rot, weil das Binary nur `gui` und `mcp` kennt (`BX-01`). Grün werden sie in der Reihenfolge `F0.2` (`E2E-2`), `F0.4` (`E2E-0` Text, `E2E-1`, `E2E-3`), `F2.1` (`e2e_0_pdf_docx`). Ab `F0.5` laufen sie als blockierender CI-Job auf drei Betriebssystemen. Plan: `tests/e2e/PLAN.md`, Gegenstück `crates/contextra-cli/PLAN.md`.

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
