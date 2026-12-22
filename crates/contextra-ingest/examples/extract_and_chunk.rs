//! Beispiel: Autarke Dokumenten-Extraktion und strukturbewusstes Chunking
//!
//! Demonstriert die Verwendung von `contextra-ingest` als eigenständiger, isolierter
//! Baukasten ohne Datenbank, Engine oder externe Laufzeitabhängigkeiten.

use contextra_ingest::formats::text::markdown::parse_markdown;
use contextra_ingest::sections::sections;

fn main() {
    let sample_markdown = r#"# Einführung in Contextra
Contextra ist eine hochgradig modulare RAG- und Wissensspeicher-Bibliothek.

## Baukasten-Architektur
Jede Komponente ist ein autarker Baustein, der strengen Entkopplungsmustern folgt.
Abhängigkeiten zeigen stets nur nach unten.

### Chunking
Das Chunking erfolgt strukturbewusst unter Berücksichtigung von Dokumenthierarchien.
"#;

    let found = sections(&parse_markdown(sample_markdown));
    println!("Abschnitte: {}", found.len());
    for (i, section) in found.iter().enumerate() {
        println!("--- Abschnitt {} ---", i + 1);
        println!("  Pfad: {}", section.heading_path.join(" > "));
        println!("  Text: {:?}", section.text);
    }
}
