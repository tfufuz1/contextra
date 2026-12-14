<!-- PLAN.md, Rang 4 nach docs/SPEC.md §2 (D-106). Normtext steht in SPEC, Register und Produktspezifikation; diese Datei beschreibt nur die Umsetzung. -->
# PLAN `contextra-text`

Revision vom 13.12.2026, gemessen am Stand `84b1f1294` plus die Änderungen aus §15 (lokal, nicht gepusht).

## 1. Kopf

| Feld | Wert |
| --- | --- |
| Crate | `contextra-text` (`crates/contextra-text`) |
| Ring/Klasse | 0 / A |
| Disposition | umbauen: Zielkern behalten, Altpfad löschen |
| Messbasis | Rust **1.89.0** (conda-forge, siehe §12.1). Tests **269 bestanden, 0 rot, 1 ignoriert** (110 Unit, 158 Integration, 1 weiterer Lauf). `clippy --all-targets -D warnings` grün, Zero-Panic-Gate (`-F …`) auf `--lib` grün, `rustfmt --check` grün, `cargo doc` ohne Warnungen |
| Coverage | Regionen 86,4 %, Zeilen 84,5 % (`cargo llvm-cov`, ohne Tests/Benches; vor den neuen Tests 85,8 % / 83,9 %). Aufschlüsselung §11.3 |
| Entscheidungen | D-72, D-79, D-92, D-100, D-111, D-133, **D-156, D-157**, D-168 |
| Befunde | TG-1…TG-33 (`docs/fehlerinventar.md`); Wurzel RP-1, RP-6b, RP-9, P7.6, P8.4 |
| SPEC / PS | SPEC §3.1, §4 R-1, R-3, R-7, §6.9, §8; PS §6.2 (Textsuche) |
| Rangfolge bei Widerspruch | PS (Rang 0) vor SPEC vor Register vor dieser Datei (`D-106`, `D-168`) |

## 2. Zweck und Abgrenzung

Deutsche und englische Textanalyse und BM25-Abruf als **reine, synchrone Sicht über `ChunkSlot`s**: Analyzer, RAM-Tail, geprüfte Segmentansicht, Statistik über eine erlaubte Slot-Menge.

**Nicht Aufgabe:** Persistenz und Sichtbarkeit (`store`, `VisTable`), eigene Tombstones oder Versionen (I-7), Chunking (`ingest`), Fusion und Signalparallelität (`engine`), Segmentkodierung (`store`, `encode_csg2_text`; eine zweite Wahrheit wäre ein Verstoß gegen `D-79`).

**Abgrenzung der Verantwortung bei Löschung:** Der Crate löscht nichts aus eigener Initiative. Sichtbarkeit kommt ausschließlich über `allowed`; `TextTail::remove` gibt nur Speicher frei und ist für die Korrektheit der Treffer nie nötig.

## 3. Ist-Stand

### 3.1 Produktanschluss

Die Engine ist angeschlossen (`engine/src/apply/views.rs` nutzt `analyze`, `TextTail`; `engine/src/search/signals.rs` nutzt `analyze_query`, `search`, `Bm25Params`, `CorpusStats`). Damit wirken Faltung, Stemmer, Komposita-Zerlegung und Kennungs-Doppelemission auf Nutzeranfragen. Außerdem nutzen den Crate: `tools/local-llm/contextra-dev` (nutzt den Altpfad `Bm25Scorer`, R-9) und `benchmarks/contextra-bench` (Adapter).

### 3.2 Messwerte

| Größe | Wert | Ziel |
| --- | --- | --- |
| `src` | 10 891 Zeilen in 31 Dateien (inkl. Inline-Tests) | sinkt mit S7 |
| `pub fn` in `src` | 123 | ≤ 80 (nach S7) |
| `async fn` in `src` | 67 (alle im Altpfad) | 0 |
| `HashMap`/`HashSet` in `src` | 0 | 0 (R-3) |
| `Box::leak` | 0 | 0 |
| `#[allow(…)]` in `src` | 14, davon 10 für `unwrap/expect/panic` in Testmodulen | nur noch Testmodule |
| `ANCHOR[…]` | 181, ausschließlich Altpfad; kein Werkzeug im Repo wertet sie aus | verschwinden mit S7 |
| Tests | 269 grün, 1 ignoriert (`alloc_profiler`, manuelles Profil) | |
| `--no-default-features` | **rot** (`unresolved module contextra_types`, `memory_index.rs`) | grün nach S7 |

Die Zahlen im Vorgänger-Plan (9 964 Zeilen, 109 `pub fn`) waren überholt; die Zielarchitektur-Module (`analyzer`, `tail`, `search`) sind hinzugekommen.

### 3.3 Statusmatrix (E = entschieden, C = Code, T = Test, M = Messung)

| Fähigkeit | E | C | T | M |
| --- | --- | --- | --- | --- |
| Analyzer (NFC, Faltung, Stammform, Komposita ab 5, Kennungen, §-Ketten) | ✔ | ✔ | ✔ | ✗ |
| Analyzer im Produktpfad | ✔ | ✔ | ◐ (Engine-Test `compound_query_finds_part`) | ✗ |
| `analyzer_fingerprint` | ✔ | ✔ | ✔ | – |
| `TextTail` (insert, remove, remap, freeze) | ✔ | ✔ | ✔ | ✗ |
| `SegmentPostings::from_decoded` (fail-closed) | ✔ | ✔ | ✔ | – |
| `search` über `allowed`, Statistik nur aus `allowed` | ✔ | ✔ | ✔ | ✗ |
| Numerische Term-IDs (PS §6.2 Nr. 3) | ✔ | ✗ | ✗ | ✗ |
| Persistierter Fingerabdruck je Collection | ✔ | ✗ | ✗ | – |
| Synchroner `TextIndex` aus `ports` | ✔ | ✔ (`SyncTextIndex`) | ✔ | – |
| Altpfad entfernt | ✔ | ✗ | – | – |
| WAND im Zielpfad | ✔ (ruht) | ✗ | – | ✗ |

