# contextra-cli

Binary `contextra`: Kommandozeile und Stdio-MCP-Server über der Fassade `contextra`. Die Optionen nennt `contextra --help`.

## Befehle

| Befehl | Wirkung |
| --- | --- |
| `ingest <ORDNER\|DATEI>` | Liest TXT, Markdown, RST und AsciiDoc ein, mit Feature `ingest-office` auch PDF, DOCX, RTF, LaTeX, EML und MBOX. Fehlende Dateien unter dem Ordner werden zurückgezogen. |
| `search <FRAGE>` | Sucht, mit Embedder hybrid, sonst nur im Text. |
| `erase <QUELLE>...` | `--stage purged` (Standard) entfernt physisch, `--stage crypto-erased` vernichtet Schlüssel im verschlüsselten Store, `--stage retired` blendet nur aus (die Bytes bleiben auf der Platte). `--keep-derived` erfordert `--confirm-keep-derived` (`B-765`). `--resume` setzt offene Löschungen fort, `--dry-run` zeigt nur, was betroffen wäre. |
| `drop-collection <COLLECTION>` | Entfernt eine gesamte Collection (außer `default`) physisch; `--keep-derived` erfordert `--confirm-keep-derived`. |
| `erase-tenant` | Entfernt den gesamten Mandanten einschließlich `default` physisch; `--keep-derived` erfordert `--confirm-keep-derived`. |
| `delete <QUELLE>` | Blendet eine Quelle nur logisch aus (`Retired`, wie `erase --stage retired`); die Bytes bleiben bis `purge` oder zum Ablauf der Löschfrist auf der Platte. |
| `verify-erased <QUELLE>` | Belegt die Löschung aus Löschjournal und Bestand (`basis=content_scan` oder `seal`, `D-226`: `seal` heißt ohne Bytesuche, verschlüsselt oder nach Abbruch; `unscanned`, Exit `7`: gelöscht, aber die Bytesuche steht aus oder konnte nichts prüfen), mit Ausnahmen und behaltenen Ableitungen laut Beleg (`unbekannt` bei älteren Belegen). Nennt der Beleg eine Sperre (`LegalHold`), ist der Code `10`. `--proof-out <PFAD>` schreibt den signierten `DeletionProofV4`, nur bei belegter Löschung und eindeutigem Beleg (sonst `--collection`); der Prüfbericht steht auch dann auf stdout, wenn kein Beleg entsteht. `--bytes <FOLGE>` sucht nur eine Bytefolge und belegt nichts; Exit `0` nur, wenn Dateien geprüft wurden, keine verschlüsselt ist oder einen zweiten Namen hat und nichts gefunden wurde. |
| `verify-proof <DATEI>` | Prüft einen Beleg offline gegen `--pubkey` und `--store-id` (beide aus `doctor --json` eines verschlüsselten Stores). `stage=restricted` heißt Sperre, keine abgeschlossene Löschung. Exit `0` gültig, `8` ungültig. Der Beleg nennt die Quelle nicht; die Zuordnung zur Quelle belegt nur der Export. |
| `purge` | Entfernt alle mit `delete` oder `erase --stage retired` ausgeblendeten Quellen und überschriebenen Fassungen aller Collections physisch; Exit `7` bei Resten, `10` bei einer Sperre. |
| `doctor` | Prüft Store, WAL, Embedder und offene Löschungen. |
| `wal inspect` | Befund je WAL-Segment, rein lesend. |
| `wal repair`, `reembed` | Noch nicht verfügbar, ändern nichts. |
| `mcp` | Startet den MCP-Server; er bereinigt zurückgezogene Daten beim Start und danach stündlich, sobald die halbe Löschfrist (7 Tage) um ist, auch ohne `--allow-write`. Schreiben braucht `--allow-write`, Löschen zusätzlich `--allow-erase`. `SIGTERM` und `SIGINT` beenden ihn nach der laufenden Anfrage mit `close()`. |

`exceptions` mit dem Eintrag `unbekannt` (JSON: `unknown`) ist unvollständig: Ein Beleg kennt seine Ausnahmen nicht. `unchecked_own_keys=true` bei `verify-erased`: Unter der Quelle ist nichts bekannt, aber Dokumente mit eigenem Schlüssel sind so nicht auffindbar; dann den Schlüssel als Quelle prüfen.

`disk_check=sample_clean` heißt: Der Plattenscan fand keine Stichprobe der gelöschten Texte; er belegt nicht jedes Byte.

`--report <DATEI>` (bei `erase` und `delete`) schreibt einen Bericht ohne Quellen und ohne Hashes; `erase` nennt die Position im Aufruf. Findet der Plattenscan nach einer Löschung Reste, ist die Stufe höchstens `purging`.

`--report` und `--proof-out` müssen außerhalb des Datenverzeichnisses liegen und dürfen nicht die Schlüsseldatei sein; geprüft wird vor dem Auftrag. Scheitert das Schreiben danach, steht die Ausgabe trotzdem auf stdout und der Exit-Code ist nie `0`.

`erase`, `delete`, `drop-collection`, `erase-tenant`, `purge` und `verify-erased` legen kein Datenverzeichnis an (Exit `3`, wenn es fehlt). `erase --resume` nimmt nur `--data-dir` und `--json`.

