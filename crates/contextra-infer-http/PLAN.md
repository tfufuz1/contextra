# PLAN — `contextra-infer-http`

> Rev. 9 · Stand 2026-12-05 · HEAD `ad9f3cd99` · Ring 2/A
> Norm: `docs/SPEC.md` §8.6; `D-48`. Alte Fassung: `git show ad9f3cd99:crates/contextra-infer-http/PLAN.md`.

## Auftrag

Embedding und Rerank über Ollama- und OpenAI-kompatible HTTP-Endpunkte. Das Crate ist ein Adapter auf `EmbeddingProvider`/`Reranker` und speichert nichts.

## Invarianten

- **IH-1** Loopback ist Standard (`127.0.0.1`, `::1`, Unix-Socket). Fremde Hosts sind nur explizit erlaubt, sonst `EndpointNotAllowed`, auch ohne Feature `client`.
- **IH-2** `embed_batch`: begrenzte Parallelität (Default 4), Timeout über `Clock`, Retry nur bei idempotenten Fehlern, Ausgabe in Eingabereihenfolge.
- **IH-3** Das Modell-Fingerprint geht in die Quittung (`D-75`); ein Wechsel erzwingt `reembed`.
- **IH-4** Kontext-Präfix ist standardmäßig aus, bis die Eval einen Gewinn zeigt.

## Arbeit

| ID | Inhalt | Gate |
| --- | --- | --- |
| `WP-01` | Workspace-Integration, `futures-util`/`tokio` regulär, `capabilities.toml` | `verify.sh -p contextra-infer-http`, `tests/arch` |
| `WP-04` | `OllamaEmbedder` `ports-compat` + Concurrency (IH-2) | Mock-HTTP-Server, kein echtes Ollama in CI |
| `WP-03` | `EndpointPolicy` ohne `client`-Feature (IH-1) | Nicht-Loopback ⇒ `Err` |
| `WP-02` | `ContextraError`-Sync (`R-6`) | nach `types` `WP-03` |
| `F0.2-OA` | OpenAI-Dialekt auch für Rerank | Mock-Test |
| Hygiene | `client/core.rs` nach Verantwortung teilen | Clippy 0 |
