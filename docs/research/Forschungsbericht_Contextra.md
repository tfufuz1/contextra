# Forschungsbericht: Contextra-Retrieval-Engine

**Stand:** 8. Dezember 2026
**Repository:** `github.com/tfufuz1/contextra`, HEAD `5bd83fabd`
**Grundlage:** Code-Abgleich im Repository, Auswertung der Dokumente in `docs/`, und Prüfung der arXiv-Quellen in dieser Sitzung

---

## 0. Status und Grenzen dieses Berichts

Die Aufgabe nennt 60 Fragen. Die Liste enthält tatsächlich **63 Einzelfragen** (A1–A7, B1–B8, C1–C4, D1–D7, E1–E8, F1–F3, G1–G5, H1–H8, I1–I5, J1–J3, K1–K5). Dazu kommen Q1–Q3. Alle 63 Fragen sind in Abschnitt 3 beantwortet oder als offen markiert.

Der Bericht ist **nicht vollständig recherchiert**. In dieser Sitzung habe ich rund 25 Websuchen und mehrere Code-Prüfungen ausgeführt.

- **19 Fragen** haben eine belegte Antwort mit Quellen: 7 eindeutig bestätigt, 7 teilweise bestätigt, 5 mit Änderungsempfehlung.
- **44 Fragen** sind offen. Ich habe sie nicht oder nicht ausreichend untersucht, und ich habe sie nicht aus dem Gedächtnis beantwortet. Für jede offene Frage gibt es in Abschnitt 5 eine Experimentbeschreibung.
- Die Vorgabe „mindestens drei Suchen je Frage plus Zitationsverfolgung“ ist für die 19 belegten Fragen nur teilweise erfüllt. Eine systematische Zitationsverfolgung über Semantic Scholar habe ich nicht durchgeführt. Ich habe nur Querverweise innerhalb der gefundenen Arbeiten genutzt.
- **Verifikationsregel:** Eine arXiv-ID gilt nur dann als verifiziert, wenn ich Abstract, Arbeitsseite oder Volltext in dieser Sitzung gesehen habe. Alles andere ist als „nicht verifiziert“ gekennzeichnet.

---

## 1. Befunde aus dem Repository

### 1.1 Ist-Stand gegen Spezifikation

Die Aufgabe beschreibt viele Verfahren als Ist-Stand. Das Glossar des Repositories (`GLOSSAR.md`) markiert mehrere davon als Soll oder nur teilweise umgesetzt. Die folgende Tabelle zeigt den Abgleich.

| Komponente | Status laut GLOSSAR.md | Befund im Code bzw. Konsequenz |
|---|---|---|
| Gewichtete RRF (1,0 / 0,65 / 0,35) | Ist | Bestätigt, `contextra-rank` |
| RRF mit k = 60 | Ist | Bestätigt, `rrf_fuse(..., 60)` |
| mRRF und Resonanz-Bonus | Ist, nur Standard bei besserer Auswertung | Der Gewinn ist nicht belegt (siehe A5) |
| Kandidatenpool max(4k, 50) | Formel laut Spezifikation | Die exakte Formel im Code nicht bestätigt |
| `fuse_weighted` | existiert nicht | Name stammt aus der Spezifikation |
| Gewichtskalibrierung (`contextra eval --calibrate`) | Soll | Gewichte sind fest gesetzt, Kalibrierung nicht lauffähig |
| MMR (λ = 0,7) im Kontext-Packer | Soll | Im Code nicht implementiert, nur in Spezifikation und Entscheidungsregister |
| Kontext-Packer `recall` | Teilweise | Teilweise vorhanden |
| TokenCounter / Token-Budget | Soll | „Port im Code noch nicht vorhanden“ |
| EdgesFirst (Lost in the Middle) | Soll | Nicht umgesetzt |
| Belegblock mit zufälliger Marke | Soll | Die aufgabenbeschreibende Angabe als Ist-Stand ist im Glossar widersprüchlich |
| QueryScope | Soll | Nicht umgesetzt |
| `flat_threshold` = 20.000 | Teilweise | Konstante im Code nicht gefunden, nur in der Spezifikation |
| ACORN, Tail, `covered` | Teilweise | Entsprechend C-Block |
| `as_of` (Stichtag) | Teilweise | Entsprechend G-Block |
| Taint-Markierung | Teilweise | Glossar: „Markierung, kein Schutzversprechen“ |
| Erase G3 (physische Bereinigung) | Teilweise | Entsprechend I-Block |
| BM25 k1 = 1,5, b = 0,75 | Konstanten im Code | Bestätigt, `contextra-text/src/bm25.rs` |
| SQ8 mit Perzentil-Clipping (0,5 % / 99,5 %) | Code | Bestätigt, `contextra-vector/src/quantize` |
| Graph hinter Feature `graph`, standardmäßig aus | Code und Glossar | Bestätigt |

**Konsequenz für die Recherche:** Die Fragen zu MMR (E4), Token-Budget (E-Block), Kalibrierung (A3) und Packing beschreiben im Wesentlichen Zielzustände. Die Antworten sind deshalb Designempfehlungen, keine Analyse eines laufenden Systems.

### 1.2 Messwerte und Messmethodik

- **Dokumentierte Messwerte:** 809 µs (gefilterte Suche, 1 % Selektivität), 9,4 µs (SST-Punktzugriff), 50,5 ms (`lsm_open_close`), 3,83× (`range_scan` gegen redb), 1,83× (`mixed_workload`) und 3,74 ms je 100 Inserts stehen in `docs/spec/05-betrieb-ci-plan.md` bzw. in den Forschungsdokumenten. Rohe Benchmark-Protokolle, aus denen diese Werte stammen, habe ich nicht gefunden.
- **Recall-Gates mit Zufallsdaten:** Der Recall@10 von 0,436 (nach 50 % Löschung, `partial_rebuild`) und 0,604 (geclustert, ef = 64) stammen laut Dokument aus Zufallsdaten. Das Recall-Gate misst also gegen Zufallsvektoren. Das ist methodisch problematisch und wird unter B3 und K3 aufgegriffen.
- **Nicht gefundene Messwerte:** Die Werte 0,0045 (LoCoMo) und 0,786 (LongMemEval_s) stehen nur in den Forschungsdokumenten, nicht in Messprotokollen.
- **Statistische Basis des RRF-Befunds:** Der Recall@1-Vergleich (81,2 % gegenüber 87,5 %) beruht auf 16 Anfragen. 81,2 % sind 13 von 16, 87,5 % sind 14 von 16. Die Differenz entspricht also **genau einer Anfrage**. Daraus ist keine Aussage über die Überlegenheit eines Verfahrens ableitbar.

### 1.3 Forschungsdokumente im Repository

