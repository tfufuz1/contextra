# API.md — `contextra-vector` (externe Crate-Grenze)

> **Rang 6 (`D-106`, `D-119`):** Diese Datei ist beschreibend und wird bei Bedarf neu erzeugt. Bei Widerspruch gelten `docs/SPEC.md`, das Register, `capabilities.toml` und die `PLAN.md` dieses Crates. Hinweise auf frühere Steuerdateien (`TASKS.md`, `AGENTS.md`) unten sind veraltet.

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> Stand: 2026-12-01 · Normative Basis: `docs/SPEC.md` (MSA v3.2, §3.2 `D-33`, §5 `D-34` Rev. 6, §7.3, §9 `F0.5`/`F1.2`, HEAD `7e17f1b58`).
> Fakten zur externen Schnittstelle leben hier; interne Architektur in `SPEC.md`; Arbeitspakete in `PLAN.md`; Live-Status in `TASKS.md`.

## 1. Verantwortung & Non-Goals
- **Verantwortung:** Ring 0 / Klasse A. HNSW-Vektorindex mit SQ8-Quantisierung, `pread` mit Block-Cache (optional `mmap` über `contextra-sys`), ACORN-Pre-Filtering (`roaring`) und Distanzkernen aus `contextra-simd`; Implementierung von `contextra_ports::VectorIndex` (hinter `ports-compat`).
- **Löschmodell (`D-34` Rev. 6, §5):** `delete` nutzt `deleted_nodes` + Nullen des Vektor-Slots (`INV-VEC-ZEROIZE-1`) + `compact()`. `HnswErasure` (`compat/erasure.rs`) und `HnswScanner` (`compat/scanner.rs`) bleiben für die Löschkette erhalten und werden in `F1.2` gehärtet (Leak-Fix + on-disk Compact-Save/Unlink); `HnswPurger` (`compat/purge.rs`) entfällt.
- **Non-Goals:** Out-of-Core-DiskANN und RaBitQ (entfernt), eigenes WAL/Manifest, `unsafe` (`#![forbid(unsafe_code)]`).

## 2. Exporte (Public Surface)
Konsumenten: `contextra-engine` (prod), `contextra-bench` (benches).

- **Kern (`hnsw`, `persistence`, `quantize`, `acorn`, `distance`, `error`):**
  - `FlatScratch` mit `FlatIndex::search_into` (0 Allokationen im eingeschwungenen Zustand). `VectorConfig` (`metric`, `flat_threshold`, `tail_limit`, `build_seed`), `InsertOutcome` (`Inserted`/`TailFull`), `VectorStats` (`len`, `covered`, `tail_len`).
  - `BuildJob` (`run(&AtomicBool)`, rein, deterministisch je `build_seed`), `BuiltGraph`, `PublishOutcome` (`Published`/`Stale`).
  - `VectorWriter` (einziger Schreiber: `insert`, `retire`, `plan_build`, `build_job`, `publish_build`, `publish`), `VectorReader` (klonbar, `Send + Sync`, sucht auf dem veröffentlichten Snapshot), `VectorIndex` (Fassade für Tests und Beispiele), `FlatIndex`, `SearchRequest`, `publish::PublishCell`.
  - `HnswIndex`, `HnswConfig` (impl `VectorIndex` unter `ports-compat`, `Send + Sync`; `D-35`: RCU-Umbau nur nach ≥ 8-Kern-Contention-Nachweis).
  - `N9-VECTOR-1`: `HnswConfig::validate()` lehnt `m > 127` mit `InvalidInput` ab (Nachbarzähler der Arena sind `u8`), der Builder klemmt `m` auf `4..=127`; `apply_insert` liefert `Result<()>` und hängt bei Fehlern keinen Knoten an.
  - `MmapIndex`, `HnswHeader` (versioniertes Snapshot-Format; durable Schreiben via `tmp → fsync → rename → sync_dir`).
  - `MmapIndex::open_paged(path, OpenMode, cache_budget_bytes)`, `MmapIndex::cache_stats()`, `persistence::{BlockCacheStats, BLOCK_SIZE, DEFAULT_BLOCK_CACHE_BYTES, ENTRY_OVERHEAD}`, `HnswConfig::block_cache_bytes`.
  - `DEFAULT_FLAT_BUDGET_BYTES`, `FLAT_THRESHOLD_BY_BUDGET` (Standard von `VectorConfig::flat_threshold`; Grenze = Budget / (Dimension × 4)).
  - `MmapIndex::open_with(path, OpenMode)`: `Fast` prüft Header, Trailer-Magic, gespeicherte Länge und Abschnittsgrenzen in O(1); `Full` zusätzlich BLAKE3 über die Datei. `open(path)` = `Full`; `verify_integrity()` holt die volle Prüfung nach. `load_mmap` nutzt weiterhin `Full`, bis Erratum E-V2 (Engine wählt `Fast`, `Full` nach unsauberem Ende und in `doctor`) beschlossen ist. Layoutfehler: `FormatError::{HeaderSize, OffsetOrder, SectionBounds, DocIdWidth}`.
  - `ScalarQuantizer` (SQ8), `acorn` (Prädikat-gefilterte Suche via `RoaringBitmap`).
  - `VectorError`, `FormatError`, `CorruptKind`, `Section`, `VectorResult`.
