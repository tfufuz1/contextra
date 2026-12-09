# Implementierungsspezifikation `contextra-text`

Principal Rust Engineering · Stand 09.12.2026 · Basis: `main` @ `5b38220` · Normquellen: MSA v5.0 (SPEC §3.1, §6.9, §8.2, §8.4, §8.5, §10.6, §11), Register Rev. 13 (`D-69`, `D-71`, `D-72`, `D-92`, `D-99`, `D-100`, `D-133`, `R-02`), `crates/contextra-text/PLAN.md` (Rang 4) · Partner: Implementierungsspezifikation `contextra-engine` (Befund G-3)

## 1. Zweck, Geltung und Rangfolge

Dieses Dokument macht aus den Entscheidungen zum Volltext eine umsetzbare Spezifikation: Datenmodell über `ChunkSlot`, Analyzer-Vertrag, RAM-Tail, Segmentformat, Statistik über die erlaubte Menge, Suchalgorithmus, Nebenläufigkeit und Arbeitspakete. Es ersetzt keine Norm. Bei Widerspruch gilt SPEC vor Register, Register vor `PLAN.md`, `PLAN.md` vor diesem Dokument. Befunde aus der Codeanalyse, die über `PLAN.md` hinausgehen, sind als **TG-x** markiert und vor Umsetzung als Register-Eintrag oder `PLAN.md`-Änderung zu bestätigen.

## 2. Auftrag (Soll)

`contextra-text` ist Ring 0, Klasse A: eine synchrone, I/O-freie Bibliothek. Sie liefert den deutschen Analyzer (Normalisierung, Komposita je Teilkomponente, Kennungs-Doppel-Emission), BM25F mit den Feldern Text und `heading_path`, WAND über unveränderliche Segmente und ein RAM-Tail, sowie die Statistik je Anfrage über `allowed` (`D-100`).

Nicht Aufgabe: Zugriffsentscheidung und Sichtbarkeit (kommen als `&RoaringBitmap` aus dem `QueryScope` der Engine), Dateien schreiben oder lesen (Store), Transaktionen, Tombstones, LSM-Schlüssel. Nach SPEC §8.4 entfallen die Schlüssel `pl:`, `plb:`, `dl:`, `fw:`, `tbs:` vollständig; Löschung wirkt ausschließlich über die Sichtbarkeitstabelle (`D-68`).

## 3. Ist-Analyse am HEAD

### 3.1 Umfang und Aufbau

`src/` hat 9 964 Zeilen und 111 `pub fn` (Ziel ≤ 80), dazu 32 Testdateien, ein Bench und zwei Fuzz-Targets (nur Tokenizer). Kernmodule: `tokenizer.rs` (1 003 Zeilen), `morphology/` (Komposita-Splitter, Trie, Stoppwörter), `domain/` (Fachvokabular Recht und Medizin), `bm25.rs` (BM25 und BM25F), `posting_list.rs` (`PostingList`, `ResidentPostingIndex`), `wand.rs` (Block-Max-WAND gegen `StorageEngine`), `inverted/` (`InvertedIndex<S: StorageEngine>`), `erasure.rs`, `stream.rs`, `memory_index.rs` (`MemoryTextIndex`), `contract.rs`.

### 3.2 Schreibpfad

`InvertedIndex::upsert_document(tx: TxId, doc_id: DocId, text)` ist `async` und schreibt je Dokument in den LSM: `dl:{doc}` (Länge), `fw:{doc}` (Vorwärtsindex, `bincode`), `tbs:{doc}:{term}` (Tombstones) und je Term die vollständige Posting-Liste `plb:` neu. Das ist der quadratische Pfad aus `AU-F01` (≈ 25·n² Byte, Skalierungslauf bricht unter 10 000 Dokumenten ab) und die Ursache von `N-02` (`O(df)`-Rewrite), `N-03` (Sichtbarkeitsleck über Transaktionen) und `N-07` (verlorene Aktualisierung bei parallelem Schreiben derselben Liste). Die Statistik `N`/`avgdl` wird global über Atomics geführt (`StagedStatsChange`), nicht über `allowed`.

### 3.3 Lesepfad

