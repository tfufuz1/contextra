<!-- PLAN.md, Rang 4 nach docs/SPEC.md §2 (D-106). Normtext steht in der SPEC; diese Datei beschreibt nur die Umsetzung. -->
# PLAN `contextra-text`

## 1. Kopf

| Feld | Wert |
| --- | --- |
| Crate | `contextra-text` (`crates/contextra-text`) |
| Ring/Klasse | 0 / A |
| Disposition | umbauen (`D-133`) |
| Stand | 08.12.2026, `HEAD ec076072c` |
| Reifegrad | BM25/WAND funktionsfähig; Schreibpfad quadratisch |
| Entscheidungen | D-133, D-100, D-69, R-02 |
| Befunde | `AU-F01` (P0), `PA-36`, `W-53`, `N-02`, `N-03`, `N-07` |
| SPEC | §3.1, §8.4, §8.5 |

## 2. Zweck und Abgrenzung

Volltext: deutscher Analyzer (Normalisierung, Komposita, Kennungen), BM25 mit WAND, Feld `heading_path` (BM25F), Statistik über die erlaubte Menge.

**Nicht Aufgabe dieses Crates:**

- Zugriffsentscheidung (bekommt `allowed` von der Engine)
- Persistenz im LSM über `pl:`/`plb:`-Schlüssel (entfällt mit `V4`)

## 3. Ist-Stand

Zählung am HEAD (`rg --files -t rust`, `wc -l`, `rg -c 'pub fn'`): **62** Rust-Dateien, **18876** Zeilen gesamt, davon **9964** unter `src/`, **111** `pub fn`. 32 Testdateien, 1 Bench, Fuzz vorhanden.

**Module:** Analyzer, `inverted/` (`index_struct.rs`), `posting_list.rs`, `wand.rs` (`plb:` Zeile 326–332), `erasure.rs` (`plb:` Zeile 301)

**Fähigkeiten** (Statusmarker nach `D-107`: E entschieden · C im Code · T durch Test · M durch Messung):

| Fähigkeit | E | C | T | M | Fundstelle / Anmerkung |
| --- | --- | --- | --- | --- | --- |
| BM25/WAND | ✔ | ✔ | ✔ | ◐ | Analyzer kurz DE 3,68 µs |
| Statistik über `allowed` | ✔ | ✗ | ✗ | – | `D-100` trug fälschlich „✔ Code“ (`W-47`) |
| `heading_path` als Feld | ✔ | ◐ | ✗ | – | Feature `bm25f` |
| linearer Schreibpfad | ✔ | ✗ | ✗ | ✗ | `AU-F01`: `plb:`-Rewrite quadratisch (`wand.rs:326`) |
| ohne `bincode` | ✔ | ✗ | ✗ | – | `posting_list.rs`, `erasure.rs`, `inverted/index_struct.rs` |

**Bekannte Defekte und Abweichungen:**

- `N-02` `O(df)`-Rewrite je Dokument über `plb:` (`AU-F01`).
- `N-03` Sichtbarkeitsleck über Transaktionen bei Posting-Updates.
- `N-07` verlorene Aktualisierung bei parallelem Schreiben derselben Posting-Liste.

## 4. Abhängigkeiten

| Richtung | Am HEAD | Ziel | Grund |
| --- | --- | --- | --- |
| intern | `ports`, `types` (opt.) | `ports`, `types` | – |
| Nutzer | `engine`, `bench` | unverändert | – |

**Externe Abhängigkeiten:** `roaring`, `unicode-segmentation`; `bincode` entfällt.

## 5. Zielarchitektur

```
contextra-text/src/
  analyzer/      Normalisierung, Komposita (je Teilkomponente), Kennungs-Doppel-Emission (§, IBAN, Aktenzeichen)
  segment.rs     unveränderliche Segmente: Lexikon, delta-kodierte Slots, TF, Längen; Kodierer mit Versionsbyte
  tail.rs        RAM-Tail mit Delta-Postings; Flush schreibt Segment (V4)
  stats.rs       ScopeStats::compute(postings, allowed: &RoaringBitmap) -> (n, df, avgdl)
  wand.rs        WAND über Segmente + Tail
```
Kein LSM-Zugriff je Anfrage. Nebenläufigkeit: Lesen `&self`, Schreiben nur im Applier-Thread.

## 6. Datenformate und Persistenz

Textsegmente unter `store_format` 6 mit eigenem Little-Endian-Kodierer (Versionsbyte 1). Bis 1.0 ohne Migration (`D-92`). Die Schlüssel `pl:`, `plb:`, `dl:`, `fw:`, `tbs:` entfallen mit `V4` (SPEC §8.4).

