# Backlog: `contextra-vector`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-vector --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-vector`).
- **Änderungen wirken auf:** `engine`.
- **Neue Kennungen:** `B-350` bis `B-399`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-350` | P1 | **`DR2-06`, Rest: `store_raw` abschalten und streichen.** Der SQ8-only-Betrieb baut und durchsucht HNSW-Segmente ohne eigene Vektoren. Offen: nach `DR2-07` (`engine`, `B-717`: Batch-Lesen über `RescoreReader`, Flush und Umschlüsseln ohne `raw_vector`/`freeze`) den Standard umschalten, dann `store_raw`/`raw: Vec<f32>` in `src/flat.rs` und `VectorData::F32` in `HnswNode` streichen. Vorher gingen Vektoren nach dem Kürzen des WAL verloren. **Aufrufer in `engine`, die noch `f32` aus dem RAM lesen (geprüft 2026-12-24, nur `raw_vector` über `VectorState::raw`, `apply/views.rs:130`):** (1) Flush, `CollectionView::freeze` (`apply/views.rs:737-746`): `raw(slot)?` in `filter_map`, ohne `f32` fehlt jeder Vektor **still** im `FrozenCollectionView`, die Wiederherstellung (`apply/mod.rs:631-632`) legt dann nichts ab; (2) Quellen ersetzen (`collection/relations.rs:322`): Rückfall ohne Vektorschlüssel, ohne `f32` Fehler statt Verlust; (3) Gleichheitsprüfung (`collection/mod.rs:622`): Rückfall ohne Store-Wert, ohne `f32` gilt die Fassung als geändert. Umschlüsseln (`apply/mod.rs:262` → `compact_into`) braucht kein `raw`. `VectorWriter::freeze`/`from_frozen` hatten keinen Aufrufer und sind entfernt. | `B-717` | `docs/SPEC-IMPL-DR2.md` §1.3, §2.2 | Verifiziert |
| `B-359` | P1 | **Rest (segmentierter HNSW), nur Messungen:** (1) `perf record -g` des Einfügepfads (Host: `kernel.perf_event_paranoid = 2`); (2) `M-C2` (`settle_30k_unter_10s`, ignoriert); (3) Recall auf echten Embeddings (`benchmarks/data/fetch_embeddings.sh`, braucht Netz). | `B-717` | `D-208`, `D-211` | Ungeprüft |
| `B-375` | P4 | **Reste nach dem Entfernen des SQ8-Globalquantisierers (`B-373`, erledigt):** `ScalarQuantizer` (`src/quantize/`, öffentlich re-exportiert) hat keinen Produktionsnutzer mehr, nur eigene Tests und `benches/sq8_bench.rs` (`flat.rs` quantisiert selbst). `HnswHotCore::layout_lock` wird exklusiv nur noch von `remap_slots` genommen, das auch `nodes.write` hält und in Produktion auf einer ungeteilten Kopie läuft. | - | Code | Statisch geprüft |
| `B-354` | P4 | RaBitQ: Feature `rabitq` (`src/quantize_rabitq.rs`, Default aus) ist ein Prototyp ohne Indexanbindung. Offen vor jeder Nutzung: Schätzer ohne Korrektur je Vektor; `asymmetric_distance` rotiert die Anfrage je Kandidat neu (O(D²)); Sinnvoll erst nach `DR2-07` (`B-717`); Gate siehe unten. | `B-717` | `D-200` | Statisch geprüft |
| `B-355` | P4 | DiskANN bleibt entfernt (`D-200`, Arch-Gate in `tests/arch/tests/arch.rs` sperrt `src/diskann`). Bester alter Stand ist Commit `f98e124b0`; er ist nicht produktionsreif (eigenes Plattenformat und eigene Persistenz neben dem Store-Kern). Wiederaufnahme nur als Index-Cache-Datei über den Store (`O_DIRECT`, kein `mmap`), Gate `RAM ≤ max_ram_mb`. | `B-354` | `D-200`, `D-207` | Soll |
| `B-356` | P2 | **Rest: `VectorWriter::to_cache`/`from_cache` in der Engine aufrufen** (`B-43e`). Format und Codec stehen (`src/cache_codec.rs`), haben aber noch keinen Produktionsaufrufer. Voraussetzung: `store_raw = false` (`B-350`). Schnittstelle unter „Wissen für Änderungen“. | `B-152`, `B-350`, `B-43e` | `D-207`, `D-211` | Verifiziert |

## Spezifikationen

### `B-350`: `f32` aus dem RAM entfernen (`DR2-06`)

- **Stand.** SQ8-only ist wählbar (`VectorConfig::store_raw = false`), der Standard hält weiter `f32`.
- **SQ8-Graph (`B-350`):** `HnswNode` trägt dann `VectorData::Shared(slot)`; die Distanzen kommen aus den geteilten Seiten des `FlatIndex` (`query_distance` dekodiert, `slot_distance` rechnet im Integer). `compact_into` hängt übernommene Segmente an den neuen Flat-Index um (`ImmutableHnswSegment::remapped`), sonst lägen die Codes doppelt im RAM. `tail_limit`/`TailFull` gelten jetzt auch für SQ8-only. Recall@10 nach Nachbewertung, 6.000 × 48d gehäuft, fester Seed, Debug: Cosinus `f32` 0,998 / SQ8 0,999; Euklid 0,996 / 0,996. Gate: `tests/sq8_only.rs` (3.000 Vektoren). Nicht gemessen: echte Embeddings, RAM.
- **Abdeckung je Segment (`B-366`):** `covered` ist nur die obere Grenze; `View::holes` sind belegte Slots darunter ohne Segment (entstehen allein in `carry_segments`). Der Tail ist `holes` plus alles ab `covered`; `BuildJob::plan_units` baut die Lücken an ihrer Slot-Position ein. Mit Lücken kostet eine Suche eine Bitmap-Kopie von `allowed`, bis der nächste Aufbau veröffentlicht ist.
- **Tests.** Recall@10 gegen `benchmarks/contextra-bench/baseline_recall.json` (Verlust `≤ 0,01` mit Nachbewertung), Speichervergleich.

### `B-354`: RaBitQ (Feature `rabitq`, Default aus)

- **Gate (G3/G4).** Nach den Korrekturen aus der Tabelle und der Indexanbindung: Recall-Verlust `≤ 0,01` bei `≥ 4×` kleinerem RAM als SQ8, beide Zahlen aus **demselben** Lauf.
- **Regel.** Baseline nur mit neuer Messung ändern. Bleibt das Gate rot, bleibt das Feature aus.

## Wissen für Änderungen

- **Ein segmentierter Stand:** `VectorWriter`/`View` mit `PublishCell` ist der segmentierte HNSW; keine zweite Sicht daneben bauen. `View::search_into` sucht bei `allowed <= flat_threshold` selbst exakt.
- **Entfernte Knoten beim Umschlüsseln (`B-374`, erledigt):** `remap_slots` lässt sie als Wegpunkte im Graphen; ihr `f32`-Vektor wird über den Slice genullt und behält die Länge (`Vec::zeroize` leert und bricht Suchen mit „dimension mismatch“). Auf `HnswIndex`-Ebene kann ACORN hinter großen zusammenhängenden Lücken nichts finden; im Betrieb übernimmt `compact_into` nur schwach ausgedünnte Segmente, und `View` hat den exakten Rückfall.
- **Kein globaler Quantisierer im HNSW (`B-373`):** Segmente halten `f32` oder teilen die SQ8-Codes des `FlatIndex` (`VectorData::Shared`). Neuaufbau ist nur `BuildJob`; `HnswIndex::rebuild` gibt es nicht mehr.
- **Zurückgezogene Knoten (`B-370`):** `retired_in_graph` und die Neubauschwelle zählen über `ImmutableHnswSegment::retired_nodes`, nie über den Slot-Bereich (er enthält auch schon ausgelassene Slots).
- **Kalibrierung:** `BuildJob::with_ef_calibration` rechnet `ef` im Aufbau; `publish_build` übernimmt das Zertifikat ohne Rechnen unter der Schreibsperre der Engine.
- **Recall-Sonde:** Gleichverteilte 128d-Zufallsvektoren erreichen beim Standard-`ef = 128` auch mit hnswlib nur 0,63; `hnsw_recall_probe` prüft Parität (Toleranz 0,05) und `>= 0,90` bei `ef = 400`.
- **Graphparameter:** Die Segmente bauen mit `m = 16`, `ef_construction = 200` wie die hnswlib-Referenz. Mit 128 lag der Recall@10 bei 30k Zufallsvektoren und `ef = 400` bei 0,890 (Gate 0,90), mit 200 bei 0,913. Die Release-Gates laufen seit dem 2026-12-25 in `ci.yml`; Aufbauzeit mit 200 ist nicht gemessen.

**Engine-Verdrahtung des Index-Caches (`B-356`/`B-43e`):**

- Schreiben: `VectorWriter::to_cache(&meta) -> Result<Vec<u8>, CacheMiss>`, dann `IndexCache::store(name, meta, &bytes)`; `meta.fingerprint` = BLAKE3 über Store, Mandant, Collection, Generation, Modell, Dimension.
- Laden: `IndexCache::load`, dann `VectorWriter::from_cache(config, dimension, &meta, &bytes)` mit dem **erwarteten** Datenstand; `CacheMiss` = protokollieren und aus dem Store bauen.
- Löschen: `IndexCache::invalidate(name)` vor der Erfolgsmeldung; SQ8-Codes (auch zurückgezogener Slots) sind abgeleitete personenbezogene Daten. Ablauf: `docs/SPEC-IMPL-DR2.md` §4.0.
- `src/codec.rs` trägt nur die Blöcke `CTXF`/`CTXG`.

- **Keine eigenen Dateien (`B-356`):** Das Crate liest und schreibt nichts auf Platte. `contextra-sys` ist nur Dev-Dependency; `tests/arch` (`public_api_gate`) sperrt die Produktionskante. `HnswIndex` kennt nur RAM-Knoten.
- **Umschlüsseln (`B-365`):** `VectorWriter::compact_into` übernimmt Segmente mit höchstens `SEGMENT_TOMBSTONE_REBUILD_RATIO` toten Knoten (gezählt gegen alle Knoten, damit sich Tote nicht anhäufen). Lücken und Doppelbelegungen der Abbildung: `VectorError::{SlotMapMissing, SlotMapDuplicate}`.
- **`ValidatedVec` (`B-250`):** Anfragen und Einfügungen werden an der Grenze einmal geprüft; `FlatIndex::insert_validated` und `HnswIndex::search_acorn{,_into}` verlangen den geprüften Typ. Der HNSW-Einfügepfad (`compute_insert`) prüft weiter selbst, weil ihn auch Wiederaufbauten aus gespeicherten Vektoren nutzen; beim Umbau in `B-350` mitziehen.
- **SQ8-only und Nachbewertung (`DR2-05`):**
  - Öffentlich: `VectorConfig::store_raw` (Standard `true`), `SearchRequest::{rescore, rescore_factor, end_k}` (Felder setzen, keine Builder), `DEFAULT_RESCORE_FACTOR = 3`. Es gilt für `VectorReader`, `VectorWriter` und `VectorIndex`.
  - `RescoreReader::read_vectors_batch(slots, out)`: `slots` aufsteigend und eindeutig, `out` erhält genau einen Eintrag je Slot (sonst Fehler), ein Aufruf je Anfrage. `read_vector` ist die Vorgabe darüber.
  - Nachbewertet werden `max(end_k · rescore_factor, 32)` Kandidaten; Faktor `0` schaltet den Reader ab. `k` ist die Kandidatenzahl, `end_k` das Endergebnis. **`contextra-engine` übergibt heute `candidate_k` als `k`: `DR2-07` muss `end_k` setzen.**
  - Ohne Reader liefert SQ8-only die SQ8-Ränge (Euklid als Wurzel, wie die Metrik).
  - Reader-Fehler, falsche Länge und nicht endliche Werte brechen die Suche ab. Ein `None` behält den Treffer mit Schätzdistanz (`warn!` mit Anzahl): Sichtbarkeit und Löschung regelt nur `allowed`.
  - Nicht nachbewertete Kandidaten folgen hinter der bewerteten Spitze; ihre gemeldete Distanz wird mindestens auf deren schlechteste angehoben (Liste bleibt monoton).
  - `compact_into` überträgt in SQ8-only die Codes bit-identisch (`FlatIndex::remapped`).
  - Die Anfrage wird je Suche einmal geprüft und normiert (`ValidatedVec`); HNSW nimmt `search_validated_prefix_into`.
  - Tests: `tests/sq8_only.rs` (ohne Reader, invertierender Reader, 32 Lesezugriffe in einem Batch bei `k = 10`, fehlender Vektor, Lesefehler, Writer-Betrieb), `flat::sq8_tests`.
- **Bitgleiche Distanzen (`DR2-04`, `EXP-4`):** Jede Nachbewertung im `FlatIndex` läuft über `canonical_rescore_distance` (`f64`, ohne FMA), nie über die schnellen `f32`-Kernel. `tests/exp4_cross_isa.rs` hält feste Digests; den Skalarpfad prüft ein zweiter Lauf mit `CONTEXTRA_SIMD_SCALAR=1`. HNSW gehört nicht zur Zusage.
- Wiederaufbauten (`compact_into`) laufen mit `tail_limit = usize::MAX` und behandeln `TailFull` als Fehler; `let _ =` auf `VectorWriter::insert` verliert sonst Vektoren bei `Ok` (B-369).
- Nullvektor-Policy (V2): Unter Cosine lehnen Insert (Flat, HNSW, `VectorWriter`) und Suche den Nullvektor mit `InvalidInput` ab (`validate_for_metric`); die Engine weist ihn in `validate_write` vor dem WAL ab und meldet bei ungültiger Query das Vektorsignal als `degraded` (mit `warn!`). Euclidean/DotProduct akzeptieren Null.
- Änderungen am Graphaufbau oder an der Quantisierung brauchen einen Recall-Vergleich gegen `benchmarks/contextra-bench/baseline_recall.json`.
- Der Suchpfad ist strikt lesend. `NaN`, `±∞` und Nullvektoren werden am Eingang fail-closed abgelehnt.
- Größenschranke (B-353): `distance::validate_index_vector` lehnt Vektoren mit `max|xᵢ|²·n·32 > f32::MAX` mit `InvalidInput` ab (Insert und Query, Flat, HNSW, ACORN). `validate_vector` bleibt die reine Endlichkeitsprüfung. Der Cosine-Nenner wird als `sqrt(‖q‖²)·sqrt(‖x‖²)` gebildet. Der erste Insert wird vor `FlatIndex::new` geprüft, damit eine abgelehnte Eingabe die Dimension nicht festlegt. Tests: `tests/overflow_guard.rs`. Die Funktion bleibt `pub(crate)` (Budget `pub fn` ≤ 120 in `registration_gate`).

- Feature `adaptive-ef` (Default aus) gibt `hnsw::adaptive_ef` und `search_adaptive_filtered`/`search_adaptive_with_stats` frei (`B-352`); offen ist die G3-Schattenmessung (`INV-ROB-8`) durch den Nutzer.
- Kooperativer Abbruch (`B-45d`, erledigt): `SearchRequest::with_should_stop`, `SearchScratch::stopped()`, Prüfung alle `DEADLINE_CHECK_STRIDE` Kandidaten (`src/stop.rs`), Flat, HNSW/ACORN und Tail. Das Trait `FilteredIndex` blieb unverändert; der Abbruch läuft über `search_acorn_into` und die Fassade. Folgearbeit `B-45e` (Engine) wertet `stopped()` aus. Tests: `tests/deadline_stop.rs`.

## Abgebrochene Prüfwelle 2026-12-26

Arbeit auf Wunsch des Besitzers abgebrochen. Zweig `wt/prod-vector` (`7f2a1403e`, Worktree `../contextra-wt/prod-vector`), **nicht in `main`**. Code für B-376 bis B-380 geschrieben (nur rustfmt).

Nächster Schritt: Zweig auf `main` rebasen, Tests, beide Clippy-Läufe, Zero-Panic-Lauf und Rot-Proben ausführen, erst dann integrieren.

Befunde aus dieser Welle, für `main` offen:

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-376` | P1 | **Panic "capacity overflow" durch große Anfragewerte.** `FlatIndex::candidates_into` (`heap.reserve`) nimmt `k` bzw. `end_k · rescore_factor` unbegrenzt, `HnswIndex::search_acorn_into` (`results.reserve`) das `ef` aus `SearchRequest::with_ef`. Szenario: `FlatIndex::search(q, usize::MAX, …)`, `end_k = usize::MAX`, `with_ef(usize::MAX)`. | - | `SPEC §4` R-1 | Statisch geprüft |
| `B-377` | P2 | **`from_cache` nimmt widersprüchliche Stände an** (`src/cache_codec.rs`): Slots unter `covered` ohne Segment und Lücke sind dann unauffindbar (Teilstand), Zähler werden nur grob geprüft, `ef_cert` und SQ8-Kalibrierungen (`insert_sq8_raw`: `step < 0`, `csum` passt nicht zu den Codes, Überlauf) gar nicht; leere Ebenen erlauben rund 28-fache Arena-Verstärkung. Der Trailer ist ungeschlüsselt. | - | `D-211` | Statisch geprüft |
| `B-378` | P2 | **Löschreste im Heap:** ungenullte Kopien gespeicherter Vektoren bzw. Codes in `calibrate_ef_for_snapshot` (`q`), `Query::code`, `insert_validated` (`norm_buf`), `to_cache` (Flat-Block, Rumpf). | - | Löschkette | Statisch geprüft |
| `B-379` | P3 | **Slot-Grenzen uneinheitlich:** ein wegen `MAX_SLOT_GAP` abgelehnter erster `VectorWriter::insert` legt die Dimension fest; bei vollem Tail meldet eine falsche Dimension `TailFull`; `FlatIndex::remapped` (SQ8-only-`compact_into`) prüft den Abstand nicht. | - | Code | Statisch geprüft |
| `B-380` | P3 | **Messlücken:** `hnsw_bench` `filtered_1pct_k10` misst den Flat-Scan (200 erlaubte Slots ≤ Schwelle 1000), nicht ACORN; ohne Bench: SQ8-only-Suche über Segmente, `to_cache`/`from_cache`, `compact_into`. `HnswColdCore::visited_dead_nodes` wird im heißen Pfad geschrieben und nie gelesen. | - | Code | Statisch geprüft |
| `B-381` | P3 | **`EfCertificate` bei mehreren Segmenten** ist nur gegen das erste Segment kalibriert (`BuildJob::run_on`, `calibrate_ef`), gilt aber als Zertifikat des ganzen Standes. Braucht eine Zusage, was das Zertifikat bedeutet (Aufrufer: `engine`). | `engine` | `VEC-WP-61` | Statisch geprüft |
| `B-382` | P4 | **Kein Fuzz-Ziel für `VectorWriter::from_cache`** (fremde Bytes); heute nur Proptest und Bytekipper in `src/cache_codec_tests.rs`. | - | Code | Statisch geprüft |
