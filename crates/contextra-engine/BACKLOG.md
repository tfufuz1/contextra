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
| `B-717` | P1 | **`StoreRescoreReader` direkt auf `SSTable V5` (`D-211`, Phase 1 `WS-1` `C1.1`) — `DR2-07`, blockiert durch `B-545`:** Code-Befund widerlegt das Backlog-Präfix `0x05`: `ChunkRecord` (`contextra-store/src/record.rs:77`) enthält keinen Vektor, `WalOp::PutVector` hat keinen KV-Schlüssel (`record.rs:155,179`; `0x05` in `wal/mfw5.rs:333` ist `WalOp::KvPut`, `PutVector` ist `0x02`), Vollpräzisionsvektoren liegen aktuell nur in `CSG2` (`csg2.rs:562`). Die Vektorseite steht (`DR2-05`): `VectorConfig::store_raw = false`, `SearchRequest::{rescore, rescore_factor, end_k}`, `RescoreReader::read_vectors_batch`. `src/search/signals.rs` übergibt `candidate_k` als `k` und muss `end_k` setzen, sonst liest der Reader rund 150 statt 32 Vektoren. Offen nach `B-545`: `StoreRescoreReader` ohne `CSG2`/`mmap`, profilgesteuertes Abschalten auf `Micro`/eMMC, Tests (Recall@10 `≤ 0,01`, bit-identisches Rescoring `B-58`, fehlender/abgeschnittener Record) und RAM-Messung @100k×384d (`−146,5 MiB` Soll). | `B-545` | `D-201`, `D-207`, `D-208`, `D-211` | Statisch geprüft |
| `B-718` | P1 | **Teilweise umgesetzt (`apply/views.rs`, 2026-12-21):** `HNSW_MIN_TAIL = 8_192` durch `contextra_vector::segmented_hnsw::FLAT_TAIL_FLUSH_THRESHOLD` (`4_096`) ersetzt; `due()` prüft `tail >= self.min_tail` ohne `.max(covered / 2)`. Segmentierter `BuildJob::run` / `View::search_into` läuft in `contextra-vector` (`B-359`). **Verifiziert:** Clippy 0 Warnungen, `apply::views::tests` 5/5 grün. **Offen:** Segmentbau/Merge auf `ComputePool` (L2) statt `spawn_blocking`, `rekey_view` über `remap_slots` statt Neuaufbau, Multi-Gen-`ViewSlot` (`MAX_PINNED_GENERATIONS = 8`) + `cascade_plan`-Snapshot, `M-C2`-Messung (`settle_30k_unter_10s`). | `B-359` | `D-208`, `D-211` | Ungeprüft |
| `B-720` | P2 | `DR2-08`: Textindex-Nachzug (`src/engine.rs`, `TextRebuild::spawn`) und Suche (`src/collection/mod.rs`, `CollectionHandle::search`) laufen über `tokio::task::spawn_blocking`. Umstellen auf `ComputePool::run` mit `WorkClass::L2` bzw. `L1`; für den Nachzug nicht `try_spawn_background`, sonst geht er bei belegtem Permit verloren. Zuerst `panic_handler` im L1-Pool, dann Suche samt kooperativem `SearchBudget`. Beim Umbau muss die Closure das ganze `RebuildTicket` übernehmen. Roter Test zuerst: belegtes L2-Permit, der Nachzug läuft danach trotzdem. | `B-50b`, für die Frist `B-45e` | `docs/SPEC-IMPL-DR2.md` §1.3, F-11 | Statisch geprüft |
| `B-721` | P2 | `DR2-10`: `src/apply/view_slot.rs`, `ViewSlotCell` hält abgelöste Generationen in `retained` ohne Obergrenze. `RwLock` beibehalten (kein `arc-swap`). In `compact_collection` unter `flush_mutex` und **vor** `submit` `retained.len()` prüfen und `Overloaded` melden, nie nach dem dauerhaften Commit. Roter Test zuerst: viele Pins über mehrere Cutover. | Haken im Store (`src/lsm/ops/cutover.rs`) | `docs/SPEC-IMPL-DR1.md` §1.3, F-11 | Statisch geprüft |
| `B-722` | P3 | `DR2-20`: `src/search/fusion.rs` um `#[non_exhaustive] FusionMode::{WeightedRrf, ConvexCombination}` ergänzen; `ConvexCombination` liefert in 1.0 `CapabilityUnsupported`. Nur der Anker, die Umsetzung ist `B-715`. Roter Test zuerst: `ConvexCombination` ergibt den typisierten Fehler. | — | `docs/SPEC-IMPL-DR2.md`, F-10 | Statisch geprüft |
| `B-723` | P2 | Ableitungsprüfung beim Löschen sieht nur sichtbare Dokumente: `src/collection/relations.rs`, `derived_documents` übergeht mit `DerivedPolicy::{Reject, Keep}` schon ausgeblendete, noch nicht bereinigte Ableitungen, ihre Bytes bleiben unerwähnt. Roter Test: Ableitung erst `delete`, dann Quelle mit `Reject` löschen, die Ableitung muss gemeldet werden. | — | `D-203`, Befund L-10 | Statisch geprüft |
| `B-724` | P2 | Abgelöste Generationen bleiben nach einer Verdichtung liegen (`src/collection/purge.rs`, `old_generation_index`): Die erste Löschung nach Öffnen oder Verdichtung liest sie einmal ganz, weitere nutzen den Index im Speicher. Ziel: nicht mehr gepinnte Generationen physisch abräumen. Roter Test: nach zwei Verdichtungen ohne Pin liefert `older_generations(None)` nichts. | `B-535` (FADE-Löschlauf im Store) | Befund L-13 | Verifiziert |
| `B-725` | P2 | Nebenläufigkeit der Löschwege ist nur mit echten Threads geprüft (`tests/erase_recovery.rs`, `l12_…`), nicht als vollständige Schedules. Loom- oder Shuttle-Modell je Paar aus `delete`, `erase`, `Slots`, `upsert`, Verdichtung und Wiederaufnahme für die Sperrreihenfolge Dokumentsperren vor `ErasureDriver::run`. Roter Test: vertauschte Reihenfolge muss im Modell verklemmen. | `B-553` (Sync-Fassade im Store) | Befund L-12 | Ungeprüft |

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

