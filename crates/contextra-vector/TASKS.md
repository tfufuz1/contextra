# TASKS.md — contextra-vector (Ring 0 / Klasse A / `#![forbid(unsafe_code)]`)

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> **Stand:** 2026-12-02 · **Basis-HEAD:** `ffd75a6b0` · **Evidenz:** `evidence/bench-20261202T011303Z-b792f7f32/` (Befunde `P-02`, `P-05`, `P-06`, `B-04`, `B-07`, `G-01`, `G-02`) · Quelle: `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md`
> **Erlaubte interne Deps (SOLL `docs/SPEC.md` §3.1):** `contextra-mvcc`, `contextra-ports`, `contextra-simd`, `contextra-sys`, `contextra-types`
> **Normen:** `docs/SPEC.md` §4 (`R-1`, `R-7`, `R-9`), §5, §7.3, §8.3, §9 · `D-33`, `D-35`, `VETO-F02` · **Detail-Spezifikation:** [`PLAN.md`](PLAN.md) §5 · Leseweg: `AGENTS.md` → `TASKS.md` → `API.md` → `SPEC.md` → `PLAN.md` → `src/`.
>
> **Pflegeregeln:** ein Paket je Zyklus · nach grünem Gate Paket entfernen + `PROGRESS.log`, `PLAN.md` synchron · Rot-vor-Grün · neue Befunde zuerst hier eintragen.

---

## §1 Verifizierter Ist-Stand (HEAD `ffd75a6b0`; ersetzt Stand `7c4f50b80`)

| Befund | Status | Beleg |
| --- | --- | --- |
| `B-01`/`B-03` DiskANN-Build-Bruch | **ERLEDIGT:** `src/diskann/`, `quantize_rabitq.rs`, DiskANN-Features/-Tests entfernt; `cargo check --workspace --all-targets` grün | `Cargo.toml` `[features]`, `ls src/` |
| `D-33` Default-Features | **ERLEDIGT:** `default = ["std", "mmap", "simd", "ports-compat"]`; `autotests = false` | `Cargo.toml:8,34-46` |
| `docid-128`-Forwarding | **OFFEN:** `docid-128 = []` leitet nicht an `contextra-types?/docid-128` weiter; Test `docid_128_hnsw` hat `required-features` | `Cargo.toml:46,110` |
| `R-7` `bincode` | **OFFEN:** `[dev-dependencies]` + `src/quantize/tests.rs`, `tests/sq8_bias_calibration.rs` | `Cargo.toml:63` |
| `B-04` Fuzz-Manifest | **DEFEKT:** `fuzz/Cargo.toml` `[lints] workspace = true` ohne `[workspace.lints]` → `fuzz_hnsw_persistence`, `hnsw_insert_search` bauen nicht | `fuzz/Cargo.toml:1-10` |
| `P-05` 2 rote Mmap-Tests | **OFFEN (zu re-verifizieren):** `mmap_malformed_data_test::test_mmap_connection_len_overflow_returns_err` (Header-Offset 84 vs. `HnswHeader::SIZE` 85 ⇒ `Format(DocIdWidth)`), `mmap_neighbor_validation::corrupt_neighbor_id_is_skipped` (V4-Blake3-Trailer nicht neu berechnet ⇒ `Corrupt{Trailer,Checksum}`) | `tests/mmap_*`, `src/hnsw/types.rs:940` |
| `P-02` Recall `partial_rebuild` | **OFFEN:** Recall@10 (n=10 000, d=128): 0 %→**0,604**, 10 %→0,588, 30 %→0,498, 50 %→**0,436**; `HNSW_Delete_Search` ohne Rebuild 0,596→0,522 | `bench-…/criterion/…/recall_*.json`, `src/hnsw/core_rebuild.rs:668` |
| `P-06` untrusted Distanz | **OFFEN:** `distance.rs:555-559` = `validate_vector(a)?; validate_vector(b)?; compute_distance_trusted` (zwei zusätzliche Passes); 1,83×/2,14×/2,10× (1536 d), 1,68×/2,03×/2,02× (768 d) `simd_auto`; Ziel ≤ 1,2× | `bench_results.csv` |
| Clippy | **GRÜN** (0 Fehler) | Inventar `G-01`, bestätigt |
| `capabilities.toml` | **zu prüfen** (`:252-257` listete `contextra-crypto`/`-sync` ohne Nutzung) | `capabilities.toml` |
| `E-34` Erasure | **TEILWEISE:** `HnswPurger`/`compat/purge.rs` am HEAD entfernt (`rg HnswPurger` = 0). **Offen:** `erased_docs`-Leak (`RwLock<Arc<BTreeSet<DocId>>>`, `hnsw/types.rs:268`, geschrieben in `deletion.rs:435`), on-disk Compact-Save/Unlink | `src/hnsw/{types,deletion}.rs`, `src/compat/erasure.rs` |

