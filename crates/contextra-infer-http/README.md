# contextra-infer-http

> Beschreibend (Rang 6). Verbindlich sind [`docs/SPEC.md`](../../docs/SPEC.md), [`docs/ENTSCHEIDUNGEN.md`](../../docs/ENTSCHEIDUNGEN.md) und [`capabilities.toml`](../../capabilities.toml). Offene Arbeit steht nur in [`BACKLOG.md`](../../BACKLOG.md).

Autarker REST/HTTP-Adapter für Ollama-Inferenzserver.

Normativitätsklasse: **Klasse A** (Ring 2; SPEC v4.0 §5.1, `capabilities.toml`).

## Zweck

Kommuniziert mit Ollama-Instanzen für Embedding- und LLM-Inferenz, führt Prompt-Formatierung, Contextual-Chunk-Prefixing und Wichtigkeits-Scoring durch.

## Merkmale & Eigenschaften (Klasse A)

- **Schmal:** Ohne Features nur `contextra-ports` als interne Abhängigkeit; Standard sind `client` und `ports-compat`.
- **Feature-Gated I/O:** HTTP-Stack (`reqwest`, `tokio`, `futures`) hinter dem Feature `client` (Standard).
- **Typisierte Fehler:** Einheitliches Fehler-Enum `OllamaError` (`#[non_exhaustive]`).
- **Zero-Panic & Determinismus:** Keine `unwrap()`/`expect()`/`panic!` in Produktionspfaden.
- **Transitional Compat:** Feature `ports-compat` für temporäre Rückwärtskompatibilität zu `contextra-ports` und `contextra-types`.

## Features

| Feature | Zweck |
|---|---|
| `client` | Aktiviert asynchronen HTTP-Client, Embedding-Engine und Netzwerktreiber (`reqwest`, `tokio`). |
| `ports-compat` | Implementiert `contextra-ports`-Traits (`EmbeddingProvider`, `LlmTextGenerator`, etc.) für bestehende Workspace-Konsumenten. |

## Verwendung

### Standalone Export
```bash
python3 tools/ctx.py kontext --crate contextra-infer-http --ebene voll --tests --out target/reports/kontext/contextra-infer-http.md
```

### Minimalbeispiel (mit `client`)
```rust,no_run
#[cfg(feature = "client")]
use contextra_infer_http::{OllamaClient, OllamaConfig};

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    #[cfg(feature = "client")]
    {
        let client = OllamaClient::new("http://localhost:11434");
        let vector = client.embed("nomic-embed-text", "Hello, world!").await?;
        println!("Embedding dimension: {}", vector.len());
    }
    Ok(())
}
```

### Synchrones Prompt-Building (ohne `client`)
```rust
use contextra_infer_http::{build_rag_prompt, xml_escape};

let prompt = build_rag_prompt("System context", "Reference data", "User question");
assert!(prompt.contains("<system>"));
```

## Lizenzen

Lizenziert unter `AGPL-3.0-only OR LicenseRef-Contextra-Commercial`, siehe [`LICENSE`](../../LICENSE) und [`COMMERCIAL.md`](../../COMMERCIAL.md).
EOF