`search_bm25_at(seq)` maskiert Postings über `storage.get_at_seq(tbs:…)` je Kandidat, also mit LSM-Zugriffen je Anfrage. `MemoryTextIndex::search(tokens, &BM25, limit)` arbeitet ohne Scope. Keine Schnittstelle nimmt `allowed` entgegen (Engine-Befund G-3).

### 3.4 Engine-Nutzung

Die Engine nutzt `InvertedIndex`, `TextErasure`, `TextErasureConfig`, `TextTxSource` und `Language`. Mit Engine-AP-3/AP-4 (Applier, Rückbau `transaction/`) entfallen alle bis auf `Language`.

### 3.5 Neue Befunde (zu bestätigen)

**TG-1 Eigentum des Textsegmentformats (blockierend für AP-T6).** `contextra-store/src/segments.rs` kodiert und dekodiert Textsegmente bereits selbst (`encode_text_segment_parts`, `DecodedTextSegment { doc_lengths: Vec<(ChunkSlot, u32)>, postings: Vec<(String, Vec<(ChunkSlot, u32)>)> }`), flach ohne Delta-Kodierung, ohne Blöcke, ohne Block-Max-Werte, ohne Feld-Dimension. `PLAN.md` sieht dagegen `segment.rs` mit eigenem Kodierer in `text` vor. Zwei Kodierer für dasselbe Format widersprechen `D-79` (eine Wahrheit). Vorschlag: `text` besitzt den logischen Inhalt und den Kodierer der Nutzlast (Ring 0, ohne I/O); der Store besitzt Rahmen (Magic, Version, CRC), Teildateien nach `max_rewrite_file_bytes`, `mmap` und Manifest-Referenz und ruft `contextra_text::segment::encode/decode`. Da der Store (Ring 1) `text` (Ring 0) nutzen darf, ist die Kante ring-konform. `FrozenCollectionView.text_postings` wird dann durch einen undurchsichtigen `TextFreeze`-Wert ersetzt oder um Feld-Termfrequenzen erweitert. Formatänderung erhöht `store_format` (`D-111`); bis 1.0 ohne Migration (`D-92`).

**TG-2 `roaring` fehlt.** `PLAN.md` nennt `roaring` als Abhängigkeit, `Cargo.toml` enthält es nicht. Ohne `roaring` sind `D-100` und `D-133` (Signatur `&RoaringBitmap`) nicht umsetzbar.

**TG-3 Ring 0 ist asynchron.** 154 `.await`-/`async fn`-Stellen, Abhängigkeit `futures`, `InvertedIndex<S: StorageEngine>`, Default-Feature `types-compat` zieht `contextra-ports` mit asynchronen Traits. Das widerspricht `D-72` (synchrone Index-Traits) und R-5 (Ring 0 ohne `tokio`). Zielzustand: kein `async`, keine Kante zu `StorageEngine`.

**TG-4 Drei Identitäten.** `contract::DocKey(u128)`, `contextra_types::DocId` und `types::DocId as LocalDocId` stehen nebeneinander; der Zielschlüssel ist `ChunkSlot(u32)` je `(TenantId, CollectionId, GenerationId)`. `contract.rs` dupliziert zudem `Clock`/`Rng` aus `types`.

**TG-5 Analyzer ohne Version.** Index- und Anfragezeit müssen denselben Analyzer verwenden; eine Änderung an Normalisierung, Splitter oder Stoppwörtern macht bestehende Postings stillschweigend falsch. Vorschlag: `ANALYZER_VERSION: u16` im Segmentkopf und im Collection-Katalog; Abweichung beim Öffnen ergibt `UnsupportedStoreVersion` (bis 1.0, `D-92`).

**TG-6 Kennungs-Doppel-Emission fehlt.** Keine Regel für `§ 4 Abs. 2`, IBAN, Aktenzeichen im Analyzer (PLAN Schritt 4 rot bestätigt).

## 4. Zielarchitektur

