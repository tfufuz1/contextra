# AGENTS.md — `contextra-bench`

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> Crate-spezifische Anweisungen. Ergänzen `/AGENTS.md` und `/CLAUDE.md`. Bei Widerspruch gilt die Rangfolge aus `docs/SPEC.md` §2: Norm → `capabilities.toml` → Code am HEAD → Detaildokumente.

| Merkmal | Wert |
| --- | --- |
| Pfad | `benchmarks/contextra-bench` |
| Ring / Klasse | Tooling / T |
| Reife (Manifest) | stable |
| Unsafe | nein (Workspace-Lint `unsafe_code = deny`) |
| Interne Abhängigkeiten (SOLL `docs/SPEC.md` §3.1) | `contextra`, `contextra-engine` *(IST noch `contextra-db` bis `F3.3`, `D-28`)*, `contextra-ports`, `contextra-rank`, `contextra-store`, `contextra-text`, `contextra-types`, `contextra-vector` |
| Features (`Cargo.toml`) | `default`, `external-benchmarks` |
| Implementierungsspezifikation (verbindlich, disjunktiv) | [PLAN.md](PLAN.md) *(Sub-Spezifikation aus `docs/SPEC.md` MSA v3.2, `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` & `docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md`)* |
| Detailspezifikation | [PLAN.md](PLAN.md), `benchmarks/README.md` |
| Testbefehl | `cargo test -p contextra-bench --locked` |

## Zweck und Module
Eingebunden sind die Targets aus `benchmarks/contextra-bench/Cargo.toml` (u. a. `contextra-bench`, `compare-baseline`, `scale-100k`, Bench `competitive_kv`) sowie Daten in `benchmarks/data/`. Die Quelldateien `benchmarks/scale_bench.rs`, `rrf_scale_bench.rs`, `competitive_bench.rs`, `relate_bench.rs` und `migration_benchmarks.rs` liegen außerhalb des Crates und sind in kein `Cargo.toml` eingebunden. Die Baselines `baseline_metrics.json` und `baseline_recall.json` sind Referenzen für Regressionen.

## Harte Regeln
- Eine Messung ist nur gültig, wenn sie reproduzierbar ist: fester Seed, dokumentierte Hardware, Warm-up und mehrere Läufe mit Streuung.
- Baselines werden nur aktualisiert, wenn eine Verbesserung oder bewusste Änderung dokumentiert ist. Stille Baseline-Anpassungen sind verboten.
- Recall gehört zur Messung. Eine Latenzverbesserung auf Kosten des Recalls ist eine Regression.
- Historische Ergebnisse in `benchmarks/results_old/` werden nicht überschrieben, sondern ergänzt.
- Keine Benchmarks mit echten personenbezogenen Daten. Testdaten sind synthetisch oder öffentlich.

## Messvalidität (Rev. 7, Erratum `E-43`, `D-38`)

- Benches messen nur die benannte Operation (`iter_batched`, konstanter Zustand, `throughput`); `SETUP_DOMINIERT`, Einzelläufe und CV ≥ 15 % gelten als **FAIL**.
- Recall-/Qualitätsgates nur auf repräsentativen Daten; Zufallsdaten sind Diagnose.
- Absolute Zeit-Gates gelten nur auf dem Referenzhost R1; überall sonst Verhältnis-/Skalierungsgates.

## Verifikation
- `cargo bench -p contextra-bench --locked`
- Vergleich mit den Baselines; Auswertung der Streuung.

## Optimierungsfokus
Präzisere Messmethodik; weniger Rauschen durch isolierte Läufe; klare Trennung von Warm-up und Messung; Skalierungskurven statt Einzelpunkten.

## Bekannte Befunde
- Die Root-Quelldateien `benchmarks/*.rs` sind nicht eingebunden (siehe oben). Entweder als Targets aufnehmen oder entfernen. Entscheidung im PR begründen.
