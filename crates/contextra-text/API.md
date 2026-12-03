# API.md — `contextra-text` (Externe Schnittstellen-Spezifikation)

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> Stand: 2026-12-01 · Normative Basis: `docs/SPEC.md` (MSA v3.2, HEAD `7e17f1b58`) · Ring 0 / Klasse A / Reife `beta` (`capabilities.toml`).
> `IST` = statisch im Code verifiziert; `SOLL` = Zielzustand gemäß `docs/SPEC.md` (`F1.2`, `F1.5`, `F3.5`, `R-7`, `R-9`, `D-34` Rev. 6) und `SPEC.md` (`DEC-xx`).

## 1. Verantwortung & Non-Goals
- **Verantwortung:** Textanalyse (Tokenizer, deutsche Morphologie/Kompositazerlegung), BM25/BM25F-Scoring, komprimierte Posting-Listen (`PostingList` V2), Block-Max-WAND, transaktionaler LSM-gestützter Volltextindex (`InvertedIndex`) über `StorageEngine`, `TextErasure`/`TextScanner` (auf `ResolvedScope`), sowie autarker In-Memory-Index (`MemoryTextIndex`).
- **Non-Goals:** Eigene WAL-/fsync-Persistenz (delegiert an `StorageEngine`), Tenant-Keyspace-Auflösung (`contextra-engine`), Hybrid-Fusion/Reranking (`contextra-rank`/`engine`), Vektor-/Graph-Suche, Phrase-/Positionssuche (Postings tragen `tf`, keine Token-Positionen), sowie das veraltete `TextPurger` (`inverted/purge.rs`, entfernt gemäß `D-34` Rev. 6).

## 2. Cargo-Features (`Cargo.toml`)
| Feature | IST (`Cargo.toml`) | SOLL (`docs/SPEC.md` & `DEC-02`) |
| --- | --- | --- |
| `default` | `["std", "types-compat"]` | unverändert |
| `types-compat` | `["dep:contextra-types", "dep:contextra-ports"]` | kanonisches Gate für die Port-Welt (`inverted`, `wand`, `stream`, `Bm25Scorer`) |
| `ports-compat` | `["types-compat"]` | Alias für `types-compat` |
| `docid-128` | `[]` | `["contextra-types?/docid-128"]` (`R-02d`: 128-Bit-Varint/LE16 in `posting_list.rs`) |
| `inspect` | `[]` | Gate für `KeyInspection` / `MemoryTextIndex::inspect_*` |
| `bm25f` | `[]` (ohne `cfg`-Wirkung) | echtes Gate für `BM25F`, `FieldWeight`, `FieldId`, `score_term_bm25f` |
| `std` | `[]` | dokumentiertes No-op |
| `serde`, `tracing`, `experimental` | `[]` (ohne `cfg`-Wirkung) | **entfallen** (0 Workspace-Nutzer; `serde`/`tracing` sind Pflicht-Deps) |

## 3. Exporte (Public Surface)
Workspace-Konsumenten (verifiziert per `rg`): **ENG** = `crates/contextra-engine/src/{collection/mod.rs, adapters/text.rs, lib.rs}` (`InvertedIndex`, `Language`), **RANK** = nur Kommentarverweis in `crates/contextra-rank/src/fusion/topk.rs:21`, **BENCH** = `crates/contextra-bench` (via `text_bench` / `Cargo.toml`). `contextra-db` entfällt nach `D-28`.

