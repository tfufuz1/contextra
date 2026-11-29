# AGENTS.md — `contextra-types`

> Crate-spezifische Anweisungen. Ergänzen `/AGENTS.md` und `/CLAUDE.md`. Bei Widerspruch gilt die Rangfolge aus `docs/SPEC.md` §2: Norm → `capabilities.toml` → Code am HEAD → Detaildokumente.

| Merkmal | Wert |
| --- | --- |
| Pfad | `crates/contextra-types` |
| Ring / Klasse | Ring 0 / B |
| Reife (Manifest) | stable |
| Unsafe | nein (Workspace-Lint `unsafe_code = deny`) |
| Interne Abhängigkeiten (Obergrenze, Manifest) | – (keine internen Abhängigkeiten) |
| Features (`Cargo.toml`) | `auto-extraction-opt-out`, `default`, `docid-128` |
| Detailspezifikation | – |
| Testbefehl | `cargo test -p contextra-types --locked` |

## Zweck und Module
`DocId` (u64; Feature `docid-128` für u128), `TxId`, `TenantId`, Token-Budgets, Filter, Tags und der Fehlerbaum `ContextraError`.

## Fachliche Schwerpunkte
Newtype-Design, typsichere IDs, Wire-Kompatibilität über serde und bincode, semver-bewusste API-Evolution, Property-Tests mit proptest.

## Harte Regeln
- Keine Systemzeit, kein Thread-RNG, keine I/O. `#![forbid(unsafe_code)]` bleibt bestehen. Keine internen Abhängigkeiten.
- Jede Änderung an Serialisierungsformaten ist ein Kompatibilitätsereignis. Vorher Round-Trip-Tests und Altdaten-Fixtures prüfen.
- Beide Varianten von `docid-128` müssen kompilieren und getestet werden: `cargo test -p contextra-types --locked` und `cargo test -p contextra-types --features docid-128 --locked`.
- Fehler bleiben typisiert, keine String-Fehler.
- Vor jeder Änderung die Auswirkungen auf Downstream-Crates abschätzen und mit `cargo check --workspace --locked` verifizieren.

## Verifikation
- Siehe oben; zusätzlich `cargo check --workspace --locked`.

## Optimierungsfokus
Kleine Typen; `#[must_use]`, wo sinnvoll; keine Heap-Allokation in Hot-Path-Typen; `const fn`, wo möglich.

## Bekannte Befunde
- **E-DOC-09 (offen):** Feature `auto-extraction-opt-out` ist in `types` und in `engine` deklariert. Prüfen, ob es in `types` gehört.