Das Repository enthält unter `docs/research/` drei Literaturberichte. Sie sind eine nützliche Vorlage, aber keine geprüfte Quelle:

- Viele arXiv-IDs in diesen Dokumenten habe ich nicht verifiziert, darunter 2606.16341, 2410.14452, 2505.17152, 2505.16064, 2612.03064, 2602.11443, 2606.19898, 2511.18323 und 2407.15581.
- Die dort gesetzten Labels „bestätigt“ sind nicht durch meine Prüfung gedeckt.
- Die Angabe „+151 % Distanzberechnungen bei ACORN-1 auf SIFT1M“ konnte ich nicht bestätigen. Das ACORN-Paper nennt einen um 1,5- bis 5-fach niedrigeren QPS-Wert von ACORN-1 gegenüber ACORN-γ.

---

## 2. Executive Summary

### Antworten auf Q1–Q3

**Q1: Welche verworfenen Verfahren sollten zurückgeholt werden?**
Mit Einschränkungen zwei von den genannten, plus eine Empfehlung aus der Literatur:

- **Kalibrierung, aber nur in der einfachen Form.** Eine konvexe Kombination normalisierter Scores mit einem einzigen Gewicht ist durch Bruch et al. belegt. Sie übertrifft gewichtete RRF in-domain und out-of-domain und lässt sich mit wenigen Labels kalibrieren (2210.11934). Eine volle Grid-Search über mehrere Gewichte ist nicht belegt.
- **Löschreparatur aus der DiskANN-Familie.** Reines Tombstoning mit Partial-Rebuild ist in mehreren Arbeiten als unzureichend beschrieben. FreshDiskANN und IP-DiskANN zeigen Reparaturverfahren, die den Recall stabil halten (2105.09613, 2502.13826).
- **Graph-Retrieval nur bedingt.** Die Evidenz zeigt, dass GraphRAG Vanilla-RAG nicht durchgängig schlägt, sondern vom Fragetyp abhängt (2506.05690). Die Beibehaltung hinter dem +0,02-Gate ist deshalb sinnvoll, eine Rückkehr zum Standard nicht.

Nicht zurückzuholen sind nach aktueller Evidenz RaBitQ unterhalb von 10⁶ Vektoren (kein Nachweis eines Vorteils für dieses Budget) und SPLADE (nicht geprüft).

**Q2: Welche drei beibehaltenen Verfahren sind am schwächsten belegt?**

1. **Das Freigabe-Gate von +0,02 nDCG@10 auf zwei Goldsets.** Es gibt keine Power-Analyse. Das synthetische Goldset ist durch LLM-Judges und synthetische Queries verzerrt (K2). Das RRF-Beispiel mit 16 Anfragen beruht auf einer einzigen Anfrage Unterschied.
2. **Die 20.000-Schwelle für Flat-Scan gegenüber HNSW sowie die SQ8-Grenzen.** Die Konstante ist im Code nicht gefunden und nicht gemessen (B1).
3. **SIEVE als Block-Cache-Verdrängung.** Die Literatur ist widersprüchlich: NSDI 2024 belegt Vorteile gegenüber LRU, ein Kursprojekt zeigt Nachteile gegenüber FIFO bei Block-Cache-Workloads (H6). Im Repository steht SIEVE als „Ist“ ohne eigene Messung.

**Q3: Welches einzelne Verfahren bringt den größten erwarteten nDCG-Gewinn pro Aufwand?**
Die Umstellung von gewichteter RRF auf eine konvexe Kombination min-max-normalisierter Scores mit einem tunbaren Gewicht. Der Aufwand ist klein. Die Evidenz kommt von Bruch et al. (2210.11934). Einschränkung: Louis et al. zeigen für in-domain trainierte Systeme, dass Fusion ohne sorgfältig gewählte Gewichte die Leistung sogar senken kann (2409.01357). Der Gewinn muss deshalb am eigenen Goldset gemessen werden. Eine Zahl für Contextra ist nicht ableitbar.

### Top-10 der Änderungsempfehlungen (nach Gewinn/Aufwand)

| # | Änderung | Parameter bzw. Verfahren | Quelle | Aufwand |
|---|---|---|---|---|
| 1 | Gewichtete RRF durch konvexe Kombination ersetzen | min-max-normalisierte Scores, ein Gewicht α, auf Goldset tunen | 2210.11934 | S |
| 2 | Tombstone plus Partial-Rebuild durch Reparatur ersetzen | Reparatur der In-Nachbarn aus 2-Hop-Kandidaten mit Diversitäts-Pruning | 2105.09613, 2407.07871 | M |
| 3 | Rebuild-Schwelle nicht als Konstante 50 % setzen | Schwelle aus Messung ableiten; Literatur nennt für Soft-Deletion typische Rebuilds nach 10 bis 20 % | 2502.13826 | S |
| 4 | Globale Selektivitätsschwellen durch lokale Auswahl ersetzen | Heuristik pro Suchschritt anhand lokaler Selektivität | 2506.23397 | M |
| 5 | ACORN-1 bei niedriger Selektivität mit Fallback versehen | RACORN-1: Adaptive Search Fallback; ACORN-1 bricht unter etwa 1 % ein | 2607.00768, 2403.04871 | M |
| 6 | Brute-Force-Fallback bei sehr niedriger Selektivität messen | Pre-Filter-Scan kann bei geringster Selektivität schneller sein | 2607.00768 | S |
| 7 | Zufällige Delimiter durch Datamarking oder Encoding ergänzen | ASR laut Autoren: von über 50 % auf unter 2 % in der GPT-Familie | 2403.14720 | S |
| 8 | Semantisches Chunking durch Satz- und Strukturgrenzen ersetzen | Satz-Splitting schlägt Heuristiken; semantisches Chunking inkonsistent und teuer | 2410.13070, 2603.06976 | S |
| 9 | Recall-Gate auf reale Embeddings umstellen | Zufallsdaten unterschätzen oder überschätzen Schwierigkeit; Goldset-Bias prüfen | 2503.19092, 2506.10301 | S |
| 10 | Granularität für Gedächtnis-Evaluation explizit festlegen | Session für Retrieval-Recall, Runde für Nutzung laut LongMemEval-Abstract | 2410.10813, 2606.04194 | S |

---

## 3. Antworttabelle A1–K5

Legende: **bestätigt** (eindeutige Evidenz), **teilweise** (Evidenz mit klarer Einschränkung), **ändern** (Literatur spricht für eine Änderung), **offen** (in diesem Lauf nicht ausreichend untersucht). Übertragbarkeit bezieht sich auf 4-Kern-CPU und ≤ 10⁶ Chunks. Aufwand: S, M, L.

