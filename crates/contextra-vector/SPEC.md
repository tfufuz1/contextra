# SPEC.md — `contextra-vector` (interne Architektur & Entscheidungen)

> Stand: 2026-12-01 · Normative Basis: `docs/SPEC.md` (MSA v3.2, §3.2 `D-33`, §5 `D-34` Rev. 6, §7.3, §9 `R0.1`/`R0.3a`, HEAD `7e17f1b58`).
> Externe Grenze: `API.md` · Arbeitspakete: `PLAN.md` · Live-Status: `STATUS.md` · Regeln: `AGENTS.md`.

## 1. Architekturentscheidungen (`DEC-xx`)
- **DEC-01 `diskann` Compile-Fix & `mmap`-Feature-Kopplung (`R0.1`, §7.2).** *Problem:* `src/diskann/vector_index_impl.rs:184` ruft `u64_to_usize(self.inner.tombstones.read().len())` auf (`usize` statt `u64` → `E0308`); `experimental-diskann` in `Cargo.toml:48` und `mmap_toctou_test` (`Cargo.toml:128`) aktivieren `"mmap"` nicht, sodass DiskANN die Datei als `Vec<u8>` in den Heap lädt. → *Entscheidung:* `:184` direkt als `usize` verwenden; `experimental-diskann` aktiviert `"mmap"`; `diskann` bleibt `experimental` (solange $O(N \cdot P)$-Inserts und No-op-Txs bestehen).
- **DEC-02 Mmap-Tests (`R0.1`, §7.2).** Die 2 roten Mmap-Tests (`mmap_malformed_data_test`, `mmap_neighbor_validation`) in `R0.1` beheben.
- **DEC-03 Lock- & Allokationsarmer HNSW-Read-Path (`R2.5`, §7.2).** *Problem:* `search_layer_with_context` (`hnsw/core_search.rs:54-171`) mutiert im Read-Pfad die Arena (`try_relink_pruned_neighbors`) und allokiert Per-Node-`Vec<u32>`. → *Entscheidung:* Arena-Mutation aus dem Read-Pfad entfernen; wiederverwendbare Scratch-Buffer statt Per-Node-`Vec<u32>`.
- **DEC-04 Bedingte RCU-Entscheidung (`D-35`, Update zu `D-15`).** `wp14b` belegte auf 2 vCPU kein Reader-Contention-Problem (p99-Ratio `1,00 / 0,93 / 0,97`). Ein RCU-/Epoch-Umbau von `HnswIndex` erfolgt **nur**, falls eine Re-Messung auf ≥ 8 dedizierten Kernen einen echten Reader-p99-Anstieg nachweist.
- **DEC-05 Rückbau `quantize_rabitq` (`D-33`, `R2.5`).** `quantize_rabitq.rs` (525 LOC, 0 Produktionsaufrufer, $O(D^3)$ Gram-Schmidt) wird samt Feature `experimental-rabitq`/`quantize-rabitq` entfernt.
- **DEC-06 Schlanker Löschkern & Härtung (`D-34` Rev. 6, `R0.3a`).** `HnswPurger` (`compat/purge.rs`) wird entfernt. `HnswErasure` (`compat/erasure.rs`) und `HnswScanner` (`compat/scanner.rs`) bleiben erhalten und werden gehärtet: `erased_docs`-Memory-Leak in `on_gate` beheben sowie on-disk HNSW-Compact-Save/Unlink ergänzen; reguläre Löschung läuft über `deleted_nodes` + Nullen des Vektor-Slots (`INV-VEC-ZEROIZE-1`) + `compact()`.

## 2. Modul- & Abhängigkeitsgraph
- **Schichten:**
  - L0: `casting`, `error`, `types`, `contract`, `fixed_hasher`
  - L1: `distance` (`→ contextra-simd`), `quantize` (SQ8), `persistence` (`HnswHeader`, `MmapIndex` → `contextra-sys`)
  - L2: `hnsw/**`, `acorn`, `partial_rebuild`, `compute_pool`
  - L3 (Adapter): `compat/**` (`ports-compat`), `diskann/**` (`experimental-diskann`)
- **Verbotene Abhängigkeiten:** Keine Aufwärtskanten; `#![forbid(unsafe_code)]` (all `mmap` via `contextra-sys`, all SIMD via `contextra-simd`).

## 3. Concurrency-, Lock- & Durability-Modell
- **HNSW:** `hot.nodes` (`parking_lot::RwLock`), `cold.mmap_index` (`RwLock`), `cold.quantizer` (`RwLock`). Keine Locks über `.await`; keine Arena-Mutation unter Read-Guard (`DEC-03`).
- **Durability:** HNSW-Snapshots werden atomar über `persistence::durable` (`tmp → fsync → rename → sync_dir`) geschrieben und per `MmapIndex` gelesen.
- **Zero-Panic:** `#![deny(clippy::indexing_slicing, clippy::unwrap_used, clippy::expect_used, clippy::panic, clippy::cast_possible_truncation, clippy::cast_sign_loss)]` in `src/lib.rs`.
