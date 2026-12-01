# TASKS.md — contextra-vector (Autarkes Arbeitspaket-Backlog & Agenten-Kontext)

> **Stand:** 2026-12-01 · **Basis-HEAD:** `7c4f50b80` · **Ring 0 / Klasse A / `#![forbid(unsafe_code)]`**
> **Erlaubte interne Deps (SOLL `docs/SPEC.md` §3.1):** `contextra-mvcc`, `contextra-ports`, `contextra-simd`, `contextra-sys`, `contextra-types`
> **Normative Basis:** `docs/SPEC.md` (MSA v3.2 – Final, inkl. Erratum `E-34`: §3.1, §3.2 `D-33`/`D-34`, §4 `R-1`..`R-9`, §5, §7.3, §8.3, §9 `R0.1`/`R0.3a`/`R0.3b`/`R1.1`/`R2.3b`), `docs/ENTSCHEIDUNGEN.md` (Rev. 6), [`PLAN.md`](PLAN.md)
>
> **Leseweg im Crate:** `AGENTS.md` → `TASKS.md` → `API.md` → `SPEC.md` → `PLAN.md` → gezielt `src/`-Dateien.
>
> **Pflegeregeln (Anti-Bloat):**
> 1. Immer exakt **ein** Arbeitspaket bearbeiten und dessen Datei-Scope strikt einhalten.
> 2. Nach Grün-Lauf des Paket-Gates das abgeschlossene Paket aus §2 entfernen, §1 aktualisieren und den Abschluss in Root-`PROGRESS.log` protokollieren; Status/Schwachstellen synchron mit `PLAN.md` halten.
> 3. Neue Blocker oder entdeckte Bugs vor Code-Änderungen hier erfassen.
> 4. Implementierungs- und Evidenzdetails verbleiben in `PLAN.md`, interne Architektur/Locks in `SPEC.md` — hier keine redundanten Kopien aufbauen.

---

## §1 Autarker Crate-Kontext & Verifizierter Ist-Stand (HEAD 7c4f50b80)

- **Zweck & Kapselung (`INV-VEC-AUTARK-1`):**
  - Ring-0-Vektorindex (HNSW + SQ8-Quantisierung + `mmap` via `contextra-sys` + ACORN-Pre-Filtering + Distanzkerne via `contextra-simd`) unter `#![forbid(unsafe_code)]` und Zero-Panic (`R-1`: `unwrap_used`/`expect_used`/`panic`/`indexing_slicing` = `deny`).
  - `src/compat/` ist die **einzige** Brücke nach außen (`contextra-ports`, `contextra-types`, künftig `contextra-mvcc`). Außerhalb von `compat/` sind keine `contextra_ports::*`- oder `contextra_types::*`-Imports erlaubt.
  - Kern-Invarianten: `INV-HNSW-SLOT-1` (Slot-Wiederverwendung erst nach Rebuild/`compact()`), `INV-VEC-ZEROIZE-1` (sofortiges Nullen gelöschter Payloads/Nachbarlisten), `VETO-F02` (`partial-index-rebuild` bleibt opt-in bis > 30 Tage stabil grün).
