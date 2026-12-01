# STATUS.md — `contextra-vector` (Live-Board)

> **Stand:** 2026-12-01 · **Basis-HEAD:** `7c4f50b80`
> **Normative Basis:** `docs/SPEC.md` (MSA v3.2 – Final, inkl. Erratum `E-34`: §3.1, §3.2 `D-33`/`D-34`, §4, §5, §7.3, §8.3, §9 `R0.1`/`R0.3a`/`R0.3b`/`R1.1`/`R2.3b`).
> **Pflege-Regeln:** `AGENTS.md` §2 · Implementierungsdetails: [`PLAN.md`](PLAN.md).

## 1. Gesamtstand
- **Phase:** MSA v3.2 Abgleich am `HEAD 7c4f50b80` abgeschlossen; **0/5 WPs** umgesetzt.
- **Verifizierter Ist-Stand (`HEAD 7c4f50b80`):**
  - `cargo fmt -p contextra-vector -- --check`: **0 Diff-Zeilen** (Baseline hatte 2 168 Diff-Zeilen).
  - `Cargo.toml:141-142`: `docid_128_hnsw` hat bereits `required-features = ["docid-128", "ports-compat"]` (Commit `6dfa1b205`); `docid-128 = []` (`:47`) leitet aber noch nicht an `contextra-types?/docid-128` weiter.
  - `Cargo.toml`: **66** Testdateien ohne `autotests = false`; `default = ["std", "ports-compat"]` (noch ohne `mmap`/`simd`); `bincode` noch in `[dev-dependencies]` (`:66`).
  - `capabilities.toml:252-257`: listet noch `contextra-crypto`, `contextra-sync` (0 Nutzungen im Code) und `diskann-index`.
- **Aktive Blocker:**
  - `B-01` (`R0.3b` / `WP-03`): Compile-Fehler `E0308` in `src/diskann/vector_index_impl.rs:184` (wird mit komplettem Rückbau von `diskann/` + `quantize_rabitq.rs` behoben).
  - `P-05` (`R2.3b` / `WP-05`): **2 rote Mmap-Tests** (`mmap_malformed_data_test::test_mmap_connection_len_overflow_returns_err` — Offset `84` vs. `HnswHeader::SIZE = 85` → `Format(DocIdWidth)`; `mmap_neighbor_validation::corrupt_neighbor_id_is_skipped` — V4-Blake3-Trailer nicht aktualisiert → `Corrupt(Trailer, Checksum)`).
  - `P-02` (`R2.3b` / `WP-05`): `partial_rebuild` Recall@10 fällt bei 50 % Löschung auf **`0.436`** (ohne Rebuild `0.514`), da `rebuild_region_sync` (`hnsw/core_rebuild.rs:668-771`) ohne 2-Hop-Rewiring prunt.
  - `§8.3` (`R2.3b` / `WP-05`): `compute_distance` (untrusted) liegt bei **`1,44×–1,59× simd_auto`** (`evidence/2026-12-01-wp14-distance-validation/README.md`) über dem Ziel `≤ 1,2×`.
  - `E-34` (`R0.3a` / `WP-02`): `compat/purge.rs` (`HnswPurger`) noch vorhanden; `HnswErasure::on_gate` leakt `erased_docs`, `purge` kompaktiert/unlinked `.hnsw` noch nicht auf Disk.

## 2. Work-Package-Board