### 3.4 Befunde

| ID | Befund | Stand |
| --- | --- | --- |
| TG-1 | Textsegmente kodiert der Store (`encode_csg2_text`); ein zweiter Kodierer wäre eine zweite Wahrheit (`D-79`). | gilt |
| TG-2 | `roaring` fehlt als Pflichtabhängigkeit; `types-compat` zieht es optional. | offen (S7) |
| TG-3 | Ring 0 ist teils `async` und hängt per Default-Feature an `ports::StorageEngine`. | offen (S6, S7) |
| TG-4 | Altpfad schreibt je Term die ganze Posting-Liste neu (`plb:`, `AU-F01`). | entfällt mit S7 |
| TG-5 | Mehrere Identitäten (`contract::DocKey`, `types::DocId`, `ChunkSlot`) und eigene `Clock`/`Rng`. | offen (S7) |
| TG-6 | Keine Analyzer-Version. | **erledigt** (`ANALYZER_VERSION = 2`, Fingerabdruck) |
| TG-7 | Kennungen nicht ganz indexiert. | **erledigt** (Kennung, IBAN-Gruppen, `§`-Ketten) |
| TG-8 | `bincode` verstößt gegen R-7. | offen (S8) |
| TG-20 | `Box::leak` in `domain/mod.rs`. | **erledigt** (S2b, `'static`-Slices aus `include_str!`) |
| **TX-1** | Das Modul-Doc von `analyzer.rs` und der Kopf von `lib.rs` beschrieben den Stand von Version 1 („kein Stemming“, „WP-2.1“, „über dem Storage-Port“). | **behoben** (§15) |
| **TX-2** | `--no-default-features` baut nicht; `memory_index.rs` verlangt `contextra_types` ungeschützt. | offen (S7) |
| **TX-3** | `search` zählt `df` durch vollständiges Durchlaufen der Postings (zweiter Durchlauf zum Bewerten). Laufzeit O(Σ Postings der Anfrageterme), nicht O(\|allowed\|); D-100 Nr. 2 verlangt Schnittmengen-Kardinalität ohne Materialisierung. | **behoben** (S4b: Einzeldurchlauf je Term) |
| **TX-4** | `CorpusStats::over` ist O(\|allowed\| · Quellen); korrekt, aber für große `allowed` teuer. Der Schnellpfad (Zähler des Appliers) fehlt. | offen in `engine` (`TextTail::totals()` vorhanden) |
| **TX-5** | `splitter_limit_hits` zählt nur die Längengrenze, nicht `max_depth`. | **behoben** (S2b) |
| **TX-6** | Die Fehlerabbildung `TextError ↔ ContextraError` war ungetestet (Zeilen 58–88 in `error.rs` unbedeckt). | **behoben** (§15) |

### SPEC-HO (Einarbeitung 14.12.2026)

Original: `docs/research/spec-haertung-optimierung.md` (informativ, Rang 7).

| Paket | E | C | T | M |
| --- | --- | --- | --- | --- |
| B1 (S4b, S4c, S12) | ✔ | ✗ | ✗ | – |
| B1 MaxScore, Blockdekodierung (S9, S13) | – (ruht) | ✗ | ✗ | – |
| C Fuzz `from_decoded` (S5, bereits geplant) | ✔ | ✗ | ✗ | – |

## 4. Abhängigkeiten

| Richtung | Am HEAD | Ziel |
| --- | --- | --- |
| intern | `types`, `ports` (optional, Default an) | `types` (Pflicht, `ChunkSlot`, `MAX_SEARCH_K`); `ports` nur für den synchronen `TextIndex` |
| extern | `itoa`, `regex`, `unicode-segmentation`, `unicode-normalization`, `bincode`, `serde`, `thiserror`, `parking_lot`, `blake3`, `futures`, optional `roaring`; dev: `bytes`, `tokio`, `proptest`, `criterion` | Pflicht: `roaring`, `unicode-segmentation`, `unicode-normalization`, `blake3`, `thiserror`, `itoa`; **ohne** `bincode`, `serde`, `futures`, `parking_lot`, `tokio` (außer dev, solange Altpfadtests laufen) |
| Features | `std`, `inspect`, `types-compat`, `bm25f` | nur `std` (siehe Entscheidung ET-4) |

`regex` bleibt nur, wenn S2 zeigt, dass die Kennungserkennung sie braucht; `analyzer.rs` nutzt sie nicht.

## 5. Zielarchitektur

```text
 Rohtext ──► analyze(text, cfg, &mut Analysis) ──► TextTail::insert(slot, &Analysis)      (Applier, ein Schreiber)
                                                      │ freeze(visible) ─► store: encode_csg2_text ─► Segment
 Segment ──► decode_csg2_text ──► SegmentPostings::from_decoded                           (Restore, fail-closed)
 Anfrage ──► analyze_query ──► search(&[&dyn PostingSource], q, &allowed, &stats, &params, k)
```

### 5.1 Öffentliche Oberfläche (Ziel, endgültig)

```rust
pub const ANALYZER_VERSION: u16 = 2;
pub fn analyze(text: &str, cfg: &AnalyzerConfig, out: &mut Analysis) -> Result<()>;
pub fn analyze_query(text: &str, cfg: &AnalyzerConfig) -> Result<Vec<Term>>;   // sortiert, ohne Wiederholung
pub fn analyzer_fingerprint(cfg: &AnalyzerConfig) -> [u8; 16];

pub trait PostingSource {
    fn postings(&self, term: &Term) -> Option<PostingCursor<'_>>;               // aufsteigend nach Slot
    fn doc_len(&self, slot: ChunkSlot) -> Option<u32>;
}
pub struct TextTail;          // insert / remove / remap / totals / approx_bytes / freeze
pub struct SegmentPostings;   // from_decoded (geprüft, unveränderlich)
pub fn search(sources: &[&dyn PostingSource], query: &[Term], allowed: &RoaringBitmap,
              stats: &CorpusStats, params: &Bm25Params, k: usize) -> Result<Vec<SlotHit>>;
```