---

## §2 Offene Arbeitspakete

- [ ] **`WP-01` (`F0.5`) — `docid-128`-Forwarding, Fuzz-Manifest, Test-Binary-Limit**
  - **Findings:** `B-04`, `B-07` · **Scope:** `Cargo.toml`, `fuzz/Cargo.toml`, `tests/`
  - **Spezifikation:** (1) `docid-128 = ["contextra-types?/docid-128"]` (+ `ports-compat`-Implikation prüfen); `cargo test -p contextra-vector --features docid-128` grün. (2) `fuzz/Cargo.toml`: `[lints] workspace = true` ersetzen durch explizite Lint-Tabellen (gespiegelt aus Root-`[workspace.lints]`) **oder** `[workspace.lints]` im Fuzz-Workspace; `cargo fuzz build` für `fuzz_hnsw_persistence`, `hnsw_insert_search` + 60-s-Smoke ohne Crash. (3) `[[test]]`-Binaries ≤ 8 (`R-9`; heute 5 + `integration`).
  - **Gate:** `./scripts/verify.sh -p contextra-vector` (inkl. `--features docid-128`), `cargo fuzz build`.

- [ ] **`WP-02` (`F1.2`) — Löschkette: `HnswErasure`/`HnswScanner`**
  - **Findings:** `E-34`, `INV-VEC-ZEROIZE-1` · **Depends on:** `WP-01`, `contextra-ports` `WP-03`
  - **Scope:** `src/compat/{erasure,scanner,mod}.rs`, `src/hnsw/deletion.rs`, `tests/hnsw_scanner_purge_test.rs`
  - **Spezifikation:** (1) `HnswPurger` ist bereits entfernt — nur Regressionsschutz (`rg HnswPurger crates/` = 0). (2) **Leak:** `HnswErasure::erased_docs` wird nach `purge`/`compact()`/`rebuild_sync()` um physisch getilgte `DocId`s bereinigt (Test: 10 000 erase-Zyklen, `erased_docs.len()` beschränkt). (3) `purge` für aktive `mmap_index`-Pfade: Compact-Save (neuer Snapshot ohne `deleted_nodes`) → atomar `write_atomic` + `sync_dir` → `MmapIndex::open` → `load_mmap_from_instance` → altes File `remove_file`; `bytes_freed` = Differenz > 0 (Test mit Canary-Vektor: Bytes nach `erase` **nicht** mehr in Datei, per `memmem` über die `.hnsw`-Datei). (4) Crash-Test (`CrashVfs`): Abbruch zwischen Save und Unlink ⇒ Recovery liefert konsistenten Index, Canary nicht sichtbar (logisch) und nach Resume physisch weg.
  - **Gate:** `./scripts/verify.sh -p contextra-vector` + `cargo test -p contextra-engine --test tx_recovery_and_erasure --locked`.

- [ ] **`WP-04` (`F1.3`) — `bincode` aus `dev-dependencies` (`R-7`)**
  - **Scope:** `Cargo.toml:63`, `src/quantize/tests.rs:45-46`, `tests/sq8_bias_calibration.rs:25-26`
  - **Spezifikation:** Roundtrip-Tests auf handgeschriebenen LE-Codec (`to_le_bytes`) oder `serde_json` umstellen; **keine** Format-Änderung produktiver Persistenz (HNSW-Header/Trailer unverändert, Regel 3).
  - **Gate:** `rg -n bincode crates/contextra-vector/` = 0; `cargo deny check`.