| Frage | Antwort | Kernevidenz | Quellen | Übertrag. | Aufwand |
|---|---|---|---|---|---|
| **A1** | bestätigt (n = 16 im Repo) | CC schlägt RRF in-domain und out-of-domain; RRF ist parameter-sensitiv; getunte RRF generalisiert schlecht. Bei In-Domain-Training kann Fusion ohne gute Gewichte schaden (französisches Recht, LLeQA). | 2210.11934, 2409.01357 | hoch | S |
| **A2** | offen | k-Sensitivität von RRF bestätigt. Optimales k für Pools 50–200 nicht gefunden. | 2210.11934 | mittel | S |
| **A3** | teilweise | CC mit einem Parameter ist mit wenigen Labels kalibrierbar. Grid-Search über drei Gewichte mit 16 Anfragen ist nicht belegt. | 2210.11934 | hoch | S |
| **A4** | offen | Nicht untersucht. | – | – | M |
| **A5** | offen | Nicht untersucht. Der Resonanz-Bonus im Repo ist ohne Beleg. | – | – | S |
| **A6** | offen | Gefundene Reranker-Studien ohne CPU-Latenz und ohne deutschen Benchmark. Ein 2026er Befund (englisch): Fine-Tuning brachte mehr als Reranking allein. | 2610.15837 (nur Hinweis) | – | M |
| **A7** | offen | Nicht untersucht. | – | – | L |
| **B1** | offen | Nicht untersucht. 20.000-Schwelle im Code nicht gefunden. | – | – | S (Messung) |
| **B2** | ändern | Reines Markieren senkt den Recall stark, Konsolidierung ist nötig. FreshDiskANN: 2-Hop-Reparatur mit Pruning liefert guten Recall, aber langsame Löschung. IP-DiskANN: In-Place-Löschung ohne Batch-Konsolidierung bei stabilem Recall (Autorenangabe). | 2105.09613, 2502.13826, 2607.17582, 2507.19802, 2512.18060, 2407.07871 | hoch | M |
| **B3** | offen | Methodischer Befund: Repo misst Recall-Gates mit Zufallsvektoren. LID- und Hubness-Literatur nicht gesucht. | – | hoch | S |
| **B4** | teilweise | RaBitQ: unverzerrter Schätzer mit Fehlerschranke (SIGMOD 2024). E-RaBitQ: B Bit je Dimension, Fehler etwa 2^(−B) (SIGMOD 2025). Quantisierung mit B ≥ 8 ist langsam. Recall-pro-Byte-Vergleich mit SQ8 bei ≤ 10⁶ nicht gemessen. | 2405.12497, 2409.09913, 2509.12086 | mittel | M |
| **B5** | offen | Nicht untersucht. | – | – | M |
| **B6** | offen | Nicht untersucht. LSM-VEC und SPFresh im Repo nicht verifiziert. | – | – | L |
| **B7** | offen | Nicht untersucht. | – | – | M |
| **B8** | ändern | 50-%-Schwelle nicht belegt. Literatur nennt für Soft-Deletion typisch Rebuilds nach 10 bis 20 % gelöschter Knoten (Einleitung). Eine geschlossene Kostenformel habe ich in keiner Arbeit gefunden. | 2502.13826 | hoch | S |
| **C1** | ändern | Globale statische σ-Schwellen sind nicht durch Literatur gedeckt. NaviX wählt pro Suchschritt lokal. RACORN: Pre-Filter kann bei niedrigster Selektivität schneller sein. | 2506.23397, 2607.00768 | hoch | M |
| **C2** | bestätigt | ACORN-1 erreicht unterhalb von etwa 1 % keinen Recall von 0,9 mehr, ohne Fallback. RACORN-1 erreicht ab 3 % einen Recall von 0,95. ACORN-1 liefert bis zu 5-fach niedrigeren QPS-Wert als ACORN-γ. | 2403.04871, 2607.00768 | hoch | M |
| **C3** | teilweise | Bei adverser Korrelation (α = −0,8, 1 %) erreicht RACORN-1 Recall 0,9 2,2- bis 10,5-fach früher als HNSW. NaviX adressiert Korrelation. Big-ANN-Filtered-Track nicht geprüft. | 2607.00768, 2506.23397 | mittel | M |
| **C4** | offen | Nicht untersucht. | – | – | M |
| **D1** | bestätigt (ältere Evidenz) | Decompounding, German TEL, Okapi-MAP (Titel): 0,1462 auf 0,2188 (+50 %). Bei Titel und Text: 0,1872 auf 0,2522 (+35 %). Braschler & Ripplinger (2004): sorgfältiges Decompounding verbessert Retrieval. Hollink et al. (zitiert): Verbesserung in Deutsch, Niederländisch, Finnisch, Schwedisch. Lernende Splitter existieren. Zusätzliches Ganzwort-Indexieren nicht untersucht. | cs/0302032, 2305.14214, Braschler & Ripplinger 2004 (kein arXiv), UNINE CLEF (Tab. 2, Jahr nicht verifiziert) | hoch | S |
| **D2** | offen | Nicht untersucht. | – | – | S |
| **D3** | offen | Repo nutzt Standardwerte (k1 = 1,5, b = 0,75). Begründung für 60–450-Wort-Chunks und das Feldgewicht 2,0 nicht gefunden. | – | – | S |
| **D4** | offen | Nicht untersucht. | – | – | L |
| **D5** | offen | Nicht untersucht. | – | – | M |
| **D6** | offen | Nicht untersucht. | – | – | S |
| **D7** | offen (Teilweise) | LLeQA als französischer Rechtsbenchmark (27.942 belgische Artikel). Deutsche Benchmarks (GermanQuAD, MTEB-DE, GerDaLIR) nicht geprüft. | 2409.01357 | – | S |
| **E1** | ändern | 36 Strategien getestet: strukturbewusste und adaptive schlagen feste Größen. Semantisches Chunking ist inkonsistent und teuer. Satz-Splitting schlägt Heuristiken (DLR 2025, kein arXiv). Optimale Wortzahl nicht belegt. | 2603.06976, 2410.13070 | hoch | S |
| **E2** | offen | Contextual Retrieval nicht untersucht (Anthropic-Veröffentlichung, kein arXiv). | – | – | M |
| **E3** | teilweise | Late Chunking funktioniert ohne Training bei Long-Context-Modellen mit Mean-Pooling. Deutsch und CPU-Kosten nicht gemessen. | 2409.04701 | mittel | M |
| **E4** | offen | MMR im Code nicht implementiert. Nicht untersucht. | – | – | S |
| **E5** | ändern | U-förmige Verzerrung bei 2023er-Modellen belegt. Spätere Arbeiten: Positionsverzerrung ist modellabhängig und inkonsistent. EdgesFirst ist nicht pauschal begründet. Modellspezifische Messung nötig. | 2307.03172, 2508.07479, 2410.14641, 2410.02694 | hoch | S |
| **E6** | offen | Nicht untersucht. | – | – | M |
| **E7** | offen | Nicht untersucht. | – | – | M |
| **E8** | offen | Nicht untersucht. | – | – | S |
| **F1** | bestätigt (bedingt) | GraphRAG schlägt Vanilla-RAG nicht durchgängig. Gewinn abhängig vom Fragetyp. RAG und GraphRAG sind komplementär. Graphkonstruktion erzeugt Rauschen. | 2506.05690, 2502.11371, 2510.10114 | hoch | – |
| **F2** | offen | LinearRAG beschreibt LLM-Relationsextraktion als instabil und teuer. LLM-freie Extraktion nicht gefunden. | 2510.10114 | mittel | M |
| **F3** | offen | Nicht untersucht. | – | – | S |
| **G1** | teilweise | Granularität als Erklärung plausibel. LongMemEval: Runde laut Abstract besser für Nutzung. Session laut Tabelle 9 besser für Retrieval-Recall (nur über Sekundärzitat). LoCoMo: Session-Gold. Repo-Zahlen nicht nachgeprüft. | 2410.10813, 2606.04194 | hoch | S |
| **G2** | offen | Nicht untersucht. | – | – | M |
| **G3** | offen | Nicht untersucht. | – | – | M |
| **G4** | offen | LongMemEval enthält eine Abstention-Kategorie. Schwellenverfahren nicht untersucht. | 2410.10813 | – | M |
| **G5** | offen | Nicht untersucht. | – | – | S |
| **H1** | bestätigt | fsync-Fehler markieren Seiten als sauber. Mehrere Anwendungen (LevelDB, SQLite, LMDB, Redis) zeigen Korruption. Verzeichnis-fsync nach `rename` ist nötig. Fail-Stop bei EIO entspricht dem Befund. | Rebello et al. (ACM TOS 2021, kein arXiv), CACM „Crash Consistency“, LazyFS (PVLDB 2024, kein arXiv) | hoch | S |
| **H2** | offen | LazyFS injiziert Torn Writes. Die Unterscheidung abgeschnittenes Ende gegenüber Korruption in der Mitte nicht gesondert belegt. | – | – | M |
| **H3** | offen | Nicht untersucht. | – | – | L |
| **H4** | offen | Nicht untersucht. REMIX, Grafite und GRF sind im Repo genannt, aber nicht verifiziert. | – | – | M |
| **H5** | offen | Nicht untersucht. | – | – | S |
| **H6** | offen (widersprüchlich) | SIEVE schlägt LRU im Schnitt (1559 Traces). Kursprojekt: auf Block-Cache-Workloads schlechter als FIFO. | NSDI 2024 (kein arXiv), Stanford-Kursbericht | hoch | S (Messung) |
| **H7** | offen | Nicht untersucht. | – | – | M |
| **H8** | offen | Repo besitzt `crash_vfs` und `fault_vfs`. Abdeckung nicht geprüft. Vergleich mit Literatur nicht durchgeführt. | – | – | M |
| **I1** | offen | Nicht untersucht. Repo schließt SSD-Rückstände ausdrücklich aus. | – | – | M |
| **I2** | bestätigt | Vec2Text rekonstruiert 92 % der 32-Token-Eingaben exakt (GTR, ada-002). Embeddings sind wie Rohdaten zu behandeln. Übertragung auf ~300-Wort-Chunks nicht geprüft. | 2310.06816, 2611.05716 | hoch | S |
| **I3** | offen | Nicht untersucht. | – | – | M |
| **I4** | offen | Nicht untersucht. | – | – | S |
| **I5** | offen | Nicht untersucht. | – | – | L |
| **J1** | teilweise | Spotlighting senkt ASR bei GPT-Modellen. Datamarking und Encoding wirken stärker als Delimiter. Adaptive Angriffe nicht geprüft; die einzige Aussage dazu stammt aus einer Readme-Datei. | 2403.14720 | hoch | S |
| **J2** | teilweise | PoisonedRAG: 97 % ASR bei NQ mit fünf eingeschleusten Texten (black-box). Paraphrasierung und Perplexitäts-Erkennung reichen nicht. Hybrid gegenüber Dense nicht verglichen. | 2402.07867 | hoch | M |
| **J3** | offen | Nicht untersucht. | – | – | M |
| **K1** | offen | Repo-Befund: Der RRF-Vergleich beruht auf 16 Anfragen mit einer Differenz von einer Anfrage. Power-Analyse nicht durchgeführt. | – | hoch | S |
| **K2** | bestätigt | LLM-Judges sind milder als Menschen und bevorzugen LLM-basierte Ranker. Synthetische Queries unterscheiden sich in Stil und Länge. LLM-basierte Systeme erhalten bei synthetischer Bewertung höhere Werte. | 2503.19092, 2506.10301 | hoch | S |
| **K3** | offen | Nicht untersucht. | – | – | S |
| **K4** | offen | Nicht untersucht. | – | – | S |
| **K5** | offen | Nicht untersucht. | – | – | M |