Die Löschprüfung gilt nur für aktive Dateien im Datenverzeichnis, nicht für Sicherungen, Dateisystem-Journale und -Snapshots, SSD-Reserveblöcke, Swap, Core-Dumps oder externe Kopien. `verify-erased` nennt `hardlinked_files` und endet dann mit `7`. Ohne laufenden `mcp`-Server hält die Löschfrist nur, wer `purge` zeitgesteuert startet. Betrieb: [`docs/BETRIEB-LOESCHUNG.md`](../../docs/BETRIEB-LOESCHUNG.md).

## Verschlüsselung

Ohne Schlüsselquelle speichert Contextra im Klartext. `--key-file <PFAD>` (bei jedem Befehl, der den Store öffnet) oder eine der Variablen unten verschlüsselt. Die Datei darf nur für den Eigentümer lesbar sein (`chmod 600`), muss außerhalb des Datenverzeichnisses liegen und mindestens 32 Bytes enthalten. Die Passphrase selbst ist nie ein Argument. Ein Store bleibt, wie er angelegt wurde. Ein neues Datenverzeichnis wird mit Modus `0700` angelegt. Verschlüsselung ist keine Kryptolöschung: Eine Kopie des Datenverzeichnisses bleibt mit dem Schlüssel lesbar.

## Exit-Codes

| Code | Bedeutung |
| --- | --- |
| `0` | Erfolg |
| `1` | Interner Fehler (auch I/O ohne eigene Klasse), abgelaufener Snapshot, nicht verfügbarer Befehl |
| `2` | Eingabe oder Konfiguration ungültig, Aufruf falsch |
| `3` | Nicht gefunden; bei `verify-erased`: über die Quelle ist nichts bekannt |
| `4` | Konflikt, etwa ein zweiter Prozess im Datenverzeichnis |
| `5` | Überlastet, später erneut versuchen |
| `6` | Degradiert (`doctor`: Embedder nicht erreichbar oder Vektoren verloren) |
| `7` | Integrität oder unklarer Ausgang; Reste nach dem Löschen oder Zielstufe von `erase`/`delete`/`purge` nicht erreicht; diese und `verify-erased`: Kopie unter zweitem Dateinamen (Hardlink); `doctor`: Zurückgezogenes über der Löschfrist (7 Tage) oder mit unbekanntem Alter; `verify-erased`: nicht belegt gelöscht oder Bytefolge gefunden bzw. nicht prüfbar; `erase --resume` und `doctor`: offene Löschung oder ausstehende Datei; `erase --resume`: Datei mit Hardlink; `wal inspect`: Befund |
| `8` | Löschnachweis ungültig (`verify-proof`) |
| `9` | Frist überschritten |
| `10` | Richtlinie verletzt, auch bei einer einzelnen Quelle eines Löschauftrags |

Nur `0` ist Erfolg; Skripte behandeln jeden anderen Code als Fehlschlag (`D-230`). Scheitern in einem Löschauftrag mehrere Quellen, gilt `7` vor dem Code der ersten gescheiterten.

## Umgebungsvariablen

Argumente gehen der Umgebung vor.

| Variable | Wirkung |
| --- | --- |
| `CONTEXTRA_DATA_DIR` | Datenverzeichnis ohne `--data-dir` |
| `CONTEXTRA_KEY_FILE` | Schlüsseldatei ohne `--key-file` |
| `CONTEXTRA_PROFILE` | Betriebsprofil ohne `--profile`: `micro`, `edge`, `standard` (Vorgabe), `regulated` |
| `CONTEXTRA_PASSPHRASE` | Passphrase direkt; schließt `CONTEXTRA_KEY_FILE` aus |
| `XDG_DATA_HOME`, `HOME`, `LOCALAPPDATA` | Standardpfad des Datenverzeichnisses je Plattform |
| `CONTEXTRA_LOG`, `RUST_LOG` | Logfilter, Standard `warn`, Ausgabe auf stderr |
| `CONTEXTRA_EMBEDDER`, `CONTEXTRA_EMBEDDING_PROVIDER` | `ollama`, `openai` oder `none` (Standard); die erste hat Vorrang |
| `CONTEXTRA_EMBEDDING_BASE_URL`, `CONTEXTRA_EMBEDDING_MODEL` | Endpunkt und Modell |
| `CONTEXTRA_ALLOW_REMOTE_ENDPOINT` | `1`, `true` oder `yes` erlaubt einen entfernten Endpunkt |
| `CONTEXTRA_MCP_QUARANTINE_POLICY` | Nur `mcp`: `flag_only`, `escalate`, sonst streng |
| `CONTEXTRA_MCP_SECURITY_LOG` | Nur `mcp`: Datei für das Sicherheitsprotokoll |
| `CONTEXTRA_MCP_AUDIT_KEY_FILE` | Nur `mcp`: Schlüsseldatei für den MAC der Dokument-IDs im Audit-Log (Standard `<log>.key`, Rechte `0600`) |
| `CONTEXTRA_MCP_INJECTION_CONFIG`, `CONTEXTRA_MCP_PATTERNS_FILE` | Nur `mcp`: Konfiguration und zusätzliche Muster gegen Prompt-Injection |

## Bauen ohne Office-Formate

`--no-default-features` lässt das Feature `ingest-office` und damit die Parser für PDF, DOCX und E-Mail weg.
