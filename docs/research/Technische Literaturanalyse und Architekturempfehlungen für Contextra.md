# Technische Literaturanalyse und Architekturempfehlungen für Contextra

## 1. Executive Summary

Auf Basis einer systematischen Literaturauswertung (Schwerpunkt arXiv 2023–2026 sowie zentrale Grundlagenarbeiten) zu Information Retrieval, Approximate Nearest Neighbor Search, LSM-Storage-Engines und RAG-Sicherheit lassen sich die Architekturentscheidungen von Contextra unter den Zielbedingungen (AMD Ryzen 5 3500U, 4C/8T AVX2, 8–9,6 GB RAM, ≤ 10⁶ Chunks, deutsche Unternehmensdokumente) konkret bewerten. Contextras konservative Storage- und Konsistenzarchitektur (einheitliche MVCC-Sichtbarkeitstabelle, Pre-Filter-ACL, Verzicht auf GraphRAG und LLM-Kompression) entspricht weitgehend dem aktuellen Forschungsstand, während akute Defizite bei Fusionsfunktion, HNSW-Löschreparatur, deutschem Embedding-Default, 1-%-Filtersuche und dem statistischen Freigabe-Gate bestehen.

### Antworten auf die Querschnittsfragen Q1–Q3

**Q1 — Drei verworfene Verfahren zum Zurückholen:** Erstens **Extended RaBitQ (4–5 Bit)** (`arXiv:2409.09913`): Die Annahme, 10⁶ Vektoren passten mit SQ8 in das 512-MiB-Budget, gilt nur für 384 d und schlägt ab 768–1024 d fehl (10⁶ × 1024 d SQ8 plus HNSW mit M = 16 belegen ~1.137 MiB); 4–5-Bit Extended RaBitQ halbiert Vektor-RAM und Kaltstart-I/O bei > 90–95 % Recall@100 ohne Rohvektor-Rescoring. Zweitens **Query-Time-Deduplikation im Packing** (`arXiv:2605.09611`): Nicht destruktiv beim Ingest (Vertragsrisiko), sondern nach ACL/SUPERSEDES beim Zusammenstellen des Kontexts; reduziert redundante Prompt-Bytes auf Revisions-Korpora verlustfrei um 14,1–72,0 % und stützt das ≤ 70-%-Token-Gate unmittelbar. Drittens **leichtgewichtige Score-Kalibrierung und Score-Geometrie-Abstention** (`arXiv:2210.11934`, `arXiv:2610.30612`, `arXiv:2609.11646`): Konvexe Kombination (CC) statt RRF mindert die Fusions-Degradation gegen Dense-only, und 13-Feature-`GeneralQPP-Lean` hebt die Erkennung unbeantwortbarer Anfragen von 0,593 AUROC (Max-Score) auf 0,782 in-domain bzw. 0,719 Cross-Domain (24 Features: 0,856 in-domain). _Verworfen bleiben:_ DiskANN, SPLADE, Graph-Retrieval und neuronale Kompression, die auf 4-Kern-CPU an Latenz-, Ingest- oder Qualitätsgates scheitern.

**Q2 — Drei am schwächsten belegte beibehaltene Verfahren/Parameter (zuerst messen):** Erstens das **Freigabe-Gate „+0,02 nDCG@10 auf beiden Goldsets“** bei N = 50/60/200 (`arXiv:1905.11096`, `arXiv:2610.29722`): Bei typischer gepaarter Streuung (SD_diff = 0,15) beträgt die statistische Power für Δ = 0,02 bei N = 50/60 nur 15,2–17,4 %, und die UND-Regel lehnt 75 % echter +0,02-Gewinne ab; zudem droht bei 200 Dokumenten ein Korpusgrößen-Rank-Flip ab 25K Dokumenten. Zweitens **RRF (k = 60, w_vec = 1,0, w_text = 0,65, w_graph = 0,35) plus `partial_rebuild`** (`arXiv:2610.30612`, `arXiv:2602.23372`, `arXiv:2512.06200`): RRF verliert auf 5/7 BEIR-Korpora gegen Dense-only, paralleles `RRF + PPR` senkt Recall@10 um 6,9–9,5 Prozentpunkte (pp), und lokales `partial_rebuild` ohne In-Neighbor-Konsolidierung bricht bei 50 % Löschung auf 0,436 ein. Drittens **300–450-Wort-Chunks mit 40-Wort-Overlap, `chars / 3,6` und Block-Max WAND bei k_pool ≥ 50** (`arXiv:2601.14123`, `arXiv:2605.24718`, `arXiv:2611.28555`): 300–450 deutsche Wörter entsprechen bei 1,7–1,9 Tokens/Wort rund 510–855 Tokens (oberhalb des 150–300-Token-Optimums), Overlap liefert keinen messbaren Gewinn, `chars / 3,6` ist für deutsche Fachkorpora unkalibriert, und Block-Max-Pruning verliert bei kleinem Korpus und großem Kandidatenpool häufig gegen MaxScore oder cache-residentes TAAT.

**Q3 — Größter erwarteter nDCG-Gewinn pro Implementierungsaufwand (Deutsch, CPU):** Auf Modellebene (Aufwand S) der **Wechsel des Default-Embedders von `nomic-embed-text` / `Qwen3-Embedding-0.6B` auf ein deutsch-starkes Sub-600M-Modell** wie `EuroDense-435M` (68,94 auf 6 DE-MTEB-Tasks, +7,28 Punkte über `Qwen3-Embedding-0.6B` mit 61,66 bei 27 % weniger Parametern), `Snowflake-Arctic-Embed-L-v2.0` (67,31), `Jina-Embeddings-v5-Text-Small` (65,18) oder `EmbeddingGemma-300M` (64,40 bei halber Größe, `arXiv:2609.12913`), optional mit Matryoshka-Truncation auf 256–512 d (`arXiv:2409.10173`). Innerhalb von Contextras eigenem Rust-Code (modellagnostisch, Aufwand S) die **Umstellung von RRF (k = 60) auf Min-Max-/Z-Score-Konvexe-Kombination (α ≈ 0,7) kombiniert mit kennungserhaltender BM25-Tokenisierung (§/IBAN/Aktenzeichen) und deterministischem Dokument-Präfix** (`arXiv:2210.11934`, `arXiv:2610.30612`, `arXiv:2605.18561`, `arXiv:2610.10170`).

### Top-10-Änderungsliste (priorisiert nach Gewinn pro Aufwand)

|**Rang**|**Konkrete Änderung (Parameter / Algorithmus)**|**Erwarteter Effekt**|**Aufwand**|**Primärquelle**|
|---|---|---|---|---|
|1|**Default-Embedder wechseln:** `EuroDense-435M`, `EmbeddingGemma-300M`, `Arctic-L-v2.0` oder `Jina-v5-Small` (+ MRL 256–512 d) statt `nomic-embed-text` / `Qwen3-0.6B`|+2,7 bis +7,3 Punkte auf DE-Retrieval; höherer CPU-Ingest-Durchsatz bei ≤ 435M|S|`arXiv:2609.12913`, `arXiv:2409.10173`|
|2|**Fusion umstellen:** Konvexe Kombination (Min-Max/Z-Score, Default α = 0,7 dense) statt RRF (k = 60); Overlap-Boost entfernen|Behebt bis zu −0,078 nDCG@10 RRF-Verlust; schlägt RRF auf 5/7 BEIR-Korpora|S|`arXiv:2210.11934`, `arXiv:2610.30612`|
|3|**LoCoMo-Adapter & Evaluations-Gate fixen:** Per-Conversation-Index + Turn-Max-Sim-Mapping; Gate auf N ≥ 300, ≥ 25K Distraktoren, gepaarten t-Test + Non-Inferiority|Hebt LoCoMo in Richtung 0,83–0,89 R@5; beendet 75 % Falsch-Ablehnungen|S|`arXiv:2606.04194`, `arXiv:1905.11096`, `arXiv:2610.29722`|
|4|**HNSW-Löschpolitik & Recall-Gate korrigieren:** Tombstone-Waypoints + 2-Hop-Konsolidierung (`CleANN`/`FreshVamana`) + Rebuild-Formel π ≈ (α − R₀)/Δ; Zufallsvektor-Gate entfernen|Stabilisiert Recall@10 ≥ 0,93 statt 0,436 bei 50 % Löschung|M|`arXiv:2512.06200`, `arXiv:2507.19802`, `arXiv:2405.17813`|
|5|**BM25-Tuning & Kennungs-Tokenizer:** k1 ∈ [0,5; 0,9], b ∈ [0,4; 0,72]; Dual-Emission für `§`, IBAN, Aktenzeichen; Dokumenttitel + Datum ins Chunk-Präfix|+0,01–0,02 nDCG@10 auf kurzen deutschen Rechts-/Vertragspassagen|S|`arXiv:2605.18561`, `arXiv:2610.10170`, `arXiv:2509.02558`|
|6|**Filter-Planer & 1-%-Scan korrigieren:** Phasengrenzen (σ_c ≈ 0,83/M, Post-Filter ab σ ≥ max(0,15, k/K) + Fallback), `FAVOR`-Inline-Suche, Prefetch im Pre-Filter-Gather|Senkt 1-%-Filterlatenz von 809 µs in Richtung ≤ 150 µs ohne Index-Expansion|M|`arXiv:2606.16341`, `arXiv:2605.07770`, `arXiv:2403.04871`|
|7|**Chunking & Packing nachschärfen:** Zielgröße 120–200 Wörter, Overlap 0 %, Query-Time-Deduplikation im Packing, Token-Faktor kalibrieren / BPE-Zähler|14–72 % Byte-Reduktion ohne Qualitätsverlust; verhindert Context Cliff|S|`arXiv:2601.14123`, `arXiv:2605.09611`, `arXiv:2605.24718`|
|8|**Score-Geometrie-Abstention (`GeneralQPP-Lean`) + Spotlighting-Härtung:** 13 Score-Features für unbeantwortbare Queries; Special-Token-Stripping + optionales Datamarking|AUROC 0,719–0,856 statt 0,593; senkt Prompt-Injection-ASR von ~30 % auf 1–8 %|S|`arXiv:2609.11646`, `arXiv:2403.14720`, `arXiv:2507.02735`|
|9|**Extended RaBitQ (4–5 Bit) & Byte-Budget-Schwellen:** 4–5-Bit RaBitQ für d ≥ 768 / N > 100k; Flat-Scan- und Tail-Grenzen als Byte-Budget (≤ 8 MiB / ≤ 4 MiB)|2× weniger Vektor-RAM & Kaltstart-I/O; hält 10⁶ × 1024 d nahe 512 MiB|M|`arXiv:2409.09913`, `arXiv:2409.06464`|
|10|**LSM-Latenz & Crash-Härtung:** `F_FULLFSYNC` (APFS) + Dir-`fsync` + Fail-Stop bei `EIO`; mmap-SST-Footer, `Grafite`-Range-Filter, S3-FIFO/DT-SIEVE-Block-Cache, I/O-Limiter|Behebt 50,5 ms Open, 9,4 µs Point-Get, 3,83× Range-Scan-Rückstand; p99-Schutz|M–L|`arXiv:2511.18323`, `arXiv:2311.15380`, `arXiv:2407.15581`|

## 2. Antworttabelle je Frage (A1–K5)

Die folgenden Tabellen beantworten alle 63 Einzelfragen aus den Themenblöcken A bis K. Wo belastbare Primärdaten für Contextras spezifisches Regime (deutschsprachige Unternehmensdokumente, 4-Kern-AVX2-CPU, ≤ 10⁶ Chunks) fehlen oder sich Studien widersprechen, ist die Frage als **ungeklärt** markiert und in Abschnitt 4 mit einem Experiment hinterlegt.

### Block A: Rangfusion und Kalibrierung

|**Frage**|**Antwort**|**Kernevidenz mit Zahlen**|**Quellen (arXiv-IDs)**|**Übertragbarkeit**|**Aufwand**|
|---|---|---|---|---|---|
|**A1**|ändern auf konvexe Kombination (CC) normalisierter Scores (Default α = 0,7 dense)|RRF verliert auf 5/7 BEIR-Korpora gegen Dense-only (FiQA BGE-small: 0,3667 vs. 0,3848; Qwen3-0.6B: 0,389 vs. 0,467 = −0,078 nDCG@10); Interp(0,7) schlägt RRF auf 5/7 Korpora und senkt die Oracle-Tax (12,8–48,0 % vs. 20–40 % RRF). Contextras 81,2 % vs. 87,5 % (13/16 vs. 14/16) ist nur 1 Query Differenz (McNemar p = 1,000), aber mechanistisch konsistent.|`2210.11934`, `2610.30612`, `2606.04194`|hoch|S|
|**A2**|widerlegt (k = 60 als universeller Default); ändern auf CC (falls RRF: k ∈ [10, 30] testen)|Entgegen Cormack et al. (2009) zeigen `2210.11934`, dass RRF empfindlich auf seine Parameter reagiert und k auf Trainingsstichproben instabil konvergiert. Bei k = 60 beträgt Rang 1 (0,01639) vs. Rang 10 (0,01429) nur 14,7 % Differenz, sodass schwache Doppel-Treffer klare Rang-1-Einzeltreffer verdrängen.|`2210.11934`, `2610.26313`, `2608.07152`|hoch|S|
|**A3**|ändern auf 1D-CC-Kalibrierung ab 50–100 Queries (Zero-Label-QPP-Transfer widerlegt)|1D-CC ist hoch sample-effizient (in der Praxis/Synthese genügen ~50–100 gelabelte Queries). Optimale Gewichte bilden Intervalle (Breite 0,27–0,43 auf MS MARCO/NQ, aber nur 0,074 auf Legal/ACORD). Zero-Label-QPP-Routing überträgt sich kaum über Korpora (Cross-Corpus AUC 0,59; Spanne 0,49–0,74).|`2210.11934`, `2610.24341`, `2610.30612`, `2305.10923`|hoch|S|
|**A4**|ungeklärt|LLM-DAT (+4,6–7,5 % P@1) kostet 205,5 ms auf GPU (auf CPU unbrauchbar). CPU-Linear-Regression (Tier 1b) kostet nur 265 ± 3 µs, und 74/128 dynamische Settings schlagen fixes RRF signifikant; IDF-Adaptive-RRF verbessert 5/5 BEIR-Sets. Dem widerspricht Cross-Corpus-AUC 0,59 in `2610.30612`. Keine DE-Unternehmensdaten.|`2610.24341`, `2503.23013`, `2604.15484`, `2610.30612`, `2604.02431`|mittel|S–M|
|**A5**|widerlegt (Overlap-/CombMNZ-Boost als Standard entfernen)|Interp(0,7) schlägt CombMNZ auf 5/7 BEIR-Korpora (FiQA 0,4087 vs. 0,3872; ArguAna 0,6027 vs. 0,5702). CombMNZ gewinnt nur bei balancierter Sparse/Dense-Stärke (TREC-COVID 0,8045 vs. 0,7166), behält aber 17–40 % Oracle-Tax und bestraft komplementäre Einzelsignal-Treffer.|`2610.30612`, `2609.22770`|hoch|S|
|**A6**|widerlegt (50–100 Paare < 100 ms auf 4C-CPU; MiniLM ≤ 33M schadet Bi-Encodern)|`ms-marco-MiniLM-L-12-v2` (33M) senkt `snowflake-arctic-embed-l` von 0,6100 auf 0,5771 (−0,033 nDCG@10); `MiniLM-L-6` senkt LoCoMo Hit@1 um −6,88 pp. Erst `jina-reranker-v2-base-multilingual` (278M: 0,6481, +0,038) und `bge-reranker-v2-m3` (568M: 0,6585, +0,049) gewinnen klar, überschreiten aber das ≤ 150M-Limit und 100 ms für 50–100 Paare auf 4C-CPU (Einzel-Forward `e5-base` ONNX int8: 13,7 ms; OpenVINO-Speedup laut `2607.25180` aus Runtime, nicht int8-Gewichten). Direkte arXiv-CPU-Timings für 50–100 DE-Paare fehlen.|`2409.07691`, `2606.04194`, `2407.19669`, `2609.18672`, `2607.25180`|niedrig (50–100 Paare) / mittel (Top-15)|M|
|**A7**|widerlegt (zu langsam für CPU-Betrieb)|Bereits in der Benchmark-Umgebung von `2612.02056` benötigt `Qwen3-0.6B` Listwise 4,25 s/Query (vs. 0,31 s Pointwise) und `Qwen3-4B` 7,45 s; Pointwise/GloP übertrifft Listwise sogar auf BEIR (49,60 vs. 48,80). Sliding-Window-Listwise (`RankZephyr` 7B, `FIRST` −50 % Latenz) liegt auf einer 4-Kern-CPU um Größenordnungen über Contextras 8-ms-p99-Ziel.|`2612.02056`, `2312.02724`, `2309.15088`, `2310.09497`, `2605.14450`|niedrig|L|

### Block B: Vektorindex, Quantisierung und Löschen

|**Frage**|**Antwort**|**Kernevidenz mit Zahlen**|**Quellen (arXiv-IDs)**|**Übertragbarkeit**|**Aufwand**|
|---|---|---|---|---|---|
|**B1**|bestätigt (für 384 d; ändern auf Byte-Budget ~8–10 MiB, d. h. ~10k bei 1024 d)|Auf BEIR (768 d) ist Flat bis ~20k–100k praktisch gleich schnell wie HNSW (CQA 17,4k: 320 vs. 330 QPS cached) bei ~2× schnellerem Build und 0,000 nDCG-Verlust; erst > 100k gewinnt HNSW 2–3×. Bandbreiten-Untergrenze Ryzen 3500U: 20k × 384 SQ8 (7,68 MB) = 0,31–0,64 ms (≤ 1 ms OK), aber 20k × 1024 SQ8 (20,48 MB) = 0,82–1,71 ms.|`2409.06464`, `2505.07621`, `2412.01940`|hoch|S|
|**B2**|ändern auf Tombstone-Waypoints + 2-Hop-Konsolidierung (`CleANN`/`FreshVamana`) oder `SPatch` + Rebuild|Lokales Reconnect ohne In-Neighbor-Tracking erzeugt „Unreachable Points“ und bricht ein (konsistent mit Contextras 0,436 bei 50 % Löschung). `FreshVamana` (2-Hop + α-RNG `RobustPrune`) hält > 95 % Recall; `CleANN` konsolidiert 2-Hop-Nachbarn lazy bis Eagerness C; `SPatch` schlägt Local Reconnect im Recall und FreshDiskANN in der Löschzeit.|`2105.09613`, `2407.07871`, `2507.19802`, `2512.18060`, `2512.06200`|hoch|M|
|**B3**|bestätigt (Zufallsdaten als Recall-Gate entfernen; reale Embeddings + Zufalls-Einfügeordnung nutzen)|HNSW-Recall fällt monoton mit steigender Local Intrinsic Dimensionality (LID); Zufallsvektoren in 384–1024 d haben volle LID (erklärt 0,604 bei ef = 64). Auf realen Text-Embeddings erreicht HNSW 0,000–0,001 nDCG@10-Abweichung bei 170k–600k Docs. Vorsicht: Dokument-/LID-sortiertes Einfügen verschiebt Recall um bis zu 8–12,8 pp.|`2405.17813`, `2409.06464`, `2610.02387`, `2611.41192`|hoch|S|
|**B4**|ändern auf Extended RaBitQ (4–5 Bit) für d ≥ 768 / N > 100k (zurückholen)|10⁶ × 1024 d SQ8 (984 MiB) + HNSW (153 MiB) = 1.137 MiB (> 2× über 512-MiB-Budget). Extended RaBitQ erzielt auf sechs ≤ 1M-Sets ohne Rohvektor-Rescoring (Recall@100): 4-Bit (8×) > 90 %, 5-Bit (6,4×) > 95 %, 7-Bit > 99 % (1-Bit < 80 %) und schlägt SQ/LVQ und PQ/OPQ dank MSB-FastScan in QPS/Recall.|`2405.12497`, `2409.09913`, `2610.02652`, `2605.02171`, `2502.18113`|hoch|M|
|**B5**|bestätigt (ändern auf optionale MRL-Truncation auf 256–512 d + L2-Renorm bei MRL-Modellen)|`jina-embeddings-v3` (mehrsprachig): 1024 → 512 d ändert den Score nur von 63,35 auf 63,16 (−0,3 %); 1024 → 256 d auf 62,72 (99,0 % Erhalt bei 4× weniger Vektorspeicher: 10⁶ × 256 SQ8 = 252 MiB statt 984 MiB). Nach Truncation zwingend L2-renormalisieren; optional f32-Rescore über Top-64.|`2205.13147`, `2409.10173`, `2506.05176`, `2607.25180`, `2612.02432`|hoch|S|
|**B6**|bestätigt (Flat-Tail-Delta + asynchroner Merge; Tail-Limit als ≤ 4 MiB Byte-Budget definieren)|`FreshDiskANN` (< 1 ms Insert-Latenz via In-Memory-TempIndex + StreamingMerge), `SPFresh` und `LSM-VEC` (stabile Tail-Latenz & Speicher unter Streaming) bestätigen entkoppelte Delta-Puffer. 8.192 × 384 SQ8 = 3,15 MB (passt in 4-MiB-L3, ~0,2 ms Scan); bei 1024 d sind es 8,39 MB.|`2505.17152`, `2410.14452`, `2105.09613`|hoch|S|
|**B7**|bestätigt (Zero-Copy-mmap + `MADV_RANDOM` + Graph-Reordering für 1M-Kaltstart < 1 s)|Graph-Footprint (M = 16, ~160 B/Knoten): 15,3 MiB (100k) bzw. 152,6 MiB (1M); + SQ8 (384 d) = 52,7 MiB bzw. 526,4 MiB. Kaltstart-Random-Page-Faults werden durch Cuthill-McKee-Layout koalesziert; f32-Rescoring auf mmap-Cold-Path erhält identischen Recall.|`2605.02171`, `2612.00002`, `2608.00229`, `2606.03151`|hoch|M|
|**B8**|ändern auf Recall-gesteuerte Deletion-Control-Formel statt 50-%-Schwelle|Yamashita et al. (`2512.06200`): π ≈ (α − R₀)/Δ bestimmt die exakte Anzahl logischer Löschschritte vor Rebuild (falls Ziel-Recall α ≥ θ, z. B. 0,93 vs. θ = 0,816 auf SIFT1B). Halbiert Gesamt-Update-Zeit (25 vs. 54 min) bei garantierter Genauigkeit. Da Tombstones im Greedy-Walk voll mitgescort werden (`2606.18497`), ist ein praktischer Trigger bei 15–30 % sinnvoll.|`2512.06200`, `2606.18497`|hoch|S|

### Block C: Gefilterte Vektorsuche

