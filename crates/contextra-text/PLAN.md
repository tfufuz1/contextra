# PLAN.md — `contextra-text` (Implementierungsspezifikation, Rev. 10)

> **Verifizierte Basis:** Clone `e038727` (einziger Commit des Klons), Toolchain `1.89.0`, 2026-12-04.
> **Normen (Rang):** `docs/SPEC.md` (**MSA v4.0**, nicht v3.2) → `docs/ENTSCHEIDUNGEN.md` Rev. 8 → `capabilities.toml` (`contextra-text`: Ring 0, Klasse A, `may_depend_on = [ports, types]`) → Code → diese Datei.
> **Ersetzt** Rev. 8/9. Alle Verweise auf `SPEC §7.4 / §8.3 / §10.2 / v3.2` sind in diesem Dokument auf v4.0 umgestellt (§8.4 Volltext, §10.2 Gates, §4 `R-1..R-12`, §11 Arbeitsplan).
> **Leseweg:** §1 Messlage → §2 Drift → §3 Befunde → §4 Entscheidungen → §5 Arbeitspakete → §6 Tests/Messbarkeit → §7 Abnahme.

---

> **Stand 2026-12-05 (Reduktion, Basis `da0d3a48f`):** `WP-01` Schritte 1–3 umgesetzt (kein `tokio` in `[dependencies]`; Features `serde`/`tracing`/`experimental`/`ports-compat` entfernt; `docid-128` weitergeleitet). Entfernt: `BM25MorphIndex`, `PassthroughTokenizer`, `TokenReductionMetrics`, `Trie`/`TrieNode`, `is_german_stopword`, `compact_terms`, `rewrite_posting_lists`, die `new()` der Tokenizer. Damit erledigt: `A-09`, `N-18` (Anteil `spawn_blocking`), `A-08` (Anteil `BM25MorphIndex`). Die Ist-Tabellen unten beschreiben den Stand davor.

## 1. Verifizierte Messlage (selbst gemessen, nicht übernommen)

