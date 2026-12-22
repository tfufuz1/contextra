# Backlog: `contextra-vector`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-vector --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-vector`).
- **Änderungen wirken auf:** `engine`.
- **Neue Kennungen:** `B-350` bis `B-399`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-350` | P1 | **Crate-Anteil umgesetzt (`RescoreReader`, `FlatIndex::new_sq8_only`, schneller `u8×i8→i32`-Pfad in `ScalarQuantizer::asymmetric_dist`, vektorisiertes `euclidean_distance_sq_f32_u8`).** Offen: `store_raw = true`-Altverhalten und `raw: Vec<f32>` vollständig entfernen, sobald `contextra-engine` (`B-717`) `StoreRescoreReader` direkt auf `SSTable V5` verdrahtet hat (`D-211`). | `B-717` | `D-201`, `D-207`, `D-208`, `D-211` | Verifiziert |
| `B-359` | P1 | **Teilweise umgesetzt (`src/segmented_hnsw.rs`, `src/index.rs`, `src/hnsw/{core_insert,core_search,slot_table,types}.rs`, `src/flat.rs`, 2026-12-21):** `insert_batch_sync`, Lock-Trennung, segmentierter `BuildJob::run`, `View::search_into`. **Neu (Welle 1):** Nicht-mutierendes `deep_clone` (`HnswIndex`), `remapped(&self, old_to_new)` auf `ImmutableHnswSegment`, `FlatIndex`, `VectorViewSnapshot` und `SegmentedHnswCell`; `remap_slots` markiert entfernte Slots zusätzlich als `deleted_nodes` + `ChunkSlot(u32::MAX)` (verhindert Geistertreffer bei altem `allowed`-Bitmap) und hat kein `expect(dead_code)` mehr. Test `remapped_bitgleich_nicht_mutierend_und_concurrent_sicher` (2 Threads). `tests/{hnsw_alloc,flat_alloc}.rs` auf `contextra_sys::counting_alloc::CountingAlloc` umgestellt (`0 unsafe`). `layer_rng` auf `pub(crate)` zurückgestuft (`120 → 119` nicht-optionale `pub fn`). **Offen:** Cargo-Abnahme (wartet auf `iso.sh`), `perf record -g` (`kernel.perf_event_paranoid = 2`), `M-C2`, Verdrahtung in `B-718`. | `B-717` | `D-208`, `D-211` | Statisch geprüft |
| `B-360` | P1 | **Blocker für `B-717` (`StoreRescoreReader` / `sq8_only` in `contextra-engine`):** `FlatIndex::new_sq8_only` (`src/flat.rs:323`) ist `pub(crate)`, nicht `pub`, und `VectorConfig`/`VectorReader` (`src/index.rs`) bieten noch keine Option für `store_raw = false` bzw. keinen optionalen `Option<&dyn RescoreReader>`-Parameter in der öffentlichen Such-API. | — | `D-207`, `D-208`, `D-211` | Statisch geprüft |
| `B-354` | P3 | RaBitQ (`src/quantize_rabitq.rs`, Feature `rabitq`, Default aus, wiederhergestellt aus `b792f7f32`) mit G3/G4-Gate messen: Recall-Verlust ≤ 0,01 bei ≥ 4× kleinerem RAM als SQ8 (SPEC Ring 0, 1.2), Baseline nur mit neuer Messung. | — | `D-200` | Ungeprüft |
| `B-355` | P4 | DiskANN (Vamana, Quarantäne `restore/quarantine/10-katc-graph-vector/b792f7f32/…/diskann/`) zurückgestellt: eigenes On-Disk-Format und eigene Persistenz kollidieren mit dem Store-Kern und `#![forbid(unsafe_code)]`; Wiederaufnahme nur als Index-Cache-Datei über den Store mit `O_DIRECT` (kein `mmap`), Gate `RAM ≤ max_ram_mb`. | `B-354` | `D-207` | Soll |
| `B-356` | P2 | **Vektorhälfte (Bytes-Codec ohne Port) angelegt (`src/codec.rs`, 2026-12-21):** `FlatIndex::{encode, decode, fingerprint}` (`CTXF`, nur SQ8-Codes + `Sq8Params`), `HnswTopologyCodec::{encode, decode, fingerprint}` (`CTXG`, nur Slots + `deleted_nodes` + Nachbarlisten, PII-frei), `EncodedView` / `SegmentedHnswCell::{encode, fingerprint}` (`CTXV`). `BLAKE3`-Trailer, Längen-/Überlaufprüfung vor jeder Allokation, Roundtrip-, Golden- und Proptest-Unit-Tests. `B-361` behoben (6/6 `codec::tests` grün). **Offen:** Verdrahtung auf den `IndexCache`-Port (`B-152`, Welle 2), Entfernung von `MmapIndex`/Kante zu `contextra-sys`. | `B-152`, `B-350` | `D-207`, `D-211` | Verifiziert |

