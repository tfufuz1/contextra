# AGENTS.md — `contextra-engine`

> Crate-spezifische Anweisungen. Ergänzen `/AGENTS.md` und `/CLAUDE.md`. Bei Widerspruch gilt die Rangfolge aus `docs/SPEC.md` §2: Norm → `capabilities.toml` → Code am HEAD → Detaildokumente.

| Merkmal | Wert |
| --- | --- |
| Pfad | `crates/contextra-engine` |
| Ring / Klasse | Ring 3 / C |
| Reife (Manifest) | beta |
| Unsafe | nein (Workspace-Lint `unsafe_code = deny`) |
| Interne Abhängigkeiten (Obergrenze, Manifest) | `contextra-checkpoint`, `contextra-crypto`, `contextra-graph`, `contextra-mvcc`, `contextra-ports`, `contextra-rank`, `contextra-store`, `contextra-sys`, `contextra-text`, `contextra-types`, `contextra-vector` |
| Features (`Cargo.toml`) | `auto-extraction-opt-out`, `background-maintenance`, `default`, `edge-reinforcement-learning`, `entity-extraction`, `experimental-diskann`, `graph-connectivity-health`, `reranking` |
| Detailspezifikation | `docs/contextra-engine — Spezifikation Ist- und Soll-Zustand (ENG-SPEC v1.0).md` |
| Testbefehl | `cargo test -p contextra-engine --locked` |

## Zweck und Module
`orchestration`, `transaction`, `collection`, `backends` und `adapters`, `background_workers` (Decay, Expiry, Orphan), `decay_controller` (adaptiv), `chunker`, `extraction`, `fusion`, `filter`, `temporal_filter`, `erasure` (Treiber), `export`, `import`, `metrics_names`.

## Harte Regeln
- **Fail-closed bei jedem Fehler.** Kein stiller Teilerfolg bei Mehrindex-Schreibvorgängen. Entweder alle Indizes committen oder sauber fehlschlagen und kompensieren.
- **Cancellation-Safety:** Jeder `.await`-Punkt im Schreibpfad muss bei Abbruch ohne halb geschriebene Zustände auskommen.
- `await_holding_lock` und `await_holding_refcell_ref` sind `deny`. Sperren vor `.await` freigeben.
- Hintergrund-Worker sind abbrechbar und zählen Fehler als Metriken. Sie verschlucken keine Fehler.
- Feature-Flags `reranking`, `background-maintenance`, `entity-extraction`, `edge-reinforcement-learning`, `auto-extraction-opt-out` müssen einzeln und kombiniert testbar sein.

## Verifikation
- `cargo test -p contextra-engine --locked`
- `cargo test -p contextra-engine --all-features --locked`
- Integrationstests über `contextra` und `contextra-db`

## Optimierungsfokus
Kosten je Schreibpfad über alle Indizes; Batchbildung für Hintergrund-Maintenance.

## Bekannte Befunde
- **E-01 (behoben):** Alle Modulköpfe nennen jetzt „Ring 3“ (vorher 78 Dateien mit „Ring 2“; ENG-W-01).
- **Compute-Pool (ENG-W-07, ENG-D-08):** Ein „Compute-Pool“ existiert im Code nicht und wurde aus dieser Datei gestrichen.
- **Offen:** ENG-F-01…F-09 (Recovery, Commit-Protokoll, Abbruchsicherheit, Mandanten-Literale, untracked Tasks) sind in der Detailspezifikation beschrieben und noch nicht umgesetzt.
