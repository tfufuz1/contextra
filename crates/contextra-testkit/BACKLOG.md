# Backlog: `contextra-testkit`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-testkit --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-testkit`).
- **Änderungen wirken auf:** Tests von `store`, `engine` und anderen (nur `dev-dependencies`).
- **Neue Kennungen:** `B-900` bis `B-949`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-900` | P2 | Erasure-Conformance-Suite (`c1_idempotence` bis `c7_gate_respect`) für neue/wiederhergestellte Layer (`RelationIndex`, `GraphErasure`, `Checkpoints`) sowie Positiv-Kontroll-Test für zweistufiges `verify-erased` bereitstellen. | — | `D-200`, `D-203` | Soll |
| `B-53k` | P4 | `API.md` ist veraltet: aus dem Code neu schreiben oder entfernen und auf Rustdoc verweisen. | — | `D-119` | Statisch geprüft |
| `B-902` | P0 | Loom-Hygiene: echte Attrappe `tests/loom_erasure.rs` entfernen und Regex in `tools/bench/bench_all.py` korrigieren, damit `loom__store` nicht wegen `struct FsModel` als Attrappe fehlklassifiziert wird. | — | `D-208` | Verifiziert |
| `B-901` | P1 | Gemeinsamer Absturz-Rahmen für den Store-Kern: `FaultFs` (Kurzschreiben, `EIO`, `ENOSPC`, Sektor-Teilmengen, Umordnung bis zur nächsten Barriere), Simulationsuhr mit Sprüngen, Bestätigungsprotokoll außerhalb des Prüflings. | — | `D-183`, `D-207` | Soll |
| `B-903` | P2 | 3-Backend-Concurrency-Facade (`std` / `loom` / `shuttle`) für `memtable`, `block_cache`, `actor` und `ViewSlot` aufbauen sowie Shuttle-PCT-, Kani-Codec-Proofs und VOPR-DST-Suites ergänzen. | `B-901`, `B-902` | `D-208` | Soll |

## Spezifikationen

### `B-900`: `c1`–`c7` Erasure-Conformance & `verify-erased`-Positivkontrolle

- **Umsetzung:** Generischer Conformance-Test-Harness für jede `ErasureLayer` + `LayerScanner`-Implementierung (Idempotenz, Gate-Respekt, Vollständigkeit nach `Purged`, Fehlerausbreitung, Positiv-Kontrolle mit absichtlich zurückgelassenem verschlüsseltem Canary-Datensatz).

## Wissen für Änderungen

- Darf nie in den Release-Abhängigkeitsbaum gelangen.
- Referenzmodelle bleiben einfach und unabhängig vom Produktionscode, sonst prüfen sie sich selbst.
