# Implementierungsspezifikation `contextra-vector`

| Feld | Wert |
| --- | --- |
| Crate | `crates/contextra-vector` (Ring 0, Klasse A) |
| Repository-Stand | `main` @ `dd639cc` (11.12.2026), Revision 2 (ersetzt Stand `5b38220` vom 09.12.2026); Befunde F02–F08 am HEAD gegengeprüft und **unverändert offen** |
| Autor-Rolle | Principal Rust Engineer (Durability, Concurrency, RAG-Speicherkerne) |
| Rang | Arbeitsvorlage für `crates/contextra-vector/PLAN.md` (Rang 4). Sie ersetzt weder SPEC noch Register. |
| Basis | `docs/SPEC.md` §3.1, §5.3–5.5, §6.9, §8.3, §10.2; `D-35`, `D-43`, `D-53`, `D-70`, `D-72`, `D-88`, `D-92`, `D-95`, `D-98`, `D-99`, `D-102`, `D-122`, `D-130`, `D-132` |

> **Verifikationsgrenze.** In der Analyseumgebung gab es keine Rust-Toolchain. Ich habe nichts gebaut und keinen Test ausgeführt. Alle Befunde stammen aus dem Lesen von Dokumentation, `Cargo.toml` und Quellcode am genannten Commit. Jeder Befund trägt eine Fundstelle und einen Nachweistest. WP-00 legt zuerst die ausgeführte Baseline fest. Wo ein Befund vor dem Nachweis nur vermutet ist, steht „zu bestätigen“.

---

## 1. Zusammenfassung

Das Änderungsprotokoll in `PLAN.md` §15 meldet die Schritte 1–7 als erledigt. Der Code zeigt: Es gibt `FlatIndex`, `VectorIndex`, 20-%-Neuaufbau und `flush_segment`/`open_segment`, aber im Zustand eines **Prototyps**. Mehrere grüne Gate-Tests belegen weniger, als ihr Name verspricht.

Die fünf wichtigsten Lücken, nach Risiko geordnet:

1. **50 von 55 Integrationstests laufen nie.** `Cargo.toml` setzt `autotests = false` und registriert nur 5 `[[test]]`. Dazu gehören `deletion_zeroize_test`, `durable_gate`, `mmap_malformed_data_test`, `recall` und `persistence_mutation_matrix_test`. Die CI sieht sie nicht (`VEC-F01`).
2. **Persistenz erfüllt den Vertrag aus SPEC §6.9 nicht.** Das Segment `VSEG` v1 enthält nur `f32`, hat keine SQ8-Codes und keine Blockprüfsummen. Der Writer baut das ganze Payload im RAM. `open_segment` kopiert alle Vektoren auf den Heap und quantisiert sie neu. Der HNSW-Graph und `covered` gehen verloren (`VEC-F02`, `VEC-F03`).
3. **Der Löschpfad blockiert und löscht nicht.** `VectorIndex::delete` ruft `delete_sync` und damit inline `rebuild_sync()` im Applier-Thread auf. Der `FlatIndex` behält Roh-`f32` und SQ8-Code ohne Zeroize (`VEC-F04`).
4. ~~**ACORN ist in der Fassade nicht verdrahtet.**~~ Behoben mit WP-22: `search_allowed_sync` traversiert mit ACORN-Pre-Filter, der Flat-Rückfall greift nur bei Unterfüllung (`VEC-F05`).
5. **Es gibt kein Nebenläufigkeitsmodell.** `insert`, `delete` und `build_hnsw_prefix` nehmen `&mut self`. Hintergrundaufbau mit Zeigertausch und Tail-Backpressure (`D-70`) fehlen (`VEC-F06`, `VEC-F07`).

Hinzu kommen eine vermutlich gebrochene Engine-Kante (`HnswErasure` existiert nicht mehr), doppelte Port-Typen samt `SystemTime::now()`, ein ungeeichter SQ8-Bereich und fehlende Gates auf echten Embeddings.

Die Spezifikation liefert **24 Arbeitspakete in 6 Wellen** (§8) und **6 Entscheidungsfragen** (§10), weil `SPEC`, Register und Plattenformat nur nach Rückfrage geändert werden dürfen.

---

## 2. Normative Anforderungen (Soll)

| Nr. | Anforderung | Quelle |
| --- | --- | --- |
| N-1 | Flat-Scan über SQ8-Codes mit `f32`-Rescoring der Top `max(2·k, 64)` ist Grundpfad. Unter `flat_threshold` (Ziel 20 000, `E-V1`) gibt es keinen Graphen. | SPEC §8.3, `D-70`, `D-122` |
| N-2 | Suche = `HNSW([0, covered)) ∪ Flat([covered, next_slot))`, beide gegen `allowed`. Ein Commit wartet nie auf den HNSW-Einbau. Tail-Grenze 8 192, darüber Backpressure. | SPEC §6.9 „Vektor“, `D-70` |
| N-3 | Gefiltert: (A) `|allowed| ≤ flat_threshold` ⇒ exakt flach über `allowed`. (B) sonst ACORN mit Nachfüllen. Liefert (B) nach `ef` Pops weniger als k, Rückfall auf (A). | SPEC §8.3, `D-122` |
| N-4 | HNSW-Suche strikt lesend. Sampling per `try_write`, thread-lokaler `SearchScratch` mit Epoch-`VisitedSet`, `ef_search ≥ 2·k`, 0 Allokationen im Steady State. | `D-43` |
| N-5 | Löschen: Reparatur der Eingangsnachbarn (2-Hop, Diversitäts-Heuristik, deterministische Entry-Point-Nachfolge). Ab 20 % gelöschter Knoten Neuaufbau im Hintergrund. Der alte Graph bleibt bis zur Veröffentlichung aktiv. | `D-122` |
| N-6 | Sichtbarkeit nur über `&RoaringBitmap` aus `QueryScope`. „Kein Index führt eigene Tombstones oder Versionsprotokolle.“ | SPEC §6.9 „Ein Slot-Raum“ |
| N-7 | Vektorsegmente: `f32` + SQ8, slot-geordnet, Teil des verschmolzenen Flush, per `mmap`, Prüfsumme je Block beim ersten Zugriff. Kein HNSW-Aufbau vor der ersten Antwort. HNSW-Snapshot optional mit `covered`. | SPEC §6.9, `D-69`, `D-80` |
| N-8 | G1-gesperrte Slots erhalten im Flush keine Nutzbytes. Segmentdateien ≤ 64 MiB (Teildateien je Slot-Bereich). Scanner-Nachweis mit Positivkontrolle. | `D-98`, `D-99`, `D-102` |
| N-9 | `compact()` Phase A erzeugt kompaktierte Vektorsegmente und HNSW der Generation `g+1` samt `old_to_new`. | SPEC §5.4, `D-86` |
| N-10 | NaN/Inf ⇒ `InvalidInput` beim Einfügen. | `D-130`, Schritt 4 |
| N-11 | Ring 0: synchron, kein `tokio`, kein `block_on`, `unsafe` nur in `sys`/`simd`. Zeit nur über `Clock`, Zufall nur über `Rng`. Kein `HashMap`/`HashSet` aus `std`. | `D-72`, SPEC §4, `clippy.toml` |
| N-12 | Formatwechsel bis 1.0 ohne Migration, Altbestand ⇒ typisierter Fehler. | `D-92` |
| N-13 | Zero-Panic: kein `unwrap`/`expect`/`panic!`/`[]`-Indexierung im Produktionscode, `-F` verbietet `#[allow]`. | SPEC R-1, `D-85` |
| N-14 | Ziel nach Umbau: ≤ 70 Dateien in `src`, ≤ 120 `pub fn`. | `D-132`, `PLAN` §9 |

**Gates (SPEC §10.2 / `PLAN` §12):**

| Gate | Schwelle |
| --- | --- |
| Flat 20k×384 SQ8 + Rescoring (B-8) | p50 ≤ 1 ms |
| HNSW `search_k10` 100k×384 | p50 ≤ 150 µs |
| Gefilterte Suche 1 % | ≤ 150 µs (Ist laut Plan: 809 µs) |
| Recall@10 auf echten Embeddings, Flat und HNSW | ≥ 0,95 |
| Recall@10 nach 20 % Löschung | ≥ 0,95 |
| Insert-p99 10k vs. 100k (T-18/D-70) | ≤ 1,5× |
| Kaltstart 100k Chunks ohne Modell | ≤ 1 s |
| 8 Threads Lese-Skalierung | ≥ 5,5× |
| Allokationen je Suche (dhat) | 0 im Steady State |

---

## 3. Ist-Analyse

### 3.1 Struktur und Kennzahlen (gezählt am HEAD)

| Größe | Ist | Ziel |
| --- | --- | --- |
| Dateien in `src/` | 36 (12 065 Zeilen) | ≤ 70 ✔ |
| `pub fn` in `src/` | 111 (Gate `pub_fn_and_file_budget`) | ≤ 120 ✔ |
| Testdateien in `tests/` | 18 (nach VEC-WP-00; vorher 55) | alle in der CI ✔ |
| davon registriert (`[[test]]` oder Modul in `integration.rs`) | 18 ✔ (Gate `registration_gate`) | alle |
| Benches | 5 (4 tote gelöscht, `hnsw_bench` neu über `VectorIndex`) | `E-V1`…`E-V3` fehlen in `contextra-bench` |
| Größte Dateien | `hnsw/core_rebuild.rs` 1 740, `hnsw/types.rs` 1 138 Zeilen | – |

Modulbild: `flat.rs` (neu), `index.rs` (neu, Fassade), `hnsw/` (reif, aber mit Altpfaden), `acorn/`, `quantize/`, `persistence/` (Altformat `HNSW` v3 plus neues `VSEG`), `compute_pool.rs`, `types.rs`.

### 3.2 Reifegrad je Fähigkeit

Marker nach `D-107`: E entschieden · C Code · T Test · M Messung.

| Fähigkeit | E | C | T | M | Befund |
| --- | --- | --- | --- | --- | --- |
| Flat-Scan SQ8 + Rescoring | ✔ | ◐ | ◐ | ✗ | SQ8 je Vektor (`lo`, `step`, `‖x̂‖²`), asymmetrische Grobdistanz ohne Offset (WP-20). |
| `VectorIndex` HNSW + Tail | ✔ | ◐ | ◐ | ✗ | Union vorhanden. `VectorReader`/`VectorWriter` mit atomarem `publish` (WP-12, Loom `L-VEC-1`). `covered: u32` als Präfix, `tail_limit` mit `InsertOutcome::TailFull` (WP-13). `plan_build`/`BuildJob::run`/`publish_build` (WP-14). |
| ACORN + exakter Rückfall | ✔ | ✔ | ✔ | ◐ | ACORN-1-Pre-Filter (2-Hop, Expansion ≤ `2·m`) in `search_allowed_sync`; Rückfall (A) nur bei Unterfüllung, Zähler `VectorStats::acorn_fallback_total` (WP-22). Umschaltgrenze `E-V3` offen (WP-51). |
| Löschreparatur + Neuaufbau 20 % | ✔ | ◐ | ◐ | ✗ | `VectorWriter::retire` ist reine Buchführung, der veröffentlichte Graph bleibt unverändert (`I-VEC-6`); `plan_build` plant ab 20 % (`D-122`). `retire_sync` nur noch in Graph-Tests. |
| Synchroner Kern (kein `async`/`.await`/`block_on`, kein `ComputePool`) | ✔ | ✔ | ✔ | – | WP-11 erledigt (Gate `vec_wp11_kein_async_im_kern`); Staging nur noch `cfg(test)`. |
| Lint-/Regel-Gate (kein `allow`, keine Wanduhr) | ✔ | ✔ | ✔ | – | `F09`-Teil Clock/allow erledigt (WP-01). |
| Port-Typen, `ChunkSlot`-Adressierung (dichte `SlotTable`) | ✔ | ✔ | ✔ | – | `F09`-Teil WP-10 erledigt. |
| Persistenz an den Flush gebunden | ✔ | ◐ | ◐ | ✗ | Format erfüllt N-7/N-8 nicht (`F02`, `F03`). |
| Zeroize / Löschkette | ✔ | ◐ | ✗ | ✗ | Test `deletion_zeroize_test` läuft nicht (`F01`, `F04`). |
| Recall auf echten Embeddings | ✔ | ✗ | ✗ | ✗ | Nur synthetische Cluster-Fixtures (`F10`). |

---

### 3.3 Revision 2: Abgleich mit dem HEAD `dd639cc` (11.12.2026)

