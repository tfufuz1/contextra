# contextra-text — Spezifikation: Ist-Zustand und Soll-Zustand

| | |
| --- | --- |
| **Crate** | `contextra-text` (Ring 0, Klasse A, Beta) |
| **Repository-Stand** | `tfufuz1/contextra`, HEAD `56f2fd43b` (Commit vom 2026-11-29) |
| **Dokumentstand** | 2026-11-29, Entwurf zur Freigabe |
| **Rang** | Detailentwurf (SPEC.md §2, Rang 4). Bei Konflikt gewinnt `docs/SPEC.md`; Abweichungen sind in Abschnitt 9 als Entscheidungsbedarf ausgewiesen |
| **Ziel** | Maximal stabile, robuste, saubere Implementierung; keine Widersprüche, keine blinden Flecken |

---

## 0. Lesehilfe

| Abschnitt | Inhalt | Wer liest was |
| --- | --- | --- |
| 1 | Kurzfassung und Gesamturteil | alle |
| 2 | Methode, Evidenzstufen, Grenzen dieser Analyse | Reviewer |
| 3 | Normenrahmen (was für diesen Crate verbindlich ist) | Implementierer |
| 4 | Ist-Zustand (Struktur, Datenmodell, Nebenläufigkeit) | Implementierer |
| 5 | **Befundregister** (ID, Schwere, Beleg, Soll-Verweis) | alle |
| 6 | **Soll-Zustand** (Invarianten, Architektur, Formate, Protokolle) | Implementierer |
| 7 | Verifikationskonzept (rote Tests zuerst, Gates) | QA, Implementierer |
| 8 | Arbeitspakete in abhängigkeitsgeordneter Reihenfolge | Planung |
| 9 | Widersprüche und Entscheidungsbedarf (D-T) | Owner |
| 10 | Blinde Flecken und offene Fragen (BS) | Owner |
| Anhang | Limits, Schlüsselschema, Format, Testkatalog | Implementierer |

Schweregrade folgen SPEC §5.4: **S1** falsches Ergebnis, Datenverlust, Löschzusage falsch, Panic oder Hänger im Produktionspfad · **S2** Härtung, Robustheit, Normverstoß · **S3** Hygiene.

---

## 1. Kurzfassung

### 1.1 Gesamturteil

`contextra-text` enthält solide Bausteine: BM25 mit sauberer IDF-Formel, Block-Max-WAND, einen defensiven Posting-Listen-Decoder, Property-Tests (239 Testfunktionen), zwei Fuzz-Targets. **Der Crate ist aber in seiner jetzigen Form weder transaktionssicher noch snapshot-konsistent noch normkonform.** Die Ursache ist architektonisch und nicht punktuell:

1. **Zwei unverbundene Implementierungen** teilen sich den Namen „Textindex“: `MemoryTextIndex` (autark, Copy-on-Write, synchron) und `InvertedIndex<S>` (persistent, async, über `StorageEngine`). Sie haben verschiedene Semantik (Upsert, Löschen, Statistik, Rückgabewerte, Limits) und keinen gemeinsamen Kern. Differenztests zwischen beiden existieren nicht.
2. **Ein process-weiter, veränderlicher Cache (`ResidentPostingIndex`) dient gleichzeitig als Schreibpuffer der Transaktion.** Dadurch sind ungecommittete Daten für Leser sichtbar, fremde Transaktionen verunreinigen persistierte Posting-Listen, und `search_at(seq)` ist keine Snapshot-Suche.
3. **Die Korpusstatistik hat mehrere Wahrheiten** (Atomics, `meta:stats`, Posting-lokale `doc_len`) und wird vor dem Storage-Commit veröffentlicht.
4. **Analyse ist unbegrenzt und ungeprüft:** der produktiv genutzte `Tokenizer` ist fehlerfrei-signiert und ohne Limits; die vorhandene `AnalyzerPipeline` mit Limits, Version und Fingerprint wird von keinem Index benutzt.
5. **Die Löschkette ist für den Textindex unvollständig** (Tombstone-Schlüssel mit Klartext-Termen, nicht idempotente Statistik, Placebo-Konformanztest).

### 1.2 Die zehn wichtigsten Befunde

| # | ID | Schwere | Kurzbeschreibung |
| --- | --- | --- | --- |
| 1 | T-01 | S1 | `upsert_document`/`delete_document` verändern vor dem Commit den geteilten Resident-Cache; Leser sehen ungecommittete Daten |
| 2 | T-02 | S1 | `plb:`-Batches werden aus dem geteilten Cache serialisiert; Commit von Tx A persistiert Postings von Tx B, auch wenn B zurückrollt |
| 3 | T-03 | S1 | `search_at(seq)` liest Resident-Cache und aktuelle Atomics statt Zustand bei `seq`; Legacy-Fallback scannt bei `u64::MAX` |
| 4 | T-04 | S1 | `commit()` veröffentlicht Statistik vor `storage.commit`; bei Fehlschlag bleibt Drift |
| 5 | M-01 | S1 | `MemoryTextIndex::insert` entfernt Terme früherer Versionen nicht; nach `remove` + `insert` wird das Dokument mit alten Termen wiederbelebt |
| 6 | S-01 | S1 | `pivot_doc_id + 1` in WAND läuft bei `DocId = u64::MAX` in `overflow-checks = true` in einen Panic |
| 7 | T-11 | S1 | Tombstone-Präfix per `take_while(b != b'0')`; Namespaces mit Ziffer `0` erzeugen ein falsches Scan-Präfix |
| 8 | E-01 | S1 | `tbs:{doc}:{term}` (Klartext-Term plus ID) wird weder von `scope_keys_for` noch von `TextErasure::purge` noch vom Zeugen abgedeckt |
| 9 | A-01 | S1 | Tokenisierung läuft vollständig und unbegrenzt vor jeder Limitprüfung; kein Limit für Termlänge; Terme werden zu Storage-Schlüsseln |
| 10 | N-01 | S1 | `futures::executor::block_on` im Zeugen (`TextScanner`) und Purger; Ring 0 hängt von `tokio` ab (SPEC R-5, G-1) |

### 1.3 Zielbild in acht Sätzen

1. Ein **reiner, synchroner Kern** (`core`): Analyse, Posting-Format, Scoring, WAND, Snapshot-Modell. Keine Abhängigkeit auf `tokio`, `futures`, `contextra-*`.
2. **Genau eine Semantik** für Upsert, Löschen, Statistik und Ranking; `MemoryTextIndex` wird zur **Referenzimplementierung und zum Orakel** der persistenten Variante.
3. Der persistente Adapter (`ports-compat`) schreibt **nur Transaktions-Overlays**; der Cache enthält ausschließlich **committete, unveränderliche** Listen mit Generationsprüfung.
4. Jede Suche liest Postings, Statistik und Maskierung **aus demselben Snapshot** (`seq`).
5. **Fail-closed** an allen Rändern: Limits vor Allokation, CRC-geprüfte Formate, Analyzer-Fingerprint in den Metadaten, keine stillen Fallbacks.
6. **Schlüsselschema v2** ist eindeutig kodiert (keine `:`-Mehrdeutigkeit, binäre, ordnungserhaltende Doc-IDs); Migration aus v1 ist versioniert und wiederholbar.
7. Löschung ist **vollständig und idempotent**: jeder Schlüssel, der ID oder Terminhalt trägt, hat einen Besitzer in der Löschkette; der Zeuge findet nach `Sealed` nichts.
8. **Rote Tests zuerst** für jeden S1-Befund; ein gemeinsames Orakel-, Differenz-, Crash- und Loom-Testgerüst sichert die Invarianten.

---

## 2. Methode, Evidenz und Grenzen

### 2.1 Vorgehen

Repository geklont, `crates/contextra-text` vollständig strukturell erfasst (17,8k Zeilen inklusive Tests), die tragenden Module im Quelltext gelesen: `lib.rs`, `contract.rs`, `error.rs`, `types.rs`, `traits.rs`, `memory_index.rs`, `inverted/index_struct.rs`, `wand.rs`, `posting_list.rs`, `erasure.rs`, tragende Teile von `tokenizer.rs`, `bm25.rs`, `inverted/purge.rs`, `inverted/scanner.rs`, `stream.rs`, `morphology/stopwords.rs`. Abgeglichen mit `docs/SPEC.md`, `docs/ENTSCHEIDUNGEN.md`, `capabilities.toml`, `clippy.toml`, Root-`Cargo.toml`, dem Port `contextra-ports/src/text_index.rs` und den Verwendern in `contextra-engine`.

### 2.2 Evidenzstufen

| Stufe | Bedeutung |
| --- | --- |
| **E1** | Statisch am Quelltext belegt (Datei, Funktion). Das Verhalten folgt zwingend aus dem Code. |
| **E1\*** | Statisch belegt, aber abhängig von Verhalten außerhalb des Crates (z. B. `StorageEngine`-Implementierung). Verifikation über roten Test vorgesehen. |
| **E3** | Dokumentationsaussage, nicht gegen Code geprüft. |

Alle Befunde dieses Dokuments sind **E1 oder E1\***. Sie wurden **nicht dynamisch ausgeführt**.

### 2.3 Grenzen (offen ausgewiesen)

- **Keine Rust-Toolchain in der Analyseumgebung.** `cargo test`, `cargo clippy`, `cargo deny`, Fuzzing und Benchmarks wurden nicht ausgeführt. Behauptungen über Compiler- und Clippy-Verhalten (z. B. R-1/R-3-Verstöße) sind daher Lesebefunde. Der erste Arbeitsschritt (WP-T0) ist, den Ist-Zustand dynamisch zu bestätigen und die roten Tests aus Anhang D zu schreiben.
- Nicht im Detail gelesen: `morphology/compound_splitter.rs`, `trie.rs`, `metrics.rs`, `domain/*`, die 28 Testdateien. Aussagen über Morphologiequalität sind ausdrücklich ausgenommen.
- Die Implementierungen von `StorageEngine` (Store, Mocks) wurden nicht gelesen; Befunde mit Abhängigkeit sind als E1\* markiert.
- `python3 tools/erasure_gates.py` lieferte in der Analyseumgebung keine auswertbare Ausgabe; der Gate-Stand ist unbestätigt.

---

## 3. Normenrahmen

### 3.1 Verbindliche Vorgaben für diesen Crate

