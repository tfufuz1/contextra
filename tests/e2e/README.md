# Produkt-Abnahme `E2E-0`…`E2E-3` (`docs/SPEC.md` §10.4)

```sh
cargo build --release --locked -p contextra-cli   # ohne Testfeatures (R-11)
cargo test -p contextra-e2e --features acceptance --locked
```

`CONTEXTRA_BIN` ersetzt `target/release/contextra`. Ohne `--features acceptance` läuft kein Test.

**Status:** Am 2026-12-22 (`daa291bc0`) sind alle 7 Tests gegen das frisch gebaute Release-Binary grün (Linux, `e2e_0_ingest_search_delete_restart`, `e2e_0_pdf_docx`, `e2e_1_mcp_delete_removes_all_chunks`, `e2e_2_degraded_then_backfill`, `e2e_2_permanent_embed_error_stops_backfill`, `e2e_3_kill_during_bulk_ingest`, `e2e_exit_codes_entsprechen_d110`). Windows/macOS sind ungeprüft.

## Löschabnahme `tests/erasure.rs` (`B-1003`, `D-222`)

```sh
cargo test -p contextra-e2e --features acceptance --locked --test erasure -- --test-threads=1
```

Stand 2026-12-24 (`D-226`): alle fünf Tests gegen das neu gebaute Release-Binary grün (Linux, `--test erasure`, 3106 s).

Fünf Tests gegen das Release-Binary. Vier unverschlüsselt: Löschen über CLI (`erase --stage purged`) und MCP (`contextra_erase`, `await: purged`), je einmal ungestört und einmal mit `SIGKILL` an zehn Anteilen (2 bis 98 %) der zuvor gemessenen Löschdauer. Nach jedem Abbruch: `erase --resume`; die Löschung ist dann belegt und restlos, oder sie wurde nie angenommen, die Quelle ist vollständig da und eine neue Löschung gelingt. Danach Neustart, `contextra_compact` und weitere Ingests, dann dieselbe Prüfung.

Der fünfte (`b1003_cli_encrypted_erase_survives_sigkill`) löscht im verschlüsselten Store mit `SIGKILL` an fünf Anteilen: `verify-erased` muss `purged` mit `basis=seal` melden, die Quelle unauffindbar und das behaltene Dokument vorhanden sein. Die Bytesuche belegt dort nur, dass kein Klartext entsteht, nicht, dass der Chiffretext entfernt ist.

**Was der Lauf beweist.** Keine Datei im Datenverzeichnis (Inhalt und Name, ohne Rücksicht auf Groß- und Kleinschreibung) trägt noch ein Kanarienwort ohne seine letzten zwei Zeichen. Vor dem Löschen findet dieselbe Suche jede Kanarie, auch außerhalb des WAL (Gegenprobe; der Store komprimiert nicht). Ein behaltenes Dokument bleibt auffindbar.

| Weg | Kanarien |
| --- | --- |
| CLI | Text, Überschrift, Verzeichnisname (URI), Dateiname (URI und Dokumentschlüssel), Text und Überschrift der überschriebenen Fassung |
| MCP | Dokumentschlüssel (samt `mcp://`-URI), Überschrift, Text, Metadatenfeld und -wert, jeweils auch der überschriebenen Fassung (Text, Feld, Wert) |

**Was er nicht beweist.** Vektoren (Lauf ohne Embedder), abgeleitete Dokumente (`cascade`/`keep`), Löschung über die Rust-Fassade (dort `contextra/tests/ps_loeschen.rs`), verschlüsselte Stores über MCP, Windows und macOS, Reste außerhalb der aktiven Dateien (`SPEC §9.2` Nr. 7: Flash, Swap, Sicherungen). Die Abbruchstellen sind Zeitpunkte, nicht jede einzelne Schreib- und Entfernungsstelle; die vollständige Matrix gehört in die Engine (`contextra-engine/tests/erase_crash.rs`). Eine umkodierte oder gehashte Spur fände die Bytesuche nicht.

## Vertrag des Binaries (normativ über SPEC §10.4, `D-143`, `D-147`)

Die Tests setzen voraus:

- `contextra {ingest <ordner> | search <frage> --json | delete <quelle>} --data-dir <pfad>`
- `search --json`: Array oder `{"results": [...]}`; jeder Treffer trägt `source` (oder `metadata.source`) und den Text.
- `contextra mcp --data-dir <pfad> --allow-write`
- Provider: `CONTEXTRA_EMBEDDING_PROVIDER=ollama`, `CONTEXTRA_EMBEDDING_BASE_URL=<url>`
- Degradiert: Antwort von `contextra_search` enthält `degraded: ["vector"]`.
- Exit-Codes aus `ErrorClass` (`D-110`): 0 ok, 2 `Input`, 3 `NotFound`, 4 `Conflict`, 5 `Overloaded`, 6 `Degraded`, 7 `Integrity`/`OutcomeUnknown`, 9 `Deadline`, 10 Policy, 1 sonst (`D-230`). Die Tests prüfen heute nur 0 gegen ungleich 0.

## Diagnose gegen den Alt-Server (kein Abnahmenachweis)

`CONTEXTRA_MCP_BIN=<contextra-mcp-server>` ersetzt `contextra mcp`.
Mit einem `test-utils`-Build und `CONTEXTRA_E2E_PROVIDER=mock` erreicht `E2E-1` den Löschpfad.

`e2e_3_kill_during_bulk_ingest` killt erst, wenn der Ingest ein WAL-Segment angelegt hat (also committet). Ein fester Kill-Zeitpunkt (400 ms) lag in der Startphase, in der nur `RESERVE` existiert und noch keine Collection angelegt ist. `search` meldet dort zu Recht Exit 3 (`collection not found`), der Test prüfte dann nichts.
