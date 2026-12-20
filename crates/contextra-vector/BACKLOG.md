# Backlog: `contextra-vector`

Offene Arbeit dieses Crates (`D-194`). Regeln und Verträge über mehrere Crates: [`BACKLOG.md`](../../BACKLOG.md) in der Wurzel.

- **Prüfen:** `tools/cc/iso.sh cargo test -p contextra-vector --locked`, danach `cargo clippy` nur für dieses Crate (`-p contextra-vector`).
- **Änderungen wirken auf:** `engine`.
- **Neue Kennungen:** `B-350` bis `B-399`.

## Offen

| ID | Prio | Aufgabe | Wartet auf | Grundlage | Evidenz |
| --- | --- | --- | --- | --- | --- |
| `B-350` | P1 | `FlatIndex` (`src/flat.rs`) und `HnswIndex` in allen Profilen auf SQ8-in-RAM + `f32`-Nachbewertung über `RescoreReader` umstellen (entfernt `raw: Vec<f32>`, real 56,5 MiB für 100k×384d SQ8+HNSW; L1-Rerank auf eMMC abschaltbar). | `B-250` | `D-201`, `D-207`, `D-208` | Statisch geprüft |
| `B-359` | P1 | Segmentiertes HNSW (`src/segmented_hnsw.rs`) statt Voll-Rebuild ab Slot 0 (beseitigt 60–106 s Settle-Klippe und `RwLock`-Churn in `core_insert.rs`): `VectorViewSnapshot` mit max. 4 unveränderlichen Segmenten (`4k→8k→16k→32k`, `MAX_HNSW_SEGMENT_VECTORS = 32_768`) + `Sq8FlatTail` (`≤ 4_096`), Lock-freier ParlayANN-Batch-Build (`B = 512`), `calibrate_ef(64, seed)`, `Patience = 12` und Software-Prefetch `neighbors[i+2]`. Ziel: Settle(30k) `≤ 10 s`, Search p50 `≤ 1,5 ms`. | `B-350` | `D-208` | Soll |
| `B-58b` | P1 | Cross-ISA-Determinismus und L2-Normalisierung: SQ8-Bulk-Scan mit bit-exakter `i32`-Akkumulation + FMA-freies `f64`-Top-`3·k`-Rescoring (`x86_64 == aarch64` SHA-256 bitgleich) sowie L2-Normalisierung beim Insert für `DistanceMetric::Cosine` (~40 % schneller ohne `sqrt()`). Vertrag: Wurzel, `B-58`. | `B-58a`, `B-350` | `D-208` | Soll |
| `B-351` | P2 | Kostenbasierter exakter SQ8-Bitmap-Scan (`|allowed| <= EXACT_SQ8_SCAN_THRESHOLD = 5_000`), ACORN-1 (2-Hop zur Suchzeit, 0 RAM-Aufschlag) / Build-Time-ACORN-γ (Query-`gamma` aus `ScopeConstraint` entfernen). | `B-350` | `D-202` | Soll |
| `B-354` | P3 | RaBitQ (`src/quantize_rabitq.rs`, Feature `rabitq`, Default aus, wiederhergestellt aus `b792f7f32`) mit G3/G4-Gate messen: Recall-Verlust ≤ 0,01 bei ≥ 4× kleinerem RAM als SQ8 (SPEC Ring 0, 1.2), Baseline nur mit neuer Messung. | — | `D-200` | Ungeprüft |
| `B-355` | P4 | DiskANN (Vamana, Quarantäne `restore/quarantine/10-katc-graph-vector/b792f7f32/…/diskann/`) zurückgestellt: eigenes On-Disk-Format und eigene Persistenz kollidieren mit dem Store-Kern und `#![forbid(unsafe_code)]`; Wiederaufnahme nur als Index-Cache-Datei über den Store mit `O_DIRECT` (kein `mmap`), Gate `RAM ≤ max_ram_mb`. | `B-354` | `D-207` | Soll |
| `B-356` | P2 | Persistenz auf den Port `IndexCache` umstellen: SQ8-Codes und Graphtopologie als Bytes liefern, eigenen Dateischreibweg samt `mmap` und Kante zu `contextra-sys` entfernen. Der Graph speichert nur Slots, keine `doc_key` und keine Vektoren; zwei registrierte Locks statt neun. | `B-152`, `B-350` | `D-207` | Soll |

## Spezifikationen

