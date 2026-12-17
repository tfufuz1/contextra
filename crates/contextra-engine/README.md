# contextra-engine

> Beschreibend (Rang 6). Verbindlich sind [`docs/SPEC.md`](../../docs/SPEC.md), [`docs/ENTSCHEIDUNGEN.md`](../../docs/ENTSCHEIDUNGEN.md) und [`capabilities.toml`](../../capabilities.toml). Offene Arbeit steht nur in [`BACKLOG.md`](../../BACKLOG.md).

Verbindet Store, Vektor- und Textindex zu Dokumentoperationen, Suche und Löschung (Ring 3, Klasse C, `#![forbid(unsafe_code)]`). Produkte nutzen nicht dieses Crate, sondern die Fassade `contextra`.

| Modul | Verantwortung |
| --- | --- |
| `engine` | `Engine::open`, Collections anlegen und öffnen, `close` |
| `collection` | `CollectionHandle`: schreiben, suchen, `recall`, löschen, verdichten |
| `commit` | Baut je Dokumentoperation genau einen `submit_commit` |
| `apply` | `EngineApplier`: RAM-Sichten für Sichtbarkeit, Text, Vektoren, Metadaten |
| `search` | Signale parallel ausführen, fusionieren, Treffer einmal laden |
| `packer` | Deterministischer Kontext für `recall` |
| `erasure` | Lesesperre und Löschziele über dem Löschkern des Stores |

## Grenzen

- Abhängig von `types`, `ports`, `store`, `vector`, `text`, `crypto`. Kein `contextra-graph`, kein HTTP.
- Der Kaltstart liest die Datensätze beim Öffnen vollständig ein (`D-184`). Der Index-Cache aus `D-207` ersetzt das (`B-43e`).
- Die Umstellung auf den neuen Store-Kern ist geplant (`B-713`).
- `test-utils` ist ein reiner Testschalter.

## Beispiel

Ein lauffähiges Beispiel steht im README der Fassade [`contextra`](../contextra/README.md).
