# PLAN.md — `contextra-vector` (Implementierungs- & Stabilisierungsspezifikation)

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> **Stand:** 2026-12-02 · **Basis-HEAD:** `b792f7f32`
> **Normative Basis (`docs/SPEC.md` §2):**
> 1. `docs/SPEC.md` (MSA v3.2 – Final, inkl. Erratum `E-34`: §3.1, §3.2 `D-33`/`D-34`, §4 `R-1`..`R-9`, §5, §7.3, §8.3, §9 `F0.5`/`F1.2`/`F1.7`/`F1.3`/`F3.4`)
> 2. `docs/ENTSCHEIDUNGEN.md` (Rev. 6, `D-01`..`D-37`)
> 3. `capabilities.toml` (Ist-Abgleich gegen §3.1 Soll-Abhängigkeiten)
> 4. Verifizierter Codebestand in `crates/contextra-vector/` am `HEAD b792f7f32` (Basis-Analyse `7c4f50b80`)
> 5. **Zerlegte Befund- & Stabilisierungsquellen (Rang 5, bei Widerspruch gewinnt `docs/SPEC.md` MSA v3.2):** `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` (`B-01`, `B-02`, `P-02`, `P-05`, `P-06`, `G-01`–`G-04`, `G-06`, `M-06`, `M-07`), `docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md` (`B-01`, `P-02`, `P-03`, `P-04`, `WP-P0-1`, `WP-14`, `WP-14B`)
> **Crate-Position:** Ring 0 / Klasse A (`#![forbid(unsafe_code)]`, kein `tokio` im Produktionspfad)

---

### Quellen- & Befund-Traceability (`SPEC.md` · `Fehlerinventar` · `Audit-Plan`)
| Quelle & ID | Befund / Vorgabe für `contextra-vector` | Ziel-WP | `TASKS.md` |
| --- | --- | --- | --- |
| Fehlerinventar `B-02`, `G-01`, `G-02` · `SPEC` §4 `R-9` | `docid_128_hnsw` über `docid-128 = ["contextra-types?/docid-128"]` verdrahten; `autotests = false` (`Cargo.toml:8`, aktuell 10 `[[test]]`-Binaries ab `faa991a9d`) auf `≤ 8` Binaries bündeln; Clippy-Clean | `WP-01` | `F0.5` |
| Fehlerinventar `M-07` · `SPEC` §3.2 #2, §5, `D-34` Rev. 6 (`E-34`) | `compat/purge.rs` (`HnswPurger`) entfernen; `HnswErasure` (`erased_docs`-Leak-Fix, on-disk Compact-Save + Re-Mmap + Unlink) & `HnswScanner` fertig verdrahten | `WP-02` | `F1.2` |
| Fehlerinventar `B-01`, `M-07` · Audit `WP-P0-1` · `SPEC` §3.2 `D-33` | `diskann/` (inkl. `E0308` in `vector_index_impl.rs:184`) & `quantize_rabitq.rs` entfernen; `default = ["std", "mmap", "simd", "ports-compat"]`; `capabilities.toml` synchronisieren | `WP-03` | `F1.7` |
| Fehlerinventar `G-03` · `SPEC` §4 `R-7` | `bincode` aus `[dev-dependencies]` und 2 Tests entfernen | `WP-04` | `F1.3` |
| Fehlerinventar `P-02`, `P-05`, `P-06`, `G-04`, `G-06`, `M-06` · Audit `WP-P0-1`, `WP-14` · `SPEC` §7.3, §8.3, `D-35` | Read-only HNSW-Search + Scratch-Buffer; 2 rote Mmap-Tests fixen; `partial_rebuild` 2-Hop-Rewiring (`0.436` → `≥ 0.514`); fusioniertes `compute_distance` (`≤ 1,2× simd_auto`) + Legacy-`u8`-Wrapper raus; `acorn`/`overfetch` Benches prüfen; 8-Kern-`contention_bench`; Fuzz/Miri (`F4.1`) | `WP-05` | `F3.4`, `F4.1` |

---

## 1. Baseline & Evidenz (`HEAD b792f7f32`, Basis-Analyse `7c4f50b80`)

*(Hinweis zum Fortschritt seit `7c4f50b80`: Commit `faa991a9d` hat `autotests = false` in `Cargo.toml:8` gesetzt — derzeit mit 10 `[[test]]`-Einträgen; das Ziel `≤ 8` Binaries aus `WP-01` sowie `WP-02`–`WP-05` bleiben offen.)*

### 1.1 Verifizierter Build-, Lint- & Test-Stand
- **Formatierung (`cargo fmt -p contextra-vector -- --check`):**
  - Historische Baseline (`target/vector-baseline/fmt.log`): 2 168 Diff-Zeilen (`G-01`).
  - Am `HEAD 7c4f50b80`: **0 Diff-Zeilen** (bereits durch vorlaufende Commits inkl. `6dfa1b205` bereinigt; workspace-weites `fmt --check` bleibt Gate in `F0.5`).
