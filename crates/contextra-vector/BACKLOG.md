# Backlog: `contextra-vector`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-vector --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-vector`).
- **Änderungen wirken auf:** `engine`.
- **Neue Kennungen:** `B-350` bis `B-399`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-350` | P1 | **`DR2-06`: `f32` aus dem RAM entfernen.** `store_raw`/`raw: Vec<f32>` in `src/flat.rs` und `HnswNode.vector` in `src/hnsw/types.rs` streichen. Reihenfolge zwingend: `B-545` (`store`, Vektor im Datensatz) → `DR2-07` (`engine`, `B-717`: Batch-Lesen über `RescoreReader` und Flush ohne Rohvektoren) → dieser Eintrag. Sonst gehen Vektoren nach dem Kürzen des WAL verloren, weil heute nur der RAM-Bestand (`freeze`) sie in den Flush bringt. Bis dahin bleibt `store_raw = true` Standard. Recall des SQ8-Graphbaus vorher messen. | `B-545`, `B-717` | `docs/SPEC-IMPL-DR2.md` §1.3, §2.2 | Statisch geprüft |
| `B-359` | P1 | **Rest (segmentierter HNSW):** (1) `perf record -g` des Einfügepfads (Host: `kernel.perf_event_paranoid = 2`); (2) Messung `M-C2`; (3) `SegmentedHnswCell`/`remapped` in `engine` verdrahten (`B-718`). Cargo-Abnahme für `remapped`, `deep_clone` und den segmentierten Pfad ist erfolgt (2026-12-22: Suite, beide Clippy-Läufe, Exit 0). | `B-717` | `D-208`, `D-211` | Verifiziert |
| `B-354` | P4 | RaBitQ: Feature `rabitq` (`src/quantize_rabitq.rs`, Default aus) ist ein Prototyp ohne Indexanbindung. Offen vor jeder Nutzung: Schätzer ohne Korrektur je Vektor; `asymmetric_distance` rotiert die Anfrage je Kandidat neu (O(D²)); Sinnvoll erst nach `DR2-07` (`B-717`); Gate siehe unten. | `B-717` | `D-200` | Statisch geprüft |
| `B-355` | P4 | DiskANN bleibt entfernt (`D-200`, Arch-Gate in `tests/arch/tests/arch.rs` sperrt `src/diskann`). Bester alter Stand ist Commit `f98e124b0`; er ist nicht produktionsreif (eigenes Plattenformat und eigene Persistenz neben dem Store-Kern). Wiederaufnahme nur als Index-Cache-Datei über den Store (`O_DIRECT`, kein `mmap`), Gate `RAM ≤ max_ram_mb`. | `B-354` | `D-200`, `D-207` | Soll |
| `B-356` | P2 | **Vektorhälfte (Bytes-Codec ohne Port) angelegt (`src/codec.rs`, 2026-12-21):** `FlatIndex::{encode, decode, fingerprint}` (`CTXF`, nur SQ8-Codes + `Sq8Params`), `HnswTopologyCodec::{encode, decode, fingerprint}` (`CTXG`, nur Slots + `deleted_nodes` + Nachbarlisten, PII-frei), `EncodedView` / `SegmentedHnswCell::{encode, fingerprint}` (`CTXV`). `BLAKE3`-Trailer, Längen-/Überlaufprüfung vor jeder Allokation, Roundtrip-, Golden- und Proptest-Unit-Tests. `B-361` behoben (6/6 `codec::tests` grün). **Offen:** Verdrahtung auf den `IndexCache`-Port (`B-152`, Welle 2), Entfernung von `MmapIndex`/Kante zu `contextra-sys`.  **Rest, statisch erhoben (2026-12-23):** Aus `persistence/` (`MmapIndex`, `HnswHeader`, `NodeRecord`, `OpenMode`, `BlockCacheStats`, Re-Export `durable`) sowie `flush_segment`/`open_segment` hat außerhalb des Crates nichts einen Aufrufer im Workspace; nur eigene `tests/`, `benches/`, `fuzz/`. Die Kante zu `contextra-sys` bleibt bis dahin nötig (`persistence/mod.rs`, `error.rs` `From<DurableError>`, `index.rs::flush_segment`, Snapshot-Schreiben in `hnsw/`). | `B-152`, `B-350` | `D-207`, `D-211` | Verifiziert |
| `B-362` | P4 | Mit `CONTEXTRA_SIMD_SCALAR=1` sind zwei Tests rot: `distance::tests::test_compute_distance_f32_bytes_equivalence` (Skalarprodukt bei 768 Dimensionen, Abweichung 1,6e-5) und `golden_distance_oracle::test_bytes_kernel_equivalence_golden_table` (64 Dimensionen, über 1e-6). Byte-Pfad und Slice-Pfad summieren im Skalarkern verschieden. Ursache im Skalarkern von `contextra-simd` (`B-253`): Slice-Pfad vier Bahnen, Byte-Pfad sequenziell. Suchergebnisse sind nicht betroffen, sie laufen über `canonical_rescore_distance`. | `B-253` (simd) | `DR2-05`, isolierter Lauf 2026-12-22 | Verifiziert |
| `B-363` | P3 | Feature `mmap` entfernen (`Cargo.toml`, `src/persistence/{source,mmap}.rs`, `src/hnsw/types.rs`, `tests/pread_path_test.rs`): von niemandem aktiviert, von keiner CI übersetzt, durch `D-196` Nr. 4 verboten. | — | `D-196`, `D-211` | Statisch geprüft |
| `B-364` | P4 | Nur von Tests genutzt: `acorn::compute_gamma_edge_budget`, `ACORN_BUILD_GAMMA`, `ACORN_M_BETA`; `NaiveReferenceIndex` gehört nach `tests/`. Vor dem Entfernen den Widerspruch auflösen: `docs/SPEC.md` führt ACORN-γ für `Standard`/`Regulated` als optional, `docs/SPEC-IMPL-DR2.md` §3.1 legt ACORN-1 für alle Profile fest. | — | `D-208` | Statisch geprüft |
| `B-365` | P2 | Öffentliche Umschlüsselung des `VectorWriter` samt HNSW-Segmenten: `VectorWriter::compact_into` übernimmt nur Vektoren, der Graph wird nach jeder Verdichtung neu gebaut. `ImmutableHnswSegment::remapped` und `remap_slots` gibt es schon, aber nur `pub(crate)`. Gebraucht wird ein Weg `(old_to_new, keep) -> VectorWriter`, der Segmente mit genug lebenden Knoten übernimmt. Roter Test: nach dem Umschlüsseln ist `covered > 0` und die Treffer gleichen dem Flat-Scan. | — | `B-718` (engine), `D-208` | Statisch geprüft |
| `B-366` | P3 | `VectorWriter::carry_segments` (`src/index.rs`) übernimmt nur ein Präfix, weil `View::covered` eine Präfixgrenze ist. Ist schon das erste Segment zu stark ausgedünnt (typisch bei Aufbewahrungsfristen: die ältesten Daten gehen zuerst), fallen auch alle folgenden in den Tail und werden neu gebaut. Lösung: Abdeckung je Segment statt Präfix (Tail als Bitmap der ungedeckten Slots). | — | `B-365`, `D-208` | Statisch geprüft |

## Spezifikationen

### `B-350`: `f32` aus dem RAM entfernen (`DR2-06`)

- **Stand.** SQ8-only ist wählbar (`VectorConfig::store_raw = false`), der Standard hält weiter `f32`.
- **Mit zu lösen.** SQ8-only hat heute keinen HNSW-Graphen (`build_job` liefert `None`, `tail_limit` greift nicht), `freeze`/`raw_vector` liefern nichts, `flush_segment` lehnt ab. Der Graphbau muss die SQ8-Codes lesen; `max_layer` auf `u32` (`size_of::<HnswNode>() <= 16`).
- **Tests.** Recall@10 gegen `benchmarks/contextra-bench/baseline_recall.json` (Verlust `≤ 0,01` mit Nachbewertung), Speichervergleich.

### `B-351`: SQ8-Crossover & ACORN-1 / Build-Time-ACORN-γ

- **Umsetzung:**
  1. Ist `allowed.len() <= EXACT_SQ8_SCAN_THRESHOLD` (`5_000`), direkt `exact_sq8_bitmap_scan(allowed, query)` ausführen (`100 %` Recall, null Graph-Fragmentierung).
  2. Darüber: `ACORN-1` (Standard-HNSW `m = 16`, 2-Hop-Expansion zur Suchzeit über `allowed`) für `Edge`; `ACORN-γ` mit festem Build-Time-`γ = 2, M_β = 32` für `Standard`/`Regulated`. Query-Time-`gamma` aus `ScopeConstraint` entfernen.
- **Tests:** Differenztest bei 1 % Selektivität gegen `NaiveReferenceIndex`: `100 %` Recall im Crossover, `>= +0,05` Recall@10 bei ACORN-1 gegenüber Nachfilterung.

### `B-354`: RaBitQ (Feature `rabitq`, Default aus)

- **Gate (G3/G4).** Nach den Korrekturen aus der Tabelle und der Indexanbindung: Recall-Verlust `≤ 0,01` bei `≥ 4×` kleinerem RAM als SQ8, beide Zahlen aus **demselben** Lauf.
- **Regel.** Baseline nur mit neuer Messung ändern. Bleibt das Gate rot, bleibt das Feature aus.

## Wissen für Änderungen

- **`ValidatedVec` (`B-250`):** Anfragen und Einfügungen werden an der Grenze einmal geprüft; `FlatIndex::insert_validated` und `HnswIndex::search_acorn{,_into}` verlangen den geprüften Typ. Der HNSW-Einfügepfad (`compute_insert`) prüft weiter selbst, weil ihn auch Wiederaufbauten aus gespeicherten Vektoren nutzen; beim Umbau in `B-350` mitziehen.
- **SQ8-only und Nachbewertung (`DR2-05`):**
  - Öffentlich: `FlatIndex::new_sq8_only`, `VectorConfig::store_raw` (Standard `true`), `SearchRequest::{rescore, rescore_factor, end_k}` (Felder setzen, keine Builder), `DEFAULT_RESCORE_FACTOR = 3`. Es gilt für `VectorReader`, `VectorWriter` und `VectorIndex`.
  - `RescoreReader::read_vectors_batch(slots, out)`: `slots` aufsteigend und eindeutig, `out` erhält genau einen Eintrag je Slot (sonst Fehler), ein Aufruf je Anfrage. `read_vector` ist die Vorgabe darüber.
  - Nachbewertet werden `max(end_k · rescore_factor, 32)` Kandidaten; Faktor `0` schaltet den Reader ab. `k` ist die Kandidatenzahl, `end_k` das Endergebnis. **`contextra-engine` übergibt heute `candidate_k` als `k`: `DR2-07` muss `end_k` setzen.**
  - Ohne Reader liefert SQ8-only die SQ8-Ränge (Euklid als Wurzel, wie die Metrik).
  - Reader-Fehler, falsche Länge und nicht endliche Werte brechen die Suche ab. Ein `None` behält den Treffer mit Schätzdistanz (`warn!` mit Anzahl): Sichtbarkeit und Löschung regelt nur `allowed`.
  - Nicht nachbewertete Kandidaten folgen hinter der bewerteten Spitze; ihre gemeldete Distanz wird mindestens auf deren schlechteste angehoben (Liste bleibt monoton).
  - `compact_into` überträgt in SQ8-only die Codes bit-identisch (`FlatIndex::remapped`).
  - Die Anfrage wird je Suche einmal geprüft und normiert (`ValidatedVec`); HNSW nimmt `search_validated_prefix_into`.
  - Tests: `tests/sq8_only.rs` (ohne Reader, invertierender Reader, 32 Lesezugriffe in einem Batch bei `k = 10`, fehlender Vektor, Lesefehler, Writer-Betrieb), `flat::sq8_tests`.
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
  - **Backlog-Abweichung zu `126 → 112`:** In `src/` liegen 120 nicht-optionale `pub fn` + 6 optionale in `quantize_rabitq.rs` (Summe 126). Ein Token-Audit über `crates/`, `tests/`, `benchmarks/`, `tools/` zeigte **nur 2** nicht-optionale, nicht feature-gated `pub fn` ohne jeglichen Aufrufer außerhalb `src/` (`layer_rng` jetzt `pub(crate)`, `VectorError::is_recoverable_by_rebuild` mit `DR2-05` entfernt, um Platz für `new_sq8_only` im Budget zu schaffen). 32 weitere werden von `tests/`, `benches/` oder `fuzz/` als externe Crate-Nutzer aufgerufen. `search_adaptive_filtered`/`search_adaptive_with_stats` sind Feature-gated (`adaptive-ef`, `B-352`) und bleiben `pub`.
  - **`AP-2` (`B-359`):** `HnswIndex::deep_clone`, `FlatIndex::remapped`, `ImmutableHnswSegment::remapped`, `VectorViewSnapshot::remapped` und `SegmentedHnswCell::remapped` ergänzt. `SlotTable::active_bounds` und `HnswIndex::active_slot_bounds` ergänzt. `HnswIndex::remap_slots` markiert entfernte Slots zusätzlich als `deleted_nodes` und setzt `node.doc_id = ChunkSlot(u32::MAX)` (Bug-Fix: verhinderte potenzielle Geistertreffer bei altem `allowed`-Bitmap). `#[expect(dead_code)]` auf `ImmutableHnswSegment::remap_slots` entfernt. 2-Thread-Test `remapped_bitgleich_nicht_mutierend_und_concurrent_sicher` in `src/segmented_hnsw.rs`.
  - **`AP-3` (`B-356` Vektorhälfte):** Neues Modul `src/codec.rs` (`CTXF` für SQ8-Only-`FlatIndex`, `CTXG` für PII-freie `HnswTopologyCodec` ohne Vektoren/`doc_key`, `CTXV` für `EncodedView`/`SegmentedHnswCell`). Alle Decoder prüfen `MAX_CODEC_*`, `checked_*`, Magic, Version und `BLAKE3`-Trailer **vor** jeder Allokation. Roundtrip-, Fingerprint-, Fehler-, Golden- und Proptest-Tests enthalten.