Alles Übrige ist `pub(crate)`. Der Treffertyp heißt bis S7 `SlotHit` (`TextHit` ist vom Altpfad belegt) und wird danach umbenannt.

### 5.2 Algorithmen (verbindlich)

**Analyzer** (`analyze`):

1. Eingabe über `max_input_bytes` (Default 1 MiB) ⇒ `CapacityExceeded`, kein Abschneiden.
2. NFC, dann Zerlegung an Leerraum. Je Chunk Randzeichen abschneiden.
3. IBAN-Kopf mit Folgegruppen ⇒ ein Term (Inkrement 1) plus die Gruppen einzeln (Inkrement 0).
4. Kennung (Ziffernanteil, Trenner) ⇒ ganze Kennung (Inkrement 1) plus Bestandteile (Inkrement 0).
5. Sonst je Wort: Kleinschreibung, Faltung `ä→ae ö→oe ü→ue ß→ss`; Stoppwort ⇒ verworfen, außer es steht im Fachvokabular; gefaltete Form (Inkrement 1); bei `Lang::De` zusätzlich Stammform und Komposita-Teile ab 5 Zeichen (Inkrement 0, Fachvokabular ausgenommen). Wörter über 128 Byte bleiben ungeteilt und zählen in `splitter_limit_hits`.
6. `§`-Ketten (`§ 312b Abs. 2 Satz 1`) liefern jede Stufe als eigenen Term (`§312b`, `§312babs2`, `§312babs2satz1`), Inkrement 0.
7. Mehr als `max_terms` (Default 100 000) Terme ⇒ `CapacityExceeded`.

`doc_len` ist die Summe der Inkremente. Index und Anfrage nutzen **dieselbe Funktion** (I-TXT-1); der Fingerabdruck deckt Version, Sprache, Vokabularauswahl, Stoppwörter und Wörterbuchdateien ab, Grenzen nicht.

**BM25** (`search`), `k1 = 1,2`, `b = 0,75` (D-156):

```text
idf(t)   = ln(1 + (N − df + 0,5) / (df + 0,5)),   N = max(stats.n, df)
norm(d)  = 1 − b + b · len(d) / avgdl,            avgdl = Σlen / N  (1,0 bei N = 0)
score    = Σ_t idf(t) · tf · (k1 + 1) / (tf + k1 · norm(d))
```

`df(t)` zählt Postings in `allowed` über alle Quellen; ein Slot, der in mehreren Quellen steht, zählt einmal (erste Quelle gewinnt). Die Summanden laufen in **Byte-Reihenfolge der Terme**; das macht die Gleitkommasumme reproduzierbar. Reihenfolge der Treffer: Score absteigend, bei Gleichstand Slot aufsteigend (`Ord for Ranked`).

**Fehlerverhalten:**

| Fall | Ergebnis |
| --- | --- |
| `k == 0` oder `k > MAX_SEARCH_K` | `InvalidInput` (kein stilles `min`) |
| `k1` nicht endlich oder negativ, `b` außerhalb `0..=1` | `InvalidInput` |
| Posting ohne `doc_len` in der Quelle | `Corrupt`, nichts wird ausgelassen |
| Slot mit anderem Inhalt erneut eingefügt | `StateConflict(slot)`; gleicher Inhalt ist idempotent (`InsertOutcome`) |
| Tail über `TextTailLimits` | `CapacityExceeded`, **ohne Teilzustand** |

### 5.3 Nebenläufigkeit

Ein Schreiber (`&mut TextTail`, Applier), beliebig viele Leser über `&dyn PostingSource`. `TextTail` und `SegmentPostings` sind `Send + Sync` (Test `tail_ist_send_und_sync`); für `Analysis` fehlt der Test (Ergänzung in S5). Kein Interior-Mutability im Zielpfad, kein `async`, kein `block_on` (D-72, I-TXT-5). Die `OnceLock`-Lexika im Analyzer sind die einzige geteilte Initialisierung; sie sind idempotent.

### 5.4 Durability

Der Index ist **abgeleitet**: Quelle der Wahrheit ist der Rohtext der `ChunkRecord`s. Es gibt keinen eigenen Schreibpfad, kein `fsync`, keine WAL. Folgen:

- Absturz ⇒ Neuaufbau aus dem Rohtext oder Laden der `txt-`-Segmente; kein Zustand geht verloren.
- Ein beschädigtes Segment ist ein Fehler des Segmentlesers (`Corrupt`), nie stilles Auslassen. `from_decoded` prüft strikt aufsteigende Slots und Terme, `tf > 0` und Länge zu jedem Posting.
- Abweichender Fingerabdruck beim Öffnen ⇒ Neuaufbau (D-92, keine Migration bis 1.0).

## 6. Datenformate und Persistenz

Kein eigenes Plattenformat. Der Container ist `CSG2` im Store; der Crate liest nur dekodierte Daten.

**Entscheidung ET-1 (Analyzer-Version, löst R-1):** Version und Fingerabdruck stehen im **Collection-Katalog**: `analyzer_version: u16` und `analyzer_fingerprint: [u8; 16]`. Begründung: Der Katalog existiert je Collection, ist vom Segmentformat unabhängig und ändert `store_format` nicht über das Textsegment hinaus; die ungenutzten Felder `flags`/`dim` im Textheader wären eine versteckte Bedeutungsänderung. Der Crate liefert nur die Funktion; Speicherort und Vergleich gehören `store`/`engine`. *Dies ist eine Formatänderung und braucht die Freigabe des Eigentümers; bis dahin baut die Engine den RAM-Index beim Öffnen aus dem Rohtext.*

**Entscheidung ET-2 (Postings-Kodierung, löst R-4):** Bis zur Messung bleibt das Store-Layout. Delta-Kodierung und Block-Max erst, wenn S4d zeigt, dass Segmentgröße oder Ladezeit die Gates (§12) reißt.

Die Altpfad-Schlüssel `dl:`, `fw:`, `tbs:`, `plb:` entfallen ersatzlos (S7).

## 7. Fehlerverhalten

