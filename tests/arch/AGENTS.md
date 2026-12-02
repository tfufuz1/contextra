# AGENTS.md — `contextra-arch-tests`

> Crate-spezifische Governance. Ergänzt `/AGENTS.md` und `/CLAUDE.md`.
> Norm-Rangfolge (`docs/SPEC.md` §2): `docs/SPEC.md` (MSA v3.2) → `docs/ENTSCHEIDUNGEN.md` → `capabilities.toml` → Code am `HEAD` → Crate-Doku.

| Merkmal | Wert |
| --- | --- |
| Pfad / Ring / Klasse / Reife | `tests/arch` / Tooling / T / stable |
| Unsafe | nein (`Workspace-Lint unsafe_code = deny`) |
| Interne Abhängigkeiten (`docs/SPEC.md` §3.1) | keine (nur extern `toml`) |
| Implementierungsspezifikation (verbindlich, disjunktiv) | [PLAN.md](PLAN.md) *(Sub-Spezifikation aus `docs/SPEC.md` MSA v3.2, `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` & `docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md`)* |
| Testbefehl | `RUSTUP_TOOLCHAIN=stable cargo test -p contextra-arch-tests --locked` |

## 1. Kontextschonende Lesereihenfolge
1. `AGENTS.md` (diese Datei)
2. `PLAN.md` (verbindliche, disjunkte Implementierungsspezifikation für `WP-ARCH-01` / `WP-ARCH-02`)
3. `src/lib.rs` und `tests/arch.rs` gezielt per Line-Range.

## 2. Harte Regeln
- **Einzige Wahrheitsquelle für Ring- & Unsafe-Grenzen:** `docs/SPEC.md` §3.1 und `capabilities.toml` (keine versteckten Sonderregeln oder dauerhaften `ALLOWLIST`-Ausnahmen).
- **Synchronität (`AGENTS.md` Regel 2):** Jede Änderung an internen Crate-Abhängigkeiten oder Ring-Mitgliedern aktualisiert im selben PR `capabilities.toml`, `docs/SPEC.md` §3.1 und `tests/arch/src/lib.rs`.
- **Zero-Panic & kein `unsafe`:** Produktions- und Prüfpfade vermeiden `unwrap`/`expect`/`panic!` gemäß Workspace-Lints.

## 3. Definition of Done (DoD)
1. `cargo fmt --all --check`, `cargo clippy -p contextra-arch-tests --all-targets -- -D warnings` und `cargo test -p contextra-arch-tests --locked` grün.
2. `PLAN.md` nach Abschluss eines `WP` synchronisiert.
