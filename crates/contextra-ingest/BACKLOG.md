# Backlog: `contextra-ingest`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-ingest --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-ingest`).
- **Änderungen wirken auf:** `engine`, Fassade.
- **Neue Kennungen:** `B-600` bis `B-649`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-605` | P3 | Ungenutzte Dev-Abhängigkeit `tempfile` entfernen (ändert `Cargo.lock`, deshalb Koordinator). | Koordinator | — | Verifiziert (`rg`) |
| `B-606` | P3 | Harte Speichergrenze für PDF im getrennten Prozess: `lopdf` umgeht den Ladefilter, wenn `/Length` in einen Objektstrom verweist. | Bedarf für PDF aus fremder Quelle | `D-220` | Statisch geprüft |
| `B-608` | P2 | `formats/pdf`: `lopdf` verwirft still Objektstrom-Einträge mit Offset außerhalb des Stroms oder unlesbarem Objekt; `get_page_content_with_limit` überspringt nicht auflösbare `/Contents`-Verweise. Text fehlt dann ohne Warnung. | — | — | Statisch geprüft (`lopdf` 0.48 `object_stream.rs`, `document.rs:page_content`) |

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