- **Verifizierter Ist-Stand (`HEAD 7c4f50b80`, `0/5` WPs umgesetzt):**
  - **Formatierung:** `cargo fmt -p contextra-vector -- --check` liefert **0 Diff-Zeilen** (Baseline hatte 2 168 Diff-Zeilen).
  - **Build/Test-Konfiguration:** `Cargo.toml` hat **66** Testdateien ohne `autotests = false` (`R-9`); `default = ["std", "ports-compat"]` (noch ohne `mmap`/`simd`); `docid_128_hnsw` trägt bereits `required-features = ["docid-128", "ports-compat"]` (`6dfa1b205`), aber `docid-128 = []` (`Cargo.toml:47`) leitet noch nicht an `contextra-types?/docid-128` weiter; `bincode` steht noch in `[dev-dependencies]` (`Cargo.toml:66`).
  - **`B-01` (Compile-Blocker `WP-03`):** `E0308` in `src/diskann/vector_index_impl.rs:184` (wird mit komplettem Rückbau von `src/diskann/`, `compat/diskann_vector_index.rs` und `src/quantize_rabitq.rs` per `D-33` behoben).
  - **`P-05` (`WP-05`, 2 rote Mmap-Tests):** `mmap_malformed_data_test::test_mmap_connection_len_overflow_returns_err` (`nodes_offset = 84` vs. `HnswHeader::SIZE = 85` → `Format(DocIdWidth)`) und `mmap_neighbor_validation::corrupt_neighbor_id_is_skipped` (V4-Blake3-Trailer nicht aktualisiert → `Corrupt(Trailer, Checksum)`).
  - **`P-02` (`WP-05`, `partial_rebuild`-Recall):** Recall@10 bricht bei 50 % Löschung auf **`0.436`** ein (ohne Rebuild `delete_search`: `0.514`), da `rebuild_region_sync` (`src/hnsw/core_rebuild.rs:668-771`) ohne 2-Hop-Rewiring prunt.
  - **`§8.3` / `D-35` (`WP-05`, Distanz & Contention):** `compute_distance` (untrusted, 1536 d Cosine) liegt bei **`1,44×–1,59× simd_auto`** (`evidence/2026-12-01-wp14-distance-validation/README.md`) über Ziel `≤ 1,2×` wegen zweier getrennter `validate_vector`-Pässe (`src/distance.rs:555-559`). `vector_trusted / simd_auto` erfüllt (`0,89×–0,97×`). `contention_bench` auf 2 vCPUs (`evidence/2026-12-01-wp14b-contention-baseline/README.md`) wegen Überbelegung unverwertbar → 8-Kern-Lauf offen.
  - **`capabilities.toml`-Drift (`:252-257`):** listet noch `contextra-crypto`, `contextra-sync` (beide **0** Nutzungen im Code) und `diskann-index`.
  - **`E-34` (`WP-02`, Löschkette):** `src/compat/purge.rs` (`HnswPurger`, 240 LOC) noch vorhanden; `HnswErasure::on_gate` (`compat/erasure.rs:85-94`) leakt `erased_docs` im RAM; `HnswErasure::purge` (`:97-189`) kompaktiert/unlinked aktive `.hnsw`-Dateien noch nicht auf Disk (`bytes_freed: 0`).

---

## §2 Offene Arbeitspakete (Schrumpfendes Backlog — 1:1 zu `PLAN.md` & Root-`TASKS.md`)

- [ ] **`WP-01` (`R0.1`) — Test-Binary-Konsolidierung (`R-9`), `docid-128`-Forwarding & Clippy-Clean**
  - **Plan-Ref:** [`PLAN.md`](PLAN.md) §5 `WP-01` (`V-01`) · Root-`TASKS.md`: `R0.1`
  - **Norm-Ref:** `docs/SPEC.md` §4 `R-9`, `B-02`, `G-02`
  - **Depends on:** `–`
  - **Unblocks:** `WP-02`, `WP-03`
  - **Scope:** `crates/contextra-vector/Cargo.toml` (`:47`, `autotests = false`, `[[test]]`), `crates/contextra-vector/tests/` (66 → ≤ 8 konsolidierte Runner-Dateien), `src/hnsw/{vector_index_impl.rs:195, core_search.rs:406,697}`, `src/distance.rs:154,216`, `src/quantize/mod.rs:492`, `tests/persistence_mutation_matrix_test.rs:5,35`
  - **Aufgabe:** `autotests = false` setzen und alle 66 Integrationstest-Dateien unter Beibehaltung sämtlicher Testfunktionen in max. 6–8 `[[test]]`-Binaries konsolidieren; `docid-128 = ["contextra-types?/docid-128"]` in `Cargo.toml:47` weiterleiten; verbliebene Clippy-Warnungen (`unreachable_patterns` auf erschöpfendem `DistanceMetric`, deprecated `write_atomic`) beheben.
  - **Gate:** `./scripts/verify.sh -p contextra-vector` (`fmt`, `clippy --all-targets -- -D warnings`, `test --locked`, `test --features docid-128 --locked`), max. 8 Test-Binaries unter `[[test]]`.

- [ ] **`WP-02` (`R0.3a`) — `HnswPurger`-Rückbau & `HnswErasure`/`HnswScanner`-Härtung**
  - **Plan-Ref:** [`PLAN.md`](PLAN.md) §5 `WP-02` (`V-02`) · Root-`TASKS.md`: `R0.3a`
  - **Norm-Ref:** `docs/SPEC.md` §5 `D-34` Rev. 6, Erratum `E-34`, §9 `R0.3a`, `INV-VEC-ZEROIZE-1`
  - **Depends on:** `WP-01` (und Workspace-`R0.2` für `ports`-Deprecations)
  - **Unblocks:** `WP-04`
  - **Scope:** Delete `src/compat/purge.rs` (240 LOC); Modify `src/compat/mod.rs:14`, `src/hnsw/mod.rs:24-26`, `src/lib.rs:83`, `src/compat/erasure.rs:80-189`, `src/hnsw/deletion.rs:403-442`, `tests/hnsw_scanner_purge_test.rs` (bzw. konsolidiertes Erasure-Test-Binary)
  - **Aufgabe:** `compat/purge.rs` (`HnswPurger`) samt Re-Exports entfernen (`HnswScanner` behalten); Memory-Leak in `erased_docs` beheben (nach Abschluss von `purge` sowie `compact()`/`rebuild_sync()` physisch getilgte `DocId`s austragen); `HnswErasure::purge` für aktive `mmap_index`-Pfade um on-disk Compact-Save + `MmapIndex::open` + `load_mmap_from_instance` + `bytes_freed` bzw. atomares `remove_file` + `sync_dir` bei 0 lebenden Knoten härten; `HnswErasure`/`HnswScanner`-Tests auf `remaining() == 0`, Zeroize und `erased_docs.is_empty()` umstellen.
  - **Gate:** `./scripts/verify.sh -p contextra-vector` + `cargo test -p contextra-engine --test tx_recovery_and_erasure --locked`.