**Querschnitt Q1–Q3:** Siehe Abschnitt 2.

---

## 4. Vertiefung je Themenblock

### 4.1 Rangfusion (A)

Bruch et al. zeigen den Kernbefund: Konvexe Kombination normalisierter Scores übertrifft RRF in-domain und out-of-domain. RRF hat mehrere Parameter, die sensibel reagieren, und ein getunter Parameter generalisiert schlecht. Die konvexe Kombination hat einen interpretierbaren Parameter und lässt sich mit wenigen gelabelten Beispielen kalibrieren (2210.11934).

Die Folgearbeit von Louis et al. zu französischem Recht ergänzt das Bild. In einer Nullschuss-Situation hilft Fusion unabhängig vom Verfahren. Mit in-domain trainierten Modellen schadet Fusion dagegen oft, sofern die Gewichte nicht sorgfältig abgestimmt werden (2409.01357). Für Contextra heißt das: Die Umstellung auf konvexe Kombination muss am eigenen Goldset mit Gewichtsabstimmung geprüft werden, nicht pauschal übernommen werden.

Widersprüche: Die Angaben zu RRF-Gewichten im Repo (1,0 / 0,65 / 0,35) sind nicht durch Messung belegt. Die Recall@1-Differenz beruht auf einer Anfrage.

### 4.2 Vektorindex, Quantisierung und Löschen (B)

**Löschung.** Die Arbeiten zu Graphindizes unter Löschung sind konsistent. FreshDiskANN zeigt, dass einfache Update-Regeln bei HNSW und NSG die Indexqualität über einen Strom aus Einfügungen und Löschungen verschlechtern (2105.09613). ANNLib zeigt: Reines Markieren gelöschter Punkte senkt den Recall deutlich, Konsolidierung stellt ihn wieder her (2607.17582). CleANN sieht Konsolidierung bei FreshVamana als nötig für guten Recall an (2507.19802). Xiao et al. zeigen, dass HNSW nach Löschungen und Einfügungen unerreichbare Knoten erzeugen kann (2407.07871).