```
contextra-text/src/
  lib.rs           Re-Exports, ≤ 80 pub fn, #![forbid(unsafe_code)]
  analyzer/        Analyzer (deterministisch, versioniert)
    normalize.rs   NFC, Kleinschreibung, Umlaut-/ß-Regeln
    split.rs       Komposita je Teilkomponente (Trie, Fachvokabular)
    ident.rs       Kennungen: §-Verweise, IBAN, Aktenzeichen (Doppel-Emission)
    stop.rs        Stoppwörter
  model.rs         FieldId {Body, Heading}, TermFreqs, AnalyzedChunk
  tail.rs          TextTail: append-only Postings je Term, Längen je Slot
  segment/         Nutzlast-Kodierer v1 (Lexikon, Blöcke, Block-Max, Roaring je Term)
    encode.rs, decode.rs, reader.rs (über &[u8], zero-copy)
  stats.rs         ScopeStats::compute + StatsCache (SIEVE, Byte-Budget)
  score.rs         BM25F, Parameter (k1, b, Feldgewichte)
  search.rs        SearchRequest → Top-k, WAND/Block-Max über Segmente ∪ Tail
  merge.rs         Segment-Merge, Neuschreiben ohne Slots (G3), Umnummerierung (compact)
  error.rs         TextError → ContextraError-Klassen
```

Entfallen: `inverted/`, `wand.rs` (LSM-Variante), `posting_list.rs` (`ResidentPostingIndex`), `erasure.rs`, `stream.rs`, `memory_index.rs`, `contract.rs`, `traits.rs` (alte `Index`/`Maintain`), Features `types-compat`, `docid-128`, `inspect`, `bm25f` (wird Standard). Abhängigkeiten Ziel: `contextra-types`, `roaring`, `unicode-segmentation`, `unicode-normalization` falls nötig, `blake3`, `thiserror`; entfallen: `bincode`, `serde` (im Kern), `futures`, `contextra-ports`, `itoa`. `regex` nur, wenn `ident.rs` es braucht; bevorzugt ein handgeschriebener Scanner (deterministisch, ohne Backtracking-Risiko).

## 5. Verträge und Kerntypen

### 5.1 Analyzer

```rust
pub const ANALYZER_VERSION: u16 = 1;
pub struct Analyzer { /* unveränderlich nach Bau, Send + Sync */ }
impl Analyzer {
    pub fn german(vocab: DomainVocabulary) -> Self;
    pub fn analyze_chunk(&self, body: &str, heading_path: &[&str], out: &mut AnalyzedChunk);
    pub fn analyze_query(&self, q: &str, out: &mut Vec<QueryTerm>);
}
pub struct AnalyzedChunk { pub terms: Vec<(TermId, FieldTf)>, pub len_body: u32, pub len_heading: u32 }
```

Regeln: deterministisch über Plattformen (keine `HashMap`-Iteration, R-3); gleiche Eingabe ⇒ byte-gleiche Ausgabe; Speicher über wiederverwendbare Puffer (`out`) begrenzt; Eingabe über `MAX_TEXT_BYTES` ergibt `InvalidInput` vor jeder Arbeit. Komposita: Original plus jede Teilkomponente (Index), Anfrage gleichermaßen. Kennungen: kanonische Form plus Teilformen (z. B. `§4abs2`, `§4`; IBAN ohne Leerzeichen und in Viererblöcken; Aktenzeichen normalisiert). Der Analyzer ist die einzige Tokenisierung im Workspace; Engine und Ingest rufen nur ihn.

### 5.2 Tail (RAM, Single Writer)

```rust
pub struct TextTail { /* je Collection-Generation */ }
impl TextTail {
    pub fn append(&self, slot: ChunkSlot, chunk: &AnalyzedChunk) -> Result<(), TextError>; // nur Applier
    pub fn freeze(&self, upto: ChunkSlot) -> TextFreeze;
}
```

Die zentrale Eigenschaft: Slots werden vom Store-Aktor dicht und streng monoton in WAL-Reihenfolge vergeben (SPEC §6.9). Postings je Term sind deshalb **append-only und automatisch sortiert**; ein Dokument schreibt `O(eigene Terme)` und nie eine bestehende Liste neu. Das löst `AU-F01`, `N-02` und `PA-36` strukturell. Ersetzen und Löschen ändern den Tail nicht: der alte Slot wird über `ret_seq` in der Sichtbarkeitstabelle unsichtbar (`N-03` entfällt, weil es keine transaktionalen Posting-Updates mehr gibt; `N-07` entfällt, weil es genau einen Schreiber gibt).

