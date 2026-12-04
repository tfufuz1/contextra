# API.md — `contextra-vector` (externe Crate-Grenze)

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> Stand: 2026-12-01 · Normative Basis: `docs/SPEC.md` (MSA v3.2, §3.2 `D-33`, §5 `D-34` Rev. 6, §7.3, §9 `F0.5`/`F1.2`, HEAD `7e17f1b58`).
> Fakten zur externen Schnittstelle leben hier; interne Architektur in `SPEC.md`; Arbeitspakete in `PLAN.md`; Live-Status in `TASKS.md`.

## 1. Verantwortung & Non-Goals
- **Verantwortung:** Ring 0 / Klasse A. HNSW-Vektorindex mit SQ8-Quantisierung, echtem `mmap` (`contextra-sys`), ACORN-Pre-Filtering (`roaring`) und pluggable Distanzkernen (`contextra-simd`); Implementierung von `contextra_ports::VectorIndex` (hinter `ports-compat`).
- **Löschmodell (`D-34` Rev. 6, §5):** `delete` nutzt `deleted_nodes` + Nullen des Vektor-Slots (`INV-VEC-ZEROIZE-1`) + `compact()`. `HnswErasure` (`compat/erasure.rs`) und `HnswScanner` (`compat/scanner.rs`) bleiben für die Löschkette erhalten und werden in `F1.2` gehärtet (Leak-Fix + on-disk Compact-Save/Unlink); `HnswPurger` (`compat/purge.rs`) entfällt.
- **Non-Goals:** Produktives Out-of-Core-DiskANN (`experimental-diskann` bleibt experimentell), `RaBitQ` (`quantize_rabitq` wird per `D-33` entfernt), eigenes WAL/Manifest, `unsafe` (`#![forbid(unsafe_code)]`).

## 2. Exporte (Public Surface)
Konsumenten: `contextra-engine` (prod), `contextra-bench` (benches).

- **Kern (`hnsw`, `persistence`, `quantize`, `acorn`, `distance`, `error`):**
  - `HnswIndex`, `HnswConfig` (impl `VectorIndex` unter `ports-compat`, `Send + Sync`; `D-35`: RCU-Umbau nur nach ≥ 8-Kern-Contention-Nachweis).
  - `N9-VECTOR-1`: `HnswConfig::validate()` lehnt `m > 127` mit `InvalidInput` ab (Nachbarzähler der Arena sind `u8`), der Builder klemmt `m` auf `4..=127`; `apply_insert` liefert `Result<()>` und hängt bei Fehlern keinen Knoten an.
  - `MmapIndex`, `HnswHeader` (versioniertes Snapshot-Format; durable Schreiben via `tmp → fsync → rename → sync_dir`).
  - `MmapIndex::open_with(path, OpenMode)`: `Fast` prüft Header, Trailer-Magic, gespeicherte Länge und Abschnittsgrenzen in O(1); `Full` zusätzlich BLAKE3 über die Datei. `open(path)` = `Full`; `verify_integrity()` holt die volle Prüfung nach. `load_mmap` nutzt weiterhin `Full`, bis Erratum E-V2 (Engine wählt `Fast`, `Full` nach unsauberem Ende und in `doctor`) beschlossen ist. Layoutfehler: `FormatError::{HeaderSize, OffsetOrder, SectionBounds, DocIdWidth}`.
  - `ScalarQuantizer` (SQ8), `acorn` (Prädikat-gefilterte Suche via `RoaringBitmap`).
  - `VectorError`, `FormatError`, `CorruptKind`, `Section`, `VecError`, `VectorResult`.
  - `ComputePool`, `contract::{Index, Maintain, DistanceFn, ExternalId, ScoredPoint, …}`.
- **Experimentell / Rückbau-Kandidaten:**
  - `diskann::{DiskAnnIndex, DiskAnnConfig, DiskAnnFallbackPolicy}` (`experimental-diskann` — bleibt experimentell, `mmap`-Feature muss gekoppelt sein).
  - `quantize_rabitq::RaBitQQuantizer` (`experimental-rabitq` — **SOLL (`D-33`, `R2.5`):** entfernen, 0 Produktionsaufrufer).
  - `compat::erasure::HnswErasure`, `compat::scanner::HnswScanner` (**SOLL (`F1.2`, `D-34` Rev. 6):** bleiben erhalten, Leak-Fix + on-disk Persist/Unlink); `compat::purge::HnswPurger` (**SOLL (`F1.2`):** entfernen).
  - `compat::candidate_stream::VectorCandidateStream` (`ports-compat`).

## 3. Feature-Flags (`Cargo.toml`)
- `default = ["std", "ports-compat"]`
- `ports-compat = ["dep:contextra-ports", "dep:contextra-types"]`
- `mmap = ["dep:memmap2", "dep:contextra-sys"]`
- `experimental-diskann = ["dep:memmap2"]` (**SOLL (`F0.5`, §7.2):** muss `"mmap"` aktivieren, sonst Heap-Load als `Vec<u8>`!)
- `docid-128 = []` (**SOLL:** `["contextra-types?/docid-128"]`)
- `partial-index-rebuild = []` (VETO-F02: nicht als Default aktivieren bis Recall-Regression > 30 Tage grün)
- `experimental-rabitq`, `quantize-rabitq` (**SOLL (`D-33`):** entfernen)

## 4. Importe (Externe Abhängigkeiten & Annahmen)
- `contextra-simd`: Distanzkerne (`validate_vector`, `compute_distance_trusted`, `compute_distance_f32_bytes_trusted`).
- `contextra-ports`, `contextra-types` (`ports-compat`): `VectorIndex`, `StorageEngine`, `DocId`, `TxId`, `ContextraError`.
- `contextra-sys` (`mmap`): `mmap_readonly`, `SealedMap`, `write_atomic`/`sync_dir`.
- `contextra-mvcc` (**SOLL** gemäß `docs/SPEC.md` §3.1 für Snapshot-Isolation).
- Dritt-Crates: `parking_lot`, `roaring`, `ahash`, `rand`, `zeroize`, `subtle`, `blake3`, `serde`, `thiserror`, `tracing`, `memmap2` (`mmap`). (`dev-dependencies`: `bincode` per `R-7` bereinigen.)

## 5. Stabilitäts- & Breaking-Change-Regeln
- **Breaking für `contextra-engine`:** `HnswIndex`/`HnswConfig`, `impl VectorIndex`, `HnswHeader`-Format (Änderung erfordert Migration + Fixture + Recall-Test).
- **Recall-Gate:** Änderungen an Graph-Konstruktion oder Quantisierung erfordern Recall-Vergleich gegen `benchmarks/contextra-bench/baseline_recall.json` (Regression = Blocker, `AGENTS.md` Regel 6).
