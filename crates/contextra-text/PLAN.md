# PLAN.md — `contextra-text` (Implementierungs- & Optimierungsspezifikation)

> **Rev. 8 (2026-12-03):** Paket-IDs auf Phasen `F0`–`F4` umgestellt (Zuordnung der Alt-IDs `R0.1`…`R4.1`: Ende von [`TASKS.md`](/TASKS.md)); Verweise auf `docs/SPEC.md` folgen MSA v4.0.

> **Stand:** 2026-12-02 · **Basis:** `HEAD b792f7f32` (Detail-Analyse `7c4f50b80`)
> **Normative Rangfolge (`docs/SPEC.md` §2):**
> 1. `docs/SPEC.md` (MSA v3.2 – Final, inkl. Erratum `E-34`, §1 P2, §3.1, §3.2, §4 `R-1`..`R-9`, §5, §7.4, §8.3, §9)
> 2. `docs/ENTSCHEIDUNGEN.md` (Rev. 6, `D-01`..`D-37`)
> 3. `capabilities.toml` (`crates.contextra-text`: Ring 0 / Klasse A, `unsafe_island = false`, `may_depend_on = ['contextra-ports', 'contextra-types']`)
> 4. Verifizierter Codebestand in `crates/contextra-text/` am `HEAD b792f7f32`
> 5. **Zerlegte Befund- & Stabilisierungsquellen (Rang 5, bei Widerspruch gewinnt `docs/SPEC.md` MSA v3.2):** `docs/contextra-fehlerinventar-und-implementierungsspezifikation.md` (`P-07`, `G-01`, `G-03`, `G-04`, `M-07`), `docs/contextra-audit-und-stabilisierungsplan-2026-12-01.md` (`P-05`, `WP-15`)
> **Zugeordnete Workspace-Phasen (`TASKS.md`):** `F0.5` · `F1.2` · `F1.5` · `F3.5` (`R-02a/b/c/d`)
> **Begleitdokumente:** [`SPEC.md`](SPEC.md) · [`API.md`](API.md) · [`AGENTS.md`](AGENTS.md) · [`STATUS.md`](STATUS.md)

---

### Quellen- & Befund-Traceability (`SPEC.md` · `Fehlerinventar` · `Audit-Plan`)
| Quelle & ID | Befund / Vorgabe für `contextra-text` | Ziel-WP | `TASKS.md` |
| --- | --- | --- | --- |
| Fehlerinventar `G-01` · `SPEC` §4 `R-9` | `autotests = false` (`Cargo.toml:8`, `[[test]] = 1` `integration.rs` ab `faa991a9d` umgesetzt); `cargo fmt`, tote Features & `docid-128`-Forwarding bereinigen | `WP-01` | `F0.5` |
| Fehlerinventar `M-07` · `SPEC` §3.2 #2, §5, `D-34` Rev. 6 (`E-34`) | `inverted/purge.rs` (`TextPurger`) entfernen; `erasure.rs` (`TextErasure`) & `inverted/scanner.rs` (`TextScanner`) härten & für `LayerRegistry` verdrahten | `WP-02` | `F1.2` |
| Fehlerinventar `G-03` · `SPEC` §4 `R-7` | `bincode` komplett entfernen (`CTM2` 28 B & `CTF2` LE-Codecs + 0.1.0-Format-Cut-Rebuild) | `WP-03` | `F1.5` |
| Fehlerinventar `P-07`, `G-04` · Audit `P-05`, `WP-15` · `SPEC` §7.4, §8.3 | `docid-128` (`posting_list.rs:219`); `compound_splitter.rs:234` + ≥ 500-Komposita-Golden-Test + 0-Alloc + `text_bench` EN/DE; In-RAM Tombstone-Set (`0` LSM-Scans & Fix `'0'`-Bug in `wand.rs`); `DeltaPostingBuffer` ($O(1)$ Insert); 64-MiB-SIEVE-Cache & `TxOverlay`-Staging; `0` Prod-Panics | `WP-04`–`WP-09` | `F3.5` |

---

## §1 Baseline & Evidenz (am `HEAD b792f7f32`, Detail-Analyse `7c4f50b80`)

*(Hinweis zum Fortschritt seit `7c4f50b80`: Commit `faa991a9d` hat `Cargo.toml:8` auf `autotests = false` gestellt und `tests/integration.rs` gebündelt; `fmt`, Feature-Cleanup (`WP-01`) sowie `WP-02`–`WP-09` bleiben offen.)*

Alle Befunde wurden statisch am `HEAD 7c4f50b80` über `rg`, `read_file` und `cargo fmt -p contextra-text -- --check` verifiziert:

1. **Workspace-Hygiene, Build- & Test-Struktur (`F0.5`, `R-9`, `G-01`):**
   - `crates/contextra-text/tests/` enthält **28** separate Integrationstest-Dateien (`alloc_profiler.rs`, `audit_inspection.rs`, `bm25_*.rs`, `concurrent_metadata.rs`, `docid_128_tombstone_resolution.rs`, `domain_*.rs`, `fault_injection_limits_test.rs`, `index_purge_proptests.rs`, `pipeline_*.rs`, `posting_roundtrip_tests.rs`, `proptest_bm25_invariants.rs`, `purge_error_injection_tests.rs`, `rca_investigation.rs`, `snapshot_*.rs`, `text_erasure_conformance.rs`, `text_scanner_purger_tests.rs`, `text_search_at_wrappers.rs`, `tombstone_*.rs`, `wand_*.rs`, `write_amplification.rs`) ohne `autotests = false` in `Cargo.toml`.
   - `cargo fmt -p contextra-text -- --check` schlägt fehl (Format-Drift u. a. in `src/erasure.rs:3`, `src/inverted/scanner.rs`, `src/inverted.rs:37`, `src/lib.rs:67-75`, `src/morphology/compound_splitter.rs:386`, `src/inverted/tests/search_tests.rs:90`, `tests/wand_tie_break_threshold.rs:184,262`).
   - `Cargo.toml:19-26`: Tote Features `serde = []`, `tracing = []`, `experimental = []` ohne `#[cfg]`-Wirkung; `docid-128 = []` leitet nicht an `contextra-types?/docid-128` weiter; `BM25F`/`FieldWeight`/`FieldId`/`score_term_bm25f` (`src/bm25.rs:137-222`) sind nicht durch `#[cfg(feature = "bm25f")]` gegated.
2. **Löschkette (`E-34`, `D-34` Rev. 6, `F1.2`):**
   - `src/inverted/purge.rs:1-497` (`TextPurger`, `PurgeReport`, `text_purger`, `#[deprecated]`, `futures::executor::block_on`, `bincode`) ist ein überflüssiger Alt-Purger und wird in `src/inverted.rs:29,38` sowie `src/lib.rs:71-72` re-exportiert.
   - `src/erasure.rs:36-294` (`TextErasure`) und `src/inverted/scanner.rs:87-348` (`TextScanner`) sind vorhanden, werden in `contextra-engine/src/contextra_impl/lifecycle.rs:131` (`LayerRegistry::default()`) aber noch nicht registriert. `tests/text_erasure_conformance.rs:1-16` prüft nur `TextErasureConfig::default()` und `!contains("block_on")`. Zudem überschreibt `erasure.rs:95` bei `on_gate` den `scanner.set_erasure_scope(...)` nur mit `self.docs_for(scope)` statt der akkumulierten `next`-Menge (`erasure.rs:89-94`), und `erasure.rs`/`scanner.rs` verwenden Slice-Indexierung (`&key[prefix.len()..]`) sowie `std::sync::RwLock`.
3. **Supply Chain & `bincode`-Persistenz (`R-7`, `F1.5`):**
   - `Cargo.toml:35` bindet `bincode = { workspace = true }` (`RUSTSEC-2025-0141`) ein.
   - Produktive `bincode`-Nutzung an exakt vier Modulbereichen:
     - `src/inverted/index_struct.rs:144,633,784` (`meta:stats` / `TextIndexMetadata`) und `:348,368,477,535` (`fw:{doc_id}` Forward-Index),
     - `src/erasure.rs:129,260,270` (`fw:{doc_id}` und `meta:stats`),
     - `src/posting_list.rs:300-303` (`PostingList::decode_compact` Legacy-V1-`bincode`-Fallback),
     - `src/inverted/purge.rs:187,392` (entfällt bereits mit `F1.2`) sowie Tests (`src/posting_list.rs:571-582`, `src/inverted/tests/tx_tests.rs:318-329`, `src/inverted/tests/search_tests.rs:183,199,214`).
   - `TextIndexMetadata` (`src/inverted/types.rs:38-46`) speichert noch `{ total_docs, total_tokens, avg_doc_len_x1000 }` per `bincode` statt `CTM2` (28 B mit exaktem `sum_doc_lens`).