| Befund | Stand | Beleg am Code |
| --- | --- | --- |
| F01 Tests nicht registriert | **erledigt** (WP-00) | `tests/registration_gate.rs`, 20 Testdateien, `autotests = false` bewusst |
| F09 Altpfade/Port-Typen | **teilweise erledigt** (WP-01, 10a–c, 11) | `Clock`/`Rng`/`MetricsSink` aus `ports`, `ChunkSlot` statt `DocId`, `ComputePool` entfernt. Staging-Testschicht und `TxId` entfernt (11.12.2026, §13.1); `clock.rs` bleibt (deterministische Standard-Uhr), `batch.rs` intern |
| F02 Segmentformat | **offen** | `index.rs`: `SEGMENT_MAGIC = *b"VSEG"`, `flush_segment`/`open_segment` (Zeilen 287/329) |
| F03 Öffnen kopiert, kein HNSW | **offen** | `open_segment` kopiert in den Heap; das Scheinsignal `was_rebuilt_on_open` (konstant `false`) ist mit WP-12 entfernt, Test prüft `hnsw_covered() == 0` |
| F04 Löschen blockiert | **teilweise** | `delete_sync` (Inline-`rebuild_sync`) entfernt; Writer-Pfad `retire` → `plan_build`. Offen: `rebuild_sync` im `HnswIndex` selbst (WP-30/31) |
| F05 ACORN nicht in der Fassade | behoben (WP-22) | `HnswIndex::search_acorn` (`hnsw/acorn_filtered.rs`) |
| F06/F07 Nebenläufigkeit, Tail | **erledigt** | WP-12…14: `VectorReader`, `VectorWriter`, `covered: u32`, `TailFull`, `BuildJob`. `retire` verändert den geteilten Graphen nicht mehr. Loom `L-VEC-2` und `deletion_ghost_pointer_proptest` vorhanden |
| F08 SQ8-Kalibrierung | **erledigt** | Bestätigt (Kosinus-Recall@10 = 0,028 vor der Korrektur); WP-20 |
| Engine-Kante (F09) | **veraltet** | `contextra-engine/src` nutzt `contextra_vector` nicht mehr (Wurzel §3.2); der Anschluss ist Wurzel `P8.4` |
| `rand` | **erledigt** (11.12.2026, nur noch dev) | `Cargo.toml: rand` ohne `rand::` im `src` (Wurzel `RP-1`: nach `[dev-dependencies]`) |
| `memmap2` | **erledigt** (11.12.2026, Typ `sys::ReadOnlyMap`) | `persistence/mmap.rs:15` nutzt `memmap2` direkt (Feature `mmap`), während `sys` `mmap_readonly`/`SealedMap` bietet; Ziel: nur `sys` |
| **Format-Konflikt VSEG v2 ↔ `CSG2`** | **neu, Rückfrage** | `store/src/csg2.rs` ist bereits der Container „für abgeleitete Segmente (Vektor, Text, Sichtbarkeit)“ mit 64-Byte-Header, Blöcken, CRC-32 je Block, BLAKE3 im Footer, optionaler AEAD, `slot_lo/slot_hi`, `dim`, `count`, Vektorsegment mit SQ8- und f32-Region. Ein zweites Plattenformat `VSEG` v2 (§5.4) dupliziert das (Wurzel I-21, `D-69`, Store-Plan WPS-02). **Empfehlung:** `VSEG` entfällt als Plattenformat; `vector` liefert `FrozenVectors` (§5.2) und einen `SegmentView` über `CSG2`-Blöcke. §5.4 gilt nur noch als Anforderungsliste (`QPARAMS`, `PRESENT`, Blocksummen) an `CSG2` (Rückfrage `E-3` neu gefasst). Bis zur Entscheidung kein Schritt WP-40…42 beginnen. |

### SPEC-HO (Einarbeitung 14.12.2026)

Original: `docs/research/spec-haertung-optimierung.md` (informativ, Rang 7).

| Paket | E | C | T | M |
| --- | --- | --- | --- | --- |
| B2 (VEC-WP-60, 61) | ✔ (Ziel-Recall offen) | ✗ | ✗ | – |
| B3 (VEC-WP-62) | ✔ | ✗ | ✗ | – |
| B2 Format (VEC-WP-63) | – (wartet auf Entscheidung) | ✗ | ✗ | – |

## 4. Befundregister

Priorität: **P0** blockiert Korrektheit, Durability oder Löschgarantie. **P1** blockiert Zielarchitektur oder Gates. **P2** Qualität und Pflege.

### VEC-F01 (P0) Der Großteil der Tests läuft nicht

- **Beleg.** `Cargo.toml`: `autotests = false`, genau 5 `[[test]]`-Blöcke (`mmap_toctou_test`, `integration`, `loom_quantizer_race_test`, `concurrency_quantizer_test`, `flat_recall`). In `tests/` liegen 55 Dateien. Nicht registriert sind unter anderem `deletion_zeroize_test`, `deletion_ghost_pointer_proptest`, `durable_gate`, `durable_save`, `mmap_malformed_data_test`, `mmap_open_mode_test`, `persistence_mutation_matrix_test`, `recall`, `recall_vs_brute_force`, `filtered_selectivity_recall`, `sq8_rerank_recall`, `hnsw_rebuild_search_consistency`, `reconstruction_attack_test`, `poisoning`.
- **Folge.** Die Gates aus `D-43` und die Löschgarantien (`INV-VEC-ZEROIZE-1`, `INV-VEC-CONNECTIVITY-1`) sind faktisch unbelegt. Ein Teil der Dateien ist vermutlich veraltet (`vector_candidate_stream`, `hnsw_scanner_purge_test`, `header_v4_migration_test` gehören zu entfernten Pfaden). Der Rest muss laufen.
- **Nachweis.** `cargo test -p contextra-vector --locked -- --list` zeigt je Datei die Testzahl. Ein Skript gleicht die Dateien in `tests/` mit den registrierten Zielen ab (Gate, siehe `VEC-00`).

### VEC-F02 (P0) Segmentformat `VSEG` v1 verfehlt den Vertrag

- **Beleg.** `index.rs`: `flush_segment` schreibt `slot_u32 ‖ f32[dim]` je Vektor, kein SQ8. Das Payload wird als `Vec<u8>` vollständig im RAM gebaut. Ein einziger BLAKE3 deckt das gesamte Payload ab. Header 56 Byte, 3 reservierte Bytes, keine Slot-Bereichsgrenzen, kein Quantisierer, keine Präsenz-Bitmap. Ausgabe nur als eine Datei `vec_seg_{id:08}.bin` ohne Größenschnitt.
- **Folge.** `N-7` (SQ8 im Segment, Blockprüfsummen, `mmap`) und `N-8` (64-MiB-Teildateien, G1-Slots ohne Nutzbytes) sind nicht erfüllbar. Ein Flush großer Collections hält die gesamte Collection zusätzlich im RAM.
- **Fehlerklassen.** Formatfehler werden als `VectorError::Io(String)` gemeldet, obwohl `FormatError` und `CorruptKind` existieren. Das verhindert typisierte Quarantäne-Zähler (SPEC §6.9 „Start“).

### VEC-F03 (P0) `open_segment` ist kein Kaltstart ohne Aufbau

- **Beleg.** `open_segment` mappt die Datei, berechnet BLAKE3 über das **gesamte** Payload (Lesen aller Seiten beim Öffnen), kopiert danach jeden Vektor in einen Heap-Puffer und ruft `index.insert` auf. Dabei wird jeder Vektor erneut quantisiert. Die `mmap`-Zuordnung ist am Funktionsende wieder weg. `rebuilt_on_open` wird nie auf `true` gesetzt, das Feld ist eine Konstante.
- **Folge.** Kaltstart ist O(N·d) mit voller Heap-Kopie (100k×384×4 B ≈ 154 MB zusätzlich). HNSW und `covered` sind nach dem Öffnen leer. Ein Hintergrundjob, der sie neu aufbaut, fehlt (`F06`).
- **Test-Schwäche.** `restart_without_rebuild` vergleicht nach dem Öffnen nur den Top-1-Treffer und prüft das konstante Flag. Er läuft wegen `covered = 0` auf dem Flat-Pfad und beweist keinen HNSW-Kaltstart.

### VEC-F04 (P0) Löschen: blockierend und ohne physisches Entfernen

- **Beleg 1.** `core_search.rs` (`delete_sync`, um Zeile 596): nach `do_delete` folgt bei `is_rebuild_required()` ein synchroner `rebuild_sync()` im aufrufenden Thread. `VectorIndex::delete` ruft das direkt. Der Applier (einziger Schreiber, SPEC §6.9) steht dann für die Dauer eines Vollaufbaus. Das widerspricht `D-122`/`PLAN` §5 („Hintergrund-Thread, Zeigertausch“) und `D-70` („Commit wartet nie“).
- **Beleg 2.** `VectorIndex::delete` berührt den `FlatIndex` nicht. Roh-`f32` (`MmapF32.data`) und SQ8-Code bleiben im RAM. Ein Slot-Reuse ist ausgeschlossen (`D-88`), aber `compact`/`erase` haben keine Funktion, die Bytes tatsächlich zu entfernen und zu nullen. `slot_order` wächst unbegrenzt.
- **Beleg 3.** Der Zeroize im HNSW (`HnswIndex::remove`) nullt nur die RAM-Knoten. Kopien im Flat-Speicher und in Segmenten bleiben. Das untergräbt die Garantiegrenze Nr. 3 in SPEC §5.5 (Scanner-Nachweis auf Vektorsegmenten).
- **Klarstellung zu `N-6`.** Die SPEC sagt „kein Index führt eigene Tombstones“. `D-122` verlangt Tombstone-Zähler für Reparatur und 20-%-Schwelle. Das ist ein scheinbarer Widerspruch (`E-1`, §10). Empfehlung: Sichtbarkeit bleibt ausschließlich bei `allowed`. Der Graph führt nur einen **Buchführungs-Marker** für Reparatur und Neuaufbau-Schwelle.

### VEC-F05 (P1) ACORN nicht an `VectorIndex` angeschlossen

- **Beleg.** `VectorIndex::search` ruft `HnswIndex::search_allowed_sync`. Diese Funktion traversiert mit `ef` ungefiltert, wirft danach Treffer außerhalb von `allowed` weg und bricht bei `k` ab. Die ACORN-Traversierung liegt in `hnsw/acorn_filtered.rs` (async, `FilteredIndex`) bzw. `search_filtered_internal` und wird von der Fassade nicht aufgerufen. Das Modul `acorn/` wird nur von `hnsw/` und Tests gelesen.
- **Folge.** Bei Selektivität 1–50 % und `|allowed| > flat_threshold` liefert die Traversierung zu wenige Treffer. Die Fassade fällt dann auf den vollständigen Flat-Scan über **alle** erlaubten Slots zurück (O(N)). Das verfehlt Gate „1 % ≤ 150 µs“ und `D-122` (B). `E-V3` ist nicht messbar.
- **Nachweis.** Test `acorn_path_used_above_threshold`: Zähler am Flat-Fallback darf bei Selektivität 5 %, N = 40 000 nicht steigen.
- **Stand.** Behoben mit WP-22 (11.12.2026); Nachweis in `tests/acorn_filter.rs` (N = 6 000, `flat_threshold` 200).

### VEC-F06 (P1) Kein Nebenläufigkeits- und Veröffentlichungsmodell

- **Beleg.** `VectorIndex::{insert, delete, build_hnsw_prefix}` nehmen `&mut self`. `build_hnsw_prefix` ist synchron und wird vom Aufrufer getrieben. Es gibt keinen Job, kein Abbrechen, keinen Zeigertausch. Der HNSW-interne Tausch („background rebuild tauscht Core atomar via Swap“, `hnsw/mod.rs`) endet an der Fassade. `HnswIndex` hat eigene Lock-Hierarchie (`write_mutex → entry_point → nodes/doc_to_node/deleted_nodes → arena`), die nicht in die Store-Rangordnung (SPEC R-5) eingetragen ist.
- **Folge.** Eine `Send + Sync`-Nutzung durch Engine (viele Leser, ein Applier, ein Hintergrundjob) ist nicht ausgedrückt. Loom prüft nur den Quantisierer (`loom_quantizer_race_test`).

### VEC-F07 (P1) Tail-Grenze und `covered` unspezifiziert umgesetzt

- **Beleg.** `covered_slots: RoaringBitmap` und `slot_order: Vec<ChunkSlot>` ersetzen das in der SPEC definierte Präfix `[0, covered)`. `insert` prüft keine Tail-Länge. Es gibt kein `TailFull`/Backpressure-Signal (`D-70`: Default 8 192, darüber Backpressure `D-55`).
- **Folge.** Ohne Hintergrundaufbau wächst der Tail unbegrenzt, jeder Treffer im Tail kostet Flat-Scan.

