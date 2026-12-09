<!-- PLAN.md, Rang 4 nach docs/SPEC.md §2 (D-106). Normtext steht in der SPEC; diese Datei beschreibt nur die Umsetzung. -->
# PLAN `contextra-vector`

## 1. Kopf

| Feld | Wert |
| --- | --- |
| Crate | `contextra-vector` (`crates/contextra-vector`) |
| Ring/Klasse | 0 / A |
| Disposition | umbauen (`D-132`) |
| Stand | 08.12.2026, `HEAD ec076072c` |
| Reifegrad | HNSW reif, Flat-Pfad und Löschpfad unfertig |
| Entscheidungen | D-132, D-122, D-70, D-53, D-43 |
| Befunde | `A-14`, `A-16`, `Spez. P-02`, `PA-38` |
| SPEC | §3.1, §8.3, §10.2, §10.6 |

## 2. Zweck und Abgrenzung

Vektorsuche: Flat-Scan über SQ8-Codes mit f32-Rescoring als Grundpfad, HNSW als Beschleuniger über `flat_threshold`, ACORN für Filter mit exaktem Rückfall, Segmente per `mmap`.

**Nicht Aufgabe dieses Crates:**

- Sichtbarkeit und Snapshots (kommt als `&RoaringBitmap` aus `QueryScope`)
- Dauerhaftes Schreiben (über `contextra-sys`)
- Embedding-Berechnung

## 3. Ist-Stand

Zählung am HEAD (`rg --files -t rust`, `wc -l`, `rg -c 'pub fn'`): **114** Rust-Dateien, **25905** Zeilen gesamt, davon **13759** unter `src/`, **272** `pub fn`. 60 Testdateien, 10 Benches, Fuzz vorhanden.

**Module:** `acorn/`, `casting.rs`, `compat/` (Feature `ports-compat`), `compute_pool.rs`, `distance.rs`, `error.rs`, `fixed_hasher.rs`, `hnsw/` (7 752 Zeilen), `partial_rebuild.rs`, `persistence/{header,mmap,node,mod}.rs`, `quantize/`, `types.rs`

**Fähigkeiten** (Statusmarker nach `D-107`: E entschieden · C im Code · T durch Test · M durch Messung):

| Fähigkeit | E | C | T | M | Fundstelle / Anmerkung |
| --- | --- | --- | --- | --- | --- |
| HNSW-Suche lesend | ✔ | ✔ | ✔ | ◐ | `hnsw/`; `search_k10` 28,4 µs (kleiner Index) |
| Flat-Scan als Grundpfad | ✔ | ✔ | ✔ | ✗ | `flat.rs` (`A-14`); 20k×384-p50 auf R1 noch zu messen |
| ACORN + exakter Rückfall | ✔ | ✔ | ✔ | ◐ | `index.rs` + `acorn/`; exakter Rückfall bei `|allowed| ≤ flat_threshold` (`filtered_1pct_recall` grün); Latenz auf R1 noch zu messen |
| Löschreparatur + Neuaufbau ab 20 % | ✔ | ✔ | ✔ | ◐ | `HNSW_REBUILD_DELETION_RATIO = 0.20`; `partial_rebuild.rs` entfernt (`D-122`) |
| Recall-Gate auf echten Embeddings | ✔ | ✗ | ✗ | ✗ | nur Zufallsdaten (0,604) |
| Persistenz verdrahtet | ✔ | ✔ | ✔ | – | `index.rs` (`flush_segment`/`open_segment` über `contextra-sys`, `restart_without_rebuild` grün) |

**Bekannte Defekte und Abweichungen:**

- Kein Flat-Pfad (`A-14`); Persistenz nicht an den Store-Flush gebunden (`A-16`).
- Feature `partial-index-rebuild` hält einen widerlegten Ansatz am Leben (`D-122`).
- `compat/` dupliziert Port-Typen.

## 4. Abhängigkeiten

| Richtung | Am HEAD | Ziel | Grund |
| --- | --- | --- | --- |
| intern | `simd`; `ports`, `sys`, `types` (opt.) | `simd`, `ports`, `sys`, `types` | Features `ports-compat` und Optionalität entfallen |
| Nutzer | `engine`, `bench` | unverändert | – |

**Externe Abhängigkeiten:** `roaring`, `memmap2` (über `sys`), `rayon`.

## 5. Zielarchitektur