| Prüfung | Ergebnis |
| --- | --- |
| `cargo nextest run -p contextra-text --locked` | **226/226 grün**, 1 skipped, 36,0 s. Langsamster Test: `test_high_frequency_term_resident_index_performance` **35,9 s** (Rev. 9 nannte 180-s-Timeout; heute kein Timeout, aber 99 % der Laufzeit in einem Test = Skalierungssymptom, siehe `N-07`). |
| `cargo clippy -p contextra-text --all-targets --locked -- -D warnings` | **grün** (Rev. 8 „99 + 224 Fehler" ist überholt). |
| `cargo fmt -p contextra-text -- --check` | **grün**. |
| `cargo check -p contextra-text --no-default-features --features std` | grün. |
| **`cargo check -p contextra-text --features docid-128`** | **ROT: 7 Compile-Fehler** (`posting_list.rs:220,223,226`, `index_struct.rs:277,486`, `erasure.rs:278,490`). Das Feature ist unbenutzbar; Rev. 8 behauptete nur eine Trunkierung (`N-01`). |
| Panics im Produktionscode (`unwrap`/`expect`/`panic!`) | **0** (alle Treffer in `#[cfg(test)]`). `.ok()` auf Dekodierfehlern: `wand.rs`, `index_struct.rs:253,269-275` (`N-05`). |
| Test-Binaries | `autotests = false`, ein `[[test]] integration` (erledigt). `tests/` enthält 30 Dateien, die per `#[path]` in ein Binary gebündelt sind. |
| `bincode` | 13 Treffer in `index_struct.rs`, 3 in `erasure.rs`, 5 in `posting_list.rs`, Tests; `Cargo.toml:36`. `purge.rs`/`TextPurger` sind **bereits entfernt**. |
| `tokio` als normale Abhängigkeit | `Cargo.toml` (`tokio`), genutzt in `erasure.rs:406` (`spawn_blocking`). Widerspricht `R-5` („Ring 0 ohne tokio"). |
| Zeilenabdeckung | **nicht gemessen** (Rev. 9: 79,9 %). `WP-12` liefert den reproduzierbaren Messlauf (`cargo llvm-cov`). |

---

## 2. Drift: Rev. 8/9 gegenüber Ist

| Aussage in Rev. 8/9 | Ist | Folge |
| --- | --- | --- |
| `cargo fmt` rot, Clippy rot | grün | `WP-01` entfällt in diesen Teilen |
| `purge.rs` entfernen (`WP-02`) | bereits weg | `WP-02` = nur Härtung/Verdrahtung |
| `docid-128` „trunkiert" | **kompiliert nicht** | `WP-04` startet mit rotem Compile-Test |
| `WP-09` kommt **zweimal** vor (Tracing/Deprecations und Bench/Analyzer) | ID-Kollision | zweite wird `WP-10` |
| DAG: `WP-03` vor `WP-04..08`; `TASKS.md`: `WP-03` hängt von `WP-08` ab | Widerspruch | §5.1 legt eine Reihenfolge fest (Codecs **zuerst**, in einem Format-Cut mit `WP-06`/`WP-07`/`WP-08`-Schlüsselformaten, `AD-2`) |
| `L0 CommitGate = tokio::sync::Mutex`, `OnceCell` aus tokio | verletzt `R-5` und `capabilities.toml` | ersetzt durch `futures::lock::Mutex` (`AD-1`) |
| Schlüssel `__txt:{esc(ns)}:` mit `%`-Escaping | `contextra-engine/src/erasure/resolver.rs:29` baut `format!("__txt:{collection}:")` unescaped | Namespace wird **validiert** statt escaped (`AD-3`) |
| Gates „SPEC §10.2: Insert ≤ 12×, ≤ 1 ms bm25_query" | §10.2 v4.0 enthält nur „Analyzer kurz DE ≤ 2,5 µs"; Insert-/Query-Gates stammen aus `TASKS.md`/`AGENTS.md` | Gates bleiben, Quelle wird in §7 korrekt benannt; Änderung nur via Erratum (Regel 1) |

---

## 3. Befunde (alle am Code verifiziert; Test-First = roter Test existiert vor Fix)

Prio: **P0** Datenverlust/Korrektheit/Sicherheit · **P1** Skalierung/Wartbarkeit mit Produktwirkung · **P2** Hygiene.

### 3.1 Korrektheit & Durability

| ID | Ort | Befund | Prio | WP |
| --- | --- | --- | --- | --- |
| **N-01** | `posting_list.rs:217-226`, `index_struct.rs:271-277,477-486`, `erasure.rs:278,490` | `--features docid-128` kompiliert nicht (`u64` vs. `u128`); `Cargo.toml: docid-128 = []` leitet nicht an `contextra-types?/docid-128` weiter (dort `docid-128 = []`). `PostingList::remove` nutzt `as _`. | P0 | `WP-04` |
| **N-02** | `index_struct.rs:403-415` | **Cross-Tx-Leak in `plb:`.** `upsert_document` schreibt für jeden Term die *gesamte* residente Liste (inkl. unkommittierter Postings anderer Transaktionen) als `plb:` in die eigene Tx. Tx A upsertet Doc 1, Tx B upsertet Doc 2 (gleicher Term) und committet → `plb:` enthält Doc 1. Rollback von A lässt Doc 1 als Geisterposting persistent zurück. | P0 | `WP-08` |
| **N-03** | gleiche Stelle | **Lost Update.** Zwei parallele Txs schreiben dasselbe `plb:{term}` (Last-Commit-Wins); die Postings der anderen Tx gehen verloren, sofern der Store keinen Write-Write-Konflikt auf diesem Schlüssel erzwingt (nicht Teil des Text-Vertrags). | P0 | `WP-07/08` |
| **N-04** | `index_struct.rs:606-661` | **Statistik vor Commit.** `commit_stats` verändert `total_docs/total_tokens/avg` (Atomics) *bevor* `storage.commit(tx)` läuft (`:802-805`). Schlägt der Commit fehl, bleiben die Zähler falsch; `staged_stats` ist bereits entfernt. Zusätzlich wird `meta:stats` aus den globalen Atomics berechnet: zwei parallele Txs können in vertauschter Reihenfolge committen → **persistierter Wert veraltet** (A schreibt `docs=1`, B `docs=2`, B committet zuerst). | P0 | `WP-08` |
| **N-05** | `index_struct.rs:253,557`, `wand.rs` (`decode_compact(..).ok()`, `parse().ok()`) | Dekodierfehler → stilles Weiterlaufen: korrupte `plb:` fällt auf Prefix-Scan zurück, korrupter Forward-Index in `delete_document` (`if let Ok`) → **Geisterpostings bleiben bestehen**, Löschung scheint erfolgreich (Verstoß P4). | P0 | `WP-03/06/08` |
| **N-06** | `index_struct.rs:665-670` | `rollback_stats` leert **den gesamten** `resident_index`; `rollback_to_tx` (`:812`) tut nichts mit RAM-Zustand → nach Savepoint-Rollback bleiben Dirty-Postings sichtbar. | P0 | `WP-08` |
| **N-07** | `index_struct.rs:381-415,428-445` | `O(df)`-Rewrite je Term je Insert (`encode_compact` + `put plb:`): Aufbau von n Dokumenten mit häufigem Term = `O(n²)` (Symptom: 35,9-s-Test). | P1 | `WP-07/08` |
| **N-08** | `wand.rs:295-302` | `take_while(b != b'0')`: Namespace/Collection mit `'0'` (`col_0`, `tenant_10`) verkürzt den Prefix → Scan erfasst Tombstones **fremder** Collections (Mandanten-Leck, P4). Zusätzlich 1 LSM-Scan je Query. | P0 | `WP-06` |
| **N-09** | `wand.rs:340` | Fallback-Scan mit `u64::MAX` verletzt Snapshot-Isolation (P3), ist unter `max_seq` historisch falsch. | P0 | `WP-06` |
| **N-10** | `index_struct.rs:715-716`, `wand.rs` | `search_at(seq)` nutzt **aktuelle** `total_docs/avg_doc_len`. IDF/avgdl hängen damit vom Zeitpunkt des Aufrufs, nicht vom Snapshot ab → gleiche Query, gleicher `seq`, unterschiedliche Scores/Ränge nach späteren Commits (bricht Determinismus `R-3`/Rev. 9 „Snapshot-Test"). | P0 | `WP-08` |
| **N-11** | `wand.rs` (`!is_latest`-Pfad) | Historischer Pfad liest **latest** Posting-Cache und filtert nur über `dl:`-Existenz: Dokumente, die nach `seq` **gelöscht** wurden, fehlen im Ergebnis (Cache kennt sie nicht mehr); pro Kandidat und Term 2 `get_at_seq` (Kosten `O(Kandidaten × Terme)` Storage-Reads). | P0 | `WP-06/08` |
| **N-12** | `wand.rs` (`pivot_doc_id + 1`, `advance_to(+1)`) | Überlauf bei `DocIdRaw::MAX` (Debug: Panic-Pfad; Release: Wrap → Endlosschleife). | P1 | `WP-06` |
| **N-13** | `wand.rs` (Pivot `accum_max_score > threshold`) | Strikt-`>` verwirft Kandidaten mit Score **==** Schwelle und kleinerer `DocId`; Tie-Break „DocId ↑" (`R-3`) wird dadurch nicht garantiert. Differential-Test deckt Gleichstand nur punktuell ab. | P1 | `WP-06` |
| **N-14** | `index_struct.rs:79-83` | `namespace == "default"` ist ein toter Sonderfall (identischer Präfix); Namespace mit `:` erzeugt mehrdeutige Schlüssel (`pl:{term}:{id}` und `tbs:{id}:{term}` werden per `split(':')` zerlegt → Term mit `:` wird abgeschnitten). | P1 | `WP-03/06` |
| **N-15** | `index_struct.rs:86` | `GermanMorphTokenizer::try_new().unwrap_or_default()` verschluckt Initialisierungsfehler → still anderer Tokenizer als persistierte Daten. Kein `meta:analyzer`-Check → Wechsel Sprache/Tokenizer macht den Index stillschweigend inkonsistent. | P0 | `WP-08` |
| **N-16** | `index_struct.rs:356-379` | `upsert` liest `dl:` per `storage.get` (committed Stand) statt tx-lesend: zwei Upserts desselben Dokuments **in einer Tx** zählen `docs_delta` doppelt, sofern der Store eigene Writes nicht liefert. Muss per Test festgelegt (`WP-12`), Fix: Overlay ist Lesequelle. | P1 | `WP-08` |
| **N-17** | `erasure.rs` `on_gate` | Scanner-Scope wird mit `docs_for(scope)` statt mit der akkumulierten Menge `next` überschrieben (Rev. 8-Befund; am Code erneut zu verifizieren, roter Test zuerst). | P0 | `WP-02` |
| **N-18** | `erasure.rs:406` | `tokio::task::spawn_blocking` im Ring-0-Crate (R-5); `scanner.rs:79-83` `futures::executor::block_on` in synchronen Methoden → Deadlock-Risiko bei Aufruf aus Single-Thread-Runtime. | P1 | `WP-01/02` |

### 3.2 Skalierung, Speicher, Architektur

| ID | Ort | Befund | Prio | WP |
| --- | --- | --- | --- | --- |
| **A-01** | `posting_list.rs:358-430` | `ResidentPostingIndex`: unbegrenzt, kein Byte-Budget, `stats().memory_usage_bytes = 0` (`index_struct.rs:836`). Verletzt P2/`D-55`. | P0 | `WP-07` |
| **A-02** | `wand.rs:420-430` | `effective_df`: je Term lineare Schleife über **alle** Tombstones mit `String`-Suffixvergleich = `O(T·|tbs|)` je Query. | P1 | `WP-06` |
| **A-03** | `index_struct.rs:724` | `erased_docs.read().clone()` (Arc-Klon je Query, akzeptabel) – aber `candidate_blocked` ruft `gate.check_doc` je Kandidat; muss in Messung (`bm25_query`) sichtbar sein. | P2 | `WP-10` |
| **A-04** | `domain/mod.rs:17` ⇄ `morphology/compound_splitter.rs:3-5` | Modulzyklus `domain → morphology → domain`. | P1 | `WP-04` |
| **A-05** | `compound_splitter.rs:232-236` | `min_component_len` nur gegen Gesamtlänge; DP nutzt hartes `>= 2`. | P1 | `WP-04` |
| **A-06** | `benches/text_bench.rs:50-67` | `p_en` analysiert deutsche Texte; keine Query-Benches; keine Skalierungsbenches. | P1 | `WP-10` |
| **A-07** | `memory_index.rs:56-69,260,264,274` | `pub`-Felder in `IndexSnapshot`; Voll-Klon der `BTreeMap` je `insert`; Update hinterlässt alte Terme (Geistertreffer); `list[pos]`, `id.0 as DocIdRaw`. | P1 | `WP-05` |
| **A-08** | `lib.rs`, `inverted/morph_index.rs` | Redundante Wrapper `Bm25Scorer`/`BM25MorphIndex`; veraltete Doku (`bincode`, `contextra-db`); `#[tracing::instrument(skip(self, query))]` loggt `doc_id`/`text`-nahe Argumente (PII). | P2 | `WP-09` |
| **A-09** | `Cargo.toml` | Tote Features `serde = []`, `tracing = []`, `experimental = []`; `serde` als Dep nur für `TextIndexMetadata`; `ports-compat` Alias ohne Nutzen; `regex` nur wenn genutzt (per `rg` prüfen, sonst entfernen); `itoa` wird mit BE-Schlüsseln überflüssig. | P2 | `WP-01/03` |
| **A-10** | `fuzz/Cargo.toml` | `[lints] workspace = true` ohne Workspace → `cargo fuzz build` bricht (`TASKS.md` `B-04`). | P1 | `WP-01` |
| **A-11** | `inverted.rs:1-10` | Veraltete Kopfkommentare (`i:`/`f:`-Keys, „TARGET < 20 µs", Messwerte ohne Beleg); `#![allow(deprecated)]` auf Modulebene verdeckt echte Deprecations. | P2 | `WP-09` |

---

## 4. Architekturentscheidungen (final)

**AD-1 Runtime-Freiheit.** Das Crate hängt weder von `tokio` (außer `dev-dependencies`) noch von `rt`-Features ab. Async-Serialisierung via `futures::lock::Mutex` (bereits Abhängigkeit, runtime-agnostisch). `spawn_blocking` in `erasure.rs` entfällt: Dekodieren/Filtern einer Posting-Liste ≤ `MAX_POSTINGS_PER_LIST` (100 M Grenze → neu: 4 M) ist CPU-bound in µs–ms; die Zerlegung erfolgt in Chunks à 64 Terme mit `cx.cancelled()`-Check dazwischen. `scanner.rs`-`block_on`: Wenn `LayerScanner` synchron ist, bleibt `futures::executor::block_on`, Pflichttest `scanner_in_current_thread_runtime` (`WP-02`); fällt er rot aus, wird der sync-Einstieg in `contextra-engine` per `spawn_blocking` aufgerufen und im Crate nur ein async-Pfad angeboten.

**AD-2 Ein einziger Format-Cut (`TFV2`).** Alle Persistenzänderungen (CTM2, CTF2, CTA1, Delta-Key-Layout, BE-Doc-IDs, Posting-Wert-Format) gehen in **einem** Release mit **einem** Marker `meta:fmt = b"TFV2"` (4 B). Fehlt er bei nicht-leerem Index oder weicht er ab → `ContextraError::Serialization("FormatIncompatible: text …")`; `Collection::open` baut den Textindex aus den primären Dokumenten neu auf (`SPEC §4 R-7`, Regel 3). Kein Legacy-Read, kein Fallback. Begründung: ein Cut statt drei (CTM2/CTF2, Schlüssel, Delta) spart drei Rebuilds und drei Migrationsnachweise.

**AD-3 Schlüsselraum.** Namespace wird in `InvertedIndex::try_new*` **validiert** (nicht leer, ≤ 128 B, nur `[A-Za-z0-9._-]`, kein `:`/`%`); damit bleibt `contextra-engine/src/erasure/resolver.rs:29` (`__txt:{collection}:`) unverändert gültig und `__txt:a:` ist nie Präfix von `__txt:ab:`. Alle Builder zentral in `inverted/keys.rs`:

| Schlüssel | Layout | Wert |
| --- | --- | --- |
| `meta:fmt` | `P"meta:fmt"` | `b"TFV2"` |
| `meta:stats` | `P"meta:stats"` | `CTM2` (28 B): `b"CTM2" ‖ total_docs u64le ‖ total_terms u64le ‖ sum_doc_lens u64le` |
| `meta:analyzer` | `P"meta:analyzer"` | `b"CTA1" ‖ lang u8 ‖ id_len u16le ‖ id_utf8` |
| `dl:` | `P"dl:" ‖ doc_id_be` | `len u32le` |
| `fw:` | `P"fw:" ‖ doc_id_be` | `CTF2`: `b"CTF2" ‖ count u32le ‖ [len u32le ‖ utf8]*` |
| `pl:` (Delta) | `P"pl:" ‖ term_len u16be ‖ term_utf8 ‖ doc_id_be` | `tf u32le ‖ doc_len u32le` |
| `plb:` | `P"plb:" ‖ term_utf8` | `PL\x02\0`-Liste (`tf`, `doc_len` als Varint), **nur vom Merge geschrieben** |
| `tbs:` | `P"tbs:" ‖ doc_id_be ‖ term_len u16be ‖ term_utf8` | leer |

`doc_id_be` = 8 B (`u64`) bzw. 16 B (`docid-128`) big-endian → Schlüsselordnung = numerische Ordnung, Längenpräfix für Terme macht Parser total (kein `split(':')`, kein UTF-8-`lossy`). Term-Obergrenze 255 B (Tokenizer-Vertrag, sonst `InvalidInput`).

**AD-4 Snapshot-Regel (SR-1).** Jede RAM-Struktur (Cache-Eintrag, Delta-Posting, Tombstone, `CorpusStats`) trägt `valid_from`/`seq` = Commit-Seq der Änderung und repräsentiert den *neuesten* Stand. Ein Read mit `max_seq` nutzt sie nur, wenn `max_seq >= valid_from`; sonst fällt er für diesen Term auf `storage.get_at_seq(plb)` + `scan_prefix_at(pl-delta-prefix(term), seq)` zurück (ungecacht, keine Cache-Vergiftung). `search_*` verwendet **nie** `u64::MAX` (`P3`); `None` wird zu `published_seq` aufgelöst.
`CorpusStats` wird zusätzlich in einem Ring der letzten **64** Commits (`BTreeMap<u64, Arc<CorpusStats>>`) gehalten; ältere Snapshots lesen `meta:stats` per `get_at_seq` (löst `N-10`).

**AD-5 Schreibpfad (Staging, `O(1)`, kein Dirty-Read).**
`upsert/delete` schreiben nur: `storage.put/delete(tx, dl|fw|pl-delta|tbs)` und `TxOverlay` (Arc, je `TxId`). Es wird **nie** `plb:` in einer Nutzer-Tx geschrieben (löst `N-02/03/07`). Overlay ist Lesequelle für `dl`/`fw` derselben Tx (löst `N-16`).
`commit(tx)`: (1) `CommitGate` (futures-Mutex) nehmen; (2) `meta:stats` aus `CorpusStats_alt + overlay.delta` berechnen und `put(tx, …)`; (3) `storage.commit(tx).await`; (4) **nur bei Ok**: `seq = storage.last_seq_no()`, `DeltaPostingBuffer.push(seq, …)`, `TombstoneSet.apply(seq, …)`, `CorpusStats`-Swap, Cache `publish(seq)`; (5) bei `Err`: Overlay bleibt für `rollback`, RAM unverändert. Statistik wird damit unter dem Gate in Commit-Reihenfolge fortgeschrieben (löst `N-04`).
`rollback(tx)` / `rollback_to_tx(tx_id)`: Overlay(s) `tx >= tx_id` verwerfen; kein `clear()` (löst `N-06`).
Merge (`flush`/`compact_terms`/Schwelle 4 096) schreibt `plb:` in **eigener** Merge-Tx unter dem Gate aus `plb(at last merge) ⊕ delta(committed) ⊖ tombstones`, löscht verarbeitete `pl:`-Delta-Schlüssel und `tbs:`-Schlüssel, publiziert danach neuen Cache-Eintrag.

**AD-6 Tombstones.** `TombstoneSet { docs: BTreeMap<DocId, u64 /*deleted_at_seq*/>, pairs: BTreeMap<(DocId, Box<str>), u64> }` hinter `parking_lot::RwLock`; einmalig in `ensure_loaded()` über **konstruktiven** Präfix `P"tbs:"` geladen. Lesen: `is_dead(doc, term, seq)`; `dead_in_list(term, list, seq) -> u32` iteriert über die Liste (nicht über alle Tombstones): `O(|list|·log T)` → mit `pairs`-Index je Term nur über betroffene Paare. Kein Storage-Zugriff in `wand.rs` für Tombstones (Gate: 0 Scans, 0 Gets).

**AD-7 Cache (SIEVE).** `PostingCache` mit `max_bytes` (Default 64 MiB je Collection; Konfiguration später aus `ResourceBudget`, `D-55`), exakte Byte-Buchführung (`key.len() + list.heap_bytes() + NODE_OVERHEAD`), SIEVE-Hand mit `visited`-Bit, Übergrößen-Einträge (`> max_bytes/4`) werden **nicht** gecacht (Bypass), `memory_usage_bytes()` exakt. Eintrag: `{ list: Arc<PostingList>, valid_from: u64 }`. `get(term, max_seq) -> Option<Arc<PostingList>>` mit SR-1. Kein Fencing nötig, weil Publish erst nach erfolgreichem Commit erfolgt.

**AD-8 Fehlerpolitik.** Jeder Dekodierfehler in persistierten Daten → `ContextraError::Storage("corrupt <key-class>: <grund>")` mit Schlüsselklasse (ohne Nutzerinhalt). **Kein** `.ok()`, kein Fallback-Scan, kein `if let Ok` über Dekodierern (Lint-Gate `rg '\.ok\(\)' src/inverted src/wand.rs src/posting_list.rs src/erasure.rs` = 0).

**AD-9 Lock-Hierarchie (final, ersetzt Rev. 8 §3.2).**
`L0 CommitGate` (`futures::lock::Mutex<()>`, einziger Lock über `.await`) → `L1 staged` (`parking_lot::Mutex<BTreeMap<TxId, Arc<TxOverlay>>>`) → `L2 cache` (`parking_lot::RwLock<PostingCache>`) → `L3` Blätter, untereinander nie gleichzeitig: `tombstones`, `delta`, `stats_ring`, `erased_docs`, `erasure_gate`. `await_holding_lock = deny` (Workspace-Lint) erzwingt die Regel; zusätzlich `debug_assert`-Rangprüfung über `LockRank` (nur `cfg(debug_assertions)`, Muster wie im Store).

**AD-10 Messbarkeit im Code.** `InvertedIndex::metrics() -> TextMetrics` (Relaxed-Atomics, immer an, < 2 ns je Zähler): `storage_gets`, `storage_scans`, `cache_hits/misses/evictions`, `cache_bytes`, `delta_postings`, `delta_flushes`, `merge_bytes_written`, `tombstones_live`, `wand_docs_evaluated`, `wand_blocks_skipped`, `decode_errors`. Alle Gates aus §7 werden **über diese Zähler** geprüft, nicht über Zeitmessung allein.

---

## 5. Arbeitspakete

### 5.1 Reihenfolge und Datei-Ownership

```text
WP-12 (Test-Infrastruktur) ─┐
WP-01 (Hygiene) ────────────┼─▶ WP-02 (Erasure) ─▶ WP-03 (Format TFV2: keys.rs, codecs.rs, bincode raus)
                            │                              │
                            │          ┌───────────────────┼───────────────┐
                            │          ▼                   ▼               ▼
                            │       WP-04 (docid-128,   WP-05 (Memory-  WP-06 (Tombstones+WAND)
                            │        normalize, split)    Index)              │
                            │          │                                      ▼
                            │          └────────────▶ WP-07 (Cache + Delta) ─▶ WP-08 (Tx/Commit/Stats)
                            │                                                    │
                            └────────────────────────────────────────────────▶ WP-10 (Bench) ─▶ WP-09 (Doku/Deprecations) ─▶ WP-11 (Abnahme)
```

`WP-03` ist das einzige Paket, das das Schlüssel-/Wertformat ändert (`AD-2`); `WP-06..08` setzen darauf auf und ändern **kein** Format mehr. `TASKS.md`-Zeile „`WP-03` hängt von `WP-08`" wird entsprechend korrigiert.

| WP | Phase | Neue Dateien | Geänderte Dateien | Gelöscht |
| --- | --- | --- | --- | --- |
| `WP-12` | F0.5 | `tests/support/{counting_storage,fault_storage,oracle}.rs` | `tests/integration.rs` | – |
| `WP-01` | F0.5 | – | `Cargo.toml`, `fuzz/Cargo.toml`, `src/erasure.rs` (spawn_blocking), `src/inverted.rs` (`allow(deprecated)`) | tote Features |
| `WP-02` | F1.2 | – | `src/erasure.rs`, `src/inverted/scanner.rs`, `tests/text_erasure_conformance.rs` | – |
| `WP-03` | F1.5 | `src/inverted/{keys,codecs}.rs`, `tests/fixtures/text/*.bin` | `Cargo.toml`, `src/inverted/{types,index_struct}.rs`, `src/erasure.rs`, `src/posting_list.rs`, `src/inverted/scanner.rs` | `bincode`, `itoa` |
| `WP-04` | F3.5 | `src/normalize.rs`, `tests/fixtures/compounds_de.tsv` | `src/types.rs`, `src/posting_list.rs`, `src/domain/mod.rs`, `src/morphology/*`, `Cargo.toml` | – |
| `WP-05` | F3.5 | – | `src/memory_index.rs`, `src/error.rs` | – |
| `WP-06` | F3.5 | `src/inverted/tombstones.rs` | `src/wand.rs`, `src/inverted.rs` | Fallback-Scan, `take_while` |
| `WP-07` | F3.5 | `src/inverted/delta_buffer.rs`, `src/posting_cache.rs` | `src/posting_list.rs` | `ResidentPostingIndex` (ersetzt) |
| `WP-08` | F3.5 | `src/inverted/{tx_overlay,stats,metrics}.rs` | `src/inverted/index_struct.rs`, `src/erasure.rs`, `src/tokenizer.rs`, `src/stream.rs` | `commit_lock`, `staged_*`, `recompute_stats_after` |
| `WP-10` | F3.5 | `benches/{bm25_query,insert_scaling}.rs` | `benches/text_bench.rs`, `src/tokenizer.rs`, `src/morphology/{compound_splitter,trie}.rs` (nur Allokationen) | – |
| `WP-09` | F3.5 | – | `src/lib.rs`, `inverted/morph_index.rs`, `*.md` | – |
| `WP-11` | F3.5 | `scripts/text_gates.sh` | – | – |

Jedes WP: ein PR, Rot-vor-Grün (`R-12`: Gate wird einmal absichtlich gebrochen, roter Lauf im PR-Bericht), Gate = `./scripts/verify.sh -p contextra-text` + paketspezifisch.

### `WP-12` Test-Infrastruktur (zuerst; macht alles Weitere messbar)
1. `CountingStorage<S>`: Wrapper um den Mock-Store, zählt `get`, `get_at_seq`, `scan_prefix`, `scan_prefix_at`, `put`, `delete`, `commit` getrennt (`AtomicU64`), Methode `snapshot()`/`delta_since()`.
2. `FaultStorage<S>`: deterministische Fehlerinjektion (`fail_nth(op, n)`, `fail_key_prefix`, `torn_commit` = Commit liefert `Err`, Daten bleiben unsichtbar) für Crash-/Fehlerpfad-Tests (Regel 4).
3. `Oracle`: Referenzimplementierung (naive Liste von `(seq, op)`; BM25 per Brute-Force über `bm25.rs`) für modellbasierte Proptests: beliebige Folge `upsert/delete/commit/rollback/savepoint/flush/compact/search_at(seq)` → Ergebnis `==` Oracle (Treffer **und** Reihenfolge; Scores mit `1e-6` relativer Toleranz). Läuft 256 Fälle im PR, 10 000 nightly (`PROPTEST_CASES`).
4. **Messlauf Abdeckung:** `cargo llvm-cov nextest -p contextra-text --locked --summary-only`, Ergebnis nach `evidence/text-coverage-<datum>.txt`; Gate ab `WP-11`: Zeilen ≥ 90 %, `wand.rs`/`posting_list.rs`/`inverted/*` ≥ 95 %.
- **Gate:** Hilfen selbst getestet; ein Mutationslauf (`cargo mutants -p contextra-text -f wand.rs -f posting_list.rs`) zeigt ≥ 80 % getötete Mutanten **nach** `WP-06/07`.

### `WP-01` Hygiene & Build-Matrix (F0.5)
1. `Cargo.toml`: `tokio` aus `[dependencies]` entfernen (nur `[dev-dependencies]`, Features `macros, rt, time, test-util`); Features `serde`, `tracing`, `experimental`, `ports-compat` löschen (Nutzung vorher per `rg 'feature = "(serde|tracing|experimental|ports-compat)"'` = 0 belegen; `contextra-engine`/`db` per `rg` auf Feature-Nutzung prüfen); `docid-128 = ["contextra-types?/docid-128"]`; `regex` entfernen, falls `rg 'regex::' src` leer.
2. `erasure.rs:406`: `spawn_blocking` → Inline-Verarbeitung in 64-Term-Chunks mit Cancel-Check (`AD-1`).
3. `inverted.rs`: `#![allow(deprecated)]` entfernen, Kopfkommentare auf Ist-Stand (`A-11`).
4. `fuzz/Cargo.toml`: `[lints]` durch explizite Tabellen ersetzen; **neue** Targets `fuzz_posting_decode`, `fuzz_fw_decode`, `fuzz_meta_decode` (kommen mit `WP-03` scharf).
5. CI-Matrix-Skript `scripts/text_gates.sh` (Format, Clippy, Tests für `default`, `--no-default-features --features std`, `--features docid-128`, `--all-features`, `cargo deny check`, `rg`-Gates aus §7).
- **Gate:** `cargo tree -p contextra-text -e normal | rg tokio` leer; `cargo fuzz build` parst (nightly).

### `WP-02` Erasure/Scanner-Härtung (F1.2)
1. Roter Test `on_gate_accumulates_scope`: zwei gestaffelte `erase()`-Läufe → Scanner sieht Vereinigung (`N-17`).
2. `erasure.rs`/`scanner.rs`: `std::sync::RwLock` → `parking_lot` (falls noch vorhanden), `HashSet` → `BTreeSet`, Slicing → `.get(..)`, `block_on_async`-Test (`AD-1`).
3. `TextErasure::purge` entfernt je betroffenem Dokument: `dl:`, `fw:`, alle `pl:`-Delta-Schlüssel, Einträge in `plb:` (Liste neu kodiert oder Schlüssel gelöscht, wenn leer), `tbs:`; danach `drop_resident_terms` **und** Delta-/Tombstone-Bereinigung (Hook-Trait `TextRamState` aus `WP-07/08`, bis dahin `resident_index`).
4. Konformanzsuite (`tests/text_erasure_conformance.rs`): Dokument-/Collection-/Tenant-Scope; Cursor-Resume nach Abbruch an jedem Term-Index (parametrisiert); Cancel; Idempotenz (zweiter Lauf = 0 Löschungen); **Witness-Scan = 0 Restschlüssel** (`TextScanner`) über alle Schlüsselklassen; Fehlerinjektion (`FaultStorage`) mitten im Lauf → Resume vollendet.
- **Gate:** `cargo test -p contextra-text --locked`; `python3 tools/erasure_gates.py`; `cargo test -p contextra-engine --locked`.

### `WP-03` Format `TFV2` (F1.5)
1. `inverted/keys.rs` (Layout §4 `AD-3`): `KeyBuilder::new(namespace) -> Result<Self>` mit Validierung; Builder und **Parser** (`parse_pl_key`, `parse_tbs_key`) total, zero-alloc auf Slices; `Vec<u8>`-Wiederverwendung über `&mut Vec<u8>`-Varianten für den Insert-Hot-Path.
2. `inverted/codecs.rs`: `encode_meta/decode_meta` (CTM2, exakt 28 B), `encode_fw/decode_fw` (CTF2), `encode_analyzer/decode_analyzer` (CTA1), `encode_pl_delta/decode_pl_delta` (8 B), `PostingList::{encode,decode}_compact` bleibt V2.
   Decoder-Grenzen: `count <= MAX_DOC_TERMS = 1_000_000`, `count*4 <= rest`, `checked_add` bei Offsets, UTF-8 strikt, Endbyte-Gleichheit; Posting-Liste: `count <= MAX_LIST_POSTINGS = 4_000_000`, Delta > 0 ab dem zweiten, `tf >= 1`.
3. `TextIndexMetadata { total_docs, total_terms, sum_doc_lens }` + `avg_doc_len() -> f64` (aus `sum_doc_lens`, exakt, kein `x1000`-Festkomma mehr); `serde`-Derive entfällt.
4. `meta:fmt`-Marker schreiben (erste Tx) und in `ensure_loaded` prüfen (`FormatIncompatible`).
5. `bincode` aus `Cargo.toml`, Code und Tests entfernen; `deny.toml:9`-Ausnahme streichen.
- **Tests (Regel 3):** Golden-Fixtures `meta_ctm2.bin`, `fw_ctf2.bin`, `plb_v2.bin`, `pl_delta.bin`, `analyzer_cta1.bin` (byte-genau, generiert von einem `#[ignore]`-Generator-Test, im Repo eingecheckt); Korruption: Truncation an **jedem** Index, jedes Byte einzeln gekippt (Decoder darf Err oder gültig-anderen Wert liefern, **nie** panicen — Proptest 10 000 Fälle), Overflow-`count/len`, ungültiges UTF-8, Legacy-bincode-Blob → `FormatIncompatible`. Engine-Test: `Collection::open` auf Alt-Index → Rebuild, danach Suchergebnis identisch zu Neuaufbau.
- **Gate:** `rg -n bincode crates/contextra-text` = 0; `cargo deny check`; Fuzz-Targets 60 s ohne Fund.

### `WP-04` `docid-128`, Modulzyklus, Splitter (F3.5)
1. **Roter Test zuerst:** `cargo check --features docid-128` als Testschritt in `text_gates.sh`.
2. `DocIdRaw`-generische Codecs: `encode_varint(u128)`; Overflow-Check im Decoder (`shift ≤ 126`, letztes Byte ≤ 3); `Posting::doc_id: DocIdRaw`; `prev_doc_id: DocIdRaw`; `PostingList::remove(DocId)` ohne `as _` (`raw_from_key`). `types.rs`: `From`-Konvertierungen per `try_from`; Fehler → `TextError::DocIdOutOfRange`.
3. Test: DocIds `(1u128<<100)+7`, `u128::MAX-1`, Delta über 2⁶⁴, Roundtrip; **gleiche Proptests** laufen mit beiden Features (`cargo test --features docid-128`).
4. `normalize.rs` (Blattmodul: `normalize_umlauts`, `get_german_stopwords`, `is_german_stopword`); `domain` und `morphology` importieren daraus; Gate `rg 'crate::morphology' src/domain` = 0 und `rg 'crate::domain' src/morphology` darf nur `DomainVocabulary`-Traits nennen (Abhängigkeitsrichtung `morphology → domain → normalize`).
5. `compound_splitter`: `min_comp = max(min_component_len, 2)`; Early-Exit `n < 2*min_comp || n > 128`; DP-Übergang prüft **jedes** Segment (Stamm ohne Fuge) `>= min_comp`; Backtracking-Verifikation → sonst `vec![token]`.
6. Tests: (a) `with_min_length(4)` verwirft 2-/3-Zeichen-Komponenten; (b) `tests/fixtures/compounds_de.tsv` mit **≥ 500** Zeilen `Kompositum<TAB>Komponenten` (Fugen-s/-n/-en/-es, Umlaute, ß, Negativfälle ≥ 100, Rechts-/Medizin-Domänen); Test liest Datei, `assert_eq!(passed, total)`; (c) Allokationsnachweis über zählenden `#[global_allocator]` im separaten Test-Binary `alloc_profiler`: `decompose` führt ≤ 1 Allokation aus (Rückgabe-`Vec`) für ASCII, ≤ 2 für Non-ASCII; (d) Proptest: Konkatenation der Komponenten (normalisiert) = Eingabe.
- **Gate:** Tests unter beiden Feature-Sätzen; `cargo bench --no-run`.

### `WP-05` `MemoryTextIndex` (F3.5)
`IndexSnapshot` privat + Accessoren (`epoch()`, `active_docs()`, `avg_doc_len()`, `posting_count(term)`); `postings: BTreeMap<Box<str>, Arc<[Posting]>>` (strukturelles Teilen, Insert klont nur betroffene Terme); `forward: BTreeMap<DocKey, Arc<[Box<str>]>>` → Re-Insert entfernt `old \ new` (löst `A-07`); inkrementelle Zähler `active_docs`, `total_len: u64`; `.get_mut`, `raw_from_key(id)?`. Tests: Update entfernt alten Term (Geistertreffer-Regression), Epoche monoton, Zähler = Neuberechnung (Proptest gegen `Oracle`), `insert` allokiert `O(|Terme des Dokuments|)` (Allokationszähler, nicht `O(|Wörterbuch|)`).

### `WP-06` Tombstones & WAND ohne Storage-Zugriff (F3.5)
1. **Rote Tests:** (a) Collections `col_0`/`tenant_10_docs` neben `col_1` mit Tombstones → heute Fremdzählung (`N-08`); (b) Zähler-Test `CountingStorage`: `search` ⇒ `scan_prefix* == 0`; (c) korrupte `plb:` ⇒ `Err`, nicht Teilmenge (`N-05`); (d) DocId `u64::MAX` im Index ⇒ kein Überlauf/Endlosschleife (`N-12`); (e) Gleichstand an der Schwelle ⇒ kleinere DocId gewinnt (`N-13`).
2. `inverted/tombstones.rs` (`AD-6`), `load_from_storage` einmalig mit `P"tbs:"`.
3. `wand.rs`: Signatur `block_max_wand_search(lists: &[TermInput], tombstones: &TombstoneSet, blocked: impl Fn(DocId)->bool, k, seq, stats: &CorpusStats) -> WandResult` — **kein `StorageEngine`-Parameter** (rein CPU, vollständig synchron, damit ohne Mock testbar und `await`-frei). Das Laden der Listen (Cache → Storage bei SR-1-Miss) liegt in `InvertedIndex`.
4. Pivot-Auswahl `>=` statt `>` bei Gleichstand-Regel: Kandidat wird ausgewertet, wenn `upper_bound >= threshold` und (`upper_bound > threshold` oder `doc_id < worst_doc_id`); `advance_to(x)` mit `checked_add`, bei `None` Cursor erschöpft.
5. `effective_df` über `TombstoneSet::dead_in_list` (`A-02`); historischer Pfad: Listen aus `get_at_seq` + Delta-Scan, Tombstones mit `seq`-Filter (`N-11`); **keine** Pro-Kandidat-Storage-Reads.
6. Differentialtest `wand == brute_force` (Proptest, beide DocId-Breiten, mit Tombstones, mit Gleichständen, k ∈ {1, 10, > |Treffer|}).
- **Gate:** `rg -n 'scan_prefix|get_at_seq|storage' src/wand.rs` = 0 (außerhalb `#[cfg(test)]`); Zähler-Test grün.

### `WP-07` `PostingCache` (SIEVE) & `DeltaPostingBuffer` (F3.5)
1. `posting_cache.rs` (`AD-7`): Arena-basierte SIEVE-Liste (`Vec<Node>` + Index-Links, **kein** `unsafe`, keine `Rc`), Operationen `get`, `insert`, `remove`, `publish_batch(updates, seq)`, `memory_usage_bytes`. Invariante `used_bytes <= max_bytes` nach jeder Mutation (Debug-Assert + Proptest).
2. `delta_buffer.rs`: `pending: BTreeMap<Box<str>, Vec<DeltaPosting{doc_id, tf, doc_len, seq, kind: Add|Remove}>>`, `total: usize`; `push_committed`, `overlay_for(term, seq) -> impl Iterator` (merge-fähig mit Basisliste, `O(|delta|)`), `should_flush()` (`>= 4_096`), `drain_for_merge()` deterministisch (BTreeMap-Ordnung).
3. Merge-Funktion `merge_list(base: &PostingList, delta: &[DeltaPosting], dead: &TombstoneSet) -> PostingList` rein funktional (`O(|base| + |delta|)` Zwei-Wege-Merge).
- **Tests:** Budget (`max_bytes = 64 KiB` → nie überschritten, Proptest über zufällige Größen), SIEVE-Eigenschaft (Eintrag mit `visited` überlebt eine Eviction-Runde, unbesuchter nicht), Übergrößen-Bypass, SR-1 (`get(term, seq < valid_from) == None`), Merge-Äquivalenz gegen Oracle, Determinismus (zwei Läufe, identische `drain`-Reihenfolge).

### `WP-08` Transaktionen, Commit, Statistik, Lesepfad (F3.5)
Umsetzung von `AD-4/5/9/10`:
1. Struktur `InvertedIndex { core: Arc<Core> }` (ein `Arc` statt 10 Feld-`Arc`s; `Clone` trivial). `Core` enthält `storage`, `keys`, `tokenizer`, `gate: CommitGate`, `staged`, `cache`, `tombstones`, `delta`, `stats_ring`, `erasure`, `metrics`, `init: futures::lock::Mutex<bool>`.
2. `try_new_with_language(...) -> Result<Self>` (kein `unwrap_or_default`; `N-15`); alte `new*` bleiben als dünne, `#[deprecated]` Wrapper, die bei Fehler `Err` über `build()` liefern; `with_tokenizer`. Tokenizer-ID (`id() -> &'static str`, z. B. `default/1`, `german-morph/1`) in `meta:analyzer`; Abweichung → `FormatIncompatible: analyzer`.
3. `ensure_loaded()` (idempotent, an jedem öffentlichen Einstieg aufgerufen; `load_stats()` bleibt als Alias): `meta:fmt`, `meta:stats`, `meta:analyzer`, Tombstones.
4. `upsert_document`/`delete_document` nach `AD-5`; Tokenisierung + TF-Berechnung ohne `String`-Klone (`BTreeMap<&str,u32>` über `Cow`-Tokens); Schlüssel über `KeyBuilder`-Wiederverwendung. `MAX_STAGED_TRANSACTIONS` bleibt (10 000) → `InvalidInput`.
5. `commit`, `rollback`, `rollback_to_tx`, `flush`, `compact_terms`, `resolve_tombstones` nach `AD-5`; `rewrite_posting_lists` bleibt als Wrapper auf Merge für genannte Terme.
6. Lesepfad: Seq-Auflösung (`None → published_seq`), Statistik aus `stats_ring` (`AD-4`), Listen: Cache (SR-1) → sonst Storage-Load (`plb` + Delta-Scan, nur bei Miss) → `delta.overlay_for` → `TombstoneSet` → `wand`. `stats()` liefert `memory_usage_bytes = cache.memory_usage_bytes()` und `num_*` aus `CorpusStats` (kein Storage-Zugriff).
7. `#[tracing::instrument(skip_all, fields(tx = %tx.0))]` (nur numerische Tx-ID; weder `DocId` noch Text/Query).
- **Rote Tests zuerst:** (`N-02`) Tx A/B, B commit, A rollback → kein Doc 1 in Suche **und** `plb:`/Delta; (`N-04`) `FaultStorage::torn_commit` ⇒ `len()`/`stats()` unverändert; Reihenfolge-Test zweier Commits ⇒ `meta:stats` = Endzustand; (`N-06`) Savepoint-Rollback ⇒ keine Dirty-Treffer; (`N-10`) gleiche Query bei Seq s vor/nach weiteren Commits ⇒ **bitgleiche** Scores; (`N-11`) gelöschtes Doc bei alter Seq sichtbar; (`N-15`) falscher Tokenizer ⇒ `FormatIncompatible`; (`N-16`) zweimal upsert in einer Tx ⇒ `len == 1`.
- **Gate:** Skalierungstest (§6.2), Oracle-Proptest 256 Fälle, `cargo test -p contextra-engine --locked`.

### `WP-10` Benchmarks & allokationsarmer Analyzer (F3.5)
1. `benches/text_bench.rs`: EN-/DE-Korpora getrennt (je kurz/lang, vergleichbare Tokenzahl).
2. `benches/bm25_query.rs`: `bm25_query_{1,3,8}terms` × `{1k, 10k, 100k}` Dokumente (deterministischer Korpus, Zipf-Verteilung, Seed fest), warmer Cache **und** kalter Cache (Cache geleert), je Lauf Ausgabe der Zähler (`storage_scans`, `cache_hits`, `wand_docs_evaluated`).
3. `benches/insert_scaling.rs`: Batch-Insert 1k/10k (`iter_custom`, Store-Mock mit konstanter Latenz) → Verhältnis.
4. Analyzer: `AnalyzerScratch` (wiederverwendbare Puffer), Tokens als `Cow<'a, str>` bzw. Spannen, Trie-Lookup auf `&str` ohne Zwischen-`String`; Semantik durch Golden-Tests aus `WP-04` abgesichert (müssen **unverändert** grün sein).
- **Gate:** CV < 15 %, kein `SETUP_DOMINIERT` (`D-38`); Zahlen nur auf R1 absolut, sonst Verhältnisgates.

### `WP-09` Doku, Deprecations, Tracing (F3.5)
`#[deprecated]` auf `Bm25Scorer`/`BM25MorphIndex` (Nutzungsprüfung `rg` in Workspace; Wrapper bleiben bis `0.2.0`); `lib.rs`-Moduldoku auf Ist; `API.md` (`pub`-Items, Features, Formate `TFV2`), `SPEC.md` (Locks `AD-9`, Invarianten `SR-1`), `STATUS.md`, `AGENTS.md` (Lock-Hierarchie ohne tokio), `TASKS.md` (Abhängigkeitskorrektur) synchron; `rg 'instrument\(skip\(' src` = 0.

### `WP-11` Abnahme
`scripts/text_gates.sh` bündelt alle Gates aus §7 mit Exit-Code `≠ 0` bei jedem Verstoß; Ergebnis als `evidence/text-<datum>/{gates.txt,coverage.txt,bench.json}`; `PROGRESS.log`-Eintrag mit HEAD-Commit (Regel 9/10).

---

## 6. Test- und Messstrategie

### 6.1 Testpyramide (Soll)

| Ebene | Inhalt | Werkzeug | Ziel |
| --- | --- | --- | --- |
| Unit | Codecs, Keys, Cache, Delta, Merge, TombstoneSet, BM25, Splitter | `#[cfg(test)]` je Modul | Branch-nah, jede Fehlervariante |
| Eigenschaft | Roundtrip, Monotonie, Budget, Oracle-Äquivalenz, `wand == brute_force`, Korruption (nie Panic) | `proptest`, `PROPTEST_CASES` 256 PR / 10 000 nightly; Regressionsdateien eingecheckt | Invarianten aus §4 |
| Fehlerinjektion | torn commit, Fehler an n-ter Operation, Resume der Erasure | `FaultStorage` | Regel 4 |
| Nebenläufigkeit | Reader während Commit/Merge/Erase; Tx A/B | `loom` nur für Gate-/Stats-Kern (`cfg(loom)` vorhanden), sonst Multi-Thread-Stresstest mit Oracle-Prüfung | keine Dirty-Reads, keine verlorenen Updates |
| Differential | WAND vs. Brute-Force; Delta+Merge vs. Voll-Rebuild | Proptest | Ranking exakt |
| Format | Golden-Fixtures, Fuzz (`fuzz_*_decode`) | `cargo fuzz`, 60 s PR, 1 h nightly | Regel 3 |
| Mutation | `wand.rs`, `posting_list.rs`, `posting_cache.rs`, `codecs.rs`, `tombstones.rs` | `cargo mutants` | ≥ 80 % getötet |
| Allokation | `decompose`, `analyze`, `MemoryTextIndex::insert`, WAND-Hot-Path | zählender Allocator (`alloc_profiler`, eigenes Binary) | Obergrenzen in §7 |
| Abdeckung | Zeilen/Branches | `cargo llvm-cov` | ≥ 90 % gesamt, ≥ 95 % Kernmodule |

### 6.2 Messbare Verträge (Zähler statt Schätzung)

| Vertrag | Messung | Soll |
| --- | --- | --- |
| Query ohne LSM-Scan | `CountingStorage.scan_*` während `search` (Cache warm) | **0** |
| Query ohne Tombstone-Gets | `get`/`get_at_seq` auf `tbs:` | **0** |
| Cache-Budget | `memory_usage_bytes` nach 10⁶ zufälligen Inserts/Evictions | ≤ `max_bytes` |
| Insert `O(1)` Storage | `put`-Aufrufe je `upsert` mit `u` eindeutigen Termen | `== 2 + u` (`dl`, `fw`, `u × pl`), **kein** `plb:` |
| Insert-Skalierung | Zeit(10k Docs)/Zeit(1k Docs) | ≤ 12× (`TASKS.md`) |
| Rollback `O(1)` | Cache-Einträge vor/nach `rollback` | identisch |
| Snapshot-Treue | Query bei `seq s`, dann 1 000 Commits, Query bei `s` | bitgleich |
| Dekodierfehler | `metrics.decode_errors` + `Err` | jede Korruption ⇒ `Err` |

---

## 7. Abnahme (alle mit Exit-Code 0, durch `scripts/text_gates.sh`)

1. **Statik:** `cargo fmt --all --check`; `cargo clippy -p contextra-text --all-targets --locked -- -D warnings`; `cargo deny check`; `rg -n 'bincode' crates/contextra-text` = 0; `rg -n 'tokio' crates/contextra-text/src` = 0; `rg -n '\.ok\(\)' crates/contextra-text/src/{wand.rs,posting_list.rs,erasure.rs,inverted}` = 0 (Produktionscode); `rg -n 'HashMap|HashSet' crates/contextra-text/src` = 0; `rg -n 'as u64|as _' src/posting_list.rs src/types.rs src/wand.rs` = 0; `#![forbid(unsafe_code)]` bleibt.
2. **Matrix:** `cargo test -p contextra-text --locked` unter `default`, `--no-default-features --features std`, `--features docid-128`, `--all-features`; `./scripts/verify.sh -p contextra-text --nextest`; `cargo test -p contextra-engine --locked`; `cargo check --workspace --locked`.
3. **Verträge:** alle Zeilen aus §6.2.
4. **Qualität:** Abdeckung ≥ 90 % (Kernmodule ≥ 95 %); Mutation ≥ 80 %; Fuzz 60 s je Target ohne Fund; Suite-Laufzeit ≤ 20 s (kein Einzeltest > 3 s).
5. **Performance (R1, `D-38`; Quelle `TASKS.md`/`AGENTS.md`, `SPEC §10.2` nennt nur Analyzer):** `analyzer_pipeline_short_de` ≤ 2,5 µs; `german_morph_tokenizer_sample` ≤ 4 µs; `bm25_query_3terms` p50 ≤ 1 ms bei 100k Docs, 100k/10k ≤ 4×; Insert 10k/1k ≤ 12×; Cache ≤ 64 MiB. Änderungen dieser Schwellen nur per Erratum (Regel 1); Gates werden nur verschärft.
6. **Dokumentation synchron** (`WP-09`), ehrlicher Prüfbericht mit ausgeführten/nicht ausgeführten Gates (Regel 9).

---

## 8. Entschiedene Punkte (keine offenen Fragen)

| Frage | Entscheidung |
| --- | --- |
| Escaping vs. Validierung von Namespaces | Validierung (`AD-3`); Engine-Resolver bleibt unverändert |
| Mehrere Format-Cuts | Genau einer (`TFV2`, `AD-2`), kein Legacy-Read |
| tokio im Crate | Entfernt (`AD-1`); `futures::lock::Mutex` als Gate |
| Historische Reads | SR-1 + Stats-Ring 64 + Storage-Fallback (`AD-4`) |
| `plb:` Schreibrechte | Nur Merge unter Gate, nie Nutzer-Tx (`AD-5`) |
| Cache-Granularität | pro Term, Übergrößen-Bypass, SIEVE (`AD-7`) |
| `WP-09`-Doppelbelegung | zweite → `WP-10`; Reihenfolge laut §5.1 |
| Stats-Genauigkeit | exakt (`sum_doc_lens`), `avg` nur beim Lesen berechnet |
| Messung | Zähler im Code (`AD-10`) + Criterion; Gates über Zähler |