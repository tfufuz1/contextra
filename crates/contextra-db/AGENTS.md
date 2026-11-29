# AGENTS.md — `contextra-db`

> Crate-spezifische Anweisungen. Ergänzen `/AGENTS.md` und `/CLAUDE.md`. Bei Widerspruch gilt die Rangfolge aus `docs/SPEC.md` §2: Norm → `capabilities.toml` → Code am HEAD → Detaildokumente.

| Merkmal | Wert |
| --- | --- |
| Pfad | `crates/contextra-db` |
| Ring / Klasse | Ring 3 / C |
| Reife (Manifest) | beta |
| Unsafe | nein (Workspace-Lint `unsafe_code = deny`) |
| Interne Abhängigkeiten (Obergrenze, Manifest) | `contextra-checkpoint`, `contextra-crypto`, `contextra-engine`, `contextra-graph`, `contextra-ports`, `contextra-rank`, `contextra-store`, `contextra-sys`, `contextra-text`, `contextra-types`, `contextra-vector` |
| Features (`Cargo.toml`) | `background-maintenance`, `bench`, `coherence-bonus-fusion`, `default`, `edge-reinforcement-learning`, `experimental-diskann`, `graph-connectivity-health`, `reranking`, `volatile-vault` |
| Detailspezifikation | – (keine eigene Detailspezifikation; Migrationsstand im jeweiligen PR) |
| Testbefehl | `cargo test -p contextra-db --locked` |

## Zweck und Module
Collection-Verwaltung, Hybridsuche und flüchtiger Vault (Feature `volatile-vault`). Der Migrationsstatus gehört in den jeweiligen PR, nicht in eine eigene Datei.

## Harte Regeln
- **Keine neuen Features in diesem Crate.** Neue Funktionalität geht nach `contextra` oder in die passende Schicht. Ausnahme: Korrekturen mit Testnachweis.
- Jede öffentliche Funktion, die verschoben wird, bekommt einen Kompatibilitätspfad mit `#[deprecated]` und einer Migrationsnotiz, bevor sie entfernt wird.
- Die 45 Testdateien in `tests/` bilden das Verhaltensnetz. Vor jeder Verschiebung grün, nach der Verschiebung unverändert grün.
- Das Manifest erlaubt bis zu elf interne Abhängigkeiten. Jede Migration prüft die Zyklenfreiheit (`cargo tree -p contextra-db`).

## Verifikation
- `cargo test -p contextra-db --locked`
- `cargo test --workspace --locked` nach jedem Migrationsschritt
- `cargo tree -p contextra`

## Optimierungsfokus
Entfernung von Duplikatlogik; keine zusätzliche Indirektion im Suchpfad.

## Bekannte Befunde
- Ein früherer Verweis auf einen „Falt-Plan“ zeigt auf kein Repository-Dokument. Migrationsstand im PR festhalten.