- [ ] **`WP-03` (`R0.3b`) — `diskann/` & `quantize_rabitq.rs` entfernen (`D-33`), Default-Features & `capabilities.toml`-Sync**
  - **Plan-Ref:** [`PLAN.md`](PLAN.md) §5 `WP-03` (`V-03`) · Root-`TASKS.md`: `R0.3b`
  - **Norm-Ref:** `docs/SPEC.md` §3.1, §3.2 `D-33`, §7.3, §9 `R0.3b`
  - **Depends on:** `WP-01`
  - **Unblocks:** `WP-04`
  - **Scope:** Delete `src/diskann/` (12 Dateien, 4 270 LOC), `src/compat/diskann_vector_index.rs` (103 LOC), `src/quantize_rabitq.rs` (525 LOC), DiskANN-/RaBitQ-Tests (`tests/diskann_*.rs`, `tests/recall_audit.rs`, `tests/quantize_persistence_audit.rs`, `tests/rabitq_*.rs`) & -Benches (`benches/filtered_search_selectivity_bench.rs`, `benches/flush_threshold_amplification.rs`); Modify `Cargo.toml:34,39-42,48-49,112-139`, `src/lib.rs:48-49,60-61,79-80,88-89`, `src/compat/mod.rs:9-10`, `tests/campaign_j24_test.rs`, `tests/mmap_toctou_test.rs` (Workspace-Sync außerhalb Crate-Scope: `capabilities.toml:252-257`)
  - **Aufgabe:** `diskann/` und `quantize_rabitq.rs` samt Feature-Flags (`experimental`, `diskann`, `quantize-rabitq`, `experimental-diskann`, `experimental-rabitq`), Tests und Benches vollständig entfernen (löst Compile-Blocker `B-01` `E0308`); `simd = []` ergänzen und `default = ["std", "mmap", "simd", "ports-compat"]` setzen; im selben `R0.3b`-PR `capabilities.toml:252-257` auf `docs/SPEC.md` §3.1 abgleichen.
  - **Gate:** `./scripts/verify.sh -p contextra-vector` + `cargo test -p contextra-vector --all-features --locked` + `cargo test -p contextra-vector --no-default-features --features std --locked`.

- [ ] **`WP-04` (`R1.1`) — Entfernung von `bincode` aus `dev-dependencies` & Tests (`R-7`)**
  - **Plan-Ref:** [`PLAN.md`](PLAN.md) §5 `WP-04` (`V-04`) · Root-`TASKS.md`: `R1.1`
  - **Norm-Ref:** `docs/SPEC.md` §4 `R-7`, §9 `R1.1` (`RUSTSEC-2025-0141`)
  - **Depends on:** `WP-02`, `WP-03`
  - **Unblocks:** `WP-05`
  - **Scope:** `crates/contextra-vector/Cargo.toml:66`, `src/quantize/tests.rs:45-46`, `tests/sq8_bias_calibration.rs:25-26`
  - **Aufgabe:** Roundtrip-Tests in `src/quantize/tests.rs` und `tests/sq8_bias_calibration.rs` auf `serde_json` bzw. binären LE-Codec umstellen und `bincode = { workspace = true }` aus `[dev-dependencies]` entfernen.
  - **Gate:** `rg -n "bincode" crates/contextra-vector/` liefert **0 Treffer**; `./scripts/verify.sh -p contextra-vector`.

