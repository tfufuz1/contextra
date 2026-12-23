# `contextra-ingest`

> Beschreibend (Rang 6). Verbindlich sind [`docs/SPEC.md`](../../docs/SPEC.md), [`docs/ENTSCHEIDUNGEN.md`](../../docs/ENTSCHEIDUNGEN.md) und [`capabilities.toml`](../../capabilities.toml). Offene Arbeit steht nur in [`BACKLOG.md`](../../BACKLOG.md).

Ring 2. Aus Dateibytes werden deterministisch Abschnitte: Format erkennen, Text und Struktur extrahieren, schneiden (`sections`). Das Crate besitzt den einzigen Chunker des Workspace. Dateisystem, Embedding und Schreiben in den Store gehören nicht hierher.

## Formate (1.0)

| Feature | Formate |
| --- | --- |
| immer | TXT, Markdown, reStructuredText, AsciiDoc |
| `ingest-office` (Default) | PDF, DOCX, EML, MBOX, RTF, LaTeX |

`fmt-docx`, `fmt-pdf` und `fmt-email` lassen sich einzeln wählen; `ingest-office` enthält alle drei und RTF sowie LaTeX. Andere Formate werden erkannt (`detect`), aber mit `UnsupportedFormat` abgewiesen.

## Stand

Einziger Aufrufer ist die Fassade `contextra` (`ingest_path`).

## Minimalbeispiel

```rust
use contextra_ingest::formats::text::markdown::parse_markdown;
use contextra_ingest::sections::sections;

fn main() {
    let ir = parse_markdown("# Bericht\n\nErster Absatz.");
    for section in sections(&ir) {
        println!("[{}] {}", section.heading_path.join(" > "), section.text);
    }
}
```

## Nicht-Ziele

- Keine Persistenz, kein Embedding, keine Inferenz.
- Kein Nachladen externer Referenzen oder DTDs.
- HTML, MSG, Tabellenkalkulation, Präsentationen, ODF und OLE erst nach 1.0.