Aufbau: Lexikon `BTreeMap<Box<str>, TermId>` (unter Schreib-Lock nur bei neuem Term), je Term ein in Blöcken zu 128 Postings wachsender Vektor `(slot_delta, tf_body, tf_heading)`, ein `RoaringBitmap` der Slots (für `df` über `allowed`), Längenspalten `Vec<u32>` je Feld, indiziert über `slot − base`, sowie die Summen `Σ len` und `N` je Generation für den Schnellpfad (`D-100` Nr. 3). Leser sehen eventuell Postings von Slots, deren Commit noch nicht publiziert ist; das ist unschädlich, weil jede Suche nur Slots aus `allowed` bewertet und `allowed` die Sichtbarkeit unter `seq` enthält.

Grenze: Tail-Bytes zählen ins `BudgetLedger` der Engine (`D-55`); Überschreitung der Tail-Grenze löst Flush aus, darüber Backpressure.

### 5.3 Segment (unveränderlich)

Nutzlast v1, Little-Endian, Versionsbyte 1, `ANALYZER_VERSION` im Kopf (TG-5):

- Kopf: Version, Analyzer-Version, `base_slot`, `slot_count`, Termanzahl, Offsets der Abschnitte.
- Lexikon: sortierte Terme, Präfix-komprimiert in Blöcken zu 64 mit Sprungtabelle; Lookup per Binärsuche.
- Postings je Term: Blöcke zu 128, Slots delta-kodiert als Varint, `tf_body`, `tf_heading`; je Block `last_slot` und Block-Max (größter Feld-gewichteter `tf` und kleinste Länge im Block) für Block-Max-WAND.
- Roaring je Term ab `df ≥ 4 096` (portables Roaring-Format); darunter wird `df ∩ allowed` durch Iteration bestimmt.
- Längen: zwei `u32`-Spalten je Slot (Body, Heading).

Der Leser arbeitet zero-copy über `&[u8]` (vom Store `mmap`t), prüft Grenzen bei jedem Zugriff ohne `indexing_slicing` und liefert bei Defekt `Integrity` (fail-stop, SPEC §6.9 „nie stilles Auslassen“). Prüfsumme und Teildateien liegen beim Store (TG-1).

### 5.4 Statistik über `allowed`

```rust
pub struct ScopeStats { pub n: u64, pub sum_len_body: u64, pub sum_len_heading: u64 }
impl ScopeStats {
    pub fn compute(view: &TextView, allowed: &RoaringBitmap) -> Self;       // O(|allowed|)
    pub fn df(view: &TextView, term: TermRef, allowed: &RoaringBitmap) -> u64;
}
pub struct StatsCache { /* SIEVE, Byte-Budget */ }
```

`N = |allowed|`; `avgdl` je Feld über `allowed`; `df(t) = |postings(t) ∩ allowed|` als Roaring-Schnittmengen-Kardinalität (`intersection_len`), ohne Materialisierung. Schnellpfad: Ist `allowed` gleich allen sichtbaren Slots (die Engine setzt dafür ein Flag im Aufruf), werden die vom Tail und den Segmenten geführten Summen genutzt. Sonst `StatsCache` mit dem Schlüssel `(Label-Hash, exclude_tainted, GenerationId, visible_seq)`, den die Engine bildet; der Cache speichert nur `n` und Summen, `df` wird je Anfrageterm gerechnet. Folge: Scores hängen nicht von gesperrten, gelöschten, ersetzten oder retirten Chunks ab (I-TXT-1).

### 5.5 Suche

```rust
pub struct SearchRequest<'a> {
    pub terms: &'a [QueryTerm],
    pub k: usize,
    pub allowed: &'a RoaringBitmap,
    pub all_visible: bool,          // Schnellpfad Statistik
    pub params: &'a Bm25fParams,    // k1 = 1,5, b = 0,75, w_heading = 2,0 (Ziele, E-T1)
}
pub fn search(view: &TextView, req: &SearchRequest, scratch: &mut SearchScratch) -> Vec<(ChunkSlot, f32)>;
```