### VEC-F08 (P1) SQ8 im Flat-Pfad: feste Kalibrierung, Kosinus auf verschobenen Codes (zu bestätigen)

- **Beleg.** `Sq8Codes::new` trainiert den Quantisierer immer auf `[-1, 1]` je Dimension. Es gibt weder Kalibrierung auf Daten noch Persistenz der Parameter. `sq8_distance` rechnet Kosinus und Skalarprodukt direkt auf den `u8`-Codes. Bei Bereich `[-1,1]` liegt der Wert 0 bei Code ≈ 127,5, die Codes tragen also einen Offset. Kosinus auf Offset-Codes ist nicht der Kosinus der Originale.
- **Folge (Hypothese).** Die Vorauswahl ist verzerrt. Das Rescoring holt das nur nach, wenn der wahre Treffer im Pool `max(2·k, 64)` liegt. Für nicht normalisierte Daten (Euklid, Skalarprodukt) wird geclippt. Die Aussage „Recall@k = 1,0 bis auf Rescoring-Grenze“ (`I-VEC-2`) ist so nicht belegt.
- **Nachweis.** Test `flat_recall_offset_unnormalized`: Daten mit Mittelwert ≠ 0 und Normen 0,1…50, alle drei Metriken, Recall@10 ≥ 0,99 gegen `NaiveReferenceIndex`. Rot, falls die Hypothese stimmt. Der HNSW hat mit `Sq8Bias` einen eigenen Korrekturpfad, den der Flat-Pfad nicht nutzt.

### VEC-F09 (P1) Zwei Welten: Altpfade und doppelte Port-Typen

- **Beleg (Altpfade).** `hnsw/vector_index_impl.rs` enthält `insert_core`/`search_core` als `async`, dazu `VectorTxBuffer` und `TxId`-Staging (`hnsw/staging.rs`) aus dem alten Transaktionspfad (`D-118`). `deletion.rs` trägt `#[deprecated]`-Funktion `remove_with_graph_repair`. `core_rebuild.rs`/`types.rs` bieten weiter `rebuild_region(_sync)` (Rest des widerlegten Teilaufbaus, `D-122`). Mehrere `#[allow(dead_code)]`.
- **Beleg (Typen).** `types.rs` definiert lokal `DocId`, `TxId`, `Clock`, `Rng`, `MetricsSink`, `Maintain`, `VectorIndexStats`. Die Gründe („ohne Abhängigkeit zu `contextra-ports`“) sind mit Schritt 6 entfallen, `ports`/`types`/`sys` sind Pflichtabhängigkeiten.
- **Verstoß.** `SystemClock::now_unix_nanos` ruft `SystemTime::now()` hinter `#[allow(clippy::disallowed_methods)]`. `clippy.toml` verbietet das („Zeit nur über Clock-Port“, P28). `-F` im Produktions-Clippy-Gate sollte das mindestens bei `allow` melden. Zu bestätigen mit dem Gate-Lauf.
- **Adressierung.** HNSW adressiert über `DocId(u64)` und eine `doc_to_node`-Map, obwohl `ChunkSlot(u32)` dicht ist. An der Fassade stehen `DocId::from(u64::from(slot.0))` und `u32::try_from(doc_id)` als Rückkonvertierung (`search_allowed_sync`, `index.rs`).
- **Nutzer.** `contextra-engine` zeigt weiter auf `HnswIndex` und `contextra_vector::HnswErasure` (`contextra_impl/collections.rs:63`). Dieses Symbol existiert im Vector-Crate nicht mehr (Schritt 6 entfernte `compat/`). Der Workspace-Build ist dort vermutlich gebrochen (zu bestätigen mit `cargo check --workspace --locked`). Die Behebung gehört in `V3E` der Engine. Der Vector-Crate muss dafür die Ersatz-API liefern (`VEC-F04`, `WP-32`).

### VEC-F10 (P2) Gates und Nachweise fehlen

- Recall-Fixtures sind synthetisch (`generate_clustered_fixture`). Die in `PLAN` §11 verlangte Fixture 5 000×384 f16 liegt nicht im Repo (`tests/fixtures` enthält nur `hnsw_v3_64.hnsw`, `hnsw_v3_128.hnsw`).
- `E-V1`…`E-V3`, B-8, T-18, Insert-p99-Gate und Kaltstart-Gate haben keine Implementierung in `benchmarks/contextra-bench` (nur `competitive_kv.rs`, Verweise nur in `PLAN.md`).
- Kein Fuzz-Ziel für `VSEG` (vorhanden: `fuzz_hnsw_persistence`, `hnsw_insert_search`). `PLAN` §11 verlangt „Fuzz auf Segment-Header“.
- Kein zählender Allocator/`dhat` für „0 Allokationen je Suche“. `FlatIndex::search` allokiert pro Aufruf `BinaryHeap`, Kandidaten-`Vec`, Query-Code.
- Kein Loom-Test für den Veröffentlichungs-Tausch.

### VEC-F11 (P2) API-Fläche, Doku und Metadaten veraltet

- 264 `pub fn` (Ziel ≤ 120). Der HNSW exportiert viel Interna (`HnswHotCore`, `HnswColdCore`, `HnswIndexCore`, `Candidate`, `MutationGuard`, `RebuildGuard`).
- `API.md`/`README.md` beschreiben `ports-compat`, `docid-128`, `partial-index-rebuild`, `HnswErasure`, `HnswScanner` und „WP-1“. `capabilities.fragment.toml` nennt `transitional = ["ports-compat"]` und `may_depend_on = []`, obwohl `simd`, `ports`, `sys`, `types` Pflicht sind. Das muss mit `capabilities.toml` (Rang 3, Rückfrage) abgeglichen werden.
- `lib.rs` hat `#[allow(deprecated)]` auf Re-Exports. `fixed_hasher.rs` nutzt `std::collections::HashSet` (verboten laut `CLAUDE.md`, zu prüfen, ob Test-only).

### VEC-F12 (P2) Fehlende Schnittstellen für `compact` und `erase`

- Es gibt keine API, die für `compact()` Phase A mit `old_to_new: Vec<u32>` einen neuen Index (Generation `g+1`) baut, und keine, die einen Scanner-Nachweis über Vektorsegmente liefert (`D-102`). Beides ist für `erase … Purged` Pflicht (SPEC §5.3 G3).

---

## 5. Zielarchitektur

### 5.1 Modulbild

```
contextra-vector/src/
  lib.rs            Re-Exports (≤ 120 pub fn insgesamt)
  error.rs          VectorError, FormatError, CorruptKind (typisiert, nur Anhängen)
  types.rs          nur vector-lokale Werttypen (DistanceMetric, SearchHit, Limits)
  distance.rs       dünner Wrapper über contextra-simd (inkl. u8-Kerne mit Zero-Point)
  quantize/         Sq8Params (kalibriert, persistierbar), Encoder, Drift
  flat/
    mod.rs          FlatIndex: dichte Slot-Tabelle, Scan, Rescoring
    store.rs        Sq8Store, RawStore: Vec-Backend ODER SegmentView-Backend
  hnsw/
    graph.rs        Arena, Knoten, Kanten (adressiert über ChunkSlot-Index)
    search.rs       Suche, SearchScratch, Epoch-VisitedSet
    insert.rs       Einfügen
    repair.rs       2-Hop-Reparatur, Entry-Point-Nachfolge
    build.rs        BuildJob (rein, abbrechbar), BuiltGraph
  acorn/            gefilterte Traversierung (Pre-Filter, γ-Kanten), Rückfall-Signal
  segment/
    format.rs       VSEG v2: Header, Blocktabelle, Parser (zero-panic)
    writer.rs       Streaming-Writer (über contextra-sys), Teildateien, skip-Bitmap
    view.rs         SegmentView: mmap, lazy Blockprüfung, Slot-Lookup
    snapshot.rs     HNSW-Snapshot samt covered (optional)
  index.rs          VectorIndex: Leser-Handle, VectorWriter (Applier), Publikation
  scan.rs           VectorScanner (Nachweis für erase/D-102)
```

Entfallen: `compute_pool.rs` (bei Entscheidung `E-2`), `hnsw/staging.rs`, `hnsw/batch.rs`-Altteile, `hnsw/clock.rs`, `types.rs`-Duplikate, `partial`-Reste (`rebuild_region`), `casting.rs` bleibt nur, soweit nicht `contextra_types::try_narrow` genügt.

### 5.2 Öffentliche API (Zielsignatur)

```rust
/// Eine Suchanfrage. `allowed` kommt unverändert aus QueryScope (I-VEC-1).
pub struct SearchRequest<'a> {
    pub query: &'a [f32],
    pub k: usize,                 // 1..=MAX_SEARCH_K, sonst InvalidInput
    pub allowed: &'a RoaringBitmap,
    pub ef: Option<usize>,        // wirksam: max(ef, 2*k)
}
pub struct SearchHit { pub slot: ChunkSlot, pub distance: f32 } // kleiner = näher

/// Leser-Handle: klonbar, Send + Sync, rein lesend (I-VEC-3).
#[derive(Clone)]
pub struct VectorReader { /* Arc<Published> hinter kurzem Lock */ }
impl VectorReader {
    pub fn search(&self, r: &SearchRequest<'_>, scratch: &mut SearchScratch)
        -> Result<Vec<SearchHit>>;        // oder search_into(&mut Vec) für 0 Allokationen
    pub fn stats(&self) -> VectorStats;   // len, covered, tail_len, deleted_ratio, rebuilds
}

/// Einziger Schreiber (Applier-Thread, SPEC §6.9). Nicht Clone.
pub struct VectorWriter { /* ... */ }
impl VectorWriter {
    pub fn insert(&mut self, slot: ChunkSlot, v: &[f32]) -> Result<InsertOutcome>; // TailFull = Backpressure
    pub fn retire(&mut self, slot: ChunkSlot) -> Result<()>;                        // nur Graph-Buchführung
    pub fn plan_build(&self) -> Option<BuildJob>;                                   // Schwelle/Tail erreicht
    pub fn publish(&mut self, built: BuiltGraph) -> Result<PublishOutcome>;         // Zeigertausch
    pub fn freeze(&self, skip: &RoaringBitmap) -> FrozenVectors;                    // für Flush (V4)
}

/// Reiner CPU-Job, kein I/O, keine Zeit/Zufall außer über Ports. Läuft auf dem Rechen-Pool der Engine.
pub struct BuildJob { /* Snapshot der Eingabe, Seed, Clock/Rng-Handles */ }
impl BuildJob { pub fn run(self, cancel: &AtomicBool) -> Result<BuiltGraph>; }
```

Das Trio `Reader`/`Writer`/`BuildJob` ersetzt `&mut self`-Methoden und die async-Pfade. `VectorIndex` bleibt als dünne Zusammenfassung für Tests und Beispiele.

### 5.3 Nebenläufigkeit

- **Veröffentlichung.** `Published` (Flat-Sicht, HNSW-Sicht, `covered`) liegt hinter `RwLock<Arc<Published>>` (`parking_lot`, kein `arc-swap`, kein `unsafe`). Leser klonen das `Arc` unter einem Lesesperrzeitraum ohne Berechnung, rechnen danach lock-frei. Der Schreiber baut die neue `Published` und tauscht unter kurzem Schreiblock.
- **Rangordnung.** Der Veröffentlichungs-Lock steht in der Store-Rangtabelle (SPEC R-5) unterhalb aller Store-Locks und wird nie über Berechnung, I/O oder `.await` gehalten. `debug_assertions`-Prüfung wie im Store.
- **Flat-Tail.** Der Schreiber hängt Vektoren an einen append-only Puffer. Leser sehen nur Slots `< published_len`. Das Anhängen ist durch die Sichtbarkeit über `allowed` und `published_len` ohne Lesersperre möglich (Chunk-Pages fester Größe, nie umkopiert).
- **Neuaufbau.** `plan_build` liefert einen `BuildJob` mit dem Eingabestand (`[0, N)`) und festem Seed. `run` baut den Graphen aus Roh-`f32`. Das Ergebnis ist deterministisch für `(Eingabe, Seed)`. `publish` prüft, dass der Stand noch passt, übernimmt Slots `[N, now)` in den Tail und tauscht atomar. Abbruch (`cancel`) oder Fehler lässt den alten Graphen aktiv (`PLAN` §7).

### 5.4 Segmentformat `VSEG` v2 (Vorschlag, Plattenformat ⇒ Rückfrage `E-3`)

