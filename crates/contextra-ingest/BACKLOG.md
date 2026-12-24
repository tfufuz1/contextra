# Backlog: `contextra-ingest`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-ingest --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-ingest`).
- **Änderungen wirken auf:** `engine`, Fassade.
- **Neue Kennungen:** `B-600` bis `B-649`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-606` | P3 | Harte Speichergrenze für PDF im getrennten Prozess: `lopdf` umgeht den Ladefilter, wenn `/Length` in einen Objektstrom verweist. | Bedarf für PDF aus fremder Quelle | `D-220` | Statisch geprüft |
| `B-609` | P2 | Fassade reicht `DocumentIr::warnings` als `IngestReport::warnings` durch (`contextra/src/ingest.rs`, Test `ps_ingest::warnungen_der_extraktion_stehen_im_bericht`): Code liegt uncommittet im Arbeitsbaum, nicht übersetzt. Offen: `cargo test -p contextra --test ps_ingest`, Rot-Probe, Clippy, Commit. CLI-Ausgabe siehe `contextra-cli`. | Freigabe für Cargo in der Fassade | — | Ungeprüft |
| `B-613` | P2 | `formats/pdf`: Ein abgeschnittener oder defekter Flate-Seiteninhalt (`lopdf` `object.rs:decompress_zlib`, ebenso LZW) liefert Teilausgabe ohne Fehler. Endet sie an einer Operatorgrenze, fehlt Text ohne Meldung. Braucht eine eigene Prüfung des Stroms (etwa `flate2` als direkte Abhängigkeit). Auch Objektströme und Font-Ströme betroffen. | — | — | Statisch geprüft |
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
