<!-- PLAN.md, Rang 4 nach docs/SPEC.md §2 (D-106). Normtext steht in der SPEC; diese Datei beschreibt nur die Umsetzung. -->
# PLAN `contextra-text`

## 1. Kopf

| Feld | Wert |
| --- | --- |
| Crate | `contextra-text` (`crates/contextra-text`) |
| Ring/Klasse | 0 / A |
| Disposition | umbauen |
| Stand | 11.12.2026, `HEAD fefea00` (ersetzt die AP-T-Fassung) |
| Messbasis | `cargo test -p contextra-text --locked`: 230 bestanden, 0 rot (Rust **1.97.0**; 1.89.0 nicht ladbar). Fuzz, Bench, clippy nicht ausgeführt |
| Entscheidungen | D-72, D-79, D-92, D-100, D-111, D-133 |
| Befunde | TG-1…TG-8; Wurzel `RP-1`, `RP-6b`, `RP-9`, P7.6, P8.4 |
| SPEC | §3.1, §4 R-1, R-3, §6.9, §8 |

## 2. Zweck und Abgrenzung

Deutsche und englische Textanalyse und BM25/BM25F-Abruf als reine, synchrone Sicht über `ChunkSlot`s: Analyzer, RAM-Tail, Segmentsuche, Statistik über eine erlaubte Slot-Menge.

**Nicht Aufgabe:** Persistenz und Sichtbarkeit (`store`, `VisTable`), eigene Tombstones oder Versionen (I-7), Chunking (`ingest`), Fusion (`engine`).

## 3. Ist-Stand

9 964 Zeilen `src` (mit Inline-Tests), 111 `pub fn` (Ziel ≤ 80), 37 `async fn` außerhalb der Testmodule. Kern: `tokenizer.rs` (1 003), `wand.rs` (932), `inverted/index_struct.rs` (836), `erasure.rs` (723), `bm25.rs` (688), `posting_list.rs` (655), `memory_index.rs` (528).

**Wichtigster Befund: Das Crate hat im Produkt keinen Aufrufer.** `contextra_text` kommt außerhalb des Crates nur in drei nicht kompilierenden Engine-Tests vor. Die Engine sucht mit einem eigenen `tokenize_deterministic` (Trennen an Nicht-Alphanumerik, Kleinschreibung) und linearem BM25. Komposita-Zerlegung, Umlaut-Normalisierung, Stoppwörter und Fachvokabular **wirken heute auf keine Nutzeranfrage**.

| Fähigkeit | E | C | T | M |
| --- | --- | --- | --- | --- |
| Analyzer, Morphologie | ✔ | ✔ | ✔ | ✗ |
| Analyzer im Produktpfad | ✔ | ✗ | ✗ | – |
| BM25/BM25F, Block-Max-WAND | ✔ | ✔ | ✔ | ✗ |
| Suche mit `allowed` | ✔ | ✗ | ✗ | – |
| Synchron, ohne `StorageEngine` | ✔ | ✗ | – | – |
| Ohne eigene Tombstones | ✔ | ✗ (`tbs:`) | – | – |
| Analyzer-Version | ✗ | ✗ | – | – |

| ID | Befund |
| --- | --- |
| TG-1 | Textsegmente kodiert der Store (`encode_csg2_text`, `csg2.rs:555`): flache Postings ohne Delta-Kodierung, ohne Block-Max, ohne Felddimension. Ein zweiter Kodierer hier wäre eine zweite Wahrheit (`D-79`). |
| TG-2 | `roaring` fehlt als Abhängigkeit; ohne `&RoaringBitmap` kein `D-100`. |
| TG-3 | Ring 0 ist asynchron und hängt per Default-Feature `types-compat` an `ports::StorageEngine`; `inverted/` und `wand.rs` lesen und schreiben den LSM. |
| TG-4 | Schreibpfad schreibt je Term die ganze Posting-Liste (`plb:`) neu; Skalierungsproblem `AU-F01`, Nebenläufigkeitsbefunde `N-02`, `N-03`, `N-07` (aus der Vorfassung, hier nicht erneut reproduziert). |
| TG-5 | Mehrere Identitäten (`contract::DocKey(u128)`, `types::DocId`) und eigene Traits `Clock`/`Rng` in `contract.rs` neben `ports`. |
| TG-6 | Keine `ANALYZER_VERSION`: Eine Änderung am Splitter macht gespeicherte Terme still unauffindbar. |
| TG-7 | Keine Regel, Kennungen (`§ 4 Abs. 2`, IBAN, Aktenzeichen) zusätzlich ganz zu indexieren. |
| TG-8 | `bytes` und `tracing` sind laut Wurzel-Lint ungenutzt; `bincode` verstößt gegen R-7 (P7.6). |