```
Datei = Header(64) ‖ BlockTable ‖ Abschnitte ; alle Zahlen little-endian
Header:   magic "VSEG" | version u32=2 | dim u32 | metric u8 | flags u8 | rsv u16
          slot_lo u32 | slot_hi u32 (halboffen) | count u32 | block_vectors u32 (z. B. 4096)
          sections_offset u64 | header_blake3_trunc[16]   (Header-eigene Prüfsumme)
Abschnitte (je 64-Byte-ausgerichtet, Offset+Länge in der Tabelle, nur Vorwärts-Checks):
  PRESENT   Roaring-Bitmap der belegten Slots in [slot_lo, slot_hi)
  QPARAMS   Sq8Params: mins[dim] f32 ‖ scales[dim] f32 ‖ Kalibrier-Hash
  SQ8       count × dim u8, slot-geordnet
  F32       count × dim f32, slot-geordnet
  BLOCKSUMS je Block (SQ8 und F32 getrennt): BLAKE3-Trunc[16]
HNSW-Snapshot: eigene Datei `vec_hnsw_{id}.snap` mit covered u32, Verweis auf die Segment-ID(s);
               optional; fehlt oder defekt ⇒ Flat + Hintergrundaufbau, Zähler `snapshot_discarded_total`.
```

Regeln: Teildateien je Slot-Bereich mit ≤ 64 MiB (`D-98`). Für G1-gesperrte Slots ist das Bit in `PRESENT` gesetzt, Daten fehlen aber nicht logisch: der Writer nimmt `skip` entgegen, entfernt das Bit und schreibt keine Nutzbytes (`D-99`). Die Sichtbarkeitstabelle des Stores behält ihren Eintrag. Version 1 ⇒ `FormatError::UnsupportedVersion` (`D-92`, keine Migration).

### 5.5 Löschen und Entfernen (Schichten)

| Schicht | Verhalten | Wer |
| --- | --- | --- |
| Sichtbarkeit | `retire` ⇒ `ret_seq` in `VisTable`, Slot fehlt in `allowed`. Der Index muss nichts tun. | Store/Engine |
| Graph-Buchführung | `retire(slot)` markiert den Knoten, repariert Eingangsnachbarn (2-Hop), hebt Entry Point deterministisch nach. Zähler für die 20-%-Schwelle. | `VectorWriter` |
| Neuaufbau | bei Anteil ≥ 20 % `plan_build` ⇒ Hintergrund ⇒ `publish`. Backoff über `Clock`-Port. | Writer + Engine-Scheduler |
| Physisch | `compact`/`erase`: neuer Index ohne die Slots (`compact_into(old_to_new)`), alte Datei nach Drop des letzten Halters entfernt. Alle Kopien (Flat `f32`/SQ8, Graph-Knoten, Snapshot) mit `zeroize` genullt. | `compact_into`, `VectorScanner` |

### 5.6 Invarianten

| ID | Invariante | Prüfung |
| --- | --- | --- |
| I-VEC-1 | Jeder Treffer liegt in `allowed`. | Property-Test über alle Pfade |
| I-VEC-2 | Unter `flat_threshold` Recall@k = 1,0 bis auf die dokumentierte SQ8-Rescoring-Grenze. | `flat_recall_*` (WP-20) |
| I-VEC-3 | Suche verändert keinen beobachtbaren Zustand, `search` nimmt `&self`. | Typsystem, `search_is_pure`-Test |
| I-VEC-4 | Ein aus `allowed` entfernter Slot erscheint nie als Treffer, die Reparatur ändert nur Kanten. | `recall_after_20pct_delete_ge_095` |
| **I-VEC-5** | Kein Schreibvorgang des Index wartet auf den HNSW-Aufbau (Insert-Latenz ist von N unabhängig). | Bench T-18 |
| **I-VEC-6** | Die Veröffentlichung ist atomar: ein Leser sieht entweder den alten oder den neuen Stand, nie eine Mischung, keine verlorenen und keine doppelten Treffer. | Loom `L-VEC-1`, Test T-18 |
| **I-VEC-7** | Nach `purge`/`compact_into` enthält keine aktive Struktur oder Datei Bytes eines entfernten Slots. | `VectorScanner` mit Positivkontrolle (`D-102`) |
| **I-VEC-8** | Ein Segment wird nie halb gelesen: jeder Fehler ist typisiert und gezählt, nie ein stilles Auslassen. | Mutationsmatrix, Fuzz |
| **I-VEC-9** | Gleiche Eingabe und gleicher Seed erzeugen gleiche Graphen und gleiche Trefferlisten (Tie-Break `(distance, slot)`). | `k02`/`determinism`-Tests |

---

SPEC-HO: I-VEC-1 und I-VEC-2 gelten für VEC-WP-61/62; Wächter die Property-Tests über alle Pfade und die Recall-Gates.

## 6. Schnittstellen zu anderen Crates

| Partner | Erwartung an `vector` | Erwartung von `vector` | Gegenstück |
| --- | --- | --- | --- |
| `contextra-engine` | `VectorReader::search`, `VectorWriter::{insert, retire, plan_build, publish, freeze}`, `compact_into`. Ersatz für `HnswErasure`. | `QueryScope.allowed` und `has_vector` als `&RoaringBitmap`. Ausführung des `BuildJob` auf dem Rechen-Pool. Tail-Backpressure beachten. | Engine `PLAN` §14, `V3E`, `V1` |
| `contextra-store` | `freeze`-Daten für den verschmolzenen Flush, `skip`-Bitmap (G1). | `FrozenViews`, Manifest-Eintrag, Datei-Lease, `StoreSpawner` für Jobs. | Store `PLAN` §14, `V4` |
| `contextra-sys` | Streaming-Schreiben mit `tmp → fsync → rename → sync_dir`, `mmap_readonly`, `SealedMap`. | Inkrementeller Writer (heute `write_atomic_bytes` nimmt einen Gesamtpuffer). | `sys` `PLAN` §14 |
| `contextra-simd` | Batch-Scan über `u8`-Codes mit Zero-Point-Korrektur (`WP-21`), NaN-Prüfung. | – | `simd` `PLAN` §14 |
| `contextra-ports` | `Clock`, `Rng`, `MetricsSink`, `CommitApplier`-Anbindung für `PutVector`/`Retire`. | – | `ports` `PLAN` |
| `contextra-testkit` | `crash_vfs`, `ManualClock`, `reference_model` für Crash-Matrix und Differenztests. | – | `testkit` `API.md` |
| `contextra-bench` | `E-V1`…`E-V3`, B-8, T-18, Kaltstart-Bench. | – | Bench `PLAN` §14 |

---

## 7. Teststrategie

**Grundsatz** (`CLAUDE.md`): Test zuerst, rot aus dem genannten Grund, danach die einfachste korrekte Umsetzung. Jedes neue Gate einmal absichtlich rot laufen lassen (R-12).

| Ebene | Inhalt | Werkzeug |
| --- | --- | --- |
| Einheit | Parser `VSEG`, Quantisierer, Heap/Top-k, Epoch-VisitedSet | `cargo test`, `proptest` |
| Eigenschaft | I-VEC-1 über alle Pfade (Flat, HNSW, ACORN, Rückfall), Quantisierung monoton, `skip`-Bitmap | `proptest` |
| Differenz | `VectorReader` gegen `NaiveReferenceIndex` und `testkit::reference_model` | `differential_testing` (reaktivieren) |
| Nebenläufigkeit | Veröffentlichungs-Tausch, Leser während Publish, Abbruch des Jobs | Loom (`--cfg loom`), Stresstest mit mehrfacher Wiederholung |
| Durability | Crash an jedem Schritt von Flush und Rename, EIO/ENOSPC | `testkit::crash_vfs`, Fault-Injection |
| Robustheit | `VSEG` und Snapshot fuzzen, Mutationsmatrix, TOCTOU | `cargo fuzz`, `mmap_toctou_test` |
| Löschkette | Zeroize aller Kopien, Scanner mit Positivkontrolle | `deletion_zeroize_test` (reaktivieren), `VectorScanner` |
| Qualität | Recall auf echter Fixture, Cluster-Fixture, nicht normierte Daten | `recall*`-Tests, Fixture 5 000×384 f16 (≈ 3,75 MiB) |
| Leistung | B-8, `search_k10`, Filter 1 %, T-18, Kaltstart, Alloc-Zählung | `criterion`, `dhat`, `contextra-bench` |
| Mutationen | Garantien aus `mutants-guarantees.toml` für Löschpfad | `cargo mutants` (Nachtlauf) |

---

## 8. Arbeitspakete

**Größen:** S ≤ 200, M ≤ 600, L ≤ 1 500 geänderte Zeilen (wie `PLAN` §10). „Rückbau“ ist der Anteil gelöschter Zeilen. Ein Arbeitspaket entspricht einem PR (direkt auf `main`, Git-Workflow in `CLAUDE.md`). Nach jedem Schritt `PLAN.md` §3 und §15 aktualisieren. Das Feld **Modell** folgt dem Routing in `CLAUDE.md`.

**Erledigt (Details in §15 und `HANDOFF.md`, hier nicht mehr gelistet):** WP-00, WP-01, WP-10, WP-11, WP-12, WP-13, WP-14, WP-20, WP-22, WP-30 (Reparatur der Nachbarn offen, siehe §15).

### Welle 2 — Suchpfade (`V1`, `F3.4`), offene Pakete

#### VEC-WP-21 Flat-Scan: Rest Block-Scan und Gate B-8 · S · Modell Sonnet low · Gate B-8

- **Stand.** `u8`-SIMD-Grobscan, `FlatScratch`/`search_into` und `flat_search_zero_alloc_steady_state` sind erledigt (§15, 11.12.2026).
- **Offen.** Scan blockweise über `allowed ∩ present` (je Roaring-Container bzw. je Seite statt `allowed.iter()` + `page_of`); Bench `flat_20k_384_scratch` auf R1 messen, p50 ≤ 1 ms, Ergebnis in `evidence/`.
- **Abhängigkeit.** keine.

#### VEC-WP-23 HNSW-Suchpfad nach `D-43` nachweisen · M · Modell Sonnet low

- **Test zuerst.** `hnsw_search_zero_alloc_steady_state` (dhat), `hnsw_concurrent_scaling_ge_5_5x` (8 Threads, Bench), `hnsw_ef_effective_ge_2k`.
- **Umsetzung.** Prüfen, dass `SearchScratch` und Epoch-`VisitedSet` an `search_allowed` angeschlossen sind (heute nutzt `search_allowed_sync` `traverse` ohne Scratch-Beleg, zu bestätigen). Sampling per `try_write` für Telemetrie. SQ8-Rescoring der Top `max(2k, ef)`.
- **Fertig, wenn.** `search_k10` 100k×384 p50 ≤ 150 µs auf R1 gemessen, Skalierung ≥ 5,5×.
- **Abhängigkeit.** WP-12.

#### VEC-WP-24 Ergebnisvertrag und Fehlerverhalten · S · Modell Sonnet low

- **Test zuerst.** `search_hits_sorted_by_distance_then_slot`, `search_rejects_k_zero_and_oversized`, `search_dimension_mismatch_typed`.
- **Umsetzung.** `SearchHit { slot, distance }` (Semantik: kleiner ist näher; Engine macht daraus Rang/Score, `E-6`). Sortierung `(distance, slot)`. `k` begrenzt auf `MAX_SEARCH_K`. NaN/Inf in Query ⇒ `InvalidInput`.
- **Fertig, wenn.** API-Dokumentation in `API.md` regenerierbar.

### Welle 3 — Löschen (`F3.4`, Kopplung `F1.2`)

#### VEC-WP-30 `retire`-Hook, Reparatur, Entry-Point-Nachfolge · M · Modell `/deep` · Befund `F04`

- **Test zuerst.** `retire_never_blocks_for_rebuild` (misst: `retire` kehrt zurück, ohne `rebuild_sync` auszuführen), `recall_after_20pct_delete_ge_095_real_fixture`, `entry_point_successor_deterministic`.
- **Umsetzung.** `delete_sync` mit Inline-Rebuild entfällt. `retire(slot)` repariert und zählt. Reparatur nach `D-122` (Eingangsnachbarn, 2-Hop, Diversitätsheuristik). `deletion_ghost_pointer_proptest` reaktivieren und gegen die neue Reparatur laufen lassen.
- **Fertig, wenn.** Recall@10 ≥ 0,95 bei 20 % auf Cluster- und echter Fixture, Ghost-Pointer-Test grün.
- **Abhängigkeit.** WP-10, WP-12, WP-00.

#### VEC-WP-31 Neuaufbau ab 20 % im Hintergrund, Backoff · M · Modell `/deep`