4. **WAND & Tombstones (`R-02a`):**
   - `src/wand.rs:295-302`: `tombstone_key_helper(DocId::new(0), "").into_iter().take_while(|&b| b != b'0')` schneidet jede Collection/Namespace mit Zeichen `'0'` (z. B. `col_0`, `tenant_10`) ab und führt pro Query einen globalen LSM-Scan `storage.scan_prefix_at(&tbs_global_prefix, seq)` (`wand.rs:299`) aus.
   - `src/wand.rs:340`: Führt bei Cache-Miss `storage.scan_prefix_at(&prefix, u64::MAX)` aus (verletzt Snapshot-Isolation `P3` sowie `0`-LSM-Scan-Ziel).
   - `src/inverted/index_struct.rs:700` klont `erased_docs` (`Arc`), ein zentrales In-RAM-Tombstone-Set für `tbs:` fehlt.
5. **Write-Skalierung, Posting-Cache & Staging (`R-02b`, `R-02c`):**
   - `src/inverted/index_struct.rs:382-394`: `upsert_document` lädt pro Term `ensure_term_loaded(term)`, mutiert `resident_index` **vor Commit** (Dirty Read!), re-kodiert die gesamte `PostingList` und schreibt `plb:{term}` sofort ($O(\text{df})$ Write-Amplifikation pro Insert → $O(N^2)$ über ein Dokument-Batch).
   - `src/posting_list.rs:358-430`: `ResidentPostingIndex` ist ein unbegrenztes `RwLock<BTreeMap<String, Arc<PostingList>>>` ohne Eviction und ohne Byte-Budget (`stats()` in `index_struct.rs:793` gibt `memory_usage_bytes: 0` zurück).
   - `src/inverted/index_struct.rs:646`: `rollback_stats` ruft `self.resident_index.clear()` auf und löscht damit den kompletten Cache bei jedem Rollback; `commit_lock` (`:30`) ist ein `parking_lot::Mutex<()>`, `staged_stats`/`:28` und `staged_terms`/`:29` nutzen `std::collections::HashMap`.
6. **128-Bit-DocId, Morphologie & Benchmarks (`R-02d`):**
   - `src/posting_list.rs:217-227,258-287`: `encode_compact` castet `let p_doc_raw = p.doc_id as u64;` (`:219`) und trunkiert unter `--features docid-128` (`DocIdRaw = u128`, `:44`) die oberen 64 Bits.
   - `src/morphology/compound_splitter.rs:234`: `if n <= self.min_component_len || n > 128` prüft `min_component_len` nur gegen die Gesamtlänge `n`, während `:278` (`seg_len >= 2`) und `:367` (`seg_norm_len >= 2`) im DP-Pfad hart `>= 2` prüfen. Keine `#[test]`-Sektion in `compound_splitter.rs`; `morphology/tests.rs:566` deckt nur ≥ 50 KMU-Fälle statt ≥ 500 Komposita-Golden-Tests ab; kein 0-Alloc-Nachweis für `decompose`.
   - `benches/text_bench.rs:50-67`: `bench_analyzer_pipeline` füttert `p_en.analyze(...)` (`:62,66`) mit deutschen Texten (`short_text`/`long_text` aus `:50-51`).
7. **Kern-Welt-Hygiene (`memory_index.rs`, `domain`, `types.rs`):**
   - `src/domain/mod.rs:17` importiert `crate::morphology::normalize_umlauts`, während `src/morphology/compound_splitter.rs:5` `crate::domain::*` importiert (Modulzyklus).
   - `src/memory_index.rs:56-69,260,264,271-293`: `IndexSnapshot`-Felder sind `pub`; `insert` dupliziert die gesamte `BTreeMap<String, Vec<Posting>>`, bereinigt alte Terme eines aktualisierten `DocKey` nicht, nutzt `id.0 as DocIdRaw` (`:260`) und `list[pos]` (`:274`).
   - `src/types.rs:70-98`: `From` nutzt trunkierendes `as _` statt fail-closed Konvertierung.

---

## §2 Schwachstellen- & Optimierungsmatrix

| ID | Komponente / Ort | IST-Schwachstelle (verifiziert) | Konkrete Maßnahme & Trade-off | Prio | MSA v3.2 / DEC | WP |
| --- | --- | --- | --- | --- | --- | --- |
| **T-01** | `Cargo.toml`, `tests/` (28 Dateien), `bm25.rs` | Keine Format-Konformität (`cargo fmt` rot); 28 Test-Binaries; tote Features `serde`/`tracing`/`experimental`; `docid-128` nicht geforwarded; `BM25F` un-gegated | `cargo fmt`; `autotests = false` (≤ 7 Binaries, `alloc_profiler` separat); tote Features raus; `docid-128 = ["contextra-types?/docid-128"]`; `#[cfg(feature = "bm25f")]` | **P0** | §4 `R-9`, `F0.5`, `DEC-01/02` | `WP-01` |
| **T-02** | `inverted/purge.rs`, `erasure.rs`, `inverted/scanner.rs` | `TextPurger` (`purge.rs`, `#[deprecated]`, `block_on`, `bincode`) widerspricht `E-34`; `TextErasure`/`TextScanner` unverdrahtet; `on_gate` überschreibt `scanner`-Scope; Slice-`[]` | `inverted/purge.rs` & Purger-Tests entfernen; `TextErasure`/`TextScanner` härten (`next`-Scope an Scanner, `.get(..)` statt `[]`, `parking_lot::RwLock`) & Konformanztests für `LayerRegistry` ergänzen | **P0** | §3.2 #2, §5, `D-34` Rev. 6, `E-34`, `F1.2`, `DEC-10` | `WP-02` |
| **T-03** | `Cargo.toml:35`, `inverted/index_struct.rs`, `erasure.rs`, `posting_list.rs:300` | `bincode` (`RUSTSEC-2025-0141`) für `meta:stats`, `fw:{doc_id}` und `PostingList`-Fallback | Handgeschriebene LE-Codecs `CTM2` (28 B) & `CTF2` in `inverted/codecs.rs`; `FormatIncompatible`/`Serialization` bei fehlendem Magic-Header (0.1.0-Format-Cut-Rebuild); `bincode` komplett entfernen | **P0** | §4 `R-7`, `F1.5`, `DEC-14` | `WP-03` |
| **T-04** | `posting_list.rs:219`, `types.rs:70-98` | `p.doc_id as u64` trunkiert 128-Bit-`DocId`; `From`-Casts mit `as _` | 128-Bit-Varint/LE16-Pfad unter `docid-128` ohne `as u64`; `raw_from_key` + `try_from` fail-closed | **P1** | §7.4 `R-02d`, `DEC-03` | `WP-04` |
| **T-05** | `domain/mod.rs:17`, `compound_splitter.rs:234`, `text_bench.rs:50-67` | `domain ⇄ morphology`-Zyklus; `min_component_len` nur gegen Gesamtlänge geprüft; keine ≥ 500-Komposita/0-Alloc-Tests; `p_en` misst DE-Text | `src/normalize.rs` extrahieren; `min_component_len` je Teilkomponente prüfen; `#[cfg(test)]` + ≥ 500-Komposita-Golden-Test + 0-Alloc-Nachweis; `text_bench` EN/DE trennen | **P1** | §7.4 `R-02d`, `R-02` P1/P2, `DEC-15/18` | `WP-04` |
| **T-06** | `memory_index.rs:56-69,260,264,274` | Update hinterlässt alte Terme; voller `BTreeMap`-Clone pro Insert; `IndexSnapshot`-Felder `pub`; `list[pos]` | `forward: BTreeMap<DocKey, Arc<[String]>>`; strukturelles Teilen (`Arc<Vec<Posting>>`); private Felder + Accessoren; `.get_mut(..)` | **P1** | `DEC-04/05`, `R-1` | `WP-05` |
| **T-07** | `wand.rs:295-302,340`, `index_struct.rs` | `take_while(b != b'0')` zerschneidet Namespaces mit `'0'`; LSM-Tombstone-Scan & `u64::MAX`-Scan pro Query | Zentrales `inverted/keys.rs` (`__txt:{esc(ns)}:`); `TombstoneSet` (`RwLock<BTreeSet<DocId>>`) einmalig beim Öffnen geladen; **0** LSM-Scans und 0 Set-Clones in `wand.rs` | **P0** | §7.4 `R-02a`, `DEC-09/11` | `WP-06` |
| **T-08** | `posting_list.rs:358-430`, `index_struct.rs:382-394,793` | $O(\text{df})$ `plb:`-Rewrite bei jedem `upsert_document`; unbegrenzter RAM-Cache (`memory_usage_bytes: 0`) | `DeltaPostingBuffer` ($O(1)$ Write `pl:{col}:{term}:{doc_id_be}` + Merge ab `>= 4_096` Postings / `flush` / `compact`); `ResidentPostingIndex` mit SIEVE-Eviction & `max_bytes` (64 MiB Default) + exakter Byte-Zählung | **P0** | §1 P2, §7.4 `R-02b/c`, §8.3, `DEC-12/13` | `WP-07` |
| **T-09** | `index_struct.rs:28-30,646`, `tokenizer.rs`, `stream.rs` | Dirty-Reads vor `commit()`; `resident_index.clear()` bei `rollback()`; `commit_lock` ist `parking_lot::Mutex`; `HashMap`; `[]`-Slicing | `TxOverlay`-Staging (keine Dirty-Reads, $O(1)$-Rollback); `CommitGate(tokio::sync::Mutex)`; `OnceCell` `ensure_loaded()`; `meta:analyzer`; `.get(..)` statt `[]`; `BTreeMap` | **P0** | `DEC-06/07/08`, `R-1`, `R-3` | `WP-08` |
| **T-10** | `lib.rs:21,98`, `inverted/morph_index.rs`, `index_struct.rs:315,652,664` | `#[tracing::instrument]` loggt IDs; `Bm25Scorer`/`BM25MorphIndex` redundant; veraltete `bincode`/`contextra-db`-Doku in `lib.rs` | `#[tracing::instrument(skip_all)]`; `#[deprecated]` auf Alt-Wrappern; Doku- & `--no-default-features`-Abnahme | **P2** | §4 `R-7`, `DEC-16/17` | `WP-09` |

