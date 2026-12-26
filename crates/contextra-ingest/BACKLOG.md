# Backlog: `contextra-ingest`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-ingest --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-ingest`).
- **Änderungen wirken auf:** `engine`, Fassade.
- **Neue Kennungen:** `B-600` bis `B-649`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-606` | P3 | Harte Speichergrenze für PDF im getrennten Prozess: `lopdf` umgeht den Ladefilter, wenn `/Length` in einen Objektstrom verweist. | Bedarf für PDF aus fremder Quelle | `D-220` | Statisch geprüft |
| `B-613` | P3 | `formats/pdf`, Rest: Der Seiteninhalt prüft Flate und LZW auf das Stromende (`stream_end.rs`). Font- und `ToUnicode`-Ströme prüft niemand: abgeschnitten liefern sie falsche oder fehlende Zeichen ohne Meldung. Objektströme fallen nur auf, wenn ein benötigtes Objekt fehlt. | — | — | Statisch geprüft |
| `B-614` | P3 | Bereits eingelesene PDF mit stillem Verlust bleiben unverändert im Bestand (gleicher Hash, `CHUNKER_VERSION` nicht erhöht), und `IngestReport::warnings` nennt unveränderte Quellen nicht erneut. | Bedarf | `B-609` | Statisch geprüft |

## Wissen für Änderungen

- Deterministisch: gleiche Bytes ergeben gleiche Chunks. Änderungen am Chunker ändern die Textindizes bestehender Daten.
- Eingaben sind nicht vertrauenswürdig, jede Grenze braucht einen Test (`tests/angriffe.rs`, nur mit `--all-features`, unter `ISO_MEM=1G`).
- Grenzen greifen vor der Allokation und sind Fehler, keine Warnungen. PDF: je Seite 8 MiB Inhalt und Font-Strom, Objektströme zusammen 16 MiB, alles zusammen `max_decompressed_bytes`. ZIP: Kompressionsverhältnis erst ab 6 MiB je Eintrag.
- Der Objektstrom-Filter in `formats/pdf` setzt voraus, dass `lopdf` ohne Feature `rayon` gebaut wird. Er liest das Verzeichnis wie `lopdf` 0.48 (`object_stream.rs`); bei einem Versionswechsel gegenlesen.
- Jeder Abschnitt hat höchstens `MAX_CHARS` Zeichen und passt damit auch in den kleinsten Datensatz (`MAX_RECORD_BYTES_MICRO`, Compile-Time-Prüfung in `sections.rs`). Rohdokumente enden bei `MAX_INGEST_DOC_BYTES`.
- `lopdf` speichert `ObjStm`-Objekte nicht: Testdateien dafür in den fertigen Bytes umbenennen.
- `lopdf` erkennt in `get_toc` keine Zyklen (`/Next`, doppelte `/Kids`): `outline_fault` prüft vorher; bei einem Versionswechsel die verfolgten Schlüssel gegenlesen.
- Unlesbare Objektströme sind `Corrupt`, weil `lopdf` sie sonst still übergeht.
- UAX 29 trennt vor Kleinbuchstaben nicht; Tests zur Satzteilung brauchen Großbuchstaben.
- PDF-Textverlust ist ein Fehler (`Corrupt`), keine Warnung: `page_content` und `complete_text` prüfen vor `extract_text`, was `lopdf` 0.48 still auslässt (`/Contents`, Syntaxfehler, Text ohne Font). Bei einem Versionswechsel gegen `document.rs:page_content` und `parser_aux.rs` gegenlesen.
- `shares_an_object` weist jede Überlappung von Objektstrom-Einträgen ab (`object_end` zählt nur Klammern, Zeichenketten, Kommentare); erst danach darf `lopdf::ObjectStream` die Objekte zum Vergleich anlegen.
- Punkt 2 des Auftrags (still verschluckte Fehler in DOCX, Markdown, Archiv; toter Code) ist nicht geprüft.

## Abgebrochene Prüfwelle 2026-12-26

Arbeit auf Wunsch des Besitzers abgebrochen. Zweig `wt/prod-ingest` (`469a2a368`, Worktree `../contextra-wt/prod-ingest`), **nicht in `main`**. Code für B-615 bis B-625, B-628 geschrieben (nur rustfmt). Nur zusammen mit CHUNKER_VERSION 4 (Zweig wt/prod-contextra) integrieren.

Nächster Schritt: Zweig auf `main` rebasen, Tests, beide Clippy-Läufe, Zero-Panic-Lauf und Rot-Proben ausführen, erst dann integrieren.

Befunde aus dieser Welle, für `main` offen:

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-615` | P1 | `safe/xml::next_event`: abgeschnittenes XML endet ohne Fehler (stiller Textverlust), CDATA geht verloren, ungültiges UTF-8 und UTF-16 werden still zu Ersatzzeichen. | — | — | Statisch geprüft |
| `B-616` | P1 | `safe/archive`: `has_entry` hält nicht öffenbare Einträge (verschlüsselt, fremde Kompression) für fehlend, DOCX übergeht sie still; jede Suche ist linear, viele Kopfzeilen-Beziehungen ergeben quadratische Laufzeit. | — | — | Statisch geprüft |
| `B-617` | P1 | `formats/docx`: Fußnoten, Kommentare, Kopfzeilen indizieren gelöschten und ausgeblendeten Text; `w:vanish w:val="false"`, Absatzmarken-`vanish` und `rPrChange` blenden sichtbaren Text aus; verschachteltes `w:del` und `w:moveFrom` lecken; Nicht-`w:t`-Text (Zeichnungsmaße) landet im Absatz; fehlende referenzierte Teile ohne Meldung; `Target` wird nicht entescaped. | — | — | Statisch geprüft |
| `B-618` | P1 | `formats/pdf`: Type0-Font ohne lesbares `ToUnicode` fällt in `lopdf` still auf StandardEncoding zurück; `ToUnicode` wird je Seite und Font ohne Budget entpackt und geparst; `/Count` größer als die gefundenen Seiten bleibt unbemerkt; abgeschnittene Objektströme. | — | — | Statisch geprüft |
| `B-619` | P1 | `formats/text/rtf`: `\\author` und andere `\\info`-Felder landen im Fließtext (auch ohne `keep_personal_metadata`); gelöschter Text (`\\deleted`) wird indiziert; `\\plain`, `\\bin`, `\\ansicpg` und Escapes in übersprungenen Gruppen fehlen; abgeschnittene Datei ohne Fehler. | — | — | Statisch geprüft |
| `B-620` | P1 | `formats/text/rst`: viele Rahmenzeilen (`===`) ohne Leerzeile ergeben quadratische Laufzeit; Inhalt unbekannter Direktiven, Text auf der Direktivenzeile, Fußnoten und der Absatz vor `::` gehen still verloren. | — | — | Statisch geprüft |
| `B-621` | P2 | `sections`: Markdown, das mit einer Trennlinie `---` beginnt, verliert alles bis zur nächsten als Front Matter; `# C#` wird zu `C`. | — | — | Statisch geprüft |
| `B-622` | P2 | `formats/text/asciidoc`: Folgezeilen einer Tabellenzelle werden verworfen. | — | — | Statisch geprüft |
| `B-623` | P2 | `formats/text/tex`: Text auf derselben Zeile wie `\\begin`/`\\end` einer Liste oder Tabelle wird verworfen. | — | — | Statisch geprüft |
| `B-624` | P3 | `formats/email/html`: ein Kommentar mit `>` leckt seinen Rest in den Text. | — | — | Statisch geprüft |
| `B-625` | P3 | `formats/text/encoding`: ersetzte oder verworfene Zeichen (UTF-16/32) ohne Warnung; UTF-8-BOM bleibt beim 1252-Fallback im Text. | — | — | Statisch geprüft |
| `B-626` | P3 | `formats/pdf`: `lopdf::extract_text_with_limit` baut je Aufruf den Seitenbaum neu (quadratisch in der Seitenzahl, Grenze 5000) und kennt `q`/`Q` für den Font nicht. | — | — | Statisch geprüft |
| `B-627` | P3 | `registry::extract`: der Panik-Hook schreibt Parsermeldungen, die Dokumentinhalt enthalten können, nach stderr. | — | — | Statisch geprüft |
| `B-628` | P3 | Messung: nur Markdown hat ein Bench-Ziel; PDF, DOCX, RTF, RST, E-Mail fehlen. | — | — | Statisch geprüft |
| `B-629` | P3 | Ausgeblendetes und Nebentexte, die die Richtlinie nicht erfasst: `vanish` aus einer DOCX-Formatvorlage (`formats/docx/styles`), RTF-Gruppen `\\header`/`\\footer` (landen trotz `include_headers_footers = false` im Fließtext). | — | — | Statisch geprüft |
| `B-630` | P3 | `formats/email/eml::process_body_lines`: Nach dem ersten `--` entfällt alles, auch zitierter Verlauf unter der Signatur (wird als Warnung gemeldet). Ob das so bleiben soll, ist offen. | Entscheidung | — | Statisch geprüft |