## 4. Abhängigkeiten

| Richtung | Am HEAD | Ziel |
| --- | --- | --- |
| intern | `types`, `ports` (beide optional, Default an) | `types`, `ports` (nur synchroner Trait) |
| extern | `bytes`, `itoa`, `regex`, `unicode-segmentation`, `bincode`, `serde`, `thiserror`, `parking_lot`, `tracing`, `blake3`, `futures` | plus `roaring`; ohne `bytes`, `bincode`, `futures`, `tracing` |
| Features | `std`, `inspect`, `types-compat`, `bm25f`, `docid-128` | nur, was Code schaltet |

## 5. Zielarchitektur

```rust
pub const ANALYZER_VERSION: u16 = 1;
pub fn analyze(text: &str, cfg: &AnalyzerConfig, out: &mut Vec<Term>) -> Result<()>;

/// Ein Schreiber (Applier), viele Leser. Kein I/O, kein async.
pub struct TextTail { /* BTreeMap<Term, Vec<(ChunkSlot, u32)>>, Längen je Slot */ }
impl TextTail {
    pub fn insert(&mut self, slot: ChunkSlot, terms: &[Term]) -> Result<()>;
}
pub trait PostingSource { fn postings(&self, term: &Term) -> Option<PostingCursor<'_>>;
                          fn doc_len(&self, slot: ChunkSlot) -> Option<u32>; }
pub fn search(sources: &[&dyn PostingSource], q: &[Term], allowed: &RoaringBitmap,
              p: &Bm25Params, k: usize) -> Result<Vec<(ChunkSlot, f64)>>;
```

Statistik (`N`, `avgdl`, `df`) entsteht aus `allowed`. Ergebnisreihenfolge: Score absteigend, Slot aufsteigend. Der Anschluss läuft in zwei Stufen, damit der Nutzen früh ankommt: erst **nur der Analyzer** in der Engine (Schritt 3), später der Index (Schritte 4 bis 7).

## 6. Datenformate und Persistenz

Kein eigenes Plattenformat im Ziel; der Container ist `CSG2` im Store. Zwei offene Punkte, beide Formatänderungen mit Rückfrage:

1. **Analyzer-Version** im Collection-Katalog oder Segmentkopf. Sobald der Analyzer ins Produkt geht, ändern sich die gespeicherten Terme des Textsegments. Ohne Version ist alter Bestand nicht erkennbar. Abweichung ⇒ Neuaufbau aus den `ChunkRecord`s (der Text liegt vor; keine Migration nötig, `D-92`).
2. **Postings-Kodierung** (Delta, Block-Max) erst nach Messung; bis dahin das Store-Layout.

Die LSM-Schlüssel `dl:`, `fw:`, `tbs:`, `plb:` entfallen mit dem Altpfad ersatzlos.

## 7. Fehlerverhalten

| Fall | Soll |
| --- | --- |
| Text über `MAX_TEXT_BYTES` (10 MiB) oder zu viele Terme | `InvalidInput`/`CapacityExceeded`, kein Abschneiden |
| `k` | `≤ MAX_SEARCH_K` aus `types`; darüber Fehler (heute stilles `min`, `index_struct.rs:694`) |
| Beschädigtes Segment | Fehler des Store-Lesers, kein Auslassen |
| Splitter-Grenzen erreicht | ungeteiltes Wort indexieren, zählen |
| EIO, ENOSPC | entfällt im Ziel (kein I/O) |

## 8. Invarianten und Garantiegrenzen

1. **I-TXT-1** Index- und Anfragezeit nutzen denselben `analyze` mit gleicher Version.
2. **I-TXT-2** Zwei Korpora, die sich nur außerhalb von `allowed` unterscheiden, liefern bitgleiche Scores.
3. **I-TXT-3** Keine Tombstones, keine Sequenzen im Index (I-7).
4. **I-TXT-4** WAND liefert dasselbe wie der Voll-Scan.
5. **I-TXT-5** Kein `async`, kein I/O, kein `HashMap` in der Rangbildung.

Garantiegrenze: Relevanzqualität ist bis zur Eval (`P9`) unbelegt.

## 9. Öffentliche API

Ziel: `analyze`, `AnalyzerConfig`, `Term`, `ANALYZER_VERSION`, `TextTail`, `PostingSource`, `PostingCursor`, `search`, `Bm25Params`. Alles Übrige `pub(crate)`. Zielwert ≤ 80 `pub fn`.

