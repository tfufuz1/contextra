# SPEC.md — `contextra-text` (Interne Schnittstellen- & Design-Spezifikation)

> Stand: 2026-12-01 · Basis: `docs/SPEC.md` (MSA v3.2, HEAD `7e17f1b58`) · Ring 0 / Klasse A / `beta`.
> Rangfolge bei Widerspruch: `docs/SPEC.md` → `docs/ENTSCHEIDUNGEN.md` → `capabilities.toml` → Code am HEAD → diese Datei → `API.md`/`PLAN.md`.

## 1. Architektur-Entscheidungen (`DEC-xx`, final gemäß MSA v3.2)

- **DEC-01 Schicht-/Feature-Topologie:** Kern-Welt (`contract`, `error`, `traits`, `types`, `bm25`, `tokenizer`, `morphology`, `domain`, `normalize`, `posting_list`, `memory_index`) kompiliert ohne `contextra_*`-Import (`--no-default-features --features std`). Port-Welt (`inverted`, `wand`, `stream`, `Bm25Scorer`) liegt strikt hinter `#[cfg(feature = "types-compat")]` (`ports-compat` als Alias).
- **DEC-02 Feature-Hygiene:** `bm25f` schaltet `BM25F`/`FieldWeight`/`FieldId`/`score_term_bm25f`; `docid-128 = ["contextra-types?/docid-128"]`; tote Features `serde`, `tracing`, `experimental` werden entfernt (`std` bleibt dokumentiertes No-op).
- **DEC-03 ID-Konvertierung & `docid-128` (`R-02d`):** Kanonischer Helfer `types::raw_from_key(DocKey) -> Result<DocIdRaw, TextError>` (kein trunkierender `as`-Cast). `posting_list.rs:219` kodiert `DocId` unter `docid-128` als 128-Bit-Varint/LE16 ohne `as u64`-Truncation. `df`/`N` werden via `u32::try_from` fail-closed geprüft.
- **DEC-04 `MemoryTextIndex`-Update/Remove-Semantik:** `IndexSnapshot` hält `forward: BTreeMap<DocKey, Arc<[String]>>`; `insert` entfernt alte Terme (`alte \ neue`), `remove` setzt Tombstone, `compact` bereinigt über `forward`.
- **DEC-05 `MemoryTextIndex`-Snapshotstruktur:** Strukturelles Teilen (`BTreeMap<String, Arc<Vec<Posting>>>`), inkrementelle Zähler (`active_docs`, `total_len`), private `IndexSnapshot`-Felder mit Accessoren.
- **DEC-06 Staging-Overlay statt Resident-Mutation:** `InvertedIndex` führt je `TxId` ein `TxOverlay` (`docs`, `term_deltas`, `stats`). `upsert_document` / `delete_document` mutieren weder `resident_index` noch `tombstones` noch `stats` vor `commit(tx)`. `rollback(tx)` verwirft nur das Overlay in $O(1)$ (`rollback_to_tx(id)` verwirft alle `tx ≥ id`), ohne `resident_index.clear()` aufzurufen (`R-02c`).
- **DEC-07 Snapshot-Lesepfad & Dirty-Fence:** `ResidentPostingIndex` speichert `(Arc<PostingList>, published_seq: u64, fenced: bool)`. `get_valid(term, max_seq)` liefert `Some` nur bei `¬fenced ∧ (max_seq.is_none() || max_seq >= Some(published_seq))`. Historische Lesungen (`max_seq < published_seq`) lesen via `storage.get_at_seq(plb, seq)` und schreiben nicht in den Cache.
- **DEC-08 CommitGate, Stats-Atomik & Lazy-Load:** `CommitGate(tokio::sync::Mutex<()>)` ersetzt `commit_lock: parking_lot::Mutex<()>` (darf über `.await` gehalten werden). `CorpusStats` liegt als `RwLock<Arc<CorpusStats>>` vor; `ensure_stats_loaded()` (`tokio::sync::OnceCell`) lädt `meta:stats`, `meta:analyzer` und die aktiven Tombstones (`__txt:{col}:tbs:`) einmalig bei Re-Open.
- **DEC-09 Namespace-/Schlüsselisolation & `'0'`-Bug (`R-02a`):** Präfix `__txt:{esc(ns)}:` (`%` → `%25`, `:` → `%3A`), Terme im Schlüssel mit `enc(term)`. Der fehlerhafte `take_while(|&b| b != b'0')` in `wand.rs:297` entfällt; alle Key-Builder/Parser liegen zentral in `inverted/keys.rs`.
- **DEC-10 Schlanker Löschkern (`D-34` Rev. 6, `R0.3a`):** `TextErasure` (`erasure.rs`) und `TextScanner` (`inverted/scanner.rs`) bleiben als `ErasureLayer`/`LayerScanner` erhalten und werden in `LayerRegistry` verdrahtet (Umstellung von `bincode` auf `CTM2`/`CTF2` in `R1.3`). Entfernt wird nur das `#[deprecated]`-Modul `inverted/purge.rs` (`TextPurger`). Reguläre Löschung erfolgt über `delete_document(tx, doc_id)` (Tombstones `tbs:` + In-RAM Tombstone-Set) sowie `compact()`.
- **DEC-11 In-RAM Tombstone-Set (`R-02a`):** `InvertedIndex` hält `tombstones: RwLock<BTreeSet<DocId>>`, das beim Öffnen einmalig mit explizitem Präfix `__txt:{col}:tbs:` geladen und bei `commit`/`compact` synchron gepflegt wird. `wand.rs` führt **0 LSM-Scans** pro BM25-Query aus und klont das Set im `search_bm25`-Pfad nicht.
- **DEC-12 `DeltaPostingBuffer` ($O(1)$ Insert, `R-02b`):** `upsert_document` schreibt pro Term nur den Einzel-Eintrag `pl:{col}:{term}:{doc_id_be}` ins LSM (O(1) statt $O(\text{df})$ Rewrite von `plb:`) und hängt das Posting nach `commit()` an `DeltaPostingBuffer` im RAM an. Erst ab `>= 4_096` gepufferten Postings pro Collection oder bei `flush()`/`compact()` werden betroffene Terme gebatcht zu `plb:{col}:{term}` (V2 Delta-Varint + Block-Max) verschmolzen.
- **DEC-13 SIEVE-Posting-Cache mit Byte-Budget (`R-02c`):** `ResidentPostingIndex` nutzt SIEVE-Eviction mit `max_bytes: usize` (Default **64 MiB** je Collection) und exakter `memory_usage_bytes`-Zählung (inkl. `PostingList`-Heap-Größe).
- **DEC-14 Binär-Codecs statt `bincode` (`R-7`, `R1.3`):**
  1. `TextIndexMetadata` (`meta:stats`): `magic b"CTM2" | total_docs:u64le | total_terms:u64le | sum_doc_lens:u64le` (**28 B**).
  2. Forward-Index (`fw:{doc_id}`): `magic b"CTF2" | count:u32le | [len:u32le | utf8]*`.
  3. Interner Read-Only-Decoder (~35 LOC) liest bestehende V1-`bincode`-Daten ohne Magic-Header für abwärtskompatible Migration (`AGENT.md` Regel 3). `bincode`-Dependency entfällt komplett.