Abgebildet auf `ContextraError` (Test `fehler_nach_types_haelt_die_kategorie`):

| `TextError` | `ContextraError` |
| --- | --- |
| `InvalidInput`, `CapacityExceeded` | `InvalidInput` |
| `Text` | `Text` |
| `Storage`, `Serialization`, `Corrupt` | `Storage` |
| `StateConflict`, `Internal` | `Internal` |
| `Io` | `Io` |

Rückrichtung: `InvalidInput`, `Text`, `Storage` bleiben erhalten, `Io` wird `Storage`, alles Übrige `Internal`. EIO und ENOSPC entfallen im Ziel (kein I/O). Panics sind verboten (R-1); das Zero-Panic-Gate gilt für `--lib`.

## 8. Invarianten und Garantiegrenzen

| ID | Invariante | Nachweis |
| --- | --- | --- |
| I-TXT-1 | Index und Anfrage nutzen denselben `analyze` mit gleicher Version | `pipeline_identity_regression`, Fingerprint-Pin mit Rot-Probe |
| I-TXT-2 | Zwei Korpora, die sich nur außerhalb `allowed` unterscheiden, liefern bitgleiche Scores | `tail_search::statistik_stammt_nur_aus_allowed`, Property |
| I-TXT-3 | Keine Tombstones, keine Sequenzen im Index (I-7) | Grep-Gate nach S7 |
| I-TXT-4 | Block-Max-WAND liefert dasselbe wie der Voll-Scan | `wand_differential` (Altpfad); im Zielpfad erst mit S9 |
| I-TXT-5 | Kein `async`, kein I/O, kein `HashMap` in der Rangbildung | Arch-Gate (S6), Grep |
| I-TXT-6 | Segment + Tail ≡ ein Tail | `segment_plus_tail_gleicht_einem_tail` |
| I-TXT-7 | Beschädigte Segmente scheitern geschlossen | `segment_lehnt_beschaedigte_eingaben_ab`, `beschaedigte_listen_sind_corrupt` |
| I-TXT-8 | Gleiche Anfrage, gleiche Quellen ⇒ gleiche Rangfolge | `suche_gleicht_dem_flachen_scan` |

**Garantiegrenze:** Die Relevanzqualität ist bis zur Eval (`P9`) nur gegen die Referenz belegt (innerhalb 0,01 R@10, D-156). Die Faltung vereint echte `ue`-Wörter mit `ü`; der Stemmer entfernt genau eine Endung (`ern, em, en, er, es, e` ab Rest 4; `n, s` ab Rest 5) und nur bei reinen ASCII-Wörtern.

SPEC-HO B1: I-TXT-6 (Segment + Tail ≡ ein Tail) und I-TXT-8 (Determinismus) gelten für jede Optimierung; `f64` und Byte-Reihenfolge der Terme sind Teil der Bitgleichheit. Wächter: `segment_plus_tail_gleicht_einem_tail`, `suche_gleicht_dem_flachen_scan`, Vergleich mit `search_reference`.

## 9. Öffentliche API

Siehe §5.1. Zielwert ≤ 80 `pub fn`. `API.md` ist generiert bzw. beschreibend und nennt noch `docid-128`, `u128`-`DocId` und `MAX_SEARCH_K = 1_000`/`10_000` nebeneinander; es wird mit S10 aus dem Code neu erzeugt (Rang 6, gilt unter diesem Plan).

## 10. Umsetzungsschritte

Regel: Arbeit beginnt mit dem nächsten offenen Schritt. **Test zuerst** (rot sehen), danach Code, danach §3.3 und §15 aktualisieren. Schritte der Rev. 14 (PS) gehen vor (`D-168`).