| Quelle | Vorgabe | Konsequenz für `contextra-text` |
| --- | --- | --- |
| SPEC §3.1 | `text`: Ring 0 / Klasse A, Obergrenze `ports`, `types` (optional), Unsafe verboten | Im Standalone-Build null interne Abhängigkeiten |
| `capabilities.toml` | `may_depend_on = ['contextra-ports','contextra-types']` | gleiche Obergrenze wie SPEC |
| `capabilities.fragment.toml` | `may_depend_on = []` als Ziel; `transitional = [types-compat, ports-compat]`, Entfernung Welle 6 | Zielzustand ist abhängigkeitsfrei; Kanten nur als Übergang |
| SPEC R-1 | `unwrap`, `expect`, `panic`, `indexing_slicing`, `unreachable`, `todo` verboten (Tests ausgenommen) | Produktionscode ohne Panic-Pfade, ohne `[]`-Indizierung |
| SPEC R-2 | `forbid(unsafe_code)`; `allow(...)` nur mit `// allow: <ADR/Issue>` | jedes `allow` begründet |
| SPEC R-3 | `Instant::now`, `SystemTime::now`, `thread_rng`, `env::var`, `std::HashMap`, `std::HashSet` verboten (clippy `disallowed-*`) | `BTreeMap`/`BTreeSet`; Zeit nur über `Clock` |
| SPEC R-5 | Ring 0 ohne `tokio`; kein `.await` unter Sync-Lock; kein `block_on` in Erase-/Purge-Pfaden (G-1) | siehe N-01, Soll 6.2 |
| SPEC R-6 | Typisierte Crate-Fehler mit `From` an der Grenze; in Erase-/Purge-Pfaden sind `let _ =`, `unwrap_or_default()`, `.ok();` verboten (G-2); fail-closed | siehe E-03, T-09 |
| SPEC R-7 | IDs, Schlüssel, Ziele nie im Klartext in Logs/Spans; `instrument` ohne `skip` auf Funktionen mit `id`/`key` verboten (G-3) | siehe N-03 |
| SPEC R-9 | Prüfsummen: CRC-32 IEEE über `crc32fast`; Vollintegrität großer Dateien `blake3` | Posting-Format v3 mit CRC (P-01) |
| SPEC §4.3 / `traits.rs` | `Index<Id, Query>` und `Maintain` als Klasse-A-Schnittstelle | bleibt, wird aber ergonomisch bereinigt (N-11) |
| SPEC §5.5/§5.7 | `TextErasure` ist Layer; Datenort-Zeile 11 muss „geschlossen“ sein (G1, G3, Zeuge, Crash-Test) | Abschnitt 6.9 |
| Port `TextIndex` | `insert`/`delete`: „transaktional gepuffert/isoliert; vor Commit kein persistenter Schaden“ | durch T-01/T-02 verletzt |
| ENTSCHEIDUNGEN E-29/D-02 | Layering-Test als Mitglied-Test | Kantenprüfung in CI |

### 3.2 Hausregeln aus `AGENTS.md` des Crates

Snapshot-Isolation (Leser sehen unveränderliche Snapshots; Schreiber blockieren Leser höchstens O(1)); Löschung über Tombstones, physische Freigabe nur über `compact`; Scoring-Änderungen brauchen Referenzwerte und Property-Tests; Morphologie-Änderungen brauchen Vorher-Nachher-Qualitätstests; Fuzz-Targets nach jeder Tokenizer-Änderung. **Zwei dieser Regeln widersprechen dem Ist-Code und teilweise der SPEC** (siehe D-01, D-03).

---

## 4. Ist-Zustand

### 4.1 Modulkarte

| Modul | Zeilen | Zweck | Gate |
| --- | ---: | --- | --- |
| `lib.rs` | 371 | Fassade, `Bm25Scorer<S>` (Port-Adapter), Re-Exports | – |
| `contract.rs` | 38 | `Error`, `Clock`, `Rng`, `DocKey(u128)`, `Epoch(u64)` | immer |
| `error.rs` | 76 | `TextError` (String-Varianten), Konvertierung nach/von `ContextraError` | immer |
| `types.rs` | 130 | lokales `DocId` (u64 oder u128), `TextHit`, `MAX_SEARCH_K = 10_000` | immer |
| `traits.rs` | 42 | `Index<Id, Query>`, `Maintain` | immer |
| `memory_index.rs` | 507 | `MemoryTextIndex`, `IndexSnapshot` (CoW) | immer |
| `tokenizer.rs` | 1031 | `Tokenizer`-Trait, `DefaultTokenizer`, `GermanMorphTokenizer`, **`AnalyzerPipeline`** (ungenutzt) | immer |
| `morphology/*` | ~1.1k | Kompositazerlegung, Trie, Stoppwörter, Umlaut-Normalisierung | immer |
| `domain/*` | ~0.3k + Daten | Medizin-/Rechtsvokabular (Deutsch) | immer |
| `bm25.rs` | 686 | `BM25`, `BM25F`, Scoring-Funktionen | immer |
| `posting_list.rs` | 590 | `Posting`, `PostingList`, Delta-Varint-Codec, `ResidentPostingIndex` | immer |
| `wand.rs` | 901 | Block-Max-WAND über `StorageEngine` und Resident-Cache | `types-compat` |
| `inverted/*` | ~2.2k | `InvertedIndex<S>`, Scanner, Purger, Morph-Index | `types-compat` |
| `erasure.rs` | 295 | `TextErasure<S>` (Layer), `TextTxSource` | `types-compat` |
| `stream.rs` | 184 | `Bm25CandidateStream` | `types-compat` |

### 4.2 Zwei parallele Implementierungen

| Aspekt | `MemoryTextIndex` | `InvertedIndex<S>` |
| --- | --- | --- |
| Zweck | autark, Klasse A | persistent über `StorageEngine`, async |
| Id-Typ | `DocKey(u128)` (intern auf `u64` gekürzt) | `contextra_types::DocId` |
| Statistik | pro Mutation komplett neu berechnet (`f32`) | Atomics, Fixpunkt `avgdl×1000` |
| Upsert | ergänzt/überschreibt nur Terme des neuen Texts | schreibt Tombstones für weggefallene Terme |
| Löschen | Tombstone-Menge, `compact()` räumt | Posting sofort entfernt **und** Tombstone-Schlüssel |
| Rückgabe `remove`/`delete` | `Ok(bool)` | `Ok(())` |
| Suche | alle Kandidaten bewerten, voll sortieren | Block-Max-WAND, Top-k-Heap |
| Limits | `MAX_DOC_BYTES`, `MAX_DOC_TERMS`, `MAX_POSTINGS_PER_TERM` | nur `MAX_TEXT_BYTES`, `MAX_STAGED_TRANSACTIONS` |
| Snapshots | `Arc<IndexSnapshot>` | `max_seq`-Parameter, Resident-Cache ignoriert `seq` |
| Tests gegeneinander | keine | – |

### 4.3 Persistentes Schlüsselschema (Ist, `InvertedIndex`)

Präfix `__txt:{namespace}:` (Namespace `default` ist ausgeschrieben identisch).

| Schlüssel | Wert | Bemerkung |
| --- | --- | --- |
| `pl:{term}:{doc_id_dezimal}` | `tf` (u32 LE) | Legacy-Einzelposting, wird weiter geschrieben |
| `plb:{term}` | Posting-Liste, Delta-Varint (`PL\x02\x00`) oder Legacy-Bincode | pro Term eine komplette Liste |
| `dl:{doc_id}` | Dokumentlänge (u32 LE) | |
| `fw:{doc_id}` | `bincode(Vec<String>)` der eindeutigen Terme | Vorwärtsindex, enthält Terminhalt im Klartext |
| `tbs:{doc_id}:{term}` | leer | Tombstone für (Doc, Term) |
| `meta:stats` | `bincode(TextIndexMetadata)` | `total_docs`, `total_tokens`, `avg_doc_len_x1000` |

### 4.4 Nebenläufigkeit (Ist)

- `commit_lock` (`parking_lot::Mutex<()>`) wird **nur** um das Serialisieren der Metadaten gehalten, nicht um den Commit.
- `staged_stats: Mutex<HashMap<TxId, StagedStatsChange>>`; `staged_terms` wird **nie befüllt** (nur geleert).
- `resident_index: RwLock<BTreeMap<String, Arc<PostingList>>>` ist **unbegrenzt** und wird von Schreibern **sofort** verändert.
- `total_docs`, `total_tokens`, `avg_doc_len_x1000` sind drei getrennte `AtomicU64`.
- `MemoryTextIndex`: `RwLock<Arc<IndexSnapshot>>`; Mutation klont die komplette Struktur, ersetzt unter Schreib-Lock. Alle Mutatoren verlangen `&mut self`.

### 4.5 Feature-Lage (Ist)

| Feature | Wirkung im Code | Befund |
| --- | --- | --- |
| `std` | keine `cfg`-Verwendung | wirkungslos |
| `serde` | keine `cfg`-Verwendung; `serde` ist Pflichtabhängigkeit | wirkungslos |
| `tracing` | keine `cfg`-Verwendung; `tracing` ist Pflichtabhängigkeit | wirkungslos |
| `inspect` | aktiviert Rohsicht auf `MemoryTextIndex` | wirksam |
| `experimental` | keine `cfg`-Verwendung | wirkungslos |
| `bm25f` | keine `cfg`-Verwendung; `BM25F` wird unbedingt exportiert | wirkungslos, widerspricht README („strikt opt-in“) |
| `docid-128` | schaltet lokale und Raw-Breite auf `u128`; **leitet nicht an `contextra-types/docid-128` weiter** | Breitenkonflikt, siehe N-07 |
| `types-compat` (Default) | schaltet `inverted`, `wand`, `stream`, `erasure` und zieht `tokio`, `futures`-Nutzung | Default zieht Ring-0-fremde Abhängigkeiten |
| `ports-compat` | nur Alias auf `types-compat` | keine eigene Wirkung |

### 4.6 Verwender

`contextra-engine` konstruiert `InvertedIndex::new_with_language` (`collection/mod.rs:379`), ruft `load_stats()` beim Öffnen (`:657`) und enthält einen zweiten Konstruktionsort `adapters/text.rs:17` mit `InvertedIndex::new` (Englisch). `Bm25Scorer::new` kennt keine Sprache und ruft kein `load_stats`.

---

## 5. Befundregister

Jeder Befund hat eine stabile ID, Schwere, Evidenzstufe (Abschnitt 2.2), Beleg und einen Verweis auf den Soll-Abschnitt, der ihn schließt. „Beleg“ nennt Datei und Funktion, damit Zeilennummern bei Änderungen nicht veralten.

### 5.1 N — Norm, Architektur, Abhängigkeiten