- **`AP-4` (`B-354` RaBitQ):** **Ungeprüft** (keine swap-freie Messumgebung mit `MemorySwapMax=0`, `n ≥ 5`, `< 85 °C` in dieser Session verfügbar; keine Baseline verändert).
- **Offene Reste:** `B-717`/`B-718`/`B-152` Verdrahtung in Welle 2. Cargo-/Clippy-Abnahme und `R-12`-Rotprobe für `registration_gate` sind nachgeholt (2026-12-22).

### Übergabe `V-02 / V-01 / V-05` (Stand 2026-12-21)

- **Umgesetzt & verifiziert:** Lock-Trennung in `insert_sync` (`compute_insert` außerhalb `write_mutex`), deterministische Batch-Parallelisierung `insert_batch_sync` (bitgleich für Threadzahl 1, 2, 8; Test `batch_build_bitgleich_fuer_threads_1_2_8`), segmentierter `BuildJob::run` + `View::search_into` in `src/index.rs`, `remap_slots` (O(n) mit `Zeroize` für entfernte Slots), `benchmarks/data/fetch_embeddings.sh` (`intfloat/multilingual-e5-small`, 384d, SHA-256-Prüfung).
- **Offene Lücken / Ungeprüft:**
  - `perf record -g` auf `target/release/deps/hnsw_insert_bench-3f6d4d23368db43e` blockiert durch Host-Kernel `kernel.perf_event_paranoid = 2` (sowohl `cpu/cycles/Pu` als auch `cpu-clock:u`).
  - `benchmarks/data/fetch_embeddings.sh` nicht ausgeführt (kein Netzwerkzugang in Sandbox); reale Embedding-Recall-Matrix (`V-05`) steht aus.
  - `remap_slots` ohne Produktionsaufrufer (`compact_into(&self, ...)` darf geteilte `Arc`-Segmente nicht unter `&self` mutieren).
  - `B-717`: `StoreRescoreReader`-Verdrahtung und SQ8-only in `contextra-engine` noch offen (`D-211`).

