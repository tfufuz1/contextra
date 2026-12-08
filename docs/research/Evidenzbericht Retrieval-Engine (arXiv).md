# Evidenzbericht: Lokale Embedding-/Retrieval-Engine in Rust

**Auftrag:** 60 technische Einzelfragen, beantwortet ausschließlich mit belegbaren Messergebnissen aus arXiv-Papern (Schwerpunkt 2023–2026, Grundlagen älter).
**Zielsystem:** CPU-only (Ryzen 5 3500U, 4C/8T, AVX2), 8–9,6 GB RAM, 10³–10⁶ Chunks, 384–1024 d, MCP/stdio, Deutsch als Hauptkorpus.
**Stand:** 8. Dezember 2026

---

## 0. Methodik, Verifikation und Grenzen

**Vorgehen.** Für jeden Themenblock wurden englische Suchen mit Synonymen über die arXiv-API gefahren; für A4, A5 und B7 folgte eine **zweite, unabhängig formulierte Suchrunde** (andere Terminologie, engere AND-Verknüpfungen), weil die erste Runde dort ohne Treffer blieb (Feld `ti`, `all`, teils mit AND-Verknüpfung), Treffer nach Relevanz gefiltert und die 2–3 wichtigsten Arbeiten über ihre Referenzlisten bzw. Zitationsprofile vorwärts verfolgt. Jede im Bericht genannte arXiv-ID wurde per `id_list`-Abfrage gegen die arXiv-API aufgelöst; Titel und Erscheinungsdatum wurden gegengeprüft. IDs, die sich nicht auflösen ließen oder auf ein anderes Paper zeigten, sind **nicht** verwendet worden.

**Was das für die Aussagekraft bedeutet.** Drei Einschränkungen sind zentral und gelten für den ganzen Bericht:

1. **Vorwärts-Zitationsverfolgung war eingeschränkt.** Semantic Scholar und Google Scholar waren in dieser Sitzung nicht als Werkzeug verfügbar; die Vorwärtsverfolgung erfolgte über arXiv-Textsuche auf Titel-/Abstract-Ebene und über die Referenzlisten der identifizierten Surveys. Das ist schwächer als ein echter Citation-Graph-Lauf. Wo daraus Lücken entstehen, ist das im Text als „Evidenz dünn“ markiert.
2. **Zahlen stammen überwiegend aus Abstracts und Ergebnisdiskussionen.** Wo eine Zahl nur im Tabellenteil eines Papers steht und nicht im Abstract, ist sie **nicht** zitiert. Ich habe keine Zahlen aus dem Gedächtnis ergänzt. Das führt dazu, dass einzelne Fragen mit „ungeklärt“ beantwortet sind, obwohl es vermutlich Evidenz gibt — dann fehlt sie in meinem verifizierten Korpus, nicht in der Literatur.
3. **Hardware-Übertragbarkeit ist der größte Blinde Fleck.** Fast alle ANN- und RAG-Systemarbeiten messen auf GPUs, auf Servern mit ≥32 Kernen oder auf Apple-Silicon. Eine Publikation, die HNSW gegen Flat-SQ8 auf einem 4-Kern-Notebook-CPU bei 8 GB RAM vergleicht, existiert nach meiner Suche nicht. Alle Aussagen zur Übertragbarkeit sind deshalb als Inferenz gekennzeichnet (Spalte „Übertragbarkeit“).

**Nicht auf arXiv verfügbar (deshalb nicht als Beleg verwendet, aber im Text als Praxisreferenz erwähnt):** DiskANN (NeurIPS 2019), SIEVE (NSDI 2024), S3-FIFO (SOSP 2023), SILK (ATC 2019), ADOC, REMIX (FAST 2021), SuRF (SIGMOD 2018), WiscKey (FAST 2016), GerDaLIR, CharSplit, MMR (Carbonell & Goldstein 1998), CombMNZ (Lee 1997), RRF (Cormack et al. 2009), TimeQA, FoundationDB-DST, „All File Systems Are Not Created Equal“ (OSDI 2014), ALICE, fsyncgate, NIST SP 800-88.

---

## 1. Executive Summary

### 1.1 Antworten auf Q1–Q3

**Q1 — Welche drei verworfenen Verfahren zurückholen?**

1. **RaBitQ / Extended RaBitQ** (2405.12497, 2409.09913). RaBitQ quantisiert auf D Bit pro Vektor und erreicht bei 32× Kompression noch einen scharfen theoretischen Fehlerbund; Extended RaBitQ erlaubt Mehrbit-Codes und ist asymptotisch optimal im Platz-Fehler-Verhältnis. Für euer System ist das kein Recall-Thema, sondern ein **Kaltstart- und Cache-Thema**: 100k × 384 d sind mit SQ8 38,4 MiB, mit 1-bit-RaBitQ 4,8 MiB. Das passt in L3-nähe Puffer und senkt die First-Query-Latenz nach mmap-Faults. Empfehlung: RaBitQ als **Kaltstart-Stufe** (Grobkandidaten), SQ8 als Rescoring-Stufe. Aufwand M, Gewinn vor allem bei p99 und Kaltstart.
2. **Kalibrierung im Sinne der konvexen Kombination** (2210.11934). Bruch et al. zeigen: RRF ist parameter-sensitiv, CC (convex combination) schlägt RRF in-domain und out-of-domain, und CC ist sample-efficient — ein einziger Parameter, lernbar aus wenigen Beispielen. Das adressiert genau euer gemessenes Problem (Hybrid 81,2 % vs. Dense 87,5 % Recall@1). Nicht „Kalibrierung mit Isotonic/Platt“ zurückholen, sondern **CC mit einem gelernten Mischgewicht**.
3. **SPLADE-v3 als optionales drittes Signal** (2403.06789), nicht als BM25-Ersatz: > 40 MRR@10 auf MS MARCO und +2 % out-of-domain auf BEIR gegenüber BM25, statistisch signifikant. Die Hypothese für Deutsch: Subword-Terme federn die Komposita-Schwäche von BM25 ab, ohne dass ihr die Zerlegungslogik ausbauen müsst — belegt ist das nicht, nur für Englisch ist der Gewinn gemessen. Aber: Encoder-Kosten pro Dokument, also nur als Zusatzsignal mit Reranking und nur, wenn ein Embedder ohnehin läuft.
   **Nicht** zurückholen: DiskANN/Vamana (SSD-Residenz löst ein Problem, das ihr bei ≤ 10⁶ nicht habt), Graph-Retrieval als Default (nur für Multi-Hop, siehe F1), Deduplikation als nDCG-Maßnahme (G5, kein Beleg — nur Index-Hygiene).

**Q2 — Die drei am schwächsten belegten beibehaltenen Parameter?**

1. **RRF k = 60 bei Kandidatenpools 50–200** (A2, quantifiziert in 2610.30612). k = 60 ist eine Konstante aus dem Jahr 2009 für TREC-Pools mit tausenden Dokumenten. Bei 50 Kandidaten liegen die RRF-Beiträge zwischen 1/61 und 1/110 — die Fusion wird nahezu rangunabhängig. Dafür gibt es keinen Beleg, und die Mathematik spricht dagegen.
2. **HNSW-Schwelle 20.000** (B1). Plausibel, aber ungemessen; die Rechnung (siehe B1) legt einen Crossover bei 5.000–10.000 nahe. Das ist die billigste zu messende Zahl im ganzen System.
3. **Compaction-Trigger 30 % retirierte Slots** (H5). Selbst als „ungemessen“ dokumentiert; Lethe (2006.04777) und GLORAN (2511.06061) zeigen, dass Tombstone-Dichte die Lookup-Latenz nichtlinear verschlechtert — GLORAN misst +30 % Point-Lookup-Latenz schon bei 1 % Range-Deletes. 30 % ist damit eher zu spät als zu früh.

Ebenfalls schwach: BM25F-Feldgewicht 2,0/2,0/1,0 (D3), w_graph = 0,35 (F3), Zeichen/3,6 (E8), Tail-Größe 8.192 (B6).

**Q3 — Das eine Verfahren mit dem größten erwarteten nDCG-Gewinn pro Aufwand für deutsche Unternehmensdokumente?**

**Strukturorientiertes Chunking entlang der Dokumenthierarchie (Überschrift → § → Absatz) mit vorangestelltem Überschriftenpfad, ohne LLM-Kontext.** Zwei unabhängige 2026er Arbeiten stützen das: Für deutsches Gesetzesrecht erreichen Abschnitts-/Unterabschnitts-Chunks die höchste Recall, während contextual chunking, RAPTOR und Lumber **schlechter** abschneiden und deutlich teurer sind (2605.19806). Für Enterprise-Dokumente (Öl/Gas) gewinnt structure-aware Chunking bei Top-k-Metriken und ist gleichzeitig billiger als semantisches Chunking (2603.24556). Das ist Aufwand S — ihr habt die Grenzprioritäten und den Überschriftenpfad bereits — und es adressiert genau euer Problem fast identischer Klauseln, weil der Pfad („Rahmenvertrag > § 7 Haftung > Abs. 2“) den Diskriminator liefert, den der Fließtext nicht hat.

### 1.2 Top-10-Änderungen, priorisiert nach Gewinn/Aufwand

| # | Änderung | Konkreter Parameter / Algorithmus | Quelle | Aufwand |
|---|---|---|---|---|
| 1 | Fusion von RRF auf CC umstellen, RRF nur als Fallback ohne Labels | `score = α·norm(vec) + (1−α)·norm(text)`, α per Goldset, 1 Parameter | 2210.11934 | S |
| 2 | RRF-k an Poolgröße koppeln, falls RRF bleibt | k ≈ 10–20 statt 60 bei Pools ≤ 200 | 2210.11934 | S |
| 3 | Chunking strikt strukturorientiert, Überschriftenpfad als Präfix | Grenze §/Absatz vor Satz; Pfad ≤ 6 Ebenen | 2605.19806, 2603.24556 | S |
| 4 | HNSW-Schwelle messen und senken | Crossover 5k/10k/20k/40k gegen Flat-SQ8 | 1807.05614, 1907.07387 | S |
| 5 | Delete-Pfad auf In-Place-Repair umstellen | 2-Hop + MST-Repair statt partial_rebuild | 2607.29173, 2105.09613, 2407.07871 | M |
| 6 | Filtersuche: ACORN-1 unter 3 % durch RACORN-artigen Fallback ersetzen | Bridge-Kandidaten mit Budget, Pre-Filter-Schwelle auf σ·N ≤ 10k | 2607.00768, 2402.00943 | M |
| 7 | Compaction-Trigger senken | 10–15 % retirierte Slots statt 30 % | 2511.06061, 2006.04777 | S |
| 8 | Token-Schätzung korrigieren | Faktor 3,0 statt 3,6 Zeichen/Token für Deutsch, oder echten Tokenizer | (E8, ungeklärt) | S |
| 9 | Reranker nur offline/optional, nicht im 2-ms-Pfad | Cross-Encoder ≤ 100M, Top-20, int8 | 2403.06789 | M |
| 10 | RaBitQ-Grobstufe für Kaltstart | 1 bit/d als Kandidatengenerator, SQ8-Rescoring Top-64 | 2405.12497, 2409.09913 | M |

---

## 2. Antworttabelle je Frage

Legende Antwort: **bestätigt** = Ist-Stand durch Literatur gedeckt · **widerlegt** = Ist-Stand oder Ziel durch Literatur widerlegt · **ändern auf X** = konkreter neuer Wert/Verfahren · **ungeklärt** = keine belastbare Evidenz gefunden. Übertragbarkeit bezieht sich auf 4-Kern-CPU und ≤ 10⁶ Chunks.

### A. Rangfusion und Kalibrierung

| Frage | Antwort | Kernevidenz mit Zahlen | Quellen | Übertragbarkeit | Aufwand |
|---|---|---|---|---|---|
| A1 | **bestätigt**, jetzt quantifiziert | Bruch et al.: RRF ist parameter-sensitiv, CC schlägt RRF in-domain und out-of-domain. „Fusion Tax“: selbst die beste Methode (dense-weighted score interpolation) rankt auf **13–48 %** der Queries relevante Dokumente unter die bessere der beiden Komponenten und auf **8–21 %** unter Dense-only; aggregiert gewinnt sie auf jedem Korpus, unter loss-averse-Bewertung verliert sie auf **6 von 7** Korpora. Euer 81,2 vs. 87,5 ist damit der Normalfall, kein Ausreißer. | 2210.11934, 2610.30612 | hoch | S |
| A2 | **ändern auf X** (k ≈ 10–20, pool-skaliert) | Bei k = 60 und Rängen 1…50 reicht der Beitrag von 1/61 bis 1/110 (Faktor 1,8) — die Ranginformation wird gestaucht. Für TREC-Pools (10³–10⁵ Docs) ist k = 60 kalibriert, für Pools von 50–200 nicht. | 2210.11934 | hoch | S |
| A3 | **ändern auf X** (≥ 200–300 Queries für 0,02 nDCG; ~30–60 für 1–2 Gewichte) | Für Fusionsgewichte genügt laut Bruch „a small set of training examples“ (ein Parameter). Für Signifikanz von ΔnDCG = 0,02 gilt: bei gepaarter Auswertung und Streuung der Query-Deltas σ ≈ 0,10–0,15 sind N ≈ (2,8·σ/0,02)² ≈ 200–440 Queries nötig. Wilcoxon + Benjamini-Hochberg kontrolliert Type-I bei mehreren Systemen und hat die höchste Power. | 2210.11934, 2501.03930 | hoch | S |
| A4 | **bestätigt** (funktioniert, zwei Preisklassen) | DAT schätzt per LLM die Wirksamkeit der Top-1-Treffer beider Retriever und kalibriert daraus α **pro Query**; schlägt fixed-weight hybrid signifikant über alle Metriken — kostet aber einen LLM-Aufruf je Query. CPU-tauglich: Difficulty-Gated Fusion liest je View eine **8-dimensionale QPP-Signatur** (Softmax-Entropie, Score-Gaps, Dispersion) und mappt sie über ein Gate mit **~1.000 Parametern** auf per-Query-Gewichte; verbessert alle sechs Retriever (BERT bis 7B) auf Tempo, größte Gewinne bei schwachen Backbones, keine Labels zur Inferenzzeit. Zusatz: QPP-Verteilungen als Priors in gewichteter Fusion bringen **> 4,5 %** über ungewichtete Fusion. | 2503.23013, 2608.08940, 2601.17339 | hoch | M |
| A5 | **ändern auf X** (Overlap als Kontext, nicht als Bonus) | XViewRank behält je Kandidat 3 normalisierte BM25-Scores plus **3 query-level Overlaps** zwischen den Ergebnislisten und lässt einen kleinen nichtlinearen Scorer die Overlaps als Kontext nutzen: nDCG@10 und MAP numerisch über RRF auf TREC DL19/20, signifikanter MAP-Gewinn auf DL19, klarer Vorteil gerade bei **geringer Übereinstimmung** der Listen; auf DL20 schwächer. Ein additiver Konsens-Bonus (CombMNZ-artig) ist damit die schlechtere Variante desselben Signals. Zusätzlich: mit starkem Cross-Encoder-Reranker liefern von acht Retrieval-Enhancements nur Query-Expansion und SSCC verlässliche Gewinne — Rangfusion nicht. | 2610.20122, 2606.28367, 2208.05574 | mittel | M |
| A6 | **widerlegt** (Ziel 100 ms unrealistisch) | Kein Paper misst 50–100 Paare < 100 ms auf 4 Kernen; das wären 1–2 ms pro Paar inkl. Tokenisierung bei 512 Tokens, was für ein 100M-Modell auf 4 Kernen nicht erreichbar ist (Größenordnung 0,5–2 s). Qualitätsseite belegt: Cross-Encoder schlagen SPLADE-v3 nicht systematisch, SPLADE-v3 erreicht > 40 MRR@10 (MS MARCO) und +2 % OOD (BEIR). | 2403.06789 | niedrig | L |
| A7 | **widerlegt** (für ≤ 2 ms p50 ungeeignet) | Kein Paper misst Listwise-Reranking mit 0,5–3B auf 4 Kernen unter 100 ms; selbst Prompt-Kompression mit LongLLMLingua erreicht nur 1,4–2,6× Latenzreduktion bei 2–6× Kompression — und setzt einen LLM voraus. | 2310.06839 | niedrig | L |

