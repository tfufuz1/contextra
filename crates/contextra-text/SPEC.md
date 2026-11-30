# SPEC.md — `contextra-text` (interne Architektur & Entscheidungen)

> Stand 2026-11-30 · HEAD `a462065` · Ring 0 / Klasse A / `beta`. Rangfolge bei Widerspruch: `docs/SPEC.md` §2 (Norm) → `capabilities.toml` → Code am HEAD → diese Datei → `API.md`/`PLAN.md`.
> `IST` = im Code verifiziert (rg/sed, Pfad:Zeile). `SOLL` = Zielzustand laut `DEC-xx`. **Kein `cargo`/`clippy`-Lauf** in der Audit-Umgebung (EXT-04): Aussagen über Kompilierbarkeit/Lint-Status sind Verdacht, bis `WP-00` sie bestätigt. Als `HYPOTHESE` markierte Befunde sind aus dem Code abgeleitet und brauchen einen reproduzierenden Test (steht im jeweiligen WP-Gate).

## 1. Befund-Register (Phase-0-Audit)
Prio: `P0` Safety/Isolation/Löschgarantie · `P1` Korrektheit/Architektur · `P2` Performance/Wartbarkeit.

| ID | IST-Befund (Evidenz) | Prio | DEC | WP |
| --- | --- | --- | --- | --- |
| F-01 | `upsert_document`/`delete_document`/`resolve_tombstones` mutieren `resident_index` **vor** Commit (`inverted/index_struct.rs:278,386-387,494,543`); Leser nutzen `resident_index.get(term)` zuerst (`wand.rs:307`) ⇒ ungecommittete/zurückgerollte Postings sichtbar | P0 | 06, 07 | 06 |
| F-02 | `search_at(seq)`: Resident-Liste hat Vorrang vor `storage.get_at_seq(plb, seq)` (`wand.rs:307` vs `:331`) ⇒ Snapshot-Isolation nur im Storage-Fallback; Resident trägt neueren Zustand (**HYPOTHESE**, Test: `tombstone_read_your_writes`-Variante mit Commit nach `seq`) | P0 | 07 | 02, 06 |
| F-03 | `rollback_stats` ruft globales `resident_index.clear()` (`index_struct.rs:646`); `rollback_to_tx` (`:769`) rührt Staged-Stats/Resident nicht an | P1 | 06 | 06 |
| F-04 | `commit_stats` erhöht Atomics vor `storage.commit` (`:584-650` vs `:759-762`); `commit_lock` nur um Serialisierung (`:623`), `put(meta:stats)` außerhalb ⇒ persistiertes `meta:stats` kann hinter Atomics zurückfallen (Commit-Reihenfolge ≠ Serialisierungsreihenfolge); Fehler in `storage.commit` lässt RAM-Drift; N/avgdl als drei getrennte Atomics (Lese-Fenster) | P0 | 08 | 06 |
| F-05 | WAND-Tombstone-Präfix per `take_while(b != b'0')` (`wand.rs:295-298`): Namespace mit `0` kürzt Präfix ⇒ Über-Scan fremder Namespaces (Isolation/Performance) | P1 | 09 | 05 |
| F-06 | Präfix `format!("__txt:{}:", namespace)` ohne Escaping (`index_struct.rs:~76-80`): `a` ist Präfix von `a:b`; `resolve_tombstones` trennt per `split(':')` (`:450`), Term-Invariante „kein `:`“ nirgends erzwungen | P1 | 09 | 05 |
| F-07 | Jeder Upsert schreibt `pl:{term}:{doc}` **und** komplettes `plb:{term}` neu (`index_struct.rs:~380-392`) ⇒ O(df)-Write-Amplification; Legacy-Schlüssel enthalten Term+Doc im Klartext | P1 (Amplification P2) | 18 | 05, 11 |
| F-08 | `TextErasure::purge` und Scanner-Erase-Pfad decken nur `plb:`/`pl:`/`meta:stats` (`erasure.rs:100-260`, `scanner.rs:~225-255`); `tbs:{doc}:{term}` (Term-Klartext!), `fw:`, `dl:` bleiben (`dl/fw` nur über Engine-Resolver `scope_keys_for`) | P0 | 10 | 08 |
| F-09 | Erase-Maske in drei Kopien (`TextErasure.erased_docs`, `InvertedIndex.erased_docs`, `TextScanner.erasure_scope`); `erased_all` wird nie zurückgesetzt (`erasure.rs:91` einziger Schreiber) | P1 | 11 | 08 |
| F-10 | `TextScanner::run_positive_control` **schreibt** Canary in den Live-Store (Namespace `scratch_canary_pctl`, `TxId(999_999_999/998)`, `scanner.rs:134-180`), Cleanup-Fehler verworfen (`drop(cleanup_res)`); Port-Vertrag: „verändert niemals persistente Daten“ (`ports/src/scanner/mod.rs:66`); feste TxIds können mit echten kollidieren | P0 | 12 | 08 |
| F-11 | `futures::executor::block_on` in `scanner.rs` (`:78`, 6 Aufrufe) und `purge.rs`: Deadlock-/Starvation-Risiko auf Tokio-Worker (insb. `current_thread`) | P1 | 13 | 08, 09 |
| F-12 | `TextPurger`: `let _ = storage.delete(..)` verwirft Fehler (`purge.rs:~318-320`), nicht atomar, nicht crash-sicher, `#[deprecated]`, 0 Workspace-Konsumenten; `staged_terms` hat nur hier einen Nutzer (`purge.rs:460`) | P1 | 13 | 09 |
| F-13 | `Language` nicht persistiert; `Custom` ≡ `DefaultTokenizer` (`index_struct.rs:83-86`); `GermanMorphTokenizer::try_new().unwrap_or_default()` schluckt Fehler (`:83`); `Analyzer::fingerprint` (`tokenizer.rs`) ungenutzt ⇒ Re-Open mit anderer Sprache = stiller Qualitätsverlust | P1 | 14 | 03, 07 |
| F-14 | `BM25MorphIndex` hält `tokenizer`, nutzt ihn nicht (`morph_index.rs`; Tokenisierung hart `Language::German`) | P2 | 16 | 10 |
| F-15 | `Bm25Scorer` doppelt: `text/src/lib.rs` und `engine/src/adapters/text.rs`; beide ohne Produktiv-Konsument (rg) | P2 | 16 | 10 |
| F-16 | `MemoryTextIndex::insert` aktualisiert nur Terme des **neuen** Textes; alte Terme bleiben; nach `remove`+`insert` fällt der Tombstone, alte Postings werden wieder sichtbar (`memory_index.rs` Insert-Schleife) (**HYPOTHESE**, Test trivial) | P1 | 04 | 04 |
| F-17 | `MemoryTextIndex`: je Schreiboperation Voll-Klon aller `BTreeMap`s, N/avgdl O(N) neu | P2 | 05 | 04 |
| F-18 | `raw_id = id.0 as DocIdRaw`, `DocId::new(key.0 as _)`, `df as u32` (`memory_index.rs`): stille Trunkierung `u128→u64` ⇒ Kollisionen | P1 | 03 | 02, 04 |
| F-19 | `IndexSnapshot` mit `pub`-Feldern; `Index<DocKey,str>` **und** `Index<DocId,str>` ⇒ Typinferenz-Zwang (README nutzt Turbofish) | P2 | 05 | 04 |
| F-20 | Features `serde`,`tracing`,`experimental`,`bm25f`,`ports-compat`,`std` ohne `cfg`-Wirkung (rg 0 Treffer); `bm25f`-Doku „opt-in“ vs unbedingter Export; `docid-128` wird nicht an `contextra-types/docid-128` weitergereicht | P1 | 02 | 01 |
| F-21 | `LOCAL_MAX_SEARCH_K=10_000` (`types.rs`) vs `contextra_types::MAX_SEARCH_K=1_000` (`types/src/types/domain/misc.rs:90`) | P2 | 15 | 02 |
| F-22 | Produktiv-Slicing trotz Workspace-`indexing_slicing=deny`: `index_struct.rs:249,260,266,341,456,461,469,522`; `purge.rs:142,234`; `scanner.rs:232,239,244,299`; `erasure.rs:113,144,159,214`; `wand.rs` (`&dl_bytes[..]`) — **Verdacht**, nicht per `clippy` bestätigt | P1 | 20 | 00, 06, 07, 08 |
| F-23 | R-7: `#[tracing::instrument(skip(self, text))]` auf `upsert_document(tx, doc_id, ..)` loggt IDs (`index_struct.rs:315`); Baseline-Eintrag „G-3 `text/inverted/index_struct.rs` 1“ (`docs/SPEC.md:470`) | P1 | 20 | 07 |
| F-24 | Doku-Drift: crate-`AGENTS.md` verweist auf nicht existente `docs/contextra-text-SPEC.md`; README nennt `tools/export_crate.py` (nicht in `tools/`); `lib.rs`-Kopf (HOTSPOTS `Bm25Scorer::*`, „TextIndex … fully async“) veraltet; Manifest `may_depend_on=[ports,types]` vs `capabilities.fragment.toml` (`[]`, transitional) | P2 | 19 | 01 |
| F-25 | `TextErasure` nirgends verdrahtet (rg außerhalb `text`: 0 Treffer; MSA §5.3/K-48); `tests/text_erasure_conformance.rs` = 2 Smoke-Tests; testkit-Konformanz (`c1…c7,k1,k2`) nicht eingebunden | P1 | 11 | 08 (+EXT-01/02) |
| F-26 | `TextErasure.erased_docs` ist RAM-only; Wiederherstellung nur über Port-Replay von `on_gate` (Vertrag, `ports/src/erasure.rs:554`) — kein Defekt, aber Invariante muss getestet werden | P2 | 11 | 08 |
| F-27 | `contextra-bench` hat `contextra-text` als Dependency ohne Quellnutzung (rg `benchmarks`: 0 Treffer) | P2 | – | EXT-03 |
| F-28 | `engine/src/adapters/mod.rs:6` `pub mod text` ohne Verwender | P2 | 16 | EXT |
| F-29 | `upsert_document` leitet `is_update` aus committetem `dl:` ab (`StorageEngine::get` ohne `TxId`); zwei Upserts derselben `doc_id` in einer Tx ⇒ `docs_delta` kann doppelt zählen (**HYPOTHESE**) | P1 | 06 | 06 |
| F-30 | Konkurrierende Txs auf demselben Term kodieren `plb:` beim **Staging** aus dem geteilten, mutablen Resident-Zustand voll ⇒ Lost-Update/Ghost-Postings (Folge von F-01) (**HYPOTHESE**) | P0 | 06 | 06 |
| F-31 | Modulzyklus `domain ⇄ morphology`: `domain/mod.rs` → `morphology::normalize_umlauts`; `morphology/compound_splitter.rs` → `domain::*` | P2 | 21 | 03 |
| F-32 | Zwei Kompilat-Universen: Typ-Identität von `DocId`/`Error` wechselt mit `types-compat` (`posting_list.rs:21-26`, `bm25.rs:22-25`, `tokenizer.rs`); `--no-default-features`-Build ist im Crate durch kein Gate belegt (CI nicht geprüft) | P1 | 01 | 00, 01 |
| F-33 | Erase-Statistik nicht idempotent: Stats-Tx (`erasure.rs:~236-258`) committet vor `progress.record(stats_applied=true)`; Crash/Fehler dazwischen ⇒ Resume zählt `dl:` der noch vorhandenen Scope-Docs erneut ab (`dl:` wird erst später im Store-Schritt gelöscht) | P1 | 10 | 08 |

