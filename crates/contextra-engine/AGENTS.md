# AGENTS.md — `contextra-engine`

> Crate-spezifische Anweisungen. Ergänzen `/AGENTS.md` und `/CLAUDE.md`. Bei Widerspruch gilt die Rangfolge aus `docs/SPEC.md` §2: Norm → `capabilities.toml` → Code am HEAD → Detaildokumente.
> **Änderung gegenüber Vorversion (bewusst):** Detailspezifikation ist jetzt der Dateisatz `API.md`/`SPEC.md`/`PLAN.md`/`STATUS.md` in diesem Ordner (Verweis auf „ENG-SPEC v1.0" entfällt, die Datei existiert unter diesem Namen nicht in `docs/`); `edge-reinforcement-learning` als tot markiert (`DEC-13`); neue Sync-Pflichten §3–§5. Bestehende gültige Regeln (§2) sind unverändert übernommen.

| Merkmal | Wert |
|---|---|
| Pfad | `crates/contextra-engine` |
| Ring / Klasse / Reife (Manifest) | Ring 3 / C / beta |
| Unsafe | nein (`#![forbid(unsafe_code)]`, Workspace-Lint) |
| Interne Abhängigkeiten (Obergrenze, `capabilities.toml`) | `contextra-checkpoint`, `contextra-crypto`, `contextra-graph`, `contextra-mvcc`, `contextra-ports`, `contextra-rank`, `contextra-store`, `contextra-sys`, `contextra-text`, `contextra-types`, `contextra-vector` (deklariert in `Cargo.toml`: ohne `crypto`, `sys`) |
| Features | `auto-extraction-opt-out`, `background-maintenance`, `default`, `edge-reinforcement-learning` (tot, Entfernung `WP-09`), `entity-extraction`, `experimental-diskann`, `graph-connectivity-health`, `reranking`; geplant `commit-v2` (`DEC-01`) |
| Konsumenten | `crates/contextra-db` (Re-Exports); transitiv `contextra`, `contextra-mcp` (siehe `API.md` §2.4) |
| Testbefehl | `cargo test -p contextra-engine --locked` |

## 1. Lesereihenfolge (kontextschonend)
1. `AGENTS.md` (diese Datei) → 2. `STATUS.md` (Board, Blocker, Handoffs) → 3. `API.md` (nur, wenn `pub`-Fläche/Konsumenten betroffen) → 4. `SPEC.md` (`DEC-xx`, Modul-/Lock-/Recovery-Modell; nur betroffene Abschnitte) → 5. `PLAN.md` (nur das eigene `WP` + Dateibesitz-Tabelle §2) → 6. erst dann gezielt `src/`-Dateien aus dem Scope des `WP`.
Nicht lesen: Tests/Module außerhalb des `WP`-Scopes, solange `SPEC.md` §6 die Schnittstelle beschreibt. Fakten stehen an genau einer Stelle: Signaturen `API.md` §2.2; Entscheidungen `SPEC.md` §1; Arbeitsumfang `PLAN.md` §3; Status `STATUS.md` §2.

## 2. Harte Regeln (unverändert + präzisiert)
- **Fail-closed bei jedem Fehler.** Kein stiller Teilerfolg bei Mehrindex-Schreibvorgängen. Vor dem Commitpunkt: sauber fehlschlagen, nichts Durables. Nach dem Commitpunkt: nur vorwärts, idempotent (`INV-E1/E2`); **nie** Daten oder Indexeinträge im Fehlerpfad löschen.
- **Recovery ist eine Funktion** (`transaction::recovery::reconcile_intents`, `DEC-02`). Kein `unwrap_or(None)`, kein `Err(_)=>continue/false`, kein `unwrap_or_default()` bei Lese-/Parse-/Serialisierungsfehlern in Recovery-Pfaden.
- **Cancellation-Safety:** Jeder `.await` im Schreibpfad muss bei Abbruch ohne halbe Zustände auskommen (`DEC-04`).
- **Locks:** Hierarchie `SPEC.md` §5.1. `await_holding_lock`/`await_holding_refcell_ref` sind `deny`: `parking_lot`-Locks nie über `.await`. Mehr-Key-Sperren nur über `lock_many_sorted`.
- **Id-Vergabe nur über `TxAllocator`/`allocate_tx`** (`INV-E8`).
- **Hintergrund-Worker** sind abbrechbar (`CancellationToken`), `TaskTracker`-verwaltet, zählen Fehler als Metriken, verschlucken sie nicht; je `(tenant,name)` genau ein Worker pro Art (`DEC-16`).
- **Persistenzformate** (`CommitIntent`, Intent-Key, `__meta:dimension`, `__col_idx`, Export-Schema) nur additiv (`serde(default)`) + Fixture + Migrationstest (Root-Regel 3).
- **Feature-Flags** `reranking`, `background-maintenance`, `entity-extraction`, `auto-extraction-opt-out` einzeln und kombiniert testbar; zusätzlich `commit-v2` an/aus bis Default-Flip.
- **Keine erfundenen Löschversprechen** (Root-Regel 8); Löschaussagen nur soweit Gates sie tragen.
- **Befunde nennen:** Nicht ausgeführte Tests/Builds im PR als solche ausweisen; Hypothesen `[H]` bleiben markiert, bis ein Test sie belegt oder widerlegt.

## 3. Synchronisations-Trigger-Matrix (Pflicht im selben PR)
| Änderung | Pflicht-Update |
|---|---|
| `pub`-Symbol (Signatur, Sichtbarkeit, Cfg/Feature), `Cargo.toml` (Deps/Features), Workspace-Importe/Ports, Konsumenten-Änderung in `contextra-db` | `API.md` (§2 Signaturen neu extrahieren, §2.4, §3, §4) |
| Interne Module, Locks, Atomics, Invarianten, `pub(crate)`/`pub(super)`-Schnittstellen, Intent-/Key-Formate, Recovery-/Commit-Ablauf | `SPEC.md` (§2, §3, §5, §6) |
| Neue Architekturentscheidung oder Auflösung eines `OQ-xx` | neue/angepasste `DEC-xx` bzw. `OQ`-Zeile in `SPEC.md` §1/§8; Verweise in `PLAN.md`/`API.md` |
| Abschluss, Split, Scope-Änderung eines `WP`; neue Schwachstelle | `PLAN.md` (§1 Matrix, §2 Dateibesitz/DAG, §3 `WP`) **und** `STATUS.md` (§2 Board, §3 Handoff) |
| Jede Statusänderung (Start, Blocker, Review, Done) | `STATUS.md` §2 (Owner/Lock setzen **vor** der ersten Dateiänderung) |
| Änderung außerhalb des Crates (`capabilities.toml`, `docs/SPEC.md`, `contextra-db`, Ports) | zusätzlich Erratum (`docs/SPEC.md` Anhang A) und Vermerk in `STATUS.md` (`ext:`) |

Neue interne Workspace-Abhängigkeit = `capabilities.toml` + `docs/SPEC.md` §3.1 + Anhang A im selben PR (Root-Regel 2); vorher `cargo tree`.

## 4. WP-Protokoll
- Ein `WP` pro PR. Vor Beginn: `STATUS.md` Owner/Lock eintragen, Status `IN_PROGRESS`, `Depends on` prüfen (alle `DONE`).
- **Disjunktheit:** Nur Dateien aus der `Create/Modify/Delete`-Zeile des eigenen `WP` ändern. Zusätzlich nötige Datei ⇒ `PLAN.md` §2 aktualisieren **und** prüfen, dass kein unvergleichbares `WP` sie besitzt; sonst `BLOCKED` + Handoff.
- Roter Test zuerst (eigener Commit), dann Fix. Verifikations-Gate des `WP` (PLAN §3) im PR belegen: ausgeführte Befehle + Ergebnis, nicht ausgeführte benennen.
- IDs sind eindeutig und stabil: `DEC-xx` (Entscheidung), `WP-xx` (Paket), `OQ-xx` (offene Frage), `S-xx` (Schwachstelle), `B-xx` (externer Blocker), `F-xx` (Folgeaufgabe), `INV-Ex` (Invariante). IDs werden nie wiederverwendet.

## 5. Definition of Done
Kein Task/PR gilt als abgeschlossen, solange nicht **alle** zutreffen:
1. Code kompiliert; `cargo test -p contextra-engine --locked` und `--all-features` grün; `cargo clippy -p contextra-engine --all-targets -- -D warnings` grün; `cargo check --workspace --locked`, sobald Port, `types` oder `pub`-Fläche betroffen.
2. Gate des `WP` erfüllt (PLAN §3), Crash-/Fault-Injection-Test bei Änderung an WAL/Flush/Manifest/Commit/Recovery (Root-Regel 4).
3. Betroffene Markdown-Dateien gemäß §3 synchron: Symbole, Dateipfade, `DEC-/WP-/OQ-`-IDs konsistent über alle fünf Dateien; Modul-/Funktionskommentare synchron zum Code.
4. `STATUS.md` aktualisiert (Board, Handoff, Kompaktheit).

## 5a. Bekannte Befunde (Stand 2026-11-30)
- **Erledigt:** E-01 (alle Modulköpfe „Ring 3", ENG-W-01). Compute-Pool existiert nicht (ENG-W-07, ENG-D-08) ⇒ Capability-Beschreibung in `capabilities.toml` zu korrigieren (`DEC-13`, `WP-09`).
- **Offen:** siehe `PLAN.md` §1 (S-01…S-21, P0: S-01…S-05) und `STATUS.md` (Blocker `B-01…B-04`). Ältere Kennungen ENG-F-01…F-09 sind in `S-xx`/`DEC-xx` aufgegangen.

## 6. Optimierungsfokus
Primärmetrik: Store-Commits und fsyncs je User-Commit (heute 4, Ziel 1; `WP-10`). Danach Allokationen im Schreibpfad und Batchbildung der Hintergrund-Maintenance — Zielwerte erst nach gültiger Basismessung (Swap = 0, Lastgate).
