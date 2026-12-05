# AGENTS.md — `contextra-sync`

> **Rev. 9 / `D-77`: Dieses Crate wird aufgelöst und geht in `contextra-store` auf.** Verbindlicher Plan: `crates/contextra-store/PLAN.md`. Bis zum Umzug gilt hier nur Fehlerbehebung mit rotem Test.

> Crate-spezifische Sync- & Governance-Regeln. Ergänzen `/AGENTS.md` und `/CLAUDE.md`.
> Norm-Rangfolge (`docs/SPEC.md` §2): `docs/SPEC.md` (MSA v3.2) → `capabilities.toml` → Code am HEAD → `SPEC.md` (Crate).

| Merkmal | Wert |
| --- | --- |
| Pfad / Ring / Klasse / Reife | `crates/contextra-sync` / Ring 0 / A / beta |
| Unsafe | nein (`#![forbid(unsafe_code)]`) |
| Interne Abhängigkeiten (`docs/SPEC.md` §3.1) | keine (`may_depend_on = []`) |
| Implementierungsspezifikation (verbindlich, disjunktiv) | [PLAN.md](PLAN.md) *(Sub-Spezifikation aus `docs/SPEC.md` MSA v3.2, `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` & `docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md`)* |
| Testbefehl | `RUSTUP_TOOLCHAIN=stable cargo test -p contextra-sync --locked` |

## 1. Kontextschonende Lesereihenfolge
1. `AGENTS.md` → 2. `STATUS.md` → 3. `API.md` → 4. `SPEC.md` → 5. [PLAN.md](PLAN.md) (verbindliche Implementierungsspezifikation mit disjunktem WP-Scope) → 6. `src/lib.rs`.

## 2. Synchronisations-Trigger-Matrix
| Änderung | Pflicht-Update (im selben PR) |
| --- | --- |
| Neuer Re-Export / Primitiv / `Cargo.toml` | `API.md` |
| Loom-Wrapper-Verhalten / `DEC-xx` | `SPEC.md` |
| WP-Status | `PLAN.md` **und** `STATUS.md` |

## 3. Harte Regeln
- `#![forbid(unsafe_code)]`; keine internen Workspace-Abhängigkeiten.
- Jeder neue Re-Export braucht ein identisches `cfg(contextra_loom)`-Gegenstück ohne Poisoning.

## 4. Definition of Done (DoD)
1. `cargo fmt --all --check`, `cargo clippy -p contextra-sync --all-targets -- -D warnings`, `cargo test -p contextra-sync --locked` und `RUSTFLAGS="--cfg contextra_loom" cargo check -p contextra-sync --locked` grün.
2. Alle 5 Markdown-Dateien synchronisiert.
