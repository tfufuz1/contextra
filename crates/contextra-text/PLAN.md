# PLAN.md — `contextra-text` (Disjunkte Arbeitspakete)

> Stand: 2026-12-01 · Normative Basis: `docs/SPEC.md` (MSA v3.1, §7.4, §9 `R0.3`, `R1.3`, `R2.2`, `R-7`, `R-9`).
> Strikte Regel: Parallele `WP`s berühren disjunkte Dateimengen.

## 1. Schwachstellen- & Optimierungsmatrix
| Komponente | IST-Schwachstelle | Konkrete Maßnahme & Trade-off | Prio | WP |
| --- | --- | --- | --- | --- |
| Erasure / Purge / Scanner | `erasure.rs`, `inverted/{scanner,purge}.rs` tot & gegen `D-34` (`block_on`, Canary-Writes) | Komplett entfernen (`git rm`), `D-34`-Löschkette über Tombstones + `compact()` | **P0** | `WP-01` |
| Test-Binaries | ~26 Testdateien erzeugen hohe Link-Latenz (`R-9`) | `autotests = false`, Konsolidierung auf ≤ 8 Test-Binaries | **P2** | `WP-01` |
| Features / `docid-128` | `posting_list.rs:219` trunkiert `p.doc_id as u64`; `bm25f`/tote Features | 128-Bit-Varint/LE16; `bm25f` hinter `#[cfg]`; tote Features entfernen | **P1** | `WP-02` |
| Morphologie / `text_bench` | `domain ⇄ morphology`-Zyklus; `compound_splitter` prüft Teilkomponenten unvollständig; `text_bench` gemischt | `normalize.rs` extrahieren; `min_component_len` je Komponente + ≥ 500-Golden-Test; de/en-Texte trennen | **P1** | `WP-03` |
| Persistenz-Codecs | `bincode` (`RUSTSEC-2025-0141`) in `meta:stats` und `fw:` | `CTM2` (28 B) + `CTF2` + ~35-LOC V1-Read-Only-Decoder; `bincode` aus `Cargo.toml` entfernen | **P0** | `WP-04` |
| `MemoryTextIndex` | Update belässt alte Terme; Voll-Klon je Write; `IndexSnapshot`-Felder `pub` | `forward`-Map + `Arc<Vec<Posting>>` + private Felder | **P1** | `WP-05` |
| WAND / Tombstones | `wand.rs:297` `take_while(b != b'0')`-Bug + LSM-Scans pro BM25-Query (`R-02a`) | In-RAM `TombstoneSet` (`RwLock<BTreeSet<DocId>>`), 0 LSM-Scans in `wand.rs` | **P0** | `WP-06` |
| Posting-Write & Cache | $O(\text{df})$ `plb:`-Rewrite pro Insert (`R-02b`); unbegrenzter Resident-Cache & `clear()` bei Rollback (`R-02c`) | `DeltaPostingBuffer` (Schwelle `4_096`) + SIEVE-Cache (`64 MiB` Default) + `TxOverlay` | **P0** | `WP-07` |
| `InvertedIndex` | Resident vor Commit mutiert; `commit_lock` über `.await`; `[]`-Slicing | `TxOverlay`, `CommitGate(tokio::sync::Mutex)`, `meta:analyzer`, `.get(..)` | **P0** | `WP-08` |
| Hygiene & Logging | `#[tracing::instrument]` loggt IDs (`R-7`); `Bm25Scorer`/`BM25MorphIndex` redundant | `skip_all`, `#[deprecated]`, Doku- & `--no-default-features`-Check | **P2** | `WP-09` |

## 2. Disjunkte Arbeitspakete (DAG)

