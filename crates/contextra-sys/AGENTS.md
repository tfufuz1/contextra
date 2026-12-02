# AGENTS.md — `contextra-sys`

> Crate-spezifische Governance. Ergänzt `/AGENTS.md`. Bei Widerspruch gilt `docs/SPEC.md` §2: `docs/SPEC.md` → `docs/ENTSCHEIDUNGEN.md` → `capabilities.toml` → Code am `HEAD` → Crate-Doku.

| Merkmal | Wert |
|---|---|
| Pfad | `crates/contextra-sys` |
| Ring / Klasse / Status | Ring 0 / A / **stable** (`unsafe_island = true`) |
| Unsafe | **Erlaubt (Insel)** — `#![deny(unsafe_op_in_unsafe_fn)]`, `// SAFETY:` Pflicht |
| Erlaubte interne Abhängigkeiten | **Keine** (`may_depend_on = []` in `capabilities.toml`) |
| Implementierungsspezifikation (verbindlich, disjunktiv) | [PLAN.md](PLAN.md) *(Sub-Spezifikation aus `docs/SPEC.md` MSA v3.2, `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` & `docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md`)* |
| Testbefehl | `cargo test -p contextra-sys --locked` |

## 1. Kontextschonende Lesereihenfolge
1. `AGENTS.md` (diese Datei)
2. `STATUS.md` (aktuelles Board & Blocker)
3. `API.md` (öffentliche sichere Surface, Deprecations `D-30` & Konsumenten)
4. `SPEC.md` (`DEC-01`..`DEC-06`, `INV-SYS-FSYNC-1`, Durability-Barrieren)
5. `PLAN.md` (`WP-01`..`WP-03` mit exaktem File-Scope)
6. Erst danach gezielt betroffene `src/`-Dateien per `rg`/`read_file` lesen.

## 2. Harte Regeln
- **`// SAFETY:`-Pflicht (`DEC-01`):** Jeder `unsafe`-Block trägt unmittelbar darüber einen präzisen `// SAFETY:`-Kommentar mit der exakten Invariante. Die öffentliche API bleibt 100 % sicher.
- **`INV-SYS-FSYNC-1` (`DEC-03`):** Fehlgeschlagene `fsync`/`fdatasync`/`F_FULLFSYNC`/`FlushFileBuffers`-Aufrufe vergiften `DurableFile` permanent; nur `EINTR` darf wiederholt werden.
- **Keine internen Workspace-Imports (`DEC-02`):** `contextra-sys` darf niemals von anderen `contextra-*`-Crates abhängen.
- **Cross-Platform-Kompilierbarkeit:** `cfg(unix)`, `cfg(windows)` und macOS-Pfade sauber halten; keine geheimen/sensiblen Daten in Logs oder Fehlermeldungen.
- **Fault-Injection-Hygiene:** Test-/Fault-Injection-Hooks dürfen niemals in Release-Binaries aktiv sein (`tools/check_release_without_fault_code.sh`).

## 3. Synchronisations-Trigger-Matrix
| Änderung | Pflicht-Update |
|---|---|
| Änderung an `pub`-API, `Error`-Varianten, Features (`fault-injection`) oder `Cargo.toml` | `API.md` (§2, §3) + `SPEC.md` (falls Invarianten betroffen) |
| Änderung an `unsafe`-Blöcken, FFI-Pfaden, `DurableFile`/`DirLock`-Invarianten oder neue `DEC-xx` | `SPEC.md` (§1–§5) |
| Start, Abschluss, Split oder Scope-Änderung eines WP / neue Schwachstelle | `PLAN.md` + `STATUS.md` (§2 Board, §3 Handoff) |

## 3a. Performance-Regeln (Rev. 7, Erratum `E-43`, `D-42`)

- **Mappings nur für versiegelte Dateien (`INV-SEAL-1`):** `SealedMap` ausschließlich nach `SealedFile::new_verified`; jede neue `unsafe`-Stelle dokumentiert die Unveränderlichkeit der Datei per `// SAFETY:`.
- **`advise` ist ein Hinweis, kein Garantieversprechen;** Fehler werden typisiert zurückgegeben, nie verschluckt.

## 4. Definition of Done (DoD)
Kein Task/PR ist abgeschlossen ohne:
1. `./scripts/verify.sh -p contextra-sys` (Exit-Code `0`, inkl. `clippy --all-targets -- -D warnings`)
2. `tools/check_release_without_fault_code.sh` grün
3. Synchron aktualisierte `API.md`, `SPEC.md`, `PLAN.md` und `STATUS.md`.