### B. Vektorindex, Quantisierung und Löschen

| Frage | Antwort | Kernevidenz mit Zahlen | Quellen | Übertragbarkeit | Aufwand |
|---|---|---|---|---|---|
| B1 | **ändern auf X** (5.000–10.000 messen) | Rechnung: 20k × 384 B = 7,7 MB SQ8-Codes; ein SIMD-Scan schafft auf 4 Kernen grob 2–4 GB/s → 2–4 ms, also über dem 1-ms-Ziel. HNSW mit ef = 64 kostet ~2.000 Distanzberechnungen (~0,8 MB) plus Traversalkosten. Der Crossover liegt damit unter 20k. Publizierte Schwellen fehlen; LID bestimmt die Dataset-Härte und damit die Schwelle. | 1807.05614, 1907.07387 | mittel | S |
| B2 | **bestätigt** (2-Hop + Diversitäts-Pruning ist SOTA), Ergänzung nötig | FreshDiskANN führt StreamingMerge/Consolidation ein und hält Milliarden-Punkte-Indizes ohne Rebuild aktuell. MERIT macht In-Place-Delete mit (a) Recovery über Out- **und** In-Neighbors, (b) k_r-MST-Local-Repair, (c) versionierter Kanteninvalidierung. MN-RU adressiert das „unreachable points phenomenon“ nach Massen-Deletes. Euer 0,436-Recall nach 50 % Löschung ist damit erklärbar: reines Tombstoning ohne Repair isoliert Knoten. | 2105.09613, 2607.29173, 2407.07871 | hoch | M |
| B3 | **bestätigt** | LID bestimmt die Schwierigkeit von Query-Sets; reale ANN-Datensätze sind wenig divers, Ergebnisse eines Datensatzes sagen die anderer voraus — Zufallsvektoren sind kein gültiges Gate. Euer 0,604 bei ef = 64 auf Zufallsdaten ist genau das erwartbare Verhalten hochdimensionaler, LID-extremer Daten. | 1907.07387, 1807.05614 | hoch | S |
| B4 | **ändern auf X** (RaBitQ als Grobstufe) | RaBitQ: D-bit-Codes, 32× Kompression, scharfer Fehlerbund, schlägt PQ im Accuracy-Efficiency-Trade-off. Extended RaBitQ: Mehrbit, asymptotisch optimal im Platz-Fehler-Verhältnis — dadurch ist die „nur 32×“-Beschränkung weg. Für 10⁶ × 384: SQ8 = 384 MB, 1-bit = 48 MB. Unter 10⁶ ist SQ8 vertretbar, RaBitQ hilft bei RSS und Kaltstart. | 2405.12497, 2409.09913 | hoch | M |
| B5 | **bestätigt mit Einschränkung** | MRL erlaubt bis zu 14× kleinere Embeddings bei gleicher Genauigkeit der groben Stufe. Aber: 2D-Matryoshka-Training schlägt zwar Full-Size-Training, **nicht** aber separat auf Sub-Dimension trainierte Modelle — Dimensionsbeschnitt ist also ein Kompromiss, kein Freifahrtschein. Rescoring in voller Dimension ist Pflicht. | 2205.13147, 2411.17299 | mittel | M |
| B6 | **bestätigt** (Delta-Puffer ist Stand der Technik) | LSM-Vec trennt Graph (LSM-Baum für Kanten) und Vektordaten (Paged Store) — genau eure Architektur, aber mit dem Argument, dass Graph-Updates sonst Vektordaten neu schreiben. SPFresh macht In-Place-Updates über LIRE-Rebalancing statt periodischem Rebuild. Kosten bei euch: Tail-Scan ist O(Tail); 8.192 × 384 B = 3,1 MB → ~1–1,5 ms pro Query, das frisst euer p50-Budget. | 2505.17152, 2410.14452 | hoch | M |
| B7 | **bestätigt** (Single-File-Designs belegen es; 100k-Zahl fehlt) | AiSAQ hält den Index komplett auf SSD, braucht **~10 MB RAM** bei Milliarden Vektoren und reduziert die Index-Ladezeit für den Query-Betrieb, was schnelles Umschalten zwischen Milliarden-Indizes erlaubt. MonaVec persistiert als **eine .mvec-Datei** ohne Trainingspass: 4-bit BruteForce erreicht **0,960 Recall@10 in 27 MB** bei 45k × 1024 d (BGE-M3). RAGdb betreibt hybrides Retrieval in einem SQLite-Container auf einer Laptop-CPU (i7-1165G7). Kostenseite: ein batch-geteilter Page-Cache spart **31–67 %** der I/Os, bringt single-thread aber nur **1,1–1,2×** Speedup, weil die Zeit in die Distanzberechnung geht — Page-Cache-Wärme ist nicht der dominante Term. | 2404.06004, 2606.19458, 2602.22217, 2610.38404 | hoch | M |
| B8 | **ungeklärt** → Formel vorschlagen | Keine publizierte Kostenformel. Nächstliegend: Lethe bewertet Delete-Kosten über Tombstone-Anteil je Level. Eigene Formel: Rebuild lohnt, wenn `erwartete Query-Kosten(Zustand) × Restlebensdauer > Rebuild-Kosten`. Mit euren Zahlen: Rebuild 10⁵ × 3,74 ms/100 = 3,7 s; bei 50 % toten Knoten und eff = 128 kostet jeder Query ~2× Expansion → Break-even nach wenigen tausend Queries. | 2006.04777 | hoch | S |

### C. Gefilterte Vektorsuche

| Frage | Antwort | Kernevidenz mit Zahlen | Quellen | Übertragbarkeit | Aufwand |
|---|---|---|---|---|---|
| C1 | **teilweise bestätigt**, Schwellen anpassen | RACORN quantifiziert: Big-ANN-Filterqueries auf YFCC 10M selektieren meist < 1 %; Post-Filter-HNSW kostet ~ef/σ Expansionszyklen (bei σ = 0,01 und ef = 64 also 6.400 statt 64). Pre-Filter ist daher bis deutlich höhere σ richtig als euer 4096-Floor vermuten lässt. VADER zeigt, dass Selektivität **und** Korrelation die Kosten bestimmen — ein reines σ-Modell ist unvollständig. | 2607.00768, 2609.38053, 2403.04871 | hoch | M |
| C2 | **bestätigt** (ACORN-1 bricht unter 1 %) | ACORN-1 zieht Kandidaten nur aus passenden Nachbarn und „recall collapses below 1 %“; ACORN-γ kompensiert über Index-Expansion. RACORN-1 erreicht mit Adaptive Search Fallback 0,95 Recall ab 3 % abwärts, wo ACORN-1 bei keinem ef 0,9 erreicht. Zwischen 1 und 10 % funktioniert ACORN-γ, ACORN-1 nur oberhalb weniger Prozent. | 2607.00768, 2403.04871 | hoch | M |
| C3 | **bestätigt** (Korrelation ist der fehlende Parameter) | VADER: jede Prädikat-Klasse ist durch (Selektivität, Korrelation) charakterisiert; gleiche Selektivität kann drastisch unterschiedliche Suchkosten haben. Big-ANN 2023 hatte einen dedizierten Filtered Track auf YFCC; die Gewinner nutzten hybride Pläne, keine reinen Graph-oder-Post-Filter-Strategien. | 2609.38053, 2409.17424, 2607.00768 | hoch | M |
| C4 | **bestätigt** (eigene Datenstruktur nötig) | Window Filters: modularer Baum über einem ANN-Index, bis zu **75× Speedup** bei gleichem Recall auf Zeitstempel-Labels. iRangeGraph baut „elemental graphs“ für moderate Range-Anzahl statt O(n²) komprimierter Graphen. Für zwei Zeitachsen (valid_from/valid_to) braucht es Multi-Attribut-Range-Verfahren. | 2402.00943, 2409.02571, 2602.15488 | hoch | L |

### D. Lexikalische Suche und deutsche Sprache

| Frage | Antwort | Kernevidenz mit Zahlen | Quellen | Übertragbarkeit | Aufwand |
|---|---|---|---|---|---|
| D1 | **ungeklärt** (keine belastbare nDCG-Zahl für Deutsch) | CompoundPiece zeigt: LLMs zerlegen Komposita schlecht, besonders wenn die Subword-Tokenisierung ungünstig ist; Datensatz 255k Wörter / 56 Sprachen. Ein neuronales Splitting-Verfahren für Deutsch schlägt den bisherigen SOTA um ~5 % (Splitting-Genauigkeit, nicht IR-Metrik). Eine arXiv-Arbeit, die den nDCG-Effekt von Decompounding im deutschen BM25 beziffert, habe ich nicht gefunden. Praxisregel „ganzes Wort **und** Teile indexieren“ ist damit nicht belegt, aber auch nicht widerlegt. | 2305.14214, 2003.09606 | mittel | S |
| D2 | **ungeklärt**, Hypothese: nicht auf Embedding-Text anwenden | Keine Arbeit messen Decompounding für Dense Retrieval. Gegenanzeige: mehrsprachige Embedder (BGE-M3, 100+ Sprachen, 8192 Tokens) sind auf natürliche Komposita trainiert; Zerlegung zerstört die morphologische Einheit, die das Modell gelernt hat. Empfehlung: Zerlegung nur im BM25-Feld, nie im Embedding-Input — und das ist eine Hypothese, kein Beleg. | 2402.03216 | mittel | S |
| D3 | **ungeklärt** (Defaults beibehalten) | Keine Studie zu k1/b für 60–450-Wort-Chunks gefunden. Belegt ist nur, dass BM25-Varianten (Kamphuis et al. 2020) und eager scoring die Latenz dominieren, nicht die Parameterwahl. Feldgewicht 2,0 für Titel/Überschriften ist in BM25F-Praxis üblich, aber ohne publizierte Optimierungsstudie. | 2407.03618 | mittel | S |
| D4 | **bestätigt (Qualität), Kosten hoch → optional** | SPLADE-v3: > 40 MRR@10 auf MS MARCO dev, +2 % out-of-domain auf BEIR, statistisch signifikant über BM25 und SPLADE++. Kosten: ein Encoder-Forward pro Dokument; bei 0,6B-Modell und 21 Dok./s Embedding-Durchsatz ist der Ingest ohnehin encoder-dominiert — SPLADE verdoppelt das nicht, ersetzt aber BM25 nicht kostenlos. Deutsch-spezifische Ergebnisse: nicht gefunden. | 2403.06789, 2205.04733 | mittel | L |
| D5 | **ändern auf X** (exhaustiv/eager statt BMW) | BM25S zeigt, dass eager scoring (alle Scores vorab in dünnen Matrizen) bis zu **500×** schneller ist als das populärste Python-Framework und auch optimierte Java-Implementierungen schlägt. Bei ≤ 10⁶ Postings pro Term ist die Kandidatenmenge klein genug, dass Block-Max-WAND seinen Verwaltungsaufwand nicht amortisiert. | 2407.03618 | hoch | S |
| D6 | **ungeklärt** → Tokenizer-Regeln statt Ranking-Trick | Keine arXiv-Arbeit zu BM25-Robustheit auf Aktenzeichen/IBAN/§-Referenzen. Technisch sind zwei Dinge nötig: (a) Ziffern-Blöcke nicht stemmen, nicht lowercasen, nicht in Subwörter zerlegen; (b) exakte Treffer separater Kanal oder Feldboost. Beides ist Engineering, nicht Literatur. | — | hoch | S |
| D7 | **bestätigt** | GermanQuAD: 13.722 extraktive QA-Paare; darauf trainiertes Modell schlägt mehrsprachige Modelle, und maschinell übersetzte Trainingsdaten ersetzen handannotierte nicht. GermanDPR als DPR-Trainingsset. MIRACL: 18 Sprachen, ~77k Queries, > 700k Relevanzurteile, inkl. Deutsch. mMARCO als multilinguale MS-MARCO-Version. MTEB als Modell-Benchmark. Unter 600M: BGE-M3 (568M) ist der stärkste multilinguale Allrounder im Korpus. | 2104.12741, 2210.09984, 2108.13897, 2210.07316, 2402.03216 | hoch | S |

### E. Chunking, Kontextkonstruktion und Token-Budget