### 3.1 Kern-Welt (immer verfügbar, Klasse A, ohne interne Workspace-Deps bei `--no-default-features`)
| Pfad | Signatur | Vor-/Nachbedingung · Fehler | Concurrency | Garantien | Konsument |
| --- | --- | --- | --- | --- | --- |
| `contract::DocKey` | `struct DocKey(pub u128)`; `From<u64>`, `From<u128>` | – | `Copy + Send + Sync + Ord + Hash` | – | – |
| `contract::Epoch` | `struct Epoch(pub u64)` | monotone Sichtbarkeitsmarke | `Copy + Send + Sync` | – | – |
| `contract::{Clock, Rng}` | `trait Clock: Send + Sync { fn now_unix_ms(&self) -> u64 }`; `trait Rng: Send { fn next_u64(&mut self) -> u64 }` | – | wie Bounds | Determinismus (`R-3`) | – |
| `contract::{Error, Result}` | `#[non_exhaustive] enum Error { InvalidInput(&'static str), CapacityExceeded { requested, maximum }, Io(io::Error), StateConflict(&'static str), Corrupt(&'static str) }` | eingefroren; im Crate ungenutzt | `Send + Sync` | – | – |
| `error::{TextError, Result<T>}` | `#[non_exhaustive] enum TextError { InvalidInput(String), Text(String), CapacityExceeded { requested, maximum }, Storage(String), Serialization(String), Io(io::Error), Internal(String) }` | Kern-Welt-Fehler; `From` ⇄ `ContextraError` unter `types-compat` | `Send + Sync` | – | – |
| `traits::{Index<Id, Query: ?Sized>, Maintain}` | `Index`: `insert(&mut self, id, &[u8])`, `remove(&mut self, &id)`, `search(&self, &Query, usize) -> Result<Vec<Self::Hit>>`; `Maintain`: `compact(&mut self)`, `vacuum(&mut self)` | eingefroren; `compact` gibt Tombstone-Postings im RAM frei | Lesen `&self`, Schreiben `&mut self` | – | – |
| `types::{DocId, TextHit, MAX_SEARCH_K}` | `DocId(pub u64)` bzw. `u128` unter `docid-128`; `TextHit { pub doc_id: DocId, pub score: f32 }`; `MAX_SEARCH_K = 10_000` | **SOLL (`DEC-03`):** fail-closed Konvertierung ohne trunkierende `as`-Casts | `Send + Sync` | – | – |
| `memory_index::{MemoryTextIndex, IndexSnapshot, CompactStats, MAX_DOC_BYTES, MAX_DOC_TERMS, MAX_POSTINGS_PER_TERM}` | `new()`, `with_tokenizer(Arc<dyn Tokenizer>)`, `snapshot() -> Arc<IndexSnapshot>`, `current_epoch()`, `impl Index<DocKey, str>`, `impl Index<DocId, str>`, `impl Maintain` | `payload` UTF-8, ≤ `MAX_DOC_BYTES` (10 MiB), ≤ `MAX_DOC_TERMS` (1M), ≤ `MAX_POSTINGS_PER_TERM` (10M); **SOLL (`DEC-04`/`05`):** Update bereinigt alte Terme via `forward`, `IndexSnapshot`-Felder privat | `Send + Sync`; Lesen O(1) `Arc`-Klon unter `RwLock`-Read | RAM-only, deterministisch (Score ↓, `DocId` ↑) | – |
| `memory_index::{KeyInspection, inspect_*}` | nur `#[cfg(feature = "inspect")]` | Rohsicht für Audit-Tests | `Send + Sync` | – | – |
| `bm25::{BM25, BM25_K1, BM25_B, score_term, score_term_with_params}` | `BM25::new(k1, b) -> Result<Self>`; `score_term(&self, tf, doc_len, avg_doc_len, df, n) -> f32` | `k1 ≥ 0`, `b ∈ [0, 1]`, ¬NaN, sonst `InvalidInput` | `Copy`, rein | deterministisch (`f32`) | – |
| `bm25::{BM25F, FieldWeight, FieldId, score_term_bm25f}` | `BM25F::new(k1, Vec<FieldWeight>) -> Result<Self>`; `type FieldId = u32` | **SOLL (`DEC-02`):** hinter `#[cfg(feature = "bm25f")]` | rein | deterministisch | – |
| `tokenizer::{Tokenizer, DefaultTokenizer, GermanMorphTokenizer, tokenize, Analyzer, AnalyzerPipeline, Token, OverflowPolicy, PipelineLimits, NormalizationPolicy, TokenFilter, compile_protected_regex, get_protected_regex}` | `Tokenizer: Send + Sync { fn tokenize(&self, &str) -> Vec<String>; /* SOLL: fn id(&self) -> &str */ }`; `try_new() -> Result<Self>` | deterministische Kleinschreibung + Stoppwortfilter; `try_new` prüft Regex/Wörterbuch | `Send + Sync` | deterministisch | **ENG** indirekt über `Language` |
| `morphology::{GermanCompoundSplitter, MorphologicalTokenizer, PassthroughTokenizer, TokenReductionMetrics, Trie, TrieNode, normalize_umlauts, get_german_stopwords, is_german_stopword}` | `decompose<'a>(&self, &'a str) -> Vec<&'a str>`; `GermanCompoundSplitter::{new, with_min_length, with_dictionary, with_domains, new_with_all_domains, extend_vocabulary, with_max_depth}` | **SOLL (`R-02d`):** `compound_splitter.rs` prüft `min_component_len` für **jede** Teilkomponente | `Send + Sync` | deterministisch (DP, FlatTrie) | – |
| `domain::{DomainVocabulary, LegalDomainVocabulary, MedicalDomainVocabulary}` | `trait DomainVocabulary: Send + Sync` | statische `include_str!`-Daten | `Send + Sync` | – | – |
| `posting_list::{Posting, PostingList, PostingBlockInfo, ResidentPostingIndex, BLOCK_SIZE, POSTING_LIST_V2_MAGIC, DocIdRaw}` | `PostingList::{encode_compact, decode_compact, upsert, remove, blocks, as_slice}`; `BLOCK_SIZE = 64`; `Magic = b"PL\x02\x00"`; `ResidentPostingIndex` | `decode_compact` fail-closed; **SOLL (`R-02d`):** 128-Bit-Varint/LE16 unter `docid-128`; **SOLL (`R-02c`):** SIEVE-Eviction mit `max_bytes` (Default 64 MiB/Collection) + exaktes `memory_usage_bytes` | `Send + Sync`, `Clone` | **Persistenzformat** `plb:` | – |