---

## §3 Kapselung & Verbindliche Invarianten

### 3.1 Schicht- & Feature-Kapselung (`capabilities.toml`, `DEC-01/02`)
- **Ring 0 / Klasse A (`#![forbid(unsafe_code)]`):** `src/lib.rs:38` erzwingt `0` `unsafe`-Blöcke im gesamten Crate (Ausnahme ausschließlich der isolierte Test-Allocator in `tests/alloc_profiler.rs:28`).
- **Kern-Welt (ohne interne Workspace-Crates):** `contract`, `error`, `traits`, `types`, `normalize` (neu, Blatt), `bm25`, `domain`, `morphology`, `tokenizer`, `posting_list`, `memory_index` müssen jederzeit mit `--no-default-features --features std` kompilieren und testen.
- **Port-Welt (`#[cfg(feature = "types-compat")]`, Alias `ports-compat`):** `inverted` (`keys`, `types`, `codecs`, `tombstones`, `delta_buffer`, `index_struct`, `morph_index`, `scanner`), `erasure`, `wand`, `stream`, `Bm25Scorer`. Keine Abhängigkeit von `contextra-store`, `contextra-engine` oder `tokio`-Multi-Thread-Runtime in Kern-Modulen.
- **Verbotene Abhängigkeiten:**
  1. `domain` → `morphology` (Zyklus über `normalize.rs` aufgelöst).
  2. `wand` → `inverted::index_struct` (erhält Storage, Cache, `TombstoneSet`, Key-Builder und Gate-Prädikat als Parameter/Traits).
  3. `bincode` im gesamten Crate (ab `WP-03` / `F1.5`).
  4. `inverted/purge.rs` (`TextPurger`, ab `WP-02` / `F1.2`).

### 3.2 Lock-Hierarchie (`R-5`, `SPEC.md` §4)
Streng aufsteigende Akquisitionsreihenfolge; **kein `parking_lot`-Guard über ein `.await`**:
1. **`L0 CommitGate` (`tokio::sync::Mutex<()>`)** — serialisiert `commit()`, `flush()`, `compact_terms()`, `resolve_tombstones()` und `TextErasure::purge`-Stats-Commits (einziger Lock über `.await`).
2. **`L1 staged` (`parking_lot::Mutex<BTreeMap<TxId, Arc<TxOverlay>>>`)** — kurz halten zum Einfügen/Klonen/Entfernen des `Arc<TxOverlay>`.
3. **`L2 resident` (`parking_lot::RwLock<SievePostingCache>`)** — SIEVE-Eviction-Cache mit `max_bytes` (Default **64 MiB** = `67_108_864` B je Collection).
4. **`L3` Blatt-Locks (untereinander disjunkt):**
   - `tombstones: parking_lot::RwLock<BTreeSet<DocId>>` (`TombstoneSet`)
   - `delta_buffer: parking_lot::Mutex<DeltaPostingBuffer>`
   - `stats: parking_lot::RwLock<Arc<CorpusStats>>`
   - `erased_docs: parking_lot::RwLock<Arc<BTreeSet<DocId>>>` / `erasure_gate: parking_lot::RwLock<...>`

### 3.3 Schlüsselraum & Persistenz-Ownership (`__txt:{esc(ns)}:`)
Escaping-Regel (`inverted/keys.rs`): `%` → `%25`, `:` → `%3A` (präfixfrei für Namespace- und Term-Komponenten; ersetzt die fehlerhafte `take_while(|&b| b != b'0')`-Ableitung in `wand.rs:297`).

| Schlüssel | Wert-Format (SOLL) | Größe / Layout | Eigentümer |
| --- | --- | --- | --- |
| `meta:stats` | `CTM2` (Little-Endian) | **28 B:** `b"CTM2" (4) \| total_docs:u64le (8) \| total_terms:u64le (8) \| sum_doc_lens:u64le (8)` | `commit` / `TextErasure` |
| `meta:analyzer` | Versioniert LE | `b"CTA1" (4) \| lang:u8 (1) \| id_len:u16le (2) \| id_utf8` | Erste Tx / `ensure_loaded` |
| `dl:{doc_id}` | Dokumentlänge | `len:u32le` (4 B) | `upsert` / `delete` |
| `fw:{doc_id}` | `CTF2` (Little-Endian) | `b"CTF2" (4) \| count:u32le (4) \| [len:u32le (4) \| term_utf8]*` | `upsert` / `delete` |
| `pl:{enc(term)}:{doc_id_be}` | Delta-Einzelposting (`R-02b`) | `tf:u32le (4) \| doc_len:u32le (4)` (8 B; `doc_id_be` = `u64::to_be_bytes` bzw. `u128::to_be_bytes`) | `upsert` (O(1)) bis Batch-Merge |
| `plb:{enc(term)}` | `PostingList` V2 (`PL\x02\0`) | `b"PL\x02\0" \| count:varint \| [delta_doc_id:varint \| tf:varint \| doc_len:varint]*` | `DeltaPostingBuffer`-Flush / `compact` |
| `tbs:{doc_id}:{enc(term)}` | Marker | `&[]` (0 B) | `delete` / `upsert`-Update bis `compact` |

### 3.4 Transaktions-Zustandsmaschine (`InvertedIndex`, `DEC-06/07`)
```text
Idle ──upsert/delete(tx)──▶ Staged(tx)
  [Mutation NUR in TxOverlay + storage.put(dl:, fw:, pl:, tbs:);
   resident_index, tombstones, delta_buffer, CorpusStats bleiben unberührt!]
Staged(tx) ──commit(tx)──▶ Committing [L0 CommitGate gehalten]
  ├─ resident.fence(touched_terms) → meta:stats put → storage.commit(tx)
  ├─ Ok  ──▶ Published [DeltaPostingBuffer.push, TombstoneSet update, CorpusStats swap,
  │                     resident.publish(seq) + unfence]
  │          └─ falls delta_buffer.pending_postings() >= 4_096: Batch-Merge in plb:{term}
  └─ Err ──▶ Failed [resident.unfence; TxOverlay bleibt für rollback(tx); RAM unverändert]
Staged(tx) | Failed ──rollback(tx)──▶ Idle [TxOverlay drop in O(1); kein resident_index.clear()]
```