| Frage | Antwort | Kernevidenz mit Zahlen | Quellen | Übertragbarkeit | Aufwand |
|---|---|---|---|---|---|
| E1 | **bestätigt** (300–450 Wörter plausibel, Struktur schlägt Semantik) | Semantisches Chunking rechtfertigt seine Rechenkosten nicht — kein konsistenter Gewinn über Fixed-Size bei Document Retrieval, Evidence Retrieval und Answer Generation. Strukturorientiert gewinnt: bei deutschem Gesetzesrecht erzielen Abschnitts-/Unterabschnitts-Chunks die höchste Recall, contextual chunking/RAPTOR/Lumber liegen darunter und kosten mehr. Bei Enterprise-Dokumenten gewinnt structure-aware bei Top-k und ist billiger. Propositionen (DenseX) schlagen Passagen als Retrieval-Unit, sind aber teuer zu erzeugen. | 2410.13070, 2605.19806, 2603.24556, 2312.06648 | hoch | S |
| E2 | **ändern auf X** (billiges Präfix statt LLM-Kontext) | Für deutsches Recht: contextual chunking (LLM-generierter Kontext) performt **schlechter** als reine Abschnitts-Chunks und ist deutlich teurer. Damit ist die teure Variante für euren Fall widerlegt; der Überschriftenpfad ist die billige Alternative — allerdings ohne publizierten isolierten Effektvergleich „Pfad vs. LLM-Kontext“. Die verbreitete 35–49 %-Zahl von Anthropic ist ein Blogpost, kein Paper, und nicht verifiziert. | 2605.19806, 2611.12097 | hoch | S |
| E3 | **ungeklärt für Deutsch**, CPU-Kosten hoch | Late Chunking bettet das ganze Dokument ein und poolt danach je Chunk; Gewinne über mehrere Retrieval-Tasks, ohne Training. Deutsch-Ergebnisse: nicht im Paper. Kosten auf CPU: ein Forward über bis zu 8192 Tokens pro Dokument; bei 0,6B-Modell und 4 Kernen sind das Größenordnung 30–90 s/Dokument — für 10⁵ Dokumente nicht tragbar. | 2409.04701, 2402.03216 | niedrig | L |
| E4 | **teilweise bestätigt** (λ = 0,7 plausibel, k-DPP besser) | MMR selbst ist nicht arXiv (Carbonell 1998). Für Diversität mit Token-Kosten ist k-DPP die saubere Formulierung; greedy MAP-Inferenz ist effizient, lazy greedy beschleunigt sie weiter. Ein RAG-spezifischer Vergleich MMR vs. DPP vs. Knapsack existiert nicht — daher keine Zahl. | 1709.05135, 2206.05947 | mittel | M |
| E5 | **bestätigt mit Einschränkung** | „Lost in the Middle“ gilt weiter: Performance am Anfang und Ende hoch, in der Mitte signifikant schlechter, auch bei explizit langkontextfähigen Modellen. „Found in the Middle“ zeigt, dass ein Kalibrierungs-Eingriff den Positionsbias reduziert — der Effekt ist also modell- und promptabhängig, nicht Naturgesetz. Für 3–14B-Modelle mit 32k+ gibt es keine belastbare neue Messreihe. | 2307.03172, 2406.16008 | mittel | S |
| E6 | **bestätigt** (Prefix-Reuse ist der größte Hebel) | TurboRAG lagert KV-Caches vorab aus und senkt TTFT um bis zu **9,4×**. CacheBlend kombiniert vorberechnete Chunk-KVs ohne vollen Prefill; RAGCache cached Zwischenzustände in einer Wissensbaum-Struktur über GPU/Host-Hierarchie; Prompt Cache macht modulare Attention-Wiederverwendung. Konsequenz für die Ordnung: ein **stabiler Prefix** maximiert Cache-Hits — `StableFirst` ist damit die richtige Default-Ordnung, `EdgesFirst` zerstört den Prefix. | 2410.07590, 2405.16444, 2404.12457, 2311.04934 | mittel | S |
| E7 | **bestätigt** (extractive Pruner sind CPU-tauglich) | Provence formuliert Context-Pruning als Sequence-Labeling mit dynamischer Pruning-Menge — ein kleiner Klassifikator, kein LLM-Aufruf. RECOMP hat einen extractiven Compressor (Satzauswahl) und kann leere Zusammenfassung zurückgeben (selective augmentation). LongLLMLingua erreicht 4× weniger Tokens bei +21,4 % auf NaturalQuestions und 94 % Kostenreduktion auf LooGLE — braucht aber Logprobs eines LLM und ist damit nicht CPU-billig. | 2501.16214, 2310.04408, 2310.06839 | hoch | M |
| E8 | **ungeklärt**, 3,6 ist zu optimistisch | Keine Messung zur Tokenisierungseffizienz deutscher Texte in Llama-3/Qwen/Mistral gefunden. Deutsche Komposita und Umlaute erhöhen die Tokenzahl pro Zeichen systematisch; 3,6 Zeichen/Token unterschätzt das Budget daher eher (realistisch 2,8–3,3). Das ist eine begründete Schätzung, kein Beleg — Messung nötig. | — | hoch | S |

### F. Graph-gestütztes Retrieval

| Frage | Antwort | Kernevidenz mit Zahlen | Quellen | Übertragbarkeit | Aufwand |
|---|---|---|---|---|---|
| F1 | **bestätigt, aber nur für Multi-Hop und globale Fragen** | GraphRAG ist für globale Query-Focused Summarization gebaut („Welche Themen hat das Korpus?“) und skaliert dort, wo RAG prinzipiell scheitert. HippoRAG meldet bis zu **20 %** Verbesserung auf Multi-Hop-QA gegenüber SOTA-RAG mit Single-Step-Retrieval. Aber: eine unabhängige Re-Evaluation mit unbiased Question-Generation und unbiased LLM-Judging findet, dass die Gewinne von 3 repräsentativen GraphRAG-Methoden **deutlich moderater** sind als berichtet; eine zweite systematische Studie kommt zu ähnlichem Ergebnis. | 2404.16130, 2405.14831, 2502.14802, 2506.06331, 2502.11371 | mittel | L |
| F2 | **bestätigt** (LLM-Konstruktion teuer, LLM-frei für Retrieval grenzwertig) | GraphRAG baut den Index in zwei LLM-Stufen (Entitätsgraph, dann Community-Summaries über alle Cluster) — das ist ein LLM-Lauf über das gesamte Korpus, nicht über die Query. HippoRAG 2 nutzt OpenIE-artige Tripel plus PPR. Eine belastbare Messung, dass LLM-freie Extraktion für Retrieval „ausreicht“, existiert nicht. | 2404.16130, 2502.14802 | mittel | L |
| F3 | **ungeklärt** (0,35 nicht belegt) | Kein Paper kalibriert ein PPR-Signal gegen BM25/Dense in einer RRF- oder CC-Fusion. HippoRAG nutzt PPR **statt** Fusion, nicht als drittes Signal. Damit ist 0,35 eine freie Setzung; bei eurer Regel „nur bei +0,02 nDCG“ müsste sie ohnehin gemessen werden. | 2405.14831, 2502.14802 | mittel | S |

### G. Agentengedächtnis, Zeit und Aktualität

| Frage | Antwort | Kernevidenz mit Zahlen | Quellen | Übertragbarkeit | Aufwand |
|---|---|---|---|---|---|
| G1 | **bestätigt** (Granularitäts-/Adapterfehler, nicht Retrieval-Schwäche) | LoCoMo: 300 Turns, ~9k Tokens, bis 35 Sessions pro Konversation — Fragen aggregieren typischerweise über Sessions, nicht über einzelne Turns. LongMemEval: 500 kuratierte Fragen über fünf Fähigkeiten (Extraktion, Multi-Session-Reasoning, Temporal, Knowledge Update, **Abstention**); kommerzielle Assistenten und Long-Context-LLMs fallen um ~30 % ab. Retrieval wird in beiden Benchmarks als Stufe (Indexing/Retrieval/Reading) behandelt, nicht als Endmetrik. Ein Recall@5 von 0,0045 bei 0,786 Accuracy auf LongMemEval ist nur mit unterschiedlicher Unit (Turn vs. Session vs. Fakt) erklärbar. Zusätzlich: Judge-Wahl verschiebt LoCoMo-Scores um bis zu **7,2** Punkte, Answer-Prompt um bis zu **9,3** — LoCoMo-Zahlen sind ohne Offenlegung von Prompt und Judge nicht vergleichbar. | 2402.17753, 2410.10813, 2611.19199, 2611.30500 | hoch | S |
| G2 | **bestätigt** (explizites Ersetzen/Invalidieren ist Standard) | Zep/Graphiti invalidiert Kanten bi-temporal statt sie zu überschreiben und erreicht 94,8 % vs. 93,4 % (MemGPT) im DMR-Benchmark. Mem0 extrahiert Fakten und konsolidiert (Add/Update/Delete) statt nur zu appendieren; A-Mem verknüpft Notizen und lässt sie evolvieren; MemoryOS aktualisiert hierarchisch (FIFO kurz→mittel, segmentierte Seiten mittel→lang). Kein Paper findet, dass zeitgewichtetes Ranking explizites Ersetzen schlägt. | 2501.13956, 2504.19413, 2502.12110, 2506.06326, 2404.13501 | hoch | M |
| G3 | **bestätigt** | Bi-temporale Kanten (Geschäftszeit + Transaktionszeit) sind in Graphiti implementiert und für „as of“-Fragen der Kernmechanismus. TKGQA-Survey systematisiert Zeitfragen über temporalen KGs; Evaluationsmuster: Frage mit Zeitanker, Antwort nur aus dem gültigen Zeitfenster. Ein Retrieval-Paper, das Stichtagsfragen gegen Dense-Retrieval benchmarkt, fehlt. | 2501.13956, 2406.14191 | mittel | M |
| G4 | **bestätigt** (Abstention ist messbar, aber schwach kalibriert) | LongMemEval enthält Abstention als eigene Fähigkeitskategorie — d. h. das Benchmark liefert euch den 20-%-Anteil praktisch mit. Self-RAG trainiert ein Reflexions-Token, das Retrieval und Generierung bedingt; CRAG ergänzt einen Retrieval-Evaluator mit Korrekturpfad. Aktuelle Arbeit zeigt aber, dass Confidence-Signale bei reasoning-intensiven Queries irreführend sind („Magnitude Mirage“). Score-Schwellen allein sind daher nicht ausreichend; QPP-Features nötig. | 2410.10813, 2310.11511, 2401.15884, 2609.15578 | hoch | M |
| G5 | **ungeklärt** | Kein Paper misst nDCG-Gewinn durch Near-Duplicate-Deduplizierung in Enterprise-Korpora. Belegt ist nur die Existenz des Problems (fast identische Klauseln) und die Emissionsseite (Vec2Text/Geistervektoren, siehe I2). MinHash/SimHash sind Prä-2020-Standard, nicht arXiv-verifiziert. | 2606.18497 | mittel | M |

### H. Storage-Engine, Konsistenz und Absturzsicherheit

| Frage | Antwort | Kernevidenz mit Zahlen | Quellen | Übertragbarkeit | Aufwand |
|---|---|---|---|---|---|
| H1 | **bestätigt** | „Unix Tools and the FITO Category Mistake“ beweist formal, dass kein syscall-basiertes Persistenz-Primitiv eine Commit-Grenze unter Fehler definieren kann, weil der Rückgabewert mit mehreren materiell verschiedenen Persistenzzuständen konsistent ist — über ext4-Journaling, Delayed Allocation, fsync-Fehlersemantik und NVMe-Flush/FUA. Praktische Pflichten: Daten-fsync vor rename, rename, dann **Verzeichnis-fsync**; fsync-Fehler muss den Prozess in Fail-Stop zwingen (nicht retryen). Für APFS zeigt eine aktuelle Arbeit, dass Crash-konsistente Checkpoints eigene Protokolle brauchen. NTFS: Rename ist metadata-journaled, aber Flush-Semantik weicht ab — nicht durch Paper abgedeckt. | 2603.01384, 2511.18323 | hoch | M |
| H2 | **ungeklärt** (Praxis etabliert, Literatur dünn) | Kein Paper formalisiert „abgeschnittenes Ende vs. Korruption in der Mitte“ für WAL-Formate. Etabliert ist nur das Muster: Längenfeld + CRC pro Frame, Sync-Marker pro Batch; ein Frame, der am Dateiende unvollständig ist, gilt als Torn Tail, ein CRC-Fehler mit gültiger Länge in der Mitte als Korruption. Eure dreistufige Klassifikation (Torn/Ambiguous/Corrupt) ist damit konservativer als die Literatur, nicht durch sie gedeckt. CrashMonkey belegt immerhin, dass bounded black-box Crash-Testing solche Fälle systematisch findet. | 1810.02904, 2603.01384 | hoch | M |
| H3 | **bestätigt** (gemeinsame Sichtbarkeitszeitachse ist lehrbuchkonform) | Manu betreibt einen cloud-nativen Vektor-DB-Manager mit Snapshot-Isolation und gemeinsamem Log-StreAm für alle Index-Typen (Vektor, Skalar, Volltext) — genau das Argument „eine Sequenz, viele Indizes“. Eure `ins_seq`/`ret_seq`-Sichtbarkeitstabelle ist die kompakte Variante davon. Eine Formalisierung über mehrere Indizes hinweg liefert Manu implizit, nicht als Theorem. | 2206.13843 | hoch | S |
| H4 | **bestätigt** (Key-Value-Separation ist der stärkste Hebel) | BVLSM trennt Values schon beim WAL-Schreiben (WAL-Time Key-Value Separation) und senkt damit Write-Amplification und Compaction-Last. Für Range-Scans ist der Flaschenhals die Zahl der SSTs und die Block-Cache-Trefferquote, nicht der Baum selbst. REMIX/SuRF/GRF (nicht arXiv) adressieren Succinct-Range-Filter; ohne sie bleibt Block-Cache + Prefix-Bloom + KV-Separation. | 2506.04678, 2006.04777 | hoch | M |
| H5 | **teilweise bestätigt** → Trigger senken | GLORAN misst: schon **1 %** Range-Deletes im Workload erhöhen die Point-Lookup-Latenz um **30 %**, weil Range-Tombstones bei Lookups mitgeprüft werden müssen. Lethe zeigt, dass Delete-Awareness die Compaction-Policy ändern muss (Tombstone-Anteil je Level). 30 % retirierte Slots als Startpunkt ist damit zu spät; 10–15 % ist literaturkonsistenter. | 2511.06061, 2006.04777 | hoch | S |
| H6 | **ungeklärt** (keine arXiv-Zahlen) | SIEVE (NSDI'24) und S3-FIFO (SOSP'23) sind nicht auf arXiv; ihre Hit-Rate-Vorteile bei kleinen Caches sind dort belegt, hier aber nicht verifizierbar. Für Posting-Caches gilt zusätzlich, dass Zugriffsmuster scannend sind — LRU/SIEVE sind für Scan-Workloads beide suboptimal, CLOCK ist billiger. | — | mittel | S |
| H7 | **bestätigt** | DiaLSM quantifiziert Write-Stalls mit einem Queuing-Modell über die Write-Flush-Compaction-Pipeline und zeigt, dass ein monolithischer LSM Stalls nicht eliminieren kann; internes Sharding bringt bis **2,4×** Durchsatz und **94 %** weniger Stalls gegenüber ADOC und Sub-Compaction. Für euer p99-Ziel heißt das: Admission Control (Token-Bucket auf Flush/Compaction-IO) plus getrennte Shards, nicht nur Rate-Limiting. | 2609.14370, 2508.03565 | hoch | L |
| H8 | **bestätigt** (Konzepte), Rust-Tooling nicht verifiziert | CrashMonkey macht bounded black-box Crash-Testing für Dateisysteme und findet Crash-Konsistenz-Bugs systematisch. FoundationDB-artiges DST ist Industriepraxis ohne Paper. Für Rust-Nebenläufigkeit existieren Loom/Kani/Shuttle — alle nicht arXiv-verifiziert. | 1810.02904 | hoch | M |