| ID | Sev | Ev. | Befund | Beleg | Soll |
| --- | --- | --- | --- | --- | --- |
| N-01 | S1 | E1 | Ring-0-Crate hängt in `[dependencies]` von `tokio` ab; `futures::executor::block_on` im Zeugen und Purger; `TextErasure` nutzt `tokio::task::spawn_blocking`. Der Test `erasure_layer_has_no_blocking_executor_path` prüft nur den Quelltext von `erasure.rs` per String-Suche, nicht den eingebetteten `TextScanner`. Ein `block_on` auf einem Runtime-Worker kann hängen, wenn die Storage-Future denselben Worker braucht (G-1, K-57-Klasse). | `Cargo.toml`; `inverted/scanner.rs` (`block_on_async`), `inverted/purge.rs` (`block_on_async`), `erasure.rs`; `tests/text_erasure_conformance.rs` | 6.2, 6.9 |
| N-02 | S2 | E1\* | `std::collections::HashMap`/`HashSet` in Produktionscode (Index, Tokenizer-Stoppwörter, Morphologie) trotz `disallowed-types` in `clippy.toml`; `[..]`-Indizierung und `parts[0]` in `index_struct.rs`, `erasure.rs`, `scanner.rs` trotz `indexing_slicing = deny`. Clippy hätte das melden müssen; entweder läuft das Gate für diesen Crate nicht oder es gibt unbekannte Ausnahmen. | `inverted/index_struct.rs`, `tokenizer.rs`, `morphology/stopwords.rs`, `erasure.rs` | 6.2, 7.3 |
| N-03 | S2 | E1 | `#[tracing::instrument(skip(self, text))]` auf `upsert_document(tx, doc_id, …)` protokolliert `tx` und `doc_id` im Klartext (R-7/G-3, in der Baseline mit „index_struct.rs 1“ geführt). `search_bm25*` loggt `k` und `max_seq`, unkritisch. | `index_struct.rs` | 6.11 |
| N-04 | S3 | E1 | `#![allow(deprecated)]` in vier Dateien ohne `// allow:`-Begründung (R-2). Die deprecated `new()`-Konstruktoren verschlucken Initialisierungsfehler (`unwrap_or(Self)`). | `lib.rs`, `inverted.rs`, `inverted/scanner.rs`, `inverted/purge.rs`, `tokenizer.rs` | 6.12 |
| N-05 | S2 | E1 | Drei widersprüchliche Aussagen zur Abhängigkeitsobergrenze (SPEC §3.1: „ports, types (optional)“; `capabilities.toml`: ports, types; Fragment: `[]` als Ziel). `default` enthält `types-compat`; `ports-compat` ist nur Alias; Gating erfolgt ausschließlich über `types-compat`. Die Build-Matrix ohne Default-Features ist nicht als Gate belegt. | `Cargo.toml`, `capabilities*.toml`, `lib.rs` | 6.2, 6.12 |
| N-06 | S2 | E1 | Wirkungslose Features (`std`, `serde`, `tracing`, `experimental`, `bm25f`); `serde` und `tracing` sind Pflichtabhängigkeiten; `serde_json` wird im Code nicht genutzt (Erwähnung nur im Doc-Kommentar). `BM25F` ist unbedingt exportiert, README behauptet Opt-in. | `Cargo.toml`, `lib.rs` | 6.12 |
| N-07 | S2 | E1 | Drei Id-Typen (lokales `DocId`, `DocKey(u128)`, `contextra_types::DocId`) mit `as`-Konvertierungen. `docid-128` leitet nicht an `contextra-types/docid-128` weiter (der Store tut es). Cargo-Features sind additiv: das Aktivieren in einem Verwender ändert Breite und Dezimal-Parsing der Schlüssel (`parse::<u64>` vs `parse::<u128>`) für alle. Posting-Codec kürzt auf `u64` (P-02). | `types.rs`, `contract.rs`, `posting_list.rs`, `index_struct.rs` | 6.3 |
| N-08 | S3 | E1 | Zwei Fehlertypen: `contract::Error` (`&'static str`) ist von keiner Schnittstelle benutzt, `TextError` (String-Varianten) ist der tatsächliche. `Clock`/`Rng` aus `contract.rs` werden nicht verwendet. README nennt `contract.rs` „eingefrorenen Vertrag“. | `contract.rs`, `error.rs` | 6.3 |
| N-09 | S2 | E1 | Widersprüchliche Konstanten: `MAX_SEARCH_K` lokal 10 000, `contextra_types::MAX_SEARCH_K` 1 000; `MAX_DOC_BYTES` und `MAX_TEXT_BYTES` je 10 MiB getrennt definiert; `PipelineLimits` (1 MiB, 100 000 Tokens) gegen `MAX_DOC_TERMS` (1 000 000). | `types.rs`, `memory_index.rs`, `index_struct.rs`, `tokenizer.rs` | Anhang A |
| N-10 | S1 | E1 | Zwei Analyse-Welten: produktiv der fehlerfreie `Tokenizer`-Trait ohne Limits; der sorgfältig gebaute `AnalyzerPipeline` (Limits, Overflow-Policy, Normalisierung, Version, Fingerprint) wird von keinem Index benutzt. Siehe A-01. | `tokenizer.rs` | 6.4 |
| N-11 | S3 | E1 | `Index<Id, Query>` zwingt zu `Index::<DocKey, str>::insert(…)` (Doppel-Impl für `DocKey` und `DocId` macht Methodenaufruf mehrdeutig); `insert` nimmt `&[u8]`, obwohl `Query = str` und UTF-8 erst zur Laufzeit geprüft wird. | `traits.rs`, `memory_index.rs`, README | 6.12 |

### 5.2 M — `MemoryTextIndex`

| ID | Sev | Ev. | Befund | Beleg | Soll |
| --- | --- | --- | --- | --- | --- |
| M-01 | S1 | E1 | **Veraltete Postings.** `insert` iteriert nur über Terme des neuen Texts. Terme der alten Version bleiben mit altem `tf` und altem `doc_len` bestehen. Nach `remove(d)` hebt `insert(d, neu)` den Tombstone auf, ohne die alten Postings zu entfernen: das Dokument wird mit Termen wiederbelebt, die im neuen Text nicht stehen. Zusätzlich tragen unveränderte Terme veraltete `doc_len`-Werte. | `Index<DocKey,str>::insert` | 6.5 (I-T6) |
| M-02 | S1 | E1 | `DocKey(u128)` wird ohne `docid-128` per `as u64` gekürzt; zwei verschiedene Keys kollidieren in den Postings, während `doc_lengths` nach dem vollen Key schlüsselt. Stille Verwechslung von Dokumenten. | `insert`, `IndexSnapshot::search` | 6.3 |
| M-03 | S2 | E1 | Jede Mutation klont `postings` tief (alle Listen) und sortiert Listen erneut; `N` und `avgdl` werden durch volle Iteration neu berechnet. Kosten pro `insert` sind O(Gesamtpostings + N log T). „Leser blockieren Schreiber nicht länger als O(1)“ stimmt nur für die Lock-Haltezeit. Zweifacher Speicherbedarf während der Mutation. | `insert`, `remove`, `compact` | 6.8 (Referenzmodell darf langsam sein, muss aber deklariert werden) |
| M-04 | S2 | E1 | Mutatoren verlangen `&mut self`; die intern synchronisierte Struktur lässt sich daher nicht von mehreren Schreibern über `Arc` nutzen. Das Muster „Snapshot lesen, klonen, ersetzen“ ist nicht atomar und würde bei `&self`-Mutation Updates verlieren. README nennt den Typ „thread-sicher“. | `memory_index.rs`, README | 6.10 |
| M-05 | S2 | E1 | Suche: kein Top-k-Heap (alle Kandidaten werden bewertet und voll sortiert), `df` je Term durch Listenscan mit Tombstone-Lookup, doppelte Query-Terme zählen doppelt, `limit` kürzt nur am Ende. Rechenaufwand linear in Kandidaten, ohne Obergrenze. | `IndexSnapshot::search` | 6.6 |
| M-06 | S2 | E1 | `avgdl` über `total_len as f32 / active as f32`: Präzisionsverlust ab 2²⁴ Tokens; verschiedene Rundung als im persistenten Index (`×1000` Fixpunkt) macht Differenztests nicht bitgleich. | `memory_index.rs`, `index_struct.rs` | 6.6 |
| M-07 | S3 | E1 | API-Divergenz zum persistenten Index: `remove` → `bool` vs `delete` → `()`; Whitespace-Query liefert leer, im persistenten Index nur die leere Query. | beide Dateien | 6.5 |
| M-08 | S2 | E1 | Keine automatische Kompaktierung; Tombstones wachsen unbegrenzt bis zum expliziten `compact`; `vacuum` ruft nur `compact` (README: „reorganisiert Speicherstrukturen“). Gehaltene Snapshots bewahren gelöschte Inhalte im RAM (relevant für Löschzusage). | `Maintain for MemoryTextIndex` | 6.5, 6.9 |

### 5.3 T — Transaktion, Isolation, Statistik (`InvertedIndex`)