### `WP-01` — Rückbau Erasure/Purge/Scanner (`D-34`, `R0.3`) & Test-Konsolidierung (`R-9`)
1. **Ziel & DEC:** `docs/SPEC.md` §3.2.2, §4 R-9, `DEC-10`, `DEC-19`.
2. **Scope:** Delete `src/erasure.rs`, `src/inverted/scanner.rs`, `src/inverted/purge.rs`, `tests/{text_erasure_conformance.rs, text_scanner_purger_tests.rs, index_purge_proptests.rs, purge_error_injection_tests.rs}`; Modify `Cargo.toml` (`autotests = false`, ≤ 8 Test-Binaries), `src/lib.rs`, `src/inverted.rs`, `src/inverted/tests.rs`. Out-of-Scope: `index_struct.rs`-Interna.
3. **Abhängigkeiten:** Depends on: `–` | Unblocks: `WP-02, WP-03, WP-04`.
4. **Schritte:** Tote Module und Tests entfernen; Re-Exports in `lib.rs` und `inverted.rs` bereinigen; Integrationstests unter `tests/` in maximal 6–8 `[[test]]`-Einträge bündeln.
5. **Gate:** `cargo test -p contextra-text --locked`, `cargo clippy -p contextra-text --all-targets -- -D warnings`.

### `WP-02` — Feature-Hygiene (`DEC-02`), `docid-128` Codec (`R-02d`) & ID-Safety (`DEC-03`)
1. **Ziel & DEC:** `docs/SPEC.md` §7.4 `R-02d`, `DEC-02`, `DEC-03`.
2. **Scope:** Modify `Cargo.toml` (Features `serde`/`tracing`/`experimental` raus, `docid-128 = ["contextra-types?/docid-128"]`), `src/types.rs` (`raw_from_key`), `src/bm25.rs` (`#[cfg(feature = "bm25f")]`), `src/posting_list.rs` (`encode_compact`/`decode_compact` 128-Bit-Varint/LE16).
3. **Abhängigkeiten:** Depends on: `WP-01` | Unblocks: `WP-05, WP-06, WP-07`.
4. **Schritte:** 128-Bit-DocId-Encoding ohne `as u64` in `posting_list.rs:219`; fail-closed `raw_from_key`; `bm25f` hinter `cfg`.
5. **Gate:** `cargo test -p contextra-text --features docid-128 --locked`, `cargo test -p contextra-text --all-features --locked`.

### `WP-03` — `normalize.rs` (`DEC-21`), `compound_splitter` (`R-02d`) & `text_bench`
1. **Ziel & DEC:** `docs/SPEC.md` §7.4 `R-02d`, `DEC-15`, `DEC-18`.
2. **Scope:** Create `src/normalize.rs`; Modify `src/domain/*`, `src/morphology.rs`, `src/morphology/compound_splitter.rs`, `benches/text_bench.rs`.
3. **Abhängigkeiten:** Depends on: `WP-01` | Unblocks: `WP-08`.
4. **Schritte:** `normalize_umlauts` + Stoppwörter nach `normalize.rs`; `compound_splitter.rs:234` `min_component_len`-Check für jede Teilkomponente; ≥ 500-Komposita-Golden-Test; `text_bench` mit rein deutschem / rein englischem Korpus.
5. **Gate:** `cargo test -p contextra-text --locked`, `cargo bench -p contextra-text --no-run`.

### `WP-04` — Binär-Codecs `CTM2`/`CTF2` + V1-Fallback (`R-7`, `R1.3`)
1. **Ziel & DEC:** `docs/SPEC.md` §4 R-7, §9 `R1.3`, `DEC-14`.
2. **Scope:** Create `src/inverted/codecs.rs`; Modify `Cargo.toml` (`bincode` entfernen), `src/inverted.rs`, `src/inverted/types.rs`.
3. **Abhängigkeiten:** Depends on: `WP-01` | Unblocks: `WP-06, WP-07`.
4. **Schritte:** `CTM2` (28 B) und `CTF2` Encoder/Decoder + ~35-LOC V1-Read-Only-Decoder (ohne `bincode`); goldene V1- und V2-Fixtures testen.
5. **Gate:** `cargo test -p contextra-text --locked`, `rg -n "bincode" crates/contextra-text` = 0 Treffer.

### `WP-05` — `MemoryTextIndex` Update/Snapshot-Fix (`DEC-04`, `DEC-05`)
1. **Ziel & DEC:** `DEC-04`, `DEC-05`, `DEC-16`.
2. **Scope:** Modify `src/memory_index.rs`, `src/error.rs`.
3. **Abhängigkeiten:** Depends on: `WP-02` | Unblocks: `WP-09`.
4. **Schritte:** `forward: BTreeMap<DocKey, Arc<[String]>>` ergänzen, `insert` bereinigt alte Terme, `Arc<Vec<Posting>>` für strukturelles Teilen, `IndexSnapshot`-Felder privat mit Accessoren.
5. **Gate:** `cargo test -p contextra-text --no-default-features --features std --locked`.