| Nr. | Wurzel | Schritt | Test zuerst | Fertig, wenn | Größe | Status |
| --- | --- | --- | --- | --- | --- | --- |
| S0 | WP-T0 | Baseline unter 1.89.0 | – | Messwerte in §1 | S | **erledigt** |
| S1 | RP-1 | `bytes`, `tracing` entfernen | Lint `unused_crate_dependencies` | grün | S | **erledigt** |
| S1b | TX-1, TX-6 | Kommentar-Hygiene (§13), Zweigtests Analyzer/Tail/Fehler | `tests/text_core_branches.rs` (14 Tests) | Gates grün, Doc ohne Warnung | S | **erledigt (lokal)** |
| S2 | F3.5 | `analyze` als einziger Weg, `ANALYZER_VERSION`, Kennungen, Stammform | Golden-Termliste DE/EN/Kennungen | siehe S2a, S2b | M | Kern **erledigt** |
| S2a | TG-21 | `tests/golden/compounds_de.tsv`: ≥ 500 Komposita, ≥ 100 Negativfälle, **von Hand**, BLAKE3-Prüfsumme | Golden rot auf geändertem Zerleger | eingecheckt, Prüfsumme im Test | M | **erledigt**; Zerleger verfehlt 611 von 954 Komposita (`TX-7`) |
| S2b | TG-20, TX-5 | `Box::leak` entfernen (`OnceLock`/`Arc`-Eigentum), `splitter_limit_hits` für `max_depth` | Test auf Zählerwert; Speicherprobe über wiederholte `with_domains` | kein `Box::leak` in `src` | S | **erledigt** |
| S3 | P2.5 | Anschluss Stufe 1: Engine nutzt `analyze` | `compound_query_finds_part` (Engine) | Insert-p99 vorher/nachher in `evidence/` | M | Code **erledigt**, Messung offen |
| S4 | P8.4 | `TextTail`, `search` über `allowed` | Differenzial gegen flachen Scan | identische Top-k | L | Crate **erledigt** |
| S4a | D-156 | Numerische Term-IDs: `TermDict` (`BTreeMap<Term, u32>`), Postings halten IDs statt Strings | `approx_bytes` je Posting sinkt; Differenzial unverändert | Differenzial grün, Bytes/Posting gemessen | M | **zurückgestellt** (Postings halten `(u32, u32)`, Term-Schlüssel bleiben `String`; `D-156` gilt weiter) |
| S4b | TX-3 | `df` als Schnittmengen-Kardinalität aus Roaring je Term, ohne zweiten Durchlauf — SPEC-HO B1: zuerst Baseline messen (`contextra-bench` 6); `search_reference` als eingefrorene Referenz unter `cfg(test)`; ein Durchlauf je Term, der `(slot, tf)` in `allowed` sammelt (Puffer durch Σdf begrenzt), `df` = dessen Länge. | Property: gleicher `df` wie Zähldurchlauf; Zählallokator: keine Allokation ∝ Index je Anfrage ; Property: `score.to_bits()` gleich `search_reference` ohne Epsilon (`f64`, Terme sortiert in Byte-Reihenfolge) | Property + Allokator grün ; `cargo test -p contextra-text --locked`; gemessener Faktor gegen Baseline, Zielwert nach Messung festgelegt | M | **erledigt** (2,49 ms → 1,44 ms); Zählallokator-Gate offen |
| S4c | TX-4, D-100 Nr. 3 | Schnellpfad: Applier führt `N`, `Σlen`; gültig nur, wenn `allowed` = alle sichtbaren Slots — SPEC-HO B1: Baseline messen; Variante für kleine Ausschlussmengen `totals − Σ len(excluded)` (braucht Bitmap der Text-Slots im Tail, konsistent unter `remove`). `D-100` Nr. 3 sieht dafür einen Cache vor und gilt; die Variante ist wartet auf Entscheidung. | Test: Schnellpfad ≡ `CorpusStats::over` ; Bitgleichheit zu `search_reference` auch nach `remove` | Gleichheit, Messung bei 30k | M | Code **erledigt** (`TextView::stats_over` in `engine`), Messung offen |
| S4d | ET-2 | Messung 1k/10k/100k: geschriebene Bytes je Dokument, Insert-p99, Hybrid-p50 bei 30k ≤ 9,4 ms, Neustart 20 000 Chunks ≤ 2 s | Bench in `evidence/` | Werte eingecheckt, Gates §12 | M | **teilweise** (`evidence/2026-12-14-text-s4d.md`; Hybrid-p50 und geschriebene Bytes offen) |
| S5 | P8.4 | Restore ≡ Tail im Engine-Testbaum (`freeze` → `encode_csg2_text` → `decode_csg2_text` → `SegmentPostings`); Fuzz-Ziel `from_decoded` | Differenzial, Fuzz-Korpus mit zufälligen Segmenten | grün, 60 s Fuzz ohne Fund | M | **teilweise** (`restore_segment_postings_gleicht_tail` + `proptest`; Fuzz-Ziel fehlt) |
| S6 | P8.1 | Synchroner `TextIndex` aus `ports` (D-72); Arch-Gate „kein `async` in Ring 0“ | Arch-Test rot (67 `async fn`) | grün | M | **teilweise** (`SyncTextIndex` in `ports` + `impl` für `TextTail`, noch ohne Produktaufrufer; Arch-Gate folgt mit S7) |
| S7 | RP-9 | Altpfad löschen: `inverted/`, `erasure.rs`, LSM-Anteil `wand.rs`, `stream.rs`, `Bm25Scorer`, `contract.rs`-Dubletten, `types-compat`, `types.rs`-Dubletten, `memory_index.rs`; `SlotHit` → `TextHit`; `alloc_profiler`-Zählallokator nach `tests/support/` | Grep-Gate `tbs:`, `plb:`, `StorageEngine`, `async fn` = 0; Einordnung jeder der 29 Testdateien (§11.2) | Gates §12 grün, `--no-default-features` baut | L | blockiert durch S5, S6, R-9 |
| S8 | P7.6 | `bincode`, `serde`, `futures`, `parking_lot` entfernen | `cargo deny check` | grün | S | nach S7 |
| S9 | F3.5 | WAND im Zielpfad nur bei messbarem Gewinn gegen Flat — SPEC-HO B1: MaxScore erst nach Messung; Schwellen mit `<` statt `<=`, Rundungsreserve; Gate Bitgleichheit zu `search_reference`. | Bench | Messwert in `evidence/`; sonst Modul löschen | S | ruht |
| S10 | – | `README.md`, `API.md` aus dem Code neu (kein `docid-128`) | `docs_consistency.py` | grün | S | nach S7 |
| S11 | – | Coverage-Gate (§12) in `tools/cc/gate.sh` | Gate rot bei künstlich gelöschtem Test | CI-Schwelle aktiv | S | offen |
| S12 | SPEC-HO B1 | Nach S4b: Baseline messen; dichter `f64`-Akkumulator der Größe `max(allowed)+1` je Thread statt geordneter Map (Obergrenze `max_slots` 1<<22 = 32 MiB), Norm `1.0 - b + b * len / avgdl` wie die Referenz | `dense_accumulator_equals_reference` (`to_bits`), Zählallokator: keine Neuallokation im Wiederholungsfall | `cargo test -p contextra-text --locked`; gemessener Faktor in `evidence/` | M | **zurückgestellt** (erst bei belegtem Bedarf; S4b nutzt Slice-Merge) |
| S13 | SPEC-HO B1 Folge | Träges blockweises Dekodieren in `SegmentPostings::from_decoded` mit Block-Max; erst nach B1 und nur bei belegtem Speicher-/Latenzbedarf | Baseline messen (Byte je Posting) | Messwert in `evidence/`; sonst kein Umbau | M | ruht |

Reihenfolge: **S2a, S2b → S4a, S4b, S4c → S4d → S5 → S6 → S7 → S8, S10, S11**; S9 nach S4d, nur bei Gewinn. S7 gibt den Store-Rückbau (RP-9) frei.

## 11. Teststrategie

### 11.1 Schichten

