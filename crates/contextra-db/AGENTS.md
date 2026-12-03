# AGENTS.md — `contextra-db`

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> Crate-spezifische Governance. Ergänzt `/AGENTS.md`. Bei Widerspruch gilt `docs/SPEC.md` §2: `docs/SPEC.md` (MSA v3.2) → `docs/ENTSCHEIDUNGEN.md` → `capabilities.toml` → Code am `HEAD` → Crate-Doku.

| Merkmal | Wert |
|---|---|
| Pfad | `crates/contextra-db` |
| Ring / Klasse / Status | Ring 3 / C / **DEPRECATED (Auflösung in `F3.1`, `D-28`)** |
| Unsafe | verboten (`#![forbid(unsafe_code)]`) |
| Konsumenten (IST) | `crates/contextra`, `crates/contextra-bench` |
| Implementierungsspezifikation (verbindlich, disjunktiv) | [PLAN.md](PLAN.md) *(Rückbau- & Migrations-Sub-Spezifikation aus `docs/SPEC.md` MSA v3.2, `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` & `docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md`)* |
| Testbefehl | `cargo test -p contextra-db --locked` |

## 1. Kontextschonende Lesereihenfolge
1. `AGENTS.md` (diese Datei)
2. `STATUS.md` (Board & Migrationsstand)
3. `API.md` (eingefrorene Surface & Konsumenten)
4. `SPEC.md` (`DEC-01`..`DEC-03` zur Auflösung)
5. `PLAN.md` (`WP-01`..`WP-03` für `F3.1`)

## 2. Harte Regeln
- **Striktes Feature-Freeze (`D-28`):** Keine neuen Features, keine neuen `pub`-Symbole und keine neuen Abhängigkeiten in `contextra-db`. Neue Funktionalität gehört ausschließlich nach `contextra-engine` oder `contextra`.
- **Migrationsdisziplin:** Vor dem Löschen (`WP-03`) müssen alle erhaltenswerten Integrationstests nach `crates/contextra/tests/` verschoben (`R-9` Konsolidierung) und `contextra` + `contextra-bench` direkt auf `contextra-engine` umgestellt sein.
- **Kein totes Re-Export-Wachstum:** `homeostat`, `pid_latency_controller`, `multistep` und `volatile_vault` werden nicht gepflegt, sondern in `F3.1` ersatzlos entfernt.

## 3. Synchronisations-Trigger-Matrix
| Änderung | Pflicht-Update |
|---|---|
| Test-Migration, Konsumenten-Umstellung oder Löschvorbereitung | `PLAN.md` + `STATUS.md` (§2 Board, §3 Handoff) |
| Änderung an `API`-Re-Exports (nur Notfall-Fix) | `API.md` (§2) + `SPEC.md` |
| Endgültige Löschung (`WP-03`) | `ext:Cargo.toml`, `ext:capabilities.toml`, `crates/contextra/{API,SPEC,AGENTS}.md` |

## 4. Definition of Done (DoD)
Für Zwischenschritte: `cargo test -p contextra-db --locked` und `cargo test --workspace --locked` grün; `STATUS.md` aktualisiert. Für `WP-03` (`F3.1`): `crates/contextra-db/` entfernt und `cargo test --workspace --locked` grün.