### 3.2 Port-Welt (`#[cfg(feature = "types-compat")]`, Default aktiv)
| Pfad | Signatur | Vor-/Nachbedingung · Fehler | Concurrency | Durability/Determinismus | Konsument |
| --- | --- | --- | --- | --- | --- |
| `inverted::InvertedIndex<S: StorageEngine>` | `new(Arc<S>, &str)`, `new_with_language(Arc<S>, &str, Language)`, `try_new_with_language(...) -> Result<Self>` (SOLL), `with_tokenizer(self, Arc<dyn Tokenizer>)`, `load_stats(&self)`, `upsert_document(&self, TxId, DocId, &str)`, `delete_document(&self, TxId, DocId)`, `search_bm25(&self, &str, usize, Option<u64>)`, `scope_keys_for(&self, DocId)`, `rewrite_posting_lists`, `compact_terms`, `resolve_tombstones`, `impl TextIndex` | `text/query.len() ≤ MAX_TEXT_BYTES` (10 MiB); `k` auf `MAX_SEARCH_K` (1000) geklemmt; **SOLL (`R-02a`):** In-RAM Tombstone-Set (`0` LSM-Scans in `wand.rs`); **SOLL (`R-02b`):** `DeltaPostingBuffer` ($O(1)$ Insert, Batch-Merge zu `plb:` ab `≥ 4_096` Postings / `flush` / `compact`); **SOLL (`R-02c`):** Staging-Buffer bis `commit(tx)` | `Clone` teilt Zustand per `Arc`; `Send + Sync + 'static`; Lock-Hierarchie `SPEC.md §5` (nie über `.await` außer `CommitGate`) | Dauerhaft erst nach `StorageEngine::commit(tx)`; deterministisch (Score ↓, `DocId` ↑) | **ENG** (`collection/mod.rs`, `transaction/*`, `maintenance.rs`) |
| `inverted::Language` | `enum { English, German, Custom }`; `from_iso(&str) -> Self` | **SOLL (`DEC-14`):** `meta:analyzer` bei erster Tx persistiert | `Send + Sync` | – | **ENG** (`lib.rs` Re-Export!) |
| `inverted::TextIndexMetadata` | `struct { pub total_docs: u64, pub total_terms: u64, pub sum_doc_lens: u64 }` (SOLL `CTM2`, 28 B) | **SOLL (`R-7`):** binärer LE-Codec `CTM2` statt `bincode` (+ V1-Read-Only-Fallback) | `Send + Sync` | **Persistenzformat** `meta:stats` | – |
| `wand::{block_max_wand_search, WandSearchResult, BoundedTopK}` | `block_max_wand_search(...) -> Result<WandSearchResult>`; `BoundedTopK` | **SOLL (`R-02a`):** prüft In-RAM Tombstone-Set ohne LSM-Scan; **SOLL:** Sichtbarkeit auf `pub(crate)` (nur Tests/`inspect`) | `Send` Future | deterministisch | – |
| `stream::{Bm25CandidateStream<'a, S>, DEFAULT_STREAM_BATCH_SIZE}` | `new(&InvertedIndex, impl Into<String>, Option<u64>)`, `next_batch()`, `next_doc()` | geometrische Nachladung bis `MAX_SEARCH_K` (1000); `max_seq` fixiert Snapshot | `&mut self` | deterministisch | – |
| `Bm25Scorer<S>`, `inverted::BM25MorphIndex<S>` | `#[deprecated]` Delegationen an `InvertedIndex` | Rückbau-Kandidaten (`DEC-16`) | wie `InvertedIndex` | – | – |
| `erasure::TextErasure*`, `inverted::TextScanner*` | **SOLL (`D-34` Rev. 6, `F1.2`):** bleiben erhalten & werden in `LayerRegistry` verdrahtet (Umstellung auf `CTM2`/`CTF2` in `F1.5`); nur `inverted::{TextPurger*, PurgeReport}` entfallen | `ErasureLayer` + `LayerScanner` | `Send + Sync` | – | **ENG** |