### I. Löschen, Privatsphäre und Informationslecks

| Frage | Antwort | Kernevidenz mit Zahlen | Quellen | Übertragbarkeit | Aufwand |
|---|---|---|---|---|---|
| I1 | **bestätigt** (Krypto-Shredding ist bei SSD überlegen) | Auf FTL-Ebene ist physisches Überschreiben nicht garantierbar (Over-Provisioning, Wear-Leveling, TRIM-Timing) — keine arXiv-Arbeit, aber technisch zwingend; NIST SP 800-88 nennt Crypto-Erase als gleichwertig. In LSM-Strukturen überlebt gelöschter Inhalt in alten SSTs und im WAL bis zur Compaction. Euer zweistufiges erase (logisch + physisch) ist damit korrekt, aber SSD-Restrisiko bleibt — genau die Lücke, die per-Objekt-DEKs schließt. | 2606.18497, 2006.04777 | hoch | M |
| I2 | **bestätigt** | Vec2Text rekonstruiert Text aus Embeddings. Ghost Vectors zeigt an drei HNSW-Implementierungen: soft-gelöschte Vektoren bleiben auf Storage-Ebene lesbar; ohne Domain-Finetuning werden **25,5 %** exakter Personennamen und **46,4 %** geografischer Orte rekonstruiert (ROUGE-L 0,185), Alter und Geschlecht zu **100 %**. Mindernd wirken Quantisierung, Dimensionsreduktion und Distanzmetrik — mit Kosten für die Retrieval-Effektivität. | 2310.06816, 2606.18497, 2402.12784 | hoch | M |
| I3 | **bestätigt** (Post-Filter-Leak ist real und ausnutzbar) | „Plaintext Recovery Against Post-Filtering Access Control“ zeigt, dass Post-Filterung in PostgreSQL (RLS) und Dokumentensicherheit über Timing-Seitenkanäle nicht nur Existenztest, sondern **Rekonstruktion** erlaubt: mit Range-, Prefix- und konjunktiven Prädikaten werden hohentropische Inhalte rekonstruiert. BM25-Statistiken (df, N) leaken zusätzlich Termexistenz — das ist der klassische Inference-Angriff auf Suchindizes. Eure ACL-Bitmaps vor dem Ranking sind die richtige Gegenmaßnahme; die berechnete Statistik über die zugängliche Teilmenge ebenfalls. | 2608.11730 | hoch | M |
| I4 | **ungeklärt** | Keine arXiv-Arbeit vergleicht regelbasierte PII-Erkennung mit Prüfziffern (IBAN mod 97, Luhn, deutsche Steuer-ID) gegen ML für deutsche Texte. Erwartbar: Prüfziffern-Regeln haben near-zero False Positives bei hohem Recall für das exakte Format, ML gewinnt bei Namen/Adressen. Ohne Messung keine Zahl. | — | hoch | S |
| I5 | **bestätigt (frühes Stadium)** | Unfolded Self-Reconstruction LSH adressiert Machine Unlearning direkt in ANN-Strukturen (Hash-basiert). „When Machine Unlearning Meets RAG“ systematisiert Vergessensansätze für RAG inkl. Retrieval-Komponente. Für gelernte Fusiongewichte oder HNSW gibt es kein Verfahren — Rebuild/Rebuild-by-Erase bleibt praktikabel. | 2304.02350, 2410.15267 | mittel | L |

### J. Sicherheit von RAG

| Frage | Antwort | Kernevidenz mit Zahlen | Quellen | Übertragbarkeit | Aufwand |
|---|---|---|---|---|---|
| J1 | **bestätigt** (wirksam, nicht robust) | Spotlighting (Datamarking/Delimiting/Encoding) ist eine robuste Verteidigung gegen indirekte Prompt Injection mit minimalem Schaden für die eigentliche Aufgabe — der Abstract nennt keine ASR-Zahl, die Wirkung ist aber empirisch über mehrere Tasks gezeigt. StruQ trennt Prompt und Daten in zwei Kanäle und trainiert das Modell darauf; SecAlign erreicht über Preference Optimization die erste bekannte deutliche Senkung der Erfolgsrate; die Instruction Hierarchy trainiert Privilegienebenen. Gemeinsame Grenze: alle sind umgehbar, sobald der Angreifer die Verteidigung kennt. | 2403.14720, 2402.06363, 2410.05451, 2404.13208 | hoch | M |
| J2 | **teilweise / ungeklärt für Hybrid** | PoisonedRAG zeigt: wenige injizierte Texte pro Ziel-Frage genügen, um eine gewählte Zielantwort zu erzwingen — die Wissensdatenbank ist eine eigenständige Angriffsfläche. Ob Hybrid (BM25 + Dense) robuster ist als Dense allein, ist **nicht** untersucht; plausibel ja, weil der Angreifer beide Signale gleichzeitig treffen muss, aber ohne Messung. Vec2Text-basierte Korpusvergiftung ist separat belegt. | 2402.07867, 2410.06628 | mittel | M |
| J3 | **ungeklärt** (FPR auf Unternehmenstexten nicht gemessen) | Es gibt Klassifikator-Detektoren (u. a. UniGuardian als vereinheitlichte Verteidigung) und Task-Tampering-Benchmarks, aber keine Arbeit, die Falsch-Positiv-Raten auf echten deutschen Unternehmensdokumenten berichtet. Eure Heuristik `taint: suspicious` ist damit nicht kalibrierbar ohne eigenes Labeling. | 2502.13141, 2512.12583, 2611.07640 | mittel | M |

### K. Evaluation und Messmethodik

| Frage | Antwort | Kernevidenz mit Zahlen | Quellen | Übertragbarkeit | Aufwand |
|---|---|---|---|---|---|
| K1 | **widerlegt** (0,02 mit 50 Queries ist nicht signifikant) | Bei 50 Queries und Streuung der Query-Deltas σ ≈ 0,10–0,15 beträgt der Standardfehler 0,014–0,021 — ein Effekt von 0,02 liegt im Rauschen. Für Power 0,8 auf α = 0,05 sind ~200–440 Queries nötig. Wilcoxon + Benjamini-Hochberg hält Type-I bei Mehrfachvergleichen und hat die höchste Power; Bootstrap ist Alternative ohne Verteilungsannahme. Das Kriterium „+0,02 auf zwei Goldsets“ ist nur haltbar, wenn beide Sets ≥ 200 Queries haben. | 2501.03930 | hoch | S |
| K2 | **teilweise bestätigt** (Varianz dominiert) | Benchmarking von LLM-Relevanzurteilen zeigt systematische Abweichungen zu Menschen; LLMJudge untersucht den Einsatz als Labeler. Auf LoCoMo verschiebt allein der Judge den Score um bis zu 7,2 Punkte und der Answer-Prompt um 9,3 — Übereinstimmung zwischen menschlichen Ratern: Cohens κ = 0,805 bei 92,9 % Übereinstimmung in definiten Vergleichen (LongMemEval-Kontext). Ein spezifischer Bias zugunsten von Dense Retrieval ist nicht belegt; der dokumentierte Bias ist Positions-/Längen-Sensitivität. Deutsch-spezifische Zahlen fehlen. | 2504.12558, 2408.08896, 2611.19199, 2611.30500 | hoch | M |
| K3 | **bestätigt** | Ground Truth muss über die **erlaubte bzw. lebende** Menge berechnet werden, sonst misst man gegen gelöschte/gefilterte Kandidaten. Big-ANN 2023 führte dafür einen eigenen Filtered Track auf YFCC ein und dokumentierte, dass Filter-Selectivity < 1 % der Normalfall ist. Zufallsvektoren sind als Gate ungeeignet, weil LID die Schwierigkeit bestimmt und reale Datensätze wenig divers sind. | 2409.17424, 1907.07387, 2607.00768 | hoch | S |
| K4 | **ungeklärt** (keine methodische Publikation) | Kein arXiv-Paper zu Laptop-Latenzbenchmarking mit thermischem Throttling. Konsens aus Systemarbeiten: feste CPU-Frequenz (oder Frequenz protokollieren), ≥ 30 Wiederholungen, p50/p95/p99 statt Mittelwert, Temperatur logging, kein Swap, Kaltstart separat. Eure Regeln (CV < 15 %, < 85 °C, kein Swap) sind damit plausibel, aber nicht zitierbar. | — | hoch | S |
| K5 | **teilweise bestätigt** | RAGAS definiert referenzfreie Metriken für Context Relevance, Faithfulness und Answer Relevance; ARES trainiert leichte Judge-Modelle auf synthetischen Daten und korrigiert mit Prediction-Powered Inference gegen wenige menschliche Labels. Context Relevance korreliert konstruktionsbedingt mit Retrieval-Metriken; Faithfulness korreliert eher mit Generierung. Eine publizierte Korrelationsmatrix „RAGAS vs. nDCG“ gibt es nicht. | 2309.15217, 2311.09476 | hoch | M |

### 2.1 Nachtrag: Ergebnisse der zweiten Suchrunde

Die erste Runde hatte A4, A5 und B7 als „ungeklärt“ geführt. Eine zweite Runde mit anderer Terminologie (u. a. „adaptive fusion“, „overlap-conditioned“, „single file“, „index load time“, „page cache“) hat alle drei geschlossen. Die Tabelle oben ist bereits aktualisiert; hier die Delta-Übersicht.

| Frage | Status vorher | Status jetzt | Entscheidende neue Quelle | Folge für das System |
|---|---|---|---|---|
| A4 | ungeklärt | **bestätigt**, zwei Varianten | DAT (2503.23013), Difficulty-Gated Fusion (2608.08940) | LLM-Variante zu teuer; 8-dim-QPP-Gate mit ~1.000 Parametern ist CPU-tauglich und wird als Option aufgenommen |
| A5 | ungeklärt | **ändern auf X** | XViewRank (2610.20122) | additiver Konsens-Bonus wird gestrichen; Overlap geht als Feature in den Fusion-Scorer |
| B7 | ungeklärt | **bestätigt** (Architektur), Zahl offen | AiSAQ (2404.06004), MonaVec (2606.19458), CoWalk (2610.38404) | mmap-Snapshot ohne Deserialisierung bleibt; Erwartung an Page-Cache-Gewinn wird gesenkt |

Zusätzlich wurde A1 durch „The Fusion Tax“ (2610.30612) quantifiziert: Der Hybrid-Verlust auf einzelnen Queries ist messbar und systematisch, nicht zufällig.

---

## 3. Vertiefung je Themenblock

### A. Rangfusion: warum RRF hier verliert

Die Industrie defaultet auf RRF, weil es normierungsfrei und robust ist. Bruch et al. (2210.11934) zeigen die Grenze: RRF nutzt ausschließlich Ränge und verwirft damit die Score-Information. Wenn ein Signal deutlich stärker ist als das andere — bei euch Dense mit 87,5 % gegen Hybrid mit 81,2 % Recall@1 —, dann zieht RRF den starken Retriever auf das Niveau des schwachen. Die konvexe Kombination normalisierter Scores tut das nicht, weil sie das relative Score-Niveau erhält. Zwei weitere Befunde sind für euch unmittelbar relevant: CC-Lernen ist **agnostisch gegenüber der Normalisierungswahl** (ihr müsst also nicht min-max vs. z-score optimieren) und **sample-efficient** (ein Parameter). Der Widerspruch zur Praxis ist auflösbar: RRF ist die richtige Wahl, wenn man *keine* Labels hat und die Retriever vergleichbar stark sind. Sobald ein Goldset existiert — und eures existiert —, ist CC die bessere Wahl.

Die zweite Suchrunde liefert die fehlende Quantifizierung des Grundproblems. „The Fusion Tax“ (2610.30612) misst über sieben BEIR-Korpora, fünf Dense-Encoder (22M–596M), BM25 und SPLADE: Selbst die beste Fusionsmethode — dense-weighted score interpolation — platziert auf **13–48 %** der Queries das relevante Dokument unter die bessere der beiden Einzelkomponenten und auf **8–21 %** unter den allein schon brauchbaren Dense-Retriever. Aggregiert gewinnt sie auf jedem Korpus, aber unter loss-averse-Bewertung verliert sie auf sechs von sieben Korpora. Das ist die präziseste verfügbare Erklärung dafür, dass euer Hybrid auf 16 Queries schlechter liegt als Dense: Der Verlust ist kein Implementierungsfehler, sondern eine Verteilungseigenschaft der Fusion.

Query-adaptive Fusion ist damit auch keine Spekulation mehr, sondern hat zwei belegte Preisklassen. DAT (2503.23013) lässt ein LLM die Wirksamkeit der Top-1-Treffer beider Retriever bewerten und daraus α **pro Query** kalibrieren; es schlägt feste Gewichte signifikant über alle Metriken, kostet aber einen LLM-Aufruf je Query — auf eurer CPU unbezahlbar. Der bezahlbare Weg ist Difficulty-Gated Fusion (2608.08940): Aus jeder Rangliste wird eine **8-dimensionale QPP-Signatur** gelesen (Softmax-Entropie, Score-Gaps, Dispersion), ein Gate mit **~1.000 Parametern** bildet sie auf per-Query-View-Gewichte ab. Das Verfahren verbessert alle sechs getesteten Retriever von BERT bis 7B-Decoder, mit den größten Gewinnen bei den schwächeren Backbones, und braucht zur Inferenzzeit keine Labels. Ergänzend zeigt eine QPP-Arbeit, dass QPP-Verteilungen als Priors in gewichteter Fusion **über 4,5 %** gegenüber ungewichteter Fusion bringen (2601.17339).