## Spezifikationen

### `B-350`: SQ8-in-RAM + `f32`-Nachbewertung

- **Befund (Statisch geprüft):** `FlatIndex::Page` (`src/flat.rs:149-155`) hält aktuell sowohl `codes: Vec<u8>` als auch `raw: Vec<f32>` im RAM.
- **Umsetzung:**
  1. In `FlatIndex` (und optionalem SQ8-Modus in `HnswIndex`) einen `RescoreReader`-Callback/Trait einführen, der Vollpräzisions-`f32`-Vektoren nur für die Top-`3·k` Kandidaten per `ChunkSlot` direkt aus `SSTable V5` nachlädt (`B-717`, `D-211`; kein `CSG2`-Wegwerfcode).
  2. In allen Profilen wird `raw: Vec<f32>` im RAM-Index nicht mehr gehalten (`codes` + `Sq8Params` = ~38,1 MiB + ~18,4 MiB HNSW-Topologie = **56,5 MiB real** bei 100k×384d; in `Micro` ≤ 50k×384d ≈ 19,1 MiB Flat-SQ8). Auf eMMC im L1-Pfad ist das Disk-Rerank abschaltbar.
- **Tests:** Recall@10-Differenztest gegen `baseline_recall.json` (Verlust `≤ 0,01` mit Rescoring) sowie RSS-Vergleichstest (Reduktion um > 60 % Vektor-RAM).

### `B-351`: SQ8-Crossover & ACORN-1 / Build-Time-ACORN-γ

- **Umsetzung:**
  1. Ist `allowed.len() <= EXACT_SQ8_SCAN_THRESHOLD` (`5_000`), direkt `exact_sq8_bitmap_scan(allowed, query)` ausführen (`100 %` Recall, null Graph-Fragmentierung).
  2. Darüber: `ACORN-1` (Standard-HNSW `m = 16`, 2-Hop-Expansion zur Suchzeit über `allowed`) für `Edge`; `ACORN-γ` mit festem Build-Time-`γ = 2, M_β = 32` für `Standard`/`Regulated`. Query-Time-`gamma` aus `ScopeConstraint` entfernen.
- **Tests:** Differenztest bei 1 % Selektivität gegen `NaiveReferenceIndex`: `100 %` Recall im Crossover, `>= +0,05` Recall@10 bei ACORN-1 gegenüber Nachfilterung.

### `B-354`: RaBitQ messen (Feature `rabitq`, Default aus)

- **Stand.** `src/quantize_rabitq.rs` **existiert** (wiederhergestellt aus `b792f7f32`). Offen ist allein die Messung, kein Code.
- **Gate (G3/G4).** Recall-Verlust `≤ 0,01` bei `≥ 4×` kleinerem RAM als SQ8. Beide Zahlen aus **demselben** Lauf auf demselben Korpus; ein RAM-Gewinn ohne gleichzeitigen Recall-Beleg zählt nicht.
- **Regel.** Baseline nur mit neuer Messung ändern. Bleibt das Gate rot, bleibt das Feature aus — das ist ein zulässiges Ergebnis und kein offener Posten (Ziel 1.2, `D-200`).

## Wissen für Änderungen

- **Bitgleiche Distanzen (`DR2-04`, `EXP-4`):** Jede Nachbewertung im `FlatIndex` läuft über `canonical_rescore_distance` (`f64`, ohne FMA), nie über die schnellen `f32`-Kernel. `tests/exp4_cross_isa.rs` hält feste Digests; den Skalarpfad prüft ein zweiter Lauf mit `CONTEXTRA_SIMD_SCALAR=1`. HNSW gehört nicht zur Zusage.
- Wiederaufbauten (`compact_into`, `from_frozen`) laufen mit `tail_limit = usize::MAX` und behandeln `TailFull` als Fehler; `let _ =` auf `VectorWriter::insert` verliert sonst Vektoren bei `Ok` (B-369).
- Nullvektor-Policy (V2): Unter Cosine lehnen Insert (Flat, HNSW, `VectorWriter`) und Suche den Nullvektor mit `InvalidInput` ab (`validate_for_metric`); die Engine weist ihn in `validate_write` vor dem WAL ab und meldet bei ungültiger Query das Vektorsignal als `degraded` (mit `warn!`). Euclidean/DotProduct akzeptieren Null.
- Änderungen am Graphaufbau oder an der Quantisierung brauchen einen Recall-Vergleich gegen `benchmarks/contextra-bench/baseline_recall.json`.
- Der Suchpfad ist strikt lesend. `NaN`, `±∞` und Nullvektoren werden am Eingang fail-closed abgelehnt.
- Größenschranke (B-353): `distance::validate_index_vector` lehnt Vektoren mit `max|xᵢ|²·n·32 > f32::MAX` mit `InvalidInput` ab (Insert und Query, Flat, HNSW, ACORN). `validate_vector` bleibt die reine Endlichkeitsprüfung. Der Cosine-Nenner wird als `sqrt(‖q‖²)·sqrt(‖x‖²)` gebildet. Der erste Insert wird vor `FlatIndex::new` geprüft, damit eine abgelehnte Eingabe die Dimension nicht festlegt. Tests: `tests/overflow_guard.rs`. Die Funktion bleibt `pub(crate)` (Budget `pub fn` ≤ 120 in `registration_gate`).