### 3.5 Zero-Panic, Determinismus & Löschketten-Grenze
- **Zero-Panic (`R-1`):** `0` `unwrap`/`expect`/`panic!`/`todo!`/`unimplemented!`/`unreachable!` sowie `0` ungeprüfte Slice-Zugriffe `[]` im Produktionscode (`.get(..)` / `.get_mut(..)`).
- **Determinismus (`R-3`):** Ergebnisreihenfolge strikt `score.total_cmp(&other.score)` absteigend, Tie-Break `doc_id` aufsteigend; `BTreeMap`/`BTreeSet` in persistenten/ergebnisrelevanten Pfaden (`HashMap`/`HashSet` aus `index_struct.rs`, `scanner.rs` entfernen); `#[tracing::instrument(skip_all)]` ohne ID-/Query-PII.
- **Löschkette (`D-34` Rev. 6, `E-34`):** `delete_document` = logisches Retire (Tombstone `tbs:` + In-RAM `TombstoneSet`); `TextErasure` + `TextScanner` = G1-Gate + G3-Dateisystem-Purge über `StorageEngine` ohne eigene `fsync`-Aufrufe; `compact_terms()` = expliziter GC. Keine Behauptungen über SSD-Wear-Leveling/Swap/Backups (`AGENTS.md` Regel 8).

---

## §4 Abhängigkeitsgraph (DAG), Datei-Disjunktheit & Cross-Crate-Schnittstellen

### 4.1 Abhängigkeitsgraph (`WP-01`..`WP-09` ↔ Workspace-Phasen)
```text
WP-01 [F0.5: cargo fmt, autotests=false, Feature-Hygiene]
  │
  ▼
WP-02 [F1.2: purge.rs raus, TextErasure/TextScanner-Härtung & Tests]
  │
  ▼
WP-03 [F1.5: CTM2/CTF2 + FormatIncompatible + 0× bincode + Fixtures]
  ├──────────────────────────────────┬──────────────────────────────────┐
  ▼                                  ▼                                  │
WP-04 [F3.5/R-02d: normalize.rs,   WP-06 [F3.5/R-02a: inverted/keys.rs, │
       compound_splitter,                 TombstoneSet, wand.rs         │
       text_bench, docid-128]             0 LSM-Scans & 0 '0'-Bug]      │
  ├──────────────┐                   │                                  │
  ▼              ▼                   │                                  │
WP-05          WP-07 [F3.5/R-02b+c:  │                                  │
[MemoryText     SIEVE-Cache 64 MiB   │                                  │
 Index CoW]     + DeltaPostingBuffer]│                                  │
  │              └─────────┬─────────┘                                  │
  │                        ▼                                            │
  │              WP-08 [F3.5/R-02b+c: InvertedIndex TxOverlay,          │
  │                     CommitGate, ensure_loaded, flush/compact]       │
  └────────────────────────┴─────────┬──────────────────────────────────┘
                                     ▼
                           WP-09 [Hygiene: skip_all, #[deprecated],
                                  Doku-Sync & §8.3-Abnahmelauf]
```

### 4.2 Disjunkte Datei-Ownership je WP
Sequenzielle Pfade für gemeinsam berührte Dateien:
- `Cargo.toml`: `WP-01` → `WP-03`
- `src/lib.rs`: `WP-01` → `WP-02` → `WP-03` → `WP-09`
- `src/inverted.rs`: `WP-02` → `WP-03` → `WP-06` → `WP-07`
- `src/posting_list.rs`: `WP-03` → `WP-04` → `WP-07`
- `src/erasure.rs`: `WP-02` → `WP-03`
- `src/inverted/index_struct.rs`: `WP-03` → `WP-08`

| WP | Phase | Create | Modify | Delete | Out-of-Scope |
| --- | --- | --- | --- | --- | --- |
| `WP-01` | `F0.5` | konsolidierte `tests/*.rs`-Einstiege | `Cargo.toml`, `src/bm25.rs`, Formatierung crate-weit | redundante Einzel-Test-Harness-Einträge | `purge.rs`, `bincode`, `wand.rs`, `index_struct.rs` |
| `WP-02` | `F1.2` | – | `src/lib.rs`, `src/inverted.rs`, `src/erasure.rs`, `src/inverted/scanner.rs`, `tests/text_erasure_conformance.rs`, `tests/*` | `src/inverted/purge.rs`, `tests/purge_error_injection_tests.rs` | `bincode`, `wand.rs` |
| `WP-03` | `F1.5` | `src/inverted/codecs.rs`, `tests/fixtures/text/*` | `Cargo.toml`, `src/lib.rs`, `src/inverted.rs`, `src/inverted/types.rs`, `src/inverted/index_struct.rs` (nur Codecs), `src/erasure.rs` (nur Codecs), `src/posting_list.rs` (`:300-303`), Tests | `bincode`-Dep & Legacy-Bincode-Tests | `DeltaPostingBuffer`, SIEVE-Eviction, `wand.rs` |
| `WP-04` | `F3.5` (`R-02d`) | `src/normalize.rs` | `src/types.rs`, `src/posting_list.rs` (`docid-128` `:219`), `src/domain/mod.rs`, `src/morphology.rs`, `src/morphology/compound_splitter.rs`, `src/morphology/stopwords.rs`, `benches/text_bench.rs` | – | `memory_index.rs`, `wand.rs`, `index_struct.rs` |
| `WP-05` | `F3.5` | – | `src/memory_index.rs`, `src/error.rs` | – | `inverted/*`, `posting_list.rs` |
| `WP-06` | `F3.5` (`R-02a`) | `src/inverted/keys.rs`, `src/inverted/tombstones.rs` | `src/inverted.rs`, `src/wand.rs` | – | `posting_list.rs`, `index_struct.rs`, `delta_buffer.rs` |
| `WP-07` | `F3.5` (`R-02b/c`) | `src/inverted/delta_buffer.rs` | `src/posting_list.rs` (SIEVE + `max_bytes`), `src/inverted.rs` | – | `wand.rs`, `index_struct.rs` |
| `WP-08` | `F3.5` (`R-02b/c`) | – | `src/inverted/index_struct.rs`, `src/tokenizer.rs`, `src/stream.rs`, `src/erasure.rs` (`CorpusStats`-Anbindung) | – | `memory_index.rs`, `morphology/*` |
| `WP-09` | `F3.5` | – | `src/lib.rs`, `src/inverted/morph_index.rs`, `crates/contextra-text/*.md` | – | Produktionslogik |

### 4.3 Cross-Crate-Schnittstellen
- **`contextra-engine` (`F1.2`, `F1.5`, `F3.5`, `F3.1/F3.3`):**
  - `crates/contextra-engine/src/collection/mod.rs:280,382,660`: hält `text_index: InvertedIndex<S>`, ruft `load_stats().await` (ab `WP-08` `ensure_loaded().await`) beim Öffnen auf. Bei Rückgabe eines Formatfehlers (`ContextraError::Serialization("FormatIncompatible: ...")` in `F1.5`) löst `Collection::open` den einmaligen deterministischen Index-Rebuild aus dem LSM aus (`docs/SPEC.md` §4 `R-7`).
  - `crates/contextra-engine/src/contextra_impl/lifecycle.rs:131` & `collection/mod.rs`: registrieren `TextErasure` (`LayerOrder::Text = 10`) in `LayerRegistry` (`F1.2`). `contextra-engine` implementiert `TextTxSource` (`src/erasure.rs:15-20`).
  - `crates/contextra-engine/src/collection/maintenance.rs`: ruft `flush()`/`compact_terms()` synchron mit `compact()` auf (`DeltaPostingBuffer`-Flush).
  - `crates/contextra-engine/src/adapters/text.rs`: delegiert an `InvertedIndex<S>`.
- **`contextra-ports` (`F3.2`, `R-02a..c`):**
  - `StorageEngine`: `F3.2` stellt `scan*` auf `KvPair = (Bytes, Bytes)` um (`docs/SPEC.md` §6.5). `InvertedIndex` und `wand.rs` arbeiten kompatibel mit `(Bytes, Bytes)` und nutzen `TextIndexStats::memory_usage_bytes` für den SIEVE-Cache (`WP-08`).
- **`contextra-types` (`F1.3`, `R-6`, `R-02d`):**
  - `ContextraError` ≤ 24 B (`F1.3`): Fehler-Konstruktionen in `contextra-text` verwenden keine entfernten Varianten (`Bincode`) und funktionieren unverändert mit `Box<str>` (`From<TextError> for ContextraError`).
  - `docid-128`: `Cargo.toml` propagiert `docid-128 = ["contextra-types?/docid-128"]`.

---

## §5 Detail-Spezifikation der Arbeitspakete (`WP-01` .. `WP-09`)

