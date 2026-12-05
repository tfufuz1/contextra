# TASKS.md — contextra-text (Ring 0 / `#![forbid(unsafe_code)]`)

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> **Stand:** 2026-12-02 · **Basis-HEAD:** `ffd75a6b0` · **Evidenz:** `evidence/bench-20261202T011303Z-b792f7f32/` (Befunde `P-07`, `G-01`, `G-02`, `B-04`, `F1.5`-Umfeld) · Quelle: `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md`
> **Normen:** `docs/SPEC.md` §4 (`R-1`, `R-3`, `R-7`), §7.4, §8.3, §9 · **Detail-Spezifikation:** [`PLAN.md`](PLAN.md) §5 `WP-01`..`WP-09` · Leseweg: `AGENTS.md` → `TASKS.md` → `PLAN.md` → `src/`.
>
> **Pflegeregeln:** ein Paket je Zyklus · nach grünem Gate Paket entfernen + `PROGRESS.log` · Rot-vor-Grün · neue Befunde zuerst hier eintragen.

---

## §1 Verifizierter Ist-Stand (HEAD `ffd75a6b0`)

| Befund | Status | Beleg |
| --- | --- | --- |
| Clippy | **ROT:** `lib` 99, `lib test` 224 (`indexing_slicing`, `HashMap`/`HashSet`, Truncation, `duplicated attribute`) | `cargo clippy -p contextra-text --all-targets` |
| `'0'`-Prefix-Bug (`P-07`) | **OFFEN, sicherheitsrelevant (aus Code-Lesung; Repro in `WP-06` Schritt 1 bestätigt es; Key-Format `__txt:{namespace}:tbs:{doc_id}:{term}`, `index_struct.rs:301`):** `take_while(\|&b\| b != b'0')` kürzt den globalen Tombstone-Prefix am **ersten ASCII-`'0'`** — enthält `t:{tenant}:`/Collection-Name eine `0` (z. B. Tenant `10`), wird der Prefix zu kurz und der Scan erfasst fremde Keys. Zusätzlich Prefix-Scan **pro Query** mit Set-Klon | `src/wand.rs:294-302` |
| Compound-Splitter | **OFFEN:** `min_component_len` nur gegen Gesamtlänge (`n <= self.min_component_len`) | `src/morphology/compound_splitter.rs:232-236` |
| Posting-Skalierung | **OFFEN:** `upsert_document` schreibt komplette Posting-Listen; `resident_index.clear()` (Rollback) | `src/inverted/index_struct.rs:331,661` |
| `docid-128` | **OFFEN:** `p.doc_id as u64` (Truncation) | `src/posting_list.rs:219` |
| `bincode` | **OFFEN** (`Cargo.toml:36`) | `deny.toml:9` |
| Fuzz-Manifeste | **DEFEKT** (`[lints] workspace = true` ohne `[workspace.lints]`) → `fuzz_bm25_tokenize`, `fuzz_tokenizer_smoke` bauen nicht | `fuzz/Cargo.toml:1-10` |
| Panic-Fläche | 7 Stellen (6 `expect`, 1 `panic!`) | `logs/037_panic_flaeche.log` |

---

## §2 Offene Arbeitspakete

> 2026-12-05: Clippy ist in allen vier Feature-Sätzen grün, `docid-128` kompiliert und testet grün, die Fuzz-Targets bauen (`cargo check` in `fuzz/`). Die §1-Zeilen zu Clippy, `docid-128` und Fuzz sind damit überholt. Die übrigen Befunde wurden nicht erneut geprüft.

- [ ] **`WP-01` (`F0.5`/`F1.1`) — Clippy-Nullstand + Fuzz-Manifest**
  - **Findings:** `G-01`, `B-04` · **Scope:** `src/**`, `tests/**`, `fuzz/Cargo.toml`
  - **Spezifikation:** (1) `indexing_slicing` → `get()`/`chunks_exact`/`split_at_checked` mit `TextError`-Pfad; (2) `HashMap`/`HashSet` (25 Stellen) → `BTreeMap`/`BTreeSet` (Determinismus `R-3`); (3) Truncation-Casts (`as u32`/`as usize`) → `try_from` + Fehler; (4) doppeltes Attribut entfernen; (5) **`fuzz/Cargo.toml`:** `[lints] workspace = true` durch explizite `[lints.rust]`/`[lints.clippy]`-Tabellen ersetzen **oder** `[workspace.lints]` im Fuzz-Workspace spiegeln; Verifikation `cargo +nightly fuzz build` für `fuzz_bm25_tokenize`, `fuzz_tokenizer_smoke`.
  - **Gate:** `cargo clippy -p contextra-text --all-targets --locked -- -D warnings` = 0; `cargo fuzz build` parst; `./scripts/verify.sh -p contextra-text`.

- [ ] **`WP-06` (`F3.5`/`R-02a`) — In-RAM `TombstoneSet`, 0-LSM-Scan-WAND, `'0'`-Bug**
  - **Findings:** `P-07(2)` · **Depends on:** `WP-01` · **Scope:** `src/wand.rs`, `src/inverted/{keys.rs,index_struct.rs}`, `tests/`
  - **Spezifikation:**
    1. **Rot-vor-Grün:** Test mit Tenant-/Collection-Namen, die `'0'` enthalten (`t:10:`, `col0`) und einem **fremden** Collection-Tombstone: heute leakt/zählt der Scan fremde Keys.
    2. `inverted/keys.rs`: Prefix-Helper `tombstone_prefix(tenant, collection)` baut den Prefix **konstruktiv** (kein `take_while` auf Rohbytes).
    3. `TombstoneSet = RwLock<BTreeSet<DocId>>` pro Index (Lade beim Open per einmaligem Prefix-Scan; Update bei `delete`/Rollback synchron zu Commit; Snapshot-Treue: Eintrag trägt `commit_seq`, WAND filtert `seq`-genau → `BTreeMap<DocId, u64>`); **kein** Set-Klon pro Query (Lesen unter Read-Guard, nie über `.await`).
    4. WAND ruft **0** `scan_prefix*`/`get` auf dem Storage für Tombstones (Test mit Zähler-`StorageEngine`-Double).
  - **Gate:** `tests/` grün; Zähler-Test `lsm_scans_in_wand == 0`.