### `B-350`: SQ8-in-RAM + `f32`-Nachbewertung

- **Befund (Statisch geprüft):** `FlatIndex::Page` (`src/flat.rs:149-155`) hält aktuell sowohl `codes: Vec<u8>` als auch `raw: Vec<f32>` im RAM.
- **Umsetzung:**
  1. In `FlatIndex` (und optionalem SQ8-Modus in `HnswIndex`) einen `RescoreReader`-Callback/Trait einführen, der Vollpräzisions-`f32`-Vektoren nur für die Top-`3·k` Kandidaten per `ChunkSlot` nachlädt. Die Quelle bleibt austauschbar: im alten Kern `CSG2`, im neuen der Log-Record (`B-356`).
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

- Wiederaufbauten (`compact_into`, `from_frozen`) laufen mit `tail_limit = usize::MAX` und behandeln `TailFull` als Fehler; `let _ =` auf `VectorWriter::insert` verliert sonst Vektoren bei `Ok` (B-369).
- Nullvektor-Policy (V2): Unter Cosine lehnen Insert (Flat, HNSW, `VectorWriter`) und Suche den Nullvektor mit `InvalidInput` ab (`validate_for_metric`); die Engine weist ihn in `validate_write` vor dem WAL ab und meldet bei ungültiger Query das Vektorsignal als `degraded` (mit `warn!`). Euclidean/DotProduct akzeptieren Null.
- Änderungen am Graphaufbau oder an der Quantisierung brauchen einen Recall-Vergleich gegen `benchmarks/contextra-bench/baseline_recall.json`.
- Der Suchpfad ist strikt lesend. `NaN`, `±∞` und Nullvektoren werden am Eingang fail-closed abgelehnt.
- Größenschranke (B-353): `distance::validate_index_vector` lehnt Vektoren mit `max|xᵢ|²·n·32 > f32::MAX` mit `InvalidInput` ab (Insert und Query, Flat, HNSW, ACORN). `validate_vector` bleibt die reine Endlichkeitsprüfung. Der Cosine-Nenner wird als `sqrt(‖q‖²)·sqrt(‖x‖²)` gebildet. Der erste Insert wird vor `FlatIndex::new` geprüft, damit eine abgelehnte Eingabe die Dimension nicht festlegt. Tests: `tests/overflow_guard.rs`. Die Funktion bleibt `pub(crate)` (Budget `pub fn` ≤ 120 in `registration_gate`).

- `B-352` erledigt: Feature `adaptive-ef` (Default aus) gibt `hnsw::adaptive_ef` und `search_adaptive_filtered`/`search_adaptive_with_stats` frei; 4 Tests (Top-k-Überlappung, Filter, Policy-Validierung, Determinismus). Übergabe: G3-Schattenmessung (`INV-ROB-8`) durch den Nutzer; `insert_sync` ist `pub(crate)`, daher nur Unit-Tests, kein externer Integrationstest.
- Kooperativer Abbruch (`B-45d`, erledigt): `SearchRequest::with_should_stop`, `SearchScratch::stopped()`, Prüfung alle `DEADLINE_CHECK_STRIDE` Kandidaten (`src/stop.rs`), Flat, HNSW/ACORN und Tail. Das Trait `FilteredIndex` blieb unverändert; der Abbruch läuft über `search_acorn_into` und die Fassade. Folgearbeit `B-45e` (Engine) wertet `stopped()` aus. Tests: `tests/deadline_stop.rs`.

### Übergabe `hnsw_recall_probe` (Livelauf 2026-12-20)

`recall_30k_random_at_recommended_ef` war im `stress`-Lauf sechsmal rot: Die Sonde setzte den Wert beim Standard-`ef = 128` nie (Liste ohne 128, Ergebnis 0). Gemessen: Recall@10 = 0,625 bei `ef = 128`, 0,910 bei `ef = 400`, identisch zur hnswlib-Referenz (0,625 / 0,901, `evidence/…/2026-12-12-hnsw-recall/`). Gleichverteilte 128d-Zufallsvektoren sind der Worst Case, das Ziel 0,90 beim Standard-`ef` ist dort auch für die Referenz unerreichbar. Das Gate prüft jetzt Parität zur Referenz (Toleranz 0,05) bei `ef = 128` und Recall ≥ 0,90 bei `ef = 400`. Evidenz: Verifiziert (Release-Lauf grün, Clippy grün).