### `WP-01` — Workspace-Formatierung, Test-Binary-Konsolidierung & Feature-Hygiene (`F0.5`)
1. **Ziel & Referenz:** `docs/SPEC.md` §4 `R-9` (Test-Konsolidierung), §8.1 `G-01` (`cargo fmt`), §9 `F0.5`, `DEC-01/02/19`.
2. **Scope:** `Cargo.toml`, `src/bm25.rs`, konsolidierte `tests/*.rs`, crate-weite Formatierung.
3. **Konkrete Änderungen:**
   - `cargo fmt -p contextra-text` über `src/`, `tests/` und `benches/` anwenden (behebt die unter §1.1 gemessenen Diffs).
   - `Cargo.toml`: `autotests = false` setzen (analog `crates/contextra-store/Cargo.toml:11`) und die **28** Dateien unter `tests/` über `[[test]]` auf **≤ 7 Test-Binaries** konsolidieren (z. B. `core_bm25`, `morphology_pipeline`, `posting_wand`, `inverted_tx`, `erasure_witness`, `proptests`, sowie `alloc_profiler` separat wegen `#[global_allocator]` in `tests/alloc_profiler.rs:56-57`).
   - `Cargo.toml:19-26`: Tote Features `serde = []`, `tracing = []`, `experimental = []` entfernen; `docid-128 = ["contextra-types?/docid-128"]` verdrahten.
   - `src/bm25.rs:137-222` & `src/lib.rs:67`: `FieldId`, `FieldWeight`, `BM25F`, `score_term_bm25f` hinter `#[cfg(feature = "bm25f")]` gaten; zugehörige Tests in `tests/bm25f_field_weighting.rs` und `tests/bm25_reference_values.rs` entsprechend gaten.
4. **Tests & Gate:**
   - `cargo fmt -p contextra-text -- --check`
   - `cargo clippy -p contextra-text --all-targets -- -D warnings`
   - `./scripts/verify.sh -p contextra-text --nextest`
   - `cargo test -p contextra-text --all-features --locked`
   - `cargo test -p contextra-text --no-default-features --features std --locked`

### `WP-02` — Rückbau `inverted/purge.rs` & `TextErasure`/`TextScanner`-Härtung (`F1.2` / `D-34` Rev. 6)
1. **Ziel & Referenz:** `docs/SPEC.md` §3.2 #2, §5, §9 `F1.2`, Anhang A Erratum `E-34`, `D-34` Rev. 6, `DEC-10`.
2. **Scope:** Delete `src/inverted/purge.rs`, `tests/purge_error_injection_tests.rs`; Modify `src/lib.rs`, `src/inverted.rs`, `src/erasure.rs`, `src/inverted/scanner.rs`, `tests/text_erasure_conformance.rs`, `tests/text_scanner_purger_tests.rs`, `tests/index_purge_proptests.rs`.
3. **Konkrete Änderungen:**
   - `src/inverted/purge.rs` (497 LOC: `TextPurger`, `PurgeReport`, `text_purger`, `block_on_async`) vollständig löschen (`git rm`).
   - `src/inverted.rs:29,38` und `src/lib.rs:71-72`: `mod purge;` sowie Re-Exports `text_purger`, `PurgeReport`, `TextPurger` entfernen.
   - `src/erasure.rs` (`TextErasure`, `TextErasureConfig`, `TextTxSource`) **behalten & härten**:
     - Zeile `89-95`: Bei `on_gate` den akkumulierten Scope `next` (statt nur `self.docs_for(scope)`) an `self.scanner.set_erasure_scope(...)` übergeben, damit mehrere parallele/gestaffelte `erase()`-Läufe im `TextScanner` sichtbar bleiben.
     - Zeile `12`: `std::sync::RwLock` auf `parking_lot::RwLock` umstellen (keine Lock-Poisoning-Fehlerpfade nötig).
     - Zeilen `113,144,159,214,279,285`: Direkte Slice-Indexierung `&key[prefix.len()..]` / `hash.as_bytes()[..8]` durch `.get(..)` ersetzen (`R-1`).
   - `src/inverted/scanner.rs` (`TextScanner`, `text_scanner`, `ParsedTextTarget`) **behalten & härten**:
     - `#[allow(deprecated)]` (`:1`) und `HashSet` (`:25,257` → `BTreeSet` gemäß `R-3`) bereinigen; Slice-Zugriffe (`:232,239,244,299`) durch `.get(..)` ersetzen.
   - `tests/purge_error_injection_tests.rs` löschen; `TextPurger`-Tests in `text_scanner_purger_tests.rs` und `index_purge_proptests.rs` auf `TextErasure` + `TextScanner` migrieren; `tests/text_erasure_conformance.rs` (bisher 16-Zeilen-Stub) zur vollständigen `ErasureLayer`-/`LayerScanner`-Konformanzsuite (inkl. `on_gate`, resumable `Cursor`-Pagination über `terms_per_tx`, Cancel-Abbruch, Dokument-/Collection-Scope für `LayerRegistry`) ausbauen.
4. **Tests & Gate:**
   - `rg -n "TextPurger|text_purger|PurgeReport" crates/contextra-text` = `0` Treffer.
   - `cargo test -p contextra-text --locked` (inkl. `text_erasure_conformance` & `TextScanner`-Tests).
   - `python3 tools/erasure_gates.py` (0 Verstöße für `contextra-text`).

### `WP-03` — Handgeschriebene LE-Binär-Codecs (`CTM2`/`CTF2`) & vollständige `bincode`-Ablösung (`F1.5`)
1. **Ziel & Referenz:** `docs/SPEC.md` §4 `R-7` (`RUSTSEC-2025-0141`, 0.1.0-Format-Cut-Rebuild), §9 `F1.5`.
2. **Scope:** Create `src/inverted/codecs.rs`, `tests/fixtures/text/*.bin`; Modify `Cargo.toml`, `src/lib.rs:21`, `src/inverted.rs`, `src/inverted/types.rs:38-46`, `src/inverted/index_struct.rs` (nur `bincode`-Stellen), `src/erasure.rs` (nur `bincode`-Stellen), `src/posting_list.rs:300-303,571-582`, `src/inverted/tests/{tx_tests,search_tests}.rs`.
3. **Verbindliche Byte-Layouts:**
   - **`TextIndexMetadata` (`meta:stats`, `CTM2`, exakt 28 Bytes):**
     ```text
     Offset  Feld           Typ      Wert / Bedeutung
     0..4    magic          [u8; 4]  b"CTM2"
     4..12   total_docs     u64le    Anzahl aktiver Dokumente
     12..20  total_terms    u64le    Anzahl indizierter Terme / Tokens im Korpus
     20..28  sum_doc_lens   u64le    Exakte Summe aller Dokumentlängen (avg_doc_len = sum_doc_lens / total_docs)
     ```
     - `TextIndexMetadata` in `src/inverted/types.rs:39-46` wird auf `{ pub total_docs: u64, pub total_terms: u64, pub sum_doc_lens: u64 }` (ohne `serde`-/`bincode`-Pflicht für Persistenz) umgestellt; `avg_doc_len_f32(&self) -> f32` berechnet präzise `(sum_doc_lens as f64 / total_docs.max(1) as f64) as f32`.
   - **Forward-Index (`fw:{doc_id}`, `CTF2`):**
     ```text
     Offset  Feld           Typ      Wert / Bedeutung
     0..4    magic          [u8; 4]  b"CTF2"
     4..8    count          u32le    Anzahl eindeutiger Terme
     8..     entries        [len:u32le | utf8_bytes(len)] * count
     ```
     - Defensive Decoder-Grenzen: `count <= MAX_DOC_TERMS` (`1_000_000`) und `count * 4 <= remaining_bytes` vor `Vec::with_capacity`; jeder Eintrag prüft `offset.checked_add(len)` ≤ `bytes.len()`, `std::str::from_utf8`, und am Ende `offset == bytes.len()`.
   - **0.1.0-Format-Cut-Vertrag (`FormatIncompatible` / `Serialization`):**
     - Fehlt der Magic-Header (`!= b"CTM2"` bei `meta:stats`, `!= b"CTF2"` bei `fw:{doc_id}`, `!= b"PL\x02\x00"` in `posting_list.rs:300-303`), liefert der Decoder **keinen** `bincode`-Fallback, sondern `Err(ContextraError::Serialization("FormatIncompatible: ...".into()))` (bzw. `TextError::Serialization("FormatIncompatible: ...")` in der Kern-Welt). Damit erkennt `Collection::open` beim Öffnen eines älteren Sekundärindex den Format-Cut deterministisch und baut den Textindex aus den primären LSM-Dokumenten neu auf (`docs/SPEC.md` §4 `R-7` Satz 3).