- `B-352` erledigt: Feature `adaptive-ef` (Default aus) gibt `hnsw::adaptive_ef` und `search_adaptive_filtered`/`search_adaptive_with_stats` frei; 4 Tests (Top-k-Überlappung, Filter, Policy-Validierung, Determinismus). Übergabe: G3-Schattenmessung (`INV-ROB-8`) durch den Nutzer; `insert_sync` ist `pub(crate)`, daher nur Unit-Tests, kein externer Integrationstest.
- Kooperativer Abbruch (`B-45d`, erledigt): `SearchRequest::with_should_stop`, `SearchScratch::stopped()`, Prüfung alle `DEADLINE_CHECK_STRIDE` Kandidaten (`src/stop.rs`), Flat, HNSW/ACORN und Tail. Das Trait `FilteredIndex` blieb unverändert; der Abbruch läuft über `search_acorn_into` und die Fassade. Folgearbeit `B-45e` (Engine) wertet `stopped()` aus. Tests: `tests/deadline_stop.rs`.

### Übergabe Welle 1 (`AP-1` / `AP-2` / `AP-3`, Stand 2026-12-21)

- **Umgesetzt (Evidenz: Statisch geprüft — Cargo wegen `iso.sh` Exit 75 / `< 2500 MiB` frei unter paralleler Last noch nicht abgeschlossen):**
  - **`AP-1` (`B-952`/`WS-7`):** `tests/hnsw_alloc.rs` und `tests/flat_alloc.rs` auf `contextra_sys::counting_alloc::CountingAlloc` umgestellt (`0 unsafe`, kein `#![allow(unsafe_code)]`). `layer_rng` in `src/types.rs` auf `pub(crate)` zurückgestuft und Re-Export in `src/lib.rs` entfernt.
  - **Backlog-Abweichung zu `126 → 112`:** In `src/` liegen 120 nicht-optionale `pub fn` + 6 optionale in `quantize_rabitq.rs` (Summe 126). Ein Token-Audit über `crates/`, `tests/`, `benchmarks/`, `tools/` zeigte **nur 2** nicht-optionale, nicht feature-gated `pub fn` ohne jeglichen Aufrufer außerhalb `src/` (`layer_rng` jetzt `pub(crate)`, `VectorError::is_recoverable_by_rebuild` belassen weil `pub(crate)` ohne internen Aufrufer `dead_code` erzeugen würde). 32 weitere werden von `tests/`, `benches/` oder `fuzz/` als externe Crate-Nutzer aufgerufen. `search_adaptive_filtered`/`search_adaptive_with_stats` sind Feature-gated (`adaptive-ef`, `B-352`) und bleiben `pub`.
  - **`AP-2` (`B-359`):** `HnswIndex::deep_clone`, `FlatIndex::remapped`, `ImmutableHnswSegment::remapped`, `VectorViewSnapshot::remapped` und `SegmentedHnswCell::remapped` ergänzt. `SlotTable::active_bounds` und `HnswIndex::active_slot_bounds` ergänzt. `HnswIndex::remap_slots` markiert entfernte Slots zusätzlich als `deleted_nodes` und setzt `node.doc_id = ChunkSlot(u32::MAX)` (Bug-Fix: verhinderte potenzielle Geistertreffer bei altem `allowed`-Bitmap). `#[expect(dead_code)]` auf `ImmutableHnswSegment::remap_slots` entfernt. 2-Thread-Test `remapped_bitgleich_nicht_mutierend_und_concurrent_sicher` in `src/segmented_hnsw.rs`.
  - **`AP-3` (`B-356` Vektorhälfte):** Neues Modul `src/codec.rs` (`CTXF` für SQ8-Only-`FlatIndex`, `CTXG` für PII-freie `HnswTopologyCodec` ohne Vektoren/`doc_key`, `CTXV` für `EncodedView`/`SegmentedHnswCell`). Alle Decoder prüfen `MAX_CODEC_*`, `checked_*`, Magic, Version und `BLAKE3`-Trailer **vor** jeder Allokation. Roundtrip-, Fingerprint-, Fehler-, Golden- und Proptest-Tests enthalten.