## 4. Importe (Externe Abhängigkeiten) & getroffene Annahmen
### 4.1 Workspace-Crates (nur unter `types-compat`)
| Symbol | Zweck | Annahmen dieses Crates |
| --- | --- | --- |
| `contextra_ports::StorageEngine` | Persistenz von `meta:stats`, `meta:analyzer`, `dl:`, `fw:`, `pl:`, `plb:`, `tbs:` | `put`/`delete(tx, …)` bis `commit(tx)` für fremde Leser unsichtbar; `get_at_seq`/`scan_prefix_at` liefern MVCC-Sicht bei `seq`; `commit(tx)` ist WAL-first-dauerhaft; `rollback_to_tx` verwirft alle `tx ≥ id`. |
| `contextra_ports::{TextIndex, TextIndexStats}` | Port-Trait + Statistik (`num_documents`, `num_tokens`, `memory_usage_bytes`) | `memory_usage_bytes` liefert exakte Byte-Zählung des SIEVE-Caches (`R-02c`). |
| `contextra_types::{ContextraError, DocId, Result, ScoredDocument, TxId, Seq, MAX_SEARCH_K}` | Port-/Fehler-/ID-Typen | `ContextraError` ≤ 24 B (`R-6`); `DocId` 64 Bit (128 Bit mit `docid-128`); `MAX_SEARCH_K = 1_000`. |

### 4.2 Dritt-Crates
- `bytes`, `itoa`, `regex`, `unicode-segmentation`, `serde`/`serde_json`, `thiserror`, `parking_lot`, `tracing`, `tokio`, `blake3`, `futures`.
- **`bincode` (`RUSTSEC-2025-0141`):** **Wird in `F1.5` (`R-7`) vollständig entfernt** und durch handgeschriebene Little-Endian-Codecs (`CTM2` 28 B, `CTF2`) + V1-Read-Only-Decoder ersetzt.

## 5. Stabilitäts- & Breaking-Change-Regeln
| Klasse | Symbole / Formate | Regel |
| --- | --- | --- |
| **Engine-kritisch** | `InvertedIndex::{new_with_language, upsert_document, delete_document, search_bm25, load_stats, scope_keys_for, commit/rollback}`, `Language` | Signatur-/Semantikänderung nur gemeinsam mit `contextra-engine`-PR und `cargo test -p contextra-engine --locked`. |
| **Persistenzformate (`R-7`, Regel 3)** | `PostingList` V2 (`PL\x02\0`), `TextIndexMetadata` (`CTM2` 28 B), Forward-Index `fw:{doc_id}` (`CTF2`), `meta:analyzer`, Key-Präfixe `__txt:{esc(ns)}:` | Jede Änderung erfordert Migration, goldene Fixtures (inkl. V1-Bestandsdaten) und Abwärtskompatibilitätstest. |
| **Eingefroren** | `contract::*`, `traits::{Index, Maintain}`, `TextError` (`#[non_exhaustive]`) | Keine Breaking Changes ohne Erratum. |
| **Entfernung (`F1.2`, `F1.5`)** | `inverted/purge.rs` (`TextPurger`), `bincode`-Dep | Entfernung gemäß `docs/SPEC.md` §3.2.2 & §4 R-7. `erasure.rs` (`TextErasure`) und `inverted/scanner.rs` **bleiben** (`D-34` Rev. 6 / `E-34`). |