Die Vergleichstabelle in SPatch (2512.18060) ist eine Autorenangabe und sollte entsprechend vorsichtig gelesen werden. Sie zeigt: Tombstones liefern guten Recall, aber schlechte Suchgeschwindigkeit und Speicher. FreshDiskANN-artige 2-Hop-Reparatur liefert guten Recall und Geschwindigkeit, aber langsame Löschung. IP-DiskANN (2502.13826) beschreibt In-Place-Löschung ohne Batch-Konsolidierung bei stabilem Recall.

Für das Repo folgt: Der Befund von 0,436 nach 50 % Löschung passt zu den Literaturbefunden, die reines Tombstoning als unzureichend beschreiben. Die Schwelle von 50 % für einen Rebuild ist dagegen nicht belegt. Die Einleitung von IP-DiskANN nennt für Soft-Deletion typisch Rebuilds nach 10 bis 20 % gelöschter Knoten. Das ist eine allgemeine Aussage, keine Messung, aber sie spricht gegen eine Schwelle von 50 %.

**Quantisierung.** RaBitQ liefert einen unverzerrten Distanzschätzer mit theoretischer Fehlerschranke (2405.12497, SIGMOD 2024). Extended RaBitQ erlaubt B Bit je Dimension mit einem Fehler von etwa 2^(−B) (2409.09913, SIGMOD 2025). Die Quantisierungszeit wächst bei B ≥ 8 deutlich (2509.12086). Ein Vergleich von Recall pro Byte gegen SQ8 bei ≤ 10⁶ Vektoren liegt nicht vor. Für das Repo ist deshalb offen, ob RaBitQ unterhalb von 10⁶ einen Vorteil bringt.

### 4.3 Gefilterte Vektorsuche (C)

Die Arbeiten zeigen klar, dass die statische Planwahl des Repos nicht mit dem Stand der Forschung übereinstimmt. ACORN-1 verliert unterhalb von etwa 1 % Selektivität die Verbindung im Graphen, und das zeigt sich als Recall-Einbruch (2403.04871, 2607.00768). RACORN-1 ergänzt einen Fallback, der gescheiterte Knoten als temporäre Brücken nutzt, und erreicht 0,95 Recall ab 3 % Selektivität.

NaviX wählt die Heuristik pro Suchschritt anhand der lokalen Selektivität und ist laut Autoren über Selektivitäten und Korrelationen robust (2506.23397, PVLDB 18(11)). Das passt besser zu einer adaptiven Planung als zu festen globalen Schwellen. Curator (2601.01291) beschreibt einen partitionsbasierten Ansatz für niedrige Selektivität.

Der Vorschlag des Repos, bei 1 % Selektivität einen exakten Scan zu nutzen, ist plausibel. RACORN-1 berichtet, dass Pre-Filter bei der niedrigsten Selektivität ein flaches, vom Parameter ef unabhängiges Verhalten zeigt und schneller sein kann. Die Schwelle muss aber gemessen werden. Das 809-µs-Problem ist durch die Literatur nicht erklärt, denn dort fehlt eine Latenzmessung für das konkrete Setup.

### 4.4 Lexikalische Suche und Deutsch (D)

Decompounding ist für Deutsch belegt. Die Arbeit von Braschler und Ripplinger (2004) zeigt, dass Stemming und sorgfältiges Decompounding die Retrieval-Qualität verbessern. In der Auswertung der UNINE-Arbeit steigt die MAP bei Titelsuche auf German TEL von 0,1462 auf 0,2188. Das Ergebnis stammt aus einer älteren Arbeit und einem Datensatz, der nicht dem Repo-Korpus entspricht. Hollink et al. berichten nach Zitierung, dass Decompounding in Deutsch, Niederländisch, Finnisch und Schwedisch hilft, in einsprachigem Englisch aber nicht. Lernende Splitter wie CompoundPiece (2305.14214) sind eine Alternative zu regelbasierter Zerlegung.

Offen bleibt, ob Decompounding Dense Retrieval hilft (D2) und ob das Ganzwort zusätzlich indexiert werden sollte. Beides ist für das Repo relevant, weil der Golden-Test mit ≥ 500 Komposita dafür geeignet ist.

### 4.5 Chunking und Kontext (E)

Die Vergleichsstudien widersprechen der verbreiteten Annahme, dass semantisches Chunking grundsätzlich besser ist. Shaukat et al. (2603.06976) testen 36 Strategien über sechs Domänen und fünf Embedder: Strukturbewusste und adaptive Verfahren schlagen feste Größen, kosten aber mehr. Qu et al. (2410.13070) finden, dass der Nutzen semantischen Chunkings inkonsistent ist und die Kosten meist nicht rechtfertigt. Eine DLR-Studie (COINS 2025, nicht auf arXiv) berichtet, dass Satz-Splitting konsistent besser ist als andere Heuristiken. Das stützt die Chunk-Regeln des Repos (Satzgrenzen, Überschriften, Absätze).

Late Chunking (2409.04701) ist eine Option für Modelle mit Long-Context und Mean-Pooling. Die Autoren berichten, dass es ohne Training funktioniert und dass Chunking auch bei Long-Context-Modellen meist hilft. Ob es für Deutsch oder für die Ollama-Embedder des Repos taugt, ist nicht geprüft.

Zur Positionsverzerrung (E5): Liu et al. (2307.03172) beschreiben das U-Muster bei 2023er-Modellen. Spätere Arbeiten zeigen, dass die Verzerrung modellabhängig ist. Veseli et al. (2508.07479) berichten, dass Positionseffekte inkonsistent sind und sich mit der Kontextlänge verschieben. Long-PIBench (2410.14641) findet, dass absolute Positionseffekte bei neueren Modellen abnehmen, relative Effekte zwischen mehreren relevanten Passagen aber bestehen. HELMET (2410.02694) berichtet, dass einige Modelle den Anfang bevorzugen, andere das Ende. EdgesFirst ist deshalb keine allgemeine Lösung, sondern muss pro lokal eingesetztem Modell gemessen werden.

### 4.6 Graphbasiertes Retrieval (F)

Die Evidenz ist gemischt. Ein ICLR-2026-Benchmark (2506.05690) zeigt, dass GraphRAG Vanilla-RAG in vielen realen Aufgaben unterlegen ist und dass Graphen nur für bestimmte Fragetypen Vorteile bringen. Han et al. (2502.11371) beschreiben RAG und GraphRAG als komplementär. LinearRAG (2510.10114) führt die Schwäche von GraphRAG auf instabile und teure Relationsextraktion zurück. Die Schwelle von +0,02 nDCG@10 für den Graph-Schalter ist deshalb gerechtfertigt.