## 2. Entscheidungsprotokoll (`DEC-xx`, final)
Format: **Problem → Entscheidung → Verworfen & Trade-off → Invariante/Konsequenz.**

**DEC-01 Schicht-/Feature-Topologie.** Problem: Klasse-A-Kern und Port-Adapter in einer Crate; `capabilities.toml` (`[ports,types]`) vs Fragment (`[]`, transitional, Welle 6); `default` zieht Port-Welt; `ports-compat` ist Alias (F-24, F-32). → **Eine Crate, zwei Schichten:** Kern (`contract,error,traits,types,bm25,tokenizer,morphology,domain,posting_list,memory_index`) ohne `contextra_*`-Import; Port-Adapter (`inverted,erasure,wand,stream,Bm25Scorer`) strikt hinter `cfg(feature="types-compat")`. `types-compat` bleibt kanonischer Gate-Name (27+19 Verwendungen), `ports-compat` Alias, `default` unverändert (engine/db nutzen Workspace-Dependency ohne `default-features=false`). Die Kern-Welt wird per CI-Gate `cargo check -p contextra-text --no-default-features --features std` und `cargo test … --no-default-features` abgesichert. Entfernung der internen Kanten bleibt Welle 6 (außerhalb dieses Plans). → Verworfen: Crate-Split `contextra-text-core` (Regel 2 verlangt `capabilities.toml`+SPEC §3.1+Anhang A, ändert engine/db/bench-Manifeste, kein Nutzen vor Welle 6); `default=[“std”]` (bricht engine/db sofort). → INV-T9.

