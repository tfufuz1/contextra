# AGENTS.md — `contextra-ports`

> Crate-spezifische Anweisungen. Ergänzen `/AGENTS.md` und `/CLAUDE.md`. Bei Widerspruch gilt die Rangfolge aus `docs/SPEC.md` §2: Norm → `capabilities.toml` → Code am HEAD → Detaildokumente.

| Merkmal | Wert |
| --- | --- |
| Pfad | `crates/contextra-ports` |
| Ring / Klasse | Ring 0 / B |
| Reife (Manifest) | stable |
| Unsafe | nein (Workspace-Lint `unsafe_code = deny`) |
| Interne Abhängigkeiten (Obergrenze, Manifest) | `contextra-types` |
| Features (`Cargo.toml`) | `conformance`, `contract-tests`, `default`, `stage2`, `testkit` |
| Detailspezifikation | – (Verträge: `docs/SPEC.md` §5 und §7 als Kontext) |
| Testbefehl | `cargo test -p contextra-ports --locked` |

## Zweck und Module
`env` (`Clock`, `Rng`, `IdGen`, `MetricsSink`), `fs` (`Vfs`, `VfsFile`, `VfsOpenOptions`), `storage` (`StorageEngine`, `KvPrefixStore`, `BlockCache`), `index` (`VectorIndex`, `TextIndex`, `GraphIndex`), `inference` (`TextEmbeddingEngine`, `EmbeddingProvider`, `Reranker`, `QueryRewriter`), `policy` (`LicenseGate`, `EgressPolicy`, `EgressDecision`), ferner `scanner`, `lifecycle`, `checkpoint`. Features: `conformance`, `contract-tests`, `testkit`, `stage2`.

## Fachliche Schwerpunkte
Object Safety, Async-Trait-Design ohne unnötige Boxing-Kosten, Sealed Traits, Default-Methoden für Erweiterbarkeit, Conformance-Suiten.

## Harte Regeln
- Jede Änderung an einem Trait ist breaking. Vorher den Impact auf alle Implementierer in `store`, `vector`, `text`, `graph`, `checkpoint`, `testkit` und `engine` erfassen.
- Neue Trait-Methoden erhalten Default-Implementierungen, sofern das semantisch verträglich ist.
- Conformance-Suiten erweitern, sobald ein neuer Vertrag entsteht.
- Keine Abhängigkeit auf konkrete Engines (Manifest: nur `types`).

## Verifikation
- `cargo test -p contextra-ports --locked`
- `cargo test -p contextra-ports --features contract-tests --locked`
- `cargo check --workspace --locked`

## Optimierungsfokus
Trait-Objekt-Kosten; Vermeidung unnötiger `Arc`-Klone; klare Lebenszeit-Signaturen; dokumentierte `Send`/`Sync`-Bounds.

## Bekannte Befunde
- Keine am HEAD offen.