|**Frage**|**Antwort**|**Kernevidenz mit Zahlen**|**Quellen (arXiv-IDs)**|**Übertragbarkeit**|**Aufwand**|
|---|---|---|---|---|---|
|**C1**|ändern auf Phasenübergangs-Grenzen (In-Filter σ_c ≈ 0,83/M; Post-Filter ab σ ≥ max(0,15, k/K) + Fallback)|`2606.16341` leitet geschlossene Phasengrenzen her: Post-Filter-Klippe bei σ ≈ k/K (Contextras σ ≥ 0,5 ist zu konservativ), In-Filter-Perkolationsgrenze bei σ_c ≈ 0,83/M (5,2 % für M = 16; korpusgrößenunabhängig). Fehlkalibrierte Kostenmodelle erzeugen permanente Plan-Regret-Bänder.|`2606.16341`, `2403.04871`, `2605.07770`, `2507.21989`, `2507.11907`|hoch|S|
|**C2**|widerlegt (ACORN-1 bei σ = 1–5 %); ändern auf Pre-Filter bzw. `FAVOR`-Inline-Suche ohne Index-Expansion|ACORN-1 ist bis zu 5× langsamer als ACORN-γ (+151 % Distanzberechnungen vs. Oracle auf SIFT1M) und explodiert bei σ ≈ 1 % durch O(M²) 2-Hop-Checks (plausible Ursache der 809 µs). `FAVOR` (Standard-HNSW + Exclusion-Distance + Pre-Filter-Selector) erreicht 1,3–5× höhere QPS bei 95 % Recall@10 als filter-agnostische Baselines ohne Mehr-RAM.|`2403.04871`, `2605.07770`, `2506.23397`, `2507.21989`, `2602.11443`|hoch|M|
|**C3**|bestätigt (Korrelation ändert Plan-Optimum massiv; iterativen Post-Filter-Fallback ergänzen)|Big-ANN'23 (`YFCC-10M`, 200.386 Tags) zeigt > 11× Speedup bei korrelierten Tags. Positive Korrelation (z. B. Abteilung/ACL) hilft lokaler Navigation; bei negativer Korrelation (s = 6,9 % LAION-1M) bricht Post-Filtering stark ein (ACORN-γ 28–100× schneller). Iterative Expansion als Fallback bei zu wenigen Treffern nötig.|`2409.17424`, `2403.04871`, `2602.11443`, `2603.21466`, `2509.07789`|hoch|S|
|**C4**|ändern auf Roaring-Bitmap + Pre-Filter/`FAVOR` als Standard; `TANNS`/`MSTG`/`Rewind-HNSW` nur bei reinen Zeit-Engpässen|`valid_from ≤ t_q < valid_to` ist **Timestamp ANN (TSANN)**, nicht 1D-RFANN (`SeRF`/`iRangeGraph`, Letzteres statisch). `TS-Graph/TANNS` (ICDE'25) beschleunigt um 3,3–138× bei > 99 % Recall; `MSTG` erreicht 925,8 QPS (vs. 238,9 TS-Graph); `WoW` (SIGMOD'26) macht RFANN inkrementell; `Rewind-HNSW` spart 45–86 % RAM für Versionen. Bei kombinierten ACL+Zeit-Filtern ≤ 1M bleibt Bitmap+FAVOR praktikabler.|`2605.26474`, `2508.18617`, `2409.02571`, `2612.03064` (ICDE'25 Wang / SIGMOD'24 Zuo: arXiv-ID nicht verifiziert)|mittel|L (TS-Graph) / S (Bitmap)|

### Block D: Lexikalische Suche und deutsche Sprache

|**Frage**|**Antwort**|**Kernevidenz mit Zahlen**|**Quellen (arXiv-IDs)**|**Übertragbarkeit**|**Aufwand**|
|---|---|---|---|---|---|
|**D1**|bestätigt (Decompounding + Vollwort im Index; `CharSplit` als leichtes Fallback zu Lexikon prüfen)|Grundlagenstudien (Braschler & Ripplinger 2004; Hollink et al. 2004) und `2602.03731` (50 techn. dt. Komposita) belegen BM25-Gewinne durch Decompounding. `CharSplit` (N-Gramm, CPU-schnell) erzielt ~95 % Head-Accuracy (GermaNet) und 91,4 % OOD (kombiniert 95,7 %). Vollwort stets mitindexieren gegen Präzisionsverlust.|`2305.14214`, `2602.03731`, `2005.07604` (Braschler 2004, Tuggener 2016: arXiv-ID nicht verifiziert)|hoch|S|
|**D2**|ungeklärt|Keine kontrollierte arXiv-Ablation zu vorab zerlegten deutschen Fachkomposita als Input für moderne mehrsprachige Bi-Encoder gefunden. Indirekte Gegen-Evidenz (`2604.02431` SelRoute): Vokabular-Anreicherung hilft BM25, schadet aber Embedding-Suche. Lokales DE-Experiment erforderlich.|`2305.14214`, `2604.02431`|hoch|S|
|**D3**|ändern auf k1 ∈ [0,5; 0,9] und b ∈ [0,4; 0,72]; Feldgewicht 2,0 beibehalten aber auf Rechtstexten prüfen|GerDaLIR (dt. Rechtspassagen): optimales BM25-Tuning bei k1 = 0,51, b = 0,72 (nDCG@20 0,417 vs. 0,409 Default). Anserini/BEIR-Standard für kurze Passagen: k1 = 0,9, b = 0,4; MS MARCO: 0,82 / 0,68. Feldgewicht 2,0 ist üblich, aber naives Kopieren in BM25F verlor im Rechtsbereich −1,73 pp R@10 (77,82 % vs. 79,55 %, p = 0,0134).|`2201.11094`, `2509.02558`, `2610.30612`, `2605.10848` (GerDaLIR'21, NORA'26: arXiv-ID nicht verifiziert)|hoch|S|
|**D4**|widerlegt (als BM25-Ersatz auf 4C-CPU; `MILCO-560M` langfristig beobachten)|`SPLADE-v3` (EN: signifikant über BM25/SPLADE++, +2 % OOD auf BEIR) ist englisch; `BGE-M3` Sparse unterliegt `MILCO-560M` (MIRACL 18-Sprachen-Schnitt 72,3, Deutsch 61,4; +34,1 % über BGE-Sparse). Auf CPU bricht SPLADE++ ONNX auf 23 QPS vs. 360 QPS BM25 ein (15,6× langsamer), SPLADE-doc kostet bis 87,7 ms, verdoppelt Ingest-Zeit und zerstört Offline-BM25-Betrieb.|`2403.06789`, `2510.00671`, `2402.03216`, `2409.06464`, `2505.15070`|niedrig|L|
|**D5**|widerlegt (bei ≤ 10⁶ Docs und k_pool ≥ 50); ändern auf MaxScore oder L1-TAAT / Block-Max MaxScore|VBMW gewinnt bei k = 10, aber MaxScore überholt bei größerem k. `2611.28555` (`abc`) zeigt 2026: Lucenes Block-Max-Pruning ist bis zu 2,7× langsamer als dessen eigene exhaustive Auswertung; L1-cache-residentes TAAT + Block-Max MaxScore (`abc-bmms`) ist 13–55× schneller als Lucene und 6,5–84× schneller als Qdrant.|`2611.28555`, `2104.08976`, `2110.11540`, `2608.16309`|hoch|M|
|**D6**|ändern auf Pattern-Preserving-Tokenisierung (Dual-Emission für `§`, IBAN, Aktenzeichen, Nummern)|BM25 ist zentraler Diskriminator für numerische/ID-Unterschiede (`2611.19418`), doch generische Tokenizer zerschneiden Kennungen (`2605.18561`: „tokenization is the first fix“). Kanonische Normalform (`de893704...`, `§4_abs2`) zusätzlich zu Teil-Tokens emittieren und vom Stemming/Decompounding ausschließen.|`2605.18561`, `2611.19418`, `2510.20609`|hoch|S|
|**D7**|ändern auf `EuroDense-435M`, `EmbeddingGemma-300M`, `Snowflake-Arctic-Embed-L-v2.0` oder `Jina-v5-Text-Small`|Benchmarks: MTEB-DE (`GermanQuAD`, `GermanDPR`, `GerDaLIR`, `XMarket`), `MIRACL-de`, `mMARCO-de`. Auf 6 DE-MTEB-Tasks (`2609.12913`): `EuroDense-435M` 68,94 (schlägt Qwen3-4B 68,16), `Voyage-4-Nano` 68,81, `Arctic-L-v2.0` 67,31, `Jina-v5-Small` 65,18, `EmbeddingGemma-300M` 64,40, `Jina-v3` 63,35, `BGE-M3` 63,13 — alle vor `Qwen3-0.6B` (61,66).|`2609.12913`, `2502.13595`, `2104.12741`, `2409.10173`, `2506.05176` (`2108.13897`, `2402.03216`; GerDaLIR: arXiv-ID nicht verifiziert)|hoch|S|

### Block E: Chunking, Kontextkonstruktion und Token-Budget

|**Frage**|**Antwort**|**Kernevidenz mit Zahlen**|**Quellen (arXiv-IDs)**|**Übertragbarkeit**|**Aufwand**|
|---|---|---|---|---|---|
|**E1**|ändern auf Zielgröße 120–200 Wörter (≈ 200–380 dt. Tokens) und 0 % Overlap; Struktur-Chunking bestätigt|`2601.14123` zeigt: 0 % Overlap bringt keinen Qualitätsverlust und spart Indexkosten; optimale Chunkgröße S = 150–300 Tokens; „Context Cliff“ ab ~2,5k Tokens; Satz-/Struktur-Chunking gleichwertig zu Semantic Chunking bis ~5k Tokens. Semantic Chunking lohnt Rechenkosten nicht (`2410.13070`); Propositions (+10–25 % rel. R@5 auf SQuAD/EQ, `2312.06648`) erfordern teures Ingest-LLM.|`2601.14123`, `2410.13070`, `2610.10170`, `2312.06648`, `2603.06976`|hoch|S|
|**E2**|bestätigt (deterministisches Präfix `[Titel|Typ|Datum|Überschriftenpfad]`; LLM-Contextual-Retrieval widerlegt)|Unabhängige Studie (`2610.10170`): Struktur-Chunks mit Überschriftenpfad schlagen Anthropic-LLM-Kontexte um +0,022 cov-nDCG@10 (Wikipedia-FA) und +0,012 (QASPER); unter realen Token-Budgets schaden LLM-Präfixe sogar. `2611.34366` belegt den Wert lesbarer Präfixe für Embedding (+0,106 nDCG auf ConTEB) und Reranker (+0,046).|
|**E3**|widerlegt (instabil ohne Spezialtraining, inkompatibel mit Ollama-API, teuer auf CPU)|Originalpaper (`2409.04701`) zeigt +1 bis +4 nDCG@10 auf englischen BEIR-Sets (keine DE-Daten, keine CPU-Timings). Unabhängige ConTEB-Studie (`2505.24782`): Naives Late Chunking verliert −21 nDCG@10 auf CovidQA; zudem fehlt BM25/Reranker der nur im Vektor codierte Kontext (`2611.34366`).|`2409.04701`, `2505.24782`, `2504.19754`, `2611.34366`|niedrig|L|
|**E4**|bestätigt (MMR λ ≈ 0,7 + Knapsack beibehalten; `max(density, raw)`-Guard ergänzen)|k-DPP verhält sich ähnlich wie MMR bei λ ∈ [0,5; 0,7] (`2407.04573`), bei höherer Rechenkomplexität. λ = 0,7 übertrifft λ = 0,6 (0,4507 vs. 0,4136, `2604.02554`) und hilft bei QA/Summarization (`2502.09017`). Auf einfachen Single-Hop-Queries teils kein Gewinn (`2404.01037`), schützt aber gegen Klausel-Redundanz.|`2407.04573`, `2502.09017`, `2604.02554`, `2608.19993`, `2404.01037`|hoch|S|
|**E5**|ungeklärt|„Lost in the Middle“ besteht durch kausale Attention fort (`2601.14152`); RULER (`2404.06654`) und LongMemEval (`2410.10813`: Phi-3 14B −52,4 %, Phi-3.5 4B −50,3 %) zeigen starke Einbußen bei 32k–128k (7B → 14B mildert es). Ein direkter A/B-Test `EdgesFirst` vs. `StableFirst` bei lokalen 3–14B-Modellen im kurzen 1,5k–3k-Fenster fehlt.|`2307.03172`, `2404.06654`, `2410.10813`, `2601.14152`, `2601.14123`|hoch|S|
|**E6**|ungeklärt|GPU-Engines sparen 2,2–4× TTFT (`RAGCache` 4×, `CacheBlend` 2,2–3,3× bei ~15 % Recompute, `CacheClip` 1,9–3,3×); `Prompt Cache` wurde auch auf Intel-i9-CPU evaluiert. Aber Standard-Exact-Prefix-Caching erzielt bei Score-Sortierung nur 4,6–5,5 % Hit-Rate (`2511.03475`). Reale CPU-Ersparnis unter `llama.cpp` + `StableFirst` ist ungemessen.|`2404.12457`, `2405.16444`, `2410.07590`, `2311.04934`, `2511.03475` (`2510.10129`)|mittel|S|
|**E7**|bestätigt (eigenes lexikalisches Satzfenster mit IDF-Gewichtung behalten; neuronale Kompressoren verworfen lassen)|30.000-Query-Benchmark (`2604.02985`): `LLMLingua`/`LLMLingua-2` bringen erst ab > 5k Tokens maximal 18 % Speedup (darunter negativer Netto-Effekt). `Provence` spart 49 % Tokens, ist aber nur englisch und setzt Reranker voraus (`2501.16214`). `RECOMP-extractive` erfordert Hunderte Satz-Embeddings pro Query.|`2604.02985`, `2501.16214`, `2310.04408`, `2310.06839`, `2403.12968` (`2412.12559`)|mittel|S|
|**E8**|ungeklärt|Selbst Englisch liegt bei Llama-3 bei nur 3,94 Ch/Tok (`2407.21783`). Germanische Sprachen weisen 1,7–1,9 Tokens/Wort vs. 1,2 Englisch auf (`2605.24718`, ohne Einzel-DE-Ch/Tok im Auszug). Andere Korpora zeigen starke Modell-Spreizung (`2605.14890` ukr. Recht: Qwen3 +60 % Tokens vs. Llama-4; `2611.12628`: Gemma < Llama-3 < Qwen2.5/3 < Mistral). Direkte DE-Vertrags-`Ch/Tok`-Messung fehlt → `3,6` riskant.|`2605.24718`, `2605.14890`, `2611.12628`, `2305.15425`, `2407.21783`|hoch|S|

### Block F: Graph-gestütztes Retrieval

|**Frage**|**Antwort**|**Kernevidenz mit Zahlen**|**Quellen (arXiv-IDs)**|**Übertragbarkeit**|**Aufwand**|
|---|---|---|---|---|---|
|**F1**|bestätigt (Graph standardmäßig AUS lassen; Gewinn nur bei Multi-Hop-Bridge-Fragen)|242-Run-Faktorstudie (`2610.29722`) strich 63 GraphRAG-Runs nach 0 messbarem nDCG@10-Gewinn bei ~2× Latenz; `2607.26497` misst BM25 74,7 (2,9M Tokens) vs. HippoRAG 2 66,2 (10,7M Tokens); Query-Latenzen 0,81–1,96 s (`2611.11010`). Echter Gewinn nur auf Multi-Hop-Bridge-Benchmarks (`2602.23372`: +9,7 pp R@10 auf 2WikiMultiHopQA, aber nur +1,6 pp / −0,013 MRR auf HotpotQA).|`2610.29722`, `2607.26497`, `2602.23372`, `2509.16780`, `2611.11010` (`2502.14802`, `2404.16130`, `2410.05779`)|niedrig (LLM-Graph) / mittel (PPR)|S|
|**F2**|bestätigt (LLM-KG auf CPU ungeeignet; falls Graph genutzt: LLM-freier Kookkurrenz-/Querverweis-Graph)|Kleine LLMs (7–8B) erreichen nur ≤ 50 % Triple-F1 (`2609.31663`) und 17,78 % Duplikatknoten + Legal Noise auf Rechtstexten (`2606.19710`). LLM-freier CPU-NER-Kookkurrenzgraph (`2602.23372`) baut in 0,042–0,047 ms/Dok (10–60× schneller als Embeddings); `2507.03226` nutzt Dependency-Parsing ohne LLM.|`2602.23372`, `2507.03226`, `2606.19710`, `2609.31663`|hoch (LLM-frei)|M|
|**F3**|widerlegt (paralleles `RRF + PPR` mit w_graph = 0,35); ändern auf RRF-geseedetes PPR (`GraphRRF`)|Parallele Score-/RRF-Fusion `RRF + PPR` verschlechtert RRF drastisch (`2602.23372`): HotpotQA R@10 0,851 → 0,782 (−6,9 pp), 2WikiMultiHopQA 0,697 → 0,602 (−9,5 pp). RRF-geseedetes PPR (`GraphRRF`, Damping α = 0,15, T = 5, Hub-Dämpfung df(e)^(−0,5)) steigert dagegen auf 0,867 bzw. 0,794 (+9,7 pp).|`2602.23372`, `2502.14802`, `2609.32049`|hoch|S–M|

### Block G: Agentengedächtnis, Zeit und Aktualität

|**Frage**|**Antwort**|**Kernevidenz mit Zahlen**|**Quellen (arXiv-IDs)**|**Übertragbarkeit**|**Aufwand**|
|---|---|---|---|---|---|
|**G1**|bestätigt (LoCoMo 0,0045 ist Adapter-/Granularitätsfehler; Session-/Turn-Max-Sim-Eval korrigieren)|Auf LoCoMo (1.978 QA, 10 getrennte Dialoge, Session-Gold, `2606.04194`) erreicht BM25 allein R@5 = 0,833 (Hit@1 = 0,640); Turn-Max-Sim-Dense + BM25 (z-normiert) erreicht R@5 = 0,862–0,894 und MRR = 0,788–0,835 (+13,5–23,7 pp Hit@1 ggü. Session-Mean-Pool). LongMemEval_M Baselines: 0,723–0,800 R@5 (`2410.10813`, `2604.02431`).|`2606.04194`, `2402.17753`, `2410.10813`, `2604.02431`, `2611.33124`|hoch|S|
|**G2**|bestätigt (explizites `SUPERSEDES` klar überlegen gegenüber Decay und implizitem CRUD)|`MemConflict` (`2605.20926`): Mem0 bricht bei dynamischen Konflikten auf 0,1224 Accuracy ein (A-Mem 0,3596, MemOS 0,3793, Letta 0,3955). Passive Retention ohne Demotion erzeugt „staleness re-entry“ (`2609.25054`), Decay bestraft langlebige gültige Verträge. Zep/Graphiti (`2501.13956`) nutzt wie Contextra explizite temporale Invalidierung.|`2605.20926`, `2501.13956`, `2609.25054`, `2310.08560`, `2504.19413` (`2502.12110`)|hoch|S|
|**G3**|bestätigt (bitemporales Modell Stand der Technik; ISO-Normalisierung relativer Zeitausdrücke ergänzen)|Bitemporale Modelle (`2501.13956`, `2510.13590`, `2607.26520`) trennen Geschäftszeit und Transaktionszeit. Evaluation über `TimeQA` (`2108.06314`: Easy vs. Hard −15 % Drop, Hits@1 nur 26,8–28,8 % vs. Mensch 87 %) und explizit/implizit/vage Stichtagsklassen (TRAVELER/UnSeenTimeQA).|`2108.06314`, `2501.13956`, `2510.13590`, `2508.01680`, `2607.26520` (`2409.16909`)|hoch|S|
|**G4**|ändern auf Score-Geometrie-QPP (`GeneralQPP-Lean`, 13 Features) als Abstention-Signal|Naiver Max-Score erreicht nur 0,593 AUROC und lokaler LLM-Judge nur 0,649 (`2609.11646`). Score-Verteilungs-QPP (Gap Concentration, Bimodal Gap, Decay-Slope) erreicht 0,856 AUROC in-domain (24 Features) bzw. 0,782 in-domain / 0,719 Cross-Domain LODO (13 Features) ohne Dokument- oder LLM-Auswertung (exakte µs-Latenz im Paper nicht beziffert). Ein Refusal-Signal hebt Qwen3-Abstention von 23 % auf 97 % (`2610.05348`).|`2609.11646`, `2610.05348`, `2609.35794`, `2601.05503`|hoch|S|
|**G5**|ändern auf Query-Time-Deduplikation im Packing (keine destruktive Ingest-Löschung bei Verträgen)|Byte-exakte/Chunk-Deduplikation im RAG-Output reduziert Prompt-Bytes auf Revisions-Korpora um 14,1–72,0 % bei verlustfreier Antwortqualität über 4 LLMs (800 Paare, Wilson-95-%-UCL 1,40–4,34 % < 5 % MAT, `2605.09611`). Index-Drop (8,4–9,8 %, `2607.24332`) riskiert bei Verträgen ACL-/Klauselverlust → Deduplikation erst nach Filter im Packing.|`2605.09611`, `2607.24332`, `2606.03001`, `2311.17264`, `2607.01601`|hoch|S|

### Block H: Storage-Engine, Konsistenz und Absturzsicherheit