`TextView` ist die unveränderliche Sicht einer Generation: `Arc`-Liste der Segmente plus Tail-Handle. Algorithmus: Statistik nach §5.4, idf je Term, dann Block-Max-WAND über die vereinigten Cursor (Segmente ∪ Tail); jeder Kandidat wird zuerst gegen `allowed` geprüft (`contains`, O(1)), erst dann bewertet. Ist `|allowed|` klein (Schwelle Ziel 4 096), wird stattdessen exakt über `allowed` iteriert. Ergebnis absteigend nach Score, Gleichstand nach `slot` aufsteigend (deterministisch, I-TXT-4). Keine LSM-Zugriffe, keine Allokation pro Posting; `SearchScratch` ist threadlokal wiederverwendbar. Kandidatenpool setzt die Engine (`max(4·k, 50)`).

### 5.6 Wartung

`merge(segments) -> SegmentBytes` vereinigt Segmente einer Generation im Hintergrund. `rewrite_without(segment, slots: &RoaringBitmap)` erzeugt eine Fassung ohne G1-gesperrte oder retirte Slots (Löschkette G3, `D-99`), in Teilen ≤ `max_rewrite_file_bytes`. `renumber(segment, old_to_new: &[u32])` erzeugt das Segment der Generation `g + 1` bei `compact()` (`D-86`). Alle drei sind reine Funktionen über Bytes; Dateien schreibt der Store.

## 6. Invarianten

- **I-TXT-1** Scores und Rangfolge hängen nicht von Slots außerhalb `allowed` ab (bitgleich, Property-Test `D-100`).
- **I-TXT-2** Geschriebene Bytes je Dokument sind unabhängig von der Indexgröße (1k/2k/4k/8k, ± 10 %, `PA-36`).
- **I-TXT-3** Analyzer deterministisch; ≥ 500 Komposita-Golden-Fälle.
- **I-TXT-4** Gleiche Anfrage, gleiche Sicht, gleiches `allowed` ⇒ gleiche Liste inklusive Reihenfolge bei Gleichstand.
- **I-TXT-5** WAND liefert dieselben Top-k wie die erschöpfende Bewertung (Differenzialtest).
- **I-TXT-6** Treffer ⊆ `allowed`.
- **I-TXT-7** Segment-Dekoder ist total: jede Eingabe ergibt Wert oder `Integrity`, nie Panic (Fuzz).
- **I-TXT-8** Merge, Neuschreiben und Umnummerieren erhalten die Suchergebnisse über die verbleibenden Slots (Äquivalenztest gegen den Tail).

## 7. Nebenläufigkeit

Ein Schreiber: der Applier-Task des Stores ruft über die Engine `TextTail::append` auf (SPEC §6.9 Schritt 3), synchron, ohne I/O. Viele Leser: `search` nimmt `&TextView` und `&self`. Der Tail nutzt `parking_lot::RwLock` mit kurzer Lesedauer (Cursor kopieren die bis dahin sichtbare Blockanzahl), keine Sperre über eine Bewertungsschleife hinweg und nie über `.await` (es gibt keins). Neue Segmente werden per Austausch einer `Arc<TextView>` veröffentlicht; laufende Anfragen behalten ihre Sicht bis zum Drop. Loom-Modell **L-TXT-1**: gleichzeitiges `append` und Cursor-Aufbau liefern nie einen halb geschriebenen Block. Kein `unsafe`.

## 8. Fehlerbild

| Fall | Verhalten |
| --- | --- |
| Text zu groß, Termzahl > `u32` | `InvalidInput` vor jeder Mutation |
| Segment defekt | `Integrity`, fail-stop; Store entscheidet über Quarantäne |
| Analyzer-Version weicht ab | `UnsupportedStoreVersion { found }` |
| Tail-Grenze erreicht | Engine löst Flush aus, darüber `Overloaded` |
| Leere Anfrage nach Analyse | leeres Ergebnis, kein Fehler |

## 9. Arbeitspakete

Jedes AP ist ein PR (S ≤ 200, M ≤ 600, L ≤ 1 500 geänderte Zeilen). Test zuerst, rot aus dem genannten Grund (R-12). In Klammern der Bezug zu `PLAN.md`-Schritten und SPEC-WP.

### AP-T0 Vorbereitung (S)

`roaring` aufnehmen (TG-2); Rot-Tests anlegen: `scores_independent_of_hidden_docs`, `bytes_per_doc_constant_1k_to_8k`, `heading_match_ranks_higher`, `wand_equals_exhaustive`; Register-Einträge für TG-1 und TG-5 beantragen. Fertig: Tests rot aus dem richtigen Grund.

