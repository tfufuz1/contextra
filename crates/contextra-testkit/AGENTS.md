# AGENTS.md — `contextra-testkit`

> Crate-spezifische Anweisungen. Ergänzen `/AGENTS.md` und `/CLAUDE.md`. Bei Widerspruch gilt die Rangfolge aus `docs/SPEC.md` §2: Norm → `capabilities.toml` → Code am HEAD → Detaildokumente.

| Merkmal | Wert |
| --- | --- |
| Pfad | `crates/contextra-testkit` |
| Ring / Klasse | Tooling / T |
| Reife (Manifest) | stable |
| Unsafe | nein (Workspace-Lint `unsafe_code = deny`) |
| Interne Abhängigkeiten (Obergrenze, Manifest) | `contextra-ports`, `contextra-types` |
| Features (`Cargo.toml`) | `default`, `erasure-conformance`, `testkit` |
| Detailspezifikation | – (Erasure-Referenz `docs/erasure/13` fehlt im Repo) |
| Testbefehl | `cargo test -p contextra-testkit --locked` |

## Zweck und Module
Mocks, In-Memory-Referenzimplementierungen, Fault- und Crash-VFS (`CrashVfs`), Referenzmodelle für Erasure und Konformitätssuiten für Storage, VFS, Clock, Graph, Vector, Text, Metrics und Erasure-Layer.

## Harte Regeln
- Das Crate steht ausschließlich in `[dev-dependencies]`. Ein Produktions-Dependency darauf ist ein Fehler (INV-EMBED-1; der CI-Job prüft die Feature-Grenze).
- Alle Doubles sind deterministisch: keine Systemzeit, kein Zufall ohne Seed.
- Konformitätssuiten sind die Vertragsprüfung jeder Port-Implementierung. Ändert sich ein Port, ändert sich die Suite im selben Schritt.
- Das Übergangsfeature `erasure-conformance` wird laut Doku in Phase 2 entfernt. Bis dahin keine neuen Abhängigkeiten darauf.
- In-Memory-Implementierungen bilden die echte Semantik ab. Abweichungen sind dokumentiert und getestet (`in_memory_doubles.rs`).

## Verifikation
- `cargo test -p contextra-testkit --locked`
- `cargo test -p contextra-testkit --test conformance_selftest --locked`
- Loom-Modelle wie im CI-Schritt „Loom-Modelle“ (`.github/workflows/erasure-gates.yml`): `cargo test -p contextra-testkit --locked --release --test loom_erasure`

## Optimierungsfokus
Schnelle In-Memory-Doubles; geringe Testlaufzeit durch gezielte Seeds und reduzierte Fuzzing-Dauer in Standardläufen.

## Bekannte Befunde
- **E-DOC-04 (offen):** `tests/invariant_coverage.rs` schlägt am HEAD fehl. Die Datei `docs/erasure/13-contextra-testkit.md` fehlt (`invariant_coverage.rs:18,121`). Den Pfad nicht auf eine andere Datei umbiegen; die Quelle bereitstellen oder den Test begründet markieren.
- **E-DOC-03:** Die Erasure-Quellen unter `docs/erasure/` fehlen im Repo.