- [ ] **`WP-05` (`R2.3b`) — Read-Only Search + Scratch-Buffer, 2 Mmap-Tests (`P-05`), `partial_rebuild` (`P-02`), fused SIMD `≤ 1,2×`, 8-Kern-Contention (`D-35`)**
  - **Plan-Ref:** [`PLAN.md`](PLAN.md) §5 `WP-05` (`V-05`..`V-09`) · Root-`TASKS.md`: `R2.3b`
  - **Norm-Ref:** `docs/SPEC.md` §7.3, §8.3, §9 `R2.3b`, `P-02`, `P-05`, `VETO-F02`, `D-35`
  - **Depends on:** `WP-04` (und `contextra-simd` `WP-02` für fusioniertes `all_finite`)
  - **Unblocks:** `R2.4`
  - **Scope:** `src/hnsw/{core_search.rs, arena.rs, batch.rs, core_rebuild.rs}`, `src/persistence/mmap.rs`, `src/distance.rs`, `tests/{mmap_malformed_data_test.rs, mmap_neighbor_validation.rs, partial_rebuild_recall_regression.rs}`, `benches/{distance_bench.rs, contention_bench.rs}`
  - **Aufgabe:**
    1. `try_relink_pruned_neighbors` (`core_search.rs:143-170`) aus dem Suchpfad entfernen; Per-Node-`Vec<u32>` (`:110`) durch wiederverwendeten Thread-/Query-lokalen Scratch-Buffer ersetzen.
    2. Beide rote Mmap-Tests (`nodes_offset = 85` in `mmap_malformed_data_test.rs`, 48-Byte-V3/V4-Trailer bzw. V2-Header in `mmap_neighbor_validation.rs`) sowie `MmapIndex::open`-Bounds-Checks reparieren (`P-05`).
    3. Roten 50-%-Regressionstest schreiben und 2-Hop-Live-Rewiring via `select_neighbors_heuristic_with_batch` in `rebuild_region_sync` (`core_rebuild.rs:668-771`) ergänzen (Recall@10 ≥ `delete_search`-Baseline `0.514`).
    4. `compute_distance` auf fusioniertes `contextra_simd::compute_distance` umstellen (`≤ 1,2× simd_auto`) und unfehlbare Legacy-`u8`-Wrapper (`distance.rs:619-682`) entfernen.
    5. `contention_bench` auf ≥ 8 dedizierten Kernen messen (`D-35`: Umbau auf `Arc<CoreSnapshot>` nur bei Reader-p99-Anstieg > `1,5×`).
  - **Gate:** `./scripts/verify.sh -p contextra-vector -p contextra-simd --nextest`, `distance_bench` (`compute_distance ≤ 1,2× simd_auto`), `partial_rebuild_recall_bench` (`50%` Recall ≥ `0.514`), 8-Kern-`contention_bench` unter `evidence/` protokolliert.

---

## §3 Cross-Crate-Schnittstellen & Handoffs

- **Wartet auf:**
  - **`contextra-simd` (`WP-02` → `WP-05` / `R2.3b`):** Liefert fusionierte `all_finite`-Distanzberechnung in `contextra_simd::compute_distance` (`Cosine`, `Euclidean`, `DotProduct` über Scalar/AVX2/AVX-512/NEON) als Voraussetzung für `compute_distance ≤ 1,2× simd_auto`.
  - **`contextra-ports` & `contextra-engine` (`R0.2` → `WP-02` / `R0.3a`):** Entfernen `Purger` synchron zum `HnswPurger`-Rückbau (`compat/purge.rs`); `LayerRegistry` (`collections.rs`) verdrahtet `HnswErasure` beim `Collection`-Öffnen.
  - **`capabilities.toml` (Workspace-Sync `R0.1`/`R0.3b`):** Bereinigt Zeilen `:252-257` auf `may_depend_on = ['contextra-mvcc', 'contextra-ports', 'contextra-simd', 'contextra-sys', 'contextra-types']` (ohne `contextra-crypto`, `contextra-sync`) und entfernt `'diskann-index'`.
- **Liefert an:**
  - **`contextra-engine` (`WP-02` / `R0.3a`):** Gehärtete `HnswErasure` (`ErasureLayer` mit `erased_docs`-Leak-Fix und on-disk Compact-Save/Unlink) und `HnswScanner` (`LayerScanner`); `HnswPurger` entfällt.
  - **`contextra-engine` & `contextra-bench` (`WP-03`, `WP-05`):** `default = ["std", "mmap", "simd", "ports-compat"]`, lock-freien HNSW-Read-Pfad, grüne Mmap-/`partial_rebuild`-Gates und 8-Kern-Contention-Evidenz (`D-35`).
  - **`contextra-types` & `contextra-sys` (`WP-01`, `WP-03`):** `docid-128`-Forwarding an `contextra-types?/docid-128` und standardmäßige `mmap`-Nutzung über `contextra-sys::mmap_readonly`.
- **Hinweis für Folgelauf (`WP-02`/`WP-03`):** `API.md` und `SPEC.md` in `crates/contextra-vector/` enthalten noch ältere `DEC-01`/DiskANN- und Alt-WP-Verweise; bei Umsetzung von `WP-02`/`WP-03` gemäß `AGENTS.md` §2 synchronisieren.
