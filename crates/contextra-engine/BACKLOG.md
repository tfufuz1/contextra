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
| `B-43e` | P1 | Clean Open (`≤ 50 ms` `Edge`/`Standard` bzw. `≤ 300 ms` `Micro`, Kaltcache, Spur A Format-unabhängig): Text, Vektor, `MetadataIndex` und `VisTable` aus flachen Index-Snapshots (`covered_seq` + `fingerprint`) laden und ab `covered_seq` nachspielen statt `load_records`-SSTable-Vollscan (auf Format 8 über bestehenden Dateipfad, bei Pfad B später über `IndexCache` `B-536`/`B-713`); Aufbau fehlender Text-/Vektordateien im Hintergrund mit `degraded_signals` (Taint, Rechte und Sichtbarkeit vor erstem Treffer vollständig). | `B-403` | `D-184`, `D-202`, `D-207`, `D-208` | Soll |
| `B-26` | P2 | Wechsel des Embedding-Modells: `reembed_bind_fingerprint` (`src/collection/mod.rs`) lehnt heute mit `ModelMismatch` ab. Atomaren Wechsel über neue `GenerationId` + Doppelleser umsetzen (`SPEC §6.2`). | — | `D-179` | Statisch geprüft |
| `B-707` | P3 | Relationen (`D-202`) über MCP und CLI anbieten: `relations_of`, `find_paths`, Kaskadenlöschung. Dabei `_ctx.relations` aus der rohen Metadatenausgabe (`document_to_json`) nehmen und als eigenes Feld ausgeben. Aufbauzeit und RAM des `RelationIndex` bei 100.000 Chunks messen. | — | `D-202` | Soll |
| `B-712` | P2 | Nachweise zur erledigten Nebenläufigkeitsarbeit: RSS-Spitze von `erase` bei 100.000 Chunks (`scale-100k` misst jetzt eine Purged-Lösch-Phase mit RSS vorher/Spitze/nachher und p50/p99 je Dokument im Feld `erase`; Messwert bei 100.000 steht im Nachtlauf noch aus), (Bench `engine_end_to_end/search_hybrid_top10_{1,16}_callers` in `engine_core_bench` misst die mittlere Latenz je Aufrufer bei 1 und 16 Aufrufern; gedrosselter Probelauf unter iso.sh: 0,74 ms bei 1, 3,6 ms bei 16 Aufrufern auf 4 Worker. Das Gate "höchstens 5 % langsamer bei einem" braucht eine Vorher-Messung des Einzelaufrufers im Nachtlauf (`--save-baseline`).) (Erledigt: 100-Runden-Test `upsert_erase_100_rounds` und Streifen-Deduplizierung `write_many`/`purge_many` in `DocLocks`.) | — | `D-197`, `D-198`, `D-207` | Ungeprüft |
| `B-713` | P2 | Engine auf den neuen Kern umstellen: `EngineApplier` mit geliehenen Werten, Löschkette mit einem Löschlauf, `try_observe`-Stapel mit Spur und Idempotenzschlüssel, Nachbewertung und Anzeigetext aus demselben Record. | `B-152`, `B-535`, `B-43e` | `D-194`, `D-207` | Soll |
| `B-716` | P1 | **Teilstück erledigt (`apply_batches_replay`):** `EngineApplier::apply_batches_replay` überschrieben (parallele Dekodierung + Textanalyse über `compute_pool::par_map`, strikt sequenzielle `CommitSeq`-Apply-Reihenfolge, bitgleicher Differenztest `threads ∈ {1, 2, 8}`). **Offen:** Aufrufer-Umstellung auf `BorrowingScan` (`B-549`, `KvCursor`-Port) und Release-Kaltcache-Messung `crash_open_10k_frames_unter_500ms` (`≤ 500 ms` Standard / `≤ 1,5 s` R0). | `B-50b` | `D-184`, `D-208`, `D-209` | Verifiziert |
| `B-717` | P1 | **`RescoreReader`-Implementierung (CSG2) + Verdrahtung:** `RescoreReader`-Trait (`contextra_vector::RescoreReader`) über `CSG2` implementieren und `FlatIndex::new_sq8_only` aktivieren; danach `store_raw = true` in `contextra-vector` entfernen. | — | `D-201`, `D-207`, `D-208` | Soll |
| `B-718` | P1 | **Adoption `VectorViewSnapshot` in `apply/views.rs`:** Voll-Rebuild ab Slot 0 durch `contextra_vector::segmented_hnsw::{VectorViewSnapshot, SegmentedHnswCell}` ersetzen (`4k→8k→16k→32k` + `Sq8FlatTail`, atomarer `Arc`-Tausch). | — | `D-208` | Soll |
| `B-719` | P2 | **`analyzer_fingerprint`/`search_stoppable`-Verdrahtung:** Beim Öffnen des Textindex `analyzer_fingerprint(&cfg)` mit dem gespeicherten Abdruck vergleichen (bei Abweichung neu bauen) und `search_stoppable` mit `should_stop` aus der Abfragefrist (`D-204`) aufrufen. | — | `D-204`, `D-207` | Statisch geprüft |

