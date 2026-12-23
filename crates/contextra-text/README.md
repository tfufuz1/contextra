# contextra-text

> Beschreibend (Rang 6). Verbindlich sind [`docs/SPEC.md`](../../docs/SPEC.md), [`docs/ENTSCHEIDUNGEN.md`](../../docs/ENTSCHEIDUNGEN.md) und [`capabilities.toml`](../../capabilities.toml). Offene Arbeit steht nur in [`BACKLOG.md`](../../BACKLOG.md).

Textanalyse und BM25-Suche, synchron und ohne I/O. Persistenz und Sichtbarkeit liegen beim Aufrufer (`contextra-engine`).

- `analyze` / `analyze_query`: deutscher und englischer Analyzer (Umlautfaltung, Komposita-Zerlegung, Kennungs-Tokens).
- `TextTail` / `SegmentPostings`: Postings als `PostingSource`.
- `search` / `search_stoppable`: erschöpfendes BM25 über die Slots in `allowed`, mit kooperativem Abbruch.
- `encode_text_cache` / `decode_text_cache`: Nutzlast für den `IndexCache`-Port (`B-43e`, noch ohne Aufrufer in der Engine). Enthält die Terme im Klartext; beim Löschen verwerfen.

## Features
- `domain-vocabs` (Default): Fachvokabulare `legal_de` und `medical_de`.

## Neuaufbau

`TextTail::from_frozen` baut den RAM-Tail aus dekodierten Postings neu auf, ohne den Rohtext zu analysieren (`B-26`). Die Daten müssen zur aktuellen `ANALYZER_VERSION` passen.

## Beispiel

```rust
use contextra_text::{analyze, analyze_query, search, Analysis, AnalyzerConfig, Bm25Params};
use contextra_text::{CorpusStats, PostingSource, TextTail, TextTailLimits};

let cfg = AnalyzerConfig::default();
let mut analysis = Analysis::default();
let mut tail = TextTail::new(TextTailLimits::default());
analyze("Volltextsuche in Rust", &cfg, &mut analysis)?;
tail.insert(contextra_types::ChunkSlot(0), &analysis)?;

let allowed = [0u32].into_iter().collect();
let sources: [&dyn PostingSource; 1] = [&tail];
let stats = CorpusStats::over(&allowed, &sources);
let query = analyze_query("Volltextsuche", &cfg)?;
let hits = search(&sources, &query, &allowed, &stats, &Bm25Params::default(), 10)?;
```