### Übergabe Hintergrund-Kalibrierung (`B-359`, Stand 2026-12-21)

- **Umgesetzt & verifiziert (via `contextra-engine` `apply::` 22/22 grün):**
  - `calibrate_ef_for_snapshot(...)` in `src/index.rs` extrahiert (inkl. Selbsttreffer-Ausschluss und `target_reached`); wird von `VectorWriter::calibrate_ef` und optional von `BuildJob::run` (`BuildJob::with_ef_calibration(sample_count, seed)`) genutzt und prüft `cancel` kooperativ.
  - `BuiltGraph` transportiert `ef_cert: Option<EfCertificate>`; `VectorWriter::publish_build` übernimmt das Zertifikat atomar ohne Kalibrierung unter der Engine-Schreibsperre.

### Übergabe `hnsw_recall_probe` (Livelauf 2026-12-20)

`recall_30k_random_at_recommended_ef` war im `stress`-Lauf sechsmal rot: Die Sonde setzte den Wert beim Standard-`ef = 128` nie (Liste ohne 128, Ergebnis 0). Gemessen: Recall@10 = 0,625 bei `ef = 128`, 0,910 bei `ef = 400`, identisch zur hnswlib-Referenz (0,625 / 0,901, `evidence/…/2026-12-12-hnsw-recall/`). Gleichverteilte 128d-Zufallsvektoren sind der Worst Case, das Ziel 0,90 beim Standard-`ef` ist dort auch für die Referenz unerreichbar. Das Gate prüft jetzt Parität zur Referenz (Toleranz 0,05) bei `ef = 128` und Recall ≥ 0,90 bei `ef = 400`. Evidenz: Verifiziert (Release-Lauf grün, Clippy grün).
