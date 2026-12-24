# Backlog: `contextra-ingest`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-ingest --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-ingest`).
- **Änderungen wirken auf:** `engine`, Fassade.
- **Neue Kennungen:** `B-600` bis `B-649`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-606` | P3 | Harte Speichergrenze für PDF im getrennten Prozess: `lopdf` umgeht den Ladefilter, wenn `/Length` in einen Objektstrom verweist. | Bedarf für PDF aus fremder Quelle | `D-220` | Statisch geprüft |
| `B-608` | P2 | `formats/pdf`: `lopdf` verwirft still Objektstrom-Einträge mit Offset außerhalb des Stroms oder unlesbarem Objekt; `get_page_content_with_limit` überspringt nicht auflösbare `/Contents`-Verweise. Text fehlt dann ohne Warnung. | — | — | Statisch geprüft |
| `B-609` | P2 | Fassade verwirft `DocumentIr::warnings` (`contextra/src/ingest.rs:run`, `IngestReport`): Eine fehlgeschlagene PDF-Seite (`formats/pdf`, nur `FeatureLimited`) oder ein übersprungener Anhang bleibt für den Aufrufer unsichtbar. Bis das behoben ist, muss Inhaltsverlust ein Fehler sein, keine Warnung. Wirkt auf `contextra`, CLI, MCP. | — | — | Statisch geprüft |
| `B-610` | P2 | `formats/pdf`: `extract_text_with_limit` dekodiert Seiteninhalt nachsichtig (`Content::decode`), alles hinter dem ersten Syntaxfehler fehlt ohne Meldung. `Content::decode_strict` ist öffentlich. | — | — | Statisch geprüft |
| `B-611` | P2 | `formats/pdf`: `Tj`/`TJ`/`'`/`"` ohne auflösbaren Font (`get_page_fonts` übergeht fehlende Verweise) wird in `lopdf` `parser_aux.rs` nur per `warn!` verworfen, die Seite gilt als gelesen. | — | — | Statisch geprüft |
| `B-612` | P3 | `formats/pdf`: Objektstrom-Einträge an verschiedenen Offsets innerhalb desselben Objekts (verschachtelte Arrays, Klammern in Zeichenketten) passieren `shares_an_object`; `lopdf` legt je Eintrag ein großes Objekt an (bis quadratischer Speicher). | — | — | Vermutung |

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
- Ansatz für `B-608` (noch nicht begonnen), Stellen in `lopdf` 0.48: (a) `object_stream.rs` verwirft Paare mit Offset hinter dem Ende, nur Leerraum oder unlesbarem Objekt; `charge_object_stream` kann nach den Grenzprüfungen `lopdf::ObjectStream::new_with_limit` (öffentlich) aufrufen und die Zahl der Objekte mit den verschiedenen Nummern im Verzeichnis vergleichen, zudem `/N` größer als die Paarzahl ablehnen. (b) `document.rs:page_content` überspringt nicht auflösbare oder stromlose `/Contents` und hängt bei Dekodierfehlern die Rohbytes an; `/Filter []` ergibt leere Ausgabe. (c) `object.rs:decompress_zlib` liefert bei defektem Flate-Strom Teilausgabe ohne Fehler.
- Punkt 2 des Auftrags (still verschluckte Fehler in DOCX, Markdown, Archiv; toter Code) ist nicht geprüft.