- [ ] **`WP-07`/`WP-08` (`F3.5`/`R-02b,c`) — `DeltaPostingBuffer`, SIEVE-Cache, Staging**
  - **Findings:** `P-07(3)` · **Depends on:** `WP-06`
  - **Spezifikation:** (1) `DeltaPostingBuffer`: `O(1)`-Insert (Append in Delta-Liste je Term), Flush ab `4_096` Postings oder Commit; Posting-Listen werden **nicht** komplett umgeschrieben, sondern als Delta-Segment `plb:`-Key (Merge beim Lesen/Compact). (2) 64-MiB-SIEVE-Posting-Cache (`max_bytes` hart; `contextra-sync`/`parking_lot`, keine Guards über `.await`). (3) Transaktions-Staging-Overlay: Rollback verwirft Overlay `O(1)`; `resident_index.clear()` (`index_struct.rs:661`) entfällt. (4) Crash-Test (Regel 4): Commit-Abbruch zwischen Delta-Flush und Manifest-Commit → Recovery sieht atomar alt oder neu.
  - **Gate (Criterion, CV < 15 %):** Insert 10k vs. 1k ≤ **12×**; RAM ≤ `max_bytes`; `./scripts/verify.sh -p contextra-text`.

- [ ] **`WP-04` (`F3.5`/`R-02d`) — `docid-128`, Compound-Splitter, `text_bench`**
  - **Findings:** `P-07(1,3)` · **Depends on:** `WP-01`
  - **Spezifikation:** (1) `posting_list.rs:219`: unter `docid-128` 128-Bit-Varint (LE16) kodieren/dekodieren — kein `as u64`; Roundtrip-Test mit `DocId > u64::MAX`. (2) `compound_splitter.rs:~234`: `min_component_len` **je Teilkomponente** (Backtracking-DP: jedes Segment `≥ min_component_len`); ≥ 500 Komposita-Golden-Tests (`tests/fixtures/compounds_de.tsv`, Format `Kompositum<TAB>Komponenten`, inkl. Fugen-s/-n/-en, Umlaute, Negativfälle) + 0-Alloc-Nachweis im Hot-Path (`dhat`/Allokationszähler). (3) `benches/text_bench.rs:50-67`: DE-Korpus mit DE-Pipeline, EN mit EN trennen (zwei Bench-Gruppen).
  - **Gate:** Golden-Test 500/500; `cargo test -p contextra-text --features docid-128`.

- [ ] **`WP-03` (`F1.5`) — LE-Codecs `CTM2`/`CTF2`, `bincode` raus**
  - **Depends on:** `WP-08` · **Scope:** `src/{memory_index,inverted/**}.rs`, `Cargo.toml:36`, `tests/fixtures/`
  - **Spezifikation:** Handgeschriebene LE-Codecs (Magic, Version, CRC), Rebuild des Index aus LSM bei fehlendem/ungültigem Magic; Golden-Fixtures + Korruptionsfixtures (Truncation, Bit-Flip, Overflow-Längen) — Regel 3.
  - **Gate:** `rg bincode crates/contextra-text` = 0; `cargo deny check`.

- [ ] **`WP-02` (`F1.2`) — `TextErasure`/`TextScanner` & Rückbau `inverted/purge.rs`**
  - **Depends on:** `contextra-ports` `WP-03` · **Spezifikation:** nach `PLAN.md` `WP-02` (SPEC §5 Abs. 2: `TextErasure` Layer-Order 1; `tbs:`/`pl:`-Bereinigung bei `compact()`).
  - **Gate:** `cargo test -p contextra-text` + `cargo test -p contextra --test deletion_e2e`.

- [ ] **`WP-P0` — Panic-Fläche 7 → 0**
  - **Spezifikation:** 6 `expect` + 1 `panic!` im Nicht-Test-Code durch typisierte Fehler ersetzen. **Gate:** `zero_panic_analyzer.py --crate contextra-text --fail-on-prod` Exit 0.

---

- [ ] **`WP-09` (`F3.5`, `D-45`, `D-38`, `E-43`) — BM25-Abfragelatenz & allokationsarmer Analyzer**
  - **Befund:** kein BM25-Abfrage-Bench über Korpusgröße; `analyzer_pipeline_short_de` 3,68 µs (EN 1,34 µs).
  - **Depends on:** `WP-04` (Golden-Tests), `WP-06` (Tombstone-Set).
  - **Gate:** `bm25_query_3terms` p50 ≤ 1 ms @ 100k · 100k/10k ≤ 4× · Analyzer DE kurz ≤ 2,5 µs.

## §3 Handoffs
- **Liefert an:** `contextra-engine` (Tombstone-treue Text-Suche, `TextErasure`), `contextra-bench` (`text_bench` DE/EN).
- **Wartet auf:** `contextra-types` `WP-03`, `contextra-ports` `WP-03`.

## Nachtrag 2026-12-03: neue Befunde (Details: `PLAN.md`, Nachtrag Rev. 9)
- [ ] **`N9-TEXT-1`** (P1) Dekodierfehler werden zu fehlenden Treffern