Beim Konsens-Signal ist die zweite Runde ebenfalls eindeutig. XViewRank (2610.20122) behandelt Overlap nicht als Bonus, sondern als **Kontext**: drei normalisierte BM25-Scores plus drei query-level Overlaps zwischen den Ergebnislisten gehen in einen kleinen nichtlinearen Scorer. Das schlägt RRF auf TREC DL19/20 numerisch in nDCG@10 und MAP, mit signifikantem MAP-Gewinn auf DL19 — und der Vorteil ist am größten, wenn die Listen **schlecht übereinstimmen**, also genau dort, wo ein statischer Konsens-Bonus falsch gewichten würde. Auf DL20 ist der Effekt schwächer, was die Autoren selbst als Grenze benennen. Ein weiterer Befund dämpft die Erwartung: Sobald ein starker Cross-Encoder-Reranker im Pipeline ist, liefern von acht Retrieval-Enhancements nur Query-Expansion und SSCC verlässliche Gewinne; Rangfusion gehört nicht dazu (2606.28367).

Grenzen der Evidenz: Die Studie nutzt englische Benchmark-Sets, BM25 als lexikalisches Signal und einen einzelnen Dense-Retriever. Kandidatenpools von 50–200 und deutsche Komposita sind nicht untersucht. Die Übertragung auf euer Setting ist plausibel, aber nicht direkt gemessen.

### B. Vektorindex: drei Schulen beim Löschen

Die Literatur hat sich beim Delete-Problem in drei Lager gespalten. **Repair-basiert:** MERIT (2607.29173) repariert lokal über Out- und In-Neighbors und einen k_r-MST; MN-RU (2407.07871) adressiert explizit das „unreachable points phenomenon“, das nach Massen-Deletes entsteht. **Streaming-basiert:** FreshDiskANN (2105.09613) nimmt Updates in Echtzeit auf und konsolidiert periodisch. **Rebuild-basiert:** der Industriestandard, den SPFresh (2410.14452) durch In-Place-Rebalancing ersetzt.

Der Widerspruch liegt in der Behauptung „Updates ohne Search-Degradation“. FreshDiskANN behauptet das für Milliardenpunkte; MN-RU zeigt, dass genau das bei HNSW nicht gilt, sobald Knoten unerreichbar werden. MERIT wiederum argumentiert, dass graphweite Wartung den Onlinebetrieb unterbricht. Auflösung: Der Grad der Degradation hängt davon ab, ob Delete-Operationen die Kantenstruktur reparieren oder nur markieren. Euer 0,436-Recall nach 50 % Löschung ist das Signatur-Symptom von „nur markieren“.

Bei der Quantisierung ist die Lage klarer. RaBitQ (2405.12497) liefert einen theoretischen Fehlerbund und schlägt PQ im Accuracy-Efficiency-Trade-off bei 32× Kompression. Extended RaBitQ (2409.09913) entfernt die Einschränkung „nur hohe Kompression“ und ist asymptotisch optimal — damit ist die frühere Dichotomie „PQ für mittlere Raten, RaBitQ für 1 bit“ obsolet. Für euch bleibt SQ8 bei 8 bit/d die naheliegende Wahl; RaBitQ ist eine Grobstufe für Kaltstart und RSS, kein Ersatz.

Für den Kaltstart ist die Evidenz inzwischen ausreichend, um die Architektur zu rechtfertigen, auch wenn die exakte 100k-Zahl fehlt. AiSAQ (2404.06004) legt den komprimierten Index vollständig auf SSD, hält im Query-Betrieb **~10 MB** RAM bei Milliarden Vektoren und senkt die Index-Ladezeit für den Query-Betrieb so weit, dass sich Milliarden-Indizes schnell umschalten lassen. MonaVec (2606.19458) geht denselben Weg für Edge-Geräte: eine einzige `.mvec`-Datei, kein Trainingspass, kein Server — und erreicht mit 4-bit-BruteForce **0,960 Recall@10 bei 27 MB** für 45k × 1024 d. RAGdb (2602.22217) zeigt die Machbarkeit auf Laptop-CPU (i7-1165G7) mit einem SQLite-Container und hybridem Scoring. Der wichtige Dämpfer kommt aus der Page-Cache-Messung: Ein über einen Query-Batch geteilter Cache spart **31–67 %** der I/Os, beschleunigt single-thread aber nur um **1,1–1,2×**, weil die Restzeit in der Distanzberechnung liegt (2610.38404). Für euch heißt das: mmap ohne Deserialisierung ist richtig, aber der Gewinn kommt aus weniger Seitenfehlern beim Start, nicht aus Page-Cache-Wiederverwendung im Betrieb.

Grenzen: Alle genannten Systeme messen auf Servern oder GPUs mit SIFT/GIST/Deep/OpenAI-Embeddings. Keine Arbeit misst HNSW gegen Flat-SQ8 auf 4 Kernen mit 8 GB RAM. Die 20.000-Schwelle ist damit eine Ingenieurshypothese, die ihr selbst kalibrieren müsst.

### C. Gefilterte Suche: Selektivität ist nur die halbe Wahrheit

ACORN (2403.04871) hat den Begriff der prädikat-agnostischen Suche geprägt: ein Graph ohne Metadaten, Traversierung über Prädikat-Subgraphen mit 2-Hop-Brücken. RACORN (2607.00768) liefert die schärfste Kritik und die präzisesten Zahlen: ACORN-1 zieht Kandidaten nur aus passenden Nachbarn, und unter 1 % Selektivität kollabiert der Recall; HNSW mit Post-Filter braucht ~ef/σ Expansionszyklen. RACORN-1 ergänzt einen Adaptive Search Fallback, bei dem scheiternde Knoten als Brücken in die Kandidatenqueue kommen (ohne in die Ergebnisqueue), und erreicht 0,95 Recall ab 3 % abwärts.

VADER (2609.38053) fügt die Dimension hinzu, die euer Planmodell nicht hat: **Korrelation** zwischen Filter und Vektorraum. Zwei Prädikate mit identischer Selektivität können völlig unterschiedliche Suchkosten haben, je nachdem ob die erlaubte Menge semantisch geclustert ist. Genau das ist euer Fall — ACL-Labels korrelieren mit Dokumenttyp und damit mit Semantik.

Der Widerspruch zwischen ACORN („performant, prädikat-agnostisch“) und RACORN („bricht unter 1 % zusammen“) löst sich über die ACORN-Variante: ACORN-γ nutzt Index-Expansion und funktioniert, ACORN-1 nicht. Euer Ist-Stand nutzt ACORN mit 2-Hop-Brücken — also faktisch ACORN-1 — und fällt bei 1 % Selektivität auf exakten Scan zurück. Das erklärt die 809 µs.

Grenzen: Benchmarks sind YFCC/LAION (Bildembeddings) und Big-ANN-Filtertrack. Textmetadaten mit ACL-Bitmaps sind nicht untersucht; die Selektivitätsverteilung in Unternehmen ist anders (viele Dokumente, wenige Labels).

### D. Deutsche Sprache: die größte Evidenzlücke

Das ist der Block mit der schwächsten Literaturlage, und das ist selbst ein Befund. Für Englisch ist die Kette BM25 → SPLADE → Cross-Encoder sauber vermessen: SPLADE-v3 (2403.06789) erreicht > 40 MRR@10 auf MS MARCO und +2 % out-of-domain auf BEIR, statistisch signifikant über BM25 und SPLADE++. Für Deutsch existieren Benchmarks (GermanQuAD mit 13.722 QA-Paaren, GermanDPR, MIRACL mit 18 Sprachen, mMARCO, MTEB), aber keine Arbeit, die Decompounding, Feldgewichte oder Tokenisierungseffizienz im deutschen BM25 quantifiziert.

Was belegt ist: Decompounding ist ein gelöstes NLP-Problem, nicht ein gelöstes IR-Problem. CompoundPiece (2305.14214) zeigt über 255k Wörter in 56 Sprachen, dass LLMs Komposita schlecht zerlegen, besonders bei ungünstiger Subword-Tokenisierung; ein dediziertes neuronales Verfahren für Deutsch schlägt den SOTA um ~5 % (2003.09606) — das ist Splitting-Genauigkeit, kein nDCG. Die verbreitete Praxis „ganzes Wort plus Bestandteile indexieren“ ist plausibel, aber unbelegt.

Für Dense Retrieval gilt die Gegenhypothese: Zerlegte Komposita zerstören die morphologische Einheit, die mehrsprachige Embedder gelernt haben. BGE-M3 (2402.03216) verarbeitet 100+ Sprachen und 8192 Tokens; es gibt keinen Hinweis, dass es deutsche Komposita schlechter behandelt als zerlegte Formen. Das ist eine Hypothese, keine Messung.

### E. Chunking: Struktur schlägt Semantik, und der LLM-Kontext verliert

Die stärkste Konvergenz im gesamten Bericht. Drei unabhängige 2024–2026-Arbeiten kommen zum selben Ergebnis: Semantisches Chunking rechtfertigt seine Kosten nicht (2410.13070); strukturorientiertes Chunking gewinnt bei Enterprise-Dokumenten und ist billiger (2603.24556); bei deutschem Gesetzesrecht erzielen Abschnitts- und Unterabschnitts-Chunks die höchste Recall, während contextual chunking, RAPTOR und Lumber **darunter** liegen und teurer sind (2605.19806).

Der Widerspruch zur populären „Contextual Retrieval“-Empfehlung ist damit aufgelöst — jedenfalls für strukturierte Dokumente: Wenn die Struktur den Kontext bereits trägt (Paragraph, Absatz, Überschriftenpfad), fügt ein LLM-generierter Kontext wenig hinzu und kostet einen LLM-Aufruf pro Chunk. Für unstrukturierte Texte (E-Mails, Protokolle) kann das anders aussehen; dafür fehlt die Messung.

Beim Packing ist die Lage eindeutig: Prefix-Cache-Wiederverwendung ist der größte Latenzhebel (TurboRAG 9,4× TTFT), und sie erfordert stabile Ordnung. `EdgesFirst` gegen „Lost in the Middle“ konkurriert direkt mit `StableFirst` gegen Cache-Hits. Die Literatur stützt beides einzeln, aber nicht gegeneinander — diese Abwägung ist ungemessen.

### F. Graph: der Vorteil ist real, aber eng

GraphRAG (2404.16130) löst ein Problem, das Dense-Retrieval prinzipiell nicht löst: globale Fragen über ein ganzes Korpus („Welche Themen dominieren?“) sind Query-Focused Summarization, keine Retrieval-Aufgabe. Dafür ist der Index gedacht, und dafür ist er belegt. HippoRAG (2405.14831) zeigt bis zu 20 % Verbesserung auf Multi-Hop-QA; HippoRAG 2 (2502.14802) repariert die Schwäche des Vorgängers bei einfachen Faktenfragen.

Die kritische Gegenstimme ist stark: Eine unabhängige Re-Evaluation mit unbiased Question-Generation und unbiased LLM-Judging findet, dass die Gewinne von drei repräsentativen GraphRAG-Methoden **deutlich moderater** ausfallen als berichtet (2506.06331); eine zweite systematische Studie kommt zu verwandten Ergebnissen (2502.11371). Der Widerspruch ist methodisch erklärbar: GraphRAG-Evaluationen litten unter unrelatierten Fragen und Bewertungsbias.

Konsequenz für euch: Graph standardmäßig aus ist richtig. Die +0,02-Regel wird bei deutschen Vertragsdokumenten mit überwiegend lokalen Faktenfragen vermutlich nie greifen; bei Multi-Hop-Fragen über Anlagen und Querverweise könnte sie greifen. Das ist die einzige Stelle, an der sich ein Graph lohnt.

### G. Gedächtnis: euer LoCoMo-Ergebnis ist ein Unit-Bug, kein Retrieval-Problem

Die Zahlen sind eindeutig. LoCoMo besteht aus Konversationen mit 300 Turns, ~9k Tokens und bis zu 35 Sessions; die Fragen aggregieren typischerweise über Sessions (2402.17753). LongMemEval hat 500 Fragen über fünf Fähigkeiten inklusive Abstention (2410.10813). Wenn euer Recall@5 auf LoCoMo 0,0045 beträgt, während LongMemEval-Accuracy 0,786 erreicht, dann werden auf LoCoMo mit hoher Wahrscheinlichkeit Turn-Chunks gegen Fragen gematcht, deren Evidenz über eine Session verteilt ist — oder die Gold-Evidenz liegt als Session-ID vor und euer Index kennt nur Chunks.

Zwei 2026er Arbeiten stützen die Einordnung: Judge-Wahl verschiebt LoCoMo-Scores um bis zu 7,2 Punkte, Answer-Prompt um 9,3 (2611.19199); und ein kalibrierter BM25-Filter änderte über 75 LongMemEval-Fragen genau **einen** Prompt und sparte 0,096 % Input-Tokens (2611.30500). Das heißt: Retrieval-Verbesserungen sind in diesen Endmetriken oft unsichtbar. Eine Recall-Messung auf LoCoMo ist nur sinnvoll, wenn die Unit (Turn/Session/Fakt) explizit definiert und die Gold-Evidenz auf derselben Unit liegt.

Bei der Aktualität ist die Literatur geschlossen: explizites Invalidieren mit Bi-Temporalität (Zep/Graphiti, 94,8 % vs. 93,4 % DMR) ist Standard, nicht zeitgewichtetes Ranking.

### H. Storage: die stärkste Evidenz, die schwächste Hardware-Übertragbarkeit

Die Crash-Konsistenz-Literatur ist konzeptionell stark: FITO (2603.01384) beweist, dass kein syscall-basiertes Primitiv eine Commit-Grenze unter Fehlern definieren kann; CrashMonkey (1810.02904) zeigt, wie man solche Bugs systematisch findet; APFS-Checkpointing (2511.18323) zeigt, dass moderne Dateisysteme eigene Protokolle brauchen. Praktisch heißt das: fsync auf Datei, rename, fsync auf Verzeichnis — und fsync-Fehler als Fail-Stop, nicht als Retry.