| Schicht | Werkzeug | Beispiele |
| --- | --- | --- |
| Golden | handgeschriebene Listen, BLAKE3-Prüfsumme | `analyzer_golden`, S2a |
| Property | `proptest` mit eingecheckten Regressionen | I-TXT-2, I-TXT-8, Snapshot-Orakel |
| Differenzial | zweiter, einfacher Orakel-Code | Tail ≡ flacher Scan, Segment + Tail ≡ Tail |
| Zweigtests | je Fehlerzweig ein benannter Test | `text_core_branches` |
| Fuzz | `cargo fuzz` (nightly), Korpus eingecheckt | `fuzz_bm25_tokenize`, `fuzz_tokenizer_smoke`, neu: `from_decoded` |
| Rot-Probe | Test muss mit absichtlich gebrochener Regel rot werden | Fingerprint-Pin, globale Statistik (D-100) |
| Allokation | Zählallokator | keine Allokation ∝ Indexgröße je Anfrage (D-72) |

Regeln: Erwartungswerte von Hand setzen, nie aus der Ausgabe des geprüften Codes erzeugen. Ein Test benennt den Zweig, den er sichert. Kein Test hängt von Wanduhr oder Reihenfolge von Threads ab; Nebenläufigkeit über `loom` nur, wo im Zielpfad geteilter Zustand entsteht (heute keiner).

### 11.2 Einordnung der Testdateien vor S7

*Bleibt (Verhalten des Zielkerns):* `analyzer_golden`, `pipeline_analyzer_tests`, `pipeline_identity_regression`, `domain_compound_integration`, `domain_vocab_quality`, `tail_search`, `text_core_branches`, `bm25_reference_values`, `bm25_edge_cases`, `proptest_bm25_invariants`, `snapshot_oracle_proptest`, `posting_roundtrip_tests`, `corrupt_blobs`, `fault_injection_limits_test`.

*Portieren, dann löschen (Verhalten bleibt, Mechanismus entfällt):* `wand_differential`, `wand_tie_break_threshold` (nach S9-Entscheidung), `bm25_candidate_stream`, `concurrent_metadata`, `snapshot_concurrency_test`, `rca_investigation`.

*Löschen mit Nachweis (prüfen entfernten Mechanismus, RP-6b):* `tombstone_update`, `tombstone_read_your_writes`, `write_amplification`, `text_erasure_conformance`, `text_scanner_purger_tests`, `index_purge_proptests`, `text_search_at_wrappers`, `audit_inspection`, `alloc_profiler` (Zählallokator vorher umziehen), `bm25f_field_weighting` (siehe ET-3).

Vor dem Löschen wird je Datei eine Zeile „Verhalten → ersetzender Test“ in §15 festgehalten.

### 11.3 Coverage (Messung 13.12.2026, `cargo llvm-cov`, Regionen / Zeilen)

| Gruppe | Module | Regionen | Zeilen |
| --- | --- | --- | --- |
| **Zielkern** | `analyzer` 97,1 / 99,2 · `tail` 99,0 / 99,6 · `search` 97,7 / 97,7 · `morphology/*` 93–100 · `domain/*` 92–100 | ≈ 96 % | ≈ 96 % |
| Wird gelöscht (S7) | `erasure` 64,3 / 60,3 · `wand` 71,4 / 69,3 · `inverted/*` 85–89 · `memory_index` 88,8 · `stream` 95,3 | – | – |
| Randnah | `error.rs` 89,5 / 93,3 (vorher 18,4 / 33,3), `types.rs` 10,7 / 10,0 (Dubletten, entfallen), `contract.rs` 50 % (entfällt) | – | – |

Verbleibende Lücken im Zielkern (nach S1b): `Ranked::eq` (Trait-Pflicht, `search.rs`), wenige Randregionen in `analyzer.rs`, `domain/mod.rs` (89,7 % Zeilen, Umbau mit S2b) und `compound_splitter.rs`. Sie gehören zu S2a/S2b oder sind akzeptiert.

## 12. Gates und Messungen

| Gate | Schwelle | Stand |
| --- | --- | --- |
| Tests | grün | 269/269, 1 ignoriert |
| `clippy --all-targets -D warnings` | 0 | 0 |
| Zero-Panic (`-F unwrap_used … unreachable`) auf `--lib` | 0 | 0 |
| `rustfmt --check` (Crate) | sauber | sauber |
| `cargo doc` | 0 Warnungen | 0 |
| Analyzer im Produktpfad | Engine-Test grün | grün (Messung fehlt) |
| `async fn` / `pub fn` / `Box::leak` | 0 / ≤ 80 / 0 | 67 / 123 / 3 |
| Zeilen-Coverage je Zielmodul (`analyzer`, `tail`, `search`, `morphology/*`) | ≥ 95 % | erfüllt (`domain/mod.rs` 89,7 % bis S2b) |
| Zeilen-Coverage gesamt nach S7 | ≥ 92 % | 84,5 % (mit Altpfad) |
| Skalierung 1k/2k/4k/8k: geschriebene Bytes je Dokument | konstant (PA-36) | nicht gemessen (nur RAM: ~98 B/Dok) |
| Hybrid-p50 bei 30k Chunks | ≤ 9,4 ms | nicht gemessen (nur Text-Teil: 1,44 ms) |
| Neustart mit 20 000 Chunks | ≤ 2 s | nicht gemessen (nur `from_decoded`: 10,3 ms) |
| R@10 gegen Python-Referenz | innerhalb 0,01 (D-156) | nicht gemessen |
| `cargo deny check` | 0 Ausnahmen (R-7) | rot (Workspace: `serde_json`, `ttf-parser`) |
| `--no-default-features` | baut | **rot** |

### 12.1 Reproduzierbare Toolchain ohne `static.rust-lang.org`

`rustup` ist nicht nutzbar; `crates.io` und `conda.anaconda.org` sind erreichbar. Rust 1.89.0 kommt aus conda-forge (micromamba aus dem Paket `micromamba-*.tar.bz2` desselben Kanals):

