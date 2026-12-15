# `contextra-ingest`

> Beschreibend (Rang 6). Verbindlich sind [`docs/SPEC.md`](../../docs/SPEC.md), [`docs/ENTSCHEIDUNGEN.md`](../../docs/ENTSCHEIDUNGEN.md) und [`capabilities.toml`](../../capabilities.toml). Offene Arbeit steht nur in [`BACKLOG.md`](../../BACKLOG.md).

Ring 2. Aus Dateibytes werden deterministisch Chunks: Format erkennen, Text und Struktur extrahieren, kanonisieren, schneiden. Das Crate besitzt den einzigen Chunker des Workspace. Dateisystem, Embedding und Schreiben in den Store gehören nicht hierher.

## Formate (1.0)

| Feature | Formate | Chunk-Strategie |
| --- | --- | --- |
| `fmt-text` (Default) | TXT, Markdown, reStructuredText, AsciiDoc, LaTeX, RTF | `prose` |
| `fmt-docx` | DOCX | `prose` |
| `fmt-pdf` | PDF | `paged` |
| `fmt-email` | EML, MBOX | `email` |

`all-formats` schaltet alle vier ein. Andere Formate werden erkannt (`detect`), aber mit `UnsupportedFormat` abgewiesen.

## Stand

Einziger Aufrufer ist die Fassade `contextra` (`ingest_path`).

## Minimalbeispiel

```rust
use contextra_ingest::chunking::types::DocId;
use contextra_ingest::format::FormatId;
use contextra_ingest::pipeline::{ingest, IngestConfig, IngestRequest};
use contextra_ingest::registry::ExtractorRegistry;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let registry = ExtractorRegistry::with_defaults();
    let req = IngestRequest {
        bytes: "# Bericht\nErster Absatz.".as_bytes(),
        filename: Some("bericht.md"),
        mime: Some("text/markdown"),
        format_override: Some(FormatId::Markdown),
        doc_id: DocId::new(1),
    };
    let output = ingest(&req, &IngestConfig::default(), &registry)?;
    for chunk in output.chunks {
        println!("[{}] {}", chunk.doc_id, chunk.content);
    }
    Ok(())
}
```

## Nicht-Ziele

- Keine Persistenz, kein Embedding, keine Inferenz.
- Kein Nachladen externer Referenzen oder DTDs.
- HTML, MSG, Tabellenkalkulation, Präsentationen, ODF und OLE erst nach 1.0.
