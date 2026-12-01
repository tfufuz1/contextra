# PLAN.md — `contextra-vector` (Disjunkte Implementierungs- & Optimierungsspezifikation)

> Stand: 2026-12-01 · Normative Basis: `docs/SPEC.md` (MSA v3.0, §3.2 `D-33`, §5 `D-34`, §7.2, §9 `R0.1`/`R1.4`/`R2.5`).

## 1. Schwachstellen- & Optimierungsmatrix
| ID | Komponente | IST-Schwachstelle | Maßnahme | Prio | MSA-Ref | WP |
|---|---|---|---|---|---|---|
| **V-01** | `diskann/vector_index_impl.rs:184` | Compile-Fehler `E0308` (`u64_to_usize` auf `usize`) | Direkt `usize` verwenden | **P0** | §7.2, `R0.1` | `WP-01` |
| **V-02** | `Cargo.toml:48,128` + Mmap-Tests | `experimental-diskann` ohne `"mmap"` lädt in Heap; 2 rote Mmap-Tests (`mmap_malformed_data_test`, `mmap_neighbor_validation`) | `"mmap"` koppeln; beide Mmap-Tests fixen | **P0** | §7.2, `R0.1` | `WP-01` |
| **V-03** | `compat/erasure` / `HnswErasure::on_gate` | Memory-Leak & unverdrahteter Behörden-Apparat (`D-34`) | `HnswErasure`, `HnswPurger`, `HnswScanner` entfernen; `delete` = `deleted_nodes` + Slot-Nullung + `compact()` | P1 | §5 `D-34`, `R1.4` | `WP-02` |
| **V-04** | `hnsw/core_search.rs:54-171` | `try_relink_pruned_neighbors` mutiert Arena im Read-Pfad; Per-Node-`Vec<u32>` | Arena-Mutation entfernen; Scratch-Buffer wiederverwenden | P1 | §7.2, `R2.5` | `WP-03` |
| **V-05** | `quantize_rabitq.rs` (525 LOC) | Toter Code mit $O(D^3)$ Gram-Schmidt (`D-33`) | Modul & Feature entfernen | P2 | §3.2 `D-33`, `R2.5` | `WP-03` |
| **V-06** | `HnswIndex` Lock-Contention | Ungeklärt auf ≥ 8 Kernen (`D-35`) | 8-Kern-Contention-Bench; RCU-Umbau nur bei p99-Regression | P2 | `D-35`, `R2.5` | `WP-04` |

## 2. Abhängigkeitsgraph (DAG) & Arbeitspakete
`WP-01 (R0.1 Build + Mmap)` → `WP-02 (R1.4 Erasure-Rückbau)` → `WP-03 (R2.5 HNSW-Read-Path + RaBitQ weg)` → `WP-04 (R2.5 8-Kern-Messung)`

### `WP-01` — Build-/Mmap-Blocker entblocken (`R0.1`, §7.2)
1. **Scope:** Modify `Cargo.toml` (`experimental-diskann = ["mmap", "dep:memmap2"]`, `mmap_toctou_test`), `src/diskann/vector_index_impl.rs:184`, `src/persistence/` / Mmap-Tests (`mmap_malformed_data_test`, `mmap_neighbor_validation`).
2. **Gate:** `cargo test -p contextra-vector --all-features --locked`, `cargo clippy -p contextra-vector --all-targets -- -D warnings`.

### `WP-02` — Erasure-Rückbau (`R1.4`, `D-34`)
1. **Scope:** Modify `src/lib.rs`, `src/compat/`, `src/hnsw/` (`HnswErasure`, `HnswPurger`, `HnswScanner` entfernen).
2. **Gate:** `cargo test -p contextra-vector --locked` + `INV-VEC-ZEROIZE-1`-Tests.

### `WP-03` — HNSW-Read-Path & `RaBitQ`-Rückbau (`R2.5`, `D-33`)
1. **Scope:** Modify `src/hnsw/core_search.rs`, `src/lib.rs`, `Cargo.toml`; Delete `src/quantize_rabitq.rs`.
2. **Gate:** `cargo test -p contextra-vector --locked` + `hnsw_bench` + Recall-Vergleich gegen `baseline_recall.json`.

### `WP-04` — 8-Kern-Contention-Messung (`R2.5`, `D-35`)
1. **Scope:** Benchmarks / Evidenz (`benches/hnsw_bench.rs`), kein spekulativer RCU-Umbau ohne Messbeleg.
2. **Gate:** Reproduzierbare Messung auf ≥ 8 Kernen (§8.3).