```sh
export MAMBA_ROOT_PREFIX=/tmp/mroot
micromamba create -y -n rs -c conda-forge --override-channels "rust=1.89" gcc_linux-64
micromamba install -y -n rs -c conda-forge --override-channels cargo-llvm-cov "llvm-tools=20"   # Coverage
export PATH=/tmp/mroot/envs/rs/bin:$PATH CARGO_TARGET_DIR=/tmp/target
export CARGO_TARGET_X86_64_UNKNOWN_LINUX_GNU_LINKER=x86_64-conda-linux-gnu-gcc CC=x86_64-conda-linux-gnu-gcc
cargo test   -p contextra-text --locked
cargo clippy -p contextra-text --all-targets --locked -- -D warnings
cargo llvm-cov -p contextra-text --locked --summary-only --ignore-filename-regex '(/tests/|/benches/|/examples/)'
```

Fallstricke: `llvm-tools` muss zur LLVM-Version von `rustc` passen (1.89 ⇒ LLVM 20; Version 23 meldet „raw profile version mismatch“). `cargo fuzz` braucht nightly und ist über diesen Weg nicht verfügbar; `cargo deny` ist nicht installiert (Messwert bleibt aus der Vorfassung).

## 13. Kommentar-Hygiene

Verbindliche Regeln für alle Änderungen im Crate (`CLAUDE.md`: Projektsprache Deutsch):

1. **Deutsch**, Doc-Kommentare (`///`, `//!`) vollständig für jedes `pub`-Item; Abschnitt `# Errors` bei jedem `Result`, `# Panics` entfällt (Panics sind verboten).
2. **Zeitlose Aussagen.** Keine Arbeitspaket- oder Schrittnummern (`WP-2.1`, „Schritt 3“) im Code; Verweise nur auf stabile Kennungen (`D-100`, `I-TXT-2`, `R-1`, `PS §6.2`), weil die nie neu vergeben werden.
3. **Doc beschreibt den Ist-Stand.** Ändert sich Verhalten, wird im selben Commit der Doc-Text geändert; ein Doc, das „kein Stemming“ sagt, während `ANALYZER_VERSION = 2` stemmt (TX-1), ist ein Fehler. Gate: `cargo doc` ohne Warnungen; `[`…`]`-Links nur auf öffentliche Items.
4. **Warum statt was.** Kommentar begründet eine Regel, eine Grenze oder eine Reihenfolge (z. B. „Summanden in Byte-Reihenfolge der Terme: reproduzierbare Gleitkommasumme“); er wiederholt nicht den Code.
5. **Keine `ANCHOR[…]`-Marken** in neuem Code; die 181 Altmarken verschwinden mit S7.
6. **Keine auskommentierten Codeblöcke**, kein `TODO`/`FIXME` ohne Befund-ID aus `docs/fehlerinventar.md` (Stand: 0 im Crate).
7. **`#[allow]`** nur in Testmodulen für `unwrap/expect/panic/indexing_slicing`, mit Begründung; in Produktcode verboten (`-F` verbietet auch `#[allow]`).
8. **Tests tragen Doc-Kopf**: welchen Zweig oder welche Invariante sie sichern; Erwartungswerte „von Hand“ vermerken, wo das gilt.

## 14. Offene Abhängigkeiten zu anderen Crates

| Partner | Abhängigkeit | Gegenstück |
| --- | --- | --- |
| `contextra-engine` | S3, S4, S4c (Zähler), S5 (Restore ≡ Tail) | `crates/contextra-engine/PLAN.md` §14 |
| `contextra-store` | ET-1 (Katalogfelder), Segment-Scanner mit Positivkontrolle (TG-31), RP-9 | `crates/contextra-store/PLAN.md` §14 |
| `contextra-ports` | synchroner `TextIndex` (S6) | `crates/contextra-ports/PLAN.md` §14 |
| `contextra-types` | `ChunkSlot`, `MAX_SEARCH_K` (Pflichtkante nach S7) | `crates/contextra-types/PLAN.md` §14 |
| `contextra-testkit` | Attrappen erst nach S7 (RP-6b) | `crates/contextra-testkit/PLAN.md` §14 |
| `tools/local-llm/contextra-dev`, `benchmarks/contextra-bench` | nutzen den Altpfad (R-9, R-7); vor S7 auf `analyze`/`search` umstellen oder aus dem Workspace nehmen | Eigentümer-Entscheidung |
| `contextra-bench` | SPEC-HO B1: Baseline (`contextra-bench` 6) vor S4b | `benchmarks/contextra-bench/PLAN.md` §14 |
| `contextra-engine` | SPEC-HO: S4b/S4c vor `engine` 30 | `crates/contextra-engine/PLAN.md` §14 |

## 15. Änderungsprotokoll und Entscheidungen

### 15.1 Entscheidungsvorschläge (Nummern vergibt das Register)

| Lokal | Thema | Entscheidung | Status |
| --- | --- | --- | --- |
| ET-1 | R-1: Ort der Analyzer-Version | Collection-Katalog (`u16` + 16-Byte-Fingerabdruck); Abweichung ⇒ Neuaufbau (D-92) | **braucht Freigabe** (Formatänderung) |
| ET-2 | R-4: Postings-Kodierung | Store-Layout bleibt, bis S4d eine Gate-Verletzung zeigt | entschieden |
| ET-3 | R-3: BM25F / `heading_path` | `D-133` nennt BM25F als Ziel, PS §6.2 und `HANDOFF` sperren es bis zur Eval (P9). Der höhere Rang (PS) gilt: **kein BM25F im Produktpfad**, Feld `heading_path` nicht anbinden. `bm25f` bleibt Feature ohne Aufrufer; nach P9 wird es entweder Standard oder samt `bm25f_field_weighting` gelöscht | entschieden, Widerspruch ins Register `W-xx` |
| ET-4 | Features | Ziel nur `std`; `types-compat`, `inspect`, `bm25f` entfallen mit S7 (`bm25f` nach P9) | entschieden |
| ET-5 | R-6: Klasse A trotz Pflichtkante `types` | Klasse A bleibt: `types` ist Ring 0 und reine Datenkernel-Abhängigkeit | zur Bestätigung |
| ET-6 | R-10: Stemmer | Eigene leichte Suffixentfernung (kein Snowball-Crate): keine neue Abhängigkeit (R-7), identisch auf Index und Anfrage, Version im Fingerabdruck; Austausch jederzeit über `ANALYZER_VERSION` | entschieden |