**DEC-02 Feature-Hygiene.** Problem: F-20. → `bm25f` wird echtes Gate (`BM25F`, `FieldWeight`, `FieldId`, `score_term_bm25f`; Tests mit `required-features`/`#![cfg]`); `serde`,`tracing`,`experimental` werden gelöscht (Abhängigkeiten sind ohnehin unbedingt; **vorher** `rg 'contextra-text.*features'` über Workspace + `fuzz/Cargo.toml` + `tools/` zeigt 0 Nutzer); `std` bleibt als dokumentiertes No-op; `docid-128 = ["contextra-types?/docid-128"]`. → Verworfen: Features „implementieren“ (kein Nutzen, `tracing`/`serde` sind Pflicht-Deps). Trade-off: `--features serde` bricht für Fremdnutzer (Reife `beta`, 0 Workspace-Nutzer). → Konsequenz: `unexpected_cfgs=deny` bleibt erfüllt.

**DEC-03 ID-Konvertierung fail-closed.** Problem: F-18. → Ein kanonischer Helfer `types::raw_from_key(DocKey)->Result<DocIdRaw, TextError>` (`InvalidInput` wenn `key.0 > DocIdRaw::MAX`); `MemoryTextIndex` und alle `From`-Brücken nutzen ihn; `df`/`N` als `u32::try_from` mit Sättigung **und** Fehlerpfad bei > `u32::MAX` Dokumenten (`CapacityExceeded`). `From<types::DocId> for contextra_types::DocId` bleibt (bei Gleichheit der Breite verlustfrei; sonst `TryFrom`, `From` nur unter `cfg` gleicher Breite). → Verworfen: u128 überall (Speicher ×2 in Postings). → INV: keine `as`-Casts zwischen ID-Breiten im Crate (clippy `cast_possible_truncation` auf `deny` für diese Module).

**DEC-04 `MemoryTextIndex`-Update/Remove-Semantik.** Problem: F-16. → Snapshot hält zusätzlich `forward: BTreeMap<DocKey, Arc<[String]>>` (sortierte eindeutige Terme). `insert` auf existierende ID = atomar `remove_postings(alte Terme \ neue Terme)` + Upsert + Tombstone löschen; `remove` markiert Tombstone (Postings bleiben bis `compact`, Suchpfad filtert). `compact` entfernt Postings über `forward` (O(Σ Terme der Tombstones)) statt Vollscan. → Verworfen: Dokument-Replace nur dokumentieren (falsche Treffer). Trade-off: ~1 `Arc<[String]>` je Dokument. → INV-T11: Treffermenge eines Snapshots == Treffermenge einer Neuaufbau-Referenz über die aktiven Dokumente (Differenztest).

**DEC-05 `MemoryTextIndex`-Snapshotstruktur.** Problem: F-17, F-19. → Strukturelles Teilen: `postings: BTreeMap<String, Arc<Vec<Posting>>>`, nur berührte Terme werden kopiert; `active_docs`, `total_len` inkrementell geführt (kein O(N)-Neuberechnen); `IndexSnapshot`-Felder privat, Zugriff über `epoch()`, `len()`, `search()`, (`inspect`) Rohsicht. `Index<DocId,str>` bleibt (Rückwärtskompatibilität). Single-Writer bleibt `&mut self` (Trait eingefroren). → Verworfen: `im`/persistente Collections (neue Dritt-Abhängigkeit in Klasse A), `ArcSwap` (neue Dep, `RwLock<Arc<..>>` genügt). Breaking: `IndexSnapshot`-Felder (0 Workspace-Konsumenten).

**DEC-06 Staging-Overlay statt Resident-Schreiben.** Problem: F-01, F-03, F-29, F-30. → `InvertedIndex` führt je `TxId` ein `TxOverlay { docs: BTreeMap<DocId, DocDelta{ new_terms: Option<Vec<(String,u32)>>, new_len: Option<u32>, old_terms: Vec<String>, old_len: u32 }>, term_deltas: BTreeMap<String, TermDelta{ upserts: Vec<Posting>, removes: Vec<DocId> }>, stats: StagedStatsChange, postings_staged: usize }`. `upsert_document`/`delete_document` lesen den Vorzustand aus **Overlay → committetem Storage** (löst F-29), schreiben `dl:`/`fw:`/`tbs:` in die Storage-Tx, **berühren `resident` nicht** und kodieren **kein** `plb:`. Erst `commit(tx)` baut unter `CommitGate` (DEC-08) je berührtem Term `plb:` = committete Basisliste ⊕ Delta, schreibt es in dieselbe Storage-Tx (löst F-30). `rollback(tx)` verwirft nur das Overlay; `rollback_to_tx(id)` verwirft alle Overlays mit `tx ≥ id` + `storage.rollback_to_tx`. Grenzen: `MAX_STAGED_TRANSACTIONS=10_000` (bleibt), neu `MAX_STAGED_POSTINGS_PER_TX=1_000_000` (kalibrieren, WP-06-Gate) ⇒ `InvalidInput`. → Verworfen: Resident-Index abschaffen (jede Suche liest `plb:` aus LSM: Latenz-Regression, kein Gate belegt); globales Staging-Lock (blockiert parallele Txs). Trade-off: Commit-Pfad wird teurer (Liste einmal je Term), Staging billiger (kein Voll-Encode je Doc). → INV-T1.

