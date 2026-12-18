# Backlog: `contextra-testkit`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-testkit --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-testkit`).
- **Änderungen wirken auf:** Tests von `store`, `engine` und anderen (nur `dev-dependencies`).
- **Neue Kennungen:** `B-900` bis `B-949`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-904` | P0 | Deterministisches `CountingAlloc<A: GlobalAlloc>` (`src/counting_alloc.rs`, `snapshot()`, `reset_peak()`) für allokationsgenaue Speichertests (`B-752`, `ps_speicher.rs`) bereitstellen. | — | `D-208` | Soll |
| `B-901` | P1 | Gemeinsamer Absturz-Rahmen für den Store-Kern: `FaultFs` (Kurzschreiben, `EIO`, `ENOSPC`, Sektor-Teilmengen, Umordnung bis zur nächsten Barriere), Simulationsuhr mit Sprüngen, Bestätigungsprotokoll außerhalb des Prüflings. | — | `D-183`, `D-207` | Soll |
| `B-900` | P2 | Erasure-Conformance-Suite (`c1_idempotence` bis `c7_gate_respect`) für neue/wiederhergestellte Layer (`RelationIndex`, `GraphErasure`, `Checkpoints`) sowie Positiv-Kontroll-Test für zweistufiges `verify-erased` bereitstellen. | — | `D-200`, `D-203` | Soll |
| `B-903` | P3 | 3-Backend-Concurrency-Facade (`std` / `contextra_loom` / `contextra_shuttle` mit `compile_error!` gegen Doppelaktivierung, `SHARD_COUNT = 2`, `STRIPES = 4`) für `memtable`, `block_cache`, `actor` und `ViewSlot` sowie Shuttle-PCT-, `Kani ≥ 6` Codec-Proofs, `cargo-mutants ≥ 85 %` und VOPR-DST-Suites ergänzen (Phase 3 / Release 1.1). | `B-901` | `D-208` | Soll |
| `B-53k` | P4 | `API.md` ist veraltet: aus dem Code neu schreiben oder entfernen und auf Rustdoc verweisen. | — | `D-119` | Statisch geprüft |

## Spezifikationen

### `B-900`: `c1`–`c7` Erasure-Conformance & `verify-erased`-Positivkontrolle

- **Umsetzung:** Generischer Conformance-Test-Harness für jede `ErasureLayer` + `LayerScanner`-Implementierung (Idempotenz, Gate-Respekt, Vollständigkeit nach `Purged`, Fehlerausbreitung, Positiv-Kontrolle mit absichtlich zurückgelassenem verschlüsseltem Canary-Datensatz).

## Wissen für Änderungen

- Darf nie in den Release-Abhängigkeitsbaum gelangen.
- Referenzmodelle bleiben einfach und unabhängig vom Produktionscode, sonst prüfen sie sich selbst.
