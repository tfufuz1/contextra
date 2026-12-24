# contextra

> Ring 4, Klasse C: Fassade und Composition Root (`D-141`).
>
> Beschreibend (Rang 6). Verbindlich sind [`docs/SPEC.md`](../../docs/SPEC.md), [`docs/ENTSCHEIDUNGEN.md`](../../docs/ENTSCHEIDUNGEN.md) und [`capabilities.toml`](../../capabilities.toml). Offene Arbeit steht nur in [`BACKLOG.md`](../../BACKLOG.md).

`contextra` ist die öffentliche Rust-Bibliothek für die lokale Contextra-Wissensschicht:

- **Öffnen & Konfiguration:** `ContextraBuilder` (`builder`) und `open` prüfen Pfad/Passphrase, initialisieren optional den HTTP-Embedding-Provider (`contextra-infer-http`, Feature `http-embeddings`) und öffnen die Engine.
- **Einlesen (`D-160`):** `ingest_path` liest TXT, Markdown, PDF und DOCX idempotent über BLAKE3 ein, ersetzt geänderte Quellen und zieht entfernte Quellen zurück.
- **Suche:** `search_text` sucht rein lexikalisch oder hybrid mit Vektor-Embeddings (`degraded`, wenn der Provider vorübergehend ausfällt).
- **Löschung & Nachweis (`D-158`):** `delete_source`, `erase_batch` und `purge` unterscheiden weiches Retire von physischem `Purged`; die Gesamtstufe ist `None`, sobald eine Quelle scheitert. `DiskCheck` meldet getrennt davon, ob der Plattenscan sauber (`Clean`), mit Resten (`Residue`) oder nicht prüfbar (`NotPossible`) war. `Clean` ist eine Stichprobe (`sample_clean`), keine Vollabdeckung. `verify_erased` prüft Löschbeleg und Bestand einer Quelle, ohne Beleg ist sie „unbekannt“; `scan_bytes` sucht nur eine Bytefolge und sagt keine Löschung zu. Angenommene Löschungen werden fortgesetzt, solange ein Prozess den Store geöffnet hat (`resume_erasures`, `doctor`). Die Löschfrist für ausgeblendete Quellen hält nur, wer `PurgeSchedule::run_if_due` regelmäßig aufruft.
- **Nicht vorhanden:** Kryptolöschung, signierter Löschbeleg, Legal Hold, Löschung ganzer Collections. Grenzen und Betreiberpflichten: [`docs/BETRIEB-LOESCHUNG.md`](../../docs/BETRIEB-LOESCHUNG.md).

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
