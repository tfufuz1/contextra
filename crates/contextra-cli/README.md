# contextra-cli

Binary `contextra`: Kommandozeile und Stdio-MCP-Server über der Fassade `contextra`. Die Optionen nennt `contextra --help`.

## Befehle

| Befehl | Wirkung |
| --- | --- |
| `ingest <ORDNER\|DATEI>` | Liest TXT, Markdown, RST und AsciiDoc ein, mit Feature `ingest-office` auch PDF, DOCX, RTF, LaTeX, EML und MBOX. Fehlende Dateien unter dem Ordner werden zurückgezogen. |
| `search <FRAGE>` | Sucht, mit Embedder hybrid, sonst nur im Text. |
| `erase <QUELLE>...` | `--stage purged` (Standard) entfernt physisch, `--stage retired` blendet nur aus (die Bytes bleiben auf der Platte), `--stage crypto_erased` wird abgelehnt. `--resume` setzt offene Löschungen fort, `--dry-run` zeigt nur, was betroffen wäre. |
| `delete <QUELLE>` | 0.x-Schreibweise für `erase --stage purged` mit einer Quelle, entfernt heute also physisch. Vor 1.0 wird der Befehl auf `erase` vereinheitlicht. |
| `verify-erased <QUELLE>` | Belegt die Löschung aus Löschjournal und Bestand, mit Ausnahmen und behaltenen Ableitungen laut Beleg (`unbekannt` bei älteren Belegen). `--bytes <FOLGE>` sucht nur eine Bytefolge und belegt nichts. |
| `doctor` | Prüft Store, WAL, Embedder und offene Löschungen. |
| `wal inspect` | Befund je WAL-Segment, rein lesend. |
| `wal repair`, `reembed` | Noch nicht verfügbar, ändern nichts. |
| `mcp` | Startet den MCP-Server. Schreiben braucht `--allow-write`, Löschen zusätzlich `--allow-erase`. |

`--report <DATEI>` (bei `erase` und `delete`) schreibt einen Bericht ohne Quellen und ohne Hashes; `erase` nennt die Position im Aufruf. Findet der Plattenscan nach einer Löschung Reste, ist die Stufe höchstens `purging`.

Die Löschzusage gilt für die Dateien im Datenverzeichnis, nicht für Sicherungen, Dateisystem-Snapshots oder externe Kopien.

## Exit-Codes

| Code | Bedeutung |
| --- | --- |
| `0` | Erfolg |
| `1` | Interner Fehler, abgelaufener Snapshot, nicht verfügbarer Befehl |
| `2` | Eingabe oder Konfiguration ungültig, Aufruf falsch |
| `3` | Nicht gefunden; bei `verify-erased`: über die Quelle ist nichts bekannt |
| `4` | Konflikt, etwa ein zweiter Prozess im Datenverzeichnis |
| `5` | Überlastet, später erneut versuchen |
| `6` | Degradiert (`doctor`: Embedder nicht erreichbar oder Vektoren verloren) |
| `7` | Integrität oder unklarer Ausgang; Reste nach dem Löschen; `verify-erased`: nicht belegt gelöscht oder Bytefolge gefunden bzw. nicht prüfbar; `erase --resume` und `doctor`: offene Löschung oder ausstehende Datei; `erase --resume`: Datei mit Hardlink; `wal inspect`: Befund |
| `9` | Frist überschritten |
| `10` | Richtlinie verletzt |

`8` ist für einen ungültigen Löschnachweis vorgesehen und wird noch nicht vergeben.

## Umgebungsvariablen

Argumente gehen der Umgebung vor.

| Variable | Wirkung |
| --- | --- |
| `CONTEXTRA_DATA_DIR` | Datenverzeichnis ohne `--data-dir` |
| `XDG_DATA_HOME`, `HOME`, `LOCALAPPDATA` | Standardpfad des Datenverzeichnisses je Plattform |
| `CONTEXTRA_LOG`, `RUST_LOG` | Logfilter, Standard `warn`, Ausgabe auf stderr |
| `CONTEXTRA_EMBEDDER`, `CONTEXTRA_EMBEDDING_PROVIDER` | `ollama`, `openai` oder `none` (Standard); die erste hat Vorrang |
| `CONTEXTRA_EMBEDDING_BASE_URL`, `CONTEXTRA_EMBEDDING_MODEL` | Endpunkt und Modell |
| `CONTEXTRA_ALLOW_REMOTE_ENDPOINT` | `1`, `true` oder `yes` erlaubt einen entfernten Endpunkt |
| `CONTEXTRA_MCP_QUARANTINE_POLICY` | Nur `mcp`: `flag_only`, `escalate`, sonst streng |
| `CONTEXTRA_MCP_SECURITY_LOG` | Nur `mcp`: Datei für das Sicherheitsprotokoll |
| `CONTEXTRA_MCP_INJECTION_CONFIG`, `CONTEXTRA_MCP_PATTERNS_FILE` | Nur `mcp`: Konfiguration und zusätzliche Muster gegen Prompt-Injection |

## Bauen ohne Office-Formate

`--no-default-features` lässt das Feature `ingest-office` und damit die Parser für PDF, DOCX und E-Mail weg.