Bei LSM ist die Evidenz quantitativ: GLORAN (2511.06061) misst +30 % Point-Lookup-Latenz bei nur 1 % Range-Deletes; DiaLSM (2609.14370) erreicht 2,4× Durchsatz und 94 % weniger Stalls gegenüber ADOC; BVLSM (2506.04678) zieht Key-Value-Separation in den WAL. Euer 30-%-Compaction-Trigger ist damit zu konservativ.

Die Schwäche: Keine dieser Arbeiten misst ext4 + NVMe auf einem 4-Kern-Notebook mit 8 GB RAM. Die 5,8 ms fsync und die 9,4 µs SST-Punktzugriffe sind eure Zahlen, nicht die der Literatur. Übertragbarkeit ist konzeptionell hoch, quantitativ niedrig.

### I. Löschen: der stärkste Einzelbefund des Berichts

Ghost Vectors (2606.18497) ist die Arbeit, die euer Threat-Model verändern sollte. Sie zeigt an drei HNSW-Implementierungen, dass soft-gelöschte Vektoren auf Storage-Ebene lesbar bleiben, und rekonstruiert ohne Domain-Finetuning **25,5 %** exakter Personennamen, **46,4 %** geografischer Orte und **100 %** von Alters- und Geschlechtsmarkern. Das ist keine theoretische Möglichkeit, sondern eine Messung an realen Datensätzen.

Kombiniert mit Vec2Text (2310.06816) und der Erkenntnis, dass Quantisierung und Dimensionsreduktion die Rekonstruktion erschweren (2402.12784), ergibt sich eine klare Priorität: physisches Überschreiben bei `erase` ist nicht optional, und Krypto-Shredding pro Löscheinheit ist die einzige Methode, die auch SSD-Restrisiken abdeckt. Dass ihr es verworfen habt, ist die riskanteste Entscheidung im gesamten System.

Der Seitenkanal-Befund ist ebenso hart: Post-Filterung in PostgreSQL erlaubt nicht nur Existenztest, sondern Rekonstruktion von Klartext über Range-, Prefix- und konjunktive Prädikate (2608.11730). Eure Pre-Filter-Architektur ist dagegen immun, aber nur solange die BM25-Statistik tatsächlich auf die zugängliche Teilmenge berechnet wird — was ihr bereits tut.

### J. RAG-Sicherheit: Verteidigungen wirken, aber nur gegen bekannte Angriffe

Spotlighting, StruQ, SecAlign und Instruction Hierarchy sind alle empirisch wirksam gegen die jeweils getesteten Angriffe, und alle teilen dieselbe Schwäche: Sie verschieben die Grenze, verschieben sie aber nicht auf null. Wichtig für die Bewertung ist, dass die ASR-Zahlen der Paper nicht vergleichbar sind — unterschiedliche Modelle, Angriffssets und Metriken. Ein belastbarer Vergleich „Spotlighting vs. SecAlign“ existiert nicht.

Für euer Design heißt das: Die zufällige 16-Hex-Marke pro Anfrage ist eine Variante von Datamarking und damit literaturgestützt. Sie ist aber kein Ersatz für die zweite Ebene (Taint-Ausschluss), weil ein Angreifer, der die Marke im Dokument sieht, sie imitieren kann.

### K. Evaluation: euer Goldset ist zu klein für eure eigene Regel

Die Regel „+0,02 auf zwei Goldsets“ ist mit 50 Queries nicht prüfbar. Bei σ ≈ 0,10–0,15 pro Query beträgt der Standardfehler bei N = 50 etwa 0,014–0,021; ein Effekt von 0,02 ist damit nicht von Rauschen zu trennen. Für 80 % Power braucht ihr 200–440 Queries pro Set. Wilcoxon mit Benjamini-Hochberg-Korrektur ist für Mehrfachvergleiche die beste Wahl (2501.03930).

Zusätzlich: LLM-generierte Queries und LLM-Judges sind brauchbar, aber varianzreich. Auf LoCoMo verschiebt allein der Judge den Score um 7,2 Punkte — jede Vergleichsaussage ohne offengelegten Judge ist wertlos (2611.19199). Für euer deutsches Set heißt das: Judge fixieren, Prompt fixieren, einen menschlich bewerteten Anker von ≥ 100 Urteilen halten.

---

## 4. Experimentplan

A4, A5 und B7 sind nach der zweiten Suchrunde nicht mehr offen; sie bleiben als Validierung auf dem deutschen Korpus im Plan, weil die Belege aus englischen Benchmarks stammen.

Jedes Experiment ist so geschnitten, dass es auf der Referenzhardware in ≤ 1 Tag läuft. Abbruchkriterium = Bedingung, unter der die Änderung **nicht** übernommen wird.

| Frage | Hypothese | Datensatz | Metrik | Abbruchkriterium | Erwartete Effektgröße |
|---|---|---|---|---|---|
| A4 | Ein 8-dim-QPP-Gate (Entropie, Score-Gap, Dispersion) schlägt global kalibrierte CC um ≥ 0,01 nDCG, ohne > 100 µs Overhead | Deutsches Goldset, 300 Queries, 2 Retriever | nDCG@10, p50/p99-Latenz | Kein Gewinn > 0,01 oder Latenz > 100 µs | +0,01 bis +0,03; Latenz +20–60 µs |
| A5 | Overlap-als-Kontext (3 Overlap-Features im Scorer) schlägt sowohl CC allein als auch additiven Bonus | dasselbe Set, zusätzlich 100 Queries mit niedriger Listenübereinstimmung | nDCG@10, MAP | Kein Gewinn > 0,01 gegenüber CC | +0,01 bis +0,02, am größten bei geringer Übereinstimmung |
| B7 | mmap-Snapshot ohne Deserialisierung erreicht < 1 s bis zur ersten Antwort bei 100k, und Deserialisierung ist ≥ 3× langsamer | 100k × 384, HNSW M=32, kalter Page-Cache (vm.drop_caches) | Zeit bis erste Antwort, Major Faults, RSS | > 1,5 s oder kein Unterschied zu Deserialisierung | mmap 200–600 ms, Deserialisierung 1,5–4 s |
| B8 | Rebuild lohnt ab < 50 % lebenden Knoten | 100k, Löschserien 10–70 % | Recall@10 pro Query-Kosten | Recall < 0,93 bei 2× Rebuild-Kosten | Break-even bei 40–55 % |
| D1 | Decompounding bringt < 0,02 nDCG, ganzes Wort zusätzlich ist Pflicht | 500 Komposita-Goldset, deutsche Verträge | nDCG@10, Recall@20 | < 0,02 | +0,005 bis +0,02 |
| D2 | Zerlegte Komposita im Embedding-Text schaden | 2k Vertragschunks, nomic + Qwen3 | nDCG@10 | Verschlechterung > 0,01 | −0,01 bis −0,03 |
| D3 | k1 = 1,2 / b = 0,75 ist nahezu optimal für 60–450 Wörter | deutsches Goldset, Grid 0,6–2,0 × 0,3–0,9 | nDCG@10 | Kein Gewinn > 0,01 gegenüber Default | max. +0,01 |
| D6 | exakter ID-Kanal bringt > 0,05 Recall auf ID-Queries | 200 Queries mit Aktenzeichen/IBAN/§ | Recall@10 auf ID-Subset | < 0,02 | +0,05 bis +0,15 |
| E3 | Late Chunking ist auf CPU zu teuer | 100 Dokumente à 8k Tokens | s/Dokument, nDCG@10 | > 10 s/Dokument | 30–90 s/Dokument → verworfen |
| E8 | 3,0 Zeichen/Token statt 3,6 | 1.000 deutsche Absätze, Llama-3/Qwen-Tokenizer | mittlerer Fehler der Token-Schätzung | Fehler > 5 % | 3,6 unterschätzt um 10–20 % |
| F3 | w_graph = 0,1 statt 0,35 bei aktivem Graph | 100 Multi-Hop-Queries mit Querverweisen | nDCG@10 | Kein Gewinn > 0,02 | +0,00 bis +0,03 |
| G5 | Dedup bringt < 0,02 nDCG, senkt aber Indexgröße 10–30 % | Korpus mit Klauselversionen | nDCG@10, Indexgröße | < 0,02 | 0,00 nDCG, −15 % Größe |
| H2 | Torn/Ambiguous/Corrupt-Trennung ist mit Länge+CRC ausreichend | 10.000 injizierte Truncation-/Flip-Fälle | Erkennungsrate, False-Quarantine | > 1 % Fehlklassifikation | 99 %+ bei Mid-File-Flip |
| H6 | SIEVE schlägt LRU bei Posting-Cache nicht | Zugriffs-Trace aus 1.000 Queries | Hit-Rate bei 64–512 MB | < 5 % Hit-Rate-Gewinn | 0–3 % |
| I4 | Regex + Prüfziffer schlägt ML bei IBAN/Steuer-ID | 5.000 deutsche Dokumente, handgelabelt | Precision/Recall je Entitätstyp | Precision < 0,95 bei IBAN | Regex 0,98/0,99 vs. ML 0,90/0,95 |
| J3 | Klassifikator-Detektor hat > 5 % FPR auf Unternehmenstexten | 2.000 legitime Chunks + 200 Injektionen | FPR, Recall | FPR > 5 % | FPR 3–15 % |
| K4 | Messregeln halten CV < 15 % auf der Referenz-CPU | 30 Wiederholungen × 5 Lastzustände | CV, p99-Drift, Temperatur | CV > 15 % | CV 8–20 % |

---

---

## 5. Literaturverzeichnis

Alle IDs am 8. Dezember 2026 gegen die arXiv-API verifiziert (Titel, Erstautor, Jahr). Venue nur angegeben, wenn von arXiv als `journal_ref` geführt; sonst „n. v.“ (nicht verifiziert). Code-Repositories nur dort genannt, wo sie im Paper selbst angegeben sind.

### A. Rangfusion und Kalibrierung