- **DEC-15 Analyzer-Identität & Morphologie (`R-02d`):** `Tokenizer` erhält `fn id(&self) -> &str` (`default/1`, `german-morph/1`). `meta:analyzer` wird bei erster Tx persistiert und bei `ensure_stats_loaded` geprüft. `compound_splitter.rs:234` prüft `min_component_len` für **jede** Teilkomponente (abgesichert durch ≥ 500-Komposita-Golden-Test). `text_bench` nutzt deutschen Text für die deutsche und englischen Text für die englische Pipeline.
- **DEC-16 Fehler-, Limit- & Deprecation-Modell:** Kern-Welt nutzt `TextError` (`LOCAL_MAX_SEARCH_K = 10_000`), Port-Welt `ContextraError` (`MAX_SEARCH_K = 1_000`). `Bm25Scorer` und `BM25MorphIndex` bleiben `#[deprecated]`.
- **DEC-17 Logging & Zero-Panic (`R-1`, `R-7`):** `#[tracing::instrument(skip_all)]` ohne ID-/Query-/Term-Felder; jedes Produktiv-Slicing (`&x[..]`, `x[i]`) wird durch `.get(..)` ersetzt.
- **DEC-18 Modulzyklus `domain ⇄ morphology`:** `normalize_umlauts` und Stoppwörter wandern in Blattmodul `src/normalize.rs`; `morphology` re-exportiert für API-Stabilität.
- **DEC-19 Test-Konsolidierung (`R-9`):** `Cargo.toml` setzt `autotests = false` und bündelt die ~26 Integrationstest-Dateien auf ≤ 8 Test-Binaries.

