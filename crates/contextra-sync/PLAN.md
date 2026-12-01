# PLAN.md — `contextra-sync` (Implementierungs- & Optimierungsspezifikation)

> Stand: 2026-12-01 · Normative Basis: `docs/SPEC.md` (MSA v3.0, §3.1).

## 1. Schwachstellen- & Optimierungsmatrix
| ID | Komponente | IST-Zustand | Maßnahme | Prio | WP |
|---|---|---|---|---|---|
| **SY-01** | Workspace-Integration | `contextra-store` nutzt noch eigene `src/sync.rs` statt `contextra-sync` | Nach Abschluss der Store-Loom-Erweiterung konsolidieren (Store-Seite) | P2 | `WP-01` |

## 2. Arbeitspakete
### `WP-01` — Loom-Gate & Store-Konsolidierung (Optional, P2)
1. **Ziel:** Sicherstellen, dass `RUSTFLAGS="--cfg loom" cargo check -p contextra-sync` in CI (`docs/SPEC.md` §8.1) mitläuft.
2. **Scope:** CI-Matrix / ggf. `src/lib.rs` bei Bedarf durch `contextra-store`.
3. **Verifikations-Gate:** `cargo test -p contextra-sync --locked` und `RUSTFLAGS="--cfg loom" cargo check -p contextra-sync --locked`.