4. **Tests & Gate:**
   - `Cargo.toml:35`: `bincode` entfernen; `src/lib.rs:21`: `bincode`-Hinweis entfernen.
   - Goldene Roundtrip- und Korruptions-Fixtures (`tests/fixtures/text/meta_ctm2.bin`, `fw_ctf2.bin`, `plb_v2.bin`): Bytegenauer Roundtrip, Truncation an jedem Byte-Index `0..len`, Trailing-Bytes, Overflow-`count`/`len`, ungültiges UTF-8, Legacy-Blob ohne Magic-Header → `FormatIncompatible`-Fehler.
   - `rg -n "bincode" crates/contextra-text` = `0` Treffer; `./scripts/verify.sh -p contextra-text --nextest`.

### `WP-04` — `docid-128`-Codec, `normalize.rs`, `compound_splitter`-Fix & `text_bench` (`F3.5` / `R-02d`)
1. **Ziel & Referenz:** `docs/SPEC.md` §8.4 `R-02d`, §9 `F3.5`, `DEC-03/15/18`.
2. **Scope:** Create `src/normalize.rs`; Modify `src/types.rs`, `src/posting_list.rs:212-353`, `src/domain/mod.rs`, `src/morphology.rs`, `src/morphology/stopwords.rs`, `src/morphology/compound_splitter.rs`, `benches/text_bench.rs`.
3. **Konkrete Änderungen:**
   - **`posting_list.rs:212-353` (`docid-128` ohne `as u64`-Truncation):**
     - `encode_compact` & `decode_compact` nutzen generisch `DocIdRaw` (`u64` bzw. `u128` unter `docid-128`): `encode_varint_raw(val: DocIdRaw, buf: &mut Vec<u8>)` / `decode_varint_raw(bytes, offset) -> Result<DocIdRaw>` (unter `docid-128` bis 19 Bytes LEB128 mit Overflow-Check `shift > 126 && payload > 3` — bzw. explizite 128-Bit-Varint-Kodierung; `Posting::new` und `PostingList::remove` ohne trunkierendes `as _`).
     - In `src/types.rs`: `raw_from_key(DocKey) -> LocalResult<DocIdRaw>` (fail-closed `u64::try_from(key.0)` ohne `docid-128`, direkt `key.0` mit `docid-128`); `From` nutzt `try_from` / `inner()` ohne verlustbehafteten Cast.
   - **Modulzyklus-Bruch (`src/normalize.rs`):**
     - `normalize_umlauts`, `get_german_stopwords`, `is_german_stopword` aus `src/morphology/stopwords.rs` in Blattmodul `src/normalize.rs` verschieben; `src/domain/mod.rs:17` importiert aus `crate::normalize`; `src/morphology.rs` re-exportiert kompatibel.
   - **`src/morphology/compound_splitter.rs:234` (`min_component_len` je Teilkomponente):**
     - Bisher: `:234` prüft nur `n <= self.min_component_len || n > 128`, während `:278` (`seg_len >= 2`) und `:367` (`seg_norm_len >= 2`) fest `2` verwenden.
     - Fix: `let min_comp = self.min_component_len.max(2);` und `if n < min_comp.saturating_mul(2) || n > 128 { return vec![token]; }` als Early-Exit; im ASCII-Pfad (`:278`) sowie Non-ASCII-Pfad (`:367,372`) prüft die DP-Transition `seg_len >= min_comp` bzw. `sub_chars >= min_comp` für das Stammsegment (Fuge zwischen Komponenten wird separat geführt, sodass keine Teilkomponente `< min_component_len` entsteht); beim Backtracking (`:410-429`) wird zusätzlich verifiziert, dass jedes ausgegebene Segment (ggf. abzüglich angehängter Fuge) die `min_component_len`-Bedingung respektiert, andernfalls Rückfall auf `vec![token]`.
     - `#[cfg(test)] mod tests` direkt in `compound_splitter.rs` einfügen:
       1. `with_min_length(4)` verwirft 2-/3-Zeichen-Teilkomponenten explizit.
       2. **≥ 500-Komposita-Golden-Test** (deterministische Liste deutscher/KMU-/Rechts-/Medizin-Komposita + Nicht-Komposita).
       3. **0-Allokations-Nachweis** für den DP-Lauf von `decompose` (ASCII-Fast-Path auf Stack-Arrays `[Option<PathNode>; 129]` ohne Trie-/DP-Heap-Allokation — abgesehen vom finalen Rückgabe-`Vec`).
   - **`benches/text_bench.rs:50-67`:**
     - `short_text_de` / `long_text_de` für `p_de.analyze(...)`, dedizierte englische Texte `short_text_en` / `long_text_en` (vergleichbare Token-Länge) für `p_en.analyze(...)`.
4. **Tests & Gate:**
   - `cargo test -p contextra-text --locked`
   - `cargo test -p contextra-text --features docid-128 --locked` (inkl. DocIds mit gesetztem Bit 64..127, z. B. `(1u128 << 100) + 7`)
   - `cargo bench -p contextra-text --no-run`

### `WP-05` — `MemoryTextIndex`: Update-Bereinigung, strukturelles Teilen & Kapselung (`DEC-04/05`)
1. **Ziel & Referenz:** `SPEC.md` `DEC-04`, `DEC-05`, `DEC-16`; `docs/SPEC.md` §4 `R-1`.
2. **Scope:** `src/memory_index.rs`, `src/error.rs`.
3. **Konkrete Änderungen:**
   - `IndexSnapshot` (`src/memory_index.rs:56-69`): Alle Felder (`epoch`, `postings`, `doc_lengths`, `tombstones`, `active_docs`, `avg_doc_len`) auf privat setzen + schreibgeschützte Accessoren (`epoch()`, `active_docs()`, `avg_doc_len()`, `posting_count(term)`).
   - `postings: BTreeMap<String, Arc<Vec<Posting>>>` statt `Vec<Posting>` (strukturelles Teilen unveränderter Terme per `Arc::clone` statt Voll-Klon je `insert`).
   - `forward: BTreeMap<DocKey, Arc<[String]>>` ergänzen: bei Re-Insert derselben `DocKey` werden alle nicht mehr vorkommenden alten Terme (`old \ new`) aus den Posting-Listen bereinigt; `compact` räumt Tombstone-DocKeys anhand von `forward` auf.
   - Inkrementelle Zähler (`active_docs`, `total_len: u64`) statt `O(N)`-Filter über `doc_lengths` (`:298-306,333-343`); `raw_from_key(id)?` statt `id.0 as DocIdRaw` (`:260`); `.get_mut(pos)` statt `list[pos]` (`:274`).
4. **Tests & Gate:**
   - `cargo test -p contextra-text --no-default-features --features std --locked` (Update-Semantik: alter Term nicht mehr auffindbar; Epoche + Zähler invariant).

### `WP-06` — `inverted/keys.rs`, In-RAM `TombstoneSet` & 0-LSM-Scan-WAND (`F3.5` / `R-02a`)
1. **Ziel & Referenz:** `docs/SPEC.md` §8.4 `R-02a`, §8.3, `DEC-09`, `DEC-11`.
2. **Scope:** Create `src/inverted/keys.rs`, `src/inverted/tombstones.rs`; Modify `src/inverted.rs`, `src/wand.rs`.
3. **Konkrete Änderungen:**
   - **`src/inverted/keys.rs`:** Zentralisiert alle Schlüssel-Builder und -Parser unter `__txt:{esc(ns)}:` (`%` → `%25`, `:` → `%3A`):
     - `key_stats()`, `key_analyzer()`, `key_doc_len(doc_id)`, `key_forward(doc_id)`, `key_posting_delta(term, doc_id)` (`pl:{enc(term)}:{doc_id_be}`), `key_posting_batch(term)` (`plb:{enc(term)}`), `key_tombstone_prefix()` (`__txt:{esc(ns)}:tbs:`), `key_tombstone(doc_id, term)`.
   - **`src/inverted/tombstones.rs` (`TombstoneSet`):**
     - Hält `inner: parking_lot::RwLock<BTreeSet<DocId>>` (oder dokument- + term-granulare Struktur, wobei dokumentweite Tombstones bei `delete_document` als `BTreeSet<DocId>` und term-spezifische Update-Tombstones `tbs:{doc_id}:{term}` ebenfalls in RAM gehalten werden).
     - `load_from_storage(&self, storage: &S, prefix: &[u8]) -> Result<()>`: scannt **genau einmal beim Öffnen** mit dem expliziten Präfix `key_tombstone_prefix()` (`__txt:{esc(ns)}:tbs:`) und befüllt das Set (vollständiger Ersatz für `wand.rs:295-298` `take_while(|&b| b != b'0')`!).
     - Synchrone Pflege bei `commit()` (`delete_document` → `insert`; re-aktivierendes `upsert_document` → `remove`) und `resolve_tombstones()`/`compact_terms()`.
     - Lese-API ohne Set-Clone: `contains_doc(&self, doc_id: DocId) -> bool` bzw. `contains_pair(&self, doc_id: DocId, term: &str) -> bool` sowie `filter_live_count(...)` für `effective_df` — `search_bm25` klont das `BTreeSet` nicht!
   - **`src/wand.rs`:**
     - Entfernt `wand.rs:295-302` (`take_while(b != b'0')` + `scan_prefix_at(&tbs_global_prefix, seq)`) und `wand.rs:340` (`scan_prefix_at(&prefix, u64::MAX)`) komplett.
     - `block_max_wand_search` erhält fertig geladene Posting-Listen und den `TombstoneSet`-Check (bzw. `is_tombstoned(doc_id, term) -> bool` und `tombstone_count_for_list(term, &list) -> u32`) ohne jeden `storage.scan_prefix*`-Aufruf (**0 LSM-Scans in `wand.rs`**).
     - Sichtbarkeit von `block_max_wand_search` bleibt `pub(crate)` (Tests in `tests/` nutzen `InvertedIndex::search_bm25*` oder testen im Crate-Modul / über `#[cfg(feature = "inspect")]`).