### 4.7 Agentengedächtnis und Zeit (G)

LongMemEval (2410.10813, ICLR 2025) enthält 500 Fragen zu fünf Fähigkeiten, darunter Abstention. Der Abstract nennt Runde als optimalere Granularität für Speicherung und Nutzung. Eine Tabelle mit Retrieval-Recall, die laut Sekundärzitat Session vorne sieht, habe ich nicht im Volltext gesehen. Lysenstøen (2606.04194) untersucht LoCoMo mit Session als Retrieval-Einheit und zeigt, dass eine Fusion aus BM25 und Late-Interaction den Hit@1 um 8,8 bis 17,2 Punkte gegenüber Late-Interaction allein verbessert, CPU-only und ohne Training.

Der Befund aus dem Repo (LoCoMo Recall@5 von 0,0045) ist durch Granularitätsfehler plausibel erklärbar. Eine korrekte Evaluation auf Session-Ebene ist der nächste Schritt. Die Behauptung, dass es sich um einen Adapterfehler handelt, ist nicht direkt bewiesen.

### 4.8 Storage-Engine, Konsistenz, Absturz (H)

Die Literatur zu Crash-Konsistenz (Rebello et al., ACM TOS 2021; LazyFS, PVLDB 2024) bestätigt den Ansatz des Repos: Fehler bei fsync dürfen nicht stillschweigend ignoriert werden, Fail-Stop bei EIO ist angemessen. Die CACM-Veröffentlichung zu Crash Consistency nennt als Pflicht, auf dem Verzeichnis einen fsync auszuführen, wenn `rename` verwendet wird. Ob das Repo das umsetzt, habe ich nicht geprüft.

Zu SIEVE (H6) ist die Lage widersprüchlich. SIEVE (NSDI 2024) übertrifft LRU im Schnitt und hat eine geringere Miss-Ratio als neun andere Verfahren auf über 45 % der 1559 Traces. Ein Kursprojekt in Stanford fand dagegen, dass SIEVE auf Block-Cache-Workloads schlechter als FIFO ist. Das Repo verwendet SIEVE für den Block-Cache ohne eigene Messung. Eine Messung auf realen Traces ist daher notwendig.

### 4.9 Löschen, Privatsphäre, Sicherheit (I, J)

Vec2Text (2310.06816, EMNLP 2023) rekonstruiert 92 % der 32-Token-Eingaben exakt aus Embeddings. Die Arbeit zeigt, dass Embeddings Informationen über den Text enthalten, die nicht durch das Löschen des Textes verschwinden. Das stützt die Entscheidung des Repos, bei `erase` auch Vektorsegmente physisch zu entfernen. Die Übertragung auf ~300-Wort-Chunks ist nicht geprüft.

Spotlighting (2403.14720) senkt die Angriffserfolgsrate bei GPT-Modellen deutlich, besonders mit Datamarking und Encoding. Zufällige Delimiter wirken schwächer. Das Repo nutzt eine zufällige Marke pro Anfrage, also eher eine Delimiter-Variante. Ein Wechsel zu Datamarking ist naheliegend. Die Aussage, dass adaptive Angriffe die Abwehr brechen, stammt nur aus einer Readme-Datei und ist nicht belegt.

PoisonedRAG (2402.07867, USENIX Security 2025) erreicht 97 % Angriffserfolg auf NQ mit fünf eingeschleusten Texten. Paraphrasierung und Perplexitäts-Erkennung reichen als Abwehr nicht aus. Ob Hybrid-Retrieval robuster als Dense ist, wird in dieser Arbeit nicht untersucht.

### 4.10 Evaluation (K)

Die Evidenz zu LLM-Judges (2503.19092) zeigt, dass Judges milder bewerten als Menschen und LLM-basierte Ranker bevorzugen. Rahmani et al. (2506.10301) finden, dass synthetische Queries sich in Stil und Länge von echten Anfragen unterscheiden und dass LLM-basierte Systeme bei synthetischer Bewertung höher abschneiden. Das synthetische Goldset des Repos ist damit ein Risiko für die Freigabe-Kriterien. Eine Gegenprobe mit menschlichen Urteilen auf einem Teil des Goldsets ist nötig.

---

## 5. Experimentplan für offene Fragen

Alle Experimente nutzen, wenn nicht anders angegeben, das Unternehmenskorpus-Goldset aus dem Repo (≥ 200 Fragen, ≥ 20 % unbeantwortbar). Metrik ist nDCG@10 mit gepaarter Auswertung und Bootstrap, sofern nicht anders angegeben. Abbruchkriterium heißt: Das Verfahren wird verworfen, wenn es nicht den Schwellenwert erreicht.

