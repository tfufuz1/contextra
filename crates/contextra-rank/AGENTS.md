# `contextra-rank` — Sync- & Governance-Regeln (`AGENTS.md`)

> **Rev. 9 / `D-77`: Dieses Crate wird aufgelöst und geht in `contextra-engine` auf.** Verbindlicher Plan: `crates/contextra-engine/PLAN.md`. Bis zum Umzug gilt hier nur Fehlerbehebung mit rotem Test.

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`/TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> Ergänzt [`/AGENTS.md`](../../AGENTS.md). Bei Widerspruch gilt strikt [`docs/SPEC.md`](../../docs/SPEC.md) §2: `docs/SPEC.md` → `docs/ENTSCHEIDUNGEN.md` → `capabilities.toml` → Code am `HEAD` → Crate-Doku.

| Merkmal | Wert |
| --- | --- |
| Pfad | `crates/contextra-rank` |
| Ring / Klasse | Ring 0 / `A` |
| Reife (Manifest) | `stable` |
| Unsafe | Verboten (`#![forbid(unsafe_code)]`) |
| Erlaubte interne Deps | `contextra-ports`, `contextra-types` |
| Implementierungsspezifikation (verbindlich, disjunktiv) | [PLAN.md](PLAN.md) *(Sub-Spezifikation aus `docs/SPEC.md` MSA v3.2, `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` & `docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md`)* |
| Testbefehl | `cargo test -p contextra-rank --locked` |

---

## 1. Kontextschonende Lesereihenfolge für Agents

1. `crates/contextra-rank/AGENTS.md` (dieses Dokument)
2. `crates/contextra-rank/STATUS.md` (offene WPs & Handoffs)
3. `crates/contextra-rank/API.md` (Public Surface & Konsumenten)
4. `crates/contextra-rank/SPEC.md` (interne Module & Invarianten)
5. `crates/contextra-rank/PLAN.md` (disjunkte WPs & Gates)
6. Erst danach gezielt betroffene `src/`-Dateien lesen.

---

## 2. Harte Crate-Regeln

- **Reine Berechnung:** Keine I/O, kein `tokio` in `[dependencies]`, keine Systemzeit (`R-3`).
- **Endlichkeit & Determinismus:** Alle Scores werden auf `is_finite()` geprüft; `rrf_fuse` akkumuliert kommutativ in `f64` über sortierte Ränge; Ausgaben sind deterministisch sortiert.
- **Normative RRF-Defaults (`docs/SPEC.md` §8.2):** `k_rrf = 60.0`, `w_vec = 1.0`, `w_text = 0.65`, `w_graph = 0.35`.
- **Monotonie:** `IsotonicCalibrator` bleibt streng monoton; Änderungen an Score-Formeln erfordern handverifizierte Referenz-Unit-Tests.

---

## 3. Synchronisations-Trigger-Matrix

| Änderung im Code | Pflicht-Update |
| --- | --- |
| Änderung an `pub`-Typen, RRF-Defaults, `RankError`, Features, Deps | `API.md` |
| Änderung an internen Modulen, `BoundedTopK`, `ProvenanceBuilder` | `SPEC.md` |
| Abschluss, Split oder Scope-Änderung eines WP / neue Schwachstelle | `PLAN.md` + `STATUS.md` |
| Neue Architekturentscheidung | Neue `DEC-RK-xx` in `SPEC.md` |

---

## 3a. Performance-Regeln (Rev. 7, Erratum `E-43`, `D-39`)

- **IDs im Hot Path sind `DocId` (Copy):** Keine `String`-IDs, keine Hash-Maps und keine Per-Dokument-`Vec`s in Fusionspfaden; Akkumulation per Sort-Merge in **fester Signalreihenfolge** (`Vector → Text → Graph`).
- **Top-k statt Vollsortierung:** Bei `top_k < n` ausschließlich `select_nth_unstable_by` + Sortierung der Top-k.
- **Aufrufer-Puffer:** Fusionsfunktionen nehmen `&mut FusionScratch`/`&mut Vec<_>`; 0 Allokationen im Steady State (per `dhat` belegt).
- **Performance-PRs** enthalten Criterion-Vorher/Nachher (Median, CV) der betroffenen `rank_fusion/*`-Benches.

## 4. Definition of Done (DoD)

Ein PR an `contextra-rank` ist erst fertig, wenn:
1. `cargo fmt --all --check`
2. `cargo clippy -p contextra-rank --all-targets -- -D warnings`
3. `cargo test -p contextra-rank --locked`
4. Alle betroffenen Markdown-Artefakte (`API.md`, `SPEC.md`, `PLAN.md`, `STATUS.md`) synchron aktualisiert sind.