4. **Tests & Gate:**
   - Zähl-Mock-Test (`CountingStorage`): `assert_eq!(storage.scan_prefix_calls_during_search(), 0)` in `wand.rs`.
   - Regressionstest für Namespace mit `'0'`: Collection `"col_0"` und `"tenant_10_docs"` liefern korrekte Tombstone-Filterung.
   - Regressionstest ohne Set-Clone: Verifikation über `TombstoneSet`-Referenz/Counting.

### `WP-07` — SIEVE-Posting-Cache (`R-02c`) & `DeltaPostingBuffer` (`R-02b`)
1. **Ziel & Referenz:** `docs/SPEC.md` §1 P2, §7.4 `R-02b`, `R-02c`, §8.3, `DEC-12`, `DEC-13`.
2. **Scope:** Create `src/inverted/delta_buffer.rs`; Modify `src/posting_list.rs`, `src/inverted.rs`.
3. **Konkrete Änderungen:**
   - **`ResidentPostingIndex` (`src/posting_list.rs:358-430`, SIEVE-Eviction mit Byte-Budget `R-02c`):**
     - `pub const DEFAULT_POSTING_CACHE_MAX_BYTES: usize = 64 * 1024 * 1024;` (64 MiB je Collection).
     - Konfigurierbar via `ResidentPostingIndex::with_max_bytes(max_bytes: usize)`.
     - Interne SIEVE-Struktur hinter `parking_lot::RwLock<SieveCache>`:
       - Jeder Eintrag speichert `(key: Box<str>, list: Arc<PostingList>, published_seq: u64, fenced: bool, visited: AtomicBool / bool, entry_bytes: usize)`.
       - `entry_bytes` = exakt `key.len() + list.heap_bytes() + size_of::<SieveNode>()` mit `PostingList::heap_bytes() = self.postings.capacity() * size_of::<Posting>() + self.blocks.capacity() * size_of::<PostingBlockInfo>()`.
       - `used_bytes: usize` (oder `AtomicUsize`) wird bei Insert/Replace/Remove/Evict exakt nachgeführt; **Invariante:** nach jedem `insert`/`publish` gilt `used_bytes <= max_bytes` (sofern ein einzelner Eintrag allein `<= max_bytes`; Übergrößen-Einzel-Eintrag wird nach `max_bytes`-Regel nicht unbegrenzt gepinnt).
       - `memory_usage_bytes(&self) -> usize` liefert `used_bytes` exakt (für `TextIndexStats::memory_usage_bytes`).
       - Snapshot-Sichtbarkeit (`DEC-07`): `get_valid(&self, term: &str, max_seq: Option<u64>) -> Option<Arc<PostingList>>` liefert `Some` nur wenn `!fenced && (max_seq.is_none() || max_seq >= Some(published_seq))`, und setzt `visited = true`.
       - `fence_terms(&self, terms: &[String])`, `publish_batch(&self, updates: Vec<(String, PostingList)>, seq: u64)`, `unfence_terms(&self, terms: &[String])`.
   - **`DeltaPostingBuffer` (`src/inverted/delta_buffer.rs`, `R-02b`):**
     - `pub const DELTA_FLUSH_THRESHOLD: usize = 4_096;` (je Collection).
     - Hält `pending: BTreeMap<String, Vec<Posting>>` (nach `commit(tx)` angehängte Delta-Postings je Term) und `total_postings: usize`.
     - `push_committed(&mut self, term_postings: Vec<(String, Posting)>)` in $O(1)$ amortisiert je Posting.
     - `should_flush(&self) -> bool` liefert `self.total_postings >= DELTA_FLUSH_THRESHOLD`.
     - `drain_for_flush(&mut self) -> BTreeMap<String, Vec<Posting>>` leert den Puffer atomar beim Batch-Merge zu `plb:{col}:{term}`.
     - `overlay_for_term(&self, term: &str) -> Option<&[Posting]>` ermöglicht dem Lesepfad das kostengünstige Verschmelzen mit noch nicht geflushten Delta-Postings ohne $O(N^2)$-Rewrite.
4. **Tests & Gate:**
   - SIEVE-RAM-Budget-Test: Befüllung über `max_bytes` (z. B. `max_bytes = 64 KiB`) → `assert!(cache.memory_usage_bytes() <= 64 * 1024)` + SIEVE-Hand-Eviction prüft, dass `visited = true`-Einträge überleben.
   - `DeltaPostingBuffer`-Unit-Tests: `should_flush()` erst bei `>= 4_096`, deterministischer `drain_for_flush`.

### `WP-08` — `InvertedIndex` Staging-Overlay, `CommitGate`, Lazy-Load & $O(1)$-Insert (`F3.5` / `R-02a..c`)
1. **Ziel & Referenz:** `docs/SPEC.md` §8.4 `R-02a..c`, §8.3, `DEC-06/07/08/11/12/13/15`, `R-1`, `R-3`.
2. **Scope:** `src/inverted/index_struct.rs`, `src/tokenizer.rs`, `src/stream.rs`, `src/erasure.rs` (Stats-Synchronisation auf `CTM2`/`CorpusStats`).
3. **Konkrete Änderungen:**
   - **`InvertedIndex`-Struktur & Initialisierung:**
     - `commit_lock: parking_lot::Mutex<()>` (`:30`) → `commit_gate: Arc<tokio::sync::Mutex<()>>` (`L0 CommitGate`).
     - `staged_stats` / `staged_terms` (`HashMap`, `:28-29`) → `staged: Arc<parking_lot::Mutex<BTreeMap<TxId, Arc<TxOverlay>>>>` (`TxOverlay` enthält `doc_updates`, `term_postings: BTreeMap<String, Posting>`, `tombstone_adds: BTreeSet<DocId>`, `tombstone_removes: BTreeSet<DocId>`, `stats_delta: StagedStatsChange`).
     - `tombstones: Arc<TombstoneSet>`, `delta_buffer: Arc<parking_lot::Mutex<DeltaPostingBuffer>>`, `stats: Arc<parking_lot::RwLock<Arc<CorpusStats>>>` (mit `total_docs`, `total_terms`, `sum_doc_lens`), `init_once: Arc<tokio::sync::OnceCell<()>>`.
     - `try_new_with_language(...) -> Result<Self>` (fallible Variante ohne `unwrap_or_default()`), `with_cache_max_bytes(self, max_bytes: usize) -> Self` (Default 64 MiB).
   - **Einmaliges Laden beim Öffnen (`ensure_loaded()`):**
     - Lädt per `OnceCell`: (1) `meta:stats` (`CTM2`; bei `FormatIncompatible` Propagation an `Collection::open`), (2) `meta:analyzer` (`CTA1`: prüft `Tokenizer::id()`, z. B. `"default/1"`, `"german-morph/1"`, bei erster Tx geschrieben), (3) aktive Tombstones via `TombstoneSet::load_from_storage` mit explizitem Präfix `__txt:{esc(ns)}:tbs:`.
   - **$O(1)$-`upsert_document(tx, doc_id, text)` (`R-02b`, `R-02c`):**
     - Kein `ensure_term_loaded(term)` und kein `plb:`-Rewrite mehr im Insert-Pfad!
     - Schreibt `dl:{doc_id}`, `fw:{doc_id}` (`CTF2`) und je Term **nur** den Einzel-Eintrag `pl:{enc(term)}:{doc_id_be}` (`tf:u32le | doc_len:u32le`, 8 B) in `storage.put(tx, ...)` und vermerkt die Änderungen ausschließlich im `TxOverlay` für `tx` (**kein Dirty Read** in `resident_index`, `tombstones`, `delta_buffer` oder `stats` vor `commit()`!).
   - **`commit(tx)` & `DeltaPostingBuffer`-Batch-Merge (`R-02b`):**
     - Hält `CommitGate` (`L0`): `fence_terms`, schreibt `meta:stats` (`CTM2`), ruft `storage.commit(tx).await` auf.
     - Erst bei `Ok`: `published_seq = storage.last_seq_no().await?`, `DeltaPostingBuffer::push_committed(...)`, `TombstoneSet`-Update, `CorpusStats`-Swap, `resident_index.publish_batch(..., published_seq)` + `unfence`.
     - Falls `delta_buffer.should_flush()` (`>= 4_096` gepufferte Postings): Batch-Merge aller betroffenen Terme aus bestehendem `plb:` + Delta-Postings → schreibt kompaktiertes `plb:{enc(term)}` (`PL\x02\x00`), aktualisiert `resident_index` und bereinigt verarbeitete `pl:{enc(term)}:{doc_id_be}`-Einträge.
   - **`rollback(tx)` & `rollback_to_tx(tx_id)` (`R-02c`):**
     - Entfernt lediglich `TxOverlay` für `tx` (bzw. alle `tx >= tx_id`) in **$O(1)$** — `self.resident_index.clear()` (`:646`) entfällt komplett!
   - **`flush()` & `compact_terms(tx)` / `resolve_tombstones(tx)`:**
     - `flush()` erzwingt den Batch-Merge aller verbleibenden Einträge im `DeltaPostingBuffer` nach `plb:`.
     - `compact_terms()` verschmilzt `DeltaPostingBuffer`, entfernt gelöschte Postings aus `plb:`/`pl:` und löscht aufgelöste `tbs:`-Keys aus LSM und `TombstoneSet`.
   - **Lesepfad (`search_bm25_at`) & `stats()`:**
     - Nutzt `resident_index.get_valid(term, max_seq)` (historische Reads `< published_seq` lesen `storage.get_at_seq(plb_key, seq)` ohne Cache-Vergiftung), verschmilzt ggf. gepufferte Delta-Postings für aktuelle Snapshots und übergibt `TombstoneSet` ohne Set-Clone und ohne LSM-Scans an `wand::block_max_wand_search`.
     - `stats()` gibt `memory_usage_bytes: self.resident_index.memory_usage_bytes()` (statt `0` in `:793`) zurück.
     - Alle `[]`-Indexierungen in `index_struct.rs`, `tokenizer.rs`, `stream.rs` durch `.get(..)` ersetzen; `HashMap` in `index_struct.rs:328` durch `BTreeMap` ersetzen.