**DEC-07 Snapshot-Lesepfad (Dirty-Fence).** Problem: F-02. → `ResidentPostingIndex` speichert je Term `(Arc<PostingList>, published_seq: u64, fenced: bool)`. API (additiv, WP-02): `get_valid(term, max_seq: Option<u64>) -> Option<Arc<PostingList>>` liefert `Some` **nur** wenn ¬`fenced` ∧ (`max_seq` = `None` ∨ `max_seq ≥ published_seq`); `fence(&[String])`, `unfence(&[String])`, `publish(term, list, seq)`, `load(term, list, seq_at_read)`. Laden aus Storage immer per `get_at_seq(plb, S)` mit **vorab** gelesenem `S = last_seq_no()` und `published_seq = S`; historische Lesungen (`max_seq < published_seq`) nehmen den Storage-Pfad und **füllen den Resident nicht**. Commit-Protokoll (unter `CommitGate`): `fence(touched)` → `storage.commit(tx)` → bei `Ok`: `publish(touched, neue Listen, last_seq_no())`; bei `Err`: `unfence(touched)`. → Verworfen: Resident nur für `max_seq=None` (Snapshot-Leser verlieren Cache komplett), Versionierte Resident-Listen pro Seq (RAM). Trade-off: kurzes Fenster zwischen `fence` und `publish`, in dem Leser den Storage-Pfad nehmen (korrekt, nur langsamer). → INV-T2.

**DEC-08 Commit-Gate, Stats-Atomik, Lazy-Load.** Problem: F-04. → `commit_lock: parking_lot::Mutex<()>` wird durch `CommitGate(tokio::sync::Mutex<()>)` ersetzt (darf über `.await` gehalten werden; `await_holding_lock=deny` bleibt erfüllt). Corpus-Statistik als **ein** Wert `RwLock<Arc<CorpusStats{docs,tokens,avg_x1000}>>`; Leser lesen genau einen Snapshot (kein Torn-Read zwischen N und avgdl). Commit: unter `CommitGate` `next = current ⊕ overlay.stats`, `put(meta:stats, next)` in dieselbe Storage-Tx, nach `storage.commit` Ok erst `swap(next)`; bei Fehler unverändert (kein Drift). `load_stats()` bleibt `pub`; zusätzlich `ensure_stats_loaded()` (`tokio::sync::OnceCell`) vor erster Suche/Upsert/Commit ⇒ „Re-Open ohne `load_stats`“ ist kein Fußangel mehr. `commit_lock()`-Accessor: `#[deprecated]`, entfällt mit `TextPurger` (WP-09). Memory-Ordering: Publish = `Release` (Lock-Release), Lesen = `Acquire` (Lock-Acquire); keine `SeqCst`-Mischung. → Verworfen: `commit_lock` als `parking_lot` über `.await` (Lint-Verstoß), Stats per Atomics + Seqlock (Komplexität ohne Nutzen). Trade-off: Text-Commits pro Collection serialisiert (de facto bereits „Single-Writer“ laut IST-Doku). → INV-T3.

**DEC-09 Namespace-/Schlüsselisolation.** Problem: F-05, F-06. → Präfix `__txt:{esc(ns)}:` mit `esc`: `%`→`%25`, `:`→`%3A` (Identität für alle Namen ohne diese Zeichen ⇒ **keine Migration** üblicher Collections; Namen mit `:` waren bereits mehrdeutig). WAND-Tombstone-Präfix wird aus `tombstone_key_helper(DocId::new(0), "")` per `strip_suffix(b"0:")` gewonnen (statt `take_while`), kein Signaturwechsel. Terme mit `:` oder NUL werden beim **Indizieren** abgelehnt/ersetzt? → **abgelehnt**: `upsert_document` filtert solche Tokens nicht still, sondern ersetzt `:` im Term durch `\u{1F}`?? — **entschieden:** Termkodierung in Schlüsseln `enc(term)` (`:`→`%3A`, `%`→`%25`); `fw:` speichert den **unkodierten** Term (bincode). Alle `tbs:`/`pl:`/`plb:`-Bauer und Parser laufen über genau ein Paar `enc/dec` in `inverted/keys.rs` (neu, intern). → Verworfen: Verbot per Tokenizer (Tokenizer ist austauschbar, Invariante nicht beweisbar), Längenpräfix-Format (Formatbruch). Migration: Terme ohne `:`/`%` unverändert ⇒ Fixture-Test „alte Daten lesbar“. → INV-T7.

**DEC-10 Erasure-Residualien & Idempotenz.** Problem: F-08, F-33. → Die Text-Schicht räumt **alle** Schlüsselklassen des Scopes selbst: `plb:`, `pl:`, `tbs:{doc}:*` (Präfix-Scan je Doc), und im **letzten** Schritt atomar in **einer** Storage-Tx: `meta:stats`-Korrektur + Löschen von `dl:{doc}`, `fw:{doc}` der Scope-Docs. `dl:` dient als „noch nicht gezählt“-Marker ⇒ Resume nach Crash zählt nie doppelt (löst F-33). Cursor-Phasen: `0` Seiten, `1` Final-Tx (idempotent: fehlende Schlüssel = Erfolg). `scope_keys_for` bleibt (Engine-Resolver darf doppelt löschen; idempotent) und wird um Doku „Layer löscht selbst“ ergänzt. Scanner meldet `tbs:`, `dl:`, `fw:`, `plb:`, `pl:` als Residual, wenn der Schlüssel den Scope-Doc oder (bei `whole_collection`) irgendein Schlüssel des Namespaces betrifft. → Verworfen: Resolver-only (Kopplung, `tbs:` ungedeckt, verletzt I-8 „Scope-Treue“), Marker-Key `er:{doc}` (Doc-ID bliebe als Residual). Trade-off: Final-Tx größer (O(|Docs|)); Seitenbildung per `terms_per_tx` unverändert, Final-Tx wird bei > `terms_per_tx` Docs in Chunks `(dl,fw)` + **zuletzt** Stats geschrieben (Stats nach allen `dl:`-Löschungen ist falsch ⇒ Stats-Delta wird pro Chunk mit dessen `dl:`-Löschung verrechnet). → INV-T4, INV-T10.