- **`AP-4` (`B-354` RaBitQ):** **Ungeprüft** (keine swap-freie Messumgebung mit `MemorySwapMax=0`, `n ≥ 5`, `< 85 °C` in dieser Session verfügbar; keine Baseline verändert).
- **Offene Reste:** Vollständige Cargo-/Clippy-Abnahme nachholen, sobald `iso.sh` wieder `≥ 2500 MiB` sieht; R-12-Rotprobe für `registration_gate` nachholen; `B-717`/`B-718`/`B-152` Verdrahtung in Welle 2.

### Übergabe `V-02 / V-01 / V-05` (Stand 2026-12-21)

- **Umgesetzt & verifiziert:** Lock-Trennung in `insert_sync` (`compute_insert` außerhalb `write_mutex`), deterministische Batch-Parallelisierung `insert_batch_sync` (bitgleich für Threadzahl 1, 2, 8; Test `batch_build_bitgleich_fuer_threads_1_2_8`), segmentierter `BuildJob::run` + `View::search_into` in `src/index.rs`, `remap_slots` (O(n) mit `Zeroize` für entfernte Slots), `benchmarks/data/fetch_embeddings.sh` (`intfloat/multilingual-e5-small`, 384d, SHA-256-Prüfung).
- **Offene Lücken / Ungeprüft:**
  - `perf record -g` auf `target/release/deps/hnsw_insert_bench-3f6d4d23368db43e` blockiert durch Host-Kernel `kernel.perf_event_paranoid = 2` (sowohl `cpu/cycles/Pu` als auch `cpu-clock:u`).
  - `benchmarks/data/fetch_embeddings.sh` nicht ausgeführt (kein Netzwerkzugang in Sandbox); reale Embedding-Recall-Matrix (`V-05`) steht aus.
  - `remap_slots` ohne Produktionsaufrufer (`compact_into(&self, ...)` darf geteilte `Arc`-Segmente nicht unter `&self` mutieren; 2 `dead_code`-Warnungen in `--lib --tests`).
  - `B-350`/`B-717`: `StoreRescoreReader`-Verdrahtung direkt auf `SSTable V5` und Aktivierung von `FlatIndex::new_sq8_only` in `contextra-engine` noch offen (`D-211`).

### Übergabe Hintergrund-Kalibrierung (`B-359`, Stand 2026-12-21)

- **Umgesetzt & verifiziert (via `contextra-engine` `apply::` 22/22 grün):**
  - `calibrate_ef_for_snapshot(...)` in `src/index.rs` extrahiert (inkl. Selbsttreffer-Ausschluss und `target_reached`); wird von `VectorWriter::calibrate_ef` und optional von `BuildJob::run` (`BuildJob::with_ef_calibration(sample_count, seed)`) genutzt und prüft `cancel` kooperativ.
  - `BuiltGraph` transportiert `ef_cert: Option<EfCertificate>`; `VectorWriter::publish_build` übernimmt das Zertifikat atomar ohne Kalibrierung unter der Engine-Schreibsperre.

### Übergabe `hnsw_recall_probe` (Livelauf 2026-12-20)

`recall_30k_random_at_recommended_ef` war im `stress`-Lauf sechsmal rot: Die Sonde setzte den Wert beim Standard-`ef = 128` nie (Liste ohne 128, Ergebnis 0). Gemessen: Recall@10 = 0,625 bei `ef = 128`, 0,910 bei `ef = 400`, identisch zur hnswlib-Referenz (0,625 / 0,901, `evidence/…/2026-12-12-hnsw-recall/`). Gleichverteilte 128d-Zufallsvektoren sind der Worst Case, das Ziel 0,90 beim Standard-`ef` ist dort auch für die Referenz unerreichbar. Das Gate prüft jetzt Parität zur Referenz (Toleranz 0,05) bei `ef = 128` und Recall ≥ 0,90 bei `ef = 400`. Evidenz: Verifiziert (Release-Lauf grün, Clippy grün).