```
contextra-vector/src/
  flat.rs        FlatIndex { codes: Sq8Codes, raw: Option<MmapF32> } ; search(q, k, allowed: &RoaringBitmap)
  hnsw/          Graph, Suche (lesend), insert, repair_on_delete (2-Hop), rebuild (Hintergrund)
  acorn/         gefilterte Traversierung; fällt auf flat::search zurück
  quantize/      SQ8
  segment.rs     unveränderliche Segmente (mmap), Schreiben über contextra-sys (V4)
  index.rs       VectorIndex: Flat bis flat_threshold, darüber HNSW([0,covered)) ∪ Flat(tail)
```
```rust
pub struct SearchRequest<'a> { pub query: &'a [f32], pub k: usize, pub allowed: &'a RoaringBitmap, pub ef: usize }
impl VectorIndex { pub fn search(&self, r: &SearchRequest) -> Vec<(ChunkSlot, f32)>; }
```
Nebenläufigkeit: Suche lesend (`&self`), Einbau im Applier-Thread, Neuaufbau in einem Hintergrund-Thread mit Veröffentlichung per Zeiger-Tausch.

## 6. Datenformate und Persistenz

HNSW-Snapshot und Vektorsegmente unter `store_format` 6, geschrieben über `contextra-sys` (`V4`). Der Index ist abgeleitet: fehlt der Snapshot, sucht die Engine flach, bis der Hintergrundaufbau fertig ist (SPEC §6.7). Formatwechsel bis 1.0 ohne Migration (`D-92`).

## 7. Fehlerverhalten

| Fall | Verhalten | Beleg (Test) |
| --- | --- | --- |
| NaN/Inf im Vektor | `InvalidInput` beim Einfügen (`D-130`) | Schritt 4 |
| EIO/ENOSPC beim Segment-Schreiben | Fehler an den Flush; Store `ReadOnlyDegraded` (R-10) | `store` Crash-Matrix |
| Abbruch des Neuaufbaus | alter Graph bleibt aktiv; halbfertiger Graph wird verworfen | Schritt 3 |
| Poison | keine `std`-Mutex; `parking_lot` | – |

## 8. Invarianten und Garantiegrenzen

1. **I-VEC-1** Ein Treffer liegt immer in `allowed`.
2. **I-VEC-2** Unter `flat_threshold` ist Recall@k = 1,0 bis auf SQ8-Rescoring-Grenze.
3. **I-VEC-3** Suche verändert keinen Zustand.
4. **I-VEC-4** Gelöschte Knoten erscheinen nie als Treffer; Reparatur ändert nur Kanten.

**Garantiegrenze:** Gelöschte Vektoren bleiben bis zum Neuaufbau bzw. `erase` physisch im Snapshot; das deckt SPEC §5.5 Nr. 1.

## 9. Öffentliche API

`VectorIndex`, `SearchRequest`, `FlatIndex`, `HnswConfig`, `Sq8`. Ziel ≤ 120 `pub fn` (HEAD 272), ≤ 70 Dateien `src`.

## 10. Umsetzungsschritte

Ein Schritt = ein PR. Der Test des Schritts wird zuerst geschrieben und ist rot aus dem genannten Grund; danach die einfachste korrekte Umsetzung. Größe: S ≤ 200, M ≤ 600, L ≤ 1 500 geänderte Zeilen. „Rückbau“ = Anteil gelöschter Zeilen.

| Nr. | WP | Schritt | Test zuerst (rot, weil …) | Fertig, wenn | Größe | Rückbau |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | `V1` | `flat.rs` mit `search(q, k, allowed)` | `flat_exact_recall_is_one` auf 5k-Fixture (rot: Modul fehlt) | Recall = 1,0, p50 20k×384 ≤ 1 ms Ziel | M | 0 % |
| 2 | `V1` | `VectorIndex` kombiniert HNSW + Flat-Tail; Sichtbarkeit nur über `allowed`, `seq_log` und `compact_seq_log` entfallen (`A-03`, `A-04`) | `tail_is_searched_before_hnsw_covers` und `search_does_not_copy_seq_log` (rot) | Insert wartet nie auf HNSW; `rg seq_log crates/contextra-vector` leer | M | 10 % |
| 3 | `F3.4` | Löschreparatur 2-Hop und Hintergrund-Neuaufbau ab Schwelle; `partial_rebuild.rs` und Feature entfernen | `recall_after_20pct_delete_ge_095` auf echter Fixture (rot: 0,436-Pfad) | ≥ 0,95 bei 20 % | L | 40 % |
| 4 | `F1.3` | NaN/Inf-Prüfung beim Einfügen | `insert_nan_rejected` (rot: wird akzeptiert oder in Kernel geprüft) | Fehler `InvalidInput` | S | 0 % |
| 5 | `F3.4` | ACORN mit exaktem Rückfall bei `|allowed| ≤ flat_threshold` | `filtered_1pct_recall` (rot: ACORN-1 verliert Treffer) | Recall@10 ≥ 0,95 bei 1 % | M | 10 % |
| 6 | `F3.4` | `compat/`, Features `ports-compat`, `docid-128` entfernen | `cargo build -p contextra-vector --all-features` ohne diese (rot) | ≤ 70 Dateien | M | 100 % |
| 7 | `V4` | Segmente über `contextra-sys` an den Flush binden | `restart_without_rebuild` (rot: Neuaufbau beim Öffnen) | Kaltstart-Gate | L | 20 % |