| Frage | Hypothese | Metrik und Abbruchkriterium |
|---|---|---|
| A2 | k = 60 ist für Pools 50–200 nicht optimal | k ∈ {10, 20, 60, 100}; Abbruch bei Δ < 0,02 |
| A4 | Query-adaptive Gewichte bringen +0,02 | Features: Länge, Anteil Aktenzeichen und §-Token; Abbruch ohne Gewinn auf beiden Goldsets |
| A5 | Konsens-Bonus bringt keinen Gewinn | CombMNZ gegen RRF; Abbruch bei Δ < 0,02, dann entfernen |
| A6 | Ein Reranker ≤ 150 M Parameter liegt bei ≤ 100 ms für 50 Paare | p50-Latenz und nDCG; Abbruch bei > 100 ms oder < +0,02 |
| A7 | LLM-Listwise mit 0,5–3 B ist auf der CPU zu langsam | Latenz für 20 Dokumente; Abbruch bei > 1 s |
| B1 | Schwelle für Flat-Scan liegt zwischen 20.000 und 50.000 | N ∈ {5k, 20k, 50k, 100k}, d ∈ {384, 1024}; p50 bei Recall@10 ≥ 0,95 |
| B3 | Zufallsdaten verzerren Recall-Gates | Recall@10 auf realen gegen Zufallsvektoren gleicher Größe; Abbruch bei Δ < 0,02 |
| B5 | Matryoshka oder PCA auf 256 d mit Rescoring verliert < 0,01 | nDCG@10 gegen 1024 d; Abbruch bei Verlust > 0,01 |
| B6 | Flat-Tail mit 8.192 Slots hält Commit-Latenz stabil | p99-Commit und Recall; Abbruch bei p99 > 2× Basis |
| B7 | Kaltstart unter 1 s ist mit mmap-Graph für 100k möglich | Zeit bis zur ersten Antwort; Abbruch bei > 1 s |
| B8 | Rebuild-Schwelle liegt bei 15–25 % Löschung | Recall@10 und Latenz nach 10 bis 50 % Löschung; Schwelle aus Messung |
| C4 | Zeitfilter über Pre-Filter ist effizient | p50 und Recall für valid_from/valid_to; Abbruch bei Latenz > 150 µs |
| D2 | Decompounding hilft Dense nicht | Dense mit und ohne Zerlegung; Abbruch bei |Δ| > 0,01 |
| D3 | Standard-k1 und b liegen nahe am Optimum | k1 ∈ {0,9; 1,2; 1,5; 2,0}, b ∈ {0,5; 0,75; 0,9}; Abbruch bei Δ < 0,01 |
| D4 | Learned Sparse ist CPU-teurer als BM25 ohne Gewinn | Ingest- und Query-Zeit sowie nDCG; Abbruch bei Gewinn < 0,02 |
| D5 | BMW hat unter 10⁵ Postings keinen Vorteil | BMW gegen MaxScore und exhaustiv; Abbruch bei Vorteil < 10 % |
| D6 | Kennungen brauchen Ganz-Token-Indexierung | Recall auf Fragen mit Aktenzeichen, § und IBAN; Abbruch bei Δ < 0,05 |
| D7 | Benchmark-Auswahl folgt aus Rangkorrelation | GermanQuAD, MTEB-DE und GerDaLIR; Spearman gegen das eigene Goldset |
| E2 | Contextual Retrieval bringt Gewinn gegen Kosten | nDCG und LLM-Aufrufe je Chunk; Abbruch bei Gewinn < 0,02 |
| E4 | MMR mit λ = 0,7 schlägt Top-k bei Budget | Antwortqualität bei festem Token-Budget; Abbruch ohne Gewinn |
| E6 | Prefix-Cache spart Prefill bei Wiederholung | Trefferquote und Prefill-Zeit; Abbruch bei < 30 % Treffer |
| E7 | Extraktive Kompression spart Tokens ohne Qualitätsverlust | Token-Reduktion und Faithfulness; Abbruch bei Qualitätsverlust |
| E8 | Zeichen/3,6 ist eine brauchbare Schätzung | Abweichung gegen Llama-3 und Qwen auf deutschem Text; Abbruch bei > 15 % |
| F2 | Regelbasierte Extraktion reicht für Retrieval | nDCG gegen LLM-Extraktion; Abbruch bei Gewinn < 0,02 |
| F3 | Gewicht 0,35 für PPR ist nicht optimal | w ∈ {0,1 bis 0,5}; Abbruch bei Δ < 0,02, dann Graph aus |
| G2 | Ersetzen schlägt zeitgewichtetes Ranking | Knowledge-Update-Accuracy aus LongMemEval; Abbruch ohne Gewinn |
| G3 | Bitemporale Stichtagsfragen sind messbar | Stichtag-Accuracy; Abbruch bei fehlender Trennbarkeit |
| G4 | Score-Schwelle erkennt Unbeantwortbares | Precision bei 20 % Unbeantwortbarem; Abbruch bei Precision < 0,8 |
| G5 | MinHash-Dedup verbessert Vertragsversionen | nDCG und Anteil Duplikate in Top-10; Abbruch bei Δ < 0,02 |
| H2 | Torn-Ende und Mitte-Korruption sind trennbar | Fault-Injection auf WAL; Abbruch bei Fehlklassifikation > 1 % |
| H3 | Gemeinsame Sichtbarkeitszeitachse ist konsistent | Konsistenzprüfung unter Last; Abbruch bei jedem Verstoß |
| H4 | Range-Filter senkt range_scan auf ≤ 1,2× redb | p50 bei range_scan; Abbruch bei > 1,2× |
| H5 | 30 % Compaction-Trigger ist nicht optimal | Write-Amplifikation und Query-p99 bei 10 bis 50 %; Abbruch ohne Verbesserung |
| H6 | SIEVE schlägt FIFO auf realen Block-Traces nicht | Hit-Rate gegen FIFO und LRU; Abbruch: SIEVE nicht besser als FIFO, dann FIFO |
| H7 | Drosselung hält Query-p99 ≤ 2× Leerlauf | Query-p99 während Compaction; Abbruch bei > 2× |
| H8 | Vorhandene Fault-Harness deckt die Fehlerklassen ab | Abdeckung gegen LazyFS-Fehlerklassen; Abbruch bei Lücke |
| I1 | Krypto-Shredding ist für SSD-Garantie nötig | Dokumentation der Grenzen; nicht messbar im Lauf |
| I3 | Seitenkanal über Existenz ist messbar | Timing und df-Unterschied zwischen erlaubt und unerlaubt; Abbruch ohne Unterschied |
| I4 | Prüfziffern erkennen IBAN und Steuer-ID zuverlässig | Precision und Recall auf Testkorpus; Abbruch bei Precision < 0,95 |
| I5 | Unlearning in Fusionsgewichten ist nicht nötig | Literatur prüfen; nicht messbar im Lauf |
| J3 | Detektor hat < 1 % Falsch-Positive | FPR auf Unternehmenstexten; Abbruch bei FPR ≥ 1 % |
| K1 | 16 Anfragen reichen nicht für Δ = 0,02 | Power-Analyse aus der Varianz gepaarter Differenzen; Abbruch bei Stichprobe > Korpus |
| K3 | ANN-Recall unter Filter und Löschung ist mit lebender Menge korrekt | Ground Truth über erlaubte und lebende Menge; Abbruch bei Abweichung > 0,02 |
| K4 | Protokoll mit Wiederholungen erreicht CV < 15 % | p95 über mindestens fünf Läufe; Abbruch bei CV ≥ 15 % |
| K5 | Retrieval-Metriken korrelieren mit Faithfulness | Spearman zwischen nDCG und Faithfulness; Abbruch bei ρ < 0,5 |

---

## 6. Literaturverzeichnis

### 6.1 Verifiziert in dieser Sitzung (arXiv)

