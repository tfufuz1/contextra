# AGENTS.md — `contextra-infer-ollama`

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> Crate-spezifische Sync- & Governance-Regeln. Ergänzen Root-`AGENTS.md`.
> Norm-Rangfolge (`docs/SPEC.md` §2): `docs/SPEC.md` (MSA v3.2) → `docs/ENTSCHEIDUNGEN.md` → `capabilities.toml` → Code am HEAD → `SPEC.md` (Crate).

| Merkmal | Wert |
|---|---|
| Pfad / Ring / Klasse | `crates/contextra-infer-ollama` / Ring 2 / Klasse A |
| Unsafe | nein (`#![forbid(unsafe_code)]`) |
| Interne Abhängigkeiten (Soll, `docs/SPEC.md` §3.1) | `contextra-ports` (opt. `ports-compat`), `contextra-types` (opt. `ports-compat`) |
| Implementierungsspezifikation (verbindlich, disjunktiv) | [PLAN.md](PLAN.md) *(Sub-Spezifikation aus `docs/SPEC.md` MSA v3.2, `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` & `docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md`)* |
| Testbefehl | `cargo test -p contextra-infer-ollama --all-features --locked` |

## 1. Kontextschonende Lesereihenfolge
1. `AGENTS.md` (diese Datei)
2. `STATUS.md` (aktuelle Blocker, WP-Status)
3. `API.md` (nur bei Änderungen an `pub`-Schnittstelle, Features oder `ports-compat`)
4. `SPEC.md` (nur relevante `DEC-xx`, Policy-/CircuitBreaker-Invarianten)
5. `PLAN.md` (nur zugewiesenes `WP-xx` + Scope-Grenzen)
6. Erst danach gezielt relevante `src/`-Dateien per Suche/Line-Range lesen.

## 2. Synchronisations-Trigger-Matrix
| Änderung | Pflicht-Update (im selben PR) |
|---|---|
| `pub`-API, Re-Exports in `lib.rs`, `Cargo.toml` (Features/Deps), Workspace-Importe | `API.md` |
| Interne Module, `EndpointPolicy`/`CircuitBreaker`-Logik, Locks/Invarianten | `SPEC.md` |
| WP-Abschluss, Split, Scope-Änderung oder neue Schwachstelle | `PLAN.md` **und** `STATUS.md` |
| Neue Architekturentscheidung | Neue `DEC-xx` (fortlaufend) in `SPEC.md` §1 |

## 3. Harte Regeln
- **Egress- & Prompt-Sicherheit:** Jeder HTTP-Call läuft über `OllamaClient` (`EndpointPolicy` + `PayloadGate` + `CircuitBreaker`); Prompts escapen untrusted Text mit `xml_escape`; 4xx-Fehler werden niemals retried.
- **Kein Lock über `.await`:** `parking_lot::Mutex` (`CircuitBreaker::state`, `OllamaEmbedder::observed_dimension`) nur für synchrone Nanosekunden-Updates halten.
- **Offline-Testbarkeit:** Unit-/Contract-Tests dürfen weder laufenden Ollama-Daemon noch Netzwerkzugriff voraussetzen.
- **Zero-Panic / Zero-Unsafe:** `#![forbid(unsafe_code)]`, `#![deny(dead_code)]`, Workspace-Lints (`unwrap_used`/`expect_used`/`panic`/`indexing_slicing = deny`).

## 4. Definition of Done (DoD)
Ein Task/PR gilt erst als abgeschlossen, wenn **alle** Punkte erfüllt sind:
1. Code im zugewiesenen `WP`-Scope sauber implementiert.
2. `cargo fmt --all --check`, `cargo clippy -p contextra-infer-ollama --all-targets --all-features -- -D warnings` sowie `cargo test -p contextra-infer-ollama --no-default-features --locked` und `--all-features --locked` grün.
3. Bei `pub`/Feature-Änderung: `cargo check -p contextra-mcp --all-features --locked` (ab `F0.2`) grün.
4. `API.md`, `SPEC.md`, `PLAN.md` und `STATUS.md` gemäß Trigger-Matrix synchronisiert.