- [ ] **`WP-05a` (`F3.4`) — 2 rote Mmap-Tests (`P-05`)**
  - **Depends on:** `WP-04` · **Scope:** `src/persistence/mmap*.rs`, `src/hnsw/types.rs:~940`, `tests/{mmap_malformed_data_test,mmap_neighbor_validation}.rs`
  - **Spezifikation:** Für jeden Test erst klären, ob Test oder Produktcode falsch ist (Rot-Analyse in `KNOWLEDGE.md`): (a) `nodes_offset` im Test = `HnswHeader::SIZE as u64` (85, nicht hartkodiert 84) — und `MmapIndex::open` muss `connection_len`-Overflow **vor** jedem Slice-Zugriff mit `Err(Corrupt{…})` ablehnen (`checked_add/mul`, Bounds gegen Dateilänge); (b) Test korrumpiert eine Nachbar-ID → muss Trailer-Hash (Blake3, V4) **neu berechnen**, sonst prüft er nur die Checksumme; erwartetes Produktverhalten „korrupte Nachbar-ID wird übersprungen" ist nur bei gültigem Trailer erreichbar — **kein** Aufweichen der Trailer-Prüfung. Zusätzlich Fuzz-Korpus-Eintrag je Fall.
  - **Gate:** `cargo test -p contextra-vector --test mmap_malformed_data_test --test mmap_neighbor_validation` grün.

- [ ] **`WP-05b` (`F3.4`) — `partial_rebuild`-Recall (`P-02`) & Read-only Search**
  - **Depends on:** `WP-05a` · **Scope:** `src/hnsw/{core_rebuild.rs:668-771,core_search.rs,arena.rs,batch.rs}`, `tests/partial_rebuild_recall_regression.rs`, `benches/partial_rebuild_recall_bench.rs`
  - **Spezifikation:**
    1. **Rot-Test:** `n=10 000, d=128`, 50 % gelöscht ⇒ Recall@10 `≥ 0,522` (= `HNSW_Delete_Search` ohne Rebuild; Ist 0,436) und monoton nicht schlechter als der No-Rebuild-Pfad bei 10/30/50 %; deterministischer Seed.
    2. **Fix `rebuild_region_sync`:** beim Entfernen gelöschter Knoten **2-Hop-Live-Rewiring** — für jeden überlebenden Nachbarn `u` eines gelöschten `v`: Kandidaten = `N(u) ∪ N(v)` (nur lebende), Auswahl mit `select_neighbors_heuristic_with_batch` (`M`/`M0`-Grenzen), Konnektivität (`INV-VEC-CONNECTIVITY-1`) und Einstiegspunkt-Neuwahl (lebender Knoten höchster Ebene) sicherstellen; Slots erst nach Abschluss wiederverwendbar (`INV-HNSW-SLOT-1`); gelöschte Payloads sofort genullt (`INV-VEC-ZEROIZE-1`).
    3. **Read-only Search:** `try_relink_pruned_neighbors` aus dem Suchpfad entfernen (Suche mutiert nie); Per-Node-`Vec<u32>` durch thread-/query-lokalen, wiederverwendeten Scratch-Buffer ersetzen (0 Allokationen je Query nach Warm-up, Test per Allokationszähler).
    4. `VETO-F02`: Feature `partial-index-rebuild` bleibt opt-in.
  - **Gate:** `partial_rebuild_recall_bench` 50 % ≥ 0,522 *(Diagnose-/Regressionskriterium auf Zufallsdaten; Abnahme-Recall nach `WP-06`/`D-43`: ≥ 0,93 geclustert)*; `./scripts/verify.sh -p contextra-vector --nextest`; Loom-Tests `loom_quantizer_*` grün.

