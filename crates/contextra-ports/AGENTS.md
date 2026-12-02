# AGENTS.md — `contextra-ports`

> Crate-spezifische Sync- & Governance-Regeln. Ergänzen `/AGENTS.md` und `/CLAUDE.md`. Bei Widerspruch gilt die Rangfolge aus `docs/SPEC.md` §2: Norm (`docs/SPEC.md`) → `docs/ENTSCHEIDUNGEN.md` → `capabilities.toml` → Code am `HEAD` → Crate-Doku.

| Merkmal | Wert |
|---|---|
| Pfad | `crates/contextra-ports` |
| Ring / Klasse | Ring 0 / B |
| Unsafe | verboten (`#![forbid(unsafe_code)]`) |
| Interne Abhängigkeiten | `contextra-types` |
| Features (`Cargo.toml`) | `default = []`, `conformance`, `contract-tests`, `testkit`, `stage2` |
| Implementierungsspezifikation (verbindlich, disjunktiv) | [PLAN.md](PLAN.md) *(Sub-Spezifikation aus `docs/SPEC.md` MSA v3.2, `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` & `docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md`)* |
| Detailspezifikation | `API.md`, `SPEC.md`, `PLAN.md`, `STATUS.md` in diesem Ordner |
| Testbefehl | `cargo test -p contextra-ports --locked` + `--features contract-tests` + `./scripts/verify.sh --workspace` |

## 1. Kontextschonende Lesereihenfolge
1. `AGENTS.md` (diese Datei)
2. `STATUS.md` — aktiver Stand, Locks, Handoffs
3. `API.md` — nur die Abschnitte des berührten Port-Traits
4. `SPEC.md` — referenzierte `DEC-xx`, Modulgraph, Dyn-Safety- & Durability-Verträge
5. `PLAN.md` — nur das eigene `WP-xx` und Verifikations-Gate
6. erst dann gezielt per `rg` / `sed -n` die im WP genannten `src/`-Dateien

## 2. Harte Regeln
- Jede Änderung an einem Trait ist breaking: vorab Impact auf `store`, `vector`, `text`, `graph`, `checkpoint`, `infer-*`, `engine`, `testkit` prüfen.
- Neue Trait-Methoden erhalten semantisch sichere Default-Implementierungen, sofern verträglich.
- Dyn-Kompatibilität (`mod dyn_safety`) muss erhalten bleiben; keine `tokio`-Runtime in `[dependencies]` (Ring 0).
- `#![forbid(unsafe_code)]`, `#![warn(missing_docs)]` und Zero-Panic bleiben strikt aktiv.

## 3. Synchronisations-Trigger-Matrix (im selben PR)
| Auslöser | Pflicht-Update |
|---|---|
| Änderung an `pub`-Traits, Signaturen, `Cargo.toml`, Features oder Workspace-Konsumenten | `API.md` |
| Änderung an Modulen, Verträgen (`Vfs`, `StorageEngine`), `dyn_safety`-Invarianten | `SPEC.md` |
| Beginn, Abschluss, Split oder Scope-Änderung eines WP / neue Schwachstelle | `PLAN.md` + `STATUS.md` |
| Neue Architekturentscheidung | neue `DEC-xx` in `SPEC.md` §1 |

## 3a. Performance-Regeln (Rev. 7, Erratum `E-43`)

- **Neue Port-Methoden sind additiv mit Default-Implementierung**, solange kein Erratum einen Bruch beschließt; Batch-Varianten (`multi_get_at`) definieren Reihenfolge- und `seq`-Semantik exakt wie ihre Einzelvariante.

## 4. Definition of Done (DoD)
- [ ] `cargo test -p contextra-ports --locked`, `cargo test -p contextra-ports --features contract-tests --locked` und `cargo clippy -p contextra-ports --all-targets -- -D warnings` grün.
- [ ] Bei Änderung an Port-Traits: `./scripts/verify.sh --workspace` grün (`AGENTS.md` §5).
- [ ] `API.md`, `SPEC.md`, `PLAN.md`, `STATUS.md` gemäß Matrix §3 synchron aktualisiert.