**DEC-11 Maske SSOT, Lebenszyklus, Verdrahtung.** Problem: F-09, F-25, F-26. → Neue interne Struktur `ErasureMask { docs: RwLock<Arc<BTreeSet<DocId>>>, all: AtomicBool }` (Datei `inverted/mask.rs`), **einzige** Kopie, gehalten im `InvertedIndex`; `TextErasure` und `TextScanner` referenzieren sie (`Arc<ErasureMask>`). `erased_all`/`docs` leben so lange wie die Index-Instanz (Collection-Name-Wiederverwendung nur nach `ErasureState::Completed`, `ENTSCHEIDUNGEN.md` D-§„Collection-Name“ ⇒ neue Instanz ⇒ frische Maske). `std::sync::RwLock` in `erasure.rs` entfällt (parking_lot, kein Poisoning ⇒ Fehlerpfad `mask_lock_poisoned` entfällt). **Verdrahtung ist nicht Teil dieser Crate** (EXT-01: Engine E3/K-48); die Crate liefert eine verdrahtungsreife API + `contextra-testkit`-Konformanz (`c1…c7,k1,k2`) als dev-Kante (EXT-02, Regel-2-Triple). Bis EXT-02 freigegeben ist, laufen lokale Konformanztests mit crate-eigener `LayerFixture`-Nachbildung. → Verworfen: Maske persistieren (Port garantiert Replay von `on_gate`), Maske im Layer statt im Index (Index muss auch ohne Layer filtern). → INV-T5-Nachbar: Maske wirkt vor jedem Treffer-Return.

**DEC-12 Scanner ohne Schreibzugriff.** Problem: F-10. → Residual-Erkennung wird zu einer **reinen Funktion** `fn classify(entry:(&[u8],&[u8]), scope:&ScopeView)->Residual` über Eintragslisten. Positivkontrolle: synthetische Canary-Einträge (im RAM gebaut, mit den realen Key-Buildern aus `inverted/keys.rs`) laufen durch **dieselbe** `classify`-Funktion; schlägt sie nicht an ⇒ `Err(Internal)`. Kein `put/delete/commit` im Scanner (Test: Zähl-Mock-Storage mit `assert_eq!(writes, 0)`). → Verworfen: Canary im Live-Store (F-10), separater In-Memory-`StorageEngine` (≈150 LoC Produktiv-Mock, deckt die Lese-Pfad-Fehler nicht ab). Trade-off: Positivkontrolle prüft die Klassifikation, nicht den Storage-Lesepfad (letzterer propagiert Fehler per `?`). → INV-T5.

**DEC-13 Sync-over-Async-Brücke & `TextPurger`-Auslauf.** Problem: F-11, F-12. → (a) `LayerScanner::scan_units` ist synchron (Port, nicht änderbar hier): die Brücke wird zu **einer** Funktion `run_blocking(fut)`: `Handle::try_current()` ok ∧ `runtime_flavor()==MultiThread` ⇒ `block_in_place(|| handle.block_on(fut))`; ok ∧ `CurrentThread` ⇒ `Err(Internal("scan requires multi-thread runtime"))` (fail-closed statt Deadlock); keine Runtime ⇒ `futures::executor::block_on`. (b) `TextPurger`, `text_purger`, `PurgeReport`, `purge.rs` und `staged_terms` werden **entfernt** (bereits `#[deprecated]`, 0 Konsumenten, Fehler-verwerfend, nicht atomar); Test-Migration auf `TextErasure`. → Verworfen: Purger „reparieren“ (Doppelpflege einer zweiten, nicht resumable Löschlogik). Trade-off: Breaking für Fremdnutzer (beta). → INV-T6, INV-T10.

**DEC-14 Analyzer-Identität.** Problem: F-13. → `Tokenizer` erhält `fn id(&self)->&str { "anonymous" }` (Default-Methode, nicht-breaking); `DefaultTokenizer="default/1"`, `GermanMorphTokenizer="german-morph/1"` (Version bei Wörterbuch-/Algorithmuswechsel erhöhen). `InvertedIndex` schreibt bei erster Tx `meta:analyzer = bincode{language, tokenizer_id}` (gleiche Storage-Tx wie `meta:stats`); `load_stats`/`ensure_stats_loaded` prüft: Key fehlt ⇒ adoptiert aktuellen Wert (**Migration ohne Bruch**); Key vorhanden ∧ ungleich ⇒ `Err(ContextraError::Storage("analyzer mismatch: stored=…, configured=…"))`. `try_new_with_language(..)->Result<Self>` meldet Tokenizer-Initfehler; der infallible Konstruktor bleibt (Engine nutzt ihn) und markiert Fallback über abweichende `id()` (`german-morph/fallback`) ⇒ Mismatch-Erkennung greift. `Language::Custom` ohne Tokenizer ⇒ `id()="anonymous"` ⇒ Re-Open ohne `with_tokenizer` ist ein Mismatch. → Verworfen: Sprache im Key-Präfix (Formatbruch), Fingerprint der `AnalyzerPipeline` (`InvertedIndex` nutzt `Tokenizer`, nicht `Analyzer`). Persistenzformat-Änderung (additiv) ⇒ Fixture-Test alt→neu. → INV-T8.

**DEC-15 Fehler- und Limit-Modell.** Problem: drei Fehlerwelten (`contract::Error` eingefroren/ungenutzt, `TextError` Kern, `ContextraError` Port) und zwei `MAX_SEARCH_K` (F-21). → `contract::Error` bleibt unverändert (SPEC §4), **keine** neue Verwendung (Lint-Gate per `rg`). Kern-Welt: ausschließlich `TextError`. Port-Welt: ausschließlich `ContextraError`. Die verlustbehaftete Abbildung `TextError→ContextraError` bleibt, wird in `error.rs` dokumentiert und per Test fixiert. `LOCAL_MAX_SEARCH_K=10_000` (Kern, Doc „SPEC §11.3“) und `MAX_SEARCH_K=1_000` (Port) bleiben **bewusst** verschieden; Randtests je Welt (`k=limit+1`). → Verworfen: Vereinheitlichung (ändert Kern-Vertrag oder Port-Verhalten ohne Nachweis). → Konsequenz: `stream.rs`-Doku nennt 1000 korrekt.

**DEC-16 Fassaden-Rückbau.** Problem: F-14, F-15, F-28. → `contextra_text::Bm25Scorer` und `BM25MorphIndex` werden `#[deprecated]` (WP-10) und ein Release später entfernt; `InvertedIndex` implementiert `TextIndex` bereits direkt. Die Engine-Kopie (`adapters::text::Bm25Scorer`) ist Engine-Eigentum (EXT, Hinweis). → Verworfen: sofortiges Löschen (Regel „Deprecation-Zyklus“), Weiterpflege des morphologischen Index ohne Nutzen. → Konsequenz: README/Beispiele nutzen `InvertedIndex`.

