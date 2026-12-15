# contextra

> Ring 4, Klasse C: Fassade und Composition Root (`D-141`).
>
> Beschreibend (Rang 6). Verbindlich sind [`docs/SPEC.md`](../../docs/SPEC.md), [`docs/ENTSCHEIDUNGEN.md`](../../docs/ENTSCHEIDUNGEN.md) und [`capabilities.toml`](../../capabilities.toml). Offene Arbeit steht nur in [`BACKLOG.md`](../../BACKLOG.md).

`contextra` ist die öffentliche Rust-Bibliothek für die lokale Contextra-Wissensschicht:

- **Öffnen & Konfiguration:** `ContextraBuilder` (`builder`) und `open` prüfen Pfad/Passphrase, initialisieren optional den HTTP-Embedding-Provider (`contextra-infer-http`, Feature `http-embeddings`) und öffnen die Engine.
- **Einlesen (`D-160`):** `ingest_path` liest TXT, Markdown, PDF und DOCX idempotent über BLAKE3 ein, ersetzt geänderte Quellen und zieht entfernte Quellen zurück.
- **Suche:** `search_text` sucht rein lexikalisch oder hybrid mit Vektor-Embeddings (`degraded`, wenn der Provider vorübergehend ausfällt).
- **Löschung & Nachweis (`D-158`):** `delete_source`, `purge` und `verify_erased` unterscheiden weiches Retire von physischem `Purged` und melden über `DiskCheck` ehrlich, ob der Plattenscan sauber (`Clean`), mit Resten (`Residue`) oder nicht prüfbar (`NotPossible`) war.

## Beispiel

```rust,no_run
# async fn run() -> Result<(), contextra::ContextraError> {
let db = contextra::open("./meine_db").await?;
let name = contextra::CollectionName::try_new("notizen".to_string())?;
let _report = db.ingest_path(&name, "./dokumente").await?;
let hits = db.search_text(&name, "Kündigungsfrist", 5).await?;
assert!(hits.hits.len() <= 5);
db.close().await
# }
```

## Features

- `http-embeddings` *(Standard)*: HTTP-Embedding-Provider über `contextra-infer-http`.
