# AGENTS.md — `contextra`

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> Crate-spezifische Governance. Ergänzt `/AGENTS.md`. Bei Widerspruch gilt `docs/SPEC.md` §2: `docs/SPEC.md` (MSA v3.2) → `docs/ENTSCHEIDUNGEN.md` → `capabilities.toml` → Code am `HEAD` → Crate-Doku.

| Merkmal | Wert |
|---|---|
| Pfad | `crates/contextra` |
| Ring / Klasse / Reife | Ring 4 / C / `stable` |
| Unsafe | verboten (`#![forbid(unsafe_code)]`) |
| Interne Abhängigkeiten (SOLL `docs/SPEC.md` §3.1) | `contextra-engine` *(IST noch `contextra-db` bis `F3.1`)*, `contextra-ports`, `contextra-types` |
| Features (`Cargo.toml`) | `default = ["embedded"]`, `embedded = []` |
| Konsumenten | `contextra-mcp`, `contextra-bench`, `contextra-dev` (Dogfooding, `docs/SPEC.md` §8.8) |
| Implementierungsspezifikation (verbindlich, disjunktiv) | [PLAN.md](PLAN.md) *(Sub-Spezifikation aus `docs/SPEC.md` MSA v3.2, `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` & `docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md`)* |
| Testbefehl | `cargo test -p contextra --locked` |

## 1. Kontextschonende Lesereihenfolge
1. `AGENTS.md` (diese Datei)
2. `STATUS.md` (Board & offene Blocker)
3. `API.md` (Public Surface, `<= 20 pub fn`, Konsumenten)
4. `SPEC.md` (`DEC-01`..`DEC-06`, Modulgrenzen)
5. `PLAN.md` (nur das eigene `WP` + Dateibesitz-Tabelle)
6. Erst dann gezielt `src/`-Dateien aus dem Scope des `WP`.

## 2. Harte Regeln
- **Fassaden-Disziplin (Ring 4):** Maximal `20 pub fn` in `src/lib.rs`; **keine** direkte Abhängigkeit auf Ring-0/1-Crates (`store`, `vector`, `text`, `graph`, `sys`, `crypto`, `mvcc`).
- **Zero-Panic & Determinismus (`R-1`, `R-3`):** Keine `unwrap`/`expect`/`panic!`/`indexing_slicing` in Produktionscode; kein `Uuid::new_v4()`; kein `std::collections::HashSet`/`HashMap`.
- **Fail-Closed Builder:** Ungültige Konfigurationen (leere Passphrase, `dimension == 0`) schlagen beim `build()` fehl, niemals still beim ersten Schreibzugriff.
- **Ehrliche Löschung & Tenant-Default (`D-34` Rev. 6, `D-37`):** Keine Lizenzgates, keine `PerformanceProfile`/`CollectionProfile`/`DeploymentTier`, kein `ErasureProfile::Regulated` / `CheckpointTaintPolicy` neu einführen (`WP-01`). `Erase*`-Fassaden-APIs bleiben erhalten; `DurabilityMode` ausschließlich aus `contextra_types`.
- **Chunker-Grenze (`D-32`):** `src/chunker.rs` bleibt ≤ 300 LOC und frei von schweren Parser-Dependencies.

## 3. Synchronisations-Trigger-Matrix (Pflicht im selben PR)
| Änderung | Pflicht-Update |
|---|---|
| `pub`-Symbol, `Cargo.toml` (Deps/Features), Konsumenten (`contextra-mcp`, `contextra-bench`) | `API.md` (§2–§4) |
| Interne Module, Boot-/Builder-Ablauf, `DEC-xx` | `SPEC.md` (§1–§5) |
| Start, Abschluss, Split oder Scope-Änderung eines `WP`; neue Schwachstelle | `PLAN.md` (§1–§3) **und** `STATUS.md` (§2, §3) |
| Änderung außerhalb des Crates (`capabilities.toml`, `docs/SPEC.md`) | Erratum in `docs/SPEC.md` Anhang A + Handoff in `STATUS.md` |

## 4. Definition of Done (DoD)
1. `cargo fmt --all --check`, `cargo clippy -p contextra --all-targets -- -D warnings`, `cargo test -p contextra --all-features --locked` und `cargo doc -p contextra --no-deps` grün.
2. `<= 20 pub fn` in `src/lib.rs` eingehalten.
3. `API.md`, `SPEC.md`, `PLAN.md`, `STATUS.md` und `AGENTS.md` synchron aktualisiert.