**DEC-17 Lock-Hierarchie.** → Strikte Ordnung `L0 CommitGate (async) → L1 staged(Mutex<HashMap<TxId,Arc<TxOverlay>>>) → L2 resident(RwLock) → L3 Blätter {erasure_gate RwLock, mask RwLock, scanner.target Mutex, stats RwLock}`. Regeln: (1) nur L0 darf über `.await` gehalten werden; (2) L1–L3 nie über `.await`; (3) kein Zurück in eine höhere Ebene; (4) Overlay-`Arc` wird unter L1 geklont, außerhalb gearbeitet; (5) Storage-Aufrufe nie unter L1–L3. Verifikation: `clippy::await_holding_lock` (deny, Workspace) + Konkurrenztest (WP-06). → INV-T6.

**DEC-18 Persistenzformat.** Problem: F-07. → **Phase A (WP-05):** Legacy-`pl:{term}:{doc}` wird **nicht mehr geschrieben** (nur noch `plb:`); Lesefallbacks (`ensure_term_loaded`, WAND-Fallback, `TextErasure`-Legacy-Scan, `resolve_tombstones`) bleiben bis zu einem Marker `meta:fmt=2` + Migrationslauf (Außerhalb: Welle 6). Das halbiert Schreibvolumen je Posting und entfernt die Term+Doc-Klartextschlüssel als Neu-Residual. **Phase B (WP-11, P2, zurückgestellt):** Delta-Segmente (`plb:{term}` Basis + `pld:{term}:{seq}` Deltas, Merge in `compact_terms`) gegen O(df)-Amplification; **Go/No-Go erst nach** `WP-08` (Erase deckt neue Schlüssel) **und** Benchmark-Beleg (`benches/text_bench.rs`, `tests/write_amplification.rs`) — bewusst nicht jetzt, um Formatwechsel vor stabiler Löschschicht zu vermeiden. → Verworfen: B sofort (zweiter Formatwechsel + Erase-/Scanner-/WAND-Änderung gleichzeitig). → Konsequenz: Root-Regel 3 (Fixture, Migrationstest, Kompatibilitätsnachweis) greift in WP-05.

**DEC-19 Doku-SSOT.** Problem: F-24. → Diese fünf Dateien sind die crate-lokale Detailspezifikation; die tote Referenz `docs/contextra-text-SPEC.md` entfällt (neue `AGENTS.md`). Fakten leben einmal: Öffentliches ⇒ `API.md`; Internes/Entscheidungen/Befunde ⇒ `SPEC.md`; Arbeit ⇒ `PLAN.md`; Zustand ⇒ `STATUS.md`; Regeln ⇒ `AGENTS.md`. `lib.rs`-Kopfkommentar (FILE-CONTEXT) wird in WP-01 synchronisiert.

**DEC-20 Logging R-7 & Lint-Konformität.** Problem: F-22, F-23. → `#[tracing::instrument(skip_all)]` **ohne** Felder auf allen Funktionen mit `doc_id`/`query`/`term` (Baseline-Eintrag „G-3 `text/inverted/index_struct.rs` 1“ wird gestrichen, Ratsche nur senken); jedes Produktiv-Slicing (`&x[a..b]`, `x[i]`) wird durch `.get(..)` + Fehlerabbildung ersetzt; Gate `cargo clippy -p contextra-text --all-targets -- -D warnings`. Wo `clippy` nicht läuft (EXT-04), gilt `rg`-Gate aus `PLAN.md` WP-00. → Verworfen: `#[allow(clippy::indexing_slicing)]` (Root-Regel 9: Befunde nicht verstecken).

**DEC-21 Modulzyklus `domain ⇄ morphology`.** Problem: F-31. → `normalize_umlauts` und Stoppwort-Tabelle wandern in das Blattmodul `src/normalize.rs` (`pub(crate)`), `morphology::{normalize_umlauts,get_german_stopwords,is_german_stopword}` bleiben als Re-Exports (öffentliche Pfade unverändert). `domain` importiert nur `normalize`; `morphology` importiert `domain` und `normalize`. → Verworfen: `domain` in `morphology` verschieben (öffentlicher Pfad `domain::*` bricht).

## 3. Modul- & Abhängigkeitsgraph
### 3.1 IST (Imports aus `use crate::…`)
| Modul | Verantwortung | Interne Importe (IST) | Interne Exporte |
| --- | --- | --- | --- |
| `lib` | Fassade, `Bm25Scorer` | alle Module | siehe `API.md §3.3` |
| `contract`, `error`, `types`, `traits` | Klasse-A-Verträge | `traits→error`, `types`(+`contextra_types` bei compat) | `pub` |
| `bm25` | Scoring | `error` | `pub` |
| `tokenizer` | `Tokenizer`, `AnalyzerPipeline` | `error`, `morphology` (Splitter) | `pub` |
| `morphology/*` | Zerlegung, Stoppwörter, Trie | `domain` (Zyklus!) | `pub` |
| `domain/*` | Fachwortschatz | `morphology::normalize_umlauts` (Zyklus!) | `pub`, `pub(crate) parse_domain_resource` |
| `posting_list` | `Posting`, `PostingList`, `ResidentPostingIndex` | `error`, `types` | `pub` |
| `memory_index` | `MemoryTextIndex` | `bm25, contract, error, posting_list, tokenizer, traits, types` | `pub` |
| `wand` | Block-Max-WAND | `bm25, posting_list, inverted` (nur Tests/Typen) | `pub` |
| `inverted/index_struct` | `InvertedIndex` | `inverted::types`, `posting_list`, `tokenizer`, (`wand`) | `pub(crate)` Felder/Helfer |
| `inverted/{scanner,purge}` | Scanner / Purger | `index_struct`, `posting_list`, (`types`) | `pub` |
| `inverted/morph_index` | `BM25MorphIndex` | `index_struct`, `morphology` | `pub` |
| `erasure` | `TextErasure` | `inverted::{InvertedIndex,TextScanner}`, `posting_list` | `pub` |
| `stream` | `Bm25CandidateStream` | `inverted` | `pub` |