| ID | Sev | Ev. | Befund | Beleg | Soll |
| --- | --- | --- | --- | --- | --- |
| T-01 | S1 | E1 | **Dirty Reads.** `upsert_document` und `delete_document` rufen `resident_index.upsert_posting`/`remove_posting_from_terms` sofort auf. `search_bm25_at` und WAND lesen zuerst den Resident-Cache. Ungecommittete Postings sind damit für alle Leser sichtbar. Der Port verlangt „transaktional gepuffert/isoliert“. | `index_struct.rs`, `wand.rs` (`resident_index.get`) | 6.8 |
| T-02 | S1 | E1 | **Fremd-Kontamination persistierter Listen.** Der in der Tx geschriebene `plb:{term}`-Batch wird aus der geteilten, bereits mit fremden ungecommitteten Postings gefüllten Liste serialisiert. Commit von Tx A persistiert Postings von Tx B; rollt B zurück, bleibt das Phantom-Posting im Storage. | `upsert_document` (`encode_compact` nach `upsert_posting`) | 6.8 |
| T-03 | S1 | E1 | **`search_at(seq)` ist nicht snapshot-konsistent.** Resident-Treffer ignorieren `seq`; `N` und `avgdl` stammen aus den aktuellen Atomics; der Legacy-Fallback scannt bei `u64::MAX` statt `seq`; Tombstones werden bei `seq`, Postings bei „jetzt“ gelesen. Das Ergebnis mischt Zeitpunkte. | `search_bm25_at`, `block_max_wand_search` | 6.6, 6.8 |
| T-04 | S1 | E1 | **Commit-Reihenfolge.** `commit_stats` wendet Deltas auf die Atomics an und entfernt den gestagten Eintrag, **bevor** `storage.commit(tx)` läuft. Scheitert der Commit, bleiben Atomics vorweg; das in der Tx geschriebene `meta:stats` geht verloren; kein Ausgleich. | `commit`, `commit_stats` | 6.8 |
| T-05 | S1 | E1\* | `rollback_to_tx` delegiert nur an den Storage: gestagte Statistik, Resident-Cache, Erasure-Masken bleiben unverändert. Der Port definiert die Operation als „Index auf den Zustand bei Tx zurücksetzen“. Nach Aufruf weichen Cache und Zähler vom Storage ab. | `TextIndex::rollback_to_tx` | 6.8, BS-02 |
| T-06 | S2 | E1 | `rollback_stats` leert den **gesamten** Resident-Cache (Leistungsklippe) und löscht nur die Statistik der eigenen Tx; `staged_terms` ist ein totes Feld (wird nur geleert), daher gibt es keinen gezielten Rückbau. Gleiche Wurzel wie T-01. | `rollback_stats`, `purge.rs` | 6.8 |
| T-07 | S1 | E1 | `fetch_sub` auf `AtomicU64` läuft bei Unterlauf um (z. B. zwei Transaktionen löschen dasselbe Dokument, beide lesen `dl:` vor dem Commit): `N` wird ≈ 1,8·10¹⁹, IDF und `avgdl` sind Müll. `old_len` stammt aus einem Lesen ohne Konfliktprüfung. | `commit_stats`, `upsert_document` | 6.5, 6.8 |
| T-08 | S2 | E1 | Mehrere Wahrheiten: `len()` liest Atomics, `stats()` liest `meta:stats`, WAND liest Atomics, Postings tragen `doc_len`. `meta:stats` wird als Momentaufnahme der Atomics geschrieben; die Reihenfolge der Storage-Commits kann von der Serialisierungsreihenfolge abweichen (Rückschritt möglich). `load_stats` ist optional: ohne Aufruf nach Neustart ist `N = 0` und Scores sind 0 (`score_term` bei `n == 0`). `Bm25Scorer::new` ruft es nicht. | `index_struct.rs`, `lib.rs` | 6.8 |
| T-09 | S2 | E1 | Stille Fehler: `delete_document` ignoriert beschädigtes `fw:` (`if let Ok`) und lässt Postings stehen (Geisterdokumente), während `resolve_tombstones` bei demselben Fehler abbricht; `ensure_term_loaded` ignoriert `decode_compact`-Fehler und fällt auf den Legacy-Scan zurück; der Legacy-Pfad setzt fehlendes `dl:` auf `doc_len = 0` (verzerrt die Längennormalisierung); `GermanMorphTokenizer::try_new().unwrap_or_default()`. | `index_struct.rs` | 6.4, 6.7 |
| T-10 | S2 | E1 | **Doppelter Löschmechanismus.** Löschen entfernt Postings sofort (`pl:`, Cache, `plb:`) **und** schreibt `tbs:`-Marker. Jede Suche scannt **alle** Tombstones des Namespace (`scan_prefix_at`) und gleicht je Term per `ends_with` ab (O(#Tombstones · #Terme) pro Query). `resolve_tombstones` lädt per `scan_prefix` alles in den Speicher und wird von keinem Mechanismus automatisch angestoßen. Unklar, welchen Zweck die Marker neben der physischen Entfernung haben (Design-Widerspruch). | `delete_document`, `block_max_wand_search`, `resolve_tombstones` | 6.5, 6.7 |
| T-11 | S1 | E1 | `tombstone_key_helper(DocId::new(0), "").take_while(|b| b != b'0')`: Der Schlüssel enthält Namespace und `0` als Doc-Id; enthält der Namespace selbst eine `0`, ist das Präfix zu kurz (`__txt:col` statt `__txt:col0:tbs:`). Der Scan erfasst fremde Namespaces; df-Korrekturen werden falsch. | `wand.rs` | 6.7 |
| T-12 | S2 | E1 | Schlüssel mehrdeutig: Terme enthalten `:` (geschützte URL/E-Mail-Tokens wie `https://…`); `resolve_tombstones` trennt `tbs:{doc}:{term}` an `:` und nutzt `parts[1]`; ein URL-Term wird zu `https` verkürzt, das Posting des Terms `https` wird fälschlich entfernt, das des URL-Terms bleibt verwaist. Namespace wird nicht validiert (`:`/`0`). Dezimale Doc-Ids sortieren lexikografisch (`10` < `9`). | `key_*`, `resolve_tombstones`, `tokenizer.rs` | 6.7 |
| T-13 | S2 | E1 | Schreibverstärkung: jeder Upsert schreibt je Term die **komplette** `plb:`-Liste neu (O(Listenlänge)), zusätzlich ein `pl:`-Einzelposting. Das Dualformat hat zwei Wahrheiten pro Posting. `plb:`-Schlüssel ist ein Hot Key: Schreiber verschiedener Dokumente mit gemeinsamem Term konfligieren. | `upsert_document`, `tests/write_amplification.rs` | 6.7, 6.8 |
| T-14 | S2 | E1 | Tokenizer-Identität wird nicht persistiert; Öffnen mit anderer Sprache oder `with_tokenizer` verändert die Terme still (Recall-Verlust). `Language::Custom` ist `DefaultTokenizer`. `Bm25Scorer::new` kann nur Englisch. Zweiter Engine-Konstruktionsort (`adapters/text.rs`) verwendet Englisch. | `new_with_language`, `lib.rs`, Engine | 6.4, 6.7 |

### 5.4 P — Persistenz und Formate

| ID | Sev | Ev. | Befund | Beleg | Soll |
| --- | --- | --- | --- | --- | --- |
| P-01 | S2 | E1 | Posting-Format v2 hat keine Prüfsumme (R-9). Jeder Wert ohne Magic fällt in den Legacy-`bincode`-Pfad ohne Größenlimit; Korruption wird so als „Legacy“ interpretiert oder erzeugt generische `Storage`-Fehler ohne Unterscheidung „beschädigt“ gegenüber „Backend-Fehler“. Der Decoder selbst ist defensiv (Zählgrenzen, Monotonie, Trailing-Bytes). | `PostingList::decode_compact` | 6.7 |
| P-02 | S2 | E1 | Codec kodiert `p.doc_id as u64`: 128-Bit-Ids über `u64::MAX` werden still verfälscht (Feature `docid-128`). | `encode_compact` | 6.7 |
| P-03 | S2 | E1 | `dl:`, `fw:` und `meta:stats` sind unversionierte `bincode`-/Rohwerte; Feldänderungen sind nicht migrierbar. | `index_struct.rs` | 6.7 |
| P-04 | S2 | E1 | Weder Formatversion noch Analyzer-Fingerprint noch Korpus-Prüfsumme in den Metadaten. Ein Neuindizieren nach Analysewechsel kann nicht erkannt werden. | `TextIndexMetadata` | 6.7, BS-07 |

### 5.5 A — Analyse

| ID | Sev | Ev. | Befund | Beleg | Soll |
| --- | --- | --- | --- | --- | --- |
| A-01 | S1 | E1 | `Tokenizer::tokenize(&str) -> Vec<String>` ist fehlerfrei und begrenzungslos. Der Index prüft nur Bytes (10 MiB) vor der Analyse; `InvertedIndex` hat **keine** Token- oder Termlängengrenze, `MemoryTextIndex` prüft Tokens erst nach vollständiger Erzeugung. Der geschützte URL-Regex `https?://[^\s]+` erzeugt Terme beliebiger Länge. Terme sind Teil von Storage-Schlüsseln. Speicherverstärkung: ein 10-MiB-Text aus kurzen Wörtern erzeugt Millionen `String`-Allokationen vor der ersten Prüfung. | `tokenizer.rs`, `index_struct.rs`, `memory_index.rs` | 6.4, Anhang A |
| A-02 | S2 | E1 | Der deutsche Tokenizer emittiert Kompositum, umlautgefaltete Variante und Teile gleichwertig als Tokens. `doc_len` und `tf` zählen diese Erweiterungen mit; die Längennormalisierung hängt vom Splitter ab; eine Komposita-Query erzeugt OR-Verknüpfung mehrerer Terme, deren Scores addiert werden. Die Semantik ist nicht spezifiziert. | `GermanMorphTokenizer::tokenize` | 6.4, 6.5, D-T7 |
| A-03 | S2 | E1 | Keine Unicode-Normalisierung (NFC/NFKC) vor der Segmentierung; Kleinschreibung per `to_lowercase` statt Case-Folding. `ü` als ein Codepoint und als `u` + U+0308 erzeugen verschiedene Terme. `NormalizationPolicy` existiert nur in der ungenutzten Pipeline. | `tokenizer.rs` | 6.4 |
| A-04 | S2 | E1 | Query-Semantik nicht definiert: implizit OR über alle Terme, doppelte Terme zählen doppelt, kein AND, keine Phrase, keine Positionen. Die Bedingung `normalized.chars().all(|c| !c.is_uppercase())` ist nach `to_lowercase` immer wahr (tote Bedingung). | `memory_index.rs`, `wand.rs`, `tokenizer.rs` | 6.5, D-T8 |

### 5.6 S — Scoring und WAND

| ID | Sev | Ev. | Befund | Beleg | Soll |
| --- | --- | --- | --- | --- | --- |
| S-01 | S1 | E1 | `c.advance_to(pivot_doc_id + 1)`: bei `pivot_doc_id == DocIdRaw::MAX` Überlauf; Profil `release` hat `overflow-checks = true` ⇒ Panic im Produktionspfad (R-1 c). Gleiches Muster an weiteren Stellen prüfen. | `wand.rs` (`block_max_wand_search`) | 6.6 |
| S-02 | S2 | E1 | Gleitkomma nicht spezifiziert: `f32`-Summation in uneinheitlicher Reihenfolge (Query-Reihenfolge im Speicherindex, Cursor-Reihenfolge in WAND); obere Schranken ohne dokumentierte Sicherheitsmarge; `avgdl` aus verschiedenen Rundungen (M-06). Differenztests zwischen Varianten können nur mit Toleranz gelten. | `bm25.rs`, `wand.rs`, `memory_index.rs` | 6.6 |
| S-03 | S2 | E1 | Zwischen Gate und Purge bleiben maskierte (gelöschte) Dokumente in `df`/`N` der übrigen Treffer enthalten: Scores anderer Dokumente hängen noch vom Inhalt gelöschter Dokumente ab (abgeleitete Information). | `search_bm25_at` (`erased`-Filter nur auf Kandidaten) | 6.9, BS-14 |
| S-04 | S3 | E1 | `Bm25CandidateStream` ruft die Suche mit verdoppeltem `k` erneut auf (O(k log k) je Seite); Konsistenz über Seiten hängt von einem festen `seq`. | `stream.rs` | 6.6 |

### 5.7 E — Löschkette (Erasure)

| ID | Sev | Ev. | Befund | Beleg | Soll |
| --- | --- | --- | --- | --- | --- |
| E-01 | S1 | E1 | `tbs:{doc_id}:{term}` trägt Dokument-ID **und** Terminhalt im Klartext. `scope_keys_for` liefert nur `dl:` und `fw:`; `TextErasure::purge` löscht `plb:`, `pl:`, Cache und Statistik, aber keine `tbs:`; `scanner.rs` und `erasure.rs` erwähnen `tbs` nicht. Rückstand nach „purged“ ⇒ Datenort-Zeile 11 nicht geschlossen. | `erasure.rs`, `inverted/scanner.rs`, `index_struct.rs` (`scope_keys_for`) | 6.9 |
| E-02 | S1 | E1\* | Statistik-Korrektur ist nicht idempotent und reihenfolgeabhängig: sie liest `dl:` der Zieldokumente; hat der Store-Resolver `dl:` bereits gelöscht, ist `removed = 0` und `N` wird nie gesenkt; läuft er danach, kann ein Absturz zwischen `meta:stats`-Commit und `progress.record` zu doppeltem Abzug führen. | `TextErasure::purge` (Phase „stats“) | 6.9 |
| E-03 | S1 | E1 | Legacy-`TextPurger` und `TextScanner`: `block_on_async`, `let _ = storage.delete(..)`, `let _ = block_on(...put...)` (G-1, G-2, R-6). Teilfehler gelten als Erfolg. | `inverted/purge.rs`, `inverted/scanner.rs` | 6.9 |
| E-04 | S2 | E1 | `tests/text_erasure_conformance.rs` enthält zwei Tests (Default-Konfiguration; String-Suche nach `block_on`). SPEC §5.3 fordert „Konformanzsuite voll“. | Testdatei | 7.2 |
| E-05 | S1 | E1 | Layer ist unverdrahtet (K-48): `Sealed` mit leerem Textlauf. `MemoryTextIndex` hat keinen Löschpfad und keinen Zeugen. | SPEC §5.3, §5.4 | 6.9 |
| E-06 | S3 | E3 | SPEC §5.7 Zeile 11 nennt `i:`-Schlüssel; der Crate nutzt `pl:`, `plb:`, `dl:`, `fw:`, `tbs:`, `meta:stats`. Doc-Drift in der Normquelle. | `docs/SPEC.md` | 9 (D-T12) |

### 5.8 D — Dokumentationsdrift im Crate

| ID | Sev | Ev. | Befund | Soll |
| --- | --- | --- | --- | --- |
| D-01 | S3 | E1 | README und `lib.rs`: „Zero-Panic“, „thread-sicher“, „Leser blockieren Schreiber O(1)“, „MVCC & Lock-Free Storage durch StorageEngine“ stimmen nicht mit S-01, M-03, M-04, T-01 überein. | 6.12 |
| D-02 | S3 | E1 | `lib.rs`-Kopf „fully async & transaction-aware“ gilt nur für den Adapter; der autarke Kern ist synchron. | 6.2 |
| D-03 | S2 | E1 | `AGENTS.md`: „Löschung über Tombstones, physische Freigabe ausschließlich über `compact`“. `InvertedIndex` entfernt sofort physisch und hat kein `compact` (nur `compact_terms`/`resolve_tombstones`). Widerspruch zu T-10. | 6.5 |
| D-04 | S3 | E1 | `lib.rs`-Kopf beschreibt `Bm25Scorer::search` als Hotspot, nennt „WP-2.1“ und „fusion.rs in contextra-db“; Verweise sind veraltet. | 6.12 |
| D-05 | S3 | E1 | Interne `ANCHOR[…]`-Kommentare und `REVIEW-PASS`-Zeilen behaupten abgeschlossene Prüfungen („0 unsafe, chaos engineering“), die mit dem Befundstand nicht vereinbar sind. Prüfvermerke ohne Gate-Bindung sind wertlos. | 7.3 |

---

## 6. Soll-Zustand

Normativ sind in diesem Abschnitt die Wörter **muss**, **darf nicht**, **soll**. Werte in Klammern sind Vorschläge, die in Abschnitt 9 zur Freigabe stehen (D-T). Jede Invariante hat eine ID `I-T*` und wird in Abschnitt 7 durch Tests gebunden.

### 6.1 Leitprinzipien und Nicht-Ziele

**Prinzipien.**

1. **Korrektheit vor Geschwindigkeit.** Jede Optimierung muss gegen das Referenzmodell (6.5) differenzgetestet sein.
2. **Ein Kern, mehrere Ränder.** Analyse, Format, Scoring, WAND und Snapshot-Modell existieren genau einmal, rein und synchron. Speicherindex und persistenter Adapter sind dünne Ränder darüber.
3. **Fail-closed.** Limits werden vor der Allokation geprüft; beschädigte Daten ergeben `Corrupt`, nie einen stillen Fallback; Konfigurationsabweichungen ergeben einen Fehler, nie ein anderes Verhalten.
4. **Determinismus.** Gleiche Operationsfolge und gleicher Analyzer ergeben bitgleiche Ergebnisse, unabhängig von Threads, Plattform und Feature-Kombination.
5. **Nichts wird vor dem Commit sichtbar.** Kein prozessweiter Zustand wird durch eine ungecommittete Transaktion verändert.
6. **Evolvierbarkeit.** Jedes persistierte Format trägt Magic, Version und Prüfsumme; Analyse und Scoring tragen Version und Fingerprint.

**Nicht-Ziele (ausdrücklich, damit sie keine blinden Flecken bleiben).**

- Phrasen-, Nähe-, Fuzzy- und Präfixsuche; Hervorhebung. (Posting-Format v3 reserviert ein Flags-Feld für spätere Positionsdaten, BS-09.)
- Sprachwahl pro Dokument; automatische Spracherkennung (BS-10).
- `no_std`.
- Verteilung, Replikation, Mehrprozess-Zugriff auf denselben Store (BS-16).
- Online-Änderung des Analyzers ohne Neuindizierung.
- BM25F im Produktivpfad (bleibt Feature `bm25f`, getrennt getestet).

### 6.2 Architektur und Abhängigkeiten

```
contextra-text
├── core            (immer; rein, synchron; keine contextra-*, kein tokio, kein futures)
│   ├── types, error, limits
│   ├── analysis    (Analyzer, Pipeline, Fingerprint, Stoppwörter, Morphologie)
│   ├── format      (Schlüsselkodierung v2, Posting-Format v3, Doc-/Meta-Records, CRC)
│   ├── scoring     (CorpusStats, Bm25Params, Obergrenzen)
│   ├── topk, wand  (Top-k, Block-Max-WAND über eine Listen-Quelle)
│   └── memory      (MemoryTextIndex, Snapshot-Modell)
├── reference       (Feature `testing`; naives Referenzmodell, nur Tests/Dev)
└── adapter         (Feature `ports-compat`; async ohne Runtime-Abhängigkeit)
    ├── index       (InvertedIndex<S>: Overlay, CommitGate, Cache, Commit-Protokoll)
    ├── facade      (Bm25Scorer<S>)
    ├── erasure     (TextErasure<S>, TextScanner<S>)
    └── migrate     (Feature `legacy-v1`; v1 → v2)
```

Regeln:

1. `core` hat im Standalone-Build **null** interne Abhängigkeiten und **keine** Abhängigkeit auf `tokio` oder `futures`. Externe Abhängigkeiten: `unicode-segmentation`, `regex` (nur mit begrenzten Quantoren), `crc32fast`, `blake3`, `thiserror`, `parking_lot`; optional `serde`, `tracing`; bei Entscheidung D-T6 `unicode-normalization`.
2. `adapter` hängt nur von `contextra-ports` und `contextra-types` ab (beide optional, hinter `ports-compat`). `tokio` ist **nur** `dev-dependency`. `async` nutzt `core::future` und `BoxFuture` aus `ports`.
3. `spawn_blocking` entfällt. Die CPU-Arbeit je Erasure-Seite ist durch `terms_per_tx` (256) beschränkt und läuft inline. Zeigt eine Messung (WP-T8) eine Blockade über 5 ms je Seite, wird ein Port `BlockingExecutor` per ADR eingeführt, nicht `tokio` im Crate.
4. Kein `block_on` irgendwo im Crate (G-1). Der Zeuge ist asynchron.
5. Keine `std::collections::HashMap`/`HashSet` (R-3). Zustandskarten sind `BTreeMap`; Stoppwörter und Wörterbuch sind sortierte `&'static [&'static str]` mit Binärsuche oder `BTreeSet`.
6. `default = []`. `types-compat` bleibt als **veralteter Alias** von `ports-compat` bis Welle 6. `contextra-engine`, `contextra-db` und `bench` aktivieren `ports-compat` explizit **im selben Pull Request**, der den Default ändert.
7. Entscheidung D-T1: Der async-Adapter bleibt zunächst im Crate (SPEC R-5 erhält einen Ausnahmeeintrag „async ohne Runtime-Abhängigkeit in Ring-0-Adaptern hinter `ports-compat`“). Die Verlagerung in einen Ring-1-Crate ist die Alternative.

Prüfbar durch: `cargo tree -p contextra-text --no-default-features -e normal` (0 interne Kanten), `--features ports-compat` (nur `ports`, `types`), Build-Matrix aus 7.3.

### 6.3 Typ- und Fehlermodell

**Identität.**

- Es gibt **einen** Id-Typ `DocId`. `DocKey` entfällt (M-02); `Epoch` bleibt als Snapshot-Zähler des Kerns.
- Die Breite folgt `contextra-types`. Das Feature `docid-128` leitet an `contextra-types?/docid-128` weiter. Unter `ports-compat` erzwingt `const _: () = assert!(size_of::<contextra_types::DocId>() == size_of::<DocId>());` Gleichheit zur Compile-Zeit. Konvertierungen sind `From` ohne `as`-Kürzung.
- **Auf der Platte ist die Id immer 16 Byte Big-Endian** (nullerweitert bei 64 Bit). Das Format ist damit unabhängig vom Feature `docid-128` (N-07, P-02).

**Fehler.** Ein Fehlertyp, `#[non_exhaustive]`, ohne freie Strings aus Nutzerdaten:

```rust
#[non_exhaustive]
pub enum TextError {
    InvalidInput(InputKind),                       // InvalidUtf8, TooManyQueryTerms, InvalidNamespace, ...
    CapacityExceeded { limit: Limit, requested: u64, maximum: u64 },
    Corrupt { object: ObjectKind, reason: CorruptReason },   // keine Ids, keine Terme (R-7)
    AnalyzerMismatch,                              // Fingerprint der Daten != konfigurierter Analyzer
    FormatUnsupported { found: u16, supported: u16 },
    Conflict,                                      // retryable
    NotReady,                                      // Migration/Öffnen nicht abgeschlossen
    Internal(&'static str),                        // ersetzt unreachable!/unwrap; nie mit Nutzerdaten
}
```

Der Kern kennt weder `Io` noch `Storage`; der Adapter bildet `ContextraError` ↔ `TextError` an einer Stelle ab (Tabelle in Anhang B.5). Neue `ContextraError`-Varianten dürfen nur am Ende entstehen (R-6; Abstimmung BS-19/D-T14). `contract::Error`, `Clock`, `Rng` entfallen, solange sie nicht benutzt werden (N-08); eine `Clock` wird erst eingeführt, wenn ein Verfallsmechanismus (6.10) sie braucht.

### 6.4 Analyse

**Ein** Analyse-Pfad für Dokument und Query:

```rust
pub trait Analyzer: Send + Sync {
    fn identity(&self) -> &AnalyzerIdentity;   // name, version, fingerprint [u8;16]
    fn analyze(&self, text: &str, mode: Mode, sink: &mut dyn TermSink)
        -> Result<AnalysisReport, TextError>;
}
pub enum Mode { Index, Query }
```

`TermSink` nimmt Terme entgegen und kann die Analyse abbrechen (Limit erreicht). Dadurch wird **vor** der Allokation begrenzt (A-01). `Vec<String>` als Zwischenergebnis über das ganze Dokument entfällt; der Index aggregiert direkt in `BTreeMap<Box<str>, u32>`.

**Pipeline (Reihenfolge verbindlich).**

1. Eingabelänge gegen `max_input_bytes` prüfen (Fehler, keine Kürzung).
2. Unicode-Normalisierung (D-T6: NFC; danach `to_lowercase`). Gleiche Funktion für Index und Query.
3. Segmentierung mit `unicode-segmentation`; geschützte Tokens (URL, E-Mail) per **begrenztem** Muster (≤ `max_term_bytes`; längere Treffer sind nicht geschützt und werden normal segmentiert).
4. Je Token: Steuerzeichen (U+0000–U+001F, U+007F) entfernen; Länge > `max_term_bytes` ⇒ verwerfen und in `AnalysisReport.dropped_tokens` zählen (deterministisch, nicht stumm); Stoppwortfilter.
5. Sprachabhängige Expansion (Deutsch: Umlautfaltung, Kompositateile) als **Expansionsterme** (D-T7).
6. Ausgabe an die Senke.

**Zählsemantik (D-T7, Empfehlung A).** `doc_len` zählt **Oberflächentokens** nach Stoppwortfilter und **vor** der Expansion. Ein Expansionsterm erhält `tf` gleich der Zahl der Vorkommen seines Oberflächentokens, zählt aber nicht in `doc_len`. Damit hängt die Längennormalisierung nicht vom Splitter ab. (Alternative B: heutige Semantik; sie bleibt dann ausdrücklich so dokumentiert.)

**Query-Modus (D-T8, Empfehlung).** Terme werden dedupliziert und nach Bytes sortiert; Semantik ist **OR mit additivem Score**; Obergrenze `max_query_terms` (64) nach Expansion, sonst `CapacityExceeded{QueryTerms}`. Eine Query ohne Terme liefert `Ok(vec![])`. AND und Phrase sind Nicht-Ziele.

**Identität und Fingerprint.** `fingerprint = blake3(name ‖ version ‖ kanonische Konfiguration ‖ Digest(Stoppwortliste) ‖ Digest(Wörterbuch) ‖ NORMALIZATION_VERSION)[..16]`. Ein Test bindet die Digests der eingebetteten Datendateien an Konstanten: wer `german_words.txt` oder die Stoppwortlisten ändert, muss die Analyzer-Version erhöhen (Datenvertrag; schließt die Lücke „Morphologie-Änderung ohne Reindex“).

**Konfiguration.** `Language::{English, German, Custom(Arc<dyn Analyzer>)}`. `GermanAnalyzer::try_new()` ist fehlbar; es gibt **keinen** `unwrap_or_default`-Pfad (T-09). `Language::Custom` verlangt einen Analyzer mit stabilem Fingerprint.

### 6.5 Index-Semantik und Invarianten

**Referenzmodell (Feature `testing`).** Abstrakter Zustand `docs: BTreeMap<DocId, Doc>` mit `Doc { terms: BTreeMap<Term, u32>, len: u32 }`. Alle Beobachtungen sind per Definition berechnet:

- `N = |docs|` (Dokumente ohne indexierbare Terme zählen mit, `len = 0`).
- `T = Σ len`; `avgdl = T / N` als `f64` (bei `N = 0` kein Scoring).
- `df(t) = |{d : tf(t, d) > 0}|`.

Das Referenzmodell ist absichtlich naiv und langsam. Jede Implementierung muss auf jeder Operationsfolge **dieselben Beobachtungen** liefern.

**Operationen.**

| Operation | Semantik |
| --- | --- |
| `upsert(d, text)` | Analyse zuerst; schlägt sie fehl, bleibt der Zustand unverändert. Danach ersetzt der Eintrag von `d` **vollständig** alle früheren Terme, `tf` und `len`. Rückgabe `Inserted` oder `Replaced`. |
| `remove(d) -> bool` | `true`, wenn `d` vorhanden war. Danach kommt `d` in keiner Beobachtung vor. Idempotent (zweiter Aufruf `false`). |
| `search(q, k)` | `k = 0` oder keine Terme ⇒ `Ok(vec![])`; `k` wird auf `MAX_SEARCH_K` begrenzt. Ergebnis sortiert nach Score absteigend (`total_cmp`), bei Gleichstand `DocId` aufsteigend. |
| `compact()` | verändert **keine** Beobachtung (Property). Gibt Speicher frei. |

**Löschmechanismus (D-T4).** Es gibt **einen**: Der persistente Adapter entfernt Postings und Dokumentrecord im Commit **physisch**; es gibt keine `tbs:`-Marker mehr. Der Speicherindex darf intern Tombstones führen, solange `compact()` sie beobachtungsneutral räumt und eine Policy (`auto_compact_ratio`, Vorschlag 0,25) das Wachstum begrenzt. `AGENTS.md` wird entsprechend umformuliert (DOC-03).

**Invarianten.**

| ID | Invariante |
| --- | --- |
| **I-T1** Determinismus | Gleiche Operationsfolge, gleicher Analyzer-Fingerprint, gleiche Bm25-Parameter ⇒ bitgleiche Trefferliste (`DocId`, Score-Bits), unabhängig von Threads, Plattform, Features. |
| **I-T2** Snapshot | Jede Suche liest Postings, `CorpusStats` und Maskierungen aus demselben Snapshot (`Epoch` bzw. `seq`). |
| **I-T3** Atomarität | Alle Effekte einer Transaktion (Postings, Doc-Records, Statistik) werden zusammen sichtbar oder gar nicht; auch nach Absturz an jeder Stelle. |
| **I-T4** Isolation | Vor `commit` ist nichts für andere Leser oder Transaktionen sichtbar; kein prozessweiter Zustand ändert sich. |
| **I-T5** Statistik | `N`, `T`, `df` sind exakt nach den Definitionen oben. Keine Näherung außer der einmaligen, dokumentierten Rundung `f64 → f32` am Ausgang. `df ≤ N` ist Invariante; Verletzung ist `Corrupt`, nie stilles `min`. |
| **I-T6** Upsert | Nach `upsert(d, x)` enthält der Index für `d` genau die Terme von `analyze(x)`; keine Terme früherer Versionen (schließt M-01). |
| **I-T7** Delete | Nach `remove(d)` trifft keine Query `d`; `N`, `T`, `df` sind ohne `d` (schließt T-07). |
| **I-T8** Kein Panic | Keine Eingabe (Bytes, Ids inklusive `MAX`, Query, Storage-Inhalt) führt zu Panic, Überlauf oder Speicherbedarf über den dokumentierten Limits (schließt S-01, A-01). |
| **I-T9** Korruption | Prüfsummen-, Format- oder Konsistenzfehler ⇒ `Corrupt`/`FormatUnsupported`; nie stiller Fallback, nie Rate-Dekodierung als Legacy-Format. |
| **I-T10** Löschvollständigkeit | Jeder Schlüssel, der eine Doc-Id oder Terminhalt trägt, hat genau einen Besitzer in der Löschkette; nach `Sealed` findet der Zeuge nichts. |
| **I-T11** Idempotenz | Purge, Statistik-Korrektur und Migration sind nach Absturz an jeder Stelle wiederholbar ohne doppelte Wirkung. |
| **I-T12** Namensräume | Schlüssel verschiedener Namensräume sind nie präfixgleich. |
| **I-T13** Monotonie | `Epoch`/`seq` eines Index wachsen streng monoton; ein Snapshot ändert sich nie. |
| **I-T14** Kein Await unter Lock | Kein `.await` unter einem Sync-Lock (R-5); `CommitGate` ist ein asynchroner Mutex, kein Sync-Lock. |
| **I-T15** Äquivalenz | Speicherindex, Adapter und Referenzmodell liefern auf jeder Operationsfolge identische Suchergebnisse (I-T1 über Implementierungen). |

**Speicherindex (`MemoryTextIndex`).**

- Zustand: `postings: BTreeMap<Term, Arc<PostingList>>`, `docs: BTreeMap<DocId, Arc<DocEntry>>`, `stats: CorpusStats`. Ein Snapshot-Wechsel kopiert **Zeiger** (O(T + D)), nicht Listen; nur berührte Listen werden neu gebaut. Das ist ehrlich dokumentiert als O(T + D) je Mutation, nicht O(1) (M-03, DOC-01).
- Bulk-Pfad `upsert_batch(&self, docs)` erzeugt **einen** Snapshot für viele Dokumente. Er ist der vorgesehene Weg für Massenimport.
- Mutatoren sind inhärente `&self`-Methoden mit internem Schreib-Mutex (ein Schreiber, viele Leser; Snapshots sind unveränderlich). Die Trait-Methoden aus `traits.rs` bleiben als `&mut self`-Adapter erhalten (SPEC-Schnittstelle), delegieren aber an die `&self`-Methoden (M-04, N-11).
- `search` nutzt denselben WAND-Kern wie der Adapter (M-05); kein Voll-Scoring.
- `stats` werden **inkrementell** und exakt in Ganzzahlen geführt (`N: u64`, `T: u64`), nicht neu berechnet (M-03, M-06).

### 6.6 Ranking

**Parameter.** `Bm25Params { k1, b }` mit Konstruktor-Validierung (endlich, `k1 ≥ 0`, `0 ≤ b ≤ 1`). Default `k1 = 1,5`, `b = 0,75`. Die Parameter werden mit dem Index persistiert (`META:scorer`) und sind Teil von I-T1 (BS-08).

**Formel (verbindlich).**

```
idf    = ln(1 + (N − df + 0.5) / (df + 0.5))                       // ≥ 0, in f64
avgdl  = max(T / N, 1.0)                                           // in f64
tfn    = tf·(k1+1) / (tf + k1·(1 − b + b·dl/avgdl))
score  = Σ over unique query terms t (sortiert nach Bytes) of idf(t)·tfn(t,d)   // f64-Summe
output = score as f32                                              // einzige Rundung
```

- Berechnung und Summation in `f64`, in **kanonischer Termreihenfolge** (aufsteigend nach Bytes). Dadurch sind Speicherindex, Adapter, exhaustive Suche und WAND bitgleich (I-T1, I-T15; S-02, M-06).
- `CorpusStats { n: u64, total_tokens: u64 }`; `avgdl` wird **bei der Suche** berechnet, nicht als gerundeter Fixpunkt gespeichert (`avg_doc_len_x1000` entfällt; Lesen alter Werte nur in der Migration).
- Ordnung: Score absteigend per `f32::total_cmp`, dann `DocId` aufsteigend. NaN kann durch die Parametervalidierung und `CorpusStats`-Prüfung nicht entstehen; tritt es dennoch auf, ist das `Internal`.

**Block-Max-WAND.**

- Obere Schranke je Term und Block: `idf · tfn(max_tf, min_dl)`. Gültig, weil `tfn` in `tf` steigt und in `dl` fällt (für `0 ≤ b ≤ 1`). Die Schranke wird in `f64` berechnet und um die relative Marge `1e-9` nach oben erweitert.
- **Prune nur bei strikt kleiner Schranke:** `Σ UB < θ`, wobei `θ` der Score des aktuell schlechtesten Top-k-Elements ist. Bei Gleichheit wird nicht verworfen, weil ein Dokument mit kleinerer `DocId` und gleichem Score nach der Ordnung vorgehen würde.
- Cursor-Vorschub ausschließlich mit `checked_add`; `None` bedeutet „erschöpft“ (S-01).
- Top-k-Heap hält höchstens `k ≤ MAX_SEARCH_K` Elemente (I-T8).
- **Differenzvertrag:** WAND-Ergebnis ≡ exhaustive Suche, bitgleich, auf allen Eingaben (Test in 7.2).
- **Budget:** `QueryBudget { max_query_terms: 64, max_postings_visited: 50_000_000 }`; Überschreitung ⇒ `CapacityExceeded`. (Werte D-T5.)

**Snapshot-Suche.** `search_at(q, k, seq)` liest `CorpusStats` und alle Listen **bei `seq`** (6.8). `MAX_SEARCH_K` kommt aus **einer** Quelle: `contextra_types::MAX_SEARCH_K` (1 000) unter `ports-compat`; im Standalone-Build trägt der Kern eine gleichwertige Konstante, und ein Test unter `ports-compat` erzwingt Gleichheit (N-09).

**Candidate-Stream.** Der Stream ist an `seq` und `CorpusStats` gebunden und paginiert per `search_after(score_bits, doc_id)` mit gesetztem Startschwellwert statt mit verdoppeltem `k` (S-04; optional WP-T9).

### 6.7 Persistenzformat und Schlüsselschema v2

Alle Formate sind **kanonisch** (gleiche logische Daten ⇒ gleiche Bytes), little-endian bei Zahlen in Werten, big-endian in Schlüsseln, jeweils mit Magic, Version und CRC-32 (R-9, `crc32fast`). Anhang B enthält die Byte-Layouts.

**Schlüssel (binär, Anhang B.1).**

```
PREFIX  = "__txt2" 0x00
ns      = len:u8 ‖ utf8-bytes          (1..=255 Byte, kein NUL)       // präfixfrei
key     = PREFIX ‖ ns ‖ kind:u8 ‖ body
META    = 0x01 ‖ sub:u8                 sub: 1 stats, 2 format, 3 analyzer, 4 scorer, 5 migration
DOC     = 0x10 ‖ doc_id:[u8;16] BE
PL      = 0x20 ‖ term_len:u16 BE ‖ term-bytes                         // P0: eine Liste je Term
```

- Keine Dezimalstrings, kein `:`-Trenner. Terme dürfen jedes UTF-8 ohne Steuerzeichen enthalten, auch `:`; die Längenpräfixe machen die Zerlegung eindeutig (T-12).
- Doc-Ids in Big-Endian sortieren numerisch (Bereichsscans in Id-Ordnung).
- Der Namespace wird **bei Konstruktion** validiert (Länge, kein NUL); I-T12 folgt aus der Präfixfreiheit.

**Records.**

| Record | Inhalt | Ersetzt |
| --- | --- | --- |
| `DOC(d)` | `doc_len`, sortierte Termliste (für Löschen/Update/Erasure) | `dl:` und `fw:` (zwei Schlüssel ⇒ ein Schlüssel, atomar) |
| `PL(t)` | Posting-Liste v3, Blockstruktur | `plb:` **und** `pl:` (Dualformat entfällt, T-13) |
| `META:stats` | `n`, `total_tokens` | `meta:stats` (bincode) |
| `META:format`, `META:analyzer`, `META:scorer` | Formatversion, Analyzer-Fingerprint plus Name/Version, Bm25-Parameter | – (neu; P-03, P-04, T-14) |

**Posting-Format v3 (Kern).** Magic `CTP3`, Flags (reserviert: Positionen), Anzahl, **Blockverzeichnis** (je Block: `max_doc_id`, `max_tf`, `min_doc_len`, Bytelänge) vor den Blockdaten, Blockdaten in Struktur-von-Feldern-Anordnung (Delta-Ids, dann `tf`, dann `doc_len`), abschließend CRC-32 über alles. Doc-Ids sind LEB128 bis 128 Bit (P-02). Der Decoder lehnt ab: nicht-kanonische Varints, Delta 0 (außer erstes Element), Zählüberschreitung gegenüber `max_postings_per_term`, Längen- und CRC-Abweichung, Trailing-Bytes. Er liefert `Corrupt{object: PostingList, reason}`. **Es gibt keinen Legacy-Bincode-Pfad im Kern**; Lesen von v1 ist ausschließlich Sache des Features `legacy-v1` (6.7, Migration), und nur nach explizitem Format-Marker, nicht per Ratefallback (P-01).

**Format-Marker.** `META:format` fehlt ⇒ Namespace ist v1 (oder leer). Ein Öffnen mit `FormatUnsupported` bei unbekannter höherer Version. `open()` ist **asynchron und fehlbar**, prüft Format, Analyzer-Fingerprint (`AnalyzerMismatch` bei Abweichung, T-14), Bm25-Parameter und lädt `CorpusStats`. Es gibt keinen separaten `load_stats`-Schritt mehr (T-08).

**Migration v1 → v2 (Feature `legacy-v1`).** Wiederaufnehmbar, seitenweise, idempotent (I-T11), Fortschritt in `META:migration`:

1. `META:format = migrating`; Analyzer-Fingerprint des **aktuell konfigurierten** Analyzers wird aufgezeichnet. Der Fingerprint der v1-Daten ist nicht bekannt; das ist als Warnung im Bericht ausgewiesen (BS-07).
2. Aus `fw:`/`dl:` je Dokument `DOC(d)` erzeugen.
3. Aus `plb:` (und übrig gebliebenen `pl:`) `PL(t)` v3 erzeugen; Postings ohne Dokument werden verworfen und als Geister gezählt (T-09).
4. Verifikation: `N`/`T` aus `DOC`-Records gegen alte Werte; Listenlängen gegen `df`; Abweichungen im Bericht.
5. `META:format = 2`, `META:stats` schreiben.
6. v1-Schlüssel (`pl:`, `plb:`, `dl:`, `fw:`, `tbs:`, `meta:stats`) löschen (Unlink; Medienrückstand gemäß ADR B). Bis zum Abschluss von Schritt 6 deckt die Löschkette v1 **und** v2 ab (6.9).

Während der Migration liefert der Schreibpfad `NotReady`; Lesen bleibt über den v1-Pfad möglich.

**Alternative Listenform (ADR-T1, optional).** Bei Listen über `max_postings_per_term` (P0: 1 000 000, grob 6–8 MiB je Wert; Obergrenze muss unter der Wertgrenze des Stores liegen, BS-05) sind **paginierte Listen** vorgesehen: `PL(t) ‖ first_doc_id` je Seite ≤ 1 024 Postings. Das Format v3 bleibt seitenfähig. Die Einführung ist an Prototyp und Benchmark gebunden und nicht Teil des Pflichtumfangs.

### 6.8 Transaktionen, Isolation, Cache und Commit-Protokoll

**Grundsatz (D-T13).** `insert`/`delete` **analysieren, validieren und puffern** im Transaktions-Overlay (RAM). **Es wird nichts in den Storage geschrieben und kein geteilter Zustand verändert.** `commit(tx)` materialisiert den Overlay atomar. Das entspricht dem Port-Vertrag („transaktional gepuffert, vor Commit kein persistenter Schaden“) und dem Engine-Verhalten (`stage_text_insert`; `text_index.commit(tx)` in `db_transaction_commit.rs`). Ein Audit aller Aufrufstellen in `contextra-engine` ist Abnahmebedingung von WP-T6 (jede Stelle, die `insert`/`delete` ruft und danach nur `storage.commit` statt `text_index.commit`, würde Schreibvorgänge verlieren).

**Overlay.** `BTreeMap<TxId, TxOverlay>`; `TxOverlay { ops: BTreeMap<DocId, Op>, stats_hint, bytes }` mit `Op::Upsert(AnalyzedDoc)` oder `Op::Remove`. Letzte Operation je `DocId` gewinnt (Read-your-writes innerhalb der Tx entfällt für die Suche; die Suche sieht Overlays nie, I-T4). Grenzen: `max_open_txs` (10 000), `max_tx_overlay_bytes` (64 MiB) ⇒ `CapacityExceeded`. Die Operationen sind rein synchron (kein `.await` zwischen Teilschritten), damit sind sie abbruchsicher (cancel-safe).

**CommitGate.** Ein asynchroner, FIFO-fairer Mutex **ohne Runtime-Abhängigkeit** (Waker-Warteschlange, Loom-getestet) serialisiert Text-Commits **eines Index**. Begründung: Der Storage-Port hat keinen Compare-and-Swap; ohne Serialisierung wären `PL(t)` und `META:stats` ein Lost-Update-Hotspot (T-07, T-08, BS-03). Ort der Primitive: `contextra-sync` (Erweiterung) oder crate-lokal (D-T3). Lesen und Suchen nehmen den Gate **nie**.

**Commit-Protokoll (normativ).**

```
commit(tx):
 1. overlay = take(tx)                       // sync; fehlt er: nur storage.commit(tx)
 2. guard   = CommitGate.acquire().await     // FIFO
 3. base    = storage.last_seq_no()          // Lesestand für diesen Commit
 4. für jedes d in overlay: alt = DOC(d) bei base          // alte Terme und len
 5. je betroffenem Term t: PL(t) bei base lesen (Cache nur, wenn gültig, s. u.), Ops anwenden,
    kanonisch v3 kodieren; leere Liste ⇒ Schlüssel löschen
 6. DOC(d) schreiben bzw. löschen; META:stats = META:stats(base) + exaktes Delta
    (Unterlauf oder df > N ⇒ Corrupt, Abbruch ohne Schreibzugriff auf Cache/Gate-Zustand)
 7. alle puts/deletes unter tx; dann storage.commit(tx).await
 8. Drop-Guard (läuft auch bei Abbruch/Fehler): betroffene Terme aus dem Cache entfernen,
    Cache-Generation erhöhen, bei Erfolg latest_commit_seq = storage.last_seq_no()
 9. guard freigeben
```

- Fehler in 3–7 ⇒ nichts veröffentlicht, nichts im Cache verändert (T-04). Absturz vor 7 ⇒ Vorzustand; nach 7 ⇒ vollständig (I-T3).
- Schritt 8 invalidiert **immer** (Überinvalidierung ist sicher, veraltete Einträge sind es nicht). Das macht den Commit abbruchsicher, auch wenn der Ausgang von `storage.commit` unbekannt ist.
- Schreibverstärkung: ein Listen-Rewrite je Term **je Commit**, nicht je Dokument (T-13).

**Rollback.** `rollback(tx)` verwirft ausschließlich `overlay(tx)` und ruft `storage.rollback(tx)`. Kein globales Leeren des Caches (T-06). `staged_terms` entfällt.

**`rollback_to_tx(tx_id)`.** Nach `storage.rollback_to_tx` führt der Index **zwingend** aus: alle Overlays verwerfen, Cache leeren und Generation erhöhen, `CorpusStats` neu aus `META:stats` laden, `latest_commit_seq` neu setzen, anschließend `verify_stats()` (O(N), nur hier und bei unsauberem Start). Die genaue Semantik der Operation ist im Port unklar und wird dort geklärt (BS-02, T-05).

**Lesepfad (`search_at(seq)`).**

1. `stats = META:stats` bei `seq` (oder Cache, wenn `seq ≥ latest_commit_seq`).
2. Pro Term `PL(t)` bei `seq` (oder Cache, wenn `seq ≥ latest_commit_seq`).
3. Maskierungen (Erasure-Gate) werden **am Kandidaten** geprüft (bestehendes Verhalten bleibt).
4. `search(q, k)` entspricht `search_at(q, k, latest)`; `latest` wird **einmal** zu Beginn bestimmt.

**Cache.** Reiner Lesecache **committeter, unveränderlicher** Listen (`Arc<PostingList>`), begrenzt durch `cache_budget_bytes` (256 MiB; CLOCK-Verdrängung). Regeln:

- Einfügen nur per **Compare-and-Insert**: die Generation vor dem Laden wird gemerkt; hat sich sie bis zum Einfügen geändert, wird nicht eingefügt (kein Einfügen veralteter Daten nach Invalidierung).
- Lesen bei `seq < latest_commit_seq` **umgeht** den Cache und liest den Storage bei `seq` (der Cache repräsentiert nur den jüngsten Commit-Stand).
- Schreiber verändern den Cache **nie** vor dem Commit; es gibt kein `upsert_posting` am geteilten Cache.
- Nach Neustart ist der Cache leer; `latest_commit_seq` startet mit `storage.last_seq_no()`.

**Statistik.** Einzige Quelle ist `META:stats` im Storage (bei `seq` gelesen). Die Atomics `total_docs`, `total_tokens`, `avg_doc_len_x1000` entfallen. `len()` und `stats()` lesen denselben Wert. `verify_stats()`/`repair_stats()` (Maintain) summieren `DOC`-Records und vergleichen mit `META:stats`; sie laufen nach unsauberem Start und auf Anforderung.

### 6.9 Löschung (Erasure)

**Datenort-Matrix (Zeile 11 der SPEC-Matrix, aufgelöst).**

| Ort | Inhalt | Besitzer | Entfernung |
| --- | --- | --- | --- |
| `PL(t)` v2 | Doc-Ids je Term | `TextErasure` Phase A | Posting entfernen (seitenweise), leere Liste löschen |
| `DOC(d)` v2 | Doc-Id, `doc_len`, **Terme im Klartext** | `TextErasure` Phase B | löschen **in derselben Tx** wie die Statistik-Korrektur |
| `META:stats` | Zähler, kein Inhalt | `TextErasure` Phase B | atomar mit `DOC`-Löschung angepasst |
| Cache (RAM) | Listen gelöschter Dokumente | `TextErasure` | Terme invalidieren, Generation erhöhen |
| `MemoryTextIndex`-Snapshots | Inhalte bis zur letzten Freigabe | Aufrufer | `erase(&self, ids)` erzeugt neuen Snapshot; gehaltene alte Snapshots sind **Prozessspeicher** (SPEC Zeile 19, dauerhafte Garantiegrenze, dokumentiert) |
| v1-Schlüssel (`pl:`, `plb:`, `dl:`, `fw:`, **`tbs:`**) | siehe Ist | `TextErasure` (Legacy-Pfad) | bis zum Abschluss der Migration; `tbs:{doc}:` per Präfix je Dokument (E-01) |

`scope_keys_for(d)` liefert den **Doc-Record** (v2) und die v1-Schlüssel `dl:`, `fw:`; es kann zusätzlich als Sicherheitsnetz des Resolvers dienen. Die Statistik darf **nicht** davon abhängen, wer `DOC(d)` zuerst entfernt: wird der Record extern entfernt, ist `META:stats` zu hoch; das erkennt `verify_stats()` (E-02, K-62-Klasse).

**Phasen und Idempotenz (I-T11).**

- **Phase A** (seitenweise, `terms_per_tx = 256`): je Term `PL(t)` bei `base` lesen, Ziel-Postings entfernen, kanonisch schreiben, Commit über den **gleichen** `CommitGate`-Pfad (Invalidierung, Generation). Das Entfernen eines nicht vorhandenen Postings ist ein No-op ⇒ wiederholbar.
- **Phase B** (genau eine Tx): `DOC(d)` lesen; existiert er, löschen und `META:stats` um `(1, doc_len)` senken; existiert er nicht, **kein** Abzug. Der Abzug ist an das Löschen des Records in derselben Tx gebunden ⇒ kein Doppelabzug nach Absturz (E-02).
- Der Cursor trägt Phase, Seite und Hash der Arbeitsmenge (wie heute), enthält aber keine Statistik-Flags mehr.

**Zeuge (`TextScanner`).** Asynchron (kein `block_on`), seitenweise, ohne `let _ =`; prüft v2 **und** v1-Schlüsselräume nach: Doc-Id (16-Byte-BE und Dezimalform), Terme der Arbeitsmenge (aus dem Cursor/Plan), Cache. Behält die Positivkontrolle. Findet er etwas, ist das ein Fehler der Klasse `Retryable` mit Anzahl, nie `Ok`.

**Gate (G1).** Kandidatenprüfung in WAND bleibt; zusätzlich Endprüfung bei Epoch-Wechsel des Gates (besteht). **Restkanal (S-03, D-T11):** Zwischen `Gated` und Phase B fließen `df`/`N` gelöschter Dokumente noch in die Scores anderer ein. Entscheidung: als dokumentierte, akzeptierte Eigenschaft mit Ausweis in `ErasureStatus.exceptions`, oder `df`-Korrektur über die Maskenmenge (Mehrkosten O(|Maske|) je Term).

**Verbote in Löschpfaden (G-1, G-2):** kein `block_on`, kein `let _ =`, kein `unwrap_or_default()`, kein `.ok();`, kein `spawn_blocking`. Teilfehler sind `Err`.

**Verdrahtung (E-05).** Erst nach WP-T6 (Isolation, Commit-Protokoll) **und** nach E0 aus SPEC §5.4 (K-45 `begin_purge`), sonst schaltet Verdrahtung latente Fehler scharf (K-62). Konformanz: `testkit::conformance::erasure_layer` plus Text-Fälle (Anhang D): `tbs:`-Rückstand, Absturz an jeder Phasengrenze, Doppelaufruf, Gate-Lücke bei Start (K-58).

### 6.10 Nebenläufigkeit und Ressourcen

**Sperrordnung** (aufsteigend erwerben): `CommitGate` (async) → `Cache` (`RwLock`, sync) → `Overlays` (`Mutex`, sync). Sync-Locks werden **nie** über `.await` gehalten (I-T14; `await_holding_lock` ist deny). Gate-Besitz über `.await` ist erlaubt (asynchrones Primitiv).

**Abbruchsicherheit.** Jede öffentliche `async`-Methode ist cancel-safe: Das Verwerfen der Future hinterlässt keinen Teilzustand (Overlay-Änderungen sind synchron und atomar je Aufruf; der Commit invalidiert per Drop-Guard).

**Panic-Sicherheit.** Kein `unwrap`, `expect`, `[]`, `unreachable!` im Produktionscode (R-1). `parking_lot` vergiftet nicht; trotzdem darf ein Panic nie einen Gate-Zustand halb verändern (Drop-Guards).

**Grenzen** (Anhang A): Eingabe, Tokens, Termlänge, Query-Größe und -Terme, Postings je Term, Overlay-Bytes, offene Transaktionen, Cache-Bytes, besuchte Postings je Query. Jede Grenze hat Fehler, Ort der Prüfung und Test.

**Verwaiste Overlays.** Wird eine Tx weder committet noch zurückgerollt (Prozessfehler im Aufrufer), bleibt ihr Overlay im RAM. `abandon_before(TxId)` und die Grenze `max_open_txs` begrenzen den Schaden; ein zeitbasierter Verfall braucht eine injizierte `Clock` und ist optional (BS-12).

**Speicherindex.** Ein Schreiber, viele Leser; Snapshots unveränderlich; `Arc`-Freigabe durch letzten Leser. `MemoryTextIndex` ist `Send + Sync` (statischer Test).

### 6.11 Beobachtbarkeit und Protokollierung

- Feature `tracing` ist echt optional (`dep:tracing`). Spans nutzen `skip_all` und führen nur **Zähler und Größen** (Länge der Query, Anzahl Terme, Anzahl Postings), **nie** `DocId`, `TxId`, Terme oder Query-Text (R-7; Query-Text kann personenbezogen sein). Behebt N-03.
- `TextMetrics` (Atomics, abholbar per `snapshot()`): `postings_visited`, `docs_scored`, `cache_hits`, `cache_misses`, `cache_bytes`, `commit_count`, `commit_failures`, `dropped_tokens`, `budget_exceeded`. Keine Uhr im Kern (R-3); Zeitmessung liegt beim Aufrufer.
- Fehlertexte enthalten keine Nutzerdaten (6.3).

### 6.12 API, Features, Versionierung

**Features (Soll).**

| Feature | Wirkung |
| --- | --- |
| *(default: leer)* | `core` mit `MemoryTextIndex` |
| `ports-compat` | `adapter` (`InvertedIndex`, `Bm25Scorer`, `TextErasure`, `TextScanner`); zieht `contextra-ports`, `contextra-types` |
| `types-compat` | **veralteter Alias** von `ports-compat` bis Welle 6 |
| `legacy-v1` | v1-Leser und Migration (zieht `bincode` nur hier) |
| `bm25f` | `BM25F`-Modul (echtes `cfg`-Gating, N-06) |
| `serde` | `Serialize`/`Deserialize` per `cfg_attr` (`dep:serde`) |
| `tracing` | Spans (`dep:tracing`) |
| `inspect` | Rohsichten (besteht) |
| `testing` | Referenzmodell, Testwerkzeuge |
| `docid-128` | leitet an `contextra-types?/docid-128` weiter |

`std` und `experimental` entfallen (wirkungslos). Der Build ohne Default-Features, mit `ports-compat`, mit `ports-compat,legacy-v1` und mit allen Features ist je ein CI-Job (7.3).

**API-Fläche.** Öffentlich: `MemoryTextIndex`, `Analyzer`-Typen, `Bm25Params`, `TextError`, `DocId`, `TextHit`, Adapter-Typen unter `ports-compat`. Alles andere `pub(crate)`. Strukturen mit Konfigurationsfeldern sind `#[non_exhaustive]` mit Buildern. Die `pub`-Felder von `IndexSnapshot` entfallen (Rohsicht nur per `inspect`).

**Versionierung.** Crate-Version 0.x; **Formate** tragen eigene Versionen (`FORMAT_VERSION`, `POSTING_FORMAT_VERSION`, `ANALYZER_VERSION`), die in Golden-Dateien (7.2) fixiert sind. Eine Format- oder Analyzer-Änderung ohne Versions- und Golden-Update bricht den Build.

**Dokumentation.** Jede Aussage über Garantien (Panic-Freiheit, Thread-Sicherheit, Komplexität, Isolation) steht im Crate-Doc **und** ist an einen Test gebunden (Doc-Truth-Gate, 7.3). `REVIEW-PASS`-Zeilen ohne Gate-Bindung werden entfernt (DOC-05). `lib.rs`-Kopf, README und `AGENTS.md` werden entlang 6.2–6.9 neu geschrieben (DOC-01…DOC-04).
