# AGENTS.md — `contextra-types`

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`/TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> Crate-spezifische Sync- & Governance-Regeln. Ergänzen `/AGENTS.md` und `/CLAUDE.md`. Bei Widerspruch gilt die Rangfolge aus `docs/SPEC.md` §2: Norm (`docs/SPEC.md`) → `docs/ENTSCHEIDUNGEN.md` → `capabilities.toml` → Code am `HEAD` → Crate-Doku.

| Merkmal | Wert |
|---|---|
| Pfad | `crates/contextra-types` |
| Ring / Klasse | Ring 0 / B |
| Unsafe | verboten (`#![forbid(unsafe_code)]`) |
| Interne Abhängigkeiten | keine (`may_depend_on = []`) |
| Features (`Cargo.toml`) | `default = []`, `docid-128`, `auto-extraction-opt-out` |
| Implementierungsspezifikation (verbindlich, disjunktiv) | [PLAN.md](PLAN.md) *(Sub-Spezifikation aus `docs/SPEC.md` MSA v3.2, `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` & `docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md`)* |
| Detailspezifikation | `API.md`, `SPEC.md`, `PLAN.md`, `STATUS.md` in diesem Ordner |
| Testbefehl | `cargo test -p contextra-types --locked` + `--features docid-128` + `./scripts/verify.sh --workspace` |

## 1. Kontextschonende Lesereihenfolge
1. `AGENTS.md` (diese Datei)
2. `STATUS.md` — aktiver Stand, Locks, Handoffs
3. `API.md` — nur die Abschnitte der berührten Oberfläche
4. `SPEC.md` — referenzierte `DEC-xx`, Modulgraph, Invarianten
5. `PLAN.md` — nur das eigene `WP-xx` und Verifikations-Gate
6. erst dann gezielt per `rg` / `sed -n` die im WP genannten `src/`-Dateien

## 2. Harte Regeln
- Keine `tokio`-Runtime, keine Systemzeit (`SystemTime::now()`), kein Thread-RNG, keine I/O, keine internen Workspace-Abhängigkeiten.
- `#![forbid(unsafe_code)]` und Zero-Panic (`unwrap`/`expect`/`panic!`/`[]` verboten in Produktionscode).
- `ContextraError`: neue Varianten ausschließlich am Ende anhängen (`#[non_exhaustive]`); Zielgröße `size_of::<ContextraError>() <= 24` (`DEC-01`).
- Beide Varianten von `docid-128` müssen kompilieren und testen (`--no-default-features` und `--features docid-128`).
- `bincode` darf nach `WP-02` (`F1.3`) nicht mehr verwendet werden.

## 3. Synchronisations-Trigger-Matrix (im selben PR)
| Auslöser | Pflicht-Update |
|---|---|
| Änderung an `pub`-API / `Cargo.toml` / Features / `ContextraError`-Varianten | `API.md` |
| Änderung an internen Modulen, Invarianten (`INV-TENANT-1`, `TxId`), `pub(crate)`-Schnittstellen | `SPEC.md` |
| Beginn, Abschluss, Split oder Scope-Änderung eines WP / neue Schwachstelle | `PLAN.md` + `STATUS.md` |
| Neue Architekturentscheidung | neue `DEC-xx` in `SPEC.md` §1 |

## 4. Definition of Done (DoD)
- [ ] Beide Feature-Modi (`default` und `docid-128`) grün getestet + `cargo clippy -p contextra-types --all-targets -- -D warnings` grün.
- [ ] Bei Änderung an `contextra-types`-Typen: `./scripts/verify.sh --workspace` grün (`AGENTS.md` §5).
- [ ] `API.md`, `SPEC.md`, `PLAN.md`, `STATUS.md` gemäß Matrix §3 synchron aktualisiert.