### 3.2 SOLL (nach WP-03…WP-10)
```
contract  error  types ─┐            normalize (neu, Blatt)
traits ── error          │             ▲        ▲
bm25 ── error            │       domain ┘        │
posting_list ── error,types      morphology ─────┘ (→ domain, normalize)
tokenizer ── error, morphology, normalize
memory_index ── bm25, contract, error, posting_list, tokenizer, traits, types      [KERN-WELT ≙ ohne contextra_*]
────────────────────────────── cfg(types-compat) ──────────────────────────────
inverted/keys (neu) ── (Blatt: enc/dec/Key-Builder)
inverted/mask (neu) ── (Blatt)
inverted/types ── (Blatt)
wand ── bm25, posting_list
inverted/index_struct ── keys, mask, types, posting_list, tokenizer, wand, bm25
inverted/scanner ── index_struct, keys, mask, posting_list
erasure ── index_struct, scanner, keys, mask, posting_list
stream ── index_struct
```
**Verbotene Abhängigkeiten:** (1) Kern-Welt → `contextra_*` oder `inverted/erasure/wand/stream`; (2) `wand → inverted` (Wand bekommt alles über Parameter/Closures; IST-Import prüfen und entfernen); (3) `inverted/keys|mask|types` → irgendein Nicht-Blatt; (4) `domain → morphology` (Zyklus, DEC-21); (5) `erasure ↔ scanner` bidirektional (Scanner kennt Layer nicht); (6) neue interne Crate-Kanten ohne Regel-2-Triple; (7) `contract::Error` in neuem Code; (8) `unsafe` (Workspace `deny`, Crate `forbid`).

## 4. Daten-Ownership & Zustandsmaschinen
### 4.1 Schlüsselraum (SSOT) — Präfix `__txt:{esc(ns)}:` (`default` ⇒ `__txt:default:`, identisch zum generischen Format)
| Schlüssel | Wert | Eigentümer | Zustand | Erase-Klasse |
| --- | --- | --- | --- | --- |
| `meta:stats` | `bincode(TextIndexMetadata{docs,tokens,avg_x1000})` | `commit` (DEC-08) | IST/SOLL | korpusweit |
| `meta:analyzer` | `bincode{language, tokenizer_id}` | erste Tx (DEC-14) | **neu** | korpusweit |
| `dl:{doc}` | `u32` LE (Doc-Länge) | Upsert/Delete | IST | doc-gebunden (Layer **und** Resolver) |
| `fw:{doc}` | `bincode(Vec<String>)` sortiert, eindeutig | Upsert/Delete | IST | doc-gebunden; enthält Term-Klartext |
| `plb:{enc(term)}` | `PostingList` V2 (`PL\x02\0`, Blöcke à 64, Block-Max-Metadaten) | `commit` (DEC-06) | IST (SOLL: nur Commit schreibt) | term-gebunden, Layer |
| `pl:{term}:{doc}` | `u32` LE (`tf`) | **Legacy** | IST schreibt; SOLL **nur lesen/löschen** (DEC-18A) | term+doc-gebunden, Layer |
| `tbs:{doc}:{enc(term)}` | leer | Upsert/Delete | IST | term+doc-gebunden (Klartext!), Layer (DEC-10) |
| `pld:{term}:{seq}` | Delta-Segment | **nur** WP-11 | zurückgestellt | – |
Doc-IDs sind dezimale ASCII-Strings (`itoa`).

### 4.2 `InvertedIndex`-Transaktions-Zustandsmaschine (SOLL)
```
Idle ──upsert/delete(tx)──▶ Staged(tx)            [Overlay+Storage-puts; resident unberührt]
Staged ──commit(tx)──▶ Committing                  [CommitGate gehalten]
Committing: fence(touched) → plb/meta:stats put → storage.commit(tx)
   ├─Ok──▶ Published   [stats-swap, resident.publish(seq), overlay drop, unfence implizit]
   └─Err─▶ Failed      [unfence, overlay bleibt für rollback(tx); stats unverändert]
Staged|Failed ──rollback(tx)──▶ Idle               [overlay drop; storage.rollback]
Staged ──rollback_to_tx(id)──▶ Idle                [alle Overlays tx ≥ id drop; storage.rollback_to_tx]
```
Crash-Matrix: **C1** vor `storage.commit` ⇒ nichts persistent (RAM verloren). **C2** während `storage.commit` ⇒ alles-oder-nichts (Storage-WAL). **C3** nach Commit, vor `publish` ⇒ Neustart: Resident leer, `load_stats` liest committeten Stand ⇒ konsistent. Resident/Overlay/Stats-Snapshot sind reine Caches ohne Durability-Anspruch.

### 4.3 Erasure-Zustandsmaschine (`TextErasure`, SOLL)
`on_gate(scope)` (RAM, idempotent): Gate installieren, Maske erweitern (`ErasureMask`), Scanner-Scope setzen. `purge(scope, cx)`: Phase 0 = Term-Seiten (`plb:`, `pl:`; je Seite eine Storage-Tx + `register_collapse`), Phase 1 = Final-Chunks (`dl:`,`fw:`,`tbs:` löschen + Stats-Delta atomar je Chunk), `Cursor = [v=1, phase, hash8, done_le8, flag]` (19 Byte, Layout unverändert; `phase` 0/1). Fehlerklassen: `Retryable` (I/O, Tx, Budget), `Permanent` (Korruption), `Cancelled`. Teilfehler sind immer `Err`; `let _ =`/`.ok()` verboten (INV-T10).

### 4.4 `MemoryTextIndex`
`RwLock<Arc<IndexSnapshot>>`; Schreiber (`&mut self`) bauen Folge-Snapshot (DEC-05) und tauschen atomar; Epoche +1. Tombstone-Menge ⇒ Suchfilter; `compact` entfernt Tombstone-Docs physisch (Postings via `forward`, DEC-04).

## 5. Concurrency-, Lock- & Durability-Modell
| Thema | Regel (SOLL, DEC-17) |
| --- | --- |
| Lock-Hierarchie | `L0 CommitGate(tokio Mutex, async) → L1 staged(Mutex) → L2 resident(RwLock) → L3 {erasure_gate, mask, stats, scanner.target}` |
| Über `.await` erlaubt | nur L0 |
| Atomics | `ErasureMask.all`: `Release`-Store/`Acquire`-Load; Stats als `Arc`-Snapshot hinter `RwLock` (kein Mehrfach-Atomic); `BoundedTopK` lokal |
| Leser | lock-arm: Stats-Snapshot (`RwLock` read, O(1)), Mask-Snapshot (Arc-Klon), Resident-`get_valid` (read) |
| Schreiber | Staging parallel pro `TxId`; Commit/Purge serialisiert (L0) |
| Durability | Text-Crate ruft **kein** fsync; Dauerhaftigkeit = `StorageEngine::commit(tx)` (WAL-first). Alle Schlüssel einer Text-Tx liegen in **einer** Storage-Tx ⇒ atomar |
| Mandanten-/Namespace-Isolation | Präfix `__txt:{esc(ns)}:` präfixfrei (INV-T7); Tenant-Auflösung außerhalb (Key-Bau `t:{tenant}:` im Store); `ReadGate.check_doc(tenant, collection, doc)` je Treffer |
| Determinismus | Ergebnis: Score ↓, `DocId` ↑; BM25 in f32 mit fixer Summationsreihenfolge (Term-Reihenfolge der Query); Tests `wand_tie_break_threshold`, `wand_differential` |
| Zero-Panic | Produktiv-`unwrap/expect/panic` = 0 (verifiziert: alle Treffer liegen in `#[cfg(test)]`-Blöcken: `tokenizer.rs:≥722`, `posting_list.rs:≥432`, `bm25.rs:≥307`, `memory_index.rs:≥459`, `lib.rs` Tests); Slicing siehe F-22 |