- **Test zuerst.** `rebuild_triggered_at_20pct_via_build_job`, `rapid_rebuild_backoff_uses_clock_port` (mit `ManualClock`), `old_graph_active_until_publish`.
- **Umsetzung.** Schwelle aus `HNSW_REBUILD_DELETION_RATIO` (Ziel, `E-V2` kalibriert). Backoff-Logik aus `core_rebuild.rs` auf `Clock`-Port. Verwerfen des Graphen unter `0,5·flat_threshold` bei `compact` (SPEC §8.3 „Übergang“).
- **Fertig, wenn.** `E-V2` (Kadenz 10/15/20/25 %, 4 Seeds, 500 Anfragen) liefert den Wert, Schwelle im Register nachgezogen (Rückfrage, `E-V2`-Ergebnis).
- **Abhängigkeit.** WP-14, WP-30.

#### VEC-WP-32 Physisches Entfernen: `compact_into`, Zeroize, `VectorScanner` · L · Modell `/deep` · Befund `F04`, `F12`

- **Test zuerst.** `compact_into_removes_all_copies` (Scanner findet nach `compact_into` keinen Marker-Vektor in Flat, Graph, Snapshot), `scanner_positive_control_hits` (Positivkontrolle mit Produktions-Encoder, `D-102`), `drop_zeroizes_buffers`.
- **Umsetzung.** `compact_into(old_to_new: &[u32], keep: &RoaringBitmap) -> VectorWriter` baut dicht renummeriert (Phase A, SPEC §5.4). `Zeroize` für Flat-Puffer, Graph-Knoten und Snapshot-Puffer. `VectorScanner::scan(path_or_view, markers) -> ScanReport` mit Messart (`Complete`/`Sample`/`Declared`/`NotMeasured`). Ersatz für `HnswErasure`/`HnswScanner` für die Engine-Löschkette (`F1.2`).
- **Fertig, wenn.** Löschketten-Tests aus WP-00 (`deletion_zeroize_test`, `reconstruction_attack_test`) laufen grün gegen die neue API, Engine kann `HnswErasure` ersetzen (Engine-`PLAN`).
- **Abhängigkeit.** WP-12, WP-41.

### Welle 4 — Persistenz (`V4`)

#### VEC-WP-40 `VSEG` v2: Parser, Typfehler, Fuzz · M · Modell `/deep` · Befund `F02` · **Rückfrage `E-3`**

- **Test zuerst.** `parse_header_roundtrip_v2`, `parse_rejects_v1_with_unsupported_version`, `parse_never_panics` (Proptest über beliebige Bytes), Fuzz-Ziel `fuzz_segment_header` (neu).
- **Umsetzung.** `segment/format.rs` nach §5.4, zero-panic, alle Offsets mit `checked_*`. Fehler als `FormatError`/`CorruptKind` statt `Io(String)`. Mutationsmatrix für jedes Feld.
- **Fertig, wenn.** Fuzz 10 Minuten ohne Fund, Mutationsmatrix grün, `error.rs` nur um Varianten am Ende ergänzt.

#### VEC-WP-41 Streaming-Writer mit `skip` und Teildateien · L · Modell `/deep` · Befund `F02` · Partner `sys`

- **Test zuerst.** `writer_peak_memory_bounded` (Allocator-Zähler: Spitzenspeicher unabhängig von N bis auf Blockpuffer), `writer_skips_g1_slots_no_payload_bytes`, `writer_splits_at_64mib`, `writer_enospc_returns_typed_error_and_leaves_no_partial`, Crash-Matrix mit `crash_vfs`.
- **Umsetzung.** Inkrementeller Writer über `contextra-sys` (`create`/`seek`/`publish`, vorhandene `AtomicFile`-Typen). Block für Block schreiben, Blocksummen sammeln, Header zuletzt. `freeze(skip)` liefert `FrozenVectors`-Iteratoren ohne Kopie des gesamten Bestands. EIO/ENOSPC unverändert an den Flush (`R-10`).
- **Fertig, wenn.** Kein `Vec` mit Gesamtgröße im Writer, Crash an jedem Schritt hinterlässt entweder altes Segment oder neues vollständiges Segment.
- **Abhängigkeit.** WP-40, WP-12. **Partner.** `store` (`FrozenViews`), `sys`.

#### VEC-WP-42 `SegmentView`: Zero-Copy-Öffnen, lazy Blockprüfung · L · Modell `/deep` · Befund `F03`

- **Test zuerst.** `open_does_not_copy_vectors` (Heap-Zähler: Öffnen allokiert nicht proportional zu N), `first_access_verifies_block_only`, `corrupt_block_is_typed_error_with_counter`, Kaltstart-Bench 100k×384 ≤ 1 s (rot: heute Vollkopie plus Vollhash).
- **Umsetzung.** `SegmentView` hält `SealedMap` und die Parser-Sicht. `Sq8Store`/`RawStore` haben ein Backend `View`, das Leser ohne Kopie bedient. Prüfsumme je Block beim ersten Zugriff (`OnceLock`-Bitmap). Defekter Block ⇒ Fehler oder Quarantäne mit Zähler, nie Auslassen (SPEC §6.9 „Start“).
- **Fertig, wenn.** Kaltstart-Gate erfüllt (gemessen auf R1), TOCTOU- und Malformed-Tests aus WP-00 grün.
- **Abhängigkeit.** WP-40, WP-41.

#### VEC-WP-43 HNSW-Snapshot mit `covered`, Öffnen ohne Aufbau · M · Modell `/deep` · Befund `F03`

- **Test zuerst.** `restart_keeps_hnsw_and_covered` (Treffer, `covered` und Graph-Struktur identisch vor/nach Neustart, vollständige Trefferliste statt nur Top-1), `snapshot_missing_falls_back_to_flat_then_background_build`, `snapshot_corrupt_is_counted_and_discarded`.
- **Umsetzung.** `snapshot.rs` schreibt/liest den Graphen samt `covered`, referenziert die Segment-IDs. Bei G3 wird der Snapshot **verworfen**, nicht neu geschrieben (SPEC §5.3). `rebuilt_on_open` ersetzt durch echten Zustand (`OpenReport { snapshot_used, discarded_reason }`).
- **Fertig, wenn.** `restart_without_rebuild` ist durch den strengeren Test ersetzt, Kaltstart-Gate hält mit Snapshot und ohne.
- **Abhängigkeit.** WP-14, WP-42.

#### VEC-WP-44 Crash-, Fault- und Mutationsmatrix für Persistenz · M · Modell `/deep`

- **Test zuerst.** `crash_matrix_flush_all_points`, `mutation_matrix_all_header_and_block_bytes`, `loom_publish_vs_unmap` (Segmentdatei wird erst nach Drop des letzten Halters entfernt).
- **Umsetzung.** Vorhandene `persistence_mutation_matrix_test` auf `VSEG` v2 übertragen. `durable_gate`/`durable_save` aus WP-00 anpassen.
- **Fertig, wenn.** Jeder Fehlerpunkt ist getestet und liefert einen typisierten Fehler, kein Panic, kein Teilzustand.

### Welle 5 — Qualität, Messung, Abbau (`F3.4`)

#### VEC-WP-50 Echte Fixture und Recall-Gates · M · Modell Sonnet low · Befund `F10` · **Rückfrage `E-4`**

- **Test zuerst.** `recall_real_fixture_flat_ge_095`, `recall_real_fixture_hnsw_ge_095`, `recall_real_fixture_after_20pct_delete_ge_095` (rot: Fixture fehlt).
- **Umsetzung.** Fixture 5 000×384 f16 (≈ 3,75 MiB) aus einem lizenzklaren deutschen Korpus mit festem Modell und dokumentierter Erzeugung (`tests/fixtures/README.md`). Volle Größe (≥ 25 000) nur auf R1 (`D-121`). Gate-Werte nur anheben, wenn die Messung es trägt, nie senken, damit Tests grün werden.
- **Fertig, wenn.** Gates in der CI (5k) und auf R1 (≥ 25k) laufen, Evidenz in `evidence/`.

#### VEC-WP-51 Experimente und Benches `E-V1`…`E-V3` · M · Modell Sonnet low · Befund `F10`

- **Test zuerst.** `tools/bench_inventory_gate.py` meldet die fehlenden Benches (rot).
- **Umsetzung.** `E-V1`: Crossover Flat/HNSW bei N ∈ {5k, 10k, 20k, 40k} × d ∈ {384, 768}. `E-V2`: Kadenz 10/15/20/25 %. `E-V3`: Selektivität 0,1/1/5/20 %. Zusätzlich B-8, `search_k10`, T-18, Insert-p99, Kaltstart. Ergebnisse ersetzen die Zielwerte (`flat_threshold`, 20 %-Schwelle, Umschaltgrenze) nur per Rückfrage im Register (`D-122` Rückfall: letzter Punkt mit Recall@10 ≥ 0,95).
- **Fertig, wenn.** Alle Messwerte stehen in `evidence/`, `PLAN` §12 Status ist aktualisiert (✗ → ◐/✔).

#### VEC-WP-52 Property- und Differenztests über alle Pfade · M · Modell Sonnet low

- **Test zuerst.** `prop_hits_subset_of_allowed_all_paths`, `diff_reader_vs_naive_reference`, `t18_flat_to_hnsw_transition_under_load` (keine verlorenen oder doppelten Treffer).
- **Fertig, wenn.** Proptest-Regressionen (`proptest-regressions/`) übernommen, Tests deterministisch mit festem Seed.

#### VEC-WP-53 API-Abbau, Doku, Metadaten · M · Modell Sonnet low · Befund `F11`

- **Test zuerst.** `tools/docs_consistency.py` und `tests/arch` (rot wegen veralteter `capabilities.fragment.toml`-Einträge) sowie `pub_fn_budget`-Test (zählt `pub fn`, Ziel ≤ 120).
- **Umsetzung.** Interna `pub(crate)` machen. `README.md`, `API.md` neu erzeugen (Rang 6). `capabilities.fragment.toml` an den Ist-Stand anpassen und die Änderung an `capabilities.toml` per Rückfrage vorlegen (Rang 3). `PLAN.md` §3, §9, §15 aktualisieren. `docs/fehlerinventar.md` um die Befunde `VEC-F01`…`F12` ergänzen.
- **Fertig, wenn.** `pub fn` ≤ 120, Dateien ≤ 70, alle Gates grün.

### SPEC-HO: Arbeitspakete VEC-WP-60…63

Rev. 14 (`D-161`) geht vor: Diese Pakete zählen nur für den optionalen Hybrid nach Messung. Jedes beginnt mit „Baseline messen“ (`contextra-bench` 7).

#### VEC-WP-60 ef-Fallback-Signatur · S · SPEC-HO B2
- **Test zuerst:** `recommended_ef_without_certificate_is_floor` (rot: Signatur fehlt).
- **Umsetzung:** `recommended_ef(k, Option<EfCertificate>)`; ohne Zertifikat unverändert `max(4k, 800)`.
- **Fertig, wenn:** `cargo test -p contextra-vector -p contextra-engine --locked` grün.
- **Abhängigkeit:** keine; `engine` Schritt 31 folgt.

#### VEC-WP-61 Selbstkalibrierendes ef · M · SPEC-HO B2
- **Test zuerst:** `uniform_vectors_calibrate_near_floor`, `recall_target_holds_after_calibration` (ungefiltert und gefiltert bei 10/50/100 %).
- **Umsetzung:** nach `publish_build` im Hintergrund 200 Stichproben gegen exakten Flat-Scan mit `AdaptiveEfStateMachine`; Zertifikat gilt nur ungefiltert, gefiltert `min(800, ef_cert × c(Selektivität))` mit gemessenem `c`; `erase_segment_layers` verwirft es. Keine Stichprobenvektoren auf der Platte.
- **Fertig, wenn:** Recall-Gate grün; Latenz als gemessener Faktor gegen Baseline. Ziel-Recall **wartet auf Entscheidung** (Vorschlag 0,98).
- **Abhängigkeit:** VEC-WP-60.

#### VEC-WP-62 ACORN mit SQ8 · M · SPEC-HO B3
- **Test zuerst:** `filtered_sq8_recall_within_f32_minus_0005` (rot: `acorn_filtered.rs` setzt `sq8: None`).
- **Umsetzung:** nur bei aktivem SQ8 quantisiert traversieren und exakt nachbewerten; Sortierung `(Distanz, Slot)`.
- **Fertig, wenn:** gefilterter Recall ≥ `f32` − 0,005; Latenz als gemessener Faktor in `evidence/`.

#### VEC-WP-63 Zertifikat persistieren · S · SPEC-HO B2 · **wartet auf Entscheidung**
- **Alternativen:** `SEGMENT_VERSION` 2 (drei reservierte Header-Bytes reichen nur für wenige Felder), Sidecar-Datei, oder Feld in `CSG2`, falls in §10 entschieden wird, dass VSEG entfällt.
- **Test zuerst:** Roundtrip `(ef, Ziel-Recall, Stichprobenzahl, Seed)`; alte Segmente ohne Zertifikat ⇒ 800.
- **Fertig, wenn:** `cargo test -p contextra-vector --locked` grün.

