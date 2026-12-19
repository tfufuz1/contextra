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
| `B-45d` | P3 | Suche in `FlatIndex`, `HnswIndex` und `FilteredIndex` (ACORN) kooperativ abbrechbar machen: `should_stop: &dyn Fn() -> bool`, geprüft alle `DEADLINE_CHECK_STRIDE = 64` Kandidaten. Liefert das bis dahin gültige Teilergebnis. Vertrag: Wurzel, `B-45`. | — | `D-186`, `D-204` | Soll |
| `B-354` | P3 | RaBitQ (`src/quantize_rabitq.rs`, Feature `rabitq`, Default aus, wiederhergestellt aus `b792f7f32`) mit G3/G4-Gate messen: Recall-Verlust ≤ 0,01 bei ≥ 4× kleinerem RAM als SQ8 (SPEC Ring 0, 1.2), Baseline nur mit neuer Messung. | — | `D-200` | Soll |
| `B-355` | P4 | DiskANN (Vamana, Quarantäne `restore/quarantine/10-katc-graph-vector/b792f7f32/…/diskann/`) zurückgestellt: eigenes On-Disk-Format und eigene Persistenz kollidieren mit dem Store-Kern und `#![forbid(unsafe_code)]`; Wiederaufnahme nur als Index-Cache-Datei über den Store mit `O_DIRECT` (kein `mmap`), Gate `RAM ≤ max_ram_mb`. | `B-354` | `D-207` | Soll |
| `B-352` | P3 | `AdaptiveEfStateMachine` (`src/hnsw/adaptive_ef.rs`, derzeit `#[cfg(test)]`) hinter Feature `adaptive-ef` (Default aus) für G3-Schattenmessung freigeben. | `B-45d` | `D-195`, `D-200` | Statisch geprüft |
| `B-53e` | P4 | `API.md` ist veraltet: neu schreiben oder entfernen. README nennt das entfernte Feature `ports-compat`. | — | `D-119` | Statisch geprüft |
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

### `B-45d`: Kooperativer Abbruch in `FlatIndex`, `HnswIndex`, `FilteredIndex` (Vertrag: Wurzel `B-45`)

- **Befund (geprüft).** `grep -rc should_stop crates/contextra-vector/src/` liefert 0 Treffer — die Abbruchprüfung existiert im Crate noch gar nicht. `contextra-vector` ist das **erste** Glied der Kette `vector → engine → contextra → mcp`; ohne diesen Eintrag ist `B-45e` in der Engine nicht startbar.
- **Umsetzung.** `should_stop: &dyn Fn() -> bool` als Parameter der Suchpfade, geprüft alle `DEADLINE_CHECK_STRIDE = 64` **Kandidaten** (nicht alle Schleifendurchläufe — die Prüfung selbst darf den Scan nicht dominieren). Bei Abbruch liefert die Suche das **bis dahin gültige Teilergebnis** plus eine Kennzeichnung, nie einen Fehler und nie eine leere Liste, die wie „nichts gefunden" aussieht.
- **Warum `&dyn Fn`.** Kein Generikum: Die Indizes werden als Trait-Objekte gehalten, und ein zusätzlicher Typparameter würde durch alle Signaturen bis in die Engine wandern. Die virtuelle Abfrage alle 64 Kandidaten ist gegenüber einer Distanzberechnung vernachlässigbar.
- **Roter Test zuerst.** `hnsw_bricht_bei_frist_ab_und_liefert_teilergebnis`: Ein `should_stop`, das nach dem dritten Aufruf `true` liefert, beendet die Suche mit nichtleerem Teilergebnis. Vorher rot, weil der Parameter fehlt.
- **Fallstrick.** Der Abbruch darf **keine** Sichtbarkeits- oder ACL-Prüfung überspringen (`INV-SEARCH-3`): Lieber weniger Treffer als ein Treffer, den der Aufrufer nicht sehen darf. Determinismus bleibt gewahrt, weil die Prüfung an einer festen Kandidatenzahl hängt, nicht an der Uhr.

### `B-354`: RaBitQ messen (Feature `rabitq`, Default aus)

- **Stand.** `src/quantize_rabitq.rs` **existiert** (wiederhergestellt aus `b792f7f32`). Offen ist allein die Messung, kein Code.
- **Gate (G3/G4).** Recall-Verlust `≤ 0,01` bei `≥ 4×` kleinerem RAM als SQ8. Beide Zahlen aus **demselben** Lauf auf demselben Korpus; ein RAM-Gewinn ohne gleichzeitigen Recall-Beleg zählt nicht.
- **Regel.** Baseline nur mit neuer Messung ändern. Bleibt das Gate rot, bleibt das Feature aus — das ist ein zulässiges Ergebnis und kein offener Posten (Ziel 1.2, `D-200`).

### `B-53e`: `API.md`

- Entfernen nach dem zentralen Vertrag `B-53` in der Wurzel-[`BACKLOG.md`](../../BACKLOG.md). Zusätzlich hier: Das `README.md` nennt das **entfernte** Feature `ports-compat` — diese Zeile im selben Commit streichen.

## Wissen für Änderungen

- Wiederaufbauten (`compact_into`, `from_frozen`) laufen mit `tail_limit = usize::MAX` und behandeln `TailFull` als Fehler; `let _ =` auf `VectorWriter::insert` verliert sonst Vektoren bei `Ok` (B-369).
- Nullvektor-Policy (V2): Unter Cosine lehnen Insert (Flat, HNSW, `VectorWriter`) und Suche den Nullvektor mit `InvalidInput` ab (`validate_for_metric`); die Engine weist ihn in `validate_write` vor dem WAL ab und meldet bei ungültiger Query das Vektorsignal als `degraded` (mit `warn!`). Euclidean/DotProduct akzeptieren Null.
- Änderungen am Graphaufbau oder an der Quantisierung brauchen einen Recall-Vergleich gegen `benchmarks/contextra-bench/baseline_recall.json`.
- Der Suchpfad ist strikt lesend. `NaN`, `±∞` und Nullvektoren werden am Eingang fail-closed abgelehnt.
- Größenschranke (B-353): `distance::validate_index_vector` lehnt Vektoren mit `max|xᵢ|²·n·32 > f32::MAX` mit `InvalidInput` ab (Insert und Query, Flat, HNSW, ACORN). `validate_vector` bleibt die reine Endlichkeitsprüfung. Der Cosine-Nenner wird als `sqrt(‖q‖²)·sqrt(‖x‖²)` gebildet. Der erste Insert wird vor `FlatIndex::new` geprüft, damit eine abgelehnte Eingabe die Dimension nicht festlegt. Tests: `tests/overflow_guard.rs`. Die Funktion bleibt `pub(crate)` (Budget `pub fn` ≤ 120 in `registration_gate`).

### Übergabe aus `contextra-types` (`c49b6d543`)

- `index.rs:258` `pub const RECALL_EF_FLOOR: usize = 128` durch `pub use contextra_types::RECALL_EF_FLOOR` ersetzen (R-14, Konstante genau einmal).