- Sebastian Bruch et al. (2022). *An Analysis of Fusion Functions for Hybrid Retrieval*. arXiv:2210.11934. [arxiv.org/abs/2210.11934](https://arxiv.org/abs/2210.11934). Venue: n. v.
- Aaditya Chauhan & Co-Autor (2026). *The Fusion Tax: A Diagnostic Analysis of When Hybrid Retrieval Hurts*. arXiv:2610.30612. [arxiv.org/abs/2610.30612](https://arxiv.org/abs/2610.30612). Venue: IEEE Access, vol. 14, pp. 159620-159637, 2026.
- Hsin-Ling Hsu et al. (2025). *DAT: Dynamic Alpha Tuning for Hybrid Retrieval in Retrieval-Augmented Generation*. arXiv:2503.23013. [arxiv.org/abs/2503.23013](https://arxiv.org/abs/2503.23013). Venue: n. v.
- Jamie Holdcroft et al. (2026). *Difficulty-Gated Fusion of Reasoning Views for Temporal Retrieval*. arXiv:2608.08940. [arxiv.org/abs/2608.08940](https://arxiv.org/abs/2608.08940). Venue: n. v.
- Payel Santra et al. (2026). *Beyond Correlations: A Downstream Evaluation Framework for Query Performance Prediction*. arXiv:2601.17339. [arxiv.org/abs/2601.17339](https://arxiv.org/abs/2601.17339). Venue: n. v.
- Xinxuan Lv et al. (2026). *XViewRank: Overlap-Conditioned Score Fusion for LLM-Augmented Sparse Retrieval*. arXiv:2610.20122. [arxiv.org/abs/2610.20122](https://arxiv.org/abs/2610.20122). Venue: n. v.
- Sadanand Singh et al. (2026). *Beyond the Reranker: Do RAG Retrieval Enhancements Help Once a Strong Reranker Is Present?*. arXiv:2606.28367. [arxiv.org/abs/2606.28367](https://arxiv.org/abs/2606.28367). Venue: n. v.
- J. Hermosillo-Valadez et al. (2022). *Exploiting Hierarchical Dependence Structures for Unsupervised Rank Fusion in Information Retrieval*. arXiv:2208.05574. [arxiv.org/abs/2208.05574](https://arxiv.org/abs/2208.05574). Venue: Journal of Intelligent Information Systems 2022.
- Arjun Rao et al. (2025). *Rethinking Hybrid Retrieval: When Small Embeddings and LLM Re-ranking Beat Bigger Models*. arXiv:2506.00049. [arxiv.org/abs/2506.00049](https://arxiv.org/abs/2506.00049). Venue: n. v.

### B. Vektorindex, Quantisierung, Löschen

- Yu. A. Malkov & Co-Autor (2016). *Efficient and robust approximate nearest neighbor search using Hierarchical Navigable Small World graphs*. arXiv:1603.09320. [arxiv.org/abs/1603.09320](https://arxiv.org/abs/1603.09320). Venue: n. v. Code: [https://github.com/nmslib/hnswlib](https://github.com/nmslib/hnswlib).
- Martin Aumüller et al. (2018). *ANN-Benchmarks: A Benchmarking Tool for Approximate Nearest Neighbor Algorithms*. arXiv:1807.05614. [arxiv.org/abs/1807.05614](https://arxiv.org/abs/1807.05614). Venue: n. v. Code: [https://github.com/erikbern/ann-benchmarks](https://github.com/erikbern/ann-benchmarks).
- Aditi Singh et al. (2021). *FreshDiskANN: A Fast and Accurate Graph-Based ANN Index for Streaming Similarity Search*. arXiv:2105.09613. [arxiv.org/abs/2105.09613](https://arxiv.org/abs/2105.09613). Venue: n. v. Code: [https://github.com/microsoft/DiskANN](https://github.com/microsoft/DiskANN).
- Jianyang Gao & Co-Autor (2024). *RaBitQ: Quantizing High-Dimensional Vectors with a Theoretical Error Bound for Approximate Nearest Neighbor Search*. arXiv:2405.12497. [arxiv.org/abs/2405.12497](https://arxiv.org/abs/2405.12497). Venue: n. v. Code: [https://github.com/gaoj0017/RaBitQ](https://github.com/gaoj0017/RaBitQ).
- Jianyang Gao et al. (2024). *Practical and Asymptotically Optimal Quantization of High-Dimensional Vectors in Euclidean Space for Approximate Nearest Neighbor Search*. arXiv:2409.09913. [arxiv.org/abs/2409.09913](https://arxiv.org/abs/2409.09913). Venue: n. v.
- Dingheng Mo et al. (2025). *LSM-Vec: A Memory-Efficient Disk-Based System for Large-Scale Dynamic Vector Search*. arXiv:2505.17152. [arxiv.org/abs/2505.17152](https://arxiv.org/abs/2505.17152). Venue: n. v.
- Yuming Xu et al. (2024). *SPFresh: Incremental In-Place Update for Billion-Scale Vector Search*. arXiv:2410.14452. [arxiv.org/abs/2410.14452](https://arxiv.org/abs/2410.14452). Venue: n. v.
- Zekai Wu et al. (2026). *MERIT: Efficient In-Place Deletion for Dynamic Graph-Based Approximate Nearest Neighbor Indexes*. arXiv:2607.29173. [arxiv.org/abs/2607.29173](https://arxiv.org/abs/2607.29173). Venue: n. v.
- Wentao Xiao et al. (2024). *Enhancing HNSW Index for Real-Time Updates: Addressing Unreachable Points and Performance Degradation*. arXiv:2407.07871. [arxiv.org/abs/2407.07871](https://arxiv.org/abs/2407.07871). Venue: n. v.
- Chandranil Chakraborttii et al. (2026). *Ghost Vectors: Soft-Deleted Embeddings Remain Reconstructible in HNSW Vector Databases*. arXiv:2606.18497. [arxiv.org/abs/2606.18497](https://arxiv.org/abs/2606.18497). Venue: n. v.
- Rentong Guo et al. (2022). *Manu: A Cloud Native Vector Database Management System*. arXiv:2206.13843. [arxiv.org/abs/2206.13843](https://arxiv.org/abs/2206.13843). Venue: n. v.
- Aditya Kusupati et al. (2022). *Matryoshka Representation Learning*. arXiv:2205.13147. [arxiv.org/abs/2205.13147](https://arxiv.org/abs/2205.13147). Venue: n. v. Code: [https://github.com/RAIVNLab/MRL](https://github.com/RAIVNLab/MRL).
- Shuai Wang et al. (2024). *2D Matryoshka Training for Information Retrieval*. arXiv:2411.17299. [arxiv.org/abs/2411.17299](https://arxiv.org/abs/2411.17299). Venue: n. v.
- Harsha Vardhan Simhadri et al. (2024). *Results of the Big ANN: NeurIPS'23 competition*. arXiv:2409.17424. [arxiv.org/abs/2409.17424](https://arxiv.org/abs/2409.17424). Venue: n. v. Code: [https://github.com/harsha-simhadri/big-ann-benchmarks](https://github.com/harsha-simhadri/big-ann-benchmarks).
- Kento Tatsuno et al. (2024). *AiSAQ: All-in-Storage ANNS with Product Quantization for DRAM-free Information Retrieval*. arXiv:2404.06004. [arxiv.org/abs/2404.06004](https://arxiv.org/abs/2404.06004). Venue: n. v.
- Oğuzhan Yenen (2026). *MonaVec: A Training-Free Embedded Vector Search Kernel for Edge and Offline AI Systems*. arXiv:2606.19458. [arxiv.org/abs/2606.19458](https://arxiv.org/abs/2606.19458). Venue: n. v.
- Ahmed Bin Khalid (2025). *RAGdb: A Zero-Dependency, Embeddable Architecture for Multimodal Retrieval-Augmented Generation on the Edge*. arXiv:2602.22217. [arxiv.org/abs/2602.22217](https://arxiv.org/abs/2602.22217). Venue: n. v.
- Qiao Liang et al. (2026). *CoWalk: Cooperative Walks for Agentic Batch Queries on Disk-Resident Graphs*. arXiv:2610.38404. [arxiv.org/abs/2610.38404](https://arxiv.org/abs/2610.38404). Venue: n. v.

### C. Gefilterte Vektorsuche

- Liana Patel et al. (2024). *ACORN: Performant and Predicate-Agnostic Search Over Vector Embeddings and Structured Data*. arXiv:2403.04871. [arxiv.org/abs/2403.04871](https://arxiv.org/abs/2403.04871). Venue: n. v. Code: [https://github.com/stanford-futuredata/ACORN](https://github.com/stanford-futuredata/ACORN).
- Yoonseok Kim & Co-Autor (2026). *RACORN: Robust Predicate-Agnostic Filtered Vector Search under Extreme Selectivity*. arXiv:2607.00768. [arxiv.org/abs/2607.00768](https://arxiv.org/abs/2607.00768). Venue: n. v.
- Manos Chatzakis et al. (2026). *VADER: Filtered Vector Search with Declarative Recall*. arXiv:2609.38053. [arxiv.org/abs/2609.38053](https://arxiv.org/abs/2609.38053). Venue: n. v.
- Abdullah Al-Mamun et al. (2026). *iFVS: Towards Instance-Optimized Filtered Vector Search*. arXiv:2607.22922. [arxiv.org/abs/2607.22922](https://arxiv.org/abs/2607.22922). Venue: n. v.
- Hao Guo et al. (2026). *PipeANN-Filter: An Efficient Filtered Vector Search System on SSD*. arXiv:2605.17992. [arxiv.org/abs/2605.17992](https://arxiv.org/abs/2605.17992). Venue: n. v.
- Joshua Engels et al. (2024). *Approximate Nearest Neighbor Search with Window Filters*. arXiv:2402.00943. [arxiv.org/abs/2402.00943](https://arxiv.org/abs/2402.00943). Venue: n. v. Code: [https://github.com/joshengels/RangeFiltering](https://github.com/joshengels/RangeFiltering).
- Yuexuan Xu et al. (2024). *iRangeGraph: Improvising Range-dedicated Graphs for Range-filtering Nearest Neighbor Search*. arXiv:2409.02571. [arxiv.org/abs/2409.02571](https://arxiv.org/abs/2409.02571). Venue: n. v.
- Yuanhang Yu et al. (2026). *Efficient Approximate Nearest Neighbor Search under Multi-Attribute Range Filter*. arXiv:2602.15488. [arxiv.org/abs/2602.15488](https://arxiv.org/abs/2602.15488). Venue: n. v.
- Mengzhao Wang et al. (2022). *Navigable Proximity Graph-Driven Native Hybrid Queries with Structured and Unstructured Constraints*. arXiv:2203.13601. [arxiv.org/abs/2203.13601](https://arxiv.org/abs/2203.13601). Venue: n. v.

### D. Lexikalische Suche und deutsche Sprache

- Timo Möller et al. (2021). *GermanQuAD and GermanDPR: Improving Non-English Question Answering and Passage Retrieval*. arXiv:2104.12741. [arxiv.org/abs/2104.12741](https://arxiv.org/abs/2104.12741). Venue: n. v.
- Xinyu Zhang et al. (2022). *Making a MIRACL: Multilingual Information Retrieval Across a Continuum of Languages*. arXiv:2210.09984. [arxiv.org/abs/2210.09984](https://arxiv.org/abs/2210.09984). Venue: n. v.
- Luiz Bonifacio et al. (2021). *mMARCO: A Multilingual Version of the MS MARCO Passage Ranking Dataset*. arXiv:2108.13897. [arxiv.org/abs/2108.13897](https://arxiv.org/abs/2108.13897). Venue: n. v.
- Niklas Muennighoff et al. (2022). *MTEB: Massive Text Embedding Benchmark*. arXiv:2210.07316. [arxiv.org/abs/2210.07316](https://arxiv.org/abs/2210.07316). Venue: n. v. Code: [https://github.com/embeddings-benchmark/mteb](https://github.com/embeddings-benchmark/mteb).
- Carlos Lassance et al. (2024). *SPLADE-v3: New baselines for SPLADE*. arXiv:2403.06789. [arxiv.org/abs/2403.06789](https://arxiv.org/abs/2403.06789). Venue: n. v. Code: [https://github.com/naver/splade](https://github.com/naver/splade).
- Thibault Formal et al. (2022). *From Distillation to Hard Negative Sampling: Making Sparse Neural IR Models More Effective*. arXiv:2205.04733. [arxiv.org/abs/2205.04733](https://arxiv.org/abs/2205.04733). Venue: n. v.
- Jianlv Chen et al. (2024). *M3-Embedding: Multi-Linguality, Multi-Functionality, Multi-Granularity Text Embeddings Through Self-Knowledge Distillation*. arXiv:2402.03216. [arxiv.org/abs/2402.03216](https://arxiv.org/abs/2402.03216). Venue: n. v. Code: [https://github.com/FlagOpen/FlagEmbedding](https://github.com/FlagOpen/FlagEmbedding).
- Xing Han Lù (2024). *BM25S: Orders of magnitude faster lexical search via eager sparse scoring*. arXiv:2407.03618. [arxiv.org/abs/2407.03618](https://arxiv.org/abs/2407.03618). Venue: n. v. Code: [https://github.com/xhluca/bm25s](https://github.com/xhluca/bm25s).
- Benjamin Minixhofer et al. (2023). *CompoundPiece: Evaluating and Improving Decompounding Performance of Language Models*. arXiv:2305.14214. [arxiv.org/abs/2305.14214](https://arxiv.org/abs/2305.14214). Venue: n. v. Code: [https://github.com/bminixhofer/CompoundPiece](https://github.com/bminixhofer/CompoundPiece).
- Irina Krotova et al. (2020). *A Joint Approach to Compound Splitting and Idiomatic Compound Detection*. arXiv:2003.09606. [arxiv.org/abs/2003.09606](https://arxiv.org/abs/2003.09606). Venue: n. v.

### E. Chunking, Kontext, Token-Budget

- Tong Chen et al. (2023). *Dense X Retrieval: What Retrieval Granularity Should We Use?*. arXiv:2312.06648. [arxiv.org/abs/2312.06648](https://arxiv.org/abs/2312.06648). Venue: n. v.
- Renyi Qu et al. (2024). *Is Semantic Chunking Worth the Computational Cost?*. arXiv:2410.13070. [arxiv.org/abs/2410.13070](https://arxiv.org/abs/2410.13070). Venue: n. v.
- Michael Günther et al. (2024). *Late Chunking: Contextual Chunk Embeddings Using Long-Context Embedding Models*. arXiv:2409.04701. [arxiv.org/abs/2409.04701](https://arxiv.org/abs/2409.04701). Venue: n. v. Code: [https://github.com/jina-ai/late-chunking](https://github.com/jina-ai/late-chunking).
- Max Prior et al. (2026). *Chunking German Legal Code*. arXiv:2605.19806. [arxiv.org/abs/2605.19806](https://arxiv.org/abs/2605.19806). Venue: n. v.
- Samuel Taiwo & Co-Autor (2026). *Evaluating Chunking Strategies For Retrieval-Augmented Generation in Oil and Gas Enterprise Documents*. arXiv:2603.24556. [arxiv.org/abs/2603.24556](https://arxiv.org/abs/2603.24556). Venue: Computer Science and Information Technology (CS and IT), pp. 49-67, 2026.
- Yuanxiang Wang et al. (2026). *Calibrating Document-Local Boundaries for Contextual Chunk Retrieval*. arXiv:2611.12097. [arxiv.org/abs/2611.12097](https://arxiv.org/abs/2611.12097). Venue: n. v.
- Nelson F. Liu et al. (2023). *Lost in the Middle: How Language Models Use Long Contexts*. arXiv:2307.03172. [arxiv.org/abs/2307.03172](https://arxiv.org/abs/2307.03172). Venue: n. v.
- Cheng-Yu Hsieh et al. (2024). *Found in the Middle: Calibrating Positional Attention Bias Improves Long Context Utilization*. arXiv:2406.16008. [arxiv.org/abs/2406.16008](https://arxiv.org/abs/2406.16008). Venue: n. v.
- In Gim et al. (2023). *Prompt Cache: Modular Attention Reuse for Low-Latency Inference*. arXiv:2311.04934. [arxiv.org/abs/2311.04934](https://arxiv.org/abs/2311.04934). Venue: n. v. Code: [https://github.com/yale-sys/prompt-cache](https://github.com/yale-sys/prompt-cache).
- Jiayi Yao et al. (2024). *CacheBlend: Fast Large Language Model Serving for RAG with Cached Knowledge Fusion*. arXiv:2405.16444. [arxiv.org/abs/2405.16444](https://arxiv.org/abs/2405.16444). Venue: n. v.
- Chao Jin et al. (2024). *RAGCache: Efficient Knowledge Caching for Retrieval-Augmented Generation*. arXiv:2404.12457. [arxiv.org/abs/2404.12457](https://arxiv.org/abs/2404.12457). Venue: n. v. Code: [https://github.com/KL4805/RAGCache](https://github.com/KL4805/RAGCache).
- Songshuo Lu et al. (2024). *TurboRAG: Accelerating Retrieval-Augmented Generation with Precomputed KV Caches for Chunked Text*. arXiv:2410.07590. [arxiv.org/abs/2410.07590](https://arxiv.org/abs/2410.07590). Venue: n. v. Code: [https://github.com/MarkYer/TurboRAG](https://github.com/MarkYer/TurboRAG).
- Huiqiang Jiang et al. (2023). *LongLLMLingua: Accelerating and Enhancing LLMs in Long Context Scenarios via Prompt Compression*. arXiv:2310.06839. [arxiv.org/abs/2310.06839](https://arxiv.org/abs/2310.06839). Venue: n. v. Code: [https://github.com/microsoft/LLMLingua](https://github.com/microsoft/LLMLingua).
- Fangyuan Xu et al. (2023). *RECOMP: Improving Retrieval-Augmented LMs with Compression and Selective Augmentation*. arXiv:2310.04408. [arxiv.org/abs/2310.04408](https://arxiv.org/abs/2310.04408). Venue: n. v.
- Nadezhda Chirkova et al. (2025). *Provence: efficient and robust context pruning for retrieval-augmented generation*. arXiv:2501.16214. [arxiv.org/abs/2501.16214](https://arxiv.org/abs/2501.16214). Venue: n. v. Code: [https://github.com/naver/provence-reranker](https://github.com/naver/provence-reranker).
- Laming Chen et al. (2017). *Fast Greedy MAP Inference for Determinantal Point Process to Improve Recommendation Diversity*. arXiv:1709.05135. [arxiv.org/abs/1709.05135](https://arxiv.org/abs/1709.05135). Venue: n. v. Code: [https://github.com/laming-chen/fast-map-dpp](https://github.com/laming-chen/fast-map-dpp).
- Shinichi Hemmi et al. (2022). *Lazy and Fast Greedy MAP Inference for Determinantal Point Process*. arXiv:2206.05947. [arxiv.org/abs/2206.05947](https://arxiv.org/abs/2206.05947). Venue: n. v.

### F. Graph-gestütztes Retrieval

- Darren Edge et al. (2024). *From Local to Global: A Graph RAG Approach to Query-Focused Summarization*. arXiv:2404.16130. [arxiv.org/abs/2404.16130](https://arxiv.org/abs/2404.16130). Venue: n. v. Code: [https://github.com/microsoft/graphrag](https://github.com/microsoft/graphrag).
- Bernal Jiménez Gutiérrez et al. (2024). *HippoRAG: Neurobiologically Inspired Long-Term Memory for Large Language Models*. arXiv:2405.14831. [arxiv.org/abs/2405.14831](https://arxiv.org/abs/2405.14831). Venue: n. v. Code: [https://github.com/OSU-NLP-Group/HippoRAG](https://github.com/OSU-NLP-Group/HippoRAG).
- Bernal Jiménez Gutiérrez et al. (2025). *From RAG to Memory: Non-Parametric Continual Learning for Large Language Models*. arXiv:2502.14802. [arxiv.org/abs/2502.14802](https://arxiv.org/abs/2502.14802). Venue: n. v.
- Zirui Guo et al. (2024). *LightRAG: Simple and Fast Retrieval-Augmented Generation*. arXiv:2410.05779. [arxiv.org/abs/2410.05779](https://arxiv.org/abs/2410.05779). Venue: n. v. Code: [https://github.com/HKUDS/LightRAG](https://github.com/HKUDS/LightRAG).
- Haoyu Han et al. (2024). *Retrieval-Augmented Generation with Graphs (GraphRAG)*. arXiv:2501.00309. [arxiv.org/abs/2501.00309](https://arxiv.org/abs/2501.00309). Venue: n. v.
- Qiming Zeng et al. (2025). *How Significant Are the Real Performance Gains? An Unbiased Evaluation Framework for GraphRAG*. arXiv:2506.06331. [arxiv.org/abs/2506.06331](https://arxiv.org/abs/2506.06331). Venue: n. v.
- Haoyu Han et al. (2025). *RAG vs. GraphRAG: A Systematic Evaluation and Key Insights*. arXiv:2502.11371. [arxiv.org/abs/2502.11371](https://arxiv.org/abs/2502.11371). Venue: n. v.

### G. Agentengedächtnis, Zeit, Aktualität

- Adyasha Maharana et al. (2024). *Evaluating Very Long-Term Conversational Memory of LLM Agents*. arXiv:2402.17753. [arxiv.org/abs/2402.17753](https://arxiv.org/abs/2402.17753). Venue: n. v. Code: [https://github.com/snap-research/locomo](https://github.com/snap-research/locomo).
- Di Wu et al. (2024). *LongMemEval: Benchmarking Chat Assistants on Long-Term Interactive Memory*. arXiv:2410.10813. [arxiv.org/abs/2410.10813](https://arxiv.org/abs/2410.10813). Venue: n. v. Code: [https://github.com/xiaowu0162/LongMemEval](https://github.com/xiaowu0162/LongMemEval).
- Preston Rasmussen et al. (2025). *Zep: A Temporal Knowledge Graph Architecture for Agent Memory*. arXiv:2501.13956. [arxiv.org/abs/2501.13956](https://arxiv.org/abs/2501.13956). Venue: n. v. Code: [https://github.com/getzep/graphiti](https://github.com/getzep/graphiti).
- Wujiang Xu et al. (2025). *A-MEM: Agentic Memory for LLM Agents*. arXiv:2502.12110. [arxiv.org/abs/2502.12110](https://arxiv.org/abs/2502.12110). Venue: n. v.
- Prateek Chhikara et al. (2025). *Mem0: Building Production-Ready AI Agents with Scalable Long-Term Memory*. arXiv:2504.19413. [arxiv.org/abs/2504.19413](https://arxiv.org/abs/2504.19413). Venue: n. v. Code: [https://github.com/mem0ai/mem0](https://github.com/mem0ai/mem0).
- Jiazheng Kang et al. (2025). *Memory OS of AI Agent*. arXiv:2506.06326. [arxiv.org/abs/2506.06326](https://arxiv.org/abs/2506.06326). Venue: n. v.
- Zeyu Zhang et al. (2024). *A Survey on the Memory Mechanism of Large Language Model based Agents*. arXiv:2404.13501. [arxiv.org/abs/2404.13501](https://arxiv.org/abs/2404.13501). Venue: n. v.
- Nikhil Kumar Jha & Co-Autor (2026). *What Moves a LoCoMo Score? Memory Context, Answer Prompts and Judges*. arXiv:2611.19199. [arxiv.org/abs/2611.19199](https://arxiv.org/abs/2611.19199). Venue: n. v.
- John Knight et al. (2026). *Why Calibrated BM25 Filtering Barely Reduced Context on LongMemEval*. arXiv:2611.30500. [arxiv.org/abs/2611.30500](https://arxiv.org/abs/2611.30500). Venue: n. v.
- Miao Su et al. (2024). *Temporal Knowledge Graph Question Answering: A Survey*. arXiv:2406.14191. [arxiv.org/abs/2406.14191](https://arxiv.org/abs/2406.14191). Venue: n. v.
- Akari Asai et al. (2023). *Self-RAG: Learning to Retrieve, Generate, and Critique through Self-Reflection*. arXiv:2310.11511. [arxiv.org/abs/2310.11511](https://arxiv.org/abs/2310.11511). Venue: n. v. Code: [https://github.com/AkariAsai/self-rag](https://github.com/AkariAsai/self-rag).
- Shi-Qi Yan et al. (2024). *Corrective Retrieval Augmented Generation*. arXiv:2401.15884. [arxiv.org/abs/2401.15884](https://arxiv.org/abs/2401.15884). Venue: n. v.
- Jamie Holdcroft et al. (2026). *The Magnitude Mirage: Rethinking Confidence for Reasoning-Intensive Retrieval*. arXiv:2609.15578. [arxiv.org/abs/2609.15578](https://arxiv.org/abs/2609.15578). Venue: n. v.
- Maria Marina et al. (2025). *LLM-Independent Adaptive RAG: Let the Question Speak for Itself*. arXiv:2505.04253. [arxiv.org/abs/2505.04253](https://arxiv.org/abs/2505.04253). Venue: n. v.
- Miltiadis Stouras et al. (2026). *Retriever Portfolios: A Principled Approach to Adaptive RAG*. arXiv:2605.31176. [arxiv.org/abs/2605.31176](https://arxiv.org/abs/2605.31176). Venue: n. v.
- Alp Niksarli & Co-Autor (2026). *A Graph-Native Bitemporal Memory Store for Conversational AI Agents*. arXiv:2607.26520. [arxiv.org/abs/2607.26520](https://arxiv.org/abs/2607.26520). Venue: n. v.

### H. Storage-Engine, Konsistenz, Crash

- Subhadeep Sarkar et al. (2020). *Lethe: A Tunable Delete-Aware LSM Engine (Updated Version)*. arXiv:2006.04777. [arxiv.org/abs/2006.04777](https://arxiv.org/abs/2006.04777). Venue: n. v. Code: [https://github.com/BU-DiSC/Lethe](https://github.com/BU-DiSC/Lethe).
- Fan Wang et al. (2025). *Don't Forget Range Delete! Enhancing LSM-based Key-Value Stores with More Compatible Lookups and Deletes*. arXiv:2511.06061. [arxiv.org/abs/2511.06061](https://arxiv.org/abs/2511.06061). Venue: n. v.
- Ming Li et al. (2025). *BVLSM: Write-Efficient LSM-Tree Storage via WAL-Time Key-Value Separation*. arXiv:2506.04678. [arxiv.org/abs/2506.04678](https://arxiv.org/abs/2506.04678). Venue: n. v.
- Hongsu Byun et al. (2026). *DiaLSM: Towards Write-Stall-Free Performance via Shard-based LSM-tree*. arXiv:2609.14370. [arxiv.org/abs/2609.14370](https://arxiv.org/abs/2609.14370). Venue: n. v.
- Junfeng Liu et al. (2025). *[Extended Version] ArceKV: Towards Workload-driven LSM-compactions for Key-Value Store Under Dynamic Workloads*. arXiv:2508.03565. [arxiv.org/abs/2508.03565](https://arxiv.org/abs/2508.03565). Venue: n. v.
- Jayashree Mohan et al. (2018). *Finding Crash-Consistency Bugs with Bounded Black-Box Crash Testing*. arXiv:1810.02904. [arxiv.org/abs/1810.02904](https://arxiv.org/abs/1810.02904). Venue: n. v. Code: [https://github.com/utsaslab/crashmonkey](https://github.com/utsaslab/crashmonkey).
- Paul Borrill (2026). *Unix Tools and the FITO Category Mistake: Crash Consistency and the Protocol Nature of Persistence*. arXiv:2603.01384. [arxiv.org/abs/2603.01384](https://arxiv.org/abs/2603.01384). Venue: n. v.
- Juha Jeon (2025). *Crash-Consistent Checkpointing for AI Training on macOS/APFS*. arXiv:2511.18323. [arxiv.org/abs/2511.18323](https://arxiv.org/abs/2511.18323). Venue: n. v.

### I. Löschen, Privatsphäre, Leaks

- John X. Morris et al. (2023). *Text Embeddings Reveal (Almost) As Much As Text*. arXiv:2310.06816. [arxiv.org/abs/2310.06816](https://arxiv.org/abs/2310.06816). Venue: n. v.
- Shengyao Zhuang et al. (2024). *Understanding and Mitigating the Threat of Vec2Text to Dense Retrieval Systems*. arXiv:2402.12784. [arxiv.org/abs/2402.12784](https://arxiv.org/abs/2402.12784). Venue: n. v.
- Zachary Espiritu & Co-Autor (2026). *Plaintext Recovery Against Post-Filtering Access Control*. arXiv:2608.11730. [arxiv.org/abs/2608.11730](https://arxiv.org/abs/2608.11730). Venue: Proceedings of the 35th USENIX Security Symposium (2026), 3753-3772.
- Kim Yong Tan et al. (2023). *Unfolded Self-Reconstruction LSH: Towards Machine Unlearning in Approximate Nearest Neighbour Search*. arXiv:2304.02350. [arxiv.org/abs/2304.02350](https://arxiv.org/abs/2304.02350). Venue: n. v.
- Shang Wang et al. (2024). *When Machine Unlearning Meets Retrieval-Augmented Generation (RAG): Keep Secret or Forget Knowledge?*. arXiv:2410.15267. [arxiv.org/abs/2410.15267](https://arxiv.org/abs/2410.15267). Venue: n. v.

### J. Sicherheit von RAG

- Keegan Hines et al. (2024). *Defending Against Indirect Prompt Injection Attacks With Spotlighting*. arXiv:2403.14720. [arxiv.org/abs/2403.14720](https://arxiv.org/abs/2403.14720). Venue: n. v.
- Sizhe Chen et al. (2024). *StruQ: Defending Against Prompt Injection with Structured Queries*. arXiv:2402.06363. [arxiv.org/abs/2402.06363](https://arxiv.org/abs/2402.06363). Venue: n. v.
- Sizhe Chen et al. (2024). *SecAlign: Defending Against Prompt Injection with Preference Optimization*. arXiv:2410.05451. [arxiv.org/abs/2410.05451](https://arxiv.org/abs/2410.05451). Venue: n. v.
- Eric Wallace et al. (2024). *The Instruction Hierarchy: Training LLMs to Prioritize Privileged Instructions*. arXiv:2404.13208. [arxiv.org/abs/2404.13208](https://arxiv.org/abs/2404.13208). Venue: n. v.
- Wei Zou et al. (2024). *PoisonedRAG: Knowledge Corruption Attacks to Retrieval-Augmented Generation of Large Language Models*. arXiv:2402.07867. [arxiv.org/abs/2402.07867](https://arxiv.org/abs/2402.07867). Venue: n. v.
- Shengyao Zhuang et al. (2024). *Does Vec2Text Pose a New Corpus Poisoning Threat?*. arXiv:2410.06628. [arxiv.org/abs/2410.06628](https://arxiv.org/abs/2410.06628). Venue: n. v.
- Huawei Lin et al. (2025). *UniGuardian: A Unified Defense for Detecting Prompt Injection, Backdoor Attacks and Adversarial Attacks in Large Language Models*. arXiv:2502.13141. [arxiv.org/abs/2502.13141](https://arxiv.org/abs/2502.13141). Venue: n. v.
- Safwan Shaheer et al. (2025). *Detecting Prompt Injection Attacks Against Application Using Classifiers*. arXiv:2512.12583. [arxiv.org/abs/2512.12583](https://arxiv.org/abs/2512.12583). Venue: n. v.
- Rongting Zhang et al. (2026). *Beyond Instruction Override: Benchmarking Indirect Prompt Injection with Task-Tampering Attacks*. arXiv:2611.07640. [arxiv.org/abs/2611.07640](https://arxiv.org/abs/2611.07640). Venue: n. v.

### K. Evaluation und Messmethodik

- David Otero et al. (2025). *Towards Reliable Testing for Multiple Information Retrieval System Comparisons*. arXiv:2501.03930. [arxiv.org/abs/2501.03930](https://arxiv.org/abs/2501.03930). Venue: ECIR 2025.
- Negar Arabzadeh & Co-Autor (2025). *Benchmarking LLM-based Relevance Judgment Methods*. arXiv:2504.12558. [arxiv.org/abs/2504.12558](https://arxiv.org/abs/2504.12558). Venue: n. v.
- Hossein A. Rahmani et al. (2024). *LLMJudge: LLMs for Relevance Judgments*. arXiv:2408.08896. [arxiv.org/abs/2408.08896](https://arxiv.org/abs/2408.08896). Venue: n. v.
- Shahul Es et al. (2023). *Ragas: Automated Evaluation of Retrieval Augmented Generation*. arXiv:2309.15217. [arxiv.org/abs/2309.15217](https://arxiv.org/abs/2309.15217). Venue: n. v. Code: [https://github.com/explodinggradients/ragas](https://github.com/explodinggradients/ragas).
- Jon Saad-Falcon et al. (2023). *ARES: An Automated Evaluation Framework for Retrieval-Augmented Generation Systems*. arXiv:2311.09476. [arxiv.org/abs/2311.09476](https://arxiv.org/abs/2311.09476). Venue: n. v. Code: [https://github.com/stanford-futuredata/ARES](https://github.com/stanford-futuredata/ARES).