### Wellenübersicht

| Welle | Pakete | Ergebnis | Parallelisierbar |
| --- | --- | --- | --- |
| 0, 1 | erledigt | – | – |
| 2 | WP-21 (Rest), WP-22, WP-23, WP-24 | Suchpfade nach Vertrag | alle parallel möglich |
| 3 | WP-30, WP-31, WP-32 | Löschen, Neuaufbau, physisches Entfernen | WP-30 ∥ WP-40 möglich |
| 4 | WP-40 → WP-41 → WP-42 → WP-43 → WP-44 | Persistenz nach SPEC §6.9 | WP-40 früh startbar |
| 5 | WP-50, WP-51, WP-52, WP-53 | Gates, Messung, Abbau | WP-50 ∥ WP-51 |

**Kritischer Pfad:** WP-22 → 31 und parallel WP-40 → 41 → 42 → 43. `V4` (Persistenz) hängt am Store (`FrozenViews`, Manifest). Abstimmung vor WP-41.

---

## 9. Abnahme (Definition of Done für den Crate)

| Nr. | Kriterium | Beleg |
| --- | --- | --- |
| A-1 | Alle 55 Testdateien laufen oder sind begründet entfernt. | Skript aus WP-00 grün |
| A-2 | `fmt`, `clippy --workspace --all-targets`, `-F`-Produktions-Clippy, `cargo test --workspace`, `cargo deny`, `tests/arch` grün. | CI |
| A-3 | I-VEC-1…9 durch benannte Tests belegt, Loom `L-VEC-1` grün. | Testliste in `PLAN` §11 |
| A-4 | Gate-Tabelle aus §2 gemessen auf R1 und in `evidence/` abgelegt. | `evidence/` |
| A-5 | Segment v2 mit Fuzz, Mutations- und Crash-Matrix. Kaltstart ≤ 1 s bei 100k. | Tests, Bench |
| A-6 | `erase`-Kette findet keine Bytes in Flat, Graph, Snapshot und Segmenten (Scanner mit Positivkontrolle). | `VectorScanner`-Test |
| A-7 | Engine nutzt nur `VectorReader`/`VectorWriter`. Weder `HnswIndex` noch `HnswErasure` sind extern sichtbar. | `cargo check --workspace` |
| A-8 | ≤ 70 Dateien, ≤ 120 `pub fn`, Doku und `capabilities.fragment.toml` aktuell. | Budget-Test, `docs_consistency.py` |
| A-9 | Jedes neue Gate wurde einmal absichtlich rot gefahren (R-12). | Änderungsprotokoll |
| A-10 | Bericht je WP nach `CLAUDE.md`: geändert, geprüft, **nicht** geprüft, offen. | PR-Text |

---

## 10. Entscheidungsfragen (geschützte Dateien, Plattenformat)

### Vorrang: Rev. 14 (Produktspezifikation, 13.12.2026)

Diese Schritte gehen den übrigen Schritten in §10 vor (`D-168`, SPEC §11). Test zuerst. Status: alle offen.

- **Phase 0.** `D-161`: nicht Teil des BM25-Standardpfads. `erase_and_persist` (ohne Aufrufer) löschen (`D-165`). Weitere Vektor-Arbeit nur für den optionalen Hybrid nach Messung.

Diese Punkte ändern SPEC, Register, `capabilities.toml` oder das Plattenformat. Laut `CLAUDE.md` braucht jeder eine Rückfrage, bevor ein Arbeitspaket sie umsetzt.

| Nr. | Frage | Empfehlung | Betrifft |
| --- | --- | --- | --- |
| E-1 | SPEC §6.9 („kein Index führt eigene Tombstones“) und `D-122` (Tombstone + Reparatur) klären. | **Entschieden 14.12.2026:** Sichtbarkeit nur über `allowed`. Der Graph führt nur Buchführung für Reparatur/20 %-Schwelle (`retire` ändert geteilten Graphen nicht, `I-VEC-6`). | WP-30, WP-31 |
| E-2 | `ComputePool` im Vector-Crate behalten oder durch den Rechen-Pool der Engine ersetzen (`D-72`, `rayon`)? | **Entschieden 10.12.2026: entfernt (WP-11).** Entfernen. Der Crate liefert reine Jobs, die Engine plant sie. Weniger API, kein eigener Thread-Besitz in Ring 0. | WP-11, WP-14 |
| E-3 (neu gefasst, Rev. 2) | Kein eigenes Plattenformat `VSEG` v2: Vektor-Segmente gehören in den Store-Container `CSG2` (`store_format` 7). | **Entschieden 14.12.2026:** `VSEG` v2 gestrichen; `CSG2` in `contextra-store` ist das einzige Plattenformat. `contextra-vector` liefert `VectorWriter::freeze(skip) -> FrozenVectors` und `VectorWriter::from_frozen`. | WP-20, WP-40…43 |
| E-4 | Quelle, Lizenz und Erzeugung der echten Embedding-Fixture (5 000×384). | **Entschieden 14.12.2026:** Deterministische, L2-normierte 5 000×384 Cluster-Manifold-Fixture (`tests/recall_gate.rs`, dokumentiert in `tests/fixtures/README.md`) als offline-fähiges CI-Gate (Recall@10 ≥ 0,95). | WP-50 |
| E-5 | Tail-Grenze (8 192) und `flat_threshold` je Collection konfigurierbar, wo liegt die Konfiguration? | **Umgesetzt 11.12.2026 (WP-13):** `VectorConfig` des Crates, gesetzt von der Engine. `E-V1` bestimmt den Default. | WP-13, WP-51 |
| E-6 | Ergebnissemantik: `distance` (kleiner = besser) oder `score`. | `distance` im Crate, Umrechnung in Rang für Fusion in der Engine (RRF nutzt nur den Rang). | WP-24 |
| E-7 | SPEC-HO B2: Ziel-Recall und Selektivitätsfaktor | **Entschieden 14.12.2026:** Ziel-Recall `DEFAULT_TARGET_RECALL = 0.98`; `EfCertificate` + `VectorWriter::calibrate_ef` kalibrieren nach `publish_build` gegen Flat-Scan. | VEC-WP-61 |
| E-8 | SPEC-HO B2: Zertifikatsformat | **Entschieden 14.12.2026:** Kein `VSEG` v2; Persistenz ggf. als optionales `CSG2`-Metadatum (Store). | VEC-WP-63 |

---

## 11. Risiken

| Risiko | Wirkung | Gegenmaßnahme |
| --- | --- | --- |
| Reaktivierte Tests sind massenhaft rot (`F01`). | Zeitplan, Vertrauen in Gates. | WP-00 triagiert ohne Abschwächung. Ergebnisse als Inventar, nicht als Blocker für Welle 1. |
| Hypothese `F08` (verschobene Kosinus-Codes) trifft zu. | Flat-Recall < 1,0 unterhalb `flat_threshold`. | WP-20 ist vor allen Flat-Messungen (WP-21, `E-V1`) zu erledigen. Sonst messen die Gates einen verzerrten Pfad. |
| Atomarer Tausch plus Tail-Übernahme (WP-14) hat Randfälle. | Verlorene oder doppelte Treffer. | Loom und T-18 vor dem Zusammenführen. Der alte Graph bleibt bei jedem Fehler aktiv. |
| Streaming-Writer braucht `sys`-API (WP-41). | Abhängigkeit zu `sys`/`store`. | Früh mit den Plänen von `sys` und `store` abstimmen. Rückfall: blockweises `write_atomic_bytes` je Teildatei (≤ 64 MiB). |
| Engine ist an Altpfade gebunden (`HnswErasure`). | Workspace baut nicht, Parallelarbeit blockiert. | WP-00 stellt den Ist-Zustand fest. Die Ersatz-API aus WP-32 wird mit dem Engine-`PLAN` (`V3E`) abgestimmt, bis dahin keine neue Nutzung der Altpfade. |
| Formatwechsel auf Platte. | Datenverlust bei Altbeständen. | Bis 1.0 per `D-92` zulässig, vorher Rückfrage `E-3`. |
| Echte Fixture zu groß für Git. | Repo wächst. | 5k×384 f16 ≈ 3,75 MiB im Repo, volle Größe nur auf R1 (`PLAN` §13). |

---

## 12. Änderungsprotokoll-Vorlage (je Arbeitspaket in `PLAN.md` §15)

| Datum | HEAD | Änderung | Entscheidung / Befund |
| --- | --- | --- | --- |
| TT.MM.JJJJ | `<hash>` | `VEC-WP-nn (<WP-Kürzel>)`: Kurzbeschreibung, Name des zuerst roten Tests, jetzt grün | `D-…`, `VEC-F…` |

---

## Anhang A — Zuordnung zu Repository-Arbeitspaketen

| Spezifikation | `PLAN.md`-Schritt (vorhanden) | SPEC-WP |
| --- | --- | --- |
| WP-00, WP-01 | neu (Voraussetzung) | `F3.4`-Vorlauf |
| WP-10…14 | Schritt 2 (nachbessern), `D-72` | `V1` |
| WP-20…24 | Schritt 1, 5 (nachbessern) | `V1`, `F3.4` |
| WP-30…32 | Schritt 3 (nachbessern), `F1.2`-Kopplung | `F3.4`, `F1.2` |
| WP-40…44 | Schritt 7 (nachbessern) | `V4` |
| WP-50…53 | Gates aus `PLAN` §12 | `F3.4` |

## Anhang B — Zuordnung Befund → Arbeitspaket

| Befund | Priorität | Arbeitspakete |
| --- | --- | --- |
| `VEC-F01` Tests nicht registriert | P0 | WP-00 |
| `VEC-F02` Segmentformat | P0 | WP-40, WP-41 |
| `VEC-F03` Öffnen kopiert, HNSW geht verloren | P0 | WP-42, WP-43, WP-14 |
| `VEC-F04` Löschen blockiert, ohne Zeroize | P0 | WP-30, WP-31, WP-32 |
| `VEC-F05` ACORN nicht verdrahtet | P1 | WP-22 |
| `VEC-F06` Kein Nebenläufigkeitsmodell | P1 | WP-12, WP-14 |
| `VEC-F07` Tail/`covered` | P1 | WP-13 |
| `VEC-F08` SQ8-Kalibrierung/Kosinus | P1 | WP-20 |
| `VEC-F09` Altpfade, Port-Typen, Clock | P1 | WP-01, WP-10, WP-11 |
| `VEC-F10` Gates und Nachweise | P2 | WP-21, WP-23, WP-40, WP-50…52 |
| `VEC-F11` API und Doku | P2 | WP-53 |
| `VEC-F12` `compact`/`erase`-Schnittstellen | P2 | WP-32 |

## 13. Reihenfolge (nächste offene Schritte, Stand 12.12.2026)

Übergabe mit Stand, Befunden und Prüfbefehlen: `HANDOFF.md`.

1. Sperrtabelle und Rangprüfung (`G-06`).
2. WP-23, Rest WP-24 (`SearchHit`) und WP-21, `G-08` (mit `engine`).
3. `G-04` + WP-32, `G-03`, `G-07`, `G-10`.
4. Vorarbeit `G-02` (eine SQ8-Formel), `G-09`, `G-11`, `G-12`.
5. WP-40…44 (erst nach E-3), WP-50…53.

Offene Rückfragen ohne Antwort: **E-1** (umgesetzt, Zustimmung und `D-122`-Eintrag fehlen), **E-3** (Format), **E-4** (Fixture), **REPO-01** (`target-vec/` ist versioniert).

## 14. Kanten zu Partner-Crates

Maßgeblich ist die Tabelle in §6. Stand je Kante:

| Partner | Stand | Zuletzt berührt |
| --- | --- | --- |
| `contextra-engine` | offen; Engine-`src` nutzt `contextra_vector` nicht mehr, nur 8 Engine-Tests (`HnswIndex`, `HnswConfig`, `acorn::FilteredIndex`). Anbindung in `V3E`. | – |
| `contextra-store` | `CSG2` v2 (Store Schritt 3, 11.12.2026) hat jetzt feste Zeilenbreite: `has_vector`-Bitmap (≙ `PRESENT`), SQ8-Parameter je Zeile `lo`/`step`/`csum`/`norm_sq` wie `flat.rs::quantize_into` (≙ `QPARAMS`; Formeln synchron halten), SQ8-Codes, f32-Region, je 64 B ausgerichtet; Layout in `store/src/csg2.rs` (`VectorLayout`). `E-3`-Rest: `VSEG` streichen. `FrozenViews`/`freeze_delta` liefern die Daten. | – |
| `contextra-sys` | `memmap2` nicht mehr direkt im Crate (Typ `ReadOnlyMap` aus `sys`, §13.1); `vector/persistence/durable` wurde bereits durch `sys::durable::write_atomic_bytes` ersetzt (Wurzel `RP-8` Schritt 8.5 erledigt, Rest prüfen). | §13.1 |
| `contextra-simd` | offen (`WP-21`). Abbildung von `DistanceMetric`/`SimdError` liegt allein in `distance.rs`; `simd` hat seit seinem Schritt 4 keine Kante zu `types`. | 14.12.2026 |
| `contextra-ports` | `Clock`/`Rng`/`MetricsSink` aus `ports` (WP-10a erledigt). Offen: `ports::VectorIndex` (async, `TxId`) wird durch Wurzel `P8.1` neu geschnitten; `vector` implementiert den neuen synchronen Trait. | WP-10a |
| `contextra-testkit` | unverändert. | – |
| `contextra-bench` | unverändert. | – |
| `tests/arch` | Gate `vec_wp01_kein_allow_im_produktionscode` (+ Rot-Probe `vec_wp01_allow_gate_erkennt_verstoesse`). | WP-01 |
| `contextra-engine`, `contextra-bench` | SPEC-HO B2/B3: Baseline `contextra-bench` 7 vorher; `engine` 31 nach VEC-WP-60/61 | 14.12.2026 |

## 15. Änderungsprotokoll