- **Clippy:**
  - Historische Baseline (`target/vector-baseline/clippy-default.stderr`, `clippy-exp.stderr`): **239** (`lib`) + **27** (`lib test`) Fehler unter Default-Features bzw. **325** (`lib`) + **43** (`lib test`) Fehler unter Experimental-Features (`G-02`, teilweise in PR #6119 reduziert; am `HEAD` bleiben u. a. `unreachable_patterns`, `deprecated`-Warnungen auf `compat/purge.rs`, `write_atomic` sowie Altlasten unter `diskann/`).
- **Test-Binaries (`R-9`):** **66** Integrationstest-Dateien unter `crates/contextra-vector/tests/*.rs` (ohne `autotests = false` in `Cargo.toml`) erzeugen hohe Link-Latenz.
- **Feature-Gate `docid_128_hnsw` (`B-02`):**
  - `Cargo.toml:141-142` trägt bereits `required-features = ["docid-128", "ports-compat"]` (Commit `6dfa1b205`; `target/vector-baseline/test-docid128.log`: 2/2 PASS).
  - Offen in `Cargo.toml:47`: `docid-128 = []` leitet noch nicht an `"contextra-types?/docid-128"` weiter.
- **2 vorbestehend rote Mmap-Tests (`P-05`, `evidence/2026-12-01-wp14-distance-validation/README.md:98-103`, `target/vector-baseline/test-exp-docid128.log:822-836`):**
  1. `tests/mmap_malformed_data_test.rs::test_mmap_connection_len_overflow_returns_err` (`:149-211`): scheitert bereits in `MmapIndex::open` mit `VectorError::Format(FormatError::DocIdWidth)` (`persistence/mmap.rs:148-150`), weil `:165` `nodes_offset = 84` setzt, `:171` aber `header.to_bytes()` mit `HnswHeader::SIZE = 85` Bytes schreibt → `NodeRecord` ist um 1 Byte versetzt.
  2. `tests/mmap_neighbor_validation.rs::corrupt_neighbor_id_is_skipped` (`:18-58`): scheitert in `MmapIndex::open` (`persistence/mmap.rs:88-94`) mit `Corrupt { section: Trailer, kind: Checksum }`, weil `index.save(&path)` einen V4-Snapshot mit 48-Byte-Blake3-Trailer (`append_v3_trailer`) schreibt, der Test aber `:45-48` Bytes im Body überschreibt ohne den Trailer anzupassen.

### 1.2 Recall-, Distanz- & Contention-Evidenz
- **Recall-Kurven (`target/vector-recall/`, `n = 10 000`, `dim = 128`, `queries = 50`, `seed = 42`):**
  - `delete_search/recall_{0,10,30,50}.json`: `0.598` (0 %) → `0.580` (10 %) → `0.540` (30 %) → **`0.514`** (50 %).
  - `partial_rebuild/recall_{0,10,30,50}.json`: `0.604` (0 %) → `0.588` (10 %) → `0.498` (30 %) → **`0.436`** (50 %, Befund `P-02`).
  - Verifizierte Ursache am Code (`src/hnsw/core_rebuild.rs:668-771`): `rebuild_region_sync` filtert Kanten auf `tombstoned_set` heraus (`:728-741`), führt aber **keinerlei 2-Hop-Rewiring** über lebende Nachbarn durch (`select_neighbors_heuristic_with_batch` fehlt völlig). Bei 50 % Löschung halbiert sich der Knotengrad statt überbrückt zu werden.
- **Distanz-Validierung (`evidence/2026-12-01-wp14-distance-validation/README.md`, Referenz `868a64362`, 2 vCPUs):**
  - `vector_public / simd_auto` (1536 d Cosine): von `7,9×` auf **`1,44×–1,59×`** (`238–244 ns` vs. `150–170 ns`) gesenkt — verfehlt Ziel **`≤ 1,2× simd_auto`** (`docs/SPEC.md` §10.2), weil `compute_distance` (`src/distance.rs:555-559`) zwei getrennte `validate_vector`-Pässe (~85–90 ns) vor `compute_distance_trusted` ausführt.
  - `vector_trusted / simd_auto`: `0,89×–0,97×` (`144–155 ns`). `euclidean_f32_bytes / euclidean_f32` (`768 d`): `1,03×–1,05×` (Parität).
- **Lock-Contention (`evidence/2026-12-01-wp14b-contention-baseline/README.md`, `benches/contention_bench.rs`):**
  - Auf 2 vCPUs (12 Threads: 4 Reader + 1/4/8 Writer, `dim = 64`, `PRELOAD = 2 000`): p50 `102,6 / 100,5 / 104,6 µs`, p99 `4,88 / 4,55 / 4,72 ms`, p99-Ratio **`1,00 / 0,93 / 0,97`**. Durch CPU-Überbelegung nicht aussagekräftig → Re-Messung auf ≥ 8 dedizierten Kernen erforderlich (`D-35`).
- **ACORN & Overfetch (`target/vector-baseline/{acorn_vs_post_filter,overfetch_selectivity}.log`):**
  - ACORN: `68,19 µs` (50 %), `16,35 µs` (10 %), `12,20 µs` (1 % Selektivität). Overfetch: `252,06 µs` (1 %), `290,21 µs` (5 %), `329,33 µs` (20 %).

### 1.3 Rückbau- & Abhängigkeitsabgleich (`D-33`, `D-34` Rev. 6, `E-34`, §3.1)
- **Tote Module (`D-33`):** `src/diskann/` (12 Dateien, **4 270 LOC** + `src/compat/diskann_vector_index.rs` **103 LOC**, enthält Build-Bruch `E0308` in `src/diskann/vector_index_impl.rs:184` sowie No-op-Transaktionen/$O(N \cdot P)$-Inserts) und `src/quantize_rabitq.rs` (**525 LOC**, 0 Produktionsaufrufer).
- **Erasure-Altlast & Lücken (`E-34`):** `src/compat/purge.rs` (**240 LOC**, `HnswPurger` mit `#[allow(deprecated)]`) entfällt. `HnswErasure` (`src/compat/erasure.rs:80-189`) und `HnswScanner` (`src/compat/scanner.rs`) bleiben: `on_gate` (`:85-93`) leakt `erased_docs` dauerhaft im RAM; `purge` (`:148-188`) ruft nur `index.remove(doc)` ohne on-disk Compact-Save/Re-Mmap/Unlink (`bytes_freed: 0`).
- **`capabilities.toml:252-257` vs. `docs/SPEC.md` §3.1:** `capabilities.toml` führt noch `'contextra-crypto'`, `'contextra-sync'` und `'diskann-index'`. `rg` über `crates/contextra-vector/` bestätigt **0** Referenzen auf `contextra-crypto` und `contextra-sync` (weder in `Cargo.toml` noch in `src/`/`tests/`).
- **`bincode` (`R-7`):** Nur in `Cargo.toml:66` (`[dev-dependencies]`), `src/quantize/tests.rs:45-46` und `tests/sq8_bias_calibration.rs:25-26` (0 produktive Nutzung).

---

## 2. Schwachstellen- & Optimierungsmatrix

| ID | Komponente (`Datei:Zeile`) | IST-Schwachstelle | Konkrete Maßnahme & Trade-off | Prio | MSA-Ref | WP |
| --- | --- | --- | --- | --- | --- | --- |
| **V-01** | `tests/*.rs` (66 Dateien), `Cargo.toml:47,141-142`, Clippy | 66 separate Test-Binaries (`R-9`); `docid-128` leitet `contextra-types?/docid-128` nicht weiter (`:47`); Clippy-Warnungen (`unreachable_patterns`, deprecated `write_atomic`) | `autotests = false` + Bündelung auf ≤ 8 Test-Binaries; `docid-128 = ["contextra-types?/docid-128"]`; Clippy-Clean | **P0** | §4 `R-9`, `B-02`, `G-02` | `WP-01` |
| **V-02** | `compat/purge.rs` (240 LOC), `compat/erasure.rs:80-189`, `hnsw/deletion.rs:435-438`, `hnsw/mod.rs:24-26`, `lib.rs:83` | `HnswPurger` veraltet (`E-34`); `HnswErasure::on_gate` & `HnswIndex::remove` leaken `erased_docs` im RAM; `HnswErasure::purge` lässt mmap-Datei unkompaktiert auf Disk (`bytes_freed = 0`) | `compat/purge.rs` entfernen; `erased_docs` nach `purge`/Compact bereinigen; on-disk Compact-Save + Re-Mmap + Unlink bei leerem Index; `HnswErasure`/`HnswScanner`-Tests | **P0** | §5 `D-34` Rev. 6, `E-34`, `F1.2` | `WP-02` |
| **V-03** | `src/diskann/` (4 270 LOC), `compat/diskann_vector_index.rs` (103 LOC), `src/quantize_rabitq.rs` (525 LOC), `Cargo.toml:34,39-42,48-49,112-139`, `capabilities.toml:252-257` | Toter/kaputter Code (`B-01` `E0308` in `diskann/vector_index_impl.rs:184`, `RaBitQ` ungenutzt); Default-Features ohne `mmap`/`simd`; `capabilities.toml` enthält `crypto`/`sync`/`diskann` | `diskann/` + `quantize_rabitq.rs` + Feature-Flags/Tests komplett entfernen; `default = ["std", "mmap", "simd", "ports-compat"]`; `capabilities.toml`-Cleanup auf §3.1 ausweisen | **P0** | §3.1, §3.2 `D-33`, §7.3, `F1.7` | `WP-03` |
| **V-04** | `Cargo.toml:66`, `src/quantize/tests.rs:45-46`, `tests/sq8_bias_calibration.rs:25-26` | `bincode` (`RUSTSEC-2025-0141`) noch in `[dev-dependencies]` und 2 Unit/Integrationstests | `serde_json` / binären LE-Roundtrip verwenden; `bincode` aus `Cargo.toml` entfernen | **P1** | §4 `R-7`, `F1.3` | `WP-04` |
| **V-05** | `hnsw/core_search.rs:54-171`, `hnsw/arena.rs:299-337` | `search_layer_with_context` mutiert Arena im Read-Pfad (`try_relink_pruned_neighbors`, `:143-170`) und allokiert Per-Node-`Vec<u32>` (`:110`, `:149`) | Arena-Mutation aus Suchpfad entfernen (Reparatur nur in Rebuild/`compact()`); Thread-/Query-lokalen Scratch-Buffer für Nachbarlisten einführen | **P0** | §7.3, `F3.4` | `WP-05` |
| **V-06** | `tests/mmap_malformed_data_test.rs:157-195`, `tests/mmap_neighbor_validation.rs:43-51`, `persistence/mmap.rs:88-151` | 2 rote Mmap-Tests (`P-05`): `nodes_offset = 84` vs. `HnswHeader::SIZE = 85` (`Format(DocIdWidth)`); mutierter V4-Snapshot ohne Trailer-Update (`Checksum`) | Header-Layout/Offset-Fixture (`85` B bzw. V2/V4-konform) und V4-Test-Trailer korrigieren + `MmapIndex`-Bounds-Checks absichern | **P0** | §7.3, `P-05`, `F3.4` | `WP-05` |
| **V-07** | `hnsw/core_rebuild.rs:668-771`, `benches/partial_rebuild_recall_bench.rs` | `rebuild_region_sync` entfernt Tombstone-Kanten ohne 2-Hop-Rewiring → Recall@10 bricht bei 50 % auf `0.436` ein (`P-02`) | 2nd-Order-Live-Rewiring via `select_neighbors_heuristic_with_batch` in `rebuild_region_sync` + Recall-Test (`≥ delete_search`-Baseline `0.514`) | **P1** | `P-02`, `VETO-F02`, `F3.4` | `WP-05` |
| **V-08** | `src/distance.rs:555-559, 619-682` | `compute_distance` macht 2 Separate `validate_vector`-Pässe (`1,44×–1,59× simd_auto`); veraltete unfehlbare `u8`-Wrapper (`:619-682`) neben `try_*_u8` | Auf fusioniertes `contextra_simd::compute_distance` umstellen (`≤ 1,2× simd_auto`); unfehlbare Legacy-`u8`-Wrapper entfernen | **P1** | §7.3, §8.3, `F3.4` | `WP-05` |
| **V-09** | `benches/contention_bench.rs`, `hnsw/types.rs:131-143` | `WP-14B` auf 2 vCPUs unverwertbar (`D-35`); möglicher Konflikt von `Arc<CoreSnapshot>` mit `INV-VEC-ZEROIZE-1` | 8-Kern-`contention_bench` ausführen; nur bei Reader-p99 > `1,5×` Umbau über Chunked-Payload-Arena/`Arc<CoreSnapshot>` | **P2** | `D-35`, `F3.4` | `WP-05` |

---

## 3. Kapselung, Invarianten & Architektur-Hygiene

1. **Autarker Kern (`INV-VEC-AUTARK-1`):**
   - `crates/contextra-vector/src/compat/` ist die **einzige** Brücke zu `contextra-ports`, `contextra-types` und (künftig) `contextra-mvcc`. Außerhalb von `compat/` dürfen keine `contextra_ports::*`- oder `contextra_types::*`-Imports auftreten.
   - `#![forbid(unsafe_code)]` (`src/lib.rs:21`): jegliches `mmap` läuft über `contextra-sys` (`persistence/mmap.rs:24`), jegliches SIMD über `contextra-simd` (`distance.rs:534-616`).
   - Zero-Panic (`R-1`, `src/lib.rs:23-30`): `unwrap_used`, `expect_used`, `panic`, `indexing_slicing`, `cast_possible_truncation`, `cast_sign_loss` = `deny` im Produktionscode.
2. **Speicher-, Slot- & Löschinvarianten:**
   - **`INV-HNSW-SLOT-1`:** Gelöschte Node-/Arena-Slots werden erst nach vollständigem Rebuild (`compact()`/`rebuild_sync`) über `free_list` wiederverwendet.
   - **`INV-VEC-ZEROIZE-1`:** `HnswIndex::remove` und `HnswErasure::purge` überschreiben Vektor-Payloads (`VectorData::{F32, U8}`) und Arena-Nachbarlisten sofort mit Nullen (`zeroize`) und setzen `node.doc_id = DocId::MIN`; bei on-disk-Präsenz folgt Compact-Save (oder Unlink bei `0` lebenden Knoten) und `erased_docs`-Bereinigung.
   - **`INV-VEC-FSYNC-1` (`R-4`):** Fehler nach `rename` in `persistence::durable` vergiften `cold.durability` (`VectorError::DurabilityPoisoned`); kein doppeltes `fsync` auf demselben Handle.
   - **`INV-VEC-NOPANIC-1`:** `HnswHeader::try_from_bytes`, `NodeRecord::from_bytes`, `MmapIndex::open`, `get_vector` und `get_connections` prüfen alle Längen, Offsets und Nachbar-IDs (`val < node_count`) ohne Panic.
   - **`INV-SIMD-FINITE-1`:** `validate_vector` und `compute_distance` weisen NaN/±Inf fail-closed zurück; `compute_distance_trusted` spart im vorvalidierten Hot-Path den Scan ein.
   - **`VETO-F02`:** `partial-index-rebuild` bleibt opt-in (`default` aus), bis `test_partial_rebuild_recall_regression` über > 30 Tage stabil grün ist.
3. **Lock-Hierarchie (`src/hnsw/types.rs:146-154`):**
   - Streng aufsteigend: `L1 cold.save_mutex` → `L2 hot.write_mutex` → `L3 hot.nodes` → `L4 hot.doc_to_node` → `L5 cold.deleted_nodes` → `L6 cold.mmap_index` → `L7 cold.{quantizer, sq8_bias, seq_log, erased_docs}` → `L8 hot.arena (offsets → capacities → count_offsets → counts → arena)` → `L9 cold.{clock, metrics_sink, traversal_tracker}`.
   - Im Lesepfad (`core_search.rs`) sind ab `WP-05` ausschließlich Read-Locks erlaubt (kein `try_write` auf `arena`). Keine Sync-Locks über `.await` oder I/O (`fsync`/`rename`).
4. **`capabilities.toml`-Bereinigung (`docs/SPEC.md` §3.1):**
   - Ziel in `capabilities.toml` (im Workspace-Schritt `F0.5`/`F1.7` synchron zu aktualisieren):
     - `may_depend_on = ['contextra-mvcc', 'contextra-ports', 'contextra-simd', 'contextra-sys', 'contextra-types']` (`contextra-crypto` und `contextra-sync` entfernen — 0 Nutzungen im Crate).
     - `description` & `capabilities` von `DiskANN`/`diskann-index` befreien (`['hnsw-index', 'scalar-quantization', 'acorn-filtering']`).

---

## 4. Abhängigkeitsgraph (DAG) & Cross-Crate-Schnittstellen

```text
WP-01 (F0.5: Test-Binaries ≤ 8, docid-128-Forwarding, Clippy-Clean)
  ├──► WP-02 (F1.2: compat/purge.rs raus, HnswErasure Leak-Fix + Compact-Save/Unlink)
  └──► WP-03 (F1.7: diskann/ & quantize_rabitq.rs raus, default-Features + capabilities.toml-Sync)
          │
          ▼
       WP-04 (F1.3: bincode aus dev-deps & Tests entfernen)
          │
          ▼
       WP-05 (F3.4: Read-only Search + Scratch-Buffer, 2 Mmap-Tests, partial_rebuild Rewiring,
                     fused SIMD compute_distance ≤ 1,2×, 8-Kern contention_bench)
```

- **Cross-Crate-Schnittstellen:**
  - **`contextra-simd` (`F3.4` / `WP-05`):** Liefert fusionierte `all_finite`-Distanzberechnung in `contextra_simd::compute_distance` (`Cosine`, `Euclidean`, `DotProduct` über Scalar, AVX2, AVX-512, NEON). `contextra-vector/src/distance.rs` delegiert direkt ohne Doppel-Pass.
  - **`contextra-sys` (`F1.7` / `WP-03`):** `mmap` wird Standard-Feature (`default = ["std", "mmap", "simd", "ports-compat"]`); `persistence::mmap::map_file` nutzt `contextra_sys::mmap_readonly`.
  - **`contextra-ports` & `contextra-types` (`F0.5`, `F1.2`):** `HnswErasure` implementiert `ErasureLayer`, `HnswScanner` implementiert `LayerScanner`; `HnswPurger` (`Purger`) entfällt synchron mit `ports`-/`engine`-`F1.2`. `docid-128` leitet an `contextra-types?/docid-128` weiter.
  - **`contextra-engine` (`F1.2`):** Registriert `HnswErasure` beim `Collection`-Öffnen in `LayerRegistry` (`collections.rs`) und übergibt Index-Dateipfad bzw. nutzt den gehärteten `purge`-Pfad (inkl. Compact-Save/Unlink).
  - **`contextra-mvcc`:** In `docs/SPEC.md` §3.1 als erlaubte interne Abhängigkeit vorgesehen (Snapshot-Integration); aktuell noch nicht in `Cargo.toml` eingebunden.

---

## 5. Detail-Arbeitspakete (`WP-01` … `WP-05`)

### `WP-01` — Workspace-Hygiene, `docid-128`-Forwarding & Test-Binary-Konsolidierung (`F0.5`)
- **Workspace-WP:** `F0.5` · **Abhängigkeiten:** `–` · **Unblocks:** `WP-02`, `WP-03`
- **Datei-Scope:**
  - Modify: `crates/contextra-vector/Cargo.toml` (`:47` `docid-128 = ["contextra-types?/docid-128"]`; `autotests = false` + ≤ 8 `[[test]]`-Gruppen-Binaries), `crates/contextra-vector/tests/` (Zusammenführung der 66 Einzeldateien in max. 6–8 konsolidierte Runner-Dateien unter Beibehaltung aller Testfunktionen), sowie verbliebene Clippy-Warnungen in `src/hnsw/{vector_index_impl.rs:195, core_search.rs:406,697}`, `src/distance.rs:154,216`, `src/quantize/mod.rs:492` (`unreachable_patterns` auf erschöpfendem `DistanceMetric`), `tests/persistence_mutation_matrix_test.rs:5,35` (deprecated `write_atomic`).
- **Tests:** Alle bestehenden HNSW-, SQ8-, ACORN-, Persistence- und `docid_128_hnsw`-Tests laufen unverändert grün; `cargo test -p contextra-vector --features docid-128 --locked` testet echte 128-Bit-`contextra_types::DocId`s.
- **Gate:** `./scripts/verify.sh -p contextra-vector` (`fmt`, `clippy --all-targets -- -D warnings`, `test --locked`, `test --features docid-128 --locked`), max. 8 Test-Binaries unter `[[test]]`.

### `WP-02` — `HnswPurger`-Rückbau & `HnswErasure`/`HnswScanner`-Härtung (`F1.2`, `E-34`)
- **Workspace-WP:** `F1.2` · **Abhängigkeiten:** `WP-01` (und Workspace-`F1.1` für `ports`-Deprecations) · **Unblocks:** `WP-04`
- **Datei-Scope:**
  - Delete: `crates/contextra-vector/src/compat/purge.rs` (240 LOC)
  - Modify: `crates/contextra-vector/src/compat/mod.rs` (`:14` `pub mod purge;` entfernen), `crates/contextra-vector/src/hnsw/mod.rs` (`:24-26` `hnsw_purger`/`HnswPurger`-Export entfernen), `crates/contextra-vector/src/lib.rs` (`:83` `hnsw_purger`/`HnswPurger` aus Re-Export entfernen, `hnsw_scanner`/`HnswScanner` behalten), `crates/contextra-vector/src/compat/erasure.rs` (`:80-189`), `crates/contextra-vector/src/hnsw/deletion.rs` (`:403-442`), `crates/contextra-vector/tests/hnsw_scanner_purge_test.rs` (oder konsolidiertes Erasure-Test-Binary).
- **Konkrete Implementierung:**
  1. **Memory-Leak-Fix in `erased_docs` (`compat/erasure.rs:85-94`, `deletion.rs:435-438`, `hnsw/types.rs:268`):** `on_gate` maskiert Dokumente für G1 in `erased_docs`; nach Abschluss von `purge` (sobald alle betroffenen RAM-/Mmap-Knoten genullt, aus `doc_to_node` entfernt und auf Disk bereinigt sind) sowie nach `compact()`/`rebuild_sync()` werden bereits physisch getilgte `DocId`s wieder aus `erased_docs` ausgetragen, sodass die Menge im Dauerbetrieb nicht unbegrenzt wächst.
  2. **On-disk Compact-Save / Unlink (`compat/erasure.rs:97-189`):** Nach dem RAM-Zeroize (`index.remove(doc)`) prüft `HnswErasure::purge`, ob ein aktiver `mmap_index`-Pfad (`index.inner.cold.mmap_index.read().as_ref().and_then(|m| m.path())`) existiert oder Mmap-Knoten im Scope betroffen waren. Falls noch lebende Knoten existieren: `save_internal(&path)` (filtert `deleted_nodes` und `erased_docs` heraus) + `MmapIndex::open(&path)` + `load_mmap_from_instance(new_mmap)` + `bytes_freed` aus Vorher-/Nachher-Dateigröße melden. Falls 0 lebende Knoten übrig bleiben (`EraseTarget::Collection` / letztes Dokument): `mmap_index` freigeben und die `.hnsw`-Datei atomar löschen (`remove_file` + `sync_dir`).
  3. **`HnswScanner`- & `INV-VEC-ZEROIZE-1`-Tests:** `hnsw_scanner_purge_test` auf `HnswErasure` + `HnswScanner` umschreiben: Tombstone-only meldet `remaining() > 0`, nach `HnswErasure::on_gate` + `purge` meldet `HnswScanner` `remaining() == 0`, Rohdatei enthält weder `doc_id`- noch Vektor-Byte-Needles, und `erased_docs` ist nach Abschluss leer (`len() == 0`).
- **Gate:** `./scripts/verify.sh -p contextra-vector` + `cargo test -p contextra-engine --test tx_recovery_and_erasure --locked`.

### `WP-03` — Rückbau `diskann/` & `quantize_rabitq.rs`, Default-Features & `capabilities.toml`-Sync (`F1.7`)
- **Workspace-WP:** `F1.7` · **Abhängigkeiten:** `WP-01` · **Unblocks:** `WP-04`
- **Datei-Scope:**
  - Delete: `crates/contextra-vector/src/diskann/` (alle 12 Dateien, 4 270 LOC), `crates/contextra-vector/src/compat/diskann_vector_index.rs` (103 LOC), `crates/contextra-vector/src/quantize_rabitq.rs` (525 LOC), DiskANN-/RaBitQ-Tests (`tests/diskann_*.rs`, `tests/recall_audit.rs`, `tests/quantize_persistence_audit.rs`, `tests/rabitq_*.rs`) und DiskANN-Benches (`benches/filtered_search_selectivity_bench.rs`, `benches/flush_threshold_amplification.rs`).
  - Modify: `crates/contextra-vector/Cargo.toml` (`default = ["std", "mmap", "simd", "ports-compat"]`; `simd = []` ergänzen; `experimental`, `diskann`, `quantize-rabitq`, `experimental-diskann`, `experimental-rabitq`, `[[test]]`/`[[bench]]`-Einträge für DiskANN entfernen; `mmap_toctou_test` ohne `experimental-diskann`), `crates/contextra-vector/src/lib.rs` (`:48-49`, `:60-61`, `:79-80`, `:88-89` entfernen), `crates/contextra-vector/src/compat/mod.rs` (`:9-10` entfernen), `crates/contextra-vector/tests/campaign_j24_test.rs` & `tests/mmap_toctou_test.rs` (DiskANN-/RaBitQ-Testblöcke entfernen, HNSW-Tests behalten).
  - Workspace-Sync (außerhalb dieses Doku-Scopes, im selben `F1.7`-PR): `capabilities.toml:252-257` auf `may_depend_on = ['contextra-mvcc', 'contextra-ports', 'contextra-simd', 'contextra-sys', 'contextra-types']` (ohne `contextra-crypto`, `contextra-sync`) und ohne `'diskann-index'` ziehen.
- **Erwarteter Effekt:** Löst Build-Bruch `B-01` (`E0308` in `diskann/vector_index_impl.rs:184`) und reduziert ~4 900 LOC toten Code sowie überflüssige Clippy-Altlasten dauerhaft.
- **Gate:** `./scripts/verify.sh -p contextra-vector` + `cargo test -p contextra-vector --all-features --locked` + `cargo test -p contextra-vector --no-default-features --features std --locked`.

### `WP-04` — Entfernung von `bincode` aus `contextra-vector` (`F1.3`, `R-7`)
- **Workspace-WP:** `F1.3` · **Abhängigkeiten:** `WP-02`, `WP-03` · **Unblocks:** `WP-05`
- **Datei-Scope:**
  - Modify: `crates/contextra-vector/Cargo.toml` (`:66` `bincode = { workspace = true }` aus `[dev-dependencies]` entfernen), `crates/contextra-vector/src/quantize/tests.rs` (`:45-46` auf `serde_json` oder binären LE-Codec umstellen), `crates/contextra-vector/tests/sq8_bias_calibration.rs` (`:25-26` auf `serde_json` umstellen).
- **Gate:** `rg -n "bincode" crates/contextra-vector/` liefert **0 Treffer**; `./scripts/verify.sh -p contextra-vector`.

### `WP-05` — HNSW Read-Only Search, Mmap-Fixes, `partial_rebuild`-Rewiring, SIMD-Fusion & 8-Kern-Contention (`F3.4`)
- **Workspace-WP:** `F3.4` · **Abhängigkeiten:** `WP-04` (und `contextra-simd` `WP-02` für fusioniertes `all_finite`) · **Unblocks:** `F3.1/F3.3`
- **Datei-Scope:**
  - Modify: `crates/contextra-vector/src/hnsw/{core_search.rs, arena.rs, batch.rs, core_rebuild.rs}`, `crates/contextra-vector/src/persistence/mmap.rs`, `crates/contextra-vector/src/distance.rs`, `crates/contextra-vector/tests/{mmap_malformed_data_test.rs, mmap_neighbor_validation.rs, partial_rebuild_recall_regression.rs}`, `crates/contextra-vector/benches/{distance_bench.rs, contention_bench.rs}`.
- **Konkrete Teilmaßnahmen:**
  1. **HNSW Read-Only Search (`hnsw/core_search.rs:54-171`, `hnsw/arena.rs`):**
     - Zeilen `:143-170` (`try_relink_pruned_neighbors`-Aufruf in `search_layer_with_context`) ersatzlos aus dem Suchpfad entfernen; Nachbarschafts-Bereinigung erfolgt ausschließlich in `rebuild_sync`/`compact()`/`deletion.rs`.
     - Per-Node-`Vec<u32>`-Allokation (`resolve_connections` `:110`) durch ein wiederverwendetes Thread-/Query-lokales `scratch_conns: Vec<u32>` (mit `clear()` + `fill_ram_node_connections` / `fill_connections_into`) ersetzen.
  2. **2 rote Mmap-Tests (`P-05`):**
     - `tests/mmap_malformed_data_test.rs:157-195`: `nodes_offset` auf `HnswHeader::SIZE as u64` (`85`), `connections_offset` entsprechend `85 + NodeRecord::SIZE as u64` (`110` bzw. `118` unter `docid-128`) und `vector_offset` konsistent setzen (bzw. `HnswHeader::new_v2` ohne Trailer exakt layouten), sodass `MmapIndex::open` glatt öffnet und `get_connections(&node_rec, 0)` deterministisch `Err(...)` auf `u32::MAX` liefert.
     - `tests/mmap_neighbor_validation.rs:43-51`: Nach Mutation der ersten Nachbar-ID auf `u32::MAX` den 48-Byte-V3/V4-Trailer (`HNSW_V3_COMMIT_MAGIC`, `file_len`, `blake3`) für die Testdatei `bad.hnsw` neu berechnen (oder `HnswHeader::new_v2` für den Unit-Test ohne V3-Trailer verwenden), damit `MmapIndex::open(&bad)` den Trailer passiert und `get_connections` verifiziert den korrupten Nachbarn überspringt.
     - Zusätzlich `persistence/mmap.rs`: Guard-Check in `MmapIndex::open` prüfen, sodass abgeschnittene/overflowende Offsets niemals vor `get_connections` falsch klassifiziert werden.
  3. **`partial_rebuild` Recall-Fix (`P-02`, `hnsw/core_rebuild.rs:668-771`):**
     - Zuerst roten Regressionstest für 50 % Löschung schreiben (`recall_at_10` nach `rebuild_region_sync` muss ≥ un-rebuilt `delete_search` liegen, Baseline `0.514`).
     - In `rebuild_region_sync` für jeden lebenden Nachbarn einer gelöschten `tombstoned_set`-ID nicht bloß filtern, sondern 2-Hop-Ersatzkandidaten aus den lebenden Nachbarn der gelöschten Knoten bzw. den verbleibenden Nachbarn sammeln und per `select_neighbors_heuristic_with_batch` neu verdrahten (`INV-NUC-1`, `VETO-F02` bleibt aktiv bis > 30 Tage stabil).
  4. **SIMD-Delegation (`src/distance.rs:555-559, 619-682`):**
     - `compute_distance` delegiert nach `contextra-simd` `WP-02` direkt an `contextra_simd::compute_distance` (fusioniertes `all_finite`, 1 Speicher-Pass statt 2× `validate_vector` + `compute_distance_trusted`).
     - Fehlerhafte unfehlbare Legacy-`u8`-Wrapper (`euclidean_distance_sq_u8`, `dot_product_u8`, `cosine_similarity_parts_u8`, `distance.rs:619-682`) entfernen; nur die fail-closed `try_*_u8`-Funktionen (`:597-617`) behalten.
     - Abnahme über `distance_bench` (1536 d Cosine/Euclidean/Dot): `compute_distance` (untrusted) **≤ `1,2× simd_auto`**.
  5. **8-Kern-`contention_bench` (`D-35`):**
     - `cargo bench -p contextra-vector --locked --bench contention_bench` auf einem validierten Host mit ≥ 8 dedizierten Kernen ausführen (4 Reader vs. 1/4/8 Writer).
     - Entscheidungsregel (`D-35`): Nur falls Reader-p99 um > `1,5×` ansteigt, wird ein `Arc<CoreSnapshot>`-Reader-Pfad (mit Chunked-Payload-Arena gemäß `hnsw/types.rs:131-143` zur Wahrung von `INV-VEC-ZEROIZE-1`) in einem eigenen Folge-WP entworfen; sonst bleibt das bestehende Lock-Modell unverändert.
- **Gate:** `./scripts/verify.sh -p contextra-vector -p contextra-simd --nextest`, `distance_bench` (`compute_distance ≤ 1,2× simd_auto`), `partial_rebuild_recall_bench` (`50%` Recall ≥ `0.514`), `contention_bench` auf ≥ 8 Kernen protokolliert. *(Rev. 7: das `0.514`-Kriterium ist nur noch Diagnose auf Zufallsdaten; Abnahme-Recall-Gates siehe `WP-06`/`D-43`.)*

---

### `WP-06` — Strikt lesender Such-Hot-Path & repräsentative Recall-Gates (`F3.4`, `D-43`, `D-38`, Erratum `E-43`)
- **Workspace-WP:** `F3.4` · **Depends on:** `WP-05` Schritt 1 (Relink raus aus der Suche) · **Unblocks:** `engine` `WP-15`.
- **Ursachen (verifiziert, `HEAD ffd75a6b0`):**
  1. **Write-Lock im Lesepfad:** Layer-0-Suche schreibt in `cold.traversal_tracker.write()` (`src/hnsw/core_search.rs:173-176`) und alloziert dafür je Query `visited_node_ids: Vec<u64>` (`:84,121`); Default aktiv (`src/partial_rebuild.rs:54`, `traversal_window: 1000`) ⇒ parallele Leser serialisieren.
  2. **Allokation je Query:** `visited` = neu allozierter `HashSet` (`core_search.rs:79`), Kandidaten-/Ergebnis-Heaps je Layer neu.
  3. **SQ8 ohne exaktes Rescoring** (Recall-Verlust bei `quantize = true`).
  4. **Gefilterte Suche invertiert:** 1 % Selektivität **809 µs** > 50 % **450 µs** (`FilteredSearch_Selectivity`).
  5. **Messartefakt:** Recall-Benches nur auf gleichverteilten 128-d-Zufallsvektoren mit unnormiertem `DotProduct` (`benches/hnsw_delete_search_bench.rs:29-36,105`): Basis-Recall **0,604** bei 0 % Löschung — das Gate `50 % ≥ 0,514` aus `WP-05` misst keine Embedding-Qualität.
- **Konkrete Maßnahmen:**
  1. **Telemetrie gesampelt & nicht-blockierend:** `query_counter.fetch_add(1, Relaxed) & 31 == 0` ⇒ `traversal_tracker.try_write()`; bei Konkurrenz verwerfen. Gesammelte IDs in einen thread-lokalen, wiederverwendeten Puffer.
  2. **`SearchScratch` (thread-lokal, `thread_local!` + `RefCell`):** `VisitedSet` als generationsgestempeltes `Vec<u32>` (`epoch: u32`; Reset = `epoch += 1`, bei Überlauf einmal `fill(0)`), `candidates`/`results`-Heaps und `scratch_conns` (`WP-05`) werden mit `clear()` wiederverwendet. 0 Allokationen im Steady State.
  3. **SQ8-Rescoring:** bei `quantize = true` exakte f32-Distanz für Top-`max(2·k, ef)` vor der Rückgabe.
  4. **Flat-Fallback bei kleinen Filtermengen:** `|allowed| ≤ max(4_096, 2·ef·m)` ⇒ exakter SIMD-Scan über die erlaubten Slots (Bitmap-Iteration, `select_nth_unstable` für Top-k), sonst ACORN. Schwellwert als `HnswConfig::flat_filter_threshold` überschreibbar.
  5. **`ef` effektiv `max(ef_search, 2·k)`.**
  6. **Repräsentative Datensätze (`benches/common/datasets.rs`):** deterministische Gauß-Mischung (64 Cluster, σ = 0,1, `Rng`-Seed 42, L2-normiert, `Cosine`) für `10k×128` und `100k×384`; Ground Truth per Brute-Force einmalig gecacht unter `target/bench-data/`. Zufallsdaten bleiben als Diagnose (`*_uniform`), nie als Gate.
  7. **Neuer Bench `hnsw_search_concurrent`:** 1/2/4/8 Threads, gleiche Query-Menge, Durchsatz-Skalierung.
- **Gate (R1, ersetzt `0,514`):** geclustert `10k×128`, `ef=64`: Recall@10 ≥ **0,95**; nach 50 % Löschung + `partial_rebuild` ≥ **0,93** und ≥ Recall ohne Rebuild; `search_k10` (`100k×384`) p50 ≤ **150 µs**; `hnsw_search_concurrent` 8 Threads ≥ **5,5×** 1 Thread; `FilteredSearch` 1 % ≤ **150 µs** und monoton fallend mit kleinerer Selektivität; `dhat`: 0 Allokationen je Suche im Steady State; `./scripts/verify.sh -p contextra-vector --nextest`.

## 6. Definition of Done (DoD)

1. `cargo fmt --all --check` und `cargo clippy -p contextra-vector --all-targets -- -D warnings` (inkl. `--all-features` und `--no-default-features --features std`) sind grün.
2. `./scripts/verify.sh -p contextra-vector -p contextra-simd` läuft mit Exit-Code `0` (0 rote Tests, Mmap-Tests + `docid_128_hnsw` + `HnswErasure`/`HnswScanner`-Tests grün, `bincode` = 0 Treffer).
3. `diskann/` (4 270 LOC), `quantize_rabitq.rs` (525 LOC) und `compat/purge.rs` (240 LOC) sind vollständig entfernt; `default = ["std", "mmap", "simd", "ports-compat"]`; `capabilities.toml` entspricht `docs/SPEC.md` §3.1.
4. `compute_distance` (untrusted, 1536 d) ≤ `1,2× simd_auto`; keine Recall-Regression vs. `benchmarks/contextra-bench/baseline_recall.json` (`AGENTS.md` Regel 6); `partial_rebuild` bei 50 % Löschung ≥ `delete_search`-Baseline; 8-Kern-`contention_bench` gemessen und unter `evidence/` protokolliert.
5. `API.md`, `SPEC.md`, `PLAN.md`, `TASKS.md` und `AGENTS.md` sind 1:1 synchronisiert.