## 2. Modul- & Abhängigkeitsgraph (SOLL)

```text
Kern-Welt (ohne contextra_*):
  contract, error, types, normalize (Blatt)
  traits ── error
  bm25 ── error
  domain ── normalize
  morphology ── domain, normalize
  tokenizer ── error, morphology, normalize
  posting_list ── error, types
  memory_index ── bm25, contract, error, posting_list, tokenizer, traits, types

──────────────────────── cfg(feature = "types-compat") ────────────────────────
  inverted/keys (Blatt: Key-Builder & enc/dec)
  inverted/types (Blatt: TextIndexMetadata)
  inverted/codecs ── types (CTM2/CTF2 + V1-Read-Only-Decoder)
  inverted/tombstones ── types (In-RAM Tombstone-Set)
  inverted/delta_buffer ── posting_list, types (DeltaPostingBuffer, Schwellwert 4096)
  wand ── bm25, posting_list, inverted/tombstones
  inverted/index_struct ── keys, codecs, tombstones, delta_buffer, posting_list, tokenizer, wand, bm25
  stream ── inverted/index_struct
```

**Verbotene Abhängigkeiten:**
1. Kern-Welt → `contextra_*` oder `inverted` / `wand` / `stream`.
2. `wand` → `inverted::index_struct` (bekommt Storage/Tombstones/Resident über Parameter/Traits).
3. `domain` → `morphology` (Zyklus verboten).
4. `inverted/purge.rs` (`TextPurger`, vollständig entfernt, `D-34` Rev. 6).
5. `unsafe` in jedem Modul (`#![forbid(unsafe_code)]`).

## 3. Daten-Ownership & Zustandsmaschinen

### 3.1 Schlüsselraum (`__txt:{esc(ns)}:`)
| Schlüssel | Wert-Format | Eigentümer | Lebenszyklus |
| --- | --- | --- | --- |
| `meta:stats` | `CTM2` (28 B LE, V1-Fallback lesbar) | `commit` | korpusweit |
| `meta:analyzer` | `language_u8 | tokenizer_id` | erste Tx / `ensure_stats_loaded` | korpusweit |
| `dl:{doc}` | `u32` LE (Doc-Länge) | `upsert` / `delete` | pro Doc |
| `fw:{doc}` | `CTF2` (`count:u32le \| [len:u32le \| utf8]*`, V1-Fallback lesbar) | `upsert` / `delete` | pro Doc |
| `pl:{enc(term)}:{doc_id_be}` | `u32` LE (`tf`) + `u32` LE (`doc_len`) | `upsert` ($O(1)$ Insert, `R-02b`) | bis Merge in `plb:` |
| `plb:{enc(term)}` | `PostingList` V2 (`PL\x02\0`, Block-Max à 64) | `DeltaPostingBuffer`-Flush / `compact_terms` | pro Term |
| `tbs:{doc}:{enc(term)}` | leer | `delete` | bis `resolve_tombstones` / `compact` |