### AP-T1 Analyzer konsolidieren und versionieren (M, Schritt 4, `F3.5`)

`analyzer/` aus `tokenizer.rs`, `morphology/`, `domain/` zusammenführen; `ANALYZER_VERSION`; Kennungs-Doppel-Emission (TG-6). Test zuerst: Golden `§ 4 Abs. 2`, IBAN, Aktenzeichen (rot), Komposita-Golden ≥ 500, Determinismus über zwei Läufe. Fertig: grün; Bench Analyzer kurz DE gemessen (Ziel ≤ 2,5 µs, HEAD 3,68 µs).

### AP-T2 Slot-Modell und `TextTail` (L, Schritt 2, `F3.5`)

`model.rs`, `tail.rs` nach §5.2, Identität ausschließlich `ChunkSlot` (TG-4). Test zuerst: `bytes_per_doc_constant_1k_to_8k` (rot über den Altpfad), Property-Test „Tail-Suche = Referenzmodell“, Loom L-TXT-1. Fertig: Skalierungsgate grün, `AU-F01`, `N-02`, `N-07` am neuen Pfad geschlossen (Altpfad bleibt bis AP-T9 unberührt, keine neuen Nutzer, Brückenregel analog `D-118`).

### AP-T3 `ScopeStats` und `StatsCache` (M, Schritt 1, `F2.4`)

§5.4 umsetzen. Test zuerst: `scores_independent_of_hidden_docs` (zwei Korpora, die sich nur in für P unzugänglichen Dokumenten unterscheiden, rot bei globaler Statistik), Schnellpfad-Gleichheit (`all_visible` ⇔ explizites `allowed`). Fertig: Property-Test grün; Rot-Probe mit globaler Statistik im PR.

### AP-T4 BM25F als Standard (M, Schritt 3, `F3.5`)

Feld `heading_path` mit Gewicht 2,0 (Ziel); Feature `bm25f` auflösen. Test zuerst: `heading_match_ranks_higher` ohne Feature (rot). Fertig: grün, Feature entfernt.

### AP-T5 Suche über `TextView` (M, neu)

`search.rs` nach §5.5 über Tail (Segmente folgen in AP-T7). Test zuerst: `wand_equals_exhaustive` (Differenzial, Proptest), `hits_subset_of_allowed`, Gleichstand-Determinismus. Fertig: grün; damit ist die Schnittstelle für Engine-AP-5/AP-7 (Befund G-3) verfügbar.

### AP-T6 Segmentformat v1 und Kodierer (M, Schritt 5, `F1.5`/`V4`)

Nach Entscheidung TG-1: `segment/encode.rs`, `decode.rs`; Store ruft den Kodierer, eigener Store-Kodierer entfällt (Gegenstück `store`). `bincode` aus `posting_list.rs`, `erasure.rs`, `inverted/` entfernen bzw. mit AP-T9 löschen. Test zuerst: Roundtrip-Proptest, Fuzz-Target `fuzz_segment_decode` (rot: fehlt), Format-Golden-Fixture. Fertig: `cargo tree -p contextra-text` ohne `bincode`; `store_format`-Erhöhung im Register vermerkt.

### AP-T7 Segment-Leser und Freeze (M, `V4`)

`segment/reader.rs` zero-copy, `TextTail::freeze`, `TextView` = Segmente ∪ Tail. Test zuerst: `search_equal_before_and_after_flush` (rot), Neustart-Äquivalenz T-13 über den Store-Pfad. Fertig: grün, 0 LSM-Zugriffe je Anfrage.

### AP-T8 Merge, Neuschreiben, Umnummerieren (M, `V4`/`F1.2`)

§5.6. Test zuerst: I-TXT-8-Äquivalenz, `rewrite_without_removes_all_bytes_of_slot` (Scanner-Gegenprobe für `D-102`: Termbytes und Slot nicht mehr auffindbar). Fertig: grün; Teildateigrenze eingehalten.

### AP-T9 Rückbau Altpfad (L, Rückbau ≈ 70 %)

