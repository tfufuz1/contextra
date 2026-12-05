# AGENTS.md — `contextra-vector`

> Crate-spezifische Sync- & Governance-Regeln. Ergänzen `/AGENTS.md` und `/CLAUDE.md`.
> Norm-Rangfolge (`docs/SPEC.md` §2): `docs/SPEC.md` (MSA v3.2) → `capabilities.toml` → Code am HEAD → `SPEC.md` (Crate).

| Merkmal | Wert |
| --- | --- |
| Pfad / Ring / Klasse / Reife | `crates/contextra-vector` / Ring 0 / A / beta |
| Unsafe | nein (`#![forbid(unsafe_code)]`) |
| Interne Abhängigkeiten (`docs/SPEC.md` §3.1) | `contextra-mvcc`, `contextra-ports`, `contextra-simd`, `contextra-sys`, `contextra-types` |
| Implementierungsspezifikation (verbindlich, disjunktiv) | [PLAN.md](PLAN.md) *(Sub-Spezifikation aus `docs/SPEC.md` MSA v3.2, `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` & `docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md`)* |
| Testbefehl | `RUSTUP_TOOLCHAIN=stable cargo test -p contextra-vector --locked` |

## 1. Kontextschonende Lesereihenfolge
1. `AGENTS.md` → 2. `/TASKS.md` → 3. `API.md` → 4. `SPEC.md` → 5. [PLAN.md](PLAN.md) (verbindliche, disjunkte Implementierungsspezifikation) → 6. gezielt `src/`-Dateien.

## 2. Synchronisations-Trigger-Matrix
| Änderung | Pflicht-Update (im selben PR) |
| --- | --- |
| `pub`-API, Features, `HnswHeader`-Format, `Cargo.toml` | `API.md` |
| Interne Module, Locks, Invarianten, `DEC-xx` | `SPEC.md` |
| WP-Status, neue Schwachstelle | `PLAN.md` **und** `/TASKS.md` |

## 3. Harte Regeln
- **INV-HNSW-SLOT-1 & INV-VEC-ZEROIZE-1:** Slots werden erst nach Rebuild wiederverwendet; gelöschte Vektoren werden sofort genullt.
- **VETO-F02:** `partial-index-rebuild` darf nicht Default werden bis `test_partial_rebuild_recall_regression` > 30 Tage stabil grün ist.
- **Recall-Gate (`AGENTS.md` Regel 6):** Änderungen an Graph-Konstruktion oder Quantisierung erfordern Recall-Messung gegen `benchmarks/contextra-bench/baseline_recall.json`.
- **Zero-Panic & kein `unsafe`:** `#![forbid(unsafe_code)]`, `unwrap_used`/`expect_used`/`panic`/`indexing_slicing = deny`.

## 3a. Performance-Regeln (Rev. 7, Erratum `E-43`, `D-43`)

- **Suchpfad strikt lesend:** Keine Write-Locks, keine Graph-Mutation (`try_relink_pruned_neighbors`) und keine blockierende Telemetrie in `search*`; Telemetrie nur gesampelt über `try_write()`.
- **0 Allokationen je Suche im Steady State:** thread-lokaler `SearchScratch` (Epoch-`VisitedSet`, Heaps, Nachbar-Puffer).
- **SQ8 wird immer exakt nachbewertet** (Top-`max(2·k, ef)`).
- **Recall-Gates nur auf repräsentativen Daten** (geclustert + L2-normiert bzw. Repo-Korpus, `D-38`); gleichverteilte Zufallsvektoren sind Diagnose, nie Abnahme.
- **Validierung an der Grenze:** Query-Vektoren werden einmal pro Suche, gespeicherte Vektoren einmal beim Insert auf Endlichkeit geprüft; innerhalb der Traversierung ausschließlich `*_trusted`-Kernels.

## 4. Definition of Done (DoD)
1. `cargo fmt --all --check`, `cargo clippy -p contextra-vector --all-targets -- -D warnings`, `cargo test -p contextra-vector --locked` (+ `--all-features`) grün.
2. Keine Recall-Regression; `API.md`, `SPEC.md`, `PLAN.md`, `STATUS.md` synchronisiert.