- [ ] **`WP-05c` (`F3.4`) — Distanz ≤ 1,2× `simd_auto` (`P-06`)**
  - **Depends on:** `contextra-simd` `WP-03` (fusioniertes `all_finite`) · **Scope:** `src/distance.rs:531-682`, `benches/distance_bench.rs`
  - **Spezifikation:** `compute_distance` delegiert **direkt** an `contextra_simd::compute_distance` (fusioniert; kein zweites `validate_vector`); Semantik unverändert: NaN/±Inf ⇒ `InvalidInput`. Legacy-`u8`-Wrapper (`:619-682`), die bei ungleichen Längen still per `zip` abschneiden, durch längen-prüfende Varianten (`Err(DimensionMismatch)`) ersetzen oder entfernen (Aufrufer per `rg` migrieren). Differentialtest: fusioniert vs. alt (Proptest inkl. NaN/Inf/Subnormals/Länge 0/1/15/16/17).
  - **Gate:** `distance_bench`: `vector_public` ≤ **1,2×** `simd_auto` (1536 d & 768 d, alle 3 Metriken; CV < 15 %); `vector_trusted` bleibt ≤ 1,05×.

- [ ] **`WP-05d` (`F4.1`) — Contention-Baseline auf ≥ 8 Kernen (`D-35`)**
  - **Spezifikation:** `contention_bench` auf Host mit ≥ 8 dedizierten Kernen; Umbau auf `Arc<CoreSnapshot>` nur bei Reader-p99-Anstieg > 1,5×; Evidenz unter `evidence/`.

---

- [ ] **`WP-06` (`F3.4`, `D-43`, `D-38`, `E-43`) — Lesender Such-Hot-Path & repräsentative Recall-Gates (`P-16`)**
  - **Befund:** `tracker.write()` + `Vec` je Query (`core_search.rs:84,121,173-176`, Default `partial_rebuild.rs:54`); `HashSet` je Query (`:79`); kein SQ8-Rescoring; `FilteredSearch` 1 % = 809 µs > 50 % = 450 µs; Recall-Basis 0,604 nur auf Zufallsdaten (`hnsw_delete_search_bench.rs:29-36,105`).
  - **Spezifikation:** [`PLAN.md`](PLAN.md) `WP-06`; **ersetzt** das `0,514`-Gate aus `WP-05`.
  - **Gate:** Recall@10 ≥ 0,95 (geclustert 10k×128, `ef=64`) · ≥ 0,93 nach 50 % Löschung + Rebuild · `search_k10` (100k×384) p50 ≤ 150 µs · 8 Threads ≥ 5,5× · `FilteredSearch` 1 % ≤ 150 µs · 0 Allokationen/Suche.

## §3 Handoffs
- **Wartet auf:** `contextra-simd` `WP-03` (→ `WP-05c`), `contextra-ports` `WP-03` (→ `WP-02`), `contextra-types` (`docid-128`-Feature).
- **Liefert an:** `contextra-engine` (`HnswErasure`, read-only Suche), `contextra-bench` (`partial_rebuild`/`distance`-Gates).

## Nachtrag 2026-12-03: neue Befunde (Details: `PLAN.md`, Nachtrag Rev. 9)
- [x] **`N9-VECTOR-1`** (P0) HNSW-Insert verschluckt Arena-Fehler — erledigt 2026-12-04 (`verify.sh -p contextra-vector` Exit 0; offen bleibt §3.10 in `WP-V03`).
- [x] **`N9-VECTOR-2`** (P0) Suche gegen gleichzeitigen Rebuild: `candidate node missing` — erledigt 2026-12-04 (`layout_lock`, `PLAN.md` §9).
- [x] **`N9-VECTOR-3`** (P0) `search_filtered_internal`: globaler Index auf RAM-`nodes` bei geladenem mmap (`PLAN.md` V-26) — erledigt 2026-12-04.
- [x] **`WP-V02`** erledigt (2026-12-04): Schritt 1+2 (`unlink_durable`, Fehlerinjektion), 3 (`OpenMode::{Fast, Full}`, Headerlänge aus Versionsfeld, typisierte Layoutfehler; `tests/mmap_open_mode_test.rs`) und 4 (Fixtures der Mmap-Tests); Messung `open_100k_fast` protokolliert (PLAN §9.1b). Offen außerhalb des WP: Erratum E-V2 (Standardmodus in `load_mmap`/Engine) braucht Beschluss.
