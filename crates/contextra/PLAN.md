# PLAN — `contextra` (öffentliche Fassade)

> Rev. 9 · Stand 2026-12-05 · HEAD `ad9f3cd99` · Ring 4/C
> Norm: `docs/SPEC.md` §3.1, §5, §8; `D-28`, `D-37`, `D-50`, `D-73`, `D-77`.
> Alte Fassung (`WP-01`…`WP-05`): `git show ad9f3cd99:crates/contextra/PLAN.md`.

## Auftrag

Stabile öffentliche API und Builder über `contextra-engine`. Die Fassade hat keine eigene Logik; sie leitet nur weiter und bildet Fehler ab. Hier liegen die End-to-End-Tests des Produkts.

## Invarianten

- **CX-1** Abhängigkeiten nur `engine`, `ports`, `types` (erreicht, `E-51`).
- **CX-2** Lese-APIs nehmen einen Snapshot (`CommitSeq`) oder bauen ihn intern einmal je Aufruf. Kein `Collection::get` mit `u64::MAX`.
- **CX-3** Feature `graph` reicht nur an `engine` durch (`D-73`), Default aus.
- **CX-4** Ingest und Chunking liegen in `contextra-ingest` (`D-50`), nicht hier.

## Arbeit

| ID | Inhalt | Gate |
| --- | --- | --- |
| `V0-CX` | E2E-Rot-Tests T-3, T-13 (Neustart), T-17 (Byte-Gleichheit unter Schreiblast) in `tests/` | rot aus benanntem Grund |
| `WP-02` | Rückbau `PerformanceProfile`, `CollectionProfile`, `DeploymentTier`, `LicenseGate` (`F1.1`) | `rg` leer |
| `WP-03` | `test_tdel_1`, `drop_collection` grün (`F1.2`) | `deletion_e2e` grün |
| `WP-05` | erledigt: Konsumenten entkoppelt (`E-51`), `contextra-db` entfernt (`E-52`) | `verify.sh --workspace --nextest`; `tests/arch` |
| `V5-CX` | Feature `graph` durchreichen | Build mit/ohne |

## Aus `contextra-db` (entfernt, `E-52`)

- `WP-DB-01`: 45 Testdateien triagieren (behalten / auf `engine` umschreiben / löschen mit Begründung); 13–14 rote Tests beheben oder als Befund führen; `R-9` höchstens 6 Test-Binaries.
- `WP-DB-02`: `contextra`, `contextra-bench` und `contextra-mcp` binden `engine`/`contextra`; `QueryRewriter` → `engine`.
- `WP-DB-03`: Ordner, Workspace-Member, `capabilities.toml`, `docs/SPEC.md` §3.1 bereinigen.
- Die 47 Testdateien wurden nicht übernommen; Historie: `git show ad9f3cd99:crates/contextra-db/tests/<datei>`.

## Entfällt

`WP-04` interner Chunker (`D-32` ist durch `D-50` ersetzt; der Chunker liegt in `contextra-ingest`).