## Spezifikationen

### `B-50b`: Eigener `ComputePool` statt `rayon`-in-`tokio` (P1)

- **Befund (statisch geprüft).** `rayon` ist in `Cargo.toml:38` als `rayon = "1"` geführt und direkt aufgerufen: `src/search/signals.rs:41` (`rayon::join` für Vektor- und Textsignal, dokumentiert in Z. 4 und 33), `src/engine.rs` (`use rayon::prelude::*`), `src/collection/mod.rs`. Die Suche läuft über `tokio::task::spawn_blocking` (`src/collection/mod.rs:751`) und ruft darin `n::join` auf. `src/compute_pool.rs` existiert **nicht**. Einen `SearchLimiter` mit `L1_PERMITS`/`L2_PERMITS` gibt es workspace-weit noch nicht.
- **Warum das ein Defekt ist.** Der globale `rayon`-Pool ist unbegrenzt gegenüber dem Profil: `Micro` (1 Kern) bekommt denselben Pool wie `Standard`, und zwei gleichzeitige Suchen teilen sich unkontrolliert alle Kerne. Geschachtelt unter `spawn_blocking` kann ein `n::join` außerdem Tokios Blocking-Threads binden, während die Arbeit auf rayon-Threads wartet — zwei Pools, die nichts voneinander wissen.
- **Umsetzung.**
  1. `src/compute_pool.rs` mit `ComputePool::run(class: WorkClass, f: F) -> R`. Die Klassen trennen L1 (kurz, latenzkritisch) von L2 (lang, nachrangig) und haben getrennte Permits: `Micro` = 1, `Edge`/`Regulated` ≤ 2, `Standard` nach Kernzahl.
  2. Die Trennung vom Tokio-I/O-Executor läuft über `tokio::sync::oneshot`: Der aufrufende Task gibt die Arbeit ab und `await`et den Kanal — **nie** `block_in_place` (das würde den Executor-Thread wieder einspannen).
  3. **1-Core-Bypass:** Bei einem verfügbaren Kern ruft `run` die Funktion direkt auf, statt `n::join` zu verwenden. Zwei verschachtelte `join` auf einem Kern kosten nur Verwaltung.
  4. `rayon` bleibt als Umsetzungsdetail **innerhalb** des Pools zulässig, wird aber nirgends sonst mehr direkt aufgerufen.
- **Roter Test zuerst.** `compute_pool_micro_hat_genau_ein_permit`: Zwei gleichzeitige L1-Aufgaben unter `Micro` laufen nachweislich nacheinander (Zeitstempel über `Clock`, nicht `Instant`). Zweiter Test: Eine L2-Aufgabe verdrängt keine L1-Aufgabe.
- **Abnahme.** `grep -rn 'rayon::' crates/contextra-engine/src/` liefert außerhalb von `compute_pool.rs` 0 Treffer; `engine_end_to_end/search_hybrid_top10_{1,16}_callers` zeigt bei 16 Aufrufern keine Verschlechterung gegenüber der Baseline und bei 1 Aufrufer höchstens 5 % (die Vorher-Messung des Einzelaufrufers steht noch aus, siehe `B-712` — ohne sie ist das Gate nicht bewertbar).
- **Fallstricke.** Kein `.await` innerhalb von `run` (`R-5`). Der Pool darf bei Sättigung **nicht** unbegrenzt einreihen — eine volle Klasse lehnt ab oder wartet mit Frist, sonst entsteht genau die unbegrenzte Queue, die `SPEC` §4 verbietet. Die Frist aus `B-45e` wird kooperativ geprüft, weil ein laufender Blocking-Task von außen nicht abbrechbar ist (`D-186`).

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