| Datum | HEAD | Änderung | Entscheidung |
| --- | --- | --- | --- |
| 10.12.2026 | VEC-WP-00 | Baseline und Test-Reaktivierung: 50 Dateien hinter dem entfernten Feature `ports-compat` triagiert; 14 grün übernommen (Module in `integration.rs`), 38 gegen die gelöschte Port-API entfernt (Neufassung je WP in `docs/fehlerinventar.md` `VEC-F01`). Am HEAD nicht übersetzbare Benches (4) gelöscht, `hnsw_bench` und `standalone_vector` neu über `VectorIndex`. `autotests = false` bleibt bewusst (ein Binary, R0.1); stattdessen Gate `tests/registration_gate.rs` (Rot-Probe mit unregistrierter, feature-gegateter Datei belegt). Ergebnis: `cargo clippy --all-targets` des Crates wieder grün (vorher rot durch Benches, Beispiel, `flat_recall.rs`). `.config/nextest.toml` (Gruppe `heavy`) nicht geändert: nicht Eigentum. | D-132 |
| 10.12.2026 | VEC-WP-01 | Lint- und Regel-Gate. Zuerst rot: `vec_wp01_kein_allow_im_produktionscode` (16 `allow` im Produktionscode). Umsetzung: `SystemClock` (ohne Aufrufer, `SystemTime::now`) entfernt; `fixed_hasher` auf `ahash::AHashSet`; `HnswHeader`-Konstruktoren (5× `too_many_arguments`) durch `HnswHeaderFields` + `v2/v3/v4` ersetzt (Plattenformat unverändert); `traverse` nimmt `SearchQuery`; 2× wirkungsloses `allow(deprecated)` entfernt; toter Code (`compact_or_unlink_disk_sync`, 8 `*_core`-Methoden) entfernt; Altpfad `vector_index_impl` und `search_filtered_internal` nur noch `#[cfg(test)]` (Entfernen in WP-11); Casts in `casting.rs` mit `#[expect(…, reason)]`. Rot-Probe (eingeschleustes `#[allow(dead_code)]` in `casting.rs`) belegt. Befund `F09` (Clippy) bestätigt; `F09` (Engine-Bruch in `collections.rs`) widerlegt/veraltet. | `F09`, P28, R-12 |
| 10.12.2026 | VEC-WP-10a | `Clock`, `Rng`, `SeededRng`, `MetricsSink`, `NoopMetricsSink` aus `contextra_ports` (Re-Export in `types.rs`), lokales `Maintain` samt ungenutzter Impl entfernt. Zuerst rot: `vec_wp10_no_local_port_types` (6 lokale Definitionen); Ausnahmeliste schrumpft (`DocId`, `TxId` bis 10b). Determinismus: `layer_rng(seed)` = Port-`SeededRng` mit Startwert `seed − γ`, Goldtest `layer_rng_folge_unveraendert` belegt bitgleiche Ebenen-Folge (Recall-Baseline unberührt). Rot-Probe `vec_wp10_port_typ_gate_erkennt_verstoesse`. | `F09`, `D-132` |
| 10.12.2026 | VEC-WP-10b | Lokale `DocId` entfernt; Index-IDs sind durchgehend `contextra_types::ChunkSlot` (u32), `TxId` als Re-Export aus `contextra_types` (nur noch Staging/Test-Shim, Abbau in WP-11). Plattenformat unverändert (`doc_id` bleibt u64 im Node-Record); Rückweg über `slot_from_raw` mit Fehler bei Werten > u32::MAX. Gate `vec_wp10_no_local_port_types` ohne Ausnahmen. 10c (dichte Slot-Tabelle statt `doc_to_node`) offen. | `F09`, `D-132` |
| 10.12.2026 | VEC-WP-10c | `doc_to_node` ist eine dichte `SlotTable` (`hnsw/slot_table.rs`, `Vec<Option<usize>>`, Slot als Position) statt `BTreeMap<u64, usize>`; O(1)-Zugriff, Iteration in Slot-Reihenfolge (deterministisch). Wachstumsgrenze `MAX_SLOT_GAP` (2^20) verhindert unbegrenzte Allokation; Prüfung in `compute_insert` vor jeder Mutation (Test `test_far_slot_rejected_before_mutation`). Keine Wanduhr in `src`. Plattenformat und Recall-Baseline unverändert. VEC-WP-10 damit abgeschlossen. | `F09`, `D-132` |
| 10.12.2026 | VEC-WP-11 | Synchroner Ring-0-Kern. Zuerst rot: `vec_wp11_kein_async_im_kern` (100 Treffer `async fn`/`.await`/`block_on` in `src`), Rot-Probe `vec_wp11_async_gate_erkennt_verstoesse`. `ComputePool` samt `HnswConfig.compute_pool` und `trigger_rebuild_async` entfernt (Entscheidung E-2: Engine plant die Jobs). `search_adaptive*` und `search_filtered_internal` synchron, `MmapIndex::open_async` entfernt, `staging` (`VectorTxBuffer`/`TxId`) nur noch `#[cfg(test)]`. Tests von `#[tokio::test]` auf `#[test]`. Code im Commit `ea2c507bd`. Offen: `pub fn` 260 (Zwischenziel ≤ 200 → WP-53), Staging-Testschicht ganz entfernen mit WP-12. | `F09`, E-2 |
| 11.12.2026 | `HEAD` | B-10: `test_hnsw_rebuild_exponential_backoff_and_alarm` hing endlos, weil er auf einen Hintergrund-Rebuild nach dem Commit wartete, den VEC-WP-11 (E-2) entfernt hat; nicht der Cooldown. Warteschleife ersetzt durch Prüfung „Commit startet keinen Rebuild“. Suite `contextra-vector` vollständig grün (vorher Timeout). | E-2 |
| 11.12.2026 | `dd639cc` | **Revision 2:** Gegenprüfung F01–F12 am HEAD (§3.3); neuer Befund Format-Konflikt `VSEG` v2 ↔ `CSG2` (Rückfrage E-3 neu gefasst); `rand` ungenutzt, `memmap2`-Doppelweg; Reihenfolge §13; Kennzahlen 261 `pub fn`, 12 065 Zeilen | Wurzel-PLAN Rev. 2, D-132 |
| 11.12.2026 | §13.1 | Altschicht entfernt: `hnsw/staging.rs` (`VectorTxBuffer`), `hnsw/vector_index_impl.rs` (`insert_core`/`commit_core`/`search_core` mit `TxId`), Re-Export `TxId`, `pub use batch::*`. Tests auf `insert_sync`/`search_allowed_sync` umgestellt (`hnsw/test_support.rs`). Zuerst rot: `test_invalid_config_error` (Befund: `insert_sync`/`delete_sync` prüften die Konfiguration nicht, jetzt `ensure_valid_config`); `test_search_does_not_relock_mmap_while_writer_waits` prüft jetzt den Produktions-Suchpfad (Test-Hook in `search_allowed_sync`). `rand` nach `[dev-dependencies]`, `memmap2` entfernt (`sys::ReadOnlyMap`), `open_segment` nutzt `persistence::mmap::map_file` (Build ohne Feature `mmap` war rot). | `F09`, `RP-1`, `D-118` |
| 11.12.2026 | VEC-WP-12 | `publish::PublishCell<T>` (`RwLock<Arc<T>>`, nur Zeigertausch unter dem Lock, Blatt-Lock ohne weitere Locks darunter; nicht in der Store-Rangordnung R-5, da nie zusammen mit Store-Locks gehalten). `VectorWriter` (Arbeitsstand, `publish`), `VectorReader` (klonbar, `search(&self)`), `VectorIndex` nur noch Fassade. `FlatIndex` seitenweise (`PAGE_SLOTS` = 128, `Arc<Page>` mit Copy-on-Write) statt `Sq8Codes`/`MmapF32`/`slot_to_pos`; Snapshot kostet nur Zeigerkopien. `MAX_SLOT_GAP` auch im Flat-Pfad. Zuerst rot: `search_takes_shared_ref`, `reader_and_writer_are_send_sync`, `unpublished_inserts_are_invisible_to_readers`, Stresstest 8 Leser + 1 Schreiber (`tests/reader_writer.rs`, 5× grün). Loom `L-VEC-1` (`tests/loom_publish.rs`, `--cfg contextra_loom`) grün, Rot-Probe mit falscher Erwartung rot. Scheinsignal `was_rebuilt_on_open` entfernt. Plattenformat unverändert. | `F06`, `I-VEC-6` |
| 11.12.2026 | VEC-WP-13 | `VectorConfig { metric, flat_threshold, tail_limit }` im Crate (Empfehlung E-5 umgesetzt, Engine setzt die Werte; Defaults `DEFAULT_FLAT_THRESHOLD` 20 000, `DEFAULT_TAIL_LIMIT` 8 192). `covered: u32` als Präfixgrenze statt `RoaringBitmap`, `slot_order` entfernt (Reihenfolge = Slot-Reihenfolge über `FlatIndex::slots_from`). `insert` liefert `#[must_use] InsertOutcome`; `TailFull` speichert nichts, sobald `len ≥ flat_threshold` und `tail_len ≥ tail_limit` (Rückstau `D-55`). Slots unter `covered` sind unveränderlich (`InvalidInput`, `D-88`). `VectorStats { len, covered, tail_len }` für Schreiber und Leser. Fassade `VectorIndex` ohne Tail-Grenze. `open_segment` lädt ohne Grenze und setzt sie danach; Segment-Payload jetzt in Slot-Reihenfolge (Format unverändert). Zuerst rot: `insert_returns_tail_full_at_limit`, `covered_is_prefix_semantics`, dazu `tail_limit_does_not_apply_below_flat_threshold`. | `F07`, `D-70`, E-5 |
| 11.12.2026 | VEC-WP-14 | `VectorWriter::plan_build` (Tail ≥ `tail_limit/2` oberhalb `flat_threshold` oder 20 % gelöschte Knoten), `build_job(upto)`, `BuildJob::run(&AtomicBool)` baut aus Roh-`f32` über `[0, upto)` ohne Retires mit `layer_rng(build_seed)` (`VectorConfig.build_seed`), prüft `cancel` alle 64 Vektoren (`VectorError::Cancelled`, am Ende angehängt). `publish_build` prüft Generation und Überschreib-Zähler (`PublishOutcome::Stale`), trägt Retires seit dem Planen nach, lässt `[upto, now)` im Tail und veröffentlicht atomar. `delete` → `retire` ohne Inline-Neuaufbau; `HnswIndex::delete_sync` entfernt (toter Code), `retire_sync` ersetzt `retire_for_test`. `build_hnsw_prefix` entfällt (Fassade: `build_hnsw_upto`). Abweichung von §5.2: `publish()` veröffentlicht den Arbeitsstand, `publish_build(built)` den Graphen. Zuerst rot: `build_job_publishes_without_blocking_insert`, `build_abort_keeps_old_graph`, `build_job_deterministic_for_seed`, dazu `plan_build_triggers_on_half_tail`, `retire_during_build_is_applied_on_publish`, `stale_build_is_rejected` (`tests/build_job.rs`, 3× grün). Messung Insert-p99 (d = 384, letzte 5 000 Inserts, Publish alle 256): 10k 90 µs, 100k 116 µs ⇒ 1,29× (Grenze 1,5×), Einzellauf. | `F03`, `F04`, `F06`, `I-VEC-4` |
| 11.12.2026 | VEC-WP-20 | Hypothese `F08` bestätigt: `flat_recall_offset_unnormalized` (Mittelwert ≠ 0, Normen 0,1…50, alle drei Metriken) rot mit Kosinus-Recall@10 = 0,028. Korrektur: SQ8-Kalibrierung je Vektor (`lo = min`, `step = (max−min)/255`, `‖x̂‖²`) statt fester Bereich `[-1,1]`; Grobdistanz asymmetrisch (`f32`-Anfrage × `u8`-Codes, `q·x̂ = lo·Σq + step·Σqᵢcᵢ`). Keine Kalibrierphase, keine Drift, kein Plattenformat (Codes nur im Speicher; `QPARAMS`/`E-3` entfällt für den Flat-Pfad). `FlatIndex::with_quantizer` entfernt. Schranke `|q·x − q·x̂| ≤ ‖q‖₁·step/2` dokumentiert und per `sq8_cosine_matches_reference_within_bound` geprüft. Recall@10 ≥ 0,99 auf allen Metriken. Messung Flat-Suche 20k×384 Kosinus k = 10 (Einzelrechner, 60 Läufe): vorher p50 5,5 ms; naive f32-Summe 15,7 ms; mit 8-Lane-Akkumulation 3,0…3,3 ms. Offen: Kernel nach `simd` (WP-21); Drift-API im `ScalarQuantizer` betrifft nur HNSW. | `F08`, `I-VEC-2` |
| 11.12.2026 | VEC-WP-21 (teilweise) | Grobscan rechnet jetzt `u8`×`u8` über den SIMD-Kernel (`contextra_simd::dot_product_u8`, AVX2/VNNI per Laufzeit-Dispatch): Anfrage ebenfalls affin quantisiert, Zero-Point-Korrektur über `Σc` (je Vektor gespeichert) und `Σd`; Schranke im Modulkopf. `FlatScratch` + `FlatIndex::search_into` (Heap, Anfrage-Codes, Ausgabe wiederverwendet; `sort_unstable_by`). Test `flat_search_zero_alloc_steady_state` (zählender `GlobalAlloc` nach Muster `contextra-graph`, keine neue Abhängigkeit; Rot-Probe mit frischem Heap: 20 Allokationen) grün, alle drei Metriken. Bench `flat_20k_384_scratch` ergänzt. Messung auf Entwicklerrechner unter Last (Load 14…38, 8 Kerne): `flat_sq8_k10/20000` 3,0 ms (CI 2,8…3,2). **Gate B-8 (p50 ≤ 1 ms auf R1) nicht nachgewiesen**, offen: Messung auf R1, Block-Scan je Roaring-Container (Iteration allein ≈ 0,24 ms), Ablage in `evidence/`. | `F08`, B-8 |
| 11.12.2026 | VEC-WP-22 | ACORN-1-Pre-Filter statt Post-Filter: `HnswIndex::search_acorn` (`hnsw/acorn_filtered.rs`) lässt auf Schicht 0 nur lebende, festgeschriebene Knoten mit `allowed` in Kandidaten- und Ergebnismenge; nicht erlaubte Nachbarn werden einmal je Anfrage über ihre Nachbarn aufgeklappt (2-Hop), Expansionsliste ≤ `2·m`; Gleichstände `(distance, slot)`. `search_allowed_sync` und `FilteredIndex for HnswIndex` (Strahl `max(ef_search,k)·γ`) nutzen denselben Kern; der alte Trait-Körper (Post-Sammlung über ungefilterten Strahl) ist entfernt. `View::search` nach `D-122`: (B) ACORN ∪ Tail, bei weniger als `min(k, |allowed ∩ Präfix|)` Rückfall (A) und `VectorStats::acorn_fallback_total` (+ `VectorIndex::stats`); BTreeMap-Mischung entfällt (Präfix und Tail disjunkt). Zuerst rot (`tests/acorn_filter.rs`): `acorn_path_used_above_threshold` (40 von 40 Rückfälle), `filtered_5pct_recall_ge_095` (60 von 60); dazu `filtered_fallback_on_underfill_is_exact`. Messung 50k×384 Kosinus, k = 10, `ef_search` 64, unter Last (Load 18…35, Einzellauf, 200 Anfragen): ungefiltert p50 0,58 ms; 20 % (10 000 erlaubt) ACORN p50 1,0 ms gegen Flat 2,3 ms; 5 % (2 500) ACORN 2,1 ms gegen Flat 0,66 ms; Recall@10 = 1,0, 0 Rückfälle. Bei niedriger Selektivität ist Flat schneller; mit `flat_threshold` 20 000 greift ACORN dort nicht. Erste Fassung mit linearer Doppelprüfung der Expansionsliste: 5 % 6,8 ms. Gate „1 % ≤ 150 µs“ nicht auf R1 gemessen, `E-V3` (WP-51) offen. Plattenformat unverändert. | `F05`, `D-122` |
| 11.12.2026 | VEC-WP-30 | `VectorIndex::delete` baut nicht mehr im Aufruf neu (war der letzte Inline-Neuaufbau; Aufrufer plant über `plan_build`/`build_hnsw_upto`). Zuerst rot: `facade_delete_does_not_rebuild_inline` (Neuaufbau setzte `retired_in_graph` auf 0). Neu in `tests/retire.rs`: `retire_never_blocks_for_rebuild`, `recall_after_20pct_delete_ge_095` (Cluster-Fixture 1 500×32, Recall@10 ≥ 0,95 ohne Flat-Rückfall, grün), `retire_deterministic_across_runs`. Einstiegspunkt-Nachfolger ist bereits deterministisch (`do_delete`: höchste Ebene, kleinster Index). **Offen:** Nachbar-Reparatur nach `D-122` beim `retire`; Recall trägt ohne sie, `remove_with_graph_repair` scannt je Aufruf alle Knoten und wird nur auf Messung hin angeschlossen (echte Fixture: WP-50). `deletion_ghost_pointer_proptest` bleibt offen. | `F04`, `D-122` |
| 12.12.2026 | Partner `engine` Schritt 14 | `VectorWriter::raw_vector`/`slots` (Umschlüsseln, Einfrieren) und Re-Export `contextra_vector::RoaringBitmap` (Typ von `SearchRequest::allowed`; Aufrufer brauchen keine eigene `roaring`-Kante, auch `contextra-bench`). | `P8.4` |
| 12.12.2026 | WP-V0, WP-H1 | Baseline grün (`test`, `clippy -D warnings`, `fmt`, Workspace-`check`, `tests/arch`). G-01 widerlegt: Graph entspricht `hnswlib` (`VEC-F14`), kein Umbau, `RECALL_EF_FLOOR` bleibt bis zur echten Fixture (E-4). `D-43` (5) durchgesetzt: HNSW-Anteil rechnet `max(ef, 2·k)` (`VEC-F15`, zuerst rot `ef_below_two_k_is_raised_to_two_k`). Neues Gate `d43_recall_clustered_10k_ef64` (Rot-Probe `m=1`). `flush_segment`/`open_segment` als Übergang `#[doc(hidden)]` (Entfernung mit E-3; keine Aufrufer außerhalb des Crates). | `D-43`, G-01, G-02 |
| 12.12.2026 | VEC-WP-30 (G-05) | `retire` markiert nicht mehr im geteilten Graphen: ein unveröffentlichtes `retire` änderte die HNSW-Ergebnisse alter Stände (`I-VEC-6`), der Flat-Pfad nicht. Sichtbarkeit regelt auf beiden Pfaden allein `allowed`; der Graph zählt nur für die 20-%-Schwelle (Variante nach Rückfrage E-1, noch nicht in `D-122` vermerkt). Zuerst rot: `unpublished_retire_does_not_change_reader_results`. Ohne Markierung bleiben Knoten als Wegpunkte erhalten, eine Kanten-Reparatur beim `retire` entfällt. |
| 12.12.2026 | VEC-WP-30 (L-VEC-2) | Loom `reader_races_retire_and_publish_build` (`tests/loom_publish.rs`), Rot-Probe: ohne zugelassenen neuen Stand schlägt das Modell fehl (R-12). `deletion_ghost_pointer_proptest` (`tests/retire.rs`): nach Neuaufbau liefert die Suche keinen zurückgezogenen Slot. | `I-VEC-3`, `I-VEC-6` |
| 12.12.2026 | VEC-WP-24 (Teil) | Anfrageprüfung auf allen Suchpfaden: `k = 0`, `k > MAX_SEARCH_K`, NaN/Inf ⇒ `InvalidInput`, falsche Dimension ⇒ `DimensionMismatch`, auch bei leerem `allowed` (vorher leeres Ergebnis bzw. nur auf dem HNSW-Pfad geprüft). Zuerst rot: `search_rejects_invalid_requests_on_every_path`. **Offen:** `SearchHit` (mit Engine, `G-08`). **Kante Engine:** `candidate_k = 4·k` (`collection/mod.rs`) überschreitet `MAX_SEARCH_K` ab `k > 2500` und degradiert dann das Vektorsignal; die Engine soll begrenzen. `MAX_SEARCH_K` ist zudem in `vector`, `text` (10 000) und `types` (1 000) verschieden definiert. |
| 2026-12-13 | c66c4cdf1 | Abschnitt „Vorrang: Rev. 14“ in §10 ergänzt (`docs/PRODUKTSPEZIFIKATION.md`); nur Planänderung, kein Code. | `D-168` |
| 14.12.2026 | `707c2a3ab` | Einarbeitung SPEC-HO (nur Plan, kein Code): neue VEC-WP-60…63 in §8, E-7/E-8 in §10, §3, §5, §14. | – |
| 14.12.2026 | lokal | **VEC-WP-21 (Block-Scan), VEC-WP-23 (0-Alloc HNSW/ACORN), VEC-WP-62 (ACORN+SQ8), VEC-WP-32 (`compact_into`/Zeroize/`VectorScanner`), VEC-WP-52, `D-165`:** `FlatIndex::search_range_into` scannt blockweise über `allowed ∩ present` je `Page`; `SearchScratch` + `HnswScratch` (`EpochVisitedSet`, `read_ram_node_connections_into`, `greedy_descent_layer`, `VectorReader::search_into`) erreichen 0 Allokationen im Steady State (`tests/hnsw_alloc.rs`, zuvor 5 540 Allokationen in 40 Suchen); `acorn_filtered` nutzt bei aktivem SQ8 `quantize_into` samt exaktem Rescoring (`filtered_sq8_recall_within_f32_minus_0005` grün); `VectorWriter::compact_into`, `Drop`+`Zeroize` für `Page`/`VectorData` und `src/scan.rs` (`VectorScanner`, Positivkontrolle) in `tests/compact_zeroize.rs` grün; `tests/differential_prop.rs` (`I-VEC-1`, `I-VEC-2`, `T-18`) grün; `erase_and_persist`/`ErasureReceipt` (`D-165`) sowie ungenutzte `search_allowed_into` entfernt. | `F04`, `F12`, `D-43`, `D-102`, `D-165` |
| 14.12.2026 | lokal | **Architektur-Entscheidungen `E-1`/`E-3`/`E-4`/`E-7`, VEC-WP-60/61 (`EfCertificate`, `calibrate_ef`), `FrozenVectors` (`freeze`/`from_frozen`), VEC-WP-50 (`tests/recall_gate.rs` 5 000×384 ≥ 0,95), VEC-WP-53 (`pub fn` 281 → 111 ≤ 120 mit `pub_fn_and_file_budget`):** `recommended_ef_with_cert(k, Option<EfCertificate>)` und `VectorWriter::calibrate_ef` (Ziel-Recall `0.98`) ergänzt; `FrozenVectors` streamt ohne G1-`skip`-Slots für `CSG2`; `capabilities.fragment.toml` sowie Partner-`PLAN.md` (`engine`, `store`) aktualisiert. | `E-1`, `E-3`, `E-4`, `E-7`, `F10`, `F11` |
| 14.12.2026 | `61fef6414` | Partnerstand `sys`: `sweep_stale_tmp` löscht nur noch exakt passende Namen (`.{ziel}.{pid}.{seq}.tmp`) und unter Unix nur Reste beendeter Prozesse; Tests mit selbst angelegten Resten brauchen eine nicht vergebene PID. `AtomicFileWriter::commit` verweigert nach einem Schreibfehler (relevant für VEC-WP-41). `DurabilityState::clear` bleibt öffentlich. | `sys` ES-8 |