| WP-ID | Workspace-Ref | Titel | Status | Owner/Lock | Berührte Dateien (Kurz) | Abhängigkeiten | Nächster Schritt |
| --- | --- | --- | --- | --- | --- | --- | --- |
| `WP-01` | `R0.1` | Test-Binary-Konsolidierung (`R-9`), `docid-128`-Forwarding & Clippy-Clean | **TODO** | – | `Cargo.toml`, `tests/` (66 → ≤ 8), `hnsw/{core_search,vector_index_impl}.rs`, `distance.rs`, `quantize/mod.rs` | – | `autotests = false` + ≤ 8 Test-Binaries + `unreachable_patterns` fixen |
| `WP-02` | `R0.3a` | `HnswPurger` raus (`E-34`) & `HnswErasure`/`HnswScanner` härten | **TODO** | – | −`compat/purge.rs`, `compat/{mod,erasure}.rs`, `hnsw/{mod,deletion}.rs`, `lib.rs`, Erasure-Tests | `WP-01` | `compat/purge.rs` löschen, `erased_docs`-Leak-Fix + on-disk Compact-Save/Unlink |
| `WP-03` | `R0.3b` | `diskann/` & `quantize_rabitq.rs` entfernen (`D-33`), Default-Features & `capabilities.toml`-Sync | **TODO** | – | −`src/diskann/`, −`compat/diskann_vector_index.rs`, −`quantize_rabitq.rs`, `Cargo.toml`, `lib.rs`, `compat/mod.rs`, `tests/`, `benches/` | `WP-01` | Tote Module/Features/Tests löschen, `default = ["std","mmap","simd","ports-compat"]` |
| `WP-04` | `R1.1` | `bincode` aus `dev-dependencies` & Tests entfernen (`R-7`) | **TODO** | – | `Cargo.toml`, `src/quantize/tests.rs`, `tests/sq8_bias_calibration.rs` | `WP-02`, `WP-03` | Roundtrip-Tests auf `serde_json`/LE umstellen, `bincode` raus |
| `WP-05` | `R2.3b` | Read-only Search + Scratch-Buffer, 2 Mmap-Tests (`P-05`), `partial_rebuild` (`P-02`), fused SIMD `≤ 1,2×`, 8-Kern-Contention (`D-35`) | **TODO** | – | `hnsw/{core_search,arena,batch,core_rebuild}.rs`, `persistence/mmap.rs`, `distance.rs`, `tests/`, `benches/{distance_bench,contention_bench}.rs` | `WP-04` (+ `simd` `WP-02`) | `try_relink_pruned_neighbors` raus, Mmap-Tests + 2-Hop-Rewiring + `all_finite`-Fusion |

## 3. Verifizierte Evidenz- & Benchmark-Marker
- `evidence/2026-12-01-wp14-distance-validation/README.md`: `vector_public/simd_auto = 1,44×–1,59×` (NICHT erfüllt für `≤ 1,2×`), `vector_trusted/simd_auto = 0,89×–0,97×` (erfüllt).
- `evidence/2026-12-01-wp14b-contention-baseline/README.md`: 2-vCPU-Lauf (`p99`-Ratio `1,00 / 0,93 / 0,97`) wegen Überbelegung unverwertbar; 8-Kern-Lauf in `WP-05` (`R2.3b`) offen (`D-35`).
- `target/vector-recall/`: `delete_search` (`0.598 → 0.514` bei 50 %) vs. `partial_rebuild` (`0.604 → 0.436` bei 50 %, Ursache in `core_rebuild.rs:668-771` lokalisiert).

## 4. Offene Übergaben / Handoff-Notizen
- `[2026-12-01] [vector-plan-sync] [HEAD 7c4f50b80]`: `PLAN.md` und `STATUS.md` vollständig auf `docs/SPEC.md` (MSA v3.2, inkl. Erratum `E-34`) umgestellt; frühere `diskann`-Compile-Fix-Planung ersetzt durch `WP-01`..`WP-05` (`R0.1`, `R0.3a`, `R0.3b`, `R1.1`, `R2.3b`).
- `[2026-12-01] [vector → workspace/capabilities.toml]`: `contextra-crypto` und `contextra-sync` haben **0** Verwendungen in `crates/contextra-vector/`; in `R0.1`/`R0.3b` aus `capabilities.toml:252-257` entfernen (Soll §3.1: `['contextra-mvcc', 'contextra-ports', 'contextra-simd', 'contextra-sys', 'contextra-types']` ohne `'diskann-index'`).
- `[2026-12-01] [vector → contextra-simd]`: `WP-05` (`R2.3b`) erwartet fusioniertes `contextra_simd::compute_distance` (`all_finite` in Cosine/L2/Dot auf Scalar/AVX2/AVX-512/NEON) für die Abnahmeschwelle `≤ 1,2× simd_auto`.
- `[2026-12-01] [vector → contextra-engine]`: `R0.3a` verdrahtet `HnswErasure` beim `Collection`-Öffnen in `LayerRegistry`; `HnswPurger` (`compat/purge.rs`) entfällt.
- **Hinweis für Folgelauf:** `API.md` und `SPEC.md` in `crates/contextra-vector/` enthalten noch ältere `DEC-01`/DiskANN- und Alt-WP-Verweise; bei Umsetzung von `WP-02`/`WP-03` synchronisieren (im aktuellen Paket strikt außerhalb des Datei-Scopes).
