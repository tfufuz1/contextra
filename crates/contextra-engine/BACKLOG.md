# Backlog: `contextra-engine`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-engine --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-engine`).
- **Änderungen wirken auf:** Fassade, `bench`.
- **Neue Kennungen:** `B-700` bis `B-749`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-709` | P2 | Pre-Scope-Retrieval (`INV-SEARCH-3`): `allowed = VisTable(seq) \ ErasureGate \ Superseded ∩ MetadataIndex(Φ) ∩ TimeWindow ∩ ValidityWindow ∩ MemoryType ∩ TrustMin ∩ Scope` **vor** Vektor-/Textsignal berechnen und in `search_stoppable` / SQ8-Crossover (`≤ 5.000`) / ACORN-1 injizieren; Top-`k`-Kürzung erst nach Fusion. (`B-351` & `B-403` geliefert — darf starten.) | — | `D-202` | Soll |
| `B-715` | P3 | `FusionMode::ConvexCombination { alpha, bm25_scale }` neben `WeightedRrf` in `search/fusion.rs` verdrahten und `RetrievalConfidenceFeatures` (`dense_top1_cos`, `dense_margin_1_2`, `bm25_top1_norm`, `signal_agreement`) für Platt (`< 500` Labels) / PAVA (`≥ 1_000` Labels) + Split-Conformal (`B-710`) gegen deutsche Korpora (`B-1069`) verifizieren (Phase 3 / Release 1.1 Gate B-6). | `B-709` | `D-202`, `D-208` | Soll |
| `B-45e` | P3 | Frist in Suche und `recall`: getrennte L1-/L2-Permits im `SearchLimiter` (`ComputePool`), Prüfung ab Aufruf, je Filterknoten, vor jeder Phase und zwischen Hydrationen; 20 % der Frist für Fusion und Hydration reservieren; `deadline_hit`, `underfilled` und `degraded_signals` melden (`CommitSeq(0)` bei Pre-Pin-Ablauf). ACL- und Sichtbarkeitsprüfung entfallen nie. | `B-45d`, `B-709` | `D-186`, `D-204` | Soll |
| `B-47d` | P3 | Beobachtungen schreiben (`_ctx.`-Präfix), `TimeIndex` (parallele Arrays + `BTreeSet`-Tail + `TimeIndex::remap` in `rekey_view`) mit exaktem `TimeWindow` vor dem Score, `(boot_epoch, CLOCK_BOOTTIME)` mit Prozessuhr-Fallback, Warnung ab 10.000 Werten je Feld ohne Schreibverlust, `RetentionPin`, `erase_source` mit aufsteigenden `DocLocks`-Streifen (`0..256`) und `erased_through`. | `B-47a`, `B-151` | `D-188`, `D-189`, `D-197`, `D-202` | Soll |
| `B-710` | P3 | Verbleibende 1.1-Bausteine für Kalibrierung & Abstention (baut auf `B-715` auf): `DiBuD` (`search/dibud.rs`, Feature `dibud`, default aus), Kanal-`ChunkSlot`-Adapter, async-Treiber sowie Clean-Room-Habituation (`habituation`, `T_habit = 60 s` auf `boottime_ns`); `platt.rs`/`isotonic.rs`/`conformal.rs` (`τ_abstain = 0,35`) werden bereits in `B-715` an die Rohfeature-Pipeline angeschlossen. | `B-715` | `D-200`, `D-202` | Soll |
| `B-711` | P3 | Deterministische Kognition & Arbeitskontext (1.1): Konsolidierung Stufe 1 (`fed037d62`, `30eec4fb5`) + `transitivity_veto.rs` (Quelle `restore/quarantine/09-katc-rank-cognition/ba8a1832b/archiv/v0/crates/contextra-cognition/src/`; Befund: hängt an `AggregationNode`/`AggregationConfig`/`detect_near_duplicates` und nutzt HashMap/tracing, daher erst zusammen mit der Konsolidierung clean-room, kein Einzelport) + `GroundingValidator` (Löschen als Default für transitive Ableitungen, `D-203`), `ClmScratchpad` (`4efb4ced3`, `ZeroizeOnDrop`, `INV-CLM-1`) + Missionsschleife/`dlq:`. | `B-710` | `D-200`, `D-203` | Soll |
| `B-50b` | P1 | **Rest (Code umgesetzt):** `src/compute_pool.rs` (`ComputePool::run`/`try_run` über `oneshot`, `L1`/`L2`-Permits, `Micro = 1`, `Edge`/`Regulated ≤ 2`, 1-Kern-Bypass); `search/signals.rs` und `engine.rs` nutzen nur noch `compute_pool::{join, par_map}` (0 direkte `rayon::`-Aufrufe außerhalb). **Offen:** Einzelaufrufer-Baseline aus `B-712` für die Abnahme (`≤ 5 %` Regression). | `B-712` | `D-192`, `D-198`, `D-204`, `D-208` | Verifiziert |
| `B-43e` | P1 | Clean Open (`≤ 50 ms` `Edge`/`Standard` bzw. `≤ 300 ms` `Micro`, Kaltcache, Phase 1 `WS-1`): Flache `IndexCache`-Dateien (`Kind 4`, `covered_seq` + `fingerprint`) mit **`Z-9`-Sichtklassentrennung** (`MandatorySync`: `VisTable`, `MetadataIndex`, `RelationIndex` vs. `RankingAsync`: `Text`, `Vector`) + `engine_applied_seq`-Klammerung; **`F-01`-Fix:** `Engine::open` prüft `storage.derived_rebuild_needed()` und baut bei `true` oder fehlendem `MandatorySync`-Cache synchron vor dem ersten Treffer aus genau einem `BorrowingScan` auf (entfernt Doppelscan `reload_manifests` + `load_records`; sonst fail-closed `hits = []` + `SecurityIndexRebuilding`). | `B-403` | `D-184`, `D-202`, `D-207`, `D-208`, `D-211` | Soll |
| `B-26` | P2 | Wechsel des Embedding-Modells: `reembed_bind_fingerprint` (`src/collection/mod.rs`) lehnt heute mit `ModelMismatch` ab. Atomaren Wechsel über neue `GenerationId` + Doppelleser umsetzen (`SPEC §6.2`). | — | `D-179` | Statisch geprüft |
| `B-707` | P3 | Relationen (`D-202`) über MCP und CLI anbieten: `relations_of`, `find_paths`, Kaskadenlöschung. Dabei `_ctx.relations` aus der rohen Metadatenausgabe (`document_to_json`) nehmen und als eigenes Feld ausgeben. Aufbauzeit und RAM des `RelationIndex` bei 100.000 Chunks messen. | — | `D-202` | Soll |
| `B-712` | P2 | Nachweise zur erledigten Nebenläufigkeitsarbeit: RSS-Spitze von `erase` bei 100.000 Chunks (`scale-100k` misst jetzt eine Purged-Lösch-Phase mit RSS vorher/Spitze/nachher und p50/p99 je Dokument im Feld `erase`; Messwert bei 100.000 steht im Nachtlauf noch aus), (Bench `engine_end_to_end/search_hybrid_top10_{1,16}_callers` in `engine_core_bench` misst die mittlere Latenz je Aufrufer bei 1 und 16 Aufrufern; gedrosselter Probelauf unter iso.sh: 0,74 ms bei 1, 3,6 ms bei 16 Aufrufern auf 4 Worker. Das Gate "höchstens 5 % langsamer bei einem" braucht eine Vorher-Messung des Einzelaufrufers im Nachtlauf (`--save-baseline`).) (Erledigt: 100-Runden-Test `upsert_erase_100_rounds` und Streifen-Deduplizierung `write_many`/`purge_many` in `DocLocks`.) | — | `D-197`, `D-198`, `D-207` | Ungeprüft |
| `B-713` | P2 | Engine auf **`Single-Truth-8R`** (`D-211`, Phase 3 `WS-5` `C5.4`) umstellen: synchrone Ports (`KvRead`, `KvCursor`, `CommitSink`, `IndexCache`), `EngineApplier` mit geliehenen Werten, Löschkette mit FADE-Löschlauf, `try_observe`-Stapel mit Spur und Idempotenzschlüssel, Nachbewertung (`StoreRescoreReader`) und Anzeigetext direkt aus `SSTable V5`. | `B-152`, `B-535`, `B-43e` | `D-194`, `D-207`, `D-211` | Soll |
| `B-716` | P1 | **Code erledigt (`apply_batches_replay` + `BorrowingScan`):** `EngineApplier::apply_batches_replay` parallel über `compute_pool::par_map` (bitgleich `threads ∈ {1, 2, 8}`); `load_records` auf `LsmStorage::open_prefix_cursor` (`BorrowingScan`, `B-549`, blockweise Textanalyse zu 256) umgestellt. **Offen:** Release-Kaltcache-Messung `crash_open_10k_frames_unter_500ms` (`≤ 500 ms` Standard / `≤ 1,5 s` R0). | `B-50b` | `D-184`, `D-208`, `D-209` | Verifiziert |
| `B-717` | P1 | **`StoreRescoreReader` direkt auf `SSTable V5` (`D-211`, Phase 1 `WS-1` `C1.1`) — blockiert durch `B-545`/`B-360`:** Code-Befund widerlegt das Backlog-Präfix `0x05`: `ChunkRecord` (`contextra-store/src/record.rs:77`) enthält keinen Vektor, `WalOp::PutVector` hat keinen KV-Schlüssel (`record.rs:155,179`; `0x05` in `wal/mfw5.rs:333` ist `WalOp::KvPut`, `PutVector` ist `0x02`), Vollpräzisionsvektoren liegen aktuell nur in `CSG2` (`csg2.rs:562`). Außerdem ist `FlatIndex::new_sq8_only` (`contextra-vector/src/flat.rs:323`) `pub(crate)` und in `VectorConfig`/`VectorReader` noch nicht verdrahtet. Offen nach `B-545` + `B-360`: `StoreRescoreReader` ohne `CSG2`/`mmap`, profilgesteuertes Abschalten auf `Micro`/eMMC, Tests (Recall@10 `≤ 0,01`, bit-identisches Rescoring `B-58`, fehlender/abgeschnittener Record) und RAM-Messung @100k×384d (`−146,5 MiB` Soll). | `B-545`, `B-360` | `D-201`, `D-207`, `D-208`, `D-211` | Statisch geprüft |
| `B-718` | P1 | **Teilweise umgesetzt (`apply/views.rs`, 2026-12-21):** `HNSW_MIN_TAIL = 8_192` durch `contextra_vector::segmented_hnsw::FLAT_TAIL_FLUSH_THRESHOLD` (`4_096`) ersetzt; `due()` prüft `tail >= self.min_tail` ohne `.max(covered / 2)`. Segmentierter `BuildJob::run` / `View::search_into` läuft in `contextra-vector` (`B-359`). **Verifiziert:** Clippy 0 Warnungen, `apply::views::tests` 5/5 grün. **Offen:** Segmentbau/Merge auf `ComputePool` (L2) statt `spawn_blocking`, `rekey_view` über `remap_slots` statt Neuaufbau, Multi-Gen-`ViewSlot` (`MAX_PINNED_GENERATIONS = 8`) + `cascade_plan`-Snapshot, `M-C2`-Messung (`settle_30k_unter_10s`). | `B-359` | `D-208`, `D-211` | Ungeprüft |

## Spezifikationen

### `B-50b`: Eigener `ComputePool` statt `rayon`-in-`tokio` (P1, Code umgesetzt)

- **Stand (umgesetzt):** `src/compute_pool.rs` existiert mit `L1`/`L2`-Permits (`Micro = 1`, `Edge`/`Regulated ≤ 2`, 1-Kern-Bypass) über `tokio::sync::oneshot`. `search/signals.rs` und `engine.rs` nutzen nur noch `compute_pool::{join, par_map}` (0 direkte `rayon::`-Aufrufe außerhalb von `compute_pool.rs`).
- **Offen für Abnahme:** Einzelaufrufer-Baseline aus `B-712` (`engine_end_to_end/search_hybrid_top10_{1,16}_callers` mit `--save-baseline`, Gate `≤ 5 %` Regression).

### `B-26`: Wechsel des Embedding-Modells ohne Neuaufbau

- **Befund.** `reembed_bind_fingerprint` (`src/collection/mod.rs`) lehnt heute mit `ModelMismatch` ab — ein Modellwechsel ist damit unmöglich, ohne die Collection neu anzulegen.
- **Umsetzung (`SPEC` §6.2).** Atomarer Wechsel über eine neue `GenerationId` mit Doppelleser: Die alte Generation bleibt lesbar, während die neue aufgebaut wird; die Suche fragt beide und vereinigt, bis die neue vollständig ist. Erst dann wechselt die Sicht, und erst danach wird die alte Generation freigegeben.
- **Fallstricke.** Dieselbe Cutover-Falle wie unter „Wissen für Änderungen": Ein Pin vor dem Cutover sieht in der umgeschlüsselten Sicht nichts. `pin_with_view` so nutzen, dass die Sicht vor und nach dem Pin dieselbe ist. Während des Doppelleserbetriebs sind Treffer aus zwei Modellen **nicht** vergleichbar — die Fusion muss je Generation getrennt normalisieren, sonst verschiebt der Wechsel stillschweigend das Ranking.
- **Abnahme.** Ein Test, der während eines laufenden Wechsels sucht und für jedes Dokument genau einen Treffer erhält (keine Duplikate aus beiden Generationen).

### `B-707`: Relationen über MCP und CLI

- **Umsetzung.** `relations_of`, `find_paths` und Kaskadenlöschung anbieten. `_ctx.relations` **nicht** aus der rohen Metadatenausgabe von `document_to_json` mitlaufen lassen, sondern als eigenes Feld ausgeben — sonst erscheint ein internes `_ctx.`-Feld in der öffentlichen Antwort.
- **Löschen.** Kaskadenlöschung folgt `D-203`: Für transitive Ableitungen ist Löschen der Standard, nicht Behalten. `delete` bleibt logisches Ausblenden (`Retired`), physische Bereinigung nur über `erase --stage purged`.
- **Messpflicht.** Aufbauzeit und RAM des `RelationIndex` bei 100.000 Chunks messen, bevor der Index als Standard aktiv wird. Ohne diese Zahl ist die `Edge`-RAM-Kappe nicht nachweisbar eingehalten.

### `B-712`: Fehlende Nachweise (Messaufgabe, kein Code)

- **Offen sind genau zwei Zahlen:**
  1. RSS-Spitze von `erase` bei 100.000 Chunks. `scale-100k` misst die Purged-Phase bereits (RSS vorher/Spitze/nachher, p50/p99 je Dokument im Feld `erase`); es fehlt nur der Nachtlauf.
  2. Vorher-Messung des **Einzelaufrufers** in `engine_end_to_end/search_hybrid_top10_1_callers` mit `--save-baseline`. Der gedrosselte Probelauf (0,74 ms bei 1, 3,6 ms bei 16 Aufrufern auf 4 Worker) ist keine Baseline.
- **Abhängigkeit.** `B-50b` ist ohne Punkt 2 nicht abnehmbar — das Gate „höchstens 5 % langsamer bei einem Aufrufer" hat sonst keinen Bezugswert. Diese Messung läuft also **vor** `B-50b`.
- **Regel.** Baselines ändern sich nur mit einer neuen Messung, nie um ein rotes Gate grün zu machen.

## Wissen für Änderungen

- Einziger Schreibweg ist `LsmStorage::submit_commit` (Soll ab `B-713`: `Store::commit`).
- Nach einer Verdichtung bleiben die Datensätze der alten Generation auf der Platte, der Katalog kennt deren Slots nicht mehr (`D-197`).
- Ein laufender `spawn_blocking`-Task lässt sich nicht von außen abbrechen, deshalb die kooperative Frist (`D-186`).
- Kein Hintergrund-Rebuild mit vorläufigen Treffern, solange Taint fehlt (`D-184`).
- `B-703`, `B-704` und `B-706` sind im Code (`6d0283b73`, `2685016d9`, `contextra_engine::search::scope`). Regeln daraus: `source_record` kennt nur die aktuelle Generation, ältere immer seitenweise durchsuchen; `mark_source_purged` nur nach `Purged`; den Suchplatz besitzt der Blocking-Task, nicht der Aufrufer; Pin erst nach dem Warten nehmen; kein `block_in_place`.
- Cutover zwischen Pin und Sicht (`cutover_zwischen_pin_und_sicht_leert_scope_nicht`): Die umgeschlüsselte Sicht macht ihre Slots erst ab der Cutover-Sequenz sichtbar, ein älterer Pin sähe darin nichts. `Collection::pin_with_view` pinnt neu, bis die Sicht vor und nach dem Pin dieselbe ist (`build_scope`, `explain`). Der Test war vorher nicht verdrahtet: `build_scope` feuerte `pin_view_hook` nicht und der Test prüfte nur eine Generation, die nie erreicht wurde.
- Lock-Disziplin (`B-950`-Anteil Engine): `cargo clippy -p contextra-engine --all-targets --locked -- -W clippy::await_holding_lock -W clippy::await_holding_refcell_ref -W clippy::string_slice` ergibt **0 Treffer** (5 `string_slice`-Treffer liegen in `contextra-text/src/tokenizer.rs`). `parking_lot`-Rangordnung: `EngineApplier::views` → `ViewSlotCell::inner` → `CollectionView::{readers,state}` → `VisTable` (Blatt), `ErasureGate` (Blatt); `DocLocks` nutzt 256 einzeln allozierte `Arc<tokio::sync::RwLock<()>>` in streng aufsteigender Reihenfolge (`BTreeSet`). P14-Befund: kein Umbau ohne Messung.

### Übergabe aus `contextra-types` (erledigt)

- `EraseStage::Restricted` ergänzt (`erasure/mod.rs`, Labels in `contextra-mcp` und `contextra-cli`); `MAX_RECORD_BYTES` verweist auf `contextra_types::MAX_RECORD_BYTES_BASE`; `metrics_names.rs` entfernt (`B-701`, kein benannter Leser).
- Offen: `Restricted` wird noch von keinem Pfad erzeugt (kommt mit `LegalHold`/`Hold-DEK`, `D-203`). `decay_factor(_wallclock)` mit `access_count`: kein externer Aufrufer in `rg` gefunden.

### Übergabe Hintergrund-Kalibrierung & Cutover-Isolation (Stand 2026-12-21)

- **Umgesetzt & verifiziert (`apply::` 22/22 grün auf ext4 `TMPDIR=target/tmp`, 8,93 s):**
  - `CollectionView::hnsw_cancel: Arc<AtomicBool>` und `cancel_hnsw_build()` (`src/apply/views.rs`); `maybe_spawn_hnsw_build` übergibt das echte Flag statt `&AtomicBool::new(false)`.
  - `EngineApplier::cancel_all_hnsw_builds()` (`src/apply/mod.rs`), aufgerufen in `Engine::close()` (`src/engine.rs`), sowie `old.cancel_hnsw_build()` in `rekey_cutover_views` nach `slot.publish_cutover(new)` (verhindert unnötiges Halten von Vorgänger-Sichten durch laufende Builds).
  - `maybe_spawn_hnsw_build` nutzt `BuildJob::with_ef_calibration(64, 0xC0FF_EE42)`; `finish_build` übernimmt `ef_cert` atomar ohne Kalibrierung unter `view.state.write()`.
  - Neue Tests: `apply::views::tests::hnsw_build_respects_view_cancel_flag`, `apply::views::tests::hnsw_build_attaches_precomputed_ef_cert`.
- **Am HEAD als erledigt verifiziert:**
  - `read_existing_manifest_under_pin` (`src/collection/mod.rs:1234`) liest nur das KV-Manifest bei `pin.seq_no()` (kein getrenntes Pin/Sicht-Lesen).
  - `CreateCollection` + `BindFingerprint` (`B-55`): bereits ein atomarer WAL-Commit in `Engine::create_collection` und `lsm::actor`.
- **Offene Lücken für nächste Agenten (`D-211`, `SPEC-IMPL-8R`):**
  - `B-718` Rest: Segmentbau/Merge auf `ComputePool` (L2) statt `spawn_blocking`, `rekey_view` über `remap_slots`, `M-C2`-Messung (`settle_30k_unter_10s`), Multi-Gen-`ViewSlot` (`MAX_PINNED_GENERATIONS = 8`) & TSan-/Loom-Nachweis mit zwei überlappenden Cutovern und Pin-Drops.
  - `B-717`: `StoreRescoreReader` direkt auf `SSTable V5` (`qd = 4`, kein `CSG2`) + `FlatIndex::new_sq8_only` verdrahten.