| Titel | Autoren | Jahr | arXiv | Venue |
|---|---|---|---|---|
| An Analysis of Fusion Functions for Hybrid Retrieval | Bruch, Gai, Ingber | 2022/2023 | 2210.11934 | TOIS 2023 |
| Know When to Fuse: Investigating Non-English Hybrid Retrieval in the Legal Domain | Louis, van Dijck, Spanakis | 2024 | 2409.01357 | COLING 2025 |
| FreshDiskANN: A Fast and Accurate Graph-Based ANN Index for Streaming Similarity Search | Singh et al. | 2021 | 2105.09613 | – |
| In-Place Updates of a Graph Index for Streaming Approximate Nearest Neighbor Search (IP-DiskANN) | Xu et al. | 2025 | 2502.13826 | – |
| CleANN (Dynamic ANN) | Zhang et al. | 2025 | 2507.19802 | – |
| Graph-based Nearest Neighbors with Dynamic Updates via Random Walks (SPatch) | – | 2025 | 2512.18060 | – |
| Enhancing HNSW Index for Real-Time Updates: Addressing Unreachable Points | Xiao, Zhan et al. | 2024 | 2407.07871 | – |
| ANNLib: A Development Framework for Efficient ANN Search | – | 2026 | 2607.17582 | – |
| RaBitQ: Quantizing High-Dimensional Vectors with a Theoretical Error Bound | Gao, Long | 2024 | 2405.12497 | SIGMOD 2024 |
| Practical and Asymptotically Optimal Quantization (Extended RaBitQ) | Gao, Long | 2024 | 2409.09913 | SIGMOD 2025 |
| SAQ: Pushing the Limits of Vector Quantization | – | 2025 | 2509.12086 | – |
| NaviX: A Native Vector Index Design for Graph DBMSs | Sehgal, Salihoğlu | 2025 | 2506.23397 | PVLDB 18(11) |
| ACORN: Performant and Predicate-Agnostic Search | Patel, Kraft, Guestrin | 2024 | 2403.04871 | SIGMOD 2024 |
| RACORN: Robust Predicate-Agnostic Filtered Vector Search under Extreme Selectivity | Kim, Choe | 2026 | 2607.00768 | Preprint, Versionen mit unterschiedlichen Titeln |
| Curator: Efficient Vector Search with Low-Selectivity Filters | Jin, Wu, Hu et al. | 2026 | 2601.01291 | – |
| Lost in the Middle: How Language Models Use Long Contexts | Liu et al. | 2023 | 2307.03172 | TACL 2024 |
| Positional Biases Shift as Inputs Approach Context Window Limits | Veseli et al. | 2025 | 2508.07479 | COLM 2025 |
| Distance between Relevant Information Pieces Causes Bias in Long-Context LLMs (LongPiBench) | – | 2024 | 2410.14641 | – |
| HELMET: How to Evaluate Long-Context Language Models Effectively | – | 2024 | 2410.02694 | – |
| Late Chunking: Contextual Chunk Embeddings Using Long-Context Embedding Models | Günther et al. | 2024 | 2409.04701 | – |
| A Systematic Investigation of Document Chunking Strategies and Embedding Sensitivity | Shaukat, Adnan, Kuhn | 2026 | 2603.06976 | – |
| Is Semantic Chunking Worth the Computational Cost? | Qu et al. | 2024/2025 | 2410.13070 | – |
| CompoundPiece: Evaluating and Improving Decompounding Performance of Language Models | – | 2023 | 2305.14214 | – |
| Empirical Methods for Compound Splitting | Koehn, Knight | 2003 | cs/0302032 | EACL 2003 |
| Defending Against Indirect Prompt Injection Attacks With Spotlighting | Hines et al. | 2024 | 2403.14720 | – |
| PoisonedRAG: Knowledge Corruption Attacks to RAG | Zou et al. | 2024 | 2402.07867 | USENIX Security 2025 |
| Text Embeddings Reveal (Almost) As Much As Text | Morris et al. | 2023 | 2310.06816 | EMNLP 2023 |
| How Much Do Modern Embeddings Reveal? (Inversion) | – | 2026 | 2611.05716 | – |
| LongMemEval: Benchmarking Chat Assistants on Long-Term Interactive Memory | Wu et al. | 2024 | 2410.10813 | ICLR 2025 |
| Training-Free Lexical–Dense Fusion for Conversational-Memory Retrieval | Lysenstøen | 2026 | 2606.04194 | – |
| When to use Graphs in RAG (GraphRAG-Bench) | – | 2025 | 2506.05690 | ICLR 2026 |
| RAG vs. GraphRAG: A Systematic Evaluation and Key Insights | Han et al. | 2025 | 2502.11371 | – |
| LinearRAG: Linear Graph-based RAG on Large-Scale Corpora | Zhuang et al. | 2025 | 2510.10114 | ICLR 2026 |
| Rankers, Judges, and Assistants | Balog, Metzler, Qin | 2025 | 2503.19092 | SIGIR 2025 |
| Towards Understanding Bias in Synthetic Data for Evaluation | Rahmani et al. | 2025 | 2506.10301 | – |
| CheckThat! 2026 Reranking-Befund (nur Hinweis) | – | 2026 | 2610.15837 | – |

### 6.2 Nicht auf arXiv, aber verwendet

- Braschler, M., Ripplinger, B. (2004): *How effective is stemming and decompounding for German text retrieval?* Information Retrieval 7, S. 291–316.
- Dolamic, L., Fautsch, C., Savoy, J. (UNINE): CLEF-Teilnahme mit German-TEL-Tabelle (Jahr nicht verifiziert).
- Hollink, V., Kamps, J., Monz, C., de Rijke, M. (2004), zitiert nach der Cambridge-Arbeit zu Indian-Language-Decompounding.
- Rebello, A. et al. (2021): *Can Applications Recover from fsync Failures?* ACM TOS.
- Ramos, A. et al. (2024): *LazyFS*. PVLDB 17, S. 3017.
- CACM (2015): *Crash Consistency*.
- Zhang, Y. et al. (2024): *SIEVE is Simpler than LRU*. NSDI 2024.
- Yang, J. et al. (2024): *Designing Efficient and Scalable Key-value Cache Management Systems*. CMU-CS-24-149 (Dissertation; S3-FIFO).
- Stäbler, M., Turnbull, S. (2025): *The Impact of Chunking Strategies on Domain-Specific Information Retrieval in RAG Systems*. IEEE COINS 2025, DLR.
- Stanford-Kursbericht zu SIEVE und FIFO auf Block-Cache-Workloads (nur als Hinweis, kein Peer-Review).
- Anthropic: Contextual Retrieval (nicht geprüft in dieser Sitzung).

### 6.3 Im Repo genannt, aber nicht verifiziert

Diese IDs stehen in `docs/research/` und wurden nicht geprüft: 2606.16341 (Site-Percolation), 2410.14452 (SPFresh), 2505.17152 (LSM-VEC), 2505.16064, 2612.03064, 2602.11443 (MoReVec), 2606.19898, 2511.18323, 2407.15581, 2311.15380 (Grafite), 2101.10375 (REMIX), 2408.05625 (Memento), 2605.07770, 2403.04871 (verifiziert, siehe oben), 2602.11443, 2611.19199, 2611.30500, 2604.02431, 2611.33124 (SAG-Mem, Hinweis).

---

*Ende des Berichts. Offene Fragen sind in Abschnitt 5 mit Experimentspezifikation versehen. Die Experimente wurden in dieser Sitzung nicht ausgeführt.*