### Invarianten (IDs für Tests/Reviews)
`INV-T1` `resident` enthält nur committeten Zustand. · `INV-T2` Lesen bei `seq` ≡ Storage-Zustand bei `seq` (Resident nur ¬fenced ∧ `published_seq ≤ seq`). · `INV-T3` Stats-Snapshot wird erst nach erfolgreichem `storage.commit` ersetzt; `meta:stats` == Snapshot nach der Tx. · `INV-T4` Nach `purge` existiert kein Schlüssel (`dl,fw,tbs,pl,plb-Eintrag`) des Scopes mit dessen Doc-ID oder dessen exklusiven Termen. · `INV-T5` Scanner schreibt nie. · `INV-T6` Kein L1–L3-Lock über `.await`. · `INV-T7` Namespace-Präfixe präfixfrei. · `INV-T8` Persistierte Analyzer-Identität == konfigurierte, sonst fail-closed. · `INV-T9` Kern-Welt kompiliert ohne `contextra_*`. · `INV-T10` Kein verworfener Fehler in Erase-/Purge-Pfaden. · `INV-T11` `MemoryTextIndex`-Snapshot ≡ Referenzaufbau der aktiven Dokumente.

## 6. Interne Schnittstellen-Tabelle (IST → SOLL)
| Komponente | Datei | Interne Funktion/Signatur | Invarianten | Aufrufer im Crate |
| --- | --- | --- | --- | --- |
| Key-Bau | `inverted/index_struct.rs` → SOLL `inverted/keys.rs` | `key(&str)`, `key_with_id(&str, impl Into<u128>)`, `key_with_term_doc`, `key_term_prefix`, `key_batch_posting_list`, `key_tombstone` (alle `pub(crate)`); SOLL `fn enc_term(&str)->Cow<str>`, `fn dec_term(&[u8])->Result<String,_>`, `fn ns_prefix(&str)->Vec<u8>` | INV-T7; ein Paar enc/dec | `index_struct`, `scanner`, `erasure`, `purge` |
| Term laden | `index_struct.rs` | `async fn ensure_term_loaded(&self,&str)->Result<Arc<PostingList>>`; SOLL `load_committed(&self, term, max_seq)->Result<Arc<PostingList>>` | INV-T2 | `upsert_document`, `delete_document`, `rewrite_posting_lists`, `resolve_tombstones` |
| Staging | `index_struct.rs` | `fn stage_stats_change(&self, TxId, StagedStatsChange)->Result<()>`; SOLL `fn overlay(&self, TxId)->Arc<TxOverlay>` | INV-T1, DEC-06 | `upsert_document`, `delete_document` |
| Commit/Rollback | `index_struct.rs` | `pub(crate) async fn commit_stats(&self,TxId)->Result<()>`, `rollback_stats`; SOLL `commit_overlay(&self,TxId)->Result<()>` | INV-T3 | `TextIndex::commit/rollback` |
| Resident | `posting_list.rs` | IST `get/insert_list/upsert_posting/remove_posting_from_terms/remove_terms/clear`; SOLL +`get_valid/fence/unfence/publish/load` | INV-T1/T2 | `index_struct`, `wand`, `scanner`, `erasure` (`drop_resident_terms`) |
| WAND | `wand.rs` | `block_max_wand_search(...)` (siehe API §3.2) | Score ↓/`DocId` ↑; `candidate_blocked` je Kandidat | `index_struct::search_bm25_at` |
| Erase-Maske | IST: drei Kopien → SOLL `inverted/mask.rs` | `ErasureMask{docs,all}`, `fn blocks(&self, DocId)->bool`, `fn extend(&self, impl IntoIterator<Item=DocId>)`, `fn set_all()` | Maske vor Treffer-Return | `index_struct::search_bm25_at`, `erasure::on_gate`, `scanner` |
| Gate-Install | `index_struct.rs` | `pub(crate) fn install_erasure_gate(&self, Arc<dyn ReadGate>, TenantId)` | – | `erasure::on_gate` |
| Stats-Korrektur | `index_struct.rs` | `pub(crate) fn recompute_stats_after(&self,&RemovedDocStats)`; SOLL `apply_removed(&self,&RemovedDocStats)` (Snapshot-Swap) | INV-T3 | `erasure::purge` |
| Scanner | `inverted/scanner.rs` | `fn scan_units(&self,&mut ScanSession,&RequestContext)->Result<()>`; SOLL `fn classify(..)->Residual` (rein), `fn run_blocking<F>(F)->Result<F::Output>` | INV-T5, INV-T6 | `ErasureLayer::scanner()` |
| Erase-Seiten | `erasure.rs` | `async fn purge(&self,&ResolvedScope,&PurgeCx)->Result<PurgeOutcome,LayerError>`; `fn cursor(done,hash,phase,flag)->Result<Cursor,_>` | INV-T4/T10 | Engine-Treiber (EXT-01) |
| Tokenizer | `tokenizer.rs` | `trait Tokenizer { fn tokenize(&self,&str)->Vec<String>; fn id(&self)->&str /*SOLL*/ }` | DEC-14 | `index_struct`, `memory_index` |
| `MemoryTextIndex` | `memory_index.rs` | `Index<DocKey,str>::{insert,remove,search}`, `Maintain::{compact,vacuum}`; SOLL interne `fn apply(&self, Mutation)->Arc<IndexSnapshot>` | INV-T11 | – (öffentlich) |