Nach Engine-AP-4: `inverted/`, `wand.rs` (LSM), `posting_list.rs`-Resident-Index, `erasure.rs`, `stream.rs`, `memory_index.rs`, `contract.rs`, Features `types-compat`, `docid-128`, `inspect`; Abhängigkeiten `futures`, `contextra-ports`, `serde`, `itoa`; zugehörige Tests (`tombstone_*`, `docid_128_*`, `text_erasure_conformance`, `snapshot_*` über LSM). Test zuerst: `tests/arch` „Ring 0 ohne async und ohne `StorageEngine`“ (rot, TG-3) und Zähltest `pub fn ≤ 80` (rot: 111). Fertig: beide grün.

### AP-T10 Leistung (S, `F3.5`)

Analyzer-Bench ≤ 2,5 µs (Puffer-Wiederverwendung, kein `String` je Token), Text-Query 100k Chunks mit 1/8/32 Labels im Hybrid-Gate (`D-44`). Test zuerst: Bench-Schwelle meldet FAIL (rot). Fertig: Messwerte auf R1 im Register.

### AP-T11 Experiment `E-T1` (S, Schritt 6, `F3.5`)

Raster `k1 ∈ {0,9; 1,2; 1,5}`, `b ∈ {0,4; 0,75}`, Gewicht `heading_path` über `contextra-bench`. Test zuerst: `INVALID` ohne Goldset (rot). Fertig: Werte im Register nach `D-121`; Default-Wechsel nur bei Nachweis.

### Reihenfolge

AP-T0 → AP-T1 → AP-T2 → AP-T3 → AP-T5 ist der Pfad, den die Engine für `QueryScope` (Engine-AP-5/AP-7) braucht; AP-T4 parallel. AP-T6 → AP-T7 → AP-T8 gehören zu `V4` und warten auf die Entscheidung TG-1. AP-T9 folgt auf Engine-AP-4. AP-T10 und AP-T11 nach AP-T7.

## 10. Gates

| Gate | Schwelle | AP |
| --- | --- | --- |
| Bytes je Dokument 1k/2k/4k/8k | konstant ± 10 % | AP-T2 |
| Scores unabhängig von unzugänglichen Dokumenten | bitgleich | AP-T3 |
| WAND = erschöpfend | identische Top-k | AP-T5 |
| Analyzer kurz DE (R1) | ≤ 2,5 µs | AP-T1, AP-T10 |
| Komposita-Golden | ≥ 500 Fälle | AP-T1 |
| LSM-Zugriffe je Anfrage | 0 | AP-T7 |
| `pub fn` | ≤ 80 | AP-T9 |
| `bincode`, `futures`, `async` in `text` | 0 | AP-T6, AP-T9 |
| Fuzz Segment-Dekoder | baut und läuft in CI | AP-T6 |

Alle Laufzeitwerte sind Ziele mit Messgate (SPEC §10.6); jedes neue Gate bekommt eine Rot-Probe im PR.

## 11. Risiken

| Risiko | Wirkung | Gegenmaßnahme |
| --- | --- | --- |
| TG-1 nicht entschieden | doppelter Kodierer, Formatdrift | Entscheidung vor AP-T6; bis dahin bleibt der Store-Kodierer, `text` liefert nur Tail und Suche |
| \`O( | allowed | )`für`Σ len\` bei großen Mengen |
| Tail wächst ohne Flush | RAM, Lesezeit | Tail-Grenze in Bytes, Backpressure (`D-55`) |
| Analyzer-Änderung nach Pilot | Index falsch | `ANALYZER_VERSION`, Neueinlesen (`D-92`) |
| Block-Max mit zwei Feldern ungenau | WAND überspringt zu wenig | obere Schranke konservativ; Differenzialtest |

## 12. Definition of Done je AP

Roter Test belegt und im PR-Bericht verlinkt; grün auf drei OS; Clippy `-F`-Gate ohne Ausnahmen (R-1); keine neuen `pub fn` ohne Eintrag in der Crate-Doku; `PLAN.md` §3 (Statusmarker `D-107`) und §15 aktualisiert; Befunde `AU-F01`, `N-02`, `N-03`, `N-07`, `W-53` in `docs/fehlerinventar.md` mit Commit geschlossen; Gegenstücke in `contextra-store`, `contextra-engine` und `contextra-bench` (`PLAN.md` §14) referenziert.
