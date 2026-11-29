# AGENTS.md — `contextra-graph`

> Crate-spezifische Anweisungen. Ergänzen `/AGENTS.md` und `/CLAUDE.md`. Bei Widerspruch gilt die Rangfolge aus `docs/SPEC.md` §2: Norm → `capabilities.toml` → Code am HEAD → Detaildokumente.

| Merkmal | Wert |
| --- | --- |
| Pfad | `crates/contextra-graph` |
| Ring / Klasse | Ring 0 / A |
| Reife (Manifest) | stable |
| Unsafe | nein (Workspace-Lint `unsafe_code = deny`) |
| Interne Abhängigkeiten (Obergrenze, Manifest) | `contextra-ports`, `contextra-types` |
| Features (`Cargo.toml`) | `apprh-diffusion`, `default`, `docid-128`, `edge-reinforcement-learning`, `experimental-graph`, `graph-connectivity-health`, `k-path-diffusion`, `physio-percolation`, `ports-compat`, `ppr-forward-push`, `types-compat` |
| Detailspezifikation | `docs/contextra-graph-spezifikation.md` |
| Testbefehl | `cargo test -p contextra-graph --locked` |

## Zweck und Module
`csr`, `ppr` und `ppr_stream`, `apprh`, `path_rag` (`KPathDiffusion`), `hyperedge`, `hyperedge_suggest`, `community`, `session_dag` (`SessionBranchTree`), `edge_reinforcement`, `entity_extraction`, `cascade`, `percolation`, `provenance`, `purger`.

## Harte Regeln
- **Lock-Hierarchie in `SessionBranchTree`:** `nodes` muss vor `edges` oder `active_head` gesperrt werden. Abweichungen führen zu Deadlocks und sind verboten.
- Keine Sperren über `.await`-Punkte.
- Determinismus: `BTreeMap` und `BTreeSet` statt `HashMap`; Clock und RNG werden injiziert.
- Experimentelle Pfade stehen hinter Features (`experimental-graph`, `ppr-forward-push`, `k-path-diffusion`, `apprh-diffusion`). Änderungen am Default-Verhalten brauchen Feature-Matrix-Tests.
- Das Alias-Feature `physio-percolation` bleibt bis zur Migration bestehen, wird aber nicht erweitert.

## Verifikation
- `cargo test -p contextra-graph --locked`
- `cargo test -p contextra-graph --all-features --locked`
- `cargo bench -p contextra-graph` (`benches/`)
- PPR-Änderungen: Ergebnisse gegen eine Referenzimplementierung vergleichen.

## Optimierungsfokus
Speicherarme CSR-Updates; Restpuffer für Kantenänderungen; Konvergenztoleranz von PPR; Vermeidung von Allokationen in Traversierungen.

## Bekannte Befunde
- Keine am HEAD offen.
