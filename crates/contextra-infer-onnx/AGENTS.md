# AGENTS.md — `contextra-infer-onnx`

> Crate-spezifische Sync- & Governance-Regeln. Ergänzen Root-`AGENTS.md`.
> Norm-Rangfolge (`docs/SPEC.md` §2): `docs/SPEC.md` (MSA v3.2) → `docs/ENTSCHEIDUNGEN.md` → `capabilities.toml` → Code am HEAD → `SPEC.md` (Crate).

| Merkmal | Wert |
|---|---|
| Pfad / Ring / Klasse | `crates/contextra-infer-onnx` / Ring 2 / Klasse A |
| Unsafe | nein (`#![forbid(unsafe_code)]`, `#![deny(missing_docs)]`) |
| Interne Abhängigkeiten (Soll, `docs/SPEC.md` §3.1) | `contextra-ports` (opt. `ports-compat`), `contextra-types` (opt. `ports-compat`) |
| Implementierungsspezifikation (verbindlich, disjunktiv) | [PLAN.md](PLAN.md) *(Sub-Spezifikation aus `docs/SPEC.md` MSA v3.2, `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` & `docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md`)* |
| Testbefehl | `cargo test -p contextra-infer-onnx --no-default-features --locked` |

## 1. Kontextschonende Lesereihenfolge
1. `AGENTS.md` (diese Datei)
2. `STATUS.md` (aktuelle Blocker, WP-Status)
3. `API.md` (nur bei Änderungen an `pub`-Schnittstelle, Features oder `ports-compat`)
4. `SPEC.md` (nur relevante `DEC-xx`, Session-/Validierungs-Invarianten)
5. `PLAN.md` (nur zugewiesenes `WP-xx` + Scope-Grenzen)
6. Erst danach gezielt relevante `src/`-Dateien per Suche/Line-Range lesen.

## 2. Synchronisations-Trigger-Matrix
| Änderung | Pflicht-Update (im selben PR) |
|---|---|
| `pub`-API, Re-Exports in `lib.rs`, `Cargo.toml` (Features/Deps), Workspace-Importe | `API.md` |
| Interne Module, `EmbedderConfig`/`RerankerConfig`-Validierung, Session-Locking | `SPEC.md` |
| WP-Abschluss, Split, Scope-Änderung oder neue Schwachstelle | `PLAN.md` **und** `STATUS.md` |
| Neue Architekturentscheidung | Neue `DEC-xx` (fortlaufend) in `SPEC.md` §1 |

## 3. Harte Regeln
- **Pure-Rust-Default:** `default = []` darf niemals `ort` oder native C/C++-Abhängigkeiten aktivieren; ohne `feature = "onnx"` bleiben `FakeEmbedder`/`FakeReranker` vollständig testbar.
- **Kein `tokio` im Produktionspfad:** Inferenz bleibt synchron; Async-Aufrufer nutzen `spawn_blocking`.
- **Modell-Integrität & Pfadsicherheit:** `ModelHash` vor Session-Bau prüfen; `verify_path_safety` darf keine Pfad-Ausbrüche zulassen.
- **Zero-Panic / Zero-Unsafe / Docs:** `#![forbid(unsafe_code)]`, `#![deny(missing_docs)]`, Workspace-Lints (`unwrap_used`/`expect_used`/`panic`/`indexing_slicing = deny`).

## 4. Definition of Done (DoD)
Ein Task/PR gilt erst als abgeschlossen, wenn **alle** Punkte erfüllt sind:
1. Code im zugewiesenen `WP`-Scope sauber implementiert.
2. `cargo fmt --all --check`, `cargo clippy -p contextra-infer-onnx --all-targets -- -D warnings` und `cargo test -p contextra-infer-onnx --no-default-features --locked` grün (sowie `--features onnx` in CI/Host-Umgebung mit `ort`).
3. `API.md`, `SPEC.md`, `PLAN.md` und `STATUS.md` gemäß Trigger-Matrix synchronisiert.