## 7. Fehlerverhalten

| Fall | Verhalten | Beleg (Test) |
| --- | --- | --- |
| EIO/ENOSPC beim Segment-Schreiben | an den Flush; `ReadOnlyDegraded` (R-10) | Crash-Matrix `store` |
| Kodierfehler beim Lesen | `Integrity`-Klasse, fail-stop | Fuzz |
| Abbruch, Poison | kein `async`, `parking_lot` | – |

## 8. Invarianten und Garantiegrenzen

1. **I-TXT-1** Scores hängen nicht von Dokumenten außerhalb `allowed` ab (Property-Test `D-100`).
2. **I-TXT-2** Geschriebene Bytes je Dokument sind unabhängig von der Indexgröße (`PA-36`).
3. **I-TXT-3** Analyzer ist deterministisch (Golden-Tests, ≥ 500 Komposita).

**Garantiegrenze:** Antwortzeit hängt von der Größe der zugänglichen Menge ab (SPEC §8.5).

## 9. Öffentliche API

`TextIndex`, `Analyzer`, `ScopeStats`, `SearchRequest { query, k, allowed }`. Ziel ≤ 80 `pub fn`. Features: nur `std`; `bm25f` wird Standard, `docid-128`, `types-compat`, `inspect` entfallen.

## 10. Umsetzungsschritte

Ein Schritt = ein PR. Der Test des Schritts wird zuerst geschrieben und ist rot aus dem genannten Grund; danach die einfachste korrekte Umsetzung. Größe: S ≤ 200, M ≤ 600, L ≤ 1 500 geänderte Zeilen. „Rückbau“ = Anteil gelöschter Zeilen.

| Nr. | WP | Schritt | Test zuerst (rot, weil …) | Fertig, wenn | Größe | Rückbau |
| --- | --- | --- | --- | --- | --- | --- |
| 1 | `F2.4` | `ScopeStats` über `allowed` | `scores_independent_of_hidden_docs` (rot: globale Statistik) | Property-Test grün | M | 0 % |
| 2 | `F3.5` | Delta-Postings statt `plb:`-Rewrite (`N-02`, `AU-F01`) | `bytes_per_doc_constant_1k_to_8k` (rot: wächst linear je Dokument) | konstant ± 10 % | L | 30 % |
| 3 | `F3.5` | `heading_path` als Feld, Gewicht 2,0 (Ziel); Feature `bm25f` auflösen | `heading_match_ranks_higher` (rot ohne Feature) | grün ohne Feature | M | 10 % |
| 4 | `F3.5` | Kennungs-Doppel-Emission im Analyzer | Golden `§ 4 Abs. 2`, IBAN, Aktenzeichen (rot) | grün | S | 0 % |
| 5 | `F1.5` | `bincode` durch eigenen Kodierer ersetzen | Roundtrip + Fuzz auf neuem Kodierer (rot: fehlt) | `cargo tree` ohne `bincode` | M | 20 % |
| 6 | `F3.5` | Experiment `E-T1` (`k1`, `b`, Feldgewicht) | Bench meldet `INVALID` ohne Goldset (rot) | Werte im Register | S | 0 % |

## 11. Teststrategie

- Golden-Tests Analyzer.
- Property-Tests Statistik.
- Skalierungstest geschriebene Bytes (`PA-36`).
- Fuzz auf Segment-Dekoder.

## 12. Gates und Messungen

| Gate | Befehl / Messung | Schwelle | Status |
| --- | --- | --- | --- |
| Analyzer kurz DE | Bench R1 | ≤ 2,5 µs | 3,68 µs |
| Bytes je Dokument | Skalierungstest | konstant | rot (`AU-F01`) |
| `D-44` mit 1/8/32 Labels | Bench | Hybrid-Gate | ungemessen |

## 13. Risiken und Rückfall

| Risiko | Wirkung | Rückfall |
| --- | --- | --- |
| Delta-Postings vergrößern Leselatenz vor dem Flush | p99 steigt | Tail-Grenze in Bytes; Flush auslösen |

## 14. Offene Abhängigkeiten zu anderen Crates

| Partner | Abhängigkeit | Gegenstück |
| --- | --- | --- |
| `contextra-engine` | `ScopeStats` über `allowed` (text Schritt 1) | `crates/contextra-engine/PLAN.md` §14 |
| `contextra-bench` | Experiment `E-T1` | `benchmarks/contextra-bench/PLAN.md` §14 |

## 15. Änderungsprotokoll

| Datum | HEAD | Änderung | Entscheidung |
| --- | --- | --- | --- |
| 08.12.2026 | `ec076072c` | Erstfassung Rev. 13 | D-133 |
