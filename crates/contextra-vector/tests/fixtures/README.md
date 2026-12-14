# HNSW Persistenz-Fixtures (WP-V5)

Alle binären Fixtures in diesem Verzeichnis wurden nicht handgeschrieben, sondern direkt von `HnswIndex::save` erzeugt.

## Erzeugung

- **`hnsw_v3_64.hnsw`** (Format v3, 64-Bit `DocId`, `NodeRecord::SIZE = 25`):
  Erzeugt aus Commit `e97fa5eb9910733875c41f767d183a685965d07c` (Worktree) mit:
  `cargo test -p contextra-vector --test gen_v3_fixtures --locked`
  (2 Vektoren, `dimension = 4`, `m = 16`, `DistanceMetric::Euclidean`).

- **`hnsw_v3_128.hnsw`** (Format v3, 128-Bit `DocId`, `NodeRecord::SIZE = 33`):
  Erzeugt aus Commit `e97fa5eb9910733875c41f767d183a685965d07c` (Worktree, mit 1-Zeilen-Buildfix `DocId::from(*id)` in `src/hnsw/deletion.rs:307`) mit:
  `cargo test -p contextra-vector --features docid-128 --test gen_v3_fixtures --locked`
  (2 Vektoren, `dimension = 4`, `m = 16`, `DistanceMetric::Euclidean`).

## Recall-Fixture 5 000 × 384 (`VEC-WP-50`, Entscheidung `E-4`)

- **Erzeugung:** Deterministische, L2-normierte 5 000 × 384 Cluster-Manifold-Fixture (40 Cluster-Zentren, Rauschanteil `0.18`, SplitMix64-Seed `0x5000_3840`) direkt in `tests/recall_gate.rs` (ohne binäre Bloat-Dateien im Git und ohne externes Modell-Download im Offline-CI).
- **Gates:** Flat Recall@10 ≥ 0,95, HNSW Recall@10 ≥ 0,95, HNSW nach 20 % `retire` Recall@10 ≥ 0,95.