- **Entfernt (Breaking):** Modul `contract` samt Root-Re-Exports, `hnsw::{Index, Maintain, HnswCompactStats}`, `distance::{DistanceKernel, ScalarKernel, ScalarDistance, InjectedDistanceKernel}`, die unfehlbaren Wrapper `{euclidean_distance_sq_u8, dot_product_u8, dot_product_f32_u8, cosine_similarity_parts_u8, normalize_inplace, *_scalar}`, `GenericHnswIndex` (jetzt `struct HnswIndex`), `VecError`, `persistence::write_atomic`, Arena-Freiliste (`free_node`, `zeroize_and_free_node`, Felder `free_list`/`alive`/`total_allocated`).
- **Löschkette / Streaming (`ports-compat`):** `compat::erasure::HnswErasure`, `compat::scanner::HnswScanner`, `compat::candidate_stream::VectorCandidateStream`.

## 3. Feature-Flags (`Cargo.toml`)
- `default = []`
- `mmap = []` (Opt-in: Abbildung über `contextra-sys::mmap_readonly`; ohne Feature `pread` mit S3-FIFO-Block-Cache)

## 4. Importe (Externe Abhängigkeiten & Annahmen)
- `contextra-simd`: Distanzkerne (`validate_vector`, `compute_distance_trusted`, `compute_distance_f32_bytes_trusted`).
- `contextra-ports` (`Clock`, `Rng`, `MetricsSink`), `contextra-types` (`ChunkSlot`), `contextra-sys` (Dateiabbildung, atomares Schreiben), `contextra-simd`.
- `contextra-sys` (`mmap`): `mmap_readonly`, `SealedMap`, `write_atomic`/`sync_dir`.
- Dritt-Crates: `parking_lot`, `roaring`, `ahash`, `zeroize`, `blake3`, `serde`, `thiserror`, `tracing`. `rand` nur in `[dev-dependencies]`.

## 5. Stabilitäts- & Breaking-Change-Regeln
- **Breaking für `contextra-engine`:** `HnswIndex`/`HnswConfig`, `impl VectorIndex`, `HnswHeader`-Format (Änderung erfordert Migration + Fixture + Recall-Test).
- **Recall-Gate:** Änderungen an Graph-Konstruktion oder Quantisierung erfordern Recall-Vergleich gegen `benchmarks/contextra-bench/baseline_recall.json` (Regression = Blocker, `AGENTS.md` Regel 6).
