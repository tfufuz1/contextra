# Backlog: `contextra-ingest`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-ingest --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-ingest`).
- **Änderungen wirken auf:** `engine`, Fassade.
- **Neue Kennungen:** `B-600` bis `B-649`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-601` | P2 | PDF-, DOCX-, RTF-, LaTeX- und E-Mail-Extraktoren hinter optionalem Cargo-Feature `ingest-office` entkoppeln (im CLI standardmäßig an, für schlanke Edge-/Robotik-Builds per `--no-default-features` abwählbar). | — | `D-195`, `D-200` | Soll |
| `B-602` | P2 | Chunker-Größenbegrenzung je Profil (`MAX_RECORD_BYTES`: `256 KiB` Micro, `1 MiB` Edge, `4 MiB` Standard/Regulated) erzwingen, sodass 10-MiB-Rohdokumente (`MAX_INGEST_DOC_BYTES`) verlustfrei in WAL-konforme Chunks zerlegt werden (`D-201`). | `B-100` | `D-201` | Soll |
| `B-603` | P2 | `sections()` hält Codeblöcke und Tabellen nicht ungetrennt (SPEC §6.2), trennt E-Mails einer MBOX nicht und übernimmt von `Message` nur den Betreff (Absender, Empfänger, Datum fehlen im Text). Erweiterungsabhängige Formate RTF, LaTeX, RST, AsciiDoc, EML, MBOX im Produkt nachweisen. | — | SPEC §6.2 | Statisch geprüft |
| `B-604` | P2 | PDF-Restrisiko: `lopdf` legt die Objekte eines Objektstroms vor jeder eigenen Prüfung an; viele Einträge auf denselben Offset vervielfachen den Speicher innerhalb der 16-MiB-Grenze. Vollständige Abhilfe nur durch getrennten Prozess. | — | — | Ungeprüft |
| `B-605` | P3 | Nur von Tests oder Fuzz genutzt: `validate_zip_archive`, `FormatId::extensions`, `detect_reader`, `SafeArchive::list_entries`, `parse_xml`/`XmlElement` (mit `collect_text`). Je Eintrag entfernen samt Tests und Fuzz-Ziel. Ungenutzte Dev-Abhängigkeit `tempfile` entfernen (ändert `Cargo.lock`). | — | — | Statisch geprüft |

## Spezifikationen

### `B-601` & `B-602`: Feature-Schnitt & Profil-Chunk-Limits

- **Zieldateien:** `Cargo.toml`, `src/lib.rs`, `src/chunker.rs`, `src/limits.rs`.
- **Umsetzung:**
  1. `ingest-office` als Feature in `crates/contextra-ingest/Cargo.toml` definieren (`zip`, `quick-xml`, `lopdf`, `mail-parser` optional); `--no-default-features` kompiliert nur Text/Markdown/Beobachtungs-Validierung ohne Office-Parser.
  2. `ChunkLimits::for_profile(profile)` begrenzt jeden erzeugten Chunk hart auf `<= MAX_RECORD_BYTES` des Zielprofils; Überschreitung eines Rohdokuments über `MAX_INGEST_DOC_BYTES = 10 MiB` wird fail-closed mit `ContextraError::InvalidInput` abgelehnt.
- **Tests:** Build-Gate `cargo check -p contextra-ingest --no-default-features --locked`; Chunker-Test mit 9-MiB-Dokument im `Micro`-Profil liefert ausschließlich Chunks `<= 256 KiB`.

## Wissen für Änderungen

- Deterministisch: gleiche Bytes ergeben gleiche Chunks. Änderungen am Chunker ändern die Textindizes bestehender Daten.
- Eingaben sind nicht vertrauenswürdig, jede Grenze braucht einen Test (`tests/angriffe.rs`, nur mit `--all-features`, unter `ISO_MEM=1G`).
- Grenzen greifen vor der Allokation und sind Fehler, keine Warnungen. PDF: je Seite 8 MiB Inhalt und Font-Strom, Objektströme zusammen 16 MiB, alles zusammen `max_decompressed_bytes`. ZIP: Kompressionsverhältnis erst ab 6 MiB je Eintrag.
- Der Objektstrom-Filter in `formats/pdf` setzt voraus, dass `lopdf` ohne Feature `rayon` gebaut wird.
- `lopdf` speichert `ObjStm`-Objekte nicht: Testdateien dafür in den fertigen Bytes umbenennen.