### 3.2 `InvertedIndex`-Transaktions-Zustandsmaschine
```text
Idle ──upsert/delete(tx)──▶ Staged(tx)
  [TxOverlay im RAM + storage.put(dl:, fw:, pl:, tbs:); resident/tombstones/delta_buffer unberührt]
Staged(tx) ──commit(tx)──▶ Committing [CommitGate gehalten]
  ├─ fence(touched) → meta:stats put → storage.commit(tx)
  ├─ Ok  ──▶ Published [DeltaPostingBuffer.push, Tombstones update, Stats-Swap, resident.publish(seq)]
  │          └─ falls delta_buffer.len() >= 4_096: Batch-Merge in plb:{term}
  └─ Err ──▶ Failed [unfence, Overlay bleibt für rollback(tx); RAM unverändert]
Staged | Failed ──rollback(tx)──▶ Idle [Overlay drop; storage.rollback; resident unberührt]
```

## 4. Concurrency-, Lock- & Durability-Modell
- **Lock-Hierarchie (streng aufsteigend, kein `.await` unter L1–L3):**
  1. `L0 CommitGate` (`tokio::sync::Mutex<()>`) — serialisiert Commits, `flush()` und `compact()` (einziger Lock, der über `.await` gehalten werden darf).
  2. `L1 staged` (`parking_lot::Mutex<BTreeMap<TxId, Arc<TxOverlay>>>`) — kurz halten zum Klonen des `Arc`.
  3. `L2 resident` (`parking_lot::RwLock<SievePostingCache>`) — 64-MiB-SIEVE-Cache (`R-02c`).
  4. `L3` Blätter (`tombstones: RwLock<BTreeSet<DocId>>`, `delta_buffer: Mutex<DeltaPostingBuffer>`, `stats: RwLock<Arc<CorpusStats>>`).
- **Durability:** `contextra-text` ruft kein `fsync`; Dauerhaftigkeit wird ausschließlich über `StorageEngine::commit(tx)` garantiert.
- **Determinismus (`R-3`):** Treffer sortiert nach `score.total_cmp` absteigend, Tie-Break `DocId` aufsteigend; Summationsreihenfolge über Query-Terme deterministisch.

## 5. Interne Schnittstellen-Tabelle (SOLL)
| Komponente | Datei | Interne Funktion / Signatur | Invarianten | Aufrufer |
| --- | --- | --- | --- | --- |
| Key-Codec | `inverted/keys.rs` | `enc_term`, `dec_term`, `key_stats`, `key_doc_len`, `key_forward`, `key_posting_delta`, `key_posting_batch`, `key_tombstone` | Präfixfreiheit (`%`/` :` escaped) | `index_struct`, `wand` |
| Binär-Codecs | `inverted/codecs.rs` | `encode_meta_ctm2`, `decode_meta_v1_or_ctm2`, `encode_fw_ctf2`, `decode_fw_v1_or_ctf2` | 0 `bincode`, V1 read-only | `index_struct` |
| Tombstone-Set | `inverted/tombstones.rs` | `TombstoneSet::{contains, insert_batch, remove_batch, load_from_storage}` | 0 LSM-Scans in WAND (`R-02a`) | `index_struct`, `wand` |
| Delta-Buffer | `inverted/delta_buffer.rs` | `DeltaPostingBuffer::{push, should_flush, drain_terms}` | Schwelle `4_096` (`R-02b`) | `index_struct` |
| SIEVE-Cache | `posting_list.rs` | `ResidentPostingIndex::{get_valid, fence, unfence, publish, memory_usage_bytes}` | `memory_usage_bytes <= max_bytes` (64 MiB) | `index_struct`, `wand` |
| WAND | `wand.rs` | `block_max_wand_search(...) -> Result<WandSearchResult>` | 0 LSM-Scans; `DocId` 128-Bit-safe | `index_struct::search_bm25_at` |
