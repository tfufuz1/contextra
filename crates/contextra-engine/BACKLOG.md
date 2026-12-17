# Backlog: `contextra-engine`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-engine --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-engine`).
- **Änderungen wirken auf:** Fassade, `bench`.
- **Neue Kennungen:** `B-700` bis `B-749`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-708` | P2 | Pfadsuche (`src/relations/path.rs`) und `RelationIndex` (`src/relations/index.rs`) auf Naht 2 & Naht 3 härten: (a) kooperativen Abbruch per `should_stop: &dyn Fn() -> bool` (`DEADLINE_CHECK_STRIDE = 64`) in `find_paths` einbauen, (b) `RelationIndex` mit `ErasureLayer` + `LayerScanner` (`LayerWitness` + `c1`–`c7`-Conformance) ausstatten, (c) Löschen als sicheren Default für alle transitiven Ableitungen sicherstellen (`D-203`). | — | `D-200`, `D-202`, `D-203`, `D-204` | Statisch geprüft |
| `B-709` | P2 | Pre-Scope-Retrieval (`INV-SEARCH-3`): `allowed = VisTable(seq) \ ErasureGate \ Superseded ∩ MetadataIndex(Φ) ∩ TimeWindow ∩ ValidityWindow ∩ MemoryType ∩ TrustMin ∩ Scope` **vor** Vektor-/Textsignal berechnen und in `search_stoppable` / SQ8-Crossover (`≤ 5.000`) / ACORN-1 injizieren; Top-`k`-Kürzung erst nach Fusion. | `B-351`, `B-403` | `D-202` | Soll |
| `B-45e` | P3 | Frist in Suche und `recall`: getrennte L1-/L2-Permits im `SearchLimiter` (`ComputePool`), Prüfung ab Aufruf, je Filterknoten, vor jeder Phase und zwischen Hydrationen; 20 % der Frist für Fusion und Hydration reservieren; `deadline_hit`, `underfilled` und `degraded_signals` melden (`CommitSeq(0)` bei Pre-Pin-Ablauf). ACL- und Sichtbarkeitsprüfung entfallen nie. | `B-45a`, `B-45b`, `B-45c`, `B-45d`, `B-709` | `D-186`, `D-204` | Soll |
| `B-47d` | P3 | Beobachtungen schreiben (`_ctx.`-Präfix), `TimeIndex` (parallele Arrays + `BTreeSet`-Tail + `TimeIndex::remap` in `rekey_view`) mit exaktem `TimeWindow` vor dem Score, `(boot_epoch, CLOCK_BOOTTIME)` mit Prozessuhr-Fallback, Warnung ab 10.000 Werten je Feld ohne Schreibverlust, `RetentionPin`, `erase_source` mit aufsteigenden `DocLocks`-Streifen (`0..256`) und `erased_through`. | `B-47a`, `B-151` | `D-188`, `D-189`, `D-197`, `D-202` | Soll |
| `B-710` | P3 | Rohfeature-Kalibrierung & statische Split-Conformal-Abstention (`platt.rs`, `isotonic.rs`, `conformal.rs` aus `ba8a1832b:archiv/v0/rank_archived/calibration/`, auf Rohsignal-Features — nie RRF, `τ_abstain = 0,35`), `DiBuD` (`search/dibud.rs`, Feature `dibud`, default aus) und `isotonic.rs` (PAVA) sind portiert (`ae9c1bb90`, DiBuD-Commit); Rank-Fusion `contextra-rank/src/fusion/*` wird nicht portiert (RRF liegt in `search/fusion.rs`, `contextra-rank` ist arch-gesperrt); offen: Verdrahtung in die Suche (QueryScope/SearchBudget), Kanal-`ChunkSlot`-Adapter, async-Treiber, sowie Clean-Room-Habituation (`habituation`, `T_habit = 60 s` auf `boottime_ns`). | `B-709` | `D-200`, `D-202` | Soll |
| `B-711` | P3 | Deterministische Kognition & Arbeitskontext (1.1): Konsolidierung Stufe 1 (`fed037d62`, `30eec4fb5`) + `transitivity_veto.rs` (Quelle `restore/quarantine/09-katc-rank-cognition/ba8a1832b/archiv/v0/crates/contextra-cognition/src/`; Befund: hängt an `AggregationNode`/`AggregationConfig`/`detect_near_duplicates` und nutzt HashMap/tracing, daher erst zusammen mit der Konsolidierung clean-room, kein Einzelport) + `GroundingValidator` (Löschen als Default für transitive Ableitungen, `D-203`), `ClmScratchpad` (`4efb4ced3`, `ZeroizeOnDrop`, `INV-CLM-1`) + Missionsschleife/`dlq:`. | `B-708`, `B-710` | `D-200`, `D-203` | Soll |
| `B-50b` | P3 | Eigener, begrenzter `ComputePool` (`L1_PERMITS`/`L2_PERMITS`, `Micro`: 1, `Edge`/`Regulated`: ≤ 2) statt des globalen Rayon-Pools; via `oneshot` vom Tokio-I/O-Executor getrennt. | — | `D-192`, `D-204` | Soll |
| `B-43e` | P2 | Text, Vektor, `MetadataIndex` und `VisTable` aus dem Index-Cache laden und ab `covered_seq` nachspielen. Aufbau fehlender Text- und Vektordateien im Hintergrund mit `degraded_signals`; Taint, Rechte und Sichtbarkeit sind vor dem ersten Treffer vollständig. | `B-536`, `B-356`, `B-403`, `B-405` | `D-184`, `D-202`, `D-207` | Soll |
| `B-26` | P2 | Wechsel des Embedding-Modells: `reembed_bind_fingerprint` (`src/collection/mod.rs`) lehnt heute mit `ModelMismatch` ab. Atomaren Wechsel über neue `GenerationId` + Doppelleser umsetzen (`SPEC §6.2`). | — | `D-179` | Statisch geprüft |
| `B-701` | P4 | `src/metrics_names.rs` ist toter Code (`expect(dead_code)`, `EN-MET-1`): an `MetricsSink` anschließen oder entfernen. | — | `D-179` | Statisch geprüft |
| `B-707` | P3 | Relationen (`D-202`) über MCP und CLI anbieten: `relations_of`, `find_paths`, Kaskadenlöschung. Dabei `_ctx.relations` aus der rohen Metadatenausgabe (`document_to_json`) nehmen und als eigenes Feld ausgeben. Aufbauzeit und RAM des `RelationIndex` bei 100.000 Chunks messen. | `B-708` | `D-202` | Soll |
| `B-712` | P2 | Nachweise zur erledigten Nebenläufigkeitsarbeit: `upsert`/`erase` 100 Runden unter Last (ein früher beobachteter Hänger in `upsert_waehrend_purge_retired…` ist ungeklärt), RSS-Spitze von `erase` bei 100.000 Chunks, p50/p95 der Suche mit 1 und 16 Aufrufern (höchstens 5 % langsamer bei einem). Doppelte Streifen in `DocLocks` je Stapel ausschließen. | — | `D-197`, `D-198`, `D-207` | Ungeprüft |
| `B-713` | P2 | Engine auf den neuen Kern umstellen: `EngineApplier` mit geliehenen Werten, Löschkette mit einem Löschlauf, `try_observe`-Stapel mit Spur und Idempotenzschlüssel, Nachbewertung und Anzeigetext aus demselben Record. | `B-152`, `B-535`, `B-43e` | `D-194`, `D-207` | Soll |

## Wissen für Änderungen

- Einziger Schreibweg ist `LsmStorage::submit_commit` (Soll ab `B-713`: `Store::commit`).
- Nach einer Verdichtung bleiben die Datensätze der alten Generation auf der Platte, der Katalog kennt deren Slots nicht mehr (`D-197`).
- Ein laufender `spawn_blocking`-Task lässt sich nicht von außen abbrechen, deshalb die kooperative Frist (`D-186`).
- Kein Hintergrund-Rebuild mit vorläufigen Treffern, solange Taint fehlt (`D-184`).
- `B-703`, `B-704` und `B-706` sind im Code (`6d0283b73`, `2685016d9`, `contextra_engine::search::scope`). Regeln daraus: `source_record` kennt nur die aktuelle Generation, ältere immer seitenweise durchsuchen; `mark_source_purged` nur nach `Purged`; den Suchplatz besitzt der Blocking-Task, nicht der Aufrufer; Pin erst nach dem Warten nehmen; kein `block_in_place`.
