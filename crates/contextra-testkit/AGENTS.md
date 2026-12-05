# `contextra-testkit` — Sync- & Governance-Regeln (`AGENTS.md`)

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`/TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> Ergänzt [`/AGENTS.md`](../../AGENTS.md). Bei Widerspruch gilt strikt [`docs/SPEC.md`](../../docs/SPEC.md) §2: `docs/SPEC.md` → `docs/ENTSCHEIDUNGEN.md` → `capabilities.toml` → Code am `HEAD` → Crate-Doku.

| Merkmal | Wert |
| --- | --- |
| Pfad | `crates/contextra-testkit` |
| Ring / Klasse | Tooling / `T` |
| Unsafe | Verboten (`#![forbid(unsafe_code)]`) |
| Erlaubte interne Deps | `contextra-ports` (`feature = "testkit"`), `contextra-types` |
| Implementierungsspezifikation (verbindlich, disjunktiv) | [PLAN.md](PLAN.md) *(Sub-Spezifikation aus `docs/SPEC.md` MSA v3.2, `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` & `docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md`)* |
| Testbefehl | `cargo test -p contextra-testkit --locked` |

---

## 1. Kontextschonende Lesereihenfolge für Agents

1. `crates/contextra-testkit/AGENTS.md` (dieses Dokument)
2. `crates/contextra-testkit/STATUS.md` (offene WPs & Blocker)
3. `crates/contextra-testkit/API.md` (nur bei Änderungen an Public Surface / Konsumenten)
4. `crates/contextra-testkit/SPEC.md` (interne Module, Zustandsmaschinen, Locks)
5. `crates/contextra-testkit/PLAN.md` (exakter WP-Scope)
6. Erst danach gezielt die im WP genannten `src/`-Dateien per `rg` / `read_file` mit Zeilenbereich lesen.

---

## 2. Harte Crate-Regeln

- **INV-EMBED-1:** `contextra-testkit` steht **ausschließlich** in `[dev-dependencies]` anderer Crates, niemals in `[dependencies]`.
- **Determinismus (`R-3`):** Keine Systemzeit, kein ungeseedeter Zufall, keine `HashMap`/`HashSet` in Doubles oder Konformitätssuiten.
- **Port-Synchronität:** Ändert sich ein Port-Trait in `contextra-ports`, müssen das zugehörige `InMemory*`-Double und `conformance::*` im selben PR angepasst werden.
- **Schlanker Löschkern (`D-34` Rev. 6):** `erasure_model`, `erasure_mocks`, `canary`, `conformance::erasure_layer` und `tests/loom_erasure.rs` bleiben erhalten und testen in `F1.2` gegen die realen Layer (`TextErasure`, `HnswErasure`, `GraphErasure`, `StoreErasureKernel`). `CrashVfs` wird unabhängig vom Feature `erasure-conformance` verfügbar gemacht.

---

## 3. Synchronisations-Trigger-Matrix

| Änderung im Code | Pflicht-Update |
| --- | --- |
| Änderung an `pub`-Typen, Re-Exports, Feature-Flags, `Cargo.toml`-Deps | `API.md` |
| Änderung an internen Modulen, Lock-Verhalten, Staging-/Crash-Semantik | `SPEC.md` |
| Abschluss, Split oder Scope-Änderung eines WP / neuer Befund | `PLAN.md` + `STATUS.md` |
| Neue Architekturentscheidung im Crate | Neue `DEC-TK-xx` in `SPEC.md` |

---

## 4. Definition of Done (DoD)

Ein PR an `contextra-testkit` ist erst fertig, wenn:
1. `cargo fmt --all --check`
2. `cargo clippy -p contextra-testkit --all-targets -- -D warnings`
3. `cargo test -p contextra-testkit --locked`
4. Alle betroffenen Markdown-Artefakte (`API.md`, `SPEC.md`, `PLAN.md`, `STATUS.md`) synchron aktualisiert sind.
