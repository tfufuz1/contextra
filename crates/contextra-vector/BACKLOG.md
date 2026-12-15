# Backlog: `contextra-vector`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-vector --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-vector`).
- **Änderungen wirken auf:** `engine`.
- **Neue Kennungen:** `B-350` bis `B-399`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-11a` | P1 | Fuzz-Ziele `fuzz/fuzz_targets/{fuzz_hnsw_persistence,hnsw_insert_search}.rs` nutzen noch den Port `contextra_ports::VectorIndex`: auf die Fassade `contextra_vector::VectorIndex` umstellen. | — | `D-178` | Statisch geprüft |
| `B-45d` | P2 | Suche abbrechbar machen: neuer Aufruf mit `should_stop: &dyn Fn() -> bool`, geprüft alle 256 Kandidaten. Liefert das bis dahin gültige Teilergebnis. Vertrag: Wurzel, `B-45`. | — | `D-186` | Soll |
| `B-44c` | P3 | `src/fixed_hasher.rs` durch `DetMap` ersetzen. | `B-44a` | `D-185` | Soll |
| `B-53e` | P3 | `API.md` ist veraltet: neu schreiben oder entfernen. README nennt das entfernte Feature `ports-compat`. | — | `D-119` | Statisch geprüft |

## Wissen für Änderungen

- Änderungen am Graphaufbau oder an der Quantisierung brauchen einen Recall-Vergleich gegen `benchmarks/contextra-bench/baseline_recall.json`.
- Der Suchpfad ist strikt lesend.