## 11. Teststrategie

- Recall auf eingefrorener Fixture 5 000 × 384 f16 in CI; ≥ 25 000 auf R1 (`D-121`).
- Property-Test: Treffer ⊆ `allowed`.
- Benches `E-V1`, `E-V2`, `E-V3` in `contextra-bench`.
- Fuzz auf Segment-Header.

## 12. Gates und Messungen

| Gate | Befehl / Messung | Schwelle | Status |
| --- | --- | --- | --- |
| HNSW `search_k10` 100k×384 | Bench R1 | p50 ≤ 150 µs | ungemessen auf 100k |
| Gefilterte Suche 1 % | Bench R1 | ≤ 150 µs | 809 µs |
| Recall@10 echte Embeddings | Fixture | ≥ 0,95 | nur Zufallsdaten |
| `flat_threshold` | `E-V1` | Crossover | Ziel 20 000 |

## 13. Risiken und Rückfall

| Risiko | Wirkung | Rückfall |
| --- | --- | --- |
| Echte Fixture zu groß für Git | Repo wächst | 5 000 × 384 f16 ≈ 3,75 MiB; volle Größe nur auf R1 |
| Reparatur verschlechtert Recall stärker als erwartet | Gate rot | Schwelle aus `E-V2` senken |

## 14. Offene Abhängigkeiten zu anderen Crates

| Partner | Abhängigkeit | Gegenstück |
| --- | --- | --- |
| `contextra-engine` | `search(q, k, allowed)` und Flat-Pfad (vector Schritt 1–2) | `crates/contextra-engine/PLAN.md` §14 |
| `contextra-sys` | Segmente über `sys` (vector Schritt 7) | `crates/contextra-sys/PLAN.md` §14 |
| `contextra-simd` | NaN-Prüfung beim Einfügen (vector Schritt 4) | `crates/contextra-simd/PLAN.md` §14 |
| `contextra-bench` | Experimente `E-V1`…`E-V3` | `benchmarks/contextra-bench/PLAN.md` §14 |

## 15. Änderungsprotokoll

| Datum | HEAD | Änderung | Entscheidung |
| --- | --- | --- | --- |
| 08.12.2026 | `ec076072c` | Erstfassung Rev. 13 | D-132 |
| 09.12.2026 | `plan/vector-s4` | Schritt 4 (`F1.3`): NaN/Inf-Prüfung in `ScalarQuantizer::quantize` ergänzt, `insert_nan_rejected` grün | D-130, D-132 |
| 09.12.2026 | `plan/vector-s1` | Schritt 1 (`V1`): `flat.rs` (`FlatIndex`, `Sq8Codes`, `MmapF32`) mit `search(q, k, allowed)`; `flat_exact_recall_is_one` grün | D-70, D-132 |
| 09.12.2026 | `plan/vector-s2` | Schritt 2 (`V1`): `index.rs` (`VectorIndex`, `SearchRequest`) mit `HNSW([0, covered)) ∪ Flat(tail)`; `seq_log` und `compact_seq_log` entfernt (`A-03`, `A-04`) | D-70, A-03, A-04 |
| 09.12.2026 | `plan/vector-s3` | Schritt 3 (`F3.4`): Löschreparatur + Neuaufbau ab 20 % (`HNSW_REBUILD_DELETION_RATIO = 0.20`); `partial_rebuild.rs` und Feature `partial-index-rebuild` entfernt (`D-122`); `recall_after_20pct_delete_ge_095` grün | D-122 |
| 09.12.2026 | `plan/vector-s5` | Schritt 5 (`F3.4`): Exakter Rückfall auf `FlatIndex` bei `|allowed| ≤ flat_threshold` und `< k` Treffern in `VectorIndex::search`; `filtered_1pct_recall` grün | D-70 |
| 09.12.2026 | `plan/vector-s6` | Schritt 6 (`F3.4`): `src/compat/`, Features `ports-compat` und `docid-128` entfernt; `ports`, `sys`, `types` Pflicht-Abhängigkeiten; `--all-features` grün | D-132 |
| 09.12.2026 | `plan/vector-s7` | Schritt 7 (`V4`): `flush_segment` (atomar über `contextra-sys`) und `open_segment` (per `mmap`, ohne Neuaufbau) + `parse_segment_header`; `restart_without_rebuild` grün | A-16 |