## 10. Umsetzungsschritte

| Nr. | Wurzel | Schritt | Test zuerst | Fertig, wenn | Größe |
| --- | --- | --- | --- | --- | --- |
| 1 | RP-1 | `bytes`, `tracing` entfernen | Lint `unused_crate_dependencies` | grün | S |
| 2 | `F3.5` | `analyze` als einzige Funktion, `ANALYZER_VERSION`, Kennungs-Doppel-Emission (TG-6, TG-7) | Golden-Termliste für DE/EN/Kennungen; `§ 4 Abs. 2` bleibt auffindbar | Golden eingecheckt | M |
| 3 | P2.5 | **Anschluss Stufe 1:** Engine nutzt `analyze` statt `tokenize_deterministic` für Applier, Restore und Anfrage | `compound_query_finds_part` in der Engine (rot: kein Treffer) | Versionsregel aus §6 entschieden und umgesetzt; Insert-p99 vorher/nachher | M |
| 4 | P8.4 | `roaring`, `TextTail`, `search` über `allowed` | Differenzial gegen den linearen BM25 der Engine (gleiche Parameter) | identische Top-k | L |
| 5 | P8.4 | `PostingSource` für `CSG2`-Textsegmente | Restore ≡ Tail | grün | M |
| 6 | P8.1 | Synchroner Index-Trait aus `ports` | Arch-Test: kein `async` im Crate | grün | M |
| 7 | RP-9 | Altpfad löschen: `inverted/`, `wand.rs`-LSM-Anteil, `erasure.rs`, `Bm25Scorer`, `contract.rs`-Dubletten, `types-compat` | Grep-Gate `tbs:`/`plb:`/`StorageEngine` = 0 | Tombstone-Tests mit Nachweis gelöscht, nicht migriert (RP-6b) | L |
| 8 | P7.6 | `bincode`, `futures` entfernen | `cargo deny check` | grün | S |
| 9 | `F3.5` | WAND-Messung gegen Flat; behalten nur bei Gewinn | Bench | Messwert in `evidence/` | S |

Reihenfolge: 1, 2, 3 früh (Produktnutzen ohne Indexumbau); 4 → 5 → 6 → 7 → 8. Schritt 7 gibt den Store-Rückbau (`RP-9`) frei.

## 11. Teststrategie

Golden für den Analyzer; Property I-TXT-2 und I-TXT-4; Fuzz (vorhanden: zwei Tokenizer-Ziele); Differenzial Tail gegen Segment. Vor Schritt 7 wird jede der 32 Testdateien als „Verhalten bleibt“ oder „prüft entfernten Mechanismus“ eingeordnet.

## 12. Gates und Messungen

| Gate | Schwelle | Status |
| --- | --- | --- |
| Tests | grün | 230/230 |
| Analyzer im Produktpfad | Engine-Test grün | rot |
| `async fn` | 0 | 37 |
| `pub fn` | ≤ 80 | 111 |
| Skalierung 10k/100k Dokumente | linear, Ziel mit Messgate (`D-117`) | nicht gemessen |

## 13. Risiken und Rückfall

| Risiko | Wirkung | Rückfall |
| --- | --- | --- |
| Analyzer-Wechsel ändert Treffer | Regress in Eval | Version, Schalter je Collection, Eval-Vergleich |
| Splitter kostet Insert-Zeit | p99 | messen; Splitter-Limits |
| Löschen der Altpfad-Tests verliert Fälle | Lücke | Einordnung je Datei vor dem Löschen |

## 14. Offene Abhängigkeiten zu anderen Crates

| Partner | Abhängigkeit | Gegenstück |
| --- | --- | --- |
| `contextra-engine` | Schritte 3, 4 | `crates/contextra-engine/PLAN.md` §14 |
| `contextra-store` | Segmentlayout, Version (§6); RP-9 | `crates/contextra-store/PLAN.md` §14 |
| `contextra-ports` | synchroner `TextIndex` | `crates/contextra-ports/PLAN.md` §14 |
| `contextra-types` | `MAX_SEARCH_K` | `crates/contextra-types/PLAN.md` §14 |
| `contextra-testkit` | Attrappen erst nach Schritt 7 (`RP-6b`) | `crates/contextra-testkit/PLAN.md` §14 |

## 15. Änderungsprotokoll

- 2026-12-11: Neufassung in den 15 Pflichtabschnitten nach Wurzel-PLAN Rev. 2. Neuer Hauptbefund: kein Produktaufrufer, Analyzer wirkt nicht auf Suchanfragen. Anschluss in zwei Stufen (§10 Schritt 3, 4–7).