4. **Tests & Gate:**
   - Insert-Skalierungstest (`10k` Docs vs `1k` Docs): Laufzeitverhältnis **≤ 12×** (`docs/SPEC.md` §10.2).
   - Dirty-Read- & $O(1)$-Rollback-Test: Uncommitted `upsert`/`delete` in `search_bm25` unsichtbar; `rollback(tx)` hält unberührte Cache-Einträge im `ResidentPostingIndex`.
   - Historischer Snapshot-Test (`search_bm25_at(seq_old)`): liefert exakten Alt-Stand trotz neuerer Commits im `ResidentPostingIndex`.
   - `cargo test -p contextra-text --locked` & `cargo test -p contextra-engine --locked`.

### `WP-09` — Tracing-Hygiene, Deprecations & finale Abnahme
1. **Ziel & Referenz:** `docs/SPEC.md` §4 `R-7`, §8.3, `DEC-16`, `DEC-17`.
2. **Scope:** `src/lib.rs`, `src/inverted/morph_index.rs`, `src/inverted/index_struct.rs` (`skip_all`), `crates/contextra-text/*.md`.
3. **Konkrete Änderungen:**
   - `#[tracing::instrument(skip_all)]` auf alle öffentlichen/internen ID-, Query- und Text-Methoden (`index_struct.rs:315,652,664` etc.).
   - `#[deprecated(note = "Use InvertedIndex directly")]` auf `Bm25Scorer` (`src/lib.rs:98`) und `BM25MorphIndex` (`src/inverted/morph_index.rs:11`); veraltete Doku-Kommentare (`contextra-db`, `bincode`) in `src/lib.rs:13,21-24` bereinigen.
   - `API.md`, `SPEC.md`, `PLAN.md`, `STATUS.md`, `AGENTS.md` 1:1 auf den finalen Ist-Stand ziehen.
4. **Tests & Gate:** Alle Gates aus §6 grün.

---

### `WP-09` — BM25-Abfragelatenz über Korpusgröße & allokationsarmer Analyzer (`F3.5`, `D-45`, `D-38`, Erratum `E-43`)
- **Blinder Fleck:** `text_bench` misst Tokenizer und Einzelterm-Scoring (`bm25_score_term` 11,6 ns), aber **keine** BM25/WAND-Abfrage über wachsende Korpora — der für P1 relevante Pfad ist ungemessen. Analyzer (R1): `analyzer_pipeline_short_de` **3,68 µs** vs. EN 1,34 µs; `german_morph_tokenizer_sample` 5,55 µs.
- **Scope:** `benches/text_bench.rs` (neue Gruppe `bm25_query`), `src/tokenizer.rs`, `src/morphology/{compound_splitter,trie}.rs` (nur Allokationsabbau, Semantik unverändert — Golden-Tests aus `WP-04` sind Vorbedingung).
- **Maßnahmen:** (1) Bench `bm25_query_{1,3,8}terms` über 1k/10k/100k Docs (deterministischer DE/EN-Korpus, warmer Posting-Cache) inkl. `0`-LSM-Scan-Zähler (`WAND` nutzt In-RAM-`TombstoneSet`, `WP-06`). (2) Analyzer: Tokens als `Cow<'_, str>`/Spannen in den Eingabetext, wiederverwendbarer `AnalyzerScratch` (Lowercase-/Normalisierungspuffer), Trie-Lookups auf `&str` ohne Zwischen-`String`.
- **Gate (R1):** `bm25_query_3terms` p50 ≤ **1 ms** bei 100k Docs, Skalierung 100k/10k ≤ **4×** (sublinear dank WAND); `analyzer_pipeline_short_de` ≤ **2,5 µs**; `german_morph_tokenizer_sample` ≤ **4 µs**; Golden-Tests (500/500) unverändert grün.

## §6 Definition of Done (DoD) & Quantitative Abnahme (`docs/SPEC.md` §10.2)

Ein Arbeitspaket bzw. der Abschluss von `F3.5` in `contextra-text` gilt erst als **DONE**, wenn sämtliche folgenden Prüfungen mit Exit-Code `0` nachgewiesen sind:

1. **Format, Lints & Architektur:**
   - `cargo fmt --all --check`
   - `cargo clippy -p contextra-text --all-targets -- -D warnings`
   - `0` `bincode`-Treffer (`rg -n "bincode" crates/contextra-text` = 0), `0` `TextPurger`-Treffer (`rg -n "TextPurger|text_purger" crates/contextra-text` = 0), `0` `unsafe` in `src/` (`#![forbid(unsafe_code)]`).
2. **Feature- & Build-Matrix:**
   - `./scripts/verify.sh -p contextra-text --nextest`
   - `cargo test -p contextra-text --no-default-features --features std --locked`
   - `cargo test -p contextra-text --features docid-128 --locked`
   - `cargo test -p contextra-text --all-features --locked`
   - `cargo test -p contextra-engine --locked` (Verifikation von `LayerRegistry` / `TextErasure` / `Collection::open`-Rebuild)
3. **Quantitative Abnahmeschwellen (`docs/SPEC.md` §10.2):**
   - **Insert-Skalierung:** `10_000` Docs vs. `1_000` Docs ≤ **12×** (linear durch `DeltaPostingBuffer`, kein $O(N^2)$).
   - **Query-Scans:** **0** LSM-Scans in `wand.rs` während `search_bm25` / `search_bm25_at`; **0** `BTreeSet`-Clones des Tombstone-Sets im Query-Pfad.
   - **RAM-Budget:** `ResidentPostingIndex::memory_usage_bytes() <= max_bytes` (Default **64 MiB** je Collection).
   - **Morphologie & Bench:** `compound_splitter` `min_component_len`-Check je Teilkomponente, ≥ 500-Komposita-Golden-Test und 0-Alloc-DP-Test grün; `cargo bench -p contextra-text --no-run` (mit getrennten EN/DE-Korpora) grün.