### Löschkette: Befunde L-01 bis L-14 (Stand 2026-12-22)

Zustandsautomat an einer Stelle: `src/erasure/kernel.rs::drive_job`. Wiederaufnahme und Folgeschritte: `src/collection/resume.rs`. Sperrreihenfolge überall: Dokumentsperren, dann `ErasureDriver::run`.

- **L-01 behoben.** Der Retire-Commit von `erase(Purged)` schreibt eine Absicht `erase-intent:{tenant}:{col}:{doc}`; ein Worker setzt Absichten und offene Aufträge beim Öffnen und mit Backoff fort. Nach `Completed` folgen Quellenzustand, Löschbeleg `erase-receipt:{32 hex}` und erst dann das Verwerfen des Plans. Der Beleg allein ist der Nachweis: Der MAC-Schlüssel des Store-Journals gilt nur für einen Prozess (`B-558`). `erase` mit offenem Rest liefert `DurabilityOutcomeUnknown`, der Auftrag läuft weiter. Tests: `l01_*`, `absicht_ueberbrueckt_die_luecke_vor_dem_auftrag`, `jeder_journalzustand_wird_nach_neustart_beendet` (Neustart nach `Planned`, `Gated`, `Purging`; keine I/O-Fehler in jedem einzelnen Journalschreiben).
- **L-02 behoben.** `Engine::{erasure_backlog, resume_erasures}`, `EngineHealth::{open_erasures, erasure_resume_failures}`. Test: `l02_tausend_loeschungen_unter_leases_ohne_rest`.
- **L-03 behoben.** `EraseTarget::Slots { gen, slots }`, `ExplainResponse::gen`; fremde Generation ergibt `Conflict`. Tests: `l03_*`, `cutover_zwischen_pin_und_sicht_in_slot_owners_ist_konflikt`.
- **L-04 behoben.** `CollectionHandle::erasure_evidence` → `ErasureEvidence::{Active, Pending, Retired, Purged, Unknown}`; ohne Beleg `Unknown`.
- **L-05 behoben.** Der Store meldet `Overloaded` statt eines Fehlers, die Verdichtung wird zurückgestellt und nachgeholt. Test: `l05_*`.
- **L-06, L-07 behoben.** `EraseOptions { reason, policy, derived }`, `EraseOutcome::{exceptions, derived_kept}`. Test: `l07_*`.
- **L-08 teilweise.** Der Plan mit den Klartextschlüsseln verschwindet nach Abschluss aus `erasure/journal.log` (Test `l08_*`). Klartext in `actor_state-*.bin` bleibt: Store `B-554`.
- **L-09 Zusage berichtigt.** `delete` und Verdichtung entfernen keine Bytes, nur `erase(Purged)` und `purge`. Test: `l09_*`.
- **L-10 behoben** bis auf `B-723`: `DerivedPolicy::{Reject, Cascade, Keep}`, Standard `Reject`.
- **L-11 behoben.** `ErasureMarks::confirm_on_disk` (Positivkontrolle vor dem Purge) und `exclude_stored_texts` (Texte lebender Datensätze).
- **L-12 teilweise.** Gemeinsamer Guard mit Halterzählung für alle Löschwege; Schedules offen in `B-725`.
- **L-13 teilweise.** Zweite Löschung liest nur eigene Datensätze; Abräumen offen in `B-724`.
- **L-14** betraf nur Doku.
- **Nebenfund behoben:** `TextRebuild::spawn` erfasste nur das `bool`-Feld des Tickets, jeder Textnachzug galt sofort als gescheitert und beendet, `text_rebuild.wait()` vor dem Cutover wirkte nicht. Test: `text_nachzug_ist_in_health_sichtbar_und_quiesce_meldet_ihn`.
- `EngineApplier::applied_seq` ist ein `Mutex<CommitSeq>` als Blattsperre, damit kein `CommitSeq::from_wire` außerhalb der Dekodierung nötig ist (Gate `d94_from_wire_allowlist_gilt`).
