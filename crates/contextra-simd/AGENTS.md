# AGENTS.md — `contextra-simd`

> Crate-spezifische Sync- & Governance-Regeln. Ergänzen `/AGENTS.md` und `/CLAUDE.md`.
> Norm-Rangfolge (`docs/SPEC.md` §2): `docs/SPEC.md` (MSA v3.2) → `docs/ENTSCHEIDUNGEN.md` → `capabilities.toml` → Code am HEAD → `SPEC.md` (Crate).

| Merkmal | Wert |
| --- | --- |
| Pfad / Ring / Klasse / Reife | `crates/contextra-simd` / Ring 0 / A / beta |
| Unsafe | **Erlaubte Insel** (`R-2`; jeder Block/jede `unsafe fn` mit `// SAFETY:`) |
| Interne Abhängigkeiten (`docs/SPEC.md` §3.1) | `contextra-types` (optional über `types-compat`) |
| Features (`Cargo.toml`) | `default = ["std"]`, `std`, `simd-avx512`, `types-compat`, `serde` |
| Implementierungsspezifikation (verbindlich, disjunktiv) | [PLAN.md](PLAN.md) *(Sub-Spezifikation aus `docs/SPEC.md` MSA v3.2, `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` & `docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md`)* |
| Testbefehl | `cargo test -p contextra-simd --locked` (Fallback: `RUSTUP_TOOLCHAIN=stable`) |

## 1. Kontextschonende Lesereihenfolge
1. `AGENTS.md` (diese Datei)
2. `STATUS.md` (Live-Board, Blocker, Handoffs)
3. `API.md` (nur bei Änderungen an `pub`-API, Features oder `KernelTable`-Sichtbarkeit)
4. `SPEC.md` (nur relevante `DEC-xx`, Safety-Invarianten §4, Schnittstellentabelle §5)
5. `PLAN.md` (nur dein zugewiesenes `WP-xx` + Disjunktheitstabelle)
6. Erst danach gezielt `src/`-Dateien per `rg` / Line-Range lesen.

## 2. Synchronisations-Trigger-Matrix
| Änderung | Pflicht-Update (im selben PR) |
| --- | --- |
| `pub`-Item, `lib.rs`-Re-Exports, `Cargo.toml` (Features/Deps) | `API.md` |
| Interne Kernels, `KernelTable`-Sichtbarkeit, `// SAFETY:`-Invarianten, Fused-NaN-Logik | `SPEC.md` |
| WP-Abschluss, Split, Scope-Änderung oder neue Schwachstelle | `PLAN.md` **und** `STATUS.md` |
| Neue Architekturentscheidung | Neue `DEC-xx` (fortlaufend) in `SPEC.md` §1 |

## 3. Harte Regeln
- **Unsafe-Insel (`R-2`):** `#![deny(unsafe_op_in_unsafe_fn)]` bleibt aktiv; `#![allow(clippy::missing_safety_doc, unused_unsafe)]` in `src/lib.rs:28-29` wird entfernt (`WP-01`). Jeder `unsafe`-Block und jede `unsafe fn` dokumentiert `// SAFETY:` (CPU-Feature-Garantie + Slice-Längen-Vorbedingung).
- **Skalar-Referenz:** `kernels/scalar.rs` ist 100 % safe (`#![forbid(unsafe_code)]`-fähig) und die normative Wahrheit für alle Differential- und Miri-Tests (`§8.1`).
- **Integrierte NaN/Inf-Prüfung (`§7.3`, `§8.3`):** `compute_distance` (untrusted) fusioniert `all_finite` in die Distanz-Schleife und hält `compute_distance <= 1,2x simd_auto`.
- **Zero-Panic:** Keine `unwrap`/`expect`/`panic!`/Slice-Indexierung `[]` in `src/` (Längenfehler liefern `Err(SimdError::InvalidInput)`).

## 3a. Performance-Regeln (Rev. 7, Erratum `E-43`)

- **Validierung an der Grenze, nicht je Distanzpaar:** Aufrufer im Hot Path nutzen `*_trusted`; die fusionierte untrusted API ist für externe Eingaben.
- **`INV-SIMD-FUSED-2`:** Endlichkeit auf Roh-Akkumulatoren **vor** `min`/`max`/`clamp` prüfen (NaN-Maskierung durch `f32::min` verhindern).

## 4. Definition of Done (DoD)
1. Code im zugewiesenen `WP`-Scope sauber implementiert.
2. `cargo fmt --all --check`, `cargo clippy -p contextra-simd --all-targets -- -D warnings`, `cargo test -p contextra-simd --locked` und `cargo test -p contextra-simd --all-features --locked` grün.
3. Bei `pub`- oder Distanz-Änderung: `cargo test -p contextra-vector --locked` grün + `cargo bench -p contextra-simd` ohne Regression (> 1,2× Schwelle).
4. `API.md`, `SPEC.md`, `PLAN.md` und `STATUS.md` gemäß Trigger-Matrix synchronisiert.
5. Ehrlicher Prüfbericht (ausgeführte vs. nicht ausgeführte Checks).
