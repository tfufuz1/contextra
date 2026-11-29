# AGENTS.md — `contextra-rank`

> Crate-spezifische Anweisungen. Ergänzen `/AGENTS.md` und `/CLAUDE.md`. Bei Widerspruch gilt die Rangfolge aus `docs/SPEC.md` §2: Norm → `capabilities.toml` → Code am HEAD → Detaildokumente.

| Merkmal | Wert |
| --- | --- |
| Pfad | `crates/contextra-rank` |
| Ring / Klasse | Ring 0 / A |
| Reife (Manifest) | stable |
| Unsafe | nein (Workspace-Lint `unsafe_code = deny`) |
| Interne Abhängigkeiten (Obergrenze, Manifest) | `contextra-ports`, `contextra-types` |
| Features (`Cargo.toml`) | `default`, `dibud`, `std`, `types-compat` |
| Detailspezifikation | – |
| Testbefehl | `cargo test -p contextra-rank --locked` |

## Zweck und Module
`fusion::rrf_fuse`, `fusion::ScoredItem`, `calibration::calibrate_score`, `Calibrator`, `PlattScaler`, Bonus-Scorer (Coherence-Bonus), Drift-Monitoring. Features: `dibud`, `std`, `types-compat`.

## Harte Regeln
- Fusion und Kalibrierung sind reine Berechnungen. Keine I/O, keine Systemzeit.
- Kalibratoren sind monoton. Tests dafür sind Pflicht.
- Score-Änderungen brauchen Referenzrechnungen mit handverifizierten Zahlen.
- Erklärbarkeit ist Vertragsbestandteil: Jede Fusion gibt die Beiträge pro Signal nachvollziehbar aus.

## Verifikation
- `cargo test -p contextra-rank --locked`
- `cargo bench -p contextra-rank` (Skalierung bei großen Ergebnislisten)

## Optimierungsfokus
Top-k mit partieller Selektion statt vollständiger Sortierung; numerische Stabilität bei kleinen Gewichten; Batch-Kalibrierung.

## Bekannte Befunde
- **Reife-Widerspruch (E-DOC-06):** Modul-Doku `src/lib.rs:5` nennt „Experimentell / Aktiv“, Manifest `stable`. Vor einem Release angleichen. Das Manifest gilt bis dahin.