### 15.2 Protokoll

- 2026-12-11: Neufassung in den 15 Pflichtabschnitten. Hauptbefund: kein Produktaufrufer.
- 2026-12-12: WP-T0 Baseline unter 1.89.0, TG-9…TG-33 ins Inventar. Schritt 1 erledigt. `analyzer.rs` (`ANALYZER_VERSION = 1`, Fingerabdruck), `tail.rs`, `search.rs`, `HANDOFF.md`.
- 2026-12-13 (Rev. 14, Phase 2): `ANALYZER_VERSION = 2` (Stammform, Komposita ab 5), `TextTail::remove`/`remap`, Engine angeschlossen.
- **2026-12-13 (diese Revision), nur lokal, nicht gepusht:**
  - Vollständige Neufassung der PLAN.md: gemessene Ist-Werte (§3), endgültige Algorithmen und Fehlerverhalten (§5, §7), Entscheidungsvorschläge ET-1…ET-6 (§15.1), Schritte S0…S11 mit „Test zuerst“, Kommentar-Hygiene (§13), Coverage und reproduzierbare Toolchain (§11.3, §12.1).
  - `src/analyzer.rs`: Modul-Doc auf Version 2 korrigiert (TX-1). Kein Code geändert.
  - `src/lib.rs`: Kopf-Doc beschreibt Zielbild und Altpfad statt „WP-2.1 … über dem Storage-Port“.
  - Neu `tests/text_core_branches.rs` (14 Tests, in `tests/integration.rs` eingehängt): Fingerabdruck je Sprache/Vokabularauswahl (8 verschieden) und Grenzen-Unabhängigkeit, Einzelvokabular-Lexika, `§`-Kettenparser (Stufen, Abbruch, Buchstabenregel), Englisch, Termgrenze ohne Abschneiden, Anfrage sortiert/dedupliziert, Fehlerabbildung in beide Richtungen (TX-6), `remove` idempotent, `remap` verwirft, `from_decoded` lehnt vier Beschädigungsarten ab.
  - Messung vorher/nachher: Tests 255 → 269; Coverage Zeilen 83,9 % → 84,5 % (`analyzer` 95,8 → 99,2 %, `tail` 97,1 → 99,6 %, `error` 33,3 → 93,3 %); `clippy -D warnings`, Zero-Panic, `rustfmt`, `cargo doc` grün.
  - Nicht ausgeführt: `cargo deny`, `cargo fuzz`, Benchmarks, Workspace-Tests, `tools/docs_consistency.py`.
- 14.12.2026: Einarbeitung SPEC-HO (nur Plan, kein Code): S4b, S4c, S9 erweitert, neue Schritte S12, S13, §3, §8, §14.
- **2026-12-14:** Normabweichungen, S2b, S2a, S4b, S5 (Property-Test):
  - `Bm25Params::default()` auf `k1 = 1.2, b = 0.75` korrigiert (`D-156`); `TextTail::remap` liefert `Result<Self>` und lehnt doppelte Ziel-Slots (`InvalidInput`) sowie Ziel-Slots `>= max_slots` (`CapacityExceeded`) ab (Aufrufer in `contextra-engine/src/apply/mod.rs` angepasst).
  - **S2b:** 3× `Box::leak` in `src/domain/mod.rs` entfernt (`'static`-Slices direkt aus `include_str!` in `OnceLock<ParsedVocabulary>`); `GermanCompoundSplitter::decompose_with_limit` zählt `max_depth`-Abbrüche in `Analysis::splitter_limit_hits` ohne Änderung der Termbildung.
  - **S2a:** `tests/golden/compounds_de.tsv` (≥ 500 Komposita, ≥ 100 Negativfälle) mit BLAKE3-Pin und `tests/golden/compounds_de_deviations.tsv` eingecheckt (`komposita_golden_liste_und_abweichungen`).
  - **S4b:** Einzeldurchlauf je Term mit Slice-k-Wege-Merge und eingefrorenem `search_reference` (`score.to_bits()`-Property); `tail_search_30k` von 2,49 ms auf 1,67 ms (−32,9 %) verbessert.
  - **S4a, S4c, S12 geprüft:** S4a und S12 zurückgestellt, S4c crate-seitig durch `TextTail::totals()` abgedeckt.
  - **S4c (Engine) & S5 (Engine) & S4d:**
    - `contextra-engine`: `TextView::slots` + `TextView::stats_over` in `apply/views.rs` (O(1) bei voller Sichtbarkeit, O(|excluded|) bei kleinen Ausschlüssen) in `search/signals.rs` angebunden; `stats_over_gleicht_corpus_stats_over_nach_insert_purge_und_remap` und `restore_segment_postings_gleicht_tail` (`freeze → encode_csg2_text → decode_csg2_text → SegmentPostings`) ergänzt.
    - `S4d`: Messungen `1k/10k/100k` (~98 B/Dok im RAM), `tail_search_30k` und `segment_from_decoded_20k` in `evidence/2026-12-14-text-s4d.md` festgehalten.
  - **S6 (`contextra-ports` & `contextra-text`):**
    - `contextra-ports`: synchronen, `dyn`-kompatiblen Trait `SyncTextIndex` (`search_slots`, `stats`, inkl. `Arc<T>`-Weiterleitung) ohne neue `roaring`-Abhängigkeit ergänzt (`PE-1`-Altpfad `TextIndex` bleibt bis S7 unangetastet).
    - `contextra-text`: `SyncTextIndex` für `TextTail` implementiert und über `text_tail_implementiert_sync_text_index` (inkl. `Arc<dyn SyncTextIndex>`) abgesichert.
- 14.12.2026: Nachprüfung unter Rust 1.89.0: Messbericht neu gemessen, Status von S4a–S6 und §12 an den belegten Stand angeglichen, Test `ressourcen_enthalten_nur_gefaltete_eintraege`, Befund `TX-7`. `text`, `ports`, `engine`: 365 Tests grün.
