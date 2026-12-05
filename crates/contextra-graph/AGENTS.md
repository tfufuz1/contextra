# AGENTS.md — `contextra-graph`

> Crate-spezifische Sync- & Governance-Regeln. Ergänzen `/AGENTS.md` und `/CLAUDE.md`.
> Norm-Rangfolge (`docs/SPEC.md` §2): `docs/SPEC.md` (MSA v3.2) → `capabilities.toml` → Code am HEAD → `SPEC.md` (Crate).

| Merkmal | Wert |
| --- | --- |
| Pfad / Ring / Klasse / Reife | `crates/contextra-graph` / Ring 0 / A / stable |
| Unsafe | nein (`#![forbid(unsafe_code)]`) |
| Interne Abhängigkeiten (`docs/SPEC.md` §3.1) | `contextra-ports`, `contextra-types` |
| Implementierungsspezifikation (verbindlich, disjunktiv) | [PLAN.md](PLAN.md) *(Sub-Spezifikation aus `docs/SPEC.md` MSA v3.2, `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` & `docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md`)* |
| Testbefehl | `RUSTUP_TOOLCHAIN=stable cargo test -p contextra-graph --locked` |

## 1. Kontextschonende Lesereihenfolge
1. `AGENTS.md` (diese Datei)
2. `STATUS.md` (Board, Locks, Handoffs)
3. `API.md` (nur bei Änderungen an `pub`-Schnittstelle, Features oder Schlüsselformat)
4. `SPEC.md` (nur relevante `DEC-xx`, Lock-Hierarchie §4.1, Schnittstellentabelle §5)
5. `PLAN.md` (nur dein zugewiesenes `WP-xx` + Ownership-Tabelle)
6. Erst danach gezielt `src/`-Dateien per Suche/Line-Range lesen.

## 2. Synchronisations-Trigger-Matrix
| Änderung | Pflicht-Update (im selben PR) |
| --- | --- |
| `pub`-Item, Re-Exports in `lib.rs`, `Cargo.toml` (Features/Deps), Schlüsselformat | `API.md` |
| Interne Module, `pub(crate)`-Signaturen, Locks/Atomics, Invarianten | `SPEC.md` |
| WP-Abschluss, Split, Scope-Änderung oder neue Schwachstelle | `PLAN.md` **und** `STATUS.md` |
| Neue Architekturentscheidung | Neue `DEC-xx` (fortlaufend) in `SPEC.md` §1 |

## 3. Harte Regeln
- **Lock-Hierarchie (`SPEC.md` §4.1):** L1 `write_state` → L2 `cascade_queue` (nie verschachteln; keine Guards über `.await`).
- **Determinismus (`DEC-08`):** Hash-Container nur für Lookups; alle ausgegebenen Reihenfolgen und Tie-Breaks total geordnet (`total_cmp` desc, `EntityId` asc).
- **Snapshot-Invariante (`DEC-03`):** Reader-Snapshot enthält nur committeten Zustand; Zero-Copy-Snapshot-PPR (`R-03a`).
- **Pragmatisches Löschmodell (`D-34`):** Tombstone/Cascade + `compact()`; schlankes `GraphErasure` (`src/erasure.rs`); echte Zähler (`AGENTS.md` Regel 8).
- **Zero-Panic & kein `unsafe`:** `#![forbid(unsafe_code)]`, `unwrap_used`/`expect_used`/`panic`/`indexing_slicing = deny` (die `.expect()` in `cow.rs` stehen nur in `#[cfg(test)]`-Impls).

## 3a. Performance-Regeln (Rev. 7, Erratum `E-43`, `D-45`)

- **Keine `O(N+E)`-Kopie je Mutation:** Schreiber veröffentlichen nur neue `Arc<GraphDelta>`-Wurzeln; `CsrBase` wird ausschließlich bei Kompaktierung (`delta_edges ≥ max(4_096, base_edges / 8)`) neu gebaut.
- **Batch publiziert einmal:** Mehrkanten-Einfügungen erzeugen genau einen Reader-Snapshot.
- **Budget-Gates sind absolut je Kante** (R1) zusätzlich zu den Verhältnisgates.

## 4. Definition of Done (DoD)
1. Code im zugewiesenen `WP`-Scope sauber implementiert.
2. `cargo fmt --all --check`, `cargo clippy -p contextra-graph --all-targets -- -D warnings` und `cargo test -p contextra-graph --locked` (+ `--release` für `R-03c`) grün.
3. Bei `pub`/Port-Änderung: `cargo check --workspace --locked` und `cargo test -p contextra-engine --locked` grün.
4. `API.md`, `SPEC.md`, `PLAN.md` und `STATUS.md` gemäß Trigger-Matrix synchronisiert.
5. Ehrlicher Prüfbericht (ausgeführte vs. nicht ausgeführte Checks).