|**Frage**|**Antwort**|**Kernevidenz mit Zahlen**|**Quellen (arXiv-IDs)**|**Übertragbarkeit**|**Aufwand**|
|---|---|---|---|---|---|
|**H1**|bestätigt + ändern auf `F_FULLFSYNC` (APFS), Dir-`fsync` nach `rename()` und Fail-Stop bei `EIO`|Auf macOS/APFS (`2511.18323`): unsynced 0/430 (0 %) Survival vs. `atomic_dirsync` 400/400 (100 %) bei p50 = 4,55 ms, p99 = 22 ms. `ALICE` (OSDI'14) erzwingt `fsync(file) → rename → fsync(dir)`. „fsyncgate“ (ATC'20/TOS'21) zeigt: nach `EIO` markiert Linux Pages als clean → niemals retryen, sofort Fail-Stop. Auf macOS `F_FULLFSYNC`, auf Windows `FlushFileBuffers`.|`2511.18323`, `2411.10883`, `2503.01390` (ALICE'14, Rebello'21: arXiv-ID nicht verifiziert)|hoch|S|
|**H2**|bestätigt (3-stufige Tail-vs.-Mid-Log-Klassifikation + CRC/AEAD; `commit_seq` + Offset in AEAD-AAD binden)|Rust-WAL-Studie (`2507.13062`): Binär-Framing (MessagePack) + Checksumme erkennt 100 % der eingefügten Korruptionen bei 2,8–3,8 Mio. Rec/s (327–410 MB/s) und striktem Halt-on-Error, während Plain-JSON Wertkorruption still übersieht. Die explizite Trennung Tail-Torn-Write vs. Mid-Log-Korruption wird dort nicht separat vermessen, ist aber Standard in WAL-Systemen (`2608.11241`, `2605.31097`).|`2507.13062`, `2608.11241`, `2605.31097`|hoch|S|
|**H3**|bestätigt (einheitliche MVCC-Sichtbarkeitstabelle `ins_seq ≤ s < ret_seq` + atomares Manifest ist Stand der Technik)|`Manu`/Milvus 2.0 (`2206.13843`) nutzt globale MVCC-Zeitachse mit Timestamp-Filter; `VBASE` (OSDI'23) vereinheitlicht Vektor- und relationale MVCC-Sichtbarkeit; `Rewind-HNSW` (`2612.03064`) nutzt exakt isomorphe `effect_version`/`retirement_version` je Knoten. Contextras lokale Single-Writer-Sequenz bietet Snapshot-Isolation ohne verteilten TSO-Overhead.|`2206.13843`, `2505.05885`, `2501.11216`, `2612.03064` (VBASE'23: arXiv-ID nicht verifiziert)|hoch|S|
|**H4**|ändern auf Zero-Copy-mmap-SST-Footer + `Grafite`-Range-Filter + `REMIX`/aggressiveres L0-Leveling|3,83× Range-Scan-Rückstand gegen `redb` (B-Tree) entsteht durch K-Way-Merge über L0-Runs; 50,5 ms Open und 9,4 µs Point-Get durch synchrones Footer-Laden/Block-Overhead. `Grafite` (`2311.15380`) & `Rosetta` garantieren korrelationsrobuste Range-Filter-FPR (≤ ℓ / 2^(B−2)); `REMIX` (`2010.12734`) bringt global sortierte Anchor-Sicht nahe B-Tree-Speed.|`2010.12734`, `2311.15380`, `2408.05625`, `2305.05074` (SuRF'18, Rosetta'20, GRF'24: arXiv-ID nicht verifiziert)|hoch|M–L|
|**H5**|ändern auf `Lethe/FADE`-Dual-Trigger (Tombstone-Alter/TTL + Tombstone-Dichte statt starrer 30-%-Schwelle allein)|Reine Ratio-Trigger lassen Tombstones bei niedriger Insert-Rate unbegrenzt altern. `Lethe/FADE` (`2006.04777`) garantiert Delete-Persistence-Latenz D_th, steigert Read-Durchsatz um 1,17–1,4× und senkt Space Amplification um 2,1–9,8× (schon bei 10 % Deletes) gegen 4–25 % mehr Write Amplification.|`2006.04777`, `2511.06061`, `2202.04522`|hoch|S–M|
|**H6**|bestätigt (`SIEVE` für Posting-Cache; für Block-Cache `S3-FIFO`-Small-Queue oder `DT-SIEVE` ergänzen)|`SIEVE` (NSDI'24, 1.559 Traces): 13–18 % weniger Misses als LRU, 17 % schneller (1T) / > 2× (16T). Bei kleinen Caches (1–10 %) sind 72–88 % der Block-Zugriffe One-Hit-Wonders (Scans): `S3-FIFO` (SOSP'23, 6.594 Traces) filtert Scans über 10-%-Small-Queue; `DT-SIEVE` (`2610.21035`) steigert OHR um +6,2 bis +27,7 % (Meta-Traces) über kanonisches SIEVE.|`2610.21035`, `2609.30468`, `2608.27975`, `2404.16219` (SIEVE'24, S3-FIFO'23: arXiv-ID nicht verifiziert)|hoch|S|
|**H7**|ändern auf I/O-Rate-Limiter für Background-Compaction + kleine SSTs (`SILK`/`vLSM`-Prinzip)|`SILK` (ATC'19) schützt Foreground-p99 durch Compaction-Drosselung & Preemption (aber bis +22 % RAM laut `2407.15581`); `ADOC` (FAST'23) senkt Stall-Dauer auf SATA-SSD um 8,7 % weiter; `vLSM` (`2407.15581`) kappt Compaction-Chains durch kleine SSTs und L0-Entlastung. Bandbreiten-Limiter schützt p99 ≤ 2× Leerlauf.|`2407.15581`, `2410.21760`, `2307.16693`, `2609.14370` (SILK'19, ADOC'23: arXiv-ID nicht verifiziert)|hoch|M|
|**H8**|ändern auf 3-stufige Rust-Verifikation: VFS-DST (FoundationDB-Stil) + `Shuttle`/`Loom` + `dm-flakey`/CrashMonkey|FoundationDB-DST (SIGMOD'21) simuliert deterministische Faults/Torn-Writes/Reordering über echte Codepfade; `Loom` (stateless model checking) & `Shuttle` (randomisierte Concurrency, `2501.12618`, `2607.21530`) prüfen Rust-Atomics/Aktoren; `CrashMonkey`/`Pathfinder` (`2406.09649`, `2503.01390`) testen reale FS-Crashes.|`2501.12618`, `2607.21530`, `2406.09649`, `2503.01390`, `2607.13276` (FDB'21, CrashMonkey'19: arXiv-ID nicht verifiziert)|hoch|M|

### Block I: Löschen, Privatsphäre und Informationslecks

|**Frage**|**Antwort**|**Kernevidenz mit Zahlen**|**Quellen (arXiv-IDs)**|**Übertragbarkeit**|**Aufwand**|
|---|---|---|---|---|---|
|**I1**|bestätigt (SSD-Ausschluss korrekt) + ändern auf Epochen-/PPRF-Krypto-Shredding für echtes `erase` auf SSDs/Backups|Wei et al. (FAST'11, 12 SSDs): Software-Überschreiben (DoD/Gutmann/100×) ließ 0,01–87 % Daten auf Flash rekonstruierbar; ATA Secure Erase klappte nur bei 4/7 prüfbaren SSDs. `Ghost Vectors` (`2606.18497`): Epoch Key Rotation senkt PII-Recovery auf 0 % in 2,5 ms / 500 Vektoren (~5 µs/Rec) inkl. ECDSA-Löschbeweis; PPRF (`2611.18133`) vermeidet Key-Explosion.|`2606.18497`, `2611.18133`, `2507.10573`, `2506.02030` (Wei'11, Reardon'13: arXiv-ID nicht verifiziert)|hoch|M|
|**I2**|bestätigt (Embeddings leaken Klartext auch auf Deutsch und unter SQ8; G3-Vektor-Löschung zwingend)|Deutsches `Vec2Text` auf `ME5-base` (`2401.12192`): 32 Tokens = **69,55 BLEU / 87,80 ROUGE / 47,4 % Exact Match**; 64 Tokens = 55,73 BLEU / 80,87 ROUGE / 30,8 % EM. `Ghost Vectors` (`2606.18497`): **SQ8 erhält 93 % der Inversionsqualität** (ROUGE-L 0,193 vs. f32 0,207; PQ32 78 %, Binary 59 %). Gespeicherte Vektoren allein reichen zur Rekonstruktion.|`2401.12192`, `2606.18497`, `2310.06816`, `2502.11308`, `2607.01276` (`2507.07700`)|hoch|S|
|**I3**|bestätigt (ACL-gefilterte `df`/`N`/`avgdl` + Pre-Filter schließen DF-Leck; bei strengem Multi-Tenant Indizes physisch trennen)|Wang et al. (IEEE S&P'17) extrahieren geheime Terme fremder Mandanten über globale BM25/TF-IDF-DF-Statistiken; `2608.11730` zeigt 2026 Klartext-Rekonstruktion gegen Post-Filtering-Access-Control. Contextras Pre-Filter + Teilmengen-DF schließt den primären Kanal; Rest-Timing-Seitenkanal (HNSW-Hops, globale SQ8-Skalen) nur über getrennte Sammlungen eliminierbar.|`2608.11730`, `2609.36326` (Wang et al. IEEE S&P'17: arXiv-ID nicht verifiziert)|hoch|S|
|**I4**|ändern auf Hybrid: Prüfziffer-Regex im Standard-Ingest (strukturierte PII) + opt-in NER nur bei Voll-Anonymisierung|Direkte deutsche Vergleichsstudien fehlen auf arXiv. ISO-Prüfziffern (IBAN MOD 97-10, Steuer-IdNr. MOD 11,10) sind für strukturierte IDs extrem präzise und billig, verfehlen aber Namen/Adressen/OCR-Fehler. Mehrsprachiges Hybrid (`RECAP`, `2510.07551`) schlägt reines NER um +82 % F1 (Recall 0,605 vs. 0,362); spezialisiertes NER (`2610.30518`) erzielt 0,910 Recall / 0,902 Präzision bei 0,49 s/Text.|`2510.07551`, `2610.30518`, `2601.10161`, `2412.02427`, `2003.13016`|hoch (Regex) / mittel (NER)|S–M|
|**I5**|bestätigt (kein parametrisches Unlearning nötig; physisches `erase` + Rebuild genügt)|Bei eingefrorenen externen Modellen wirkt nicht-parametrisches RAG-Löschen als exaktes Unlearning (`2410.15267`, `2602.17692`). Lediglich G3-Neubau von HNSW/SQ8-Perzentilen (`2606.18497`) ist nötig; skalare Fusionsgewichte auf separatem Goldset enthalten keine Nutzerdaten.|`2410.15267`, `2602.17692`, `2610.17659`, `2606.18497`|hoch|S|

### Block J: Sicherheit von RAG

|**Frage**|**Antwort**|**Kernevidenz mit Zahlen**|**Quellen (arXiv-IDs)**|**Übertragbarkeit**|**Aufwand**|
|---|---|---|---|---|---|
|**J1**|ändern auf Special-Token-Stripping (`StruQ`-Style) + zufällige Delimiter + optionales Datamarking|`Spotlighting` (`2403.14720`): Unprotected ~60 % ASR (GPT-3.5); **Delimiting allein halbiert nur auf ~30 % ASR**; **Datamarking senkt ASR auf 1,0–8,0 %** (GPT-4: 1,0 %, GPT-3.5: 3,1–8,0 %) ohne Utility-Verlust (Encoding zerstört Utility schwächerer Modelle). ~0 % ASR erst durch LLM-Training (`StruQ`/`SecAlign`/`Instruction Hierarchy`) + rekursives Strippen von Control-Tokens (`<|eot_id|>` etc.).|`2403.14720`, `2402.06363`, `2410.05451`, `2404.13208`, `2507.02735` (`2512.08417`)|
|**J2**|bestätigt (Hybrid mit BM25-Anteil ist deutlich robuster als Dense-only; `max 3 Chunks/Dok` + Trust-Tiers beibehalten)|`BadRAG`/`PoisonedRAG` erzielen bis zu 98,2 % ASR auf Dense-only (bei 0,04 % Poison laut Survey `2506.00054`), während BM25 0,000 ASR zeigt (`2607.26339`). `Semantic Chameleon` (`2603.18034`): Hybrid (α ∈ [0,3; 0,7]) senkt gradientengeführtes Poisoning von **38 % auf 0 % ASR** (p < 10⁻⁶); erst Joint-Sparse+Dense-Optimierung erzielt 20–44 % ASR. QPD-Monitoring (3,7× Korpus-Gap) robuster als statische Dokument-Filter (13–62× Gap).|`2603.18034`, `2402.07867`, `2406.00083`, `2607.26339`, `2506.00054`|hoch|S|
|**J3**|widerlegt (ML-Detektoren erzeugen 22–47 % FPR auf Unternehmens-/Rechtstexten; kein harter Blocker)|`PIDS-Bench` (`2609.15017`): Auf sicherheitsnahen/juristischen Hard-Benign-Texten haben DeBERTa-v3-FT **38,25 % FPR** (min. 22,6 %), DistilBERT **47,02 % FPR** (Code-Recall 0,435), TF-IDF+LogReg **25,2 % FPR im Recht**; kein Detektor hält F1 ≥ 0,95 bei FPR ≤ 10 %. Cross-Benchmark-Transfer fällt auf 2 % TPR bei 1 % FPR (`2610.03448`).|`2609.15017`, `2610.03448`, `2609.22510`, `2602.22724`|hoch|S|

### Block K: Evaluation und Messmethodik

|**Frage**|**Antwort**|**Kernevidenz mit Zahlen**|**Quellen (arXiv-IDs)**|**Übertragbarkeit**|**Aufwand**|
|---|---|---|---|---|---|
|**K1**|widerlegt (Gate „+0,02 auf beiden Goldsets“ bei N = 50/60/200 statistisch unhaltbar); ändern auf N ≥ 300 + t-Test + Non-Inferiority|Power-Analyse (Δ = 0,02 nDCG@10, SD_diff = 0,15, zweiseitiger gepaarter t-Test nach `1905.11096`): Power bei N = 50 nur **15,2 %**, N = 60 **17,4 %**, N = 200 **46,7 %**; 80 % Power erfordert **N = 442** (zweiseitig) bzw. **N = 348** (einseitig). Bestehenswahrscheinlichkeit für echtes +0,02 auf _beiden_ Sets (200 & 60): nur **25,0 %**.|`1905.11096`, `2204.00280`, `2612.07802` (+ Power-Rechnung)|hoch|S–M|
|**K2**|ungeklärt (für deutschen Dense-vs.-BM25-Bias); ändern auf 2 Judges + menschliche PPI-Kalibrierung|`UMBRELA` (`2406.06519`) und `2309.10621` stützen LLM-System-Rankings, doch `2502.13908`, `2602.17170` und `2601.01751` zeigen Zirkularität, Overrating und Position-Bias (Gwet's AC1 statt Cohen's κ bei 73–85 % Nicht-Relevanz empfohlen). `ARES` (`2311.09476`) korrigiert Judge-Bias per Prediction-Powered Inference (PPI). Deutsche Dense-vs.-BM25-Bias-Zahlen fehlen.|`2406.06519`, `2309.10621`, `2601.01751`, `2502.13908`, `2311.09476` (`2602.17170`)|hoch|M|
|**K3**|bestätigt (exakte Ground Truth strikt über P_live ∩ P_σ, reale Embeddings, inkl. Region-Löschung & Tie-Toleranz)|Ungefilterte Ground Truth verzerrt Recall (`2610.15130`); exaktes k-NN muss über die lebende, erlaubte Teilmenge laufen (`2507.21989`, `2602.11443`, `2512.06200`) mit Tie-Handling (`2606.04522`). Zufallsvektoren und reine Random-Deletion maskieren Einbrüche unter dokument-/projektkorrelierter Löschung (`2405.17813`).|`2507.21989`, `2602.11443`, `2512.06200`, `2405.17813`, `2610.15130` (`2409.17424`, `2606.04522`)|hoch|S|
|**K4**|ändern auf Temp-Gate ≤ 70–75 °C, Governor-/Takt-Pinning, Open-Loop-Generator und nicht-parametrische KIs|Mobiles Thermal Throttling startet oft schon bei 75–80 °C (`2604.09048`, `2609.11932`, `2603.26603`) — 85 °C ist zu hoch. Closed-Loop-Schleifen verstecken Queueing-Spikes (Coordinated Omission, `2606.01183`); rechtsschiefe Tail-Latenzen brauchen nicht-parametrische Perzentil-KIs (`CONFIRM`, `2410.11554`) statt nur CV < 15 %.|`2604.09048`, `2609.11932`, `2603.26603`, `2606.01183`, `2410.11554` (TailBench'16: arXiv-ID nicht verifiziert)|hoch|S|
|**K5**|bestätigt (Retrieval- und End-to-End-Tracks strikt trennen; `RAGChecker Claim Recall` / `ARES Context Relevance` nutzen)|`2610.29722` zeigt: Retrieval (nDCG@10) und `RAGAS`-Faithfulness reagieren auf unterschiedliche Komponenten; Retrieval-Gewinne komponieren sub-additiv (+47 % → +17 %) und Korpusgröße flippt Rankings ab 25K (200K: −13,7 % Differenz). Am besten korrelieren `RAGChecker Claim Recall` (~0,7) und `DeepEval Contextual Precision` (> 0,5), während non-LLM-RAGAS schwach korreliert (`2607.07302`).|`2610.29722`, `2607.07302`, `2311.09476`, `2309.15217`, `2509.18868`|hoch|S–M|

## 3. Vertiefung je Themenblock

### Block A: Rangfusion und Kalibrierung

Die empirische Forschung der Jahre 2023–2026 hat die verbreitete Standardempfehlung „BM25 + Dense + RRF (k = 60)“ deutlich relativiert. Seit der systematischen Analyse von Bruch, Gai & Ingber (`arXiv:2210.11934`) ist dokumentiert, dass RRF durch das Verwerfen der Score-Abstände wertvolle Konfidenzinformation einbüßt, empfindlicher auf seine Parameter reagiert als ursprünglich angenommen und einer **konvexen Kombination (CC)** normalisierter Scores sowohl in-domain als auch out-of-domain unterliegt:

$$s_{\text{CC}}(q, d) = \alpha \cdot \tilde{s}_{\text{dense}}(q, d) + (1 - \alpha) \cdot \tilde{s}_{\text{BM25}}(q, d)$$

Die Diagnose-Studie von Chauhan & Agarwal (`arXiv:2610.30612`, Okt. 2026) quantifiziert erstmals den per-Query-Schaden (**Fusion Tax**) über sieben BEIR-Korpora und eine Encoder-Skala bis zu `Qwen3-Embedding-0.6B` (596M) — einem der Referenz-Embedder von Contextra.

Diese Ergebnisse ordnen Contextras gemessenes Recall@1-Problem präzise ein: Auf einer 16-Query-Stichprobe entspricht 81,25 % gegenüber 87,5 % exakt einer einzelnen Anfrage Unterschied (exakter McNemar-Test p = 1,000, also statistisch nicht signifikant), doch strukturell ist RRF (k = 60) anfällig, sobald der Dense-Retriever auf Paraphrase- und Konzeptfragen deutlich vor BM25 liegt. Durch k = 60 schrumpft der Abstand zwischen Rang 1 (1/61 = 0,01639) und Rang 10 (1/70 = 0,01429) auf 14,7 %, sodass mäßige Doppel-Treffer beider Kanäle klare Dense-Rang-1-Treffer überholen. Mit `Qwen3-Embedding-0.6B` auf FiQA fällt RRF dadurch um −0,078 nDCG@10 unter Dense-only (0,389 vs. 0,467), während `Interp(0,7)` mit 0,469 leicht darüber liegt. Die Umstellung auf Min-Max- oder Z-Score-normalisierte konvexe Kombination (Default α ≈ 0,7, kalibrierbar über 1D-Grid-Search auf ca. 50–100 Queries) vermeidet diesen Effekt und erhält zugleich die Score-Geometrie für die Abstention-Erkennung in Block G. Auch ein zusätzlicher Overlap-/CombMNZ-Bonus (A5) ist nicht gerechtfertigt, da `Interp(0,7)` CombMNZ auf fünf von sieben BEIR-Korpora übertrifft und CombMNZ weiterhin eine Oracle-Tax von 17–40 % aufweist.

Bei der **query-adaptiven Fusion (A4)** widersprechen sich die neueren Studien. Ma et al. (`arXiv:2610.24341`) zeigen, dass optimale Gewichte Intervalle statt Punkte bilden (Medianbreite 0,220 auf MS MARCO und 0,340 auf NQ, aber extrem schmale 0,030 auf dem Vertrags-Benchmark ACORD) und dass dynamische Verfahren in 74 von 128 Settings statisches RRF signifikant übertreffen — inklusive einer CPU-Linearen-Regression bei 265 ± 3 µs Latenz. Ähnlich berichtet `arXiv:2604.15484` Gewinne durch IDF-gewichtetes Adaptive RRF über alle fünf getesteten BEIR-Korpora. Dagegen messen Chauhan & Agarwal (`arXiv:2610.30612`) für billige Query-Feature-Router lediglich eine Cross-Corpus-AUC von 0,59 (Spanne 0,49–0,74). Die Diskrepanz trennt _In-Domain-Kalibrierung_ von _Zero-Shot-Transfer_: Ohne domänenspezifisches Training ist statisches `Interp(0,7)` sicherer; für deutsche Verträge bleibt A4 ein klares lokales Experiment (Exp-A4).

Beim **Reranking auf CPU (A6–A7)** widerlegen aktuelle Messungen den Nutzen kleiner ≤ 33M-Cross-Encoder: `ms-marco-MiniLM-L-12-v2` drückt `snowflake-arctic-embed-l` von 0,6100 auf 0,5771 (−0,033 nDCG@10, `arXiv:2409.07691`), und `MiniLM-L-6` senkt LoCoMo Hit@1 um −6,88 pp (`arXiv:2606.04194`). Messbare Zugewinne starten erst bei mehrsprachigen Modellen jenseits der 150M-Grenze (`jina-reranker-v2-base-multilingual` 278M: +0,038; `bge-reranker-v2-m3` 568M: +0,049). Für 50–100 Paare auf einer 4-Kern-AVX2-CPU fehlen zwar direkte arXiv-Laufzeittabellen dieser Modelle, doch allein ein einzelner ONNX-int8-Durchlauf eines 278-MB-Base-Encoders (`multilingual-e5-base`, `arXiv:2609.18672`) dauert median 13,7 ms — und laut `arXiv:2607.25180` rührt der CPU-Gewinn primär von der OpenVINO-Runtime statt von int8-Gewichten her. LLM-Listwise-Reranker (A7) benötigen schon in der Benchmark-Umgebung von `arXiv:2612.02056` 4,25 s (`Qwen3-0.6B`) bis 7,45 s (`Qwen3-4B`) pro Query und scheiden auf CPU aus. _Grenzen der Evidenz:_ Die Fusions- und Reranker-Studien sind stark englisch-lastig (Ausnahmen: ACORD Legal, GerDaLIR); bei deutschen Aktenzeichen-/Paragraphen-Queries dürfte das optimale α für CC etwas ausgeglichener liegen (voraussichtlich 0,55–0,70).

### Block B: Vektorindex, Quantisierung und Löschen

Für den Vektorindex bestätigt Jimmy Lin (`arXiv:2409.06464`) Contextras exakten Flat-Scan unterhalb von ~20.000 Vektoren: Auf BEIR (768 d) erreichen Flat-Indizes bis ca. 20k–100k praktisch gleiche QPS wie HNSW (CQA 17,4k: 320 vs. 330 QPS cached) bei rund doppelter Baugeschwindigkeit und 0,000 nDCG-Verlust; erst ab > 100k Vektoren gewinnt HNSW 2–3×. Auf einem Ryzen 5 3500U (~12 GB/s 1T bzw. ~25 GB/s 4C Speicherbandbreite, 4 MiB L3-Cache) muss die Flat-Schwelle (wie auch das 8.192-Slot-Tail-Limit) jedoch als **Byte-Budget** statt als fixe Vektorzahl formuliert werden: 20k × 384 d SQ8 (7,68 MB) benötigen im Bandbreitenlimit 0,31–0,64 ms (hält p50 ≤ 1 ms), während 20k × 1024 d SQ8 (20,48 MB) auf 0,82–1,71 ms steigen. Ergänzend zeigt `FlatNav` (`arXiv:2412.01940`), dass die obere HNSW-Hierarchie ab d ≥ 32 keine p50-/p99-Latenzvorteile mehr gegenüber einem flachen NSW-Graphen liefert, sondern lediglich Bauspeicher bindet.

Eine genaue Speicherbilanz revidiert zudem Contextras Verwerfen von **RaBitQ (B4)**: Bei 10⁶ Chunks und modernen 768–1024-d-Embeddings überschreitet SQ8 das 512-MiB-Speichergate um das 1,7- bis 2,2-Fache. **Extended RaBitQ** (Gao et al., `arXiv:2409.09913`) und **Matryoshka Representation Learning (MRL)** (`arXiv:2205.13147`, `arXiv:2409.10173`) schließen diese Lücke, ohne DiskANN einzuführen.

Extended RaBitQ nutzt das höchstwertige Bit (MSB) per SIMD-FastScan zum sofortigen Verwerfen chancenloser Kandidaten und lädt die restlichen 3–4 Bit nur selektiv nach, wodurch es 4- und 8-Bit-LVQ sowie PQ/OPQ im QPS-Recall-Verhältnis übertrifft. Bei mehrsprachigen Matryoshka-Modellen wie `jina-embeddings-v3` (`arXiv:2409.10173`) bewahrt eine Kürzung von 1024 auf 512 bzw. 256 d (mit anschließender L2-Renormalisierung, `arXiv:2612.02432`) 99,7 % bzw. 99,0 % des Originalscores (63,35 → 63,16 bzw. 62,72). Contextras entkoppelter Flat-Tail + Hintergrund-Merge (B6) und Zero-Copy-`mmap`-Snapshot (B7) werden durch `FreshDiskANN` (`arXiv:2105.09613`), `SPFresh` (`arXiv:2410.14452`), `LSM-VEC` (`arXiv:2505.17152`) sowie `Cuthill-McKee`-Graph-Reordering für Cold-Start-I/O-Koaleszierung (`arXiv:2612.00002`) gestützt.

Gleichzeitig klären **B2, B3 und B8** Contextras zwei akuteste Recall-Befunde auf. Der Einbruch auf **0,436 Recall@10 nach 50 % Löschung** spiegelt das von Xiao et al. (`arXiv:2407.07871`) beschriebene _Unreachable Points Phenomenon_ wider: Werden Knoten durch lokales `partial_rebuild` ohne vollständige In-Neighbor-Reparatur abgetrennt, verliert der Graph seine Erreichbarkeit. Moderne Löschstrategien (`FreshVamana` mit α-RNG-`RobustPrune`, `CleANN` `arXiv:2507.19802` mit lazy 2-Hop-Konsolidierung bis zum Eagerness-Limit C, `SPatch` `arXiv:2512.18060`) halten den Recall stabil, wobei Tombstones im Greedy-Walk allerdings volle Rechenkosten verursachen (`arXiv:2606.18497`). Für Contextra liefert die **Deletion-Control-Formel** von Yamashita et al. (`arXiv:2512.06200`) das fehlende Rebuild-Kriterium:

$$\pi = \max_{R_s \ge \alpha} s \approx \frac{\alpha - R_0}{\Delta}$$

Liegt der Ziel-Recall α (hier 0,93) über der physischen Konvergenzgrenze θ (z. B. 0,816 auf SIFT1B), ist das Alternieren aus π logischen Löschschritten (praktisch ab ~15–30 % Tombstones) und einem Voll-Rebuild kostenoptimal (25 min vs. 54 min auf SIFT1B). Der niedrige Wert **0,604 auf Zufallsdaten (B3)** ist laut Elliott & Clark (`arXiv:2405.17813`) eine zwangsläufige Folge maximaler Local Intrinsic Dimensionality (LID) und kein Implementierungsfehler; umgekehrt zeigen dieselben Autoren, dass _dokument- oder kategorieweises Einfügen_ den HNSW-Recall auf realen Embeddings um **8 bis 12,8 pp** drückt — beim Rebuild sollten lebende Vektoren daher zufällig permutiert eingefügt werden. _Grenzen der Evidenz:_ Extended RaBitQ (`arXiv:2409.09913`) evaluiert Recall@100 statt Recall@10, und die AVX2-FastScan-Latenz gegenüber handoptimiertem SQ8 bei 100k × 384 d in Rust erfordert einen eigenen Mikrobenchmark.

### Block C: Gefilterte Vektorsuche

Contextras gemessene **809 µs bei 1 % Selektivität** (mehr als das Fünffache des 150-µs-Ziels) lassen sich anhand der Phasenübergangs-Analyse (`arXiv:2606.16341`, Juni 2026) und des ACORN-Papers (`arXiv:2403.04871`) mechanistisch auf zwei Ursachen zurückführen. Erstens liegt die korpusgrößenunabhängige Site-Percolation-Grenze eines HNSW-Graphen vom Grad M laut `arXiv:2606.16341` bei **σ_c ≈ 0,83 / M** — also bei **5,2 %** für M = 16 und **2,6 %** für M = 32. Bei σ = 1 % zerfällt der zulässige Subgraph in ACORN-1 (ohne Index-Expansion γ) in isolierte Inseln: ACORN-1 überprüft pro Hop O(M²) 2-Hop-Nachbarn gegen die Roaring-Bitmap (laut ACORN-Paper bis zu 5× langsamer als ACORN-γ und +151 % Distanzberechnungen auf SIFT1M) und fällt nach `ef` Pops trotzdem auf Plan (A) zurück — die Suche bezahlt also beide Pläne nacheinander. Zweitens liegt bei N = 100k und σ = 1 % (1.000 zulässige Vektoren = 384 KB SQ8) die reine Rechenzeit im Pre-Filter-Plan (A) unter 50 µs; eine tatsächliche Dauer von ~800 ns pro Vektor deutet stark auf unkoaleszierte Cache-Misses beim Random-Gather aus einem 38-MiB-Array ohne Software-Prefetch plus f32-Rescoring-I/O hin.

Zwischen den neueren Verfahren besteht ein klarer Speicher-vs.-Latenz-Trade-off: ACORN-γ (`arXiv:2403.04871`) schlägt ältere Baselines bei hoher Kardinalität um 30–50×, sprengt aber durch γ-fache Kantenexpansion und 9–53× längere Bauzeit Contextras 512-MiB-RAM-Budget. Spezialisierte Label-Graphen wie `Filtered-DiskANN` (nur OR-Prädikate) oder `UNG` (nur AND-Prädikate) scheitern an beliebigen booleschen ACL+Metadaten-Filtern (`arXiv:2601.01291`, `arXiv:2507.21989`). Die praxistauglichste Alternative ohne Index-Expansion ist **FAVOR** (`arXiv:2605.07770`): Es nutzt den unveränderten Standard-HNSW-Graphen, lenkt die Suche durch eine _Exclusion-Distance_ über unzulässige Brückenknoten hinweg und kombiniert dies mit einem Selektivitäts-Selektor für Pre-Filtering (1,3–5× höhere QPS bei 95 % Recall@10 gegenüber filter-agnostischen Verfahren). Gleichzeitig belegt `arXiv:2606.16341`, dass die Post-Filter-Klippe bereits bei **σ ≈ k / K** liegt (ca. 15–20 % statt Contextras starrer 50-%-Grenze), solange bei negativ korrelierten Filtern (`arXiv:2403.04871`, `arXiv:2509.07789`) ein iterativer Overfetch-Fallback greift.

Für **bitemporale Zeitstempel-Filter (C4)** stellt `arXiv:2605.26474` (`MSTG`, 2026) klar, dass Intervall-Prädikate (`valid_from ≤ t_q < valid_to`) dem Problem **Timestamp ANN (TSANN)** entsprechen, nicht 1D-Range-Filtering (`SeRF` SIGMOD'24, `iRangeGraph` `arXiv:2409.02571`, `WoW` `arXiv:2508.18617`). Zwar beschleunigen dedizierte Zeitgraphen (`TS-Graph` ICDE'25, `MSTG` 925,8 vs. 238,9 QPS) reine Zeitstempel-Queries stark, doch bei kombinierten ACL-, Mandanten- und Zeitfiltern auf ≤ 1M Chunks bleibt Contextras Roaring-Bitmap-Schnitt plus Pre-Filter/`FAVOR` speicher- und wartungsärmer. _Grenzen der Evidenz:_ Die meisten FANNS-Benchmarks (`YFCC-10M`, `LAION-1M`) messen Millionen-Skalen auf Server-CPUs; exakte Übergangsschwellen für 100k × 384 d auf 4-Kern-AVX2 müssen lokal gegen das Prefetch-optimierte Pre-Filter-Gather kalibriert werden.

### Block D: Lexikalische Suche und deutsche Sprache

Auf deutschsprachigen Unternehmenskorpora (Verträge, AGB, Paragraphen, Aktenzeichen, lange Komposita) übernimmt der lexikalische Kanal drei tragende Rollen: exakte Kennungsdiskriminierung (`arXiv:2611.19418`), Offline-Betrieb ohne Embedder und robuste Abwehr gegen Vektor-Poisoning (Block J). Grundlagenarbeiten (Braschler & Ripplinger 2004; Hollink et al. 2004) sowie eine neuere Fachtext-Auswertung (`arXiv:2602.03731`) bestätigen konsistente BM25-Gewinne durch **Decompounding (D1)**, solange das unzerlegte Vollwort als eigener hoch-gewichteter Term im Index bleibt. Contextras lexikonbasierte Zerlegung lässt sich mit geringem Aufwand um ein statistisches Zeichen-N-Gramm-Fallback nach **CharSplit** (Tuggener 2016: ~95 % Head-Accuracy auf GermaNet, 91,4 % OOD, kombiniert 95,7 %) ergänzen, ohne ein neuronales Zerlegungsmodell wie `CompoundPiece` (`arXiv:2305.14214`) zu betreiben. Ob Decompounding auch im **Dense-Input (D2)** hilft, ist empirisch ungeklärt; die asymmetrische Beobachtung aus `SelRoute` (`arXiv:2604.02431`: Vokabular-Anreicherung hilft BM25, verschlechtert aber Dense-Embeddings) spricht vorläufig gegen Zerlegung vor dem Bi-Encoder (Exp-D2).

Für **kurze Chunks und Rechtsdokumente (D3, D6)** liegen die empirischen BM25-Optima unter den klassischen Defaults (1,2 / 0,75): Auf dem deutschen Rechtsdatensatz `GerDaLIR` erzielt k1 = 0,51, b = 0,72 die besten Passagen-Werte (nDCG@20 0,417 vs. 0,409), während Anserini/BEIR k1 = 0,9, b = 0,4 und MS MARCO 0,82 / 0,68 nutzen. Bei BM25F weist eine juristische Evaluation (ACL NORA 2026) darauf hin, dass unsauberes Wiederholen von Feldern im Rechtsbereich sogar −1,73 pp Recall@10 kosten kann (77,82 % vs. 79,55 %, p = 0,0134); getrennte Robertson-BM25F-Längennormalisierung je Feld ist daher zwingend. Für Paragraphen, IBANs und Aktenzeichen unterstreicht `arXiv:2605.18561`, dass generische Tokenizer die Hauptfehlerquelle darstellen („tokenization is the first fix“): Eine Dual-Emission-Stufe (kanonisches Atom-Token wie `§4_abs2` oder `de893704...` plus Teil-Tokens, ausgenommen von Stemming/Decompounding) schließt diese Lücke.

**Learned Sparse Retrieval (D4)** und **Block-Max WAND (D5)** fallen unter Contextras Randbedingungen klar ab. Zwar erzielt `MILCO-560M` (`arXiv:2510.00671`) im Mehrsprachigen starke 61,4 nDCG@10 auf MIRACL-de (+34,1 % über BGE-M3 Sparse) und ist nach Pruning auf 30 Dimensionen 3× schneller als Qwen3-0.6B HNSW, doch auf einer 4-Kern-CPU scheitern LSR-Modelle an doppeltem Ingest-Aufwand, schlechter CPU-Query-Latenz (`arXiv:2409.06464`: SPLADE++ ONNX 23 QPS vs. BM25 360 QPS; `arXiv:2505.15070`: SPLADE-doc bis 87,7 ms) und dem Verlust des modellfreien BM25-Fallbacks. Bei der Posting-Auswertung widerlegt `arXiv:2611.28555` (`abc`, 2026) den pauschalen Nutzen von Block-Max-Pruning auf kleineren Indizes: Lucenes Block-Max-MaxScore-Pruning ist dort bis zu 2,7× langsamer als dessen eigene exhaustive Auswertung, während L1-cache-residentes TAAT (`abc-bmms`) 13–55× schneller als Lucene läuft; für k_pool ≥ 50 ist MaxScore oder cache-residentes TAAT daher BMW überlegen.

Den größten unmittelbaren Qualitätshebel im gesamten Themenblock liefert der **Embedder-Vergleich für Deutsch (D7)** aus dem 9-Sprachen-Benchmark `arXiv:2609.12913v1` (Sep. 2026) über 16 kompakte (< 1B) Modelle auf sechs deutschen MTEB-Tasks (u. a. GermanQuAD, GermanDPR, GerDaLIR):

_Grenzen der Evidenz:_ `arXiv:2609.12913` misst FP16/BF16-Scores über 6 öffentliche DE-MTEB-Tasks, nicht aber GGUF-Quantisierungsverluste (Q8_0/Q4_K_M) und CPU-Ingest-Durchsätze (Dok./s) unter Ollama/`llama.cpp`. Vor einer Umstellung des Defaults sind daher Lizenz, lokale GGUF-Verfügbarkeit und CPU-Geschwindigkeit der Spitzenkandidaten (`EuroDense-435M`, `Snowflake-Arctic-Embed-L-v2.0`, `Jina-Embeddings-v5-Text-Small`, `EmbeddingGemma-300M`) gegen `Qwen3-Embedding-0.6B` lokal zu prüfen.

### Block E: Chunking, Kontextkonstruktion und Token-Budget

Die Studienlage 2024–2026 bestätigt Contextras deterministisches, LLM-freies Chunking — legt aber eine merkliche Verkleinerung der Chunkgröße und den Verzicht auf Overlap nahe. Sowohl die Grid-Evaluation `arXiv:2601.14123` als auch `arXiv:2410.13070` zeigen, dass **Semantic Chunking** seine hohen Rechenkosten nicht rechtfertigt und **0 % Overlap** ohne Qualitätsverlust Indexspeicher spart. Zugleich entsprechen Contextras 300–450 deutsche Wörter bei einer germanischen Tokenizer-Fertilität von 1,7–1,9 Tokens/Wort (`arXiv:2605.24718`) rund **510–855 Tokens** und liegen damit weit über dem in `arXiv:2601.14123` ermittelten Optimum von **150–300 Tokens** (entsprechend ca. 120–200 deutschen Wörtern). Zu große Chunks verknappen vor dem „Context Cliff“ (~2.500 Tokens) die Zahl der unabhängigen Evidenzstellen. Proposition-Indexing (`Dense X Retrieval`, `arXiv:2312.06648`: +10–25 % relativer Recall@5 auf SQuAD/EntityQuestions) erfordert ein Ingest-LLM und ist auf lokaler CPU nicht tragbar.

Hervorragend gestützt ist Contextras Überschriftenpfad-Strategie (**E2**): In der kontrollierten Studie `arXiv:2610.10170` übertreffen struktur-ausgerichtete Chunks mit deterministischem Überschriftenpfad die Anthropic-LLM-Kontextualisierung auf beiden Korpora signifikant (+0,022 cov-nDCG@10 auf Wikipedia-FA, +0,012 auf QASPER; Holm-korrigiert) und sind unter realen Kontextbudgets strikt überlegen. Dass lesbare Dokument-Präfixe sowohl dem Embedding (+0,106 nDCG@10 auf ConTEB) als auch einem späteren Reader/Reranker (+0,046 nDCG@10) helfen, belegt `arXiv:2611.34366` — für Unternehmensverträge reicht dafür ein billiges deterministisches Präfix (`[Vertragstitel | Partei/Aktenzeichen | Stand | Überschriftenpfad]`). **Late Chunking (E3)** (`arXiv:2409.04701`) fällt dagegen aus drei Gründen heraus: fehlende deutsche und CPU-Benchmarks, ein Einbruch um −21 nDCG@10 auf CovidQA ohne Spezialtraining (`arXiv:2505.24782`), fehlende Nutzbarkeit für BM25/Reader (`arXiv:2611.34366`) sowie Inkompatibilität mit der Ollama-Embedding-API.

Beim **Packing (E4–E8)** ist MMR mit λ ≈ 0,7 (`arXiv:2407.04573`, `arXiv:2604.02554`) gegenüber k-DPP ein ausgewogener Kompromiss, sollte aber im `score / token_cost`-Knapsack um den submodularen Guard `max(Greedy_density, Greedy_raw_score)` ergänzt werden. Bei **extraktiver Kompression (E7)** bestätigt der 30.000-Query-Benchmark `arXiv:2604.02985`, dass `LLMLingua`/`LLMLingua-2` erst ab > 5k Tokens maximal 18 % End-to-End-Speedup bringen (darunter überwiegt der Kompressions-Overhead), und `Provence` (`arXiv:2501.16214`, 49 % Reduktion) ist englisch-only; Contextras leichtes lexikalisches Satzfenster bleibt daher überlegen. Drei Fragen in Block E sind auf lokaler CPU für Deutsch hingegen **ungeklärt**: erstens ob `EdgesFirst` bei lokalen 3–14B-Modellen im kurzen 1,5k–3k-Kontext noch gegen kausale Positionsverluste (`arXiv:2601.14152`, `arXiv:2404.06654`, `arXiv:2410.10813`) hilft (Exp-E5); zweitens ob `StableFirst` unter `llama.cpp`-Exact-Prefix-Caching reale CPU-TTFT spart, da unsortiertes RAG laut `arXiv:2511.03475` nur 4,6–5,5 % Hit-Rate erreicht und GPU-Splicing-Systeme (`CacheBlend`, `RAGCache`, `TurboRAG`) nicht ohne Engine-Umbau übertragbar sind (Exp-E6); und drittens wie stark `ceil(chars / 3,6)` auf deutschen Rechtstexten bei Llama-3, Qwen2.5/3 und Mistral abweicht, da `arXiv:2605.24718` nur die germanische Fertilität (1,7–1,9 Tokens/Wort) berichtet, während extreme Modellunterschiede (+60 % für Qwen3 in `arXiv:2605.14890`) auf anderen Sprachen gemessen wurden (Exp-E8).

### Block F: Graph-gestütztes Retrieval

Die kritischen Re-Evaluationen 2025–2026 stützen Contextras Entscheidung, den Graphen standardmäßig ausgeschaltet zu lassen und Leiden/Louvain sowie Community-Summaries zu verwerfen. In der 242-Run-Faktorstudie `arXiv:2610.29722` wurden 63 geplante GraphRAG-Konfigurationen abgebrochen, nachdem die isolierte Ablation **keine messbare nDCG@10-Verbesserung bei rund doppelter Latenz** zeigte. In `arXiv:2607.26497` übertrifft reines BM25 (74,7 bei 2,9M Tokens) `HippoRAG 2` (66,2 bei 10,7M Tokens), während `arXiv:2611.11010` Query-Latenzen von 0,81 s (`LightRAG`), 1,56 s (`HippoRAG 2`) bis 1,96 s (`fast-graphrag`) misst — um zwei Größenordnungen über Contextras 8-ms-Ziel. Auf Seiten-Retrieval schlägt modernes Embedding-RAG (`voyage-3-large`, 99,4 % Top-10) GraphRAG deutlich (`arXiv:2509.16780`). Zudem zeigt `arXiv:2609.31663` für kleine LLMs bei der Entitäts- und Relationsextraktion F1-Werte von höchstens ~50 %, und `FineREX` (`arXiv:2606.19710`) dokumentiert ohne juristisches Fine-Tuning 17,78 % Duplikatknoten und starken Legal Noise.

Sollte der optionale Graph-Pfad in Contextra jemals für Multi-Hop-Querverweise aktiviert werden, liefert **SPRIG** (Wang, `arXiv:2602.23372`) das einzige CPU-kompatible Architekturmuster: Ein LLM-freier Entitäts-Dokument-Kookkurrenzgraph (analog zu Dependency-Parsing in `arXiv:2507.03226`) indiziert in **0,042–0,047 ms/Dokument** (10–60× schneller als dichte Embeddings) und hebt Recall@10 auf echten Multi-Hop-Bridge-Fragen (`2WikiMultiHopQA`) um **+9,7 pp** (0,697 → 0,794; sogar über `RRF + Cross-Encoder` mit 0,701). Entscheidend für Frage **F3** ist dabei ein fundamentaler Konstruktionsfehler in Contextras aktueller Graph-Anbindung: Parallele Fusion von `RRF + PPR` (wie `w_graph = 0,35`) **verschlechtert** das Hybrid-Ergebnis massiv (−6,9 pp R@10 auf HotpotQA, −9,5 pp auf 2WikiMultiHopQA), weil ungeerdete Graph-Scores Rauschen einspeisen; erst **RRF-geseedetes PPR (`GraphRRF`)** mit Damping α = 0,15, T = 5 Iterationen und Hub-Dämpfung df(e)^(−0,5) liefert den Gewinn. Für deutsche Verträge wären explizite deterministische Kanten (Paragraphen- und Anlagenverweise, `SUPERSEDES`) deutlich rauschärmer als OpenIE. _Grenzen der Evidenz:_ `arXiv:2602.23372` berichtet Recall@10, Hit@10 und MRR (kein nDCG@10) auf englischen Wikipedia-Multi-Hop-Sets; Evidenz auf deutschen Unternehmensverträgen fehlt.

### Block G: Agentengedächtnis, Zeit und Aktualität

Block G löst das Rätsel hinter Contextras extrem niedrigem LoCoMo-Wert (**Recall@5 = 0,0045, MRR = 0,0022** bei gleichzeitig starken 0,786 Accuracy auf `LongMemEval_s`). Die reine CPU-Retrieval-Evaluation von Lysenstøen (`arXiv:2606.04194`, Juni 2026) etabliert reproduzierbare Baselines auf LoCoMo (`arXiv:2402.17753`, 1.978 QA-Paare über 10 getrennte Dialoge, Gold-Relevanz auf Session-Ebene) und trennt sauber zwischen _Retrieval-Einheit_ (Session) und _Scoring-Interaktion_ (Session-Mean-Pool vs. Turn-Level-Max-Sim).

Dass selbst unkalibriertes BM25 auf LoCoMo **0,833 Recall@5** (0,640 Hit@1) erzielt, bestätigt zweifelsfrei einen Adapter- oder ID-Mapping-Fehler in Contextras LoCoMo-Harness (typischerweise gemeinsames Indexieren aller 10 Konversationen statt per-Conversation-Evaluation oder fehlende Rückabbildung von Chunk-IDs auf LoCoMo-Session- bzw. `dia_id`-Turn-IDs). Darüber hinaus zeigt `arXiv:2606.04194` (in Einklang mit `LongMemEval`, `arXiv:2410.10813`, das Round-Granularität empfiehlt), dass feingranulares Turn-Indexing mit **Max-Sim-Aggregation auf Session-Ebene** gegenüber Session-Mean-Pooling +13,5 bis +23,7 pp Hit@1 einbringt.

Bei **Konflikten und Bitemporalität (G2–G3)** schneidet Contextras Architektur hervorragend ab: `MemConflict` (`arXiv:2605.20926`, Mai 2026) demonstriert, dass implizite LLM-CRUD-Speicher (`Mem0`: 0,1224 Dynamic AA) bei zeitlich aktualisierten Fakten massiv scheitern, während passive Retention ohne Demotion (`MemGPT`/`MemoryOS`) zu „staleness re-entry“ führt (`arXiv:2609.25054`). Explizites `SUPERSEDES` plus bitemporale Gültigkeit (wie in `Zep/Graphiti`, `arXiv:2501.13956`, und `TG-RAG`, `arXiv:2510.13590`) ist Zeit-Decay-Heuristiken klar überlegen, sollte jedoch beim Ingest durch ISO-Auflösung relativer Datumsangaben ergänzt werden (da `TimeQA`, `arXiv:2108.06314`, bei impliziten Zeitbezügen −15 % Einbruch misst).

Zwei verworfene Funktionen aus Block G verdienen hingegen eine gezielte Rückkehr. Erstens liefert **Score-Geometrie-Abstention (`GeneralQPP`, `arXiv:2609.11646`, Sep. 2026)** eine kostengünstige Lösung für das ≥ 20-%-Unanswerable-Goldset (G4): Während ein schlichter Max-Score nur 0,593 AUROC und ein lokaler LLM-Judge nur 0,649 AUROC erreichen, steigern 24 nicht-lexikalische Verteilungs-Features (Gap Concentration `(top1 − top2) / (top1 − top10)`, Bimodal Gap `mean(top3) − mean(10..30)`, Decay-Slope, 2. Ableitung) die AUROC auf **0,856 in-domain**; die kompakte 13-Feature-Variante (`S1-Lean`) erreicht **0,782 in-domain** und **0,719 Cross-Domain (LODO)**, ohne Dokumenttext zu lesen. Ein daraus abgeleitetes Refusal-Signal hebt die LLM-Enthaltung auf unbeantwortbaren Fragen bei `Qwen3-8B/32B` von 23 % auf 97 % (`arXiv:2610.05348`). Zweitens zeigt `arXiv:2605.09611` für **Deduplikation (G5)**, dass das Zusammenklappen redundanter Treffer im RAG-Output auf revisionslastigen Korpora **14,1–72,0 % der Prompt-Bytes** ohne Qualitätsverlust über vier LLMs entfernt (800 Frage×Vendor-Paare, Wilson-95-%-UCL 1,40–4,34 % < 5 % MAT). Da destruktive Index-Deduplikation (`arXiv:2607.24332`: 8,4–9,8 % Drop) bei Unternehmensverträgen verschiedene ACL-Sichten oder feine Abweichungen zerstören kann, gehört Deduplikation strikt in das Query-Time-Packing. _Grenzen der Evidenz:_ `GeneralQPP` wurde auf Vision-Dokumenten (ViDoRe) und einem tschechischen Regulierungs-Korpus (SÚJB) trainiert — nah an deutschen Richtlinien, aber auf kombinierten BM25+Dense-CC-Scores noch empirisch zu kalibrieren.

### Block H: Storage-Engine, Konsistenz und Absturzsicherheit

Die Crash-Konsistenz-Literatur — `ALICE` (OSDI 2014), „fsyncgate“ (Rebello et al., ATC 2020 / TOS 2021) und Jeons APFS-Studie (`arXiv:2511.18323`) — definiert drei zwingende Implementierungspflichten für Contextras Multi-Plattform-Engine (H1). Auf macOS/APFS stürzen unsynchronisierte Checkpoints bei Crash-Injection zu 100 % ab (0/430 Survival), während `fsync(file) → rename → fsync(parent_dir)` (`atomic_dirsync`) 400/400 Konsistenz bei p50 = 4,55 ms und p99 = 22 ms erreicht. Da POSIX `fsync()` auf macOS den Laufwerks-Write-Cache nicht zwingend leert, ist dort für harte Stromausfall-Durability `fcntl(fd, F_FULLFSYNC)` und auf Windows/NTFS `FlushFileBuffers` einzusetzen. Ebenso kritisch ist das Verhalten nach einem `EIO`-Fehler von `fsync()` unter Linux/ext4: Da der Kernel betroffene Page-Cache-Seiten als sauber markiert, darf ein fehlgeschlagenes `fsync()` niemals still wiederholt werden, sondern muss sofort ein Fail-Stop/Read-Only-Fallback auslösen. Contextras dreistufige WAL-Klassifikation (H2) steht im Einklang mit modernen Rust-WAL-Befunden (`arXiv:2507.13062`: MessagePack + Checksumme erkennt 100 % der Wert- und Strukturkorruptionen bei 2,8–3,8 Mio. Rec/s und striktem Halt-on-Error, während Plain-JSON Wertfehler still übersieht) sowie der Praxis von WAL-Torn-Write-Schutz (`arXiv:2608.11241`, `arXiv:2605.31097`); als Härtung sollten `commit_seq` und Byte-Offset in die AES-256-GCM-SIV-AAD eingebunden werden. Die einheitliche MVCC-Sichtbarkeitstabelle (`ins_seq ≤ s < ret_seq`) über alle Indizes hinweg entspricht dem modernen Architekturstandard hybrider Engines (`VBASE` OSDI 2023, `Manu` `arXiv:2206.13843`, `Rewind-HNSW` `arXiv:2612.03064`).

Contextras Leistungsrückstand gegenüber dem Copy-on-Write-B-Tree `redb` (`range_scan` 3,83× langsamer, `lsm_open_close` 50,5 ms statt 5 ms, ungecachter SST-Point-Get 9,4 µs statt 2 µs) adressieren die Blöcke **H4–H7** gezielt. Lange Open-Zeiten von 50,5 ms deuten auf synchrones Einlesen aller SST-Footer, Indizes oder Bloom-Filter hin und lassen sich durch Zero-Copy-`mmap` der unveränderlichen SST-Metadaten (lazy on-demand Paging) auf wenige Millisekunden drücken. Die 9,4 µs beim Punktzugriff weisen auf zu große verschlüsselte/komprimierte Blöcke (16–64 KiB statt 4 KiB mit Hardware-AES-NI) oder zu viele überlappende L0-Runs hin. Beim `range_scan` zwingt der K-Way-Merge über viele LSM-Runs den Durchsatz hinter `redb`; hier eliminieren korrelationsrobuste Range-Filter wie **Grafite** (`arXiv:2311.15380`: garantierte FPR ≤ ℓ / 2^(B−2)) oder **Memento Filter** (`arXiv:2408.05625`) unnötige SST-Seeks bei leeren/kurzen Bereichen, während **REMIX** (`arXiv:2010.12734`) oder strikteres L0-Leveling lange Scans nahe an B-Tree-Tempo heranführt.

Für die ungemessene 30-%-Compaction-Schwelle (H5) liefert **Lethe/FADE** (`arXiv:2006.04777`) das belastbarere Dual-Kriterium aus Tombstone-Alter (TTL-SLA) und Tombstone-Dichte: Schon bei 10 % Deletes steigt der Read-Durchsatz um 1,17–1,4× bei 2,1–9,8× geringerer Space Amplification (gegen 4–25 % mehr Write Amplification). Im Cache (H6) ist **SIEVE** (NSDI 2024: 13–18 % weniger Misses als LRU, > 2× Durchsatz bei 16 Threads) ideal für Posting-Listen, leidet aber bei kleinen Block-Caches (1–10 % Working Set, wo 72–88 % der Objekte One-Hit-Wonders sind) unter Scan-Pollution; eine 10-%-Probation-Queue nach **S3-FIFO** (SOSP 2023) bzw. **DT-SIEVE / S3-FIFO-SIEVE** (`arXiv:2610.21035`: +6,2 bis +27,7 % höhere Hit-Rate auf Meta-Traces) behebt dieses Defizit. Zur Einhaltung des p99-Ziels (≤ 2× Leerlauf während Compaction, H7) kombinieren **SILK** (ATC 2019), **ADOC** (FAST 2023: −8,7 % Stall-Dauer auf SATA-SSD) und **vLSM** (`arXiv:2407.15581`: kleine SSTs kappen Compaction-Ketten) I/O-Rate-Limiting mit Compaction-Preemption. Für die Verifikation (H8) empfiehlt sich eine dreistufige Rust-Pipeline aus FoundationDB-artigem VFS-DST (`arXiv:2607.13276`), `Loom`/`Shuttle` (`arXiv:2501.12618`, `arXiv:2607.21530`) und `CrashMonkey`/`Pathfinder` (`arXiv:2406.09649`, `arXiv:2503.01390`). _Grenzen der Evidenz:_ `REMIX` und `vLSM` wurden an Multi-GB-RocksDB-Workloads gemessen; bei Contextras ≤ 10⁶-Metadaten-Größe dürfte das Senken der L0-Tiefe plus 4-KiB-Blöcke und mmap-Footer vor einem vollen REMIX-Umbau den Hauptteil des Rückstands schließen.

### Block I: Löschen, Privatsphäre und Informationslecks

Aktuelle Sicherheitsstudien bestätigen Contextras strenges physisches `erase` (G3) als zwingend erforderlich, legen aber die Neubewertung von **Krypto-Shredding (I1)** nahe. Dass Embeddings nach dem Löschen des Textes keineswegs anonym sind, belegen Chen, Lent & Bjerva (`arXiv:2401.12192`, ACL 2024) direkt für **Deutsch** (auf `multilingual-e5-base`): `Vec2Text` rekonstruiert 32-Token-Texte mit **69,55 BLEU, 87,80 ROUGE und 47,4 % Exact Match** (bei 64 Tokens noch 55,73 BLEU / 80,87 ROUGE / 30,8 % EM). Noch direkter trifft **Ghost Vectors** (`arXiv:2606.18497`, Juni 2026) Contextras SQ8-Design: In gängigen HNSW-Systemen bleiben soft-gelöschte Vektoren auf Disk lesbar, und **SQ8 bewahrt 93 % der Float32-Rekonstruktionsqualität** (ROUGE-L 0,193 vs. 0,207; PQ32 78 %, Binary 59 %). Physisches Neuschreiben der Vektorsegmente und HNSW-Snapshots bei `erase` ist damit unverzichtbar.

Auf SSD-Ebene bleiben jedoch selbst nach G3-Neuschreiben physische Flash-Reste im FTL/Over-Provisioning zurück: Wei et al. (FAST 2011) stellten nach 1–100× Software-Überschreiben noch 0,01–87 % der Daten wieder her, und ATA Secure Erase funktionierte nur auf 4 von 7 prüfbaren SSDs zuverlässig. Mit Contextras aktuellem Einzel-DEK bleiben alle älteren Chiffretexte in SSD-Restblöcken, APFS-Snapshots oder Backups dauerhaft entschlüsselbar. **Epoch Key Rotation** (`arXiv:2606.18497`: 0 % PII-Recovery in 2,5 ms für 500 gelöschte Vektoren inklusive ECDSA-Löschbeweis) sowie _Puncturable PRFs_ (`arXiv:2611.18133`, vermeidet Schlüssel-Explosion pro Dokument) zeigen, wie Krypto-Shredding mit überschaubarem Aufwand (M) genau diese SSD- und Backup-Lücke schließt.

Bei **Seitenkanälen (I3)** schließen Contextras Pre-Filtering und die ACL-gefilterte Berechnung von `N, df, avgdl` den klassischen DF-Seitenkanal (Wang et al., IEEE S&P 2017) sowie moderne Klartext-Angriffe gegen Post-Filtering (`arXiv:2608.11730`); nur gegen feine Timing- oder globale SQ8-Skalen-Seitenkanäle zwischen konkurrierenden Mandanten helfen physisch getrennte Sammlungen. Bei der **PII-Erkennung (I4)** fehlt eine kontrollierte deutsche arXiv-Vergleichsstudie zwischen reiner Prüfziffer-Regex und ML-NER. ISO-Prüfziffern (IBAN MOD 97-10, Steuer-IdNr. MOD 11,10) liefern für strukturierte Kennungen nahezu fehlerfreie Präzision bei Mikrosekunden-Kosten, übersehen aber Namen, Adressen und OCR-Fehler; hybrides Regex+ML (`RECAP`, `arXiv:2510.07551`: +82 % F1 über NER, Recall 0,605 vs. 0,362) oder spezialisiertes NER (`Protegrity-PII`, `arXiv:2610.30518`: 0,910 Recall / 0,902 Präzision bei 0,49 s/Text) eignet sich daher als optionales Anonymisierungs-Modul, nicht als Standard-Ingest-Blocker. **Machine Unlearning (I5)** ist bei eingefrorenen externen Modellen nicht erforderlich (`arXiv:2410.15267`, `arXiv:2602.17692`), da G3-`erase` samt Index-Rebuild den Dateneinfluss vollständig entfernt. _Grenzen der Evidenz:_ `Vec2Text` (`arXiv:2401.12192`) evaluiert 32–64-Token-Passagen; bei längeren 200-Wort-Chunks sinkt der wörtliche Exact Match, doch sensible Entitäten bleiben gemäß `arXiv:2606.18497` dennoch extrahierbar.

### Block J: Sicherheit von RAG

Für die indirekte **Prompt-Injection-Abwehr (J1)** zeigt Microsofts **Spotlighting**-Studie (Hines et al., `arXiv:2403.14720`) eine klare Grenze von Contextras aktuellem Delimiter-Ansatz: Zufällige Begrenzungsmarken allein halbieren die Attack Success Rate (ASR) auf GPT-3.5-Turbo lediglich von ~60 % auf **~30 %**. **Datamarking** (Einfügen eines seltenen Markers in den ungetrusteten Dokumentblock) reduziert die ASR hingegen auf **1,0 % (GPT-4) bzw. 3,1–8,0 % (GPT-3.5)** ohne messbaren Utility-Verlust (während Base64-Encoding die Antwortqualität schwächerer Modelle deutlich verschlechtert). Nahezu 0 % ASR erreichen erst trainingsbasierte LLM-Verteidigungen wie `StruQ` (`arXiv:2402.06363`), `SecAlign` (`arXiv:2410.05451`) und `Instruction Hierarchy` (`arXiv:2404.13208`). Da Contextra das Reader-LLM nicht trainiert, sollte der MCP-Kontext-Formatter zusätzlich zu den 16-Hex-Marken (a) alle Chat-/Control-Tokens (`<|eot_id|>`, `<|start_header_id|>`, `[INST]` etc.) rekursiv strippen (`Meta SecAlign`, `arXiv:2507.02735`) und (b) für als `taint: suspicious` oder extern markierte Chunks optionales **Datamarking** aktivieren.

Beim **Corpus Poisoning (J2)** erweist sich Contextras Hybrid-Retrieval als besonders kostengünstige Verteidigung: Während reines Dense Retrieval gegen `PoisonedRAG` (`arXiv:2402.07867`) und `BadRAG` (`arXiv:2406.00083`, bis zu 98,2 % ASR bei 0,04 % Poison laut Survey `arXiv:2506.00054`) hoch verwundbar ist, bleibt BM25 gegen solche Angriffe bei 0,000 ASR (`arXiv:2607.26339`). `Semantic Chameleon` (Thornton, `arXiv:2603.18034`, März 2026) zeigt, dass Hybrid-Retrieval (α ∈ {0,3; 0,5; 0,7}) gradientengeführtes Poisoning von **38,0 % auf 0 % ASR** (χ² = 21,05, p < 10⁻⁶, Cohen's h = 1,33) und adaptive Keyword-Injektion auf **0 %** reduziert; erst gemeinsame Sparse+Dense-Optimierung erreicht 20–44 % ASR. Ergänzend schützt Contextras `max 3 Chunks/Dok`-Limit gegen Dominanz einzelner vergifteter Dokumente.

Gegen den Ausbau von **ML-basierten Injektions-Detektoren (J3)** beim Dokumenten-Ingest liefert **PIDS-Bench** (`arXiv:2609.15017`, Sep. 2026) deutliche Gegen-Evidenz: Auf sicherheitsnahen und juristischen Hard-Benign-Texten (die reguläre Wörter wie _directives/instructions/system_ enthalten) produzieren DeBERTa-v3-FT **38,25 % FPR** (min. 22,6 %), DistilBERT **47,02 % FPR** (bei nur 0,435 Code-Recall) und TF-IDF+LogReg **25,2 % FPR im Recht**; kein getesteter Detektor erreicht F1 ≥ 0,95 bei FPR ≤ 10 %. Cross-Benchmark-Transfer fällt auf 2 % TPR bei 1 % FPR (`arXiv:2610.03448`), und Praxisberichte (u. a. ein GitHub-Issue zu ProtectAI LLM-Guard) melden gehäufte Fehlalarme englisch trainierter Scanner auf regulären deutschen Texten. Contextras leichtes heuristisches `taint: suspicious`-Flag darf Dokumente daher nicht hart blocken, sondern sollte verschärftes Datamarking triggern. _Grenzen der Evidenz:_ Auf kleineren Open-Weight-LLMs reduziert Spotlighting die ASR schwächer als auf GPT-4 (z. B. Falcon: 84,9 % → 35,1 % in `arXiv:2512.08417`).

### Block K: Evaluation und Messmethodik

Block K deckt das schwerwiegendste methodische Risiko in Contextras Entwicklungsprozess auf: Das aktuelle Freigabe-Gate blockiert rechnerisch echte Verbesserungen und testet auf einer zu kleinen Korpusskala. Nach Urbano, Lima & Hanjalic (`arXiv:1905.11096`, SIGIR 2019) ist der **gepaarte t-Test** (oder exakte Permutationstest) sowohl dem Bootstrap-Shift-Test (erhöhte Typ-I-Fehlerrate) als auch Wilcoxon/Sign-Tests (zu geringe Power) klar vorzuziehen. Eine exakte Power-Analyse für Contextras Zielgröße Δ = 0,02 nDCG@10 über realistische gepaarte Standardabweichungen (SD_diff ∈ [0,10; 0,20]) legt das Stichprobenproblem offen:

Erschwerend kommt der Skalierungseffekt aus `arXiv:2610.29722` hinzu: Die Rangfolge von RAG-Konfigurationen kippt zwischen 5K und 200K Dokumenten (**Rank-Flip ab 25K**, −13,7 % nDCG@10 Differenz bei 200K). Ein 200-Dokument-Goldset eignet sich daher nur als CI-Smoke-Test; tragfähige Architektur-Gates erfordern einen Hintergrundkorpus von ≥ 25K–100K Dokumenten, mindestens 300 beantwortbare Queries im Unternehmens-Goldset (plus ~75 unbeantwortbare für G4-AUROC), einen gepaarten t-Test (p < 0,05) sowie eine **Non-Inferiority-Regel** (keine Regression > −0,02) auf dem kleinen 60-Query-Code-Goldset statt einer doppelten +0,02-Hürde.

Bei **LLM-as-a-Judge (K2)** bestätigen `UMBRELA` (`arXiv:2406.06519`) und `arXiv:2309.10621` zwar gute System-Ranking-Korrelationen, doch `arXiv:2502.13908`, `arXiv:2602.17170` und `arXiv:2601.01751` zeigen Zirkularität, Overrating und Position-Bias (Gwet's AC1 statt Cohen's κ bei starker Klassen-Unwucht). Der robuste Ausweg ist **ARES / Prediction-Powered Inference (PPI)** (`arXiv:2311.09476`) mit zwei verschiedenen Judges und menschlicher Validierungs-Stichprobe (Exp-K2). Für **ANN-Recall (K3)** ist exaktes k-NN über P_live ∩ P_σ auf realen Embeddings inklusive Tie-Toleranz (`arXiv:2606.04522`) und projekt-/region-korrelierter Löschung verpflichtend. Bei **Laptop-Latenz-Benchmarks (K4)** liegt Contextras 85-°C-Grenze oberhalb des realen mobilen Throttling-Beginns (75–80 °C laut `arXiv:2604.09048`, `arXiv:2609.11932`); zudem verhindern erst ein **Open-Loop-Generator** (gegen Coordinated Omission, `arXiv:2606.01183`, TailBench) und nicht-parametrische Perzentil-KIs (`CONFIRM`, `arXiv:2410.11554`) verzerrte p95-/p99-Werte. Schließlich zeigt `arXiv:2610.29722` für **K5**, dass Retrieval-nDCG@10 und `RAGAS`-Faithfulness verschiedene Pipeline-Komponenten widerspiegeln (Retrieval-Gewinne komponieren sub-additiv: +47 % → +17 %) und daher als getrennte Tracks reportet werden müssen; die beste Korrelation mit Retrieval-Recall/Referenzscores liefern `RAGChecker Claim Recall` (~0,7) und `DeepEval Contextual Precision` (> 0,5, `arXiv:2607.07302`) sowie `ARES Context Relevance`.

## 4. Experimentplan für alle ungeklärten Fragen

Für jede der sechs in Abschnitt 2 als **ungeklärt** markierten Fragen (**A4, D2, E5, E6, E8, K2**) spezifiziert der folgende Plan ein reproduzierbares lokales Experiment auf Contextras Referenz-Hardware (AMD Ryzen 5 3500U, CPU-Governor gepinnt, Temp-Gate ≤ 70 °C, kein Swap). Alle Retrieval-Experimente nutzen das statistisch korrigierte Protokoll aus Block K (gepaarter t-Test, α = 0,05, Distraktor-Korpus ≥ 25K Chunks gegen Korpusgrößen-Rank-Flips nach `arXiv:2610.29722`).

### Exp-A4: Query-adaptive CPU-Fusion (< 0,3 ms) vs. statische konvexe Kombination (CC)

- **Hypothese:** H1: Eine leichtgewichtige, per-Query-adaptive Gewichtung α(q) ∈ [0,2; 0,9] (Tier-1b: lineare Regression über Query- und Score-Features wie `§`/Aktenzeichen/IBAN-Muster, Query-Länge, max-IDF, Top-1/Top-2-Score-Gap aus BM25 und Dense, CPU-Kosten ≤ 300 µs) übertrifft statisches Min-Max-/Z-Score-CC (optimales festes α*) im 5-fach Cross-Validation-nDCG@10 signifikant. H0: ΔnDCG@10 ≤ 0 oder p99-Overhead > 300 µs.
    
- **Datensatz:** Contextra-Unternehmens-Goldset (≥ 300 beantwortbare deutsche Queries, stratifiziert in 35 % exakte Kennungen/Paragraphen, 35 % thematische Fachfragen, 30 % semantische Paraphrasen/Klauselvergleiche) plus 25K deutsche Distraktor-Chunks (z. B. Open Legal Data / GerDaLIR-Passagen).
    
- **Metrik:** Primär: nDCG@10 (5-fold CV, gepaarter t-Test) und Recall@1. Sekundär: per-Query-Schadensrate (Fusion Tax % gegenüber Dense-only und BM25-only), CPU-Latenz p50/p99 (µs).
    
- **Abbruchkriterium:** Verwerfen zugunsten von statischem CC, falls (a) 5-fold-CV ΔnDCG@10 < +0,015 oder p ≥ 0,05, (b) die Fusion Tax gegenüber dem besten Einzel-Retriever steigt, oder (c) Feature-Extraktion + Inferenz > 300 µs p99 auf dem Ryzen 5 3500U benötigt.
    
- **Erwartete Effektgröße:** +0,010 bis +0,025 nDCG@10 auf gemischten Kennungs-/Paraphrasen-Anfragen (konsistent mit der engen ACORD-Intervallbreite 0,074 in `arXiv:2610.24341` und Typ-Routing in `arXiv:2604.02431`); auf rein homogenen Paraphrasen nahe 0.
    

### Exp-D2: Vorab-Decompounding im Dense-Input für deutsche Fachkomposita

- **Hypothese:** H1: Das Ergänzen oder Ersetzen deutscher Komposita durch zerlegte Bestandteile (z. B. _Gewährleistungsfrist_ → _Gewährleistungsfrist (Gewährleistung Frist)_ vs. Ersetzung) im Text-Input vor modernen mehrsprachigen Sub-600M-Bi-Encodern (`EuroDense-435M`, `EmbeddingGemma-300M`, `Qwen3-Embedding-0.6B`) verändert Dense-nDCG@10 gegenüber unmodifiziertem Originaltext signifikant (gerichtete Erwartung aus `arXiv:2604.02431`: leichte Verschlechterung im Gesamtschnitt durch Token-Rauschen).
    
- **Datensatz:** 300 deutsche Unternehmens-Queries (davon ≥ 120 gezielt mit seltenen juristischen/technischen Komposita aus Contextras 500-Komposita-Testset, bei denen Query und Dokument zwischen Kompositum und Einzelkonstituenten wechseln) über 25K+ Chunks.
    
- **Metrik:** Reines Dense-nDCG@10 und Hybrid-CC-nDCG@10 (getrennt für Komposita-Subset vs. Rest-Queries), Ingest-Token-Zuwachs (%) und CPU-Embedding-Durchsatz (Dok./s).
    
- **Abbruchkriterium:** Verwerfen von Dense-Decompounding (Decompounding ausschließlich im BM25-Kanal belassen), falls (a) Hybrid-nDCG@10-Gewinn < +0,01 oder p ≥ 0,05, (b) Nicht-Komposita-Queries um > 0,005 nDCG@10 abfallen, oder (c) Ingest-Latenz um > 10 % steigt.
    
- **Erwartete Effektgröße:** −0,015 bis +0,005 nDCG@10 im Hybrid-Gesamtschnitt (da BM25-Decompounding das Komposita-Matching bereits abdeckt).
    

### Exp-E5: Kontext-Reihenfolge EdgesFirst vs. StableFirst bei lokalen 3–14B-LLMs im 1,5k–3k-Fenster

- **Hypothese:** H1: Bei realistischem Contextra-Kontextbudget (2.000 und 4.000 Tokens, ca. 6–14 gepackte Chunks) und aktuellen lokalen Open-Weight-LLMs (Qwen2.5/3-7B/8B, 14B, Llama-3.1-8B via `llama.cpp`) verbessert U-förmige Anordnung (`EdgesFirst`) die End-to-End-Antwortgenauigkeit gegenüber dokumentstabiler Ordnung (`StableFirst`) messbar, insbesondere wenn die Gold-Evidenz im mittleren Rangbereich (Rang 3–6) liegt. H0: Unterschied < 2,0 pp.
    
- **Datensatz:** 200 beantwortbare deutsche Unternehmens-QA-Aufgaben (100 Single-Evidence, 100 Multi-Clause-Vergleiche aus mehreren Verträgen) mit identischen abgerufenen Chunks pro Aufgabe, variiert nur nach Reihenfolge (`ScoreDesc`, `StableFirst`, `EdgesFirst`).
    
- **Metrik:** End-to-End-Antwortkorrektheit (menschlich oder PPI-kalibrierter Dual-LLM-Judge), Citation-Genauigkeit (korrekt zitierter Paragraph/Klausel), Faithfulness (`RAGChecker` / `ARES`).
    
- **Abbruchkriterium:** `StableFirst` als Standard festlegen (und `EdgesFirst` erst ab > 4.000 Kontext-Tokens aktivieren), falls bei 2.000 Tokens ΔAccuracy(EdgesFirst − StableFirst) < +2,0 pp oder p ≥ 0,05 (gepaarter McNemar-Test).
    
- **Erwartete Effektgröße:** Bei 2.000 Tokens (unterhalb des Context Cliff aus `arXiv:2601.14123`) voraussichtlich gering (+0 bis +2 pp); bei 4.000+ Tokens moderat (+2 bis +5 pp bei 7B/8B-Modellen, schwächer bei 14B).
    

### Exp-E6: Reale CPU-Prefill-Ersparnis von llama.cpp-Exact-Prefix-Caching unter StableFirst

- **Hypothese:** H1: In mehrstufigen MCP-Assistenten-Sessions (5 Folgefragen zum selben Vertragsordner oder Thema) steigert `StableFirst` (Sortierung nach Dokument-ID und Position) die Exact-Prefix-KV-Cache-Hit-Rate von `llama.cpp` auf dem Ryzen 5 3500U (Q4_K_M 7B/8B) gegenüber Score-Sortierung signifikant und reduziert den medianen Time-To-First-Token (TTFT) um ≥ 25 %.
    
- **Datensatz:** 40 mehrstufige Unternehmens-Sessions à 5 Folgefragen (200 Queries gesamt; 20 Sessions mit engem Dokument-Fokus wie Vertragsprüfung, 20 Sessions mit breitem Korpus-Wechsel), jeweils identische gepackte Chunks (2.000–3.000 Tokens/Query).
    
- **Metrik:** Anteil wiederverwendeter Prompt-Tokens (%), CPU-TTFT p50/p95 (ms, Open-Loop-Messung, Temp ≤ 70 °C), Gesamt-Antwortzeit je Session.
    
- **Abbruchkriterium:** `StableFirst` zugunsten von `ScoreDesc`/`EdgesFirst` aufgeben (sofern Exp-E5 auch nur leichte Nachteile zeigt), wenn die mittlere TTFT-Reduktion über realistische Multi-Turn-Sessions < 15 % beträgt oder die Token-Hit-Rate unter 15 % verharrt (wie die 4,6–5,5 % bei unsortiertem RAG in `arXiv:2511.03475`).
    
- **Erwartete Effektgröße:** 30–60 % Token-Hit-Rate und 25–45 % CPU-TTFT-Ersparnis in eng fokussierten Vertragsprüfungs-Sessions; 0 % bei isolierten Single-Turn-Anfragen.
    

### Exp-E8: Tokenizer-Fertilität und Ch/Tok-Kalibrierung auf deutschen Unternehmensdokumenten

- **Hypothese:** H1: Contextras Heuristik `ceil(UTF-8-Zeichen / 3,6)` unterschätzt die reale Tokenzahl deutscher Unternehmensdokumente (Verträge, AGB, Tabellen, Aktenzeichen, IBANs, Paragraphen) bei `Qwen2.5/3` und `Mistral` um > 10 % und verletzt damit das 3-%-Marge-Budget systematisch; ein kalibrierter Divisor (z. B. `chars / 3,0`) oder ein nativer Rust-BPE-Zähler hält die Budget-Überschreitungsrate bei ≤ 1 % bzw. 0 %.
    
- **Datensatz:** 1.000 repräsentative deutsche Unternehmens-Chunks (je 250 aus Verträgen/AGB, technischer Dokumentation, E-Mails/Protokollen und tabellarischen/numerischen Listen mit IBANs und Aktenzeichen).
    
- **Metrik:** Empirische Verteilung von `UTF-8-Zeichen / echte Tokens` (Median, p05, p95) für die Tokenizer von Llama-3, Qwen2.5/3 und Mistral; Budget-Überschreitungsrate (`echte_Tokens > geschätzte_Tokens × 1,03`); CPU-Laufzeit eines nativen Rust-BPE-Zählers für 50 Chunks (µs).
    
- **Abbruchkriterium:** Sofortige Anpassung des Heuristik-Divisors auf das p05-Quantil (konservative Sicherheitsgrenze) oder Integration eines nativen Rust-Tokenizers (sofern < 200 µs für 50 Chunks), sobald die Überschreitungsrate von `chars / 3,6` bei einem Ziel-Tokenizer > 5 % erreicht.
    
- **Erwartete Effektgröße:** Basierend auf 1,7–1,9 Tokens/Wort für germanische Sprachen (`arXiv:2605.24718`) und 3,94 Ch/Tok selbst im Englischen (Llama-3) sind auf deutschen Rechtstexten reale Werte von ca. 3,1–3,6 (Llama-3) und 2,7–3,3 (Qwen2.5/3, Mistral) zu erwarten — also 10–25 % systematische Unterschätzung durch `3,6`.
    

### Exp-K2: Quantifizierung des Dense-vs.-BM25-Bias von LLM-as-Judge und synthetischen Queries im Deutschen

- **Hypothese:** H1: (a) Synthetisch aus Chunks generierte deutsche Queries bevorzugen Dense Retrieval gegenüber BM25 um ≥ +0,03 nDCG@10 stärker als unabhängig von Menschen (ohne Sicht auf den Ziel-Chunk) formulierte Fragen; (b) ein einzelner LLM-as-Judge verzerrt die Differenz zwischen Dense und BM25 signifikant, während **Prediction-Powered Inference (PPI)** über 2 unabhängige Judge-Modelle plus 60 menschlich gelabelte Queries (nach `ARES`, `arXiv:2311.09476`) erwartungstreue Konfidenzintervalle liefert.
    
- **Datensatz:** 100 deutsche Unternehmens-Queries (50 reale Nutzerfragen ohne Chunk-Vorlage, 50 synthetisch per LLM aus Chunks generiert) × gepoolte Top-20-Treffer aus BM25, Dense (`EuroDense-435M` / `Qwen3-0.6B`) und Hybrid-CC (~2.500 Query-Chunk-Paare).
    
- **Metrik:** Inter-Annotator-Übereinstimmung Mensch vs. LLM-Judge mittels **Gwet's AC1** (`arXiv:2601.01751`) und Kendall's τ; gerichteter Bias
    

$$\Delta_{\text{Bias}} = (\text{nDCG}_{\text{Dense}} - \text{nDCG}_{\text{BM25}})_{\text{LLM}} - (\text{nDCG}_{\text{Dense}} - \text{nDCG}_{\text{BM25}})_{\text{Mensch}}$$

sowie Breite der PPI-95-%-Konfidenzintervalle.

- **Abbruchkriterium:** Verbot rein synthetischer Queries für Freigabe-Gates (verpflichtender ≥ 50-%-Anteil echter Nutzerfragen + PPI-Kalibrierung), falls |Δ_Bias| ≥ 0,02 nDCG@10 oder Gwet's AC1 < 0,70 gegenüber menschlichen Fachprüfern.
    
- **Erwartete Effektgröße:** +0,03 bis +0,08 nDCG@10 Dense-Bevorzugung bei rein chunk-generierten synthetischen Queries (durch LLM-Paraphrasierung statt exakter Kennungs-Tipps); Judge-Bias auf fixen Queries voraussichtlich ~0,01–0,03, bei zugleich deutlichem Absolutwert-Overrating (`arXiv:2602.17170`).
    

## 5. Literaturverzeichnis

Alle aufgeführten arXiv-IDs wurden direkt verifiziert. Für Konferenz- und Journal-Grundlagenarbeiten, deren arXiv-ID in den ausgewerteten Primärquellen nicht verifiziert werden konnte, ist ausdrücklich `arXiv-ID: nicht verifiziert` angegeben.

### Themenblock A: Rangfusion und Kalibrierung

- **An Analysis of Fusion Functions for Hybrid Retrieval** — Sebastian Bruch, Siyu Gai, Amir Ingber (2022/2023). `arXiv:2210.11934` | https://arxiv.org/abs/2210.11934 | Venue: _ACM Transactions on Information Systems (TOIS)_, Vol. 42, No. 1, Art. 20 (2023/2024) | Code: nicht genannt.
    
- **The Fusion Tax: A Diagnostic Analysis of When Hybrid Retrieval Hurts** — Aaditya Chauhan, Arun Agarwal (2026). `arXiv:2610.30612` | https://arxiv.org/abs/2610.30612 | Venue: Preprint (2026) | Code: nicht genannt.
    
- **Optimal Fusion Weights Form Intervals, Not Points: A Latency-Aware Study of Query-Adaptive WRRF** — Iris Ma, Zahra Shekarchi, Stuart Mcilroy, Mahtab Farrokh, Fattane Zarrinkalam, Joel Stremmel (2026). `arXiv:2610.24341` | https://arxiv.org/abs/2610.24341 | Venue: Preprint (2026) | Code: nicht genannt.
    
- **DAT: Dynamic Alpha Tuning for Hybrid Retrieval in Retrieval-Augmented Generation** — Autoren nicht im Auszug genannt (2025). `arXiv:2503.23013` | https://arxiv.org/abs/2503.23013 | Venue: Preprint (2025) | Code: nicht genannt.
    
- **Adaptive RRF with Per-Query IDF Weighting** — Autoren nicht im Auszug genannt (2026). `arXiv:2604.15484` | https://arxiv.org/abs/2604.15484 | Venue: Preprint (2026) | Modell/Code: HuggingFace `Stffens/bge-small-rrf-v2`.
    
- **Query Performance Prediction for Conversational Search** — Autoren nicht vollständig genannt (2023). `arXiv:2305.10923` | https://arxiv.org/abs/2305.10923 | Venue: _ACM SIGIR 2023_ (DOI: 10.1145/3539618.3591919) | Code: nicht genannt.
    
- **Hybrid Legal Retrieval Pipeline (RRF k=60)** — Autoren nicht im Auszug genannt (2026). `arXiv:2610.26313` | https://arxiv.org/abs/2610.26313 | Venue: Preprint (2026).
    
- **Candidate Pool Sizing & Fusion Cost Analysis** — Autoren nicht im Auszug genannt (2026). `arXiv:2608.07152` | https://arxiv.org/abs/2608.07152 | Venue: Preprint (2026).
    
- **Parameterized Dense-Sparse Fusion vs. Equal RRF & CombMNZ** — Autoren nicht im Auszug genannt (2026). `arXiv:2609.22770` | https://arxiv.org/abs/2609.22770 | Venue: Preprint (2026).
    
- **Enhancing Q&A Text Retrieval with Ranking Models: Benchmarking, Fine-Tuning and Deploying Rerankers for RAG** — Gabriel de Souza P. Moreira, Ronay Ak, Benedikt Schifferer, Mengyao Xu, Radek Osmulski, Even Oldridge (2024). `arXiv:2409.07691` | https://arxiv.org/abs/2409.07691 | Venue: _1st Workshop on GenAI and RAG Systems for Enterprise @ CIKM 2024_.
    
- **mGTE: Generalized Long-Context Text Representation and Reranking Models for Multilingual Text Retrieval** — Xin Zhang, Lei Li, Xiaohan Zhou et al. (2024). `arXiv:2407.19669` | https://arxiv.org/abs/2407.19669 | Venue: Preprint (2024).
    
- **ONNX int8 CPU Latency Benchmark (`multilingual-e5-base`)** — Autoren nicht im Auszug genannt (2026). `arXiv:2609.18672` | https://arxiv.org/abs/2609.18672 | Venue: Preprint (2026).
    
- **OpenVINO Runtime vs. int8 Weights & Matryoshka Guidance** — Autoren nicht im Auszug genannt (2026). `arXiv:2607.25180` | https://arxiv.org/abs/2607.25180 | Venue: Preprint (2026).
    
- **Transforming LLMs into Efficient Cross-Encoders via Knowledge Distillation for RAG Reranking** — Autoren nicht im Auszug genannt (2026). `arXiv:2607.11933` | https://arxiv.org/abs/2607.11933 | Venue: Preprint (2026).
    
- **RankZephyr: Effective and Robust Zero-Shot Listwise Reranking is a Breeze!** — Ronak Pradeep, Sahel Sharifymoghaddam, Jimmy Lin (2023). `arXiv:2312.02724` | https://arxiv.org/abs/2312.02724 | Venue: Preprint (2023).
    
- **RankVicuna: Zero-Shot Listwise Document Reranking with Open-Source Large Language Models** — Ronak Pradeep, Sahel Sharifymoghaddam, Jimmy Lin (2023). `arXiv:2309.15088` | https://arxiv.org/abs/2309.15088 | Venue: Preprint (2023).
    
- **A Setwise Approach for Effective and Highly Efficient Zero-Shot Ranking with Large Language Models** — Autoren nicht im Auszug genannt (2023). `arXiv:2310.09497` | https://arxiv.org/abs/2310.09497 | Venue: Preprint (2023).
    
- **GloP: Pointwise vs. Listwise LLM Reranking Efficiency Benchmark** — Autoren nicht im Auszug genannt (2026). `arXiv:2612.02056` | https://arxiv.org/abs/2612.02056 | Venue: Preprint (2026).
    
- **Rank-KDistill: Reasoning-Enhanced Listwise Reranking Efficiency** — Autoren nicht im Auszug genannt (2026). `arXiv:2605.14450` | https://arxiv.org/abs/2605.14450 | Venue: Preprint (2026).
    
- **Reciprocal Rank Fusion Outperforms Condorcet and Individual Rank Learning Methods** — Gordon V. Cormack, Charles L. A. Clarke, Stefan Büttcher (2009). arXiv-ID: _nicht verifiziert_ | Venue: _ACM SIGIR 2009_.
    
- **FIRST: Faster Improved Listwise Reranking with Single Token Decoding** — Reddy et al. (2024). arXiv-ID: _nicht verifiziert_ | Link: https://aclanthology.org/2024.emnlp-main.491.pdf | Venue: _EMNLP 2024_.
    

### Themenblock B: Vektorindex, Quantisierung und Löschen

- **Efficient and Robust Approximate Nearest Neighbor Search Using Hierarchical Navigable Small World Graphs** — Yu. A. Malkov, D. A. Yashunin (2016/2020). `arXiv:1603.09320` | https://arxiv.org/abs/1603.09320 | Venue: _IEEE TPAMI_ (2020) | Code: `hnswlib`.
    
- **Operational Advice for Dense and Sparse Retrievers: HNSW, Flat, or Inverted Indexes?** — Jimmy Lin (2024). `arXiv:2409.06464` | https://arxiv.org/abs/2409.06464 | Venue: Preprint (2024) | Code: Anserini/Lucene.
    
- **Bang for the Buck: Vector Search on Cloud CPUs** — Autoren nicht im Auszug genannt (2025). `arXiv:2505.07621` | https://arxiv.org/abs/2505.07621 | Venue: Preprint (2025).
    
- **FlatNav: Utility of HNSW's Hierarchy in High Dimensions** — Autoren nicht im Auszug genannt (2024). `arXiv:2412.01940` | https://arxiv.org/abs/2412.01940 | Venue: Preprint (2024) | Code: `flatnav`.
    
- **Flash: Compact Coding for HNSW Index Construction on Modern CPUs** — Autoren nicht im Auszug genannt (2025). `arXiv:2502.18113` | https://arxiv.org/abs/2502.18113 | Venue: Preprint (2025).
    
- **FreshDiskANN: A Fast and Accurate Graph-Based ANN Index for Streaming Similarity Search** — Aditi Singh, Suhas Jayaram Subramanya, Ravishankar Krishnaswamy, Harsha Vardhan Simhadri (2021). `arXiv:2105.09613` | https://arxiv.org/abs/2105.09613 | Venue: Preprint (2021) | Code: DiskANN.
    
- **Enhancing HNSW Index for Real-Time Updates: Addressing Unreachable Points and Performance Degradation (MN-RU)** — Wentao Xiao, Yueyang Zhan, Rui Xi, Mengshu Hou, Jianming Liao (2024). `arXiv:2407.07871` | https://arxiv.org/abs/2407.07871 | Venue: Preprint (2024).
    
- **CleANN / CleanANN: Efficient Full Dynamism in Graph-based Approximate Nearest Neighbor Search** — Autoren nicht im Auszug genannt (2025/2026). `arXiv:2507.19802` | https://arxiv.org/abs/2507.19802 | Venue: Preprint (2025/2026).
    
- **SPatch: HNSW Deletion Benchmark & Randomized Patching** — Autoren nicht im Auszug genannt (2025). `arXiv:2512.18060` | https://arxiv.org/abs/2512.18060 | Venue: Preprint (2025).
    
- **How Should We Evaluate Data Deletion in Graph-Based ANN Indexes?** — Tomohiro Yamashita, Daichi Amagata, Yusuke Matsui (2025). `arXiv:2512.06200` | https://arxiv.org/abs/2512.06200 | Venue: NeurIPS 2025 ML for Systems Workshop / Preprint.
    
- **The Impacts of Data, Ordering, and Intrinsic Dimensionality on Recall in Hierarchical Navigable Small Worlds** — Owen P. Elliott, Jesse Clark (2024). `arXiv:2405.17813` | https://arxiv.org/abs/2405.17813 | Venue: Preprint (2024) | Daten: HuggingFace (im Paper verlinkt).
    
- **Hubness & LID Analysis in Vector Indexes** — Autoren nicht im Auszug genannt (2026). `arXiv:2610.02387` & `arXiv:2611.41192` | https://arxiv.org/abs/2610.02387 & https://arxiv.org/abs/2611.41192.
    
- **RaBitQ: Quantizing High-Dimensional Vectors with a Theoretical Error Bound for Approximate Nearest Neighbor Search** — Jianyang Gao, Cheng Long (2024). `arXiv:2405.12497` | https://arxiv.org/abs/2405.12497 | Venue: _ACM SIGMOD 2024_.
    
- **Practical and Asymptotically Optimal Quantization of High-Dimensional Vectors in Euclidean Space for Approximate Nearest Neighbor Search (Extended RaBitQ)** — Jianyang Gao, Yutong Gou, Yuexuan Xu, Yongyi Yang, Cheng Long, Raymond Chi-Wing Wong (2024/2025). `arXiv:2409.09913` | https://arxiv.org/abs/2409.09913 | Venue: Preprint (2024/2025) | Code: https://github.com/VectorDB-NTU/Extended-RaBitQ.
    
- **Split-RaBitQ & IVF-RaBitQ** — Autoren nicht im Auszug genannt (2026). `arXiv:2610.02652` | https://arxiv.org/abs/2610.02652 | Venue: Preprint (2026).
    
- **Matryoshka Representation Learning** — Aditya Kusupati, Gantavya Bhatt, Aniket Rege et al. (2022/2024). `arXiv:2205.13147` | https://arxiv.org/abs/2205.13147 | Venue: _NeurIPS 2022_.
    
- **Matryoshka Prefix Truncation & Post-Truncation L2 Renormalization** — Autoren nicht im Auszug genannt (2026). `arXiv:2612.02432` | https://arxiv.org/abs/2612.02432 | Venue: Preprint (2026).
    
- **LSM-Vec: A Memory-Efficient Disk-Based System for Dynamic Vector Search** — Dingheng Mo, Shurui Zhong, Siqiang Luo et al. (2025/2026). `arXiv:2505.17152` | https://arxiv.org/abs/2505.17152 | Venue: Preprint (2025/2026) | Code: https://github.com/NTU-Siqiang-Group/lsm-vec-benchmark.
    
- **SPFresh: Incremental In-Place Update for Billion-Scale Vector Search** — Yuming Xu, Hengyu Liang, Jin Li et al. (2023/2024). `arXiv:2410.14452` | https://arxiv.org/abs/2410.14452 | Venue: _ACM SOSP 2023_.
    
- **Rewind-HNSW: Versioned HNSW via Reverse Adjacency Deltas** — Autoren nicht im Auszug genannt (2026). `arXiv:2612.03064` | https://arxiv.org/abs/2612.03064 | Venue: Preprint (2026).
    
- **Cold-Path Storage Tolerance (mmap vs. Heap) & RaBitQ/SQ8 Evaluation** — Autoren nicht im Auszug genannt (2026). `arXiv:2605.02171` | https://arxiv.org/abs/2605.02171 | Venue: Preprint (2026).
    
- **Cuthill-McKee Layout & Cold-Start mmap Graph Search** — Autoren nicht im Auszug genannt (2026). `arXiv:2612.00002`, `arXiv:2608.00229`, `arXiv:2606.03151` | https://arxiv.org/abs/2612.00002, https://arxiv.org/abs/2608.00229, https://arxiv.org/abs/2606.03151.
    

### Themenblock C: Gefilterte Vektorsuche

- **ACORN: Performant and Predicate-Agnostic Search Over Vector Embeddings and Structured Data** — Liana Patel, Peter Kraft, Carlos Guestrin, Matei Zaharia (2024). `arXiv:2403.04871` | https://arxiv.org/abs/2403.04871 | Venue: _ACM SIGMOD 2024_ (PACMMOD 2(3)) | Code: https://github.com/guestrin-lab/ACORN.
    
- **Filtered ANN as a Phase Transition: When Selectivity-Estimation Error Causes Plan Regret** — Autoren nicht vollständig genannt (2026). `arXiv:2606.16341` | https://arxiv.org/abs/2606.16341 | Venue: Preprint (2026).
    
- **FAVOR: Efficient Filter-Agnostic Vector ANNS Based on Selectivity-Aware Search** — Autoren nicht im Auszug genannt (2026). `arXiv:2605.07770` | https://arxiv.org/abs/2605.07770 | Venue: Preprint (2026).
    
- **NaviX: A Native Vector Index Design for Graph DBMSs With Robust Predicate-Agnostic Search Performance** — Autoren nicht im Auszug genannt (2025). `arXiv:2506.23397` | https://arxiv.org/abs/2506.23397 | Venue: Preprint (2025).
    
- **Benchmarking Filtered Approximate Nearest Neighbor Search Algorithms on Transformer-based Embedding Vectors** — Patrick Iff et al. (2025/2026). `arXiv:2507.21989` | https://arxiv.org/abs/2507.21989 | Venue: Preprint (2025/2026).
    
- **Filtered ANN Benchmarks & Predicate Correlation Analysis** — Autoren nicht im Auszug genannt (2026). `arXiv:2602.11443`, `arXiv:2603.21466`, `arXiv:2601.01291` | https://arxiv.org/abs/2602.11443, https://arxiv.org/abs/2603.21466, https://arxiv.org/abs/2601.01291.
    
- **Navigating Labels and Vectors: A Unified Approach to Filtered ANN Search** — Autoren nicht im Auszug genannt (2025). `arXiv:2509.07789` | https://arxiv.org/abs/2509.07789 | Venue: Preprint (2025).
    
- **SIEVE: Effective Filtered Vector Search with Collection of Indexes** — Autoren nicht vollständig genannt (2025). `arXiv:2507.11907` | https://arxiv.org/abs/2507.11907 | Venue: Preprint (2025).
    
- **Results of the Big ANN: NeurIPS'23 Competition** — Harsha Vardhan Simhadri et al. (2024). `arXiv:2409.17424` | https://arxiv.org/abs/2409.17424 | Venue: _NeurIPS 2023 Competition Track_ | Code: `big-ann-benchmarks`.
    
- **iRangeGraph: Improvising Range-dedicated Graphs for Range-filtering Nearest Neighbor Search** — Yuexuan Xu, Jianyang Gao, Yutong Gou, Cheng Long, Christian S. Jensen (2024). `arXiv:2409.02571` | https://arxiv.org/abs/2409.02571 | Venue: _ACM SIGMOD 2025_.
    
- **A Window-to-Window Incremental Index for Range-Filtering Approximate Nearest Neighbor Search (WoW)** — Autoren nicht im Auszug genannt (2025). `arXiv:2508.18617` | https://arxiv.org/abs/2508.18617 | Venue: _ACM SIGMOD 2026_.
    
- **MSTG: Multi-Segment Tree Graph for Range-Range & Timestamp Filtering k-ANN** — Autoren nicht im Auszug genannt (2026). `arXiv:2605.26474` | https://arxiv.org/abs/2605.26474 | Venue: Preprint (2026).
    
- **Filtered-DiskANN: Graph Algorithms for Approximate Nearest Neighbor Search with Filters** — Siddharth Gollapudi et al. (2023). arXiv-ID: _nicht verifiziert_ | Link: https://harsha-simhadri.org/pubs/Filtered-DiskANN23.pdf | Venue: _WWW 2023_.
    
- **SeRF: Segment Graph for Range-Filtering Approximate Nearest Neighbor Search** — Chaoji Zuo, Miao Qiao, Wenchao Zhou, Feifei Li, Dong Deng (2024). arXiv-ID: _nicht verifiziert_ | Venue: _ACM SIGMOD 2024_ (PACMMOD 2(1)) | Code: https://github.com/rutgers-db/SeRF.
    
- **Timestamp Approximate Nearest Neighbor Search over High-Dimensional Vector Data (TANNS / TS-Graph)** — Wang et al. (2025/2026). arXiv-ID: _nicht verifiziert_ | Venue: _IEEE ICDE 2025_ / _IEEE TKDE 2026_.
    

### Themenblock D: Lexikalische Suche und deutsche Sprache

- **CompoundPiece: Evaluating and Improving Decompounding Performance of Language Models** — Benjamin Minixhofer et al. (2023). `arXiv:2305.14214` | https://arxiv.org/abs/2305.14214 | Venue: _EMNLP 2023_ | Code: https://github.com/bminixhofer/compoundpiece.
    
- **German Compound Splitting Evaluation on Technical Queries** — Autoren nicht im Auszug genannt (2026). `arXiv:2602.03731` | https://arxiv.org/abs/2602.03731 | Venue: Preprint (2026).
    
- **Language-Specific Preprocessing & CharSplit Evaluation for German** — Autoren nicht im Auszug genannt (2020). `arXiv:2005.07604` | https://arxiv.org/abs/2005.07604 | Venue: Preprint (2020).
    
- **BM25 Short-Passage Parameter Studies (Anserini / MS MARCO / Tuning)** — Autoren nicht vollständig genannt (2022–2026). `arXiv:2201.11094`, `arXiv:2509.02558`, `arXiv:2605.10848` | https://arxiv.org/abs/2201.11094, https://arxiv.org/abs/2509.02558, https://arxiv.org/abs/2605.10848.
    
- **SPLADE-v3: New Baselines for SPLADE** — Carlos Lassance, Hervé Déjean et al. (2024). `arXiv:2403.06789` | https://arxiv.org/abs/2403.06789 | Venue: Preprint (2024) | Modell: `naver/splade-v3`.
    
- **An Efficiency Study for SPLADE Models (Efficient SPLADE / SPLADE-doc)** — Carlos Lassance, Stéphane Clinchant et al. (2022). `arXiv:2207.03834` | https://arxiv.org/abs/2207.03834 | Venue: _ACM SIGIR 2022_.
    
- **Latency Drivers of SPLADE-Doc Trained with FLOPS** — Autoren nicht im Auszug genannt (2025). `arXiv:2505.15070` | https://arxiv.org/abs/2505.15070 | Venue: Preprint (2025).
    
- **BGE M3-Embedding: Multi-Lingual, Multi-Functionality, Multi-Granularity Text Embeddings** — Jianlv Chen, Shitao Xiao, Peitian Zhang, Kun Luo, Defu Lian, Zheng Liu (2024). `arXiv:2402.03216` | https://arxiv.org/abs/2402.03216 | Venue: Preprint (2024) | Modell: `BAAI/bge-m3`.
    
- **MILCO: Learned Sparse Retrieval Across Languages via a Multilingual Connector** — Thong Nguyen, Yibin Lei, Jia-Huei Ju, Eugene Yang, Andrew Yates (2025). `arXiv:2510.00671` | https://arxiv.org/abs/2510.00671 | Venue: Preprint (2025).
    
- **abc / abc-bmms: Exhaustive L1-Cache TAAT and Block-Max MaxScore for Sparse Retrieval** — Autoren nicht im Auszug genannt (2026). `arXiv:2611.28555` | https://arxiv.org/abs/2611.28555 | Venue: Preprint (2026).
    
- **Dynamic & Static Pruning in Inverted Indexes (BMW, MaxScore, SaaT, BMP)** — Autoren nicht vollständig genannt (2021–2026). `arXiv:2104.08976`, `arXiv:2110.11540`, `arXiv:2608.16309` | https://arxiv.org/abs/2104.08976, https://arxiv.org/abs/2110.11540, https://arxiv.org/abs/2608.16309.
    
- **Improving BM25 Code Retrieval Under Fixed Generic Tokenization** — Santosh Kumar Radha et al. (2026). `arXiv:2605.18561` | https://arxiv.org/abs/2605.18561 | Venue: Preprint (2026).
    
- **Hybrid Entity/Numeric Discrimination & Word vs. BPE Splitters** — Autoren nicht im Auszug genannt (2025–2026). `arXiv:2611.19418`, `arXiv:2510.20609` | https://arxiv.org/abs/2611.19418, https://arxiv.org/abs/2510.20609.
    
- **EuroDense-435M & European/German Sub-1B MTEB Retrieval Benchmark** — Autoren nicht im Auszug genannt (2026). `arXiv:2609.12913` | https://arxiv.org/abs/2609.12913 | Venue: Preprint (2026).
    
- **jina-embeddings-v3: Multilingual Embeddings With Task LoRA** — Saba Sturua et al. (2024). `arXiv:2409.10173` | https://arxiv.org/abs/2409.10173 | Venue: Preprint (2024) | Modell: `jinaai/jina-embeddings-v3`.
    
- **Qwen3 Embedding: Advancing Text Embedding and Reranking Through Foundation Models** — Yanzhao Zhang et al. (2025). `arXiv:2506.05176` | https://arxiv.org/abs/2506.05176 | Venue: Preprint (2025) | Lizenz: Apache 2.0.
    
- **GermanQuAD and GermanDPR: Improving Non-English Question Answering and Passage Retrieval** — Autoren nicht im Auszug genannt (2021). `arXiv:2104.12741` | https://arxiv.org/abs/2104.12741 | Venue: Preprint (2021).
    
- **mMARCO: A Multilingual Version of the MS MARCO Passage Ranking Dataset** — Autoren nicht im Auszug genannt (2021/2022). `arXiv:2108.13897` | https://arxiv.org/abs/2108.13897 | Venue: Preprint (2022).
    
- **MMTEB: Massive Multilingual Text Embedding Benchmark** — Autoren nicht im Auszug genannt (2025). `arXiv:2502.13595` | https://arxiv.org/abs/2502.13595 | Venue: Preprint (2025).
    
- **Nomic Embed: Training a Reproducible Long Context Text Embedder** — Autoren nicht im Auszug genannt (2024). `arXiv:2402.01613` | https://arxiv.org/abs/2402.01613 | Venue: Preprint (2024).
    
- **How Effective is Stemming and Decompounding for German Text Retrieval?** — Martin Braschler, Bärbel Ripplinger (2004). arXiv-ID: _nicht verifiziert_ | Venue: _Information Retrieval_, 7(3–4), S. 291–316.
    
- **Monolingual Document Retrieval for European Languages** — Vera Hollink, Jaap Kamps, Christof Monz, Maarten de Rijke (2004). arXiv-ID: _nicht verifiziert_ | Venue: _Information Retrieval_ (2004).
    
- **Incremental Coreference Resolution for German (CharSplit)** — Don Tuggener (2016). arXiv-ID: _nicht verifiziert_ (Diss. Univ. Zürich) | Code: https://github.com/dtuggener/charsplit.
    
- **GerDaLIR: A German Dataset for Legal Information Retrieval** — Marco Wrzalik, Dirk Krechel (2021). arXiv-ID: _nicht verifiziert_ | Link: https://aclanthology.org/2021.nllp-1.13/ | Venue: _NLLP Workshop 2021_ | Code: https://github.com/lavis-nlp/GerDaLIR.
    
- **MIRACL: A Multilingual Retrieval Dataset Covering 18 Diverse Languages** — Xinyu Zhang et al. (2023). arXiv-ID: _nicht verifiziert_ | Venue: _TACL 2023_.
    

### Themenblock E: Chunking, Kontextkonstruktion und Token-Budget

- **Cost-Efficient Chunking & Context Cliff Study for RAG** — Autoren nicht im Auszug genannt (2026). `arXiv:2601.14123` | https://arxiv.org/abs/2601.14123 | Venue: Preprint (2026).
    
- **Chunking Framework Taxonomy for Dense Retrieval & RAG** — Autoren nicht im Auszug genannt (2026). `arXiv:2603.06976` | https://arxiv.org/abs/2603.06976 | Venue: Preprint (2026).
    
- **Is Semantic Chunking Worth the Computational Cost?** — Renyi Qu, Ruixuan Tu, Forrest Sheng Bao (2024/2025). `arXiv:2410.13070` | https://arxiv.org/abs/2410.13070 | Venue: Findings (2025).
    
- **Dense X Retrieval: What Retrieval Granularity Should We Use?** — Tong Chen, Hongwei Wang, Sihao Chen, Wenhao Yu, Kaixin Ma, Xinran Zhao, Hongming Zhang, Dong Yu (2023/2024). `arXiv:2312.06648` | https://arxiv.org/abs/2312.06648 | Venue: _EMNLP 2024_ | Datensatz: https://chentong0.github.io/factoid-wiki/.
    
- **Structure-Aligned Chunks with Heading-Path Prefixes vs. LLM Chunk Contextualization** — Autoren nicht im Auszug genannt (2026). `arXiv:2610.10170` | https://arxiv.org/abs/2610.10170 | Venue: Preprint (2026).
    
- **The Role of Readable Prefixes in Multi-Stage Contextual Retrieval & Reranking** — Autoren nicht im Auszug genannt (2026). `arXiv:2611.34366` | https://arxiv.org/abs/2611.34366 | Venue: Preprint (2026).
    
- **Late Chunking: Contextual Chunk Embeddings Using Long-Context Embedding Models** — Michael Günther, Isabelle Mohr, Daniel James Williams, Bo Wang, Han Xiao (2024/2025). `arXiv:2409.04701` | https://arxiv.org/abs/2409.04701 | Venue: Preprint (2024/2025) | Code: https://github.com/jina-ai/late-chunking.
    
- **ConTEB & InSeNT: Contextual Text Embedding Benchmark** — Conti et al. (2025). `arXiv:2505.24782` | https://arxiv.org/abs/2505.24782 | Venue: _EMNLP 2025_.
    
- **Comparative Analysis of Late Chunking and Contextual Retrieval** — Autoren nicht im Auszug genannt (2025). `arXiv:2504.19754` | https://arxiv.org/abs/2504.19754 | Venue: Preprint (2025).
    
- **Diversity Selection in RAG (MMR, k-DPP, Submodular Knapsack)** — Autoren nicht im Auszug genannt (2024–2026). `arXiv:2407.04573`, `arXiv:2502.09017`, `arXiv:2604.02554`, `arXiv:2608.19993`, `arXiv:2404.01037` | https://arxiv.org/abs/2407.04573, https://arxiv.org/abs/2502.09017, https://arxiv.org/abs/2604.02554, https://arxiv.org/abs/2608.19993, https://arxiv.org/abs/2404.01037.
    
- **Lost in the Middle: How Language Models Use Long Contexts** — Nelson F. Liu, Kevin Lin, John Hewitt, Ashwin Paranjape, Michele Bevilacqua, Fabio Petroni, Percy Liang (2023/2024). `arXiv:2307.03172` | https://arxiv.org/abs/2307.03172 | Venue: _TACL 2024_.
    
- **RULER: What's the Real Context Size of Your Long-Context Language Models?** — Cheng-Ping Hsieh, Simeng Sun et al. (2024). `arXiv:2404.06654` | https://arxiv.org/abs/2404.06654 | Venue: Preprint (2024).
    
- **Causal Attention & Lost-in-the-Middle Mechanism** — Autoren nicht im Auszug genannt (2026). `arXiv:2601.14152` | https://arxiv.org/abs/2601.14152 | Venue: Preprint (2026).
    
- **RAGCache: Efficient Knowledge Caching for Retrieval-Augmented Generation** — Jin et al. (2024). `arXiv:2404.12457` | https://arxiv.org/abs/2404.12457 | Venue: Preprint (2024).
    
- **CacheBlend: Fast Large Language Model Serving for RAG with Cached Knowledge Fusion** — Yao, Jiang et al. (2024/2025). `arXiv:2405.16444` | https://arxiv.org/abs/2405.16444 | Venue: _EuroSys 2025_ / Preprint.
    
- **TurboRAG: Accelerating Retrieval-Augmented Generation with Precomputed KV Caches for Chunked Text** — Songshuo Lu, Hua Wang, Yutian Rong, Zhi Chen, Yaohua Tang (2024). `arXiv:2410.07590` | https://arxiv.org/abs/2410.07590 | Venue: _EMNLP 2025_.
    
- **Prompt Cache: Modular Attention Reuse for Low-Latency Inference** — In Gim, Zhong et al. (2023/2024). `arXiv:2311.04934` | https://arxiv.org/abs/2311.04934 | Venue: _MLSys 2024_.
    
- **Context Alignment & Prefix KV-Cache Hit Ratios / CacheClip** — Autoren nicht im Auszug genannt (2025/2026). `arXiv:2511.03475`, `arXiv:2510.10129` | https://arxiv.org/abs/2511.03475, https://arxiv.org/abs/2510.10129.
    
- **RECOMP: Improving Retrieval-Augmented LMs with Context Compression and Selective Augmentation** — Xu, Choi et al. (2023). `arXiv:2310.04408` | https://arxiv.org/abs/2310.04408 | Venue: _ICLR 2024_.
    
- **LongLLMLingua: Accelerating and Enhancing LLMs in Long Context Scenarios via Prompt Compression** — Jiang, Qiu et al. (2023/2024). `arXiv:2310.06839` | https://arxiv.org/abs/2310.06839 | Venue: _ACL 2024_ | Code: https://github.com/microsoft/LLMLingua.
    
- **LLMLingua-2: Data Distillation for Efficient and Faithful Task-Agnostic Prompt Compression** — Pan et al. (2024). `arXiv:2403.12968` | https://arxiv.org/abs/2403.12968 | Venue: _ACL 2024_.
    
- **EXIT: Context-Aware Extractive Compression for Enhancing RAG** — Hwang et al. (2024/2025). `arXiv:2412.12559` | https://arxiv.org/abs/2412.12559 | Venue: Preprint (2025).
    
- **Provence: Efficient and Robust Context Pruning for Retrieval-Augmented Generation** — Chirkova et al. (2025). `arXiv:2501.16214` | https://arxiv.org/abs/2501.16214 | Venue: Preprint (2025).
    
- **Systematic 30,000-Query Benchmark of LLMLingua Prompt Compression Latency** — Qian et al. (2026). `arXiv:2604.02985` | https://arxiv.org/abs/2604.02985 | Venue: Preprint (2026).
    
- **The Tokenizer Tax Across 25 European Languages** — Ovcharov et al. (2026). `arXiv:2605.24718` | https://arxiv.org/abs/2605.24718 | Venue: Preprint (2026).
    
- **Tokenizer Fertility Benchmarks (Legal Ukrainian & Cross-Tokenizer Order)** — Autoren nicht im Auszug genannt (2026). `arXiv:2605.14890`, `arXiv:2611.12628` | https://arxiv.org/abs/2605.14890, https://arxiv.org/abs/2611.12628.
    
- **Language Model Tokenizers Introduce Unfairness Between Languages** — Aleksandar Petrov, Emanuele La Malfa, Philip H. S. Torr, Adel Bibi (2023). `arXiv:2305.15425` | https://arxiv.org/abs/2305.15425 | Venue: _NeurIPS 2023_.
    
- **The Llama 3 Herd of Models** — Meta AI / Dubey et al. (2024). `arXiv:2407.21783` | https://arxiv.org/abs/2407.21783 | Venue: Preprint (2024).
    

### Themenblock F: Graph-gestütztes Retrieval

- **From Local to Global: A Graph RAG Approach to Query-Focused Summarization (Microsoft GraphRAG)** — Edge et al. (2024). `arXiv:2404.16130` | https://arxiv.org/abs/2404.16130 | Venue: Preprint (2024).
    
- **HippoRAG: Neurobiologically Inspired Long-Term Memory for Large Language Models** — Jiménez Gutiérrez et al. (2024). `arXiv:2405.14831` | https://arxiv.org/abs/2405.14831 | Venue: _NeurIPS 2024_.
    
- **From RAG to Memory: Non-Parametric Continual Learning for Large Language Models (HippoRAG 2)** — Jiménez Gutiérrez et al. (2025). `arXiv:2502.14802` | https://arxiv.org/abs/2502.14802 | Venue: Preprint (2025) | Code: https://github.com/ianliuwd/HippoRAG2.
    
- **LightRAG: Simple and Fast Retrieval-Augmented Generation** — Zirui Guo, Lianghao Xia, Yanhua Yu, Tu Ao, Chao Huang (2024). `arXiv:2410.05779` | https://arxiv.org/abs/2410.05779 | Venue: _EMNLP 2025 Findings_ | Code: https://github.com/HKUDS/LightRAG.
    
- **Democratizing GraphRAG: Linear, CPU-Only Graph Retrieval for Multi-Hop QA (SPRIG)** — Qizhi Wang (2025). `arXiv:2602.23372` | https://arxiv.org/abs/2602.23372 | Venue: Preprint (2025/2026).
    
- **Towards Practical GraphRAG: Efficient Knowledge Graph Construction and Hybrid Retrieval at Scale** — Autoren nicht im Auszug genannt (2025). `arXiv:2507.03226` | https://arxiv.org/abs/2507.03226 | Venue: Preprint (2025).
    
- **Systematic Evaluations of GraphRAG vs. BM25 / Embedding-RAG & LLM KG Extraction** — Autoren nicht im Auszug genannt (2025–2026). `arXiv:2607.26497`, `arXiv:2509.16780`, `arXiv:2611.11010`, `arXiv:2606.19710`, `arXiv:2609.31663`, `arXiv:2609.32049` | https://arxiv.org/abs/2607.26497, https://arxiv.org/abs/2509.16780, https://arxiv.org/abs/2611.11010, https://arxiv.org/abs/2606.19710, https://arxiv.org/abs/2609.31663, https://arxiv.org/abs/2609.32049.
    

### Themenblock G: Agentengedächtnis, Zeit und Aktualität

- **Evaluating Very Long-Term Conversational Memory of LLM Agents (LoCoMo)** — Maharana et al. (2024). `arXiv:2402.17753` | https://arxiv.org/abs/2402.17753 | Venue: _ACL 2024_.
    
- **LongMemEval: Benchmarking Chat Assistants on Long-Term Interactive Memory** — Di Wu, Hongwei Wang, Wenhao Yu, Yuwei Zhang et al. (2024/2025). `arXiv:2410.10813` | https://arxiv.org/abs/2410.10813 | Venue: _ICLR 2025_.
    
- **Training-Free Lexical–Dense Fusion for Conversational-Memory Retrieval** — Christian Lysenstøen (2026). `arXiv:2606.04194` | https://arxiv.org/abs/2606.04194 | Venue: Preprint (2026).
    
- **SelRoute: Type-Aware Routing for Long-Term Conversational Memory** — Autoren nicht im Auszug genannt (2026). `arXiv:2604.02431` | https://arxiv.org/abs/2604.02431 | Venue: Preprint (2026).
    
- **SAG-Mem-1.0 Technical Report** — Autoren nicht im Auszug genannt (2026). `arXiv:2611.33124` | https://arxiv.org/abs/2611.33124 | Venue: Preprint (2026).
    
- **Zep: A Temporal Knowledge Graph Architecture for Agent Memory (Graphiti)** — Rasmussen, Chalef et al. (2025). `arXiv:2501.13956` | https://arxiv.org/abs/2501.13956 | Venue: Preprint (2025) | Code: Graphiti Open Source.
    
- **MemGPT: Towards LLMs as Operating Systems** — Charles Packer, Sarah Wooders, Kevin Lin, Vivian Fang, Shishir G. Patil, Ion Stoica, Joseph E. Gonzalez (2023/2024). `arXiv:2310.08560` | https://arxiv.org/abs/2310.08560 | Venue: Preprint (2024) | Code: Letta.
    
- **A-MEM: Agentic Memory for LLM Agents** — Wujiang Xu et al. (2025). `arXiv:2502.12110` | https://arxiv.org/abs/2502.12110 | Venue: Preprint (2025).
    
- **Mem0: Building Production-Ready AI Agents with Scalable Long-Term Memory** — Prateek Chhikara, Dev Khant, Saket Aryan, Taranjeet Singh, Deshraj Yadav (2025). `arXiv:2504.19413` | https://arxiv.org/abs/2504.19413 | Venue: Preprint (2025).
    
- **MemConflict: Evaluating Long-Term Memory Systems Under Memory Conflicts** — Zhen Tao, Jinxiang Zhao, Peng Liu, Dinghao Xi, Yanfang Chen, Wei Xu, Zhiyu Li (2026). `arXiv:2605.20926` | https://arxiv.org/abs/2605.20926 | Venue: Preprint (2026) | Code: https://github.com/TaoZhen1110/MemConflict.
    
- **Staleness Re-Entry & Temporal Memory Governance** — Autoren nicht im Auszug genannt (2026). `arXiv:2609.25054` | https://arxiv.org/abs/2609.25054 | Venue: Preprint (2026).
    
- **A Dataset for Answering Time-Sensitive Questions (TimeQA)** — Wenhu Chen, Xinyi Wang, William Yang Wang (2021). `arXiv:2108.06314` | https://arxiv.org/abs/2108.06314 | Venue: _NeurIPS 2021 Datasets & Benchmarks_ | Code: https://github.com/wenhuchen/Time-Sensitive-QA.
    
- **Temporal RAG & Point-in-Time Retrieval (TG-RAG, T-GRAG, TSQA)** — Autoren nicht im Auszug genannt (2024–2026). `arXiv:2510.13590`, `arXiv:2508.01680`, `arXiv:2607.26520`, `arXiv:2409.16909` | https://arxiv.org/abs/2510.13590, https://arxiv.org/abs/2508.01680, https://arxiv.org/abs/2607.26520, https://arxiv.org/abs/2409.16909.
    
- **GeneralQPP & Retrieval Abstention Studies** — Autoren nicht im Auszug genannt (2026). `arXiv:2609.11646`, `arXiv:2610.05348`, `arXiv:2609.35794`, `arXiv:2601.05503` | https://arxiv.org/abs/2609.11646, https://arxiv.org/abs/2610.05348, https://arxiv.org/abs/2609.35794, https://arxiv.org/abs/2601.05503.
    
- **Context & Index Deduplication (Byte-Exact RAG, CACD, FOLD, RETSim, SemHash)** — Autoren nicht vollständig genannt (2023–2026). `arXiv:2605.09611`, `arXiv:2607.24332`, `arXiv:2606.03001`, `arXiv:2311.17264` (Code: https://github.com/google/unisim), `arXiv:2607.01601` | https://arxiv.org/abs/2605.09611, https://arxiv.org/abs/2607.24332, https://arxiv.org/abs/2606.03001, https://arxiv.org/abs/2311.17264, https://arxiv.org/abs/2607.01601.
    

### Themenblock H: Storage-Engine, Konsistenz und Absturzsicherheit

- **Crash-Consistent Checkpointing for AI Training on macOS/APFS** — Juha Jeon (2025). `arXiv:2511.18323` | https://arxiv.org/abs/2511.18323 | Venue: Preprint (2025).
    
- **Design and Reliability of a User Space Write-Ahead Log in Rust** — Vitor K. F. Pellegatti, Gustavo M. D. Vieira (2025). `arXiv:2507.13062` | https://arxiv.org/abs/2507.13062 | Venue: Preprint (2025).
    
- **WAL Torn-Write & Crash Consistency Studies** — Autoren nicht im Auszug genannt (2024–2026). `arXiv:2411.10883`, `arXiv:2503.01390`, `arXiv:2608.11241`, `arXiv:2605.31097` | https://arxiv.org/abs/2411.10883, https://arxiv.org/abs/2503.01390, https://arxiv.org/abs/2608.11241, https://arxiv.org/abs/2605.31097.
    
- **Manu: A Cloud Native Vector Database Management System** — Rentong Guo et al. (2022). `arXiv:2206.13843` | https://arxiv.org/abs/2206.13843 | Venue: _PVLDB 2022_.
    
- **Vector-Relational Consistency & TigerVector** — Autoren nicht im Auszug genannt (2025). `arXiv:2505.05885`, `arXiv:2501.11216` | https://arxiv.org/abs/2505.05885, https://arxiv.org/abs/2501.11216.
    
- **REMIX: Efficient Range Query for LSM-trees** — Wenshao Zhong, Chen Chen et al. (2020/2021). `arXiv:2010.12734` | https://arxiv.org/abs/2010.12734 | Venue: _USENIX FAST 2021_.
    
- **Grafite & Memento Filter: Robust LSM Range Filters** — Autoren nicht im Auszug genannt (2023–2024). `arXiv:2311.15380`, `arXiv:2408.05625`, `arXiv:2305.05074` | https://arxiv.org/abs/2311.15380, https://arxiv.org/abs/2408.05625, https://arxiv.org/abs/2305.05074.
    
- **Lethe: A Tunable Delete-Aware LSM Engine** — Subhadeep Sarkar, Manos Athanassoulis et al. (2020). `arXiv:2006.04777` | https://arxiv.org/abs/2006.04777 | Venue: _ACM SIGMOD 2020_ | Projekt: https://disc-projects.bu.edu/lethe/.
    
- **LSM Tombstone Propagation & Compaction Studies** — Autoren nicht im Auszug genannt (2022–2025). `arXiv:2511.06061`, `arXiv:2202.04522` | https://arxiv.org/abs/2511.06061, https://arxiv.org/abs/2202.04522.
    
- **Small-Cache Eviction (DT-SIEVE, S4-FIFO, Miss-Ratio Cliffs, Queueing)** — Autoren nicht im Auszug genannt (2024–2026). `arXiv:2610.21035`, `arXiv:2609.30468`, `arXiv:2608.27975`, `arXiv:2404.16219` | https://arxiv.org/abs/2610.21035, https://arxiv.org/abs/2609.30468, https://arxiv.org/abs/2608.27975, https://arxiv.org/abs/2404.16219.
    
- **vLSM & Write-Stall Mitigation Studies** — Autoren nicht im Auszug genannt (2023–2026). `arXiv:2407.15581`, `arXiv:2410.21760`, `arXiv:2307.16693`, `arXiv:2609.14370` | https://arxiv.org/abs/2407.15581, https://arxiv.org/abs/2410.21760, https://arxiv.org/abs/2307.16693, https://arxiv.org/abs/2609.14370.
    
- **Rust Concurrency & Deterministic Simulation Testing** — Autoren nicht im Auszug genannt (2024–2026). `arXiv:2501.12618` (Code: https://github.com/awslabs/shuttle), `arXiv:2607.21530`, `arXiv:2406.09649`, `arXiv:2607.13276` | https://arxiv.org/abs/2501.12618, https://arxiv.org/abs/2607.21530, https://arxiv.org/abs/2406.09649, https://arxiv.org/abs/2607.13276.
    
- **All File Systems Are Not Created Equal (ALICE)** — Thanumalayan Sankaranarayana Pillai et al. (2014). arXiv-ID: _nicht verifiziert_ | Venue: _USENIX OSDI 2014_.
    
- **Can Applications Recover from fsync Failures?** — Anthony Rebello, Andrea C. Arpaci-Dusseau, Remzi H. Arpaci-Dusseau et al. (2020/2021). arXiv-ID: _nicht verifiziert_ | Venue: _USENIX ATC 2020_ / _ACM TOS 17(2)_ (2021).
    
- **VBASE: Unifying Online Vector Similarity Search and Relational Queries** — Qianxi Zhang et al. (2023). arXiv-ID: _nicht verifiziert_ | Venue: _USENIX OSDI 2023_.
    
- **FIFO Queues are All You Need for Cache Eviction (S3-FIFO)** — Juncheng Yang et al. (2023). arXiv-ID: _nicht verifiziert_ | Venue: _ACM SOSP 2023_ | Projekt: https://s3fifo.com/.
    
- **SIEVE is Simpler than LRU: An Efficient Turn-Key Eviction Algorithm for Web Caches** — Yazhuo Zhang, Juncheng Yang et al. (2024). arXiv-ID: _nicht verifiziert_ | Venue: _USENIX NSDI 2024_ | Projekt: https://cachemon.github.io/SIEVE-website/.
    
- **SILK: Preventing Latency Spikes in LSM Key-Value Stores** — Oana Balmau et al. (2019). arXiv-ID: _nicht verifiziert_ | Venue: _USENIX ATC 2019_.
    
- **ADOC: Automatically Harmonizing Dataflow in LSM Key-Value Stores** — Yu et al. (2023). arXiv-ID: _nicht verifiziert_ | Venue: _USENIX FAST 2023_.
    
- **FoundationDB: A Distributed Unbundled Transactional Key Value Store** — Jingyu Zhou et al. (2021). arXiv-ID: _nicht verifiziert_ | Venue: _ACM SIGMOD 2021_.
    

### Themenblock I: Löschen, Privatsphäre und Informationslecks

- **Ghost Vectors: Soft-Deleted Embeddings Remain Reconstructible in HNSW Vector Databases** — Chandranil Chakraborttii, Jackeline García Alvarado, Sitora Abdulofizova, Shivanshu Dwivedi (2026). `arXiv:2606.18497` | https://arxiv.org/abs/2606.18497 | Venue: Preprint (2026).
    
- **Cryptographic Erasure for LLM Agents via Puncturable Pseudorandom Functions** — Autoren nicht im Auszug genannt (2026). `arXiv:2611.18133` | https://arxiv.org/abs/2611.18133 | Venue: Preprint (2026).
    
- **SSD Secure Deletion & 3D-NAND Privacy Studies** — Autoren nicht im Auszug genannt (2025). `arXiv:2507.10573`, `arXiv:2506.02030` | https://arxiv.org/abs/2507.10573, https://arxiv.org/abs/2506.02030.
    
- **Text Embeddings Reveal (Almost) As Much As Text (Vec2Text)** — John X. Morris, Wenting Zhao, Justin T. Chiu, Vitaly Shmatikov, Alexander M. Rush (2023). `arXiv:2310.06816` | https://arxiv.org/abs/2310.06816 | Venue: _EMNLP 2023_ | Code: https://github.com/vec2text/vec2text.
    
- **Text Embedding Inversion Security for Multilingual Language Models** — Yiyi Chen, Heather Lent, Johannes Bjerva (2024). `arXiv:2401.12192` | https://arxiv.org/abs/2401.12192 | Venue: _ACL 2024_.
    
- **Embedding Inversion & Membership Inference Follow-Ups** — Autoren nicht im Auszug genannt (2025–2026). `arXiv:2502.11308`, `arXiv:2507.07700`, `arXiv:2607.01276` | https://arxiv.org/abs/2502.11308, https://arxiv.org/abs/2507.07700, https://arxiv.org/abs/2607.01276.
    
- **Plaintext Recovery Against Post-Filtering Access Control & Side-Channel Studies** — Autoren nicht im Auszug genannt (2026). `arXiv:2608.11730`, `arXiv:2609.36326` | https://arxiv.org/abs/2608.11730, https://arxiv.org/abs/2609.36326.
    
- **RECAP: Hybrid Regex + LLM Multilingual PII Detection & PII-SCOPE** — Autoren nicht im Auszug genannt (2020–2026). `arXiv:2510.07551`, `arXiv:2610.30518`, `arXiv:2601.10161`, `arXiv:2412.02427`, `arXiv:2003.13016` | https://arxiv.org/abs/2510.07551, https://arxiv.org/abs/2610.30518, https://arxiv.org/abs/2601.10161, https://arxiv.org/abs/2412.02427, https://arxiv.org/abs/2003.13016.
    
- **When Machine Unlearning Meets Retrieval-Augmented Generation (RAG)** — Wang, Zhu et al. (2024/2025) sowie Folgearbeiten `arXiv:2602.17692`, `arXiv:2610.17659`. `arXiv:2410.15267` | https://arxiv.org/abs/2410.15267.
    
- **Reliably Erasing Data From Flash-Based Solid State Drives** — Michael Wei, Laura M. Grupp, Frederick E. Spada, Steven Swanson (2011). arXiv-ID: _nicht verifiziert_ | Venue: _USENIX FAST 2011_.
    
- **SoK: Secure Data Deletion** — Joel Reardon, David Basin, Srdjan Capkun (2013). arXiv-ID: _nicht verifiziert_ | Venue: _IEEE S&P 2013_.
    
- **Side-Channel Attacks on Shared Search Indexes** — Liang Wang, Paul Grubbs, Jiahui Lu et al. (2017). arXiv-ID: _nicht verifiziert_ | Venue: _IEEE S&P 2017_.
    

### Themenblock J: Sicherheit von RAG

- **Defending Against Indirect Prompt Injection Attacks With Spotlighting** — Keegan Hines, Gary Lopez, Matthew Hall, Federico Zarfati, Yonatan Zunger, Emre Kıcıman (2024). `arXiv:2403.14720` | https://arxiv.org/abs/2403.14720 | Venue: Preprint (2024).
    
- **StruQ: Defending Against Prompt Injection with Structured Queries** — Sizhe Chen, Julien Piet, Chawin Sitawarin, David Wagner (2024). `arXiv:2402.06363` | https://arxiv.org/abs/2402.06363 | Venue: Preprint (2024).
    
- **SecAlign: Defending Against Prompt Injection with Preference Optimization** — Sizhe Chen, Arman Zharmagambetov, Saeed Mahloujifar et al. (2024/2025). `arXiv:2410.05451` | https://arxiv.org/abs/2410.05451 | Venue: _ACM CCS 2025_ (DOI: 10.1145/3719027.3744836).
    
- **The Instruction Hierarchy: Training LLMs to Prioritize Privileged Instructions** — Eric Wallace et al. (2024). `arXiv:2404.13208` | https://arxiv.org/abs/2404.13208 | Venue: Preprint (2024).
    
- **Meta SecAlign Special-Delimiter Filtering & Spotlighting on Open Models** — Autoren nicht im Auszug genannt (2025). `arXiv:2507.02735`, `arXiv:2512.08417` | https://arxiv.org/abs/2507.02735, https://arxiv.org/abs/2512.08417.
    
- **PoisonedRAG: Knowledge Corruption Attacks to Retrieval-Augmented Generation of Large Language Models** — Wei Zou, Jinyuan Jia et al. (2024). `arXiv:2402.07867` | https://arxiv.org/abs/2402.07867 | Venue: _34th USENIX Security Symposium 2025_.
    
- **BadRAG: Identifying Vulnerabilities in Retrieval Augmented Generation** — Lou et al. (2024) sowie RAG-Robustheits-Survey `arXiv:2506.00054` und BM25-Poison-Studie `arXiv:2607.26339`. `arXiv:2406.00083` | https://arxiv.org/abs/2406.00083.
    
- **Semantic Chameleon: Corpus-Dependent Poisoning Attacks and Defenses in RAG Systems** — Scott Thornton (2026). `arXiv:2603.18034` | https://arxiv.org/abs/2603.18034 | Venue: _AISec '26_.
    
- **PIDS-Bench: Evaluating Prompt-Injection Detectors Under Over-Defense, Obfuscation, and Distribution Shift** — Yusuf Khalid Shire, Sang-Chul Kim (2026). `arXiv:2609.15017` | https://arxiv.org/abs/2609.15017 | Venue: Preprint (2026).
    
- **Prompt Injection Detector Transfer & FPR Studies** — Autoren nicht im Auszug genannt (2026). `arXiv:2610.03448`, `arXiv:2609.22510`, `arXiv:2602.22724` | https://arxiv.org/abs/2610.03448, https://arxiv.org/abs/2609.22510, https://arxiv.org/abs/2602.22724.
    

### Themenblock K: Evaluation und Messmethodik

- **Statistical Significance Testing in Information Retrieval: An Empirical Analysis of Type I, Type II and Type III Errors** — Julián Urbano, Harlley Lima, Alan Hanjalic (2019). `arXiv:1905.11096` | https://arxiv.org/abs/1905.11096 | Venue: _ACM SIGIR 2019_ | Code: `github.com/julian-urbano` (im Paper verlinkt).
    
- **Statistical Power References (Sakai)** — Autoren nicht im Auszug genannt (2022–2026). `arXiv:2204.00280`, `arXiv:2612.07802` | https://arxiv.org/abs/2204.00280, https://arxiv.org/abs/2612.07802.
    
- **UMBRELA: UMbrela is the (Open-Source Reproduction of the) Bing RELevance Assessor** — Shivani Upadhyay, Jimmy Lin et al. (2024). `arXiv:2406.06519` | https://arxiv.org/abs/2406.06519 | Venue: Preprint (2024).
    
- **Large Language Models Can Accurately Predict Searcher Preferences** — N. Craswell, B. Mitra et al. (2023). `arXiv:2309.10621` | https://arxiv.org/abs/2309.10621 | Venue: _ACM SIGIR 2024_.
    
- **Query–Document Dense Vectors for LLM Relevance Judgment Bias Analysis** — Samaneh Mohtadi, Gianluca Demartini (2026). `arXiv:2601.01751` | https://arxiv.org/abs/2601.01751 | Venue: Preprint (2026).
    
- **LLM Relevance Judge Circularity & Overrating** — Autoren nicht im Auszug genannt (2025–2026). `arXiv:2502.13908`, `arXiv:2602.17170` | https://arxiv.org/abs/2502.13908, https://arxiv.org/abs/2602.17170.
    
- **Filtered ANN Recall Ground-Truth & Semantic Tie Evaluation** — Autoren nicht im Auszug genannt (2026). `arXiv:2610.15130`, `arXiv:2606.04522` | https://arxiv.org/abs/2610.15130, https://arxiv.org/abs/2606.04522.
    
- **RAGAS: Automated Evaluation of Retrieval Augmented Generation** — Es, James, Schockaert et al. (2023). `arXiv:2309.15217` | https://arxiv.org/abs/2309.15217 | Venue: _EACL 2024_.
    
- **ARES: An Automated Evaluation Framework for Retrieval-Augmented Generation Systems** — Saad-Falcon, Zaharia et al. (2023/2024). `arXiv:2311.09476` | https://arxiv.org/abs/2311.09476 | Venue: _NAACL 2024_ | Code: GitHub (im Paper verlinkt).
    
- **Factorial Evaluation of Composed RAG Pipelines & RAG Metric Correlations** — Autoren nicht im Auszug genannt (2025–2026). `arXiv:2610.29722`, `arXiv:2607.07302`, `arXiv:2509.18868` | https://arxiv.org/abs/2610.29722, https://arxiv.org/abs/2607.07302, https://arxiv.org/abs/2509.18868.
    
- **Coordinated-Omission-Free, Non-Parametric & Thermal-Aware Benchmarking** — Autoren nicht im Auszug genannt (2024–2026). `arXiv:2606.01183`, `arXiv:2410.11554`, `arXiv:2604.09048`, `arXiv:2609.11932`, `arXiv:2603.26603` | https://arxiv.org/abs/2606.01183, https://arxiv.org/abs/2410.11554, https://arxiv.org/abs/2604.09048, https://arxiv.org/abs/2609.11932, https://arxiv.org/abs/2603.26603.
    
- **TailBench: A Benchmark Suite and Evaluation Methodology for Latency-Critical Applications** — Harshad Kasture, Daniel Sanchez (2016). arXiv-ID: _nicht verifiziert_ | Venue: _IEEE IISWC 2016_.
    
- **Producing Wrong Data Without Doing Anything Obviously Wrong!** — Todd Mytkowicz, Amer Diwan, Matthias Hauswirth, Peter F. Sweeney (2009). arXiv-ID: _nicht verifiziert_ | Venue: _ACM ASPLOS 2009_.