### `WP-06` — `inverted/keys.rs`, In-RAM Tombstone-Set (`R-02a`) & `wand.rs`
1. **Ziel & DEC:** `docs/SPEC.md` §7.4 `R-02a`, `DEC-09`, `DEC-11`.
2. **Scope:** Create `src/inverted/keys.rs`, `src/inverted/tombstones.rs`; Modify `src/wand.rs`, `src/inverted.rs`.
3. **Abhängigkeiten:** Depends on: `WP-02, WP-04` | Unblocks: `WP-08`.
4. **Schritte:** `take_while(b != b'0')` in `wand.rs:297` entfernen; `TombstoneSet` (`RwLock<BTreeSet<DocId>>`) mit explizitem Präfix `__txt:{col}:tbs:` laden; `wand.rs` auf 0 LSM-Scans und 0 Set-Clones umstellen.
5. **Gate:** `cargo test -p contextra-text --locked` + Zähl-Mock-Test (`assert_eq!(lsm_scans_in_wand, 0)`).

### `WP-07` — SIEVE-Posting-Cache (`R-02c`) & `DeltaPostingBuffer` (`R-02b`)
1. **Ziel & DEC:** `docs/SPEC.md` §7.4 `R-02b`, `R-02c`, `DEC-12`, `DEC-13`.
2. **Scope:** Create `src/inverted/delta_buffer.rs`; Modify `src/posting_list.rs`, `src/inverted.rs`.
3. **Abhängigkeiten:** Depends on: `WP-02, WP-04` | Unblocks: `WP-08`.
4. **Schritte:** `ResidentPostingIndex` auf SIEVE-Eviction mit `max_bytes` (Default 64 MiB) + exaktem `memory_usage_bytes` + `get_valid`/`fence`/`unfence`/`publish`; `DeltaPostingBuffer` mit Schwelle `4_096` Postings.
5. **Gate:** RAM-Budget-Test (`memory_usage_bytes <= max_bytes`), Insert-Skalierungs-Test `10k vs 1k ≤ 12×`.

### `WP-08` — `InvertedIndex` Staging-Overlay, `CommitGate`, `meta:analyzer` & `compact`
1. **Ziel & DEC:** `DEC-06`, `DEC-07`, `DEC-08`, `DEC-14`, `DEC-15`, `DEC-17`.
2. **Scope:** Modify `src/inverted/index_struct.rs`, `src/tokenizer.rs`, `src/stream.rs`.
3. **Abhängigkeiten:** Depends on: `WP-03, WP-06, WP-07` | Unblocks: `WP-09`.
4. **Schritte:** `TxOverlay` + `CommitGate(tokio::sync::Mutex)` + `CorpusStats` Snapshot + `ensure_stats_loaded()` (lädt Stats, `meta:analyzer`, Tombstones); `upsert_document` schreibt nur `pl:` + Overlay (`DeltaPostingBuffer` nach Commit); `flush()`/`compact()` verschmelzen zu `plb:`; `[]`-Slicing durch `.get(..)` ersetzen.
5. **Gate:** `cargo test -p contextra-text --locked`, `cargo test -p contextra-engine --locked`.

### `WP-09` — Deprecations, `skip_all`-Tracing & Doku-Sync
1. **Ziel & DEC:** `DEC-16`, `DEC-17`, `DEC-19`.
2. **Scope:** Modify `src/lib.rs`, `src/inverted/morph_index.rs`, `crates/contextra-text/*.md`.
3. **Abhängigkeiten:** Depends on: `WP-05, WP-08` | Unblocks: `–`.
4. **Schritte:** `#[tracing::instrument(skip_all)]` auf alle ID-/Query-Funktionen; `#[deprecated]` auf `Bm25Scorer`/`BM25MorphIndex`; `lib.rs`-Kommentar und Markdown-Suite synchronisieren.
5. **Gate:** `cargo fmt --all --check`, `cargo clippy -p contextra-text --all-targets -- -D warnings`, `cargo test -p contextra-text --locked`, `cargo test -p contextra-text --no-default-features --features std --locked`.
